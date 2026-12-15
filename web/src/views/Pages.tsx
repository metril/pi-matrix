import { useEffect, useState } from 'preact/hooks';
import { client } from '../api';
import { emptyPage, isFieldError, limiter, newIdError, PAGE_TYPES, parsePoints, slugify, validatePage, withPoints, type Page, type PageType } from '../forms';
import { useFullState } from '../store';
import { useMedia } from './Media';
import { Img, Row, Unmatched, failMsg, hex, unhex, useBlobUrl } from './ui';

const thumbSlot = limiter(4);
const previewOf = async (p: Page, scale: number) =>
  (await client.POST('/preview', { params: { query: { scale } }, body: p, parseAs: 'blob' })).data as Blob | undefined;

function PageThumb({ p }: { p: Page }) {
  const src = useBlobUrl(() => thumbSlot(() => previewOf(p, 2)), JSON.stringify(p));
  return <Img src={src} alt={p.name} w={256} />;
}

type K = Record<string, unknown>;

function Editor({ init, isNew, rev, taken, onDone }: { init: Page; isNew: boolean; rev: number; taken: string[]; onDone: () => void }) {
  const [p, setP] = useState<Page>(init);
  const [err, setErr] = useState<unknown>();
  const [pts, setPts] = useState(init.type === 'graph' ? init.points.join(', ') : '');
  const [idTouched, setIdTouched] = useState(!isNew);
  const media = useMedia(rev);
  const set = (patch: K) => setP({ ...p, ...patch } as Page);
  const k = p as unknown as K;
  const inp = (e: Event) => (e.target as HTMLInputElement).value;
  const prev = useBlobUrl(async (alive) => {
    await new Promise((r) => setTimeout(r, 300));
    return !alive() || validatePage(p) ? undefined : previewOf(p, 4);
  }, JSON.stringify(p));
  const text = (label: string, name: string, area = false) => (
    <Row label={label} name={name} err={err}>
      {area
        ? <textarea rows={3} value={String(k[name] ?? '')} onInput={(e) => set({ [name]: inp(e) || null })} />
        : <input value={String(k[name] ?? '')} onInput={(e) => set({ [name]: inp(e) })} />}
    </Row>
  );
  const color = (label: string, name: string) => (
    <Row label={label} name={name} err={err}>
      <input type="color" value={hex(k[name] as never)} onInput={(e) => set({ [name]: unhex(inp(e)) })} />
    </Row>
  );
  const mediaSel = (label: string, name: string, optional: boolean) => (
    <Row label={label} name={name} err={err}>
      <select value={String(k[name] ?? '')} onChange={(e) => set({ [name]: inp(e) || (optional ? null : '') })}>
        <option value="">{optional ? 'None' : 'Choose media'}</option>
        {media.map((m) => <option key={m.id} value={m.id}>{m.name || m.id}</option>)}
      </select>
    </Row>
  );
  const check = (label: string, name: string) => (
    <Row label={label} name={name} err={err}>
      <input type="checkbox" checked={!!k[name]} onChange={(e) => set({ [name]: (e.target as HTMLInputElement).checked })} />
    </Row>
  );
  const save = async () => {
    const q = withPoints(p, pts);
    if (isFieldError(q)) return setErr(q);
    const bad = (isNew ? newIdError(q.id, taken) : null) ?? validatePage(q);
    if (bad) return setErr(bad);
    const r = await client.PUT('/pages/{id}', { params: { path: { id: q.id } }, body: q });
    setErr(r.response.ok ? undefined : r.error ?? { error: failMsg(r) });
    if (r.response.ok) onDone();
  };
  const names = ['id', 'name', 'duration_s', 'text', 'icon', 'label', 'value', 'unit', 'media', 'percent', 'color', 'bar', 'points', 'min', 'max', 'h24', 'seconds', 'date'];
  return (
    <section>
      <h2>{isNew ? 'New page' : `Edit ${init.name || init.id}`}</h2>
      {isNew && (
        <Row label="Type" name="type" err={err}>
          <select value={p.type} onChange={(e) => { const n = emptyPage(inp(e) as PageType); setP({ ...n, id: p.id, name: p.name }); setPts(''); }}>
            {PAGE_TYPES.map((t) => <option key={t} value={t}>{t}</option>)}
          </select>
        </Row>
      )}
      <Row label="Name" name="name" err={err}>
        <input value={p.name} onInput={(e) => { const name = inp(e); set(idTouched ? { name } : { name, id: slugify(name) }); }} />
      </Row>
      <Row label="Id" name="id" err={err}>
        <input value={p.id} disabled={!isNew} onInput={(e) => { setIdTouched(true); set({ id: inp(e) }); }} />
      </Row>
      <Row label="Duration (s)" name="duration_s" err={err}>
        <input type="number" min={1} max={3600} value={p.duration_s ?? 10} onInput={(e) => set({ duration_s: +inp(e) })} />
      </Row>
      {p.type === 'text' && <>{text('Text', 'text', true)}{color('Colour', 'color')}{mediaSel('Icon', 'icon', true)}</>}
      {p.type === 'value' && <>{text('Label', 'label')}{text('Value', 'value')}{text('Unit', 'unit')}{color('Colour', 'color')}{mediaSel('Icon', 'icon', true)}</>}
      {p.type === 'icon' && <>{mediaSel('Icon', 'icon', false)}{text('Text', 'text')}{color('Colour', 'color')}</>}
      {p.type === 'image' && mediaSel('Image', 'media', false)}
      {p.type === 'progress' && <>
        {text('Label', 'label')}
        <Row label={`Percent ${p.percent}`} name="percent" err={err}>
          <input type="range" min={0} max={100} value={p.percent} onInput={(e) => set({ percent: +inp(e) })} />
        </Row>
        {color('Text colour', 'color')}{color('Bar colour', 'bar')}
      </>}
      {p.type === 'graph' && <>
        {text('Label', 'label')}
        <Row label="Points (comma or space separated, max 128)" name="points" err={err}>
          <textarea rows={2} value={pts} onInput={(e) => {
            const t = inp(e);
            setPts(t);
            const v = parsePoints(t);
            if (isFieldError(v)) setErr(v); else { setErr(undefined); set({ points: v }); }
          }} />
        </Row>
        <Row label="Min (blank = auto)" name="min" err={err}>
          <input type="number" value={p.min ?? ''} onInput={(e) => set({ min: inp(e) === '' ? null : +inp(e) })} />
        </Row>
        <Row label="Max (blank = auto)" name="max" err={err}>
          <input type="number" value={p.max ?? ''} onInput={(e) => set({ max: inp(e) === '' ? null : +inp(e) })} />
        </Row>
        {color('Colour', 'color')}
      </>}
      {p.type === 'clock' && <>{check('24-hour', 'h24')}{check('Seconds', 'seconds')}{check('Date', 'date')}{color('Colour', 'color')}</>}
      <Img src={prev} alt="Preview" w={256} />
      <p>
        <button onClick={save}>Save</button> <button onClick={onDone}>Cancel</button>
      </p>
      <Unmatched err={err} names={names} />
    </section>
  );
}

export function Pages() {
  const s = useFullState();
  const rev = s?.library_revision ?? 0;
  const [list, setList] = useState<Page[]>([]);
  const [edit, setEdit] = useState<{ p: Page; isNew: boolean } | null>(null);
  const [msg, setMsg] = useState('');
  const load = () =>
    client.GET('/pages').then((r) => setList((r.data as Page[] | undefined) ?? []), () => setMsg('Could not load pages.'));
  useEffect(() => { load(); }, [rev]);
  const del = async (p: Page) => {
    if (!confirm(`Delete ${p.name || p.id}?`)) return;
    const r = await client.DELETE('/pages/{id}', { params: { path: { id: p.id } } });
    setMsg(r.response.ok ? 'Deleted.' : failMsg(r));
    if (r.response.ok) load();
  };
  const show = async (p: Page) => {
    if (!s) return;
    const r = await client.PUT('/panel', { body: { ...s.panel, content: { type: 'page', id: p.id } } });
    setMsg(r.response.ok ? `Showing ${p.name || p.id}.` : failMsg(r));
  };
  if (edit) return <Editor init={edit.p} isNew={edit.isNew} rev={rev} taken={list.map((x) => x.id)} onDone={() => { setEdit(null); load(); }} />;
  return (
    <section>
      <h2>Pages ({list.length})</h2>
      <button onClick={() => setEdit({ p: emptyPage('text'), isNew: true })}>New page</button>
      <p role="status" class={msg.startsWith('In use') ? 'err' : ''}>{msg}</p>
      {list.map((p) => (
        <div key={p.id} style="margin:.5em 0">
          <PageThumb p={p} />
          <div>
            <b>{p.name || p.id}</b> ({p.type}, {p.duration_s ?? 10} s){' '}
            <button onClick={() => show(p)}>Show on panel</button>{' '}
            <button onClick={() => setEdit({ p, isNew: false })}>Edit</button>{' '}
            <button onClick={() => del(p)}>Delete</button>
          </div>
        </div>
      ))}
    </section>
  );
}
