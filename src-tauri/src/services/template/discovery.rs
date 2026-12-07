use crate::{
    config::display_path,
    repo_models::RepositorySnapshot,
    services::template::{
        commands_diag::{build_diagnostics, parse_justfile},
        manifests::{
            is_excluded_dir_name, is_sensitive_file_name, is_symlink_or_reparse,
            normalize_rel_path, parse_cargo_config, parse_cargo_toml, parse_package_json,
            parse_pinora_toml, parse_rust_toolchain, parse_tauri_conf, read_safe_text,
            ParsedCargoManifest,
        },
    },
    template_models::{
        ComponentRelationship, ConfigFileInspection, DevCommandInfo, DocInventoryItem,
        FirmwareInspection, FirmwareVariantInfo, ProtocolInspection, TemplateComponent,
        TemplateDiagnostic, TemplateManifestInfo, TestInventoryItem, UiVariantInfo,
    },
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

pub struct DiscoveredWorkspace {
    pub workspace_status: String,
    pub template_name: String,
    pub declared_version: Option<String>,
    pub manifest: TemplateManifestInfo,
    pub components: Vec<TemplateComponent>,
    pub firmware: Option<FirmwareInspection>,
    pub protocol: Option<ProtocolInspection>,
    pub ui_variants: Vec<UiVariantInfo>,
    pub configs: Vec<ConfigFileInspection>,
    pub commands: Vec<DevCommandInfo>,
    pub relationships: Vec<ComponentRelationship>,
    pub docs: Vec<DocInventoryItem>,
    pub tests: Vec<TestInventoryItem>,
    pub diagnostics: Vec<TemplateDiagnostic>,
}

/// Runs a bounded, strictly read-only inspection of a verified Template root directory.
pub fn discover_template_workspace(
    canonical_root: &Path,
    repository: &RepositorySnapshot,
) -> DiscoveredWorkspace {
    let (manifest, pinora_cfg) = parse_pinora_toml(canonical_root);
    let mut configs = vec![pinora_cfg];
    let mut components: Vec<TemplateComponent> = Vec::new();
    let mut firmware_variants: Vec<FirmwareVariantInfo> = Vec::new();
    let mut ui_variants: Vec<UiVariantInfo> = Vec::new();
    let mut protocol: Option<ProtocolInspection> = None;
    let mut commands: Vec<DevCommandInfo> = Vec::new();
    let mut relationships: Vec<ComponentRelationship> = Vec::new();
    let mut docs: Vec<DocInventoryItem> = Vec::new();
    let mut tests: Vec<TestInventoryItem> = Vec::new();
    let mut skipped_links: Vec<String> = Vec::new();
    let mut cargo_dep_records: Vec<(String, String, PathBuf, ParsedCargoManifest)> = Vec::new();

    let github_tree_base = build_github_tree_base(repository);

    // Collect immediate top-level entries safely (no symlink/junction traversal).
    let mut top_dirs: Vec<(String, PathBuf)> = Vec::new();
    let mut top_files: Vec<(String, PathBuf, u64)> = Vec::new();
    if let Ok(entries) = fs::read_dir(canonical_root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if is_symlink_or_reparse(&meta) {
                skipped_links.push(name);
                continue;
            }
            if meta.is_dir() {
                if !is_excluded_dir_name(&name) {
                    top_dirs.push((name, path));
                }
            } else if meta.is_file() && !is_sensitive_file_name(&name) {
                top_files.push((name, path, meta.len()));
            }
        }
    }
    top_dirs.sort_by(|a, b| a.0.cmp(&b.0));
    top_files.sort_by(|a, b| a.0.cmp(&b.0));

    let declared_paths_norm: BTreeMap<String, String> = manifest
        .declared_paths
        .iter()
        .map(|(k, v)| (k.clone(), normalize_rel_path(v)))
        .collect();
    let declared_rel_set: BTreeSet<String> = declared_paths_norm.values().cloned().collect();

    let declared_fw = declared_paths_norm.get("firmware").cloned();
    let declared_ui = declared_paths_norm.get("ui").cloned();
    let declared_proto = declared_paths_norm.get("protocol").cloned();

    let mut inspected_rels: BTreeSet<String> = BTreeSet::new();
    let mut firmware_root_rel: Option<String> = None;

    // 1. Inspect every top-level directory dynamically based on manifest evidence.
    for (name, dir_path) in &top_dirs {
        let rel = normalize_rel_path(name);
        let is_declared = declared_rel_set.contains(&rel);

        // Skip pure documentation/meta dirs from component discovery (handled in docs/tests inventory).
        if matches!(
            rel.to_ascii_lowercase().as_str(),
            "docs" | "audit" | "release" | "test" | ".github" | ".espconfig" | "scripts"
        ) {
            continue;
        }

        if rel.eq_ignore_ascii_case("tests") {
            inspect_tests_directory(
                canonical_root,
                dir_path,
                &github_tree_base,
                &mut components,
                &mut tests,
                &mut configs,
                &mut cargo_dep_records,
                &mut skipped_links,
            );
            inspected_rels.insert(rel);
            continue;
        }

        let has_cargo = is_regular_file(&dir_path.join("Cargo.toml"));
        let has_pkg_json = is_regular_file(&dir_path.join("package.json"));
        let has_tauri_cargo = is_regular_file(&dir_path.join("src-tauri/Cargo.toml"));
        let has_sdkconfig = is_regular_file(&dir_path.join("sdkconfig.defaults"));

        // Detect sub-variant firmware directories (e.g., Firmware_Templates/esp32s3/Cargo.toml).
        let sub_cargo_dirs = if !has_cargo && !has_pkg_json {
            find_immediate_cargo_subdirs(dir_path, &mut skipped_links)
        } else {
            vec![]
        };

        if !has_cargo && !has_pkg_json && !has_tauri_cargo && sub_cargo_dirs.is_empty() {
            // Directory has no recognized package manifest; only include if explicitly declared in pinora.toml.
            if is_declared {
                inspected_rels.insert(rel.clone());
                components.push(TemplateComponent {
                    id: component_id_for(&rel),
                    name: name.clone(),
                    category: category_from_declared_key(&declared_paths_norm, &rel),
                    origin: "declared_and_discovered".into(),
                    availability: "partial".into(),
                    relative_path: rel.clone(),
                    absolute_path: Some(display_path(dir_path)),
                    framework: None,
                    language: None,
                    package_name: None,
                    declared_version: None,
                    build_system: None,
                    entry_point: None,
                    description: Some("Declared directory present without a Cargo.toml or package.json manifest.".into()),
                    manifest_files: vec![],
                    config_files: vec![],
                    dependencies: vec![],
                    notes: vec!["No Cargo.toml or package.json manifest was found inside this declared directory.".into()],
                    github_url: github_url_for(&github_tree_base, &rel),
                });
            }
            continue;
        }

        inspected_rels.insert(rel.clone());

        // Case A: Multiple nested Cargo firmware variants under a container folder.
        if !sub_cargo_dirs.is_empty()
            && (declared_fw.as_deref() == Some(rel.as_str())
                || rel.to_ascii_lowercase().contains("firmware"))
        {
            firmware_root_rel = Some(rel.clone());
            for (sub_name, sub_path) in sub_cargo_dirs {
                let sub_rel = format!("{rel}/{sub_name}");
                inspect_firmware_crate(
                    canonical_root,
                    &sub_path,
                    &sub_rel,
                    is_declared,
                    &github_tree_base,
                    &mut components,
                    &mut firmware_variants,
                    &mut configs,
                    &mut cargo_dep_records,
                );
            }
            continue;
        }

        // Parse primary Cargo.toml if present to classify accurately from evidence (not just dir name).
        let cargo_opt = if has_cargo {
            Some(parse_cargo_toml(&dir_path.join("Cargo.toml")))
        } else {
            None
        };

        let is_firmware_evidence = declared_fw.as_deref() == Some(rel.as_str())
            || has_sdkconfig
            || cargo_opt.as_ref().is_some_and(|c| {
                c.dependencies
                    .iter()
                    .any(|d| d.starts_with("esp-idf") || d.starts_with("esp-hal"))
                    || c.patched_crates.iter().any(|p| p.starts_with("esp-idf"))
            });

        let is_protocol_evidence = declared_proto.as_deref() == Some(rel.as_str())
            || rel.eq_ignore_ascii_case("protocol")
            || cargo_opt.as_ref().is_some_and(|c| {
                c.package_name
                    .as_deref()
                    .is_some_and(|n| n.to_ascii_lowercase().contains("protocol"))
            });

        let is_gpui_evidence = cargo_opt.as_ref().is_some_and(|c| {
            c.dependencies
                .iter()
                .any(|d| d == "gpui" || d == "gpui-kit")
        });

        let is_tauri_or_web_ui = has_tauri_cargo
            || (has_pkg_json
                && (declared_ui.as_deref() == Some(rel.as_str())
                    || rel.to_ascii_lowercase().starts_with("ui")));

        if is_firmware_evidence && has_cargo {
            firmware_root_rel.get_or_insert_with(|| rel.clone());
            inspect_firmware_crate(
                canonical_root,
                dir_path,
                &rel,
                is_declared,
                &github_tree_base,
                &mut components,
                &mut firmware_variants,
                &mut configs,
                &mut cargo_dep_records,
            );
        } else if is_protocol_evidence && has_cargo {
            inspect_protocol_crate(
                canonical_root,
                dir_path,
                &rel,
                is_declared,
                &github_tree_base,
                &mut components,
                &mut protocol,
                &mut configs,
                &mut tests,
                &mut cargo_dep_records,
            );
        } else if is_gpui_evidence {
            inspect_gpui_ui(
                canonical_root,
                dir_path,
                &rel,
                declared_ui.as_deref() == Some(rel.as_str()),
                &github_tree_base,
                &mut components,
                &mut ui_variants,
                &mut configs,
                &mut cargo_dep_records,
            );
        } else if is_tauri_or_web_ui {
            inspect_tauri_or_web_ui(
                canonical_root,
                dir_path,
                &rel,
                declared_ui.as_deref() == Some(rel.as_str()),
                &github_tree_base,
                &mut components,
                &mut ui_variants,
                &mut configs,
                &mut commands,
                &mut tests,
                &mut cargo_dep_records,
            );
        } else {
            // Unknown or additional standalone component with a valid/invalid Cargo.toml or package.json.
            inspect_unknown_component(
                dir_path,
                &rel,
                is_declared,
                cargo_opt,
                has_pkg_json,
                &github_tree_base,
                &mut components,
                &mut configs,
            );
        }
    }

    // 2. Record any paths declared in `pinora.toml` that are missing on disk.
    for (key, decl_rel) in &declared_paths_norm {
        if decl_rel.is_empty() || key == "config" {
            // `.espConfig` / `.pinora` is workspace metadata, not a missing build component if absent;
            // still record it as a config note if missing.
            if key == "config" && !canonical_root.join(decl_rel).exists() {
                configs.push(ConfigFileInspection {
                    id: format!("cfg:declared:{key}"),
                    name: decl_rel.clone(),
                    relative_path: decl_rel.clone(),
                    category: "workspace".into(),
                    status: "missing".into(),
                    summary: format!(
                        "`pinora.toml` declares `[paths].{key} = \"{decl_rel}\"`, which is not present locally."
                    ),
                    error: None,
                    openable: false,
                });
            }
            continue;
        }
        if !inspected_rels.contains(decl_rel) && !canonical_root.join(decl_rel).exists() {
            let category = match key.as_str() {
                "firmware" => "firmware",
                "ui" => "ui",
                "protocol" => "protocol",
                _ => "unknown",
            };
            components.push(TemplateComponent {
                id: format!("missing:{key}"),
                name: format!("Declared {key} ({decl_rel})"),
                category: category.into(),
                origin: "declared_missing".into(),
                availability: "missing".into(),
                relative_path: decl_rel.clone(),
                absolute_path: None,
                framework: None,
                language: None,
                package_name: None,
                declared_version: None,
                build_system: None,
                entry_point: None,
                description: Some(format!(
                    "Declared in `pinora.toml` under `[paths].{key}`, but absent in this local checkout."
                )),
                manifest_files: vec![],
                config_files: vec![],
                dependencies: vec![],
                notes: vec![format!("Expected directory `{decl_rel}` does not exist.")],
                github_url: None,
            });
        }
    }

    // 3. Assemble FirmwareInspection (transports, module families, board files, docs).
    let firmware = if !firmware_variants.is_empty() {
        let root_rel = firmware_root_rel
            .clone()
            .unwrap_or_else(|| firmware_variants[0].relative_path.clone());
        let fw_dir = canonical_root.join(&root_rel);
        let transports = discover_firmware_transports(&fw_dir);
        let module_families = discover_firmware_modules(&fw_dir, &mut skipped_links);
        let board_files =
            list_rs_files_in(&fw_dir.join("src/board"), &format!("{root_rel}/src/board"));
        let fw_docs = collect_markdown_files(&fw_dir, &root_rel);
        for doc_rel in &fw_docs {
            if let Ok(meta) = fs::symlink_metadata(canonical_root.join(doc_rel)) {
                let title = Path::new(doc_rel)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| doc_rel.clone());
                let cat = if title.to_ascii_lowercase().contains("transport") {
                    "transport"
                } else {
                    "guide"
                };
                docs.push(DocInventoryItem {
                    id: format!("doc:{doc_rel}"),
                    title,
                    relative_path: doc_rel.clone(),
                    category: cat.into(),
                    size_bytes: meta.len(),
                    github_url: github_blob_url(&github_tree_base, doc_rel),
                });
            }
        }
        Some(FirmwareInspection {
            root_relative_path: root_rel,
            variants: firmware_variants,
            transports,
            module_families,
            board_files,
            docs: fw_docs,
        })
    } else {
        None
    };

    // 4. Parse root `justfile` and attach UI target indicators & commands.
    let justfile = parse_justfile(canonical_root, &ui_variants);
    if let Some(cfg) = &justfile.config_entry {
        configs.push(cfg.clone());
    }
    for variant in &mut ui_variants {
        let norm = normalize_rel_path(&variant.relative_path);
        variant.targeted_by_default_just = justfile.default_ui_targets.iter().any(|t| t == &norm);
        for cmd in &justfile.commands {
            if cmd.ui_variant.as_deref() == Some(variant.display_name.as_str())
                && !variant.dev_commands.contains(&cmd.invocation)
            {
                variant.dev_commands.push(cmd.invocation.clone());
            }
        }
    }
    commands.extend(justfile.commands.clone());

    // Add direct Cargo commands for firmware/protocol/GPUI components when no justfile covers them or as component commands.
    if let Some(fw) = &firmware {
        for v in &fw.variants {
            let mut inv = String::from("cargo ");
            if let Some(tc) = &v.toolchain_channel {
                inv.push('+');
                inv.push_str(tc);
                inv.push(' ');
            }
            inv.push_str("check --locked");
            commands.push(DevCommandInfo {
                id: format!("cargo:check:{}", v.id),
                name: format!("Check {} (Cargo)", v.name),
                invocation: inv,
                description: Some(
                    "Type-check firmware crate with its configured Rust toolchain.".into(),
                ),
                source: "cargo".into(),
                component_id: Some(v.id.clone()),
                working_dir: v.relative_path.clone(),
                prerequisites: vec![v
                    .toolchain_channel
                    .as_ref()
                    .map(|t| format!("Rust toolchain ({t})"))
                    .unwrap_or_else(|| "Rust / Cargo toolchain".into())],
                ui_variant: None,
                category: "check".into(),
                available: true,
                writes_hardware: false,
                limitation: None,
            });
        }
    }
    if let Some(proto) = &protocol {
        commands.push(DevCommandInfo {
            id: "cargo:test:protocol".into(),
            name: "Test protocol (all features)".into(),
            invocation: format!(
                "cargo test --manifest-path {}/Cargo.toml --all-features",
                proto.relative_path
            ),
            description: Some("Run protocol wire-format, framing, and HMAC auth tests.".into()),
            source: "cargo".into(),
            component_id: Some("protocol".into()),
            working_dir: ".".into(),
            prerequisites: vec!["Rust / Cargo toolchain".into()],
            ui_variant: None,
            category: "test".into(),
            available: true,
            writes_hardware: false,
            limitation: None,
        });
    }

    // 5. Resolve verified Cargo path dependencies -> relationships & protocol consumers.
    let mut verified_protocol_consumers: BTreeSet<String> = BTreeSet::new();
    let proto_canonical = protocol
        .as_ref()
        .and_then(|p| fs::canonicalize(canonical_root.join(&p.relative_path)).ok());

    for (comp_id, comp_label, comp_dir, cargo) in &cargo_dep_records {
        for dep in &cargo.path_dependencies {
            let dep_target = fs::canonicalize(comp_dir.join(&dep.path)).ok();
            if let (Some(proto), Some(proto_canon), Some(dep_canon)) =
                (&protocol, &proto_canonical, &dep_target)
            {
                if dep_canon == proto_canon {
                    verified_protocol_consumers.insert(comp_id.clone());
                    let feat_note = if dep.features.is_empty() {
                        String::new()
                    } else {
                        format!(" (features: {})", dep.features.join(", "))
                    };
                    relationships.push(ComponentRelationship {
                        id: format!("rel:dep:{comp_id}:protocol"),
                        from_id: comp_id.clone(),
                        from_label: comp_label.clone(),
                        to_id: "protocol".into(),
                        to_label: proto
                            .crate_name
                            .clone()
                            .unwrap_or_else(|| proto.relative_path.clone()),
                        kind: "declared_dependency".into(),
                        label: format!("Depends on `{}`{feat_note}", dep.crate_name),
                        evidence: format!(
                            "Cargo.toml path dependency `{}` -> `{}`",
                            dep.crate_name, dep.path
                        ),
                    });
                }
            }
        }
    }
    if let Some(proto) = protocol.as_mut() {
        proto.verified_consumers = verified_protocol_consumers.into_iter().collect();
    }

    // Add verified `pinora.toml` and `justfile` workspace relationships (distinct from Cargo deps!).
    if manifest.status == "valid" {
        for (key, rel_path) in &declared_paths_norm {
            if let Some(comp) = components.iter().find(|c| c.relative_path == *rel_path) {
                relationships.push(ComponentRelationship {
                    id: format!("rel:manifest:{key}:{}", comp.id),
                    from_id: "manifest:pinora.toml".into(),
                    from_label: "pinora.toml".into(),
                    to_id: comp.id.clone(),
                    to_label: comp.name.clone(),
                    kind: "workspace_config".into(),
                    label: format!("Declares `[paths].{key}`"),
                    evidence: format!("pinora.toml: [paths].{key} = \"{rel_path}\""),
                });
            }
        }
    }
    for target in &justfile.default_ui_targets {
        if let Some(comp) = components.iter().find(|c| c.relative_path == *target) {
            relationships.push(ComponentRelationship {
                id: format!("rel:justfile:default-ui:{}", comp.id),
                from_id: "build:justfile".into(),
                from_label: "justfile".into(),
                to_id: comp.id.clone(),
                to_label: comp.name.clone(),
                kind: "build_orchestration".into(),
                label: "Default UI recipes (`run-ui`, `build-ui`, `check-ui`)".into(),
                evidence: format!("justfile references `{target}/` in default UI recipes"),
            });
        }
    }
    for target in &justfile.legacy_ui_targets {
        if let Some(comp) = components.iter().find(|c| c.relative_path == *target) {
            relationships.push(ComponentRelationship {
                id: format!("rel:justfile:legacy-ui:{}", comp.id),
                from_id: "build:justfile".into(),
                from_label: "justfile".into(),
                to_id: comp.id.clone(),
                to_label: comp.name.clone(),
                kind: "build_orchestration".into(),
                label: "Legacy UI recipes (`legacy-ui-*`)".into(),
                evidence: format!("justfile references `{target}/` in `legacy-ui-*` recipes"),
            });
        }
    }
    // Host firmware test crate `#[path = "...Firmware_Templates..."]` evidence.
    let fw_host_lib = canonical_root.join("tests/firmware-host/src/lib.rs");
    if let Ok(text) = read_safe_text(&fw_host_lib) {
        if let Some(fw) = &firmware {
            if text.contains(&fw.root_relative_path) {
                relationships.push(ComponentRelationship {
                    id: "rel:host-test:firmware".into(),
                    from_id: "test:firmware-host".into(),
                    from_label: "tests/firmware-host".into(),
                    to_id: fw.variants[0].id.clone(),
                    to_label: fw.variants[0].name.clone(),
                    kind: "host_test_target".into(),
                    label: "Compiles selected firmware sources on host via `#[path]`".into(),
                    evidence: "tests/firmware-host/src/lib.rs references firmware source files"
                        .into(),
                });
            }
        }
    }

    // 6. Documentation & CI workflow inventory (bounded, metadata-only).
    collect_docs_and_workflows(
        canonical_root,
        &top_files,
        &github_tree_base,
        &mut docs,
        &mut tests,
        &mut configs,
        &mut skipped_links,
    );

    // 7. Build compatibility, configuration, branch, and security diagnostics.
    let diagnostics = build_diagnostics(
        &manifest,
        &components,
        firmware.as_ref(),
        protocol.as_ref(),
        &ui_variants,
        &justfile,
        repository,
        &relationships,
        &skipped_links,
    );

    let workspace_status =
        if components.is_empty() && manifest.status == "missing" && !justfile.present {
            "empty".into()
        } else {
            "ready".into()
        };

    let template_name = manifest
        .project_name
        .clone()
        .unwrap_or_else(|| repository.name.clone());
    let declared_version = manifest
        .project_version
        .clone()
        .or_else(|| repository.local.manifest_version.clone());

    DiscoveredWorkspace {
        workspace_status,
        template_name,
        declared_version,
        manifest,
        components,
        firmware,
        protocol,
        ui_variants,
        configs,
        commands,
        relationships,
        docs,
        tests,
        diagnostics,
    }
}

#[allow(clippy::too_many_arguments)]
fn inspect_firmware_crate(
    canonical_root: &Path,
    dir_path: &Path,
    rel: &str,
    is_declared: bool,
    github_tree_base: &Option<String>,
    components: &mut Vec<TemplateComponent>,
    firmware_variants: &mut Vec<FirmwareVariantInfo>,
    configs: &mut Vec<ConfigFileInspection>,
    cargo_dep_records: &mut Vec<(String, String, PathBuf, ParsedCargoManifest)>,
) {
    let cargo_path = dir_path.join("Cargo.toml");
    let cargo = parse_cargo_toml(&cargo_path);
    let cargo_rel = format!("{rel}/Cargo.toml");

    configs.push(ConfigFileInspection {
        id: format!("cfg:{cargo_rel}"),
        name: cargo_rel.clone(),
        relative_path: cargo_rel.clone(),
        category: "firmware".into(),
        status: if cargo.valid { "valid" } else { "invalid" }.into(),
        summary: if cargo.valid {
            format!(
                "{} v{} · edition {}",
                cargo.package_name.as_deref().unwrap_or("firmware"),
                cargo.version.as_deref().unwrap_or("?"),
                cargo.edition.as_deref().unwrap_or("?")
            )
        } else {
            "Malformed firmware Cargo.toml".into()
        },
        error: cargo.error.clone(),
        openable: true,
    });

    let mut cfg_files = vec![cargo_rel.clone()];

    let cargo_cfg_path = dir_path.join(".cargo/config.toml");
    let cargo_cfg = if is_regular_file(&cargo_cfg_path) {
        let parsed = parse_cargo_config(&cargo_cfg_path);
        let cfg_rel = format!("{rel}/.cargo/config.toml");
        cfg_files.push(cfg_rel.clone());
        configs.push(ConfigFileInspection {
            id: format!("cfg:{cfg_rel}"),
            name: cfg_rel.clone(),
            relative_path: cfg_rel,
            category: "firmware".into(),
            status: if parsed.valid { "valid" } else { "invalid" }.into(),
            summary: if parsed.valid {
                format!(
                    "target {} · MCU {} · ESP-IDF {}",
                    parsed.target.as_deref().unwrap_or("default"),
                    parsed.mcu.as_deref().unwrap_or("unspecified"),
                    parsed.esp_idf_version.as_deref().unwrap_or("unspecified")
                )
            } else {
                "Malformed .cargo/config.toml".into()
            },
            error: parsed.error.clone(),
            openable: true,
        });
        Some(parsed)
    } else {
        None
    };

    let toolchain_path = dir_path.join("rust-toolchain.toml");
    let toolchain_channel = if is_regular_file(&toolchain_path) {
        let tc_rel = format!("{rel}/rust-toolchain.toml");
        cfg_files.push(tc_rel.clone());
        match parse_rust_toolchain(&toolchain_path) {
            Ok(channel) => {
                configs.push(ConfigFileInspection {
                    id: format!("cfg:{tc_rel}"),
                    name: tc_rel.clone(),
                    relative_path: tc_rel,
                    category: "firmware".into(),
                    status: "valid".into(),
                    summary: format!(
                        "Rust toolchain channel `{}`",
                        channel.as_deref().unwrap_or("unspecified")
                    ),
                    error: None,
                    openable: true,
                });
                channel
            }
            Err(err) => {
                configs.push(ConfigFileInspection {
                    id: format!("cfg:{tc_rel}"),
                    name: tc_rel.clone(),
                    relative_path: tc_rel,
                    category: "firmware".into(),
                    status: "invalid".into(),
                    summary: "Malformed rust-toolchain.toml".into(),
                    error: Some(err),
                    openable: true,
                });
                None
            }
        }
    } else {
        None
    };

    if is_regular_file(&dir_path.join("sdkconfig.defaults")) {
        let sdk_rel = format!("{rel}/sdkconfig.defaults");
        cfg_files.push(sdk_rel.clone());
        configs.push(ConfigFileInspection {
            id: format!("cfg:{sdk_rel}"),
            name: sdk_rel.clone(),
            relative_path: sdk_rel,
            category: "firmware".into(),
            status: "present".into(),
            summary: "ESP-IDF sdkconfig default hardware/transport settings.".into(),
            error: None,
            openable: true,
        });
    }

    let proto_dep = cargo
        .path_dependencies
        .iter()
        .find(|d| d.crate_name.to_ascii_lowercase().contains("protocol"));

    let entry_point = if is_regular_file(&dir_path.join("src/main.rs")) {
        Some(format!("{rel}/src/main.rs"))
    } else if is_regular_file(&dir_path.join("src/lib.rs")) {
        Some(format!("{rel}/src/lib.rs"))
    } else {
        None
    };

    let id = if firmware_variants.is_empty() {
        "firmware".into()
    } else {
        component_id_for(rel)
    };
    let display_name = cargo
        .package_name
        .clone()
        .unwrap_or_else(|| rel.to_string());

    let mut build_commands = vec!["just build-firmware".into(), "just check-firmware".into()];
    if let Some(tc) = &toolchain_channel {
        build_commands.push(format!("cargo +{tc} build --locked --release"));
    }

    firmware_variants.push(FirmwareVariantInfo {
        id: id.clone(),
        name: display_name.clone(),
        relative_path: rel.to_string(),
        crate_name: cargo.package_name.clone(),
        version: cargo.version.clone(),
        edition: cargo.edition.clone(),
        rust_version: cargo.rust_version.clone(),
        toolchain_channel: toolchain_channel.clone(),
        target_triple: cargo_cfg.as_ref().and_then(|c| c.target.clone()),
        mcu: cargo_cfg.as_ref().and_then(|c| c.mcu.clone()),
        esp_idf_version: cargo_cfg.as_ref().and_then(|c| c.esp_idf_version.clone()),
        target_dir_override: cargo_cfg.as_ref().and_then(|c| c.target_dir.clone()),
        runner: cargo_cfg.as_ref().and_then(|c| c.runner.clone()),
        cargo_workspace: cargo.is_workspace,
        entry_point: entry_point.clone(),
        protocol_dependency: proto_dep.map(|d| format!("{} ({})", d.crate_name, d.path)),
        protocol_features: proto_dep.map(|d| d.features.clone()).unwrap_or_default(),
        key_dependencies: cargo.dependencies.clone(),
        patched_crates: cargo.patched_crates.clone(),
        config_files: cfg_files.clone(),
        build_commands,
    });

    let mut notes = Vec::new();
    if let Some(err) = &cargo.error {
        notes.push(format!("Cargo.toml error: {err}"));
    }
    if let Some(target) = cargo_cfg.as_ref().and_then(|c| c.target.as_ref()) {
        notes.push(format!("Configured Rust target: {target}"));
    }

    components.push(TemplateComponent {
        id: id.clone(),
        name: display_name.clone(),
        category: "firmware".into(),
        origin: if is_declared {
            "declared_and_discovered"
        } else {
            "discovered_additional"
        }
        .into(),
        availability: if cargo.valid {
            "available"
        } else {
            "invalid_manifest"
        }
        .into(),
        relative_path: rel.to_string(),
        absolute_path: Some(display_path(&canonical_root.join(rel))),
        framework: Some("ESP-IDF (Rust)".into()),
        language: Some("Rust".into()),
        package_name: cargo.package_name.clone(),
        declared_version: cargo.version.clone(),
        build_system: Some("Cargo + ESP-IDF".into()),
        entry_point,
        description: Some(
            "Embedded ESP32 Rust firmware workspace with modular drivers and transports.".into(),
        ),
        manifest_files: vec![cargo_rel],
        config_files: cfg_files,
        dependencies: cargo.dependencies.clone(),
        notes,
        github_url: github_url_for(github_tree_base, rel),
    });

    if cargo.valid {
        cargo_dep_records.push((id, display_name, dir_path.to_path_buf(), cargo));
    }
}

#[allow(clippy::too_many_arguments)]
fn inspect_protocol_crate(
    canonical_root: &Path,
    dir_path: &Path,
    rel: &str,
    is_declared: bool,
    github_tree_base: &Option<String>,
    components: &mut Vec<TemplateComponent>,
    protocol: &mut Option<ProtocolInspection>,
    configs: &mut Vec<ConfigFileInspection>,
    tests: &mut Vec<TestInventoryItem>,
    cargo_dep_records: &mut Vec<(String, String, PathBuf, ParsedCargoManifest)>,
) {
    let cargo_path = dir_path.join("Cargo.toml");
    let cargo = parse_cargo_toml(&cargo_path);
    let cargo_rel = format!("{rel}/Cargo.toml");

    configs.push(ConfigFileInspection {
        id: format!("cfg:{cargo_rel}"),
        name: cargo_rel.clone(),
        relative_path: cargo_rel.clone(),
        category: "workspace".into(),
        status: if cargo.valid { "valid" } else { "invalid" }.into(),
        summary: if cargo.valid {
            format!(
                "{} v{} · features: {}",
                cargo.package_name.as_deref().unwrap_or("protocol"),
                cargo.version.as_deref().unwrap_or("?"),
                if cargo.features.is_empty() {
                    "none".into()
                } else {
                    cargo.features.join(", ")
                }
            )
        } else {
            "Malformed protocol Cargo.toml".into()
        },
        error: cargo.error.clone(),
        openable: true,
    });

    let entry_point = if is_regular_file(&dir_path.join("src/lib.rs")) {
        Some(format!("{rel}/src/lib.rs"))
    } else {
        None
    };

    let (public_modules, wire_version, wire_version_note) =
        inspect_protocol_lib_rs(&dir_path.join("src/lib.rs"));

    let test_files = list_rs_files_in(&dir_path.join("tests"), &format!("{rel}/tests"));
    if !test_files.is_empty() {
        tests.push(TestInventoryItem {
            id: "test:protocol".into(),
            name: "Protocol wire & auth tests".into(),
            relative_path: format!("{rel}/tests"),
            category: "protocol".into(),
            runner_hint: Some("just test-protocol".into()),
            file_count: test_files.len(),
            note: Some(
                "Verifies JSON wire format, line framing, and HMAC-SHA256 session auth.".into(),
            ),
        });
    }

    let proto_docs = collect_markdown_files(dir_path, rel);
    let gh_url = github_url_for(github_tree_base, rel);

    *protocol = Some(ProtocolInspection {
        relative_path: rel.to_string(),
        crate_name: cargo.package_name.clone(),
        version: cargo.version.clone(),
        edition: cargo.edition.clone(),
        wire_version,
        wire_version_note,
        features: cargo.features.clone(),
        public_modules,
        entry_point: entry_point.clone(),
        dependencies: cargo.dependencies.clone(),
        test_files,
        docs: proto_docs,
        verified_consumers: vec![],
        github_url: gh_url.clone(),
    });

    let display_name = cargo
        .package_name
        .clone()
        .unwrap_or_else(|| "Shared Protocol".into());

    let mut notes = Vec::new();
    if let Some(err) = &cargo.error {
        notes.push(format!("Cargo.toml error: {err}"));
    }

    components.push(TemplateComponent {
        id: "protocol".into(),
        name: display_name.clone(),
        category: "protocol".into(),
        origin: if is_declared {
            "declared_and_discovered"
        } else {
            "discovered_additional"
        }
        .into(),
        availability: if cargo.valid {
            "available"
        } else {
            "invalid_manifest"
        }
        .into(),
        relative_path: rel.to_string(),
        absolute_path: Some(display_path(&canonical_root.join(rel))),
        framework: Some("Rust Library Crate".into()),
        language: Some("Rust".into()),
        package_name: cargo.package_name.clone(),
        declared_version: cargo.version.clone(),
        build_system: Some("Cargo".into()),
        entry_point,
        description: Some(
            "Shared wire types, line framing, and optional HMAC-SHA256 authentication.".into(),
        ),
        manifest_files: vec![cargo_rel],
        config_files: vec![],
        dependencies: cargo.dependencies.clone(),
        notes,
        github_url: gh_url,
    });

    if cargo.valid {
        cargo_dep_records.push((
            "protocol".into(),
            display_name,
            dir_path.to_path_buf(),
            cargo,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn inspect_gpui_ui(
    canonical_root: &Path,
    dir_path: &Path,
    rel: &str,
    declared_in_manifest: bool,
    github_tree_base: &Option<String>,
    components: &mut Vec<TemplateComponent>,
    ui_variants: &mut Vec<UiVariantInfo>,
    configs: &mut Vec<ConfigFileInspection>,
    cargo_dep_records: &mut Vec<(String, String, PathBuf, ParsedCargoManifest)>,
) {
    let cargo_path = dir_path.join("Cargo.toml");
    let cargo = parse_cargo_toml(&cargo_path);
    let cargo_rel = format!("{rel}/Cargo.toml");

    configs.push(ConfigFileInspection {
        id: format!("cfg:{cargo_rel}"),
        name: cargo_rel.clone(),
        relative_path: cargo_rel.clone(),
        category: "ui".into(),
        status: if cargo.valid { "valid" } else { "invalid" }.into(),
        summary: if cargo.valid {
            format!(
                "GPUI crate `{}` v{} · edition {}",
                cargo.package_name.as_deref().unwrap_or("gpui-ui"),
                cargo.version.as_deref().unwrap_or("?"),
                cargo.edition.as_deref().unwrap_or("?")
            )
        } else {
            "Malformed GPUI Cargo.toml".into()
        },
        error: cargo.error.clone(),
        openable: true,
    });

    let id = component_id_for(rel);
    let display_name = format!("GPUI Desktop Companion ({rel})");
    let entry_point = cargo
        .bin_paths
        .first()
        .map(|p| format!("{rel}/{p}"))
        .or_else(|| {
            is_regular_file(&dir_path.join("src/main.rs")).then(|| format!("{rel}/src/main.rs"))
        });

    let proto_dep = cargo
        .path_dependencies
        .iter()
        .find(|d| d.crate_name.to_ascii_lowercase().contains("protocol"));

    let product_identity_note = cargo
        .package_name
        .as_deref()
        .filter(|n| n.eq_ignore_ascii_case("pinora-studio") || n.eq_ignore_ascii_case("pinora_studio"))
        .map(|pkg| {
            format!(
                "Crate `{pkg}` in `{rel}/Cargo.toml` is the Template's native Rust GPUI ESP32 hardware companion app — distinct from this standalone Pinora Studio project-management workbench."
            )
        });

    let gh_url = github_url_for(github_tree_base, rel);

    ui_variants.push(UiVariantInfo {
        id: id.clone(),
        display_name: display_name.clone(),
        relative_path: rel.to_string(),
        framework: "Rust GPUI (gpui-kit)".into(),
        language: "Rust".into(),
        package_name: cargo.package_name.clone(),
        declared_version: cargo.version.clone(),
        build_tooling: "Cargo (Rust stable)".into(),
        entry_point: entry_point.clone(),
        config_files: vec![],
        manifest_files: vec![cargo_rel.clone()],
        protocol_integration: proto_dep.map(|d| format!("{} ({})", d.crate_name, d.path)),
        protocol_features: proto_dep.map(|d| d.features.clone()).unwrap_or_default(),
        dev_commands: vec![
            format!("cargo run --manifest-path {rel}/Cargo.toml --locked"),
            format!("cargo test --manifest-path {rel}/Cargo.toml --locked"),
        ],
        available_locally: true,
        declared_in_manifest,
        targeted_by_default_just: false,
        product_identity_note: product_identity_note.clone(),
        github_url: gh_url.clone(),
    });

    let mut notes = Vec::new();
    if let Some(note) = product_identity_note {
        notes.push(note);
    }
    if let Some(err) = &cargo.error {
        notes.push(format!("Cargo.toml error: {err}"));
    }

    components.push(TemplateComponent {
        id: id.clone(),
        name: display_name.clone(),
        category: "ui".into(),
        origin: if declared_in_manifest {
            "declared_and_discovered"
        } else {
            "discovered_additional"
        }
        .into(),
        availability: if cargo.valid {
            "available"
        } else {
            "invalid_manifest"
        }
        .into(),
        relative_path: rel.to_string(),
        absolute_path: Some(display_path(&canonical_root.join(rel))),
        framework: Some("Rust GPUI (gpui-kit)".into()),
        language: Some("Rust".into()),
        package_name: cargo.package_name.clone(),
        declared_version: cargo.version.clone(),
        build_system: Some("Cargo".into()),
        entry_point,
        description: cargo
            .description
            .clone()
            .or_else(|| Some("Native Rust GPUI desktop companion application.".into())),
        manifest_files: vec![cargo_rel],
        config_files: vec![],
        dependencies: cargo.dependencies.clone(),
        notes,
        github_url: gh_url,
    });

    if cargo.valid {
        cargo_dep_records.push((id, display_name, dir_path.to_path_buf(), cargo));
    }
}

#[allow(clippy::too_many_arguments)]
fn inspect_tauri_or_web_ui(
    canonical_root: &Path,
    dir_path: &Path,
    rel: &str,
    declared_in_manifest: bool,
    github_tree_base: &Option<String>,
    components: &mut Vec<TemplateComponent>,
    ui_variants: &mut Vec<UiVariantInfo>,
    configs: &mut Vec<ConfigFileInspection>,
    commands: &mut Vec<DevCommandInfo>,
    tests: &mut Vec<TestInventoryItem>,
    cargo_dep_records: &mut Vec<(String, String, PathBuf, ParsedCargoManifest)>,
) {
    let id = component_id_for(rel);
    let pkg_path = dir_path.join("package.json");
    let pkg = if is_regular_file(&pkg_path) {
        Some(parse_package_json(&pkg_path))
    } else {
        None
    };

    let tauri_dir = dir_path.join("src-tauri");
    let tauri_cargo_path = tauri_dir.join("Cargo.toml");
    let tauri_cargo = if is_regular_file(&tauri_cargo_path) {
        Some(parse_cargo_toml(&tauri_cargo_path))
    } else {
        None
    };

    let tauri_conf_path = tauri_dir.join("tauri.conf.json");
    let tauri_conf = if is_regular_file(&tauri_conf_path) {
        Some(parse_tauri_conf(&tauri_conf_path))
    } else {
        None
    };

    let mut manifest_files = Vec::new();
    let mut cfg_files = Vec::new();
    let mut notes = Vec::new();
    let mut any_invalid = false;

    if let Some(p) = &pkg {
        let p_rel = format!("{rel}/package.json");
        manifest_files.push(p_rel.clone());
        if !p.valid {
            any_invalid = true;
            if let Some(err) = &p.error {
                notes.push(format!("package.json error: {err}"));
            }
        }
        configs.push(ConfigFileInspection {
            id: format!("cfg:{p_rel}"),
            name: p_rel.clone(),
            relative_path: p_rel,
            category: "ui".into(),
            status: if p.valid { "valid" } else { "invalid" }.into(),
            summary: if p.valid {
                format!(
                    "{} v{} · {} scripts",
                    p.name.as_deref().unwrap_or("ui"),
                    p.version.as_deref().unwrap_or("?"),
                    p.scripts.len()
                )
            } else {
                "Malformed package.json".into()
            },
            error: p.error.clone(),
            openable: true,
        });
    }

    if let Some(tc) = &tauri_cargo {
        let tc_rel = format!("{rel}/src-tauri/Cargo.toml");
        manifest_files.push(tc_rel.clone());
        if !tc.valid {
            any_invalid = true;
            if let Some(err) = &tc.error {
                notes.push(format!("src-tauri/Cargo.toml error: {err}"));
            }
        }
        configs.push(ConfigFileInspection {
            id: format!("cfg:{tc_rel}"),
            name: tc_rel.clone(),
            relative_path: tc_rel,
            category: "ui".into(),
            status: if tc.valid { "valid" } else { "invalid" }.into(),
            summary: if tc.valid {
                format!(
                    "Tauri Rust crate `{}` v{}",
                    tc.package_name.as_deref().unwrap_or("ui"),
                    tc.version.as_deref().unwrap_or("?")
                )
            } else {
                "Malformed Tauri Cargo.toml".into()
            },
            error: tc.error.clone(),
            openable: true,
        });
    }

    if let Some(conf) = &tauri_conf {
        let conf_rel = format!("{rel}/src-tauri/tauri.conf.json");
        cfg_files.push(conf_rel.clone());
        if !conf.valid {
            any_invalid = true;
            if let Some(err) = &conf.error {
                notes.push(format!("tauri.conf.json error: {err}"));
            }
        }
        configs.push(ConfigFileInspection {
            id: format!("cfg:{conf_rel}"),
            name: conf_rel.clone(),
            relative_path: conf_rel,
            category: "ui".into(),
            status: if conf.valid { "valid" } else { "invalid" }.into(),
            summary: if conf.valid {
                format!(
                    "product `{}` · id `{}` · v{}",
                    conf.product_name.as_deref().unwrap_or("?"),
                    conf.identifier.as_deref().unwrap_or("?"),
                    conf.version.as_deref().unwrap_or("?")
                )
            } else {
                "Malformed tauri.conf.json".into()
            },
            error: conf.error.clone(),
            openable: true,
        });
    }

    let is_tauri = tauri_cargo.is_some() || tauri_conf.is_some();
    let framework = if is_tauri {
        "Tauri 2 + React + Vite".to_string()
    } else {
        "React + Vite".to_string()
    };
    let language = if is_tauri {
        "TypeScript + Rust".to_string()
    } else {
        "TypeScript".to_string()
    };
    let display_name = if is_tauri {
        format!("Tauri Desktop UI ({rel})")
    } else {
        format!("Web UI ({rel})")
    };

    let build_tooling: String = if is_regular_file(&dir_path.join("bun.lock")) {
        if is_tauri {
            "Bun + Vite + Cargo (Tauri 2)".into()
        } else {
            "Bun + Vite".into()
        }
    } else if is_tauri {
        "Vite + Cargo (Tauri 2)".into()
    } else {
        "Node / Vite".into()
    };

    let entry_point = if is_regular_file(&dir_path.join("src/main.tsx")) {
        Some(format!("{rel}/src/main.tsx"))
    } else if is_regular_file(&dir_path.join("src/main.ts")) {
        Some(format!("{rel}/src/main.ts"))
    } else {
        None
    };

    let proto_dep = tauri_cargo.as_ref().and_then(|c| {
        c.path_dependencies
            .iter()
            .find(|d| d.crate_name.to_ascii_lowercase().contains("protocol"))
    });

    let mut dev_commands = Vec::new();
    let runner_bin = if is_regular_file(&dir_path.join("bun.lock")) {
        "bun"
    } else {
        "npm"
    };
    if let Some(p) = &pkg {
        for (script_name, script_body) in &p.scripts {
            let invocation = format!("{runner_bin} run {script_name}");
            dev_commands.push(invocation.clone());
            let category = match script_name.as_str() {
                "dev" | "preview" => "run",
                "build" => "build",
                "test" => "test",
                _ => "other",
            };
            commands.push(DevCommandInfo {
                id: format!("pkg:{rel}:{script_name}"),
                name: format!("{rel}: {script_name}"),
                invocation,
                description: Some(format!("Script in `{rel}/package.json`: `{script_body}`")),
                source: "package_json".into(),
                component_id: Some(id.clone()),
                working_dir: rel.to_string(),
                prerequisites: vec![if runner_bin == "bun" {
                    "Bun runtime".into()
                } else {
                    "Node.js runtime".into()
                }],
                ui_variant: Some(display_name.clone()),
                category: category.into(),
                available: true,
                writes_hardware: false,
                limitation: None,
            });
        }
    }

    if dir_path.join("tests").is_dir() {
        let count = count_files_shallow(&dir_path.join("tests"));
        tests.push(TestInventoryItem {
            id: format!("test:ui:{rel}"),
            name: format!("{display_name} frontend tests"),
            relative_path: format!("{rel}/tests"),
            category: "ui".into(),
            runner_hint: Some(format!("{runner_bin} test (in {rel}/)")),
            file_count: count,
            note: None,
        });
    }

    let declared_version = pkg
        .as_ref()
        .and_then(|p| p.version.clone())
        .or_else(|| tauri_cargo.as_ref().and_then(|c| c.version.clone()))
        .or_else(|| tauri_conf.as_ref().and_then(|c| c.version.clone()));

    let package_name = pkg
        .as_ref()
        .and_then(|p| p.name.clone())
        .or_else(|| tauri_cargo.as_ref().and_then(|c| c.package_name.clone()));

    let gh_url = github_url_for(github_tree_base, rel);

    ui_variants.push(UiVariantInfo {
        id: id.clone(),
        display_name: display_name.clone(),
        relative_path: rel.to_string(),
        framework: framework.clone(),
        language: language.clone(),
        package_name: package_name.clone(),
        declared_version: declared_version.clone(),
        build_tooling: build_tooling.clone(),
        entry_point: entry_point.clone(),
        config_files: cfg_files.clone(),
        manifest_files: manifest_files.clone(),
        protocol_integration: proto_dep.map(|d| format!("{} ({})", d.crate_name, d.path)),
        protocol_features: proto_dep.map(|d| d.features.clone()).unwrap_or_default(),
        dev_commands,
        available_locally: true,
        declared_in_manifest,
        targeted_by_default_just: false,
        product_identity_note: None,
        github_url: gh_url.clone(),
    });

    let mut deps = pkg
        .as_ref()
        .map(|p| p.dependencies.clone())
        .unwrap_or_default();
    if let Some(tc) = &tauri_cargo {
        for d in &tc.dependencies {
            if !deps.contains(d) {
                deps.push(d.clone());
            }
        }
    }

    components.push(TemplateComponent {
        id: id.clone(),
        name: display_name.clone(),
        category: "ui".into(),
        origin: if declared_in_manifest {
            "declared_and_discovered"
        } else {
            "discovered_additional"
        }
        .into(),
        availability: if any_invalid {
            "invalid_manifest"
        } else {
            "available"
        }
        .into(),
        relative_path: rel.to_string(),
        absolute_path: Some(display_path(&canonical_root.join(rel))),
        framework: Some(framework),
        language: Some(language),
        package_name,
        declared_version,
        build_system: Some(build_tooling),
        entry_point,
        description: Some("Tauri 2 + React desktop UI implementation.".into()),
        manifest_files,
        config_files: cfg_files,
        dependencies: deps,
        notes,
        github_url: gh_url,
    });

    if let Some(tc) = tauri_cargo {
        if tc.valid {
            cargo_dep_records.push((id, display_name, tauri_dir, tc));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn inspect_unknown_component(
    dir_path: &Path,
    rel: &str,
    is_declared: bool,
    cargo_opt: Option<ParsedCargoManifest>,
    has_pkg_json: bool,
    github_tree_base: &Option<String>,
    components: &mut Vec<TemplateComponent>,
    configs: &mut Vec<ConfigFileInspection>,
) {
    let pkg_opt = if has_pkg_json {
        Some(parse_package_json(&dir_path.join("package.json")))
    } else {
        None
    };

    let mut manifest_files = Vec::new();
    let mut notes = Vec::new();
    let mut invalid = false;

    if let Some(c) = &cargo_opt {
        let c_rel = format!("{rel}/Cargo.toml");
        manifest_files.push(c_rel.clone());
        if !c.valid {
            invalid = true;
            if let Some(e) = &c.error {
                notes.push(format!("Cargo.toml error: {e}"));
            }
        }
        configs.push(ConfigFileInspection {
            id: format!("cfg:{c_rel}"),
            name: c_rel.clone(),
            relative_path: c_rel,
            category: "workspace".into(),
            status: if c.valid { "valid" } else { "invalid" }.into(),
            summary: c
                .package_name
                .as_deref()
                .map(|n| format!("Additional Rust crate `{n}`"))
                .unwrap_or_else(|| "Additional Cargo.toml".into()),
            error: c.error.clone(),
            openable: true,
        });
    }
    if let Some(p) = &pkg_opt {
        let p_rel = format!("{rel}/package.json");
        manifest_files.push(p_rel.clone());
        if !p.valid {
            invalid = true;
            if let Some(e) = &p.error {
                notes.push(format!("package.json error: {e}"));
            }
        }
    }

    let language = match (cargo_opt.is_some(), pkg_opt.is_some()) {
        (true, true) => Some("Rust + JavaScript/TypeScript".into()),
        (true, false) => Some("Rust".into()),
        (false, true) => Some("JavaScript/TypeScript".into()),
        _ => None,
    };

    let package_name = cargo_opt
        .as_ref()
        .and_then(|c| c.package_name.clone())
        .or_else(|| pkg_opt.as_ref().and_then(|p| p.name.clone()));

    let version = cargo_opt
        .as_ref()
        .and_then(|c| c.version.clone())
        .or_else(|| pkg_opt.as_ref().and_then(|p| p.version.clone()));

    components.push(TemplateComponent {
        id: component_id_for(rel),
        name: package_name.clone().unwrap_or_else(|| rel.to_string()),
        category: "unknown".into(),
        origin: if is_declared {
            "declared_and_discovered"
        } else {
            "unknown_component"
        }
        .into(),
        availability: if invalid {
            "invalid_manifest"
        } else {
            "available"
        }
        .into(),
        relative_path: rel.to_string(),
        absolute_path: Some(display_path(dir_path)),
        framework: None,
        language,
        package_name,
        declared_version: version,
        build_system: cargo_opt
            .as_ref()
            .map(|_| "Cargo".into())
            .or_else(|| pkg_opt.as_ref().map(|_| "Node / Bun".into())),
        entry_point: None,
        description: Some("Additional discovered workspace component.".into()),
        manifest_files,
        config_files: vec![],
        dependencies: cargo_opt
            .map(|c| c.dependencies)
            .or_else(|| pkg_opt.map(|p| p.dependencies))
            .unwrap_or_default(),
        notes,
        github_url: github_url_for(github_tree_base, rel),
    });
}

#[allow(clippy::too_many_arguments)]
fn inspect_tests_directory(
    canonical_root: &Path,
    tests_dir: &Path,
    github_tree_base: &Option<String>,
    components: &mut Vec<TemplateComponent>,
    tests: &mut Vec<TestInventoryItem>,
    configs: &mut Vec<ConfigFileInspection>,
    cargo_dep_records: &mut Vec<(String, String, PathBuf, ParsedCargoManifest)>,
    skipped_links: &mut Vec<String>,
) {
    let Ok(entries) = fs::read_dir(tests_dir) else {
        return;
    };
    let mut subdirs: Vec<(String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if is_symlink_or_reparse(&meta) {
            skipped_links.push(format!("tests/{name}"));
            continue;
        }
        if meta.is_dir() && !is_excluded_dir_name(&name) {
            subdirs.push((name, path));
        }
    }
    subdirs.sort_by(|a, b| a.0.cmp(&b.0));

    for (name, sub_path) in subdirs {
        let rel = format!("tests/{name}");
        let cargo_path = sub_path.join("Cargo.toml");
        if is_regular_file(&cargo_path) {
            let cargo = parse_cargo_toml(&cargo_path);
            let id = format!("test:{name}");
            let label = cargo.package_name.clone().unwrap_or_else(|| rel.clone());
            let test_count = count_files_shallow(&sub_path.join("tests"))
                .max(count_files_shallow(&sub_path.join("src")));
            let (cat, runner_hint, note) = if name.contains("firmware-host") {
                (
                    "firmware_host",
                    Some("just test-firmware-host".into()),
                    Some("Host-side tests compiling hardware-independent firmware modules.".into()),
                )
            } else if name.contains("hardware-probe") {
                (
                    "hardware_probe",
                    Some("just hw-test <usb> <bt>".into()),
                    Some(
                        "On-device bench probe requiring physical ESP32 hardware (not run in CI)."
                            .into(),
                    ),
                )
            } else {
                ("firmware_host", None, None)
            };

            tests.push(TestInventoryItem {
                id: id.clone(),
                name: label.clone(),
                relative_path: rel.clone(),
                category: cat.into(),
                runner_hint,
                file_count: test_count,
                note: note.clone(),
            });

            configs.push(ConfigFileInspection {
                id: format!("cfg:{rel}/Cargo.toml"),
                name: format!("{rel}/Cargo.toml"),
                relative_path: format!("{rel}/Cargo.toml"),
                category: "workspace".into(),
                status: if cargo.valid { "valid" } else { "invalid" }.into(),
                summary: format!(
                    "Test crate `{}` v{}",
                    cargo.package_name.as_deref().unwrap_or(&name),
                    cargo.version.as_deref().unwrap_or("?")
                ),
                error: cargo.error.clone(),
                openable: true,
            });

            components.push(TemplateComponent {
                id: id.clone(),
                name: label.clone(),
                category: "tests".into(),
                origin: "discovered_additional".into(),
                availability: if cargo.valid {
                    "available"
                } else {
                    "invalid_manifest"
                }
                .into(),
                relative_path: rel.clone(),
                absolute_path: Some(display_path(&canonical_root.join(&rel))),
                framework: Some("Rust Test Crate".into()),
                language: Some("Rust".into()),
                package_name: cargo.package_name.clone(),
                declared_version: cargo.version.clone(),
                build_system: Some("Cargo".into()),
                entry_point: is_regular_file(&sub_path.join("src/lib.rs"))
                    .then(|| format!("{rel}/src/lib.rs"))
                    .or_else(|| {
                        is_regular_file(&sub_path.join("src/main.rs"))
                            .then(|| format!("{rel}/src/main.rs"))
                    }),
                description: note,
                manifest_files: vec![format!("{rel}/Cargo.toml")],
                config_files: vec![],
                dependencies: cargo.dependencies.clone(),
                notes: cargo.error.clone().into_iter().collect(),
                github_url: github_url_for(github_tree_base, &rel),
            });

            if cargo.valid {
                cargo_dep_records.push((id, label, sub_path, cargo));
            }
        } else {
            let count = count_files_shallow(&sub_path);
            tests.push(TestInventoryItem {
                id: format!("test:{name}"),
                name: format!("tests/{name}"),
                relative_path: rel,
                category: "artifacts".into(),
                runner_hint: None,
                file_count: count,
                note: None,
            });
        }
    }
}

fn collect_docs_and_workflows(
    canonical_root: &Path,
    top_files: &[(String, PathBuf, u64)],
    github_tree_base: &Option<String>,
    docs: &mut Vec<DocInventoryItem>,
    tests: &mut Vec<TestInventoryItem>,
    configs: &mut Vec<ConfigFileInspection>,
    skipped_links: &mut Vec<String>,
) {
    // Root markdown docs (e.g. README.md).
    for (name, _, size) in top_files {
        if name.to_ascii_lowercase().ends_with(".md") {
            let category = if name.eq_ignore_ascii_case("README.md") {
                "readme"
            } else {
                "guide"
            };
            docs.push(DocInventoryItem {
                id: format!("doc:{name}"),
                title: name.clone(),
                relative_path: name.clone(),
                category: category.into(),
                size_bytes: *size,
                github_url: github_blob_url(github_tree_base, name),
            });
        }
    }

    // Bounded doc scan across docs/, audit/, release/.
    for (folder, default_cat) in [
        ("docs", "architecture"),
        ("audit", "audit"),
        ("release", "release"),
    ] {
        let dir = canonical_root.join(folder);
        if !dir.is_dir() {
            continue;
        }
        collect_docs_bounded(
            &dir,
            folder,
            default_cat,
            2,
            github_tree_base,
            docs,
            skipped_links,
        );
    }

    // CI workflows under .github/workflows/.
    let wf_dir = canonical_root.join(".github/workflows");
    if wf_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(&wf_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                let path = entry.path();
                let Ok(meta) = fs::symlink_metadata(&path) else {
                    continue;
                };
                if is_symlink_or_reparse(&meta) {
                    skipped_links.push(format!(".github/workflows/{name}"));
                    continue;
                }
                if meta.is_file() && (name.ends_with(".yml") || name.ends_with(".yaml")) {
                    let rel = format!(".github/workflows/{name}");
                    configs.push(ConfigFileInspection {
                        id: format!("cfg:{rel}"),
                        name: rel.clone(),
                        relative_path: rel.clone(),
                        category: "ci".into(),
                        status: "present".into(),
                        summary: "GitHub Actions CI workflow definition.".into(),
                        error: None,
                        openable: true,
                    });
                    tests.push(TestInventoryItem {
                        id: format!("ci:{name}"),
                        name: format!("CI workflow ({name})"),
                        relative_path: rel,
                        category: "ci_workflow".into(),
                        runner_hint: Some("GitHub Actions".into()),
                        file_count: 1,
                        note: None,
                    });
                }
            }
        }
    }
}

fn collect_docs_bounded(
    dir: &Path,
    rel_prefix: &str,
    category: &str,
    depth: usize,
    github_tree_base: &Option<String>,
    docs: &mut Vec<DocInventoryItem>,
    skipped_links: &mut Vec<String>,
) {
    if docs.len() >= 40 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut items: Vec<_> = entries.flatten().collect();
    items.sort_by_key(|e| e.file_name());

    for entry in items {
        if docs.len() >= 40 {
            break;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        let rel = format!("{rel_prefix}/{name}");
        if is_symlink_or_reparse(&meta) {
            skipped_links.push(rel);
            continue;
        }
        if meta.is_file()
            && !is_sensitive_file_name(&name)
            && name.to_ascii_lowercase().ends_with(".md")
        {
            docs.push(DocInventoryItem {
                id: format!("doc:{rel}"),
                title: name,
                relative_path: rel.clone(),
                category: category.into(),
                size_bytes: meta.len(),
                github_url: github_blob_url(github_tree_base, &rel),
            });
        } else if meta.is_dir() && depth > 0 && !is_excluded_dir_name(&name) {
            collect_docs_bounded(
                &path,
                &rel,
                category,
                depth - 1,
                github_tree_base,
                docs,
                skipped_links,
            );
        }
    }
}

fn discover_firmware_transports(fw_dir: &Path) -> Vec<String> {
    let transport_dir = fw_dir.join("src/core/transport");
    let mut found = Vec::new();
    let known = [
        ("serial.rs", "USB Serial"),
        ("bluetooth.rs", "Bluetooth SPP"),
        ("wifi.rs", "Wi-Fi TCP"),
        ("ble.rs", "Bluetooth LE"),
    ];
    for (file, label) in known {
        if is_regular_file(&transport_dir.join(file)) {
            found.push(label.to_string());
        }
    }
    found
}

fn discover_firmware_modules(
    fw_dir: &Path,
    skipped_links: &mut Vec<String>,
) -> BTreeMap<String, Vec<String>> {
    let mut families = BTreeMap::new();
    let modules_dir = fw_dir.join("src/modules");
    let Ok(entries) = fs::read_dir(&modules_dir) else {
        return families;
    };
    for entry in entries.flatten() {
        let fam_name = entry.file_name().to_string_lossy().to_string();
        let fam_path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&fam_path) else {
            continue;
        };
        if is_symlink_or_reparse(&meta) {
            skipped_links.push(format!("src/modules/{fam_name}"));
            continue;
        }
        if !meta.is_dir() {
            continue;
        }
        let mut mods = Vec::new();
        if let Ok(sub_entries) = fs::read_dir(&fam_path) {
            for sub in sub_entries.flatten() {
                let sname = sub.file_name().to_string_lossy().to_string();
                let spath = sub.path();
                let Ok(smeta) = fs::symlink_metadata(&spath) else {
                    continue;
                };
                if is_symlink_or_reparse(&smeta) {
                    continue;
                }
                if smeta.is_dir() {
                    mods.push(sname);
                } else if smeta.is_file() && sname.ends_with(".rs") && sname != "mod.rs" {
                    mods.push(sname.trim_end_matches(".rs").to_string());
                }
            }
        }
        mods.sort();
        if !mods.is_empty() {
            families.insert(fam_name, mods);
        }
    }
    families
}

fn inspect_protocol_lib_rs(lib_rs: &Path) -> (Vec<String>, Option<String>, String) {
    let Ok(text) = read_safe_text(lib_rs) else {
        return (
            vec![],
            None,
            "Protocol entry point `src/lib.rs` could not be inspected.".into(),
        );
    };
    let mut public_modules = Vec::new();
    let mut mentions_v2 = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.to_ascii_lowercase().contains("protocol v2") {
            mentions_v2 = true;
        }
        if let Some(rest) = trimmed.strip_prefix("pub mod ") {
            let mod_name = rest
                .trim_end_matches(';')
                .trim_end_matches('{')
                .trim()
                .to_string();
            if !mod_name.is_empty() {
                public_modules.push(mod_name);
            }
        }
    }
    public_modules.sort();
    let note = if mentions_v2 {
        "Wire version is not declared as a Cargo manifest field; `src/lib.rs` documents Protocol v2 (line framing + optional HMAC auth).".into()
    } else {
        "No explicit protocol wire version constant or manifest field was detected.".into()
    };
    (public_modules, None, note)
}

fn find_immediate_cargo_subdirs(
    dir_path: &Path,
    skipped_links: &mut Vec<String>,
) -> Vec<(String, PathBuf)> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(dir_path) else {
        return found;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if is_symlink_or_reparse(&meta) {
            skipped_links.push(name);
            continue;
        }
        if meta.is_dir()
            && !is_excluded_dir_name(&name)
            && is_regular_file(&path.join("Cargo.toml"))
        {
            found.push((name, path));
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

fn collect_markdown_files(dir: &Path, rel_prefix: &str) -> Vec<String> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !is_symlink_or_reparse(&meta)
            && meta.is_file()
            && name.to_ascii_lowercase().ends_with(".md")
        {
            out.push(format!("{rel_prefix}/{name}"));
        }
    }
    out.sort();
    out
}

fn list_rs_files_in(dir: &Path, rel_prefix: &str) -> Vec<String> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !is_symlink_or_reparse(&meta) && meta.is_file() && name.ends_with(".rs") {
            out.push(format!("{rel_prefix}/{name}"));
        }
    }
    out.sort();
    out
}

fn count_files_shallow(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|e| {
            fs::symlink_metadata(e.path())
                .map(|m| m.is_file() && !is_symlink_or_reparse(&m))
                .unwrap_or(false)
        })
        .count()
}

fn is_regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|m| m.is_file() && !is_symlink_or_reparse(&m))
        .unwrap_or(false)
}

fn component_id_for(rel: &str) -> String {
    let slug: String = rel
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    format!("comp:{slug}")
}

fn category_from_declared_key(declared: &BTreeMap<String, String>, rel: &str) -> String {
    for (k, v) in declared {
        if v == rel {
            return match k.as_str() {
                "firmware" => "firmware",
                "ui" => "ui",
                "protocol" => "protocol",
                _ => "unknown",
            }
            .into();
        }
    }
    "unknown".into()
}

fn build_github_tree_base(repo: &RepositorySnapshot) -> Option<String> {
    let branch = repo
        .local
        .active_branch
        .as_deref()
        .or(repo.remote.default_branch.as_deref())?;
    if branch.is_empty() {
        return None;
    }
    Some(format!(
        "{}/tree/{branch}",
        repo.remote_url.trim_end_matches('/')
    ))
}

fn github_url_for(tree_base: &Option<String>, rel: &str) -> Option<String> {
    tree_base.as_ref().map(|base| format!("{base}/{rel}"))
}

fn github_blob_url(tree_base: &Option<String>, rel: &str) -> Option<String> {
    tree_base
        .as_ref()
        .map(|base| format!("{}/{rel}", base.replace("/tree/", "/blob/")))
}
