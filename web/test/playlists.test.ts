import { expect, test } from 'vitest';
import { emptyPage, moveItem, playlistSummary } from '../src/lib/forms';

const pg = (id: string, d: number) => ({ ...emptyPage('text'), id, duration_s: d });

test('playlistSummary counts overrides and skips missing pages', () => {
  const pages = { a: pg('a', 10), b: pg('b', 20) } as never;
  const pl = { id: 'p', name: 'P', items: [{ page: 'a', duration_s: 5 }, { page: 'b' }, { page: 'gone', duration_s: 99 }, { page: 'a', duration_s: null }] };
  expect(playlistSummary(pl, pages)).toBe('3 pages, 35 s');
  expect(playlistSummary({ ...pl, items: [{ page: 'a' }] }, pages)).toBe('1 page, 10 s');
});

test('moveItem swaps and is a no-op at the ends', () => {
  const xs = [1, 2, 3];
  expect(moveItem(xs, 1, -1)).toEqual([2, 1, 3]);
  expect(moveItem(xs, 1, 1)).toEqual([1, 3, 2]);
  expect(moveItem(xs, 0, -1)).toEqual(xs);
  expect(moveItem(xs, 2, 1)).toEqual(xs);
  expect(xs).toEqual([1, 2, 3]);
});
