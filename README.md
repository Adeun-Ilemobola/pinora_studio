# Pinora Studio

A local desktop workbench for Pinora projects. Tauri 2, Rust, React and TypeScript.
Studio 0.1.0 is independent of the CLI and generated application's versions.

## Run

From this repository, with Bun, Rust, Windows native build prerequisites and
WebView2 available:

```powershell
bun install --frozen-lockfile
bun run tauri dev
```

The frontend alone (`bun run dev`) cannot access projects or run native workflows.
Open **Settings & tools** and select the current CLI executable. On this machine:
`C:/Dev/Pinora/pinora_cli/target/debug/pinora.exe`. Studio checks help as well as
version; an older installed `pinora` can also report 0.1.0 and fail the contract.
Studio never rebuilds or installs the CLI for you.

## Use the workspace

- Search the portfolio by name, path, collection or tag; switch grid/list views,
  favorite projects, and use **Ctrl+K** for navigation and actions.
- **New project** scaffolds only. Choose an existing parent and either a maintained
  remote branch/tag or a local template. Creation never implicitly launches dev.
- **Open project** associates an existing directory with the Studio catalog. It
  does not register or rewrite it in the CLI's canonical registry. Generic folders
  support organization/opening; Pinora workflows require inspected metadata.
- Explore the interactive Firmware / protocol / desktop architecture, exact paths,
  source-family files, UUID and recorded provenance. Unknown values remain unknown.
- Start **build**, **check**, **test**, or **dev** from the project workspace. Dev
  can install dependencies and remain active. The runner serializes operations,
  drains both streams, and uses process exit status for completion. On Windows,
  **Stop process tree** waits for owned descendants and output to finish.
- Inspect/filter/export output in **Activity**. The current session retains a
  bounded tail of 400 lines per run, with 4 KiB line chunks and up to 20 live run
  records. Up to 50 summaries persist; raw logs do not survive restart.
- Save notes, collections, comma-separated tags, task states and optional milestone
  labels in **Project plan**. Use **Save plan** before leaving the project. Plans
  and favorites are keyed by UUID plus verified location; copied UUIDs are warned.

Source availability is separate from instantiated hardware. Flashing, device
telemetry, accounts, cloud sync, collaboration and publishing are outside this
milestone. No placeholder flash button is exposed.

## Data and recovery

The CLI registry is `${PINORA_HOME}/esp_rust_projects.json`, or the home directory's
file if unset. Studio and children inherit the same environment. Studio reads but
never writes this registry. Missing/inaccessible/invalid locations and corrupt
registries remain visible with diagnostics.

Studio's schema-v1 `studio.json` lives in Tauri's application-data directory
(`com.adeun.pinora_studio`); `PINORA_STUDIO_HOME` overrides the directory for tests.
Saves use atomic replacement, a previous-good `studio.json.bak`, and a short save
lock. `studio.runner.lock` prevents another Studio using the same store from
starting a competing job. A crash may leave locks. Close Studio, verify no related
process remains, inspect originals/backups and locks before manual recovery.
Unknown schemas or corrupt files are never silently reset. Future schema versions
need an explicit migrator; there is no older Studio planning store to migrate.
CLI metadata, source files and C:/p owner reservations are not rewritten by Studio.

## Verification

```powershell
bun test test/domain.test.ts
bun run check:versions
bun run build
cargo build --offline --manifest-path src-tauri/Cargo.toml --target-dir test/build/native
cargo test --offline --manifest-path src-tauri/Cargo.toml --target-dir test/build/native --lib
cargo clippy --offline --manifest-path src-tauri/Cargo.toml --target-dir test/build/native --all-targets -- -D warnings
```

Build the app before native process tests: they use its `--studio-worker`
entrypoint. Use `test/verify.ps1` for the isolated embedded-frontend variant.
`test/ui-smoke.cjs` uses Playwright with a clearly labeled synthetic IPC fixture;
it is not native integration evidence. See [test report](audit/documentation/TEST_REPORT.md)
for exact results, failures encountered, native checks and remaining limits.

Native screenshots: `test/runs/2026-11-05-integration/screenshots/`.
Both-theme/resize UI evidence: `test/runs/2026-11-05-ui/`.
Start the audit/handoff at [audit/README.md](audit/README.md).

No release candidate, installer, tag, publication or device operation was produced.
Cross-platform runtime, physical hardware and generated ESP toolchain/dev execution
have not been certified by these host checks.
