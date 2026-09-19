use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use tauri::Emitter;
use tauri_plugin_log::{Target, TargetKind};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectConfig {
    pub project_name: String,
    // pub project_path: String,
    pub firmware_path: String,
    pub ui_path: String,
    pub id: String,
    pub build_command: String,
    pub flash_command: String,
    pub install_components: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ReactMessage {
    Success { text: String },
    Error { text: String },
}
#[derive(Debug, Serialize, Clone, Copy, Deserialize)]
pub enum ProgressType {
    Started,
    Step,
    Finished,
    Failed,
    Complete
}
#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct ProgressLogShape {
    pub task: String,
    pub stage: ProgressType,
    pub message: String,
    pub detail: Option<String>,
    pub step: u32,
    pub total: u32,
    
}

#[tauri::command]
fn open_vs_code(path: String) -> Result<ReactMessage, String> {
    let folder = PathBuf::from(&path);

    if !folder.exists() {
        return Ok(ReactMessage::Error {
            text: format!("Folder does not exist: {}", path),
        });
    }

    if !folder.is_dir() {
        return Ok(ReactMessage::Error {
            text: format!("Path is not a directory: {}", path),
        });
    }

    let status = Command::new("cmd")
        .args(["/C", "code"])
        .arg(&path)
        .status()
        .map_err(|err| format!("Failed to run VS Code: {}", err))?;

    let text = if status.success() {
        "VS Code opened successfully.".to_string()
    } else {
        format!("VS Code exited with status: {}", status)
    };

    if status.success() {
        Ok(ReactMessage::Success { text })
    } else {
        Ok(ReactMessage::Error { text })
    }
}

#[tauri::command]
async fn create_project(app: tauri::AppHandle, name: String, path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        println!("Creating project: {} at path: {}", name, path);

        let mut child = Command::new("pinora")
            .arg("create")
            .arg(&name)
            .arg("--path")
            .arg(&path)
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|err| err.to_string())?;

        let stdout = child.stdout.take().ok_or("Failed to capture CLI output")?;

        let reader = BufReader::new(stdout);

        
        for line in reader.lines() {
            let line = line.map_err(|err| err.to_string())?;

            println!("[pinora] {}", line); // debugging only

            match serde_json::from_str::<ProgressLogShape>(&line) {
                Ok(progress) => {
                    app.emit("build-progress", progress)
                        .map_err(|err| err.to_string())?;
                }

                Err(_) => {
                    // Ordinary CLI output if Pinora ever prints non-JSON stdout
                    app.emit("build-log", line).map_err(|err| err.to_string())?;
                }
            }
        }

        let status = child.wait().map_err(|err| err.to_string())?;

        if status.success() {
            Ok(())
        } else {
            Err("CLI failed to create project.".to_string())
        }
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
fn load_database() -> Result<Vec<ProjectConfig>, String> {
    let home_dir = dirs::home_dir().ok_or("Failed to get home directory")?;

    let db_path = home_dir.join("esp_rust_projects.json");

    if !db_path.exists() {
        return Ok(Vec::new());
    }

    let db_content = std::fs::read_to_string(&db_path).map_err(|err| err.to_string())?;

    let data: Vec<ProjectConfig> =
        serde_json::from_str(&db_content).map_err(|err| err.to_string())?;

    Ok(data)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            create_project,
            load_database,
            open_vs_code
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
