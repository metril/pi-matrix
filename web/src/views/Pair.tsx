import { useState } from 'preact/hooks';
import { client } from '../api';
import { setToken } from '../auth';

export function Pair() {
  const [code, setCode] = useState('');
  const [name, setName] = useState('browser');
  const [msg, setMsg] = useState('');
  const [busy, setBusy] = useState(false);

  const start = async () => {
    setBusy(true);
    const r = await client.POST('/pair/start').catch(() => null);
    setMsg(
      !r ? 'Cannot reach the device.' : r.response.ok ? 'Code shown on the panels (valid 120 s).' : `Could not start pairing (${r.response.status}).`,
    );
    setBusy(false);
  };

  const submit = async (e: Event) => {
    e.preventDefault();
    setBusy(true);
    const r = await client.POST('/pair', { body: { code: code.trim(), name: name.trim() } }).catch(() => null);
    if (r?.data) {
      setToken(r.data.token);
      return;
    }
    setMsg(!r ? 'Cannot reach the device.' : r.response.status === 429 ? 'Too many wrong codes; try again later.' : 'Wrong or expired code.');
    setBusy(false);
  };

  return (
    <main>
      <h1>pi-matrix</h1>
      <p>Pair this browser with the device.</p>
      <button type="button" onClick={start} disabled={busy}>Show code on panels</button>
      <form onSubmit={submit}>
        <label>Code<input value={code} inputMode="numeric" maxLength={6} onInput={(e) => setCode((e.target as HTMLInputElement).value)} /></label>
        <label>Name<input value={name} maxLength={64} onInput={(e) => setName((e.target as HTMLInputElement).value)} /></label>
        <button disabled={busy || !code || !name}>Pair</button>
      </form>
      <p role="status">{msg}</p>
    </main>
  );
}
