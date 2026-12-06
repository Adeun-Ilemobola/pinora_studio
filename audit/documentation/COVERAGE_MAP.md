# Coverage map

| Area | Coverage | Evidence / limit |
| --- | --- | --- |
| Studio domain/screens/create/details/theme | Fully inspected | All baseline application-specific source files read |
| Rust backend/main/build/config/capabilities | Fully inspected | Three commands; duplicated log plugin; null CSP |
| Manifests, version, README, ignores, Vite/TS setup | Fully inspected | Version 0.1.0 synchronized initially |
| UI primitive wrappers | Sampled | Radix dialog/button conventions; not an audit of dependency internals |
| CLI integration source | Fully inspected contract boundary | cli/progress/global_definition/project_config/database/create/build/component_core; scaffold selection/generation sampled in depth |
| CLI requested documentation | Fully inspected | README, audit index, architecture, requirements, decisions, handoff, test/version reports |
| Template | Partially inspected | pinora.toml + known layout; runtime/hardware excluded |
| Baseline interface | Build inspected; no baseline screenshot captured | No native baseline launched before audit record |
| Cargo/Bun dependencies | Excluded internals | Manifests/lock state reviewed; no dependency security audit claimed |
| User projects, registry contents, credentials | Excluded | Tests use isolated synthetic or generated projects |
| Hardware/macOS/Linux/packaging | Excluded runtime | No device operations or release request |

## Final coverage extension

All new Rust modules and application-specific frontend files inspected and compiled.
Native tests cover discovery, store and actual worker/process supervision. Native
Tauri IPC exercised via real isolated creation, diagnostics/settings, portfolio
refresh and log export. Browser UI suite covers 21 assertions with labeled fake
IPC; both themes at all requested sizes visually reviewed. No baseline screenshot
or native all-size certification is claimed. Hardware/template runtime and other
OS checks remain excluded; dependency-internal security audit not performed.
