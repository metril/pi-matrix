export const ECHO_HOLD_MS = 800;

/** Remote values are ignored while dragging and for ECHO_HOLD_MS after release. */
export const acceptRemote = (now: number, dragging: boolean, releasedAt: number): boolean =>
  !dragging && now - releasedAt >= ECHO_HOLD_MS;

/** At most one request in flight; while busy only the latest pushed value is kept. */
export function createSender<T>(send: (v: T) => Promise<unknown>) {
  let busy = false;
  let pending: { v: T } | null = null;
  let done: Promise<void> = Promise.resolve();
  const run = async (v: T): Promise<void> => {
    busy = true;
    try { await send(v); } catch { /* caller surfaces errors */ }
    busy = false;
    if (pending) { const n = pending.v; pending = null; await run(n); }
  };
  return {
    push(v: T): void {
      if (busy) pending = { v };
      else done = run(v);
    },
    idle: (): Promise<void> => done,
  };
}
