# Pinora Studio

A local-first desktop workbench for Pinora projects, built with Tauri 2, Rust, React 19, TypeScript, Vite, and Bun.

Studio `0.1.0` is versioned independently from the Pinora CLI and generated Pinora applications (`package.json` is the single version authority verified against `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, and `src-tauri/Cargo.lock`).

---

## Prerequisites

- **Bun** (JavaScript/TypeScript runtime, package manager, and test runner)
- **Rust & Cargo** (stable toolchain with `rustfmt` and `clippy`)
- **Platform desktop prerequisites:** Windows WebView2 Runtime + MSVC build tools (or equivalent Tauri 2 prerequisites on macOS/Linux)
- **Chromium-family browser** (Microsoft Edge, Google Chrome, or Chromium — auto-detected by `bun run test:ui`, or configured via `PLAYWRIGHT_EXECUTABLE_PATH`)

## Setup & Development

```powershell
bun install --frozen-lockfile
bun run tauri dev
```

Running the frontend alone (`bun run dev`) renders a browser preview without Tauri IPC and cannot inspect local projects, open native dialogs, or run CLI workflows.

## Build & Local Packaging

```powershell
# Frontend production bundle
bun run build

# Native Rust binary (embedded frontend)
cargo build --manifest-path src-tauri/Cargo.toml --features custom-protocol

# Optimized local release build and Windows installers (MSI / NSIS)
# Use CARGO_TARGET_DIR to keep build artifacts out of src-tauri/target if preferred.
bun run tauri build
```

## Testing & Verification

Studio separates verification into distinct, clearly labeled test layers:

| Layer | Command | Scope |
| --- | --- | --- |
| TypeScript & domain/state unit tests | `bun x tsc --noEmit` and `bun run test` | Schema parity, structured IPC error parsing, event-driven operation sync, Settings draft/conflict reconciliation, Create dialog reset lifecycle, capability checks, route breadcrumbs |
| Mocked-IPC UI smoke & layout suite | `bun run test:ui` | Portable Playwright (`playwright-core`) suite that starts a temporary Vite server, injects a synthetic Tauri IPC shim, verifies 46 UI/accessibility/responsive/idle-polling assertions across `1440×900`, `1280×800`, and `800×600` (dark & light themes), and writes screenshots to `STUDIO_SMOKE_OUT` (default: OS temp dir). **Not native Tauri integration.** |
| Version parity check | `bun run check:versions` | Confirms `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, and `src-tauri/Cargo.lock` agree |
| Rust unit & isolated integration tests | `cargo test --manifest-path src-tauri/Cargo.toml` | Store caching & rapid same-length invalidation, atomic backups, discovery edge cases, `forget_catalog`, external path normalization, host toolchain diagnostics, and supervised `--studio-worker` Win32 Job Object process tests (`CARGO_BIN_EXE_pinora_studio`) |
| Rust formatting & lint | `cargo fmt --manifest-path src-tauri/Cargo.toml --check` and `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | Zero-warning formatting and static analysis |
| Combined isolated verification script | `powershell -File test/verify.ps1` | Runs frontend tests, version check, frontend build, embedded native build, Rust tests, and Clippy into a temp output folder (`STUDIO_VERIFY_OUT`) |

### Running Studio Against an Isolated Environment

To launch or test the desktop application without touching your real project registry or Studio store, set:

- `PINORA_HOME` — directory containing an isolated `esp_rust_projects.json`
- `PINORA_STUDIO_HOME` — directory for Studio's isolated `studio.json`, `.bak`, and `.lock` files
- `WEBVIEW2_USER_DATA_FOLDER` — isolated WebView2 profile directory (Windows)

Remove the temporary directories after testing; generated artifacts never belong in Git commits.

---

## Architecture Overview

### Frontend (`src/`)

- `src/app/` — Root composition (`App.tsx`), centralized route registry & keyboard shortcuts (`navigation/`), and layout chrome (`shell/`: `AppShell`, `Sidebar`, `Topbar`, `CommandPalette`).
- `src/state/` — Event-driven React contexts (`WorkspaceContext`, `OperationsContext`, `RunnerStatusContext`, `StudioProviders`) and pure testable reconciliation helpers (`syncHelpers.ts`). Uses typed backend events (`studio-operation-updated`, `studio-workspace-changed`), active-only 2.5s reconciliation (zero idle polling), and debounced window-focus `workspace_fingerprint` checks.
- `src/services/` — Typed Tauri IPC bridge (`bridge.ts`), Zod schemas & `StudioCommandError` (`schemas.ts`), and version export (`version.ts`).
- `src/pages/` — Feature views (`projects/` portfolio, creation dialog, and 4-tab `workspace/`, `activity/` log viewer & bottom dock, `settings/` preferences & diagnostics).
- `src/components/common/` — Shared reusable UI primitives (`StatusBadge`, `ErrorBox`, `CopyPath`, `RunProgress`, `StudioDialog`, `PageHeader`, `EmptyState`, `CountPill`, `StatTile`).
- `src/theme/` & `src/styles/` — Light/dark/system theme synchronization and 12 modular pure-CSS stylesheets (`tokens.css` through `responsive.css`).

### Backend (`src-tauri/src/`)

- `main.rs` & `lib.rs` — `--studio-worker` pre-Tauri dispatch, `Backend` state initialization, close guard during active operations, and command registration.
- `commands/` — Thin Tauri command handlers (`workspace.rs`, `operations.rs`, `tools.rs`) running blocking I/O asynchronously via `spawn_blocking`.
- `services/` — Concrete domain services (`registry.rs`, `discovery.rs`, `workspace.rs`, `jobs.rs`, `process_tree.rs`, `tools.rs`).
- `store.rs`, `config.rs`, `error.rs`, `models.rs` — Schema-v1 atomic persistence with `FileStamp` read caching, platform path normalization (stripping Windows `\\?\` prefixes before external app launch), structured `StudioError`, and shared DTOs/event payloads.

---

## Current Capabilities & Boundaries

- **Portfolio & discovery:** Search by name, path, collection, or tag; filter by type/status; switch grid/list views; favorite projects; navigate with `Ctrl+K`, `Ctrl+1..3`, and `Ctrl+,`.
- **Project creation (`New project`):** Scaffolds source only using a configured remote branch/tag or local template directory. Creation never implicitly launches dev or flashes hardware.
- **Studio catalog (`Open project` / `Remove from Studio catalog`):** Associates existing directories with Studio's local catalog without modifying the CLI registry. Eligible Studio-only entries can be removed with explicit two-step confirmation without deleting files on disk.
- **Project workspace:** Inspects Firmware / Shared protocol / Desktop app manifests, source-family files, UUID & template provenance, and local Studio notes/collections/tags/tasks. Launches native File Explorer or VS Code with normalized paths.
- **Supervised workflows & Activity:** Runs allowlisted `build`, `check`, `test`, and `dev` workflows through the Pinora CLI, serialized across instances, draining stdout/stderr into a bounded session log tail (400 lines/run, 50 persisted summaries) with log export and Windows Job Object tree cancellation (`Stop process tree`).
- **Explicit exclusions:** Hardware flashing, live device telemetry, user accounts, cloud sync, and package publishing are not implemented in Studio `0.1.0`.

## CLI Discovery & Known Compatibility Limitations

Studio discovers the Pinora CLI in order:

1. Configured executable path in **Settings & tools** (`settings.cli_path`)
2. `PINORA_CLI_PATH` environment variable
3. `pinora` on `PATH`
4. Default Cargo bin location (`~/.cargo/bin/pinora[.exe]`)

Studio validates both `--version` and required `help` contract tokens (`--template`, `--ref`, `pinora check`, `pinora test`, `pinora dev`). If an older `pinora` binary is found on `PATH`, Studio reports it as incompatible with actionable diagnostics and blocks incompatible workflows until a compatible CLI executable is configured. Studio never rebuilds, replaces, or installs the CLI automatically.

## Data Ownership & Recovery

- **CLI registry (read-only):** `${PINORA_HOME}/esp_rust_projects.json` (or `${HOME}/esp_rust_projects.json`). Studio never writes to or resets this file.
- **Studio store:** `${PINORA_STUDIO_HOME}/studio.json` (or Tauri `app_data_dir()` under `com.adeun.pinora_studio`). Schema version `1`, saved via atomic replacement with `studio.json.bak` previous-good backup, `studio.lock` save lock, and `studio.runner.lock` active-job lease.
- Corrupt or unknown-schema store files fail closed and are preserved untouched; close Studio and verify no worker process remains before inspecting `.bak` or `.lock` files.

## Modernization & Audit Documentation

- Modernization program tracker & phase reports: [audit/studio-modernization/STATUS.md](audit/studio-modernization/STATUS.md)
- Preserved historical audit records: [audit/README.md](audit/README.md)
