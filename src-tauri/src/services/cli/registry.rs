use crate::{
    cli_models::{CliRegistryEntry, CliRegistryInfo},
    config::{display_path, location_key, registry_path},
    services::registry,
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

/// Resolves the CLI's versioned project index (`projects.json`), matching
/// `pinora_cli/src/projects.rs::index_path()`:
/// `${PINORA_HOME}/projects.json` when `PINORA_HOME` is set, else `${HOME}/.pinora/projects.json`.
pub fn resolve_versioned_index_path() -> (Option<String>, PathBuf) {
    if let Some(env_val) = std::env::var_os("PINORA_HOME") {
        let s = env_val.to_string_lossy().trim().to_string();
        if !s.is_empty() {
            return (Some(s.clone()), PathBuf::from(s).join("projects.json"));
        }
    }
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    (None, home.join(".pinora").join("projects.json"))
}

/// Strictly read-only inspection of BOTH the legacy CLI registry (`esp_rust_projects.json`)
/// and the versioned CLI project index (`projects.json`). Never writes, migrates,
/// registers, or deletes any project entries.
pub fn inspect_cli_registries() -> CliRegistryInfo {
    let legacy_path = registry_path().unwrap_or_else(|_| PathBuf::from("esp_rust_projects.json"));
    let (pinora_home_override, versioned_path) = resolve_versioned_index_path();
    inspect_cli_registries_at(pinora_home_override, &legacy_path, &versioned_path)
}

pub fn inspect_cli_registries_at(
    pinora_home_override: Option<String>,
    legacy_path: &Path,
    versioned_path: &Path,
) -> CliRegistryInfo {
    let legacy_exists = legacy_path.exists();
    let versioned_exists = versioned_path.exists();

    let mut legacy_entries: Vec<(String, String, PathBuf, bool)> = Vec::new();
    let legacy_status = if !legacy_exists {
        "missing".to_string()
    } else {
        match registry::read_registry(legacy_path) {
            Ok(records) => {
                for rec in records {
                    let root = registry::find_registry_root(&rec)
                        .ok()
                        .flatten()
                        .unwrap_or_else(|| {
                            Path::new(&rec.firmware_path)
                                .parent()
                                .map(Path::to_path_buf)
                                .unwrap_or_else(|| PathBuf::from(&rec.firmware_path))
                        });
                    let legacy_abs = Path::new(&rec.firmware_path).is_absolute()
                        || Path::new(&rec.ui_path).is_absolute();
                    legacy_entries.push((rec.id, rec.project_name, root, legacy_abs));
                }
                "valid".to_string()
            }
            Err(err) => format!("invalid: {err}"),
        }
    };

    let mut versioned_entries: Vec<(String, PathBuf)> = Vec::new();
    let mut versioned_schema_version: Option<u32> = None;
    let mut unresolved_legacy_count = 0usize;
    let versioned_status = if !versioned_exists {
        "missing".to_string()
    } else {
        match fs::read_to_string(versioned_path)
            .map_err(|e| e.to_string())
            .and_then(|raw| serde_json::from_str::<Value>(&raw).map_err(|e| e.to_string()))
        {
            Ok(val) => {
                versioned_schema_version = val
                    .get("schema_version")
                    .and_then(Value::as_u64)
                    .map(|v| v as u32);
                unresolved_legacy_count = val
                    .get("unresolved_legacy")
                    .and_then(Value::as_array)
                    .map(Vec::len)
                    .unwrap_or(0);
                if versioned_schema_version != Some(1) {
                    format!("unsupported_schema ({:?})", versioned_schema_version)
                } else if let Some(arr) = val.get("projects").and_then(Value::as_array) {
                    for item in arr {
                        let id = item
                            .get("id")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let root = item
                            .get("root")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        if !id.is_empty() || !root.is_empty() {
                            versioned_entries.push((id, PathBuf::from(root)));
                        }
                    }
                    "valid".to_string()
                } else {
                    "invalid: missing projects array".to_string()
                }
            }
            Err(err) => format!("invalid: {err}"),
        }
    };

    struct MergedRow {
        id: String,
        name: String,
        root: PathBuf,
        source: String,
        legacy_abs: bool,
    }

    // Merge by `(id, normalized_location_key)` while detecting duplicate UUIDs across locations.
    let mut id_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut merged: BTreeMap<(String, String), MergedRow> = BTreeMap::new();

    for (id, name, root, legacy_abs) in &legacy_entries {
        let loc = location_key(&display_path(root));
        let key = (id.clone(), loc);
        merged.insert(
            key,
            MergedRow {
                id: id.clone(),
                name: name.clone(),
                root: root.clone(),
                source: "legacy_registry".into(),
                legacy_abs: *legacy_abs,
            },
        );
    }

    for (id, root) in &versioned_entries {
        let loc = location_key(&display_path(root));
        let key = (id.clone(), loc);
        if let Some(existing) = merged.get_mut(&key) {
            existing.source = "both".into();
        } else {
            let inferred_name = root
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "(unnamed)".into());
            merged.insert(
                key,
                MergedRow {
                    id: id.clone(),
                    name: inferred_name,
                    root: root.clone(),
                    source: "versioned_index".into(),
                    legacy_abs: false,
                },
            );
        }
    }

    for row in merged.values() {
        if !row.id.is_empty() {
            *id_counts.entry(row.id.clone()).or_insert(0) += 1;
        }
    }
    let duplicate_set: BTreeSet<String> = id_counts
        .iter()
        .filter(|(_, count)| **count > 1)
        .map(|(id, _)| id.clone())
        .collect();

    let mut entries = Vec::new();
    let mut missing_count = 0usize;
    let mut invalid_count = 0usize;

    for MergedRow {
        id,
        name,
        root,
        source,
        legacy_abs,
    } in merged.into_values()
    {
        let exists = root.is_dir();
        let cfg_path = root.join(".pinora").join("project_config.json");
        let has_pinora_toml = root.join("pinora.toml").is_file();

        let (project_config_schema, resolved_name, cfg_valid, cfg_note) = if !exists {
            (
                "missing_config".to_string(),
                name.clone(),
                false,
                Some("Project directory is missing on disk.".into()),
            )
        } else if !cfg_path.is_file() {
            (
                "missing_config".to_string(),
                name.clone(),
                false,
                Some("Missing `.pinora/project_config.json`.".into()),
            )
        } else {
            match fs::read_to_string(&cfg_path)
                .ok()
                .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            {
                Some(val) => {
                    let pname = val
                        .get("project_name")
                        .and_then(Value::as_str)
                        .unwrap_or(&name)
                        .to_string();
                    match val.get("schema_version").and_then(Value::as_u64) {
                        Some(2) => ("v2_components".to_string(), pname, true, None),
                        None | Some(1) => ("v1_flat".to_string(), pname, true, None),
                        Some(other) => (
                            "invalid_config".to_string(),
                            pname,
                            false,
                            Some(format!(
                                "Unsupported project config schema_version {other}."
                            )),
                        ),
                    }
                }
                None => (
                    "invalid_config".to_string(),
                    name.clone(),
                    false,
                    Some("Malformed `.pinora/project_config.json`.".into()),
                ),
            }
        };

        let uuid_ok = uuid::Uuid::parse_str(&id).is_ok();
        let is_dup = duplicate_set.contains(&id);

        let status = if !exists {
            missing_count += 1;
            "missing"
        } else if !uuid_ok || !cfg_valid {
            invalid_count += 1;
            "invalid"
        } else if is_dup {
            "duplicate_id"
        } else if legacy_abs {
            "legacy_absolute"
        } else {
            "ok"
        };

        let studio_project_key = if exists && uuid_ok {
            Some(format!("{id}|{}", location_key(&display_path(&root))))
        } else {
            None
        };

        let note = if is_dup {
            Some("Duplicate project UUID appears at multiple paths.".into())
        } else if !uuid_ok {
            Some("Invalid UUID format in registry entry.".into())
        } else {
            cfg_note
        };

        entries.push(CliRegistryEntry {
            id,
            name: resolved_name,
            root: display_path(&root),
            source,
            status: status.into(),
            project_config_schema,
            project_config_path: cfg_path.is_file().then(|| display_path(&cfg_path)),
            has_pinora_toml,
            studio_project_key,
            note,
        });
    }

    let duplicate_ids: Vec<String> = duplicate_set.into_iter().collect();
    let consistency_summary = if !legacy_exists && !versioned_exists {
        "No Pinora project registry files exist yet on this machine.".into()
    } else if legacy_status.starts_with("invalid") || versioned_status.starts_with("invalid") {
        "One or more CLI registry files contain invalid JSON; originals preserved untouched.".into()
    } else if !duplicate_ids.is_empty() || missing_count > 0 || invalid_count > 0 {
        format!(
            "{} total entries ({} missing, {} invalid, {} duplicate UUIDs).",
            entries.len(),
            missing_count,
            invalid_count,
            duplicate_ids.len()
        )
    } else {
        format!(
            "{} healthy registered project{} across active CLI registries.",
            entries.len(),
            if entries.len() == 1 { "" } else { "s" }
        )
    };

    CliRegistryInfo {
        pinora_home_override,
        legacy_registry_path: display_path(legacy_path),
        legacy_registry_exists: legacy_exists,
        legacy_registry_status: legacy_status,
        legacy_entry_count: legacy_entries.len(),
        versioned_index_path: display_path(versioned_path),
        versioned_index_exists: versioned_exists,
        versioned_index_status: versioned_status,
        versioned_schema_version,
        versioned_entry_count: versioned_entries.len(),
        unresolved_legacy_count,
        duplicate_ids,
        missing_count,
        invalid_count,
        entries,
        consistency_summary,
    }
}
