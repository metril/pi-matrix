import { useContext, useEffect, useState } from 'preact/hooks';
import { client } from '../lib/api';
import { AppCtx, useApp } from '../lib/store';
import { putPanel } from '../lib/panel';
import { ModePicker, lwMode } from '../components/LwMode';
import { IconPlay } from '../icons';
import { useLw, type Cards, type Looks, type LwSettings, type Worlds } from '../lib/lw';
import { Skeleton } from '../components/misc';
import { Button, Group, Row, Toggle } from '../components/controls';
import { Display } from './lw/Display';
import { HomeLoop } from './lw/HomeLoop';
import { Light } from './lw/Light';
import { Photos } from './lw/Photos';
import { Ride } from './lw/Ride';
import { Status } from './lw/Status';
import { Tools } from './lw/Tools';
import { Worlds as WorldsGroup } from './lw/Worlds';

export function LivingWindow() {
  const health = useApp((s) => s.health);
  const caps = useApp((s) => s.caps);
  const st = useContext(AppCtx);
  const content = useApp((s) => s.full?.panel.content);
  const showing = content?.type === 'playlist' ? lwMode(content.id) : null;
  const [pick, setPick] = useState('auto');
  const [busy, setBusy] = useState(false);
  const mode = showing ?? pick;
  const choose = (m: string) => { setPick(m); if (showing) void putPanel(st, { content: { type: 'playlist', id: `lw-${m}` } }); };
  const show = async () => { setBusy(true); await putPanel(st, { content: { type: 'playlist', id: `lw-${mode}` } }); setBusy(false); };
  const unit = health?.hostname || 'this unit';
  const [lw, setLw] = useState<LwSettings | null>(null);
  const [worlds, setWorlds] = useState<Worlds>([]);
  const [looks, setLooks] = useState<Looks>([]);
  const [cards, setCards] = useState<Cards>([]);
  const ok = (caps?.api_version ?? 0) >= 2;
  const { put, err } = useLw(setLw as (v: LwSettings) => void, unit);
  useEffect(() => {
    if (!ok) return;
    void client.GET('/lw/settings').then((r) => r.data && setLw(r.data)).catch(() => {});
    void client.GET('/lw/catalog').then((r) => r.data && (setWorlds(r.data.worlds), setLooks(r.data.looks), setCards(r.data.test_cards))).catch(() => {});
  }, [ok]);
  const p = lw && { lw, setLw: setLw as (v: LwSettings) => void, unit };
  return (
    <div>
      <h1 class="title">Living Window</h1>
      {!ok ? (
        <Group><div class="pad"><p class="help">Living Window needs a newer version of the app on this unit.</p></div></Group>
      ) : !p ? (
        <Group><div class="pad"><Skeleton rows={3} /></div></Group>
      ) : (
        <>
          <Status lw={p.lw} worlds={worlds} showing={!!showing} />
          <Group footer={!p.lw.enabled ? 'Turn on to configure.' : undefined}>
            <Row label="Living Window"><Toggle label="Living Window" checked={p.lw.enabled} onChange={(a) => void put({ enabled: a })} /></Row>
            {err && <div class="pad"><p class="errmsg" role="alert">{err}</p></div>}
          </Group>
          <section class={`group${p.lw.enabled ? '' : ' lw-dim'}`}>
            <h2 class="gh">Mode</h2>
            <div class="gb">
              <div class="pad"><ModePicker name="lw-mode" value={mode} onChange={choose} disabled={!p.lw.enabled} /></div>
              <div class="pad lw-act">
                {showing
                  ? <Button block disabled>Showing</Button>
                  : <Button kind="primary" block icon={<IconPlay size={18} />} busy={busy} disabled={!p.lw.enabled} onClick={() => void show()}>Show on panel</Button>}
                {!showing && p.lw.enabled && <p class="help">Living Window is on but not showing. Show it on the panel to start.</p>}
              </div>
            </div>
          </section>
          {p.lw.enabled && (
            <>
              <WorldsGroup {...p} worlds={worlds} />
              <Light {...p} />
              <Photos {...p} looks={looks} />
              <Display {...p} />
              <HomeLoop {...p} />
              <Ride {...p} />
              <Tools cards={cards} />
            </>
          )}
        </>
      )}
    </div>
  );
}
