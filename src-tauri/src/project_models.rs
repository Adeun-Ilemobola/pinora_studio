use crate::{
    cli_models::{CliProfileSummary, CliSourceProfileSummary},
    models::Project,
    repo_models::CommitSummary,
    template_models::{ConfigFileInspection, TemplateManifestInfo},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Detailed component inspection for a single component within a Pinora project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectComponentDetail {
    pub id: String,
    pub role: String,
    pub label: String,
    pub relative_path: String,
    pub absolute_path: String,
    pub provider: String,
    pub framework: String,
    pub origin: String, // "declared_and_found" | "discovered_only" | "declared_missing" | "external"
    pub available: bool,
    pub external: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manifest_path: Option<String>,
    pub build_system: String,
    pub dependencies: Vec<String>,
    pub commands: Vec<ProjectCommandInfo>,
    pub issues: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_provenance: Option<Value>,
}

/// Development command discovered inside a project (from `justfile`, `package.json`, Cargo, or CLI workflow).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectCommandInfo {
    pub id: String,
    pub name: String,
    pub command: String,
    pub category: String, // "build" | "check" | "test" | "dev" | "inspect" | "hardware" | "other"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
    pub source_file: String,
    pub writes_hardware: bool,
    pub runnable_via_cli: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli_action: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli_target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// Project-level structured diagnostic surfaced in Overview and Diagnostics views.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectDiagnostic {
    pub id: String,
    pub severity: String, // "error" | "warning" | "info"
    pub category: String, // "registry" | "metadata" | "components" | "compatibility" | "git" | "cli"
    pub title: String,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// Configured Git remote for a generated project (credential-redacted).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectGitRemote {
    pub name: String,
    pub display_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openable_https_url: Option<String>,
}

/// Strictly read-only local Git repository intelligence for a generated project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectGitInfo {
    pub available: bool,
    pub status: String, // "ready" | "not_a_repo" | "git_missing" | "missing" | "error"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_sha: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_short_sha: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_date: Option<String>,
    pub detached: bool,
    pub is_dirty: bool,
    pub staged: usize,
    pub unstaged: usize,
    pub untracked: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub remotes: Vec<ProjectGitRemote>,
    pub recent_commits: Vec<CommitSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Evaluated capability gate for a single Studio-managed CLI operation on a project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectOperationGate {
    pub action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    pub label: String,
    pub status: String, // "available" | "unsupported_cli" | "missing_prerequisite" | "incompatible_project" | "hardware_gated" | "unknown"
    pub reason: String,
    pub command_preview: String,
    pub writes_hardware: bool,
}

/// Complete lazy-loaded inspection snapshot for a single project workspace.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectDetailSnapshot {
    pub project: Project,
    pub inspected_at: u64,
    pub from_cache: bool,
    pub components: Vec<ProjectComponentDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinora_toml: Option<TemplateManifestInfo>,
    pub config_files: Vec<ConfigFileInspection>,
    pub commands: Vec<ProjectCommandInfo>,
    pub diagnostics: Vec<ProjectDiagnostic>,
    pub git: ProjectGitInfo,
    pub operations: Vec<ProjectOperationGate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow_defaults: Option<Value>,
    pub unknown_fields: Vec<String>,
}

/// Verified CLI creation capabilities, profiles, and named sources exposed to Create Project UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectCreationOptions {
    pub cli_compatible: bool,
    pub cli_supports_composable: bool,
    pub cli_supports_legacy: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli_version: Option<String>,
    pub cli_status: String,
    pub cli_detail: String,
    pub config_status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_profile: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_parent: Option<String>,
    pub profiles: Vec<CliProfileSummary>,
    pub sources: Vec<CliSourceProfileSummary>,
    pub provider_rules: Vec<String>,
}

/// Input payload for computing a non-mutating project creation plan & preview.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectCreationPreviewRequest {
    pub name: String,
    pub parent: String,
    pub mode: String, // "profile" | "composable" | "local_template"
    #[serde(default)]
    pub profile: Option<String>,
    #[serde(default)]
    pub firmware_source: Option<String>,
    #[serde(default)]
    pub ui_source: Option<String>,
    #[serde(default)]
    pub protocol_source: Option<String>,
    #[serde(default)]
    pub template_path: Option<String>,
    #[serde(default)]
    pub git_ref: Option<String>,
}

/// Expected component slot included in a project creation preview.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpectedComponentPreview {
    pub role: String,
    pub provider: String,
    pub expected_path: String,
    pub source_name: String,
    pub source_kind: String,
    pub source_location: String,
}

/// Non-mutating creation plan computed from verified CLI rules and `config.json`.
/// Explicitly distinguishes expected paths from an actual CLI dry run (`is_dry_run = false`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectCreationPreview {
    pub valid: bool,
    pub is_dry_run: bool,
    pub preview_note: String,
    pub project_name: String,
    pub destination_path: String,
    pub destination_exists: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_used: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_ref: Option<String>,
    pub expected_components: Vec<ExpectedComponentPreview>,
    pub command_executable: String,
    pub command_args: Vec<String>,
    pub command_preview: String,
    pub prerequisites: Vec<String>,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

/// Command-specific capabilities probed from the installed Pinora CLI executable.
#[derive(Debug, Clone, Default)]
pub struct ProbedCliCapabilities {
    pub available: bool,
    pub status: String,
    pub detail: String,
    pub executable: Option<String>,
    pub version: Option<String>,
    pub supports_legacy_create: bool,
    pub supports_composable_create: bool,
    pub supports_legacy_workflows: bool,
    pub supports_component_targets: bool,
    pub supports_inspect_commands: bool,
    pub supports_json_flag: bool,
}
