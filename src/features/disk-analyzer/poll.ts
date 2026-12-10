/** Serial polling: no overlapping IPC, no delivery after cleanup, bounded picker wait. */
export function poll<T>(read: () => Promise<T>, receive: (value: T) => boolean,
  failed: (error: unknown) => void, timeoutMs?: number): () => void {
  let stopped = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let deadline: ReturnType<typeof setTimeout> | undefined;
  const stop = () => { stopped = true; clearTimeout(timer); clearTimeout(deadline); };
  const tick = async () => {
    try {
      const value = await read();
      if (stopped) return;
      if (receive(value)) { stop(); return; }
      timer = setTimeout(() => void tick(), 500);
    } catch (error) { if (!stopped) { stop(); failed(error); } }
  };
  if (timeoutMs !== undefined) deadline = setTimeout(() => { if (!stopped) { stop(); failed("picker_timeout"); } }, timeoutMs);
  void tick();
  return stop;
}
