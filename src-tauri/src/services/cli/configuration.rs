use crate::{
    cli_models::{CliConfigurationInfo, CliProfileSummary, CliSourceProfileSummary},
    config::display_path,
};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const MAX_CONFIG_BYTES: u64 = 256 * 1024;

/// Resolves the CLI's versioned global configuration file (`config.json`),
/// matching `pinora_cli/src/config.rs::path()`:
/// `${PINORA_HOME}/config.json` when `PINORA_HOME` is set, otherwise `${HOME}/.pinora/config.json`.
pub fn resolve_cli_config_path() -> (Option<String>, PathBuf) {
    if let Some(env_val) = std::env::var_os("PINORA_HOME") {
        let s = env_val.to_string_lossy().trim().to_string();
        if !s.is_empty() {
            return (Some(s.clone()), PathBuf::from(s).join("config.json"));
        }
    }
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    (None, home.join(".pinora").join("config.json"))
}

/// Strictly read-only inspection of `config.json`. Never initializes, repairs,
/// or exposes credentials, embedded URL tokens, or raw secret values.
pub fn inspect_cli_configuration() -> CliConfigurationInfo {
    let (pinora_home_override, path) = resolve_cli_config_path();
    inspect_cli_configuration_at(pinora_home_override, &path)
}

pub fn inspect_cli_configuration_at(
    pinora_home_override: Option<String>,
    path: &Path,
) -> CliConfigurationInfo {
    let path_str = display_path(path);

    if !path.exists() {
        return CliConfigurationInfo {
            path: path_str,
            exists: false,
            status: "using_defaults".into(),
            pinora_home_override,
            schema_version: Some(1),
            active_profile: Some("default".into()),
            profiles: vec![CliProfileSummary {
                name: "default".into(),
                is_active: true,
                template: Some("classic_template".into()),
                firmware: None,
                ui: None,
                protocol: None,
            }],
            sources: vec![CliSourceProfileSummary {
                name: "classic_template".into(),
                kind: "git".into(),
                provider: "legacy_template".into(),
                location: "https://github.com/Adeun-Ilemobola/Pinora_Templat.git".into(),
                reference: Some("main".into()),
                commit: None,
                subdirectory: None,
            }],
            module_locations_count: 0,
            defaults: BTreeMap::from([
                (
                    "firmware_toolchain".into(),
                    "esp-1.93 (built-in default)".into(),
                ),
                ("firmware_profile".into(), "dev (built-in default)".into()),
            ]),
            output_preferences: BTreeMap::from([(
                "progress".into(),
                "json-lines (built-in default)".into(),
            )]),
            openable: false,
            error: None,
        };
    }

    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) => {
            return unreadable_config(path_str, pinora_home_override, e.to_string());
        }
    };
    if meta.file_type().is_symlink() || !meta.is_file() || meta.len() > MAX_CONFIG_BYTES {
        return unreadable_config(
            path_str,
            pinora_home_override,
            "Configuration file is a symlink, non-file, or exceeds 256 KiB limit.".into(),
        );
    }

    let raw = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => return unreadable_config(path_str, pinora_home_override, e.to_string()),
    };

    let value: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
            return CliConfigurationInfo {
                path: path_str,
                exists: true,
                status: "invalid".into(),
                pinora_home_override,
                schema_version: None,
                active_profile: None,
                profiles: vec![],
                sources: vec![],
                module_locations_count: 0,
                defaults: BTreeMap::new(),
                output_preferences: BTreeMap::new(),
                openable: true,
                error: Some(format!("Malformed JSON in CLI config.json: {e}")),
            };
        }
    };

    let schema_version = value
        .get("schema_version")
        .and_then(Value::as_u64)
        .map(|v| v as u32);
    let active_profile = value
        .get("active_profile")
        .and_then(Value::as_str)
        .map(str::to_string);

    let mut profiles = Vec::new();
    if let Some(obj) = value.get("profiles").and_then(Value::as_object) {
        for (name, prof) in obj {
            profiles.push(CliProfileSummary {
                name: name.clone(),
                is_active: active_profile.as_deref() == Some(name.as_str()),
                template: prof
                    .get("template")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                firmware: prof
                    .get("firmware")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                ui: prof.get("ui").and_then(Value::as_str).map(str::to_string),
                protocol: prof
                    .get("protocol")
                    .and_then(Value::as_str)
                    .map(str::to_string),
            });
        }
    }

    let mut sources = Vec::new();
    if let Some(obj) = value.get("sources").and_then(Value::as_object) {
        for (name, src) in obj {
            let kind = src
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_string();
            let provider = src
                .get("provider")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_string();
            let raw_loc = if kind == "local" {
                src.get("path")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string()
            } else {
                sanitize_url(src.get("url").and_then(Value::as_str).unwrap_or(""))
            };
            sources.push(CliSourceProfileSummary {
                name: name.clone(),
                kind,
                provider,
                location: raw_loc,
                reference: src.get("ref").and_then(Value::as_str).map(str::to_string),
                commit: src
                    .get("commit")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                subdirectory: src
                    .get("subdirectory")
                    .and_then(Value::as_str)
                    .map(str::to_string),
            });
        }
    }

    let module_locations_count = value
        .pointer("/modules/locations")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);

    let mut defaults = BTreeMap::new();
    if let Some(obj) = value.get("defaults").and_then(Value::as_object) {
        for key in ["project_parent", "firmware_toolchain", "firmware_profile"] {
            if let Some(v) = obj.get(key).and_then(Value::as_str) {
                defaults.insert(key.into(), v.to_string());
            }
        }
    }

    let mut output_preferences = BTreeMap::new();
    if let Some(obj) = value.get("output").and_then(Value::as_object) {
        for key in [
            "json",
            "quiet",
            "verbose",
            "no_color",
            "non_interactive",
            "progress",
        ] {
            if let Some(v) = obj.get(key) {
                let s = match v {
                    Value::Bool(b) => b.to_string(),
                    Value::String(s) => s.clone(),
                    _ => continue,
                };
                output_preferences.insert(key.into(), s);
            }
        }
    }

    let mut err = None;
    let status = if schema_version != Some(1) {
        err = Some(format!(
            "Unsupported CLI config schema_version: {:?}",
            schema_version
        ));
        "invalid"
    } else if active_profile
        .as_deref()
        .is_none_or(|ap| !profiles.iter().any(|p| p.name == ap))
    {
        err = Some("`active_profile` does not reference a defined profile.".into());
        "invalid"
    } else {
        "valid"
    };

    CliConfigurationInfo {
        path: path_str,
        exists: true,
        status: status.into(),
        pinora_home_override,
        schema_version,
        active_profile,
        profiles,
        sources,
        module_locations_count,
        defaults,
        output_preferences,
        openable: true,
        error: err,
    }
}

fn unreadable_config(
    path: String,
    pinora_home_override: Option<String>,
    err: String,
) -> CliConfigurationInfo {
    CliConfigurationInfo {
        path,
        exists: true,
        status: "unreadable".into(),
        pinora_home_override,
        schema_version: None,
        active_profile: None,
        profiles: vec![],
        sources: vec![],
        module_locations_count: 0,
        defaults: BTreeMap::new(),
        output_preferences: BTreeMap::new(),
        openable: false,
        error: Some(err),
    }
}

/// Strips any accidentally embedded credentials (`user:pass@`) or query tokens from Git URLs.
pub fn redact_url_credentials(url: &str) -> String {
    sanitize_url(url)
}

/// Strips any accidentally embedded credentials (`user:pass@`) or query tokens from Git URLs.
fn sanitize_url(url: &str) -> String {
    let without_query = url.split('?').next().unwrap_or(url);
    if let Some((scheme, rest)) = without_query.split_once("://") {
        if let Some((_, host_path)) = rest.split_once('@') {
            return format!("{scheme}://<redacted>@{host_path}");
        }
    }
    without_query.to_string()
}
