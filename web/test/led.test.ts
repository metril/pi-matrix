import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { createPoller, isLit, pitchFor } from '../src/lib/led';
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
