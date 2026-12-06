use crate::models::*;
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
    pub fn read(&self) -> Result<StudioStore, String> {
        let _guard = self.lock.lock().map_err(|e| e.to_string())?;
        read(&self.path)
    }
    pub fn update<T>(
        &self,
        change: impl FnOnce(&mut StudioStore) -> Result<T, String>,
    ) -> Result<T, String> {
        let _guard = self.lock.lock().map_err(|e| e.to_string())?;
        fs::create_dir_all(self.path.parent().ok_or("Studio store has no parent")?)
            .map_err(|e| e.to_string())?;
        // A second Studio instance must not race an atomic replacement.
        let lock_path = self.path.with_extension("lock");
        let _file = fs::OpenOptions::new().write(true).create_new(true).open(&lock_path)
            .map_err(|e| format!("Cannot lock Studio store {}: {e}. Another Studio may be saving; inspect retained locks before recovery.", lock_path.display()))?;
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
            let previous = fs::read(&self.path).map_err(|e| e.to_string())?;
            atomic_write(&self.path.with_extension("json.bak"), &previous)?;
        }
        atomic_write(
            &self.path,
            &serde_json::to_vec_pretty(&data).map_err(|e| e.to_string())?,
        )?;
        Ok(result)
    }
}
pub fn read(path: &Path) -> Result<StudioStore, String> {
    let bytes = match fs::read(path) {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(StudioStore::default()),
        Err(e) => {
            return Err(format!(
                "Cannot read Studio store {}: {e}. Data was not reset.",
                path.display()
            ))
        }
    };
    let mut store: StudioStore = serde_json::from_slice(&bytes).map_err(|e| format!("Cannot parse Studio store {}: {e}. Original preserved; inspect {} for a previous good copy with Studio closed.", path.display(), path.with_extension("json.bak").display()))?;
    validate(&store)?;
    for run in &mut store.history {
        if run.status == "running" || run.status == "stopping" {
            run.status = "interrupted".into();
            run.message = "Studio restarted before recording process completion. Inspect project locks/output before retrying.".into();
        }
    }
    Ok(store)
}
fn validate(data: &StudioStore) -> Result<(), String> {
    if data.schema_version != 1 {
        return Err(format!("Unsupported Studio schema {}. Original preserved; use a compatible Studio or migrate explicitly.", data.schema_version));
    }
    if !["light", "dark", "system"].contains(&data.settings.theme.as_str())
        || !["grid", "list"].contains(&data.settings.view.as_str())
    {
        return Err("Invalid Studio appearance settings; data preserved".into());
    }
    if data.catalog.len() > 500 || data.metadata.len() > 1000 || data.history.len() > 50 {
        return Err("Studio store exceeds supported record limits; data preserved".into());
    }
    for meta in data.metadata.values() {
        if meta.notes.len() > 100_000
            || meta.group.len() > 100
            || meta.tags.len() > 30
            || meta.tags.iter().any(|t| t.len() > 100)
            || meta.tasks.len() > 500
        {
            return Err("Project planning data exceeds supported limits".into());
        }
        for task in &meta.tasks {
            if task.title.trim().is_empty()
                || task.title.len() > 500
                || task.milestone.len() > 100
                || !["todo", "doing", "done"].contains(&task.status.as_str())
            {
                return Err("Invalid project task".into());
            }
        }
    }
    Ok(())
}
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let temp = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|e| e.to_string())?;
        file.write_all(bytes).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        drop(file);
        fs::rename(&temp, path)
            .map_err(|e| format!("Cannot atomically save {}: {e}", path.display()))
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
