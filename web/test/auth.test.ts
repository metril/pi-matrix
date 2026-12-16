import { beforeEach, expect, test, vi } from 'vitest';
import { authMiddleware } from '../src/lib/api';
import { getToken, getView, onUnauthorized, setToken, subscribe } from '../src/lib/auth';

beforeEach(() => setToken(null));

test('unauthorized_clears_token_once', () => {
  setToken('abc');
  expect(getView()).toBe('app');
  const seen = vi.fn();
  subscribe(seen);
  onUnauthorized();
  onUnauthorized();
  onUnauthorized();
  expect(getToken()).toBeNull();
  expect(getView()).toBe('pair');
  expect(seen).toHaveBeenCalledTimes(1);
});

test('repeated_401_responses_do_not_loop', () => {
  setToken('abc');
  const seen = vi.fn();
  subscribe(seen);
  const r = new Response('', { status: 401 });
  for (let i = 0; i < 5; i++)
    authMiddleware.onResponse!({ request: new Request('http://x/api/v1/state'), response: r } as never);
  expect(seen).toHaveBeenCalledTimes(1);
  expect(getView()).toBe('pair');
});

test('new_token_after_pairing_is_cleared_again_by_next_401', () => {
  setToken('abc');
  onUnauthorized();
  setToken('def');
  expect(getView()).toBe('app');
  onUnauthorized();
  expect(getToken()).toBeNull();
});

test('bearer_added_when_token_present', () => {
  setToken('abc');
  const request = new Request('http://x/api/v1/state');
  authMiddleware.onRequest!({ request } as never);
  expect(request.headers.get('Authorization')).toBe('Bearer abc');
});

test('401_on_open_endpoints_keeps_token', () => {
  setToken('abc');
  for (const p of ['setup', 'pair', 'pair/start'])
    authMiddleware.onResponse!({
      request: new Request(`http://x/api/v1/${p}`),
      response: new Response('', { status: 401 }),
    } as never);
  expect(getView()).toBe('app');
});
