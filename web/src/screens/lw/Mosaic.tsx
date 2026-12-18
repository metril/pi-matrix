import { useContext, useEffect, useState } from 'preact/hooks';
import { Button, Group, Row, TextField, Textarea } from '../../components/controls';
import { client } from '../../lib/api';
import { errorText } from '../../lib/copy';
import { lines, putLw, type LwSettings } from '../../lib/lw';
import { AppCtx } from '../../lib/store';
import type { components } from '../../schema.d.ts';
import { Fold } from './Fold';

type View = components['schemas']['LwMosaicView'];

export const mosaicText = (m: View | null | undefined) =>
  !m ? 'No data yet' : m.connected ? 'Connected' : m.state.replace(/_/g, ' ').replace(/^./, (c) => c.toUpperCase());

function Status() {
  const [m, setM] = useState<View | null>(null);
  useEffect(() => {
    const load = () => void client.GET('/lw/state').then((r) => setM(r.data?.mosaic ?? null)).catch(() => {});
    let t: ReturnType<typeof setInterval> | undefined;
    const sync = () => {
      clearInterval(t);
      t = undefined;
      if (document.visibilityState === 'hidden') return;
      load();
      t = setInterval(load, 5000);
    };
    sync();
    document.addEventListener('visibilitychange', sync);
    return () => { document.removeEventListener('visibilitychange', sync); clearInterval(t); };
  }, []);
  return (
    <>
      <Row label="Connection"><span class="num">{mosaicText(m)}</span></Row>
      {m?.last_error && <div class="pad"><p class="help">{m.last_error}</p></div>}
    </>
  );
}

export function Mosaic({ lw, setLw, unit }: { lw: LwSettings; setLw: (v: LwSettings) => void; unit: string }) {
  const st = useContext(AppCtx);
  const init = (v: LwSettings) => ({ base_url: v.mosaic.base_url, group_id: v.mosaic.group_id, endpoint_id: v.mosaic.endpoint_id, key: '', hosts: v.images.allowed_hosts.join('\n') });
  const [d, setD] = useState(() => init(lw));
  const [err, setErr] = useState('');
  const [busy, setBusy] = useState(false);
  const save = async (extra: { clear_api_key?: boolean } = {}) => {
    setBusy(true);
    setErr('');
    try {
      const mosaic = { ...lw.mosaic, base_url: d.base_url.trim(), group_id: d.group_id.trim(), endpoint_id: d.endpoint_id.trim(), ...(d.key ? { api_key: d.key } : {}), ...extra };
      const r = await putLw({ mosaic, images: { allowed_hosts: lines(d.hosts) } });
      if (r.data) { setLw(r.data); setD(init(r.data)); st.set({ toast: 'Gallery saved' }); }
      else if (r.response.status === 422) setErr((r.error as { message?: string } | undefined)?.message ?? 'Check the Mosaic settings.');
      else setErr(errorText('generic', r.response.status, unit));
    } catch { setErr(errorText('generic', 'network', unit)); }
    setBusy(false);
  };
  return (
    <Fold title="Gallery: Mosaic" open>
      <Status />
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
      </div>
    </Fold>
  );
}
