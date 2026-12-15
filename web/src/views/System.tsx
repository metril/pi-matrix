import { useState } from 'preact/hooks';
import { client } from '../api';
import { throttledHistory, useFullState } from '../store';
import type { components } from '../schema.d.ts';
import { Setup } from './Setup';
import { Row, Unmatched } from './ui';

type Backup = components['schemas']['Backup'];

const fmtUp = (s: number) => `${Math.floor(s / 86400)}d ${Math.floor((s % 86400) / 3600)}h ${Math.floor((s % 3600) / 60)}m`;

function Stats() {
  const st = useFullState()?.stats;
  if (!st) return null;
  return (
    <section>
      <h2>Stats</h2>
      <ul>
        <li>Temperature {st.temp_c == null ? '--' : st.temp_c.toFixed(1)} C</li>
        <li>Load {st.load_1m.toFixed(2)}</li>
        <li>Memory {st.mem_used_pct.toFixed(0)}%</li>
        <li>Disk {st.disk_used_pct.toFixed(0)}%</li>
        <li>Uptime {fmtUp(st.uptime_s)}</li>
        {throttledHistory(st.throttled).length > 0 && <li>Since boot: {throttledHistory(st.throttled).join(', ')}</li>}
        <li>Throttled now: {st.throttled_now ? 'yes' : 'no'}; under-voltage now: {st.under_voltage_now ? 'yes' : 'no'}</li>
      </ul>
    </section>
  );
}

function SshKey() {
  const [keys, setKeys] = useState('');
  const [err, setErr] = useState<unknown>();
  const [msg, setMsg] = useState('');
  const save = async () => {
    const r = await client.PUT('/system/ssh-key', { body: { keys } });
    setErr(r.error);
    setMsg(r.response.ok ? 'Saved.' : '');
  };
  const clear = async () => {
    const r = await client.DELETE('/system/ssh-key');
    setErr(r.error);
    setMsg(r.response.ok ? 'Removed.' : '');
  };
  return (
    <section>
      <h2>SSH key</h2>
      <Row label="authorized_keys (one per line)" name="ssh_keys" err={err}>
        <textarea rows={4} value={keys} onInput={(e) => setKeys((e.target as HTMLTextAreaElement).value)} />
      </Row>
      <button onClick={save}>Save</button> <button onClick={clear}>Remove</button>
      <Unmatched err={err} names={['ssh_keys']} />
      <p role="status">{msg}</p>
    </section>
  );
}

function BackupCard() {
  const [msg, setMsg] = useState('');
  const download = async () => {
    const r = await client.GET('/system/backup', { parseAs: 'blob' });
    if (!r.data) return setMsg('Backup failed.');
    const a = document.createElement('a');
    a.href = URL.createObjectURL(r.data as Blob);
    a.download = 'pi-matrix-backup.json';
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  };
  const restore = async (e: Event) => {
    const inp = e.target as HTMLInputElement;
    const f = inp.files?.[0];
    inp.value = '';
    if (!f) return;
    if (!confirm('Restore replaces all settings, pages and media. Continue?')) return;
    try {
      const body = JSON.parse(await f.text()) as Backup;
      const r = await client.POST('/system/restore', { body });
      const err = r.error as { message?: string; error?: string } | undefined;
      setMsg(r.response.ok ? 'Restored.' : `Rejected: ${err?.message ?? err?.error ?? r.response.status}`);
    } catch {
      setMsg('Not a valid backup file.');
    }
  };
  return (
    <section>
      <h2>Backup</h2>
      <button onClick={download}>Download backup</button>
      <label>Restore from file<input type="file" accept="application/json,.json" onChange={restore} /></label>
      <p role="status">{msg}</p>
    </section>
  );
}

function Reboot() {
  const [msg, setMsg] = useState('');
  const go = async () => {
    if (!confirm('Reboot the device now?')) return;
    const r = await client.POST('/system/reboot');
    setMsg(r.response.ok ? 'Rebooting; reconnect in a minute.' : 'Reboot failed.');
  };
  return (
    <section>
      <h2>Reboot</h2>
      <button onClick={go}>Reboot</button>
      <p role="status">{msg}</p>
    </section>
  );
}

export function System() {
  return (
    <div>
      <Stats />
      <section><h2>Network</h2><Setup embedded /></section>
      <SshKey />
      <BackupCard />
      <Reboot />
    </div>
  );
}
