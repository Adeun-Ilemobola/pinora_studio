# Phase 04 — Stabilization Checkpoint Report

- **Phase status:** Complete (stopped at Phase 04 checkpoint; ready for Phase 05 authorization)
- **Completed:** 2026-12-06
- **Active repository:** `C:\Dev\Pinora\pinora_studio` (sole modified repository)
- **Git branch:** `feature/studio-modernization` (pushed & verified on `origin/feature/studio-modernization`; `main` untouched at `94631d5`)
- **Starting checkpoint:** `9955c6e26c37868ccbb9c1463ded265d49989f3f` (Phase 03 checkpoint hash registration)
- **Final Phase 04 code/docs commit before checkpoint docs:** `45f8f0c2321ac14f67ca1009fc045cff2e8c65d5`
- **Studio version:** `0.1.0` (verified aligned across `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`)
- **Reference repositories:** `Pinora_Templat` (`feature/ui-gpui-migration` @ `f38253e`) and `pinora_cli` (`main` @ `eb17456`) verified strictly read-only and untouched.

---

## 1. Stabilization Summary

Phase 04 validated Pinora Studio end-to-end across five clearly separated verification layers — **unit/contract tests**, **mocked-IPC UI smoke & layout automation (`playwright-core`)**, **isolated Rust service & process-runner integration tests**, **real native binary & external opener runtime checks**, and **optimized local release compilation** — before authorizing Phases 05–09 ecosystem feature work.

Key stabilization achievements:
- **Reproducible UI smoke suite (`MOD-0009` resolved):** Added `playwright-core@1.65.2` as a single minimal `devDependency` (+1 package in `bun.lock`, zero browser binary download), added `bun run test:ui`, auto-spawned an ephemeral Vite server, auto-detected system Edge/Chrome/Chromium, and executed **46 mocked-IPC assertions** with 0 page/console errors and verified 0 idle `list_operations` calls.
- **Expanded Rust integration coverage:** Grew Rust tests from **18 → 25 passing tests** (`15` unit + `3` process runner + `7` isolated stabilization workflow integration tests in `src-tauri/tests/stabilization_workflows.rs`).
- **Resolved three real stabilization defects discovered during verification:**
  1. `MOD-0015` (UX regression caught via screenshot inspection): Navigating between routes kept `#main-content` at the prior view's `scrollTop`, clipping new page headers. Fixed in `src/app/shell/AppShell.tsx` and guarded by a regression assertion in `test/ui-smoke.cjs`.
  2. `MOD-0016` (Persistence cache edge case): Rapid same-length external overwrites to `studio.json` or `esp_rust_projects.json` (e.g., `"grid"` → `"list"`, exact same byte length within one 15.6ms NTFS tick) could keep `(mtime, len)` identical in `FileStamp`. Fixed in `src-tauri/src/store.rs` via a zero-dependency FNV-1a 64-bit recent-write checksum (`age <= 2s`) while preserving zero-content-read stat caching at steady state.
  3. **Legacy CLI empty-version display polish:** Live diagnostics against the host `C:\Users\Owner\.cargo\bin\pinora.exe` showed it exits `0` with empty stdout on `--version` (printing its error to stderr), yielding an empty `version: ""`. Fixed in `src-tauri/src/services/tools.rs` to report `"Legacy (no --version output)"`.
- **Identified one pre-existing packaging blocker (`MOD-0017`):** `bun run tauri build` fails bundler validation because `src-tauri/tauri.conf.json` uses `"identifier": "com.adeun.pinora_studio"` (contains `_`). Preserved unchanged to avoid stranding existing `%APPDATA%\com.adeun.pinora_studio\studio.json` user data until a migration-safe rename is authorized. Meanwhile, `cargo build --release --offline --features custom-protocol` succeeded cleanly (`10.91 MB` optimized binary).
- **Cleaned up root `README.md` (`MOD-0002` fully resolved):** Removed all remaining hardcoded personal paths and documented accurate prerequisites, commands, isolated test environment variables, architecture, and CLI compatibility limitations.

---

## 2. Isolated Test Environment & Cleanup Procedure

All Phase 04 tests ran in isolated temporary directories so user projects, registries, and Studio settings were never touched:

| Variable / Path | Purpose | Cleanup |
| --- | --- | --- |
| `PINORA_HOME` | Isolated directory containing synthetic `esp_rust_projects.json` | Auto-deleted via `Drop` in Rust tests (`std::env::temp_dir()/pinora-studio-stab-*`); manual scratch folders deleted after run |
| `PINORA_STUDIO_HOME` | Isolated directory containing `studio.json`, `.bak`, `studio.lock`, `studio.runner.lock` | Auto-deleted via `Drop` in Rust tests; verified `0` retained `.lock` files on shutdown |
| `WEBVIEW2_USER_DATA_FOLDER` | Isolated WebView2 browser profile for native desktop runs | Stored under non-repo scratch directory; never committed |
| `STUDIO_SMOKE_OUT` | Screenshot & `results.json` directory for `bun run test:ui` (defaults to `os.tmpdir()/pinora-studio-ui-smoke`) | Outside Git repository; zero tracked repo artifacts |
| `STUDIO_VERIFY_OUT` | Log & build artifact directory for `test/verify.ps1` (defaults to OS temp dir) | Outside Git repository; zero tracked repo artifacts |
| `CARGO_TARGET_DIR` | Redirected to gitignored `test/build/native` | Ignored via `.gitignore` (`/test/build/`) |

---

## 3. Stabilization Acceptance Matrix

Classifications: **Passed** | **Passed with fixture** | **Failed** | **Blocked** | **Not tested** | **Not applicable**

| Area / Workflow | Classification | Test Category | Evidence & Notes |
| --- | --- | --- | --- |
| Frozen lockfile & dependency integrity (`bun install --frozen-lockfile`) | **Passed** | Build / Toolchain | 154 installs across 214 packages (0 changes); `check:versions` confirms `0.1.0` across all 4 manifests |
| TypeScript & domain/state unit tests (`tsc --noEmit`, `bun run test`) | **Passed** | Unit / Contract | 0 TS errors; 17 tests / 79 assertions passing (`test/domain.test.ts` + `test/state.test.ts`) |
| Rust formatting, Clippy, & unit tests | **Passed** | Unit / Static Analysis | `cargo fmt --check` clean; `cargo clippy --all-targets -- -D warnings` 0 warnings; 15/15 Rust unit tests pass |
| Portable UI smoke suite (`bun run test:ui`, 46 assertions) | **Passed with fixture** | Mocked IPC Integration | Self-contained Vite + `playwright-core` + Edge; 46/46 assertions pass, 0 page/console errors; screenshots inspected |
| Native desktop startup, idle CPU/RAM, & window resize (`1440×900`, `1280×800`, `800×600`) | **Passed with fixture** | Native Tauri Runtime | Embedded `pinora_studio.exe` started in `80 ms` (HWND), `0.31%` CPU (`15.62 ms`/5s idle), `8.89 MiB` private RAM, `MoveWindow` succeeded at all 3 sizes |
| Native interactive desktop clicks & graceful `WM_CLOSE` in interactive GUI session | **Not tested** | Manual Interactive | Background non-interactive Windows session cannot inspect live `MainWindowTitle` or click WebView2 UI; see Section 6 checklist for maintainer |
| Project discovery (valid, missing, invalid, duplicate/copied, empty, malformed, Studio-only) | **Passed with fixture** | Isolated Rust Integration | `stabilization_workflows::discovery_covers_valid_missing_invalid_duplicate_empty_malformed_and_focus_fingerprint` (real `PINORA_HOME` temp filesystem) |
| External registry change detection on focus (`workspace_fingerprint`) | **Passed with fixture** | Rust Integration + Mocked IPC | Verified both backend `workspace_fingerprint` token delta and frontend `window.focus` refresh adding `external_cli_project` |
| Create Project lifecycle & repeated creation (`MOD-0012`) | **Passed with fixture** | Rust Process + Mocked IPC | Verified sequential create 1 → succeed → reopen resets form → create 2; active-run close/reopen preserves live run; controlled PS CLI fixture runs twice through `--studio-worker` |
| Real Pinora CLI project creation (`pinora create`) | **Blocked** | Real External Process | Host `C:\Users\Owner\.cargo\bin\pinora.exe` is an outdated pre-contract build (`outdated_cli: true`, missing `--template`/`--ref`/`check`/`test`/`dev`); CLI repo is read-only |
| Settings load, save, reset, restart persistence, non-conflicting merge, conflict banner (`MOD-0008`) | **Passed with fixture** | Rust Integration + Mocked IPC | `stabilization_workflows::settings_and_metadata_survive_restart_and_interrupted_runs_recover` + `test/ui-smoke.cjs` (Reset, view merge, Keep my edits, Reload saved) |
| Persistence cache invalidation (rapid same-length external overwrite `MOD-0016`) & corruption fail-closed | **Passed with fixture** | Isolated Rust Integration | `stabilization_workflows::store_invalidates_rapid_same_length_external_edits_and_updates_fingerprint` (exact same byte len `"grid"` → `"list"`); `.bak` preserved on corrupt JSON |
| Studio catalog removal (`forget_catalog`, cancel/confirm, restart persistence, CLI protection) | **Passed with fixture** | Rust Integration + Mocked IPC | `stabilization_workflows::forget_catalog_removes_only_studio_entries_persists_restart_and_preserves_files` + `test/ui-smoke.cjs` (cancel keeps entry, confirm removes, files untouched, registered refused with `Unsupported`) |
| External app launch — VS Code (`MOD-0010`: spaces, Unicode, no `\\?\`) | **Passed** | Real External Process | Live isolated `Code.exe --user-data-dir ... -- <path>` launched cleanly (`9` procs, `HasVerbatim=False`, `HasTargetPath=True`) + Rust path normalization & missing-path `InvalidPath` tests |
| External app launch — Windows File Explorer | **Passed with fixture** / **Not tested (GUI window)** | Rust Integration + Manual | `normalize_external_path` & missing-path `InvalidPath` verified in Rust; non-interactive shell cannot enumerate `Shell.Application.Windows()` GUI tabs (verify in manual checklist) |
| External app launch — UNC network share path | **Passed with fixture** | Rust Unit Test | `external_path_normalization_strips_verbatim_preserves_unc_spaces_and_unicode` verifies `\\?\UNC\server\share` → `\\server\share`; no live SMB share mounted in test host |
| Process supervision, streaming, stderr draining, bounded logs, cancellation, overlapping rejection, interrupted recovery | **Passed with fixture** | Real Worker Integration | `tests/process_runner.rs` (3 tests) + `stabilization_workflows.rs` (`repeated_controlled_cli_fixture_runs_and_busy_settings_rejection`, `interrupted_runs_recover`) using real `CARGO_BIN_EXE_pinora_studio` + Win32 Job Object |
| Event-driven sync & zero idle polling (`MOD-0006`) | **Passed with fixture** | Mocked IPC + Rust Unit + Native | `test/ui-smoke.cjs` measured `0` idle `list_operations` / `load_workspace` calls over `3.2s`; native binary measured `0.31%` CPU (`15.62ms`/5s); `Store::disk_read_count()` verified cache hits |
| Host CLI compatibility diagnostics | **Passed** | Real Host Probe | `host_toolchain_diagnostics_reports_structured_status_without_crashing` verified `cli_found: true`, `cli_source: "path"`, `compatible: false`, `outdated_cli: true`, `version: "Legacy (no --version output)"`, and `just`/`cargo`/`bun`/`git` paths |
| Optimized local release binary (`cargo build --release --features custom-protocol`) | **Passed** | Release Build | Built cleanly offline in `1m 15s`; `test/build/native/release/pinora_studio.exe` (`10.91 MB`) |
| Windows installer packaging (`bun run tauri build`) | **Failed** *(pre-existing config defect `MOD-0017`)* | Packaging | Rejected by Tauri bundler due to underscore in `tauri.conf.json` identifier `"com.adeun.pinora_studio"`. Preserved intentionally pending maintainer migration decision |

---

## 4. Measured Runtime & Performance Evidence

All measurements were collected directly on this Windows host (2026-12-06):

| Metric | Measurement | Method / Context |
| --- | --- | --- |
| Idle `list_operations` IPC calls (3.2s window) | **0** (down from ~3–4 calls / 3.2s at 850ms) | `bun run test:ui` (`results.json` counter) |
| Idle `load_workspace` IPC calls (3.2s window) | **0** | `bun run test:ui` (`results.json` counter) |
| Native binary startup to HWND | **80 ms** | Isolated `pinora_studio.exe` (`custom-protocol` debug build) |
| Native binary 5s idle CPU time | **15.62 ms** (**0.31%** of 1 core) | `Process.TotalProcessorTime` delta over 5s after 2.5s settle |
| Native Rust host working set / private memory | **44.23 MiB** WS / **8.89 MiB** private | `Process.WorkingSet64` / `PrivateMemorySize64` |
| Embedded WebView2 child processes (6 procs) | **410.18 MiB** combined WS | `Win32_Process` filtered by isolated `WEBVIEW2_USER_DATA_FOLDER` |
| Persistence disk reads on 5× repeated `Store::read()` | **0 additional reads** (100% cache hit) | `Store::disk_read_count()` in `stabilization_workflows.rs` |
| Production frontend bundle (`bun run build`) | JS `376.39 kB` (`115.49 kB` gzip), CSS `54.69 kB` (`11.00 kB` gzip) | `tsc && vite build` (`2.20s`) |
| Optimized release binary (`pinora_studio.exe`) | **10.91 MB** | `cargo build --release --offline --features custom-protocol` (`1m 15s`) |

---

## 5. Host CLI Compatibility Diagnostics (Recorded Output)

Actual `tools::diagnose(&Settings::default())` result on this host:
- **Discovered path:** `C:\Users\Owner\.cargo\bin\pinora.exe` (`cli_found: true`, `cli_source: "path"`)
- **Version reported:** `"Legacy (no --version output)"` (legacy executable exits `0` with empty stdout and prints `[ERROR] Usage: Unknown command '--version'. Run 'esp help' to see them all.` to stderr)
- **Compatibility:** `compatible: false`, `outdated_cli: true`
- **Actionable detail:** `"Discovered CLI is incompatible (missing required help tokens: --template, --ref, pinora check, pinora test, pinora dev). Select a compatible Pinora CLI build in Settings."`
- **Auxiliary tools detected:** `just` (`C:\Users\Owner\.cargo\bin\just.exe`), `cargo` (`C:\Users\Owner\.cargo\bin\cargo.exe`), `bun` (`C:\Users\Owner\.bun\bin\bun.exe`), `git` (`C:\Program Files\Git\cmd\git.exe`)
- **Supported workflows today:** Project discovery, portfolio filtering/sorting, local notes/tasks/collections, Studio catalog import/removal, architecture/source/provenance inspection, VS Code & Explorer launching, Settings persistence & diagnostics.
- **Blocked workflows until a compatible CLI binary is configured:** Live `pinora create`, `pinora build`, `pinora check`, `pinora test`, `pinora dev`.

---

## 6. Concise Manual Desktop Verification Checklist (For Maintainer Interactive Session)

Because background shell sessions on Windows cannot click inside live WebView2 desktop windows or verify Explorer shell tabs, run this 5-minute check on your interactive desktop using isolated environment variables:

```powershell
$env:PINORA_HOME = "$env:TEMP\pinora-manual-home"
$env:PINORA_STUDIO_HOME = "$env:TEMP\pinora-manual-studio"
New-Item -ItemType Directory -Force $env:PINORA_HOME, $env:PINORA_STUDIO_HOME | Out-Null
Set-Content "$env:PINORA_HOME\esp_rust_projects.json" "[]"
bun run tauri dev
```

1. **Startup & themes:** Confirm window opens cleanly (`Pinora Studio`), switch **Settings & tools → Paper / Graphite → Save preferences**, restart, and confirm persisted theme.
2. **External openers:** Import a temporary folder containing spaces/Unicode via **Open project**, click **Open folder** (File Explorer opens target folder) and **Open in VS Code** (VS Code opens target folder cleanly without `\\?\` issues).
3. **Catalog removal:** Open **Identity & origin** on that imported folder, verify **Remove from Studio catalog → Cancel** keeps it, then **Remove from Studio catalog → Confirm removal** removes it while leaving files on disk untouched.
4. **Window resize & shortcuts:** Resize down to ~`800×600` (top pill bar appears, no horizontal overflow), test `Ctrl+K`, `Ctrl+1..3`, `Ctrl+,`, and close the window cleanly (`X` button) verifying clean exit with zero `.lock` files remaining in `$env:PINORA_STUDIO_HOME`.
5. **Cleanup:** Delete `$env:TEMP\pinora-manual-home` and `$env:TEMP\pinora-manual-studio`.

---

## 7. Phase 05 Readiness Assessment

**Verdict: Ready to proceed to Phase 05 — Repository Intelligence.**

- All automated gates pass cleanly (**25 Rust tests**, **17 frontend unit tests / 79 assertions**, **46 mocked-IPC UI smoke assertions**, **0 Clippy warnings**, **0 TS errors**, **0 console/page errors**, **10.91 MB optimized release build**).
- Zero critical Studio regressions remain open.
- Known external/non-blocking items are explicitly tracked:
  - `MOD-0007`: Host `pinora.exe` is outdated (read-only CLI repo); Studio diagnoses it cleanly.
  - `MOD-0017`: `tauri.conf.json` identifier `"com.adeun.pinora_studio"` blocks `tauri build` installer bundling until a migration-safe rename (`com.adeun.pinora-studio`) is authorized (Phase 09/10).
