import { useState } from 'preact/hooks';
import { Button, Group, Row } from '../../components/controls';
import { client } from '../../lib/api';
import type { LwLive, LwSettings, Worlds } from '../../lib/lw';
import { useApp } from '../../lib/store';

export const nice = (s: string) => (s === 'nowplaying' ? 'Now Playing' : s.replace(/_/g, ' ').replace(/^./, (c) => c.toUpperCase()));
export const mosaicText = (m: LwLive['mosaic']) => (!m ? 'No data yet' : m.connected ? 'Connected' : nice(m.state));

export function lightText(lux: LwLive['lux'], fl: LwSettings['floor']): string {
  if (!fl?.adaptive || lux == null) return 'By the clock';
  const lo = fl.lux_low ?? 3;
  const hi = fl.lux_high ?? 25;
  return `${lux <= lo ? 'Night' : lux >= hi ? 'Day' : 'Dusk'}, ${Math.round(lux)} lx`;
}

/** `showing`: the panels show a Living Window mode (false: it is on but idle). */
export function Status({ lw, worlds, showing = true }: { lw: LwSettings; worlds: Worlds; showing?: boolean }) {
  const live = useApp((a) => a.full?.lw_live);
  const status = useApp((a) => a.full?.lw);
  const [busy, setBusy] = useState(false);
  const next = async () => {
    setBusy(true);
    try { await client.POST('/lw/control', { body: { action: 'next_scene' } }); } catch { /* the next event shows the truth */ }
    setBusy(false);
  };
  const st = lw.enabled ? status : null;
  const m = live?.mosaic;
  const np = live?.media && (live.media.artist ? `${live.media.artist} - ${live.media.title}` : live.media.title);
  const world = st?.world && (worlds.find((w) => w.id === st.world)?.name ?? nice(st.world));
  return (
    <Group title="Status">
      <span class="vh" role="status" aria-live="polite">{st ? nice(st.scene) : ''}</span>
      <Row label="Scene"><span class="num">{!lw.enabled ? 'Off' : !showing ? 'Not showing' : st ? nice(st.scene) : 'Starting'}</span></Row>
      {world && <Row label="World"><span class="num">{world}</span></Row>}
      {live && lw.enabled && <Row label="Light"><span class="num">{lightText(live.lux, lw.floor)}</span></Row>}
      {lw.mosaic.base_url && <Row label="Photos" secondary={m?.last_error ?? undefined}><span class="num">{mosaicText(m)}</span></Row>}
      {np && <Row label="Now playing"><span class="num">{np}</span></Row>}
      {st && <div class="pad"><Button busy={busy} onClick={() => void next()}>Next scene</Button></div>}
    </Group>
  );
}
