import { expect, test } from 'vitest';
import { emptyPage, pageSummary, uniqueId, ID_RE, PAGE_TYPES, parsePoints, slugify, uploadError, validatePage } from '../src/lib/forms';

test('slugify_matches_regex', () => {
  for (const s of ['Hello World!', '  --A_b-- ', 'x'.repeat(80), 'ÄÖ ü', 'a'.repeat(31) + ' b']) {
    const r = slugify(s);
    if (r) expect(r).toMatch(ID_RE);
  }
  expect(slugify('Hello World!')).toBe('hello-world');
  expect(slugify('x'.repeat(80))).toHaveLength(32);
  expect(slugify('!!!')).toBe('');
});

test('empty_page_valid_per_type', () => {
  expect(PAGE_TYPES).toHaveLength(7);
  for (const t of PAGE_TYPES) {
    const p = emptyPage(t);
    expect(p.type).toBe(t);
    // icon/image need media chosen; everything else is valid as created.
    const err = validatePage(p);
    if (t === 'icon' || t === 'image') expect(err).not.toBeNull();
    else expect(err).toBeNull();
    if (t === 'icon') expect(validatePage({ ...(p as any), icon: 'sun' })).toBeNull();
    if (t === 'image') expect(validatePage({ ...(p as any), media: 'm1' })).toBeNull();
  }
});

test('validate_rejects_bad_values', () => {
  expect(validatePage({ ...emptyPage('clock'), duration_s: 0 })?.field).toBe('duration_s');
  expect(validatePage({ ...emptyPage('clock'), id: 'Bad' })?.field).toBe('id');
  expect(validatePage({ ...(emptyPage('progress') as any), percent: 101 })?.field).toBe('percent');
  expect(validatePage({ ...(emptyPage('graph') as any), min: 5, max: 5 })?.field).toBe('max');
});

test('parse_points_rejects_nan_and_129', () => {
  expect(parsePoints('1, 2.5\n3')).toEqual([1, 2.5, 3]);
  expect(parsePoints('')).toEqual([]);
  expect(parsePoints('1, abc')).toMatchObject({ field: 'points' });
  expect(parsePoints('NaN')).toMatchObject({ field: 'points' });
  expect(parsePoints('Infinity')).toMatchObject({ field: 'points' });
  expect(parsePoints(Array(128).fill(1).join(','))).toHaveLength(128);
  expect(parsePoints(Array(129).fill(1).join(','))).toMatchObject({ field: 'points' });
});

test('upload_size_limit', () => {
  expect(uploadError(4 * 1024 * 1024)).toBeNull();
  expect(uploadError(4 * 1024 * 1024 + 1)).not.toBeNull();
});

import { limiter, newIdError, withPoints } from '../src/lib/forms';

test('new_id_collision_rejected', () => {
  expect(newIdError('a', ['a', 'b'])).toMatchObject({ field: 'id' });
  expect(newIdError('c', ['a', 'b'])).toBeNull();
});

test('graph_save_reparses_points', () => {
  const g = { ...(emptyPage('graph') as any), points: [1, 2] };
  expect(withPoints(g, '1, x')).toMatchObject({ field: 'points' });
  expect((withPoints(g, '3 4') as any).points).toEqual([3, 4]);
  const c = emptyPage('clock');
  expect(withPoints(c, 'junk')).toBe(c);
});

test('limiter_caps_concurrency', async () => {
  const run = limiter(4);
  let cur = 0, max = 0;
  await Promise.all(Array.from({ length: 20 }, () => run(async () => {
    max = Math.max(max, ++cur);
    await new Promise((r) => setTimeout(r, 2));
    cur--;
  })));
  expect(max).toBe(4);
});

test('uniqueId suffixes clashes', () => {
  expect(uniqueId('Outdoor temp', [])).toBe('outdoor-temp');
  expect(uniqueId('Outdoor temp', ['outdoor-temp'])).toBe('outdoor-temp-2');
  expect(uniqueId('Outdoor temp', ['outdoor-temp', 'outdoor-temp-2'])).toBe('outdoor-temp-3');
  expect(uniqueId('x'.repeat(40), ['x'.repeat(32)])).toMatch(ID_RE);
});

test('pageSummary', () => {
  expect(pageSummary({ ...emptyPage('value'), duration_s: 10 })).toBe('Value, 10\u2009s');
  expect(pageSummary({ ...emptyPage('clock'), duration_s: 5 })).toBe('Clock, 5\u2009s');
});

import { samePage } from '../src/lib/forms';
test('samePage ignores null and key order', () => {
  const a = { ...emptyPage('text'), icon: null } as never;
  const { icon: _i, ...rest } = emptyPage('text') as never as Record<string, unknown>;
  expect(samePage(a, Object.fromEntries(Object.entries(rest).reverse()) as never)).toBe(true);
  expect(samePage(a, { ...(a as object), text: 'x' } as never)).toBe(false);
});
