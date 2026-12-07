import { Command, Layers3, RefreshCw } from "lucide-react";

export interface TopbarProps {
  breadcrumb: string;
  onRefresh: () => void;
  onOpenCommand: () => void;
}

export function Topbar({ breadcrumb, onRefresh, onOpenCommand }: TopbarProps) {
  return (
    <header className="topbar">
      <div className="breadcrumbs">
        <Layers3 size={16} />
        <span>Workspace</span>
        <span className="crumb-slash">/</span>
        <strong>{breadcrumb}</strong>
      </div>

      <div className="inline">
        <button
          type="button"
          className="icon-btn"
          aria-label="Refresh workspace"
          title="Refresh workspace"
          onClick={onRefresh}
        >
          <RefreshCw size={16} />
        </button>
        <span className="topbar-local">
          <span className="local-dot" />
          On this computer
        </span>
        <button
          type="button"
          className="icon-btn"
          aria-label="Open command search"
          title="Command search (Ctrl+K)"
          onClick={onOpenCommand}
        >
          <Command size={17} />
        </button>
      </div>
    </header>
  );
}
