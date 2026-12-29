import { expect, test } from 'vitest';
import { errorText } from '../src/lib/copy';
import { changeNetwork } from '../src/lib/network';
import { createStore } from '../src/lib/store';

type N = { primary: 'ethernet' | 'wifi' };
const old: N = { primary: 'ethernet' };

function run(status: number | 'network') {
  let n = old;
  const seen: string[] = [];
  const toasts: string[] = [];
  const done = changeNetwork({ primary: 'wifi' }, {
    current: n,
    unit: 'unit',
    set: (p) => { n = { ...n, ...p }; seen.push(n.primary); },
    put: async () => { seen.push('put'); if (status === 'network') throw new Error('down'); return status; },
    toast: (t) => toasts.push(t),
  });
  return done.then(() => ({ n, seen, toasts }));
}

test('the choice shows at once', async () => {
  const r = await run(204);
  expect(r.seen).toEqual(['wifi', 'put']);
  expect(r.toasts).toEqual([]);
});

test('a failure says so and goes back to the old choice', async () => {
  for (const s of [500, 503, 'network'] as const) {
    const r = await run(s);
    expect(r.n).toEqual(old);
    expect(r.seen).toEqual(['wifi', 'put', 'ethernet']);
    expect(r.toasts).toEqual([errorText('primary', s, 'unit')]);
  }
  expect(errorText('primary', 503, 'unit')).toContain('helper unavailable');
});

test('network and time arrive as events, and full catches up', () => {
  const st = createStore();
  st.apply({ type: 'full', data: { stats: {}, network: null, time: {} } } as never);
  st.apply({ type: 'network', data: { primary: 'wifi' } } as never);
  expect(st.get().full?.network?.primary).toBe('wifi');
  st.apply({ type: 'time', data: { ptp: { state: 'ptp' } } } as never);
  expect(st.get().full?.time.ptp?.state).toBe('ptp');
  st.apply({ type: 'full', data: { stats: {}, network: { primary: 'ethernet' }, time: {} } } as never);
  expect(st.get().full?.network?.primary).toBe('ethernet');
});
