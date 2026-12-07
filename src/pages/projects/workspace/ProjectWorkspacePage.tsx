import {
  ArrowLeft,
  CircuitBoard,
  Code2,
  FileCode2,
  FolderOpen,
  GitBranch,
  ListTodo,
  Network,
  Star,
} from "lucide-react";
import { useEffect, useState } from "react";
import { CopyPath, ErrorBox, StatusBadge } from "@/components/common";
import type { WorkspaceController } from "@/lib/use-workspace";
import { bridge } from "@/services/bridge";
import { emptyMetadata, type Metadata, type Project } from "@/services/schemas";
import { ArchitectureTab } from "./ArchitectureTab";
import { IdentityTab } from "./IdentityTab";
import { PlanTab } from "./PlanTab";
import { SourcesTab } from "./SourcesTab";

type WorkspaceTabId = "overview" | "sources" | "plan" | "details";

const WORKSPACE_TABS: readonly {
  id: WorkspaceTabId;
  icon: typeof Network;
  label: string;
}[] = [
  { id: "overview", icon: Network, label: "Architecture" },
  { id: "sources", icon: FileCode2, label: "Source families" },
  { id: "plan", icon: ListTodo, label: "Project plan" },
  { id: "details", icon: GitBranch, label: "Identity & origin" },
];

export interface ProjectWorkspacePageProps {
  project: Project;
  controller: WorkspaceController;
  onBack: () => void;
  onRun: (id: string) => void;
}

export function ProjectWorkspacePage({
  project,
  controller,
  onBack,
  onRun,
}: ProjectWorkspacePageProps) {
  const [tab, setTab] = useState<WorkspaceTabId>("overview");
  const [error, setError] = useState("");
  const storedMetadata =
    controller.workspace?.store.metadata[project.key] ?? emptyMetadata();

  const [draft, setDraft] = useState<Metadata>(storedMetadata);
  const [dirty, setDirty] = useState(false);
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    setDraft(
      controller.workspace?.store.metadata[project.key] ?? emptyMetadata()
    );
    setDirty(false);
    setSaved(false);
    // Preserve unsaved edits during background workspace refresh.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [project.key]);

  const updateDraft = (patch: Partial<Metadata>) => {
    setDraft(current => ({
      ...current,
      ...patch,
    }));
    setDirty(true);
    setSaved(false);
  };

  const handleSavePlan = async () => {
    setSaving(true);
    setError("");
    try {
      await controller.metadata(project.key, draft);
      setDirty(false);
      setSaved(true);
    } catch (err) {
      setError(String(err));
    } finally {
      setSaving(false);
    }
  };

  const openLocation = async (target = "root", editor = false) => {
    setError("");
    try {
      await bridge.location(project.key, target, editor);
    } catch (err) {
      setError(String(err));
    }
  };

  const startWorkflow = async (action: string) => {
    setError("");
    try {
      const operation = await controller.start({
        action,
        project_key: project.key,
      });
      onRun(operation.id);
    } catch (err) {
      setError(String(err));
    }
  };

  const toggleFavorite = async () => {
    setError("");
    try {
      const nextFavorite = !storedMetadata.favorite;
      await controller.metadata(project.key, {
        ...storedMetadata,
        favorite: nextFavorite,
      });
      setDraft(current => ({
        ...current,
        favorite: nextFavorite,
      }));
    } catch (err) {
      setError(String(err));
    }
  };

  const handleRemoveFromCatalog = async () => {
    setError("");
    try {
      await bridge.forget(project.key);
      await controller.refresh();
      controller.setNotice(
        `Removed "${project.name}" from Studio catalog. Files on disk were not changed.`
      );
      onBack();
    } catch (err) {
      setError(String(err));
    }
  };

  const latestRun = controller.runs.find(
    operation => operation.project_key === project.key
  );

  return (
    <div className="project-workspace">
      <button type="button" className="back-link" onClick={onBack}>
        <ArrowLeft size={14} />
        All projects
      </button>

      <div className="page-heading project-heading">
        <div className="project-title">
          <span className="project-symbol large">
            {project.kind === "pinora" ? (
              <CircuitBoard size={30} />
            ) : (
              <FolderOpen size={30} />
            )}
          </span>
          <div>
            <span className="eyebrow">
              {project.kind === "pinora"
                ? "PINORA PROJECT / ESP32"
                : "LOCAL PROJECT"}
            </span>
            <h1 title={project.name}>{project.name}</h1>
            <div className="inline">
              <StatusBadge value={project.status} />
              <span className="tiny muted">
                {project.registered ? "CLI registry" : "Studio catalog"}
                {project.app_version
                  ? ` · app ${project.app_version}`
                  : " · app version unknown"}
              </span>
            </div>
          </div>
        </div>

        <div className="actions">
          <button
            type="button"
            className={`icon-btn ${storedMetadata.favorite ? "is-favorite" : ""}`}
            aria-label={
              storedMetadata.favorite ? "Unfavorite project" : "Favorite project"
            }
            onClick={() => void toggleFavorite()}
          >
            <Star
              size={19}
              fill={storedMetadata.favorite ? "currentColor" : "none"}
            />
          </button>
          <button
            type="button"
            className="btn"
            onClick={() => void openLocation()}
          >
            <FolderOpen size={16} />
            Open folder
          </button>
          <button
            type="button"
            className="btn primary"
            onClick={() => void openLocation("root", true)}
          >
            <Code2 size={16} />
            Open in VS Code
          </button>
        </div>
      </div>

      <CopyPath value={project.root} />

      {error && <ErrorBox>{error}</ErrorBox>}

      {project.status !== "ready" && (
        <div className="attention-note">
          <StatusBadge value={project.status} />
          <p>{project.diagnostic}</p>
        </div>
      )}

      <nav className="workspace-tabs" aria-label="Project views">
        {WORKSPACE_TABS.map(({ id, icon: Icon, label }) => (
          <button
            type="button"
            key={id}
            aria-current={tab === id ? "page" : undefined}
            className={tab === id ? "active" : ""}
            onClick={() => setTab(id)}
          >
            <Icon size={16} />
            {label}
            {id === "plan" && draft.tasks.length > 0 && (
              <span className="count">{draft.tasks.length}</span>
            )}
          </button>
        ))}
      </nav>

      {tab === "overview" && (
        <ArchitectureTab
          project={project}
          latestRun={latestRun}
          busy={controller.busy}
          ready={controller.ready}
          onOpenLocation={(target, editor) => void openLocation(target, editor)}
          onStartWorkflow={action => void startWorkflow(action)}
          onInspectRun={onRun}
        />
      )}

      {tab === "sources" && (
        <SourcesTab
          project={project}
          onOpenSource={sourceName => void openLocation(sourceName, true)}
        />
      )}

      {tab === "plan" && (
        <PlanTab
          draft={draft}
          dirty={dirty}
          saving={saving}
          saved={saved}
          onUpdate={updateDraft}
          onSave={() => void handleSavePlan()}
        />
      )}

      {tab === "details" && (
        <IdentityTab
          project={project}
          onRemoveFromCatalog={
            !project.registered ? handleRemoveFromCatalog : undefined
          }
        />
      )}
    </div>
  );
}
