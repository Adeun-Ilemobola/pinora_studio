import { invoke, isTauri } from "@tauri-apps/api/core";
import { z } from "zod";
import { parseBridgeError } from "./schemas";

function requireDesktop(): void {
  if (!isTauri()) {
    throw new Error(
      "Studio needs its desktop connection to inspect local Git checkouts and GitHub repositories."
    );
  }
}

async function call<T>(
  command: string,
  args?: Record<string, unknown>
): Promise<T> {
  requireDesktop();
  try {
    return await invoke<T>(command, args);
  } catch (err) {
    throw parseBridgeError(err);
  }
}

export const CommitSummarySchema = z.object({
  sha: z.string(),
  short_sha: z.string(),
  author: z.string(),
  date: z.string(),
  subject: z.string(),
  parents: z.array(z.string()),
  refs: z.array(z.string()),
  files_changed: z.number().nullable(),
  insertions: z.number().nullable(),
  deletions: z.number().nullable(),
  remote_present: z.boolean().nullable(),
  html_url: z.string().nullable(),
});
export type CommitSummary = z.infer<typeof CommitSummarySchema>;

export const CommitFileChangeSchema = z.object({
  path: z.string(),
  previous_path: z.string().nullable(),
  status: z.string(),
  additions: z.number().nullable(),
  deletions: z.number().nullable(),
});
export type CommitFileChange = z.infer<typeof CommitFileChangeSchema>;

export const CommitDetailSchema = z.object({
  sha: z.string(),
  short_sha: z.string(),
  author: z.string(),
  date: z.string(),
  subject: z.string(),
  body: z.string(),
  parents: z.array(z.string()),
  files_changed: z.number(),
  insertions: z.number(),
  deletions: z.number(),
  files: z.array(CommitFileChangeSchema),
  files_truncated: z.boolean(),
  html_url: z.string().nullable(),
});
export type CommitDetail = z.infer<typeof CommitDetailSchema>;

export const CommitHistoryPageSchema = z.object({
  repo_id: z.string(),
  source: z.string(),
  branch: z.string().nullable(),
  items: z.array(CommitSummarySchema),
  page: z.number(),
  per_page: z.number(),
  has_more: z.boolean(),
  notice: z.string().nullable(),
});
export type CommitHistoryPage = z.infer<typeof CommitHistoryPageSchema>;

export const BranchInfoSchema = z.object({
  name: z.string(),
  kind: z.string(),
  sha: z.string(),
  short_sha: z.string(),
  is_current: z.boolean(),
  is_default: z.boolean(),
  upstream: z.string().nullable(),
  ahead: z.number().nullable(),
  behind: z.number().nullable(),
  track_status: z.string().nullable(),
  last_commit_date: z.string().nullable(),
  last_commit_subject: z.string().nullable(),
  html_url: z.string().nullable(),
});
export type BranchInfo = z.infer<typeof BranchInfoSchema>;

export const TagInfoSchema = z.object({
  name: z.string(),
  sha: z.string(),
  short_sha: z.string(),
  source: z.string(),
  date: z.string().nullable(),
  message: z.string().nullable(),
});
export type TagInfo = z.infer<typeof TagInfoSchema>;

export const RemoteUrlInfoSchema = z.object({
  name: z.string(),
  fetch_url: z.string(),
  push_url: z.string(),
});
export type RemoteUrlInfo = z.infer<typeof RemoteUrlInfoSchema>;

export const FileChangeEntrySchema = z.object({
  path: z.string(),
  original_path: z.string().nullable(),
  category: z.string(),
  index_status: z.string(),
  worktree_status: z.string(),
});
export type FileChangeEntry = z.infer<typeof FileChangeEntrySchema>;

export const WorkingTreeSummarySchema = z.object({
  clean: z.boolean(),
  staged: z.number(),
  unstaged: z.number(),
  untracked: z.number(),
  renamed: z.number(),
  deleted: z.number(),
  conflicted: z.number(),
  total: z.number(),
  truncated: z.boolean(),
  files: z.array(FileChangeEntrySchema),
});
export type WorkingTreeSummary = z.infer<typeof WorkingTreeSummarySchema>;

export const SyncComparisonSchema = z.object({
  state: z.string(),
  comparison_ref: z.string().nullable(),
  remote_branch: z.string().nullable(),
  remote_sha: z.string().nullable(),
  ahead: z.number().nullable(),
  behind: z.number().nullable(),
  detail: z.string(),
});
export type SyncComparison = z.infer<typeof SyncComparisonSchema>;

export const LocalRepoInfoSchema = z.object({
  status: z.string(),
  git_available: z.boolean(),
  git_version: z.string().nullable(),
  root: z.string().nullable(),
  active_branch: z.string().nullable(),
  detached_head: z.boolean(),
  head_commit: CommitSummarySchema.nullable(),
  upstream_branch: z.string().nullable(),
  tracking_ahead: z.number().nullable(),
  tracking_behind: z.number().nullable(),
  tracking_status: z.string(),
  remotes: z.array(RemoteUrlInfoSchema),
  local_branches: z.array(BranchInfoSchema),
  remote_tracking_branches: z.array(BranchInfoSchema),
  tags: z.array(TagInfoSchema),
  working_tree: WorkingTreeSummarySchema,
  manifest_version: z.string().nullable(),
  manifest_source: z.string().nullable(),
  observed_at: z.number(),
  error: z.string().nullable(),
});
export type LocalRepoInfo = z.infer<typeof LocalRepoInfoSchema>;

export const RateLimitInfoSchema = z.object({
  limit: z.number().nullable(),
  remaining: z.number().nullable(),
  reset_at: z.number().nullable(),
  authenticated: z.boolean(),
});
export type RateLimitInfo = z.infer<typeof RateLimitInfoSchema>;

export const RemoteRepoInfoSchema = z.object({
  status: z.string(),
  description: z.string().nullable(),
  default_branch: z.string().nullable(),
  visibility: z.string().nullable(),
  archived: z.boolean(),
  pushed_at: z.string().nullable(),
  open_issues_count: z.number().nullable(),
  html_url: z.string(),
  branches: z.array(BranchInfoSchema),
  tags: z.array(TagInfoSchema),
  observed_at: z.number().nullable(),
  stale: z.boolean(),
  rate_limit: RateLimitInfoSchema.nullable(),
  error: z.string().nullable(),
});
export type RemoteRepoInfo = z.infer<typeof RemoteRepoInfoSchema>;

export const RepositorySnapshotSchema = z.object({
  id: z.string(),
  name: z.string(),
  purpose: z.string(),
  owner: z.string(),
  repo: z.string(),
  remote_url: z.string(),
  configured_local_path: z.string().nullable(),
  resolved_local_path: z.string().nullable(),
  local_path_source: z.string(),
  local: LocalRepoInfoSchema,
  remote: RemoteRepoInfoSchema,
  sync: SyncComparisonSchema,
  diagnostics: z.array(z.string()),
  last_refreshed_at: z.number(),
});
export type RepositorySnapshot = z.infer<typeof RepositorySnapshotSchema>;

export const WorkflowRunInfoSchema = z.object({
  id: z.number(),
  name: z.string(),
  display_title: z.string(),
  status: z.string(),
  conclusion: z.string().nullable(),
  branch: z.string().nullable(),
  head_sha: z.string(),
  short_sha: z.string(),
  event: z.string(),
  created_at: z.string(),
  updated_at: z.string(),
  html_url: z.string(),
});
export type WorkflowRunInfo = z.infer<typeof WorkflowRunInfoSchema>;

export const ActionsPageSchema = z.object({
  repo_id: z.string(),
  status: z.string(),
  items: z.array(WorkflowRunInfoSchema),
  page: z.number(),
  has_more: z.boolean(),
  observed_at: z.number().nullable(),
  stale: z.boolean(),
  error: z.string().nullable(),
});
export type ActionsPage = z.infer<typeof ActionsPageSchema>;

export const ReleaseInfoSchema = z.object({
  id: z.number(),
  tag_name: z.string(),
  name: z.string(),
  draft: z.boolean(),
  prerelease: z.boolean(),
  published_at: z.string().nullable(),
  body_excerpt: z.string().nullable(),
  html_url: z.string(),
});
export type ReleaseInfo = z.infer<typeof ReleaseInfoSchema>;

export const ReleasesPageSchema = z.object({
  repo_id: z.string(),
  status: z.string(),
  releases: z.array(ReleaseInfoSchema),
  remote_tags: z.array(TagInfoSchema),
  local_tags: z.array(TagInfoSchema),
  manifest_version: z.string().nullable(),
  manifest_source: z.string().nullable(),
  page: z.number(),
  has_more: z.boolean(),
  observed_at: z.number().nullable(),
  stale: z.boolean(),
  error: z.string().nullable(),
});
export type ReleasesPage = z.infer<typeof ReleasesPageSchema>;

export const CollaborationItemSchema = z.object({
  number: z.number(),
  kind: z.string(),
  title: z.string(),
  state: z.string(),
  draft: z.boolean(),
  author: z.string(),
  labels: z.array(z.string()),
  created_at: z.string(),
  updated_at: z.string(),
  comments: z.number(),
  html_url: z.string(),
});
export type CollaborationItem = z.infer<typeof CollaborationItemSchema>;

export const CollaborationPageSchema = z.object({
  repo_id: z.string(),
  status: z.string(),
  issues: z.array(CollaborationItemSchema),
  pull_requests: z.array(CollaborationItemSchema),
  page: z.number(),
  has_more: z.boolean(),
  observed_at: z.number().nullable(),
  stale: z.boolean(),
  error: z.string().nullable(),
});
export type CollaborationPage = z.infer<typeof CollaborationPageSchema>;

export const repositoriesBridge = {
  async list(
    includeRemote = true,
    forceRemote = false
  ): Promise<RepositorySnapshot[]> {
    return RepositorySnapshotSchema.array().parse(
      await call("list_repositories", {
        includeRemote,
        forceRemote,
      })
    );
  },

  async refresh(
    repoId: string,
    includeRemote = true,
    forceRemote = false
  ): Promise<RepositorySnapshot> {
    return RepositorySnapshotSchema.parse(
      await call("refresh_repository", {
        repoId,
        includeRemote,
        forceRemote,
      })
    );
  },

  async savePath(
    repoId: string,
    localPath: string
  ): Promise<RepositorySnapshot> {
    return RepositorySnapshotSchema.parse(
      await call("save_repository_path", {
        repoId,
        localPath,
      })
    );
  },

  async history(params: {
    repoId: string;
    source: "local" | "remote";
    branch?: string;
    page?: number;
    perPage?: number;
  }): Promise<CommitHistoryPage> {
    return CommitHistoryPageSchema.parse(
      await call("load_repository_history", {
        repoId: params.repoId,
        source: params.source,
        branch: params.branch ?? null,
        page: params.page ?? 1,
        perPage: params.perPage ?? 20,
      })
    );
  },

  async commitDetail(params: {
    repoId: string;
    source: "local" | "remote";
    sha: string;
    remotePresent?: boolean;
  }): Promise<CommitDetail> {
    return CommitDetailSchema.parse(
      await call("load_commit_detail", {
        repoId: params.repoId,
        source: params.source,
        sha: params.sha,
        remotePresent: params.remotePresent ?? params.source === "remote",
      })
    );
  },

  async actions(
    repoId: string,
    page = 1,
    forceRefresh = false
  ): Promise<ActionsPage> {
    return ActionsPageSchema.parse(
      await call("load_repository_actions", {
        repoId,
        page,
        forceRefresh,
      })
    );
  },

  async releases(
    repoId: string,
    page = 1,
    forceRefresh = false
  ): Promise<ReleasesPage> {
    return ReleasesPageSchema.parse(
      await call("load_repository_releases", {
        repoId,
        page,
        forceRefresh,
      })
    );
  },

  async collaboration(
    repoId: string,
    page = 1,
    forceRefresh = false
  ): Promise<CollaborationPage> {
    return CollaborationPageSchema.parse(
      await call("load_repository_collaboration", {
        repoId,
        page,
        forceRefresh,
      })
    );
  },

  async openLocation(repoId: string, editor = false): Promise<void> {
    await call("open_repository_location", { repoId, editor });
  },

  async openUrl(url: string): Promise<void> {
    await call("open_repository_url", { url });
  },
};

export type BadgeTone = "ok" | "warn" | "error" | "accent" | "muted";

export function describeSyncState(sync: SyncComparison): {
  label: string;
  tone: BadgeTone;
} {
  switch (sync.state) {
    case "synced":
      return { label: "Synchronized", tone: "ok" };
    case "ahead":
      return {
        label: `Ahead ${sync.ahead ?? ""}`.trim(),
        tone: "accent",
      };
    case "behind":
      return {
        label: `Behind ${sync.behind ?? ""}`.trim(),
        tone: "warn",
      };
    case "diverged":
      return {
        label: `Diverged +${sync.ahead ?? 0}/-${sync.behind ?? 0}`,
        tone: "warn",
      };
    case "detached_head":
      return { label: "Detached HEAD", tone: "warn" };
    case "missing_upstream":
      return { label: "No upstream", tone: "muted" };
    case "remote_commit_not_in_local_db":
      return { label: "Remote updated (unfetched)", tone: "warn" };
    case "no_remote_match":
      return { label: "Local-only branch", tone: "muted" };
    case "offline":
      return { label: "Sync unavailable", tone: "warn" };
    case "remote_only":
      return { label: "Remote only", tone: "muted" };
    default:
      return { label: "Unknown sync", tone: "muted" };
  }
}

export function describeLocalStatus(local: LocalRepoInfo): {
  label: string;
  tone: BadgeTone;
} {
  if (local.status === "ready") {
    return local.working_tree.clean
      ? { label: "Clean working tree", tone: "ok" }
      : {
          label: `${local.working_tree.total} local ${local.working_tree.total === 1 ? "change" : "changes"}`,
          tone: local.working_tree.conflicted > 0 ? "error" : "warn",
        };
  }
  switch (local.status) {
    case "not_configured":
      return { label: "No local checkout", tone: "muted" };
    case "missing":
      return { label: "Missing local folder", tone: "warn" };
    case "not_a_repo":
      return { label: "Not a Git repo", tone: "error" };
    case "git_missing":
      return { label: "Git unavailable", tone: "error" };
    default:
      return { label: "Local inspection error", tone: "error" };
  }
}

export function describeRemoteStatus(remote: RemoteRepoInfo): {
  label: string;
  tone: BadgeTone;
} {
  if (remote.status === "ok" && remote.stale) {
    return { label: "Stale cache", tone: "warn" };
  }
  switch (remote.status) {
    case "ok":
      return { label: "GitHub connected", tone: "ok" };
    case "offline":
      return { label: "GitHub offline", tone: "warn" };
    case "rate_limited":
      return { label: "Rate limited", tone: "warn" };
    case "not_found":
      return { label: "Remote not found", tone: "error" };
    case "not_loaded":
      return { label: "Not fetched yet", tone: "muted" };
    default:
      return { label: "Remote error", tone: "error" };
  }
}

export function formatTimestamp(value: number | string | null | undefined): string {
  if (value === null || value === undefined || value === "") {
    return "Never";
  }
  const date = typeof value === "number" ? new Date(value) : new Date(value);
  if (Number.isNaN(date.getTime())) {
    return String(value);
  }
  return date.toLocaleString(undefined, {
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function formatShortDate(value: string | null | undefined): string {
  if (!value) {
    return "—";
  }
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }
  return date.toLocaleDateString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}
