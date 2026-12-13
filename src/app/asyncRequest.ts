export interface SharedRequestRef<T> {
  current: Promise<T> | null;
}

/** Reuses an in-flight request so StrictMode replay and retries do not overlap IPC. */
export function getOrCreateSharedRequest<T>(ref: SharedRequestRef<T>, factory: () => Promise<T>): Promise<T> {
  if (ref.current) return ref.current;
  const request = factory();
  ref.current = request;
  request.then(
    () => { if (ref.current === request) ref.current = null; },
    () => { if (ref.current === request) ref.current = null; },
  );
  return request;
}

export function withTimeout<T>(request: Promise<T>, timeoutMs: number, message = "request_timeout"): Promise<T> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const timeout = new Promise<never>((_, reject) => {
    timer = setTimeout(() => reject(new Error(message)), timeoutMs);
  });
  return Promise.race([request, timeout]).finally(() => {
    if (timer !== undefined) clearTimeout(timer);
  });
}
