import { ArrowRight, FolderOpen, Plus, Search } from "lucide-react";
import { useMemo, useState } from "react";
import {
  CountPill,
  EmptyState,
  ErrorBox,
  PageHeader,
  StatTile,
} from "@/components/common";
import { emptyMetadata, type Project } from "@/services/schemas";
import { matchesPortfolioFilter } from "@/services/projects";
import { useOperations, useWorkspaceState } from "@/state";
import { PortfolioAside } from "./PortfolioAside";
import {
  PortfolioToolbar,
  type PortfolioFilter,
  type PortfolioSort,
} from "./PortfolioToolbar";
import { ProjectCard } from "./ProjectCard";
import { WorkbenchDrawing } from "./WorkbenchDrawing";

export interface PortfolioPageProps {
  onProject: (key: string) => void;
  onCreate: () => void;
  onImport: () => void;
  favoriteOnly: boolean;
  group: string;
}

export function PortfolioPage({
  onProject,
  onCreate,
  onImport,
  favoriteOnly,
  group,
}: PortfolioPageProps) {
  const { workspace, loading, refresh, saveMetadata, saveSettings } =
    useWorkspaceState();
  const { runs } = useOperations();

  const [search, setSearch] = useState("");
  const [filter, setFilter] = useState<PortfolioFilter>("all");
  const [sort, setSort] = useState<PortfolioSort>("name");
  const [actionError, setActionError] = useState("");

  const projects = workspace?.projects ?? [];
  const metadata = workspace?.store.metadata ?? {};
  const view = workspace?.store.settings.view ?? "grid";

  const scopedProjects = useMemo(
    () =>
      projects.filter(project => {
        const meta = metadata[project.key] ?? emptyMetadata();
        return (
          (!favoriteOnly || meta.favorite) &&
          (!group || meta.group === group)
        );
      }),
    [projects, metadata, favoriteOnly, group]
  );

  const visibleProjects = useMemo(() => {
    const query = search.toLowerCase();

    return scopedProjects
      .filter(project => {
        const meta = metadata[project.key] ?? emptyMetadata();
        const matchesFilter = matchesPortfolioFilter(project, filter);
        const providers = Object.values(project.component_providers ?? {}).join(" ");
        const searchable =
          `${project.name} ${project.root} ${project.ui_variant ?? ""} ${providers} ${meta.tags.join(" ")} ${meta.group}`.toLowerCase();
        return matchesFilter && searchable.includes(query);
      })
      .sort((a, b) => {
        if (sort === "name") {
          return a.name.localeCompare(b.name);
        }
        const favoriteDelta =
          Number(metadata[b.key]?.favorite ?? false) -
          Number(metadata[a.key]?.favorite ?? false);
        return favoriteDelta || a.name.localeCompare(b.name);
      });
  }, [scopedProjects, metadata, filter, search, sort]);

  const pinoraCount = scopedProjects.filter(
    project => project.kind === "pinora"
  ).length;
  const modernCount = scopedProjects.filter(
    project => project.schema_version === 2 || project.metadata_format === "v2_composable"
  ).length;
  const gpuiCount = scopedProjects.filter(
    project => project.ui_variant === "gpui" || project.ui_variant === "multi"
  ).length;
  const favoriteCount = scopedProjects.filter(
    project => metadata[project.key]?.favorite
  ).length;
  const readyCount = scopedProjects.filter(
    project => project.status === "ready" && (project.diagnostic_count ?? 0) === 0
  ).length;
  const attentionCount = scopedProjects.length - readyCount;

  const updateView = async (nextView: "grid" | "list") => {
    if (!workspace) {
      return;
    }
    try {
      await saveSettings({
        ...workspace.store.settings,
        view: nextView,
      });
    } catch (err) {
      setActionError(String(err));
    }
  };

  const toggleFavorite = async (project: Project) => {
    try {
      const meta = metadata[project.key] ?? emptyMetadata();
      await saveMetadata(project.key, {
        ...meta,
        favorite: !meta.favorite,
      });
    } catch (err) {
      setActionError(String(err));
    }
  };

  const headingTitle = favoriteOnly
    ? "The favorites."
    : group || "Made here. Built next.";

  const sectionTitle = favoriteOnly
    ? "Favorite projects"
    : group
      ? "Project collection"
      : "All projects";

  return (
    <div className="portfolio-page">
      <PageHeader
        eyebrow="YOUR LOCAL WORKSPACE"
        title={headingTitle}
        description="A place for your projects, their moving parts, and your next idea."
        actions={
          <div className="actions">
            <button type="button" className="btn" onClick={onImport}>
              <FolderOpen size={16} />
              Open project
            </button>
            <button type="button" className="btn primary" onClick={onCreate}>
              <Plus size={17} />
              New project
            </button>
          </div>
        }
      />

      {workspace?.registry_error && (
        <ErrorBox retry={() => void refresh()}>
          <strong>Legacy CLI registry needs attention</strong>
          <p>{workspace.registry_error}</p>
        </ErrorBox>
      )}

      {workspace?.modern_registry_error && (
        <ErrorBox retry={() => void refresh()}>
          <strong>Modern project index (projects.json) needs attention</strong>
          <p>{workspace.modern_registry_error}</p>
        </ErrorBox>
      )}

      {actionError && <ErrorBox>{actionError}</ErrorBox>}

      <div className="portfolio-layout">
        <section className="project-library" aria-label="Project library">
          {!loading && scopedProjects.length > 0 && (
            <div
              className="overview-strip"
              role="group"
              aria-label="Workspace summary"
            >
              <div className="count-pills">
                <CountPill value={pinoraCount} label="Pinora" />
                <CountPill value={modernCount} label="Schema v2" />
                <CountPill value={gpuiCount} label="GPUI" />
                <CountPill
                  value={favoriteCount}
                  label={favoriteCount === 1 ? "Favorite" : "Favorites"}
                />
              </div>
              <div className="stat-tiles">
                <StatTile tone="ok" label="Ready" value={readyCount} />
                <StatTile
                  tone={attentionCount > 0 ? "warn" : "quiet"}
                  label="Needs attention"
                  value={attentionCount}
                />
              </div>
            </div>
          )}

          <div className="section-heading">
            <div className="inline">
              <h2>{sectionTitle}</h2>
              <span className="count">{projects.length}</span>
            </div>
            <span className="muted tiny">LOCAL FIRST. ALWAYS YOURS.</span>
          </div>

          <PortfolioToolbar
            search={search}
            filter={filter}
            sort={sort}
            view={view}
            onSearchChange={setSearch}
            onFilterChange={setFilter}
            onToggleSort={() =>
              setSort(current => (current === "name" ? "favorites" : "name"))
            }
            onViewChange={nextView => void updateView(nextView)}
          />

          {loading ? (
            <div className="project-grid">
              {[1, 2, 3, 4].map(item => (
                <div
                  key={item}
                  className="project-skeleton"
                  aria-label="Loading projects"
                />
              ))}
            </div>
          ) : projects.length === 0 ? (
            <div className="empty-workbench">
              <WorkbenchDrawing />
              <span className="eyebrow">EVERY BUILD STARTS SOMEWHERE</span>
              <h2>Your next idea belongs here.</h2>
              <p>
                Create a connected Pinora project, or bring an existing folder
                into your workspace.
              </p>
              <div className="actions">
                <button
                  type="button"
                  className="btn primary"
                  onClick={onCreate}
                >
                  <Plus size={16} />
                  Create your first project
                </button>
                <button type="button" className="btn" onClick={onImport}>
                  Open existing folder
                  <ArrowRight size={15} />
                </button>
              </div>
            </div>
          ) : visibleProjects.length === 0 ? (
            <EmptyState
              icon={<Search size={28} />}
              title="No matching projects"
              description="Try another name, tag, type or collection."
              action={
                <button
                  type="button"
                  className="btn"
                  onClick={() => {
                    setSearch("");
                    setFilter("all");
                  }}
                >
                  Clear search and filters
                </button>
              }
            />
          ) : (
            <div className={view === "grid" ? "project-grid" : "project-list"}>
              {visibleProjects.map(project => (
                <ProjectCard
                  key={project.key}
                  project={project}
                  metadata={metadata[project.key] ?? emptyMetadata()}
                  latestRun={runs.find(
                    run => run.project_key === project.key
                  )}
                  onOpen={onProject}
                  onToggleFavorite={item => void toggleFavorite(item)}
                />
              ))}
            </div>
          )}

          <div className="library-caption">
            <span>
              {visibleProjects.length}{" "}
              {visibleProjects.length === 1 ? "project" : "projects"} in view
            </span>
            <span>Source stays where you put it.</span>
          </div>
        </section>

        <PortfolioAside runs={runs} />
      </div>
    </div>
  );
}
