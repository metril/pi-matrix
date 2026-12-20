import { useContext, useState } from 'preact/hooks';
import { IconBolt, IconFan, IconThermometer, IconWarning } from '../icons';
import { Button, FoldRow, Group, Row, SegField, Select, Slider, Toggle } from '../components/controls';
import { ColourPicker } from '../components/ColourPicker';
import { LedPreview } from '../components/LedPreview';
import { Skeleton, SourceChip } from '../components/misc';
import { fmtAmps, fmtPct, fmtTemp, stripPct, stripRaw, TS } from '../lib/format';
import { nameMaps, useLibrary } from '../lib/library';
import { putPanel, putStrip } from '../lib/panel';
import { href } from '../lib/router';
import { AppCtx, useApp, useUnitName } from '../lib/store';
import { client } from '../lib/api';
import { errorText } from '../lib/copy';
import type { components } from '../schema.d.ts';
import { ContentSheet } from './ContentSheet';

const REGIONS: [string, string][] = [['auto', 'Auto'], ['bottom', 'Bottom'], ['lower_third', 'Lower third'], ['full', 'Full']];
const METHODS: [string, string][] = [['mean', 'Average'], ['vivid', 'Vivid'], ['dominant', 'Dominant']];

const LENGTHS: [number, string][] = [[15, '15 min'], [30, '30 min'], [60, '1 h'], [120, '2 h'], [480, '8 h'], [0, 'No limit']];

/** `POST /display/pause` body; 0 minutes means no limit, so none is sent. */
export const pauseBody = (on: boolean, minutes: number) => (on && minutes ? { on, minutes } : { on });

type Disp = components['schemas']['DisplayStatus'];
export const canStep = (d: Disp) => d.source === 'notification' || (d.source !== 'override' && ((d.page_count ?? 0) > 1 || !!d.playlist?.startsWith('lw-')));
export const pauseText = (d: Disp) =>
  d.paused ? (d.paused_until ? `Paused until ${new Date(d.paused_until * 1000).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' })}` : 'Paused') : '';

const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

function useBusy(): [string | null, (k: string, f: () => Promise<unknown>) => void] {
  const [k, set] = useState<string | null>(null);
  return [k, (key, f) => { set(key); void f().finally(() => set(null)); }];
}

export function Now() {
  const st = useContext(AppCtx);
  const name = useUnitName();
  const full = useApp((s) => s.full);
  const caps = useApp((s) => s.caps);
  const conn = useApp((s) => s.conn.kind);
  const [sheet, setSheet] = useState(false);
  const [busy, run] = useBusy();
  const [len, setLen] = useState(0);
  const [msg, setMsg] = useState('');
  useLibrary(['pages', 'playlists']);

  if (!full) {
    if (conn === 'down') {
      return (
        <div class="banner danger" role="alert">
          <IconWarning />
          <p>Can't load {name}'s state.</p>
          <Button kind="secondary" onClick={() => void client.GET('/state').then((r) => r.data && st.apply({ type: 'full', data: r.data })).catch(() => st.set({ toast: errorText('generic', 'network', name) }))}>Retry</Button>
        </div>
      );
    }
    return <Skeleton rows={6} />;
  }

  const { panel, strip, display, power, power_settings: ps, stats, fans } = full;
  const names = nameMaps();
  const draw = power.estimate.panel_a.reduce((a, b) => a + b, 0) + power.estimate.strip_a + ps.pi_reserve_a;
  const shown =
    display.source === 'page' ? names.pages[display.page ?? ''] ?? display.page
    : display.source === 'playlist' ? names.playlists[display.playlist ?? ''] ?? display.playlist
    : display.source === 'notification' ? 'Message'
    : display.source === 'content' ? 'Custom content'
    : 'Override';
  const send = async (go: () => Promise<{ data?: unknown; response: Response }>) => {
    setMsg('');
    try { const r = await go(); if (!r.data) setMsg(r.response.status === 409 ? 'Nothing to step.' : errorText('generic', r.response.status, name)); } catch { setMsg(errorText('generic', 'network', name)); }
  };
  const step = (direction: 'prev' | 'next') => run(direction, () => send(() => client.POST('/display/step', { body: { direction } })));
  const paused = !!display.paused;
  const status = pauseText(display);
  const stepable = canStep(display);
  const effects = (caps?.strip_effects ?? ['solid']).map((e) => [e, cap(e)] as [string, string]);
  const sampling = [REGIONS.find(([v]) => v === strip.sample_region)?.[1], METHODS.find(([v]) => v === strip.sample_method)?.[1], `${Math.round(strip.saturation * 100)}%`, `${strip.smoothing_ms}${TS}ms`].join(' \u00b7 ');
  const rpms = fans?.fans.map((f) => `${f.rpm}${TS}rpm`).join(', ');
  const fanMode = fans?.fans[0]?.mode.mode;
  const flag = stats.under_voltage_now ? 'Under-voltage now' : stats.throttled_now ? 'Throttling now' : null;

  return (
    <div class="nowgrid">
      <div class="nowl">
        <LedPreview src={{ mode: 'live' }} names={{ ...names.pages, ...names.playlists }} />
        <Group>
          <button type="button" class="row rowbtn" aria-label={`Change what the panels show. Now showing ${shown}`} onClick={() => setSheet(true)}>
            <span class="lbl"><span><SourceChip source={display.source} /> <span>{shown}</span></span></span>
            <span class="btn sec" aria-hidden="true">Change</span>
          </button>
          <div class="pad acts">
            {stepable && <Button busy={busy === 'prev'} onClick={() => step('prev')}>Previous</Button>}
            <Button busy={busy === 'pause'} onClick={() => run('pause', () => send(() => client.POST('/display/pause', { body: pauseBody(!paused, len) })))}>{paused ? 'Resume' : 'Pause'}</Button>
            {stepable && <Button busy={busy === 'next'} onClick={() => step('next')}>Next</Button>}
          </div>
          {!paused && <div class="pad"><Select label="Pause for" value={String(len)} onChange={(e) => setLen(Number(e.currentTarget.value))}>{LENGTHS.map(([m, t]) => <option value={m}>{t}</option>)}</Select></div>}
          {status && <p class="help pad" role="status">{status}</p>}
          {msg && <p class="help pad" role="alert">{msg}</p>}
          {display.queued > 0 && <Row label={<a href="#/notify">{`${display.queued} ${display.queued === 1 ? 'message' : 'messages'} waiting`}</a>} />}
        </Group>
        <p class="help draw">Estimated draw {fmtAmps(draw)} of {fmtAmps(ps.j1_budget_a)}</p>
      </div>
      <div class="nowr">
        <Group title="Panels" footer={power.scale < 1 ? `Dimmed to ${Math.round(power.scale * 100)}${TS}% to stay within the power budget` : undefined}>
          <Row label="Power"><Toggle label="Panel power" checked={panel.on} pending={busy === 'pp'} onChange={(on) => run('pp', () => putPanel(st, { on }))} /></Row>
          <div class="pad">
            <Slider label="Brightness" unit="%" min={1} max={100} value={panel.brightness} onInput={() => {}} onCommit={(brightness) => putPanel(st, { brightness })} />
            <p class="help">Limited to {fmtPct(panel.brightness_cap)} of the panels' maximum. <a href={href({ name: 'hardware' })}>Change it in Hardware.</a></p>
          </div>
        </Group>
        <Group title="Light strip">
          <Row label="Power"><Toggle label="Strip power" checked={strip.on} pending={busy === 'sp'} onChange={(on) => run('sp', () => putStrip(st, { on }))} /></Row>
          <div class="pad">
            <Slider label="Brightness" unit="%" min={1} max={100} value={stripPct(strip.brightness)} onInput={() => {}} onCommit={(v) => putStrip(st, { brightness: stripRaw(v) })} />
          </div>
          <div class="pad">
            <Select label="Effect" value={strip.effect} onChange={(e) => void putStrip(st, { effect: e.currentTarget.value as typeof strip.effect })}>
              {effects.map(([v, t]) => <option value={v}>{t}</option>)}
            </Select>
          </div>
          <div class="pad">
            {strip.effect === 'rainbow' ? <p class="help">Rainbow sets its own colours.</p> : strip.effect === 'scene' ? <p class="help">Scene takes its colours from the display.</p> : <ColourPicker value={strip.color} onChange={(color) => void putStrip(st, { color })} />}
          </div>
          {strip.effect === 'scene' && (
            <FoldRow title="Colour sampling" summary={sampling}>
              <p class="help">The strip follows the display (see Region). Living Window alerts and data scenes keep their own patterns.</p>
              <Select label="Region" value={strip.sample_region} onChange={(e) => void putStrip(st, { sample_region: e.currentTarget.value as typeof strip.sample_region })}>
                {REGIONS.map(([v, t]) => <option value={v}>{t}</option>)}
              </Select>
              <SegField name="strip-method" label="Colour pick" options={METHODS} value={strip.sample_method} onChange={(v) => void putStrip(st, { sample_method: v as typeof strip.sample_method })} />
              <Slider label="Saturation" unit="%" min={0} max={200} step={5} value={Math.round(strip.saturation * 100)} onInput={() => {}} onCommit={(v) => putStrip(st, { saturation: v / 100 })} />
              <Slider label="Smoothing" unit="ms" min={0} max={2000} step={50} value={strip.smoothing_ms} onInput={() => {}} onCommit={(smoothing_ms) => putStrip(st, { smoothing_ms })} />
            </FoldRow>
          )}
        </Group>
        <Group>
          <Row
            href={href({ name: 'hardware' })}
            label="Hardware"
            secondary={<>
              {stats.temp_c != null && <><IconThermometer size={14} /> {fmtTemp(stats.temp_c)} </>}
              {fans && <><IconFan size={14} /> {cap(fanMode ?? 'auto')}, {rpms}</>}
              {flag && <span class="wl"><br /><IconBolt size={14} /> {flag}</span>}
            </>}
          />
        </Group>
      </div>
      <ContentSheet open={sheet} onClose={() => setSheet(false)} />
    </div>
  );
}
