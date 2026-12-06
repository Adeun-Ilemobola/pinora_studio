import { ArrowDownAZ, ArrowRight, Boxes, CircuitBoard, FolderOpen, LayoutGrid, List, Plus, Search, Star } from "lucide-react";
import { useMemo, useState } from "react";
import { emptyMetadata, type Project } from "@/lib/workspace";
import type { WorkspaceController } from "@/lib/use-workspace";
import { CountPill, ErrorBox, StatTile, Status } from "./Primitives";
export function Portfolio({
  controller: c,
  onProject,
  onCreate,
  onImport,
  favoriteOnly,
  group
}: {
  controller: WorkspaceController;
  onProject: (key: string) => void;
  onCreate: () => void;
  onImport: () => void;
  favoriteOnly: boolean;
  group: string;
}) {
  const [search, setSearch] = useState("");
  const [filter, setFilter] = useState("all");
  const [sort, setSort] = useState("name");
  const [actionError, setActionError] = useState("");
  const projects = c.workspace?.projects ?? [];
  const metadata = c.workspace?.store.metadata ?? {};
  const view = c.workspace?.store.settings.view ?? "grid";
  const visible = useMemo(() => projects.filter(p => {
    const meta = metadata[p.key] ?? emptyMetadata();
    return (!favoriteOnly || meta.favorite) && (!group || meta.group === group) && (filter === "all" || (filter === "attention" ? !["ready"].includes(p.status) : p.kind === filter)) && `${p.name} ${p.root} ${meta.tags.join(" ")} ${meta.group}`.toLowerCase().includes(search.toLowerCase());
  }).sort((a, b) => sort === "name" ? a.name.localeCompare(b.name) : Number(metadata[b.key]?.favorite ?? false) - Number(metadata[a.key]?.favorite ?? false) || a.name.localeCompare(b.name)), [projects, metadata, favoriteOnly, group, filter, search, sort]);
  // Presentation-only summary of the projects in the current scope (all, favorites, or one collection).
  const scoped = projects.filter(p => {
    const meta = metadata[p.key] ?? emptyMetadata();
    return (!favoriteOnly || meta.favorite) && (!group || meta.group === group);
  });
  const pinoraCount = scoped.filter(p => p.kind === "pinora").length;
  const favoriteCount = scoped.filter(p => metadata[p.key]?.favorite).length;
  const readyCount = scoped.filter(p => p.status === "ready").length;
  const attentionCount = scoped.length - readyCount;
  const updateView = async (view: "grid" | "list") => {
    if (c.workspace) try {
      await c.settings({
        ...c.workspace.store.settings,
        view
      });
    } catch (e) {
      setActionError(String(e));
    }
  };
  const favorite = async (p: Project) => {
    try {
      const meta = metadata[p.key] ?? emptyMetadata();
      await c.metadata(p.key, {
        ...meta,
        favorite: !meta.favorite
      });
    } catch (e) {
      setActionError(String(e));
    }
  };
  return <div className="portfolio-page">
    <div className="page-heading"><div><span className="eyebrow">YOUR LOCAL WORKSPACE</span><h1>{favoriteOnly ? "The favorites." : group ? group : "Made here. Built next."}</h1><p>A place for your projects, their moving parts, and your next idea.</p></div><div className="actions"><button className="btn" onClick={onImport}><FolderOpen size={16} />Open project</button><button className="btn primary" onClick={onCreate}><Plus size={17} />New project</button></div></div>
    {c.workspace?.registry_error && <ErrorBox retry={() => void c.refresh()}><strong>Registry needs attention</strong><p>{c.workspace.registry_error}</p></ErrorBox>}
    {actionError && <ErrorBox>{actionError}</ErrorBox>}
    <div className="portfolio-layout"><section className="project-library" aria-label="Project library">
      {!c.loading && scoped.length > 0 && <div className="overview-strip" role="group" aria-label="Workspace summary"><div className="count-pills"><CountPill value={pinoraCount} label="Pinora" /><CountPill value={scoped.length - pinoraCount} label={scoped.length - pinoraCount === 1 ? "Local folder" : "Local folders"} /><CountPill value={favoriteCount} label={favoriteCount === 1 ? "Favorite" : "Favorites"} /></div><div className="stat-tiles"><StatTile tone="ok" label="Ready" value={readyCount} /><StatTile tone={attentionCount ? "warn" : "quiet"} label="Needs attention" value={attentionCount} /></div></div>}
      <div className="section-heading"><div className="inline"><h2>{favoriteOnly ? "Favorite projects" : group ? "Project collection" : "All projects"}</h2><span className="count">{projects.length}</span></div><span className="muted tiny">LOCAL FIRST. ALWAYS YOURS.</span></div>
      <div className="library-tools"><div className="search-field"><Search size={16} /><input aria-label="Search projects" placeholder="Find a project, path, or tag…" value={search} onChange={e => setSearch(e.target.value)} /></div><select aria-label="Filter project status" value={filter} onChange={e => setFilter(e.target.value)}><option value="all">All types & states</option><option value="pinora">Pinora projects</option><option value="folder">Local folders</option><option value="attention">Needs attention</option></select><button className="icon-btn" aria-label={sort === "name" ? "Sort favorites first" : "Sort by name"} title={sort === "name" ? "Sort favorites first" : "Sort by name"} onClick={() => setSort(sort === "name" ? "favorites" : "name")}><ArrowDownAZ size={17} /></button><div className="segmented" aria-label="Project view"><button aria-label="Grid view" aria-pressed={view === "grid"} className={view === "grid" ? "selected" : ""} onClick={() => void updateView("grid")}><LayoutGrid size={16} /></button><button aria-label="List view" aria-pressed={view === "list"} className={view === "list" ? "selected" : ""} onClick={() => void updateView("list")}><List size={17} /></button></div></div>
      {c.loading ? <div className="project-grid">{[1, 2, 3, 4].map(n => <div key={n} className="project-skeleton" aria-label="Loading projects" />)}</div> : projects.length === 0 ? <div className="empty-workbench"><WorkbenchDrawing /><span className="eyebrow">EVERY BUILD STARTS SOMEWHERE</span><h2>Your next idea belongs here.</h2><p>Create a connected Pinora project, or bring an existing folder into your workspace.</p><div className="actions"><button className="btn primary" onClick={onCreate}><Plus size={16} />Create your first project</button><button className="btn" onClick={onImport}>Open existing folder<ArrowRight size={15} /></button></div></div> : visible.length === 0 ? <div className="empty-state"><Search size={28} /><h3>No matching projects</h3><p>Try another name, tag, type or collection.</p><button className="btn" onClick={() => {
            setSearch("");
            setFilter("all");
          }}>Clear search and filters</button></div> : <div className={view === "grid" ? "project-grid" : "project-list"}>{visible.map(p => {
            const meta = metadata[p.key] ?? emptyMetadata();
            const latest = c.runs.find(r => r.project_key === p.key);
            return <article className={`project-tile ${p.kind === "pinora" ? "pinora-tile" : "folder-tile"}`} key={p.key}>
          <div className="tile-top"><span className="project-symbol">{p.kind === "pinora" ? <CircuitBoard size={25} strokeWidth={1.5} /> : <FolderOpen size={25} strokeWidth={1.5} />}</span><span className="tile-type">{p.kind === "pinora" ? "PINORA / ESP32" : "LOCAL / FOLDER"}</span><button className={`icon-btn star ${meta.favorite ? "is-favorite" : ""}`} aria-label={`${meta.favorite ? "Unfavorite" : "Favorite"} ${p.name}`} aria-pressed={meta.favorite} onClick={() => void favorite(p)}><Star size={17} fill={meta.favorite ? "currentColor" : "none"} /></button></div>
          <button className="project-open" onClick={() => onProject(p.key)}><h3 title={p.name}>{p.name}</h3><span title={p.root}>{p.root}</span></button>
          <div className="tile-parts">{p.parts.length ? p.parts.map(part => <span key={part.kind} className={part.available ? "detected" : "unknown"}><i />{part.label}</span>) : <span><Boxes size={13} />Local organization</span>}</div>
          <div className="tile-tags">{meta.group && <span>{meta.group}</span>}{meta.tags.slice(0, 3).map(tag => <span key={tag}>#{tag}</span>)}</div>
          <footer><Status value={p.status} /><button className="tile-link" onClick={() => onProject(p.key)} aria-label={`Open ${p.name}`}>Workspace<ArrowRight size={15} /></button></footer>
          {latest && <div className="tile-last-run"><span>{latest.label}</span><Status value={latest.status} /></div>}
        </article>;
          })}</div>}
      <div className="library-caption"><span>{visible.length} {visible.length === 1 ? "project" : "projects"} in view</span><span>Source stays where you put it.</span></div>
    </section><aside className="portfolio-aside"><section className="workbench-note"><span className="eyebrow">THE PINORA WAY</span><h3>One project.<br />Connected parts.</h3><div className="mini-stack"><span><CircuitBoard size={17} />Firmware<i>01</i></span><b>↕</b><span><Boxes size={17} />Shared protocol<i>02</i></span><b>↕</b><span><LayoutGrid size={17} />Desktop app<i>03</i></span></div><p>Explore how your code fits together, then put it to work.</p></section><section className="recent-note"><div className="section-heading"><h3>From the workbench</h3><span className="tiny muted">LOCAL</span></div>{c.runs.length ? c.runs.slice(0, 3).map(op => <div className="recent-summary" key={op.id}><Status value={op.status} /><strong>{op.label}</strong><small>{new Date(op.started).toLocaleDateString(undefined, {
                month: "short",
                day: "numeric"
              })}</small></div>) : <p>Your builds and checks will leave a trail here. Start a workflow from a project workspace.</p>}<div className="note-rule" /><p className="tiny">No account. No cloud dependency.<br />Just your projects and the tools to make them.</p></section></aside></div>
  </div>;
}
function WorkbenchDrawing() {
  return <svg className="workbench-drawing" viewBox="0 0 320 140" fill="none" aria-hidden="true"><path className="drawing-grid" d="M0 120H320M20 0V140M60 0V140M100 0V140M140 0V140M180 0V140M220 0V140M260 0V140M300 0V140M0 40H320M0 80H320" /><path className="drawing-line" d="M87 70H130V40H190V70H235M160 60V104" /><rect x="30" y="44" width="74" height="51" rx="8" /><rect x="124" y="12" width="74" height="51" rx="8" /><rect x="217" y="44" width="74" height="51" rx="8" /><rect x="134" y="98" width="52" height="27" rx="6" /><path className="drawing-line" d="M53 62h28M53 70h16M53 78h22M147 30h28M147 38h16M147 46h22M240 62h28M240 70h16M240 78h22M147 111h26" /><circle cx="160" cy="81" r="4" className="drawing-dot" /></svg>;
}
