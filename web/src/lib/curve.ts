import type { components } from '../schema.d.ts';

export type CurvePoint = components['schemas']['CurvePoint'];

export const X: [number, number] = [20, 85];
export const Y: [number, number] = [0, 100];
export const MAX_PTS = 8;
export const MIN_PTS = 2;

const clamp = (n: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, n));
const snapT = (t: number) => Math.round(t);
const snapP = (p: number) => clamp(Math.round(p / 10) * 10, Y[0], Y[1]);

/** Move point i, snapped to 1 degC / 10 %, kept strictly between its neighbours' temperatures. */
export function movePoint(c: CurvePoint[], i: number, t: number, p: number): CurvePoint[] {
  if (i < 0 || i >= c.length) return c;
  const lo = i > 0 ? Math.floor(c[i - 1].temp_c) + 1 : X[0];
  const hi = i < c.length - 1 ? Math.ceil(c[i + 1].temp_c) - 1 : X[1];
  if (lo > hi) return c;
  const temp_c = clamp(snapT(t), lo, hi);
  return c.map((q, j) => (j === i ? { temp_c, percent: snapP(p) } : q));
}

/** Sorted insert; no-op at MAX_PTS, on a duplicate temperature, or outside X. */
export function addPoint(c: CurvePoint[], t: number, p: number): CurvePoint[] {
  const temp_c = snapT(t);
  if (c.length >= MAX_PTS || temp_c < X[0] || temp_c > X[1] || c.some((q) => q.temp_c === temp_c)) return c;
  return [...c, { temp_c, percent: snapP(p) }].sort((a, b) => a.temp_c - b.temp_c);
}

/** Insert at the midpoint of the widest temperature gap (first on ties), percent interpolated and snapped. No-op at MAX_PTS or when no gap has room. */
export function addInWidestGap(c: CurvePoint[]): CurvePoint[] {
  if (c.length < 2 || c.length >= MAX_PTS) return c;
  let at = 0;
  for (let i = 1; i < c.length - 1; i++) if (c[i + 1].temp_c - c[i].temp_c > c[at + 1].temp_c - c[at].temp_c) at = i;
  const t = Math.round((c[at].temp_c + c[at + 1].temp_c) / 2);
  return addPoint(c, t, interp(c, t));
}

export function removePoint(c: CurvePoint[], i: number): CurvePoint[] {
  return c.length <= MIN_PTS || i < 0 || i >= c.length ? c : c.filter((_, j) => j !== i);
}

/** Fan percent at temperature t (flat outside the curve). */
export function interp(c: CurvePoint[], t: number): number {
  if (!c.length) return 0;
  if (t <= c[0].temp_c) return c[0].percent;
  for (let i = 1; i < c.length; i++) {
    const a = c[i - 1], b = c[i];
    if (t <= b.temp_c) return a.percent + ((b.percent - a.percent) * (t - a.temp_c)) / (b.temp_c - a.temp_c);
  }
  return c[c.length - 1].percent;
}

/** Curve is valid for saving: 2-8 points, strictly increasing temps in X, percents in Y. */
export function curveError(c: CurvePoint[]): string | null {
  if (c.length < MIN_PTS || c.length > MAX_PTS) return `Use ${MIN_PTS} to ${MAX_PTS} points.`;
  for (let i = 0; i < c.length; i++) {
    const { temp_c: t, percent: p } = c[i];
    if (!Number.isFinite(t) || t < X[0] || t > X[1]) return `Temperature must be ${X[0]} to ${X[1]}${' '}°C.`;
    if (!Number.isFinite(p) || p < Y[0] || p > Y[1]) return `Speed must be ${Y[0]} to ${Y[1]}${' '}%.`;
    if (i > 0 && t <= c[i - 1].temp_c) return 'Temperatures must increase down the list.';
  }
  return null;
}

export type Level = 'ok' | 'warn' | 'danger';
export const levelFor = (temp: number): Level => (temp >= 80 ? 'danger' : temp >= 70 ? 'warn' : 'ok');

/** Fixed-size ring of the latest samples (default 10 min at 1 Hz). */
export class RingBuffer {
  private buf: number[] = [];
  constructor(private n = 600) {}
  push(v: number): void {
    this.buf.push(v);
    if (this.buf.length > this.n) this.buf.shift();
  }
  clear(): void { this.buf = []; }
  toArray(): number[] { return this.buf.slice(); }
  get length(): number { return this.buf.length; }
}
