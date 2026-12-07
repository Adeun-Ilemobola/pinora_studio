import { describe, expect, test } from "bun:test";
import {
  PRIMARY_NAV_ITEMS,
  resolveBreadcrumb,
} from "../src/app/navigation/routes";
import {
  describeDiagnosticSeverity,
  describeHealthStatus,
  describeMigrationStatus,
  describeStoreStatus,
  describeVersionComparison,
  DiagnosticExportPreviewSchema,
  formatBytes,
  StudioInfoSnapshotSchema,
} from "../src/services/studio";

describe("Phase 09 Studio self-management schemas, navigation, and helpers", () => {
  test("StudioInfoSnapshotSchema validates complete and minimal payloads", () => {
    const sample = {
      inspected_at: 1_733_500_000_000,
      build: {
        app_name: "Pinora Studio",
        version: "0.1.0",
        identifier: "com.adeun.pinora-studio",
        git_sha: "462605c3b9080a1e9f7658ce791813cf268a2539",
        git_short_sha: "462605c",
        git_branch: "feature/studio-modernization",
        git_dirty: "false",
        build_timestamp: "2026-12-06T20:00:00Z",
        build_timestamp_source: "source_date_epoch",
        profile: "debug",
        target: "x86_64-pc-windows-msvc",
        target_os: "windows",
        target_arch: "x86_64",
        rustc_version: "rustc 1.93.0",
      },
      versions: {
        running_version: "0.1.0",
        package_json_version: "0.1.0",
        cargo_toml_version: "0.1.0",
        tauri_conf_version: "0.1.0",
        source_available: true,
        source_aligned: true,
        running_matches_source_version: true,
        running_matches_source_commit: true,
        comparison_status: "aligned",
        comparison_detail:
          "Running binary v0.1.0 matches local source checkout.",
      },
      studio_repo: {
        id: "pinora_studio",
        name: "Pinora Studio",
        purpose: "Desktop management workbench",
        owner: "Adeun-Ilemobola",
        repo: "pinora_studio",
        remote_url: "https://github.com/Adeun-Ilemobola/pinora_studio",
        configured_local_path: null,
        resolved_local_path: "C:/Dev/Pinora/pinora_studio",
        local_path_source: "workspace",
        local: {
          status: "available",
          git_available: true,
          git_version: "git version 2.55.0",
          root: "C:/Dev/Pinora/pinora_studio",
          active_branch: "feature/studio-modernization",
          detached_head: false,
          head_commit: null,
          upstream_branch: null,
          tracking_ahead: null,
          tracking_behind: null,
          tracking_status: "synced",
          remotes: [],
          local_branches: [],
          remote_tracking_branches: [],
          tags: [],
          working_tree: {
            clean: true,
            staged: 0,
            unstaged: 0,
            untracked: 0,
            renamed: 0,
            deleted: 0,
            conflicted: 0,
            total: 0,
            truncated: false,
            files: [],
          },
          manifest_version: "0.1.0",
          manifest_source: "package.json",
          observed_at: 1_733_500_000_000,
          error: null,
        },
        remote: {
          status: "not_loaded",
          description: null,
          default_branch: null,
          visibility: null,
          archived: false,
          pushed_at: null,
          open_issues_count: null,
          html_url: "https://github.com/Adeun-Ilemobola/pinora_studio",
          branches: [],
          tags: [],
          observed_at: null,
          stale: false,
          rate_limit: null,
          error: null,
        },
        sync: {
          state: "unknown",
          comparison_ref: null,
          remote_branch: null,
          remote_sha: null,
          ahead: null,
          behind: null,
          detail: "Remote check has not been requested.",
        },
        diagnostics: [],
        last_refreshed_at: 1_733_500_000_000,
      },
      releases: {
        remote_status: "not_checked",
        releases: [],
        tags: [],
        note: "Remote GitHub releases have not been checked in this session.",
      },
      health: [
        {
          id: "studio_app",
          name: "Pinora Studio Application",
          category: "application",
          status: "healthy",
          summary: "v0.1.0 (com.adeun.pinora-studio)",
          detail: "Running binary aligns with local checkout.",
          cached: false,
        },
        {
          id: "template_workspace",
          name: "Pinora Template Workspace",
          category: "template",
          status: "not_inspected",
          summary: "Not inspected yet",
          detail: "Open Template workspace to inspect.",
          cached: false,
        },
      ],
      storage: {
        app_data_dir: "C:/Users/Test/AppData/Roaming/com.adeun.pinora-studio",
        active_store_path:
          "C:/Users/Test/AppData/Roaming/com.adeun.pinora-studio/studio.json",
        pinora_studio_home_override: false,
        schema_version: 1,
        store_status: "valid",
        store_size_bytes: 2048,
        backup_path:
          "C:/Users/Test/AppData/Roaming/com.adeun.pinora-studio/studio.json.bak",
        backup_exists: true,
        store_lock_present: false,
        runner_lock_present: false,
        migration: {
          status: "migrated",
          legacy_dir: "C:/Users/Test/AppData/Roaming/com.adeun.pinora_studio",
          target_dir: "C:/Users/Test/AppData/Roaming/com.adeun.pinora-studio",
          detail: "Copied studio.json atomically and preserved legacy archive.",
          requires_user_action: false,
          backup_copied: true,
        },
        cache_summary: ["Repositories cache: 1 repo"],
        diagnostics: [],
      },
      diagnostics: [],
      capabilities: {
        supports_tree_stop: true,
        platform: "windows",
      },
    };

    const parsed = StudioInfoSnapshotSchema.parse(sample);
    expect(parsed.build.identifier).toBe("com.adeun.pinora-studio");
    expect(parsed.storage.migration.status).toBe("migrated");
    expect(parsed.health[1]?.status).toBe("not_inspected");

    // Verify DiagnosticExportPreviewSchema validates redacted export preview.
    const preview = DiagnosticExportPreviewSchema.parse({
      format: "markdown",
      include_local_paths: false,
      redaction_notes: ["User home directory replaced with <HOME>."],
      excluded_categories: ["GitHub tokens", "Project notes and tasks"],
      content: "# Pinora Studio Diagnostics\n- Store: <HOME>/studio.json\n",
      byte_length: 58,
    });
    expect(preview.include_local_paths).toBe(false);
    expect(preview.content).toContain("<HOME>");
  });

  test("Studio status, migration, health, severity, and byte helpers classify accurately", () => {
    expect(describeVersionComparison("aligned")).toEqual({
      label: "Aligned with source",
      tone: "ok",
    });
    expect(describeVersionComparison("version_drift")).toEqual({
      label: "Version drift detected",
      tone: "error",
    });
    expect(describeHealthStatus("not_inspected")).toEqual({
      label: "Not inspected yet",
      tone: "muted",
    });
    expect(describeHealthStatus("incompatible")).toEqual({
      label: "Incompatible",
      tone: "error",
    });
    expect(describeMigrationStatus("conflict")).toEqual({
      label: "Manual review needed",
      tone: "warn",
    });
    expect(describeMigrationStatus("already_synced")).toEqual({
      label: "Already migrated",
      tone: "ok",
    });
    expect(describeStoreStatus("corrupt")).toEqual({
      label: "Corrupt JSON",
      tone: "error",
    });
    expect(describeDiagnosticSeverity("warning")).toEqual({
      label: "Warning",
      tone: "warn",
    });
    expect(formatBytes(null)).toBe("—");
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(2048)).toBe("2.0 KB");
    expect(formatBytes(2 * 1024 * 1024)).toBe("2.00 MB");
  });

  test("centralized navigation registers Studio with non-conflicting Ctrl+7 shortcut", () => {
    const shortcuts = PRIMARY_NAV_ITEMS.map(item => item.shortcutKey);
    expect(new Set(shortcuts).size).toBe(shortcuts.length);
    const studioNav = PRIMARY_NAV_ITEMS.find(item => item.route === "studio");
    expect(studioNav?.shortcutKey).toBe("7");
    expect(studioNav?.shortcutHint).toBe("Ctrl+7");
    expect(resolveBreadcrumb("studio", {})).toBe("Studio & Diagnostics");
  });
});
