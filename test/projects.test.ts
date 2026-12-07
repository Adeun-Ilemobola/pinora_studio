import { describe, expect, test } from "bun:test";
import {
  ProjectCreationOptionsSchema,
  ProjectCreationPreviewSchema,
  ProjectDetailSnapshotSchema,
  matchesPortfolioFilter,
  metadataFormatLabel,
  operationGateBadge,
  registryProvenanceLabel,
  uiVariantLabel,
} from "../src/services/projects";
import { ProjectSchema, WorkspaceSchema } from "../src/services/schemas";
import { hasFingerprintChanged } from "../src/state/syncHelpers";

const SAMPLE_GPUI_PROJECT = ProjectSchema.parse({
  key: "11111111-1111-4111-8111-111111111111|c:/dev/gpui_demo",
  id: "11111111-1111-4111-8111-111111111111",
  name: "gpui_demo",
  root: "C:\\Dev\\gpui_demo",
  kind: "pinora",
  status: "ready",
  diagnostic: "Schema v2 composable project configuration inspected.",
  registered: true,
  workflows: ["build", "check", "test", "dev"],
  parts: [
    {
      kind: "firmware",
      label: "Firmware",
      path: "C:\\Dev\\gpui_demo\\Firmware",
      available: true,
      evidence: "Cargo.toml inspected",
      provider: "esp_idf_rust",
      framework: "ESP-IDF Rust",
      origin: "declared_and_found",
      version: "0.9.0",
      external: false,
    },
    {
      kind: "ui",
      label: "Desktop app (GPUI)",
      path: "C:\\Dev\\gpui_demo\\UI_GPUI",
      available: true,
      evidence: "Cargo.toml inspected (gpui-kit verified)",
      provider: "gpui",
      framework: "GPUI (gpui-kit)",
      origin: "declared_and_found",
      version: "0.9.0",
      external: false,
    },
  ],
  sources: [],
  provenance: { schema_version: 1, cli_version: "0.2.0-dev.1", sources: {} },
  app_version: "0.9.0",
  schema_version: 2,
  metadata_format: "v2_composable",
  registry_sources: ["modern_index"],
  registry_conflict: null,
  ui_variant: "gpui",
  workflow_engine: "providers-v1",
  profile: "gpui_dev",
  project_version: "0.9.0",
  has_git: true,
  git_branch: "main",
  has_pinora_toml: true,
  component_providers: { firmware: "esp_idf_rust", ui: "gpui" },
  compatibility: "compatible",
  diagnostic_count: 0,
});

const SAMPLE_LEGACY_TAURI = ProjectSchema.parse({
  key: "22222222-2222-4222-8222-222222222222|c:/dev/legacy_demo",
  id: "22222222-2222-4222-8222-222222222222",
  name: "legacy_demo",
  root: "C:\\Dev\\legacy_demo",
  kind: "pinora",
  status: "incomplete",
  diagnostic: "Firmware/UI path missing.",
  registered: false,
  workflows: [],
  parts: [
    {
      kind: "ui",
      label: "Desktop app (Tauri)",
      path: "C:\\Dev\\legacy_demo\\UI",
      available: true,
      evidence: "package.json inspected",
      provider: "tauri",
      framework: "Tauri 2 + React",
      origin: "declared_and_found",
    },
  ],
  sources: [],
  provenance: null,
  app_version: "0.8.0-alpha",
  schema_version: 1,
  metadata_format: "v1_legacy",
  registry_sources: ["studio_catalog"],
  ui_variant: "tauri",
  compatibility: "incompatible",
  diagnostic_count: 2,
});

describe("Phase 08 project management schemas, filters, and helpers", () => {
  test("validates dual-registry workspace, detail snapshot, creation options, and preview", () => {
    const ws = WorkspaceSchema.parse({
      projects: [SAMPLE_GPUI_PROJECT, SAMPLE_LEGACY_TAURI],
      registry_path: "C:\\Users\\test\\esp_rust_projects.json",
      registry_error: null,
      modern_registry_path: "C:\\Users\\test\\.pinora\\projects.json",
      modern_registry_error: null,
      modern_registry_count: 1,
      legacy_registry_count: 0,
      unresolved_legacy_count: 0,
      store_path: "C:\\Users\\test\\studio.json",
      store: {
        schema_version: 1,
        settings: {
          cli_path: "",
          template_path: "",
          theme: "dark",
          view: "grid",
        },
        catalog: [],
        metadata: {},
        history: [],
      },
    });
    expect(ws.modern_registry_count).toBe(1);

    const detail = ProjectDetailSnapshotSchema.parse({
      project: SAMPLE_GPUI_PROJECT,
      inspected_at: 1700000000000,
      from_cache: false,
      components: [
        {
          id: "comp:ui",
          role: "ui",
          label: "Desktop app (GPUI)",
          relative_path: "UI_GPUI",
          absolute_path: "C:\\Dev\\gpui_demo\\UI_GPUI",
          provider: "gpui",
          framework: "GPUI (gpui-kit)",
          origin: "declared_and_found",
          available: true,
          external: false,
          version: "0.9.0",
          manifest_path: "UI_GPUI/Cargo.toml",
          build_system: "Cargo (Native GPUI)",
          dependencies: ["gpui-kit"],
          commands: [],
          issues: [],
        },
      ],
      pinora_toml: null,
      config_files: [],
      commands: [],
      diagnostics: [],
      git: {
        available: true,
        status: "ready",
        branch: "main",
        detached: false,
        is_dirty: false,
        staged: 0,
        unstaged: 0,
        untracked: 0,
        ahead: 0,
        behind: 0,
        remotes: [],
        recent_commits: [],
      },
      operations: [
        {
          action: "build",
          target: "ui",
          label: "Build desktop UI",
          status: "available",
          reason: "Verified",
          command_preview: "pinora build --ui",
          writes_hardware: false,
        },
      ],
      unknown_fields: [],
    });
    expect(detail.components[0].provider).toBe("gpui");

    const options = ProjectCreationOptionsSchema.parse({
      cli_compatible: true,
      cli_supports_composable: true,
      cli_supports_legacy: true,
      cli_version: "pinora 0.2.0-dev.1",
      cli_status: "compatible",
      cli_detail: "OK",
      config_status: "using_defaults",
      active_profile: "default",
      profiles: [
        {
          name: "default",
          is_active: true,
          template: "classic_template",
          firmware: null,
          ui: null,
          protocol: null,
        },
      ],
      sources: [
        {
          name: "classic_template",
          kind: "git",
          provider: "legacy_template",
          location: "https://github.com/Adeun-Ilemobola/Pinora_Templat.git",
          reference: "main",
          commit: null,
          subdirectory: null,
        },
      ],
      provider_rules: ["Single UI slot"],
    });
    expect(options.cli_supports_composable).toBe(true);

    const preview = ProjectCreationPreviewSchema.parse({
      valid: true,
      is_dry_run: false,
      preview_note: "Expected plan",
      project_name: "demo_app",
      destination_path: "C:\\Dev\\demo_app",
      destination_exists: false,
      expected_components: [
        {
          role: "ui",
          provider: "gpui",
          expected_path: "UI_GPUI",
          source_name: "gpui_src",
          source_kind: "local",
          source_location: "C:\\Dev\\Pinora_Templat\\UI_GPUI",
        },
      ],
      command_executable: "pinora",
      command_args: ["create", "demo_app", "--path", "C:\\Dev"],
      command_preview: "pinora create demo_app --path C:\\Dev",
      prerequisites: [],
      warnings: [],
      errors: [],
    });
    expect(preview.is_dry_run).toBe(false);
  });

  test("portfolio filters and formatting helpers distinguish modern, legacy, GPUI, Tauri, and health", () => {
    expect(matchesPortfolioFilter(SAMPLE_GPUI_PROJECT, "modern")).toBe(true);
    expect(matchesPortfolioFilter(SAMPLE_GPUI_PROJECT, "legacy")).toBe(false);
    expect(matchesPortfolioFilter(SAMPLE_GPUI_PROJECT, "gpui")).toBe(true);
    expect(matchesPortfolioFilter(SAMPLE_GPUI_PROJECT, "tauri")).toBe(false);
    expect(matchesPortfolioFilter(SAMPLE_GPUI_PROJECT, "firmware")).toBe(true);
    expect(matchesPortfolioFilter(SAMPLE_GPUI_PROJECT, "registered")).toBe(true);
    expect(matchesPortfolioFilter(SAMPLE_GPUI_PROJECT, "healthy")).toBe(true);
    expect(matchesPortfolioFilter(SAMPLE_GPUI_PROJECT, "attention")).toBe(false);

    expect(matchesPortfolioFilter(SAMPLE_LEGACY_TAURI, "legacy")).toBe(true);
    expect(matchesPortfolioFilter(SAMPLE_LEGACY_TAURI, "tauri")).toBe(true);
    expect(matchesPortfolioFilter(SAMPLE_LEGACY_TAURI, "studio_only")).toBe(true);
    expect(matchesPortfolioFilter(SAMPLE_LEGACY_TAURI, "attention")).toBe(true);
    expect(matchesPortfolioFilter(SAMPLE_LEGACY_TAURI, "healthy")).toBe(false);

    expect(uiVariantLabel("gpui")).toBe("GPUI");
    expect(uiVariantLabel("multi")).toBe("GPUI + Tauri");
    expect(metadataFormatLabel(SAMPLE_GPUI_PROJECT)).toBe("Schema v2");
    expect(metadataFormatLabel(SAMPLE_LEGACY_TAURI)).toBe("Legacy v1");
    expect(registryProvenanceLabel(SAMPLE_GPUI_PROJECT)).toBe(
      "Modern index (projects.json)"
    );
    expect(operationGateBadge("unsupported_cli").tone).toBe("warn");
    expect(operationGateBadge("hardware_gated").label).toBe("Hardware gated");
  });

  test("workspace fingerprint detects modern projects.json stamp changes", () => {
    const base = {
      registry_stamp: "1",
      modern_registry_stamp: "a",
      store_stamp: "x",
    };
    expect(
      hasFingerprintChanged(base, {
        registry_stamp: "1",
        modern_registry_stamp: "a",
        store_stamp: "x",
      })
    ).toBe(false);
    expect(
      hasFingerprintChanged(base, {
        registry_stamp: "1",
        modern_registry_stamp: "b",
        store_stamp: "x",
      })
    ).toBe(true);
  });
});
