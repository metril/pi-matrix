import { useContext, useEffect, useState } from 'preact/hooks';
import { client } from '../lib/api';
import { Button, Group, Row, Select, TextField, Toggle } from '../components/controls';
import { ColourPicker } from '../components/ColourPicker';
import { ConfirmInline } from '../components/ConfirmInline';
import { MediaPicker } from '../components/MediaPicker';
import { Sheet } from '../components/Sheet';
import { IconClose } from '../icons';
import { errorText } from '../lib/copy';
import { TS } from '../lib/format';
import { AppCtx, fieldMsg, unmatchedMsg, useApp, useOffline, useUnitName, type FieldError, type Rgb } from '../lib/store';
import type { components } from '../schema.d.ts';

type Info = components['schemas']['NotificationInfo'];

export const TEXT_MAX = 200;
export const DURATIONS = [5, 10, 30, 60] as const;
export const DEFAULT_DURATION = 10;

/** Message for an empty notification, else null. */
export function validateNotify(d: { text?: string | null; icon?: string | null; image?: string | null }): string | null {
  return d.text?.trim() || d.icon || d.image ? null : 'Add text, an icon or an image.';
}

const durLabel = (n: number) => (n === 60 ? `1${TS}min` : `${n}${TS}s`);
const FIELDS = ['text', 'icon', 'image'];

export function WaitingList({ items, onRemove, onClear, disabled }: { items: Info[]; onRemove: (id: number) => void; onClear: () => void; disabled?: boolean }) {
  return (
    <section class="wait" aria-label="Waiting">
      <div class="wait-h">
        <h3>{`Waiting (${items.length})`}</h3>
        {items.length > 0 && <ConfirmInline label="Clear all" question="Clear all messages?" confirmLabel="Clear all" onConfirm={onClear} />}
      </div>
      {items.length === 0 ? <p class="help">Nothing waiting.</p> : (
        <Group>
          {items.map((m) => {
            const label = m.notification.text?.trim() || (m.notification.image ? 'Image' : 'Icon');
            return (
              <Row
                key={m.id}
                label={label}
                secondary={m.shown_at != null ? 'Showing now' : 'Waiting'}
              >
                <button type="button" class="iconbtn" aria-label={`Remove ${label}`} title="Remove" disabled={disabled} onClick={() => onRemove(m.id)}><IconClose /></button>
              </Row>
            );
          })}
        </Group>
      )}
    </section>
  );
}

function Form() {
  const st = useContext(AppCtx);
  const unit = useUnitName();
  const offline = useOffline();
  const key = useApp((s) => `${s.full?.display.queued ?? 0}:${s.full?.display.notification ?? ''}`);
  const [text, setText] = useState('');
  const [icon, setIcon] = useState<string | null>(null);
  const [image, setImage] = useState<string | null>(null);
  const [color, setColor] = useState<Rgb>({ r: 255, g: 255, b: 255 });
  const [dur, setDur] = useState<number>(DEFAULT_DURATION);
  const [urgent, setUrgent] = useState(false);
  const [err, setErr] = useState<FieldError | null>(null);
  const [localErr, setLocalErr] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [items, setItems] = useState<Info[] | null>(null);
  const [rev, setRev] = useState(0);

  useEffect(() => {
    let live = true;
    client.GET('/notifications').then((r) => { if (live && r.data) setItems(r.data); }).catch(() => {});
    return () => { live = false; };
  }, [key, rev]);

  const e = (k: string) => (err ? fieldMsg(err, k) : undefined);

  async function send() {
    const bad = validateNotify({ text, icon, image });
    if (bad) return setLocalErr(bad);
    setBusy(true);
    const body: components['schemas']['Notification'] = { color, duration_s: dur, urgent };
    if (text.trim()) body.text = text.trim();
    if (icon) body.icon = icon;
    if (image) body.image = image;
    const r = await client.POST('/notifications', { body }).catch(() => null);
    setBusy(false);
    if (r?.response.status === 202) {
      st.set({ toast: 'Message sent' });
      setText(''); setUrgent(false); setIcon(null); setImage(null); setErr(null); setLocalErr(null);
      setRev((n) => n + 1);
    } else if (r?.response.status === 422) setErr(r.error as FieldError);
    else st.set({ toast: errorText('notify', r?.response.status ?? 'network', unit) });
  }

  const reload = () => setRev((n) => n + 1);
  const done = (r: { response: Response } | null) => {
    if (!r?.response.ok) st.set({ toast: errorText('generic', r?.response.status ?? 'network', unit) });
    reload();
  };
  const remove = (id: number) => void client.DELETE('/notifications/{id}', { params: { path: { id } } }).catch(() => null).then(done);
  const clear = () => void client.DELETE('/notifications').catch(() => null).then(done);
  const touch = () => { setErr(null); setLocalErr(null); };

  return (
    <div class="notify">
      <div class="pad">
        <TextField label="Text" value={text} maxLength={TEXT_MAX} helper={`${text.length}/${TEXT_MAX}`} error={e('text') ?? localErr ?? undefined} onInput={(ev) => { setText(ev.currentTarget.value); touch(); }} />
        <MediaPicker kind="icon" value={icon} error={e('icon')} onChange={(v) => { setIcon(v); touch(); }} />
        <MediaPicker kind="image" value={image} error={e('image')} onChange={(v) => { setImage(v); touch(); }} />
        <p class="fl">Colour</p>
        <ColourPicker value={color} onChange={setColor} />
        <p class="fl">Show for</p>
        <Select label="Show for" value={String(dur)} onChange={(e) => setDur(Number(e.currentTarget.value))}>{DURATIONS.map((n) => <option value={n}>{durLabel(n)}</option>)}</Select>
        <div class="flush">
          <Row label="Urgent" secondary="Shows now instead of waiting its turn.">
            <Toggle label="Urgent" checked={urgent} onChange={setUrgent} />
          </Row>
        </div>
        {err && unmatchedMsg(err, FIELDS) && <p class="errmsg">{unmatchedMsg(err, FIELDS)}</p>}
        <Button kind="primary" block busy={busy} disabled={offline} reason={offline ? `Waiting for ${unit}` : undefined} onClick={() => void send()}>Send</Button>
      </div>
      <div class="pad">
        <WaitingList items={items ?? []} onRemove={remove} onClear={clear} disabled={offline} />
      </div>
    </div>
  );
}

export function Notify({ open, onClose }: { open: boolean; onClose: () => void }) {
  const unit = useUnitName();
  return (
    <Sheet open={open} onClose={onClose} title={`Send message to ${unit}`}>
      <Form />
    </Sheet>
  );
}
