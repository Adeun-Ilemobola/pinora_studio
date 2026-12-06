import { STUDIO_VERSION } from "@/lib/version";
import { useEffect, useState } from "react";
import { Check, FolderOpen, LoaderCircle, Monitor, Moon, RefreshCw, Save, Sun } from "lucide-react";
import { bridge } from "@/lib/bridge";
import type { Diagnostics, Settings as SettingsModel } from "@/lib/workspace";
import type { WorkspaceController } from "@/lib/use-workspace";
import { CopyPath, ErrorBox } from "./Primitives";
export function Settings({
  controller: c
}: {
  controller: WorkspaceController;
}) {
  const [draft, setDraft] = useState<SettingsModel>(c.workspace?.store.settings ?? {
    cli_path: "",
    template_path: "",
    theme: "dark",
    view: "grid"
  });
  const [diagnostics, setDiagnostics] = useState<Diagnostics>();
  const [checking, setChecking] = useState(false);
  const [error, setError] = useState("");
  const [saved, setSaved] = useState(false);
  const check = async () => {
    setChecking(true);
    try {
      setDiagnostics(await bridge.diagnose());
    } catch (e) {
      setError(String(e));
    } finally {
      setChecking(false);
    }
  };
  useEffect(() => {
    void check();
  }, []);
  async function save(e: React.FormEvent) {
    e.preventDefault();
    setError("");
    setSaved(false);
    try {
      await c.settings(draft);
      setSaved(true);
      await check();
    } catch (e) {
      setError(String(e));
    }
  }
  async function browse(kind: "cli_path" | "template_path") {
    try {
      const selected = await (kind === "cli_path" ? bridge.executable() : bridge.directory());
      if (selected) {
        setDraft(old => ({
          ...old,
          [kind]: selected
        }));
        setSaved(false);
      }
    } catch (e) {
      setError(String(e));
    }
  }
  return <div className="settings-page"><div className="page-heading"><div><span className="eyebrow">MAKE THE WORKSPACE YOURS</span><h1>Tools of the trade.</h1><p>Local tools, familiar surroundings, and clear diagnostics.</p></div><span className="version-badge">STUDIO {STUDIO_VERSION}</span></div>{error && <ErrorBox>{error}</ErrorBox>}<div className="settings-layout"><form className="surface settings-form" onSubmit={save}><span className="eyebrow">WORKSPACE PREFERENCES</span><h2>Your setup</h2><label>Pinora CLI executable<div className="input-action"><input value={draft.cli_path} placeholder="Auto-discover pinora.exe" onChange={e => {
              setDraft({
                ...draft,
                cli_path: e.target.value
              });
              setSaved(false);
            }} /><button type="button" className="btn" aria-label="Browse CLI executable" onClick={() => void browse("cli_path")}><FolderOpen size={16} /></button></div><small>An absolute native executable path. Leave blank for PATH discovery, then the local reference build if present.</small></label><label>Preferred local template<div className="input-action"><input value={draft.template_path} placeholder="Optional directory for local creation" onChange={e => {
              setDraft({
                ...draft,
                template_path: e.target.value
              });
              setSaved(false);
            }} /><button type="button" className="btn" aria-label="Browse preferred template" onClick={() => void browse("template_path")}><FolderOpen size={16} /></button></div><small>Used when you choose Local template in the creation form.</small></label><div><span className="field-label">Appearance</span><div className="theme-options">{[["light", Sun, "Paper"], ["dark", Moon, "Graphite"], ["system", Monitor, "System"]].map(([theme, Icon, label]) => {
              const I = Icon as typeof Moon;
              return <button type="button" key={String(theme)} aria-pressed={draft.theme === theme} className={draft.theme === theme ? "selected" : ""} onClick={() => {
                setDraft({
                  ...draft,
                  theme: theme as SettingsModel["theme"]
                });
                setSaved(false);
              }}><I size={20} /><span>{String(label)}</span></button>;
            })}</div></div><div className="between"><p className="tiny muted">{saved ? "Preferences saved." : "Save to apply your preferences."}</p><button className="btn primary" disabled={c.busy}><Save size={15} />Save preferences</button></div></form><aside><section className="surface diagnostics"><div className="between"><div><span className="eyebrow">TOOLCHAIN DIAGNOSTICS</span><h2>Ready to make?</h2></div><button className="icon-btn" aria-label="Refresh diagnostics" disabled={checking} onClick={() => void check()}><RefreshCw size={17} className={checking ? "spin" : ""} /></button></div>{checking && <p className="inline"><LoaderCircle size={15} className="spin" />Checking executable help and version…</p>}{diagnostics && <><div className={`cli-result ${diagnostics.compatible ? "compatible" : ""}`}><span className="inline"><Check size={16} /><strong>{diagnostics.compatible ? "CLI contract verified" : "CLI needs attention"}</strong></span><code>{diagnostics.version}</code><p>{diagnostics.detail}</p></div>{diagnostics.cli_path && <CopyPath value={diagnostics.cli_path} />}<div className="tool-list">{diagnostics.tools.map(tool => <div key={tool.name}><span className={`tool-dot ${tool.path ? "found" : "not-found"}`} /><div><strong>{tool.name}</strong><p>{tool.detail}</p><code title={tool.path ?? "Not found on PATH"}>{tool.path ?? "Not found on PATH"}</code></div></div>)}</div></>}</section><section className="storage-note"><span className="eyebrow">TWO STORES. CLEAR BOUNDARIES.</span><h3>Your projects belong to you.</h3><p>Pinora CLI owns registration. Studio keeps local plans, preferences, catalog associations and run summaries in its own versioned store.</p><span className="field-label">CLI registry (read only)</span><CopyPath value={c.workspace?.registry_path ?? "Unknown"} /><span className="field-label">Studio data (atomic save + backup)</span><CopyPath value={c.workspace?.store_path ?? "Unknown"} /><p className="tiny">If data is damaged, Studio preserves it and reports the error. Close Studio before inspecting its adjacent .bak file.</p></section></aside></div></div>;
}
