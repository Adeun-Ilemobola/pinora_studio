# Phase 01 — Architecture Assessment & Modernization Plan

- **Phase ID:** Phase 01 (`phase-01-architecture-assessment`)
- **Date:** 2026-12-06
- **Status:** Complete (`5e92727b37c256924fe9cc7e6542c65181fdf8a2`)
- **Pre-modernization baseline commits:**
  - `b37949f514dafc5fea26ede59f92899dbd0905d8` — `docs(baseline): preserve pre-modernization 2026-11-05 audit records`
  - `ebcfdb543e35fb5c366ead5d6fb18d590f00da18` — `chore(baseline): preserve pre-modernization working tree`
- **Application version:** `0.1.0`

## 1. Objectives and Scope

1. Safely resolve `MOD-0001` by categorizing and committing the pre-existing uncommitted working tree into clean baseline commits predating this modernization program, without losing local files or pushing to GitHub.
2. Perform a concrete, file-referenced architecture assessment across Rust backend, React/TypeScript frontend, IPC contracts, styling, runtime performance, testability, and platform portability.
3. Audit all suspected dead code, legacy UI wrappers, assets, configuration files, npm packages, and Cargo crates with exact usage verification (no file deletions during Phase 01).
4. Design practical, maintainable backend and frontend target architectures (translating clean structural principles from `Pinora_Templat/UI_GPUI/src/` into React/TypeScript without migrating to GPUI).
5. Investigate and design a reliable event-driven replacement for the unconditional 850ms polling loop.
6. Document Studio ↔ CLI ↔ Template compatibility gaps and establish a practical testing strategy.
7. Produce a prioritized remediation roadmap with explicit acceptance criteria for Phases 02 and 03.

## 2. Phase 01 Assessment Package

| Document | Contents |
| --- | --- |
| [ARCHITECTURE_ASSESSMENT.md](ARCHITECTURE_ASSESSMENT.md) | 14-dimension architecture review, exact source citations, newly discovered runtime bugs (`MOD-0010`–`MOD-0014`), and full 850ms polling performance analysis & event-driven replacement design |
| [DEAD_CODE_AND_DEPENDENCIES.md](DEAD_CODE_AND_DEPENDENCIES.md) | Exhaustive verification & classification (`Required`, `Unused`, `Replaceable`, `Legacy but still referenced`, `Requires further investigation`) of every legacy file, asset, config, npm dependency, and Cargo crate, plus phased removal plan |
| [BACKEND_AND_FRONTEND_PLANS.md](BACKEND_AND_FRONTEND_PLANS.md) | Practical Rust backend service/error/async architecture plan and React/TypeScript frontend + CSS modularization plan informed by `UI_GPUI/src/` |
| [ECOSYSTEM_AND_TESTING.md](ECOSYSTEM_AND_TESTING.md) | Studio / CLI / Template compatibility matrix (`esp_rust_projects.json`, `.pinora/project_config.json`, `pinora.toml`, Tauri vs GPUI, naming collisions) and full testing & validation strategy |

## 3. Git Baseline Resolution Report (`MOD-0001`)

Before Phase 01, `pinora_studio` sat on `main` (`94631d5`) with 56 uncommitted modified, deleted, and untracked entries representing two prior waves of work (2026-11-05 audit remediation and 2026-11-10/11 visual styling pass).

### Inspection & Classification Performed
1. **Sensitive data scan:** Scanned all uncommitted text/config/source/audit files for tokens, keys, passwords, `.env`, Wi-Fi credentials, and personal emails. **Result:** Zero credentials or secrets found. Only three pre-existing local path references (`src-tauri/src/tools.rs:48`, `test/ui-smoke.cjs:2,40`, `README.md:18`) were found and remain tracked under `MOD-0002` for removal in Phases 02/04.
2. **Deletion verification:** Verified all 6 tracked deletions (`DrawerCreateForm.tsx`, `ProjectCard.tsx`, `ProjectDetailsDrawer.tsx`, `definition.ts`, `DashboardPage.tsx`, `routes.tsx`) were explicitly intentional replacements recorded in `audit/documentation/CLEANUP_LOG.md` and `AUDIT_REPORT.md`.
3. **Build artifact exclusion:** Confirmed `node_modules/`, `dist/`, `test/build/`, and `src-tauri/target/` remain ignored via `.gitignore` and `src-tauri/.gitignore`.
4. **Local tooling file exclusion:** Identified `.claude/launch.json` (181 bytes, local Claude preview config for `bun run dev` on port 1420) as machine/editor-specific tooling. **Preserved untouched on disk as untracked** — neither committed nor deleted.

### Categorized Baseline Commits Created
1. **`b37949f514dafc5fea26ede59f92899dbd0905d8`** — `docs(baseline): preserve pre-modernization 2026-11-05 audit records` (28 files: `audit/README.md`, `audit/documentation/*`, `audit/issues/*`, `release/README.md`).
2. **`ebcfdb543e35fb5c366ead5d6fb18d590f00da18`** — `chore(baseline): preserve pre-modernization working tree` (63 files: `.gitignore`, `README.md`, `index.html`, `package.json`, `vite.config.ts`, `public/pinora.svg`, `src-tauri/*`, `src/*`, 6 superseded file deletions, and `test/*`).

Both commit messages explicitly document that these changes **predate** this modernization program. `Pinora_Templat` and `pinora_cli` were not modified; nothing was pushed to GitHub.

## 4. Prioritized Implementation Roadmap

| Priority | Item / Findings | Target Phase | Effort | Impact |
| --- | --- | --- | --- | --- |
| **P0** | Fix Windows `\\?\` verbatim path bug in `open_location` (`MOD-0010`), remove hardcoded personal CLI fallback path (`MOD-0002`), introduce typed `StudioError` & structured Rust service modules (`MOD-0005`), move blocking IPC commands off main thread (`MOD-0013`), cache store reads for `list_operations` (`MOD-0006`), fix `import_project` case-sensitivity (`MOD-0014`), emit explicit `capabilities` (`MOD-0011`), remove unused `tauri-plugin-opener` (`MOD-0003`), move process runner tests to `src-tauri/tests/` | **Phase 02** | Medium–High | High (reliability, portability, backend foundation for Phases 05–09) |
| **P0** | Fix `CreateProject` stale `runId` blocking second creation (`MOD-0012`), fix `Settings` stale `draft` sync (`MOD-0008`), replace unconditional 850ms polling with event-driven updates + active-only fallback (`MOD-0006`) | **Phase 03** | Medium | High (real user-facing bugs & idle CPU/disk elimination) |
| **P1** | Reorganize frontend into `src/{app,pages,components,services,state,theme,styles}` modeled on `UI_GPUI/src/` principles; eliminate minified single-line JSX across all Studio components; split `ProjectWorkspace.tsx` into 4 focused subviews; decompose 3,524-line `App.css` into 10 modular stylesheets preserving current visual palette | **Phase 03** | High | High (human readability, maintainability, foundation for Phases 05–09) |
| **P1** | Remove verified dead legacy code (`src/components/ui/*`, `theme-provider.tsx`, `lib/utils.ts`, `react.svg`, `tauri.svg`, `vite.svg`, `components.json`) and unused npm deps (Tailwind v4 plugin, shadcn/unused libs, 3 unused fonts, `@tauri-apps/plugin-log`, `@tauri-apps/plugin-opener`) | **Phase 03** | Low–Medium | Medium (smaller install, faster builds, zero dead code confusion) |
| **P1** | Wire `forget_catalog` in Project workspace UI (`MOD-0008`), remove hardcoded `codex-runtimes`/Chrome paths from `test/ui-smoke.cjs` (`MOD-0002`), validate all existing workflows live (startup, discovery, create, open VS Code/Explorer, build, progress, navigation, settings, errors) | **Phase 04** | Medium | High (verified stable checkpoint before ecosystem expansion) |
| **P2** | Implement read-only local Git + cached GitHub Repository Intelligence service & UI for `pinora_studio`, `Pinora_Templat`, and `pinora_cli` | **Phase 05** | High | High (core platform capability) |
| **P2** | Implement dynamic Template Workspace page (`Pinora_Templat` branch-aware detection of `Firmware_Templates/`, `protocol/`, `UI/`, `UI_GPUI/`, `docs/`, `audit/`, `tests/`, `release/`, `pinora.toml`, `justfile`) | **Phase 06** | Medium | High (solves `MOD-0007` template visibility) |
| **P2** | Implement dedicated CLI Management page (installed vs configured binary discovery, version/help diagnostics, registry health, verified command inventory, `UI_GPUI` compatibility notice) | **Phase 07** | Medium | High (solves `MOD-0007` CLI diagnostics) |
| **P2** | Upgrade Project Management (`pinora.toml` inspection, dynamic module/UI-variant detection, project Git status, project-scoped logs, clear separation of generated projects vs template repo) | **Phase 08** | Medium | High |
| **P3** | Implement About / Studio Self-Management page (running version, embedded build commit, local Studio checkout status, release info, ecosystem diagnostics, explicit distinction from `UI_GPUI`'s `pinora-studio`) | **Phase 09** | Low–Medium | Medium |
| **P3** | Full toolchain, regression, offline/error, and documentation validation pass | **Phase 10** | Medium | High |

## 5. Acceptance Criteria for Phase 02 & Phase 03

### Phase 02 — Rust Backend Modernization Acceptance Criteria
1. **Typed errors:** All `#[tauri::command]` handlers return `Result<T, StudioError>` serializing cleanly to structured JSON (`{ code, message, detail? }`) while preserving clear user-facing messages in the frontend.
2. **Modular service layout:** `src-tauri/src/` is organized into clear, readable modules (`error.rs`, `config.rs`, `models/`, `store/`, `services/{workspace,discovery,projects,jobs,process_tree,tools,fs_ops}.rs`, `commands/`) with thin Tauri handlers and no overengineered trait hierarchies.
3. **Preserved working guarantees:** Atomic `studio.json` persistence (`.bak`, `studio.lock`, fail-closed schema validation) and Win32 Job Object whole-tree supervision (`ProcessTree` + `RunnerLease`) remain intact and pass all existing behavioral tests.
4. **Specific bugs resolved:**
   - `open_location` strips Windows `\\?\` verbatim prefixes before launching VS Code or File Explorer (`MOD-0010`).
   - Hardcoded `C:/Dev/Pinora/pinora_cli/target/debug/pinora.exe` fallback removed from `tools.rs` (`MOD-0002`).
   - Backend reports explicit runtime capabilities (`supports_tree_stop`) instead of frontend UA sniffing (`MOD-0011`).
   - `list_operations` reads cached history in memory rather than calling `fs::read("studio.json")` on every invocation (`MOD-0006`).
   - Filesystem/discovery/persistence commands run via `spawn_blocking` rather than blocking Tauri's main command thread (`MOD-0013`).
   - `import_project` uses platform-appropriate path equality matching `discovery.rs` (`MOD-0014`).
   - `tauri-plugin-opener` removed from `Cargo.toml` (and `Cargo.lock` updated cleanly).
   - Process supervision tests live in `src-tauri/tests/` using `CARGO_BIN_EXE_pinora_studio` with no hardcoded `../test/build/native/...` path.
5. **Validation gates:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (all unit + integration tests pass), `bun run check:versions`, and frontend IPC compatibility verified with `bun test` and `tsc --noEmit`.

### Phase 03 — Frontend Modernization Acceptance Criteria
1. **Architecture & readability:** Frontend organized into `src/{app,pages,components,services,state,theme,styles}`; zero minified-style single-line JSX files (readable standard multi-line TSX formatting across all files); `ProjectWorkspace.tsx` decomposed into focused tab subcomponents (`ArchitectureTab`, `SourcesTab`, `PlanTab`, `IdentityTab`, `WorkflowPanel`).
2. **CSS modularization & visual fidelity:** 3,524-line `src/App.css` split into clean modular CSS files under `src/styles/` preserving the exact existing light (stone/off-white) and dark (charcoal/sage) visual tokens and responsive breakpoints (`1440x900`, `1280x800`, `800x600`, `640px`).
3. **Specific bugs & performance resolved:**
   - Unconditional 850ms `setInterval` removed (`MOD-0006`): zero idle IPC calls or React re-renders while idle; event-driven updates + active-only safety reconciliation during running operations + debounced focus/visibility or explicit workspace refresh.
   - `CreateProject` resets `runId`/form state cleanly when reopened so multiple projects can be created in one session (`MOD-0012`).
   - `Settings` synchronizes `draft` safely when `workspace.store.settings` loads or updates externally without clobbering unsaved edits (`MOD-0008`).
   - `Activity` uses backend capability flag (`supports_tree_stop`) rather than `navigator.userAgent` (`MOD-0011`).
4. **Dead code & dependency cleanup:** Verified unused legacy files (`src/components/ui/*`, `theme-provider.tsx`, `lib/utils.ts`, `react.svg`, `tauri.svg`, `vite.svg`, `components.json`) and verified unused npm dependencies removed cleanly; `vite.config.ts` drops unused `@tailwindcss/vite` plugin; `bun.lock` updated cleanly.
5. **Validation gates:** `bun x tsc --noEmit`, `bun test`, `bun run check:versions`, `bun run build` (no chunk-size regressions), and visual verification in the running desktop application (light & dark themes, multiple window sizes).

## 6. Verification Performed in Phase 01

- Re-verified post-baseline working-tree health (`git status --porcelain=v1` shows only excluded `.claude/launch.json` prior to Phase 01 doc commits).
- Re-ran automated scans for every npm dependency, Cargo crate, public/src asset, CSS section/selector/class, and secret/path pattern.
- Verified `Pinora_Templat/UI_GPUI/src/` and `pinora_cli/src/commands/create.rs` directly from source (read-only).
- No application source code (`src/` or `src-tauri/`) was modified in Phase 01, so the Phase 00 green test baseline (`5/5` Bun domain tests, `11/11` Rust tests, `0` TypeScript/Clippy/fmt errors) remains intact. Re-verified quick sanity check (`bun test`, `bun run check:versions`, `tsc --noEmit`, `cargo fmt --check`) before finalizing the Phase 01 checkpoint.

## 7. Outstanding Issues & Completion Status

- **Unresolved local file:** `.claude/launch.json` remains intentionally untracked and preserved on disk (excluded from baseline commits).
- **Host CLI availability:** Local compiled `pinora_cli/target/debug/pinora.exe` remains absent (read-only reference repo); installed `PATH` `pinora.exe` is an older incompatible binary (documented in [ECOSYSTEM_AND_TESTING.md](ECOSYSTEM_AND_TESTING.md)).
- **Phase 01 completion status:** Complete — deliverable commit `5e92727b37c256924fe9cc7e6542c65181fdf8a2` recorded in [COMMIT_HISTORY.md](../../COMMIT_HISTORY.md) and [STATUS.md](../../STATUS.md); stopped at Phase 01 checkpoint awaiting Phase 02 authorization.
