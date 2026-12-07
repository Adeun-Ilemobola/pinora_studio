# Pinora Studio — Final Release Artifacts (Phase 10)

All artifacts below were built cleanly via `bun run tauri build` (`TAURI_BUILD_EXIT=0`, `50.40s` optimized release compile + WiX MSI & NSIS bundle generation) from the exact, clean, validated application source commit **`745d823d4711ed2114252b81529aa78c76551890`** (no application code changes occurred after this commit).

## Build Metadata

- **Product Name:** `Pinora Studio`
- **Authoritative Version:** `0.1.0`
- **Bundle Identifier:** `com.adeun.pinora-studio` (`MOD-0017` resolved)
- **Embedded Source Commit:** `745d823d4711ed2114252b81529aa78c76551890` (`745d823`)
- **Build Branch:** `feature/studio-modernization`
- **Build Profile / Target:** `release` / `x86_64-pc-windows-msvc`
- **Build Timestamp (UTC):** `2026-12-07T07:05Z` (`build_clock`, `2026-12-06` local MST)
- **Code Signing Status:** **Unsigned** (local verification build; no Authenticode certificate configured)
- **Git Tracking Status:** **Gitignored** under `src-tauri/target/release/` (never committed or uploaded)
- **Host Installation Status:** **Not installed** on the maintainer's workstation (per Phase 10 boundary)

## Artifact Inventory & SHA-256 Checksums

| Artifact Type | File Name | Local Path (Gitignored) | Size (Bytes / MiB) | SHA-256 |
| --- | --- | --- | ---: | --- |
| Standalone Release Executable | `pinora_studio.exe` | `src-tauri/target/release/pinora_studio.exe` | `16,950,784 B` (`16.17 MiB`) | `283583674D09FC7AB0036AF9E0F3FE90BB332F6D72875C0858B289BF4DE55280` |
| Windows x64 WiX MSI Installer | `Pinora Studio_0.1.0_x64_en-US.msi` | `src-tauri/target/release/bundle/msi/Pinora Studio_0.1.0_x64_en-US.msi` | `5,984,256 B` (`5.71 MiB`) | `63058D846A35CA97E31725BFB1A88DA7FB004C4FE6FB55806865C30A5A7448F4` |
| Windows x64 NSIS Setup Installer | `Pinora Studio_0.1.0_x64-setup.exe` | `src-tauri/target/release/bundle/nsis/Pinora Studio_0.1.0_x64-setup.exe` | `4,284,579 B` (`4.09 MiB`) | `5BD8868040E9D56C3D55EA515D3BFB6F78B92D432882076E8340CD77F1E90500` |

## Runtime Verification of Packaged Release Executable

Verified via `powershell -ExecutionPolicy Bypass -File test/verify-native-lifecycle.ps1 -Executable src-tauri/target/release/pinora_studio.exe`:
- `STARTUP_TO_HWND_MS=155`, `SHUTDOWN_MS=78`, `GRACEFUL=True`, `FORCED_KILL=False`, `EXIT_CODE=0`
- `HOST_WS_MB=40.02`, `HOST_PRIV_MB=8.95`, `WV2_CHILD_COUNT=1`, `WV2_WS_MB=121.88`, `WV2_PRIV_MB=34.40`, `IDLE_3S_CPU_MS=0`
- `RETAINED_LOCKS=0`, `REMAINING_CHILDREN=0`, `TEMP_CLEANED=True`
