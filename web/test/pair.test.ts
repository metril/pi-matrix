import { expect, test } from 'vitest';
import { browserName, countdown } from '../src/lib/pair';

test('browserName', () => {
  expect(browserName('Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Mobile/15E148 Safari/604.1')).toBe('iPhone Safari');
  expect(browserName('Mozilla/5.0 (X11; Linux x86_64; rv:120.0) Gecko/20100101 Firefox/120.0')).toBe('Firefox on Linux');
  expect(browserName('Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36')).toBe('Chrome on Windows');
  expect(browserName('x'.repeat(200)).length).toBeLessThanOrEqual(64);
});
test('countdown', () => {
  expect(countdown(0, 30_000)).toBe(90);
  expect(countdown(0, 130_000)).toBe(0);
});
