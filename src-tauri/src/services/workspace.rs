use crate::{
    config::{display_path, location_key, registry_path},
    error::{StudioError, StudioResult},
    models::{CatalogEntry, ProjectMetadata, Settings, WorkspaceFingerprint},
    services::{discovery, jobs::Jobs, registry::modern_registry_path},
    store::{FileStamp, Store},
};
use std::{collections::BTreeSet, path::Path};

pub fn workspace_fingerprint(store: &Store) -> StudioResult<WorkspaceFingerprint> {
    let registry_stamp = match registry_path() {
        Ok(path) => FileStamp::for_path(&path)
            .map(FileStamp::token)
            .unwrap_or_else(|_| "error".into()),
        Err(_) => "unconfigured".into(),
    };
    let modern_registry_stamp = match modern_registry_path() {
        Ok((_, path)) => FileStamp::for_path(&path)
            .map(FileStamp::token)
            .unwrap_or_else(|_| "error".into()),
        Err(_) => "unconfigured".into(),
    };
    let store_stamp = store
        .stamp()
        .map(FileStamp::token)
        .unwrap_or_else(|_| "error".into());
    Ok(WorkspaceFingerprint {
        registry_stamp,
        modern_registry_stamp,
        store_stamp,
    })
}

pub fn save_settings(store: &Store, jobs: &Jobs, settings: Settings) -> StudioResult<()> {
    if jobs.busy() {
        return Err(StudioError::busy(
            "Wait for the active operation before changing tool settings",
        ));
    }
    store.update(|data| {
        data.settings = settings;
        Ok(())
    })
}

pub fn save_metadata(
    store: &Store,
    key: String,
    mut metadata: ProjectMetadata,
) -> StudioResult<()> {
    let workspace = discovery::load_workspace(store)?;
    if !workspace.projects.iter().any(|p| p.key == key) {
        return Err(StudioError::not_found(
            "Project association changed; refresh before saving",
        ));
    }
    metadata.tags = metadata
        .tags
        .into_iter()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    store.update(|data| {
        data.metadata.insert(key, metadata);
        Ok(())
    })
}

pub fn import_project(store: &Store, root: String) -> StudioResult<String> {
    let canonical = std::fs::canonicalize(&root).map_err(|e| {
        StudioError::invalid_path(format!("Cannot open this location: {e}")).with_detail(e)
    })?;
    if !canonical.is_dir() {
        return Err(StudioError::invalid_path("Select a directory"));
    }
    let root_text = display_path(&canonical);
    let root_key = location_key(&root_text);
    let snapshot = discovery::load_workspace(store)?;
    if let Some(existing) = snapshot
        .projects
        .iter()
        .find(|p| location_key(&p.root) == root_key)
    {
        return Ok(existing.key.clone());
    }
    let project = discovery::inspect_project(
        Path::new(&root_text),
        &uuid::Uuid::new_v4().to_string(),
        false,
    );
    store.update(|data| {
        data.catalog.push(CatalogEntry {
            root: root_text,
            id: project.id.clone(),
        });
        Ok(())
    })?;
    Ok(project.key)
}

pub fn forget_catalog(store: &Store, key: String) -> StudioResult<()> {
    let workspace = discovery::load_workspace(store)?;
    let project = workspace
        .projects
        .iter()
        .find(|p| p.key == key)
        .ok_or_else(|| StudioError::not_found("Project not found"))?;
    if project.registered {
        return Err(StudioError::unsupported(
            "This is a CLI registry record. Studio cannot unregister it.",
        ));
    }
    let target_key = location_key(&project.root);
    store.update(|data| {
        data.catalog
            .retain(|entry| location_key(&entry.root) != target_key);
        Ok(())
    })
}

pub fn resolve_project_location(store: &Store, key: &str, target: &str) -> StudioResult<String> {
    let workspace = discovery::load_workspace(store)?;
    let project = workspace
        .projects
        .iter()
        .find(|p| p.key == key)
        .ok_or_else(|| StudioError::not_found("Refresh the project catalog first"))?;

    if target == "root" {
        return Ok(project.root.clone());
    }
    if let Some(part) = project
        .parts
        .iter()
        .find(|p| p.kind == target && p.available)
    {
        return Ok(part.path.clone());
    }
    if let Some(source) = project
        .sources
        .iter()
        .find(|s| s.name == target && s.available)
    {
        return Ok(source.firmware.clone());
    }
    Err(StudioError::not_found(
        "This inspected project location is not available",
    ))
}
