use crate::{
    error::{StudioError, StudioResult},
    project_models::{ProjectGitInfo, ProjectGitRemote},
    services::{
        cli::configuration::redact_url_credentials,
        git::{self, DEFAULT_GIT_TIMEOUT},
        tools,
    },
};
use std::path::Path;

/// Strictly read-only local Git repository inspection for a generated Pinora project.
/// Reuses Phase 05 `services::git` (`--no-optional-locks`, prompt-free, zero mutations).
/// Never runs `git init`, `git fetch`, `git pull`, `git commit`, or `git push`.
pub fn inspect_project_git(root: &Path) -> ProjectGitInfo {
    if !root.is_dir() {
        return empty_git(
            "missing",
            Some("Project directory does not exist on disk.".into()),
        );
    }

    let Some(git_exe) = tools::find_program("git") else {
        return empty_git(
            "git_missing",
            Some("Git executable was not found on PATH.".into()),
        );
    };

    let local = git::inspect_local_repo_with_git(&git_exe, root, DEFAULT_GIT_TIMEOUT);
    if local.status != "ready" {
        return ProjectGitInfo {
            available: false,
            status: local.status,
            branch: None,
            head_sha: None,
            head_short_sha: None,
            head_subject: None,
            head_date: None,
            detached: false,
            is_dirty: false,
            staged: 0,
            unstaged: 0,
            untracked: 0,
            upstream: None,
            ahead: 0,
            behind: 0,
            remotes: vec![],
            recent_commits: vec![],
            error: local.error,
        };
    }

    // Load a small bounded slice of recent local commits strictly read-only.
    let recent_commits = git::inspect_local_history_with_git(
        "project",
        &git_exe,
        root,
        None,
        1,
        8,
        "",
        DEFAULT_GIT_TIMEOUT,
    )
    .map(|page| page.items)
    .unwrap_or_default();

    let remotes: Vec<ProjectGitRemote> = local
        .remotes
        .into_iter()
        .map(|r| {
            let redacted = redact_url_credentials(&r.fetch_url);
            let openable = to_safe_https_remote_url(&r.fetch_url);
            ProjectGitRemote {
                name: r.name,
                display_url: redacted,
                openable_https_url: openable,
            }
        })
        .collect();

    let head_sha = local.head_commit.as_ref().map(|c| c.sha.clone());
    let head_short_sha = local.head_commit.as_ref().map(|c| c.short_sha.clone());
    let head_subject = local.head_commit.as_ref().map(|c| c.subject.clone());
    let head_date = local.head_commit.as_ref().map(|c| c.date.clone());

    ProjectGitInfo {
        available: true,
        status: "ready".into(),
        branch: local.active_branch,
        head_sha,
        head_short_sha,
        head_subject,
        head_date,
        detached: local.detached_head,
        is_dirty: !local.working_tree.clean,
        staged: local.working_tree.staged as usize,
        unstaged: local.working_tree.unstaged as usize,
        untracked: local.working_tree.untracked as usize,
        upstream: local.upstream_branch,
        ahead: local.tracking_ahead.unwrap_or(0),
        behind: local.tracking_behind.unwrap_or(0),
        remotes,
        recent_commits,
        error: None,
    }
}

/// Converts a project's configured Git remote URL (HTTPS or `git@host:owner/repo.git`)
/// into a validated, credential-free `https://` web URL for safe OS browser launching.
/// Kept completely separate from Phase 05's 3-core-repo GitHub allowlist (`validate_github_url`).
pub fn to_safe_https_remote_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return None;
    }
    if let Some(rest) = trimmed.strip_prefix("https://") {
        // Reject embedded credentials, fragments, or query strings.
        if rest.contains('@') || rest.contains('?') || rest.contains('#') {
            return None;
        }
        let host = rest.split('/').next().unwrap_or("");
        if host.is_empty() || !host.contains('.') || host.eq_ignore_ascii_case("localhost") {
            return None;
        }
        let cleaned = trimmed.trim_end_matches(".git").trim_end_matches('/');
        return Some(cleaned.to_string());
    }
    if let Some(rest) = trimmed.strip_prefix("git@") {
        let (host, path) = rest.split_once(':')?;
        if host.is_empty()
            || !host.contains('.')
            || host.contains('/')
            || path.is_empty()
            || path.contains('@')
            || path.contains('?')
            || path.contains('#')
        {
            return None;
        }
        let clean_path = path
            .trim_start_matches('/')
            .trim_end_matches(".git")
            .trim_end_matches('/');
        if clean_path.is_empty() {
            return None;
        }
        return Some(format!("https://{host}/{clean_path}"));
    }
    None
}

/// Separate trust boundary for opening a generated project's configured HTTPS remote URL:
/// only permits opening an exact `openable_https_url` verified directly from that project's
/// local `.git` remote configuration. Never weakens `tools::validate_github_url`.
pub fn open_verified_project_remote(root: &Path, requested_url: &str) -> StudioResult<()> {
    let normalized = requested_url.trim().trim_end_matches('/');
    let git_info = inspect_project_git(root);
    let allowed = git_info.remotes.iter().any(|remote| {
        remote
            .openable_https_url
            .as_deref()
            .is_some_and(|u| u.trim_end_matches('/') == normalized)
    });
    if !allowed {
        return Err(StudioError::invalid_argument(
            "Only HTTPS URLs matching this project's verified Git remotes can be opened.",
        ));
    }
    tools::open_validated_https_url(normalized)
}

fn empty_git(status: &str, error: Option<String>) -> ProjectGitInfo {
    ProjectGitInfo {
        available: false,
        status: status.into(),
        branch: None,
        head_sha: None,
        head_short_sha: None,
        head_subject: None,
        head_date: None,
        detached: false,
        is_dirty: false,
        staged: 0,
        unstaged: 0,
        untracked: 0,
        upstream: None,
        ahead: 0,
        behind: 0,
        remotes: vec![],
        recent_commits: vec![],
        error,
    }
}
