import {
  ExternalLink,
  GitBranch,
  GitCommitHorizontal,
  RefreshCw,
} from "lucide-react";
import { EmptyState, StatTile, StatusBadge } from "@/components/common";
import type { ProjectGitInfo } from "@/services/projects";

export interface RepositoryTabProps {
  git: ProjectGitInfo | null;
  loading: boolean;
  onRefresh: () => void;
  onOpenRemoteUrl: (url: string) => void;
}

export function RepositoryTab({
  git,
  loading,
  onRefresh,
  onOpenRemoteUrl,
}: RepositoryTabProps) {
  if (loading && !git) {
    return (
      <section className="surface">
        <p className="muted">Inspecting local Git repository state (read-only)…</p>
      </section>
    );
  }

  if (!git || !git.available) {
    return (
      <section className="surface">
        <div className="between">
          <div>
            <span className="eyebrow">PROJECT REPOSITORY</span>
            <h2>No Git repository detected</h2>
          </div>
          <button type="button" className="btn small" onClick={onRefresh}>
            <RefreshCw size={14} />
            Recheck
          </button>
        </div>
        <EmptyState
          icon={<GitBranch size={28} />}
          title={
            git?.status === "git_missing"
              ? "Git executable unavailable"
              : "This project is not initialized as a Git repository"
          }
          description={
            git?.error ||
            "Studio never runs `git init`, `git fetch`, or mutating Git commands automatically. Local project organization and CLI workflows remain available."
          }
        />
      </section>
    );
  }

  return (
    <div className="project-git-layout">
      <section className="surface">
        <div className="between">
          <div>
            <span className="eyebrow">LOCAL GIT REPOSITORY (READ-ONLY)</span>
            <h2>
              {git.detached
                ? `Detached at ${git.head_short_sha ?? "HEAD"}`
                : git.branch || "Git repository"}
            </h2>
            {git.upstream && (
              <p className="muted tiny">
                Upstream: <code>{git.upstream}</code> · ↑{git.ahead} / ↓{git.behind}
              </p>
            )}
          </div>
          <div className="actions">
            <StatusBadge value={git.is_dirty ? "duplicate" : "ready"} />
            <button type="button" className="btn small" onClick={onRefresh}>
              <RefreshCw size={14} />
              Refresh
            </button>
          </div>
        </div>

        <div className="stat-tiles">
          <StatTile
            tone={git.is_dirty ? "warn" : "ok"}
            label="Modified items"
            value={git.staged + git.unstaged + git.untracked}
          />
          <StatTile tone="quiet" label="Staged" value={git.staged} />
          <StatTile tone="quiet" label="Unstaged" value={git.unstaged} />
          <StatTile tone="quiet" label="Untracked" value={git.untracked} />
        </div>

        {git.head_short_sha && (
          <div className="head-commit-box">
            <span className="eyebrow">LATEST COMMIT</span>
            <div className="inline">
              <code>{git.head_short_sha}</code>
              <strong>{git.head_subject || "(no subject)"}</strong>
            </div>
            {git.head_date && <span className="muted tiny">{git.head_date}</span>}
          </div>
        )}

        <div className="remotes-section">
          <span className="eyebrow">CONFIGURED REMOTES</span>
          {git.remotes.length > 0 ? (
            <div className="config-file-list">
              {git.remotes.map(remote => (
                <div key={remote.name} className="config-file-row">
                  <div>
                    <strong>{remote.name}</strong>
                    <p className="muted tiny">
                      <code>{remote.display_url}</code>
                    </p>
                  </div>
                  {remote.openable_https_url && (
                    <button
                      type="button"
                      className="btn small"
                      onClick={() => onOpenRemoteUrl(remote.openable_https_url!)}
                    >
                      <ExternalLink size={13} />
                      Open remote
                    </button>
                  )}
                </div>
              ))}
            </div>
          ) : (
            <p className="muted tiny">No Git remotes configured on this local repository.</p>
          )}
        </div>
      </section>

      <section className="surface">
        <div className="section-heading">
          <div>
            <span className="eyebrow">RECENT LOCAL HISTORY</span>
            <h2>Latest commits</h2>
          </div>
          <span className="muted tiny">Strictly local · zero network calls</span>
        </div>

        {git.recent_commits.length > 0 ? (
          <div className="config-file-list">
            {git.recent_commits.map(commit => (
              <div key={commit.sha} className="config-file-row">
                <div>
                  <div className="inline">
                    <GitCommitHorizontal size={14} />
                    <code>{commit.short_sha}</code>
                    <strong>{commit.subject}</strong>
                  </div>
                  <p className="muted tiny">
                    {commit.author} · {commit.date}
                  </p>
                </div>
              </div>
            ))}
          </div>
        ) : (
          <p className="muted tiny">No commits found in this local repository yet.</p>
        )}
      </section>
    </div>
  );
}
