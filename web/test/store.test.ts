import { expect, test } from 'vitest';
import { applyEvent, fieldMsg, snap10, type FullState } from '../src/store';
import type { Event } from '../src/ws';

const base = {
  display: { queued: 0, source: 'content' },
  library_revision: 1,
  panel: { brightness: 100, content: { type: 'blank' }, on: true, white_balance: [1, 1, 1] },
  power: { estimate: { panel_a: [], strip_a: 0 }, scale: 1 },
  power_settings: {},
  stats: {},
  strip: { brightness: 128, color: { r: 1, g: 2, b: 3 }, effect: 'solid', on: false },
} as unknown as FullState;

test('apply_full_replaces', () => {
  const next = { ...base, library_revision: 9 };
  expect(applyEvent(base, { type: 'full', data: next })).toBe(next);
});

test('apply_panel_patches_only_panel', () => {
  const panel = { ...base.panel, brightness: 5 };
  const r = applyEvent(base, { type: 'panel', data: panel });
  expect(r.panel).toBe(panel);
  expect(r.strip).toBe(base.strip);
  expect(r.stats).toBe(base.stats);
});

test('apply_library_bumps_revision', () => {
  expect(applyEvent(base, { type: 'library', data: { revision: 7 } }).library_revision).toBe(7);
});

test('apply_unknown_type_ignored', () => {
  expect(applyEvent(base, { type: 'future', data: 1 } as unknown as Event)).toBe(base);
});

test('field_msg_and_snap', () => {
  expect(fieldMsg({ field: 'brightness', message: 'bad' }, 'brightness')).toBe('bad');
  expect(fieldMsg({ field: 'x', message: 'bad' }, 'brightness')).toBeUndefined();
  expect(snap10(3)).toBe(10);
  expect(snap10(47)).toBe(50);
  expect(snap10(200)).toBe(100);
});
