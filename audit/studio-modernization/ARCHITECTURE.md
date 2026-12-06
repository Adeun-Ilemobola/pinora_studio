# Pinora Studio — Current Architecture Overview

Last verified: 2026-12-06 (Phase 01)  
Baseline commits: `b37949f` (historical audit docs) & `ebcfdb5` (pre-modernization application working tree)  
Target modernization architecture plans: [Phase 01 Backend & Frontend Plans](phases/phase-01-architecture-assessment/BACKEND_AND_FRONTEND_PLANS.md)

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

    subgraph Backend["Tauri 2 + Rust (src-tauri/src/)"]
        Main["main.rs (--studio-worker dispatch or run())"]
        Lib["lib.rs (11 #[tauri::command] handlers + Backend state)"]
        Disc["discovery.rs (CLI registry + project/part/module inspection)"]
        Store["store.rs (Schema v1 JSON, atomic replace + .bak + lock)"]
        Jobs["jobs.rs + process_tree.rs (Serialized CLI runner + Win32 Job Object)"]
        Tools["tools.rs (CLI/tool discovery, help preflight, VS Code / Explorer launch)"]
        Models["models.rs (Shared serde structs)"]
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
    Bridge <-->|"Tauri IPC + Events"| Lib
    Lib --> Disc
    Lib --> Store
    Lib --> Jobs
    Lib --> Tools
    Disc --> Reg
    Disc --> Projects
    Store --> StudioData
    Jobs -->|"Win32 Job Object"| CLI
    CLI --> Projects
```

## 2. Rust Backend Modules (`src-tauri/src/`)

| Module | Lines | Responsibility | Current Architectural Strengths | Current Gaps / Phase 01–02 Targets |
| --- | ---: | --- | --- | --- |
| `main.rs` | 8 | Process entry + `--studio-worker` pre-Tauri dispatch | Clean separation of worker subprocess mode | Keep minimal |
| `lib.rs` | 275 | Tauri app bootstrap, close-guard, and 11 IPC handlers | Thin-ish handlers, single log plugin, explicit close prevention during active jobs | All errors are opaque `String`; inline orchestration/export formatting in handlers; unused `tauri-plugin-opener` dep in `Cargo.toml` |
| `models.rs` | 169 | All DTOs & persisted store structs | Concise, single source of serde types | Stringly-typed enums (`status`, `kind`, `action`, `theme`, `view`) rather than Rust enums |
| `discovery.rs` | 308 | Registry path resolution, ancestor discovery, project inspection, module & justfile detection, name validation | Solid UUID/root verification, duplicate detection, UNC path display normalization | Hardcoded 10-entry `FAMILIES` table; assumes Tauri `UI/package.json` only (no GPUI / `pinora.toml` awareness); mixed responsibilities |
| `store.rs` | 127 | Schema v1 persistence, atomic write, `.bak`, `studio.lock`, validation | Fail-closed corruption handling, deterministic bounds checks | Plain `String` errors; synchronous blocking I/O |
| `jobs.rs` | 486 | Serialized job queue, `RunnerLease`, worker handshake, dual stdout/stderr readers, NDJSON progress parsing, history persistence | Strong process supervision, bounded logs, exit-beats-Finished semantics | Large file with very long single-line expressions (up to 545 chars); combines argument preparation, execution, progress parsing, and persistence |
| `process_tree.rs` | 86 | Windows Job Object (`KILL_ON_JOB_CLOSE`) attachment, termination, active count | Clean OS boundary; intentional non-Windows stub | Well-scoped |
| `tools.rs` | 202 | Program lookup, CLI `--version`/`help` preflight, VS Code & file manager launch | Argument-based process spawn (no `cmd /C`), 5s diagnostic timeout | **Hardcoded personal fallback path** `C:/Dev/Pinora/pinora_cli/target/debug/pinora.exe` at line 48; synchronous `thread::sleep` polling in `capture()` |
| `tests.rs` | 501 | 11 unit + process-supervision integration tests | Thorough coverage of registry, store, validation, streams, leases, cancellation | Hardcodes `../test/build/native/debug/pinora_studio.exe` for worker path |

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
