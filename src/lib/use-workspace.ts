import { useCallback, useEffect, useRef, useState } from "react";
import { isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { bridge } from "@/services/bridge";
import {
  OperationEventPayloadSchema,
  isActive,
  type JobRequest,
  type Metadata,
  type Operation,
  type Settings,
  type Workspace,
} from "@/services/schemas";
export function useWorkspace() {
  const [workspace, setWorkspace] = useState<Workspace>();
  const [runs, setRuns] = useState<Operation[]>([]);
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(true);
  const [ready, setReady] = useState(false);
  const [starting, setStarting] = useState(false);
  const [notice, setNotice] = useState("");
  const terminal = useRef(new Set<string>());
  const alive = useRef(true);
  const pending = useRef(false);
  const refresh = useCallback(async () => {
    try {
      const next = await bridge.load();
      if (alive.current) {
        setWorkspace(next);
        setError("");
      }
      return next;
    } catch (e) {
      if (alive.current) setError(String(e));
    } finally {
      if (alive.current) setLoading(false);
    }
  }, []);
  const refreshRuns = useCallback(async () => {
    if (pending.current) return;
    pending.current = true;
    try {
      const next = await bridge.runs();
      if (!alive.current) return;
      setRuns(next);
      let changed = false;
      for (const op of next) if (!isActive(op) && !terminal.current.has(op.id)) {
        terminal.current.add(op.id);
        changed = true;
      }
      if (changed) await refresh();
    } catch (e) {
      if (alive.current) setNotice(`Activity refresh failed: ${String(e)}`);
    } finally {
      pending.current = false;
    }
  }, [refresh]);
  useEffect(() => {
    alive.current = true;
    let disposed = false;
    const stops: (() => void)[] = [];
    let timer: ReturnType<typeof setInterval> | undefined;
    void (async () => {
      try {
        if (isTauri()) {
          // Register once at workspace scope before any process-start control is enabled.
          const stopTyped = await listen("studio-operation-updated", event => {
            const parsed = OperationEventPayloadSchema.safeParse(event.payload);
            if (!parsed.success || !alive.current) return;
            const { kind, operation } = parsed.data;
            setRuns(old => [operation, ...old.filter(r => r.id !== operation.id)].slice(0, 50));
            if (["completed", "failed", "cancelled"].includes(kind) && !terminal.current.has(operation.id)) {
              terminal.current.add(operation.id);
              void refresh();
            }
          });
          if (disposed) stopTyped();else stops.push(stopTyped);
          for (const [name, callback] of [["studio-operation", () => {
            void refreshRuns();
          }], ["studio-close-blocked", () => setNotice("Stop or finish the active operation before closing Studio.")]] as const) {
            const stop = await listen(name, callback);
            if (disposed) stop();else stops.push(stop);
          }
          if (!disposed) {
            setReady(true);
            timer = setInterval(() => {
              void refreshRuns();
            }, 850);
          }
        }
        await refresh();
        if (!disposed && isTauri()) await refreshRuns();
      } catch (e) {
        if (!disposed) {
          setError(`Desktop event connection failed: ${String(e)}`);
          setLoading(false);
        }
      }
    })();
    return () => {
      disposed = true;
      alive.current = false;
      stops.forEach(stop => stop());
      if (timer) clearInterval(timer);
    };
  }, [refresh, refreshRuns]);
  const start = async (request: JobRequest) => {
    if (!ready || starting) throw new Error("The operation connection is not ready.");
    setStarting(true);
    try {
      const op = await bridge.start(request);
      setRuns(old => [op, ...old.filter(r => r.id !== op.id)]);
      void refreshRuns();
      return op;
    } finally {
      setStarting(false);
    }
  };
  const metadata = async (key: string, value: Metadata) => {
    await bridge.metadata(key, value);
    await refresh();
  };
  const settings = async (value: Settings) => {
    await bridge.settings(value);
    await refresh();
  };
  return {
    workspace,
    runs,
    error,
    loading,
    ready,
    starting,
    notice,
    setNotice,
    refresh,
    refreshRuns,
    start,
    metadata,
    settings,
    busy: starting || runs.some(isActive)
  };
}
export type WorkspaceController = ReturnType<typeof useWorkspace>;
