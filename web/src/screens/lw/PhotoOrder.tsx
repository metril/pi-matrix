import { Button, Group, Toggle } from '../../components/controls';
import { MediaPicker, Thumb } from '../../components/MediaPicker';
import { useReorder } from '../../components/Reorder';
import { IconClose } from '../../icons';
import { useLibrary } from '../../lib/library';
import { useLw, type LwSettings } from '../../lib/lw';

type P = { lw: LwSettings; setLw: (v: LwSettings) => void; unit: string };
type Pic = LwSettings['gallery_order'][number];
const MAX_ROWS = 200;

export function PhotoOrder({ lw, setLw, unit }: P) {
  const { put, err } = useLw(setLw, unit);
  const media = useLibrary(['media']).media;
  const { items, values, edit, list, dragging, grip } = useReorder<Pic>(lw.gallery_order, (gallery_order) => put({ gallery_order }), (x) => `${x.kind}:${x.id ?? ''}`);
  const full = items.length >= MAX_ROWS;
  const add = (row: Pic) => edit([...values(), row], true);
  return (
    <Group title="Photo order" footer="One row shows each turn. Rows with nothing to show are skipped.">
      <div ref={list}>
        {items.map(({ key, v: x }) => {
          const mosaic = x.kind === 'mosaic';
          const name = mosaic ? 'Mosaic' : media?.find((m) => m.id === x.id)?.name ?? x.id!;
          return (
            <div key={key} data-key={key} class={`row loopr${x.enabled ? '' : ' off'}${dragging === key ? ' dragging' : ''}`}>
              {grip(key, name)}
              <span class="pthumb">{mosaic ? <span class="led led-thumb" /> : <Thumb id={x.id!} name={name} />}</span>
              <span class="lbl">
                <span class="hl">{name}</span>
                <span class="sec">{mosaic ? 'Newest photo from Mosaic' : 'Device photo'}</span>
              </span>
              <button type="button" class="iconbtn" aria-label={`Remove ${name}`} title="Remove" disabled={mosaic && items.length === 1} onClick={() => edit(values().filter((v) => v !== x), true)}><IconClose /></button>
              <Toggle label={name} checked={x.enabled} onChange={(enabled) => edit(values().map((v) => (v === x ? { ...v, enabled } : v)), true)} />
            </div>
          );
        })}
      </div>
      <div class="pad acts">
        <MediaPicker kind="image" add="Add photo" disabled={full} value={null} onChange={(id) => id && add({ kind: 'media', id, enabled: true })} />
        <Button disabled={full} onClick={() => add({ kind: 'mosaic', enabled: true })}>Add Mosaic</Button>
      </div>
      {err && <p class="errmsg vwarn" role="alert">{err}</p>}
    </Group>
  );
}
