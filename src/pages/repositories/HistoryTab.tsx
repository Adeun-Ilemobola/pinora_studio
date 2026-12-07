import {
  ChevronLeft,
  ChevronRight,
  ExternalLink,
  GitCommitHorizontal,
  LoaderCircle,
} from "lucide-react";
import { useEffect, useState } from "react";
import { CopyPath, EmptyState, ErrorBox } from "@/components/common";
import {
  formatShortDate,
  repositoriesBridge,
  type CommitDetail,
  type CommitHistoryPage,
  type CommitSummary,
  type RepositorySnapshot,
} from "@/services/repositories";

export interface HistoryTabProps {
  repository: RepositorySnapshot;
  onOpenUrl: (url: string) => void;
}

export function HistoryTab({ repository, onOpenUrl }: HistoryTabProps) {
  const hasLocal = repository.local.status === "ready";
  const [source, setSource] = useState<"local" | "remote">(
    hasLocal ? "local" : "remote"
  );
  const [branch, setBranch] = useState<string>("");
  const [page, setPage] = useState(1);
  const [history, setHistory] = useState<CommitHistoryPage | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");

  const [selectedSha, setSelectedSha] = useState<string>("");
  const [detail, setDetail] = useState<CommitDetail | null>(null);
  const [detailLoading, setDetailLoading] = useState(false);
  const [detailError, setDetailError] = useState("");

  const branchOptions =
    source === "local"
      ? repository.local.local_branches.map(b => b.name)
      : repository.remote.branches.map(b => b.name);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError("");
    void repositoriesBridge
      .history({
        repoId: repository.id,
        source,
        branch: branch || undefined,
        page,
        perPage: 15,
      })
      .then(result => {
        if (!cancelled) {
          setHistory(result);
        }
      })
      .catch(err => {
        if (!cancelled) {
          setError(String(err));
          setHistory(null);
        }
      })
      .finally(() => {
        if (!cancelled) {
          setLoading(false);
        }
      });

    return () => {
      cancelled = true;
    };
  }, [repository.id, source, branch, page]);

  const handleSelectCommit = async (commit: CommitSummary) => {
    if (selectedSha === commit.sha) {
      setSelectedSha("");
      setDetail(null);
      return;
    }
    setSelectedSha(commit.sha);
    setDetail(null);
    setDetailError("");
    setDetailLoading(true);
    try {
      const loaded = await repositoriesBridge.commitDetail({
        repoId: repository.id,
        source,
        sha: commit.sha,
        remotePresent: Boolean(commit.remote_present),
      });
      setDetail(loaded);
    } catch (err) {
      setDetailError(String(err));
    } finally {
      setDetailLoading(false);
    }
  };

  return (
    <section>
      <div className="repo-toolbar">
        <div className="repo-toolbar-left">
          <div className="segmented" role="group" aria-label="History source">
            <button
              type="button"
              disabled={!hasLocal}
              className={source === "local" ? "selected" : ""}
              onClick={() => {
                setSource("local");
                setBranch("");
                setPage(1);
                setSelectedSha("");
                setDetail(null);
              }}
            >
              Local Git
            </button>
            <button
              type="button"
              className={source === "remote" ? "selected" : ""}
              onClick={() => {
                setSource("remote");
                setBranch("");
                setPage(1);
                setSelectedSha("");
                setDetail(null);
              }}
            >
              GitHub Remote
            </button>
          </div>

          <select
            aria-label="Filter history branch"
            value={branch}
            onChange={event => {
              setBranch(event.target.value);
              setPage(1);
              setSelectedSha("");
              setDetail(null);
            }}
          >
            <option value="">
              {source === "local"
                ? `Current HEAD (${repository.local.active_branch ?? "detached"})`
                : `Default branch (${repository.remote.default_branch ?? "main"})`}
            </option>
            {branchOptions.map(name => (
              <option key={name} value={name}>
                {name}
              </option>
            ))}
          </select>
        </div>

        <span className="tiny muted">
          Page {page} · select a commit to inspect changed files
        </span>
      </div>

      {error && <ErrorBox>{error}</ErrorBox>}

      {loading ? (
        <p className="inline muted">
          <LoaderCircle size={15} className="spin" />
          Loading commit history…
        </p>
      ) : !history || history.items.length === 0 ? (
        <EmptyState
          className="surface"
          icon={<GitCommitHorizontal size={28} />}
          title="No commits available"
          description={
            history?.notice ??
            "Switch source or branch, or refresh repository metadata."
          }
        />
      ) : (
        <>
          <div className="repo-list-table">
            {history.items.map(commit => (
              <div key={commit.sha}>
                <button
                  type="button"
                  className={`repo-row commit-row ${selectedSha === commit.sha ? "selected" : ""}`}
                  onClick={() => void handleSelectCommit(commit)}
                >
                  <div className="repo-row-main">
                    <strong>{commit.subject}</strong>
                    <p>
                      {commit.author} · {formatShortDate(commit.date)}
                      {commit.files_changed !== null
                        ? ` · ${commit.files_changed} file${commit.files_changed === 1 ? "" : "s"} (+${commit.insertions ?? 0}/-${commit.deletions ?? 0})`
                        : ""}
                    </p>
                  </div>

                  <div className="repo-row-meta">
                    {commit.refs.slice(0, 2).map(refLabel => (
                      <span key={refLabel} className="repo-pill tone-accent">
                        {refLabel}
                      </span>
                    ))}
                    {commit.remote_present === false && (
                      <span className="repo-pill tone-warn">Local only</span>
                    )}
                    {commit.remote_present === true && (
                      <span className="repo-pill tone-ok">On remote</span>
                    )}
                    <span className="commit-sha">{commit.short_sha}</span>
                  </div>
                </button>

                {selectedSha === commit.sha && (
                  <div className="commit-detail-card">
                    {detailLoading ? (
                      <p className="inline muted">
                        <LoaderCircle size={14} className="spin" />
                        Loading commit details…
                      </p>
                    ) : detailError ? (
                      <ErrorBox>{detailError}</ErrorBox>
                    ) : detail ? (
                      <>
                        <div className="between">
                          <div>
                            <span className="eyebrow">COMMIT DETAIL</span>
                            <h3>{detail.subject}</h3>
                          </div>
                          {detail.html_url && (
                            <button
                              type="button"
                              className="btn small"
                              onClick={() => onOpenUrl(detail.html_url!)}
                            >
                              Open on GitHub
                              <ExternalLink size={13} />
                            </button>
                          )}
                        </div>

                        <CopyPath value={detail.sha} />
                        {detail.body && (
                          <p style={{ marginTop: 8, whiteSpace: "pre-wrap" }}>
                            {detail.body}
                          </p>
                        )}
                        <p className="tiny muted" style={{ marginTop: 8 }}>
                          Parents:{" "}
                          {detail.parents.length > 0
                            ? detail.parents
                                .map(p => p.slice(0, 7))
                                .join(", ")
                            : "Root commit"}{" "}
                          · {detail.files_changed} changed file
                          {detail.files_changed === 1 ? "" : "s"} (+
                          {detail.insertions} / -{detail.deletions})
                        </p>

                        {detail.files.length > 0 && (
                          <div className="commit-files">
                            {detail.files.map(file => (
                              <div
                                className="commit-file-row"
                                key={`${file.status}:${file.path}`}
                              >
                                <code>
                                  {file.previous_path
                                    ? `${file.previous_path} → ${file.path}`
                                    : file.path}
                                </code>
                                <span className="tiny muted">
                                  {file.status}
                                  {file.additions !== null
                                    ? ` +${file.additions}/-${file.deletions ?? 0}`
                                    : ""}
                                </span>
                              </div>
                            ))}
                          </div>
                        )}
                        {detail.files_truncated && (
                          <p className="tiny muted" style={{ marginTop: 6 }}>
                            Showing first 200 changed files.
                          </p>
                        )}
                      </>
                    ) : null}
                  </div>
                )}
              </div>
            ))}
          </div>

          <div className="repo-pagination">
            <button
              type="button"
              className="btn small"
              disabled={page <= 1}
              onClick={() => setPage(p => Math.max(1, p - 1))}
            >
              <ChevronLeft size={14} />
              Previous
            </button>
            <span className="tiny muted">Page {page}</span>
            <button
              type="button"
              className="btn small"
              disabled={!history.has_more}
              onClick={() => setPage(p => p + 1)}
            >
              Next
              <ChevronRight size={14} />
            </button>
          </div>
        </>
      )}
    </section>
  );
}
