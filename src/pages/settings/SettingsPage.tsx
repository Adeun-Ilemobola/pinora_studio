import { isTauri } from "@tauri-apps/api/core";
import {
  AlertTriangle,
  Check,
  FolderOpen,
  LoaderCircle,
  Monitor,
  Moon,
  RefreshCw,
  RotateCcw,
  Save,
  Sun,
} from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import { CopyPath, ErrorBox, PageHeader } from "@/components/common";
import { bridge } from "@/services/bridge";
import type { Diagnostics, Settings as SettingsModel } from "@/services/schemas";
import { STUDIO_VERSION } from "@/services/version";
import {
  areSettingsEqual,
  reconcileSettingsDraft,
  useRunnerStatus,
  useWorkspaceState,
} from "@/state";

const DEFAULT_SETTINGS: SettingsModel = {
  cli_path: "",
  template_path: "",
  theme: "dark",
  view: "grid",
};

const THEME_OPTIONS: readonly {
  id: SettingsModel["theme"];
  icon: typeof Moon;
  label: string;
}[] = [
  { id: "light", icon: Sun, label: "Paper" },
  { id: "dark", icon: Moon, label: "Graphite" },
  { id: "system", icon: Monitor, label: "System" },
];

const CLI_SOURCE_LABELS: Record<string, string> = {
  configured: "Configured in Studio preferences",
  path: "Discovered on system PATH",
  reference_build: "Local workspace build",
  not_found: "Not found",
};

interface LocalDraftState {
  draft: SettingsModel;
  baseline: SettingsModel | null;
  dirty: boolean;
  conflict: boolean;
}

export function SettingsPage() {
  const { workspace, capabilities, saveSettings } = useWorkspaceState();
  const { busy } = useRunnerStatus();

  const persisted = workspace?.store.settings;

  const [draftState, setDraftState] = useState<LocalDraftState>(() => ({
    draft: persisted ? { ...persisted } : { ...DEFAULT_SETTINGS },
    baseline: persisted ? { ...persisted } : null,
    dirty: false,
    conflict: false,
  }));
  const [diagnostics, setDiagnostics] = useState<Diagnostics>();
  const [checking, setChecking] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState("");
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    if (!persisted) {
      return;
    }
    setDraftState(current =>
      reconcileSettingsDraft({
        draft: current.draft,
        baseline: current.baseline,
        persisted,
        dirty: current.dirty,
      })
    );
  }, [persisted]);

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
    if (isTauri()) {
      void runDiagnostics();
    }
  }, []);

  const updateDraft = (patch: Partial<SettingsModel>) => {
    setDraftState(current => {
      const nextDraft: SettingsModel = { ...current.draft, ...patch };
      const dirty = current.baseline
        ? !areSettingsEqual(nextDraft, current.baseline)
        : true;
      return {
        ...current,
        draft: nextDraft,
        dirty,
      };
    });
    setSaved(false);
  };

  const resetDraft = () => {
    const target = persisted ?? draftState.baseline ?? DEFAULT_SETTINGS;
    setDraftState({
      draft: { ...target },
      baseline: persisted ? { ...persisted } : draftState.baseline,
      dirty: false,
      conflict: false,
    });
    setError("");
    setSaved(false);
  };

  const dismissConflict = () => {
    setDraftState(current => ({
      ...current,
      conflict: false,
    }));
  };

  const handleSave = async (event: FormEvent) => {
    event.preventDefault();
    setError("");
    setSaved(false);
    setSaving(true);
    try {
      await saveSettings(draftState.draft);
      setDraftState(current => ({
        draft: { ...current.draft },
        baseline: { ...current.draft },
        dirty: false,
        conflict: false,
      }));
      setSaved(true);
      await runDiagnostics();
    } catch (err) {
      setError(String(err));
    } finally {
      setSaving(false);
    }
  };

  const browsePath = async (field: "cli_path" | "template_path") => {
    try {
      const selected = await (field === "cli_path"
        ? bridge.executable(capabilities.platform)
        : bridge.directory());
      if (selected) {
        updateDraft({ [field]: selected });
      }
    } catch (err) {
      setError(String(err));
    }
  };

  const { draft, dirty, conflict } = draftState;
  const cliSourceLabel = diagnostics?.cli_source
    ? (CLI_SOURCE_LABELS[diagnostics.cli_source] ?? diagnostics.cli_source)
    : null;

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

          {conflict && (
            <div className="settings-conflict" role="alert">
              <AlertTriangle size={16} />
              <div>
                <strong>Saved settings changed outside this form</strong>
                <p>
                  Your unsaved edits were preserved. Reload the saved settings
                  or keep your edits and save to overwrite.
                </p>
                <div className="actions">
                  <button
                    type="button"
                    className="btn small"
                    onClick={resetDraft}
                  >
                    Reload saved
                  </button>
                  <button
                    type="button"
                    className="btn small"
                    onClick={dismissConflict}
                  >
                    Keep my edits
                  </button>
                </div>
              </div>
            </div>
          )}

          <label>
            Pinora CLI executable
            <div className="input-action">
              <input
                value={draft.cli_path}
                placeholder={
                  capabilities.platform === "windows"
                    ? "Auto-discover pinora.exe"
                    : "Auto-discover pinora"
                }
                onChange={event =>
                  updateDraft({ cli_path: event.target.value })
                }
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
              An absolute native executable path. Leave blank for PATH
              discovery, then the local reference build if present.
            </small>
          </label>

          <label>
            Preferred local template
            <div className="input-action">
              <input
                value={draft.template_path}
                placeholder="Optional directory for local creation"
                onChange={event =>
                  updateDraft({ template_path: event.target.value })
                }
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
                  onClick={() => updateDraft({ theme: id })}
                >
                  <Icon size={20} />
                  <span>{label}</span>
                </button>
              ))}
            </div>
          </div>

          <div className="between settings-actions">
            <p className="tiny muted">
              {saving
                ? "Saving preferences…"
                : dirty
                  ? "Unsaved preference changes."
                  : saved
                    ? "Preferences saved."
                    : "Preferences are up to date."}
            </p>
            <div className="actions">
              {dirty && (
                <button
                  type="button"
                  className="btn"
                  disabled={saving}
                  onClick={resetDraft}
                >
                  <RotateCcw size={14} />
                  Reset
                </button>
              )}
              <button
                type="submit"
                className="btn primary"
                disabled={!dirty || saving || busy}
              >
                <Save size={15} />
                Save preferences
              </button>
            </div>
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
                  {cliSourceLabel && (
                    <span className="tiny muted">Source: {cliSourceLabel}</span>
                  )}
                  <p>{diagnostics.detail}</p>
                  {diagnostics.outdated_cli && (
                    <p className="tiny">
                      Detected an older Pinora CLI build without current
                      structured-progress support.
                    </p>
                  )}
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
            <CopyPath value={workspace?.registry_path ?? "Unknown"} />
            <span className="field-label">
              Studio data (atomic save + backup)
            </span>
            <CopyPath value={workspace?.store_path ?? "Unknown"} />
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
