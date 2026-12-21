import type { components } from '../schema.d.ts';

export type TlsInfo = components['schemas']['TlsInfo'];
export type Tok = components['schemas']['TokenInfo'];

/** Names the certificate covers, comma separated; long lists are cut. */
export function namesText(i: TlsInfo, max = 4): string {
  const n = i.names;
  return n.length <= max ? n.join(', ') : `${n.slice(0, max).join(', ')} and ${n.length - max} more`;
}

/** Days until the certificate expires (negative once expired). */
export function daysLeft(i: TlsInfo, now = Date.now()): number {
  return Math.floor((Date.parse(i.not_after) - now) / 86400000);
}

/** One-line state shown under the certificate row. */
export function expiryText(i: TlsInfo, now = Date.now()): string {
  const d = daysLeft(i, now);
  const date = new Date(i.not_after).toLocaleDateString();
  if (d < 0) return `Expired ${date}`;
  if (d < 14) return `Expires ${date}, in ${d} ${d === 1 ? 'day' : 'days'}`;
  return `Expires ${date}`;
}

/** `ab:cd:...` for the first 8 bytes of the fingerprint. */
export function shortFingerprint(i: TlsInfo): string {
  return (i.fingerprint_sha256.match(/../g) ?? []).slice(0, 8).join(':');
}

export const tlsTokens = (l: Tok[]) => l.filter((t) => t.scope === 'tls');
export const pairedTokens = (l: Tok[]) => l.filter((t) => t.scope !== 'tls');
