import { useEffect, useRef, useState } from 'preact/hooks';
import type { KeyboardEvent } from 'preact/compat';
import { IconCheck, IconChevd, IconMinus, IconPause, IconPlus, IconResume, IconSkipBack, IconSkipForward } from '../icons';
import { PRESETS, canLess, canMore, fmtLeft, fmtLen, hint, loadUsual, remaining, ringFraction, roundUsual, saveUsual } from '../lib/pause';

const R = 41;
const C = 2 * Math.PI * R;

type Props = {
  paused: boolean;
  /** Unix seconds the pause ends; null/undefined when paused without a limit. */
  until?: number | null;
  stepable: boolean;
  busy: string | null;
  /** Start (minutes > 0, or 0 for no limit), change or end a pause. */
  onPause: (on: boolean, minutes: number, key: string) => void;
  /** Move the end of the running pause by this many minutes (the unit clamps it). */
  onAdjust: (deltaMinutes: number, key: string) => void;
  onStep: (dir: 'prev' | 'next') => void;
  /** A world is showing: Previous/Next change it. */
  world?: boolean;
  /** Living Window only: move on to the next scene. */
  onSkip?: () => void;
  /** Why Skip scene cannot move now. */
  skipWhy?: string;
};

export function Transport({ paused, until, stepable, busy, onPause, onAdjust, onStep, world, onSkip, skipWhy }: Props) {
  const [usual, setUsual] = useState(loadUsual);
  const [sel, setSel] = useState<number | null>(null);
  const [open, setOpen] = useState<{ x: number; y: number } | null>(null);
  const [, tick] = useState(0);
  const orig = useRef(0);
  const reset = useRef(true);
  const lastUntil = useRef<number | null>(null);
  const timedSession = useRef(false);
  const mid = useRef<HTMLButtonElement>(null);
  const menu = useRef<HTMLDivElement>(null);

  const timed = paused && !!until;
  if (paused && until) timedSession.current = true;
  else if (!paused) timedSession.current = false;
  // Just before the unit reports the resume, a timed pause briefly has no end time: treat it as 0:00, not "No limit".
  const expired = paused && !until && timedSession.current;
  const left = timed ? remaining(until!, Date.now()) : 0;
  if (!paused) { orig.current = 0; reset.current = true; lastUntil.current = null; }
  else if (timed && (!orig.current || (reset.current && until !== lastUntil.current))) { orig.current = left; reset.current = false; lastUntil.current = until!; }
  else if (timed) { orig.current = Math.max(orig.current, left); lastUntil.current = until!; }

  useEffect(() => {
    if (!timed) return;
    let id: ReturnType<typeof setInterval> | undefined;
    const go = () => { stop(); if (!document.hidden) { tick((n) => n + 1); id = setInterval(() => tick((n) => n + 1), 1000); } };
    const stop = () => { if (id) clearInterval(id); id = undefined; };
    go();
    document.addEventListener('visibilitychange', go);
    return () => { stop(); document.removeEventListener('visibilitychange', go); };
  }, [timed]);

  const close = (back?: boolean) => { setOpen(null); if (back) mid.current?.focus(); };
  useEffect(() => {
    if (!open) return;
    const items = menu.current?.querySelectorAll<HTMLElement>('button');
    (menu.current?.querySelector<HTMLElement>('[aria-checked=true]') ?? items?.[0])?.focus();
    const down = (e: PointerEvent) => { const t = e.target as Node; if (!menu.current?.contains(t) && !mid.current?.contains(t)) setOpen(null); };
    const away = () => setOpen(null);
    document.addEventListener('pointerdown', down);
    addEventListener('scroll', away, true);
    addEventListener('resize', away);
    return () => { document.removeEventListener('pointerdown', down); removeEventListener('scroll', away, true); removeEventListener('resize', away); };
  }, [open]);
  useEffect(() => { if (!paused) setOpen(null); }, [paused]);

  const openMenu = () => {
    const r = mid.current!.getBoundingClientRect();
    const w = 176;
    const h = PRESETS.length * 40 + 8;
    const x = Math.max(8, Math.min(innerWidth - w - 8, r.left + r.width / 2 - w / 2));
    const y = r.bottom + 6 + h > innerHeight - 8 && r.top - 6 - h > 8 ? r.top - 6 - h : r.bottom + 6;
    setOpen({ x, y });
  };
  const choose = (m: number) => {
    setSel(m); setUsual(m); saveUsual(m); reset.current = true;
    if (!m) timedSession.current = false;
    close(true);
    onPause(true, m, 'pause');
  };
  const nudge = (dir: -1 | 1) => {
    if (dir < 0 ? !canLess(left) : !canMore(left)) return;
    const u = roundUsual(left + dir * 900);
    setSel(null); setUsual(u); saveUsual(u);
    onAdjust(dir * 15, dir < 0 ? 'less' : 'more');
  };
  const toggle = () => {
    close();
    if (paused) { onPause(false, 0, 'pause'); return; }
    reset.current = true; setSel(usual || null);
    onPause(true, usual, 'pause');
  };
  const menuKey = (e: KeyboardEvent<HTMLDivElement>) => {
    const it = Array.from(menu.current?.querySelectorAll<HTMLElement>('button') ?? []);
    const i = it.indexOf(document.activeElement as HTMLElement);
    if (e.key === 'Escape') { e.preventDefault(); close(true); }
    else if (e.key === 'Tab') close();
    else if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(e.key)) {
      e.preventDefault();
      it[e.key === 'Home' ? 0 : e.key === 'End' ? it.length - 1 : (i + (e.key === 'ArrowDown' ? 1 : -1) + it.length) % it.length]?.focus();
    }
  };

  const noLim = paused && !timed && !expired;
  const why = 'Not available: only one page is showing';
  const lessWhy = noLim ? 'Pick a length from the menu' : 'Less than 15 min left';
  const moreWhy = noLim ? 'Pick a length from the menu' : '24 h is the longest';
  const lessOff = noLim || expired || !canLess(left);
  const moreOff = noLim || expired || !canMore(left);
  const checked = noLim ? 0 : sel;
  const stepBtn = (dir: 'prev' | 'next') => {
    const name = `${dir === 'prev' ? 'Previous' : 'Next'}${world ? ' world' : ''}`;
    return (
      <button type="button" class="ib" aria-label={name} aria-disabled={!stepable} aria-busy={busy === dir || undefined} title={stepable ? name : why} onClick={() => stepable && busy !== dir && onStep(dir)}>
        {dir === 'prev' ? <IconSkipBack /> : <IconSkipForward />}
      </button>
    );
  };
  const ppLabel = paused ? 'Resume' : usual ? `Pause for ${fmtLen(usual)}` : 'Pause until you resume';

  return (
    <div class={`tp${paused ? ' paused' : ''}`}>
      <div class="bar">
        {stepBtn('prev')}
        <div class="pw">
          <svg class="pring" viewBox="0 0 88 88" aria-hidden="true">
            <circle class="tr" cx="44" cy="44" r={R} />
            <circle class="pr" cx="44" cy="44" r={R} stroke-dasharray={C} stroke-dashoffset={C * (1 - ringFraction(left, orig.current))} opacity={timed || expired ? 1 : 0} />
          </svg>
          <button type="button" class="pb" aria-label={paused ? 'Resume' : 'Pause'} title={ppLabel} aria-busy={busy === 'pause' || undefined} onClick={() => busy !== 'pause' && toggle()}>
            {paused ? <IconResume size={32} /> : <IconPause size={32} />}
          </button>
        </div>
        {stepBtn('next')}
      </div>
      <div class="lower">
        <div class="adjw">
          <div class="pill" role="group" aria-label="Pause time left" style={paused ? undefined : { visibility: 'hidden' }}>
            <button type="button" class="sb" aria-label={lessOff ? lessWhy : '15 minutes less'} title={lessOff ? lessWhy : '15 minutes less'} aria-disabled={lessOff} onClick={() => !lessOff && busy !== 'less' && nudge(-1)}><IconMinus size={18} /><span>15m</span></button>
            <button type="button" class="mid" ref={mid} aria-haspopup="menu" aria-expanded={!!open} title="Choose a length" onClick={() => (open ? close(true) : openMenu())} onKeyDown={(e) => { if (e.key === 'ArrowDown') { e.preventDefault(); openMenu(); } }}>
              <span role="timer" aria-live="off">{noLim ? 'No limit' : `${fmtLeft(left)} left`}</span><IconChevd size={16} />
            </button>
            <button type="button" class="sb" aria-label={moreOff ? moreWhy : '15 minutes more'} title={moreOff ? moreWhy : '15 minutes more'} aria-disabled={moreOff} onClick={() => !moreOff && busy !== 'more' && nudge(1)}><IconPlus size={18} /><span>15m</span></button>
          </div>
          <p class="sub" role="status">{paused ? 'Paused' : hint(usual)}</p>
        </div>
      </div>
      {onSkip && <button type="button" class="skip" aria-busy={busy === 'skip' || undefined} aria-disabled={!!skipWhy} title={skipWhy ?? 'Skip scene'} onClick={() => !skipWhy && busy !== 'skip' && onSkip()}>Skip scene<IconSkipForward size={16} /></button>}
      {open && paused && (
        <div class="menu" ref={menu} role="menu" aria-label="Pause length" style={{ left: open.x, top: open.y }} onKeyDown={menuKey}>
          {PRESETS.map(([m, t]) => (
            <button type="button" role="menuitemradio" aria-checked={checked === m} onClick={() => choose(m)}><IconCheck size={18} />{t}</button>
          ))}
        </div>
      )}
    </div>
  );
}
