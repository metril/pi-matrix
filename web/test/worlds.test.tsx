import { expect, test, vi } from 'vitest';
import { render } from 'preact-render-to-string';
import { WorldGroup, WorldPicker } from '../src/components/WorldPicker';
import { ListActs, Worlds } from '../src/screens/lw/Worlds';
import { PreviewForm } from '../src/screens/lw/Preview';
import { client } from '../src/lib/api';
import { putLw } from '../src/lib/lw';
import { groupWorlds, pick, previewBody, setMany, styleName, thumbOf, withRotation } from '../src/lib/worlds';

vi.stubGlobal('fetch', () => new Promise(() => {}));

const w = (id: string, style: string, name = id, how = '') => ({ id, name, how, style, events: [] });
const worlds = [w('skyline', 'classic', 'Skyline', 'Wind slants the rain'), w('coast', 'classic', 'Coast', 'Waves'), w('cave', 'inside', 'Ice cave'), w('x', 'madeup', 'Thing')];
const noop = () => {};
const picker = { worlds, selected: ['coast'], multi: true, label: 'Pool', onChange: noop, onPreview: noop };

test('grouping by style with readable names and a fallback', () => {
  expect(groupWorlds(worlds).map((g) => [g.name, g.all.length])).toEqual([['Classic', 2], ['Through a window', 1], ['Madeup', 1]]);
  expect(['cycled', 'papercut', 'tiny', 'woodblock'].map(styleName)).toEqual(['Colour-cycled', 'Paper-cut', 'Tiny worlds', 'Woodblock']);
});

test('search covers name, description and style', () => {
  const ids = (q: string) => groupWorlds(worlds, q).flatMap((g) => g.shown.map((x) => x.id));
  expect(ids('sky')).toEqual(['skyline']);
  expect(ids('rain wind')).toEqual(['skyline']);
  expect(ids('through a window')).toEqual(['cave']);
  expect(ids('classic')).toEqual(['skyline', 'coast']);
  expect(ids('zzz')).toEqual([]);
});

test('select per group, overall and single choice', () => {
  expect(setMany(['cave'], ['skyline', 'coast'], true)).toEqual(['cave', 'skyline', 'coast']);
  expect(setMany(['cave', 'coast'], ['skyline', 'coast'], false)).toEqual(['cave']);
  expect(pick(['coast'], 'cave', true, true)).toEqual(['coast', 'cave']);
  expect(pick(['coast'], 'cave', true, false)).toEqual(['cave']);
});

test('thumbnail cell follows the order within the style', () => {
  expect(thumbOf(worlds, worlds[1]!)).toEqual({ url: '/assets/thumbs-classic.png', y: 100 });
  expect(thumbOf(worlds, worlds[2]!)).toEqual({ url: '/assets/thumbs-inside.png', y: 0 });
});

test('an open group has labelled inputs; a closed one loads nothing', () => {
  const group = groupWorlds(worlds)[0]!;
  const h = render(<WorldGroup {...picker} group={group} open searching={false} onToggle={noop} />);
  for (const s of ['aria-expanded="true"', 'type="checkbox"', 'Select all in Classic', '1 of 2', 'Preview Skyline on the panel', 'wthumb', 'Wind slants the rain']) expect(h).toContain(s);
  expect(render(<WorldGroup {...picker} multi={false} group={group} open searching={false} onToggle={noop} />)).toContain('type="radio"');
  const closed = render(<WorldPicker {...picker} />);
  expect(closed).not.toContain('wthumb');
  expect(closed).not.toContain('type="checkbox"');
  expect(render(<WorldPicker {...picker} multi={false} />)).toContain('Selected: <b>Coast</b>');
});

test('save payload for each target', async () => {
  const rot = { mode: 'season' as const, fixed_world: 'skyline', pool: ['coast'], seasons: { winter: [], spring: [], summer: [], autumn: [] }, worlds_in_a_row: 1 };
  expect(withRotation(rot, 'fixed', ['cave']).fixed_world).toBe('cave');
  expect(withRotation(rot, 'pool', ['cave']).pool).toEqual(['cave']);
  expect(withRotation(rot, 'winter', ['cave']).seasons).toEqual({ ...rot.seasons, winter: ['cave'] });
  vi.spyOn(client, 'GET').mockResolvedValue({ data: { enabled: true, rotation: rot } } as never);
  const put = vi.spyOn(client, 'PUT').mockResolvedValue({ data: {} } as never);
  await putLw({ rotation: withRotation(rot, 'pool', ['cave']) });
  expect(put).toHaveBeenCalledWith('/lw/settings', { body: { enabled: true, rotation: { ...rot, pool: ['cave'] } } });
  vi.restoreAllMocks();
});

test('preview request leaves current weather and time out', () => {
  expect(previewBody('cave', '', '', 60)).toEqual({ action: 'show', scene: 'weather', world: 'cave', hold_s: 60 });
  expect(previewBody('cave', 'sleet', 'night', 30)).toEqual({ action: 'show', scene: 'weather', world: 'cave', hold_s: 30, sky: 'sleet', tod: 'night' });
});

test('preview form offers twelve weathers and a stop while showing', () => {
  const p = { worlds, world: worlds[0]!, error: '', onShow: noop, onStop: noop };
  const h = render(<PreviewForm {...p} showing="" />);
  expect(h.match(/<option/g)).toHaveLength(13 + 4 + 4);
  expect(h).toContain('Show on panel');
  expect(h).not.toContain('Stop preview');
  expect(render(<PreviewForm {...p} showing="Skyline" />)).toContain('Stop preview');
});

test('worlds in a row is offered only with a different world each loop', () => {
  const lw = (mode: string) => ({ rotation: { mode, fixed_world: 'skyline', pool: ['coast'], seasons: { winter: [], spring: [], summer: [], autumn: [] }, worlds_in_a_row: 3 } }) as never;
  const h = (mode: string) => render(<Worlds lw={lw(mode)} setLw={noop} worlds={worlds} unit="unit" />);
  for (const s of ['Worlds in a row', 'How many worlds play before the loop moves on. Each stays for Weather', 'aria-label="More Worlds in a row"', '<output aria-live="polite">3</output>']) expect(h('random_loop')).toContain(s);
  expect(h('daily_shuffle')).not.toContain('Worlds in a row');
});

test('unsaved ticks say so next to Save', () => {
  const acts = (dirty: boolean) => render(<ListActs dirty={dirty} bad={false} isDefault={false} onSave={noop} onReset={noop} />);
  expect(acts(true)).toContain('Not saved yet');
  expect(acts(false)).not.toContain('Not saved yet');
});
