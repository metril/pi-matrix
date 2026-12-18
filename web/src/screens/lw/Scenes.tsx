import { useContext, useState } from 'preact/hooks';
import { Button, Group, Row, Select, Toggle } from '../../components/controls';
import { errorText } from '../../lib/copy';
import { putLw, type LwSettings, type Worlds } from '../../lib/lw';
import { AppCtx } from '../../lib/store';

const SEASON_DEFAULTS = {
  winter: ['snowvillage', 'alpine', 'aurora', 'skyline'],
  spring: ['lakeside', 'forest', 'terrace', 'marsh', 'farm'],
  summer: ['coast', 'reef', 'desert', 'harbor', 'rail'],
  autumn: ['forest', 'farm', 'lamp', 'tide', 'skyline'],
};
const MAX_WORLDS = 20;

function WorldList({ title, value, defaults, worlds, error, onSave }: { title: string; error?: string; value: string[]; defaults: string[]; worlds: Worlds; onSave: (v: string[]) => void }) {
  const [draft, setDraft] = useState(value);
  const key = value.join(',');
  const [seen, setSeen] = useState(key);
  if (seen !== key) { setSeen(key); setDraft(value); }
  const same = (a: string[], b: string[]) => a.length === b.length && a.every((x) => b.includes(x));
  const toggle = (id: string, on: boolean) => setDraft(on ? [...draft, id] : draft.filter((x) => x !== id));
  const bad = draft.length < 1 ? 'Pick at least one world.' : draft.length > MAX_WORLDS ? `At most ${MAX_WORLDS} worlds.` : '';
  return (
    <details class="wlist">
      <summary>{title} <span class="chip">{value.length}</span></summary>
      <div class="wgrid">
        {worlds.map((w) => (
          <label class="wopt">
            <input type="checkbox" checked={draft.includes(w.id)} onChange={(e) => toggle(w.id, e.currentTarget.checked)} />
            {w.name}{defaults.includes(w.id) && <span class="chip">default</span>}
          </label>
        ))}
      </div>
      {(bad || error) && <p class="errmsg" role="alert">{bad || error}</p>}
      <div class="acts">
        <Button kind="primary" disabled={!!bad || same(draft, value)} onClick={() => onSave(draft)}>Save</Button>
        <Button disabled={same(value, defaults)} onClick={() => onSave(defaults)}>Reset to defaults</Button>
      </div>
    </details>
  );
}

export function Scenes({ lw, setLw, worlds, unit }: { lw: LwSettings; setLw: (v: LwSettings) => void; worlds: Worlds; unit: string }) {
  const st = useContext(AppCtx);
  const [err, setErr] = useState('');
  const [rotErr, setRotErr] = useState<{ field: string; message: string } | null>(null);
  const put = async (patch: Partial<LwSettings>) => {
    setErr('');
    setRotErr(null);
    try {
      const r = await putLw(patch);
      if (r.data) { setLw(r.data); st.set({ toast: 'Saved' }); }
      else if (r.response.status === 422 && (r.error as { field?: string } | undefined)?.field?.startsWith('rotation')) setRotErr(r.error as { field: string; message: string });
      else setErr(errorText('generic', r.response.status, unit));
    } catch { setErr(errorText('generic', 'network', unit)); }
  };
  const rot = lw.rotation ?? { mode: 'fixed' as const, fixed_world: 'skyline', pool: [], seasons: { winter: [], spring: [], summer: [], autumn: [] } };
  const setRot = (p: Partial<typeof rot>) => void put({ rotation: { ...rot, ...p } });
  return (
    <Group title="Scenes">
      <Row label="Living Window"><Toggle label="Living Window" checked={lw.enabled} onChange={(a) => void put({ enabled: a })} /></Row>
      <div class="pad">
        <Select label="World" value={rot.mode} onChange={(e) => setRot({ mode: e.currentTarget.value as typeof rot.mode })} helper="Changes at the start of each home loop.">
          <option value="fixed">One world</option>
          <option value="daily_shuffle">Different each day</option>
          <option value="season">By season</option>
          <option value="random_loop">Different each loop</option>
        </Select>
        {rot.mode === 'fixed' && (
          <Select label="Fixed world" value={rot.fixed_world} onChange={(e) => setRot({ fixed_world: e.currentTarget.value })}>
            {worlds.map((w) => <option value={w.id}>{w.name}</option>)}
          </Select>
        )}
        {(rot.mode === 'daily_shuffle' || rot.mode === 'random_loop') && (
          <WorldList title="Worlds to rotate through" error={rotErr?.field === 'rotation.pool' ? rotErr.message : undefined} value={rot.pool} defaults={worlds.map((w) => w.id)} worlds={worlds} onSave={(v) => setRot({ pool: v })} />
        )}
        {rot.mode === 'season' && (['winter', 'spring', 'summer', 'autumn'] as const).map((n) => (
          <WorldList title={n[0]!.toUpperCase() + n.slice(1)} error={rotErr?.field === `rotation.seasons.${n}` ? rotErr.message : undefined} value={rot.seasons[n] ?? []} defaults={SEASON_DEFAULTS[n]} worlds={worlds} onSave={(v) => setRot({ seasons: { ...rot.seasons, [n]: v } })} />
        ))}
        <Select label="Temperature unit" value={lw.temp_unit} error={err} onChange={(e) => void put({ temp_unit: e.currentTarget.value as typeof lw.temp_unit })} helper="Automatic follows Home Assistant.">
          <option value="auto">Automatic</option>
          <option value="c">Celsius</option>
          <option value="f">Fahrenheit</option>
        </Select>
      </div>
    </Group>
  );
}
