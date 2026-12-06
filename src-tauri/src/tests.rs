use crate::{
    config::{display_path as display, validate_project_name as name_error},
    models::*,
    services::{
        discovery::{inspect_project as inspect, load_workspace_at as load_at},
        jobs::*,
        registry::read_registry,
    },
    store::*,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../test/runs")
            .join(format!("native-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }
    fn store(&self) -> Store {
        Store::new(self.0.join("studio.json"))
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
    fs::write(root.join("justfile"), "build-firmware:\n    echo fixture\ncheck-all:\n    echo fixture\ntest:\n    echo fixture\ndev:\n    echo fixture\n").unwrap();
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
        let text = format!("{{\"task\":\"create\",\"stage\":\"Started\",\"message\":\"start\",\"step\":0,\"total\":0{detail}}}");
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
    assert!(read_registry(&path).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "not JSON");
    let store = s.store();
    fs::write(&store.path, "broken").unwrap();
    assert!(store
        .update(|data| {
            data.settings.theme = "light".into();
            Ok(())
        })
        .is_err());
    assert_eq!(fs::read_to_string(&store.path).unwrap(), "broken");
    let data = StudioStore {
        schema_version: 9,
        ..Default::default()
    };
    fs::write(&store.path, serde_json::to_vec(&data).unwrap()).unwrap();
    assert!(store.read().is_err());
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
    assert!(store.update(|_| Ok(())).is_err());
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
        store_path: "test".into(),
        store: StudioStore::default(),
    };
    let mut request = JobRequest {
        action: "check".into(),
        project_key: Some(p.key),
        name: None,
        parent: None,
        template: None,
        reference: None,
    };
    let prepared = prepare(&request, &settings, &workspace).unwrap();
    assert_eq!(prepared.args, ["check"]);
    assert_eq!(
        prepared.cwd,
        PathBuf::from(display(&fs::canonicalize(&root).unwrap()))
    );
    request.action = "run".into();
    assert!(prepare(&request, &settings, &workspace).is_err());
    request.action = "create".into();
    request.name = Some("abc".into());
    request.parent = Some(display(&s.0));
    request.project_key = None;
    let prepared = prepare(&request, &settings, &workspace).unwrap();
    assert_eq!(prepared.args[1], "abc");
    assert!(!prepared.args.iter().any(|s| s == "--dev"));
    request.template = Some(display(&s.0));
    request.reference = Some("main".into());
    assert!(prepare(&request, &settings, &workspace).is_err());
    request.template = None;
    request.reference = Some("--dev".into());
    assert!(prepare(&request, &settings, &workspace).is_err());
    request.reference = None;
    request.name = Some("CON".into());
    assert!(prepare(&request, &settings, &workspace).is_err());
}
#[cfg(windows)]
fn runner(s: &Scratch) -> (Arc<Jobs>, Arc<Store>) {
    let exe = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../test/build/native/debug/pinora_studio.exe");
    assert!(
        exe.is_file(),
        "Run cargo build --offline --target-dir ../test/build/native before process tests"
    );
    let jobs = Jobs::with_worker_path(exe);
    (Arc::new(jobs), Arc::new(s.store()))
}
#[cfg(windows)]
fn run_script(s: &Scratch, jobs: &Arc<Jobs>, store: Arc<Store>, script: &str) -> Operation {
    let file = s.0.join(format!("fake-{}.ps1", uuid::Uuid::new_v4()));
    fs::write(&file, script).unwrap();
    let worker = WorkerRequest {
        executable: PathBuf::from("C:/Windows/System32/WindowsPowerShell/v1.0/powershell.exe"),
        args: vec![
            "-NoProfile".into(),
            "-ExecutionPolicy".into(),
            "Bypass".into(),
            "-File".into(),
            display(&file),
        ],
        cwd: s.0.clone(),
    };
    jobs.start(
        worker,
        JobRequest {
            action: "test".into(),
            project_key: None,
            name: None,
            parent: None,
            template: None,
            reference: None,
        },
        None,
        store,
    )
    .unwrap()
}
#[cfg(windows)]
fn wait(jobs: &Jobs, id: &str) -> Operation {
    let start = Instant::now();
    while jobs.busy() {
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "Operation did not finish"
        );
        std::thread::sleep(Duration::from_millis(30));
    }
    jobs.snapshot()
        .unwrap()
        .into_iter()
        .find(|o| o.id == id)
        .unwrap()
}
#[cfg(windows)]
#[test]
fn process_drains_large_stderr_and_bounds_logs_exit_beats_finished() {
    let s = Scratch::new();
    let (jobs, store) = runner(&s);
    let op = run_script(
        &s,
        &jobs,
        store.clone(),
        r#"
[Console]::Out.WriteLine('{"task":"test","stage":"Started","message":"prepare","detail":null,"step":0,"total":0}')
[Console]::Out.WriteLine('malformed {json')
for ($i=0;$i -lt 1100;$i++) { [Console]::Error.WriteLine(('diagnostic-'+$i+' '+('x'*500))) }
[Console]::Out.WriteLine('{"task":"test","stage":"Finished","message":"seems done","detail":null,"step":2,"total":2}')
[Console]::Error.WriteLine('late stderr')
exit 7
"#,
    );
    let result = wait(&jobs, &op.id);
    assert_eq!(result.status, "failed");
    assert_eq!(result.exit_code, Some(7));
    assert_eq!(result.logs.len(), LOG_LIMIT);
    assert!(result.dropped > 0);
    assert!(result.logs.iter().any(|l| l.text == "late stderr"));
    assert_eq!(result.progress.unwrap().stage, "Finished");
    let persisted = store.read().unwrap();
    assert_eq!(persisted.history[0].status, "failed");
    assert!(persisted.history[0].logs.is_empty());
}
#[cfg(windows)]
#[test]
fn process_without_terminal_event_succeeds_only_on_exit_and_spawn_failure_fails() {
    let s = Scratch::new();
    let (jobs, store) = runner(&s);
    let op = run_script(
        &s,
        &jobs,
        store.clone(),
        "[Console]::Out.WriteLine('raw output'); exit 0",
    );
    let result = wait(&jobs, &op.id);
    assert_eq!(result.status, "succeeded");
    assert!(result.progress.is_none());
    let worker = WorkerRequest {
        executable: s.0.join("missing.exe"),
        args: vec![],
        cwd: s.0.clone(),
    };
    let op = jobs
        .start(
            worker,
            JobRequest {
                action: "test".into(),
                project_key: None,
                name: None,
                parent: None,
                template: None,
                reference: None,
            },
            None,
            store,
        )
        .unwrap();
    let result = wait(&jobs, &op.id);
    assert_eq!(result.status, "failed");
    assert!(result
        .logs
        .iter()
        .any(|l| l.text.contains("Cannot start CLI")));
}
#[cfg(windows)]
#[test]
fn cancellation_owns_descendants_and_duplicate_starts_are_rejected() {
    let s = Scratch::new();
    let (jobs, store) = runner(&s);
    let marker = s.0.join("descendant-started.txt");
    let script = format!(
        r#"Start-Process -FilePath 'C:/Windows/System32/WindowsPowerShell/v1.0/powershell.exe' -ArgumentList '-NoProfile','-Command',"[IO.File]::WriteAllText('{}','started'); Start-Sleep -Seconds 60" -WindowStyle Hidden
[Console]::Out.WriteLine('waiting')
Start-Sleep -Seconds 60
"#,
        marker.display()
    );
    let op = run_script(&s, &jobs, store.clone(), &script);
    let start = Instant::now();
    while !marker.is_file() {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(30));
    }
    let worker = WorkerRequest {
        executable: PathBuf::from("missing.exe"),
        args: vec![],
        cwd: s.0.clone(),
    };
    assert!(jobs
        .start(
            worker,
            JobRequest {
                action: "test".into(),
                project_key: None,
                name: None,
                parent: None,
                template: None,
                reference: None
            },
            None,
            store.clone()
        )
        .is_err());
    let (other_instance, _) = runner(&s);
    let worker = WorkerRequest {
        executable: PathBuf::from("missing.exe"),
        args: vec![],
        cwd: s.0.clone(),
    };
    assert!(other_instance
        .start(
            worker,
            JobRequest {
                action: "test".into(),
                project_key: None,
                name: None,
                parent: None,
                template: None,
                reference: None
            },
            None,
            store
        )
        .is_err());
    jobs.stop(&op.id).unwrap();
    let result = wait(&jobs, &op.id);
    assert_eq!(result.status, "cancelled");
}

#[test]
fn external_path_normalization_strips_verbatim_preserves_unc_spaces_and_unicode() {
    use crate::config::normalize_external_path;
    use crate::services::tools::build_open_command;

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
    use crate::error::StudioError;
    use crate::services::tools::evaluate_cli_contract;

    let full_help = "pinora create <name> [--template <dir>] [--ref <ref>]\npinora check\npinora test\npinora dev\npinora listcomponents";
    let (compat, outdated, version, _) =
        evaluate_cli_contract(Ok("pinora 0.1.0".into()), Ok(full_help.into()));
    assert!(compat);
    assert!(!outdated);
    assert_eq!(version, "pinora 0.1.0");

    // Known legacy installed CLI rejects --version with "Run 'esp help'"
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

    // Binary reporting 0.1.0 but missing required help tokens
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
fn store_caches_reads_invalidates_on_external_change_and_fails_closed_on_corruption() {
    use crate::error::ErrorCode;

    let s = Scratch::new();
    let store = s.store();

    // First read populates cache for missing file; repeated reads hit memory only.
    for _ in 0..10 {
        let data = store.read().unwrap();
        assert_eq!(data.schema_version, 1);
    }
    assert_eq!(store.disk_read_count(), 1);

    // Update writes atomically and refreshes cache; subsequent reads need zero disk reads.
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

    // External modification with different length invalidates cache immediately.
    let mut external = store.read().unwrap();
    external.settings.view = "list".into();
    external.settings.template_path = "C:/external/template/path".into();
    fs::write(&store.path, serde_json::to_vec_pretty(&external).unwrap()).unwrap();
    let reloaded = store.read().unwrap();
    assert_eq!(reloaded.settings.view, "list");
    assert_eq!(reloaded.settings.template_path, "C:/external/template/path");
    assert_eq!(store.disk_read_count(), reads_after_update + 1);

    // External corruption must fail closed (never serve stale cached data).
    fs::write(&store.path, "{corrupt json").unwrap();
    let err = store.read().unwrap_err();
    assert_eq!(err.code, ErrorCode::StoreCorrupt);
}
