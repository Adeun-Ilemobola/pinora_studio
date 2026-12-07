# Phase 05 — Repository Intelligence

- **Phase:** 05 — Repository Intelligence (Stage II: Ecosystem Expansion)
- **Status:** Complete (verified and published on `origin/feature/studio-modernization`)
- **Date:** 2026-12-06
- **Active branch:** `feature/studio-modernization`
- **Previous checkpoint:** `cee389a2f7f979af4408f137426bdfe9c960e189` (Phase 04 stabilization register commit)
- **Phase 05 implementation commits:** `a71b5d7` .. `80cac82` (7 milestone commits)
- **Read-only reference repositories verified untouched:**
  - `C:\Dev\Pinora\Pinora_Templat` (`feature/ui-gpui-migration` @ `f38253e89e8cd561573e46f39d23a5fdb5a7061c`)
  - `C:\Dev\Pinora\pinora_cli` (`main` @ `eb1745609b1c2da2a6ae9b901ec8dff287bb0e9a`)

---

## 1. Objectives & Architectural Summary

Phase 05 establishes centralized, strictly read-only **Repository Intelligence** inside Pinora Studio for the three core Pinora ecosystem repositories (`Pinora_Templat`, `pinora_cli`, `pinora_studio`), combining safe local Git inspection with Rust-backend GitHub REST API visibility while preserving Studio's strict WebView CSP, zero-mutation reference boundaries, and zero-idle-polling runtime discipline.

### Backend Architecture (`src-tauri/src/`)

| Module | Role | Key Safety & Performance Properties |
| --- | --- | --- |
| `src-tauri/src/repo_models.rs` | Core repository registry (`CORE_REPOSITORIES`) & typed DTOs | Defines `pinora_template`, `pinora_cli`, `pinora_studio`, local/remote status models, sync comparison states, paginated history/commit detail, Actions runs, Releases/tags, and Issues/PRs |
| `src-tauri/src/services/git.rs` | Read-only local Git inspection service | Runs `git` with `--no-optional-locks`, `-c core.quotepath=false`, `GIT_TERMINAL_PROMPT=0`, `GIT_OPTIONAL_LOCKS=0`, 10s subprocess timeout, and 2 MiB output cap; never runs `fetch`, `pull`, `checkout`, `add`, `commit`, `reset`, or any mutating subcommand |
| `src-tauri/src/services/github.rs` | Rust backend GitHub REST API client (`ureq` v3.4.1) | Executes all HTTP calls outside the WebView (strict CSP preserved); enforces HTTPS (loopback HTTP allowed only in unit/mock tests); anonymous public access by default with optional backend-only `PINORA_GITHUB_TOKEN` / `GITHUB_TOKEN`; parses `x-ratelimit-*` and `Link` pagination; graceful offline / 403 / 429 / 404 / malformed-JSON handling |
| `src-tauri/src/services/repositories.rs` | `RepositoryManager` aggregation, caching & sync engine | Bounded 3-thread concurrency; in-memory TTL cache (120s overview / 180s detail) with stale-data preservation on failed refresh and refresh generation guards; safe non-recursive sibling discovery (`configured` → `env` → `sibling` → `none`); honest sync comparison (`synced`, `ahead`, `behind`, `diverged`, `detached_head`, `missing_upstream`, `remote_commit_not_in_local_db`, `no_remote_match`, `offline`, `remote_only`) |
| `src-tauri/src/commands/repositories.rs` | 10 thin async `spawn_blocking` Tauri commands | Exposes `list_repositories`, `refresh_repository`, `save_repository_path`, `open_repository_location`, `open_external_url`, `load_repository_history`, `load_commit_detail`, `load_repository_actions`, `load_repository_releases`, `load_repository_collaboration` |
| `src-tauri/src/services/tools.rs` | Allowlisted HTTPS external URL opener (`M-0011`) | `validate_github_url()` strictly permits only `https://github.com/Adeun-Ilemobola/{Pinora_Templat,pinora_cli,pinora_studio}(/...)` with zero shell execution (`explorer.exe` / `rundll32` avoided; direct OS launch via `cmd` never used — uses `explorer` only on validated HTTPS URL or OS handler) |
| `src-tauri/src/models.rs` & `store.rs` | Backward-compatible repository path persistence | Additive `#[serde(default)] pub repositories: BTreeMap<String, String>` inside `Settings` (schema v1 preserved, bounded validation) |

### Frontend Architecture (`src/`)

| Module Group | Role | Key Properties |
| --- | --- | --- |
| `src/services/repositories.ts` | Zod IPC schemas, `repositoriesBridge`, status & timestamp helpers | Validates all 10 repository commands and maps sync/local/remote states to distinct human-readable badges |
| `src/state/RepositoriesContext.tsx` | Isolated lazy-loaded repository state provider | Zero eager startup network calls; triggers local+remote load only when navigating to **Repositories**; preserves stale data with explicit banners when offline/rate-limited |
| `src/pages/repositories/` (10 files) | Overview & 7-tab Detail Workspace | `RepositoriesPage`, `RepositoryCard`, `RepositoryDetailPage`, `RepositoryOverview`, `BranchesTab`, `HistoryTab`, `ChangesTab`, `ActionsTab`, `ReleasesTab`, `CollaborationTab` |
| `src/styles/repositories.css` | Scoped pure CSS matching Studio's Graphite/Paper tokens | Imported via `src/styles/index.css`; verified across dark/light themes and `1440×900` / `800×600` viewports |
| `src/app/navigation/routes.ts` & `shell/` | Centralized route integration | Adds `repositories` (`Ctrl+4`) and `repository` routes, breadcrumbs, and `CommandPalette` entries |

---

## 2. Local Git Inspection Capabilities

Implemented in `src-tauri/src/services/git.rs` and verified against temporary Git repositories in `src-tauri/tests/repository_intelligence.rs`:

- **Working tree inspection (`git status --porcelain=v2 --branch -z`):** Clean/dirty classification, staged, unstaged, untracked, renamed (with `original_path`), deleted, conflicted counts, bounded file list (`MAX_CHANGED_FILES = 300`), and full Unicode/spaces filename support via `-c core.quotepath=false`.
- **Branch, upstream & HEAD state:** Active branch name, detached HEAD detection, upstream tracking ref and local tracking `ahead`/`behind`, full `HEAD` commit summary (SHA, short SHA, author, ISO date, subject, parents).
- **Refs & remotes:** Local branches, remote-tracking branches, and tags via `git for-each-ref` (using `%1f` delimiter — caught and fixed during real-Git integration testing); configured remotes via `git remote -v`.
- **Paginated commit history & commit detail:** Local `git log --shortstat` with page/per-page bounds, remote tip presence indicators, and lazy per-commit file change summaries (`git show --name-status` + `--numstat`, bounded to 250 files).
- **Source manifest version reading:** Automatically reads `pinora.toml` (`Pinora_Templat`), `package.json` (`pinora_studio`), or `Cargo.toml` (`pinora_cli`) for clear release/tag comparison.
- **Pure read-only commit comparison:** `compare_local_commits(root, local_sha, remote_sha)` uses `git rev-list --left-right --count` solely against local Git objects; if the freshly observed GitHub SHA is not yet in the local object database, Studio honestly reports `remote_commit_not_in_local_db` with `ahead: null, behind: null` instead of guessing or auto-fetching.

---

## 3. GitHub Remote Inspection, Caching & Offline Behavior

Implemented in `src-tauri/src/services/github.rs` and `src-tauri/src/services/repositories.rs`:

- **Overview requests (lightweight):** Fetches only repository metadata, branches, and tags (3 GET requests per repository; 9 total across all 3 core repos).
- **Lazy detail endpoints:** Remote commit history, commit detail, GitHub Actions workflow runs, Releases/tags, and Issues/PRs are fetched strictly on demand when the user opens those tabs.
- **Caching & freshness:** Successful remote overviews are cached in memory for 120s (detail endpoints for 180s). Re-visiting Repositories within TTL reuses cached remote snapshots with **zero** extra GitHub requests while refreshing fast local Git state.
- **Stale cache fallback:** When a forced refresh fails due to offline connectivity, HTTP 403/429 rate limiting, or transient network errors, previously valid cached remote data is retained with `stale: true` and an explicit error banner.
- **Token hygiene:** Works anonymously against the public repositories by default. If `PINORA_GITHUB_TOKEN` or `GITHUB_TOKEN` is present in the backend process environment, it is attached strictly inside the Rust HTTP client and never serialized to IPC, logs, settings, or frontend state.

---

## 4. Limited Read-Only Live Verification & Performance Measurements

Executed on 2026-12-06 via the opt-in test `live_readonly_ecosystem_verification` (`cargo test --test repository_intelligence live_readonly_ecosystem_verification -- --ignored --nocapture`) against the three real sibling checkouts and the public GitHub REST API (anonymous, no token):

### Live Observed Repository State (2026-12-06)

| Repository | Discovery | Local Branch & HEAD | Working Tree | Source Manifest | GitHub Status & Default Branch | Sync State |
| --- | --- | --- | --- | --- | --- | --- |
| `Pinora_Templat` | `sibling` (`C:\Dev\Pinora\Pinora_Templat`) | `feature/ui-gpui-migration` @ `f38253e` | Dirty (`7` items) | `0.8.0-alpha` (`pinora.toml`) | `ok` (`main`, 2 branches, 0 tags) | `synced` (`+0/-0` vs GitHub `feature/ui-gpui-migration`) |
| `pinora_cli` | `sibling` (`C:\Dev\Pinora\pinora_cli`) | `main` @ `eb17456` | Dirty (`30` items) | `0.1.0` (`Cargo.toml`) | `ok` (`main`, 1 branch, 0 tags) | `synced` (`+0/-0` vs GitHub `main`) |
| `pinora_studio` | `sibling` (`C:\Dev\Pinora\pinora_studio`) | `feature/studio-modernization` @ `95c3f9a` | Dirty (`2` items during test run) | `0.1.0` (`package.json`) | `ok` (`main`, 2 branches, 0 tags) | `synced` (`+0/-0` vs GitHub `feature/studio-modernization`) |

### Measured Performance & Request Budget

| Operation | Measured Duration | Remote Requests / Quota Notes |
| --- | ---: | --- |
| Local-only inspection (all 3 core repos, concurrent) | **371 ms** | 0 HTTP requests |
| Initial remote + local inspection (all 3 core repos, concurrent) | **1,548 ms** | 9 GitHub GET requests (anonymous quota `51 / 60` remaining) |
| Cached overview reload (all 3 core repos within TTL) | **358 ms** | **0 additional GitHub requests** (identical `observed_at` timestamps verified) |
| Lazy local commit history (`pinora_studio`, page 1, 10 items) | **118 ms** | 0 HTTP requests (`has_more: true`) |
| Lazy local commit detail (`95c3f9a`, 7 changed files) | **188 ms** | 0 HTTP requests |
| Lazy GitHub Actions runs (`pinora_studio`, page 1) | **165 ms** | 1 GET (`status: ok`, 0 runs) |
| Lazy Releases & tags (`pinora_studio`, page 1) | **481 ms** | 1 GET (`status: ok`, 0 releases, 0 tags, manifest `0.1.0`) |
| Lazy Issues & PRs (`pinora_studio`, page 1) | **232 ms** | 1 GET (`status: ok`, 0 issues, 0 PRs) |

### Reference Repository Integrity Proof

Before and after the live read-only check:
- `C:\Dev\Pinora\Pinora_Templat`: HEAD `f38253e89e8cd561573e46f39d23a5fdb5a7061c` unchanged (`True`); `git status --short` identical (`True`).
- `C:\Dev\Pinora\pinora_cli`: HEAD `eb1745609b1c2da2a6ae9b901ec8dff287bb0e9a` unchanged (`True`); `git status --short` identical (`True`).

---

## 5. Dependency, Bundle & Security Deltas

| Metric | Phase 04 Baseline | Phase 05 Result | Delta |
| --- | --- | --- | --- |
| Direct Rust dependencies (`src-tauri/Cargo.toml`) | 9 crates | 10 crates | `+1` (`ureq = { version = "3", features = ["json"] }`, resolved v3.4.1 offline from local cache) |
| Frontend npm lockfile (`bun.lock`) | 214 packages | 214 packages | `0` new npm dependencies |
| Production JS bundle (`vite build`) | `376.39 kB` (`115.49 kB` gzip) | `419.78 kB` (`125.64 kB` gzip) | `+43.39 kB` (`+10.15 kB` gzip) |
| Production CSS bundle (`vite build`) | `54.69 kB` (`11.00 kB` gzip) | `59.53 kB` (`11.77 kB` gzip) | `+4.84 kB` (`+0.77 kB` gzip) |
| WebView CSP & Tauri capabilities | Strict (`connect-src ipc: http://ipc.localhost`) | Unchanged | All GitHub requests execute in Rust backend; zero WebView outbound network |
| External URL opener | Removed `tauri-plugin-opener` (`M-0011`) | Allowlisted `open_external_url` | Accepts only `https://github.com/Adeun-Ilemobola/{Pinora_Templat,pinora_cli,pinora_studio}...`; rejects HTTP, foreign domains, `file://`, shell metacharacters |

---

## 6. Validation Summary (Phase 05 Final Suite)

| Check | Scope / Category | Result |
| --- | --- | --- |
| `bun install --frozen-lockfile` | Dependency integrity | Pass (`154 installs across 214 packages`, no changes) |
| `bun x tsc --noEmit` | TypeScript strict typecheck | Pass (0 errors) |
| `bun run test` | Frontend unit & schema tests | Pass (**20 passed, 0 failed**, 94 assertions across `domain`, `state`, `repositories`) |
| `bun run test:ui` | Mocked-IPC UI smoke & visual screenshots (NOT native Tauri) | Pass (**59 assertions**, 0 page/console errors, idle `list_operations` delta `0`, zero eager startup repo fetch; dark/light `1440×900` & `800×600` verified visually) |
| `bun run check:versions` | Version alignment | Pass (`0.1.0` across all 4 manifests) |
| `bun run build` | Production frontend bundle | Pass (`419.78 kB` JS / `59.53 kB` CSS in `3.62s`) |
| `cargo fmt --check` | Rust formatting | Pass (0 diffs) |
| `cargo test --offline --target-dir test/build/native` | Deterministic Rust unit + integration tests | Pass (**28 passed, 0 failed**, 1 opt-in live test ignored: 15 unit + 3 `process_runner` + 3 `repository_intelligence` + 7 `stabilization_workflows`) |
| `live_readonly_ecosystem_verification` (`--ignored`) | Live read-only local + public GitHub verification | Pass (all 3 core repos `remote_status=ok`, `sync=synced`; both reference repos verified unchanged) |
| `cargo clippy --offline --all-targets -- -D warnings` | Rust static analysis | Pass (0 warnings) |
| `cargo build --offline --features custom-protocol` | Embedded native Tauri binary | Pass (built in `23.78s`) |
| Isolated native `pinora_studio.exe` launch | Native desktop startup smoke (`PINORA_HOME`, `PINORA_STUDIO_HOME`, `WEBVIEW2_USER_DATA_FOLDER`) | Pass (`NATIVE_STARTUP_ALIVE=True`, `RETAINED_LOCKS=0`) |

### Visual & Test Catches Resolved During Phase 05

1. **`git for-each-ref` delimiter bug (`src-tauri/src/services/git.rs`):** Initial implementation used `%x1f` (valid in `git log`) instead of `%1f` (required by `git for-each-ref`), causing local branches/tags to be dropped. Caught immediately by `repository_intelligence.rs` and fixed in `95c3f9a`.
2. **UI visual polish from Phase 05 screenshots (`95c3f9a`):** Fixed `HistoryTab` `.segmented` text button width (`width: auto; padding: 0 13px`), differentiated `RepositoryCard` offline pills (`Sync unavailable` vs `GitHub offline`), aligned `RepositoryOverview` `<dt>`/`<dd>` rows, and kept card footer action buttons on one horizontal row.
3. **Windows test harness determinism (`95c3f9a`):** Fixed `git_runner_enforces_subprocess_timeout` to use a temporary `.cmd` script instead of PowerShell argument parsing, and reset accepted Winsock `TcpStream` handles to blocking mode in `MockServer` (`4/4` consecutive passes).

---

## 7. Scope Boundaries & Phase 06 Handoff

- **Strictly deferred (not implemented in Phase 05):**
  - Full **Template Workspace** (`Pinora_Templat` firmware modules, `protocol/`, `UI/` vs `UI_GPUI/`, `pinora.toml`, `justfile` inspection) → **Phase 06**
  - Full **CLI Management** (`pinora_cli` source vs installed binary inspection) → **Phase 07**
  - Expanded **Project Management** → **Phase 08**
  - **Studio Self-Management** & `MOD-0017` bundle identifier migration → **Phase 09 / 10**
- **Ready for Phase 06 authorization:** Backend `RepositoryManager` already resolves the configured/sibling `pinora_template` local checkout path cleanly, giving Phase 06 a reusable foundation for dynamic Template Workspace discovery without hardcoding paths.
