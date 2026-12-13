import { describe, expect, it } from "vitest";
import { calculateUsagePercent, formatBytes, formatPercent, formatTimestamp, isNearlyFull } from "./format";

describe("device display formatting", () => {
  it("formats byte values with stable units", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(108, "en")).toBe("108 B");
    expect(formatBytes(1536, "vi")).toBe("1,5 KiB");
    expect(formatBytes(1024 * 1024 * 2)).toBe("2.0 MiB");
    expect(formatBytes(-1)).toBe("Unavailable");
  });

  it("rejects invalid timestamps", () => {
    expect(formatTimestamp(Number.NaN)).toBe("Unavailable");
    expect(formatTimestamp(0)).not.toBe("Unavailable");
    expect(formatPercent(120)).toBe("100.0%");
    expect(calculateUsagePercent(85, 100)).toBe(85);
    expect(isNearlyFull(85)).toBe(true);
    expect(isNearlyFull(84.9)).toBe(false);
  });
});
