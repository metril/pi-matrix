import { client } from './api';
import { errorText } from './copy';
import { unitName } from './unit';
import type { Store } from './store';
import type { components } from '../schema.d.ts';

type Panel = components['schemas']['PanelSettings'];
type Strip = components['schemas']['StripSettings'];
type Res<T> = { data?: T; status: number | 'network' };

/**
 * Coalescing writer: patches merge into an overlay; the body is `{...current, ...overlay}`;
 * at most one request is in flight and the latest overlay is sent next. Sent keys leave the
 * overlay once answered (or failed), unless a newer value arrived meanwhile.
 */
export function createWriter<T extends object>(
  cur: () => T | undefined,
  send: (body: T) => Promise<Res<T>>,
  onOk: (d: T) => void,
  onFail: (status: number | 'network') => void,
) {
  let overlay: Partial<T> = {};
  let busy = false;
  let waiters: ((ok: boolean) => void)[] = [];
  const settle = (sent: Partial<T>) => {
    for (const k of Object.keys(sent) as (keyof T)[]) if (overlay[k] === sent[k]) delete overlay[k];
  };
  async function flush() {
    busy = true;
    let last = false;
    while (Object.keys(overlay).length) {
      const sent = { ...overlay };
      const w = waiters;
      waiters = [];
      const c = cur();
      let ok = false;
      if (c) {
        let r: Res<T>;
        try { r = await send({ ...c, ...sent }); } catch { r = { status: 'network' }; }
        ok = !!r.data;
        if (r.data) onOk(r.data); else onFail(r.status);
      }
      last = ok;
      settle(sent);
      w.forEach((f) => f(ok));
    }
    busy = false;
    // writes made while in flight that ended up matching it have nothing left to send
    const rest = waiters;
    waiters = [];
    rest.forEach((f) => f(last));
  }
  return {
    write(patch: Partial<T>): Promise<boolean> {
      overlay = { ...overlay, ...patch };
      const p = new Promise<boolean>((res) => waiters.push(res));
      if (!busy) void flush();
      return p;
    },
  };
}

type W = { panel: ReturnType<typeof createWriter<Panel>>; strip: ReturnType<typeof createWriter<Strip>> };
const writers = new WeakMap<Store, W>();

function of(st: Store): W {
  let w = writers.get(st);
  if (!w) {
    const fail = (s: number | 'network') =>
      st.set({ toast: errorText('generic', s, unitName(st.get().health, globalThis.location?.host ?? '')) });
    const res = async <T,>(c: Promise<{ data?: T; response: Response }>): Promise<Res<T>> => {
      const r = await c;
      return { data: r.data, status: r.response.status };
    };
    w = {
      panel: createWriter<Panel>(
        () => st.get().full?.panel,
        (body) => res(client.PUT('/panel', { body })),
        (data) => st.apply({ type: 'panel', data }),
        fail,
      ),
      strip: createWriter<Strip>(
        () => st.get().full?.strip,
        (body) => res(client.PUT('/strip', { body })),
        (data) => st.apply({ type: 'strip', data }),
        fail,
      ),
    };
    writers.set(st, w);
  }
  return w;
}

/** PUT /panel with the full current settings (incl. brightness_cap) plus pending patches. */
export const putPanel = (st: Store, patch: Partial<Panel>): Promise<boolean> => of(st).panel.write(patch);
export const putStrip = (st: Store, patch: Partial<Strip>): Promise<boolean> => of(st).strip.write(patch);
