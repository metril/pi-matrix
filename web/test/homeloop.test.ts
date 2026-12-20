import { expect, test } from 'vitest';
import { dragTo, nudge, regularSeconds, setSeconds, toggle, type HomeScene } from '../src/lib/homeloop';

const d = (...ids: string[]): HomeScene[] => ids.map((scene) => ({ scene, enabled: true, duration_s: 10 }));
const ids = (l: HomeScene[]) => l.map((x) => x.scene);

test('dragTo moves a scene onto another row', () => {
  expect(ids(dragTo(d('weather', 'almanac', 'calendar'), 'calendar', 'weather'))).toEqual(['calendar', 'weather', 'almanac']);
  expect(ids(dragTo(d('weather', 'almanac', 'calendar'), 'weather', 'calendar'))).toEqual(['almanac', 'calendar', 'weather']);
});
test('now playing never moves and is hopped over', () => {
  const l = d('weather', 'now_playing', 'air');
  expect(dragTo(l, 'now_playing', 'weather')).toBe(l);
  expect(ids(nudge(l, 'air', -1))).toEqual(['air', 'weather', 'now_playing']);
  expect(nudge(l, 'weather', -1)).toBe(l);
});
test('stepper clamps to 5-60 s', () => {
  expect(setSeconds(d('weather'), 'weather', -50)[0]!.duration_s).toBe(5);
  expect(setSeconds(d('weather'), 'weather', 100)[0]!.duration_s).toBe(60);
});
test('the last regular scene cannot be turned off; conditional ones can', () => {
  const l = d('weather', 'air');
  expect(toggle(l, 'weather', false).error).toBe(true);
  const r = toggle(l, 'air', false);
  expect(r.error).toBe(false);
  expect(r.list[1]!.enabled).toBe(false);
  expect(regularSeconds(r.list)).toBe(10);
});

test('now playing does not count as a regular scene', () => {
  expect(toggle(d('weather', 'now_playing'), 'weather', false).error).toBe(true);
});
