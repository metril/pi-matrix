import { useState } from 'preact/hooks';
import { Group, Stepper, Toggle } from '../../components/controls';
import { useReorder } from '../../components/Reorder';
import { IconWarning } from '../../icons';
import { MAX_S, MIN_S, regularSeconds, SCENE_INFO, setSeconds, STEP_S, toggle, type HomeScene } from '../../lib/homeloop';
import { useLw, type LwSettings } from '../../lib/lw';

type P = { lw: LwSettings; setLw: (v: LwSettings) => void; unit: string };

export function HomeLoop({ lw, setLw, unit }: P) {
  const { put, err } = useLw(setLw, unit);
  const [bad, setBad] = useState(false);
  const { items, values, edit, list, dragging, grip } = useReorder<HomeScene>(lw.home_loop, (home_loop) => put({ home_loop }), (x) => x.scene);
  const change = (next: HomeScene[], now = false) => { setBad(false); edit(next, now); };
  const flip = (scene: string, on: boolean) => {
    const r = toggle(values(), scene, on);
    if (r.error) setBad(true); else change(r.list, true);
  };
  const shown = items.map((e) => e.v);
  return (
    <Group title="Home loop" footer={<span class={bad ? 'bad' : undefined}>Ride, laundry and night take over automatically. Regular loop: {regularSeconds(shown)} s.</span>}>
      <div ref={list}>
        {items.map(({ key, v: x }) => {
          const m = SCENE_INFO[x.scene] ?? { name: x.scene, desc: '' };
          return (
            <div key={key} data-key={key} class={`row loopr${x.enabled ? '' : ' off'}${dragging === key ? ' dragging' : ''}`}>
              {grip(key, m.name)}
              <span class="lbl">
                <span class="hl">{m.name}{m.cond && <span class="chip">when active</span>}</span>
                <span class="sec">{m.desc}</span>
              </span>
              <Stepper label={`${m.name} duration`} unit="s" value={x.duration_s} min={MIN_S} max={MAX_S} step={STEP_S} onChange={(v) => change(setSeconds(values(), x.scene, v - x.duration_s))} />
              <Toggle label={m.name} checked={x.enabled} onChange={(on) => flip(x.scene, on)} />
            </div>
          );
        })}
      </div>
      {bad && <p class="errmsg vwarn" role="alert"><IconWarning />At least one regular scene must stay on.</p>}
      {err && <p class="errmsg vwarn" role="alert">{err}</p>}
    </Group>
  );
}
