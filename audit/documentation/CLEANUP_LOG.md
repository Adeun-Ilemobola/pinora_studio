# Cleanup and retained artifacts

All initial user source/Git state was preserved; baseline working tree was clean.
Application code remains under src/ and src-tauri/. Obsolete replaced Dashboard,
route, drawer/card and old schema files were removed as reversible product-source
changes, not housekeeping of unrelated files. Reusable UI primitives retained.

## Retained for review/reproduction

- test/runs/2026-11-05-baseline: baseline/build/failure/resolution logs and final
  intermediate frontend output. Baseline frontend binaries were removed after retaining
  logs; final review frontend is retained to explain embedded build input.
- test/runs/verify-d8aa5bd141974e9c94bdf7bcafd90c3f: final gate reports/frontends;
  previous verification run retained as evidence of iteration.
- test/runs/2026-11-05-ui: 21-check result and clearly labeled synthetic screenshots
  at both themes and the three requested viewport sizes.
- test/runs/2026-11-05-integration: isolated registry/store, native screenshots,
  two generated projects, real-create.txt and native-export.txt.
- test/build/native: ignored ordinary debug binary, symbols and dependency build
  cache; useful to open the review build. Not a release candidate.
- C:/p/rr0lr.owner (studio_smoke UUID 19a97a75-695c-4507-8cbf-ac0b2e4a20d0)
  and C:/p/y11y2.owner (native_demo UUID d25cf94b-2ac2-4622-b7cd-68535ef31ebb).
  Ownership values verified; markers retained, no target/cache deletion performed.

## Actual cleanup

- Removed invocation-owned import-diagnostic scripts and browser-connect probe
  after retaining useful failure logs. Native test scratch directories are safe to
  remove after their reports; cleanup verifies resolved paths stay under test/runs.
- Native export automation did not commit a filename edit. The dialog saved the
  default operation name under its remembered C:/Dev/Test directory. Verified its
  content was the isolated native_demo operation, then moved that exact owned file
  (no overwrite) to test/runs/2026-11-05-integration/native-export.txt. SHA-256:
  FC04E865918C2AE01F3DB3E800B1273D74D07D32B15DDE2228FEC1A427D6C5D8.
  It has 266 lines including headers and all 259 CLI output lines. No unrelated
  file in that directory was touched. Redundant export modal/test process closed
  only after its CLI operation had completed and durable data was saved.
- Native icon generator produced unused mobile icon folders; these invocation-
  owned folders were removed after containment checks. Desktop icon set retained.
- Own development server and test app processes are stopped after validation;
  no unrelated apps/processes were terminated.

## Isolation exceptions

Standard Cargo/Bun caches and Tauri gen/schemas are normal tool-managed output;
Cargo cache extraction required a permitted retry. Existing dist/node_modules
were not deleted. Tauri logging/WebView may use normal platform caches; the native
review uses a test WEBVIEW2_USER_DATA_FOLDER. No secrets, Wi-Fi credential source,
.env or device keys were copied into fixtures or screenshots. Real CLI generation
used its audited exclusion rules. No reference source or real registry was changed.
No release artifact exists; release/ retains policy only.

2026-11-05 final cleanup execution: 62 invocation-owned directories removed after
resolved-path/reparse containment checks (native test scratch, generated mobile
icon folders and baseline frontend binaries). Exact paths: test/runs/2026-11-05-
baseline/cleanup-paths.txt. Rebuilt final native icon resources and reopened the
isolated app for final startup/screenshots and native note-save/restart; closed it normally after those checks.
