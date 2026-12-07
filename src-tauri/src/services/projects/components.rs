use crate::{
    config::display_path,
    models::Project,
    project_models::{ProjectCommandInfo, ProjectComponentDetail, ProjectDiagnostic},
    services::{
        discovery::{read_normalized_project_config, NormalizedProjectConfig, ProjectConfigRead},
        template::{
            commands_diag::parse_justfile,
            manifests::{
                is_symlink_or_reparse, normalize_rel_path, parse_cargo_config, parse_cargo_toml,
                parse_package_json, parse_pinora_toml, parse_rust_toolchain, parse_tauri_conf,
                read_safe_text,
            },
        },
    },
    template_models::{ConfigFileInspection, TemplateManifestInfo},
};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub struct ProjectInspectionResult {
    pub components: Vec<ProjectComponentDetail>,
    pub pinora_toml: Option<TemplateManifestInfo>,
    pub config_files: Vec<ConfigFileInspection>,
    pub commands: Vec<ProjectCommandInfo>,
    pub diagnostics: Vec<ProjectDiagnostic>,
    pub workflow_defaults: Option<Value>,
    pub unknown_fields: Vec<String>,
}

pub fn inspect_project_components(project: &Project) -> ProjectInspectionResult {
    let root = PathBuf::from(&project.root);
    let mut diagnostics: Vec<ProjectDiagnostic> = Vec::new();
    let mut config_files: Vec<ConfigFileInspection> = Vec::new();
    let mut commands: Vec<ProjectCommandInfo> = Vec::new();
    let mut components: Vec<ProjectComponentDetail> = Vec::new();
    let mut workflow_defaults: Option<Value> = None;
    let mut unknown_fields: Vec<String> = Vec::new();

    if let Some(conflict) = &project.registry_conflict {
        diagnostics.push(ProjectDiagnostic {
            id: "diag:registry-conflict".into(),
            severity: "warning".into(),
            category: "registry".into(),
            title: "Modern and legacy CLI registries disagree on project path".into(),
            detail: conflict.clone(),
            path: None,
        });
    }

    if project.status == "duplicate" {
        diagnostics.push(ProjectDiagnostic {
            id: "diag:duplicate-uuid".into(),
            severity: "warning".into(),
            category: "registry".into(),
            title: "Duplicate project UUID across multiple locations".into(),
            detail: "Multiple project directories share this UUID and may contend for the same Windows firmware target directory. Studio keeps jobs serialized.".into(),
            path: None,
        });
    }

    if project.status == "identity-mismatch" {
        diagnostics.push(ProjectDiagnostic {
            id: "diag:identity-mismatch".into(),
            severity: "error".into(),
            category: "registry".into(),
            title: "Registry and local project UUID mismatch".into(),
            detail: project.diagnostic.clone(),
            path: Some(".pinora/project_config.json".into()),
        });
    }

    if !root.is_dir() {
        diagnostics.push(ProjectDiagnostic {
            id: "diag:missing-root".into(),
            severity: "error".into(),
            category: "components".into(),
            title: "Project directory is not accessible on disk".into(),
            detail: project.diagnostic.clone(),
            path: None,
        });
        return ProjectInspectionResult {
            components,
            pinora_toml: None,
            config_files,
            commands,
            diagnostics,
            workflow_defaults,
            unknown_fields,
        };
    }

    // 1. Inspect `pinora.toml` using shared Template manifest parser.
    let (toml_info, toml_cfg) = parse_pinora_toml(&root);
    if toml_info.status != "missing" {
        if toml_info.status == "invalid" {
            diagnostics.push(ProjectDiagnostic {
                id: "diag:pinora-toml-invalid".into(),
                severity: "warning".into(),
                category: "metadata".into(),
                title: "Invalid pinora.toml manifest".into(),
                detail: toml_info
                    .error
                    .clone()
                    .unwrap_or_else(|| "Could not parse pinora.toml.".into()),
                path: Some("pinora.toml".into()),
            });
        }
        config_files.push(toml_cfg);
    }
    let pinora_toml = if toml_info.status == "missing" {
        None
    } else {
        Some(toml_info.clone())
    };

    // 2. Inspect `.pinora/project_config.json` and `.pinora/template.json`.
    let parsed_cfg: Option<NormalizedProjectConfig> = match read_normalized_project_config(&root) {
        ProjectConfigRead::Parsed(cfg) => {
            workflow_defaults = cfg.workflow_defaults.clone();
            unknown_fields = cfg.unknown_fields.clone();
            config_files.push(ConfigFileInspection {
                id: "cfg:project-config".into(),
                name: ".pinora/project_config.json".into(),
                relative_path: ".pinora/project_config.json".into(),
                category: "manifest".into(),
                status: "valid".into(),
                summary: format!(
                    "schema v{} ({}) · {} declared component(s)",
                    cfg.schema_version,
                    cfg.metadata_format,
                    cfg.components.len()
                ),
                error: None,
                openable: true,
            });
            if !cfg.unknown_fields.is_empty() {
                diagnostics.push(ProjectDiagnostic {
                    id: "diag:unknown-metadata-fields".into(),
                    severity: "info".into(),
                    category: "metadata".into(),
                    title: "Additional metadata fields preserved".into(),
                    detail: format!(
                        "Unrecognized fields in .pinora/project_config.json were tolerated without modification: {}.",
                        cfg.unknown_fields.join(", ")
                    ),
                    path: Some(".pinora/project_config.json".into()),
                });
            }
            Some(*cfg)
        }
        ProjectConfigRead::UnsupportedSchema { version, .. } => {
            config_files.push(ConfigFileInspection {
                id: "cfg:project-config".into(),
                name: ".pinora/project_config.json".into(),
                relative_path: ".pinora/project_config.json".into(),
                category: "manifest".into(),
                status: "invalid".into(),
                summary: format!("Unsupported schema_version {version}"),
                error: Some(format!("Unsupported schema_version {version}")),
                openable: true,
            });
            diagnostics.push(ProjectDiagnostic {
                id: "diag:unsupported-schema".into(),
                severity: "error".into(),
                category: "metadata".into(),
                title: format!("Unsupported project metadata schema v{version}"),
                detail: "Studio supports schema v1 (legacy flat) and schema v2 (composable). Original file is untouched.".into(),
                path: Some(".pinora/project_config.json".into()),
            });
            None
        }
        ProjectConfigRead::Invalid(err) => {
            if root.join(".pinora/project_config.json").exists() {
                config_files.push(ConfigFileInspection {
                    id: "cfg:project-config".into(),
                    name: ".pinora/project_config.json".into(),
                    relative_path: ".pinora/project_config.json".into(),
                    category: "manifest".into(),
                    status: "invalid".into(),
                    summary: "Failed to parse .pinora/project_config.json".into(),
                    error: Some(err.to_string()),
                    openable: true,
                });
                diagnostics.push(ProjectDiagnostic {
                    id: "diag:invalid-project-config".into(),
                    severity: "error".into(),
                    category: "metadata".into(),
                    title: "Invalid .pinora/project_config.json".into(),
                    detail: err.to_string(),
                    path: Some(".pinora/project_config.json".into()),
                });
            }
            None
        }
    };

    let template_json_path = root.join(".pinora/template.json");
    if template_json_path.is_file() {
        match read_safe_text(&template_json_path)
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        {
            Some(val) => {
                let cli_ver = val
                    .get("cli_version")
                    .and_then(Value::as_str)
                    .unwrap_or("unknown");
                let kind_note = if val.get("sources").is_some() {
                    "composable source provenance"
                } else {
                    "legacy template provenance"
                };
                config_files.push(ConfigFileInspection {
                    id: "cfg:template-json".into(),
                    name: ".pinora/template.json".into(),
                    relative_path: ".pinora/template.json".into(),
                    category: "manifest".into(),
                    status: "valid".into(),
                    summary: format!("CLI {cli_ver} · {kind_note}"),
                    error: None,
                    openable: true,
                });
            }
            None => {
                config_files.push(ConfigFileInspection {
                    id: "cfg:template-json".into(),
                    name: ".pinora/template.json".into(),
                    relative_path: ".pinora/template.json".into(),
                    category: "manifest".into(),
                    status: "invalid".into(),
                    summary: "Malformed .pinora/template.json".into(),
                    error: Some("Invalid JSON or blocked file".into()),
                    openable: true,
                });
            }
        }
    }

    // 3. Build detailed component inspections from `project.parts` reusing Template parsers.
    let mut path_dep_requires_protocol = false;
    let has_protocol = project
        .parts
        .iter()
        .any(|p| p.kind == "protocol" && p.available);

    for part in &project.parts {
        let dir = PathBuf::from(&part.path);
        let rel = dir
            .strip_prefix(&root)
            .map(|p| normalize_rel_path(&p.to_string_lossy()))
            .unwrap_or_else(|_| part.path.clone());
        let provider = part.provider.clone().unwrap_or_else(|| "custom".into());
        let framework = part.framework.clone().unwrap_or_else(|| "Component".into());
        let source_provenance = parsed_cfg
            .as_ref()
            .and_then(|c| c.components.get(&part.kind))
            .and_then(|d| d.source_provenance.clone());

        let mut detail = inspect_single_component(
            &dir,
            &rel,
            part,
            &provider,
            &framework,
            source_provenance,
            &mut config_files,
            &mut path_dep_requires_protocol,
        );

        if part.origin == "declared_missing" && !part.available {
            diagnostics.push(ProjectDiagnostic {
                id: format!("diag:missing-component:{}", part.kind),
                severity: if part.kind == "protocol"
                    && parsed_cfg.as_ref().is_none_or(|c| !c.components.contains_key("protocol"))
                {
                    "info".into()
                } else {
                    "error".into()
                },
                category: "components".into(),
                title: format!("Missing component: {}", part.label),
                detail: format!(
                    "Expected component directory at `{}` was not found or is missing its manifest.",
                    rel
                ),
                path: Some(rel.clone()),
            });
        } else if part.origin == "discovered_only" && part.kind != "protocol" {
            diagnostics.push(ProjectDiagnostic {
                id: format!("diag:undeclared-component:{}", part.kind),
                severity: "warning".into(),
                category: "components".into(),
                title: format!("Undeclared component discovered: {}", part.label),
                detail: format!(
                    "`{rel}` exists on disk ({framework}) but is not declared in `.pinora/project_config.json`."
                ),
                path: Some(rel.clone()),
            });
        }

        for issue in &detail.issues {
            diagnostics.push(ProjectDiagnostic {
                id: format!("diag:component-issue:{}:{}", part.kind, diagnostics.len()),
                severity: "warning".into(),
                category: "components".into(),
                title: format!("{} configuration note", part.label),
                detail: issue.clone(),
                path: detail.manifest_path.clone().or_else(|| Some(rel.clone())),
            });
        }

        commands.extend(detail.commands.clone());
        if detail.issues.is_empty() && !detail.available && detail.origin == "declared_missing" {
            detail
                .issues
                .push("Directory or manifest missing on disk.".into());
        }
        components.push(detail);
    }

    if path_dep_requires_protocol && !has_protocol {
        diagnostics.push(ProjectDiagnostic {
            id: "diag:protocol-dep-missing".into(),
            severity: "error".into(),
            category: "compatibility".into(),
            title: "Component depends on missing pinora-protocol".into(),
            detail: "A component Cargo.toml declares a path dependency on `pinora-protocol`, but no valid `protocol` component was discovered.".into(),
            path: None,
        });
    }

    // 4. Cross-check `pinora.toml` paths against `.pinora/project_config.json`.
    if let (Some(toml), Some(cfg)) = (&pinora_toml, &parsed_cfg) {
        if toml.status == "valid" {
            for (role, def) in &cfg.components {
                if let Some(toml_path) = toml.declared_paths.get(role) {
                    let norm_cfg = normalize_rel_path(&def.path);
                    let norm_toml = normalize_rel_path(toml_path);
                    if !def.external && !norm_cfg.eq_ignore_ascii_case(&norm_toml) {
                        diagnostics.push(ProjectDiagnostic {
                            id: format!("diag:toml-mismatch:{role}"),
                            severity: "warning".into(),
                            category: "compatibility".into(),
                            title: format!("pinora.toml path mismatch for {role}"),
                            detail: format!(
                                "`.pinora/project_config.json` points `{role}` to `{norm_cfg}`, while `pinora.toml` declares `{norm_toml}`."
                            ),
                            path: Some("pinora.toml".into()),
                        });
                    }
                }
            }
        }
    }

    // 5. Inspect root `justfile` commands (reusing Template Workspace `parse_justfile`).
    if root.join("justfile").is_file() {
        let just_cmds = parse_justfile(&root, &[]).commands;
        config_files.push(ConfigFileInspection {
            id: "cfg:justfile".into(),
            name: "justfile".into(),
            relative_path: "justfile".into(),
            category: "orchestration".into(),
            status: "valid".into(),
            summary: format!("{} recipe(s) discovered", just_cmds.len()),
            error: None,
            openable: true,
        });
        for jc in just_cmds {
            let (cli_action, runnable) = match jc.name.as_str() {
                "build-firmware" => (Some("build".to_string()), true),
                "check-all" => (Some("check".to_string()), true),
                "test" => (Some("test".to_string()), true),
                "dev" => (Some("dev".to_string()), true),
                _ => (None, false),
            };
            commands.push(ProjectCommandInfo {
                id: format!("just:{}", jc.name),
                name: jc.name,
                command: jc.invocation,
                category: if jc.writes_hardware {
                    "hardware".into()
                } else {
                    jc.category
                },
                component: jc.component_id,
                source_file: "justfile".into(),
                writes_hardware: jc.writes_hardware,
                runnable_via_cli: runnable && !jc.writes_hardware,
                cli_action,
                cli_target: None,
                notes: jc.description,
            });
        }
    }

    // 6. Surface schema v1 vs v2 compatibility notes clearly.
    if let Some(cfg) = &parsed_cfg {
        if cfg.schema_version == 1 {
            diagnostics.push(ProjectDiagnostic {
                id: "diag:legacy-schema-v1".into(),
                severity: "info".into(),
                category: "compatibility".into(),
                title: "Legacy schema v1 project metadata".into(),
                detail: "This project uses flat schema v1 `.pinora/project_config.json`. Studio preserves it read-only; run `pinora project migrate --dry-run` with a modern CLI if you choose to upgrade.".into(),
                path: Some(".pinora/project_config.json".into()),
            });
        }
    }

    ProjectInspectionResult {
        components,
        pinora_toml,
        config_files,
        commands,
        diagnostics,
        workflow_defaults,
        unknown_fields,
    }
}

#[allow(clippy::too_many_arguments)]
fn inspect_single_component(
    dir: &Path,
    rel: &str,
    part: &crate::models::Part,
    provider: &str,
    framework: &str,
    source_provenance: Option<Value>,
    config_files: &mut Vec<ConfigFileInspection>,
    path_dep_requires_protocol: &mut bool,
) -> ProjectComponentDetail {
    let mut dependencies: Vec<String> = Vec::new();
    let mut commands: Vec<ProjectCommandInfo> = Vec::new();
    let mut issues: Vec<String> = Vec::new();
    let mut manifest_path: Option<String> = None;
    let mut version = part.version.clone();
    let mut build_system = match provider {
        "esp_idf_rust" => "Cargo (ESP-IDF Rust)".into(),
        "rust" => "Cargo (Rust)".into(),
        "gpui" => "Cargo (Native GPUI)".into(),
        "tauri" => "Bun / Vite + Cargo (Tauri 2)".into(),
        _ => "Unknown".into(),
    };

    let safe_dir = dir.is_dir()
        && fs::symlink_metadata(dir)
            .map(|m| !is_symlink_or_reparse(&m))
            .unwrap_or(false);

    if safe_dir {
        match provider {
            "esp_idf_rust" => {
                let cargo_path = dir.join("Cargo.toml");
                if cargo_path.is_file() {
                    let cargo = parse_cargo_toml(&cargo_path);
                    manifest_path = Some(join_rel(rel, "Cargo.toml"));
                    if version.is_none() {
                        version = cargo.version.clone();
                    }
                    dependencies = cargo.dependencies.clone();
                    if cargo
                        .path_dependencies
                        .iter()
                        .any(|d| d.crate_name == "pinora-protocol")
                    {
                        *path_dep_requires_protocol = true;
                    }
                    if !cargo.valid {
                        issues.push(
                            cargo
                                .error
                                .unwrap_or_else(|| "Invalid firmware Cargo.toml".into()),
                        );
                    }
                }
                if !dir.join("src/main.rs").is_file() {
                    issues.push("Provider contract expects src/main.rs.".into());
                }
                let cargo_cfg_path = dir.join(".cargo/config.toml");
                if cargo_cfg_path.is_file() {
                    let parsed = parse_cargo_config(&cargo_cfg_path);
                    let cfg_rel = join_rel(rel, ".cargo/config.toml");
                    config_files.push(ConfigFileInspection {
                        id: format!("cfg:{cfg_rel}"),
                        name: cfg_rel.clone(),
                        relative_path: cfg_rel,
                        category: "cargo".into(),
                        status: if parsed.valid { "valid" } else { "invalid" }.into(),
                        summary: format!(
                            "target {} · MCU {}",
                            parsed.target.as_deref().unwrap_or("default"),
                            parsed.mcu.as_deref().unwrap_or("unspecified")
                        ),
                        error: parsed.error,
                        openable: true,
                    });
                } else {
                    issues.push("Provider contract expects .cargo/config.toml.".into());
                }
                let tc_path = dir.join("rust-toolchain.toml");
                if tc_path.is_file() {
                    let tc_rel = join_rel(rel, "rust-toolchain.toml");
                    match parse_rust_toolchain(&tc_path) {
                        Ok(channel) => config_files.push(ConfigFileInspection {
                            id: format!("cfg:{tc_rel}"),
                            name: tc_rel.clone(),
                            relative_path: tc_rel,
                            category: "toolchain".into(),
                            status: "valid".into(),
                            summary: format!(
                                "channel {}",
                                channel.as_deref().unwrap_or("(unspecified)")
                            ),
                            error: None,
                            openable: true,
                        }),
                        Err(err) => config_files.push(ConfigFileInspection {
                            id: format!("cfg:{tc_rel}"),
                            name: tc_rel.clone(),
                            relative_path: tc_rel,
                            category: "toolchain".into(),
                            status: "invalid".into(),
                            summary: "Failed to parse rust-toolchain.toml".into(),
                            error: Some(err),
                            openable: true,
                        }),
                    }
                }
                let sdk_path = dir.join("sdkconfig.defaults");
                if sdk_path.is_file() {
                    let sdk_rel = join_rel(rel, "sdkconfig.defaults");
                    let lines = read_safe_text(&sdk_path)
                        .map(|t| {
                            t.lines()
                                .filter(|l| {
                                    let s = l.trim();
                                    !s.is_empty() && !s.starts_with('#')
                                })
                                .count()
                        })
                        .unwrap_or(0);
                    config_files.push(ConfigFileInspection {
                        id: format!("cfg:{sdk_rel}"),
                        name: sdk_rel.clone(),
                        relative_path: sdk_rel,
                        category: "firmware".into(),
                        status: "valid".into(),
                        summary: format!("{lines} active ESP-IDF sdkconfig setting(s)"),
                        error: None,
                        openable: true,
                    });
                }
                commands.push(ProjectCommandInfo {
                    id: "cli:build:firmware".into(),
                    name: "Build firmware".into(),
                    command: "pinora build --firmware".into(),
                    category: "build".into(),
                    component: Some("firmware".into()),
                    source_file: manifest_path.clone().unwrap_or_else(|| rel.into()),
                    writes_hardware: false,
                    runnable_via_cli: true,
                    cli_action: Some("build".into()),
                    cli_target: Some("firmware".into()),
                    notes: Some("Compiles ESP-IDF Rust firmware without flashing.".into()),
                });
                commands.push(ProjectCommandInfo {
                    id: "cli:check:firmware".into(),
                    name: "Check firmware".into(),
                    command: "pinora check --firmware".into(),
                    category: "check".into(),
                    component: Some("firmware".into()),
                    source_file: manifest_path.clone().unwrap_or_else(|| rel.into()),
                    writes_hardware: false,
                    runnable_via_cli: true,
                    cli_action: Some("check".into()),
                    cli_target: Some("firmware".into()),
                    notes: Some("Type-checks firmware crate via Cargo.".into()),
                });
            }
            "rust" => {
                let cargo_path = dir.join("Cargo.toml");
                if cargo_path.is_file() {
                    let cargo = parse_cargo_toml(&cargo_path);
                    manifest_path = Some(join_rel(rel, "Cargo.toml"));
                    if version.is_none() {
                        version = cargo.version.clone();
                    }
                    dependencies = cargo.dependencies.clone();
                    if !cargo.valid {
                        issues.push(
                            cargo
                                .error
                                .unwrap_or_else(|| "Invalid protocol Cargo.toml".into()),
                        );
                    }
                }
                if !dir.join("src/lib.rs").is_file() {
                    issues.push("Provider contract expects src/lib.rs.".into());
                }
                for (act, label) in [
                    ("check", "Check protocol"),
                    ("test", "Test protocol"),
                    ("build", "Build protocol"),
                ] {
                    commands.push(ProjectCommandInfo {
                        id: format!("cli:{act}:protocol"),
                        name: label.into(),
                        command: format!("pinora {act} --protocol"),
                        category: act.into(),
                        component: Some("protocol".into()),
                        source_file: manifest_path.clone().unwrap_or_else(|| rel.into()),
                        writes_hardware: false,
                        runnable_via_cli: true,
                        cli_action: Some(act.into()),
                        cli_target: Some("protocol".into()),
                        notes: None,
                    });
                }
            }
            "gpui" => {
                let cargo_path = dir.join("Cargo.toml");
                if cargo_path.is_file() {
                    let cargo = parse_cargo_toml(&cargo_path);
                    manifest_path = Some(join_rel(rel, "Cargo.toml"));
                    if version.is_none() {
                        version = cargo.version.clone();
                    }
                    dependencies = cargo.dependencies.clone();
                    if !cargo.dependencies.iter().any(|d| d == "gpui-kit") {
                        issues.push(
                            "GPUI provider contract requires `gpui-kit` dependency in Cargo.toml."
                                .into(),
                        );
                    }
                    if cargo
                        .path_dependencies
                        .iter()
                        .any(|d| d.crate_name == "pinora-protocol")
                    {
                        *path_dep_requires_protocol = true;
                    }
                }
                for req in ["Cargo.lock", "src/main.rs", "src/lib.rs"] {
                    if !dir.join(req).is_file() {
                        issues.push(format!("GPUI provider contract expects `{req}`."));
                    }
                }
                for (act, label) in [
                    ("build", "Build GPUI desktop app"),
                    ("check", "Check GPUI desktop app"),
                    ("test", "Test GPUI desktop app"),
                    ("dev", "Run GPUI desktop app"),
                ] {
                    commands.push(ProjectCommandInfo {
                        id: format!("cli:{act}:ui"),
                        name: label.into(),
                        command: format!("pinora {act} --ui"),
                        category: act.into(),
                        component: Some("ui".into()),
                        source_file: manifest_path.clone().unwrap_or_else(|| rel.into()),
                        writes_hardware: false,
                        runnable_via_cli: true,
                        cli_action: Some(act.into()),
                        cli_target: Some("ui".into()),
                        notes: None,
                    });
                }
            }
            "tauri" => {
                let pkg_path = dir.join("package.json");
                if pkg_path.is_file() {
                    let pkg = parse_package_json(&pkg_path);
                    manifest_path = Some(join_rel(rel, "package.json"));
                    if version.is_none() {
                        version = pkg.version.clone();
                    }
                    dependencies = pkg.dependencies.clone();
                    if !pkg.valid {
                        issues.push(
                            pkg.error
                                .unwrap_or_else(|| "Invalid UI package.json".into()),
                        );
                    }
                    for (script_name, script_cmd) in pkg.scripts {
                        let cat = match script_name.as_str() {
                            "build" => "build",
                            "dev" | "tauri" => "dev",
                            "test" => "test",
                            "check" | "lint" => "check",
                            _ => "other",
                        };
                        commands.push(ProjectCommandInfo {
                            id: format!("pkg:ui:{script_name}"),
                            name: format!("UI: {script_name}"),
                            command: format!("bun run {script_name}"),
                            category: cat.into(),
                            component: Some("ui".into()),
                            source_file: join_rel(rel, "package.json"),
                            writes_hardware: false,
                            runnable_via_cli: false,
                            cli_action: None,
                            cli_target: None,
                            notes: Some(script_cmd),
                        });
                    }
                }
                let tauri_cargo = dir.join("src-tauri/Cargo.toml");
                if tauri_cargo.is_file() {
                    let cargo = parse_cargo_toml(&tauri_cargo);
                    if cargo
                        .path_dependencies
                        .iter()
                        .any(|d| d.crate_name == "pinora-protocol")
                    {
                        *path_dep_requires_protocol = true;
                    }
                } else {
                    issues.push("Tauri provider contract expects `src-tauri/Cargo.toml`.".into());
                }
                let tauri_conf = dir.join("src-tauri/tauri.conf.json");
                if tauri_conf.is_file() {
                    let parsed = parse_tauri_conf(&tauri_conf);
                    let tc_rel = join_rel(rel, "src-tauri/tauri.conf.json");
                    config_files.push(ConfigFileInspection {
                        id: format!("cfg:{tc_rel}"),
                        name: tc_rel.clone(),
                        relative_path: tc_rel,
                        category: "tauri".into(),
                        status: if parsed.valid { "valid" } else { "invalid" }.into(),
                        summary: format!(
                            "{} {} ({})",
                            parsed.product_name.as_deref().unwrap_or("Tauri app"),
                            parsed.version.as_deref().unwrap_or(""),
                            parsed.identifier.as_deref().unwrap_or("no identifier")
                        ),
                        error: parsed.error,
                        openable: true,
                    });
                } else {
                    issues.push(
                        "Tauri provider contract expects `src-tauri/tauri.conf.json`.".into(),
                    );
                }
                for (act, label) in [
                    ("build", "Build Tauri desktop app"),
                    ("check", "Check Tauri desktop app"),
                    ("test", "Test Tauri desktop app"),
                    ("dev", "Launch Tauri dev"),
                ] {
                    commands.push(ProjectCommandInfo {
                        id: format!("cli:{act}:ui"),
                        name: label.into(),
                        command: format!("pinora {act} --ui"),
                        category: act.into(),
                        component: Some("ui".into()),
                        source_file: manifest_path.clone().unwrap_or_else(|| rel.into()),
                        writes_hardware: false,
                        runnable_via_cli: true,
                        cli_action: Some(act.into()),
                        cli_target: Some("ui".into()),
                        notes: None,
                    });
                }
            }
            _ => {
                if dir.join("Cargo.toml").is_file() {
                    let cargo = parse_cargo_toml(&dir.join("Cargo.toml"));
                    manifest_path = Some(join_rel(rel, "Cargo.toml"));
                    dependencies = cargo.dependencies;
                    build_system = "Cargo".into();
                } else if dir.join("package.json").is_file() {
                    let pkg = parse_package_json(&dir.join("package.json"));
                    manifest_path = Some(join_rel(rel, "package.json"));
                    dependencies = pkg.dependencies;
                    build_system = "Node / Bun".into();
                }
            }
        }
    }

    dependencies.truncate(40);

    ProjectComponentDetail {
        id: format!("comp:{}", part.kind),
        role: part.kind.clone(),
        label: part.label.clone(),
        relative_path: rel.to_string(),
        absolute_path: display_path(dir),
        provider: provider.to_string(),
        framework: framework.to_string(),
        origin: part.origin.clone(),
        available: part.available,
        external: part.external,
        version,
        manifest_path,
        build_system,
        dependencies,
        commands,
        issues,
        source_provenance,
    }
}

fn join_rel(base: &str, leaf: &str) -> String {
    let clean = normalize_rel_path(base);
    if clean.is_empty() || clean == "." {
        leaf.to_string()
    } else {
        format!("{clean}/{leaf}")
    }
}
