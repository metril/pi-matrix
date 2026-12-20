import { FoldRow, Group, Row, SegField, Slider, TextField, Toggle } from '../../components/controls';
import { FDEF, useLw, type LwSettings } from '../../lib/lw';

const CLOCK: [keyof LwSettings['clock'], string][] = [['h12', '12-hour clock'], ['lead0', 'Leading zero'], ['seconds', 'Show seconds']];

type Fl = typeof FDEF;
const LIFT: [keyof Fl, string, number, number, number, number, string, string?][] = [
  ['day', 'Dark-scene lift, day', 0, 80, 1, 100, '%', 'Lifts very dark pixels so scenes stay visible behind the diffuser.'],
  ['night', 'Dark-scene lift, night', 0, 80, 1, 100, '%'],
  ['chroma_boost', 'Colour boost', 1, 2, 0.05, 1, '×', 'Extra colour in the lifted pixels.'],
  ['spread', 'Layer separation', 0, 30, 1, 100, '%', 'Keeps dark layers distinct instead of flattening them.'],
];

export function Display({ lw, setLw, unit }: { lw: LwSettings; setLw: (v: LwSettings) => void; unit: string }) {
  const { put, err } = useLw(setLw, unit);
  const ck = lw.clock ?? { h12: true, lead0: false, seconds: false, colon: 'steady' };
  const fl = { ...FDEF, ...lw.floor };
  const setFl = (p: Partial<Fl>) => void put({ floor: { ...fl, ...p } });
  const pc = (v: number) => `${Math.round(v * 100)}%`;
  const summary = `${pc(fl.day)} day \u00b7 ${pc(fl.night)} night \u00b7 ${+fl.chroma_boost.toFixed(2)}\u00d7 \u00b7 ${pc(fl.spread)}`;
  const dry = lw.dryer_typical_min ?? 60;
  return (
    <Group title="Display options">
      <div class="pad">
        <SegField name="temp-unit" label="Temperature unit" value={lw.temp_unit} options={[['auto', 'Automatic'], ['c', '°C'], ['f', '°F']]} onChange={(v) => void put({ temp_unit: v })} />
        <p class="help">Automatic follows Home Assistant.</p>
      </div>
      {CLOCK.map(([k, l]) => <Row key={k} label={l}><Toggle label={l} checked={!!ck[k]} onChange={(a) => void put({ clock: { ...ck, [k]: a } })} /></Row>)}
      <div class="pad">
        <SegField name="colon" label="Clock colon" value={ck.colon} options={[['steady', 'Steady'], ['blink', 'Blinking']]} onChange={(v) => void put({ clock: { ...ck, colon: v } })} />
        <TextField label="Typical dryer run (minutes)" type="number" inputMode="numeric" min={1} max={600} step={1} value={String(dry)} helper="Used to estimate when the dryer will finish." onChange={(e) => { const n = Math.round(Number(e.currentTarget.value)); if (e.currentTarget.value.trim() && Number.isFinite(n) && n !== dry) void put({ dryer_typical_min: n }); }} />
        {err && <p class="errmsg" role="alert">{err}</p>}
      </div>
      <FoldRow title="Dark-scene lift (advanced)" summary={summary} onReset={() => setFl({ day: FDEF.day, night: FDEF.night, chroma_boost: FDEF.chroma_boost, spread: FDEF.spread })}>
        {LIFT.map(([k, l, min, max, step, m, u, h]) => (
          <div key={k}>
            <Slider label={l} unit={u} min={min} max={max} step={step} value={+((fl[k] as number) * m).toFixed(2)} onInput={() => {}} onCommit={(v) => setFl({ [k]: +(v / m).toFixed(3) })} />
            {h && <p class="help">{h}</p>}
          </div>
        ))}
      </FoldRow>
    </Group>
  );
}
