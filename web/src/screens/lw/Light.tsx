import { Group, Row, SegField, Slider, TextField, Toggle } from '../../components/controls';
import { FDEF, useLw, type LwSettings } from '../../lib/lw';
import { useApp } from '../../lib/store';

type P = { lw: LwSettings; setLw: (v: LwSettings) => void; unit: string };
type Fl = typeof FDEF;
const LUX: [keyof Fl, string, number][] = [['lux_low', 'Night below (lx)', 1], ['lux_high', 'Day above (lx)', 10]];

export function Light({ lw, setLw, unit }: P) {
  const { put, err } = useLw(setLw, unit);
  const lux = useApp((s) => s.full?.lw_live?.lux);
  const fl = { ...FDEF, ...lw.floor };
  const night = lw.night ?? { start: '21:30', end: '07:00', brightness_pct: 15 };
  const nOn = night.enabled !== false;
  const set = (p: Partial<Fl>) => void put({ floor: { ...fl, ...p } });
  return (
      <Group title="Night mode">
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
  );
}
