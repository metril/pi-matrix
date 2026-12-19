import { useContext, useEffect, useState } from 'preact/hooks';
import { client } from '../../lib/api';
import { Button, Group, Row, Select, Slider, TextField, Textarea, Toggle } from '../../components/controls';
import { ColourPicker } from '../../components/ColourPicker';
import { ConfirmInline } from '../../components/ConfirmInline';
import { LedPreview } from '../../components/LedPreview';
import { MediaPicker } from '../../components/MediaPicker';
import { Skeleton } from '../../components/misc';
import { errorText, referrerText } from '../../lib/copy';
import { DURATION, emptyPage, isFieldError, NAME_MAX, PAGE_TYPES, samePage, uniqueId, validatePage, withPoints, type FieldError, type Page, type PageType } from '../../lib/forms';
import { fetchPage, nameMaps, patchPages, useLibrary } from '../../lib/library';
import { putPanel } from '../../lib/panel';
import { href } from '../../lib/router';
import { AppCtx, fieldMsg, unmatchedMsg, useUnitName } from '../../lib/store';

type D = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any
const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);
const FIELDS = ['id', 'name', 'duration_s', 'text', 'label', 'value', 'unit', 'icon', 'media', 'percent', 'points', 'min', 'max', 'color', 'bar'];
const CLOCK = { h24: '24-hour', seconds: 'Show seconds', date: 'Show date' };
const list = href({ name: 'library', tab: 'pages' });

type FP = { saved: Page | null; existing: string[]; onSaved: () => void; onClose: () => void };
export function PageForm({ saved: saved0, existing, onSaved, onClose }: FP) {
  const st = useContext(AppCtx);
  const unit = useUnitName();
  const [saved, setSaved] = useState(saved0);
  const base: Page = saved ?? { ...emptyPage('text'), name: '' };
  const [draft, setDraft] = useState<Page>(base);
  const [pts, setPts] = useState(base.type === 'graph' ? base.points.join(', ') : '');
  const [err, setErr] = useState<FieldError | null>(null);
  const [busy, setBusy] = useState('');
  const d = draft as D;
  const eff = withPoints(draft, pts);
  const page = isFieldError(eff) ? draft : eff;
  const dirty = !saved || isFieldError(eff) || !samePage(page, saved);
  const set = (patch: D) => { setDraft({ ...draft, ...patch } as Page); setErr(null); };
  const e = (k: string) => (err ? fieldMsg(err, k) : undefined);

  const text = (k: string, label: string, max: number, helper?: string, nullable = false) => (
    <TextField label={label} helper={helper} value={d[k] ?? ''} maxLength={max} error={e(k)} onInput={(ev) => set({ [k]: nullable && !ev.currentTarget.value ? null : ev.currentTarget.value })} />
  );
  const num = (k: string, label: string) => (
    <TextField label={label} type="number" inputMode="decimal" helper="Blank = auto" value={d[k] ?? ''} error={e(k)} onInput={(ev) => set({ [k]: ev.currentTarget.value === '' ? null : Number(ev.currentTarget.value) })} />
  );
  const colour = (k: string, label: string) => (<><p class="fl">{label}</p><ColourPicker value={d[k]} onChange={(c) => set({ [k]: c })} /></>);
  const media = (k: string, kind: 'icon' | 'image') => <MediaPicker kind={kind} value={d[k]} error={e(k)} onChange={(v) => set({ [k]: kind === 'image' ? v ?? '' : v })} />;

  async function save() {
    const out = withPoints(draft, pts);
    if (isFieldError(out)) return setErr(out);
    const p: Page = { ...out, name: out.name.trim() };
    if (!p.name) return setErr({ field: 'name', message: 'Enter a name.' });
    if (!saved) p.id = uniqueId(p.name, [...existing, 'new']);
    const bad = validatePage(p);
    if (bad) return setErr(bad);
    setBusy('save');
    const r = await client.PUT('/pages/{id}', { params: { path: { id: p.id } }, body: p }).catch(() => null);
    setBusy('');
    if (r?.data) {
      setSaved(r.data); setDraft(r.data); st.set({ toast: 'Page saved' });
      const pg = r.data;
      patchPages((a) => (a.some((x) => x.id === pg.id) ? a.map((x) => (x.id === pg.id ? pg : x)) : [...a, pg]));
      onSaved();
      if (!saved) location.hash = href({ name: 'library', tab: 'pages', id: r.data.id });
    } else if (r?.response.status === 422) setErr(r.error as FieldError);
    else st.set({ toast: errorText('page', r?.response.status ?? 'network', unit) });
  }

  async function del() {
    if (!saved) return;
    const r = await client.DELETE('/pages/{id}', { params: { path: { id: saved.id } } }).catch(() => null);
    if (r && r.response.ok) { st.set({ toast: 'Page deleted' }); patchPages((a) => a.filter((x) => x.id !== saved.id)); onSaved(); location.hash = list; return; }
    const refs = (r?.error as { referrers?: string[] } | undefined)?.referrers ?? [];
    const names = nameMaps().playlists;
    st.set({ toast: errorText('delete', r?.response.status ?? 'network', unit, { referrers: referrerText(refs, names) }) });
  }

  const discard = () => { if (!saved) return onClose(); setDraft(saved); setPts(saved.type === 'graph' ? saved.points.join(', ') : ''); setErr(null); };
  const count = (() => { const v = isFieldError(eff) ? null : eff; return v?.type === 'graph' ? v.points.length : 0; })();

  return (
    <div class="ped">
      <h1 class="title">{saved ? saved.name : 'New page'}</h1>
      <LedPreview src={{ mode: 'page', page }} names={nameMaps().pages} label="Page preview" />
      <Group>
        <div class="pad">
          {!saved && (
            <Select label="Type" value={draft.type} onChange={(ev) => { const t = ev.currentTarget.value as PageType; setDraft({ ...emptyPage(t), name: draft.name, duration_s: draft.duration_s }); setPts(''); }}>
              {PAGE_TYPES.map((t) => <option key={t} value={t}>{cap(t)}</option>)}
            </Select>
          )}
          {text('name', 'Name', NAME_MAX)}
          {saved && <p class="help">Id: {saved.id}</p>}
          {draft.type === 'text' && <>{text('text', 'Text', 200)}{colour('color', 'Colour')}{media('icon', 'icon')}</>}
          {draft.type === 'value' && <>{text('label', 'Label', 32)}{text('value', 'Value', 16, 'Home Assistant can update the value live.')}{text('unit', 'Unit', 8)}{colour('color', 'Colour')}{media('icon', 'icon')}</>}
          {draft.type === 'icon' && <>{media('icon', 'icon')}{text('text', 'Text', 64, undefined, true)}{colour('color', 'Colour')}</>}
          {draft.type === 'image' && media('media', 'image')}
          {draft.type === 'progress' && (
            <>
              {text('label', 'Label', 32)}
              <Slider label="Percent" unit="%" min={0} max={100} value={d.percent} onInput={(v) => set({ percent: v })} onCommit={() => {}} />
              <TextField label="Percent (0-100)" type="number" inputMode="decimal" min={0} max={100} value={d.percent} error={e('percent')} onInput={(ev) => { const n = ev.currentTarget.value.trim() === '' ? NaN : Number(ev.currentTarget.value); if (Number.isFinite(n)) set({ percent: Math.min(100, Math.max(0, n)) }); }} />
              {colour('color', 'Text colour')}
              {colour('bar', 'Bar colour')}
            </>
          )}
          {draft.type === 'graph' && (
            <>
              {text('label', 'Label', 32)}
              <Textarea label="Points" helper={`${count} points`} error={e('points')} value={pts} placeholder="12, 14.5, 13" onInput={(ev) => { setPts(ev.currentTarget.value); setErr(null); }} />
              {num('min', 'Min')}
              {num('max', 'Max')}
              {colour('color', 'Colour')}
            </>
          )}
          {draft.type === 'clock' && (
            <>
              {(['h24', 'seconds', 'date'] as const).map((k) => (
                <Row key={k} label={CLOCK[k]}>
                  <Toggle label={CLOCK[k]} checked={d[k]} onChange={(v) => set({ [k]: v })} />
                </Row>
              ))}
              {colour('color', 'Colour')}
            </>
          )}
          <TextField label="Show for (seconds)" type="number" inputMode="numeric" min={DURATION.min} max={DURATION.max} value={draft.duration_s ?? DURATION.def} error={e('duration_s')} onInput={(ev) => set({ duration_s: Number(ev.currentTarget.value) })} />
          {err && unmatchedMsg(err, FIELDS) && <p class="errmsg">{unmatchedMsg(err, FIELDS)}</p>}
        </div>
      </Group>
      <div class="pad">
        <Button kind="primary" block busy={busy === 'save'} disabled={!dirty} onClick={save}>Save</Button>
        {!dirty && <p class="help">No changes</p>}
        {saved && <Button block class="mt12" disabled={!!busy} onClick={() => void putPanel(st, { content: { type: 'page', id: saved.id } })}>Show now</Button>}
        {saved && <div class="mt12"><ConfirmInline label="Delete page" question="Delete this page?" confirmLabel="Delete" onConfirm={() => void del()} /></div>}
      </div>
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

export function PageEditor({ id }: { id: string }) {
  const lib = useLibrary(['pages', 'playlists']);
  // The list is cached per library revision and live data patches do not bump it, so the
  // page itself is read fresh when the editor opens (falling back to the list's copy).
  const [fresh, setFresh] = useState<{ id: string; page: Page | undefined } | null>(null);
  useEffect(() => {
    if (id === 'new') return;
    let live = true;
    void fetchPage(id).then((page) => { if (live) setFresh({ id, page }); });
    return () => { live = false; };
  }, [id]);
  if (!lib.pages) return lib.error ? <p class="help">Couldn't load pages. <button type="button" class="btn ghost" onClick={lib.reload}>Retry</button></p> : <Skeleton rows={4} />;
  const existing = lib.pages.map((p) => p.id);
  const listed = id === 'new' ? null : lib.pages.find((p) => p.id === id);
  if (listed && fresh?.id !== id) return <Skeleton rows={4} />;
  const cur = listed && fresh?.page ? fresh.page : listed;
  if (cur === undefined) return <p class="help">Page not found. <a href={list}>Back to pages</a></p>;
  return <PageForm key={id} saved={cur} existing={existing} onSaved={lib.reload} onClose={() => { location.hash = list; }} />;
}
