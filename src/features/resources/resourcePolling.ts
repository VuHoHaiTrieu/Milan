export const RESOURCE_INTERVALS_MS = [1000, 5000, 10000] as const;

export function safeResourceInterval(value: number): number {
  return RESOURCE_INTERVALS_MS.includes(value as (typeof RESOURCE_INTERVALS_MS)[number]) ? value : 5000;
}

export function shouldAcceptResourceResponse(requestSequence: number, latestSequence: number, alive: boolean): boolean {
  return alive && requestSequence === latestSequence;
}

export function nextResourceDelay(intervalMs: number, visible: boolean, paused: boolean): number | null {
  return paused || !visible ? null : safeResourceInterval(intervalMs);
}

type PollVisibility = Pick<Document, "visibilityState" | "addEventListener" | "removeEventListener">;

export function startResourcePolling(read: () => Promise<void>, intervalMs: number, paused: boolean, page: PollVisibility = document): () => void {
  let stopped = false;
  let running = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const schedule = () => {
    clearTimeout(timer);
    const delay = nextResourceDelay(intervalMs, page.visibilityState === "visible", paused);
    if (!stopped && !running && delay !== null) timer = setTimeout(() => void tick(), delay);
  };
  const tick = async () => {
    if (stopped || running || paused || page.visibilityState !== "visible") return;
    running = true;
    try { await read(); }
    finally {
      running = false;
      schedule();
    }
  };
  page.addEventListener("visibilitychange", schedule);
  void tick();
  return () => {
    stopped = true;
    clearTimeout(timer);
    page.removeEventListener("visibilitychange", schedule);
  };
}
