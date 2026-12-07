import { invoke, isTauri } from "@tauri-apps/api/core";
import { z } from "zod";
import { CliProfileSummarySchema, CliSourceProfileSummarySchema } from "./cli";
import { CommitSummarySchema } from "./repositories";
import { parseBridgeError, ProjectSchema, type Project } from "./schemas";
import { ConfigFileInspectionSchema, TemplateManifestInfoSchema } from "./template";

export const ProjectCommandInfoSchema = z.object({
  id: z.string(),
  name: z.string(),
  command: z.string(),
  category: z.string(),
  component: z.string().nullish(),
  source_file: z.string(),
  writes_hardware: z.boolean(),
  runnable_via_cli: z.boolean(),
  cli_action: z.string().nullish(),
  cli_target: z.string().nullish(),
  notes: z.string().nullish(),
});
export type ProjectCommandInfo = z.infer<typeof ProjectCommandInfoSchema>;

export const ProjectComponentDetailSchema = z.object({
  id: z.string(),
  role: z.string(),
  label: z.string(),
  relative_path: z.string(),
  absolute_path: z.string(),
  provider: z.string(),
  framework: z.string(),
  origin: z.string(),
  available: z.boolean(),
  external: z.boolean(),
  version: z.string().nullish(),
  manifest_path: z.string().nullish(),
  build_system: z.string(),
  dependencies: z.array(z.string()),
  commands: z.array(ProjectCommandInfoSchema),
  issues: z.array(z.string()),
  source_provenance: z.unknown().nullish(),
});
export type ProjectComponentDetail = z.infer<typeof ProjectComponentDetailSchema>;

export const ProjectDiagnosticSchema = z.object({
  id: z.string(),
  severity: z.string(),
  category: z.string(),
  title: z.string(),
  detail: z.string(),
  path: z.string().nullish(),
});
export type ProjectDiagnostic = z.infer<typeof ProjectDiagnosticSchema>;

export const ProjectGitRemoteSchema = z.object({
  name: z.string(),
  display_url: z.string(),
  openable_https_url: z.string().nullish(),
});
export type ProjectGitRemote = z.infer<typeof ProjectGitRemoteSchema>;

export const ProjectGitInfoSchema = z.object({
  available: z.boolean(),
  status: z.string(),
  branch: z.string().nullish(),
  head_sha: z.string().nullish(),
  head_short_sha: z.string().nullish(),
  head_subject: z.string().nullish(),
  head_date: z.string().nullish(),
  detached: z.boolean(),
  is_dirty: z.boolean(),
  staged: z.number().int().nonnegative(),
  unstaged: z.number().int().nonnegative(),
  untracked: z.number().int().nonnegative(),
  upstream: z.string().nullish(),
  ahead: z.number().int().nonnegative(),
  behind: z.number().int().nonnegative(),
  remotes: z.array(ProjectGitRemoteSchema),
  recent_commits: z.array(CommitSummarySchema),
  error: z.string().nullish(),
});
export type ProjectGitInfo = z.infer<typeof ProjectGitInfoSchema>;

export const ProjectOperationGateSchema = z.object({
  action: z.string(),
  target: z.string().nullish(),
  label: z.string(),
  status: z.string(),
  reason: z.string(),
  command_preview: z.string(),
  writes_hardware: z.boolean(),
});
export type ProjectOperationGate = z.infer<typeof ProjectOperationGateSchema>;

export const ProjectDetailSnapshotSchema = z.object({
  project: ProjectSchema,
  inspected_at: z.number(),
  from_cache: z.boolean(),
  components: z.array(ProjectComponentDetailSchema),
  pinora_toml: TemplateManifestInfoSchema.nullish(),
  config_files: z.array(ConfigFileInspectionSchema),
  commands: z.array(ProjectCommandInfoSchema),
  diagnostics: z.array(ProjectDiagnosticSchema),
  git: ProjectGitInfoSchema,
  operations: z.array(ProjectOperationGateSchema),
  workflow_defaults: z.unknown().nullish(),
  unknown_fields: z.array(z.string()),
});
export type ProjectDetailSnapshot = z.infer<typeof ProjectDetailSnapshotSchema>;

export const ProjectCreationOptionsSchema = z.object({
  cli_compatible: z.boolean(),
  cli_supports_composable: z.boolean(),
  cli_supports_legacy: z.boolean(),
  cli_version: z.string().nullish(),
  cli_status: z.string(),
  cli_detail: z.string(),
  config_status: z.string(),
  active_profile: z.string().nullish(),
  default_parent: z.string().nullish(),
  profiles: z.array(CliProfileSummarySchema),
  sources: z.array(CliSourceProfileSummarySchema),
  provider_rules: z.array(z.string()),
});
export type ProjectCreationOptions = z.infer<typeof ProjectCreationOptionsSchema>;

export interface ProjectCreationPreviewRequest {
  name: string;
  parent: string;
  mode: "profile" | "composable" | "local_template";
  profile?: string;
  firmware_source?: string;
  ui_source?: string;
  protocol_source?: string;
  template_path?: string;
  git_ref?: string;
}

export const ExpectedComponentPreviewSchema = z.object({
  role: z.string(),
  provider: z.string(),
  expected_path: z.string(),
  source_name: z.string(),
  source_kind: z.string(),
  source_location: z.string(),
});
export type ExpectedComponentPreview = z.infer<typeof ExpectedComponentPreviewSchema>;

export const ProjectCreationPreviewSchema = z.object({
  valid: z.boolean(),
  is_dry_run: z.boolean(),
  preview_note: z.string(),
  project_name: z.string(),
  destination_path: z.string(),
  destination_exists: z.boolean(),
  profile_used: z.string().nullish(),
  template_source: z.string().nullish(),
  git_ref: z.string().nullish(),
  expected_components: z.array(ExpectedComponentPreviewSchema),
  command_executable: z.string(),
  command_args: z.array(z.string()),
  command_preview: z.string(),
  prerequisites: z.array(z.string()),
  warnings: z.array(z.string()),
  errors: z.array(z.string()),
});
export type ProjectCreationPreview = z.infer<typeof ProjectCreationPreviewSchema>;

async function callProject<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri()) {
    throw new Error(
      "Studio needs its desktop connection to inspect project components and local Git repositories."
    );
  }
  try {
    return await invoke<T>(command, args);
  } catch (err) {
    throw parseBridgeError(err);
  }
}

export const projectsBridge = {
  async inspectDetail(key: string, forceRefresh = false): Promise<ProjectDetailSnapshot> {
    return ProjectDetailSnapshotSchema.parse(
      await callProject("inspect_project_detail", { key, forceRefresh })
    );
  },
  async creationOptions(): Promise<ProjectCreationOptions> {
    return ProjectCreationOptionsSchema.parse(
      await callProject("get_project_creation_options")
    );
  },
  async previewCreation(
    request: ProjectCreationPreviewRequest
  ): Promise<ProjectCreationPreview> {
    return ProjectCreationPreviewSchema.parse(
      await callProject("preview_project_creation", { request })
    );
  },
  async openSubpath(key: string, relativePath: string, editor = false): Promise<void> {
    await callProject("open_project_subpath", { key, relativePath, editor });
  },
  async openRemoteUrl(key: string, url: string): Promise<void> {
    await callProject("open_project_remote_url", { key, url });
  },
};

export type PortfolioFilter =
  | "all"
  | "pinora"
  | "modern"
  | "legacy"
  | "firmware"
  | "gpui"
  | "tauri"
  | "registered"
  | "studio_only"
  | "healthy"
  | "attention"
  | "missing"
  | "folder";

export function matchesPortfolioFilter(project: Project, filter: PortfolioFilter): boolean {
  switch (filter) {
    case "all":
      return true;
    case "pinora":
      return project.kind === "pinora";
    case "modern":
      return project.schema_version === 2 || project.metadata_format === "v2_composable";
    case "legacy":
      return (
        project.kind === "pinora" &&
        (project.schema_version === 1 ||
          project.metadata_format === "v1_legacy" ||
          project.schema_version == null)
      );
    case "firmware":
      return project.parts.some(p => p.kind === "firmware" && p.available);
    case "gpui":
      return project.ui_variant === "gpui" || project.ui_variant === "multi";
    case "tauri":
      return (
        project.ui_variant === "tauri" ||
        project.ui_variant === "multi" ||
        (!project.ui_variant &&
          project.parts.some(p => p.kind === "ui" && p.available))
      );
    case "registered":
      return project.registered;
    case "studio_only":
      return !project.registered;
    case "healthy":
      return project.status === "ready" && (project.diagnostic_count ?? 0) === 0;
    case "attention":
      return (
        project.status !== "ready" ||
        Boolean(project.registry_conflict) ||
        (project.diagnostic_count ?? 0) > 0
      );
    case "missing":
      return project.status === "missing" || project.status === "inaccessible";
    case "folder":
      return project.kind === "folder";
  }
}

export function uiVariantLabel(variant?: string | null): string {
  switch (variant) {
    case "gpui":
      return "GPUI";
    case "tauri":
      return "Tauri";
    case "multi":
      return "GPUI + Tauri";
    case "none":
      return "No UI";
    default:
      return variant || "—";
  }
}

export function metadataFormatLabel(project: Project): string {
  if (project.schema_version === 2 || project.metadata_format === "v2_composable") {
    return "Schema v2";
  }
  if (project.schema_version === 1 || project.metadata_format === "v1_legacy") {
    return "Legacy v1";
  }
  if (project.metadata_format === "unsupported_schema") {
    return `Schema v${project.schema_version ?? "?"}`;
  }
  if (project.kind === "folder") {
    return "Local folder";
  }
  return project.kind === "pinora" ? "Legacy v1" : "Unverified";
}

export function registryProvenanceLabel(project: Project): string {
  const sources = project.registry_sources ?? [];
  const hasModern = sources.includes("modern_index");
  const hasLegacy = sources.includes("legacy_registry");
  if (hasModern && hasLegacy) {
    return "Modern + legacy registries";
  }
  if (hasModern) {
    return "Modern index (projects.json)";
  }
  if (hasLegacy) {
    return "Legacy registry";
  }
  if (sources.includes("studio_catalog")) {
    return "Studio catalog";
  }
  return project.registered ? "CLI registry" : "Studio catalog";
}

export function operationGateBadge(status: string): {
  label: string;
  tone: "ok" | "warn" | "bad" | "quiet";
} {
  switch (status) {
    case "available":
      return { label: "Available", tone: "ok" };
    case "unsupported_cli":
      return { label: "CLI unsupported", tone: "warn" };
    case "missing_prerequisite":
      return { label: "Missing tool", tone: "bad" };
    case "incompatible_project":
      return { label: "Project incompatible", tone: "warn" };
    case "hardware_gated":
      return { label: "Hardware gated", tone: "quiet" };
    default:
      return { label: "Unverified", tone: "quiet" };
  }
}
