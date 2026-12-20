import { useEffect, useState } from 'preact/hooks';
import { client } from '../lib/api';
import { useApp } from '../lib/store';
import { useLw, type Cards, type Looks, type LwSettings, type Worlds } from '../lib/lw';
import { Skeleton } from '../components/misc';
import { Group, Row, Toggle } from '../components/controls';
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
          <Status lw={p.lw} worlds={worlds} />
          <Group footer={!p.lw.enabled ? 'Turn on to configure.' : undefined}>
            <Row label="Living Window"><Toggle label="Living Window" checked={p.lw.enabled} onChange={(a) => void put({ enabled: a })} /></Row>
            {err && <div class="pad"><p class="errmsg" role="alert">{err}</p></div>}
          </Group>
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
