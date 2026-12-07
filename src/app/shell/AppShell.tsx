import { X } from "lucide-react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { resolveBreadcrumb, type StudioRoute } from "@/app/navigation/routes";
import { useShortcuts } from "@/app/navigation/useShortcuts";
import { ErrorBox } from "@/components/common";
import { ActivityDock } from "@/pages/activity/ActivityDock";
import { ActivityPage } from "@/pages/activity/ActivityPage";
import { CliPage } from "@/pages/cli/CliPage";
import { CreateProjectDialog } from "@/pages/projects/CreateProjectDialog";
import { PortfolioPage } from "@/pages/projects/PortfolioPage";
import { ProjectWorkspacePage } from "@/pages/projects/workspace/ProjectWorkspacePage";
import { RepositoriesPage } from "@/pages/repositories/RepositoriesPage";
import { RepositoryDetailPage } from "@/pages/repositories/RepositoryDetailPage";
import { SettingsPage } from "@/pages/settings/SettingsPage";
import { StudioPage } from "@/pages/studio/StudioPage";
import { TemplatePage } from "@/pages/template/TemplatePage";
import { bridge } from "@/services/bridge";
import { useRepositories, useRunnerStatus, useWorkspaceState } from "@/state";
import { CommandPalette } from "./CommandPalette";
import { Sidebar } from "./Sidebar";
import { Topbar } from "./Topbar";

function RepositoryDetailHost({
  repoId,
  onBack,
  onSelectRepository,
}: {
  repoId: string;
  onBack: () => void;
  onSelectRepository: (repoId: string) => void;
}) {
  const { repositories, loading, ensureLoaded } = useRepositories();
  useEffect(() => {
    void ensureLoaded();
  }, [ensureLoaded]);
  const repo = repositories.find(item => item.id === repoId);
  if (!repo) {
    if (loading || repositories.length === 0) {
      return (
        <div className="surface repo-panel">
          <p className="muted">Loading repository intelligence…</p>
        </div>
      );
    }
    return <RepositoriesPage onSelectRepository={onSelectRepository} />;
  }
  return <RepositoryDetailPage key={repo.id} repository={repo} onBack={onBack} />;
}

const REPO_LABELS: Record<string, string> = {
  pinora_template: "Pinora Template",
  pinora_cli: "Pinora CLI",
  pinora_studio: "Pinora Studio",
};

export function AppShell() {
  const { workspace, error, notice, setNotice, refresh } = useWorkspaceState();
  const { busy } = useRunnerStatus();

  const [route, setRoute] = useState<StudioRoute>("portfolio");
  const [selectedProjectKey, setSelectedProjectKey] = useState("");
  const [selectedRepoId, setSelectedRepoId] = useState("");
  const [selectedGroup, setSelectedGroup] = useState("");
  const [selectedRunId, setSelectedRunId] = useState("");
  const [createOpen, setCreateOpen] = useState(false);
  const [commandOpen, setCommandOpen] = useState(false);
  const [actionError, setActionError] = useState("");
  const mainRef = useRef<HTMLElement>(null);

  useEffect(() => {
    mainRef.current?.scrollTo({ top: 0 });
  }, [route, selectedProjectKey, selectedRepoId, selectedGroup]);

  const projects = workspace?.projects ?? [];
  const metadata = workspace?.store.metadata ?? {};
  const groups = useMemo(
    () =>
      [...new Set(Object.values(metadata).map(item => item.group).filter(Boolean))].sort(),
    [metadata]
  );

  const currentProject = projects.find(
    project => project.key === selectedProjectKey
  );

  const navigate = useCallback((nextRoute: StudioRoute) => {
    setRoute(nextRoute);
    setCommandOpen(false);
    setActionError("");
  }, []);

  const openProject = useCallback(
    (key: string) => {
      setSelectedProjectKey(key);
      navigate("project");
    },
    [navigate]
  );

  const openRepository = useCallback(
    (repoId: string) => {
      setSelectedRepoId(repoId);
      navigate("repository");
    },
    [navigate]
  );

  const openRun = useCallback(
    (id: string) => {
      setSelectedRunId(id);
      navigate("activity");
    },
    [navigate]
  );

  const selectGroup = useCallback(
    (groupName: string) => {
      setSelectedGroup(groupName);
      navigate("group");
    },
    [navigate]
  );

  const importProject = useCallback(async () => {
    try {
      const path = await bridge.directory();
      if (!path) {
        return;
      }
      const key = await bridge.import(path);
      await refresh();
      openProject(key);
    } catch (err) {
      setActionError(String(err));
    }
  }, [refresh, openProject]);

  useShortcuts({
    onToggleCommandPalette: useCallback(
      () => setCommandOpen(open => !open),
      []
    ),
    onNavigate: navigate,
  });

  const breadcrumb = resolveBreadcrumb(route, {
    projectName: currentProject?.name,
    groupName: selectedGroup,
    repositoryName: REPO_LABELS[selectedRepoId] ?? (selectedRepoId || undefined),
  });

  return (
    <div className="studio-shell">
      <Sidebar
        activeRoute={route}
        activeGroup={selectedGroup}
        projectCount={projects.length}
        groups={groups}
        hasActiveRun={busy}
        onNavigate={navigate}
        onSelectGroup={selectGroup}
        onOpenCommand={() => setCommandOpen(true)}
        onOpenCreate={() => setCreateOpen(true)}
      />

      <div className="main-shell">
        <Topbar
          breadcrumb={breadcrumb}
          onRefresh={() => void refresh()}
          onOpenCommand={() => setCommandOpen(true)}
        />

        <main id="main-content" className="main-content" ref={mainRef}>
          {notice && (
            <div className="notice" role="status">
              <span>{notice}</span>
              <button
                type="button"
                className="icon-btn"
                aria-label="Dismiss notice"
                onClick={() => setNotice("")}
              >
                <X size={15} />
              </button>
            </div>
          )}

          {actionError && <ErrorBox>{actionError}</ErrorBox>}

          {error && (
            <ErrorBox retry={() => void refresh()}>
              <strong>Workspace connection needs attention</strong>
              <p>{error}</p>
              <p>Your project and Studio data have not been reset.</p>
            </ErrorBox>
          )}

          {route === "settings" ? (
            <SettingsPage />
          ) : route === "studio" ? (
            <StudioPage
              onNavigate={navigate}
              onOpenRepository={openRepository}
            />
          ) : route === "cli" ? (
            <CliPage
              onConfigureExecutable={() => navigate("settings")}
              onOpenRepository={openRepository}
              onOpenTemplate={() => navigate("template")}
              onOpenProject={openProject}
            />
          ) : route === "template" ? (
            <TemplatePage onOpenRepository={openRepository} />
          ) : route === "repositories" ? (
            <RepositoriesPage onSelectRepository={openRepository} />
          ) : route === "repository" && selectedRepoId ? (
            <RepositoryDetailHost
              repoId={selectedRepoId}
              onBack={() => navigate("repositories")}
              onSelectRepository={openRepository}
            />
          ) : route === "activity" ? (
            <ActivityPage
              selected={selectedRunId}
              onSelect={setSelectedRunId}
            />
          ) : route === "project" && currentProject ? (
            <ProjectWorkspacePage
              key={currentProject.key}
              project={currentProject}
              onBack={() => navigate("portfolio")}
              onRun={openRun}
            />
          ) : (
            <PortfolioPage
              onProject={openProject}
              onCreate={() => setCreateOpen(true)}
              onImport={() => void importProject()}
              favoriteOnly={route === "favorites"}
              group={route === "group" ? selectedGroup : ""}
            />
          )}
        </main>

        <ActivityDock onClick={() => navigate("activity")} />
      </div>

      <CreateProjectDialog
        open={createOpen}
        onOpenChange={setCreateOpen}
        onProject={openProject}
        onRun={openRun}
      />

      <CommandPalette
        open={commandOpen}
        onOpenChange={setCommandOpen}
        projects={projects}
        onNavigate={navigate}
        onOpenProject={openProject}
        onOpenCreate={() => setCreateOpen(true)}
        onImportProject={() => void importProject()}
      />
    </div>
  );
}
