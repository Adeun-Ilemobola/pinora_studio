import { Layers } from "lucide-react";
import {
  describeProviderStatus,
  type CliProviderInfo,
} from "@/services/cli";

export interface ProvidersTabProps {
  providers: CliProviderInfo[];
  onOpenTemplate: () => void;
}

export function ProvidersTab({ providers, onOpenTemplate }: ProvidersTabProps) {
  return (
    <section>
      <div className="repo-toolbar">
        <div>
          <span className="eyebrow">Composable provider architecture</span>
          <h3 style={{ marginBottom: 0 }}>
            CLI template providers ({providers.length})
          </h3>
        </div>
        <button
          type="button"
          className="btn small"
          onClick={onOpenTemplate}
        >
          <Layers size={14} />
          Inspect Template Workspace
        </button>
      </div>

      <p className="tiny muted" style={{ marginBottom: 12 }}>
        Grounded in verified `pinora_cli/src/providers.rs`, `config.json` source
        profiles, and local Template component availability.
      </p>

      <div className="cli-provider-grid">
        {providers.map(provider => {
          const statusBadge = describeProviderStatus(provider.status);
          return (
            <article key={provider.id} className="surface template-card">
              <div className="template-card-head">
                <div>
                  <span className="eyebrow">
                    {provider.component_role} · output `{provider.output_path}`
                  </span>
                  <h3>{provider.display_name}</h3>
                </div>
                <span className="commit-sha">{provider.id}</span>
              </div>

              <div className="repo-badges">
                <span className={`repo-pill tone-${statusBadge.tone}`}>
                  {statusBadge.label}
                </span>
                <span
                  className={`repo-pill tone-${provider.verified_in_installed ? "ok" : "warn"}`}
                >
                  {provider.verified_in_installed
                    ? "Installed CLI ready"
                    : "Not in installed CLI"}
                </span>
              </div>

              <p className="tiny muted">{provider.workflow_summary}</p>

              <dl>
                <dt>Required files</dt>
                <dd>
                  <div className="template-tag-list">
                    {provider.required_files.map(file => (
                      <span key={file} className="template-chip">
                        {file}
                      </span>
                    ))}
                  </div>
                </dd>
                <dt>Configured sources</dt>
                <dd>
                  {provider.configured_sources.length > 0
                    ? provider.configured_sources.join(", ")
                    : "None configured in config.json"}
                </dd>
                {provider.template_match && (
                  <>
                    <dt>Local Template</dt>
                    <dd>{provider.template_match}</dd>
                  </>
                )}
              </dl>

              {provider.note && (
                <div className="template-note-box">{provider.note}</div>
              )}
            </article>
          );
        })}
      </div>
    </section>
  );
}
