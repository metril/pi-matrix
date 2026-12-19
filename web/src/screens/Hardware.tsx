import type { ComponentChildren } from 'preact';
import { useContext, useEffect, useRef, useState } from 'preact/hooks';
import { IconBolt, IconClock, IconCpu, IconDisk, IconFan, IconMemory, IconThermometer, IconWarning } from '../icons';
import { Button, Fold, Group, Row, Slider, TextField, Toggle } from '../components/controls';
import { ConfirmInline } from '../components/ConfirmInline';
import { FanControl } from '../components/FanControl';
import { Skeleton, StatTile } from '../components/misc';
import { client } from '../lib/api';
import { errorText } from '../lib/copy';
import { curveError, levelFor, type CurvePoint } from '../lib/curve';
import { fmtAmps, fmtLoad, fmtPct, fmtUptime, TS } from '../lib/format';
import { putPanel } from '../lib/panel';
import { capWarning, withGain } from '../lib/system';
import { AppCtx, createStore, fieldMsg, tempHistory, throttledHistory, useApp, useUnitName, type FieldError } from '../lib/store';
import { TFIELDS, telemetryBody, telemetryForm, type Telemetry } from '../lib/telemetry';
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
  ['strip_ma_per_led', 'Strip current per LED (mA)'],
];
const toRows = (c: PowerSettings['panel_curve']): string[][] => (c ?? []).map((p) => [String(p.brightness_pct), String(p.amps)]);

/** Only after the user confirmed, and only if the unit saved it, drop the edited rows (other edits stay). */
export async function resetCurve(run: () => Promise<boolean>, clear: () => void) { if (confirm('Reset the curve?') && (await run())) clear(); }

type St = ReturnType<typeof createStore>;
type Res<T> = Promise<{ data?: T; error?: unknown; response: Response }>;
async function sendPut<T>(st: St, name: string, call: Res<T>, ok: (d: T) => void, done: string): Promise<{ ok?: true; err?: unknown }> {
  try {
    const r = await call;
    if (r.data) { ok(r.data); if (done) st.set({ toast: done }); return { ok: true }; }
    if (r.response.status === 422) return { err: r.error };
    st.set({ toast: errorText('generic', r.response.status, name) });
  } catch { st.set({ toast: errorText('generic', 'network', name) }); }
  return {};
}
const sendPower = (st: St, name: string, body: PowerSettings, done: string) => sendPut(st, name, client.PUT('/power', { body }), (data) => st.apply({ type: 'power_settings', data }), done);

function Panels({ ps }: { ps: PowerSettings }) {
  const st = useContext(AppCtx);
  const name = useUnitName();
  const panel = useApp((s) => s.full?.panel);
  const [cap, setCap] = useState(panel?.brightness_cap ?? 50);
  const [busy, setBusy] = useState(false);
  useEffect(() => { if (panel) setCap(panel.brightness_cap); }, [panel?.brightness_cap]);
  const gains = panel?.white_balance ?? [1, 1, 1];
  const latest = useRef<number[]>(gains);
  const pend = useRef(0);
  if (pend.current === 0) latest.current = gains;
  const warn = capWarning(cap);
  const commitWb = async (i: number, v: number) => {
    latest.current = withGain(latest.current, i, v);
    pend.current++;
    try { await putPanel(st, { white_balance: latest.current }); } finally { pend.current--; if (pend.current === 0) latest.current = st.get().full?.panel.white_balance ?? latest.current; }
  };
  return (
    <>
      <Group title="Panels">
        <div class="pad">
          <Slider label="Brightness cap" unit="%" min={1} max={100} value={panel?.brightness_cap ?? 50} onInput={setCap} onCommit={async (v) => { if (!(await putPanel(st, { brightness_cap: v }))) setCap(st.get().full?.panel.brightness_cap ?? 50); }} />
          <p class="help">The most the brightness control on Now can reach.</p>
          {warn && <div class="alert warn mt12"><IconWarning /><p>{warn}</p></div>}
        </div>
        <Row label="Panel auto-recovery"><Toggle label="Panel auto-recovery" checked={ps.panel_reinit} pending={busy} onChange={(on) => { setBusy(true); void sendPower(st, name, { ...ps, panel_reinit: on }, on ? 'Auto-recovery on' : 'Auto-recovery off').then(() => setBusy(false)); }} /></Row>
        <div class="pad"><p class="help">Re-sends panel settings every 60 s to revive a dropped panel.</p></div>
      </Group>
      <Fold title="White balance" onReset={() => void putPanel(st, { white_balance: [1, 1, 1] })}>
        {['Red', 'Green', 'Blue'].map((c, i) => (
          <Slider key={c} label={c} unit="%" min={50} max={100} value={Math.round(gains[i] * 100)} onInput={() => {}} onCommit={(v) => void commitWb(i, v)} />
        ))}
      </Fold>
    </>
  );
}

function PowerBudget({ ps, top }: { ps: PowerSettings; top: ComponentChildren }) {
  const st = useContext(AppCtx);
  const name = useUnitName();
  const [vals, setVals] = useState<Record<string, string>>({});
  const [rows, setRows] = useState<string[][] | null>(null);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<unknown>(null);
  const cur = (k: keyof PowerSettings) => vals[k] ?? String(ps[k]);
  const curve = rows ?? toRows(ps.panel_curve);
  const send = async (body: PowerSettings, done: string): Promise<boolean> => {
    setBusy(true);
    setErr(null);
    const r = await sendPower(st, name, body, done);
    if (r.err) setErr(r.err);
    setBusy(false);
    return !!r.ok;
  };
  const save = async () => {
    const body = { ...ps } as PowerSettings;
    for (const [k] of PFIELDS) {
      const n = Number(cur(k));
      if (cur(k).trim() === '' || !Number.isFinite(n)) { setErr({ field: k, message: 'Enter a number.' }); return; }
      (body[k] as number) = n;
    }
    const pts = curve.map(([b, a]) => ({ brightness_pct: Number(b), amps: Number(a) }));
    if (curve.flat().some((c) => c.trim() === '' || isNaN(+c))) { setErr({ field: 'panel_curve', message: 'Enter a number in every cell.' }); return; }
    body.panel_curve = pts;
    if (await send(body, 'Power budget saved')) { setVals({}); setRows(null); }
  };
  const setLimiter = (on: boolean) => void send({ ...ps, limiter_enabled: on }, on ? 'Power limiter on' : 'Power limiter off');
  const setCell = (i: number, j: number, v: string) => setRows(curve.map((r, n) => (n === i ? r.map((c, m) => (m === j ? v : c)) : r)));
  const other = err && !PFIELDS.some(([k]) => fieldMsg(err, k)) && !fieldMsg(err, 'panel_curve') ? (err as Partial<FieldError>).message ?? (err as { error?: string }).error : undefined;
  return (
    <>
      <Group title="Power">
        <div class="pad">
          {top}
          {ps.limiter_enabled ? (
            <ConfirmInline label="Turn power limiter off" question="Turn the power limiter off? The J1 connector is rated 8 A and full-bright content can exceed it." confirmLabel="Turn off" onConfirm={() => setLimiter(false)} />
          ) : (
            <div class="alert" role="alert"><IconWarning /><p><strong>Power limiter off.</strong> Brightness is not reduced; full-bright content can exceed the 8{TS}A J1 rating.</p><Button kind="secondary" busy={busy} onClick={() => setLimiter(true)}>Turn on</Button></div>
          )}
        </div>
      </Group>
      <Fold title="Power budget (advanced)">
        <p class="help">Change only if the wiring differs from the case build. Curve: panel current at full white per brightness; both columns must rise.</p>
        {curve.map(([b, a], i) => (
          <div key={i} class="row">
            <TextField label="Brightness (%)" type="number" inputMode="decimal" step="any" value={b} onInput={(e) => setCell(i, 0, (e.currentTarget as HTMLInputElement).value)} />
            <TextField label="Current (A)" type="number" inputMode="decimal" step="any" value={a} onInput={(e) => setCell(i, 1, (e.currentTarget as HTMLInputElement).value)} />
            <Button kind="secondary" aria-label={`Remove point ${i + 1}`} onClick={() => setRows(curve.filter((_, n) => n !== i))}>Remove</Button>
          </div>
        ))}
        {fieldMsg(err, 'panel_curve') && <p class="errmsg" role="alert">{fieldMsg(err, 'panel_curve')}</p>}
        <div class="acts">
          <Button kind="secondary" onClick={() => setRows([...curve, ['', '']])}>Add point</Button>
          <Button kind="secondary" onClick={() => void resetCurve(() => send({ ...ps, panel_curve: null as never }, 'Curve reset'), () => setRows(null))}>Reset to measured defaults</Button>
        </div>
        {PFIELDS.map(([k, label]) => (
          <TextField key={k} label={label} type="number" inputMode="decimal" step="any" value={cur(k)} error={fieldMsg(err, k)} onInput={(e) => setVals({ ...vals, [k]: (e.currentTarget as HTMLInputElement).value })} />
        ))}
        {other && <p class="errmsg" role="alert">{other}</p>}
        <Button kind="primary" class="mt12" busy={busy} onClick={() => void save()}>Save power budget</Button>
      </Fold>
    </>
  );
}

function Reporting() {
  const st = useContext(AppCtx);
  const name = useUnitName();
  const [vals, setVals] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<unknown>(null);
  const fill = (d: Telemetry) => setVals(telemetryForm(d));
  useEffect(() => { void sendPut(st, name, client.GET('/telemetry'), fill, ''); }, []);
  const save = async () => {
    const r = telemetryBody(vals);
    if (!('body' in r)) { setErr(r); return; }
    setBusy(true);
    setErr(null);
    const p = await sendPut(st, name, client.PUT('/telemetry', { body: r.body }), fill, 'Saved');
    if (p.err) setErr(p.err);
    setBusy(false);
  };
  return (
    <Fold title="Reporting (advanced)">
      <p class="help">Sent when a reading moves this far, or at the heartbeat.</p>
      {TFIELDS.map(([path, label]) => (
        <TextField key={path} label={label} type="number" inputMode="decimal" step="any" value={vals[path] ?? ''} error={fieldMsg(err, path)} onInput={(e) => setVals({ ...vals, [path]: (e.currentTarget as HTMLInputElement).value })} />
      ))}
      <Button kind="primary" class="mt12" busy={busy} onClick={() => void save()}>Save reporting</Button>
    </Fold>
  );
}

export function Hardware() {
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

  const put = async (i: number, body: Partial<FanSettings>): Promise<boolean> => {
    const r = await sendPut(st, name, client.PUT('/fans/{n}', { params: { path: { n: i + 1 } }, body: body as FanSettings }), (d) => setFanSet((s) => { const c = s.slice(); c[i] = d; return c; }), '');
    if (r.err) st.set({ toast: errorText('generic', 422, name) });
    return !!r.ok;
  };
  const save = (i: number) => async (s: Partial<FanSettings>, what: 'curve' | 'mode') => {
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
      <h1 class="title">Hardware</h1>
      {stats.under_voltage_now && <div class="alert" role="alert"><IconBolt /><p>Under-voltage now. The supply is too weak; panels may flicker and the Pi slows down.</p></div>}
      {stats.throttled_now && <div class="alert warn" role="alert"><IconWarning /><p>Throttling now. {name} is slowing its CPU to stay cool or safe.</p></div>}
      {faulty.map((n) => <div key={n} class="alert" role="alert"><IconFan /><p>Fan {n} isn't spinning. Check its cable.</p></div>)}

      <div class="tiles mt16">
        <StatTile icon={<IconThermometer size={14} />} label="Temperature" value={t == null ? null : t.toFixed(0)} unit="°C" level={lvl === 'ok' ? undefined : lvl} reason={lvl === 'danger' ? 'Too hot' : 'Hot'} spark={tempHistory.toArray()} />
        <StatTile icon={<IconBolt size={14} />} label="Power dimming" value={Math.round(power.scale * 100)} unit="%" level={power.scale < 1 || !ps.limiter_enabled ? 'warn' : undefined} reason={ps.limiter_enabled ? 'Dimmed by power limit' : 'Power limiter is off'} />
        <StatTile icon={<IconCpu size={14} />} label="CPU clock" value={Math.round(stats.clock_mhz)} unit="MHz" />
        <StatTile icon={<IconCpu size={14} />} label="Load" value={fmtLoad(stats.load_1m)} />
        <StatTile icon={<IconMemory size={14} />} label="Memory" value={Math.round(stats.mem_used_pct)} unit="%" />
        <StatTile icon={<IconDisk size={14} />} label="Disk" value={Math.round(stats.disk_used_pct)} unit="%" level={stats.disk_used_pct >= 85 ? 'warn' : undefined} reason="Almost full" />
        <StatTile icon={<IconClock size={14} />} label="Uptime" value={fmtUptime(stats.uptime_s)} />
        <StatTile icon={<IconBolt size={14} />} label="Core voltage" value={stats.core_volts == null ? null : stats.core_volts.toFixed(2)} unit="V" note="Set by firmware, not measured" />
      </div>

      <Panels ps={ps} />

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

      <PowerBudget ps={ps} top={<>
        <p>Panels {power.estimate.panel_a.map(fmtAmps).join(' + ')}, strip {fmtAmps(power.estimate.strip_a)}</p>
        {stats.undervoltage && <p class="help">{stats.undervoltage.active ? 'Supply dip in progress.' : `Supply dips since start: ${stats.undervoltage.count}.`}</p>}
        <p class="help">{!ps.limiter_enabled ? 'Limiter off: brightness is not reduced' : power.scale < 1 ? `Dimmed to ${fmtPct(power.scale * 100)} to stay within the power budget` : 'Full brightness'}</p>
      </>} />

      <Reporting />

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
