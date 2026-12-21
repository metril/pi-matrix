import { useContext, useEffect, useRef, useState } from 'preact/hooks';
import { Button } from '../../components/controls';
import { LedPreview } from '../../components/LedPreview';
import { EmptyState, QuotaBar, Skeleton } from '../../components/misc';
import { Sheet } from '../../components/Sheet';
import { ConfirmInline } from '../../components/ConfirmInline';
import { IconImage, IconUpload } from '../../icons';
import { client } from '../../lib/api';
import { errorText } from '../../lib/copy';
import { nameMaps, patchMedia, useLibrary, type MediaInfo } from '../../lib/library';
import { blobs, fetchBlob, mediaReferrers, preflight, uploadErrorText, uploadFile } from '../../lib/media';
import { AppCtx, useApp, useUnitName } from '../../lib/store';

async function refreshCaps(st: { set: (p: object) => void }) {
  const r = await client.GET('/capabilities').catch(() => null);
  if (r?.data) st.set({ caps: r.data });
}

const mbr = (n: number) => `${Math.round(n / 1048576)} MB`;
const mb = (n: number) => `${(n / 1048576).toFixed(1).replace(/\.0$/, '')} MB`;

function Tile({ m, onOpen }: { m: MediaInfo; onOpen: () => void }) {
  const ref = useRef<HTMLButtonElement>(null);
  const [blob, setBlob] = useState<Blob | null>(blobs.get(m.id) ?? null);
  useEffect(() => {
    let live = true;
    const el = ref.current;
    if (blob || !el) return;
    const go = () => void fetchBlob(m.id).then((b) => live && b && setBlob(b));
    if (typeof IntersectionObserver !== 'function') { go(); return () => { live = false; }; }
    const io = new IntersectionObserver((es) => { if (es.some((e) => e.isIntersecting)) { io.disconnect(); go(); } });
    io.observe(el);
    return () => { live = false; io.disconnect(); };
  }, [m.id]);
  const [url, setUrl] = useState('');
  useEffect(() => {
    if (!blob) return;
    const u = URL.createObjectURL(blob);
    setUrl(u);
    return () => URL.revokeObjectURL(u);
  }, [blob]);
  return (
    <div class="mtile">
      <button ref={ref} type="button" class="mimg" aria-label={`${m.name}, details`} onClick={onOpen}>
        {url ? <img class="mpx" src={url} alt="" /> : <span class="mpx" />}
        {(m.animated || m.temporary) && <span class="chip">{m.temporary ? 'Temporary' : 'GIF'}</span>}
      </button>
      <span class="mname">{m.name}</span>
    </div>
  );
}

function Detail({ m, onClose }: { m: MediaInfo; onClose: () => void }) {
  const st = useContext(AppCtx);
  const unit = useUnitName();
  const [blob, setBlob] = useState<Blob | null>(blobs.get(m.id) ?? null);
  useEffect(() => { let l = true; if (!blob) void fetchBlob(m.id).then((b) => l && b && setBlob(b)); return () => { l = false; }; }, [m.id]);

  async function show() {
    const r = await client.POST('/notifications', { body: { image: m.id, duration_s: 10 } }).catch(() => null);
    st.set({ toast: r?.response.ok ? 'Showing on the panels' : errorText('notify', r?.response.status ?? 'network', unit) });
  }
  async function del() {
    const r = await client.DELETE('/media/{id}', { params: { path: { id: m.id } } }).catch(() => null);
    if (r?.response.ok) {
      blobs.delete(m.id);
      patchMedia((a) => a.filter((x) => x.id !== m.id));
      st.set({ toast: 'Image deleted' });
      void refreshCaps(st);
      onClose();
      return;
    }
    const refs = (r?.error as { referrers?: string[] } | undefined)?.referrers ?? [];
    st.set({ toast: errorText('delete', r?.response.status ?? 'network', unit, { referrers: mediaReferrers(refs, nameMaps().pages) }) });
  }
  return (
    <>
      {blob ? <LedPreview src={{ mode: 'blob', blob }} label={m.name} /> : <div class="led led-hero" />}
      <dl class="meta">
        <dt>Name</dt><dd>{m.name}</dd>
        <dt>Size</dt><dd>{m.width}×{m.height} px</dd>
        <dt>Frames</dt><dd>{m.frames}</dd>
        <dt>File</dt><dd>{mb(m.bytes)}</dd>
      </dl>
      <div class="pickrow mt12">
        <Button kind="primary" onClick={() => void show()}>Show now</Button>
        <ConfirmInline label="Delete" question={`Delete ${m.name}?`} confirmLabel="Delete image" onConfirm={() => void del()} />
      </div>
    </>
  );
}

type Row = { key: number; name: string; p: number; err?: string };
let seq = 0;

export function Media() {
  const st = useContext(AppCtx);
  const lib = useLibrary(['media', 'pages', 'playlists']);
  const caps = useApp((s) => s.caps);
  const host = useApp((s) => s.health?.hostname);
  const [rows, setRows] = useState<Row[]>([]);
  const gone = useRef(false);
  const ab = useRef<{ x?: XMLHttpRequest }>({});
  useEffect(() => () => { gone.current = true; ab.current.x?.abort(); }, []);
  const [sel, setSel] = useState<string | null>(null);
  const items = lib.media;
  const cur = items?.find((m) => m.id === sel);
  const limit = caps?.limits.upload_bytes ?? 4 * 1024 * 1024;
  const accept = caps?.content_types.join(',') ?? 'image/png,image/gif,image/jpeg';
  const set = (key: number, f: (r: Row) => Row) => !gone.current && setRows((a) => a.map((r) => (r.key === key ? f(r) : r)));

  async function upload(files: File[]) {
    for (const f of files) {
      const bad = preflight(f, limit);
      const key = ++seq;
      if (bad) { if (!gone.current) setRows((a) => [...a, { key, name: f.name, p: 0, err: bad }]); continue; }
      if (gone.current) return;
      setRows((a) => [...a, { key, name: f.name, p: 0 }]);
      const r = await uploadFile(f, (p) => set(key, (x) => ({ ...x, p })), ab.current);
      if (gone.current) return;
      const info = r.body as MediaInfo | null;
      if (r.status >= 200 && r.status < 300 && info?.id) {
        patchMedia((a) => [...a.filter((x) => x.id !== info.id), info]);
        setRows((a) => a.filter((x) => x.key !== key));
        void refreshCaps(st);
      } else {
        set(key, (x) => ({ ...x, err: r.status === 0 ? errorText('media', 'network', host || 'this unit') : uploadErrorText(r.status, host) }));
      }
    }
  }

  const input = (cls: string, label: string) => (
    <label class={`btn ${cls}`}>
      <IconUpload />{label}
      <input class="vh" type="file" multiple accept={accept} onChange={(e) => { const fs = Array.from(e.currentTarget.files ?? []); e.currentTarget.value = ''; if (fs.length) void upload(fs); }} />
    </label>
  );

  return (
    <div class="pad">
      <div class="lhead">
        <h1 class="title">Media</h1>
        {input('pri', 'Upload')}
      </div>
      {caps && (caps.media_used.free_bytes != null
        ? <QuotaBar used={caps.media_used.bytes} total={caps.media_used.bytes + caps.media_used.free_bytes} label={`${mbr(caps.media_used.bytes)} used \u00b7 ${mbr(caps.media_used.free_bytes)} free`} />
        : <p class="help">{mbr(caps.media_used.bytes)} used</p>)}
      {rows.map((r) => (
        <div key={r.key} class="uprow">
          <span class="mname">{r.name}</span>
          {r.err ? <><span class="errmsg">{r.err}</span><button type="button" class="btn ghost" onClick={() => setRows((a) => a.filter((x) => x.key !== r.key))}>Dismiss</button></>
            : <progress max={1} value={r.p} aria-label={`Uploading ${r.name}`} />}
        </div>
      ))}
      {lib.error && !items && <p class="help">Couldn't load media. <button type="button" class="btn ghost" onClick={lib.reload}>Retry</button></p>}
      {!items && !lib.error && <Skeleton rows={3} />}
      {items?.length === 0 && (
        <EmptyState icon={<IconImage />} text="No images yet. Upload PNG, JPEG or GIF files; 128x64 fills both panels." action={input('sec', 'Upload')} />
      )}
      <div class="mgrid mg">
        {items?.map((m) => <Tile key={m.id} m={m} onOpen={() => setSel(m.id)} />)}
      </div>
      <Sheet open={!!cur} onClose={() => setSel(null)} title={cur?.name ?? 'Image'}>
        {cur && <Detail m={cur} onClose={() => setSel(null)} />}
      </Sheet>
    </div>
  );
}
