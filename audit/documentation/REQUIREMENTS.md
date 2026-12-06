# Requirements

Permanent Studio IDs (separate from CLI IDs). All are authorized for this milestone.

| ID | Acceptance | Phase |
| --- | --- | --- |
| REQ-0001 | Read same effective registry as CLI; preserve errors, verify roots/UUIDs; distinguish missing/inaccessible/duplicate copies and duplicate names. | 1 |
| REQ-0002 | Versioned atomic Studio store for catalog, settings, metadata and bounded run summaries; corruption fails closed, backup retained; never write CLI records. | 1 |
| REQ-0003 | Single supervised native CLI job, correlated bounded stdout/stderr/progress; authoritative exits, spawn errors, history, export; supported tree stop only. | 1–2 |
| REQ-0004 | Explicit create with native directory picker, exact name validation, source/ref mutual exclusion, preview, progress, partial-failure recovery. | 1 |
| REQ-0005 | Authored shell, searchable list/grid portfolio, favorites, groups/tags, loading/error/empty/unsupported states and two themes. | 1–3 |
| REQ-0006 | Project overview, interactive inspected architecture, paths/provenance/source families; supported build/check/test/dev, no fabricated health/device data. | 2 |
| REQ-0007 | Open/import existing roots into Studio catalog, including generic directories; make CLI registration distinction explicit. | 2 |
| REQ-0008 | Settings: executable path, verified help/version contract, tool discovery, template preference, appearance; actionable diagnostics. | 2 |
| REQ-0009 | Local notes, tasks with todo/doing/done, optional milestone label, tags/group; survives restart, keyed by identity plus location. | 3 |
| REQ-0010 | Keyboard/focus/dialog/reduced-motion/resize, both themes; isolated native and frontend tests, screenshots and truthful handoff. | 4 |
| REQ-0011 | Keep 0.1.0 synchronized, docs reflect actual flows; no release/board/push/install/reference modifications. | All |

Traceability and real status live in ACCEPTANCE_MATRIX.md. No optional cloud,
collaboration, device runtime, generic plugin platform or release is included.

## Implementation disposition

REQ-0001–REQ-0011 are implemented for the Windows host milestone. See the canonical
ACCEPTANCE_MATRIX.md for IPC/store/test traceability and limits. Windows cancellation
works for owned descendants; other OS cancellation is intentionally unavailable.
Physical hardware, full generated-app ESP workflow execution, remote Studio
creation certification and packaging are not implied by host completion.
Plans use explicit Save plan; milestone is a label, not a due-date contract.
Optional cloud/collaboration/flash/due-date extensions remain outside this request's
initial host implementation and were not represented by fake controls.
