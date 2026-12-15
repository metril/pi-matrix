import { useEffect, useState } from 'preact/hooks';
import { client } from '../api';
import { uploadError } from '../forms';
import { useFullState } from '../store';
import type { components } from '../schema.d.ts';
import { Img, failMsg, useBlobUrl } from './ui';

type Info = components['schemas']['MediaInfo'];
type Caps = components['schemas']['Capabilities'];

export function MediaThumb({ id, w }: { id: string; w?: number }) {
  const src = useBlobUrl(async () => (await client.GET('/media/{id}', { params: { path: { id } }, parseAs: 'blob' })).data as Blob | undefined, id);
  return <Img src={src} alt={id} w={w} />;
}

export function useMedia(rev: number): Info[] {
  const [m, setM] = useState<Info[]>([]);
  useEffect(() => {
    client.GET('/media').then((r) => setM(r.data ?? []), () => undefined);
  }, [rev]);
  return m;
}

export function Media() {
  const rev = useFullState()?.library_revision ?? 0;
  const [list, setList] = useState<Info[]>([]);
  const [caps, setCaps] = useState<Caps>();
  const [msg, setMsg] = useState('');
  const [temp, setTemp] = useState(false);
  const load = () => {
    client.GET('/media').then((r) => setList(r.data ?? []), () => setMsg('Could not load media.'));
    client.GET('/capabilities').then((r) => setCaps(r.data), () => undefined);
  };
  useEffect(load, [rev]);
  const upload = async (e: Event) => {
    const inp = e.target as HTMLInputElement;
    const f = inp.files?.[0];
    inp.value = '';
    if (!f) return;
    const tooBig = uploadError(f.size);
    if (tooBig) return setMsg(tooBig);
    setMsg('Uploading');
    try {
      const r = await client.POST('/media', {
        params: { query: { name: [...f.name].slice(0, 64).join(''), temporary: temp } },
        body: f as unknown as number[],
        bodySerializer: (b) => b as unknown as BodyInit,
        headers: { 'Content-Type': 'application/octet-stream' },
      });
      setMsg(r.response.ok ? 'Uploaded.' : failMsg(r));
      if (r.response.ok) load();
    } catch {
      setMsg('Upload failed.');
    }
  };
  const del = async (m: Info) => {
    if (!confirm(`Delete ${m.name || m.id}?`)) return;
    const r = await client.DELETE('/media/{id}', { params: { path: { id: m.id } } });
    setMsg(r.response.ok ? 'Deleted.' : failMsg(r));
    if (r.response.ok) load();
  };
  const mb = (b: number) => (b / 1048576).toFixed(1);
  return (
    <div>
      <section>
        <h2>Media</h2>
        {caps && (
          <p>
            {caps.media_used.items} / {caps.limits.media_items} items, {mb(caps.media_used.bytes)} / {mb(caps.limits.media_bytes)} MiB
          </p>
        )}
        <label>Upload PNG, JPEG or GIF (max 4 MiB)<input type="file" accept="image/png,image/jpeg,image/gif" onChange={upload} /></label>
        <label><input type="checkbox" checked={temp} onChange={(e) => setTemp((e.target as HTMLInputElement).checked)} /> Temporary (memory only, lost on reboot)</label>
        <p role="status" class={msg.startsWith('In use') || msg.includes('full') || msg.includes('Too') ? 'err' : ''}>{msg}</p>
      </section>
      <section class="grid">
        {list.map((m) => (
          <figure key={m.id} style="display:inline-block;margin:.5em;vertical-align:top">
            <MediaThumb id={m.id} w={96} />
            <figcaption>
              {m.name || m.id}{m.temporary ? ' (temp)' : ''}<br />
              {m.width}x{m.height}{m.animated ? `, ${m.frames} frames` : ''}, {(m.bytes / 1024).toFixed(0)} KiB<br />
              <button onClick={() => del(m)}>Delete</button>
            </figcaption>
          </figure>
        ))}
        {list.length === 0 && <p>No media.</p>}
      </section>
    </div>
  );
}
