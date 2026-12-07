import {
  ArrowRight,
  Boxes,
  CircuitBoard,
  Code2,
  FolderOpen,
  LayoutPanelTop,
  Network,
} from "lucide-react";
import { useState } from "react";
import { CopyPath, EmptyState, StatusBadge } from "@/components/common";
import type {
  ProjectComponentDetail,
  ProjectDetailSnapshot,
} from "@/services/projects";
import type { Operation, Project } from "@/services/schemas";
import { WorkflowPanel } from "./WorkflowPanel";

export interface ArchitectureTabProps {
  project: Project;
  detail: ProjectDetailSnapshot | null;
  detailLoading: boolean;
  latestRun?: Operation;
  busy: boolean;
  ready: boolean;
  onOpenLocation: (target: string, editor?: boolean) => void;
  onOpenSubpath: (relativePath: string, editor?: boolean) => void;
  onStartWorkflow: (action: string, target?: string) => void;
  onInspectRun: (runId: string) => void;
}

export function ArchitectureTab({
  project,
  detail,
  detailLoading,
  latestRun,
  busy,
  ready,
  onOpenLocation,
  onOpenSubpath,
  onStartWorkflow,
  onInspectRun,
}: ArchitectureTabProps) {
  const [selectedPartKind, setSelectedPartKind] = useState(
    project.parts[0]?.kind ?? "firmware"
  );
  const selectedPart =
    project.parts.find(item => item.kind === selectedPartKind) ??
    project.parts[0];
  const selectedDetail: ProjectComponentDetail | undefined =
    detail?.components.find(c => c.role === selectedPart?.kind);

  return (
    <div className="workspace-columns">
      <section>
        <div className="section-heading">
          <div>
            <span className="eyebrow">PROJECT ARCHITECTURE & COMPONENTS</span>
            <h2>The parts. And the connections.</h2>
          </div>
          <span className="inspection-label">
            <i />
            {detailLoading
              ? "Inspecting manifests…"
              : detail?.from_cache
                ? "Cached inspection"
                : "Filesystem inspected"}
          </span>
        </div>

        {project.parts.length > 0 ? (
          <div className="architecture-map">
            <div className="map-grid" />
            <span className="map-caption">
              LOCAL ARCHITECTURE · SELECT A COMPONENT
            </span>

            <div className="architecture-nodes">
              {project.parts.map((item, index) => {
                const Icon =
                  item.kind === "firmware"
                    ? CircuitBoard
                    : item.kind === "ui" || item.kind.startsWith("ui_")
                      ? LayoutPanelTop
                      : Boxes;
                const techSummary =
                  item.framework ??
                  (item.kind === "firmware"
                    ? "ESP-IDF Rust"
                    : item.kind === "ui"
                      ? "Desktop UI"
                      : "Rust / shared contract");

                return (
                  <div className="node-wrapper" key={item.kind}>
                    {index > 0 && (
                      <div className="connection">
                        <span>shared types</span>
                        <ArrowRight size={19} />
                      </div>
                    )}
                    <button
                      type="button"
                      className={`architecture-node ${selectedPart?.kind === item.kind ? "selected" : ""}`}
                      onClick={() => setSelectedPartKind(item.kind)}
                      aria-pressed={selectedPart?.kind === item.kind}
                    >
                      <span className="node-number">0{index + 1}</span>
                      <Icon size={32} strokeWidth={1.35} />
                      <strong>{item.label}</strong>
                      <span>{techSummary}</span>
                      <small>
                        <i className={item.available ? "found" : "not-found"} />
                        {item.available
                          ? item.version
                            ? `v${item.version}`
                            : "Manifest detected"
                          : "Missing"}
                      </small>
                    </button>
                  </div>
                );
              })}
            </div>

            <div className="map-footer">
              <span>
                {project.workflow_engine === "providers-v1"
                  ? "Composable providers-v1 architecture"
                  : "Declared relationships · verified locations"}
              </span>
              <span>No live device connection</span>
            </div>
          </div>
        ) : (
          <EmptyState
            className="surface"
            icon={<Network size={30} />}
            title="Room for your own architecture."
            description="No Pinora metadata was found. Use this folder’s plan and native opening actions; build workflows require a supported Pinora project manifest."
          />
        )}

        {selectedPart && (
          <section className="part-inspector">
            <div className="between">
              <div>
                <span className="eyebrow">
                  SELECTED COMPONENT
                  {selectedPart.provider ? ` · ${selectedPart.provider}` : ""}
                </span>
                <h3>{selectedPart.label}</h3>
              </div>
              <div className="actions">
                <button
                  type="button"
                  className="btn small"
                  disabled={!selectedPart.available}
                  onClick={() =>
                    selectedDetail && !selectedDetail.external
                      ? onOpenSubpath(selectedDetail.relative_path, false)
                      : onOpenLocation(selectedPart.kind, false)
                  }
                >
                  <FolderOpen size={14} />
                  Open folder
                </button>
                <button
                  type="button"
                  className="btn small"
                  disabled={!selectedPart.available}
                  onClick={() =>
                    selectedDetail && !selectedDetail.external
                      ? onOpenSubpath(selectedDetail.relative_path, true)
                      : onOpenLocation(selectedPart.kind, true)
                  }
                >
                  <Code2 size={14} />
                  VS Code
                </button>
              </div>
            </div>

            <CopyPath value={selectedPart.path} />

            <div className="component-meta-grid">
              <div>
                <span className="muted tiny">Provider</span>
                <strong>{selectedDetail?.provider ?? selectedPart.provider ?? "—"}</strong>
              </div>
              <div>
                <span className="muted tiny">Framework</span>
                <strong>{selectedDetail?.framework ?? selectedPart.framework ?? "—"}</strong>
              </div>
              <div>
                <span className="muted tiny">Build system</span>
                <strong>{selectedDetail?.build_system ?? "—"}</strong>
              </div>
              <div>
                <span className="muted tiny">Version</span>
                <strong>{selectedDetail?.version ?? selectedPart.version ?? "Unknown"}</strong>
              </div>
              <div>
                <span className="muted tiny">Origin</span>
                <strong>{(selectedDetail?.origin ?? selectedPart.origin ?? "declared").replace(/_/g, " ")}</strong>
              </div>
              <div>
                <span className="muted tiny">Manifest</span>
                <strong>
                  {selectedDetail?.manifest_path ? (
                    <button
                      type="button"
                      className="text-button inline-link"
                      onClick={() =>
                        onOpenSubpath(selectedDetail.manifest_path!, true)
                      }
                    >
                      {selectedDetail.manifest_path}
                    </button>
                  ) : (
                    "None"
                  )}
                </strong>
              </div>
            </div>

            {selectedDetail && selectedDetail.dependencies.length > 0 && (
              <div className="component-deps">
                <span className="muted tiny">
                  Declared dependencies ({selectedDetail.dependencies.length})
                </span>
                <div className="chip-list">
                  {selectedDetail.dependencies.slice(0, 14).map(dep => (
                    <code key={dep} className="dep-chip">
                      {dep}
                    </code>
                  ))}
                  {selectedDetail.dependencies.length > 14 && (
                    <span className="muted tiny">
                      +{selectedDetail.dependencies.length - 14} more
                    </span>
                  )}
                </div>
              </div>
            )}

            {selectedDetail && selectedDetail.issues.length > 0 && (
              <div className="attention-note small-note">
                <strong>Component checks</strong>
                <ul className="compact-list">
                  {selectedDetail.issues.map(issue => (
                    <li key={issue}>{issue}</li>
                  ))}
                </ul>
              </div>
            )}

            <p>{selectedPart.evidence}.</p>
          </section>
        )}

        {latestRun && (
          <section className="latest-operation">
            <div>
              <span className="eyebrow">LAST OPERATION</span>
              <h3>{latestRun.label}</h3>
              <p>{latestRun.message}</p>
            </div>
            <div>
              <StatusBadge value={latestRun.status} />
              <button
                type="button"
                className="text-button"
                onClick={() => onInspectRun(latestRun.id)}
              >
                Inspect run
                <ArrowRight size={14} />
              </button>
            </div>
          </section>
        )}
      </section>

      <WorkflowPanel
        project={project}
        operations={detail?.operations}
        busy={busy}
        ready={ready}
        onStartWorkflow={onStartWorkflow}
      />
    </div>
  );
}
