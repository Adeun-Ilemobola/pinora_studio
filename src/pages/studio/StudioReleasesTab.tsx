import { Cloud, ExternalLink, RefreshCw, Tag } from "lucide-react";
import type { StudioReleaseSummary } from "@/services/studio";

export interface StudioReleasesTabProps {
  releases: StudioReleaseSummary;
  runningVersion: string;
  repoUrl: string;
  refreshing: boolean;
  onCheckRemote: () => void;
  onOpenGitHub: (url: string) => void;
}

export function StudioReleasesTab({
  releases,
  runningVersion,
  repoUrl,
  refreshing,
  onCheckRemote,
  onOpenGitHub,
}: StudioReleasesTabProps) {
  return (
    <div className="studio-stack">
      <section className="surface studio-panel">
        <header className="studio-panel-head">
          <div className="studio-card-title">
            <Cloud size={16} />
            <h2>Release &amp; version status</h2>
          </div>
          <span
            className={`repo-pill tone-${
              releases.remote_status === "available"
                ? "ok"
                : releases.remote_status === "not_checked"
                  ? "muted"
                  : "warn"
            }`}
          >
            {releases.remote_status.replace(/_/g, " ")}
          </span>
        </header>

        <p className="muted">{releases.note}</p>

        <div className="studio-callout">
          <div>
            <strong>Deliberate updates only.</strong> Pinora Studio distinguishes
            between published GitHub releases, Git tags, and local development
            builds (currently running <code className="mono">v{runningVersion}</code>).
            Git tags alone are never treated as published releases, and Studio
            does not run an automatic self-updater.
          </div>
        </div>

        <div className="studio-action-row">
          <button
            type="button"
            className="btn primary"
            disabled={refreshing}
            onClick={onCheckRemote}
          >
            <RefreshCw size={15} className={refreshing ? "spin" : ""} />
            <span>Check GitHub releases &amp; tags</span>
          </button>
          <button
            type="button"
            className="btn ghost"
            onClick={() => onOpenGitHub(`${repoUrl}/releases`)}
          >
            <ExternalLink size={15} />
            <span>Open GitHub Releases</span>
          </button>
        </div>
      </section>

      <section className="surface studio-panel">
        <header className="studio-panel-head">
          <h2>Published GitHub releases ({releases.releases.length})</h2>
        </header>
        {releases.releases.length === 0 ? (
          <p className="muted">
            {releases.remote_status === "not_checked"
              ? "Click \"Check GitHub releases & tags\" above to query remote release metadata on demand."
              : "No published GitHub releases were found for Pinora Studio."}
          </p>
        ) : (
          <ul className="studio-compact-list">
            {releases.releases.map(rel => (
              <li key={rel.id} className="studio-compact-row">
                <div>
                  <div className="studio-diag-title">
                    <strong>{rel.name || rel.tag_name}</strong>
                    <span className="mono muted">{rel.tag_name}</span>
                    {rel.prerelease && (
                      <span className="repo-pill tone-warn">prerelease</span>
                    )}
                    {rel.draft && <span className="repo-pill tone-muted">draft</span>}
                  </div>
                  {rel.published_at && (
                    <p className="muted">Published {rel.published_at}</p>
                  )}
                  {rel.body_excerpt && (
                    <p className="muted">{rel.body_excerpt}</p>
                  )}
                </div>
                <button
                  type="button"
                  className="btn ghost"
                  onClick={() => onOpenGitHub(rel.html_url)}
                >
                  <ExternalLink size={14} />
                  <span>View</span>
                </button>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="surface studio-panel">
        <header className="studio-panel-head">
          <div className="studio-card-title">
            <Tag size={16} />
            <h2>Git tags ({releases.tags.length})</h2>
          </div>
        </header>
        {releases.tags.length === 0 ? (
          <p className="muted">No Git tags recorded in this snapshot.</p>
        ) : (
          <ul className="studio-compact-list">
            {releases.tags.slice(0, 20).map(tag => (
              <li
                key={`${tag.source}-${tag.name}`}
                className="studio-compact-row"
              >
                <div>
                  <strong className="mono">{tag.name}</strong>
                  <p className="muted">
                    {tag.short_sha}
                    {tag.date ? ` · ${tag.date}` : ""}
                    {tag.message ? ` · ${tag.message}` : ""}
                  </p>
                </div>
                <span className="repo-pill tone-muted">{tag.source}</span>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}
