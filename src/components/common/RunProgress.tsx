import { isActive, progressValue, statusLabel, type Operation } from "@/services/schemas";

export interface RunProgressProps {
  op: Operation;
}

export function RunProgress({ op }: RunProgressProps) {
  const value = progressValue(op.progress);
  const active = isActive(op);
  const indeterminate = value === undefined && active;
  const fillWidth = value === undefined ? (active ? "35%" : "0%") : `${value}%`;
  const summaryText =
    value === undefined ? (active ? "Working…" : statusLabel(op.status)) : `${value}%`;

  return (
    <div className="run-progress">
      <div className="between">
        <span>{op.progress?.message ?? op.message}</span>
        <strong>{summaryText}</strong>
      </div>
      <div
        className={`meter ${indeterminate ? "indeterminate" : ""}`}
        role="progressbar"
        aria-label="Operation progress"
        aria-valuenow={value}
        aria-valuemin={0}
        aria-valuemax={100}
      >
        <i style={{ width: fillWidth }} />
      </div>
      {op.progress?.detail && <small>{op.progress.detail}</small>}
    </div>
  );
}
