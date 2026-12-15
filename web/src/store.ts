import { createContext } from 'preact';
import { useContext } from 'preact/hooks';
import type { components } from './schema.d.ts';
import type { Event } from './ws';

export type FullState = components['schemas']['FullState'];
export type FieldError = components['schemas']['FieldError'];

/** Pure reducer. `full` replaces; others patch their field; unknown types are ignored (forward compatible). */
export function applyEvent(s: FullState, e: Event): FullState {
  switch (e.type) {
    case 'full': return e.data;
    case 'panel': return { ...s, panel: e.data };
    case 'strip': return { ...s, strip: e.data };
    case 'fans': return { ...s, fans: e.data };
    case 'stats': return { ...s, stats: e.data };
    case 'power': return { ...s, power: e.data };
    case 'power_settings': return { ...s, power_settings: e.data };
    case 'display': return { ...s, display: e.data };
    case 'library': return { ...s, library_revision: e.data.revision };
    default: return s;
  }
}

/** Message for `field` from a 422 body, else undefined. */
export function fieldMsg(err: unknown, field: string): string | undefined {
  const e = err as Partial<FieldError> | undefined;
  if (!e || typeof e.field !== 'string') return undefined;
  return e.field === field || e.field.startsWith(field + '.') || e.field.startsWith(field + '[') ? e.message : undefined;
}

/** The error text if its field matches none of `names` (so it is shown in the section footer, never lost). */
export function unmatchedMsg(err: unknown, names: string[]): string | undefined {
  const e = err as Partial<FieldError> | undefined;
  if (!e || typeof e.field !== 'string') return (err as { error?: string } | undefined)?.error;
  return names.some((n) => fieldMsg(e, n)) ? undefined : `${e.field}: ${e.message}`;
}

export type Content = components['schemas']['Content'];
export type Rgb = components['schemas']['Rgb'];
export type FanMode = components['schemas']['FanMode'];

/** Build panel content from the local picker state. */
export function buildContent(kind: Content['type'], v: { color: Rgb; text: string; id: string }): Content {
  switch (kind) {
    case 'solid': return { type: 'solid', color: v.color };
    case 'text': return { type: 'text', color: v.color, text: v.text };
    case 'page': return { type: 'page', id: v.id };
    case 'playlist': return { type: 'playlist', id: v.id };
    default: return { type: kind };
  }
}

/** Fan mode for a save: manual percent is snapped to 10 % steps. */
export function buildFanMode(auto: boolean, pct: number): FanMode {
  return auto ? { mode: 'auto' } : { mode: 'manual', percent: snap10(pct) };
}

/** Decode sticky throttle bits 16-19 of get_throttled. */
export function throttledHistory(bits?: number | null): string[] {
  if (!bits) return [];
  return [[16, 'under-voltage'], [17, 'frequency capped'], [18, 'throttled'], [19, 'soft temp limit']]
    .filter(([b]) => bits & (1 << (b as number)))
    .map(([, n]) => n as string);
}

/** Snap a percent to 10 % steps within 10-100. */
export const snap10 = (n: number): number => Math.min(100, Math.max(10, Math.round(n / 10) * 10));

export const StateCtx = createContext<FullState | null>(null);
export const useFullState = (): FullState | null => useContext(StateCtx);
