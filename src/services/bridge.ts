import { invoke, isTauri } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import {
  DiagnosticsSchema,
  OperationSchema,
  RuntimeCapabilitiesSchema,
  WorkspaceFingerprintSchema,
  WorkspaceSchema,
  parseBridgeError,
  type Diagnostics,
  type JobRequest,
  type Metadata,
  type Operation,
  type RuntimeCapabilities,
  type Settings,
  type Workspace,
  type WorkspaceFingerprint,
} from "./schemas";

function requireDesktop(): void {
  if (!isTauri()) {
    throw new Error(
      "Studio needs its desktop connection. Start with bun run tauri dev to access local projects, native dialogs and workflows."
    );
  }
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  requireDesktop();
  try {
    return await invoke<T>(command, args);
  } catch (err) {
    throw parseBridgeError(err);
  }
}

export function executableDialogOptions(platform?: string) {
  if (platform === "windows") {
    return {
      multiple: false as const,
      filters: [{ name: "Executable", extensions: ["exe"] }],
    };
  }
  return { multiple: false as const };
}

export const bridge = {
  async load(): Promise<Workspace> {
    return WorkspaceSchema.parse(await call("load_workspace"));
  },
  async fingerprint(): Promise<WorkspaceFingerprint> {
    return WorkspaceFingerprintSchema.parse(await call("workspace_fingerprint"));
  },
  async runs(): Promise<Operation[]> {
    return OperationSchema.array().parse(await call("list_operations"));
  },
  async diagnose(): Promise<Diagnostics> {
    return DiagnosticsSchema.parse(await call("tool_diagnostics"));
  },
  async capabilities(): Promise<RuntimeCapabilities> {
    return RuntimeCapabilitiesSchema.parse(await call("runtime_capabilities"));
  },
  async start(request: JobRequest): Promise<Operation> {
    return OperationSchema.parse(await call("start_operation", { request }));
  },
  async stop(id: string): Promise<void> {
    await call("stop_operation", { id });
  },
  async settings(settings: Settings): Promise<void> {
    await call("save_settings", { settings });
  },
  async metadata(key: string, metadata: Metadata): Promise<void> {
    await call("save_metadata", { key, metadata });
  },
  async import(root: string): Promise<string> {
    return call<string>("import_project", { root });
  },
  async forget(key: string): Promise<void> {
    await call("forget_catalog", { key });
  },
  async location(key: string, target = "root", editor = false): Promise<void> {
    await call("open_project_location", { key, target, editor });
  },
  async export(id: string): Promise<string | null> {
    return call<string | null>("export_operation", { id });
  },
  async copy(text: string): Promise<void> {
    if (isTauri()) {
      await writeText(text);
    } else {
      await navigator.clipboard.writeText(text);
    }
  },
  async directory(): Promise<string | null> {
    requireDesktop();
    const result = await open({ directory: true, multiple: false });
    return typeof result === "string" ? result : null;
  },
  async executable(platform?: string): Promise<string | null> {
    requireDesktop();
    const result = await open(executableDialogOptions(platform));
    return typeof result === "string" ? result : null;
  },
};
