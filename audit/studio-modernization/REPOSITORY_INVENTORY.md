# Pinora Ecosystem — Repository Inventory

Last verified: 2026-12-06 (Phase 10 Final Integration verification)  
Revalidate whenever any listed repository HEAD commit, branch, or working-tree state changes.

## 1. Summary Matrix

| Repository | Role | Authorization | GitHub URL | Local Path Observed | Checked-Out Branch | Local HEAD Commit | Remote Default Branch & Tip | Working Tree State | Primary Version(s) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `pinora_studio` | Centralized desktop workbench | **Writable (sole target)** | `https://github.com/Adeun-Ilemobola/pinora_studio` | `C:\Dev\Pinora\pinora_studio` | `feature/studio-modernization` | `745d823d4711ed2114252b81529aa78c76551890` (final app source, 2026-12-06) | `main` (`94631d5`, untouched); `feature/studio-modernization` | Clean except excluded `.claude/launch.json` | `0.1.0` (`package.json`, `Cargo.toml`, `Cargo.lock`, `tauri.conf.json`; id `com.adeun.pinora-studio`) |
| `Pinora_Templat` | Firmware, protocol & desktop template | **Read-only reference** | `https://github.com/Adeun-Ilemobola/Pinora_Templat` | `C:\Dev\Pinora\Pinora_Templat` | `feature/ui-gpui-migration` | `e73ae5a66d034adf2852b228a1298fabf77cbb24` *(externally advanced during Phase 10; untouched by this agent)* | `main` (`b4911cee`); `feature/ui-gpui-migration` | **Dirty** (8 external status entries; untouched by this agent) | `0.8.0-alpha` (`pinora.toml`, `Firmware_Templates`, `protocol`, `UI`, `UI_GPUI`) |
| `pinora_cli` | Project scaffolding & workflow CLI | **Read-only reference** | `https://github.com/Adeun-Ilemobola/pinora_cli` | `C:\Dev\Pinora\pinora_cli` | `main` | `9d1f5ede501c89f4f8b0bac8df12c4524dddc7f4` *(externally updated during Phase 08 from `d3d54c7`)* | `main` (`9d1f5ed` local) | Clean (externally committed outside this operation; untouched by this agent) | `0.2.0-dev.1` (`Cargo.toml`) |

> Note: Personal local paths observed on this development machine (`C:\Dev\Pinora\...`) are documented here for inventory purposes only and must **never** be hardcoded as universal defaults in Studio.

## 2. `pinora_studio` (Primary Target)

- **Remote:** `origin` -> `git@github.com:Adeun-Ilemobola/pinora_studio.git`
- **Tags:** None locally or on `origin`.
- **Branches:** `main` (local & remote).
- **Stack:** Tauri 2 (`src-tauri/`, Rust edition 2021), React 19.2.7 + TypeScript 5.8.3 + Vite 7.3.5 + Bun 1.4.5.
- **Top-level layout:**
  - `src/` — Active Studio UI (`App.tsx`, `App.css`, `components/studio/*`, `lib/*`) plus legacy unused shadcn/ui wrappers (`components/ui/*`, `components/theme-provider.tsx`, `lib/utils.ts`).
  - `src-tauri/` — Rust backend (`main.rs`, `lib.rs`, `models.rs`, `store.rs`, `discovery.rs`, `jobs.rs`, `process_tree.rs`, `tools.rs`, `tests.rs`), `common-controls.manifest`, `capabilities/default.json`.
  - `audit/` — Historical 2026-11-05 audit records (`audit/documentation/`, `audit/issues/`) + new `audit/studio-modernization/`.
  - `test/` — `domain.test.ts`, `check-versions.cjs`, `verify.ps1`, `ui-smoke.cjs`, `README.md`. (`test/runs/` and `test/build/` were absent at Phase 00 start.)
  - `release/` — Policy `README.md` only.
  - `public/` — `pinora.svg`.
  - `.claude/` — Local untracked `launch.json` (2026-11-10).
- **Uncommitted changes at Phase 00 start:** 38 modified/deleted tracked files and 18 untracked files/directories representing two prior work waves (2026-11-05 audit remediation; 2026-11-10/11 CSS & Portfolio visual pass).

## 3. `Pinora_Templat` (Read-Only Reference)

- **Remote:** `origin` -> `git@github.com:Adeun-Ilemobola/Pinora_Templat.git`
- **Tags:** None on `origin`.
- **Remote branches:**
  - `origin/main` (`b4911cee`, 2026-11-28): `refactor(meridian): complete codebase audit, remediation, and branch consolidation`
  - `origin/feature/ui-gpui-migration` (`f38253e8`, 2026-12-04): `test(lidar): verify 3D Point Map, 32k benchmark, Direct3D captures, and docs (POLISH Phase 7)`
- **Branch layout divergence (critical for Phase 06 dynamic discovery):**
  - Present on **both** `main` and `feature/ui-gpui-migration`:
    - `Firmware_Templates/` (`Cargo.toml` v`0.8.0-alpha`, ESP-IDF Rust firmware; `src/modules/{actuators,composite,sensors}`)
    - `protocol/` (`pinora-protocol` v`0.8.0-alpha`, Rust edition 2024, optional `auth` HMAC-SHA256 feature)
    - `UI/` (Tauri 2 + React 19 + Vite 8 + Zustand + Tailwind v4 desktop app, v`0.8.0-alpha`, `UI/package.json` & `UI/src-tauri/Cargo.toml`)
    - `audit/` (historical & canopy/polish audit records), `docs/` (`architecture-audit.md`, `docs/audits/`), `release/` (`0.8.0-alpha-gpui-rc.1..3`), `test/`, `tests/` (`firmware-host`, `hardware-probe`, `workflow`), `.espConfig/`, `.github/`, `justfile`, `pinora.toml`, `README.md`.
  - Present **only** on `feature/ui-gpui-migration`:
    - **`UI_GPUI/`** — Native Rust GPUI desktop app (`gpui-kit` 0.11.0, Rust edition 2024, v`0.8.0-alpha`).
      - **Notable naming overlap:** `UI_GPUI/Cargo.toml` declares package/bin `name = "pinora-studio"` ("Native Rust GPUI desktop workspace for Pinora ESP32 hardware"). This is the template's hardware companion desktop app, distinct from this `pinora_studio` project-management workbench.
      - **Architectural reference layout (`UI_GPUI/src/`):** Clean feature/layer separation across `app/` (`shell.rs`), `components/` (focused domain cards/controls), `lidar/` (specialized feature domain), `modules/` (per-module `ModuleHandler` implementations), `pages/` (`dashboard.rs`, `lidar.rs`, `logs.rs`, `settings.rs`), `services/` (`service.rs`, `session.rs`, transports), `settings/`, `state/` (`auth.rs`, `commands.rs`, `logs.rs`), and `theme/` (`mod.rs`, `palettes.rs`).
    - `scripts/` — PowerShell ESP32 developer orchestration scripts invoked by the GPUI branch `justfile`.
- **Metadata & `justfile` divergence across branches:**
  - `origin/main` `justfile`: `dev`, `ui`, `build-ui`, `check-ui` target `UI/` (Tauri + Bun).
  - `feature/ui-gpui-migration` `justfile`: `dev`/`run-ui`/`build-ui`/`check-ui`/`test-ui` target `UI_GPUI/Cargo.toml`; Tauri recipes moved to `legacy-ui-*`.
  - `pinora.toml` on **both** branches still declares `schema_version = 1`, `[paths] firmware = "Firmware_Templates"`, `ui = "UI"`, `config = ".espConfig"`.
- **Firmware modules currently present on local `feature/ui-gpui-migration` checkout:**
  - Actuators: `led`, `servo`, `stepper` (plus helper modules `led_mapping`, `servo_position`, `stepper_motion`).
  - Sensors: `button`, `joystick`, `imu` (`mod`, `mpu`, `types`), `nec`, `rangefinder`, `remote_receiver`, `rfid` (`rfid_record`).
  - Composite: `lidar` (`lidar_scan`), plus uncommitted local `hc595.rs`.

## 4. `pinora_cli` (Read-Only Reference — Revalidated Phase 07)

- **Remote:** `origin` -> `git@github.com:Adeun-Ilemobola/pinora_cli.git`
- **Tags:** None on `origin`.
- **Branches:** `main` (`996b9ec6a84302d56c6ad2e8f0387c04354ad840`, with ongoing concurrent external uncommitted edits observed at `0.2.0-dev.1`).
- **Local source architecture (`Cargo.toml` v`0.2.0-dev.1`, Rust edition 2024, `clap = "=4.6.1"`):**
  - `src/cli.rs` — `clap 4.6.1` command tree with 19 subcommands (`module`, `project`, `init`, `info`, `status`, `doctor`, `config`, `source`, `profile`, `create`, `build`, `check`, `dev`, `test`, `run`, `flash`, `monitor`, `add`, `listcomponents`) and global flags (`--json`, `--project`, `--quiet`, `--verbose`, `--no-color`, `--non-interactive`).
  - `src/providers.rs` — 5 composable template providers (`esp_idf_rust` → `Firmware`, `rust` → `protocol`, `gpui` → `UI_GPUI`, `tauri` → `UI`, `legacy_template` → monolithic classic scaffold).
  - `src/config.rs` — Versioned global CLI configuration at `${PINORA_HOME:-$HOME/.pinora}/config.json` (`schema_version = 1`; defaults to `default` profile → `classic_template` / `legacy_template`).
  - `src/projects.rs` & `src/project_config_database.rs` — Dual project registries: versioned `${PINORA_HOME:-$HOME/.pinora}/projects.json` (`schema_version = 1`) + legacy `${PINORA_HOME:-$HOME}/esp_rust_projects.json`, and `.pinora/project_config.json` schema v2 (`components` map) + v1 backward compatibility.
  - `src/output.rs` & `src/progress.rs` — Default NDJSON progress lines + `--json` bounded (8 MiB) `schema_version = 1` output envelope.
- **Installed vs source binary mismatch on this host:**
  - `C:\Users\Owner\.cargo\bin\pinora.exe` (on `PATH`) is STILL an **older pre-contract build**: it rejects `--version` (`Unknown command '--version'. Run 'esp help' to see them all.`) and lacks `check`, `test`, `dev`, `--template`, and `--ref`.
  - `C:\Dev\Pinora\pinora_cli\target\debug\pinora.exe` (`pinora 0.2.0-dev.1`) exists from external CLI development; Studio strictly never falls back to it automatically (`D-0003`) unless the user explicitly configures it.
- **Template/CLI compatibility status (Phase 07 / Phase 08 tracking):**
  - `pinora_cli` source now implements a `gpui` provider for `UI_GPUI/`, but default `classic_template` / `legacy_template` (`src/scaffold.rs`) still expects `UI/` and rewrites `pinora.toml` `paths.ui = "UI"`, while the host `PATH` binary predates both contracts (`MOD-0007`). Studio's Phase 07 CLI Management surfaces these exact discrepancies live.

## 5. Other Sibling Directories Observed Under `C:\Dev\Pinora` (Not Part of Modernization Scope)

Observed during initial read-only directory listing (untouched, outside scope):
- `C:\Dev\Pinora\2dLidar`
- `C:\Dev\Pinora\Audits`
- `C:\Dev\Pinora\UI` (standalone Tauri UI folder, non-git)
- `C:\Dev\Pinora\BRAND_PROMPTS.md`
