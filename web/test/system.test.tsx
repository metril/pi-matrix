import { expect, test, vi } from 'vitest';
import { render } from 'preact-render-to-string';
import { System, connText, sshText } from '../src/screens/System';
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

test('cap above 50 shows warning', () => {
  expect(html(70)).toContain('Above 50');
  expect(html(50)).not.toContain('Above 50');
});
test('static copy and update state', () => {
  const h = html();
  expect(h).toContain('Maximum panel brightness.');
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
  for (const t of ['Panel', 'Updates', 'Network', 'Remote access (SSH)', 'Backup', 'This browser', 'Licences']) expect(h).toContain(t);
  for (const t of ['Gallery', 'Mosaic', 'Floor, day', 'Temperature unit', 'Photo contrast']) expect(h).not.toContain(t);
  expect(h.match(/>Updates</g)?.length).toBe(1);
  expect(h).not.toContain('>Display<');
});
