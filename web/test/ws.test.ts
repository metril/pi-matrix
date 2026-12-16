import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { connect, type ConnStatus, type Sock } from '../src/lib/ws';

class Fake implements Sock {
  onopen: Sock['onopen'] = null;
  onmessage: Sock['onmessage'] = null;
  onclose: Sock['onclose'] = null;
  closed = false;
  close() {
    this.closed = true;
  }
}

let socks: Fake[];
const make = () => {
  const s = new Fake();
  socks.push(s);
  return s;
};

beforeEach(() => {
  socks = [];
  vi.useFakeTimers();
  vi.stubGlobal('location', { protocol: 'http:', host: 'h' });
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

test('ws_backoff_caps_at_30s', () => {
  connect('t', () => {}, { make });
  const waits: number[] = [];
  for (let i = 0; i < 8; i++) {
    const n = socks.length;
    socks[n - 1].onclose!({ code: 1006 });
    let w = 0;
    while (socks.length === n) {
      vi.advanceTimersByTime(1000);
      w += 1000;
    }
    waits.push(w);
  }
  expect(waits).toEqual([1000, 2000, 4000, 8000, 16000, 30000, 30000, 30000]);
});

test('ws_backoff_resets_after_open', () => {
  connect('t', () => {}, { make });
  socks[0].onclose!({ code: 1006 });
  vi.advanceTimersByTime(1000);
  socks[1].onclose!({ code: 1006 });
  vi.advanceTimersByTime(2000);
  expect(socks.length).toBe(3);
  socks[2].onopen!({});
  socks[2].onclose!({ code: 1006 });
  vi.advanceTimersByTime(999);
  expect(socks.length).toBe(3);
  vi.advanceTimersByTime(1);
  expect(socks.length).toBe(4);
});

test('ws_stops_on_auth_close', () => {
  const auth = vi.fn();
  connect('t', () => {}, { make, onAuthClose: auth });
  socks[0].onclose!({ code: 1008 });
  vi.advanceTimersByTime(120000);
  expect(socks.length).toBe(1);
  expect(auth).toHaveBeenCalledTimes(1);
});

test('ws_stopper_halts_reconnect_and_token_in_url', () => {
  const urls: string[] = [];
  const stop = connect('a b', () => {}, {
    make: (u) => {
      urls.push(u);
      return make();
    },
  });
  expect(urls[0]).toBe('ws://h/api/v1/events?token=a%20b');
  socks[0].onclose!({ code: 1006 });
  stop.stop();
  vi.advanceTimersByTime(60000);
  expect(socks.length).toBe(1);
});

test('ws_revoked_token_probe_401_returns_to_pairing_once_no_reconnect', async () => {
  const auth = vi.fn();
  const probe = vi.fn().mockResolvedValue(401);
  connect('t', () => {}, { make, onAuthClose: auth, probe });
  socks[0].onclose!({ code: 1006 });
  await vi.advanceTimersByTimeAsync(120000);
  expect(probe).toHaveBeenCalledTimes(1);
  expect(auth).toHaveBeenCalledTimes(1);
  expect(socks.length).toBe(1);
});

test('ws_probe_ok_keeps_reconnecting', async () => {
  const probe = vi.fn().mockResolvedValue(200);
  connect('t', () => {}, { make, probe });
  socks[0].onclose!({ code: 1006 });
  await vi.advanceTimersByTimeAsync(1000);
  expect(socks.length).toBe(2);
});

test('ws_probe_skipped_after_open', async () => {
  const probe = vi.fn().mockResolvedValue(401);
  connect('t', () => {}, { make, probe });
  socks[0].onopen!({});
  socks[0].onclose!({ code: 1006 });
  await vi.advanceTimersByTimeAsync(1000);
  expect(probe).not.toHaveBeenCalled();
  expect(socks.length).toBe(2);
});

const last = <T extends unknown>(a: T[]): T => a[a.length - 1];

function track() {
  const st: ConnStatus[] = [];
  return { st, onStatus: (s: ConnStatus) => st.push(s) };
}

test('ws_status_connecting_live_reconnecting', () => {
  const t = track();
  vi.setSystemTime(10_000);
  connect('t', () => {}, { make, ...t });
  socks[0].onopen!({});
  socks[0].onclose!({ code: 1006 });
  expect(t.st).toEqual([
    { kind: 'connecting' },
    { kind: 'live' },
    { kind: 'reconnecting', retryAt: 11_000, since: 10_000 },
  ]);
});

test('ws_down_after_30s_without_open', () => {
  const t = track();
  connect('t', () => {}, { make, ...t });
  socks[0].onclose!({ code: 1006 });
  vi.advanceTimersByTime(30_000);
  expect(last(t.st).kind).toBe('reconnecting');
  vi.advanceTimersByTime(1_000);
  expect(last(t.st).kind).toBe('down');
  socks[socks.length - 1].onopen!({});
  expect(last(t.st)).toEqual({ kind: 'live' });
});

test('ws_probe_503_is_busy_no_timer_and_retry_now_opens', async () => {
  const t = track();
  const probe = vi.fn().mockResolvedValue(503);
  const c = connect('t', () => {}, { make, probe, ...t });
  socks[0].onclose!({ code: 1006 });
  await vi.advanceTimersByTimeAsync(120_000);
  expect(last(t.st)).toEqual({ kind: 'busy' });
  expect(socks.length).toBe(1);
  c.retryNow();
  expect(socks.length).toBe(2);
  expect(last(t.st)).toEqual({ kind: 'connecting' });
});

test('ws_retry_now_opens_immediately', () => {
  const c = connect('t', () => {}, { make });
  socks[0].onclose!({ code: 1006 });
  c.retryNow();
  expect(socks.length).toBe(2);
  vi.advanceTimersByTime(60_000);
  expect(socks.length).toBe(2);
});

test('ws_retry_now_emits_connecting', () => {
  const t = track();
  const c = connect('t', () => {}, { make, ...t });
  socks[0].onclose!({ code: 1006 });
  c.retryNow();
  expect(last(t.st)).toEqual({ kind: 'connecting' });
});
