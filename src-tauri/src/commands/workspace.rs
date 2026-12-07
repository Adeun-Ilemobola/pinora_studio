use crate::{
    error::{StudioError, StudioResult},
    models::{ProjectMetadata, Settings, Workspace, WorkspaceChangeReason, WorkspaceFingerprint},
    services::{discovery, jobs::emit_workspace_changed, workspace},
    Backend,
};
use std::sync::Arc;

#[tauri::command]
pub async fn load_workspace(state: tauri::State<'_, Backend>) -> StudioResult<Workspace> {
    let store = Arc::clone(&state.store);
    tauri::async_runtime::spawn_blocking(move || discovery::load_workspace(&store))
        .await
        .map_err(|e| StudioError::internal("Workspace load task failed to join").with_detail(e))?
}

#[tauri::command]
pub async fn workspace_fingerprint(
    state: tauri::State<'_, Backend>,
) -> StudioResult<WorkspaceFingerprint> {
    let store = Arc::clone(&state.store);
    tauri::async_runtime::spawn_blocking(move || workspace::workspace_fingerprint(&store))
        .await
        .map_err(|e| StudioError::internal("Fingerprint task failed to join").with_detail(e))?
}

#[tauri::command]
pub async fn save_settings(
    app: tauri::AppHandle,
    state: tauri::State<'_, Backend>,
    settings: Settings,
) -> StudioResult<()> {
    let store = Arc::clone(&state.store);
    let jobs = Arc::clone(&state.jobs);
    tauri::async_runtime::spawn_blocking(move || workspace::save_settings(&store, &jobs, settings))
        .await
        .map_err(|e| StudioError::internal("Settings save task failed to join").with_detail(e))??;
    state.cli.invalidate();
    state.projects.invalidate();
    emit_workspace_changed(&app, WorkspaceChangeReason::SettingsSaved, None);
    Ok(())
}

#[tauri::command]
pub async fn save_metadata(
    app: tauri::AppHandle,
    state: tauri::State<'_, Backend>,
    key: String,
    metadata: ProjectMetadata,
) -> StudioResult<()> {
    let store = Arc::clone(&state.store);
    let key_for_event = key.clone();
    tauri::async_runtime::spawn_blocking(move || workspace::save_metadata(&store, key, metadata))
        .await
        .map_err(|e| StudioError::internal("Metadata save task failed to join").with_detail(e))??;
    emit_workspace_changed(
        &app,
        WorkspaceChangeReason::MetadataSaved,
        Some(key_for_event),
    );
    Ok(())
}

#[tauri::command]
pub async fn import_project(
    app: tauri::AppHandle,
    state: tauri::State<'_, Backend>,
    root: String,
) -> StudioResult<String> {
    let store = Arc::clone(&state.store);
    let key = tauri::async_runtime::spawn_blocking(move || workspace::import_project(&store, root))
        .await
        .map_err(|e| {
            StudioError::internal("Import project task failed to join").with_detail(e)
        })??;
    state.projects.invalidate();
    emit_workspace_changed(
        &app,
        WorkspaceChangeReason::CatalogUpdated,
        Some(key.clone()),
    );
    Ok(key)
}

#[tauri::command]
pub async fn forget_catalog(
    app: tauri::AppHandle,
    state: tauri::State<'_, Backend>,
    key: String,
) -> StudioResult<()> {
    let store = Arc::clone(&state.store);
    let key_for_event = key.clone();
    tauri::async_runtime::spawn_blocking(move || workspace::forget_catalog(&store, key))
        .await
        .map_err(|e| {
            StudioError::internal("Forget catalog task failed to join").with_detail(e)
        })??;
    state.projects.invalidate();
    emit_workspace_changed(
        &app,
        WorkspaceChangeReason::CatalogUpdated,
        Some(key_for_event),
    );
    Ok(())
}
