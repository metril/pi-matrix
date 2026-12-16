import { rollbackText } from './copy';
import type { components } from '../schema.d.ts';

export type UpdateStatus = components['schemas']['UpdateStatus'];
export type UpdateKind = 'uptodate' | 'available' | 'installing' | 'failed' | 'unsupported' | 'unknown';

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

export function updateView(u: UpdateStatus, installed: string, unit = 'this unit'): { kind: UpdateKind; text: string } {
  const inst = u.installed || installed;
  if (u.state === 'unsupported') return { kind: 'unsupported', text: "Updates aren't available on this system (development image)." };
  if (u.state === 'installing') return { kind: 'installing', text: `Installing ${u.latest ?? 'the update'}. ${unit} will restart.` };
  if (u.failed && (!u.latest || !newer(u.latest, u.failed))) return { kind: 'failed', text: rollbackText(unit, u.failed, inst) };
  if (!u.latest) return { kind: 'unknown', text: "Couldn't check for updates." };
  if (newer(u.latest, inst)) return { kind: 'available', text: `${u.latest} is available.` };
  return { kind: 'uptodate', text: 'Up to date' };
}

export function capWarning(cap: number): string | null {
  return cap > 50
    ? 'Above 50 % the panels can draw more than the J1 power input is rated for. Raise this only if your case is wired for it.'
    : null;
}

export const backupName = (name: string, d = new Date()): string => `${name}-backup-${d.toISOString().slice(0, 10)}.json`;
