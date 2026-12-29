import type { components } from '../schema.d.ts';
import { errorText } from './copy';

type Priority = components['schemas']['NetPriority'];
type Change = {
  current: Priority;
  unit: string;
  set: (p: Priority) => void;
  put: (p: Priority) => Promise<number>;
  toast: (text: string) => void;
};

/** Show the choice at once; on failure say why and put the old one back. The unit pushes what it did. */
export async function changeNetwork(p: Priority, { current, unit, set, put, toast }: Change) {
  set(p);
  let status: number | 'network';
  try {
    status = await put(p);
  } catch {
    status = 'network';
  }
  if (status === 'network' || status >= 300) {
    set({ primary: current.primary });
    toast(errorText('primary', status, unit));
  }
}
