# Phase 01 — Studio Architecture & Runtime Performance Assessment

Date: 2026-12-06  
Baseline commits: `b37949f` (historical audit docs), `ebcfdb5` (pre-modernization application working tree)

## 1. Detailed Assessment Across 14 Architectural Dimensions

### 1.1 Rust Module Responsibilities (`src-tauri/src/`)
- **Current state:** 8 production files (`main.rs` 8L, `lib.rs` 275L, `models.rs` 169L, `store.rs` 127L, `discovery.rs` 308L, `jobs.rs` 486L, `process_tree.rs` 86L, `tools.rs` 202L) + `tests.rs` (501L).
- **Strengths:** Clean `--studio-worker` dispatch in `main.rs`; strong Win32 Job Object encapsulation in `process_tree.rs`; solid fail-closed atomic persistence in `store.rs`.
- **Concrete problems:**
  - `discovery.rs` (308L) conflates 5 concerns: CLI registry I/O (`registry_path`, `read_registry`), path normalization (`display`), project inspection (`inspect`, `config`), hardcoded module/justfile detection (`FAMILIES`, `justfile` line scan), and project-name validation (`name_error`).
  - `jobs.rs` (486L) combines CLI argument validation/construction (`prepare`, 85L), cross-process locking (`RunnerLease`), worker bootstrap (`worker_main`), subprocess streaming & Job Object supervision (`execute`, 125L), NDJSON progress parsing (`parse_progress`), and history persistence (`persist`). Contains compressed 545-char match arms (`jobs.rs:279-280`).
  - `tools.rs` (202L) hardcodes personal machine path `C:/Dev/Pinora/pinora_cli/target/debug/pinora.exe` at line 48 (`MOD-0002`).
- **Correction & Phase:** Split cleanly along domain service boundaries in **Phase 02** (see [BACKEND_AND_FRONTEND_PLANS.md](BACKEND_AND_FRONTEND_PLANS.md)).

### 1.2 Tauri Command Organization (`src-tauri/src/lib.rs`)
- **Current state:** All 11 `#[tauri::command]` functions live inline in `lib.rs:16-220`.
- **Concrete problems:**
  - **Main-thread blocking (`MOD-0013`):** 8 of 11 commands (`load_workspace`, `save_settings`, `save_metadata`, `import_project`, `forget_catalog`, `list_operations`, `stop_operation`, `open_project_location`) are synchronous `fn` handlers, executing filesystem walks (`discovery::load`), `fs::canonicalize`, and `fs::read`/`write` directly on the Tauri IPC dispatch thread instead of `async fn` + `spawn_blocking`.
  - **Business logic inside IPC handlers:** `import_project` (`lib.rs:54-82`), `save_metadata` (`lib.rs:31-52`), `open_project_location` (`lib.rs:145-175`), and `export_operation` (`lib.rs:177-220` — formats export text inline) embed validation, deduplication, and formatting directly inside command handlers.
  - **Unwired command (`MOD-0008`):** `forget_catalog` (`lib.rs:84-98`) is implemented and exposed in `bridge.ts:52-57` with no UI caller anywhere.
- **Correction & Phase:** Move business logic into domain services and keep thin async Tauri wrappers in `src-tauri/src/commands/` (**Phase 02**); wire `forget_catalog` in the UI (**Phase 04**).

### 1.3 Application State Ownership
- **Backend (`lib.rs:12-15`):** `Backend` holds only `Arc<Store>` and `Arc<Jobs>`. There is no in-memory config/cache state, no service container for future read-only Git/GitHub/Template caches, and no runtime capability metadata struct.
- **Frontend (`src/lib/use-workspace.ts`, `src/App.tsx`):**
  - `useWorkspace()` centralizes `workspace`, `runs`, `error`, `loading`, `ready`, `starting`, `notice`, and passes the entire `WorkspaceController` object down as prop `controller={c}` to every page. Any `runs` update forces a full tree re-render from `App` down.
  - `Settings.tsx:13-18` copies `c.workspace?.store.settings` into local `useState` once on mount and never reconciles external updates or late initial load (`MOD-0008`).
  - `CreateProject.tsx:21-29, 101` stays mounted in `App.tsx:91` and never resets `runId` when reopened; after one successful project creation, `run?.status === "succeeded"` **permanently disables the submit button** for the rest of the session (`MOD-0012`).
- **Correction & Phase:** Introduce focused backend state/caches in **Phase 02**; split frontend state contexts (`WorkspaceContext`, `OperationsContext`, `ThemeContext`) and fix `CreateProject`/`Settings` state lifecycles in **Phase 03**.

### 1.4 Persistence and Configuration (`src-tauri/src/store.rs`, `models.rs`)
- **Strengths:** Schema-v1 `studio.json` with atomic write (`temp` + `sync_all` + `rename`), `.bak` previous-good copy, `studio.lock` cross-instance exclusion, strict field-limit validation (`validate()`), and fail-closed unknown schema rejection.
- **Concrete problems:**
  - Every `Store::read()` hits disk (`fs::read` + `serde_json::from_slice` + `validate()`) even for repeated read-only calls (`list_operations`, `save_metadata`, `open_project_location`, `tool_diagnostics`).
  - `Settings` (`models.rs:17-22`) lacks centralized configuration fields needed for Phases 05–09 (optional local repository paths for `Pinora_Templat`, `pinora_cli`, `pinora_studio`; GitHub cache preferences). Because `Settings` uses `#[serde(default)]`, new optional fields can be added safely while staying schema-v1 compatible.
  - Hardcoded fallback CLI path in `tools.rs:48` bypasses centralized configuration.
- **Correction & Phase:** Add lightweight in-memory mtime-checked read cache in `Store` and centralize app config resolution in `config.rs` (**Phase 02**), preserving atomic writes, `.bak`, and fail-closed validation untouched.

### 1.5 Process Management (`src-tauri/src/jobs.rs`, `process_tree.rs`)
- **Strengths:** Handshake-before-spawn via `--studio-worker` prevents descendants escaping the Windows Job Object (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`); `RunnerLease` (`studio.runner.lock`) prevents cross-instance CLI races on Windows `C:/p/<hash>` targets; concurrent bounded stdout/stderr readers (`4 KiB` chunk cap, `400`-line ring buffer) prevent pipe deadlocks; process exit code overrides `Finished` progress event; close/exit guards protect active jobs (`lib.rs:257-272`).
- **Concrete problems:**
  - `jobs.rs:422-425` has an unbounded `while tree.active()? > 0` spin-wait after exit (if a kernel handle were ever held externally by antivirus/debugger, this worker thread could block indefinitely holding `RunnerLease` and `active`). Adding a bounded safety timeout (e.g., 10s with diagnostic warning) hardens shutdown without breaking normal zero-member confirmation.
  - `jobs.rs:372-375` uses `Vec::remove(0)` (O(N) shift on every line past 400); replacing `logs` with `VecDeque` internally or ring buffer avoids shifting while preserving JSON array serialization.
  - `tools.rs:52-97` (`capture()`) spawns two threads and sleeps in a 25ms loop up to 5s for synchronous diagnostic calls; acceptable for short CLI probes, and should stay strictly off the main IPC thread.
- **Correction & Phase:** Split `jobs.rs` into `jobs/prepare.rs`, `jobs/runner.rs`, `jobs/progress.rs`, `jobs/lease.rs` and add bounded teardown safety in **Phase 02** while preserving Win32 Job Object semantics.

### 1.6 Error Handling (`src-tauri/src/*.rs` & `src/lib/bridge.ts`)
- **Current state:** Every Rust function and Tauri command returns `Result<T, String>`. Frontend catches `unknown` and runs `String(e)`.
- **Concrete problems:**
  - No distinction between recoverable user errors (validation, busy runner, missing CLI), filesystem/permission errors, corrupt store/registry errors, and external tool/network errors (critical once Git/GitHub offline failures arrive in Phase 05).
  - Error formatting is inconsistent across modules (some include file paths, some omit context).
- **Correction & Phase:** Introduce a concise, serializable `StudioError` enum (`code`, `message`, optional `detail`) with `thiserror` (already in `Cargo.lock`!) in **Phase 02**, and a typed frontend `parseBridgeError()` helper in `bridge.ts` (**Phase 03**).

### 1.7 Frontend Navigation (`src/App.tsx`)
- **Current state:** `type Page = "portfolio" | "favorites" | "project" | "activity" | "settings" | "group"` in `App.tsx:15`, rendered via a nested 4-level ternary at `App.tsx:88`.
- **Concrete problems:**
  - Cannot scale cleanly to the 5 new views required by Phases 05–09 (`Repositories`, `Template`, `CLI`, `About / Studio Info`, expanded `Projects`).
  - Navigation metadata (titles, breadcrumbs, icons, shortcuts, command-palette actions) is duplicated across sidebar (`App.tsx:79`), topbar (`App.tsx:86`), and command dialog (`App.tsx:92-101`).
  - No keyboard shortcuts for direct view switching (`Ctrl+1..N`, `Ctrl+,`) despite `Ctrl+K` existing.
- **Correction & Phase:** Introduce centralized typed route definitions (`src/app/routes.ts`) and dedicated `AppShell` + `CommandPalette` in **Phase 03** (modeled on `Pinora_Templat/UI_GPUI/src/app/`).

### 1.8 Frontend Component Responsibilities & Readability
- **Current state:** Every active component file contains severely compressed single-line JSX:
  - `Settings.tsx`: 84 lines, max line length **2,109 chars** (entire page JSX on line 62–83).
  - `Activity.tsx`: 49 lines, max line length **2,025 chars** (entire page JSX on line 33–39).
  - `ProjectWorkspace.tsx`: 148 lines, 15.5 KB, max line length **1,368 chars** (4 unrelated tabs + workflow sidebar + header in one component).
  - `Portfolio.tsx`: 94 lines, max line length **1,217 chars**.
  - `App.tsx`: 103 lines, max line length **750 chars**.
  - `CreateProject.tsx`: 104 lines, max line length **632 chars**.
  - `StudioDialog.tsx`: 20 lines, max line length **513 chars**.
- **Impact:** Effectively unmaintainable for a human developer reading diffs or modifying markup without an AI reformatter.
- **Correction & Phase:** Format all TSX into clean, standard multi-line JSX and split `ProjectWorkspace.tsx`, `App.tsx`, `Portfolio.tsx`, and `Settings.tsx` into cohesive components in **Phase 03**.

### 1.9 Shared Components (`src/components/studio/Primitives.tsx`, `StudioDialog.tsx`, `src/components/ui/*`)
- **Current state:** Active shared primitives (`Status`, `CountPill`, `StatTile`, `ErrorBox`, `CopyPath`, `RunProgress`, `StudioDialog`) live in 2 small files, while 15 legacy shadcn components in `src/components/ui/*` sit completely unused (see [DEAD_CODE_AND_DEPENDENCIES.md](DEAD_CODE_AND_DEPENDENCIES.md)).
- **Concrete gaps:** `EmptyState`, `PageHeader`, `SectionHeading`, `InfoCard` / `KeyValueList`, and `ExternalLinkButton` patterns are currently copy-pasted across pages and will be heavily needed in Phases 05–09.
- **Correction & Phase:** Consolidate shared primitives in `src/components/common/` and remove the 15 dead `src/components/ui/*` files in **Phase 03**.

### 1.10 Styling Architecture (`src/App.css`, `vite.config.ts`)
- **Current state:** `src/App.css` is **3,524 total lines (3,045 non-empty lines, 62.1 KB)** with 13 clearly commented sections (`Theme tokens` L7, `Base elements` L89, `Shared utilities and controls` L288, `Workspace summary` L652, `Shell` L737, `Page and section headings` L1126, `Portfolio` L1186, `Project workspace` L1730, `Activity` L2407, `Settings` L2707, `Dialogs` L2923, `Motion` L3169, `Responsive` L3203).
- **Important verified facts:**
  - Almost zero dead CSS classes (all 197 unique classes map cleanly to active TSX or dynamic `status-*`/`task-*`/`tone-*` class names).
  - Tailwind v4 (`@tailwindcss/vite`) is enabled in `vite.config.ts:11`, but `App.css` never imports Tailwind and zero utility classes exist in active TSX — adding build overhead for zero benefit.
  - Visual tokens in `App.css:14-87` (warm stone `#efece4` light / layered charcoal `#090a09` dark + soft sage `#485c36`/`#b9cba3`) represent the user's newer 2026-11-11 aesthetic pass and should be preserved as the design system baseline.
- **Correction & Phase:** Decompose `App.css` along its existing clean section boundaries into `src/styles/*.css` and remove unused Tailwind plugin in **Phase 03**.

### 1.11 IPC Contracts (`src-tauri/src/models.rs` ↔ `src/lib/workspace.ts` & `bridge.ts`)
- **Strengths:** Zod validates `load_workspace`, `list_operations`, `tool_diagnostics`, and `start_operation` responses at runtime (`bridge.ts:9-26`).
- **Concrete problems:**
  - `models.rs` uses plain `String` for closed enums (`status`, `kind`, `theme`, `view`, `action`, `stream`, `stage`), risking typos/drift between Rust and Zod enums (`workspace.ts:5-6, 12, 32`).
  - `save_settings` and `save_metadata` are not validated on input in `bridge.ts`, and `import_project` / `export_operation` skip Zod validation.
  - No explicit IPC contract tests verifying Rust `serde_json` output parses cleanly against TypeScript Zod schemas (can be added cleanly via golden fixture JSON tests in **Phase 02/03**).

### 1.12 Runtime Performance Assessment — Deep Dive on 850ms Unconditional Polling (`MOD-0006`)

#### Why Polling Was Originally Introduced
- Per `audit/documentation/ARCHITECTURE.md:45-47` and `src/lib/use-workspace.ts:67-69`, the 850ms `setInterval(() => { void refreshRuns(); }, 850)` was added as a fallback safety net in case a Tauri `"studio-operation"` event was missed during job streaming or completion.

#### What Actually Happens Today Every 850ms (Even When Completely Idle)
1. `use-workspace.ts:67-69` fires `refreshRuns()` unconditionally for the entire lifetime of the application (whenever `isTauri()` is true).
2. `bridge.runs()` invokes `list_operations` (`src-tauri/src/lib.rs:130-139`).
3. `list_operations` executes synchronously on the Tauri command thread and calls `state.store.read()?`.
4. `store.rs:20-23, 56-76` acquires `Store.lock`, performs a full `fs::read("studio.json")` from disk, parses JSON with `serde_json::from_slice`, validates every project metadata entry and task (`validate()`), iterates all history items, merges `jobs.snapshot()`, sorts, and serializes everything back to JS.
5. `bridge.ts:15` runs `OperationSchema.array().parse(...)` across every operation and retained log line.
6. `use-workspace.ts:37` calls `setRuns(next)` with a brand-new array reference, triggering a full React render of `App` and its active page subtree every 850ms forever.

#### What Data Actually Depends on Updates & How Each Should Propagate

| Data / Signal | Current Mechanism | Replacement Mechanism (Phase 02/03) |
| --- | --- | --- |
| Live operation progress & log lines | Backend emits `"studio-operation"` (ID only, throttled 150ms) + frontend polls `list_operations` every 850ms | Backend emits structured `"studio-operation-updated"` event carrying updated `Operation` (or revision + snapshot) on start, throttled ~150ms while running, and unconditionally on terminal exit; frontend updates in-memory `runs` map directly from event payload |
| Missed event recovery during active run | Unconditional 850ms `setInterval` forever | **Active-only** reconciliation timer (`2500ms`) that runs **only while `hasActiveRun === true`** and clears immediately when the active run finishes |
| Operation completion refreshing portfolio (e.g. `create`) | `refreshRuns` checks `terminal.current` set and calls `refresh()` | Backend emits explicit `"studio-operation-finished"` (with `action` + `project_key` + `status`); frontend refreshes workspace once on completion (only when `action === "create"` or project-mutating workflow finishes) |
| `list_operations` history reads | Disk `fs::read("studio.json")` on every call | In-memory cached `StudioStore` inside `Store` (invalidated automatically on `Store::update` or if file `(mtime, len)` changed on disk) |
| External changes to CLI `esp_rust_projects.json` or project files | Only refreshed on manual Refresh button or after an operation completes (never caught by 850ms polling anyway!) | Keep explicit Refresh button + add debounced `window` `focus` / `visibilitychange` check (≥ 3s cooldown) that calls a fast backend `workspace_fingerprint` / mtime check on `esp_rust_projects.json` + `studio.json`, triggering full `load_workspace` only when changed |
| React render isolation | Single `useWorkspace` hook returns `{ workspace, runs, ... }` causing full app re-renders | Separate `OperationsProvider` from `WorkspaceProvider` (or stable refs/selectors) and skip `setRuns` when snapshot revision is unchanged |

**Expected outcome:** Zero idle IPC calls, zero idle disk reads of `studio.json`, zero idle React re-renders, faster progress responsiveness (no extra IPC round-trip per event), and zero loss of reliability during active operations. *(Not implemented in Phase 01 — scheduled for Phases 02 & 03.)*

### 1.13 Testability
- **Current state:** 11 solid Rust tests in `src-tauri/src/tests.rs` + 5 frontend domain tests in `test/domain.test.ts` + version parity script `test/check-versions.cjs` + broken/non-portable `test/ui-smoke.cjs`.
- **Concrete problems:**
  - `tests.rs:313-314` hardcodes `../test/build/native/debug/pinora_studio.exe`, so plain `cargo test` fails unless the user manually ran `cargo build --target-dir test/build/native` first.
  - `test/ui-smoke.cjs:2,40` hardcodes a machine-specific Playwright path (`codex-runtimes`) and Chrome install path.
  - Zero frontend component/state tests and zero Rust↔TS IPC contract serialization tests.
- **Correction & Phase:** See [ECOSYSTEM_AND_TESTING.md](ECOSYSTEM_AND_TESTING.md) Section 2.

### 1.14 Platform Portability
- **Concrete problems found in Phase 01:**
  1. **Windows verbatim `\\?\` path bug (`MOD-0010`, `src-tauri/src/tools.rs:155, 173, 183`):** `open_location()` calls `fs::canonicalize(path)` and passes the raw `PathBuf` directly to `Code.exe -- <path>` and `explorer.exe <path>` without stripping Windows's `\\?\` prefix (`discovery::display(&path)`). On Windows, `explorer.exe` fails on `\\?\` verbatim paths (falling back to Quick Access/Documents instead of opening the directory), and `Code.exe` can mis-handle verbatim paths.
  2. **Hardcoded Windows CLI fallback (`MOD-0002`, `tools.rs:48`):** Hardcodes `C:/Dev/Pinora/pinora_cli/target/debug/pinora.exe`.
  3. **User-Agent OS sniffing (`MOD-0011`, `Activity.tsx:36`):** Uses `navigator.userAgent.includes("Windows")` to show/hide `"Stop process tree"` instead of querying backend capability (`supports_tree_stop`).
  4. **Inconsistent path case-sensitivity (`MOD-0014`, `lib.rs:65` vs `discovery.rs:212-215`):** `import_project` uses `eq_ignore_ascii_case` unconditionally (wrong on Linux), while `discovery.rs` properly gates lowercase normalization behind `#[cfg(windows)]`.
  5. **VS Code executable discovery (`tools.rs:156-170`):** On Windows, `find_program("code")` only checks `code.exe` (missing `code.cmd`), relying on `LOCALAPPDATA`/`ProgramFiles` `Code.exe`; on macOS, standard app bundle path `/Applications/Visual Studio Code.app/Contents/Resources/app/bin/code` is unchecked.
  6. **Dialog executable filter (`bridge.ts:87-90`):** `bridge.executable()` hardcodes `extensions: ["exe"]` on all platforms, preventing selecting a binary on macOS/Linux.
- **Correction & Phase:** Fix items 1, 2, 3 (backend side), 4, 5 in **Phase 02**; fix items 3 (frontend side) and 6 in **Phase 03**.
