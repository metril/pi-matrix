import type { components } from '../schema.d.ts';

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

export type ConnStatus =
  | { kind: 'connecting' }
  | { kind: 'live' }
  | { kind: 'reconnecting'; retryAt: number; since: number }
  | { kind: 'down'; since: number; retryAt?: number }
  | { kind: 'busy' };

export const DOWN_AFTER = 30_000;

/** Event stream with reconnect (1 s doubling to 30 s). Stops on an auth close; a 503 probe parks it as `busy` until `retryNow`. */
export function connect(
  token: string,
  onEvent: (e: Event) => void,
  opts: {
    make?: (url: string) => Sock;
    onAuthClose?: () => void;
    /** Called when a socket closes before it ever opened (a rejected handshake looks like 1006): returns the HTTP status of a protected request. */
    probe?: () => Promise<number>;
    onStatus?: (s: ConnStatus) => void;
    now?: () => number;
  } = {},
): { stop(): void; retryNow(): void } {
  const make = opts.make ?? ((u: string) => new WebSocket(u) as unknown as Sock);
  const now = opts.now ?? Date.now;
  let delay = MIN_DELAY;
  let stopped = false;
  let busy = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let downTimer: ReturnType<typeof setTimeout> | undefined;
  let sock: Sock | undefined;
  let opened = false;
  let since = 0;
  let retryAt = 0;
  let down = false;
  const emit = (s: ConnStatus) => opts.onStatus?.(s);
  const clearTimers = () => {
    if (timer) clearTimeout(timer);
    if (downTimer) clearTimeout(downTimer);
    timer = downTimer = undefined;
  };
  const lost = () => {
    if (!since) {
      since = now();
      downTimer = setTimeout(() => {
        down = true;
        if (!stopped && !busy) emit({ kind: 'down', since, retryAt });
      }, DOWN_AFTER + 1);
    }
    retryAt = now() + delay;
    emit(down ? { kind: 'down', since, retryAt } : { kind: 'reconnecting', retryAt, since });
  };

  const open = () => {
    timer = undefined;
    if (!since) emit({ kind: 'connecting' });
    sock = make(defaultUrl(token));
    opened = false;
    sock.onopen = () => {
      opened = true;
      delay = MIN_DELAY;
      since = 0;
      down = false;
      busy = false;
      if (downTimer) clearTimeout(downTimer);
      downTimer = undefined;
      emit({ kind: 'live' });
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
        clearTimers();
        opts.onAuthClose?.();
        return;
      }
      const retry = () => {
        if (stopped) return;
        lost();
        timer = setTimeout(open, delay);
        delay = Math.min(delay * 2, MAX_DELAY);
      };
      if (opened || !opts.probe) return retry();
      opts.probe().then(
        (status) => {
          if (stopped) return;
          if (status === 401) {
            stopped = true;
            clearTimers();
            opts.onAuthClose?.();
          } else if (status === 503) {
            busy = true;
            clearTimers();
            since = 0;
            down = false;
            emit({ kind: 'busy' });
          } else retry();
        },
        retry,
      );
    };
  };
  open();

  return {
    stop() {
      stopped = true;
      clearTimers();
      sock?.close();
    },
    /** No-op while a probe is pending or a socket is connecting (no timer, not busy). */
    retryNow() {
      if (stopped || (!timer && !busy)) return;
      busy = false;
      delay = MIN_DELAY;
      if (timer) clearTimeout(timer);
      emit({ kind: 'connecting' });
      open();
    },
  };
}
