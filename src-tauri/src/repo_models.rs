use serde::{Deserialize, Serialize};

pub const GITHUB_OWNER: &str = "Adeun-Ilemobola";

#[derive(Debug, Clone, Copy)]
pub struct CoreRepoSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub purpose: &'static str,
    pub owner: &'static str,
    pub repo: &'static str,
    pub env_var: &'static str,
    pub dir_hints: &'static [&'static str],
}

pub const CORE_REPOSITORIES: &[CoreRepoSpec] = &[
    CoreRepoSpec {
        id: "pinora_template",
        name: "Pinora Template",
        purpose: "ESP32 firmware templates, shared protocol, and companion desktop UI reference",
        owner: GITHUB_OWNER,
        repo: "Pinora_Templat",
        env_var: "PINORA_TEMPLATE_REPO",
        dir_hints: &["Pinora_Templat"],
    },
    CoreRepoSpec {
        id: "pinora_cli",
        name: "Pinora CLI",
        purpose: "Project scaffolding, canonical registry, and local workflow runner",
        owner: GITHUB_OWNER,
        repo: "pinora_cli",
        env_var: "PINORA_CLI_REPO",
        dir_hints: &["pinora_cli"],
    },
    CoreRepoSpec {
        id: "pinora_studio",
        name: "Pinora Studio",
        purpose: "Centralized local desktop workbench for the Pinora ecosystem",
        owner: GITHUB_OWNER,
        repo: "pinora_studio",
        env_var: "PINORA_STUDIO_REPO",
        dir_hints: &["pinora_studio"],
    },
];

pub fn find_core_repo(id: &str) -> Option<&'static CoreRepoSpec> {
    CORE_REPOSITORIES.iter().find(|spec| spec.id == id)
}

impl CoreRepoSpec {
    pub fn remote_url(&self) -> String {
        format!("https://github.com/{}/{}", self.owner, self.repo)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitSummary {
    pub sha: String,
    pub short_sha: String,
    pub author: String,
    pub date: String,
    pub subject: String,
    pub parents: Vec<String>,
    pub refs: Vec<String>,
    pub files_changed: Option<u32>,
    pub insertions: Option<u32>,
    pub deletions: Option<u32>,
    pub remote_present: Option<bool>,
    pub html_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitFileChange {
    pub path: String,
    pub previous_path: Option<String>,
    pub status: String,
    pub additions: Option<u32>,
    pub deletions: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitDetail {
    pub sha: String,
    pub short_sha: String,
    pub author: String,
    pub date: String,
    pub subject: String,
    pub body: String,
    pub parents: Vec<String>,
    pub files_changed: u32,
    pub insertions: u32,
    pub deletions: u32,
    pub files: Vec<CommitFileChange>,
    pub files_truncated: bool,
    pub html_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitHistoryPage {
    pub repo_id: String,
    pub source: String,
    pub branch: Option<String>,
    pub items: Vec<CommitSummary>,
    pub page: u32,
    pub per_page: u32,
    pub has_more: bool,
    pub notice: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchInfo {
    pub name: String,
    pub kind: String,
    pub sha: String,
    pub short_sha: String,
    pub is_current: bool,
    pub is_default: bool,
    pub upstream: Option<String>,
    pub ahead: Option<u32>,
    pub behind: Option<u32>,
    pub track_status: Option<String>,
    pub last_commit_date: Option<String>,
    pub last_commit_subject: Option<String>,
    pub html_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagInfo {
    pub name: String,
    pub sha: String,
    pub short_sha: String,
    pub source: String,
    pub date: Option<String>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteUrlInfo {
    pub name: String,
    pub fetch_url: String,
    pub push_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChangeEntry {
    pub path: String,
    pub original_path: Option<String>,
    pub category: String,
    pub index_status: String,
    pub worktree_status: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorkingTreeSummary {
    pub clean: bool,
    pub staged: u32,
    pub unstaged: u32,
    pub untracked: u32,
    pub renamed: u32,
    pub deleted: u32,
    pub conflicted: u32,
    pub total: u32,
    pub truncated: bool,
    pub files: Vec<FileChangeEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncComparison {
    pub state: String,
    pub comparison_ref: Option<String>,
    pub remote_branch: Option<String>,
    pub remote_sha: Option<String>,
    pub ahead: Option<u32>,
    pub behind: Option<u32>,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalRepoInfo {
    pub status: String,
    pub git_available: bool,
    pub git_version: Option<String>,
    pub root: Option<String>,
    pub active_branch: Option<String>,
    pub detached_head: bool,
    pub head_commit: Option<CommitSummary>,
    pub upstream_branch: Option<String>,
    pub tracking_ahead: Option<u32>,
    pub tracking_behind: Option<u32>,
    pub tracking_status: String,
    pub remotes: Vec<RemoteUrlInfo>,
    pub local_branches: Vec<BranchInfo>,
    pub remote_tracking_branches: Vec<BranchInfo>,
    pub tags: Vec<TagInfo>,
    pub working_tree: WorkingTreeSummary,
    pub manifest_version: Option<String>,
    pub manifest_source: Option<String>,
    pub observed_at: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitInfo {
    pub limit: Option<u32>,
    pub remaining: Option<u32>,
    pub reset_at: Option<u64>,
    pub authenticated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteRepoInfo {
    pub status: String,
    pub description: Option<String>,
    pub default_branch: Option<String>,
    pub visibility: Option<String>,
    pub archived: bool,
    pub pushed_at: Option<String>,
    pub open_issues_count: Option<u32>,
    pub html_url: String,
    pub branches: Vec<BranchInfo>,
    pub tags: Vec<TagInfo>,
    pub observed_at: Option<u64>,
    pub stale: bool,
    pub rate_limit: Option<RateLimitInfo>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepositorySnapshot {
    pub id: String,
    pub name: String,
    pub purpose: String,
    pub owner: String,
    pub repo: String,
    pub remote_url: String,
    pub configured_local_path: Option<String>,
    pub resolved_local_path: Option<String>,
    pub local_path_source: String,
    pub local: LocalRepoInfo,
    pub remote: RemoteRepoInfo,
    pub sync: SyncComparison,
    pub diagnostics: Vec<String>,
    pub last_refreshed_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowRunInfo {
    pub id: u64,
    pub name: String,
    pub display_title: String,
    pub status: String,
    pub conclusion: Option<String>,
    pub branch: Option<String>,
    pub head_sha: String,
    pub short_sha: String,
    pub event: String,
    pub created_at: String,
    pub updated_at: String,
    pub html_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionsPage {
    pub repo_id: String,
    pub status: String,
    pub items: Vec<WorkflowRunInfo>,
    pub page: u32,
    pub has_more: bool,
    pub observed_at: Option<u64>,
    pub stale: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseInfo {
    pub id: u64,
    pub tag_name: String,
    pub name: String,
    pub draft: bool,
    pub prerelease: bool,
    pub published_at: Option<String>,
    pub body_excerpt: Option<String>,
    pub html_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleasesPage {
    pub repo_id: String,
    pub status: String,
    pub releases: Vec<ReleaseInfo>,
    pub remote_tags: Vec<TagInfo>,
    pub local_tags: Vec<TagInfo>,
    pub manifest_version: Option<String>,
    pub manifest_source: Option<String>,
    pub page: u32,
    pub has_more: bool,
    pub observed_at: Option<u64>,
    pub stale: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollaborationItem {
    pub number: u64,
    pub kind: String,
    pub title: String,
    pub state: String,
    pub draft: bool,
    pub author: String,
    pub labels: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
    pub comments: u32,
    pub html_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollaborationPage {
    pub repo_id: String,
    pub status: String,
    pub issues: Vec<CollaborationItem>,
    pub pull_requests: Vec<CollaborationItem>,
    pub page: u32,
    pub has_more: bool,
    pub observed_at: Option<u64>,
    pub stale: bool,
    pub error: Option<String>,
}
