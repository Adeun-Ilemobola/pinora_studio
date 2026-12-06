# Phase 02 — Rust Backend Modernization

- **Phase ID:** Phase 02 (`phase-02-backend-modernization`)
- **Date:** 2026-12-06
- **Branch:** `feature/studio-modernization` (tracking `origin/feature/studio-modernization`)
- **Status:** Complete (`469bda414a7390a10428aa1001f8ac943a20860d`; backend implementation & tests at `22eee65d74ac61c72f9b1bd578a14b88704f87f2`)
- **Application version:** `0.1.0` (unchanged)

## 1. Objectives and Scope

1. Create and publish `feature/studio-modernization` from the Phase 01 checkpoint (`b172b39`) while leaving `main` untouched.
2. Separate thin Tauri command handlers (`src-tauri/src/commands/`) from concrete application services (`src-tauri/src/services/`), centralized configuration (`config.rs`), and structured errors (`error.rs`).
3. Replace opaque `Result<T, String>` errors with serializable `StudioError` (`code`, `message`, optional `detail`) and coordinate minimal frontend `bridge.ts` unwrapping.
4. Resolve high-priority backend defects: Windows verbatim `\\?\` path launch bug (`MOD-0010`), hardcoded personal CLI fallback path (`MOD-0002` backend), blocking synchronous Tauri commands (`MOD-0013`), cross-platform case sensitivity (`MOD-0014`), repeated persistence disk reads (`MOD-0006` backend), and User-Agent sniffing (`MOD-0011` backend).
5. Establish typed backend operation and workspace events (`"studio-operation-updated"`, `"studio-workspace-changed"`) while keeping backward-compatible `"studio-operation"` and existing frontend polling intact until Phase 03.
6. Preserve atomic `studio.json` persistence (`.bak`, `studio.lock`, fail-closed schema validation) and Win32 Job Object process-tree supervision (`--studio-worker`, `RunnerLease`, bounded streams, exit-beats-Finished).
7. Remove verified unused Rust dependency `tauri-plugin-opener`.
8. Move worker process integration tests into a portable `src-tauri/tests/process_runner.rs` using `CARGO_BIN_EXE_pinora_studio` and expand backend + IPC contract regression tests.

## 2. Backend Architecture Before vs After

### Before (Phase 01 Baseline, `ebcfdb5`)
- Flat 8-file `src-tauri/src/` (`main.rs`, `lib.rs` 275L with inline handlers & export formatting, `models.rs`, `store.rs`, `discovery.rs`, `jobs.rs`, `process_tree.rs`, `tools.rs`, plus `tests.rs` 501L).
- All 11 commands returned opaque `Result<T, String>`; 8 ran blocking filesystem I/O synchronously on the main Tauri thread.
- `Store::read()` performed full `fs::read("studio.json")` + JSON parse + full validation on every call (including every 850ms `list_operations` poll).
- `tools.rs:48` hardcoded `C:/Dev/Pinora/pinora_cli/target/debug/pinora.exe`; `open_location` passed raw `\\?\` canonical paths to `Code.exe` and `explorer.exe`.
- `Cargo.toml` included unused `tauri-plugin-opener`.
- `tests.rs` hardcoded `../test/build/native/debug/pinora_studio.exe` and leaked `test/runs/native-*` temp directories.

### After (Phase 02 Complete, `22eee65`)
- **Thin bootstrap & state (`lib.rs`, 80L):** Wires `Backend { store, jobs, capabilities }`, single `tauri_plugin_log`, close/exit guard during active jobs, and 13 registered Tauri commands.
- **Structured errors (`error.rs`, 118L):** `ErrorCode` (14 categories) + serializable `StudioError` (`{ code, message, detail? }`) implementing `Display` and `std::error::Error`.
- **Centralized config & path utilities (`config.rs`, 86L):** `RuntimeCapabilities`, `registry_path()`, `display_path()`, `normalize_external_path()`, platform `location_key()`, and `validate_project_name()`.
- **Cached atomic store (`store.rs`, 277L):** Preserves `.bak`, `studio.lock`, atomic temp+sync+rename, and fail-closed schema validation while caching reads behind `FileStamp` `(modified_secs, modified_nanos, len)` and exposing `disk_read_count()` & `stamp()`.
- **Thin command handlers (`commands/{workspace,operations,tools}.rs`):** All blocking I/O isolated inside `tauri::async_runtime::spawn_blocking` (zero locks held across `.await`); emits `"studio-workspace-changed"` & `"studio-operation-updated"`.
- **Focused services (`services/{registry,discovery,workspace,jobs,process_tree,tools}.rs`):**
  - `registry.rs` — Read-only CLI `esp_rust_projects.json` reader & ancestor lookup.
  - `discovery.rs` — `.pinora/project_config.json`, provenance, parts, justfile, and source-family inspection.
  - `workspace.rs` — Settings/metadata/catalog mutations, location resolution, and lightweight `workspace_fingerprint`.
  - `jobs.rs` + `process_tree.rs` — Preserved Win32 Job Object supervision, `RunnerLease`, `VecDeque` bounded log ring, bounded 10s post-exit teardown settle cap, typed event emission, and `Jobs::with_worker_path(...)`.
  - `tools.rs` — Portable CLI discovery (`settings` → `PINORA_CLI_PATH` → `PATH` → `$HOME/.cargo/bin`), separate discovery vs `--version`/`help` compatibility evaluation (detecting outdated legacy Pinora CLI builds), normalized non-verbatim Windows external paths for VS Code & File Explorer.
- **Portable test suite:** 15 fast unit/contract tests in `src-tauri/src/tests.rs` + 3 portable Windows worker integration tests in `src-tauri/tests/process_runner.rs` using `env!("CARGO_BIN_EXE_pinora_studio")` with `std::env::temp_dir()` + automatic `Drop` cleanup.

### Integration Boundaries Prepared for Phases 05–09 (No Speculative Stubs Created)
- Future `services/git.rs`, `services/github.rs`, `services/template.rs`, `services/cli_manager.rs`, and `services/studio_info.rs` will plug directly into `src-tauri/src/services/` with thin async handlers in `src-tauri/src/commands/`, reusing `StudioError`, `config.rs`, `store.rs`, and `Backend` without altering existing commands.

## 3. Files Created, Modified, Moved, or Removed

- **Created:**
  - `src-tauri/src/error.rs`
  - `src-tauri/src/config.rs`
  - `src-tauri/src/commands/{mod,workspace,operations,tools}.rs`
  - `src-tauri/src/services/{mod,registry,discovery,workspace,jobs,process_tree,tools}.rs`
  - `src-tauri/tests/process_runner.rs`
- **Moved / Removed:**
  - Replaced root `src-tauri/src/{discovery,jobs,process_tree,tools}.rs` with modular `src-tauri/src/services/*` equivalents.
- **Modified:**
  - `src-tauri/src/{lib,main,models,store,tests}.rs`
  - `src-tauri/{Cargo.toml,Cargo.lock}` (removed `tauri-plugin-opener`, -468 lines in `Cargo.lock`)
  - `src/lib/{bridge,workspace,use-workspace}.ts` (structured error unwrapping, new contract schemas, typed event listener while retaining existing polling until Phase 03)
  - `test/domain.test.ts` (added IPC contract & `parseBridgeError` tests)
  - `test/verify.ps1` (removed `--lib` filter so `verify.ps1` executes both unit and integration tests)

## 4. Resolved vs Remaining Findings

- **Fully resolved in Phase 02:** `MOD-0005` (backend errors & service modularity), `MOD-0010` (Windows `\\?\` path normalization), `MOD-0013` (blocking synchronous Tauri commands), `MOD-0014` (cross-platform root comparison).
- **Partially resolved (backend complete; frontend/docs deferred to Phases 03–04):** `MOD-0002` (backend hardcoded CLI path removed; `test/ui-smoke.cjs` & `README.md` remain), `MOD-0003` (`tauri-plugin-opener` removed; frontend unused files/packages remain for Phase 03), `MOD-0006` (`Store` caching, `workspace_fingerprint`, and typed events implemented; frontend 850ms `setInterval` removal deferred to Phase 03), `MOD-0011` (`runtime_capabilities` implemented; `Activity.tsx` UA switch deferred to Phase 03).
- **Unchanged / Scheduled for later phases:** `MOD-0004`, `MOD-0007` (legacy CLI detection improved; GPUI/template/CLI pages in Phases 06–08), `MOD-0008`, `MOD-0009`, `MOD-0012`.

## 5. Performance Evidence

- **Persistence read caching (`store_caches_reads_invalidates_on_external_change_and_fails_closed_on_corruption`):**
  - 10 consecutive `Store::read()` calls perform **1** disk read (`disk_read_count() == 1`, 90% reduction; scales to 0 disk reads across idle polls).
  - 10 consecutive `Store::read()` calls after `Store::update()` perform **0** additional disk reads.
  - External disk modification invalidates the `FileStamp` cache immediately (+1 disk read) and external JSON corruption fails closed with `ErrorCode::StoreCorrupt`.
- **Main-thread responsiveness (`MOD-0013`):** 8 previously synchronous I/O commands + pre-reads in `tool_diagnostics`/`export_operation` moved onto `tauri::async_runtime::spawn_blocking`.
- **Dependency footprint:** Removing `tauri-plugin-opener` eliminated **468 lines** from `src-tauri/Cargo.lock` and associated transitive crates/features (`open`).

## 6. Verification Commands & Actual Results

All checks executed on 2026-12-06 on `feature/studio-modernization` (`22eee65`):

| # | Command | Actual Outcome | Details |
| --- | --- | --- | --- |
| 1 | `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | **Pass** (exit 0) | 0 formatting diffs |
| 2 | `cargo test --offline --manifest-path src-tauri/Cargo.toml --target-dir test/build/native` | **Pass** (exit 0) | **15 unit tests** (0.08s) + **3 integration tests** in `tests/process_runner.rs` (0.80s) = **18 passed, 0 failed** |
| 3 | `cargo clippy --offline --manifest-path src-tauri/Cargo.toml --target-dir test/build/native --all-targets -- -D warnings` | **Pass** (exit 0) | 0 warnings across lib, bin, unit tests, and integration tests |
| 4 | `bun x tsc --noEmit` | **Pass** (exit 0) | 0 TypeScript errors |
| 5 | `bun test test/domain.test.ts` | **Pass** (exit 0) | **7 passed, 0 failed** (32 `expect()` calls) |
| 6 | `bun run check:versions` | **Pass** (exit 0) | `0.1.0` aligned across `package.json`, `tauri.conf.json`, `Cargo.toml`, `Cargo.lock` |
| 7 | `bun run build -- --outDir <scratch> --emptyOutDir` | **Pass** (exit 0) | 1,952 modules; JS `365.16 kB` (gzip `111.92 kB`), CSS `53.67 kB`; 2.23s |
| 8 | `cargo build --offline --manifest-path src-tauri/Cargo.toml --target-dir test/build/native --features custom-protocol` | **Pass** (exit 0) | Embedded native build succeeded in 20.14s, 0 warnings |
| 9 | Isolated native startup verification (`PINORA_HOME`/`PINORA_STUDIO_HOME`/`WEBVIEW2_USER_DATA_FOLDER` in scratch) | **Pass (process boot)** | `pinora_studio.exe` started cleanly, stayed alive 2.5s without crash, exited with `0` retained `.lock` files and zero writes to real user data |

### Verification Boundaries Recorded Honestly
- Live interactive GUI clicking, live File Explorer/VS Code window spawning (`open_location`), real CLI project creation/build/check/test/dev execution, and full `tauri build` installer bundling were not executed in Phase 02 (scheduled for Phase 04 stabilization & Phase 10 final integration).
- Non-Windows runtime behavior (`macos`/`linux`) was checked statically and via compilation guards, not executed on macOS/Linux hosts.

## 7. Recommended Phase 03 Scope

Proceed to **Phase 03 — Frontend Modernization** on `feature/studio-modernization`:
1. Reorganize `src/` into `src/{app,pages,components,services,state,theme,styles}` following [BACKEND_AND_FRONTEND_PLANS.md](../phase-01-architecture-assessment/BACKEND_AND_FRONTEND_PLANS.md) Part B.
2. Eliminate minified-style single-line JSX across all Studio components and decompose `ProjectWorkspace.tsx` and the 3,524-line `App.css` into modular pure CSS sheets preserving the current visual palette.
3. Complete the frontend half of `MOD-0006` (remove unconditional 850ms polling in favor of `"studio-operation-updated"`, `"studio-workspace-changed"`, active-only reconciliation, and debounced focus `workspace_fingerprint` checks).
4. Fix `CreateProject` stale `runId` (`MOD-0012`), `Settings` stale `draft` sync (`MOD-0008`), and switch `Activity` to `bridge.capabilities()` (`MOD-0011`).
5. Remove the 15 verified unused `src/components/ui/*` files, legacy starter assets, `components.json`, `@tailwindcss/vite` plugin, and 17 unused npm packages (`MOD-0003`).
