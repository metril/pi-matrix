import { useContext, useEffect, useState } from 'preact/hooks';
import { IconBolt, IconClock, IconCpu, IconDisk, IconFan, IconMemory, IconThermometer, IconWarning } from '../icons';
import { Button, Group, TextField } from '../components/controls';
import { FanControl } from '../components/FanControl';
import { Skeleton, StatTile } from '../components/misc';
import { client } from '../lib/api';
import { errorText } from '../lib/copy';
import { curveError, levelFor, type CurvePoint } from '../lib/curve';
import { fmtAmps, fmtLoad, fmtPct, fmtUptime, TS } from '../lib/format';
import { AppCtx, fieldMsg, tempHistory, throttledHistory, useApp, useUnitName, type FieldError } from '../lib/store';
import type { components } from '../schema.d.ts';

type FanSettings = components['schemas']['FanSettings'];
type PowerSettings = components['schemas']['PowerSettings'];

const HIST: Record<string, string> = {
  'under-voltage': 'Under-voltage happened',
  'frequency capped': 'CPU speed was capped',
  throttled: 'Throttling happened',
  'soft temp limit': 'Soft temperature limit reached',
};

const PFIELDS: [keyof PowerSettings, string][] = [
  ['j1_budget_a', 'J1 budget (A)'],
  ['lead_budget_a', 'Lead budget (A)'],
  ['pi_reserve_a', 'Pi reserve (A)'],
  ['full_white_a_per_panel', 'Full-white current per panel (A)'],
  ['strip_ma_per_led', 'Strip current per LED (mA)'],
];

function PowerBudget({ ps }: { ps: PowerSettings }) {
  const st = useContext(AppCtx);
  const name = useUnitName();
  const [vals, setVals] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<unknown>(null);
  const cur = (k: keyof PowerSettings) => vals[k] ?? String(ps[k]);
  const save = async () => {
    const body = { ...ps } as PowerSettings;
    for (const [k] of PFIELDS) {
      const n = Number(cur(k));
      const min = k === 'full_white_a_per_panel' || k === 'lead_budget_a';
      if (!Number.isFinite(n) || (min ? n <= 0 : n < 0)) { setErr({ field: k, message: min ? 'Enter a number above 0.' : 'Enter 0 or more.' }); return; }
      body[k] = n;
    }
    if (body.j1_budget_a <= body.pi_reserve_a) { setErr({ field: 'j1_budget_a', message: 'Must be more than the Pi reserve.' }); return; }
    setBusy(true);
    setErr(null);
    try {
      const r = await client.PUT('/power', { body });
      if (r.data) { st.apply({ type: 'power_settings', data: r.data }); setVals({}); st.set({ toast: 'Power budget saved' }); }
      else if (r.response.status === 422) setErr(r.error);
      else st.set({ toast: errorText('generic', r.response.status, name) });
    } catch { st.set({ toast: errorText('generic', 'network', name) }); }
    setBusy(false);
  };
  const other = err && !PFIELDS.some(([k]) => fieldMsg(err, k)) ? (err as Partial<FieldError>).message ?? (err as { error?: string }).error : undefined;
  return (
    <details class="disc">
      <summary>Power budget (advanced)</summary>
      <p class="help">Change only if the wiring differs from the case build.</p>
      {PFIELDS.map(([k, label]) => (
        <TextField key={k} label={label} type="number" inputMode="decimal" step="any" value={cur(k)} error={fieldMsg(err, k)} onInput={(e) => setVals({ ...vals, [k]: (e.currentTarget as HTMLInputElement).value })} />
      ))}
      {other && <p class="errmsg" role="alert">{other}</p>}
      <Button kind="primary" class="mt12" busy={busy} onClick={() => void save()}>Save power budget</Button>
    </details>
  );
}

export function Health() {
  const st = useContext(AppCtx);
  const name = useUnitName();
  const full = useApp((s) => s.full);
  const [fanSet, setFanSet] = useState<(FanSettings | null)[]>([]);
  const [fanBad, setFanBad] = useState<boolean[]>([]);
  const mark = (i: number, bad: boolean) => setFanBad((s) => { const c = s.slice(); c[i] = bad; return c; });
  const load = (i: number) => {
    mark(i, false);
    void client.GET('/fans/{n}', { params: { path: { n: i + 1 } } }).then((r) => {
      if (r.data) setFanSet((s) => { const c = s.slice(); c[i] = r.data!; return c; });
      else mark(i, true);
    }).catch(() => mark(i, true));
  };
  const fans = full?.fans ?? null;
  const modes = fans ? fans.fans.map((f) => f.mode.mode).join() : '';
  const stats = full?.stats;


  // settings on mount and whenever a fan's mode changes
  useEffect(() => {
    if (!fans) return;
    fans.fans.forEach((_, i) => load(i));
  }, [modes, !!fans]);

  if (!full || !stats) return <Skeleton rows={6} />;
  const { power, power_settings: ps } = full;

  const put = async (i: number, body: FanSettings): Promise<boolean> => {
    try {
      const r = await client.PUT('/fans/{n}', { params: { path: { n: i + 1 } }, body });
      if (r.data) { setFanSet((s) => { const c = s.slice(); c[i] = r.data!; return c; }); return true; }
      st.set({ toast: r.response.status === 422 ? errorText('generic', 422, name) : errorText('generic', r.response.status, name) });
    } catch { st.set({ toast: errorText('generic', 'network', name) }); }
    return false;
  };
  const save = (i: number) => async (s: FanSettings, what: 'curve' | 'mode') => {
    const ok = await put(i, s);
    if (ok && what === 'curve') st.set({ toast: 'Curve saved' });
    return ok;
  };
  const copy = async (curve: CurvePoint[]) => {
    const other = fanSet[1];
    if (!other) return;
    const m = curveError(curve);
    if (m) { st.set({ toast: m }); return; }
    if (await put(1, { curve, mode: other.mode })) st.set({ toast: 'Curve copied to fan 2' });
  };

  const t = stats.temp_c;
  const lvl = t == null ? 'ok' : levelFor(t);
  const hist = throttledHistory(stats.throttled);
  const faulty = fans?.fans.map((f, i) => (f.fault ? i + 1 : 0)).filter(Boolean) ?? [];

  return (
    <div class="health">
      <h1 class="title">Health</h1>
      {stats.under_voltage_now && <div class="alert" role="alert"><IconBolt /><p>Under-voltage now. The supply is too weak; panels may flicker and the Pi slows down. Use a 5{TS}V supply rated for the case.</p></div>}
      {stats.throttled_now && <div class="alert warn" role="alert"><IconWarning /><p>Throttling now. {name} is slowing its CPU to stay cool or safe.</p></div>}
      {faulty.map((n) => <div key={n} class="alert" role="alert"><IconFan /><p>Fan {n} isn't spinning. Check its cable.</p></div>)}

      <div class="tiles mt16">
        <StatTile icon={<IconThermometer size={14} />} label="Temperature" value={t == null ? null : t.toFixed(0)} unit="°C" level={lvl === 'ok' ? undefined : lvl} reason={lvl === 'danger' ? 'Too hot' : 'Hot'} spark={tempHistory.toArray()} />
        <StatTile icon={<IconCpu size={14} />} label="CPU clock" value={Math.round(stats.clock_mhz)} unit="MHz" />
        <StatTile icon={<IconCpu size={14} />} label="Load" value={fmtLoad(stats.load_1m)} />
        <StatTile icon={<IconMemory size={14} />} label="Memory" value={Math.round(stats.mem_used_pct)} unit="%" />
        <StatTile icon={<IconDisk size={14} />} label="Disk" value={Math.round(stats.disk_used_pct)} unit="%" level={stats.disk_used_pct >= 85 ? 'warn' : undefined} reason="Almost full" />
        <StatTile icon={<IconBolt size={14} />} label="Brightness limit" value={Math.round(power.scale * 100)} unit="%" level={power.scale < 1 ? 'warn' : undefined} reason="Dimmed by power limit" />
        <StatTile icon={<IconBolt size={14} />} label="Core voltage" value={stats.core_volts == null ? null : stats.core_volts.toFixed(2)} unit="V" note="Set by firmware, not measured" />
        <StatTile icon={<IconClock size={14} />} label="Uptime" value={fmtUptime(stats.uptime_s)} />
      </div>

      <Group title="Fans">
        {fans === null ? (
          <p class="pad">Fan controller isn't running. Fans run at full speed until it restarts.</p>
        ) : fans.fans.map((f, i) => (
          <div class="pad" key={i}>
            {fanBad[i] && !fanSet[i] ? (
              <div class="banner danger" role="alert"><IconWarning /><p>Can't load fan {i + 1}'s settings. {errorText('generic', 'network', name)}</p><Button kind="secondary" onClick={() => load(i)}>Retry</Button></div>
            ) : <FanControl n={i + 1} reading={f} settings={fanSet[i] ?? null} tempC={t} onSave={save(i)} onCopy={i === 0 && fans.fans.length > 1 ? (c) => void copy(c) : undefined} canCopy={!!fanSet[1]} />}
          </div>
        ))}
      </Group>

      <Group title="Power">
        <div class="pad">
          <p>Panels {power.estimate.panel_a.map(fmtAmps).join(' + ')}, strip {fmtAmps(power.estimate.strip_a)}</p>
          {stats.undervoltage && <p class="help">{stats.undervoltage.active ? 'Supply dip in progress.' : `Supply dips since start: ${stats.undervoltage.count}.`}</p>}
          <p class="help">{power.scale < 1 ? `Dimmed to ${fmtPct(power.scale * 100)} to stay within the power budget` : 'Full brightness'}</p>
          <PowerBudget ps={ps} />
        </div>
      </Group>

      <Group title="Since boot">
        <div class="pad">
          {stats.throttled == null ? <p>Not available on this hardware.</p>
            : hist.length === 0 ? <p>No power or heat problems since boot.</p>
            : <ul class="hist">{hist.map((h) => <li key={h}><IconWarning size={14} /> {HIST[h]}</li>)}</ul>}
        </div>
      </Group>
    </div>
  );
}
