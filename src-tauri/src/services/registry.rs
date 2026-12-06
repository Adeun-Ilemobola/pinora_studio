use crate::{config::display_path, models::ProjectConfig};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Reads the CLI-owned project registry (`esp_rust_projects.json`) read-only.
/// Studio never writes, migrates, or resets this file.
pub fn read_registry(path: &Path) -> Result<Vec<ProjectConfig>, String> {
    let bytes = match fs::read(path) {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => {
            return Err(format!(
                "Cannot read registry {}: {e}. Nothing was reset.",
                path.display()
            ));
        }
    };
    serde_json::from_slice(&bytes).map_err(|e| {
        format!(
            "Invalid registry {}: {e}. Repair the original before creating another project; Studio will not replace it.",
            path.display()
        )
    })
}

/// Walks up ancestor directories from a registry record's absolute firmware/UI
/// hint paths to locate the project's local `.pinora/project_config.json`.
pub fn find_registry_root(config: &ProjectConfig) -> Result<Option<PathBuf>, String> {
    let mut access_error = None;
    for hint in [&config.firmware_path, &config.ui_path] {
        let path = Path::new(hint);
        if !path.is_absolute() {
            continue;
        }
        for candidate in path.ancestors().take(30) {
            let marker = candidate.join(".pinora/project_config.json");
            match fs::metadata(&marker) {
                Ok(m) if m.is_file() => return Ok(Some(candidate.to_path_buf())),
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    access_error = Some(format!("Cannot inspect {}: {e}", display_path(&marker)));
                }
                _ => {}
            }
        }
    }
    if let Some(error) = access_error {
        Err(error)
    } else {
        Ok(None)
    }
}
