import {
  CircleDot,
  ExternalLink,
  GitPullRequest,
  LoaderCircle,
  RefreshCw,
} from "lucide-react";
import { EmptyState, ErrorBox } from "@/components/common";
import {
  formatShortDate,
  formatTimestamp,
  type CollaborationItem,
  type CollaborationPage,
} from "@/services/repositories";

export interface CollaborationTabProps {
  data: CollaborationPage | null;
  loading: boolean;
  onRefresh: () => void;
  onOpenUrl: (url: string) => void;
}

function CollaborationList({
  items,
  emptyTitle,
  emptyIcon,
  onOpenUrl,
}: {
  items: CollaborationItem[];
  emptyTitle: string;
  emptyIcon: React.ReactNode;
  onOpenUrl: (url: string) => void;
}) {
  if (items.length === 0) {
    return (
      <EmptyState
        className="surface"
        icon={emptyIcon}
        title={emptyTitle}
        description="Read-only GitHub view."
      />
    );
  }

  return (
    <div className="repo-list-table">
      {items.map(item => (
        <div className="repo-row" key={`${item.kind}:${item.number}`}>
          <div className="repo-row-main">
            <strong>
              #{item.number} {item.title}
            </strong>
            <p>
              Opened by {item.author} · updated {formatShortDate(item.updated_at)}{" "}
              · {item.comments} comment{item.comments === 1 ? "" : "s"}
            </p>
          </div>
          <div className="repo-row-meta">
            {item.draft && <span className="repo-pill">Draft</span>}
            {item.labels.slice(0, 3).map(label => (
              <span key={label} className="repo-pill">
                {label}
              </span>
            ))}
            <button
              type="button"
              className="btn small"
              onClick={() => onOpenUrl(item.html_url)}
            >
              GitHub
              <ExternalLink size={12} />
            </button>
          </div>
        </div>
      ))}
    </div>
  );
}

export function CollaborationTab({
  data,
  loading,
  onRefresh,
  onOpenUrl,
}: CollaborationTabProps) {
  return (
    <section>
      <div className="repo-toolbar">
        <span className="tiny muted">
          Read-only open issues and pull requests
          {data?.observed_at
            ? ` · updated ${formatTimestamp(data.observed_at)}`
            : ""}
          {data?.stale ? " · stale cache" : ""}
        </span>
        <button
          type="button"
          className="btn small"
          disabled={loading}
          onClick={onRefresh}
        >
          <RefreshCw size={13} className={loading ? "spin" : ""} />
          Refresh
        </button>
      </div>

      {data?.error && <ErrorBox>{data.error}</ErrorBox>}

      {loading && !data ? (
        <p className="inline muted">
          <LoaderCircle size={15} className="spin" />
          Loading issues and pull requests…
        </p>
      ) : (
        <div className="repo-detail-grid">
          <div>
            <div className="section-heading">
              <h2>Pull requests</h2>
              <span className="count">{data?.pull_requests.length ?? 0}</span>
            </div>
            <CollaborationList
              items={data?.pull_requests ?? []}
              emptyTitle="No open pull requests"
              emptyIcon={<GitPullRequest size={24} />}
              onOpenUrl={onOpenUrl}
            />
          </div>

          <div>
            <div className="section-heading">
              <h2>Open issues</h2>
              <span className="count">{data?.issues.length ?? 0}</span>
            </div>
            <CollaborationList
              items={data?.issues ?? []}
              emptyTitle="No open issues"
              emptyIcon={<CircleDot size={24} />}
              onOpenUrl={onOpenUrl}
            />
          </div>
        </div>
      )}
    </section>
  );
}
