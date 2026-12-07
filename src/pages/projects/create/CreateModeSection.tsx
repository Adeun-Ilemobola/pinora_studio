import { FolderOpen, GitBranch, HardDrive, Layers } from "lucide-react";
import type { ProjectCreationOptions } from "@/services/projects";

export type CreationMode = "profile" | "composable" | "local_template";

export interface CreateModeSectionProps {
  mode: CreationMode;
  options: ProjectCreationOptions | null;
  profile: string;
  firmwareSource: string;
  uiSource: string;
  protocolSource: string;
  templatePath: string;
  gitRef: string;
  onModeChange: (mode: CreationMode) => void;
  onProfileChange: (val: string) => void;
  onFirmwareSourceChange: (val: string) => void;
  onUiSourceChange: (val: string) => void;
  onProtocolSourceChange: (val: string) => void;
  onTemplatePathChange: (val: string) => void;
  onGitRefChange: (val: string) => void;
  onPickTemplate: () => void;
}

export function CreateModeSection({
  mode,
  options,
  profile,
  firmwareSource,
  uiSource,
  protocolSource,
  templatePath,
  gitRef,
  onModeChange,
  onProfileChange,
  onFirmwareSourceChange,
  onUiSourceChange,
  onProtocolSourceChange,
  onTemplatePathChange,
  onGitRefChange,
  onPickTemplate,
}: CreateModeSectionProps) {
  const composableSupported = options?.cli_supports_composable ?? false;
  const profiles = options?.profiles ?? [];
  const sources = options?.sources ?? [];

  const fwSources = sources.filter(s => s.provider === "esp_idf_rust");
  const protoSources = sources.filter(s => s.provider === "rust");
  const uiSources = sources.filter(
    s => s.provider === "gpui" || s.provider === "tauri"
  );

  return (
    <div className="create-mode-section">
      <div>
        <span className="field-label">Creation mode</span>
        <div className="source-choice three-col">
          <button
            type="button"
            className={mode === "profile" ? "selected" : ""}
            aria-pressed={mode === "profile"}
            onClick={() => onModeChange("profile")}
          >
            <GitBranch size={17} />
            <span>
              Source profile
              <small>CLI profile · remote or configured</small>
            </span>
          </button>
          <button
            type="button"
            className={mode === "composable" ? "selected" : ""}
            aria-pressed={mode === "composable"}
            onClick={() => onModeChange("composable")}
          >
            <Layers size={17} />
            <span>
              Composable providers
              <small>
                {composableSupported
                  ? "Select named component sources"
                  : "Requires CLI 0.2.0+"}
              </small>
            </span>
          </button>
          <button
            type="button"
            className={mode === "local_template" ? "selected" : ""}
            aria-pressed={mode === "local_template"}
            onClick={() => onModeChange("local_template")}
          >
            <HardDrive size={17} />
            <span>
              Local template
              <small>Offline directory · legacy scaffold</small>
            </span>
          </button>
        </div>
      </div>

      {mode === "profile" && (
        <div className="create-subfields">
          {profiles.length > 0 && composableSupported && (
            <label>
              CLI source profile
              <select
                aria-label="CLI source profile"
                value={profile}
                onChange={e => onProfileChange(e.target.value)}
              >
                <option value="">
                  Active default ({options?.active_profile ?? "default"})
                </option>
                {profiles.map(p => (
                  <option key={p.name} value={p.name}>
                    {p.name}
                    {p.template ? ` — template: ${p.template}` : ""}
                  </option>
                ))}
              </select>
            </label>
          )}
          <label>
            Branch or tag <span className="muted">(optional)</span>
            <input
              aria-label="Branch or tag"
              value={gitRef}
              onChange={event => onGitRefChange(event.target.value)}
              placeholder="main"
            />
          </label>
        </div>
      )}

      {mode === "composable" && (
        <div className="create-subfields">
          {!composableSupported && (
            <div className="attention-note small-note">
              <strong>Modern CLI required:</strong> Composable flags (
              <code>--profile</code>, <code>--firmware</code>, <code>--ui</code>,{" "}
              <code>--protocol</code>) are disabled because the installed CLI
              does not advertise them.
            </div>
          )}

          <label>
            Base profile <span className="muted">(from CLI config.json)</span>
            <select
              aria-label="Base profile"
              value={profile}
              onChange={e => onProfileChange(e.target.value)}
            >
              <option value="">
                Active default ({options?.active_profile ?? "default"})
              </option>
              {profiles.map(p => (
                <option key={p.name} value={p.name}>
                  {p.name}
                </option>
              ))}
            </select>
          </label>

          <div className="provider-select-grid">
            <label>
              Firmware source <span className="muted">(esp_idf_rust)</span>
              <select
                aria-label="Firmware source"
                value={firmwareSource}
                onChange={e => onFirmwareSourceChange(e.target.value)}
              >
                <option value="">Inherit from profile</option>
                {fwSources.map(s => (
                  <option key={s.name} value={s.name}>
                    {s.name} ({s.kind})
                  </option>
                ))}
              </select>
            </label>

            <label>
              Protocol source <span className="muted">(rust)</span>
              <select
                aria-label="Protocol source"
                value={protocolSource}
                onChange={e => onProtocolSourceChange(e.target.value)}
              >
                <option value="">Inherit from profile</option>
                {protoSources.map(s => (
                  <option key={s.name} value={s.name}>
                    {s.name} ({s.kind})
                  </option>
                ))}
              </select>
            </label>

            <label>
              Desktop UI source <span className="muted">(GPUI or Tauri — single slot)</span>
              <select
                aria-label="Desktop UI source"
                value={uiSource}
                onChange={e => onUiSourceChange(e.target.value)}
              >
                <option value="">Inherit from profile</option>
                {uiSources.map(s => (
                  <option key={s.name} value={s.name}>
                    {s.name} ({s.provider} · {s.kind})
                  </option>
                ))}
              </select>
            </label>
          </div>

          {fwSources.length === 0 && uiSources.length === 0 && (
            <p className="muted tiny">
              Only the built-in <code>classic_template</code> source is
              currently defined in CLI <code>config.json</code>. Add named
              component sources via <code>pinora source add</code> to select
              individual GPUI, Tauri, firmware, or protocol overrides here.
            </p>
          )}
        </div>
      )}

      {mode === "local_template" && (
        <div className="create-subfields">
          <label>
            Template directory
            <div className="input-action">
              <input
                aria-label="Template directory"
                value={templatePath}
                onChange={event => onTemplatePathChange(event.target.value)}
                placeholder="Path to a Pinora template"
              />
              <button
                type="button"
                className="btn"
                onClick={onPickTemplate}
                aria-label="Browse template directory"
              >
                <FolderOpen size={16} />
              </button>
            </div>
          </label>
        </div>
      )}
    </div>
  );
}
