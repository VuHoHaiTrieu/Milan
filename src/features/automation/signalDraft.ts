import type { SignalCondition, SignalKind } from "../../app/device";

export const limits = {
  memoryHigh: { initial: 85, min: 60, max: 95 },
  batteryLow: { initial: 20, min: 5, max: 40 },
  storageLow: { initial: 15, min: 5, max: 40 },
} satisfies Record<SignalKind, { initial: number; min: number; max: number }>;
export const kinds = Object.keys(limits) as SignalKind[];
const defaultDraft: SignalCondition = { kind: "memoryHigh", threshold: limits.memoryHigh.initial };

export function validThreshold(kind: SignalKind, threshold: number): boolean {
  return Number.isInteger(threshold) && threshold >= limits[kind].min && threshold <= limits[kind].max;
}

export function parseCondition(value: unknown): SignalCondition | null {
  if (typeof value === "object" && value !== null && Object.keys(value).length === 2 &&
      "kind" in value && "threshold" in value && typeof value.threshold === "number") {
    const kind = kinds.find(candidate => candidate === value.kind);
    if (kind && validThreshold(kind, value.threshold)) return { kind, threshold: value.threshold };
  }
  return null;
}

export function parseSignalDraft(raw: string | null): SignalCondition {
  if (!raw || raw.length > 256) return defaultDraft;
  try {
    return parseCondition(JSON.parse(raw)) ?? defaultDraft;
  } catch {
    return defaultDraft;
  }
}
