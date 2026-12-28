import { useEffect, useState } from 'preact/hooks';
import { useContext } from 'preact/hooks';
import { client } from '../lib/api';
import { errorText } from '../lib/copy';
import { uploadError } from '../lib/forms';
import { blobs, fetchBlob } from '../lib/media';
import { useLibrary } from '../lib/library';
import { AppCtx, useUnitName } from '../lib/store';
import { Button } from './controls';
import { LedPreview } from './LedPreview';
import { Sheet } from './Sheet';
import { Skeleton } from './misc';

export function Thumb({ id, name }: { id: string; name: string }) {
  const [blob, setBlob] = useState<Blob | null>(blobs.get(id) ?? null);
  useEffect(() => {
    let live = true;
    if (!blobs.has(id)) void fetchBlob(id).then((b) => live && b && setBlob(b));
    return () => { live = false; };
  }, [id]);
  return blob ? <LedPreview src={{ mode: 'blob', blob }} size="thumb" label={name} /> : <div class="led led-thumb" />;
}

type P = { kind: 'icon' | 'image'; value: string | null | undefined; onChange: (v: string | null) => void; label?: string; error?: string; add?: string; disabled?: boolean };
/** With `add`, only a button of that name: each pick is one more item, from stored media. */
export function MediaPicker({ kind, value, onChange, label, error, add, disabled }: P) {
  const st = useContext(AppCtx);
  const unit = useUnitName();
  const lib = useLibrary(['media']);
  const [open, setOpen] = useState(false);
  const [busy, setBusy] = useState(false);
  const title = label ?? (kind === 'icon' ? 'Icon' : 'Image');
  const cur = lib.media?.find((m) => m.id === value);
  const pick = (v: string | null) => { onChange(v); setOpen(false); };

  async function upload(f: File) {
    const big = uploadError(f.size);
    if (big) { st.set({ toast: big }); return; }
    setBusy(true);
    try {
      const r = await client.POST('/media', {
        params: { query: { name: f.name.replace(/\.[^.]*$/, '').slice(0, 64) } },
        body: f as never,
        bodySerializer: (b: unknown) => b as BodyInit,
        headers: { 'Content-Type': 'application/octet-stream' },
      });
      if (r.data) { lib.reload(); pick(r.data.id); } else st.set({ toast: errorText('media', r.response.status, unit) });
    } catch {
      st.set({ toast: errorText('media', 'network', unit) });
    }
    setBusy(false);
  }

  const media = add ? lib.media?.filter((m) => !m.temporary) : lib.media;
  return (
    <div class={add ? undefined : `field${error ? ' err' : ''}`}>
      {add ? <Button disabled={disabled} onClick={() => setOpen(true)}>{add}</Button> : (
        <>
          <span class="fl">{title}</span>
          <div class="pickrow">
            <Button onClick={() => setOpen(true)}>{value ? `Change (${cur?.name ?? value})` : `Choose ${kind}`}</Button>
            {value && <Button kind="secondary" onClick={() => onChange(null)}>Remove</Button>}
          </div>
          {error && <p class="errmsg">{error}</p>}
        </>
      )}
      <Sheet open={open} onClose={() => setOpen(false)} title={`Choose ${kind}`}>
        {lib.error && <p class="help">Couldn't load media. <button type="button" class="btn ghost" onClick={lib.reload}>Retry</button></p>}
        {!media && !lib.error && <Skeleton rows={3} />}
        {media?.length === 0 && <p class="help">No images yet. Upload PNG, JPEG or GIF files; 128x64 fills both panels.</p>}
        <div class="mgrid">
          {media?.map((m) => (
            <div key={m.id} class={`mtile${m.id === value ? ' sel' : ''}`}>
              <Thumb id={m.id} name={m.name} />
              <button type="button" class="btn ghost" onClick={() => pick(m.id)}>{m.name}</button>
            </div>
          ))}
        </div>
        <label class="btn pri block mt12">
          {busy ? 'Uploading' : 'Upload new'}
          <input class="vh" type="file" accept="image/png,image/gif,image/jpeg" disabled={busy} onChange={(e) => { const f = e.currentTarget.files?.[0]; e.currentTarget.value = ''; if (f) void upload(f); }} />
        </label>
      </Sheet>
    </div>
  );
}
