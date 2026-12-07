# Phase 06 — Template Workspace

- **Phase:** 06 — Template Workspace (Stage II: Ecosystem Expansion)
- **Status:** Complete (verified and published on `origin/feature/studio-modernization`)
- **Date:** 2026-12-06
- **Active branch:** `feature/studio-modernization`
- **Previous checkpoint:** `be344349dfd5d6dbea165651865aa51c0d8a2e67` (Phase 05 Repository Intelligence)
- **Phase 06 implementation commits:** `6eee9e1` .. `5b47ba0` (4 milestone commits)
- **Read-only reference repositories verified untouched by our operation:**
  - `C:\Dev\Pinora\Pinora_Templat` (`feature/ui-gpui-migration` @ `f38253e89e8cd561573e46f39d23a5fdb5a7061c`, 7 status lines unchanged)
  - `C:\Dev\Pinora\pinora_cli` (observed advancing externally during Phase 06 from `b143bdd` → `8323368` on `main`; verified zero writes by this agent before/after live verification)

---

## 1. Objectives & Architectural Summary

Phase 06 adds a dedicated, strictly read-only **Template Workspace** (`Ctrl+5`) to Pinora Studio that dynamically inspects the configured or safely discovered local `Pinora_Templat` checkout, reusing Phase 05's `RepositoryManager` and external application launchers without duplicating Git logic, path configuration, or triggering eager GitHub API requests.

### Backend Architecture (`src-tauri/src/`)

| Module | Role | Key Safety & Design Properties |
| --- | --- | --- |
| `src-tauri/src/template_models.rs` | Focused typed DTOs for Template workspace, manifest, components, firmware, protocol, UI variants, configs, commands, relationships, docs, tests, diagnostics | Directly embeds Phase 05 `RepositorySnapshot` rather than duplicating repository models |
| `src-tauri/src/services/template/mod.rs` | `TemplateManager`, fingerprint-validated cache, generation guard, safe path opener | Reuses `RepositoryManager` (`include_remote = false` by default — **0 GitHub calls** on local Template open); invalidates on `save_repository_path("pinora_template", ...)`; `open_template_path` blocks `..`, symlinks/Windows junctions, and sensitive files, and opens parent folder in Explorer for file targets |
| `src-tauri/src/services/template/manifests.rs` | Standards-compliant TOML (`toml` v0.8.2 offline) & JSON manifest parsers | Parses `pinora.toml` (tolerating unknown/extra tables without crashing), `Cargo.toml`, `package.json`, `.cargo/config.toml`, `rust-toolchain.toml`, `tauri.conf.json`, `sdkconfig.defaults`; blocks `.env*`, `*.key`, `*.pem`, `device-keys.json`, `wifi_config.rs`; caps reads at 256 KiB |
| `src-tauri/src/services/template/discovery.rs` | Bounded, dynamic read-only component discovery | Combines `pinora.toml` `[paths]` declarations with top-level manifest evidence; excludes `.git`, `target`, `node_modules`, `dist`, `.embuild`; classifies `declared_and_discovered`, `discovered_additional`, `declared_missing`, and `unknown_component`; supports multi-firmware, Tauri-only, GPUI-only, and multi-UI layouts |
| `src-tauri/src/services/template/commands_diag.rs` | `justfile` recipe/alias parser & compatibility diagnostics (`MOD-0007`) | Longest-first token-boundary path matching (`UI_GPUI` vs `UI`); flags hardware-writing recipes (`flash`, `build-all`, `hw-test`); emits structured `MOD-0007`, version-drift, branch, and symlink-boundary diagnostics |
| `src-tauri/src/commands/template.rs` | 2 thin async `spawn_blocking` Tauri commands | Exposes `inspect_template_workspace(includeRemote?, forceRefresh?)` and `open_template_path(relativePath, editor)` |

### Frontend Architecture (`src/`)

| Module Group | Role | Key Properties |
| --- | --- | --- |
| `src/services/template.ts` | Zod schemas, `templateBridge`, status/category/origin/severity/relationship helpers | Strict runtime IPC validation + clean formatting helpers |
| `src/state/TemplateContext.tsx` | Isolated lazy-loaded state provider | Zero eager startup filesystem/network calls; refreshes lazily on `studio-workspace-changed` (`settings_saved`); reuses `repositoriesBridge.savePath("pinora_template", ...)` |
| `src/pages/template/` (9 files) | Template Workspace views | `TemplatePage`, `TemplateOverview`, `ComponentCard`, `ComponentsTab`, `ComponentDetail`, `ConfigurationTab`, `CommandsTab`, `DocumentationTab`, `TemplateDiagnostics` |
| `src/styles/template.css` | Scoped pure CSS matching Graphite dark & Paper light tokens | Imported via `src/styles/index.css`; verified across `1440×900` dark/light and `800×600` dark |
| `src/app/navigation/routes.ts` & `shell/` | Centralized route integration | Adds `template` route (`Ctrl+5`), breadcrumb, `CommandPalette` entry, and contextual navigation to Pinora Template repository details (`RepositoryDetailHost` auto-loads when jumped directly from Template) |

---

## 2. Live Read-Only Inspection of `C:\Dev\Pinora\Pinora_Templat`

Executed on 2026-12-06 via `cargo test --test template_workspace live_readonly_template_workspace_verification -- --ignored --nocapture` (`include_remote = false`, strictly read-only):

- **Template identity:** `Pinora_Template` v`0.8.0-alpha` (`pinora.toml` schema v1), discovered via sibling path `C:\Dev\Pinora\Pinora_Templat`, active branch `feature/ui-gpui-migration` @ `f38253e` (`7` local working-tree items).
- **Discovered components (6):**
  1. `Firmware_Templates` (`firmware`, declared & found): ESP-IDF Rust v`0.8.0-alpha`, target `xtensa-esp32-espidf`, MCU `esp32`, ESP-IDF `v5.5.3`, toolchain `esp-1.93`, 3 transports (`USB Serial`, `Bluetooth SPP`, `Wi-Fi TCP`), 3 module families (`actuators`: 3, `sensors`: 7, `composite`: 2 including local `hc595`), pinned patches (`esp-idf-sys`, `esp-idf-hal`, `esp-idf-svc`), declares Cargo path dependency on `../protocol` (`auth`).
  2. `protocol` (`pinora-protocol`, `protocol`, discovered): Rust edition 2024 v`0.8.0-alpha`, `auth` feature, honest wire-version reporting (no manifest field; `src/lib.rs` documents Protocol v2), verified Cargo path-dependency consumers (`Firmware_Templates`, `UI`, `UI_GPUI`, `tests/firmware-host`, `tests/hardware-probe`).
  3. `UI` (`Tauri Desktop UI (UI)`, `ui`, declared & found): Tauri 2 + React + Vite + Bun (`ui` v`0.8.0-alpha`), declared in `pinora.toml` `[paths].ui = "UI"`, targeted only by `legacy-ui-*` in `justfile`, depends on `../../protocol` (`auth`).
  4. `UI_GPUI` (`GPUI Desktop Companion (UI_GPUI)`, `ui`, discovered): Native Rust GPUI (`gpui-kit` 0.11.0, crate `pinora-studio` v`0.8.0-alpha`), targeted by default `justfile` UI recipes (`run-ui`, `build-ui`, `check-ui`, `test-ui`), depends on `../protocol` (`auth`). Explicitly distinguished via `product_identity_note` as the Template's ESP32 hardware companion app rather than this standalone Pinora Studio workbench.
  5. `tests/firmware-host` (`pinora-firmware-host-tests`, `tests`): Host-side unit test crate referencing `Firmware_Templates` via `#[path]`.
  6. `tests/hardware-probe` (`pinora-hardware-probe`, `tests`): On-device USB/Bluetooth bench probe (not part of CI).
- **Development commands (39):** Parsed from root `justfile` recipes & aliases, `UI/package.json` scripts, and Cargo manifests; hardware-writing commands (`flash`, `build-all`, `hw-test`) explicitly labeled `writes_hardware: true` and inspect/copy-only.
- **Component relationships (10):** Verified edges explicitly typed as `declared_dependency`, `workspace_config`, `build_orchestration`, or `host_test_target`.
- **Docs & tests inventory:** `40` Markdown doc entries (bounded metadata-only, zero file bodies preloaded) and `6` test/CI workflow entries (including `.github/workflows/ci.yml`).
- **Compatibility diagnostics (`MOD-0007`):**
  1. `warning` (`compatibility`): `UI configuration discrepancy between pinora.toml and justfile (MOD-0007)` (`pinora.toml` declares `paths.ui = "UI"` while `justfile` targets `UI_GPUI/`; revalidated `pinora_cli/src/scaffold.rs` still requires `UI/` and rewrites `paths.ui = "UI"`, even as `pinora_cli` externally added GPUI source-contract docs).
  2. `info` (`compatibility`): `Multiple desktop UI variants present (UI, UI_GPUI)`.
  3. `info` (`structure`): `Package naming overlap in UI_GPUI (pinora-studio)`.

---

## 3. Performance, Bundle & Dependency Measurements

| Metric | Phase 05 Baseline | Phase 06 Result | Delta / Notes |
| --- | --- | --- | --- |
| Live Template initial discovery (local + Git snapshot) | — | **`369 ms`** | `0` GitHub requests (`remote_status: not_loaded`) |
| Live Template cached load (fingerprint hit) | — | **`323 ms`** (`from_cache: true`) | ~46 ms Template scan saved; ~323 ms is live local Git refresh via `RepositoryManager` |
| Live Template forced refresh | — | **`329 ms`** (`from_cache: false`) | `0` GitHub requests |
| Direct Rust dependencies (`src-tauri/Cargo.toml`) | 10 crates | 11 crates | `+1` (`toml = "0.8"`, resolved offline as `v0.8.2`) |
| Frontend npm lockfile (`bun.lock`) | 214 packages | 214 packages | `0` new npm dependencies |
| Production JS bundle (`vite build`) | `419.78 kB` (`125.64 kB` gzip) | `463.30 kB` (`134.22 kB` gzip) | `+43.52 kB` (`+8.58 kB` gzip) |
| Production CSS bundle (`vite build`) | `59.53 kB` (`11.77 kB` gzip) | `63.11 kB` (`12.25 kB` gzip) | `+3.58 kB` (`+0.48 kB` gzip) |

---

## 4. Validation Summary (Phase 06 Final Suite)

| Check | Scope / Category | Result |
| --- | --- | --- |
| `bun install --frozen-lockfile` | Dependency integrity | Pass (`154 installs across 214 packages`, no changes) |
| `bun x tsc --noEmit` | TypeScript strict typecheck | Pass (`0` errors) |
| `bun run test` | Frontend unit & schema tests | Pass (**23 passed, 0 failed**, `109` assertions across `domain`, `state`, `repositories`, `template`) |
| `bun run test:ui` | Mocked-IPC UI smoke & visual screenshots (NOT native Tauri) | Pass (**73 assertions**, `0` page/console errors, idle `list_operations` delta `0`, `0` eager Template inspections; dark/light `1440×900` & `800×600` visually verified) |
| `bun run check:versions` | Version alignment | Pass (`0.1.0` across all 4 manifests) |
| `bun run build` | Production frontend bundle | Pass (`463.30 kB` JS / `63.11 kB` CSS in `2.60s`) |
| `cargo fmt --check` | Rust formatting | Pass (`0` diffs) |
| `cargo test --offline --target-dir test/build/native` | Deterministic Rust unit + integration tests | Pass (**31 passed, 0 failed**, 2 opt-in live tests ignored: 15 unit + 3 `process_runner` + 3 `repository_intelligence` + 7 `stabilization_workflows` + 3 `template_workspace`) |
| `live_readonly_template_workspace_verification` (`--ignored`) | Live read-only local Template inspection | Pass (`Pinora_Templat` & `pinora_cli` confirmed unchanged by our operation) |
| `cargo clippy --offline --all-targets -- -D warnings` | Rust static analysis | Pass (`0` warnings) |
| `cargo build --offline --features custom-protocol` | Embedded native Tauri binary | Pass (built in `16.74s`) |
| Isolated native `pinora_studio.exe` launch | Native desktop startup smoke | Pass (`NATIVE_STARTUP_ALIVE=True`, `RETAINED_LOCKS=0`) |

### Bugs & Visual Catches Resolved During Phase 06

1. **`justfile` UI path substring bug (`commands_diag.rs`):** Initial naive `.contains("UI/")` matched the trailing `UI/` inside `UI_GPUI/Cargo.toml`. Caught immediately by `template_workspace.rs` and fixed with longest-first sorting + token-boundary path matching (`5b47ba0`).
2. **Template tab bar & `800×600` responsive header wrap (`TemplatePage.tsx`, `template.css`):** Visual screenshot inspection caught `.tabs` vs `.workspace-tabs` class mismatch and ungrouped `PageHeader` action buttons squeezing the title at `800×600`. Fixed and re-verified across all screenshots (`5b47ba0`).

---

## 5. Deferred Scope & Phase 07 Handoff

- **Deferred cleanly to subsequent phases:**
  - Full **CLI Management** (`pinora_cli` source vs installed binary inspection, versioned CLI settings/provider contracts observed emerging at `8323368`, and `MOD-0007` CLI compatibility view) → **Phase 07**
  - Expanded **Project Management** → **Phase 08**
  - **Studio Self-Management** & `MOD-0017` (`com.adeun.pinora_studio` identifier migration) → **Phase 09 / 10**
- **Phase 07 note:** Because `pinora_cli` advanced externally during Phase 05–06 (`eb17456` → `bf7dcd2` → `b143bdd` → `8323368`), Phase 07 should start with a targeted read-only inspection of `pinora_cli`'s latest `main` commit (`8323368+`), including its clap CLI parser, versioned settings/template-source profiles, and GPUI migration provider contract.
