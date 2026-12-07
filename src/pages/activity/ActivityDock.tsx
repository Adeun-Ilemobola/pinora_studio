import { TerminalSquare } from "lucide-react";
import { StatusBadge } from "@/components/common";
import { duration, isActive } from "@/services/schemas";
import { useOperations } from "@/state";

export interface ActivityDockProps {
  onClick: () => void;
}

export function ActivityDock({ onClick }: ActivityDockProps) {
  const { runs } = useOperations();
  const operation = runs.find(isActive) ?? runs[0];

  return (
    <button
      type="button"
      className={`activity-dock ${isActive(operation) ? "active" : ""}`}
      onClick={onClick}
    >
      <span className="inline">
        <TerminalSquare size={15} />
        <strong>Activity</strong>
        {operation ? (
          <>
            <span className="dock-divider" />
            <span className="dock-label">{operation.label}</span>
            <StatusBadge value={operation.status} />
          </>
        ) : (
          <span className="muted">No operations yet</span>
        )}
      </span>
      <span className="tiny">
        {operation ? duration(operation) : "Local runner ready"}
        <span className="dock-arrow">↗</span>
      </span>
    </button>
  );
}
