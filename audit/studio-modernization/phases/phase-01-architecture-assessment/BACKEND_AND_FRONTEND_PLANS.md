# Phase 01 — Rust Backend & React Frontend Modernization Plans

Date: 2026-12-06  
Design principle: **Simple, flat, readable, and incrementally expandable.** Avoid unnecessary trait abstractions, DI frameworks, or deeply nested directory trees. Preserve every working safety invariant.

---

## Part A — Rust Backend Modernization Plan (Phase 02 Foundation → Phases 05–09 Expansion)

### 1. Target Module Layout (`src-tauri/src/`)

```text
src-tauri/src/
  main.rs                 # Minimal binary entry + --studio-worker pre-Tauri dispatch (unchanged)
  lib.rs                  # App bootstrap, Backend state wiring, window close guard, command registration
  error.rs                # Typed StudioError enum (code, message, detail) serializable across Tauri IPC
  config.rs               # Path normalization (strip \\?\), platform helpers, workspace/store/registry path resolution
  models.rs               # Core domain DTOs & strongly-typed enums (ThemeMode, ViewMode, ProjectStatus, JobStatus, etc.)
  store.rs                # Preserved atomic schema-v1 persistence (.bak, studio.lock, fail-closed) + mtime read cache
  services/
    mod.rs
    registry.rs           # Read-only CLI esp_rust_projects.json reader & ancestor root resolution
    discovery.rs          # Project inspection (.pinora/project_config.json, provenance, parts, justfile, pinora.toml-ready)
    workspace.rs          # Workspace aggregation, import/forget catalog, metadata persistence, fingerprint check
    jobs.rs               # Serialized job runner, RunnerLease, worker handshake, dual readers, NDJSON progress, history
    process_tree.rs       # Preserved Win32 Job Object whole-tree supervision (unchanged core logic)
    tools.rs              # Native CLI/toolchain discovery (NO personal path fallback!), safe argv VS Code / Explorer / URL opener
    # Added only when their phase arrives (not stubbed early in Phase 02):
    # git.rs              # Phase 05: read-only local git inspection (branch, status, ahead/behind, log, tags)
    # github.rs           # Phase 05: cached, rate-limit-aware GitHub API client (offline safe)
    # template.rs         # Phase 06: dynamic Pinora_Templat inspection (Firmware, protocol, UI, UI_GPUI, docs, audit, etc.)
    # cli_manager.rs      # Phase 07: deep CLI command/version/registry health diagnostics
    # studio_info.rs      # Phase 09: embedded build info, version policy, local checkout inspection
  commands/
    mod.rs
    workspace.rs          # load_workspace, workspace_fingerprint, save_settings, save_metadata, import_project, forget_catalog
    operations.rs         # start_operation, list_operations, stop_operation, export_operation
    tools.rs              # tool_diagnostics, open_project_location, runtime_capabilities
```

> **Anti-overengineering rule:** Do **not** create stub modules for Phases 05–09 during Phase 02. Only establish the clean `services/` + `commands/` + `error.rs` + `config.rs` foundation in Phase 02, then add each ecosystem service module in its dedicated phase.

### 2. Application State (`Backend`)
```rust
pub struct Backend {
    pub store: Arc<store::Store>,
    pub jobs: Arc<jobs::Jobs>,
    pub capabilities: RuntimeCapabilities,
}
```
- `RuntimeCapabilities { supports_tree_stop: cfg!(windows), platform: std::env::consts::OS }` eliminates fragile `navigator.userAgent` checks in the frontend (`MOD-0011`).
- In Phase 05, add `pub repo_cache: Arc<RwLock<RepoCache>>` cleanly onto `Backend` without touching `Store` or `Jobs`.

### 3. Structured Error Contract (`error.rs`)
Replace opaque `Result<T, String>` with a concise `StudioError` that serializes as structured JSON for Tauri IPC:
```rust
#[derive(Debug, Clone, Serialize)]
pub struct ErrorPayload {
    pub code: &'static str,       // e.g. "validation", "busy", "not_found", "store_corrupt", "registry_error", "cli_incompatible", "io", "process", "internal"
    pub message: String,          // Human-readable actionable message
    pub detail: Option<String>,   // Optional underlying OS/parse detail
}
```
- `StudioError` implements `serde::Serialize` (emitting `ErrorPayload`) so Tauri commands return `Result<T, StudioError>` directly.
- Frontend `bridge.ts` adds a 10-line `formatBridgeError(err)` helper that gracefully handles both structured `ErrorPayload` objects and fallback strings (preserving backward compatibility with synthetic tests).

### 4. Preserved Safety Guarantees & Targeted Phase 02 Fixes
- **Preserve untouched in behavior:**
  - `store.rs` atomic temp + `sync_all` + rename + `studio.json.bak` + `studio.lock` + fail-closed `schema_version != 1`.
  - `process_tree.rs` Win32 `CreateJobObjectW` + `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` + handshake-before-spawn via `--studio-worker`.
  - `RunnerLease` (`studio.runner.lock`) global job serialization.
  - Strict read-only policy for `esp_rust_projects.json` (Studio never writes to it).
  - Narrow `capabilities/default.json` and strict production CSP in `tauri.conf.json`.
- **Concrete Phase 02 improvements:**
  1. **Fix Windows `\\?\` path launch bug (`MOD-0010`):** Use `config::display_path(&canonical)` before passing paths to `Code.exe -- <path>` and `explorer.exe <path>`.
  2. **Remove personal fallback path (`MOD-0002`):** Remove `C:/Dev/Pinora/pinora_cli/target/debug/pinora.exe` from `tools.rs:48`; rely purely on configured `settings.cli_path` or `PATH` lookup, with clear actionable diagnostic text if not found or incompatible.
  3. **In-memory `Store` read cache (`MOD-0006`):** Cache `(Option<FileStamp>, StudioStore)` behind `Store`'s existing `Mutex`, re-reading from disk only when `(modified_time, byte_len)` changes or after `Store::update()`.
  4. **Async non-blocking commands (`MOD-0013`):** Convert `load_workspace`, `save_settings`, `save_metadata`, `import_project`, `forget_catalog`, `list_operations`, and `open_project_location` to `async fn` delegating blocking I/O to `tauri::async_runtime::spawn_blocking`.
  5. **Richer operation events (`MOD-0006`):** Emit `"studio-operation-updated"` carrying the `Operation` snapshot on start, every ~150ms during streaming, and on terminal exit, plus `"studio-operation-finished"` on completion so the frontend needs zero idle polling.
  6. **Strongly-typed enums in `models.rs`:** Replace raw string fields for closed sets (`ThemeMode`, `ViewMode`, `TaskStatus`, `ProjectKind`, `ProjectStatus`, `OperationStatus`, `ProgressStage`, `WorkflowAction`) using `#[serde(rename_all = "kebab-case")]` / exact wire compatibility with existing `studio.json` and Zod schemas.
  7. **Bounded Job Object settle wait (`jobs.rs:422-425`):** Cap post-exit `while tree.active()? > 0` wait to a generous bound (e.g., 10s) and log a structured diagnostic instead of potentially deadlocking forever if an external kernel handle lingers.
  8. **Cross-platform path equality (`MOD-0014`):** Use `config::location_key(&path)` consistently across `discovery.rs` and `import_project`.
  9. **Path containment helper (`config.rs`):** Validate all opened/inspected paths against explicitly configured roots (registered/cataloged project roots, configured template root, configured repo roots) before executing any filesystem read or external opener.
  10. **Remove unused `tauri-plugin-opener`** from `src-tauri/Cargo.toml`.

---

## Part B — React & TypeScript Frontend Modernization Plan (Phase 03 Foundation → Phases 05–09 Expansion)

### 1. Architectural Principles Translated from `Pinora_Templat/UI_GPUI/src/`

Studied `UI_GPUI/src/{lib.rs, app/mod.rs, app/shell.rs, state/mod.rs, settings/mod.rs, theme/mod.rs}` read-only. The following principles transfer cleanly to React + TypeScript **without** copying GPUI mechanics or migrating away from React:

| GPUI Reference Pattern (`UI_GPUI/src/`) | Idiomatic React + TypeScript Translation (`pinora_studio/src/`) |
| --- | --- |
| `app/mod.rs`: Single `Route` enum owning `id`, `title`, `breadcrumb`, `shortcut_hint` + central keyboard shortcut registry (`Ctrl+1..N`, `Ctrl+,`, `Ctrl+B`) | `src/app/routes.ts`: Typed `StudioRoute` union + `NAV_ITEMS` metadata table driving sidebar, topbar breadcrumbs, command palette, and global shortcuts from **one** source of truth |
| `app/shell.rs`: Dedicated `AppShell` composition root (sidebar, topbar, scrollable content outlet, bottom status/activity dock) | `src/app/AppShell.tsx` + `Sidebar.tsx` + `Topbar.tsx` + `CommandPalette.tsx` — keeps `App.tsx` under ~40 lines |
| `state/mod.rs`: Clean separation of long-lived app state, bounded logs, and command dispatch with explicit error fields | Split React contexts: `WorkspaceProvider` (projects, settings, metadata, refresh) + `OperationsProvider` (runs, active job, event listener, active-only fallback) so log ticks never re-render unrelated pages |
| `theme/mod.rs`: Two-axis theme orchestration (`AppearanceMode` + semantic token mapping) applied atomically | `src/theme/useTheme.ts` synchronizing `dark`/`light`/`system` + `prefers-color-scheme` with semantic CSS variables in `src/styles/tokens.css` |
| `pages/` + `components/` separation: Each screen owns its layout; reusable cards/badges/controls live in `components/` | `src/pages/{portfolio,project,activity,settings}/` + `src/components/common/` (ready for Phase 05–09 `pages/{repositories,template,cli,about}/`) |
| `settings/mod.rs`: Explicit validation/sanitization & isolated test store support | `SettingsPage` syncs cleanly with `workspace.store.settings` via explicit `dirty` tracking so external updates never silently overwrite edits |

### 2. Target Frontend Directory Structure (`src/`)

```text
src/
  main.tsx                    # React mount + provider composition
  App.tsx                     # Thin root assembling providers + AppShell + modals (~35 lines)
  app/
    routes.ts                 # StudioRoute type, nav metadata, breadcrumbs, shortcut map
    AppShell.tsx              # Shell chrome (Sidebar, Topbar, main region, ActivityDock)
    Sidebar.tsx               # Brand, command trigger, primary nav, collections, footer
    Topbar.tsx                # Breadcrumbs, refresh action, local badge, command trigger
    CommandPalette.tsx        # Ctrl+K searchable navigation & action modal
    useShortcuts.ts           # Global keyboard shortcut listener (Ctrl+K, Ctrl+1..N, Ctrl+,)
  components/
    common/
      StatusBadge.tsx         # Semantic status indicator (icon + label)
      CountPill.tsx           # Summary count pill
      StatTile.tsx            # Summary status tile
      ErrorBox.tsx            # Accessible role="alert" error banner with optional Retry
      CopyPath.tsx            # Monospace path display + clipboard copy + sr-only feedback
      RunProgress.tsx         # Determinate / indeterminate progress bar
      StudioDialog.tsx        # Accessible Radix Dialog shell
      EmptyState.tsx          # Standardized empty-state card
      PageHeader.tsx          # Consistent eyebrow + H1 + subtitle + action slot
  pages/
    portfolio/
      PortfolioPage.tsx       # Portfolio view orchestrator
      PortfolioToolbar.tsx    # Search, filter, sort, grid/list switcher
      ProjectCard.tsx         # Individual project tile/row card
      PortfolioAside.tsx      # Pinora stack note + recent workbench activity
      WorkbenchDrawing.tsx    # Empty-state vector illustration
    project/
      ProjectWorkspacePage.tsx # Header, copy path, tabs, error banner
      ArchitectureTab.tsx     # Interactive part map + part inspector + last op
      WorkflowPanel.tsx       # Allowlisted build/check/test/dev launcher
      SourcesTab.tsx          # Source family search + grid
      PlanTab.tsx             # Notes, collection, tags, task list with Save plan
      IdentityTab.tsx         # Identity, provenance, versions (+ forget_catalog in Phase 04)
    activity/
      ActivityPage.tsx        # Run history list + operation inspector + log viewer
      ActivityDock.tsx        # Persistent bottom status bar
    settings/
      SettingsPage.tsx        # Preferences form + Toolchain diagnostics + Store info
    create/
      CreateProjectDialog.tsx # Scoped creation form (resets cleanly on reopen!)
    # Future phases plug in cleanly without touching existing pages:
    # repositories/           # Phase 05: Repository Intelligence
    # template/               # Phase 06: Template Workspace
    # cli/                    # Phase 07: CLI Management
    # about/                  # Phase 09: Studio Self-Management
  services/
    bridge.ts                 # Typed Tauri invoke wrapper + structured error parser
    schemas.ts                # Zod schemas & domain helpers (split from workspace.ts)
    version.ts                # Studio version authority (expanded in Phase 09)
  state/
    WorkspaceContext.tsx      # Projects, settings, metadata, explicit + focus-debounced refresh
    OperationsContext.tsx     # Runs, Tauri event subscription, active-only reconciliation timer
  theme/
    useTheme.ts               # Appearance mode application & system media listener
  styles/
    index.css                 # Ordered CSS entrypoint importing all modular sheets
    tokens.css                # Font imports + Light (stone) & Dark (charcoal/sage) tokens
    base.css                  # Reset, typography, scrollbars, focus rings, sr-only
    controls.css              # Buttons, inputs, selects, badges, pills, tiles, copy-path, error-box
    shell.css                 # App shell, sidebar, topbar, main content, activity dock
    portfolio.css             # Portfolio grid/list, cards, toolbar, empty drawing, aside
    project-workspace.css     # Project header, tabs, architecture map, workflows, sources, plan, identity
    activity.css              # Run list, operation inspector, terminal log viewer
    settings.css              # Settings form, theme picker, toolchain diagnostics, storage note
    dialogs.css               # StudioDialog, CreateProject modal, CommandPalette
    responsive.css            # Keyframes, media queries (1600/1250/1050/900/640px), reduced-motion
```

### 3. Plan to Eliminate Minified-Style Single-Line JSX
- Every refactored TSX file in Phase 03 must follow standard readable multi-line formatting (2-space indent, max ~100-char soft line wrap, explicit prop interfaces, clear JSX nesting).
- Split `ProjectWorkspace.tsx` (15.5 KB, 1,368-char lines) into 6 focused files of ~80–150 lines each.
- Split `App.tsx` (750-char lines) into `AppShell`, `Sidebar`, `Topbar`, `CommandPalette`, and `routes.ts`.
- Reformat `Portfolio`, `Activity`, `Settings`, `CreateProject`, `Primitives`, and `StudioDialog` into clean multi-line TSX.
- Add a lightweight formatting/readability check (or ESLint/Prettier evaluation in Phase 03/04 if justified without dependency bloat; note `tsc --noEmit` + readable review already catch syntax/type issues).

### 4. `App.css` Decomposition Strategy (3,524 Lines → 10 Focused Files)
Because `src/App.css` is already cleanly divided into 13 labeled sections with almost zero dead selectors:
1. Extract each section 1:1 into `src/styles/<section>.css` preserving **exact** token values (`--bg: #efece4` / `#090a09`, `--accent: #485c36` / `#b9cba3`, etc.), spacing scales, radii, shadows, and media queries so visual identity does not regress.
2. Consolidate the few repeated selectors found in Phase 01 (`.connection` appears 5×, `.portfolio-layout` 4×, `.architecture-node` 4×, `.sidebar` 3× — largely split across base rules and responsive breakpoints) into their owning feature sheet + `responsive.css`.
3. Remove unused `@tailwindcss/vite` from `vite.config.ts` so Vite processes pure modern CSS directly with zero Tailwind scan overhead.
4. Keep `src/styles/index.css` as the single import from `src/main.tsx`.
