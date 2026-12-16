import { expect, it } from 'vitest';
import { TS, fmtAmps, fmtLoad, fmtMB, fmtPct, fmtTemp, fmtUptime, fmtVolts, stripPct, stripRaw } from '../src/lib/format';

it('formats', () => {
  expect(TS).toBe(' ');
  expect(fmtTemp(52.4)).toBe('52 °C');
  expect(fmtLoad(0.456)).toBe('0.46');
  expect(fmtVolts(5.1)).toBe('5.10 V');
  expect(fmtAmps(2.04)).toBe('2.0 A');
  expect(fmtPct(32)).toBe('32 %');
  expect(fmtMB(13002342)).toBe('12.4 MB');
  expect(fmtUptime(273600)).toBe('3 d 4 h');
  expect(fmtUptime(4 * 3600 + 12 * 60)).toBe('4 h 12 min');
  expect(fmtUptime(720)).toBe('12 min');
});
it('strip', () => {
  expect(stripPct(255)).toBe(100);
  expect(stripPct(1)).toBe(1);
  expect(stripPct(0)).toBe(1);
  expect(stripRaw(40)).toBe(102);
});
