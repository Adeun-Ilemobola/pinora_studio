# Pinora Studio — Current Architecture Overview

Last verified: 2026-12-06 (Phase 08 Complete)  
Active branch: `feature/studio-modernization`  
Backend modernization completed in Phase 02 (`0f25b4d`..`22eee65`); frontend modernization completed in Phase 03 (`9dd503a`..`fe86911`); stabilization completed in Phase 04 (`c1a5240`..`b507d1d`); Repository Intelligence completed in Phase 05 (`a71b5d7`..`be34434`); Template Workspace completed in Phase 06 (`6eee9e1`..`7d5e33b`); CLI Management completed in Phase 07 (`cea2730`..`c03c524`); Project Management completed in Phase 08 (`47b6b1e`..`7f550f2`).

## 1. High-Level System Architecture

```mermaid
flowchart LR
    subgraph Frontend["React 19 + TypeScript + Vite (src/) — Modernized Phases 03–08"]
        Shell["app/{App,navigation,shell} (StudioRoute Registry + Ctrl+4 Repos + Ctrl+5 Template + Ctrl+6 CLI, Shortcuts, Sidebar, Topbar, CommandPalette)"]
        State["state/{Workspace,Operations,RunnerStatus,Repositories,Template,Cli}Context (Event-Driven, Lazy Ecosystem Loads)"]
        Services["services/{bridge,schemas,repositories,template,cli,projects,version} (Typed Tauri IPC, Zod Schemas, StudioCommandError)"]
        Pages["pages/{projects,activity,repositories,template,cli,settings} + components/common (Decomposed Feature Modules)"]
        Styles["styles/{index,tokens,repositories,template,cli,...} (15 Modular Pure-CSS Files)"]
    end

    subgraph Backend["Tauri 2 + Rust (src-tauri/src/) — Modernized Phases 02 & 05–08"]
        Main["main.rs (--studio-worker dispatch or run())"]
        Lib["lib.rs (bootstrap, Backend state w/ RepositoryManager, TemplateManager, CliManager & ProjectManager, close guard)"]
        Cmd["commands/{workspace,operations,tools,repositories,template,cli,projects}.rs (32 thin async/sync IPC handlers)"]
        ErrCfg["error.rs (StudioError) + config.rs (paths, RuntimeCapabilities)"]
        Store["store.rs (Schema v1 JSON, atomic replace + .bak + lock + FileStamp cache)"]
        Svc["services/{registry,discovery,workspace,jobs,process_tree,tools,git,github,repositories,template/*,cli/*,projects/*}"]
        Models["models.rs + repo_models.rs + template_models.rs + cli_models.rs + project_models.rs (DTOs + typed event payloads)"]
    end

    subgraph External["Host Filesystem, CLI & GitHub"]
        Reg["esp_rust_projects.json (CLI-owned, read-only)"]
        StudioData["studio.json + .bak + locks (Studio-owned)"]
        CLI["pinora.exe (spawned via --studio-worker)"]
        Projects["Generated Pinora Projects / Local Git Checkouts"]
        GitHub["GitHub REST API (HTTPS via Rust ureq, read-only)"]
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
    Svc -->|"HTTPS (strictly backend)"| GitHub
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
| `services/tools.rs` | 500+ | Portable CLI discovery, dual legacy + `clap 4.6.1` contract evaluation, normalized external VS Code / File Explorer launching, and allowlisted HTTPS GitHub URL opener (`validate_github_url` / `open_external_url`) | Stable; consumed by `jobs.rs` and `services/cli/` |
| `repo_models.rs` | 290+ | `CORE_REPOSITORIES` (`pinora_template`, `pinora_cli`, `pinora_studio`) and typed DTOs for local Git, GitHub remote, sync comparison, commit history/detail, Actions, Releases, and Issues/PRs | Reused across Phases 06–09 |
| `services/git.rs` | 640+ | Prompt-free strictly read-only local Git runner (`--no-optional-locks`, `-c core.quotepath=false`, 10s timeout, 2 MiB cap), porcelain v2 status, `for-each-ref`, paginated `log`, commit detail, source manifest version, pure local `rev-list` comparison | Reused by Template, CLI, and Studio views |
| `services/github.rs` | 620+ | Rust-backend GitHub REST client (`ureq` v3.4.1, HTTPS-only in prod), anonymous public access + optional backend-only token env var, rate-limit & `Link` header parsing, graceful offline/403/429/404 handling | Reused across ecosystem views |
| `services/repositories.rs` | 845 | `RepositoryManager`: bounded 3-thread concurrency, TTL in-memory cache with stale fallback & refresh generation guards, safe sibling discovery, honest sync states | Provides resolved repo paths to Phases 06–09 |
| `commands/repositories.rs` | 173 | 10 thin async `spawn_blocking` IPC commands (`list_repositories`, `refresh_repository`, `save_repository_path` [also invalidates Template cache], `open_repository_location`, `open_repository_url`, `load_repository_history`, `load_commit_detail`, `load_repository_actions`, `load_repository_releases`, `load_repository_collaboration`) | Stable |
| `template_models.rs` | 215 | Typed DTOs for Template workspace, `pinora.toml`, discovered components, firmware, protocol, UI variants, configs, dev commands, relationships, docs, tests, diagnostics | Reused by Phase 07/08 compatibility views |
| `services/template/{mod,manifests,discovery,commands_diag}.rs` | 4 files | `TemplateManager` (fingerprint cache + generation guard, reuses `RepositoryManager` offline), TOML/JSON parsers (`toml` v0.8.2), bounded dynamic discovery w/ symlink & junction blocking, `justfile` parser, `MOD-0007` diagnostics, strictly contained `open_template_path` | Reused in Phase 07 CLI compatibility & Phase 08 |
| `commands/template.rs` | 39 | 2 thin async `spawn_blocking` IPC commands (`inspect_template_workspace`, `open_template_path`) | Stable |
| `cli_models.rs` | 350+ | Typed DTOs for CLI executable probe, source contract inspection, version alignment, command catalog, dual registries, `config.json`, template providers, and `MOD-0007` diagnostics | Reused by Phase 08 Project Management & Phase 09 Diagnostics |
| `services/cli/{mod,executable,contracts,registry,configuration,compatibility}.rs` | 6 files | `CliManager` (bounded cache + generation guard, reuses `RepositoryManager` & `TemplateManager` offline), bounded executable probe (`5s` / `256 KiB`), dynamic `pinora_cli` source/provider parser, read-only dual registry (`esp_rust_projects.json` + `projects.json`), redacted `config.json` inspector, `MOD-0007` compatibility diagnostics, safe `open_cli_path` | Complete Phase 07 CLI Management domain |
| `commands/cli.rs` | 45 | 2 thin async `spawn_blocking` IPC commands (`inspect_cli_workspace`, `open_cli_path`) | Stable |
| `project_models.rs` | 190 | Typed DTOs for deep project detail, component inspection, project-specific Git, CLI operation gating, creation options, and creation preview | Complete Phase 08 Project Management models |
| `services/projects/{mod,components,git_info,operations}.rs` | 4 files | `ProjectManager` (fingerprint cache + generation guard), component inspection reusing Template parsers, read-only local Git info + separate remote URL trust boundary, command-specific CLI capability probe (`create --help`, `build --help`), operation gating, and creation preview/arg validation | Complete Phase 08 Project Management domain |
| `commands/projects.rs` | 75 | 5 thin async `spawn_blocking` IPC commands (`inspect_project_detail`, `get_project_creation_options`, `preview_project_creation`, `open_project_subpath`, `open_project_remote_url`) | Stable |
| `tests.rs` + `tests/{process_runner,stabilization_workflows,repository_intelligence,template_workspace,cli_management,project_management}.rs` | 7 suites | 37 deterministic Rust tests (15 unit + 3 worker + 7 stabilization + 3 repository intelligence + 3 Template workspace + 3 CLI management + 3 Project management w/ real native `.exe` fixture) + 4 opt-in live read-only verification tests | Clean template for Phase 09 tests |

## 3. React/TypeScript Frontend (`src/` — Post-Phase 08)

All TypeScript/TSX modules remain cleanly modularized with zero new npm dependencies added in Phases 05–08, and styling spans 15 modular pure-CSS files under `src/styles/`.

| Module Group | Files | Responsibility | Integration Readiness (Phase 09) |
| --- | ---: | --- | --- |
| `src/main.tsx`, `src/app/App.tsx` | 2 | React root mount + `StudioProviders` / `AppShell` composition | Stable |
| `src/app/navigation/` (`routes.ts`, `useShortcuts.ts`) | 2 | Centralized typed `StudioRoute` registry (`portfolio`, `favorites`, `activity`, `repositories`, `repository`, `template`, `cli`, `settings`), breadcrumbs, `Ctrl+K` / `Ctrl+1..6` / `Ctrl+,` shortcuts | Add future routes (`studio-info`) in one registry |
| `src/app/shell/` (`AppShell`, `Sidebar`, `Topbar`, `CommandPalette`) | 4 | Application layout chrome, scroll reset on navigation (`MOD-0015`), collection switcher, notices, searchable command modal, lazy `RepositoryDetailHost` | Renders primary nav automatically from `PRIMARY_NAV_ITEMS` |
| `src/state/` (`StudioProviders`, `WorkspaceContext`, `OperationsContext`, `RepositoriesContext`, `TemplateContext`, `CliContext`, `syncHelpers`, `index`) | 8 | Event-driven state layer; zero idle polling; active-only 2.5s reconciliation; debounced focus `workspace_fingerprint` (legacy + modern registries); isolated lazy-loaded ecosystem contexts (0 eager startup calls) | Add Studio info provider cleanly if needed |
| `src/services/` (`bridge.ts`, `schemas.ts`, `repositories.ts`, `template.ts`, `cli.ts`, `projects.ts`, `version.ts`) | 7 | Typed Tauri `invoke` wrapper (`parseBridgeError`), Zod schemas, domain bridges & helpers, `executableDialogOptions(platform)`, version authority | Extend with `studio.ts` in Phase 09 |
| `src/components/common/` (9 components + barrel) | 10 | `StatusBadge`, `CountPill`, `StatTile`, `ErrorBox`, `CopyPath`, `RunProgress`, `StudioDialog`, `EmptyState`, `PageHeader` | Shared across all existing and future views |
| `src/pages/projects/` (8 files) & `workspace/` (8 files) | 16 | `PortfolioPage` (schema/UI/health filters), `CreateProjectDialog` (`create/{CreateModeSection,CreationPreviewPanel}`), `ProjectWorkspacePage` (`ArchitectureTab`, `WorkflowPanel`, `ConfigCommandsTab`, `RepositoryTab`, `SourcesTab`, `PlanTab`, `IdentityTab`) | Complete Phase 08 modernized Project Management |
| `src/pages/repositories/` (10 files) | 10 | `RepositoriesPage`, `RepositoryCard`, `RepositoryDetailPage`, `RepositoryOverview`, `BranchesTab`, `HistoryTab`, `ChangesTab`, `ActionsTab`, `ReleasesTab`, `CollaborationTab` | Linked contextually from Template, CLI & future ecosystem views |
| `src/pages/template/` (9 files) | 9 | `TemplatePage`, `TemplateOverview`, `ComponentCard`, `ComponentsTab`, `ComponentDetail`, `ConfigurationTab`, `CommandsTab`, `DocumentationTab`, `TemplateDiagnostics` | Complete read-only Template Workspace |
| `src/pages/cli/` (9 files) | 9 | `CliPage`, `CliOverview`, `ExecutableStatus`, `CommandCatalog`, `CommandDetail`, `RegistryTab`, `ProvidersTab`, `ConfigurationTab`, `CompatibilityTab` | Complete read-only CLI Management workspace |
| `src/pages/activity/` (`ActivityPage`, `ActivityDock`) | 2 | Operation history, log stream filter/follow, capability-gated tree stop (`MOD-0011`), log export, persistent bottom dock | Stable |
| `src/pages/settings/` (`SettingsPage`) | 1 | Draft-synchronized preferences with external merge/conflict banner (`MOD-0008`), `Reset`, platform-aware CLI browser, `cli_source`/`outdated_cli` diagnostics | Extensible for additional ecosystem preferences |
| `src/theme/useTheme.ts` + `src/styles/` (15 CSS files) | 16 | Dark/light/system theme sync + modular pure CSS (`tokens.css` preserving stone/charcoal + sage palette, plus `repositories.css`, `template.css`, `cli.css`) | Add page stylesheets cleanly to `src/styles/index.css` |

## 4. Ecosystem Expansion Target (Phases 08–09 Preview)

With core modernization (Phases 02–04), Repository Intelligence (Phase 05), Template Workspace (Phase 06), and CLI Management (Phase 07) complete:
- **Backend (Phases 08–09):** Expand `services/discovery.rs` and `services/workspace.rs` for schema v2 `.pinora/project_config.json`, `projects.json`, and `pinora.toml` in Phase 08; add `studio_info` under `src-tauri/src/services/` in Phase 09 reusing `RepositoryManager`, `TemplateManager`, `CliManager`, `StudioError`, and `Store`.
- **Frontend (Phases 08–09):** Expand project workspace views in Phase 08; register **About / Studio Info** route in `src/app/navigation/routes.ts` in Phase 09.
