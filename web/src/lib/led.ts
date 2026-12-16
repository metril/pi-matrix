export const W = 128;
export const H = 64;

export const pitchFor = (cssW: number, dpr: number): number => Math.max(2, Math.floor((cssW * dpr) / W));
export const isLit = (r: number, g: number, b: number): boolean => Math.max(r, g, b) >= 16;

const offCache = new Map<string, HTMLCanvasElement>();
function offDots(pitch: number, color: string): HTMLCanvasElement {
  const k = `${pitch}${color}`;
  const hit = offCache.get(k);
  if (hit) return hit;
  const c = document.createElement('canvas');
  c.width = pitch * W;
  c.height = pitch * H;
  const x = c.getContext('2d')!;
  x.fillStyle = color;
  const r = pitch * 0.4;
  x.beginPath();
  for (let j = 0; j < H; j++)
    for (let i = 0; i < W; i++) {
      x.moveTo((i + 0.5) * pitch + r, (j + 0.5) * pitch);
      x.arc((i + 0.5) * pitch, (j + 0.5) * pitch, r, 0, Math.PI * 2);
    }
  x.fill();
  offCache.set(k, c);
  if (offCache.size > 2) offCache.delete(offCache.keys().next().value as string);
  return c;
}

let lit: HTMLCanvasElement | null = null;
/** Draw the 128x64 frame as round dots; `px` is RGBA. Canvas must be pitch*128 wide. Null `px` draws only the off dots. */
export function drawDots(ctx: CanvasRenderingContext2D, px: Uint8ClampedArray | null, pitch: number, opts: { offColor: string; glow: boolean }): void {
  const cw = pitch * W;
  const ch = pitch * H;
  ctx.fillStyle = '#06080B';
  ctx.fillRect(0, 0, cw, ch);
  if (pitch >= 2) ctx.drawImage(offDots(pitch, opts.offColor), 0, 0);
  if (!px) return;
  lit ??= document.createElement('canvas');
  if (lit.width !== cw || lit.height !== ch) {
    lit.width = cw;
    lit.height = ch;
  }
  const lc = lit.getContext('2d')!;
  lc.clearRect(0, 0, cw, ch);
  const r = pitch >= 2 ? pitch * 0.4 : pitch / 2;
  const paths = new Map<string, number[]>();
  for (let j = 0; j < H; j++)
    for (let i = 0; i < W; i++) {
      const o = (j * W + i) * 4;
      if (!isLit(px[o], px[o + 1], px[o + 2])) continue;
      const key = `rgb(${px[o]},${px[o + 1]},${px[o + 2]})`;
      const a = paths.get(key);
      if (a) a.push(i, j);
      else paths.set(key, [i, j]);
    }
  paths.forEach((pts, key) => {
    lc.fillStyle = key;
    lc.beginPath();
    for (let k = 0; k < pts.length; k += 2) {
      const cx = (pts[k] + 0.5) * pitch;
      const cy = (pts[k + 1] + 0.5) * pitch;
      if (pitch >= 2) {
        lc.moveTo(cx + r, cy);
        lc.arc(cx, cy, r, 0, Math.PI * 2);
      } else lc.rect(pts[k] * pitch, pts[k + 1] * pitch, pitch, pitch);
    }
    lc.fill();
  });
  if (opts.glow && pitch >= 2) {
    ctx.save();
    ctx.globalCompositeOperation = 'lighter';
    ctx.globalAlpha = 0.55;
    ctx.filter = `blur(${Math.max(2, pitch * 1.1)}px)`;
    ctx.drawImage(lit, 0, 0);
    ctx.restore();
  }
  ctx.drawImage(lit, 0, 0);
}

export interface PollerOpts {
  fetch: (signal: AbortSignal) => Promise<Blob>;
  onFrame: (b: Blob) => void;
  onError: () => void;
  delayMs?: number;
  timeoutMs?: number;
  visible: () => boolean;
}
/** Sequential poller: next request `delayMs` after the previous response; idle while hidden. */
export function createPoller(o: PollerOpts) {
  const delay = o.delayMs ?? 1000;
  const timeout = o.timeoutMs ?? 5000;
  let on = false;
  let vis = true;
  let busy = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const can = () => on && vis && o.visible();
  const tick = async () => {
    timer = undefined;
    if (!can() || busy) return;
    busy = true;
    const ac = new AbortController();
    const to = setTimeout(() => ac.abort(), timeout);
    try {
      const b = await o.fetch(ac.signal);
      if (on) o.onFrame(b);
    } catch {
      if (on) o.onError();
    } finally {
      clearTimeout(to);
      busy = false;
    }
    if (on && can()) timer = setTimeout(tick, delay);
  };
  const kick = () => {
    if (!timer && !busy && can()) void tick();
  };
  return {
    start() {
      on = true;
      kick();
    },
    stop() {
      on = false;
      clearTimeout(timer);
      timer = undefined;
    },
    setVisible(v: boolean) {
      vis = v;
      if (!v) {
        clearTimeout(timer);
        timer = undefined;
      } else kick();
    },
  };
}
