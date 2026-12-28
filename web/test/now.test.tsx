import { expect, test } from 'vitest';
import { render } from 'preact-render-to-string';
import { Now, adjustBody, canStep, isLw, nowLabel, pauseBody, stepBody } from '../src/screens/Now';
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

test('transport: pause hint, paused pill and disabled steps', () => {
  const run = html(disp({}));
  expect(run).toContain('aria-label="Previous"');
  expect(run).toContain('aria-label="Pause"');
  expect(run).toContain('aria-label="Next"');
  expect(run).toContain('Pauses for 1 h');
  expect(run).not.toContain('Paused');
  const open = html(disp({ paused: true }));
  expect(open).toContain('aria-label="Resume"');
  expect(open).toContain('>Paused<');
  expect(open).toContain('No limit');
  expect(open).toContain('Pick a length from the menu');
  const until = Math.floor(Date.now() / 1000) + 3500;
  const timed = html(disp({ paused: true, paused_until: until }));
  expect(timed).toMatch(/5\d:\d{2} left/);
  expect(timed).toContain('class="pring"');
  expect(timed).not.toContain('class="ring"');
  expect(timed).toContain('15 minutes less');
  expect(timed).toContain('15 minutes more');
});

test('previous and next stay but are disabled when there is nothing to step', () => {
  const one = html(full());
  expect(one).toContain('aria-label="Next"');
  expect(one).toContain('aria-disabled="true"');
  expect(one).toContain('Not available: only one page is showing');
  expect(html(disp({}))).toContain('aria-label="Next" aria-disabled="false"');
  expect(canStep({ source: 'notification', queued: 0 })).toBe(true);
  expect(canStep({ source: 'playlist', playlist: 'lw-auto', queued: 0 })).toBe(true);
  expect(canStep({ source: 'override', page_count: 3, queued: 0 })).toBe(false);
});

test('no limit sends no minutes', () => {
  expect(pauseBody(true, 0)).toEqual({ on: true });
  expect(pauseBody(true, 30)).toEqual({ on: true, minutes: 30 });
  expect(pauseBody(false, 30)).toEqual({ on: false });
  expect(adjustBody(-15)).toEqual({ on: true, delta_minutes: -15 });
});

const names = { pages: { p1: 'Weather' }, playlists: { pl: 'Home' } };
const base: Record<string, unknown> = { queued: 0 };

test('content row is one labelled button with a chevron', () => {
  const h = html(disp({ item_remaining_ms: 6000, paused: true }));
  expect(h).toContain('aria-label="Choose what\'s shown. Now: pl, p1');
  expect(h).toContain('class="trw tr-c"');
  expect(h).not.toContain('>Change<');
  expect(h).toContain('Playlist</span><span>pl</span>');
  expect(h).toContain('1 of 3');
  expect(h).toContain('6\u2009s left');
});

test('two-line labels per state', () => {
  const l = (o: Record<string, unknown>, scene?: string, kind?: string, left: number | null = null) => nowLabel({ ...base, ...o } as never, names, scene, kind, left);
  expect(l({ source: 'playlist', playlist: 'pl', page: 'p1', page_index: 1, page_count: 5 }, undefined, undefined, 6)).toEqual({ name: 'Home', sub: 'Weather \u00b7 2 of 5 \u00b7 6\u2009s left' });
  expect(l({ source: 'playlist', playlist: 'lw-auto' }, 'weather')).toEqual({ name: 'Weather', sub: 'Auto mode' });
  expect(l({ source: 'playlist', playlist: 'lw-ride' })).toEqual({ name: 'Living Window', sub: 'Ride mode' });
  expect(l({ source: 'page', page: 'p1' })).toEqual({ name: 'Weather', sub: 'Single page' });
  expect(l({ source: 'content' }, undefined, 'text')).toEqual({ name: 'Custom content', sub: 'Text' });
});

test('step under Living Window lets the unit choose world or scene', () => {
  const lw = { source: 'playlist', playlist: 'lw-home', queued: 0 } as never;
  expect(isLw(lw)).toBe(true);
  expect(stepBody('next', lw)).toEqual({ direction: 'next', target: 'auto' });
  expect(stepBody('prev', { source: 'playlist', playlist: 'pl', queued: 0 } as never)).toEqual({ direction: 'prev' });
});

test('a showing world is named and the buttons say what they step', () => {
  const d = { source: 'playlist', playlist: 'lw-home', queued: 0 } as never;
  expect(nowLabel(d, { pages: {}, playlists: {} }, 'weather', undefined, null, 'Coast')).toEqual({ name: 'Weather', sub: 'Coast \u00b7 Home mode' });
  const lw = (scene: string) => html(full({ display: d, lw: { scene, world: 'coast' } }));
  for (const s of ['aria-label="Previous world"', 'aria-label="Next world"', 'title="Next world"', 'Skip scene']) expect(lw('weather')).toContain(s);
  const other = lw('calendar');
  expect(other).toContain('aria-label="Next"');
  expect(other).not.toContain('Next world');
  expect(other).toContain('Skip scene');
  expect(html(disp({}))).not.toContain('Skip scene');
});

test('living window chip', () => {
  const h = html(full({ display: { source: 'playlist', playlist: 'lw-night', queued: 0 }, lw: { scene: 'night' } }));
  expect(h).toContain('Living Window</span><span>Night</span>');
  expect(h).toContain('Night mode');
});

test('the now playing scene is named in words', () => {
  const d = { source: 'playlist', playlist: 'lw-auto', queued: 0 } as never;
  expect(nowLabel(d, { pages: {}, playlists: {} }, 'nowplaying', undefined, null).name).toBe('Now Playing');
});

test('motion has an intensity slider and sampling without smoothing', () => {
  const h = html(full({}, { effect: 'motion', motion_intensity: 75, sample_region: 'auto', sample_method: 'vivid', saturation: 1, smoothing_ms: 200 }));
  expect(h).toContain('Intensity');
  expect(h).toContain('Colour sampling');
  expect(h).not.toContain('Smoothing');
  expect(h).not.toContain('200 ms');
  expect(html(full({}, { effect: 'scene', sample_region: 'auto', sample_method: 'vivid', saturation: 1, smoothing_ms: 200 }))).not.toContain('Intensity');
});

test('skip scene says why it cannot move and stays through a message', () => {
  const d = { source: 'playlist', playlist: 'lw-home', queued: 0 };
  const skip = (o: Record<string, unknown>, panel = {}) => /<button[^>]*class="skip"[^>]*>/.exec(html(full(o, {}, {}, {}, panel)))?.[0];
  expect(skip({ display: d, lw: { scene: 'weather', loop_len: 3 } })).toContain('aria-disabled="false"');
  const lone = skip({ display: d, lw: { scene: 'weather', loop_len: 1 } });
  expect(lone).toContain('aria-disabled="true"');
  expect(lone).toContain('title="Only one scene is on"');
  const msg = { source: 'notification', queued: 0 };
  const held = skip({ display: msg, lw: { scene: 'weather', loop_len: 3 } }, { content: { type: 'playlist', id: 'lw-home' } });
  expect(held).toContain('aria-disabled="true"');
  expect(held).toContain('title="A message is showing"');
  expect(skip({ display: msg }, { content: { type: 'playlist', id: 'pl' } })).toBeUndefined();
});
