import {
  Check,
  FolderOpen,
  LoaderCircle,
  Monitor,
  Moon,
  RefreshCw,
  Save,
  Sun,
} from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import { CopyPath, ErrorBox, PageHeader } from "@/components/common";
import type { WorkspaceController } from "@/lib/use-workspace";
import { bridge } from "@/services/bridge";
import type { Diagnostics, Settings as SettingsModel } from "@/services/schemas";
import { STUDIO_VERSION } from "@/services/version";

const THEME_OPTIONS: readonly {
  id: SettingsModel["theme"];
  icon: typeof Moon;
  label: string;
}[] = [
  { id: "light", icon: Sun, label: "Paper" },
  { id: "dark", icon: Moon, label: "Graphite" },
  { id: "system", icon: Monitor, label: "System" },
];

export interface SettingsPageProps {
  controller: WorkspaceController;
}

export function SettingsPage({ controller }: SettingsPageProps) {
  const [draft, setDraft] = useState<SettingsModel>(
    controller.workspace?.store.settings ?? {
      cli_path: "",
      template_path: "",
      theme: "dark",
      view: "grid",
    }
  );
  const [diagnostics, setDiagnostics] = useState<Diagnostics>();
  const [checking, setChecking] = useState(false);
  const [error, setError] = useState("");
  const [saved, setSaved] = useState(false);

  const runDiagnostics = async () => {
    setChecking(true);
    try {
      setDiagnostics(await bridge.diagnose());
    } catch (err) {
      setError(String(err));
    } finally {
      setChecking(false);
    }
  };

  useEffect(() => {
    void runDiagnostics();
  }, []);

  const handleSave = async (event: FormEvent) => {
    event.preventDefault();
    setError("");
    setSaved(false);
    try {
      await controller.settings(draft);
      setSaved(true);
      await runDiagnostics();
    } catch (err) {
      setError(String(err));
    }
  };

  const browsePath = async (field: "cli_path" | "template_path") => {
    try {
      const selected = await (field === "cli_path"
        ? bridge.executable()
        : bridge.directory());
      if (selected) {
        setDraft(current => ({
          ...current,
          [field]: selected,
        }));
        setSaved(false);
      }
    } catch (err) {
      setError(String(err));
    }
  };

  return (
    <div className="settings-page">
      <PageHeader
        eyebrow="MAKE THE WORKSPACE YOURS"
        title="Tools of the trade."
        description="Local tools, familiar surroundings, and clear diagnostics."
        actions={<span className="version-badge">STUDIO {STUDIO_VERSION}</span>}
      />

      {error && <ErrorBox>{error}</ErrorBox>}

      <div className="settings-layout">
        <form
          className="surface settings-form"
          onSubmit={event => void handleSave(event)}
        >
          <span className="eyebrow">WORKSPACE PREFERENCES</span>
          <h2>Your setup</h2>

          <label>
            Pinora CLI executable
            <div className="input-action">
              <input
                value={draft.cli_path}
                placeholder="Auto-discover pinora"
                onChange={event => {
                  setDraft(current => ({
                    ...current,
                    cli_path: event.target.value,
                  }));
                  setSaved(false);
                }}
              />
              <button
                type="button"
                className="btn"
                aria-label="Browse CLI executable"
                onClick={() => void browsePath("cli_path")}
              >
                <FolderOpen size={16} />
              </button>
            </div>
            <small>
              An absolute native executable path. Leave blank for PATH discovery,
              then the local reference build if present.
            </small>
          </label>

          <label>
            Preferred local template
            <div className="input-action">
              <input
                value={draft.template_path}
                placeholder="Optional directory for local creation"
                onChange={event => {
                  setDraft(current => ({
                    ...current,
                    template_path: event.target.value,
                  }));
                  setSaved(false);
                }}
              />
              <button
                type="button"
                className="btn"
                aria-label="Browse preferred template"
                onClick={() => void browsePath("template_path")}
              >
                <FolderOpen size={16} />
              </button>
            </div>
            <small>
              Used when you choose Local template in the creation form.
            </small>
          </label>

          <div>
            <span className="field-label">Appearance</span>
            <div className="theme-options">
              {THEME_OPTIONS.map(({ id, icon: Icon, label }) => (
                <button
                  type="button"
                  key={id}
                  aria-pressed={draft.theme === id}
                  className={draft.theme === id ? "selected" : ""}
                  onClick={() => {
                    setDraft(current => ({
                      ...current,
                      theme: id,
                    }));
                    setSaved(false);
                  }}
                >
                  <Icon size={20} />
                  <span>{label}</span>
                </button>
              ))}
            </div>
          </div>

          <div className="between">
            <p className="tiny muted">
              {saved ? "Preferences saved." : "Save to apply your preferences."}
            </p>
            <button
              type="submit"
              className="btn primary"
              disabled={controller.busy}
            >
              <Save size={15} />
              Save preferences
            </button>
          </div>
        </form>

        <aside>
          <section className="surface diagnostics">
            <div className="between">
              <div>
                <span className="eyebrow">TOOLCHAIN DIAGNOSTICS</span>
                <h2>Ready to make?</h2>
              </div>
              <button
                type="button"
                className="icon-btn"
                aria-label="Refresh diagnostics"
                disabled={checking}
                onClick={() => void runDiagnostics()}
              >
                <RefreshCw size={17} className={checking ? "spin" : ""} />
              </button>
            </div>

            {checking && (
              <p className="inline">
                <LoaderCircle size={15} className="spin" />
                Checking executable help and version…
              </p>
            )}

            {diagnostics && (
              <>
                <div
                  className={`cli-result ${diagnostics.compatible ? "compatible" : ""}`}
                >
                  <span className="inline">
                    <Check size={16} />
                    <strong>
                      {diagnostics.compatible
                        ? "CLI contract verified"
                        : "CLI needs attention"}
                    </strong>
                  </span>
                  <code>{diagnostics.version}</code>
                  <p>{diagnostics.detail}</p>
                </div>

                {diagnostics.cli_path && (
                  <CopyPath value={diagnostics.cli_path} />
                )}

                <div className="tool-list">
                  {diagnostics.tools.map(tool => (
                    <div key={tool.name}>
                      <span
                        className={`tool-dot ${tool.path ? "found" : "not-found"}`}
                      />
                      <div>
                        <strong>{tool.name}</strong>
                        <p>{tool.detail}</p>
                        <code title={tool.path ?? "Not found on PATH"}>
                          {tool.path ?? "Not found on PATH"}
                        </code>
                      </div>
                    </div>
                  ))}
                </div>
              </>
            )}
          </section>

          <section className="storage-note">
            <span className="eyebrow">TWO STORES. CLEAR BOUNDARIES.</span>
            <h3>Your projects belong to you.</h3>
            <p>
              Pinora CLI owns registration. Studio keeps local plans,
              preferences, catalog associations and run summaries in its own
              versioned store.
            </p>
            <span className="field-label">CLI registry (read only)</span>
            <CopyPath value={controller.workspace?.registry_path ?? "Unknown"} />
            <span className="field-label">
              Studio data (atomic save + backup)
            </span>
            <CopyPath value={controller.workspace?.store_path ?? "Unknown"} />
            <p className="tiny">
              If data is damaged, Studio preserves it and reports the error.
              Close Studio before inspecting its adjacent .bak file.
            </p>
          </section>
        </aside>
      </div>
    </div>
  );
}
