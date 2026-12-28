import { useContext, useEffect, useRef, useState } from 'preact/hooks';
import { IconBolt, IconChevr, IconFan, IconThermometer, IconWarning } from '../icons';
import { Button, FoldRow, Group, Row, SegField, Select, Slider, Toggle } from '../components/controls';
import { Transport } from '../components/Transport';
import { ColourPicker } from '../components/ColourPicker';
import { LedPreview } from '../components/LedPreview';
import { Skeleton, SourceChip } from '../components/misc';
import { lwMode, lwModeName } from '../components/LwMode';
import { nice } from './lw/Status';
import { fmtAmps, fmtPct, fmtTemp, stripPct, stripRaw, TS } from '../lib/format';
import { nameMaps, useLibrary } from '../lib/library';
import { putPanel, putStrip } from '../lib/panel';
import { href } from '../lib/router';
import { AppCtx, useApp, useUnitName } from '../lib/store';
import type { Worlds } from '../lib/lw';
import { client } from '../lib/api';
import { errorText } from '../lib/copy';
import type { components } from '../schema.d.ts';
import { ContentSheet } from './ContentSheet';

const REGIONS: [string, string][] = [['auto', 'Auto'], ['bottom', 'Bottom'], ['lower_third', 'Lower third'], ['full', 'Full']];
const METHODS: [string, string][] = [['mean', 'Average'], ['vivid', 'Vivid'], ['dominant', 'Dominant']];

/** `POST /display/pause` body; 0 minutes means no limit, so none is sent. */
export const adjustBody = (delta_minutes: number) => ({ on: true, delta_minutes });
export const pauseBody = (on: boolean, minutes: number) => (on && minutes ? { on, minutes } : { on });

type Disp = components['schemas']['DisplayStatus'];
/** `POST /display/step` body: under a Living Window mode the unit picks what Previous/Next move (the world while one shows, else the scene). */
export const stepBody = (direction: 'prev' | 'next', d: Disp) => ({ direction, ...(isLw(d) ? { target: 'auto' as const } : {}) });
export const isLw = (d: Disp) => d.source === 'playlist' && !!d.playlist?.startsWith('lw-');
const KIND: Record<string, string> = { solid: 'Colour', text: 'Text', test_pattern: 'Test pattern', blank: 'Blank' };

/** Two-line label of what the panels show. `left`: whole seconds left of the playlist item; `world`: name of the world on show. */
export function nowLabel(d: Disp, names: { pages: Record<string, string>; playlists: Record<string, string> }, scene: string | undefined, kind: string | undefined, left: number | null, world?: string): { name: string; sub: string } {
  switch (d.source) {
    case 'notification': return { name: 'Message', sub: d.queued > 0 ? `${d.queued} more waiting` : 'Showing now' };
    case 'override': return { name: 'Override', sub: 'Temporary display' };
    case 'page': return { name: names.pages[d.page ?? ''] ?? d.page ?? 'Page', sub: 'Single page' };
    case 'content': return { name: 'Custom content', sub: KIND[kind ?? ''] ?? 'Fixed content' };
    case 'playlist': {
      const mode = lwMode(d.playlist);
      if (mode) return { name: scene ? nice(scene) : 'Living Window', sub: `${scene === 'weather' && world ? `${world} \u00b7 ` : ''}${lwModeName(mode)} mode` };
      const page = d.page ? names.pages[d.page] ?? d.page : null;
      const parts = [page, d.page_count ? `${(d.page_index ?? 0) + 1} of ${d.page_count}` : null, left != null ? `${left}${TS}s left` : null].filter(Boolean);
      return { name: names.playlists[d.playlist ?? ''] ?? d.playlist ?? 'Playlist', sub: parts.length ? parts.join(' \u00b7 ') : 'Nothing to show' };
    }
  }
}

/** Seconds left of the playlist item: counts down from when the status arrived, frozen while paused. */
function useItemLeft(d: Disp | undefined): number | null {
  const at = useRef<{ d: Disp | undefined; t: number }>({ d, t: Date.now() });
  if (at.current.d !== d) at.current = { d, t: Date.now() };
  const [, tick] = useState(0);
  const ms = d?.item_remaining_ms;
  const run = ms != null && !d?.paused;
  useEffect(() => {
    if (!run) return;
    const id = setInterval(() => tick((n) => n + 1), 1000);
    return () => clearInterval(id);
  }, [run, d]);
  if (ms == null) return null;
  return Math.max(0, Math.ceil((ms - (run ? Date.now() - at.current.t : 0)) / 1000));
}

export const canStep = (d: Disp) => d.source === 'notification' || (d.source !== 'override' && ((d.page_count ?? 0) > 1 || !!d.playlist?.startsWith('lw-')));

const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

/** The catalog's name for `id`; the list is fetched once, when first needed. */
function useWorldName(id: string | null | undefined): string | undefined {
  const [worlds, setWorlds] = useState<Worlds>([]);
  const need = !!id && !worlds.length;
  useEffect(() => {
    if (need) void client.GET('/lw/catalog').then((r) => r.data && setWorlds(r.data.worlds)).catch(() => {});
  }, [need]);
  return worlds.find((w) => w.id === id)?.name;
}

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
  const [msg, setMsg] = useState('');
  useLibrary(['pages', 'playlists']);
  const left = useItemLeft(full?.display);
  const onWorld = !!full && isLw(full.display) && full.lw?.scene === 'weather';
  const worldName = useWorldName(onWorld ? full.lw?.world : null);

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
  const label = nowLabel(display, names, full.lw?.scene, panel.content.type, left, worldName);
  const send = async (go: () => Promise<{ data?: unknown; response: Response }>) => {
    setMsg('');
    try { const r = await go(); if (!r.data) setMsg(r.response.status === 409 ? 'Nothing to step.' : errorText('generic', r.response.status, name)); } catch { setMsg(errorText('generic', 'network', name)); }
  };
  const step = (direction: 'prev' | 'next') => run(direction, () => send(() => client.POST('/display/step', { body: stepBody(direction, display) })));
  const skip = () => run('skip', () => send(() => client.POST('/display/step', { body: { direction: 'next', target: 'scene' } })));
  const paused = !!display.paused;
  const stepable = canStep(display);
  // A message over the Living Window keeps the control in place, so nothing jumps.
  const covered = display.source === 'notification' && panel.content.type === 'playlist' && panel.content.id.startsWith('lw-');
  const skipWhy = covered ? 'A message is showing' : full.lw?.loop_len === 1 ? 'Only one scene is on' : undefined;
  const effects = (caps?.strip_effects ?? ['solid']).map((e) => [e, cap(e)] as [string, string]);
  const motion = strip.effect === 'motion';
  const follows = motion || strip.effect === 'scene';
  const sampling = [REGIONS.find(([v]) => v === strip.sample_region)?.[1], METHODS.find(([v]) => v === strip.sample_method)?.[1], `${Math.round(strip.saturation * 100)}%`, motion ? null : `${strip.smoothing_ms}${TS}ms`].filter(Boolean).join(' \u00b7 ');
  const rpms = fans?.fans.map((f) => `${f.rpm}${TS}rpm`).join(', ');
  const fanMode = fans?.fans[0]?.mode.mode;
  const flag = stats.under_voltage_now ? 'Under-voltage now' : stats.throttled_now ? 'Throttling now' : null;

  return (
    <div class="nowgrid">
      <div class="nowl">
        <LedPreview src={{ mode: 'live' }} names={{ ...names.pages, ...names.playlists }} />
        <Group>
          <button type="button" class="row rowbtn pick" aria-label={`Choose what's shown. Now: ${label.name}, ${label.sub}`} onClick={() => setSheet(true)}>
            <span class="lbl">
              <span class="l1"><SourceChip source={display.source} lw={isLw(display)} /><span>{label.name}</span></span>
              <span class="sec">{label.sub}</span>
            </span>
            <span class="trw tr-c" aria-hidden="true"><IconChevr size={22} /></span>
          </button>
          <Transport paused={paused} until={display.paused_until} stepable={stepable} busy={busy} onStep={step} world={onWorld} onSkip={isLw(display) || covered ? skip : undefined} skipWhy={skipWhy}
            onAdjust={(d, key) => run(key, () => send(() => client.POST('/display/pause', { body: adjustBody(d) })))}
            onPause={(on, minutes, key) => run(key, () => send(() => client.POST('/display/pause', { body: pauseBody(on, minutes) })))} />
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
            {strip.effect === 'rainbow' ? <p class="help">Rainbow sets its own colours.</p> : follows ? <p class="help">{motion ? 'Motion moves with the picture and the weather.' : 'Scene takes its colours from the display.'}</p> : <ColourPicker value={strip.color} onChange={(color) => void putStrip(st, { color })} />}
          </div>
          {motion && (
            <div class="pad">
              <Slider label="Intensity" unit="%" min={0} max={100} step={5} value={strip.motion_intensity} onInput={() => {}} onCommit={(motion_intensity) => putStrip(st, { motion_intensity })} />
            </div>
          )}
          {follows && (
            <FoldRow title="Colour sampling" summary={sampling}>
              <p class="help">The strip follows the display (see Region). Living Window alerts and data scenes keep their own patterns.</p>
              <Select label="Region" value={strip.sample_region} onChange={(e) => void putStrip(st, { sample_region: e.currentTarget.value as typeof strip.sample_region })}>
                {REGIONS.map(([v, t]) => <option value={v}>{t}</option>)}
              </Select>
              <SegField name="strip-method" label="Colour pick" options={METHODS} value={strip.sample_method} onChange={(v) => void putStrip(st, { sample_method: v as typeof strip.sample_method })} />
              <Slider label="Saturation" unit="%" min={0} max={200} step={5} value={Math.round(strip.saturation * 100)} onInput={() => {}} onCommit={(v) => putStrip(st, { saturation: v / 100 })} />
              {!motion && <Slider label="Smoothing" unit="ms" min={0} max={2000} step={50} value={strip.smoothing_ms} onInput={() => {}} onCommit={(smoothing_ms) => putStrip(st, { smoothing_ms })} />}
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
