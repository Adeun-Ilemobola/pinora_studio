import { describe, expect, test } from "bun:test";
import {
  PRIMARY_NAV_ITEMS,
  resolveBreadcrumb,
} from "../src/app/navigation/routes";
import {
  TemplateWorkspaceSnapshotSchema,
  describeComponentCategory,
  describeComponentOrigin,
  describeDiagnosticSeverity,
  describeRelationshipKind,
  describeWorkspaceStatus,
  formatFileSize,
} from "../src/services/template";

describe("Phase 06 Template workspace schemas, navigation, and helpers", () => {
  test("TemplateWorkspaceSnapshot validates complete and missing-workspace payloads", () => {
    const baseRepo = {
      id: "pinora_template",
      name: "Pinora Template",
      purpose: "ESP32 firmware templates, shared protocol, and UI reference",
      owner: "Adeun-Ilemobola",
      repo: "Pinora_Templat",
      remote_url: "https://github.com/Adeun-Ilemobola/Pinora_Templat",
      configured_local_path: null,
      resolved_local_path: "C:/work/Pinora_Templat",
      local_path_source: "sibling",
      local: {
        status: "ready",
        git_available: true,
        git_version: "git version 2.55.0",
        root: "C:/work/Pinora_Templat",
        active_branch: "feature/ui-gpui-migration",
        detached_head: false,
        head_commit: {
          sha: "f38253e89e8cd561573e46f39d23a5fdb5a7061c",
          short_sha: "f38253e",
          author: "Adeun",
          date: "2026-12-04T12:00:00Z",
          subject: "test(lidar): verify 3D Point Map",
          parents: [],
          refs: [],
          files_changed: null,
          insertions: null,
          deletions: null,
          remote_present: null,
          html_url: null,
        },
        upstream_branch: "origin/feature/ui-gpui-migration",
        tracking_ahead: 0,
        tracking_behind: 0,
        tracking_status: "up_to_date",
        remotes: [],
        local_branches: [],
        remote_tracking_branches: [],
        tags: [],
        working_tree: {
          clean: false,
          staged: 0,
          unstaged: 4,
          untracked: 3,
          renamed: 0,
          deleted: 0,
          conflicted: 0,
          total: 7,
          truncated: false,
          files: [],
        },
        manifest_version: "0.8.0-alpha",
        manifest_source: "pinora.toml",
        observed_at: 1_700_000_000_000,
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
        html_url: "https://github.com/Adeun-Ilemobola/Pinora_Templat",
        branches: [],
        tags: [],
        observed_at: null,
        stale: false,
        rate_limit: null,
        error: null,
      },
      sync: {
        state: "offline",
        comparison_ref: null,
        remote_branch: null,
        remote_sha: null,
        ahead: null,
        behind: null,
        detail: "Local-only check.",
      },
      diagnostics: [],
      last_refreshed_at: 1_700_000_000_000,
    };

    const ready = TemplateWorkspaceSnapshotSchema.parse({
      template_name: "Pinora_Template",
      declared_version: "0.8.0-alpha",
      root_path: "C:/work/Pinora_Templat",
      path_source: "sibling",
      workspace_status: "ready",
      repository: baseRepo,
      manifest: {
        status: "valid",
        relative_path: "pinora.toml",
        schema_version: 1,
        project_name: "Pinora_Template",
        project_version: "0.8.0-alpha",
        declared_paths: { firmware: "Firmware_Templates", ui: "UI" },
        ui_config: {},
        firmware_config: {},
        protocol_config: {},
        extra_fields: [],
        error: null,
      },
      components: [],
      firmware: null,
      protocol: null,
      ui_variants: [],
      configs: [],
      commands: [],
      relationships: [],
      docs: [],
      tests: [],
      diagnostics: [
        {
          id: "diag:mod0007-ui-config-mismatch",
          severity: "warning",
          category: "compatibility",
          title: "UI mismatch",
          detail: "pinora.toml vs justfile",
          relative_path: "pinora.toml",
          remediation: null,
        },
      ],
      observed_at: 1_700_000_000_000,
      from_cache: false,
      fingerprint: "0123456789abcdef",
    });

    expect(ready.workspace_status).toBe("ready");
    expect(ready.diagnostics).toHaveLength(1);

    const missing = TemplateWorkspaceSnapshotSchema.parse({
      ...ready,
      root_path: null,
      path_source: "none",
      workspace_status: "not_configured",
      manifest: { ...ready.manifest, status: "missing" },
    });
    expect(missing.workspace_status).toBe("not_configured");
  });

  test("Template status, classification, relationship, and size helpers map cleanly", () => {
    expect(describeWorkspaceStatus("ready")).toEqual({
      label: "Workspace ready",
      tone: "ok",
    });
    expect(describeWorkspaceStatus("not_configured")).toEqual({
      label: "Not configured",
      tone: "muted",
    });
    expect(describeComponentCategory("firmware")).toBe("Firmware");
    expect(describeComponentCategory("ui")).toBe("Desktop UI");
    expect(describeComponentOrigin("declared_missing")).toEqual({
      label: "Missing declared",
      tone: "error",
    });
    expect(describeDiagnosticSeverity("warning")).toEqual({
      label: "Warning",
      tone: "warn",
    });
    expect(describeRelationshipKind("declared_dependency")).toEqual({
      label: "Declared dependency",
      tone: "ok",
    });
    expect(formatFileSize(512)).toBe("512 B");
    expect(formatFileSize(4096)).toBe("4.0 KB");
  });

  test("centralized navigation registers Template with non-conflicting Ctrl+5 shortcut", () => {
    const shortcuts = PRIMARY_NAV_ITEMS.map(i => i.shortcutKey);
    expect(new Set(shortcuts).size).toBe(shortcuts.length);
    const tplNav = PRIMARY_NAV_ITEMS.find(item => item.route === "template");
    expect(tplNav?.shortcutKey).toBe("5");
    expect(resolveBreadcrumb("template", {})).toBe("Template");
  });
});
