import {
  ArrowRight,
  ExternalLink,
  GitBranch,
  RefreshCw,
} from "lucide-react";
import {
  describeLocalStatus,
  describeRemoteStatus,
  describeSyncState,
  formatTimestamp,
  type RepositorySnapshot,
} from "@/services/repositories";

export interface RepositoryCardProps {
  repository: RepositorySnapshot;
  refreshing: boolean;
  onOpen: (repoId: string) => void;
  onRefresh: (repoId: string) => void;
  onOpenGitHub: (url: string) => void;
}

export function RepositoryCard({
  repository,
  refreshing,
  onOpen,
  onRefresh,
  onOpenGitHub,
}: RepositoryCardProps) {
  const localBadge = describeLocalStatus(repository.local);
  const syncBadge = describeSyncState(repository.sync);
  const remoteBadge = describeRemoteStatus(repository.remote);

  const activeBranchLabel = repository.local.detached_head
    ? "Detached HEAD"
    : repository.local.active_branch ?? "Unavailable";

  const matchedRemoteBranch = repository.remote.branches.find(
    branch =>
      branch.name ===
      (repository.local.active_branch ?? repository.remote.default_branch)
  );

  return (
    <article className="surface repo-card">
      <div className="repo-card-top">
        <div className="repo-card-title">
          <span className="eyebrow">
            {repository.owner} / {repository.repo}
          </span>
          <h2>{repository.name}</h2>
          <p>{repository.remote.description || repository.purpose}</p>
        </div>

        <button
          type="button"
          className="icon-btn"
          aria-label={`Refresh ${repository.name}`}
          title="Refresh local & remote status"
          disabled={refreshing}
          onClick={() => onRefresh(repository.id)}
        >
          <RefreshCw size={16} className={refreshing ? "spin" : ""} />
        </button>
      </div>

      <div className="repo-badges">
        <span className={`repo-pill tone-${localBadge.tone}`}>
          {localBadge.label}
        </span>
        <span className={`repo-pill tone-${syncBadge.tone}`}>
          {syncBadge.label}
        </span>
        <span className={`repo-pill tone-${remoteBadge.tone}`}>
          {remoteBadge.label}
        </span>
      </div>

      <div className="repo-meta-rows">
        <div className="repo-meta-cell">
          <small>Local branch</small>
          <strong title={activeBranchLabel}>
            <GitBranch
              size={12}
              style={{ display: "inline", marginRight: 5, verticalAlign: -1 }}
            />
            {activeBranchLabel}
          </strong>
        </div>

        <div className="repo-meta-cell">
          <small>Local HEAD</small>
          <code title={repository.local.head_commit?.sha ?? "No local commit"}>
            {repository.local.head_commit
              ? `${repository.local.head_commit.short_sha} · ${repository.local.head_commit.subject}`
              : "No local checkout"}
          </code>
        </div>

        <div className="repo-meta-cell">
          <small>GitHub default</small>
          <strong>{repository.remote.default_branch ?? "Unknown"}</strong>
        </div>

        <div className="repo-meta-cell">
          <small>Observed remote tip</small>
          <code title={matchedRemoteBranch?.sha ?? "Not observed"}>
            {matchedRemoteBranch
              ? `${matchedRemoteBranch.name} @ ${matchedRemoteBranch.short_sha}`
              : "Unavailable"}
          </code>
        </div>
      </div>

      <p className="tiny muted">{repository.sync.detail}</p>

      <div className="repo-card-footer">
        <span className="tiny muted">
          Updated {formatTimestamp(repository.last_refreshed_at)}
        </span>
        <div className="actions">
          <button
            type="button"
            className="btn small"
            onClick={() => onOpenGitHub(repository.remote_url)}
          >
            GitHub
            <ExternalLink size={13} />
          </button>
          <button
            type="button"
            className="btn small primary"
            onClick={() => onOpen(repository.id)}
          >
            Inspect
            <ArrowRight size={13} />
          </button>
        </div>
      </div>
    </article>
  );
}
