import { CheckCircle2, Code2 } from "lucide-react";
import { EmptyState } from "@/components/common";
import {
  describeDiagnosticSeverity,
  type TemplateWorkspaceSnapshot,
} from "@/services/template";

export interface TemplateDiagnosticsProps {
  snapshot: TemplateWorkspaceSnapshot;
  onOpenPath: (relativePath: string, editor: boolean) => void;
}

export function TemplateDiagnostics({
  snapshot,
  onOpenPath,
}: TemplateDiagnosticsProps) {
  if (snapshot.diagnostics.length === 0) {
    return (
      <EmptyState
        icon={<CheckCircle2 size={24} />}
        title="No configuration or compatibility issues detected"
        description="Manifest declarations, discovered components, and workflow recipes agree."
      />
    );
  }

  return (
    <section>
      <div className="repo-list-table">
        {snapshot.diagnostics.map(diag => {
          const badge = describeDiagnosticSeverity(diag.severity);
          return (
            <article
              key={diag.id}
              className={`template-diag-card severity-${diag.severity}`}
            >
              <div className="template-diag-head">
                <strong>{diag.title}</strong>
                <div className="repo-row-meta">
                  <span className={`repo-pill tone-${badge.tone}`}>
                    {badge.label}
                  </span>
                  <span className="repo-pill">{diag.category}</span>
                  {diag.relative_path &&
                    snapshot.workspace_status === "ready" && (
                      <button
                        type="button"
                        className="btn small"
                        onClick={() => onOpenPath(diag.relative_path!, true)}
                      >
                        <Code2 size={13} />
                        Open file
                      </button>
                    )}
                </div>
              </div>
              <p className="tiny muted">{diag.detail}</p>
              {diag.remediation && (
                <p className="tiny">
                  <strong>Next step:</strong> {diag.remediation}
                </p>
              )}
            </article>
          );
        })}
      </div>
    </section>
  );
}
