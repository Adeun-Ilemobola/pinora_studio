import { AlertCircle, CheckCircle2, Circle, LoaderCircle } from "lucide-react";
import { statusLabel } from "@/services/schemas";

const ACTIVE_STATUSES = new Set(["running", "stopping"]);
const OK_STATUSES = new Set(["ready", "succeeded"]);
const ALERT_STATUSES = new Set([
  "failed",
  "invalid",
  "incomplete",
  "missing",
  "duplicate",
  "inaccessible",
  "identity-mismatch",
  "interrupted",
]);

export interface StatusBadgeProps {
  value: string;
}

export function StatusBadge({ value }: StatusBadgeProps) {
  const isSpinning = ACTIVE_STATUSES.has(value);
  const Icon = isSpinning
    ? LoaderCircle
    : OK_STATUSES.has(value)
      ? CheckCircle2
      : ALERT_STATUSES.has(value)
        ? AlertCircle
        : Circle;

  return (
    <span className={`status status-${value}`}>
      <Icon size={13} className={isSpinning ? "spin" : ""} />
      {statusLabel(value)}
    </span>
  );
}
