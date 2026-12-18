export type Route =
  | { name: 'setup' }
  | { name: 'pair' }
  | { name: 'now' }
  | { name: 'library'; tab: 'pages' | 'playlists' | 'media'; id?: string }
  | { name: 'living' }
  | { name: 'hardware' }
  | { name: 'system' };

const TABS = ['pages', 'playlists', 'media'] as const;

export function parseRoute(hash: string, path: string): Route & { notify: boolean } {
  const [base, q] = hash.split('?');
  const segs = base!.replace(/^#\/?/, '').split('/').filter(Boolean);
  const notify = q === 'notify';
  const r = (x: Route) => ({ ...x, notify });
  if (!segs.length) return r({ name: path === '/setup' ? 'setup' : 'now' });
  switch (segs[0]) {
    case 'notify': return { name: 'now', notify: true };
    case 'setup': return r({ name: 'setup' });
    case 'pair': return r({ name: 'pair' });
    case 'living': return r({ name: 'living' });
    case 'health':
    case 'hardware': return r({ name: 'hardware' });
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

let inApp = false;
/** Hash with the Notify sheet open over the current screen. */
export const notifyHash = (hash: string): string => {
  const base = hash.split('?')[0]!;
  return base === '#/notify' ? '#/?notify' : `${base || '#/'}?notify`;
};
/** Hash with the sheet closed (the screen underneath). */
export const closedHash = (hash: string): string => {
  const base = hash.split('?')[0]!;
  return !base || base === '#/notify' ? '#/' : base;
};
export function openNotify(): void {
  inApp = true;
  location.hash = notifyHash(location.hash);
}
export function closeNotify(): void {
  const h = location.hash;
  if (!/\?notify$/.test(h) && h !== '#/notify') return;
  if (inApp) { inApp = false; history.back(); } else location.replace(closedHash(h));
}
/** Call when the route changes without the sheet (stale in-app flag). */
export const noteRoute = (notify: boolean): void => { if (!notify) inApp = false; };
