import { Search, Terminal } from "lucide-react";
import { useMemo, useState } from "react";
import { EmptyState } from "@/components/common";
import type { CliCommandInfo } from "@/services/cli";
import { CommandDetail } from "./CommandDetail";

export interface CommandCatalogProps {
  commands: CliCommandInfo[];
  onCopied: (message: string) => void;
}

const CATEGORIES = [
  "all",
  "project",
  "workflow",
  "inspection",
  "configuration",
  "sources",
  "modules",
  "hardware",
  "legacy",
] as const;

export function CommandCatalog({ commands, onCopied }: CommandCatalogProps) {
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState<string>("all");
  const [selectedId, setSelectedId] = useState("");

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return commands.filter(cmd => {
      if (category !== "all" && cmd.category !== category) {
        return false;
      }
      if (!q) {
        return true;
      }
      const haystack = [
        cmd.name,
        cmd.summary,
        cmd.invocation,
        cmd.category,
        ...cmd.flags,
        ...cmd.subcommands,
      ]
        .join(" ")
        .toLowerCase();
      return haystack.includes(q);
    });
  }, [commands, query, category]);

  const active =
    filtered.find(c => c.id === selectedId) ?? filtered[0] ?? null;

  if (commands.length === 0) {
    return (
      <EmptyState
        icon={<Terminal size={24} />}
        title="No CLI commands discovered"
        description="Configure either a Pinora CLI executable or local pinora_cli checkout to inspect supported commands."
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
              aria-label="Filter CLI commands"
              placeholder="Search commands & flags…"
              value={query}
              onChange={event => setQuery(event.target.value)}
            />
          </div>
          {CATEGORIES.map(cat => {
            const count =
              cat === "all"
                ? commands.length
                : commands.filter(c => c.category === cat).length;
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
          Inspect & copy only · Studio never executes arbitrary CLI commands
          automatically
        </span>
      </div>

      <div className="cli-cmd-split">
        <div className="repo-list-table" style={{ marginTop: 0 }}>
          {filtered.map(cmd => (
            <button
              key={cmd.id}
              type="button"
              className={`repo-row cli-cmd-item ${active?.id === cmd.id ? "selected" : ""}`}
              onClick={() => setSelectedId(cmd.id)}
            >
              <div className="repo-row-main">
                <strong>pinora {cmd.name}</strong>
                <p>{cmd.summary}</p>
              </div>
              <div className="repo-row-meta">
                <span
                  className={`repo-pill tone-${cmd.available_in_installed ? "ok" : "error"}`}
                >
                  {cmd.available_in_installed ? "Installed" : "Not installed"}
                </span>
                {cmd.available_in_source && (
                  <span className="repo-pill tone-accent">Source</span>
                )}
              </div>
            </button>
          ))}
        </div>

        {active && <CommandDetail command={active} onCopied={onCopied} />}
      </div>
    </section>
  );
}
