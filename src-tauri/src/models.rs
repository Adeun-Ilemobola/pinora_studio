use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub project_name: String,
    pub firmware_path: String,
    pub ui_path: String,
    pub id: String,
    pub build_command: String,
    pub flash_command: String,
    pub install_components: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub cli_path: String,
    pub template_path: String,
    pub theme: String,
    pub view: String,
    #[serde(default)]
    pub repositories: BTreeMap<String, String>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            cli_path: String::new(),
            template_path: String::new(),
            theme: "dark".into(),
            view: "grid".into(),
            repositories: BTreeMap::new(),
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectMetadata {
    pub favorite: bool,
    pub group: String,
    pub tags: Vec<String>,
    pub notes: String,
    pub tasks: Vec<ProjectTask>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectTask {
    pub id: String,
    pub title: String,
    pub status: String,
    pub milestone: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub root: String,
    pub id: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioStore {
    pub schema_version: u32,
    pub settings: Settings,
    pub catalog: Vec<CatalogEntry>,
    pub metadata: BTreeMap<String, ProjectMetadata>,
    pub history: Vec<Operation>,
}
impl Default for StudioStore {
    fn default() -> Self {
        Self {
            schema_version: 1,
            settings: Settings::default(),
            catalog: vec![],
            metadata: BTreeMap::new(),
            history: vec![],
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Part {
    pub kind: String,
    pub label: String,
    pub path: String,
    pub available: bool,
    pub evidence: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub framework: Option<String>,
    #[serde(default)]
    pub origin: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default)]
    pub external: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceFamily {
    pub name: String,
    pub firmware: String,
    pub ui: Option<String>,
    pub available: bool,
    pub declared: bool,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Project {
    pub key: String,
    pub id: String,
    pub name: String,
    pub root: String,
    pub kind: String,
    pub status: String,
    pub diagnostic: String,
    pub registered: bool,
    pub workflows: Vec<String>,
    pub parts: Vec<Part>,
    pub sources: Vec<SourceFamily>,
    pub provenance: Option<serde_json::Value>,
    pub app_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<u32>,
    #[serde(default)]
    pub metadata_format: String,
    #[serde(default)]
    pub registry_sources: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registry_conflict: Option<String>,
    #[serde(default)]
    pub ui_variant: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workflow_engine: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_version: Option<String>,
    #[serde(default)]
    pub has_git: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub git_branch: Option<String>,
    #[serde(default)]
    pub has_pinora_toml: bool,
    #[serde(default)]
    pub component_providers: BTreeMap<String, String>,
    #[serde(default)]
    pub compatibility: String,
    #[serde(default)]
    pub diagnostic_count: usize,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct WorkspaceFingerprint {
    pub registry_stamp: String,
    #[serde(default)]
    pub modern_registry_stamp: String,
    pub store_stamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workspace {
    pub projects: Vec<Project>,
    pub registry_path: String,
    pub registry_error: Option<String>,
    #[serde(default)]
    pub modern_registry_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modern_registry_error: Option<String>,
    #[serde(default)]
    pub modern_registry_count: usize,
    #[serde(default)]
    pub legacy_registry_count: usize,
    #[serde(default)]
    pub unresolved_legacy_count: usize,
    pub store_path: String,
    pub store: StudioStore,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Progress {
    pub task: String,
    pub stage: String,
    pub message: String,
    #[serde(default)]
    pub detail: Option<String>,
    pub step: u64,
    pub total: u64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogLine {
    pub sequence: u64,
    pub time: u64,
    pub stream: String,
    pub text: String,
    pub progress: Option<Progress>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Operation {
    pub id: String,
    pub project_key: Option<String>,
    pub label: String,
    pub command: String,
    pub cwd: String,
    pub status: String,
    pub started: u64,
    pub ended: Option<u64>,
    pub exit_code: Option<i32>,
    pub message: String,
    pub progress: Option<Progress>,
    #[serde(default)]
    pub logs: Vec<LogLine>,
    #[serde(default)]
    pub dropped: u64,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct JobRequest {
    pub action: String,
    pub project_key: Option<String>,
    pub name: Option<String>,
    pub parent: Option<String>,
    pub template: Option<String>,
    pub reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub firmware_source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui_source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol_source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolInfo {
    pub name: String,
    pub path: Option<String>,
    pub detail: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diagnostics {
    pub cli_path: String,
    #[serde(default)]
    pub cli_found: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cli_source: Option<String>,
    pub compatible: bool,
    #[serde(default)]
    pub outdated_cli: bool,
    pub version: String,
    pub detail: String,
    pub tools: Vec<ToolInfo>,
}

pub const EVENT_OPERATION_UPDATED: &str = "studio-operation-updated";
pub const EVENT_OPERATION_LEGACY: &str = "studio-operation";
pub const EVENT_WORKSPACE_CHANGED: &str = "studio-workspace-changed";
pub const EVENT_CLOSE_BLOCKED: &str = "studio-close-blocked";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationEventKind {
    Created,
    Progress,
    Stopping,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationEventPayload {
    pub kind: OperationEventKind,
    pub operation: Operation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceChangeReason {
    OperationFinished,
    SettingsSaved,
    MetadataSaved,
    CatalogUpdated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceChangedPayload {
    pub reason: WorkspaceChangeReason,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_key: Option<String>,
}
