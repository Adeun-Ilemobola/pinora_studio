# Verification report

2026-11-05 (America/Vancouver), Windows x64. Source baseline
94631d5991f55f411e51d29b274c9e94d03ae3f0; implementation remains uncommitted.

## Final reproducible gate

Run `./test/verify.ps1` from PowerShell at the Studio root. It directs frontend,
logs and native output under test/, sets TAURI_CONFIG only for its process, embeds
the tested frontend, disables incremental cache warnings, and restores environment.
No registry, project workflow, device or release command is run by this script.

Final evidence: [verify-d8aa5bd141974e9c94bdf7bcafd90c3f](../../test/runs/verify-d8aa5bd141974e9c94bdf7bcafd90c3f/).

| Check | Actual result | Evidence |
| --- | --- | --- |
| Frontend production TypeScript/Vite | Pass; JS ~363 kB, no previous >500 kB chunk warning | final run frontend-build.txt |
| Native embedded frontend build | Pass, debug host binary; production CSP/content path exercised | final run native-build.txt |
| Rust unit/process suite | 11 pass, 0 fail | final run native-tests.txt |
| Frontend domain suite | 5 pass, 20 expectations | final run domain-tests.txt |
| Strict Clippy, all targets | Pass with -D warnings | final run clippy.txt |
| Rust formatting | Pass | final run format.txt |
| Version parity | Pass: package/Tauri/Cargo/lock 0.1.0 | final run versions.txt |
| Browser interaction/layout | 21 assertions, no page errors | [UI results](../../test/runs/2026-11-05-ui/results.json) |
| Safe real CLI help/version | Matched current source; current reference is 0.1.0 | initial tool evidence and CLI_CONTRACT.md |
| Real local-template generation | Pass, isolated studio_smoke; no UI/dev launch | [create](../../test/runs/2026-11-05-integration/real-create.txt) |
| Actual Tauri/IPC/process creation | Pass, native_demo; success exit 0, 259 retained output lines, portfolio refreshed from 1 to 2 | [native screenshots](../../test/runs/2026-11-05-integration/screenshots/), isolated studio.json history |
| Native tool settings | Incompatible installed CLI blocked; explicit current executable saved and help contract verified | native-settings-dark.jpg, isolated studio.json |
| Native operation export | Pass, 266 text lines = header + all 259 output lines | [export](../../test/runs/2026-11-05-integration/native-export.txt) |

Native Rust tests cover corrupt/missing registry, unknown schema, backup/restart,
save-lock preservation, notes/tasks without changing CLI JSON, moved relative and
legacy absolute paths, missing/incomplete/invalid metadata, duplicate UUID and
names, generic folders, command allowlisting, create argument combinations,
nullable/omitted detail and unknown totals, raw/malformed output, >550 kB stderr,
bounded logs, late stderr, nonzero exit after Finished, no terminal event, missing
executable, duplicate starts (including another runner sharing the store), and
Windows descendant cancellation. The process tests run the actual Studio worker
with synthetic PowerShell processes. No board or real user registry is involved.

Browser tests use synthetic IPC only, supplied by test/ui-smoke.cjs before load.
They exercise search/no-results, list/grid, part selection, plan/task saving and
reload, theme save, native-dialog cancellation UI semantics, three-character
creation, listener readiness, unknown-total progress, route changes during a run,
stop/failure displays, command dialog/Escape, corrupt/empty states and reduced
motion. Screenshots are labeled SYNTHETIC UI TEST. They do not prove native IPC.

## Visual review

Inspected implemented native portfolio, architecture, settings, creation result
and activity. Retained native JPEGs under integration/screenshots. Inspected
browser portfolio, architecture, plan, settings, indeterminate creation, active and
failed runs, registry error and empty states. Both themes and 1440×900, 1280×800,
800×600 are covered in test/runs/2026-11-05-ui. Small windows use vertical content
scrolling and a compact sidebar; essential actions remain keyboard reachable.
Added explicit input accessible names, focus treatment, scroll containment,
sticky dialog footer and reduced-motion rules after review. Keyboard command
search and accessible Radix dialog focus/Escape tested. Not a formal WCAG audit.

## Encountered failures and resolutions

- Baseline frontend passed with ~549 kB JS warning. Final bundle is ~363 kB.
- Initial native check could not unpack cached ahash outside writable scope;
  a permitted cache-access retry passed. Not a product defect.
- Newly added native test harness exited with STATUS_ENTRYPOINT_NOT_FOUND before
  tests. It lacked the Common Controls v6 manifest required by linked dialog code.
  A shared app/harness manifest fixed startup; duplicate-manifest intermediate
  linker failure was removed. Final build/test/Clippy are clean.
- First runner test detected transient Job Object accounting after root exit.
  A bounded accounting-settle interval now precedes orphan classification. Tests
  still terminate retained descendants and wait for zero active members.
- A path-equality test compared normalized and ../ spelling; assertion now compares
  the canonical display form. This was a fixture expectation error.
- First frontend pass found ES2020-incompatible .at/replaceAll; replaced helpers.
  Font subset export was absent in the installed font packages; use existing root
  CSS imports. Both are resolved by final production build.
- Vite initially watched test DLLs and hit EBUSY; ignore test/audit/release outputs.
  A sandboxed localhost server was unreachable from desktop; permitted local server
  and embedded frontend paths verified separately. No successful dev-server launch
  is inferred from a browser-only build.
- UI automation initially included help text in input names; explicit labels fixed
  the test. One loop mislabeled a dark image as light; corrected and regenerated.
- Native export automation did not commit its path edit; the dialog used its
  remembered C:/Dev/Test folder. The exact owned log was verified and moved into
  test/. Redundant save modal/test process was closed after completion. See cleanup.

## Limits

Not executed: generated firmware cross-build, full real generated check/test/dev,
remote-template generation through Studio, physical flash/board/runtime, native
VS Code launch, exhaustive OS permission-denied repro, native window drag/zoom at
all sizes, macOS/Linux, bundling/installer/release. Browser resize coverage is not
native resize certification. Native planning save and full process restart also passed through actual Tauri IPC;
the restored note and unchanged CLI project-config hash are recorded in integration/native-plan-check.json and native-planning-result.txt.
Runtime logs are bounded session tails, not a complete persistent log archive.
CLI's previous 371 tests are not counted as Studio tests. No release is implied.

Final post-build startup check: native icon-resource rebuild passed; final embedded
app reopened the same isolated store, restored two registered projects, the CLI
selection and successful run summary. Captured final portfolio and architecture
with the leaf window icon and local fonts. Sensitive-file exclusion scan of both
generated fixtures found no .env, local wifi_config.rs, PEM/key or device-key file.
