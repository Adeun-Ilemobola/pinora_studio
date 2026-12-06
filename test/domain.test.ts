import { describe, expect, test } from "bun:test";
import { nameError, progressValue, ProgressSchema, isActive } from "../src/lib/workspace";
describe("CLI validation parity", () => {
  test("valid three-character names and ASCII boundaries", () => { for (const name of ["abc", "Ab_9", "COM0", "a".repeat(100)]) expect(nameError(name)).toBeNull(); });
  test("invalid and reserved names", () => { for (const name of ["ab", "1ab", "a-b", "CON", "com9", "LPT1", "äbc", "a".repeat(101)]) expect(nameError(name)).not.toBeNull(); });
});
describe("progress and completion", () => {
  const base = { task: "create", stage: "Started", message: "Preparing", step: 0, total: 0 };
  test("nullable and omitted detail both accepted", () => { expect(ProgressSchema.parse({ ...base, detail: null }).detail).toBeNull(); expect(ProgressSchema.parse(base).detail).toBeUndefined(); });
  test("unknown total stays indeterminate, known values clamp", () => { expect(progressValue(ProgressSchema.parse(base))).toBeUndefined(); expect(progressValue(ProgressSchema.parse({ ...base, step: 9, total: 3 }))).toBe(100); expect(progressValue(ProgressSchema.parse({ ...base, step: 1, total: 4 }))).toBe(25); });
  test("event stage does not define process status", () => { expect(ProgressSchema.safeParse("raw output").success).toBe(false); expect(isActive({ status: "running" } as never)).toBe(true); expect(isActive({ status: "failed" } as never)).toBe(false); });
});
