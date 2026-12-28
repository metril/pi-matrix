import { expect, test } from 'vitest';
import { errorText } from '../src/lib/copy';
import { changeNetwork, createLoader } from '../src/lib/network';

type N = { primary: 'ethernet' | 'wifi'; internet_check: boolean };
const old: N = { primary: 'ethernet', internet_check: false };

function run(status: number | 'network', reload: N | null) {
  let n = old;
  const seen: string[] = [];
  const toasts: string[] = [];
  const done = changeNetwork({ primary: 'wifi', internet_check: false }, {
    current: n,
    unit: 'unit',
    set: (p) => { n = { ...n, ...p }; seen.push(n.primary); },
    put: async () => { seen.push('put'); if (status === 'network') throw new Error('down'); return status; },
    reload: async () => { if (reload) n = reload; seen.push('reload'); },
    toast: (t) => toasts.push(t),
  });
  return done.then(() => ({ n, seen, toasts }));
}

test('the choice shows at once and is then re-read', async () => {
  const r = await run(204, { primary: 'wifi', internet_check: false });
  expect(r.seen).toEqual(['wifi', 'put', 'reload']);
  expect(r.toasts).toEqual([]);
});

test('a failure says so and goes back to the old choice, even if the re-read fails', async () => {
  for (const s of [500, 503, 'network'] as const) {
    const r = await run(s, null);
    expect(r.n).toEqual(old);
    expect(r.seen).toEqual(['wifi', 'put', 'ethernet', 'reload']);
    expect(r.toasts).toEqual([errorText('primary', s, 'unit')]);
  }
  expect(errorText('primary', 503, 'unit')).toContain('helper unavailable');
});

test('the poll skips a hidden page and a load in flight; only the newest answer counts', async () => {
  const pending: ((v: number) => void)[] = [];
  const got: number[] = [];
  let hidden = true;
  const l = createLoader(() => new Promise<number>((r) => pending.push(r)), (v) => got.push(v), () => hidden);
  void l.poll();
  expect(pending.length).toBe(0);
  hidden = false;
  const a = l.poll();
  void l.poll();
  expect(pending.length).toBe(1);
  const b = l.load();
  expect(pending.length).toBe(2);
  pending[1]!(2);
  pending[0]!(1);
  await Promise.all([a, b]);
  expect(got).toEqual([2]);
  void l.poll();
  expect(pending.length).toBe(3);
});
