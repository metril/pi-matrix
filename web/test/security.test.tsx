import { expect, test, vi } from 'vitest';
import { render } from 'preact-render-to-string';
import { Security } from '../src/screens/Security';
import { daysLeft, expiryText, namesText, pairedTokens, shortFingerprint, tlsTokens } from '../src/lib/tls';
import { AppCtx, createStore } from '../src/lib/store';

vi.stubGlobal('fetch', () => new Promise(() => {}));

const info = (over = {}) => ({ fingerprint_sha256: 'ab'.repeat(32), not_after: '2027-03-01T00:00:00Z', names: ['u.local', 'u', '10.0.0.5'], self_signed: true, issuer: 'CN=u.local', ...over });
const NOW = Date.parse('2027-02-20T00:00:00Z');

test('certificate summary text', () => {
  expect(namesText(info())).toBe('u.local, u, 10.0.0.5');
  expect(namesText(info({ names: ['a', 'b', 'c', 'd', 'e', 'f'] }))).toBe('a, b, c, d and 2 more');
  expect(daysLeft(info(), NOW)).toBe(9);
  expect(expiryText(info(), NOW)).toMatch(/^Expires .*, in 9 days$/);
  expect(expiryText(info({ not_after: '2027-06-01T00:00:00Z' }), NOW)).toMatch(/^Expires [^,]*$/);
  expect(expiryText(info({ not_after: '2027-02-01T00:00:00Z' }), NOW)).toMatch(/^Expired /);
  expect(shortFingerprint(info())).toBe(Array(8).fill('ab').join(':'));
});

test('tokens split by scope', () => {
  const l = [{ id: '1', scope: 'full' }, { id: '2', scope: 'tls' }] as never[];
  expect(tlsTokens(l).map((t: { id: string }) => t.id)).toEqual(['2']);
  expect(pairedTokens(l).map((t: { id: string }) => t.id)).toEqual(['1']);
});

test('security group renders its token form', () => {
  const st = createStore();
  const h = render(<AppCtx.Provider value={st}><Security unit="unit" /></AppCtx.Provider>);
  expect(h).toContain('Security');
  expect(h).toContain('Create token');
  expect(h).toContain('CertForge');
});
