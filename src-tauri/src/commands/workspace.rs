use crate::{
    models::{ProjectMetadata, Settings, Workspace},
    services::{discovery, workspace},
    Backend,
};

#[tauri::command]
pub fn load_workspace(state: tauri::State<'_, Backend>) -> Result<Workspace, String> {
    discovery::load_workspace(&state.store)
}

#[tauri::command]
pub fn save_settings(state: tauri::State<'_, Backend>, settings: Settings) -> Result<(), String> {
    workspace::save_settings(&state.store, &state.jobs, settings)
}

#[tauri::command]
pub fn save_metadata(
    state: tauri::State<'_, Backend>,
    key: String,
    metadata: ProjectMetadata,
) -> Result<(), String> {
    workspace::save_metadata(&state.store, key, metadata)
}

#[tauri::command]
pub fn import_project(state: tauri::State<'_, Backend>, root: String) -> Result<String, String> {
    workspace::import_project(&state.store, root)
}

#[tauri::command]
pub fn forget_catalog(state: tauri::State<'_, Backend>, key: String) -> Result<(), String> {
    workspace::forget_catalog(&state.store, key)
}
