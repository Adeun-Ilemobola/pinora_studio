use crate::{
    error::{StudioError, StudioResult},
    repo_models::{
        ActionsPage, BranchInfo, CollaborationItem, CollaborationPage, CommitDetail,
        CommitFileChange, CommitHistoryPage, CommitSummary, RateLimitInfo, ReleaseInfo,
        ReleasesPage, RemoteRepoInfo, TagInfo, WorkflowRunInfo,
    },
    services::git::{is_valid_ref_name, is_valid_sha},
};
use serde_json::Value;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const DEFAULT_GITHUB_API_BASE: &str = "https://api.github.com";
pub const DEFAULT_HTTP_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_GITHUB_BODY_BYTES: u64 = 2 * 1024 * 1024;
const MAX_DETAIL_FILES: usize = 200;

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn short_sha(sha: &str) -> String {
    sha.chars().take(7).collect()
}

fn percent_encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{:02X}", byte));
        }
    }
    out
}

fn is_loopback_http(url: &str) -> bool {
    url.starts_with("http://127.0.0.1:")
        || url.starts_with("http://localhost:")
        || url.starts_with("http://[::1]:")
}

fn read_optional_token() -> Option<String> {
    std::env::var("PINORA_GITHUB_TOKEN")
        .ok()
        .or_else(|| std::env::var("GITHUB_TOKEN").ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

#[derive(Debug)]
struct ApiResponse {
    status: u16,
    body: Value,
    rate_limit: RateLimitInfo,
    has_next: bool,
}

#[derive(Debug)]
enum ApiError {
    Offline(String),
    RateLimited(String, RateLimitInfo),
    NotFound(String),
    Other(String, Option<RateLimitInfo>),
}

impl ApiError {
    fn status_kind(&self) -> &'static str {
        match self {
            Self::Offline(_) => "offline",
            Self::RateLimited(_, _) => "rate_limited",
            Self::NotFound(_) => "not_found",
            Self::Other(_, _) => "error",
        }
    }

    fn message(&self) -> String {
        match self {
            Self::Offline(m) | Self::RateLimited(m, _) | Self::NotFound(m) | Self::Other(m, _) => {
                m.clone()
            }
        }
    }

    fn rate_limit(&self) -> Option<RateLimitInfo> {
        match self {
            Self::RateLimited(_, rl) => Some(rl.clone()),
            Self::Other(_, rl) => rl.clone(),
            _ => None,
        }
    }
}

pub struct GitHubClient {
    base_url: String,
    agent: ureq::Agent,
    allow_env_token: bool,
}

impl Default for GitHubClient {
    fn default() -> Self {
        Self::new(DEFAULT_GITHUB_API_BASE, DEFAULT_HTTP_TIMEOUT, true)
            .expect("Default GitHub HTTPS base URL is valid")
    }
}

impl GitHubClient {
    pub fn new(base_url: &str, timeout: Duration, allow_env_token: bool) -> StudioResult<Self> {
        let trimmed = base_url.trim_end_matches('/').to_string();
        if !trimmed.starts_with("https://") && !is_loopback_http(&trimmed) {
            return Err(StudioError::invalid_argument(
                "GitHub API base URL must use HTTPS (or loopback HTTP for tests)",
            ));
        }
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .http_status_as_error(false)
            .build();
        Ok(Self {
            base_url: trimmed,
            agent: config.into(),
            allow_env_token,
        })
    }

    fn get_json(&self, path_and_query: &str) -> Result<ApiResponse, ApiError> {
        let url = format!("{}{}", self.base_url, path_and_query);
        let token = if self.allow_env_token {
            read_optional_token()
        } else {
            None
        };
        let authenticated = token.is_some();

        let mut req = self
            .agent
            .get(&url)
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .header("User-Agent", "Pinora-Studio/0.1.0");
        if let Some(tok) = token {
            req = req.header("Authorization", &format!("Bearer {tok}"));
        }

        let mut resp = req.call().map_err(|err| {
            ApiError::Offline(format!(
                "Cannot reach GitHub right now (offline or network timeout): {err}"
            ))
        })?;

        let status = resp.status().as_u16();
        let headers = resp.headers();
        let header_u32 = |name: &str| -> Option<u32> {
            headers
                .get(name)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<u32>().ok())
        };
        let header_u64 = |name: &str| -> Option<u64> {
            headers
                .get(name)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<u64>().ok())
        };
        let has_next = headers
            .get("link")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|l| l.contains("rel=\"next\""));
        let rate_limit = RateLimitInfo {
            limit: header_u32("x-ratelimit-limit"),
            remaining: header_u32("x-ratelimit-remaining"),
            reset_at: header_u64("x-ratelimit-reset"),
            authenticated,
        };

        let raw_bytes = resp
            .body_mut()
            .with_config()
            .limit(MAX_GITHUB_BODY_BYTES)
            .read_to_vec()
            .map_err(|e| {
                ApiError::Other(
                    format!("Failed reading GitHub response body: {e}"),
                    Some(rate_limit.clone()),
                )
            })?;

        let parsed: Value = serde_json::from_slice(&raw_bytes).unwrap_or(Value::Null);
        let api_msg = parsed
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();

        if status == 404 {
            return Err(ApiError::NotFound(if api_msg.is_empty() {
                "Repository or resource was not found on GitHub.".into()
            } else {
                api_msg
            }));
        }
        if status == 429 || (status == 403 && rate_limit.remaining == Some(0)) {
            return Err(ApiError::RateLimited(
                "GitHub API rate limit reached. Local Git information remains available; wait for reset or configure PINORA_GITHUB_TOKEN.".into(),
                rate_limit,
            ));
        }
        if !(200..300).contains(&status) {
            return Err(ApiError::Other(
                if api_msg.is_empty() {
                    format!("GitHub API returned HTTP {status}.")
                } else {
                    format!("GitHub API returned HTTP {status}: {api_msg}")
                },
                Some(rate_limit),
            ));
        }
        if parsed.is_null() {
            return Err(ApiError::Other(
                "GitHub API returned malformed JSON.".into(),
                Some(rate_limit),
            ));
        }

        Ok(ApiResponse {
            status,
            body: parsed,
            rate_limit,
            has_next,
        })
    }

    /// Fetches lightweight remote repository overview (repo metadata + branches + tags).
    /// Never fetches unbounded commit history during startup/overview refresh.
    pub fn fetch_repo_overview(&self, owner: &str, repo: &str, remote_url: &str) -> RemoteRepoInfo {
        let meta_resp = match self.get_json(&format!("/repos/{owner}/{repo}")) {
            Ok(r) => r,
            Err(err) => {
                return RemoteRepoInfo {
                    status: err.status_kind().into(),
                    description: None,
                    default_branch: None,
                    visibility: None,
                    archived: false,
                    pushed_at: None,
                    open_issues_count: None,
                    html_url: remote_url.into(),
                    branches: vec![],
                    tags: vec![],
                    observed_at: None,
                    stale: false,
                    rate_limit: err.rate_limit(),
                    error: Some(err.message()),
                };
            }
        };

        let meta = &meta_resp.body;
        let default_branch = meta
            .get("default_branch")
            .and_then(Value::as_str)
            .map(str::to_string);
        let html_url = meta
            .get("html_url")
            .and_then(Value::as_str)
            .unwrap_or(remote_url)
            .to_string();

        let mut latest_rate_limit = meta_resp.rate_limit;
        let mut partial_errors = Vec::new();

        let branches = match self.get_json(&format!("/repos/{owner}/{repo}/branches?per_page=30")) {
            Ok(resp) => {
                latest_rate_limit = resp.rate_limit;
                parse_github_branches(&resp.body, default_branch.as_deref(), &html_url)
            }
            Err(err) => {
                partial_errors.push(format!("Branches unavailable: {}", err.message()));
                vec![]
            }
        };

        let tags = match self.get_json(&format!("/repos/{owner}/{repo}/tags?per_page=20")) {
            Ok(resp) => {
                latest_rate_limit = resp.rate_limit;
                parse_github_tags(&resp.body)
            }
            Err(err) => {
                partial_errors.push(format!("Tags unavailable: {}", err.message()));
                vec![]
            }
        };

        let _ = meta_resp.status;
        RemoteRepoInfo {
            status: "ok".into(),
            description: meta
                .get("description")
                .and_then(Value::as_str)
                .map(str::to_string),
            default_branch,
            visibility: meta
                .get("visibility")
                .and_then(Value::as_str)
                .map(str::to_string),
            archived: meta
                .get("archived")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            pushed_at: meta
                .get("pushed_at")
                .and_then(Value::as_str)
                .map(str::to_string),
            open_issues_count: meta
                .get("open_issues_count")
                .and_then(Value::as_u64)
                .map(|n| n as u32),
            html_url,
            branches,
            tags,
            observed_at: Some(now_ms()),
            stale: false,
            rate_limit: Some(latest_rate_limit),
            error: (!partial_errors.is_empty()).then(|| partial_errors.join(" ")),
        }
    }

    pub fn fetch_remote_commits(
        &self,
        repo_id: &str,
        owner: &str,
        repo: &str,
        branch: Option<&str>,
        page: u32,
        per_page: u32,
    ) -> StudioResult<CommitHistoryPage> {
        let page = page.max(1);
        let per_page = per_page.clamp(1, 50);
        if let Some(b) = branch {
            if !is_valid_ref_name(b) {
                return Err(StudioError::invalid_argument("Invalid branch reference"));
            }
        }
        let mut query = format!("/repos/{owner}/{repo}/commits?page={page}&per_page={per_page}");
        if let Some(b) = branch {
            query.push_str(&format!("&sha={}", percent_encode_query(b)));
        }

        let resp = self
            .get_json(&query)
            .map_err(|err| StudioError::io(err.message()))?;
        let arr = resp.body.as_array().ok_or_else(|| {
            StudioError::serialization("Unexpected GitHub commits payload (expected JSON array)")
        })?;

        let items = arr
            .iter()
            .filter_map(parse_github_commit_summary)
            .collect::<Vec<_>>();

        Ok(CommitHistoryPage {
            repo_id: repo_id.into(),
            source: "remote".into(),
            branch: branch.map(str::to_string),
            has_more: resp.has_next || items.len() == per_page as usize,
            items,
            page,
            per_page,
            notice: None,
        })
    }

    pub fn fetch_remote_commit_detail(
        &self,
        owner: &str,
        repo: &str,
        sha: &str,
    ) -> StudioResult<CommitDetail> {
        if !is_valid_sha(sha) {
            return Err(StudioError::invalid_argument("Invalid commit SHA"));
        }
        let resp = self
            .get_json(&format!("/repos/{owner}/{repo}/commits/{sha}"))
            .map_err(|err| StudioError::io(err.message()))?;
        parse_github_commit_detail(&resp.body)
            .ok_or_else(|| StudioError::serialization("Unexpected GitHub commit detail payload"))
    }

    pub fn fetch_workflow_runs(
        &self,
        repo_id: &str,
        owner: &str,
        repo: &str,
        page: u32,
    ) -> ActionsPage {
        let page = page.max(1);
        match self.get_json(&format!(
            "/repos/{owner}/{repo}/actions/runs?page={page}&per_page=20"
        )) {
            Ok(resp) => {
                let runs = resp
                    .body
                    .get("workflow_runs")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(parse_workflow_run)
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                ActionsPage {
                    repo_id: repo_id.into(),
                    status: "ok".into(),
                    has_more: resp.has_next,
                    items: runs,
                    page,
                    observed_at: Some(now_ms()),
                    stale: false,
                    error: None,
                }
            }
            Err(err) => ActionsPage {
                repo_id: repo_id.into(),
                status: err.status_kind().into(),
                items: vec![],
                page,
                has_more: false,
                observed_at: None,
                stale: false,
                error: Some(err.message()),
            },
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn fetch_releases(
        &self,
        repo_id: &str,
        owner: &str,
        repo: &str,
        page: u32,
        remote_tags: Vec<TagInfo>,
        local_tags: Vec<TagInfo>,
        manifest_version: Option<String>,
        manifest_source: Option<String>,
    ) -> ReleasesPage {
        let page = page.max(1);
        match self.get_json(&format!(
            "/repos/{owner}/{repo}/releases?page={page}&per_page=15"
        )) {
            Ok(resp) => {
                let releases = resp
                    .body
                    .as_array()
                    .map(|arr| arr.iter().filter_map(parse_release).collect::<Vec<_>>())
                    .unwrap_or_default();
                ReleasesPage {
                    repo_id: repo_id.into(),
                    status: "ok".into(),
                    releases,
                    remote_tags,
                    local_tags,
                    manifest_version,
                    manifest_source,
                    page,
                    has_more: resp.has_next,
                    observed_at: Some(now_ms()),
                    stale: false,
                    error: None,
                }
            }
            Err(err) => ReleasesPage {
                repo_id: repo_id.into(),
                status: err.status_kind().into(),
                releases: vec![],
                remote_tags,
                local_tags,
                manifest_version,
                manifest_source,
                page,
                has_more: false,
                observed_at: None,
                stale: false,
                error: Some(err.message()),
            },
        }
    }

    pub fn fetch_collaboration(
        &self,
        repo_id: &str,
        owner: &str,
        repo: &str,
        page: u32,
    ) -> CollaborationPage {
        let page = page.max(1);
        match self.get_json(&format!(
            "/repos/{owner}/{repo}/issues?state=open&page={page}&per_page=25"
        )) {
            Ok(resp) => {
                let mut issues = Vec::new();
                let mut pull_requests = Vec::new();
                if let Some(arr) = resp.body.as_array() {
                    for val in arr {
                        if let Some(item) = parse_collaboration_item(val) {
                            if item.kind == "pull_request" {
                                pull_requests.push(item);
                            } else {
                                issues.push(item);
                            }
                        }
                    }
                }
                CollaborationPage {
                    repo_id: repo_id.into(),
                    status: "ok".into(),
                    issues,
                    pull_requests,
                    page,
                    has_more: resp.has_next,
                    observed_at: Some(now_ms()),
                    stale: false,
                    error: None,
                }
            }
            Err(err) => CollaborationPage {
                repo_id: repo_id.into(),
                status: err.status_kind().into(),
                issues: vec![],
                pull_requests: vec![],
                page,
                has_more: false,
                observed_at: None,
                stale: false,
                error: Some(err.message()),
            },
        }
    }
}

fn parse_github_branches(
    body: &Value,
    default_branch: Option<&str>,
    repo_html_url: &str,
) -> Vec<BranchInfo> {
    let Some(arr) = body.as_array() else {
        return vec![];
    };
    arr.iter()
        .filter_map(|item| {
            let name = item.get("name")?.as_str()?.to_string();
            let sha = item
                .get("commit")
                .and_then(|c| c.get("sha"))
                .and_then(Value::as_str)?
                .to_string();
            let is_default = default_branch == Some(name.as_str());
            let html_url = Some(format!("{repo_html_url}/tree/{name}"));
            Some(BranchInfo {
                name,
                kind: "remote_github".into(),
                short_sha: short_sha(&sha),
                sha,
                is_current: false,
                is_default,
                upstream: None,
                ahead: None,
                behind: None,
                track_status: None,
                last_commit_date: None,
                last_commit_subject: None,
                html_url,
            })
        })
        .collect()
}

fn parse_github_tags(body: &Value) -> Vec<TagInfo> {
    let Some(arr) = body.as_array() else {
        return vec![];
    };
    arr.iter()
        .filter_map(|item| {
            let name = item.get("name")?.as_str()?.to_string();
            let sha = item
                .get("commit")
                .and_then(|c| c.get("sha"))
                .and_then(Value::as_str)?
                .to_string();
            Some(TagInfo {
                name,
                short_sha: short_sha(&sha),
                sha,
                source: "remote".into(),
                date: None,
                message: None,
            })
        })
        .collect()
}

fn parse_github_commit_summary(item: &Value) -> Option<CommitSummary> {
    let sha = item.get("sha")?.as_str()?.to_string();
    let commit = item.get("commit")?;
    let message = commit
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let subject = message.lines().next().unwrap_or("").to_string();
    let author = commit
        .get("author")
        .and_then(|a| a.get("name"))
        .and_then(Value::as_str)
        .or_else(|| {
            item.get("author")
                .and_then(|a| a.get("login"))
                .and_then(Value::as_str)
        })
        .unwrap_or("Unknown")
        .to_string();
    let date = commit
        .get("author")
        .and_then(|a| a.get("date"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let parents = item
        .get("parents")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|p| p.get("sha").and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let html_url = item
        .get("html_url")
        .and_then(Value::as_str)
        .map(str::to_string);

    Some(CommitSummary {
        short_sha: short_sha(&sha),
        sha,
        author,
        date,
        subject,
        parents,
        refs: vec![],
        files_changed: None,
        insertions: None,
        deletions: None,
        remote_present: Some(true),
        html_url,
    })
}

fn parse_github_commit_detail(item: &Value) -> Option<CommitDetail> {
    let summary = parse_github_commit_summary(item)?;
    let full_msg = item
        .get("commit")
        .and_then(|c| c.get("message"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let body = full_msg
        .split_once('\n')
        .map(|(_, rest)| rest.trim().to_string())
        .unwrap_or_default();

    let stats = item.get("stats");
    let insertions = stats
        .and_then(|s| s.get("additions"))
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    let deletions = stats
        .and_then(|s| s.get("deletions"))
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;

    let raw_files = item
        .get("files")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let total_files = raw_files.len() as u32;
    let files = raw_files
        .iter()
        .take(MAX_DETAIL_FILES)
        .filter_map(|f| {
            let path = f.get("filename")?.as_str()?.to_string();
            Some(CommitFileChange {
                path,
                previous_path: f
                    .get("previous_filename")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                status: f
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or("modified")
                    .to_string(),
                additions: f.get("additions").and_then(Value::as_u64).map(|n| n as u32),
                deletions: f.get("deletions").and_then(Value::as_u64).map(|n| n as u32),
            })
        })
        .collect();

    Some(CommitDetail {
        sha: summary.sha,
        short_sha: summary.short_sha,
        author: summary.author,
        date: summary.date,
        subject: summary.subject,
        body,
        parents: summary.parents,
        files_changed: total_files,
        insertions,
        deletions,
        files,
        files_truncated: (total_files as usize) > MAX_DETAIL_FILES,
        html_url: summary.html_url,
    })
}

fn parse_workflow_run(item: &Value) -> Option<WorkflowRunInfo> {
    let id = item.get("id")?.as_u64()?;
    let head_sha = item
        .get("head_sha")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    Some(WorkflowRunInfo {
        id,
        name: item
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("Workflow")
            .to_string(),
        display_title: item
            .get("display_title")
            .and_then(Value::as_str)
            .or_else(|| item.get("name").and_then(Value::as_str))
            .unwrap_or("Workflow run")
            .to_string(),
        status: item
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_string(),
        conclusion: item
            .get("conclusion")
            .and_then(Value::as_str)
            .map(str::to_string),
        branch: item
            .get("head_branch")
            .and_then(Value::as_str)
            .map(str::to_string),
        short_sha: short_sha(&head_sha),
        head_sha,
        event: item
            .get("event")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        created_at: item
            .get("created_at")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        updated_at: item
            .get("updated_at")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        html_url: item
            .get("html_url")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
    })
}

fn parse_release(item: &Value) -> Option<ReleaseInfo> {
    let id = item.get("id")?.as_u64()?;
    let tag_name = item.get("tag_name")?.as_str()?.to_string();
    let name = item
        .get("name")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(&tag_name)
        .to_string();
    let body_excerpt = item
        .get("body")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(280).collect());

    Some(ReleaseInfo {
        id,
        tag_name,
        name,
        draft: item.get("draft").and_then(Value::as_bool).unwrap_or(false),
        prerelease: item
            .get("prerelease")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        published_at: item
            .get("published_at")
            .and_then(Value::as_str)
            .map(str::to_string),
        body_excerpt,
        html_url: item
            .get("html_url")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
    })
}

fn parse_collaboration_item(item: &Value) -> Option<CollaborationItem> {
    let number = item.get("number")?.as_u64()?;
    let is_pr = item.get("pull_request").is_some();
    let labels = item
        .get("labels")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|l| l.get("name").and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    Some(CollaborationItem {
        number,
        kind: if is_pr { "pull_request" } else { "issue" }.into(),
        title: item
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        state: item
            .get("state")
            .and_then(Value::as_str)
            .unwrap_or("open")
            .to_string(),
        draft: item.get("draft").and_then(Value::as_bool).unwrap_or(false),
        author: item
            .get("user")
            .and_then(|u| u.get("login"))
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_string(),
        labels,
        created_at: item
            .get("created_at")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        updated_at: item
            .get("updated_at")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        comments: item.get("comments").and_then(Value::as_u64).unwrap_or(0) as u32,
        html_url: item
            .get("html_url")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
    })
}
