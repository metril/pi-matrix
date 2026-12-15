import { useEffect, useState } from 'preact/hooks';
import { client } from '../api';
import { useFullState } from '../store';
import type { components } from '../schema.d.ts';
import { useMedia } from './Media';
import { Row, Unmatched, failMsg, hex, unhex } from './ui';

type Info = components['schemas']['NotificationInfo'];

export function Notify() {
  const rev = useFullState()?.library_revision ?? 0;
  const media = useMedia(rev);
  const [text, setText] = useState('');
  const [color, setColor] = useState('#ffffff');
  const [icon, setIcon] = useState('');
  const [dur, setDur] = useState(10);
  const [urgent, setUrgent] = useState(false);
  const [err, setErr] = useState<unknown>();
  const [msg, setMsg] = useState('');
  const [q, setQ] = useState<Info[]>([]);
  const load = () => client.GET('/notifications').then((r) => setQ(r.data ?? []), () => undefined);
  useEffect(() => {
    load();
    const t = setInterval(load, 2000);
    return () => clearInterval(t);
  }, []);
  const send = async () => {
    const r = await client.POST('/notifications', {
      body: { text: text || null, color: unhex(color), icon: icon || null, duration_s: dur, urgent },
    });
    setErr(r.error);
    setMsg(r.response.ok ? 'Sent.' : r.response.status === 422 ? '' : failMsg(r));
    load();
  };
  const dismiss = async (id: number) => {
    await client.DELETE('/notifications/{id}', { params: { path: { id } } });
    load();
  };
  const clear = async () => {
    await client.DELETE('/notifications');
    load();
  };
  return (
    <div>
      <section>
        <h2>Send notification</h2>
        <Row label="Text" name="text" err={err}>
          <input value={text} maxLength={200} onInput={(e) => setText((e.target as HTMLInputElement).value)} />
        </Row>
        <Row label="Colour" name="color" err={err}>
          <input type="color" value={color} onInput={(e) => setColor((e.target as HTMLInputElement).value)} />
        </Row>
        <Row label="Icon" name="icon" err={err}>
          <select value={icon} onChange={(e) => setIcon((e.target as HTMLSelectElement).value)}>
            <option value="">None</option>
            {media.map((m) => <option key={m.id} value={m.id}>{m.name || m.id}</option>)}
          </select>
        </Row>
        <Row label="Duration (s)" name="duration_s" err={err}>
          <input type="number" min={1} max={3600} value={dur} onInput={(e) => setDur(+(e.target as HTMLInputElement).value)} />
        </Row>
        <Row label="Urgent (jumps the queue)" name="urgent" err={err}>
          <input type="checkbox" checked={urgent} onChange={(e) => setUrgent((e.target as HTMLInputElement).checked)} />
        </Row>
        <button onClick={send}>Send</button>
        <Unmatched err={err} names={['text', 'color', 'icon', 'duration_s', 'urgent']} />
        <p role="status" class={msg && msg !== 'Sent.' ? 'err' : ''}>{msg}</p>
      </section>
      <section>
        <h2>Queue ({q.length})</h2>
        <ul>
          {q.map((n) => (
            <li key={n.id}>
              <span style={`color:${hex(n.notification.color ?? { r: 255, g: 255, b: 255 })}`}>{n.notification.text || '(no text)'}</span>
              {n.notification.urgent ? ' [urgent]' : ''}{n.shown_at != null ? ' (showing)' : ''}{' '}
              <button onClick={() => dismiss(n.id)}>Dismiss</button>
            </li>
          ))}
        </ul>
        {q.length > 0 && <button onClick={clear}>Clear all</button>}
      </section>
    </div>
  );
}
