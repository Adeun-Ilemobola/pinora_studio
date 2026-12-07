import {
  Cloud,
  Cpu,
  ExternalLink,
  FileText,
  FolderOpen,
  GitBranch,
  HardDrive,
  HeartPulse,
  Info,
  RefreshCw,
} from "lucide-react";
import { useEffect, useState } from "react";
import type { StudioRoute } from "@/app/navigation/routes";
import { CountPill, ErrorBox, PageHeader } from "@/components/common";
import { repositoriesBridge } from "@/services/repositories";
import { studioBridge, type StudioPathScope } from "@/services/studio";
import { useStudioInfo, useWorkspaceState } from "@/state";
import { BuildAndVersionsTab } from "./BuildAndVersionsTab";
import { DiagnosticsExportTab } from "./DiagnosticsExportTab";
import { EcosystemHealthTab } from "./EcosystemHealthTab";
import { StorageMigrationTab } from "./StorageMigrationTab";
import { StudioOverview } from "./StudioOverview";
import { StudioReleasesTab } from "./StudioReleasesTab";

type StudioTab =
  | "overview"
  | "build"
  | "health"
  | "storage"
  | "diagnostics"
  | "releases";

export interface StudioPageProps {
  onNavigate: (route: StudioRoute) => void;
  onOpenRepository: (repoId: string) => void;
}

export function StudioPage({
  onNavigate,
  onOpenRepository,
}: StudioPageProps) {
  const { setNotice } = useWorkspaceState();
  const { snapshot, loading, refreshing, error, ensureLoaded, refresh } =
    useStudioInfo();

  const [tab, setTab] = useState<StudioTab>("overview");
  const [actionError, setActionError] = useState("");

  useEffect(() => {
    void ensureLoaded();
  }, [ensureLoaded]);

  const openPath = async (
    scope: StudioPathScope,
    relativePath: string,
    editor: boolean
  ) => {
    setActionError("");
    try {
      await studioBridge.openPath(scope, relativePath, editor);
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

  const warningCount =
    snapshot?.diagnostics.filter(
      d => d.severity === "warning" || d.severity === "error"
    ).length ?? 0;

  return (
    <div className="studio-info-page">
      <PageHeader
        eyebrow="Studio Self-Management"
        title="Pinora Studio."
        description="Embedded build provenance, version alignment, ecosystem health, read-only storage & migration diagnostics, and redacted diagnostic export."
        actions={
          <div className="actions">
            <button
              type="button"
              className="btn"
              disabled={refreshing || loading}
              onClick={() =>
                void refresh({ includeRemote: false, forceRemote: false })
              }
            >
              <RefreshCw
                size={15}
                className={refreshing || loading ? "spin" : ""}
              />
              <span>Refresh local</span>
            </button>
            <button
              type="button"
              className="btn ghost"
              disabled={refreshing || loading}
              onClick={() =>
                void refresh({ includeRemote: true, forceRemote: true })
              }
            >
              <Cloud size={15} />
              <span>Check GitHub</span>
            </button>
            <button
              type="button"
              className="btn ghost"
              onClick={() => onOpenRepository("pinora_studio")}
            >
              <GitBranch size={15} />
              <span>Studio repo</span>
            </button>
            {snapshot?.studio_repo.resolved_local_path && (
              <button
                type="button"
                className="btn ghost"
                onClick={() => void openPath("source", ".", false)}
              >
                <FolderOpen size={15} />
                <span>Source folder</span>
              </button>
            )}
            {snapshot?.studio_repo.remote_url && (
              <button
                type="button"
                className="btn ghost"
                onClick={() => void openGitHub(snapshot.studio_repo.remote_url)}
              >
                <ExternalLink size={15} />
                <span>GitHub</span>
              </button>
            )}
          </div>
        }
      />

      {error && (
        <ErrorBox
          retry={() =>
            void refresh({ includeRemote: false, forceRemote: false })
          }
        >
          <strong>Studio diagnostics unavailable</strong>
          <p>{error}</p>
        </ErrorBox>
      )}

      {actionError && <ErrorBox>{actionError}</ErrorBox>}

      {loading && !snapshot ? (
        <div className="surface studio-panel">
          <p className="muted">Inspecting Studio build metadata and diagnostics…</p>
        </div>
      ) : snapshot ? (
        <>
          <div
            className="workspace-tabs"
            role="tablist"
            aria-label="Studio information sections"
          >
            <button
              type="button"
              role="tab"
              aria-selected={tab === "overview"}
              className={tab === "overview" ? "tab active" : "tab"}
              onClick={() => setTab("overview")}
            >
              <Info size={14} />
              <span>Overview</span>
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={tab === "build"}
              className={tab === "build" ? "tab active" : "tab"}
              onClick={() => setTab("build")}
            >
              <Cpu size={14} />
              <span>Build &amp; Versions</span>
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={tab === "health"}
              className={tab === "health" ? "tab active" : "tab"}
              onClick={() => setTab("health")}
            >
              <HeartPulse size={14} />
              <span>Ecosystem Health</span>
              <CountPill value={snapshot.health.length} label="subsystems" />
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={tab === "storage"}
              className={tab === "storage" ? "tab active" : "tab"}
              onClick={() => setTab("storage")}
            >
              <HardDrive size={14} />
              <span>Storage &amp; Migration</span>
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={tab === "diagnostics"}
              className={tab === "diagnostics" ? "tab active" : "tab"}
              onClick={() => setTab("diagnostics")}
            >
              <FileText size={14} />
              <span>Diagnostics &amp; Export</span>
              {warningCount > 0 && (
                <CountPill value={warningCount} label="warnings" />
              )}
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={tab === "releases"}
              className={tab === "releases" ? "tab active" : "tab"}
              onClick={() => setTab("releases")}
            >
              <Cloud size={14} />
              <span>Releases</span>
            </button>
          </div>

          {tab === "overview" && (
            <StudioOverview
              snapshot={snapshot}
              onSelectTab={setTab}
              onCheckRemote={() =>
                void refresh({ includeRemote: true, forceRemote: true })
              }
              refreshing={refreshing}
            />
          )}

          {tab === "build" && <BuildAndVersionsTab snapshot={snapshot} />}

          {tab === "health" && (
            <EcosystemHealthTab
              items={snapshot.health}
              onNavigate={onNavigate}
              onOpenRepository={onOpenRepository}
            />
          )}

          {tab === "storage" && (
            <StorageMigrationTab
              storage={snapshot.storage}
              onOpenPath={(scope, rel, editor) =>
                void openPath(scope, rel, editor)
              }
            />
          )}

          {tab === "diagnostics" && (
            <DiagnosticsExportTab
              diagnostics={snapshot.diagnostics}
              onNotice={setNotice}
            />
          )}

          {tab === "releases" && (
            <StudioReleasesTab
              releases={snapshot.releases}
              runningVersion={snapshot.build.version}
              repoUrl={snapshot.studio_repo.remote_url}
              refreshing={refreshing}
              onCheckRemote={() =>
                void refresh({ includeRemote: true, forceRemote: true })
              }
              onOpenGitHub={url => void openGitHub(url)}
            />
          )}
        </>
      ) : null}
    </div>
  );
}
