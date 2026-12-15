export type View = 'pair' | 'app';

const KEY = 'pi-matrix-token';

function store(): Storage | null {
  try {
    return typeof localStorage === 'undefined' ? null : localStorage;
  } catch {
    return null;
  }
}

let token: string | null = store()?.getItem(KEY) ?? null;
let view: View = token ? 'app' : 'pair';
const listeners = new Set<() => void>();

const emit = () => listeners.forEach((l) => l());

export const getToken = (): string | null => token;
export const getView = (): View => view;

export function subscribe(l: () => void): () => void {
  listeners.add(l);
  return () => listeners.delete(l);
}

export function setToken(t: string | null): void {
  token = t;
  try {
    if (t) store()?.setItem(KEY, t);
    else store()?.removeItem(KEY);
  } catch {
    /* storage unavailable: keep in memory */
  }
  view = t ? 'app' : 'pair';
  emit();
}

/** A 401 or an auth close: drop the token and go to pairing, once. Repeats while paired-out do nothing. */
export function onUnauthorized(): void {
  if (view === 'pair') return;
  setToken(null);
}
