import { describe, expect, test } from "bun:test";
import {
  PRIMARY_NAV_ITEMS,
  resolveBreadcrumb,
} from "../src/app/navigation/routes";
import {
  CliManagementSnapshotSchema,
  describeCompatibilityStatus,
  describeDiscoverySource,
  describeExecutableStatus,
  describeProviderStatus,
} from "../src/services/cli";

describe("Phase 07 CLI management schemas, navigation, and helpers", () => {
  test("CliManagementSnapshot validates complete and missing-executable payloads", () => {
    const base = {
      executable: {
        status: "incompatible",
        configured_path: null,
        resolved_path: "C:/Users/Owner/.cargo/bin/pinora.exe",
        discovery_source: "path",
        available: true,
        reported_version: "Legacy (pre-contract)",
        binary_name: "pinora.exe",
        supported_commands: ["create", "build", "run", "add", "listcomponents"],
        missing_capabilities: ["check", "test", "dev", "--template", "--ref"],
        supports_json_output: false,
        supports_provider_flags: false,
        detail: "Outdated legacy CLI binary.",
        provenance_note: "Build provenance unknown.",
        probe_error: null,
        probe_ms: 42,
        probe_cached: false,
      },
      source: {
        available: true,
        root_path: "C:/work/pinora_cli",
        path_source: "sibling",
        crate_name: "pinora",
        binary_name: "pinora",
        manifest_version: "0.1.0",
        edition: "2024",
        clap_version: "=4.6.1",
        source_commands: ["create", "build", "check", "test", "dev", "config", "source", "profile", "project"],
        implemented_providers: ["esp_idf_rust", "rust", "gpui", "tauri", "legacy_template"],
        supports_versioned_config: true,
        supports_versioned_projects: true,
        supports_json_envelope: true,
        docs: [{ title: "README.md", relative_path: "README.md", size_bytes: 2048 }],
        error: null,
      },
      repository: {
        id: "pinora_cli",
        name: "Pinora CLI",
        purpose: "Project scaffolding, registry, and workflow CLI",
        owner: "Adeun-Ilemobola",
        repo: "pinora_cli",
        remote_url: "https://github.com/Adeun-Ilemobola/pinora_cli",
        configured_local_path: null,
        resolved_local_path: "C:/work/pinora_cli",
        local_path_source: "sibling",
        local: {
          status: "ready",
          git_available: true,
          git_version: "git version 2.55.0",
          root: "C:/work/pinora_cli",
          active_branch: "main",
          detached_head: false,
          head_commit: null,
          upstream_branch: null,
          tracking_ahead: null,
          tracking_behind: null,
          tracking_status: "no_upstream",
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
          manifest_source: "Cargo.toml",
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
          html_url: "https://github.com/Adeun-Ilemobola/pinora_cli",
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
          detail: "Offline check",
        },
        diagnostics: [],
        last_refreshed_at: 1_700_000_000_000,
      },
      commands: [],
      registry: {
        pinora_home_override: null,
        legacy_registry_path: "C:/Users/Owner/esp_rust_projects.json",
        legacy_registry_exists: true,
        legacy_registry_status: "valid",
        legacy_entry_count: 1,
        versioned_index_path: "C:/Users/Owner/.pinora/projects.json",
        versioned_index_exists: false,
        versioned_index_status: "missing",
        versioned_schema_version: null,
        versioned_entry_count: 0,
        unresolved_legacy_count: 0,
        duplicate_ids: [],
        missing_count: 0,
        invalid_count: 0,
        entries: [],
        consistency_summary: "1 healthy project",
      },
      configuration: {
        path: "C:/Users/Owner/.pinora/config.json",
        exists: false,
        status: "using_defaults",
        pinora_home_override: null,
        schema_version: 1,
        active_profile: "default",
        profiles: [],
        sources: [],
        module_locations_count: 0,
        defaults: {},
        output_preferences: {},
        openable: false,
        error: null,
      },
      providers: [],
      compatibility: [],
      diagnostics: [],
      metrics: {
        total_ms: 120,
        probe_ms: 42,
        source_ms: 15,
        from_cache: false,
        github_requests: 0,
      },
      observed_at: 1_700_000_000_000,
      fingerprint: "0123456789abcdef",
    };

    expect(CliManagementSnapshotSchema.parse(base).executable.status).toBe(
      "incompatible"
    );

    const missingExe = CliManagementSnapshotSchema.parse({
      ...base,
      executable: {
        ...base.executable,
        status: "not_installed",
        resolved_path: null,
        discovery_source: "none",
        available: false,
        reported_version: null,
        binary_name: null,
      },
    });
    expect(missingExe.executable.status).toBe("not_installed");
  });

  test("CLI status, source, compatibility, and provider helpers classify cleanly", () => {
    expect(describeExecutableStatus("compatible")).toEqual({
      label: "Compatible",
      tone: "ok",
    });
    expect(describeExecutableStatus("not_found")).toEqual({
      label: "Configured path missing",
      tone: "error",
    });
    expect(describeDiscoverySource("configured")).toBe("Studio Settings");
    expect(describeDiscoverySource("cargo_bin")).toBe("Cargo bin (~/.cargo/bin)");
    expect(describeCompatibilityStatus("partial")).toEqual({
      label: "Partial",
      tone: "warn",
    });
    expect(describeProviderStatus("implemented_in_source")).toEqual({
      label: "In CLI source",
      tone: "accent",
    });
  });

  test("centralized navigation registers CLI with non-conflicting Ctrl+6 shortcut", () => {
    const shortcuts = PRIMARY_NAV_ITEMS.map(item => item.shortcutKey);
    expect(new Set(shortcuts).size).toBe(shortcuts.length);
    const cliNav = PRIMARY_NAV_ITEMS.find(item => item.route === "cli");
    expect(cliNav?.shortcutKey).toBe("6");
    expect(resolveBreadcrumb("cli", {})).toBe("Pinora CLI");
  });
});
