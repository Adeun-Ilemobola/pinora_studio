# Phase 01 — Ecosystem Compatibility Assessment & Testing Strategy

Date: 2026-12-06  
Reference repositories inspected read-only:
- `C:\Dev\Pinora\Pinora_Templat` (`feature/ui-gpui-migration` @ `f38253e`, `origin/main` @ `b4911ce`)
- `C:\Dev\Pinora\pinora_cli` (`main` @ `eb17456` + uncommitted local refactor)

---

## Part A — Ecosystem Compatibility Assessment (Studio ↔ CLI ↔ Template)

### 1. Product & Executable Naming Collision (Critical Clarity Requirement)

There are **two distinct desktop applications** in the Pinora ecosystem that currently share the name "Pinora Studio":

| Attribute | **Pinora Studio (This Repository)** | **Template GPUI Hardware App (`Pinora_Templat/UI_GPUI`)** |
| --- | --- | --- |
| Repository | `Adeun-Ilemobola/pinora_studio` | `Adeun-Ilemobola/Pinora_Templat` (`feature/ui-gpui-migration`) |
| Role | Centralized **project manager, repository intelligence, CLI & template workbench** | Per-project **ESP32 hardware companion app** (Serial/Bluetooth/Wi-Fi transports, module controls, 2D/3D LiDAR) |
| Stack | Tauri 2 + Rust + React 19 + TypeScript | Native Rust + `gpui-kit` 0.11.0 + `pinora-protocol` v2 |
| Cargo package / binary | `pinora_studio` / `pinora_studio.exe` | `pinora-studio` / `pinora-studio.exe` |
| Window title / Product name | `"Pinora Studio"` | `"Pinora Studio"` |
| App data directory | Tauri `app_data_dir()` (`com.adeun.pinora_studio/studio.json`) | `%APPDATA%\PinoraStudio\settings.json` |
| Version | `0.1.0` | `0.8.0-alpha` (aligned with `pinora.toml`) |

- **Impact:** No on-disk config collision today (different app data directories), **but** high human/UI confusion when inspecting `Pinora_Templat` inside Studio or comparing binaries in Task Manager / PATH.
- **Studio-side handling (Phases 06 & 09):** Explicitly label `UI_GPUI/` in the Template Workspace as *"GPUI Hardware Companion App (`pinora-studio`, v0.8.0-alpha)"* and clearly distinguish Studio's own self-management view (*"Pinora Studio Workbench (`pinora_studio`, v0.1.0)"*).
- **Future Template recommendation (out of scope — read-only):** Consider distinguishing the template companion app's display title or package description when merging `feature/ui-gpui-migration` if both apps run side by side.

### 2. CLI Binary & Contract Incompatibilities

| Area | Verified Implementation Reality | Studio-Side Handling (Phases 02 & 07) | Future CLI Work (Read-Only / Out of Scope) |
| --- | --- | --- | --- |
| **Installed `PATH` CLI (`C:\Users\Owner\.cargo\bin\pinora.exe`)** | Older legacy build: fails `--version` (`Unknown command '--version'. Run 'esp help' to see them all.`), lacks `check`, `test`, `dev`, `--template`, `--ref` | Detect legacy CLI cleanly via help-token + `--version` diagnostics; display actionable explanation on CLI & Settings pages without crashing | Maintainer rebuilds/reinstalls updated `pinora_cli` when ready |
| **Missing local compiled CLI (`pinora_cli/target/debug/pinora.exe`)** | Does not exist on disk; previously hardcoded in `src-tauri/src/tools.rs:48` and `README.md:18` | Remove hardcoded fallback path in Phase 02; allow configuring CLI executable path AND local CLI source repo path separately in Phase 07 | Commit & build refactored `pinora_cli` working tree separately |
| **CLI executable discovery** | Currently checks `settings.cli_path` → `PATH` (`pinora.exe`) → hardcoded personal path | Phase 02/07: check configured path → `PATH` → optional user-configured CLI repo `target/{release,debug}/pinora[.exe]`, clearly surfacing which source was resolved and whether its help contract passes | — |
| **CLI scaffolding vs GPUI (`pinora_cli/src/scaffold.rs`)** | `REQUIRED` (L8-34) and `selected()` (L85-136) **only** recognize and copy Tauri `UI/` (`UI/package.json`, `UI/bun.lock`, `UI/src-tauri/*`). `UI_GPUI/` and `scripts/` are completely ignored/unsupported by current CLI scaffolding | Studio Phase 06 & 07 must explicitly diagnose this gap (*"Current CLI scaffolds Tauri `UI/` only; GPUI branch `UI_GPUI/` is not yet supported by `pinora create`"*). Do not work around by duplicating CLI scaffolding in Studio | Future CLI upgrade: add UI-variant selection (`--ui tauri\|gpui`) and update `REQUIRED`/`selected` + `pinora.toml` handling |

### 3. Project Metadata & Registry Contract Comparison

| File | Owner | Verified Schema & Path Semantics | Current Studio Status & Modernization Plan |
| --- | --- | --- | --- |
| `esp_rust_projects.json` | `pinora_cli` (`src/project_config_database.rs:9-15`, `commands/create.rs:137-141`) | Located at `${PINORA_HOME:-$HOME}/esp_rust_projects.json`. Stores JSON array of `ProjectConfig` where **`firmware_path` and `ui_path` are operational absolute paths** (`root.join("Firmware")`, `root.join("UI")`). Locked via `esp_rust_projects.json.lock` during `create` | Studio reads read-only and walks ancestors for `.pinora/project_config.json`. Keep strictly read-only; expose registry health & diagnostics on Phase 07 CLI page and Phase 08 Projects view |
| `.pinora/project_config.json` | `pinora_cli` (`src/project_config.rs:8`) | Per-project canonical identity: `project_name`, `id` (UUID v4), **relative** `firmware_path` (`"Firmware"`), **relative** `ui_path` (`"UI"`), informational `build_command`/`flash_command`, `install_components` | Inspected by Studio `discovery.rs`. Retain as authoritative project identity; combine with `pinora.toml` in Phase 08 |
| `.pinora/template.json` | `pinora_cli` (`src/commands/create.rs:106-111`) | Provenance: `source`, `revision` (`string \| null`), `cli_version`, `files` | Already read by Studio; display cleanly alongside Template repo state in Phases 06 & 08 |
| `pinora.toml` | `Pinora_Templat` & `pinora_cli` (`scaffold.rs:245-255`) | `schema_version = 1`, `[project] name, version`, `[paths] firmware, ui, config`. **Note:** On `feature/ui-gpui-migration`, `pinora.toml` still declares `ui = "UI"` even though `justfile` defaults to `UI_GPUI`! | **Currently unread by Studio.** Add safe read-only `pinora.toml` parsing in Phases 06 & 08, treating `pinora.toml` as declared metadata while dynamically inspecting actual directories on disk |

### 4. Template Branch Divergence & Hardcoded Module Discovery

| Divergence | `Pinora_Templat` (`origin/main`) | `Pinora_Templat` (`feature/ui-gpui-migration`) | Current Studio Assumption (`discovery.rs`) | Studio Modernization Fix |
| --- | --- | --- | --- | --- |
| **UI directories** | `UI/` only (Tauri + React + Bun, `package.json`) | Both `UI/` (legacy Tauri) AND top-level **`UI_GPUI/`** (Rust GPUI, `Cargo.toml`) | `discovery.rs:135` checks `path.join("package.json").is_file()` only; labels UI as `"Tauri / React"` (`ProjectWorkspace.tsx:104`) | Phase 06 & 08: dynamically detect UI variants (`package.json` → Tauri/React, `Cargo.toml` with `gpui-kit` → Rust GPUI, or both) instead of hardcoding `package.json` |
| **`justfile` recipes** | `dev`/`ui`/`build-ui`/`check-ui` target `UI/` (Bun/Tauri); `test` runs host tests | `dev`/`run-ui`/`build-ui`/`check-ui`/`test-ui` target `UI_GPUI/`; Tauri recipes moved to `legacy-ui-*`; `alias dev := run-ui`, `alias test := test-all`; adds `scripts/pinora-esp32.ps1` | `discovery.rs:145-156` checks line prefixes `build-firmware:`, `check-all:`, `test:`, `dev:` — **misses `alias dev := run-ui` and `alias test := test-all`!** | Phase 06 & 08: parse both recipe definitions AND `alias <name> :=` lines in `justfile` |
| **Firmware modules** | 10 core modules | Adds `sensors/nec.rs`, `composite/hc595.rs` (uncommitted), helper splits (`led_mapping.rs`, `servo_position.rs`, `stepper_motion.rs`, `lidar_scan.rs`, `rfid_record.rs`) | `discovery.rs:159-174` hardcodes a static 10-entry `FAMILIES` array + hardcoded Tauri UI paths (`src/lib/Modules/<name>/index.ts`) | Phase 06 & 08: dynamically scan `src/modules/{actuators,sensors,composite}` in firmware and `UI/src/lib/Modules/` + `UI_GPUI/src/modules/` where present, falling back to `ProjectConfig.install_components` metadata |
| **Generated project vs Template repo** | Template has `Firmware_Templates/` + `.espConfig/` + no `.pinora/project_config.json` | Same + `UI_GPUI/` + `scripts/` | Studio currently treats `Pinora_Templat` opened via Import as a generic `"folder"` | Phase 06 & 08: explicitly classify Template repository (`pinora.toml` + `Firmware_Templates/`) separately from generated projects (`.pinora/project_config.json` + `Firmware/`) |

---

## Part B — Testing and Validation Strategy

### 1. Current Infrastructure Audit

| Layer | Existing Asset | Status | Gaps / Deficiencies |
| --- | --- | --- | --- |
| Rust unit tests | `src-tauri/src/tests.rs` (8 unit tests) | Passing | Bundled in one 501-line file with process integration tests |
| Rust process integration tests | `src-tauri/src/tests.rs:370-501` (3 Windows worker tests) | Passing | Hardcodes `../test/build/native/debug/pinora_studio.exe` (`tests.rs:313-314`); fails on plain `cargo test` without manual pre-build |
| TypeScript domain tests | `test/domain.test.ts` (5 tests, 20 assertions) | Passing | Only covers `nameError`, `ProgressSchema`, `progressValue`, `isActive`; zero tests for error parsing, filtering/sorting, state sync, or new services |
| Version parity check | `test/check-versions.cjs` | Passing | Good lightweight gate; extend in Phase 09 if build metadata / version rules expand |
| Full verification script | `test/verify.ps1` | Working | Runs offline Cargo + Bun checks into `test/runs/verify-*`; ensure cleanup guidance stays clear |
| UI smoke / layout suite | `test/ui-smoke.cjs` | **Broken / Non-portable** | Hardcodes `C:/Users/Owner/.cache/codex-runtimes/.../playwright/package.json` (L2), `C:/Program Files/Google/Chrome/Application/chrome.exe` (L40), and `test/runs/2026-11-05-ui` (L4); Playwright not installed |
| Frontend linter | None | Missing | No lint script in `package.json`; rely on strict `tsc --noEmit` (`strict`, `noUnusedLocals`, `noUnusedParameters`) and optionally evaluate a single lightweight linter only if justified |

### 2. Practical Testing Strategy for Phases 02–10

1. **Rust Unit Tests (co-located per service module, Phase 02+):**
   - Keep fast pure-logic & temp-dir tests directly inside each Rust service (`store.rs`, `registry.rs`, `discovery.rs`, `config.rs`, `jobs.rs`, and later `git.rs`, `github.rs`, `template.rs`, `cli_manager.rs`, `studio_info.rs`).
   - Test path validation & containment (rejecting `..` traversal, stripping `\\?\` on Windows, platform case-sensitivity).
   - Test `Store` caching invalidation (external file modification, backup preservation, unknown schema fail-closed).
   - Test offline/rate-limit/malformed-response handling for GitHub API & missing-repo/detached-HEAD/dirty-tree states for Git (Phase 05).
2. **Rust Integration Tests (`src-tauri/tests/`, Phase 02+):**
   - Move the 3 worker/Job-Object supervision tests into `src-tauri/tests/process_runner.rs` using Cargo's built-in `env!("CARGO_BIN_EXE_pinora_studio")` — automatically builds the worker binary on `cargo test` with zero hardcoded target-dir paths!
   - Add IPC JSON contract snapshot tests serializing Rust models (`Workspace`, `Operation`, `Diagnostics`, `StudioError`, future `RepoSummary`/`TemplateOverview`/`CliDiagnostics`) to verify exact wire keys.
3. **TypeScript Domain & IPC Contract Tests (`test/*.test.ts` via `bun test`, Phase 03+):**
   - Expand `bun test` suites (zero extra framework needed — Bun's built-in test runner is already fast and working!) to cover:
     - All Zod schemas against golden Rust-serialized payloads (catching Rust ↔ TS contract drift automatically).
     - Structured `StudioError` parsing (`formatBridgeError`).
     - Route metadata, portfolio filtering/sorting, settings dirty-sync, and `CreateProject` reset logic.
     - Offline/stale/unavailable repository state rendering helpers (Phase 05+).
4. **Portable UI Smoke, Navigation & Accessibility Tests (`test/ui-smoke.cjs`, Phase 04 & 10):**
   - **Eliminating hardcoded paths:**
     - Resolve Playwright cleanly from local `node_modules` (optional devDependency `playwright-core` if approved in Phase 04, or `PLAYWRIGHT_PACKAGE` env override with clear diagnostic skip message if absent — **never** fall back to `C:/Users/Owner/.cache/codex-runtimes/...`).
     - Replace hardcoded `C:/Program Files/Google/Chrome/...` with Playwright `channel: "msedge"` (always present on Windows 10/11 alongside WebView2!) → fallback `channel: "chrome"` → fallback `process.env.PLAYWRIGHT_EXECUTABLE_PATH`.
     - Replace hardcoded `test/runs/2026-11-05-ui` with `process.env.STUDIO_UI_TEST_DIR || path.resolve('test/runs/ui-smoke')`.
   - Cover all routes, keyboard navigation (`Ctrl+K`, `Ctrl+1..N`, `Escape`, focus visibility), reduced-motion, light/dark themes, responsive widths (`1440x900`, `1280x800`, `800x600`), empty/corrupt/offline/error states, and clearly badge synthetic-IPC runs vs native Tauri verification.
5. **Real Native Desktop Verification (Phase 04 & Phase 10):**
   - Launch actual built Tauri binary against isolated `PINORA_HOME` and `PINORA_STUDIO_HOME` directories.
   - Verify startup, project discovery, opening VS Code / File Explorer (confirming `MOD-0010` `\\?\` fix live!), settings persistence, create dialog reopening (`MOD-0012`), error banners, and zero idle disk/IPC polling.
   - Never flash hardware or mutate the user's real `esp_rust_projects.json` during automated checks.
