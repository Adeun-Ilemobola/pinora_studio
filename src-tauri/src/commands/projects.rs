use crate::{
    error::{StudioError, StudioResult},
    project_models::{
        ProjectCreationOptions, ProjectCreationPreview, ProjectCreationPreviewRequest,
        ProjectDetailSnapshot,
    },
    Backend,
};
use std::sync::Arc;

#[tauri::command]
pub async fn inspect_project_detail(
    state: tauri::State<'_, Backend>,
    key: String,
    force_refresh: Option<bool>,
) -> StudioResult<ProjectDetailSnapshot> {
    let store = Arc::clone(&state.store);
    let projects = Arc::clone(&state.projects);
    let force = force_refresh.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || projects.inspect_detail(&store, &key, force))
        .await
        .map_err(|e| {
            StudioError::internal("Project detail inspection task failed to join").with_detail(e)
        })?
}

#[tauri::command]
pub async fn get_project_creation_options(
    state: tauri::State<'_, Backend>,
) -> StudioResult<ProjectCreationOptions> {
    let store = Arc::clone(&state.store);
    let projects = Arc::clone(&state.projects);
    tauri::async_runtime::spawn_blocking(move || projects.creation_options(&store))
        .await
        .map_err(|e| {
            StudioError::internal("Project creation options task failed to join").with_detail(e)
        })?
}

#[tauri::command]
pub async fn preview_project_creation(
    state: tauri::State<'_, Backend>,
    request: ProjectCreationPreviewRequest,
) -> StudioResult<ProjectCreationPreview> {
    let store = Arc::clone(&state.store);
    let projects = Arc::clone(&state.projects);
    tauri::async_runtime::spawn_blocking(move || projects.preview_creation(&store, &request))
        .await
        .map_err(|e| {
            StudioError::internal("Project creation preview task failed to join").with_detail(e)
        })?
}

#[tauri::command]
pub async fn open_project_subpath(
    state: tauri::State<'_, Backend>,
    key: String,
    relative_path: String,
    editor: bool,
) -> StudioResult<()> {
    let store = Arc::clone(&state.store);
    let projects = Arc::clone(&state.projects);
    tauri::async_runtime::spawn_blocking(move || {
        projects.open_project_subpath(&store, &key, &relative_path, editor)
    })
    .await
    .map_err(|e| StudioError::internal("Open project path task failed to join").with_detail(e))?
}

#[tauri::command]
pub async fn open_project_remote_url(
    state: tauri::State<'_, Backend>,
    key: String,
    url: String,
) -> StudioResult<()> {
    let store = Arc::clone(&state.store);
    let projects = Arc::clone(&state.projects);
    tauri::async_runtime::spawn_blocking(move || {
        projects.open_project_remote_url(&store, &key, &url)
    })
    .await
    .map_err(|e| StudioError::internal("Open project remote task failed to join").with_detail(e))?
}
