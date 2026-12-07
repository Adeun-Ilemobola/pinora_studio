pub mod cli_models;
pub mod commands;
pub mod config;
pub mod error;
pub mod models;
pub mod project_models;
pub mod repo_models;
pub mod services;
pub mod store;
pub mod studio_models;
pub mod template_models;

use config::RuntimeCapabilities;
use services::{
    cli::CliManager,
    jobs::Jobs,
    projects::ProjectManager,
    repositories::RepositoryManager,
    studio::{migration::resolve_app_data_with_migration, StudioManager},
    template::TemplateManager,
};
use std::{path::PathBuf, sync::Arc};
use store::Store;
use tauri::Manager;

pub struct Backend {
    pub store: Arc<Store>,
    pub jobs: Arc<Jobs>,
    pub repositories: Arc<RepositoryManager>,
    pub template: Arc<TemplateManager>,
    pub cli: Arc<CliManager>,
    pub projects: Arc<ProjectManager>,
    pub studio: Arc<StudioManager>,
    pub capabilities: RuntimeCapabilities,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let env_override = std::env::var_os("PINORA_STUDIO_HOME")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from);
            let has_override = env_override.is_some();
            let default_dir = app.path().app_data_dir()?;
            let (home, migration_report) =
                resolve_app_data_with_migration(default_dir, env_override);
            let log_dir = app.path().app_log_dir().ok();
            app.manage(Backend {
                store: Arc::new(Store::new(home.join("studio.json"))),
                jobs: Arc::new(Jobs::default()),
                repositories: Arc::new(RepositoryManager::default()),
                template: Arc::new(TemplateManager::default()),
                cli: Arc::new(CliManager::default()),
                projects: Arc::new(ProjectManager::default()),
                studio: Arc::new(StudioManager::new(log_dir, has_override, migration_report)),
                capabilities: RuntimeCapabilities::current(),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::workspace::load_workspace,
            commands::workspace::workspace_fingerprint,
            commands::workspace::save_settings,
            commands::workspace::save_metadata,
            commands::workspace::import_project,
            commands::workspace::forget_catalog,
            commands::tools::tool_diagnostics,
            commands::tools::open_project_location,
            commands::tools::runtime_capabilities,
            commands::operations::start_operation,
            commands::operations::list_operations,
            commands::operations::stop_operation,
            commands::operations::export_operation,
            commands::repositories::list_repositories,
            commands::repositories::refresh_repository,
            commands::repositories::save_repository_path,
            commands::repositories::load_repository_history,
            commands::repositories::load_commit_detail,
            commands::repositories::load_repository_actions,
            commands::repositories::load_repository_releases,
            commands::repositories::load_repository_collaboration,
            commands::repositories::open_repository_location,
            commands::repositories::open_repository_url,
            commands::template::inspect_template_workspace,
            commands::template::open_template_path,
            commands::cli::inspect_cli_workspace,
            commands::cli::open_cli_path,
            commands::projects::inspect_project_detail,
            commands::projects::get_project_creation_options,
            commands::projects::preview_project_creation,
            commands::projects::open_project_subpath,
            commands::projects::open_project_remote_url,
            commands::studio::inspect_studio_info,
            commands::studio::preview_diagnostic_report,
            commands::studio::export_diagnostic_report,
            commands::studio::open_studio_path,
        ])
        .build(tauri::generate_context!())
        .expect("Could not initialize Pinora Studio")
        .run(|app, event| match event {
            tauri::RunEvent::WindowEvent {
                event: tauri::WindowEvent::CloseRequested { api, .. },
                ..
            } if app.state::<Backend>().jobs.busy() => {
                api.prevent_close();
                if let Some(window) = app.get_webview_window("main") {
                    use tauri::Emitter;
                    let _ = window.emit(
                        models::EVENT_CLOSE_BLOCKED,
                        "Stop or finish the active operation before closing Studio.",
                    );
                }
            }
            tauri::RunEvent::ExitRequested { api, .. } if app.state::<Backend>().jobs.busy() => {
                api.prevent_exit()
            }
            _ => {}
        });
}

#[cfg(test)]
mod tests;
