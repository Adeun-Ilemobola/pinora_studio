import {
  AlertTriangle,
  Code2,
  FolderOpen,
  HardDrive,
  ShieldAlert,
} from "lucide-react";
import { CopyPath } from "@/components/common";
import {
  describeMigrationStatus,
  describeStoreStatus,
  formatBytes,
  type StudioPathScope,
  type StudioStorageInfo,
} from "@/services/studio";

export interface StorageMigrationTabProps {
  storage: StudioStorageInfo;
  onOpenPath: (
    scope: StudioPathScope,
    relativePath: string,
    editor: boolean
  ) => void;
}

export function StorageMigrationTab({
  storage,
  onOpenPath,
}: StorageMigrationTabProps) {
  const storeBadge = describeStoreStatus(storage.store_status);
  const migrationBadge = describeMigrationStatus(storage.migration.status);

  return (
    <div className="studio-stack">
      <section className="surface studio-panel">
        <header className="studio-panel-head">
          <div className="studio-card-title">
            <HardDrive size={16} />
            <h2>Application storage (read-only view)</h2>
          </div>
          <span className={`repo-pill tone-${storeBadge.tone}`}>{storeBadge.label}</span>
        </header>
        <p className="muted">
          Safe visibility into Pinora Studio persistence, atomic backup files, and concurrency locks. Studio never resets or deletes user data silently.
        </p>

        <dl className="studio-kv-list studio-kv-wide">
          <div>
            <dt>Active data directory</dt>
            <dd>
              <CopyPath value={storage.app_data_dir} />
            </dd>
          </div>
          <div>
            <dt>Active store file</dt>
            <dd>
              <CopyPath value={storage.active_store_path} />
            </dd>
          </div>
          <div>
            <dt>Schema version &amp; size</dt>
            <dd className="mono">
              {storage.schema_version != null
                ? `v${storage.schema_version}`
                : "—"}{" "}
              · {formatBytes(storage.store_size_bytes)}
            </dd>
          </div>
          <div>
            <dt>Backup file</dt>
            <dd>
              <CopyPath value={storage.backup_path} />
              <span className="muted studio-inline-meta">
                {storage.backup_exists ? "Backup present" : "No backup yet"}
              </span>
            </dd>
          </div>
          <div>
            <dt>Storage home override</dt>
            <dd>
              {storage.pinora_studio_home_override
                ? "Active (PINORA_STUDIO_HOME)"
                : "Default Tauri app data path"}
            </dd>
          </div>
          <div>
            <dt>Lock files</dt>
            <dd>
              Store lock: {storage.store_lock_present ? "present" : "clear"} ·
              Runner lock: {storage.runner_lock_present ? "present" : "clear"}
            </dd>
          </div>
          <div>
            <dt>Logs directory</dt>
            <dd>
              {storage.log_dir ? (
                <CopyPath value={storage.log_dir} />
              ) : (
                <span className="muted">Not detected</span>
              )}
            </dd>
          </div>
        </dl>

        <div className="studio-action-row">
          <button
            type="button"
            className="btn"
            onClick={() => onOpenPath("storage", ".", false)}
          >
            <FolderOpen size={15} />
            <span>Open data folder</span>
          </button>
          <button
            type="button"
            className="btn ghost"
            onClick={() => onOpenPath("storage", "studio.json", true)}
          >
            <Code2 size={15} />
            <span>Open studio.json in editor</span>
          </button>
          {storage.log_dir && (
            <button
              type="button"
              className="btn ghost"
              onClick={() => onOpenPath("logs", ".", false)}
            >
              <FolderOpen size={15} />
              <span>Open logs folder</span>
            </button>
          )}
        </div>
      </section>

      <section className="surface studio-panel">
        <header className="studio-panel-head">
          <div className="studio-card-title">
            <ShieldAlert size={16} />
            <h2>Identifier migration status</h2>
          </div>
          <span className={`repo-pill tone-${migrationBadge.tone}`}>
            {migrationBadge.label}
          </span>
        </header>
        <p className="muted">{storage.migration.detail}</p>

        {storage.migration.requires_user_action && (
          <div className="studio-callout warn" role="alert">
            <AlertTriangle size={16} />
            <div>
              <strong>Manual review recommended.</strong> Both the legacy
              underscore directory (<code>com.adeun.pinora_studio</code>) and
              the normalized directory (<code>com.adeun.pinora-studio</code>)
              require attention. Studio preserved both directories without
              overwriting or deleting either file.
            </div>
          </div>
        )}

        <dl className="studio-kv-list studio-kv-wide">
          <div>
            <dt>Target directory</dt>
            <dd>
              <CopyPath value={storage.migration.target_dir} />
            </dd>
          </div>
          <div>
            <dt>Legacy directory</dt>
            <dd>
              {storage.migration.legacy_dir ? (
                <CopyPath value={storage.migration.legacy_dir} />
              ) : (
                <span className="muted">Not detected</span>
              )}
            </dd>
          </div>
          <div>
            <dt>Backup preserved</dt>
            <dd>{storage.migration.backup_copied ? "Yes" : "No"}</dd>
          </div>
        </dl>

        {storage.legacy_data_dir && (
          <div className="studio-action-row">
            <button
              type="button"
              className="btn ghost"
              onClick={() => onOpenPath("legacy", ".", false)}
            >
              <FolderOpen size={15} />
              <span>Open legacy data folder</span>
            </button>
          </div>
        )}

        {storage.cache_summary.length > 0 && (
          <div className="studio-cache-box">
            <h3>Active in-memory caches</h3>
            <ul>
              {storage.cache_summary.map(line => (
                <li key={line} className="muted">
                  {line}
                </li>
              ))}
            </ul>
          </div>
        )}
      </section>
    </div>
  );
}
