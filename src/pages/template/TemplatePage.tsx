import {
  AlertTriangle,
  BookOpen,
  Code2,
  Cpu,
  ExternalLink,
  FileCode2,
  FolderOpen,
  GitBranch,
  Layers,
  RefreshCw,
  Terminal,
} from "lucide-react";
import { useEffect, useState } from "react";
import {
  CopyPath,
  CountPill,
  EmptyState,
  ErrorBox,
  PageHeader,
} from "@/components/common";
import { bridge } from "@/services/bridge";
import {
  describeLocalStatus,
  describeSyncState,
  formatTimestamp,
  repositoriesBridge,
} from "@/services/repositories";
import {
  describeWorkspaceStatus,
  templateBridge,
} from "@/services/template";
import { useTemplate, useWorkspaceState } from "@/state";
import { CommandsTab } from "./CommandsTab";
import { ComponentsTab } from "./ComponentsTab";
import { ConfigurationTab } from "./ConfigurationTab";
import { DocumentationTab } from "./DocumentationTab";
import { TemplateDiagnostics } from "./TemplateDiagnostics";
import { TemplateOverview } from "./TemplateOverview";

type TemplateTab =
  | "overview"
  | "components"
  | "configuration"
  | "commands"
  | "docs"
  | "diagnostics";

export interface TemplatePageProps {
  onOpenRepository: (repoId: string) => void;
}

export function TemplatePage({ onOpenRepository }: TemplatePageProps) {
  const { setNotice } = useWorkspaceState();
  const {
    snapshot,
    loading,
    refreshing,
    error,
    ensureLoaded,
    refresh,
    saveTemplatePath,
  } = useTemplate();

  const [tab, setTab] = useState<TemplateTab>("overview");
  const [selectedComponentId, setSelectedComponentId] = useState("");
  const [actionError, setActionError] = useState("");
  const [pathDraft, setPathDraft] = useState("");

  useEffect(() => {
    void ensureLoaded();
  }, [ensureLoaded]);

  useEffect(() => {
    if (snapshot?.repository.configured_local_path !== undefined) {
      setPathDraft(snapshot.repository.configured_local_path ?? "");
    }
  }, [snapshot?.repository.configured_local_path]);

  const openPath = async (relativePath: string, editor: boolean) => {
    setActionError("");
    try {
      await templateBridge.openPath(relativePath, editor);
    } catch (err) {
      setActionError(String(err));
    }
  };

  const openGitHub = async (url: string) => {
    setActionError("");
    try {
      await repositoriesBridge.openUrl(url);
    } catch (err) {
      setActionError(String(err));
    }
  };

  const browseTemplateFolder = async () => {
    try {
      const picked = await bridge.directory();
      if (picked) {
        setPathDraft(picked);
        await saveTemplatePath(picked);
        setNotice("Saved local Pinora Template checkout path.");
      }
    } catch (err) {
      setActionError(String(err));
    }
  };

  const applyPathDraft = async () => {
    setActionError("");
    try {
      await saveTemplatePath(pathDraft.trim());
      setNotice(
        pathDraft.trim()
          ? "Saved local Pinora Template checkout path."
          : "Cleared configured Template path."
      );
    } catch (err) {
      setActionError(String(err));
    }
  };

  const handleInspectComponent = (componentId: string) => {
    setSelectedComponentId(componentId);
    setTab("components");
  };

  const wsBadge = snapshot
    ? describeWorkspaceStatus(snapshot.workspace_status)
    : null;
  const localBadge = snapshot
    ? describeLocalStatus(snapshot.repository.local)
    : null;
  const syncBadge = snapshot
    ? describeSyncState(snapshot.repository.sync)
    : null;

  const warningCount =
    snapshot?.diagnostics.filter(
      d => d.severity === "warning" || d.severity === "error"
    ).length ?? 0;

  return (
    <div className="template-page">
      <PageHeader
        eyebrow="Pinora Template Workspace"
        title={snapshot ? `${snapshot.template_name}.` : "Pinora Template."}
        description="Read-only local Template discovery covering ESP32 firmware, shared protocol, desktop UI variants, configuration, and development commands."
        actions={
          <>
            <button
              type="button"
              className="btn"
              disabled={refreshing || loading}
              onClick={() =>
                void refresh({ includeRemote: false, forceRefresh: true })
              }
            >
              <RefreshCw
                size={15}
                className={refreshing || loading ? "spin" : ""}
              />
              Refresh
            </button>
            <button
              type="button"
              className="btn"
              onClick={() => onOpenRepository("pinora_template")}
            >
              <GitBranch size={15} />
              Repository details
            </button>
            {snapshot?.repository.remote_url && (
              <button
                type="button"
                className="btn"
                onClick={() => void openGitHub(snapshot.repository.remote_url)}
              >
                <ExternalLink size={15} />
                GitHub
              </button>
            )}
            {snapshot?.workspace_status === "ready" && (
              <>
                <button
                  type="button"
                  className="btn"
                  onClick={() => void openPath(".", false)}
                >
                  <FolderOpen size={15} />
                  Open folder
                </button>
                <button
                  type="button"
                  className="btn primary"
                  onClick={() => void openPath(".", true)}
                >
                  <Code2 size={15} />
                  Open in VS Code
                </button>
              </>
            )}
          </>
        }
      />

      {error && (
        <ErrorBox
          retry={() =>
            void refresh({ includeRemote: false, forceRefresh: true })
          }
        >
          {error}
        </ErrorBox>
      )}
      {actionError && <ErrorBox>{actionError}</ErrorBox>}

      {loading && !snapshot ? (
        <div className="surface repo-panel" style={{ marginTop: 14 }}>
          <p className="muted">
            Inspecting local Pinora Template manifests and components…
          </p>
        </div>
      ) : snapshot ? (
        <>
          <div className="template-context-bar">
            <div className="template-context-meta">
              {wsBadge && (
                <span className={`repo-pill tone-${wsBadge.tone}`}>
                  {wsBadge.label}
                </span>
              )}
              {snapshot.declared_version && (
                <span className="repo-pill tone-accent">
                  Template v{snapshot.declared_version}
                </span>
              )}
              {localBadge && (
                <span className={`repo-pill tone-${localBadge.tone}`}>
                  {localBadge.label}
                </span>
              )}
              {syncBadge && snapshot.repository.remote.status !== "not_loaded" && (
                <span className={`repo-pill tone-${syncBadge.tone}`}>
                  {syncBadge.label}
                </span>
              )}
              <span className="template-context-item">
                <GitBranch size={13} />
                Branch:{" "}
                <strong>
                  {snapshot.repository.local.active_branch ?? "Unavailable"}
                </strong>
              </span>
              {snapshot.repository.local.head_commit && (
                <span className="template-context-item">
                  HEAD:{" "}
                  <code>{snapshot.repository.local.head_commit.short_sha}</code>
                </span>
              )}
              {snapshot.root_path && (
                <span className="template-context-item">
                  <CopyPath value={snapshot.root_path} />
                </span>
              )}
            </div>
            <span className="tiny muted">
              {snapshot.from_cache ? "Cached · " : ""}Observed{" "}
              {formatTimestamp(snapshot.observed_at)}
            </span>
          </div>

          {snapshot.workspace_status !== "ready" ? (
            <div className="surface repo-panel" style={{ marginTop: 14 }}>
              <EmptyState
                icon={<Layers size={24} />}
                title={
                  snapshot.workspace_status === "not_configured"
                    ? "Configure a local Pinora Template checkout"
                    : snapshot.workspace_status === "empty"
                      ? "No Template components detected"
                      : "Local Template checkout is unavailable"
                }
                description={
                  snapshot.diagnostics[0]?.detail ??
                  "Select a local Pinora_Templat checkout folder to inspect firmware, protocol, UI variants, and configuration offline. Studio will not clone or modify the repository."
                }
              />

              <div className="repo-path-form">
                <label className="tiny muted" htmlFor="template-path-input">
                  Local `Pinora_Templat` directory (shared with Repositories
                  configuration)
                </label>
                <div className="repo-toolbar-left">
                  <input
                    id="template-path-input"
                    className="input"
                    style={{ flex: 1, minWidth: 260 }}
                    placeholder="Select local Pinora_Templat folder…"
                    value={pathDraft}
                    onChange={event => setPathDraft(event.target.value)}
                  />
                  <button
                    type="button"
                    className="btn"
                    onClick={() => void browseTemplateFolder()}
                  >
                    <FolderOpen size={15} />
                    Browse…
                  </button>
                  <button
                    type="button"
                    className="btn primary"
                    disabled={refreshing}
                    onClick={() => void applyPathDraft()}
                  >
                    Save path
                  </button>
                </div>
              </div>
            </div>
          ) : (
            <>
              <div className="portfolio-summary" style={{ marginBottom: 14 }}>
                <CountPill
                  label="Components"
                  value={snapshot.components.length}
                />
                <CountPill
                  label="UI variants"
                  value={snapshot.ui_variants.length}
                />
                <CountPill
                  label="Dev commands"
                  value={snapshot.commands.length}
                />
                <CountPill
                  label="Diagnostics"
                  value={warningCount}
                />
              </div>

              <div className="tabs" role="tablist" style={{ marginBottom: 14 }}>
                <button
                  type="button"
                  role="tab"
                  aria-selected={tab === "overview"}
                  className={tab === "overview" ? "active" : ""}
                  onClick={() => setTab("overview")}
                >
                  <Layers size={14} />
                  Overview
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={tab === "components"}
                  className={tab === "components" ? "active" : ""}
                  onClick={() => setTab("components")}
                >
                  <Cpu size={14} />
                  Components
                  <span className="tab-count">
                    {snapshot.components.length}
                  </span>
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={tab === "configuration"}
                  className={tab === "configuration" ? "active" : ""}
                  onClick={() => setTab("configuration")}
                >
                  <FileCode2 size={14} />
                  Configuration
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={tab === "commands"}
                  className={tab === "commands" ? "active" : ""}
                  onClick={() => setTab("commands")}
                >
                  <Terminal size={14} />
                  Commands
                  <span className="tab-count">{snapshot.commands.length}</span>
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={tab === "docs"}
                  className={tab === "docs" ? "active" : ""}
                  onClick={() => setTab("docs")}
                >
                  <BookOpen size={14} />
                  Docs & tests
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={tab === "diagnostics"}
                  className={tab === "diagnostics" ? "active" : ""}
                  onClick={() => setTab("diagnostics")}
                >
                  <AlertTriangle size={14} />
                  Diagnostics
                  {snapshot.diagnostics.length > 0 && (
                    <span className="tab-count">
                      {snapshot.diagnostics.length}
                    </span>
                  )}
                </button>
              </div>

              {tab === "overview" && (
                <TemplateOverview
                  snapshot={snapshot}
                  onInspectComponent={handleInspectComponent}
                  onOpenPath={(rel, ed) => void openPath(rel, ed)}
                  onOpenGitHub={url => void openGitHub(url)}
                />
              )}
              {tab === "components" && (
                <ComponentsTab
                  snapshot={snapshot}
                  selectedId={selectedComponentId}
                  onSelect={setSelectedComponentId}
                  onOpenPath={(rel, ed) => void openPath(rel, ed)}
                  onOpenGitHub={url => void openGitHub(url)}
                  onCopied={msg => setNotice(msg)}
                />
              )}
              {tab === "configuration" && (
                <ConfigurationTab
                  snapshot={snapshot}
                  onOpenPath={(rel, ed) => void openPath(rel, ed)}
                />
              )}
              {tab === "commands" && (
                <CommandsTab
                  snapshot={snapshot}
                  onCopied={msg => setNotice(msg)}
                />
              )}
              {tab === "docs" && (
                <DocumentationTab
                  snapshot={snapshot}
                  onOpenPath={(rel, ed) => void openPath(rel, ed)}
                  onOpenGitHub={url => void openGitHub(url)}
                />
              )}
              {tab === "diagnostics" && (
                <TemplateDiagnostics
                  snapshot={snapshot}
                  onOpenPath={(rel, ed) => void openPath(rel, ed)}
                />
              )}
            </>
          )}
        </>
      ) : null}
    </div>
  );
}
