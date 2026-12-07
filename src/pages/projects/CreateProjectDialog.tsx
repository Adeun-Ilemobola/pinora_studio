import {
  ArrowRight,
  FolderOpen,
  GitBranch,
  HardDrive,
  LoaderCircle,
  Plus,
  RotateCcw,
} from "lucide-react";
import { useEffect, useRef, useState, type FormEvent } from "react";
import {
  ErrorBox,
  RunProgress,
  StatusBadge,
  StudioDialog,
} from "@/components/common";
import { bridge } from "@/services/bridge";
import { isActive, nameError } from "@/services/schemas";
import {
  shouldResetCreateDialog,
  useOperations,
  useWorkspaceState,
} from "@/state";

export interface CreateProjectDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onProject: (key: string) => void;
  onRun: (id: string) => void;
}

export function CreateProjectDialog({
  open,
  onOpenChange,
  onProject,
  onRun,
}: CreateProjectDialogProps) {
  const { workspace, refresh } = useWorkspaceState();
  const { runs, busy, ready, start } = useOperations();

  const [name, setName] = useState("");
  const [parent, setParent] = useState("");
  const [source, setSource] = useState<"remote" | "local">("remote");
  const [template, setTemplate] = useState("");
  const [reference, setReference] = useState("");
  const [error, setError] = useState("");
  const [runId, setRunId] = useState("");
  const [submitting, setSubmitting] = useState(false);

  const run = runs.find(operation => operation.id === runId);
  const active = isActive(run) || submitting;
  const separator = parent.includes("\\") ? "\\" : "/";
  const destination = `${parent.replace(/[\\/]+$/, "")}${separator}${name || "project_name"}`;
  const effectiveTemplate =
    template || workspace?.store.settings.template_path || "";

  const wasOpenRef = useRef(open);

  const resetForNextProject = () => {
    setRunId("");
    setName("");
    setError("");
  };

  useEffect(() => {
    const justOpened = open && !wasOpenRef.current;
    wasOpenRef.current = open;

    if (
      justOpened &&
      shouldResetCreateDialog({
        open,
        hasTrackedRun: Boolean(runId),
        isTrackedRunActive: active,
      })
    ) {
      resetForNextProject();
    }
  }, [open, runId, active]);

  const pickDirectory = async (target: "parent" | "template") => {
    try {
      const selected = await bridge.directory();
      if (!selected) {
        return;
      }
      if (target === "parent") {
        setParent(selected);
      } else {
        setTemplate(selected);
      }
    } catch (err) {
      setError(String(err));
    }
  };

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault();
    setError("");

    const invalid = nameError(name);
    if (invalid) {
      setError(invalid);
      return;
    }
    if (!parent.trim()) {
      setError("Choose an existing parent directory.");
      return;
    }
    if (source === "local" && !effectiveTemplate) {
      setError("Choose a local template directory.");
      return;
    }

    setSubmitting(true);
    try {
      const operation = await start({
        action: "create",
        name,
        parent,
        ...(source === "local"
          ? { template: effectiveTemplate }
          : { reference: reference.trim() }),
      });
      setRunId(operation.id);
    } catch (err) {
      setError(String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const recoverDestination = async () => {
    try {
      const key = await bridge.import(destination);
      await refresh();
      onOpenChange(false);
      onProject(key);
    } catch (err) {
      setError(String(err));
    }
  };

  return (
    <StudioDialog
      open={open}
      onOpenChange={onOpenChange}
      title="Make something new."
      description="A firmware, a desktop app, and a shared language between them."
      className="create-dialog"
    >
      <form onSubmit={event => void handleSubmit(event)}>
        <fieldset disabled={active} className="form-fields">
          <label>
            Project name
            <input
              aria-label="Project name"
              autoFocus
              placeholder="e.g. garden_controller"
              value={name}
              onChange={event => setName(event.target.value)}
              maxLength={100}
              aria-invalid={Boolean(name && nameError(name))}
            />
            <small>
              3–100 ASCII letters, digits or underscores. Start with a letter.
            </small>
          </label>

          <label>
            Parent directory
            <div className="input-action">
              <input
                aria-label="Parent directory"
                placeholder="Choose where your project will live"
                value={parent}
                onChange={event => setParent(event.target.value)}
              />
              <button
                type="button"
                className="btn"
                onClick={() => void pickDirectory("parent")}
              >
                <FolderOpen size={16} />
                Browse
              </button>
            </div>
          </label>

          <div>
            <span className="field-label">Template source</span>
            <div className="source-choice">
              <button
                type="button"
                className={source === "remote" ? "selected" : ""}
                aria-pressed={source === "remote"}
                onClick={() => setSource("remote")}
              >
                <GitBranch size={18} />
                <span>
                  Maintained remote
                  <small>GitHub · network required</small>
                </span>
              </button>
              <button
                type="button"
                className={source === "local" ? "selected" : ""}
                aria-pressed={source === "local"}
                onClick={() => setSource("local")}
              >
                <HardDrive size={18} />
                <span>
                  Local template
                  <small>Your source · works offline</small>
                </span>
              </button>
            </div>
          </div>

          {source === "local" ? (
            <label>
              Template directory
              <div className="input-action">
                <input
                  aria-label="Template directory"
                  value={effectiveTemplate}
                  onChange={event => setTemplate(event.target.value)}
                  placeholder="Path to a Pinora template"
                />
                <button
                  type="button"
                  className="btn"
                  onClick={() => void pickDirectory("template")}
                  aria-label="Browse template directory"
                >
                  <FolderOpen size={16} />
                </button>
              </div>
            </label>
          ) : (
            <label>
              Branch or tag <span className="muted">(optional)</span>
              <input
                aria-label="Branch or tag"
                value={reference}
                onChange={event => setReference(event.target.value)}
                placeholder="main"
              />
            </label>
          )}

          <div className="destination">
            <span className="eyebrow">DESTINATION PREVIEW</span>
            <code>
              {parent ? destination : "Choose a parent directory above"}
            </code>
            <small>
              Creates source only. Does not build, flash, or launch the
              generated app.
            </small>
          </div>
        </fieldset>

        {error && <ErrorBox>{error}</ErrorBox>}

        {run && (
          <section className="creation-run">
            <div className="between">
              <strong>{run.label}</strong>
              <StatusBadge value={run.status} />
            </div>
            <RunProgress op={run} />
            {!isActive(run) && <p>{run.message}</p>}
            <div className="actions">
              <button
                type="button"
                className="btn small"
                onClick={() => {
                  onOpenChange(false);
                  onRun(run.id);
                }}
              >
                Inspect output
                <ArrowRight size={14} />
              </button>
              {!isActive(run) && (
                <button
                  type="button"
                  className="btn small"
                  onClick={() => void recoverDestination()}
                >
                  {run.status === "succeeded"
                    ? "Open project"
                    : "Open retained destination"}
                </button>
              )}
              {!isActive(run) && (
                <button
                  type="button"
                  className="btn small"
                  onClick={resetForNextProject}
                >
                  <RotateCcw size={13} />
                  {run.status === "succeeded"
                    ? "Create another project"
                    : "Start over"}
                </button>
              )}
            </div>
          </section>
        )}

        <footer className="dialog-footer">
          <span>
            {active
              ? "You can close this dialog. The operation stays in Activity."
              : "Your project stays on your machine."}
          </span>
          <button
            className="btn primary"
            disabled={busy || !ready || run?.status === "succeeded"}
            type="submit"
          >
            {active ? (
              <LoaderCircle className="spin" size={16} />
            ) : (
              <Plus size={16} />
            )}
            {active ? "Creating…" : "Create project"}
          </button>
        </footer>
      </form>
    </StudioDialog>
  );
}
