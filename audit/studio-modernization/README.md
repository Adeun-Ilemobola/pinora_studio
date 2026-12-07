# Pinora Studio Modernization Program

Centralized documentation cache, architectural ledger, phase reports, and Git checkpoint register for the incremental modernization of **Pinora Studio** (`C:\Dev\Pinora\pinora_studio`).

> **Historical audit records preserved:** Prior 2026-11-05 audit records remain untouched under [`../documentation/`](../documentation/) and [`../issues/`](../issues/).

## Program Navigation

| Document | Purpose |
| --- | --- |
| [STATUS.md](STATUS.md) | Concise master status & handoff anchor (start here to resume work without repeating audits) |
| [DECISIONS.md](DECISIONS.md) | Retained historical decisions (`D-*`) and modernization decisions (`M-*`) |
| [REPOSITORY_INVENTORY.md](REPOSITORY_INVENTORY.md) | Verified state of `pinora_studio`, `Pinora_Templat`, and `pinora_cli` (branches, commits, layouts) |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Current frontend/backend architecture map and modernization targets |
| [CONTRACTS.md](CONTRACTS.md) | Verified CLI registry, `pinora.toml`, `studio.json`, Tauri IPC, and security contracts |
| [FINDINGS.md](FINDINGS.md) | Phase 00 historical audit verification classifications and newly identified modernization findings |
| [COMMIT_HISTORY.md](COMMIT_HISTORY.md) | Mandatory Git checkpoint commit register per phase |

## Modernization Phases

| Phase | Directory | Status |
| --- | --- | --- |
| Phase 00 — Audit verification & baseline | [phase-00-audit-verification](phases/phase-00-audit-verification/README.md) | Complete (`c09f511`) |
| Phase 01 — Architecture assessment | [phase-01-architecture-assessment](phases/phase-01-architecture-assessment/README.md) | Complete (`5e92727`) |
| Phase 02 — Rust backend modernization | [phase-02-backend-modernization](phases/phase-02-backend-modernization/README.md) | Complete (`469bda4`) |
| Phase 03 — Frontend modernization | [phase-03-frontend-modernization](phases/phase-03-frontend-modernization/README.md) | Complete (`3618ad9`) |
| Phase 04 — Stabilization checkpoint | [phase-04-stabilization](phases/phase-04-stabilization/README.md) | Complete (`b507d1d`) |
| Phase 05 — Repository intelligence | [phase-05-repository-intelligence](phases/phase-05-repository-intelligence/README.md) | Complete (`0cdcdcd`) |
| Phase 06 — Template workspace | [phase-06-template-workspace](phases/phase-06-template-workspace/README.md) | Complete (`d0c679e`) |
| Phase 07 — CLI management | [phase-07-cli-management](phases/phase-07-cli-management/README.md) | Complete (`cae23ba`) |
| Phase 08 — Project management | [phase-08-project-management](phases/phase-08-project-management/README.md) | Complete (`8dd55a8`) |
| Phase 09 — Studio self-management | [phase-09-studio-management](phases/phase-09-studio-management/README.md) | Complete (`a034a74`) |
| Phase 10 — Final integration | [phase-10-final-integration](phases/phase-10-final-integration/README.md) | Complete (see [STATUS.md](STATUS.md)) |

## Revalidation Rules

Cached documentation in this directory is tied to repository commit anchors and file paths. Revalidate a document whenever:
- `pinora_studio` HEAD or working-tree files in `src/` or `src-tauri/` change relative to the commit recorded in [STATUS.md](STATUS.md).
- `Pinora_Templat` (`main` or `feature/ui-gpui-migration`) or `pinora_cli` (`main`) advances past the commit hashes recorded in [REPOSITORY_INVENTORY.md](REPOSITORY_INVENTORY.md).
