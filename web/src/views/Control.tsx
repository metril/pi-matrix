import { useEffect, useState } from 'preact/hooks';
import { client } from '../api';
import { getToken, onUnauthorized } from '../auth';
import { snap10, useState_ } from '../store';
import type { components } from '../schema.d.ts';
import { Row, hex, unhex } from './ui';

type Panel = components['schemas']['PanelSettings'];
type Strip = components['schemas']['StripSettings'];
type Content = components['schemas']['Content'];
type Fan = components['schemas']['FanSettings'];
type Curve = components['schemas']['CurvePoint'][];

const DEFAULT_CURVE: Curve = [
  { temp_c: 40, percent: 30 },
  { temp_c: 55, percent: 50 },
  { temp_c: 70, percent: 100 },
];

/** Live preview: fetch with the bearer, show as a blob URL, refresh every second. */
function Preview() {
  const [src, setSrc] = useState('');
  useEffect(() => {
    let alive = true;
    let url = '';
    const tick = async () => {
      try {
        const r = await fetch('/api/v1/preview?scale=4', { headers: { Authorization: `Bearer ${getToken()}` } });
        if (r.status === 401) return onUnauthorized();
        if (r.ok && alive) {
          const u = URL.createObjectURL(await r.blob());
          if (url) URL.revokeObjectURL(url);
          url = u;
          setSrc(u);
        }
      } catch {
        /* retry next tick */
      }
    };
    tick();
    const id = setInterval(tick, 1000);
    return () => {
      alive = false;
      clearInterval(id);
      if (url) URL.revokeObjectURL(url);
    };
  }, []);
  return src ? <img src={src} alt="Panel preview" style="max-width:100%;image-rendering:pixelated" /> : <p>Loading preview</p>;
}

const KINDS = ['blank', 'solid', 'text', 'test_pattern', 'page', 'playlist'] as const;

function PanelCard({ p }: { p: Panel }) {
  const [err, setErr] = useState<unknown>();
  const [text, setText] = useState('');
  const [id, setId] = useState('');
  const [color, setColor] = useState('#ffffff');
  const put = async (n: Panel) => setErr((await client.PUT('/panel', { body: n })).error);
  const c = p.content;
  const kind = c.type;
  const setKind = (k: (typeof KINDS)[number]) => {
    const col = unhex(color);
    const content: Content =
      k === 'solid' ? { type: 'solid', color: col }
      : k === 'text' ? { type: 'text', color: col, text }
      : k === 'page' || k === 'playlist' ? { type: k, id }
      : { type: k };
    return put({ ...p, content });
  };
  const apply = () => setKind(kind);
  return (
    <section>
      <h2>Panel</h2>
      <Row label="On" name="on" err={err}>
        <input type="checkbox" checked={p.on} onChange={(e) => put({ ...p, on: (e.target as HTMLInputElement).checked })} />
      </Row>
      <Row label={`Brightness ${p.brightness}`} name="brightness" err={err}>
        <input type="range" min={1} max={100} value={p.brightness} onChange={(e) => put({ ...p, brightness: +(e.target as HTMLInputElement).value })} />
      </Row>
      {['Red', 'Green', 'Blue'].map((n, i) => (
        <Row label={`White balance ${n} ${p.white_balance[i]?.toFixed(2)}`} name="white_balance" err={err}>
          <input type="range" min={0} max={1} step={0.01} value={p.white_balance[i]} onChange={(e) => {
            const wb = [...p.white_balance];
            wb[i] = +(e.target as HTMLInputElement).value;
            put({ ...p, white_balance: wb });
          }} />
        </Row>
      ))}
      <Row label="Content" name="content" err={err}>
        <select value={kind} onChange={(e) => setKind((e.target as HTMLSelectElement).value as (typeof KINDS)[number])}>
          {KINDS.map((k) => <option value={k}>{k}</option>)}
        </select>
      </Row>
      {(kind === 'solid' || kind === 'text') && (
        <input type="color" value={color} onInput={(e) => setColor((e.target as HTMLInputElement).value)} />
      )}
      {kind === 'text' && <input value={text} placeholder="Text" onInput={(e) => setText((e.target as HTMLInputElement).value)} />}
      {(kind === 'page' || kind === 'playlist') && (
        <Row label="Id" name="id" err={err}>
          <input value={id || ('id' in c ? c.id : '')} maxLength={32} onInput={(e) => setId((e.target as HTMLInputElement).value)} />
        </Row>
      )}
      {kind !== 'blank' && kind !== 'test_pattern' && <button onClick={apply}>Apply content</button>}
    </section>
  );
}

function StripCard({ s, effects }: { s: Strip; effects: components['schemas']['StripEffect'][] }) {
  const [err, setErr] = useState<unknown>();
  const put = async (n: Strip) => setErr((await client.PUT('/strip', { body: n })).error);
  return (
    <section>
      <h2>Strip</h2>
      <Row label="On" name="on" err={err}>
        <input type="checkbox" checked={s.on} onChange={(e) => put({ ...s, on: (e.target as HTMLInputElement).checked })} />
      </Row>
      <Row label={`Brightness ${s.brightness}`} name="brightness" err={err}>
        <input type="range" min={1} max={255} value={s.brightness} onChange={(e) => put({ ...s, brightness: +(e.target as HTMLInputElement).value })} />
      </Row>
      <Row label="Colour" name="color" err={err}>
        <input type="color" value={hex(s.color)} onChange={(e) => put({ ...s, color: unhex((e.target as HTMLInputElement).value) })} />
      </Row>
      <Row label="Effect" name="effect" err={err}>
        <select value={s.effect} onChange={(e) => put({ ...s, effect: (e.target as HTMLSelectElement).value as Strip['effect'] })}>
          {effects.map((x) => <option value={x}>{x}</option>)}
        </select>
      </Row>
    </section>
  );
}

function FanCard({ n, reading }: { n: 1 | 2; reading?: components['schemas']['FanReading'] }) {
  const [err, setErr] = useState<unknown>();
  const [auto, setAuto] = useState(true);
  const [pct, setPct] = useState(50);
  const [curve, setCurve] = useState<Curve>(DEFAULT_CURVE);
  const save = async () => {
    const body: Fan = { curve, mode: auto ? { mode: 'auto' } : { mode: 'manual', percent: snap10(pct) } };
    setErr((await client.PUT('/fans/{n}', { params: { path: { n } }, body })).error);
  };
  const edit = (i: number, k: keyof Curve[number], v: number) =>
    setCurve(curve.map((p, j) => (j === i ? { ...p, [k]: v } : p)));
  return (
    <section>
      <h2>Fan {n}</h2>
      <p>{reading ? `${reading.rpm} rpm, ${reading.percent}%` : 'no reading'}{reading?.fault && <b class="err"> fault</b>}</p>
      <Row label="Auto" name="mode" err={err}>
        <input type="checkbox" checked={auto} onChange={(e) => setAuto((e.target as HTMLInputElement).checked)} />
      </Row>
      {!auto && (
        <Row label={`Speed ${snap10(pct)}%`} name="mode" err={err}>
          <input type="range" min={10} max={100} step={10} value={pct} onInput={(e) => setPct(+(e.target as HTMLInputElement).value)} />
        </Row>
      )}
      <table>
        <thead><tr><th>deg C</th><th>%</th></tr></thead>
        <tbody>
          {curve.map((p, i) => (
            <tr>
              <td><input type="number" value={p.temp_c} onInput={(e) => edit(i, 'temp_c', +(e.target as HTMLInputElement).value)} /></td>
              <td><input type="number" value={p.percent} onInput={(e) => edit(i, 'percent', +(e.target as HTMLInputElement).value)} /></td>
            </tr>
          ))}
        </tbody>
      </table>
      <Row label="" name="curve" err={err}><span /></Row>
      <button onClick={save}>Save fan {n}</button>
    </section>
  );
}

export function Control() {
  const s = useState_();
  if (!s) return <p>Connecting</p>;
  const total = s.power.estimate.panel_a.reduce((a, b) => a + b, 0) + s.power.estimate.strip_a;
  return (
    <div>
      <Preview />
      <p>Power estimate {total.toFixed(1)} A, scale {s.power.scale.toFixed(2)}</p>
      <PanelCard p={s.panel} />
      <StripCard s={s.strip} effects={['solid', 'rainbow', 'breathe']} />
      <FanCard n={1} reading={s.fans?.fans[0]} />
      <FanCard n={2} reading={s.fans?.fans[1]} />
    </div>
  );
}
