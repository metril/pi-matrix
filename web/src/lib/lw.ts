import { useContext, useEffect, useState } from 'preact/hooks';
import { client } from './api';
import { errorText } from './copy';
import { AppCtx } from './store';
import type { components } from '../schema.d.ts';

export type LwSettings = components['schemas']['LwSettings'];
export type Worlds = components['schemas']['LwWorldInfo'][];
export type Looks = components['schemas']['LwLookInfo'][];
export type Cards = components['schemas']['LwCardInfo'][];
export type Gallery = LwSettings['gallery'];
export type LwState = components['schemas']['LwStateView'];

// Re-read the settings right before writing so another editor's change is not reverted.
export async function putLw(patch: Partial<LwSettings>) {
  const cur = await client.GET('/lw/settings');
  if (!cur.data) return cur;
  return client.PUT('/lw/settings', { body: { ...cur.data, ...patch } });
}

export const lines = (t: string) => t.split('\n').map((x) => x.trim()).filter(Boolean);

/** Defaults the API reports; "Reset section" writes these. */
export const GDEF: Partial<Gallery> = {
  brightness: 0, contrast: 1, saturation: 1, warmth: 0, tint: 0, sharpen: 0.3, highlight_rolloff: 0, auto_levels: true, auto_levels_strength: 1,
  portrait: 'crop_fit', portrait_crop_aspect: '1:1', landscape: 'crop', focus: 'auto', bar_fill: 'blur', bar_darken: 40,
  motion: 'off', motion_speed: 1, min_hold_s: 0,
  style: 'pixel_art', downscale: 'area', tone_map: 'mantiuk_simple', display_black_l: 0.12, reflectance: 0.05, peak: 1,
  look: 'pixel_art', palette: 'adaptive', colors: 24, dither: 'bayer', dither_strength: 1, shadow_gamma: 0.85, floor_day: 0.4, floor_night: 0.2, landscape_threshold: 1.2,
};
export const FDEF = { day: 0.5, night: 0.22, chroma_boost: 1.6, spread: 0, adaptive: false, lux_low: 3, lux_high: 25 };

/** One shared 5 s poll of /lw/state for every subscriber; idle with none, skipped while the tab is hidden. */
let cur: LwState | null = null;
let timer: ReturnType<typeof setInterval> | undefined;
const subs = new Set<(s: LwState) => void>();
export const lwPoll = () => {
  if (document.hidden) return;
  void client.GET('/lw/state').then((r) => { if (r.data && subs.size) { cur = r.data; subs.forEach((f) => f(r.data!)); } }).catch(() => {});
};
export function watchLw(f: (s: LwState) => void): () => void {
  subs.add(f);
  if (cur) f(cur);
  if (subs.size === 1) {
    lwPoll();
    timer = setInterval(lwPoll, 5000);
    document.addEventListener('visibilitychange', lwPoll);
  }
  return () => {
    subs.delete(f);
    if (subs.size) return;
    clearInterval(timer);
    document.removeEventListener('visibilitychange', lwPoll);
    cur = null;
  };
}
export function useLwState(): LwState | null {
  const [s, set] = useState(cur);
  useEffect(() => watchLw(set), []);
  return s;
}

/** Instant-apply saver: PUT a patch, toast, surface the error under the section. */
export function useLw(setLw: (v: LwSettings) => void, unit: string) {
  const st = useContext(AppCtx);
  const [err, setErr] = useState('');
  const put = async (patch: Partial<LwSettings>, done = 'Saved') => {
    setErr('');
    try {
      const r = await putLw(patch);
      if (r.data) { setLw(r.data); st.set({ toast: done }); } else setErr(errorText('generic', r.response.status, unit));
    } catch { setErr(errorText('generic', 'network', unit)); }
  };
  return { put, err };
}
