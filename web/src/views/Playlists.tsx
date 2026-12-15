import { useEffect, useState } from 'preact/hooks';
import { client } from '../api';
import { newIdError, slugify, type Page } from '../forms';
import { useFullState } from '../store';
import type { components } from '../schema.d.ts';
import { Row, Unmatched, failMsg } from './ui';

type Playlist = components['schemas']['Playlist'];

function Editor({ init, isNew, pages, taken, onDone }: { init: Playlist; isNew: boolean; pages: Page[]; taken: string[]; onDone: () => void }) {
  const [l, setL] = useState<Playlist>(init);
  const [err, setErr] = useState<unknown>();
  const [idTouched, setIdTouched] = useState(!isNew);
  const [add, setAdd] = useState('');
  const inp = (e: Event) => (e.target as HTMLInputElement).value;
  const items = l.items;
  const setItems = (n: Playlist['items']) => setL({ ...l, items: n });
  const move = (i: number, d: number) => {
    const n = [...items];
    const [x] = n.splice(i, 1);
    n.splice(i + d, 0, x);
    setItems(n);
  };
  const save = async () => {
    const bad = isNew ? newIdError(l.id, taken) : null;
    if (bad) return setErr(bad);
    const r = await client.PUT('/playlists/{id}', { params: { path: { id: l.id } }, body: l });
    setErr(r.response.ok ? undefined : r.error ?? { error: failMsg(r) });
    if (r.response.ok) onDone();
  };
  return (
    <section>
      <h2>{isNew ? 'New playlist' : `Edit ${init.name || init.id}`}</h2>
      <Row label="Name" name="name" err={err}>
        <input value={l.name} onInput={(e) => { const name = inp(e); setL(idTouched ? { ...l, name } : { ...l, name, id: slugify(name) }); }} />
      </Row>
      <Row label="Id" name="id" err={err}>
        <input value={l.id} disabled={!isNew} onInput={(e) => { setIdTouched(true); setL({ ...l, id: inp(e) }); }} />
      </Row>
      <Row label="Items (1-64)" name="items" err={(err as { field?: string } | undefined)?.field === 'items' ? err : undefined}><span /></Row>
      <ol>
        {items.map((it, i) => (
          <li key={`${it.page}-${i}`}>
            <Row label={pages.find((p) => p.id === it.page)?.name || it.page} name={`items.${i}`} err={err}>
              <input type="number" min={1} max={3600} placeholder="page default" style="width:8em" value={it.duration_s ?? ''}
                onInput={(e) => setItems(items.map((x, j) => (j === i ? { ...x, duration_s: inp(e) === '' ? null : +inp(e) } : x)))} />
            </Row>
            <button disabled={i === 0} onClick={() => move(i, -1)}>Up</button>{' '}
            <button disabled={i === items.length - 1} onClick={() => move(i, 1)}>Down</button>{' '}
            <button onClick={() => setItems(items.filter((_, j) => j !== i))}>Remove</button>
          </li>
        ))}
      </ol>
      <select value={add} onChange={(e) => setAdd(inp(e))}>
        <option value="">Add a page</option>
        {pages.map((p) => <option key={p.id} value={p.id}>{p.name || p.id}</option>)}
      </select>{' '}
      <button disabled={!add || items.length >= 64} onClick={() => { setItems([...items, { page: add, duration_s: null }]); setAdd(''); }}>Add</button>
      <p><button onClick={save}>Save</button> <button onClick={onDone}>Cancel</button></p>
      <Unmatched err={err} names={['name', 'id', 'items']} />
    </section>
  );
}

export function Playlists() {
  const s = useFullState();
  const rev = s?.library_revision ?? 0;
  const [list, setList] = useState<Playlist[]>([]);
  const [pages, setPages] = useState<Page[]>([]);
  const [edit, setEdit] = useState<{ l: Playlist; isNew: boolean } | null>(null);
  const [msg, setMsg] = useState('');
  const load = () => {
    client.GET('/playlists').then((r) => setList((r.data as Playlist[] | undefined) ?? []), () => setMsg('Could not load playlists.'));
    client.GET('/pages').then((r) => setPages((r.data as Page[] | undefined) ?? []), () => undefined);
  };
  useEffect(load, [rev]);
  const del = async (l: Playlist) => {
    if (!confirm(`Delete ${l.name || l.id}?`)) return;
    const r = await client.DELETE('/playlists/{id}', { params: { path: { id: l.id } } });
    setMsg(r.response.ok ? 'Deleted.' : failMsg(r));
    if (r.response.ok) load();
  };
  const show = async (l: Playlist) => {
    if (!s) return;
    const r = await client.PUT('/panel', { body: { ...s.panel, content: { type: 'playlist', id: l.id } } });
    setMsg(r.response.ok ? `Showing ${l.name || l.id}.` : failMsg(r));
  };
  if (edit) return <Editor init={edit.l} isNew={edit.isNew} pages={pages} taken={list.map((x) => x.id)} onDone={() => { setEdit(null); load(); }} />;
  return (
    <section>
      <h2>Playlists ({list.length})</h2>
      <button onClick={() => setEdit({ l: { id: 'new-playlist', name: 'New playlist', items: [] }, isNew: true })}>New playlist</button>
      <p role="status" class={msg.startsWith('In use') ? 'err' : ''}>{msg}</p>
      <ul>
        {list.map((l) => (
          <li key={l.id}>
            <b>{l.name || l.id}</b> ({l.items.length} items){' '}
            <button onClick={() => show(l)}>Show on panel</button>{' '}
            <button onClick={() => setEdit({ l, isNew: false })}>Edit</button>{' '}
            <button onClick={() => del(l)}>Delete</button>
          </li>
        ))}
      </ul>
    </section>
  );
}
