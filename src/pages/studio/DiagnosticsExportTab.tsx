import {
  AlertTriangle,
  Check,
  Copy,
  Download,
  FileText,
  Info,
  RefreshCw,
  ShieldCheck,
} from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { ErrorBox } from "@/components/common";
import {
  describeDiagnosticSeverity,
  formatBytes,
  studioBridge,
  type DiagnosticExportFormat,
  type DiagnosticExportPreview,
  type StudioDiagnosticItem,
} from "@/services/studio";

export interface DiagnosticsExportTabProps {
  diagnostics: StudioDiagnosticItem[];
  onNotice: (message: string) => void;
}

export function DiagnosticsExportTab({
  diagnostics,
  onNotice,
}: DiagnosticsExportTabProps) {
  const [format, setFormat] = useState<DiagnosticExportFormat>("markdown");
  const [includeLocalPaths, setIncludeLocalPaths] = useState(false);
  const [preview, setPreview] = useState<DiagnosticExportPreview | null>(null);
  const [loading, setLoading] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [copied, setCopied] = useState(false);
  const [error, setError] = useState("");

  const loadPreview = useCallback(
    async (nextFormat: DiagnosticExportFormat, nextPaths: boolean) => {
      setLoading(true);
      setError("");
      try {
        const result = await studioBridge.previewExport(nextFormat, nextPaths);
        setPreview(result);
      } catch (err) {
        setError(String(err));
      } finally {
        setLoading(false);
      }
    },
    []
  );

  useEffect(() => {
    void loadPreview(format, includeLocalPaths);
  }, [format, includeLocalPaths, loadPreview]);

  const handleCopy = async () => {
    if (!preview) {
      return;
    }
    try {
      await navigator.clipboard.writeText(preview.content);
      setCopied(true);
      onNotice("Copied redacted diagnostic report to clipboard.");
      window.setTimeout(() => setCopied(false), 1600);
    } catch (err) {
      setError(`Could not copy to clipboard: ${String(err)}`);
    }
  };

  const handleExport = async () => {
    setExporting(true);
    setError("");
    try {
      const savedPath = await studioBridge.exportReport(
        format,
        includeLocalPaths
      );
      if (savedPath) {
        onNotice(`Saved diagnostic report to ${savedPath}`);
      }
    } catch (err) {
      setError(String(err));
    } finally {
      setExporting(false);
    }
  };

  return (
    <div className="studio-stack">
      <section className="surface studio-panel">
        <header className="studio-panel-head">
          <div className="studio-card-title">
            <Info size={16} />
            <h2>Active diagnostics ({diagnostics.length})</h2>
          </div>
        </header>

        {diagnostics.length === 0 ? (
          <p className="muted">
            No Studio diagnostic warnings or errors were recorded during the latest inspection.
          </p>
        ) : (
          <ul className="studio-compact-list">
            {diagnostics.map(item => {
              const badge = describeDiagnosticSeverity(item.severity);
              return (
                <li key={item.id} className="studio-compact-row">
                  <div className="studio-diag-body">
                    <div className="studio-diag-title">
                      {item.severity === "error" ||
                      item.severity === "warning" ? (
                        <AlertTriangle size={14} />
                      ) : (
                        <Info size={14} />
                      )}
                      <strong>{item.title}</strong>
                      <span className="studio-meta-label">
                        {item.category}
                      </span>
                    </div>
                    <p className="muted">{item.detail}</p>
                  </div>
                  <span className={`badge ${badge.tone}`}>{badge.label}</span>
                </li>
              );
            })}
          </ul>
        )}
      </section>

      <section className="surface studio-panel">
        <header className="studio-panel-head">
          <div className="studio-card-title">
            <FileText size={16} />
            <h2>Export redacted diagnostic report</h2>
          </div>
          {preview && (
            <span className="badge muted">
              {preview.format.toUpperCase()} · {formatBytes(preview.byte_length)}
            </span>
          )}
        </header>

        <p className="muted">
          Generate a portable, privacy-safe report for bug reports and maintenance. Tokens, credentials, environment variables, and personal project notes or tasks are always excluded.
        </p>

        <div className="studio-export-controls">
          <div className="studio-format-toggle" role="group" aria-label="Export format">
            <button
              type="button"
              className={format === "markdown" ? "btn primary" : "btn ghost"}
              aria-pressed={format === "markdown"}
              onClick={() => setFormat("markdown")}
            >
              Markdown (.md)
            </button>
            <button
              type="button"
              className={format === "json" ? "btn primary" : "btn ghost"}
              aria-pressed={format === "json"}
              onClick={() => setFormat("json")}
            >
              JSON (.json)
            </button>
          </div>

          <label className="studio-checkbox">
            <input
              type="checkbox"
              checked={includeLocalPaths}
              onChange={event => setIncludeLocalPaths(event.target.checked)}
            />
            <span>Include local filesystem paths (off = redact with &lt;HOME&gt;)</span>
          </label>
        </div>

        {preview && (
          <div className="studio-redaction-box">
            <div className="studio-redaction-col">
              <div className="studio-card-title">
                <ShieldCheck size={15} />
                <h3>Redaction policy</h3>
              </div>
              <ul>
                {preview.redaction_notes.map(note => (
                  <li key={note} className="muted">
                    {note}
                  </li>
                ))}
              </ul>
            </div>
            <div className="studio-redaction-col">
              <h3>Always excluded</h3>
              <ul>
                {preview.excluded_categories.map(cat => (
                  <li key={cat} className="muted">
                    {cat}
                  </li>
                ))}
              </ul>
            </div>
          </div>
        )}

        {error && <ErrorBox>{error}</ErrorBox>}

        <div className="studio-action-row">
          <button
            type="button"
            className="btn primary"
            disabled={exporting || loading || !preview}
            onClick={() => void handleExport()}
          >
            <Download size={15} />
            <span>{exporting ? "Saving…" : "Save export…"}</span>
          </button>
          <button
            type="button"
            className="btn"
            disabled={!preview}
            onClick={() => void handleCopy()}
          >
            {copied ? <Check size={15} /> : <Copy size={15} />}
            <span>{copied ? "Copied" : "Copy report"}</span>
          </button>
          <button
            type="button"
            className="btn ghost"
            disabled={loading}
            onClick={() => void loadPreview(format, includeLocalPaths)}
          >
            <RefreshCw size={15} className={loading ? "spin" : ""} />
            <span>Refresh preview</span>
          </button>
        </div>

        <div className="studio-preview-wrap">
          <div className="studio-preview-header">
            <span>Preview</span>
            <span className="muted">
              {includeLocalPaths
                ? "Local paths included (opt-in)"
                : "Home paths redacted"}
            </span>
          </div>
          <pre className="studio-preview-code" aria-label="Diagnostic report preview">
            {loading && !preview
              ? "Generating redacted diagnostic preview…"
              : (preview?.content ?? "")}
          </pre>
        </div>
      </section>
    </div>
  );
}
