# Architecture

Keep Tauri 2, Rust, React/TypeScript and existing Radix primitives. Build focused
modules: Rust models, store, discovery, jobs and commands; frontend validated bridge,
long-lived workspace state, shell, portfolio, project/architecture/planning, runs,
settings, create dialog. Screen navigation must not own child-process listeners.

CLI ProjectConfig remains wire-compatible. Discovered Project carries identity,
verified root/location key, status/diagnostic, declared metadata and inspected
parts/source families. Capabilities depend on actual metadata/paths/recipe files.
Generic folders support organization and opening, with no invented build adapter.

StudioStore schema_version=1: settings, catalog root associations, metadata keyed
by UUID+canonical location, and bounded operation summaries. Store in app data
(PINORA_STUDIO_HOME test override). Mutex serializes writes; atomic temp+rename,
previous good .bak; unknown schema/corruption returns recoverable error without
reset. No migration from nonexistent prior store; future versions require explicit
migrator. Imported moved copies remain separate associations; duplicates warned.

Job runner holds one active job globally. Subscribe before invoke, return operation
snapshot as well as events; backend retains bounded tails to recover missed events.
Concurrent stdout/stderr readers drain bounded lines into ordered receipt events.
Exit status closes operation only after readers finish. Persist summaries, not raw
logs. On restart in-flight summaries become interrupted/unknown. Windows Job Object
supervision is preferred for whole-tree ownership; no cancellation button unless
tree termination is implemented. Refuse exit while an active unsupervised job exists.

Native opening uses executable arguments (VS Code native executable discovery;
folder opening through OS file manager). Never use cmd /C with paths. Backend
re-verifies projects and allowlists workflows. Do not execute JSON command strings.
Tauri frontend permissions remain narrow; bundled fonts/content local, explicit CSP.

## Implemented boundaries

The modules described above now exist. ProcessTree uses Windows Job Objects;
a worker blocks on a parent handshake before launching the CLI, so no descendant
can escape before job assignment. Stop waits for zero job members after draining
both streams. Cross-instance studio.runner.lock serializes jobs sharing one store;
crash-retained locks require inspection, not automatic stale-lock removal. An
external terminal/other store can still invoke the CLI independently; Studio does
not claim global ownership of arbitrary third-party processes or devices.

Native commands expose only declared actions/verified project locations. Clipboard
write and native directory selection have narrow frontend permissions; export
chooses its file through a backend native dialog. Frontend lifecycle subscribes
once before enabling starts, unlistens on teardown and also polls snapshots to
recover missed events. Persisted running records become interrupted on restart.
UI static versions derive from package.json; native manifest values are checked.
No schema upgrade from a preexisting planning store was needed. Explicit future
migration is required for versions other than 1; backups and originals are preserved.
