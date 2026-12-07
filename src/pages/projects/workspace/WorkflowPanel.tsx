import {
  ArrowRight,
  Check,
  CheckCheck,
  Hammer,
  Play,
  ShieldAlert,
  Stethoscope,
} from "lucide-react";
import {
  operationGateBadge,
  type ProjectOperationGate,
} from "@/services/projects";
import type { Project } from "@/services/schemas";

export interface WorkflowPanelProps {
  project: Project;
  operations?: ProjectOperationGate[];
  busy: boolean;
  ready: boolean;
  onStartWorkflow: (action: string, target?: string) => void;
}

const FALLBACK_WORKFLOWS: readonly {
  action: string;
  label: string;
  detail: string;
}[] = [
  { action: "build", label: "Build project", detail: "Compile firmware / components" },
  { action: "check", label: "Check project", detail: "Check firmware, protocol and app" },
  { action: "test", label: "Run host tests", detail: "Hardware-free project tests" },
  { action: "dev", label: "Launch desktop dev", detail: "Run desktop UI in dev mode" },
];

function iconForAction(action: string) {
  switch (action) {
    case "build":
      return Hammer;
    case "check":
      return CheckCheck;
    case "test":
      return Check;
    case "dev":
      return Play;
    case "status":
    case "doctor":
    case "info":
      return Stethoscope;
    default:
      return ShieldAlert;
  }
}

export function WorkflowPanel({
  project,
  operations,
  busy,
  ready,
  onStartWorkflow,
}: WorkflowPanelProps) {
  const wholeOps = operations
    ? operations.filter(op => !op.target && !op.writes_hardware && !["status", "doctor", "info"].includes(op.action))
    : FALLBACK_WORKFLOWS.map(wf => ({
        action: wf.action,
        target: null,
        label: wf.label,
        status: project.workflows.includes(wf.action) ? "available" : "incompatible_project",
        reason: project.workflows.includes(wf.action)
          ? wf.detail
          : "Required project workflow contract not detected.",
        command_preview: `pinora ${wf.action}`,
        writes_hardware: false,
      }));

  const componentOps = (operations ?? []).filter(
    op => Boolean(op.target) && !op.writes_hardware
  );
  const inspectOps = (operations ?? []).filter(op =>
    ["status", "doctor", "info"].includes(op.action)
  );
  const hardwareOps = (operations ?? []).filter(op => op.writes_hardware);

  const renderGateButton = (gate: ProjectOperationGate) => {
    const Icon = iconForAction(gate.action);
    const badge = operationGateBadge(gate.status);
    const runnable = gate.status === "available" && !gate.writes_hardware;
    const disabled = !runnable || busy || !ready;
    const title = busy
      ? "Another operation owns the serialized runner"
      : gate.reason;

    return (
      <button
        type="button"
        key={`${gate.action}:${gate.target ?? "all"}`}
        className="workflow-button"
        disabled={disabled}
        title={title}
        onClick={() => onStartWorkflow(gate.action, gate.target ?? undefined)}
      >
        <Icon size={18} />
        <span>
          <span className="wf-btn-head">
            <strong>{gate.label}</strong>
            <em className={`gate-pill tone-${badge.tone}`}>{badge.label}</em>
          </span>
          <small>{gate.reason}</small>
          <code className="wf-cmd-preview">{gate.command_preview}</code>
        </span>
        <ArrowRight size={15} />
      </button>
    );
  };

  return (
    <aside className="workflow-panel">
      <span className="eyebrow">PUT IT TO WORK</span>
      <h2>Project workflows</h2>
      <p>
        Capability-gated against this project’s verified root and the installed
        Pinora CLI.
      </p>

      <div className="workflow-list">{wholeOps.map(renderGateButton)}</div>

      {componentOps.length > 0 && (
        <div className="workflow-section">
          <span className="eyebrow">COMPONENT TARGETS</span>
          <div className="workflow-list compact-workflows">
            {componentOps.map(renderGateButton)}
          </div>
        </div>
      )}

      {inspectOps.length > 0 && (
        <div className="workflow-section">
          <span className="eyebrow">CLI DIAGNOSTICS (READ-ONLY)</span>
          <div className="workflow-list compact-workflows">
            {inspectOps.map(renderGateButton)}
          </div>
        </div>
      )}

      <div className="workflow-footnote">
        <span className="eyebrow">HARDWARE OPERATIONS (GATED)</span>
        <p>
          Flashing and serial monitoring ({hardwareOps.map(h => h.action).join(", ") || "flash, run, monitor"}) are
          explicitly gated. Studio never flashes devices automatically.
        </p>
      </div>

      {busy && (
        <div className="attention-note small-note">
          One operation at a time protects shared build targets. Stop or finish
          the active run to continue.
        </div>
      )}
    </aside>
  );
}
