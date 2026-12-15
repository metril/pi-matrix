import type { components } from './schema.d.ts';

export type Event = components['schemas']['Event'];

export interface Sock {
  onopen: ((e: unknown) => void) | null;
  onmessage: ((e: { data: unknown }) => void) | null;
  onclose: ((e: { code: number }) => void) | null;
  close(): void;
}

export const MIN_DELAY = 1000;
export const MAX_DELAY = 30000;
const AUTH_CLOSE = new Set([1008, 4401]);

function defaultUrl(token: string): string {
  const l = globalThis.location;
  const proto = l.protocol === 'https:' ? 'wss:' : 'ws:';
  return `${proto}//${l.host}/api/v1/events?token=${encodeURIComponent(token)}`;
}

/** Event stream with reconnect (1 s doubling to 30 s). Stops on an auth close. Returns a stopper. */
export function connect(
  token: string,
  onEvent: (e: Event) => void,
  opts: { make?: (url: string) => Sock; onAuthClose?: () => void } = {},
): () => void {
  const make = opts.make ?? ((u: string) => new WebSocket(u) as unknown as Sock);
  let delay = MIN_DELAY;
  let stopped = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let sock: Sock | undefined;

  const open = () => {
    sock = make(defaultUrl(token));
    sock.onopen = () => {
      delay = MIN_DELAY;
    };
    sock.onmessage = (m) => {
      try {
        onEvent(JSON.parse(String(m.data)) as Event);
      } catch {
        /* ignore malformed frame */
      }
    };
    sock.onclose = (c) => {
      if (stopped) return;
      if (AUTH_CLOSE.has(c.code)) {
        stopped = true;
        opts.onAuthClose?.();
        return;
      }
      timer = setTimeout(open, delay);
      delay = Math.min(delay * 2, MAX_DELAY);
    };
  };
  open();

  return () => {
    stopped = true;
    if (timer) clearTimeout(timer);
    sock?.close();
  };
}
