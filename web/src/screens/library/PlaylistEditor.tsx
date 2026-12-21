import { useContext, useState } from 'preact/hooks';
import { client } from '../../lib/api';
import { Button, Group, Row, TextField, Toggle } from '../../components/controls';
import { ConfirmInline } from '../../components/ConfirmInline';
import { LedPreview } from '../../components/LedPreview';
import { Sheet } from '../../components/Sheet';
import { Skeleton } from '../../components/misc';
import { IconClose, IconDown, IconPlus, IconUp } from '../../icons';
import { errorText, referrerText } from '../../lib/copy';
import { DURATION, moveItem, NAME_MAX, sameJson, uniqueId, type FieldError, type Page, type Playlist } from '../../lib/forms';
import { nameMaps, patchPlaylists, useLibrary } from '../../lib/library';
import { putPanel } from '../../lib/panel';
import { href } from '../../lib/router';
import { AppCtx, fieldMsg, unmatchedMsg, useUnitName } from '../../lib/store';

const list = href({ name: 'library', tab: 'playlists' });
const FIELDS = ['id', 'name', 'items', 'ha'];
/** Built-in Living Window playlist ids; a saved playlist must not take one. */
const RESERVED = ['lw-auto', 'lw-home', 'lw-night', 'lw-laundry', 'lw-ride'];

type FP = { saved: Playlist | null; pages: Page[]; existing: string[]; onSaved: () => void; onClose: () => void };
export function PlaylistForm({ saved: saved0, pages, existing, onSaved, onClose }: FP) {
  const st = useContext(AppCtx);
  const unit = useUnitName();
  const [saved, setSaved] = useState(saved0);
  const base: Playlist = saved ?? { id: 'new', name: '', items: [], ha: false };
  const [draft, setDraft] = useState<Playlist>(base);
  const [err, setErr] = useState<FieldError | null>(null);
  const [busy, setBusy] = useState('');
  const [open, setOpen] = useState(false);
  const [sel, setSel] = useState<string[]>([]);
  const byId = Object.fromEntries(pages.map((p) => [p.id, p]));
  const dirty = !saved || !sameJson(draft, saved);
  const e = (k: string) => (err ? fieldMsg(err, k) : undefined);
  const edit = (p: Partial<Playlist>) => { setDraft({ ...draft, ...p }); setErr(null); };
  const setDur = (i: number, v: string) => edit({ items: draft.items.map((it, j) => (j === i ? { ...it, duration_s: v === '' ? null : Number(v) } : it)) });

  function add() {
    edit({ items: [...draft.items, ...sel.map((page) => ({ page, duration_s: null }))] });
    setSel([]); setOpen(false);
  }

  async function save() {
    const name = draft.name.trim();
    if (!name) return setErr({ field: 'name', message: 'Enter a name.' });
    if (draft.items.length === 0) return setErr({ field: 'items', message: 'Add at least one page.' });
    if (draft.items.some((i) => i.duration_s != null && (!Number.isInteger(i.duration_s) || i.duration_s < DURATION.min || i.duration_s > DURATION.max))) {
      return setErr({ field: 'items', message: `Seconds must be ${DURATION.min}-${DURATION.max}.` });
    }
    const pl: Playlist = { ...draft, name, id: saved ? saved.id : uniqueId(name, [...existing, ...RESERVED, 'new']) };
    setBusy('save');
    const r = await client.PUT('/playlists/{id}', { params: { path: { id: pl.id } }, body: pl }).catch(() => null);
    setBusy('');
    if (r?.data) {
      const out = r.data;
      setSaved(out); setDraft(out); st.set({ toast: 'Playlist saved' });
      patchPlaylists((a) => (a.some((x) => x.id === out.id) ? a.map((x) => (x.id === out.id ? out : x)) : [...a, out]));
      onSaved();
      if (!saved) location.hash = href({ name: 'library', tab: 'playlists', id: out.id });
    } else if (r?.response.status === 422) setErr(r.error as FieldError);
    else st.set({ toast: errorText('page', r?.response.status ?? 'network', unit) });
  }

  async function del() {
    if (!saved) return;
    const r = await client.DELETE('/playlists/{id}', { params: { path: { id: saved.id } } }).catch(() => null);
    if (r && r.response.ok) { st.set({ toast: 'Playlist deleted' }); patchPlaylists((a) => a.filter((x) => x.id !== saved.id)); onSaved(); location.hash = list; return; }
    const refs = (r?.error as { referrers?: string[] } | undefined)?.referrers ?? [];
    st.set({ toast: errorText('delete', r?.response.status ?? 'network', unit, { referrers: referrerText(refs, nameMaps().playlists) }) });
  }

  const discard = () => { if (!saved) return onClose(); setDraft(saved); setErr(null); };
  const iconBtn = (label: string, icon: preact.JSX.Element, click: () => void, disabled = false) => (
    <button type="button" class="iconbtn" aria-label={label} title={label} disabled={disabled} onClick={click}>{icon}</button>
  );

  return (
    <div class="ped">
      <h1 class="title">{saved ? saved.name : 'New playlist'}</h1>
      <Group>
        <div class="pad">
          <TextField label="Name" value={draft.name} maxLength={NAME_MAX} error={e('name')} onInput={(ev) => edit({ name: ev.currentTarget.value })} />
          {saved && <p class="help">Id: {saved.id}</p>}
        </div>
      </Group>
      <Group>
        <Row label="Show in Home Assistant" secondary="Lists this playlist in Home Assistant's playlist select. Off keeps it web-only.">
          <Toggle label="Show in Home Assistant" checked={draft.ha ?? true} onChange={(ha) => edit({ ha })} />
        </Row>
      </Group>
      <h2 class="lhead sec">Pages</h2>
      <Group>
        {draft.items.length === 0 && <p class="help pad">No pages in this playlist yet.</p>}
        {draft.items.map((it, i) => {
          const pg = byId[it.page];
          return (
            <div key={`${i}-${it.page}`} class="row plitem">
              <div class="thumbw">{pg ? <LedPreview src={{ mode: 'page', page: pg }} size="thumb" names={nameMaps().pages} label={pg.name} /> : <div class="led led-thumb" />}</div>
              <span class="lbl">
                {pg ? <span>{pg.name}</span> : <span class="errmsg">Missing page</span>}
              </span>
              <input
                class="inp num"
                type="number"
                inputMode="numeric"
                min={DURATION.min}
                max={DURATION.max}
                aria-label={`Seconds for ${pg?.name ?? 'missing page'}`}
                placeholder={pg ? String(pg.duration_s ?? DURATION.def) : ''}
                value={it.duration_s ?? ''}
                onInput={(ev) => setDur(i, ev.currentTarget.value)}
              />
              {iconBtn('Move up', <IconUp />, () => edit({ items: moveItem(draft.items, i, -1) }), i === 0)}
              {iconBtn('Move down', <IconDown />, () => edit({ items: moveItem(draft.items, i, 1) }), i === draft.items.length - 1)}
              {iconBtn(`Remove ${pg?.name ?? 'missing page'}`, <IconClose />, () => edit({ items: draft.items.filter((_, j) => j !== i) }))}
            </div>
          );
        })}
      </Group>
      <div class="pad">
        {err && e('items') && <p class="errmsg">{e('items')}</p>}
        <p class="help">Blank seconds use the page's own duration.</p>
        <Button class="mt12" icon={<IconPlus />} onClick={() => setOpen(true)}>Add page</Button>
        {err && unmatchedMsg(err, FIELDS) && <p class="errmsg">{unmatchedMsg(err, FIELDS)}</p>}
        <Button kind="primary" block class="mt12" busy={busy === 'save'} disabled={!dirty} onClick={save}>Save</Button>
        {!dirty && <p class="help">No changes</p>}
        {saved && <Button block class="mt12" disabled={!!busy || dirty} reason="Save your changes first." onClick={() => void putPanel(st, { content: { type: 'playlist', id: saved.id } })}>Play now</Button>}
        {saved && <div class="mt12"><ConfirmInline label="Delete playlist" question="Delete this playlist?" confirmLabel="Delete" onConfirm={() => void del()} /></div>}
      </div>
      <Sheet open={open} onClose={() => { setOpen(false); setSel([]); }} title="Add pages">
        {pages.length === 0 && <p class="help">No pages yet. Create a page first.</p>}
        <div class="gb">
          {pages.map((p) => {
            const on = sel.includes(p.id);
            return (
              <label key={p.id} class="row">
                <input type="checkbox" checked={on} onChange={() => setSel(on ? sel.filter((x) => x !== p.id) : [...sel, p.id])} />
                <span class="lbl">{p.name}</span>
              </label>
            );
          })}
        </div>
        <Button kind="primary" block class="mt12" disabled={sel.length === 0} onClick={add}>{sel.length ? `Add ${sel.length}` : 'Add'}</Button>
      </Sheet>
      {saved && dirty && (
        <div class="unsaved" role="status">
          <span>Unsaved changes</span>
          <Button kind="primary" busy={busy === 'save'} onClick={save}>Save</Button>
          <Button onClick={discard}>Discard</Button>
        </div>
      )}
    </div>
  );
}

export function PlaylistEditor({ id }: { id: string }) {
  const lib = useLibrary(['pages', 'playlists']);
  if (!lib.pages || !lib.playlists) return lib.error ? <p class="help">Couldn't load playlists. <button type="button" class="btn ghost" onClick={lib.reload}>Retry</button></p> : <Skeleton rows={4} />;
  const cur = id === 'new' ? null : lib.playlists.find((p) => p.id === id);
  if (cur === undefined) return <p class="help">Playlist not found. <a href={list}>Back to playlists</a></p>;
  return <PlaylistForm key={id} saved={cur} pages={lib.pages} existing={lib.playlists.map((p) => p.id)} onSaved={lib.reload} onClose={() => { location.hash = list; }} />;
}
