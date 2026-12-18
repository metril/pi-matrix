import { Group, SegField } from '../../components/controls';
import { useLw, type LwSettings } from '../../lib/lw';

export function Display({ lw, setLw, unit }: { lw: LwSettings; setLw: (v: LwSettings) => void; unit: string }) {
  const { put, err } = useLw(setLw, unit);
  return (
    <Group title="Display options">
      <div class="pad">
        <SegField name="temp-unit" label="Temperature unit" value={lw.temp_unit} options={[['auto', 'Automatic'], ['c', '°C'], ['f', '°F']]} onChange={(v) => void put({ temp_unit: v })} />
        <p class="help">Automatic follows Home Assistant.</p>
        {err && <p class="errmsg" role="alert">{err}</p>}
      </div>
    </Group>
  );
}
