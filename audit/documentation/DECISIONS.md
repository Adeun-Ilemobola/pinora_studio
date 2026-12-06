# Decisions

- D-0001: 2026-11-05, section 0 overrides appendix phase approval stops. Record each
  gate then proceed. No publishing/release or reference writes authorized.
- D-0002: Choose Workbench visual direction, see VISUAL_DIRECTION.md.
- D-0003: Preserve executable CLI adapter. Verify help tokens plus version for
  diagnostics; user selects executable path. Never rebuild/install read-only CLI.
- D-0004: Read canonical registry; import creates only Studio catalog association.
- D-0005: Serialize every CLI job because UUID target ownership can cross paths.
- D-0006: v1 JSON store, atomic replace + backup; future unknown versions fail closed.
- D-0007: No physical flash controls until port/device flow exists. Source availability
  is not hardware installation or live state. No telemetry UI.
- D-0008: Native builds use test/build/native. Standard Cargo cache/schema output is
  an unavoidable documented tool exception. Existing dist/node_modules preserved.

- D-0009: Native harness and application share the Common Controls v6 manifest;
  Tauri resource generation omits its duplicate default manifest. Verified native
  app build, unit/process harness and strict Clippy after the change.
- D-0010: Keep short same-store runner lease across job lifetime, including stream
  drain and persistence. Do not auto-remove crash-retained locks. Studio does not
  police unrelated terminal processes; it never changes CLI target ownership.
- D-0011: Preserve exact generated test projects/owner reservations for review;
  remove only invocation-owned scratch/mobile icon output and duplicate probe files.
- D-0012: package.json is Studio UI version authority; check unavoidable native
  manifest/lock representations deterministically, do not bump independently.
