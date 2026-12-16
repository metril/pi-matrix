import { href, type Route } from '../../lib/router';
import { Pages } from './Pages';
import { PageEditor } from './PageEditor';

type Tab = 'pages' | 'playlists' | 'media';
const TABS: [Tab, string][] = [['pages', 'Pages'], ['playlists', 'Playlists'], ['media', 'Media']];

export function Library({ tab, id }: { tab: Tab; id?: string }) {
  return (
    <div>
      <nav class="seg" aria-label="Library">
        {TABS.map(([t, n]) => (
          <a key={t} href={href({ name: 'library', tab: t } as Route)} aria-current={t === tab ? 'page' : undefined}>{n}</a>
        ))}
      </nav>
      {tab === 'pages' ? (
        <div class={`libgrid${id ? ' has-id' : ''}`}>
          <div class="libl"><Pages current={id} /></div>
          {id && <div class="libed"><PageEditor id={id} /></div>}
        </div>
      ) : (
        <p class="help pad">{tab === 'playlists' ? 'Playlists' : 'Media'} are coming soon.</p>
      )}
    </div>
  );
}
