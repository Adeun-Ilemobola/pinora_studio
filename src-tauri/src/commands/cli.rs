use crate::{
    cli_models::CliManagementSnapshot,
    error::{StudioError, StudioResult},
    Backend,
};

#[tauri::command]
pub async fn inspect_cli_workspace(
    include_remote: Option<bool>,
    force_refresh: Option<bool>,
    state: tauri::State<'_, Backend>,
) -> StudioResult<CliManagementSnapshot> {
    let store = state.store.clone();
    let repos = state.repositories.clone();
    let template = state.template.clone();
    let cli = state.cli.clone();
    let remote = include_remote.unwrap_or(false);
    let force = force_refresh.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || {
        cli.inspect_workspace(&store, &repos, &template, remote, force)
    })
    .await
    .map_err(|e| StudioError::internal("CLI inspection task failed").with_detail(e))?
}

#[tauri::command]
pub async fn open_cli_path(
    relative_path: String,
    editor: bool,
    state: tauri::State<'_, Backend>,
) -> StudioResult<()> {
    let store = state.store.clone();
    let repos = state.repositories.clone();
    let cli = state.cli.clone();
    tauri::async_runtime::spawn_blocking(move || {
        cli.open_cli_path(&store, &repos, &relative_path, editor)
    })
    .await
    .map_err(|e| StudioError::internal("Open CLI path task failed").with_detail(e))?
}
