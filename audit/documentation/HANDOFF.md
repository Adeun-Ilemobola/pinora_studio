# Handoff

The requested Windows host Studio milestone is implemented. Phases 0–4 complete;
all 7 findings Verified (3 High, 4 Medium). Stable requirements and source/evidence
are linked in ACCEPTANCE_MATRIX.md and REPAIR_EVIDENCE.md. No remaining required
implementation phase, no RC, no commit/tag/push/install/publication/device action.

## Evaluate the app

Normal development: `bun run tauri dev` from this root. In Settings & tools choose
`C:/Dev/Pinora/pinora_cli/target/debug/pinora.exe` on this machine, then Save.
An older installed PATH executable also reports 0.1.0 but fails the required help
contract. Do not rebuild/reinstall the read-only CLI to resolve that selection.

An ordinary embedded test executable is retained at
`test/build/native/debug/pinora_studio.exe`. To review it with isolated data:

```powershell
$env:PINORA_HOME = "$PWD/test/runs/2026-11-05-integration/registry"
$env:PINORA_STUDIO_HOME = "$PWD/test/runs/2026-11-05-integration/studio"
$env:WEBVIEW2_USER_DATA_FOLDER = "$PWD/test/runs/2026-11-05-integration/webview"
& ./test/build/native/debug/pinora_studio.exe
```

These are process-scoped variables; use a separate shell if keeping a real-data
session open. Two real generated test projects (studio_smoke and native_demo)
remain under the integration projects folder; their source is disposable test
output, not production demo data. Their external C:/p owner markers are retained
in retained-target-owner.json. Never remove someone else's cache or reservation.

## Reproduce and continue

`./test/verify.ps1` performs the isolated full source gate. Final evidence is
verify-d8aa5bd141974e9c94bdf7bcafd90c3f; browser UI results/screenshots are under
2026-11-05-ui; native screenshots and exported real operation log are under
2026-11-05-integration. Native icon-resource rebuild is recorded beside the final
gate. Test builds are not installers or release candidates.

Read TEST_REPORT.md before extending claims. Full real generated firmware/check/
test/dev, hardware, live editor launch, other OS native runtime/resize and packaging
remain unexecuted. Unknown metadata/provenance stays unknown. Only Windows tree
cancellation is supported. Plans use explicit Save plan; raw logs last one session.

Future work must preserve the read-only CLI/template boundary and canonical
registry. Optional hardware/port integration, collaboration/cloud and release
candidate preparation each require their own scope/authorization. No standing
permission to deploy, publish, push, install or flash was granted.
