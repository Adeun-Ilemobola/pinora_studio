use crate::{
    config::display_path,
    store::Store,
    studio_models::{StorageMigrationReport, StudioDiagnosticItem, StudioStorageInfo},
};
use std::{fs, path::Path};

/// Safe, read-only inspection of Studio's application storage, backups, locks, and migration state.
/// Never deletes, repairs, or exposes raw user notes/tasks/settings contents.
pub fn inspect_storage(
    store: &Store,
    log_dir: Option<&Path>,
    pinora_studio_home_override: bool,
    migration: &StorageMigrationReport,
    cache_summary: Vec<String>,
) -> StudioStorageInfo {
    let active_store_path = display_path(&store.path);
    let app_data_dir = store
        .path
        .parent()
        .map(display_path)
        .unwrap_or_else(|| active_store_path.clone());
    let backup_path_buf = store.path.with_extension("json.bak");
    let backup_exists = backup_path_buf.is_file();
    let store_lock_present = store.path.with_extension("lock").exists();
    let runner_lock_present = store.path.with_extension("runner.lock").exists();

    let mut diagnostics: Vec<StudioDiagnosticItem> = Vec::new();
    let mut store_size_bytes: Option<u64> = None;
    let mut schema_version: Option<u32> = None;

    let store_status = if !store.path.exists() {
        "missing".to_string()
    } else {
        match fs::metadata(&store.path) {
            Ok(meta) => {
                store_size_bytes = Some(meta.len());
                match store.read() {
                    Ok(parsed) => {
                        schema_version = Some(parsed.schema_version);
                        "valid".to_string()
                    }
                    Err(err) => {
                        let msg = err.to_string();
                        let status = if msg.contains("Unsupported Studio store version") {
                            "unsupported_schema"
                        } else {
                            "corrupt"
                        };
                        diagnostics.push(StudioDiagnosticItem {
                            id: "storage:store-invalid".into(),
                            severity: "error".into(),
                            category: "storage".into(),
                            title: "Studio store validation failed".into(),
                            detail: msg,
                        });
                        status.to_string()
                    }
                }
            }
            Err(e) => {
                diagnostics.push(StudioDiagnosticItem {
                    id: "storage:stat-error".into(),
                    severity: "error".into(),
                    category: "storage".into(),
                    title: "Cannot inspect Studio store metadata".into(),
                    detail: e.to_string(),
                });
                "error".to_string()
            }
        }
    };

    if store_lock_present {
        diagnostics.push(StudioDiagnosticItem {
            id: "storage:store-lock".into(),
            severity: "info".into(),
            category: "storage".into(),
            title: "Store lock file present (studio.lock)".into(),
            detail: "Presence of studio.lock indicates an active save or a retained crash lock. Do not delete while another Studio instance is running.".into(),
        });
    }
    if runner_lock_present {
        diagnostics.push(StudioDiagnosticItem {
            id: "storage:runner-lock".into(),
            severity: "info".into(),
            category: "storage".into(),
            title: "Runner lock file present (studio.runner.lock)".into(),
            detail: "Presence of studio.runner.lock indicates an active CLI job or a retained lock after an abrupt crash. Inspect running processes before manual recovery.".into(),
        });
    }
    if migration.requires_user_action {
        diagnostics.push(StudioDiagnosticItem {
            id: format!("storage:migration:{}", migration.status),
            severity: if matches!(
                migration.status.as_str(),
                "legacy_corrupt" | "destination_corrupt" | "error"
            ) {
                "error".into()
            } else {
                "warning".into()
            },
            category: "storage".into(),
            title: format!(
                "Legacy storage migration: {}",
                migration.status.replace('_', " ")
            ),
            detail: migration.detail.clone(),
        });
    }

    StudioStorageInfo {
        app_data_dir,
        active_store_path,
        legacy_data_dir: migration.legacy_dir.clone(),
        pinora_studio_home_override,
        schema_version,
        store_status,
        store_size_bytes,
        backup_path: display_path(&backup_path_buf),
        backup_exists,
        store_lock_present,
        runner_lock_present,
        log_dir: log_dir.map(display_path),
        migration: migration.clone(),
        cache_summary,
        diagnostics,
    }
}
