import { invoke } from "@tauri-apps/api/core";
import { z } from "zod";
import { parseBridgeError } from "./schemas";
import {
  RepositorySnapshotSchema,
  type BadgeTone,
} from "./repositories";

export const TemplateManifestInfoSchema = z.object({
  status: z.string(),
  relative_path: z.string(),
  schema_version: z.number().nullable(),
  project_name: z.string().nullable(),
  project_version: z.string().nullable(),
  declared_paths: z.record(z.string(), z.string()),
  ui_config: z.record(z.string(), z.string()),
  firmware_config: z.record(z.string(), z.string()),
  protocol_config: z.record(z.string(), z.string()),
  extra_fields: z.array(z.string()),
  error: z.string().nullable(),
});
export type TemplateManifestInfo = z.infer<typeof TemplateManifestInfoSchema>;

export const TemplateComponentSchema = z.object({
  id: z.string(),
  name: z.string(),
  category: z.string(),
  origin: z.string(),
  availability: z.string(),
  relative_path: z.string(),
  absolute_path: z.string().nullable(),
  framework: z.string().nullable(),
  language: z.string().nullable(),
  package_name: z.string().nullable(),
  declared_version: z.string().nullable(),
  build_system: z.string().nullable(),
  entry_point: z.string().nullable(),
  description: z.string().nullable(),
  manifest_files: z.array(z.string()),
  config_files: z.array(z.string()),
  dependencies: z.array(z.string()),
  notes: z.array(z.string()),
  github_url: z.string().nullable(),
});
export type TemplateComponent = z.infer<typeof TemplateComponentSchema>;

export const FirmwareVariantInfoSchema = z.object({
  id: z.string(),
  name: z.string(),
  relative_path: z.string(),
  crate_name: z.string().nullable(),
  version: z.string().nullable(),
  edition: z.string().nullable(),
  rust_version: z.string().nullable(),
  toolchain_channel: z.string().nullable(),
  target_triple: z.string().nullable(),
  mcu: z.string().nullable(),
  esp_idf_version: z.string().nullable(),
  target_dir_override: z.string().nullable(),
  runner: z.string().nullable(),
  cargo_workspace: z.boolean(),
  entry_point: z.string().nullable(),
  protocol_dependency: z.string().nullable(),
  protocol_features: z.array(z.string()),
  key_dependencies: z.array(z.string()),
  patched_crates: z.array(z.string()),
  config_files: z.array(z.string()),
  build_commands: z.array(z.string()),
});
export type FirmwareVariantInfo = z.infer<typeof FirmwareVariantInfoSchema>;

export const FirmwareInspectionSchema = z.object({
  root_relative_path: z.string(),
  variants: z.array(FirmwareVariantInfoSchema),
  transports: z.array(z.string()),
  module_families: z.record(z.string(), z.array(z.string())),
  board_files: z.array(z.string()),
  docs: z.array(z.string()),
});
export type FirmwareInspection = z.infer<typeof FirmwareInspectionSchema>;

export const ProtocolInspectionSchema = z.object({
  relative_path: z.string(),
  crate_name: z.string().nullable(),
  version: z.string().nullable(),
  edition: z.string().nullable(),
  wire_version: z.string().nullable(),
  wire_version_note: z.string(),
  features: z.array(z.string()),
  public_modules: z.array(z.string()),
  entry_point: z.string().nullable(),
  dependencies: z.array(z.string()),
  test_files: z.array(z.string()),
  docs: z.array(z.string()),
  verified_consumers: z.array(z.string()),
  github_url: z.string().nullable(),
});
export type ProtocolInspection = z.infer<typeof ProtocolInspectionSchema>;

export const UiVariantInfoSchema = z.object({
  id: z.string(),
  display_name: z.string(),
  relative_path: z.string(),
  framework: z.string(),
  language: z.string(),
  package_name: z.string().nullable(),
  declared_version: z.string().nullable(),
  build_tooling: z.string(),
  entry_point: z.string().nullable(),
  config_files: z.array(z.string()),
  manifest_files: z.array(z.string()),
  protocol_integration: z.string().nullable(),
  protocol_features: z.array(z.string()),
  dev_commands: z.array(z.string()),
  available_locally: z.boolean(),
  declared_in_manifest: z.boolean(),
  targeted_by_default_just: z.boolean(),
  product_identity_note: z.string().nullable(),
  github_url: z.string().nullable(),
});
export type UiVariantInfo = z.infer<typeof UiVariantInfoSchema>;

export const ConfigFileInspectionSchema = z.object({
  id: z.string(),
  name: z.string(),
  relative_path: z.string(),
  category: z.string(),
  status: z.string(),
  summary: z.string(),
  error: z.string().nullable(),
  openable: z.boolean(),
});
export type ConfigFileInspection = z.infer<typeof ConfigFileInspectionSchema>;

export const DevCommandInfoSchema = z.object({
  id: z.string(),
  name: z.string(),
  invocation: z.string(),
  description: z.string().nullable(),
  source: z.string(),
  component_id: z.string().nullable(),
  working_dir: z.string(),
  prerequisites: z.array(z.string()),
  ui_variant: z.string().nullable(),
  category: z.string(),
  available: z.boolean(),
  writes_hardware: z.boolean(),
  limitation: z.string().nullable(),
});
export type DevCommandInfo = z.infer<typeof DevCommandInfoSchema>;

export const ComponentRelationshipSchema = z.object({
  id: z.string(),
  from_id: z.string(),
  from_label: z.string(),
  to_id: z.string(),
  to_label: z.string(),
  kind: z.string(),
  label: z.string(),
  evidence: z.string(),
});
export type ComponentRelationship = z.infer<typeof ComponentRelationshipSchema>;

export const DocInventoryItemSchema = z.object({
  id: z.string(),
  title: z.string(),
  relative_path: z.string(),
  category: z.string(),
  size_bytes: z.number(),
  github_url: z.string().nullable(),
});
export type DocInventoryItem = z.infer<typeof DocInventoryItemSchema>;

export const TestInventoryItemSchema = z.object({
  id: z.string(),
  name: z.string(),
  relative_path: z.string(),
  category: z.string(),
  runner_hint: z.string().nullable(),
  file_count: z.number(),
  note: z.string().nullable(),
});
export type TestInventoryItem = z.infer<typeof TestInventoryItemSchema>;

export const TemplateDiagnosticSchema = z.object({
  id: z.string(),
  severity: z.string(),
  category: z.string(),
  title: z.string(),
  detail: z.string(),
  relative_path: z.string().nullable(),
  remediation: z.string().nullable(),
});
export type TemplateDiagnostic = z.infer<typeof TemplateDiagnosticSchema>;

export const TemplateWorkspaceSnapshotSchema = z.object({
  template_name: z.string(),
  declared_version: z.string().nullable(),
  root_path: z.string().nullable(),
  path_source: z.string(),
  workspace_status: z.string(),
  repository: RepositorySnapshotSchema,
  manifest: TemplateManifestInfoSchema,
  components: z.array(TemplateComponentSchema),
  firmware: FirmwareInspectionSchema.nullable(),
  protocol: ProtocolInspectionSchema.nullable(),
  ui_variants: z.array(UiVariantInfoSchema),
  configs: z.array(ConfigFileInspectionSchema),
  commands: z.array(DevCommandInfoSchema),
  relationships: z.array(ComponentRelationshipSchema),
  docs: z.array(DocInventoryItemSchema),
  tests: z.array(TestInventoryItemSchema),
  diagnostics: z.array(TemplateDiagnosticSchema),
  observed_at: z.number(),
  from_cache: z.boolean(),
  fingerprint: z.string(),
});
export type TemplateWorkspaceSnapshot = z.infer<
  typeof TemplateWorkspaceSnapshotSchema
>;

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

export const templateBridge = {
  async inspectWorkspace(
    includeRemote = false,
    forceRefresh = false
  ): Promise<TemplateWorkspaceSnapshot> {
    return TemplateWorkspaceSnapshotSchema.parse(
      await call("inspect_template_workspace", { includeRemote, forceRefresh })
    );
  },

  openPath(relativePath: string, editor: boolean): Promise<void> {
    return call("open_template_path", { relativePath, editor });
  },
};

export function describeWorkspaceStatus(status: string): {
  label: string;
  tone: BadgeTone;
} {
  switch (status) {
    case "ready":
      return { label: "Workspace ready", tone: "ok" };
    case "not_configured":
      return { label: "Not configured", tone: "muted" };
    case "missing":
      return { label: "Directory missing", tone: "warn" };
    case "invalid":
      return { label: "Invalid path", tone: "error" };
    case "empty":
      return { label: "Empty workspace", tone: "warn" };
    default:
      return { label: status, tone: "muted" };
  }
}

export function describeComponentCategory(category: string): string {
  switch (category) {
    case "firmware":
      return "Firmware";
    case "protocol":
      return "Protocol";
    case "ui":
      return "Desktop UI";
    case "tests":
      return "Tests";
    case "tooling":
      return "Tooling";
    default:
      return "Additional";
  }
}

export function describeComponentOrigin(origin: string): {
  label: string;
  tone: BadgeTone;
} {
  switch (origin) {
    case "declared_and_discovered":
      return { label: "Declared & found", tone: "ok" };
    case "discovered_additional":
      return { label: "Discovered", tone: "accent" };
    case "declared_missing":
      return { label: "Missing declared", tone: "error" };
    case "unknown_component":
      return { label: "Unknown component", tone: "warn" };
    default:
      return { label: origin, tone: "muted" };
  }
}

export function describeDiagnosticSeverity(severity: string): {
  label: string;
  tone: BadgeTone;
} {
  switch (severity) {
    case "error":
      return { label: "Error", tone: "error" };
    case "warning":
      return { label: "Warning", tone: "warn" };
    default:
      return { label: "Info", tone: "accent" };
  }
}

export function describeRelationshipKind(kind: string): {
  label: string;
  tone: BadgeTone;
} {
  switch (kind) {
    case "declared_dependency":
      return { label: "Declared dependency", tone: "ok" };
    case "workspace_config":
      return { label: "pinora.toml config", tone: "accent" };
    case "build_orchestration":
      return { label: "justfile recipe", tone: "warn" };
    case "host_test_target":
      return { label: "Host test target", tone: "muted" };
    default:
      return { label: kind, tone: "muted" };
  }
}

export function formatFileSize(bytes: number): string {
  if (bytes < 1024) {
    return `${bytes} B`;
  }
  const kb = bytes / 1024;
  if (kb < 1024) {
    return `${kb.toFixed(1)} KB`;
  }
  return `${(kb / 1024).toFixed(1)} MB`;
}
