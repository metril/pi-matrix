import { expect, test, vi } from 'vitest';
import { render } from 'preact-render-to-string';
import { NetworkView, System, ptpText, sshText } from '../src/screens/System';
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

test('updates group says when it looks for updates', () => {
  const off = { auto: false, app: { state: 'idle', installed: '1.4.0' }, os: { state: 'idle', installed: '0.2.0' } };
  expect(html(50, off)).toContain('Only checks when you press Check for updates');
  expect(html(50, off)).toContain('Not checked yet');
  expect(html(50, off)).not.toContain('Up to date');
  expect(html(50, { ...off, auto: true })).toContain('Checks and installs around 03:00');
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

const eth = { interface: 'ethernet', connected: true, in_use: true, ipv4: '192.0.2.10' };
const wifi = { interface: 'wifi', connected: true, in_use: false, ipv4: '198.51.100.7', ssid: 'HomeNet', signal_pct: 72, saved_ssid: 'HomeNet' };
function net(o: object = {}, busy = false) {
  const n = { interface: 'ethernet', connections: [eth, wifi], primary: 'ethernet', can_choose: true, ...o } as never;
  return render(<AppCtx.Provider value={createStore()}><NetworkView n={n} unit="unit" host="wall" busy={busy} onChange={() => {}} /></AppCtx.Provider>);
}
const off = { connected: false, in_use: false, ipv4: null, ssid: null, signal_pct: null };

test('each connection has a status line and one is in use', () => {
  const h = net();
  for (const t of ['Ethernet', '192.0.2.10', 'Wi-Fi', '198.51.100.7', 'HomeNet, 72', 'Primary connection', 'wall.local']) expect(h).toContain(t);
  // The chip keeps its place on both rows; only one is visible.
  expect(h.match(/In use/g)?.length).toBe(2);
  expect(h.match(/class="chip acc off"/g)?.length).toBe(1);
  expect(h).not.toContain('Needs OS');
  expect(h).not.toContain('no internet');
});

test('a primary that is not connected says what is used instead', () => {
  const h = net({ primary: 'wifi', connections: [eth, { ...wifi, ...off }] });
  expect(h).toContain('Wi-Fi is not connected, so Ethernet is in use.');
  expect(h).toContain('Not connected');
});

test('ethernet alone explains how to add a fallback', () => {
  const alone = net({ connections: [eth, { ...wifi, ...off }] });
  expect(alone).toContain('No fallback: Wi-Fi is not connected.');
  expect(alone).not.toContain('takes over');
  expect(net({ connections: [eth, { ...wifi, ...off, saved_ssid: null }] })).toContain('add Wi-Fi as a fallback');
  expect(net()).not.toContain('add Wi-Fi as a fallback');
});

test('an older OS shows why the choice is locked', () => {
  const h = net({ can_choose: false });
  expect(h).toContain('Needs OS 0.7.6');
  expect(h.match(/<input[^>]*disabled/g)?.length).toBe(2);
});

test('another subnet is warned about, with the other address', () => {
  const warn = 'From another subnet, only the address in use is sure to work.';
  expect(net()).toContain(`${warn} Wi-Fi: 198.51.100.7.`);
  expect(net({ connections: [{ ...eth, in_use: false }, { ...wifi, in_use: true }] })).toContain(`${warn} Ethernet: 192.0.2.10.`);
  expect(net({ connections: [eth, { ...wifi, ...off }] })).toContain(`${warn} Wi-Fi: no address.`);
});

test('the OS reason is not given for a control locked while saving', () => {
  const h = net({}, true);
  expect(h.match(/<input[^>]*disabled/g)?.length).toBe(2);
  expect(h).not.toContain('Needs OS');
});

test('Show code stands out while no code is typed', () => {
  const b = /<button[^>]*>Show code<\/button>/.exec(html())?.[0] ?? '';
  expect(b).toContain('btn pri');
  expect(b).not.toContain('disabled');
});
