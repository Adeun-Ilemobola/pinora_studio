use crate::{
    config::{
        display_path as display, normalize_external_path, validate_project_name as name_error,
        RuntimeCapabilities,
    },
    error::{ErrorCode, StudioError},
    models::*,
    services::{
        discovery::{inspect_project as inspect, load_workspace_at as load_at},
        jobs::*,
        registry::read_registry,
        tools::{build_open_command, discover_cli, evaluate_cli_contract},
        workspace::{forget_catalog, import_project, save_metadata, workspace_fingerprint},
    },
    store::*,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let root =
            std::env::temp_dir().join(format!("pinora-studio-unit-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn store(&self) -> Store {
        Store::new(self.0.join("studio.json"))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture(root: &Path, id: &str) -> ProjectConfig {
    for folder in [".pinora", "Firmware", "UI", "protocol"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let c = ProjectConfig {
        project_name: "same_name".into(),
        firmware_path: "Firmware".into(),
        ui_path: "UI".into(),
        id: id.into(),
        build_command: "untrusted & shell".into(),
        flash_command: "never run".into(),
        install_components: vec!["led".into()],
    };
    fs::write(
        root.join(".pinora/project_config.json"),
        serde_json::to_vec(&c).unwrap(),
    )
    .unwrap();
    fs::write(
        root.join("Firmware/Cargo.toml"),
        "[package]\nname='fixture'\nversion='0.1.0'\n",
    )
    .unwrap();
    fs::write(
        root.join("protocol/Cargo.toml"),
        "[package]\nname='protocol'\nversion='0.1.0'\n",
    )
    .unwrap();
    fs::write(root.join("UI/package.json"), r#"{"version":"0.8.0-alpha"}"#).unwrap();
    fs::write(
        root.join("justfile"),
        "build-firmware:\n    echo fixture\ncheck-all:\n    echo fixture\ntest:\n    echo fixture\ndev:\n    echo fixture\n",
    )
    .unwrap();
    c
}

#[test]
fn names_match_cli_rules() {
    for good in ["abc", "Ab_9", "com0", "LPT0", &"a".repeat(100)] {
        assert!(name_error(good).is_none(), "{good}");
    }
    for bad in [
        "ab",
        "1abc",
        "_abc",
        "a-b",
        "cön",
        "CON",
        "com9",
        "LPT1",
        &"a".repeat(101),
    ] {
        assert!(name_error(bad).is_some(), "{bad}");
    }
}

#[test]
fn progress_accepts_null_missing_and_zero_and_rejects_malformed() {
    for detail in [",\"detail\":null", "", ",\"detail\":\"copying\""] {
        let text = format!(
            "{{\"task\":\"create\",\"stage\":\"Started\",\"message\":\"start\",\"step\":0,\"total\":0{detail}}}"
        );
        assert_eq!(parse_progress(&text).unwrap().total, 0);
    }
    assert!(parse_progress("garbage").is_none());
    assert!(
        parse_progress(r#"{"task":"a","stage":"bogus","message":"x","step":1,"total":2}"#)
            .is_none()
    );
}

#[test]
fn registry_corruption_and_unknown_schema_are_preserved() {
    let s = Scratch::new();
    let path = s.0.join("registry.json");
    assert!(read_registry(&path).unwrap().is_empty());
    fs::write(&path, "not JSON").unwrap();
    assert_eq!(read_registry(&path).unwrap_err().code, ErrorCode::Registry);
    assert_eq!(fs::read_to_string(&path).unwrap(), "not JSON");

    let store = s.store();
    fs::write(&store.path, "broken").unwrap();
    assert_eq!(
        store
            .update(|data| {
                data.settings.theme = "light".into();
                Ok(())
            })
            .unwrap_err()
            .code,
        ErrorCode::StoreCorrupt
    );
    assert_eq!(fs::read_to_string(&store.path).unwrap(), "broken");

    let data = StudioStore {
        schema_version: 9,
        ..Default::default()
    };
    fs::write(&store.path, serde_json::to_vec(&data).unwrap()).unwrap();
    assert_eq!(store.read().unwrap_err().code, ErrorCode::StoreCorrupt);
}

#[test]
fn atomic_store_backups_restart_and_lock_do_not_modify_cli_metadata() {
    let s = Scratch::new();
    let root = s.0.join("project");
    fixture(&root, "8f31a240-1234-4abc-8abc-012345678901");
    let original = fs::read(root.join(".pinora/project_config.json")).unwrap();
    let p = inspect(&root, "fallback", false);
    let store = s.store();
    store
        .update(|d| {
            d.metadata.insert(
                p.key.clone(),
                ProjectMetadata {
                    notes: "Keep this note".into(),
                    favorite: true,
                    tasks: vec![ProjectTask {
                        id: "task".into(),
                        title: "Add tests".into(),
                        status: "doing".into(),
                        milestone: "prototype".into(),
                    }],
                    ..Default::default()
                },
            );
            Ok(())
        })
        .unwrap();
    let first = fs::read(&store.path).unwrap();
    store
        .update(|d| {
            d.settings.theme = "light".into();
            Ok(())
        })
        .unwrap();
    assert_eq!(
        fs::read(store.path.with_extension("json.bak")).unwrap(),
        first
    );
    let restored = s.store().read().unwrap();
    assert_eq!(restored.metadata[&p.key].notes, "Keep this note");
    assert_eq!(restored.metadata[&p.key].tasks[0].status, "doing");

    fs::write(store.path.with_extension("lock"), "another process").unwrap();
    assert_eq!(store.update(|_| Ok(())).unwrap_err().code, ErrorCode::Busy);
    assert_eq!(
        fs::read(root.join(".pinora/project_config.json")).unwrap(),
        original
    );
}

#[test]
fn roots_use_metadata_and_relative_paths_move_with_project() {
    let s = Scratch::new();
    let old = s.0.join("old");
    let id = "8f31a240-1234-4abc-8abc-012345678901";
    fixture(&old, id);
    let new = s.0.join("moved & name");
    fs::rename(old, &new).unwrap();
    let p = inspect(&new, "fallback", false);
    assert_eq!(p.id, id);
    assert_eq!(p.kind, "pinora");
    assert_eq!(p.status, "ready");
    assert_eq!(p.workflows.len(), 4);
    assert!(
        p.parts[0].path.ends_with("moved & name\\Firmware")
            || p.parts[0].path.ends_with("moved & name/Firmware")
    );
    assert_eq!(p.app_version.as_deref(), Some("0.8.0-alpha"));
    assert!(p.provenance.is_none());
    assert!(!p.sources[0].available);
    assert!(p.sources[0].declared);

    let copy = s.0.join("copy");
    fixture(&copy, id);
    let second = inspect(&copy, "fallback", false);
    assert_ne!(p.key, second.key);
    assert_eq!(p.id, second.id);

    let generic = inspect(&s.0, "generic-id", false);
    assert_eq!(generic.kind, "folder");
    assert!(generic.workflows.is_empty());
}

#[test]
fn missing_incomplete_invalid_and_legacy_absolute_paths_are_distinct() {
    let s = Scratch::new();
    let absent = inspect(&s.0.join("absent"), "id", false);
    assert_eq!(absent.status, "missing");

    let root = s.0.join("legacy");
    let mut c = fixture(&root, "8f31a240-1234-4abc-8abc-012345678901");
    c.firmware_path = display(&fs::canonicalize(root.join("Firmware")).unwrap());
    c.ui_path = display(&fs::canonicalize(root.join("UI")).unwrap());
    fs::write(
        root.join(".pinora/project_config.json"),
        serde_json::to_vec(&c).unwrap(),
    )
    .unwrap();
    assert_eq!(inspect(&root, "id", false).status, "ready");

    c.firmware_path = "not-there".into();
    fs::write(
        root.join(".pinora/project_config.json"),
        serde_json::to_vec(&c).unwrap(),
    )
    .unwrap();
    assert_eq!(inspect(&root, "id", false).status, "incomplete");

    fs::write(root.join(".pinora/project_config.json"), "broken").unwrap();
    assert_eq!(inspect(&root, "id", false).status, "invalid");
}

#[test]
fn catalog_copies_duplicate_names_and_corrupt_registry_remain_recoverable() {
    let s = Scratch::new();
    let store = s.store();
    let registry = s.0.join("registry.json");
    let a = s.0.join("first");
    let b = s.0.join("copy");
    let c = s.0.join("other");
    let mut record = fixture(&a, "8F31A240-1234-4ABC-8ABC-012345678901");
    fixture(&b, "8f31a240-1234-4abc-8abc-012345678901");
    fixture(&c, "b772c119-5678-4abc-8abc-012345678901");
    record.firmware_path = display(&a.join("Firmware"));
    record.ui_path = display(&a.join("UI"));
    fs::write(&registry, serde_json::to_vec(&vec![record]).unwrap()).unwrap();
    store
        .update(|data| {
            for root in [&b, &c] {
                data.catalog.push(CatalogEntry {
                    root: display(root),
                    id: "unused-fallback".into(),
                });
            }
            Ok(())
        })
        .unwrap();
    let workspace = load_at(&store, registry.clone()).unwrap();
    assert_eq!(workspace.projects.len(), 3);
    assert_eq!(
        workspace
            .projects
            .iter()
            .filter(|p| p.status == "duplicate")
            .count(),
        2
    );
    assert_eq!(
        workspace
            .projects
            .iter()
            .filter(|p| p.name == "same_name")
            .count(),
        3
    );

    fs::write(&registry, "corrupted registry").unwrap();
    let workspace = load_at(&store, registry.clone()).unwrap();
    assert!(workspace.registry_error.is_some());
    assert_eq!(workspace.projects.len(), 2);
    assert_eq!(fs::read_to_string(registry).unwrap(), "corrupted registry");
}

#[test]
fn adapter_allowlists_native_arguments_and_checks_create_combinations() {
    let s = Scratch::new();
    let root = s.0.join("project & spaces");
    fixture(&root, "8f31a240-1234-4abc-8abc-012345678901");
    let p = inspect(&root, "", false);
    let settings = Settings {
        cli_path: display(&std::env::current_exe().unwrap()),
        ..Default::default()
    };
    let workspace = Workspace {
        projects: vec![p.clone()],
        registry_path: "test".into(),
        registry_error: None,
        modern_registry_path: String::new(),
        modern_registry_error: None,
        modern_registry_count: 0,
        legacy_registry_count: 1,
        unresolved_legacy_count: 0,
        store_path: "test".into(),
        store: StudioStore::default(),
    };
    let mut request = JobRequest {
        action: "check".into(),
        project_key: Some(p.key),
        ..Default::default()
    };
    let prepared = prepare(&request, &settings, &workspace).unwrap();
    assert_eq!(prepared.args, ["check"]);
    assert_eq!(
        prepared.cwd,
        PathBuf::from(display(&fs::canonicalize(&root).unwrap()))
    );

    request.action = "run".into();
    assert_eq!(
        prepare(&request, &settings, &workspace).unwrap_err().code,
        ErrorCode::Unsupported
    );

    request.action = "create".into();
    request.name = Some("abc".into());
    request.parent = Some(display(&s.0));
    request.project_key = None;
    let prepared = prepare(&request, &settings, &workspace).unwrap();
    assert_eq!(prepared.args[1], "abc");
    assert!(!prepared.args.iter().any(|s| s == "--dev"));

    request.template = Some(display(&s.0));
    request.reference = Some("main".into());
    assert_eq!(
        prepare(&request, &settings, &workspace).unwrap_err().code,
        ErrorCode::InvalidArgument
    );

    request.template = None;
    request.reference = Some("--dev".into());
    assert_eq!(
        prepare(&request, &settings, &workspace).unwrap_err().code,
        ErrorCode::InvalidArgument
    );

    request.reference = None;
    request.name = Some("CON".into());
    assert_eq!(
        prepare(&request, &settings, &workspace).unwrap_err().code,
        ErrorCode::InvalidArgument
    );
}

#[test]
fn external_path_normalization_strips_verbatim_preserves_unc_spaces_and_unicode() {
    assert_eq!(
        normalize_external_path(Path::new(r"\\?\C:\Dev\Pinora\My Project (café)\Firmware")),
        PathBuf::from(r"C:\Dev\Pinora\My Project (café)\Firmware")
    );
    assert_eq!(
        normalize_external_path(Path::new(r"\\?\UNC\fileserver\pinora share\proj 01")),
        PathBuf::from(r"\\fileserver\pinora share\proj 01")
    );
    assert_eq!(
        normalize_external_path(Path::new(r"C:\Dev\Normal Path\proj")),
        PathBuf::from(r"C:\Dev\Normal Path\proj")
    );

    let s = Scratch::new();
    let unicode_dir = s.0.join("café & spaces");
    fs::create_dir_all(&unicode_dir).unwrap();
    let canonical = fs::canonicalize(&unicode_dir).unwrap();
    let folder_cmd = build_open_command(&canonical, false).unwrap();
    let args: Vec<String> = folder_cmd
        .get_args()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert_eq!(args.len(), 1);
    assert!(!args[0].starts_with(r"\\?\"));
    assert!(args[0].ends_with("café & spaces"));

    if let Ok(editor_cmd) = build_open_command(&canonical, true) {
        let editor_args: Vec<String> = editor_cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(editor_args.len(), 2);
        assert_eq!(editor_args[0], "--");
        assert!(!editor_args[1].starts_with(r"\\?\"));
        assert!(editor_args[1].ends_with("café & spaces"));
    }
}

#[test]
fn cli_contract_evaluation_distinguishes_compatible_outdated_and_partial_builds() {
    let full_help = "pinora create <name> [--template <dir>] [--ref <ref>]\npinora check\npinora test\npinora dev\npinora listcomponents";
    let (compat, outdated, version, _) =
        evaluate_cli_contract(Ok("pinora 0.1.0".into()), Ok(full_help.into()));
    assert!(compat);
    assert!(!outdated);
    assert_eq!(version, "pinora 0.1.0");

    let (compat, outdated, version, detail) = evaluate_cli_contract(
        Err(StudioError::process(
            "Diagnostic exited exit code: 1: [ERROR] Usage: Unknown command '--version'. Run 'esp help' to see them all.",
        )),
        Ok("Available commands:\n  create <name>\n  build\n  listcomponents".into()),
    );
    assert!(!compat);
    assert!(outdated);
    assert_eq!(version, "Legacy (pre-contract)");
    assert!(detail.contains("outdated Pinora CLI"));

    let (compat, outdated, version, detail) = evaluate_cli_contract(
        Ok("pinora 0.1.0".into()),
        Ok("pinora create\npinora build\nlistcomponents".into()),
    );
    assert!(!compat);
    assert!(outdated);
    assert_eq!(version, "pinora 0.1.0");
    assert!(detail.contains("--template"));
    assert!(detail.contains("pinora check"));
}

#[test]
fn cli_discovery_rejects_invalid_configured_paths_without_hardcoded_fallback() {
    let s = Scratch::new();
    let settings = Settings {
        cli_path: display(&s.0.join("does-not-exist.exe")),
        ..Default::default()
    };
    assert_eq!(
        discover_cli(&settings).unwrap_err().code,
        ErrorCode::InvalidPath
    );

    #[cfg(windows)]
    {
        let script = s.0.join("pinora.bat");
        fs::write(&script, "@echo off").unwrap();
        let bat_settings = Settings {
            cli_path: display(&script),
            ..Default::default()
        };
        assert_eq!(
            discover_cli(&bat_settings).unwrap_err().code,
            ErrorCode::InvalidArgument
        );
    }

    let valid_settings = Settings {
        cli_path: display(&std::env::current_exe().unwrap()),
        ..Default::default()
    };
    let found = discover_cli(&valid_settings).unwrap();
    assert_eq!(found.source, "settings");
}

#[test]
fn store_caches_reads_invalidates_on_external_change_and_fails_closed_on_corruption() {
    let s = Scratch::new();
    let store = s.store();

    for _ in 0..10 {
        let data = store.read().unwrap();
        assert_eq!(data.schema_version, 1);
    }
    assert_eq!(store.disk_read_count(), 1);

    store
        .update(|data| {
            data.settings.theme = "light".into();
            Ok(())
        })
        .unwrap();
    let reads_after_update = store.disk_read_count();
    for _ in 0..10 {
        assert_eq!(store.read().unwrap().settings.theme, "light");
    }
    assert_eq!(store.disk_read_count(), reads_after_update);

    let mut external = store.read().unwrap();
    external.settings.view = "list".into();
    external.settings.template_path = "C:/external/template/path".into();
    fs::write(&store.path, serde_json::to_vec_pretty(&external).unwrap()).unwrap();
    let reloaded = store.read().unwrap();
    assert_eq!(reloaded.settings.view, "list");
    assert_eq!(reloaded.settings.template_path, "C:/external/template/path");
    assert_eq!(store.disk_read_count(), reads_after_update + 1);

    fs::write(&store.path, "{corrupt json").unwrap();
    let err = store.read().unwrap_err();
    assert_eq!(err.code, ErrorCode::StoreCorrupt);
}

#[test]
fn structured_errors_serialize_with_code_message_and_optional_detail() {
    let err = StudioError::missing_executable("CLI missing").with_detail("PATH empty");
    let json = serde_json::to_value(&err).unwrap();
    assert_eq!(json["code"], "missing_executable");
    assert_eq!(json["message"], "CLI missing");
    assert_eq!(json["detail"], "PATH empty");

    let simple = StudioError::busy("Runner active");
    let simple_json = serde_json::to_value(&simple).unwrap();
    assert_eq!(simple_json["code"], "busy");
    assert!(simple_json.get("detail").is_none());
}

#[test]
fn workspace_services_manage_catalog_metadata_and_fingerprint() {
    let s = Scratch::new();
    let store = s.store();
    let folder = s.0.join("imported_folder");
    fs::create_dir_all(&folder).unwrap();

    let fp_before = workspace_fingerprint(&store).unwrap();
    assert_eq!(fp_before.store_stamp, "missing");

    let key = import_project(&store, display(&folder)).unwrap();
    let duplicate_key = import_project(&store, display(&folder)).unwrap();
    assert_eq!(key, duplicate_key);

    let fp_after_import = workspace_fingerprint(&store).unwrap();
    assert_ne!(fp_before.store_stamp, fp_after_import.store_stamp);

    save_metadata(
        &store,
        key.clone(),
        ProjectMetadata {
            favorite: true,
            group: "Bench".into(),
            tags: vec![" rust ".into(), "".into(), "rust".into(), "esp32".into()],
            notes: "Notes".into(),
            tasks: vec![],
        },
    )
    .unwrap();
    let saved = store.read().unwrap();
    assert_eq!(saved.metadata[&key].tags, vec!["esp32", "rust"]);

    forget_catalog(&store, key).unwrap();
    assert!(store.read().unwrap().catalog.is_empty());
}

#[test]
fn event_and_capability_payloads_match_frontend_json_contract() {
    let op = Operation {
        id: "op-1".into(),
        project_key: Some("id|root".into()),
        label: "check".into(),
        command: "pinora check".into(),
        cwd: "C:/demo".into(),
        status: "running".into(),
        started: 1_700_000_000_000,
        ended: None,
        exit_code: None,
        message: "Running".into(),
        progress: None,
        logs: vec![],
        dropped: 0,
    };
    let ev = OperationEventPayload {
        kind: OperationEventKind::Created,
        operation: op,
    };
    let ev_json = serde_json::to_value(&ev).unwrap();
    assert_eq!(ev_json["kind"], "created");
    assert_eq!(ev_json["operation"]["id"], "op-1");

    let ws_ev = WorkspaceChangedPayload {
        reason: WorkspaceChangeReason::MetadataSaved,
        project_key: Some("id|root".into()),
    };
    let ws_json = serde_json::to_value(&ws_ev).unwrap();
    assert_eq!(ws_json["reason"], "metadata_saved");
    assert_eq!(ws_json["project_key"], "id|root");

    let caps = RuntimeCapabilities::current();
    let caps_json = serde_json::to_value(&caps).unwrap();
    assert_eq!(caps_json["supports_tree_stop"], cfg!(windows));
    assert_eq!(caps_json["platform"], std::env::consts::OS);
}
