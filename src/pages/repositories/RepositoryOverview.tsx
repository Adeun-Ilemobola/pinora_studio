import { FolderOpen, Save, Trash2 } from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import { CopyPath } from "@/components/common";
import { bridge } from "@/services/bridge";
import {
  describeLocalStatus,
  describeRemoteStatus,
  describeSyncState,
  formatTimestamp,
  type RepositorySnapshot,
} from "@/services/repositories";

export interface RepositoryOverviewProps {
  repository: RepositorySnapshot;
  savingPath: boolean;
  onSavePath: (path: string) => Promise<void>;
}

const PATH_SOURCE_LABELS: Record<string, string> = {
  configured: "Configured in Studio settings",
  env: "Environment variable override",
  sibling: "Detected sibling checkout",
  none: "Remote only (no local checkout)",
};

export function RepositoryOverview({
  repository,
  savingPath,
  onSavePath,
}: RepositoryOverviewProps) {
  const [pathDraft, setPathDraft] = useState(
    repository.configured_local_path ?? ""
  );
  const [pathError, setPathError] = useState("");

  useEffect(() => {
    setPathDraft(repository.configured_local_path ?? "");
    setPathError("");
  }, [repository.id, repository.configured_local_path]);

  const localBadge = describeLocalStatus(repository.local);
  const syncBadge = describeSyncState(repository.sync);
  const remoteBadge = describeRemoteStatus(repository.remote);

  const pickDirectory = async () => {
    setPathError("");
    try {
      const selected = await bridge.directory();
      if (selected) {
        setPathDraft(selected);
      }
    } catch (err) {
      setPathError(String(err));
    }
  };

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault();
    setPathError("");
    try {
      await onSavePath(pathDraft.trim());
    } catch (err) {
      setPathError(String(err));
    }
  };

  const handleClearPath = async () => {
    setPathError("");
    try {
      await onSavePath("");
      setPathDraft("");
    } catch (err) {
      setPathError(String(err));
    }
  };

  return (
    <div className="repo-detail-grid">
      <section className="surface repo-panel">
        <span className="eyebrow">LOCAL CHECKOUT</span>
        <h3>Local Git state</h3>
        <dl>
          <dt>Status</dt>
          <dd>
            <span className={`repo-pill tone-${localBadge.tone}`}>
              {localBadge.label}
            </span>
          </dd>
          <dt>Discovery source</dt>
          <dd>
            {PATH_SOURCE_LABELS[repository.local_path_source] ??
              repository.local_path_source}
          </dd>
          <dt>Resolved root</dt>
          <dd>
            {repository.local.root ? (
              <CopyPath value={repository.local.root} />
            ) : repository.resolved_local_path ? (
              <CopyPath value={repository.resolved_local_path} />
            ) : (
              <span className="muted">Not configured</span>
            )}
          </dd>
          <dt>Active branch</dt>
          <dd>
            {repository.local.detached_head
              ? "Detached HEAD"
              : repository.local.active_branch ?? "—"}
          </dd>
          <dt>Upstream branch</dt>
          <dd>{repository.local.upstream_branch ?? "None configured"}</dd>
          <dt>Local HEAD</dt>
          <dd>
            {repository.local.head_commit ? (
              <div>
                <CopyPath value={repository.local.head_commit.sha} />
                <p className="tiny muted">
                  {repository.local.head_commit.subject} ·{" "}
                  {repository.local.head_commit.author}
                </p>
              </div>
            ) : (
              "—"
            )}
          </dd>
          <dt>Source manifest</dt>
          <dd>
            {repository.local.manifest_version
              ? `${repository.local.manifest_version} (${repository.local.manifest_source})`
              : "Not detected"}
          </dd>
          <dt>Observed</dt>
          <dd>{formatTimestamp(repository.local.observed_at)}</dd>
        </dl>

        <form
          className="repo-path-form"
          onSubmit={event => void handleSubmit(event)}
        >
          <label>
            Configure local checkout path
            <div className="input-action">
              <input
                aria-label="Local repository path"
                placeholder="Optional local directory (leave blank for remote-only or sibling)"
                value={pathDraft}
                onChange={event => setPathDraft(event.target.value)}
              />
              <button
                type="button"
                className="btn"
                aria-label="Browse repository folder"
                onClick={() => void pickDirectory()}
              >
                <FolderOpen size={16} />
              </button>
            </div>
          </label>
          {pathError && <p className="tiny" style={{ color: "var(--error)" }}>{pathError}</p>}
          <div className="actions">
            <button
              type="submit"
              className="btn small primary"
              disabled={savingPath}
            >
              <Save size={14} />
              {savingPath ? "Saving…" : "Save path"}
            </button>
            {repository.configured_local_path && (
              <button
                type="button"
                className="btn small"
                disabled={savingPath}
                onClick={() => void handleClearPath()}
              >
                <Trash2 size={13} />
                Clear override
              </button>
            )}
          </div>
        </form>
      </section>

      <section className="surface repo-panel">
        <span className="eyebrow">GITHUB REMOTE & SYNC</span>
        <h3>Remote intelligence</h3>
        <dl>
          <dt>Remote status</dt>
          <dd>
            <span className={`repo-pill tone-${remoteBadge.tone}`}>
              {remoteBadge.label}
            </span>
          </dd>
          <dt>Sync state</dt>
          <dd>
            <span className={`repo-pill tone-${syncBadge.tone}`}>
              {syncBadge.label}
            </span>
          </dd>
          <dt>Comparison ref</dt>
          <dd>{repository.sync.comparison_ref ?? "—"}</dd>
          <dt>Sync detail</dt>
          <dd>{repository.sync.detail}</dd>
          <dt>Remote URL</dt>
          <dd>
            <CopyPath value={repository.remote_url} />
          </dd>
          <dt>Default branch</dt>
          <dd>{repository.remote.default_branch ?? "Unknown"}</dd>
          <dt>Visibility</dt>
          <dd>
            {repository.remote.visibility ?? "Unknown"}
            {repository.remote.archived ? " · Archived" : ""}
          </dd>
          <dt>Last pushed</dt>
          <dd>{formatTimestamp(repository.remote.pushed_at)}</dd>
          <dt>Remote observed</dt>
          <dd>{formatTimestamp(repository.remote.observed_at)}</dd>
          {repository.remote.rate_limit?.remaining !== null &&
            repository.remote.rate_limit?.remaining !== undefined && (
              <>
                <dt>API rate limit</dt>
                <dd>
                  {repository.remote.rate_limit.remaining} /{" "}
                  {repository.remote.rate_limit.limit ?? "?"} remaining (
                  {repository.remote.rate_limit.authenticated
                    ? "authenticated"
                    : "anonymous"}
                  )
                </dd>
              </>
            )}
        </dl>

        {repository.diagnostics.length > 0 && (
          <div className="repo-path-form">
            <span className="eyebrow">DIAGNOSTICS</span>
            {repository.diagnostics.map((item, idx) => (
              <p key={idx} className="tiny">
                {item}
              </p>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
