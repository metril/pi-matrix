import { expect, it } from 'vitest';
import { errorText, referrerText, rollbackText } from '../src/lib/copy';

it('spec strings', () => {
  expect(errorText('pair', 403, 'unit')).toBe("That code doesn't match, or it expired. Check the panels and try again.");
  expect(errorText('setup', 401, 'unit')).toBe("unit isn't in setup mode. Pair this browser to change settings.");
  expect(errorText('notify', 429, 'unit')).toBe('unit already has 16 messages waiting. Clear some, then send.');
  expect(errorText('generic', 'network', 'unit')).toBe("Can't reach unit. Check that you're on the same network.");
  expect(errorText('generic', 500, 'unit')).toBe("unit couldn't save that. Try again; if it keeps failing, restart unit.");
  expect(errorText('delete', 409, 'unit', { referrers: ['playlist Morning', 'the panels'] })).toBe(
    'Used by playlist Morning and the panels. Remove it there first.',
  );
});
it('no codes or Error', () => {
  const ctxs = ['pair-start', 'pair', 'setup', 'delete', 'notify', 'update', 'media', 'restore', 'generic'] as const;
  for (const c of ctxs)
    for (const s of [400, 401, 403, 404, 409, 413, 422, 429, 500, 503, 507, 'network'] as const) {
      const t = errorText(c, s, 'unit', { referrers: ['the panels'] });
      expect(t).not.toContain('Error');
      expect(t).not.toMatch(/\d{3}/);
      expect(t.length).toBeGreaterThan(5);
    }
});
it('section 5 strings', () => {
  expect(errorText('pair', 422, 'unit')).toBe('Enter the 6 digits from the panels.');
  expect(errorText('media', 413, 'unit')).toBe('Too large');
  expect(errorText('media', 422, 'unit')).toBe('Not an image unit can show (use PNG, GIF or JPEG)');
  expect(errorText('media', 507, 'unit')).toBe('Storage full. Delete something first.');
  expect(errorText('restore', 413, 'unit')).toBe('That file is too large to restore.');
  expect(errorText('restore', 422, 'unit')).toBe("That file isn't a pi-matrix backup. Nothing was changed.");
  expect(errorText('restore', 429, 'unit')).toBe('A backup or restore is already running.');
  expect(errorText('restore', 507, 'unit')).toBe("The backup doesn't fit unit's storage limits.");
  expect(rollbackText('unit', '1.5.0', '1.4.0')).toBe(
    "1.5.0 didn't start properly, so unit went back to 1.4.0. It won't retry this version automatically.",
  );
});
it('referrerText composes with errorText', () => {
  const refs = referrerText(['playlist:a', 'panel'], { a: 'Morning' });
  expect(refs).toEqual(['playlist Morning', 'the panels']);
  expect(errorText('delete', 409, 'unit', { referrers: refs })).toBe('Used by playlist Morning and the panels. Remove it there first.');
});
