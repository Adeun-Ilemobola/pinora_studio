use pinora_studio_lib::{
    config::RuntimeCapabilities,
    models::{ProjectMetadata, ProjectTask, Settings, StudioStore},
    services::{
        cli::CliManager,
        repositories::RepositoryManager,
        studio::{
            build_info::{embedded_build_metadata, evaluate_version_alignment},
            diagnostics::{build_diagnostic_export, redact_diagnostic_text},
            migration::{
                derive_legacy_data_dir, migrate_legacy_data_dir, resolve_app_data_with_migration,
                CURRENT_APP_IDENTIFIER, LEGACY_APP_IDENTIFIER,
            },
            storage::inspect_storage,
            StudioManager,
        },
        template::TemplateManager,
    },
    store::Store,
    studio_models::StorageMigrationReport,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct Scratch(PathBuf);
impl Scratch {
    fn new(tag: &str) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "pinora-studio-p09-{tag}-{}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(fs::canonicalize(&dir).unwrap_or(dir))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sample_store_with_user_data(notes: &str, theme: &str) -> Vec<u8> {
    let mut store = StudioStore {
        schema_version: 1,
        settings: Settings {
            cli_path: "C:/custom/pinora.exe".into(),
            template_path: String::new(),
            theme: theme.into(),
            view: "list".into(),
            repositories: Default::default(),
        },
        catalog: vec![],
        metadata: Default::default(),
        history: vec![],
    };
    store.metadata.insert(
        "11111111-1111-4111-8111-111111111111|c:/dev/bench".into(),
        ProjectMetadata {
            favorite: true,
            group: "Hardware Bench".into(),
            tags: vec!["esp32".into(), "gpui".into()],
            notes: notes.into(),
            tasks: vec![ProjectTask {
                id: "t-1".into(),
                title: "Verify SPI pins".into(),
                status: "doing".into(),
                milestone: "Rev A".into(),
            }],
        },
    );
    serde_json::to_vec_pretty(&store).unwrap()
}

#[test]
fn legacy_storage_migration_covers_all_safe_and_conflict_scenarios() {
    // 1. Legacy directory only + existing backup + schema-v1 metadata preservation.
    {
        let s = Scratch::new("mig-legacy-only");
        let legacy = s.0.join(LEGACY_APP_IDENTIFIER);
        let target = s.0.join(CURRENT_APP_IDENTIFIER);
        fs::create_dir_all(&legacy).unwrap();
        let bytes = sample_store_with_user_data("Preserve secret bench notes", "light");
        let bak_bytes = sample_store_with_user_data("Older backup notes", "dark");
        fs::write(legacy.join("studio.json"), &bytes).unwrap();
        fs::write(legacy.join("studio.json.bak"), &bak_bytes).unwrap();
        // Simulate interrupted previous migration temp file.
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("studio.migrate.tmp"), b"partial").unwrap();

        assert_eq!(
            derive_legacy_data_dir(&target).as_deref(),
            Some(legacy.as_path())
        );
        let report = migrate_legacy_data_dir(&legacy, &target);
        assert_eq!(report.status, "migrated");
        assert!(!report.requires_user_action);
        assert!(report.backup_copied);
        // Target received exact validated store & backup, NO lock files retained, legacy untouched.
        assert_eq!(fs::read(target.join("studio.json")).unwrap(), bytes);
        assert_eq!(fs::read(target.join("studio.json.bak")).unwrap(), bak_bytes);
        assert!(legacy.join("studio.json").is_file());
        assert!(!target.join("studio.lock").exists());
        assert!(!target.join("studio.runner.lock").exists());
        assert!(!target.join("studio.migrate.tmp").exists());

        // Verify schema-v1 user metadata survived cleanly via Store::read().
        let loaded = Store::new(target.join("studio.json")).read().unwrap();
        assert_eq!(loaded.settings.theme, "light");
        assert_eq!(loaded.settings.view, "list");
        let meta = loaded
            .metadata
            .get("11111111-1111-4111-8111-111111111111|c:/dev/bench")
            .unwrap();
        assert!(meta.favorite);
        assert_eq!(meta.group, "Hardware Bench");
        assert_eq!(meta.notes, "Preserve secret bench notes");
        assert_eq!(meta.tasks.len(), 1);

        // Repeated startup is idempotent even after user edits target studio.json.
        let r2 = migrate_legacy_data_dir(&legacy, &target);
        assert_eq!(r2.status, "already_synced");
        Store::new(target.join("studio.json"))
            .update(|d| {
                d.settings.theme = "dark".into();
                Ok(())
            })
            .unwrap();
        let r3 = migrate_legacy_data_dir(&legacy, &target);
        assert_eq!(r3.status, "already_synced");
        assert!(!r3.requires_user_action);

        // External unexpected mutation to legacy store after migration triggers honest conflict.
        fs::write(
            legacy.join("studio.json"),
            sample_store_with_user_data("External legacy write", "light"),
        )
        .unwrap();
        let r4 = migrate_legacy_data_dir(&legacy, &target);
        assert_eq!(r4.status, "conflict");
        assert!(r4.requires_user_action);
    }

    // 2. New directory only & neither directory exists.
    {
        let s = Scratch::new("mig-new-and-fresh");
        let legacy = s.0.join(LEGACY_APP_IDENTIFIER);
        let target = s.0.join(CURRENT_APP_IDENTIFIER);
        let r_fresh = migrate_legacy_data_dir(&legacy, &target);
        assert_eq!(r_fresh.status, "not_needed");
        assert!(!target.exists());

        fs::create_dir_all(&target).unwrap();
        fs::write(
            target.join("studio.json"),
            sample_store_with_user_data("Only new", "dark"),
        )
        .unwrap();
        let r_new = migrate_legacy_data_dir(&legacy, &target);
        assert_eq!(r_new.status, "not_needed");
    }

    // 3. Both directories contain identical data -> already_synced without overwriting.
    {
        let s = Scratch::new("mig-identical");
        let legacy = s.0.join(LEGACY_APP_IDENTIFIER);
        let target = s.0.join(CURRENT_APP_IDENTIFIER);
        fs::create_dir_all(&legacy).unwrap();
        fs::create_dir_all(&target).unwrap();
        let bytes = sample_store_with_user_data("Identical", "dark");
        fs::write(legacy.join("studio.json"), &bytes).unwrap();
        fs::write(target.join("studio.json"), &bytes).unwrap();
        let r = migrate_legacy_data_dir(&legacy, &target);
        assert_eq!(r.status, "already_synced");
        assert!(!r.requires_user_action);
    }

    // 4. Both directories contain different valid data (no receipt) -> conflict, preserve both.
    {
        let s = Scratch::new("mig-conflict");
        let legacy = s.0.join(LEGACY_APP_IDENTIFIER);
        let target = s.0.join(CURRENT_APP_IDENTIFIER);
        fs::create_dir_all(&legacy).unwrap();
        fs::create_dir_all(&target).unwrap();
        let legacy_bytes = sample_store_with_user_data("Legacy independent", "light");
        let target_bytes = sample_store_with_user_data("New independent", "dark");
        fs::write(legacy.join("studio.json"), &legacy_bytes).unwrap();
        fs::write(target.join("studio.json"), &target_bytes).unwrap();

        let r = migrate_legacy_data_dir(&legacy, &target);
        assert_eq!(r.status, "conflict");
        assert!(r.requires_user_action);
        assert_eq!(fs::read(legacy.join("studio.json")).unwrap(), legacy_bytes);
        assert_eq!(fs::read(target.join("studio.json")).unwrap(), target_bytes);
    }

    // 5. Corrupt legacy data & corrupt destination data -> never overwritten or silently replaced.
    {
        let s = Scratch::new("mig-corrupt");
        let legacy = s.0.join(LEGACY_APP_IDENTIFIER);
        let target = s.0.join(CURRENT_APP_IDENTIFIER);
        fs::create_dir_all(&legacy).unwrap();
        fs::write(legacy.join("studio.json"), b"{corrupt legacy").unwrap();
        let r_leg = migrate_legacy_data_dir(&legacy, &target);
        assert_eq!(r_leg.status, "legacy_corrupt");
        assert!(r_leg.requires_user_action);
        assert!(!target.join("studio.json").exists());
        assert_eq!(
            fs::read(legacy.join("studio.json")).unwrap(),
            b"{corrupt legacy"
        );

        // Now valid legacy + corrupt destination.
        fs::write(
            legacy.join("studio.json"),
            sample_store_with_user_data("Valid legacy", "dark"),
        )
        .unwrap();
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("studio.json"), b"{corrupt dest").unwrap();
        let r_dst = migrate_legacy_data_dir(&legacy, &target);
        assert_eq!(r_dst.status, "destination_corrupt");
        assert!(r_dst.requires_user_action);
        assert_eq!(
            fs::read(target.join("studio.json")).unwrap(),
            b"{corrupt dest"
        );
    }

    // 6. Active lock files in legacy or target -> deferred cleanly, never copied.
    {
        let s = Scratch::new("mig-locked");
        let legacy = s.0.join(LEGACY_APP_IDENTIFIER);
        let target = s.0.join(CURRENT_APP_IDENTIFIER);
        fs::create_dir_all(&legacy).unwrap();
        fs::write(
            legacy.join("studio.json"),
            sample_store_with_user_data("Locked legacy", "dark"),
        )
        .unwrap();
        fs::write(legacy.join("studio.runner.lock"), b"pid=999").unwrap();
        let r = migrate_legacy_data_dir(&legacy, &target);
        assert_eq!(r.status, "locked");
        assert!(r.requires_user_action);
        assert!(!target.join("studio.json").exists());
        assert!(!target.join("studio.runner.lock").exists());
    }

    // 7. Explicit PINORA_STUDIO_HOME override skips migration completely.
    {
        let s = Scratch::new("mig-override");
        let legacy = s.0.join(LEGACY_APP_IDENTIFIER);
        let default_target = s.0.join(CURRENT_APP_IDENTIFIER);
        let custom_home = s.0.join("custom-override");
        fs::create_dir_all(&legacy).unwrap();
        fs::write(
            legacy.join("studio.json"),
            sample_store_with_user_data("Should stay untouched", "dark"),
        )
        .unwrap();
        let (resolved, report) =
            resolve_app_data_with_migration(default_target.clone(), Some(custom_home.clone()));
        assert_eq!(resolved, custom_home);
        assert_eq!(report.status, "override_active");
        assert!(!default_target.join("studio.json").exists());
    }

    // 8. Destination path blocked by a regular file (permission/creation error) leaves legacy intact.
    {
        let s = Scratch::new("mig-blocked-dest");
        let legacy = s.0.join(LEGACY_APP_IDENTIFIER);
        let target = s.0.join(CURRENT_APP_IDENTIFIER);
        fs::create_dir_all(&legacy).unwrap();
        let bytes = sample_store_with_user_data("Unwritable target", "dark");
        fs::write(legacy.join("studio.json"), &bytes).unwrap();
        // Blocking file where target directory would be created triggers safe error.
        fs::write(&target, b"not a dir").unwrap();
        let r = migrate_legacy_data_dir(&legacy, &target);
        assert_eq!(r.status, "error");
        assert!(r.requires_user_action);
        assert_eq!(fs::read(legacy.join("studio.json")).unwrap(), bytes);
    }
}

#[test]
fn embedded_build_metadata_version_alignment_health_storage_and_redacted_export() {
    let build = embedded_build_metadata();
    assert_eq!(build.app_name, "Pinora Studio");
    assert_eq!(build.version, "0.1.0");
    assert!(!build.profile.is_empty());
    assert!(!build.target.is_empty());
    assert!(build.build_timestamp.ends_with('Z'));
    // Must never embed personal Windows/Unix home directories into build metadata.
    if let Some(home) = dirs::home_dir() {
        let home_str = home.to_string_lossy();
        let serialized = serde_json::to_string(&build).unwrap();
        assert!(
            !serialized.contains(home_str.as_ref()),
            "Embedded build metadata must not leak home path"
        );
    }

    // Inspect Studio snapshot against isolated store with uncached Template & CLI managers.
    let s = Scratch::new("studio-diag");
    let store = Store::new(s.0.join("studio.json"));
    fs::write(
        &store.path,
        sample_store_with_user_data("PRIVATE_USER_NOTE_DO_NOT_EXPORT", "dark"),
    )
    .unwrap();
    let repos = RepositoryManager::default();
    let template = TemplateManager::default();
    let cli = CliManager::default();
    let migration = StorageMigrationReport {
        status: "override_active".into(),
        legacy_dir: None,
        target_dir: s.0.display().to_string(),
        detail: "Isolated test".into(),
        requires_user_action: false,
        backup_copied: false,
    };
    let studio = StudioManager::new(None, true, migration.clone());
    let snap = studio
        .inspect(
            &store,
            &repos,
            &template,
            &cli,
            &RuntimeCapabilities::current(),
            false,
            false,
        )
        .unwrap();

    // Uncached subsystems must honestly report `not_inspected`, NEVER fake `healthy`!
    let tpl_health = snap
        .health
        .iter()
        .find(|h| h.id == "pinora_template")
        .unwrap();
    assert_eq!(tpl_health.status, "not_inspected");
    let cli_src_health = snap
        .health
        .iter()
        .find(|h| h.id == "pinora_cli_source")
        .unwrap();
    assert_eq!(cli_src_health.status, "not_inspected");
    let gh_health = snap.health.iter().find(|h| h.id == "github").unwrap();
    assert_eq!(gh_health.status, "not_inspected");

    // Storage inspection reports valid schema v1 without mutating or deleting anything.
    let storage = inspect_storage(&store, None, true, &migration, vec![]);
    assert_eq!(storage.store_status, "valid");
    assert_eq!(storage.schema_version, Some(1));
    assert!(!storage.store_lock_present);
    assert!(!storage.runner_lock_present);

    // Version alignment against a synthetic older build vs local checkout.
    let mut older_build = build.clone();
    older_build.git_sha = Some("0000000000000000000000000000000000000000".into());
    older_build.git_short_sha = Some("0000000".into());
    if snap.studio_repo.local.root.is_some() && snap.studio_repo.local.head_commit.is_some() {
        let older_align = evaluate_version_alignment(&older_build, &snap.studio_repo);
        assert_eq!(older_align.comparison_status, "running_older_build");
    }

    // Diagnostic export redaction (Markdown & JSON): excludes user notes/tasks & redacts tokens/home.
    let md_redacted = build_diagnostic_export(&snap, "markdown", false);
    assert_eq!(md_redacted.format, "markdown");
    assert!(!md_redacted.include_local_paths);
    assert!(!md_redacted
        .content
        .contains("PRIVATE_USER_NOTE_DO_NOT_EXPORT"));
    assert!(!md_redacted.content.contains("Verify SPI pins"));

    let json_redacted = build_diagnostic_export(&snap, "json", false);
    assert_eq!(json_redacted.format, "json");
    let parsed: serde_json::Value = serde_json::from_str(&json_redacted.content).unwrap();
    assert_eq!(parsed["report_schema"], 1);
    assert_eq!(parsed["redacted_home_paths"], true);
    assert!(!json_redacted
        .content
        .contains("PRIVATE_USER_NOTE_DO_NOT_EXPORT"));

    // Direct redaction helper tests: strips GitHub tokens & personal home paths.
    let raw = "Error at C:\\Users\\Alice\\studio.json with token ghp_1234567890SECRET and github_pat_ABCDEF";
    let cleaned = redact_diagnostic_text(raw, Some("C:\\Users\\Alice"), false);
    assert!(!cleaned.contains("Alice"));
    assert!(!cleaned.contains("1234567890SECRET"));
    assert!(!cleaned.contains("ABCDEF"));
    assert!(cleaned.contains("<HOME>"));
    assert!(cleaned.contains("<redacted-token>"));

    // Opt-in local paths preserves home path while STILL stripping tokens!
    let with_paths = redact_diagnostic_text(raw, Some("C:\\Users\\Alice"), true);
    assert!(with_paths.contains("Alice"));
    assert!(!with_paths.contains("1234567890SECRET"));

    // Path traversal blocked on open_studio_path.
    assert!(studio
        .open_studio_path(&store, &repos, "storage", "../outside", false)
        .is_err());
    let _ = Path::new(&storage.active_store_path);
}
