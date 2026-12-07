# Phase 07 — CLI Management

- **Phase:** 07 — CLI Management (Stage II: Ecosystem Expansion)
- **Status:** Complete (verified and published on `origin/feature/studio-modernization`)
- **Date:** 2026-12-06
- **Active branch:** `feature/studio-modernization`
- **Previous checkpoint:** `7d5e33be1e35ecc98ade730804250f202f4b12ad` (Phase 06 Template Workspace)
- **Phase 07 implementation commits:** `cea2730` .. `dec13b2` (4 milestone commits)
- **Read-only reference repositories verified untouched by our operation:**
  - `C:\Dev\Pinora\Pinora_Templat` (`feature/ui-gpui-migration` @ `f38253e89e8cd561573e46f39d23a5fdb5a7061c`, 7 status lines unchanged)
  - `C:\Dev\Pinora\pinora_cli` (`main` @ `996b9ec6a84302d56c6ad2e8f0387c04354ad840` with ongoing concurrent external development by a separate developer/agent; verified zero writes by this agent before/after live verification)

---

## 1. Objectives & Architectural Summary

Phase 07 introduces a dedicated, strictly read-only **CLI Management** workspace (`Ctrl+6`) that makes Pinora Studio aware of both the **installed `pinora` executable** (configured path or `PATH`) and the **local `pinora_cli` source checkout** (plus optional on-demand GitHub remote release/version status), while inspecting CLI registries, versioned CLI settings, composable template providers, command contracts, and CLI ↔ Template ↔ Studio compatibility (`MOD-0007`) without ever modifying, rebuilding, or reinstalling the CLI or mutating user registries/configs.

### Backend Architecture (`src-tauri/src/`)

| Module | Role | Key Safety & Design Properties |
| --- | --- | --- |
| `src-tauri/src/cli_models.rs` | Focused typed DTOs for executable probe, source inspection, version alignment, command catalog, dual registries, CLI `config.json`, providers, compatibility diagnostics, and `CliManagementSnapshot` | Embeds Phase 05 `RepositorySnapshot` directly; cleanly separates installed binary facts from local source checkout facts and optional remote version facts |
| `src-tauri/src/services/cli/mod.rs` | `CliManager`, bounded cache, generation guard, safe path opener | Reuses `RepositoryManager` (`include_remote = false` by default — **0 GitHub calls** on local CLI open) and `TemplateManager` (strictly offline); invalidates cleanly on `save_settings` and `save_repository_path`; `open_cli_path` delegates to `services/template/manifests::safe_resolve_within` to block `..`, symlinks/Windows junctions, and sensitive files |
| `src-tauri/src/services/cli/executable.rs` | Bounded executable probing (`--version`, `help`) & contract classification | Uses `services/tools::discover_cli` (never hardcodes `pinora_cli/target/debug/pinora.exe`, honoring `D-0003`); enforces 5s subprocess timeout & 256 KiB output cap; caches probes by `(canonical_path, mtime, len)`; classifies `compatible`, `incompatible`, `partial`, `missing`, `invalid_path`, `failed` |
| `src-tauri/src/services/tools.rs` | Updated `evaluate_cli_contract` (backward-compatible + `clap 4.6.1`) | Accepts **both** legacy hand-written help (`pinora check`, `--template`, `--ref`, `listcomponents`) and the new `clap 4.6.1` help layout (`Usage: pinora` + `Commands:` containing `create`, `build`, `check`, `test`, `dev`, `listcomponents`), unblocking `pinora 0.2.0-dev.1` while keeping pre-contract legacy binaries clearly flagged |
| `src-tauri/src/services/cli/contracts.rs` | Dynamic local `pinora_cli` source inspection | Parses `Cargo.toml` (package name, version, edition, `clap` version), `src/cli.rs` (19 subcommands & global flags), `src/providers.rs` (5 composable template providers), `src/config.rs`, `src/projects.rs`, `src/output.rs`, and `src/progress.rs`; detects schema v2 project config, versioned `config.json`/`projects.json`, `--json` envelope support, and `UI_GPUI` provider support dynamically |
| `src-tauri/src/services/cli/registry.rs` | Strictly read-only dual registry inspection | Inspects both legacy `${PINORA_HOME:-$HOME}/esp_rust_projects.json` (via `services/registry.rs`) and versioned `${PINORA_HOME:-$HOME/.pinora}/projects.json` (`schema_version = 1`), merging by UUID/location to report valid/missing/duplicate/malformed states without ever writing to either file (`D-0004`) |
| `src-tauri/src/services/cli/configuration.rs` | Strictly read-only versioned CLI `config.json` inspection | Reads `${PINORA_HOME:-$HOME/.pinora}/config.json` (`schema_version = 1`) or reports honest `using_defaults` when absent (`default` profile → `classic_template` / `legacy_template`); redacts embedded URL credentials (`https://user:token@...`) before serialization |
| `src-tauri/src/services/cli/compatibility.rs` | Version alignment & `MOD-0007` ecosystem diagnostics | Compares installed CLI vs local source vs optional remote release/tag; cross-checks CLI providers/scaffold expectations against Phase 06 `TemplateWorkspaceSnapshot` (`pinora.toml` vs `justfile`, `UI` vs `UI_GPUI`, v1 vs v2 project config, legacy installed binary drift) |
| `src-tauri/src/commands/cli.rs` | 2 thin async `spawn_blocking` Tauri commands | Exposes `inspect_cli_workspace(includeRemote?, forceRefresh?)` and `open_cli_path(scope, relativePath, editor)` |

### Frontend Architecture (`src/`)

| Module Group | Role | Key Properties |
| --- | --- | --- |
| `src/services/cli.ts` | Zod schemas, `cliBridge`, status/compatibility/provider/severity helpers | Strict runtime IPC validation for every CLI snapshot field |
| `src/state/CliContext.tsx` | Isolated lazy-loaded state provider | Zero eager startup probes or network calls; refreshes lazily on `studio-workspace-changed` (`settings_saved`); reuses existing `saveSettings` (CLI path) and `repositoriesBridge.savePath("pinora_cli", ...)` |
| `src/pages/cli/` (9 files) | CLI Management views | `CliPage`, `CliOverview`, `ExecutableStatus`, `CommandCatalog`, `CommandDetail`, `RegistryTab`, `ProvidersTab`, `ConfigurationTab`, `CompatibilityTab` |
| `src/styles/cli.css` | Scoped pure CSS matching Graphite dark & Paper light tokens | Imported via `src/styles/index.css`; verified across `1440×900` dark/light and `800×600` dark |
| `src/app/navigation/routes.ts` & `shell/` | Centralized route integration | Adds `cli` route (`Ctrl+6`, breadcrumb `"Pinora CLI"`), `CommandPalette` entry, and contextual links to Pinora CLI repository details and Pinora Template workspace |

---

## 2. Revalidated CLI Integration Contracts & Live Read-Only Verification

### Revalidated `pinora_cli` Contract Evolution (`main` @ `996b9ec` + working tree, `v0.2.0-dev.1`)
1. **Argument Parser & Command Surface (`src/cli.rs`):** Migrated to `clap = "=4.6.1"` with **19 subcommands** (`module`, `project`, `init`, `info`, `status`, `doctor`, `config`, `source`, `profile`, `create`, `build`, `check`, `dev`, `test`, `run`, `flash`, `monitor`, `add`, `listcomponents`) and global flags (`--json`, `--project`, `--quiet`, `--verbose`, `--no-color`, `--non-interactive`).
2. **Output Modes (`src/output.rs`, `src/progress.rs`):** Preserves default NDJSON progress streaming for Studio compatibility and adds `--json` with a bounded (8 MiB) `schema_version = 1` JSON envelope (`{ schema_version: 1, ok, records, dropped_records, error }`).
3. **Composable Template Providers (`src/providers.rs`):** Supports `esp_idf_rust` (`Firmware`), `rust` (`protocol`), `gpui` (`UI_GPUI`, requiring `gpui-kit`), `tauri` (`UI`), and monolithic `legacy_template` (`src/scaffold.rs`).
4. **Versioned Config & Project Index (`src/config.rs`, `src/projects.rs`):** Introduces `${PINORA_HOME:-$HOME/.pinora}/config.json` (schema v1), `${PINORA_HOME:-$HOME/.pinora}/projects.json` (schema v1), and `.pinora/project_config.json` schema v2 (`components` map) alongside legacy `esp_rust_projects.json` and v1 flat project configs. Studio Phase 07 inspects both read-only; full v2 project workspace adoption is scoped for Phase 08.

### Live Read-Only Verification Results (`live_readonly_cli_management_verification`, `--ignored`)
Executed on 2026-12-06 against the real host environment (`include_remote = false`, strictly read-only):

- **Installed host CLI:** `C:\Users\Owner\.cargo\bin\pinora.exe` (`source = "path"`), classified honestly as **`incompatible` (`Legacy (pre-contract)`)** with 6 legacy commands — proving Studio accurately distinguishes the old `PATH` binary from the evolving `0.2.0-dev.1` source tree without falling back to `pinora_cli/target/debug/pinora.exe`.
- **Local `pinora_cli` source:** Available at `C:\Dev\Pinora\pinora_cli` (`pinora` v`0.2.0-dev.1`, `clap = "=4.6.1"`, 19 subcommands, 5 providers `["esp_idf_rust", "rust", "gpui", "tauri", "legacy_template"]`, `v2_proj = true`, `v1_cfg = true`, `json_env = true`).
- **Dual registry inspection:** Legacy `esp_rust_projects.json` `valid` (`4` entries), versioned `projects.json` `missing` (`0` entries), merged `4` entries with `0` duplicate UUIDs.
- **Global CLI `config.json`:** `using_defaults` (`exists = false`, built-in active profile `default` → `1` default source `classic_template` / `legacy_template`).
- **Network isolation:** **`0` GitHub requests** (`remote_status: not_loaded`).

---

## 3. Performance, Bundle & Dependency Measurements

| Metric | Phase 06 Baseline | Phase 07 Result | Delta / Notes |
| --- | --- | --- | --- |
| Live CLI initial inspection (local + probe + source + Template compat) | — | **`777 ms`** (`probe: 92 ms`, `source: 2 ms`) | `0` GitHub requests (`include_remote = false`) |
| Live CLI cached load (fingerprint hit) | — | **`303 ms`** | Probe & source cached; live local Git status refresh via `RepositoryManager` |
| Direct Rust dependencies (`src-tauri/Cargo.toml`) | 11 crates | 11 crates | **`0` new Rust crates** (`Cargo.toml` / `Cargo.lock` unchanged) |
| Frontend npm lockfile (`bun.lock`) | 214 packages | 214 packages | **`0` new npm dependencies** |
| Production JS bundle (`vite build`) | `463.30 kB` (`134.22 kB` gzip) | `497.29 kB` (`141.22 kB` gzip) | `+33.99 kB` (`+7.00 kB` gzip) |
| Production CSS bundle (`vite build`) | `63.11 kB` (`12.25 kB` gzip) | `64.09 kB` (`12.37 kB` gzip) | `+0.98 kB` (`+0.12 kB` gzip) |

---

## 4. Validation Summary (Phase 07 Final Suite)

| Check | Scope / Category | Result |
| --- | --- | --- |
| `bun install --frozen-lockfile` | Dependency integrity | Pass (`154 installs across 214 packages`, no changes) |
| `bun x tsc --noEmit` | TypeScript strict typecheck | Pass (`0` errors) |
| `bun run test` | Frontend unit & schema tests | Pass (**26 passed, 0 failed**, `120` assertions across `domain`, `state`, `repositories`, `template`, `cli`) |
| `bun run test:ui` | Mocked-IPC UI smoke & visual screenshots (NOT native Tauri) | Pass (**86 assertions**, `0` page/console errors, idle `list_operations` delta `0`, `0` eager CLI/Template/Repo startup calls; dark/light `1440×900` & `800×600` visually verified) |
| `bun run check:versions` | Version alignment | Pass (`0.1.0` across all 4 manifests) |
| `bun run build` | Production frontend bundle | Pass (`497.29 kB` JS / `64.09 kB` CSS in `2.60s`) |
| `cargo fmt --check` | Rust formatting | Pass (`0` diffs) |
| `cargo test --offline --target-dir test/build/native` | Deterministic Rust unit + integration tests | Pass (**34 passed, 0 failed**, 3 opt-in live tests ignored: 15 unit + 3 `cli_management` [compiling a real native `.exe` fixture via `rustc`] + 3 `process_runner` + 3 `repository_intelligence` + 7 `stabilization_workflows` + 3 `template_workspace`) |
| `live_readonly_cli_management_verification` (`--ignored`) | Live read-only CLI inspection (host binary + sibling checkout) | Pass (`Pinora_Templat` & `pinora_cli` confirmed untouched by our operation) |
| `cargo clippy --offline --all-targets -- -D warnings` | Rust static analysis | Pass (`0` warnings) |
| `cargo build --offline --features custom-protocol` | Embedded native Tauri binary | Pass (built in `17.02s`) |
| Isolated native `pinora_studio.exe` launch | Native desktop startup smoke | Pass (`NATIVE_STARTUP_ALIVE=True`, `RETAINED_LOCKS=0`) |

### Real Compatibility Bugs & Visual Catches Resolved During Phase 07

1. **`clap 4.6.1` help contract break (`services/tools.rs`, `services/cli/executable.rs`):** Real `clap 4.6.1` top-level `pinora help` outputs `Usage: pinora [OPTIONS] [COMMAND]` and indented `Commands:` rather than `"pinora check"`, `"--template"`, and `"--ref"`. Caught directly by our native `.exe` fixture test (`cli_management.rs`) and resolved by updating `evaluate_cli_contract` to accept both legacy hand-written help and clap v4 help formats (`dec13b2`).
2. **`800×600` header & tab strip wrapping (`src/styles/cli.css`):** Screenshot inspection of `cli-dark-800.png` caught slight right-edge clipping on the 6th header button and tab strip. Fixed via `max-width: 100%; flex-wrap: wrap;` on `.cli-page .page-heading .actions` and `.cli-page .workspace-tabs` and re-verified cleanly (`dec13b2`).

---

## 5. Deferred Scope & Phase 08 Handoff

- **Deferred cleanly to subsequent phases:**
  - Full **Project Management** expansion (adopting `.pinora/project_config.json` schema v2 `components` map, reading generated-project `pinora.toml`, supporting `projects.json` alongside `esp_rust_projects.json`, and composable GPUI/Tauri project workflows) → **Phase 08**
  - **Studio Self-Management** (embedded build metadata, running vs source version comparison, diagnostics hub, and authorized `MOD-0017` `com.adeun.pinora_studio` identifier migration) → **Phase 09 / 10**
- **Note for Phase 08:** `pinora_cli` is under active external development (`0.2.0-dev.1`, `996b9ec+`). Re-check `pinora_cli`'s `projects.rs` / `project_config.rs` / `commands/create.rs` before expanding Studio's project discovery and creation flows in Phase 08.
