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
import { repositoriesBridge } from "@/services/repositories";
import { WorkspaceChangedPayloadSchema } from "@/services/schemas";
import {
  templateBridge,
  type TemplateWorkspaceSnapshot,
} from "@/services/template";
import { useRepositories } from "./RepositoriesContext";

export interface TemplateContextValue {
  snapshot: TemplateWorkspaceSnapshot | null;
  loading: boolean;
  refreshing: boolean;
  error: string;
  ensureLoaded: () => Promise<void>;
  refresh: (options?: {
    includeRemote?: boolean;
    forceRefresh?: boolean;
  }) => Promise<void>;
  saveTemplatePath: (localPath: string) => Promise<void>;
}

const TemplateContext = createContext<TemplateContextValue | null>(null);

export function TemplateProvider({ children }: { children: ReactNode }) {
  const { refreshOne: refreshRepo } = useRepositories();
  const [snapshot, setSnapshot] = useState<TemplateWorkspaceSnapshot | null>(
    null
  );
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
        const result = await templateBridge.inspectWorkspace(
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

  // Lazy-loaded: never inspects filesystem during unrelated app startup.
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

  const saveTemplatePath = useCallback(
    async (localPath: string) => {
      setRefreshing(true);
      setError("");
      try {
        await repositoriesBridge.savePath("pinora_template", localPath);
        await load(false, true);
        void refreshRepo("pinora_template", {
          includeRemote: false,
          forceRemote: false,
        });
      } catch (err) {
        setError(String(err));
        throw err;
      } finally {
        setRefreshing(false);
      }
    },
    [load, refreshRepo]
  );

  // If settings/repository paths change externally after Template was visited, refresh lazily.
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
    <TemplateContext.Provider
      value={{
        snapshot,
        loading,
        refreshing,
        error,
        ensureLoaded,
        refresh,
        saveTemplatePath,
      }}
    >
      {children}
    </TemplateContext.Provider>
  );
}

export function useTemplate(): TemplateContextValue {
  const ctx = useContext(TemplateContext);
  if (!ctx) {
    throw new Error("useTemplate must be used within TemplateProvider");
  }
  return ctx;
}
