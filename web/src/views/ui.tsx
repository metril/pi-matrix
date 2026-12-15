import type { ComponentChildren } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { fieldMsg, unmatchedMsg } from '../store';

/** A labelled control with the server's 422 message for `name` shown beside it. */
export function Row(p: { label: string; name: string; err: unknown; children: ComponentChildren }) {
  const m = fieldMsg(p.err, p.name);
  return (
    <label>
      {p.label}
      {p.children}
      {m && <span class="err" role="alert"> {m}</span>}
    </label>
  );
}

export const hex = (c: { r: number; g: number; b: number }): string =>
  '#' + [c.r, c.g, c.b].map((n) => n.toString(16).padStart(2, '0')).join('');

export const unhex = (s: string) => ({
  r: parseInt(s.slice(1, 3), 16),
  g: parseInt(s.slice(3, 5), 16),
  b: parseInt(s.slice(5, 7), 16),
});

/** Section footer for an error that no row claimed. */
export function Unmatched(p: { err: unknown; names: string[] }) {
  const m = unmatchedMsg(p.err, p.names);
  return m ? <p class="err" role="alert">{m}</p> : null;
}

/** Blob URL from an authenticated fetch; revoked on change/unmount. `key` re-runs `load`. */
export function useBlobUrl(load: (alive: () => boolean) => Promise<Blob | undefined>, key: unknown): string {
  const [src, setSrc] = useState('');
  useEffect(() => {
    let alive = true;
    let url = '';
    load(() => alive).then(
      (b) => {
        if (b && alive) setSrc((url = URL.createObjectURL(b)));
      },
      () => undefined,
    );
    return () => {
      alive = false;
      if (url) URL.revokeObjectURL(url);
    };
  }, [key]);
  return src;
}

export function Img(p: { src: string; alt: string; w?: number }) {
  return p.src
    ? <img src={p.src} alt={p.alt} style={`width:${p.w ?? 128}px;image-rendering:pixelated;background:#000`} />
    : <span class="thumb" style={`display:inline-block;width:${p.w ?? 128}px;height:${(p.w ?? 128) / 2}px;background:#222`} />;
}

/** Human message for a failed request: 409 referrers, 413/507/429, field errors. */
export function failMsg(r: { response: Response; error?: unknown }): string {
  const e = r.error as { referrers?: string[]; message?: string; error?: string; field?: string } | undefined;
  switch (r.response.status) {
    case 409: return `In use by: ${(e?.referrers ?? []).join(', ') || 'something else'}`;
    case 413: return 'Too large (limit 4 MiB).';
    case 429: return 'Queue full; try again shortly.';
    case 507: return 'Storage full; delete something first.';
    case 404: return 'Not found.';
    case 422: return e?.field ? `${e.field}: ${e.message}` : (e?.message ?? 'Invalid input.');
    default: return e?.message ?? e?.error ?? `Request failed (${r.response.status}).`;
  }
}
