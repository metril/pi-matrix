import { useContext, useEffect, useRef, useState } from 'preact/hooks';
import { Button, FoldRow, Group, Select, Stepper } from '../../components/controls';
import { WorldPicker } from '../../components/WorldPicker';
import { client } from '../../lib/api';
import { errorText } from '../../lib/copy';
import { putLw, type LwSettings, type Worlds } from '../../lib/lw';
import { pending } from '../../lib/pending';
import { AppCtx } from '../../lib/store';
import { sameSet, withRotation, type ControlReq, type Season, type World } from '../../lib/worlds';
import { PreviewSheet } from './Preview';

const SEASON_DEFAULTS: Record<Season, string[]> = {
  winter: ['snowvillage', 'alpine', 'aurora', 'skyline'],
  spring: ['lakeside', 'forest', 'terrace', 'marsh', 'farm'],
  summer: ['coast', 'reef', 'desert', 'harbor', 'rail'],
  autumn: ['forest', 'farm', 'lamp', 'tide', 'skyline'],
};

type ListProps = { label: string; error?: string; value: string[]; defaults: string[]; worlds: Worlds; onSave: (v: string[]) => void; onPreview: (w: World) => void };

/** Ticks are a draft until saved; say so next to Save. */
export function ListActs({ dirty, bad, isDefault, onSave, onReset }: { dirty: boolean; bad: boolean; isDefault: boolean; onSave: () => void; onReset: () => void }) {
  return (
    <div class="acts">
      <Button kind="primary" disabled={bad || !dirty} onClick={onSave}>Save</Button>
      <Button disabled={isDefault} onClick={onReset}>Reset to defaults</Button>
      {dirty && <span class="nosave" role="status">Not saved yet</span>}
    </div>
  );
}

/** A picker over a draft list, saved on demand. */
function WorldList({ label, value, defaults, worlds, error, onSave, onPreview }: ListProps) {
  const [draft, setDraft] = useState(value);
  const key = value.join(',');
  const [seen, setSeen] = useState(key);
  if (seen !== key) { setSeen(key); setDraft(value); }
  const bad = draft.length < 1 ? 'Pick at least one world.' : '';
  return (
    <div class="wlist">
      <WorldPicker multi label={label} worlds={worlds} selected={draft} defaults={defaults} onChange={setDraft} onPreview={onPreview} />
      {(bad || error) && <p class="errmsg" role="alert">{bad || error}</p>}
      <ListActs dirty={!sameSet(draft, value)} bad={!!bad} isDefault={sameSet(value, defaults)} onSave={() => onSave(draft)} onReset={() => onSave(defaults)} />
    </div>
  );
}

export function Worlds({ lw, setLw, worlds, unit }: { lw: LwSettings; setLw: (v: LwSettings) => void; worlds: Worlds; unit: string }) {
  const st = useContext(AppCtx);
  const [err, setErr] = useState('');
  const [rotErr, setRotErr] = useState<{ field: string; message: string } | null>(null);
  const [preview, setPreview] = useState<World | null>(null);
  const [shown, setShown] = useState<{ name: string; hold: number; at: number } | null>(null);
  const [previewErr, setPreviewErr] = useState('');
  useEffect(() => {
    if (!shown) return;
    const t = setTimeout(() => setShown(null), shown.hold * 1000);
    return () => clearTimeout(t);
  }, [shown]);
  const control = async (body: ControlReq) => {
    setPreviewErr('');
    try {
      const r = await client.POST('/lw/control', { body });
      if (r.data) return true;
      setPreviewErr(errorText('generic', r.response.status, unit));
    } catch { setPreviewErr(errorText('generic', 'network', unit)); }
    return false;
  };
  const show = async (body: ControlReq, name: string, hold: number) => { if (await control(body)) setShown({ name, hold, at: Date.now() }); };
  const stop = async () => { if (await control({ action: 'release' })) setShown(null); };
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
  const rot = lw.rotation ?? { mode: 'fixed' as const, fixed_world: 'skyline', pool: [], seasons: { winter: [], spring: [], summer: [], autumn: [] }, worlds_in_a_row: 1 };
  // The stepper's taps are collected into one write, made against the rotation as it is then.
  const rotRef = useRef(rot);
  rotRef.current = rot;
  const [, redraw] = useState(0);
  const putRef = useRef(put);
  putRef.current = put;
  const [row] = useState(() => pending<number>((worlds_in_a_row) => putRef.current({ rotation: { ...rotRef.current, worlds_in_a_row } }), () => redraw((n) => n + 1)));
  useEffect(() => () => row.flush(), [row]);
  const inRow = row.value() ?? rot.worlds_in_a_row ?? 1;
  /** A rotation save carries a count still waiting, so neither write undoes the other. */
  const putRot = (next: typeof rot) => {
    const waiting = row.take();
    void put({ rotation: waiting === undefined ? next : { ...next, worlds_in_a_row: waiting } });
  };
  const save = (target: Parameters<typeof withRotation>[1], ids: string[]) => putRot(withRotation(rot, target, ids));
  const errOf = (field: string) => (rotErr?.field === `rotation.${field}` ? rotErr.message : undefined);
  return (
    <Group title="Worlds">
      <div class="pad">
        <Select label="World rotation" value={rot.mode} onChange={(e) => putRot({ ...rot, mode: e.currentTarget.value as typeof rot.mode })} helper="Changes at the start of each home loop, or after each world with several in a row.">
          <option value="fixed">One world</option>
          <option value="daily_shuffle">Different each day</option>
          <option value="season">By season</option>
          <option value="random_loop">Different each loop</option>
        </Select>
        {rot.mode === 'random_loop' && (
          <>
            <div class="acts wrow">
              <span>Worlds in a row</span>
              <Stepper label="Worlds in a row" unit="" verbs={['Fewer', 'More']} value={inRow} min={1} max={20} step={1} onChange={(v) => row.set(v)} />
            </div>
            <p class="help">How many worlds play before the loop moves on. Each stays for Weather's duration in the Home loop.</p>
            {errOf('worlds_in_a_row') && <p class="errmsg" role="alert">{errOf('worlds_in_a_row')}</p>}
          </>
        )}
        {shown && (
          <div class="acts wshown">
            <span role="status">Previewing {shown.name}</span>
            <Button onClick={() => void stop()}>Stop preview</Button>
          </div>
        )}
        {rot.mode === 'fixed' && (
          <>
            <WorldPicker multi={false} label="Fixed world" worlds={worlds} selected={[rot.fixed_world]} onChange={(v) => save('fixed', v)} onPreview={setPreview} />
            {errOf('fixed_world') && <p class="errmsg" role="alert">{errOf('fixed_world')}</p>}
          </>
        )}
        {(rot.mode === 'daily_shuffle' || rot.mode === 'random_loop') && (
          <WorldList label="Worlds to rotate through" error={errOf('pool')} value={rot.pool} defaults={worlds.filter((w) => w.style === 'classic').map((w) => w.id)} worlds={worlds} onSave={(v) => save('pool', v)} onPreview={setPreview} />
        )}
      </div>
      {rot.mode === 'season' && (['winter', 'spring', 'summer', 'autumn'] as const).map((n) => (
        <FoldRow key={n} title={n[0]!.toUpperCase() + n.slice(1)} summary={`${(rot.seasons[n] ?? []).length} selected`} open={!!errOf(`seasons.${n}`)}>
          <WorldList label={`${n} worlds`} error={errOf(`seasons.${n}`)} value={rot.seasons[n] ?? []} defaults={SEASON_DEFAULTS[n]} worlds={worlds} onSave={(v) => save(n, v)} onPreview={setPreview} />
        </FoldRow>
      ))}
      <div class="pad">
        <p class="help">Going back to an older app version resets all settings if a world it does not have is saved here.</p>
        {err && <p class="errmsg" role="alert">{err}</p>}
      </div>
      <PreviewSheet worlds={worlds} world={preview} showing={shown?.name ?? ''} error={previewErr} onShow={(b, name, hold) => void show(b, name, hold)} onStop={() => void stop()} onClose={() => { setPreview(null); setPreviewErr(''); }} />
    </Group>
  );
}
