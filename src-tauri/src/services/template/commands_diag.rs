use crate::{
    repo_models::RepositorySnapshot,
    services::template::manifests::{normalize_rel_path, read_safe_text},
    template_models::{
        ComponentRelationship, ConfigFileInspection, DevCommandInfo, FirmwareInspection,
        ProtocolInspection, TemplateComponent, TemplateDiagnostic, TemplateManifestInfo,
        UiVariantInfo,
    },
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Debug, Clone, Default)]
pub struct JustfileAnalysis {
    pub present: bool,
    pub config_entry: Option<ConfigFileInspection>,
    pub commands: Vec<DevCommandInfo>,
    /// Targets referenced by default UI recipes (`run-ui`, `build-ui`, `check-ui`, `test-ui`).
    pub default_ui_targets: Vec<String>,
    /// Targets referenced by `legacy-ui-*` recipes.
    pub legacy_ui_targets: Vec<String>,
    pub aliases: BTreeMap<String, String>,
}

/// Parses `justfile` recipes, comments, and aliases in read-only mode without executing `just`.
pub fn parse_justfile(root: &Path, ui_variants: &[UiVariantInfo]) -> JustfileAnalysis {
    let path = root.join("justfile");
    if !path.exists() {
        return JustfileAnalysis {
            present: false,
            config_entry: Some(ConfigFileInspection {
                id: "cfg:justfile".into(),
                name: "justfile".into(),
                relative_path: "justfile".into(),
                category: "build".into(),
                status: "missing".into(),
                summary: "No root `justfile` found.".into(),
                error: None,
                openable: false,
            }),
            ..Default::default()
        };
    }

    let raw = match read_safe_text(&path) {
        Ok(text) => text,
        Err(err) => {
            return JustfileAnalysis {
                present: true,
                config_entry: Some(ConfigFileInspection {
                    id: "cfg:justfile".into(),
                    name: "justfile".into(),
                    relative_path: "justfile".into(),
                    category: "build".into(),
                    status: "invalid".into(),
                    summary: "Unable to read root `justfile`.".into(),
                    error: Some(err),
                    openable: false,
                }),
                ..Default::default()
            };
        }
    };

    let mut analysis = JustfileAnalysis {
        present: true,
        ..Default::default()
    };

    let mut pending_comment: Option<String> = None;
    let mut current_recipe: Option<(String, Option<String>, Vec<String>)> = None;
    let mut recipes: Vec<(String, Option<String>, Vec<String>)> = Vec::new();

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if let Some(rec) = current_recipe.take() {
                recipes.push(rec);
            }
            pending_comment = None;
            continue;
        }
        if let Some(comment) = trimmed.strip_prefix('#') {
            if current_recipe.is_none() {
                let text = comment.trim().to_string();
                if !text.is_empty() {
                    pending_comment = Some(text);
                }
            }
            continue;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some((_, _, body)) = current_recipe.as_mut() {
                body.push(trimmed.to_string());
            }
            continue;
        }

        // Flush previous recipe before handling a new top-level line.
        if let Some(rec) = current_recipe.take() {
            recipes.push(rec);
        }

        if trimmed.starts_with('[') || trimmed.starts_with("set ") {
            pending_comment = None;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("alias ") {
            if let Some((alias_name, target)) = rest.split_once(":=") {
                let name = alias_name.trim().to_string();
                let tgt = target.trim().to_string();
                if !name.is_empty() && !tgt.is_empty() {
                    analysis.aliases.insert(name, tgt);
                }
            }
            pending_comment = None;
            continue;
        }

        // Recipe header: `<name> [params...]: [deps...]`
        if let Some((head, deps)) = trimmed.split_once(':') {
            if head.contains(":=") || head.contains('=') && !head.contains(' ') {
                pending_comment = None;
                continue;
            }
            let recipe_name = head.split_whitespace().next().unwrap_or("").trim();
            if !recipe_name.is_empty()
                && recipe_name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            {
                let mut body = Vec::new();
                if !deps.trim().is_empty() {
                    body.push(format!("deps: {}", deps.trim()));
                }
                current_recipe = Some((recipe_name.to_string(), pending_comment.take(), body));
            } else {
                pending_comment = None;
            }
        } else {
            pending_comment = None;
        }
    }
    if let Some(rec) = current_recipe.take() {
        recipes.push(rec);
    }

    let mut default_ui_set = BTreeSet::new();
    let mut legacy_ui_set = BTreeSet::new();

    for (name, description, body) in &recipes {
        if matches!(name.as_str(), "default" | "help") {
            continue;
        }
        let joined_body = body.join("\n");
        let lower_body = joined_body.to_ascii_lowercase();
        let lower_name = name.to_ascii_lowercase();

        // Detect referenced UI variant directories from recipe body using longest-first
        // token-boundary matching so `UI/` never matches the tail of `UI_GPUI/`.
        let mut sorted_variants: Vec<&UiVariantInfo> = ui_variants.iter().collect();
        sorted_variants.sort_by_key(|a| std::cmp::Reverse(a.relative_path.len()));

        let mut matched_ui: Option<String> = None;
        for variant in sorted_variants {
            let rel = normalize_rel_path(&variant.relative_path);
            if body_references_dir(&joined_body, &rel) {
                matched_ui = Some(variant.display_name.clone());
                if matches!(
                    lower_name.as_str(),
                    "run-ui" | "build-ui" | "check-ui" | "test-ui" | "ui-release"
                ) {
                    default_ui_set.insert(rel.clone());
                } else if lower_name.starts_with("legacy-ui") {
                    legacy_ui_set.insert(rel.clone());
                }
                break;
            }
        }

        let writes_hardware = matches!(lower_name.as_str(), "flash" | "build-all" | "hw-test")
            || lower_body.contains("espflash")
            || lower_body.contains("-action flash")
            || lower_body.contains("-action buildall");

        let category = if writes_hardware {
            "hardware"
        } else if lower_name.contains("doctor") {
            "doctor"
        } else if lower_name.contains("clean") {
            "clean"
        } else if lower_name.contains("test") {
            "test"
        } else if lower_name.contains("check") {
            "check"
        } else if lower_name.contains("run") || lower_name == "ui-release" {
            "run"
        } else if lower_name.contains("build") {
            "build"
        } else {
            "other"
        };

        let component_id = if lower_name.contains("firmware") {
            Some("firmware".into())
        } else if lower_name.contains("protocol") {
            Some("protocol".into())
        } else if lower_name.contains("ui") {
            matched_ui.as_ref().and_then(|dn| {
                ui_variants
                    .iter()
                    .find(|v| &v.display_name == dn)
                    .map(|v| v.id.clone())
            })
        } else if lower_name == "hw-test" {
            Some("test:hardware-probe".into())
        } else {
            None
        };

        let mut prerequisites = vec!["just".to_string()];
        if lower_body.contains("+esp-") || lower_body.contains("pinora-esp32.ps1") {
            prerequisites.push("ESP-IDF Rust toolchain (esp-1.93)".into());
        } else if lower_body.contains("cargo ") {
            prerequisites.push("Rust / Cargo toolchain".into());
        }
        if lower_body.contains("bun ") {
            prerequisites.push("Bun runtime".into());
        }
        if lower_body.contains("tauri ") {
            prerequisites.push("Tauri / WebView2 prerequisites".into());
        }
        if writes_hardware {
            prerequisites.push("Connected ESP32 hardware".into());
        }

        let limitation = if writes_hardware {
            Some("Writes or probes physical ESP32 hardware; inspect-only in Studio Phase 06 (not executed automatically).".into())
        } else {
            None
        };

        analysis.commands.push(DevCommandInfo {
            id: format!("just:{name}"),
            name: name.clone(),
            invocation: format!("just {name}"),
            description: description.clone(),
            source: "justfile".into(),
            component_id,
            working_dir: ".".into(),
            prerequisites,
            ui_variant: matched_ui,
            category: category.into(),
            available: true,
            writes_hardware,
            limitation,
        });
    }

    for (alias_name, target) in &analysis.aliases {
        let target_cmd = analysis
            .commands
            .iter()
            .find(|c| c.name == *target)
            .cloned();
        let writes_hardware = target_cmd
            .as_ref()
            .map(|c| c.writes_hardware)
            .unwrap_or(false);
        analysis.commands.push(DevCommandInfo {
            id: format!("just-alias:{alias_name}"),
            name: alias_name.clone(),
            invocation: format!("just {alias_name}"),
            description: Some(format!("Alias for `just {target}`")),
            source: "justfile_alias".into(),
            component_id: target_cmd.as_ref().and_then(|c| c.component_id.clone()),
            working_dir: ".".into(),
            prerequisites: target_cmd
                .as_ref()
                .map(|c| c.prerequisites.clone())
                .unwrap_or_else(|| vec!["just".into()]),
            ui_variant: target_cmd.as_ref().and_then(|c| c.ui_variant.clone()),
            category: target_cmd
                .as_ref()
                .map(|c| c.category.clone())
                .unwrap_or_else(|| "other".into()),
            available: target_cmd.is_some(),
            writes_hardware,
            limitation: target_cmd.and_then(|c| c.limitation),
        });
    }

    analysis.default_ui_targets = default_ui_set.into_iter().collect();
    analysis.legacy_ui_targets = legacy_ui_set.into_iter().collect();

    let summary = format!(
        "{} recipes · {} aliases{}",
        recipes.len(),
        analysis.aliases.len(),
        if analysis.default_ui_targets.is_empty() {
            String::new()
        } else {
            format!(" · default UI: {}", analysis.default_ui_targets.join(", "))
        }
    );

    analysis.config_entry = Some(ConfigFileInspection {
        id: "cfg:justfile".into(),
        name: "justfile".into(),
        relative_path: "justfile".into(),
        category: "build".into(),
        status: "valid".into(),
        summary,
        error: None,
        openable: true,
    });

    analysis
}

/// Checks whether a `justfile` recipe body references `dir` as a standalone path token
/// (e.g. `cd UI`, `UI/Cargo.toml`, `--manifest-path UI_GPUI/Cargo.toml`) without
/// accidentally matching a suffix of another identifier like `UI_GPUI/`.
fn body_references_dir(body: &str, dir: &str) -> bool {
    if dir.is_empty() {
        return false;
    }
    let bytes = body.as_bytes();
    let needle = dir.as_bytes();
    let mut start = 0;
    while let Some(pos) = body[start..].find(dir) {
        let abs = start + pos;
        let end = abs + needle.len();
        let left_ok = abs == 0
            || matches!(
                bytes[abs - 1],
                b' ' | b'\t' | b'\n' | b'\r' | b'=' | b'"' | b'\'' | b'('
            );
        let right_ok = end == bytes.len()
            || matches!(
                bytes[end],
                b'/' | b'\\' | b' ' | b'\t' | b'\n' | b'\r' | b'"' | b'\'' | b')' | b'&' | b';'
            );
        if left_ok && right_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

/// Builds verified configuration, compatibility (`MOD-0007`), branch, and structure diagnostics.
#[allow(clippy::too_many_arguments)]
pub fn build_diagnostics(
    manifest: &TemplateManifestInfo,
    components: &[TemplateComponent],
    firmware: Option<&FirmwareInspection>,
    protocol: Option<&ProtocolInspection>,
    ui_variants: &[UiVariantInfo],
    justfile: &JustfileAnalysis,
    repository: &RepositorySnapshot,
    relationships: &[ComponentRelationship],
    skipped_links: &[String],
) -> Vec<TemplateDiagnostic> {
    let mut diagnostics = Vec::new();

    // 1. Manifest presence / validity diagnostics.
    match manifest.status.as_str() {
        "missing" => diagnostics.push(TemplateDiagnostic {
            id: "diag:manifest-missing".into(),
            severity: "warning".into(),
            category: "configuration".into(),
            title: "Template manifest `pinora.toml` is missing".into(),
            detail: "Workspace components were discovered dynamically from local manifests, but no root `pinora.toml` metadata file was found.".into(),
            relative_path: Some("pinora.toml".into()),
            remediation: Some("Verify that the configured local path points to a Pinora Template checkout root.".into()),
        }),
        "invalid" => diagnostics.push(TemplateDiagnostic {
            id: "diag:manifest-invalid".into(),
            severity: "error".into(),
            category: "configuration".into(),
            title: "Malformed `pinora.toml`".into(),
            detail: manifest
                .error
                .clone()
                .unwrap_or_else(|| "Unable to parse `pinora.toml` as valid TOML.".into()),
            relative_path: Some("pinora.toml".into()),
            remediation: Some("Open `pinora.toml` in VS Code and fix the TOML syntax error. Studio will not rewrite it.".into()),
        }),
        _ => {}
    }

    // 2. Missing declared components vs discovered additional components.
    for comp in components {
        if comp.origin == "declared_missing" {
            diagnostics.push(TemplateDiagnostic {
                id: format!("diag:missing-declared:{}", comp.id),
                severity: "error".into(),
                category: "configuration".into(),
                title: format!("Declared component `{}` is missing on disk", comp.relative_path),
                detail: format!(
                    "`pinora.toml` declares `{}` at `{}`, but that path does not exist in the current local checkout.",
                    comp.name, comp.relative_path
                ),
                relative_path: Some("pinora.toml".into()),
                remediation: Some("Confirm the checked-out branch or update `pinora.toml` manually in VS Code.".into()),
            });
        } else if comp.availability == "invalid_manifest" {
            diagnostics.push(TemplateDiagnostic {
                id: format!("diag:invalid-manifest:{}", comp.id),
                severity: "error".into(),
                category: "configuration".into(),
                title: format!("Malformed manifest inside `{}`", comp.relative_path),
                detail: comp.notes.join(" "),
                relative_path: Some(comp.relative_path.clone()),
                remediation: Some(
                    "Inspect the component manifest in VS Code to repair syntax errors.".into(),
                ),
            });
        }
    }

    // 3. MOD-0007: pinora.toml UI path vs justfile default UI target & multiple UI variants.
    let declared_ui = manifest
        .declared_paths
        .get("ui")
        .map(|s| normalize_rel_path(s));
    if let Some(decl_ui) = &declared_ui {
        if !justfile.default_ui_targets.is_empty()
            && !justfile.default_ui_targets.iter().any(|t| t == decl_ui)
        {
            diagnostics.push(TemplateDiagnostic {
                id: "diag:mod0007-ui-config-mismatch".into(),
                severity: "warning".into(),
                category: "compatibility".into(),
                title: "UI configuration discrepancy between `pinora.toml` and `justfile` (MOD-0007)".into(),
                detail: format!(
                    "`pinora.toml` declares `[paths].ui = \"{decl_ui}\"`, while the current branch's `justfile` targets `{}` for default UI recipes (`run-ui`, `build-ui`, `check-ui`, `test-ui`). Pinora CLI scaffolding (`pinora_cli`) historically expects `UI/`.",
                    justfile.default_ui_targets.join(", ")
                ),
                relative_path: Some("pinora.toml".into()),
                remediation: Some("Review UI variant selection before scaffolding projects or updating `pinora_cli` compatibility in Phase 07.".into()),
            });
        }
    }

    if ui_variants.len() > 1 {
        let names: Vec<&str> = ui_variants
            .iter()
            .map(|v| v.relative_path.as_str())
            .collect();
        diagnostics.push(TemplateDiagnostic {
            id: "diag:multiple-ui-variants".into(),
            severity: "info".into(),
            category: "compatibility".into(),
            title: format!("Multiple desktop UI variants present ({})", names.join(", ")),
            detail: "This local checkout contains multiple desktop UI implementations simultaneously. Current `pinora_cli` scaffolding targets `UI/` by default unless updated for multi-variant or GPUI templates.".into(),
            relative_path: None,
            remediation: Some("Inspect each UI variant card to see which one is declared in `pinora.toml` versus targeted by `justfile`.".into()),
        });
    }

    // 4. Product identity overlap warning (GPUI crate named `pinora-studio`).
    for variant in ui_variants {
        if let Some(note) = &variant.product_identity_note {
            diagnostics.push(TemplateDiagnostic {
                id: format!("diag:product-overlap:{}", variant.id),
                severity: "info".into(),
                category: "structure".into(),
                title: format!(
                    "Package naming overlap in `{}` (`{}`)",
                    variant.relative_path,
                    variant.package_name.as_deref().unwrap_or("pinora-studio")
                ),
                detail: note.clone(),
                relative_path: Some(variant.relative_path.clone()),
                remediation: None,
            });
        }
    }

    // 5. Version consistency across Template manifests.
    let mut version_map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    if let Some(v) = &manifest.project_version {
        version_map
            .entry(v.clone())
            .or_default()
            .push("pinora.toml".into());
    }
    if let Some(fw) = firmware {
        for v in &fw.variants {
            if let Some(ver) = &v.version {
                version_map
                    .entry(ver.clone())
                    .or_default()
                    .push(v.relative_path.clone());
            }
        }
    }
    if let Some(proto) = protocol {
        if let Some(ver) = &proto.version {
            version_map
                .entry(ver.clone())
                .or_default()
                .push(proto.relative_path.clone());
        }
    }
    for ui in ui_variants {
        if let Some(ver) = &ui.declared_version {
            version_map
                .entry(ver.clone())
                .or_default()
                .push(ui.relative_path.clone());
        }
    }
    if version_map.len() > 1 {
        let summary: Vec<String> = version_map
            .iter()
            .map(|(ver, sources)| format!("{ver} ({})", sources.join(", ")))
            .collect();
        diagnostics.push(TemplateDiagnostic {
            id: "diag:version-drift".into(),
            severity: "warning".into(),
            category: "compatibility".into(),
            title: "Component manifest versions differ across the Template workspace".into(),
            detail: format!("Observed multiple declared versions: {}.", summary.join("; ")),
            relative_path: Some("pinora.toml".into()),
            remediation: Some("Check whether the version difference is intentional before cutting a template release.".into()),
        });
    }

    // 6. Branch-awareness diagnostic when checked-out branch differs from remote default branch.
    if let (Some(active), Some(default_branch)) = (
        repository.local.active_branch.as_deref(),
        repository.remote.default_branch.as_deref(),
    ) {
        if active != default_branch {
            diagnostics.push(TemplateDiagnostic {
                id: "diag:branch-non-default".into(),
                severity: "info".into(),
                category: "branch".into(),
                title: format!(
                    "Local checkout is on `{active}` (remote default is `{default_branch}`)"
                ),
                detail: format!(
                    "This component inventory reflects the local `{active}` working tree. Branch-specific components (such as `UI_GPUI/`) may not exist on `{default_branch}`."
                ),
                relative_path: None,
                remediation: None,
            });
        }
    }

    // 7. Boundary protection notice if symlinks/junctions were skipped.
    if !skipped_links.is_empty() {
        diagnostics.push(TemplateDiagnostic {
            id: "diag:skipped-links".into(),
            severity: "warning".into(),
            category: "security".into(),
            title: format!(
                "Skipped {} symbolic link / directory junction entr{}",
                skipped_links.len(),
                if skipped_links.len() == 1 { "y" } else { "ies" }
            ),
            detail: format!(
                "Blocked traversal outside the Template root for: {}.",
                skipped_links.join(", ")
            ),
            relative_path: skipped_links.first().cloned(),
            remediation: None,
        });
    }

    // 8. Protocol linkage confirmation notice if protocol exists with zero verified consumers.
    if let Some(proto) = protocol {
        let has_dep = relationships
            .iter()
            .any(|r| r.kind == "declared_dependency" && r.to_id == "protocol");
        if !has_dep && !components.is_empty() {
            diagnostics.push(TemplateDiagnostic {
                id: "diag:protocol-no-consumers".into(),
                severity: "info".into(),
                category: "structure".into(),
                title: format!(
                    "No local component declares a Cargo path dependency on `{}`",
                    proto.crate_name.as_deref().unwrap_or(&proto.relative_path)
                ),
                detail: "Studio only reports protocol integration when a component's `Cargo.toml` explicitly declares a path dependency on the protocol crate.".into(),
                relative_path: Some(proto.relative_path.clone()),
                remediation: None,
            });
        }
    }

    diagnostics
}
