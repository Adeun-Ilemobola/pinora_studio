use crate::{
    cli_models::CliManagementSnapshot,
    config::RuntimeCapabilities,
    error::StudioResult,
    repo_models::RepositorySnapshot,
    services::{
        discovery,
        repositories::RepositoryManager,
        studio::{
            build_info::{embedded_build_metadata, evaluate_version_alignment},
            storage::inspect_storage,
        },
        tools,
    },
    store::Store,
    studio_models::{
        DiagnosticExportPreview, EcosystemHealthItem, StorageMigrationReport, StudioDiagnosticItem,
        StudioInfoSnapshot, StudioReleaseSummary,
    },
    template_models::TemplateWorkspaceSnapshot,
};
use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[allow(clippy::too_many_arguments)]
pub fn build_studio_snapshot(
    store: &Store,
    repositories: &RepositoryManager,
    cached_template: Option<&TemplateWorkspaceSnapshot>,
    cached_cli: Option<&CliManagementSnapshot>,
    capabilities: &RuntimeCapabilities,
    log_dir: Option<&Path>,
    pinora_studio_home_override: bool,
    migration: &StorageMigrationReport,
    include_remote: bool,
    force_remote: bool,
) -> StudioResult<StudioInfoSnapshot> {
    let build = embedded_build_metadata();
    let settings = store.read().map(|s| s.settings).unwrap_or_default();

    let studio_repo =
        repositories.refresh_repository(store, "pinora_studio", include_remote, force_remote)?;
    let versions = evaluate_version_alignment(&build, &studio_repo);

    // Optional release/tag summary strictly via RepositoryManager when remote is enabled.
    let releases = build_release_summary(
        store,
        &studio_repo,
        repositories,
        include_remote,
        force_remote,
    );

    let mut cache_summary = vec![format!(
        "Studio repository: local {} · remote {}",
        studio_repo.local.status, studio_repo.remote.status
    )];
    cache_summary.push(match cached_template {
        Some(t) => format!("Template cache: warm ({} components)", t.components.len()),
        None => "Template cache: not yet inspected".into(),
    });
    cache_summary.push(match cached_cli {
        Some(c) => format!("CLI cache: warm ({})", c.executable.status),
        None => "CLI cache: not yet inspected".into(),
    });

    let storage = inspect_storage(
        store,
        log_dir,
        pinora_studio_home_override,
        migration,
        cache_summary,
    );

    let health = build_ecosystem_health(
        store,
        &settings,
        &studio_repo,
        &versions,
        cached_template,
        cached_cli,
        &storage,
    );

    let mut diagnostics = storage.diagnostics.clone();
    if versions.comparison_status == "version_drift" {
        diagnostics.push(StudioDiagnosticItem {
            id: "studio:version-drift".into(),
            severity: "warning".into(),
            category: "version".into(),
            title: "Version alignment discrepancy".into(),
            detail: versions.comparison_detail.clone(),
        });
    } else if versions.comparison_status == "running_older_build" {
        diagnostics.push(StudioDiagnosticItem {
            id: "studio:older-build".into(),
            severity: "info".into(),
            category: "version".into(),
            title: "Running build commit differs from local checkout HEAD".into(),
            detail: versions.comparison_detail.clone(),
        });
    }
    if build.identifier.contains('_') {
        diagnostics.push(StudioDiagnosticItem {
            id: "studio:identifier-underscore".into(),
            severity: "warning".into(),
            category: "packaging".into(),
            title: "Application identifier contains underscore (MOD-0017)".into(),
            detail: format!(
                "Identifier '{}' blocks Tauri 2 installer bundling.",
                build.identifier
            ),
        });
    }
    for item in &health {
        if matches!(item.status.as_str(), "incompatible" | "blocked") {
            diagnostics.push(StudioDiagnosticItem {
                id: format!("health:{}", item.id),
                severity: "warning".into(),
                category: item.category.clone(),
                title: format!("{}: {}", item.name, item.summary),
                detail: item.detail.clone(),
            });
        }
    }

    Ok(StudioInfoSnapshot {
        inspected_at: now_ms(),
        build,
        versions,
        studio_repo,
        releases,
        health,
        storage,
        diagnostics,
        capabilities: capabilities.clone(),
    })
}

fn build_release_summary(
    store: &Store,
    studio_repo: &RepositorySnapshot,
    repositories: &RepositoryManager,
    include_remote: bool,
    force_remote: bool,
) -> StudioReleaseSummary {
    let remote_default_branch = studio_repo.remote.default_branch.clone();
    let remote_head_sha = studio_repo
        .remote
        .branches
        .iter()
        .find(|b| b.is_default)
        .map(|b| b.sha.clone());

    if !include_remote {
        return StudioReleaseSummary {
            remote_status: studio_repo.remote.status.clone(),
            remote_default_branch,
            remote_head_sha,
            latest_stable_release: None,
            latest_prerelease: None,
            releases: vec![],
            tags: studio_repo.local.tags.clone(),
            note: "GitHub release check is on-demand to avoid startup network calls. Click \"Check GitHub\" to inspect published releases and remote tags.".into(),
        };
    }

    match repositories.load_releases(store, "pinora_studio", 1, force_remote) {
        Ok(page) => {
            let latest_stable = page
                .releases
                .iter()
                .find(|r| !r.draft && !r.prerelease)
                .map(|r| r.tag_name.clone());
            let latest_pre = page
                .releases
                .iter()
                .find(|r| !r.draft && r.prerelease)
                .map(|r| r.tag_name.clone());
            let tags = if !page.remote_tags.is_empty() {
                page.remote_tags
            } else {
                page.local_tags
            };
            let note = if let Some(stable) = &latest_stable {
                format!("Latest published stable GitHub release: {stable}. Automatic updates are not enabled; review releases and update deliberately.")
            } else if let Some(pre) = &latest_pre {
                format!("Latest published GitHub pre-release: {pre} (no stable release published yet).")
            } else if !tags.is_empty() {
                format!("{} Git tag(s) observed, but no published GitHub Release exists. Git tags alone are not treated as stable releases.", tags.len())
            } else {
                "No published GitHub releases or tags observed for Pinora Studio yet (development build).".into()
            };
            StudioReleaseSummary {
                remote_status: studio_repo.remote.status.clone(),
                remote_default_branch,
                remote_head_sha,
                latest_stable_release: latest_stable,
                latest_prerelease: latest_pre,
                releases: page.releases,
                tags,
                note,
            }
        }
        Err(err) => StudioReleaseSummary {
            remote_status: "error".into(),
            remote_default_branch,
            remote_head_sha,
            latest_stable_release: None,
            latest_prerelease: None,
            releases: vec![],
            tags: studio_repo.local.tags.clone(),
            note: format!(
                "Could not inspect GitHub releases ({err}). Local Studio workflows remain unaffected."
            ),
        },
    }
}

fn build_ecosystem_health(
    store: &Store,
    settings: &crate::models::Settings,
    studio_repo: &RepositorySnapshot,
    versions: &crate::studio_models::VersionAlignmentInfo,
    cached_template: Option<&TemplateWorkspaceSnapshot>,
    cached_cli: Option<&CliManagementSnapshot>,
    storage: &crate::studio_models::StudioStorageInfo,
) -> Vec<EcosystemHealthItem> {
    let mut items = Vec::new();
    let diag = tools::diagnose(settings);

    // 1. Git
    items.push(EcosystemHealthItem {
        id: "git".into(),
        name: "Git".into(),
        category: "toolchain".into(),
        status: if studio_repo.local.git_available {
            "healthy".into()
        } else {
            "missing".into()
        },
        summary: studio_repo
            .local
            .git_version
            .clone()
            .unwrap_or_else(|| "Git not detected".into()),
        detail: if studio_repo.local.git_available {
            "Read-only local Git inspection available.".into()
        } else {
            "Git executable not found on PATH.".into()
        },
        cached: false,
    });

    // 2. GitHub connectivity (honestly reflects whether checked; failure doesn't mark local broken)
    let (gh_status, gh_summary, gh_detail) = match studio_repo.remote.status.as_str() {
        "ok" => (
            "healthy",
            "GitHub API reachable".to_string(),
            format!(
                "Last remote check succeeded (default branch: {}).",
                studio_repo
                    .remote
                    .default_branch
                    .as_deref()
                    .unwrap_or("main")
            ),
        ),
        "not_loaded" => (
            "not_inspected",
            "Not yet checked".to_string(),
            "GitHub remote checks are on-demand; local features operate offline.".into(),
        ),
        "rate_limited" => (
            "warning",
            "GitHub API rate limited".to_string(),
            studio_repo.remote.error.clone().unwrap_or_else(|| {
                "Anonymous rate limit reached; local features unaffected.".into()
            }),
        ),
        other => (
            "warning",
            format!("GitHub unavailable ({other})"),
            studio_repo.remote.error.clone().unwrap_or_else(|| {
                "Offline or unreachable; local development features remain functional.".into()
            }),
        ),
    };
    items.push(EcosystemHealthItem {
        id: "github".into(),
        name: "GitHub Connectivity".into(),
        category: "remote".into(),
        status: gh_status.into(),
        summary: gh_summary,
        detail: gh_detail,
        cached: studio_repo.remote.stale,
    });

    // 3. VS Code, Rust (cargo), Bun from tools::diagnose
    for (tool_key, label) in [
        ("VS Code", "Visual Studio Code"),
        ("cargo", "Rust Toolchain (cargo)"),
        ("bun", "Bun Runtime"),
    ] {
        let found = diag
            .tools
            .iter()
            .find(|t| t.name.eq_ignore_ascii_case(tool_key));
        let (status, summary, detail) = match found {
            Some(t) if t.path.is_some() => ("healthy", "Available".into(), t.detail.clone()),
            Some(t) => ("missing", "Not found".into(), t.detail.clone()),
            None => (
                "unknown",
                "Not probed".into(),
                "Tool probe result unavailable.".into(),
            ),
        };
        items.push(EcosystemHealthItem {
            id: tool_key.to_lowercase().replace(' ', "_"),
            name: label.into(),
            category: "toolchain".into(),
            status: status.into(),
            summary,
            detail,
            cached: false,
        });
    }

    // 4. Installed Pinora CLI
    let (cli_status, cli_summary) = if !diag.cli_found {
        ("missing", "Not installed / not found")
    } else if diag.compatible {
        ("healthy", "Compatible CLI contract")
    } else if diag.outdated_cli {
        ("incompatible", "Legacy pre-contract CLI")
    } else {
        ("incompatible", "Partial / incompatible CLI")
    };
    items.push(EcosystemHealthItem {
        id: "pinora_cli_bin".into(),
        name: "Installed Pinora CLI".into(),
        category: "cli".into(),
        status: cli_status.into(),
        summary: format!(
            "{cli_summary}{}",
            if diag.version.is_empty() {
                String::new()
            } else {
                format!(" ({})", diag.version)
            }
        ),
        detail: diag.detail.clone(),
        cached: false,
    });

    // 5. CLI source checkout (reuses cached CliManagementSnapshot — never forces eager probe)
    items.push(match cached_cli {
        Some(cli) => EcosystemHealthItem {
            id: "pinora_cli_source".into(),
            name: "Pinora CLI Source".into(),
            category: "cli".into(),
            status: if cli.source.available {
                "healthy".into()
            } else {
                "missing".into()
            },
            summary: cli
                .source
                .manifest_version
                .clone()
                .map(|v| format!("Source v{v}"))
                .unwrap_or_else(|| "Not configured".into()),
            detail: format!(
                "{} subcommand(s), {} provider(s) observed in cached CLI inspection.",
                cli.commands.len(),
                cli.providers.len()
            ),
            cached: true,
        },
        None => EcosystemHealthItem {
            id: "pinora_cli_source".into(),
            name: "Pinora CLI Source".into(),
            category: "cli".into(),
            status: "not_inspected".into(),
            summary: "Not yet inspected".into(),
            detail: "Open the Pinora CLI workspace (Ctrl+6) to inspect local CLI source contracts."
                .into(),
            cached: false,
        },
    });

    // 6. Template workspace (reuses cached TemplateWorkspaceSnapshot)
    items.push(match cached_template {
        Some(tpl) => {
            let tpl_available =
                tpl.workspace_status == "ready" || tpl.workspace_status == "partial";
            EcosystemHealthItem {
                id: "pinora_template".into(),
                name: "Template Workspace".into(),
                category: "template".into(),
                status: if !tpl_available {
                    "missing".into()
                } else if tpl.diagnostics.iter().any(|d| d.severity == "warning") {
                    "warning".into()
                } else {
                    "healthy".into()
                },
                summary: if tpl_available {
                    format!(
                        "{} component(s) · {} UI variant(s)",
                        tpl.components.len(),
                        tpl.ui_variants.len()
                    )
                } else {
                    "Unavailable".into()
                },
                detail: format!(
                    "{} diagnostic(s) from cached Template inspection.",
                    tpl.diagnostics.len()
                ),
                cached: true,
            }
        }
        None => EcosystemHealthItem {
            id: "pinora_template".into(),
            name: "Template Workspace".into(),
            category: "template".into(),
            status: "not_inspected".into(),
            summary: "Not yet inspected".into(),
            detail: "Open the Template workspace (Ctrl+5) to inspect local template components."
                .into(),
            cached: false,
        },
    });

    // 7. Project registries & registered projects (fast metadata-only load_workspace)
    match discovery::load_workspace(store) {
        Ok(ws) => {
            let reg_err = ws.registry_error.is_some() || ws.modern_registry_error.is_some();
            items.push(EcosystemHealthItem {
                id: "project_registries".into(),
                name: "Project Registries".into(),
                category: "projects".into(),
                status: if reg_err { "blocked" } else { "healthy" }.into(),
                summary: format!(
                    "{} modern · {} legacy",
                    ws.modern_registry_count, ws.legacy_registry_count
                ),
                detail: ws
                    .registry_error
                    .or(ws.modern_registry_error)
                    .unwrap_or_else(|| {
                        "Dual CLI registries inspected read-only without errors.".into()
                    }),
                cached: false,
            });
            let missing_n = ws.projects.iter().filter(|p| p.status == "missing").count();
            let ready_n = ws.projects.iter().filter(|p| p.status == "ready").count();
            items.push(EcosystemHealthItem {
                id: "registered_projects".into(),
                name: "Registered Projects".into(),
                category: "projects".into(),
                status: if ws.projects.is_empty() {
                    "unknown"
                } else if missing_n > 0 {
                    "warning"
                } else {
                    "healthy"
                }
                .into(),
                summary: format!(
                    "{} total ({} ready, {} missing)",
                    ws.projects.len(),
                    ready_n,
                    missing_n
                ),
                detail: "Projects discovered from CLI registries and Studio catalog.".into(),
                cached: false,
            });
        }
        Err(err) => {
            items.push(EcosystemHealthItem {
                id: "project_registries".into(),
                name: "Project Registries".into(),
                category: "projects".into(),
                status: "blocked".into(),
                summary: "Inspection failed".into(),
                detail: err.to_string(),
                cached: false,
            });
        }
    }

    // 8. Application persistence
    items.push(EcosystemHealthItem {
        id: "app_storage".into(),
        name: "Application Persistence".into(),
        category: "storage".into(),
        status: match storage.store_status.as_str() {
            "valid" | "missing" if !storage.migration.requires_user_action => "healthy",
            "valid" | "missing" => "warning",
            _ => "blocked",
        }
        .into(),
        summary: format!(
            "Store {} · migration {}",
            storage.store_status, storage.migration.status
        ),
        detail: storage.migration.detail.clone(),
        cached: false,
    });

    // 9. Build version alignment
    items.push(EcosystemHealthItem {
        id: "version_alignment".into(),
        name: "Build Version Alignment".into(),
        category: "version".into(),
        status: match versions.comparison_status.as_str() {
            "aligned" => "healthy",
            "source_dirty" | "running_older_build" | "git_unavailable" | "source_unavailable" => {
                "warning"
            }
            _ => "incompatible",
        }
        .into(),
        summary: versions.comparison_status.replace('_', " "),
        detail: versions.comparison_detail.clone(),
        cached: false,
    });

    items
}

/// Generates a redacted, portable diagnostic report in Markdown or JSON format.
/// Redacts home-directory paths by default (`include_local_paths = false`) and ALWAYS excludes
/// tokens, credentials, device keys, Wi-Fi configs, env secrets, and full user project notes/tasks.
pub fn build_diagnostic_export(
    snapshot: &StudioInfoSnapshot,
    format: &str,
    include_local_paths: bool,
) -> DiagnosticExportPreview {
    let fmt = if format.eq_ignore_ascii_case("json") {
        "json"
    } else {
        "markdown"
    };

    let home_str = dirs::home_dir().map(|p| p.to_string_lossy().to_string());
    let redact = |text: &str| -> String {
        redact_diagnostic_text(text, home_str.as_deref(), include_local_paths)
    };

    let excluded_categories = vec![
        "GitHub tokens (PINORA_GITHUB_TOKEN / GITHUB_TOKEN)".into(),
        "Environment variables and OS credentials".into(),
        "Device keys, Wi-Fi credentials, and .env / *.key / *.pem files".into(),
        "Raw studio.json user notes, tasks, tags, and project registry payloads".into(),
    ];
    let mut redaction_notes = vec![
        "All embedded URL credentials and auth tokens are stripped.".into(),
        "No automatic upload or telemetry transmission occurs.".into(),
    ];
    if include_local_paths {
        redaction_notes.push("Local filesystem paths are INCLUDED by explicit user opt-in.".into());
    } else {
        redaction_notes
            .push("Personal home-directory prefixes are replaced with <HOME> by default.".into());
    }

    let content = if fmt == "json" {
        let payload = serde_json::json!({
            "report_schema": 1,
            "generated_at_ms": snapshot.inspected_at,
            "redacted_home_paths": !include_local_paths,
            "build": snapshot.build,
            "versions": snapshot.versions,
            "capabilities": snapshot.capabilities,
            "studio_repository": {
                "local_status": snapshot.studio_repo.local.status,
                "active_branch": snapshot.studio_repo.local.active_branch,
                "head_short_sha": snapshot.studio_repo.local.head_commit.as_ref().map(|c| &c.short_sha),
                "working_tree_clean": snapshot.studio_repo.local.working_tree.clean,
                "remote_status": snapshot.studio_repo.remote.status,
                "sync_state": snapshot.studio_repo.sync.state,
            },
            "releases": {
                "remote_status": snapshot.releases.remote_status,
                "latest_stable_release": snapshot.releases.latest_stable_release,
                "latest_prerelease": snapshot.releases.latest_prerelease,
                "tag_count": snapshot.releases.tags.len(),
                "note": snapshot.releases.note,
            },
            "storage": {
                "app_data_dir": redact(&snapshot.storage.app_data_dir),
                "active_store_path": redact(&snapshot.storage.active_store_path),
                "legacy_data_dir": snapshot.storage.legacy_data_dir.as_deref().map(redact),
                "pinora_studio_home_override": snapshot.storage.pinora_studio_home_override,
                "schema_version": snapshot.storage.schema_version,
                "store_status": snapshot.storage.store_status,
                "backup_exists": snapshot.storage.backup_exists,
                "store_lock_present": snapshot.storage.store_lock_present,
                "runner_lock_present": snapshot.storage.runner_lock_present,
                "migration_status": snapshot.storage.migration.status,
                "migration_detail": redact(&snapshot.storage.migration.detail),
            },
            "ecosystem_health": snapshot.health.iter().map(|h| serde_json::json!({
                "id": h.id,
                "name": h.name,
                "category": h.category,
                "status": h.status,
                "summary": redact(&h.summary),
                "detail": redact(&h.detail),
                "cached": h.cached,
            })).collect::<Vec<_>>(),
            "diagnostics": snapshot.diagnostics.iter().map(|d| serde_json::json!({
                "id": d.id,
                "severity": d.severity,
                "category": d.category,
                "title": d.title,
                "detail": redact(&d.detail),
            })).collect::<Vec<_>>(),
            "excluded_categories": excluded_categories,
        });
        serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".into())
    } else {
        let mut out = String::new();
        out.push_str("# Pinora Studio Diagnostic Report\n\n");
        out.push_str(&format!(
            "- **Application:** {} v{}\n",
            snapshot.build.app_name, snapshot.build.version
        ));
        out.push_str(&format!(
            "- **Identifier:** `{}`\n",
            snapshot.build.identifier
        ));
        out.push_str(&format!(
            "- **Embedded Commit:** `{}` (branch `{}`, dirty: `{}`)\n",
            snapshot
                .build
                .git_short_sha
                .as_deref()
                .unwrap_or("unavailable"),
            snapshot
                .build
                .git_branch
                .as_deref()
                .unwrap_or("unavailable"),
            snapshot.build.git_dirty
        ));
        out.push_str(&format!(
            "- **Build:** `{}` · `{}` ({}/{}) · {} (`{}`)\n",
            snapshot.build.profile,
            snapshot.build.target,
            snapshot.build.target_os,
            snapshot.build.target_arch,
            snapshot.build.build_timestamp,
            snapshot.build.build_timestamp_source
        ));
        out.push_str(&format!(
            "- **Rustc:** `{}`\n",
            snapshot.build.rustc_version
        ));
        out.push_str(&format!(
            "- **Version Alignment:** `{}` — {}\n\n",
            snapshot.versions.comparison_status, snapshot.versions.comparison_detail
        ));

        out.push_str("## Ecosystem Health\n\n");
        for h in &snapshot.health {
            out.push_str(&format!(
                "- **{}** (`{}`): {} — {}\n",
                h.name,
                h.status,
                redact(&h.summary),
                redact(&h.detail)
            ));
        }

        out.push_str("\n## Application Storage\n\n");
        out.push_str(&format!(
            "- **Data Directory:** `{}`\n",
            redact(&snapshot.storage.app_data_dir)
        ));
        out.push_str(&format!(
            "- **Store Status:** `{}` (schema `{:?}`)\n",
            snapshot.storage.store_status, snapshot.storage.schema_version
        ));
        out.push_str(&format!(
            "- **Backup Available:** `{}`\n",
            snapshot.storage.backup_exists
        ));
        out.push_str(&format!(
            "- **Locks:** `studio.lock={}`, `studio.runner.lock={}`\n",
            snapshot.storage.store_lock_present, snapshot.storage.runner_lock_present
        ));
        out.push_str(&format!(
            "- **Legacy Migration:** `{}` — {}\n",
            snapshot.storage.migration.status,
            redact(&snapshot.storage.migration.detail)
        ));

        if !snapshot.diagnostics.is_empty() {
            out.push_str("\n## Diagnostics\n\n");
            for d in &snapshot.diagnostics {
                out.push_str(&format!(
                    "- **[{} / {}] {}:** {}\n",
                    d.severity.to_uppercase(),
                    d.category,
                    d.title,
                    redact(&d.detail)
                ));
            }
        }

        out.push_str("\n## Privacy & Exclusions\n\n");
        for ex in &excluded_categories {
            out.push_str(&format!("- Excluded: {ex}\n"));
        }
        out
    };

    let byte_length = content.len();
    DiagnosticExportPreview {
        format: fmt.into(),
        include_local_paths,
        redaction_notes,
        excluded_categories,
        content,
        byte_length,
    }
}

/// Redacts embedded credentials, GitHub tokens, and (unless opted in) personal home-directory paths.
pub fn redact_diagnostic_text(
    input: &str,
    home_dir: Option<&str>,
    include_local_paths: bool,
) -> String {
    let mut text = input.to_string();

    // Always strip common token shapes if ever encountered in stderr/messages.
    for prefix in ["ghp_", "github_pat_", "gho_", "ghu_", "ghs_"] {
        while let Some(idx) = text.find(prefix) {
            let end = text[idx..]
                .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ',' | ';'))
                .map(|off| idx + off)
                .unwrap_or(text.len());
            text.replace_range(idx..end, "<redacted-token>");
        }
    }

    if !include_local_paths {
        if let Some(home) = home_dir {
            let trimmed = home.trim_end_matches(['\\', '/']);
            if !trimmed.is_empty() {
                text = text.replace(trimmed, "<HOME>");
                let fwd = trimmed.replace('\\', "/");
                text = text.replace(&fwd, "<HOME>");
                let lower_home = trimmed.to_ascii_lowercase();
                if lower_home != trimmed {
                    // Case-insensitive pass for Windows paths like `c:\users\owner`.
                    text = replace_ascii_case_insensitive(&text, trimmed, "<HOME>");
                    text = replace_ascii_case_insensitive(&text, &fwd, "<HOME>");
                }
            }
        }
    }

    text
}

fn replace_ascii_case_insensitive(haystack: &str, needle: &str, replacement: &str) -> String {
    if needle.is_empty() {
        return haystack.to_string();
    }
    let lower_hay = haystack.to_ascii_lowercase();
    let lower_needle = needle.to_ascii_lowercase();
    let mut out = String::with_capacity(haystack.len());
    let mut cursor = 0usize;
    while let Some(rel) = lower_hay[cursor..].find(&lower_needle) {
        let start = cursor + rel;
        out.push_str(&haystack[cursor..start]);
        out.push_str(replacement);
        cursor = start + needle.len();
    }
    out.push_str(&haystack[cursor..]);
    out
}
