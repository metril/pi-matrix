import { expect, test } from 'vitest';
import { render } from 'preact-render-to-string';
import { PageForm } from '../src/screens/library/PageEditor';
import { PagesView } from '../src/screens/library/Pages';
import { emptyPage } from '../src/lib/forms';
import { AppCtx, createStore } from '../src/lib/store';

const wrap = (el: preact.JSX.Element) => {
  const st = createStore();
  st.set({ health: { hostname: 'lyssa', unit_id: 'u1' } as never, conn: { kind: 'live' } as never });
  return render(<AppCtx.Provider value={st}>{el}</AppCtx.Provider>);
};
const form = (p = emptyPage('graph'), isNew = false) =>
  wrap(<PageForm saved={isNew ? null : p} existing={[]} onSaved={() => {}} onClose={() => {}} />);

test('graph shows points count', () => {
  const h = form({ ...emptyPage('graph'), points: [1, 2, 3] } as never);
  expect(h).toContain('3 points');
  expect(h).toContain('No changes');
});

test('clock has three toggles', () => {
  expect((form(emptyPage('clock')).match(/role="switch"/g) ?? []).length).toBe(3);
});

test('new page cannot show now', () => {
  expect(form(emptyPage('text'), true)).not.toContain('Show now');
});

test('page limit disables New with helper', () => {
  const pages = Array.from({ length: 32 }, (_, i) => ({ ...emptyPage('text'), id: `p${i}` }));
  const h = wrap(<PagesView pages={pages} limit={32} error={false} onRetry={() => {}} />);
  expect(h).toContain('32 of 32 pages');
  expect(h).toContain('Page limit reached (32). Delete one to add another.');
  expect(h).toMatch(/<button[^>]*disabled[^>]*>[^<]*(<[^>]*>)*New page/);
});

test('empty and error copy', () => {
  expect(wrap(<PagesView pages={[]} limit={32} error={false} onRetry={() => {}} />)).toContain('No pages yet. Pages are screens the panels rotate through: text, values, clocks, graphs.');
  expect(wrap(<PagesView pages={null} limit={32} error onRetry={() => {}} />)).toContain("Couldn't load pages.");
});
