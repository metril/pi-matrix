import { client } from './api';
import { errorText } from './copy';
import { unitName } from './unit';
import type { Store } from './store';
import type { components } from '../schema.d.ts';

type Panel = components['schemas']['PanelSettings'];
type Strip = components['schemas']['StripSettings'];

const fail = (st: Store, status: number | 'network') =>
  st.set({ toast: errorText('generic', status, unitName(st.get().health, globalThis.location?.host ?? '')) });

async function send<T>(st: Store, call: () => Promise<{ data?: T; response: Response }>, ev: (d: T) => Parameters<Store['apply']>[0]): Promise<boolean> {
  try {
    const r = await call();
    if (r.data) st.apply(ev(r.data));
    else fail(st, r.response.status);
    return !!r.data;
  } catch {
    fail(st, 'network');
    return false;
  }
}

/** PUT /panel with the full current settings (incl. brightness_cap) plus `patch`. */
export function putPanel(st: Store, patch: Partial<Panel>): Promise<boolean> {
  const cur = st.get().full?.panel;
  if (!cur) return Promise.resolve(false);
  return send(st, () => client.PUT('/panel', { body: { ...cur, ...patch } }), (data) => ({ type: 'panel', data }));
}

export function putStrip(st: Store, patch: Partial<Strip>): Promise<boolean> {
  const cur = st.get().full?.strip;
  if (!cur) return Promise.resolve(false);
  return send(st, () => client.PUT('/strip', { body: { ...cur, ...patch } }), (data) => ({ type: 'strip', data }));
}

