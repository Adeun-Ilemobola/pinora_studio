import { TerminalSquare } from "lucide-react";
import { StatusBadge } from "@/components/common";
import { duration, isActive, type Operation } from "@/services/schemas";

export interface ActivityDockProps {
  operation?: Operation;
  onClick: () => void;
}

export function ActivityDock({ operation, onClick }: ActivityDockProps) {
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
