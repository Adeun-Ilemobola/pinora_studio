use crate::{
    config::display_path,
    error::{StudioError, StudioResult},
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
) -> StudioResult<Operation> {
    let store = Arc::clone(&state.store);
    let jobs = Arc::clone(&state.jobs);
    let projects = Arc::clone(&state.projects);
    tauri::async_runtime::spawn_blocking(move || {
        if jobs.busy() {
            return Err(StudioError::busy(
                "Another operation owns the runner. Finish or stop it first.",
            ));
        }
        let workspace = discovery::load_workspace(&store)?;
        let diagnostics = tools::diagnose(&workspace.store.settings);
        if !diagnostics.compatible {
            return Err(StudioError::missing_executable(format!(
                "CLI preflight failed: {}",
                diagnostics.detail
            )));
        }
        let caps = projects
            .probe_cache()
            .probe(&workspace.store.settings, false);
        let worker = jobs::prepare_with_capabilities(
            &request,
            &workspace.store.settings,
            &workspace,
            Some(&caps),
        )?;
        projects.invalidate();
        jobs.start(worker, request, Some(app), store)
    })
    .await
    .map_err(|e| StudioError::internal("Operation task failed to join").with_detail(e))?
}

#[tauri::command]
pub async fn list_operations(state: tauri::State<'_, Backend>) -> StudioResult<Vec<Operation>> {
    let store = Arc::clone(&state.store);
    let jobs = Arc::clone(&state.jobs);
    tauri::async_runtime::spawn_blocking(move || jobs.list_with_history(&store))
        .await
        .map_err(|e| StudioError::internal("List operations task failed to join").with_detail(e))?
}

#[tauri::command]
pub fn stop_operation(
    app: tauri::AppHandle,
    state: tauri::State<'_, Backend>,
    id: String,
) -> StudioResult<()> {
    let updated = state.jobs.stop(&id)?;
    jobs::emit_operation_event(&app, crate::models::OperationEventKind::Stopping, &updated);
    Ok(())
}

#[tauri::command]
pub async fn export_operation(
    app: tauri::AppHandle,
    state: tauri::State<'_, Backend>,
    id: String,
) -> StudioResult<Option<String>> {
    use tauri_plugin_dialog::DialogExt;

    let store = Arc::clone(&state.store);
    let jobs = Arc::clone(&state.jobs);
    tauri::async_runtime::spawn_blocking(move || {
        let runs = jobs.list_with_history(&store)?;
        let op = runs
            .into_iter()
            .find(|r| r.id == id)
            .ok_or_else(|| StudioError::not_found("Operation not found"))?;
        let choice = app
            .dialog()
            .file()
            .set_file_name(format!("pinora-{}.txt", op.id))
            .add_filter("Text log", &["txt"])
            .blocking_save_file();
        let Some(choice) = choice else {
            return Ok(None);
        };
        let path = choice.into_path().map_err(|e| {
            StudioError::invalid_path(format!("Invalid export destination: {e}")).with_detail(e)
        })?;
        let text = jobs::format_operation_export(&op);
        std::fs::write(&path, text).map_err(|e| {
            StudioError::io(format!("Cannot write exported log: {e}")).with_detail(e)
        })?;
        Ok(Some(display_path(&path)))
    })
    .await
    .map_err(|e| StudioError::internal("Export task failed to join").with_detail(e))?
}
