use crate::{models::*, store::Store};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

pub fn registry_path() -> Result<PathBuf, String> {
    let home = std::env::var_os("PINORA_HOME")
        .map(PathBuf::from)
        .or_else(dirs::home_dir)
        .ok_or("Cannot determine registry directory; set PINORA_HOME")?;
    Ok(home.join("esp_rust_projects.json"))
}
pub fn read_registry(path: &Path) -> Result<Vec<ProjectConfig>, String> {
    let bytes = match fs::read(path) {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => {
            return Err(format!(
                "Cannot read registry {}: {e}. Nothing was reset.",
                path.display()
            ))
        }
    };
    serde_json::from_slice(&bytes).map_err(|e| format!("Invalid registry {}: {e}. Repair the original before creating another project; Studio will not replace it.", path.display()))
}
pub fn display(path: &Path) -> String {
    let text = path.to_string_lossy();
    if let Some(unc) = text.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else {
        text.strip_prefix(r"\\?\").unwrap_or(&text).into()
    }
}
pub fn config(root: &Path) -> Result<ProjectConfig, String> {
    let path = root.join(".pinora/project_config.json");
    let bytes = fs::read(&path).map_err(|e| format!("Cannot read {}: {e}", display(&path)))?;
    let mut c: ProjectConfig = serde_json::from_slice(&bytes)
        .map_err(|e| format!("Invalid metadata {}: {e}", display(&path)))?;
    c.id = uuid::Uuid::parse_str(&c.id)
        .map_err(|e| format!("Invalid project UUID: {e}"))?
        .to_string();
    if c.firmware_path.is_empty() || c.ui_path.is_empty() {
        return Err("Firmware and UI paths cannot be empty".into());
    }
    Ok(c)
}
fn registry_root(c: &ProjectConfig) -> Result<Option<PathBuf>, String> {
    let mut access_error = None;
    for hint in [&c.firmware_path, &c.ui_path] {
        let path = Path::new(hint);
        if !path.is_absolute() {
            continue;
        }
        for candidate in path.ancestors().take(30) {
            let path = candidate.join(".pinora/project_config.json");
            match fs::metadata(&path) {
                Ok(m) if m.is_file() => return Ok(Some(candidate.to_path_buf())),
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    access_error = Some(format!("Cannot inspect {}: {e}", display(&path)))
                }
                _ => {}
            }
        }
    }
    if let Some(error) = access_error {
        Err(error)
    } else {
        Ok(None)
    }
}
fn missing(c: &ProjectConfig, why: String) -> Project {
    let root = format!("unresolved:{}", c.firmware_path);
    Project {
        key: format!("{}|{root}", c.id),
        id: c.id.clone(),
        name: c.project_name.clone(),
        root: c.firmware_path.clone(),
        kind: "unknown".into(),
        status: "missing".into(),
        diagnostic: why,
        registered: true,
        workflows: vec![],
        parts: vec![],
        sources: vec![],
        provenance: None,
        app_version: None,
    }
}
pub fn inspect(root: &Path, fallback_id: &str, registered: bool) -> Project {
    let root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let root_text = display(&root);
    let mut project = Project { key: String::new(), id: fallback_id.into(), name: root.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| root_text.clone()), root: root_text, kind: "folder".into(), status: "ready".into(), diagnostic: "Local folder. No supported Pinora metadata detected; organization and opening are available.".into(), registered, workflows: vec![], parts: vec![], sources: vec![], provenance: None, app_version: None };
    match fs::metadata(&root) {
        Err(e) => {
            project.status = if e.kind() == std::io::ErrorKind::NotFound {
                "missing"
            } else {
                "inaccessible"
            }
            .into();
            project.diagnostic = e.to_string();
        }
        Ok(m) if !m.is_dir() => {
            project.status = "invalid".into();
            project.diagnostic = "Location is not a directory".into();
        }
        Ok(_) => {
            let local = root.join(".pinora/project_config.json");
            match local.try_exists() {
                Err(e) => {
                    project.status = "inaccessible".into();
                    project.diagnostic = e.to_string();
                }
                Ok(true) => match config(&root) {
                    Err(e) => {
                        project.status = "invalid".into();
                        project.diagnostic = e;
                    }
                    Ok(c) => {
                        project.id = c.id.clone();
                        project.name = c.project_name.clone();
                        project.kind = "pinora".into();
                        project.diagnostic =
                            "Project identity and local configuration inspected.".into();
                        let firmware = root.join(&c.firmware_path);
                        let ui = root.join(&c.ui_path);
                        let protocol = root.join("protocol");
                        for (kind, label, path, evidence) in [
                            ("firmware", "Firmware", firmware.clone(), "Local ProjectConfig path; Cargo manifest inspected"),
                            ("protocol", "Shared protocol", protocol.clone(), "Conventional protocol/Cargo.toml inspected; relationship declared by Pinora architecture"),
                            ("ui", "Desktop app", ui.clone(), "Local ProjectConfig path; package manifest inspected"),
                        ] {
                            let available = if kind == "ui" { path.join("package.json").is_file() } else { path.join("Cargo.toml").is_file() };
                            project.parts.push(Part { kind: kind.into(), label: label.into(), path: display(&path), available, evidence: evidence.into() });
                        }
                        if !firmware.is_dir() || !ui.is_dir() {
                            project.status = "incomplete".into();
                            project.diagnostic = "Firmware/UI path missing. Legacy absolute metadata may refer to a previous location; inspect local config before retrying.".into();
                        } else if root.join("justfile").is_file() {
                            // A recipe must actually be present, not merely an arbitrary justfile.
                            let recipes =
                                fs::read_to_string(root.join("justfile")).unwrap_or_default();
                            for (action, recipe) in [
                                ("build", "build-firmware"),
                                ("check", "check-all"),
                                ("test", "test"),
                                ("dev", "dev"),
                            ] {
                                if recipes.lines().any(|l| {
                                    l.starts_with(&format!("{recipe}:"))
                                        || l.starts_with(&format!("{recipe} "))
                                }) {
                                    project.workflows.push(action.into());
                                }
                            }
                        }
                        const FAMILIES: &[(&str, &str, Option<&str>)] = &[
                            ("led", "actuators/led.rs", Some("Led")),
                            ("servo", "actuators/servo.rs", Some("servo")),
                            ("stepper", "actuators/stepper.rs", Some("stepper")),
                            ("button", "sensors/button.rs", Some("button")),
                            ("imu", "sensors/imu/mod.rs", Some("imu")),
                            ("rangefinder", "sensors/rangefinder.rs", Some("rangefinder")),
                            (
                                "remote_receiver",
                                "sensors/remote_receiver.rs",
                                Some("remote-receiver"),
                            ),
                            ("rfid", "sensors/rfid.rs", Some("rfid")),
                            ("lidar", "composite/lidar.rs", Some("lidar")),
                            ("joystick", "sensors/joystick.rs", None),
                        ];
                        for (name, relative, ui_name) in FAMILIES {
                            let path = firmware.join("src/modules").join(relative);
                            let ui_path = ui_name
                                .map(|n| ui.join("src/lib/Modules").join(n).join("index.ts"));
                            project.sources.push(SourceFamily {
                                name: (*name).into(),
                                firmware: display(&path),
                                ui: ui_path.as_ref().map(|p| display(p)),
                                available: path.is_file()
                                    && ui_path.as_ref().is_none_or(|p| p.is_file()),
                                declared: c.install_components.iter().any(|n| n == name),
                            });
                        }
                        project.provenance = match fs::read(root.join(".pinora/template.json")) {
                            Ok(bytes) => match serde_json::from_slice(&bytes) {
                                Ok(v) => Some(v),
                                Err(_) => {
                                    project.diagnostic.push_str(" Template provenance is malformed; source/revision unknown.");
                                    None
                                }
                            },
                            Err(_) => None,
                        };
                        project.app_version = fs::read(ui.join("package.json"))
                            .ok()
                            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
                            .and_then(|v| {
                                v.get("version")
                                    .and_then(|x| x.as_str())
                                    .map(str::to_string)
                            });
                    }
                },
                Ok(false) => {}
            }
        }
    }
    #[cfg(windows)]
    let location_key = project.root.to_lowercase();
    #[cfg(not(windows))]
    let location_key = project.root.clone();
    project.key = format!("{}|{}", project.id, location_key);
    project
}
pub fn load(store: &Store) -> Result<Workspace, String> {
    load_at(store, registry_path()?)
}
pub fn load_at(store: &Store, registry: PathBuf) -> Result<Workspace, String> {
    let data = store.read()?;
    let mut projects = vec![];
    let mut registry_error = None;
    match read_registry(&registry) {
        Err(e) => registry_error = Some(e),
        Ok(records) => {
            for mut c in records {
                let canonical_id = uuid::Uuid::parse_str(&c.id).map(|id| id.to_string());
                if let Ok(id) = &canonical_id {
                    c.id = id.clone();
                }
                let p = match registry_root(&c) {
                    Ok(Some(root)) => {
                        let mut p = inspect(&root, &c.id, true);
                        if canonical_id.as_ref().ok() != Some(&p.id) {
                            p.status = "identity-mismatch".into();
                            p.diagnostic = "Registry and local project UUID differ. No workflow will start. Inspect both records; Studio has not modified either.".into();
                            p.workflows.clear();
                        }
                        p
                    }
                    Ok(None) => {
                        let mut p = missing(&c, "Could not verify a metadata root from registry paths. Location may be moved or missing. Open its current folder to add a Studio association; CLI registration is unchanged.".into());
                        if canonical_id.is_err() {
                            p.status = "invalid".into();
                            p.diagnostic = "Registry record contains an invalid UUID. Original record preserved; inspect it before retrying.".into();
                        }
                        p
                    }
                    Err(error) => {
                        let mut p = missing(&c, error);
                        p.status = "inaccessible".into();
                        p
                    }
                };
                if !projects.iter().any(|old: &Project| old.key == p.key) {
                    projects.push(p);
                }
            }
        }
    }
    for entry in &data.catalog {
        let p = inspect(Path::new(&entry.root), &entry.id, false);
        if !projects.iter().any(|old| old.key == p.key) {
            projects.push(p);
        }
    }
    let mut counts = HashMap::new();
    for p in &projects {
        *counts.entry(p.id.clone()).or_insert(0) += 1;
    }
    for p in &mut projects {
        if counts[&p.id] > 1 {
            p.diagnostic.push_str(" Multiple locations share this UUID and may share a firmware target. Jobs remain serialized; verify which copy you intend to use.");
            if p.status == "ready" {
                p.status = "duplicate".into();
            }
        }
    }
    projects.sort_by_key(|p| p.name.to_lowercase());
    Ok(Workspace {
        projects,
        registry_path: display(&registry),
        registry_error,
        store_path: display(&store.path),
        store: data,
    })
}
pub fn name_error(name: &str) -> Option<&'static str> {
    if !(3..=100).contains(&name.len()) {
        return Some("Use 3–100 ASCII letters, digits or underscores.");
    }
    if !name.as_bytes()[0].is_ascii_alphabetic()
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Some("Start with an ASCII letter; use only letters, digits and underscores.");
    }
    let upper = name.to_ascii_uppercase();
    if ["CON", "PRN", "AUX", "NUL"].contains(&upper.as_str())
        || (upper.len() == 4
            && (upper.starts_with("COM") || upper.starts_with("LPT"))
            && matches!(upper.as_bytes()[3], b'1'..=b'9'))
    {
        return Some("This is a reserved Windows device name.");
    }
    None
}
