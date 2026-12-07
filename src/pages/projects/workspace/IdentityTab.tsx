import { Trash2 } from "lucide-react";
import { useState } from "react";
import { CopyPath } from "@/components/common";
import type { Project } from "@/services/schemas";
import { STUDIO_VERSION } from "@/services/version";

export interface IdentityTabProps {
  project: Project;
  onRemoveFromCatalog?: () => Promise<void>;
}

export function IdentityTab({
  project,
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

  return (
    <section className="identity-view">
      <div className="section-heading">
        <div>
          <span className="eyebrow">IDENTITY & PROVENANCE</span>
          <h2>The source of this project.</h2>
        </div>
      </div>

      <div className="identity-grid">
        <article className="surface">
          <h3>Project identity</h3>
          <dl>
            <dt>UUID</dt>
            <dd>
              <CopyPath value={project.id} />
            </dd>
            <dt>Location</dt>
            <dd>
              <CopyPath value={project.root} />
            </dd>
            <dt>Association</dt>
            <dd>
              {project.registered
                ? "Canonical CLI registry record"
                : "Studio catalog only — CLI registration unchanged"}
            </dd>
            <dt>Adapter</dt>
            <dd>
              {project.kind === "pinora"
                ? "Pinora ESP32 / inspected metadata"
                : "Generic folder / organization only"}
            </dd>
            <dt>Detection</dt>
            <dd>{project.diagnostic}</dd>
          </dl>
        </article>

        <article className="surface">
          <h3>Template origin</h3>
          <dl>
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
            <dt>Generator CLI</dt>
            <dd>
              {typeof project.provenance?.cli_version === "string"
                ? project.provenance.cli_version
                : "Unknown"}
            </dd>
            <dt>Application version</dt>
            <dd>
              {project.app_version ?? "Unknown"}{" "}
              <small className="muted">(UI package manifest)</small>
            </dd>
            <dt>Studio version</dt>
            <dd>{STUDIO_VERSION}</dd>
          </dl>
        </article>
      </div>

      {!project.registered && onRemoveFromCatalog && (
        <article className="surface catalog-removal">
          <div className="between">
            <div>
              <span className="eyebrow">STUDIO CATALOG ENTRY</span>
              <h3>Remove from Studio catalog</h3>
              <p>
                Removes this folder from Studio’s local catalog only. Your files
                on disk and the Pinora CLI registry are never deleted or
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
