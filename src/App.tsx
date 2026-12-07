import { STUDIO_VERSION } from "@/lib/version";
import { useEffect, useState } from "react";
import { Activity as ActivityIcon, ArrowRight, Command, FolderOpen, Folders, Layers3, Leaf, Plus, RefreshCw, Search, Settings2, Star, X } from "lucide-react";
import { useWorkspace } from "./lib/use-workspace";
import { bridge } from "./lib/bridge";
import { isActive } from "./lib/workspace";
import { Portfolio } from "./components/studio/Portfolio";
import { ProjectWorkspace } from "./components/studio/ProjectWorkspace";
import { Activity, ActivityDock } from "./components/studio/Activity";
import { Settings } from "./components/studio/Settings";
import { CreateProject } from "./components/studio/CreateProject";
import { StudioDialog } from "./components/studio/StudioDialog";
import { ErrorBox } from "./components/studio/Primitives";
import "./styles/index.css";
type Page = "portfolio" | "favorites" | "project" | "activity" | "settings" | "group";
export default function App() {
  const c = useWorkspace();
  const [page, setPage] = useState<Page>("portfolio");
  const [selected, setSelected] = useState("");
  const [group, setGroup] = useState("");
  const [create, setCreate] = useState(false);
  const [command, setCommand] = useState(false);
  const [query, setQuery] = useState("");
  const [run, setRun] = useState("");
  const [actionError, setActionError] = useState("");
  const projects = c.workspace?.projects ?? [];
  const meta = c.workspace?.store.metadata ?? {};
  const groups = [...new Set(Object.values(meta).map(m => m.group).filter(Boolean))].sort();
  const current = projects.find(p => p.key === selected);
  const active = c.runs.find(isActive);
  const navigate = (page: Page) => {
    setPage(page);
    setCommand(false);
    setActionError("");
  };
  const openProject = (key: string) => {
    setSelected(key);
    navigate("project");
  };
  const openRun = (id: string) => {
    setRun(id);
    navigate("activity");
  };
  async function importProject() {
    try {
      const path = await bridge.directory();
      if (!path) return;
      const key = await bridge.import(path);
      await c.refresh();
      openProject(key);
    } catch (e) {
      setActionError(String(e));
    }
  }
  useEffect(() => {
    const theme = c.workspace?.store.settings.theme ?? "dark";
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      document.documentElement.classList.toggle("dark", theme === "dark" || theme === "system" && media.matches);
      document.documentElement.style.colorScheme = theme === "system" ? media.matches ? "dark" : "light" : theme;
    };
    apply();
    media.addEventListener("change", apply);
    return () => media.removeEventListener("change", apply);
  }, [c.workspace?.store.settings.theme]);
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setCommand(old => !old);
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, []);
  return <div className="studio-shell">
    <aside className="sidebar"><button className="brand" onClick={() => navigate("portfolio")} aria-label="Pinora Studio home"><span className="brand-mark"><Leaf size={24} strokeWidth={1.7} /></span><span>pinora<span className="brand-sub">STUDIO</span></span></button>
      <button className="command-trigger" onClick={() => setCommand(true)}><Search size={16} /><span>Find your way…</span><kbd>Ctrl K</kbd></button>
      <div className="nav-section-label">WORKSPACE</div><nav className="main-nav" aria-label="Main navigation"><button className={page === "portfolio" || page === "project" ? "active" : ""} onClick={() => navigate("portfolio")}><Folders size={18} /><span>Projects</span><span className="nav-count">{projects.length}</span></button><button className={page === "favorites" ? "active" : ""} onClick={() => navigate("favorites")}><Star size={18} /><span>Favorites</span></button><button className={page === "activity" ? "active" : ""} onClick={() => navigate("activity")}><ActivityIcon size={18} /><span>Activity</span>{active && <i className="busy-dot" />}</button></nav>
      <div className="nav-section-label collections-label">COLLECTIONS<span>{groups.length}</span></div><nav className="collection-nav" aria-label="Project collections">{groups.length ? groups.map(name => <button key={name} className={page === "group" && group === name ? "active" : ""} onClick={() => {
          setGroup(name);
          navigate("group");
        }}><span className="collection-marker" /><span title={name}>{name}</span></button>) : <p>Give a project a collection<br />in its project plan.</p>}</nav>
      <div className="sidebar-bottom"><div className="sidebar-invitation"><span className="sidebar-plus">+</span><p>Have an idea?<br /><strong>Give it a workspace.</strong></p><button className="text-button" onClick={() => setCreate(true)}>Start something<ArrowRight size={14} /></button></div><button className={`settings-nav ${page === "settings" ? "active" : ""}`} onClick={() => navigate("settings")}><Settings2 size={17} /><span>Settings & tools</span></button><div className="sidebar-footer"><span className="local-dot" />Local workspace<span>v{STUDIO_VERSION}</span></div></div>
    </aside>
    <div className="main-shell"><header className="topbar"><div className="breadcrumbs"><Layers3 size={16} /><span>Workspace</span><span className="crumb-slash">/</span><strong>{page === "project" ? current?.name ?? "Project" : page === "group" ? group : page === "settings" ? "Settings & tools" : page[0].toUpperCase() + page.slice(1)}</strong></div><div className="inline"><button className="icon-btn" aria-label="Refresh workspace" title="Refresh workspace" onClick={() => void c.refresh()}><RefreshCw size={16} /></button><span className="topbar-local"><span className="local-dot" />On this computer</span><button className="icon-btn" aria-label="Open command search" onClick={() => setCommand(true)}><Command size={17} /></button></div></header>
      <main id="main-content" className="main-content">{c.notice && <div className="notice" role="status"><span>{c.notice}</span><button className="icon-btn" aria-label="Dismiss notice" onClick={() => c.setNotice("")}><X size={15} /></button></div>}{actionError && <ErrorBox>{actionError}</ErrorBox>}{c.error && <ErrorBox retry={() => void c.refresh()}><strong>Workspace connection needs attention</strong><p>{c.error}</p><p>Your project and Studio data have not been reset.</p></ErrorBox>}
      {page === "settings" ? <Settings controller={c} /> : page === "activity" ? <Activity controller={c} selected={run} onSelect={setRun} /> : page === "project" && current ? <ProjectWorkspace key={current.key} project={current} controller={c} onBack={() => navigate("portfolio")} onRun={openRun} /> : <Portfolio controller={c} onProject={openProject} onCreate={() => setCreate(true)} onImport={() => void importProject()} favoriteOnly={page === "favorites"} group={page === "group" ? group : ""} />}</main>
      <ActivityDock op={active ?? c.runs[0]} onClick={() => navigate("activity")} />
    </div>
    <CreateProject open={create} onOpenChange={setCreate} controller={c} onProject={openProject} onRun={openRun} />
    <StudioDialog open={command} onOpenChange={setCommand} title="Find your way." description="Jump to a project, open a view, or start something new." className="command-dialog"><div className="search-field"><Search size={18} /><input aria-label="Command search" autoFocus placeholder="Search projects and actions…" value={query} onChange={e => setQuery(e.target.value)} /></div><div className="command-results">{[["New project", Plus, () => {
          setCommand(false);
          setCreate(true);
        }], ["Open existing folder", FolderOpen, () => {
          setCommand(false);
          void importProject();
        }], ["All projects", Folders, () => navigate("portfolio")], ["Activity", ActivityIcon, () => navigate("activity")], ["Settings & tools", Settings2, () => navigate("settings")]].filter(([label]) => String(label).toLowerCase().includes(query.toLowerCase())).map(([label, Icon, action]) => {
          const I = Icon as typeof Plus;
          return <button key={String(label)} onClick={action as () => void}><I size={17} /><span>{String(label)}</span><ArrowRight size={14} /></button>;
        })}{projects.filter(p => `${p.name} ${p.root}`.toLowerCase().includes(query.toLowerCase())).map(p => <button key={p.key} onClick={() => openProject(p.key)}><FolderOpen size={17} /><span><strong>{p.name}</strong><small>{p.root}</small></span><ArrowRight size={14} /></button>)}</div><footer><kbd>Tab</kbd> to navigate <kbd>Enter</kbd> to open <kbd>Esc</kbd> to close</footer></StudioDialog>
  </div>;
}
