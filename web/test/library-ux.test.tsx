import { expect, test } from 'vitest';
import { render } from 'preact-render-to-string';
import { PlaylistsView } from '../src/screens/library/Playlists';
import { PlaylistForm } from '../src/screens/library/PlaylistEditor';
import { ContentSheet } from '../src/screens/ContentSheet';
import { ModePicker, lwMode } from '../src/components/LwMode';
import { AppCtx, createStore } from '../src/lib/store';
import { emptyPage } from '../src/lib/forms';

const wrap = (c: preact.ComponentChildren, o: Record<string, unknown> = {}) => {
  const st = createStore();
  st.set(o as never);
  return render(<AppCtx.Provider value={st}>{c}</AppCtx.Provider>);
};
const pg = { ...emptyPage('text'), id: 'a', name: 'A' } as never;
const pls = [
  { id: 'home', name: 'Home', items: [{ page: 'a' }], ha: true },
  { id: 'night', name: 'Night', items: [{ page: 'a' }], ha: false },
  { id: 'old', name: 'Old', items: [{ page: 'a' }] },
] as never;

test('playlist rows are whole links with fixed trailing slots and no count', () => {
  const h = wrap(<PlaylistsView playlists={pls} pages={[pg]} error={false} onRetry={() => {}} playing="home" />);
  expect(h).toContain('<h1 class="title">Playlists</h1>');
  expect(h).not.toMatch(/ of \d+ playlists/);
  const rows = h.match(/<a class="row[^>]*>.*?<\/a>/g)!;
  expect(rows).toHaveLength(3);
  for (const r of rows) {
    expect(r).toContain('class="slot sp"');
    expect(r).toContain('class="slot sh"');
    expect(r).toContain('class="muted"');
  }
  expect(rows[0]).toContain('Playing');
  expect(rows[0]).toContain('>HA<');
  expect(rows[1]).not.toContain('>HA<');
  expect(rows[1]).not.toContain('Playing');
  expect(rows[2]).toContain('>HA<');
});

test('playlist editor has the Home Assistant toggle between Name and Pages, off for a new playlist', () => {
  const h = wrap(<PlaylistForm saved={null} pages={[pg]} existing={[]} onSaved={() => {}} onClose={() => {}} />);
  expect(h.indexOf('>Name<')).toBeLessThan(h.indexOf('Show in Home Assistant'));
  expect(h.indexOf('Show in Home Assistant')).toBeLessThan(h.indexOf('>Pages<'));
  expect(h).toContain("Lists this playlist in Home Assistant's playlist select. Off keeps it web-only.");
  expect(h).toMatch(/aria-label="Show in Home Assistant"(?![^>]*checked)/);
  const on = wrap(<PlaylistForm saved={pls[2]} pages={[pg]} existing={[]} onSaved={() => {}} onClose={() => {}} />);
  expect(on).toMatch(/aria-label="Show in Home Assistant"[^>]*checked/);
});

const sheetState = (lw: boolean, content: unknown) => ({ full: { panel: { content }, lw: lw ? { scene: 'clock' } : null } });

test('sheet: Living Window kind with the mode, preset from the current content', () => {
  const h = wrap(<ContentSheet open onClose={() => {}} />, sheetState(true, { type: 'playlist', id: 'lw-night' }));
  expect(h).toMatch(/<option selected value="lw">Living Window<\/option>/);
  expect(h.indexOf('>Page<')).toBeLessThan(h.indexOf('>Playlist<'));
  expect(h.indexOf('>Playlist<')).toBeLessThan(h.indexOf('>Living Window<'));
  expect(h).toContain('The night clock only.');
  expect(h).toMatch(/name="sheet-mode"[^>]*checked/);
  expect(h).not.toContain('Turn on Living Window');
});

test('sheet: Living Window off disables the option and says why', () => {
  const h = wrap(<ContentSheet open onClose={() => {}} />, sheetState(false, { type: 'blank' }));
  expect(h).toMatch(/<option[^>]*disabled[^>]*value="lw"|<option[^>]*value="lw"[^>]*disabled/);
  expect(h).toContain('Turn on Living Window to show it here.');
});

test('mode picker lists the five modes with help for the chosen one', () => {
  const h = render(<ModePicker name="m" value="laundry" onChange={() => {}} />);
  for (const m of ['Auto', 'Home', 'Night', 'Laundry', 'Ride']) expect(h).toContain(`<span>${m}</span>`);
  expect(h).toContain('Washer, dryer or both for 30 s');
  expect(lwMode('lw-ride')).toBe('ride');
  expect(lwMode('home')).toBeNull();
});
