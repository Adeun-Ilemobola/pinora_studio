import { AlertCircle, CheckCircle2, Circle, Copy, LoaderCircle } from "lucide-react";
import { useState, type ReactNode } from "react";
import { bridge } from "@/lib/bridge";
import { isActive, progressValue, statusLabel, type Operation } from "@/lib/workspace";
export function Status({
  value
}: {
  value: string;
}) {
  const Icon = ["running", "stopping"].includes(value) ? LoaderCircle : ["ready", "succeeded"].includes(value) ? CheckCircle2 : ["failed", "invalid", "incomplete", "missing", "duplicate", "inaccessible", "identity-mismatch", "interrupted"].includes(value) ? AlertCircle : Circle;
  return <span className={`status status-${value}`}><Icon size={13} className={["running", "stopping"].includes(value) ? "spin" : ""} />{statusLabel(value)}</span>;
}
export function CountPill({
  value,
  label
}: {
  value: number;
  label: string;
}) {
  return <span className="count-pill"><b>{value}</b>{label}</span>;
}
export function StatTile({
  value,
  label,
  tone
}: {
  value: number;
  label: string;
  tone: "ok" | "warn" | "quiet";
}) {
  const Icon = tone === "ok" ? CheckCircle2 : tone === "warn" ? AlertCircle : Circle;
  return <div className={`stat-tile tone-${tone}`}><div><Icon size={20} /><span>{label}</span></div><strong>{value}</strong></div>;
}
export function ErrorBox({
  children,
  retry
}: {
  children: ReactNode;
  retry?: () => void;
}) {
  return <div className="error-box" role="alert"><AlertCircle size={18} /><div>{children}</div>{retry && <button className="btn small" onClick={retry}>Retry</button>}</div>;
}
export function CopyPath({
  value
}: {
  value: string;
}) {
  const [state, setState] = useState("");
  return <div className="copy-path"><code title={value}>{value}</code><button className="icon-btn" aria-label={`Copy ${value}`} title="Copy path" onClick={async () => {
      try {
        await bridge.copy(value);
        setState("Copied");
      } catch (e) {
        setState(String(e));
      }
    }}><Copy size={14} /></button><span className="sr-only" role="status">{state}</span></div>;
}
export function RunProgress({
  op
}: {
  op: Operation;
}) {
  const value = progressValue(op.progress);
  return <div className="run-progress"><div className="between"><span>{op.progress?.message ?? op.message}</span><strong>{value === undefined ? isActive(op) ? "Working…" : statusLabel(op.status) : `${value}%`}</strong></div><div className={`meter ${value === undefined && isActive(op) ? "indeterminate" : ""}`} role="progressbar" aria-label="Operation progress" aria-valuenow={value} aria-valuemin={0} aria-valuemax={100}><i style={{
        width: value === undefined ? isActive(op) ? "35%" : "0%" : `${value}%`
      }} /></div>{op.progress?.detail && <small>{op.progress.detail}</small>}</div>;
}
