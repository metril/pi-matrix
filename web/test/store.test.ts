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

import { buildContent, buildFanMode, throttledHistory, unmatchedMsg } from '../src/store';

test('server_field_names_map_to_rows', () => {
  expect(fieldMsg({ field: 'content.id', message: 'm' }, 'content')).toBe('m');
  expect(fieldMsg({ field: 'content.id', message: 'm' }, 'content.id')).toBe('m');
  expect(fieldMsg({ field: 'mode.percent', message: 'm' }, 'mode')).toBe('m');
  expect(fieldMsg({ field: 'ssh_keys', message: 'm' }, 'ssh_keys')).toBe('m');
  expect(fieldMsg({ field: 'wifi.ssid', message: 'm' }, 'wifi')).toBe('m');
  expect(fieldMsg({ field: 'curve[1].temp_c', message: 'm' }, 'curve')).toBe('m');
  expect(fieldMsg({ field: 'brightnessx', message: 'm' }, 'brightness')).toBeUndefined();
});

test('unmatched_errors_surface', () => {
  expect(unmatchedMsg({ field: 'zzz', message: 'bad' }, ['on'])).toBe('zzz: bad');
  expect(unmatchedMsg({ field: 'on', message: 'bad' }, ['on'])).toBeUndefined();
});

test('build_content_and_fan_mode', () => {
  const v = { color: { r: 1, g: 2, b: 3 }, text: 'hi', id: 'p1' };
  expect(buildContent('page', v)).toEqual({ type: 'page', id: 'p1' });
  expect(buildContent('text', v)).toEqual({ type: 'text', color: v.color, text: 'hi' });
  expect(buildContent('blank', v)).toEqual({ type: 'blank' });
  expect(buildFanMode(true, 47)).toEqual({ mode: 'auto' });
  expect(buildFanMode(false, 47)).toEqual({ mode: 'manual', percent: 50 });
});

test('throttled_history_bits', () => {
  expect(throttledHistory(0)).toEqual([]);
  expect(throttledHistory((1 << 16) | (1 << 18))).toEqual(['under-voltage', 'throttled']);
});
