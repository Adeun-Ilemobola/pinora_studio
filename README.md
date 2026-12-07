# Pinora Studio

A local-first desktop development, project management, and repository intelligence platform for the **Pinora** ecosystem, built with **Tauri 2**, **Rust**, **React 19**, **TypeScript**, **Vite**, and **Bun**.

Studio `0.1.0` (`com.adeun.pinora-studio`) is versioned independently from `pinora_cli` and `Pinora_Templat`. `package.json` is the single version authority verified automatically against `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, and `src-tauri/Cargo.lock` via `bun run check:versions`.

---

## Key Capabilities

- **Project Management (`Ctrl+1`, `Ctrl+2`):** Unified discovery across modern `${PINORA_HOME:-~/.pinora}/projects.json` (schema v2 composable projects) and legacy `${PINORA_HOME:-~}/esp_rust_projects.json` (schema v1 flat projects) plus Studio-only catalog imports. Supports GPUI (`UI_GPUI/`) and Tauri (`UI/`) desktop variants, `pinora.toml` and component inspection, read-only local project Git status, capability-gated workflows (`build`, `check`, `test`, `dev`, `doctor`), local notes/collections/tags/tasks, and provider-aware project creation with a non-mutating expected-plan preview.
- **Activity & Supervised Process Runner (`Ctrl+3`):** Serialized CLI workflow execution through a dedicated `--studio-worker` supervisor with Win32 Job Object whole-tree cancellation (`Stop process tree`), bounded live stdout/stderr log streaming (`400` lines/run in memory, `50` summaries persisted), log export, and active-operation window close protection.
- **Repository Intelligence (`Ctrl+4`):** Strictly read-only local Git inspection (`--no-optional-locks`, prompt-free, bounded timeout) and backend-only GitHub REST API integration (`ureq` with TTL caching and stale offline fallback) for `Pinora_Templat`, `pinora_cli`, and `pinora_studio` (branches, paginated commit history, commit diffs, working-tree changes, Actions, Releases/tags, and Issues/PRs).
- **Template Workspace (`Ctrl+5`):** Dynamic read-only discovery of `Pinora_Templat` covering ESP32 firmware, `pinora-protocol`, multiple desktop UI variants (`UI/` and `UI_GPUI/`), TOML/JSON manifest inspection, `justfile` development commands, component relationships, documentation, tests, and `MOD-0007` configuration discrepancy diagnostics.
- **CLI Management (`Ctrl+6`):** Read-only inspection of the discovered `pinora` executable, local `pinora_cli` source checkout, clap command catalog, dual project registries, redacted `config.json` profiles & named sources, composable providers (`esp_idf_rust`, `rust`, `gpui`, `tauri`, `legacy_template`), and Template/Studio compatibility diagnostics.
- **Studio Self-Management & Diagnostics (`Ctrl+7`):** Deterministic embedded build metadata (`src-tauri/build.rs`, honoring `SOURCE_DATE_EPOCH`), running vs local source vs remote GitHub release/tag distinction, cached Ecosystem Health dashboard, read-only application storage & migration diagnostics, and redacted Markdown/JSON diagnostic report export (home paths replaced with `<HOME>` by default; tokens, credentials, env vars, and user notes/tasks always excluded).
- **Settings & Tools (`Ctrl+,`), Command Palette (`Ctrl+K`), & Themes:** Draft-synchronized preferences with external-edit merge/conflict detection, Graphite dark / Paper light / System themes, and responsive layouts verified across `1440×900`, `1280×800`, and `800×600`.

---

## Supported & Verified Platforms

| Platform | Support Status | Verification Status |
| --- | --- | --- |
| **Windows 10/11 (x64)** | Primary supported desktop target (WebView2, Win32 Job Object tree stop, WiX MSI & NSIS installers) | **Verified** (embedded debug & release builds, graceful native startup/shutdown, WiX MSI & NSIS packaging, isolated real-CLI E2E) |
| **macOS / Linux** | Portable path/opener/capability abstractions implemented (`supports_tree_stop = false` safely communicated) | **Not natively verified** in this Windows workspace |

---

## Prerequisites

- **Bun** (`1.4+`) — JavaScript/TypeScript runtime, package manager, and unit test runner
- **Rust & Cargo** (stable toolchain with `rustfmt` and `clippy`)
- **Windows desktop prerequisites:** Microsoft Edge WebView2 Runtime, MSVC build tools, and Tauri 2 bundling tools (WiX / NSIS are downloaded/invoked automatically by `tauri build` on Windows)
- **Chromium-family browser** (Microsoft Edge, Google Chrome, or Chromium — auto-detected by `bun run test:ui`, or override with `PLAYWRIGHT_EXECUTABLE_PATH`)

---

## Installation & Development

```powershell
# Install exact locked frontend dependencies
bun install --frozen-lockfile

# Launch full desktop application in development mode
bun run tauri dev
```

Running `bun run dev` alone renders a browser preview without Tauri IPC and cannot inspect local files, repositories, or CLI workflows.

## Build & Windows Packaging

```powershell
# Verify version & identifier parity (0.1.0 / com.adeun.pinora-studio)
bun run check:versions

# Production route-split frontend bundle
bun run build

# Embedded native debug binary
cargo build --manifest-path src-tauri/Cargo.toml --features custom-protocol

# Full optimized Windows release binary + x64 WiX MSI & NSIS Setup installers
bun run tauri build
```

Generated release artifacts are written under gitignored `src-tauri/target/release/` (`pinora_studio.exe`, `bundle/msi/Pinora Studio_0.1.0_x64_en-US.msi`, `bundle/nsis/Pinora Studio_0.1.0_x64-setup.exe`). Local builds are unsigned unless Windows Authenticode signing is configured.

---

## Testing & Verification

| Layer | Command | Scope |
| --- | --- | --- |
| TypeScript check | `bun x tsc --noEmit` | Strict static type checking across `src/` |
| Frontend unit tests | `bun run test` | `32` tests (`167` assertions) covering domain schemas, state reconciliation, repositories, template, CLI, projects, and Studio self-management |
| Mocked-IPC UI smoke & responsive suite | `bun run test:ui` | Portable `playwright-core` suite (`113` assertions, `0` page/console errors, `0` idle `list_operations` polling, `0` eager startup probes) across dark/light `1440×900`, `1280×800`, and `800×600`. Writes screenshots to `STUDIO_SMOKE_OUT` (default: OS temp dir). **Not native Tauri runtime integration.** |
| Version & identifier parity | `bun run check:versions` | Verifies `0.1.0` across all 4 manifests and `com.adeun.pinora-studio` identifier format |
| Rust formatting & lint | `cargo fmt --manifest-path src-tauri/Cargo.toml --check` & `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | Zero-warning formatting and static analysis |
| Rust unit & deterministic integration tests | `cargo test --manifest-path src-tauri/Cargo.toml --offline` | `40` deterministic tests across 8 suites (atomic store, process supervision, stabilization, repository intelligence, template workspace, CLI management, project management, Studio self-management + 14 legacy storage migration scenarios, and cross-feature integration) |
| Opt-in live read-only ecosystem & isolated real-CLI tests | `cargo test --manifest-path src-tauri/Cargo.toml -- --ignored --nocapture` | `5` opt-in live tests verifying sibling checkouts, public GitHub API, read-only user registries, and isolated end-to-end execution when a compatible prebuilt `pinora.exe` is present |
| Native Windows startup/shutdown lifecycle | `powershell -ExecutionPolicy Bypass -File test/verify-native-lifecycle.ps1` | Launches binary in isolated `PINORA_HOME` / `PINORA_STUDIO_HOME` / `WEBVIEW2_USER_DATA_FOLDER`, targets the exact `Tauri Window` HWND, verifies graceful `WM_CLOSE` exit `0`, `0` idle CPU delta, `0` retained locks, `0` remaining children, and temp cleanup |

---

## Architecture Overview

### Frontend (`src/`)
- `src/app/` — Root bootstrap (`App.tsx`), centralized route registry & shortcuts (`navigation/routes.ts`, `Ctrl+1..7`, `Ctrl+,`, `Ctrl+K`), and layout chrome (`shell/AppShell.tsx` with `React.lazy()` + `<Suspense>` + `RouteErrorBoundary` route-level code splitting across 9 secondary views/dialogs).
- `src/state/` — Separated event-driven React contexts (`WorkspaceContext`, `OperationsContext`, `RunnerStatusContext`, `RepositoriesContext`, `TemplateContext`, `CliContext`, `StudioInfoContext`) with zero idle polling and lazy-loaded ecosystem workspaces.
- `src/services/` — Typed Tauri IPC bridges (`bridge.ts`, `repositories.ts`, `template.ts`, `cli.ts`, `projects.ts`, `studio.ts`), Zod schemas, `StudioCommandError`, and version authority.
- `src/pages/` — Modular feature workspaces (`projects/`, `activity/`, `repositories/`, `template/`, `cli/`, `studio/`, `settings/`) + shared primitives (`src/components/common/`).
- `src/theme/` & `src/styles/` — Dark/light/system theme sync and 16 modular pure-CSS stylesheets.

### Backend (`src-tauri/src/`)
- `build.rs`, `main.rs`, `lib.rs` — Deterministic embedded build metadata (`PINORA_BUILD_*`), `--studio-worker` pre-Tauri dispatch, safe startup legacy identifier migration, `Backend` managers, active-job close guard, and 36 registered Tauri IPC commands.
- `commands/` — Thin `spawn_blocking` IPC handlers (`workspace`, `operations`, `tools`, `repositories`, `template`, `cli`, `projects`, `studio`).
- `services/` — Concrete domain modules (`registry`, `discovery`, `workspace`, `jobs`, `process_tree`, `tools`, `git`, `github`, `repositories`, `template/*`, `cli/*`, `projects/*`, `studio/*`).
- `store.rs`, `config.rs`, `error.rs`, `*models.rs` — Schema-v1 atomic JSON store with `FileStamp` read caching, platform path normalization (stripping Windows `\\?\`), structured `StudioError`, and strongly typed DTOs.

---

## CLI & Template Configuration

- **Pinora CLI discovery order:** `settings.cli_path` (Settings & tools) → `PINORA_CLI_PATH` → `pinora` on `PATH` → `~/.cargo/bin/pinora[.exe]`. Studio validates both `--version` and help contracts (supporting both legacy and `clap 4.6.1` formats) and honestly gates unsupported workflows if an outdated pre-contract CLI is installed. Studio never automatically rebuilds, replaces, or installs the CLI.
- **Template & repository paths:** Configured optionally in Settings or Repositories (`settings.repositories` / `settings.template_path`), with safe sibling-directory auto-discovery and strictly read-only inspection (zero mutations, zero `git fetch`, symlink/junction escape blocked, secret files filtered).
- **Optional GitHub API token:** Read backend-only from `PINORA_GITHUB_TOKEN` or `GITHUB_TOKEN` for higher GitHub API rate limits; never exposed to the WebView, IPC payloads, logs, or diagnostic exports.

---

## Application Storage & Identifier Migration (`com.adeun.pinora_studio` → `com.adeun.pinora-studio`)

- **CLI registries (read-only):** `${PINORA_HOME:-~/.pinora}/projects.json` and `${PINORA_HOME:-~}/esp_rust_projects.json`. Studio never writes to or resets CLI registries.
- **Studio persistence:** `${PINORA_STUDIO_HOME}/studio.json` (when overridden) or Tauri's `app_data_dir()` under `com.adeun.pinora-studio`. Uses schema version `1`, atomic temp-file replacement, `studio.json.bak` previous-good backup, `studio.lock`, and `studio.runner.lock`.
- **Safe automatic legacy migration:** On startup (when `PINORA_STUDIO_HOME` is not set), if a valid legacy `com.adeun.pinora_studio/studio.json` exists and the new `com.adeun.pinora-studio/studio.json` does not, Studio atomically copies the validated store (and valid `.bak`) into `com.adeun.pinora-studio`, writes a `.migrated-from-legacy` fingerprint receipt, and **preserves the original legacy directory untouched**. If both directories contain conflicting valid stores or an active lock is present, Studio refuses to overwrite and surfaces the exact status in **Studio → Storage & Migration (`Ctrl+7`)**.

---

## Known Limitations

- **Hardware workflows excluded:** Physical ESP32 flashing, serial monitor streaming, and live device telemetry remain gated/excluded in Studio `0.1.0`.
- **No automatic self-updater:** Studio inspects GitHub releases and tags on demand and does not auto-download or auto-install updates.
- **Unsigned local installers:** Windows MSI and NSIS packages built locally are unsigned until a code-signing certificate is configured.
- **Host CLI compatibility (`MOD-0007`):** If an older pre-contract `pinora.exe` is installed on `PATH`, modern project creation and composable workflows remain gated until a compatible `pinora` binary (`0.2.0-dev.1+`) is configured in Settings or installed on `PATH`.

---

## Documentation & Audit Records

- Modernization program tracker & final Phase 10 acceptance/release package: [audit/studio-modernization/STATUS.md](audit/studio-modernization/STATUS.md) · [audit/studio-modernization/phases/phase-10-final-integration/README.md](audit/studio-modernization/phases/phase-10-final-integration/README.md)
- Identifier migration specification: [audit/studio-modernization/phases/phase-09-studio-management/IDENTIFIER_MIGRATION.md](audit/studio-modernization/phases/phase-09-studio-management/IDENTIFIER_MIGRATION.md)
- Preserved historical audit records: [audit/README.md](audit/README.md)
