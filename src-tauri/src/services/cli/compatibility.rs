use crate::{
    cli_models::{
        CliCompatibilityCheck, CliConfigurationInfo, CliDiagnostic, CliExecutableInfo,
        CliProviderInfo, CliRegistryInfo, CliSourceInfo,
    },
    template_models::TemplateWorkspaceSnapshot,
};

/// Evaluates cross-ecosystem compatibility (`MOD-0007`) across the installed CLI
/// executable, local `pinora_cli` source checkout, Pinora Template workspace,
/// project registries, and Studio's current workflow/discovery contracts.
pub fn evaluate_compatibility(
    executable: &CliExecutableInfo,
    source: &CliSourceInfo,
    registry: &CliRegistryInfo,
    config: &CliConfigurationInfo,
    providers: &[CliProviderInfo],
    template: Option<&TemplateWorkspaceSnapshot>,
) -> (Vec<CliCompatibilityCheck>, Vec<CliDiagnostic>) {
    let mut checks = Vec::new();
    let mut diagnostics = Vec::new();

    // 1. Installed CLI vs Studio workflow adapter.
    let (exec_compat, exec_summary, exec_detail) = match executable.status.as_str() {
        "compatible" => (
            "compatible",
            "Installed CLI satisfies Studio's current workflow adapter",
            format!(
                "Verified `{}` at `{}` with all required workflow commands (`create`, `build`, `check`, `test`, `dev`, `--template`, `--ref`).",
                executable.reported_version.as_deref().unwrap_or("unknown"),
                executable.resolved_path.as_deref().unwrap_or("?")
            ),
        ),
        "partially_compatible" => (
            "partial",
            "Installed CLI supports only a subset of Studio workflows",
            format!(
                "Missing required tokens: {}. Some Studio actions will fail until a compatible CLI binary is configured in Settings.",
                executable.missing_capabilities.join(", ")
            ),
        ),
        "not_installed" | "not_found" => (
            "incompatible",
            "No usable Pinora CLI executable configured or found",
            executable.detail.clone(),
        ),
        _ => (
            "incompatible",
            "Installed CLI executable is outdated or failed contract verification",
            executable.detail.clone(),
        ),
    };
    checks.push(CliCompatibilityCheck {
        id: "compat:installed-studio".into(),
        area: "Installed CLI ↔ Studio Workflows".into(),
        status: exec_compat.into(),
        summary: exec_summary.into(),
        detail: exec_detail,
        evidence: format!(
            "Probed status: {} ({} commands detected)",
            executable.status,
            executable.supported_commands.len()
        ),
    });

    if executable.status != "compatible" {
        diagnostics.push(CliDiagnostic {
            id: "diag:cli-executable-status".into(),
            severity: if executable.status == "partially_compatible" {
                "warning"
            } else {
                "error"
            }
            .into(),
            category: "executable".into(),
            title: format!("Installed Pinora CLI is {}", executable.status.replace('_', " ")),
            detail: executable.detail.clone(),
            remediation: Some(
                "Configure a compatible `pinora` executable path in Settings & tools (Studio never rebuilds or replaces CLI binaries automatically).".into(),
            ),
        });
    }

    // 2. Installed binary vs local CLI source checkout drift.
    if source.available {
        let src_ver = source.manifest_version.as_deref().unwrap_or("unknown");
        let inst_ver = executable
            .reported_version
            .as_deref()
            .unwrap_or("unavailable");
        let source_has_more = source.source_commands.len() > executable.supported_commands.len();

        let (drift_status, drift_summary, drift_detail) = if !executable.available {
            (
                "attention",
                "Local CLI source exists, but no installed executable is available",
                format!(
                    "Local `pinora_cli` source (v{src_ver}) declares {} commands, but no runnable `pinora` executable was discovered.",
                    source.source_commands.len()
                ),
            )
        } else if executable.status != "compatible" || source_has_more {
            (
                "attention",
                "Installed binary lags behind local `pinora_cli` source checkout",
                format!(
                    "Installed binary reports `{inst_ver}` ({} commands) whereas local source v{src_ver} declares {} commands (including clap providers/config/projects). Matching version strings (`0.1.0`) do not imply matching capabilities.",
                    executable.supported_commands.len(),
                    source.source_commands.len()
                ),
            )
        } else {
            (
                "compatible",
                "Installed binary command surface aligns with local source",
                format!(
                    "Both installed binary (`{inst_ver}`) and local source (v{src_ver}) expose {} commands. Build provenance remains unknown without embedded commit metadata.",
                    executable.supported_commands.len()
                ),
            )
        };

        checks.push(CliCompatibilityCheck {
            id: "compat:installed-vs-source".into(),
            area: "Installed Binary ↔ Local CLI Source".into(),
            status: drift_status.into(),
            summary: drift_summary.into(),
            detail: drift_detail.clone(),
            evidence: format!(
                "Source v{src_ver} ({} cmds) vs Installed `{inst_ver}` ({} cmds)",
                source.source_commands.len(),
                executable.supported_commands.len()
            ),
        });

        if drift_status == "attention" {
            diagnostics.push(CliDiagnostic {
                id: "diag:cli-version-drift".into(),
                severity: "warning".into(),
                category: "version".into(),
                title: "Installed CLI executable differs from local `pinora_cli` source".into(),
                detail: drift_detail,
                remediation: Some(
                    "Build or point Settings to an updated `pinora` binary manually if you want Studio to use newly developed CLI capabilities.".into(),
                ),
            });
        }
    }

    // 3. MOD-0007: GPUI & Tauri UI provider compatibility with Pinora Template.
    let gpui_in_source = providers
        .iter()
        .any(|p| p.id == "gpui" && p.verified_in_source);
    let gpui_in_installed = providers
        .iter()
        .any(|p| p.id == "gpui" && p.verified_in_installed);
    let template_has_gpui = template.is_some_and(|t| {
        t.ui_variants
            .iter()
            .any(|u| u.framework.contains("GPUI") || u.relative_path == "UI_GPUI")
    });
    let template_has_tauri = template.is_some_and(|t| {
        t.ui_variants
            .iter()
            .any(|u| u.framework.contains("Tauri") || u.relative_path == "UI")
    });

    let (gpui_status, gpui_summary, gpui_detail) = if gpui_in_installed {
        (
            "compatible",
            "GPUI provider supported by installed CLI & local source",
            "Installed CLI supports composable provider profiles including `gpui` (`UI_GPUI` w/ `gpui-kit`), while default profile remains `classic_template` unless configured.".into(),
        )
    } else if gpui_in_source {
        (
            "partial",
            "GPUI provider implemented in `pinora_cli` source, not active in default/installed CLI (MOD-0007)",
            format!(
                "Local `pinora_cli/src/providers.rs` now implements composable `gpui` (`UI_GPUI`) and `tauri` (`UI`) providers, resolving the earlier source-level gap. However, default `config.json` profile (`classic_template`) still uses `legacy_template` targeting `UI/` on `main`, and the installed executable does not expose provider commands.{}",
                if template_has_gpui {
                    " Local Template checkout currently includes `UI_GPUI/`."
                } else {
                    ""
                }
            ),
        )
    } else {
        (
            "incompatible",
            "GPUI provider not detected in CLI source or installed binary",
            "Neither the installed executable nor the inspected CLI source advertises a `gpui` provider.".into(),
        )
    };
    checks.push(CliCompatibilityCheck {
        id: "compat:gpui-provider".into(),
        area: "GPUI & Tauri UI Scaffolding (MOD-0007)".into(),
        status: gpui_status.into(),
        summary: gpui_summary.into(),
        detail: gpui_detail.clone(),
        evidence: format!(
            "Source gpui={} · Installed gpui={} · Template UI={} / UI_GPUI={}",
            gpui_in_source, gpui_in_installed, template_has_tauri, template_has_gpui
        ),
    });

    if gpui_status != "compatible" {
        diagnostics.push(CliDiagnostic {
            id: "diag:mod0007-gpui-scaffolding".into(),
            severity: "warning".into(),
            category: "compatibility".into(),
            title: "GPUI template scaffolding requires updated CLI binary and provider profile (MOD-0007)".into(),
            detail: gpui_detail,
            remediation: Some(
                "Configure a compatible Pinora CLI executable in Settings and select a GPUI or Tauri provider profile in the Create Project dialog.".into(),
            ),
        });
    }

    // 4. Registry & `.pinora/project_config.json` schema compatibility (v1 vs v2).
    let has_v2_entries = registry
        .entries
        .iter()
        .any(|e| e.project_config_schema == "v2_components");
    let (reg_status, reg_summary, reg_detail) = if registry
        .legacy_registry_status
        .starts_with("invalid")
        || registry.versioned_index_status.starts_with("invalid")
    {
        (
            "incompatible",
            "CLI project registry contains malformed JSON",
            registry.consistency_summary.clone(),
        )
    } else if source.supports_versioned_projects {
        (
            if registry.missing_count > 0 || registry.invalid_count > 0 || !registry.duplicate_ids.is_empty() {
                "attention"
            } else {
                "compatible"
            },
            if has_v2_entries || registry.versioned_index_exists {
                "Dual registries (`projects.json` + `esp_rust_projects.json`) and schema v1/v2 manifests aligned"
            } else {
                "Studio supports both modern `projects.json` (v2) and legacy `esp_rust_projects.json` (v1)"
            },
            format!(
                "Studio discovers and inspects both versioned `${{PINORA_HOME:-~/.pinora}}/projects.json` (schema v2 `components` manifests) and legacy `esp_rust_projects.json` (schema v1) read-only while preserving stable project identity keys. {}",
                registry.consistency_summary
            ),
        )
    } else {
        (
            "compatible",
            "Legacy v1 `esp_rust_projects.json` registry contract aligned",
            registry.consistency_summary.clone(),
        )
    };
    checks.push(CliCompatibilityCheck {
        id: "compat:registry-schema".into(),
        area: "Project Registry & Manifest Schema (v1 / v2)".into(),
        status: reg_status.into(),
        summary: reg_summary.into(),
        detail: reg_detail,
        evidence: format!(
            "Legacy entries: {} · Versioned entries: {} · CLI source v2: {}",
            registry.legacy_entry_count,
            registry.versioned_entry_count,
            source.supports_versioned_projects
        ),
    });

    if !registry.duplicate_ids.is_empty()
        || registry.missing_count > 0
        || registry.invalid_count > 0
    {
        diagnostics.push(CliDiagnostic {
            id: "diag:registry-health".into(),
            severity: if registry.invalid_count > 0 {
                "error"
            } else {
                "warning"
            }
            .into(),
            category: "registry".into(),
            title: "CLI project registry contains entries needing attention".into(),
            detail: registry.consistency_summary.clone(),
            remediation: Some(
                "Review the Registry tab to locate missing folders or duplicate UUIDs. Studio never modifies CLI registries.".into(),
            ),
        });
    }

    // 5. CLI configuration health.
    if config.status == "invalid" || config.status == "unreadable" {
        diagnostics.push(CliDiagnostic {
            id: "diag:cli-config-invalid".into(),
            severity: "error".into(),
            category: "configuration".into(),
            title: "CLI `config.json` is invalid or unreadable".into(),
            detail: config
                .error
                .clone()
                .unwrap_or_else(|| "Unable to validate CLI config.json.".into()),
            remediation: Some(
                "Open `config.json` in VS Code or run `pinora config validate` to inspect the schema error.".into(),
            ),
        });
    }

    // 6. Progress & machine output contract (`--json` vs NDJSON).
    checks.push(CliCompatibilityCheck {
        id: "compat:output-progress".into(),
        area: "Progress Events & Machine Output (`--json`)".into(),
        status: if source.supports_json_envelope {
            "compatible"
        } else {
            "unknown"
        }
        .into(),
        summary: if source.supports_json_envelope {
            "Default NDJSON progress preserved; bounded `--json` envelope available in source"
        } else {
            "Legacy NDJSON progress contract expected"
        }
        .into(),
        detail: "Studio's process runner parses default stdout NDJSON progress events (`task`, `stage`, `message`, `step`, `total`). Newer `pinora_cli` source preserves NDJSON by default and adds an opt-in bounded (8 MiB) `--json` schema v1 envelope.".into(),
        evidence: format!(
            "Source `--json` envelope: {} · Installed `--json`: {}",
            source.supports_json_envelope, executable.supports_json_output
        ),
    });

    (checks, diagnostics)
}
