use crate::{
    config::display_path,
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

pub fn command(executable: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut cmd = Command::new(executable);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd
}

pub fn find_program(name: &str) -> Option<PathBuf> {
    let path = Path::new(name);
    if path.is_absolute() {
        return path.is_file().then(|| path.to_path_buf());
    }
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).find_map(|dir| {
        #[cfg(windows)]
        let p = dir.join(format!("{}.exe", name.trim_end_matches(".exe")));
        #[cfg(not(windows))]
        let p = dir.join(name);
        p.is_file().then_some(p)
    })
}

pub fn cli_path(settings: &Settings) -> StudioResult<PathBuf> {
    if !settings.cli_path.trim().is_empty() {
        let path = PathBuf::from(&settings.cli_path);
        if !path.is_absolute() || !path.is_file() {
            return Err(StudioError::invalid_path(
                "CLI path must point to an existing absolute executable path. Select pinora.exe in Settings.",
            ));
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
        return Ok(path);
    }
    find_program("pinora")
        .or_else(|| {
            let reference = PathBuf::from("C:/Dev/Pinora/pinora_cli/target/debug/pinora.exe");
            reference.is_file().then_some(reference)
        })
        .ok_or_else(|| {
            StudioError::missing_executable(
                "Pinora CLI was not found. Set an executable path in Settings; Studio will not install or rebuild it.",
            )
        })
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

pub fn diagnose(settings: &Settings) -> Diagnostics {
    let mut result = Diagnostics {
        cli_path: String::new(),
        compatible: false,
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

    match cli_path(settings) {
        Err(e) => result.detail = e.to_string(),
        Ok(path) => {
            result.cli_path = display_path(&path);
            let mut version = command(&path);
            version.arg("--version");
            let mut help = command(&path);
            help.arg("help");
            match (capture(version), capture(help)) {
                (Ok(version), Ok(help)) => {
                    result.version = version;
                    result.compatible = [
                        "--template",
                        "--ref",
                        "pinora check",
                        "pinora test",
                        "pinora dev",
                        "listcomponents",
                    ]
                    .iter()
                    .all(|token| help.contains(token));
                    result.detail = if result.compatible {
                        "Help contract matches the supported adapter. Tool presence does not prove firmware or board readiness."
                    } else {
                        "This executable's help does not match the required contract. Choose the current CLI build."
                    }
                    .into();
                }
                (Err(e), _) | (_, Err(e)) => result.detail = e.to_string(),
            }
        }
    }
    result
}

pub fn open_location(path: &Path, editor: bool) -> StudioResult<()> {
    let path = fs::canonicalize(path).map_err(|e| {
        StudioError::invalid_path(format!("Location unavailable: {e}")).with_detail(e)
    })?;
    if editor {
        let mut candidates = vec![];
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            candidates.push(PathBuf::from(local).join("Programs/Microsoft VS Code/Code.exe"));
        }
        if let Some(programs) = std::env::var_os("ProgramFiles") {
            candidates.push(PathBuf::from(programs).join("Microsoft VS Code/Code.exe"));
        }
        if let Some(p) = find_program("code") {
            candidates.push(p);
        }
        let exe = candidates
            .into_iter()
            .find(|p| p.is_file())
            .ok_or_else(|| {
                StudioError::missing_executable(
                    "VS Code native executable not found. Install VS Code or use Open folder.",
                )
            })?;
        command(exe)
            .arg("--")
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| {
                StudioError::process(format!("Cannot launch VS Code: {e}")).with_detail(e)
            })?;
    } else {
        #[cfg(windows)]
        {
            command("explorer.exe").arg(path).spawn().map_err(|e| {
                StudioError::process(format!("Cannot open File Explorer: {e}")).with_detail(e)
            })?;
        }
        #[cfg(target_os = "macos")]
        {
            command("open").arg(path).spawn().map_err(|e| {
                StudioError::process(format!("Cannot open Finder: {e}")).with_detail(e)
            })?;
        }
        #[cfg(all(not(windows), not(target_os = "macos")))]
        {
            command("xdg-open").arg(path).spawn().map_err(|e| {
                StudioError::process(format!("Cannot open file manager: {e}")).with_detail(e)
            })?;
        }
    }
    Ok(())
}
