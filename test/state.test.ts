import { describe, expect, test } from "bun:test";
import {
  PRIMARY_NAV_ITEMS,
  SETTINGS_NAV_ITEM,
  resolveBreadcrumb,
} from "../src/app/navigation/routes";
import { executableDialogOptions } from "../src/services/bridge";
import type { Operation, Settings } from "../src/services/schemas";
import {
  areSettingsEqual,
  hasFingerprintChanged,
  mergeHydratedRuns,
  reconcileSettingsDraft,
  shouldPollActiveRuns,
  shouldResetCreateDialog,
  upsertOperation,
} from "../src/state/syncHelpers";

function makeOperation(overrides: Partial<Operation> = {}): Operation {
  return {
    id: "op-1",
    project_key: "proj-1",
    label: "check",
    command: "pinora check",
    cwd: "C:/work/demo",
    status: "running",
    started: 1_700_000_000_000,
    ended: null,
    exit_code: null,
    message: "Running",
    progress: null,
    logs: [],
    dropped: 0,
    ...overrides,
  };
}

function makeSettings(overrides: Partial<Settings> = {}): Settings {
  return {
    cli_path: "C:/tools/pinora.exe",
    template_path: "C:/templates/pinora",
    theme: "dark",
    view: "grid",
    ...overrides,
  };
}

describe("event-driven operation sync (MOD-0006)", () => {
  test("shouldPollActiveRuns stays false when idle and true only for active runs", () => {
    expect(shouldPollActiveRuns([])).toBe(false);
    expect(
      shouldPollActiveRuns([
        makeOperation({ id: "done-1", status: "succeeded" }),
        makeOperation({ id: "fail-1", status: "failed" }),
        makeOperation({ id: "stop-1", status: "cancelled" }),
      ])
    ).toBe(false);

    expect(
      shouldPollActiveRuns([
        makeOperation({ id: "done-1", status: "succeeded" }),
        makeOperation({ id: "run-1", status: "running" }),
      ])
    ).toBe(true);

    expect(
      shouldPollActiveRuns([makeOperation({ id: "stop-2", status: "stopping" })])
    ).toBe(true);
  });

  test("upsertOperation orders newest first, caps history, and blocks stale active regressions", () => {
    const older = makeOperation({
      id: "op-older",
      started: 1_700_000_001_000,
      status: "succeeded",
      ended: 1_700_000_002_000,
    });
    const newerFinished = makeOperation({
      id: "op-newer",
      started: 1_700_000_005_000,
      status: "succeeded",
      ended: 1_700_000_006_000,
      message: "Finished cleanly",
    });

    const afterInsert = upsertOperation([older], newerFinished);
    expect(afterInsert.map(op => op.id)).toEqual(["op-newer", "op-older"]);

    // Out-of-order stale running event must not overwrite terminal status.
    const staleRunning = makeOperation({
      id: "op-newer",
      started: 1_700_000_005_000,
      status: "running",
      message: "Stale progress event",
    });
    const afterStale = upsertOperation(afterInsert, staleRunning);
    expect(afterStale[0].status).toBe("succeeded");
    expect(afterStale[0].message).toBe("Finished cleanly");

    // Respect custom retention limit.
    const capped = upsertOperation(
      afterInsert,
      makeOperation({ id: "op-newest", started: 1_700_000_009_000 }),
      2
    );
    expect(capped.map(op => op.id)).toEqual(["op-newest", "op-newer"]);
  });

  test("mergeHydratedRuns preserves live events that arrived during initial hydration", () => {
    const liveProgress = makeOperation({
      id: "op-live",
      started: 1_700_000_010_000,
      status: "running",
      logs: [
        { sequence: 1, time: 1, stream: "stdout", text: "line 1", progress: null },
        { sequence: 2, time: 2, stream: "stdout", text: "line 2", progress: null },
      ],
    });
    const staleFetched = makeOperation({
      id: "op-live",
      started: 1_700_000_010_000,
      status: "running",
      logs: [
        { sequence: 1, time: 1, stream: "stdout", text: "line 1", progress: null },
      ],
    });
    const historical = makeOperation({
      id: "op-history",
      started: 1_700_000_000_000,
      status: "succeeded",
      ended: 1_700_000_001_000,
    });

    const merged = mergeHydratedRuns(
      [liveProgress],
      [staleFetched, historical]
    );
    expect(merged.map(op => op.id)).toEqual(["op-live", "op-history"]);
    expect(merged[0].logs).toHaveLength(2);
  });

  test("hasFingerprintChanged ignores initial baseline capture and detects either stamp changing", () => {
    const first = { registry_stamp: "100:256", store_stamp: "200:512" };
    expect(hasFingerprintChanged(null, first)).toBe(false);
    expect(hasFingerprintChanged(first, { ...first })).toBe(false);
    expect(
      hasFingerprintChanged(first, { ...first, registry_stamp: "101:256" })
    ).toBe(true);
    expect(
      hasFingerprintChanged(first, { ...first, store_stamp: "205:600" })
    ).toBe(true);
  });
});

describe("settings draft synchronization (MOD-0008)", () => {
  test("adopts persisted settings on late hydration or clean external change", () => {
    const persisted = makeSettings({ theme: "light", cli_path: "/usr/bin/pinora" });

    const hydrated = reconcileSettingsDraft({
      draft: makeSettings({ cli_path: "", template_path: "", theme: "dark" }),
      baseline: null,
      persisted,
      dirty: false,
    });
    expect(hydrated.draft).toEqual(persisted);
    expect(hydrated.baseline).toEqual(persisted);
    expect(hydrated.dirty).toBe(false);
    expect(hydrated.conflict).toBe(false);

    const updated = makeSettings({ ...persisted, view: "list" });
    const synced = reconcileSettingsDraft({
      draft: hydrated.draft,
      baseline: hydrated.baseline,
      persisted: updated,
      dirty: false,
    });
    expect(synced.draft).toEqual(updated);
    expect(synced.dirty).toBe(false);
    expect(synced.conflict).toBe(false);
  });

  test("merges non-conflicting external edits without discarding user edits", () => {
    const baseline = makeSettings({ theme: "dark", view: "grid" });
    const draft = makeSettings({ theme: "light", view: "grid" });
    // Portfolio toggles view to "list" while user edits theme in Settings.
    const persisted = makeSettings({ theme: "dark", view: "list" });

    const reconciled = reconcileSettingsDraft({
      draft,
      baseline,
      persisted,
      dirty: true,
    });
    expect(reconciled.draft.theme).toBe("light");
    expect(reconciled.draft.view).toBe("list");
    expect(reconciled.dirty).toBe(true);
    expect(reconciled.conflict).toBe(false);
    expect(areSettingsEqual(reconciled.baseline, persisted)).toBe(true);
  });

  test("flags conflict when an edited field changes externally to a different value", () => {
    const baseline = makeSettings({ cli_path: "C:/old/pinora.exe" });
    const draft = makeSettings({ cli_path: "C:/user/pinora.exe" });
    const persisted = makeSettings({ cli_path: "C:/external/pinora.exe" });

    const reconciled = reconcileSettingsDraft({
      draft,
      baseline,
      persisted,
      dirty: true,
    });
    expect(reconciled.draft.cli_path).toBe("C:/user/pinora.exe");
    expect(reconciled.dirty).toBe(true);
    expect(reconciled.conflict).toBe(true);
  });
});

describe("create project dialog lifecycle (MOD-0012)", () => {
  test("resets stale terminal run on reopen while preserving active runs", () => {
    expect(
      shouldResetCreateDialog({
        open: true,
        hasTrackedRun: true,
        isTrackedRunActive: false,
      })
    ).toBe(true);

    expect(
      shouldResetCreateDialog({
        open: true,
        hasTrackedRun: true,
        isTrackedRunActive: true,
      })
    ).toBe(false);

    expect(
      shouldResetCreateDialog({
        open: false,
        hasTrackedRun: true,
        isTrackedRunActive: false,
      })
    ).toBe(false);

    expect(
      shouldResetCreateDialog({
        open: true,
        hasTrackedRun: false,
        isTrackedRunActive: false,
      })
    ).toBe(false);
  });
});

describe("platform capabilities and navigation registry (MOD-0011)", () => {
  test("executableDialogOptions applies .exe filter only on Windows", () => {
    expect(executableDialogOptions("windows")).toEqual({
      multiple: false,
      filters: [{ name: "Executable", extensions: ["exe"] }],
    });
    expect(executableDialogOptions("linux")).toEqual({ multiple: false });
    expect(executableDialogOptions("macos")).toEqual({ multiple: false });
    expect(executableDialogOptions(undefined)).toEqual({ multiple: false });
  });

  test("centralized navigation resolves breadcrumbs and active matching", () => {
    expect(resolveBreadcrumb("portfolio", {})).toBe("Portfolio");
    expect(resolveBreadcrumb("favorites", {})).toBe("Favorites");
    expect(resolveBreadcrumb("activity", {})).toBe("Activity");
    expect(resolveBreadcrumb("settings", {})).toBe(SETTINGS_NAV_ITEM.breadcrumb);
    expect(resolveBreadcrumb("project", { projectName: "garden_controller" })).toBe(
      "garden_controller"
    );
    expect(resolveBreadcrumb("project", {})).toBe("Project");
    expect(resolveBreadcrumb("group", { groupName: "Weekend builds" })).toBe(
      "Weekend builds"
    );
    expect(resolveBreadcrumb("group", {})).toBe("Collection");

    const portfolioItem = PRIMARY_NAV_ITEMS.find(
      item => item.route === "portfolio"
    );
    expect(portfolioItem?.matchesRoute?.("project")).toBe(true);
    expect(portfolioItem?.matchesRoute?.("favorites")).toBe(false);
  });
});
