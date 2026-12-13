import { describe, expect, it } from "vitest";
import { safePercent } from "./visualization";

describe("visualization value safety", () => {
  it("keeps valid values inside the display range", () => {
    expect(safePercent(0)).toBe(0);
    expect(safePercent(100)).toBe(100);
    expect(safePercent(-10)).toBe(0);
    expect(safePercent(120)).toBe(100);
  });
  it("does not turn unknown or invalid values into zero", () => {
    expect(safePercent(null)).toBeNull();
    expect(safePercent(undefined)).toBeNull();
    expect(safePercent(Number.NaN)).toBeNull();
    expect(safePercent(Number.POSITIVE_INFINITY)).toBeNull();
  });
  it("keeps unavailable battery values separate from a zero-percent fill", () => {
    expect(safePercent(null)).toBeNull();
    expect(safePercent(0)).toBe(0);
  });
});
