use crate::{config::display_path, models::StudioStore, studio_models::StorageMigrationReport};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

pub const LEGACY_APP_IDENTIFIER: &str = "com.adeun.pinora_studio";
pub const CURRENT_APP_IDENTIFIER: &str = "com.adeun.pinora-studio";
const MAX_STORE_BYTES: u64 = 16 * 1024 * 1024;
const MIGRATION_RECEIPT_FILE: &str = ".migrated-from-legacy";

fn fnv1a64_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{:016x}:{}", hash, bytes.len())
}

struct ExclusiveLockGuard(PathBuf);
impl ExclusiveLockGuard {
    fn try_acquire(path: PathBuf) -> std::io::Result<Self> {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        let _ = writeln!(f, "pid={}:migration", std::process::id());
        let _ = f.sync_all();
        Ok(Self(path))
    }
}
impl Drop for ExclusiveLockGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Computes the legacy application data directory (`com.adeun.pinora_studio`) alongside
/// Tauri's resolved `target_dir` (`com.adeun.pinora-studio`).
pub fn derive_legacy_data_dir(target_dir: &Path) -> Option<PathBuf> {
    let parent = target_dir.parent()?;
    let leaf = target_dir.file_name()?.to_string_lossy();
    if leaf.eq_ignore_ascii_case(LEGACY_APP_IDENTIFIER) {
        return None;
    }
    Some(parent.join(LEGACY_APP_IDENTIFIER))
}

fn validate_store_bytes(bytes: &[u8]) -> Result<(StudioStore, serde_json::Value), String> {
    let raw_val: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| format!("Invalid JSON: {e}"))?;
    let store: StudioStore =
        serde_json::from_value(raw_val.clone()).map_err(|e| format!("Invalid store shape: {e}"))?;
    if store.schema_version != 1 {
        return Err(format!(
            "Unsupported studio.json schema_version {} (expected 1)",
            store.schema_version
        ));
    }
    Ok((store, raw_val))
}

fn read_bounded(path: &Path) -> Result<Vec<u8>, String> {
    let meta =
        fs::symlink_metadata(path).map_err(|e| format!("Cannot stat {}: {e}", path.display()))?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err(format!("{} is not a regular file", path.display()));
    }
    if meta.len() > MAX_STORE_BYTES {
        return Err(format!(
            "{} exceeds {} MiB safety limit",
            path.display(),
            MAX_STORE_BYTES / (1024 * 1024)
        ));
    }
    fs::read(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))
}

fn atomic_write_bytes(dest: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = dest.with_extension("migrate.tmp");
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&tmp)
        .map_err(|e| {
            format!(
                "Cannot create temporary migration file {}: {e}",
                tmp.display()
            )
        })?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|e| format!("Cannot write temporary migration file: {e}"))?;
    drop(file);
    #[cfg(windows)]
    if dest.exists() {
        let _ = fs::remove_file(dest);
    }
    fs::rename(&tmp, dest).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!(
            "Cannot finalize atomic migration file {}: {e}",
            dest.display()
        )
    })
}

/// Performs a validated, non-destructive, lock-aware, atomic, idempotent migration from
/// `legacy_dir/studio.json` to `target_dir/studio.json`.
///
/// Guarantees:
/// - Never runs when `pinora_studio_home_override` is true (caller passes override status).
/// - Never copies `.lock` files (`studio.lock`, `studio.runner.lock`).
/// - Never overwrites valid destination data with conflicting legacy data.
/// - Never deletes `legacy_dir`.
/// - Preserves valid `studio.json.bak` backups.
pub fn migrate_legacy_data_dir(legacy_dir: &Path, target_dir: &Path) -> StorageMigrationReport {
    let legacy_disp = display_path(legacy_dir);
    let target_disp = display_path(target_dir);
    let legacy_store = legacy_dir.join("studio.json");
    let target_store = target_dir.join("studio.json");

    if !legacy_store.exists() {
        return StorageMigrationReport {
            status: "not_needed".into(),
            legacy_dir: legacy_dir.exists().then_some(legacy_disp),
            target_dir: target_disp,
            detail: "No legacy com.adeun.pinora_studio store detected; using current application data directory.".into(),
            requires_user_action: false,
            backup_copied: false,
        };
    }

    // Refuse migration if any store or runner lock is active in either directory.
    for lock_path in [
        legacy_dir.join("studio.lock"),
        legacy_dir.join("studio.runner.lock"),
        target_dir.join("studio.lock"),
        target_dir.join("studio.runner.lock"),
    ] {
        if lock_path.exists() {
            return StorageMigrationReport {
                status: "locked".into(),
                legacy_dir: Some(legacy_disp),
                target_dir: target_disp,
                detail: format!(
                    "Deferred legacy data migration because an active or retained lock exists at {}. No files were modified.",
                    display_path(&lock_path)
                ),
                requires_user_action: true,
                backup_copied: false,
            };
        }
    }

    // Read and validate legacy studio.json before any target writes.
    let legacy_bytes = match read_bounded(&legacy_store) {
        Ok(b) => b,
        Err(err) => {
            return StorageMigrationReport {
                status: "legacy_corrupt".into(),
                legacy_dir: Some(legacy_disp),
                target_dir: target_disp,
                detail: format!(
                    "Cannot read legacy studio.json ({err}). Original legacy data preserved untouched."
                ),
                requires_user_action: true,
                backup_copied: false,
            };
        }
    };
    let (_, legacy_json) = match validate_store_bytes(&legacy_bytes) {
        Ok(parsed) => parsed,
        Err(err) => {
            return StorageMigrationReport {
                status: "legacy_corrupt".into(),
                legacy_dir: Some(legacy_disp),
                target_dir: target_disp,
                detail: format!(
                    "Legacy studio.json failed validation ({err}). Studio refused to migrate corrupt data; original preserved untouched."
                ),
                requires_user_action: true,
                backup_copied: false,
            };
        }
    };
    let legacy_fp = fnv1a64_hex(&legacy_bytes);

    // Case A: Target store already exists — check validity, receipt, and equality.
    if target_store.exists() {
        let target_bytes = match read_bounded(&target_store) {
            Ok(b) => b,
            Err(err) => {
                return StorageMigrationReport {
                    status: "destination_corrupt".into(),
                    legacy_dir: Some(legacy_disp),
                    target_dir: target_disp,
                    detail: format!(
                        "Destination studio.json cannot be read ({err}). Neither directory was overwritten."
                    ),
                    requires_user_action: true,
                    backup_copied: false,
                };
            }
        };
        let (_, target_json) = match validate_store_bytes(&target_bytes) {
            Ok(parsed) => parsed,
            Err(err) => {
                return StorageMigrationReport {
                    status: "destination_corrupt".into(),
                    legacy_dir: Some(legacy_disp),
                    target_dir: target_disp,
                    detail: format!(
                        "Destination studio.json failed validation ({err}). Studio preserved both stores without overwriting."
                    ),
                    requires_user_action: true,
                    backup_copied: false,
                };
            }
        };

        if legacy_json == target_json {
            return StorageMigrationReport {
                status: "already_synced".into(),
                legacy_dir: Some(legacy_disp),
                target_dir: target_disp,
                detail: "Legacy and current studio.json contain identical validated data. Legacy archive retained untouched.".into(),
                requires_user_action: false,
                backup_copied: false,
            };
        }

        // Check migration receipt: if this exact legacy bytes fingerprint was previously migrated,
        // differences reflect normal post-migration edits in the new directory, not a conflict.
        let receipt_path = target_dir.join(MIGRATION_RECEIPT_FILE);
        if let Ok(receipt) = fs::read_to_string(&receipt_path) {
            if receipt.trim() == legacy_fp {
                return StorageMigrationReport {
                    status: "already_synced".into(),
                    legacy_dir: Some(legacy_disp),
                    target_dir: target_disp,
                    detail: "Legacy data was already migrated cleanly; active writes continue in the new directory while the legacy archive remains untouched.".into(),
                    requires_user_action: false,
                    backup_copied: false,
                };
            }
        }

        return StorageMigrationReport {
            status: "conflict".into(),
            legacy_dir: Some(legacy_disp),
            target_dir: target_disp,
            detail: "Both legacy (com.adeun.pinora_studio) and current (com.adeun.pinora-studio) directories contain valid but different studio.json stores. Studio preserved both without merging or overwriting; active reads/writes use the current directory.".into(),
            requires_user_action: true,
            backup_copied: false,
        };
    }

    // Case B: Legacy store valid & target store does not exist — perform safe atomic copy.
    if let Err(e) = fs::create_dir_all(target_dir) {
        return StorageMigrationReport {
            status: "error".into(),
            legacy_dir: Some(legacy_disp),
            target_dir: target_disp,
            detail: format!("Cannot create target application data directory: {e}"),
            requires_user_action: true,
            backup_copied: false,
        };
    }

    // Acquire exclusive lock in target_dir during migration; never copy legacy lock files.
    let _lock = match ExclusiveLockGuard::try_acquire(target_dir.join("studio.lock")) {
        Ok(guard) => guard,
        Err(e) => {
            return StorageMigrationReport {
                status: "locked".into(),
                legacy_dir: Some(legacy_disp),
                target_dir: target_disp,
                detail: format!("Cannot acquire migration lock in target directory: {e}"),
                requires_user_action: true,
                backup_copied: false,
            };
        }
    };

    // Double-check after acquiring the exclusive lock so concurrent startup instances
    // never overwrite a store created while waiting for the lock.
    if target_store.exists() {
        drop(_lock);
        return migrate_legacy_data_dir(legacy_dir, target_dir);
    }

    // Clean any interrupted partial temp artifact from a previous crashed migration.
    let _ = fs::remove_file(target_store.with_extension("migrate.tmp"));

    if let Err(err) = atomic_write_bytes(&target_store, &legacy_bytes) {
        return StorageMigrationReport {
            status: "error".into(),
            legacy_dir: Some(legacy_disp),
            target_dir: target_disp,
            detail: format!(
                "Legacy store migration failed safely ({err}). Legacy store unchanged."
            ),
            requires_user_action: true,
            backup_copied: false,
        };
    }

    // Copy valid studio.json.bak if present (non-fatal if absent).
    let mut backup_copied = false;
    let legacy_bak = legacy_dir.join("studio.json.bak");
    let target_bak = target_dir.join("studio.json.bak");
    if legacy_bak.is_file() && !target_bak.exists() {
        if let Ok(bak_bytes) = read_bounded(&legacy_bak) {
            if validate_store_bytes(&bak_bytes).is_ok()
                && atomic_write_bytes(&target_bak, &bak_bytes).is_ok()
            {
                backup_copied = true;
            }
        }
    }

    // Write idempotency receipt recording migrated legacy fingerprint.
    let _ = atomic_write_bytes(
        &target_dir.join(MIGRATION_RECEIPT_FILE),
        legacy_fp.as_bytes(),
    );

    StorageMigrationReport {
        status: "migrated".into(),
        legacy_dir: Some(legacy_disp),
        target_dir: target_disp,
        detail: if backup_copied {
            "Validated legacy studio.json and studio.json.bak were copied atomically to com.adeun.pinora-studio. The original legacy directory was preserved untouched.".into()
        } else {
            "Validated legacy studio.json was copied atomically to com.adeun.pinora-studio. The original legacy directory was preserved untouched.".into()
        },
        requires_user_action: false,
        backup_copied,
    }
}

/// Runs startup migration check respecting `PINORA_STUDIO_HOME`.
pub fn resolve_app_data_with_migration(
    default_app_data_dir: PathBuf,
    pinora_studio_home_override: Option<PathBuf>,
) -> (PathBuf, StorageMigrationReport) {
    if let Some(override_dir) = pinora_studio_home_override {
        let disp = display_path(&override_dir);
        return (
            override_dir,
            StorageMigrationReport {
                status: "override_active".into(),
                legacy_dir: None,
                target_dir: disp,
                detail:
                    "PINORA_STUDIO_HOME override is active; legacy identifier migration is skipped."
                        .into(),
                requires_user_action: false,
                backup_copied: false,
            },
        );
    }

    let report = match derive_legacy_data_dir(&default_app_data_dir) {
        Some(legacy_dir) => migrate_legacy_data_dir(&legacy_dir, &default_app_data_dir),
        None => StorageMigrationReport {
            status: "not_needed".into(),
            legacy_dir: None,
            target_dir: display_path(&default_app_data_dir),
            detail: "Running under legacy identifier path; no migration required.".into(),
            requires_user_action: false,
            backup_copied: false,
        },
    };
    (default_app_data_dir, report)
}
