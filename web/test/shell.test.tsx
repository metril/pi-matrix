import { expect, test } from 'vitest';
import { render } from 'preact-render-to-string';
import { Shell } from '../src/components/Shell';
import { AppCtx, createStore } from '../src/lib/store';

const health = { hostname: 'unit', ok: true, setup_mode: false, unit_id: 'u1', version: '1.4.0' } as never;

function html(conn: unknown = { kind: 'live' }, path = 'now') {
  const st = createStore();
  st.set({ health, conn: conn as never });
  const route = path === 'now' ? { name: 'now' as const } : { name: 'hardware' as const };
  return render(
    <AppCtx.Provider value={st}>
      <Shell route={route} retryNow={() => {}}>
        <h1>x</h1>
      </Shell>
    </AppCtx.Provider>,
  );
}

test('shell_renders_nav_name_and_no_inline_style_strings', () => {
  const h = html();
  expect(h).toMatch(/<a[^>]*aria-current="page"[^>]*>(?:(?!<\/a>).)*Now/);
  expect(h).toContain('role="img" aria-label="unit"');
  for (const l of ['Now', 'Library', 'Living Window', 'Hardware', 'System']) expect(h).toContain(`>${l}<`);
  expect(h).toContain('unit.local');
  expect(h).toContain('v1.4.0');
  expect(h).not.toMatch(/style="(?![^"]*--)/);
});

test('shell_current_follows_route', () => {
  const h = html({ kind: 'live' }, 'hardware');
  expect(h.match(/aria-current="page"/g)!.length).toBe(2);
  expect(h).toMatch(/aria-current="page"[^>]*>(?:(?!<\/a>).)*Hardware/);
});

test('banner_offline_and_unresponsive_and_busy', () => {
  const now = Date.now();
  const r = html({ kind: 'reconnecting', retryAt: now + 4000, since: now });
  expect(r).toContain('Connection to unit lost. Reconnecting in');
  expect(r).toContain('Retry now');
  expect(r).toContain('Reconnecting');
  const d = html({ kind: 'down', since: now - 130_000 });
  expect(d).toContain("unit isn't responding. It may be restarting or off the network.");
  expect(d).toContain('Offline');
  const b = html({ kind: 'busy' });
  expect(b).toContain('Too many open windows on unit (8). Close one, then retry.');
  expect(html()).not.toContain('class="banner');
});

test('banner_live_region_is_stable_not_countdown', () => {
  const now = Date.now();
  const h = html({ kind: 'reconnecting', retryAt: now + 4000, since: now });
  expect(h).toContain('<span class="vh" role="status">Connection to unit lost.</span>');
  expect(h).toMatch(/<p aria-hidden="true">Connection to unit lost\. Reconnecting in/);
  expect(h).not.toMatch(/role="status">[^<]*\d+ s/);
});
