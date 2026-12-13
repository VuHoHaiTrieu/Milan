import type { StorageSnapshot } from "../../app/device";

export type SnapshotComparison =
  | { comparable: true; scopeId: string; fromSnapshotId: string; toSnapshotId: string; elapsedMs: number; bytesDelta: number; filesDelta: number; directoriesDelta: number }
  | { comparable: false; reason: "missing" | "scopeMismatch" | "schemaMismatch" | "legacyScope" | "incomplete" | "invalidTime" | "nonPositiveInterval" };

/** Compare aggregate metadata only; never treats partial or unrelated snapshots as growth evidence. */
export function compareStorageSnapshots(previous: StorageSnapshot | null, current: StorageSnapshot | null): SnapshotComparison {
  if (!previous || !current) return { comparable: false, reason: "missing" };
  if (previous.scopeId !== current.scopeId) return { comparable: false, reason: "scopeMismatch" };
  if (previous.schemaVersion !== current.schemaVersion) return { comparable: false, reason: "schemaMismatch" };
  if (previous.schemaVersion !== 2 || !previous.scopeId.startsWith("scope-v2-")) return { comparable: false, reason: "legacyScope" };
  if (previous.partial || current.partial) return { comparable: false, reason: "incomplete" };
  const elapsedMs = Number(current.createdAtMs) - Number(previous.createdAtMs);
  if (!Number.isFinite(elapsedMs) || !Number.isFinite(Number(previous.createdAtMs)) || !Number.isFinite(Number(current.createdAtMs))) {
    return { comparable: false, reason: "invalidTime" };
  }
  if (elapsedMs <= 0) return { comparable: false, reason: "nonPositiveInterval" };
  return {
    comparable: true,
    scopeId: current.scopeId,
    fromSnapshotId: previous.snapshotId,
    toSnapshotId: current.snapshotId,
    elapsedMs,
    bytesDelta: current.bytesKnown - previous.bytesKnown,
    filesDelta: current.filesProcessed - previous.filesProcessed,
    directoriesDelta: current.directoriesProcessed - previous.directoriesProcessed,
  };
}
