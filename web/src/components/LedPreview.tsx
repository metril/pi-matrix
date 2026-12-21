import { useEffect, useRef, useState } from 'preact/hooks';
import { client } from '../lib/api';
import { getToken, onUnauthorized } from '../lib/auth';
import { netLimit } from '../lib/forms';
import { createPoller, createStream, drawDots, H, pitchFor, W } from '../lib/led';
import { useApp } from '../lib/store';
import type { components } from '../schema.d.ts';
import { Sheet } from './Sheet';

type Page = components['schemas']['Page'];
type Display = components['schemas']['DisplayStatus'];

export function previewLabel(d: Display | null | undefined, names: Record<string, string>): string {
  if (!d) return 'Panels';
  const n = (id?: string | null) => (id ? names[id] ?? id : '');
  if (d.source === 'playlist') return `Panels showing playlist ${n(d.playlist)}, page ${n(d.page)}`;
  if (d.source === 'page') return `Panels showing page ${n(d.page)}`;
  if (d.source === 'content') return 'Panels showing custom content';
  if (d.source === 'notification') return 'Panels showing a notification';
  return 'Panels showing an override';
}

export type LedSource = { mode: 'live' } | { mode: 'page'; page: Page } | { mode: 'blob'; blob: Blob };
type Status = 'loading' | 'ok' | 'error' | 'unavailable';

const cache = new Map<string, Blob>();
const CACHE_MAX = 64;
const remember = (k: string, b: Blob) => {
  cache.delete(k);
  cache.set(k, b);
  if (cache.size > CACHE_MAX) cache.delete(cache.keys().next().value as string);
};

async function decode(b: Blob): Promise<Uint8ClampedArray> {
  const bmp = await createImageBitmap(b);
  try {
    const c = document.createElement('canvas');
    c.width = W;
    c.height = H;
    const x = c.getContext('2d', { willReadFrequently: true })!;
    x.drawImage(bmp, 0, 0, W, H);
    return x.getImageData(0, 0, W, H).data;
  } finally {
    bmp.close?.();
  }
}

const hhmmss = (t: number) => new Date(t).toTimeString().slice(0, 8);
const offColor = () => getComputedStyle(document.documentElement).getPropertyValue('--led-off').trim() || 'rgba(255,255,255,.06)';

function Canvas({ src, size, names, label, paused }: { src: LedSource; size: 'hero' | 'thumb'; names: Record<string, string>; label?: string; paused?: boolean }) {
  const cv = useRef<HTMLCanvasElement>(null);
  const px = useRef<Uint8ClampedArray | null>(null);
  const [status, setStatus] = useState<Status>('loading');
  const [msg, setMsg] = useState('');
  const [last, setLast] = useState(0);
  const panelOn = useApp((s) => s.full?.panel.on);
  const display = useApp((s) => s.full?.display);
  const offline = useApp((s) => s.conn.kind !== 'live');
  const off = panelOn === false;
  const offRef = useRef(off);
  offRef.current = off;
  const seq = useRef(0);
  const alive = useRef(true);
  useEffect(() => () => void (alive.current = false), []);
  const thumb = size === 'thumb';

  const paint = () => {
    const el = cv.current;
    if (!el) return;
    const pitch = pitchFor(el.clientWidth || 300, globalThis.devicePixelRatio || 1);
    if (el.width !== pitch * W) {
      el.width = pitch * W;
      el.height = pitch * H;
    }
    drawDots(el.getContext('2d')!, offRef.current ? null : px.current, pitch, { offColor: offColor(), glow: !thumb });
  };
  const show = async (b: Blob) => {
    const n = ++seq.current;
    const d = await decode(b);
    if (!alive.current || n !== seq.current) return;
    px.current = d;
    setStatus('ok');
    setLast(Date.now());
    paint();
  };

  const offRefs = useRef({ offline, paused: !!paused });
  offRefs.current = { offline, paused: !!paused };
  const syncRef = useRef<() => void>(() => {});
  useEffect(() => syncRef.current(), [offline, paused]);

  const key = src.mode === 'page' ? JSON.stringify(src.page) : '';
  useEffect(() => {
    let dead = false;
    const guard = (p: Promise<void>) => p.catch(() => !dead && setStatus('error'));
    if (src.mode === 'blob') {
      guard(show(src.blob));
      return () => void (dead = true);
    }
    if (src.mode === 'page') {
      const hit = thumb ? cache.get(key) : undefined;
      if (hit) {
        guard(show(hit));
        return () => void (dead = true);
      }
      setStatus('loading');
      const t = setTimeout(async () => {
        try {
          const run = () => (dead ? null : client.POST('/preview', { params: { query: { scale: 1 } }, body: src.page, parseAs: 'blob' }));
          const r = await (thumb ? netLimit(async () => run()) : run());
          if (!r || dead) return;
          if (r.response.status === 422) {
            const e = r.error as unknown as { message?: string } | undefined;
            setMsg(e?.message ?? '');
            setStatus('unavailable');
          } else if (r.data) {
            if (thumb) remember(key, r.data as Blob);
            await show(r.data as Blob);
          } else setStatus('error');
        } catch {
          if (!dead) setStatus('error');
        }
      }, 400);
      return () => {
        dead = true;
        clearTimeout(t);
      };
    }
    const onFrame = (b: Blob) => void guard(show(b));
    const poller = createPoller({
      fetch: async (signal) => {
        const r = await client.GET('/preview', { params: { query: { scale: 1 } }, parseAs: 'blob', signal });
        if (!r.data) throw new Error('preview');
        return r.data as Blob;
      },
      onFrame,
      onError: () => !dead && setStatus('error'),
      visible: () => !document.hidden,
    });
    const stream = createStream({
      open: async (signal) => {
        const t = getToken();
        const r = await fetch('/api/v1/preview/stream?format=png&scale=1', { signal, headers: t ? { Authorization: `Bearer ${t}` } : {} });
        if (r.status === 401) onUnauthorized();
        return r;
      },
      onFrame,
      onError: () => !dead && setStatus('error'),
      onUnsupported: () => {
        if (dead) return;
        fallback = true;
        poller.start();
        sync();
      },
      onResume: () => {
        fallback = false;
        poller.stop();
      },
      visible: () => !document.hidden,
    });
    let fallback = false;
    let onScreen = true;
    const sync = () => {
      const v = onScreen && !document.hidden && !offRefs.current.offline && !offRefs.current.paused;
      stream.setVisible(v);
      poller.setVisible(v && fallback);
    };
    syncRef.current = sync;
    const io = typeof IntersectionObserver === 'function' ? new IntersectionObserver((es) => { onScreen = es[es.length - 1].isIntersecting; sync(); }) : null;
    if (cv.current) io?.observe(cv.current);
    document.addEventListener('visibilitychange', sync);
    sync();
    stream.start();
    return () => {
      dead = true;
      stream.stop();
      poller.stop();
      io?.disconnect();
      document.removeEventListener('visibilitychange', sync);
    };
  }, [src.mode, key, src.mode === 'blob' ? src.blob : null]);

  useEffect(() => {
    paint();
    const el = cv.current;
    if (!el || typeof ResizeObserver !== 'function') return;
    const ro = new ResizeObserver(paint);
    ro.observe(el);
    return () => ro.disconnect();
  }, [off]);

  const stale = src.mode === 'live' && offline && last > 0;
  const aria = label ?? previewLabel(display, names);
  return (
    <div class={`led led-${size}${stale ? ' led-stale' : ''}`}>
      <canvas ref={cv} role="img" aria-label={aria} class="led-cv" />
      {off && status !== 'error' && <span class="chip led-chip led-mid">Panels off</span>}
      {(status === 'error' || status === 'unavailable') && <span class="chip led-chip">Preview unavailable</span>}
      {status === 'unavailable' && msg && <span class="led-cap">Preview unavailable: {msg}</span>}
      {stale && last > 0 && <span class="chip led-chip">Last frame {hhmmss(last)}</span>}
    </div>
  );
}

export function LedPreview(p: { src: LedSource; size?: 'hero' | 'thumb'; names?: Record<string, string>; label?: string }) {
  const [open, setOpen] = useState(false);
  const size = p.size ?? 'hero';
  const names = p.names ?? {};
  const display = useApp((s) => s.full?.display);
  const title = p.label ?? previewLabel(display, names);
  return (
    <>
      <button type="button" class="led-btn" aria-label={`Enlarge: ${title}`} onClick={() => setOpen(true)}>
        <Canvas src={p.src} size={size} names={names} label={p.label} paused={open} />
      </button>
      <Sheet open={open} onClose={() => setOpen(false)} title="Preview">
        {open && <Canvas src={p.src} size="hero" names={names} label={p.label} />}
      </Sheet>
    </>
  );
}
