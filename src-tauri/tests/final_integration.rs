use pinora_studio_lib::{
    config::RuntimeCapabilities,
    models::{JobRequest, ProjectMetadata, ProjectTask, Settings, StudioStore},
    services::{
        cli::CliManager,
        discovery,
        jobs::{self, Jobs},
        projects::ProjectManager,
        repositories::RepositoryManager,
        studio::{
            migration::{migrate_legacy_data_dir, resolve_app_data_with_migration},
            StudioManager,
        },
        template::TemplateManager,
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

struct TempDir(PathBuf);
impl TempDir {
    fn new(prefix: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "pinora-studio-p10-{prefix}-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        Self(dir)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        for _ in 0..5 {
            if fs::remove_dir_all(&self.0).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(80));
        }
    }
}

struct EnvGuard {
    key: &'static str,
    prev: Option<std::ffi::OsString>,
}
impl EnvGuard {
    fn set(key: &'static str, value: &Path) -> Self {
        let prev = std::env::var_os(key);
        std::env::set_var(key, value);
        Self { key, prev }
    }
}
impl Drop for EnvGuard {
    fn drop(&mut self) {
        match &self.prev {
            Some(v) => std::env::set_var(self.key, v),
            None => std::env::remove_var(self.key),
        }
    }
}

fn build_fake_template(root: &Path) {
    fs::create_dir_all(root.join("Firmware_Templates/src")).unwrap();
    fs::create_dir_all(root.join("protocol/src")).unwrap();
    fs::create_dir_all(root.join("UI_GPUI/src")).unwrap();
    fs::write(
        root.join("pinora.toml"),
        "schema_version = 1\n[project]\nname = \"Pinora_Template\"\nversion = \"0.8.0-alpha\"\n[paths]\nfirmware = \"Firmware_Templates\"\nui = \"UI_GPUI\"\nconfig = \".espConfig\"\n",
    )
    .unwrap();
    fs::write(
        root.join("Firmware_Templates/Cargo.toml"),
        "[package]\nname = \"pinora-fw\"\nversion = \"0.8.0-alpha\"\nedition = \"2021\"\n",
    )
    .unwrap();
    fs::write(
        root.join("protocol/Cargo.toml"),
        "[package]\nname = \"pinora-protocol\"\nversion = \"0.8.0-alpha\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(
        root.join("UI_GPUI/Cargo.toml"),
        "[package]\nname = \"pinora-studio\"\nversion = \"0.8.0-alpha\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(root.join("justfile"), "run-ui:\n    cargo run\n").unwrap();
}

#[test]
fn cross_feature_shared_caches_migration_concurrency_and_shutdown_invariants() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let temp = TempDir::new("cross-feature");
    let pinora_home = temp.path().join("pinora_home");
    fs::create_dir_all(&pinora_home).unwrap();
    let _env = EnvGuard::set("PINORA_HOME", &pinora_home);

    // 1. Concurrent startup migration safety: race two threads against the same fresh target.
    let parent_appdata = temp.path().join("appdata");
    let legacy_dir = parent_appdata.join("com.adeun.pinora_studio");
    let target_dir = parent_appdata.join("com.adeun.pinora-studio");
    fs::create_dir_all(&legacy_dir).unwrap();
    let mut legacy_store = StudioStore::default();
    legacy_store.settings.theme = "light".into();
    legacy_store.metadata.insert(
        "test-uuid|c:/tmp/proj".into(),
        ProjectMetadata {
            favorite: true,
            group: "Bench".into(),
            tags: vec!["esp32".into()],
            notes: "Keep user note".into(),
            tasks: vec![ProjectTask {
                id: "t1".into(),
                title: "Verify migration".into(),
                status: "todo".into(),
                milestone: "v1".into(),
            }],
        },
    );
    fs::write(
        legacy_dir.join("studio.json"),
        serde_json::to_string_pretty(&legacy_store).unwrap(),
    )
    .unwrap();

    let l1 = legacy_dir.clone();
    let t1 = target_dir.clone();
    let l2 = legacy_dir.clone();
    let t2 = target_dir.clone();
    let h1 = std::thread::spawn(move || migrate_legacy_data_dir(&l1, &t1));
    let h2 = std::thread::spawn(move || migrate_legacy_data_dir(&l2, &t2));
    let r1 = h1.join().expect("thread 1");
    let r2 = h2.join().expect("thread 2");

    assert!(
        r1.status == "migrated" || r2.status == "migrated",
        "expected one thread to migrate: r1={} r2={}",
        r1.status,
        r2.status
    );
    assert!(
        matches!(r1.status.as_str(), "migrated" | "already_synced" | "locked"),
        "unexpected r1 status: {}",
        r1.status
    );
    assert!(
        matches!(r2.status.as_str(), "migrated" | "already_synced" | "locked"),
        "unexpected r2 status: {}",
        r2.status
    );
    assert!(legacy_dir.join("studio.json").exists());
    assert!(!target_dir.join("studio.lock").exists());
    let migrated_store = Store::new(target_dir.join("studio.json"));
    let loaded = migrated_store.read().expect("read migrated target store");
    assert_eq!(loaded.settings.theme, "light");
    assert_eq!(
        loaded.metadata.get("test-uuid|c:/tmp/proj").unwrap().notes,
        "Keep user note"
    );

    // 2. Cross-feature shared cache cooperation: StudioInfo -> TemplateManager -> StudioInfo.
    let jobs = Jobs::with_worker_path(PathBuf::from(env!("CARGO_BIN_EXE_pinora_studio")));
    let fake_tpl = temp.path().join("fake_template");
    build_fake_template(&fake_tpl);
    let mut settings = Settings {
        template_path: fake_tpl.to_string_lossy().to_string(),
        ..Default::default()
    };
    settings.repositories.insert(
        "pinora_template".into(),
        fake_tpl.to_string_lossy().to_string(),
    );
    workspace::save_settings(&migrated_store, &jobs, settings).unwrap();

    let repos = RepositoryManager::default();
    let template = TemplateManager::default();
    let cli = CliManager::default();
    let (_, mig_report) =
        resolve_app_data_with_migration(target_dir.clone(), Some(target_dir.clone()));
    let studio = StudioManager::new(None, true, mig_report);
    let caps = RuntimeCapabilities::current();

    let cold_info = studio
        .inspect(
            &migrated_store,
            &repos,
            &template,
            &cli,
            &caps,
            false,
            false,
        )
        .expect("cold studio inspect");
    let cold_tpl = cold_info
        .health
        .iter()
        .find(|h| h.id == "pinora_template")
        .expect("pinora_template health item");
    assert_eq!(cold_tpl.status, "not_inspected");
    assert!(!cold_tpl.cached);

    let tpl_snap = template
        .inspect_workspace(&migrated_store, &repos, false, false)
        .expect("inspect fake template");
    assert_eq!(tpl_snap.workspace_status, "ready");
    let warm_info = studio
        .inspect(
            &migrated_store,
            &repos,
            &template,
            &cli,
            &caps,
            false,
            false,
        )
        .expect("warm studio inspect");
    let warm_tpl = warm_info
        .health
        .iter()
        .find(|h| h.id == "pinora_template")
        .expect("pinora_template warm health item");
    assert_eq!(warm_tpl.status, "healthy");
    assert!(warm_tpl.cached);

    // 3. Shutdown guard & persistence invariants (without weakening close protection).
    assert!(!jobs.busy(), "idle Jobs must allow graceful window close");
    let recovered_store = Store::new(target_dir.join("studio.json"));
    let persisted = recovered_store.read().unwrap();
    assert_eq!(persisted.schema_version, 1);
    assert!(persisted.metadata.contains_key("test-uuid|c:/tmp/proj"));
}

#[test]
#[ignore = "live isolated end-to-end verification using maintainer's prebuilt pinora_cli release binary and local Pinora_Templat; run with --ignored --nocapture"]
fn live_readonly_real_cli_isolated_end_to_end_workflow() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let real_cli = PathBuf::from(r"C:\Dev\Pinora\pinora_cli\target\release\pinora.exe");
    let real_template = PathBuf::from(r"C:\Dev\Pinora\Pinora_Templat");
    if !real_cli.is_file() || !real_template.is_dir() {
        eprintln!(
            "SKIP: prebuilt CLI ({}) or local template ({}) unavailable",
            real_cli.display(),
            real_template.display()
        );
        return;
    }

    let temp = TempDir::new("real-cli-e2e");
    let isolated_pinora_home = temp.path().join("pinora_home");
    let isolated_studio_home = temp.path().join("studio_home");
    let projects_parent = temp.path().join("projects");
    fs::create_dir_all(&isolated_pinora_home).unwrap();
    fs::create_dir_all(&isolated_studio_home).unwrap();
    fs::create_dir_all(&projects_parent).unwrap();
    let _env_pinora = EnvGuard::set("PINORA_HOME", &isolated_pinora_home);
    let _env_studio = EnvGuard::set("PINORA_STUDIO_HOME", &isolated_studio_home);

    let store = Arc::new(Store::new(isolated_studio_home.join("studio.json")));
    let jobs = Arc::new(Jobs::with_worker_path(PathBuf::from(env!(
        "CARGO_BIN_EXE_pinora_studio"
    ))));
    let pm = ProjectManager::default();

    let settings = Settings {
        cli_path: real_cli.to_string_lossy().to_string(),
        template_path: real_template.to_string_lossy().to_string(),
        ..Default::default()
    };
    workspace::save_settings(&store, &jobs, settings.clone()).expect("save isolated settings");

    // 1. Verify Studio classifies real pinora.exe (0.2.0-dev.1) as compatible!
    let diag = tools::diagnose(&settings);
    eprintln!(
        "REAL_CLI_DIAG: found={} compatible={} version={:?} detail={}",
        diag.cli_found, diag.compatible, diag.version, diag.detail
    );
    assert!(diag.cli_found, "configured real CLI must be found");
    assert!(
        diag.compatible,
        "real 0.2.0-dev.1 CLI must satisfy Studio contract"
    );

    // 2. Run real `pinora create` via Studio's Jobs worker into isolated temp parent + PINORA_HOME!
    let t0 = Instant::now();
    let ws0 = discovery::load_workspace(&store).unwrap();
    let cli_caps = pm.probe_cache().probe(&ws0.store.settings, true);
    let create_req = JobRequest {
        action: "create".into(),
        project_key: None,
        name: Some("phase10_smoke_proj".into()),
        parent: Some(projects_parent.to_string_lossy().to_string()),
        template: Some(real_template.to_string_lossy().to_string()),
        reference: None,
        profile: None,
        firmware_source: None,
        ui_source: None,
        protocol_source: None,
        target: None,
    };
    let worker =
        jobs::prepare_with_capabilities(&create_req, &ws0.store.settings, &ws0, Some(&cli_caps))
            .expect("prepare real pinora create");
    let op = jobs
        .start(worker, create_req, None, Arc::clone(&store))
        .expect("start real pinora create");

    let finished = loop {
        let runs = jobs.list_with_history(&store).unwrap();
        let current = runs.into_iter().find(|r| r.id == op.id).unwrap();
        if current.status != "running" && current.status != "stopping" {
            break current;
        }
        assert!(
            t0.elapsed() < Duration::from_secs(60),
            "real pinora create timed out"
        );
        std::thread::sleep(Duration::from_millis(120));
    };
    eprintln!(
        "REAL_CLI_CREATE: status={} exit_code={:?} elapsed_ms={} message={} logs={}",
        finished.status,
        finished.exit_code,
        t0.elapsed().as_millis(),
        finished.message,
        finished.logs.len()
    );
    assert_eq!(
        finished.status,
        "succeeded",
        "real pinora create failed: {} | logs: {:?}",
        finished.message,
        finished.logs.iter().map(|l| &l.text).collect::<Vec<_>>()
    );
    assert_eq!(finished.exit_code, Some(0));
    assert!(!jobs.busy(), "Jobs must return to idle after completion");

    // 3. Verify real registry & project metadata files generated in isolated PINORA_HOME.
    let created_root = projects_parent.join("phase10_smoke_proj");
    assert!(created_root.join(".pinora/project_config.json").is_file());
    let has_modern_reg = isolated_pinora_home.join("projects.json").is_file();
    let has_legacy_reg = isolated_pinora_home
        .join("esp_rust_projects.json")
        .is_file();
    eprintln!(
        "REAL_CLI_REGISTRIES: projects.json={} esp_rust_projects.json={}",
        has_modern_reg, has_legacy_reg
    );
    assert!(
        has_modern_reg || has_legacy_reg,
        "real CLI must register project in isolated PINORA_HOME"
    );

    // 4. Studio discovers the real created project and inspects its components & operations.
    let ws = discovery::load_workspace(&store).expect("discover real created project");
    let proj = ws
        .projects
        .iter()
        .find(|p| p.name == "phase10_smoke_proj")
        .expect("real created project discovered by Studio");
    eprintln!(
        "REAL_PROJECT_DISCOVERED: key={} status={} schema={:?} ui_variant={} parts={} workflows={:?}",
        proj.key, proj.status, proj.schema_version, proj.ui_variant, proj.parts.len(), proj.workflows
    );
    assert_eq!(proj.status, "ready");

    let detail = pm
        .inspect_detail(&store, &proj.key, false)
        .expect("inspect real created project detail");
    eprintln!(
        "REAL_PROJECT_DETAIL: components={} pinora_toml={} commands={} ops={}",
        detail.components.len(),
        detail.pinora_toml.is_some(),
        detail.commands.len(),
        detail.operations.len()
    );
    assert!(!detail.components.is_empty());

    // 5. Execute real read-only `pinora doctor` operation via Studio Jobs runner.
    let doc_req = JobRequest {
        action: "doctor".into(),
        project_key: Some(proj.key.clone()),
        name: None,
        parent: None,
        template: None,
        reference: None,
        profile: None,
        firmware_source: None,
        ui_source: None,
        protocol_source: None,
        target: None,
    };
    let doc_worker =
        jobs::prepare_with_capabilities(&doc_req, &ws.store.settings, &ws, Some(&cli_caps))
            .expect("prepare real pinora doctor");
    let doc_op = jobs
        .start(doc_worker, doc_req, None, Arc::clone(&store))
        .expect("start real pinora doctor");
    let doc_done = loop {
        let runs = jobs.list_with_history(&store).unwrap();
        let current = runs.into_iter().find(|r| r.id == doc_op.id).unwrap();
        if current.status != "running" && current.status != "stopping" {
            break current;
        }
        assert!(
            t0.elapsed() < Duration::from_secs(90),
            "real doctor timed out"
        );
        std::thread::sleep(Duration::from_millis(100));
    };
    eprintln!(
        "REAL_CLI_DOCTOR: status={} exit_code={:?} message={}",
        doc_done.status, doc_done.exit_code, doc_done.message
    );
    assert!(
        doc_done.exit_code.is_some(),
        "real doctor must complete with deterministic exit code"
    );

    // 6. Save user metadata (note + favorite), simulate Studio restart, verify rediscovery & persistence!
    workspace::save_metadata(
        &store,
        proj.key.clone(),
        ProjectMetadata {
            favorite: true,
            group: "Phase10".into(),
            tags: vec!["real-cli".into()],
            notes: "Survives restart".into(),
            tasks: vec![],
        },
    )
    .expect("save project metadata");

    let restarted_store = Store::new(isolated_studio_home.join("studio.json"));
    let ws_after_restart =
        discovery::load_workspace(&restarted_store).expect("rediscover after restart");
    assert!(ws_after_restart
        .projects
        .iter()
        .any(|p| p.key == proj.key && p.status == "ready"));
    assert_eq!(
        ws_after_restart
            .store
            .metadata
            .get(&proj.key)
            .expect("metadata persisted")
            .notes,
        "Survives restart"
    );
    assert!(!isolated_studio_home.join("studio.lock").exists());
    assert!(!isolated_studio_home.join("studio.runner.lock").exists());
}
