import type { components } from '../schema.d.ts';
import type { LwSettings, Worlds } from './lw';

export type World = Worlds[number];
export type ControlReq = components['schemas']['LwControlReq'];
export type Sky = components['schemas']['LwSky'];
export type Tod = components['schemas']['LwTod'];
type Rotation = NonNullable<LwSettings['rotation']>;
export type Season = 'winter' | 'spring' | 'summer' | 'autumn';

const STYLE_NAMES: Record<string, string> = {
  classic: 'Classic', cycled: 'Colour-cycled', painted: 'Painted', inside: 'Through a window', journeys: 'Journeys',
  papercut: 'Paper-cut', space: 'Space', tiny: 'Tiny worlds', woodblock: 'Woodblock',
};
const cap = (s: string) => s.replace(/^./, (c) => c.toUpperCase());
export const styleName = (id?: string) => STYLE_NAMES[id ?? ''] ?? cap(id || 'other');

export type Group = { style: string; name: string; all: Worlds; shown: Worlds };
/** Worlds by style in catalog order; `shown` holds those matching every word of `query`, and groups with none are left out. */
export function groupWorlds(worlds: Worlds, query = ''): Group[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const groups = new Map<string, Group>();
  for (const w of worlds) {
    const style = w.style ?? '';
    let g = groups.get(style);
    if (!g) groups.set(style, (g = { style, name: styleName(style), all: [], shown: [] }));
    g.all.push(w);
    const hay = `${w.name} ${w.how ?? ''} ${g.name} ${style}`.toLowerCase();
    if (words.every((x) => hay.includes(x))) g.shown.push(w);
  }
  return [...groups.values()].filter((g) => g.shown.length);
}

export function setMany(sel: string[], ids: string[], on: boolean): string[] {
  if (!on) return sel.filter((x) => !ids.includes(x));
  return [...sel, ...ids.filter((x) => !sel.includes(x))];
}
export const pick = (sel: string[], id: string, on: boolean, multi: boolean) => (multi ? setMany(sel, [id], on) : [id]);
export const sameSet = (a: string[], b: string[]) => a.length === b.length && a.every((x) => b.includes(x));

/** The rotation with one choice replaced: the single world, the pool or a season's list. */
export function withRotation(rot: Rotation, target: 'fixed' | 'pool' | Season, ids: string[]): Rotation {
  if (target === 'fixed') return { ...rot, fixed_world: ids[0] ?? rot.fixed_world };
  if (target === 'pool') return { ...rot, pool: ids };
  return { ...rot, seasons: { ...rot.seasons, [target]: ids } };
}

/** The style's thumbnail sprite and how far down it (percent) this world sits. */
export function thumbOf(worlds: Worlds, w: World): { url: string; y: number } {
  const same = worlds.filter((x) => x.style === w.style);
  const i = same.findIndex((x) => x.id === w.id);
  return { url: `/assets/thumbs-${w.style}.png`, y: same.length > 1 ? (i / (same.length - 1)) * 100 : 0 };
}

export const SKIES: [Sky, string][] = [
  ['clear', 'Clear'], ['partly', 'Partly cloudy'], ['windy', 'Windy'], ['cloudy', 'Cloudy'], ['fog', 'Fog'], ['rain', 'Rain'],
  ['downpour', 'Downpour'], ['hail', 'Hail'], ['sleet', 'Sleet'], ['snow', 'Snow'], ['lightning', 'Lightning'], ['storm', 'Storm'],
];
export const TODS: [Tod, string][] = [['day', 'Day'], ['dusk', 'Dusk'], ['night', 'Night']];
export const HOLDS: [number, string][] = [[30, '30 seconds'], [60, '1 minute'], [300, '5 minutes'], [900, '15 minutes']];

/** `''` means the current weather or time: the field is left out. */
export const previewBody = (world: string, sky: Sky | '', tod: Tod | '', hold_s: number): ControlReq =>
  ({ action: 'show', scene: 'weather', world, hold_s, ...(sky && { sky }), ...(tod && { tod }) });
