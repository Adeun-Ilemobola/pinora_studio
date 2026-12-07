use crate::{
    error::{StudioError, StudioResult},
    template_models::TemplateWorkspaceSnapshot,
    Backend,
};

#[tauri::command]
pub async fn inspect_template_workspace(
    include_remote: Option<bool>,
    force_refresh: Option<bool>,
    state: tauri::State<'_, Backend>,
) -> StudioResult<TemplateWorkspaceSnapshot> {
    let store = state.store.clone();
    let repos = state.repositories.clone();
    let template = state.template.clone();
    let remote = include_remote.unwrap_or(false);
    let force = force_refresh.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || {
        template.inspect_workspace(&store, &repos, remote, force)
    })
    .await
    .map_err(|e| StudioError::internal("Template inspection task failed").with_detail(e))?
}

#[tauri::command]
pub async fn open_template_path(
    relative_path: String,
    editor: bool,
    state: tauri::State<'_, Backend>,
) -> StudioResult<()> {
    let store = state.store.clone();
    let repos = state.repositories.clone();
    let template = state.template.clone();
    tauri::async_runtime::spawn_blocking(move || {
        template.open_template_path(&store, &repos, &relative_path, editor)
    })
    .await
    .map_err(|e| StudioError::internal("Open template path task failed").with_detail(e))?
}
