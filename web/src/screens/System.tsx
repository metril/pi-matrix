import { useContext, useEffect, useRef, useState } from 'preact/hooks';
import { IconCopy, IconDownload, IconPower, IconReboot, IconUpload, IconWarning } from '../icons';
import { Button, Fold, Group, Row, SegField, Select, Textarea, TextField, Toggle } from '../components/controls';
import { ConfirmInline } from '../components/ConfirmInline';
import { Sheet } from '../components/Sheet';
import { Skeleton } from '../components/misc';
import { Security } from './Security';
import { Setup } from './Setup';
import { client } from '../lib/api';
import { setToken } from '../lib/auth';
import { errorText } from '../lib/copy';
import { countryOptions } from '../lib/country';
import { changeNetwork, createLoader } from '../lib/network';
import { TS } from '../lib/format';
import { lines, putLw, type LwSettings } from '../lib/lw';
import { AppCtx, useApp, useUnitName } from '../lib/store';
import { backupName, cap1, checkResult, updateView, type ChannelStatus, type UpdateStatus } from '../lib/system';
import { pairedTokens } from '../lib/tls';
import type { components } from '../schema.d.ts';

type Net = components['schemas']['NetworkStatus'];
type NetPriority = components['schemas']['NetPriority'];
type Ssh = components['schemas']['SshStatus'];
type Tok = components['schemas']['TokenInfo'];
type Ptp = components['schemas']['PtpStatus'];
type PtpTransport = components['schemas']['LwPtpTransport'];

export const sshText = (s: Ssh) => (s.enabled ? `On, ${s.keys.length} ${s.keys.length === 1 ? 'key' : 'keys'}` : 'Off');

/** One-line PTP status for the time-servers fold. */
export function ptpText(p: Ptp): string {
  const off = p.offset_ns == null ? '' : Math.abs(p.offset_ns) < 1000 ? `${p.offset_ns} ns` : `${Math.round(p.offset_ns / 1000)} µs`;
  switch (p.state) {
    case 'unavailable': return 'Not available on this OS';
    case 'wifi': return 'Off on Wi-Fi';
    case 'off': return p.enabled ? 'Waiting for a wired link' : 'Off';
    case 'no_master': return 'No master, using NTP';
    case 'acquiring': return 'Master found, checking it is stable';
    case 'locking': return 'Switching to PTP';
    case 'fallback': return 'Lost the master, using NTP';
    case 'ptp': return `Locked to ${p.gm_identity ?? 'master'}${off ? `, offset ${off}` : ''}`;
  }
}

type Target = 'app' | 'os';

function Channel({ title, target, c, unit, fallback, checked, onInstalling }: { title: string; target: Target; c: ChannelStatus; unit: string; fallback: string; checked: boolean; onInstalling: () => void }) {
  const [ask, setAsk] = useState(false);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState('');
  const st = useContext(AppCtx);
  const v = updateView(c, fallback, unit, checked);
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
  const copyCmd = async (t: string) => {
    try { await navigator.clipboard.writeText(t); st.set({ toast: 'Command copied' }); } catch { st.set({ toast: "Couldn't copy" }); }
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
      {v.kind === 'manual' && (
        <div class="pad">
          <div class="alert warn"><IconWarning /><p>{v.text}</p></div>
          {v.cmd && (
            <div class="cmdrow">
              <code class="cmd">{v.cmd}</code>
              <button type="button" class="iconbtn" aria-label="Copy command" title="Copy command" onClick={() => void copyCmd(v.cmd!)}><IconCopy /></button>
            </div>
          )}
        </div>
      )}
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
  const [checking, setChecking] = useState(false);
  const [result, setResult] = useState('');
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
  const check = async () => {
    setChecking(true); setResult('');
    try {
      const r = await client.POST('/system/update/check');
      if (r.data) { setU(r.data); setResult(checkResult(r.data, installed, unit)); }
      else setResult("Couldn't check for updates");
    } catch { setResult("Couldn't check for updates"); }
    setChecking(false);
  };
  const busy = (t: Target) => () => setU({ ...u, [t]: { ...u[t], state: 'installing' } });
  const checked = u.last_check_ok != null;
  return (
    <Group title="Updates">
      <Channel title="App" target="app" c={u.app} unit={unit} fallback={installed} checked={checked} onInstalling={busy('app')} />
      <Channel title="OS" target="os" c={u.os} unit={unit} fallback="" checked={checked} onInstalling={busy('os')} />
      <div class="pad acts"><Button busy={checking} onClick={() => void check()}>Check for updates</Button>{result && <span class="muted" role="status">{result}</span>}</div>
      <Row label="Install updates nightly" secondary={u.auto ? 'Checks and installs around 03:00' : 'Only checks when you press Check for updates'}><Toggle label="Install updates nightly" checked={u.auto} disabled={u.app.state === 'unsupported' && u.os.state === 'unsupported'} reason="Not available on this system" onChange={(a) => void auto(a)} /></Row>
    </Group>
  );
}

const CONN = { ethernet: 'Ethernet', wifi: 'Wi-Fi' } as const;

function connDetail(c: Net['connections'][number]): string {
  if (!c.connected) return 'Not connected';
  const wifi = c.ssid ? `${c.ssid}${c.signal_pct != null ? `, ${c.signal_pct}${TS}%` : ''}` : null;
  return [c.ipv4 ?? 'No address', wifi].filter(Boolean).join(', ');
}

/** Why the connection in use is the one it is. */
function primaryNote(n: Net): string {
  if (!n.can_choose) return 'Needs OS 0.7.6';
  const other = n.primary === 'wifi' ? 'ethernet' : 'wifi';
  const [p, o] = [n.primary, other].map((i) => n.connections.find((c) => c.interface === i));
  if (o?.in_use && !p?.connected) return `${CONN[n.primary]} is not connected, so ${CONN[other]} is in use.`;
  if (o?.in_use) return `${CONN[other]} is in use${n.internet_check ? `: ${CONN[n.primary]} has no internet` : ''}.`;
  if (!o?.connected) return `No fallback: ${CONN[other]} is not connected.`;
  return `${CONN[other]} takes over if ${CONN[n.primary]} is lost.`;
}

export function NetworkView({ n, unit, host, busy, onChange }: { n: Net; unit: string; host: string; busy?: boolean; onChange: (p: NetPriority) => void }) {
  const wifi = n.connections.find((c) => c.interface === 'wifi');
  const want = { primary: n.primary, internet_check: n.internet_check };
  const reason = n.can_choose ? undefined : 'Needs OS 0.7.6';
  // The connection a switch would leave you without from another subnet.
  const spare = n.connections.find((c) => (n.connections.some((o) => o.in_use) ? !c.in_use : c.interface !== n.primary) && c.interface !== 'none');
  return (
    <>
      {n.connections.map((c) => c.interface !== 'none' && (
        <Row key={c.interface} label={CONN[c.interface]} secondary={<span class="num">{connDetail(c)}</span>}>
          {/* Always laid out, so nothing moves when the other takes over. */}
          <span class={`chip acc${c.in_use ? '' : ' off'}`} aria-hidden={c.in_use ? undefined : true}>In use</span>
        </Row>
      ))}
      <div class="pad">
        <SegField label="Primary connection" name="net-primary" options={[['ethernet', 'Ethernet'], ['wifi', 'Wi-Fi']]} value={n.primary} disabled={!n.can_choose || busy} reason={reason} onChange={(primary) => onChange({ ...want, primary })} />
        <p class="help two" role="status">{primaryNote(n)}</p>
        <p class="help two">From another subnet, only the address in use is sure to work.{spare && spare.interface !== 'none' && ` ${CONN[spare.interface]}: ${spare.ipv4 ?? 'no address'}.`}</p>
      </div>
      <Row label="Switch when there's no internet" secondary={`Also switch when a connection is up but has no internet. ${cap1(unit)} then contacts nmcheck.gnome.org about once a minute.`}>
        <Toggle label="Switch when there's no internet" checked={n.internet_check} disabled={!n.can_choose || busy} reason={reason} onChange={(internet_check) => onChange({ ...want, internet_check })} />
      </Row>
      <div class="pad">
        {!wifi?.connected && !wifi?.saved_ssid && <p class="help">To add Wi-Fi as a fallback, open Change network settings, turn on Use Wi-Fi and enter your network.</p>}
        <p class="help">Each connection has its own address. In Home Assistant, use {host}.local rather than an address.</p>
      </div>
    </>
  );
}

function Network({ unit }: { unit: string }) {
  const st = useContext(AppCtx);
  const host = useApp((s) => s.health?.hostname) || 'pi-matrix';
  const [n, setN] = useState<Net | null>(null);
  // What the sheet was opened with: a later poll must not change what counts as edited.
  const [sheet, setSheet] = useState<Net | null>(null);
  const [busy, setBusy] = useState(false);
  const [countries] = useState(() => countryOptions(globalThis.navigator?.language ?? 'en'));
  const [{ load, poll }] = useState(() => createLoader(() => client.GET('/system/network').then((r) => r.data), setN, () => document.hidden));
  useEffect(() => {
    void load();
    // Failover and the internet check happen on their own.
    const t = setInterval(() => void poll(), 10_000);
    return () => clearInterval(t);
  }, []);
  const change = async (current: Net, p: NetPriority) => {
    setBusy(true);
    await changeNetwork(p, {
      current,
      unit,
      set: (v) => setN((o) => o && { ...o, ...v }),
      put: (body) => client.PUT('/system/network/primary', { body }).then((r) => r.response.status),
      reload: load,
      toast: (toast) => st.set({ toast }),
    });
    setBusy(false);
  };
  const close = () => { setSheet(null); void load(); };
  const country = n?.country ? (countries.find(([c]) => c === n.country)?.[1] ?? n.country) : 'Not set';
  return (
    <Group title="Network and time">
      {n ? (
        <>
          <NetworkView n={n} unit={unit} host={host} busy={busy} onChange={(p) => void change(n, p)} />
          <Row label="Country"><span class="num">{country}</span></Row>
          <Row label="Time zone"><span class="num">{n.timezone ?? 'Not set'}</span></Row>
          <div class="pad"><Button onClick={() => setSheet(n)}>Change network settings</Button></div>
          <Sheet open={!!sheet} onClose={close} title={`${cap1(unit)} network`}>
            {sheet && <Setup embedded initial={sheet} onDone={() => { close(); void client.GET('/health').then((r) => r.data && st.set({ health: r.data })).catch(() => {}); }} />}
          </Sheet>
        </>
      ) : <div class="pad"><Skeleton rows={3} /></div>}
    </Group>
  );
}

function Remote({ unit }: { unit: string }) {
  const st = useContext(AppCtx);
  const [s, setS] = useState<Ssh | null>(null);
  const [loadErr, setLoadErr] = useState('');
  const [text, setText] = useState('');
  const [code, setCode] = useState('');
  const [err, setErr] = useState('');
  const [busy, setBusy] = useState(false);
  const showCode = async () => {
    try {
      const r = await client.POST('/pair/start');
      st.set({ toast: r.response.status === 204 || r.response.status === 409 ? `Enter the code on ${unit}'s panel` : errorText('generic', r.response.status, unit) });
    } catch { st.set({ toast: errorText('generic', 'network', unit) }); }
  };
  const load = () => void client.GET('/system/ssh-key').then((r) => { if (r.data) { setS(r.data); setLoadErr(''); } else { setS(null); setLoadErr(errorText('ssh-load', r.response.status, unit)); } }).catch(() => { setS(null); setLoadErr(errorText('generic', 'network', unit)); });
  useEffect(load, []);
  const save = async () => {
    setBusy(true);
    setErr('');
    try {
      const r = await client.PUT('/system/ssh-key', { body: { keys: text, code: code.trim() } });
      if (r.response.status === 204) { setText(''); setCode(''); st.set({ toast: 'SSH keys saved' }); load(); }
      else if (r.response.status === 422) setErr("One of these lines isn't a valid public key.");
      else if (r.response.status === 403) setErr('Wrong or expired code. Show a new one.');
      else setErr(errorText('ssh', r.response.status, unit));
    } catch { setErr(errorText('generic', 'network', unit)); }
    setBusy(false);
  };
  const off = async () => {
    try {
      const r = await client.DELETE('/system/ssh-key');
      if (r.response.status === 204) { st.set({ toast: 'SSH is off' }); load(); }
      else st.set({ toast: errorText('ssh', r.response.status, unit) });
    } catch { st.set({ toast: errorText('generic', 'network', unit) }); }
  };
  return (
    <Fold title="Remote access (SSH)">
      {loadErr && <div class="pad"><p class="errmsg" role="alert">{loadErr}</p></div>}
      {s && <Row label="Status"><span class="num">{sshText(s)}</span></Row>}
      {s?.keys.map((k) => (
        <Row key={k.fingerprint} label={`${k.type} ${k.comment}`.trim()} secondary={<span class="mono">{k.fingerprint}</span>} />
      ))}
      <div>
        <Textarea class="mono" label="Public keys" rows={6} placeholder="ssh-ed25519 AAAA... you@laptop" value={text} error={err} spellcheck={false} autocapitalize="none" autocorrect="off" onInput={(e) => setText(e.currentTarget.value)} helper={`Saving replaces all keys on ${unit}. Key login only, port 48448, user root.`} />
        <TextField label="Code on the panel" inputMode="numeric" value={code} onInput={(e) => setCode(e.currentTarget.value)} helper="Changing SSH keys needs the code shown on the panel." />
        <div class="acts mt12">
          <Button onClick={() => void showCode()}>Show code</Button>
          <Button kind="primary" busy={busy} disabled={!text.trim() || code.trim().length !== 6} onClick={() => void save()}>Save keys</Button>
          {s?.enabled && <ConfirmInline label="Turn SSH off" question={`Turn SSH off on ${unit}?`} confirmLabel="Turn off" onConfirm={() => void off()} />}
        </div>
      </div>
    </Fold>
  );
}

function Tokens({ unit }: { unit: string }) {
  const st = useContext(AppCtx);
  const [l, setL] = useState<Tok[] | null>(null);
  const load = () => void client.GET('/auth/tokens').then((r) => r.data && setL(pairedTokens(r.data))).catch(() => {});
  useEffect(load, []);
  const revoke = async (id: string) => {
    try {
      const r = await client.DELETE('/auth/tokens/{id}', { params: { path: { id } } });
      if (r.response.status === 204 || r.response.status === 404) { st.set({ toast: 'Device removed' }); load(); }
      else st.set({ toast: errorText('generic', r.response.status, unit) });
    } catch { st.set({ toast: errorText('generic', 'network', unit) }); }
  };
  const day = (u: number) => new Date(u * 1000).toLocaleDateString();
  return (
    <Fold title="Paired devices">
      {l?.map((t) => (
        <Row key={t.id} label={t.name} secondary={`Paired ${day(t.created_unix)}${t.last_used_unix ? `, used ${day(t.last_used_unix)}` : ''}`}>
          <ConfirmInline label="Remove" question={`Remove ${t.name}?`} confirmLabel="Remove" onConfirm={() => void revoke(t.id)} />
        </Row>
      ))}
      {l && !l.length && <div class="pad">No paired devices.</div>}
    </Fold>
  );
}

function HostNames({ unit }: { unit: string }) {
  const st = useContext(AppCtx);
  const [text, setText] = useState<string | null>(null);
  const [err, setErr] = useState('');
  const [busy, setBusy] = useState(false);
  useEffect(() => { void client.GET('/settings/network').then((r) => r.data && setText(r.data.allowed_hosts.join('\n'))).catch(() => {}); }, []);
  if (text === null) return null;
  const save = async () => {
    setBusy(true);
    setErr('');
    try {
      const r = await client.PUT('/settings/network', { body: { allowed_hosts: text.split('\n').map((h) => h.trim().toLowerCase()).filter(Boolean) } });
      if (r.response.status === 200) st.set({ toast: 'Host names saved' });
      else if (r.response.status === 422) setErr('Use lowercase DNS names, one per line (at most 16).');
      else setErr(errorText('generic', r.response.status, unit));
    } catch { setErr(errorText('generic', 'network', unit)); }
    setBusy(false);
  };
  return (
    <Fold title="Extra host names">
      <Textarea class="mono" label="Names" rows={3} placeholder="matrix.example.org" value={text} error={err} spellcheck={false} autocapitalize="none" autocorrect="off" onInput={(e) => setText(e.currentTarget.value)} helper={`Other DNS names ${unit} answers to, e.g. behind a reverse proxy. Its own name, .local names and IP addresses always work.`} />
      <div class="acts mt12"><Button kind="primary" busy={busy} onClick={() => void save()}>Save names</Button></div>
    </Fold>
  );
}

function TimeServers({ unit }: { unit: string }) {
  const st = useContext(AppCtx);
  const [lw, setLw] = useState<LwSettings | null>(null);
  const [pri, setPri] = useState('');
  const [bak, setBak] = useState('');
  const [dhcp, setDhcp] = useState(true);
  const [ptpOn, setPtpOn] = useState(false);
  const [dom, setDom] = useState('0');
  const [tr, setTr] = useState<PtpTransport>('udpv4');
  const [ptp, setPtp] = useState<Ptp | null>(null);
  const [err, setErr] = useState('');
  const [busy, setBusy] = useState(false);
  const loadPtp = () => void client.GET('/lw/time').then((r) => { if (r.data) setPtp(r.data.ptp ?? null); }).catch(() => {});
  useEffect(() => {
    loadPtp();
    const id = setInterval(loadPtp, 5000);
    return () => clearInterval(id);
  }, []);
  useEffect(() => {
    void client.GET('/lw/settings').then((r) => {
      if (!r.data) return;
      setLw(r.data);
      setPtpOn(r.data.time.ptp.enabled);
      setDom(String(r.data.time.ptp.domain));
      setTr(r.data.time.ptp.transport);
      setPri(r.data.time.primary.join('\n'));
      setBak(r.data.time.backup.join('\n'));
      setDhcp(r.data.time.dhcp_backups);
    }).catch(() => {});
  }, []);
  if (!lw) return null;
  const domN = Number(dom);
  const domBad = dom.trim() === '' || !Number.isInteger(domN) || domN < 0 || domN > 127;
  const save = async () => {
    if (domBad) { setErr('PTP domain must be 0 to 127.'); return; }
    setBusy(true);
    setErr('');
    try {
      const r = await putLw({ time: { primary: lines(pri), backup: lines(bak), dhcp_backups: dhcp, ptp: { ...lw.time.ptp, enabled: ptpOn, domain: domN, transport: tr } } });
      if (r.data) { setLw(r.data); loadPtp(); st.set({ toast: 'Time servers saved' }); }
      else if (r.response.status === 422) setErr('Use up to 4 main and 8 backup host names or IP addresses, and a PTP domain from 0 to 127.');
      else setErr(errorText('generic', r.response.status, unit));
    } catch { setErr(errorText('generic', 'network', unit)); }
    setBusy(false);
  };
  return (
    <Fold title="Time servers">
      <div>
        <Textarea class="mono" label="Main servers" rows={2} value={pri} spellcheck={false} autocapitalize="none" onInput={(e) => setPri(e.currentTarget.value)} helper="One per line, up to 4." />
        <Textarea class="mono" label="Backup servers" rows={3} value={bak} error={err} spellcheck={false} autocapitalize="none" onInput={(e) => setBak(e.currentTarget.value)} helper="One per line, up to 8. Empty lists use Google time." />
      </div>
      <Row label="Use servers from the network as backups"><Toggle label="Use servers from the network as backups" checked={dhcp} onChange={setDhcp} /></Row>
      <Row label="Precision time (PTP)" secondary={ptp ? `PTP: ${ptpText(ptp)}` : undefined}><Toggle label="Precision time (PTP)" checked={ptpOn} disabled={ptp?.available === false} reason="Not available on this OS" onChange={setPtpOn} /></Row>
      {ptpOn && ptp?.available !== false && (
        <div>
          <TextField label="PTP domain" type="number" inputMode="numeric" min={0} max={127} value={dom} onInput={(e) => setDom(e.currentTarget.value)} helper="0 to 127. Must match the grandmaster." />
          <Select label="PTP transport" value={tr} onChange={(e) => setTr(e.currentTarget.value as PtpTransport)} helper="UDPv4 unless the grandmaster uses layer 2. Wired only; NTP stays as the fallback.">
            <option value="udpv4">UDPv4</option>
            <option value="l2">Layer 2</option>
          </Select>
        </div>
      )}
      <Button kind="primary" busy={busy} onClick={() => void save()}>Save time servers</Button>
    </Fold>
  );
}

function BackupGroup({ unit, name }: { unit: string; name: string }) {
  const st = useContext(AppCtx);
  const [pending, setPending] = useState<File | null>(null);
  const [err, setErr] = useState('');
  const [busy, setBusy] = useState(false);
  const file = useRef<HTMLInputElement>(null);
  const download = async () => {
    setErr('');
    try {
      const r = await client.GET('/system/backup', { parseAs: 'blob' });
      if (r.response.ok && r.data) {
        const a = document.createElement('a');
        const url = URL.createObjectURL(r.data as unknown as Blob);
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
    if (f.size > 80 * 1024 * 1024) setErr(errorText('restore', 413, unit));
    else setPending(f);
    if (file.current) file.current.value = '';
  };
  const restore = async () => {
    if (!pending) return;
    setBusy(true);
    try {
      const r = await client.POST('/system/restore', {
        body: pending as never,
        bodySerializer: (b: unknown) => b as BodyInit,
        headers: { 'Content-Type': 'application/x-tar' },
      });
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
          <input ref={file} type="file" accept=".tar,application/x-tar,application/json,.json" hidden onChange={(e) => void pick(e.currentTarget.files?.[0])} />
        </div>
        <p class="help">Settings, pages, playlists and media. Not Wi-Fi, SSH keys or paired browsers.</p>
        {err && <p class="errmsg" role="alert">{err}</p>}
      </div>
      <Sheet open={!!pending} onClose={() => setPending(null)} title="Restore backup?">
        <p>Replace {unit}'s settings, pages, playlists and media with the backup file {pending?.name}?</p>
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
  const unit = health?.hostname || 'this unit';
  const [askReboot, setAskReboot] = useState(false);
  const [askOff, setAskOff] = useState(false);
  const [restarting, setRestarting] = useState(false);
  const [sawLost, setSawLost] = useState(false);
  const [copied, setCopied] = useState('');
  const [lic, setLic] = useState('');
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
  const licences = async () => {
    // Opened before the await so a popup blocker sees the click; blocked: show the text inline.
    const win = window.open('', '_blank');
    try {
      const r = await client.GET('/system/licenses', { parseAs: 'text' });
      if (r.response.ok && typeof r.data === 'string') {
        if (win) {
          const url = URL.createObjectURL(new Blob([r.data], { type: 'text/plain' }));
          win.location.href = url;
          setTimeout(() => URL.revokeObjectURL(url), 60000);
        } else setLic(r.data);
      } else { win?.close(); st.set({ toast: errorText('generic', r.response.status, unit) }); }
    } catch { win?.close(); st.set({ toast: errorText('generic', 'network', unit) }); }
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
        <Row label="Version"><span class="num">{health?.version ?? ''}</span></Row>
      </Group>
      <Fold title="Unit details">
        <Row label="Serial"><span class="mono">{health?.unit_id ?? ''}</span></Row>
        <Row label="API version"><span class="num">{caps?.api_version ?? ''}</span></Row>
        <Row label="Licences"><Button onClick={() => void licences()}>View</Button></Row>
        {lic && <pre class="help" style={{ whiteSpace: 'pre-wrap', maxHeight: '20em', overflow: 'auto' }}>{lic}</pre>}
      </Fold>
      <Updates unit={unit} installed={health?.version ?? ''} />
      <Network unit={unit} />
      {(caps?.api_version ?? 0) >= 2 && <TimeServers unit={unit} />}
      <BackupGroup unit={unit} name={name} />
      <Remote unit={unit} />
      <Security unit={unit} />
      <Tokens unit={unit} />
      <HostNames unit={unit} />
      <Group title="This browser">
        <div class="pad">
          <Button onClick={() => setToken(null)}>Forget this browser</Button>
          <p class="help">The unit keeps the pairing until it is reset.</p>
        </div>
      </Group>
      <Group title="Restart">
        <div class="pad acts">
          <Button kind="danger" icon={<IconReboot />} onClick={() => setAskReboot(true)}>Reboot {unit}</Button>
          <Button kind="danger" icon={<IconPower />} onClick={() => setAskOff(true)}>Shut down {unit}</Button>
        </div>
      </Group>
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
