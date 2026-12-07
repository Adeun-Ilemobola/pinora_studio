import {
  ArrowRight,
  FolderOpen,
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
import {
  projectsBridge,
  type ProjectCreationOptions,
  type ProjectCreationPreview,
} from "@/services/projects";
import { isActive, nameError } from "@/services/schemas";
import {
  shouldResetCreateDialog,
  useOperations,
  useWorkspaceState,
} from "@/state";
import {
  CreateModeSection,
  type CreationMode,
} from "./create/CreateModeSection";
import { CreationPreviewPanel } from "./create/CreationPreviewPanel";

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
  const [mode, setMode] = useState<CreationMode>("profile");
  const [profile, setProfile] = useState("");
  const [firmwareSource, setFirmwareSource] = useState("");
  const [uiSource, setUiSource] = useState("");
  const [protocolSource, setProtocolSource] = useState("");
  const [template, setTemplate] = useState("");
  const [reference, setReference] = useState("");
  const [error, setError] = useState("");
  const [runId, setRunId] = useState("");
  const [submitting, setSubmitting] = useState(false);

  const [options, setOptions] = useState<ProjectCreationOptions | null>(null);
  const [preview, setPreview] = useState<ProjectCreationPreview | null>(null);
  const [previewLoading, setPreviewLoading] = useState(false);

  const run = runs.find(operation => operation.id === runId);
  const active = isActive(run) || submitting;
  const separator = parent.includes("\\") ? "\\" : "/";
  const destination = `${parent.replace(/[\\/]+$/, "")}${separator}${name || "project_name"}`;
  const effectiveTemplate =
    template || workspace?.store.settings.template_path || "";

  const wasOpenRef = useRef(open);
  const previewSeqRef = useRef(0);

  const resetForNextProject = () => {
    setRunId("");
    setName("");
    setError("");
  };

  useEffect(() => {
    const justOpened = open && !wasOpenRef.current;
    wasOpenRef.current = open;

    if (justOpened) {
      if (
        shouldResetCreateDialog({
          open,
          hasTrackedRun: Boolean(runId),
          isTrackedRunActive: active,
        })
      ) {
        resetForNextProject();
      }
      // Lazily load verified CLI creation options only when the dialog opens.
      void projectsBridge
        .creationOptions()
        .then(opts => {
          setOptions(opts);
          if (!parent && opts.default_parent) {
            setParent(opts.default_parent);
          }
        })
        .catch(() => {
          setOptions(null);
        });
    }
  }, [open, runId, active, parent]);

  // Debounced non-mutating creation preview whenever form inputs change while open.
  useEffect(() => {
    if (!open || active) {
      return;
    }
    const timer = window.setTimeout(() => {
      const seq = ++previewSeqRef.current;
      setPreviewLoading(true);
      void projectsBridge
        .previewCreation({
          name: name.trim(),
          parent: parent.trim(),
          mode,
          profile: mode !== "local_template" && profile ? profile : undefined,
          firmware_source:
            mode === "composable" && firmwareSource ? firmwareSource : undefined,
          ui_source: mode === "composable" && uiSource ? uiSource : undefined,
          protocol_source:
            mode === "composable" && protocolSource ? protocolSource : undefined,
          template_path:
            mode === "local_template" && effectiveTemplate
              ? effectiveTemplate
              : undefined,
          git_ref:
            mode === "profile" && reference.trim()
              ? reference.trim()
              : undefined,
        })
        .then(result => {
          if (previewSeqRef.current === seq) {
            setPreview(result);
          }
        })
        .catch(() => {
          if (previewSeqRef.current === seq) {
            setPreview(null);
          }
        })
        .finally(() => {
          if (previewSeqRef.current === seq) {
            setPreviewLoading(false);
          }
        });
    }, 180);
    return () => window.clearTimeout(timer);
  }, [
    open,
    active,
    name,
    parent,
    mode,
    profile,
    firmwareSource,
    uiSource,
    protocolSource,
    effectiveTemplate,
    reference,
  ]);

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
    if (mode === "local_template" && !effectiveTemplate) {
      setError("Choose a local template directory.");
      return;
    }
    if (preview && !preview.valid && preview.errors.length > 0) {
      setError(preview.errors[0]);
      return;
    }

    setSubmitting(true);
    try {
      const operation = await start({
        action: "create",
        name: name.trim(),
        parent: parent.trim(),
        ...(mode === "local_template"
          ? { template: effectiveTemplate }
          : mode === "composable"
            ? {
                ...(profile ? { profile } : {}),
                ...(firmwareSource ? { firmware_source: firmwareSource } : {}),
                ...(uiSource ? { ui_source: uiSource } : {}),
                ...(protocolSource ? { protocol_source: protocolSource } : {}),
              }
            : {
                ...(profile && options?.cli_supports_composable ? { profile } : {}),
                ...(reference.trim() ? { reference: reference.trim() } : {}),
              }),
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

  const cliBlocked = options !== null && !options.cli_compatible;
  const submitDisabled =
    active ||
    busy ||
    !ready ||
    cliBlocked ||
    (preview !== null && !preview.valid);

  return (
    <StudioDialog
      open={open}
      onOpenChange={onOpenChange}
      title="Make something new."
      description="Create a Pinora project through the verified Pinora CLI with a preflight preview."
      className="create-dialog"
    >
      <form onSubmit={event => void handleSubmit(event)}>
        {cliBlocked && options && (
          <ErrorBox>
            <strong>Pinora CLI creation unavailable ({options.cli_status})</strong>
            <p>{options.cli_detail}</p>
          </ErrorBox>
        )}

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

          <CreateModeSection
            mode={mode}
            options={options}
            profile={profile}
            firmwareSource={firmwareSource}
            uiSource={uiSource}
            protocolSource={protocolSource}
            templatePath={effectiveTemplate}
            gitRef={reference}
            onModeChange={setMode}
            onProfileChange={setProfile}
            onFirmwareSourceChange={setFirmwareSource}
            onUiSourceChange={setUiSource}
            onProtocolSourceChange={setProtocolSource}
            onTemplatePathChange={setTemplate}
            onGitRefChange={setReference}
            onPickTemplate={() => void pickDirectory("template")}
          />

          <CreationPreviewPanel preview={preview} loading={previewLoading} />
        </fieldset>

        {error && <ErrorBox>{error}</ErrorBox>}

        {run && (
          <div className="dialog-progress">
            <div className="between">
              <strong>{run.message || run.label}</strong>
              <StatusBadge value={run.status} />
            </div>
            <RunProgress op={run} />
            <div className="actions">
              <button
                type="button"
                className="text-button"
                onClick={() => {
                  onOpenChange(false);
                  onRun(run.id);
                }}
              >
                Open activity log
                <ArrowRight size={14} />
              </button>
              {run.status === "succeeded" && (
                <>
                  <button
                    type="button"
                    className="btn small"
                    onClick={resetForNextProject}
                  >
                    <RotateCcw size={14} />
                    Create another project
                  </button>
                  <button
                    type="button"
                    className="btn primary small"
                    onClick={() => void recoverDestination()}
                  >
                    Open project
                  </button>
                </>
              )}
              {(run.status === "failed" || run.status === "cancelled") &&
                parent &&
                name && (
                  <>
                    <button
                      type="button"
                      className="btn small"
                      onClick={resetForNextProject}
                    >
                      <RotateCcw size={14} />
                      Start over
                    </button>
                    <button
                      type="button"
                      className="btn small"
                      onClick={() => void recoverDestination()}
                    >
                      Open folder if created
                    </button>
                  </>
                )}
            </div>
          </div>
        )}

        <div className="dialog-footer">
          <button
            type="button"
            className="btn"
            onClick={() => onOpenChange(false)}
          >
            {active ? "Close dialog" : "Cancel"}
          </button>
          <button
            type="submit"
            className="btn primary"
            disabled={submitDisabled}
          >
            {active ? (
              <LoaderCircle size={16} className="spin" />
            ) : (
              <Plus size={16} />
            )}
            {active ? "Creating…" : "Create project"}
          </button>
        </div>
      </form>
    </StudioDialog>
  );
}
