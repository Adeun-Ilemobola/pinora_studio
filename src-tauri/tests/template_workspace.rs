//! Deterministic Phase 06 integration tests for read-only Pinora Template workspace
//! discovery, manifest inspection, UI variant detection, caching, compatibility
//! diagnostics, path/Unicode handling, and symlink/junction boundary protection.

use pinora_studio_lib::{
    error::ErrorCode,
    services::{
        github::GitHubClient,
        repositories::RepositoryManager,
        template::{TemplateManager, TEMPLATE_REPO_ID},
    },
    store::Store,
};
use std::{
    fs,
    path::{Path, PathBuf},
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

fn offline_repo_manager() -> RepositoryManager {
    let gh = GitHubClient::new("http://127.0.0.1:9", Duration::from_millis(200), false).unwrap();
    RepositoryManager::new(gh, Duration::from_secs(60), Duration::from_secs(60), false)
}

fn write_file(root: &Path, rel: &str, content: &str) {
    let full = root.join(rel);
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(full, content).unwrap();
}

fn build_rich_template_fixture(root: &Path) {
    write_file(
        root,
        "pinora.toml",
        r#"schema_version = 1

[project]
name = "Pinora_Template"
version = "0.8.0-alpha"

[paths]
firmware = "Firmware_Templates"
ui = "UI"
config = ".espConfig"

[future_extra]
experimental = true
"#,
    );
    write_file(
        root,
        "README.md",
        "# Pinora Template\n\nFixture documentation.\n",
    );
    write_file(
        root,
        "docs/architecture.md",
        "# Architecture\n\nOverview.\n",
    );
    write_file(
        root,
        "justfile",
        r#"alias dev := run-ui

# Build release firmware
build-firmware:
    cd Firmware_Templates && cargo +esp-1.93 build --locked --release

# Run native GPUI app
run-ui:
    cargo +stable run --manifest-path UI_GPUI/Cargo.toml --locked

# Build GPUI app
build-ui:
    cargo +stable build --manifest-path UI_GPUI/Cargo.toml --locked

# Flash connected ESP32 hardware
flash:
    cd Firmware_Templates && cargo +esp-1.93 espflash flash --release --monitor

# Legacy Tauri desktop
legacy-ui-run:
    cd UI && bun tauri dev
"#,
    );
    write_file(
        root,
        "Firmware_Templates/Cargo.toml",
        r#"[package]
name = "Firmware_Templates"
version = "0.8.0-alpha"
edition = "2021"
rust-version = "1.88"

[patch.crates-io]
esp-idf-svc = { git = "https://github.com/esp-rs/esp-idf-svc.git", rev = "abc" }

[dependencies]
pinora-protocol = { path = "../protocol", features = ["auth"] }
esp-idf-svc = "0.52.1"
"#,
    );
    write_file(
        root,
        "Firmware_Templates/.cargo/config.toml",
        r#"[build]
target = "xtensa-esp32-espidf"
target-dir = "C:/t"

[target.'cfg(target_os = "espidf")']
runner = "espflash flash --monitor"

[env]
MCU = "esp32"
ESP_IDF_VERSION = "v5.5.3"
"#,
    );
    write_file(
        root,
        "Firmware_Templates/rust-toolchain.toml",
        "[toolchain]\nchannel = \"esp-1.93\"\n",
    );
    write_file(
        root,
        "Firmware_Templates/sdkconfig.defaults",
        "CONFIG_BT_ENABLED=y\n",
    );
    write_file(root, "Firmware_Templates/src/main.rs", "fn main() {}\n");
    write_file(root, "Firmware_Templates/src/board/mod.rs", "");
    write_file(root, "Firmware_Templates/src/core/transport/serial.rs", "");
    write_file(
        root,
        "Firmware_Templates/src/core/transport/bluetooth.rs",
        "",
    );
    write_file(root, "Firmware_Templates/src/core/transport/wifi.rs", "");
    write_file(root, "Firmware_Templates/src/modules/actuators/led.rs", "");
    write_file(root, "Firmware_Templates/src/modules/sensors/button.rs", "");
    write_file(
        root,
        "Firmware_Templates/src/modules/composite/lidar.rs",
        "",
    );
    write_file(root, "Firmware_Templates/BLUETOOTH_TRANSPORT.md", "# BT\n");

    write_file(
        root,
        "protocol/Cargo.toml",
        r#"[package]
name = "pinora-protocol"
version = "0.8.0-alpha"
edition = "2024"

[features]
auth = []

[dependencies]
serde = "1"
"#,
    );
    write_file(
        root,
        "protocol/src/lib.rs",
        "//! Protocol v2 wire crate\npub mod auth;\npub mod framing;\npub mod command;\n",
    );
    write_file(root, "protocol/tests/wire_format.rs", "");

    write_file(
        root,
        "UI/package.json",
        r#"{
  "name": "ui",
  "version": "0.8.0-alpha",
  "scripts": { "dev": "vite", "build": "tsc && vite build", "test": "bun test" },
  "dependencies": { "react": "19.2.7" }
}"#,
    );
    write_file(root, "UI/bun.lock", "");
    write_file(root, "UI/src/main.tsx", "");
    write_file(
        root,
        "UI/src-tauri/Cargo.toml",
        r#"[package]
name = "ui"
version = "0.8.0-alpha"
edition = "2021"

[dependencies]
pinora-protocol = { path = "../../protocol", features = ["auth"] }
tauri = "2"
"#,
    );
    write_file(
        root,
        "UI/src-tauri/tauri.conf.json",
        r#"{"productName":"Pinora","version":"0.8.0-alpha","identifier":"com.owner.ui"}"#,
    );

    write_file(
        root,
        "UI_GPUI/Cargo.toml",
        r#"[package]
name = "pinora-studio"
version = "0.8.0-alpha"
edition = "2024"
description = "Native Rust GPUI desktop workspace for Pinora ESP32 hardware"

[dependencies]
pinora-protocol = { path = "../protocol", features = ["auth"] }
gpui-kit = "0.11.0"
"#,
    );
    write_file(root, "UI_GPUI/src/main.rs", "fn main() {}\n");

    write_file(
        root,
        "tests/firmware-host/Cargo.toml",
        r#"[package]
name = "pinora-firmware-host-tests"
version = "0.8.0-alpha"
edition = "2021"

[dependencies]
pinora-protocol = { path = "../../protocol", features = ["auth"] }
"#,
    );
    write_file(
        root,
        "tests/firmware-host/src/lib.rs",
        "#[path = \"../../../Firmware_Templates/src/core/module.rs\"]\npub mod module;\n",
    );
    write_file(root, ".github/workflows/ci.yml", "name: CI\n");

    // Additional unknown component + sensitive file that must never be exposed.
    write_file(
        root,
        "extras_tool/Cargo.toml",
        "[package]\nname = \"extras-tool\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write_file(root, ".env", "SECRET_TOKEN=never_expose\n");
    write_file(
        root,
        "target/ignored/Cargo.toml",
        "[package]\nname=\"ignored\"\n",
    );
}

#[test]
fn valid_multi_ui_template_discovers_components_commands_relationships_caches_and_protects_secrets()
{
    let ws = TempDir::new("tpl_rich");
    let tpl_root = ws.0.join("Pinora Template Café");
    build_rich_template_fixture(&tpl_root);

    let store = ws.store();
    let repos = offline_repo_manager();
    repos
        .save_repository_path(&store, TEMPLATE_REPO_ID, tpl_root.to_string_lossy().into())
        .unwrap();

    let tm = TemplateManager::new();
    let snap = tm.inspect_workspace(&store, &repos, false, false).unwrap();

    assert_eq!(snap.workspace_status, "ready");
    assert_eq!(snap.template_name, "Pinora_Template");
    assert_eq!(snap.declared_version.as_deref(), Some("0.8.0-alpha"));
    assert!(!snap.from_cache);
    assert_eq!(snap.manifest.status, "valid");
    assert!(snap
        .manifest
        .extra_fields
        .contains(&"future_extra".to_string()));

    // Firmware inspection
    let fw = snap.firmware.as_ref().expect("firmware discovered");
    assert_eq!(fw.variants.len(), 1);
    assert_eq!(
        fw.variants[0].target_triple.as_deref(),
        Some("xtensa-esp32-espidf")
    );
    assert_eq!(fw.variants[0].mcu.as_deref(), Some("esp32"));
    assert_eq!(fw.variants[0].esp_idf_version.as_deref(), Some("v5.5.3"));
    assert_eq!(
        fw.variants[0].toolchain_channel.as_deref(),
        Some("esp-1.93")
    );
    assert_eq!(fw.transports.len(), 3);
    assert!(fw.module_families.contains_key("actuators"));
    assert!(fw.module_families.contains_key("sensors"));
    assert!(fw.module_families.contains_key("composite"));

    // Protocol inspection
    let proto = snap.protocol.as_ref().expect("protocol discovered");
    assert_eq!(proto.crate_name.as_deref(), Some("pinora-protocol"));
    assert!(proto.features.contains(&"auth".to_string()));
    assert!(proto.wire_version.is_none());
    assert!(proto.wire_version_note.contains("Protocol v2"));
    assert!(proto.verified_consumers.len() >= 3);

    // Multi-UI discovery + product distinction + MOD-0007 diagnostic
    assert_eq!(snap.ui_variants.len(), 2);
    let tauri_ui = snap
        .ui_variants
        .iter()
        .find(|u| u.relative_path == "UI")
        .unwrap();
    let gpui_ui = snap
        .ui_variants
        .iter()
        .find(|u| u.relative_path == "UI_GPUI")
        .unwrap();
    assert!(tauri_ui.declared_in_manifest);
    assert!(!tauri_ui.targeted_by_default_just);
    assert!(!gpui_ui.declared_in_manifest);
    assert!(gpui_ui.targeted_by_default_just);
    assert!(gpui_ui
        .product_identity_note
        .as_deref()
        .unwrap_or("")
        .contains("hardware companion"));

    assert!(snap
        .diagnostics
        .iter()
        .any(|d| d.id == "diag:mod0007-ui-config-mismatch"));

    // Unknown additional component discovered; `target/` excluded.
    assert!(snap
        .components
        .iter()
        .any(|c| c.relative_path == "extras_tool" && c.origin == "unknown_component"));
    assert!(!snap
        .components
        .iter()
        .any(|c| c.relative_path.contains("target")));

    // Relationships distinguish declared dependencies vs workspace config vs justfile.
    assert!(snap
        .relationships
        .iter()
        .any(|r| r.kind == "declared_dependency"));
    assert!(snap
        .relationships
        .iter()
        .any(|r| r.kind == "workspace_config"));
    assert!(snap
        .relationships
        .iter()
        .any(|r| r.kind == "build_orchestration"));
    assert!(snap
        .relationships
        .iter()
        .any(|r| r.kind == "host_test_target"));

    // Hardware write command flagged honestly.
    assert!(snap
        .commands
        .iter()
        .any(|c| c.name == "flash" && c.writes_hardware));

    // Cache hit when unchanged.
    let cached = tm.inspect_workspace(&store, &repos, false, false).unwrap();
    assert!(cached.from_cache);
    assert_eq!(cached.fingerprint, snap.fingerprint);

    // Refresh after workspace change invalidates cache automatically.
    write_file(
        &tpl_root,
        "pinora.toml",
        "schema_version = 1\n[project]\nname = \"Pinora_Template_Updated\"\nversion = \"0.9.0\"\n[paths]\nfirmware = \"Firmware_Templates\"\nui = \"UI\"\n",
    );
    let updated = tm.inspect_workspace(&store, &repos, false, false).unwrap();
    assert!(!updated.from_cache);
    assert_eq!(updated.template_name, "Pinora_Template_Updated");
    assert!(updated
        .diagnostics
        .iter()
        .any(|d| d.id == "diag:version-drift"));

    // Path safety: traversal & sensitive `.env` blocked.
    let err_env = tm
        .open_template_path(&store, &repos, ".env", true)
        .unwrap_err();
    assert_eq!(err_env.code, ErrorCode::InvalidPath);
    let err_trav = tm
        .open_template_path(&store, &repos, "../outside", false)
        .unwrap_err();
    assert_eq!(err_trav.code, ErrorCode::InvalidPath);
}

#[test]
fn handles_missing_empty_single_ui_multi_firmware_and_malformed_manifests() {
    let ws = TempDir::new("tpl_variants");
    let store = ws.store();
    let repos = offline_repo_manager();
    let tm = TemplateManager::new();

    // 1. Not configured
    let unconf = tm.inspect_workspace(&store, &repos, false, false).unwrap();
    assert_eq!(unconf.workspace_status, "not_configured");
    assert!(unconf.components.is_empty());

    // 2. Empty workspace
    let empty_dir = ws.0.join("empty_tpl");
    fs::create_dir_all(&empty_dir).unwrap();
    repos
        .save_repository_path(&store, TEMPLATE_REPO_ID, empty_dir.to_string_lossy().into())
        .unwrap();
    tm.invalidate();
    let empty_snap = tm.inspect_workspace(&store, &repos, false, false).unwrap();
    assert_eq!(empty_snap.workspace_status, "empty");

    // 3. Tauri-only + multiple firmware variants + missing declared path + invalid JSON
    let multi_fw = ws.0.join("multi_fw_tauri");
    write_file(
        &multi_fw,
        "pinora.toml",
        "schema_version = 1\n[project]\nname = \"MultiFW\"\nversion = \"0.2.0\"\n[paths]\nfirmware = \"Firmware_Templates\"\nui = \"UI\"\nprotocol = \"missing_proto\"\n",
    );
    write_file(
        &multi_fw,
        "Firmware_Templates/esp32/Cargo.toml",
        "[package]\nname = \"fw-esp32\"\nversion = \"0.2.0\"\nedition = \"2021\"\n",
    );
    write_file(
        &multi_fw,
        "Firmware_Templates/esp32s3/Cargo.toml",
        "[package]\nname = \"fw-esp32s3\"\nversion = \"0.2.0\"\nedition = \"2021\"\n",
    );
    write_file(&multi_fw, "UI/package.json", "{broken-json");
    write_file(
        &multi_fw,
        "UI/src-tauri/Cargo.toml",
        "[package]\nname = \"ui\"\nversion = \"0.2.0\"\nedition = \"2021\"\n",
    );
    repos
        .save_repository_path(&store, TEMPLATE_REPO_ID, multi_fw.to_string_lossy().into())
        .unwrap();
    tm.invalidate();
    let mf_snap = tm.inspect_workspace(&store, &repos, false, false).unwrap();
    assert_eq!(mf_snap.firmware.as_ref().unwrap().variants.len(), 2);
    assert_eq!(mf_snap.ui_variants.len(), 1);
    assert!(mf_snap
        .components
        .iter()
        .any(|c| c.origin == "declared_missing" && c.relative_path == "missing_proto"));
    assert!(mf_snap
        .diagnostics
        .iter()
        .any(|d| d.id.starts_with("diag:missing-declared:")));
    assert!(mf_snap
        .diagnostics
        .iter()
        .any(|d| d.id.starts_with("diag:invalid-manifest:")));

    // 4. GPUI-only + invalid TOML in pinora.toml
    let gpui_only = ws.0.join("gpui_only");
    write_file(&gpui_only, "pinora.toml", "schema_version = [invalid toml");
    write_file(
        &gpui_only,
        "UI_GPUI/Cargo.toml",
        "[package]\nname = \"gpui-app\"\nversion = \"0.3.0\"\nedition = \"2024\"\n[dependencies]\ngpui-kit = \"0.11.0\"\n",
    );
    repos
        .save_repository_path(&store, TEMPLATE_REPO_ID, gpui_only.to_string_lossy().into())
        .unwrap();
    tm.invalidate();
    let gpui_snap = tm.inspect_workspace(&store, &repos, false, false).unwrap();
    assert_eq!(gpui_snap.manifest.status, "invalid");
    assert_eq!(gpui_snap.ui_variants.len(), 1);
    assert_eq!(gpui_snap.ui_variants[0].framework, "Rust GPUI (gpui-kit)");
    assert!(gpui_snap
        .diagnostics
        .iter()
        .any(|d| d.id == "diag:manifest-invalid"));
}

#[cfg(windows)]
#[test]
fn blocks_windows_directory_junction_escape_during_discovery_and_open() {
    let ws = TempDir::new("tpl_junction");
    let tpl_root = ws.0.join("tpl");
    let outside = ws.0.join("outside_secret");
    fs::create_dir_all(&tpl_root).unwrap();
    fs::create_dir_all(&outside).unwrap();
    write_file(
        &tpl_root,
        "pinora.toml",
        "schema_version = 1\n[project]\nname = \"SafeTpl\"\nversion = \"0.1.0\"\n",
    );
    write_file(
        &outside,
        "Cargo.toml",
        "[package]\nname = \"escaped-crate\"\nversion = \"9.9.9\"\n",
    );

    let junction = tpl_root.join("escape_link");
    let out = std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "New-Item -ItemType Junction -Path $env:PINORA_J_LINK -Target $env:PINORA_J_TARGET | Out-Null",
        ])
        .env("PINORA_J_LINK", &junction)
        .env("PINORA_J_TARGET", &outside)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "junction creation failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let store = ws.store();
    let repos = offline_repo_manager();
    repos
        .save_repository_path(&store, TEMPLATE_REPO_ID, tpl_root.to_string_lossy().into())
        .unwrap();
    let tm = TemplateManager::new();
    let snap = tm.inspect_workspace(&store, &repos, false, false).unwrap();

    assert!(!snap
        .components
        .iter()
        .any(|c| c.package_name.as_deref() == Some("escaped-crate")));
    assert!(snap
        .diagnostics
        .iter()
        .any(|d| d.id == "diag:skipped-links"));

    let open_err = tm
        .open_template_path(&store, &repos, "escape_link", false)
        .unwrap_err();
    assert_eq!(open_err.code, ErrorCode::InvalidPath);

    let _ = fs::remove_dir(&junction);
}

#[test]
#[ignore = "live read-only inspection against local sibling Pinora_Templat checkout; run with --ignored --nocapture"]
fn live_readonly_template_workspace_verification() {
    use std::time::Instant;

    let ws = TempDir::new("live_template");
    let store = ws.store();
    let repos = RepositoryManager::default();
    let tm = TemplateManager::new();

    let t0 = Instant::now();
    let snap = tm.inspect_workspace(&store, &repos, false, false).unwrap();
    let initial_ms = t0.elapsed().as_millis();

    let t1 = Instant::now();
    let cached = tm.inspect_workspace(&store, &repos, false, false).unwrap();
    let cached_ms = t1.elapsed().as_millis();

    let t2 = Instant::now();
    let forced = tm.inspect_workspace(&store, &repos, false, true).unwrap();
    let forced_ms = t2.elapsed().as_millis();

    assert_eq!(snap.workspace_status, "ready");
    assert!(cached.from_cache);
    assert!(!forced.from_cache);

    println!(
        "LIVE_TEMPLATE initial_ms={initial_ms} cached_ms={cached_ms} forced_ms={forced_ms} remote_status={} path_source={} root={:?}",
        snap.repository.remote.status, snap.path_source, snap.root_path
    );
    println!(
        "SUMMARY name={} version={:?} branch={:?} head={:?} components={} ui_variants={} commands={} relationships={} docs={} tests={} diagnostics={}",
        snap.template_name,
        snap.declared_version,
        snap.repository.local.active_branch,
        snap.repository.local.head_commit.as_ref().map(|c| c.short_sha.as_str()),
        snap.components.len(),
        snap.ui_variants.len(),
        snap.commands.len(),
        snap.relationships.len(),
        snap.docs.len(),
        snap.tests.len(),
        snap.diagnostics.len()
    );
    for ui in &snap.ui_variants {
        println!(
            "UI id={} path={} framework={} pkg={:?} ver={:?} declared={} just_default={} proto={:?} overlap_note={}",
            ui.id,
            ui.relative_path,
            ui.framework,
            ui.package_name,
            ui.declared_version,
            ui.declared_in_manifest,
            ui.targeted_by_default_just,
            ui.protocol_integration,
            ui.product_identity_note.is_some()
        );
    }
    for diag in &snap.diagnostics {
        println!(
            "DIAG severity={} category={} id={} title={}",
            diag.severity, diag.category, diag.id, diag.title
        );
    }
}
