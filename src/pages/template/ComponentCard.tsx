import { Code2, ExternalLink, FolderOpen } from "lucide-react";
import {
  describeComponentCategory,
  describeComponentOrigin,
  type TemplateComponent,
} from "@/services/template";

export interface ComponentCardProps {
  component: TemplateComponent;
  selected: boolean;
  onSelect: (id: string) => void;
  onOpenPath: (relativePath: string, editor: boolean) => void;
  onOpenGitHub: (url: string) => void;
}

export function ComponentCard({
  component,
  selected,
  onSelect,
  onOpenPath,
  onOpenGitHub,
}: ComponentCardProps) {
  const origin = describeComponentOrigin(component.origin);
  const canOpen = component.availability !== "missing";

  return (
    <article
      className={`surface template-card ${selected ? "selected" : ""}`}
    >
      <div className="template-card-head">
        <div>
          <span className="eyebrow">
            {describeComponentCategory(component.category)} ·{" "}
            {component.relative_path}
          </span>
          <h3>{component.name}</h3>
        </div>
        {component.declared_version && (
          <span className="commit-sha">v{component.declared_version}</span>
        )}
      </div>

      <div className="repo-badges">
        <span className={`repo-pill tone-${origin.tone}`}>{origin.label}</span>
        {component.framework && (
          <span className="repo-pill">{component.framework}</span>
        )}
        {component.availability === "invalid_manifest" && (
          <span className="repo-pill tone-error">Invalid manifest</span>
        )}
      </div>

      {component.description && (
        <p className="tiny muted">{component.description}</p>
      )}

      <div className="template-card-footer">
        <button
          type="button"
          className={`btn small ${selected ? "primary" : ""}`}
          onClick={() => onSelect(component.id)}
        >
          {selected ? "Selected" : "Inspect"}
        </button>

        <div className="actions">
          {canOpen && (
            <>
              <button
                type="button"
                className="btn small"
                title={`Open ${component.relative_path} in File Explorer`}
                onClick={() => onOpenPath(component.relative_path, false)}
              >
                <FolderOpen size={13} />
              </button>
              <button
                type="button"
                className="btn small"
                title={`Open ${component.relative_path} in VS Code`}
                onClick={() => onOpenPath(component.relative_path, true)}
              >
                <Code2 size={13} />
                VS Code
              </button>
            </>
          )}
          {component.github_url && (
            <button
              type="button"
              className="btn small"
              title="Open committed path on GitHub"
              onClick={() => onOpenGitHub(component.github_url!)}
            >
              <ExternalLink size={13} />
            </button>
          )}
        </div>
      </div>
    </article>
  );
}
