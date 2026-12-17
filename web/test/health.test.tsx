import { expect, test } from 'vitest';
import { render } from 'preact-render-to-string';
import { Health } from '../src/screens/Health';
import { AppCtx, createStore } from '../src/lib/store';

const health = { hostname: 'unit', ok: true, setup_mode: false, unit_id: 'u1', version: '1.4.0' } as never;

function html(stats: Record<string, unknown> = {}, fans: unknown = null) {
  const f = {
    display: { source: 'page', queued: 0 }, fans, library_revision: 1, panel: {},
    power: { estimate: { panel_a: [2.1, 1], strip_a: 0.6 }, scale: 1 },
    power_settings: { j1_budget_a: 7, lead_budget_a: 3.8, pi_reserve_a: 1.5, panel_curve: [{ brightness_pct: 0, amps: 0.75 }, { brightness_pct: 100, amps: 3.75 }], strip_ma_per_led: 60, limiter_enabled: true, panel_reinit: true },
    stats: { temp_c: 52, clock_mhz: 1500, load_1m: 0.5, mem_used_pct: 30, disk_used_pct: 40, uptime_s: 100, throttled: 0, under_voltage_now: false, throttled_now: false, undervoltage: null, ...stats },
    strip: {}, update: { auto: true, app: { state: 'idle' }, os: { state: 'idle' } },
  } as never;
  const st = createStore();
  st.set({ health, full: f, conn: { kind: 'live' } as never });
  return render(<AppCtx.Provider value={st}><Health /></AppCtx.Provider>);
}

test('under-voltage shows danger block', () => {
  const h = html({ under_voltage_now: true });
  expect(h).toContain('Under-voltage now. The supply is too weak; panels may flicker and the Pi slows down.');
  expect(h).toContain('class="alert"');
});
test('fans null copy', () => {
  expect(html()).toContain("Fan controller isn't running. Fans run at full speed until it restarts.");
});
test('throttled 0 and null copy', () => {
  expect(html()).toContain('No power or heat problems since boot.');
  expect(html({ throttled: null })).toContain('Not available on this hardware.');
});
test('fan fault alert and history rows', () => {
  const fans = { fans: [{ fault: false, mode: { mode: 'auto' }, percent: 40, rpm: 1200 }, { fault: true, mode: { mode: 'auto' }, percent: 40, rpm: 0 }] };
  const h = html({ throttled: 1 << 16 }, fans);
  expect(h).toContain("Fan 2 isn't spinning. Check its cable.");
  expect(h).toContain('Under-voltage happened');
});
test('brightness limit tile', () => {
  const h = html();
  expect(h).toContain('Brightness limit');
  expect(h).not.toContain('Dimmed by power limit');
});
test('supply dip line', () => {
  expect(html()).not.toContain('Supply dips');
  expect(html({ undervoltage: { active: false, count: 3 } })).toContain('Supply dips since start: 3.');
  expect(html({ undervoltage: { active: true, count: 3 } })).toContain('Supply dip in progress.');
});

test('limiter on shows confirm trigger and curve editor', () => {
  const h = html();
  expect(h).toContain('Turn power limiter off');
  expect(h).toContain('Reset to measured defaults');
  expect(h).not.toContain('Power limiter off.');
});
