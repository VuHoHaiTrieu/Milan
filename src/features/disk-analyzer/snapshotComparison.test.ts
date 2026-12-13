import { describe, expect, it } from "vitest";
import { compareStorageSnapshots } from "./snapshotComparison";
import { snapshotComparisonMessage } from "./StorageAnalyzer";
import type { StorageSnapshot } from "../../app/device";

const snapshot = (overrides: Partial<StorageSnapshot> = {}): StorageSnapshot => ({
  schemaVersion: 2,
  snapshotId: "snapshot-1",
  createdAtMs: 1_000,
  scopeId: "scope-v2-123-1700000000000000000-1",
  filesProcessed: 10,
  directoriesProcessed: 2,
  bytesKnown: 100,
  partial: false,
  categories: [],
  ...overrides,
});

describe("storage snapshot comparison", () => {
  it("returns bounded deltas for the same complete scope in time order", () => {
    expect(compareStorageSnapshots(snapshot(), snapshot({ snapshotId: "snapshot-2", createdAtMs: 2_000, bytesKnown: 175, filesProcessed: 13 }))).toEqual({
      comparable: true,
      scopeId: "scope-v2-123-1700000000000000000-1",
      fromSnapshotId: "snapshot-1",
      toSnapshotId: "snapshot-2",
      elapsedMs: 1_000,
      bytesDelta: 75,
      filesDelta: 3,
      directoriesDelta: 0,
    });
  });

  it.each([
    ["scopeMismatch", { scopeId: "other" }, {}],
    ["schemaMismatch", { schemaVersion: 1 }, {}],
    ["incomplete", { partial: true }, {}],
    ["nonPositiveInterval", {}, { createdAtMs: 1_000 }],
  ] as const)("rejects %s comparisons", (reason, previous, current) => {
    expect(compareStorageSnapshots(snapshot(previous), snapshot({ snapshotId: "snapshot-2", ...current }))).toEqual({ comparable: false, reason });
  });

  it("rejects comparisons for older records that can reuse a scope ID across restarts", () => {
    const older = snapshot({ schemaVersion: 1, scopeId: "scope-1" });
    const later = { ...older, createdAtMs: 2_000 };
    expect(compareStorageSnapshots(older, later)).toEqual({ comparable: false, reason: "legacyScope" });
  });

  it("explains fail-closed comparison states in both languages", () => {
    const result = compareStorageSnapshots(snapshot(), snapshot({ partial: true }));
    expect(snapshotComparisonMessage(result, "vi")).toContain("chưa hoàn chỉnh");
    expect(snapshotComparisonMessage(result, "en")).toContain("incomplete");
    expect(snapshotComparisonMessage(compareStorageSnapshots(null, null), "en")).toContain("At least two");
  });
});
