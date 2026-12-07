import { Settings2 } from "lucide-react";
import { CopyPath } from "@/components/common";
import {
  describeDiscoverySource,
  describeExecutableStatus,
  type CliExecutableInfo,
} from "@/services/cli";

export interface ExecutableStatusProps {
  executable: CliExecutableInfo;
  onConfigureExecutable: () => void;
}

export function ExecutableStatus({
  executable,
  onConfigureExecutable,
}: ExecutableStatusProps) {
  const badge = describeExecutableStatus(executable.status);

  return (
    <div className="surface repo-panel">
      <div className="repo-toolbar" style={{ marginBottom: 10 }}>
        <div>
          <span className="eyebrow">Installed executable</span>
          <h3 style={{ marginBottom: 0 }}>
            {executable.binary_name ?? "No CLI executable found"}
          </h3>
        </div>
        <div className="actions">
          <span className={`repo-pill tone-${badge.tone}`}>{badge.label}</span>
          <button
            type="button"
            className="btn small"
            onClick={onConfigureExecutable}
          >
            <Settings2 size={13} />
            Configure path
          </button>
        </div>
      </div>

      <dl>
        <dt>Discovery source</dt>
        <dd>{describeDiscoverySource(executable.discovery_source)}</dd>
        <dt>Resolved path</dt>
        <dd>
          {executable.resolved_path ? (
            <CopyPath value={executable.resolved_path} />
          ) : (
            <span className="muted">Not found on disk</span>
          )}
        </dd>
        <dt>Reported version</dt>
        <dd>
          <code>{executable.reported_version ?? "Unavailable"}</code>
        </dd>
        <dt>Verified commands</dt>
        <dd>
          {executable.supported_commands.length > 0
            ? `${executable.supported_commands.length} observed (${executable.supported_commands.slice(0, 8).join(", ")}${executable.supported_commands.length > 8 ? "…" : ""})`
            : "None verified"}
        </dd>
        {executable.missing_capabilities.length > 0 && (
          <>
            <dt>Missing for Studio</dt>
            <dd>
              <div className="template-tag-list">
                {executable.missing_capabilities.map(tok => (
                  <span key={tok} className="repo-pill tone-error">
                    {tok}
                  </span>
                ))}
              </div>
            </dd>
          </>
        )}
        <dt>Contract detail</dt>
        <dd>{executable.detail}</dd>
        <dt>Build provenance</dt>
        <dd className="muted">{executable.provenance_note}</dd>
      </dl>
    </div>
  );
}
