import { useEffect, useRef, useState } from 'preact/hooks';
import { IconGrip } from '../icons';
import { moveItem, rekey, type Entry } from '../lib/reorder';

/**
 * A reorderable setting: local edits show at once and one write follows once they pause.
 * Rows carry `data-key`; `grip` drags them or moves them with the arrow keys.
 */
export function useReorder<T>(server: T[], write: (l: T[]) => Promise<unknown>, idOf: (v: T) => string) {
  const [items, setItems] = useState<Entry<T>[]>(() => rekey([], server, idOf));
  const [dragging, setDragging] = useState<string | null>(null);
  const list = useRef<HTMLDivElement>(null);
  const cur = useRef(items);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const srv = useRef(server);
  srv.current = server;
  const key = JSON.stringify(server);
  const [seen, setSeen] = useState(key);
  const sending = useRef(0);
  const held = useRef(false);
  const [, redraw] = useState(0);
  const values = () => cur.current.map((e) => e.v);
  const show = (next: Entry<T>[]) => { cur.current = next; setItems(next); };
  // The server's copy is adopted only when no local edit is waiting, being dragged or in flight;
  // until then it stays unseen.
  if (seen !== key && timer.current === undefined && !held.current && sending.current === 0) {
    setSeen(key);
    if (JSON.stringify(values()) !== key) show(rekey(cur.current, server, idOf));
  }
  const send = () => {
    timer.current = undefined;
    sending.current++;
    // A copy that arrived during the write is looked at once it is done.
    void write(values()).finally(() => { sending.current--; redraw((n) => n + 1); });
  };
  const sendRef = useRef(send);
  sendRef.current = send;
  // Leaving the screen with a change still waiting writes it now.
  useEffect(() => () => {
    if (timer.current !== undefined) { clearTimeout(timer.current); sendRef.current(); }
  }, []);

  const commit = (next: Entry<T>[], now: boolean) => {
    show(next);
    clearTimeout(timer.current);
    timer.current = undefined;
    if (now) send(); else timer.current = setTimeout(send, 400);
  };
  const edit = (next: T[], now = false) => commit(rekey(cur.current, next, idOf), now);
  const at = (k: string | undefined) => cur.current.findIndex((e) => e.key === k);
  const onMove = (e: PointerEvent, k: string) => {
    const rows = list.current?.querySelectorAll<HTMLElement>('[data-key]');
    const hit = rows && Array.from(rows).find((r) => { const b = r.getBoundingClientRect(); return e.clientY >= b.top && e.clientY <= b.bottom; });
    const n = moveItem(cur.current, at(k), at(hit?.dataset.key));
    if (n !== cur.current) show(n);
  };
  const start = (e: PointerEvent, k: string) => {
    e.preventDefault();
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    setDragging(k);
    held.current = true;
    const move = (ev: PointerEvent) => onMove(ev, k);
    const end = () => {
      el.removeEventListener('pointermove', move);
      el.removeEventListener('pointerup', end);
      el.removeEventListener('pointercancel', end);
      setDragging(null);
      held.current = false;
      if (JSON.stringify(values()) !== JSON.stringify(srv.current)) commit(cur.current, true);
    };
    el.addEventListener('pointermove', move);
    el.addEventListener('pointerup', end);
    el.addEventListener('pointercancel', end);
  };
  const arrow = (e: KeyboardEvent, k: string) => {
    if (e.key !== 'ArrowUp' && e.key !== 'ArrowDown') return;
    e.preventDefault();
    const i = at(k);
    const n = moveItem(cur.current, i, i + (e.key === 'ArrowUp' ? -1 : 1));
    if (n !== cur.current) {
      commit(n, true);
      const btn = e.currentTarget as HTMLElement;
      requestAnimationFrame(() => list.current?.querySelector<HTMLElement>(`[data-key="${k}"] .grip`)?.focus() ?? btn.focus());
    }
  };
  const grip = (k: string, name: string) => (
    <button type="button" class="grip" aria-label={`Reorder ${name}. Drag, or use the up and down arrow keys.`} onPointerDown={(e) => start(e, k)} onKeyDown={(e) => arrow(e, k)}>
      <IconGrip size={20} />
    </button>
  );
  return { items, values, edit, list, dragging, grip };
}
