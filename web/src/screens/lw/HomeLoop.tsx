import { useEffect, useRef, useState } from 'preact/hooks';
import { Group, Stepper, Toggle } from '../../components/controls';
import { IconGrip, IconWarning } from '../../icons';
import { dragTo, MAX_S, MIN_S, nudge, regularSeconds, SCENE_INFO, setSeconds, STEP_S, toggle, type HomeScene } from '../../lib/homeloop';
import { useLw, type LwSettings } from '../../lib/lw';

type P = { lw: LwSettings; setLw: (v: LwSettings) => void; unit: string };

export function HomeLoop({ lw, setLw, unit }: P) {
  const { put, err } = useLw(setLw, unit);
  const [items, setItems] = useState<HomeScene[]>(lw.home_loop);
  const [bad, setBad] = useState(false);
  const [drag, setDrag] = useState<string | null>(null);
  const list = useRef<HTMLDivElement>(null);
  const cur = useRef(items);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const key = JSON.stringify(lw.home_loop);
  const [seen, setSeen] = useState(key);
  const sending = useRef(0);
  const dragging = useRef(false);
  // The server's copy is adopted only when no local edit is waiting, being dragged or in flight.
  if (seen !== key) {
    setSeen(key);
    if (timer.current === undefined && !dragging.current && sending.current === 0) { setItems(lw.home_loop); cur.current = lw.home_loop; }
  }
  const send = () => {
    timer.current = undefined;
    sending.current++;
    void put({ home_loop: cur.current }).finally(() => { sending.current--; });
  };
  const sendRef = useRef(send);
  sendRef.current = send;
  // Leaving the screen with a change still waiting writes it now.
  useEffect(() => () => {
    if (timer.current !== undefined) { clearTimeout(timer.current); sendRef.current(); }
  }, []);

  // Local edits show at once; one write follows once the changes pause (stepper taps coalesce).
  const edit = (next: HomeScene[], now = false) => {
    cur.current = next;
    setItems(next);
    setBad(false);
    clearTimeout(timer.current);
    timer.current = undefined;
    if (now) send(); else timer.current = setTimeout(send, 400);
  };
  const flip = (scene: string, on: boolean) => {
    const r = toggle(cur.current, scene, on);
    if (r.error) setBad(true); else edit(r.list, true);
  };
  const onMove = (e: PointerEvent, scene: string) => {
    const rows = list.current?.querySelectorAll<HTMLElement>('[data-scene]');
    const hit = rows && Array.from(rows).find((r) => { const b = r.getBoundingClientRect(); return e.clientY >= b.top && e.clientY <= b.bottom; });
    const to = hit?.dataset.scene;
    if (to && to !== scene) { const n = dragTo(cur.current, scene, to); if (n !== cur.current) { cur.current = n; setItems(n); } }
  };
  const start = (e: PointerEvent, scene: string) => {
    e.preventDefault();
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    setDrag(scene);
    dragging.current = true;
    const move = (ev: PointerEvent) => onMove(ev, scene);
    const end = () => {
      el.removeEventListener('pointermove', move);
      el.removeEventListener('pointerup', end);
      el.removeEventListener('pointercancel', end);
      setDrag(null);
      dragging.current = false;
      if (JSON.stringify(cur.current) !== JSON.stringify(lw.home_loop)) edit(cur.current, true);
    };
    el.addEventListener('pointermove', move);
    el.addEventListener('pointerup', end);
    el.addEventListener('pointercancel', end);
  };
  const key2 = (e: KeyboardEvent, scene: string) => {
    if (e.key !== 'ArrowUp' && e.key !== 'ArrowDown') return;
    e.preventDefault();
    const n = nudge(cur.current, scene, e.key === 'ArrowUp' ? -1 : 1);
    if (n !== cur.current) {
      edit(n, true);
      const btn = e.currentTarget as HTMLElement;
      requestAnimationFrame(() => list.current?.querySelector<HTMLElement>(`[data-scene="${scene}"] .grip`)?.focus() ?? btn.focus());
    }
  };
  return (
    <Group title="Home loop" footer={<span class={bad ? 'bad' : undefined}>Ride, laundry and night take over automatically. Regular loop: {regularSeconds(items)} s.</span>}>
      <div ref={list}>
        {items.map((x) => {
          const m = SCENE_INFO[x.scene] ?? { name: x.scene, desc: '' };
          return (
            <div key={x.scene} data-scene={x.scene} class={`row loopr${x.enabled ? '' : ' off'}${drag === x.scene ? ' dragging' : ''}`}>
              {m.fixed ? <span class="grip" aria-hidden="true" /> : (
                <button type="button" class="grip" aria-label={`Reorder ${m.name}. Drag, or use the up and down arrow keys.`} onPointerDown={(e) => start(e, x.scene)} onKeyDown={(e) => key2(e, x.scene)}>
                  <IconGrip size={20} />
                </button>
              )}
              <span class="lbl">
                <span class="hl">{m.name}{m.cond && <span class="chip">when active</span>}</span>
                <span class="sec">{m.desc}</span>
              </span>
              <Stepper label={`${m.name} duration`} unit="s" value={x.duration_s} min={MIN_S} max={MAX_S} step={STEP_S} onChange={(v) => edit(setSeconds(cur.current, x.scene, v - x.duration_s))} />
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
