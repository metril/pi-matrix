import { useEffect, useState } from 'preact/hooks';
import { client } from '../api';
import { buildContent, buildFanMode, useFullState, type Content } from '../store';
import type { components } from '../schema.d.ts';
import { Row, Unmatched, hex, unhex } from './ui';

type Panel = components['schemas']['PanelSettings'];
type Strip = components['schemas']['StripSettings'];
type Fan = components['schemas']['FanSettings'];
type Curve = components['schemas']['CurvePoint'][];

/** Live preview: typed fetch with the bearer, blob URL, next refresh 1 s after the last one finished. */
function Preview() {
  const [src, setSrc] = useState('');
  useEffect(() => {
    let alive = true;
    let url = '';
    let timer: ReturnType<typeof setTimeout>;
    const tick = async () => {
      try {
        const r = await client.GET('/preview', { params: { query: { scale: 4 } }, parseAs: 'blob' });
        if (r.data && alive) {
          const u = URL.createObjectURL(r.data as unknown as Blob);
          if (url) URL.revokeObjectURL(url);
          url = u;
          setSrc(u);
        }
      } catch {
        /* retry next tick */
      }
      if (alive) timer = setTimeout(tick, 1000);
    };
    tick();
    return () => {
      alive = false;
      clearTimeout(timer);
      if (url) URL.revokeObjectURL(url);
    };
  }, []);
  return src ? <img src={src} alt="Panel preview" style="max-width:100%;image-rendering:pixelated" /> : <p>Loading preview</p>;
}

const KINDS = ['blank', 'solid', 'text', 'test_pattern', 'page', 'playlist'] as const;

function PanelCard({ p, rev }: { p: Panel; rev: number }) {
  const [err, setErr] = useState<unknown>();
  const c = p.content;
  const [kind, setKind] = useState<Content['type']>(c.type);
  const [text, setText] = useState(c.type === 'text' ? c.text : '');
  const [id, setId] = useState('id' in c ? c.id : '');
  const [color, setColor] = useState('color' in c ? hex(c.color) : '#ffffff');
  const [ids, setIds] = useState<{ id: string; name: string }[]>([]);
  // Follow the device when its content changes elsewhere.
  useEffect(() => {
    setKind(c.type);
    if (c.type === 'text') setText(c.text);
    if ('id' in c) setId(c.id);
    if ('color' in c) setColor(hex(c.color));
  }, [JSON.stringify(c)]);
  useEffect(() => {
    if (kind !== 'page' && kind !== 'playlist') return;
    const load = kind === 'page' ? client.GET('/pages') : client.GET('/playlists');
    load.then((r) => setIds((r.data as { id: string; name: string }[] | undefined) ?? []), () => setIds([]));
  }, [kind, rev]);
  const put = async (n: Panel) => setErr((await client.PUT('/panel', { body: n })).error);
  const pick = (k: Content['type']) => {
    setKind(k);
    if (k === 'blank' || k === 'test_pattern') put({ ...p, content: { type: k } });
  };
  const apply = () => put({ ...p, content: buildContent(kind, { color: unhex(color), text, id }) });
  const names = ['on', 'brightness', 'white_balance', 'content'];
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
        <Row key={n} label={`White balance ${n} ${p.white_balance[i]?.toFixed(2)}`} name="white_balance" err={err}>
          <input type="range" min={0} max={1} step={0.01} value={p.white_balance[i]} onChange={(e) => {
            const wb = [...p.white_balance];
            wb[i] = +(e.target as HTMLInputElement).value;
            put({ ...p, white_balance: wb });
          }} />
        </Row>
      ))}
      <Row label="Content" name="content" err={err}>
        <select value={kind} onChange={(e) => pick((e.target as HTMLSelectElement).value as Content['type'])}>
          {KINDS.map((k) => <option key={k} value={k}>{k}</option>)}
        </select>
      </Row>
      {(kind === 'solid' || kind === 'text') && (
        <input type="color" value={color} onInput={(e) => setColor((e.target as HTMLInputElement).value)} />
      )}
      {kind === 'text' && <input value={text} placeholder="Text" onInput={(e) => setText((e.target as HTMLInputElement).value)} />}
      {(kind === 'page' || kind === 'playlist') && (
        <select value={id} onChange={(e) => setId((e.target as HTMLSelectElement).value)}>
          <option value="">Choose a {kind}</option>
          {ids.map((x) => <option key={x.id} value={x.id}>{x.name || x.id}</option>)}
        </select>
      )}
      {kind !== 'blank' && kind !== 'test_pattern' && <button onClick={apply} disabled={(kind === 'page' || kind === 'playlist') && !id}>Apply content</button>}
      <Unmatched err={err} names={names} />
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
          {effects.map((x) => <option key={x} value={x}>{x}</option>)}
        </select>
      </Row>
      <Unmatched err={err} names={['on', 'brightness', 'color', 'effect']} />
    </section>
  );
}

function FanCard({ n, reading }: { n: 1 | 2; reading?: components['schemas']['FanReading'] }) {
  const [err, setErr] = useState<unknown>();
  const [cfg, setCfg] = useState<Fan | null>(null);
  const [auto, setAuto] = useState(true);
  const [pct, setPct] = useState(50);
  const [loadErr, setLoadErr] = useState('');
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    setLoadErr('');
    client.GET('/fans/{n}', { params: { path: { n } } }).then((r) => {
      if (!r.data) return setLoadErr(`Could not load fan settings (${r.response.status}).`);
      setCfg(r.data);
      setAuto(r.data.mode.mode === 'auto');
      if (r.data.mode.mode === 'manual') setPct(r.data.mode.percent);
    }, () => setLoadErr('Could not load fan settings.'));
  }, [n, attempt]);
  if (!cfg) {
    return (
      <section>
        <h2>Fan {n}</h2>
        {loadErr
          ? <p class="err" role="alert">{loadErr} <button onClick={() => setAttempt(attempt + 1)}>Retry</button></p>
          : <p>Loading</p>}
      </section>
    );
  }
  const curve: Curve = cfg.curve;
  const save = async () => {
    const r = await client.PUT('/fans/{n}', { params: { path: { n } }, body: { curve, mode: buildFanMode(auto, pct) } });
    setErr(r.error);
    if (r.data) setCfg(r.data);
  };
  const edit = (i: number, k: keyof Curve[number], v: number) =>
    setCfg({ ...cfg, curve: curve.map((p, j) => (j === i ? { ...p, [k]: v } : p)) });
  return (
    <section>
      <h2>Fan {n}</h2>
      <p>{reading ? `${reading.rpm} rpm, ${reading.percent}%` : 'no reading'}{reading?.fault && <b class="err"> fault</b>}</p>
      <Row label="Auto" name="mode" err={err}>
        <input type="checkbox" checked={auto} onChange={(e) => setAuto((e.target as HTMLInputElement).checked)} />
      </Row>
      {!auto && (
        <Row label={`Speed ${pct}%`} name="mode" err={err}>
          <input type="range" min={10} max={100} step={10} value={pct} onInput={(e) => setPct(+(e.target as HTMLInputElement).value)} />
        </Row>
      )}
      <Row label="Curve" name="curve" err={err}><span /></Row>
      <table>
        <thead><tr><th>deg C</th><th>%</th></tr></thead>
        <tbody>
          {curve.map((p, i) => (
            <tr key={i}>
              <td><input type="number" value={p.temp_c} onInput={(e) => edit(i, 'temp_c', +(e.target as HTMLInputElement).value)} /></td>
              <td><input type="number" value={p.percent} onInput={(e) => edit(i, 'percent', +(e.target as HTMLInputElement).value)} /></td>
            </tr>
          ))}
        </tbody>
      </table>
      <button onClick={save}>Save fan {n}</button>
      <Unmatched err={err} names={['mode', 'curve']} />
    </section>
  );
}

export function Control() {
  const s = useFullState();
  if (!s) return <p>Connecting</p>;
  const total = s.power.estimate.panel_a.reduce((a, b) => a + b, 0) + s.power.estimate.strip_a;
  return (
    <div>
      <Preview />
      <p>Power estimate {total.toFixed(1)} A, scale {s.power.scale.toFixed(2)}</p>
      <PanelCard p={s.panel} rev={s.library_revision} />
      <StripCard s={s.strip} effects={['solid', 'rainbow', 'breathe']} />
      <FanCard key={1} n={1} reading={s.fans?.fans[0]} />
      <FanCard n={2} reading={s.fans?.fans[1]} />
    </div>
  );
}
