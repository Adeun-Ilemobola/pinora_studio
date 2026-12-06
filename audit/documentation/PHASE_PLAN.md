# Delivery phases

All phases authorized by Studio request section 0. No per-phase reapproval required.

## Phase 0 — audit and design (recorded)
Outcome: current source coverage, seven evidence-backed issues, requirements,
contract/design/architecture and isolated baseline. Excludes product modifications.
Gate: records written before edits; baseline frontend passes; native retry passed after permitted cache access (see TEST_REPORT.md).

## Phase 1 — trustworthy foundation
Scope: ISS-0001–0006, REQ-0001–0005. Ordered tasks: typed models and verified
discovery; fail-closed atomic store; supervised serialized runner; bridge and shell;
portfolio/create. Risks: data integrity/process leaks; use no CLI writes, isolated
fixtures, bounded streams, native argument lists. Recovery: previous store backup,
preserve partial creation, no auto lock/cache cleanup. Tests: Rust discovery/store/
process cases, frontend validation, production build and native check. Gate: safe
data and process paths tested, usable shell/create. Update tests/repairs/handoff.

## Phase 2 — project workspace and real workflows
Scope: ISS-0007, REQ-0006–0008. Depends on Phase 1. Tasks: architecture/provenance/
sources, build/check/test/dev, activity inspector/export, import and diagnostics.
No flash/device/cloud. Revalidate metadata before process starts; serialize jobs.
Recovery: operation errors and partial destination retained. Tests: fake CLI stderr/
exit/stream cases, real safe CLI generation isolated when permitted, native smoke.
Gate: visible actions functional with honest unsupported states. Update all records.

## Phase 3 — local organization and refinement
Scope: REQ-0005/0009. Depends on store and workspace. Tasks: favorites/groups/tags,
notes/tasks/milestones, saved view/theme, keyboard navigation. No project-source
writes. Validate persistence/restart and copies with duplicate UUID. Recovery: store
backup, no silent reset. Gate: plans survive reload; portfolio filters work.

## Phase 4 — integrated validation and handoff
Scope: REQ-0010/0011 and prior regressions. Native/backend/frontend tests, production
build, native desktop and screenshot QA at specified sizes/themes, honest limits,
README, version parity, cleanup. Preserve source and necessary test evidence; no
release candidate. Gate requires actual evidence; unresolved high issues cannot be
called complete. Separate prerequisite/decision required only if truly blocking.

## Completion gates (2026-11-05)

| Phase | Gate evidence | Disposition |
| --- | --- | --- |
| 0 | Baseline source/contract/coverage/findings/requirements/design written before edits | Complete |
| 1 | Discovery/store/runner + shell/create; native/frontend builds and contract/process tests | Complete |
| 2 | Map/sources/workflows/import/settings/activity; real isolated native create/refresh/259-line inspect/export | Complete for host boundary; generated ESP/dev and other OS runtime unexecuted |
| 3 | Local metadata/tasks/collections/themes/views; Rust restart/CLI preservation + browser save/reload | Complete; explicit Save plan, optional milestone label |
| 4 | Final 11 Rust + 5 frontend + 21 UI checks, builds/fmt/Clippy/version parity, screenshot review and reconciled records | Complete with TEST_REPORT limits |

No next required implementation phase remains for this host milestone. Future
hardware integration, cross-platform certification or release work needs its own
scope/authorization. No release was prepared. All seven issues are Verified.
Cleanup and retained test build/project/owner evidence are in CLEANUP_LOG.md.
