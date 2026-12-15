import type { ComponentChildren } from 'preact';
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
