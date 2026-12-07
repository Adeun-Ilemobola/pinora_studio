import { Cpu, GitCommitHorizontal, ShieldCheck } from "lucide-react";
import {
  describeVersionComparison,
  type StudioInfoSnapshot,
} from "@/services/studio";

export interface BuildAndVersionsTabProps {
  snapshot: StudioInfoSnapshot;
}

export function BuildAndVersionsTab({ snapshot }: BuildAndVersionsTabProps) {
  const { build, versions, studio_repo, capabilities } = snapshot;
  const comparison = describeVersionComparison(versions.comparison_status);

  const versionSources = [
    {
      label: "Running executable (embedded)",
      value: versions.running_version,
      note: "Compiled into the running Pinora Studio binary from Cargo metadata.",
      matches: true,
    },
    {
      label: "package.json (authoritative source)",
      value: versions.package_json_version ?? "Unavailable",
      note: "Frontend workspace package manifest in local Studio checkout.",
      matches: versions.package_json_version === versions.running_version,
    },
    {
      label: "src-tauri/Cargo.toml",
      value: versions.cargo_toml_version ?? "Unavailable",
      note: "Rust backend crate version in local Studio checkout.",
      matches: versions.cargo_toml_version === versions.running_version,
    },
    {
      label: "src-tauri/tauri.conf.json",
      value: versions.tauri_conf_version ?? "Unavailable",
      note: "Tauri desktop bundle version in local Studio checkout.",
      matches: versions.tauri_conf_version === versions.running_version,
    },
  ];

  return (
    <div className="studio-stack">
      <section className="surface studio-panel">
        <header className="studio-panel-head">
          <div className="studio-card-title">
            <Cpu size={16} />
            <h2>Embedded build metadata</h2>
          </div>
          <span className="repo-pill tone-accent">{build.profile}</span>
        </header>
        <p className="muted">
          Captured deterministically at compile time by <code>src-tauri/build.rs</code>. Contains no personal paths, tokens, or unrelated host environment variables.
        </p>

        <div className="studio-meta-grid">
          <div className="studio-meta-item">
            <span className="studio-meta-label">Application name</span>
            <strong>{build.app_name}</strong>
          </div>
          <div className="studio-meta-item">
            <span className="studio-meta-label">Application version</span>
            <strong className="mono">{build.version}</strong>
          </div>
          <div className="studio-meta-item">
            <span className="studio-meta-label">Bundle identifier</span>
            <strong className="mono">{build.identifier}</strong>
          </div>
          <div className="studio-meta-item">
            <span className="studio-meta-label">Git commit SHA</span>
            <strong className="mono">{build.git_sha ?? "Unavailable"}</strong>
          </div>
          <div className="studio-meta-item">
            <span className="studio-meta-label">Git branch at build</span>
            <strong className="mono">{build.git_branch ?? "Unavailable"}</strong>
          </div>
          <div className="studio-meta-item">
            <span className="studio-meta-label">Working tree at build</span>
            <strong>
              {build.git_dirty === "true"
                ? "Dirty (uncommitted changes)"
                : build.git_dirty === "false"
                  ? "Clean"
                  : "Unknown"}
            </strong>
          </div>
          <div className="studio-meta-item">
            <span className="studio-meta-label">Build timestamp (UTC)</span>
            <strong className="mono">{build.build_timestamp}</strong>
          </div>
          <div className="studio-meta-item">
            <span className="studio-meta-label">Timestamp source</span>
            <strong className="mono">{build.build_timestamp_source}</strong>
          </div>
          <div className="studio-meta-item">
            <span className="studio-meta-label">Target triple</span>
            <strong className="mono">{build.target}</strong>
          </div>
          <div className="studio-meta-item">
            <span className="studio-meta-label">Platform / architecture</span>
            <strong className="mono">
              {build.target_os} / {build.target_arch}
            </strong>
          </div>
          <div className="studio-meta-item">
            <span className="studio-meta-label">Rust compiler</span>
            <strong className="mono">{build.rustc_version}</strong>
          </div>
          <div className="studio-meta-item">
            <span className="studio-meta-label">Runtime capabilities</span>
            <strong className="mono">
              {capabilities.platform} · tree-stop{" "}
              {capabilities.supports_tree_stop ? "supported" : "unavailable"}
            </strong>
          </div>
        </div>
      </section>

      <section className="surface studio-panel">
        <header className="studio-panel-head">
          <div className="studio-card-title">
            <GitCommitHorizontal size={16} />
            <h2>Running build vs local source alignment</h2>
          </div>
          <span className={`repo-pill tone-${comparison.tone}`}>{comparison.label}</span>
        </header>
        <p className="muted">{versions.comparison_detail}</p>

        <div className="studio-version-table">
          {versionSources.map(row => (
            <div key={row.label} className="studio-version-row">
              <div>
                <strong>{row.label}</strong>
                <p className="muted">{row.note}</p>
              </div>
              <div className="studio-version-right">
                <span className="mono">{row.value}</span>
                {versions.source_available && (
                  <span
                    className={`repo-pill tone-${row.matches ? "ok" : "warn"}`}
                  >
                    {row.matches ? "Matches running" : "Differs"}
                  </span>
                )}
              </div>
            </div>
          ))}
        </div>

        <div className="studio-commit-compare">
          <ShieldCheck size={16} />
          <div>
            <strong>Commit comparison:</strong>{" "}
            <span className="mono">
              running {build.git_short_sha ?? "unknown"}
            </span>{" "}
            vs{" "}
            <span className="mono">
              source {studio_repo.local.head_commit?.short_sha ?? "unavailable"}
            </span>
            {versions.running_matches_source_commit === true &&
              " — running binary matches the local checkout HEAD."}
            {versions.running_matches_source_commit === false &&
              " — local checkout has moved since this binary was built."}
            {versions.running_matches_source_commit == null &&
              " — commit comparison unavailable."}
          </div>
        </div>
      </section>
    </div>
  );
}
