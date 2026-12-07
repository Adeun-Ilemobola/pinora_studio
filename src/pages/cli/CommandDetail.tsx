import { Copy } from "lucide-react";
import { bridge } from "@/services/bridge";
import type { CliCommandInfo } from "@/services/cli";

export interface CommandDetailProps {
  command: CliCommandInfo;
  onCopied: (message: string) => void;
}

export function CommandDetail({ command, onCopied }: CommandDetailProps) {
  const copyInvocation = async () => {
    try {
      await bridge.copy(command.invocation);
      onCopied(`Copied command: ${command.invocation}`);
    } catch {
      onCopied("Unable to copy command to clipboard.");
    }
  };

  return (
    <aside className="surface repo-panel" aria-label="Command details">
      <div className="repo-toolbar" style={{ marginBottom: 10 }}>
        <div>
          <span className="eyebrow">{command.category}</span>
          <h3 style={{ marginBottom: 0 }}>pinora {command.name}</h3>
        </div>
        <button
          type="button"
          className="btn small"
          onClick={() => void copyInvocation()}
        >
          <Copy size={13} />
          Copy
        </button>
      </div>

      <code className="template-cmd-code">{command.invocation}</code>
      <p className="tiny muted" style={{ marginTop: 10, marginBottom: 12 }}>
        {command.summary}
      </p>

      <div className="repo-badges" style={{ marginBottom: 12 }}>
        <span
          className={`repo-pill tone-${command.available_in_installed ? "ok" : "error"}`}
        >
          {command.available_in_installed
            ? "In installed binary"
            : "Missing in installed"}
        </span>
        <span
          className={`repo-pill tone-${command.available_in_source ? "accent" : "muted"}`}
        >
          {command.available_in_source ? "In local source" : "Not in source"}
        </span>
        {command.studio_integrated && (
          <span className="repo-pill tone-ok">Studio adapter</span>
        )}
        {command.writes_hardware && (
          <span className="repo-pill tone-warn">Hardware write</span>
        )}
      </div>

      <dl>
        <dt>Evidence</dt>
        <dd>{command.evidence}</dd>
        {command.subcommands.length > 0 && (
          <>
            <dt>Subcommands</dt>
            <dd>
              <div className="template-tag-list">
                {command.subcommands.map(sub => (
                  <span key={sub} className="template-chip">
                    {sub}
                  </span>
                ))}
              </div>
            </dd>
          </>
        )}
        {command.arguments.length > 0 && (
          <>
            <dt>Arguments</dt>
            <dd>{command.arguments.join(", ")}</dd>
          </>
        )}
        {command.flags.length > 0 && (
          <>
            <dt>Flags</dt>
            <dd>
              <div className="template-tag-list">
                {command.flags.map(flag => (
                  <span key={flag} className="template-chip">
                    {flag}
                  </span>
                ))}
              </div>
            </dd>
          </>
        )}
        {command.prerequisites.length > 0 && (
          <>
            <dt>Prerequisites</dt>
            <dd>{command.prerequisites.join(" · ")}</dd>
          </>
        )}
      </dl>

      {command.limitation && (
        <div className="template-note-box" style={{ marginTop: 12 }}>
          {command.limitation}
        </div>
      )}
    </aside>
  );
}
