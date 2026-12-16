export const UNIT_HUES = ['#7CC4FF', '#FF8FB1', '#8BE28B', '#C9A2FF', '#5ED6D0'] as const;
import type { ConnStatus } from './ws';

type Kind = ConnStatus['kind'];

export function fnv1a(s: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i);
    h = Math.imul(h, 0x01000193);
  }
  return h >>> 0;
}

export const unitHue = (id: string): string => UNIT_HUES[fnv1a(id) % UNIT_HUES.length];

export function unitName(h: { hostname?: string | null } | null, host: string): string {
  if (h?.hostname) return h.hostname;
  if (host.startsWith('[')) return 'pi-matrix';
  const bare = host.replace(/:\d+$/, '');
  if (!bare || bare === 'localhost' || /^\d+(\.\d+){3}$/.test(bare) || bare.includes(':')) return 'pi-matrix';
  return bare.replace(/\.local$/i, '') || 'pi-matrix';
}

const DOT: Record<Kind, string | null> = { live: null, connecting: '#F2D04B', reconnecting: '#F2D04B', down: '#FF7B72', busy: '#FF7B72' };

export function faviconHref(hue: string, status: Kind): string {
  const c = DOT[status] ?? hue;
  const dots = [[2, 2], [10, 2], [2, 10], [10, 10]]
    .map(([x, y]) => `<rect x='${x}' y='${y}' width='4' height='4' rx='2' fill='${c}'/>`)
    .join('');
  const svg = `<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'>${dots}</svg>`;
  return 'data:image/svg+xml,' + encodeURIComponent(svg);
}

export function applyIdentity(name: string, hue: string, status: Kind): void {
  document.title = `${name} - pi-matrix`;
  const link = document.getElementById('favicon');
  if (link) link.setAttribute('href', faviconHref(hue, status));
  document.documentElement.style.setProperty('--hue', hue);
}
