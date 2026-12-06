import { STUDIO_VERSION } from "@/lib/version";
import { useEffect, useState } from "react";
import { ArrowLeft, ArrowRight, Boxes, Check, CheckCheck, CircuitBoard, Code2, ExternalLink, FileCode2, FolderOpen, GitBranch, Hammer, LayoutPanelTop, ListTodo, Network, Play, Plus, Save, Star, Trash2 } from "lucide-react";
import { bridge } from "@/lib/bridge";
import { emptyMetadata, type Metadata, type Project } from "@/lib/workspace";
import type { WorkspaceController } from "@/lib/use-workspace";
import { CopyPath, ErrorBox, Status } from "./Primitives";
export function ProjectWorkspace({
  project: p,
  controller: c,
  onBack,
  onRun
}: {
  project: Project;
  controller: WorkspaceController;
  onBack: () => void;
  onRun: (id: string) => void;
}) {
  const [tab, setTab] = useState("overview");
  const [part, setPart] = useState("firmware");
  const [error, setError] = useState("");
  const meta = c.workspace?.store.metadata[p.key] ?? emptyMetadata();
  const [draft, setDraft] = useState<Metadata>(meta);
  const [dirty, setDirty] = useState(false);
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState(false);
  const [title, setTitle] = useState("");
  const [milestone, setMilestone] = useState("");
  const [sourceSearch, setSourceSearch] = useState("");
  useEffect(() => {
    setDraft(c.workspace?.store.metadata[p.key] ?? emptyMetadata());
    setDirty(false);
    setSaved(false);
  }, [p.key]); // preserve unsaved edits during background discovery refresh
  const update = (patch: Partial<Metadata>) => {
    setDraft(old => ({
      ...old,
      ...patch
    }));
    setDirty(true);
    setSaved(false);
  };
  async function save() {
    setSaving(true);
    setError("");
    try {
      await c.metadata(p.key, draft);
      setDirty(false);
      setSaved(true);
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  }
  async function location(target = "root", editor = false) {
    try {
      await bridge.location(p.key, target, editor);
    } catch (e) {
      setError(String(e));
    }
  }
  async function workflow(action: string) {
    setError("");
    try {
      const op = await c.start({
        action,
        project_key: p.key
      });
      onRun(op.id);
    } catch (e) {
      setError(String(e));
    }
  }
  const selected = p.parts.find(item => item.kind === part) ?? p.parts[0];
  const latest = c.runs.find(r => r.project_key === p.key);
  const favorite = async () => {
    try {
      await c.metadata(p.key, {
        ...meta,
        favorite: !meta.favorite
      });
      setDraft(old => ({
        ...old,
        favorite: !meta.favorite
      }));
    } catch (e) {
      setError(String(e));
    }
  };
  return <div className="project-workspace">
    <button className="back-link" onClick={onBack}><ArrowLeft size={14} />All projects</button>
    <div className="page-heading project-heading"><div className="project-title"><span className="project-symbol large">{p.kind === "pinora" ? <CircuitBoard size={30} /> : <FolderOpen size={30} />}</span><div><span className="eyebrow">{p.kind === "pinora" ? "PINORA PROJECT / ESP32" : "LOCAL PROJECT"}</span><h1 title={p.name}>{p.name}</h1><div className="inline"><Status value={p.status} /><span className="tiny muted">{p.registered ? "CLI registry" : "Studio catalog"}{p.app_version ? ` · app ${p.app_version}` : " · app version unknown"}</span></div></div></div><div className="actions"><button className={`icon-btn ${meta.favorite ? "is-favorite" : ""}`} aria-label={meta.favorite ? "Unfavorite project" : "Favorite project"} onClick={() => void favorite()}><Star size={19} fill={meta.favorite ? "currentColor" : "none"} /></button><button className="btn" onClick={() => void location()}><FolderOpen size={16} />Open folder</button><button className="btn primary" onClick={() => void location("root", true)}><Code2 size={16} />Open in VS Code</button></div></div>
    <CopyPath value={p.root} />
    {error && <ErrorBox>{error}</ErrorBox>}
    {p.status !== "ready" && <div className="attention-note"><Status value={p.status} /><p>{p.diagnostic}</p></div>}
    <nav className="workspace-tabs" aria-label="Project views">{[["overview", Network, "Architecture"], ["sources", FileCode2, "Source families"], ["plan", ListTodo, "Project plan"], ["details", GitBranch, "Identity & origin"]].map(([id, Icon, label]) => {
        const I = Icon as typeof Network;
        return <button key={String(id)} aria-current={tab === id ? "page" : undefined} className={tab === id ? "active" : ""} onClick={() => setTab(String(id))}><I size={16} />{String(label)}{id === "plan" && draft.tasks.length > 0 && <span className="count">{draft.tasks.length}</span>}</button>;
      })}</nav>
    {tab === "overview" && <div className="workspace-columns"><section><div className="section-heading"><div><span className="eyebrow">PROJECT STRUCTURE</span><h2>The parts. And the connections.</h2></div><span className="inspection-label"><i />Filesystem inspected</span></div>
      {p.parts.length ? <div className="architecture-map"><div className="map-grid" /><span className="map-caption">LOCAL ARCHITECTURE · SELECT A PART</span><div className="architecture-nodes">{p.parts.map((item, index) => {
              const Icon = item.kind === "firmware" ? CircuitBoard : item.kind === "ui" ? LayoutPanelTop : Boxes;
              return <div className="node-wrapper" key={item.kind}>{index > 0 && <div className="connection"><span>shared types</span><ArrowRight size={19} /></div>}<button className={`architecture-node ${part === item.kind ? "selected" : ""}`} onClick={() => setPart(item.kind)} aria-pressed={part === item.kind}><span className="node-number">0{index + 1}</span><Icon size={32} strokeWidth={1.35} /><strong>{item.label}</strong><span>{item.kind === "firmware" ? "Rust / ESP-IDF" : item.kind === "ui" ? "Tauri / React" : "Rust / shared contract"}</span><small><i className={item.available ? "found" : "not-found"} />{item.available ? "Manifest detected" : "Manifest not found"}</small></button></div>;
            })}</div><div className="map-footer"><span>Declared relationships · verified locations</span><span>No live device connection</span></div></div> : <div className="empty-state surface"><Network size={30} /><h3>Room for your own architecture.</h3><p>No Pinora metadata was found. Use this folder’s plan and native opening actions; build workflows require a supported adapter.</p></div>}
      {selected && <section className="part-inspector"><div className="between"><div><span className="eyebrow">SELECTED PART</span><h3>{selected.label}</h3></div><button className="btn small" disabled={!selected.available} onClick={() => void location(selected.kind)}><FolderOpen size={14} />Open location</button></div><CopyPath value={selected.path} /><p>{selected.evidence}. {selected.available ? "Manifest present; this does not establish runtime health." : "This part is unavailable at its declared location."}</p></section>}
      {latest && <section className="latest-operation"><div><span className="eyebrow">LAST OPERATION</span><h3>{latest.label}</h3><p>{latest.message}</p></div><div><Status value={latest.status} /><button className="text-button" onClick={() => onRun(latest.id)}>Inspect run<ArrowRight size={14} /></button></div></section>}
    </section><aside className="workflow-panel"><span className="eyebrow">PUT IT TO WORK</span><h2>Project workflows</h2><p>Run through Pinora CLI from this project’s verified root.</p><div className="workflow-list">{[["build", Hammer, "Build firmware", "Compile the ESP32 firmware"], ["check", CheckCheck, "Check project", "Check firmware, protocol and app"], ["test", Check, "Run host tests", "Hardware-free project tests"], ["dev", Play, "Launch development", "Check, install UI dependencies, open app"]].map(([action, Icon, label, detail]) => {
            const I = Icon as typeof Hammer;
            const supported = p.workflows.includes(String(action));
            return <button key={String(action)} className="workflow-button" disabled={!supported || c.busy || !c.ready} title={!supported ? "Required metadata, paths or recipe not detected" : c.busy ? "Another operation owns the serialized runner" : String(detail)} onClick={() => void workflow(String(action))}><I size={20} /><span><strong>{String(label)}</strong><small>{supported ? String(detail) : "Required project recipe not detected"}</small></span><ArrowRight size={16} /></button>;
          })}</div><div className="workflow-footnote"><span className="eyebrow">A NOTE ON HARDWARE</span><p>Source files describe what you can build. Wiring and live device state belong to the generated app. Flashing is not enabled in Studio.</p></div>{c.busy && <div className="attention-note small-note">One operation at a time protects shared build targets. Stop or finish the active run to continue.</div>}</aside></div>}
    {tab === "sources" && <section className="sources-view"><div className="section-heading"><div><span className="eyebrow">AVAILABLE CODE, NOT INSTALLED HARDWARE</span><h2>Source families</h2><p>Known families from the current CLI, checked against this project’s files.</p></div><input aria-label="Search source families" placeholder="Filter sources…" value={sourceSearch} onChange={e => setSourceSearch(e.target.value)} /></div>{p.sources.length ? <div className="source-grid">{p.sources.filter(s => s.name.includes(sourceSearch.toLowerCase())).map(s => <article className="source-card" key={s.name}><div className="between"><CircuitBoard size={22} /><span className={`source-state ${s.available ? "available" : ""}`}>{s.available ? "Files present" : "Files missing"}</span></div><h3>{s.name.replace(/_/g, " ")}</h3><p>{s.declared ? "Declared in ProjectConfig" : "Not declared in ProjectConfig"}{s.ui ? " · firmware + desktop" : " · firmware only"}</p><CopyPath value={s.firmware} />{s.ui && <CopyPath value={s.ui} />}<button className="text-button" disabled={!s.available} onClick={() => void location(s.name, true)}>Open firmware source<ExternalLink size={13} /></button></article>)}</div> : <div className="empty-state"><Boxes size={28} /><h3>No supported source map</h3><p>This project can still use local planning and native opening.</p></div>}</section>}
    {tab === "plan" && <section className="planning-view"><div className="section-heading"><div><span className="eyebrow">LOCAL TO YOUR STUDIO</span><h2>A little clarity for what comes next.</h2><p>Notes and work items stay separate from your project and CLI metadata.</p></div><button className="btn primary" disabled={!dirty || saving} onClick={() => void save()}><Save size={16} />{saving ? "Saving…" : saved ? "Saved" : "Save plan"}</button></div><div className="planning-columns"><section className="surface planning-notes"><label>Project notes<textarea placeholder="Ideas, decisions, useful links, the next thing to try…" value={draft.notes} onChange={e => update({
              notes: e.target.value
            })} maxLength={100000} rows={12} /></label><div className="planning-fields"><label>Collection<input placeholder="e.g. Weekend builds" value={draft.group} maxLength={100} onChange={e => update({
                group: e.target.value
              })} /></label><label>Tags <small>comma separated</small><input placeholder="rust, garden, prototype" value={draft.tags.join(",")} onChange={e => update({
                tags: e.target.value.split(",").slice(0, 30)
              })} /></label></div><p className="tiny muted">{dirty ? "Unsaved changes. Save before leaving this project." : saved ? "Plan saved to Studio on this computer." : "Saved by project identity and location."}</p></section><section className="surface task-board"><div className="between"><h3>Next steps</h3><span className="count">{draft.tasks.filter(t => t.status === "done").length}/{draft.tasks.length}</span></div><form className="new-task" onSubmit={e => {
            e.preventDefault();
            if (!title.trim()) return;
            update({
              tasks: [...draft.tasks, {
                id: crypto.randomUUID(),
                title: title.trim(),
                milestone,
                status: "todo"
              }]
            });
            setTitle("");
            setMilestone("");
          }}><input aria-label="New task title" placeholder="Add something to work on…" value={title} onChange={e => setTitle(e.target.value)} maxLength={500} required /><div className="input-action"><input aria-label="Milestone label" placeholder="Milestone (optional)" value={milestone} onChange={e => setMilestone(e.target.value)} maxLength={100} /><button className="btn" aria-label="Add task" disabled={draft.tasks.length >= 500}><Plus size={17} /></button></div></form>{draft.tasks.length === 0 ? <div className="task-empty"><ListTodo size={26} /><p>Small steps make good projects.<br />Add your first one above.</p></div> : <div className="task-list">{draft.tasks.map(task => <div className={`task-item task-${task.status}`} key={task.id}><button className="task-check" aria-label={`Mark ${task.title} ${task.status === "done" ? "to do" : "done"}`} onClick={() => update({
                tasks: draft.tasks.map(t => t.id === task.id ? {
                  ...t,
                  status: t.status === "done" ? "todo" : "done"
                } : t)
              })}>{task.status === "done" && <Check size={13} />}</button><div><strong>{task.title}</strong>{task.milestone && <small>{task.milestone}</small>}</div><select value={task.status} aria-label={`Status for ${task.title}`} onChange={e => update({
                tasks: draft.tasks.map(t => t.id === task.id ? {
                  ...t,
                  status: e.target.value as "todo" | "doing" | "done"
                } : t)
              })}><option value="todo">To do</option><option value="doing">Doing</option><option value="done">Done</option></select><button className="icon-btn" aria-label={`Remove task ${task.title}`} onClick={() => update({
                tasks: draft.tasks.filter(t => t.id !== task.id)
              })}><Trash2 size={14} /></button></div>)}</div>}</section></div></section>}
    {tab === "details" && <section className="identity-view"><div className="section-heading"><div><span className="eyebrow">IDENTITY & PROVENANCE</span><h2>The source of this project.</h2></div></div><div className="identity-grid"><article className="surface"><h3>Project identity</h3><dl><dt>UUID</dt><dd><CopyPath value={p.id} /></dd><dt>Location</dt><dd><CopyPath value={p.root} /></dd><dt>Association</dt><dd>{p.registered ? "Canonical CLI registry record" : "Studio catalog only — CLI registration unchanged"}</dd><dt>Adapter</dt><dd>{p.kind === "pinora" ? "Pinora ESP32 / inspected metadata" : "Generic folder / organization only"}</dd><dt>Detection</dt><dd>{p.diagnostic}</dd></dl></article><article className="surface"><h3>Template origin</h3><dl><dt>Source</dt><dd>{typeof p.provenance?.source === "string" ? <CopyPath value={p.provenance.source} /> : "Unknown"}</dd><dt>Revision</dt><dd><code>{typeof p.provenance?.revision === "string" ? p.provenance.revision : "Unknown — local generation may have no revision"}</code></dd><dt>Generator CLI</dt><dd>{typeof p.provenance?.cli_version === "string" ? p.provenance.cli_version : "Unknown"}</dd><dt>Application version</dt><dd>{p.app_version ?? "Unknown"} <small className="muted">(UI package manifest)</small></dd><dt>Studio version</dt><dd>{STUDIO_VERSION}</dd></dl></article></div></section>}
  </div>;
}
