# Phase 0 audit

## Evidence and limits

Inspected all application-specific TSX/TS, Rust IPC, manifests, configuration,
entrypoints and README at baseline revision in the master index. No pre-existing
audit records or repository AGENTS.md were found in the applicable ancestry/tree.
No user changes were present. Shared UI wrappers sampled; dependency source and
binary icons excluded. See COVERAGE_MAP.md. Source references below are baseline
line numbers and symbols; later code changes supersede those lines.

## Findings

| ID | Severity | Confirmed behavior / risk |
| --- | --- | --- |
| ISS-0001 | High | `src-tauri/src/lib.rs:128 load_database` ignores PINORA_HOME; child inherits it, so displayed and written portfolios diverge. |
| ISS-0002 | High | `lib.rs:79 create_project` has uncorrelated global events, no shared job ownership, stderr capture, bounded history or shutdown supervision. Concurrent creates can overlap and UI loses useful errors. |
| ISS-0003 | High | `ProjectCard.tsx:19 getProjectPath` strips a Firmware suffix, trusts registry paths and never verifies local UUID/metadata; copied/moved identities cannot be distinguished. |
| ISS-0004 | Medium | `definition.ts:15 CreateFormSchema` rejects three-character valid names and accepts invalid names; arbitrary path minimum. Directory-dialog cancellation shown as failure. |
| ISS-0005 | Medium | `definition.ts:36 ProgressSchema` rejects detail:null, but current DrawerCreateForm listener uses only a TS assertion and never parses with it. Confirmed schema mismatch, no claim this causes current runtime rejection. Unknown totals displayed as 0%. |
| ISS-0006 | Medium | `lib.rs:44 open_vs_code` invokes cmd /C with a user path. Shell metacharacters and platform assumptions create a credible argument-safety risk. No exploit executed. |
| ISS-0007 | Medium | ProjectDetailsDrawer advertises three workflows implemented only as placeholder toasts; README claims execution/module/Git features absent from invoke surface. |

Duplicate logging registration is confirmed at lib.rs:148–157, with unproven
runtime consequences; consolidate during foundation without inventing an eighth
failure. CSP is null, but local bundled content and limited existing capabilities
do not establish a critical exploit. Harden policy and native commands to match
actual features. No unrestricted webview shell/filesystem scope will be added.

## Click-to-side-effect map

Dashboard mount → load_database → home JSON → cards keyed only by UUID.
Create dialog → listener mounted independently → create_project → PATH pinora
create → stdout events → child exit → load_database. No persistent job model.
Open VS Code → suffix-derived path → cmd /C code. Detail actions → toast only.
Theme → localStorage; no other Studio organization persistence exists.

## Baseline

`bun run build -- --outDir test/runs/2026-11-05-baseline/frontend` passes,
549 kB JS chunk warning. `cargo check --offline --manifest-path
src-tauri/Cargo.toml --target-dir test/build/native` initially fails extracting
cached ahash outside writable roots. Retry granted cache access. CLI reference
binary help/version matches current source (0.1.0); version alone is not relied on.
No firmware, dev install, flash, real registry mutation or release test performed.

Product improvements (REQ records) are separate from defect counts. Phase 0 gate:
coverage, contract, architecture, design direction, findings and dependency plan
recorded. Continue to Phase 1 under explicit user authorization.

## Final implementation and gate outcomes

The initial findings above retain baseline locations and evidence. Phases 1–4 are
now implemented; all seven are Verified in the canonical register. Existing
Dashboard/drawer/router/schema modules were replaced by the studio/ views and
validated workspace bridge, rather than retaining competing dead command paths.
Native baseline retry passed with only the original unused-import warning;
final strict Clippy passes. Implemented native app and synthetic UI screenshots
are retained. No baseline screenshot was captured (not retroactively invented).
See TEST_REPORT.md for failed iterations, successful gates and precise limits.
