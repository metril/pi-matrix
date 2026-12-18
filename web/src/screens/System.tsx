import { useContext, useEffect, useRef, useState } from 'preact/hooks';
import { IconCopy, IconDownload, IconPower, IconReboot, IconUpload, IconWarning } from '../icons';
import { Button, Group, Row, Select, Slider, Textarea, TextField, Toggle } from '../components/controls';
import { ConfirmInline } from '../components/ConfirmInline';
import { Sheet } from '../components/Sheet';
import { Skeleton } from '../components/misc';
import { Setup } from './Setup';
import { client } from '../lib/api';
import { setToken } from '../lib/auth';
import { errorText } from '../lib/copy';
import { countryOptions } from '../lib/country';
import { TS } from '../lib/format';
import { putPanel } from '../lib/panel';
import { AppCtx, useApp, useUnitName } from '../lib/store';
import { backupName, capWarning, cap1, withGain, updateView, type ChannelStatus, type UpdateStatus } from '../lib/system';
import type { components } from '../schema.d.ts';

type Net = components['schemas']['NetworkStatus'];
type Ssh = components['schemas']['SshStatus'];
type Backup = components['schemas']['Backup'];
type LwSettings = components['schemas']['LwSettings'];
type Worlds = components['schemas']['LwWorldInfo'][];

export const connText = (n: Net) => (n.interface === 'wifi' ? `Wi-Fi ${n.ssid ?? ''}${n.signal_pct != null ? `, ${n.signal_pct}${TS}%` : ''}`.trim() : n.interface === 'ethernet' ? 'Ethernet' : 'Not connected');
export const sshText = (s: Ssh) => (s.enabled ? `On, ${s.keys.length} ${s.keys.length === 1 ? 'key' : 'keys'}` : 'Off');

type Target = 'app' | 'os';

function Channel({ title, target, c, unit, fallback, onInstalling }: { title: string; target: Target; c: ChannelStatus; unit: string; fallback: string; onInstalling: () => void }) {
  const [ask, setAsk] = useState(false);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState('');
  const v = updateView(c, fallback, unit);
  const inst = c.installed || fallback;
  const install = async () => {
    setBusy(true);
    setErr('');
    try {
      const r = await client.POST('/system/update', { body: { target } });
      if (r.response.status === 202) { onInstalling(); setAsk(false); }
      else { setAsk(false); setErr(errorText('update', r.response.status, unit)); }
    } catch { setErr(errorText('update', 'network', unit)); }
    setBusy(false);
  };
  return (
    <>
      <Row label={title} secondary={v.kind === 'uptodate' ? v.text : undefined}><span class="num">{inst || 'Unknown'}</span></Row>
      {v.kind === 'installing' && (
        <div class="pad" role="status">
          <p>{v.text}</p>
          <div class="meter ind" aria-hidden="true"><i /></div>
        </div>
      )}
      {v.kind === 'failed' && <div class="pad"><div class="alert warn"><IconWarning /><p>{v.text}</p></div></div>}
      {c.error && <div class="pad"><p class="help">{c.error}</p></div>}
      {(v.kind === 'unsupported' || v.kind === 'unknown') && <div class="pad"><p class="help">{v.text}</p></div>}
      {v.kind === 'available' && c.latest && (
        <div class="pad"><Button kind="primary" block onClick={() => setAsk(true)}>Install {title} {c.latest}</Button></div>
      )}
      {err && <div class="pad"><p class="errmsg" role="alert">{err}</p></div>}
      {c.latest && (
        <Sheet open={ask} onClose={() => setAsk(false)} title={`Install ${title} ${c.latest}?`}>
          <p>{target === 'os' ? `${cap1(unit)} restarts when done and is offline for about a minute.` : `${cap1(unit)} restarts the app when done and is offline for a few seconds.`} If it doesn't start properly, it returns to {inst}.</p>
          <div class="acts"><Button kind="primary" busy={busy} onClick={() => void install()}>Install {c.latest}</Button><Button onClick={() => setAsk(false)}>Cancel</Button></div>
        </Sheet>
      )}
    </>
  );
}

function Updates({ unit, installed }: { unit: string; installed: string }) {
  const st = useContext(AppCtx);
  const live = useApp((s) => s.full?.update);
  const [u, setU] = useState<UpdateStatus | null>(live ?? null);
  useEffect(() => { if (live) setU(live); }, [live]);
  useEffect(() => {
    void client.GET('/system/update').then((r) => r.data && setU(r.data)).catch(() => {});
  }, []);
  if (!u) return <Group title="Updates"><div class="pad"><Skeleton rows={2} /></div></Group>;
  const auto = async (a: boolean) => {
    try {
      const r = await client.PUT('/system/update', { body: { auto: a } });
      if (r.data) setU(r.data);
      else st.set({ toast: errorText('update', r.response.status, unit) });
    } catch { st.set({ toast: errorText('update', 'network', unit) }); }
  };
  const busy = (t: Target) => () => setU({ ...u, [t]: { ...u[t], state: 'installing' } });
  return (
    <Group title="Updates">
      <Channel title="App" target="app" c={u.app} unit={unit} fallback={installed} onInstalling={busy('app')} />
      <Channel title="OS" target="os" c={u.os} unit={unit} fallback="" onInstalling={busy('os')} />
      <Row label="Install updates nightly"><Toggle label="Install updates nightly" checked={u.auto} disabled={u.app.state === 'unsupported' && u.os.state === 'unsupported'} reason="Not available on this system" onChange={(a) => void auto(a)} /></Row>
    </Group>
  );
}

function Network({ unit }: { unit: string }) {
  const st = useContext(AppCtx);
  const [n, setN] = useState<Net | null>(null);
  const [open, setOpen] = useState(false);
  const [countries] = useState(() => countryOptions(globalThis.navigator?.language ?? 'en'));
  const load = () => void client.GET('/system/network').then((r) => r.data && setN(r.data)).catch(() => {});
  useEffect(load, []);
  const country = n?.country ? (countries.find(([c]) => c === n.country)?.[1] ?? n.country) : 'Not set';
  return (
    <Group title="Network">
      {n ? (
        <>
          <Row label="Connection"><span class="num">{connText(n)}</span></Row>
          <Row label="Address"><span class="num">{n.ipv4 ?? 'None'}</span></Row>
          <Row label="Country"><span class="num">{country}</span></Row>
          <Row label="Time zone"><span class="num">{n.timezone ?? 'Not set'}</span></Row>
          <div class="pad"><Button onClick={() => setOpen(true)}>Change network settings</Button></div>
          <Sheet open={open} onClose={() => { setOpen(false); load(); }} title={`${cap1(unit)} network`}>
            <Setup embedded initial={n} onDone={() => { setOpen(false); load(); void client.GET('/health').then((r) => r.data && st.set({ health: r.data })).catch(() => {}); }} />
          </Sheet>
        </>
      ) : <div class="pad"><Skeleton rows={3} /></div>}
    </Group>
  );
}

function Display() {
  const st = useContext(AppCtx);
  const panel = useApp((s) => s.full?.panel);
  const [cap, setCap] = useState(panel?.brightness_cap ?? 50);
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
    <Group title="Display">
      <div class="pad">
        <Slider label="Brightness cap" unit="%" min={1} max={100} value={panel?.brightness_cap ?? 50} onInput={setCap} onCommit={async (v) => { if (!(await putPanel(st, { brightness_cap: v }))) setCap(st.get().full?.panel.brightness_cap ?? 50); }} />
        <p class="help">Maximum panel brightness. The brightness control on Now works within this limit.</p>
        {warn && <div class="alert warn mt12"><IconWarning /><p>{warn}</p></div>}
      </div>
      <div class="pad">
        {['Red', 'Green', 'Blue'].map((c, i) => (
          <Slider key={c} label={`White balance ${c}`} unit="%" min={50} max={100} value={Math.round(gains[i] * 100)} onInput={() => {}} onCommit={(v) => void commitWb(i, v)} />
        ))}
        <p class="help">Evens out colour differences between panel batches.</p>
        <Button class="mt12" onClick={() => { void putPanel(st, { white_balance: [1, 1, 1] }); }}>Reset</Button>
      </div>
    </Group>
  );
}

function Remote({ unit }: { unit: string }) {
  const st = useContext(AppCtx);
  const [s, setS] = useState<Ssh | null>(null);
  const [loadErr, setLoadErr] = useState('');
  const [text, setText] = useState('');
  const [err, setErr] = useState('');
  const [busy, setBusy] = useState(false);
  const load = () => void client.GET('/system/ssh-key').then((r) => { if (r.data) { setS(r.data); setLoadErr(''); } else setLoadErr(errorText('generic', r.response.status, unit)); }).catch(() => setLoadErr(errorText('generic', 'network', unit)));
  useEffect(load, []);
  const save = async () => {
    setBusy(true);
    setErr('');
    try {
      const r = await client.PUT('/system/ssh-key', { body: { keys: text } });
      if (r.response.status === 204) { setText(''); st.set({ toast: 'SSH keys saved' }); load(); }
      else if (r.response.status === 422) setErr("One of these lines isn't a valid public key.");
      else setErr(errorText('generic', r.response.status, unit));
    } catch { setErr(errorText('generic', 'network', unit)); }
    setBusy(false);
  };
  const off = async () => {
    try {
      const r = await client.DELETE('/system/ssh-key');
      if (r.response.status === 204) { st.set({ toast: 'SSH is off' }); load(); }
      else st.set({ toast: errorText('generic', r.response.status, unit) });
    } catch { st.set({ toast: errorText('generic', 'network', unit) }); }
  };
  return (
    <Group title="Remote access (SSH)">
      {loadErr && !s && <div class="pad"><p class="errmsg" role="alert">{loadErr}</p></div>}
      {s && <Row label="Status"><span class="num">{sshText(s)}</span></Row>}
      {s?.keys.map((k) => (
        <Row key={k.fingerprint} label={`${k.type} ${k.comment}`.trim()} secondary={<span class="mono">{k.fingerprint}</span>} />
      ))}
      <div class="pad">
        <Textarea class="mono" label="Public keys" rows={6} placeholder="ssh-ed25519 AAAA... you@laptop" value={text} error={err} spellcheck={false} autocapitalize="none" autocorrect="off" onInput={(e) => setText(e.currentTarget.value)} helper={`Saving replaces all keys on ${unit}. Key login only, port 48448, user root.`} />
        <div class="acts mt12">
          <Button kind="primary" busy={busy} disabled={!text.trim()} onClick={() => void save()}>Save keys</Button>
          {s?.enabled && <ConfirmInline label="Turn SSH off" question={`Turn SSH off on ${unit}?`} confirmLabel="Turn off" onConfirm={() => void off()} />}
        </div>
      </div>
    </Group>
  );
}

// Re-read the settings right before writing so another editor's change is not reverted.
async function putLw(patch: Partial<LwSettings>) {
  const cur = await client.GET('/lw/settings');
  if (!cur.data) return cur;
  return client.PUT('/lw/settings', { body: { ...cur.data, ...patch } });
}

const lines = (t: string) => t.split('\n').map((x) => x.trim()).filter(Boolean);

function TimeServers({ unit }: { unit: string }) {
  const st = useContext(AppCtx);
  const [lw, setLw] = useState<LwSettings | null>(null);
  const [pri, setPri] = useState('');
  const [bak, setBak] = useState('');
  const [dhcp, setDhcp] = useState(true);
  const [err, setErr] = useState('');
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    void client.GET('/lw/settings').then((r) => {
      if (!r.data) return;
      setLw(r.data);
      setPri(r.data.time.primary.join('\n'));
      setBak(r.data.time.backup.join('\n'));
      setDhcp(r.data.time.dhcp_backups);
    }).catch(() => {});
  }, []);
  if (!lw) return null;
  const save = async () => {
    setBusy(true);
    setErr('');
    try {
      const r = await putLw({ time: { primary: lines(pri), backup: lines(bak), dhcp_backups: dhcp } });
      if (r.data) { setLw(r.data); st.set({ toast: 'Time servers saved' }); }
      else if (r.response.status === 422) setErr('Use up to 4 main and 8 backup host names or IP addresses.');
      else setErr(errorText('generic', r.response.status, unit));
    } catch { setErr(errorText('generic', 'network', unit)); }
    setBusy(false);
  };
  return (
    <Group title="Time servers">
      <div class="pad">
        <Textarea class="mono" label="Main servers" rows={2} value={pri} spellcheck={false} autocapitalize="none" onInput={(e) => setPri(e.currentTarget.value)} helper="One per line, up to 4." />
        <Textarea class="mono" label="Backup servers" rows={3} value={bak} error={err} spellcheck={false} autocapitalize="none" onInput={(e) => setBak(e.currentTarget.value)} helper="One per line, up to 8. Empty lists use Google time." />
      </div>
      <Row label="Use servers from the network as backups"><Toggle label="Use servers from the network as backups" checked={dhcp} onChange={setDhcp} /></Row>
      <div class="pad"><Button kind="primary" busy={busy} onClick={() => void save()}>Save time servers</Button></div>
    </Group>
  );
}

const TUNE = [
  ['brightness', 'Photo brightness', -0.2, 0.2, 0.01, 0],
  ['contrast', 'Photo contrast', 0.5, 1.5, 0.05, 1],
  ['saturation', 'Photo saturation', 0, 2, 0.05, 1],
  ['warmth', 'Photo warmth', -1, 1, 0.05, 0],
  ['tint', 'Photo tint', -1, 1, 0.05, 0],
  ['sharpen', 'Photo sharpening', 0, 1, 0.05, 0.3],
  ['colors', 'Palette colours', 8, 64, 1, 24],
  ['auto_levels_strength', 'Auto contrast strength', 0, 1, 0.05, 1],
  ['highlight_rolloff', 'Highlight roll-off', 0, 1, 0.05, 0],
] as const;

function GalleryPreview({ k }: { k: string }) {
  const [u, setU] = useState('');
  const [w, setW] = useState(0);
  useEffect(() => {
    let dead = false;
    const t = setTimeout(() => {
      void client.GET('/preview', { params: { query: { scale: 1 } }, parseAs: 'blob' }).then((r) => {
        if (!dead && r.data) setU((o) => { if (o) URL.revokeObjectURL(o); return URL.createObjectURL(r.data as Blob); });
      }).catch(() => {});
    }, 1000);
    return () => { dead = true; clearTimeout(t); };
  }, [k]);
  useEffect(() => () => setU((o) => { if (o) URL.revokeObjectURL(o); return ''; }), []);
  if (!u) return null;
  return <img src={u} alt="Panel preview" onLoad={(e) => setW(e.currentTarget.naturalWidth)} style={{ imageRendering: 'pixelated', width: w ? `${w * 2}px` : undefined, maxWidth: '100%' }} />;
}

function MosaicGallery({ unit }: { unit: string }) {
  const st = useContext(AppCtx);
  const [lw, setLw] = useState<LwSettings | null>(null);
  const [d, setD] = useState({ base_url: '', group_id: '', endpoint_id: 'pi-matrix', key: '', hosts: '' });
  const [err, setErr] = useState('');
  const [busy, setBusy] = useState(false);
  const load = (v: LwSettings) => {
    setLw(v);
    setD({ base_url: v.mosaic.base_url, group_id: v.mosaic.group_id, endpoint_id: v.mosaic.endpoint_id, key: '', hosts: v.images.allowed_hosts.join('\n') });
  };
  useEffect(() => {
    void client.GET('/lw/settings').then((r) => r.data && load(r.data)).catch(() => {});
  }, []);
  if (!lw?.enabled) return null;
  const save = async (extra: { clear_api_key?: boolean } = {}) => {
    setBusy(true);
    setErr('');
    try {
      const mosaic = { ...lw.mosaic, base_url: d.base_url.trim(), group_id: d.group_id.trim(), endpoint_id: d.endpoint_id.trim(), ...(d.key ? { api_key: d.key } : {}), ...extra };
      const r = await putLw({ mosaic, images: { allowed_hosts: lines(d.hosts) } });
      if (r.data) { load(r.data); st.set({ toast: 'Gallery saved' }); }
      else if (r.response.status === 422) setErr((r.error as { message?: string } | undefined)?.message ?? 'Check the Mosaic settings.');
      else setErr(errorText('generic', r.response.status, unit));
    } catch { setErr(errorText('generic', 'network', unit)); }
    setBusy(false);
  };
  type G = LwSettings['gallery'];
  const setN = (k: 'shadow_gamma' | 'floor_day' | 'floor_night' | 'landscape_threshold' | 'bar_darken' | 'dither_strength' | 'min_hold_s' | 'motion_speed', v: string) => {
    const n = Number(v);
    if (v.trim() !== '' && Number.isFinite(n) && n !== lw.gallery[k]) void setG({ [k]: n });
  };
  const reset = async () => {
    const r = await client.POST('/lw/gallery/reset');
    if (r.data) { setLw(r.data); st.set({ toast: 'Gallery defaults restored' }); } else setErr(errorText('generic', r.response.status, unit));
  };
  const setG = async (g: Partial<LwSettings['gallery']>) => {
    const r = await putLw({ gallery: { ...lw.gallery, ...g } });
    if (r.data) { setLw(r.data); st.set({ toast: 'Saved' }); } else setErr(errorText('generic', r.response.status, unit));
  };
  return (
    <Group title="Gallery">
      <div class="pad">
        <TextField label="Mosaic address" value={d.base_url} inputMode="url" spellcheck={false} autocapitalize="none" placeholder="http://mosaic.local:8000" onInput={(e) => setD({ ...d, base_url: e.currentTarget.value })} helper="Plain http works only on your own network. Empty turns the feed off." />
        <TextField label="Mosaic group" value={d.group_id} spellcheck={false} autocapitalize="none" onInput={(e) => setD({ ...d, group_id: e.currentTarget.value })} />
        <TextField label="Display name" value={d.endpoint_id} spellcheck={false} autocapitalize="none" onInput={(e) => setD({ ...d, endpoint_id: e.currentTarget.value })} helper="Letters, digits, - and _." />
        <TextField label="Mosaic API key" type="password" autocomplete="new-password" value={d.key} placeholder={lw.mosaic.has_api_key ? 'Saved' : ''} onInput={(e) => setD({ ...d, key: e.currentTarget.value })} helper="Stored on the unit and never shown again. Leave blank to keep it." />
        <Textarea class="mono" label="Other image hosts" rows={2} value={d.hosts} error={err} spellcheck={false} autocapitalize="none" onInput={(e) => setD({ ...d, hosts: e.currentTarget.value })} helper="One per line, up to 8. The Mosaic host is always allowed." />
        <div class="acts">
          <Button kind="primary" busy={busy} onClick={() => void save()}>Save gallery</Button>
          {lw.mosaic.has_api_key && <Button disabled={busy} onClick={() => void save({ clear_api_key: true })}>Remove key</Button>}
        </div>
        <Select label="Gallery palette" value={lw.gallery.palette} onChange={(e) => void setG({ palette: e.currentTarget.value as 'fixed' | 'adaptive' })} helper="Adaptive picks 24 colours from each photo.">
          <option value="fixed">Fixed</option>
          <option value="adaptive">Adaptive</option>
        </Select>
        <Select label="Portrait photos" value={lw.gallery.portrait} onChange={(e) => void setG({ portrait: e.currentTarget.value as 'crop_fit' | 'skip' | 'fit' | 'crop' })} helper="Crop and fit: a square crop over a blurred copy. Skip keeps the last landscape photo.">
          <option value="crop_fit">Crop and fit</option>
          <option value="skip">Skip</option>
          <option value="fit">Fit with bars</option>
          <option value="crop">Wide crop</option>
        </Select>
        <Select label="Portrait crop shape" value={lw.gallery.portrait_crop_aspect} onChange={(e) => void setG({ portrait_crop_aspect: e.currentTarget.value as G['portrait_crop_aspect'] })} helper="Width over height of the crisp part.">
          <option value="1:1">1:1</option>
          <option value="4:5">4:5</option>
          <option value="3:4">3:4</option>
        </Select>
        <Select label="Landscape photos" value={lw.gallery.landscape} onChange={(e) => void setG({ landscape: e.currentTarget.value as G['landscape'] })} helper="Crop fills the panel with a 2:1 slice; fit shows the whole photo with bars.">
          <option value="crop">Crop to 2:1</option>
          <option value="fit">Fit whole photo</option>
        </Select>
        <TextField label="Landscape threshold" type="number" inputMode="decimal" step={0.05} min={1} max={2} value={lw.gallery.landscape_threshold} onChange={(e) => setN('landscape_threshold', e.currentTarget.value)} helper="Photos wider than this (width over height) count as landscape (1 to 2)." />
        <Select label="Bar fill" value={lw.gallery.bar_fill} onChange={(e) => void setG({ bar_fill: e.currentTarget.value as G['bar_fill'] })}>
          <option value="blur">Blurred copy</option>
          <option value="solid_dominant">Dominant colour</option>
          <option value="black">Black</option>
        </Select>
        <TextField label="Bar darkening" type="number" inputMode="numeric" step={1} min={0} max={80} value={lw.gallery.bar_darken} onChange={(e) => setN('bar_darken', e.currentTarget.value)} helper="Percent (0 to 80)." />
        <Select label="Crop focus" value={lw.gallery.focus} onChange={(e) => void setG({ focus: e.currentTarget.value as G['focus'] })} helper="Auto follows the detail in portraits and centres landscapes.">
          <option value="auto">Auto</option>
          <option value="center">Centre</option>
          <option value="top">Top</option>
          <option value="upper_third">Upper third</option>
        </Select>
        <Select label="Photo motion" value={lw.gallery.motion} onChange={(e) => void setG({ motion: e.currentTarget.value as G['motion'] })} helper="Off keeps the photo still. Follow Mosaic drifts only while Mosaic has Ken Burns on.">
          <option value="off">Off</option>
          <option value="ken_burns">Ken Burns</option>
          <option value="follow_mosaic">Follow Mosaic</option>
        </Select>
        <TextField label="Motion speed" type="number" inputMode="decimal" step={0.05} min={0.25} max={4} value={lw.gallery.motion_speed} onChange={(e) => setN('motion_speed', e.currentTarget.value)} helper="0.25 to 4." />
        <TextField label="Minimum hold" type="number" inputMode="numeric" step={1} min={0} max={3600} value={lw.gallery.min_hold_s} onChange={(e) => setN('min_hold_s', e.currentTarget.value)} helper="Seconds a photo stays up; a sooner Mosaic switch keeps it. 0 follows Mosaic exactly." />
        <Row label="Photo auto contrast"><Toggle label="Photo auto contrast" checked={lw.gallery.auto_levels} onChange={(a) => void setG({ auto_levels: a })} /></Row>
        <TextField label="Photo shadow lift" type="number" inputMode="decimal" step={0.05} min={0.4} max={1} value={lw.gallery.shadow_gamma} onChange={(e) => setN('shadow_gamma', e.currentTarget.value)} helper="Lower brightens shadows more (0.4 to 1)." />
        <TextField label="Photo floor, day" type="number" inputMode="decimal" step={0.01} min={0} max={0.6} value={lw.gallery.floor_day} onChange={(e) => setN('floor_day', e.currentTarget.value)} helper="Darkest level of a photo by day (0 to 0.6)." />
        <TextField label="Photo floor, night" type="number" inputMode="decimal" step={0.01} min={0} max={0.6} value={lw.gallery.floor_night} onChange={(e) => setN('floor_night', e.currentTarget.value)} />
        <Select label="Gallery dither" value={lw.gallery.dither} onChange={(e) => void setG({ dither: e.currentTarget.value as G['dither'] })}>
          <option value="bayer">Bayer</option>
          <option value="floyd_steinberg">Floyd-Steinberg</option>
          <option value="none">None</option>
        </Select>
        <TextField label="Dither strength" type="number" inputMode="decimal" step={0.05} min={0} max={1} value={lw.gallery.dither_strength} onChange={(e) => setN('dither_strength', e.currentTarget.value)} helper="0 to 1." />
        <GalleryPreview k={JSON.stringify(lw.gallery)} />
        {TUNE.map(([k, label, min, max, step, def]) => (
          <Slider key={k} label={label} min={min} max={max} step={step} value={lw.gallery[k] ?? def} onInput={() => {}} onCommit={(v) => setG({ [k]: v })} />
        ))}
        <div class="acts"><Button disabled={busy} onClick={() => void reset()}>Reset gallery defaults</Button></div>
      </div>
    </Group>
  );
}

const SEASON_DEFAULTS = {
  winter: ['snowvillage', 'alpine', 'aurora', 'skyline'],
  spring: ['lakeside', 'forest', 'terrace', 'marsh', 'farm'],
  summer: ['coast', 'reef', 'desert', 'harbor', 'rail'],
  autumn: ['forest', 'farm', 'lamp', 'tide', 'skyline'],
};
const MAX_WORLDS = 20;

function WorldList({ title, value, defaults, worlds, error, onSave }: { title: string; error?: string; value: string[]; defaults: string[]; worlds: Worlds; onSave: (v: string[]) => void }) {
  const [draft, setDraft] = useState(value);
  useEffect(() => setDraft(value), [value.join(',')]);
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

function LivingWindow({ unit }: { unit: string }) {
  const st = useContext(AppCtx);
  const [lw, setLw] = useState<LwSettings | null>(null);
  const [worlds, setWorlds] = useState<Worlds>([]);
  const [err, setErr] = useState('');
  const [rotErr, setRotErr] = useState<{ field: string; message: string } | null>(null);
  useEffect(() => {
    void client.GET('/lw/settings').then((r) => r.data && setLw(r.data)).catch(() => {});
    void client.GET('/lw/catalog').then((r) => r.data && setWorlds(r.data.worlds)).catch(() => {});
  }, []);
  if (!lw) return null;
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
  const f0 = lw.floor ?? { day: 0.5, night: 0.22, chroma_boost: 1.6, spread: 0 };
  const fl = { ...f0, adaptive: f0.adaptive ?? false, lux_low: f0.lux_low ?? 3, lux_high: f0.lux_high ?? 25 };
  const setFloor = (k: 'day' | 'night' | 'chroma_boost' | 'spread' | 'lux_low' | 'lux_high', v: string) => {
    const n = parseFloat(v);
    if (Number.isFinite(n) && n !== fl[k]) void put({ floor: { ...fl, [k]: n } });
  };
  return (
    <Group title="Living Window">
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
        <TextField label="Floor, day" type="number" inputMode="decimal" step={0.01} min={0} max={0.8} value={fl.day} onChange={(e) => setFloor('day', e.currentTarget.value)} helper="Brightness lift for dark pixels (0 to 0.8)." />
        <TextField label="Floor, night" type="number" inputMode="decimal" step={0.01} min={0} max={0.8} value={fl.night} onChange={(e) => setFloor('night', e.currentTarget.value)} />
        <TextField label="Floor chroma boost" type="number" inputMode="decimal" step={0.05} min={1} max={2} value={fl.chroma_boost} onChange={(e) => setFloor('chroma_boost', e.currentTarget.value)} helper="Colour saturation boost for lifted pixels (1 to 2)." />
        <TextField label="Floor spread" type="number" inputMode="decimal" step={0.01} min={0} max={0.3} value={fl.spread} onChange={(e) => setFloor('spread', e.currentTarget.value)} helper="Keeps dark layers distinct instead of flattening them (0 to 0.3)." />
        <Row label="Adaptive floor"><Toggle label="Adaptive floor" checked={fl.adaptive} onChange={(a) => void put({ floor: { ...fl, adaptive: a } })} /></Row>
        <TextField label="Adaptive floor, night below (lux)" type="number" inputMode="decimal" step={1} min={0.1} max={100000} value={fl.lux_low} onChange={(e) => setFloor('lux_low', e.currentTarget.value)} helper="Needs an illuminance sensor in Home Assistant. Falls back to time of day without a fresh reading." />
        <TextField label="Adaptive floor, day above (lux)" type="number" inputMode="decimal" step={10} min={0.1} max={100000} value={fl.lux_high} onChange={(e) => setFloor('lux_high', e.currentTarget.value)} helper="Between the two the floor blends smoothly (log scale)." />
        <Select label="Temperature unit" value={lw.temp_unit} error={err} onChange={(e) => void put({ temp_unit: e.currentTarget.value as typeof lw.temp_unit })} helper="Automatic follows Home Assistant.">
          <option value="auto">Automatic</option>
          <option value="c">Celsius</option>
          <option value="f">Fahrenheit</option>
        </Select>
      </div>
    </Group>
  );
}

function BackupGroup({ unit, name }: { unit: string; name: string }) {
  const st = useContext(AppCtx);
  const [pending, setPending] = useState<Backup | null>(null);
  const [err, setErr] = useState('');
  const [busy, setBusy] = useState(false);
  const file = useRef<HTMLInputElement>(null);
  const download = async () => {
    setErr('');
    try {
      const r = await client.GET('/system/backup', { parseAs: 'text' });
      if (r.response.ok && typeof r.data === 'string') {
        const a = document.createElement('a');
        const url = URL.createObjectURL(new Blob([r.data], { type: 'application/json' }));
        a.href = url;
        a.download = backupName(name);
        a.click();
        setTimeout(() => URL.revokeObjectURL(url), 1000);
        st.set({ toast: 'Backup downloaded' });
      } else setErr(errorText('restore', r.response.status, unit));
    } catch { setErr(errorText('generic', 'network', unit)); }
  };
  const pick = async (f: File | undefined) => {
    if (!f) return;
    setErr('');
    if (f.size > 96 * 1024 * 1024) { setErr(errorText('restore', 413, unit)); if (file.current) file.current.value = ''; return; }
    try {
      const j = JSON.parse(await f.text()) as Backup;
      if (j?.format !== 1 || typeof j.app_version !== 'string') throw new Error('bad');
      setPending(j);
    } catch { setErr(errorText('restore', 422, unit)); }
    if (file.current) file.current.value = '';
  };
  const restore = async () => {
    if (!pending) return;
    setBusy(true);
    try {
      const r = await client.POST('/system/restore', { body: pending });
      if (r.response.status === 204) st.set({ toast: 'Backup restored' });
      else setErr(errorText('restore', r.response.status, unit));
    } catch { setErr(errorText('generic', 'network', unit)); }
    setBusy(false);
    setPending(null);
  };
  return (
    <Group title="Backup">
      <div class="pad">
        <div class="acts">
          <Button icon={<IconDownload />} onClick={() => void download()}>Download backup</Button>
          <Button icon={<IconUpload />} onClick={() => file.current?.click()}>Restore...</Button>
          <input ref={file} type="file" accept="application/json,.json" hidden onChange={(e) => void pick(e.currentTarget.files?.[0])} />
        </div>
        <p class="help">Settings, pages, playlists and media. Not Wi-Fi, SSH keys or paired browsers.</p>
        {err && <p class="errmsg" role="alert">{err}</p>}
      </div>
      <Sheet open={!!pending} onClose={() => setPending(null)} title="Restore backup?">
        <p>Replace {unit}'s settings, pages, playlists and media with this backup from {pending?.app_version}?</p>
        <div class="acts"><Button kind="danger" busy={busy} onClick={() => void restore()}>Restore backup</Button><Button onClick={() => setPending(null)}>Cancel</Button></div>
      </Sheet>
    </Group>
  );
}

export function System() {
  const st = useContext(AppCtx);
  const name = useUnitName();
  const health = useApp((s) => s.health);
  const caps = useApp((s) => s.caps);
  const conn = useApp((s) => s.conn.kind);
  const full = useApp((s) => s.full);
  const unit = health?.hostname || 'this unit';
  const [askReboot, setAskReboot] = useState(false);
  const [askOff, setAskOff] = useState(false);
  const [restarting, setRestarting] = useState(false);
  const [sawLost, setSawLost] = useState(false);
  const [copied, setCopied] = useState('');
  const host = globalThis.location?.host ?? '';
  useEffect(() => {
    if (!copied) return;
    const t = setTimeout(() => setCopied(''), 2000);
    return () => clearTimeout(t);
  }, [copied]);
  useEffect(() => {
    if (!restarting) return;
    if (conn !== 'live') setSawLost(true);
    else if (sawLost) { setRestarting(false); setSawLost(false); }
  }, [conn, restarting, sawLost]);

  const reboot = async () => {
    setAskReboot(false);
    try {
      const r = await client.POST('/system/reboot');
      if (r.response.status === 202) setRestarting(true);
      else st.set({ toast: errorText('generic', r.response.status, unit) });
    } catch { st.set({ toast: errorText('generic', 'network', unit) }); }
  };
  const shutdown = async () => {
    setAskOff(false);
    try {
      const r = await client.POST('/system/shutdown');
      if (r.response.status === 202) st.set({ power: 'pending' });
      else st.set({ toast: errorText('generic', r.response.status, unit) });
    } catch { st.set({ toast: errorText('generic', 'network', unit) }); }
  };
  const copy = async () => {
    try { await navigator.clipboard.writeText(host); setCopied('Copied'); } catch { setCopied("Couldn't copy"); }
  };

  if (restarting) {
    return (
      <div class="restart" role="status">
        <h1 class="title">Restarting {unit}.</h1>
        <p>This page reconnects by itself.</p>
        <div class="meter ind" aria-hidden="true"><i /></div>
      </div>
    );
  }
  return (
    <div>
      <h1 class="title">System</h1>
      <Group title="Unit">
        <Row label="Name"><span class="num">{health?.hostname ?? name}</span></Row>
        <Row label="Address" secondary={copied || undefined}>
          <span class="num">{host}</span>
          <button type="button" class="iconbtn" aria-label="Copy address" title="Copy address" onClick={() => void copy()}><IconCopy /></button>
        </Row>
        <Row label="Serial"><span class="mono">{health?.unit_id ?? ''}</span></Row>
        <Row label="Version"><span class="num">{health?.version ?? ''}</span></Row>
        <Row label="API version"><span class="num">{caps?.api_version ?? ''}</span></Row>
      </Group>
      <Updates unit={unit} installed={health?.version ?? ''} />
      <Network unit={unit} />
      {full ? <Display /> : <Group title="Display"><div class="pad"><Skeleton rows={3} /></div></Group>}
      {(caps?.api_version ?? 0) >= 2 && <LivingWindow unit={unit} />}
      {(caps?.api_version ?? 0) >= 2 && <MosaicGallery unit={unit} />}
      {(caps?.api_version ?? 0) >= 2 && <TimeServers unit={unit} />}
      <Remote unit={unit} />
      <BackupGroup unit={unit} name={name} />
      <Group title="This browser">
        <div class="pad">
          <Button onClick={() => setToken(null)}>Forget this browser</Button>
          <p class="help">The unit keeps the pairing until it is reset.</p>
        </div>
      </Group>
      <div class="pad">
        <Button kind="danger" icon={<IconReboot />} onClick={() => setAskReboot(true)}>Reboot {unit}</Button>
        <Button kind="danger" icon={<IconPower />} onClick={() => setAskOff(true)}>Shut down {unit}</Button>
      </div>
      <Sheet open={askReboot} onClose={() => setAskReboot(false)} title={`Reboot ${unit}?`}>
        <p>{cap1(unit)} is offline for about a minute while it restarts.</p>
        <div class="acts"><Button kind="danger" onClick={() => void reboot()}>Reboot {unit}</Button><Button onClick={() => setAskReboot(false)}>Cancel</Button></div>
      </Sheet>
      <Sheet open={askOff} onClose={() => setAskOff(false)} title={`Shut down ${unit}?`}>
        <p>The panels, strip and web page stop. To start it again, unplug it and plug it back in.</p>
        <div class="acts"><Button kind="danger" onClick={() => void shutdown()}>Shut down</Button><Button onClick={() => setAskOff(false)}>Cancel</Button></div>
      </Sheet>
    </div>
  );
}
