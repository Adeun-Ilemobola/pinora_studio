//! Deterministic Phase 05 integration tests for local Git inspection,
//! GitHub HTTP client (via local TcpListener mock server), caching, sync
//! semantics, security URL validation, and read-only guarantees.

use pinora_studio_lib::{
    config::display_path,
    error::ErrorCode,
    services::{
        git::{
            compare_local_commits, find_git_executable, inspect_local_commit_detail,
            inspect_local_history, inspect_local_repo, inspect_local_repo_with_git,
            run_git_command, DEFAULT_GIT_TIMEOUT,
        },
        github::GitHubClient,
        repositories::RepositoryManager,
        tools::validate_github_url,
    },
    store::Store,
};
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc,
    },
    thread,
    time::Duration,
};

struct TempWorkspace(PathBuf);

impl TempWorkspace {
    fn new(prefix: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("{prefix}-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn store(&self) -> Store {
        Store::new(self.0.join("studio.json"))
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn git_exec(cwd: &Path, args: &[&str]) -> String {
    let git = find_git_executable().expect("Git must be installed for integration tests");
    let out = std::process::Command::new(git)
        .current_dir(cwd)
        .args(args)
        .env("GIT_AUTHOR_NAME", "Pinora Tester")
        .env("GIT_AUTHOR_EMAIL", "tester@pinora.local")
        .env("GIT_COMMITTER_NAME", "Pinora Tester")
        .env("GIT_COMMITTER_EMAIL", "tester@pinora.local")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn init_sample_repo(dir: &Path) -> String {
    fs::create_dir_all(dir).unwrap();
    git_exec(dir, &["init", "-b", "main"]);
    fs::write(dir.join("README.md"), "# Sample\n").unwrap();
    fs::write(
        dir.join("pinora.toml"),
        "schema_version = 1\n[project]\nversion = \"0.9.0-test\"\n",
    )
    .unwrap();
    fs::write(dir.join("keep.txt"), "hello\n").unwrap();
    fs::write(dir.join("remove.txt"), "bye\n").unwrap();
    fs::write(dir.join("rename_me.txt"), "rename content\n").unwrap();
    git_exec(dir, &["add", "."]);
    git_exec(dir, &["commit", "-m", "chore: initial commit"]);
    git_exec(dir, &["tag", "v0.1.0"]);
    git_exec(dir, &["rev-parse", "HEAD"])
}

#[test]
fn local_git_inspects_clean_dirty_unicode_branches_detached_ahead_behind_history_and_is_readonly() {
    let ws = TempWorkspace::new("pinora-git-test");
    let bare = ws.0.join("origin.git");
    fs::create_dir_all(&bare).unwrap();
    git_exec(&bare, &["init", "--bare", "-b", "main"]);

    let repo = ws.0.join("repo café 日本語");
    let first_sha = init_sample_repo(&repo);
    git_exec(&repo, &["remote", "add", "origin", &display_path(&bare)]);
    git_exec(&repo, &["push", "-u", "origin", "main"]);

    // 1. Clean repo with upstream tracking & manifest version.
    let clean_info = inspect_local_repo(Some(&repo));
    assert_eq!(clean_info.status, "ready");
    assert!(clean_info.working_tree.clean);
    assert_eq!(clean_info.active_branch.as_deref(), Some("main"));
    assert_eq!(clean_info.upstream_branch.as_deref(), Some("origin/main"));
    assert_eq!(clean_info.tracking_ahead, Some(0));
    assert_eq!(clean_info.tracking_behind, Some(0));
    assert_eq!(clean_info.tracking_status, "up_to_date");
    assert_eq!(clean_info.manifest_version.as_deref(), Some("0.9.0-test"));
    assert_eq!(clean_info.manifest_source.as_deref(), Some("pinora.toml"));
    assert_eq!(clean_info.tags.len(), 1);
    assert_eq!(clean_info.tags[0].name, "v0.1.0");
    assert_eq!(
        clean_info.head_commit.as_ref().map(|c| c.sha.as_str()),
        Some(first_sha.as_str())
    );

    // 2. Second commit -> ahead by 1, branch with no upstream, and history pagination.
    fs::write(repo.join("keep.txt"), "hello updated\n").unwrap();
    git_exec(&repo, &["add", "keep.txt"]);
    git_exec(&repo, &["commit", "-m", "feat: second commit"]);
    let second_sha = git_exec(&repo, &["rev-parse", "HEAD"]);

    let ahead_info = inspect_local_repo(Some(&repo));
    assert_eq!(ahead_info.tracking_ahead, Some(1));
    assert_eq!(ahead_info.tracking_behind, Some(0));
    assert_eq!(ahead_info.tracking_status, "ahead");

    // Local history pagination (per_page = 1 across 2 commits).
    let page1 = inspect_local_history(
        "pinora_studio",
        &repo,
        None,
        1,
        1,
        "https://github.com/Adeun-Ilemobola/pinora_studio",
    )
    .unwrap();
    assert_eq!(page1.items.len(), 1);
    assert!(page1.has_more);
    assert_eq!(page1.items[0].sha, second_sha);
    assert_eq!(page1.items[0].remote_present, Some(false));
    assert!(page1.items[0].html_url.is_none());

    let page2 = inspect_local_history(
        "pinora_studio",
        &repo,
        None,
        2,
        1,
        "https://github.com/Adeun-Ilemobola/pinora_studio",
    )
    .unwrap();
    assert_eq!(page2.items.len(), 1);
    assert!(!page2.has_more);
    assert_eq!(page2.items[0].sha, first_sha);
    assert_eq!(page2.items[0].remote_present, Some(true));

    // Commit detail inspection.
    let detail = inspect_local_commit_detail(
        &repo,
        &second_sha,
        "https://github.com/Adeun-Ilemobola/pinora_studio",
        false,
    )
    .unwrap();
    assert_eq!(detail.files_changed, 1);
    assert_eq!(detail.files[0].path, "keep.txt");
    assert!(detail.html_url.is_none());

    // 3. Dirty repo with staged, unstaged, untracked, deleted, renamed, and Unicode files.
    fs::write(repo.join("staged_café.txt"), "staged\n").unwrap();
    git_exec(&repo, &["add", "staged_café.txt"]);
    fs::write(repo.join("keep.txt"), "unstaged edit\n").unwrap();
    fs::write(repo.join("untracked 日本語.txt"), "new\n").unwrap();
    git_exec(&repo, &["mv", "rename_me.txt", "renamed_target.txt"]);
    fs::remove_file(repo.join("remove.txt")).unwrap();

    let dirty_info = inspect_local_repo(Some(&repo));
    assert!(!dirty_info.working_tree.clean);
    assert!(dirty_info.working_tree.staged >= 1);
    assert!(dirty_info.working_tree.unstaged >= 1);
    assert_eq!(dirty_info.working_tree.untracked, 1);
    assert_eq!(dirty_info.working_tree.renamed, 1);
    assert_eq!(dirty_info.working_tree.deleted, 1);
    assert!(dirty_info
        .working_tree
        .files
        .iter()
        .any(|f| f.path == "untracked 日本語.txt" && f.category == "untracked"));
    assert!(dirty_info
        .working_tree
        .files
        .iter()
        .any(|f| f.path == "renamed_target.txt"
            && f.original_path.as_deref() == Some("rename_me.txt")
            && f.category == "renamed"));

    // Read-only guarantee: inspect again and verify HEAD & working tree count stay identical.
    let before_head = git_exec(&repo, &["rev-parse", "HEAD"]);
    let second_read = inspect_local_repo(Some(&repo));
    let after_head = git_exec(&repo, &["rev-parse", "HEAD"]);
    assert_eq!(before_head, after_head);
    assert_eq!(
        dirty_info.working_tree.total,
        second_read.working_tree.total
    );

    // 4. Detached HEAD and missing upstream branch.
    git_exec(&repo, &["checkout", "-f", "--detach", &first_sha]);
    let detached = inspect_local_repo(Some(&repo));
    assert!(detached.detached_head);
    assert!(detached.active_branch.is_none());
    assert_eq!(detached.tracking_status, "detached_head");

    git_exec(&repo, &["checkout", "-b", "feature/no-upstream"]);
    let no_up = inspect_local_repo(Some(&repo));
    assert_eq!(no_up.active_branch.as_deref(), Some("feature/no-upstream"));
    assert!(no_up.upstream_branch.is_none());
    assert_eq!(no_up.tracking_status, "missing_upstream");

    // 5. Missing dir, non-Git dir, and missing Git executable.
    assert_eq!(
        inspect_local_repo(Some(&ws.0.join("missing_dir"))).status,
        "missing"
    );
    let plain_dir = ws.0.join("plain_dir");
    fs::create_dir_all(&plain_dir).unwrap();
    assert_eq!(inspect_local_repo(Some(&plain_dir)).status, "not_a_repo");
    assert_eq!(
        inspect_local_repo_with_git(
            &repo,
            Path::new("definitely_missing_git_bin"),
            DEFAULT_GIT_TIMEOUT
        )
        .status,
        "git_missing"
    );

    // 6. Compare local commits against present & missing remote SHAs.
    assert_eq!(
        compare_local_commits(&repo, &second_sha, &first_sha),
        Some((1, 0))
    );
    assert_eq!(
        compare_local_commits(
            &repo,
            &second_sha,
            "deadbeefdeadbeefdeadbeefdeadbeefdeadbeef"
        ),
        None
    );
}

#[cfg(windows)]
#[test]
fn git_runner_enforces_subprocess_timeout() {
    let temp = TempWorkspace::new("git_timeout");
    let script = temp.0.join("slow-git.cmd");
    fs::write(&script, "@echo off\r\nping -n 6 127.0.0.1 >nul 2>&1\r\n").unwrap();
    let err = run_git_command(
        &script,
        Some(&temp.0),
        &["status"],
        Duration::from_millis(250),
    )
    .unwrap_err();
    assert_eq!(err.code, ErrorCode::Process);
    assert!(
        err.message.contains("timed out"),
        "expected timeout message, got: {}",
        err.message
    );
}

struct MockServer {
    url: String,
    request_count: Arc<AtomicUsize>,
    fail_mode: Arc<AtomicUsize>, // 0 = ok, 1 = rate_limit (403), 2 = 404, 3 = malformed JSON
    stop: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl MockServer {
    fn start(remote_sha: String) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let addr = listener.local_addr().unwrap();
        let request_count = Arc::new(AtomicUsize::new(0));
        let fail_mode = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));

        let rc = request_count.clone();
        let fm = fail_mode.clone();
        let st = stop.clone();

        let handle = thread::spawn(move || {
            while !st.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                        let mut buf = [0u8; 4096];
                        let n = stream.read(&mut buf).unwrap_or(0);
                        let req = String::from_utf8_lossy(&buf[..n]);
                        let path = req
                            .lines()
                            .next()
                            .and_then(|l| l.split_whitespace().nth(1))
                            .unwrap_or("/");
                        rc.fetch_add(1, Ordering::Relaxed);

                        let mode = fm.load(Ordering::Relaxed);
                        let (status, extra_headers, body) = if mode == 1 {
                            (
                                "403 Forbidden",
                                "X-RateLimit-Limit: 60\r\nX-RateLimit-Remaining: 0\r\nX-RateLimit-Reset: 1999999999\r\n",
                                r#"{"message":"API rate limit exceeded"}"#.to_string(),
                            )
                        } else if mode == 2 {
                            (
                                "404 Not Found",
                                "X-RateLimit-Limit: 60\r\nX-RateLimit-Remaining: 50\r\n",
                                r#"{"message":"Not Found"}"#.to_string(),
                            )
                        } else if mode == 3 {
                            (
                                "200 OK",
                                "X-RateLimit-Limit: 60\r\nX-RateLimit-Remaining: 50\r\n",
                                "{broken-json".to_string(),
                            )
                        } else if path.contains("/branches") {
                            (
                                "200 OK",
                                "X-RateLimit-Limit: 60\r\nX-RateLimit-Remaining: 58\r\n",
                                serde_json::json!([
                                    { "name": "main", "commit": { "sha": remote_sha } },
                                    { "name": "feature/ui-gpui-migration", "commit": { "sha": "1111111111111111111111111111111111111111" } }
                                ])
                                .to_string(),
                            )
                        } else if path.contains("/tags") {
                            (
                                "200 OK",
                                "X-RateLimit-Limit: 60\r\nX-RateLimit-Remaining: 57\r\n",
                                serde_json::json!([
                                    { "name": "v0.8.0-alpha", "commit": { "sha": remote_sha } }
                                ])
                                .to_string(),
                            )
                        } else if path.contains("/actions/runs") {
                            (
                                "200 OK",
                                "X-RateLimit-Limit: 60\r\nX-RateLimit-Remaining: 56\r\n",
                                serde_json::json!({
                                    "workflow_runs": [{
                                        "id": 101,
                                        "name": "CI",
                                        "display_title": "Verify build",
                                        "status": "completed",
                                        "conclusion": "success",
                                        "head_branch": "main",
                                        "head_sha": remote_sha,
                                        "event": "push",
                                        "created_at": "2026-12-01T10:00:00Z",
                                        "updated_at": "2026-12-01T10:05:00Z",
                                        "html_url": "https://github.com/Adeun-Ilemobola/Pinora_Templat/actions/runs/101"
                                    }]
                                })
                                .to_string(),
                            )
                        } else if path.contains("/releases") {
                            (
                                "200 OK",
                                "X-RateLimit-Limit: 60\r\nX-RateLimit-Remaining: 55\r\n",
                                serde_json::json!([{
                                    "id": 202,
                                    "tag_name": "v0.8.0-alpha",
                                    "name": "0.8.0 Alpha",
                                    "draft": false,
                                    "prerelease": true,
                                    "published_at": "2026-12-01T12:00:00Z",
                                    "body": "Alpha release notes",
                                    "html_url": "https://github.com/Adeun-Ilemobola/Pinora_Templat/releases/tag/v0.8.0-alpha"
                                }])
                                .to_string(),
                            )
                        } else if path.contains("/issues") {
                            (
                                "200 OK",
                                "X-RateLimit-Limit: 60\r\nX-RateLimit-Remaining: 54\r\n",
                                serde_json::json!([
                                    {
                                        "number": 12,
                                        "title": "Add sensor module",
                                        "state": "open",
                                        "user": { "login": "adeun" },
                                        "labels": [{ "name": "enhancement" }],
                                        "created_at": "2026-12-01T00:00:00Z",
                                        "updated_at": "2026-12-02T00:00:00Z",
                                        "comments": 2,
                                        "html_url": "https://github.com/Adeun-Ilemobola/Pinora_Templat/issues/12"
                                    },
                                    {
                                        "number": 15,
                                        "title": "GPUI dashboard polish",
                                        "state": "open",
                                        "draft": true,
                                        "pull_request": { "url": "https://api.github.com/..." },
                                        "user": { "login": "adeun" },
                                        "labels": [{ "name": "ui" }],
                                        "created_at": "2026-12-03T00:00:00Z",
                                        "updated_at": "2026-12-04T00:00:00Z",
                                        "comments": 1,
                                        "html_url": "https://github.com/Adeun-Ilemobola/Pinora_Templat/pull/15"
                                    }
                                ])
                                .to_string(),
                            )
                        } else if path.contains("/commits/") {
                            (
                                "200 OK",
                                "X-RateLimit-Limit: 60\r\nX-RateLimit-Remaining: 53\r\n",
                                serde_json::json!({
                                    "sha": remote_sha,
                                    "html_url": format!("https://github.com/Adeun-Ilemobola/Pinora_Templat/commit/{remote_sha}"),
                                    "commit": {
                                        "message": "feat: mock commit\n\nBody details",
                                        "author": { "name": "Adeun", "date": "2026-12-01T00:00:00Z" }
                                    },
                                    "parents": [],
                                    "stats": { "additions": 10, "deletions": 2 },
                                    "files": [{ "filename": "README.md", "status": "modified", "additions": 10, "deletions": 2 }]
                                })
                                .to_string(),
                            )
                        } else if path.contains("/commits") {
                            (
                                "200 OK",
                                "Link: <http://127.0.0.1/next>; rel=\"next\"\r\nX-RateLimit-Limit: 60\r\nX-RateLimit-Remaining: 52\r\n",
                                serde_json::json!([{
                                    "sha": remote_sha,
                                    "html_url": format!("https://github.com/Adeun-Ilemobola/Pinora_Templat/commit/{remote_sha}"),
                                    "commit": {
                                        "message": "feat: mock commit",
                                        "author": { "name": "Adeun", "date": "2026-12-01T00:00:00Z" }
                                    },
                                    "parents": []
                                }])
                                .to_string(),
                            )
                        } else {
                            (
                                "200 OK",
                                "X-RateLimit-Limit: 60\r\nX-RateLimit-Remaining: 59\r\n",
                                serde_json::json!({
                                    "description": "Pinora mock template repo",
                                    "default_branch": "main",
                                    "visibility": "public",
                                    "archived": false,
                                    "pushed_at": "2026-12-05T12:00:00Z",
                                    "open_issues_count": 2,
                                    "html_url": "https://github.com/Adeun-Ilemobola/Pinora_Templat"
                                })
                                .to_string(),
                            )
                        };

                        let resp = format!(
                            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\n{extra_headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                            body.len()
                        );
                        let _ = stream.write_all(resp.as_bytes());
                        let _ = stream.flush();
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(10));
                    }
                    Err(_) => break,
                }
            }
        });

        Self {
            url: format!("http://127.0.0.1:{}", addr.port()),
            request_count,
            fail_mode,
            stop,
            handle: Some(handle),
        }
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

#[test]
fn github_client_and_repository_manager_cover_caching_stale_rate_limit_sync_and_url_security() {
    let ws = TempWorkspace::new("pinora-repo-mgr");
    let local_repo = ws.0.join("local_template");
    let local_sha = init_sample_repo(&local_repo);
    let store = ws.store();

    // Start mock server returning matching SHA first.
    let mock = MockServer::start(local_sha.clone());
    let gh = GitHubClient::new(&mock.url, Duration::from_secs(3), false).unwrap();
    let mgr = RepositoryManager::new(gh, Duration::from_secs(60), Duration::from_secs(60), false);

    // 1. Persist local repo path and verify snapshot synchronization + caching.
    let saved = mgr
        .save_repository_path(&store, "pinora_template", display_path(&local_repo))
        .unwrap();
    assert_eq!(saved.local_path_source, "configured");
    assert_eq!(saved.local.status, "ready");
    assert_eq!(saved.remote.status, "not_loaded");

    let refreshed = mgr
        .refresh_repository(&store, "pinora_template", true, false)
        .unwrap();
    assert_eq!(refreshed.remote.status, "ok");
    assert_eq!(refreshed.remote.default_branch.as_deref(), Some("main"));
    assert_eq!(refreshed.sync.state, "synced");
    assert_eq!(refreshed.sync.ahead, Some(0));
    assert_eq!(refreshed.sync.behind, Some(0));

    // Cached call must NOT make additional HTTP requests.
    let count_after_first = mock.request_count.load(Ordering::Relaxed);
    let cached = mgr
        .refresh_repository(&store, "pinora_template", true, false)
        .unwrap();
    assert_eq!(
        mock.request_count.load(Ordering::Relaxed),
        count_after_first
    );
    assert!(!cached.remote.stale);

    // 2. Lazy endpoints: history, commit detail, actions, releases, collaboration.
    let hist = mgr
        .load_history(&store, "pinora_template", "remote", Some("main"), 1, 10)
        .unwrap();
    assert_eq!(hist.items.len(), 1);
    assert!(hist.has_more);

    let cdet = mgr
        .load_commit_detail(&store, "pinora_template", "remote", &local_sha, true)
        .unwrap();
    assert_eq!(cdet.files_changed, 1);
    assert_eq!(cdet.insertions, 10);

    let actions = mgr.load_actions("pinora_template", 1, false).unwrap();
    assert_eq!(actions.status, "ok");
    assert_eq!(actions.items.len(), 1);
    assert_eq!(actions.items[0].conclusion.as_deref(), Some("success"));

    let releases = mgr
        .load_releases(&store, "pinora_template", 1, false)
        .unwrap();
    assert_eq!(releases.releases.len(), 1);
    assert!(releases.releases[0].prerelease);
    assert_eq!(releases.manifest_version.as_deref(), Some("0.9.0-test"));
    assert_eq!(releases.local_tags.len(), 1);

    let collab = mgr.load_collaboration("pinora_template", 1, false).unwrap();
    assert_eq!(collab.issues.len(), 1);
    assert_eq!(collab.pull_requests.len(), 1);
    assert_eq!(collab.issues[0].number, 12);
    assert_eq!(collab.pull_requests[0].number, 15);

    // 3. Rate limit on forced refresh preserves stale cached remote data while keeping local Git ready.
    mock.fail_mode.store(1, Ordering::Relaxed);
    let stale_snap = mgr
        .refresh_repository(&store, "pinora_template", true, true)
        .unwrap();
    assert_eq!(stale_snap.local.status, "ready");
    assert!(stale_snap.remote.stale);
    assert!(stale_snap
        .remote
        .error
        .as_deref()
        .unwrap_or("")
        .contains("rate limit"));

    // 4. Fresh manager against 404 and malformed JSON handles errors gracefully.
    mock.fail_mode.store(2, Ordering::Relaxed);
    let gh_404 = GitHubClient::new(&mock.url, Duration::from_secs(3), false).unwrap();
    assert_eq!(
        gh_404
            .fetch_repo_overview(
                "Adeun-Ilemobola",
                "Pinora_Templat",
                "https://github.com/Adeun-Ilemobola/Pinora_Templat"
            )
            .status,
        "not_found"
    );

    mock.fail_mode.store(3, Ordering::Relaxed);
    let gh_bad = GitHubClient::new(&mock.url, Duration::from_secs(3), false).unwrap();
    assert_eq!(
        gh_bad
            .fetch_repo_overview(
                "Adeun-Ilemobola",
                "Pinora_Templat",
                "https://github.com/Adeun-Ilemobola/Pinora_Templat"
            )
            .status,
        "error"
    );

    // 5. Unfetched remote SHA reports `remote_commit_not_in_local_db` with exact ahead/behind None.
    let mock_unfetched = MockServer::start("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into());
    let gh_unf = GitHubClient::new(&mock_unfetched.url, Duration::from_secs(3), false).unwrap();
    let mgr_unf = RepositoryManager::new(
        gh_unf,
        Duration::from_secs(60),
        Duration::from_secs(60),
        false,
    );
    let unfetched_snap = mgr_unf
        .refresh_repository(&store, "pinora_template", true, true)
        .unwrap();
    assert_eq!(unfetched_snap.sync.state, "remote_commit_not_in_local_db");
    assert_eq!(unfetched_snap.sync.ahead, None);
    assert_eq!(unfetched_snap.sync.behind, None);

    // 6. URL allowlist security check.
    assert!(validate_github_url("https://github.com/Adeun-Ilemobola/Pinora_Templat").is_ok());
    assert!(
        validate_github_url("https://github.com/Adeun-Ilemobola/pinora_studio/commit/abcdef1")
            .is_ok()
    );
    assert!(validate_github_url("http://github.com/Adeun-Ilemobola/pinora_studio").is_err());
    assert!(validate_github_url("https://evil.example.com/Adeun-Ilemobola/pinora_studio").is_err());
    assert!(validate_github_url("file:///C:/Windows/System32/cmd.exe").is_err());
    assert!(
        validate_github_url("https://github.com/Adeun-Ilemobola/pinora_studio;calc.exe").is_err()
    );

    // 7. Clearing local repository path returns to remote-only cleanly.
    let cleared = mgr
        .save_repository_path(&store, "pinora_template", String::new())
        .unwrap();
    assert!(cleared.configured_local_path.is_none());
    assert_eq!(cleared.local.status, "not_configured");
}

#[test]
#[ignore = "live read-only check against local sibling checkouts and public GitHub API; run with --ignored --nocapture"]
fn live_readonly_ecosystem_verification() {
    use std::time::Instant;

    let ws = TempWorkspace::new("live_readonly");
    let store = ws.store();
    let mgr = RepositoryManager::default();

    let t0 = Instant::now();
    let local_snaps = mgr.list_repositories(&store, false, false).unwrap();
    let local_ms = t0.elapsed().as_millis();
    println!("LOCAL_ONLY_MS={local_ms}");
    assert_eq!(local_snaps.len(), 3);
    for s in &local_snaps {
        println!(
            "LOCAL id={} source={} path={:?} status={} branch={:?} head={:?} clean={} dirty_total={} manifest={:?}({:?})",
            s.id,
            s.local_path_source,
            s.resolved_local_path,
            s.local.status,
            s.local.active_branch,
            s.local.head_commit.as_ref().map(|c| c.short_sha.as_str()),
            s.local.working_tree.clean,
            s.local.working_tree.total,
            s.local.manifest_version,
            s.local.manifest_source
        );
    }

    let t1 = Instant::now();
    let remote_snaps = mgr.list_repositories(&store, true, true).unwrap();
    let remote_ms = t1.elapsed().as_millis();
    println!("INITIAL_REMOTE_MS={remote_ms}");
    let mut initial_observed = Vec::new();
    for s in &remote_snaps {
        initial_observed.push((s.id.clone(), s.remote.observed_at));
        println!(
            "REMOTE id={} remote_status={} default_branch={:?} branches={} tags={} sync={} ahead={:?} behind={:?} rate_limit={:?} detail={}",
            s.id,
            s.remote.status,
            s.remote.default_branch,
            s.remote.branches.len(),
            s.remote.tags.len(),
            s.sync.state,
            s.sync.ahead,
            s.sync.behind,
            s.remote.rate_limit.as_ref().map(|r| (r.remaining, r.limit, r.authenticated)),
            s.sync.detail
        );
    }

    let t2 = Instant::now();
    let cached_snaps = mgr.list_repositories(&store, true, false).unwrap();
    let cached_ms = t2.elapsed().as_millis();
    println!("CACHED_LOAD_MS={cached_ms}");
    for (s, (id, obs)) in cached_snaps.iter().zip(initial_observed.iter()) {
        assert_eq!(&s.id, id);
        if s.remote.status == "ok" {
            assert_eq!(
                s.remote.observed_at, *obs,
                "expected cached remote timestamp for {id} with zero extra HTTP requests"
            );
        }
    }

    // Exercise lazy detail endpoints on pinora_studio only (polite to public rate limit).
    let t_hist = Instant::now();
    let hist = mgr
        .load_history(&store, "pinora_studio", "local", None, 1, 10)
        .unwrap();
    println!(
        "LAZY_LOCAL_HISTORY_MS={} items={} has_more={}",
        t_hist.elapsed().as_millis(),
        hist.items.len(),
        hist.has_more
    );
    if let Some(first) = hist.items.first() {
        let t_det = Instant::now();
        let det = mgr
            .load_commit_detail(&store, "pinora_studio", "local", &first.sha, false)
            .unwrap();
        println!(
            "LAZY_COMMIT_DETAIL_MS={} sha={} files={}",
            t_det.elapsed().as_millis(),
            det.short_sha,
            det.files_changed
        );
    }

    let t_act = Instant::now();
    let acts = mgr.load_actions("pinora_studio", 1, false).unwrap();
    println!(
        "LAZY_ACTIONS_MS={} status={} items={}",
        t_act.elapsed().as_millis(),
        acts.status,
        acts.items.len()
    );

    let t_rel = Instant::now();
    let rels = mgr
        .load_releases(&store, "pinora_studio", 1, false)
        .unwrap();
    println!(
        "LAZY_RELEASES_MS={} status={} releases={} remote_tags={} local_tags={} manifest={:?}",
        t_rel.elapsed().as_millis(),
        rels.status,
        rels.releases.len(),
        rels.remote_tags.len(),
        rels.local_tags.len(),
        rels.manifest_version
    );

    let t_col = Instant::now();
    let collab = mgr.load_collaboration("pinora_studio", 1, false).unwrap();
    println!(
        "LAZY_COLLAB_MS={} status={} issues={} prs={}",
        t_col.elapsed().as_millis(),
        collab.status,
        collab.issues.len(),
        collab.pull_requests.len()
    );
}
