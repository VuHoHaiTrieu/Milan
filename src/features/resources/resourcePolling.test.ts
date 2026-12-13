import { afterEach, describe, expect, it, vi } from "vitest";
import { nextResourceDelay, safeResourceInterval, shouldAcceptResourceResponse, startResourcePolling } from "./resourcePolling";

class Page extends EventTarget {
  visibilityState: DocumentVisibilityState = "visible";
  changeVisibility(value: DocumentVisibilityState) {
    this.visibilityState = value;
    this.dispatchEvent(new Event("visibilitychange"));
  }
}

afterEach(() => vi.useRealTimers());

describe("resource polling policy", () => {
  it("clamps unsupported intervals to the safe default", () => {
    expect(safeResourceInterval(2500)).toBe(5000);
    expect(safeResourceInterval(1000)).toBe(1000);
  });
  it("stops hidden and paused polling", () => {
    expect(nextResourceDelay(1000, false, false)).toBeNull();
    expect(nextResourceDelay(5000, true, true)).toBeNull();
  });
  it("does not recreate a timer when an in-flight poll settles after cleanup", async () => {
    vi.useFakeTimers();
    let finish!: () => void;
    const read = vi.fn(() => new Promise<void>(resolve => { finish = resolve; }));
    const stop = startResourcePolling(read, 1000, false, new Page());
    stop();
    finish();
    await vi.advanceTimersByTimeAsync(5000);
    expect(read).toHaveBeenCalledTimes(1);
    expect(vi.getTimerCount()).toBe(0);
  });
  it("resumes once after visibility changes and leaves paused views idle", async () => {
    vi.useFakeTimers();
    const page = new Page();
    page.changeVisibility("hidden");
    const read = vi.fn(async () => {});
    const stop = startResourcePolling(read, 1000, false, page);
    await vi.advanceTimersByTimeAsync(5000);
    expect(read).not.toHaveBeenCalled();
    page.changeVisibility("visible");
    page.changeVisibility("visible");
    await vi.advanceTimersByTimeAsync(1000);
    expect(read).toHaveBeenCalledTimes(1);
    stop();
    const stopPaused = startResourcePolling(read, 1000, true, page);
    await vi.advanceTimersByTimeAsync(5000);
    stopPaused();
    expect(read).toHaveBeenCalledTimes(1);
  });
  it("rejects stale or disposed responses", () => {
    expect(shouldAcceptResourceResponse(2, 1, true)).toBe(false);
    expect(shouldAcceptResourceResponse(2, 2, false)).toBe(false);
    expect(shouldAcceptResourceResponse(2, 2, true)).toBe(true);
  });
});
