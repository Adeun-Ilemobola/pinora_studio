import { Code2, ExternalLink, FolderOpen, GitBranch, Layers } from "lucide-react";
import { CopyPath } from "@/components/common";
import {
  describeExecutableStatus,
  type CliManagementSnapshot,
} from "@/services/cli";
import { describeLocalStatus, describeRemoteStatus } from "@/services/repositories";
import { ExecutableStatus } from "./ExecutableStatus";

export interface CliOverviewProps {
  snapshot: CliManagementSnapshot;
  onConfigureExecutable: () => void;
  onOpenCliPath: (relativePath: string, editor: boolean) => void;
  onOpenRepository: () => void;
  onOpenTemplate: () => void;
  onOpenGitHub: (url: string) => void;
}

export function CliOverview({
  snapshot,
  onConfigureExecutable,
  onOpenCliPath,
  onOpenRepository,
  onOpenTemplate,
  onOpenGitHub,
}: CliOverviewProps) {
  const { executable, source, repository } = snapshot;
  const execBadge = describeExecutableStatus(executable.status);
  const localBadge = describeLocalStatus(repository.local);
  const remoteBadge = describeRemoteStatus(repository.remote);

  return (
    <section>
      <div className="cli-version-grid">
        <article className="surface repo-panel">
          <span className="eyebrow">Installed binary</span>
          <h3>{executable.reported_version ?? "Unavailable"}</h3>
          <div className="repo-badges" style={{ marginBottom: 10 }}>
            <span className={`repo-pill tone-${execBadge.tone}`}>
              {execBadge.label}
            </span>
            <span className="repo-pill">
              {executable.supported_commands.length} commands
            </span>
          </div>
          <p className="tiny muted">
            {executable.resolved_path ?? "No executable discovered."}
          </p>
        </article>

        <article className="surface repo-panel">
          <span className="eyebrow">Local CLI source</span>
          <h3>
            {source.manifest_version
              ? `v${source.manifest_version}`
              : "Source unavailable"}
          </h3>
          <div className="repo-badges" style={{ marginBottom: 10 }}>
            <span className={`repo-pill tone-${localBadge.tone}`}>
              {localBadge.label}
            </span>
            {source.available && (
              <span className="repo-pill tone-accent">
                {source.source_commands.length} clap commands
              </span>
            )}
          </div>
          <p className="tiny muted">
            {repository.local.active_branch
              ? `Branch ${repository.local.active_branch} @ ${repository.local.head_commit?.short_sha ?? "?"}`
              : "Configure local pinora_cli checkout in Repositories."}
          </p>
        </article>

        <article className="surface repo-panel">
          <span className="eyebrow">Remote GitHub repository</span>
          <h3>{repository.remote.default_branch ?? "Not loaded yet"}</h3>
          <div className="repo-badges" style={{ marginBottom: 10 }}>
            <span className={`repo-pill tone-${remoteBadge.tone}`}>
              {remoteBadge.label}
            </span>
            {repository.remote.tags.length > 0 && (
              <span className="repo-pill">
                {repository.remote.tags.length} tags
              </span>
            )}
          </div>
          <p className="tiny muted">
            {repository.remote.branches.length > 0
              ? `${repository.remote.branches.length} remote branch(es) observed`
              : "Local CLI inspection stays offline by default (0 GitHub calls)."}
          </p>
        </article>
      </div>

      <div className="template-grid-2" style={{ marginTop: 14 }}>
        <ExecutableStatus
          executable={executable}
          onConfigureExecutable={onConfigureExecutable}
        />

        <div className="surface repo-panel">
          <div className="repo-toolbar" style={{ marginBottom: 10 }}>
            <div>
              <span className="eyebrow">Local source checkout</span>
              <h3 style={{ marginBottom: 0 }}>
                {source.crate_name ?? "pinora_cli"}
              </h3>
            </div>
            <div className="actions">
              <button
                type="button"
                className="btn small"
                onClick={onOpenRepository}
              >
                <GitBranch size={13} />
                Repo details
              </button>
              <button
                type="button"
                className="btn small"
                onClick={() => onOpenGitHub(repository.remote_url)}
              >
                <ExternalLink size={13} />
                GitHub
              </button>
            </div>
          </div>

          <dl>
            <dt>Local path</dt>
            <dd>
              {source.root_path ? (
                <CopyPath value={source.root_path} />
              ) : (
                <span className="muted">Not configured</span>
              )}
            </dd>
            <dt>Package / edition</dt>
            <dd>
              {source.crate_name ?? "—"} v{source.manifest_version ?? "?"} (Rust{" "}
              {source.edition ?? "?"}
              {source.clap_version ? ` · clap ${source.clap_version}` : ""})
            </dd>
            <dt>Source capabilities</dt>
            <dd>
              <div className="template-tag-list">
                {source.supports_versioned_config && (
                  <span className="template-chip">config.json v1</span>
                )}
                {source.supports_versioned_projects && (
                  <span className="template-chip">projects.json + v2</span>
                )}
                {source.supports_json_envelope && (
                  <span className="template-chip">--json envelope</span>
                )}
                {source.implemented_providers.map(p => (
                  <span key={p} className="template-chip">
                    provider:{p}
                  </span>
                ))}
              </div>
            </dd>
            <dt>Registry summary</dt>
            <dd>{snapshot.registry.consistency_summary}</dd>
            <dt>Config profile</dt>
            <dd>
              <code>{snapshot.configuration.active_profile ?? "none"}</code> (
              {snapshot.configuration.status})
            </dd>
          </dl>

          <div className="actions" style={{ marginTop: 14 }}>
            {source.available && (
              <>
                <button
                  type="button"
                  className="btn small"
                  onClick={() => onOpenCliPath(".", false)}
                >
                  <FolderOpen size={13} />
                  Open folder
                </button>
                <button
                  type="button"
                  className="btn small"
                  onClick={() => onOpenCliPath(".", true)}
                >
                  <Code2 size={13} />
                  Open in VS Code
                </button>
              </>
            )}
            <button
              type="button"
              className="btn small"
              onClick={onOpenTemplate}
            >
              <Layers size={13} />
              Template Workspace
            </button>
          </div>
        </div>
      </div>

      {source.docs.length > 0 && (
        <div className="surface repo-panel" style={{ marginTop: 14 }}>
          <span className="eyebrow">CLI documentation</span>
          <h3>Local source documentation ({source.docs.length})</h3>
          <div className="template-tag-list">
            {source.docs.map(doc => (
              <button
                key={doc.relative_path}
                type="button"
                className="btn small"
                onClick={() => onOpenCliPath(doc.relative_path, true)}
              >
                <Code2 size={13} />
                {doc.relative_path}
              </button>
            ))}
          </div>
        </div>
      )}
    </section>
  );
}
