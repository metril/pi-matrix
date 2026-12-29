import type { components } from '../schema.d.ts';
import { errorText } from './copy';

type Priority = components['schemas']['NetPriority'];
type Change<N> = {
  current: Priority;
  unit: string;
  set: (p: Priority) => void;
  put: (p: Priority) => Promise<number>;
  /** Asks the unit for its state; undefined or a throw when it cannot say. */
  get: () => Promise<N | undefined>;
  /** Counts the pushed `network` and `full` events. */
  events: () => number;
  toast: (text: string) => void;
};

/**
 * Show the choice at once. On failure say why and ask the unit what it has (the change may have
 * happened all the same); put the old choice back only if it cannot say and pushed nothing.
 */
export async function changeNetwork<N extends Priority>(p: Priority, { current, unit, set, put, get, events, toast }: Change<N>) {
  set(p);
  const seen = events();
  let status: number | 'network';
  try {
    status = await put(p);
  } catch {
    status = 'network';
  }
  if (status !== 'network' && status < 300) return;
  toast(errorText('primary', status, unit));
  const asked = events();
  const fresh = await get().catch(() => undefined);
  // An event pushed meanwhile is newer than the answer.
  if (events() !== asked) return;
  if (fresh) set(fresh);
  else if (asked === seen) set({ primary: current.primary });
}
