use crate::{
    config::{display_path, location_key, registry_path},
    error::{StudioError, StudioResult},
    models::*,
    services::{
        registry::{
            find_registry_root, modern_registry_path, read_modern_registry, read_registry,
            ModernRegistryEntry,
        },
        template::manifests::{
            is_symlink_or_reparse, parse_cargo_toml, parse_package_json, parse_pinora_toml,
            read_safe_text,
        },
    },
    store::Store,
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    path::{Component as PathComponent, Path, PathBuf},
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

/// Normalized component definition extracted from v1 or v2 `.pinora/project_config.json`.
#[derive(Debug, Clone)]
pub struct NormalizedComponentDef {
    pub role: String,
    pub provider: String,
    pub path: String,
    pub external: bool,
    pub source_provenance: Option<Value>,
}

/// Normalized representation of `.pinora/project_config.json` across schema v1 (legacy flat)
/// and schema v2 (composable component manifest), preserving original schema provenance.
#[derive(Debug, Clone)]
pub struct NormalizedProjectConfig {
    pub schema_version: u32,
    pub metadata_format: String, // "v1_legacy" | "v2_composable"
    pub id: String,
    pub project_name: String,
    pub project_version: Option<String>,
    pub description: Option<String>,
    pub components: BTreeMap<String, NormalizedComponentDef>,
    pub capabilities: BTreeMap<String, bool>,
    pub install_components: Vec<String>,
    pub profile: Option<String>,
    pub workflow_engine: Option<String>,
    pub workflow_defaults: Option<Value>,
    pub source_provenance: Option<Value>,
    pub unknown_fields: Vec<String>,
}

/// Result of attempting to parse `.pinora/project_config.json`, distinguishing unsupported
/// future schema versions from malformed JSON so Studio can report them gracefully.
#[derive(Debug)]
pub enum ProjectConfigRead {
    Parsed(Box<NormalizedProjectConfig>),
    UnsupportedSchema {
        version: u32,
        id: Option<String>,
        project_name: Option<String>,
    },
    Invalid(StudioError),
}

fn validate_internal_component_rel_path(path: &str) -> Result<(), &'static str> {
    let p = Path::new(path);
    if p.as_os_str().is_empty() {
        return Err("Component path cannot be empty");
    }
    if p.is_absolute() {
        return Err("Internal component path must be relative");
    }
    if !p
        .components()
        .all(|c| matches!(c, PathComponent::Normal(_)))
    {
        return Err("Internal component path cannot traverse parent directories");
    }
    Ok(())
}

/// Reads and normalizes `.pinora/project_config.json`, supporting both legacy flat (v1 / omitted)
/// and composable schema-v2 manifests while tolerating unknown fields and reporting unsupported
/// schema versions gracefully. Never modifies the file.
pub fn read_normalized_project_config(root: &Path) -> ProjectConfigRead {
    let path = root.join(".pinora/project_config.json");
    let raw = match read_safe_text(&path) {
        Ok(text) => text,
        Err(err) => {
            return ProjectConfigRead::Invalid(StudioError::discovery(format!(
                "Cannot read {}: {err}",
                display_path(&path)
            )));
        }
    };
    let val: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
            return ProjectConfigRead::Invalid(
                StudioError::serialization(format!(
                    "Invalid metadata {}: {e}",
                    display_path(&path)
                ))
                .with_detail(e),
            );
        }
    };
    let Some(obj) = val.as_object() else {
        return ProjectConfigRead::Invalid(StudioError::serialization(format!(
            "Invalid metadata {}: root must be a JSON object",
            display_path(&path)
        )));
    };

    let schema_opt = obj
        .get("schema_version")
        .and_then(Value::as_u64)
        .map(|v| v as u32);

    match schema_opt {
        None | Some(1) => parse_legacy_v1(obj, &path),
        Some(2) => parse_composable_v2(obj, &path),
        Some(other) => {
            let id = obj
                .get("id")
                .and_then(Value::as_str)
                .and_then(|s| uuid::Uuid::parse_str(s).ok())
                .map(|u| u.to_string());
            let project_name = obj
                .get("project_name")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            ProjectConfigRead::UnsupportedSchema {
                version: other,
                id,
                project_name,
            }
        }
    }
}

fn parse_legacy_v1(obj: &serde_json::Map<String, Value>, path: &Path) -> ProjectConfigRead {
    let config: ProjectConfig = match serde_json::from_value(Value::Object(obj.clone())) {
        Ok(c) => c,
        Err(e) => {
            return ProjectConfigRead::Invalid(
                StudioError::serialization(format!("Invalid metadata {}: {e}", display_path(path)))
                    .with_detail(e),
            );
        }
    };
    let canonical_id = match uuid::Uuid::parse_str(&config.id) {
        Ok(u) => u.to_string(),
        Err(e) => {
            return ProjectConfigRead::Invalid(
                StudioError::discovery(format!("Invalid project UUID: {e}")).with_detail(e),
            );
        }
    };
    if config.firmware_path.is_empty() || config.ui_path.is_empty() {
        return ProjectConfigRead::Invalid(StudioError::discovery(
            "Firmware and UI paths cannot be empty",
        ));
    }

    let mut components = BTreeMap::new();
    let fw_external = Path::new(&config.firmware_path).is_absolute();
    let ui_external = Path::new(&config.ui_path).is_absolute();
    components.insert(
        "firmware".into(),
        NormalizedComponentDef {
            role: "firmware".into(),
            provider: "esp_idf_rust".into(),
            path: config.firmware_path.clone(),
            external: fw_external,
            source_provenance: None,
        },
    );
    components.insert(
        "ui".into(),
        NormalizedComponentDef {
            role: "ui".into(),
            provider: "tauri".into(),
            path: config.ui_path.clone(),
            external: ui_external,
            source_provenance: None,
        },
    );

    let known = [
        "schema_version",
        "project_type",
        "project_name",
        "project_version",
        "firmware_path",
        "ui_path",
        "id",
        "build_command",
        "flash_command",
        "install_components",
    ];
    let unknown_fields = obj
        .keys()
        .filter(|k| !known.contains(&k.as_str()))
        .cloned()
        .collect();

    let project_version = obj
        .get("project_version")
        .and_then(Value::as_str)
        .map(str::to_string);

    ProjectConfigRead::Parsed(Box::new(NormalizedProjectConfig {
        schema_version: 1,
        metadata_format: "v1_legacy".into(),
        id: canonical_id,
        project_name: config.project_name,
        project_version,
        description: None,
        components,
        capabilities: BTreeMap::new(),
        install_components: config.install_components,
        profile: None,
        workflow_engine: Some("legacy-justfile".into()),
        workflow_defaults: None,
        source_provenance: None,
        unknown_fields,
    }))
}

fn parse_composable_v2(obj: &serde_json::Map<String, Value>, path: &Path) -> ProjectConfigRead {
    let project_type = obj
        .get("project_type")
        .and_then(Value::as_str)
        .unwrap_or("");
    if project_type != "pinora" {
        return ProjectConfigRead::Invalid(StudioError::discovery(format!(
            "Invalid v2 metadata {}: project_type must be 'pinora'",
            display_path(path)
        )));
    }
    let raw_id = obj.get("id").and_then(Value::as_str).unwrap_or("");
    let canonical_id = match uuid::Uuid::parse_str(raw_id) {
        Ok(u) => u.to_string(),
        Err(e) => {
            return ProjectConfigRead::Invalid(
                StudioError::discovery(format!("Invalid project UUID: {e}")).with_detail(e),
            );
        }
    };
    let project_name = obj
        .get("project_name")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("")
        .to_string();
    if project_name.is_empty() {
        return ProjectConfigRead::Invalid(StudioError::discovery(
            "Project name cannot be empty in v2 metadata",
        ));
    }

    let Some(comp_obj) = obj.get("components").and_then(Value::as_object) else {
        return ProjectConfigRead::Invalid(StudioError::serialization(format!(
            "Invalid v2 metadata {}: missing components object",
            display_path(path)
        )));
    };

    let mut components = BTreeMap::new();
    for (role, comp_val) in comp_obj {
        let Some(map) = comp_val.as_object() else {
            return ProjectConfigRead::Invalid(StudioError::serialization(format!(
                "Invalid component '{role}' in {}",
                display_path(path)
            )));
        };
        let provider = map
            .get("provider")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("")
            .to_string();
        let comp_path = map
            .get("path")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("")
            .to_string();
        let external = map
            .get("external")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if provider.is_empty() || comp_path.is_empty() {
            return ProjectConfigRead::Invalid(StudioError::discovery(format!(
                "Component '{role}' must declare both provider and path"
            )));
        }
        if external {
            if !Path::new(&comp_path).is_absolute() {
                return ProjectConfigRead::Invalid(StudioError::discovery(format!(
                    "External component '{role}' requires an absolute path"
                )));
            }
        } else if let Err(msg) = validate_internal_component_rel_path(&comp_path) {
            return ProjectConfigRead::Invalid(StudioError::discovery(format!(
                "Component '{role}': {msg}"
            )));
        }
        let source_provenance = map.get("source").cloned();
        components.insert(
            role.clone(),
            NormalizedComponentDef {
                role: role.clone(),
                provider,
                path: comp_path,
                external,
                source_provenance,
            },
        );
    }

    let capabilities = obj
        .get("capabilities")
        .and_then(Value::as_object)
        .map(|m| {
            m.iter()
                .filter_map(|(k, v)| v.as_bool().map(|b| (k.clone(), b)))
                .collect()
        })
        .unwrap_or_default();

    let install_components = obj
        .get("install_components")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();

    let project_version = obj
        .get("project_version")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let description = obj
        .get("description")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let profile = obj
        .get("profile")
        .and_then(Value::as_str)
        .map(str::to_string);
    let workflow_engine = obj
        .get("workflow_engine")
        .and_then(Value::as_str)
        .map(str::to_string);
    let workflow_defaults = obj.get("workflow_defaults").cloned();
    let source_provenance = obj.get("source_provenance").cloned();

    let known = [
        "schema_version",
        "project_type",
        "id",
        "project_name",
        "project_version",
        "description",
        "components",
        "capabilities",
        "modules",
        "workflows",
        "profile",
        "workflow_engine",
        "created_unix_seconds",
        "source_provenance",
        "workflow_defaults",
        "provider_contract",
        "migration_origin",
        "install_components",
        "firmware_path",
        "ui_path",
        "build_command",
        "flash_command",
    ];
    let unknown_fields = obj
        .keys()
        .filter(|k| !known.contains(&k.as_str()))
        .cloned()
        .collect();

    ProjectConfigRead::Parsed(Box::new(NormalizedProjectConfig {
        schema_version: 2,
        metadata_format: "v2_composable".into(),
        id: canonical_id,
        project_name,
        project_version,
        description,
        components,
        capabilities,
        install_components,
        profile,
        workflow_engine,
        workflow_defaults,
        source_provenance,
        unknown_fields,
    }))
}

/// Reads and validates a project's local `.pinora/project_config.json`, projecting schema v2
/// cleanly to the legacy `ProjectConfig` view for backward compatibility with existing callers.
pub fn read_project_config(root: &Path) -> StudioResult<ProjectConfig> {
    match read_normalized_project_config(root) {
        ProjectConfigRead::Parsed(norm) => Ok(ProjectConfig {
            project_name: norm.project_name,
            firmware_path: norm
                .components
                .get("firmware")
                .map(|c| c.path.clone())
                .unwrap_or_default(),
            ui_path: norm
                .components
                .get("ui")
                .map(|c| c.path.clone())
                .unwrap_or_default(),
            id: norm.id,
            build_command: "just build-firmware".into(),
            flash_command: "just flash".into(),
            install_components: norm.install_components,
        }),
        ProjectConfigRead::UnsupportedSchema { version, .. } => Err(StudioError::discovery(
            format!("Unsupported project schema_version {version}"),
        )),
        ProjectConfigRead::Invalid(err) => Err(err),
    }
}

/// Lightweight, zero-subprocess `.git` check for portfolio summaries.
/// Full local Git status/history is loaded lazily via `services::git` on the Project Workspace.
fn quick_git_hint(root: &Path) -> (bool, Option<String>) {
    let git_entry = root.join(".git");
    let Ok(meta) = fs::symlink_metadata(&git_entry) else {
        return (false, None);
    };
    if is_symlink_or_reparse(&meta) {
        return (false, None);
    }
    if meta.is_dir() {
        let head = read_safe_text(&git_entry.join("HEAD")).ok();
        let branch = head.and_then(|raw| parse_git_head_branch(&raw));
        return (true, branch);
    }
    if meta.is_file() {
        // Worktree or submodule `.git` file pointing to gitdir.
        return (true, None);
    }
    (false, None)
}

fn parse_git_head_branch(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("ref: refs/heads/") {
        return Some(rest.to_string());
    }
    if let Some(rest) = trimmed.strip_prefix("ref: ") {
        return Some(rest.to_string());
    }
    if trimmed.len() >= 7 && trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some(format!("detached@{}", &trimmed[..7]));
    }
    None
}

fn framework_label(provider: &str) -> &'static str {
    match provider {
        "esp_idf_rust" => "ESP-IDF Rust",
        "rust" => "Rust Library",
        "gpui" => "GPUI (gpui-kit)",
        "tauri" => "Tauri 2 + React",
        "legacy_template" => "Legacy Monolithic Template",
        "gpui_template" => "GPUI Template",
        _ => "Custom Component",
    }
}

fn role_label(role: &str, provider: &str) -> String {
    match (role, provider) {
        ("firmware", _) => "Firmware".into(),
        ("protocol", _) => "Shared protocol".into(),
        ("ui", "gpui") => "Desktop app (GPUI)".into(),
        ("ui", "tauri") => "Desktop app (Tauri)".into(),
        ("ui", _) => "Desktop app".into(),
        _ => {
            let mut chars = role.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => "Component".into(),
            }
        }
    }
}

/// Checks whether a directory satisfies the manifest evidence for a given provider
/// and returns `(available, detected_version, resolved_provider_override, evidence)`.
fn probe_component_dir(
    dir: &Path,
    role: &str,
    declared_provider: &str,
) -> (bool, Option<String>, String, String) {
    if !dir.is_dir() {
        return (
            false,
            None,
            declared_provider.to_string(),
            "Declared component directory is missing on disk".into(),
        );
    }
    if let Ok(meta) = fs::symlink_metadata(dir) {
        if is_symlink_or_reparse(&meta) {
            return (
                false,
                None,
                declared_provider.to_string(),
                "Blocked symlink or directory junction".into(),
            );
        }
    }

    match declared_provider {
        "gpui" => {
            let cargo_path = dir.join("Cargo.toml");
            if cargo_path.is_file() {
                let cargo = parse_cargo_toml(&cargo_path);
                let has_gpui_kit = cargo.dependencies.iter().any(|d| d == "gpui-kit");
                let evidence = if has_gpui_kit {
                    "Cargo.toml inspected (gpui-kit dependency verified)"
                } else {
                    "Cargo.toml inspected (warning: gpui-kit dependency missing)"
                };
                return (cargo.valid, cargo.version, "gpui".into(), evidence.into());
            }
            (
                false,
                None,
                "gpui".into(),
                "Missing Cargo.toml for GPUI provider".into(),
            )
        }
        "tauri" => {
            let pkg_path = dir.join("package.json");
            let tauri_cargo = dir.join("src-tauri/Cargo.toml");
            if pkg_path.is_file() {
                let pkg = parse_package_json(&pkg_path);
                let evidence = if tauri_cargo.is_file() {
                    "package.json and src-tauri/Cargo.toml inspected"
                } else {
                    "package.json inspected (src-tauri/Cargo.toml not present)"
                };
                return (pkg.valid, pkg.version, "tauri".into(), evidence.into());
            }
            // Fallback detection if a legacy config points `ui` at a GPUI crate directory.
            let cargo_path = dir.join("Cargo.toml");
            if cargo_path.is_file() {
                let cargo = parse_cargo_toml(&cargo_path);
                if cargo.valid && cargo.dependencies.iter().any(|d| d == "gpui-kit") {
                    return (
                        true,
                        cargo.version,
                        "gpui".into(),
                        "Detected GPUI Cargo.toml (gpui-kit) at declared UI path".into(),
                    );
                }
            }
            (
                false,
                None,
                "tauri".into(),
                "Missing package.json for Tauri UI provider".into(),
            )
        }
        "esp_idf_rust" => {
            let cargo_path = dir.join("Cargo.toml");
            if cargo_path.is_file() {
                let cargo = parse_cargo_toml(&cargo_path);
                return (
                    cargo.valid,
                    cargo.version,
                    "esp_idf_rust".into(),
                    "Cargo.toml inspected for ESP-IDF Rust firmware".into(),
                );
            }
            (
                false,
                None,
                "esp_idf_rust".into(),
                "Missing Cargo.toml for ESP-IDF Rust firmware".into(),
            )
        }
        "rust" => {
            let cargo_path = dir.join("Cargo.toml");
            if cargo_path.is_file() {
                let cargo = parse_cargo_toml(&cargo_path);
                return (
                    cargo.valid,
                    cargo.version,
                    "rust".into(),
                    "Cargo.toml inspected for Rust protocol crate".into(),
                );
            }
            (
                false,
                None,
                "rust".into(),
                "Missing Cargo.toml for Rust provider".into(),
            )
        }
        other => {
            if dir.join("Cargo.toml").is_file() {
                let cargo = parse_cargo_toml(&dir.join("Cargo.toml"));
                return (
                    cargo.valid,
                    cargo.version,
                    other.to_string(),
                    format!("Cargo.toml inspected for {role} ({other})"),
                );
            }
            if dir.join("package.json").is_file() {
                let pkg = parse_package_json(&dir.join("package.json"));
                return (
                    pkg.valid,
                    pkg.version,
                    other.to_string(),
                    format!("package.json inspected for {role} ({other})"),
                );
            }
            (
                true,
                None,
                other.to_string(),
                format!("Directory present for {role} ({other})"),
            )
        }
    }
}

fn missing_legacy_project(config: &ProjectConfig, diagnostic: String) -> Project {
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
        metadata_format: "missing".into(),
        registry_sources: vec!["legacy_registry".into()],
        ui_variant: "none".into(),
        compatibility: "unknown".into(),
        diagnostic_count: 1,
        ..Default::default()
    }
}

fn missing_modern_project(entry: &ModernRegistryEntry, diagnostic: String) -> Project {
    let root_text = display_path(&entry.root);
    let loc_key = location_key(&root_text);
    let name = entry
        .root
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| root_text.clone());
    Project {
        key: format!("{}|{loc_key}", entry.id),
        id: entry.id.clone(),
        name,
        root: root_text,
        kind: "unknown".into(),
        status: "missing".into(),
        diagnostic,
        registered: true,
        metadata_format: "missing".into(),
        registry_sources: vec!["modern_index".into()],
        ui_variant: "none".into(),
        compatibility: "unknown".into(),
        diagnostic_count: 1,
        ..Default::default()
    }
}

/// Inspects a directory on disk to determine whether it is a valid Pinora project (schema v1 or v2)
/// or a generic local folder, along with its components, workflows, source families, provenance,
/// `pinora.toml` metadata, lightweight Git hint, and desktop application version.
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
        metadata_format: "folder".into(),
        registry_sources: if registered {
            vec!["legacy_registry".into()]
        } else {
            vec!["studio_catalog".into()]
        },
        ui_variant: "none".into(),
        compatibility: "unknown".into(),
        ..Default::default()
    };

    match fs::metadata(&root) {
        Err(e) => {
            project.status = if e.kind() == std::io::ErrorKind::NotFound {
                "missing"
            } else {
                "inaccessible"
            }
            .into();
            project.metadata_format = "missing".into();
            project.diagnostic = e.to_string();
            project.diagnostic_count = 1;
        }
        Ok(m) if !m.is_dir() => {
            project.status = "invalid".into();
            project.metadata_format = "invalid".into();
            project.diagnostic = "Location is not a directory".into();
            project.diagnostic_count = 1;
        }
        Ok(_) => {
            let (has_git, git_branch) = quick_git_hint(&root);
            project.has_git = has_git;
            project.git_branch = git_branch;
            inspect_directory_contents(&root, &mut project);
        }
    }

    let loc_key = location_key(&project.root);
    project.key = format!("{}|{loc_key}", project.id);
    project
}

fn inspect_directory_contents(root: &Path, project: &mut Project) {
    let (toml_info, _) = parse_pinora_toml(root);
    project.has_pinora_toml = toml_info.status != "missing";
    if project.project_version.is_none() {
        project.project_version = toml_info.project_version.clone();
    }

    let local = root.join(".pinora/project_config.json");
    match local.try_exists() {
        Err(e) => {
            project.status = "inaccessible".into();
            project.metadata_format = "invalid".into();
            project.diagnostic = e.to_string();
            project.diagnostic_count += 1;
        }
        Ok(false) => {
            if project.has_pinora_toml {
                project.diagnostic = "Contains pinora.toml without .pinora/project_config.json. Inspect or initialize with Pinora CLI.".into();
            }
        }
        Ok(true) => match read_normalized_project_config(root) {
            ProjectConfigRead::Invalid(e) => {
                project.status = "invalid".into();
                project.metadata_format = "invalid".into();
                project.compatibility = "incompatible".into();
                project.diagnostic = e.to_string();
                project.diagnostic_count += 1;
            }
            ProjectConfigRead::UnsupportedSchema {
                version,
                id,
                project_name,
            } => {
                if let Some(uid) = id {
                    project.id = uid;
                }
                if let Some(name) = project_name {
                    project.name = name;
                }
                project.kind = "pinora".into();
                project.schema_version = Some(version);
                project.metadata_format = "unsupported_schema".into();
                project.status = "invalid".into();
                project.compatibility = "incompatible".into();
                project.diagnostic = format!(
                    "Unsupported .pinora/project_config.json schema_version {version}. Original metadata preserved untouched."
                );
                project.diagnostic_count += 1;
            }
            ProjectConfigRead::Parsed(config) => {
                populate_pinora_project(root, &config, &toml_info, project);
            }
        },
    }
}

fn populate_pinora_project(
    root: &Path,
    config: &NormalizedProjectConfig,
    toml_info: &crate::template_models::TemplateManifestInfo,
    project: &mut Project,
) {
    project.id = config.id.clone();
    project.name = config.project_name.clone();
    project.kind = "pinora".into();
    project.schema_version = Some(config.schema_version);
    project.metadata_format = config.metadata_format.clone();
    project.profile = config.profile.clone();
    project.workflow_engine = config.workflow_engine.clone();
    if let Some(ver) = &config.project_version {
        project.project_version = Some(ver.clone());
    } else if let Some(ver) = &toml_info.project_version {
        project.project_version = Some(ver.clone());
    }
    project.diagnostic = if config.schema_version == 2 {
        "Schema v2 composable project configuration inspected.".into()
    } else {
        "Project identity and local configuration inspected.".into()
    };

    let mut diag_notes: Vec<String> = Vec::new();
    let mut seen_paths: BTreeSet<String> = BTreeSet::new();
    let mut ui_providers_found: BTreeSet<String> = BTreeSet::new();
    let mut missing_declared = false;

    // 1. Inspect declared components from `.pinora/project_config.json` (v1 or v2).
    for (role, def) in &config.components {
        let dir = if def.external {
            PathBuf::from(&def.path)
        } else {
            root.join(&def.path)
        };
        let norm_loc = location_key(&display_path(&dir));
        seen_paths.insert(norm_loc);

        let (available, version, effective_provider, evidence) =
            probe_component_dir(&dir, role, &def.provider);
        if !available {
            missing_declared = true;
            diag_notes.push(format!(
                "Declared {role} component ({}) is missing or incomplete.",
                def.path
            ));
        }
        if role == "ui" && available {
            ui_providers_found.insert(effective_provider.clone());
            if project.app_version.is_none() {
                project.app_version = version.clone();
            }
        }
        project
            .component_providers
            .insert(role.clone(), effective_provider.clone());

        let origin = if def.external {
            "external"
        } else if available {
            "declared_and_found"
        } else {
            "declared_missing"
        };

        project.parts.push(Part {
            kind: role.clone(),
            label: role_label(role, &effective_provider),
            path: display_path(&dir),
            available,
            evidence,
            provider: Some(effective_provider.clone()),
            framework: Some(framework_label(&effective_provider).into()),
            origin: origin.into(),
            version,
            external: def.external,
        });
    }

    // 2. Bounded conventional discovery for undeclared components (protocol, UI_GPUI, UI, Firmware).
    let conventional_candidates = [
        ("protocol", "protocol", "rust"),
        ("ui", "UI_GPUI", "gpui"),
        ("ui", "UI", "tauri"),
        ("firmware", "Firmware", "esp_idf_rust"),
    ];
    for (role, rel, expected_provider) in conventional_candidates {
        let dir = root.join(rel);
        let loc = location_key(&display_path(&dir));
        if seen_paths.contains(&loc) {
            continue;
        }
        if role == "protocol" {
            // Preserve Phase 00–07 behavior: always list conventional protocol slot for legacy projects
            // when not explicitly declared in v2, or when directory exists.
            let should_include = config.schema_version == 1 || dir.is_dir();
            if !should_include {
                continue;
            }
            let (available, version, eff_provider, evidence) =
                probe_component_dir(&dir, role, expected_provider);
            if available {
                project
                    .component_providers
                    .entry(role.into())
                    .or_insert_with(|| eff_provider.clone());
            }
            project.parts.push(Part {
                kind: role.into(),
                label: "Shared protocol".into(),
                path: display_path(&dir),
                available,
                evidence: if available {
                    "Conventional protocol/Cargo.toml inspected; relationship declared by Pinora architecture".into()
                } else {
                    evidence
                },
                provider: Some(eff_provider.clone()),
                framework: Some(framework_label(&eff_provider).into()),
                origin: if available {
                    "discovered_only"
                } else {
                    "declared_missing"
                }
                .into(),
                version,
                external: false,
            });
            seen_paths.insert(loc);
            continue;
        }
        if !dir.is_dir() {
            continue;
        }
        let (available, version, eff_provider, evidence) =
            probe_component_dir(&dir, role, expected_provider);
        if available {
            if role == "ui" {
                ui_providers_found.insert(eff_provider.clone());
                if project.app_version.is_none() {
                    project.app_version = version.clone();
                }
            }
            project
                .component_providers
                .entry(role.into())
                .or_insert_with(|| eff_provider.clone());
            let extra_kind = if project.parts.iter().any(|p| p.kind == role) {
                format!("{role}_{eff_provider}")
            } else {
                role.into()
            };
            diag_notes.push(format!(
                "Discovered undeclared {eff_provider} component at `{rel}`."
            ));
            project.parts.push(Part {
                kind: extra_kind,
                label: format!("{} (discovered)", role_label(role, &eff_provider)),
                path: display_path(&dir),
                available: true,
                evidence,
                provider: Some(eff_provider.clone()),
                framework: Some(framework_label(&eff_provider).into()),
                origin: "discovered_only".into(),
                version,
                external: false,
            });
            seen_paths.insert(loc);
        }
    }

    // Determine desktop UI variant summary.
    project.ui_variant = match (
        ui_providers_found.contains("gpui"),
        ui_providers_found.contains("tauri"),
    ) {
        (true, true) => "multi".into(),
        (true, false) => "gpui".into(),
        (false, true) => "tauri".into(),
        (false, false) => {
            if let Some(ui_def) = config.components.get("ui") {
                ui_def.provider.clone()
            } else {
                "none".into()
            }
        }
    };

    // Check pinora.toml path discrepancies (if present).
    if toml_info.status == "invalid" {
        diag_notes.push(format!(
            "pinora.toml is invalid: {}",
            toml_info.error.as_deref().unwrap_or("parse error")
        ));
    } else if toml_info.status == "valid" {
        for (role, def) in &config.components {
            if let Some(toml_rel) = toml_info.declared_paths.get(role) {
                let norm_cfg = def.path.replace('\\', "/");
                let norm_toml = toml_rel.replace('\\', "/");
                if !def.external && !norm_cfg.eq_ignore_ascii_case(&norm_toml) {
                    diag_notes.push(format!(
                        "Component '{role}' path mismatch: project_config.json uses '{norm_cfg}' while pinora.toml declares '{norm_toml}'."
                    ));
                }
            }
        }
    }

    // 3. Determine available workflows honestly for both v1 legacy-justfile & v2 providers-v1.
    let is_providers_v1 =
        config.workflow_engine.as_deref() == Some("providers-v1") || config.schema_version == 2;
    let has_firmware = project
        .parts
        .iter()
        .any(|p| p.kind == "firmware" && p.available);
    let has_ui = project
        .parts
        .iter()
        .any(|p| (p.kind == "ui" || p.kind.starts_with("ui_")) && p.available);
    let has_protocol = project
        .parts
        .iter()
        .any(|p| p.kind == "protocol" && p.available);

    if missing_declared {
        project.status = "incomplete".into();
        if config.schema_version == 1 {
            project.diagnostic = "Firmware/UI path missing. Legacy absolute metadata may refer to a previous location; inspect local config before retrying.".into();
        } else {
            project.diagnostic = diag_notes.join(" ");
        }
    } else if is_providers_v1 && !config.components.is_empty() {
        // Providers-v1 workflow eligibility matching `pinora_cli/src/providers.rs`.
        if has_firmware || has_ui || has_protocol {
            project.workflows.push("build".into());
            project.workflows.push("check".into());
        }
        let has_fw_host_tests = root.join("tests/firmware-host/Cargo.toml").is_file();
        if has_ui || has_protocol || (has_firmware && has_fw_host_tests) {
            project.workflows.push("test".into());
        }
        if has_ui {
            project.workflows.push("dev".into());
        }
    } else if root.join("justfile").is_file() {
        let recipes = read_safe_text(&root.join("justfile")).unwrap_or_default();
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

    // 4. Inspect module source families when a firmware component exists.
    if let Some(fw_part) = project.parts.iter().find(|p| p.kind == "firmware") {
        let firmware_dir = PathBuf::from(&fw_part.path);
        let ui_part = project.parts.iter().find(|p| p.kind == "ui");
        let ui_is_tauri = ui_part
            .and_then(|p| p.provider.as_deref())
            .is_some_and(|prov| prov == "tauri");
        let ui_dir = ui_part.map(|p| PathBuf::from(&p.path));

        for (name, relative, ui_name) in KNOWN_SOURCE_FAMILIES {
            let fw_mod = firmware_dir.join("src/modules").join(relative);
            let ui_mod = if ui_is_tauri {
                ui_dir.as_ref().and_then(|u| {
                    ui_name.map(|n| u.join("src/lib/Modules").join(n).join("index.ts"))
                })
            } else {
                None
            };
            project.sources.push(SourceFamily {
                name: (*name).into(),
                firmware: display_path(&fw_mod),
                ui: ui_mod.as_ref().map(|p| display_path(p)),
                available: fw_mod.is_file() && ui_mod.as_ref().is_none_or(|p| p.is_file()),
                declared: config.install_components.iter().any(|n| n == name),
            });
        }
    }

    // 5. Template provenance (`.pinora/template.json` — legacy & v2 formats).
    project.provenance = match read_safe_text(&root.join(".pinora/template.json")) {
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(v) => Some(v),
            Err(_) => {
                diag_notes
                    .push("Template provenance is malformed; source/revision unknown.".into());
                project
                    .diagnostic
                    .push_str(" Template provenance is malformed; source/revision unknown.");
                None
            }
        },
        Err(_) => config.source_provenance.clone(),
    };

    if project.app_version.is_none() {
        if let Some(ui_part) = project.parts.iter().find(|p| p.kind == "ui") {
            project.app_version = ui_part.version.clone();
        }
    }

    // 6. Compatibility summary & diagnostic count.
    project.diagnostic_count = diag_notes.len();
    project.compatibility = if project.status == "incomplete" || project.status == "invalid" {
        "incompatible".into()
    } else if !diag_notes.is_empty() {
        "warning".into()
    } else if config.schema_version == 2 {
        "compatible".into()
    } else {
        "legacy".into()
    };
}

/// Loads the complete Studio workspace using both the effective legacy CLI registry
/// (`esp_rust_projects.json`) and modern CLI project index (`projects.json`).
pub fn load_workspace(store: &Store) -> StudioResult<Workspace> {
    let legacy = registry_path()?;
    let modern = modern_registry_path().map(|(_, p)| p).ok();
    load_workspace_at_registries(store, legacy, modern)
}

/// Loads the Studio workspace against an explicit legacy registry file path (also checking a
/// sibling `projects.json` in the same directory when present, matching `PINORA_HOME` layouts).
pub fn load_workspace_at(store: &Store, registry: PathBuf) -> StudioResult<Workspace> {
    let sibling_modern = registry.with_file_name("projects.json");
    load_workspace_at_registries(store, registry, Some(sibling_modern))
}

/// Loads the complete Studio workspace against explicit legacy (`esp_rust_projects.json`)
/// and modern (`projects.json`) registry paths, preserving provenance, honoring CLI precedence
/// (`projects.json` authoritative; `esp_rust_projects.json` legacy projection), and never
/// silently merging projects at different locations.
pub fn load_workspace_at_registries(
    store: &Store,
    legacy_registry: PathBuf,
    modern_registry: Option<PathBuf>,
) -> StudioResult<Workspace> {
    let data = store.read()?;
    let mut projects: Vec<Project> = vec![];
    let mut registry_error = None;
    let mut modern_registry_error = None;
    let mut modern_registry_count = 0usize;
    let mut legacy_registry_count = 0usize;
    let mut unresolved_legacy_count = 0usize;

    // Track authoritative modern index entries by canonical UUID -> location_key to detect conflicts.
    let mut modern_by_id: HashMap<String, (String, String)> = HashMap::new();

    let modern_path_display = modern_registry
        .as_ref()
        .map(|p| display_path(p))
        .unwrap_or_default();

    // 1. Inspect authoritative modern project index (`projects.json`) first.
    if let Some(modern_path) = &modern_registry {
        match read_modern_registry(modern_path) {
            Err(e) => modern_registry_error = Some(e.to_string()),
            Ok(index) => {
                unresolved_legacy_count = index.unresolved_legacy_count;
                modern_registry_count = index.projects.len();
                for entry in index.projects {
                    let canonical_id = uuid::Uuid::parse_str(&entry.id).map(|u| u.to_string());
                    let id_str = canonical_id
                        .as_ref()
                        .cloned()
                        .unwrap_or_else(|_| entry.id.clone());

                    let mut project = if !entry.root.is_absolute() {
                        let mut p = missing_modern_project(
                            &entry,
                            "Modern project index entry contains a non-absolute root path. Original index preserved.".into(),
                        );
                        p.status = "invalid".into();
                        p.compatibility = "incompatible".into();
                        p
                    } else if !entry.root.exists() {
                        missing_modern_project(
                            &entry,
                            "Project directory listed in modern projects.json is missing or moved. CLI registration is unchanged.".into(),
                        )
                    } else {
                        let mut p = inspect_project(&entry.root, &id_str, true);
                        p.registry_sources = vec!["modern_index".into()];
                        if canonical_id.is_err() {
                            p.status = "invalid".into();
                            p.compatibility = "incompatible".into();
                            p.diagnostic = "Modern project index entry contains an invalid UUID. Original record preserved.".into();
                            p.workflows.clear();
                            p.diagnostic_count += 1;
                        } else if canonical_id.as_ref().ok() != Some(&p.id) {
                            p.status = "identity-mismatch".into();
                            p.compatibility = "incompatible".into();
                            p.diagnostic = "Modern project index and local project UUID differ. No workflow will start. Inspect both records; Studio has not modified either.".into();
                            p.workflows.clear();
                            p.diagnostic_count += 1;
                        }
                        p
                    };

                    if canonical_id.is_err() && project.status == "missing" {
                        project.status = "invalid".into();
                        project.compatibility = "incompatible".into();
                        project.diagnostic = "Modern project index entry contains an invalid UUID. Original record preserved.".into();
                    }

                    if let Ok(cid) = &canonical_id {
                        modern_by_id
                            .entry(cid.clone())
                            .or_insert_with(|| (location_key(&project.root), project.root.clone()));
                    }

                    if let Some(existing) = projects.iter_mut().find(|old| old.key == project.key) {
                        if !existing
                            .registry_sources
                            .iter()
                            .any(|s| s == "modern_index")
                        {
                            existing.registry_sources.push("modern_index".into());
                        }
                    } else {
                        projects.push(project);
                    }
                }
            }
        }
    }

    // 2. Inspect legacy compatibility registry (`esp_rust_projects.json`).
    match read_registry(&legacy_registry) {
        Err(e) => registry_error = Some(e.to_string()),
        Ok(records) => {
            legacy_registry_count = records.len();
            for mut record in records {
                let canonical_id = uuid::Uuid::parse_str(&record.id).map(|id| id.to_string());
                if let Ok(id) = &canonical_id {
                    record.id = id.clone();
                }
                let mut project = match find_registry_root(&record) {
                    Ok(Some(root)) => {
                        let mut p = inspect_project(&root, &record.id, true);
                        p.registry_sources = vec!["legacy_registry".into()];
                        if canonical_id.as_ref().ok() != Some(&p.id) {
                            p.status = "identity-mismatch".into();
                            p.compatibility = "incompatible".into();
                            p.diagnostic = "Registry and local project UUID differ. No workflow will start. Inspect both records; Studio has not modified either.".into();
                            p.workflows.clear();
                            p.diagnostic_count += 1;
                        }
                        p
                    }
                    Ok(None) => {
                        let mut p = missing_legacy_project(
                            &record,
                            "Could not verify a metadata root from registry paths. Location may be moved or missing. Open its current folder to add a Studio association; CLI registration is unchanged.".into(),
                        );
                        if canonical_id.is_err() {
                            p.status = "invalid".into();
                            p.compatibility = "incompatible".into();
                            p.diagnostic = "Registry record contains an invalid UUID. Original record preserved; inspect it before retrying.".into();
                        }
                        p
                    }
                    Err(error) => {
                        let mut p = missing_legacy_project(&record, error.to_string());
                        p.status = "inaccessible".into();
                        p
                    }
                };

                // Detect conflict with authoritative modern index for the same UUID at a different path.
                if let Ok(cid) = &canonical_id {
                    if let Some((modern_loc, modern_root)) = modern_by_id.get(cid) {
                        let legacy_loc = location_key(&project.root);
                        if *modern_loc != legacy_loc {
                            let conflict_msg = format!(
                                "Registry conflict: authoritative modern projects.json maps this UUID to '{modern_root}', while legacy esp_rust_projects.json points to '{}'. Both locations are shown independently; Studio has not modified either registry.",
                                project.root
                            );
                            project.registry_conflict = Some(conflict_msg.clone());
                            project.diagnostic.push_str(&format!(" {conflict_msg}"));
                            project.diagnostic_count += 1;
                            if project.compatibility == "compatible"
                                || project.compatibility == "legacy"
                            {
                                project.compatibility = "warning".into();
                            }
                            if let Some(modern_proj) = projects
                                .iter_mut()
                                .find(|p| p.id == *cid && location_key(&p.root) == *modern_loc)
                            {
                                modern_proj.registry_conflict = Some(conflict_msg.clone());
                                modern_proj.diagnostic.push_str(&format!(" {conflict_msg}"));
                                modern_proj.diagnostic_count += 1;
                                if modern_proj.compatibility == "compatible"
                                    || modern_proj.compatibility == "legacy"
                                {
                                    modern_proj.compatibility = "warning".into();
                                }
                            }
                        }
                    }
                }

                if let Some(existing) = projects.iter_mut().find(|old| old.key == project.key) {
                    if !existing
                        .registry_sources
                        .iter()
                        .any(|s| s == "legacy_registry")
                    {
                        existing.registry_sources.push("legacy_registry".into());
                    }
                } else {
                    projects.push(project);
                }
            }
        }
    }

    // 3. Merge Studio-only catalog entries without overwriting CLI-registered records.
    for entry in &data.catalog {
        let mut project = inspect_project(Path::new(&entry.root), &entry.id, false);
        project.registry_sources = vec!["studio_catalog".into()];
        if let Some(existing) = projects.iter_mut().find(|old| old.key == project.key) {
            if !existing
                .registry_sources
                .iter()
                .any(|s| s == "studio_catalog")
            {
                existing.registry_sources.push("studio_catalog".into());
            }
        } else {
            projects.push(project);
        }
    }

    // 4. Flag duplicate UUIDs across distinct locations (never merge copied projects).
    let mut counts: HashMap<String, usize> = HashMap::new();
    for project in &projects {
        *counts.entry(project.id.clone()).or_insert(0) += 1;
    }
    for project in &mut projects {
        if counts[&project.id] > 1 {
            project.diagnostic.push_str(
                " Multiple locations share this UUID and may share a firmware target. Jobs remain serialized; verify which copy you intend to use.",
            );
            project.diagnostic_count += 1;
            if project.status == "ready" {
                project.status = "duplicate".into();
            }
            if project.compatibility == "compatible" || project.compatibility == "legacy" {
                project.compatibility = "warning".into();
            }
        }
    }

    projects.sort_by_key(|p| p.name.to_lowercase());
    Ok(Workspace {
        projects,
        registry_path: display_path(&legacy_registry),
        registry_error,
        modern_registry_path: modern_path_display,
        modern_registry_error,
        modern_registry_count,
        legacy_registry_count,
        unresolved_legacy_count,
        store_path: display_path(&store.path),
        store: data,
    })
}
