export const TS = '\u2009';
export const fmtTemp = (c: number) => `${c.toFixed(0)}${TS}°C`;
export const fmtLoad = (n: number) => n.toFixed(2);
export const fmtVolts = (v: number) => `${v.toFixed(2)}${TS}V`;
export const fmtMB = (bytes: number) => `${(bytes / 1048576).toFixed(1)}${TS}MB`;
export const fmtAmps = (a: number) => `${a.toFixed(1)}${TS}A`;
export const fmtPct = (n: number) => `${Math.round(n)}${TS}%`;
export function fmtUptime(s: number): string {
  const d = Math.floor(s / 86400), h = Math.floor((s % 86400) / 3600), m = Math.floor((s % 3600) / 60);
  if (d) return `${d}${TS}d ${h}${TS}h`;
  if (h) return `${h}${TS}h ${m}${TS}min`;
  return `${m}${TS}min`;
}
export const stripPct = (b: number) => Math.max(1, Math.round((b * 100) / 255));
export const stripRaw = (pct: number) => Math.max(1, Math.round((pct * 255) / 100));
