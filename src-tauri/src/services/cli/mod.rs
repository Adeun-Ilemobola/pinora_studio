pub mod compatibility;
pub mod configuration;
pub mod contracts;
pub mod executable;
pub mod registry;

use crate::{
    cli_models::{CliInspectionMetrics, CliManagementSnapshot},
    config::registry_path,
    error::{StudioError, StudioResult},
    services::{
        cli::{
            compatibility::evaluate_compatibility,
            configuration::{inspect_cli_configuration, resolve_cli_config_path},
            contracts::{build_command_catalog, build_providers, inspect_cli_source},
            executable::ExecutableProbeCache,
            registry::{inspect_cli_registries, resolve_versioned_index_path},
        },
        repositories::RepositoryManager,
        template::{
            manifests::{is_symlink_or_reparse, safe_resolve_within},
            TemplateManager,
        },
        tools,
    },
    store::Store,
};
use std::{
    fs,
    path::Path,
    sync::{
        atomic::{AtomicU64, Ordering},
        Mutex,
    },
    time::{Instant, SystemTime, UNIX_EPOCH},
};

pub const CLI_REPO_ID: &str = "pinora_cli";

struct CachedCliSnapshot {
    fingerprint: String,
    snapshot: CliManagementSnapshot,
}

/// Orchestrates read-only Pinora CLI inspection, reusing Phase 05 `RepositoryManager`,
/// Phase 06 `TemplateManager`, and existing tool/registry services with bounded
/// executable probing, fingerprint caching, and atomic generation guards.
pub struct CliManager {
    probe_cache: ExecutableProbeCache,
    snapshot_cache: Mutex<Option<CachedCliSnapshot>>,
    generation: AtomicU64,
}

impl Default for CliManager {
    fn default() -> Self {
        Self::new()
    }
}

impl CliManager {
    pub fn new() -> Self {
        Self {
            probe_cache: ExecutableProbeCache::default(),
            snapshot_cache: Mutex::new(None),
            generation: AtomicU64::new(0),
        }
    }

    pub fn invalidate(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.probe_cache.invalidate();
        if let Ok(mut guard) = self.snapshot_cache.lock() {
            *guard = None;
        }
    }

    pub fn cached_snapshot(&self) -> Option<CliManagementSnapshot> {
        self.snapshot_cache
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|c| c.snapshot.clone()))
    }

    /// Inspects installed CLI executable, local CLI source, remote repository cache,
    /// command catalog, registries, versioned configuration, template providers, and
    /// cross-ecosystem compatibility diagnostics.
    ///
    /// Defaults to `include_remote = false` (0 GitHub API calls on page open).
    pub fn inspect_workspace(
        &self,
        store: &Store,
        repositories: &RepositoryManager,
        template: &TemplateManager,
        include_remote: bool,
        force_refresh: bool,
    ) -> StudioResult<CliManagementSnapshot> {
        let total_start = Instant::now();
        let gen = self.generation.fetch_add(1, Ordering::SeqCst) + 1;

        let settings = store.read()?.settings;
        let repository = repositories.refresh_repository(
            store,
            CLI_REPO_ID,
            include_remote,
            force_refresh && include_remote,
        )?;

        let fingerprint = compute_cli_fingerprint(&settings.cli_path, &repository);
        if !force_refresh {
            if let Ok(guard) = self.snapshot_cache.lock() {
                if let Some(cached) = guard.as_ref() {
                    if cached.fingerprint == fingerprint {
                        let mut hit = cached.snapshot.clone();
                        hit.repository = repository;
                        hit.metrics.from_cache = true;
                        hit.metrics.total_ms = total_start.elapsed().as_millis() as u64;
                        hit.metrics.probe_ms = 0;
                        hit.metrics.source_ms = 0;
                        hit.metrics.github_requests = 0;
                        return Ok(hit);
                    }
                }
            }
        }

        let exec_info = self.probe_cache.probe(&settings, force_refresh);
        let probe_ms = exec_info.probe_ms;

        let src_start = Instant::now();
        let source_info = inspect_cli_source(
            repository.resolved_local_path.as_deref(),
            &repository.local_path_source,
        );
        let source_ms = src_start.elapsed().as_millis() as u64;

        let commands = build_command_catalog(&exec_info, &source_info);
        let reg_info = inspect_cli_registries();
        let config_info = inspect_cli_configuration();

        // Reuse Phase 06 TemplateManager strictly offline (0 GitHub requests) for provider matching.
        let template_snap = template
            .inspect_workspace(store, repositories, false, false)
            .ok();

        let providers = build_providers(
            &exec_info,
            &source_info,
            &config_info,
            template_snap.as_ref(),
        );
        let (compatibility, diagnostics) = evaluate_compatibility(
            &exec_info,
            &source_info,
            &reg_info,
            &config_info,
            &providers,
            template_snap.as_ref(),
        );

        let total_ms = total_start.elapsed().as_millis() as u64;
        let snapshot = CliManagementSnapshot {
            executable: exec_info,
            source: source_info,
            repository,
            commands,
            registry: reg_info,
            configuration: config_info,
            providers,
            compatibility,
            diagnostics,
            metrics: CliInspectionMetrics {
                total_ms,
                probe_ms,
                source_ms,
                from_cache: false,
                github_requests: if include_remote && force_refresh {
                    3
                } else {
                    0
                },
            },
            observed_at: now_ms(),
            fingerprint: fingerprint.clone(),
        };

        if self.generation.load(Ordering::SeqCst) == gen {
            if let Ok(mut guard) = self.snapshot_cache.lock() {
                *guard = Some(CachedCliSnapshot {
                    fingerprint,
                    snapshot: snapshot.clone(),
                });
            }
        }

        Ok(snapshot)
    }

    /// Safely opens a verified non-secret path inside the local `pinora_cli` source
    /// checkout OR the user's non-secret CLI `config.json` (`target = "@config"`).
    pub fn open_cli_path(
        &self,
        store: &Store,
        repositories: &RepositoryManager,
        relative_path: &str,
        editor: bool,
    ) -> StudioResult<()> {
        if relative_path == "@config" {
            let (_, cfg_path) = resolve_cli_config_path();
            if !cfg_path.is_file() {
                return Err(StudioError::invalid_path(
                    "CLI config.json does not exist on disk yet",
                ));
            }
            let meta = fs::symlink_metadata(&cfg_path)
                .map_err(|e| StudioError::invalid_path(e.to_string()))?;
            if is_symlink_or_reparse(&meta) {
                return Err(StudioError::invalid_path(
                    "Blocked symlink/junction for CLI config.json",
                ));
            }
            let open_target = if !editor {
                cfg_path.parent().unwrap_or(&cfg_path).to_path_buf()
            } else {
                cfg_path
            };
            return tools::open_location(&open_target, editor);
        }

        let repo = repositories.refresh_repository(store, CLI_REPO_ID, false, false)?;
        let root_str = repo.resolved_local_path.ok_or_else(|| {
            StudioError::invalid_path("No local pinora_cli source checkout is configured")
        })?;
        let canonical_root = fs::canonicalize(&root_str).map_err(|e| {
            StudioError::invalid_path(format!("CLI source root is unavailable: {e}")).with_detail(e)
        })?;
        let target = safe_resolve_within(&canonical_root, relative_path)
            .map_err(StudioError::invalid_path)?;
        let open_target = if !editor && target.is_file() {
            target.parent().unwrap_or(&canonical_root).to_path_buf()
        } else {
            target
        };
        tools::open_location(&open_target, editor)
    }
}

fn compute_cli_fingerprint(
    configured_cli_path: &str,
    repo: &crate::repo_models::RepositorySnapshot,
) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    let mut mix = |bytes: &[u8]| {
        for &b in bytes {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
    };

    mix(configured_cli_path.as_bytes());
    if let Ok(env_cli) = std::env::var("PINORA_CLI_PATH") {
        mix(env_cli.as_bytes());
    }
    if let Ok(env_home) = std::env::var("PINORA_HOME") {
        mix(env_home.as_bytes());
    }
    if let Some(root) = &repo.resolved_local_path {
        mix(root.as_bytes());
        for probe in [
            "Cargo.toml",
            "src/cli.rs",
            "src/providers.rs",
            "src/config.rs",
            "src/projects.rs",
            "src/output.rs",
        ] {
            mix_file_stamp(&Path::new(root).join(probe), &mut mix);
        }
    }
    if let Some(branch) = &repo.local.active_branch {
        mix(branch.as_bytes());
    }
    if let Some(head) = &repo.local.head_commit {
        mix(head.sha.as_bytes());
    }
    mix(&repo.local.working_tree.total.to_le_bytes());

    let (_, cfg_path) = resolve_cli_config_path();
    mix_file_stamp(&cfg_path, &mut mix);
    if let Ok(reg_path) = registry_path() {
        mix_file_stamp(&reg_path, &mut mix);
    }
    let (_, idx_path) = resolve_versioned_index_path();
    mix_file_stamp(&idx_path, &mut mix);

    format!("{hash:016x}")
}

fn mix_file_stamp<F: FnMut(&[u8])>(path: &Path, mix: &mut F) {
    mix(path.to_string_lossy().as_bytes());
    if let Ok(meta) = fs::symlink_metadata(path) {
        mix(&meta.len().to_le_bytes());
        if let Ok(modified) = meta.modified() {
            if let Ok(dur) = modified.duration_since(UNIX_EPOCH) {
                mix(&dur.as_nanos().to_le_bytes());
            }
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
