import { href, type Route } from '../../lib/router';
import { Pages } from './Pages';
import { PageEditor } from './PageEditor';
import { Playlists } from './Playlists';
import { PlaylistEditor } from './PlaylistEditor';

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
      ) : tab === 'playlists' ? (
        <div class={`libgrid${id ? ' has-id' : ''}`}>
          <div class="libl"><Playlists current={id} /></div>
          {id && <div class="libed"><PlaylistEditor id={id} /></div>}
        </div>
      ) : (
        <p class="help pad">Media is coming soon.</p>
      )}
    </div>
  );
}
