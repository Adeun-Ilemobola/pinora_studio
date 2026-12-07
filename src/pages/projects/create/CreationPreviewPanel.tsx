import { AlertTriangle, Check, Copy, Info, Terminal } from "lucide-react";
import { useState } from "react";
import { bridge } from "@/services/bridge";
import type { ProjectCreationPreview } from "@/services/projects";

export interface CreationPreviewPanelProps {
  preview: ProjectCreationPreview | null;
  loading: boolean;
}

export function CreationPreviewPanel({
  preview,
  loading,
}: CreationPreviewPanelProps) {
  const [copied, setCopied] = useState(false);

  if (loading && !preview) {
    return (
      <div className="creation-preview-box">
        <span className="muted tiny">Computing creation plan…</span>
      </div>
    );
  }

  if (!preview) {
    return null;
  }

  const copyCmd = async () => {
    try {
      await bridge.copy(preview.command_preview);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1400);
    } catch {
      // Ignore clipboard failure cleanly.
    }
  };

  return (
    <div className="creation-preview-box" aria-label="Project creation preview">
      <div className="between">
        <span className="eyebrow">
          CREATION PREVIEW · EXPECTED PLAN (NOT A CLI DRY RUN)
        </span>
        {preview.command_preview && (
          <button
            type="button"
            className="btn small"
            onClick={() => void copyCmd()}
          >
            {copied ? <Check size={12} /> : <Copy size={12} />}
            {copied ? "Copied" : "Copy command"}
          </button>
        )}
      </div>

      <p className="muted tiny preview-disclaimer">
        <Info size={12} /> {preview.preview_note}
      </p>

      {preview.destination_path && (
        <div className="preview-row">
          <span className="muted tiny">Destination</span>
          <code>{preview.destination_path}</code>
        </div>
      )}

      {preview.expected_components.length > 0 && (
        <div className="preview-components">
          <span className="muted tiny">Expected component layout</span>
          <div className="preview-comp-grid">
            {preview.expected_components.map(comp => (
              <div key={`${comp.role}:${comp.expected_path}`} className="preview-comp-pill">
                <strong>{comp.role}</strong>
                <span>{comp.provider}</span>
                <code>{comp.expected_path}/</code>
              </div>
            ))}
          </div>
        </div>
      )}

      <div className="preview-command">
        <span className="muted tiny inline">
          <Terminal size={12} /> Structured CLI invocation
        </span>
        <code>{preview.command_preview}</code>
      </div>

      {preview.warnings.length > 0 && (
        <div className="preview-messages warn">
          {preview.warnings.map(msg => (
            <p key={msg} className="tiny">
              <AlertTriangle size={12} /> {msg}
            </p>
          ))}
        </div>
      )}

      {preview.errors.length > 0 && (
        <div className="preview-messages bad">
          {preview.errors.map(msg => (
            <p key={msg} className="tiny">
              <AlertTriangle size={12} /> {msg}
            </p>
          ))}
        </div>
      )}
    </div>
  );
}
