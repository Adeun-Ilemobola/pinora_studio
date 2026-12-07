import {
  ExternalLink,
  LoaderCircle,
  PlayCircle,
  RefreshCw,
} from "lucide-react";
import { EmptyState, ErrorBox } from "@/components/common";
import {
  formatTimestamp,
  type ActionsPage,
  type WorkflowRunInfo,
} from "@/services/repositories";

export interface ActionsTabProps {
  data: ActionsPage | null;
  loading: boolean;
  onRefresh: () => void;
  onOpenUrl: (url: string) => void;
}

function workflowTone(run: WorkflowRunInfo): string {
  if (run.status !== "completed") {
    return "accent";
  }
  if (run.conclusion === "success") {
    return "ok";
  }
  if (run.conclusion === "cancelled" || run.conclusion === "skipped") {
    return "warn";
  }
  return "error";
}

function workflowLabel(run: WorkflowRunInfo): string {
  if (run.status === "completed") {
    return run.conclusion ?? "completed";
  }
  return run.status.replace(/_/g, " ");
}

export function ActionsTab({
  data,
  loading,
  onRefresh,
  onOpenUrl,
}: ActionsTabProps) {
  return (
    <section>
      <div className="repo-toolbar">
        <div className="repo-toolbar-left">
          <span className="tiny muted">
            Read-only GitHub Actions history
            {data?.observed_at
              ? ` · updated ${formatTimestamp(data.observed_at)}`
              : ""}
            {data?.stale ? " · stale cache" : ""}
          </span>
        </div>
        <button
          type="button"
          className="btn small"
          disabled={loading}
          onClick={onRefresh}
        >
          <RefreshCw size={13} className={loading ? "spin" : ""} />
          Refresh runs
        </button>
      </div>

      {data?.error && <ErrorBox>{data.error}</ErrorBox>}

      {loading && !data ? (
        <p className="inline muted">
          <LoaderCircle size={15} className="spin" />
          Loading GitHub Actions workflow runs…
        </p>
      ) : !data || data.items.length === 0 ? (
        <EmptyState
          className="surface"
          icon={<PlayCircle size={28} />}
          title="No workflow runs found"
          description="This repository has no recorded GitHub Actions workflow runs yet."
        />
      ) : (
        <div className="repo-list-table">
          {data.items.map(run => (
            <div className="repo-row" key={run.id}>
              <div className="repo-row-main">
                <strong>{run.display_title}</strong>
                <p>
                  {run.name} · {run.branch ?? "unknown branch"} ·{" "}
                  {run.event} · {formatTimestamp(run.updated_at)}
                </p>
              </div>
              <div className="repo-row-meta">
                <span className={`repo-pill tone-${workflowTone(run)}`}>
                  {workflowLabel(run)}
                </span>
                <span className="commit-sha" title={run.head_sha}>
                  {run.short_sha}
                </span>
                {run.html_url && (
                  <button
                    type="button"
                    className="btn small"
                    onClick={() => onOpenUrl(run.html_url)}
                  >
                    Open run
                    <ExternalLink size={12} />
                  </button>
                )}
              </div>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}
