use crate::{
    repo_models::RepositorySnapshot,
    services::template::manifests::{parse_cargo_toml, parse_package_json, parse_tauri_conf},
    studio_models::{EmbeddedBuildMetadata, VersionAlignmentInfo},
};
use std::path::Path;

fn opt_build_env(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "unavailable" || trimmed == "unknown" {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Returns compile-time metadata embedded into the running Pinora Studio executable.
pub fn embedded_build_metadata() -> EmbeddedBuildMetadata {
    EmbeddedBuildMetadata {
        app_name: "Pinora Studio".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        identifier: env!("PINORA_BUILD_IDENTIFIER").into(),
        git_sha: opt_build_env(env!("PINORA_BUILD_GIT_SHA")),
        git_short_sha: opt_build_env(env!("PINORA_BUILD_GIT_SHORT_SHA")),
        git_branch: opt_build_env(env!("PINORA_BUILD_GIT_BRANCH")),
        git_dirty: env!("PINORA_BUILD_GIT_DIRTY").into(),
        build_timestamp: env!("PINORA_BUILD_TIMESTAMP").into(),
        build_timestamp_source: env!("PINORA_BUILD_TIMESTAMP_SOURCE").into(),
        profile: env!("PINORA_BUILD_PROFILE").into(),
        target: env!("PINORA_BUILD_TARGET").into(),
        target_os: env!("PINORA_BUILD_TARGET_OS").into(),
        target_arch: env!("PINORA_BUILD_TARGET_ARCH").into(),
        rustc_version: env!("PINORA_BUILD_RUSTC_VERSION").into(),
    }
}

/// Inspects the local Studio source checkout's version manifests (`package.json`,
/// `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`) and compares them against
/// the running executable's embedded build identity without conflating them.
pub fn evaluate_version_alignment(
    build: &EmbeddedBuildMetadata,
    studio_repo: &RepositorySnapshot,
) -> VersionAlignmentInfo {
    let Some(root_str) = studio_repo.local.root.as_deref() else {
        return VersionAlignmentInfo {
            running_version: build.version.clone(),
            package_json_version: None,
            cargo_toml_version: None,
            tauri_conf_version: None,
            source_available: false,
            source_aligned: false,
            running_matches_source_version: false,
            running_matches_source_commit: None,
            comparison_status: "source_unavailable".into(),
            comparison_detail: "Local Pinora Studio source checkout is not configured or not found; running build metadata is shown independently.".into(),
        };
    };

    let root = Path::new(root_str);
    let pkg_ver = parse_package_json(&root.join("package.json")).version;
    let cargo_ver = parse_cargo_toml(&root.join("src-tauri/Cargo.toml")).version;
    let tauri_ver = parse_tauri_conf(&root.join("src-tauri/tauri.conf.json")).version;

    let manifest_versions: Vec<&str> = [
        pkg_ver.as_deref(),
        cargo_ver.as_deref(),
        tauri_ver.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect();

    let source_aligned = !manifest_versions.is_empty()
        && manifest_versions.iter().all(|v| *v == manifest_versions[0]);
    let source_primary = pkg_ver
        .as_deref()
        .or(cargo_ver.as_deref())
        .or(tauri_ver.as_deref());
    let running_matches_source_version = source_primary.is_some_and(|v| v == build.version);

    let local_head_sha = studio_repo
        .local
        .head_commit
        .as_ref()
        .map(|c| c.sha.as_str());
    let running_matches_source_commit = match (build.git_sha.as_deref(), local_head_sha) {
        (Some(b_sha), Some(s_sha)) => Some(b_sha.eq_ignore_ascii_case(s_sha)),
        _ => None,
    };

    let (comparison_status, comparison_detail) = if !source_aligned {
        (
            "version_drift",
            "Local source manifests (package.json, Cargo.toml, tauri.conf.json) disagree on Studio version.",
        )
    } else if !running_matches_source_version {
        (
            "version_drift",
            "Running executable version differs from the local source checkout manifest version.",
        )
    } else if build.git_sha.is_none() || local_head_sha.is_none() {
        (
            "git_unavailable",
            "Manifest versions match, but Git commit comparison is unavailable for this build or checkout.",
        )
    } else if running_matches_source_commit == Some(false) {
        (
            "running_older_build",
            "Running executable was built from a different commit than the current local source HEAD (not a published release update).",
        )
    } else if !studio_repo.local.working_tree.clean || build.git_dirty == "true" {
        (
            "source_dirty",
            "Running build commit matches local HEAD, with uncommitted changes present in build or source working tree.",
        )
    } else {
        (
            "aligned",
            "Running executable version and embedded commit match the local source checkout.",
        )
    };

    VersionAlignmentInfo {
        running_version: build.version.clone(),
        package_json_version: pkg_ver,
        cargo_toml_version: cargo_ver,
        tauri_conf_version: tauri_ver,
        source_available: true,
        source_aligned,
        running_matches_source_version,
        running_matches_source_commit,
        comparison_status: comparison_status.into(),
        comparison_detail: comparison_detail.into(),
    }
}
