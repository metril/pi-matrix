import type { components } from '../schema.d.ts';
import { errorText } from './copy';

type Priority = components['schemas']['NetPriority'];
type Change = {
  current: Priority;
  unit: string;
  set: (p: Priority) => void;
  put: (p: Priority) => Promise<number>;
  reload: () => Promise<unknown>;
  toast: (text: string) => void;
};

/** Show the choice at once; on failure say why and put the old one back. */
export async function changeNetwork(p: Priority, { current, unit, set, put, reload, toast }: Change) {
  set(p);
  let status: number | 'network';
  try {
    status = await put(p);
  } catch {
    status = 'network';
  }
  if (status === 'network' || status >= 300) {
    set({ primary: current.primary, internet_check: current.internet_check });
    toast(errorText('primary', status, unit));
  }
  await reload();
}

/** `load` always asks; `poll` skips a hidden page or a load in flight. Only the newest answer counts. */
export function createLoader<T>(get: () => Promise<T | undefined>, apply: (v: T) => void, hidden: () => boolean) {
  let pending = 0;
  let newest = 0;
  const load = async () => {
    const mine = ++newest;
    pending++;
    try {
      const v = await get();
      if (v !== undefined && mine === newest) apply(v);
    } catch { /* the next poll asks again */ }
    pending--;
  };
  return { load, poll: () => (hidden() || pending ? Promise.resolve() : load()) };
}
