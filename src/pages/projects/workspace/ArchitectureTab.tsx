import {
  ArrowRight,
  Boxes,
  CircuitBoard,
  FolderOpen,
  LayoutPanelTop,
  Network,
} from "lucide-react";
import { useState } from "react";
import { CopyPath, EmptyState, StatusBadge } from "@/components/common";
import type { Operation, Project } from "@/services/schemas";
import { WorkflowPanel } from "./WorkflowPanel";

export interface ArchitectureTabProps {
  project: Project;
  latestRun?: Operation;
  busy: boolean;
  ready: boolean;
  onOpenLocation: (target: string, editor?: boolean) => void;
  onStartWorkflow: (action: string) => void;
  onInspectRun: (runId: string) => void;
}

export function ArchitectureTab({
  project,
  latestRun,
  busy,
  ready,
  onOpenLocation,
  onStartWorkflow,
  onInspectRun,
}: ArchitectureTabProps) {
  const [selectedPartKind, setSelectedPartKind] = useState("firmware");
  const selectedPart =
    project.parts.find(item => item.kind === selectedPartKind) ??
    project.parts[0];

  return (
    <div className="workspace-columns">
      <section>
        <div className="section-heading">
          <div>
            <span className="eyebrow">PROJECT STRUCTURE</span>
            <h2>The parts. And the connections.</h2>
          </div>
          <span className="inspection-label">
            <i />
            Filesystem inspected
          </span>
        </div>

        {project.parts.length > 0 ? (
          <div className="architecture-map">
            <div className="map-grid" />
            <span className="map-caption">
              LOCAL ARCHITECTURE · SELECT A PART
            </span>

            <div className="architecture-nodes">
              {project.parts.map((item, index) => {
                const Icon =
                  item.kind === "firmware"
                    ? CircuitBoard
                    : item.kind === "ui"
                      ? LayoutPanelTop
                      : Boxes;
                const techSummary =
                  item.kind === "firmware"
                    ? "Rust / ESP-IDF"
                    : item.kind === "ui"
                      ? "Tauri / React"
                      : "Rust / shared contract";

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
                          ? "Manifest detected"
                          : "Manifest not found"}
                      </small>
                    </button>
                  </div>
                );
              })}
            </div>

            <div className="map-footer">
              <span>Declared relationships · verified locations</span>
              <span>No live device connection</span>
            </div>
          </div>
        ) : (
          <EmptyState
            className="surface"
            icon={<Network size={30} />}
            title="Room for your own architecture."
            description="No Pinora metadata was found. Use this folder’s plan and native opening actions; build workflows require a supported adapter."
          />
        )}

        {selectedPart && (
          <section className="part-inspector">
            <div className="between">
              <div>
                <span className="eyebrow">SELECTED PART</span>
                <h3>{selectedPart.label}</h3>
              </div>
              <button
                type="button"
                className="btn small"
                disabled={!selectedPart.available}
                onClick={() => onOpenLocation(selectedPart.kind)}
              >
                <FolderOpen size={14} />
                Open location
              </button>
            </div>
            <CopyPath value={selectedPart.path} />
            <p>
              {selectedPart.evidence}.{" "}
              {selectedPart.available
                ? "Manifest present; this does not establish runtime health."
                : "This part is unavailable at its declared location."}
            </p>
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
        busy={busy}
        ready={ready}
        onStartWorkflow={onStartWorkflow}
      />
    </div>
  );
}
