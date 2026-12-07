import {
  Activity,
  ArrowRight,
  FolderOpen,
  Folders,
  GitBranch,
  Info,
  Layers,
  Plus,
  Search,
  Settings2,
  Terminal,
  type LucideIcon,
} from "lucide-react";
import { useEffect, useState } from "react";
import type { StudioRoute } from "@/app/navigation/routes";
import { StudioDialog } from "@/components/common";
import type { Project } from "@/services/schemas";

export interface CommandPaletteProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  projects: Project[];
  onNavigate: (route: StudioRoute) => void;
  onOpenProject: (key: string) => void;
  onOpenCreate: () => void;
  onImportProject: () => void;
}

interface PaletteAction {
  label: string;
  icon: LucideIcon;
  run: () => void;
}

export function CommandPalette({
  open,
  onOpenChange,
  projects,
  onNavigate,
  onOpenProject,
  onOpenCreate,
  onImportProject,
}: CommandPaletteProps) {
  const [query, setQuery] = useState("");

  useEffect(() => {
    if (!open) {
      setQuery("");
    }
  }, [open]);

  const actions: PaletteAction[] = [
    {
      label: "New project",
      icon: Plus,
      run: () => {
        onOpenChange(false);
        onOpenCreate();
      },
    },
    {
      label: "Open existing folder",
      icon: FolderOpen,
      run: () => {
        onOpenChange(false);
        onImportProject();
      },
    },
    {
      label: "All projects",
      icon: Folders,
      run: () => onNavigate("portfolio"),
    },
    {
      label: "Activity",
      icon: Activity,
      run: () => onNavigate("activity"),
    },
    {
      label: "Repositories",
      icon: GitBranch,
      run: () => onNavigate("repositories"),
    },
    {
      label: "Template workspace",
      icon: Layers,
      run: () => onNavigate("template"),
    },
    {
      label: "Pinora CLI management",
      icon: Terminal,
      run: () => onNavigate("cli"),
    },
    {
      label: "Studio & diagnostics",
      icon: Info,
      run: () => onNavigate("studio"),
    },
    {
      label: "Settings & tools",
      icon: Settings2,
      run: () => onNavigate("settings"),
    },
  ];

  const normalized = query.trim().toLowerCase();
  const matchedActions = actions.filter(action =>
    action.label.toLowerCase().includes(normalized)
  );
  const matchedProjects = projects.filter(project =>
    `${project.name} ${project.root}`.toLowerCase().includes(normalized)
  );

  return (
    <StudioDialog
      open={open}
      onOpenChange={onOpenChange}
      title="Find your way."
      description="Jump to a project, open a view, or start something new."
      className="command-dialog"
    >
      <div className="search-field">
        <Search size={18} />
        <input
          aria-label="Command search"
          autoFocus
          placeholder="Search projects and actions…"
          value={query}
          onChange={event => setQuery(event.target.value)}
        />
      </div>

      <div className="command-results">
        {matchedActions.map(action => {
          const Icon = action.icon;
          return (
            <button key={action.label} type="button" onClick={action.run}>
              <Icon size={17} />
              <span>{action.label}</span>
              <ArrowRight size={14} />
            </button>
          );
        })}

        {matchedProjects.map(project => (
          <button
            key={project.key}
            type="button"
            onClick={() => onOpenProject(project.key)}
          >
            <FolderOpen size={17} />
            <span>
              <strong>{project.name}</strong>
              <small>{project.root}</small>
            </span>
            <ArrowRight size={14} />
          </button>
        ))}
      </div>

      <footer>
        <kbd>Tab</kbd> to navigate <kbd>Enter</kbd> to open <kbd>Esc</kbd> to close
      </footer>
    </StudioDialog>
  );
}
