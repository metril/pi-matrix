import { expect, test } from 'vitest';
import { backupName, cap1, capWarning, newer, updateView } from '../src/lib/system';

const base = { state: 'idle' as const, installed: '1.4.0', latest: '1.4.0' };
test('up to date', () => expect(updateView(base, '1.4.0')).toEqual({ kind: 'uptodate', text: 'Up to date' }));
test('available', () => expect(updateView({ ...base, latest: '1.5.0' }, '1.4.0').kind).toBe('available'));
test('available with a note', () => expect(updateView({ ...base, latest: '1.5.0', note: 'needs a manual install once' }, '1.4.0')).toEqual({ kind: 'manual', text: '1.5.0 is available but needs a manual install once.' }));
test('manual install gives the command', () => {
  const v = updateView({ ...base, latest: '1.5.0', note: 'needs a manual install once: rauc install https://example.com/a.raucb, then reboot' }, '1.4.0', 'unit');
  expect(v.kind).toBe('manual');
  expect(v.cmd).toBe('rauc install https://example.com/a.raucb && reboot');
});
test('installing', () => expect(updateView({ ...base, latest: '1.5.0', state: 'installing' }, '1.4.0', 'unit').text).toBe('Installing 1.5.0. Unit will restart.'));
test('failed uses rollback copy', () => {
  const v = updateView({ ...base, latest: '1.5.0', failed: '1.5.0' }, '1.4.0', 'unit');
  expect(v).toEqual({ kind: 'failed', text: "1.5.0 didn't start properly, so unit went back to 1.4.0. It won't retry this version automatically." });
});
test('unsupported and unknown', () => {
  expect(updateView({ ...base, state: 'unsupported' }, '1.4.0').text).toBe("Updates aren't available on this system (development image).");
  expect(updateView({ ...base, latest: null }, '1.4.0')).toEqual({ kind: 'unknown', text: "Couldn't check for updates." });
});
test('cap warning', () => {
  expect(capWarning(50)).toBeNull();
  expect(capWarning(51)).toContain('J1 power input');
});
test('newer and backup name', () => {
  expect(newer('1.10.0', '1.9.0')).toBe(true);
  expect(newer('1.4.0', '1.4.0')).toBe(false);
  expect(backupName('unit', new Date(2026, 11, 16, 23, 30))).toBe('unit-backup-2026-12-16.tar');
});
test('cap1', () => { expect(cap1('this unit')).toBe('This unit'); expect(cap1('')).toBe(''); });
test('before any check', () => expect(updateView({ ...base, latest: null }, '1.4.0', 'unit', false)).toEqual({ kind: 'unknown', text: 'Not checked yet' }));
