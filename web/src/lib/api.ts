import createClient, { type Middleware } from 'openapi-fetch';
import type { paths } from '../schema.d.ts';
import { getToken, onUnauthorized } from './auth';
import { setSkew, skewFromDate } from './pause';

export const client = createClient<paths>({ baseUrl: '/api/v1' });

/** Unauthenticated endpoints: a 401 there is not a token failure. */
const OPEN = /\/(setup|pair|pair\/start)$/;

export const authMiddleware: Middleware = {
  onRequest({ request }) {
    const t = getToken();
    if (t) request.headers.set('Authorization', `Bearer ${t}`);
    return request;
  },
  onResponse({ request, response }) {
    const sk = skewFromDate(response.headers.get('date'), Date.now());
    if (sk !== null) setSkew(sk);
    if (response.status === 401 && !OPEN.test(new URL(request.url).pathname)) onUnauthorized();
    return response;
  },
};

client.use(authMiddleware);
