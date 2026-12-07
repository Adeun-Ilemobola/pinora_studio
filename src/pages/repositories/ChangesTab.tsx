import { CheckCircle2, FileDiff, Search } from "lucide-react";
import { useMemo, useState } from "react";
import { EmptyState } from "@/components/common";
import type { RepositorySnapshot } from "@/services/repositories";

export interface ChangesTabProps {
  repository: RepositorySnapshot;
}

type ChangeFilter =
  | "all"
  | "staged"
  | "unstaged"
  | "untracked"
  | "renamed"
  | "deleted"
  | "conflicted";

export function ChangesTab({ repository }: ChangesTabProps) {
  const [filter, setFilter] = useState<ChangeFilter>("all");
  const [query, setQuery] = useState("");
  const wt = repository.local.working_tree;

  const filteredFiles = useMemo(() => {
    const q = query.trim().toLowerCase();
    return wt.files.filter(file => {
      const matchesCategory = filter === "all" || file.category === filter;
      const matchesQuery =
        !q ||
        `${file.path} ${file.original_path ?? ""}`.toLowerCase().includes(q);
      return matchesCategory && matchesQuery;
    });
  }, [wt.files, filter, query]);

  if (repository.local.status !== "ready") {
    return (
      <EmptyState
        className="surface"
        icon={<FileDiff size={28} />}
        title="Local checkout unavailable"
        description="Configure a valid local repository path in Overview to inspect working-tree changes."
      />
    );
  }

  if (wt.clean) {
    return (
      <EmptyState
        className="surface"
        icon={<CheckCircle2 size={28} />}
        title="Clean working tree"
        description="No staged, unstaged, untracked, renamed, deleted, or conflicted files were detected."
      />
    );
  }

  return (
    <section>
      <div className="changes-summary-strip">
        <span className="repo-pill tone-warn">{wt.total} total</span>
        {wt.staged > 0 && (
          <span className="repo-pill tone-accent">{wt.staged} staged</span>
        )}
        {wt.unstaged > 0 && (
          <span className="repo-pill tone-warn">{wt.unstaged} unstaged</span>
        )}
        {wt.untracked > 0 && (
          <span className="repo-pill">{wt.untracked} untracked</span>
        )}
        {wt.renamed > 0 && (
          <span className="repo-pill tone-accent">{wt.renamed} renamed</span>
        )}
        {wt.deleted > 0 && (
          <span className="repo-pill tone-error">{wt.deleted} deleted</span>
        )}
        {wt.conflicted > 0 && (
          <span className="repo-pill tone-error">
            {wt.conflicted} conflicted
          </span>
        )}
      </div>

      <div className="repo-toolbar">
        <div className="repo-toolbar-left">
          <div className="search-field" style={{ minWidth: 240 }}>
            <Search size={15} />
            <input
              aria-label="Filter changed files"
              placeholder="Filter file paths…"
              value={query}
              onChange={event => setQuery(event.target.value)}
            />
          </div>
          <select
            aria-label="Filter change category"
            value={filter}
            onChange={event => setFilter(event.target.value as ChangeFilter)}
          >
            <option value="all">All changes</option>
            <option value="staged">Staged</option>
            <option value="unstaged">Unstaged</option>
            <option value="untracked">Untracked</option>
            <option value="renamed">Renamed</option>
            <option value="deleted">Deleted</option>
            <option value="conflicted">Conflicted</option>
          </select>
        </div>
        <span className="tiny muted">
          Read-only status (--no-optional-locks)
          {wt.truncated ? " · showing first 300 entries" : ""}
        </span>
      </div>

      <div className="repo-list-table">
        {filteredFiles.map(file => (
          <div
            className="repo-row"
            key={`${file.category}:${file.path}:${file.original_path ?? ""}`}
          >
            <div className="repo-row-main">
              <code>
                {file.original_path
                  ? `${file.original_path} → ${file.path}`
                  : file.path}
              </code>
            </div>
            <div className="repo-row-meta">
              <span
                className={`repo-pill tone-${
                  file.category === "conflicted" || file.category === "deleted"
                    ? "error"
                    : file.category === "staged" || file.category === "renamed"
                      ? "accent"
                      : file.category === "unstaged"
                        ? "warn"
                        : "muted"
                }`}
              >
                {file.category}
              </span>
              <span className="commit-sha">
                {file.index_status}
                {file.worktree_status}
              </span>
            </div>
          </div>
        ))}
      </div>
    </section>
  );
}
