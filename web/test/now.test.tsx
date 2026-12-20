import { expect, test } from 'vitest';
import { render } from 'preact-render-to-string';
import { Now, canStep, pauseBody, pauseText } from '../src/screens/Now';
import { ContentSheet } from '../src/screens/ContentSheet';
import { AppCtx, createStore } from '../src/lib/store';
import { nameMaps } from '../src/lib/library';

const health = { hostname: 'unit', ok: true, setup_mode: false, unit_id: 'u1', version: '1.4.0' } as never;
const caps = { strip_effects: ['solid', 'rainbow', 'breathe'], fans: 2 } as never;

function full(o: Record<string, unknown> = {}, strip: Record<string, unknown> = {}, stats: Record<string, unknown> = {}, power: Record<string, unknown> = {}, panel: Record<string, unknown> = {}, queued = 0) {
  return {
    display: { source: 'page', page: 'p1', queued },
    fans: { fans: [{ fault: false, mode: { mode: 'auto' }, percent: 40, rpm: 1200 }, { fault: false, mode: { mode: 'auto' }, percent: 40, rpm: 1300 }] },
    library_revision: 1,
    panel: { brightness: 80, brightness_cap: 50, content: { type: 'blank' }, on: true, white_balance: [1, 1, 1], ...panel },
    power: { estimate: { panel_a: [1, 1], strip_a: 0.5 }, scale: 1, ...power },
    power_settings: { j1_budget_a: 7, pi_reserve_a: 1.5 },
    stats: { temp_c: 52, under_voltage_now: false, throttled_now: false, ...stats },
    strip: { brightness: 128, color: { r: 255, g: 255, b: 255 }, effect: 'solid', on: true, ...strip },
    update: { auto: true, app: { state: 'idle' }, os: { state: 'idle' } },
    ...o,
  } as never;
}

function html(f = full(), conn: unknown = { kind: 'live' }) {
  const st = createStore();
  st.set({ health, caps, full: f, conn: conn as never });
  return render(<AppCtx.Provider value={st}><Now /></AppCtx.Provider>);
}

test('offline disables every input and says waiting', () => {
  const h = html(full(), { kind: 'down' });
  const inputs = h.match(/<(?:input|select)[^>]*>/g)!;
  expect(inputs.length).toBeGreaterThan(5);
  for (const i of inputs) expect(i).toContain('disabled');
  expect(h).toContain('Waiting for unit');
});

test('queued messages link', () => {
  const h = html(full({}, {}, {}, {}, {}, 2));
  expect(h).toContain('2 messages waiting');
  expect(h).toContain('href="#/notify"');
  expect(html()).not.toContain('messages waiting');
});

test('power scale and cap helpers', () => {
  expect(html(full({}, {}, {}, { scale: 0.82 }))).toMatch(/Dimmed to 82\s% to stay within the power budget/);
  const h = html();
  expect(h).toMatch(/Limited to 50\s% of the panels(?:'|&#39;) maximum\./);
  expect(h).toContain('href="#/hardware"');
  expect(h).not.toContain('Dimmed to');
});

test('rainbow disables colour', () => {
  const h = html(full({}, { effect: 'rainbow' }));
  expect(h).toContain('Rainbow sets its own colours.');
  expect(html()).not.toContain('Rainbow sets its own colours.');
});

test('under-voltage warns; draw and health line', () => {
  const h = html(full({}, {}, { under_voltage_now: true }));
  expect(h).toContain('Under-voltage');
  expect(html()).not.toContain('Under-voltage');
  expect(html()).toMatch(/Estimated draw 4\.0\sA of 7\.0\sA/);
});

test('loading skeleton and error banner', () => {
  const st = createStore();
  st.set({ health, caps, full: null, conn: { kind: 'connecting' } });
  expect(render(<AppCtx.Provider value={st}><Now /></AppCtx.Provider>)).toContain('class="skel"');
  st.set({ conn: { kind: 'down' } as never });
  const h = render(<AppCtx.Provider value={st}><Now /></AppCtx.Provider>);
  expect(h).toContain("Can't load unit's state.");
});

test('content sheet segments and empty library', () => {
  const st = createStore();
  st.set({ health, caps, full: full(), conn: { kind: 'live' } });
  const h = render(<AppCtx.Provider value={st}><ContentSheet open onClose={() => {}} /></AppCtx.Provider>);
  for (const l of ['Playlist', 'Page', 'Text', 'Colour', 'Test pattern', 'Blank']) expect(h).toContain(`>${l}<`);
  expect(nameMaps()).toEqual({ pages: {}, playlists: {} });
});

const disp = (o: Record<string, unknown>) => full({ display: { source: 'playlist', playlist: 'pl', page: 'p1', page_index: 0, page_count: 3, queued: 0, ...o } });

test('pause controls: buttons and the three status texts', () => {
  const run = html(disp({}));
  expect(run).toContain('>Previous<');
  expect(run).toContain('>Pause<');
  expect(run).toContain('>Next<');
  expect(run).toContain('No limit');
  expect(run).not.toContain('Paused');
  const open = html(disp({ paused: true }));
  expect(open).toContain('>Resume<');
  expect(open).toContain('>Paused<');
  expect(open).not.toContain('Pause for');
  const timed = html(disp({ paused: true, paused_until: 1_800_000_060 }));
  expect(timed).toMatch(/Paused until \d{1,2}:\d{2}/);
  expect(pauseText({ source: 'page', queued: 0 })).toBe('');
});

test('previous and next hide when there is nothing to step', () => {
  const one = html(full());
  expect(one).toContain('>Pause<');
  expect(one).not.toContain('>Next<');
  expect(one).not.toContain('>Previous<');
  expect(canStep({ source: 'notification', queued: 0 })).toBe(true);
  expect(canStep({ source: 'playlist', playlist: 'lw-auto', queued: 0 })).toBe(true);
  expect(canStep({ source: 'override', page_count: 3, queued: 0 })).toBe(false);
});

test('no limit sends no minutes', () => {
  expect(pauseBody(true, 0)).toEqual({ on: true });
  expect(pauseBody(true, 30)).toEqual({ on: true, minutes: 30 });
  expect(pauseBody(false, 30)).toEqual({ on: false });
});
