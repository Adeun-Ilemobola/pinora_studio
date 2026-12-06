# Pinora Studio — Verified Contracts & Metadata Schemas

Last verified: 2026-12-06 (Phase 01)  
Verified directly against `pinora_studio` (`ebcfdb5`), `pinora_cli/src/*`, and `Pinora_Templat/*`.

## 1. Project Identification & Registry Contracts (CLI-Owned, Studio Read-Only)

### 1.1 User-Level Project Registry (`esp_rust_projects.json`)
- **Source of truth:** `pinora_cli/src/project_config_database.rs:9-15`
- **Resolution:** `${PINORA_HOME}/esp_rust_projects.json` if `PINORA_HOME` is set; otherwise `${HOME}/esp_rust_projects.json` (`dirs::home_dir()`).
- **Locking (CLI write path):** `esp_rust_projects.json.lock` created exclusively during `pinora create`.
- **Studio rule:** Studio reads this file (`src-tauri/src/discovery.rs:8-27`) and **never writes, migrates, or resets it**.
- **Schema:** JSON array of `ProjectConfig`:
  ```json
  [
    {
      "project_name": "string",
      "firmware_path": "string (relative in new CLI, may be legacy absolute path)",
      "ui_path": "string (relative in new CLI, may be legacy absolute path)",
      "id": "UUID v4 string",
      "build_command": "string (informational only; never executed via shell)",
      "flash_command": "string (informational only; never executed via shell)",
      "install_components": ["string"]
    }
  ]
  ```
- **Verified implementation behavior (`pinora_cli/src/commands/create.rs:91-103, 137-141`):** Inside each generated project, `.pinora/project_config.json` stores **relative** paths (`"Firmware"`, `"UI"`) so the project directory is relocatable. When registering the project into `esp_rust_projects.json`, the CLI clones the config and writes **operational absolute paths** (`root.join("Firmware")`, `root.join("UI")`). Studio's `discovery::registry_root` uses those absolute paths as ancestor-walk hints to locate and verify `.pinora/project_config.json`.

### 1.2 Project-Level CLI Config (`.pinora/project_config.json`)
- **Source of truth:** `pinora_cli/src/project_config.rs:8`, `src-tauri/src/discovery.rs:36-48`
- **Purpose:** Canonical per-project identity file (UUID, name, firmware/UI relative paths, declared component names).
- **Validation:** `id` must parse as a valid UUID; `firmware_path` and `ui_path` must be non-empty.

### 1.3 Project-Level Template Provenance (`.pinora/template.json`)
- **Source of truth:** `pinora_cli/src/commands/create.rs:106-111`
- **Fields:**
  - `source`: Local template path or remote GitHub URL (`https://github.com/Adeun-Ilemobola/Pinora_Templat.git`).
  - `revision`: Git commit SHA string (remote checkout) or `null` (local template copy).
  - `cli_version`: Generator CLI `CARGO_PKG_VERSION`.
  - `files`: Number of template files scaffolded.

### 1.4 Project-Level Manifest (`pinora.toml`)
- **Source of truth:** `Pinora_Templat/pinora.toml` and `pinora_cli/src/scaffold.rs:245-255`
- **Schema (`schema_version = 1`):**
  ```toml
  schema_version = 1

  [project]
  name = "<project_name>"
  version = "0.8.0-alpha"

  [paths]
  firmware = "Firmware" # ("Firmware_Templates" in template repo)
  ui = "UI"
  config = ".pinora"    # (".espConfig" in template repo)
  ```
- **Current Studio gap:** Studio does **not** currently read `pinora.toml` at all; it reads `.pinora/project_config.json`, `.pinora/template.json`, `justfile`, and `UI/package.json`. Reading `pinora.toml` should be integrated in Phase 06/08.

### 1.5 Project Name Rules
- **Verified parity** between `pinora_cli/src/project_config.rs:69-89`, `src-tauri/src/discovery.rs:291-309`, and `src/lib/workspace.ts:126-131`:
  - Length: 3–100 ASCII characters.
  - First byte: ASCII alphabetic (`[A-Za-z]`).
  - Remaining bytes: ASCII alphanumeric or underscore (`[A-Za-z0-9_]`).
  - Excludes Windows reserved device names (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, case-insensitive).

## 2. Studio Local Store Contract (`studio.json`)

- **Location:** `${PINORA_STUDIO_HOME}/studio.json` (test override) or Tauri `app_data_dir()` (`com.adeun.pinora_studio`).
- **Schema version:** `1` (fail-closed on any other version; `src-tauri/src/store.rs:78-80`).
- **Concurrency & durability:**
  - In-process `Mutex<()>` + cross-process `studio.lock` (atomic save lock) + `studio.runner.lock` (active job lease).
  - Writes previous valid file to `studio.json.bak` and atomically renames temp file over `studio.json`.
- **Top-level fields:**
  - `schema_version: 1`
  - `settings: { cli_path, template_path, theme ("dark"|"light"|"system"), view ("grid"|"list") }`
  - `catalog: [{ root, id }]` (Studio-only imported directories; max 500)
  - `metadata: Map<"<uuid>|<canonical_root_key>", { favorite, group, tags, notes, tasks }>` (max 1000 projects; notes ≤ 100,000 bytes; ≤ 30 tags; ≤ 500 tasks)
  - `history: Operation[]` (max 50 persisted summaries; raw `logs` stripped on persist)

## 3. Studio Frontend ↔ Backend IPC Contract (Current Baseline)

### 3.1 Tauri Commands (`src-tauri/src/lib.rs` ↔ `src/lib/bridge.ts`)

| Command | Arguments | Return Type | Frontend Validation | Notes |
| --- | --- | --- | --- | --- |
| `load_workspace` | none | `Result<Workspace, String>` | `WorkspaceSchema.parse` | Reads store + CLI registry + inspects projects |
| `save_settings` | `settings: Settings` | `Result<(), String>` | none (TS type only) | Rejected while a job is active |
| `save_metadata` | `key: String, metadata: ProjectMetadata` | `Result<(), String>` | none (TS type only) | Verifies `key` exists in current workspace; deduplicates tags |
| `import_project` | `root: String` | `Result<String, String>` | TS `string` | Canonicalizes path; adds to Studio catalog only |
| `forget_catalog` | `key: String` | `Result<(), String>` | none | Refuses CLI-registered projects; **not currently wired in UI** |
| `tool_diagnostics` | none | `Result<Diagnostics, String>` | `DiagnosticsSchema.parse` | Async `spawn_blocking`; checks `just`, `cargo`, `bun`, `git`, CLI `--version` & `help` |
| `start_operation` | `request: JobRequest` | `Result<Operation, String>` | `OperationSchema.parse` | Async `spawn_blocking`; preflights CLI; spawns `--studio-worker` |
| `list_operations` | none | `Result<Vec<Operation>, String>` | `OperationSchema.array().parse` | Merges persisted summaries with live in-memory runs |
| `stop_operation` | `id: String` | `Result<(), String>` | none | Windows Job Object tree termination only |
| `open_project_location` | `key: String, target: String, editor: bool` | `Result<(), String>` | none | Scoped to verified root/part/source; native `Code.exe -- <path>` or `explorer.exe` |
| `export_operation` | `id: String` | `Result<Option<String>, String>` | TS `string \| null` | Native save dialog via `tauri-plugin-dialog` |

### 3.2 Tauri Events

| Event Name | Direction | Payload | Purpose |
| --- | --- | --- | --- |
| `studio-operation` | Backend → Frontend | `id: String` | Signals throttled operation progress/log update or completion (frontend refetches via `list_operations`) |
| `studio-close-blocked` | Backend → Frontend | `message: String` | Emitted when window close is intercepted while an operation is active |

### 3.3 CLI Structured Progress Protocol (Stdout NDJSON)
- **Verified in:** `pinora_cli/src/progress.rs`, `src-tauri/src/jobs.rs:434-439`, `src/lib/workspace.ts:30-37`
- **Fields:** `{ task: string, stage: "Started"|"Step"|"Finished"|"Failed"|"Complete", message: string, detail?: string | null, step: u64, total: u64 }`
- **Semantics:** Non-JSON stdout lines are retained as raw log lines; `total == 0` renders indeterminate progress; process exit status (not `Finished` event) is authoritative for completion.

### 3.4 Planned Phase 02 IPC Contract Extensions (Not Yet Implemented)
- **Structured errors:** Commands will return `StudioError` serialized as `{ code: string, message: string, detail?: string }` (frontend `bridge.ts` will accept both structured errors and legacy strings).
- **Runtime capabilities:** New `runtime_capabilities` command (or field on `Workspace`) exposing `{ supports_tree_stop: boolean, platform: string }` to eliminate `navigator.userAgent` platform sniffing in `Activity.tsx`.
- **Operation push events:** `"studio-operation-updated"` (payload: `Operation`) and `"studio-operation-finished"` (payload: `{ id, action, status, project_key }`) to eliminate idle 850ms `list_operations` polling.
- **Workspace fingerprint:** Lightweight `workspace_fingerprint` check (mtime/size of `esp_rust_projects.json` + `studio.json`) for debounced focus reconciliation.

## 4. Tauri Capabilities & Security Contract
- **`src-tauri/capabilities/default.json`:** Main window permits only `core:default`, `dialog:allow-open`, and `clipboard-manager:allow-write-text`.
- **`src-tauri/tauri.conf.json`:** Explicit production CSP (`default-src 'self'; script-src 'self'; ...; connect-src ipc: http://ipc.localhost; object-src 'none'; frame-src 'none'`).
- **Notable future consideration (Phase 05):** Any GitHub API requests should be executed in the Rust backend (not from the WebView), preserving the strict WebView CSP and keeping caching/rate-limit handling centralized.
