import { expect, test, vi } from 'vitest';
import { pending } from '../src/lib/pending';

test('quick changes show at once and make one write with the last value', async () => {
  vi.useFakeTimers();
  const write = vi.fn(async () => {});
  const changed = vi.fn();
  const p = pending<number>(write, changed);
  for (const v of [2, 3, 4]) { p.set(v); await vi.advanceTimersByTimeAsync(100); }
  expect([p.value(), write.mock.calls.length]).toEqual([4, 0]);
  await vi.advanceTimersByTimeAsync(400);
  expect(write.mock.calls).toEqual([[4]]);
  // Written: the saved setting shows again.
  expect(p.value()).toBeUndefined();
  expect(changed).toHaveBeenCalled();
  p.set(5); p.flush();
  expect(write.mock.calls[write.mock.calls.length - 1]).toEqual([5]);
  p.set(6);
  expect(p.take()).toBe(6);
  await vi.advanceTimersByTimeAsync(1000);
  expect(write).toHaveBeenCalledTimes(2);
  vi.useRealTimers();
});
