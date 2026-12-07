use crate::repo_models::RepositorySnapshot;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Full read-only snapshot of the Pinora Template workspace, grounded in
/// actual local filesystem manifests and Phase 05 repository intelligence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateWorkspaceSnapshot {
    /// Display name derived from `pinora.toml` or repository metadata.
    pub template_name: String,
    /// Declared version from `pinora.toml` (`[project].version`), if present.
    pub declared_version: Option<String>,
    /// Resolved local checkout root path, if configured or safely discovered.
    pub root_path: Option<String>,
    /// How `root_path` was obtained: `"configured" | "env" | "sibling" | "none"`.
    pub path_source: String,
    /// `"ready" | "not_configured" | "missing" | "invalid" | "empty"`.
    pub workspace_status: String,
    /// Reused Phase 05 repository snapshot for `pinora_template`.
    pub repository: RepositorySnapshot,
    /// Parsed `pinora.toml` summary and health.
    pub manifest: TemplateManifestInfo,
    /// Dynamically discovered and declared components.
    pub components: Vec<TemplateComponent>,
    /// Detailed firmware inspection when one or more firmware components exist.
    pub firmware: Option<FirmwareInspection>,
    /// Detailed shared protocol inspection when a protocol crate exists.
    pub protocol: Option<ProtocolInspection>,
    /// Discovered desktop UI implementations (e.g. Tauri `UI/`, GPUI `UI_GPUI/`).
    pub ui_variants: Vec<UiVariantInfo>,
    /// Key configuration files inspected across the Template workspace.
    pub configs: Vec<ConfigFileInspection>,
    /// Development commands discovered from `justfile`, `package.json`, and Cargo manifests.
    pub commands: Vec<DevCommandInfo>,
    /// Verified relationships between Template components.
    pub relationships: Vec<ComponentRelationship>,
    /// Concise documentation file inventory (metadata only; contents not preloaded).
    pub docs: Vec<DocInventoryItem>,
    /// Concise test suite & workflow inventory.
    pub tests: Vec<TestInventoryItem>,
    /// Structured configuration, compatibility, branch, and security diagnostics.
    pub diagnostics: Vec<TemplateDiagnostic>,
    /// Unix epoch milliseconds when this workspace snapshot was produced.
    pub observed_at: u64,
    /// Whether this snapshot was served from the in-memory fingerprint cache.
    pub from_cache: bool,
    /// Lightweight fingerprint of inspected top-level files/manifests.
    pub fingerprint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateManifestInfo {
    /// `"valid" | "missing" | "invalid"`.
    pub status: String,
    pub relative_path: String,
    pub schema_version: Option<i64>,
    pub project_name: Option<String>,
    pub project_version: Option<String>,
    /// All string entries declared under `[paths]` in `pinora.toml`.
    pub declared_paths: BTreeMap<String, String>,
    /// Optional `[ui]` section entries if present in future template revisions.
    pub ui_config: BTreeMap<String, String>,
    /// Optional `[firmware]` section entries if present.
    pub firmware_config: BTreeMap<String, String>,
    /// Optional `[protocol]` section entries if present.
    pub protocol_config: BTreeMap<String, String>,
    /// Names of any additional top-level tables/keys tolerated without error.
    pub extra_fields: Vec<String>,
    /// Parse error detail when `status == "invalid"`.
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateComponent {
    pub id: String,
    pub name: String,
    /// `"firmware" | "protocol" | "ui" | "tests" | "tooling" | "unknown"`.
    pub category: String,
    /// `"declared_and_discovered" | "discovered_additional" | "declared_missing" | "unknown_component"`.
    pub origin: String,
    /// `"available" | "missing" | "partial" | "invalid_manifest"`.
    pub availability: String,
    pub relative_path: String,
    pub absolute_path: Option<String>,
    pub framework: Option<String>,
    pub language: Option<String>,
    pub package_name: Option<String>,
    pub declared_version: Option<String>,
    pub build_system: Option<String>,
    pub entry_point: Option<String>,
    pub description: Option<String>,
    pub manifest_files: Vec<String>,
    pub config_files: Vec<String>,
    pub dependencies: Vec<String>,
    pub notes: Vec<String>,
    pub github_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirmwareInspection {
    pub root_relative_path: String,
    pub variants: Vec<FirmwareVariantInfo>,
    pub transports: Vec<String>,
    pub module_families: BTreeMap<String, Vec<String>>,
    pub board_files: Vec<String>,
    pub docs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirmwareVariantInfo {
    pub id: String,
    pub name: String,
    pub relative_path: String,
    pub crate_name: Option<String>,
    pub version: Option<String>,
    pub edition: Option<String>,
    pub rust_version: Option<String>,
    pub toolchain_channel: Option<String>,
    pub target_triple: Option<String>,
    pub mcu: Option<String>,
    pub esp_idf_version: Option<String>,
    pub target_dir_override: Option<String>,
    pub runner: Option<String>,
    pub cargo_workspace: bool,
    pub entry_point: Option<String>,
    pub protocol_dependency: Option<String>,
    pub protocol_features: Vec<String>,
    pub key_dependencies: Vec<String>,
    pub patched_crates: Vec<String>,
    pub config_files: Vec<String>,
    pub build_commands: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolInspection {
    pub relative_path: String,
    pub crate_name: Option<String>,
    pub version: Option<String>,
    pub edition: Option<String>,
    /// Explicit wire/schema version if declared in manifest/source; `None` if unavailable.
    pub wire_version: Option<String>,
    pub wire_version_note: String,
    pub features: Vec<String>,
    pub public_modules: Vec<String>,
    pub entry_point: Option<String>,
    pub dependencies: Vec<String>,
    pub test_files: Vec<String>,
    pub docs: Vec<String>,
    /// Component IDs whose `Cargo.toml` explicitly declares a path dependency on this protocol crate.
    pub verified_consumers: Vec<String>,
    pub github_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiVariantInfo {
    pub id: String,
    pub display_name: String,
    pub relative_path: String,
    pub framework: String,
    pub language: String,
    pub package_name: Option<String>,
    pub declared_version: Option<String>,
    pub build_tooling: String,
    pub entry_point: Option<String>,
    pub config_files: Vec<String>,
    pub manifest_files: Vec<String>,
    /// Verified Cargo path dependency on shared protocol, if present.
    pub protocol_integration: Option<String>,
    pub protocol_features: Vec<String>,
    pub dev_commands: Vec<String>,
    pub available_locally: bool,
    pub declared_in_manifest: bool,
    pub targeted_by_default_just: bool,
    /// Explicit product distinction when crate/binary names overlap with Pinora Studio.
    pub product_identity_note: Option<String>,
    pub github_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigFileInspection {
    pub id: String,
    pub name: String,
    pub relative_path: String,
    /// `"manifest" | "build" | "firmware" | "ui" | "ci" | "workspace"`.
    pub category: String,
    /// `"valid" | "missing" | "invalid" | "present"`.
    pub status: String,
    pub summary: String,
    pub error: Option<String>,
    pub openable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DevCommandInfo {
    pub id: String,
    pub name: String,
    pub invocation: String,
    pub description: Option<String>,
    /// `"justfile" | "justfile_alias" | "package_json" | "cargo"`.
    pub source: String,
    pub component_id: Option<String>,
    pub working_dir: String,
    pub prerequisites: Vec<String>,
    pub ui_variant: Option<String>,
    /// `"build" | "check" | "test" | "run" | "hardware" | "clean" | "doctor" | "other"`.
    pub category: String,
    pub available: bool,
    pub writes_hardware: bool,
    pub limitation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentRelationship {
    pub id: String,
    pub from_id: String,
    pub from_label: String,
    pub to_id: String,
    pub to_label: String,
    /// `"declared_dependency" | "workspace_config" | "build_orchestration" | "host_test_target"`.
    pub kind: String,
    pub label: String,
    pub evidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocInventoryItem {
    pub id: String,
    pub title: String,
    pub relative_path: String,
    /// `"readme" | "architecture" | "guide" | "audit" | "release" | "transport"`.
    pub category: String,
    pub size_bytes: u64,
    pub github_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestInventoryItem {
    pub id: String,
    pub name: String,
    pub relative_path: String,
    /// `"firmware_host" | "hardware_probe" | "protocol" | "ui" | "ci_workflow" | "artifacts"`.
    pub category: String,
    pub runner_hint: Option<String>,
    pub file_count: usize,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateDiagnostic {
    pub id: String,
    /// `"info" | "warning" | "error"`.
    pub severity: String,
    /// `"configuration" | "compatibility" | "structure" | "branch" | "security"`.
    pub category: String,
    pub title: String,
    pub detail: String,
    pub relative_path: Option<String>,
    pub remediation: Option<String>,
}
