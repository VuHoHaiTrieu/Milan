import { afterEach, describe, expect, it, vi } from "vitest";
import { getSystemSnapshotWithTimeout } from "./device";

const invokeMock = vi.hoisted(() => vi.fn());

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

describe("device snapshot IPC guard", () => {
  afterEach(() => {
    vi.useRealTimers();
    invokeMock.mockReset();
  });

  it("returns the native snapshot before the deadline", async () => {
    const snapshot = { schemaVersion: 1 } as Awaited<ReturnType<typeof getSystemSnapshotWithTimeout>>;
    invokeMock.mockResolvedValue(snapshot);
    await expect(getSystemSnapshotWithTimeout(100)).resolves.toBe(snapshot);
  });

  it("rejects at the deadline instead of leaving Overview loading forever", async () => {
    vi.useFakeTimers();
    invokeMock.mockReturnValue(new Promise(() => undefined));
    const pending = getSystemSnapshotWithTimeout(50);
    const rejection = expect(pending).rejects.toThrow("snapshot_timeout");
    await vi.advanceTimersByTimeAsync(50);
    await rejection;
  });
});
