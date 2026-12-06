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
  type JobRequest,
  type Metadata,
  type Settings
} from "./workspace";

function desktop() {
  if (!isTauri()) {
    throw new Error(
      "Studio needs its desktop connection. Start with bun run tauri dev to access local projects, native dialogs and workflows."
    );
  }
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  desktop();
  try {
    return await invoke<T>(command, args);
  } catch (err) {
    throw parseBridgeError(err);
  }
}

export const bridge = {
  async load() {
    return WorkspaceSchema.parse(await call("load_workspace"));
  },
  async fingerprint() {
    return WorkspaceFingerprintSchema.parse(await call("workspace_fingerprint"));
  },
  async runs() {
    return OperationSchema.array().parse(await call("list_operations"));
  },
  async diagnose() {
    return DiagnosticsSchema.parse(await call("tool_diagnostics"));
  },
  async capabilities() {
    return RuntimeCapabilitiesSchema.parse(await call("runtime_capabilities"));
  },
  async start(request: JobRequest) {
    return OperationSchema.parse(await call("start_operation", { request }));
  },
  async stop(id: string) {
    await call("stop_operation", { id });
  },
  async settings(settings: Settings) {
    await call("save_settings", { settings });
  },
  async metadata(key: string, metadata: Metadata) {
    await call("save_metadata", { key, metadata });
  },
  async import(root: string) {
    return await call<string>("import_project", { root });
  },
  async forget(key: string) {
    await call("forget_catalog", { key });
  },
  async location(key: string, target = "root", editor = false) {
    await call("open_project_location", { key, target, editor });
  },
  async export(id: string) {
    return await call<string | null>("export_operation", { id });
  },
  async copy(text: string) {
    if (isTauri()) await writeText(text);
    else await navigator.clipboard.writeText(text);
  },
  async directory() {
    desktop();
    const result = await open({ directory: true, multiple: false });
    return typeof result === "string" ? result : null;
  },
  async executable() {
    desktop();
    const result = await open({
      multiple: false,
      filters: [{ name: "Executable", extensions: ["exe"] }]
    });
    return typeof result === "string" ? result : null;
  }
};
