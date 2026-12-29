import { createContext } from 'preact';
import { useContext, useEffect, useReducer, useRef } from 'preact/hooks';
import type { components } from '../schema.d.ts';
import { RingBuffer } from './curve';
import { unitName } from './unit';
import type { ConnStatus, Event } from './ws';

/** 10-minute temperature history, fed from every `stats`/`full` event. */
export const tempHistory = new RingBuffer(600);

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
    case 'lw': return { ...s, lw: e.data };
    case 'lw_ride': return s.lw ? { ...s, lw: { ...s.lw, est_ftp_w: e.data.est_ftp_w } } : s;
    case 'lw_live': return { ...s, lw_live: e.data };
    case 'network': return { ...s, network: e.data };
    case 'time': return { ...s, time: e.data };
    case 'power': return { ...s, power: e.data };
    case 'power_settings': return { ...s, power_settings: e.data };
    case 'display': return { ...s, display: e.data };
    case 'update': return { ...s, update: e.data };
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

export type Health = components['schemas']['Health'];
export type Capabilities = components['schemas']['Capabilities'];

export interface AppState {
  health: Health | null;
  caps: Capabilities | null;
  full: FullState | null;
  conn: ConnStatus;
  libRev: number;
  toast: string | null;
  /** The server dropped this browser's token: Pair shows the banner. */
  unauth: boolean;
  /** After Shut down: pending until the link drops, then off (safe to unplug). */
  power: 'pending' | 'off' | null;
}

const nameOf = (h: Health | null) => unitName(h, globalThis.location?.host ?? '');
const lost = (c: ConnStatus) => c.kind === 'reconnecting' || c.kind === 'down';

export function createStore() {
  let s: AppState = { health: null, caps: null, full: null, conn: { kind: 'connecting' }, libRev: 0, toast: null, unauth: false, power: null };
  let wasLost = false;
  let netEvents = 0;
  const subs = new Set<() => void>();
  const set = (p: Partial<AppState>) => {
    if (p.conn && lost(p.conn)) wasLost = true;
    s = { ...s, ...p };
    subs.forEach((f) => f());
  };
  return {
    get: () => s,
    set,
    /** How many pushed events carried the network state. */
    netSeq: () => netEvents,
    /** Session ended (token dropped): forget live data and any pending reconnect toast. */
    reset() {
      wasLost = false;
      tempHistory.clear();
      set({ caps: null, full: null, conn: { kind: 'connecting' } });
    },
    sub(fn: () => void) {
      subs.add(fn);
      return () => void subs.delete(fn);
    },
    apply(e: Event) {
      if (e.type === 'network' || e.type === 'full') netEvents++;
      const t = e.type === 'stats' ? e.data.temp_c : e.type === 'full' ? e.data.stats.temp_c : null;
      if (t != null) tempHistory.push(t);
      if (e.type === 'full') {
        const toast = wasLost ? `Reconnected to ${nameOf(s.health)}` : s.toast;
        wasLost = false;
        set({ full: e.data, toast, libRev: s.full && s.full.library_revision === e.data.library_revision ? s.libRev : s.libRev + 1 });
      } else if (s.full) {
        set({ full: applyEvent(s.full, e), libRev: e.type === 'library' ? s.libRev + 1 : s.libRev });
      }
    },
  };
}

export type Store = ReturnType<typeof createStore>;
export const appStore: Store = createStore();
export const AppCtx = createContext<Store>(appStore);

export function useApp<T>(sel: (s: AppState) => T): T {
  const st = useContext(AppCtx);
  const [, bump] = useReducer((n: number) => n + 1, 0);
  const v = sel(st.get());
  const cur = useRef({ sel, v });
  cur.current = { sel, v };
  useEffect(() => st.sub(() => !Object.is(cur.current.sel(st.get()), cur.current.v) && bump(0)), [st]);
  return v;
}

/** True unless the event stream is live: controls disable and show "Waiting for {name}". */
export const useOffline = (): boolean => useApp((s) => s.conn.kind !== 'live');
export const useUnitName = (): string => nameOf(useApp((s) => s.health));
