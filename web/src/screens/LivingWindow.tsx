import { useEffect, useState } from 'preact/hooks';
import { client } from '../lib/api';
import { useApp } from '../lib/store';
import type { LwSettings, Worlds } from '../lib/lw';
import { Skeleton } from '../components/misc';
import { Group } from '../components/controls';
import { Brightness } from './lw/Brightness';
import { Advanced, Layout, Tone } from './lw/Gallery';
import { Mosaic } from './lw/Mosaic';
import { Scenes } from './lw/Scenes';

export function LivingWindow() {
  const health = useApp((s) => s.health);
  const caps = useApp((s) => s.caps);
  const unit = health?.hostname || 'this unit';
  const [lw, setLw] = useState<LwSettings | null>(null);
  const [worlds, setWorlds] = useState<Worlds>([]);
  const ok = (caps?.api_version ?? 0) >= 2;
  useEffect(() => {
    if (!ok) return;
    void client.GET('/lw/settings').then((r) => r.data && setLw(r.data)).catch(() => {});
    void client.GET('/lw/catalog').then((r) => r.data && setWorlds(r.data.worlds)).catch(() => {});
  }, [ok]);
  return (
    <div>
      <h1 class="title">Living Window</h1>
      {!ok ? (
        <Group><div class="pad"><p class="help">Living Window needs a newer version of the app on this unit.</p></div></Group>
      ) : !lw ? (
        <Group><div class="pad"><Skeleton rows={3} /></div></Group>
      ) : (
        <>
          <Scenes lw={lw} setLw={setLw} worlds={worlds} unit={unit} />
          <Brightness lw={lw} setLw={setLw} unit={unit} />
          {lw.enabled && (
            <>
              <Mosaic lw={lw} setLw={setLw} unit={unit} />
              <Layout lw={lw} setLw={setLw} unit={unit} />
              <Tone lw={lw} setLw={setLw} unit={unit} />
              <Advanced lw={lw} setLw={setLw} unit={unit} />
            </>
          )}
        </>
      )}
    </div>
  );
}
