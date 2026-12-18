import { useContext, useState } from 'preact/hooks';
import { client } from './api';
import { errorText } from './copy';
import { AppCtx } from './store';
import type { components } from '../schema.d.ts';

export type LwSettings = components['schemas']['LwSettings'];
export type Worlds = components['schemas']['LwWorldInfo'][];
export type Gallery = LwSettings['gallery'];

// Re-read the settings right before writing so another editor's change is not reverted.
export async function putLw(patch: Partial<LwSettings>) {
  const cur = await client.GET('/lw/settings');
  if (!cur.data) return cur;
  return client.PUT('/lw/settings', { body: { ...cur.data, ...patch } });
}

export const lines = (t: string) => t.split('\n').map((x) => x.trim()).filter(Boolean);

export type NumKey = 'shadow_gamma' | 'floor_day' | 'floor_night' | 'landscape_threshold' | 'bar_darken' | 'dither_strength' | 'min_hold_s' | 'motion_speed';

/** Gallery setters shared by the Layout, Colour and Advanced sections. */
export function useGallery(lw: LwSettings, setLw: (v: LwSettings) => void, unit: string) {
  const st = useContext(AppCtx);
  const [err, setErr] = useState('');
  const setG = async (g: Partial<Gallery>) => {
    setErr('');
    const r = await putLw({ gallery: { ...lw.gallery, ...g } });
    if (r.data) { setLw(r.data); st.set({ toast: 'Saved' }); } else setErr(errorText('generic', r.response.status, unit));
  };
  const setN = (k: NumKey, v: string) => {
    const n = Number(v);
    if (v.trim() !== '' && Number.isFinite(n) && n !== lw.gallery[k]) void setG({ [k]: n });
  };
  const reset = async () => {
    setErr('');
    const r = await client.POST('/lw/gallery/reset');
    if (r.data) { setLw(r.data); st.set({ toast: 'Gallery defaults restored' }); } else setErr(errorText('generic', r.response.status, unit));
  };
  return { setG, setN, reset, err };
}
