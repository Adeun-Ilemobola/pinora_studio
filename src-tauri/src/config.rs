use crate::error::{StudioError, StudioResult};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Explicit runtime capabilities exposed to the frontend so UI code never relies
/// on fragile User-Agent sniffing.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeCapabilities {
    pub supports_tree_stop: bool,
    pub platform: String,
}

impl RuntimeCapabilities {
    pub fn current() -> Self {
        Self {
            supports_tree_stop: cfg!(windows),
            platform: std::env::consts::OS.to_string(),
        }
    }
}

/// Resolves the canonical CLI project registry (`esp_rust_projects.json`)
/// using the exact same `PINORA_HOME` / home-dir precedence as `pinora_cli`.
pub fn registry_path() -> StudioResult<PathBuf> {
    let home = std::env::var_os("PINORA_HOME")
        .map(PathBuf::from)
        .or_else(dirs::home_dir)
        .ok_or_else(|| {
            StudioError::config("Cannot determine registry directory; set PINORA_HOME")
        })?;
    Ok(home.join("esp_rust_projects.json"))
}

/// Formats a filesystem path for display and external tool invocation,
/// stripping Windows extended-length verbatim prefixes (`\\?\` and `\\?\UNC\`)
/// while preserving valid UNC shares, Unicode characters, and spaces.
pub fn display_path(path: &Path) -> String {
    let text = path.to_string_lossy();
    if let Some(unc) = text.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else {
        text.strip_prefix(r"\\?\").unwrap_or(&text).into()
    }
}

/// Normalizes a canonicalized path for external applications (such as Windows
/// File Explorer and Visual Studio Code) that reject or mishandle `\\?\`
/// verbatim prefixes. Preserves valid UNC paths (`\\server\share`), spaces,
/// and Unicode characters.
pub fn normalize_external_path(path: &Path) -> PathBuf {
    PathBuf::from(display_path(path))
}

/// Normalizes a root path into a platform-appropriate comparison key
/// (case-insensitive on Windows, case-preserving on Unix).
pub fn location_key(path: &str) -> String {
    #[cfg(windows)]
    {
        path.to_lowercase()
    }
    #[cfg(not(windows))]
    {
        path.to_string()
    }
}

/// Validates a Pinora project name against the exact rules enforced by `pinora_cli`.
pub fn validate_project_name(name: &str) -> Option<&'static str> {
    if !(3..=100).contains(&name.len()) {
        return Some("Use 3–100 ASCII letters, digits or underscores.");
    }
    if !name.as_bytes()[0].is_ascii_alphabetic()
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Some("Start with an ASCII letter; use only letters, digits and underscores.");
    }
    let upper = name.to_ascii_uppercase();
    if ["CON", "PRN", "AUX", "NUL"].contains(&upper.as_str())
        || (upper.len() == 4
            && (upper.starts_with("COM") || upper.starts_with("LPT"))
            && matches!(upper.as_bytes()[3], b'1'..=b'9'))
    {
        return Some("This is a reserved Windows device name.");
    }
    None
}
