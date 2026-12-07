import { ArrowRight, Check, CheckCheck, Hammer, Play } from "lucide-react";
import type { Project } from "@/services/schemas";

interface WorkflowDefinition {
  action: string;
  icon: typeof Hammer;
  label: string;
  detail: string;
}

const WORKFLOW_DEFINITIONS: readonly WorkflowDefinition[] = [
  {
    action: "build",
    icon: Hammer,
    label: "Build firmware",
    detail: "Compile the ESP32 firmware",
  },
  {
    action: "check",
    icon: CheckCheck,
    label: "Check project",
    detail: "Check firmware, protocol and app",
  },
  {
    action: "test",
    icon: Check,
    label: "Run host tests",
    detail: "Hardware-free project tests",
  },
  {
    action: "dev",
    icon: Play,
    label: "Launch development",
    detail: "Check, install UI dependencies, open app",
  },
];

export interface WorkflowPanelProps {
  project: Project;
  busy: boolean;
  ready: boolean;
  onStartWorkflow: (action: string) => void;
}

export function WorkflowPanel({
  project,
  busy,
  ready,
  onStartWorkflow,
}: WorkflowPanelProps) {
  return (
    <aside className="workflow-panel">
      <span className="eyebrow">PUT IT TO WORK</span>
      <h2>Project workflows</h2>
      <p>Run through Pinora CLI from this project’s verified root.</p>

      <div className="workflow-list">
        {WORKFLOW_DEFINITIONS.map(({ action, icon: Icon, label, detail }) => {
          const supported = project.workflows.includes(action);
          const disabled = !supported || busy || !ready;
          const title = !supported
            ? "Required metadata, paths or recipe not detected"
            : busy
              ? "Another operation owns the serialized runner"
              : detail;

          return (
            <button
              type="button"
              key={action}
              className="workflow-button"
              disabled={disabled}
              title={title}
              onClick={() => onStartWorkflow(action)}
            >
              <Icon size={20} />
              <span>
                <strong>{label}</strong>
                <small>
                  {supported
                    ? detail
                    : "Required project recipe not detected"}
                </small>
              </span>
              <ArrowRight size={16} />
            </button>
          );
        })}
      </div>

      <div className="workflow-footnote">
        <span className="eyebrow">A NOTE ON HARDWARE</span>
        <p>
          Source files describe what you can build. Wiring and live device state
          belong to the generated app. Flashing is not enabled in Studio.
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
