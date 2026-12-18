import { useContext, useState } from 'preact/hooks';
import { Group, Row, TextField, Toggle } from '../../components/controls';
import { errorText } from '../../lib/copy';
import { putLw, type LwSettings } from '../../lib/lw';
import { AppCtx } from '../../lib/store';

export function Brightness({ lw, setLw, unit }: { lw: LwSettings; setLw: (v: LwSettings) => void; unit: string }) {
  const st = useContext(AppCtx);
  const [err, setErr] = useState('');
  const put = async (patch: Partial<LwSettings>) => {
    setErr('');
    try {
      const r = await putLw(patch);
      if (r.data) { setLw(r.data); st.set({ toast: 'Saved' }); } else setErr(errorText('generic', r.response.status, unit));
    } catch { setErr(errorText('generic', 'network', unit)); }
  };
  const f0 = lw.floor ?? { day: 0.5, night: 0.22, chroma_boost: 1.6, spread: 0 };
  const fl = { ...f0, adaptive: f0.adaptive ?? false, lux_low: f0.lux_low ?? 3, lux_high: f0.lux_high ?? 25 };
  const setFloor = (k: 'day' | 'night' | 'chroma_boost' | 'spread' | 'lux_low' | 'lux_high', v: string) => {
    const n = parseFloat(v);
    if (Number.isFinite(n) && n !== fl[k]) void put({ floor: { ...fl, [k]: n } });
  };
  return (
    <Group title="Brightness">
      <div class="pad">
        <TextField label="Floor, day" type="number" inputMode="decimal" step={0.01} min={0} max={0.8} value={fl.day} onChange={(e) => setFloor('day', e.currentTarget.value)} helper="Brightness lift for dark pixels (0 to 0.8)." />
        <TextField label="Floor, night" type="number" inputMode="decimal" step={0.01} min={0} max={0.8} value={fl.night} onChange={(e) => setFloor('night', e.currentTarget.value)} />
        <TextField label="Floor chroma boost" type="number" inputMode="decimal" step={0.05} min={1} max={2} value={fl.chroma_boost} onChange={(e) => setFloor('chroma_boost', e.currentTarget.value)} helper="Colour saturation boost for lifted pixels (1 to 2)." />
        <TextField label="Floor spread" type="number" inputMode="decimal" step={0.01} min={0} max={0.3} value={fl.spread} onChange={(e) => setFloor('spread', e.currentTarget.value)} helper="Keeps dark layers distinct instead of flattening them (0 to 0.3)." />
      </div>
      <Row label="Adaptive floor"><Toggle label="Adaptive floor" checked={fl.adaptive} onChange={(a) => void put({ floor: { ...fl, adaptive: a } })} /></Row>
      <div class="pad">
        <TextField label="Adaptive floor, night below (lux)" type="number" inputMode="decimal" step={1} min={0.1} max={100000} value={fl.lux_low} onChange={(e) => setFloor('lux_low', e.currentTarget.value)} helper="Needs an illuminance sensor in Home Assistant. Falls back to time of day without a fresh reading." />
        <TextField label="Adaptive floor, day above (lux)" type="number" inputMode="decimal" step={10} min={0.1} max={100000} value={fl.lux_high} onChange={(e) => setFloor('lux_high', e.currentTarget.value)} helper="Between the two the floor blends smoothly (log scale)." />
        {err && <p class="errmsg" role="alert">{err}</p>}
      </div>
    </Group>
  );
}
