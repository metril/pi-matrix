import { EmptyState, Skeleton } from '../../components/misc';
import { IconChevr, IconList, IconPlay } from '../../icons';
import { playlistSummary, type Page, type Playlist } from '../../lib/forms';
import { useLibrary } from '../../lib/library';
import { href } from '../../lib/router';
import { useApp } from '../../lib/store';
import { guard } from './Pages';

type P = { playlists: Playlist[] | null; pages: Page[] | null; error: boolean; onRetry: () => void; current?: string; playing?: string | null };
const NEW = href({ name: 'library', tab: 'playlists', id: 'new' });

export function PlaylistsView({ playlists, pages, error, onRetry, current, playing }: P) {
  const byId = Object.fromEntries((pages ?? []).map((p) => [p.id, p]));
  const add = (cls: string) => <a class={`btn ${cls}`} href={NEW}>New playlist</a>;
  const noPages = !!pages && pages.length === 0;
  return (
    <div onClick={guard}>
      <div class="lhead">
        <h1 class="title">Playlists</h1>
        {add('pri')}
      </div>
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
            <a key={pl.id} class={`row${pl.id === current ? ' cur' : ''}`} href={href({ name: 'library', tab: 'playlists', id: pl.id })}>
              <span class="lbl">
                <span class="nl"><span>{pl.name}</span></span>
                <span class="sec">{playlistSummary(pl, byId)}</span>
              </span>
              <span class="slot sp">{pl.id === playing && <span class="chip acc"><IconPlay size={12} />Playing</span>}</span>
              <span class="slot sh">{(pl.ha ?? true) && <span class="chip ha" title="Shown in Home Assistant">HA</span>}</span>
              <IconChevr class="muted" />
            </a>
          ))}
        </div></section>
      )}
    </div>
  );
}

export function Playlists({ current }: { current?: string }) {
  const lib = useLibrary(['pages', 'playlists']);
  const playing = useApp((s) => s.full?.display?.playlist);
  return <PlaylistsView playlists={lib.playlists} pages={lib.pages} error={lib.error} onRetry={lib.reload} current={current} playing={playing} />;
}
