import { Code2, FolderOpen } from "lucide-react";
import { CopyPath } from "@/components/common";
import type { CliConfigurationInfo } from "@/services/cli";

export interface ConfigurationTabProps {
  configuration: CliConfigurationInfo;
  onOpenConfig: (editor: boolean) => void;
}

export function ConfigurationTab({
  configuration,
  onOpenConfig,
}: ConfigurationTabProps) {
  const statusTone =
    configuration.status === "valid"
      ? "ok"
      : configuration.status === "using_defaults"
        ? "accent"
        : "error";

  return (
    <section>
      <div className="surface repo-panel">
        <div className="repo-toolbar" style={{ marginBottom: 10 }}>
          <div>
            <span className="eyebrow">Versioned global CLI settings</span>
            <h3 style={{ marginBottom: 0 }}>config.json</h3>
          </div>
          <div className="actions">
            <span className={`repo-pill tone-${statusTone}`}>
              {configuration.status === "using_defaults"
                ? "Using built-in defaults"
                : configuration.status}
            </span>
            {configuration.openable && (
              <>
                <button
                  type="button"
                  className="btn small"
                  onClick={() => onOpenConfig(false)}
                >
                  <FolderOpen size={13} />
                  Folder
                </button>
                <button
                  type="button"
                  className="btn small"
                  onClick={() => onOpenConfig(true)}
                >
                  <Code2 size={13} />
                  Open in VS Code
                </button>
              </>
            )}
          </div>
        </div>

        {configuration.error && (
          <p className="tiny" style={{ color: "var(--error)", marginBottom: 10 }}>
            {configuration.error}
          </p>
        )}

        <dl>
          <dt>Path</dt>
          <dd>
            <CopyPath value={configuration.path} />
          </dd>
          <dt>PINORA_HOME</dt>
          <dd>
            <code>
              {configuration.pinora_home_override ??
                "Not set (resolves under ~/.pinora)"}
            </code>
          </dd>
          <dt>Schema version</dt>
          <dd>{configuration.schema_version ?? "Unavailable"}</dd>
          <dt>Active profile</dt>
          <dd>
            <code>{configuration.active_profile ?? "None"}</code>
          </dd>
          <dt>Module locations</dt>
          <dd>{configuration.module_locations_count}</dd>
          <dt>Workflow defaults</dt>
          <dd>
            {Object.keys(configuration.defaults).length === 0 ? (
              <span className="muted">None set</span>
            ) : (
              <div className="template-tag-list">
                {Object.entries(configuration.defaults).map(([k, v]) => (
                  <span key={k} className="template-chip">
                    {k} = {v}
                  </span>
                ))}
              </div>
            )}
          </dd>
          <dt>Output preferences</dt>
          <dd>
            {Object.keys(configuration.output_preferences).length === 0 ? (
              <span className="muted">None set</span>
            ) : (
              <div className="template-tag-list">
                {Object.entries(configuration.output_preferences).map(([k, v]) => (
                  <span key={k} className="template-chip">
                    {k} = {v}
                  </span>
                ))}
              </div>
            )}
          </dd>
        </dl>
      </div>

      <div className="template-grid-2" style={{ marginTop: 14 }}>
        <div className="surface repo-panel">
          <span className="eyebrow">Source selection profiles</span>
          <h3>Profiles ({configuration.profiles.length})</h3>
          <div className="repo-list-table">
            {configuration.profiles.map(profile => (
              <div key={profile.name} className="repo-row">
                <div className="repo-row-main">
                  <strong>{profile.name}</strong>
                  <p>
                    {[
                      profile.template && `template=${profile.template}`,
                      profile.firmware && `firmware=${profile.firmware}`,
                      profile.ui && `ui=${profile.ui}`,
                      profile.protocol && `protocol=${profile.protocol}`,
                    ]
                      .filter(Boolean)
                      .join(" · ") || "No sources assigned"}
                  </p>
                </div>
                {profile.is_active && (
                  <span className="repo-pill tone-ok">Active</span>
                )}
              </div>
            ))}
          </div>
        </div>

        <div className="surface repo-panel">
          <span className="eyebrow">Named sources (sanitized)</span>
          <h3>Sources ({configuration.sources.length})</h3>
          <div className="repo-list-table">
            {configuration.sources.map(src => (
              <div key={src.name} className="repo-row">
                <div className="repo-row-main">
                  <strong>{src.name}</strong>
                  <p>
                    <code>{src.location}</code>
                  </p>
                  <p className="tiny muted">
                    provider: <code>{src.provider}</code>
                    {src.reference ? ` · ref: ${src.reference}` : ""}
                    {src.commit ? ` · commit: ${src.commit.slice(0, 7)}` : ""}
                    {src.subdirectory ? ` · subdir: ${src.subdirectory}` : ""}
                  </p>
                </div>
                <span className="repo-pill">{src.kind}</span>
              </div>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}
