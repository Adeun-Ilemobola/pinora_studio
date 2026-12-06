use crate::{
    config::RuntimeCapabilities,
    models::Diagnostics,
    services::{tools, workspace},
    Backend,
};
use std::path::Path;

#[tauri::command]
pub async fn tool_diagnostics(state: tauri::State<'_, Backend>) -> Result<Diagnostics, String> {
    let settings = state.store.read()?.settings;
    tauri::async_runtime::spawn_blocking(move || tools::diagnose(&settings))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_project_location(
    state: tauri::State<'_, Backend>,
    key: String,
    target: String,
    editor: bool,
) -> Result<(), String> {
    let path = workspace::resolve_project_location(&state.store, &key, &target)?;
    tools::open_location(Path::new(&path), editor)
}

#[tauri::command]
pub fn runtime_capabilities(state: tauri::State<'_, Backend>) -> RuntimeCapabilities {
    state.capabilities.clone()
}
