import type { ComponentChildren } from 'preact';

/** A Group that can be collapsed. Content stays in the DOM when closed. */
export function Fold({ title, open, children }: { title: string; open?: boolean; children?: ComponentChildren }) {
  return (
    <section class="group fold">
      <details open={open}>
        <summary class="gh">{title}</summary>
        <div class="gb">{children}</div>
      </details>
    </section>
  );
}
