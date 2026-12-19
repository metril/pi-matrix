import type { components } from '../schema.d.ts';

export type Telemetry = components['schemas']['TelemetrySettings'];

/** Field path (as named in the unit's 422), label. The unit checks the ranges. */
export const TFIELDS: [string, string][] = [
  ['stats.temp_c_delta', 'Temp step (°C)'],
  ['stats.load_delta', 'Load step'],
  ['stats.mem_pct_delta', 'Memory step (%)'],
  ['stats.disk_pct_delta', 'Disk step (%)'],
  ['stats.heartbeat_s', 'Heartbeat (s)'],
  ['fans.rpm_window_s', 'Fan RPM window (s)'],
];

/** Parse the form into a PUT body, or the first blank or non-numeric field. */
export function telemetryBody(vals: Record<string, string>): { body: Telemetry } | { field: string; message: string } {
  const body: Record<string, Record<string, number>> = { stats: {}, fans: {} };
  for (const [path] of TFIELDS) {
    const raw = (vals[path] ?? '').trim();
    const n = Number(raw);
    if (raw === '' || !Number.isFinite(n) || (path.endsWith('_s') && n % 1)) return { field: path, message: 'Enter a number.' };
    const [s, k] = path.split('.');
    body[s][k] = n;
  }
  return { body: body as unknown as Telemetry };
}

export const telemetryForm = (d: Telemetry): Record<string, string> =>
  Object.fromEntries(TFIELDS.map(([p]) => [p, String(p.split('.').reduce((o: never, k) => o[k], d as never))]));
