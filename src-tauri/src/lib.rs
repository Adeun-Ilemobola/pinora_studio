pub mod discovery;
pub mod jobs;
pub mod models;
mod process_tree;
pub mod store;
mod tools;

use models::*;
use std::{path::PathBuf, sync::Arc};
use tauri::Manager;

pub struct Backend {
    pub store: Arc<store::Store>,
    pub jobs: Arc<jobs::Jobs>,
}
#[tauri::command]
fn load_workspace(state: tauri::State<'_, Backend>) -> Result<Workspace, String> {
    discovery::load(&state.store)
}
#[tauri::command]
fn save_settings(state: tauri::State<'_, Backend>, settings: Settings) -> Result<(), String> {
    if state.jobs.busy() {
        return Err("Wait for the active operation before changing tool settings".into());
    }
    state.store.update(|data| {
        data.settings = settings;
        Ok(())
    })
}
#[tauri::command]
fn save_metadata(
    state: tauri::State<'_, Backend>,
    key: String,
    mut metadata: ProjectMetadata,
) -> Result<(), String> {
    let workspace = discovery::load(&state.store)?;
    if !workspace.projects.iter().any(|p| p.key == key) {
        return Err("Project association changed; refresh before saving".into());
    }
    metadata.tags = metadata
        .tags
        .into_iter()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    state.store.update(|data| {
        data.metadata.insert(key, metadata);
        Ok(())
    })
}
#[tauri::command]
fn import_project(state: tauri::State<'_, Backend>, root: String) -> Result<String, String> {
    let root =
        std::fs::canonicalize(root).map_err(|e| format!("Cannot open this location: {e}"))?;
    if !root.is_dir() {
        return Err("Select a directory".into());
    }
    let root = discovery::display(&root);
    let snapshot = discovery::load(&state.store)?;
    if let Some(existing) = snapshot
        .projects
        .iter()
        .find(|p| p.root.eq_ignore_ascii_case(&root))
    {
        return Ok(existing.key.clone());
    }
    let project = discovery::inspect(
        std::path::Path::new(&root),
        &uuid::Uuid::new_v4().to_string(),
        false,
    );
    state.store.update(|data| {
        data.catalog.push(CatalogEntry {
            root,
            id: project.id.clone(),
        });
        Ok(())
    })?;
    Ok(project.key)
}
#[tauri::command]
fn forget_catalog(state: tauri::State<'_, Backend>, key: String) -> Result<(), String> {
    let workspace = discovery::load(&state.store)?;
    let project = workspace
        .projects
        .iter()
        .find(|p| p.key == key)
        .ok_or("Project not found")?;
    if project.registered {
        return Err("This is a CLI registry record. Studio cannot unregister it.".into());
    }
    state.store.update(|data| {
        data.catalog.retain(|c| c.root != project.root);
        Ok(())
    })
}
#[tauri::command]
async fn tool_diagnostics(state: tauri::State<'_, Backend>) -> Result<Diagnostics, String> {
    let settings = state.store.read()?.settings;
    tauri::async_runtime::spawn_blocking(move || tools::diagnose(&settings))
        .await
        .map_err(|e| e.to_string())
}
#[tauri::command]
async fn start_operation(
    app: tauri::AppHandle,
    state: tauri::State<'_, Backend>,
    request: JobRequest,
) -> Result<Operation, String> {
    let store = Arc::clone(&state.store);
    let jobs = Arc::clone(&state.jobs);
    tauri::async_runtime::spawn_blocking(move || {
        if jobs.busy() {
            return Err("Another operation owns the runner. Finish or stop it first.".into());
        }
        let workspace = discovery::load(&store)?;
        let diagnostics = tools::diagnose(&workspace.store.settings);
        if !diagnostics.compatible {
            return Err(format!("CLI preflight failed: {}", diagnostics.detail));
        }
        let worker = jobs::prepare(&request, &workspace.store.settings, &workspace)?;
        jobs.start(worker, request, Some(app), store)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn list_operations(state: tauri::State<'_, Backend>) -> Result<Vec<Operation>, String> {
    let mut runs = state.store.read()?.history;
    for current in state.jobs.snapshot()? {
        runs.retain(|r| r.id != current.id);
        runs.push(current);
    }
    runs.sort_by_key(|r| std::cmp::Reverse(r.started));
    runs.truncate(50);
    Ok(runs)
}
#[tauri::command]
fn stop_operation(state: tauri::State<'_, Backend>, id: String) -> Result<(), String> {
    state.jobs.stop(&id)
}
#[tauri::command]
fn open_project_location(
    state: tauri::State<'_, Backend>,
    key: String,
    target: String,
    editor: bool,
) -> Result<(), String> {
    let workspace = discovery::load(&state.store)?;
    let project = workspace
        .projects
        .iter()
        .find(|p| p.key == key)
        .ok_or("Refresh the project catalog first")?;
    let path = if target == "root" {
        project.root.clone()
    } else if let Some(part) = project
        .parts
        .iter()
        .find(|p| p.kind == target && p.available)
    {
        part.path.clone()
    } else if let Some(source) = project
        .sources
        .iter()
        .find(|p| p.name == target && p.available)
    {
        source.firmware.clone()
    } else {
        return Err("This inspected project location is not available".into());
    };
    tools::open_location(std::path::Path::new(&path), editor)
}
#[tauri::command]
async fn export_operation(
    app: tauri::AppHandle,
    state: tauri::State<'_, Backend>,
    id: String,
) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let runs = list_operations(state)?;
    let op = runs
        .iter()
        .find(|r| r.id == id)
        .ok_or("Operation not found")?
        .clone();
    tauri::async_runtime::spawn_blocking(move || {
        let choice = app
            .dialog()
            .file()
            .set_file_name(format!("pinora-{}.txt", op.id))
            .add_filter("Text log", &["txt"])
            .blocking_save_file();
        let Some(choice) = choice else {
            return Ok(None);
        };
        let path = choice.into_path().map_err(|e| e.to_string())?;
        let mut text = format!(
            "{}\n{}\n{}\nStatus: {}\n{}\nEarlier lines omitted: {}\n\n",
            op.label, op.command, op.cwd, op.status, op.message, op.dropped
        );
        if op.logs.is_empty() {
            text.push_str(
                "Raw logs are kept only for this session; this is a persisted summary.\n",
            );
        }
        for line in op.logs {
            text.push_str(&format!(
                "[{} {} {}] {}\n",
                line.sequence, line.time, line.stream, line.text
            ));
        }
        std::fs::write(&path, text).map_err(|e| e.to_string())?;
        Ok(Some(discovery::display(&path)))
    })
    .await
    .map_err(|e| e.to_string())?
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let home = std::env::var_os("PINORA_STUDIO_HOME")
                .map(PathBuf::from)
                .unwrap_or(app.path().app_data_dir()?);
            app.manage(Backend {
                store: Arc::new(store::Store::new(home.join("studio.json"))),
                jobs: Arc::new(jobs::Jobs::default()),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load_workspace,
            save_settings,
            save_metadata,
            import_project,
            forget_catalog,
            tool_diagnostics,
            start_operation,
            list_operations,
            stop_operation,
            open_project_location,
            export_operation
        ])
        .build(tauri::generate_context!())
        .expect("Could not initialize Pinora Studio")
        .run(|app, event| match event {
            tauri::RunEvent::WindowEvent {
                event: tauri::WindowEvent::CloseRequested { api, .. },
                ..
            } if app.state::<Backend>().jobs.busy() => {
                api.prevent_close();
                if let Some(window) = app.get_webview_window("main") {
                    use tauri::Emitter;
                    let _ = window.emit(
                        "studio-close-blocked",
                        "Stop or finish the active operation before closing Studio.",
                    );
                }
            }
            tauri::RunEvent::ExitRequested { api, .. } if app.state::<Backend>().jobs.busy() => {
                api.prevent_exit()
            }
            _ => {}
        });
}

#[cfg(test)]
mod tests;
