import { invoke, isTauri } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { DiagnosticsSchema, OperationSchema, WorkspaceSchema, type JobRequest, type Metadata, type Settings } from "./workspace";
function desktop() {
  if (!isTauri()) throw new Error("Studio needs its desktop connection. Start with bun run tauri dev to access local projects, native dialogs and workflows.");
}
export const bridge = {
  async load() {
    desktop();
    return WorkspaceSchema.parse(await invoke("load_workspace"));
  },
  async runs() {
    desktop();
    return OperationSchema.array().parse(await invoke("list_operations"));
  },
  async diagnose() {
    desktop();
    return DiagnosticsSchema.parse(await invoke("tool_diagnostics"));
  },
  async start(request: JobRequest) {
    desktop();
    return OperationSchema.parse(await invoke("start_operation", {
      request
    }));
  },
  async stop(id: string) {
    desktop();
    await invoke("stop_operation", {
      id
    });
  },
  async settings(settings: Settings) {
    desktop();
    await invoke("save_settings", {
      settings
    });
  },
  async metadata(key: string, metadata: Metadata) {
    desktop();
    await invoke("save_metadata", {
      key,
      metadata
    });
  },
  async import(root: string) {
    desktop();
    return await invoke<string>("import_project", {
      root
    });
  },
  async forget(key: string) {
    desktop();
    await invoke("forget_catalog", {
      key
    });
  },
  async location(key: string, target = "root", editor = false) {
    desktop();
    await invoke("open_project_location", {
      key,
      target,
      editor
    });
  },
  async export(id: string) {
    desktop();
    return await invoke<string | null>("export_operation", {
      id
    });
  },
  async copy(text: string) {
    if (isTauri()) await writeText(text);else await navigator.clipboard.writeText(text);
  },
  async directory() {
    desktop();
    const result = await open({
      directory: true,
      multiple: false
    });
    return typeof result === "string" ? result : null;
  },
  async executable() {
    desktop();
    const result = await open({
      multiple: false,
      filters: [{
        name: "Executable",
        extensions: ["exe"]
      }]
    });
    return typeof result === "string" ? result : null;
  }
};
