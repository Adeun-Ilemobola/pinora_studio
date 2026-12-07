import { z } from "zod";

export const SettingsSchema = z.object({
  cli_path: z.string(),
  template_path: z.string(),
  theme: z.enum(["dark", "light", "system"]),
  view: z.enum(["grid", "list"]),
  repositories: z.record(z.string(), z.string()).optional(),
});
export type Settings = z.infer<typeof SettingsSchema>;

export const TaskSchema = z.object({
  id: z.string(),
  title: z.string(),
  status: z.enum(["todo", "doing", "done"]),
  milestone: z.string(),
});
export type ProjectTask = z.infer<typeof TaskSchema>;

export const MetadataSchema = z.object({
  favorite: z.boolean(),
  group: z.string(),
  tags: z.array(z.string()),
  notes: z.string(),
  tasks: z.array(TaskSchema),
});
export type Metadata = z.infer<typeof MetadataSchema>;

export function emptyMetadata(): Metadata {
  return {
    favorite: false,
    group: "",
    tags: [],
    notes: "",
    tasks: [],
  };
}

export const ProgressSchema = z.object({
  task: z.string(),
  stage: z.enum(["Started", "Step", "Finished", "Failed", "Complete"]),
  message: z.string(),
  detail: z.string().nullish(),
  step: z.number().int().nonnegative(),
  total: z.number().int().nonnegative(),
});
export type Progress = z.infer<typeof ProgressSchema>;

export const LogLineSchema = z.object({
  sequence: z.number(),
  time: z.number(),
  stream: z.string(),
  text: z.string(),
  progress: ProgressSchema.nullable(),
});
export type LogLine = z.infer<typeof LogLineSchema>;

export const OperationSchema = z.object({
  id: z.string(),
  project_key: z.string().nullable(),
  label: z.string(),
  command: z.string(),
  cwd: z.string(),
  status: z.string(),
  started: z.number(),
  ended: z.number().nullable(),
  exit_code: z.number().nullable(),
  message: z.string(),
  progress: ProgressSchema.nullable(),
  logs: z.array(LogLineSchema),
  dropped: z.number(),
});
export type Operation = z.infer<typeof OperationSchema>;

export const PartSchema = z.object({
  kind: z.string(),
  label: z.string(),
  path: z.string(),
  available: z.boolean(),
  evidence: z.string(),
  provider: z.string().nullish(),
  framework: z.string().nullish(),
  origin: z.string().optional(),
  version: z.string().nullish(),
  external: z.boolean().optional(),
});
export type ProjectPart = z.infer<typeof PartSchema>;

export const SourceFamilySchema = z.object({
  name: z.string(),
  firmware: z.string(),
  ui: z.string().nullable(),
  available: z.boolean(),
  declared: z.boolean(),
});
export type SourceFamily = z.infer<typeof SourceFamilySchema>;

export const ProjectSchema = z.object({
  key: z.string(),
  id: z.string(),
  name: z.string(),
  root: z.string(),
  kind: z.string(),
  status: z.string(),
  diagnostic: z.string(),
  registered: z.boolean(),
  workflows: z.array(z.string()),
  parts: z.array(PartSchema),
  sources: z.array(SourceFamilySchema),
  provenance: z.record(z.string(), z.unknown()).nullable(),
  app_version: z.string().nullable(),
  schema_version: z.number().int().nullish(),
  metadata_format: z.string().optional(),
  registry_sources: z.array(z.string()).optional(),
  registry_conflict: z.string().nullish(),
  ui_variant: z.string().optional(),
  workflow_engine: z.string().nullish(),
  profile: z.string().nullish(),
  project_version: z.string().nullish(),
  has_git: z.boolean().optional(),
  git_branch: z.string().nullish(),
  has_pinora_toml: z.boolean().optional(),
  component_providers: z.record(z.string(), z.string()).optional(),
  compatibility: z.string().optional(),
  diagnostic_count: z.number().int().nonnegative().optional(),
});
export type Project = z.infer<typeof ProjectSchema>;

export const WorkspaceSchema = z.object({
  projects: z.array(ProjectSchema),
  registry_path: z.string(),
  registry_error: z.string().nullable(),
  modern_registry_path: z.string().optional(),
  modern_registry_error: z.string().nullish(),
  modern_registry_count: z.number().int().nonnegative().optional(),
  legacy_registry_count: z.number().int().nonnegative().optional(),
  unresolved_legacy_count: z.number().int().nonnegative().optional(),
  store_path: z.string(),
  store: z.object({
    schema_version: z.literal(1),
    settings: SettingsSchema,
    catalog: z.array(
      z.object({
        root: z.string(),
        id: z.string(),
      })
    ),
    metadata: z.record(z.string(), MetadataSchema),
    history: z.array(OperationSchema),
  }),
});
export type Workspace = z.infer<typeof WorkspaceSchema>;

export const DiagnosticsSchema = z.object({
  cli_path: z.string(),
  cli_found: z.boolean().optional(),
  cli_source: z.string().nullish(),
  compatible: z.boolean(),
  outdated_cli: z.boolean().optional(),
  version: z.string(),
  detail: z.string(),
  tools: z.array(
    z.object({
      name: z.string(),
      path: z.string().nullable(),
      detail: z.string(),
    })
  ),
});
export type Diagnostics = z.infer<typeof DiagnosticsSchema>;

export const ErrorPayloadSchema = z.object({
  code: z.string(),
  message: z.string(),
  detail: z.string().nullish(),
});
export type ErrorPayload = z.infer<typeof ErrorPayloadSchema>;

export class StudioCommandError extends Error {
  readonly code: string;
  readonly detail?: string;

  constructor(code: string, message: string, detail?: string | null) {
    super(message);
    this.name = "StudioCommandError";
    this.code = code;
    this.detail = detail ?? undefined;
  }

  override toString(): string {
    return this.message;
  }
}

export function parseBridgeError(err: unknown): StudioCommandError {
  if (err instanceof StudioCommandError) {
    return err;
  }
  const parsed = ErrorPayloadSchema.safeParse(err);
  if (parsed.success) {
    return new StudioCommandError(parsed.data.code, parsed.data.message, parsed.data.detail);
  }
  if (err instanceof Error) {
    return new StudioCommandError("unknown", err.message);
  }
  return new StudioCommandError("unknown", String(err));
}

export const RuntimeCapabilitiesSchema = z.object({
  supports_tree_stop: z.boolean(),
  platform: z.string(),
});
export type RuntimeCapabilities = z.infer<typeof RuntimeCapabilitiesSchema>;

export const DEFAULT_CAPABILITIES: RuntimeCapabilities = {
  supports_tree_stop: false,
  platform: "unknown",
};

export const WorkspaceFingerprintSchema = z.object({
  registry_stamp: z.string(),
  modern_registry_stamp: z.string().optional(),
  store_stamp: z.string(),
});
export type WorkspaceFingerprint = z.infer<typeof WorkspaceFingerprintSchema>;

export const OperationEventPayloadSchema = z.object({
  kind: z.enum(["created", "progress", "stopping", "completed", "failed", "cancelled"]),
  operation: OperationSchema,
});
export type OperationEventPayload = z.infer<typeof OperationEventPayloadSchema>;

export const WorkspaceChangedPayloadSchema = z.object({
  reason: z.enum(["operation_finished", "settings_saved", "metadata_saved", "catalog_updated"]),
  project_key: z.string().nullish(),
});
export type WorkspaceChangedPayload = z.infer<typeof WorkspaceChangedPayloadSchema>;

export type JobRequest = {
  action: string;
  project_key?: string;
  name?: string;
  parent?: string;
  template?: string;
  reference?: string;
  profile?: string;
  firmware_source?: string;
  ui_source?: string;
  protocol_source?: string;
  target?: string;
};

export function nameError(name: string): string | null {
  if (name.length < 3 || name.length > 100) {
    return "Use 3–100 ASCII letters, digits or underscores.";
  }
  if (!/^[a-z][a-z0-9_]*$/i.test(name)) {
    return "Start with an ASCII letter; use only letters, digits and underscores.";
  }
  if (/^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])$/i.test(name)) {
    return "This is a reserved Windows device name.";
  }
  return null;
}

export function progressValue(progress: Operation["progress"]): number | undefined {
  if (!progress || progress.total <= 0) {
    return undefined;
  }
  return Math.max(0, Math.min(100, Math.round((progress.step / progress.total) * 100)));
}

export function isActive(op?: Operation): boolean {
  return !!op && (op.status === "running" || op.status === "stopping");
}

export function duration(op: Operation): string {
  const seconds = Math.max(0, Math.round(((op.ended ?? Date.now()) - op.started) / 1000));
  return seconds < 60 ? `${seconds}s` : `${Math.floor(seconds / 60)}m ${seconds % 60}s`;
}

const STATUS_LABELS: Record<string, string> = {
  ready: "Ready",
  duplicate: "Shared identity",
  missing: "Location missing",
  inaccessible: "Access needed",
  incomplete: "Incomplete",
  invalid: "Invalid metadata",
  "identity-mismatch": "Identity mismatch",
  running: "Running",
  stopping: "Stopping",
  succeeded: "Succeeded",
  failed: "Failed",
  cancelled: "Stopped",
  interrupted: "Interrupted",
};

export function statusLabel(status: string): string {
  return STATUS_LABELS[status] ?? status;
}
