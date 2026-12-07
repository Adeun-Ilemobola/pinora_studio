import {
  ExternalLink,
  LoaderCircle,
  RefreshCw,
  Tag,
} from "lucide-react";
import { EmptyState, ErrorBox } from "@/components/common";
import {
  formatShortDate,
  formatTimestamp,
  type ReleasesPage,
} from "@/services/repositories";

export interface ReleasesTabProps {
  data: ReleasesPage | null;
  loading: boolean;
  onRefresh: () => void;
  onOpenUrl: (url: string) => void;
}

export function ReleasesTab({
  data,
  loading,
  onRefresh,
  onOpenUrl,
}: ReleasesTabProps) {
  return (
    <section>
      <div className="repo-toolbar">
        <div className="repo-toolbar-left">
          <span className="tiny muted">
            Distinguishes source manifest versions, Git tags, and published
            GitHub releases
            {data?.observed_at
              ? ` · updated ${formatTimestamp(data.observed_at)}`
              : ""}
          </span>
        </div>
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

      {data?.manifest_version && (
        <div className="surface repo-panel" style={{ marginBottom: 14 }}>
          <span className="eyebrow">SOURCE MANIFEST VERSION</span>
          <div className="between" style={{ marginTop: 6 }}>
            <strong>{data.manifest_version}</strong>
            <span className="tiny muted">
              Read from local {data.manifest_source}
            </span>
          </div>
        </div>
      )}

      {loading && !data ? (
        <p className="inline muted">
          <LoaderCircle size={15} className="spin" />
          Loading releases and tags…
        </p>
      ) : (
        <>
          <div className="section-heading">
            <h2>GitHub releases</h2>
            <span className="count">{data?.releases.length ?? 0}</span>
          </div>

          {!data || data.releases.length === 0 ? (
            <EmptyState
              className="surface"
              icon={<Tag size={26} />}
              title="No published GitHub releases"
              description="Source manifest versions and Git tags are listed separately below."
            />
          ) : (
            <div className="repo-list-table">
              {data.releases.map(release => (
                <div className="repo-row" key={release.id}>
                  <div className="repo-row-main">
                    <strong>{release.name}</strong>
                    <p>
                      Tag {release.tag_name} ·{" "}
                      {formatShortDate(release.published_at)}
                    </p>
                    {release.body_excerpt && <p>{release.body_excerpt}</p>}
                  </div>
                  <div className="repo-row-meta">
                    {release.draft && (
                      <span className="repo-pill">Draft</span>
                    )}
                    {release.prerelease ? (
                      <span className="repo-pill tone-warn">Pre-release</span>
                    ) : (
                      <span className="repo-pill tone-ok">Release</span>
                    )}
                    {release.html_url && (
                      <button
                        type="button"
                        className="btn small"
                        onClick={() => onOpenUrl(release.html_url)}
                      >
                        GitHub
                        <ExternalLink size={12} />
                      </button>
                    )}
                  </div>
                </div>
              ))}
            </div>
          )}

          <div className="repo-detail-grid" style={{ marginTop: 18 }}>
            <section className="surface repo-panel">
              <div className="between">
                <h3>Remote Git tags</h3>
                <span className="count">{data?.remote_tags.length ?? 0}</span>
              </div>
              {!data || data.remote_tags.length === 0 ? (
                <p className="tiny muted">No remote tags reported by GitHub.</p>
              ) : (
                <div className="repo-list-table">
                  {data.remote_tags.map(tag => (
                    <div className="repo-row" key={`remote:${tag.name}`}>
                      <strong>{tag.name}</strong>
                      <span className="commit-sha">{tag.short_sha}</span>
                    </div>
                  ))}
                </div>
              )}
            </section>

            <section className="surface repo-panel">
              <div className="between">
                <h3>Local Git tags</h3>
                <span className="count">{data?.local_tags.length ?? 0}</span>
              </div>
              {!data || data.local_tags.length === 0 ? (
                <p className="tiny muted">No local Git tags detected.</p>
              ) : (
                <div className="repo-list-table">
                  {data.local_tags.map(tag => (
                    <div className="repo-row" key={`local:${tag.name}`}>
                      <div>
                        <strong>{tag.name}</strong>
                        {tag.date && (
                          <p className="tiny muted">
                            {formatShortDate(tag.date)}
                          </p>
                        )}
                      </div>
                      <span className="commit-sha">{tag.short_sha}</span>
                    </div>
                  ))}
                </div>
              )}
            </section>
          </div>
        </>
      )}
    </section>
  );
}
