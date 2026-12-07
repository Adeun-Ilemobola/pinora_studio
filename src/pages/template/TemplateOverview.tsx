import { ArrowRight, Code2, ExternalLink, FolderOpen } from "lucide-react";
import {
  describeRelationshipKind,
  type TemplateWorkspaceSnapshot,
} from "@/services/template";

export interface TemplateOverviewProps {
  snapshot: TemplateWorkspaceSnapshot;
  onInspectComponent: (componentId: string) => void;
  onOpenPath: (relativePath: string, editor: boolean) => void;
  onOpenGitHub: (url: string) => void;
}

export function TemplateOverview({
  snapshot,
  onInspectComponent,
  onOpenPath,
  onOpenGitHub,
}: TemplateOverviewProps) {
  const fw = snapshot.firmware;
  const proto = snapshot.protocol;

  return (
    <section>
      <div className="template-grid-2">
        <div className="surface repo-panel">
          <span className="eyebrow">Firmware workspace</span>
          <h3>{fw ? fw.root_relative_path : "No firmware detected"}</h3>
          {fw ? (
            <>
              <dl>
                <dt>Variants</dt>
                <dd>{fw.variants.map(v => `${v.name} (v${v.version ?? "?"})`).join(", ")}</dd>
                <dt>Target / MCU</dt>
                <dd>
                  <code>{fw.variants[0]?.target_triple ?? "Unspecified"}</code>{" "}
                  ({fw.variants[0]?.mcu ?? "MCU unspecified"} · ESP-IDF{" "}
                  {fw.variants[0]?.esp_idf_version ?? "?"})
                </dd>
                <dt>Toolchain</dt>
                <dd>
                  <code>{fw.variants[0]?.toolchain_channel ?? "Default"}</code>
                </dd>
                <dt>Transports</dt>
                <dd>
                  {fw.transports.length > 0 ? (
                    <div className="template-tag-list">
                      {fw.transports.map(t => (
                        <span key={t} className="template-chip">
                          {t}
                        </span>
                      ))}
                    </div>
                  ) : (
                    "None detected"
                  )}
                </dd>
                <dt>Module families</dt>
                <dd>
                  {Object.entries(fw.module_families)
                    .map(([fam, list]) => `${fam} (${list.length})`)
                    .join(" · ") || "None detected"}
                </dd>
              </dl>
              <div className="actions" style={{ marginTop: 14 }}>
                <button
                  type="button"
                  className="btn small"
                  onClick={() => onInspectComponent(fw.variants[0].id)}
                >
                  Inspect firmware
                </button>
                <button
                  type="button"
                  className="btn small"
                  onClick={() => onOpenPath(fw.root_relative_path, true)}
                >
                  <Code2 size={13} />
                  VS Code
                </button>
                <button
                  type="button"
                  className="btn small"
                  onClick={() => onOpenPath(fw.root_relative_path, false)}
                >
                  <FolderOpen size={13} />
                  Folder
                </button>
              </div>
            </>
          ) : (
            <p className="tiny muted">
              No ESP-IDF Rust firmware manifest was discovered in this checkout.
            </p>
          )}
        </div>

        <div className="surface repo-panel">
          <span className="eyebrow">Shared protocol</span>
          <h3>{proto?.crate_name ?? "No protocol crate detected"}</h3>
          {proto ? (
            <>
              <dl>
                <dt>Path & version</dt>
                <dd>
                  <code>{proto.relative_path}</code> · v{proto.version ?? "?"} (edition{" "}
                  {proto.edition ?? "?"})
                </dd>
                <dt>Wire version</dt>
                <dd>{proto.wire_version ?? proto.wire_version_note}</dd>
                <dt>Features</dt>
                <dd>
                  {proto.features.length > 0
                    ? proto.features.join(", ")
                    : "None declared"}
                </dd>
                <dt>Public modules</dt>
                <dd>{proto.public_modules.length} exported modules</dd>
                <dt>Verified consumers</dt>
                <dd>
                  {proto.verified_consumers.length > 0
                    ? proto.verified_consumers.join(", ")
                    : "None declared in Cargo.toml"}
                </dd>
              </dl>
              <div className="actions" style={{ marginTop: 14 }}>
                <button
                  type="button"
                  className="btn small"
                  onClick={() => onInspectComponent("protocol")}
                >
                  Inspect protocol
                </button>
                <button
                  type="button"
                  className="btn small"
                  onClick={() => onOpenPath(proto.relative_path, true)}
                >
                  <Code2 size={13} />
                  VS Code
                </button>
                {proto.github_url && (
                  <button
                    type="button"
                    className="btn small"
                    onClick={() => onOpenGitHub(proto.github_url!)}
                  >
                    <ExternalLink size={13} />
                    GitHub
                  </button>
                )}
              </div>
            </>
          ) : (
            <p className="tiny muted">
              No shared protocol crate was discovered in this checkout.
            </p>
          )}
        </div>
      </div>

      <div className="surface repo-panel" style={{ marginTop: 14 }}>
        <div className="repo-toolbar" style={{ marginBottom: 8 }}>
          <div>
            <span className="eyebrow">Desktop UI implementations</span>
            <h3 style={{ marginBottom: 0 }}>
              Discovered UI variants ({snapshot.ui_variants.length})
            </h3>
          </div>
          <span className="tiny muted">
            Reflecting checked-out branch{" "}
            <code>{snapshot.repository.local.active_branch ?? "unknown"}</code>
          </span>
        </div>

        {snapshot.ui_variants.length === 0 ? (
          <p className="tiny muted">No desktop UI implementation found locally.</p>
        ) : (
          <div className="template-variant-grid">
            {snapshot.ui_variants.map(variant => (
              <article key={variant.id} className="surface template-card">
                <div className="template-card-head">
                  <div>
                    <span className="eyebrow">{variant.relative_path}</span>
                    <h3>{variant.display_name}</h3>
                  </div>
                  {variant.declared_version && (
                    <span className="commit-sha">v{variant.declared_version}</span>
                  )}
                </div>

                <div className="repo-badges">
                  <span className="repo-pill">{variant.framework}</span>
                  {variant.declared_in_manifest && (
                    <span className="repo-pill tone-ok">
                      Declared in pinora.toml
                    </span>
                  )}
                  {variant.targeted_by_default_just && (
                    <span className="repo-pill tone-accent">
                      Default justfile target
                    </span>
                  )}
                </div>

                <dl>
                  <dt>Package / crate</dt>
                  <dd>
                    <code>{variant.package_name ?? "Unavailable"}</code>
                  </dd>
                  <dt>Tooling</dt>
                  <dd>{variant.build_tooling}</dd>
                  <dt>Protocol</dt>
                  <dd>
                    {variant.protocol_integration ?? "No Cargo path dependency"}
                  </dd>
                </dl>

                {variant.product_identity_note && (
                  <div className="template-note-box">
                    {variant.product_identity_note}
                  </div>
                )}

                <div className="template-card-footer">
                  <button
                    type="button"
                    className="btn small"
                    onClick={() => onInspectComponent(variant.id)}
                  >
                    Details
                  </button>
                  <div className="actions">
                    <button
                      type="button"
                      className="btn small"
                      onClick={() => onOpenPath(variant.relative_path, false)}
                    >
                      <FolderOpen size={13} />
                    </button>
                    <button
                      type="button"
                      className="btn small"
                      onClick={() => onOpenPath(variant.relative_path, true)}
                    >
                      <Code2 size={13} />
                      VS Code
                    </button>
                    {variant.github_url && (
                      <button
                        type="button"
                        className="btn small"
                        onClick={() => onOpenGitHub(variant.github_url!)}
                      >
                        <ExternalLink size={13} />
                      </button>
                    )}
                  </div>
                </div>
              </article>
            ))}
          </div>
        )}
      </div>

      <div className="surface repo-panel" style={{ marginTop: 14 }}>
        <span className="eyebrow">Architecture map</span>
        <h3>Verified component relationships</h3>
        <p className="tiny muted" style={{ marginBottom: 12 }}>
          Edges distinguish explicit Cargo path dependencies from `pinora.toml`
          declarations, `justfile` orchestration, and host test targets.
        </p>
        {snapshot.relationships.length === 0 ? (
          <p className="tiny muted">No verified relationships detected.</p>
        ) : (
          <div className="repo-list-table">
            {snapshot.relationships.map(rel => {
              const badge = describeRelationshipKind(rel.kind);
              return (
                <div key={rel.id} className="template-rel-row">
                  <span className="template-rel-node">{rel.from_label}</span>
                  <span className="template-rel-arrow">
                    <ArrowRight size={14} />
                    <span className={`repo-pill tone-${badge.tone}`}>
                      {badge.label}
                    </span>
                  </span>
                  <span className="template-rel-node">{rel.to_label}</span>
                  <span className="tiny muted">
                    {rel.label} (<code>{rel.evidence}</code>)
                  </span>
                </div>
              );
            })}
          </div>
        )}
      </div>
    </section>
  );
}
