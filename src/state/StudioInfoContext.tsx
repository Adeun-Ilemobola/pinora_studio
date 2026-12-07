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
import { WorkspaceChangedPayloadSchema } from "@/services/schemas";
import { studioBridge, type StudioInfoSnapshot } from "@/services/studio";

export interface StudioInfoContextValue {
  snapshot: StudioInfoSnapshot | null;
  loading: boolean;
  refreshing: boolean;
  error: string;
  ensureLoaded: () => Promise<void>;
  refresh: (options?: {
    includeRemote?: boolean;
    forceRemote?: boolean;
  }) => Promise<void>;
}

const StudioInfoContext = createContext<StudioInfoContextValue | null>(null);

export function StudioInfoProvider({ children }: { children: ReactNode }) {
  const [snapshot, setSnapshot] = useState<StudioInfoSnapshot | null>(null);
  const [loading, setLoading] = useState(false);
  const [refreshing, setRefreshing] = useState(false);
  const [error, setError] = useState("");
  const loadedRef = useRef(false);
  const genRef = useRef(0);

  const load = useCallback(
    async (includeRemote: boolean, forceRemote: boolean) => {
      const gen = ++genRef.current;
      const initial = !loadedRef.current;
      if (initial) {
        setLoading(true);
      } else {
        setRefreshing(true);
      }
      setError("");
      try {
        const result = await studioBridge.inspect(includeRemote, forceRemote);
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

  // Lazy-loaded: zero eager IPC calls during startup; only inspects when Studio view is opened.
  const ensureLoaded = useCallback(async () => {
    if (loadedRef.current) {
      return;
    }
    await load(false, false);
  }, [load]);

  const refresh = useCallback(
    async (options?: { includeRemote?: boolean; forceRemote?: boolean }) => {
      await load(options?.includeRemote ?? false, options?.forceRemote ?? false);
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
        void load(false, false);
      }
    });
    return () => {
      active = false;
      void stopPromise.then(stop => stop());
    };
  }, [load]);

  return (
    <StudioInfoContext.Provider
      value={{ snapshot, loading, refreshing, error, ensureLoaded, refresh }}
    >
      {children}
    </StudioInfoContext.Provider>
  );
}

export function useStudioInfo(): StudioInfoContextValue {
  const ctx = useContext(StudioInfoContext);
  if (!ctx) {
    throw new Error("useStudioInfo must be used within StudioInfoProvider");
  }
  return ctx;
}
