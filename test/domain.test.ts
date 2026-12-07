import { describe, expect, test } from "bun:test";
import {
  DiagnosticsSchema,
  OperationEventPayloadSchema,
  ProgressSchema,
  RuntimeCapabilitiesSchema,
  StudioCommandError,
  WorkspaceChangedPayloadSchema,
  WorkspaceFingerprintSchema,
  isActive,
  nameError,
  parseBridgeError,
  progressValue
} from "../src/services/schemas";

describe("CLI validation parity", () => {
  test("valid three-character names and ASCII boundaries", () => {
    for (const name of ["abc", "Ab_9", "COM0", "a".repeat(100)]) {
      expect(nameError(name)).toBeNull();
    }
  });
  test("invalid and reserved names", () => {
    for (const name of ["ab", "1ab", "a-b", "CON", "com9", "LPT1", "äbc", "a".repeat(101)]) {
      expect(nameError(name)).not.toBeNull();
    }
  });
});

describe("progress and completion", () => {
  const base = { task: "create", stage: "Started", message: "Preparing", step: 0, total: 0 };
  test("nullable and omitted detail both accepted", () => {
    expect(ProgressSchema.parse({ ...base, detail: null }).detail).toBeNull();
    expect(ProgressSchema.parse(base).detail).toBeUndefined();
  });
  test("unknown total stays indeterminate, known values clamp", () => {
    expect(progressValue(ProgressSchema.parse(base))).toBeUndefined();
    expect(progressValue(ProgressSchema.parse({ ...base, step: 9, total: 3 }))).toBe(100);
    expect(progressValue(ProgressSchema.parse({ ...base, step: 1, total: 4 }))).toBe(25);
  });
  test("event stage does not define process status", () => {
    expect(ProgressSchema.safeParse("raw output").success).toBe(false);
    expect(isActive({ status: "running" } as never)).toBe(true);
    expect(isActive({ status: "failed" } as never)).toBe(false);
  });
});

describe("Phase 02 backend IPC contracts", () => {
  test("parseBridgeError unwraps structured StudioError payloads and preserves string fallback", () => {
    const structured = parseBridgeError({
      code: "missing_executable",
      message: "Pinora CLI was not found.",
      detail: "ENOENT"
    });
    expect(structured).toBeInstanceOf(StudioCommandError);
    expect(structured.code).toBe("missing_executable");
    expect(structured.message).toBe("Pinora CLI was not found.");
    expect(structured.detail).toBe("ENOENT");
    expect(String(structured)).toBe("Pinora CLI was not found.");

    const plain = parseBridgeError("legacy string error");
    expect(plain.code).toBe("unknown");
    expect(String(plain)).toBe("legacy string error");
  });

  test("typed operation, workspace, diagnostics, capability, and fingerprint payloads validate", () => {
    const opEvent = OperationEventPayloadSchema.parse({
      kind: "progress",
      operation: {
        id: "op-1",
        project_key: null,
        label: "check",
        command: "pinora check",
        cwd: "C:/work/demo",
        status: "running",
        started: 1700000000000,
        ended: null,
        exit_code: null,
        message: "Running check",
        progress: {
          task: "workflow",
          stage: "Step",
          message: "check-all",
          detail: null,
          step: 1,
          total: 2
        },
        logs: [],
        dropped: 0
      }
    });
    expect(opEvent.kind).toBe("progress");

    const wsEvent = WorkspaceChangedPayloadSchema.parse({
      reason: "settings_saved"
    });
    expect(wsEvent.reason).toBe("settings_saved");

    const caps = RuntimeCapabilitiesSchema.parse({
      supports_tree_stop: true,
      platform: "windows"
    });
    expect(caps.supports_tree_stop).toBe(true);

    const fp = WorkspaceFingerprintSchema.parse({
      registry_stamp: "12345.0:256",
      store_stamp: "missing"
    });
    expect(fp.store_stamp).toBe("missing");

    const diag = DiagnosticsSchema.parse({
      cli_path: "C:/Users/Owner/.cargo/bin/pinora.exe",
      cli_found: true,
      cli_source: "path",
      compatible: false,
      outdated_cli: true,
      version: "Legacy (pre-contract)",
      detail: "Discovered an outdated Pinora CLI binary.",
      tools: []
    });
    expect(diag.outdated_cli).toBe(true);
  });
});
