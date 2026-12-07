use crate::{
    config::display_path,
    error::{StudioError, StudioResult},
    studio_models::{DiagnosticExportPreview, StudioInfoSnapshot},
    Backend,
};
use std::sync::Arc;

#[tauri::command]
pub async fn inspect_studio_info(
    state: tauri::State<'_, Backend>,
    include_remote: Option<bool>,
    force_remote: Option<bool>,
) -> StudioResult<StudioInfoSnapshot> {
    let store = Arc::clone(&state.store);
    let repositories = Arc::clone(&state.repositories);
    let template = Arc::clone(&state.template);
    let cli = Arc::clone(&state.cli);
    let studio = Arc::clone(&state.studio);
    let capabilities = state.capabilities.clone();
    let remote = include_remote.unwrap_or(false);
    let force = force_remote.unwrap_or(false);

    tauri::async_runtime::spawn_blocking(move || {
        studio.inspect(
            &store,
            &repositories,
            &template,
            &cli,
            &capabilities,
            remote,
            force,
        )
    })
    .await
    .map_err(|e| {
        StudioError::internal("Studio info inspection task failed to join").with_detail(e)
    })?
}

#[tauri::command]
pub async fn preview_diagnostic_report(
    state: tauri::State<'_, Backend>,
    format: String,
    include_local_paths: bool,
) -> StudioResult<DiagnosticExportPreview> {
    let store = Arc::clone(&state.store);
    let repositories = Arc::clone(&state.repositories);
    let template = Arc::clone(&state.template);
    let cli = Arc::clone(&state.cli);
    let studio = Arc::clone(&state.studio);
    let capabilities = state.capabilities.clone();

    tauri::async_runtime::spawn_blocking(move || {
        studio.preview_export(
            &store,
            &repositories,
            &template,
            &cli,
            &capabilities,
            &format,
            include_local_paths,
        )
    })
    .await
    .map_err(|e| StudioError::internal("Diagnostic preview task failed to join").with_detail(e))?
}

#[tauri::command]
pub async fn export_diagnostic_report(
    app: tauri::AppHandle,
    state: tauri::State<'_, Backend>,
    format: String,
    include_local_paths: bool,
) -> StudioResult<Option<String>> {
    use tauri_plugin_dialog::DialogExt;

    let store = Arc::clone(&state.store);
    let repositories = Arc::clone(&state.repositories);
    let template = Arc::clone(&state.template);
    let cli = Arc::clone(&state.cli);
    let studio = Arc::clone(&state.studio);
    let capabilities = state.capabilities.clone();

    tauri::async_runtime::spawn_blocking(move || {
        let preview = studio.preview_export(
            &store,
            &repositories,
            &template,
            &cli,
            &capabilities,
            &format,
            include_local_paths,
        )?;
        let (ext, filter_name) = if preview.format == "json" {
            ("json", "JSON diagnostic report")
        } else {
            ("md", "Markdown diagnostic report")
        };
        let choice = app
            .dialog()
            .file()
            .set_file_name(format!("pinora-studio-diagnostics.{ext}"))
            .add_filter(filter_name, &[ext])
            .blocking_save_file();
        let Some(choice) = choice else {
            return Ok(None);
        };
        let path = choice.into_path().map_err(|e| {
            StudioError::invalid_path(format!("Invalid export destination: {e}")).with_detail(e)
        })?;
        std::fs::write(&path, preview.content).map_err(|e| {
            StudioError::io(format!("Cannot write diagnostic report: {e}")).with_detail(e)
        })?;
        Ok(Some(display_path(&path)))
    })
    .await
    .map_err(|e| StudioError::internal("Diagnostic export task failed to join").with_detail(e))?
}

#[tauri::command]
pub async fn open_studio_path(
    state: tauri::State<'_, Backend>,
    scope: String,
    relative_path: String,
    editor: bool,
) -> StudioResult<()> {
    let store = Arc::clone(&state.store);
    let repositories = Arc::clone(&state.repositories);
    let studio = Arc::clone(&state.studio);

    tauri::async_runtime::spawn_blocking(move || {
        studio.open_studio_path(&store, &repositories, &scope, &relative_path, editor)
    })
    .await
    .map_err(|e| StudioError::internal("Open Studio path task failed to join").with_detail(e))?
}
