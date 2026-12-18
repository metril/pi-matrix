import { expect, test } from 'vitest';
import { closedHash, href, initialRoute, notifyHash, parseRoute } from '../src/lib/router';

test('parse_routes', () => {
  expect(parseRoute('#/library/pages/new', '/')).toMatchObject({ name: 'library', tab: 'pages', id: 'new' });
  expect(parseRoute('#/library/media', '/')).toMatchObject({ name: 'library', tab: 'media' });
  expect(parseRoute('#/library', '/')).toMatchObject({ name: 'library', tab: 'pages' });
  expect(parseRoute('', '/setup')).toMatchObject({ name: 'setup' });
  expect(parseRoute('#/pair', '/')).toMatchObject({ name: 'pair' });
  expect(parseRoute('#/health', '/')).toMatchObject({ name: 'hardware' });
  expect(parseRoute('#/hardware', '/')).toMatchObject({ name: 'hardware' });
  expect(parseRoute('#/living', '/')).toMatchObject({ name: 'living', notify: false });
  expect(parseRoute('#/system', '/')).toMatchObject({ name: 'system', notify: false });
  expect(parseRoute('#/notify', '/')).toEqual({ name: 'now', notify: true });
  expect(parseRoute('#/nope', '/')).toMatchObject({ name: 'now', notify: false });
  expect(parseRoute('', '/')).toMatchObject({ name: 'now' });
});

test('href_round_trips', () => {
  for (const h of ['#/', '#/pair', '#/setup', '#/hardware', '#/living', '#/system', '#/library/pages', '#/library/playlists/abc', '#/library/media']) {
    expect(href(parseRoute(h, '/'))).toBe(h);
  }
});

test('initial_route', () => {
  expect(initialRoute({ name: 'now' }, { token: false, setupMode: true }).name).toBe('setup');
  expect(initialRoute({ name: 'now' }, { token: false, setupMode: false }).name).toBe('pair');
  expect(initialRoute({ name: 'setup' }, { token: false, setupMode: false }).name).toBe('setup');
  expect(initialRoute({ name: 'pair' }, { token: false, setupMode: false }).name).toBe('pair');
  expect(initialRoute({ name: 'hardware' }, { token: true, setupMode: false }).name).toBe('hardware');
});

test('notify_keeps_screen_underneath', () => {
  expect(parseRoute('#/health?notify', '/')).toMatchObject({ name: 'hardware', notify: true });
  expect(parseRoute('#/library/media?notify', '/')).toMatchObject({ name: 'library', tab: 'media', notify: true });
  expect(parseRoute('#/?notify', '/')).toMatchObject({ name: 'now', notify: true });
  expect(notifyHash('#/system')).toBe('#/system?notify');
  expect(notifyHash('')).toBe('#/?notify');
  expect(notifyHash('#/notify')).toBe('#/?notify');
  expect(closedHash('#/system?notify')).toBe('#/system');
  expect(closedHash('#/notify')).toBe('#/');
});
