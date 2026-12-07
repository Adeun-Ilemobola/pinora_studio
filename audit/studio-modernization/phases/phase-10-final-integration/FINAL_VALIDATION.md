# Pinora Studio — Final Validation & Performance Evidence (Phase 10)

- **Validated application source commit:** `745d823d4711ed2114252b81529aa78c76551890`
- **Date:** 2026-12-06
- **Host environment:** Windows x64, Bun `1.4.5`, Vite `7.3.7`, TypeScript `5.8.3`, Rust/Cargo stable, Microsoft Edge WebView2

## 1. Automated Deterministic Validation Suite

| Check | Command | Exit | Result |
| --- | --- | ---: | --- |
| Locked install | `bun install --frozen-lockfile` | `0` | 154 installs across 214 packages (no changes) |
| TypeScript | `bun x tsc --noEmit` | `0` | 0 errors |
| Frontend unit tests | `bun run test` | `0` | **32 passed, 0 failed** (`167` assertions across 7 test files) |
| Version & identifier parity | `bun run check:versions` | `0` | `0.1.0` across all 4 manifests; identifier `com.adeun.pinora-studio` |
| Production frontend build | `bun run build` | `0` | Initial JS `400.34 kB` (`123.35 kB` gzip); 0 Vite >500 kB warnings; 0 circular warnings |
| Playwright mocked-IPC UI smoke | `STUDIO_SMOKE_OUT=test/build/phase-10-evidence bun run test:ui` | `0` | **113 assertions passed**, 0 page/console errors, 0 idle `list_operations` delta, 0 eager startup probes, `45` screenshots saved |
| Rust formatting | `cargo fmt --manifest-path src-tauri/Cargo.toml --check` | `0` | 0 formatting diffs |
| Rust deterministic suite | `cargo test --manifest-path src-tauri/Cargo.toml --offline --target-dir test/build/native` | `0` | **40 passed, 0 failed** (15 unit + 3 CLI + 1 cross-feature integration + 3 process runner + 3 project + 3 repo + 7 stabilization + 2 Studio self-management + 3 template; 5 opt-in live tests ignored) |
| Rust Clippy | `cargo clippy --manifest-path src-tauri/Cargo.toml --offline --target-dir test/build/native --all-targets -- -D warnings` | `0` | 0 warnings |
| Embedded debug binary | `cargo build --manifest-path src-tauri/Cargo.toml --offline --target-dir test/build/native --features custom-protocol` | `0` | Compiled cleanly |
| Windows release & installers | `bun run tauri build` | `0` | Release `.exe` + WiX MSI + NSIS Setup generated cleanly |

## 2. Opt-In Live Ecosystem & Isolated Real-CLI Verification (`--ignored --nocapture`)

All **5 / 5** opt-in live tests passed:

| Test | Observed Metrics & Outcome |
| --- | --- |
| `live_readonly_ecosystem_verification` | Local-only 3 repos: `332 ms`; initial GitHub remote: `1,967 ms`; cached: `417 ms`; lazy history `176 ms`, commit detail `150 ms`, Actions `213 ms`, Releases `459 ms`, Collab `218 ms`. Observed `Pinora_Templat@e73ae5a`, `pinora_cli@9d1f5ed`, `pinora_studio@bf2fda2`. |
| `live_readonly_template_workspace_verification` | Initial `332 ms`, cached `319 ms`, forced `311 ms`; `0` GitHub calls (`remote_status=not_loaded`); discovered 6 components, 2 UI variants (`UI`, `UI_GPUI`), 39 commands, 10 relationships, 40 docs, 6 test suites, 3 diagnostics (incl. `MOD-0007`). |
| `live_readonly_cli_management_verification` | Initial `812 ms` (`probe_ms=93`, `source_ms=3`), cached `304 ms`, `0` GitHub calls. Detected incompatible host `C:\Users\Owner\.cargo\bin\pinora.exe` vs `pinora_cli@9d1f5ed` (`0.2.0-dev.1`, `clap 4.6.1`, 19 cmds, 5 providers). |
| `live_readonly_registered_projects_verification` | Workspace discovery `3 ms` (4 legacy registry entries, untouched); detail initial `95 ms`, cached `1 ms`. |
| `live_readonly_real_cli_isolated_end_to_end_workflow` | Configured maintainer's prebuilt `pinora_cli\target\release\pinora.exe` (`0.2.0-dev.1`) strictly inside an isolated temp `PINORA_HOME` + `PINORA_STUDIO_HOME`: `diagnose` compatible (`true`), real `pinora create` via Studio worker succeeded in **`708 ms`** (`exit 0`, `265` log lines), populated both `projects.json` and `esp_rust_projects.json`, Studio discovered schema-v2 project (`3` components, `pinora.toml=true`, `46` commands, `20` gated ops), real `pinora doctor` exited `0`, and persisted user metadata survived simulated restart with `0` locks retained. |

## 3. Native Lifecycle & Runtime Performance Measurements

Executed via [test/verify-native-lifecycle.ps1](../../../../test/verify-native-lifecycle.ps1) in isolated `PINORA_HOME` / `PINORA_STUDIO_HOME` / `WEBVIEW2_USER_DATA_FOLDER`:

| Metric | Debug Binary (`test/build/native/debug`) | Final Release Binary (`745d823`) |
| --- | ---: | ---: |
| Startup to visible `Tauri Window` HWND | `124 ms` | `155 ms` |
| Graceful `WM_CLOSE` shutdown latency | `34 ms` | `78 ms` |
| Graceful exit (`FORCED_KILL=False`, `EXIT_CODE=0`) | **Pass (`0`)** | **Pass (`0`)** |
| Host process Working Set (`WorkingSet64`) | `45.88 MiB` | `40.02 MiB` |
| Host process Private Bytes (`PrivateMemorySize64`) | `9.57 MiB` | `8.95 MiB` |
| WebView2 direct child Working Set / Private Bytes | `119.32 MiB` / `33.68 MiB` | `121.88 MiB` / `34.40 MiB` |
| Idle CPU delta over 3 seconds (`TotalProcessorTime`) | `0.00 ms` | `0.00 ms` |
| Idle `list_operations` IPC calls (3.2s window, Playwright) | `0` | `0` |
| Retained `.lock` files / orphaned child processes / temp cleanup | `0` / `0` / `True` | `0` / `0` / `True` |

## 4. Final Frontend Bundle Breakdown (`745d823`, w/ `zod@4.6.6` Security Patch)

- **Initial JS entry (`dist/assets/index-CXgKlNo2.js`):** **`400.34 kB`** raw / **`123.35 kB`** gzip (`-24.35%` vs Phase 08 unsplit `529.21 kB`; `-29.46%` vs Phase 09 pre-split `567.55 kB`; **0 Vite >500 kB warnings**)
- **Total JS across all 26 emitted chunks:** `598,628 B` (`584.60 kB` raw)
- **CSS (`dist/assets/index-BJ6QXkmL.css`):** `76,095 B` (`76.10 kB` raw / `14.24 kB` gzip)
- **Lazy route chunks:** `TemplatePage` (`36.45 kB` / `7.87 kB` gz), `ProjectWorkspacePage` (`34.94 kB` / `10.10 kB` gz), `StudioPage` (`33.55 kB` / `7.73 kB` gz), `RepositoryDetailPage` (`28.58 kB` / `7.28 kB` gz), `CliPage` (`28.53 kB` / `6.51 kB` gz), `CreateProjectDialog` (`12.40 kB` / `3.91 kB` gz), `SettingsPage` (`7.86 kB` / `3.05 kB` gz), `RepositoriesPage` (`5.13 kB` / `1.78 kB` gz), `ActivityPage` (`5.00 kB` / `2.15 kB` gz).

## 5. Dependency Security Audit Summary

| Tool | Before Phase 10 Patch | After Phase 10 Patch (`bf2fda2`) | Remaining Advisories Assessment |
| --- | --- | --- | --- |
| `bun audit` | 15 (8 high, 5 moderate, 2 low) | **1 low** (`esbuild@0.27.7` `GHSA-g7r4-m6w7-qqqr`) | Fixed all 8 high & 5 moderate (incl. runtime `zod 4.4.3 -> 4.6.6`, `vite 7.3.5 -> 7.3.7`). Remaining 1 low applies only to `esbuild` dev server on Windows — not shipped in production bundle. |
| `cargo audit` | 6 vulnerabilities (13 warnings) | **3 vulnerabilities** (13 warnings) | Fixed all 3 runtime-reachable advisories (`webpki-roots 1.0.9 -> 1.0.12`, `url 2.5.8 -> 2.5.9`, `cookie 0.18.1 -> 0.18.3`). Remaining 3 (`quick-xml@0.39.4` via `plist`/`tauri-utils` build-time metadata, `rkyv@0.7.46` transitive in Tauri) require upstream Tauri major releases and are not exposed to untrusted input in Studio. |

## 6. Final Visual Evidence

`45` Playwright dark & light screenshots across `1440×900`, `1280×800`, and `800×600` (covering Projects Portfolio, Project Workspace, Create Project Preview, Activity, Repositories Overview & Detail, Template Workspace, CLI Management, Studio Self-Management, Settings, Error & Empty states) are stored in gitignored `test/build/phase-10-evidence/` and were visually inspected with zero layout overflow or contrast defects.
