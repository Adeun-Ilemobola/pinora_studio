use pinora_studio_lib::{
    config::display_path,
    models::{JobRequest, ProjectMetadata, ProjectTask, Settings, Workspace},
    project_models::ProjectCreationPreviewRequest,
    services::{
        discovery::{
            inspect_project, load_workspace, load_workspace_at_registries,
            read_normalized_project_config, ProjectConfigRead,
        },
        jobs::{prepare_with_capabilities, WorkerRequest},
        projects::{
            git_info::{inspect_project_git, open_verified_project_remote},
            operations::{
                build_validated_create_args, evaluate_project_operations, preview_project_creation,
                probe_cli_capabilities_live, CliCapabilityProbeCache,
            },
            ProjectManager,
        },
        workspace::{forget_catalog, import_project, save_metadata},
    },
    store::Store,
};
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
    time::Instant,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct Scratch(PathBuf);
impl Scratch {
    fn new(tag: &str) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "pinora-studio-p08-{tag}-{}-{id}",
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

fn create_v1_tauri_project(root: &Path, id: &str, name: &str) {
    fs::create_dir_all(root.join(".pinora")).unwrap();
    fs::create_dir_all(root.join("Firmware/src")).unwrap();
    fs::create_dir_all(root.join("Firmware/.cargo")).unwrap();
    fs::create_dir_all(root.join("protocol/src")).unwrap();
    fs::create_dir_all(root.join("UI/src-tauri")).unwrap();

    fs::write(
        root.join(".pinora/project_config.json"),
        serde_json::to_vec_pretty(&json!({
            "project_name": name,
            "firmware_path": "Firmware",
            "ui_path": "UI",
            "id": id,
            "build_command": "just build-firmware",
            "flash_command": "just flash",
            "install_components": ["led"]
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        root.join("pinora.toml"),
        format!(
            "schema_version = 1\n\n[project]\nname = \"{name}\"\nversion = \"0.8.0-alpha\"\n\n[paths]\nfirmware = \"Firmware\"\nui = \"UI\"\n"
        ),
    )
    .unwrap();
    fs::write(
        root.join("justfile"),
        "build-firmware:\n    echo build\ncheck-all:\n    echo check\ntest:\n    echo test\ndev:\n    echo dev\nflash:\n    echo flash\n",
    )
    .unwrap();
    fs::write(
        root.join("Firmware/Cargo.toml"),
        "[package]\nname = \"fw\"\nversion = \"0.1.0\"\n[dependencies]\npinora-protocol = { path = \"../protocol\" }\n",
    )
    .unwrap();
    fs::write(root.join("Firmware/src/main.rs"), "fn main() {}\n").unwrap();
    fs::write(
        root.join("Firmware/.cargo/config.toml"),
        "[build]\ntarget = \"xtensa-esp32-espidf\"\n[env]\nMCU = \"esp32\"\n",
    )
    .unwrap();
    fs::write(
        root.join("protocol/Cargo.toml"),
        "[package]\nname = \"pinora-protocol\"\nversion = \"0.8.0-alpha\"\n",
    )
    .unwrap();
    fs::write(root.join("protocol/src/lib.rs"), "").unwrap();
    fs::write(
        root.join("UI/package.json"),
        serde_json::to_vec_pretty(&json!({
            "name": "legacy-ui",
            "version": "0.8.0-alpha",
            "scripts": { "dev": "vite", "build": "vite build" },
            "dependencies": { "react": "19.0.0" }
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        root.join("UI/src-tauri/Cargo.toml"),
        "[package]\nname = \"ui_tauri\"\nversion = \"0.8.0-alpha\"\n",
    )
    .unwrap();
    fs::write(
        root.join("UI/src-tauri/tauri.conf.json"),
        serde_json::to_vec_pretty(&json!({
            "productName": name,
            "version": "0.8.0-alpha",
            "identifier": "com.pinora.test"
        }))
        .unwrap(),
    )
    .unwrap();
}

fn create_v2_gpui_project(root: &Path, id: &str, name: &str, include_protocol: bool) {
    fs::create_dir_all(root.join(".pinora")).unwrap();
    fs::create_dir_all(root.join("Firmware/src")).unwrap();
    fs::create_dir_all(root.join("Firmware/.cargo")).unwrap();
    fs::create_dir_all(root.join("UI_GPUI/src")).unwrap();

    let mut components = serde_json::Map::new();
    components.insert(
        "firmware".into(),
        json!({ "provider": "esp_idf_rust", "path": "Firmware", "external": false }),
    );
    components.insert(
        "ui".into(),
        json!({ "provider": "gpui", "path": "UI_GPUI", "external": false }),
    );
    if include_protocol {
        fs::create_dir_all(root.join("protocol/src")).unwrap();
        fs::write(
            root.join("protocol/Cargo.toml"),
            "[package]\nname = \"pinora-protocol\"\nversion = \"0.8.0-alpha\"\n",
        )
        .unwrap();
        fs::write(root.join("protocol/src/lib.rs"), "").unwrap();
        components.insert(
            "protocol".into(),
            json!({ "provider": "rust", "path": "protocol", "external": false }),
        );
    }

    fs::write(
        root.join(".pinora/project_config.json"),
        serde_json::to_vec_pretty(&json!({
            "schema_version": 2,
            "project_type": "pinora",
            "id": id,
            "project_name": name,
            "project_version": "0.9.0-beta",
            "description": "Composable GPUI project",
            "components": components,
            "capabilities": { "firmware": true, "ui": true },
            "modules": [],
            "workflows": {},
            "profile": "gpui_dev",
            "workflow_engine": "providers-v1",
            "future_extension_flag": true
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        root.join(".pinora/template.json"),
        serde_json::to_vec_pretty(&json!({
            "schema_version": 1,
            "cli_version": "0.2.0-dev.1",
            "sources": {
                "ui": { "provider": "gpui", "path": "UI_GPUI" }
            }
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        root.join("pinora.toml"),
        format!(
            "schema_version = 1\n\n[project]\nname = \"{name}\"\nversion = \"0.9.0-beta\"\n\n[paths]\nfirmware = \"Firmware\"\nui = \"UI_GPUI\"\n"
        ),
    )
    .unwrap();
    fs::write(
        root.join("Firmware/Cargo.toml"),
        "[package]\nname = \"fw\"\nversion = \"0.9.0-beta\"\n[dependencies]\npinora-protocol = { path = \"../protocol\" }\n",
    )
    .unwrap();
    fs::write(root.join("Firmware/src/main.rs"), "fn main() {}\n").unwrap();
    fs::write(
        root.join("Firmware/.cargo/config.toml"),
        "[build]\ntarget = \"xtensa-esp32-espidf\"\n",
    )
    .unwrap();
    fs::write(
        root.join("UI_GPUI/Cargo.toml"),
        "[package]\nname = \"pinora-studio\"\nversion = \"0.9.0-beta\"\n[dependencies]\ngpui-kit = \"0.11.0\"\npinora-protocol = { path = \"../protocol\" }\n",
    )
    .unwrap();
    fs::write(root.join("UI_GPUI/Cargo.lock"), "# lock\n").unwrap();
    fs::write(root.join("UI_GPUI/src/main.rs"), "fn main() {}\n").unwrap();
    fs::write(root.join("UI_GPUI/src/lib.rs"), "").unwrap();
}

#[test]
fn dual_registries_conflicts_duplicates_schema_v1_v2_and_metadata_preservation() {
    let s = Scratch::new("dual-reg");
    let store = Store::new(s.0.join("studio.json"));

    let id_shared = uuid::Uuid::new_v4().to_string();
    let id_modern_only = uuid::Uuid::new_v4().to_string();
    let id_conflict = uuid::Uuid::new_v4().to_string();
    let id_unsupported = uuid::Uuid::new_v4().to_string();

    let shared_dir = s.0.join("shared_legacy");
    create_v1_tauri_project(&shared_dir, &id_shared, "shared_legacy");

    let modern_dir = s.0.join("modern_gpui");
    create_v2_gpui_project(&modern_dir, &id_modern_only, "modern_gpui", true);

    let conflict_modern_dir = s.0.join("conflict_a");
    let conflict_legacy_dir = s.0.join("conflict_b");
    create_v2_gpui_project(&conflict_modern_dir, &id_conflict, "conflict_proj", true);
    create_v1_tauri_project(&conflict_legacy_dir, &id_conflict, "conflict_proj");

    let unsupported_dir = s.0.join("future_schema");
    fs::create_dir_all(unsupported_dir.join(".pinora")).unwrap();
    fs::write(
        unsupported_dir.join(".pinora/project_config.json"),
        serde_json::to_vec_pretty(&json!({
            "schema_version": 99,
            "id": id_unsupported,
            "project_name": "future_app"
        }))
        .unwrap(),
    )
    .unwrap();

    let legacy_reg = s.0.join("esp_rust_projects.json");
    let modern_reg = s.0.join("projects.json");

    fs::write(
        &modern_reg,
        serde_json::to_vec_pretty(&json!({
            "schema_version": 1,
            "projects": [
                { "id": id_shared, "root": display_path(&shared_dir) },
                { "id": id_modern_only, "root": display_path(&modern_dir) },
                { "id": id_conflict, "root": display_path(&conflict_modern_dir) }
            ],
            "unresolved_legacy": [{ "id": "legacy-unmapped" }]
        }))
        .unwrap(),
    )
    .unwrap();

    fs::write(
        &legacy_reg,
        serde_json::to_vec_pretty(&json!([
            {
                "project_name": "shared_legacy",
                "firmware_path": display_path(&shared_dir.join("Firmware")),
                "ui_path": display_path(&shared_dir.join("UI")),
                "id": id_shared,
                "build_command": "just build-firmware",
                "flash_command": "just flash",
                "install_components": ["led"]
            },
            {
                "project_name": "conflict_proj",
                "firmware_path": display_path(&conflict_legacy_dir.join("Firmware")),
                "ui_path": display_path(&conflict_legacy_dir.join("UI")),
                "id": id_conflict,
                "build_command": "just build-firmware",
                "flash_command": "just flash",
                "install_components": []
            }
        ]))
        .unwrap(),
    )
    .unwrap();

    // Add unsupported-schema project via Studio catalog only.
    store
        .update(|d| {
            d.catalog.push(pinora_studio_lib::models::CatalogEntry {
                root: display_path(&unsupported_dir),
                id: id_unsupported.clone(),
            });
            Ok(())
        })
        .unwrap();

    let legacy_before = fs::read(&legacy_reg).unwrap();
    let modern_before = fs::read(&modern_reg).unwrap();

    let ws =
        load_workspace_at_registries(&store, legacy_reg.clone(), Some(modern_reg.clone())).unwrap();
    assert_eq!(ws.modern_registry_count, 3);
    assert_eq!(ws.legacy_registry_count, 2);
    assert_eq!(ws.unresolved_legacy_count, 1);
    assert!(ws.registry_error.is_none());
    assert!(ws.modern_registry_error.is_none());

    // 1. Shared project in both registries merges provenance cleanly without duplicating.
    let shared_matches: Vec<_> = ws.projects.iter().filter(|p| p.id == id_shared).collect();
    assert_eq!(shared_matches.len(), 1);
    assert!(shared_matches[0]
        .registry_sources
        .contains(&"modern_index".to_string()));
    assert!(shared_matches[0]
        .registry_sources
        .contains(&"legacy_registry".to_string()));
    assert_eq!(shared_matches[0].schema_version, Some(1));
    assert_eq!(shared_matches[0].ui_variant, "tauri");

    // 2. Modern GPUI project discovered cleanly.
    let modern = ws.projects.iter().find(|p| p.id == id_modern_only).unwrap();
    assert_eq!(modern.schema_version, Some(2));
    assert_eq!(modern.metadata_format, "v2_composable");
    assert_eq!(modern.ui_variant, "gpui");
    assert_eq!(modern.profile.as_deref(), Some("gpui_dev"));
    assert_eq!(modern.workflow_engine.as_deref(), Some("providers-v1"));
    assert_eq!(modern.status, "ready");

    // 3. Conflicting UUID across modern & legacy pointing to different paths keeps BOTH independently
    // and attaches explicit conflict warning to both.
    let conflicts: Vec<_> = ws.projects.iter().filter(|p| p.id == id_conflict).collect();
    assert_eq!(conflicts.len(), 2);
    for c in &conflicts {
        assert!(c.registry_conflict.is_some());
        assert_eq!(c.status, "duplicate");
    }

    // 4. Unsupported schema v99 handled gracefully without mutating file.
    let future = ws.projects.iter().find(|p| p.id == id_unsupported).unwrap();
    assert_eq!(future.metadata_format, "unsupported_schema");
    assert_eq!(future.schema_version, Some(99));
    assert_eq!(future.status, "invalid");
    assert!(matches!(
        read_normalized_project_config(&unsupported_dir),
        ProjectConfigRead::UnsupportedSchema { version: 99, .. }
    ));

    // 5. Neither registry was modified by discovery.
    assert_eq!(fs::read(&legacy_reg).unwrap(), legacy_before);
    assert_eq!(fs::read(&modern_reg).unwrap(), modern_before);

    // 6. Identity stability: upgrading shared_legacy from schema v1 -> v2 preserves exact key
    // and keeps Studio notes, tasks, favorites, and groups attached.
    let original_key = shared_matches[0].key.clone();
    store
        .update(|d| {
            d.metadata.insert(
                original_key.clone(),
                ProjectMetadata {
                    favorite: true,
                    group: "Bench".into(),
                    tags: vec!["esp32".into()],
                    notes: "Keep these notes intact".into(),
                    tasks: vec![ProjectTask {
                        id: "t1".into(),
                        title: "Verify UART".into(),
                        status: "todo".into(),
                        milestone: "M1".into(),
                    }],
                },
            );
            Ok(())
        })
        .unwrap();

    create_v2_gpui_project(&shared_dir, &id_shared, "shared_legacy", true);
    let upgraded = inspect_project(&shared_dir, &id_shared, true);
    assert_eq!(upgraded.key, original_key);
    assert_eq!(upgraded.schema_version, Some(2));
    let persisted = store.read().unwrap();
    let saved_meta = persisted.metadata.get(&upgraded.key).unwrap();
    assert!(saved_meta.favorite);
    assert_eq!(saved_meta.notes, "Keep these notes intact");
    assert_eq!(saved_meta.tasks.len(), 1);

    // 7. Malformed registries report errors cleanly without resetting files.
    let bad_modern = s.0.join("bad_projects.json");
    fs::write(&bad_modern, "{ not valid json").unwrap();
    let ws_bad =
        load_workspace_at_registries(&store, legacy_reg.clone(), Some(bad_modern.clone())).unwrap();
    assert!(ws_bad.modern_registry_error.is_some());
    assert_eq!(fs::read_to_string(&bad_modern).unwrap(), "{ not valid json");

    // 8. Studio-only import & non-destructive forget_catalog preserve files on disk.
    let catalog_only_dir = s.0.join("studio_only_folder");
    fs::create_dir_all(&catalog_only_dir).unwrap();
    fs::write(catalog_only_dir.join("keep.txt"), "do-not-delete").unwrap();
    let imported_key = import_project(&store, display_path(&catalog_only_dir)).unwrap();
    save_metadata(
        &store,
        imported_key.clone(),
        ProjectMetadata {
            favorite: true,
            ..Default::default()
        },
    )
    .unwrap();
    forget_catalog(&store, imported_key).unwrap();
    assert_eq!(
        fs::read_to_string(catalog_only_dir.join("keep.txt")).unwrap(),
        "do-not-delete"
    );
}

#[test]
fn component_discovery_gpui_tauri_pinora_toml_git_and_security_boundaries() {
    let s = Scratch::new("components-git");
    let store = Store::new(s.0.join("studio.json"));
    let mgr = ProjectManager::default();

    let id_gpui = uuid::Uuid::new_v4().to_string();
    let gpui_dir = s.0.join("gpui_workspace");
    create_v2_gpui_project(&gpui_dir, &id_gpui, "gpui_workspace", false); // intentionally missing protocol!
                                                                          // Add a sensitive file to verify open_project_subpath blocks it.
    fs::write(gpui_dir.join(".env"), "SECRET_KEY=123").unwrap();
    fs::write(gpui_dir.join("device-keys.json"), "{}").unwrap();

    // Initialize a real temporary local Git repository with a remote containing embedded credentials
    // to verify strictly read-only inspection and credential redaction.
    let git_ok = Command::new("git")
        .args(["init", "-q"])
        .current_dir(&gpui_dir)
        .status()
        .map(|st| st.success())
        .unwrap_or(false);
    if git_ok {
        let _ = Command::new("git")
            .args(["config", "user.email", "test@pinora.local"])
            .current_dir(&gpui_dir)
            .status();
        let _ = Command::new("git")
            .args(["config", "user.name", "Pinora Test"])
            .current_dir(&gpui_dir)
            .status();
        let _ = Command::new("git")
            .args(["add", "pinora.toml"])
            .current_dir(&gpui_dir)
            .status();
        let _ = Command::new("git")
            .args(["commit", "-q", "-m", "initial fixture commit"])
            .current_dir(&gpui_dir)
            .status();
        let _ = Command::new("git")
            .args([
                "remote",
                "add",
                "origin",
                "https://user:supersecret@example.com/owner/gpui_workspace.git",
            ])
            .current_dir(&gpui_dir)
            .status();
        let _ = Command::new("git")
            .args([
                "remote",
                "add",
                "public",
                "https://github.com/example/gpui_workspace.git",
            ])
            .current_dir(&gpui_dir)
            .status();
    }

    let key = import_project(&store, display_path(&gpui_dir)).unwrap();
    let detail1 = mgr.inspect_detail(&store, &key, false).unwrap();
    assert!(!detail1.from_cache);
    assert_eq!(detail1.project.ui_variant, "gpui");
    assert!(detail1.pinora_toml.is_some());
    assert!(detail1
        .unknown_fields
        .contains(&"future_extension_flag".to_string()));
    assert!(detail1
        .components
        .iter()
        .any(|c| c.role == "ui" && c.provider == "gpui" && c.available));
    // Missing pinora-protocol path dependency must surface a clear error diagnostic.
    assert!(detail1
        .diagnostics
        .iter()
        .any(|d| d.id == "diag:protocol-dep-missing"));

    if git_ok {
        assert!(detail1.git.available);
        assert_eq!(detail1.git.status, "ready");
        assert!(detail1.git.is_dirty);
        assert!(!detail1.git.recent_commits.is_empty());
        // Embedded credentials must be redacted and NOT openable.
        let origin_remote = detail1
            .git
            .remotes
            .iter()
            .find(|r| r.name == "origin")
            .unwrap();
        assert!(!origin_remote.display_url.contains("supersecret"));
        assert!(origin_remote.openable_https_url.is_none());
        let pub_remote = detail1
            .git
            .remotes
            .iter()
            .find(|r| r.name == "public")
            .unwrap();
        assert_eq!(
            pub_remote.openable_https_url.as_deref(),
            Some("https://github.com/example/gpui_workspace")
        );
        // Unrelated URL must be rejected by the project remote trust boundary.
        assert!(open_verified_project_remote(&gpui_dir, "https://evil.example.com/x").is_err());
    }

    // Second inspection hits fingerprint cache.
    let detail2 = mgr.inspect_detail(&store, &key, false).unwrap();
    assert!(detail2.from_cache);

    // Non-Git directory must report not_a_repo honestly without creating `.git`.
    let non_git = s.0.join("plain_dir");
    fs::create_dir_all(&non_git).unwrap();
    let non_git_info = inspect_project_git(&non_git);
    assert!(!non_git_info.available);
    assert_eq!(non_git_info.status, "not_a_repo");
    assert!(!non_git.join(".git").exists());

    // Security boundaries: path traversal and secret files blocked on open_project_subpath.
    assert!(mgr
        .open_project_subpath(&store, &key, "../outside", true)
        .is_err());
    assert!(mgr
        .open_project_subpath(&store, &key, ".env", true)
        .is_err());
    assert!(mgr
        .open_project_subpath(&store, &key, "device-keys.json", true)
        .is_err());
}

fn compile_cli_fixture(dir: &Path) -> PathBuf {
    let src = dir.join("fake_pinora.rs");
    let exe = dir.join(if cfg!(windows) {
        "fake_pinora.exe"
    } else {
        "fake_pinora"
    });
    fs::write(
        &src,
        r#"
use std::env;
fn main() {
    let exe_name = env::current_exe()
        .ok()
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().to_lowercase()))
        .unwrap_or_default();
    let args: Vec<String> = env::args().skip(1).collect();
    if exe_name.contains("oldlegacy") {
        if args.first().map(String::as_str) == Some("--version") {
            eprintln!("Unknown command '--version'. Run 'esp help' to see them all.");
            std::process::exit(1);
        }
        println!("esp help\n  create\n  build");
        return;
    }
    if exe_name.contains("v1contract") {
        if args.first().map(String::as_str) == Some("--version") {
            println!("pinora 0.1.0");
            return;
        }
        println!("pinora create --template --ref\npinora build\npinora check\npinora test\npinora dev\nlistcomponents");
        return;
    }
    // modern clap v4 fixture
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["--version"] => println!("pinora 0.2.0-dev.1"),
        ["help"] => println!(
            "Usage: pinora [OPTIONS] [COMMAND]\n\nOptions:\n  --json\n\nCommands:\n  create\n  build\n  check\n  test\n  dev\n  info\n  status\n  doctor\n  listcomponents\n"
        ),
        ["create", "--help"] => println!(
            "Usage: pinora create [OPTIONS] <NAME>\n  --profile <PROFILE>\n  --firmware <FIRMWARE>\n  --ui <UI>\n  --protocol <PROTOCOL>\n  --path <PARENT>\n  --template <TEMPLATE>\n  --ref <REFERENCE>\n"
        ),
        ["build", "--help"] => println!(
            "Usage: pinora build [OPTIONS]\n  --firmware\n  --ui\n  --protocol\n  --all\n"
        ),
        _ => println!("ok"),
    }
}
"#,
    )
    .unwrap();
    let status = Command::new("rustc")
        .args(["-O", "-o"])
        .arg(&exe)
        .arg(&src)
        .status()
        .expect("rustc must be available to compile CLI test fixture");
    assert!(status.success(), "fixture rustc compile failed");
    exe
}

#[test]
fn cli_capability_gating_creation_preview_args_and_destination_protection() {
    let s = Scratch::new("cli-gating");
    let base_exe = compile_cli_fixture(&s.0);
    let ext = if cfg!(windows) { ".exe" } else { "" };
    let old_exe = s.0.join(format!("oldlegacy{ext}"));
    let v1_exe = s.0.join(format!("v1contract{ext}"));
    let modern_exe = s.0.join(format!("modernv2{ext}"));
    fs::copy(&base_exe, &old_exe).unwrap();
    fs::copy(&base_exe, &v1_exe).unwrap();
    fs::copy(&base_exe, &modern_exe).unwrap();

    // 1. Command-specific capability probing distinguishes all 3 binaries honestly.
    let caps_old = probe_cli_capabilities_live(&old_exe);
    assert_eq!(caps_old.status, "incompatible");
    assert!(!caps_old.supports_legacy_create);
    assert!(!caps_old.supports_composable_create);
    assert!(!caps_old.supports_component_targets);

    let caps_v1 = probe_cli_capabilities_live(&v1_exe);
    assert_eq!(caps_v1.status, "compatible");
    assert!(caps_v1.supports_legacy_create);
    assert!(!caps_v1.supports_composable_create);
    assert!(!caps_v1.supports_component_targets);
    assert!(!caps_v1.supports_inspect_commands);

    let caps_modern = probe_cli_capabilities_live(&modern_exe);
    assert_eq!(caps_modern.status, "compatible");
    assert!(caps_modern.supports_legacy_create);
    assert!(caps_modern.supports_composable_create);
    assert!(caps_modern.supports_component_targets);
    assert!(caps_modern.supports_inspect_commands);
    assert!(caps_modern.supports_json_flag);

    // 2. Operation gating against a schema-v2 GPUI project.
    let proj_dir = s.0.join("gpui_demo");
    let proj_id = uuid::Uuid::new_v4().to_string();
    create_v2_gpui_project(&proj_dir, &proj_id, "gpui_demo", true);
    let project = inspect_project(&proj_dir, &proj_id, true);

    let gates_old = evaluate_project_operations(&project, &caps_old);
    assert!(gates_old
        .iter()
        .filter(|g| !g.writes_hardware)
        .all(|g| g.status == "unsupported_cli"));
    assert!(gates_old
        .iter()
        .filter(|g| g.writes_hardware)
        .all(|g| g.status == "hardware_gated"));

    let gates_v1 = evaluate_project_operations(&project, &caps_v1);
    assert!(gates_v1
        .iter()
        .any(|g| g.action == "build" && g.target.is_none() && g.status == "unsupported_cli"));
    assert!(gates_v1.iter().any(|g| g.action == "build"
        && g.target.as_deref() == Some("ui")
        && g.status == "unsupported_cli"));

    let gates_modern = evaluate_project_operations(&project, &caps_modern);
    assert!(gates_modern.iter().any(|g| g.action == "build"
        && g.target.as_deref() == Some("ui")
        && g.status == "available"));
    assert!(gates_modern
        .iter()
        .any(|g| g.action == "doctor" && g.status == "available"));
    assert!(gates_modern
        .iter()
        .any(|g| g.action == "flash" && g.status == "hardware_gated"));

    // 3. Creation preview & argument construction & existing-destination protection.
    let parent_dir = s.0.join("projects_parent");
    fs::create_dir_all(parent_dir.join("already_exists")).unwrap();

    let settings_modern = Settings {
        cli_path: display_path(&modern_exe),
        ..Default::default()
    };
    let settings_v1 = Settings {
        cli_path: display_path(&v1_exe),
        ..Default::default()
    };
    let empty_ws = Workspace {
        projects: vec![project.clone()],
        registry_path: String::new(),
        registry_error: None,
        modern_registry_path: String::new(),
        modern_registry_error: None,
        modern_registry_count: 0,
        legacy_registry_count: 0,
        unresolved_legacy_count: 0,
        store_path: String::new(),
        store: Default::default(),
    };
    let cache = CliCapabilityProbeCache::default();

    // Existing destination must be blocked.
    let preview_exists = preview_project_creation(
        &ProjectCreationPreviewRequest {
            name: "already_exists".into(),
            parent: display_path(&parent_dir),
            mode: "profile".into(),
            ..Default::default()
        },
        &settings_modern,
        &empty_ws,
        &cache,
    );
    assert!(!preview_exists.valid);
    assert!(!preview_exists.is_dry_run);
    assert!(preview_exists.destination_exists);
    assert!(preview_exists
        .errors
        .iter()
        .any(|e| e.contains("already exists")));

    // Valid profile preview produces structured args and does NOT create any directory.
    let preview_ok = preview_project_creation(
        &ProjectCreationPreviewRequest {
            name: "fresh_sensor".into(),
            parent: display_path(&parent_dir),
            mode: "profile".into(),
            git_ref: Some("main".into()),
            ..Default::default()
        },
        &settings_modern,
        &empty_ws,
        &cache,
    );
    assert!(preview_ok.valid, "errors: {:?}", preview_ok.errors);
    assert!(!preview_ok.is_dry_run);
    assert!(!parent_dir.join("fresh_sensor").exists());
    assert_eq!(
        preview_ok.command_args,
        vec![
            "create",
            "fresh_sensor",
            "--path",
            &display_path(&parent_dir),
            "--ref",
            "main"
        ]
    );

    // Composable flags must be rejected when targeting the legacy v1 CLI.
    let composable_req = JobRequest {
        action: "create".into(),
        name: Some("comp_app".into()),
        parent: Some(display_path(&parent_dir)),
        profile: Some("gpui_dev".into()),
        ui_source: Some("gpui_ui".into()),
        ..Default::default()
    };
    assert!(
        build_validated_create_args(&composable_req, &empty_ws, &settings_v1, Some(&caps_v1))
            .is_err()
    );

    // Same composable request succeeds on modern CLI with structured arg vector.
    let (modern_args, _) = build_validated_create_args(
        &composable_req,
        &empty_ws,
        &settings_modern,
        Some(&caps_modern),
    )
    .unwrap();
    assert_eq!(
        modern_args,
        vec![
            "create",
            "comp_app",
            "--path",
            &display_path(&parent_dir),
            "--profile",
            "gpui_dev",
            "--ui",
            "gpui_ui"
        ]
    );

    // Component-targeted workflow rejected on v1 CLI, accepted on modern CLI.
    let ui_build_req = JobRequest {
        action: "build".into(),
        project_key: Some(project.key.clone()),
        target: Some("ui".into()),
        ..Default::default()
    };
    assert!(
        prepare_with_capabilities(&ui_build_req, &settings_v1, &empty_ws, Some(&caps_v1)).is_err()
    );
    let WorkerRequest { args, .. } = prepare_with_capabilities(
        &ui_build_req,
        &settings_modern,
        &empty_ws,
        Some(&caps_modern),
    )
    .unwrap();
    assert_eq!(args, vec!["build", "--ui"]);

    // Hardware flashing remains rejected by Studio prepare_with_capabilities.
    let flash_req = JobRequest {
        action: "flash".into(),
        project_key: Some(project.key.clone()),
        ..Default::default()
    };
    assert!(
        prepare_with_capabilities(&flash_req, &settings_modern, &empty_ws, Some(&caps_modern))
            .is_err()
    );
}

#[test]
#[ignore = "live read-only inspection against user's actual registered projects; run with --ignored --nocapture"]
fn live_readonly_registered_projects_verification() {
    let s = Scratch::new("live-projects");
    let store = Store::new(s.0.join("isolated-studio.json"));
    let mgr = ProjectManager::default();

    let t0 = Instant::now();
    let ws = load_workspace(&store).unwrap();
    let ws_ms = t0.elapsed().as_millis();
    println!(
        "LIVE_PROJECTS workspace_ms={} count={} legacy_count={} modern_count={} unresolved_legacy={} legacy_err={:?} modern_err={:?}",
        ws_ms,
        ws.projects.len(),
        ws.legacy_registry_count,
        ws.modern_registry_count,
        ws.unresolved_legacy_count,
        ws.registry_error,
        ws.modern_registry_error,
    );

    for p in &ws.projects {
        println!(
            "PROJECT name={} status={} schema={:?} format={} ui={} reg={:?} git={} branch={:?} diags={} root={}",
            p.name,
            p.status,
            p.schema_version,
            p.metadata_format,
            p.ui_variant,
            p.registry_sources,
            p.has_git,
            p.git_branch,
            p.diagnostic_count,
            p.root,
        );
    }

    if let Some(first) = ws.projects.first() {
        let t1 = Instant::now();
        let d1 = mgr.inspect_detail(&store, &first.key, false).unwrap();
        let first_ms = t1.elapsed().as_millis();
        let t2 = Instant::now();
        let d2 = mgr.inspect_detail(&store, &first.key, false).unwrap();
        let cached_ms = t2.elapsed().as_millis();
        println!(
            "LIVE_DETAIL key={} initial_ms={} cached_ms={} from_cache={} components={} configs={} cmds={} diags={} git_status={} ops={}",
            first.key,
            first_ms,
            cached_ms,
            d2.from_cache,
            d1.components.len(),
            d1.config_files.len(),
            d1.commands.len(),
            d1.diagnostics.len(),
            d1.git.status,
            d1.operations.len(),
        );
        assert!(d2.from_cache);
    }
}
