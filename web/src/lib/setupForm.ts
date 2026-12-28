import type { components } from '../schema.d.ts';
import type { FieldError } from './forms';

export type SetupRequest = components['schemas']['SetupRequest'];
export type NetworkStatus = components['schemas']['NetworkStatus'];
export type SetupDraft = { useWifi: boolean; ssid: string; psk: string; country: string; timezone: string; hostname: string; code: string };

export const HOST_RE = /^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?$/;
export const hostInput = (s: string): string => s.toLowerCase();
const bytes = (s: string) => new TextEncoder().encode(s).length;

/** The sheet's Wi-Fi fields: on when Wi-Fi is connected or saved, even while Ethernet is in use. */
export function wifiDefaults(initial?: NetworkStatus): { useWifi: boolean; ssid: string } {
  if (!initial) return { useWifi: true, ssid: '' };
  const w = initial.connections?.find((c) => c.interface === 'wifi');
  const ssid = w?.ssid ?? w?.saved_ssid ?? initial.ssid ?? '';
  return { useWifi: !!ssid || !!w?.connected || initial.interface !== 'ethernet', ssid };
}

const sameSsid = (d: SetupDraft, initial?: NetworkStatus) => !!initial && !d.psk && d.ssid === wifiDefaults(initial).ssid;

export function validateSetup(d: SetupDraft, o: { embedded: boolean; initial?: NetworkStatus }): Record<string, string> {
  const e: Record<string, string> = {};
  if (d.useWifi) {
    const n = bytes(d.ssid);
    if (n < 1 || n > 32) e.ssid = 'Enter the Wi-Fi name (up to 32 bytes).';
    const keep = o.embedded && sameSsid(d, o.initial);
    if (!keep && (d.psk.length < 8 || d.psk.length > 63 || !/^[\x20-\x7e]+$/.test(d.psk))) e.psk = 'Use 8 to 63 letters, numbers or symbols (ASCII only).';
  }
  if (d.hostname && !HOST_RE.test(d.hostname)) e.hostname = 'Use lowercase letters, numbers and dashes; no dash at the start or end.';
  if (!o.embedded && !/^\d{6}$/.test(d.code)) e.code = 'Enter the 6 digits from the panels.';
  return e;
}

/** Only filled (and, with `initial`, changed) fields. */
export function toRequest(d: SetupDraft, initial?: NetworkStatus): SetupRequest {
  const r: SetupRequest = {};
  if (d.useWifi && d.ssid && !sameSsid(d, initial)) r.wifi = { ssid: d.ssid, psk: d.psk };
  if (d.country && d.country !== initial?.country) r.country = d.country;
  if (d.timezone && d.timezone !== initial?.timezone) r.timezone = d.timezone;
  if (d.hostname) r.hostname = d.hostname;
  if (d.code) r.code = d.code;
  return r;
}

export function fieldFor(e: FieldError): keyof SetupDraft | null {
  switch (e.field) {
    case 'wifi.ssid': return 'ssid';
    case 'wifi.psk': return 'psk';
    case 'country': case 'timezone': case 'hostname': case 'code': return e.field;
    default: return null;
  }
}
