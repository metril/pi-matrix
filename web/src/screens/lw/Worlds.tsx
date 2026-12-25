import { useContext, useState } from 'preact/hooks';
import { Button, Group, Select } from '../../components/controls';
import { IconCheck } from '../../icons';
import { errorText } from '../../lib/copy';
import { putLw, type LwSettings, type Worlds } from '../../lib/lw';
import { AppCtx } from '../../lib/store';

const SEASON_DEFAULTS = {
  winter: ['snowvillage', 'alpine', 'aurora', 'skyline'],
  spring: ['lakeside', 'forest', 'terrace', 'marsh', 'farm'],
  summer: ['coast', 'reef', 'desert', 'harbor', 'rail'],
  autumn: ['forest', 'farm', 'lamp', 'tide', 'skyline'],
};

function WorldList({ title, value, defaults, worlds, error, onSave, first }: { title: string; error?: string; value: string[]; defaults: string[]; worlds: Worlds; onSave: (v: string[]) => void; first?: boolean }) {
  const [draft, setDraft] = useState(value);
  const key = value.join(',');
  const [seen, setSeen] = useState(key);
  if (seen !== key) { setSeen(key); setDraft(value); }
  const same = (a: string[], b: string[]) => a.length === b.length && a.every((x) => b.includes(x));
  const toggle = (id: string, on: boolean) => setDraft(on ? [...draft, id] : draft.filter((x) => x !== id));
  const bad = draft.length < 1 ? 'Pick at least one world.' : draft.length > worlds.length ? `At most ${worlds.length} worlds.` : '';
  const tag = defaults.length !== worlds.length;
  return (
    <div class={`wlist${first ? ' first' : ''}`}>
      <h3 class="wtitle">{title}</h3>
      <div class="wp-head">
        <span class="cnt"><b class="num">{draft.length}</b> of {worlds.length} selected</span>
        <Button class="ghost sm" onClick={() => setDraft(worlds.map((w) => w.id))}>Select all</Button>
        <Button class="ghost sm" onClick={() => setDraft([])}>None</Button>
      </div>
      <ul class="wpool">
        {worlds.map((w) => (
          <li key={w.id}>
            <label class="wc">
              <input type="checkbox" checked={draft.includes(w.id)} onChange={(e) => toggle(w.id, e.currentTarget.checked)} />
              <span class="card">
                <span class="ck"><IconCheck size={12} /></span>
                <span class="nm">{w.name}</span>
                {tag && defaults.includes(w.id) && <span class="chip">default</span>}
              </span>
            </label>
          </li>
        ))}
      </ul>
      {(bad || error) && <p class="errmsg" role="alert">{bad || error}</p>}
      <div class="acts">
        <Button kind="primary" disabled={!!bad || same(draft, value)} onClick={() => onSave(draft)}>Save</Button>
        <Button disabled={same(value, defaults)} onClick={() => onSave(defaults)}>Reset to defaults</Button>
      </div>
    </div>
  );
}

export function Worlds({ lw, setLw, worlds, unit }: { lw: LwSettings; setLw: (v: LwSettings) => void; worlds: Worlds; unit: string }) {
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
    <Group title="Worlds">
      <div class="pad">
        <Select label="World rotation" value={rot.mode} onChange={(e) => setRot({ mode: e.currentTarget.value as typeof rot.mode })} helper="Changes at the start of each home loop.">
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
          <WorldList first title="Worlds to rotate through" error={rotErr?.field === 'rotation.pool' ? rotErr.message : undefined} value={rot.pool} defaults={worlds.filter((w) => w.style === 'classic').map((w) => w.id)} worlds={worlds} onSave={(v) => setRot({ pool: v })} />
        )}
        {rot.mode === 'season' && (['winter', 'spring', 'summer', 'autumn'] as const).map((n) => (
          <WorldList title={n[0]!.toUpperCase() + n.slice(1)} error={rotErr?.field === `rotation.seasons.${n}` ? rotErr.message : undefined} value={rot.seasons[n] ?? []} defaults={SEASON_DEFAULTS[n]} worlds={worlds} onSave={(v) => setRot({ seasons: { ...rot.seasons, [n]: v } })} />
        ))}
        {err && <p class="errmsg" role="alert">{err}</p>}
      </div>
    </Group>
  );
}
