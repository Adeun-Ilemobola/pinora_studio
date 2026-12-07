use crate::{
    config::display_path,
    error::{StudioError, StudioResult},
    models::Settings,
    repo_models::{
        find_core_repo, ActionsPage, CollaborationPage, CommitDetail, CommitHistoryPage,
        CoreRepoSpec, LocalRepoInfo, ReleasesPage, RemoteRepoInfo, RepositorySnapshot,
        SyncComparison, CORE_REPOSITORIES,
    },
    services::{git, github::GitHubClient, tools},
    store::Store,
};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const DEFAULT_REMOTE_TTL: Duration = Duration::from_secs(300);
const DEFAULT_DETAIL_TTL: Duration = Duration::from_secs(180);
const MAX_DETAIL_CACHE_ENTRIES: usize = 48;

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Clone)]
struct CachedEntry<T> {
    value: T,
    fetched_at: Instant,
}

#[derive(Default)]
struct RepoCache {
    remote_overviews: HashMap<String, CachedEntry<RemoteRepoInfo>>,
    actions: HashMap<(String, u32), CachedEntry<ActionsPage>>,
    releases: HashMap<(String, u32), CachedEntry<ReleasesPage>>,
    collaboration: HashMap<(String, u32), CachedEntry<CollaborationPage>>,
    generations: HashMap<String, u64>,
}

impl RepoCache {
    fn next_generation(&mut self, repo_id: &str) -> u64 {
        let entry = self.generations.entry(repo_id.to_string()).or_insert(0);
        *entry += 1;
        *entry
    }

    fn current_generation(&self, repo_id: &str) -> u64 {
        self.generations.get(repo_id).copied().unwrap_or(0)
    }
}

pub struct RepositoryManager {
    github: GitHubClient,
    remote_ttl: Duration,
    detail_ttl: Duration,
    cache: Mutex<RepoCache>,
    enable_sibling_discovery: bool,
}

impl Default for RepositoryManager {
    fn default() -> Self {
        Self::new(
            GitHubClient::default(),
            DEFAULT_REMOTE_TTL,
            DEFAULT_DETAIL_TTL,
            true,
        )
    }
}

impl RepositoryManager {
    pub fn new(
        github: GitHubClient,
        remote_ttl: Duration,
        detail_ttl: Duration,
        enable_sibling_discovery: bool,
    ) -> Self {
        Self {
            github,
            remote_ttl,
            detail_ttl,
            cache: Mutex::new(RepoCache::default()),
            enable_sibling_discovery,
        }
    }

    /// Inspects all three configured core Pinora repositories concurrently (bounded to 3 threads).
    pub fn list_repositories(
        &self,
        store: &Store,
        include_remote: bool,
        force_remote: bool,
    ) -> StudioResult<Vec<RepositorySnapshot>> {
        let settings = store.read()?.settings;
        let snapshots = std::thread::scope(|scope| {
            let handles: Vec<_> = CORE_REPOSITORIES
                .iter()
                .map(|spec| {
                    let settings_ref = &settings;
                    scope.spawn(move || {
                        self.build_snapshot(spec, settings_ref, include_remote, force_remote)
                    })
                })
                .collect();
            handles
                .into_iter()
                .filter_map(|h| h.join().ok())
                .collect::<Vec<_>>()
        });
        Ok(snapshots)
    }

    pub fn refresh_repository(
        &self,
        store: &Store,
        repo_id: &str,
        include_remote: bool,
        force_remote: bool,
    ) -> StudioResult<RepositorySnapshot> {
        let spec = find_core_repo(repo_id)
            .ok_or_else(|| StudioError::not_found(format!("Unknown repository: {repo_id}")))?;
        let settings = store.read()?.settings;
        Ok(self.build_snapshot(spec, &settings, include_remote, force_remote))
    }

    pub fn save_repository_path(
        &self,
        store: &Store,
        repo_id: &str,
        raw_path: String,
    ) -> StudioResult<RepositorySnapshot> {
        let spec = find_core_repo(repo_id)
            .ok_or_else(|| StudioError::not_found(format!("Unknown repository: {repo_id}")))?;
        let trimmed = raw_path.trim();
        let normalized = if trimmed.is_empty() {
            None
        } else {
            let canonical = fs::canonicalize(trimmed).map_err(|e| {
                StudioError::invalid_path(format!("Repository directory is unavailable: {e}"))
                    .with_detail(e)
            })?;
            if !canonical.is_dir() {
                return Err(StudioError::invalid_path(
                    "Select a directory for the local repository checkout",
                ));
            }
            Some(display_path(&canonical))
        };

        store.update(|data| {
            match &normalized {
                Some(path) => {
                    data.settings
                        .repositories
                        .insert(spec.id.to_string(), path.clone());
                }
                None => {
                    data.settings.repositories.remove(spec.id);
                }
            }
            Ok(())
        })?;

        let settings = store.read()?.settings;
        Ok(self.build_snapshot(spec, &settings, false, false))
    }

    pub fn open_repository_location(
        &self,
        store: &Store,
        repo_id: &str,
        editor: bool,
    ) -> StudioResult<()> {
        let spec = find_core_repo(repo_id)
            .ok_or_else(|| StudioError::not_found(format!("Unknown repository: {repo_id}")))?;
        let settings = store.read()?.settings;
        let (resolved, _) = self.resolve_local_path(spec, &settings);
        let path = resolved.ok_or_else(|| {
            StudioError::not_found(
                "No local checkout is configured for this repository. Set a local path first.",
            )
        })?;
        tools::open_location(&path, editor)
    }

    pub fn load_history(
        &self,
        store: &Store,
        repo_id: &str,
        source: &str,
        branch: Option<&str>,
        page: u32,
        per_page: u32,
    ) -> StudioResult<CommitHistoryPage> {
        let spec = find_core_repo(repo_id)
            .ok_or_else(|| StudioError::not_found(format!("Unknown repository: {repo_id}")))?;
        match source {
            "local" => {
                let settings = store.read()?.settings;
                let (resolved, _) = self.resolve_local_path(spec, &settings);
                let path = resolved.ok_or_else(|| {
                    StudioError::not_found("No local repository checkout is available")
                })?;
                git::inspect_local_history(
                    spec.id,
                    &path,
                    branch,
                    page,
                    per_page,
                    &spec.remote_url(),
                )
            }
            "remote" => self
                .github
                .fetch_remote_commits(spec.id, spec.owner, spec.repo, branch, page, per_page),
            _ => Err(StudioError::invalid_argument(
                "History source must be 'local' or 'remote'",
            )),
        }
    }

    pub fn load_commit_detail(
        &self,
        store: &Store,
        repo_id: &str,
        source: &str,
        sha: &str,
        remote_present: bool,
    ) -> StudioResult<CommitDetail> {
        let spec = find_core_repo(repo_id)
            .ok_or_else(|| StudioError::not_found(format!("Unknown repository: {repo_id}")))?;
        match source {
            "local" => {
                let settings = store.read()?.settings;
                let (resolved, _) = self.resolve_local_path(spec, &settings);
                let path = resolved.ok_or_else(|| {
                    StudioError::not_found("No local repository checkout is available")
                })?;
                git::inspect_local_commit_detail(&path, sha, &spec.remote_url(), remote_present)
            }
            "remote" => self
                .github
                .fetch_remote_commit_detail(spec.owner, spec.repo, sha),
            _ => Err(StudioError::invalid_argument(
                "Commit detail source must be 'local' or 'remote'",
            )),
        }
    }

    pub fn load_actions(
        &self,
        repo_id: &str,
        page: u32,
        force_refresh: bool,
    ) -> StudioResult<ActionsPage> {
        let spec = find_core_repo(repo_id)
            .ok_or_else(|| StudioError::not_found(format!("Unknown repository: {repo_id}")))?;
        let page = page.max(1);
        let key = (spec.id.to_string(), page);

        let cached = self
            .cache
            .lock()
            .ok()
            .and_then(|c| c.actions.get(&key).cloned());
        if !force_refresh {
            if let Some(entry) = &cached {
                if entry.fetched_at.elapsed() < self.detail_ttl && entry.value.status == "ok" {
                    return Ok(entry.value.clone());
                }
            }
        }

        let fresh = self
            .github
            .fetch_workflow_runs(spec.id, spec.owner, spec.repo, page);
        if fresh.status == "ok" {
            if let Ok(mut guard) = self.cache.lock() {
                if guard.actions.len() >= MAX_DETAIL_CACHE_ENTRIES {
                    guard.actions.clear();
                }
                guard.actions.insert(
                    key,
                    CachedEntry {
                        value: fresh.clone(),
                        fetched_at: Instant::now(),
                    },
                );
            }
            Ok(fresh)
        } else if let Some(entry) = cached.filter(|e| e.value.status == "ok") {
            let mut stale = entry.value;
            stale.stale = true;
            stale.error = fresh.error;
            Ok(stale)
        } else {
            Ok(fresh)
        }
    }

    pub fn load_releases(
        &self,
        store: &Store,
        repo_id: &str,
        page: u32,
        force_refresh: bool,
    ) -> StudioResult<ReleasesPage> {
        let spec = find_core_repo(repo_id)
            .ok_or_else(|| StudioError::not_found(format!("Unknown repository: {repo_id}")))?;
        let page = page.max(1);
        let key = (spec.id.to_string(), page);

        let settings = store.read()?.settings;
        let (resolved, _) = self.resolve_local_path(spec, &settings);
        let local = git::inspect_local_repo(resolved.as_deref());
        let remote_tags = self
            .cache
            .lock()
            .ok()
            .and_then(|c| {
                c.remote_overviews
                    .get(spec.id)
                    .map(|e| e.value.tags.clone())
            })
            .unwrap_or_default();

        let cached = self
            .cache
            .lock()
            .ok()
            .and_then(|c| c.releases.get(&key).cloned());
        if !force_refresh {
            if let Some(entry) = &cached {
                if entry.fetched_at.elapsed() < self.detail_ttl && entry.value.status == "ok" {
                    let mut val = entry.value.clone();
                    val.local_tags = local.tags;
                    val.manifest_version = local.manifest_version;
                    val.manifest_source = local.manifest_source;
                    return Ok(val);
                }
            }
        }

        let fresh = self.github.fetch_releases(
            spec.id,
            spec.owner,
            spec.repo,
            page,
            remote_tags,
            local.tags,
            local.manifest_version,
            local.manifest_source,
        );
        if fresh.status == "ok" {
            if let Ok(mut guard) = self.cache.lock() {
                if guard.releases.len() >= MAX_DETAIL_CACHE_ENTRIES {
                    guard.releases.clear();
                }
                guard.releases.insert(
                    key,
                    CachedEntry {
                        value: fresh.clone(),
                        fetched_at: Instant::now(),
                    },
                );
            }
            Ok(fresh)
        } else if let Some(entry) = cached.filter(|e| e.value.status == "ok") {
            let mut stale = entry.value;
            stale.stale = true;
            stale.error = fresh.error;
            Ok(stale)
        } else {
            Ok(fresh)
        }
    }

    pub fn load_collaboration(
        &self,
        repo_id: &str,
        page: u32,
        force_refresh: bool,
    ) -> StudioResult<CollaborationPage> {
        let spec = find_core_repo(repo_id)
            .ok_or_else(|| StudioError::not_found(format!("Unknown repository: {repo_id}")))?;
        let page = page.max(1);
        let key = (spec.id.to_string(), page);

        let cached = self
            .cache
            .lock()
            .ok()
            .and_then(|c| c.collaboration.get(&key).cloned());
        if !force_refresh {
            if let Some(entry) = &cached {
                if entry.fetched_at.elapsed() < self.detail_ttl && entry.value.status == "ok" {
                    return Ok(entry.value.clone());
                }
            }
        }

        let fresh = self
            .github
            .fetch_collaboration(spec.id, spec.owner, spec.repo, page);
        if fresh.status == "ok" {
            if let Ok(mut guard) = self.cache.lock() {
                if guard.collaboration.len() >= MAX_DETAIL_CACHE_ENTRIES {
                    guard.collaboration.clear();
                }
                guard.collaboration.insert(
                    key,
                    CachedEntry {
                        value: fresh.clone(),
                        fetched_at: Instant::now(),
                    },
                );
            }
            Ok(fresh)
        } else if let Some(entry) = cached.filter(|e| e.value.status == "ok") {
            let mut stale = entry.value;
            stale.stale = true;
            stale.error = fresh.error;
            Ok(stale)
        } else {
            Ok(fresh)
        }
    }

    fn build_snapshot(
        &self,
        spec: &CoreRepoSpec,
        settings: &Settings,
        include_remote: bool,
        force_remote: bool,
    ) -> RepositorySnapshot {
        let configured_local_path = settings
            .repositories
            .get(spec.id)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let (resolved_path, source) = self.resolve_local_path(spec, settings);
        let local = git::inspect_local_repo(resolved_path.as_deref());
        let remote = self.get_or_fetch_remote(spec, include_remote, force_remote);
        let sync = compute_sync(&local, &remote, resolved_path.as_deref());

        let mut diagnostics = Vec::new();
        if let Some(err) = &local.error {
            diagnostics.push(format!("Local: {err}"));
        }
        if let Some(err) = &remote.error {
            diagnostics.push(format!("Remote: {err}"));
        }
        if remote.stale {
            diagnostics.push("Showing cached remote data after a failed refresh.".into());
        }
        if local.status == "ready"
            && remote.status == "ok"
            && sync.state == "remote_commit_not_in_local_db"
        {
            diagnostics.push("Fresh remote commit is not in the local object database; Studio never auto-fetches reference repositories.".into());
        }

        RepositorySnapshot {
            id: spec.id.into(),
            name: spec.name.into(),
            purpose: spec.purpose.into(),
            owner: spec.owner.into(),
            repo: spec.repo.into(),
            remote_url: spec.remote_url(),
            configured_local_path,
            resolved_local_path: resolved_path.as_ref().map(|p| display_path(p)),
            local_path_source: source.into(),
            local,
            remote,
            sync,
            diagnostics,
            last_refreshed_at: now_ms(),
        }
    }

    fn get_or_fetch_remote(
        &self,
        spec: &CoreRepoSpec,
        include_remote: bool,
        force_remote: bool,
    ) -> RemoteRepoInfo {
        let cached = self
            .cache
            .lock()
            .ok()
            .and_then(|c| c.remote_overviews.get(spec.id).cloned());

        if !include_remote {
            if let Some(entry) = cached {
                let mut val = entry.value;
                if entry.fetched_at.elapsed() >= self.remote_ttl {
                    val.stale = true;
                }
                return val;
            }
            return RemoteRepoInfo {
                status: "not_loaded".into(),
                description: None,
                default_branch: None,
                visibility: None,
                archived: false,
                pushed_at: None,
                open_issues_count: None,
                html_url: spec.remote_url(),
                branches: vec![],
                tags: vec![],
                observed_at: None,
                stale: false,
                rate_limit: None,
                error: None,
            };
        }

        if !force_remote {
            if let Some(entry) = &cached {
                if entry.fetched_at.elapsed() < self.remote_ttl && entry.value.status == "ok" {
                    return entry.value.clone();
                }
            }
        }

        let generation = self
            .cache
            .lock()
            .ok()
            .map(|mut c| c.next_generation(spec.id))
            .unwrap_or(1);

        let fresh = self
            .github
            .fetch_repo_overview(spec.owner, spec.repo, &spec.remote_url());

        if fresh.status == "ok" {
            if let Ok(mut guard) = self.cache.lock() {
                let current_gen = guard.current_generation(spec.id);
                if generation >= current_gen {
                    guard.remote_overviews.insert(
                        spec.id.to_string(),
                        CachedEntry {
                            value: fresh.clone(),
                            fetched_at: Instant::now(),
                        },
                    );
                } else if let Some(newer) = guard.remote_overviews.get(spec.id) {
                    return newer.value.clone();
                }
            }
            fresh
        } else if let Some(entry) = cached.filter(|e| e.value.status == "ok") {
            let mut stale = entry.value;
            stale.stale = true;
            stale.error = fresh.error;
            if fresh.rate_limit.is_some() {
                stale.rate_limit = fresh.rate_limit;
            }
            stale
        } else {
            fresh
        }
    }

    fn resolve_local_path(
        &self,
        spec: &CoreRepoSpec,
        settings: &Settings,
    ) -> (Option<PathBuf>, &'static str) {
        if let Some(configured) = settings
            .repositories
            .get(spec.id)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
        {
            return (Some(PathBuf::from(configured)), "configured");
        }
        if let Ok(env_path) = std::env::var(spec.env_var) {
            let trimmed = env_path.trim();
            if !trimmed.is_empty() {
                return (Some(PathBuf::from(trimmed)), "env");
            }
        }
        if self.enable_sibling_discovery {
            if let Some(sibling) = find_safe_sibling_checkout(spec) {
                return (Some(sibling), "sibling");
            }
        }
        (None, "none")
    }
}

/// Safe, strictly bounded sibling discovery: checks only up to 4 ancestors of
/// the running dev process for a `pinora_studio` Git checkout, then checks its
/// immediate parent directory for direct sibling hints (`Pinora_Templat`,
/// `pinora_cli`, `pinora_studio`). Never scans arbitrary filesystem trees.
fn find_safe_sibling_checkout(spec: &CoreRepoSpec) -> Option<PathBuf> {
    let mut seeds = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        seeds.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            seeds.push(parent.to_path_buf());
        }
    }

    for seed in seeds {
        let mut current = Some(seed.as_path());
        for _ in 0..6 {
            let Some(dir) = current else { break };
            let is_studio_checkout = dir.join(".git").exists()
                && dir
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.eq_ignore_ascii_case("pinora_studio"));
            if is_studio_checkout {
                if spec.id == "pinora_studio" {
                    return Some(dir.to_path_buf());
                }
                if let Some(workspace_parent) = dir.parent() {
                    for hint in spec.dir_hints {
                        let candidate = workspace_parent.join(hint);
                        if candidate.is_dir() && candidate.join(".git").exists() {
                            return Some(candidate);
                        }
                    }
                }
                break;
            }
            current = dir.parent();
        }
    }
    None
}

pub fn compute_sync(
    local: &LocalRepoInfo,
    remote: &RemoteRepoInfo,
    local_root: Option<&Path>,
) -> SyncComparison {
    if local.status != "ready" {
        if remote.status == "ok" {
            return SyncComparison {
                state: "remote_only".into(),
                comparison_ref: remote
                    .default_branch
                    .as_ref()
                    .map(|b| format!("GitHub {b}")),
                remote_branch: remote.default_branch.clone(),
                remote_sha: remote
                    .branches
                    .iter()
                    .find(|b| b.is_default)
                    .map(|b| b.sha.clone()),
                ahead: None,
                behind: None,
                detail: "No local checkout available; showing remote GitHub metadata only.".into(),
            };
        }
        return SyncComparison {
            state: "unknown".into(),
            comparison_ref: None,
            remote_branch: None,
            remote_sha: None,
            ahead: None,
            behind: None,
            detail: "Neither a valid local checkout nor fresh remote metadata is available.".into(),
        };
    }

    if local.detached_head {
        return SyncComparison {
            state: "detached_head".into(),
            comparison_ref: None,
            remote_branch: remote.default_branch.clone(),
            remote_sha: remote
                .branches
                .iter()
                .find(|b| b.is_default)
                .map(|b| b.sha.clone()),
            ahead: None,
            behind: None,
            detail: "Local checkout is on a detached HEAD; branch synchronization does not apply."
                .into(),
        };
    }

    let active_branch = local.active_branch.as_deref().unwrap_or("");
    let local_sha = local.head_commit.as_ref().map(|c| c.sha.as_str());

    if remote.status == "ok" {
        let matched_remote = remote.branches.iter().find(|b| b.name == active_branch);
        if let Some(rem_branch) = matched_remote {
            let cmp_ref = Some(format!("GitHub {}", rem_branch.name));
            if let (Some(l_sha), Some(root)) = (local_sha, local_root) {
                match git::compare_local_commits(root, l_sha, &rem_branch.sha) {
                    Some((0, 0)) => {
                        return SyncComparison {
                            state: "synced".into(),
                            comparison_ref: cmp_ref,
                            remote_branch: Some(rem_branch.name.clone()),
                            remote_sha: Some(rem_branch.sha.clone()),
                            ahead: Some(0),
                            behind: Some(0),
                            detail: format!(
                                "Local branch `{active_branch}` matches freshly observed GitHub `{}` ({}).",
                                rem_branch.name, rem_branch.short_sha
                            ),
                        };
                    }
                    Some((ahead, 0)) => {
                        return SyncComparison {
                            state: "ahead".into(),
                            comparison_ref: cmp_ref,
                            remote_branch: Some(rem_branch.name.clone()),
                            remote_sha: Some(rem_branch.sha.clone()),
                            ahead: Some(ahead),
                            behind: Some(0),
                            detail: format!(
                                "Local `{active_branch}` is {ahead} commit(s) ahead of GitHub `{}`.",
                                rem_branch.name
                            ),
                        };
                    }
                    Some((0, behind)) => {
                        return SyncComparison {
                            state: "behind".into(),
                            comparison_ref: cmp_ref,
                            remote_branch: Some(rem_branch.name.clone()),
                            remote_sha: Some(rem_branch.sha.clone()),
                            ahead: Some(0),
                            behind: Some(behind),
                            detail: format!(
                                "Local `{active_branch}` is {behind} commit(s) behind GitHub `{}`.",
                                rem_branch.name
                            ),
                        };
                    }
                    Some((ahead, behind)) => {
                        return SyncComparison {
                            state: "diverged".into(),
                            comparison_ref: cmp_ref,
                            remote_branch: Some(rem_branch.name.clone()),
                            remote_sha: Some(rem_branch.sha.clone()),
                            ahead: Some(ahead),
                            behind: Some(behind),
                            detail: format!(
                                "Local `{active_branch}` diverged from GitHub `{}` (+{ahead} / -{behind}).",
                                rem_branch.name
                            ),
                        };
                    }
                    None => {
                        return SyncComparison {
                            state: "remote_commit_not_in_local_db".into(),
                            comparison_ref: cmp_ref,
                            remote_branch: Some(rem_branch.name.clone()),
                            remote_sha: Some(rem_branch.sha.clone()),
                            ahead: None,
                            behind: None,
                            detail: format!(
                                "GitHub `{}` is at {} which is not in the local Git object database. Exact ahead/behind counts require fetching externally.",
                                rem_branch.name, rem_branch.short_sha
                            ),
                        };
                    }
                }
            }
        } else {
            return SyncComparison {
                state: "no_remote_match".into(),
                comparison_ref: remote
                    .default_branch
                    .as_ref()
                    .map(|b| format!("GitHub default {b}")),
                remote_branch: remote.default_branch.clone(),
                remote_sha: remote
                    .branches
                    .iter()
                    .find(|b| b.is_default)
                    .map(|b| b.sha.clone()),
                ahead: None,
                behind: None,
                detail: format!(
                    "Local branch `{active_branch}` was not found among GitHub remote branches."
                ),
            };
        }
    }

    // Remote is unavailable or not yet loaded: do NOT claim synchronized based on stale tracking refs.
    if local.upstream_branch.is_none() {
        return SyncComparison {
            state: "missing_upstream".into(),
            comparison_ref: None,
            remote_branch: None,
            remote_sha: None,
            ahead: None,
            behind: None,
            detail: format!(
                "Local branch `{active_branch}` has no configured upstream and remote status is {}.",
                remote.status
            ),
        };
    }

    let tracking_note = match (local.tracking_ahead, local.tracking_behind) {
        (Some(a), Some(b)) => format!(
            "Cached local tracking ref `{}` reports +{a} / -{b} (may be stale until remote is checked).",
            local.upstream_branch.as_deref().unwrap_or("upstream")
        ),
        _ => format!(
            "Upstream `{}` is configured, but remote status is {}.",
            local.upstream_branch.as_deref().unwrap_or("upstream"),
            remote.status
        ),
    };

    SyncComparison {
        state: if remote.status == "offline" || remote.status == "rate_limited" {
            "offline".into()
        } else {
            "unknown".into()
        },
        comparison_ref: local
            .upstream_branch
            .as_ref()
            .map(|u| format!("Cached tracking ref {u}")),
        remote_branch: None,
        remote_sha: None,
        ahead: local.tracking_ahead,
        behind: local.tracking_behind,
        detail: tracking_note,
    }
}
