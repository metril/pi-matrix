import { expect, test } from 'vitest';
import { errorText } from '../src/lib/copy';
import { changeNetwork } from '../src/lib/network';
import { createStore } from '../src/lib/store';

type N = { primary: 'ethernet' | 'wifi'; ipv4?: string };
const old: N = { primary: 'ethernet' };

/** A store holding `old`, with a PUT that ends with `status`; `pushed` arrives while it runs. */
function run(status: number | 'network', fresh: N | 'network', pushed?: N, late?: N) {
  const st = createStore();
  st.apply({ type: 'full', data: { stats: {}, network: old } } as never);
  const net = () => st.get().full?.network as unknown as N;
  const seen: string[] = [];
  const toasts: string[] = [];
  const set = (p: Partial<N>) => {
    st.set({ full: { ...st.get().full!, network: { ...net(), ...p } as never } });
    seen.push(net().primary);
  };
  const done = changeNetwork({ primary: 'wifi' }, {
    current: net(),
    unit: 'unit',
    set,
    put: async () => {
      seen.push('put');
      if (pushed) st.apply({ type: 'network', data: pushed } as never);
      if (status === 'network') throw new Error('down');
      return status;
    },
    get: async () => {
      seen.push('get');
      if (late) st.apply({ type: 'network', data: late } as never);
      if (fresh === 'network') throw new Error('down');
      return fresh as never;
    },
    events: st.netSeq,
    toast: (t) => toasts.push(t),
  });
  return done.then(() => ({ n: net(), seen, toasts }));
}

test('the choice shows at once', async () => {
  const r = await run(204, 'network');
  expect(r.seen).toEqual(['wifi', 'put']);
  expect(r.toasts).toEqual([]);
});

test('after a failure the unit is asked once and its answer shown', async () => {
  for (const s of [500, 503, 'network'] as const) {
    const r = await run(s, { primary: 'wifi', ipv4: 'x' });
    expect(r.n).toEqual({ primary: 'wifi', ipv4: 'x' });
    expect(r.seen).toEqual(['wifi', 'put', 'get', 'wifi']);
    expect(r.toasts).toEqual([errorText('primary', s, 'unit')]);
  }
  expect(errorText('primary', 503, 'unit')).toContain('helper unavailable');
});

test('the old choice returns only when the unit cannot be asked and pushed nothing', async () => {
  expect((await run('network', 'network')).n).toEqual(old);
  // A lost reply: the change happened and was pushed while the PUT was waiting.
  const pushed: N = { primary: 'wifi', ipv4: 'y' };
  expect((await run('network', 'network', pushed)).n).toEqual(pushed);
  expect((await run('network', pushed, pushed)).n).toEqual(pushed);
});

test('an event that arrives while the unit is being asked beats its answer', async () => {
  const late: N = { primary: 'wifi', ipv4: 'new' };
  expect((await run(500, { primary: 'ethernet', ipv4: 'stale' }, undefined, late)).n).toEqual(late);
  expect((await run(500, 'network', undefined, late)).n).toEqual(late);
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
