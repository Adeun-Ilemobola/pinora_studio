import {
  createContext,
  useCallback,
  useContext,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import {
  repositoriesBridge,
  type RepositorySnapshot,
} from "@/services/repositories";

export interface RepositoriesContextValue {
  repositories: RepositorySnapshot[];
  loading: boolean;
  loaded: boolean;
  error: string;
  refreshingIds: Record<string, boolean>;
  ensureLoaded: () => Promise<void>;
  refreshAll: (options?: {
    includeRemote?: boolean;
    forceRemote?: boolean;
  }) => Promise<void>;
  refreshOne: (
    repoId: string,
    options?: { includeRemote?: boolean; forceRemote?: boolean }
  ) => Promise<void>;
  savePath: (repoId: string, localPath: string) => Promise<RepositorySnapshot>;
}

const RepositoriesContext = createContext<RepositoriesContextValue | null>(
  null
);

export function RepositoriesProvider({ children }: { children: ReactNode }) {
  const [repositories, setRepositories] = useState<RepositorySnapshot[]>([]);
  const [loading, setLoading] = useState(false);
  const [loaded, setLoaded] = useState(false);
  const [error, setError] = useState("");
  const [refreshingIds, setRefreshingIds] = useState<Record<string, boolean>>(
    {}
  );

  const listSeqRef = useRef(0);
  const repoSeqRef = useRef<Record<string, number>>({});
  const inFlightInitialRef = useRef(false);

  const refreshAll = useCallback(
    async (options?: { includeRemote?: boolean; forceRemote?: boolean }) => {
      const includeRemote = options?.includeRemote ?? true;
      const forceRemote = options?.forceRemote ?? false;
      const seq = ++listSeqRef.current;

      setLoading(true);
      setError("");
      try {
        const snapshots = await repositoriesBridge.list(
          includeRemote,
          forceRemote
        );
        if (seq === listSeqRef.current) {
          setRepositories(snapshots);
          setLoaded(true);
        }
      } catch (err) {
        if (seq === listSeqRef.current) {
          setError(String(err));
        }
      } finally {
        if (seq === listSeqRef.current) {
          setLoading(false);
        }
      }
    },
    []
  );

  const ensureLoaded = useCallback(async () => {
    if (loaded || inFlightInitialRef.current) {
      return;
    }
    inFlightInitialRef.current = true;
    try {
      await refreshAll({ includeRemote: true, forceRemote: false });
    } finally {
      inFlightInitialRef.current = false;
    }
  }, [loaded, refreshAll]);

  const refreshOne = useCallback(
    async (
      repoId: string,
      options?: { includeRemote?: boolean; forceRemote?: boolean }
    ) => {
      const includeRemote = options?.includeRemote ?? true;
      const forceRemote = options?.forceRemote ?? false;
      const seq = (repoSeqRef.current[repoId] ?? 0) + 1;
      repoSeqRef.current[repoId] = seq;

      setRefreshingIds(prev => ({ ...prev, [repoId]: true }));
      setError("");
      try {
        const snapshot = await repositoriesBridge.refresh(
          repoId,
          includeRemote,
          forceRemote
        );
        if (repoSeqRef.current[repoId] === seq) {
          setRepositories(current => {
            const exists = current.some(item => item.id === snapshot.id);
            return exists
              ? current.map(item => (item.id === snapshot.id ? snapshot : item))
              : [...current, snapshot];
          });
          setLoaded(true);
        }
      } catch (err) {
        if (repoSeqRef.current[repoId] === seq) {
          setError(String(err));
        }
      } finally {
        if (repoSeqRef.current[repoId] === seq) {
          setRefreshingIds(prev => ({ ...prev, [repoId]: false }));
        }
      }
    },
    []
  );

  const savePath = useCallback(
    async (repoId: string, localPath: string) => {
      setRefreshingIds(prev => ({ ...prev, [repoId]: true }));
      setError("");
      try {
        const updated = await repositoriesBridge.savePath(repoId, localPath);
        setRepositories(current => {
          const exists = current.some(item => item.id === updated.id);
          return exists
            ? current.map(item => (item.id === updated.id ? updated : item))
            : [...current, updated];
        });
        return updated;
      } finally {
        setRefreshingIds(prev => ({ ...prev, [repoId]: false }));
      }
    },
    []
  );

  const value = useMemo<RepositoriesContextValue>(
    () => ({
      repositories,
      loading,
      loaded,
      error,
      refreshingIds,
      ensureLoaded,
      refreshAll,
      refreshOne,
      savePath,
    }),
    [
      repositories,
      loading,
      loaded,
      error,
      refreshingIds,
      ensureLoaded,
      refreshAll,
      refreshOne,
      savePath,
    ]
  );

  return (
    <RepositoriesContext.Provider value={value}>
      {children}
    </RepositoriesContext.Provider>
  );
}

export function useRepositories(): RepositoriesContextValue {
  const ctx = useContext(RepositoriesContext);
  if (!ctx) {
    throw new Error("useRepositories must be used inside RepositoriesProvider");
  }
  return ctx;
}
