import { Code2, FolderOpen } from "lucide-react";
import type { TemplateWorkspaceSnapshot } from "@/services/template";

export interface ConfigurationTabProps {
  snapshot: TemplateWorkspaceSnapshot;
  onOpenPath: (relativePath: string, editor: boolean) => void;
}

export function ConfigurationTab({
  snapshot,
  onOpenPath,
}: ConfigurationTabProps) {
  const { manifest, configs } = snapshot;
  const manifestTone =
    manifest.status === "valid"
      ? "ok"
      : manifest.status === "invalid"
        ? "error"
        : "warn";

  return (
    <section>
      <div className="surface repo-panel">
        <div className="repo-toolbar" style={{ marginBottom: 10 }}>
          <div>
            <span className="eyebrow">Root Template manifest</span>
            <h3 style={{ marginBottom: 0 }}>pinora.toml</h3>
          </div>
          <div className="actions">
            <span className={`repo-pill tone-${manifestTone}`}>
              {manifest.status === "valid"
                ? "Valid TOML"
                : manifest.status === "invalid"
                  ? "Invalid TOML"
                  : "Missing"}
            </span>
            {manifest.status !== "missing" && (
              <button
                type="button"
                className="btn small"
                onClick={() => onOpenPath(manifest.relative_path, true)}
              >
                <Code2 size={13} />
                Open in VS Code
              </button>
            )}
          </div>
        </div>

        {manifest.error && (
          <p className="tiny" style={{ color: "var(--error)", marginBottom: 10 }}>
            Parse error: {manifest.error}
          </p>
        )}

        <dl>
          <dt>Schema version</dt>
          <dd>{manifest.schema_version ?? "Unavailable"}</dd>
          <dt>Project name</dt>
          <dd>{manifest.project_name ?? "Unavailable"}</dd>
          <dt>Declared version</dt>
          <dd>{manifest.project_version ?? "Unavailable"}</dd>
          <dt>Declared `[paths]`</dt>
          <dd>
            {Object.keys(manifest.declared_paths).length === 0 ? (
              <span className="muted">None declared</span>
            ) : (
              <div className="template-tag-list">
                {Object.entries(manifest.declared_paths).map(([k, v]) => (
                  <span key={k} className="template-chip">
                    {k} = {v}
                  </span>
                ))}
              </div>
            )}
          </dd>
          {Object.keys(manifest.ui_config).length > 0 && (
            <>
              <dt>`[ui]`</dt>
              <dd>
                <div className="template-tag-list">
                  {Object.entries(manifest.ui_config).map(([k, v]) => (
                    <span key={k} className="template-chip">
                      {k} = {v}
                    </span>
                  ))}
                </div>
              </dd>
            </>
          )}
          {Object.keys(manifest.firmware_config).length > 0 && (
            <>
              <dt>`[firmware]`</dt>
              <dd>
                <div className="template-tag-list">
                  {Object.entries(manifest.firmware_config).map(([k, v]) => (
                    <span key={k} className="template-chip">
                      {k} = {v}
                    </span>
                  ))}
                </div>
              </dd>
            </>
          )}
          {Object.keys(manifest.protocol_config).length > 0 && (
            <>
              <dt>`[protocol]`</dt>
              <dd>
                <div className="template-tag-list">
                  {Object.entries(manifest.protocol_config).map(([k, v]) => (
                    <span key={k} className="template-chip">
                      {k} = {v}
                    </span>
                  ))}
                </div>
              </dd>
            </>
          )}
          {manifest.extra_fields.length > 0 && (
            <>
              <dt>Additional keys</dt>
              <dd>
                {manifest.extra_fields.join(", ")} (tolerated read-only without
                rewriting)
              </dd>
            </>
          )}
        </dl>
      </div>

      <div className="surface repo-panel" style={{ marginTop: 14 }}>
        <span className="eyebrow">Inspected configuration files</span>
        <h3>Workspace manifests & build configs ({configs.length})</h3>
        <p className="tiny muted" style={{ marginBottom: 10 }}>
          Strictly read-only inspection. Sensitive credential files (`.env`,
          `*.key`, `*.pem`, `device-keys.json`, `wifi_config.rs`) are never read
          or surfaced.
        </p>
        <div className="repo-list-table">
          {configs.map(cfg => {
            const tone =
              cfg.status === "valid"
                ? "ok"
                : cfg.status === "invalid"
                  ? "error"
                  : cfg.status === "missing"
                    ? "warn"
                    : "muted";
            return (
              <div key={cfg.id} className="repo-row">
                <div className="repo-row-main">
                  <strong>
                    <code>{cfg.relative_path}</code>
                  </strong>
                  <p>{cfg.summary}</p>
                  {cfg.error && (
                    <p style={{ color: "var(--error)" }}>{cfg.error}</p>
                  )}
                </div>
                <div className="repo-row-meta">
                  <span className={`repo-pill tone-${tone}`}>{cfg.status}</span>
                  <span className="repo-pill">{cfg.category}</span>
                  {cfg.openable && (
                    <>
                      <button
                        type="button"
                        className="btn small"
                        title={`Reveal ${cfg.relative_path} in File Explorer`}
                        onClick={() => onOpenPath(cfg.relative_path, false)}
                      >
                        <FolderOpen size={13} />
                      </button>
                      <button
                        type="button"
                        className="btn small"
                        onClick={() => onOpenPath(cfg.relative_path, true)}
                      >
                        <Code2 size={13} />
                        VS Code
                      </button>
                    </>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      </div>
    </section>
  );
}
