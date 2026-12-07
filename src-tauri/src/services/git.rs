use crate::{
    config::display_path,
    error::{StudioError, StudioResult},
    repo_models::{
        BranchInfo, CommitDetail, CommitFileChange, CommitHistoryPage, CommitSummary,
        FileChangeEntry, LocalRepoInfo, RemoteUrlInfo, TagInfo, WorkingTreeSummary,
    },
    services::tools,
};
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Stdio,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub const DEFAULT_GIT_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_GIT_OUTPUT_BYTES: usize = 2 * 1024 * 1024;
const MAX_WORKTREE_FILES: usize = 300;
const MAX_COMMIT_DETAIL_FILES: usize = 200;

#[derive(Debug)]
pub struct GitOutput {
    pub exit_code: i32,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn is_valid_sha(sha: &str) -> bool {
    (7..=40).contains(&sha.len()) && sha.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn is_valid_ref_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && !name.starts_with('-')
        && !name.contains("..")
        && !name.chars().any(|c| {
            c.is_control()
                || c.is_whitespace()
                || matches!(c, '~' | '^' | ':' | '?' | '*' | '[' | '\\')
        })
}

fn read_bounded(mut reader: impl Read, limit: usize) -> Vec<u8> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 8192];
    let mut total = 0usize;
    loop {
        match reader.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if total < limit {
                    let keep = (limit - total).min(n);
                    buf.extend_from_slice(&chunk[..keep]);
                }
                total = total.saturating_add(n);
            }
        }
    }
    buf
}

/// Runs a read-only Git command with prompt suppression, `--no-optional-locks`,
/// bounded output capture, and a hard timeout. Never invokes a shell.
pub fn run_git_command(
    git_exe: &Path,
    cwd: Option<&Path>,
    args: &[&str],
    timeout: Duration,
) -> StudioResult<GitOutput> {
    let mut cmd = tools::command(git_exe);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    cmd.arg("--no-optional-locks")
        .arg("-c")
        .arg("core.quotepath=false")
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ASKPASS", "")
        .env("GCM_INTERACTIVE", "never")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            StudioError::missing_executable("Git executable was not found on PATH").with_detail(e)
        } else {
            StudioError::process(format!("Failed to launch Git: {e}")).with_detail(e)
        }
    })?;

    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();
    let out_thread = std::thread::spawn(move || {
        stdout_pipe
            .map(|r| read_bounded(r, MAX_GIT_OUTPUT_BYTES))
            .unwrap_or_default()
    });
    let err_thread = std::thread::spawn(move || {
        stderr_pipe
            .map(|r| read_bounded(r, 256 * 1024))
            .unwrap_or_default()
    });

    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = out_thread.join();
                    let _ = err_thread.join();
                    return Err(StudioError::process(format!(
                        "Git command timed out after {}s",
                        timeout.as_secs()
                    )));
                }
                std::thread::sleep(Duration::from_millis(15));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = out_thread.join();
                let _ = err_thread.join();
                return Err(
                    StudioError::process(format!("Failed waiting for Git: {e}")).with_detail(e)
                );
            }
        }
    };

    let stdout = out_thread.join().unwrap_or_default();
    let stderr_bytes = err_thread.join().unwrap_or_default();
    let stderr = String::from_utf8_lossy(&stderr_bytes).trim().to_string();

    Ok(GitOutput {
        exit_code: status.code().unwrap_or(-1),
        stdout,
        stderr,
    })
}

pub fn find_git_executable() -> Option<PathBuf> {
    tools::find_program("git")
}

fn empty_local_info(status: &str, git_available: bool, error: Option<String>) -> LocalRepoInfo {
    LocalRepoInfo {
        status: status.into(),
        git_available,
        git_version: None,
        root: None,
        active_branch: None,
        detached_head: false,
        head_commit: None,
        upstream_branch: None,
        tracking_ahead: None,
        tracking_behind: None,
        tracking_status: "unknown".into(),
        remotes: vec![],
        local_branches: vec![],
        remote_tracking_branches: vec![],
        tags: vec![],
        working_tree: WorkingTreeSummary {
            clean: true,
            ..WorkingTreeSummary::default()
        },
        manifest_version: None,
        manifest_source: None,
        observed_at: now_ms(),
        error,
    }
}

pub fn inspect_local_repo(path: Option<&Path>) -> LocalRepoInfo {
    let Some(path) = path else {
        let git_available = find_git_executable().is_some();
        return empty_local_info("not_configured", git_available, None);
    };
    let Some(git_exe) = find_git_executable() else {
        return empty_local_info(
            "git_missing",
            false,
            Some("Git is not available on PATH. Install Git to inspect local repositories.".into()),
        );
    };
    inspect_local_repo_with_git(path, &git_exe, DEFAULT_GIT_TIMEOUT)
}

pub fn inspect_local_repo_with_git(
    path: &Path,
    git_exe: &Path,
    timeout: Duration,
) -> LocalRepoInfo {
    if !path.is_dir() {
        return empty_local_info(
            "missing",
            true,
            Some(format!("Local path does not exist: {}", display_path(path))),
        );
    }

    let git_version = run_git_command(git_exe, None, &["--version"], timeout)
        .ok()
        .filter(|o| o.exit_code == 0)
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    if git_version.is_none() {
        return empty_local_info(
            "git_missing",
            false,
            Some("Configured Git executable could not run `--version`.".into()),
        );
    }

    let top_out = match run_git_command(
        git_exe,
        Some(path),
        &["rev-parse", "--show-toplevel"],
        timeout,
    ) {
        Ok(o) if o.exit_code == 0 => o,
        Ok(o) => {
            let mut info = empty_local_info(
                "not_a_repo",
                true,
                Some(if o.stderr.is_empty() {
                    "Directory is not inside a Git repository.".into()
                } else {
                    o.stderr
                }),
            );
            info.git_version = git_version;
            return info;
        }
        Err(e) => {
            let mut info = empty_local_info("error", true, Some(e.to_string()));
            info.git_version = git_version;
            return info;
        }
    };

    let raw_root = String::from_utf8_lossy(&top_out.stdout).trim().to_string();
    let canonical_root = fs::canonicalize(&raw_root).unwrap_or_else(|_| PathBuf::from(&raw_root));
    let root_display = display_path(&canonical_root);

    let status_out = match run_git_command(
        git_exe,
        Some(&canonical_root),
        &["status", "--porcelain=v2", "--branch", "-z"],
        timeout,
    ) {
        Ok(o) if o.exit_code == 0 => o,
        Ok(o) => {
            let mut info = empty_local_info(
                "error",
                true,
                Some(format!("Git status failed: {}", o.stderr)),
            );
            info.git_version = git_version;
            info.root = Some(root_display);
            return info;
        }
        Err(e) => {
            let mut info = empty_local_info("error", true, Some(e.to_string()));
            info.git_version = git_version;
            info.root = Some(root_display);
            return info;
        }
    };

    let parsed_status = parse_porcelain_v2_z(&status_out.stdout);

    let remotes = run_git_command(git_exe, Some(&canonical_root), &["remote", "-v"], timeout)
        .ok()
        .filter(|o| o.exit_code == 0)
        .map(|o| parse_remotes(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default();

    let head_commit = run_git_command(
        git_exe,
        Some(&canonical_root),
        &[
            "log",
            "-n",
            "1",
            "--format=%H%x1f%h%x1f%an%x1f%aI%x1f%s%x1f%P",
        ],
        timeout,
    )
    .ok()
    .filter(|o| o.exit_code == 0)
    .and_then(|o| parse_single_commit_line(&String::from_utf8_lossy(&o.stdout)));

    let refs_format =
        "%(refname)%x1f%(refname:short)%x1f%(objectname)%x1f%(objectname:short)%x1f%(upstream:short)%x1f%(upstream:track)%x1f%(HEAD)%x1f%(committerdate:iso-strict)%x1f%(subject)";
    let (local_branches, remote_tracking_branches, tags) = run_git_command(
        git_exe,
        Some(&canonical_root),
        &[
            "for-each-ref",
            "--sort=-committerdate",
            &format!("--format={refs_format}"),
        ],
        timeout,
    )
    .ok()
    .filter(|o| o.exit_code == 0)
    .map(|o| parse_refs(&String::from_utf8_lossy(&o.stdout)))
    .unwrap_or_default();

    let (manifest_version, manifest_source) = read_manifest_version(&canonical_root);

    let tracking_status = if parsed_status.detached_head {
        "detached_head".into()
    } else if parsed_status.upstream_branch.is_none() {
        "missing_upstream".into()
    } else {
        match (parsed_status.ahead, parsed_status.behind) {
            (Some(0), Some(0)) => "up_to_date".into(),
            (Some(a), Some(0)) if a > 0 => "ahead".into(),
            (Some(0), Some(b)) if b > 0 => "behind".into(),
            (Some(a), Some(b)) if a > 0 && b > 0 => "diverged".into(),
            _ => "gone".into(),
        }
    };

    LocalRepoInfo {
        status: "ready".into(),
        git_available: true,
        git_version,
        root: Some(root_display),
        active_branch: parsed_status.active_branch,
        detached_head: parsed_status.detached_head,
        head_commit,
        upstream_branch: parsed_status.upstream_branch,
        tracking_ahead: parsed_status.ahead,
        tracking_behind: parsed_status.behind,
        tracking_status,
        remotes,
        local_branches,
        remote_tracking_branches,
        tags,
        working_tree: parsed_status.working_tree,
        manifest_version,
        manifest_source,
        observed_at: now_ms(),
        error: None,
    }
}

/// Pure read-only local object-database comparison between `local_sha` and a
/// freshly observed `remote_sha`. Returns `None` if `remote_sha` is not in the
/// local object database (never fetches!).
pub fn compare_local_commits(root: &Path, local_sha: &str, remote_sha: &str) -> Option<(u32, u32)> {
    if !is_valid_sha(local_sha) || !is_valid_sha(remote_sha) {
        return None;
    }
    if local_sha.eq_ignore_ascii_case(remote_sha) {
        return Some((0, 0));
    }
    let git_exe = find_git_executable()?;
    let commit_spec = format!("{remote_sha}^{{commit}}");
    let exists = run_git_command(
        &git_exe,
        Some(root),
        &["cat-file", "-e", &commit_spec],
        DEFAULT_GIT_TIMEOUT,
    )
    .ok()
    .is_some_and(|o| o.exit_code == 0);
    if !exists {
        return None;
    }

    let range = format!("{local_sha}...{remote_sha}");
    let out = run_git_command(
        &git_exe,
        Some(root),
        &["rev-list", "--left-right", "--count", &range],
        DEFAULT_GIT_TIMEOUT,
    )
    .ok()?;
    if out.exit_code != 0 {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut parts = text.split_whitespace();
    let ahead = parts.next()?.parse::<u32>().ok()?;
    let behind = parts.next()?.parse::<u32>().ok()?;
    Some((ahead, behind))
}

pub fn inspect_local_history(
    repo_id: &str,
    root: &Path,
    branch: Option<&str>,
    page: u32,
    per_page: u32,
    remote_url: &str,
) -> StudioResult<CommitHistoryPage> {
    let git_exe = find_git_executable()
        .ok_or_else(|| StudioError::missing_executable("Git executable was not found on PATH"))?;
    inspect_local_history_with_git(
        repo_id,
        root,
        &git_exe,
        branch,
        page,
        per_page,
        remote_url,
        DEFAULT_GIT_TIMEOUT,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn inspect_local_history_with_git(
    repo_id: &str,
    root: &Path,
    git_exe: &Path,
    branch: Option<&str>,
    page: u32,
    per_page: u32,
    remote_url: &str,
    timeout: Duration,
) -> StudioResult<CommitHistoryPage> {
    let page = page.max(1);
    let per_page = per_page.clamp(1, 50);
    let skip = (page - 1) * per_page;
    let fetch_count = per_page + 1;

    if let Some(b) = branch {
        if !is_valid_ref_name(b) {
            return Err(StudioError::invalid_argument(
                "Invalid Git branch reference",
            ));
        }
    }

    let skip_arg = format!("--skip={skip}");
    let count_arg = format!("-n{fetch_count}");
    let mut args = vec![
        "log",
        &skip_arg,
        &count_arg,
        "--format=%x1e%H%x1f%h%x1f%an%x1f%aI%x1f%s%x1f%P%x1f%D",
        "--shortstat",
    ];
    if let Some(b) = branch {
        args.push(b);
    }

    let out = run_git_command(git_exe, Some(root), &args, timeout)?;
    if out.exit_code != 0 {
        if out.stderr.contains("does not have any commits yet") {
            return Ok(CommitHistoryPage {
                repo_id: repo_id.into(),
                source: "local".into(),
                branch: branch.map(str::to_string),
                items: vec![],
                page,
                per_page,
                has_more: false,
                notice: Some("Repository has no commits yet.".into()),
            });
        }
        return Err(StudioError::process(format!(
            "Unable to load local commit history: {}",
            out.stderr
        )));
    }

    let mut items = parse_history_output(&String::from_utf8_lossy(&out.stdout));
    let has_more = items.len() > per_page as usize;
    items.truncate(per_page as usize);

    // Check which commits are reachable from cached remote-tracking refs so the UI
    // never falsely claims unpushed local commits exist on GitHub.
    let mut remote_known = std::collections::HashSet::new();
    if let Ok(rem_out) = run_git_command(
        git_exe,
        Some(root),
        &["rev-list", "--remotes", "-n", "400"],
        timeout,
    ) {
        if rem_out.exit_code == 0 {
            for line in String::from_utf8_lossy(&rem_out.stdout).lines() {
                let sha = line.trim();
                if is_valid_sha(sha) {
                    remote_known.insert(sha.to_string());
                }
            }
        }
    }

    for item in &mut items {
        let on_remote = remote_known.contains(&item.sha);
        item.remote_present = Some(on_remote);
        item.html_url = if on_remote && !remote_url.is_empty() {
            Some(format!("{remote_url}/commit/{}", item.sha))
        } else {
            None
        };
    }

    Ok(CommitHistoryPage {
        repo_id: repo_id.into(),
        source: "local".into(),
        branch: branch.map(str::to_string),
        items,
        page,
        per_page,
        has_more,
        notice: None,
    })
}

pub fn inspect_local_commit_detail(
    root: &Path,
    sha: &str,
    remote_url: &str,
    remote_present: bool,
) -> StudioResult<CommitDetail> {
    if !is_valid_sha(sha) {
        return Err(StudioError::invalid_argument("Invalid commit SHA"));
    }
    let git_exe = find_git_executable()
        .ok_or_else(|| StudioError::missing_executable("Git executable was not found on PATH"))?;

    let meta_out = run_git_command(
        &git_exe,
        Some(root),
        &[
            "show",
            "--no-patch",
            "--format=%H%x1f%h%x1f%an%x1f%aI%x1f%s%x1f%P%x1f%b",
            sha,
        ],
        DEFAULT_GIT_TIMEOUT,
    )?;
    if meta_out.exit_code != 0 {
        return Err(StudioError::not_found(format!(
            "Commit {sha} not found locally: {}",
            meta_out.stderr
        )));
    }

    let raw_meta = String::from_utf8_lossy(&meta_out.stdout);
    let fields: Vec<&str> = raw_meta.split('\x1f').collect();
    if fields.len() < 7 {
        return Err(StudioError::process("Malformed Git commit metadata output"));
    }
    let full_sha = fields[0].trim().to_string();
    let short_sha = fields[1].trim().to_string();
    let author = fields[2].trim().to_string();
    let date = fields[3].trim().to_string();
    let subject = fields[4].trim().to_string();
    let parents = fields[5]
        .split_whitespace()
        .map(str::to_string)
        .collect::<Vec<_>>();
    let body = fields[6].trim().to_string();

    let status_out = run_git_command(
        &git_exe,
        Some(root),
        &[
            "diff-tree",
            "--root",
            "--no-commit-id",
            "-r",
            "-M",
            "--name-status",
            &full_sha,
        ],
        DEFAULT_GIT_TIMEOUT,
    )?;
    let numstat_out = run_git_command(
        &git_exe,
        Some(root),
        &[
            "diff-tree",
            "--root",
            "--no-commit-id",
            "-r",
            "-M",
            "--numstat",
            &full_sha,
        ],
        DEFAULT_GIT_TIMEOUT,
    )?;

    let mut stats_by_path: BTreeMap<String, (Option<u32>, Option<u32>)> = BTreeMap::new();
    let mut total_ins: u32 = 0;
    let mut total_del: u32 = 0;
    if numstat_out.exit_code == 0 {
        for line in String::from_utf8_lossy(&numstat_out.stdout).lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 3 {
                let ins = parts[0].parse::<u32>().ok();
                let del = parts[1].parse::<u32>().ok();
                total_ins = total_ins.saturating_add(ins.unwrap_or(0));
                total_del = total_del.saturating_add(del.unwrap_or(0));
                let file_path = parts.last().copied().unwrap_or_default().to_string();
                stats_by_path.insert(file_path, (ins, del));
            }
        }
    }

    let mut files = Vec::new();
    let mut total_files: u32 = 0;
    if status_out.exit_code == 0 {
        for line in String::from_utf8_lossy(&status_out.stdout).lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() < 2 {
                continue;
            }
            total_files = total_files.saturating_add(1);
            if files.len() >= MAX_COMMIT_DETAIL_FILES {
                continue;
            }
            let code = parts[0];
            let status_label = match code.chars().next() {
                Some('A') => "added",
                Some('D') => "deleted",
                Some('R') => "renamed",
                Some('C') => "copied",
                _ => "modified",
            };
            let (previous_path, file_path) = if parts.len() >= 3 {
                (Some(parts[1].to_string()), parts[2].to_string())
            } else {
                (None, parts[1].to_string())
            };
            let (additions, deletions) = stats_by_path
                .get(&file_path)
                .copied()
                .unwrap_or((None, None));
            files.push(CommitFileChange {
                path: file_path,
                previous_path,
                status: status_label.into(),
                additions,
                deletions,
            });
        }
    }

    Ok(CommitDetail {
        sha: full_sha.clone(),
        short_sha,
        author,
        date,
        subject,
        body,
        parents,
        files_changed: total_files,
        insertions: total_ins,
        deletions: total_del,
        files_truncated: (total_files as usize) > MAX_COMMIT_DETAIL_FILES,
        files,
        html_url: if remote_present && !remote_url.is_empty() {
            Some(format!("{remote_url}/commit/{full_sha}"))
        } else {
            None
        },
    })
}

struct ParsedStatus {
    active_branch: Option<String>,
    detached_head: bool,
    upstream_branch: Option<String>,
    ahead: Option<u32>,
    behind: Option<u32>,
    working_tree: WorkingTreeSummary,
}

fn parse_porcelain_v2_z(bytes: &[u8]) -> ParsedStatus {
    let mut active_branch = None;
    let mut detached_head = false;
    let mut upstream_branch = None;
    let mut ahead = None;
    let mut behind = None;
    let mut wt = WorkingTreeSummary::default();

    let records: Vec<&[u8]> = bytes.split(|&b| b == 0).collect();
    let mut idx = 0usize;

    while idx < records.len() {
        let rec = records[idx];
        idx += 1;
        if rec.is_empty() {
            continue;
        }
        let text = String::from_utf8_lossy(rec);

        if let Some(rest) = text.strip_prefix("# branch.head ") {
            if rest == "(detached)" {
                detached_head = true;
                active_branch = None;
            } else {
                detached_head = false;
                active_branch = Some(rest.to_string());
            }
        } else if let Some(rest) = text.strip_prefix("# branch.upstream ") {
            upstream_branch = Some(rest.to_string());
        } else if let Some(rest) = text.strip_prefix("# branch.ab ") {
            let mut parts = rest.split_whitespace();
            if let Some(a) = parts.next().and_then(|s| s.strip_prefix('+')) {
                ahead = a.parse::<u32>().ok();
            }
            if let Some(b) = parts.next().and_then(|s| s.strip_prefix('-')) {
                behind = b.parse::<u32>().ok();
            }
        } else if let Some(path) = text.strip_prefix("? ") {
            wt.untracked += 1;
            wt.total += 1;
            push_file_entry(
                &mut wt,
                FileChangeEntry {
                    path: path.to_string(),
                    original_path: None,
                    category: "untracked".into(),
                    index_status: "?".into(),
                    worktree_status: "?".into(),
                },
            );
        } else if text.starts_with("1 ") {
            // Format: 1 <XY> <sub> <mH> <mI> <mW> <hH> <hI> <path>
            let parts: Vec<&str> = text.splitn(9, ' ').collect();
            if parts.len() == 9 {
                let xy = parts[1];
                let x = xy.chars().next().unwrap_or('.');
                let y = xy.chars().nth(1).unwrap_or('.');
                let path = parts[8].to_string();
                let category = classify_xy(x, y, &mut wt);
                wt.total += 1;
                push_file_entry(
                    &mut wt,
                    FileChangeEntry {
                        path,
                        original_path: None,
                        category: category.into(),
                        index_status: x.to_string(),
                        worktree_status: y.to_string(),
                    },
                );
            }
        } else if text.starts_with("2 ") {
            // Format: 2 <XY> <sub> <mH> <mI> <mW> <hH> <hI> <X><score> <path>\0<origPath>
            let orig_path = if idx < records.len() {
                let orig = String::from_utf8_lossy(records[idx]).to_string();
                idx += 1;
                Some(orig)
            } else {
                None
            };
            let parts: Vec<&str> = text.splitn(10, ' ').collect();
            if parts.len() == 10 {
                let xy = parts[1];
                let x = xy.chars().next().unwrap_or('.');
                let y = xy.chars().nth(1).unwrap_or('.');
                let path = parts[9].to_string();
                wt.renamed += 1;
                if x != '.' {
                    wt.staged += 1;
                }
                if y != '.' {
                    wt.unstaged += 1;
                }
                wt.total += 1;
                push_file_entry(
                    &mut wt,
                    FileChangeEntry {
                        path,
                        original_path: orig_path,
                        category: "renamed".into(),
                        index_status: x.to_string(),
                        worktree_status: y.to_string(),
                    },
                );
            }
        } else if text.starts_with("u ") {
            // Format: u <XY> <sub> <m1> <m2> <m3> <mW> <h1> <h2> <h3> <path>
            let parts: Vec<&str> = text.splitn(11, ' ').collect();
            if parts.len() == 11 {
                let xy = parts[1];
                let x = xy.chars().next().unwrap_or('U');
                let y = xy.chars().nth(1).unwrap_or('U');
                wt.conflicted += 1;
                wt.total += 1;
                push_file_entry(
                    &mut wt,
                    FileChangeEntry {
                        path: parts[10].to_string(),
                        original_path: None,
                        category: "conflicted".into(),
                        index_status: x.to_string(),
                        worktree_status: y.to_string(),
                    },
                );
            }
        }
    }

    wt.clean = wt.total == 0;
    ParsedStatus {
        active_branch,
        detached_head,
        upstream_branch,
        ahead,
        behind,
        working_tree: wt,
    }
}

fn classify_xy(x: char, y: char, wt: &mut WorkingTreeSummary) -> &'static str {
    let is_staged = x != '.';
    let is_unstaged = y != '.';
    if is_staged {
        wt.staged += 1;
    }
    if is_unstaged {
        wt.unstaged += 1;
    }
    if x == 'D' || y == 'D' {
        wt.deleted += 1;
        return "deleted";
    }
    if is_staged {
        "staged"
    } else {
        "unstaged"
    }
}

fn push_file_entry(wt: &mut WorkingTreeSummary, entry: FileChangeEntry) {
    if wt.files.len() < MAX_WORKTREE_FILES {
        wt.files.push(entry);
    } else {
        wt.truncated = true;
    }
}

fn parse_remotes(raw: &str) -> Vec<RemoteUrlInfo> {
    let mut map: BTreeMap<String, (String, String)> = BTreeMap::new();
    for line in raw.lines() {
        let mut parts = line.split_whitespace();
        let Some(name) = parts.next() else { continue };
        let Some(url) = parts.next() else { continue };
        let kind = parts.next().unwrap_or("");
        let entry = map
            .entry(name.to_string())
            .or_insert_with(|| (String::new(), String::new()));
        if kind.contains("fetch") {
            entry.0 = url.to_string();
        } else if kind.contains("push") {
            entry.1 = url.to_string();
        } else if entry.0.is_empty() {
            entry.0 = url.to_string();
        }
    }
    map.into_iter()
        .map(|(name, (fetch_url, push_url))| RemoteUrlInfo {
            name,
            fetch_url: fetch_url.clone(),
            push_url: if push_url.is_empty() {
                fetch_url
            } else {
                push_url
            },
        })
        .collect()
}

fn parse_single_commit_line(raw: &str) -> Option<CommitSummary> {
    let line = raw.trim();
    if line.is_empty() {
        return None;
    }
    let parts: Vec<&str> = line.split('\x1f').collect();
    if parts.len() < 6 {
        return None;
    }
    Some(CommitSummary {
        sha: parts[0].to_string(),
        short_sha: parts[1].to_string(),
        author: parts[2].to_string(),
        date: parts[3].to_string(),
        subject: parts[4].to_string(),
        parents: parts[5].split_whitespace().map(str::to_string).collect(),
        refs: vec![],
        files_changed: None,
        insertions: None,
        deletions: None,
        remote_present: None,
        html_url: None,
    })
}

fn parse_refs(raw: &str) -> (Vec<BranchInfo>, Vec<BranchInfo>, Vec<TagInfo>) {
    let mut local = Vec::new();
    let mut tracking = Vec::new();
    let mut tags = Vec::new();

    for line in raw.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\x1f').collect();
        if parts.len() < 9 {
            continue;
        }
        let full_ref = parts[0];
        let short_name = parts[1];
        let sha = parts[2].to_string();
        let short_sha = parts[3].to_string();
        let upstream = (!parts[4].is_empty()).then(|| parts[4].to_string());
        let track_raw = parts[5];
        let is_current = parts[6] == "*";
        let date = (!parts[7].is_empty()).then(|| parts[7].to_string());
        let subject = (!parts[8].is_empty()).then(|| parts[8].to_string());

        if full_ref.starts_with("refs/heads/") {
            let (ahead, behind, track_status) = parse_track_token(track_raw, upstream.is_some());
            local.push(BranchInfo {
                name: short_name.to_string(),
                kind: "local".into(),
                sha,
                short_sha,
                is_current,
                is_default: false,
                upstream,
                ahead,
                behind,
                track_status,
                last_commit_date: date,
                last_commit_subject: subject,
                html_url: None,
            });
        } else if full_ref.starts_with("refs/remotes/") {
            if short_name.ends_with("/HEAD") || !short_name.contains('/') {
                continue;
            }
            tracking.push(BranchInfo {
                name: short_name.to_string(),
                kind: "remote_tracking".into(),
                sha,
                short_sha,
                is_current: false,
                is_default: false,
                upstream: None,
                ahead: None,
                behind: None,
                track_status: None,
                last_commit_date: date,
                last_commit_subject: subject,
                html_url: None,
            });
        } else if full_ref.starts_with("refs/tags/") {
            tags.push(TagInfo {
                name: short_name.to_string(),
                sha,
                short_sha,
                source: "local".into(),
                date,
                message: subject,
            });
        }
    }

    (local, tracking, tags)
}

fn parse_track_token(raw: &str, has_upstream: bool) -> (Option<u32>, Option<u32>, Option<String>) {
    if !has_upstream {
        return (None, None, Some("missing_upstream".into()));
    }
    let trimmed = raw.trim().trim_matches(|c| c == '[' || c == ']');
    if trimmed.is_empty() {
        return (Some(0), Some(0), Some("up_to_date".into()));
    }
    if trimmed.contains("gone") {
        return (None, None, Some("gone".into()));
    }
    let mut ahead = 0u32;
    let mut behind = 0u32;
    for part in trimmed.split(',') {
        let p = part.trim();
        if let Some(v) = p.strip_prefix("ahead ") {
            ahead = v.trim().parse().unwrap_or(0);
        } else if let Some(v) = p.strip_prefix("behind ") {
            behind = v.trim().parse().unwrap_or(0);
        }
    }
    let status = match (ahead, behind) {
        (0, 0) => "up_to_date",
        (a, 0) if a > 0 => "ahead",
        (0, b) if b > 0 => "behind",
        _ => "diverged",
    };
    (Some(ahead), Some(behind), Some(status.into()))
}

fn parse_history_output(raw: &str) -> Vec<CommitSummary> {
    let mut items = Vec::new();
    for block in raw.split('\x1e') {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }
        let mut lines = block.lines();
        let Some(header) = lines.next() else { continue };
        let parts: Vec<&str> = header.split('\x1f').collect();
        if parts.len() < 7 {
            continue;
        }
        let refs = parts[6]
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect::<Vec<_>>();

        let mut files_changed = None;
        let mut insertions = None;
        let mut deletions = None;
        for stat_line in lines {
            let trimmed = stat_line.trim();
            if trimmed.contains("file changed") || trimmed.contains("files changed") {
                for segment in trimmed.split(',') {
                    let seg = segment.trim();
                    let count = seg
                        .split_whitespace()
                        .next()
                        .and_then(|n| n.parse::<u32>().ok());
                    if seg.contains("file") {
                        files_changed = count;
                    } else if seg.contains("insertion") {
                        insertions = count;
                    } else if seg.contains("deletion") {
                        deletions = count;
                    }
                }
            }
        }

        items.push(CommitSummary {
            sha: parts[0].to_string(),
            short_sha: parts[1].to_string(),
            author: parts[2].to_string(),
            date: parts[3].to_string(),
            subject: parts[4].to_string(),
            parents: parts[5].split_whitespace().map(str::to_string).collect(),
            refs,
            files_changed,
            insertions,
            deletions,
            remote_present: None,
            html_url: None,
        });
    }
    items
}

fn read_manifest_version(root: &Path) -> (Option<String>, Option<String>) {
    // 1. pinora.toml
    let pinora_toml = root.join("pinora.toml");
    if let Ok(content) = fs::read_to_string(&pinora_toml) {
        if let Some(version) = extract_toml_version(&content) {
            return (Some(version), Some("pinora.toml".into()));
        }
    }
    // 2. package.json
    let pkg_json = root.join("package.json");
    if let Ok(bytes) = fs::read(&pkg_json) {
        if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&bytes) {
            if let Some(v) = val.get("version").and_then(|v| v.as_str()) {
                return (Some(v.to_string()), Some("package.json".into()));
            }
        }
    }
    // 3. Cargo.toml
    let cargo_toml = root.join("Cargo.toml");
    if let Ok(content) = fs::read_to_string(&cargo_toml) {
        if let Some(version) = extract_toml_version(&content) {
            return (Some(version), Some("Cargo.toml".into()));
        }
    }
    (None, None)
}

fn extract_toml_version(content: &str) -> Option<String> {
    let mut in_section = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_section = trimmed == "[project]" || trimmed == "[package]";
            continue;
        }
        if in_section {
            if let Some(rest) = trimmed.strip_prefix("version") {
                let rest = rest.trim_start();
                if let Some(val) = rest.strip_prefix('=') {
                    let clean = val.trim().trim_matches('"').trim_matches('\'');
                    if !clean.is_empty() {
                        return Some(clean.to_string());
                    }
                }
            }
        }
    }
    None
}
