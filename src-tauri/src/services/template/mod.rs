pub mod commands_diag;
pub mod discovery;
pub mod manifests;

use crate::{
    config::display_path,
    error::{StudioError, StudioResult},
    repo_models::RepositorySnapshot,
    services::{
        repositories::RepositoryManager,
        template::{
            discovery::discover_template_workspace,
            manifests::{is_excluded_dir_name, is_symlink_or_reparse, safe_resolve_within},
        },
        tools,
    },
    store::Store,
    template_models::{TemplateDiagnostic, TemplateManifestInfo, TemplateWorkspaceSnapshot},
};
use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    sync::{
        atomic::{AtomicU64, Ordering},
        Mutex,
    },
    time::{SystemTime, UNIX_EPOCH},
};

pub const TEMPLATE_REPO_ID: &str = "pinora_template";

struct CachedTemplate {
    fingerprint: String,
    snapshot: TemplateWorkspaceSnapshot,
}

/// Manages read-only Pinora Template workspace discovery, fingerprint-validated
/// caching, and strictly contained external location opening.
pub struct TemplateManager {
    cache: Mutex<Option<CachedTemplate>>,
    generation: AtomicU64,
}

impl Default for TemplateManager {
    fn default() -> Self {
        Self::new()
    }
}

impl TemplateManager {
    pub fn new() -> Self {
        Self {
            cache: Mutex::new(None),
            generation: AtomicU64::new(0),
        }
    }

    pub fn cached_snapshot(&self) -> Option<TemplateWorkspaceSnapshot> {
        self.cache
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|c| c.snapshot.clone()))
    }

    /// Inspects the configured or safely discovered Pinora Template workspace.
    /// Reuses Phase 05 `RepositoryManager` for repository state & local path resolution,
    /// avoiding unnecessary GitHub requests (`include_remote = false` by default unless
    /// explicitly requested).
    pub fn inspect_workspace(
        &self,
        store: &Store,
        repositories: &RepositoryManager,
        include_remote: bool,
        force_refresh: bool,
    ) -> StudioResult<TemplateWorkspaceSnapshot> {
        let gen = self.generation.fetch_add(1, Ordering::SeqCst) + 1;

        // Reuse Phase 05 RepositoryManager (does NOT trigger network when include_remote is false,
        // and reuses cached remote overview automatically when already cached!).
        let repository = repositories.refresh_repository(
            store,
            TEMPLATE_REPO_ID,
            include_remote,
            force_refresh && include_remote,
        )?;

        let Some(resolved) = repository.resolved_local_path.clone() else {
            return Ok(build_unavailable_snapshot(
                repository,
                "not_configured",
                "No local Pinora Template checkout is configured or detected. Configure a local Template directory in Repositories or below to inspect firmware, protocol, UI variants, and configuration offline.",
            ));
        };

        let root_path = Path::new(&resolved);
        let Ok(root_meta) = fs::symlink_metadata(root_path) else {
            return Ok(build_unavailable_snapshot(
                repository,
                "missing",
                &format!(
                    "Configured local Template directory `{resolved}` does not exist on disk."
                ),
            ));
        };
        if is_symlink_or_reparse(&root_meta) || !root_meta.is_dir() {
            return Ok(build_unavailable_snapshot(
                repository,
                "invalid",
                &format!("Configured Template path `{resolved}` is not a valid local directory."),
            ));
        }

        let canonical_root = fs::canonicalize(root_path).map_err(|e| {
            StudioError::invalid_path(format!("Cannot access Template directory: {e}"))
                .with_detail(e)
        })?;

        let fingerprint = compute_workspace_fingerprint(&canonical_root, &repository);
        if !force_refresh {
            if let Ok(guard) = self.cache.lock() {
                if let Some(cached) = guard.as_ref() {
                    if cached.fingerprint == fingerprint {
                        let mut hit = cached.snapshot.clone();
                        hit.from_cache = true;
                        hit.repository = repository;
                        return Ok(hit);
                    }
                }
            }
        }

        let discovered = discover_template_workspace(&canonical_root, &repository);
        let snapshot = TemplateWorkspaceSnapshot {
            template_name: discovered.template_name,
            declared_version: discovered.declared_version,
            root_path: Some(display_path(&canonical_root)),
            path_source: repository.local_path_source.clone(),
            workspace_status: discovered.workspace_status,
            repository,
            manifest: discovered.manifest,
            components: discovered.components,
            firmware: discovered.firmware,
            protocol: discovered.protocol,
            ui_variants: discovered.ui_variants,
            configs: discovered.configs,
            commands: discovered.commands,
            relationships: discovered.relationships,
            docs: discovered.docs,
            tests: discovered.tests,
            diagnostics: discovered.diagnostics,
            observed_at: now_ms(),
            from_cache: false,
            fingerprint: fingerprint.clone(),
        };

        // Generation guard: never let an older concurrent scan overwrite a newer cached snapshot.
        if self.generation.load(Ordering::SeqCst) == gen {
            if let Ok(mut guard) = self.cache.lock() {
                *guard = Some(CachedTemplate {
                    fingerprint,
                    snapshot: snapshot.clone(),
                });
            }
        }

        Ok(snapshot)
    }

    /// Safely opens a file or directory strictly inside the configured Template root
    /// in VS Code or the OS file manager, blocking traversal, symlinks/junctions, and secrets.
    pub fn open_template_path(
        &self,
        store: &Store,
        repositories: &RepositoryManager,
        relative_path: &str,
        editor: bool,
    ) -> StudioResult<()> {
        let repo = repositories.refresh_repository(store, TEMPLATE_REPO_ID, false, false)?;
        let root_str = repo.resolved_local_path.ok_or_else(|| {
            StudioError::invalid_path("No local Pinora Template directory is configured")
        })?;
        let canonical_root = fs::canonicalize(&root_str).map_err(|e| {
            StudioError::invalid_path(format!("Template root is unavailable: {e}")).with_detail(e)
        })?;
        let target = safe_resolve_within(&canonical_root, relative_path)
            .map_err(StudioError::invalid_path)?;

        // For File Explorer (non-editor), open the parent directory when the target is a file
        // so the OS never executes or launches arbitrary files.
        let open_target = if !editor && target.is_file() {
            target.parent().unwrap_or(&canonical_root).to_path_buf()
        } else {
            target
        };

        tools::open_location(&open_target, editor)
    }

    /// Invalidates the in-memory Template workspace cache (e.g., when settings change).
    pub fn invalidate(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        if let Ok(mut guard) = self.cache.lock() {
            *guard = None;
        }
    }
}

fn build_unavailable_snapshot(
    repository: RepositorySnapshot,
    status: &str,
    message: &str,
) -> TemplateWorkspaceSnapshot {
    let diag = TemplateDiagnostic {
        id: format!("diag:workspace:{status}"),
        severity: if status == "not_configured" {
            "info"
        } else {
            "warning"
        }
        .into(),
        category: "configuration".into(),
        title: match status {
            "not_configured" => "No local Template checkout configured".into(),
            "missing" => "Configured Template directory not found".into(),
            _ => "Configured Template path is invalid".into(),
        },
        detail: message.to_string(),
        relative_path: None,
        remediation: Some(
            "Select a local `Pinora_Templat` checkout folder to inspect components offline, or view remote metadata in Repositories.".into(),
        ),
    };
    TemplateWorkspaceSnapshot {
        template_name: repository.name.clone(),
        declared_version: None,
        root_path: repository.resolved_local_path.clone(),
        path_source: repository.local_path_source.clone(),
        workspace_status: status.into(),
        repository,
        manifest: TemplateManifestInfo {
            status: "missing".into(),
            relative_path: "pinora.toml".into(),
            schema_version: None,
            project_name: None,
            project_version: None,
            declared_paths: BTreeMap::new(),
            ui_config: BTreeMap::new(),
            firmware_config: BTreeMap::new(),
            protocol_config: BTreeMap::new(),
            extra_fields: vec![],
            error: None,
        },
        components: vec![],
        firmware: None,
        protocol: None,
        ui_variants: vec![],
        configs: vec![],
        commands: vec![],
        relationships: vec![],
        docs: vec![],
        tests: vec![],
        diagnostics: vec![diag],
        observed_at: now_ms(),
        from_cache: false,
        fingerprint: format!("unavailable:{status}"),
    }
}

/// Computes a fast, non-recursive workspace fingerprint using top-level entry names
/// and `(mtime, len)` stamps of root & first-level manifests plus local Git HEAD/dirty state.
fn compute_workspace_fingerprint(canonical_root: &Path, repo: &RepositorySnapshot) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    let mut mix = |bytes: &[u8]| {
        for &b in bytes {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
    };

    mix(canonical_root.to_string_lossy().as_bytes());
    if let Some(branch) = &repo.local.active_branch {
        mix(branch.as_bytes());
    }
    if let Some(head) = &repo.local.head_commit {
        mix(head.sha.as_bytes());
    }
    mix(&repo.local.working_tree.total.to_le_bytes());

    let mut entries = Vec::new();
    if let Ok(rd) = fs::read_dir(canonical_root) {
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if is_excluded_dir_name(&name) {
                continue;
            }
            entries.push((name, entry.path()));
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    for (name, path) in entries {
        mix(name.as_bytes());
        if let Ok(meta) = fs::symlink_metadata(&path) {
            mix_meta(&meta, &mut mix);
            if meta.is_dir() && !is_symlink_or_reparse(&meta) {
                for probe in [
                    "Cargo.toml",
                    "package.json",
                    "src-tauri/Cargo.toml",
                    "src-tauri/tauri.conf.json",
                    ".cargo/config.toml",
                    "rust-toolchain.toml",
                    "sdkconfig.defaults",
                ] {
                    if let Ok(pm) = fs::symlink_metadata(path.join(probe)) {
                        mix(probe.as_bytes());
                        mix_meta(&pm, &mut mix);
                    }
                }
            }
        }
    }

    format!("{hash:016x}")
}

fn mix_meta<F: FnMut(&[u8])>(meta: &fs::Metadata, mix: &mut F) {
    mix(&meta.len().to_le_bytes());
    if let Ok(modified) = meta.modified() {
        if let Ok(dur) = modified.duration_since(UNIX_EPOCH) {
            mix(&dur.as_nanos().to_le_bytes());
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
