use crate::{
    config::display_path,
    models::{JobRequest, Operation},
    services::{discovery, jobs, tools},
    Backend,
};
use std::sync::Arc;

#[tauri::command]
pub async fn start_operation(
    app: tauri::AppHandle,
    state: tauri::State<'_, Backend>,
    request: JobRequest,
) -> Result<Operation, String> {
    let store = Arc::clone(&state.store);
    let jobs = Arc::clone(&state.jobs);
    tauri::async_runtime::spawn_blocking(move || {
        if jobs.busy() {
            return Err("Another operation owns the runner. Finish or stop it first.".into());
        }
        let workspace = discovery::load_workspace(&store)?;
        let diagnostics = tools::diagnose(&workspace.store.settings);
        if !diagnostics.compatible {
            return Err(format!("CLI preflight failed: {}", diagnostics.detail));
        }
        let worker = jobs::prepare(&request, &workspace.store.settings, &workspace)?;
        jobs.start(worker, request, Some(app), store)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn list_operations(state: tauri::State<'_, Backend>) -> Result<Vec<Operation>, String> {
    state.jobs.list_with_history(&state.store)
}

#[tauri::command]
pub fn stop_operation(state: tauri::State<'_, Backend>, id: String) -> Result<(), String> {
    state.jobs.stop(&id)
}

#[tauri::command]
pub async fn export_operation(
    app: tauri::AppHandle,
    state: tauri::State<'_, Backend>,
    id: String,
) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;

    let runs = state.jobs.list_with_history(&state.store)?;
    let op = runs
        .into_iter()
        .find(|r| r.id == id)
        .ok_or("Operation not found")?;

    tauri::async_runtime::spawn_blocking(move || {
        let choice = app
            .dialog()
            .file()
            .set_file_name(format!("pinora-{}.txt", op.id))
            .add_filter("Text log", &["txt"])
            .blocking_save_file();
        let Some(choice) = choice else {
            return Ok(None);
        };
        let path = choice.into_path().map_err(|e| e.to_string())?;
        let text = jobs::format_operation_export(&op);
        std::fs::write(&path, text).map_err(|e| e.to_string())?;
        Ok(Some(display_path(&path)))
    })
    .await
    .map_err(|e| e.to_string())?
}
