# Pinora Ecosystem — Repository Inventory

Last verified: 2026-12-06 (Phase 06 read-only live verification)  
Revalidate whenever any listed repository HEAD commit, branch, or working-tree state changes.

## 1. Summary Matrix

| Repository | Role | Authorization | GitHub URL | Local Path Observed | Checked-Out Branch | Local HEAD Commit | Remote Default Branch & Tip | Working Tree State | Primary Version(s) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `pinora_studio` | Centralized desktop workbench | **Writable (sole target)** | `https://github.com/Adeun-Ilemobola/pinora_studio` | `C:\Dev\Pinora\pinora_studio` | `feature/studio-modernization` | `5b47ba0a149ccf0b2253f84906d14ed76e07980a` (2026-12-06) | `main` (`94631d5`, untouched); `feature/studio-modernization` (`5b47ba0`) | Clean except excluded `.claude/launch.json` | `0.1.0` (`package.json`, `Cargo.toml`, `Cargo.lock`, `tauri.conf.json`) |
| `Pinora_Templat` | Firmware, protocol & desktop template | **Read-only reference** | `https://github.com/Adeun-Ilemobola/Pinora_Templat` | `C:\Dev\Pinora\Pinora_Templat` | `feature/ui-gpui-migration` | `f38253e89e8cd561573e46f39d23a5fdb5a7061c` (2026-12-04) | `main` (`b4911cee`, 2026-11-28); `feature/ui-gpui-migration` (`f38253e8`) | **Dirty** (7 unchanged entries preserved read-only) | `0.8.0-alpha` (`pinora.toml`, `Firmware_Templates`, `protocol`, `UI`, `UI_GPUI`) |
| `pinora_cli` | Project scaffolding & workflow CLI | **Read-only reference** | `https://github.com/Adeun-Ilemobola/pinora_cli` | `C:\Dev\Pinora\pinora_cli` | `main` | `832336891b78f2f4a15efeeaaaf88c48bab4fa14` *(externally updated during Phase 05–06)* | `main` (`8323368` local; revalidate remote in Phase 07) | Clean (externally committed outside this operation) | `0.1.0` (`Cargo.toml`) |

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

## 4. `pinora_cli` (Read-Only Reference)

- **Remote:** `origin` -> `git@github.com:Adeun-Ilemobola/pinora_cli.git`
- **Tags:** None on `origin`.
- **Branches:** `main` (`eb174560`, 2026-09-17).
- **Local working-tree state:** Contains an uncommitted refactored CLI implementation (`Cargo.toml` v`0.1.0`, Rust edition 2024):
  - `src/cli.rs` — Explicit argument parser (`create`, `build`, `check`, `dev`, `test`, `run [--port]`, `add`, `listcomponents`, `help`, `--version`).
  - `src/project_config_database.rs` — Registry at `${PINORA_HOME:-$HOME}/esp_rust_projects.json` with lockfile (`esp_rust_projects.json.lock`) and atomic writes.
  - `src/project_config.rs` — Local project discovery via ancestor walk for `.pinora/project_config.json`, project name validation, and Windows FNV-1a UUID-to-`C:/p/<5char>` target-dir reservation.
  - `src/scaffold.rs` — Template validation (`REQUIRED` files list), file copying (`Firmware_Templates/` -> `Firmware/`), `pinora.toml` rewriting, and `.pinora/template.json` generation.
  - `src/component_core.rs` — Static 10-entry `COMPONENTS` table matching Studio's current `discovery.rs::FAMILIES`.
  - `src/commands/create.rs` & `src/commands/build.rs` — Remote `git clone --depth 1 --single-branch` from `https://github.com/Adeun-Ilemobola/Pinora_Templat.git` (default `--ref main`) or local `--template`, and `just` recipe / `cargo +esp-1.93 espflash` execution.
- **Installed vs source binary mismatch on this host:**
  - `C:\Users\Owner\.cargo\bin\pinora.exe` (on `PATH`) is an **older build**: it rejects `--version` (`Unknown command '--version'. Run 'esp help' to see them all.`) and lacks `check`, `test`, `dev`, `--template`, and `--ref`.
  - `C:\Dev\Pinora\pinora_cli\target\debug\pinora.exe` (referenced in historical `HANDOFF.md` and hardcoded in Studio's `tools.rs:48`) **does not currently exist** on disk.
- **Template/CLI compatibility gap (for Phase 07/08 tracking):**
  - `pinora_cli/src/scaffold.rs` only recognizes and copies `UI/` (Tauri/React) and expects `UI/package.json`, `UI/bun.lock`, `UI/src-tauri/*`. It does **not** scaffold `UI_GPUI/`, nor does `pinora.toml` yet describe multiple UI variants.

## 5. Other Sibling Directories Observed Under `C:\Dev\Pinora` (Not Part of Modernization Scope)

Observed during initial read-only directory listing (untouched, outside scope):
- `C:\Dev\Pinora\2dLidar`
- `C:\Dev\Pinora\Audits`
- `C:\Dev\Pinora\UI` (standalone Tauri UI folder, non-git)
- `C:\Dev\Pinora\BRAND_PROMPTS.md`
