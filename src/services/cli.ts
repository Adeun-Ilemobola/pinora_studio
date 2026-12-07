import { invoke } from "@tauri-apps/api/core";
import { z } from "zod";
import {
  RepositorySnapshotSchema,
  type BadgeTone,
} from "./repositories";
import { parseBridgeError } from "./schemas";

export const CliExecutableInfoSchema = z.object({
  status: z.string(),
  configured_path: z.string().nullable(),
  resolved_path: z.string().nullable(),
  discovery_source: z.string(),
  available: z.boolean(),
  reported_version: z.string().nullable(),
  binary_name: z.string().nullable(),
  supported_commands: z.array(z.string()),
  missing_capabilities: z.array(z.string()),
  supports_json_output: z.boolean(),
  supports_provider_flags: z.boolean(),
  detail: z.string(),
  provenance_note: z.string(),
  probe_error: z.string().nullable(),
  probe_ms: z.number(),
  probe_cached: z.boolean(),
});
export type CliExecutableInfo = z.infer<typeof CliExecutableInfoSchema>;

export const CliDocEntrySchema = z.object({
  title: z.string(),
  relative_path: z.string(),
  size_bytes: z.number(),
});
export type CliDocEntry = z.infer<typeof CliDocEntrySchema>;

export const CliSourceInfoSchema = z.object({
  available: z.boolean(),
  root_path: z.string().nullable(),
  path_source: z.string(),
  crate_name: z.string().nullable(),
  binary_name: z.string().nullable(),
  manifest_version: z.string().nullable(),
  edition: z.string().nullable(),
  clap_version: z.string().nullable(),
  source_commands: z.array(z.string()),
  implemented_providers: z.array(z.string()),
  supports_versioned_config: z.boolean(),
  supports_versioned_projects: z.boolean(),
  supports_json_envelope: z.boolean(),
  docs: z.array(CliDocEntrySchema),
  error: z.string().nullable(),
});
export type CliSourceInfo = z.infer<typeof CliSourceInfoSchema>;

export const CliCommandInfoSchema = z.object({
  id: z.string(),
  name: z.string(),
  category: z.string(),
  summary: z.string(),
  invocation: z.string(),
  subcommands: z.array(z.string()),
  arguments: z.array(z.string()),
  flags: z.array(z.string()),
  prerequisites: z.array(z.string()),
  available_in_installed: z.boolean(),
  available_in_source: z.boolean(),
  studio_integrated: z.boolean(),
  writes_hardware: z.boolean(),
  evidence: z.string(),
  limitation: z.string().nullable(),
});
export type CliCommandInfo = z.infer<typeof CliCommandInfoSchema>;

export const CliRegistryEntrySchema = z.object({
  id: z.string(),
  name: z.string(),
  root: z.string(),
  source: z.string(),
  status: z.string(),
  project_config_schema: z.string(),
  project_config_path: z.string().nullable(),
  has_pinora_toml: z.boolean(),
  studio_project_key: z.string().nullable(),
  note: z.string().nullable(),
});
export type CliRegistryEntry = z.infer<typeof CliRegistryEntrySchema>;

export const CliRegistryInfoSchema = z.object({
  pinora_home_override: z.string().nullable(),
  legacy_registry_path: z.string(),
  legacy_registry_exists: z.boolean(),
  legacy_registry_status: z.string(),
  legacy_entry_count: z.number(),
  versioned_index_path: z.string(),
  versioned_index_exists: z.boolean(),
  versioned_index_status: z.string(),
  versioned_schema_version: z.number().nullable(),
  versioned_entry_count: z.number(),
  unresolved_legacy_count: z.number(),
  duplicate_ids: z.array(z.string()),
  missing_count: z.number(),
  invalid_count: z.number(),
  entries: z.array(CliRegistryEntrySchema),
  consistency_summary: z.string(),
});
export type CliRegistryInfo = z.infer<typeof CliRegistryInfoSchema>;

export const CliProfileSummarySchema = z.object({
  name: z.string(),
  is_active: z.boolean(),
  template: z.string().nullable(),
  firmware: z.string().nullable(),
  ui: z.string().nullable(),
  protocol: z.string().nullable(),
});
export type CliProfileSummary = z.infer<typeof CliProfileSummarySchema>;

export const CliSourceProfileSummarySchema = z.object({
  name: z.string(),
  kind: z.string(),
  provider: z.string(),
  location: z.string(),
  reference: z.string().nullable(),
  commit: z.string().nullable(),
  subdirectory: z.string().nullable(),
});
export type CliSourceProfileSummary = z.infer<
  typeof CliSourceProfileSummarySchema
>;

export const CliConfigurationInfoSchema = z.object({
  path: z.string(),
  exists: z.boolean(),
  status: z.string(),
  pinora_home_override: z.string().nullable(),
  schema_version: z.number().nullable(),
  active_profile: z.string().nullable(),
  profiles: z.array(CliProfileSummarySchema),
  sources: z.array(CliSourceProfileSummarySchema),
  module_locations_count: z.number(),
  defaults: z.record(z.string(), z.string()),
  output_preferences: z.record(z.string(), z.string()),
  openable: z.boolean(),
  error: z.string().nullable(),
});
export type CliConfigurationInfo = z.infer<typeof CliConfigurationInfoSchema>;

export const CliProviderInfoSchema = z.object({
  id: z.string(),
  display_name: z.string(),
  component_role: z.string(),
  output_path: z.string(),
  status: z.string(),
  verified_in_source: z.boolean(),
  verified_in_installed: z.boolean(),
  required_files: z.array(z.string()),
  configured_sources: z.array(z.string()),
  template_match: z.string().nullable(),
  workflow_summary: z.string(),
  note: z.string().nullable(),
});
export type CliProviderInfo = z.infer<typeof CliProviderInfoSchema>;

export const CliCompatibilityCheckSchema = z.object({
  id: z.string(),
  area: z.string(),
  status: z.string(),
  summary: z.string(),
  detail: z.string(),
  evidence: z.string(),
});
export type CliCompatibilityCheck = z.infer<typeof CliCompatibilityCheckSchema>;

export const CliDiagnosticSchema = z.object({
  id: z.string(),
  severity: z.string(),
  category: z.string(),
  title: z.string(),
  detail: z.string(),
  remediation: z.string().nullable(),
});
export type CliDiagnostic = z.infer<typeof CliDiagnosticSchema>;

export const CliInspectionMetricsSchema = z.object({
  total_ms: z.number(),
  probe_ms: z.number(),
  source_ms: z.number(),
  from_cache: z.boolean(),
  github_requests: z.number(),
});
export type CliInspectionMetrics = z.infer<typeof CliInspectionMetricsSchema>;

export const CliManagementSnapshotSchema = z.object({
  executable: CliExecutableInfoSchema,
  source: CliSourceInfoSchema,
  repository: RepositorySnapshotSchema,
  commands: z.array(CliCommandInfoSchema),
  registry: CliRegistryInfoSchema,
  configuration: CliConfigurationInfoSchema,
  providers: z.array(CliProviderInfoSchema),
  compatibility: z.array(CliCompatibilityCheckSchema),
  diagnostics: z.array(CliDiagnosticSchema),
  metrics: CliInspectionMetricsSchema,
  observed_at: z.number(),
  fingerprint: z.string(),
});
export type CliManagementSnapshot = z.infer<typeof CliManagementSnapshotSchema>;

async function call<T>(
  cmd: string,
  args?: Record<string, unknown>
): Promise<T> {
  try {
    return await invoke<T>(cmd, args);
  } catch (err) {
    throw parseBridgeError(err);
  }
}

export const cliBridge = {
  async inspectWorkspace(
    includeRemote = false,
    forceRefresh = false
  ): Promise<CliManagementSnapshot> {
    return CliManagementSnapshotSchema.parse(
      await call("inspect_cli_workspace", { includeRemote, forceRefresh })
    );
  },

  openPath(relativePath: string, editor: boolean): Promise<void> {
    return call("open_cli_path", { relativePath, editor });
  },
};

export function describeExecutableStatus(status: string): {
  label: string;
  tone: BadgeTone;
} {
  switch (status) {
    case "compatible":
      return { label: "Compatible", tone: "ok" };
    case "partially_compatible":
      return { label: "Partially compatible", tone: "warn" };
    case "incompatible":
      return { label: "Incompatible / legacy", tone: "error" };
    case "version_unavailable":
      return { label: "Version unavailable", tone: "warn" };
    case "probe_failed":
      return { label: "Probe failed", tone: "error" };
    case "not_found":
      return { label: "Configured path missing", tone: "error" };
    case "not_installed":
      return { label: "Not installed", tone: "muted" };
    default:
      return { label: "Unknown compatibility", tone: "muted" };
  }
}

export function describeDiscoverySource(source: string): string {
  switch (source) {
    case "configured":
      return "Studio Settings";
    case "env":
      return "PINORA_CLI_PATH";
    case "path":
      return "System PATH";
    case "cargo_bin":
      return "Cargo bin (~/.cargo/bin)";
    default:
      return "Not found";
  }
}

export function describeCompatibilityStatus(status: string): {
  label: string;
  tone: BadgeTone;
} {
  switch (status) {
    case "compatible":
      return { label: "Compatible", tone: "ok" };
    case "partial":
      return { label: "Partial", tone: "warn" };
    case "attention":
      return { label: "Needs alignment", tone: "warn" };
    case "incompatible":
      return { label: "Incompatible", tone: "error" };
    default:
      return { label: "Unknown", tone: "muted" };
  }
}

export function describeProviderStatus(status: string): {
  label: string;
  tone: BadgeTone;
} {
  switch (status) {
    case "configured_active":
      return { label: "Configured active", tone: "ok" };
    case "implemented_in_source":
      return { label: "In CLI source", tone: "accent" };
    case "legacy_default":
      return { label: "Built-in default", tone: "warn" };
    default:
      return { label: "Unsupported", tone: "muted" };
  }
}
