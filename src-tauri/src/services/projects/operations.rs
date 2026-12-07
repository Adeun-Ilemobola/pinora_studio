use crate::{
    config::{display_path, validate_project_name},
    error::{StudioError, StudioResult},
    models::{JobRequest, Project, Settings, Workspace},
    project_models::{
        ExpectedComponentPreview, ProbedCliCapabilities, ProjectCreationOptions,
        ProjectCreationPreview, ProjectCreationPreviewRequest, ProjectOperationGate,
    },
    services::{
        cli::{
            configuration::inspect_cli_configuration,
            executable::{run_bounded_probe, DEFAULT_CLI_PROBE_TIMEOUT},
        },
        tools::{self, evaluate_cli_contract},
    },
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    time::UNIX_EPOCH,
};

#[derive(Clone)]
struct CachedCapProbe {
    key: String,
    caps: ProbedCliCapabilities,
}

#[derive(Default)]
pub struct CliCapabilityProbeCache {
    entry: Mutex<Option<CachedCapProbe>>,
}

impl CliCapabilityProbeCache {
    pub fn invalidate(&self) {
        if let Ok(mut guard) = self.entry.lock() {
            *guard = None;
        }
    }

    pub fn probe(&self, settings: &Settings, force: bool) -> ProbedCliCapabilities {
        let found = match tools::discover_cli(settings) {
            Ok(f) => f,
            Err(err) => {
                return ProbedCliCapabilities {
                    available: false,
                    status: if settings.cli_path.trim().is_empty() {
                        "not_installed".into()
                    } else {
                        "not_found".into()
                    },
                    detail: err.to_string(),
                    ..Default::default()
                };
            }
        };

        let stamp = exe_cache_key(&found.path, found.source);
        if !force {
            if let Ok(guard) = self.entry.lock() {
                if let Some(cached) = guard.as_ref() {
                    if cached.key == stamp {
                        return cached.caps.clone();
                    }
                }
            }
        }

        let caps = probe_cli_capabilities_live(&found.path);
        if let Ok(mut guard) = self.entry.lock() {
            *guard = Some(CachedCapProbe {
                key: stamp,
                caps: caps.clone(),
            });
        }
        caps
    }
}

fn exe_cache_key(path: &Path, source: &str) -> String {
    let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    match fs::metadata(&canonical) {
        Ok(meta) => {
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            format!(
                "{}|{}|{}|{}",
                source,
                canonical.display(),
                meta.len(),
                mtime
            )
        }
        Err(_) => format!("{}|{}", source, canonical.display()),
    }
}

/// Probes the installed CLI executable for command-specific flags and workflow contracts
/// rather than inferring capabilities from version strings alone.
pub fn probe_cli_capabilities_live(exe: &Path) -> ProbedCliCapabilities {
    let ver_res = run_bounded_probe(exe, &["--version"], DEFAULT_CLI_PROBE_TIMEOUT);
    let help_res = run_bounded_probe(exe, &["help"], DEFAULT_CLI_PROBE_TIMEOUT);
    let (compatible, outdated, version, detail) =
        evaluate_cli_contract(ver_res.clone(), help_res.clone());

    let exe_str = display_path(exe);
    let help_text = help_res.unwrap_or_default();

    if !compatible {
        return ProbedCliCapabilities {
            available: true,
            status: if outdated {
                "incompatible".into()
            } else {
                "partial".into()
            },
            detail,
            executable: Some(exe_str),
            version: if version.is_empty() {
                None
            } else {
                Some(version)
            },
            ..Default::default()
        };
    }

    let is_clap = help_text.contains("Usage: pinora") && help_text.contains("Commands:");
    let supports_json_flag = help_text.contains("--json");
    let supports_inspect_commands = is_clap
        && help_lists_cmd(&help_text, "info")
        && help_lists_cmd(&help_text, "status")
        && help_lists_cmd(&help_text, "doctor");

    let (supports_composable_create, supports_component_targets) = if is_clap {
        let create_help = run_bounded_probe(exe, &["create", "--help"], DEFAULT_CLI_PROBE_TIMEOUT)
            .unwrap_or_default();
        let build_help = run_bounded_probe(exe, &["build", "--help"], DEFAULT_CLI_PROBE_TIMEOUT)
            .unwrap_or_default();

        let composable = create_help.contains("--profile")
            && create_help.contains("--firmware")
            && create_help.contains("--ui")
            && create_help.contains("--protocol");

        let comp_targets = build_help.contains("--firmware")
            && build_help.contains("--ui")
            && build_help.contains("--protocol")
            && build_help.contains("--all");

        (composable, comp_targets)
    } else {
        (false, false)
    };

    ProbedCliCapabilities {
        available: true,
        status: "compatible".into(),
        detail,
        executable: Some(exe_str),
        version: if version.is_empty() {
            None
        } else {
            Some(version)
        },
        supports_legacy_create: true,
        supports_composable_create,
        supports_legacy_workflows: true,
        supports_component_targets,
        supports_inspect_commands,
        supports_json_flag,
    }
}

fn help_lists_cmd(help: &str, cmd: &str) -> bool {
    help.lines().any(|line| {
        let mut parts = line.split_whitespace();
        parts.next() == Some(cmd)
    })
}

/// Validates a CLI identifier (`profile`, `source` name) matching `pinora_cli/src/config.rs::identifier`.
pub fn is_valid_cli_identifier(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 100
        && !name.starts_with('-')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

/// Evaluates every Studio-exposed operation on a project against both the project's
/// discovered structure and the installed CLI's verified command-specific capabilities.
pub fn evaluate_project_operations(
    project: &Project,
    caps: &ProbedCliCapabilities,
) -> Vec<ProjectOperationGate> {
    let mut gates = Vec::new();
    let project_runnable =
        matches!(project.status.as_str(), "ready" | "duplicate") && project.kind == "pinora";
    let has_fw = project
        .parts
        .iter()
        .any(|p| p.kind == "firmware" && p.available);
    let has_ui = project.parts.iter().any(|p| p.kind == "ui" && p.available);
    let has_proto = project
        .parts
        .iter()
        .any(|p| p.kind == "protocol" && p.available);
    let is_v2 = project.schema_version == Some(2)
        || project.workflow_engine.as_deref() == Some("providers-v1");

    // 1. Whole-project workflows (build, check, test, dev).
    for (action, label) in [
        ("build", "Build project"),
        ("check", "Check project"),
        ("test", "Run host tests"),
        ("dev", "Launch desktop dev"),
    ] {
        let preview = format!("pinora {action}");
        let (status, reason) = if !caps.available {
            ("missing_prerequisite", caps.detail.clone())
        } else if !caps.supports_legacy_workflows {
            (
                "unsupported_cli",
                format!(
                    "Installed Pinora CLI ({}) does not support `{preview}`: {}",
                    caps.version.as_deref().unwrap_or(&caps.status),
                    caps.detail
                ),
            )
        } else if !project_runnable {
            (
                "incompatible_project",
                format!(
                    "Project status is '{}' — resolve metadata or missing paths first.",
                    project.status
                ),
            )
        } else if !project.workflows.iter().any(|w| w == action) {
            (
                "incompatible_project",
                format!(
                    "This project does not declare or satisfy the `{action}` workflow contract."
                ),
            )
        } else if is_v2 && !caps.supports_component_targets {
            (
                "unsupported_cli",
                "This schema-v2 project uses providers-v1 workflows requiring a modern Pinora CLI (0.2.0+).".into(),
            )
        } else {
            (
                "available",
                format!(
                    "Verified against installed CLI ({}).",
                    caps.version.as_deref().unwrap_or("compatible")
                ),
            )
        };

        gates.push(ProjectOperationGate {
            action: action.into(),
            target: None,
            label: label.into(),
            status: status.into(),
            reason,
            command_preview: preview,
            writes_hardware: false,
        });
    }

    // 2. Component-targeted workflows (requires modern CLI `--firmware`/`--ui`/`--protocol`).
    let mut component_ops: Vec<(&str, &str, &str, bool)> = Vec::new();
    if has_fw {
        component_ops.push(("build", "firmware", "Build firmware", true));
        component_ops.push(("check", "firmware", "Check firmware", true));
        let has_host_tests = Path::new(&project.root)
            .join("tests/firmware-host/Cargo.toml")
            .is_file();
        component_ops.push(("test", "firmware", "Test firmware (host)", has_host_tests));
    }
    if has_proto {
        component_ops.push(("check", "protocol", "Check protocol", true));
        component_ops.push(("test", "protocol", "Test protocol", true));
        component_ops.push(("build", "protocol", "Build protocol", true));
    }
    if has_ui {
        component_ops.push(("build", "ui", "Build desktop UI", true));
        component_ops.push(("check", "ui", "Check desktop UI", true));
        component_ops.push(("test", "ui", "Test desktop UI", true));
        component_ops.push(("dev", "ui", "Launch desktop UI", true));
    }

    for (action, target, label, target_supported) in component_ops {
        let preview = format!("pinora {action} --{target}");
        let (status, reason) = if !caps.available {
            ("missing_prerequisite", caps.detail.clone())
        } else if !caps.supports_component_targets {
            (
                "unsupported_cli",
                "Installed Pinora CLI does not advertise component target flags (`--firmware`/`--ui`/`--protocol`).".into(),
            )
        } else if !project_runnable {
            (
                "incompatible_project",
                format!("Project status is '{}'.", project.status),
            )
        } else if !target_supported {
            (
                "incompatible_project",
                "Firmware host tests require `tests/firmware-host/Cargo.toml` per CLI provider rules.".into(),
            )
        } else {
            (
                "available",
                format!("Component-targeted `{target}` workflow verified on installed CLI."),
            )
        };
        gates.push(ProjectOperationGate {
            action: action.into(),
            target: Some(target.into()),
            label: label.into(),
            status: status.into(),
            reason,
            command_preview: preview,
            writes_hardware: false,
        });
    }

    // 3. Modern CLI read-only inspection commands (`status`, `doctor`, `info`).
    for (action, label) in [
        ("status", "CLI Status"),
        ("doctor", "CLI Doctor"),
        ("info", "CLI Info"),
    ] {
        let preview = format!("pinora {action}");
        let (status, reason) = if !caps.available {
            ("missing_prerequisite", caps.detail.clone())
        } else if !caps.supports_inspect_commands {
            (
                "unsupported_cli",
                format!("Installed Pinora CLI does not expose the `{action}` inspection command."),
            )
        } else if project.kind != "pinora" {
            (
                "incompatible_project",
                "CLI inspection commands require a Pinora project manifest.".into(),
            )
        } else {
            (
                "available",
                "Read-only CLI project inspection command verified on installed executable.".into(),
            )
        };
        gates.push(ProjectOperationGate {
            action: action.into(),
            target: None,
            label: label.into(),
            status: status.into(),
            reason,
            command_preview: preview,
            writes_hardware: false,
        });
    }

    // 4. Hardware-writing operations remain explicitly gated (`D-0007`).
    for (action, label, preview, note) in [
        (
            "flash",
            "Flash firmware",
            "pinora flash --port <PORT>",
            "Writes firmware to a connected ESP32 device. Explicitly gated; Studio does not trigger automatic hardware flashing without verified port selection.",
        ),
        (
            "run",
            "Flash & monitor",
            "pinora run --port <PORT>",
            "Flashes release firmware and opens serial monitor. Explicitly gated for hardware safety.",
        ),
        (
            "monitor",
            "Serial monitor",
            "pinora monitor --port <PORT>",
            "Requires an explicit serial port selection and interactive terminal session.",
        ),
    ] {
        gates.push(ProjectOperationGate {
            action: action.into(),
            target: None,
            label: label.into(),
            status: "hardware_gated".into(),
            reason: note.into(),
            command_preview: preview.into(),
            writes_hardware: true,
        });
    }

    gates
}

/// Loads verified CLI creation capabilities, profiles, and named sources from `config.json`
/// and the probed executable. Strictly read-only.
pub fn get_project_creation_options(
    settings: &Settings,
    probe_cache: &CliCapabilityProbeCache,
) -> ProjectCreationOptions {
    let caps = probe_cache.probe(settings, false);
    let cfg = inspect_cli_configuration();
    let default_parent = cfg
        .defaults
        .get("project_parent")
        .filter(|s| !s.contains("built-in default"))
        .cloned();

    ProjectCreationOptions {
        cli_compatible: caps.supports_legacy_create,
        cli_supports_composable: caps.supports_composable_create,
        cli_supports_legacy: caps.supports_legacy_create,
        cli_version: caps.version,
        cli_status: caps.status,
        cli_detail: caps.detail,
        config_status: cfg.status,
        active_profile: cfg.active_profile,
        default_parent,
        profiles: cfg.profiles,
        sources: cfg.sources,
        provider_rules: vec![
            "Only one desktop UI provider (`gpui` or `tauri`) can be selected per project (`components.ui` is a single slot).".into(),
            "`--firmware`, `--ui`, and `--protocol` select named sources defined in CLI `config.json` (not raw paths or provider names).".into(),
            "Local `--template <dir>` and remote `--ref <git_ref>` are mutually exclusive.".into(),
            "Components declaring a `pinora-protocol` path dependency require a matching `protocol` component.".into(),
            "`pinora create` scaffolds files only and does not offer a `--dry-run` flag; Studio previews expected paths before execution.".into(),
        ],
    }
}

/// Computes a non-mutating project creation preview and exact structured argument vector.
/// Never executes `pinora create`, never creates directories, and honestly marks `is_dry_run = false`.
pub fn preview_project_creation(
    req: &ProjectCreationPreviewRequest,
    settings: &Settings,
    workspace: &Workspace,
    probe_cache: &CliCapabilityProbeCache,
) -> ProjectCreationPreview {
    let caps = probe_cache.probe(settings, false);
    let cfg = inspect_cli_configuration();
    let mut errors: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut prerequisites: Vec<String> = Vec::new();
    let mut expected_components: Vec<ExpectedComponentPreview> = Vec::new();

    let name = req.name.trim().to_string();
    if name.is_empty() {
        errors.push("Project name is required.".into());
    } else if let Some(msg) = validate_project_name(&name) {
        errors.push(msg.into());
    }

    if workspace.registry_error.is_some() || workspace.modern_registry_error.is_some() {
        errors.push(
            "Repair the CLI registry error before creating a project. Studio will not overwrite registries."
                .into(),
        );
    }

    let parent_raw = req.parent.trim();
    let (destination_path, destination_exists, resolved_parent) = if parent_raw.is_empty() {
        errors.push("Select an existing parent directory.".into());
        (String::new(), false, None)
    } else {
        let p = PathBuf::from(parent_raw);
        match fs::canonicalize(&p) {
            Ok(canon) if canon.is_dir() => {
                let dest = if name.is_empty() {
                    canon.clone()
                } else {
                    canon.join(&name)
                };
                let exists = !name.is_empty() && dest.try_exists().unwrap_or(false);
                if exists {
                    errors.push(format!(
                        "Destination `{}` already exists. Choose a new name or parent directory to prevent accidental overwrite.",
                        display_path(&dest)
                    ));
                }
                (display_path(&dest), exists, Some(canon))
            }
            Ok(_) => {
                errors.push("Selected parent path is not a directory.".into());
                (String::new(), false, None)
            }
            Err(_) => {
                errors.push("Selected parent directory does not exist.".into());
                (String::new(), false, None)
            }
        }
    };

    let mode = if req.mode.trim().is_empty() {
        "profile"
    } else {
        req.mode.trim()
    };

    let template_path = req
        .template_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let git_ref = req
        .git_ref
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let req_profile = req
        .profile
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let req_fw = req
        .firmware_source
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let req_ui = req
        .ui_source
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let req_proto = req
        .protocol_source
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let uses_composable_flags =
        req_profile.is_some() || req_fw.is_some() || req_ui.is_some() || req_proto.is_some();

    // Check installed CLI capabilities honestly.
    if !caps.available {
        errors.push(caps.detail.clone());
    } else if !caps.supports_legacy_create {
        errors.push(format!(
            "Installed Pinora CLI ({}) is incompatible with Studio creation: {}",
            caps.version.as_deref().unwrap_or(&caps.status),
            caps.detail
        ));
    } else if uses_composable_flags && !caps.supports_composable_create {
        errors.push(
            "Selected profile or component source overrides require a modern Pinora CLI (`--profile`, `--firmware`, `--ui`, `--protocol`), which the installed binary does not support."
                .into(),
        );
    }

    if template_path.is_some() && git_ref.is_some() {
        errors.push("Local template path (`--template`) and Git reference (`--ref`) are mutually exclusive.".into());
    }

    if let Some(r) = git_ref {
        if r.starts_with('-') || r.len() > 200 || r.chars().any(char::is_whitespace) {
            errors.push("Invalid Git branch/tag reference.".into());
        }
    }

    let mut template_source_summary: Option<String> = None;
    let mut profile_used: Option<String> = None;

    // Resolve expected components and validate source/profile rules matching `pinora_cli/src/commands/create.rs`.
    if mode == "local_template" || template_path.is_some() {
        match template_path {
            None => errors.push("Select an existing local template directory.".into()),
            Some(tpl) => match fs::canonicalize(tpl) {
                Ok(canon_tpl) if canon_tpl.is_dir() => {
                    if let Some(parent) = &resolved_parent {
                        if parent.starts_with(&canon_tpl) {
                            errors.push(
                                "Choose a destination directory outside the read-only local template tree."
                                    .into(),
                            );
                        }
                    }
                    let tpl_disp = display_path(&canon_tpl);
                    template_source_summary = Some(format!("local ({tpl_disp})"));
                    expected_components.push(ExpectedComponentPreview {
                        role: "firmware".into(),
                        provider: "esp_idf_rust".into(),
                        expected_path: "Firmware".into(),
                        source_name: "local_template".into(),
                        source_kind: "local".into(),
                        source_location: tpl_disp.clone(),
                    });
                    expected_components.push(ExpectedComponentPreview {
                        role: "ui".into(),
                        provider: "tauri".into(),
                        expected_path: "UI".into(),
                        source_name: "local_template".into(),
                        source_kind: "local".into(),
                        source_location: tpl_disp.clone(),
                    });
                    if canon_tpl.join("protocol/Cargo.toml").is_file() {
                        expected_components.push(ExpectedComponentPreview {
                            role: "protocol".into(),
                            provider: "rust".into(),
                            expected_path: "protocol".into(),
                            source_name: "local_template".into(),
                            source_kind: "local".into(),
                            source_location: tpl_disp,
                        });
                    }
                    if canon_tpl.join("UI_GPUI/Cargo.toml").is_file() && req_ui.is_none() {
                        warnings.push(
                            "Local `--template` uses `legacy_template` scaffolding (scaffolds `UI/`, not `UI_GPUI/`). To scaffold GPUI, configure a `gpui` or `gpui_template` source in CLI `config.json`."
                                .into(),
                        );
                    }
                }
                _ => errors.push("Local template path must point to an existing directory.".into()),
            },
        }
    } else {
        let effective_profile = req_profile
            .or(cfg.active_profile.as_deref())
            .unwrap_or("default");
        profile_used = Some(effective_profile.to_string());
        let profile_obj = cfg.profiles.iter().find(|p| p.name == effective_profile);
        if let Some(prof) = profile_obj {
            if let Some(tpl_src_name) = &prof.template {
                if let Some(src) = cfg.sources.iter().find(|s| s.name == *tpl_src_name) {
                    template_source_summary = Some(format!("{} ({})", src.name, src.provider));
                    if src.kind == "git" {
                        prerequisites.push("Git CLI and network access (or reachable Git remote) to clone template source.".into());
                    }
                    if src.provider == "legacy_template" || src.provider == "gpui_template" {
                        expected_components.push(ExpectedComponentPreview {
                            role: "firmware".into(),
                            provider: "esp_idf_rust".into(),
                            expected_path: "Firmware".into(),
                            source_name: src.name.clone(),
                            source_kind: src.kind.clone(),
                            source_location: src.location.clone(),
                        });
                        expected_components.push(ExpectedComponentPreview {
                            role: "protocol".into(),
                            provider: "rust".into(),
                            expected_path: "protocol".into(),
                            source_name: src.name.clone(),
                            source_kind: src.kind.clone(),
                            source_location: src.location.clone(),
                        });
                        let ui_prov = if src.provider == "gpui_template" {
                            "gpui"
                        } else {
                            "tauri"
                        };
                        expected_components.push(ExpectedComponentPreview {
                            role: "ui".into(),
                            provider: ui_prov.into(),
                            expected_path: if ui_prov == "gpui" { "UI_GPUI" } else { "UI" }.into(),
                            source_name: src.name.clone(),
                            source_kind: src.kind.clone(),
                            source_location: src.location.clone(),
                        });
                    } else {
                        errors.push(format!(
                            "Template source '{}' uses unsupported complete template provider '{}'.",
                            src.name, src.provider
                        ));
                    }
                } else {
                    errors.push(format!(
                        "Profile '{}' references unknown template source '{}'.",
                        prof.name, tpl_src_name
                    ));
                }
            }
            // Apply profile-level component sources when not overridden.
            for (role, explicit, prof_src) in [
                ("firmware", req_fw, prof.firmware.as_deref()),
                ("ui", req_ui, prof.ui.as_deref()),
                ("protocol", req_proto, prof.protocol.as_deref()),
            ] {
                if let Some(src_name) = explicit.or(prof_src) {
                    apply_component_source_preview(
                        role,
                        src_name,
                        &cfg.sources,
                        &resolved_parent,
                        &mut expected_components,
                        &mut prerequisites,
                        &mut errors,
                    );
                }
            }
            if expected_components.is_empty() && errors.is_empty() {
                errors.push(
                    "Selected profile and overrides produce no template or component sources."
                        .into(),
                );
            }
        } else {
            errors.push(format!(
                "Profile '{effective_profile}' is not defined in CLI config.json."
            ));
        }
    }

    // Apply explicit component source overrides even when `--template` is set (matching CLI `create.rs`).
    if mode == "local_template" || template_path.is_some() {
        for (role, explicit) in [
            ("firmware", req_fw),
            ("ui", req_ui),
            ("protocol", req_proto),
        ] {
            if let Some(src_name) = explicit {
                apply_component_source_preview(
                    role,
                    src_name,
                    &cfg.sources,
                    &resolved_parent,
                    &mut expected_components,
                    &mut prerequisites,
                    &mut errors,
                );
            }
        }
    }

    // Build exact structured argument list (NO shell string concatenation).
    let mut command_args: Vec<String> = vec!["create".into()];
    if !name.is_empty() {
        command_args.push(name.clone());
    }
    if let Some(parent) = &resolved_parent {
        command_args.extend(["--path".into(), display_path(parent)]);
    } else if !parent_raw.is_empty() {
        command_args.extend(["--path".into(), parent_raw.into()]);
    }
    if let Some(prof) = req_profile {
        if !is_valid_cli_identifier(prof) {
            errors.push("Profile name contains unsupported characters.".into());
        } else {
            command_args.extend(["--profile".into(), prof.into()]);
        }
    }
    for (flag, val) in [
        ("--firmware", req_fw),
        ("--ui", req_ui),
        ("--protocol", req_proto),
    ] {
        if let Some(src_id) = val {
            if !is_valid_cli_identifier(src_id) {
                errors.push(format!("{flag} source identifier is invalid."));
            } else {
                command_args.extend([flag.into(), src_id.into()]);
            }
        }
    }
    if let Some(tpl) = template_path {
        let resolved_tpl = fs::canonicalize(tpl)
            .map(|p| display_path(&p))
            .unwrap_or_else(|_| tpl.into());
        command_args.extend(["--template".into(), resolved_tpl]);
    }
    if let Some(r) = git_ref {
        command_args.extend(["--ref".into(), r.into()]);
    }

    prerequisites
        .push("Compatible Pinora CLI executable configured in Settings or on PATH.".into());
    if expected_components
        .iter()
        .any(|c| c.provider == "esp_idf_rust")
    {
        prerequisites.push(
            "ESP-IDF Rust toolchain (e.g. `+esp-1.93`) required later for firmware builds.".into(),
        );
    }
    if expected_components.iter().any(|c| c.provider == "tauri") {
        prerequisites.push(
            "Bun & Rust toolchains required later to build or run the Tauri desktop UI.".into(),
        );
    }
    if expected_components.iter().any(|c| c.provider == "gpui") {
        prerequisites.push("Rust toolchain with GPUI platform libraries required later to build or run the GPUI desktop UI.".into());
    }

    let command_executable = caps.executable.clone().unwrap_or_else(|| "pinora".into());
    let command_preview = format_preview_args(&command_executable, &command_args);

    ProjectCreationPreview {
        valid: errors.is_empty(),
        is_dry_run: false,
        preview_note: "Expected plan computed from verified Pinora CLI rules and config.json (`pinora create` has no `--dry-run` mode; nothing has been written to disk).".into(),
        project_name: name,
        destination_path,
        destination_exists,
        profile_used,
        template_source: template_source_summary,
        git_ref: git_ref.map(str::to_string),
        expected_components,
        command_executable,
        command_args,
        command_preview,
        prerequisites,
        warnings,
        errors,
    }
}

fn apply_component_source_preview(
    role: &str,
    src_name: &str,
    sources: &[crate::cli_models::CliSourceProfileSummary],
    resolved_parent: &Option<PathBuf>,
    expected_components: &mut Vec<ExpectedComponentPreview>,
    prerequisites: &mut Vec<String>,
    errors: &mut Vec<String>,
) {
    let Some(src) = sources.iter().find(|s| s.name == src_name) else {
        errors.push(format!(
            "Component source '{src_name}' for `{role}` is not defined in CLI config.json."
        ));
        return;
    };
    let expected_path = match (role, src.provider.as_str()) {
        ("firmware", "esp_idf_rust") => "Firmware",
        ("protocol", "rust") => "protocol",
        ("ui", "gpui") => "UI_GPUI",
        ("ui", "tauri") => "UI",
        _ => {
            errors.push(format!(
                "Source '{}' uses provider '{}', which is not compatible with component slot '{}'.",
                src.name, src.provider, role
            ));
            return;
        }
    };
    if src.kind == "local" {
        if let (Some(parent), Ok(canon_src)) = (resolved_parent, fs::canonicalize(&src.location)) {
            if parent.starts_with(&canon_src) {
                errors.push(format!(
                    "Destination directory cannot be inside local source '{}' ({}).",
                    src.name, src.location
                ));
            }
        }
    } else if src.kind == "git" {
        prerequisites.push(format!(
            "Git CLI and reachable remote for source '{}'.",
            src.name
        ));
    }
    // Single-slot replacement matches `pinora_cli/src/commands/create.rs:200-204`.
    expected_components.retain(|c| c.role != role);
    expected_components.push(ExpectedComponentPreview {
        role: role.into(),
        provider: src.provider.clone(),
        expected_path: expected_path.into(),
        source_name: src.name.clone(),
        source_kind: src.kind.clone(),
        source_location: src.location.clone(),
    });
}

fn format_preview_args(exe: &str, args: &[String]) -> String {
    let mut parts = Vec::with_capacity(args.len() + 1);
    parts.push(quote_display(exe));
    for arg in args {
        parts.push(quote_display(arg));
    }
    parts.join(" ")
}

fn quote_display(s: &str) -> String {
    if s.contains(' ') || s.contains('\t') {
        format!("\"{}\"", s.replace('"', "\\\""))
    } else {
        s.to_string()
    }
}

/// Validates and constructs structured `pinora create` arguments for `services::jobs::prepare_create`.
pub fn build_validated_create_args(
    request: &JobRequest,
    workspace: &Workspace,
    settings: &Settings,
    caps: Option<&ProbedCliCapabilities>,
) -> StudioResult<(Vec<String>, PathBuf)> {
    let name = request
        .name
        .as_deref()
        .ok_or_else(|| StudioError::invalid_argument("Project name required"))?;
    if let Some(error) = validate_project_name(name) {
        return Err(StudioError::invalid_argument(error));
    }
    if workspace.registry_error.is_some() || workspace.modern_registry_error.is_some() {
        return Err(StudioError::registry(
            "Repair the registry error before creating a project. Studio has not changed it.",
        ));
    }
    let parent_arg = request
        .parent
        .as_deref()
        .ok_or_else(|| StudioError::invalid_argument("Select an existing parent directory"))?;
    let parent = fs::canonicalize(parent_arg).map_err(|e| {
        StudioError::invalid_path(format!("Cannot resolve parent: {e}")).with_detail(e)
    })?;
    if !parent.is_dir() {
        return Err(StudioError::invalid_path("Parent is not a directory"));
    }
    if parent
        .join(name)
        .try_exists()
        .map_err(|e| StudioError::io(format!("Cannot inspect destination: {e}")).with_detail(e))?
    {
        return Err(StudioError::invalid_path(
            "Destination already exists. Open the existing folder to recover a partial creation or choose a new name.",
        ));
    }

    let profile = request
        .profile
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let fw = request
        .firmware_source
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let ui = request
        .ui_source
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let proto = request
        .protocol_source
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let template = request
        .template
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let reference = request
        .reference
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let uses_composable = profile.is_some() || fw.is_some() || ui.is_some() || proto.is_some();

    if let Some(c) = caps {
        if !c.supports_legacy_create {
            return Err(StudioError::unsupported(format!(
                "Installed Pinora CLI is incompatible with project creation: {}",
                c.detail
            )));
        }
        if uses_composable && !c.supports_composable_create {
            return Err(StudioError::unsupported(
                "Installed Pinora CLI does not support `--profile`/`--firmware`/`--ui`/`--protocol` composable creation flags.",
            ));
        }
    }

    if template.is_some() && reference.is_some() {
        return Err(StudioError::invalid_argument(
            "Local template and remote reference are mutually exclusive",
        ));
    }

    let mut args = vec![
        "create".into(),
        name.into(),
        "--path".into(),
        display_path(&parent),
    ];

    if let Some(prof) = profile {
        if !is_valid_cli_identifier(prof) {
            return Err(StudioError::invalid_argument("Invalid profile identifier"));
        }
        args.extend(["--profile".into(), prof.into()]);
    }
    for (flag, val) in [("--firmware", fw), ("--ui", ui), ("--protocol", proto)] {
        if let Some(id) = val {
            if !is_valid_cli_identifier(id) {
                return Err(StudioError::invalid_argument(format!(
                    "Invalid source identifier for {flag}"
                )));
            }
            args.extend([flag.into(), id.into()]);
        }
    }
    if let Some(tpl) = template {
        let source = fs::canonicalize(tpl).map_err(|e| {
            StudioError::invalid_path(format!("Local template unavailable: {e}")).with_detail(e)
        })?;
        if !source.is_dir() || parent.starts_with(&source) {
            return Err(StudioError::invalid_path(
                "Choose a directory template and a destination outside its tree",
            ));
        }
        args.extend(["--template".into(), display_path(&source)]);
    }
    if let Some(reference) = reference {
        if reference.starts_with('-')
            || reference.len() > 200
            || reference.chars().any(char::is_whitespace)
        {
            return Err(StudioError::invalid_argument(
                "Invalid branch/tag reference",
            ));
        }
        args.extend(["--ref".into(), reference.into()]);
    }

    let _ = settings;
    Ok((args, parent))
}
