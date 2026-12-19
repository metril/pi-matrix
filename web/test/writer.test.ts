import { expect, test, vi, beforeEach } from 'vitest';

vi.mock('../src/lib/api', () => ({ client: { GET: vi.fn() } }));
import { client } from '../src/lib/api';
import { fetchPage, load, resetLibrary, nameMaps } from '../src/lib/library';
import { createWriter } from '../src/lib/panel';

beforeEach(() => resetLibrary());

test('library reloads when rev moves during a fetch', async () => {
  const gets: (() => void)[] = [];
  let n = 0;
  (client.GET as never as ReturnType<typeof vi.fn>).mockImplementation(() => new Promise((res) => {
    const id = `p${++n}`;
    gets.push(() => res({ data: [{ id, name: id }] }));
  }));
  const a = load('pages', 1);
  void load('pages', 2);
  gets[0]();
  await vi.waitFor(() => expect(gets.length).toBe(2));
  gets[1]();
  await a;
  expect(nameMaps().pages).toEqual({ p2: 'p2' });
  await load('pages', 2);
  expect(n).toBe(2);
});

test('writer merges a patch made while one is in flight', async () => {
  const bodies: { brightness: number; on: boolean }[] = [];
  const rel: (() => void)[] = [];
  let store = { brightness: 10, on: true };
  const w = createWriter(
    () => store,
    (b) => new Promise((res) => { bodies.push(b); rel.push(() => res({ data: b, status: 200 })); }),
    (d) => { store = d; },
    () => {},
  );
  const p1 = w.write({ brightness: 50 });
  const p2 = w.write({ on: false });
  rel[0]();
  await vi.waitFor(() => expect(bodies.length).toBe(2));
  expect(bodies[1]).toEqual({ brightness: 50, on: false });
  rel[1]();
  expect(await Promise.all([p1, p2])).toEqual([true, true]);
  expect(store).toEqual({ brightness: 50, on: false });
});

test('writer failure reports and clears overlay', async () => {
  const fails: unknown[] = [];
  const bodies: unknown[] = [];
  const w = createWriter(() => ({ a: 1, b: 2 }), async (b) => { bodies.push(b); return { status: 500 }; }, () => {}, (s) => fails.push(s));
  expect(await w.write({ a: 5 })).toBe(false);
  expect(fails).toEqual([500]);
  await w.write({ b: 9 });
  expect(bodies[1]).toEqual({ a: 1, b: 9 });
});

test('writer resolves every write when patched back to the in-flight value', async () => {
  const bodies: { on: boolean }[] = [];
  const rel: (() => void)[] = [];
  let store = { on: false };
  const w = createWriter(() => store, (b) => new Promise((res) => { bodies.push(b); rel.push(() => res({ data: b, status: 200 })); }), (d) => { store = d; }, () => {});
  const ps = [w.write({ on: true }), w.write({ on: false }), w.write({ on: true })];
  rel[0]();
  expect(await Promise.all(ps)).toEqual([true, true, true]);
  expect(bodies.length).toBe(1);
});

test('re-patching a key with a new value while in flight is sent', async () => {
  const bodies: { on: boolean }[] = [];
  const rel: (() => void)[] = [];
  let store = { on: false };
  const w = createWriter(() => store, (b) => new Promise((res) => { bodies.push(b); rel.push(() => res({ data: b, status: 200 })); }), (d) => { store = d; }, () => {});
  const p1 = w.write({ on: true });
  const p2 = w.write({ on: false });
  rel[0]();
  await vi.waitFor(() => expect(bodies.length).toBe(2));
  expect(bodies[1]).toEqual({ on: false });
  rel[1]();
  expect(await Promise.all([p1, p2])).toEqual([true, true]);
});

test('fetchPage reads one page fresh and tolerates failure', async () => {
  const get = client.GET as never as ReturnType<typeof vi.fn>;
  get.mockResolvedValueOnce({ data: { id: 'v', value: '42' } });
  expect(await fetchPage('v')).toEqual({ id: 'v', value: '42' });
  expect(get).toHaveBeenLastCalledWith('/pages/{id}', { params: { path: { id: 'v' } } });
  get.mockRejectedValueOnce(new Error('offline'));
  expect(await fetchPage('v')).toBeUndefined();
  get.mockResolvedValueOnce({ error: {}, response: { status: 404 } });
  expect(await fetchPage('zz')).toBeUndefined();
});
