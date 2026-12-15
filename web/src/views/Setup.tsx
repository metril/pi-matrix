import { useState } from 'preact/hooks';
import { client } from '../api';
import type { components } from '../schema.d.ts';

type Req = components['schemas']['SetupRequest'];

export function Setup({ embedded = false }: { embedded?: boolean }) {
  const [f, setF] = useState({ ssid: '', psk: '', country: '', hostname: '', timezone: '', code: '' });
  const [msg, setMsg] = useState('');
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
      setMsg(
        s === 202 ? 'Saved. The device is switching networks; reconnect to it on your home network.'
        : s === 403 ? 'Wrong code.'
        : s === 429 ? 'Too many wrong codes; try again later.'
        : s === 401 ? 'Setup mode is not active.'
        : `Rejected: ${(r.error as { message?: string } | undefined)?.message ?? s}`,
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
        <label>Wi-Fi name (SSID)<input value={f.ssid} maxLength={32} autoCapitalize="none" onInput={set('ssid')} /></label>
        <label>Wi-Fi password<input type="password" value={f.psk} maxLength={63} onInput={set('psk')} /></label>
        <label>Country (2 letters, e.g. DE)<input value={f.country} maxLength={2} onInput={set('country')} /></label>
        <label>Hostname<input value={f.hostname} maxLength={63} autoCapitalize="none" onInput={set('hostname')} /></label>
        <label>Time zone (e.g. Europe/Berlin)<input value={f.timezone} autoCapitalize="none" onInput={set('timezone')} /></label>
        <label>Code shown on the panels<input value={f.code} inputMode="numeric" maxLength={6} onInput={set('code')} /></label>
        <button disabled={busy}>Save</button>
      </form>
      <p role="status">{msg}</p>
    </Wrap>
  );
}
