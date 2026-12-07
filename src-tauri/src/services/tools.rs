use crate::{
    config::{display_path, normalize_external_path},
    error::{StudioError, StudioResult},
    models::*,
};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

const REQUIRED_HELP_TOKENS: &[&str] = &[
    "--template",
    "--ref",
    "pinora check",
    "pinora test",
    "pinora dev",
    "listcomponents",
];

/// Represents a discovered CLI binary together with how it was located.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredCli {
    pub path: PathBuf,
    pub source: &'static str,
}

pub fn command(executable: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut cmd = Command::new(executable);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd
}

fn is_executable_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(path)
            .map(|m| m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        true
    }
}

pub fn find_program(name: &str) -> Option<PathBuf> {
    let path = Path::new(name);
    if path.is_absolute() {
        return is_executable_file(path).then(|| path.to_path_buf());
    }
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).find_map(|dir| {
        #[cfg(windows)]
        let candidate = dir.join(format!("{}.exe", name.trim_end_matches(".exe")));
        #[cfg(not(windows))]
        let candidate = dir.join(name);
        is_executable_file(&candidate).then_some(candidate)
    })
}

fn validate_explicit_executable(raw: &str, label: &str) -> StudioResult<PathBuf> {
    let path = PathBuf::from(raw.trim());
    if !path.is_absolute() || !is_executable_file(&path) {
        return Err(StudioError::invalid_path(format!(
            "{label} must point to an existing absolute executable path. Select pinora in Settings."
        )));
    }
    #[cfg(windows)]
    if path
        .extension()
        .is_none_or(|ext| !ext.eq_ignore_ascii_case("exe"))
    {
        return Err(StudioError::invalid_argument(
            "Choose a native .exe, not a shell script.",
        ));
    }
    Ok(path)
}

/// Discovers the Pinora CLI executable without any hardcoded developer paths.
/// Precedence:
/// 1. Explicit `settings.cli_path`
/// 2. `PINORA_CLI_PATH` environment variable
/// 3. System `PATH` (`pinora` / `pinora.exe`)
/// 4. User Cargo bin directory (`$HOME/.cargo/bin/pinora[.exe]`)
pub fn discover_cli(settings: &Settings) -> StudioResult<DiscoveredCli> {
    if !settings.cli_path.trim().is_empty() {
        let path = validate_explicit_executable(&settings.cli_path, "CLI path")?;
        return Ok(DiscoveredCli {
            path,
            source: "settings",
        });
    }

    if let Some(env_val) = std::env::var_os("PINORA_CLI_PATH") {
        let text = env_val.to_string_lossy();
        if !text.trim().is_empty() {
            let path = validate_explicit_executable(&text, "PINORA_CLI_PATH")?;
            return Ok(DiscoveredCli {
                path,
                source: "env",
            });
        }
    }

    if let Some(path) = find_program("pinora") {
        return Ok(DiscoveredCli {
            path,
            source: "path",
        });
    }

    if let Some(home) = dirs::home_dir() {
        #[cfg(windows)]
        let cargo_bin = home.join(".cargo/bin/pinora.exe");
        #[cfg(not(windows))]
        let cargo_bin = home.join(".cargo/bin/pinora");
        if is_executable_file(&cargo_bin) {
            return Ok(DiscoveredCli {
                path: cargo_bin,
                source: "cargo_bin",
            });
        }
    }

    Err(StudioError::missing_executable(
        "Pinora CLI was not found on PATH or in Cargo bin. Configure an executable path in Settings or set PINORA_CLI_PATH; Studio will not install or rebuild it.",
    ))
}

pub fn cli_path(settings: &Settings) -> StudioResult<PathBuf> {
    discover_cli(settings).map(|found| found.path)
}

fn capture(mut command: Command) -> StudioResult<String> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            StudioError::process(format!("Cannot run diagnostic command: {e}")).with_detail(e)
        })?;

    fn read(mut stream: impl Read + Send + 'static) -> std::thread::JoinHandle<Vec<u8>> {
        std::thread::spawn(move || {
            let mut kept = Vec::new();
            let mut buf = [0u8; 4096];
            while let Ok(n) = stream.read(&mut buf) {
                if n == 0 {
                    break;
                }
                let room = 32768usize.saturating_sub(kept.len());
                kept.extend_from_slice(&buf[..n.min(room)]);
            }
            kept
        })
    }

    let out = read(
        child
            .stdout
            .take()
            .ok_or_else(|| StudioError::process("Diagnostic stdout unavailable"))?,
    );
    let err = read(
        child
            .stderr
            .take()
            .ok_or_else(|| StudioError::process("Diagnostic stderr unavailable"))?,
    );
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| {
            StudioError::process(format!("Cannot poll diagnostic command: {e}")).with_detail(e)
        })? {
            break status;
        }
        if start.elapsed() > Duration::from_secs(5) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(StudioError::process(
                "Diagnostic timed out after 5 seconds. Check the configured executable.",
            ));
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    let stdout = String::from_utf8_lossy(
        &out.join()
            .map_err(|_| StudioError::process("Diagnostic stdout reader failed"))?,
    )
    .to_string();
    let stderr = String::from_utf8_lossy(
        &err.join()
            .map_err(|_| StudioError::process("Diagnostic stderr reader failed"))?,
    )
    .to_string();
    if !status.success() {
        return Err(StudioError::process(format!(
            "Diagnostic exited {status}: {}",
            stderr.trim()
        )));
    }
    Ok(stdout.trim().to_string())
}

/// Evaluates captured `--version` and `help` output to separate CLI discovery
/// from CLI contract compatibility and identify known outdated Pinora binaries.
/// Supports both the legacy hand-written help contract (`pinora check`, `--template`, `--ref`)
/// and the clap v4+ help contract (`Usage: pinora` + `Commands:` listing required workflows).
pub fn evaluate_cli_contract(
    version_output: StudioResult<String>,
    help_output: StudioResult<String>,
) -> (bool, bool, String, String) {
    match (version_output, help_output) {
        (Ok(version), Ok(help)) => {
            let legacy_missing: Vec<&str> = REQUIRED_HELP_TOKENS
                .iter()
                .copied()
                .filter(|token| !help.contains(token))
                .collect();

            let is_clap_help = help.contains("Usage: pinora") && help.contains("Commands:");
            let clap_required = ["create", "build", "check", "test", "dev", "listcomponents"];
            let clap_missing: Vec<&str> = if is_clap_help {
                clap_required
                    .iter()
                    .copied()
                    .filter(|cmd| !help_lists_command(&help, cmd))
                    .collect()
            } else {
                vec![]
            };

            let compatible = legacy_missing.is_empty() || (is_clap_help && clap_missing.is_empty());
            if compatible {
                (
                    true,
                    false,
                    version,
                    if is_clap_help {
                        "Clap CLI help contract matches the supported Studio adapter. Tool presence does not prove firmware or board readiness."
                    } else {
                        "Help contract matches the supported adapter. Tool presence does not prove firmware or board readiness."
                    }
                    .into(),
                )
            } else {
                let missing = if is_clap_help {
                    clap_missing
                } else {
                    legacy_missing
                };
                let reported_version = if version.trim().is_empty() {
                    "Legacy (no --version output)".into()
                } else {
                    version
                };
                (
                    false,
                    true,
                    reported_version,
                    format!(
                        "Discovered CLI is incompatible (missing required help tokens: {}). Select a compatible Pinora CLI build in Settings.",
                        missing.join(", ")
                    ),
                )
            }
        }
        (Err(ver_err), Ok(help)) => {
            let ver_text = ver_err.to_string();
            let looks_legacy = ver_text.contains("Unknown command '--version'")
                || ver_text.contains("esp help")
                || help.contains("Available commands:");
            if looks_legacy {
                (
                    false,
                    true,
                    "Legacy (pre-contract)".into(),
                    "Discovered an outdated Pinora CLI binary that does not support `--version` or current Studio workflow commands (`check`, `test`, `dev`, `--template`, `--ref`). Select a compatible CLI executable in Settings; Studio will not rebuild or replace it."
                        .into(),
                )
            } else {
                (false, false, "Unknown".into(), ver_text)
            }
        }
        (Err(e), Err(_)) | (Ok(_), Err(e)) => (false, false, "Unknown".into(), e.to_string()),
    }
}

fn help_lists_command(help: &str, name: &str) -> bool {
    help.lines().any(|line| {
        line.split_whitespace()
            .next()
            .is_some_and(|tok| tok.eq_ignore_ascii_case(name))
    })
}

pub fn diagnose(settings: &Settings) -> Diagnostics {
    let mut result = Diagnostics {
        cli_path: String::new(),
        cli_found: false,
        cli_source: None,
        compatible: false,
        outdated_cli: false,
        version: "Unknown".into(),
        detail: String::new(),
        tools: vec![],
    };

    for (name, purpose) in [
        ("just", "Project workflow recipes"),
        (
            "cargo",
            "Rust builds; ESP toolchain availability is checked by the workflow",
        ),
        ("bun", "Generated UI dependencies and dev server"),
        (
            "git",
            "Remote template checkout; local creation works offline",
        ),
    ] {
        let path = find_program(name);
        result.tools.push(ToolInfo {
            name: name.into(),
            path: path.as_ref().map(|p| display_path(p)),
            detail: purpose.into(),
        });
    }

    match discover_cli(settings) {
        Err(e) => result.detail = e.to_string(),
        Ok(found) => {
            result.cli_found = true;
            result.cli_source = Some(found.source.into());
            result.cli_path = display_path(&found.path);

            let mut version_cmd = command(&found.path);
            version_cmd.arg("--version");
            let mut help_cmd = command(&found.path);
            help_cmd.arg("help");

            let (compatible, outdated_cli, version, detail) =
                evaluate_cli_contract(capture(version_cmd), capture(help_cmd));
            result.compatible = compatible;
            result.outdated_cli = outdated_cli;
            result.version = version;
            result.detail = detail;
        }
    }
    result
}

/// Builds the argument-based command used to open a verified filesystem path
/// in VS Code or the OS file manager, stripping Windows `\\?\` verbatim prefixes.
pub fn build_open_command(canonical_path: &Path, editor: bool) -> StudioResult<Command> {
    let normalized = normalize_external_path(canonical_path);
    if editor {
        let exe = find_vscode_executable().ok_or_else(|| {
            StudioError::missing_executable(
                "VS Code native executable not found. Install VS Code or use Open folder.",
            )
        })?;
        let mut cmd = command(exe);
        cmd.arg("--")
            .arg(&normalized)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        Ok(cmd)
    } else {
        #[cfg(windows)]
        {
            let mut cmd = command("explorer.exe");
            cmd.arg(&normalized);
            Ok(cmd)
        }
        #[cfg(target_os = "macos")]
        {
            let mut cmd = command("open");
            cmd.arg(&normalized);
            Ok(cmd)
        }
        #[cfg(all(not(windows), not(target_os = "macos")))]
        {
            let mut cmd = command("xdg-open");
            cmd.arg(&normalized);
            Ok(cmd)
        }
    }
}

fn find_vscode_executable() -> Option<PathBuf> {
    let mut candidates = vec![];
    if let Some(env_val) = std::env::var_os("PINORA_VSCODE_PATH") {
        let path = PathBuf::from(env_val);
        if is_executable_file(&path) {
            return Some(path);
        }
    }
    #[cfg(windows)]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            candidates.push(PathBuf::from(local).join("Programs/Microsoft VS Code/Code.exe"));
        }
        if let Some(programs) = std::env::var_os("ProgramFiles") {
            candidates.push(PathBuf::from(programs).join("Microsoft VS Code/Code.exe"));
        }
        if let Some(programs_x86) = std::env::var_os("ProgramFiles(x86)") {
            candidates.push(PathBuf::from(programs_x86).join("Microsoft VS Code/Code.exe"));
        }
    }
    #[cfg(target_os = "macos")]
    {
        candidates.push(PathBuf::from(
            "/Applications/Visual Studio Code.app/Contents/Resources/app/bin/code",
        ));
    }
    if let Some(p) = find_program("code") {
        candidates.push(p);
    }
    candidates.into_iter().find(|p| is_executable_file(p))
}

pub fn open_location(path: &Path, editor: bool) -> StudioResult<()> {
    let canonical = fs::canonicalize(path).map_err(|e| {
        StudioError::invalid_path(format!("Location unavailable: {e}")).with_detail(e)
    })?;
    let mut cmd = build_open_command(&canonical, editor)?;
    cmd.spawn().map_err(|e| {
        let target = if editor { "VS Code" } else { "file manager" };
        StudioError::process(format!("Cannot open {target}: {e}")).with_detail(e)
    })?;
    Ok(())
}

/// Validates that an external repository URL targets only the configured
/// read-only Pinora GitHub repositories over HTTPS without shell metacharacters.
pub fn validate_github_url(url: &str) -> StudioResult<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.len() > 2048 {
        return Err(StudioError::invalid_argument("Invalid repository URL"));
    }
    if trimmed.chars().any(|c| {
        c.is_control()
            || c.is_whitespace()
            || matches!(c, '"' | '\'' | '`' | '<' | '>' | '|' | '&' | ';' | '\\')
    }) {
        return Err(StudioError::invalid_argument(
            "Repository URL contains disallowed characters",
        ));
    }

    let allowed_prefixes = crate::repo_models::CORE_REPOSITORIES
        .iter()
        .map(|spec| spec.remote_url())
        .collect::<Vec<_>>();
    let matched = allowed_prefixes.iter().any(|prefix| {
        trimmed == prefix
            || trimmed
                .strip_prefix(prefix)
                .is_some_and(|rest| rest.starts_with('/'))
    });
    if !matched {
        return Err(StudioError::unsupported(
            "Only configured Pinora GitHub repository HTTPS URLs can be opened from Studio",
        ));
    }
    Ok(trimmed.to_string())
}

pub fn open_external_url(url: &str) -> StudioResult<()> {
    let validated = validate_github_url(url)?;
    launch_os_url(&validated)
}

/// Separate trust boundary for opening an HTTPS URL already verified against a specific
/// generated project's local Git remote configuration. Never weakens `validate_github_url`.
pub fn open_validated_https_url(url: &str) -> StudioResult<()> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://")
        || trimmed.len() > 2048
        || trimmed.contains('@')
        || trimmed.contains('?')
        || trimmed.contains('#')
        || trimmed.chars().any(|c| {
            c.is_control()
                || c.is_whitespace()
                || matches!(c, '"' | '\'' | '`' | '<' | '>' | '|' | '&' | ';' | '\\')
        })
    {
        return Err(StudioError::invalid_argument(
            "Only credential-free HTTPS URLs can be opened.",
        ));
    }
    launch_os_url(trimmed)
}

fn launch_os_url(validated: &str) -> StudioResult<()> {
    #[cfg(windows)]
    let mut cmd = {
        let mut c = command("C:/Windows/explorer.exe");
        c.arg(validated);
        c
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = command("open");
        c.arg(validated);
        c
    };
    #[cfg(all(not(windows), not(target_os = "macos")))]
    let mut cmd = {
        let mut c = command("xdg-open");
        c.arg(validated);
        c
    };
    cmd.spawn()
        .map_err(|e| StudioError::process(format!("Cannot open browser: {e}")).with_detail(e))?;
    Ok(())
}
