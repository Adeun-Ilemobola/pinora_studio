import {
  AlertTriangle,
  Boxes,
  Code2,
  Database,
  ExternalLink,
  FolderOpen,
  GitBranch,
  Layers,
  RefreshCw,
  Settings2,
  Sliders,
  Terminal,
} from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import {
  CountPill,
  ErrorBox,
  PageHeader,
} from "@/components/common";
import {
  cliBridge,
  describeExecutableStatus,
} from "@/services/cli";
import {
  formatTimestamp,
  repositoriesBridge,
} from "@/services/repositories";
import { useCli, useWorkspaceState } from "@/state";
import { CliOverview } from "./CliOverview";
import { CommandCatalog } from "./CommandCatalog";
import { CompatibilityTab } from "./CompatibilityTab";
import { ConfigurationTab } from "./ConfigurationTab";
import { ProvidersTab } from "./ProvidersTab";
import { RegistryTab } from "./RegistryTab";

type CliTab =
  | "overview"
  | "commands"
  | "registry"
  | "providers"
  | "configuration"
  | "compatibility";

export interface CliPageProps {
  onConfigureExecutable: () => void;
  onOpenRepository: (repoId: string) => void;
  onOpenTemplate: () => void;
  onOpenProject: (key: string) => void;
}

export function CliPage({
  onConfigureExecutable,
  onOpenRepository,
  onOpenTemplate,
  onOpenProject,
}: CliPageProps) {
  const { workspace, setNotice } = useWorkspaceState();
  const { snapshot, loading, refreshing, error, ensureLoaded, refresh } =
    useCli();

  const [tab, setTab] = useState<CliTab>("overview");
  const [actionError, setActionError] = useState("");

  useEffect(() => {
    void ensureLoaded();
  }, [ensureLoaded]);

  const knownStudioProjectKeys = useMemo(
    () => new Set((workspace?.projects ?? []).map(p => p.key)),
    [workspace?.projects]
  );

  const openCliPath = async (relativePath: string, editor: boolean) => {
    setActionError("");
    try {
      await cliBridge.openPath(relativePath, editor);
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

  const execBadge = snapshot
    ? describeExecutableStatus(snapshot.executable.status)
    : null;

  const warningCount =
    snapshot?.diagnostics.filter(
      d => d.severity === "warning" || d.severity === "error"
    ).length ?? 0;

  return (
    <div className="cli-page">
      <PageHeader
        eyebrow="Pinora CLI Management"
        title="Pinora CLI."
        description="Read-only inspection of the installed CLI executable, local source checkout, clap command catalog, project registries, source profiles, and Template compatibility."
        actions={
          <div className="actions">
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
              onClick={onConfigureExecutable}
            >
              <Settings2 size={15} />
              Configure executable
            </button>
            <button
              type="button"
              className="btn"
              onClick={() => onOpenRepository("pinora_cli")}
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
            {snapshot?.source.available && (
              <>
                <button
                  type="button"
                  className="btn"
                  onClick={() => void openCliPath(".", false)}
                >
                  <FolderOpen size={15} />
                  Open folder
                </button>
                <button
                  type="button"
                  className="btn primary"
                  onClick={() => void openCliPath(".", true)}
                >
                  <Code2 size={15} />
                  Open in VS Code
                </button>
              </>
            )}
          </div>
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
            Inspecting installed Pinora CLI executable, local source, and
            registries…
          </p>
        </div>
      ) : snapshot ? (
        <>
          <div className="template-context-bar">
            <div className="template-context-meta">
              {execBadge && (
                <span className={`repo-pill tone-${execBadge.tone}`}>
                  Binary: {execBadge.label}
                </span>
              )}
              {snapshot.source.manifest_version && (
                <span className="repo-pill tone-accent">
                  Source v{snapshot.source.manifest_version}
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
              <span className="template-context-item">
                Active profile:{" "}
                <code>
                  {snapshot.configuration.active_profile ?? "none"}
                </code>
              </span>
            </div>
            <span className="tiny muted">
              {snapshot.metrics.from_cache ? "Cached · " : ""}Observed{" "}
              {formatTimestamp(snapshot.observed_at)}
            </span>
          </div>

          <div className="portfolio-summary" style={{ marginBottom: 14 }}>
            <CountPill label="Commands" value={snapshot.commands.length} />
            <CountPill
              label="Registered projects"
              value={snapshot.registry.entries.length}
            />
            <CountPill label="Providers" value={snapshot.providers.length} />
            <CountPill label="Diagnostics" value={warningCount} />
          </div>

          <nav
            className="workspace-tabs"
            role="tablist"
            aria-label="CLI management views"
          >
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
              aria-selected={tab === "commands"}
              className={tab === "commands" ? "active" : ""}
              onClick={() => setTab("commands")}
            >
              <Terminal size={14} />
              Commands
              <span>{snapshot.commands.length}</span>
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={tab === "registry"}
              className={tab === "registry" ? "active" : ""}
              onClick={() => setTab("registry")}
            >
              <Database size={14} />
              Registry
              <span>{snapshot.registry.entries.length}</span>
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={tab === "providers"}
              className={tab === "providers" ? "active" : ""}
              onClick={() => setTab("providers")}
            >
              <Boxes size={14} />
              Providers
              <span>{snapshot.providers.length}</span>
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={tab === "configuration"}
              className={tab === "configuration" ? "active" : ""}
              onClick={() => setTab("configuration")}
            >
              <Sliders size={14} />
              Configuration
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={tab === "compatibility"}
              className={tab === "compatibility" ? "active" : ""}
              onClick={() => setTab("compatibility")}
            >
              <AlertTriangle size={14} />
              Compatibility
              {warningCount > 0 && <span>{warningCount}</span>}
            </button>
          </nav>

          {tab === "overview" && (
            <CliOverview
              snapshot={snapshot}
              onConfigureExecutable={onConfigureExecutable}
              onOpenCliPath={(rel, ed) => void openCliPath(rel, ed)}
              onOpenRepository={() => onOpenRepository("pinora_cli")}
              onOpenTemplate={onOpenTemplate}
              onOpenGitHub={url => void openGitHub(url)}
            />
          )}
          {tab === "commands" && (
            <CommandCatalog
              commands={snapshot.commands}
              onCopied={msg => setNotice(msg)}
            />
          )}
          {tab === "registry" && (
            <RegistryTab
              registry={snapshot.registry}
              knownStudioProjectKeys={knownStudioProjectKeys}
              onOpenProject={onOpenProject}
            />
          )}
          {tab === "providers" && (
            <ProvidersTab
              providers={snapshot.providers}
              onOpenTemplate={onOpenTemplate}
            />
          )}
          {tab === "configuration" && (
            <ConfigurationTab
              configuration={snapshot.configuration}
              onOpenConfig={ed => void openCliPath("@config", ed)}
            />
          )}
          {tab === "compatibility" && (
            <CompatibilityTab
              checks={snapshot.compatibility}
              diagnostics={snapshot.diagnostics}
            />
          )}
        </>
      ) : null}
    </div>
  );
}
