# Pinora Studio — Current Architecture Overview

Last verified: 2026-12-06 (Phase 03 Complete)  
Active branch: `feature/studio-modernization`  
Backend modernization completed in Phase 02 (`0f25b4d`..`22eee65`); frontend modernization completed in Phase 03 (`9dd503a`..`fe86911`).

## 1. High-Level System Architecture

```mermaid
flowchart LR
    subgraph Frontend["React 19 + TypeScript + Vite (src/) — Modernized in Phase 03"]
        Shell["app/{App,navigation,shell} (StudioRoute Registry, Shortcuts, Sidebar, Topbar, CommandPalette)"]
        State["state/{Workspace,Operations,RunnerStatus}Context (Event-Driven, Active-Only Fallback, Focus Fingerprint)"]
        Services["services/{bridge,schemas,version} (Typed Tauri IPC, Zod Schemas, StudioCommandError)"]
        Pages["pages/{projects,activity,settings} + components/common (Decomposed Feature Modules)"]
        Styles["styles/{index,tokens,...} (12 Modular Pure-CSS Files)"]
    end

    subgraph Backend["Tauri 2 + Rust (src-tauri/src/) — Modernized in Phase 02"]
        Main["main.rs (--studio-worker dispatch or run())"]
        Lib["lib.rs (80L bootstrap, Backend state, close guard)"]
        Cmd["commands/{workspace,operations,tools}.rs (13 thin async/sync IPC handlers)"]
        ErrCfg["error.rs (StudioError) + config.rs (paths, RuntimeCapabilities)"]
        Store["store.rs (Schema v1 JSON, atomic replace + .bak + lock + FileStamp cache)"]
        Svc["services/{registry,discovery,workspace,jobs,process_tree,tools}.rs"]
        Models["models.rs (DTOs + typed event payloads)"]
    end

    subgraph External["Host Filesystem & CLI"]
        Reg["esp_rust_projects.json (CLI-owned, read-only)"]
        StudioData["studio.json + .bak + locks (Studio-owned)"]
        CLI["pinora.exe (spawned via --studio-worker)"]
        Projects["Generated Pinora Projects / Local Folders"]
    end

    Pages --> State
    Shell --> Pages
    Shell --> State
    State --> Services
    Services <-->|"Tauri IPC + Typed Events"| Cmd
    Lib --> Cmd
    Cmd --> Svc
    Svc --> Store
    Svc --> ErrCfg
    Svc --> Reg
    Svc --> Projects
    Store --> StudioData
    Svc -->|"Win32 Job Object"| CLI
    CLI --> Projects
```

## 2. Rust Backend Modules (`src-tauri/src/` & `src-tauri/tests/` — Post-Phase 02)

| Module | Lines | Responsibility | Integration Readiness (Phases 05–09) |
| --- | ---: | --- | --- |
| `main.rs` | 9 | Process entry + `--studio-worker` pre-Tauri dispatch | Stable |
| `lib.rs` | 80 | Tauri app bootstrap, `Backend` state (`store`, `jobs`, `capabilities`), close guard, command registration | Add future service state fields (`repo_cache`) & command registrations cleanly here |
| `error.rs` | 118 | `ErrorCode` (14 categories) + serializable `StudioError` (`code`, `message`, optional `detail`) | Reused by all future Git, GitHub, Template, CLI, and Studio services |
| `config.rs` | 86 | `RuntimeCapabilities`, `registry_path`, `display_path`, `normalize_external_path` (strips Windows `\\?\`), platform `location_key`, `validate_project_name` | Extend with configured repo/template path resolution in Phases 05–06 |
| `models.rs` | 221 | Shared serde DTOs, `WorkspaceFingerprint`, extended `Diagnostics`, typed `OperationEventPayload` & `WorkspaceChangedPayload` | Extend with domain models per future phase |
| `store.rs` | 277 | Atomic schema-v1 `studio.json` (`.bak`, `studio.lock`, fail-closed) + `FileStamp` (`mtime + len`) read cache | Ready for backward-compatible additive settings (`#[serde(default)]`) |
| `commands/workspace.rs` | 101 | Thin async `spawn_blocking` handlers (`load_workspace`, `workspace_fingerprint`, `save_settings`, `save_metadata`, `import_project`, `forget_catalog`) emitting `"studio-workspace-changed"` | Stable |
| `commands/operations.rs` | 95 | Thin handlers (`start_operation`, `list_operations`, `stop_operation`, `export_operation`) | Stable |
| `commands/tools.rs` | 40 | Thin handlers (`tool_diagnostics`, `open_project_location`, `runtime_capabilities`) | Stable |
| `services/registry.rs` | 62 | Read-only CLI `esp_rust_projects.json` reader & ancestor root resolution | Reused by Phase 07 CLI Management & Phase 08 Projects |
| `services/discovery.rs` | 322 | Project inspection (`.pinora/project_config.json`, provenance, parts, justfile, source families) | Extend with `pinora.toml` + GPUI UI detection in Phases 06 & 08 |
| `services/workspace.rs` | 144 | Settings/metadata/catalog mutations, location resolution, lightweight `workspace_fingerprint` | Stable |
| `services/jobs.rs` | 748 | Serialized `Jobs` runner, `RunnerLease`, worker handshake, dual readers, `VecDeque` log ring, bounded 10s teardown settle, typed event emission, log export formatting | Preserves all process safety guarantees |
| `services/process_tree.rs` | 115 | Preserved Win32 Job Object (`KILL_ON_JOB_CLOSE`) whole-tree supervision | Preserved untouched in core OS contract |
| `services/tools.rs` | 407 | Portable CLI discovery (`settings` → `PINORA_CLI_PATH` → `PATH` → Cargo bin), separate discovery vs contract evaluation (detects legacy CLI), normalized external VS Code / File Explorer launching | Extend with allowlisted GitHub URL opener in Phase 05 & deeper CLI inspection in Phase 07 |
| `tests.rs` + `tests/process_runner.rs` | 606 + 229 | 15 fast Rust unit/contract tests + 3 portable Windows worker integration tests (`CARGO_BIN_EXE_pinora_studio`, temp-dir `Drop` cleanup) | Clean template for Phase 05–09 service tests |

## 3. React/TypeScript Frontend (`src/` — Post-Phase 03)

All 43 TypeScript/TSX modules are cleanly formatted (max line length **153 chars**, down from 2,109 chars), legacy shadcn/ui dead code and 18 unused npm packages are removed, and styling is split into 12 pure-CSS files under `src/styles/`.

| Module Group | Files | Responsibility | Integration Readiness (Phases 05–09) |
| --- | ---: | --- | --- |
| `src/main.tsx`, `src/app/App.tsx` | 2 | React root mount + `StudioProviders` / `AppShell` composition | Stable |
| `src/app/navigation/` (`routes.ts`, `useShortcuts.ts`) | 2 | Centralized typed `StudioRoute` registry, breadcrumbs, `Ctrl+K` / `Ctrl+1..3` / `Ctrl+,` shortcuts | Add future routes (`repositories`, `template`, `cli`, `studio-info`) in one registry |
| `src/app/shell/` (`AppShell`, `Sidebar`, `Topbar`, `CommandPalette`) | 4 | Application layout chrome, collection switcher, notices, searchable command modal | Renders primary nav automatically from `PRIMARY_NAV_ITEMS` |
| `src/state/` (`StudioProviders`, `WorkspaceContext`, `OperationsContext`, `syncHelpers`, `index`) | 5 | Event-driven state layer; zero idle polling; active-only 2.5s reconciliation; debounced focus `workspace_fingerprint`; `RunnerStatusContext` render isolation; pure testable sync helpers | Add domain hooks/contexts cleanly alongside existing providers |
| `src/services/` (`bridge.ts`, `schemas.ts`, `version.ts`) | 3 | Typed Tauri `invoke` wrapper (`parseBridgeError`), Zod schemas, `executableDialogOptions(platform)`, version authority | Extend with domain service wrappers (`repositories.ts`, `template.ts`, `cli.ts`) in Phases 05–09 |
| `src/components/common/` (9 components + barrel) | 10 | `StatusBadge`, `CountPill`, `StatTile`, `ErrorBox`, `CopyPath`, `RunProgress`, `StudioDialog`, `EmptyState`, `PageHeader` | Shared across all existing and future views |
| `src/pages/projects/` (6 files) & `workspace/` (6 files) | 12 | `PortfolioPage` (`Toolbar`, `ProjectCard`, `Aside`, `WorkbenchDrawing`), `CreateProjectDialog` (`MOD-0012` fixed), `ProjectWorkspacePage` (`ArchitectureTab`, `WorkflowPanel`, `SourcesTab`, `PlanTab`, `IdentityTab` with confirmed Studio catalog removal) | Cleanly extensible for Phase 08 project management features |
| `src/pages/activity/` (`ActivityPage`, `ActivityDock`) | 2 | Operation history, log stream filter/follow, capability-gated tree stop (`MOD-0011`), log export, persistent bottom dock | Stable |
| `src/pages/settings/` (`SettingsPage`) | 1 | Draft-synchronized preferences with external merge/conflict banner (`MOD-0008`), `Reset`, platform-aware CLI browser, `cli_source`/`outdated_cli` diagnostics | Extensible for repo/template configuration paths in Phases 05–06 |
| `src/theme/useTheme.ts` + `src/styles/` (12 CSS files) | 13 | Dark/light/system theme sync + modular pure CSS (`tokens.css` preserving stone/charcoal + sage palette, `base`, `controls`, `shell`, `headings`, `portfolio`, `project-workspace`, `activity`, `settings`, `dialogs`, `responsive`) | Add page stylesheets cleanly to `src/styles/index.css` |

## 4. Ecosystem Expansion Target (Phases 05–09 Preview)

With both backend (Phase 02) and frontend (Phase 03) modernized and ready for Phase 04 stabilization:
- **Backend (Phases 05–09):** Add domain service modules (`git`, `github`, `template`, `cli`, `studio_info`) under `src-tauri/src/services/` and thin async command handlers under `src-tauri/src/commands/`, reusing `StudioError` and `Store`.
- **Frontend (Phases 05–09):** Register new views (**Repositories**, **Template**, **CLI**, **About / Studio Info**) in `src/app/navigation/routes.ts`, add page modules under `src/pages/`, and reuse `src/components/common/` and `src/styles/tokens.css`.
