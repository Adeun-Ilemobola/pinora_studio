use crate::{
    config::display_path,
    error::{StudioError, StudioResult},
    models::ProjectConfig,
};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Single entry inside the CLI's versioned modern project index (`projects.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModernRegistryEntry {
    pub id: String,
    pub root: PathBuf,
}

/// Read-only view of the CLI's versioned modern project index (`projects.json`, schema v1).
#[derive(Debug, Clone, Default)]
pub struct ModernRegistry {
    pub schema_version: u32,
    pub projects: Vec<ModernRegistryEntry>,
    pub unresolved_legacy_count: usize,
}

/// Resolves the CLI's authoritative versioned project index (`projects.json`),
/// matching `pinora_cli/src/projects.rs::index_path()`:
/// - `${PINORA_HOME}/projects.json` when `PINORA_HOME` is set and non-empty
/// - `${HOME}/.pinora/projects.json` otherwise.
pub fn modern_registry_path() -> StudioResult<(Option<String>, PathBuf)> {
    if let Some(env_val) = std::env::var_os("PINORA_HOME") {
        let trimmed = env_val.to_string_lossy().trim().to_string();
        if !trimmed.is_empty() {
            return Ok((
                Some(trimmed.clone()),
                PathBuf::from(trimmed).join("projects.json"),
            ));
        }
    }
    let home = dirs::home_dir().ok_or_else(|| {
        StudioError::config("Cannot locate home directory for modern CLI project index")
    })?;
    Ok((None, home.join(".pinora").join("projects.json")))
}

/// Reads the CLI-owned legacy project registry (`esp_rust_projects.json`) read-only.
/// Studio never writes, migrates, or resets this file.
pub fn read_registry(path: &Path) -> StudioResult<Vec<ProjectConfig>> {
    let bytes = match fs::read(path) {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => {
            return Err(StudioError::registry(format!(
                "Cannot read registry {}: {e}. Nothing was reset.",
                path.display()
            ))
            .with_detail(e));
        }
    };
    serde_json::from_slice(&bytes).map_err(|e| {
        StudioError::registry(format!(
            "Invalid registry {}: {e}. Repair the original before creating another project; Studio will not replace it.",
            path.display()
        ))
        .with_detail(e)
    })
}

/// Reads the CLI-owned versioned modern project index (`projects.json`) strictly read-only.
/// Studio never writes, migrates, or resets this file.
pub fn read_modern_registry(path: &Path) -> StudioResult<ModernRegistry> {
    let bytes = match fs::read(path) {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(ModernRegistry {
                schema_version: 1,
                projects: vec![],
                unresolved_legacy_count: 0,
            });
        }
        Err(e) => {
            return Err(StudioError::registry(format!(
                "Cannot read modern project index {}: {e}. Nothing was reset.",
                path.display()
            ))
            .with_detail(e));
        }
    };
    let val: Value = serde_json::from_slice(&bytes).map_err(|e| {
        StudioError::registry(format!(
            "Invalid modern project index {}: {e}. Repair the original; Studio will not replace it.",
            path.display()
        ))
        .with_detail(e)
    })?;
    let schema_version = val
        .get("schema_version")
        .and_then(Value::as_u64)
        .map(|v| v as u32)
        .ok_or_else(|| {
            StudioError::registry(format!(
                "Modern project index {} is missing schema_version.",
                path.display()
            ))
        })?;
    if schema_version != 1 {
        return Err(StudioError::registry(format!(
            "Unsupported modern project index schema_version {schema_version} in {}. Studio will not modify it.",
            path.display()
        )));
    }
    let arr = val
        .get("projects")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            StudioError::registry(format!(
                "Modern project index {} is missing a projects array.",
                path.display()
            ))
        })?;
    let mut projects = Vec::with_capacity(arr.len());
    for item in arr {
        let id = item
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let root = item
            .get("root")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if !id.is_empty() || !root.is_empty() {
            projects.push(ModernRegistryEntry {
                id,
                root: PathBuf::from(root),
            });
        }
    }
    let unresolved_legacy_count = val
        .get("unresolved_legacy")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    Ok(ModernRegistry {
        schema_version,
        projects,
        unresolved_legacy_count,
    })
}

/// Walks up ancestor directories from a legacy registry record's absolute firmware/UI
/// hint paths to locate the project's local `.pinora/project_config.json`.
pub fn find_registry_root(config: &ProjectConfig) -> StudioResult<Option<PathBuf>> {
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
                    access_error = Some(
                        StudioError::io(format!("Cannot inspect {}: {e}", display_path(&marker)))
                            .with_detail(e),
                    );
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
