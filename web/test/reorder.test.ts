import { expect, test } from 'vitest';
import { moveItem, rekey, type Entry } from '../src/lib/reorder';

test('moveItem puts one item at another index', () => {
  expect(moveItem(['a', 'b', 'c'], 2, 0)).toEqual(['c', 'a', 'b']);
  expect(moveItem(['a', 'b', 'c'], 0, 2)).toEqual(['b', 'c', 'a']);
  const l = ['a', 'b'];
  expect(moveItem(l, 0, 0)).toBe(l);
  expect(moveItem(l, 0, 2)).toBe(l);
  expect(moveItem(l, -1, 0)).toBe(l);
});

type R = { id: string; on: boolean };
const id = (r: R) => r.id;
const keys = (l: Entry<R>[]) => l.map((e) => e.key);

test('rekey gives duplicates their own keys and keeps them', () => {
  const [m1, a, m2] = [{ id: 'm', on: true }, { id: 'a', on: true }, { id: 'm', on: true }];
  const first = rekey([], [m1, a, m2], id);
  expect(new Set(keys(first)).size).toBe(3);
  const [k1, ka, k2] = keys(first);
  // moved: the same objects keep their keys
  expect(keys(rekey(first, [m2, m1, a], id))).toEqual([k2, k1, ka]);
  // changed: the other rows keep theirs, the new object takes the one left over
  expect(keys(rekey(first, [m1, a, { ...m2, on: false }], id))).toEqual([k1, ka, k2]);
  // removed and added
  expect(keys(rekey(first, [m1, m2], id))).toEqual([k1, k2]);
  const more = keys(rekey(first, [m1, a, m2, { id: 'm', on: true }], id));
  expect(new Set(more).size).toBe(4);
  // a fresh copy from the server matches by identity
  expect(keys(rekey(first, structuredClone([m1, a, m2]), id))).toEqual([k1, ka, k2]);
});
