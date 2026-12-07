use crate::repo_models::RepositorySnapshot;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Full read-only snapshot of Pinora CLI management state: installed binary,
/// local source checkout, remote GitHub metadata (via Phase 05 RepositoryManager),
/// command catalog, project registries, versioned settings, template providers,
/// and cross-ecosystem compatibility diagnostics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliManagementSnapshot {
    pub executable: CliExecutableInfo,
    pub source: CliSourceInfo,
    pub repository: RepositorySnapshot,
    pub commands: Vec<CliCommandInfo>,
    pub registry: CliRegistryInfo,
    pub configuration: CliConfigurationInfo,
    pub providers: Vec<CliProviderInfo>,
    pub compatibility: Vec<CliCompatibilityCheck>,
    pub diagnostics: Vec<CliDiagnostic>,
    pub metrics: CliInspectionMetrics,
    pub observed_at: u64,
    pub fingerprint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliExecutableInfo {
    /// `"compatible" | "partially_compatible" | "incompatible" | "version_unavailable" | "probe_failed" | "not_installed" | "not_found" | "unknown"`.
    pub status: String,
    pub configured_path: Option<String>,
    pub resolved_path: Option<String>,
    /// `"configured" | "env" | "path" | "cargo_bin" | "none"`.
    pub discovery_source: String,
    pub available: bool,
    pub reported_version: Option<String>,
    pub binary_name: Option<String>,
    /// Verified capabilities/subcommands observed in the installed binary's help text.
    pub supported_commands: Vec<String>,
    /// Required Studio workflow tokens missing from the installed binary's help output.
    pub missing_capabilities: Vec<String>,
    pub supports_json_output: bool,
    pub supports_provider_flags: bool,
    pub detail: String,
    pub provenance_note: String,
    pub probe_error: Option<String>,
    pub probe_ms: u64,
    pub probe_cached: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliSourceInfo {
    pub available: bool,
    pub root_path: Option<String>,
    /// `"configured" | "env" | "sibling" | "none"`.
    pub path_source: String,
    pub crate_name: Option<String>,
    pub binary_name: Option<String>,
    pub manifest_version: Option<String>,
    pub edition: Option<String>,
    pub clap_version: Option<String>,
    pub source_commands: Vec<String>,
    pub implemented_providers: Vec<String>,
    pub supports_versioned_config: bool,
    pub supports_versioned_projects: bool,
    pub supports_json_envelope: bool,
    pub docs: Vec<CliDocEntry>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliDocEntry {
    pub title: String,
    pub relative_path: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliCommandInfo {
    pub id: String,
    pub name: String,
    /// `"project" | "workflow" | "hardware" | "configuration" | "sources" | "modules" | "inspection" | "legacy"`.
    pub category: String,
    pub summary: String,
    pub invocation: String,
    pub subcommands: Vec<String>,
    pub arguments: Vec<String>,
    pub flags: Vec<String>,
    pub prerequisites: Vec<String>,
    pub available_in_installed: bool,
    pub available_in_source: bool,
    pub studio_integrated: bool,
    pub writes_hardware: bool,
    pub evidence: String,
    pub limitation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliRegistryInfo {
    pub pinora_home_override: Option<String>,
    pub legacy_registry_path: String,
    pub legacy_registry_exists: bool,
    pub legacy_registry_status: String,
    pub legacy_entry_count: usize,
    pub versioned_index_path: String,
    pub versioned_index_exists: bool,
    pub versioned_index_status: String,
    pub versioned_schema_version: Option<u32>,
    pub versioned_entry_count: usize,
    pub unresolved_legacy_count: usize,
    pub duplicate_ids: Vec<String>,
    pub missing_count: usize,
    pub invalid_count: usize,
    pub entries: Vec<CliRegistryEntry>,
    pub consistency_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliRegistryEntry {
    pub id: String,
    pub name: String,
    pub root: String,
    /// `"legacy_registry" | "versioned_index" | "both"`.
    pub source: String,
    /// `"ok" | "missing" | "invalid" | "duplicate_id" | "legacy_absolute"`.
    pub status: String,
    /// `"v1_flat" | "v2_components" | "missing_config" | "invalid_config"`.
    pub project_config_schema: String,
    pub project_config_path: Option<String>,
    pub has_pinora_toml: bool,
    pub studio_project_key: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliConfigurationInfo {
    pub path: String,
    pub exists: bool,
    /// `"valid" | "using_defaults" | "invalid" | "unreadable"`.
    pub status: String,
    pub pinora_home_override: Option<String>,
    pub schema_version: Option<u32>,
    pub active_profile: Option<String>,
    pub profiles: Vec<CliProfileSummary>,
    pub sources: Vec<CliSourceProfileSummary>,
    pub module_locations_count: usize,
    pub defaults: BTreeMap<String, String>,
    pub output_preferences: BTreeMap<String, String>,
    pub openable: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliProfileSummary {
    pub name: String,
    pub is_active: bool,
    pub template: Option<String>,
    pub firmware: Option<String>,
    pub ui: Option<String>,
    pub protocol: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliSourceProfileSummary {
    pub name: String,
    /// `"local" | "git" | "unknown"`.
    pub kind: String,
    pub provider: String,
    pub location: String,
    pub reference: Option<String>,
    pub commit: Option<String>,
    pub subdirectory: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliProviderInfo {
    pub id: String,
    pub display_name: String,
    /// `"firmware" | "protocol" | "ui" | "template"`.
    pub component_role: String,
    pub output_path: String,
    /// `"implemented_in_source" | "configured_active" | "legacy_default" | "unsupported"`.
    pub status: String,
    pub verified_in_source: bool,
    pub verified_in_installed: bool,
    pub required_files: Vec<String>,
    pub configured_sources: Vec<String>,
    pub template_match: Option<String>,
    pub workflow_summary: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliCompatibilityCheck {
    pub id: String,
    pub area: String,
    /// `"compatible" | "partial" | "incompatible" | "attention" | "unknown"`.
    pub status: String,
    pub summary: String,
    pub detail: String,
    pub evidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliDiagnostic {
    pub id: String,
    /// `"info" | "warning" | "error"`.
    pub severity: String,
    /// `"executable" | "version" | "registry" | "configuration" | "compatibility" | "source"`.
    pub category: String,
    pub title: String,
    pub detail: String,
    pub remediation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliInspectionMetrics {
    pub total_ms: u64,
    pub probe_ms: u64,
    pub source_ms: u64,
    pub from_cache: bool,
    pub github_requests: u32,
}
