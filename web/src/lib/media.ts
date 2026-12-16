import { client } from './api';
import { getToken } from './auth';
import { netLimit } from './forms';

/** File name without its last extension, at most 64 characters. */
export const uploadName = (file: string): string => [...file.replace(/\.[^.]*$/, '')].slice(0, 64).join('');

const mb = (n: number) => `${(n / 1048576).toFixed(1).replace(/\.0$/, '')} MB`;

/** Message if `f` is over `limit` bytes, else null. */
export function preflight(f: { name: string; size: number }, limit: number): string | null {
  return f.size > limit ? `${f.name} is ${mb(f.size)}; the limit is ${mb(limit)}.` : null;
}

export function uploadErrorText(status: number, host?: string | null): string {
  if (status === 413) return 'Too large';
  if (status === 422) return `Not an image ${host || 'this unit'} can show (use PNG, GIF or JPEG)`;
  if (status === 507) return 'Storage full. Delete something first.';
  return "Couldn't upload that. Try again.";
}

/** Runs async tasks with at most `max` in flight. */
export function createBlobQueue(max = 6): <T>(f: () => Promise<T>) => Promise<T> {
  let active = 0;
  const q: (() => void)[] = [];
  const next = () => {
    while (active < max && q.length) q.shift()!();
  };
  return <T,>(f: () => Promise<T>) =>
    new Promise<T>((res, rej) => {
      q.push(() => {
        active++;
        f().then(res, rej).finally(() => { active--; next(); });
      });
      next();
    });
}

/** Media blobs by id, shared by the picker and the library grid. */
export const blobs = new Map<string, Blob>();

/** Authenticated blob fetch through the shared network limit; null on failure. */
export async function fetchBlob(id: string): Promise<Blob | null> {
  const hit = blobs.get(id);
  if (hit) return hit;
  try {
    const r = await netLimit(() => client.GET('/media/{id}', { params: { path: { id } }, parseAs: 'blob' }));
    if (r.data) blobs.set(id, r.data as Blob);
    return (r.data as Blob | undefined) ?? null;
  } catch {
    return null;
  }
}

/** POST /media with progress; resolves with status and parsed body. */
export function uploadFile(f: File, onProgress: (p: number) => void): Promise<{ status: number; body: unknown }> {
  return new Promise((res) => {
    const x = new XMLHttpRequest();
    x.open('POST', `/api/v1/media?name=${encodeURIComponent(uploadName(f.name))}`);
    const t = getToken();
    if (t) x.setRequestHeader('Authorization', `Bearer ${t}`);
    x.setRequestHeader('Content-Type', 'application/octet-stream');
    x.upload.onprogress = (e) => e.lengthComputable && onProgress(e.loaded / e.total);
    x.onload = () => { let body: unknown = null; try { body = JSON.parse(x.responseText); } catch { /* no body */ } res({ status: x.status, body }); };
    x.onerror = () => res({ status: 0, body: null });
    x.send(f);
  });
}
