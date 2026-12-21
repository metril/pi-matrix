/** Pure math for the Now transport bar: pause countdown, 15 min steps, ring and length presets. */

export const STEP_S = 900;
export const MAX_S = 86400;
/** Minutes; 0 means no limit. */
export const PRESETS: [number, string][] = [[15, '15 min'], [30, '30 min'], [60, '1 h'], [120, '2 h'], [240, '4 h'], [480, '8 h'], [0, 'No limit']];
export const DEFAULT_USUAL = 60;

/** Offset of the unit's clock from the browser's, in ms (unit minus browser). */
let skewMs = 0;
export const setSkew = (ms: number) => { skewMs = ms; };
export const getSkew = () => skewMs;
/** Skew from an HTTP `Date` header (whole seconds, so the true time is about half a second later). */
export const skewFromDate = (header: string | null, browserMs: number): number | null => {
  const t = header ? Date.parse(header) : NaN;
  return Number.isFinite(t) ? t + 500 - browserMs : null;
};

/** Seconds left until `pausedUntil` (unix s) by the unit's clock; never negative. */
export const remaining = (pausedUntil: number, browserMs: number, skew = skewMs) => Math.max(0, pausedUntil - (browserMs + skew) / 1000);

const p2 = (n: number) => String(n).padStart(2, '0');
/** m:ss, or h:mm:ss from one hour up. */
export function fmtLeft(sec: number): string {
  const s = Math.max(0, Math.ceil(sec));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  return h ? `${h}:${p2(m)}:${p2(s % 60)}` : `${m}:${p2(s % 60)}`;
}

/** Plain length: "1 h", "45 min", "1 h 15 min". */
export const fmtLen = (m: number) => (m % 60 === 0 ? `${m / 60} h` : m < 60 ? `${m} min` : `${Math.floor(m / 60)} h ${m % 60} min`);

export const canLess = (left: number) => left > STEP_S;
export const canMore = (left: number) => left < MAX_S;
/** Whole minutes (1-1440) for a pause of `left` seconds moved by `dir` quarter hours. */
export const stepMinutes = (left: number, dir: -1 | 1) => Math.round(Math.min(MAX_S, Math.max(STEP_S, left + dir * STEP_S)) / 60);
/** The usual length a pause of `left` seconds becomes: nearest 15 min, at least 15. */
export const roundUsual = (left: number) => Math.min(1440, Math.max(15, Math.round(left / STEP_S) * 15));
/** Share of the ring still full, 0..1. */
export const ringFraction = (left: number, total: number) => (total > 0 ? Math.min(1, Math.max(0, left / Math.max(total, left))) : 0);

export const hint = (usual: number) => (usual ? `Pauses for ${fmtLen(usual)}` : 'Pauses until you resume');

const KEY = 'pm.pauseUsual';
export function loadUsual(): number {
  try {
    const v = Number(localStorage.getItem(KEY));
    if (localStorage.getItem(KEY) !== null && Number.isInteger(v) && v >= 0 && v <= 1440) return v;
  } catch { /* storage unavailable */ }
  return DEFAULT_USUAL;
}
export function saveUsual(m: number) {
  try { localStorage.setItem(KEY, String(m)); } catch { /* storage unavailable */ }
}
