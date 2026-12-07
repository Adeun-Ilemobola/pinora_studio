import { CheckCircle2 } from "lucide-react";
import { EmptyState } from "@/components/common";
import {
  describeCompatibilityStatus,
  type CliCompatibilityCheck,
  type CliDiagnostic,
} from "@/services/cli";
import { describeDiagnosticSeverity } from "@/services/template";

export interface CompatibilityTabProps {
  checks: CliCompatibilityCheck[];
  diagnostics: CliDiagnostic[];
}

export function CompatibilityTab({
  checks,
  diagnostics,
}: CompatibilityTabProps) {
  return (
    <section>
      <div className="surface repo-panel">
        <span className="eyebrow">Cross-ecosystem assessment (MOD-0007)</span>
        <h3>Compatibility matrix ({checks.length})</h3>
        <div className="repo-list-table">
          {checks.map(check => {
            const badge = describeCompatibilityStatus(check.status);
            return (
              <article key={check.id} className="template-diag-card">
                <div className="template-diag-head">
                  <strong>{check.area}</strong>
                  <span className={`repo-pill tone-${badge.tone}`}>
                    {badge.label}
                  </span>
                </div>
                <p className="tiny">
                  <strong>{check.summary}</strong>
                </p>
                <p className="tiny muted">{check.detail}</p>
                <p className="tiny muted">
                  Evidence: <code>{check.evidence}</code>
                </p>
              </article>
            );
          })}
        </div>
      </div>

      <div className="surface repo-panel" style={{ marginTop: 14 }}>
        <span className="eyebrow">Actionable diagnostics</span>
        <h3>CLI diagnostics ({diagnostics.length})</h3>
        {diagnostics.length === 0 ? (
          <EmptyState
            icon={<CheckCircle2 size={24} />}
            title="No CLI compatibility diagnostics"
            description="Installed binary, local CLI source, configuration, and registries are aligned."
          />
        ) : (
          <div className="repo-list-table">
            {diagnostics.map(diag => {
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
        )}
      </div>
    </section>
  );
}
