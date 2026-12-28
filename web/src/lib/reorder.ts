/** A row with a local key that stays with it while it moves; rows may repeat. */
export type Entry<T> = { key: string; v: T };

/** Moves the item at `from` to `to`; the same list when there is nothing to do. */
export function moveItem<T>(l: T[], from: number, to: number): T[] {
  if (from === to || from < 0 || to < 0 || from >= l.length || to >= l.length) return l;
  const out = l.slice();
  out.splice(to, 0, out.splice(from, 1)[0]!);
  return out;
}

let serial = 0;

/** Keys for `values`: the same object keeps its key, else one left over from a row with the same identity. */
export function rekey<T>(prev: Entry<T>[], values: T[], idOf: (v: T) => string): Entry<T>[] {
  const free = prev.slice();
  const take = (f: (e: Entry<T>) => boolean) => {
    const i = free.findIndex(f);
    return i < 0 ? undefined : free.splice(i, 1)[0]!.key;
  };
  const same = values.map((v) => take((e) => e.v === v));
  return values.map((v, i) => ({ v, key: same[i] ?? take((e) => idOf(e.v) === idOf(v)) ?? `r${++serial}` }));
}
