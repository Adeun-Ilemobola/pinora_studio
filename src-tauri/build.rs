use std::{
    env, fs,
    path::Path,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

fn main() {
    let attributes = tauri_build::Attributes::new();
    #[cfg(windows)]
    let attributes =
        attributes.windows_attributes(tauri_build::WindowsAttributes::new_without_app_manifest());
    tauri_build::try_build(attributes).expect("Tauri build metadata failed");

    // Apply the same Common Controls v6 manifest to the app and Rust test harness.
    // Otherwise dialog imports can fail before native unit tests begin.
    #[cfg(windows)]
    {
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg=/MANIFESTINPUT:{}",
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("common-controls.manifest")
                .display()
        );
        println!("cargo:rerun-if-changed=common-controls.manifest");
    }

    emit_embedded_build_metadata();
}

fn emit_embedded_build_metadata() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir.parent().unwrap_or(manifest_dir);

    println!("cargo:rerun-if-changed=tauri.conf.json");
    println!("cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH");

    // Track Git HEAD and active branch ref so embedded metadata refreshes on commits/checkouts.
    let git_dir = repo_root.join(".git");
    if git_dir.is_dir() {
        let head_file = git_dir.join("HEAD");
        if head_file.is_file() {
            println!("cargo:rerun-if-changed={}", head_file.display());
            if let Ok(head_text) = fs::read_to_string(&head_file) {
                if let Some(ref_rel) = head_text.trim().strip_prefix("ref: ") {
                    let ref_path = git_dir.join(ref_rel);
                    if ref_path.is_file() {
                        println!("cargo:rerun-if-changed={}", ref_path.display());
                    }
                }
            }
        }
        let packed_refs = git_dir.join("packed-refs");
        if packed_refs.is_file() {
            println!("cargo:rerun-if-changed={}", packed_refs.display());
        }
    }

    let git_sha = run_git(repo_root, &["rev-parse", "HEAD"])
        .filter(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .unwrap_or_else(|| "unavailable".into());
    let git_short_sha = if git_sha.len() >= 7 && git_sha != "unavailable" {
        git_sha[..7].to_string()
    } else {
        "unavailable".into()
    };
    let git_branch = run_git(repo_root, &["rev-parse", "--abbrev-ref", "HEAD"])
        .unwrap_or_else(|| "unavailable".into());
    let git_dirty = match run_git(
        repo_root,
        &["status", "--porcelain", "--untracked-files=no"],
    ) {
        Some(out) => {
            if out.is_empty() {
                "false"
            } else {
                "true"
            }
        }
        None => "unknown",
    };

    let (timestamp_secs, timestamp_source) = match env::var("SOURCE_DATE_EPOCH")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
    {
        Some(epoch) => (epoch, "source_date_epoch"),
        None => (
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            "build_clock",
        ),
    };
    let build_timestamp = format_utc_iso8601(timestamp_secs);

    let profile = env::var("PROFILE").unwrap_or_else(|_| "unknown".into());
    let target = env::var("TARGET").unwrap_or_else(|_| "unknown".into());
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_else(|_| "unknown".into());
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_else(|_| "unknown".into());
    let rustc_version = env::var("RUSTC")
        .ok()
        .and_then(|rustc| {
            Command::new(rustc)
                .arg("--version")
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        })
        .unwrap_or_else(|| "unavailable".into());

    let identifier = read_tauri_identifier(&manifest_dir.join("tauri.conf.json"))
        .unwrap_or_else(|| "unknown".into());

    println!("cargo:rustc-env=PINORA_BUILD_GIT_SHA={git_sha}");
    println!("cargo:rustc-env=PINORA_BUILD_GIT_SHORT_SHA={git_short_sha}");
    println!("cargo:rustc-env=PINORA_BUILD_GIT_BRANCH={git_branch}");
    println!("cargo:rustc-env=PINORA_BUILD_GIT_DIRTY={git_dirty}");
    println!("cargo:rustc-env=PINORA_BUILD_TIMESTAMP={build_timestamp}");
    println!("cargo:rustc-env=PINORA_BUILD_TIMESTAMP_SOURCE={timestamp_source}");
    println!("cargo:rustc-env=PINORA_BUILD_PROFILE={profile}");
    println!("cargo:rustc-env=PINORA_BUILD_TARGET={target}");
    println!("cargo:rustc-env=PINORA_BUILD_TARGET_OS={target_os}");
    println!("cargo:rustc-env=PINORA_BUILD_TARGET_ARCH={target_arch}");
    println!("cargo:rustc-env=PINORA_BUILD_RUSTC_VERSION={rustc_version}");
    println!("cargo:rustc-env=PINORA_BUILD_IDENTIFIER={identifier}");
}

fn run_git(repo_root: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("--no-optional-locks")
        .args(args)
        .current_dir(repo_root)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn read_tauri_identifier(path: &Path) -> Option<String> {
    let raw = fs::read_to_string(path).ok()?;
    for line in raw.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("\"identifier\"") {
            let after_colon = rest.trim_start().strip_prefix(':')?.trim();
            let quoted = after_colon.trim_end_matches(',').trim();
            if quoted.starts_with('"') && quoted.ends_with('"') && quoted.len() >= 2 {
                return Some(quoted[1..quoted.len() - 1].to_string());
            }
        }
    }
    None
}

/// Pure UTC ISO-8601 formatter (Howard Hinnant civil-from-days algorithm) — zero dependencies.
fn format_utc_iso8601(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    let second = rem % 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };

    format!("{year:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}Z")
}
