import { expect, test } from 'vitest';
import { TFIELDS, telemetryBody, telemetryForm } from '../src/lib/telemetry';

const dflt = { stats: { temp_c_delta: 1, load_delta: 0.25, mem_pct_delta: 0.5, disk_pct_delta: 0.01, heartbeat_s: 300 }, fans: { rpm_window_s: 10 } };

test('form round-trips the settings body', () => {
  const f = telemetryForm(dflt);
  expect(Object.keys(f)).toEqual(TFIELDS.map(([p]) => p));
  expect(f['stats.load_delta']).toBe('0.25');
  expect(telemetryBody(f)).toEqual({ body: dflt });
});
test('blank, non-numeric and fractional seconds name the field', () => {
  const f = telemetryForm(dflt);
  expect(telemetryBody({ ...f, 'stats.load_delta': '' })).toEqual({ field: 'stats.load_delta', message: 'Enter a number.' });
  expect(telemetryBody({ ...f, 'stats.temp_c_delta': 'x' })).toMatchObject({ field: 'stats.temp_c_delta' });
  expect(telemetryBody({ ...f, 'fans.rpm_window_s': '10.5' })).toMatchObject({ field: 'fans.rpm_window_s' });
  expect(telemetryBody({ ...f, 'stats.disk_pct_delta': '0.001' })).toHaveProperty('body');
});
