use crate::{
    config::RuntimeCapabilities,
    repo_models::{ReleaseInfo, RepositorySnapshot, TagInfo},
};
use serde::{Deserialize, Serialize};

/// Compile-time metadata embedded into the running Pinora Studio binary.
/// Contains zero personal paths, usernames, tokens, or unrelated system secrets.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddedBuildMetadata {
    pub app_name: String,
    pub version: String,
    pub identifier: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_sha: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_short_sha: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_branch: Option<String>,
    /// `"true" | "false" | "unknown"`
    pub git_dirty: String,
    pub build_timestamp: String,
    /// `"source_date_epoch" | "build_clock"`
    pub build_timestamp_source: String,
    pub profile: String,
    pub target: String,
    pub target_os: String,
    pub target_arch: String,
    pub rustc_version: String,
}

/// Comparison between the running executable's embedded identity and the local source checkout.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionAlignmentInfo {
    pub running_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package_json_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cargo_toml_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tauri_conf_version: Option<String>,
    pub source_available: bool,
    pub source_aligned: bool,
    pub running_matches_source_version: bool,
    pub running_matches_source_commit: Option<bool>,
    /// `"aligned" | "running_older_build" | "source_dirty" | "version_drift" | "source_unavailable" | "git_unavailable"`
    pub comparison_status: String,
    pub comparison_detail: String,
}

/// Remote GitHub release and tag state for Pinora Studio (never implies an update from a tag alone).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioReleaseSummary {
    pub remote_status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_default_branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_head_sha: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_stable_release: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_prerelease: Option<String>,
    pub releases: Vec<ReleaseInfo>,
    pub tags: Vec<TagInfo>,
    pub note: String,
}

/// Individual subsystem health entry inside Studio's Ecosystem Health dashboard.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcosystemHealthItem {
    pub id: String,
    pub name: String,
    pub category: String,
    /// `"healthy" | "warning" | "incompatible" | "missing" | "blocked" | "unknown" | "not_inspected"`
    pub status: String,
    pub summary: String,
    pub detail: String,
    pub cached: bool,
}

/// Outcome of the startup legacy-identifier storage migration check (`com.adeun.pinora_studio` -> `com.adeun.pinora-studio`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageMigrationReport {
    /// `"not_needed" | "migrated" | "already_synced" | "conflict" | "legacy_corrupt" | "destination_corrupt" | "locked" | "override_active" | "error"`
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legacy_dir: Option<String>,
    pub target_dir: String,
    pub detail: String,
    pub requires_user_action: bool,
    pub backup_copied: bool,
}

/// Safe, read-only visibility into Studio's application persistence and locks.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioStorageInfo {
    pub app_data_dir: String,
    pub active_store_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legacy_data_dir: Option<String>,
    pub pinora_studio_home_override: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<u32>,
    /// `"valid" | "missing" | "corrupt" | "unsupported_schema" | "error"`
    pub store_status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store_size_bytes: Option<u64>,
    pub backup_path: String,
    pub backup_exists: bool,
    pub store_lock_present: bool,
    pub runner_lock_present: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_dir: Option<String>,
    pub migration: StorageMigrationReport,
    pub cache_summary: Vec<String>,
    pub diagnostics: Vec<StudioDiagnosticItem>,
}

/// Structured diagnostic entry surfaced in Studio Overview, Storage, and Diagnostics tabs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioDiagnosticItem {
    pub id: String,
    /// `"error" | "warning" | "info"`
    pub severity: String,
    pub category: String,
    pub title: String,
    pub detail: String,
}

/// Complete Studio Self-Management & Diagnostics snapshot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioInfoSnapshot {
    pub inspected_at: u64,
    pub build: EmbeddedBuildMetadata,
    pub versions: VersionAlignmentInfo,
    pub studio_repo: RepositorySnapshot,
    pub releases: StudioReleaseSummary,
    pub health: Vec<EcosystemHealthItem>,
    pub storage: StudioStorageInfo,
    pub diagnostics: Vec<StudioDiagnosticItem>,
    pub capabilities: RuntimeCapabilities,
}

/// Redacted, portable diagnostic report preview returned before saving to disk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticExportPreview {
    /// `"markdown" | "json"`
    pub format: String,
    pub include_local_paths: bool,
    pub redaction_notes: Vec<String>,
    pub excluded_categories: Vec<String>,
    pub content: String,
    pub byte_length: usize,
}
