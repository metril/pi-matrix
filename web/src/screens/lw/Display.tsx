import { Group, Row, SegField, TextField, Toggle } from '../../components/controls';
import { useLw, type LwSettings } from '../../lib/lw';

const CLOCK: [keyof LwSettings['clock'], string][] = [['h12', '12-hour clock'], ['lead0', 'Leading zero'], ['seconds', 'Show seconds']];

export function Display({ lw, setLw, unit }: { lw: LwSettings; setLw: (v: LwSettings) => void; unit: string }) {
  const { put, err } = useLw(setLw, unit);
  const ck = lw.clock ?? { h12: true, lead0: false, seconds: false, colon: 'steady' };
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
    </Group>
  );
}
