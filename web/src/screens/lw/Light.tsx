import { Fold, Group, Row, SegField, Slider, TextField, Toggle } from '../../components/controls';
import { FDEF, useLw, useLwState, type LwSettings } from '../../lib/lw';

type P = { lw: LwSettings; setLw: (v: LwSettings) => void; unit: string };
type Fl = typeof FDEF;
const LIFT: [keyof Fl, string, number, number, number, number, string, string?][] = [
  ['day', 'Dark-scene lift, day', 0, 80, 1, 100, '%', 'Lifts very dark pixels so scenes stay visible behind the diffuser.'],
  ['night', 'Dark-scene lift, night', 0, 80, 1, 100, '%'],
  ['chroma_boost', 'Colour boost', 1, 2, 0.05, 1, '×', 'Extra colour in the lifted pixels.'],
  ['spread', 'Layer separation', 0, 30, 1, 100, '%', 'Keeps dark layers distinct instead of flattening them.'],
];
const LUX: [keyof Fl, string, number][] = [['lux_low', 'Night below (lx)', 1], ['lux_high', 'Day above (lx)', 10]];

export function Light({ lw, setLw, unit }: P) {
  const { put, err } = useLw(setLw, unit);
  const lux = useLwState()?.ambient?.lux;
  const fl = { ...FDEF, ...lw.floor };
  const night = lw.night ?? { start: '21:30', end: '07:00', brightness_pct: 15 };
  const nOn = night.enabled !== false;
  const set = (p: Partial<Fl>) => void put({ floor: { ...fl, ...p } });
  return (
    <>
      <Group title="Light and night">
        <div class="pad">
          <Row label="Night mode"><Toggle label="Night mode" checked={nOn} onChange={(a) => void put({ night: { ...night, enabled: a } })} /></Row>
          <SegField name="night-by" label="Night time" disabled={!nOn} value={fl.adaptive ? 's' : 'c'} options={[['c', 'Clock'], ['s', 'Light sensor']]} onChange={(v) => set({ adaptive: v === 's' })} />
          {fl.adaptive && (
            <>
              {LUX.map(([k, l, step]) => (
                <TextField key={k} label={l} type="number" inputMode="decimal" step={step} min={0.1} max={100000} value={fl[k] as number} onChange={(e) => { const n = parseFloat(e.currentTarget.value); if (Number.isFinite(n) && n !== fl[k]) set({ [k]: n }); }} helper={k === 'lux_low' ? `Needs an illuminance sensor in Home Assistant.${lux != null ? ` Reading now: ${Math.round(lux)} lx.` : ' No reading yet; the clock is used.'}` : 'Between the two, the lift blends smoothly.'} />
              ))}
            </>
          )}
          {!fl.adaptive && (
            <div class="row2">
              {(['start', 'end'] as const).map((k) => (
                <TextField key={k} disabled={!nOn} label={k === 'start' ? 'Night starts' : 'Night ends'} type="time" value={night[k]} onChange={(e) => { const v = e.currentTarget.value; if (v && v !== night[k]) void put({ night: { ...night, [k]: v } }); }} />
              ))}
            </div>
          )}
          <Slider disabled={!nOn} label="Night brightness" unit="%" min={1} max={100} step={1} value={night.brightness_pct} onInput={() => {}} onCommit={(v) => void put({ night: { ...night, brightness_pct: v } })} />
          <p class="help">How dim scenes get at night.</p>
          {err && <p class="errmsg" role="alert">{err}</p>}
        </div>
      </Group>
      <Fold title="Dark-scene lift (advanced)" onReset={() => set({ day: FDEF.day, night: FDEF.night, chroma_boost: FDEF.chroma_boost, spread: FDEF.spread })}>
        {LIFT.map(([k, l, min, max, step, m, u, h]) => (
          <div key={k}>
            <Slider label={l} unit={u} min={min} max={max} step={step} value={+((fl[k] as number) * m).toFixed(2)} onInput={() => {}} onCommit={(v) => set({ [k]: +(v / m).toFixed(3) })} />
            {h && <p class="help">{h}</p>}
          </div>
        ))}
      </Fold>
    </>
  );
}
