use crate::{
    config::{display_path, location_key, registry_path},
    error::{StudioError, StudioResult},
    models::*,
    services::registry::{find_registry_root, read_registry},
    store::Store,
};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

const KNOWN_SOURCE_FAMILIES: &[(&str, &str, Option<&str>)] = &[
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

/// Reads and validates a project's local `.pinora/project_config.json`.
pub fn read_project_config(root: &Path) -> StudioResult<ProjectConfig> {
    let path = root.join(".pinora/project_config.json");
    let bytes = fs::read(&path).map_err(|e| {
        StudioError::discovery(format!("Cannot read {}: {e}", display_path(&path))).with_detail(e)
    })?;
    let mut config: ProjectConfig = serde_json::from_slice(&bytes).map_err(|e| {
        StudioError::serialization(format!("Invalid metadata {}: {e}", display_path(&path)))
            .with_detail(e)
    })?;
    config.id = uuid::Uuid::parse_str(&config.id)
        .map_err(|e| StudioError::discovery(format!("Invalid project UUID: {e}")).with_detail(e))?
        .to_string();
    if config.firmware_path.is_empty() || config.ui_path.is_empty() {
        return Err(StudioError::discovery(
            "Firmware and UI paths cannot be empty",
        ));
    }
    Ok(config)
}

fn missing_project(config: &ProjectConfig, diagnostic: String) -> Project {
    let root = format!("unresolved:{}", config.firmware_path);
    Project {
        key: format!("{}|{root}", config.id),
        id: config.id.clone(),
        name: config.project_name.clone(),
        root: config.firmware_path.clone(),
        kind: "unknown".into(),
        status: "missing".into(),
        diagnostic,
        registered: true,
        workflows: vec![],
        parts: vec![],
        sources: vec![],
        provenance: None,
        app_version: None,
    }
}

/// Inspects a directory on disk to determine whether it is a valid Pinora project
/// or a generic local folder, along with its parts, workflows, source families,
/// provenance, and desktop application version.
pub fn inspect_project(root: &Path, fallback_id: &str, registered: bool) -> Project {
    let root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let root_text = display_path(&root);
    let mut project = Project {
        key: String::new(),
        id: fallback_id.into(),
        name: root
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| root_text.clone()),
        root: root_text,
        kind: "folder".into(),
        status: "ready".into(),
        diagnostic:
            "Local folder. No supported Pinora metadata detected; organization and opening are available."
                .into(),
        registered,
        workflows: vec![],
        parts: vec![],
        sources: vec![],
        provenance: None,
        app_version: None,
    };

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
            inspect_directory_contents(&root, &mut project);
        }
    }

    let loc_key = location_key(&project.root);
    project.key = format!("{}|{loc_key}", project.id);
    project
}

fn inspect_directory_contents(root: &Path, project: &mut Project) {
    let local = root.join(".pinora/project_config.json");
    match local.try_exists() {
        Err(e) => {
            project.status = "inaccessible".into();
            project.diagnostic = e.to_string();
        }
        Ok(false) => {}
        Ok(true) => match read_project_config(root) {
            Err(e) => {
                project.status = "invalid".into();
                project.diagnostic = e.to_string();
            }
            Ok(config) => populate_pinora_project(root, &config, project),
        },
    }
}

fn populate_pinora_project(root: &Path, config: &ProjectConfig, project: &mut Project) {
    project.id = config.id.clone();
    project.name = config.project_name.clone();
    project.kind = "pinora".into();
    project.diagnostic = "Project identity and local configuration inspected.".into();

    let firmware = root.join(&config.firmware_path);
    let ui = root.join(&config.ui_path);
    let protocol = root.join("protocol");

    for (kind, label, path, evidence) in [
        (
            "firmware",
            "Firmware",
            firmware.clone(),
            "Local ProjectConfig path; Cargo manifest inspected",
        ),
        (
            "protocol",
            "Shared protocol",
            protocol.clone(),
            "Conventional protocol/Cargo.toml inspected; relationship declared by Pinora architecture",
        ),
        (
            "ui",
            "Desktop app",
            ui.clone(),
            "Local ProjectConfig path; package manifest inspected",
        ),
    ] {
        let available = if kind == "ui" {
            path.join("package.json").is_file()
        } else {
            path.join("Cargo.toml").is_file()
        };
        project.parts.push(Part {
            kind: kind.into(),
            label: label.into(),
            path: display_path(&path),
            available,
            evidence: evidence.into(),
        });
    }

    if !firmware.is_dir() || !ui.is_dir() {
        project.status = "incomplete".into();
        project.diagnostic = "Firmware/UI path missing. Legacy absolute metadata may refer to a previous location; inspect local config before retrying.".into();
    } else if root.join("justfile").is_file() {
        // Require actual recipe declarations rather than assuming any justfile supports workflows.
        let recipes = fs::read_to_string(root.join("justfile")).unwrap_or_default();
        for (action, recipe) in [
            ("build", "build-firmware"),
            ("check", "check-all"),
            ("test", "test"),
            ("dev", "dev"),
        ] {
            if recipes.lines().any(|l| {
                l.starts_with(&format!("{recipe}:")) || l.starts_with(&format!("{recipe} "))
            }) {
                project.workflows.push(action.into());
            }
        }
    }

    for (name, relative, ui_name) in KNOWN_SOURCE_FAMILIES {
        let path = firmware.join("src/modules").join(relative);
        let ui_path = ui_name.map(|n| ui.join("src/lib/Modules").join(n).join("index.ts"));
        project.sources.push(SourceFamily {
            name: (*name).into(),
            firmware: display_path(&path),
            ui: ui_path.as_ref().map(|p| display_path(p)),
            available: path.is_file() && ui_path.as_ref().is_none_or(|p| p.is_file()),
            declared: config.install_components.iter().any(|n| n == name),
        });
    }

    project.provenance = match fs::read(root.join(".pinora/template.json")) {
        Ok(bytes) => match serde_json::from_slice(&bytes) {
            Ok(v) => Some(v),
            Err(_) => {
                project
                    .diagnostic
                    .push_str(" Template provenance is malformed; source/revision unknown.");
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

/// Loads the complete Studio workspace using the effective CLI registry path.
pub fn load_workspace(store: &Store) -> StudioResult<Workspace> {
    load_workspace_at(store, registry_path()?)
}

/// Loads the complete Studio workspace against an explicit registry file path.
pub fn load_workspace_at(store: &Store, registry: PathBuf) -> StudioResult<Workspace> {
    let data = store.read()?;
    let mut projects = vec![];
    let mut registry_error = None;

    match read_registry(&registry) {
        Err(e) => registry_error = Some(e.to_string()),
        Ok(records) => {
            for mut record in records {
                let canonical_id = uuid::Uuid::parse_str(&record.id).map(|id| id.to_string());
                if let Ok(id) = &canonical_id {
                    record.id = id.clone();
                }
                let project = match find_registry_root(&record) {
                    Ok(Some(root)) => {
                        let mut p = inspect_project(&root, &record.id, true);
                        if canonical_id.as_ref().ok() != Some(&p.id) {
                            p.status = "identity-mismatch".into();
                            p.diagnostic = "Registry and local project UUID differ. No workflow will start. Inspect both records; Studio has not modified either.".into();
                            p.workflows.clear();
                        }
                        p
                    }
                    Ok(None) => {
                        let mut p = missing_project(
                            &record,
                            "Could not verify a metadata root from registry paths. Location may be moved or missing. Open its current folder to add a Studio association; CLI registration is unchanged.".into(),
                        );
                        if canonical_id.is_err() {
                            p.status = "invalid".into();
                            p.diagnostic = "Registry record contains an invalid UUID. Original record preserved; inspect it before retrying.".into();
                        }
                        p
                    }
                    Err(error) => {
                        let mut p = missing_project(&record, error.to_string());
                        p.status = "inaccessible".into();
                        p
                    }
                };
                if !projects.iter().any(|old: &Project| old.key == project.key) {
                    projects.push(project);
                }
            }
        }
    }

    for entry in &data.catalog {
        let project = inspect_project(Path::new(&entry.root), &entry.id, false);
        if !projects.iter().any(|old| old.key == project.key) {
            projects.push(project);
        }
    }

    let mut counts = HashMap::new();
    for project in &projects {
        *counts.entry(project.id.clone()).or_insert(0) += 1;
    }
    for project in &mut projects {
        if counts[&project.id] > 1 {
            project.diagnostic.push_str(
                " Multiple locations share this UUID and may share a firmware target. Jobs remain serialized; verify which copy you intend to use.",
            );
            if project.status == "ready" {
                project.status = "duplicate".into();
            }
        }
    }

    projects.sort_by_key(|p| p.name.to_lowercase());
    Ok(Workspace {
        projects,
        registry_path: display_path(&registry),
        registry_error,
        store_path: display_path(&store.path),
        store: data,
    })
}
