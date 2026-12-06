use crate::{
    error::StudioResult,
    models::{ProjectMetadata, Settings, Workspace},
    services::{discovery, workspace},
    Backend,
};

#[tauri::command]
pub fn load_workspace(state: tauri::State<'_, Backend>) -> StudioResult<Workspace> {
    discovery::load_workspace(&state.store)
}

#[tauri::command]
pub fn save_settings(state: tauri::State<'_, Backend>, settings: Settings) -> StudioResult<()> {
    workspace::save_settings(&state.store, &state.jobs, settings)
}

#[tauri::command]
pub fn save_metadata(
    state: tauri::State<'_, Backend>,
    key: String,
    metadata: ProjectMetadata,
) -> StudioResult<()> {
    workspace::save_metadata(&state.store, key, metadata)
}

#[tauri::command]
pub fn import_project(state: tauri::State<'_, Backend>, root: String) -> StudioResult<String> {
    workspace::import_project(&state.store, root)
}

#[tauri::command]
pub fn forget_catalog(state: tauri::State<'_, Backend>, key: String) -> StudioResult<()> {
    workspace::forget_catalog(&state.store, key)
}
