import { AlertTriangle, CheckCircle2, Info, Trash2 } from "lucide-react";
import { useState } from "react";
import { CopyPath } from "@/components/common";
import {
  metadataFormatLabel,
  registryProvenanceLabel,
  uiVariantLabel,
  type ProjectDetailSnapshot,
} from "@/services/projects";
import type { Project } from "@/services/schemas";
import { STUDIO_VERSION } from "@/services/version";

export interface IdentityTabProps {
  project: Project;
  detail: ProjectDetailSnapshot | null;
  onRemoveFromCatalog?: () => Promise<void>;
}

export function IdentityTab({
  project,
  detail,
  onRemoveFromCatalog,
}: IdentityTabProps) {
  const [confirmingRemoval, setConfirmingRemoval] = useState(false);
  const [removing, setRemoving] = useState(false);

  const handleConfirmRemoval = async () => {
    if (!onRemoveFromCatalog) {
      return;
    }
    setRemoving(true);
    try {
      await onRemoveFromCatalog();
    } finally {
      setRemoving(false);
      setConfirmingRemoval(false);
    }
  };

  const diagnostics = detail?.diagnostics ?? [];
  const provenanceSources =
    project.provenance &&
    typeof project.provenance.sources === "object" &&
    project.provenance.sources !== null
      ? (project.provenance.sources as Record<string, unknown>)
      : null;

  return (
    <section className="identity-view">
      <div className="section-heading">
        <div>
          <span className="eyebrow">IDENTITY, PROVENANCE & DIAGNOSTICS</span>
          <h2>The source and health of this project.</h2>
        </div>
      </div>

      {project.registry_conflict && (
        <div className="attention-note">
          <AlertTriangle size={16} />
          <p>{project.registry_conflict}</p>
        </div>
      )}

      <div className="identity-grid">
        <article className="surface">
          <h3>Project identity & registry</h3>
          <dl>
            <dt>UUID</dt>
            <dd>
              <CopyPath value={project.id} />
            </dd>
            <dt>Location</dt>
            <dd>
              <CopyPath value={project.root} />
            </dd>
            <dt>Registry provenance</dt>
            <dd>{registryProvenanceLabel(project)}</dd>
            <dt>Metadata schema</dt>
            <dd>
              {metadataFormatLabel(project)}
              {project.workflow_engine ? ` · ${project.workflow_engine}` : ""}
            </dd>
            <dt>Desktop UI</dt>
            <dd>{uiVariantLabel(project.ui_variant)}</dd>
            {project.profile && (
              <>
                <dt>Source profile</dt>
                <dd>
                  <code>{project.profile}</code>
                </dd>
              </>
            )}
            <dt>Detection</dt>
            <dd>{project.diagnostic}</dd>
          </dl>
        </article>

        <article className="surface">
          <h3>Template & component origin</h3>
          <dl>
            {provenanceSources ? (
              <>
                <dt>Provenance format</dt>
                <dd>Composable v2 sources ({Object.keys(provenanceSources).join(", ") || "none"})</dd>
                {Object.entries(provenanceSources).map(([role, raw]) => {
                  const rec =
                    typeof raw === "object" && raw !== null
                      ? (raw as Record<string, unknown>)
                      : {};
                  const summary =
                    typeof rec.url === "string"
                      ? rec.url
                      : typeof rec.path === "string"
                        ? rec.path
                        : typeof rec.provider === "string"
                          ? rec.provider
                          : "Recorded";
                  return (
                    <div key={role} className="provenance-row">
                      <dt>{role}</dt>
                      <dd>
                        <code>{summary}</code>
                      </dd>
                    </div>
                  );
                })}
              </>
            ) : (
              <>
                <dt>Source</dt>
                <dd>
                  {typeof project.provenance?.source === "string" ? (
                    <CopyPath value={project.provenance.source} />
                  ) : (
                    "Unknown"
                  )}
                </dd>
                <dt>Revision</dt>
                <dd>
                  <code>
                    {typeof project.provenance?.revision === "string"
                      ? project.provenance.revision
                      : "Unknown — local generation may have no revision"}
                  </code>
                </dd>
              </>
            )}
            <dt>Generator CLI</dt>
            <dd>
              {typeof project.provenance?.cli_version === "string"
                ? project.provenance.cli_version
                : "Unknown"}
            </dd>
            <dt>Project version</dt>
            <dd>{project.project_version ?? project.app_version ?? "Unknown"}</dd>
            <dt>Studio version</dt>
            <dd>{STUDIO_VERSION}</dd>
            {detail && detail.unknown_fields.length > 0 && (
              <>
                <dt>Preserved extra fields</dt>
                <dd>
                  <code>{detail.unknown_fields.join(", ")}</code>
                </dd>
              </>
            )}
          </dl>
        </article>
      </div>

      <article className="surface project-diagnostics-panel">
        <div className="between">
          <div>
            <span className="eyebrow">PROJECT DIAGNOSTICS</span>
            <h3>Verified checks ({diagnostics.length})</h3>
          </div>
          <span className="muted tiny">Read-only · metadata untouched</span>
        </div>

        {diagnostics.length > 0 ? (
          <div className="config-file-list">
            {diagnostics.map(diag => (
              <div
                key={diag.id}
                className={`diagnostic-row severity-${diag.severity}`}
              >
                <div className="inline">
                  {diag.severity === "error" || diag.severity === "warning" ? (
                    <AlertTriangle size={15} />
                  ) : (
                    <Info size={15} />
                  )}
                  <strong>{diag.title}</strong>
                  <span className="tile-meta-chip">{diag.category}</span>
                </div>
                <p className="muted tiny">{diag.detail}</p>
                {diag.path && (
                  <code className="tiny">{diag.path}</code>
                )}
              </div>
            ))}
          </div>
        ) : (
          <div className="inline muted tiny">
            <CheckCircle2 size={15} />
            <span>No configuration, registry, or component warnings detected.</span>
          </div>
        )}
      </article>

      {!project.registered && onRemoveFromCatalog && (
        <article className="surface catalog-removal">
          <div className="between">
            <div>
              <span className="eyebrow">STUDIO CATALOG ENTRY</span>
              <h3>Remove from Studio catalog</h3>
              <p>
                Removes this folder from Studio’s local catalog only. Your files
                on disk and the Pinora CLI registries are never deleted or
                modified.
              </p>
            </div>
            {!confirmingRemoval ? (
              <button
                type="button"
                className="btn danger"
                onClick={() => setConfirmingRemoval(true)}
              >
                <Trash2 size={15} />
                Remove from Studio catalog
              </button>
            ) : (
              <div className="actions">
                <button
                  type="button"
                  className="btn"
                  disabled={removing}
                  onClick={() => setConfirmingRemoval(false)}
                >
                  Cancel
                </button>
                <button
                  type="button"
                  className="btn danger"
                  disabled={removing}
                  onClick={() => void handleConfirmRemoval()}
                >
                  <Trash2 size={15} />
                  {removing ? "Removing…" : "Confirm removal"}
                </button>
              </div>
            )}
          </div>
        </article>
      )}
    </section>
  );
}
