import { useState } from 'preact/hooks';
import { Button, Group, Row } from '../../components/controls';
import { client } from '../../lib/api';
import { useLwState, type LwSettings, type LwState, type Worlds } from '../../lib/lw';

export const nice = (s: string) => (s === 'nowplaying' ? 'Now Playing' : s.replace(/_/g, ' ').replace(/^./, (c) => c.toUpperCase()));
export const mosaicText = (m: LwState['mosaic']) => (!m ? 'No data yet' : m.connected ? 'Connected' : nice(m.state));

export function lightText(s: LwState, fl: LwSettings['floor']): string {
  const lux = s.ambient?.lux;
  if (!fl?.adaptive || lux == null) return 'By the clock';
  const lo = fl.lux_low ?? 3;
  const hi = fl.lux_high ?? 25;
  return `${lux <= lo ? 'Night' : lux >= hi ? 'Day' : 'Dusk'}, ${Math.round(lux)} lx`;
}

/** `showing`: the panels show a Living Window mode (false: it is on but idle). */
export function Status({ lw, worlds, showing = true }: { lw: LwSettings; worlds: Worlds; showing?: boolean }) {
  const s = useLwState();
  const [busy, setBusy] = useState(false);
  const next = async () => {
    setBusy(true);
    try { await client.POST('/lw/control', { body: { action: 'next_scene' } }); } catch { /* the next poll shows the truth */ }
    setBusy(false);
  };
  const st = lw.enabled ? s?.status : null;
  const m = s?.mosaic;
  const np = s?.media && (s.media.artist ? `${s.media.artist} - ${s.media.title}` : s.media.title);
  const world = st?.world && (worlds.find((w) => w.id === st.world)?.name ?? nice(st.world));
  return (
    <Group title="Status">
      <span class="vh" role="status" aria-live="polite">{st ? nice(st.scene) : ''}</span>
      <Row label="Scene"><span class="num">{!lw.enabled ? 'Off' : !showing ? 'Not showing' : st ? nice(st.scene) : 'Starting'}</span></Row>
      {world && <Row label="World"><span class="num">{world}</span></Row>}
      {s && lw.enabled && <Row label="Light"><span class="num">{lightText(s, lw.floor)}</span></Row>}
      {lw.mosaic.base_url && <Row label="Photos" secondary={m?.last_error ?? undefined}><span class="num">{mosaicText(m)}</span></Row>}
      {np && <Row label="Now playing"><span class="num">{np}</span></Row>}
      {st && <div class="pad"><Button busy={busy} onClick={() => void next()}>Next scene</Button></div>}
    </Group>
  );
}
