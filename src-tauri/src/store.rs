use crate::{
    error::{StudioError, StudioResult},
    models::*,
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};

pub struct Store {
    pub path: PathBuf,
    lock: Mutex<()>,
}

impl Store {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            lock: Mutex::new(()),
        }
    }

    pub fn read(&self) -> StudioResult<StudioStore> {
        let _guard = self
            .lock
            .lock()
            .map_err(|e| StudioError::internal("Studio store lock poisoned").with_detail(e))?;
        read(&self.path)
    }

    pub fn update<T>(
        &self,
        change: impl FnOnce(&mut StudioStore) -> StudioResult<T>,
    ) -> StudioResult<T> {
        let _guard = self
            .lock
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
