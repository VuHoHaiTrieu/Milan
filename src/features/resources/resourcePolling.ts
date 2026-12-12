export const RESOURCE_INTERVALS_MS = [1000, 5000, 10000] as const;

export function safeResourceInterval(value: number): number {
  return RESOURCE_INTERVALS_MS.includes(value as (typeof RESOURCE_INTERVALS_MS)[number]) ? value : 5000;
}

export function shouldAcceptResourceResponse(requestSequence: number, latestSequence: number, alive: boolean): boolean {
  return alive && requestSequence === latestSequence;
}

export function nextResourceDelay(intervalMs: number, visible: boolean, paused: boolean): number | null {
  if (paused) return null;
  return visible ? safeResourceInterval(intervalMs) : Math.max(safeResourceInterval(intervalMs), 10000);
}
