# Acceptance and traceability matrix

All requirements implemented for the Windows host milestone. Evidence is scoped;
see TEST_REPORT.md for unperformed hardware/platform/generated-app checks.

| Requirement | Screen/action → IPC/source of truth | Persistence | Acceptance evidence / boundary |
| --- | --- | --- | --- |
| REQ-0001 | Portfolio → load_workspace → discovery/load_at/config/registry_path | CLI JSON read only | Rust missing/corrupt/moved/absolute/duplicate tests; native isolated registry displayed; no exhaustive permission-denied repro |
| REQ-0002 | Local metadata/settings → Store::update/read | schema 1, atomic + .bak, save lock | Rust corruption/schema/backup/restart/CLI-file preservation; native CLI-path save |
| REQ-0003 | Create/Activity → start/list/stop/export_operation → Jobs + worker + ProcessTree | 50 summaries; 20×400 session log tails | Rust subprocess/exit/stream/descendant and cross-runner lease tests; real native 259-line successful run/export; Windows only cancellation |
| REQ-0004 | Create → start_operation → prepare → verified CLI | CLI alone registers | Rust + Zod naming parity/argument checks; UI listener/total/cancel tests; actual native local creation, refresh, inspect; remote argument path validated but real Studio remote generation unexecuted |
| REQ-0005 | Shell/portfolio/command search → validated bridge | Settings view/theme; metadata favorite/group/tags | UI search/list/grid/themes/command/Escape/resize screenshots; native authored shell |
| REQ-0006 | Architecture/source/identity/workflows → inspected metadata/manifests/recipes | Latest actual run summary | Rust discovery/allowlist; part/source selection UI; native actual generated project map; full firmware/dev execution unperformed |
| REQ-0007 | Open project → native picker → import_project | Studio catalog association only | Backend canonicalization/config inspection, generic-folder and duplicate tests; picker cancellation UI test; CLI registry never written by Studio |
| REQ-0008 | Settings → tool_diagnostics/save_settings | explicit executable/template/theme | Native installed-CLI mismatch and corrected help/version verification; UI themes and settings |
| REQ-0009 | Plan → save_metadata | UUID+canonical location, notes/tags/collection/tasks/milestones | Rust plan restart without CLI JSON changes; browser plan/task save/reload; explicit Save plan required |
| REQ-0010 | All views → accessible buttons/Radix dialogs/state | appearance | 21 UI checks, both-theme/three-size screenshots, native smoke; limits documented |
| REQ-0011 | Version/module/docs → package authority/check-versions | 0.1.0 | version parity, full records, no release/device/reference writes |

No optional due dates, hardware actions, telemetry, cloud, collaboration or universal
plugin platform were introduced. No decorative placeholder actions remain. Generic
folders and unknown metadata expose explanations and local organization only.

Native plan acceptance extension: actual Tauri UI note save succeeded, full process
restart restored the note, and the generated project's CLI configuration SHA-256
was unchanged. Evidence: native-plan-check.json, native-planning-result.txt,
restart-check.json, native-planning-saved.jpg and native-planning-restored.jpg under
2026-11-05-integration. This adds native persistence evidence to REQ-0002/0009.
