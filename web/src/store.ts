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
  return e && e.field === field ? e.message : undefined;
}

/** Snap a percent to 10 % steps within 10-100. */
export const snap10 = (n: number): number => Math.min(100, Math.max(10, Math.round(n / 10) * 10));

export const StateCtx = createContext<FullState | null>(null);
export const useState_ = (): FullState | null => useContext(StateCtx);
