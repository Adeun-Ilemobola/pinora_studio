//! Phase 04 stabilization integration tests verifying isolated Pinora Studio
//! workflows: discovery, registry contracts, rapid same-length cache
//! invalidation, Studio catalog removal, settings persistence, interrupted-run
//! recovery, external path normalization, and repeated controlled CLI runs.

use pinora_studio_lib::{
    config::{display_path, normalize_external_path},
    error::ErrorCode,
    models::{JobRequest, Operation, ProjectMetadata, Settings},
    services::{
        discovery,
        jobs::{Jobs, WorkerRequest},
        tools, workspace,
    },
    store::Store,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

static ENV_LOCK: Mutex<()> = Mutex::new(());

struct IsolatedEnv {
    root: PathBuf,
    pinora_home: PathBuf,
    studio_home: PathBuf,
    prev_pinora_home: Option<std::ffi::OsString>,
    _guard: std::sync::MutexGuard<'static, ()>,
}

impl IsolatedEnv {
    fn new() -> Self {
        let guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let root =
            std::env::temp_dir().join(format!("pinora-studio-stab-{}", uuid::Uuid::new_v4()));
        let pinora_home = root.join("pinora_home");
        let studio_home = root.join("studio_home");
        fs::create_dir_all(&pinora_home).unwrap();
        fs::create_dir_all(&studio_home).unwrap();

        let prev_pinora_home = std::env::var_os("PINORA_HOME");
        std::env::set_var("PINORA_HOME", &pinora_home);

        Self {
            root,
            pinora_home,
            studio_home,
            prev_pinora_home,
            _guard: guard,
        }
    }

    fn store(&self) -> Store {
        Store::new(self.studio_home.join("studio.json"))
    }

    fn registry_path(&self) -> PathBuf {
        self.pinora_home.join("esp_rust_projects.json")
    }

    fn write_registry(&self, content: &str) {
        fs::write(self.registry_path(), content).unwrap();
    }

    fn create_valid_pinora_project(
        &self,
        folder_name: &str,
        project_name: &str,
        id: &str,
    ) -> PathBuf {
        let proj = self.root.join("projects").join(folder_name);
        fs::create_dir_all(proj.join(".pinora")).unwrap();
        fs::create_dir_all(proj.join("Firmware/src/modules/actuators")).unwrap();
        fs::create_dir_all(proj.join("protocol")).unwrap();
        fs::create_dir_all(proj.join("UI/src/lib/Modules/Led")).unwrap();
        fs::write(
            proj.join("UI/src/lib/Modules/Led/index.ts"),
            "export const led = true;\n",
        )
        .unwrap();

        fs::write(
            proj.join(".pinora/project_config.json"),
            serde_json::json!({
                "project_name": project_name,
                "firmware_path": "Firmware",
                "ui_path": "UI",
                "id": id,
                "build_command": "cargo build",
                "flash_command": "espflash flash",
                "install_components": ["led"]
            })
            .to_string(),
        )
        .unwrap();
        fs::write(
            proj.join("Firmware/Cargo.toml"),
            "[package]\nname = \"fw\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        fs::write(
            proj.join("Firmware/src/modules/actuators/led.rs"),
            "// led module\n",
        )
        .unwrap();
        fs::write(
            proj.join("protocol/Cargo.toml"),
            "[package]\nname = \"protocol\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        fs::write(
            proj.join("UI/package.json"),
            serde_json::json!({ "name": "ui", "version": "0.8.0-alpha" }).to_string(),
        )
        .unwrap();
        fs::write(
            proj.join("justfile"),
            "build-firmware:\n\techo build\ncheck-all:\n\techo check\ntest:\n\techo test\ndev:\n\techo dev\n",
        )
        .unwrap();
        proj
    }
}

impl Drop for IsolatedEnv {
    fn drop(&mut self) {
        match &self.prev_pinora_home {
            Some(prev) => std::env::set_var("PINORA_HOME", prev),
            None => std::env::remove_var("PINORA_HOME"),
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn registry_entry(name: &str, id: &str, root: &Path) -> serde_json::Value {
    serde_json::json!({
        "project_name": name,
        "firmware_path": display_path(&root.join("Firmware")),
        "ui_path": display_path(&root.join("UI")),
        "id": id,
        "build_command": "cargo build",
        "flash_command": "espflash flash",
        "install_components": ["led"]
    })
}

#[test]
fn store_invalidates_rapid_same_length_external_edits_and_updates_fingerprint() {
    let env = IsolatedEnv::new();
    env.write_registry("[]");
    let store = env.store();

    store
        .update(|data| {
            data.settings.view = "grid".into();
            Ok(())
        })
        .unwrap();

    // Repeated reads without external modification must hit cache.
    let reads_before = store.disk_read_count();
    for _ in 0..5 {
        assert_eq!(store.read().unwrap().settings.view, "grid");
    }
    assert_eq!(store.disk_read_count(), reads_before);

    let fp_before = workspace::workspace_fingerprint(&store).unwrap();

    // Rapid same-length external overwrite ("grid" -> "list", exact same byte len).
    let raw = fs::read_to_string(&store.path).unwrap();
    let modified = raw.replacen("\"grid\"", "\"list\"", 1);
    assert_eq!(
        raw.len(),
        modified.len(),
        "Test requires identical byte length"
    );
    fs::write(&store.path, modified).unwrap();

    let fp_after = workspace::workspace_fingerprint(&store).unwrap();
    assert_ne!(
        fp_before.store_stamp, fp_after.store_stamp,
        "workspace_fingerprint must detect rapid same-length external overwrites"
    );
    assert_eq!(
        store.read().unwrap().settings.view,
        "list",
        "Store::read() must invalidate cache on rapid same-length external overwrites"
    );

    // Corrupt store fails closed without deleting original or backup.
    store
        .update(|data| {
            data.settings.theme = "light".into();
            Ok(())
        })
        .unwrap();
    let backup_path = store.path.with_extension("json.bak");
    assert!(backup_path.is_file());
    fs::write(&store.path, "{corrupted json").unwrap();
    let err = store.read().unwrap_err();
    assert_eq!(err.code, ErrorCode::StoreCorrupt);
    assert_eq!(fs::read_to_string(&store.path).unwrap(), "{corrupted json");
    assert!(backup_path.is_file());
}

#[test]
fn discovery_covers_valid_missing_invalid_duplicate_empty_malformed_and_focus_fingerprint() {
    let env = IsolatedEnv::new();
    let store = env.store();

    // 1. Empty registry.
    env.write_registry("[]");
    let empty_ws = discovery::load_workspace(&store).unwrap();
    assert!(empty_ws.projects.is_empty());
    assert!(empty_ws.registry_error.is_none());

    // 2. Malformed registry is preserved untouched and reported cleanly.
    let malformed = "[{\"broken\": true";
    env.write_registry(malformed);
    let broken_ws = discovery::load_workspace(&store).unwrap();
    assert!(broken_ws.registry_error.is_some());
    assert_eq!(fs::read_to_string(env.registry_path()).unwrap(), malformed);

    // 3. Valid, missing, invalid metadata, duplicate/copied UUIDs, and Studio-only import.
    let valid_id = uuid::Uuid::new_v4().to_string();
    let missing_id = uuid::Uuid::new_v4().to_string();
    let invalid_id = uuid::Uuid::new_v4().to_string();
    let dup_id = uuid::Uuid::new_v4().to_string();

    let valid_dir = env.create_valid_pinora_project("valid_proj", "valid_proj", &valid_id);
    let missing_dir = env.root.join("projects/does_not_exist");

    let invalid_dir = env.root.join("projects/invalid_meta");
    fs::create_dir_all(invalid_dir.join(".pinora")).unwrap();
    fs::write(
        invalid_dir.join(".pinora/project_config.json"),
        "{ invalid json",
    )
    .unwrap();

    let copy_a = env.create_valid_pinora_project("copy_a", "copied_proj", &dup_id);
    let copy_b = env.create_valid_pinora_project("copy_b", "copied_proj", &dup_id);

    let studio_only = env.root.join("projects/studio_only_folder");
    fs::create_dir_all(&studio_only).unwrap();

    let reg_json = serde_json::json!([
        registry_entry("valid_proj", &valid_id, &valid_dir),
        registry_entry("missing_proj", &missing_id, &missing_dir),
        registry_entry("invalid_meta", &invalid_id, &invalid_dir),
        registry_entry("copied_proj", &dup_id, &copy_a),
        registry_entry("copied_proj", &dup_id, &copy_b),
    ])
    .to_string();
    env.write_registry(&reg_json);

    let imported_key = workspace::import_project(&store, display_path(&studio_only)).unwrap();
    let ws = discovery::load_workspace(&store).unwrap();
    assert!(ws.registry_error.is_none());
    assert_eq!(ws.projects.len(), 6);

    let find = |name: &str| ws.projects.iter().find(|p| p.name == name).unwrap();
    assert_eq!(find("valid_proj").status, "ready");
    assert!(find("valid_proj").registered);
    assert_eq!(find("missing_proj").status, "missing");
    assert_eq!(find("invalid_meta").status, "invalid");

    let dupes: Vec<_> = ws.projects.iter().filter(|p| p.id == dup_id).collect();
    assert_eq!(dupes.len(), 2);
    assert_ne!(dupes[0].key, dupes[1].key);
    assert!(dupes.iter().all(|p| p.status == "duplicate"));

    let local = ws.projects.iter().find(|p| p.key == imported_key).unwrap();
    assert!(!local.registered);
    assert_eq!(local.kind, "folder");

    // 4. External registry edit changes workspace_fingerprint immediately.
    let fp1 = workspace::workspace_fingerprint(&store).unwrap();
    let extra_id = uuid::Uuid::new_v4().to_string();
    let extra_dir = env.create_valid_pinora_project("added_later", "added_later", &extra_id);
    let reg_json_2 = serde_json::json!([
        registry_entry("valid_proj", &valid_id, &valid_dir),
        registry_entry("added_later", &extra_id, &extra_dir),
    ])
    .to_string();
    env.write_registry(&reg_json_2);
    let fp2 = workspace::workspace_fingerprint(&store).unwrap();
    assert_ne!(fp1.registry_stamp, fp2.registry_stamp);
}

#[test]
fn forget_catalog_removes_only_studio_entries_persists_restart_and_preserves_files() {
    let env = IsolatedEnv::new();
    let reg_id = uuid::Uuid::new_v4().to_string();
    let reg_dir = env.create_valid_pinora_project("cli_owned", "cli_owned", &reg_id);
    let initial_registry =
        serde_json::json!([registry_entry("cli_owned", &reg_id, &reg_dir)]).to_string();
    env.write_registry(&initial_registry);

    let studio_dir = env.root.join("projects/studio_catalog_item");
    fs::create_dir_all(&studio_dir).unwrap();
    let keep_file = studio_dir.join("notes.txt");
    fs::write(&keep_file, "user data must stay intact").unwrap();

    let store = env.store();
    let catalog_key = workspace::import_project(&store, display_path(&studio_dir)).unwrap();
    let ws_before = discovery::load_workspace(&store).unwrap();
    let reg_project = ws_before.projects.iter().find(|p| p.registered).unwrap();

    // Attempting to forget a CLI-registered project must fail cleanly and leave registry untouched.
    let err = workspace::forget_catalog(&store, reg_project.key.clone()).unwrap_err();
    assert_eq!(err.code, ErrorCode::Unsupported);
    assert_eq!(
        fs::read_to_string(env.registry_path()).unwrap(),
        initial_registry
    );

    // Removing the Studio-only catalog entry succeeds without deleting files on disk.
    workspace::forget_catalog(&store, catalog_key.clone()).unwrap();
    assert!(keep_file.is_file());
    assert_eq!(
        fs::read_to_string(&keep_file).unwrap(),
        "user data must stay intact"
    );

    // Restart simulation: fresh Store instance confirms removal persisted.
    let restarted_store = env.store();
    let ws_after = discovery::load_workspace(&restarted_store).unwrap();
    assert!(!ws_after.projects.iter().any(|p| p.key == catalog_key));
    assert!(ws_after.projects.iter().any(|p| p.key == reg_project.key));
}

#[test]
fn settings_and_metadata_survive_restart_and_interrupted_runs_recover() {
    let env = IsolatedEnv::new();
    let proj_id = uuid::Uuid::new_v4().to_string();
    let proj_dir = env.create_valid_pinora_project("persist_proj", "persist_proj", &proj_id);
    env.write_registry(
        &serde_json::json!([registry_entry("persist_proj", &proj_id, &proj_dir)]).to_string(),
    );

    let store = env.store();
    let jobs = Jobs::default();
    let custom = Settings {
        cli_path: display_path(&env.root.join("custom_pinora.exe")),
        template_path: display_path(&env.root.join("local_template")),
        theme: "light".into(),
        view: "list".into(),
        ..Settings::default()
    };
    workspace::save_settings(&store, &jobs, custom.clone()).unwrap();

    let ws = discovery::load_workspace(&store).unwrap();
    let key = ws.projects[0].key.clone();
    workspace::save_metadata(
        &store,
        key.clone(),
        ProjectMetadata {
            favorite: true,
            group: "Bench".into(),
            tags: vec!["rust".into(), " rust ".into(), "".into(), "esp32".into()],
            notes: "Remember pull-ups".into(),
            tasks: vec![],
        },
    )
    .unwrap();

    // Inject an active running operation into studio.json to simulate crash interruption.
    store
        .update(|data| {
            data.history.push(Operation {
                id: "interrupted-op".into(),
                project_key: Some(key.clone()),
                label: "build".into(),
                command: "pinora build".into(),
                cwd: display_path(&proj_dir),
                status: "running".into(),
                started: 1_700_000_000_000,
                ended: None,
                exit_code: None,
                message: "Building...".into(),
                progress: None,
                logs: vec![],
                dropped: 0,
            });
            Ok(())
        })
        .unwrap();

    // Restart with a fresh Store instance.
    let restarted = env.store();
    let data = restarted.read().unwrap();
    assert_eq!(data.settings.theme, custom.theme);
    assert_eq!(data.settings.view, custom.view);
    assert_eq!(data.settings.cli_path, custom.cli_path);
    assert_eq!(data.settings.template_path, custom.template_path);
    assert_eq!(data.metadata[&key].tags, vec!["esp32", "rust"]);
    assert_eq!(data.history[0].status, "interrupted");
    assert!(data.history[0].message.contains("Studio restarted"));
}

#[test]
fn external_location_resolution_handles_spaces_unicode_verbatim_and_rejects_missing() {
    let env = IsolatedEnv::new();
    let id = uuid::Uuid::new_v4().to_string();
    let unicode_dir = env.create_valid_pinora_project("studio café 日本語", "cafe_proj", &id);
    env.write_registry(
        &serde_json::json!([registry_entry("cafe_proj", &id, &unicode_dir)]).to_string(),
    );

    let store = env.store();
    let ws = discovery::load_workspace(&store).unwrap();
    let key = ws.projects[0].key.clone();

    let resolved_root = workspace::resolve_project_location(&store, &key, "root").unwrap();
    assert!(resolved_root.contains("studio café 日本語"));
    assert!(!resolved_root.starts_with(r"\\?\"));

    let resolved_fw = workspace::resolve_project_location(&store, &key, "firmware").unwrap();
    assert!(Path::new(&resolved_fw).is_dir());

    let resolved_led = workspace::resolve_project_location(&store, &key, "led").unwrap();
    assert!(Path::new(&resolved_led).is_file());

    let missing_target =
        workspace::resolve_project_location(&store, &key, "nonexistent").unwrap_err();
    assert_eq!(missing_target.code, ErrorCode::NotFound);

    let normalized_verbatim = normalize_external_path(Path::new(r"\\?\C:\Dev\studio café 日本語"));
    assert_eq!(normalized_verbatim, Path::new(r"C:\Dev\studio café 日本語"));

    // Missing paths must fail cleanly with InvalidPath before spawning external apps.
    let missing = env.root.join("does_not_exist_dir");
    let err_explorer = tools::open_location(&missing, false).unwrap_err();
    assert_eq!(err_explorer.code, ErrorCode::InvalidPath);
    let err_vscode = tools::open_location(&missing, true).unwrap_err();
    assert_eq!(err_vscode.code, ErrorCode::InvalidPath);
}

#[test]
fn host_toolchain_diagnostics_reports_structured_status_without_crashing() {
    let diag = tools::diagnose(&Settings::default());
    assert!(!diag.tools.is_empty());
    assert!(diag.tools.iter().any(|t| t.name == "cargo"));
    assert!(diag.tools.iter().any(|t| t.name == "git"));
    // If an incompatible legacy CLI is discovered, it must never be reported as compatible
    // and must provide a non-empty version/status label for the Settings UI.
    if diag.outdated_cli {
        assert!(!diag.compatible);
        assert!(!diag.version.trim().is_empty());
    }
    eprintln!(
        "HOST_DIAGNOSTICS={}",
        serde_json::to_string_pretty(&diag).unwrap()
    );
}

#[cfg(windows)]
#[test]
fn repeated_controlled_cli_fixture_runs_and_busy_settings_rejection() {
    let env = IsolatedEnv::new();
    env.write_registry("[]");
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_pinora_studio"));
    let jobs = Arc::new(Jobs::with_worker_path(exe));
    let store = Arc::new(env.store());

    let script_path = env.root.join("fake-pinora-cli.ps1");
    fs::write(
        &script_path,
        r#"param([string]$name)
[Console]::Out.WriteLine('{"task":"create","stage":"Started","message":"Preparing","detail":null,"step":0,"total":2}')
Start-Sleep -Milliseconds 150
[Console]::Out.WriteLine(('{"task":"create","stage":"Step","message":"Scaffolding","detail":"' + $name + '","step":1,"total":2}'))
Start-Sleep -Milliseconds 150
[Console]::Out.WriteLine('{"task":"create","stage":"Finished","message":"Done","detail":null,"step":2,"total":2}')
exit 0
"#,
    )
    .unwrap();

    let start_create = |name: &str| {
        jobs.start(
            WorkerRequest {
                executable: PathBuf::from(
                    "C:/Windows/System32/WindowsPowerShell/v1.0/powershell.exe",
                ),
                args: vec![
                    "-NoProfile".into(),
                    "-ExecutionPolicy".into(),
                    "Bypass".into(),
                    "-File".into(),
                    display_path(&script_path),
                    name.into(),
                ],
                cwd: env.root.clone(),
            },
            JobRequest {
                action: "create".into(),
                project_key: None,
                name: Some(name.into()),
                parent: Some(display_path(&env.root)),
                template: None,
                reference: None,
            },
            None,
            store.clone(),
        )
    };

    let wait_done = |id: &str| -> Operation {
        let start = Instant::now();
        while jobs.busy() {
            assert!(start.elapsed() < Duration::from_secs(20));
            std::thread::sleep(Duration::from_millis(25));
        }
        jobs.snapshot()
            .unwrap()
            .into_iter()
            .find(|o| o.id == id)
            .unwrap()
    };

    // Run 1: verify settings save is rejected with Busy while active.
    let op1 = start_create("first_proj").unwrap();
    let busy_err = workspace::save_settings(&store, &jobs, Settings::default()).unwrap_err();
    assert_eq!(busy_err.code, ErrorCode::Busy);
    let done1 = wait_done(&op1.id);
    assert_eq!(done1.status, "succeeded");
    assert_eq!(done1.exit_code, Some(0));
    assert_eq!(done1.progress.as_ref().unwrap().step, 2);

    // Run 2: immediately create a second project without restarting Jobs or Store.
    let op2 = start_create("second_proj").unwrap();
    let done2 = wait_done(&op2.id);
    assert_eq!(done2.status, "succeeded");
    assert_eq!(done2.label, "Create second_proj");

    let persisted = store.read().unwrap();
    assert_eq!(persisted.history.len(), 2);
    assert_eq!(persisted.history[0].label, "Create second_proj");
    assert_eq!(persisted.history[1].label, "Create first_proj");
}
