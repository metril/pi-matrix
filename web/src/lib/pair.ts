export type PairPhase = 'idle' | 'live' | 'already' | 'cooldown' | 'expired';

export const CODE_MS = 120_000;
export const COOLDOWN_MS = 60_000;

/** Whole seconds left of `total` ms started at `startedAt`. */
export const countdown = (startedAt: number, now: number, total = CODE_MS): number =>
  Math.max(0, Math.ceil((startedAt + total - now) / 1000));

export function browserName(ua: string): string {
  const browser = /Edg\//.test(ua) ? 'Edge' : /OPR\/|Opera/.test(ua) ? 'Opera' : /Firefox\/|FxiOS/.test(ua) ? 'Firefox' : /Chrome\/|CriOS/.test(ua) && !/Edg\//.test(ua) ? 'Chrome' : /Safari\//.test(ua) ? 'Safari' : '';
  const device = /iPhone/.test(ua) ? 'iPhone' : /iPad/.test(ua) ? 'iPad' : '';
  const os = /Android/.test(ua) ? 'Android' : /Windows/.test(ua) ? 'Windows' : /CrOS/.test(ua) ? 'ChromeOS' : /Mac OS X|Macintosh/.test(ua) ? 'macOS' : /Linux|X11/.test(ua) ? 'Linux' : '';
  const s = device ? `${device} ${browser}`.trim() : browser && os ? `${browser} on ${os}` : browser || os || 'This browser';
  return s.slice(0, 64);
}
