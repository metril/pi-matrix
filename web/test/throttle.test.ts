import { expect, test } from 'vitest';
import { acceptRemote, createSender, ECHO_HOLD_MS } from '../src/lib/throttle';

test('one in flight, trailing latest only', async () => {
  const calls: number[] = [];
  let release!: () => void;
  const send = (v: number) => {
    calls.push(v);
    return new Promise<void>((r) => { if (calls.length === 1) release = r; else r(); });
  };
  const s = createSender(send);
  s.push(1); s.push(2); s.push(3);
  expect(calls).toEqual([1]);
  release();
  await s.idle();
  expect(calls).toEqual([1, 3]);
});

test('acceptRemote hold window', () => {
  expect(ECHO_HOLD_MS).toBe(800);
  expect(acceptRemote(1000, true, 0)).toBe(false);
  expect(acceptRemote(1799, false, 1000)).toBe(false);
  expect(acceptRemote(1800, false, 1000)).toBe(true);
});
