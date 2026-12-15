import createClient, { type Middleware } from 'openapi-fetch';
import type { paths } from './schema.d.ts';
import { getToken, onUnauthorized } from './auth';

export const client = createClient<paths>({ baseUrl: '/api/v1' });

export const authMiddleware: Middleware = {
  onRequest({ request }) {
    const t = getToken();
    if (t) request.headers.set('Authorization', `Bearer ${t}`);
    return request;
  },
  onResponse({ response }) {
    if (response.status === 401) onUnauthorized();
    return response;
  },
};

client.use(authMiddleware);
