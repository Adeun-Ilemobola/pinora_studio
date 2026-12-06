# Pinora Studio Modernization — Architecture Decisions

Last updated: 2026-12-06 (Phase 00)  
Git base commit: `94631d5991f55f411e51d29b274c9e94d03ae3f0` (with pre-existing uncommitted working-tree state preserved)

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
