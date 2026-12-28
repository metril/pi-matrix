import { h } from 'preact';
import { render } from 'preact-render-to-string';
import { Setup } from '../src/screens/Setup';
import { expect, test } from 'vitest';
import { HOST_RE, fieldFor, hostInput, toRequest, validateSetup, wifiDefaults, type SetupDraft } from '../src/lib/setupForm';
import { COUNTRY_CODES, countryOptions, defaultCountry } from '../src/lib/country';

const d: SetupDraft = { useWifi: true, ssid: 'Home', psk: 'secret123', country: '', timezone: '', hostname: '', code: '123456' };
const v = (o: Partial<SetupDraft>, embedded = false) => validateSetup({ ...d, ...o }, { embedded });

test('psk_length', () => {
  expect(v({ psk: '1234567' }).psk).toBeTruthy();
  expect(v({ psk: 'x'.repeat(64) }).psk).toBeTruthy();
  expect(v({ psk: '' }).psk).toBeTruthy();
  expect(v({ psk: 'pässword1' }).psk).toBeTruthy();
  expect(validateSetup({ ...d, psk: '' }, { embedded: true, initial: { interface: 'wifi', ssid: 'Home' } as never }).psk).toBeUndefined();
  expect(validateSetup({ ...d, ssid: 'New', psk: '' }, { embedded: true, initial: { interface: 'wifi', ssid: 'Home' } as never }).psk).toBeTruthy();
  expect(v({ psk: '12345678' }).psk).toBeUndefined();
});
test('ssid_bytes_and_code', () => {
  expect(v({ ssid: '' }).ssid).toBeTruthy();
  expect(v({ ssid: 'é'.repeat(17) }).ssid).toBeTruthy();
  expect(v({ useWifi: false, ssid: '' })).toEqual({});
  expect(v({ code: '12345' }).code).toBeTruthy();
  expect(v({ code: '' }, true)).toEqual({});
});
test('hostname', () => {
  expect(hostInput('Unit')).toBe('unit');
  expect(v({ hostname: hostInput('Unit') }).hostname).toBeUndefined();
  expect(v({ hostname: '-x' }).hostname).toBeTruthy();
  expect(HOST_RE.test('a')).toBe(true);
});
test('toRequest', () => {
  expect(toRequest({ ...d, useWifi: false }).wifi).toBeUndefined();
  const r = toRequest(d);
  expect('hostname' in r).toBe(false);
  expect('country' in r).toBe(false);
  expect(r.wifi).toEqual({ ssid: 'Home', psk: 'secret123' });
  expect(r.code).toBe('123456');
  expect(toRequest({ ...d, hostname: 'x', country: 'DE' }, { interface: 'wifi', country: 'DE' } as never)).toMatchObject({ hostname: 'x' });
  expect('country' in toRequest({ ...d, country: 'DE' }, { interface: 'wifi', country: 'DE' } as never)).toBe(false);
});
test('fieldFor', () => {
  expect(fieldFor({ field: 'wifi.ssid', message: '' })).toBe('ssid');
  expect(fieldFor({ field: 'wifi.psk', message: '' })).toBe('psk');
  expect(fieldFor({ field: 'code', message: '' })).toBe('code');
  expect(fieldFor({ field: 'nope', message: '' })).toBeNull();
});
test('country', () => {
  expect(defaultCountry('de-DE')).toBe('DE');
  expect(defaultCountry('en')).toBe('');
  expect(defaultCountry('xx-ZZ')).toBe('');
  expect(COUNTRY_CODES.split(' ')).toContain('US');
  expect(countryOptions('en').find(([c]) => c === 'DE')?.[1]).toBe('Germany');
});

test('render_modes', () => {
  const a = render(h(Setup as any, {}));
  expect(a).toContain('Save and connect');
  expect(a).toContain('Code on the panels');
  expect(a).not.toContain('style="');
  const e = render(h(Setup as any, { embedded: true }));
  expect(e).toContain('Network and location');
  expect(e).not.toContain('Code on the panels');
});
test('embedded_only_touched_fields', () => {
  const init = { interface: 'wifi', ssid: 'Home', country: 'DE', timezone: 'Europe/Berlin' } as never;
  const dd = { ...d, psk: '', country: 'DE', timezone: 'Asia/Tokyo', code: '' };
  expect(toRequest(dd, init)).toEqual({ timezone: 'Asia/Tokyo' });
});

test('the sheet keeps a saved Wi-Fi on while Ethernet is in use', () => {
  const c = (o: object) => ({ interface: 'ethernet', connections: [{ interface: 'ethernet', connected: true }, { interface: 'wifi', ...o }] }) as never;
  expect(wifiDefaults(c({ connected: true, ssid: 'Home' }))).toEqual({ useWifi: true, ssid: 'Home' });
  expect(wifiDefaults(c({ connected: false, saved_ssid: 'Home' }))).toEqual({ useWifi: true, ssid: 'Home' });
  expect(wifiDefaults(c({ connected: false }))).toEqual({ useWifi: false, ssid: '' });
  expect(wifiDefaults(undefined)).toEqual({ useWifi: true, ssid: '' });
  const init = c({ connected: true, ssid: 'Home' });
  expect(toRequest({ ...d, psk: '', code: '' }, init)).toEqual({});
  expect(validateSetup({ ...d, psk: '' }, { embedded: true, initial: init }).psk).toBeUndefined();
});
