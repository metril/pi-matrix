import type { LwSettings } from './lw';

export type HomeScene = LwSettings['home_loop'][number];

export const SCENE_INFO: Record<string, { name: string; desc: string; cond?: boolean; fixed?: boolean }> = {
  weather: { name: 'Weather', desc: 'Current conditions' },
  almanac: { name: 'Almanac', desc: 'Sun, moon and date' },
  calendar: { name: 'Calendar', desc: "Today's events" },
  energy: { name: 'Energy', desc: 'Power use and solar' },
  gallery: { name: 'Gallery', desc: 'Your photos' },
  now_playing: { name: 'Now Playing', desc: 'Inserted after Weather and Energy while music plays', fixed: true },
  printer: { name: 'Printer', desc: 'Print progress', cond: true },
  vacuum: { name: 'Vacuum', desc: 'Cleaning status', cond: true },
  air: { name: 'Air', desc: 'Air quality', cond: true },
};
export const MIN_S = 5;
export const MAX_S = 60;
export const STEP_S = 5;

/** Now Playing is placed by rule, not by position, so it never takes part in reordering. */
const movable = (l: HomeScene[], i: number) => !SCENE_INFO[l[i]!.scene]?.fixed;

/** Moves `scene` onto the row of `onto` (drag). */
export function dragTo(l: HomeScene[], scene: string, onto: string): HomeScene[] {
  const from = l.findIndex((x) => x.scene === scene);
  const to = l.findIndex((x) => x.scene === onto);
  if (from < 0 || to < 0 || from === to || !movable(l, from)) return l;
  const out = l.slice();
  out.splice(to, 0, out.splice(from, 1)[0]!);
  return out;
}

/** Moves `scene` one place up (-1) or down (+1), hopping over fixed rows. */
export function nudge(l: HomeScene[], scene: string, dir: -1 | 1): HomeScene[] {
  const from = l.findIndex((x) => x.scene === scene);
  if (from < 0 || !movable(l, from)) return l;
  let to = from + dir;
  while (to >= 0 && to < l.length && !movable(l, to)) to += dir;
  if (to < 0 || to >= l.length) return l;
  return dragTo(l, scene, l[to]!.scene);
}

export function setSeconds(l: HomeScene[], scene: string, delta: number): HomeScene[] {
  return l.map((x) => (x.scene === scene ? { ...x, duration_s: Math.max(MIN_S, Math.min(MAX_S, x.duration_s + delta)) } : x));
}

/** Toggles a scene; `error` is set (and nothing changes) when it would turn off the last regular one. */
export function toggle(l: HomeScene[], scene: string, enabled: boolean): { list: HomeScene[]; error: boolean } {
  const regular = (x: HomeScene) => !SCENE_INFO[x.scene]?.cond && !SCENE_INFO[x.scene]?.fixed;
  const cur = l.find((x) => x.scene === scene);
  if (!cur) return { list: l, error: false };
  if (!enabled && regular(cur) && l.filter((x) => x.enabled && regular(x)).length === 1) return { list: l, error: true };
  return { list: l.map((x) => (x.scene === scene ? { ...x, enabled } : x)), error: false };
}

/** Seconds of the regular loop (conditional cards excluded). */
export const regularSeconds = (l: HomeScene[]) => l.filter((x) => x.enabled && !SCENE_INFO[x.scene]?.cond && !SCENE_INFO[x.scene]?.fixed).reduce((a, x) => a + x.duration_s, 0);
