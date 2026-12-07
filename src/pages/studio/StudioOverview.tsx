import {
  AlertTriangle,
  CheckCircle2,
  Cloud,
  Cpu,
  FolderGit2,
  HardDrive,
  HeartPulse,
  Info,
} from "lucide-react";
import { CopyPath } from "@/components/common";
import { formatTimestamp } from "@/services/repositories";
import {
  describeDiagnosticSeverity,
  describeHealthStatus,
  describeMigrationStatus,
  describeVersionComparison,
  type StudioInfoSnapshot,
} from "@/services/studio";

export interface StudioOverviewProps {
  snapshot: StudioInfoSnapshot;
  onSelectTab: (
    tab:
      | "overview"
      | "build"
      | "health"
      | "storage"
      | "diagnostics"
      | "releases"
  ) => void;
  onCheckRemote: () => void;
  refreshing: boolean;
}

export function StudioOverview({
  snapshot,
  onSelectTab,
  onCheckRemote,
  refreshing,
}: StudioOverviewProps) {
  const { build, versions, studio_repo, releases, health, storage } = snapshot;
  const versionBadge = describeVersionComparison(versions.comparison_status);
  const migrationBadge = describeMigrationStatus(storage.migration.status);

  const healthyCount = health.filter(item => item.status === "healthy").length;
  const issueCount = health.filter(
    item =>
      item.status === "warning" ||
      item.status === "incompatible" ||
      item.status === "blocked" ||
      item.status === "missing"
  ).length;
  const uninspectedCount = health.filter(
    item => item.status === "not_inspected"
  ).length;

  return (
    <div className="studio-overview">
      <section className="studio-identity-grid" aria-label="Studio identity layers">
        <article className="surface studio-card">
          <header className="studio-card-head">
            <div className="studio-card-title">
              <Cpu size={16} />
              <h2>Running application</h2>
            </div>
            <span className="repo-pill tone-accent">v{build.version}</span>
          </header>
          <p className="muted studio-card-lead">
            Compile-time metadata embedded inside this executing binary.
          </p>
          <dl className="studio-kv-list">
            <div>
              <dt>Identifier</dt>
              <dd className="mono">{build.identifier}</dd>
            </div>
            <div>
              <dt>Build commit</dt>
              <dd className="mono">
                {build.git_short_sha ?? "unavailable"}
                {build.git_branch ? ` (${build.git_branch})` : ""}
              </dd>
            </div>
            <div>
              <dt>Build state</dt>
              <dd>
                {build.git_dirty === "true"
                  ? "Dirty tree at build"
                  : build.git_dirty === "false"
                    ? "Clean tree at build"
                    : "Unknown"}
              </dd>
            </div>
            <div>
              <dt>Profile / Target</dt>
              <dd className="mono">
                {build.profile} · {build.target_os}/{build.target_arch}
              </dd>
            </div>
            <div>
              <dt>Built at</dt>
              <dd className="mono">{build.build_timestamp}</dd>
            </div>
          </dl>
          <div className="studio-card-footer">
            <button
              type="button"
              className="btn ghost"
              onClick={() => onSelectTab("build")}
            >
              Inspect build &amp; versions
            </button>
          </div>
        </article>

        <article className="surface studio-card">
          <header className="studio-card-head">
            <div className="studio-card-title">
              <FolderGit2 size={16} />
              <h2>Local source checkout</h2>
            </div>
            <span className={`repo-pill tone-${versionBadge.tone}`}>
              {versionBadge.label}
            </span>
          </header>
          <p className="muted studio-card-lead">{versions.comparison_detail}</p>
          <dl className="studio-kv-list">
            <div>
              <dt>Checkout path</dt>
              <dd>
                {studio_repo.resolved_local_path ? (
                  <CopyPath value={studio_repo.resolved_local_path} />
                ) : (
                  <span className="muted">Not configured or unavailable</span>
                )}
              </dd>
            </div>
            <div>
              <dt>Active branch</dt>
              <dd className="mono">
                {studio_repo.local.active_branch ??
                  (studio_repo.local.detached_head ? "detached HEAD" : "—")}
              </dd>
            </div>
            <div>
              <dt>HEAD commit</dt>
              <dd className="mono">
                {studio_repo.local.head_commit?.short_sha ?? "—"}
              </dd>
            </div>
            <div>
              <dt>Working tree</dt>
              <dd>
                {studio_repo.local.status === "available"
                  ? studio_repo.local.working_tree.clean
                    ? "Clean"
                    : `${studio_repo.local.working_tree.total} local change(s)`
                  : studio_repo.local.status}
              </dd>
            </div>
            <div>
              <dt>Source versions</dt>
              <dd className="mono">
                pkg {versions.package_json_version ?? "—"} · cargo{" "}
                {versions.cargo_toml_version ?? "—"} · tauri{" "}
                {versions.tauri_conf_version ?? "—"}
              </dd>
            </div>
          </dl>
          <div className="studio-card-footer">
            <button
              type="button"
              className="btn ghost"
              onClick={() => onSelectTab("build")}
            >
              View version matrix
            </button>
          </div>
        </article>

        <article className="surface studio-card">
          <header className="studio-card-head">
            <div className="studio-card-title">
              <Cloud size={16} />
              <h2>Remote GitHub &amp; releases</h2>
            </div>
            <span
              className={`repo-pill tone-${
                releases.remote_status === "available"
                  ? "ok"
                  : releases.remote_status === "not_checked"
                    ? "muted"
                    : "warn"
              }`}
            >
              {releases.remote_status.replace(/_/g, " ")}
            </span>
          </header>
          <p className="muted studio-card-lead">{releases.note}</p>
          <dl className="studio-kv-list">
            <div>
              <dt>Default branch</dt>
              <dd className="mono">{releases.remote_default_branch ?? "—"}</dd>
            </div>
            <div>
              <dt>Published stable</dt>
              <dd className="mono">
                {releases.latest_stable_release ?? "None published"}
              </dd>
            </div>
            <div>
              <dt>Prerelease</dt>
              <dd className="mono">
                {releases.latest_prerelease ?? "None published"}
              </dd>
            </div>
            <div>
              <dt>Published / Tags</dt>
              <dd>
                {releases.releases.length} release(s) · {releases.tags.length}{" "}
                tag(s)
              </dd>
            </div>
            <div>
              <dt>Last inspected</dt>
              <dd>{formatTimestamp(snapshot.inspected_at)}</dd>
            </div>
          </dl>
          <div className="studio-card-footer">
            <button
              type="button"
              className="btn ghost"
              disabled={refreshing}
              onClick={onCheckRemote}
            >
              Check GitHub
            </button>
            <button
              type="button"
              className="btn ghost"
              onClick={() => onSelectTab("releases")}
            >
              Releases &amp; tags
            </button>
          </div>
        </article>
      </section>

      <section className="studio-summary-split">
        <article className="surface studio-panel">
          <header className="studio-panel-head">
            <div className="studio-card-title">
              <HeartPulse size={16} />
              <h2>Ecosystem health snapshot</h2>
            </div>
            <button
              type="button"
              className="btn ghost"
              onClick={() => onSelectTab("health")}
            >
              Inspect all ({health.length})
            </button>
          </header>
          <p className="muted">
            {healthyCount} healthy · {issueCount} needing attention ·{" "}
            {uninspectedCount} not yet inspected in this session.
          </p>
          <ul className="studio-compact-list">
            {health.map(item => {
              const badge = describeHealthStatus(item.status);
              return (
                <li key={item.id} className="studio-compact-row">
                  <div>
                    <strong>{item.name}</strong>
                    <p className="muted">{item.summary}</p>
                  </div>
                  <span className={`repo-pill tone-${badge.tone}`}>{badge.label}</span>
                </li>
              );
            })}
          </ul>
        </article>

        <article className="surface studio-panel">
          <header className="studio-panel-head">
            <div className="studio-card-title">
              <HardDrive size={16} />
              <h2>Storage &amp; diagnostics</h2>
            </div>
            <button
              type="button"
              className="btn ghost"
              onClick={() => onSelectTab("storage")}
            >
              Storage details
            </button>
          </header>

          <div className="studio-inline-status">
            <span className={`repo-pill tone-${migrationBadge.tone}`}>
              {migrationBadge.label}
            </span>
            <span className="muted">{storage.migration.detail}</span>
          </div>

          {snapshot.diagnostics.length === 0 ? (
            <div className="studio-clean-note">
              <CheckCircle2 size={16} />
              <span>No warnings or errors reported by Studio self-checks.</span>
            </div>
          ) : (
            <ul className="studio-compact-list">
              {snapshot.diagnostics.slice(0, 5).map(diag => {
                const badge = describeDiagnosticSeverity(diag.severity);
                return (
                  <li key={diag.id} className="studio-compact-row">
                    <div className="studio-diag-body">
                      <div className="studio-diag-title">
                        {diag.severity === "error" ||
                        diag.severity === "warning" ? (
                          <AlertTriangle size={14} />
                        ) : (
                          <Info size={14} />
                        )}
                        <strong>{diag.title}</strong>
                      </div>
                      <p className="muted">{diag.detail}</p>
                    </div>
                    <span className={`repo-pill tone-${badge.tone}`}>{badge.label}</span>
                  </li>
                );
              })}
            </ul>
          )}

          <div className="studio-card-footer">
            <button
              type="button"
              className="btn"
              onClick={() => onSelectTab("diagnostics")}
            >
              Preview &amp; export redacted diagnostics
            </button>
          </div>
        </article>
      </section>
    </div>
  );
}
