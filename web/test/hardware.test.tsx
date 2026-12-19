import { expect, test, vi } from 'vitest';
import { render } from 'preact-render-to-string';
import { Hardware, resetCurve } from '../src/screens/Hardware';
import { AppCtx, createStore } from '../src/lib/store';

const health = { hostname: 'unit', ok: true, setup_mode: false, unit_id: 'u1', version: '1.4.0' } as never;

function html(stats: Record<string, unknown> = {}, fans: unknown = null, cap = 50) {
  const f = {
    display: { source: 'page', queued: 0 }, fans, library_revision: 1, panel: { on: true, brightness: 80, brightness_cap: cap, white_balance: [1, 0.9, 0.8] },
    power: { estimate: { panel_a: [2.1, 1], strip_a: 0.6 }, scale: 1 },
    power_settings: { j1_budget_a: 7, lead_budget_a: 3.8, pi_reserve_a: 1.5, panel_curve: [{ brightness_pct: 0, amps: 0.75 }, { brightness_pct: 100, amps: 3.75 }], strip_ma_per_led: 60, limiter_enabled: true, panel_reinit: true },
    stats: { temp_c: 52, clock_mhz: 1500, load_1m: 0.5, mem_used_pct: 30, disk_used_pct: 40, uptime_s: 100, throttled: 0, under_voltage_now: false, throttled_now: false, undervoltage: null, ...stats },
    strip: {}, update: { auto: true, app: { state: 'idle' }, os: { state: 'idle' } },
  } as never;
  const st = createStore();
  st.set({ health, full: f, conn: { kind: 'live' } as never });
  return render(<AppCtx.Provider value={st}><Hardware /></AppCtx.Provider>);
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
  expect(h).toContain('Power dimming');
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

test('hardware owns panel calibration and auto-recovery, in order', () => {
  const h = html();
  const at = ['>Panels<', 'Brightness cap', 'Panel auto-recovery', 'White balance', '>Fans<', '>Power<', 'Power budget (advanced)', 'Reporting (advanced)', '>Since boot<'].map((t) => { expect(h).toContain(t); return h.indexOf(t); });
  expect(at).toEqual([...at].sort((a, b) => a - b));
  expect(h).not.toContain('Panel re-setup');
  expect(h.indexOf('Core voltage')).toBeGreaterThan(h.indexOf('Uptime'));
});

test('cap above 50 shows warning', () => {
  expect(html({}, null, 70)).toContain('Above 50');
  expect(html({}, null, 50)).not.toContain('Above 50');
});

test('reporting section lists the six fields and a save button', () => {
  const h = html();
  for (const l of ['Temp step', 'Load step', 'Memory step', 'Disk step', 'Heartbeat (s)', 'Fan RPM window (s)', 'Save reporting']) expect(h).toContain(l);
});

test('curve reset needs confirmation and clears rows only after the unit saved it', async () => {
  const go = async (ask: boolean, saved: boolean) => {
    vi.stubGlobal('confirm', () => ask);
    const c = { sent: 0, cleared: 0 };
    await resetCurve(async () => { c.sent++; return saved; }, () => c.cleared++);
    return c;
  };
  expect(await go(false, true)).toEqual({ sent: 0, cleared: 0 });
  expect(await go(true, true)).toEqual({ sent: 1, cleared: 1 });
  expect(await go(true, false)).toEqual({ sent: 1, cleared: 0 });
  vi.unstubAllGlobals();
});
