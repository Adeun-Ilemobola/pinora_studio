# Version and release

Authoritative Studio version: package.json **0.1.0**. UI labels derive from this
value through src/lib/version.ts. `bun run check:versions` validates native
Cargo.toml, Cargo.lock and tauri.conf.json representations and fails on drift.
All agree. No development-milestone version bump was needed.

CLI 0.1.0 and generated app/template 0.8.0-alpha are independent; detected app
version comes from its UI package manifest and provenance from template.json.
Local generation's null source revision remains unknown. Source baseline:
94631d5991f55f411e51d29b274c9e94d03ae3f0; changes uncommitted.

No release candidate requested or prepared. release/ holds its README only.
Native debug test binaries are ordinary builds, not approved distribution.
No installer, tag, push, promotion, installation, deployment or publication.
A future release requires explicit request, immutable candidate output and its
platform/packaging/runtime gates; current host tests do not certify hardware.
