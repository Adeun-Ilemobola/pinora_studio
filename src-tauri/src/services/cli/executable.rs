use crate::{
    cli_models::CliExecutableInfo,
    config::display_path,
    error::StudioResult,
    models::Settings,
    services::tools::{self, evaluate_cli_contract},
};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Mutex,
    thread,
    time::{Duration, Instant, UNIX_EPOCH},
};

/// Bounded subprocess timeout for non-mutating `--version` and `help` probes.
pub const DEFAULT_CLI_PROBE_TIMEOUT: Duration = Duration::from_secs(4);
/// Maximum captured bytes per stdout/stderr stream during a CLI probe.
const MAX_PROBE_OUTPUT_BYTES: usize = 64 * 1024;

#[derive(Clone)]
struct CachedProbe {
    key: String,
    info: CliExecutableInfo,
}

#[derive(Default)]
pub struct ExecutableProbeCache {
    entry: Mutex<Option<CachedProbe>>,
}

impl ExecutableProbeCache {
    pub fn invalidate(&self) {
        if let Ok(mut guard) = self.entry.lock() {
            *guard = None;
        }
    }

    pub fn probe(&self, settings: &Settings, force: bool) -> CliExecutableInfo {
        self.probe_with_timeout(settings, force, DEFAULT_CLI_PROBE_TIMEOUT)
    }

    pub fn probe_with_timeout(
        &self,
        settings: &Settings,
        force: bool,
        timeout: Duration,
    ) -> CliExecutableInfo {
        let configured = if settings.cli_path.trim().is_empty() {
            None
        } else {
            Some(settings.cli_path.trim().to_string())
        };

        let discovery = tools::discover_cli(settings);
        let found = match discovery {
            Ok(f) => f,
            Err(err) => {
                let status = if configured.is_some() {
                    "not_found"
                } else {
                    "not_installed"
                };
                return CliExecutableInfo {
                    status: status.into(),
                    configured_path: configured,
                    resolved_path: None,
                    discovery_source: "none".into(),
                    available: false,
                    reported_version: None,
                    binary_name: None,
                    supported_commands: vec![],
                    missing_capabilities: required_studio_tokens(),
                    supports_json_output: false,
                    supports_provider_flags: false,
                    detail: err.to_string(),
                    provenance_note:
                        "No executable was probed. Configure a trusted Pinora CLI binary path in Settings."
                            .into(),
                    probe_error: Some(err.to_string()),
                    probe_ms: 0,
                    probe_cached: false,
                };
            }
        };

        let resolved_str = display_path(&found.path);
        let cache_key = executable_stamp_key(&found.path, found.source);
        if !force {
            if let Ok(guard) = self.entry.lock() {
                if let Some(cached) = guard.as_ref() {
                    if cached.key == cache_key {
                        let mut hit = cached.info.clone();
                        hit.probe_cached = true;
                        hit.probe_ms = 0;
                        return hit;
                    }
                }
            }
        }

        let start = Instant::now();
        let ver_res = run_bounded_probe(&found.path, &["--version"], timeout);
        let help_res = run_bounded_probe(&found.path, &["help"], timeout);
        let probe_ms = start.elapsed().as_millis() as u64;

        let info = classify_probe_results(
            configured,
            resolved_str,
            found.path,
            found.source.to_string(),
            ver_res,
            help_res,
            probe_ms,
        );

        if let Ok(mut guard) = self.entry.lock() {
            *guard = Some(CachedProbe {
                key: cache_key,
                info: info.clone(),
            });
        }

        info
    }
}

/// Runs a single bounded, prompt-free, non-mutating CLI probe (`--version` or `help`).
pub fn run_bounded_probe(exe: &Path, args: &[&str], timeout: Duration) -> StudioResult<String> {
    let mut cmd = Command::new(exe);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    let mut child = cmd.spawn().map_err(|e| {
        crate::error::StudioError::process(format!("Cannot launch CLI executable: {e}"))
            .with_detail(e)
    })?;

    let mut stdout_pipe = child.stdout.take();
    let mut stderr_pipe = child.stderr.take();

    let out_handle = thread::spawn(move || read_bounded(stdout_pipe.as_mut()));
    let err_handle = thread::spawn(move || read_bounded(stderr_pipe.as_mut()));

    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = out_handle.join();
                    let _ = err_handle.join();
                    return Err(crate::error::StudioError::process(format!(
                        "CLI probe `{}` timed out after {} ms",
                        args.join(" "),
                        timeout.as_millis()
                    )));
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = out_handle.join();
                let _ = err_handle.join();
                return Err(crate::error::StudioError::process(format!(
                    "Failed waiting for CLI probe: {e}"
                )));
            }
        }
    };

    let stdout = out_handle.join().unwrap_or_default();
    let stderr = err_handle.join().unwrap_or_default();
    let out_text = String::from_utf8_lossy(&stdout).trim().to_string();
    let err_text = String::from_utf8_lossy(&stderr).trim().to_string();

    if !status.success() {
        let msg = if !err_text.is_empty() {
            err_text
        } else if !out_text.is_empty() {
            out_text
        } else {
            format!("Probe exited with status {status}")
        };
        return Err(crate::error::StudioError::process(msg));
    }

    // Some legacy Pinora binaries print `[ERROR] Usage: Unknown command '--version'` to stderr
    // while exiting 0! Detect that explicitly so it is never mistaken for a valid version.
    if out_text.is_empty() && err_text.contains("Unknown command") {
        return Err(crate::error::StudioError::process(err_text));
    }

    Ok(if out_text.is_empty() {
        err_text
    } else {
        out_text
    })
}

fn read_bounded<R: Read>(pipe: Option<&mut R>) -> Vec<u8> {
    let Some(reader) = pipe else {
        return vec![];
    };
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    while let Ok(n) = reader.read(&mut chunk) {
        if n == 0 {
            break;
        }
        if buf.len() < MAX_PROBE_OUTPUT_BYTES {
            let take = (MAX_PROBE_OUTPUT_BYTES - buf.len()).min(n);
            buf.extend_from_slice(&chunk[..take]);
        }
    }
    buf
}

fn classify_probe_results(
    configured_path: Option<String>,
    resolved_str: String,
    path: PathBuf,
    source: String,
    ver_res: StudioResult<String>,
    help_res: StudioResult<String>,
    probe_ms: u64,
) -> CliExecutableInfo {
    let binary_name = path.file_name().map(|n| n.to_string_lossy().to_string());

    // Handle timeout or spawn failure distinctly.
    let timed_out = ver_res
        .as_ref()
        .err()
        .is_some_and(|e| e.message.contains("timed out"))
        || help_res
            .as_ref()
            .err()
            .is_some_and(|e| e.message.contains("timed out"));

    if timed_out {
        let msg = ver_res
            .err()
            .or_else(|| help_res.err())
            .map(|e| e.message)
            .unwrap_or_else(|| "CLI probe timed out".into());
        return CliExecutableInfo {
            status: "probe_failed".into(),
            configured_path,
            resolved_path: Some(resolved_str),
            discovery_source: normalize_source(&source),
            available: true,
            reported_version: None,
            binary_name,
            supported_commands: vec![],
            missing_capabilities: required_studio_tokens(),
            supports_json_output: false,
            supports_provider_flags: false,
            detail: msg.clone(),
            provenance_note:
                "Build provenance is unknown; executable probe did not finish within timeout."
                    .into(),
            probe_error: Some(msg),
            probe_ms,
            probe_cached: false,
        };
    }

    let help_text = help_res.as_ref().ok().cloned().unwrap_or_default();
    let parsed_cmds = parse_help_commands(&help_text);
    let supports_json_output = help_text.contains("--json");
    let supports_provider_flags = help_text.contains("source")
        && help_text.contains("profile")
        && help_text.contains("project");

    let is_clap_help = help_text.contains("Usage: pinora") && help_text.contains("Commands:");
    let missing_capabilities: Vec<String> = if is_clap_help {
        ["create", "build", "check", "test", "dev", "listcomponents"]
            .into_iter()
            .filter(|cmd| !parsed_cmds.iter().any(|c| c == cmd))
            .map(str::to_string)
            .collect()
    } else {
        required_studio_tokens()
            .into_iter()
            .filter(|tok| !help_text.contains(tok.as_str()))
            .collect()
    };

    let version_empty = ver_res.as_ref().ok().is_some_and(|v| v.trim().is_empty());

    let (compatible, outdated, version_label, detail) =
        evaluate_cli_contract(ver_res.clone(), help_res.clone());

    let (status, reported_version, probe_error) = match (&ver_res, &help_res) {
        (Err(ve), Err(_)) => ("probe_failed".to_string(), None, Some(ve.message.clone())),
        (_, Err(he)) => (
            "probe_failed".to_string(),
            ver_res.ok().filter(|s| !s.trim().is_empty()),
            Some(he.message.clone()),
        ),
        (Ok(v), Ok(_)) if compatible && version_empty => (
            "version_unavailable".to_string(),
            None,
            Some("CLI responded to `help`, but `--version` returned empty output.".into()),
        ),
        (Ok(v), Ok(_)) if compatible => (
            "compatible".to_string(),
            Some(v.lines().next().unwrap_or(v).trim().to_string()),
            None,
        ),
        (Ok(v), Ok(_)) if !parsed_cmds.is_empty() && !missing_capabilities.is_empty() => (
            if parsed_cmds.iter().any(|c| c == "create") && parsed_cmds.iter().any(|c| c == "build")
            {
                "partially_compatible".to_string()
            } else {
                "incompatible".to_string()
            },
            if version_empty {
                None
            } else {
                Some(v.lines().next().unwrap_or(v).trim().to_string())
            },
            None,
        ),
        (Err(_), Ok(_)) if outdated => ("incompatible".to_string(), Some(version_label), None),
        (Err(ve), Ok(_)) => (
            "version_unavailable".to_string(),
            None,
            Some(ve.message.clone()),
        ),
        _ => ("unknown".to_string(), None, None),
    };

    CliExecutableInfo {
        status,
        configured_path,
        resolved_path: Some(resolved_str),
        discovery_source: normalize_source(&source),
        available: true,
        reported_version,
        binary_name,
        supported_commands: parsed_cmds,
        missing_capabilities,
        supports_json_output,
        supports_provider_flags,
        detail,
        provenance_note:
            "Build provenance (source commit / dirty state) is not embedded in `--version` output and is treated as unknown."
                .into(),
        probe_error,
        probe_ms,
        probe_cached: false,
    }
}

fn normalize_source(src: &str) -> String {
    match src {
        "Configured in Settings" => "configured".into(),
        "PINORA_CLI_PATH environment variable" => "env".into(),
        "System PATH" => "path".into(),
        "Cargo user bin (~/.cargo/bin)" => "cargo_bin".into(),
        other => other.to_ascii_lowercase(),
    }
}

fn required_studio_tokens() -> Vec<String> {
    [
        "create",
        "build",
        "check",
        "test",
        "dev",
        "--template",
        "--ref",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect()
}

/// Parses subcommand names from clap or legacy `pinora help` output safely (untrusted text).
pub fn parse_help_commands(help_text: &str) -> Vec<String> {
    let known = [
        "module",
        "project",
        "init",
        "info",
        "status",
        "doctor",
        "config",
        "source",
        "profile",
        "create",
        "build",
        "check",
        "dev",
        "test",
        "run",
        "flash",
        "monitor",
        "add",
        "listcomponents",
        "help",
    ];
    let mut found = Vec::new();
    for line in help_text.lines() {
        let trimmed = line.trim();
        let Some(first) = trimmed.split_whitespace().next() else {
            continue;
        };
        let lower = first.to_ascii_lowercase();
        if known.contains(&lower.as_str()) && !found.contains(&lower) {
            found.push(lower);
        }
    }
    found
}

fn executable_stamp_key(path: &Path, source: &str) -> String {
    let meta = fs::metadata(path).ok();
    let len = meta.as_ref().map(|m| m.len()).unwrap_or(0);
    let mtime = meta
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{}|{}|{}|{}", path.display(), source, len, mtime)
}
