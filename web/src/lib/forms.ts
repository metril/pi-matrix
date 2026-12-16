import type { components } from '../schema.d.ts';

export type Page = components['schemas']['Page'];
export type Playlist = components['schemas']['Playlist'];
export type PageType = Page['type'];
export type FieldError = components['schemas']['FieldError'];

export const PAGE_TYPES: PageType[] = ['text', 'value', 'icon', 'image', 'progress', 'graph', 'clock'];
export const ID_RE = /^[a-z0-9_-]{1,32}$/;
export const MAX_POINTS = 128;
export const MAX_UPLOAD = 4 * 1024 * 1024;

const WHITE = { r: 255, g: 255, b: 255 };

/** A new page of `type` with valid defaults (id/name left for the caller). */
export function emptyPage(type: PageType): Page {
  const base = { id: 'new-page', name: 'New page', duration_s: 10 };
  switch (type) {
    case 'text': return { ...base, type, text: 'Hello', color: WHITE, icon: null };
    case 'value': return { ...base, type, label: 'Value', value: '0', unit: '', color: WHITE, icon: null };
    case 'icon': return { ...base, type, icon: '', color: WHITE, text: null };
    case 'image': return { ...base, type, media: '' };
    case 'progress': return { ...base, type, label: 'Progress', percent: 50, color: WHITE, bar: { r: 0, g: 200, b: 0 } };
    case 'graph': return { ...base, type, label: 'Graph', points: [], color: WHITE, min: null, max: null };
    case 'clock': return { ...base, type, h24: true, seconds: false, date: false, color: WHITE };
  }
}

/** Lower-case id from a display name, matching ID_RE (max 32); empty if nothing usable. */
export function slugify(name: string): string {
  return name
    .toLowerCase()
    .replace(/[^a-z0-9_-]+/g, '-')
    .replace(/-{2,}/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 32)
    .replace(/-+$/, '');
}

/** Comma/space/newline separated numbers, or the error to show. */
export function parsePoints(text: string): number[] | FieldError {
  const parts = text.split(/[\s,;]+/).filter(Boolean);
  if (parts.length > MAX_POINTS) return { field: 'points', message: `at most ${MAX_POINTS} points` };
  const out: number[] = [];
  for (const p of parts) {
    const n = Number(p);
    if (!Number.isFinite(n)) return { field: 'points', message: `"${p}" is not a number` };
    out.push(n);
  }
  return out;
}

export const isFieldError = (v: unknown): v is FieldError =>
  typeof v === 'object' && v !== null && 'field' in v && 'message' in v;

const ctl = (s: string, nl = false) => [...s].some((c) => /[\u0000-\u001f\u007f-\u009f]/.test(c) && !(nl && c === '\n'));

function len(field: string, s: string, max: number, nl = false): FieldError | null {
  if ([...s].length > max) return { field, message: `at most ${max} characters` };
  if (ctl(s, nl)) return { field, message: 'control characters not allowed' };
  return null;
}

/** Client copy of the server's page limits (the server stays authoritative). */
export function validatePage(p: Page): FieldError | null {
  if (!ID_RE.test(p.id)) return { field: 'id', message: 'must match [a-z0-9_-]{1,32}' };
  const n = len('name', p.name, 64);
  if (n) return n;
  const d = p.duration_s ?? 10;
  if (!Number.isInteger(d) || d < 1 || d > 3600) return { field: 'duration_s', message: 'must be 1-3600' };
  switch (p.type) {
    case 'text': return len('text', p.text, 200, true);
    case 'value': return len('label', p.label, 32) ?? len('value', p.value, 16) ?? len('unit', p.unit, 8);
    case 'icon':
      if (!p.icon || [...p.icon].length > 32) return { field: 'icon', message: '1-32 characters' };
      return p.text ? len('text', p.text, 64, true) : null;
    case 'image': return p.media ? null : { field: 'media', message: 'choose media' };
    case 'progress':
      if (!Number.isFinite(p.percent) || p.percent < 0 || p.percent > 100) return { field: 'percent', message: 'must be 0-100' };
      return len('label', p.label, 32);
    case 'graph': {
      if (p.points.length > MAX_POINTS) return { field: 'points', message: `at most ${MAX_POINTS} points` };
      if (p.points.some((x) => !Number.isFinite(x))) return { field: 'points', message: 'must be finite' };
      if (p.min != null && p.max != null && p.min >= p.max) return { field: 'max', message: 'must be greater than min' };
      return len('label', p.label, 32);
    }
    case 'clock': return null;
  }
}

/** Client-side upload size check; message or null. */
export function uploadError(size: number): string | null {
  return size > MAX_UPLOAD ? 'File is larger than 4 MiB.' : null;
}

/** Error if a NEW item's id is already taken (PUT is an upsert and would overwrite). */
export function newIdError(id: string, existing: string[]): FieldError | null {
  return existing.includes(id) ? { field: 'id', message: 'already used; choose another id' } : null;
}

/** For graph pages, re-parse the points text so stale points are never saved. */
export function withPoints(p: Page, text: string): Page | FieldError {
  if (p.type !== 'graph') return p;
  const v = parsePoints(text);
  return isFieldError(v) ? v : { ...p, points: v };
}

/** Runs async tasks with at most `n` in flight. */
export function limiter(n: number): <T>(f: () => Promise<T>) => Promise<T> {
  let active = 0;
  const q: (() => void)[] = [];
  const next = () => {
    if (active < n && q.length) {
      active++;
      q.shift()!();
    }
  };
  return <T,>(f: () => Promise<T>) =>
    new Promise<T>((res, rej) => {
      q.push(() => f().then(res, rej).finally(() => { active--; next(); }));
      next();
    });
}

export const DURATION = { min: 1, max: 600, def: 10 };
export const NAME_MAX = 64;

/** Slug of `name` not already in `existing`: `-2`, `-3`... on clash (kept within 32 chars). */
export function uniqueId(name: string, existing: string[]): string {
  const base = slugify(name) || 'page';
  let id = base;
  for (let n = 2; existing.includes(id); n++) {
    const suf = `-${n}`;
    id = base.slice(0, 32 - suf.length).replace(/-+$/, '') + suf;
  }
  return id;
}

/** "Value, 10 s": type and how long it shows. */
export function pageSummary(p: Page): string {
  return `${p.type.charAt(0).toUpperCase()}${p.type.slice(1)}, ${p.duration_s ?? DURATION.def} s`;
}

/** Shared cap on preview/thumbnail/media requests so a Pi is never flooded. */
export const netLimit = limiter(4);

const norm = (v: unknown): unknown =>
  Array.isArray(v) ? v.map(norm)
    : v && typeof v === 'object'
      ? Object.fromEntries(Object.entries(v).filter(([, x]) => x != null).sort(([a], [b]) => (a < b ? -1 : 1)).map(([k, x]) => [k, norm(x)]))
      : v;
/** Equal ignoring null/undefined fields and key order. */
export const sameJson = (a: unknown, b: unknown): boolean => JSON.stringify(norm(a)) === JSON.stringify(norm(b));
export const samePage = (a: Page, b: Page): boolean => sameJson(a, b);

/** "4 pages, 55 s": override ?? the page's own duration; items whose page is missing are excluded. */
export function playlistSummary(pl: Playlist, pages: Record<string, Page>): string {
  const ok = pl.items.filter((i) => pages[i.page]);
  const total = ok.reduce((a, i) => a + (i.duration_s ?? pages[i.page].duration_s ?? DURATION.def), 0);
  return `${ok.length} ${ok.length === 1 ? 'page' : 'pages'}, ${total} s`;
}

/** Copy of `xs` with item `i` swapped one place up (-1) or down (1); unchanged at the ends. */
export function moveItem<T>(xs: T[], i: number, d: -1 | 1): T[] {
  const j = i + d;
  if (i < 0 || i >= xs.length || j < 0 || j >= xs.length) return xs;
  const out = xs.slice();
  [out[i], out[j]] = [out[j], out[i]];
  return out;
}
