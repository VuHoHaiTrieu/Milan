import { describe, expect, it } from "vitest";
import { nextResourceDelay, safeResourceInterval, shouldAcceptResourceResponse } from "./resourcePolling";

describe("resource polling policy", () => {
  it("clamps unsupported intervals to the safe default", () => {
    expect(safeResourceInterval(2500)).toBe(5000);
    expect(safeResourceInterval(1000)).toBe(1000);
  });
  it("throttles hidden pages and stops paused polling", () => {
    expect(nextResourceDelay(1000, false, false)).toBe(10000);
    expect(nextResourceDelay(5000, true, true)).toBeNull();
  });
  it("rejects stale or disposed responses", () => {
    expect(shouldAcceptResourceResponse(2, 1, true)).toBe(false);
    expect(shouldAcceptResourceResponse(2, 2, false)).toBe(false);
    expect(shouldAcceptResourceResponse(2, 2, true)).toBe(true);
  });
});
