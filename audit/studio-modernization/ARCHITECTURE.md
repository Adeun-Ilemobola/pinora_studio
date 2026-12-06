# Pinora Studio — Current Architecture Overview

Last verified: 2026-12-06 (Phase 02 Complete)  
Active branch: `feature/studio-modernization`  
Backend modernization completed (`0f25b4d`..`22eee65`); frontend modernization scheduled for Phase 03 ([Phase 01 Backend & Frontend Plans](phases/phase-01-architecture-assessment/BACKEND_AND_FRONTEND_PLANS.md)).

## 1. High-Level System Architecture

```mermaid
flowchart LR
    subgraph Frontend["React 19 + TypeScript + Vite (src/)"]
        App["App.tsx (Shell, State Routing, Command Dialog)"]
        Hook["lib/use-workspace.ts (WorkspaceController, Event Sub + 850ms Poll)"]
        Bridge["lib/bridge.ts + lib/workspace.ts (Tauri IPC + Zod Schemas)"]
        Views["components/studio/* (Portfolio, ProjectWorkspace, Activity, Settings, CreateProject)"]
        CSS["App.css (3,524 lines / 3,045 non-empty, hand-written tokens + styles)"]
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

    Views --> Hook
    App --> Views
    App --> Hook
    Hook --> Bridge
    Bridge <-->|"Tauri IPC + Typed Events"| Cmd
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

## 3. React/TypeScript Frontend (`src/`)

| File | Lines | Max Line Len | Responsibility | Current Gaps / Phase 01 & 03 Targets |
| --- | ---: | ---: | --- | --- |
| `main.tsx` | 4 | 121 | React root mount | Clean |
| `App.tsx` | 103 | 750 | Shell layout, local-state routing (`Page`), theme class sync, `Ctrl+K` command palette | State-based routing with no dedicated navigation module; heavily compressed single-line JSX |
| `lib/workspace.ts` | 156 | 131 | Zod schemas, domain types, name validation, progress/duration/status helpers | Cleanest frontend module; keep and extend |
| `lib/bridge.ts` | 94 | 159 | Typed Tauri `invoke` + dialog + clipboard wrapper | Good boundary; `forget_catalog` exposed here but unused in UI |
| `lib/use-workspace.ts` | 125 | 130 | Long-lived workspace state, Tauri event listener lifecycle, 850ms polling fallback | Always-on 850ms `setInterval` polls `list_operations` even when no job is running (triggers backend disk read of `studio.json` every 850ms!) |
| `lib/version.ts` | 2 | 45 | Re-exports `version` from `package.json` | Expand in Phase 09 with build/repo metadata |
| `components/studio/Portfolio.tsx` | 94 | 1,217 | Project list/grid, search/filter/sort, summary strip, aside notes | Compressed multi-element single lines; mixed summary/list/card markup |
| `components/studio/ProjectWorkspace.tsx` | 148 | 1,368 | 4-tab project view (Architecture, Source families, Project plan, Identity & origin) + workflows | Largest TSX file (15.5 KB); 4 views stuffed into one component with 1,368-char lines |
| `components/studio/CreateProject.tsx` | 104 | 632 | Modal dialog for remote/local project scaffolding + live run status | Compressed JSX; resets cleanly? (verify in Phase 04) |
| `components/studio/Activity.tsx` | 49 | 2,025 | Run list, operation inspector, log filter/follow, stop/export, bottom `ActivityDock` | Extremely compressed lines (2,025 chars); `navigator.userAgent.includes("Windows")` platform check |
| `components/studio/Settings.tsx` | 84 | 2,109 | Preferences form, theme selector, toolchain diagnostics, store path display | Compressed 2,109-char line; `draft` state not synced if external settings change |
| `components/studio/Primitives.tsx` | 67 | 435 | Shared badges/pills/tiles/error/copy/progress controls | Clean concept, compressed formatting |
| `components/studio/StudioDialog.tsx` | 20 | 513 | Radix Dialog wrapper | Thin and clean |
| `App.css` | 3,524 (3,045 non-empty) | 237 | Entire application design system, tokens, layout, responsive rules | 62 KB monolith with 13 well-bounded sections and almost zero dead classes; does not use Tailwind despite `@tailwindcss/vite` being active in `vite.config.ts` |
| `components/ui/*` (15 files), `theme-provider.tsx`, `lib/utils.ts`, `assets/react.svg` | ~1,200 | — | Legacy shadcn/ui components from pre-Nov-5 app | **0 active imports** in the running Studio app; drags ~12 unused npm dependencies into `package.json` |

## 4. Ecosystem Expansion Target (Phases 05–09 Preview)

To evolve Studio into the centralized Pinora development platform while keeping the codebase readable and maintainable:
- **Backend (Phase 02 + 05–09):** Introduce typed error enums and modular service domains (`config`, `workspace`, `projects`, `jobs`, `tools`, `git`, `github`, `template`, `cli`, `studio_info`) keeping Tauri command wrappers thin.
- **Frontend (Phase 03 + 05–09):** Adopt the clear domain/page/component separation seen in `Pinora_Templat/UI_GPUI/src/` (`app/`, `pages/`, `components/`, `services/`, `state/`, `theme/`) adapted idiomatically to React + TypeScript, adding dedicated views for **Repositories**, **Template**, **CLI**, **Projects**, **Activity**, **Settings**, and **About / Studio Info**.
