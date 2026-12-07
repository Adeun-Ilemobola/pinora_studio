use crate::template_models::{ConfigFileInspection, TemplateManifestInfo};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

/// Maximum manifest/config file size read into memory (256 KiB).
pub const MAX_MANIFEST_BYTES: u64 = 256 * 1024;

/// Returns true if the filesystem entry is a symbolic link or Windows reparse point (junction).
pub fn is_symlink_or_reparse(meta: &fs::Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    false
}

/// Directories excluded from bounded Template component traversal.
pub fn is_excluded_dir_name(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        ".git"
            | "target"
            | "node_modules"
            | "dist"
            | "dist-ssr"
            | ".embuild"
            | ".vite"
            | "gen"
            | ".idea"
            | ".vscode"
            | ".cache"
            | "artifacts"
            | "build"
    )
}

/// Files that may hold local credentials, private keys, or unrelated personal data and must
/// never be read or opened through Template inspection.
pub fn is_sensitive_file_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == ".env"
        || lower.starts_with(".env.")
        || lower.ends_with(".key")
        || lower.ends_with(".pem")
        || lower.ends_with(".p12")
        || lower.ends_with(".pfx")
        || lower.ends_with(".local")
        || lower == "device-keys.json"
        || lower == "wifi_config.rs"
        || lower == "credentials.json"
        || lower == "secrets.toml"
        || lower == "secrets.json"
}

/// Safely resolves a relative path inside `canonical_root`, rejecting traversal (`..`),
/// symlinks/junctions along the path, sensitive files, or any escape outside `canonical_root`.
pub fn safe_resolve_within(canonical_root: &Path, relative: &str) -> Result<PathBuf, &'static str> {
    let normalized = relative.replace('\\', "/");
    let trimmed = normalized.trim().trim_start_matches('/');
    if trimmed.is_empty() || trimmed == "." {
        return Ok(canonical_root.to_path_buf());
    }
    let mut current = canonical_root.to_path_buf();
    for segment in trimmed.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." || segment.contains(':') || segment.contains('\0') {
            return Err("Path traversal or absolute segment is not allowed");
        }
        if is_sensitive_file_name(segment) {
            return Err("Sensitive credential or local secret files cannot be accessed");
        }
        current.push(segment);
        let meta = fs::symlink_metadata(&current).map_err(|_| "Target path does not exist")?;
        if is_symlink_or_reparse(&meta) {
            return Err("Symbolic links and directory junctions are blocked for boundary safety");
        }
    }
    let canonical = fs::canonicalize(&current).map_err(|_| "Target path cannot be resolved")?;
    if !canonical.starts_with(canonical_root) {
        return Err("Resolved path escapes the configured Template root");
    }
    Ok(canonical)
}

/// Reads a UTF-8 file safely within `MAX_MANIFEST_BYTES`, refusing symlinks and sensitive files.
pub fn read_safe_text(path: &Path) -> Result<String, String> {
    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
        if is_sensitive_file_name(name) {
            return Err("Blocked sensitive file".into());
        }
    }
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if is_symlink_or_reparse(&meta) {
        return Err("Blocked symbolic link or directory junction".into());
    }
    if !meta.is_file() {
        return Err("Target is not a regular file".into());
    }
    if meta.len() > MAX_MANIFEST_BYTES {
        return Err(format!(
            "File exceeds {} KiB inspection limit",
            MAX_MANIFEST_BYTES / 1024
        ));
    }
    fs::read_to_string(path).map_err(|e| e.to_string())
}

pub fn normalize_rel_path(rel: &str) -> String {
    rel.replace('\\', "/")
        .trim()
        .trim_start_matches("./")
        .trim_end_matches('/')
        .to_string()
}

pub fn parse_pinora_toml(root: &Path) -> (TemplateManifestInfo, ConfigFileInspection) {
    let rel = "pinora.toml".to_string();
    let path = root.join(&rel);
    if !path.exists() {
        return (
            TemplateManifestInfo {
                status: "missing".into(),
                relative_path: rel.clone(),
                schema_version: None,
                project_name: None,
                project_version: None,
                declared_paths: BTreeMap::new(),
                ui_config: BTreeMap::new(),
                firmware_config: BTreeMap::new(),
                protocol_config: BTreeMap::new(),
                extra_fields: vec![],
                error: None,
            },
            ConfigFileInspection {
                id: "cfg:pinora.toml".into(),
                name: "pinora.toml".into(),
                relative_path: rel,
                category: "manifest".into(),
                status: "missing".into(),
                summary: "Template manifest `pinora.toml` is not present at the workspace root."
                    .into(),
                error: None,
                openable: false,
            },
        );
    }

    let raw = match read_safe_text(&path) {
        Ok(text) => text,
        Err(err) => {
            return (
                TemplateManifestInfo {
                    status: "invalid".into(),
                    relative_path: rel.clone(),
                    schema_version: None,
                    project_name: None,
                    project_version: None,
                    declared_paths: BTreeMap::new(),
                    ui_config: BTreeMap::new(),
                    firmware_config: BTreeMap::new(),
                    protocol_config: BTreeMap::new(),
                    extra_fields: vec![],
                    error: Some(err.clone()),
                },
                ConfigFileInspection {
                    id: "cfg:pinora.toml".into(),
                    name: "pinora.toml".into(),
                    relative_path: rel,
                    category: "manifest".into(),
                    status: "invalid".into(),
                    summary: "Unable to read `pinora.toml`.".into(),
                    error: Some(err),
                    openable: false,
                },
            );
        }
    };

    let parsed: toml::Value = match toml::from_str(&raw) {
        Ok(val) => val,
        Err(err) => {
            let msg = err.to_string();
            return (
                TemplateManifestInfo {
                    status: "invalid".into(),
                    relative_path: rel.clone(),
                    schema_version: None,
                    project_name: None,
                    project_version: None,
                    declared_paths: BTreeMap::new(),
                    ui_config: BTreeMap::new(),
                    firmware_config: BTreeMap::new(),
                    protocol_config: BTreeMap::new(),
                    extra_fields: vec![],
                    error: Some(msg.clone()),
                },
                ConfigFileInspection {
                    id: "cfg:pinora.toml".into(),
                    name: "pinora.toml".into(),
                    relative_path: rel,
                    category: "manifest".into(),
                    status: "invalid".into(),
                    summary: "Malformed TOML in `pinora.toml`.".into(),
                    error: Some(msg),
                    openable: true,
                },
            );
        }
    };

    let table = match parsed.as_table() {
        Some(t) => t,
        None => {
            return (
                TemplateManifestInfo {
                    status: "invalid".into(),
                    relative_path: rel.clone(),
                    schema_version: None,
                    project_name: None,
                    project_version: None,
                    declared_paths: BTreeMap::new(),
                    ui_config: BTreeMap::new(),
                    firmware_config: BTreeMap::new(),
                    protocol_config: BTreeMap::new(),
                    extra_fields: vec![],
                    error: Some("Root TOML value is not a table".into()),
                },
                ConfigFileInspection {
                    id: "cfg:pinora.toml".into(),
                    name: "pinora.toml".into(),
                    relative_path: rel,
                    category: "manifest".into(),
                    status: "invalid".into(),
                    summary: "Unexpected root TOML structure in `pinora.toml`.".into(),
                    error: Some("Root TOML value is not a table".into()),
                    openable: true,
                },
            );
        }
    };

    let schema_version = table.get("schema_version").and_then(|v| v.as_integer());
    let project_table = table.get("project").and_then(|v| v.as_table());
    let project_name = project_table
        .and_then(|t| t.get("name"))
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let project_version = project_table
        .and_then(|t| t.get("version"))
        .and_then(|v| v.as_str())
        .map(str::to_string);

    let declared_paths = extract_string_map(table.get("paths"));
    let ui_config = extract_string_map(table.get("ui"));
    let firmware_config = extract_string_map(table.get("firmware"));
    let protocol_config = extract_string_map(table.get("protocol"));

    let known = [
        "schema_version",
        "project",
        "paths",
        "ui",
        "firmware",
        "protocol",
    ];
    let extra_fields: Vec<String> = table
        .keys()
        .filter(|k| !known.contains(&k.as_str()))
        .cloned()
        .collect();

    let summary = format!(
        "schema v{} · {} {} · {} declared path(s)",
        schema_version
            .map(|v| v.to_string())
            .unwrap_or_else(|| "?".into()),
        project_name.as_deref().unwrap_or("unnamed"),
        project_version.as_deref().unwrap_or("(no version)"),
        declared_paths.len()
    );

    (
        TemplateManifestInfo {
            status: "valid".into(),
            relative_path: rel.clone(),
            schema_version,
            project_name,
            project_version,
            declared_paths,
            ui_config,
            firmware_config,
            protocol_config,
            extra_fields,
            error: None,
        },
        ConfigFileInspection {
            id: "cfg:pinora.toml".into(),
            name: "pinora.toml".into(),
            relative_path: rel,
            category: "manifest".into(),
            status: "valid".into(),
            summary,
            error: None,
            openable: true,
        },
    )
}

fn extract_string_map(value: Option<&toml::Value>) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let Some(table) = value.and_then(|v| v.as_table()) else {
        return map;
    };
    for (key, val) in table {
        // Never surface values whose key name suggests a secret or token.
        let lower_key = key.to_ascii_lowercase();
        if lower_key.contains("secret")
            || lower_key.contains("token")
            || lower_key.contains("password")
            || lower_key.contains("private_key")
        {
            continue;
        }
        let formatted = match val {
            toml::Value::String(s) => s.clone(),
            toml::Value::Integer(i) => i.to_string(),
            toml::Value::Boolean(b) => b.to_string(),
            toml::Value::Float(f) => f.to_string(),
            toml::Value::Array(arr) => arr
                .iter()
                .filter_map(|v| v.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            _ => continue,
        };
        map.insert(key.clone(), formatted);
    }
    map
}

#[derive(Debug, Clone, Default)]
pub struct ParsedCargoManifest {
    pub valid: bool,
    pub error: Option<String>,
    pub package_name: Option<String>,
    pub version: Option<String>,
    pub edition: Option<String>,
    pub rust_version: Option<String>,
    pub description: Option<String>,
    pub is_workspace: bool,
    pub workspace_members: Vec<String>,
    pub bin_paths: Vec<String>,
    pub lib_path: Option<String>,
    pub features: Vec<String>,
    pub dependencies: Vec<String>,
    pub path_dependencies: Vec<CargoPathDep>,
    pub patched_crates: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CargoPathDep {
    pub crate_name: String,
    pub path: String,
    pub features: Vec<String>,
}

pub fn parse_cargo_toml(path: &Path) -> ParsedCargoManifest {
    let raw = match read_safe_text(path) {
        Ok(text) => text,
        Err(err) => {
            return ParsedCargoManifest {
                valid: false,
                error: Some(err),
                ..Default::default()
            };
        }
    };
    let parsed: toml::Value = match toml::from_str(&raw) {
        Ok(val) => val,
        Err(err) => {
            return ParsedCargoManifest {
                valid: false,
                error: Some(err.to_string()),
                ..Default::default()
            };
        }
    };
    let Some(table) = parsed.as_table() else {
        return ParsedCargoManifest {
            valid: false,
            error: Some("Cargo.toml root is not a table".into()),
            ..Default::default()
        };
    };

    let mut out = ParsedCargoManifest {
        valid: true,
        ..Default::default()
    };

    if let Some(pkg) = table.get("package").and_then(|v| v.as_table()) {
        out.package_name = pkg.get("name").and_then(|v| v.as_str()).map(str::to_string);
        out.version = pkg
            .get("version")
            .and_then(|v| v.as_str())
            .map(str::to_string);
        out.edition = pkg
            .get("edition")
            .and_then(|v| v.as_str())
            .map(str::to_string);
        out.rust_version = pkg
            .get("rust-version")
            .and_then(|v| v.as_str())
            .map(str::to_string);
        out.description = pkg
            .get("description")
            .and_then(|v| v.as_str())
            .map(str::to_string);
    }

    if let Some(ws) = table.get("workspace").and_then(|v| v.as_table()) {
        if let Some(members) = ws.get("members").and_then(|v| v.as_array()) {
            out.workspace_members = members
                .iter()
                .filter_map(|v| v.as_str())
                .map(str::to_string)
                .collect();
            if !out.workspace_members.is_empty() {
                out.is_workspace = true;
            }
        }
    }

    if let Some(lib) = table.get("lib").and_then(|v| v.as_table()) {
        out.lib_path = lib.get("path").and_then(|v| v.as_str()).map(str::to_string);
    }
    if let Some(bins) = table.get("bin").and_then(|v| v.as_array()) {
        for bin in bins {
            if let Some(p) = bin.get("path").and_then(|v| v.as_str()) {
                out.bin_paths.push(p.to_string());
            }
        }
    }

    if let Some(features) = table.get("features").and_then(|v| v.as_table()) {
        out.features = features.keys().cloned().collect();
    }

    if let Some(deps) = table.get("dependencies").and_then(|v| v.as_table()) {
        for (name, spec) in deps {
            out.dependencies.push(name.clone());
            if let Some(dep_table) = spec.as_table() {
                if let Some(dep_path) = dep_table.get("path").and_then(|v| v.as_str()) {
                    let dep_features = dep_table
                        .get("features")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|v| v.as_str())
                                .map(str::to_string)
                                .collect()
                        })
                        .unwrap_or_default();
                    out.path_dependencies.push(CargoPathDep {
                        crate_name: name.clone(),
                        path: dep_path.to_string(),
                        features: dep_features,
                    });
                }
            }
        }
    }

    if let Some(patch) = table.get("patch").and_then(|v| v.as_table()) {
        for section in patch.values() {
            if let Some(crates) = section.as_table() {
                for crate_name in crates.keys() {
                    out.patched_crates.push(crate_name.clone());
                }
            }
        }
    }

    out
}

#[derive(Debug, Clone, Default)]
pub struct ParsedPackageJson {
    pub valid: bool,
    pub error: Option<String>,
    pub name: Option<String>,
    pub version: Option<String>,
    pub scripts: BTreeMap<String, String>,
    pub dependencies: Vec<String>,
    pub dev_dependencies: Vec<String>,
}

pub fn parse_package_json(path: &Path) -> ParsedPackageJson {
    let raw = match read_safe_text(path) {
        Ok(text) => text,
        Err(err) => {
            return ParsedPackageJson {
                valid: false,
                error: Some(err),
                ..Default::default()
            };
        }
    };
    let parsed: serde_json::Value = match serde_json::from_str(&raw) {
        Ok(val) => val,
        Err(err) => {
            return ParsedPackageJson {
                valid: false,
                error: Some(err.to_string()),
                ..Default::default()
            };
        }
    };
    let Some(obj) = parsed.as_object() else {
        return ParsedPackageJson {
            valid: false,
            error: Some("package.json root is not an object".into()),
            ..Default::default()
        };
    };

    let mut out = ParsedPackageJson {
        valid: true,
        name: obj.get("name").and_then(|v| v.as_str()).map(str::to_string),
        version: obj
            .get("version")
            .and_then(|v| v.as_str())
            .map(str::to_string),
        ..Default::default()
    };

    if let Some(scripts) = obj.get("scripts").and_then(|v| v.as_object()) {
        for (k, v) in scripts {
            if let Some(cmd) = v.as_str() {
                out.scripts.insert(k.clone(), cmd.to_string());
            }
        }
    }
    if let Some(deps) = obj.get("dependencies").and_then(|v| v.as_object()) {
        out.dependencies = deps.keys().cloned().collect();
    }
    if let Some(dev_deps) = obj.get("devDependencies").and_then(|v| v.as_object()) {
        out.dev_dependencies = dev_deps.keys().cloned().collect();
    }
    out
}

#[derive(Debug, Clone, Default)]
pub struct ParsedCargoConfig {
    pub valid: bool,
    pub error: Option<String>,
    pub target: Option<String>,
    pub target_dir: Option<String>,
    pub runner: Option<String>,
    pub mcu: Option<String>,
    pub esp_idf_version: Option<String>,
}

pub fn parse_cargo_config(path: &Path) -> ParsedCargoConfig {
    let raw = match read_safe_text(path) {
        Ok(text) => text,
        Err(err) => {
            return ParsedCargoConfig {
                valid: false,
                error: Some(err),
                ..Default::default()
            };
        }
    };
    let parsed: toml::Value = match toml::from_str(&raw) {
        Ok(val) => val,
        Err(err) => {
            return ParsedCargoConfig {
                valid: false,
                error: Some(err.to_string()),
                ..Default::default()
            };
        }
    };

    let mut out = ParsedCargoConfig {
        valid: true,
        ..Default::default()
    };
    if let Some(build) = parsed.get("build").and_then(|v| v.as_table()) {
        out.target = build
            .get("target")
            .and_then(|v| v.as_str())
            .map(str::to_string);
        out.target_dir = build
            .get("target-dir")
            .and_then(|v| v.as_str())
            .map(str::to_string);
    }
    if let Some(targets) = parsed.get("target").and_then(|v| v.as_table()) {
        for section in targets.values() {
            if let Some(runner) = section
                .as_table()
                .and_then(|t| t.get("runner"))
                .and_then(|v| v.as_str())
            {
                out.runner = Some(runner.to_string());
                break;
            }
        }
    }
    if let Some(env) = parsed.get("env").and_then(|v| v.as_table()) {
        out.mcu = extract_cargo_env_str(env.get("MCU"));
        out.esp_idf_version = extract_cargo_env_str(env.get("ESP_IDF_VERSION"));
    }
    out
}

fn extract_cargo_env_str(val: Option<&toml::Value>) -> Option<String> {
    match val {
        Some(toml::Value::String(s)) => Some(s.clone()),
        Some(toml::Value::Table(t)) => t.get("value").and_then(|v| v.as_str()).map(str::to_string),
        _ => None,
    }
}

pub fn parse_rust_toolchain(path: &Path) -> Result<Option<String>, String> {
    let raw = read_safe_text(path)?;
    let parsed: toml::Value = toml::from_str(&raw).map_err(|e| e.to_string())?;
    Ok(parsed
        .get("toolchain")
        .and_then(|v| v.as_table())
        .and_then(|t| t.get("channel"))
        .and_then(|v| v.as_str())
        .map(str::to_string))
}

#[derive(Debug, Clone, Default)]
pub struct ParsedTauriConf {
    pub valid: bool,
    pub error: Option<String>,
    pub product_name: Option<String>,
    pub version: Option<String>,
    pub identifier: Option<String>,
}

pub fn parse_tauri_conf(path: &Path) -> ParsedTauriConf {
    let raw = match read_safe_text(path) {
        Ok(text) => text,
        Err(err) => {
            return ParsedTauriConf {
                valid: false,
                error: Some(err),
                ..Default::default()
            };
        }
    };
    let parsed: serde_json::Value = match serde_json::from_str(&raw) {
        Ok(val) => val,
        Err(err) => {
            return ParsedTauriConf {
                valid: false,
                error: Some(err.to_string()),
                ..Default::default()
            };
        }
    };
    ParsedTauriConf {
        valid: true,
        error: None,
        product_name: parsed
            .get("productName")
            .and_then(|v| v.as_str())
            .map(str::to_string),
        version: parsed
            .get("version")
            .and_then(|v| v.as_str())
            .map(str::to_string),
        identifier: parsed
            .get("identifier")
            .and_then(|v| v.as_str())
            .map(str::to_string),
    }
}
