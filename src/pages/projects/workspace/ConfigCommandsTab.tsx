import {
  Check,
  Code2,
  Copy,
  FileCog,
  FolderOpen,
  Play,
  Search,
  ShieldAlert,
  Terminal,
} from "lucide-react";
import { useMemo, useState } from "react";
import { EmptyState, StatusBadge } from "@/components/common";
import { bridge } from "@/services/bridge";
import type {
  ProjectCommandInfo,
  ProjectDetailSnapshot,
} from "@/services/projects";

export interface ConfigCommandsTabProps {
  detail: ProjectDetailSnapshot | null;
  loading: boolean;
  busy: boolean;
  ready: boolean;
  onOpenSubpath: (relativePath: string, editor?: boolean) => void;
  onStartWorkflow: (action: string, target?: string) => void;
}

export function ConfigCommandsTab({
  detail,
  loading,
  busy,
  ready,
  onOpenSubpath,
  onStartWorkflow,
}: ConfigCommandsTabProps) {
  const [cmdSearch, setCmdSearch] = useState("");
  const [copiedId, setCopiedId] = useState("");

  const commands = detail?.commands ?? [];
  const filteredCommands = useMemo(() => {
    const q = cmdSearch.trim().toLowerCase();
    if (!q) {
      return commands;
    }
    return commands.filter(c =>
      `${c.name} ${c.command} ${c.category} ${c.component ?? ""} ${c.source_file}`
        .toLowerCase()
        .includes(q)
    );
  }, [commands, cmdSearch]);

  const copyCommand = async (cmd: ProjectCommandInfo) => {
    try {
      await bridge.copy(cmd.command);
      setCopiedId(cmd.id);
      window.setTimeout(() => setCopiedId(""), 1400);
    } catch {
      // Clipboard error ignored non-fatally.
    }
  };

  const canRunCliCommand = (cmd: ProjectCommandInfo): boolean => {
    if (!cmd.runnable_via_cli || !cmd.cli_action || cmd.writes_hardware || busy || !ready) {
      return false;
    }
    const gate = detail?.operations.find(
      op => op.action === cmd.cli_action && (op.target ?? null) === (cmd.cli_target ?? null)
    );
    return gate?.status === "available";
  };

  if (loading && !detail) {
    return (
      <section className="surface">
        <p className="muted">Inspecting project configuration and commands…</p>
      </section>
    );
  }

  return (
    <div className="project-config-layout">
      <section className="surface">
        <div className="section-heading">
          <div>
            <span className="eyebrow">PROJECT CONFIGURATION</span>
            <h2>Manifests & workspace files</h2>
          </div>
          <span className="muted tiny">Read-only inspection · secrets excluded</span>
        </div>

        {detail?.pinora_toml && (
          <div className="toml-summary-card">
            <div className="between">
              <div>
                <strong>pinora.toml</strong>
                <span className="muted tiny">
                  {" "}
                  · schema v{detail.pinora_toml.schema_version ?? "?"} ·{" "}
                  {detail.pinora_toml.project_name ?? "unnamed"}{" "}
                  {detail.pinora_toml.project_version ?? ""}
                </span>
              </div>
              <button
                type="button"
                className="btn small"
                onClick={() => onOpenSubpath("pinora.toml", true)}
              >
                <Code2 size={13} />
                Open in VS Code
              </button>
            </div>
            {Object.keys(detail.pinora_toml.declared_paths).length > 0 && (
              <div className="chip-list">
                {Object.entries(detail.pinora_toml.declared_paths).map(([k, v]) => (
                  <code key={k} className="dep-chip">
                    {k} = {v}
                  </code>
                ))}
              </div>
            )}
          </div>
        )}

        {(detail?.config_files.length ?? 0) > 0 ? (
          <div className="config-file-list">
            {detail!.config_files.map(file => (
              <div key={file.id} className="config-file-row">
                <div>
                  <div className="inline">
                    <FileCog size={15} />
                    <strong>{file.name}</strong>
                    <StatusBadge value={file.status === "valid" ? "ready" : "invalid"} />
                  </div>
                  <p className="muted tiny">{file.summary}</p>
                  {file.error && <p className="tiny warn-text">{file.error}</p>}
                </div>
                {file.openable && (
                  <div className="actions">
                    <button
                      type="button"
                      className="btn small"
                      onClick={() => onOpenSubpath(file.relative_path, false)}
                    >
                      <FolderOpen size={13} />
                      Folder
                    </button>
                    <button
                      type="button"
                      className="btn small"
                      onClick={() => onOpenSubpath(file.relative_path, true)}
                    >
                      <Code2 size={13} />
                      VS Code
                    </button>
                  </div>
                )}
              </div>
            ))}
          </div>
        ) : (
          <EmptyState
            icon={<FileCog size={26} />}
            title="No configuration manifests detected"
            description="Standard Pinora configuration files were not found at this project root."
          />
        )}
      </section>

      <section className="surface">
        <div className="section-heading">
          <div>
            <span className="eyebrow">DEVELOPMENT COMMANDS</span>
            <h2>Discovered project commands</h2>
          </div>
          <div className="search-field compact-search">
            <Search size={14} />
            <input
              aria-label="Filter project commands"
              placeholder="Filter commands…"
              value={cmdSearch}
              onChange={e => setCmdSearch(e.target.value)}
            />
          </div>
        </div>

        {filteredCommands.length > 0 ? (
          <div className="project-commands-list">
            {filteredCommands.map(cmd => {
              const runnable = canRunCliCommand(cmd);
              return (
                <div key={cmd.id} className="project-command-row">
                  <div className="project-command-info">
                    <div className="inline">
                      <Terminal size={14} />
                      <strong>{cmd.name}</strong>
                      <span className="tile-meta-chip">{cmd.category}</span>
                      {cmd.component && (
                        <span className="tile-meta-chip">{cmd.component}</span>
                      )}
                      {cmd.writes_hardware && (
                        <span className="tile-meta-chip warn-chip">
                          <ShieldAlert size={11} />
                          Hardware
                        </span>
                      )}
                    </div>
                    <code className="command-code">{cmd.command}</code>
                    <span className="muted tiny">
                      Source: {cmd.source_file}
                      {cmd.notes ? ` · ${cmd.notes}` : ""}
                    </span>
                  </div>
                  <div className="actions">
                    <button
                      type="button"
                      className="btn small"
                      onClick={() => void copyCommand(cmd)}
                    >
                      {copiedId === cmd.id ? <Check size={13} /> : <Copy size={13} />}
                      {copiedId === cmd.id ? "Copied" : "Copy"}
                    </button>
                    {cmd.runnable_via_cli && cmd.cli_action && !cmd.writes_hardware && (
                      <button
                        type="button"
                        className="btn small primary"
                        disabled={!runnable}
                        title={
                          runnable
                            ? `Run ${cmd.command}`
                            : "Requires compatible installed Pinora CLI and idle runner"
                        }
                        onClick={() =>
                          onStartWorkflow(cmd.cli_action!, cmd.cli_target ?? undefined)
                        }
                      >
                        <Play size={13} />
                        Run
                      </button>
                    )}
                  </div>
                </div>
              );
            })}
          </div>
        ) : (
          <EmptyState
            icon={<Terminal size={26} />}
            title="No matching commands"
            description="Try clearing the search query or inspect this project’s manifests."
          />
        )}
      </section>
    </div>
  );
}
