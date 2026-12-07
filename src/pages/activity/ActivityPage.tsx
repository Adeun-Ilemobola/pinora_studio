import { ArrowDownToLine, Clock3, Square, TerminalSquare } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import {
  CopyPath,
  ErrorBox,
  PageHeader,
  RunProgress,
  StatusBadge,
} from "@/components/common";
import { bridge } from "@/services/bridge";
import { duration, isActive } from "@/services/schemas";
import { useOperations, useWorkspaceState } from "@/state";

export interface ActivityPageProps {
  selected: string;
  onSelect: (id: string) => void;
}

export function ActivityPage({ selected, onSelect }: ActivityPageProps) {
  const { capabilities, setNotice } = useWorkspaceState();
  const { runs, busy, stop, refreshRuns } = useOperations();

  const [error, setError] = useState("");
  const [filter, setFilter] = useState("all");
  const [follow, setFollow] = useState(true);
  const logRef = useRef<HTMLDivElement>(null);

  const operation = runs.find(run => run.id === selected) ?? runs[0];
  const lastLogSequence =
    operation?.logs[operation.logs.length - 1]?.sequence ?? 0;

  useEffect(() => {
    if (follow && logRef.current) {
      logRef.current.scrollTop = logRef.current.scrollHeight;
    }
  }, [operation?.logs.length, lastLogSequence, follow]);

  const invokeAction = async (action: () => Promise<unknown>) => {
    setError("");
    try {
      await action();
      await refreshRuns();
    } catch (err) {
      setError(String(err));
    }
  };

  const handleExportLog = async (operationId: string) => {
    const exportedPath = await bridge.export(operationId);
    if (exportedPath) {
      setNotice(`Log exported to ${exportedPath}`);
    }
  };

  const filteredLogs = operation
    ? operation.logs.filter(
        line =>
          filter === "all" ||
          line.stream === filter ||
          (filter === "progress" && Boolean(line.progress))
      )
    : [];

  return (
    <div className="activity-page">
      <PageHeader
        eyebrow="THE WORK, AS IT HAPPENS"
        title="Every run has a story."
        description="Real output. Accurate exits. A useful trail for your next move."
        actions={
          <span className="runner-label">
            <i className={busy ? "busy-dot" : ""} />
            {busy ? "Runner in use" : "Runner available"} ·
            serialized
          </span>
        }
      />

      {error && <ErrorBox>{error}</ErrorBox>}

      {!operation ? (
        <div className="empty-state activity-empty">
          <TerminalSquare size={35} />
          <h2>A clear workbench.</h2>
          <p>
            Create a project or run a workflow to see progress and output here.
          </p>
        </div>
      ) : (
        <div className="activity-layout">
          <aside className="run-list">
            {runs.map(run => (
              <button
                type="button"
                className={operation.id === run.id ? "selected" : ""}
                key={run.id}
                onClick={() => onSelect(run.id)}
              >
                <StatusBadge value={run.status} />
                <strong>{run.label}</strong>
                <span>
                  <Clock3 size={12} />
                  {new Date(run.started).toLocaleTimeString(undefined, {
                    hour: "2-digit",
                    minute: "2-digit",
                  })}
                  <i />
                  {duration(run)}
                </span>
              </button>
            ))}
          </aside>

          <section className="operation-inspector">
            <div className="operation-heading">
              <div>
                <span className="eyebrow">
                  OPERATION / {operation.id.slice(0, 8)}
                </span>
                <h2>{operation.label}</h2>
                <StatusBadge value={operation.status} />
              </div>

              <div className="actions">
                {isActive(operation) && capabilities.supports_tree_stop && (
                  <button
                    type="button"
                    className="btn danger"
                    disabled={operation.status === "stopping"}
                    onClick={() => void invokeAction(() => stop(operation.id))}
                  >
                    <Square size={14} />
                    {operation.status === "stopping"
                      ? "Stopping…"
                      : "Stop process tree"}
                  </button>
                )}
                {isActive(operation) && !capabilities.supports_tree_stop && (
                  <span className="tiny muted">
                    Process tree stop unavailable on this platform
                  </span>
                )}
                <button
                  type="button"
                  className="btn"
                  onClick={() =>
                    void invokeAction(() => handleExportLog(operation.id))
                  }
                >
                  <ArrowDownToLine size={15} />
                  Export log
                </button>
              </div>
            </div>

            <div className="operation-context">
              <CopyPath value={operation.command} />
              <CopyPath value={operation.cwd} />
            </div>

            <RunProgress op={operation} />

            <p
              className={`operation-result ${operation.status === "failed" ? "failure" : ""}`}
              role="status"
            >
              {operation.message}
            </p>

            <div className="log-toolbar">
              <div className="inline">
                <TerminalSquare size={15} />
                <strong>Process output</strong>
                <span>
                  {operation.logs.length} retained lines
                  {operation.dropped > 0
                    ? ` · ${operation.dropped} earlier omitted`
                    : ""}
                </span>
              </div>
              <div className="inline">
                <select
                  aria-label="Filter log stream"
                  value={filter}
                  onChange={event => setFilter(event.target.value)}
                >
                  <option value="all">All output</option>
                  <option value="stdout">stdout</option>
                  <option value="stderr">stderr</option>
                  <option value="progress">Progress</option>
                </select>
                <label className="follow-toggle">
                  <input
                    type="checkbox"
                    checked={follow}
                    onChange={event => setFollow(event.target.checked)}
                  />
                  Follow
                </label>
              </div>
            </div>

            <div
              className="log-output"
              ref={logRef}
              tabIndex={0}
              aria-label="Process log"
            >
              {operation.logs.length > 0 ? (
                filteredLogs.map(line => (
                  <div
                    className={`log-line ${line.stream} ${line.progress ? "structured" : ""}`}
                    key={line.sequence}
                  >
                    <span className="log-sequence">
                      {String(line.sequence).padStart(3, "0")}
                    </span>
                    <span className="log-stream">
                      {line.progress ? "event" : line.stream}
                    </span>
                    <code>
                      {line.progress
                        ? `[${line.progress.stage}] ${line.progress.message}${line.progress.detail ? ` — ${line.progress.detail}` : ""}`
                        : line.text}
                    </code>
                  </div>
                ))
              ) : (
                <div className="log-placeholder">
                  {isActive(operation)
                    ? "Waiting for process output…"
                    : "Raw output is kept for the current session. This run’s summary was restored from Studio history."}
                </div>
              )}
            </div>

            <footer className="log-footer">
              <span>
                {operation.exit_code === null
                  ? "No exit code recorded"
                  : `Exit code ${operation.exit_code}`}{" "}
                · {duration(operation)}
              </span>
              <span>stdout + stderr · receipt order · bounded tail</span>
            </footer>
          </section>
        </div>
      )}
    </div>
  );
}
