import { Button } from '../../components/controls';
import { EmptyState, Skeleton } from '../../components/misc';
import { IconList, IconPlay } from '../../icons';
import { playlistSummary, type Page, type Playlist } from '../../lib/forms';
import { useLibrary } from '../../lib/library';
import { href } from '../../lib/router';
import { useApp } from '../../lib/store';
import { guard } from './Pages';

type P = { playlists: Playlist[] | null; pages: Page[] | null; limit: number; error: boolean; onRetry: () => void; current?: string; playing?: string | null };
const NEW = href({ name: 'library', tab: 'playlists', id: 'new' });

export function PlaylistsView({ playlists, pages, limit, error, onRetry, current, playing }: P) {
  const full = !!playlists && playlists.length >= limit;
  const byId = Object.fromEntries((pages ?? []).map((p) => [p.id, p]));
  const add = (cls: string) => <a class={`btn ${cls}`} href={NEW}>New playlist</a>;
  const noPages = !!pages && pages.length === 0;
  return (
    <div onClick={guard}>
      <div class="lhead">
        <h1 class="title">{playlists ? `${playlists.length} of ${limit} playlists` : 'Playlists'}</h1>
        {full ? <Button kind="primary" disabled>New playlist</Button> : add('pri')}
      </div>
      {full && <p class="help">Playlist limit reached ({limit}). Delete one to add another.</p>}
      {error && !playlists && <p class="help">Couldn't load playlists. <button type="button" class="btn ghost" onClick={onRetry}>Retry</button></p>}
      {!playlists && !error && <Skeleton rows={3} />}
      {playlists && playlists.length === 0 && (
        <EmptyState
          icon={<IconList />}
          text={`No playlists yet. A playlist rotates pages in order.${noPages ? ' Create a page first.' : ''}`}
          action={noPages ? <a class="btn sec" href={href({ name: 'library', tab: 'pages', id: 'new' })}>New page</a> : add('sec')}
        />
      )}
      {playlists && playlists.length > 0 && (
        <section class="group"><div class="gb">
          {playlists.map((pl) => (
            <div key={pl.id} class={`row${pl.id === current ? ' cur' : ''}`}>
              <a class="lbl" href={href({ name: 'library', tab: 'playlists', id: pl.id })}>
                <span>{pl.name}{pl.id === playing && <span class="chip acc"><IconPlay />Playing</span>}</span>
                <span class="sec">{playlistSummary(pl, byId)}</span>
              </a>
            </div>
          ))}
        </div></section>
      )}
    </div>
  );
}

export function Playlists({ current }: { current?: string }) {
  const lib = useLibrary(['pages', 'playlists']);
  const limit = useApp((s) => s.caps?.limits.playlists ?? 16);
  const playing = useApp((s) => s.full?.display?.playlist);
  return <PlaylistsView playlists={lib.playlists} pages={lib.pages} limit={limit} error={lib.error} onRetry={lib.reload} current={current} playing={playing} />;
}
