use crate::{
    cli_models::{
        CliCommandInfo, CliConfigurationInfo, CliDocEntry, CliExecutableInfo, CliProviderInfo,
        CliSourceInfo,
    },
    config::display_path,
    services::template::manifests::{is_symlink_or_reparse, parse_cargo_toml, read_safe_text},
    template_models::TemplateWorkspaceSnapshot,
};
use std::{collections::BTreeSet, fs, path::Path};

/// Inspects the local `pinora_cli` source checkout (strictly read-only) to extract
/// Cargo manifest identity, clap commands, implemented providers, config/project
/// schema support, and Markdown documentation metadata.
pub fn inspect_cli_source(root_opt: Option<&str>, path_source: &str) -> CliSourceInfo {
    let Some(root_str) = root_opt else {
        return CliSourceInfo {
            available: false,
            root_path: None,
            path_source: path_source.into(),
            crate_name: None,
            binary_name: None,
            manifest_version: None,
            edition: None,
            clap_version: None,
            source_commands: vec![],
            implemented_providers: vec![],
            supports_versioned_config: false,
            supports_versioned_projects: false,
            supports_json_envelope: false,
            docs: vec![],
            error: None,
        };
    };

    let root = Path::new(root_str);
    if !root.is_dir() {
        return CliSourceInfo {
            available: false,
            root_path: Some(root_str.to_string()),
            path_source: path_source.into(),
            crate_name: None,
            binary_name: None,
            manifest_version: None,
            edition: None,
            clap_version: None,
            source_commands: vec![],
            implemented_providers: vec![],
            supports_versioned_config: false,
            supports_versioned_projects: false,
            supports_json_envelope: false,
            docs: vec![],
            error: Some(format!(
                "Configured CLI source path `{root_str}` is not a directory."
            )),
        };
    }

    let cargo_path = root.join("Cargo.toml");
    let cargo = parse_cargo_toml(&cargo_path);
    if !cargo.valid {
        return CliSourceInfo {
            available: false,
            root_path: Some(display_path(root)),
            path_source: path_source.into(),
            crate_name: None,
            binary_name: None,
            manifest_version: None,
            edition: None,
            clap_version: None,
            source_commands: vec![],
            implemented_providers: vec![],
            supports_versioned_config: false,
            supports_versioned_projects: false,
            supports_json_envelope: false,
            docs: vec![],
            error: cargo.error,
        };
    }

    let clap_version = extract_dep_version(&cargo_path, "clap");
    let source_commands = parse_source_commands(&root.join("src/cli.rs"));
    let implemented_providers = parse_source_providers(root);

    let supports_versioned_config = root.join("src/config.rs").is_file()
        && read_safe_text(&root.join("src/config.rs"))
            .map(|t| t.contains("schema_version") && t.contains("config.json"))
            .unwrap_or(false);
    let supports_versioned_projects = root.join("src/projects.rs").is_file()
        && read_safe_text(&root.join("src/projects.rs"))
            .map(|t| t.contains("schema_version == 2") && t.contains("projects.json"))
            .unwrap_or(false);
    let supports_json_envelope = root.join("src/output.rs").is_file()
        && read_safe_text(&root.join("src/output.rs"))
            .map(|t| t.contains("schema_version") && t.contains("dropped_records"))
            .unwrap_or(false);

    let docs = collect_cli_docs(root);
    let binary_name = cargo.package_name.clone();

    CliSourceInfo {
        available: true,
        root_path: Some(display_path(root)),
        path_source: path_source.into(),
        crate_name: cargo.package_name,
        binary_name,
        manifest_version: cargo.version,
        edition: cargo.edition,
        clap_version,
        source_commands,
        implemented_providers,
        supports_versioned_config,
        supports_versioned_projects,
        supports_json_envelope,
        docs,
        error: None,
    }
}

fn extract_dep_version(cargo_toml: &Path, dep_name: &str) -> Option<String> {
    let raw = read_safe_text(cargo_toml).ok()?;
    let val: toml::Value = toml::from_str(&raw).ok()?;
    let dep = val.get("dependencies")?.get(dep_name)?;
    match dep {
        toml::Value::String(s) => Some(s.clone()),
        toml::Value::Table(t) => t
            .get("version")
            .and_then(|v| v.as_str())
            .map(str::to_string),
        _ => None,
    }
}

/// Extracts subcommands defined inside `enum Commands` in `pinora_cli/src/cli.rs`.
fn parse_source_commands(cli_rs: &Path) -> Vec<String> {
    let Ok(text) = read_safe_text(cli_rs) else {
        return vec![];
    };
    let mut commands = Vec::new();
    let mut in_enum = false;
    let mut brace_depth: i32 = 0;

    for line in text.lines() {
        let trimmed = line.trim();
        if !in_enum {
            if trimmed.starts_with("enum Commands") || trimmed.starts_with("pub enum Commands") {
                in_enum = true;
                brace_depth += trimmed.matches('{').count() as i32;
                brace_depth -= trimmed.matches('}').count() as i32;
            }
            continue;
        }
        let prev_depth = brace_depth;
        brace_depth += trimmed.matches('{').count() as i32;
        brace_depth -= trimmed.matches('}').count() as i32;
        if brace_depth <= 0 {
            break;
        }
        if prev_depth == 1
            && !trimmed.is_empty()
            && !trimmed.starts_with("//")
            && !trimmed.starts_with('#')
            && !trimmed.starts_with('}')
        {
            let ident: String = trimmed
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if ident.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                let cmd_name = ident.to_ascii_lowercase();
                if !commands.contains(&cmd_name) {
                    commands.push(cmd_name);
                }
            }
        }
    }
    commands
}

/// Inspects `src/providers.rs` and `src/scaffold.rs` to detect implemented provider IDs.
fn parse_source_providers(root: &Path) -> Vec<String> {
    let mut providers = Vec::new();
    if let Ok(text) = read_safe_text(&root.join("src/providers.rs")) {
        for pid in ["esp_idf_rust", "rust", "gpui", "tauri"] {
            if text.contains(&format!("\"{pid}\"")) {
                providers.push(pid.to_string());
            }
        }
    }
    if root.join("src/scaffold.rs").is_file() {
        providers.push("legacy_template".to_string());
    }
    providers
}

fn collect_cli_docs(root: &Path) -> Vec<CliDocEntry> {
    let mut docs = Vec::new();
    let Ok(rd) = fs::read_dir(root) else {
        return docs;
    };
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !is_symlink_or_reparse(&meta)
            && meta.is_file()
            && name.to_ascii_lowercase().ends_with(".md")
        {
            docs.push(CliDocEntry {
                title: name.clone(),
                relative_path: name,
                size_bytes: meta.len(),
            });
        }
    }
    let docs_dir = root.join("docs");
    if let Ok(rd) = fs::read_dir(&docs_dir) {
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if !is_symlink_or_reparse(&meta)
                && meta.is_file()
                && name.to_ascii_lowercase().ends_with(".md")
            {
                docs.push(CliDocEntry {
                    title: name.clone(),
                    relative_path: format!("docs/{name}"),
                    size_bytes: meta.len(),
                });
            }
        }
    }
    docs.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    docs.truncate(20);
    docs
}

/// Builds a version-aware command catalog grounded in both the probed installed
/// executable (`help` output) and the local `pinora_cli` source (`src/cli.rs`).
pub fn build_command_catalog(
    executable: &CliExecutableInfo,
    source: &CliSourceInfo,
) -> Vec<CliCommandInfo> {
    struct Spec<'a> {
        name: &'a str,
        category: &'a str,
        summary: &'a str,
        invocation: &'a str,
        subcommands: &'a [&'a str],
        arguments: &'a [&'a str],
        flags: &'a [&'a str],
        prerequisites: &'a [&'a str],
        studio_integrated: bool,
        writes_hardware: bool,
    }

    let specs = [
        Spec {
            name: "create",
            category: "project",
            summary: "Scaffold a Pinora project from a local template, Git source, or composable provider profile.",
            invocation: "pinora create <name> [--path <dir>] [--template <dir> | --ref <ref>] [--profile <name>]",
            subcommands: &[],
            arguments: &["<name> (required, 3..100 ASCII identifier)"],
            flags: &["--path <dir>", "--template <dir>", "--ref <ref>", "--profile <name>", "--firmware <src>", "--ui <src>", "--protocol <src>", "--dev"],
            prerequisites: &["Git (for remote templates) or local Template path"],
            studio_integrated: true,
            writes_hardware: false,
        },
        Spec {
            name: "build",
            category: "workflow",
            summary: "Compile project firmware or selected provider components (`--firmware`, `--ui`, `--protocol`, `--all`).",
            invocation: "pinora build [--firmware | --ui | --protocol | --all]",
            subcommands: &[],
            arguments: &[],
            flags: &["--firmware", "--ui", "--protocol", "--all", "--project <id|path>", "--json"],
            prerequisites: &["just or provider toolchains (Cargo / esp-1.93 / Bun)"],
            studio_integrated: true,
            writes_hardware: false,
        },
        Spec {
            name: "check",
            category: "workflow",
            summary: "Verify formatting/compilation across project components without flashing hardware.",
            invocation: "pinora check [--firmware | --ui | --protocol | --all]",
            subcommands: &[],
            arguments: &[],
            flags: &["--firmware", "--ui", "--protocol", "--all", "--project <id|path>", "--json"],
            prerequisites: &["Cargo / Rust / Bun toolchains"],
            studio_integrated: true,
            writes_hardware: false,
        },
        Spec {
            name: "test",
            category: "workflow",
            summary: "Run host-side protocol, firmware-host, or UI tests.",
            invocation: "pinora test [--firmware | --ui | --protocol | --all]",
            subcommands: &[],
            arguments: &[],
            flags: &["--firmware", "--ui", "--protocol", "--all", "--project <id|path>", "--json"],
            prerequisites: &["Cargo / Bun toolchains"],
            studio_integrated: true,
            writes_hardware: false,
        },
        Spec {
            name: "dev",
            category: "workflow",
            summary: "Launch the project's desktop UI development workflow.",
            invocation: "pinora dev [--ui]",
            subcommands: &[],
            arguments: &[],
            flags: &["--ui", "--project <id|path>"],
            prerequisites: &["Desktop UI toolchain (Cargo GPUI or Bun + Tauri)"],
            studio_integrated: true,
            writes_hardware: false,
        },
        Spec {
            name: "run",
            category: "hardware",
            summary: "Build release firmware, flash a connected ESP32, and open serial monitor.",
            invocation: "pinora run [--port <port>]",
            subcommands: &[],
            arguments: &[],
            flags: &["--port <port>"],
            prerequisites: &["ESP-IDF esp-1.93 toolchain", "Connected ESP32 board"],
            studio_integrated: false,
            writes_hardware: true,
        },
        Spec {
            name: "flash",
            category: "hardware",
            summary: "Build release firmware and flash a connected ESP32 without starting monitor.",
            invocation: "pinora flash [--port <port>]",
            subcommands: &[],
            arguments: &[],
            flags: &["--port <port>"],
            prerequisites: &["ESP-IDF esp-1.93 toolchain", "Connected ESP32 board"],
            studio_integrated: false,
            writes_hardware: true,
        },
        Spec {
            name: "monitor",
            category: "hardware",
            summary: "Open serial monitoring on a port without flashing or resetting hardware.",
            invocation: "pinora monitor --port <port>",
            subcommands: &[],
            arguments: &[],
            flags: &["--port <port> (required)"],
            prerequisites: &["Connected serial port"],
            studio_integrated: false,
            writes_hardware: true,
        },
        Spec {
            name: "project",
            category: "project",
            summary: "Manage versioned project identity/location index (`projects.json`) and explicit schema migrations.",
            invocation: "pinora project <subcommand>",
            subcommands: &["list", "show", "migrate", "repair"],
            arguments: &[],
            flags: &["--json", "--project <id|path>"],
            prerequisites: &["CLI build with versioned project support"],
            studio_integrated: false,
            writes_hardware: false,
        },
        Spec {
            name: "init",
            category: "project",
            summary: "Adopt an existing directory into Pinora project identity without rewriting source files.",
            invocation: "pinora init [path] [--name <name>] [--dry-run]",
            subcommands: &[],
            arguments: &["[path] (default: .)"],
            flags: &["--name <name>", "--dry-run", "--json"],
            prerequisites: &["Existing Pinora-compatible directory"],
            studio_integrated: false,
            writes_hardware: false,
        },
        Spec {
            name: "info",
            category: "inspection",
            summary: "Inspect authoritative `.pinora/project_config.json` identity including unhealthy projects.",
            invocation: "pinora info [--project <id|path>] [--json]",
            subcommands: &[],
            arguments: &[],
            flags: &["--project <id|path>", "--json"],
            prerequisites: &["Project directory or --project selector"],
            studio_integrated: false,
            writes_hardware: false,
        },
        Spec {
            name: "status",
            category: "inspection",
            summary: "Inspect current project component filesystem health and provider contracts.",
            invocation: "pinora status [--project <id|path>] [--json]",
            subcommands: &[],
            arguments: &[],
            flags: &["--project <id|path>", "--json"],
            prerequisites: &["Project directory or --project selector"],
            studio_integrated: false,
            writes_hardware: false,
        },
        Spec {
            name: "doctor",
            category: "inspection",
            summary: "Inspect project health alongside host tool availability (`cargo`, `git`, `just`).",
            invocation: "pinora doctor [--project <id|path>] [--json]",
            subcommands: &[],
            arguments: &[],
            flags: &["--project <id|path>", "--json"],
            prerequisites: &["Project directory or --project selector"],
            studio_integrated: false,
            writes_hardware: false,
        },
        Spec {
            name: "config",
            category: "configuration",
            summary: "Inspect, validate, initialize, or atomically update versioned global `config.json`.",
            invocation: "pinora config <show | path | validate | init | set>",
            subcommands: &["show", "path", "validate", "init", "set <key> <json>"],
            arguments: &[],
            flags: &["--json"],
            prerequisites: &["CLI build with versioned settings"],
            studio_integrated: false,
            writes_hardware: false,
        },
        Spec {
            name: "source",
            category: "sources",
            summary: "Manage named local and Git template/component source definitions.",
            invocation: "pinora source <subcommand>",
            subcommands: &["list", "add", "remove", "show"],
            arguments: &[],
            flags: &["--json"],
            prerequisites: &["CLI build with source profile support"],
            studio_integrated: false,
            writes_hardware: false,
        },
        Spec {
            name: "profile",
            category: "sources",
            summary: "Manage named source selection profiles combining template, firmware, UI, and protocol sources.",
            invocation: "pinora profile <subcommand>",
            subcommands: &["list", "use", "set", "show"],
            arguments: &[],
            flags: &["--json"],
            prerequisites: &["CLI build with source profile support"],
            studio_integrated: false,
            writes_hardware: false,
        },
        Spec {
            name: "module",
            category: "modules",
            summary: "Discover and manage independently versioned source-only hardware modules with journaled ownership.",
            invocation: "pinora module <subcommand>",
            subcommands: &["list", "add", "remove", "status"],
            arguments: &[],
            flags: &["--json", "--project <id|path>"],
            prerequisites: &["Configured module locations or project directory"],
            studio_integrated: false,
            writes_hardware: false,
        },
        Spec {
            name: "add",
            category: "modules",
            summary: "Verify included firmware module source or add a discovered module.",
            invocation: "pinora add <component>",
            subcommands: &[],
            arguments: &["<component> (required)"],
            flags: &[],
            prerequisites: &["Project directory"],
            studio_integrated: false,
            writes_hardware: false,
        },
        Spec {
            name: "listcomponents",
            category: "legacy",
            summary: "List module source families included by compatibility templates.",
            invocation: "pinora listcomponents",
            subcommands: &[],
            arguments: &[],
            flags: &[],
            prerequisites: &[],
            studio_integrated: false,
            writes_hardware: false,
        },
    ];

    let installed_set: BTreeSet<&str> = executable
        .supported_commands
        .iter()
        .map(String::as_str)
        .collect();
    let source_set: BTreeSet<&str> = source.source_commands.iter().map(String::as_str).collect();

    let mut out = Vec::new();
    for spec in specs {
        let in_installed = installed_set.contains(spec.name);
        let in_source = source_set.contains(spec.name);
        if !in_installed && !in_source && !spec.studio_integrated {
            continue;
        }
        let evidence = match (in_installed, in_source) {
            (true, true) => "Verified in installed binary help & local `src/cli.rs`".into(),
            (true, false) => "Observed in installed binary help only".into(),
            (false, true) => "Declared in local `src/cli.rs` (not in installed binary)".into(),
            (false, false) => {
                "Expected by Studio workflow adapter (missing from installed binary)".into()
            }
        };
        let limitation = if spec.writes_hardware {
            Some("Hardware-touching command; inspect/copy-only in Studio Phase 07.".into())
        } else if !in_installed && in_source {
            Some("Present in local CLI source checkout, but not supported by the currently configured/installed executable.".into())
        } else if !in_installed && spec.studio_integrated {
            Some("Required by Studio project workflows, but missing from the currently discovered executable.".into())
        } else {
            None
        };

        out.push(CliCommandInfo {
            id: format!("cli-cmd:{}", spec.name),
            name: spec.name.into(),
            category: spec.category.into(),
            summary: spec.summary.into(),
            invocation: spec.invocation.into(),
            subcommands: spec.subcommands.iter().map(|s| (*s).to_string()).collect(),
            arguments: spec.arguments.iter().map(|s| (*s).to_string()).collect(),
            flags: spec.flags.iter().map(|s| (*s).to_string()).collect(),
            prerequisites: spec
                .prerequisites
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            available_in_installed: in_installed,
            available_in_source: in_source,
            studio_integrated: spec.studio_integrated,
            writes_hardware: spec.writes_hardware,
            evidence,
            limitation,
        });
    }

    out
}

/// Builds verified template provider cards combining `pinora_cli/src/providers.rs`,
/// `config.json` sources, and optional live Template Workspace component availability.
pub fn build_providers(
    executable: &CliExecutableInfo,
    source: &CliSourceInfo,
    config: &CliConfigurationInfo,
    template: Option<&TemplateWorkspaceSnapshot>,
) -> Vec<CliProviderInfo> {
    struct ProvSpec<'a> {
        id: &'a str,
        display_name: &'a str,
        role: &'a str,
        output_path: &'a str,
        required_files: &'a [&'a str],
        workflow_summary: &'a str,
    }

    let specs = [
        ProvSpec {
            id: "esp_idf_rust",
            display_name: "ESP-IDF Rust Firmware",
            role: "firmware",
            output_path: "Firmware",
            required_files: &["Cargo.toml", "src/main.rs", ".cargo/config.toml"],
            workflow_summary: "Builds/checks firmware via `cargo +<toolchain> build/check --locked` (tests use host-test crate).",
        },
        ProvSpec {
            id: "rust",
            display_name: "Rust Shared Protocol",
            role: "protocol",
            output_path: "protocol",
            required_files: &["Cargo.toml", "src/lib.rs"],
            workflow_summary: "Builds, checks, and tests shared wire protocol via native `cargo`.",
        },
        ProvSpec {
            id: "gpui",
            display_name: "Native Rust GPUI Desktop",
            role: "ui",
            output_path: "UI_GPUI",
            required_files: &["Cargo.toml (w/ gpui-kit)", "Cargo.lock", "src/main.rs", "src/lib.rs"],
            workflow_summary: "Runs, builds, checks, and tests native GPUI companion via `cargo --locked`.",
        },
        ProvSpec {
            id: "tauri",
            display_name: "Tauri 2 + React Desktop",
            role: "ui",
            output_path: "UI",
            required_files: &["package.json", "src-tauri/Cargo.toml", "src-tauri/tauri.conf.json"],
            workflow_summary: "Runs/builds via `bun install --frozen-lockfile` + `bun tauri dev/build --no-bundle`.",
        },
        ProvSpec {
            id: "legacy_template",
            display_name: "Legacy Monolithic Template",
            role: "template",
            output_path: "Firmware + protocol + UI",
            required_files: &["justfile", "pinora.toml", "Firmware_Templates/Cargo.toml", "protocol/Cargo.toml", "UI/package.json"],
            workflow_summary: "Classic full-tree scaffold via `scaffold.rs` requiring `UI/` and `justfile`.",
        },
    ];

    let active_profile = config.profiles.iter().find(|p| p.is_active);
    let mut active_source_names: BTreeSet<&str> = BTreeSet::new();
    if let Some(p) = active_profile {
        for s in [&p.template, &p.firmware, &p.ui, &p.protocol]
            .into_iter()
            .flatten()
        {
            active_source_names.insert(s.as_str());
        }
    }

    specs
        .into_iter()
        .map(|spec| {
            let in_source = source
                .implemented_providers
                .iter()
                .any(|p| p == spec.id);
            let configured_sources: Vec<String> = config
                .sources
                .iter()
                .filter(|s| s.provider == spec.id)
                .map(|s| format!("{} ({})", s.name, s.kind))
                .collect();
            let is_active = config
                .sources
                .iter()
                .any(|s| s.provider == spec.id && active_source_names.contains(s.name.as_str()));

            let status = if is_active && spec.id == "legacy_template" && !config.exists {
                "legacy_default"
            } else if is_active {
                "configured_active"
            } else if in_source {
                "implemented_in_source"
            } else {
                "unsupported"
            };

            let template_match = template.and_then(|t| {
                if t.workspace_status != "ready" {
                    return None;
                }
                match spec.id {
                    "esp_idf_rust" => t.firmware.as_ref().map(|f| {
                        format!(
                            "Matches local `{}` ({} variant)",
                            f.root_relative_path,
                            f.variants.len()
                        )
                    }),
                    "rust" => t.protocol.as_ref().map(|p| {
                        format!(
                            "Matches local `{}` ({})",
                            p.relative_path,
                            p.crate_name.as_deref().unwrap_or("protocol")
                        )
                    }),
                    "gpui" => t
                        .ui_variants
                        .iter()
                        .find(|u| u.framework.contains("GPUI"))
                        .map(|u| format!("Matches local `{}` ({})", u.relative_path, u.framework)),
                    "tauri" => t
                        .ui_variants
                        .iter()
                        .find(|u| u.framework.contains("Tauri"))
                        .map(|u| format!("Matches local `{}` ({})", u.relative_path, u.framework)),
                    "legacy_template" => {
                        let has_ui = t.ui_variants.iter().any(|u| u.relative_path == "UI");
                        let has_gpui = t.ui_variants.iter().any(|u| u.relative_path == "UI_GPUI");
                        Some(if has_ui && has_gpui {
                            "Local Template has `UI/` (legacy) AND `UI_GPUI/` (GPUI); legacy scaffold ignores `UI_GPUI/`.".into()
                        } else if has_ui {
                            "Matches local Template `UI/` + `Firmware_Templates/` layout.".into()
                        } else {
                            "Local Template is missing `UI/` required by `legacy_template`.".into()
                        })
                    }
                    _ => None,
                }
            });

            let verified_in_installed = if spec.id == "legacy_template" {
                executable.status == "compatible" || executable.status == "partially_compatible"
            } else {
                executable.supports_provider_flags && executable.status == "compatible"
            };

            let note = if in_source && !verified_in_installed {
                Some("Implemented in local `pinora_cli` source, but not verified in the currently installed/configured executable.".into())
            } else {
                None
            };

            CliProviderInfo {
                id: spec.id.into(),
                display_name: spec.display_name.into(),
                component_role: spec.role.into(),
                output_path: spec.output_path.into(),
                status: status.into(),
                verified_in_source: in_source,
                verified_in_installed,
                required_files: spec.required_files.iter().map(|s| (*s).to_string()).collect(),
                configured_sources,
                template_match,
                workflow_summary: spec.workflow_summary.into(),
                note,
            }
        })
        .collect()
}
