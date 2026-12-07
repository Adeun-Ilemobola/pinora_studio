# MOD-0017 — Application Bundle Identifier Migration Strategy

- **Date:** 2026-12-06 (Phase 09 — Studio Self-Management)
- **Legacy identifier:** `com.adeun.pinora_studio` (rejected by Tauri 2 NSIS/WiX/macOS/Linux bundlers because `_` is disallowed)
- **Corrected identifier:** `com.adeun.pinora-studio` (strictly `[A-Za-z0-9.-]`)
- **Application version preserved:** `0.1.0`

---

## 1. Impact Audit Across Every Affected Surface

| Surface | Legacy Behavior (`com.adeun.pinora_studio`) | New Behavior (`com.adeun.pinora-studio`) | Migration Strategy |
| --- | --- | --- | --- |
| **Tauri `app_data_dir()`** | `%APPDATA%\com.adeun.pinora_studio` (Windows), `~/Library/Application Support/com.adeun.pinora_studio` (macOS), `~/.local/share/com.adeun.pinora_studio` (Linux) | `%APPDATA%\com.adeun.pinora-studio` (same parent dir, hyphenated folder) | One-time, validated, atomic, non-destructive copy on startup before `Store::new(...)` |
| **Primary store (`studio.json`)** | `%APPDATA%\com.adeun.pinora_studio\studio.json` (schema v1: settings, catalog, metadata, notes, tasks, favorites, collections, history) | `%APPDATA%\com.adeun.pinora-studio\studio.json` | Validated via `serde_json` (`schema_version == 1`), written via temp file + atomic rename, never overwrites newer destination |
| **Backup (`studio.json.bak`)** | `%APPDATA%\com.adeun.pinora_studio\studio.json.bak` | `%APPDATA%\com.adeun.pinora-studio\studio.json.bak` | Copied alongside `studio.json` if valid & readable, via temp file + rename |
| **Lock files (`studio.lock`, `studio.runner.lock`)** | Active cross-process mutation/job locks in legacy dir | Active locks in new dir | **NEVER copied.** If either lock exists in legacy or destination dir, migration is deferred cleanly (`status = "locked"`) so no live writer is interrupted |
| **`PINORA_STUDIO_HOME` override** | Bypasses `app_data_dir()` completely | Still bypasses `app_data_dir()` completely | Migration is **skipped** (`status = "override_active"`) whenever `PINORA_STUDIO_HOME` is set |
| **WebView2 user data (`EBWebView/`)** | `%LOCALAPPDATA%\com.adeun.pinora_studio\EBWebView` | `%LOCALAPPDATA%\com.adeun.pinora-studio\EBWebView` | Managed by Tauri/WebView2 runtime; **not copied** (WebView2 cache/cookies are ephemeral; Studio stores theme and all preferences in `studio.json`, NOT `localStorage`!) |
| **Frontend theme & settings** | Persisted authoritatively in `studio.json` `settings.theme` / `settings.view` | Loaded from migrated `studio.json` automatically | Zero loss; no `localStorage` dependency in production |
| **Application logs (`tauri-plugin-log`)** | Standard Tauri log directory for `com.adeun.pinora_studio` | Standard Tauri log directory for `com.adeun.pinora-studio` | New logs write to new log dir; old logs remain intact read-only |
| **Windows installer / registry identity** | Never previously packaged (blocked by `_`) | NSIS & WiX MSI register under `com.adeun.pinora-studio` | Clean first installer identity; no prior MSI upgrade code exists |

---

## 2. Deterministic State Machine & Safety Guarantees

Executed once during `lib.rs` setup (only when `PINORA_STUDIO_HOME` is unset) via `services::studio::migration::migrate_legacy_data_dir(legacy_dir, target_dir)`:

1. **No legacy `studio.json` present (`legacy_exists == false`):**
   - Return `status = "not_needed"`. Zero filesystem mutations.
2. **Active lock detected (`studio.lock` or `studio.runner.lock` in legacy OR target dir):**
   - Return `status = "locked"`, `requires_user_action = true`. Never copy lock files, never touch either store.
3. **Validate legacy `studio.json` first (bounded read ≤ 16 MiB, must be valid JSON `StudioStore` with `schema_version == 1`):**
   - If legacy `studio.json` is unreadable or corrupt/unsupported schema:
     - Return `status = "legacy_corrupt"`, `requires_user_action = true`. Legacy file is left completely untouched.
4. **If target `studio.json` does NOT exist yet (`!target_exists`):**
   - Create `target_dir` if needed.
   - Acquire temporary exclusive lock `target_dir/studio.lock` (`create_new(true)`, automatically removed on `Drop`).
   - Write validated legacy `studio.json` bytes to `target_dir/studio.json.migrate.tmp`, `sync_all()`, and atomically rename to `target_dir/studio.json`. (If interrupted before rename, only `.migrate.tmp` exists and next startup cleans & retries idempotently!)
   - If `legacy_dir/studio.json.bak` exists and is a regular file (≤ 16 MiB), copy atomically to `target_dir/studio.json.bak` via temp file + rename.
   - **NEVER delete `legacy_dir`** — original legacy data stays intact as a safety archive.
   - Return `status = "migrated"`, `requires_user_action = false`.
5. **If target `studio.json` ALREADY exists (`target_exists`):**
   - Validate target `studio.json` (must parse as valid schema-v1 `StudioStore`). If corrupt → return `status = "destination_corrupt"`, `requires_user_action = true` (never overwrite corrupt destination silently!).
   - Compare parsed JSON values (`legacy_val == target_val`):
     - If identical → return `status = "already_synced"`, `requires_user_action = false` (idempotent on repeated startups!).
     - If **different** valid stores → **DO NOT merge or overwrite either store.** Keep active reads/writes strictly on `target_dir` (no dual-writer split-brain!) and return `status = "conflict"`, `requires_user_action = true`, surfacing both paths clearly in Studio Storage Diagnostics so the maintainer can inspect and reconcile intentionally.

---

## 3. Rollout Behavior When Updated Binary Launches on Maintainer Machine

1. On the first launch of a binary built with `com.adeun.pinora-studio`, Studio detects `%APPDATA%\com.adeun.pinora_studio\studio.json`, validates it, atomically copies `studio.json` (and `studio.json.bak` if present) into `%APPDATA%\com.adeun.pinora-studio\`, and leaves the legacy directory untouched.
2. On all subsequent launches (assuming no new writes to the legacy folder), Studio sees identical data or later changes on the new directory; once the user modifies settings/notes in the new directory while the untouched legacy folder remains archived, Studio writes a small marker file `target_dir/.migrated-from-legacy` recording the exact SHA-256 fingerprint of the migrated legacy file so normal post-migration edits in `target_dir` are recognized as `"already_synced"` rather than a false conflict — while an **unexpected external edit** to the legacy file OR a pre-existing independent target store WITHOUT a matching receipt STILL raises `"conflict"` honestly!
   - *(That receipt-fingerprint check is a critical design detail: without it, the very first save in the new directory would make `legacy != target` on the next launch and cause a false conflict alarm! Recording the SHA-256 of the migrated legacy bytes in `target_dir/.migrated-from-legacy` cleanly distinguishes "normal post-migration evolution" from "true independent conflicting stores"!)*
