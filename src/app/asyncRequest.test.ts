import { describe, expect, it, vi } from "vitest";
import { getOrCreateSharedRequest, withTimeout, type SharedRequestRef } from "./asyncRequest";

describe("shared asynchronous request guards", () => {
  it("reuses an in-flight request and clears it after completion", async () => {
    let resolve!: (value: string) => void;
    const request = new Promise<string>(done => { resolve = done; });
    const ref: SharedRequestRef<string> = { current: null };
    const factory = vi.fn(() => request);

    expect(getOrCreateSharedRequest(ref, factory)).toBe(request);
    expect(getOrCreateSharedRequest(ref, factory)).toBe(request);
    expect(factory).toHaveBeenCalledOnce();
    resolve("ok");
    await request;
    await Promise.resolve();
    expect(ref.current).toBeNull();
  });

  it("keeps the underlying request shared when the frontend wait times out", async () => {
    vi.useFakeTimers();
    try {
      const request = new Promise<string>(() => undefined);
      const ref: SharedRequestRef<string> = { current: request };
      const pending = withTimeout(request, 25, "snapshot_timeout");
      const rejection = pending.then(() => null, error => error);
      await vi.advanceTimersByTimeAsync(25);
      await expect(rejection).resolves.toMatchObject({ message: "snapshot_timeout" });
      expect(getOrCreateSharedRequest(ref, () => Promise.resolve("new"))).toBe(request);
    } finally {
      vi.useRealTimers();
    }
  });
});
