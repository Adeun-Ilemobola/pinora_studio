import { Code2, Copy, ExternalLink, FolderOpen } from "lucide-react";
import { CopyPath } from "@/components/common";
import { bridge } from "@/services/bridge";
import {
  describeComponentCategory,
  describeComponentOrigin,
  describeRelationshipKind,
  type TemplateComponent,
  type TemplateWorkspaceSnapshot,
} from "@/services/template";

export interface ComponentDetailProps {
  component: TemplateComponent;
  snapshot: TemplateWorkspaceSnapshot;
  onOpenPath: (relativePath: string, editor: boolean) => void;
  onOpenGitHub: (url: string) => void;
  onCopied: (text: string) => void;
}

export function ComponentDetail({
  component,
  snapshot,
  onOpenPath,
  onOpenGitHub,
  onCopied,
}: ComponentDetailProps) {
  const origin = describeComponentOrigin(component.origin);
  const canOpen = component.availability !== "missing";

  const fwVariant = snapshot.firmware?.variants.find(
    v => v.id === component.id || v.relative_path === component.relative_path
  );
  const uiVariant = snapshot.ui_variants.find(
    v => v.id === component.id || v.relative_path === component.relative_path
  );
  const isProtocol =
    component.category === "protocol" && snapshot.protocol !== null;
  const proto = isProtocol ? snapshot.protocol : null;

  const relatedEdges = snapshot.relationships.filter(
    rel => rel.from_id === component.id || rel.to_id === component.id
  );
  const relatedCommands = snapshot.commands.filter(
    cmd =>
      cmd.component_id === component.id ||
      (uiVariant && cmd.ui_variant === uiVariant.display_name)
  );

  const copyCommand = async (invocation: string) => {
    try {
      await bridge.copy(invocation);
      onCopied(`Copied command: ${invocation}`);
    } catch {
      onCopied("Unable to copy command to clipboard.");
    }
  };

  return (
    <section className="template-detail-panel" aria-label="Component details">
      <div className="repo-toolbar">
        <div>
          <span className="eyebrow">
            {describeComponentCategory(component.category)} ·{" "}
            {component.relative_path}
          </span>
          <h3 style={{ marginTop: 4 }}>{component.name}</h3>
        </div>
        <div className="actions">
          {canOpen && (
            <>
              <button
                type="button"
                className="btn small"
                onClick={() => onOpenPath(component.relative_path, false)}
              >
                <FolderOpen size={14} />
                Open folder
              </button>
              <button
                type="button"
                className="btn small primary"
                onClick={() => onOpenPath(component.relative_path, true)}
              >
                <Code2 size={14} />
                Open in VS Code
              </button>
            </>
          )}
          {component.github_url && (
            <button
              type="button"
              className="btn small"
              onClick={() => onOpenGitHub(component.github_url!)}
            >
              <ExternalLink size={14} />
              GitHub
            </button>
          )}
        </div>
      </div>

      <div className="repo-badges" style={{ marginBottom: 14 }}>
        <span className={`repo-pill tone-${origin.tone}`}>{origin.label}</span>
        {component.framework && (
          <span className="repo-pill">{component.framework}</span>
        )}
        {component.language && (
          <span className="repo-pill">{component.language}</span>
        )}
        {component.declared_version && (
          <span className="repo-pill tone-accent">
            v{component.declared_version}
          </span>
        )}
      </div>

      {uiVariant?.product_identity_note && (
        <div className="template-note-box" style={{ marginBottom: 14 }}>
          <strong>Product distinction:</strong> {uiVariant.product_identity_note}
        </div>
      )}

      <div className="template-grid-2">
        <div className="surface repo-panel">
          <span className="eyebrow">Metadata & manifests</span>
          <h3>Identity</h3>
          <dl>
            <dt>Relative path</dt>
            <dd>
              <code>{component.relative_path}</code>
            </dd>
            {component.absolute_path && (
              <>
                <dt>Local path</dt>
                <dd>
                  <CopyPath value={component.absolute_path} />
                </dd>
              </>
            )}
            <dt>Package / crate</dt>
            <dd>
              <code>{component.package_name ?? "Unavailable"}</code>
            </dd>
            <dt>Build system</dt>
            <dd>{component.build_system ?? "Unspecified"}</dd>
            <dt>Entry point</dt>
            <dd>
              <code>{component.entry_point ?? "None detected"}</code>
            </dd>
            <dt>Manifests</dt>
            <dd>
              {component.manifest_files.length === 0 ? (
                <span className="muted">None</span>
              ) : (
                <div className="template-tag-list">
                  {component.manifest_files.map(file => (
                    <button
                      key={file}
                      type="button"
                      className="btn small"
                      onClick={() => onOpenPath(file, true)}
                    >
                      {file}
                    </button>
                  ))}
                </div>
              )}
            </dd>
            {component.config_files.length > 0 && (
              <>
                <dt>Config files</dt>
                <dd>
                  <div className="template-tag-list">
                    {component.config_files.map(file => (
                      <button
                        key={file}
                        type="button"
                        className="btn small"
                        onClick={() => onOpenPath(file, true)}
                      >
                        {file}
                      </button>
                    ))}
                  </div>
                </dd>
              </>
            )}
          </dl>
        </div>

        <div className="surface repo-panel">
          <span className="eyebrow">Domain details</span>
          <h3>
            {fwVariant
              ? "ESP32 firmware configuration"
              : proto
                ? "Protocol crate details"
                : uiVariant
                  ? "Desktop UI variant"
                  : "Dependencies & notes"}
          </h3>

          {fwVariant && (
            <dl>
              <dt>Target triple</dt>
              <dd>
                <code>{fwVariant.target_triple ?? "Unspecified"}</code>
              </dd>
              <dt>MCU / ESP-IDF</dt>
              <dd>
                {fwVariant.mcu ?? "Unspecified"} ·{" "}
                {fwVariant.esp_idf_version ?? "Unspecified"}
              </dd>
              <dt>Toolchain</dt>
              <dd>
                <code>{fwVariant.toolchain_channel ?? "Default"}</code>
              </dd>
              <dt>Protocol link</dt>
              <dd>
                {fwVariant.protocol_dependency ?? "Not declared"}
                {fwVariant.protocol_features.length > 0 &&
                  ` [${fwVariant.protocol_features.join(", ")}]`}
              </dd>
              {fwVariant.target_dir_override && (
                <>
                  <dt>Target dir</dt>
                  <dd>
                    <code>{fwVariant.target_dir_override}</code>
                  </dd>
                </>
              )}
              {snapshot.firmware && snapshot.firmware.transports.length > 0 && (
                <>
                  <dt>Transports</dt>
                  <dd>
                    <div className="template-tag-list">
                      {snapshot.firmware.transports.map(t => (
                        <span key={t} className="template-chip">
                          {t}
                        </span>
                      ))}
                    </div>
                  </dd>
                </>
              )}
              {fwVariant.patched_crates.length > 0 && (
                <>
                  <dt>Pinned patches</dt>
                  <dd>
                    <div className="template-tag-list">
                      {fwVariant.patched_crates.map(crateName => (
                        <span key={crateName} className="template-chip">
                          {crateName}
                        </span>
                      ))}
                    </div>
                  </dd>
                </>
              )}
            </dl>
          )}

          {proto && (
            <dl>
              <dt>Edition</dt>
              <dd>{proto.edition ?? "Unspecified"}</dd>
              <dt>Wire version</dt>
              <dd>{proto.wire_version ?? proto.wire_version_note}</dd>
              <dt>Features</dt>
              <dd>
                {proto.features.length > 0
                  ? proto.features.join(", ")
                  : "None declared"}
              </dd>
              <dt>Public modules</dt>
              <dd>
                <div className="template-tag-list">
                  {proto.public_modules.map(m => (
                    <span key={m} className="template-chip">
                      {m}
                    </span>
                  ))}
                </div>
              </dd>
              <dt>Verified consumers</dt>
              <dd>
                {proto.verified_consumers.length > 0
                  ? proto.verified_consumers.join(", ")
                  : "None detected in local manifests"}
              </dd>
            </dl>
          )}

          {uiVariant && (
            <dl>
              <dt>Framework</dt>
              <dd>{uiVariant.framework}</dd>
              <dt>Build tooling</dt>
              <dd>{uiVariant.build_tooling}</dd>
              <dt>Protocol link</dt>
              <dd>
                {uiVariant.protocol_integration ?? "No Cargo path dependency"}
                {uiVariant.protocol_features.length > 0 &&
                  ` [${uiVariant.protocol_features.join(", ")}]`}
              </dd>
              <dt>In pinora.toml</dt>
              <dd>{uiVariant.declared_in_manifest ? "Declared (`[paths].ui`)" : "Not declared"}</dd>
              <dt>In justfile</dt>
              <dd>
                {uiVariant.targeted_by_default_just
                  ? "Targeted by default UI recipes"
                  : "Legacy or secondary target"}
              </dd>
            </dl>
          )}

          {!fwVariant && !proto && !uiVariant && (
            <div className="template-tag-list">
              {component.dependencies.length === 0 ? (
                <p className="tiny muted">No dependencies parsed.</p>
              ) : (
                component.dependencies.slice(0, 20).map(dep => (
                  <span key={dep} className="template-chip">
                    {dep}
                  </span>
                ))
              )}
            </div>
          )}
        </div>
      </div>

      {fwVariant &&
        snapshot.firmware &&
        Object.keys(snapshot.firmware.module_families).length > 0 && (
          <div className="surface repo-panel" style={{ marginTop: 14 }}>
            <span className="eyebrow">Firmware modules</span>
            <h3>Discovered module families</h3>
            <dl>
              {Object.entries(snapshot.firmware.module_families).map(
                ([family, mods]) => (
                  <div key={family} style={{ display: "contents" }}>
                    <dt>{family}</dt>
                    <dd>
                      <div className="template-tag-list">
                        {mods.map(m => (
                          <span key={m} className="template-chip">
                            {m}
                          </span>
                        ))}
                      </div>
                    </dd>
                  </div>
                )
              )}
            </dl>
          </div>
        )}

      {relatedEdges.length > 0 && (
        <div className="surface repo-panel" style={{ marginTop: 14 }}>
          <span className="eyebrow">Verified evidence</span>
          <h3>Component relationships</h3>
          <div className="repo-list-table">
            {relatedEdges.map(edge => {
              const badge = describeRelationshipKind(edge.kind);
              return (
                <div key={edge.id} className="repo-row">
                  <div className="repo-row-main">
                    <strong>
                      {edge.from_label} → {edge.to_label}
                    </strong>
                    <p>
                      {edge.label} · <code>{edge.evidence}</code>
                    </p>
                  </div>
                  <span className={`repo-pill tone-${badge.tone}`}>
                    {badge.label}
                  </span>
                </div>
              );
            })}
          </div>
        </div>
      )}

      {relatedCommands.length > 0 && (
        <div className="surface repo-panel" style={{ marginTop: 14 }}>
          <span className="eyebrow">Commands</span>
          <h3>Development commands for this component</h3>
          <div className="repo-list-table">
            {relatedCommands.slice(0, 8).map(cmd => (
              <div key={cmd.id} className="repo-row">
                <div className="repo-row-main">
                  <strong>{cmd.name}</strong>
                  <code className="template-cmd-code">{cmd.invocation}</code>
                  {cmd.description && <p>{cmd.description}</p>}
                </div>
                <button
                  type="button"
                  className="btn small"
                  onClick={() => void copyCommand(cmd.invocation)}
                >
                  <Copy size={13} />
                  Copy
                </button>
              </div>
            ))}
          </div>
        </div>
      )}
    </section>
  );
}
