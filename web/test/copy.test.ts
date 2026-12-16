import { expect, it } from 'vitest';
import { errorText, referrerText, rollbackText } from '../src/lib/copy';

it('spec strings', () => {
  expect(errorText('pair', 403, 'lyssa')).toBe("That code doesn't match, or it expired. Check the panels and try again.");
  expect(errorText('setup', 401, 'lyssa')).toBe("lyssa isn't in setup mode. Pair this browser to change settings.");
  expect(errorText('notify', 429, 'lyssa')).toBe('lyssa already has 16 messages waiting. Clear some, then send.');
  expect(errorText('generic', 'network', 'lyssa')).toBe("Can't reach lyssa. Check that you're on the same network.");
  expect(errorText('generic', 500, 'lyssa')).toBe("lyssa couldn't save that. Try again; if it keeps failing, restart lyssa.");
  expect(errorText('delete', 409, 'lyssa', { referrers: ['playlist Morning', 'the panels'] })).toBe(
    'Used by playlist Morning and the panels. Remove it there first.',
  );
});
it('no codes or Error', () => {
  const ctxs = ['pair-start', 'pair', 'setup', 'delete', 'notify', 'update', 'media', 'restore', 'generic'] as const;
  for (const c of ctxs)
    for (const s of [400, 401, 403, 404, 409, 413, 422, 429, 500, 503, 507, 'network'] as const) {
      const t = errorText(c, s, 'lyssa', { referrers: ['the panels'] });
      expect(t).not.toContain('Error');
      expect(t).not.toMatch(/\d{3}/);
      expect(t.length).toBeGreaterThan(5);
    }
});
it('section 5 strings', () => {
  expect(errorText('pair', 422, 'lyssa')).toBe('Enter the 6 digits from the panels.');
  expect(errorText('media', 413, 'lyssa')).toBe('Too large');
  expect(errorText('media', 422, 'lyssa')).toBe('Not an image lyssa can show (use PNG, GIF or JPEG)');
  expect(errorText('media', 507, 'lyssa')).toBe('Storage full. Delete something first.');
  expect(errorText('restore', 413, 'lyssa')).toBe('That file is over 96 MB.');
  expect(errorText('restore', 422, 'lyssa')).toBe("That file isn't a pi-matrix backup. Nothing was changed.");
  expect(errorText('restore', 429, 'lyssa')).toBe('A backup or restore is already running.');
  expect(errorText('restore', 507, 'lyssa')).toBe("The backup doesn't fit lyssa's storage limits.");
  expect(rollbackText('lyssa', '1.5.0', '1.4.0')).toBe(
    "1.5.0 didn't start properly, so lyssa went back to 1.4.0. It won't retry this version automatically.",
  );
});
it('referrerText composes with errorText', () => {
  const refs = referrerText(['playlist:a', 'panel'], { a: 'Morning' });
  expect(refs).toEqual(['playlist Morning', 'the panels']);
  expect(errorText('delete', 409, 'lyssa', { referrers: refs })).toBe('Used by playlist Morning and the panels. Remove it there first.');
});
