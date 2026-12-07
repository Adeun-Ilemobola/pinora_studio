import { isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { cliBridge, type CliManagementSnapshot } from "@/services/cli";
import { WorkspaceChangedPayloadSchema } from "@/services/schemas";

export interface CliContextValue {
  snapshot: CliManagementSnapshot | null;
  loading: boolean;
  refreshing: boolean;
  error: string;
  ensureLoaded: () => Promise<void>;
  refresh: (options?: {
    includeRemote?: boolean;
    forceRefresh?: boolean;
  }) => Promise<void>;
}

const CliContext = createContext<CliContextValue | null>(null);

export function CliProvider({ children }: { children: ReactNode }) {
  const [snapshot, setSnapshot] = useState<CliManagementSnapshot | null>(null);
  const [loading, setLoading] = useState(false);
  const [refreshing, setRefreshing] = useState(false);
  const [error, setError] = useState("");
  const loadedRef = useRef(false);
  const genRef = useRef(0);

  const load = useCallback(
    async (includeRemote: boolean, forceRefresh: boolean) => {
      const gen = ++genRef.current;
      const initial = !loadedRef.current;
      if (initial) {
        setLoading(true);
      } else {
        setRefreshing(true);
      }
      setError("");
      try {
        const result = await cliBridge.inspectWorkspace(
          includeRemote,
          forceRefresh
        );
        if (gen !== genRef.current) {
          return;
        }
        setSnapshot(result);
        loadedRef.current = true;
      } catch (err) {
        if (gen === genRef.current) {
          setError(String(err));
        }
      } finally {
        if (gen === genRef.current) {
          setLoading(false);
          setRefreshing(false);
        }
      }
    },
    []
  );

  // Lazy-loaded: never probes CLI binary or scans pinora_cli during unrelated startup.
  const ensureLoaded = useCallback(async () => {
    if (loadedRef.current) {
      return;
    }
    await load(false, false);
  }, [load]);

  const refresh = useCallback(
    async (options?: { includeRemote?: boolean; forceRefresh?: boolean }) => {
      await load(
        options?.includeRemote ?? false,
        options?.forceRefresh ?? true
      );
    },
    [load]
  );

  useEffect(() => {
    if (!isTauri()) {
      return;
    }
    let active = true;
    const stopPromise = listen("studio-workspace-changed", event => {
      if (!active || !loadedRef.current) {
        return;
      }
      const parsed = WorkspaceChangedPayloadSchema.safeParse(event.payload);
      if (parsed.success && parsed.data.reason === "settings_saved") {
        void load(false, true);
      }
    });
    return () => {
      active = false;
      void stopPromise.then(stop => stop());
    };
  }, [load]);

  return (
    <CliContext.Provider
      value={{ snapshot, loading, refreshing, error, ensureLoaded, refresh }}
    >
      {children}
    </CliContext.Provider>
  );
}

export function useCli(): CliContextValue {
  const ctx = useContext(CliContext);
  if (!ctx) {
    throw new Error("useCli must be used within CliProvider");
  }
  return ctx;
}
