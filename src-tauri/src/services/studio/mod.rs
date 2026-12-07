pub mod build_info;
pub mod diagnostics;
pub mod migration;
pub mod storage;

use crate::{
    config::RuntimeCapabilities,
    error::{StudioError, StudioResult},
    services::{
        cli::CliManager,
        repositories::RepositoryManager,
        studio::diagnostics::{build_diagnostic_export, build_studio_snapshot},
        template::{manifests::safe_resolve_within, TemplateManager},
        tools,
    },
    store::Store,
    studio_models::{DiagnosticExportPreview, StorageMigrationReport, StudioInfoSnapshot},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub struct StudioManager {
    pub log_dir: Option<PathBuf>,
    pub pinora_studio_home_override: bool,
    pub migration: StorageMigrationReport,
}

impl StudioManager {
    pub fn new(
        log_dir: Option<PathBuf>,
        pinora_studio_home_override: bool,
        migration: StorageMigrationReport,
    ) -> Self {
        Self {
            log_dir,
            pinora_studio_home_override,
            migration,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn inspect(
        &self,
        store: &Store,
        repositories: &RepositoryManager,
        template: &TemplateManager,
        cli: &CliManager,
        capabilities: &RuntimeCapabilities,
        include_remote: bool,
        force_remote: bool,
    ) -> StudioResult<StudioInfoSnapshot> {
        let cached_tpl = template.cached_snapshot();
        let cached_cli = cli.cached_snapshot();
        build_studio_snapshot(
            store,
            repositories,
            cached_tpl.as_ref(),
            cached_cli.as_ref(),
            capabilities,
            self.log_dir.as_deref(),
            self.pinora_studio_home_override,
            &self.migration,
            include_remote,
            force_remote,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn preview_export(
        &self,
        store: &Store,
        repositories: &RepositoryManager,
        template: &TemplateManager,
        cli: &CliManager,
        capabilities: &RuntimeCapabilities,
        format: &str,
        include_local_paths: bool,
    ) -> StudioResult<DiagnosticExportPreview> {
        let snapshot = self.inspect(
            store,
            repositories,
            template,
            cli,
            capabilities,
            false,
            false,
        )?;
        Ok(build_diagnostic_export(
            &snapshot,
            format,
            include_local_paths,
        ))
    }

    /// Safely opens a path inside the resolved local Studio source checkout or app data dir.
    pub fn open_studio_path(
        &self,
        store: &Store,
        repositories: &RepositoryManager,
        scope: &str,
        relative_path: &str,
        editor: bool,
    ) -> StudioResult<()> {
        let base_dir: PathBuf = match scope {
            "source" => {
                let snap = repositories.refresh_repository(store, "pinora_studio", false, false)?;
                let root = snap.local.root.ok_or_else(|| {
                    StudioError::not_found("Local Pinora Studio source checkout is not available.")
                })?;
                PathBuf::from(root)
            }
            "storage" => {
                store.path.parent().map(Path::to_path_buf).ok_or_else(|| {
                    StudioError::not_found("Application data directory unavailable.")
                })?
            }
            _ => {
                return Err(StudioError::invalid_argument(
                    "Unsupported Studio path scope.",
                ))
            }
        };

        let canonical = fs::canonicalize(&base_dir).map_err(|e| {
            StudioError::invalid_path(format!("Directory unavailable: {e}")).with_detail(e)
        })?;
        let target =
            safe_resolve_within(&canonical, relative_path).map_err(StudioError::invalid_path)?;
        let open_target = if !editor && target.is_file() {
            target.parent().map(Path::to_path_buf).unwrap_or(target)
        } else {
            target
        };
        tools::open_location(&open_target, editor)
    }
}
