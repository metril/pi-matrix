import { expect, it } from 'vitest';
import { errorText, referrerText } from '../src/lib/copy';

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
      const t = errorText(c, s, 'lyssa', { referrers: ['the panels'], version: '1.5.0' });
      expect(t).not.toContain('Error');
      expect(t).not.toMatch(/\d{3}/);
      expect(t.length).toBeGreaterThan(5);
    }
});
it('referrerText', () => {
  expect(referrerText(['panel', 'playlist:a'], { a: 'Morning' })).toEqual('the panels, playlist Morning');
});
