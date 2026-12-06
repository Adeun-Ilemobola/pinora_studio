# CLI adapter contract

Verified current source at `C:/Dev/Pinora/pinora_cli`; references are read-only.
Safe binary help/version checked at `target/debug/pinora.exe`: pinora 0.1.0;
help matches current explicit parser. No snapshot drift found at this boundary.

- create NAME --path PARENT [--template LOCAL | --ref BRANCH]: scaffold only;
  never append --dev. Parent exists; destination absent. Names match CLI's
  3–100 ASCII, first letter, alphanumeric/underscore, reserved-device exclusion.
- build/check/test/dev: native executable arguments, verified project cwd.
  CLI invokes just recipes. dev installs dependencies and can remain active.
- run flashes/monitors. Excluded from initial Studio controls: no verified port flow.
- listcomponents is human text; add verifies source. No JSON/dry-run/cancel API.
- Registry is PINORA_HOME/esp_rust_projects.json or home. Child and Studio share
  effective environment. Registry read errors remain errors; Studio never writes it.
- Local ProjectConfig: project_name, firmware_path, ui_path, id (UUID),
  build_command, flash_command, install_components. Relative paths resolve against
  actual metadata root. Registry absolute paths are hints for ancestor discovery;
  verify local config and UUID. Metadata strings are never evaluated as commands.
- Progress: task/stage/message/detail nullable/step/total; stages Started, Step,
  Finished, Failed. Ordinary stdout and stderr coexist. Exit status is authoritative.
  Unknown total indeterminate; clamp known values. Studio adds operation UUID,
  project/location key, stream, monotonic receipt sequence and time.
- Current template: pinora.toml project version separate from CLI/Studio;
  .pinora/template.json source/revision/cli_version. Null revision remains unknown.
- Windows C:/p UUID-derived targets and owners belong to CLI. Do not copy algorithm
  into Studio or delete reservations. Serialize jobs including dev; no device runtime.
