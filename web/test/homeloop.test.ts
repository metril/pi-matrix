import { expect, test } from 'vitest';
import { regularSeconds, SCENE_INFO, setSeconds, toggle, type HomeScene } from '../src/lib/homeloop';

const d = (...ids: string[]): HomeScene[] => ids.map((scene) => ({ scene, enabled: true, duration_s: 10 }));
const ids = (l: HomeScene[]) => l.map((x) => x.scene);

test('now playing is a movable scene that shows when active', () => {
  expect(SCENE_INFO.now_playing).toEqual({ name: 'Now Playing', desc: 'While music plays', cond: true });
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
