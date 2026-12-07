# Pinora Studio Modernization — Architecture Decisions

Last updated: 2026-12-06 (Phase 10 Final Integration Complete)  
Active branch: `feature/studio-modernization` (baseline `94631d5991f55f411e51d29b274c9e94d03ae3f0` preserved)

## Retained Decisions from Historical Audit (`audit/documentation/DECISIONS.md`)

The following architectural decisions from the 2026-11-05 audit were verified against the current implementation and are retained as foundational constraints unless explicitly superseded by a future phase decision:

| Historical ID | Retained Decision | Verification Status (Phase 00) | Notes for Modernization |
| --- | --- | --- | --- |
| D-0003 | Preserve executable CLI adapter; verify help tokens + version for diagnostics; user configures executable path; never rebuild/install the read-only CLI | Verified (`src-tauri/src/tools.rs`) | Remove personal hardcoded fallback path (`C:/Dev/Pinora/pinora_cli/target/debug/pinora.exe`) in Phase 02; broaden CLI inspection in Phase 07 |
| D-0004 | Read canonical CLI registry (`esp_rust_projects.json`); Studio never writes to it; Studio catalog imports remain Studio-only associations | Verified (`src-tauri/src/discovery.rs`, `lib.rs`) | Retain strictly in Phase 08; do not create a competing registry |
| D-0005 | Serialize CLI jobs globally because Windows `C:/p/<hash>` firmware targets are UUID-keyed and can overlap across copied paths | Verified (`src-tauri/src/jobs.rs`) | Keep serialized CLI execution; keep non-CLI read-only services (Git, GitHub, filesystem inspection) asynchronous and non-blocking |
| D-0006 | Versioned JSON `StudioStore` (`schema_version = 1`), atomic temp-file + rename + `.bak` backup, fail-closed on unknown schema/corruption | Verified (`src-tauri/src/store.rs`) | Retain fail-closed safety; if future phases extend settings/caches (e.g., template/CLI/repo paths), prefer additive backward-compatible optional fields (`#[serde(default)]`) or an explicit documented schema migrator |
| D-0007 | No physical flashing or fabricated device telemetry controls without verified port/device flow | Verified (`ProjectWorkspace.tsx`, `jobs.rs`) | Retain honest unsupported/deferred states; clearly separate source inspection from hardware state |
| D-0010 | Maintain cross-instance `studio.runner.lock` across job lifetime; never auto-delete potentially active crash-retained locks | Verified (`src-tauri/src/jobs.rs`) | Retain lock safety and document manual recovery clearly |
| D-0012 | `package.json` is the Studio UI version authority; `test/check-versions.cjs` verifies parity with `tauri.conf.json`, `Cargo.toml`, and `Cargo.lock` | Verified (`src/lib/version.ts`, `test/check-versions.cjs`) | Expand in Phase 09 to distinguish running build version, embedded build metadata, and local source checkout state |

### Historical Decisions Requiring Re-evaluation or Superseded Context

- **D-0002 (Workbench visual direction):** Partially superseded by the uncommitted 2026-11-10/11 visual pass (`src/App.css`, `Portfolio.tsx`, `Primitives.tsx`), which shifted the palette to warm stone/off-white (light) and layered charcoal/soft sage (dark) and expanded `App.css` to 3,045 lines. Preserve the user's current Pinora visual identity while refactoring CSS maintainability in Phase 03.
- **D-0008 (Native builds under `test/build/native`):** Still required by `src-tauri/src/tests.rs` (`runner()` hardcodes `../test/build/native/debug/pinora_studio.exe`). Review in Phase 02 so Rust process tests resolve the compiled worker binary cleanly without brittle hardcoded relative target assumptions.
- **D-0009 (Shared Common Controls v6 manifest in `src-tauri/build.rs`):** Retain; verified required on Windows for `rfd`/`tauri-plugin-dialog` linkage in both app and test binaries.

## New Modernization Program Decisions

### M-0001 — Preserve Pre-Existing Uncommitted Working Tree During Phase 00
- **Date:** 2026-12-06
- **Context:** At modernization start, `pinora_studio` sits at `HEAD = 94631d5` with 56 pre-existing uncommitted changes (the 2026-11-05 audit/rewrite and 2026-11-10/11 visual updates).
- **Decision:** Do not discard, reset, modify, or stage pre-existing uncommitted files in Phase 00. Stage only `audit/studio-modernization/` for Phase 00 checkpoints, and flag a clean baseline snapshot decision for the maintainer before Phase 02 code refactoring begins.
- **Consequences:** Phase 00 commits stay strictly isolated to modernization documentation while keeping all user work intact.

### M-0002 — Retain Existing Technology Stack (Tauri 2 + Rust + React 19 + TypeScript)
- **Date:** 2026-12-06
- **Context:** `Pinora_Templat` has an active `feature/ui-gpui-migration` branch introducing a native Rust GPUI desktop app (`UI_GPUI/`).
- **Decision:** Do NOT migrate Pinora Studio to GPUI. Keep Tauri 2, Rust, React, and TypeScript. Study `UI_GPUI/src/` (`app/`, `pages/`, `components/`, `services/`, `state/`, `theme/`) purely as an architectural organization reference for Phase 02/03 modularity.
- **Consequences:** Preserves working functionality and avoids rewrite risk while improving maintainability.

### M-0003 — Strict Read-Only Boundary for Reference Repositories
- **Date:** 2026-12-06
- **Context:** Local clones of `Pinora_Templat` (`C:\Dev\Pinora\Pinora_Templat`) and `pinora_cli` (`C:\Dev\Pinora\pinora_cli`) exist alongside `pinora_studio`, both with uncommitted local work.
- **Decision:** Treat `Pinora_Templat` and `pinora_cli` as strictly read-only references throughout the modernization program. Never edit, commit, switch branches, or rebuild them. Record ecosystem incompatibilities (such as `pinora_cli` not yet scaffolding `UI_GPUI/`) for dedicated future CLI/template work.

### M-0004 — Modernization Documentation Lives Under `audit/studio-modernization/`
- **Date:** 2026-12-06
- **Context:** Historical 2026-11-05 audit records live in `audit/documentation/` and `audit/issues/`.
- **Decision:** Preserve all historical records intact under `audit/documentation/` and `audit/issues/`. Maintain all new modernization program documentation, contracts, architecture notes, phase records, and `COMMIT_HISTORY.md` under `audit/studio-modernization/`.

### M-0005 — Clean Commit-Hash Registration Without Rewriting History
- **Date:** 2026-12-06
- **Context:** Section 18 requires recording resulting commit hashes in `COMMIT_HISTORY.md` and `STATUS.md` while strictly forbidding history rewriting (`--amend` / force-push).
- **Decision:** Create each phase's deliverable commit first, then immediately record the resulting commit hash in `COMMIT_HISTORY.md` and `STATUS.md` via a lightweight follow-up register commit (never `--amend`), reporting both hashes cleanly in the phase checkpoint report.

### M-0006 — Pre-Modernization Baseline Separation (`MOD-0001` Resolution)
- **Date:** 2026-12-06 (Phase 01)
- **Context:** Pre-existing uncommitted work from 2026-11-05 (audit + rewrite) and 2026-11-10/11 (visual styling pass) sat on `main` (`94631d5`).
- **Decision:** Preserve those changes in two categorized baseline commits (`b37949f` for historical audit docs; `ebcfdb5` for application/test/icon baseline), explicitly documented as predating this modernization program. Exclude `.claude/launch.json` as untracked local tooling without deleting it.

### M-0007 — Flat, Concrete Rust Service Modules & Structured `StudioError`
- **Date:** 2026-12-06 (Phase 01)
- **Context:** Backend commands return opaque `String` errors, run blocking I/O on the main Tauri thread, and bundle mixed responsibilities into `lib.rs`, `discovery.rs`, and `jobs.rs`.
- **Decision:** Organize `src-tauri/src/` into flat, readable modules (`error.rs`, `config.rs`, `models.rs`, `store.rs`, `services/`, `commands/`) using a single serializable `StudioError` (`{ code, message, detail? }`) and `spawn_blocking` for I/O. Avoid unnecessary trait hierarchies or premature stubs for Phases 05–09. Preserve atomic `Store` and Win32 `ProcessTree`.

### M-0008 — Event-Driven Operation Propagation Replacing Unconditional 850ms Polling
- **Date:** 2026-12-06 (Phase 01)
- **Context:** `use-workspace.ts` polls `list_operations` every 850ms unconditionally, triggering synchronous `fs::read("studio.json")` and React re-renders while idle.
- **Decision:** In Phases 02–03, cache `Store` reads by `(mtime, len)`, push richer `"studio-operation-updated"` / `"studio-operation-finished"` payloads from Rust, limit safety reconciliation polling strictly to active jobs (`2500ms`), and detect external registry edits via explicit Refresh + debounced window-focus fingerprint checks.

### M-0009 — Modular Pure CSS Architecture (Drop Unused Tailwind Plugin & Legacy shadcn Wrappers)
- **Date:** 2026-12-06 (Phase 01)
- **Context:** All 15 `src/components/ui/*` components have zero active imports, `src/App.css` (3,524 lines) never imports Tailwind, and `@tailwindcss/vite` adds unused build overhead.
- **Decision:** Preserve the current stone/charcoal + sage design tokens, decompose `src/App.css` along its existing 13 clean sections into `src/styles/*.css`, remove `src/components/ui/*` + 17 verified unused npm packages in Phase 03, and avoid introducing a competing component library (keep `radix-ui` `Dialog` and `lucide-react`).

### M-0010 — Typed Desktop Route Registry Modeled on `UI_GPUI/src/app/`
- **Date:** 2026-12-06 (Phase 01)
- **Context:** `App.tsx` uses ad-hoc string state routing and `react-router-dom` is unused.
- **Decision:** Remove unused `react-router-dom` in Phase 03 and adopt a centralized typed `StudioRoute` registry (`src/app/routes.ts`) with `AppShell` + global shortcuts (`Ctrl+K`, `Ctrl+1..N`, `Ctrl+,`), directly translating `Pinora_Templat/UI_GPUI/src/app/` principles into idiomatic React + TypeScript.

### M-0011 — Allowlisted Backend External URL Opener Over Broad WebView `plugin-opener`
- **Date:** 2026-12-06 (Phase 01; backend removal completed Phase 02)
- **Context:** `tauri-plugin-opener` and `@tauri-apps/plugin-opener` are currently unused; Phases 05–06 will need read-only links to GitHub pages.
- **Decision:** Remove unused `tauri-plugin-opener` in Phase 02 (completed in `2def71f`, removing 468 lines from `Cargo.lock`) and `@tauri-apps/plugin-opener` in Phase 03. When Phase 05 introduces GitHub links, expose a narrow Rust backend command that validates `https://github.com/...` URLs before invoking the OS browser, keeping WebView capabilities strictly minimal.

### M-0012 — Dedicated `feature/studio-modernization` Publishing Branch
- **Date:** 2026-12-06 (Phase 02)
- **Context:** The project maintainer authorized publishing modernization milestones to a dedicated remote branch (`feature/studio-modernization`) on `Adeun-Ilemobola/pinora_studio` while keeping `main` protected.
- **Decision:** Perform all Phase 02+ modernization commits and pushes exclusively on `feature/studio-modernization` (never pushing to `main`, never force-pushing or rewriting history, and never merging to `main` without explicit authorization).

### M-0013 — Portable Integration Test Runner via `CARGO_BIN_EXE_pinora_studio`
- **Date:** 2026-12-06 (Phase 02)
- **Context:** Historical `src-tauri/src/tests.rs` hardcoded `../test/build/native/debug/pinora_studio.exe`, causing plain `cargo test` to fail unless a specific target dir was pre-built.
- **Decision:** Move process-supervision integration tests into `src-tauri/tests/process_runner.rs` using `env!("CARGO_BIN_EXE_pinora_studio")` and `Jobs::with_worker_path(...)`, and place test scratch directories in `std::env::temp_dir()` with automatic `Drop` cleanup so `cargo test` works cleanly from any target directory with zero repository debris.

### M-0014 — Separated React Contexts (`WorkspaceContext`, `OperationsContext`, `RunnerStatusContext`)
- **Date:** 2026-12-06 (Phase 03)
- **Context:** The legacy `useWorkspace()` hook coupled workspace metadata, settings, operation run logs, and an unconditional 850ms polling timer inside one prop-drilled controller, causing unrelated UI views (`AppShell`, `Sidebar`, `SettingsPage`) to re-render continuously.
- **Decision:** Split frontend state into `WorkspaceContext` (workspace projects/store, `capabilities`, notices, `studio-workspace-changed`, debounced focus `workspace_fingerprint`), `OperationsContext` (run history, typed `studio-operation-updated`, active-only 2.5s safety reconciliation), and a fine-grained `RunnerStatusContext` (`ready`/`starting`/`busy`) without introducing Redux/Zustand. Extract pure reconciliation logic into `src/state/syncHelpers.ts` for fast unit testing.

### M-0015 — Confirmed Non-Destructive Studio Catalog Removal (`IdentityTab`)
- **Date:** 2026-12-06 (Phase 03)
- **Context:** `forget_catalog` existed on the backend (`MOD-0008`), allowing removal of Studio-only catalog entries (`!project.registered`), but had no UI trigger.
- **Decision:** Expose `"Remove from Studio catalog"` exclusively in `IdentityTab` when `!project.registered`, requiring explicit two-step confirmation (`Remove from Studio catalog` → `Confirm removal`) and clearly stating that files on disk and the Pinora CLI registry are never deleted or modified.

### M-0016 — Portable Mocked-IPC UI Smoke Runner via `playwright-core` (`devDependency`)
- **Date:** 2026-12-06 (Phase 04)
- **Context:** `test/ui-smoke.cjs` previously depended on a hardcoded external AI runtime path (`codex-runtimes`) and hardcoded Chrome executable, making automated UI smoke execution non-reproducible.
- **Decision:** Add `playwright-core` (1 lockfile package, zero browser download) as a `devDependency`, expose `bun run test:ui`, auto-spawn an ephemeral Vite server, auto-detect system Edge/Chrome/Chromium, write screenshots to `os.tmpdir()` by default, and explicitly label results as mocked-IPC UI verification (separate from native Tauri integration).

### M-0017 — Preserve `com.adeun.pinora_studio` Bundle Identifier Until Authorized Migration
- **Date:** 2026-12-06 (Phase 04)
- **Context:** `bun run tauri build` fails installer bundling because `tauri.conf.json` specifies `"identifier": "com.adeun.pinora_studio"` (underscore disallowed by Tauri 2 bundlers), whereas `app_data_dir()` maps directly to `%APPDATA%\com.adeun.pinora_studio\studio.json`.
- **Decision:** Do not silently rename the bundle identifier during stabilization, which could orphan existing user `studio.json` stores. Register as `MOD-0017` and schedule a maintainer-approved rename to `com.adeun.pinora-studio` with explicit legacy-directory fallback/migration in Phase 09/10.

### M-0018 — Rust-Backend Repository Intelligence (`ureq` + Prompt-Free Read-Only Git + Allowlisted GitHub Opener)
- **Date:** 2026-12-06 (Phase 05)
- **Context:** Phase 05 requires inspecting local Git checkouts and GitHub REST API state for `Pinora_Templat`, `pinora_cli`, and `pinora_studio` without weakening the WebView CSP, without mutating read-only reference repositories, and without introducing heavyweight async HTTP runtimes or eager startup network traffic.
- **Decision:**
  1. Execute all GitHub REST calls in the Rust backend via lightweight synchronous `ureq` (`v3.4.1`, JSON feature) inside `spawn_blocking` commands, preserving the WebView CSP (`connect-src ipc: http://ipc.localhost`).
  2. Enforce strictly read-only local Git execution (`--no-optional-locks`, `-c core.quotepath=false`, `GIT_TERMINAL_PROMPT=0`, `GIT_OPTIONAL_LOCKS=0`, 10s timeout, 2 MiB cap) and never run `git fetch` or any mutating subcommand; report unfetched remote tips honestly as `remote_commit_not_in_local_db`.
  3. Cache remote overview/detail snapshots in memory with TTL + stale fallback, keep loading lazy on the Repositories route (`RepositoriesContext`), support anonymous public access plus optional backend-only `PINORA_GITHUB_TOKEN`/`GITHUB_TOKEN`, and implement `M-0011`'s allowlisted `open_external_url` restricted to the three `https://github.com/Adeun-Ilemobola/...` repositories.

### M-0019 — Dynamic Read-Only Template Discovery Reusing `RepositoryManager` & `toml`
- **Date:** 2026-12-06 (Phase 06)
- **Context:** The `Pinora_Templat` workspace evolves across branches (`main` vs `feature/ui-gpui-migration`), contains multiple desktop UI implementations (`UI/` and `UI_GPUI/`, where `UI_GPUI/Cargo.toml` uses package name `pinora-studio`), and exhibits `MOD-0007` configuration divergence between `pinora.toml` and `justfile`.
- **Decision:**
  1. Reuse Phase 05 `RepositoryManager` for Template path resolution and Git state (defaulting `include_remote = false` so local Template inspection makes zero GitHub calls and works offline).
  2. Parse `pinora.toml`, `Cargo.toml`, `.cargo/config.toml`, and `rust-toolchain.toml` via the lightweight offline-cached `toml` crate (`0.8`), tolerating unknown/extra tables without rewriting configuration.
  3. Enforce strict bounded traversal (`is_symlink_or_reparse` including Windows junctions, canonical containment, secret file filtering, generated-dir exclusions) and fingerprint-validated in-memory caching with a generation guard.
  4. Distinguish `UI_GPUI`'s `pinora-studio` hardware companion crate explicitly from this standalone Pinora Studio workbench without renaming either application.

### M-0020 — Read-Only CLI Management with Dual Legacy + Clap Contract & Dual Registry Inspection
- **Date:** 2026-12-06 (Phase 07)
- **Context:** `pinora_cli` evolved on `main` (`996b9ec`, `0.2.0-dev.1`) to `clap 4.6.1` (19 subcommands), composable template providers (`esp_idf_rust`, `rust`, `gpui`, `tauri`, `legacy_template`), versioned `config.json` / `projects.json`, and schema v2 `.pinora/project_config.json`, while the host `PATH` executable (`C:\Users\Owner\.cargo\bin\pinora.exe`) remains a pre-contract legacy build.
- **Decision:**
  1. Reuse Phase 05 `RepositoryManager` and Phase 06 `TemplateManager` (both strictly offline by default — `0` GitHub calls) plus `services/tools::discover_cli` and `services/template/manifests::safe_resolve_within` with **zero new Rust crates and zero new npm dependencies**.
  2. Update `tools::evaluate_cli_contract` to accept both legacy hand-written help and `clap 4.6.1` top-level `help` formats while continuing to flag pre-contract legacy binaries honestly and never falling back to a hardcoded `pinora_cli/target/debug/pinora.exe` path (`D-0003`).
  3. Inspect both legacy `esp_rust_projects.json` and versioned `projects.json` + `config.json` strictly read-only (`D-0004`), redacting any embedded URL credentials in `config.json`, and defer full schema v2 project workspace execution/adoption to Phase 08.

### M-0021 — Unified Legacy + Composable Project Management with Preserved Identity & Separate Remote Trust Boundary
- **Date:** 2026-12-06 (Phase 08)
- **Context:** Pinora projects now span legacy schema v1 flat configs (`esp_rust_projects.json` + `justfile` + Tauri `UI/`) and modern schema v2 composable manifests (`projects.json` + `providers-v1` + `UI_GPUI/` or `UI/`), while generated projects may use non-Pinora Git remotes and host `PATH` CLIs may predate composable flags.
- **Decision:**
  1. Preserve `Project.key = "{id}|{location_key}"` unchanged across schema v1 and v2 so all existing user notes, tasks, favorites, collections, and operation history survive without migration loss.
  2. Unify read-only dual registry access (`projects.json` authoritative + `esp_rust_projects.json` legacy projection) in `services/registry.rs`, keeping conflicting UUID locations independent with explicit `registry_conflict` diagnostics (`D-0004`).
  3. Reuse Phase 05 `services/git.rs` (read-only), Phase 06 `services/template/{manifests,commands_diag}.rs`, and Phase 07 `services/cli/{configuration,executable}.rs` with **zero new Rust crates and zero new npm dependencies**.
  4. Probe command-specific CLI capabilities (`create --help`, `build --help`) rather than guessing from version strings, gate unsupported/hardware operations honestly, and enforce a separate validated trust boundary (`open_verified_project_remote`) for generated-project HTTPS remotes without weakening Phase 05's 3-core-repo `validate_github_url` allowlist.

### M-0022 — Studio Self-Management, Authorized Identifier Migration (`MOD-0017`), and Route-Level Code Splitting
- **Date:** 2026-12-06 (Phase 09)
- **Context:** Pinora Studio needed authoritative embedded build provenance, honest running-vs-source-vs-remote version reporting, unified cached ecosystem health, privacy-safe redacted diagnostic export, maintainer-authorized resolution of `MOD-0017` (`com.adeun.pinora_studio` -> `com.adeun.pinora-studio` without data loss), and frontend bundle size reduction below Vite's 500 kB chunk limit.
- **Decision:**
  1. Embed deterministic compile-time metadata via `src-tauri/build.rs` honoring `SOURCE_DATE_EPOCH` with zero personal paths/secrets and preserving Windows Common Controls v6 manifest linkage (`D-0009`), keeping `package.json` version `0.1.0` aligned across all 4 manifests (`D-0012`).
  2. Supersede `M-0017`'s temporary deferral: rename `tauri.conf.json` identifier to `com.adeun.pinora-studio` paired with an atomic, non-destructive startup legacy migration (`services/studio/migration.rs`) using an FNV-1a+length `.migrated-from-legacy` receipt so legacy data is preserved untouched while genuine independent stores flag `conflict` for manual review. Verify via full Windows WiX MSI + NSIS packaging (`bun run tauri build`) without installing on the host.
  3. Reuse warm subsystem caches (`TemplateManager::cached_snapshot()`, `CliManager::cached_snapshot()`, `RepositoryManager`) with zero eager startup probes, reporting uninspected subsystems honestly as `not_inspected`, and provide Markdown/JSON diagnostic exports that scrub tokens/credentials/env vars/user notes and default to `<HOME>` path redaction.
  4. Introduce route-level code splitting via `React.lazy()` + `<Suspense>` + `RouteErrorBoundary` in `AppShell.tsx` (keeping `PortfolioPage` eager and lazy-loading 9 secondary views/dialogs with zero new dependencies), reducing initial JS from `567.55 kB` (`529.21 kB` Phase 08) to `378.85 kB` (`115.94 kB` gzip) with zero Vite chunk warnings.

### M-0023 — Retain Strict TypeScript Without Adding Standalone Frontend Linter/Formatter
- **Date:** 2026-12-06 (Phase 10)
- **Context:** Evaluated adding ESLint or Biome during Phase 10 final integration (`MOD-0009` optional deferred note).
- **Decision:** Do not introduce ESLint or Biome at final integration. Strict TypeScript (`tsc --noEmit` with `strict`, `noUnusedLocals`, `noUnusedParameters`), Vite production builds, `bun test`, and the 113-assertion Playwright smoke suite already enforce type/import hygiene cleanly without adding new devDependencies or repo-wide formatting churn.

### M-0024 — Targeted Patch-Only Security Hardening & Exact-HWND Native Lifecycle Verification
- **Date:** 2026-12-06 (Phase 10)
- **Context:** Phase 09 reported a non-interactive shutdown timeout (`EXIT_CODE=-1`) via PowerShell `CloseMainWindow()`, and live `bun audit` + `cargo audit` flagged runtime-reachable advisories (`zod`, `vite`, `webpki-roots`, `url`, `cookie`).
- **Decision:**
  1. Root-caused the Phase 09 shutdown timeout to .NET's `Process.MainWindowHandle` selecting Windows' `UAC_InputIndicatorOverlayWnd` instead of Pinora Studio's visible `Tauri Window` (`title="Pinora Studio"`). Added `test/verify-native-lifecycle.ps1` targeting the exact `Tauri Window` HWND and confirmed `0` application shutdown defects (`EXIT_CODE=0`, `34–78 ms` graceful shutdown, `0` locks, `0` children, `0 ms` idle 3s CPU).
  2. Applied compatible lockfile-only security patches (`zod 4.6.6`, `vite 7.3.7`, `webpki-roots 1.0.12`, `url 2.5.9`, `cookie 0.18.3`) without introducing breaking major bumps or touching `package.json`/`Cargo.toml`, and documented remaining non-reachable upstream advisories transparently.
