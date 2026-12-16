import { Button } from '../../components/controls';
import { LedPreview } from '../../components/LedPreview';
import { EmptyState, Skeleton } from '../../components/misc';
import { IconList } from '../../icons';
import { pageSummary, type Page } from '../../lib/forms';
import { nameMaps, useLibrary } from '../../lib/library';
import { href } from '../../lib/router';
import { useApp } from '../../lib/store';

type P = { pages: Page[] | null; limit: number; error: boolean; onRetry: () => void; current?: string };
/** While the editor has unsaved edits, row/New links don't navigate; the bar is highlighted instead. */
export function guard(e: MouseEvent) {
  const bar = document.querySelector('.unsaved');
  if (!bar || !(e.target as Element).closest('a')) return;
  e.preventDefault();
  bar.classList.add('flash');
  setTimeout(() => bar.classList.remove('flash'), 1200);
}
const NEW = href({ name: 'library', tab: 'pages', id: 'new' });

export function PagesView({ pages, limit, error, onRetry, current }: P) {
  const full = !!pages && pages.length >= limit;
  const names = nameMaps().pages;
  const add = (cls: string) => <a class={`btn ${cls}`} href={NEW}>New page</a>;
  return (
    <div onClick={guard}>
      <div class="lhead">
        <h1 class="title">{pages ? `${pages.length} of ${limit} pages` : 'Pages'}</h1>
        {full ? <Button kind="primary" disabled>New page</Button> : add('pri')}
      </div>
      {full && <p class="help">Page limit reached ({limit}). Delete one to add another.</p>}
      {error && !pages && <p class="help">Couldn't load pages. <button type="button" class="btn ghost" onClick={onRetry}>Retry</button></p>}
      {!pages && !error && <Skeleton rows={4} />}
      {pages && pages.length === 0 && (
        <EmptyState icon={<IconList />} text="No pages yet. Pages are screens the panels rotate through: text, values, clocks, graphs." action={add('sec')} />
      )}
      {pages && pages.length > 0 && (
        <section class="group"><div class="gb">
          {pages.map((p) => (
            <div key={p.id} class={`row${p.id === current ? ' cur' : ''}`}>
              <div class="thumbw"><LedPreview src={{ mode: 'page', page: p }} size="thumb" names={names} label={p.name} /></div>
              <a class="lbl" href={href({ name: 'library', tab: 'pages', id: p.id })}>
                <span>{p.name}</span>
                <span class="sec">{pageSummary(p)}</span>
              </a>
            </div>
          ))}
        </div></section>
      )}
    </div>
  );
}

export function Pages({ current }: { current?: string }) {
  const lib = useLibrary(['pages']);
  const limit = useApp((s) => s.caps?.limits.pages ?? 32);
  return <PagesView pages={lib.pages} limit={limit} error={lib.error} onRetry={lib.reload} current={current} />;
}
