import {
  ArrowLeft,
  CircuitBoard,
  Code2,
  FileCode2,
  FileCog,
  FolderOpen,
  GitBranch,
  ListTodo,
  Network,
  RefreshCw,
  ShieldCheck,
  Star,
} from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { CopyPath, ErrorBox, StatusBadge } from "@/components/common";
import { bridge } from "@/services/bridge";
import {
  metadataFormatLabel,
  projectsBridge,
  registryProvenanceLabel,
  uiVariantLabel,
  type ProjectDetailSnapshot,
} from "@/services/projects";
import { emptyMetadata, type Metadata, type Project } from "@/services/schemas";
import { useOperations, useWorkspaceState } from "@/state";
import { ArchitectureTab } from "./ArchitectureTab";
import { ConfigCommandsTab } from "./ConfigCommandsTab";
import { IdentityTab } from "./IdentityTab";
import { PlanTab } from "./PlanTab";
import { RepositoryTab } from "./RepositoryTab";
import { SourcesTab } from "./SourcesTab";

type WorkspaceTabId =
  | "overview"
  | "config"
  | "repository"
  | "sources"
  | "plan"
  | "details";

const WORKSPACE_TABS: readonly {
  id: WorkspaceTabId;
  icon: typeof Network;
  label: string;
}[] = [
  { id: "overview", icon: Network, label: "Architecture" },
  { id: "config", icon: FileCog, label: "Config & Commands" },
  { id: "repository", icon: GitBranch, label: "Repository" },
  { id: "sources", icon: FileCode2, label: "Source families" },
  { id: "plan", icon: ListTodo, label: "Project plan" },
  { id: "details", icon: ShieldCheck, label: "Identity & Diagnostics" },
];

export interface ProjectWorkspacePageProps {
  project: Project;
  onBack: () => void;
  onRun: (id: string) => void;
}

export function ProjectWorkspacePage({
  project,
  onBack,
  onRun,
}: ProjectWorkspacePageProps) {
  const { workspace, saveMetadata, forgetCatalog, setNotice } =
    useWorkspaceState();
  const { runs, busy, ready, start } = useOperations();

  const [tab, setTab] = useState<WorkspaceTabId>("overview");
  const [error, setError] = useState("");
  const [detail, setDetail] = useState<ProjectDetailSnapshot | null>(null);
  const [detailLoading, setDetailLoading] = useState(false);
  const requestSeqRef = useRef(0);

  const storedMetadata =
    workspace?.store.metadata[project.key] ?? emptyMetadata();

  const [draft, setDraft] = useState<Metadata>(storedMetadata);
  const [dirty, setDirty] = useState(false);
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState(false);

  const loadDetail = useCallback(
    async (forceRefresh = false) => {
      const seq = ++requestSeqRef.current;
      setDetailLoading(true);
      try {
        const snapshot = await projectsBridge.inspectDetail(
          project.key,
          forceRefresh
        );
        if (requestSeqRef.current === seq) {
          setDetail(snapshot);
        }
      } catch (err) {
        if (requestSeqRef.current === seq) {
          setDetail(null);
          // Only show non-browser-preview errors cleanly.
          const msg = String(err);
          if (!msg.includes("desktop connection")) {
            setError(msg);
          }
        }
      } finally {
        if (requestSeqRef.current === seq) {
          setDetailLoading(false);
        }
      }
    },
    [project.key]
  );

  useEffect(() => {
    setDraft(workspace?.store.metadata[project.key] ?? emptyMetadata());
    setDirty(false);
    setSaved(false);
    setDetail(null);
    setError("");
    void loadDetail(false);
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
      await saveMetadata(project.key, draft);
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

  const openSubpath = async (relativePath: string, editor = false) => {
    setError("");
    try {
      await projectsBridge.openSubpath(project.key, relativePath, editor);
    } catch (err) {
      setError(String(err));
    }
  };

  const openRemoteUrl = async (url: string) => {
    setError("");
    try {
      await projectsBridge.openRemoteUrl(project.key, url);
    } catch (err) {
      setError(String(err));
    }
  };

  const startWorkflow = async (action: string, target?: string) => {
    setError("");
    try {
      const operation = await start({
        action,
        project_key: project.key,
        ...(target ? { target } : {}),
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
      await saveMetadata(project.key, {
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
      await forgetCatalog(project.key);
      setNotice(
        `Removed "${project.name}" from Studio catalog. Files on disk were not changed.`
      );
      onBack();
    } catch (err) {
      setError(String(err));
    }
  };

  const latestRun = runs.find(
    operation => operation.project_key === project.key
  );
  const diagCount = detail?.diagnostics.length ?? project.diagnostic_count ?? 0;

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
                ? `PINORA PROJECT / ${metadataFormatLabel(project).toUpperCase()}${
                    project.ui_variant && project.ui_variant !== "none"
                      ? ` · ${uiVariantLabel(project.ui_variant).toUpperCase()}`
                      : ""
                  }`
                : "LOCAL PROJECT"}
            </span>
            <h1 title={project.name}>{project.name}</h1>
            <div className="inline">
              <StatusBadge value={project.status} />
              <span className="tiny muted">
                {registryProvenanceLabel(project)}
                {project.project_version || project.app_version
                  ? ` · v${project.project_version ?? project.app_version}`
                  : ""}
                {project.has_git
                  ? ` · git:${project.git_branch || "repo"}`
                  : ""}
              </span>
            </div>
          </div>
        </div>

        <div className="actions">
          <button
            type="button"
            className="btn"
            disabled={detailLoading}
            onClick={() => void loadDetail(true)}
            title="Refresh project inspection"
          >
            <RefreshCw size={15} className={detailLoading ? "spin" : ""} />
            Refresh
          </button>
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
            {id === "details" && diagCount > 0 && (
              <span className="count">{diagCount}</span>
            )}
          </button>
        ))}
      </nav>

      {tab === "overview" && (
        <ArchitectureTab
          project={project}
          detail={detail}
          detailLoading={detailLoading}
          latestRun={latestRun}
          busy={busy}
          ready={ready}
          onOpenLocation={(target, editor) => void openLocation(target, editor)}
          onOpenSubpath={(rel, editor) => void openSubpath(rel, editor)}
          onStartWorkflow={(action, target) => void startWorkflow(action, target)}
          onInspectRun={onRun}
        />
      )}

      {tab === "config" && (
        <ConfigCommandsTab
          detail={detail}
          loading={detailLoading}
          busy={busy}
          ready={ready}
          onOpenSubpath={(rel, editor) => void openSubpath(rel, editor)}
          onStartWorkflow={(action, target) => void startWorkflow(action, target)}
        />
      )}

      {tab === "repository" && (
        <RepositoryTab
          git={detail?.git ?? null}
          loading={detailLoading}
          onRefresh={() => void loadDetail(true)}
          onOpenRemoteUrl={url => void openRemoteUrl(url)}
        />
      )}

      {tab === "sources" && (
        <SourcesTab
          project={project}
          onOpenSource={name => void openLocation(name, true)}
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
          detail={detail}
          onRemoveFromCatalog={
            !project.registered ? handleRemoveFromCatalog : undefined
          }
        />
      )}
    </div>
  );
}
