# Pinora Studio — Current Architecture Overview

Last verified: 2026-12-06 (Phase 09 Complete)  
Active branch: `feature/studio-modernization`  
Backend modernization completed in Phase 02 (`0f25b4d`..`22eee65`); frontend modernization completed in Phase 03 (`9dd503a`..`fe86911`); stabilization completed in Phase 04 (`c1a5240`..`b507d1d`); Repository Intelligence completed in Phase 05 (`a71b5d7`..`be34434`); Template Workspace completed in Phase 06 (`6eee9e1`..`7d5e33b`); CLI Management completed in Phase 07 (`cea2730`..`c03c524`); Project Management completed in Phase 08 (`47b6b1e`..`7f550f2`); Studio Self-Management, `MOD-0017` migration, and route-level code splitting completed in Phase 09 (`a7847ee`..`0c41525`).

## 1. High-Level System Architecture

```mermaid
flowchart LR
    subgraph Frontend["React 19 + TypeScript + Vite (src/) — Modernized Phases 03–09"]
        Shell["app/{App,navigation,shell} (StudioRoute Registry + Ctrl+4 Repos + Ctrl+5 Template + Ctrl+6 CLI + Ctrl+7 Studio, React.lazy + RouteErrorBoundary)"]
        State["state/{Workspace,Operations,RunnerStatus,Repositories,Template,Cli,StudioInfo}Context (Event-Driven, Lazy Ecosystem Loads)"]
        Services["services/{bridge,schemas,repositories,template,cli,projects,studio,version} (Typed Tauri IPC, Zod Schemas, StudioCommandError)"]
        Pages["pages/{projects,activity,repositories,template,cli,studio,settings} + components/common (Route-Split Feature Modules)"]
        Styles["styles/{index,tokens,repositories,template,cli,studio,...} (16 Modular Pure-CSS Files)"]
    end

    subgraph Backend["Tauri 2 + Rust (src-tauri/src/) — Modernized Phases 02 & 05–09"]
        Main["main.rs (--studio-worker dispatch or run()) + build.rs (deterministic PINORA_BUILD_* metadata)"]
        Lib["lib.rs (bootstrap, legacy identifier migration, Backend w/ Repository, Template, Cli, Project & Studio Managers)"]
        Cmd["commands/{workspace,operations,tools,repositories,template,cli,projects,studio}.rs (36 thin async/sync IPC handlers)"]
        ErrCfg["error.rs (StudioError) + config.rs (paths, RuntimeCapabilities)"]
        Store["store.rs (Schema v1 JSON, atomic replace + .bak + lock + FileStamp cache)"]
        Svc["services/{registry,discovery,workspace,jobs,process_tree,tools,git,github,repositories,template/*,cli/*,projects/*,studio/*}"]
        Models["models.rs + repo_models.rs + template_models.rs + cli_models.rs + project_models.rs + studio_models.rs"]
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
| `build.rs` | 210+ | Preserves Windows Common Controls v6 manifest (`D-0009`) and emits deterministic `PINORA_BUILD_*` compile-time metadata (`SOURCE_DATE_EPOCH` UTC ISO-8601, Git SHA/branch/dirty, profile, target, rustc, `tauri.conf.json` identifier) | Complete Phase 09 build provenance |
| `studio_models.rs` | 154 | Typed DTOs for embedded build metadata, version alignment, Studio releases/tags, ecosystem health (`not_inspected`), storage/migration diagnostics, and redacted export preview | Complete Phase 09 Studio Self-Management models |
| `services/studio/{mod,build_info,migration,storage,diagnostics}.rs` | 5 files | `StudioManager`, deterministic compile-time metadata reader, atomic non-destructive `com.adeun.pinora_studio` -> `com.adeun.pinora-studio` migration w/ `.migrated-from-legacy` fingerprint receipt, read-only storage diagnostics, cached ecosystem health, and Markdown/JSON redacted report export | Complete Phase 09 Studio Self-Management domain |
| `commands/studio.rs` | 137 | 4 thin async `spawn_blocking` IPC commands (`inspect_studio_info`, `preview_diagnostic_report`, `export_diagnostic_report`, `open_studio_path`) | Stable (36 commands total) |
| `tests.rs` + `tests/{process_runner,stabilization_workflows,repository_intelligence,template_workspace,cli_management,project_management,studio_self_management}.rs` | 8 suites | 39 deterministic Rust tests (15 unit + 3 worker + 7 stabilization + 3 repository intelligence + 3 Template workspace + 3 CLI management + 3 Project management + 2 Studio self-management/14 migration scenarios) + 4 opt-in live read-only tests | Ready for Phase 10 Final Integration |

## 3. React/TypeScript Frontend (`src/` — Post-Phase 09)

All TypeScript/TSX modules remain cleanly modularized with zero new npm dependencies added in Phases 05–09, styling spans 16 modular pure-CSS files under `src/styles/`, and secondary views/dialogs are route-level code-split (`378.85 kB` initial JS / `115.94 kB` gzip; 0 Vite chunk warnings).

| Module Group | Files | Responsibility | Integration Readiness (Phase 10) |
| --- | ---: | --- | --- |
| `src/main.tsx`, `src/app/App.tsx` | 2 | React root mount + `StudioProviders` / `AppShell` composition | Stable |
| `src/app/navigation/` (`routes.ts`, `useShortcuts.ts`) | 2 | Centralized typed `StudioRoute` registry (`portfolio`, `favorites`, `activity`, `repositories`, `repository`, `template`, `cli`, `studio`, `settings`), breadcrumbs, `Ctrl+K` / `Ctrl+1..7` / `Ctrl+,` shortcuts | Complete ecosystem route set |
| `src/app/shell/` (`AppShell`, `Sidebar`, `Topbar`, `CommandPalette`) | 4 | Application layout chrome, `React.lazy` + `<Suspense>` + `RouteErrorBoundary` code splitting across 9 secondary routes/dialogs, scroll reset on navigation (`MOD-0015`), collection switcher, notices, searchable command modal | Stable |
| `src/state/` (`StudioProviders`, `WorkspaceContext`, `OperationsContext`, `RepositoriesContext`, `TemplateContext`, `CliContext`, `StudioInfoContext`, `syncHelpers`, `index`) | 9 | Event-driven state layer; zero idle polling; active-only 2.5s reconciliation; debounced focus `workspace_fingerprint`; isolated lazy-loaded ecosystem & Studio info contexts (0 eager startup calls) | Stable |
| `src/services/` (`bridge.ts`, `schemas.ts`, `repositories.ts`, `template.ts`, `cli.ts`, `projects.ts`, `studio.ts`, `version.ts`) | 8 | Typed Tauri `invoke` wrapper (`parseBridgeError`), Zod schemas, domain bridges & helpers, `executableDialogOptions(platform)`, version authority | Stable |
| `src/components/common/` (10 components + barrel) | 11 | `StatusBadge`, `CountPill`, `StatTile`, `ErrorBox`, `CopyPath`, `RunProgress`, `StudioDialog`, `EmptyState`, `PageHeader`, `RouteErrorBoundary` | Shared across all views |
| `src/pages/projects/` (8 files) & `workspace/` (8 files) | 16 | `PortfolioPage` (schema/UI/health filters), lazy `CreateProjectDialog` (`create/{CreateModeSection,CreationPreviewPanel}`), lazy `ProjectWorkspacePage` (6 tabs) | Complete Phase 08 modernized Project Management |
| `src/pages/repositories/` (10 files) | 10 | Lazy `RepositoriesPage`, `RepositoryCard`, lazy `RepositoryDetailPage` (7 tabs) | Stable |
| `src/pages/template/` (9 files) | 9 | Lazy `TemplatePage` + read-only Template Workspace tabs | Stable |
| `src/pages/cli/` (9 files) | 9 | Lazy `CliPage` + read-only CLI Management tabs | Stable |
| `src/pages/studio/` (7 files) | 7 | Lazy `StudioPage` (`StudioOverview`, `BuildAndVersionsTab`, `EcosystemHealthTab`, `StorageMigrationTab`, `DiagnosticsExportTab`, `StudioReleasesTab`) | Complete Phase 09 Studio Self-Management workspace |
| `src/pages/activity/` (`ActivityPage`, `ActivityDock`) | 2 | Lazy `ActivityPage` + eager persistent bottom `ActivityDock` | Stable |
| `src/pages/settings/` (`SettingsPage`) | 1 | Lazy draft-synchronized preferences with external merge/conflict banner (`MOD-0008`), `Reset`, platform-aware CLI browser | Stable |
| `src/theme/useTheme.ts` + `src/styles/` (16 CSS files) | 17 | Dark/light/system theme sync + modular pure CSS (`tokens.css` preserving stone/charcoal + sage palette, plus `repositories.css`, `template.css`, `cli.css`, `studio.css`) | Stable |

## 4. Final Integration Readiness (Phase 10 Preview)

With all core modernization phases (Phases 02–04) and ecosystem workspaces (Phases 05–09) complete, Phase 10 focuses strictly on final cross-workspace integration, end-to-end polish, documentation consolidation, and release-readiness verification.
