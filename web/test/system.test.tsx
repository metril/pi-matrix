import { expect, test, vi } from 'vitest';
import { render } from 'preact-render-to-string';
import { System, connText, ptpText, sshText } from '../src/screens/System';
import { CHECK_ERROR, checkResult } from '../src/lib/system';
import { errorText } from '../src/lib/copy';
import { AppCtx, createStore } from '../src/lib/store';

const health = { hostname: 'unit', ok: true, setup_mode: false, unit_id: 'u1', version: '1.4.0' } as never;
vi.stubGlobal('fetch', () => new Promise(() => {}));

function html(cap = 50, update?: object) {
  const full = {
    panel: { on: true, brightness: 80, brightness_cap: cap, white_balance: [1, 0.9, 0.8], content: { type: 'off' } },
    update: update ?? { auto: true, app: { state: 'idle', installed: '1.4.0', latest: '1.4.0' }, os: { state: 'idle', installed: '0.2.0', latest: '0.2.0' } },
  } as never;
  const st = createStore();
  st.set({ health, full, conn: { kind: 'live' } as never });
  return render(<AppCtx.Provider value={st}><System /></AppCtx.Provider>);
}

test('static copy and update state', () => {
  const h = html();
  expect(h).toContain('Up to date');
  expect(h).toContain('Forget this browser');
  expect(h).toContain('Reboot unit');
  expect(h).toContain('Shut down unit');
});

test('network and ssh status text', () => {
  expect(connText({ interface: 'wifi', ssid: 'HomeNet', signal_pct: 72 })).toBe('Wi-Fi HomeNet, 72 %');
  expect(connText({ interface: 'ethernet' })).toBe('Ethernet');
  expect(connText({ interface: 'none' })).toBe('Not connected');
  expect(sshText({ enabled: false, keys: [] })).toBe('Off');
  expect(sshText({ enabled: true, keys: [{}, {}] as never })).toBe('On, 2 keys');
  expect(errorText('ssh-load', 503, 'unit')).toContain('SSH status');
  expect(errorText('ssh', 503, 'unit')).toContain('helper unavailable');
});

test('withGain keeps earlier channel edits', async () => {
  const { withGain } = await import('../src/lib/system');
  const a = withGain([1, 1, 1], 0, 80);
  expect(withGain(a, 2, 70)).toEqual([0.8, 1, 0.7]);
});

test('shut-down overlay replaces the shell and keeps the unit name', async () => {
  const { Shell } = await import('../src/components/Shell');
  const st = createStore();
  st.set({ health, power: 'pending' });
  const r = (route: never) => render(<AppCtx.Provider value={st}><Shell route={route}>x</Shell></AppCtx.Provider>);
  const route = { name: 'now' } as never;
  expect(r(route)).toContain('Shutting down');
  st.set({ power: 'off' });
  const h = r(route);
  expect(h).toContain('Unit is shut down.');
  expect(h).toContain("It's safe to unplug.");
  expect(h).not.toContain('Reconnecting');
});

test('app and OS update rows each get an install button', () => {
  const h = html(50, { auto: true, app: { state: 'idle', installed: '1.4.0', latest: '1.5.0' }, os: { state: 'idle', installed: '0.2.0', latest: '0.3.0' } });
  expect(h).toContain('Install App 1.5.0');
  expect(h).toContain('Install OS 0.3.0');
  const only = html(50, { auto: true, app: { state: 'unsupported', installed: '1.4.0' }, os: { state: 'idle', installed: '0.2.0', latest: '0.3.0' } });
  expect(only).not.toContain('Install App');
  expect(only).toContain('Install OS 0.3.0');
});

test('system keeps unit-level groups only', () => {
  const h = html();
  for (const t of ['Unit', 'Unit details', 'Updates', 'Network and time', 'Remote access (SSH)', 'Backup', 'This browser', 'Licences', 'Restart']) expect(h).toContain(t);
  for (const t of ['Gallery', 'Mosaic', 'Floor, day', 'Temperature unit', 'Photo contrast', 'Brightness cap', 'White balance']) expect(h).not.toContain(t);
  expect(h.match(/>Updates</g)?.length).toBe(1);
  expect(h).not.toContain('>Display<');
});

test('ptpText covers every state', () => {
  const p = (state: string, extra = {}) => ({ enabled: true, available: true, state, port_state: null, offset_ns: null, gm_identity: null, ...extra }) as never;
  expect(ptpText(p('no_master'))).toBe('No master, using NTP');
  expect(ptpText(p('unavailable', { available: false }))).toBe('Not available on this OS');
  expect(ptpText(p('wifi'))).toBe('Off on Wi-Fi');
  expect(ptpText(p('off', { enabled: false }))).toBe('Off');
  expect(ptpText(p('fallback'))).toBe('Lost the master, using NTP');
  expect(ptpText(p('ptp', { gm_identity: 'aa.bb', offset_ns: 23000 }))).toBe('Locked to aa.bb, offset 23 µs');
  expect(ptpText(p('ptp', { gm_identity: 'aa.bb', offset_ns: -40 }))).toBe('Locked to aa.bb, offset -40 ns');
});

test('updates group has a check button and summarises results', () => {
  expect(html()).toContain('Check for updates');
  const u = (a: string, o: string, extra = {}) => ({ auto: true, app: { state: 'idle', installed: '1.4.0', latest: a }, os: { state: 'idle', installed: '0.2.0', latest: o }, ...extra }) as never;
  expect(checkResult(u('1.4.0', '0.2.0'), '1.4.0')).toBe('Up to date');
  expect(checkResult(u('1.5.0', '0.2.0'), '1.4.0')).toBe('Update available');
  const ch = (o: object, ok?: boolean) => ({ auto: true, app: { state: 'idle', installed: '1.4.0', latest: '1.4.0', ...o }, os: { state: 'idle', installed: '0.2.0', latest: '0.2.0' }, last_check_ok: ok }) as never;
  expect(checkResult(ch({ error: CHECK_ERROR }, false), '1.4.0')).toBe("Couldn't check for updates");
  expect(checkResult(ch({ error: 'download failed' }, false), '1.4.0')).toBe("Couldn't check for updates");
  expect(checkResult(ch({ error: CHECK_ERROR }, true), '1.4.0')).toBe('Up to date');
  expect(checkResult(ch({ error: 'download failed' }), '1.4.0')).toBe('Up to date');
  expect(checkResult({ auto: true, app: { state: 'idle' }, os: { state: 'idle' } } as never, '1.4.0')).toBe("Couldn't check for updates");
});
