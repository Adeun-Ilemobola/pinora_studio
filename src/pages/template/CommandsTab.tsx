import { Copy, Search, Terminal } from "lucide-react";
import { useMemo, useState } from "react";
import { EmptyState } from "@/components/common";
import { bridge } from "@/services/bridge";
import type { TemplateWorkspaceSnapshot } from "@/services/template";

export interface CommandsTabProps {
  snapshot: TemplateWorkspaceSnapshot;
  onCopied: (text: string) => void;
}

const COMMAND_FILTERS = [
  "all",
  "build",
  "check",
  "test",
  "run",
  "hardware",
  "doctor",
  "clean",
] as const;

export function CommandsTab({ snapshot, onCopied }: CommandsTabProps) {
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState<string>("all");

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return snapshot.commands.filter(cmd => {
      if (category !== "all" && cmd.category !== category) {
        return false;
      }
      if (!q) {
        return true;
      }
      const haystack = [
        cmd.name,
        cmd.invocation,
        cmd.description ?? "",
        cmd.ui_variant ?? "",
        cmd.source,
      ]
        .join(" ")
        .toLowerCase();
      return haystack.includes(q);
    });
  }, [snapshot.commands, query, category]);

  const copyCommand = async (invocation: string) => {
    try {
      await bridge.copy(invocation);
      onCopied(`Copied command: ${invocation}`);
    } catch {
      onCopied("Unable to copy command to clipboard.");
    }
  };

  if (snapshot.commands.length === 0) {
    return (
      <EmptyState
        icon={<Terminal size={24} />}
        title="No development commands discovered"
        description="No `justfile` recipes, `package.json` scripts, or Cargo manifest commands were detected in this workspace."
      />
    );
  }

  return (
    <section>
      <div className="repo-toolbar">
        <div className="repo-toolbar-left">
          <div className="search-field" style={{ maxWidth: 280 }}>
            <Search size={15} />
            <input
              aria-label="Filter development commands"
              placeholder="Filter recipes & scripts…"
              value={query}
              onChange={event => setQuery(event.target.value)}
            />
          </div>
          {COMMAND_FILTERS.map(cat => {
            const count =
              cat === "all"
                ? snapshot.commands.length
                : snapshot.commands.filter(c => c.category === cat).length;
            if (cat !== "all" && count === 0) {
              return null;
            }
            return (
              <button
                key={cat}
                type="button"
                className={`btn small ${category === cat ? "primary" : ""}`}
                onClick={() => setCategory(cat)}
              >
                {cat} ({count})
              </button>
            );
          })}
        </div>
        <span className="tiny muted">
          Inspect & copy only · Studio never runs arbitrary shell commands or
          flashes hardware automatically
        </span>
      </div>

      <div className="repo-list-table">
        {filtered.map(cmd => (
          <div key={cmd.id} className="repo-row">
            <div className="repo-row-main">
              <strong>{cmd.name}</strong>
              <code className="template-cmd-code">{cmd.invocation}</code>
              {cmd.description && <p>{cmd.description}</p>}
              <p className="tiny muted">
                Working dir: <code>{cmd.working_dir}</code>
                {cmd.prerequisites.length > 0 &&
                  ` · Requires: ${cmd.prerequisites.join(", ")}`}
              </p>
              {cmd.limitation && (
                <p className="tiny" style={{ color: "var(--warning)" }}>
                  {cmd.limitation}
                </p>
              )}
            </div>
            <div className="repo-row-meta">
              {cmd.writes_hardware && (
                <span className="repo-pill tone-warn">Hardware write</span>
              )}
              {cmd.ui_variant && (
                <span className="repo-pill tone-accent">{cmd.ui_variant}</span>
              )}
              <span className="repo-pill">{cmd.source}</span>
              <button
                type="button"
                className="btn small"
                onClick={() => void copyCommand(cmd.invocation)}
              >
                <Copy size={13} />
                Copy
              </button>
            </div>
          </div>
        ))}
      </div>
    </section>
  );
}
