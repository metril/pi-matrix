import { expect, test } from 'vitest';
import { PRESETS, canLess, canMore, fmtLeft, fmtLen, hint, loadUsual, remaining, ringFraction, roundUsual, saveUsual, skewFromDate, stepMinutes } from '../src/lib/pause';

test('countdown formatting', () => {
  expect(fmtLeft(58 * 60 + 12)).toBe('58:12');
  expect(fmtLeft(59.2)).toBe('1:00');
  expect(fmtLeft(3600)).toBe('1:00:00');
  expect(fmtLeft(86400)).toBe('24:00:00');
  expect(fmtLeft(-5)).toBe('0:00');
});

test('remaining follows the unit clock', () => {
  expect(remaining(1000, 990_000, 0)).toBe(10);
  expect(remaining(1000, 990_000, 5_000)).toBe(5);
  expect(remaining(1000, 2_000_000, 0)).toBe(0);
  expect(skewFromDate('Thu, 01 Jan 1970 00:16:40 GMT', 990_000)).toBe(10_500);
  expect(skewFromDate(null, 0)).toBeNull();
  expect(skewFromDate('junk', 0)).toBeNull();
});

test('quarter-hour steps clamp', () => {
  expect(canLess(900)).toBe(false);
  expect(canLess(901)).toBe(true);
  expect(canMore(86400)).toBe(false);
  expect(canMore(86399)).toBe(true);
  expect(stepMinutes(3492, 1)).toBe(73);
  expect(stepMinutes(3492, -1)).toBe(43);
  expect(stepMinutes(86000, 1)).toBe(1440);
  expect(stepMinutes(1000, -1)).toBe(15);
  expect(roundUsual(73 * 60)).toBe(75);
  expect(roundUsual(60)).toBe(15);
  expect(roundUsual(90000)).toBe(1440);
});

test('ring fraction, labels and presets', () => {
  expect(ringFraction(30, 60)).toBe(0.5);
  expect(ringFraction(90, 60)).toBe(1);
  expect(ringFraction(10, 0)).toBe(0);
  expect(fmtLen(60)).toBe('1 h');
  expect(fmtLen(45)).toBe('45 min');
  expect(fmtLen(75)).toBe('1 h 15 min');
  expect(hint(0)).toBe('Pauses until you resume');
  expect(hint(30)).toBe('Pauses for 30 min');
  expect(PRESETS.map((p) => p[0])).toEqual([15, 30, 60, 120, 240, 480, 0]);
});

test('usual length falls back when storage is missing', () => {
  expect(loadUsual()).toBe(60);
  expect(() => saveUsual(30)).not.toThrow();
  const store: Record<string, string> = {};
  (globalThis as { localStorage?: unknown }).localStorage = { getItem: (k: string) => store[k] ?? null, setItem: (k: string, v: string) => { store[k] = v; } };
  expect(loadUsual()).toBe(60);
  saveUsual(0);
  expect(loadUsual()).toBe(0);
  saveUsual(120);
  expect(loadUsual()).toBe(120);
  delete (globalThis as { localStorage?: unknown }).localStorage;
});
