import { useState } from "react";
import { ArrowRight, FolderOpen, GitBranch, HardDrive, LoaderCircle, Plus } from "lucide-react";
import { bridge } from "@/lib/bridge";
import { isActive, nameError } from "@/lib/workspace";
import type { WorkspaceController } from "@/lib/use-workspace";
import { StudioDialog } from "./StudioDialog";
import { ErrorBox, RunProgress, Status } from "./Primitives";
export function CreateProject({
  open,
  onOpenChange,
  controller: c,
  onProject,
  onRun
}: {
  open: boolean;
  onOpenChange: (v: boolean) => void;
  controller: WorkspaceController;
  onProject: (key: string) => void;
  onRun: (id: string) => void;
}) {
  const [name, setName] = useState("");
  const [parent, setParent] = useState("");
  const [source, setSource] = useState<"remote" | "local">("remote");
  const [template, setTemplate] = useState("");
  const [reference, setReference] = useState("");
  const [error, setError] = useState("");
  const [runId, setRunId] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const run = c.runs.find(op => op.id === runId);
  const active = isActive(run) || submitting;
  const destination = `${parent.replace(/[\\/]+$/, "")}${parent.includes("\\") ? "\\" : "/"}${name || "project_name"}`;
  const pick = async (which: "parent" | "template") => {
    try {
      const path = await bridge.directory();
      if (path) {
        if (which === "parent") setParent(path);else setTemplate(path);
      }
    } catch (e) {
      setError(String(e));
    }
  };
  async function create(e: React.FormEvent) {
    e.preventDefault();
    setError("");
    const invalid = nameError(name);
    if (invalid) {
      setError(invalid);
      return;
    }
    if (!parent.trim()) {
      setError("Choose an existing parent directory.");
      return;
    }
    if (source === "local" && !(template || c.workspace?.store.settings.template_path)) {
      setError("Choose a local template directory.");
      return;
    }
    setSubmitting(true);
    try {
      const op = await c.start({
        action: "create",
        name,
        parent,
        ...(source === "local" ? {
          template: template || c.workspace?.store.settings.template_path
        } : {
          reference: reference.trim()
        })
      });
      setRunId(op.id);
    } catch (e) {
      setError(String(e));
    } finally {
      setSubmitting(false);
    }
  }
  async function recover() {
    try {
      const key = await bridge.import(destination);
      await c.refresh();
      onOpenChange(false);
      onProject(key);
    } catch (e) {
      setError(String(e));
    }
  }
  return <StudioDialog open={open} onOpenChange={onOpenChange} title="Make something new." description="A firmware, a desktop app, and a shared language between them." className="create-dialog">
    <form onSubmit={create}>
      <fieldset disabled={active} className="form-fields">
        <label>Project name<input aria-label="Project name" autoFocus placeholder="e.g. garden_controller" value={name} onChange={e => setName(e.target.value)} maxLength={100} aria-invalid={!!name && !!nameError(name)} /><small>3–100 ASCII letters, digits or underscores. Start with a letter.</small></label>
        <label>Parent directory<div className="input-action"><input aria-label="Parent directory" placeholder="Choose where your project will live" value={parent} onChange={e => setParent(e.target.value)} /><button type="button" className="btn" onClick={() => void pick("parent")}><FolderOpen size={16} />Browse</button></div></label>
        <div><span className="field-label">Template source</span><div className="source-choice"><button type="button" className={source === "remote" ? "selected" : ""} aria-pressed={source === "remote"} onClick={() => setSource("remote")}><GitBranch size={18} /><span>Maintained remote<small>GitHub · network required</small></span></button><button type="button" className={source === "local" ? "selected" : ""} aria-pressed={source === "local"} onClick={() => setSource("local")}><HardDrive size={18} /><span>Local template<small>Your source · works offline</small></span></button></div></div>
        {source === "local" ? <label>Template directory<div className="input-action"><input aria-label="Template directory" value={template || c.workspace?.store.settings.template_path || ""} onChange={e => setTemplate(e.target.value)} placeholder="Path to a Pinora template" /><button type="button" className="btn" onClick={() => void pick("template")} aria-label="Browse template directory"><FolderOpen size={16} /></button></div></label> : <label>Branch or tag <span className="muted">(optional)</span><input aria-label="Branch or tag" value={reference} onChange={e => setReference(e.target.value)} placeholder="main" /></label>}
        <div className="destination"><span className="eyebrow">DESTINATION PREVIEW</span><code>{parent ? destination : "Choose a parent directory above"}</code><small>Creates source only. Does not build, flash, or launch the generated app.</small></div>
      </fieldset>
      {error && <ErrorBox>{error}</ErrorBox>}
      {run && <section className="creation-run"><div className="between"><strong>{run.label}</strong><Status value={run.status} /></div><RunProgress op={run} />{!isActive(run) && <p>{run.message}</p>}<div className="actions"><button type="button" className="btn small" onClick={() => {
            onOpenChange(false);
            onRun(run.id);
          }}>Inspect output<ArrowRight size={14} /></button>{!isActive(run) && <button type="button" className="btn small" onClick={() => void recover()}>{run.status === "succeeded" ? "Open project" : "Open retained destination"}</button>}</div></section>}
      <footer className="dialog-footer"><span>{active ? "You can close this dialog. The operation stays in Activity." : "Your project stays on your machine."}</span><button className="btn primary" disabled={c.busy || !c.ready || run?.status === "succeeded"} type="submit">{active ? <LoaderCircle className="spin" size={16} /> : <Plus size={16} />}{active ? "Creating…" : "Create project"}</button></footer>
    </form>
  </StudioDialog>;
}
