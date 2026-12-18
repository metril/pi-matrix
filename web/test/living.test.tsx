import { expect, test, vi } from 'vitest';
import { render } from 'preact-render-to-string';
import { LivingWindow } from '../src/screens/LivingWindow';
import { Scenes } from '../src/screens/lw/Scenes';
import { Brightness } from '../src/screens/lw/Brightness';
import { Mosaic, mosaicText } from '../src/screens/lw/Mosaic';
import { Advanced, Layout, Tone } from '../src/screens/lw/Gallery';
import { AppCtx, createStore } from '../src/lib/store';
import type { ComponentChildren } from 'preact';

vi.stubGlobal('fetch', () => new Promise(() => {}));

const lw = {
  enabled: true,
  temp_unit: 'auto',
  rotation: { mode: 'fixed', fixed_world: 'skyline', pool: [], seasons: {} },
  floor: { day: 0.5, night: 0.2, chroma_boost: 1.6, spread: 0 },
  mosaic: { base_url: '', group_id: '', endpoint_id: 'pi-matrix', has_api_key: false },
  images: { allowed_hosts: [] },
  gallery: { palette: 'fixed', portrait: 'crop_fit', portrait_crop_aspect: '1:1', landscape: 'crop', landscape_threshold: 1.2, focus: 'auto', bar_fill: 'blur', bar_darken: 30, motion: 'off', motion_speed: 1, min_hold_s: 0, auto_levels: true, shadow_gamma: 0.8, floor_day: 0.1, floor_night: 0.05, dither: 'bayer', dither_strength: 0.5 },
} as never;
const p = { lw, setLw: () => {}, unit: 'unit' };
const r = (c: ComponentChildren) => render(<AppCtx.Provider value={createStore()}>{c}</AppCtx.Provider>);
const has = (h: string, xs: string[]) => xs.forEach((x) => expect(h).toContain(x));

test('each setting renders in its section', () => {
  has(r(<Scenes {...p} worlds={[]} />), ['>Scenes<', 'Living Window', 'World', 'Temperature unit']);
  has(r(<Brightness {...p} />), ['>Brightness<', 'Floor, day', 'Floor, night', 'Floor chroma boost', 'Floor spread', 'Adaptive floor', 'night below (lux)', 'day above (lux)']);
  has(r(<Mosaic {...p} />), ['Gallery: Mosaic', 'Connection', 'Mosaic address', 'Mosaic group', 'Display name', 'Mosaic API key', 'Other image hosts']);
  has(r(<Layout {...p} />), ['Gallery: Layout', 'Portrait photos', 'Portrait crop shape', 'Landscape photos', 'Landscape threshold', 'Crop focus', 'Bar fill', 'Bar darkening', 'Photo motion', 'Motion speed', 'Minimum hold']);
  has(r(<Tone {...p} />), ['Colour and tone', 'Gallery palette', 'Photo shadow lift', 'Photo floor, day', 'Photo floor, night', 'Photo auto contrast', 'Auto contrast strength', 'Photo brightness', 'Photo contrast', 'Photo saturation', 'Photo warmth', 'Photo tint', 'Photo sharpening', 'Highlight roll-off', 'lwprev']);
  has(r(<Advanced {...p} />), ['Gallery: Advanced', 'Palette colours', 'Gallery dither', 'Dither strength', 'Reset gallery defaults']);
});

test('style picks the controls: pixel art keeps palette and dither, faithful the panel model', () => {
  has(r(<Tone {...p} />), ['Photo style', 'Gallery palette']);
  has(r(<Advanced {...p} />), ['Pixel-art downscale', 'Blue noise']);
  const f = { ...p, lw: { ...(lw as object), gallery: { ...(lw as { gallery: object }).gallery, style: 'faithful' } } as never };
  const t = r(<Tone {...f} />);
  has(t, ['Tone curve', 'Hable', 'Panel black level', 'Panel reflectance', 'Panel peak', 'Photo brightness']);
  ['Gallery palette', 'Photo shadow lift', 'Photo floor, day'].forEach((x) => expect(t).not.toContain(x));
  const a = r(<Advanced {...f} />);
  ['Gallery dither', 'Palette colours', 'Pixel-art downscale'].forEach((x) => expect(a).not.toContain(x));
  expect(a).toContain('Reset gallery defaults');
});

test('mosaic status text', () => {
  expect(mosaicText(null)).toBe('No data yet');
  expect(mosaicText({ connected: true, state: 'connected' })).toBe('Connected');
  expect(mosaicText({ connected: false, state: 'auth_failed' })).toBe('Auth failed');
});

test('screen is gated on api_version', () => {
  const st = createStore();
  st.set({ health: { hostname: 'unit' } as never, caps: { api_version: 1 } as never });
  const h = render(<AppCtx.Provider value={st}><LivingWindow /></AppCtx.Provider>);
  expect(h).toContain('needs a newer version');
});
