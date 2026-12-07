use crate::{
    error::{StudioError, StudioResult},
    models::*,
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

const RECENT_WRITE_WINDOW_SECS: u64 = 2;
const MAX_RECENT_HASH_BYTES: u64 = 1024 * 1024;

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// Lightweight filesystem stamp used to validate whether `studio.json` or the
/// CLI registry changed on disk. During the recent-write window (<= 2s), a fast
/// content checksum guards against coarse filesystem timestamp ticks on
/// same-length external overwrites (e.g. `"grid"` -> `"list"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStamp {
    Missing,
    Present {
        modified_secs: u64,
        modified_nanos: u32,
        len: u64,
        recent_hash: Option<u64>,
    },
}

impl FileStamp {
    pub fn for_path(path: &Path) -> StudioResult<Self> {
        match fs::metadata(path) {
            Ok(meta) => {
                let modified_time = meta.modified().ok();
                let modified = modified_time
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .unwrap_or_default();
                let is_recent = match modified_time {
                    Some(m) => match SystemTime::now().duration_since(m) {
                        Ok(age) => age.as_secs() <= RECENT_WRITE_WINDOW_SECS,
                        Err(_) => true,
                    },
                    None => true,
                };
                let recent_hash = if is_recent && meta.len() <= MAX_RECENT_HASH_BYTES {
                    fs::read(path).ok().map(|bytes| fnv1a64(&bytes))
                } else {
                    None
                };
                Ok(Self::Present {
                    modified_secs: modified.as_secs(),
                    modified_nanos: modified.subsec_nanos(),
                    len: meta.len(),
                    recent_hash,
                })
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::Missing),
            Err(e) => {
                Err(StudioError::io(format!("Cannot stat {}: {e}", path.display())).with_detail(e))
            }
        }
    }

    pub fn token(self) -> String {
        match self {
            Self::Missing => "missing".into(),
            Self::Present {
                modified_secs,
                modified_nanos,
                len,
                recent_hash: Some(hash),
            } => format!("{modified_secs}.{modified_nanos}:{len}:{hash:016x}"),
            Self::Present {
                modified_secs,
                modified_nanos,
                len,
                recent_hash: None,
            } => format!("{modified_secs}.{modified_nanos}:{len}"),
        }
    }
}

struct CachedStore {
    stamp: FileStamp,
    data: StudioStore,
}

#[derive(Default)]
struct StoreState {
    cache: Option<CachedStore>,
    disk_reads: u64,
}

pub struct Store {
    pub path: PathBuf,
    state: Mutex<StoreState>,
}

impl Store {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            state: Mutex::new(StoreState::default()),
        }
    }

    /// Returns the number of full disk reads performed by this `Store` instance
    /// (useful for verifying cache hit behavior in tests and diagnostics).
    pub fn disk_read_count(&self) -> u64 {
        self.state.lock().map(|s| s.disk_reads).unwrap_or(0)
    }

    pub fn stamp(&self) -> StudioResult<FileStamp> {
        FileStamp::for_path(&self.path)
    }

    pub fn read(&self) -> StudioResult<StudioStore> {
        let mut guard = self
            .state
            .lock()
            .map_err(|e| StudioError::internal("Studio store lock poisoned").with_detail(e))?;
        let current_stamp = FileStamp::for_path(&self.path)?;
        if let Some(cached) = &guard.cache {
            if cached.stamp == current_stamp {
                return Ok(cached.data.clone());
            }
        }
        // Invalidate prior cache before reading so corruption or external errors fail closed.
        guard.cache = None;
        guard.disk_reads += 1;
        let data = read(&self.path)?;
        guard.cache = Some(CachedStore {
            stamp: current_stamp,
            data: data.clone(),
        });
        Ok(data)
    }

    pub fn update<T>(
        &self,
        change: impl FnOnce(&mut StudioStore) -> StudioResult<T>,
    ) -> StudioResult<T> {
        let mut guard = self
            .state
            .lock()
            .map_err(|e| StudioError::internal("Studio store lock poisoned").with_detail(e))?;
        let parent = self
            .path
            .parent()
            .ok_or_else(|| StudioError::invalid_path("Studio store has no parent directory"))?;
        fs::create_dir_all(parent).map_err(|e| {
            StudioError::io(format!("Cannot create Studio store directory: {e}")).with_detail(e)
        })?;

        // A second Studio instance must not race an atomic replacement.
        let lock_path = self.path.with_extension("lock");
        let _file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock_path)
            .map_err(|e| {
                StudioError::busy(format!(
                    "Cannot lock Studio store {}: {e}. Another Studio may be saving; inspect retained locks before recovery.",
                    lock_path.display()
                ))
                .with_detail(e)
            })?;

        struct Unlock(PathBuf);
        impl Drop for Unlock {
            fn drop(&mut self) {
                let _ = fs::remove_file(&self.0);
            }
        }
        let _unlock = Unlock(lock_path);

        // Always read authoritative on-disk state under lock before mutating.
        guard.cache = None;
        guard.disk_reads += 1;
        let mut data = read(&self.path)?;
        let result = change(&mut data)?;
        validate(&data)?;

        if self.path.is_file() {
            let previous = fs::read(&self.path).map_err(|e| {
                StudioError::io(format!("Cannot read Studio store backup source: {e}"))
                    .with_detail(e)
            })?;
            atomic_write(&self.path.with_extension("json.bak"), &previous)?;
        }

        let serialized = serde_json::to_vec_pretty(&data).map_err(|e| {
            StudioError::serialization(format!("Cannot serialize Studio store: {e}")).with_detail(e)
        })?;
        atomic_write(&self.path, &serialized)?;

        if let Ok(new_stamp) = FileStamp::for_path(&self.path) {
            guard.cache = Some(CachedStore {
                stamp: new_stamp,
                data,
            });
        }
        Ok(result)
    }
}

pub fn read(path: &Path) -> StudioResult<StudioStore> {
    let bytes = match fs::read(path) {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(StudioStore::default()),
        Err(e) => {
            return Err(StudioError::io(format!(
                "Cannot read Studio store {}: {e}. Data was not reset.",
                path.display()
            ))
            .with_detail(e));
        }
    };
    let mut store: StudioStore = serde_json::from_slice(&bytes).map_err(|e| {
        StudioError::store_corrupt(format!(
            "Cannot parse Studio store {}: {e}. Original preserved; inspect {} for a previous good copy with Studio closed.",
            path.display(),
            path.with_extension("json.bak").display()
        ))
        .with_detail(e)
    })?;
    validate(&store)?;
    for run in &mut store.history {
        if run.status == "running" || run.status == "stopping" {
            run.status = "interrupted".into();
            run.message = "Studio restarted before recording process completion. Inspect project locks/output before retrying.".into();
        }
    }
    Ok(store)
}

fn validate(data: &StudioStore) -> StudioResult<()> {
    if data.schema_version != 1 {
        return Err(StudioError::store_corrupt(format!(
            "Unsupported Studio schema {}. Original preserved; use a compatible Studio or migrate explicitly.",
            data.schema_version
        )));
    }
    if !["light", "dark", "system"].contains(&data.settings.theme.as_str())
        || !["grid", "list"].contains(&data.settings.view.as_str())
    {
        return Err(StudioError::config(
            "Invalid Studio appearance settings; data preserved",
        ));
    }
    if data.catalog.len() > 500 || data.metadata.len() > 1000 || data.history.len() > 50 {
        return Err(StudioError::config(
            "Studio store exceeds supported record limits; data preserved",
        ));
    }
    if data.settings.repositories.len() > 50
        || data
            .settings
            .repositories
            .iter()
            .any(|(k, v)| k.len() > 100 || v.len() > 1024)
    {
        return Err(StudioError::config(
            "Studio repository path configuration exceeds supported limits; data preserved",
        ));
    }
    for meta in data.metadata.values() {
        if meta.notes.len() > 100_000
            || meta.group.len() > 100
            || meta.tags.len() > 30
            || meta.tags.iter().any(|t| t.len() > 100)
            || meta.tasks.len() > 500
        {
            return Err(StudioError::invalid_argument(
                "Project planning data exceeds supported limits",
            ));
        }
        for task in &meta.tasks {
            if task.title.trim().is_empty()
                || task.title.len() > 500
                || task.milestone.len() > 100
                || !["todo", "doing", "done"].contains(&task.status.as_str())
            {
                return Err(StudioError::invalid_argument("Invalid project task"));
            }
        }
    }
    Ok(())
}

pub fn atomic_write(path: &Path, bytes: &[u8]) -> StudioResult<()> {
    let temp = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    let result = (|| -> StudioResult<()> {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|e| StudioError::io(format!("Cannot create temp file: {e}")).with_detail(e))?;
        file.write_all(bytes)
            .map_err(|e| StudioError::io(format!("Cannot write temp file: {e}")).with_detail(e))?;
        file.sync_all()
            .map_err(|e| StudioError::io(format!("Cannot flush temp file: {e}")).with_detail(e))?;
        drop(file);
        fs::rename(&temp, path).map_err(|e| {
            StudioError::io(format!("Cannot atomically save {}: {e}", path.display()))
                .with_detail(e)
        })
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
