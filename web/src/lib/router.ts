export type Route =
  | { name: 'setup' }
  | { name: 'pair' }
  | { name: 'now' }
  | { name: 'library'; tab: 'pages' | 'playlists' | 'media'; id?: string }
  | { name: 'health' }
  | { name: 'system' };

const TABS = ['pages', 'playlists', 'media'] as const;

export function parseRoute(hash: string, path: string): Route & { notify: boolean } {
  const segs = hash.replace(/^#\/?/, '').split('/').filter(Boolean);
  const r = (x: Route) => ({ ...x, notify: false });
  if (!segs.length) return r({ name: path === '/setup' ? 'setup' : 'now' });
  switch (segs[0]) {
    case 'notify': return { name: 'now', notify: true };
    case 'setup': return r({ name: 'setup' });
    case 'pair': return r({ name: 'pair' });
    case 'health': return r({ name: 'health' });
    case 'system': return r({ name: 'system' });
    case 'library': {
      const tab = TABS.find((t) => t === segs[1]) ?? 'pages';
      const id = segs[2] ? decodeURIComponent(segs[2]) : undefined;
      return r(id ? { name: 'library', tab, id } : { name: 'library', tab });
    }
    default: return r({ name: 'now' });
  }
}

export function href(r: Route): string {
  switch (r.name) {
    case 'now': return '#/';
    case 'library': return `#/library/${r.tab}${r.id ? '/' + encodeURIComponent(r.id) : ''}`;
    default: return `#/${r.name}`;
  }
}

export function initialRoute(r: Route, c: { token: boolean; setupMode: boolean }): Route {
  if (c.token) return r;
  if (r.name === 'setup' || c.setupMode) return { name: 'setup' };
  return { name: 'pair' };
}
