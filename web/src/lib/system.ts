import { rollbackText } from './copy';
import type { components } from '../schema.d.ts';

export type UpdateStatus = components['schemas']['UpdateStatus'];
export type ChannelStatus = components['schemas']['ChannelStatus'];
export type UpdateKind = 'uptodate' | 'available' | 'manual' | 'installing' | 'failed' | 'unsupported' | 'unknown';

const nums = (v: string) => v.replace(/^v/, '').split(/[.+-]/).map((p) => parseInt(p, 10) || 0);
/** True if version a is newer than b. */
export function newer(a: string, b: string): boolean {
  const x = nums(a), y = nums(b);
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    const d = (x[i] ?? 0) - (y[i] ?? 0);
    if (d) return d > 0;
  }
  return false;
}

export const cap1 = (s: string): string => s.charAt(0).toUpperCase() + s.slice(1);

export function updateView(u: ChannelStatus, installed: string, unit = 'this unit', checked = true): { kind: UpdateKind; text: string; cmd?: string } {
  const inst = u.installed || installed;
  if (u.state === 'unsupported') return { kind: 'unsupported', text: "Updates aren't available on this system (development image)." };
  if (u.state === 'installing') return { kind: 'installing', text: `Installing ${u.latest ?? 'the update'}. ${cap1(unit)} will restart.` };
  if (u.failed && (!u.latest || !newer(u.latest, u.failed))) return { kind: 'failed', text: rollbackText(unit, u.failed, inst) };
  if (!u.latest) return { kind: 'unknown', text: checked ? "Couldn't check for updates." : 'Not checked yet' };
  if (newer(u.latest, inst)) {
    if (!u.note) return { kind: 'available', text: `${u.latest} is available.` };
    const m = /rauc install (\S+?),? then reboot/.exec(u.note);
    return m
      ? { kind: 'manual', text: `${u.latest} is available, but ${unit}'s current OS can't install it from here. Install it once over SSH; later updates install normally.`, cmd: `rauc install ${m[1]} && reboot` }
      : { kind: 'manual', text: `${u.latest} is available but ${u.note}.` };
  }
  return { kind: 'uptodate', text: 'Up to date' };
}

/** Backend error set when the release check itself fails. */
export const CHECK_ERROR = "couldn't check for updates";

/** One-line result of a manual update check. */
export function checkResult(u: UpdateStatus, installed: string, unit = 'this unit'): string {
  const k = [updateView(u.app, installed, unit).kind, updateView(u.os, '', unit).kind];
  if (u.last_check_ok === false || k.includes('unknown')) return "Couldn't check for updates";
  return k.some((x) => x === 'available' || x === 'manual') ? 'Update available' : 'Up to date';
}

export function capWarning(cap: number): string | null {
  return cap > 50
    ? 'Above 50 % the panels can draw more than the J1 power input is rated for. Raise this only if your case is wired for it.'
    : null;
}

export const backupName = (name: string, d = new Date()): string => {
  const p = (n: number) => String(n).padStart(2, '0');
  return `${name}-backup-${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}.tar`;
};

/** Copy of `gains` with channel `i` set to `pct` percent. */
export const withGain = (gains: number[], i: number, pct: number): number[] => gains.map((g, j) => (j === i ? pct / 100 : g));
