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

/** Incremental multipart/x-mixed-replace parser: parts carry Content-Length, chunks may split anywhere. */
export function createPartParser(onPart: (type: string, body: Uint8Array) => void) {
  let buf = new Uint8Array(0);
  const dec = new TextDecoder();
  const find = (a: Uint8Array): number => {
    for (let i = 0; i + 3 < a.length; i++) if (a[i] === 13 && a[i + 1] === 10 && a[i + 2] === 13 && a[i + 3] === 10) return i;
    return -1;
  };
  return (chunk: Uint8Array) => {
    const n = new Uint8Array(buf.length + chunk.length);
    n.set(buf);
    n.set(chunk, buf.length);
    buf = n;
    for (;;) {
      const end = find(buf);
      if (end < 0) return;
      const head = dec.decode(buf.subarray(0, end));
      const len = /content-length:\s*(\d+)/i.exec(head);
      if (!len) {
        buf = buf.slice(end + 4);
        continue;
      }
      const size = Number(len[1]);
      if (buf.length < end + 4 + size) return;
      const type = /content-type:\s*([^\r\n;]+)/i.exec(head)?.[1].trim() ?? 'image/png';
      onPart(type, buf.slice(end + 4, end + 4 + size));
      buf = buf.slice(end + 4 + size);
    }
  };
}

export interface StreamOpts {
  open: (signal: AbortSignal) => Promise<Response>;
  onFrame: (b: Blob) => void;
  onError: () => void;
  /** The device refused (503, stream slots full): the caller falls back to polling. */
  onUnsupported: () => void;
  /** The stream works again after an unsupported spell: stop polling. */
  onResume?: () => void;
  /** Retry after a 503 this often while visible (default 60 s). */
  unsupportedRetryMs?: number;
  visible: () => boolean;
  /** Abort a silent connection after this long (the device re-sends every 5 s). */
  idleMs?: number;
  retryMs?: number;
}
/** Live multipart stream with the createPoller API; reconnects with backoff while visible. */
export function createStream(o: StreamOpts) {
  const idle = o.idleMs ?? 15000;
  const base = o.retryMs ?? 1000;
  const again = o.unsupportedRetryMs ?? 60000;
  let degraded = false;
  let on = false;
  let vis = true;
  let ac: AbortController | undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let fails = 0;
  let gen = 0;
  const can = () => on && vis && o.visible();
  const halt = () => {
    gen++;
    clearTimeout(timer);
    timer = undefined;
    ac?.abort();
    ac = undefined;
  };
  const run = async () => {
    timer = undefined;
    if (!can() || ac) return;
    const me = ++gen;
    const mine = (ac = new AbortController());
    let watch: ReturnType<typeof setTimeout> | undefined;
    const arm = () => {
      clearTimeout(watch);
      watch = setTimeout(() => mine.abort(), idle);
    };
    let fatal = false;
    try {
      arm();
      const r = await o.open(mine.signal);
      if (r.status === 503) {
        fatal = true;
        void r.body?.cancel().catch(() => {});
        if (gen === me) {
          degraded = true;
          o.onUnsupported();
          timer = setTimeout(run, again);
        }
        return;
      }
      if (!r.ok || !r.body) {
        void r.body?.cancel().catch(() => {});
        throw new Error(`stream ${r.status}`);
      }
      const parse = createPartParser((type, body) => {
        if (gen !== me) return;
        fails = 0;
        if (degraded) {
          degraded = false;
          o.onResume?.();
        }
        o.onFrame(new Blob([body as BlobPart], { type }));
      });
      const rd = r.body.getReader();
      for (;;) {
        const { done, value } = await rd.read();
        if (done) break;
        arm();
        parse(value);
      }
    } catch {
      /* fall through to retry */
    } finally {
      clearTimeout(watch);
      if (gen === me) {
        ac = undefined;
        if (!fatal && can()) {
          fails++;
          if (fails > 1) o.onError();
          timer = setTimeout(run, Math.min(base * 2 ** (fails - 1), 10000));
        }
      }
    }
  };
  return {
    start() {
      on = true;
      if (can() && !ac && !timer) void run();
    },
    stop() {
      on = false;
      halt();
    },
    setVisible(v: boolean) {
      vis = v;
      if (!v) halt();
      else if (can() && !ac && !timer) void run();
    },
  };
}
