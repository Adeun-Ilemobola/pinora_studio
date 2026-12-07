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
  DEFAULT_CAPABILITIES,
  WorkspaceChangedPayloadSchema,
  type Metadata,
  type RuntimeCapabilities,
  type Settings,
  type Workspace,
  type WorkspaceFingerprint,
} from "@/services/schemas";
import { hasFingerprintChanged } from "./syncHelpers";

const FOCUS_CHECK_COOLDOWN_MS = 3000;

export interface WorkspaceContextValue {
  workspace: Workspace | undefined;
  capabilities: RuntimeCapabilities;
  loading: boolean;
  error: string;
  notice: string;
  setNotice: (message: string) => void;
  refresh: () => Promise<Workspace | undefined>;
  saveMetadata: (key: string, value: Metadata) => Promise<void>;
  saveSettings: (value: Settings) => Promise<void>;
  forgetCatalog: (key: string) => Promise<void>;
}

const WorkspaceContext = createContext<WorkspaceContextValue | null>(null);

export function WorkspaceProvider({ children }: { children: ReactNode }) {
  const [workspace, setWorkspace] = useState<Workspace>();
  const [capabilities, setCapabilities] =
    useState<RuntimeCapabilities>(DEFAULT_CAPABILITIES);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");

  const mountedRef = useRef(true);
  const lastFingerprintRef = useRef<WorkspaceFingerprint | null>(null);
  const lastFocusCheckRef = useRef(0);

  const captureFingerprint = useCallback(async () => {
    if (!isTauri()) {
      return;
    }
    try {
      const stamp = await bridge.fingerprint();
      if (mountedRef.current) {
        lastFingerprintRef.current = stamp;
      }
    } catch {
      // Non-fatal: older harnesses or unavailable stat checks fall back cleanly.
    }
  }, []);

  const refresh = useCallback(async () => {
    try {
      const next = await bridge.load();
      if (mountedRef.current) {
        setWorkspace(next);
        setError("");
      }
      void captureFingerprint();
      return next;
    } catch (err) {
      if (mountedRef.current) {
        setError(String(err));
      }
      return undefined;
    } finally {
      if (mountedRef.current) {
        setLoading(false);
      }
    }
  }, [captureFingerprint]);

  const checkExternalChanges = useCallback(async () => {
    if (!isTauri()) {
      return;
    }
    const now = Date.now();
    if (now - lastFocusCheckRef.current < FOCUS_CHECK_COOLDOWN_MS) {
      return;
    }
    lastFocusCheckRef.current = now;

    try {
      const nextStamp = await bridge.fingerprint();
      if (!mountedRef.current) {
        return;
      }
      const changed = hasFingerprintChanged(
        lastFingerprintRef.current,
        nextStamp
      );
      lastFingerprintRef.current = nextStamp;
      if (changed) {
        await refresh();
      }
    } catch {
      // Ignore transient stat/fingerprint failures on focus checks.
    }
  }, [refresh]);

  useEffect(() => {
    mountedRef.current = true;
    let disposed = false;
    const unlisteners: (() => void)[] = [];

    void (async () => {
      if (isTauri()) {
        try {
          const caps = await bridge.capabilities();
          if (!disposed) {
            setCapabilities(caps);
          }
        } catch {
          // Keep DEFAULT_CAPABILITIES fallback if backend capability probe fails.
        }

        try {
          const stopWorkspaceChanged = await listen(
            "studio-workspace-changed",
            event => {
              const parsed = WorkspaceChangedPayloadSchema.safeParse(
                event.payload
              );
              if (parsed.success && !disposed) {
                void refresh();
              }
            }
          );
          if (disposed) {
            stopWorkspaceChanged();
          } else {
            unlisteners.push(stopWorkspaceChanged);
          }

          const stopCloseBlocked = await listen("studio-close-blocked", () => {
            if (!disposed) {
              setNotice(
                "Stop or finish the active operation before closing Studio."
              );
            }
          });
          if (disposed) {
            stopCloseBlocked();
          } else {
            unlisteners.push(stopCloseBlocked);
          }
        } catch (err) {
          if (!disposed) {
            setError(`Desktop event connection failed: ${String(err)}`);
            setLoading(false);
          }
        }
      }

      if (!disposed) {
        await refresh();
      }
    })();

    const handleFocus = () => {
      void checkExternalChanges();
    };
    const handleVisibilityChange = () => {
      if (document.visibilityState === "visible") {
        void checkExternalChanges();
      }
    };

    window.addEventListener("focus", handleFocus);
    document.addEventListener("visibilitychange", handleVisibilityChange);

    return () => {
      disposed = true;
      mountedRef.current = false;
      unlisteners.forEach(stop => stop());
      window.removeEventListener("focus", handleFocus);
      document.removeEventListener("visibilitychange", handleVisibilityChange);
    };
  }, [refresh, checkExternalChanges]);

  const saveMetadata = useCallback(
    async (key: string, value: Metadata) => {
      await bridge.metadata(key, value);
      await refresh();
    },
    [refresh]
  );

  const saveSettings = useCallback(
    async (value: Settings) => {
      await bridge.settings(value);
      await refresh();
    },
    [refresh]
  );

  const forgetCatalog = useCallback(
    async (key: string) => {
      await bridge.forget(key);
      await refresh();
    },
    [refresh]
  );

  const value = useMemo<WorkspaceContextValue>(
    () => ({
      workspace,
      capabilities,
      loading,
      error,
      notice,
      setNotice,
      refresh,
      saveMetadata,
      saveSettings,
      forgetCatalog,
    }),
    [
      workspace,
      capabilities,
      loading,
      error,
      notice,
      refresh,
      saveMetadata,
      saveSettings,
      forgetCatalog,
    ]
  );

  return (
    <WorkspaceContext.Provider value={value}>
      {children}
    </WorkspaceContext.Provider>
  );
}

export function useWorkspaceState(): WorkspaceContextValue {
  const context = useContext(WorkspaceContext);
  if (!context) {
    throw new Error(
      "useWorkspaceState must be used inside a WorkspaceProvider."
    );
  }
  return context;
}
