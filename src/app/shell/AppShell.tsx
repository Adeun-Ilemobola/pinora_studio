import { X } from "lucide-react";
import {
  lazy,
  Suspense,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { resolveBreadcrumb, type StudioRoute } from "@/app/navigation/routes";
import { useShortcuts } from "@/app/navigation/useShortcuts";
import { ErrorBox, RouteErrorBoundary } from "@/components/common";
import { ActivityDock } from "@/pages/activity/ActivityDock";
import { PortfolioPage } from "@/pages/projects/PortfolioPage";
import { bridge } from "@/services/bridge";
import { useRepositories, useRunnerStatus, useWorkspaceState } from "@/state";
import { CommandPalette } from "./CommandPalette";
import { Sidebar } from "./Sidebar";
import { Topbar } from "./Topbar";

// Route-level code splitting: keep Portfolio landing view eager and lazy-load secondary views & dialogs.
const ActivityPage = lazy(() =>
  import("@/pages/activity/ActivityPage").then(m => ({ default: m.ActivityPage }))
);
const CliPage = lazy(() =>
  import("@/pages/cli/CliPage").then(m => ({ default: m.CliPage }))
);
const CreateProjectDialog = lazy(() =>
  import("@/pages/projects/CreateProjectDialog").then(m => ({
    default: m.CreateProjectDialog,
  }))
);
const ProjectWorkspacePage = lazy(() =>
  import("@/pages/projects/workspace/ProjectWorkspacePage").then(m => ({
    default: m.ProjectWorkspacePage,
  }))
);
const RepositoriesPage = lazy(() =>
  import("@/pages/repositories/RepositoriesPage").then(m => ({
    default: m.RepositoriesPage,
  }))
);
const RepositoryDetailPage = lazy(() =>
  import("@/pages/repositories/RepositoryDetailPage").then(m => ({
    default: m.RepositoryDetailPage,
  }))
);
const SettingsPage = lazy(() =>
  import("@/pages/settings/SettingsPage").then(m => ({ default: m.SettingsPage }))
);
const StudioPage = lazy(() =>
  import("@/pages/studio/StudioPage").then(m => ({ default: m.StudioPage }))
);
const TemplatePage = lazy(() =>
  import("@/pages/template/TemplatePage").then(m => ({ default: m.TemplatePage }))
);

function RouteFallback({ label }: { label: string }) {
  return (
    <div className="surface route-fallback" role="status" aria-live="polite">
      <p className="muted">Loading {label}…</p>
    </div>
  );
}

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
      return <RouteFallback label="repository intelligence" />;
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
  const [createMounted, setCreateMounted] = useState(false);
  const [commandOpen, setCommandOpen] = useState(false);

  const openCreateDialog = useCallback(() => {
    setCreateMounted(true);
    setCreateOpen(true);
  }, []);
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

  const routeBoundaryKey = `${route}:${selectedProjectKey}:${selectedRepoId}:${selectedGroup}`;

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
        onOpenCreate={openCreateDialog}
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

          <RouteErrorBoundary routeKey={routeBoundaryKey}>
            <Suspense fallback={<RouteFallback label={breadcrumb.toLowerCase()} />}>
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
                  onCreate={openCreateDialog}
                  onImport={() => void importProject()}
                  favoriteOnly={route === "favorites"}
                  group={route === "group" ? selectedGroup : ""}
                />
              )}
            </Suspense>
          </RouteErrorBoundary>
        </main>

        <ActivityDock onClick={() => navigate("activity")} />
      </div>

      {createMounted && (
        <Suspense fallback={null}>
          <CreateProjectDialog
            open={createOpen}
            onOpenChange={setCreateOpen}
            onProject={openProject}
            onRun={openRun}
          />
        </Suspense>
      )}

      <CommandPalette
        open={commandOpen}
        onOpenChange={setCommandOpen}
        projects={projects}
        onNavigate={navigate}
        onOpenProject={openProject}
        onOpenCreate={openCreateDialog}
        onImportProject={() => void importProject()}
      />
    </div>
  );
}
