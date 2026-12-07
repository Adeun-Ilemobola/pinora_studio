//! Deterministic Phase 07 integration tests for Pinora CLI executable probing,
//! source contract inspection, legacy & versioned project registries, global
//! `config.json` inspection, template provider matching, compatibility diagnostics,
//! caching, and read-only path safety.

use pinora_studio_lib::{
    error::ErrorCode,
    models::Settings,
    services::{
        cli::{
            configuration::inspect_cli_configuration_at, executable::ExecutableProbeCache,
            registry::inspect_cli_registries_at, CliManager, CLI_REPO_ID,
        },
        github::GitHubClient,
        repositories::RepositoryManager,
        template::{TemplateManager, TEMPLATE_REPO_ID},
    },
    store::Store,
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("{prefix}-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn store(&self) -> Store {
        Store::new(self.0.join("studio.json"))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write_file(root: &Path, rel: &str, content: &str) {
    let full = root.join(rel);
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(full, content).unwrap();
}

fn offline_repo_manager() -> RepositoryManager {
    let gh = GitHubClient::new("http://127.0.0.1:9", Duration::from_millis(200), false).unwrap();
    RepositoryManager::new(gh, Duration::from_secs(60), Duration::from_secs(60), false)
}

/// Compiles one tiny real native executable into `dir` whose behavior switches on
/// its own filename stem (`legacy`, `compat`, `partial`, `emptyver`, `broken`, `slow`),
/// exercising the full production `.exe` discovery and subprocess probe paths.
fn build_fixture_binaries(dir: &Path) -> PathBuf {
    let src = dir.join("fixture_cli.rs");
    let base_bin = dir.join(if cfg!(windows) {
        "base_fixture.exe"
    } else {
        "base_fixture"
    });
    fs::write(
        &src,
        r#"
use std::{env, process, thread, time::Duration};
fn main() {
    let stem = env::current_exe()
        .ok()
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().to_string()))
        .unwrap_or_default();
    let arg = env::args().nth(1).unwrap_or_default();
    match stem.as_str() {
        "legacy" => {
            if arg == "--version" {
                eprintln!("[ERROR] Usage: Unknown command '--version'. Run `esp help` to see them all.");
            } else {
                println!("Available commands:\n  create <name>  Create\n  build  Build\n  run  Run");
            }
        }
        "compat" => {
            if arg == "--version" {
                println!("pinora 0.2.0-dev.1");
            } else {
                println!("Usage: pinora [OPTIONS] [COMMAND]\n  --json\nCommands:\n  create  Scaffold\n  build  Build\n  check  Check\n  test  Test\n  dev  Dev\n  listcomponents  List\n  source  Sources\n  profile  Profiles\n  project  Projects");
            }
        }
        "partial" => {
            if arg == "--version" {
                println!("pinora 0.1.0-partial");
            } else {
                println!("Usage: pinora [OPTIONS] [COMMAND]\nCommands:\n  create  Scaffold\n  build  Build");
            }
        }
        "emptyver" => {
            if arg != "--version" {
                println!("pinora check pinora test pinora dev --template --ref listcomponents");
            }
        }
        "broken" => {
            eprintln!("fatal: malformed CLI fixture");
            process::exit(2);
        }
        "slow" => {
            thread::sleep(Duration::from_secs(5));
        }
        _ => {}
    }
}
"#,
    )
    .unwrap();
    let out = Command::new("rustc")
        .arg(&src)
        .arg("-o")
        .arg(&base_bin)
        .output()
        .expect("rustc available for test fixture");
    assert!(
        out.status.success(),
        "rustc failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    base_bin
}

fn clone_fixture(base_bin: &Path, dir: &Path, stem: &str) -> PathBuf {
    let name = if cfg!(windows) {
        format!("{stem}.exe")
    } else {
        stem.to_string()
    };
    let target = dir.join(name);
    fs::copy(base_bin, &target).unwrap();
    target
}

#[test]
fn executable_probing_distinguishes_missing_legacy_compatible_partial_empty_malformed_and_timeout()
{
    let ws = TempDir::new("cli_probe");
    let base_bin = build_fixture_binaries(&ws.0);
    let cache = ExecutableProbeCache::default();

    // 1. Missing configured executable
    let missing_settings = Settings {
        cli_path: ws.0.join("does_not_exist.exe").to_string_lossy().into(),
        ..Default::default()
    };
    let missing = cache.probe(&missing_settings, true);
    assert_eq!(missing.status, "not_found");
    assert!(!missing.available);

    // 2. Legacy pre-contract CLI
    let legacy = clone_fixture(&base_bin, &ws.0, "legacy");
    let legacy_res = cache.probe(
        &Settings {
            cli_path: legacy.to_string_lossy().into(),
            ..Default::default()
        },
        true,
    );
    assert_eq!(legacy_res.status, "incompatible");
    assert!(legacy_res
        .supported_commands
        .contains(&"create".to_string()));
    assert!(!legacy_res.missing_capabilities.is_empty());

    // 3. Compatible CLI fixture + probe cache reuse
    let compat = clone_fixture(&base_bin, &ws.0, "compat");
    let compat_settings = Settings {
        cli_path: compat.to_string_lossy().into(),
        ..Default::default()
    };
    let compat_res = cache.probe(&compat_settings, true);
    assert_eq!(compat_res.status, "compatible");
    assert_eq!(
        compat_res.reported_version.as_deref(),
        Some("pinora 0.2.0-dev.1")
    );
    assert!(compat_res.supports_json_output);
    assert!(compat_res.supports_provider_flags);
    assert!(!compat_res.probe_cached);

    let cached_hit = cache.probe(&compat_settings, false);
    assert!(cached_hit.probe_cached);
    assert_eq!(cached_hit.status, "compatible");

    // 4. Partially compatible fixture
    let partial = clone_fixture(&base_bin, &ws.0, "partial");
    let partial_res = cache.probe(
        &Settings {
            cli_path: partial.to_string_lossy().into(),
            ..Default::default()
        },
        true,
    );
    assert_eq!(partial_res.status, "partially_compatible");
    assert!(partial_res
        .missing_capabilities
        .contains(&"check".to_string()));

    // 5. Empty --version output with valid help -> version_unavailable
    let empty_ver = clone_fixture(&base_bin, &ws.0, "emptyver");
    let empty_res = cache.probe(
        &Settings {
            cli_path: empty_ver.to_string_lossy().into(),
            ..Default::default()
        },
        true,
    );
    assert_eq!(empty_res.status, "version_unavailable");

    // 6. Malformed/failing help probe -> probe_failed
    let broken = clone_fixture(&base_bin, &ws.0, "broken");
    let broken_res = cache.probe(
        &Settings {
            cli_path: broken.to_string_lossy().into(),
            ..Default::default()
        },
        true,
    );
    assert_eq!(broken_res.status, "probe_failed");

    // 7. Probe timeout -> probe_failed with timeout message
    let slow = clone_fixture(&base_bin, &ws.0, "slow");
    let slow_res = cache.probe_with_timeout(
        &Settings {
            cli_path: slow.to_string_lossy().into(),
            ..Default::default()
        },
        true,
        Duration::from_millis(200),
    );
    assert_eq!(slow_res.status, "probe_failed");
    assert!(slow_res.detail.contains("timed out"));
}

#[test]
fn registry_and_configuration_inspection_handle_v1_v2_duplicates_missing_invalid_and_redaction() {
    let ws = TempDir::new("cli_reg_cfg");

    let id1 = uuid::Uuid::new_v4().to_string();
    let id2 = uuid::Uuid::new_v4().to_string();

    let p1 = ws.0.join("proj_v1");
    let p1_dup = ws.0.join("proj_v1_copy");
    let p2 = ws.0.join("proj_v2");
    let p_missing = ws.0.join("proj_gone");

    write_file(
        &p1,
        ".pinora/project_config.json",
        &format!(
            r#"{{"id":"{id1}","project_name":"alpha_v1","firmware_path":"Firmware","ui_path":"UI"}}"#
        ),
    );
    write_file(&p1, "pinora.toml", "schema_version = 1\n");

    write_file(
        &p1_dup,
        ".pinora/project_config.json",
        &format!(
            r#"{{"id":"{id1}","project_name":"alpha_v1_copy","firmware_path":"Firmware","ui_path":"UI"}}"#
        ),
    );

    write_file(
        &p2,
        ".pinora/project_config.json",
        &format!(
            r#"{{"schema_version":2,"project_type":"pinora","id":"{id2}","project_name":"beta_v2","components":{{"ui":{{"provider":"gpui","path":"UI_GPUI"}}}}}}"#
        ),
    );

    let legacy_reg = ws.0.join("esp_rust_projects.json");
    fs::write(
        &legacy_reg,
        serde_json::json!([
            {
                "id": id1,
                "project_name": "alpha_v1",
                "firmware_path": p1.join("Firmware").to_string_lossy(),
                "ui_path": p1.join("UI").to_string_lossy(),
                "build_command": "just build-firmware",
                "flash_command": "just flash",
                "install_components": []
            },
            {
                "id": id1,
                "project_name": "alpha_v1_copy",
                "firmware_path": p1_dup.join("Firmware").to_string_lossy(),
                "ui_path": p1_dup.join("UI").to_string_lossy(),
                "build_command": "just build-firmware",
                "flash_command": "just flash",
                "install_components": []
            },
            {
                "id": uuid::Uuid::new_v4().to_string(),
                "project_name": "gone_proj",
                "firmware_path": p_missing.join("Firmware").to_string_lossy(),
                "ui_path": p_missing.join("UI").to_string_lossy(),
                "build_command": "",
                "flash_command": "",
                "install_components": []
            }
        ])
        .to_string(),
    )
    .unwrap();

    let versioned_idx = ws.0.join("projects.json");
    fs::write(
        &versioned_idx,
        serde_json::json!({
            "schema_version": 1,
            "projects": [{ "id": id2, "root": p2.to_string_lossy() }],
            "unresolved_legacy": []
        })
        .to_string(),
    )
    .unwrap();

    let reg = inspect_cli_registries_at(
        Some(ws.0.to_string_lossy().into()),
        &legacy_reg,
        &versioned_idx,
    );
    assert_eq!(reg.legacy_registry_status, "valid");
    assert_eq!(reg.versioned_index_status, "valid");
    assert_eq!(reg.entries.len(), 4);
    assert_eq!(reg.duplicate_ids, vec![id1.clone()]);
    assert_eq!(reg.missing_count, 1);
    assert!(reg
        .entries
        .iter()
        .any(|e| e.name == "beta_v2" && e.project_config_schema == "v2_components"));

    // Configuration: missing -> using_defaults
    let cfg_path = ws.0.join("config.json");
    let cfg_def = inspect_cli_configuration_at(None, &cfg_path);
    assert_eq!(cfg_def.status, "using_defaults");
    assert_eq!(cfg_def.active_profile.as_deref(), Some("default"));

    // Configuration: valid v1 with credential URL redaction
    fs::write(
        &cfg_path,
        serde_json::json!({
            "schema_version": 1,
            "active_profile": "gpui_dev",
            "profiles": {
                "gpui_dev": { "ui": "my_gpui" }
            },
            "sources": {
                "my_gpui": {
                    "kind": "git",
                    "url": "https://user:secret_pass@github.com/Adeun-Ilemobola/Pinora_Templat.git?token=abc",
                    "ref": "feature/ui-gpui-migration",
                    "provider": "gpui"
                }
            },
            "defaults": { "firmware_toolchain": "esp-1.93", "firmware_profile": "release" },
            "output": { "json": false, "progress": "json-lines" }
        })
        .to_string(),
    )
    .unwrap();
    let cfg_valid = inspect_cli_configuration_at(None, &cfg_path);
    assert_eq!(cfg_valid.status, "valid");
    assert_eq!(cfg_valid.active_profile.as_deref(), Some("gpui_dev"));
    assert!(!cfg_valid.sources[0].location.contains("secret_pass"));
    assert!(!cfg_valid.sources[0].location.contains("token=abc"));
    assert!(cfg_valid.sources[0].location.contains("<redacted>"));

    // Configuration: malformed JSON -> invalid
    fs::write(&cfg_path, "{broken-json").unwrap();
    let cfg_bad = inspect_cli_configuration_at(None, &cfg_path);
    assert_eq!(cfg_bad.status, "invalid");
}

#[test]
fn cli_manager_integrates_source_providers_template_compatibility_caching_and_path_safety() {
    let ws = TempDir::new("cli_mgr_e2e");
    let base_bin = build_fixture_binaries(&ws.0);
    let legacy_bin = clone_fixture(&base_bin, &ws.0, "legacy");

    let store = ws.store();
    let repos = offline_repo_manager();
    let template = TemplateManager::new();
    let cli = CliManager::new();

    // Isolated CLI source checkout with providers + clap commands.
    let cli_src = ws.0.join("pinora_cli");
    write_file(
        &cli_src,
        "Cargo.toml",
        "[package]\nname = \"pinora\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\nclap = { version = \"=4.6.1\" }\n",
    );
    write_file(
        &cli_src,
        "src/cli.rs",
        "enum Commands {\n    Create(CreateOptions),\n    Build(WorkflowOptions),\n    Check(WorkflowOptions),\n    Config { c: () },\n    Source { c: () },\n    Profile { c: () },\n    Project { c: () },\n}\n",
    );
    write_file(
        &cli_src,
        "src/providers.rs",
        "pub fn requirements(p: &str) { match p { \"esp_idf_rust\" => {}, \"rust\" => {}, \"gpui\" => {}, \"tauri\" => {}, _ => {} } }\n",
    );
    write_file(&cli_src, "src/scaffold.rs", "");
    write_file(&cli_src, "src/config.rs", "schema_version config.json");
    write_file(
        &cli_src,
        "src/projects.rs",
        "schema_version == 2 projects.json",
    );
    write_file(&cli_src, "src/output.rs", "schema_version dropped_records");
    write_file(&cli_src, "README.md", "# Pinora CLI\n");

    // Isolated Template checkout with both UI/ and UI_GPUI/.
    let tpl_src = ws.0.join("Pinora_Templat");
    write_file(
        &tpl_src,
        "pinora.toml",
        "schema_version = 1\n[project]\nname = \"Tpl\"\nversion = \"0.8.0-alpha\"\n[paths]\nfirmware = \"Firmware_Templates\"\nui = \"UI\"\n",
    );
    write_file(
        &tpl_src,
        "UI_GPUI/Cargo.toml",
        "[package]\nname = \"pinora-studio\"\nversion = \"0.8.0-alpha\"\n[dependencies]\ngpui-kit = \"0.11.0\"\n",
    );

    store
        .update(|data| {
            data.settings.cli_path = legacy_bin.to_string_lossy().into();
            Ok(())
        })
        .unwrap();
    repos
        .save_repository_path(&store, CLI_REPO_ID, cli_src.to_string_lossy().into())
        .unwrap();
    repos
        .save_repository_path(&store, TEMPLATE_REPO_ID, tpl_src.to_string_lossy().into())
        .unwrap();

    let snap = cli
        .inspect_workspace(&store, &repos, &template, false, false)
        .unwrap();
    assert!(!snap.metrics.from_cache);
    assert_eq!(snap.metrics.github_requests, 0);
    assert_eq!(snap.executable.status, "incompatible");
    assert!(snap.source.available);
    assert_eq!(snap.source.manifest_version.as_deref(), Some("0.1.0"));
    assert!(snap
        .source
        .implemented_providers
        .contains(&"gpui".to_string()));
    assert!(snap
        .providers
        .iter()
        .any(|p| p.id == "gpui" && p.verified_in_source && !p.verified_in_installed));
    assert!(snap
        .diagnostics
        .iter()
        .any(|d| d.id == "diag:cli-version-drift"));
    assert!(snap
        .diagnostics
        .iter()
        .any(|d| d.id == "diag:mod0007-gpui-scaffolding"));

    // Cached load returns immediately with from_cache = true.
    let cached = cli
        .inspect_workspace(&store, &repos, &template, false, false)
        .unwrap();
    assert!(cached.metrics.from_cache);
    assert_eq!(cached.fingerprint, snap.fingerprint);

    // Path safety: traversal blocked.
    let err = cli
        .open_cli_path(&store, &repos, "../outside", true)
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::InvalidPath);
}

#[test]
#[ignore = "live read-only CLI inspection against host pinora.exe and sibling pinora_cli checkout; run with --ignored --nocapture"]
fn live_readonly_cli_management_verification() {
    let ws = TempDir::new("live_cli");
    let store = ws.store();
    let repos = RepositoryManager::default();
    let template = TemplateManager::new();
    let cli = CliManager::new();

    let snap = cli
        .inspect_workspace(&store, &repos, &template, false, false)
        .unwrap();
    let cached = cli
        .inspect_workspace(&store, &repos, &template, false, false)
        .unwrap();

    assert!(!snap.metrics.from_cache);
    assert!(cached.metrics.from_cache);
    assert_eq!(snap.metrics.github_requests, 0);

    println!(
        "LIVE_CLI initial_ms={} probe_ms={} source_ms={} cached_ms={} github_requests={}",
        snap.metrics.total_ms,
        snap.metrics.probe_ms,
        snap.metrics.source_ms,
        cached.metrics.total_ms,
        snap.metrics.github_requests
    );
    println!(
        "EXEC status={} source={} path={:?} version={:?} cmds={}",
        snap.executable.status,
        snap.executable.discovery_source,
        snap.executable.resolved_path,
        snap.executable.reported_version,
        snap.executable.supported_commands.len()
    );
    println!(
        "SOURCE available={} path={:?} crate={:?} ver={:?} clap={:?} cmds={} providers={:?} v2_proj={} v1_cfg={} json_env={}",
        snap.source.available,
        snap.source.root_path,
        snap.source.crate_name,
        snap.source.manifest_version,
        snap.source.clap_version,
        snap.source.source_commands.len(),
        snap.source.implemented_providers,
        snap.source.supports_versioned_projects,
        snap.source.supports_versioned_config,
        snap.source.supports_json_envelope
    );
    println!(
        "REGISTRY legacy_status={} legacy_count={} versioned_status={} versioned_count={} entries={} dupes={}",
        snap.registry.legacy_registry_status,
        snap.registry.legacy_entry_count,
        snap.registry.versioned_index_status,
        snap.registry.versioned_entry_count,
        snap.registry.entries.len(),
        snap.registry.duplicate_ids.len()
    );
    println!(
        "CONFIG status={} exists={} active_profile={:?} profiles={} sources={}",
        snap.configuration.status,
        snap.configuration.exists,
        snap.configuration.active_profile,
        snap.configuration.profiles.len(),
        snap.configuration.sources.len()
    );
    for c in &snap.compatibility {
        println!(
            "COMPAT id={} status={} area={} summary={}",
            c.id, c.status, c.area, c.summary
        );
    }
    for d in &snap.diagnostics {
        println!(
            "DIAG severity={} category={} id={} title={}",
            d.severity, d.category, d.id, d.title
        );
    }
}
