import { useEffect, useReducer } from 'preact/hooks';
import type { components } from '../schema.d.ts';
import { client } from './api';
import { useApp } from './store';

export type Page = components['schemas']['Page'];
export type Playlist = components['schemas']['Playlist'];
export type MediaInfo = components['schemas']['MediaInfo'];
export type LibKey = 'pages' | 'playlists' | 'media';

type Data = { pages: Page[]; playlists: Playlist[]; media: MediaInfo[] };
type Slot<K extends LibKey> = { rev: number; want: number; data: Data[K] | null; failed: boolean; inflight: boolean };

const slot = <K extends LibKey>(): Slot<K> => ({ rev: -1, want: -1, data: null, failed: false, inflight: false });
const cache: { [K in LibKey]: Slot<K> } = { pages: slot(), playlists: slot(), media: slot() };
const subs = new Set<() => void>();
const notify = () => subs.forEach((f) => f());

/** Test hook: forget everything. */
export function resetLibrary(): void {
  for (const k of Object.keys(cache) as LibKey[]) Object.assign(cache[k], slot());
}

const fetchers: { [K in LibKey]: () => Promise<Data[K] | undefined> } = {
  pages: async () => (await client.GET('/pages')).data,
  playlists: async () => (await client.GET('/playlists')).data,
  media: async () => (await client.GET('/media')).data,
};

/** One page with its current live data; the cached list can hold older values. */
export async function fetchPage(id: string): Promise<Page | undefined> {
  try {
    return (await client.GET('/pages/{id}', { params: { path: { id } } })).data;
  } catch {
    return undefined;
  }
}

/** One request per list at a time; if the wanted revision moves while it runs, load again. */
export async function load(k: LibKey, rev: number): Promise<void> {
  const s = cache[k] as Slot<LibKey>;
  s.want = rev;
  if (s.inflight || (s.rev === rev && !s.failed)) return;
  s.inflight = true;
  for (;;) {
    const got = s.want;
    let data: Data[LibKey] | undefined;
    try { data = await fetchers[k](); } catch { /* flagged below */ }
    s.rev = got;
    s.failed = data === undefined;
    if (data !== undefined) s.data = data as never;
    if (s.want === got || s.failed) break;
  }
  s.inflight = false;
  notify();
}

/** Lists cached per library revision; only the lists named in `want` are fetched. */
export function useLibrary(want: LibKey[] = ['pages', 'playlists', 'media']) {
  const rev = useApp((s) => s.libRev);
  const [, bump] = useReducer((n: number) => n + 1, 0);
  const key = want.join();
  useEffect(() => {
    subs.add(bump as () => void);
    return () => void subs.delete(bump as () => void);
  }, []);
  useEffect(() => {
    // a failed list is retried only by reload() or the next revision, never in a loop
    for (const k of want) if (cache[k].rev !== rev || cache[k].want !== rev) void load(k, rev);
  }, [rev, key]);
  return {
    pages: cache.pages.data,
    playlists: cache.playlists.data,
    media: cache.media.data,
    error: want.some((k) => cache[k].failed),
    reload() {
      for (const k of want) { cache[k].rev = -1; cache[k].failed = false; void load(k, rev); }
    },
  };
}

const map = (a: { id: string; name: string }[] | null) => Object.fromEntries((a ?? []).map((x) => [x.id, x.name]));
export function nameMaps(): { pages: Record<string, string>; playlists: Record<string, string> } {
  return { pages: map(cache.pages.data), playlists: map(cache.playlists.data) };
}

/** Update the cached pages in place (after a save/delete) so routes see it before the refetch. */
export function patchPages(f: (a: Page[]) => Page[]): void {
  if (cache.pages.data) { cache.pages.data = f(cache.pages.data); notify(); }
}

export function patchPlaylists(f: (a: Playlist[]) => Playlist[]): void {
  if (cache.playlists.data) { cache.playlists.data = f(cache.playlists.data); notify(); }
}

export function patchMedia(f: (a: MediaInfo[]) => MediaInfo[]): void {
  if (cache.media.data) { cache.media.data = f(cache.media.data); notify(); }
}
