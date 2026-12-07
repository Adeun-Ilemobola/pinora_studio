# Pinora Studio — Verified Contracts & Metadata Schemas

Last verified: 2026-12-06 (Phase 09 Studio Self-Management & Identifier Migration)  
Verified directly against `pinora_studio` (`feature/studio-modernization`), `pinora_cli/src/*`, and `Pinora_Templat/*`.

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
- **Source of truth:** `pinora_cli/src/project_config.rs` (v1 legacy flat), `pinora_cli/src/projects.rs` (v2 component manifest), `src-tauri/src/services/discovery.rs`
- **Schema v1 / legacy flat:** `{ id, project_name, firmware_path, ui_path, build_command, flash_command, install_components }` (`schema_version` omitted or `1`).
- **Schema v2 (revalidated Phase 08 at `pinora_cli` `d3d54c7`):** `{ schema_version: 2, project_type: "pinora", id, project_name, project_version, description, components: { firmware|protocol|ui: { provider, path, external, ...extra } }, capabilities, modules, workflows, ...extra (profile, workflow_engine, created_unix_seconds, source_provenance, workflow_defaults, provider_contract) }`.
- **Validation:** `id` must parse as a valid UUID; `project_type == "pinora"` for v2; internal component paths must stay inside the project root (`Component::Normal` only); external component paths must be absolute. Unknown fields are preserved; unsupported `schema_version` values (> 2 or 0) are diagnosed cleanly without mutation.

### 1.2b Versioned CLI Project Index (`projects.json`), Global Config (`config.json`) & Composable Create/Workflow Contract — Revalidated Phase 08 (`d3d54c7`)
- **Registry precedence (`pinora_cli/src/projects.rs`, `commands/create.rs:323-338`):**
  - **Authoritative modern index:** `${PINORA_HOME:-$HOME/.pinora}/projects.json` (`schema_version = 1`, `{ schema_version: 1, projects: [{ id, root }], unresolved_legacy: [...] }`). Unique UUIDs; absolute `root` paths.
  - **Legacy compatibility projection:** `${PINORA_HOME:-$HOME}/esp_rust_projects.json` (array of flat `ProjectConfig` records). Updated by modern CLI only as a compatibility projection for combined projects that include both `firmware` and `ui`.
  - **Studio rule:** Inspect both strictly read-only, preserve registry provenance (`modern`, `legacy`, `both`, or Studio catalog), distinguish copied projects by `(id, normalized_location_key)`, and report conflicts when modern and legacy records disagree for the same UUID.
- **Versioned global CLI settings (`pinora_cli/src/config.rs`):** `${PINORA_HOME:-$HOME/.pinora}/config.json` (`schema_version = 1`, `{ schema_version: 1, active_profile, profiles, sources, modules: { locations }, defaults: { project_parent, firmware_toolchain, firmware_profile, desktop_profile }, output }`). Built-in default selects profile `default` → source `classic_template` (`https://github.com/Adeun-Ilemobola/Pinora_Templat.git`, `ref: "main"`, `provider: "legacy_template"`).
- **Composable template & component providers (`pinora_cli/src/providers.rs`, `commands/create.rs:155-182`):**
  - **Component providers (slot → provider → path):**
    - `firmware`: `esp_idf_rust` → `Firmware` (`Cargo.toml`, `src/main.rs`, `.cargo/config.toml`)
    - `protocol`: `rust` → `protocol` (`Cargo.toml`, `src/lib.rs`)
    - `ui`: `gpui` → `UI_GPUI` (`Cargo.toml` w/ `gpui-kit`, `Cargo.lock`, `src/main.rs`, `src/lib.rs`) **OR** `tauri` → `UI` (`package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`)
  - **Complete template providers:** `legacy_template` (monolithic `Firmware/` + `UI/` + optional `protocol/`) and `gpui_template` (base scaffold with `ui` replaced by `UI_GPUI/` via `gpui`).
  - **Verified combination rules:**
    - Only **one** `ui` provider can be active per created project (`gpui` and `tauri` are mutually exclusive in `components.ui`).
    - Any component whose `Cargo.toml` (or `src-tauri/Cargo.toml`) declares `pinora-protocol = { path = ... }` requires the `protocol` component to be present and resolve to the matching path.
- **`pinora create` exact CLI syntax (`pinora_cli/src/cli.rs:34-53`, `commands/create.rs`):**
  - `pinora create <name> --path <parent_dir> [--profile <profile_name>] [--firmware <source_id>] [--ui <source_id>] [--protocol <source_id>] [--template <local_dir> | --ref <git_ref>] [--dev]`
  - `--firmware`, `--ui`, and `--protocol` take **named source identifiers** from `config.json` `sources` (not raw provider names or paths).
  - `--template` and `--ref` are mutually exclusive (`conflicts_with = "reference"`).
  - `pinora create` does **not** expose a `--dry-run` flag; any Studio preview is an expected plan derived from CLI rules and `config.json`.
- **Workflow & inspection commands (`pinora_cli/src/cli.rs:69-173`, `commands/build.rs`, `providers.rs:144-233`):**
  - `build | check | test | dev` accept optional target flags `--firmware`, `--ui`, `--protocol`, or `--all` (mutually exclusive with individual targets).
  - `providers-v1` projects: `dev` only supports `ui`; `esp_idf_rust` firmware `test` requires `tests/firmware-host/Cargo.toml`.
  - Read-only inspection commands (modern CLI): `info`, `status`, `doctor` (accept global `--project <path-or-UUID>` or project `cwd`).
  - Hardware-writing commands: `run [--port]`, `flash [--port]`, `monitor --port <port>` (remain explicitly controlled, never executed during automated verification).
  - Default mode preserves legacy NDJSON progress lines (`src/progress.rs`); `--json` emits a bounded (8 MiB) `schema_version = 1` envelope `{ schema_version: 1, ok, records, dropped_records, error }`.

### 1.3 Project-Level Template Provenance (`.pinora/template.json`)
- **Source of truth:** `pinora_cli/src/commands/create.rs:281-286` (v2) and legacy `create.rs`
- **Legacy shape:** `{ source, revision, cli_version, files }`.
- **Modern v2 shape (`d3d54c7`):** `{ schema_version: 1, sources: { template?, firmware?, ui?, protocol? }, cli_version }`.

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
- **Phase 06 Template inspection:** Studio's Template Workspace (`src-tauri/src/services/template/manifests.rs`) now parses `pinora.toml` via `toml` v0.8 (tolerating unknown/extra tables without rewriting) and reports discrepancies between `[paths].ui` and `justfile` targets (`MOD-0007`). Generated-project `pinora.toml` reading in `discovery.rs` remains scheduled for Phase 08.

### 1.5 Project Name Rules
- **Verified parity** between `pinora_cli/src/project_config.rs:69-89`, `src-tauri/src/config.rs`, and `src/services/schemas.ts`:
  - Length: 3–100 ASCII characters.
  - First byte: ASCII alphabetic (`[A-Za-z]`).
  - Remaining bytes: ASCII alphanumeric or underscore (`[A-Za-z0-9_]`).
  - Excludes Windows reserved device names (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, case-insensitive).

## 2. Studio Local Store Contract (`studio.json`)

- **Location:** `${PINORA_STUDIO_HOME}/studio.json` (test override) or Tauri `app_data_dir()` (`com.adeun.pinora-studio`, migrated safely from legacy `com.adeun.pinora_studio` on startup when applicable via atomic copy + `.migrated-from-legacy` fingerprint receipt; legacy directory preserved untouched).
- **Schema version:** `1` (fail-closed on any other version; `src-tauri/src/store.rs:78-80`).
- **Concurrency & durability:**
  - In-process `Mutex<()>` + cross-process `studio.lock` (atomic save lock) + `studio.runner.lock` (active job lease).
  - Writes previous valid file to `studio.json.bak` and atomically renames temp file over `studio.json`.
- **Top-level fields:**
  - `schema_version: 1`
  - `settings: { cli_path, template_path, theme ("dark"|"light"|"system"), view ("grid"|"list"), repositories?: Map<repo_id, local_path> }` (`repositories` added backward-compatibly via `#[serde(default)]` in Phase 05, bounded validation in `store.rs`)
  - `catalog: [{ root, id }]` (Studio-only imported directories; max 500)
  - `metadata: Map<"<uuid>|<canonical_root_key>", { favorite, group, tags, notes, tasks }>` (max 1000 projects; notes ≤ 100,000 bytes; ≤ 30 tags; ≤ 500 tasks)
  - `history: Operation[]` (max 50 persisted summaries; raw `logs` stripped on persist)

## 3. Studio Frontend ↔ Backend IPC Contract (Post-Phase 09 — 36 Commands)

### 3.1 Structured Error Contract (`StudioError`)
Every fallible Tauri command returns `StudioResult<T> = Result<T, StudioError>`, serialized across IPC as:
```json
{
  "code": "io | invalid_path | config | discovery | registry | missing_executable | process | serialization | invalid_argument | unsupported | busy | not_found | store_corrupt | internal",
  "message": "Actionable human-readable message",
  "detail": "Optional underlying OS/serde context (omitted when None)"
}
```
`src/services/bridge.ts` unwraps all rejections via `parseBridgeError()` (`src/services/schemas.ts`) into `StudioCommandError` (preserving `.code`, `.detail`, and clean `toString() === message` for backward compatibility).

### 3.2 Tauri Commands (`src-tauri/src/commands/*` ↔ `src/services/bridge.ts`)

| Command | Execution Mode | Arguments | Return Type | Frontend Validation | Notes |
| --- | --- | --- | --- | --- | --- |
| `load_workspace` | `async` (`spawn_blocking`) | none | `StudioResult<Workspace>` | `WorkspaceSchema.parse` | Uses `FileStamp`-cached `Store::read()` + read-only registry + project inspection |
| `workspace_fingerprint` | `async` (`spawn_blocking`) | none | `StudioResult<WorkspaceFingerprint>` | `WorkspaceFingerprintSchema.parse` | Two cheap `fs::metadata` stamps (`registry_stamp`, `store_stamp`); consumed by debounced window-focus checks in `WorkspaceContext` |
| `save_settings` | `async` (`spawn_blocking`) | `settings: Settings` | `StudioResult<()>` | TS type | Rejected with `ErrorCode::Busy` while active; emits `"studio-workspace-changed"` |
| `save_metadata` | `async` (`spawn_blocking`) | `key: String, metadata: ProjectMetadata` | `StudioResult<()>` | TS type | Verifies `key`, deduplicates tags, emits `"studio-workspace-changed"` |
| `import_project` | `async` (`spawn_blocking`) | `root: String` | `StudioResult<String>` | TS `string` | Platform-appropriate `location_key`; Studio catalog only; emits `"studio-workspace-changed"` |
| `forget_catalog` | `async` (`spawn_blocking`) | `key: String` | `StudioResult<()>` | none | Refuses CLI-registered records (`ErrorCode::Unsupported`); emits `"studio-workspace-changed"`; exposed via confirmed `"Remove from Studio catalog"` action in `IdentityTab` (`!project.registered` only) |
| `tool_diagnostics` | `async` (`spawn_blocking`) | none | `StudioResult<Diagnostics>` | `DiagnosticsSchema.parse` | Portable CLI discovery (`cli_found`, `cli_source`, `outdated_cli`) + independent `--version`/`help` contract check |
| `runtime_capabilities` | `sync` (in-memory) | none | `RuntimeCapabilities` | `RuntimeCapabilitiesSchema.parse` | Exposes `{ supports_tree_stop, platform }`; consumed by `ActivityPage` and `SettingsPage` (`executableDialogOptions`) |
| `start_operation` | `async` (`spawn_blocking`) | `request: JobRequest` | `StudioResult<Operation>` | `OperationSchema.parse` | Preflights CLI; spawns `--studio-worker` under Win32 Job Object; emits `Created` event |
| `list_operations` | `async` (`spawn_blocking`) | none | `StudioResult<Vec<Operation>>` | `OperationSchema.array().parse` | Called once at startup hydration and only during active runs (2.5s safety reconciliation); zero idle polling |
| `stop_operation` | `sync` (non-blocking) | `id: String` | `StudioResult<()>` | none | Windows Job Object tree termination; emits `Stopping` event |
| `open_project_location` | `async` (`spawn_blocking`) | `key: String, target: String, editor: bool` | `StudioResult<()>` | none | Scoped to inspected roots/parts/sources; normalizes Windows `\\?\` paths before invoking `Code.exe -- <path>` or `explorer.exe` |
| `export_operation` | `async` (`spawn_blocking`) | `id: String` | `StudioResult<Option<String>>` | TS `string \| null` | Native save dialog via `tauri-plugin-dialog` |
| `list_repositories` | `async` (`spawn_blocking`) | `includeRemote: bool, forceRemote: bool` | `StudioResult<Vec<RepositorySnapshot>>` | `RepositorySnapshotSchema.array().parse` | Phase 05: concurrent (3-thread) read-only local Git + TTL-cached GitHub overview for `pinora_template`, `pinora_cli`, `pinora_studio` |
| `refresh_repository` | `async` (`spawn_blocking`) | `repoId: String, includeRemote: bool, forceRemote: bool` | `StudioResult<RepositorySnapshot>` | `RepositorySnapshotSchema.parse` | Phase 05: targeted single-repository local/remote refresh with stale cache fallback |
| `save_repository_path` | `async` (`spawn_blocking`) | `repoId: String, localPath: String` | `StudioResult<RepositorySnapshot>` | `RepositorySnapshotSchema.parse` | Phase 05: validates & persists optional local checkout path in `settings.repositories` (empty clears to remote-only/sibling); emits `"studio-workspace-changed"` |
| `open_repository_location` | `async` (`spawn_blocking`) | `repoId: String, editor: bool` | `StudioResult<()>` | none | Phase 05: opens resolved local checkout in normalized File Explorer or VS Code (`Code.exe -- <path>`) |
| `open_repository_url` | `async` (`spawn_blocking`) | `url: String` | `StudioResult<()>` | none | Phase 05 (`M-0011`): allowlisted HTTPS opener permitting only `https://github.com/Adeun-Ilemobola/{Pinora_Templat,pinora_cli,pinora_studio}(/...)` |
| `load_repository_history` | `async` (`spawn_blocking`) | `repoId, source, branch?, page?, perPage?` | `StudioResult<CommitHistoryPage>` | `CommitHistoryPageSchema.parse` | Phase 05: lazy paginated local Git (`git log --shortstat`) or GitHub remote commit history |
| `load_commit_detail` | `async` (`spawn_blocking`) | `repoId, source, sha, forceRemote?` | `StudioResult<CommitDetail>` | `CommitDetailSchema.parse` | Phase 05: lazy per-commit metadata & changed-file summary (local `git show` or GitHub commit endpoint) |
| `load_repository_actions` | `async` (`spawn_blocking`) | `repoId, page?, forceRemote?` | `StudioResult<ActionsPage>` | `ActionsPageSchema.parse` | Phase 05: lazy TTL-cached GitHub Actions workflow runs |
| `load_repository_releases` | `async` (`spawn_blocking`) | `repoId, page?, forceRemote?` | `StudioResult<ReleasesPage>` | `ReleasesPageSchema.parse` | Phase 05: lazy TTL-cached GitHub releases + remote/local tags + source manifest version |
| `load_repository_collaboration` | `async` (`spawn_blocking`) | `repoId, page?, forceRemote?` | `StudioResult<CollaborationPage>` | `CollaborationPageSchema.parse` | Phase 05: lazy TTL-cached open GitHub issues and pull requests |
| `inspect_template_workspace` | `async` (`spawn_blocking`) | `includeRemote?: bool, forceRefresh?: bool` | `StudioResult<TemplateWorkspaceSnapshot>` | `TemplateWorkspaceSnapshotSchema.parse` | Phase 06: fingerprint-cached read-only Template discovery (firmware, protocol, UI variants, manifests, commands, relationships, docs/tests, `MOD-0007` diagnostics); `includeRemote` defaults `false` (0 GitHub calls) |
| `open_template_path` | `async` (`spawn_blocking`) | `relativePath: String, editor: bool` | `StudioResult<()>` | none | Phase 06: strictly contained VS Code / File Explorer opener inside Template root; rejects `..`, symlinks/junctions, and sensitive files (`.env*`, `*.key`, `*.pem`, `device-keys.json`, `wifi_config.rs`) |
| `inspect_cli_workspace` | `async` (`spawn_blocking`) | `includeRemote?: bool, forceRefresh?: bool` | `StudioResult<CliManagementSnapshot>` | `CliManagementSnapshotSchema.parse` | Phase 07: bounded read-only CLI executable probe (`--version`/`help`, legacy + clap v4), local `pinora_cli` source contract inspection (subcommands, providers, version alignment), dual registry (`esp_rust_projects.json` + `projects.json`), redacted `config.json`, and `MOD-0007` compatibility diagnostics; `includeRemote` defaults `false` (0 GitHub calls) |
| `open_cli_path` | `async` (`spawn_blocking`) | `scope: "source"\|"registry"\|"config"\|"executable", relativePath: String, editor: bool` | `StudioResult<()>` | none | Phase 07: strictly contained VS Code / File Explorer opener across verified CLI locations; rejects `..`, symlinks/junctions, and sensitive files |
| `inspect_project_detail` | `async` (`spawn_blocking`) | `key: String, forceRefresh?: bool` | `StudioResult<ProjectDetailSnapshot>` | `ProjectDetailSnapshotSchema.parse` | Phase 08: lazy fingerprint-cached deep project inspection (components, `pinora.toml`, configs, dev commands, diagnostics, read-only local Git, command-specific CLI operation gating); 0 eager startup calls |
| `get_project_creation_options` | `async` (`spawn_blocking`) | none | `StudioResult<ProjectCreationOptions>` | `ProjectCreationOptionsSchema.parse` | Phase 08: lazy read-only CLI creation capability probe + redacted CLI `config.json` profiles & named sources |
| `preview_project_creation` | `async` (`spawn_blocking`) | `request: ProjectCreationPreviewRequest` | `StudioResult<ProjectCreationPreview>` | `ProjectCreationPreviewSchema.parse` | Phase 08: non-mutating expected creation plan (`is_dry_run = false`), structured CLI arg vector, overwrite protection, provider rule validation |
| `open_project_subpath` | `async` (`spawn_blocking`) | `key: String, relativePath: String, editor: bool` | `StudioResult<()>` | none | Phase 08: strictly contained VS Code / File Explorer opener inside a verified project root reusing `safe_resolve_within` (blocks `..`, symlinks/junctions, secret files) |
| `open_project_remote_url` | `async` (`spawn_blocking`) | `key: String, url: String` | `StudioResult<()>` | none | Phase 08 (`M-0021`): separate validated HTTPS trust boundary matching only the selected project's own verified local Git remotes; never weakens core-repo `validate_github_url` |
| `inspect_studio_info` | `async` (`spawn_blocking`) | `includeRemote?: bool, forceRemote?: bool` | `StudioResult<StudioInfoSnapshot>` | `StudioInfoSnapshotSchema.parse` | Phase 09: embedded build metadata, running vs source version alignment, Studio repo & on-demand GitHub releases/tags, cached ecosystem health (`not_inspected` when uncached), read-only storage & migration status; 0 eager startup calls |
| `preview_diagnostic_report` | `async` (`spawn_blocking`) | `format: "markdown"\|"json", includeLocalPaths: bool` | `StudioResult<DiagnosticExportPreview>` | `DiagnosticExportPreviewSchema.parse` | Phase 09: generates redacted diagnostic report preview (scrubs tokens/credentials/env/user notes; redacts home paths as `<HOME>` unless opted in) |
| `export_diagnostic_report` | `async` (`spawn_blocking`) | `format: "markdown"\|"json", includeLocalPaths: bool` | `StudioResult<Option<String>>` | TS `string \| null` | Phase 09: opens native save dialog via `tauri-plugin-dialog` and writes the redacted Markdown or JSON report |
| `open_studio_path` | `async` (`spawn_blocking`) | `scope: "source"\|"storage"\|"legacy"\|"logs", relativePath: String, editor: bool` | `StudioResult<()>` | none | Phase 09: strictly contained VS Code / File Explorer opener inside verified Studio source, storage, legacy, or logs directory (`safe_resolve_within`) |

### 3.3 Tauri Events

| Event Name | Direction | Payload | Purpose |
| --- | --- | --- | --- |
| `studio-operation-updated` | Backend → Frontend | `OperationEventPayload { kind: "created"\|"progress"\|"stopping"\|"completed"\|"failed"\|"cancelled", operation: Operation }` | Primary typed event carrying authoritative `Operation` snapshot; validated by `OperationEventPayloadSchema` and merged via `upsertOperation` in `OperationsContext` |
| `studio-workspace-changed` | Backend → Frontend | `WorkspaceChangedPayload { reason: "operation_finished"\|"settings_saved"\|"metadata_saved"\|"catalog_updated", project_key?: string }` | Triggers targeted `refresh()` in `WorkspaceContext` |
| `studio-operation` *(legacy)* | Backend → Frontend | `id: String` | Retained fallback listener in `OperationsContext` for backward compatibility |
| `studio-close-blocked` | Backend → Frontend | `message: String` | Emitted when window close is intercepted while an operation is active; surfaced via `WorkspaceContext` notice |

### 3.4 CLI Structured Progress Protocol (Stdout NDJSON)
- **Verified in:** `pinora_cli/src/progress.rs`, `src-tauri/src/services/jobs.rs`, `src/services/schemas.ts`
- **Fields:** `{ task: string, stage: "Started"|"Step"|"Finished"|"Failed"|"Complete", message: string, detail?: string | null, step: u64, total: u64 }`
- **Semantics:** Non-JSON stdout lines are retained as raw log lines; `total == 0` renders indeterminate progress; process exit status (not `Finished` event) is authoritative for completion.

## 4. Tauri Capabilities & Security Contract
- **`src-tauri/capabilities/default.json`:** Main window permits only `core:default`, `dialog:allow-open`, and `clipboard-manager:allow-write-text`.
- **`src-tauri/tauri.conf.json`:** Explicit production CSP (`default-src 'self'; script-src 'self'; ...; connect-src ipc: http://ipc.localhost; object-src 'none'; frame-src 'none'`).
- **Phase 05 verification:** All GitHub REST API requests execute strictly inside the Rust backend (`ureq` v3.4.1 in `src-tauri/src/services/github.rs`). WebView CSP remains locked down (`connect-src ipc: http://ipc.localhost`), optional `PINORA_GITHUB_TOKEN`/`GITHUB_TOKEN` stays backend-only and is never serialized to IPC or logs, and external links are strictly allowlisted via `open_external_url`.
