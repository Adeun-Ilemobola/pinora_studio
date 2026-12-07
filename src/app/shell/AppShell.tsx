import { X } from "lucide-react";
import { useCallback, useMemo, useState } from "react";
import { resolveBreadcrumb, type StudioRoute } from "@/app/navigation/routes";
import { useShortcuts } from "@/app/navigation/useShortcuts";
import { ErrorBox } from "@/components/common";
import { Activity, ActivityDock } from "@/components/studio/Activity";
import { CreateProject } from "@/components/studio/CreateProject";
import { Portfolio } from "@/components/studio/Portfolio";
import { ProjectWorkspace } from "@/components/studio/ProjectWorkspace";
import { Settings } from "@/components/studio/Settings";
import { useWorkspace } from "@/lib/use-workspace";
import { bridge } from "@/services/bridge";
import { isActive } from "@/services/schemas";
import { useTheme } from "@/theme/useTheme";
import { CommandPalette } from "./CommandPalette";
import { Sidebar } from "./Sidebar";
import { Topbar } from "./Topbar";

export function AppShell() {
  const controller = useWorkspace();
  const [route, setRoute] = useState<StudioRoute>("portfolio");
  const [selectedProjectKey, setSelectedProjectKey] = useState("");
  const [selectedGroup, setSelectedGroup] = useState("");
  const [selectedRunId, setSelectedRunId] = useState("");
  const [createOpen, setCreateOpen] = useState(false);
  const [commandOpen, setCommandOpen] = useState(false);
  const [actionError, setActionError] = useState("");

  useTheme(controller.workspace?.store.settings.theme);

  const projects = controller.workspace?.projects ?? [];
  const metadata = controller.workspace?.store.metadata ?? {};
  const groups = useMemo(
    () =>
      [...new Set(Object.values(metadata).map(item => item.group).filter(Boolean))].sort(),
    [metadata]
  );

  const currentProject = projects.find(project => project.key === selectedProjectKey);
  const activeRun = controller.runs.find(isActive);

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
      await controller.refresh();
      openProject(key);
    } catch (err) {
      setActionError(String(err));
    }
  }, [controller, openProject]);

  useShortcuts({
    onToggleCommandPalette: useCallback(() => setCommandOpen(open => !open), []),
    onNavigate: navigate,
  });

  const breadcrumb = resolveBreadcrumb(route, {
    projectName: currentProject?.name,
    groupName: selectedGroup,
  });

  return (
    <div className="studio-shell">
      <Sidebar
        activeRoute={route}
        activeGroup={selectedGroup}
        projectCount={projects.length}
        groups={groups}
        hasActiveRun={Boolean(activeRun)}
        onNavigate={navigate}
        onSelectGroup={selectGroup}
        onOpenCommand={() => setCommandOpen(true)}
        onOpenCreate={() => setCreateOpen(true)}
      />

      <div className="main-shell">
        <Topbar
          breadcrumb={breadcrumb}
          onRefresh={() => void controller.refresh()}
          onOpenCommand={() => setCommandOpen(true)}
        />

        <main id="main-content" className="main-content">
          {controller.notice && (
            <div className="notice" role="status">
              <span>{controller.notice}</span>
              <button
                type="button"
                className="icon-btn"
                aria-label="Dismiss notice"
                onClick={() => controller.setNotice("")}
              >
                <X size={15} />
              </button>
            </div>
          )}

          {actionError && <ErrorBox>{actionError}</ErrorBox>}

          {controller.error && (
            <ErrorBox retry={() => void controller.refresh()}>
              <strong>Workspace connection needs attention</strong>
              <p>{controller.error}</p>
              <p>Your project and Studio data have not been reset.</p>
            </ErrorBox>
          )}

          {route === "settings" ? (
            <Settings controller={controller} />
          ) : route === "activity" ? (
            <Activity
              controller={controller}
              selected={selectedRunId}
              onSelect={setSelectedRunId}
            />
          ) : route === "project" && currentProject ? (
            <ProjectWorkspace
              key={currentProject.key}
              project={currentProject}
              controller={controller}
              onBack={() => navigate("portfolio")}
              onRun={openRun}
            />
          ) : (
            <Portfolio
              controller={controller}
              onProject={openProject}
              onCreate={() => setCreateOpen(true)}
              onImport={() => void importProject()}
              favoriteOnly={route === "favorites"}
              group={route === "group" ? selectedGroup : ""}
            />
          )}
        </main>

        <ActivityDock
          op={activeRun ?? controller.runs[0]}
          onClick={() => navigate("activity")}
        />
      </div>

      <CreateProject
        open={createOpen}
        onOpenChange={setCreateOpen}
        controller={controller}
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
