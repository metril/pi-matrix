import { afterEach, beforeEach, describe, expect, it, test, vi } from 'vitest';
import { createPartParser, createPoller, createStream, isLit, pitchFor } from '../src/lib/led';
import { previewLabel } from '../src/components/LedPreview';

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

test('pitchFor', () => {
  expect(pitchFor(300, 2)).toBe(4);
  expect(pitchFor(100, 1)).toBe(2);
});

test('isLit', () => {
  expect(isLit(15, 15, 15)).toBe(false);
  expect(isLit(0, 16, 0)).toBe(true);
});

const mk = (fetch: () => Promise<Blob>, vis = () => true) => {
  const onFrame = vi.fn();
  const onError = vi.fn();
  return { onFrame, onError, p: createPoller({ fetch, onFrame, onError, visible: vis }) };
};

test('next fetch 1 s after response', async () => {
  const f = vi.fn(() => Promise.resolve(new Blob()));
  const { p, onFrame } = mk(f);
  p.start();
  await vi.advanceTimersByTimeAsync(0);
  expect(f).toHaveBeenCalledTimes(1);
  expect(onFrame).toHaveBeenCalledTimes(1);
  await vi.advanceTimersByTimeAsync(999);
  expect(f).toHaveBeenCalledTimes(1);
  await vi.advanceTimersByTimeAsync(1);
  expect(f).toHaveBeenCalledTimes(2);
  p.stop();
});

test('hidden stops fetching, visible resumes', async () => {
  const f = vi.fn(() => Promise.resolve(new Blob()));
  const { p } = mk(f);
  p.start();
  await vi.advanceTimersByTimeAsync(0);
  p.setVisible(false);
  await vi.advanceTimersByTimeAsync(5000);
  expect(f).toHaveBeenCalledTimes(1);
  p.setVisible(true);
  await vi.advanceTimersByTimeAsync(0);
  expect(f).toHaveBeenCalledTimes(2);
  p.stop();
});

test('error reports and keeps retrying', async () => {
  const f = vi.fn(() => Promise.reject(new Error('x')));
  const { p, onError } = mk(f);
  p.start();
  await vi.advanceTimersByTimeAsync(0);
  await vi.advanceTimersByTimeAsync(1000);
  expect(onError).toHaveBeenCalledTimes(2);
  expect(f).toHaveBeenCalledTimes(2);
  p.stop();
  await vi.advanceTimersByTimeAsync(3000);
  expect(f).toHaveBeenCalledTimes(2);
});

test('previewLabel', () => {
  expect(previewLabel({ source: 'playlist', playlist: 'morning', page: 'clock', queued: 0 }, { morning: 'Morning', clock: 'Clock' })).toBe('Panels showing playlist Morning, page Clock');
});

test('hung fetch is aborted and polling continues', async () => {
  const f = vi.fn((signal: AbortSignal) => new Promise<Blob>((_, rej) => signal.addEventListener('abort', () => rej(new Error('abort')))));
  const onError = vi.fn();
  const p = createPoller({ fetch: f, onFrame: () => {}, onError, visible: () => true });
  p.start();
  await vi.advanceTimersByTimeAsync(5000);
  expect(onError).toHaveBeenCalledTimes(1);
  await vi.advanceTimersByTimeAsync(1000);
  expect(f).toHaveBeenCalledTimes(2);
  p.stop();
});

describe('createStream', () => {
  const enc = new TextEncoder();
  const part = (body: string, type = 'image/png') => enc.encode(`--frame\r\nContent-Type: ${type}\r\nContent-Length: ${body.length}\r\n\r\n${body}\r\n`);
  const resp = (chunks: Uint8Array[], status = 200, hold = false) => {
    let ctl: ReadableStreamDefaultController<Uint8Array>;
    const body = new ReadableStream<Uint8Array>({
      start(c) {
        ctl = c;
        chunks.forEach((x) => c.enqueue(x));
        if (!hold) c.close();
      },
    });
    return { r: new Response(status === 200 ? body : null, { status }), push: (x: Uint8Array) => ctl.enqueue(x) };
  };
  const text = (b: Blob) => b.text();

  it('parser handles parts split across headers, bodies and boundaries', () => {
    const got: string[] = [];
    const push = createPartParser((t, b) => got.push(`${t}:${new TextDecoder().decode(b)}`));
    const all = new Uint8Array([...part('hello'), ...part('wor\r\n\r\nld', 'image/jpeg')]);
    for (let i = 0; i < all.length; i += 3) push(all.subarray(i, i + 3));
    expect(got).toEqual(['image/png:hello', 'image/jpeg:wor\r\n\r\nld']);
  });

  it('delivers frames and stops cleanly', async () => {
    const frames: string[] = [];
    const { r } = resp([part('a'), part('b')], 200, true);
    const s = createStream({ open: async () => r, onFrame: async (b) => frames.push(await text(b)), onError: vi.fn(), onUnsupported: vi.fn(), visible: () => true });
    s.start();
    await vi.waitFor(() => expect(frames).toEqual(['a', 'b']));
    s.stop();
  });

  it('aborts on hide and reopens on show', async () => {
    const signals: AbortSignal[] = [];
    const open = vi.fn(async (sig: AbortSignal) => {
      signals.push(sig);
      return resp([part('x')], 200, true).r;
    });
    const s = createStream({ open, onFrame: vi.fn(), onError: vi.fn(), onUnsupported: vi.fn(), visible: () => true });
    s.start();
    await vi.waitFor(() => expect(open).toHaveBeenCalledTimes(1));
    s.setVisible(false);
    expect(signals[0].aborted).toBe(true);
    s.setVisible(true);
    await vi.waitFor(() => expect(open).toHaveBeenCalledTimes(2));
    s.stop();
    expect(signals[1].aborted).toBe(true);
  });

  it('reconnects with backoff after the stream ends', async () => {
    const open = vi.fn(async () => resp([part('x')]).r);
    const s = createStream({ open, onFrame: vi.fn(), onError: vi.fn(), onUnsupported: vi.fn(), visible: () => true, retryMs: 10 });
    s.start();
    await vi.waitFor(() => expect(open.mock.calls.length).toBeGreaterThanOrEqual(2));
    s.stop();
  });

  it('503 reports unsupported and does not retry', async () => {
    const open = vi.fn(async () => resp([], 503).r);
    const un = vi.fn();
    const s = createStream({ open, onFrame: vi.fn(), onError: vi.fn(), onUnsupported: un, visible: () => true, retryMs: 5, unsupportedRetryMs: 1000 });
    s.start();
    await vi.waitFor(() => expect(un).toHaveBeenCalledTimes(1));
    await vi.advanceTimersByTimeAsync(40);
    expect(open).toHaveBeenCalledTimes(1);
    s.stop();
  });

  it('retries a 503 later and resumes streaming', async () => {
    let n = 0;
    const open = vi.fn(async () => (++n === 1 ? resp([], 503).r : resp([part('z')], 200, true).r));
    const un = vi.fn();
    const resume = vi.fn();
    const frames: string[] = [];
    const s = createStream({ open, onFrame: async (b) => frames.push(await text(b)), onError: vi.fn(), onUnsupported: un, onResume: resume, visible: () => true, unsupportedRetryMs: 100 });
    s.start();
    await vi.waitFor(() => expect(un).toHaveBeenCalledTimes(1));
    expect(open).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(100);
    await vi.waitFor(() => expect(frames).toEqual(['z']));
    expect(resume).toHaveBeenCalledTimes(1);
    s.stop();
  });
});
