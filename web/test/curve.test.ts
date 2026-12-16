import { expect, test } from 'vitest';
import { addInWidestGap, addPoint, interp, levelFor, movePoint, removePoint, RingBuffer, MAX_PTS } from '../src/lib/curve';

const c = [{ temp_c: 30, percent: 20 }, { temp_c: 50, percent: 50 }, { temp_c: 70, percent: 100 }];

test('movePoint clamps between neighbours', () => {
  expect(movePoint(c, 1, 75, 50)[1].temp_c).toBe(69);
  expect(movePoint(c, 1, 10, 50)[1].temp_c).toBe(31);
  expect(movePoint(c, 0, 5, 50)[0].temp_c).toBe(20);
  expect(movePoint(c, 2, 99, 500)[2]).toEqual({ temp_c: 85, percent: 100 });
});
test('movePoint snaps', () => {
  expect(movePoint(c, 1, 47.6, 43)[1]).toEqual({ temp_c: 48, percent: 40 });
});
test('addPoint sorted, capped, no duplicates', () => {
  const a = addPoint(c, 40, 30);
  expect(a.map((p) => p.temp_c)).toEqual([30, 40, 50, 70]);
  expect(addPoint(c, 50, 30)).toBe(c);
  const full = Array.from({ length: MAX_PTS }, (_, i) => ({ temp_c: 20 + i * 5, percent: 10 }));
  expect(addPoint(full, 22, 10)).toBe(full);
});
test('removePoint keeps two', () => {
  expect(removePoint(c, 1)).toHaveLength(2);
  const two = c.slice(0, 2);
  expect(removePoint(two, 0)).toBe(two);
});
test('interp', () => {
  expect(interp(c, 40)).toBe(35);
  expect(interp(c, 10)).toBe(20);
  expect(interp(c, 90)).toBe(100);
});
test('levelFor', () => {
  expect([69, 70, 79, 80].map(levelFor)).toEqual(['ok', 'warn', 'warn', 'danger']);
});
test('RingBuffer drops oldest', () => {
  const r = new RingBuffer(3);
  [1, 2, 3, 4].forEach((v) => r.push(v));
  expect(r.toArray()).toEqual([2, 3, 4]);
});

test('movePoint no-op when no integer fits between neighbours', () => {
  const t = [{ temp_c: 30, percent: 20 }, { temp_c: 30.5, percent: 50 }, { temp_c: 31, percent: 60 }];
  expect(movePoint(t, 1, 31, 70)).toBe(t);
  const f = [{ temp_c: 30.5, percent: 20 }, { temp_c: 40, percent: 50 }, { temp_c: 80, percent: 60 }];
  expect(movePoint(f, 1, 10, 50)[1].temp_c).toBe(31);
});

test('addInWidestGap inserts at the midpoint of the widest gap, interpolated and snapped', () => {
  const a = [{ temp_c: 30, percent: 20 }, { temp_c: 40, percent: 30 }, { temp_c: 80, percent: 100 }];
  expect(addInWidestGap(a).map((p) => p.temp_c)).toEqual([30, 40, 60, 80]);
  expect(addInWidestGap(a)[2].percent).toBe(70);
  expect(addInWidestGap(c)[1].temp_c).toBe(40); // tie: first gap
});
test('addInWidestGap respects limits', () => {
  const full = Array.from({ length: MAX_PTS }, (_, i) => ({ temp_c: 20 + i * 5, percent: 10 }));
  expect(addInWidestGap(full)).toBe(full);
  const tight = [{ temp_c: 30, percent: 0 }, { temp_c: 31, percent: 10 }];
  expect(addInWidestGap(tight)).toBe(tight);
  expect(addInWidestGap([{ temp_c: 30, percent: 0 }])).toHaveLength(1);
});
test('removePoint keeps at least MIN_PTS', () => {
  const two = c.slice(0, 2);
  expect(removePoint(two, 0)).toBe(two);
  expect(removePoint(c, 1)).toHaveLength(2);
});
