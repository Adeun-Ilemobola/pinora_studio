import { useEffect, useRef, useState } from "react";
import { ArrowDownToLine, Clock3, Square, TerminalSquare } from "lucide-react";
import { bridge } from "@/lib/bridge";
import { duration, isActive, type Operation } from "@/lib/workspace";
import type { WorkspaceController } from "@/lib/use-workspace";
import { CopyPath, ErrorBox, RunProgress, Status } from "./Primitives";
export function Activity({
  controller: c,
  selected,
  onSelect
}: {
  controller: WorkspaceController;
  selected: string;
  onSelect: (id: string) => void;
}) {
  const [error, setError] = useState("");
  const [filter, setFilter] = useState("all");
  const [follow, setFollow] = useState(true);
  const op = c.runs.find(r => r.id === selected) ?? c.runs[0];
  const log = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (follow && log.current) log.current.scrollTop = log.current.scrollHeight;
  }, [op?.logs.length, op?.logs[op.logs.length - 1]?.sequence, follow]);
  const invoke = async (action: () => Promise<unknown>) => {
    setError("");
    try {
      await action();
      await c.refreshRuns();
    } catch (e) {
      setError(String(e));
    }
  };
  return <div className="activity-page"><div className="page-heading"><div><span className="eyebrow">THE WORK, AS IT HAPPENS</span><h1>Every run has a story.</h1><p>Real output. Accurate exits. A useful trail for your next move.</p></div><span className="runner-label"><i className={c.busy ? "busy-dot" : ""} />{c.busy ? "Runner in use" : "Runner available"} · serialized</span></div>{error && <ErrorBox>{error}</ErrorBox>}{!op ? <div className="empty-state activity-empty"><TerminalSquare size={35} /><h2>A clear workbench.</h2><p>Create a project or run a workflow to see progress and output here.</p></div> : <div className="activity-layout"><aside className="run-list">{c.runs.map(run => <button className={op.id === run.id ? "selected" : ""} key={run.id} onClick={() => onSelect(run.id)}><Status value={run.status} /><strong>{run.label}</strong><span><Clock3 size={12} />{new Date(run.started).toLocaleTimeString(undefined, {
              hour: "2-digit",
              minute: "2-digit"
            })}<i />{duration(run)}</span></button>)}</aside><section className="operation-inspector"><div className="operation-heading"><div><span className="eyebrow">OPERATION / {op.id.slice(0, 8)}</span><h2>{op.label}</h2><Status value={op.status} /></div><div className="actions">{isActive(op) && navigator.userAgent.includes("Windows") && <button className="btn danger" disabled={op.status === "stopping"} onClick={() => void invoke(() => bridge.stop(op.id))}><Square size={14} />{op.status === "stopping" ? "Stopping…" : "Stop process tree"}</button>}<button className="btn" onClick={() => void invoke(() => (async () => {
              const path = await bridge.export(op.id);
              if (path) c.setNotice(`Log exported to ${path}`);
            })())}><ArrowDownToLine size={15} />Export log</button></div></div><div className="operation-context"><CopyPath value={op.command} /><CopyPath value={op.cwd} /></div><RunProgress op={op} /><p className={`operation-result ${op.status === "failed" ? "failure" : ""}`} role="status">{op.message}</p><div className="log-toolbar"><div className="inline"><TerminalSquare size={15} /><strong>Process output</strong><span>{op.logs.length} retained lines{op.dropped > 0 ? ` · ${op.dropped} earlier omitted` : ""}</span></div><div className="inline"><select aria-label="Filter log stream" value={filter} onChange={e => setFilter(e.target.value)}><option value="all">All output</option><option value="stdout">stdout</option><option value="stderr">stderr</option><option value="progress">Progress</option></select><label className="follow-toggle"><input type="checkbox" checked={follow} onChange={e => setFollow(e.target.checked)} />Follow</label></div></div><div className="log-output" ref={log} tabIndex={0} aria-label="Process log">{op.logs.length ? op.logs.filter(line => filter === "all" || line.stream === filter || filter === "progress" && line.progress).map(line => <div className={`log-line ${line.stream} ${line.progress ? "structured" : ""}`} key={line.sequence}><span className="log-sequence">{String(line.sequence).padStart(3, "0")}</span><span className="log-stream">{line.progress ? "event" : line.stream}</span><code>{line.progress ? `[${line.progress.stage}] ${line.progress.message}${line.progress.detail ? ` — ${line.progress.detail}` : ""}` : line.text}</code></div>) : <div className="log-placeholder">{isActive(op) ? "Waiting for process output…" : "Raw output is kept for the current session. This run’s summary was restored from Studio history."}</div>}</div><footer className="log-footer"><span>{op.exit_code === null ? "No exit code recorded" : `Exit code ${op.exit_code}`} · {duration(op)}</span><span>stdout + stderr · receipt order · bounded tail</span></footer></section></div>}</div>;
}
export function ActivityDock({
  op,
  onClick
}: {
  op?: Operation;
  onClick: () => void;
}) {
  return <button className={`activity-dock ${isActive(op) ? "active" : ""}`} onClick={onClick}><span className="inline"><TerminalSquare size={15} /><strong>Activity</strong>{op ? <><span className="dock-divider" /><span className="dock-label">{op.label}</span><Status value={op.status} /></> : <span className="muted">No operations yet</span>}</span><span className="tiny">{op ? duration(op) : "Local runner ready"}<span className="dock-arrow">↗</span></span></button>;
}
