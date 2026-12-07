use crate::{
    error::{StudioError, StudioResult},
    models::{WorkspaceChangeReason, WorkspaceChangedPayload, EVENT_WORKSPACE_CHANGED},
    repo_models::{
        ActionsPage, CollaborationPage, CommitDetail, CommitHistoryPage, ReleasesPage,
        RepositorySnapshot,
    },
    services::tools,
    Backend,
};
use tauri::Emitter;

#[tauri::command]
pub async fn list_repositories(
    include_remote: bool,
    force_remote: bool,
    state: tauri::State<'_, Backend>,
) -> StudioResult<Vec<RepositorySnapshot>> {
    let store = state.store.clone();
    let repos = state.repositories.clone();
    tauri::async_runtime::spawn_blocking(move || {
        repos.list_repositories(&store, include_remote, force_remote)
    })
    .await
    .map_err(|e| StudioError::internal("Repository list task failed").with_detail(e))?
}

#[tauri::command]
pub async fn refresh_repository(
    repo_id: String,
    include_remote: bool,
    force_remote: bool,
    state: tauri::State<'_, Backend>,
) -> StudioResult<RepositorySnapshot> {
    let store = state.store.clone();
    let repos = state.repositories.clone();
    tauri::async_runtime::spawn_blocking(move || {
        repos.refresh_repository(&store, &repo_id, include_remote, force_remote)
    })
    .await
    .map_err(|e| StudioError::internal("Repository refresh task failed").with_detail(e))?
}

#[tauri::command]
pub async fn save_repository_path(
    repo_id: String,
    local_path: String,
    app: tauri::AppHandle,
    state: tauri::State<'_, Backend>,
) -> StudioResult<RepositorySnapshot> {
    let store = state.store.clone();
    let repos = state.repositories.clone();
    let is_template = repo_id == crate::services::template::TEMPLATE_REPO_ID;
    let is_cli = repo_id == crate::services::cli::CLI_REPO_ID;
    let snapshot = tauri::async_runtime::spawn_blocking(move || {
        repos.save_repository_path(&store, &repo_id, local_path)
    })
    .await
    .map_err(|e| StudioError::internal("Save repository path task failed").with_detail(e))??;

    if is_template {
        state.template.invalidate();
        state.cli.invalidate();
    } else if is_cli {
        state.cli.invalidate();
    }

    let _ = app.emit(
        EVENT_WORKSPACE_CHANGED,
        WorkspaceChangedPayload {
            reason: WorkspaceChangeReason::SettingsSaved,
            project_key: None,
        },
    );
    Ok(snapshot)
}

#[tauri::command]
pub async fn load_repository_history(
    repo_id: String,
    source: String,
    branch: Option<String>,
    page: u32,
    per_page: u32,
    state: tauri::State<'_, Backend>,
) -> StudioResult<CommitHistoryPage> {
    let store = state.store.clone();
    let repos = state.repositories.clone();
    tauri::async_runtime::spawn_blocking(move || {
        repos.load_history(&store, &repo_id, &source, branch.as_deref(), page, per_page)
    })
    .await
    .map_err(|e| StudioError::internal("Repository history task failed").with_detail(e))?
}

#[tauri::command]
pub async fn load_commit_detail(
    repo_id: String,
    source: String,
    sha: String,
    remote_present: bool,
    state: tauri::State<'_, Backend>,
) -> StudioResult<CommitDetail> {
    let store = state.store.clone();
    let repos = state.repositories.clone();
    tauri::async_runtime::spawn_blocking(move || {
        repos.load_commit_detail(&store, &repo_id, &source, &sha, remote_present)
    })
    .await
    .map_err(|e| StudioError::internal("Commit detail task failed").with_detail(e))?
}

#[tauri::command]
pub async fn load_repository_actions(
    repo_id: String,
    page: u32,
    force_refresh: bool,
    state: tauri::State<'_, Backend>,
) -> StudioResult<ActionsPage> {
    let repos = state.repositories.clone();
    tauri::async_runtime::spawn_blocking(move || repos.load_actions(&repo_id, page, force_refresh))
        .await
        .map_err(|e| StudioError::internal("Workflow runs task failed").with_detail(e))?
}

#[tauri::command]
pub async fn load_repository_releases(
    repo_id: String,
    page: u32,
    force_refresh: bool,
    state: tauri::State<'_, Backend>,
) -> StudioResult<ReleasesPage> {
    let store = state.store.clone();
    let repos = state.repositories.clone();
    tauri::async_runtime::spawn_blocking(move || {
        repos.load_releases(&store, &repo_id, page, force_refresh)
    })
    .await
    .map_err(|e| StudioError::internal("Repository releases task failed").with_detail(e))?
}

#[tauri::command]
pub async fn load_repository_collaboration(
    repo_id: String,
    page: u32,
    force_refresh: bool,
    state: tauri::State<'_, Backend>,
) -> StudioResult<CollaborationPage> {
    let repos = state.repositories.clone();
    tauri::async_runtime::spawn_blocking(move || {
        repos.load_collaboration(&repo_id, page, force_refresh)
    })
    .await
    .map_err(|e| StudioError::internal("Repository collaboration task failed").with_detail(e))?
}

#[tauri::command]
pub async fn open_repository_location(
    repo_id: String,
    editor: bool,
    state: tauri::State<'_, Backend>,
) -> StudioResult<()> {
    let store = state.store.clone();
    let repos = state.repositories.clone();
    tauri::async_runtime::spawn_blocking(move || {
        repos.open_repository_location(&store, &repo_id, editor)
    })
    .await
    .map_err(|e| StudioError::internal("Open repository location task failed").with_detail(e))?
}

#[tauri::command]
pub async fn open_repository_url(url: String) -> StudioResult<()> {
    tauri::async_runtime::spawn_blocking(move || tools::open_external_url(&url))
        .await
        .map_err(|e| StudioError::internal("Open repository URL task failed").with_detail(e))?
}
