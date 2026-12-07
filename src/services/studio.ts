import { invoke, isTauri } from "@tauri-apps/api/core";
import { z } from "zod";
import {
  ReleaseInfoSchema,
  RepositorySnapshotSchema,
  TagInfoSchema,
  type BadgeTone,
} from "./repositories";
import { parseBridgeError, RuntimeCapabilitiesSchema } from "./schemas";

export const EmbeddedBuildMetadataSchema = z.object({
  app_name: z.string(),
  version: z.string(),
  identifier: z.string(),
  git_sha: z.string().nullish(),
  git_short_sha: z.string().nullish(),
  git_branch: z.string().nullish(),
  git_dirty: z.string(),
  build_timestamp: z.string(),
  build_timestamp_source: z.string(),
  profile: z.string(),
  target: z.string(),
  target_os: z.string(),
  target_arch: z.string(),
  rustc_version: z.string(),
});
export type EmbeddedBuildMetadata = z.infer<typeof EmbeddedBuildMetadataSchema>;

export const VersionAlignmentInfoSchema = z.object({
  running_version: z.string(),
  package_json_version: z.string().nullish(),
  cargo_toml_version: z.string().nullish(),
  tauri_conf_version: z.string().nullish(),
  source_available: z.boolean(),
  source_aligned: z.boolean(),
  running_matches_source_version: z.boolean(),
  running_matches_source_commit: z.boolean().nullish(),
  comparison_status: z.string(),
  comparison_detail: z.string(),
});
export type VersionAlignmentInfo = z.infer<typeof VersionAlignmentInfoSchema>;

export const StudioReleaseSummarySchema = z.object({
  remote_status: z.string(),
  remote_default_branch: z.string().nullish(),
  remote_head_sha: z.string().nullish(),
  latest_stable_release: z.string().nullish(),
  latest_prerelease: z.string().nullish(),
  releases: z.array(ReleaseInfoSchema),
  tags: z.array(TagInfoSchema),
  note: z.string(),
});
export type StudioReleaseSummary = z.infer<typeof StudioReleaseSummarySchema>;

export const EcosystemHealthItemSchema = z.object({
  id: z.string(),
  name: z.string(),
  category: z.string(),
  status: z.string(),
  summary: z.string(),
  detail: z.string(),
  cached: z.boolean(),
});
export type EcosystemHealthItem = z.infer<typeof EcosystemHealthItemSchema>;

export const StorageMigrationReportSchema = z.object({
  status: z.string(),
  legacy_dir: z.string().nullish(),
  target_dir: z.string(),
  detail: z.string(),
  requires_user_action: z.boolean(),
  backup_copied: z.boolean(),
});
export type StorageMigrationReport = z.infer<
  typeof StorageMigrationReportSchema
>;

export const StudioDiagnosticItemSchema = z.object({
  id: z.string(),
  severity: z.string(),
  category: z.string(),
  title: z.string(),
  detail: z.string(),
});
export type StudioDiagnosticItem = z.infer<typeof StudioDiagnosticItemSchema>;

export const StudioStorageInfoSchema = z.object({
  app_data_dir: z.string(),
  active_store_path: z.string(),
  legacy_data_dir: z.string().nullish(),
  pinora_studio_home_override: z.boolean(),
  schema_version: z.number().nullish(),
  store_status: z.string(),
  store_size_bytes: z.number().nullish(),
  backup_path: z.string(),
  backup_exists: z.boolean(),
  store_lock_present: z.boolean(),
  runner_lock_present: z.boolean(),
  log_dir: z.string().nullish(),
  migration: StorageMigrationReportSchema,
  cache_summary: z.array(z.string()),
  diagnostics: z.array(StudioDiagnosticItemSchema),
});
export type StudioStorageInfo = z.infer<typeof StudioStorageInfoSchema>;

export const StudioInfoSnapshotSchema = z.object({
  inspected_at: z.number(),
  build: EmbeddedBuildMetadataSchema,
  versions: VersionAlignmentInfoSchema,
  studio_repo: RepositorySnapshotSchema,
  releases: StudioReleaseSummarySchema,
  health: z.array(EcosystemHealthItemSchema),
  storage: StudioStorageInfoSchema,
  diagnostics: z.array(StudioDiagnosticItemSchema),
  capabilities: RuntimeCapabilitiesSchema,
});
export type StudioInfoSnapshot = z.infer<typeof StudioInfoSnapshotSchema>;

export const DiagnosticExportPreviewSchema = z.object({
  format: z.string(),
  include_local_paths: z.boolean(),
  redaction_notes: z.array(z.string()),
  excluded_categories: z.array(z.string()),
  content: z.string(),
  byte_length: z.number(),
});
export type DiagnosticExportPreview = z.infer<
  typeof DiagnosticExportPreviewSchema
>;

export type DiagnosticExportFormat = "markdown" | "json";
export type StudioPathScope = "source" | "storage" | "legacy" | "logs";

async function call<T>(
  cmd: string,
  args?: Record<string, unknown>
): Promise<T> {
  if (!isTauri()) {
    throw new Error(
      "Studio needs its desktop connection to inspect build metadata, storage, and ecosystem health."
    );
  }
  try {
    return await invoke<T>(cmd, args);
  } catch (err) {
    throw parseBridgeError(err);
  }
}

export const studioBridge = {
  async inspect(
    includeRemote = false,
    forceRemote = false
  ): Promise<StudioInfoSnapshot> {
    return StudioInfoSnapshotSchema.parse(
      await call("inspect_studio_info", { includeRemote, forceRemote })
    );
  },

  async previewExport(
    format: DiagnosticExportFormat,
    includeLocalPaths: boolean
  ): Promise<DiagnosticExportPreview> {
    return DiagnosticExportPreviewSchema.parse(
      await call("preview_diagnostic_report", { format, includeLocalPaths })
    );
  },

  async exportReport(
    format: DiagnosticExportFormat,
    includeLocalPaths: boolean
  ): Promise<string | null> {
    return call<string | null>("export_diagnostic_report", {
      format,
      includeLocalPaths,
    });
  },

  openPath(
    scope: StudioPathScope,
    relativePath: string,
    editor: boolean
  ): Promise<void> {
    return call("open_studio_path", { scope, relativePath, editor });
  },
};

export function describeVersionComparison(status: string): {
  label: string;
  tone: BadgeTone;
} {
  switch (status) {
    case "aligned":
      return { label: "Aligned with source", tone: "ok" };
    case "running_older_build":
      return { label: "Running different build commit", tone: "warn" };
    case "source_dirty":
      return { label: "Source has local edits", tone: "warn" };
    case "version_drift":
      return { label: "Version drift detected", tone: "error" };
    case "source_unavailable":
      return { label: "Source checkout unavailable", tone: "muted" };
    case "git_unavailable":
      return { label: "Git comparison unavailable", tone: "muted" };
    default:
      return { label: status, tone: "muted" };
  }
}

export function describeHealthStatus(status: string): {
  label: string;
  tone: BadgeTone;
} {
  switch (status) {
    case "healthy":
      return { label: "Healthy", tone: "ok" };
    case "warning":
      return { label: "Warning", tone: "warn" };
    case "incompatible":
      return { label: "Incompatible", tone: "error" };
    case "blocked":
      return { label: "Blocked", tone: "error" };
    case "missing":
      return { label: "Missing", tone: "warn" };
    case "not_inspected":
      return { label: "Not inspected yet", tone: "muted" };
    default:
      return { label: "Unknown", tone: "muted" };
  }
}

export function describeMigrationStatus(status: string): {
  label: string;
  tone: BadgeTone;
} {
  switch (status) {
    case "not_needed":
      return { label: "No legacy migration needed", tone: "ok" };
    case "migrated":
      return { label: "Migrated safely", tone: "ok" };
    case "already_synced":
      return { label: "Already migrated", tone: "ok" };
    case "override_active":
      return { label: "Custom home override", tone: "accent" };
    case "conflict":
      return { label: "Manual review needed", tone: "warn" };
    case "locked":
      return { label: "Deferred (lock active)", tone: "warn" };
    case "legacy_corrupt":
      return { label: "Legacy store invalid", tone: "warn" };
    case "destination_corrupt":
      return { label: "Active store invalid", tone: "error" };
    case "error":
      return { label: "Migration error", tone: "error" };
    default:
      return { label: status, tone: "muted" };
  }
}

export function describeStoreStatus(status: string): {
  label: string;
  tone: BadgeTone;
} {
  switch (status) {
    case "valid":
      return { label: "Valid", tone: "ok" };
    case "missing":
      return { label: "Not initialized yet", tone: "muted" };
    case "unsupported_schema":
      return { label: "Unsupported schema", tone: "error" };
    case "corrupt":
      return { label: "Corrupt JSON", tone: "error" };
    default:
      return { label: "Unavailable", tone: "warn" };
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

export function formatBytes(bytes: number | null | undefined): string {
  if (bytes == null || Number.isNaN(bytes)) {
    return "—";
  }
  if (bytes < 1024) {
    return `${bytes} B`;
  }
  if (bytes < 1024 * 1024) {
    return `${(bytes / 1024).toFixed(1)} KB`;
  }
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}
