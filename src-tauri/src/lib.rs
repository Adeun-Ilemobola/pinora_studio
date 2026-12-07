pub mod commands;
pub mod config;
pub mod error;
pub mod models;
pub mod repo_models;
pub mod services;
pub mod store;

use config::RuntimeCapabilities;
use services::jobs::Jobs;
use std::{path::PathBuf, sync::Arc};
use store::Store;
use tauri::Manager;

pub struct Backend {
    pub store: Arc<Store>,
    pub jobs: Arc<Jobs>,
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
            let home = std::env::var_os("PINORA_STUDIO_HOME")
                .map(PathBuf::from)
                .unwrap_or(app.path().app_data_dir()?);
            app.manage(Backend {
                store: Arc::new(Store::new(home.join("studio.json"))),
                jobs: Arc::new(Jobs::default()),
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
