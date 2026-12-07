import { isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { bridge } from "@/services/bridge";
import {
  OperationEventPayloadSchema,
  isActive,
  type JobRequest,
  type Operation,
} from "@/services/schemas";
import {
  mergeHydratedRuns,
  shouldPollActiveRuns,
  upsertOperation,
} from "./syncHelpers";
import { useWorkspaceState } from "./WorkspaceContext";

const ACTIVE_RECONCILE_INTERVAL_MS = 2500;

export interface RunnerStatusValue {
  ready: boolean;
  starting: boolean;
  busy: boolean;
}

export interface OperationsContextValue extends RunnerStatusValue {
  runs: Operation[];
  refreshRuns: () => Promise<void>;
  start: (request: JobRequest) => Promise<Operation>;
  stop: (operationId: string) => Promise<void>;
}

const RunnerStatusContext = createContext<RunnerStatusValue | null>(null);
const OperationsContext = createContext<OperationsContextValue | null>(null);

export function OperationsProvider({ children }: { children: ReactNode }) {
  const { refresh: refreshWorkspace, setNotice } = useWorkspaceState();

  const [runs, setRuns] = useState<Operation[]>([]);
  const [ready, setReady] = useState(false);
  const [starting, setStarting] = useState(false);

  const mountedRef = useRef(true);
  const pendingRef = useRef(false);
  const hydratedRef = useRef(false);
  const terminalIdsRef = useRef(new Set<string>());

  const refreshRuns = useCallback(async () => {
    if (pendingRef.current) {
      return;
    }
    pendingRef.current = true;
    try {
      const fetched = await bridge.runs();
      if (!mountedRef.current) {
        return;
      }

      setRuns(current => mergeHydratedRuns(current, fetched));

      if (!hydratedRef.current) {
        for (const operation of fetched) {
          if (!isActive(operation)) {
            terminalIdsRef.current.add(operation.id);
          }
        }
        hydratedRef.current = true;
        return;
      }

      let newlyTerminal = false;
      for (const operation of fetched) {
        if (!isActive(operation) && !terminalIdsRef.current.has(operation.id)) {
          terminalIdsRef.current.add(operation.id);
          newlyTerminal = true;
        }
      }
      if (newlyTerminal) {
        await refreshWorkspace();
      }
    } catch (err) {
      if (mountedRef.current) {
        setNotice(`Activity refresh failed: ${String(err)}`);
      }
    } finally {
      pendingRef.current = false;
    }
  }, [refreshWorkspace, setNotice]);

  useEffect(() => {
    mountedRef.current = true;
    let disposed = false;
    const unlisteners: (() => void)[] = [];

    void (async () => {
      if (!isTauri()) {
        return;
      }

      try {
        // Attach typed operation updates before enabling start actions.
        const stopTyped = await listen("studio-operation-updated", event => {
          const parsed = OperationEventPayloadSchema.safeParse(event.payload);
          if (!parsed.success || disposed) {
            return;
          }
          const { kind, operation } = parsed.data;
          setRuns(current => upsertOperation(current, operation));

          if (
            (kind === "completed" ||
              kind === "failed" ||
              kind === "cancelled") &&
            !terminalIdsRef.current.has(operation.id)
          ) {
            terminalIdsRef.current.add(operation.id);
            void refreshWorkspace();
          }
        });
        if (disposed) {
          stopTyped();
        } else {
          unlisteners.push(stopTyped);
        }

        // Preserve legacy operation signal fallback for older harnesses.
        const stopLegacy = await listen("studio-operation", () => {
          if (!disposed) {
            void refreshRuns();
          }
        });
        if (disposed) {
          stopLegacy();
        } else {
          unlisteners.push(stopLegacy);
        }

        if (!disposed) {
          setReady(true);
          // Single initial hydration pass; no idle polling timer is started.
          await refreshRuns();
        }
      } catch (err) {
        if (!disposed) {
          setNotice(`Operation listener setup failed: ${String(err)}`);
        }
      }
    })();

    return () => {
      disposed = true;
      mountedRef.current = false;
      unlisteners.forEach(stop => stop());
    };
  }, [refreshRuns, refreshWorkspace, setNotice]);

  const hasActiveRun = shouldPollActiveRuns(runs);

  // Active-only fallback reconciliation timer: never runs while idle.
  useEffect(() => {
    if (!isTauri() || !ready || !hasActiveRun) {
      return;
    }
    const timer = setInterval(() => {
      void refreshRuns();
    }, ACTIVE_RECONCILE_INTERVAL_MS);

    return () => {
      clearInterval(timer);
    };
  }, [ready, hasActiveRun, refreshRuns]);

  const start = useCallback(
    async (request: JobRequest) => {
      if (!ready || starting) {
        throw new Error("The operation connection is not ready.");
      }
      setStarting(true);
      try {
        const operation = await bridge.start(request);
        if (mountedRef.current) {
          setRuns(current => upsertOperation(current, operation));
        }
        return operation;
      } finally {
        if (mountedRef.current) {
          setStarting(false);
        }
      }
    },
    [ready, starting]
  );

  const stop = useCallback(
    async (operationId: string) => {
      await bridge.stop(operationId);
      await refreshRuns();
    },
    [refreshRuns]
  );

  const busy = starting || hasActiveRun;

  const runnerStatus = useMemo<RunnerStatusValue>(
    () => ({ ready, starting, busy }),
    [ready, starting, busy]
  );

  const operationsValue = useMemo<OperationsContextValue>(
    () => ({
      runs,
      ready,
      starting,
      busy,
      refreshRuns,
      start,
      stop,
    }),
    [runs, ready, starting, busy, refreshRuns, start, stop]
  );

  return (
    <RunnerStatusContext.Provider value={runnerStatus}>
      <OperationsContext.Provider value={operationsValue}>
        {children}
      </OperationsContext.Provider>
    </RunnerStatusContext.Provider>
  );
}

export function useRunnerStatus(): RunnerStatusValue {
  const context = useContext(RunnerStatusContext);
  if (!context) {
    throw new Error("useRunnerStatus must be used inside OperationsProvider.");
  }
  return context;
}

export function useOperations(): OperationsContextValue {
  const context = useContext(OperationsContext);
  if (!context) {
    throw new Error("useOperations must be used inside OperationsProvider.");
  }
  return context;
}
