import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { render } from 'preact-render-to-string';
import { LivingWindow } from '../src/screens/LivingWindow';
import { Worlds } from '../src/screens/lw/Worlds';
import { Light } from '../src/screens/lw/Light';
import { Photos } from '../src/screens/lw/Photos';
import { Display } from '../src/screens/lw/Display';
import { Ride } from '../src/screens/lw/Ride';
import { Tools } from '../src/screens/lw/Tools';
import { Status, lightText, mosaicText } from '../src/screens/lw/Status';
import { watchLw } from '../src/lib/lw';
import { client } from '../src/lib/api';
import { AppCtx, createStore } from '../src/lib/store';
import type { ComponentChildren } from 'preact';

vi.stubGlobal('fetch', () => new Promise(() => {}));

const base = {
  enabled: true,
  temp_unit: 'auto',
  rotation: { mode: 'fixed', fixed_world: 'skyline', pool: [], seasons: {} },
  floor: { day: 0.5, night: 0.2, chroma_boost: 1.6, spread: 0 },
  mosaic: { base_url: '', group_id: '', endpoint_id: 'pi-matrix', has_api_key: false },
  images: { allowed_hosts: [] },
  gallery_order: [{ kind: 'mosaic', enabled: true }],
  gallery: { palette: 'fixed', portrait: 'crop_fit', portrait_crop_aspect: '1:1', landscape: 'crop', landscape_threshold: 1.2, focus: 'auto', bar_fill: 'blur', bar_darken: 30, motion: 'off', motion_speed: 1, min_hold_s: 0, auto_levels: true, shadow_gamma: 0.8, floor_day: 0.1, floor_night: 0.05, dither: 'bayer', dither_strength: 0.5 },
};
const mk = (o: Record<string, unknown> = {}, g: Record<string, unknown> = {}, fl: Record<string, unknown> = {}) =>
  ({ ...base, ...o, gallery: { ...base.gallery, ...g }, floor: { ...base.floor, ...fl } }) as never;
const r = (c: ComponentChildren) => render(<AppCtx.Provider value={createStore()}>{c}</AppCtx.Provider>);
const p = (lw = mk()) => ({ lw, setLw: () => {}, unit: 'unit' });
const has = (h: string, xs: string[]) => xs.forEach((x) => expect(h).toContain(x));
const hasNot = (h: string, xs: string[]) => xs.forEach((x) => expect(h).not.toContain(x));

test('each setting renders in its section', () => {
  has(r(<Worlds {...p()} worlds={[]} />), ['>Worlds<', 'World rotation']);
  has(r(<Light {...p()} />), ['>Night mode<', 'Night time']);
  hasNot(r(<Light {...p()} />), ['Dark-scene lift']);
  has(r(<Display {...p()} />), ['Display options', 'Temperature unit', 'Dark-scene lift (advanced)', 'Dark-scene lift, day', 'Dark-scene lift, night', 'Colour boost', 'Layer separation', 'Reset section']);
  const h = r(<Photos {...p()} />);
  has(h, ['>Photos<', 'Edit connection', 'lwprev', '>Adjust<', '>Framing<', '>Motion<', '>Advanced<', 'Photo brightness', 'Photo contrast', 'Photo saturation', 'Photo warmth', 'Photo tint', 'Photo sharpening', 'Photo highlight roll-off', 'Photo auto contrast', 'Auto contrast strength', 'Portrait photos', 'Portrait crop shape', 'Landscape photos', 'Crop focus', 'Photo motion', 'Minimum hold (seconds)', 'Photo style', 'Photo palette', 'Photo dither', 'Photo downscale', 'Photo shadow lift', 'Photo black level, day', 'Photo black level, night', 'Landscape threshold', 'Reset all photo settings']);
  hasNot(h, ['Gallery', 'Floor', 'Photo floor']);
  expect(h.match(/Reset section/g)?.length).toBe(3);
});

test('dependent fields are removed from the DOM', () => {
  hasNot(r(<Light {...p()} />), ['Night below', 'Day above']);
  has(r(<Light {...p(mk({}, {}, { adaptive: true }))} />), ['Night below (lx)', 'Day above (lx)']);
  const off = r(<Photos {...p(mk({}, { portrait: 'skip', landscape: 'crop', auto_levels: false, motion: 'off', palette: 'fixed', dither: 'none' }))} />);
  hasNot(off, ['Portrait crop shape', 'Bar fill', 'Bar darkening', 'Auto contrast strength', 'Motion speed', 'Palette colours', 'Dither strength']);
  const fa = r(<Photos {...p(mk({}, { style: 'faithful' }))} />);
  has(fa, ['Photo tone curve', 'Panel black level', 'Diffuser reflectance', 'Peak brightness']);
  hasNot(fa, ['Photo palette', 'Photo dither', 'Photo downscale']);
  hasNot(off, ['Photo tone curve', 'Peak brightness']);
  const on = r(<Photos {...p(mk({}, { portrait: 'crop_fit', motion: 'ken_burns', palette: 'adaptive', dither: 'bayer' }))} />);
  has(on, ['Portrait crop shape', 'Bar fill', 'Bar darkening', 'Auto contrast strength', 'Motion speed', 'Palette colours', 'Dither strength']);
});

test('status text', () => {
  expect(mosaicText(null)).toBe('No data yet');
  expect(mosaicText({ connected: true, state: 'connected' })).toBe('Connected');
  expect(mosaicText({ connected: false, state: 'auth_failed' })).toBe('Auth failed');
  const s = { ambient: { lux: 240 } } as never;
  expect(lightText(s, { adaptive: true, lux_low: 3, lux_high: 25 } as never)).toBe('Day, 240 lx');
  expect(lightText({ ambient: { lux: 1.2 } } as never, { adaptive: true, lux_low: 3, lux_high: 25 } as never)).toBe('Night, 1 lx');
  expect(lightText(s, { adaptive: false } as never)).toBe('By the clock');
});

test('status card renders for on and off', () => {
  has(r(<Status lw={mk()} worlds={[]} />), ['>Status<', 'role="status"', '>Scene<', 'Starting']);
  has(r(<Status lw={mk({ enabled: false })} worlds={[]} />), ['>Off<']);
});

test('screen is gated on api_version', () => {
  const st = createStore();
  st.set({ health: { hostname: 'unit' } as never, caps: { api_version: 1 } as never });
  const h = render(<AppCtx.Provider value={st}><LivingWindow /></AppCtx.Provider>);
  expect(h).toContain('needs a newer version');
});

// shared /lw/state poll lifecycle
const doc = { hidden: false, addEventListener: vi.fn(), removeEventListener: vi.fn() };
let calls = 0;
beforeEach(() => {
  vi.useFakeTimers();
  calls = 0;
  doc.hidden = false;
  vi.stubGlobal('document', doc);
  vi.spyOn(client, 'GET').mockImplementation((async () => { calls++; return { data: { rev: 1 } }; }) as never);
});
afterEach(() => { vi.useRealTimers(); vi.restoreAllMocks(); });

test('lw state polls every 5 s, shared, paused while hidden, stopped on unmount', async () => {
  const a = watchLw(() => {});
  const b = watchLw(() => {});
  await vi.advanceTimersByTimeAsync(0);
  expect(calls).toBe(1);
  await vi.advanceTimersByTimeAsync(5000);
  expect(calls).toBe(2);
  doc.hidden = true;
  await vi.advanceTimersByTimeAsync(10000);
  expect(calls).toBe(2);
  doc.hidden = false;
  a();
  await vi.advanceTimersByTimeAsync(5000);
  expect(calls).toBe(3);
  b();
  await vi.advanceTimersByTimeAsync(20000);
  expect(calls).toBe(3);
  expect(doc.removeEventListener).toHaveBeenCalled();
});

test('look presets, night window, clock and tools render', () => {
  const looks = [{ id: 'natural', name: 'Natural' }, { id: 'vivid', name: 'Vivid' }, { id: 'pixel_art', name: 'Pixel art' }, { id: 'custom', name: 'Custom' }] as never;
  const h = r(<Photos {...p(mk({}, { look: 'vivid' }))} looks={looks} />);
  has(h, ['Natural', 'Vivid', 'Pixel art', 'Custom']);
  expect(h).toMatch(/selected value="vivid"/);
  hasNot(r(<Photos {...p()} />), ['>Natural<']);
  const l = mk({ night: { start: '22:00', end: '06:30', brightness_pct: 20 } });
  has(r(<Light {...p(l)} />), ['Night starts', 'Night ends', 'value="22:00"', 'Night brightness']);
  hasNot(r(<Light {...p(mk({ night: { start: '22:00', end: '06:30', brightness_pct: 20 } }, {}, { adaptive: true }))} />), ['Night starts']);
  const on = r(<Light {...p(l)} />);
  has(on, ['Night mode']);
  expect(on.match(/type="time"[^>]*disabled|disabled[^>]*type="time"/g)).toBeNull();
  const off = r(<Light {...p(mk({ night: { enabled: false, start: '22:00', end: '06:30', brightness_pct: 20 } }))} />);
  expect(off.match(/<input[^>]*type="time"[^>]*>/g)?.every((x) => x.includes('disabled'))).toBe(true);
  expect(off.match(/<input[^>]*type="range"[^>]*>/g)?.some((x) => x.includes('disabled'))).toBe(true);
  has(r(<Display {...p(mk({ clock: { h12: false, lead0: true, seconds: false, colon: 'blink' }, dryer_typical_min: 45 }))} />), ['12-hour clock', 'Leading zero', 'Show seconds', 'Clock colon', 'Typical dryer run', 'value="45"']);
  has(r(<Ride {...p(mk({ ride: { ftp_w: 250 } }))} />), ['>Ride<', 'FTP (watts)', 'value="250"']);
  has(r(<Ride {...p()} />), ['value="200"']);
  has(r(<Tools cards={[{ id: 'seam', title: 'Panel seam' }]} />), ['>Tools<', 'Panel seam', 'Show test card']);
});

test('home loop rows, world picker and fold rows render', async () => {
  const { HomeLoop } = await import('../src/screens/lw/HomeLoop');
  const hl = ['weather', 'almanac', 'calendar', 'energy', 'gallery', 'now_playing', 'printer', 'vacuum', 'air'].map((scene) => ({ scene, enabled: true, duration_s: 10 }));
  const h = r(<HomeLoop {...p(mk({ home_loop: hl }))} />);
  has(h, ['>Home loop<', 'Reorder Weather', 'Reorder Now Playing', 'While music plays', 'when active', 'Weather duration', 'Ride, laundry and night take over automatically. Regular loop: 50 s.']);
  expect(h.match(/when active/g)?.length).toBe(4);
  const w = r(<Worlds {...p(mk({ rotation: { mode: 'random_loop', fixed_world: 'a', pool: ['a'], seasons: {} } }))} worlds={[{ id: 'a', name: 'Alpha' }, { id: 'b', name: 'Beta' }] as never} />);
  has(w, ['1</b> of 2 selected', 'Select all', 'None', 'aria-label="Search worlds"', 'aria-expanded="false"', 'Save', 'Reset to defaults', 'resets all settings']);
  hasNot(w, ['type="checkbox"', 'wthumb']);
  hasNot(w, ['>default<']);
});

test('photo order lists rows with grip, switch and remove, before the photo settings', () => {
  const rows = [{ kind: 'mosaic', enabled: true }, { kind: 'media', id: 'abc', enabled: false }, { kind: 'mosaic', enabled: true }];
  const h = r(<Photos {...p(mk({ gallery_order: rows }))} />);
  has(h, ['>Photo order<', 'Reorder Mosaic, row 1', 'Reorder Mosaic, row 3', 'Remove Mosaic, row 3', 'Reorder abc', 'Remove Mosaic', 'Remove abc', 'Add photo', 'Add Mosaic']);
  expect(h.match(/class="grip"/g)?.length).toBe(3);
  expect(h.match(/role="switch"|type="checkbox"/g)?.length).toBeGreaterThanOrEqual(3);
  expect(h.indexOf('>Photo order<')).toBeLessThan(h.indexOf('>Photos<'));
  // a lone Mosaic row cannot be removed (an empty list is the same thing)
  expect(r(<Photos {...p()} />)).toMatch(/disabled[^>]*aria-label="Remove Mosaic"|aria-label="Remove Mosaic"[^>]*disabled/);
});
