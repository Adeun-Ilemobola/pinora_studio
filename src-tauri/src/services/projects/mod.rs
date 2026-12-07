pub mod components;
pub mod git_info;
pub mod operations;

use crate::{
    error::{StudioError, StudioResult},
    project_models::{
        ProjectCreationOptions, ProjectCreationPreview, ProjectCreationPreviewRequest,
        ProjectDetailSnapshot,
    },
    services::{
        discovery,
        projects::{
            components::inspect_project_components,
            git_info::{inspect_project_git, open_verified_project_remote},
            operations::{
                evaluate_project_operations, get_project_creation_options,
                preview_project_creation, CliCapabilityProbeCache,
            },
        },
        template::manifests::safe_resolve_within,
        tools,
    },
    store::{FileStamp, Store},
};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Mutex,
    },
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_CACHED_PROJECT_DETAILS: usize = 24;

#[derive(Clone)]
struct CachedDetail {
    fingerprint: String,
    snapshot: ProjectDetailSnapshot,
}

#[derive(Default)]
pub struct ProjectManager {
    cache: Mutex<HashMap<String, CachedDetail>>,
    cli_probe: CliCapabilityProbeCache,
    generation: AtomicU64,
}

impl ProjectManager {
    pub fn invalidate(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.cli_probe.invalidate();
        if let Ok(mut guard) = self.cache.lock() {
            guard.clear();
        }
    }

    pub fn probe_cache(&self) -> &CliCapabilityProbeCache {
        &self.cli_probe
    }

    /// Performs lazy, bounded, fingerprint-cached deep inspection for a single project:
    /// components, `pinora.toml`, configuration files, dev commands, diagnostics,
    /// strictly read-only local Git info, and command-specific CLI operation gating.
    pub fn inspect_detail(
        &self,
        store: &Store,
        key: &str,
        force_refresh: bool,
    ) -> StudioResult<ProjectDetailSnapshot> {
        let start_gen = self.generation.load(Ordering::SeqCst);
        let workspace = discovery::load_workspace(store)?;
        let project = workspace
            .projects
            .iter()
            .find(|p| p.key == key)
            .cloned()
            .ok_or_else(|| StudioError::not_found("Project not found; refresh the portfolio."))?;

        let root = PathBuf::from(&project.root);
        let fingerprint = detail_fingerprint(&root, &workspace.store.settings.cli_path, &project);

        if !force_refresh {
            if let Ok(guard) = self.cache.lock() {
                if let Some(cached) = guard.get(key) {
                    if cached.fingerprint == fingerprint {
                        let mut hit = cached.snapshot.clone();
                        hit.from_cache = true;
                        return Ok(hit);
                    }
                }
            }
        }

        let inspected = inspect_project_components(&project);
        let git = inspect_project_git(&root);
        let cli_caps = self
            .cli_probe
            .probe(&workspace.store.settings, force_refresh);
        let operations = evaluate_project_operations(&project, &cli_caps);

        let mut diagnostics = inspected.diagnostics;
        if !cli_caps.available {
            diagnostics.push(crate::project_models::ProjectDiagnostic {
                id: "diag:cli-unavailable".into(),
                severity: "warning".into(),
                category: "cli".into(),
                title: "Pinora CLI executable not found".into(),
                detail: cli_caps.detail.clone(),
                path: None,
            });
        } else if !cli_caps.supports_legacy_workflows {
            diagnostics.push(crate::project_models::ProjectDiagnostic {
                id: "diag:cli-incompatible".into(),
                severity: "warning".into(),
                category: "cli".into(),
                title: format!(
                    "Installed Pinora CLI is incompatible ({})",
                    cli_caps.version.as_deref().unwrap_or(&cli_caps.status)
                ),
                detail: cli_caps.detail.clone(),
                path: cli_caps.executable.clone(),
            });
        }

        let snapshot = ProjectDetailSnapshot {
            project,
            inspected_at: now_ms(),
            from_cache: false,
            components: inspected.components,
            pinora_toml: inspected.pinora_toml,
            config_files: inspected.config_files,
            commands: inspected.commands,
            diagnostics,
            git,
            operations,
            workflow_defaults: inspected.workflow_defaults,
            unknown_fields: inspected.unknown_fields,
        };

        if self.generation.load(Ordering::SeqCst) == start_gen {
            if let Ok(mut guard) = self.cache.lock() {
                if guard.len() >= MAX_CACHED_PROJECT_DETAILS {
                    guard.clear();
                }
                guard.insert(
                    key.to_string(),
                    CachedDetail {
                        fingerprint,
                        snapshot: snapshot.clone(),
                    },
                );
            }
        }

        Ok(snapshot)
    }

    pub fn creation_options(&self, store: &Store) -> StudioResult<ProjectCreationOptions> {
        let data = store.read()?;
        Ok(get_project_creation_options(
            &data.settings,
            &self.cli_probe,
        ))
    }

    pub fn preview_creation(
        &self,
        store: &Store,
        request: &ProjectCreationPreviewRequest,
    ) -> StudioResult<ProjectCreationPreview> {
        let workspace = discovery::load_workspace(store)?;
        Ok(preview_project_creation(
            request,
            &workspace.store.settings,
            &workspace,
            &self.cli_probe,
        ))
    }

    /// Safely opens a relative file or directory inside a verified project root in VS Code or
    /// File Explorer. Reuses `safe_resolve_within` to block `..`, symlinks/junctions, and
    /// sensitive credential files.
    pub fn open_project_subpath(
        &self,
        store: &Store,
        key: &str,
        relative_path: &str,
        editor: bool,
    ) -> StudioResult<()> {
        let workspace = discovery::load_workspace(store)?;
        let project = workspace
            .projects
            .iter()
            .find(|p| p.key == key)
            .ok_or_else(|| StudioError::not_found("Project not found; refresh first."))?;

        let canonical_root = fs::canonicalize(&project.root).map_err(|e| {
            StudioError::invalid_path(format!("Project root unavailable: {e}")).with_detail(e)
        })?;
        let target = safe_resolve_within(&canonical_root, relative_path)
            .map_err(StudioError::invalid_path)?;

        let open_target = if !editor && target.is_file() {
            target.parent().map(Path::to_path_buf).unwrap_or(target)
        } else {
            target
        };

        tools::open_location(&open_target, editor)
    }

    /// Opens an HTTPS remote URL belonging specifically to the selected generated project's
    /// local Git remote configuration (separate validated trust boundary from core-repo links).
    pub fn open_project_remote_url(&self, store: &Store, key: &str, url: &str) -> StudioResult<()> {
        let workspace = discovery::load_workspace(store)?;
        let project = workspace
            .projects
            .iter()
            .find(|p| p.key == key)
            .ok_or_else(|| StudioError::not_found("Project not found; refresh first."))?;

        open_verified_project_remote(Path::new(&project.root), url)
    }
}

fn detail_fingerprint(root: &Path, cli_path: &str, project: &crate::models::Project) -> String {
    let stamp = |p: PathBuf| {
        FileStamp::for_path(&p)
            .map(FileStamp::token)
            .unwrap_or_else(|_| "err".into())
    };
    format!(
        "{}|{}|{}|{}|{}|{}|{}",
        project.status,
        project.diagnostic_count,
        cli_path,
        stamp(root.join(".pinora/project_config.json")),
        stamp(root.join("pinora.toml")),
        stamp(root.join("justfile")),
        stamp(root.join(".git/HEAD")),
    )
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
