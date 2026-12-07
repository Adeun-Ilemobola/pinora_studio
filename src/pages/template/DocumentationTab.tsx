import { BookOpen, Code2, ExternalLink, FolderOpen, TestTube2 } from "lucide-react";
import { EmptyState } from "@/components/common";
import {
  formatFileSize,
  type TemplateWorkspaceSnapshot,
} from "@/services/template";

export interface DocumentationTabProps {
  snapshot: TemplateWorkspaceSnapshot;
  onOpenPath: (relativePath: string, editor: boolean) => void;
  onOpenGitHub: (url: string) => void;
}

export function DocumentationTab({
  snapshot,
  onOpenPath,
  onOpenGitHub,
}: DocumentationTabProps) {
  const { docs, tests } = snapshot;

  return (
    <section>
      <div className="surface repo-panel">
        <span className="eyebrow">Test suites & CI workflows</span>
        <h3>Discovered test locations ({tests.length})</h3>
        <p className="tiny muted" style={{ marginBottom: 10 }}>
          Metadata-only inventory. Tests are never executed automatically during
          discovery.
        </p>

        {tests.length === 0 ? (
          <EmptyState
            icon={<TestTube2 size={24} />}
            title="No test suites detected"
            description="No host firmware tests, protocol tests, UI tests, or workflow files were found."
          />
        ) : (
          <div className="repo-list-table">
            {tests.map(item => (
              <div key={item.id} className="repo-row">
                <div className="repo-row-main">
                  <strong>{item.name}</strong>
                  <p>
                    <code>{item.relative_path}</code> · {item.file_count}{" "}
                    {item.file_count === 1 ? "file" : "files"}
                    {item.runner_hint ? ` · Run: ${item.runner_hint}` : ""}
                  </p>
                  {item.note && <p>{item.note}</p>}
                </div>
                <div className="repo-row-meta">
                  <span className="repo-pill">{item.category}</span>
                  <button
                    type="button"
                    className="btn small"
                    onClick={() => onOpenPath(item.relative_path, false)}
                  >
                    <FolderOpen size={13} />
                  </button>
                  <button
                    type="button"
                    className="btn small"
                    onClick={() => onOpenPath(item.relative_path, true)}
                  >
                    <Code2 size={13} />
                    VS Code
                  </button>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>

      <div className="surface repo-panel" style={{ marginTop: 14 }}>
        <span className="eyebrow">Documentation inventory</span>
        <h3>Template docs & guides ({docs.length})</h3>
        <p className="tiny muted" style={{ marginBottom: 10 }}>
          Document contents are not preloaded into memory. Open individual
          Markdown files in VS Code or view committed copies on GitHub.
        </p>

        {docs.length === 0 ? (
          <EmptyState
            icon={<BookOpen size={24} />}
            title="No Markdown documentation found"
            description="No README, architecture, transport, audit, or release Markdown files were discovered."
          />
        ) : (
          <div className="repo-list-table">
            {docs.map(doc => (
              <div key={doc.id} className="repo-row">
                <div className="repo-row-main">
                  <strong>{doc.title}</strong>
                  <p>
                    <code>{doc.relative_path}</code> ·{" "}
                    {formatFileSize(doc.size_bytes)}
                  </p>
                </div>
                <div className="repo-row-meta">
                  <span className="repo-pill">{doc.category}</span>
                  <button
                    type="button"
                    className="btn small"
                    onClick={() => onOpenPath(doc.relative_path, true)}
                  >
                    <Code2 size={13} />
                    VS Code
                  </button>
                  {doc.github_url && (
                    <button
                      type="button"
                      className="btn small"
                      onClick={() => onOpenGitHub(doc.github_url!)}
                    >
                      <ExternalLink size={13} />
                    </button>
                  )}
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </section>
  );
}
