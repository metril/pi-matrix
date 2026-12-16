import { describe, expect, it } from 'vitest';
import { UNIT_HUES, faviconHref, unitHue, unitName } from '../src/lib/unit';

function hslHue(hex: string): number {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
  const mx = Math.max(r, g, b), mn = Math.min(r, g, b), d = mx - mn;
  if (!d) return 0;
  const h = mx === r ? ((g - b) / d) % 6 : mx === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return (h * 60 + 360) % 360;
}

describe('unit identity', () => {
  it('hues stay >25deg from the accent', () => {
    expect(UNIT_HUES).toHaveLength(5);
    const a = hslHue('#FFB547');
    for (const h of UNIT_HUES) {
      const d = Math.abs(hslHue(h) - a);
      expect(Math.min(d, 360 - d)).toBeGreaterThan(25);
    }
  });
  it('unitHue is stable and in palette', () => {
    const h = unitHue('10000000a1b2c3d4');
    expect(unitHue('10000000a1b2c3d4')).toBe(h);
    expect(UNIT_HUES).toContain(h);
  });
  it('unitName', () => {
    expect(unitName({ hostname: 'lyssa' }, '192.168.1.5:8080')).toBe('lyssa');
    expect(unitName(null, 'lyssa.local')).toBe('lyssa');
    expect(unitName(null, 'lyssa.local:8080')).toBe('lyssa');
    expect(unitName(null, '192.168.1.5')).toBe('pi-matrix');
    expect(unitName({ hostname: '' }, '[fe80::1]')).toBe('pi-matrix');
    expect(unitName(null, 'localhost:5173')).toBe('pi-matrix');
  });
  it('faviconHref', () => {
    const u = faviconHref('#7CC4FF', 'live');
    expect(u.startsWith('data:image/svg+xml,')).toBe(true);
    expect(u).toContain(encodeURIComponent('#7CC4FF'));
    expect(faviconHref('#7CC4FF', 'down')).toContain(encodeURIComponent('#FF7B72'));
    expect(faviconHref('#7CC4FF', 'busy')).toContain(encodeURIComponent('#FF7B72'));
    expect(faviconHref('#7CC4FF', 'connecting')).toContain(encodeURIComponent('#F2D04B'));
    expect(faviconHref('#7CC4FF', 'reconnecting')).toContain(encodeURIComponent('#F2D04B'));
  });
});
