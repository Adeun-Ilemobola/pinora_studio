import {
  isActive,
  type Operation,
  type Settings,
  type WorkspaceFingerprint,
} from "@/services/schemas";

const DEFAULT_RUN_LIMIT = 50;

function lastLogSequence(op: Operation): number {
  const last = op.logs[op.logs.length - 1];
  return last ? last.sequence : 0;
}

function preferOperation(existing: Operation, candidate: Operation): Operation {
  const existingActive = isActive(existing);
  const candidateActive = isActive(candidate);

  // Never let a stale active snapshot overwrite a terminal operation.
  if (!existingActive && candidateActive) {
    return existing;
  }
  if (existingActive && !candidateActive) {
    return candidate;
  }

  // Among two snapshots in the same lifecycle class, keep the richer/fresher one.
  const existingSeq = lastLogSequence(existing);
  const candidateSeq = lastLogSequence(candidate);
  if (candidateSeq > existingSeq) {
    return candidate;
  }
  if (existingSeq > candidateSeq) {
    return existing;
  }
  if (candidate.logs.length > existing.logs.length) {
    return candidate;
  }
  if (existing.logs.length > candidate.logs.length) {
    return existing;
  }
  return candidate;
}

function sortNewestFirst(runs: Operation[]): Operation[] {
  return [...runs].sort((a, b) => b.started - a.started);
}

/**
 * Inserts or updates a single operation snapshot while guarding against
 * out-of-order stale events regressing a finished run.
 */
export function upsertOperation(
  runs: Operation[],
  incoming: Operation,
  limit = DEFAULT_RUN_LIMIT
): Operation[] {
  const existing = runs.find(run => run.id === incoming.id);
  const resolved = existing ? preferOperation(existing, incoming) : incoming;
  const remaining = runs.filter(run => run.id !== incoming.id);
  return sortNewestFirst([resolved, ...remaining]).slice(0, limit);
}

/**
 * Merges a freshly fetched list of operations with in-memory runs so that
 * live events received during hydration are never clobbered.
 */
export function mergeHydratedRuns(
  current: Operation[],
  fetched: Operation[],
  limit = DEFAULT_RUN_LIMIT
): Operation[] {
  const byId = new Map<string, Operation>();

  for (const run of fetched) {
    byId.set(run.id, run);
  }
  for (const run of current) {
    const fromFetch = byId.get(run.id);
    byId.set(run.id, fromFetch ? preferOperation(fromFetch, run) : run);
  }

  return sortNewestFirst([...byId.values()]).slice(0, limit);
}

/**
 * Active-only reconciliation predicate: polling runs ONLY while at least one
 * operation is active (`running` or `stopping`). Idle polling is forbidden.
 */
export function shouldPollActiveRuns(runs: Operation[]): boolean {
  return runs.some(isActive);
}

/**
 * Compares two lightweight backend file fingerprints. Returns `false` when no
 * prior baseline exists yet (avoiding a redundant initial refresh).
 */
export function hasFingerprintChanged(
  previous: WorkspaceFingerprint | null,
  next: WorkspaceFingerprint
): boolean {
  if (!previous) {
    return false;
  }
  return (
    previous.registry_stamp !== next.registry_stamp ||
    (previous.modern_registry_stamp ?? "") !== (next.modern_registry_stamp ?? "") ||
    previous.store_stamp !== next.store_stamp
  );
}

export interface SettingsDraftState {
  draft: Settings;
  baseline: Settings;
  dirty: boolean;
  conflict: boolean;
}

const SETTINGS_KEYS = ["cli_path", "template_path", "theme", "view"] as const;

export function areSettingsEqual(a: Settings, b: Settings): boolean {
  return SETTINGS_KEYS.every(key => a[key] === b[key]);
}

/**
 * Reconciles a settings form draft when persisted workspace settings hydrate
 * late or update externally (for example, changing Portfolio grid/list view).
 *
 * - When clean (`!dirty`) or uninitialized (`baseline === null`), adopts persisted.
 * - When dirty, preserves user-edited fields and auto-merges untouched fields.
 * - Flags `conflict: true` only when a field the user edited also changed externally.
 */
export function reconcileSettingsDraft(params: {
  draft: Settings;
  baseline: Settings | null;
  persisted: Settings;
  dirty: boolean;
}): SettingsDraftState {
  const { draft, baseline, persisted, dirty } = params;

  if (!baseline || !dirty) {
    return {
      draft: { ...persisted },
      baseline: { ...persisted },
      dirty: false,
      conflict: false,
    };
  }

  const nextDraft: Settings = {
    ...draft,
    ...(persisted.repositories !== undefined
      ? { repositories: { ...persisted.repositories } }
      : {}),
  };
  let conflict = false;

  for (const key of SETTINGS_KEYS) {
    const userEdited = draft[key] !== baseline[key];
    const externallyChanged = persisted[key] !== baseline[key];

    if (userEdited && externallyChanged && draft[key] !== persisted[key]) {
      conflict = true;
    } else if (!userEdited && externallyChanged) {
      if (key === "theme") {
        nextDraft.theme = persisted.theme;
      } else if (key === "view") {
        nextDraft.view = persisted.view;
      } else {
        nextDraft[key] = persisted[key];
      }
    }
  }

  const stillDirty = !areSettingsEqual(nextDraft, persisted);
  return {
    draft: nextDraft,
    baseline: { ...persisted },
    dirty: stillDirty,
    conflict: stillDirty && conflict,
  };
}

/**
 * Determines whether opening the Create Project dialog should clear a previous
 * terminal run so the user can create another project without reloading Studio.
 */
export function shouldResetCreateDialog(params: {
  open: boolean;
  hasTrackedRun: boolean;
  isTrackedRunActive: boolean;
}): boolean {
  return params.open && params.hasTrackedRun && !params.isTrackedRunActive;
}
