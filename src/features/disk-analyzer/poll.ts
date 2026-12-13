import type { SharedRequestRef } from "../../app/asyncRequest";

/** Serial polling: no overlapping IPC, no delivery after cleanup, bounded picker wait. */
export function poll<T>(read: () => Promise<T>, receive: (value: T) => boolean,
  failed: (error: unknown) => void, timeoutMs?: number, sharedRequest?: SharedRequestRef<T>): () => void {
  let stopped = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let deadline: ReturnType<typeof setTimeout> | undefined;
  const stop = () => { stopped = true; clearTimeout(timer); clearTimeout(deadline); };
  const readShared = (): Promise<T> => {
    if (!sharedRequest) return read();
    if (sharedRequest.current) return sharedRequest.current;
    const request = read();
    sharedRequest.current = request;
    request.then(
      () => { if (sharedRequest.current === request) sharedRequest.current = null; },
      () => { if (sharedRequest.current === request) sharedRequest.current = null; },
    );
    return request;
  };
  const tick = async () => {
    try {
      const value = await readShared();
      if (stopped) return;
      if (receive(value)) { stop(); return; }
      timer = setTimeout(() => void tick(), 500);
    } catch (error) { if (!stopped) { stop(); failed(error); } }
  };
  if (timeoutMs !== undefined) deadline = setTimeout(() => { if (!stopped) { stop(); failed("picker_timeout"); } }, timeoutMs);
  void tick();
  return stop;
}
