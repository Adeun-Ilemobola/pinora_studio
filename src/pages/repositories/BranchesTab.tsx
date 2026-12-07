import { ExternalLink, GitBranch, Search } from "lucide-react";
import { useMemo, useState } from "react";
import { EmptyState } from "@/components/common";
import {
  formatShortDate,
  type BranchInfo,
  type RepositorySnapshot,
} from "@/services/repositories";

export interface BranchesTabProps {
  repository: RepositorySnapshot;
  onOpenUrl: (url: string) => void;
}

type BranchScopeFilter = "all" | "local" | "remote_tracking" | "remote_github";

export function BranchesTab({ repository, onOpenUrl }: BranchesTabProps) {
  const [query, setQuery] = useState("");
  const [scope, setScope] = useState<BranchScopeFilter>("all");

  const normalized = query.trim().toLowerCase();

  const sections = useMemo(() => {
    const match = (branch: BranchInfo) =>
      `${branch.name} ${branch.sha} ${branch.upstream ?? ""} ${branch.last_commit_subject ?? ""}`
        .toLowerCase()
        .includes(normalized);

    return [
      {
        id: "local" as const,
        title: "Local branches",
        subtitle: "Branches present in the local Git checkout (read-only).",
        items: repository.local.local_branches.filter(match),
      },
      {
        id: "remote_github" as const,
        title: "GitHub remote branches",
        subtitle: "Freshly observed remote branches returned by the GitHub API.",
        items: repository.remote.branches.filter(match),
      },
      {
        id: "remote_tracking" as const,
        title: "Locally cached remote-tracking branches",
        subtitle:
          "Refs stored under refs/remotes/ from the last local fetch (may be older than GitHub).",
        items: repository.local.remote_tracking_branches.filter(match),
      },
    ].filter(section => scope === "all" || section.id === scope);
  }, [repository, normalized, scope]);

  const totalMatches = sections.reduce((sum, s) => sum + s.items.length, 0);

  return (
    <section>
      <div className="repo-toolbar">
        <div className="repo-toolbar-left">
          <div className="search-field" style={{ minWidth: 240 }}>
            <Search size={15} />
            <input
              aria-label="Search branches"
              placeholder="Filter branches or commit SHA…"
              value={query}
              onChange={event => setQuery(event.target.value)}
            />
          </div>
          <select
            aria-label="Filter branch source"
            value={scope}
            onChange={event =>
              setScope(event.target.value as BranchScopeFilter)
            }
          >
            <option value="all">All branch sources</option>
            <option value="local">Local branches</option>
            <option value="remote_github">GitHub remote branches</option>
            <option value="remote_tracking">Cached remote-tracking</option>
          </select>
        </div>
        <span className="tiny muted">
          Read-only view · branch switching is disabled
        </span>
      </div>

      {totalMatches === 0 ? (
        <EmptyState
          className="surface"
          icon={<GitBranch size={26} />}
          title="No matching branches"
          description="Try another filter or refresh local and remote repository metadata."
        />
      ) : (
        sections.map(
          section =>
            section.items.length > 0 && (
              <div key={section.id} style={{ marginBottom: 22 }}>
                <div className="section-heading">
                  <div>
                    <h2>{section.title}</h2>
                    <p className="tiny muted">{section.subtitle}</p>
                  </div>
                  <span className="count">{section.items.length}</span>
                </div>

                <div className="repo-list-table">
                  {section.items.map(branch => (
                    <div
                      className="repo-row"
                      key={`${section.id}:${branch.name}`}
                    >
                      <div className="repo-row-main">
                        <strong>{branch.name}</strong>
                        <p>
                          {branch.last_commit_subject
                            ? `${branch.last_commit_subject} · ${formatShortDate(branch.last_commit_date)}`
                            : branch.upstream
                              ? `Tracks ${branch.upstream}`
                              : "Remote branch tip"}
                        </p>
                      </div>

                      <div className="repo-row-meta">
                        {branch.is_current && (
                          <span className="repo-pill tone-accent">
                            Current local
                          </span>
                        )}
                        {branch.is_default && (
                          <span className="repo-pill tone-ok">
                            GitHub default
                          </span>
                        )}
                        {branch.upstream && (
                          <span className="repo-pill">
                            {branch.upstream}
                            {branch.ahead || branch.behind
                              ? ` (+${branch.ahead ?? 0}/-${branch.behind ?? 0})`
                              : ""}
                          </span>
                        )}
                        {branch.track_status === "missing_upstream" && (
                          <span className="repo-pill">No upstream</span>
                        )}
                        <span className="commit-sha" title={branch.sha}>
                          {branch.short_sha}
                        </span>
                        {branch.html_url && (
                          <button
                            type="button"
                            className="icon-btn"
                            aria-label={`Open branch ${branch.name} on GitHub`}
                            title="Open branch on GitHub"
                            onClick={() => onOpenUrl(branch.html_url!)}
                          >
                            <ExternalLink size={14} />
                          </button>
                        )}
                      </div>
                    </div>
                  ))}
                </div>
              </div>
            )
        )
      )}
    </section>
  );
}
