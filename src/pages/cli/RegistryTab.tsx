import { ArrowRight, Database } from "lucide-react";
import { CopyPath, EmptyState } from "@/components/common";
import type { CliRegistryInfo } from "@/services/cli";

export interface RegistryTabProps {
  registry: CliRegistryInfo;
  knownStudioProjectKeys: Set<string>;
  onOpenProject: (key: string) => void;
}

export function RegistryTab({
  registry,
  knownStudioProjectKeys,
  onOpenProject,
}: RegistryTabProps) {
  return (
    <section>
      <div className="template-grid-2">
        <div className="surface repo-panel">
          <span className="eyebrow">Legacy CLI registry</span>
          <h3>esp_rust_projects.json</h3>
          <dl>
            <dt>Status</dt>
            <dd>
              <span
                className={`repo-pill tone-${
                  registry.legacy_registry_status === "valid"
                    ? "ok"
                    : registry.legacy_registry_status === "missing"
                      ? "muted"
                      : "error"
                }`}
              >
                {registry.legacy_registry_status}
              </span>
            </dd>
            <dt>Location</dt>
            <dd>
              <CopyPath value={registry.legacy_registry_path} />
            </dd>
            <dt>Entries</dt>
            <dd>{registry.legacy_entry_count}</dd>
            <dt>PINORA_HOME</dt>
            <dd>
              <code>{registry.pinora_home_override ?? "Not set (using HOME)"}</code>
            </dd>
          </dl>
        </div>

        <div className="surface repo-panel">
          <span className="eyebrow">Versioned CLI project index</span>
          <h3>projects.json</h3>
          <dl>
            <dt>Status</dt>
            <dd>
              <span
                className={`repo-pill tone-${
                  registry.versioned_index_status === "valid"
                    ? "ok"
                    : registry.versioned_index_status === "missing"
                      ? "muted"
                      : "error"
                }`}
              >
                {registry.versioned_index_status}
              </span>
            </dd>
            <dt>Location</dt>
            <dd>
              <CopyPath value={registry.versioned_index_path} />
            </dd>
            <dt>Schema & entries</dt>
            <dd>
              {registry.versioned_schema_version
                ? `schema v${registry.versioned_schema_version} · ${registry.versioned_entry_count} entries`
                : "Not initialized yet"}
              {registry.unresolved_legacy_count > 0 &&
                ` (${registry.unresolved_legacy_count} unresolved legacy)`}
            </dd>
            <dt>Consistency</dt>
            <dd>{registry.consistency_summary}</dd>
          </dl>
        </div>
      </div>

      <div className="surface repo-panel" style={{ marginTop: 14 }}>
        <span className="eyebrow">Registered projects (read-only)</span>
        <h3>Discovered registry entries ({registry.entries.length})</h3>
        <p className="tiny muted" style={{ marginBottom: 12 }}>
          Studio reads CLI registries strictly read-only and never migrates,
          deletes, or rewrites project records automatically.
        </p>

        {registry.entries.length === 0 ? (
          <EmptyState
            icon={<Database size={24} />}
            title="No registered CLI projects found"
            description="Projects created with Pinora CLI appear here automatically once registered."
          />
        ) : (
          <div className="repo-list-table">
            {registry.entries.map(entry => {
              const statusTone =
                entry.status === "ok"
                  ? "ok"
                  : entry.status === "legacy_absolute"
                    ? "accent"
                    : entry.status === "missing" || entry.status === "duplicate_id"
                      ? "warn"
                      : "error";
              const canOpenInStudio =
                entry.studio_project_key !== null &&
                knownStudioProjectKeys.has(entry.studio_project_key);

              return (
                <div
                  key={`${entry.id}|${entry.root}`}
                  className="repo-row"
                >
                  <div className="repo-row-main">
                    <strong>{entry.name}</strong>
                    <p>
                      <code>{entry.root}</code>
                    </p>
                    <p className="tiny muted">
                      UUID: <code>{entry.id}</code> · config:{" "}
                      <code>{entry.project_config_schema}</code>
                      {entry.has_pinora_toml ? " · pinora.toml present" : ""}
                    </p>
                    {entry.note && (
                      <p className="tiny" style={{ color: "var(--warning)" }}>
                        {entry.note}
                      </p>
                    )}
                  </div>
                  <div className="repo-row-meta">
                    <span className={`repo-pill tone-${statusTone}`}>
                      {entry.status}
                    </span>
                    <span className="repo-pill">{entry.source}</span>
                    {canOpenInStudio && entry.studio_project_key && (
                      <button
                        type="button"
                        className="btn small"
                        onClick={() => onOpenProject(entry.studio_project_key!)}
                      >
                        Open project
                        <ArrowRight size={13} />
                      </button>
                    )}
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>
    </section>
  );
}
