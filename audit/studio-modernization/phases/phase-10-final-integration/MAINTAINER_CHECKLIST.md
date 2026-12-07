# Pinora Studio — Maintainer Verification & Release Checklist

Perform these steps manually before merging `feature/studio-modernization` into `main` or publishing a public release:

## 1. Interactive Native Desktop Smoke Test (Isolated Environment)
- [ ] Launch `src-tauri/target/release/pinora_studio.exe` with isolated temporary `PINORA_HOME`, `PINORA_STUDIO_HOME`, and `WEBVIEW2_USER_DATA_FOLDER`.
- [ ] Navigate across all 7 primary workspaces (`Ctrl+1`..`Ctrl+7`), Settings (`Ctrl+,`), and Command Palette (`Ctrl+K`) in both Graphite dark and Paper light themes.
- [ ] Verify native file/directory pickers open cleanly and cancel gracefully without error.
- [ ] Verify **Open in VS Code** and **Open folder** work on a local project or repository checkout.
- [ ] Open **Studio (`Ctrl+7`)**, verify embedded build metadata shows `0.1.0`, `com.adeun.pinora-studio`, and commit `745d823`, test **Check GitHub**, and test **Diagnostics & Export → Save export…** confirming `<HOME>` redaction.
- [ ] Close the window normally via the titlebar `X` button and confirm clean exit with zero leftover lock files or background `pinora_studio.exe` processes.

## 2. Optional Host CLI Alignment (`MOD-0007`)
- [ ] If desired, either configure `C:\Dev\Pinora\pinora_cli\target\release\pinora.exe` in **Settings & tools** or install the finalized `pinora_cli` `0.2.0-dev.1+` binary onto `PATH` (replacing the legacy `C:\Users\Owner\.cargo\bin\pinora.exe`).
- [ ] Re-open **CLI (`Ctrl+6`)** to confirm Studio reports the installed CLI as **Compatible**.

## 3. Legacy Data Migration Check (If Existing `%APPDATA%\com.adeun.pinora_studio` Exists)
- [ ] Back up `%APPDATA%\com.adeun.pinora_studio` before first non-isolated launch (optional extra safety; Studio itself never deletes the legacy folder).
- [ ] Launch Studio normally and inspect **Studio → Storage & Migration** to confirm `Migrated safely` or `Already migrated` and verify all existing notes, tasks, favorites, collections, and settings are present.

## 4. Branch Merge (When Ready)
- [ ] Review `git log --oneline origin/main..feature/studio-modernization` and `git diff --stat origin/main..feature/studio-modernization`.
- [ ] Merge preserving phase history:
  ```powershell
  git checkout main
  git merge --no-ff feature/studio-modernization
  git push origin main
  ```

## 5. Future Release Publication (Only When Explicitly Ready)
- [ ] Test install, launch, upgrade, and uninstall of `Pinora Studio_0.1.0_x64_en-US.msi` and `Pinora Studio_0.1.0_x64-setup.exe` in a clean Windows VM/Sandbox.
- [ ] Configure Windows Authenticode code signing if distributing externally.
- [ ] Decide on release version/tag (e.g., `v0.1.0`), verify `bun run check:versions`, rebuild from the tagged commit, publish checksums, and create the GitHub Release deliberately.
