import { useState } from 'preact/hooks';
import { client } from '../api';
import { Row, Unmatched } from './ui';
import type { components } from '../schema.d.ts';

type Req = components['schemas']['SetupRequest'];

export function Setup({ embedded = false }: { embedded?: boolean }) {
  const [f, setF] = useState({ ssid: '', psk: '', country: '', hostname: '', timezone: '', code: '' });
  const [msg, setMsg] = useState('');
  const [err, setErr] = useState<unknown>();
  const [busy, setBusy] = useState(false);
  const set = (k: keyof typeof f) => (e: Event) => setF({ ...f, [k]: (e.target as HTMLInputElement).value });

  const submit = async (e: Event) => {
    e.preventDefault();
    const t = (s: string) => s.trim();
    const b: Req = {};
    if (t(f.code)) b.code = t(f.code);
    if (t(f.ssid) || t(f.psk)) b.wifi = { ssid: f.ssid, psk: f.psk };
    if (t(f.country)) b.country = t(f.country);
    if (t(f.hostname)) b.hostname = t(f.hostname);
    if (t(f.timezone)) b.timezone = t(f.timezone);
    setBusy(true);
    try {
      const r = await client.POST('/setup', { body: b });
      const s = r.response.status;
      setErr(s === 422 ? r.error : undefined);
      setMsg(
        s === 202 ? 'Saved. The device is switching networks; reconnect to it on your home network.'
        : s === 403 ? 'Wrong code.'
        : s === 429 ? 'Too many wrong codes; try again later.'
        : s === 401 ? 'Setup mode is not active.'
        : s === 422 ? 'Rejected; see the fields above.'
        : `Rejected: ${s}`,
      );
      if (s !== 202) setBusy(false);
    } catch {
      setMsg('Sent; the connection dropped while switching networks.');
    }
  };

  const Wrap = embedded ? 'div' : 'main';
  return (
    <Wrap>
      {!embedded && <h1>pi-matrix setup</h1>}
      <form onSubmit={submit}>
        <Row label="Wi-Fi name (SSID)" name="wifi.ssid" err={err}><input value={f.ssid} maxLength={32} autoCapitalize="none" onInput={set('ssid')} /></Row>
        <Row label="Wi-Fi password" name="wifi.psk" err={err}><input type="password" value={f.psk} maxLength={63} onInput={set('psk')} /></Row>
        <Row label="Country (2 letters, e.g. DE)" name="country" err={err}><input value={f.country} maxLength={2} onInput={set('country')} /></Row>
        <Row label="Hostname" name="hostname" err={err}><input value={f.hostname} maxLength={63} autoCapitalize="none" onInput={set('hostname')} /></Row>
        <Row label="Time zone (e.g. Europe/Berlin)" name="timezone" err={err}><input value={f.timezone} autoCapitalize="none" onInput={set('timezone')} /></Row>
        <Row label="Code shown on the panels" name="code" err={err}><input value={f.code} inputMode="numeric" maxLength={6} onInput={set('code')} /></Row>
        <Unmatched err={err} names={['wifi', 'country', 'hostname', 'timezone', 'code']} />
        <button disabled={busy}>Save</button>
      </form>
      <p role="status">{msg}</p>
    </Wrap>
  );
}
