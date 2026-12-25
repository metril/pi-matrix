import { useId, useState } from 'preact/hooks';
import { IconCheck, IconChevr, IconPlay } from '../icons';
import type { Worlds } from '../lib/lw';
import { groupWorlds, pick, setMany, thumbOf, type Group, type World } from '../lib/worlds';

type P = {
  worlds: Worlds;
  selected: string[];
  multi: boolean;
  label: string;
  onChange: (ids: string[]) => void;
  onPreview: (w: World) => void;
  /** Worlds marked as defaults; none are marked when every world is one. */
  defaults?: string[];
};

export function Thumb({ worlds, world }: { worlds: Worlds; world: World }) {
  const t = thumbOf(worlds, world);
  // set through the DOM: the CSP allows no style attribute
  return <span class="wthumb" aria-hidden="true" ref={(el) => { el?.style.setProperty('background-image', `url("${t.url}")`); el?.style.setProperty('background-position', `0 ${t.y}%`); }} />;
}

export function WorldGroup({ group, open, searching, onToggle, ...p }: P & { group: Group; open: boolean; searching: boolean; onToggle: () => void }) {
  const id = useId();
  const n = group.all.filter((w) => p.selected.includes(w.id)).length;
  const ids = group.shown.map((w) => w.id);
  const what = searching ? 'shown' : 'all';
  return (
    <div class="wgrp">
      <h4>
        <button type="button" class="wg-h" aria-expanded={open} aria-controls={id} onClick={onToggle}>
          <IconChevr size={18} />
          <span class="nm">{group.name}</span>
          <span class="cnt num">{n} of {group.all.length}<span class="vh"> selected</span></span>
        </button>
      </h4>
      <div id={id} hidden={!open}>
        {open && (
          <>
            {p.multi && (
              <div class="wp-head">
                <button type="button" class="btn ghost" aria-label={`Select ${what} in ${group.name}`} onClick={() => p.onChange(setMany(p.selected, ids, true))}>Select {what}</button>
                <button type="button" class="btn ghost" aria-label={`Clear ${what} in ${group.name}`} onClick={() => p.onChange(setMany(p.selected, ids, false))}>None</button>
              </div>
            )}
            <ul class="wpool">
              {group.shown.map((w) => (
                <li key={w.id}>
                  <label class="wc">
                    <input type={p.multi ? 'checkbox' : 'radio'} name={p.multi ? undefined : p.label} checked={p.selected.includes(w.id)} onChange={(e) => p.onChange(pick(p.selected, w.id, e.currentTarget.checked, p.multi))} />
                    <span class="card">
                      <span class="ck"><IconCheck size={12} /></span>
                      <Thumb worlds={p.worlds} world={w} />
                      <span class="tx">
                        <span class="nm">{w.name}{p.defaults && p.defaults.length !== p.worlds.length && p.defaults.includes(w.id) && <span class="chip">default</span>}</span>
                        <span class="how">{w.how}</span>
                      </span>
                    </span>
                  </label>
                  <button type="button" class="iconbtn" aria-label={`Preview ${w.name} on the panel`} title="Preview on the panel" onClick={() => p.onPreview(w)}><IconPlay size={18} /></button>
                </li>
              ))}
            </ul>
          </>
        )}
      </div>
    </div>
  );
}

/** Worlds by style, searchable; one choice (radios) or many (checkboxes). */
export function WorldPicker(p: P) {
  const [query, setQuery] = useState('');
  const [open, setOpen] = useState<string[]>([]);
  const searching = !!query.trim();
  const groups = groupWorlds(p.worlds, query);
  const ids = groups.flatMap((g) => g.shown.map((w) => w.id));
  const what = searching ? 'shown' : 'all';
  const current = p.worlds.find((w) => w.id === p.selected[0]);
  return (
    <fieldset class="wpick">
      <legend class="vh">{p.label}</legend>
      <input type="search" class="inp" aria-label="Search worlds" placeholder="Search worlds" value={query} onInput={(e) => setQuery(e.currentTarget.value)} />
      <div class="wp-head">
        {p.multi ? (
          <>
            <span class="cnt"><b class="num">{p.selected.length}</b> of {p.worlds.length} selected</span>
            <button type="button" class="btn ghost" onClick={() => p.onChange(setMany(p.selected, ids, true))}>Select {what}</button>
            <button type="button" class="btn ghost" onClick={() => p.onChange(setMany(p.selected, ids, false))}>None</button>
          </>
        ) : <span class="cnt">Selected: <b>{current?.name ?? 'none'}</b></span>}
      </div>
      <p class="vh" role="status">{searching ? `${ids.length} worlds match` : ''}</p>
      {!groups.length && searching && <p class="help">No worlds match.</p>}
      {groups.map((g) => (
        <WorldGroup {...p} key={g.style} group={g} searching={searching} open={searching || open.includes(g.style)} onToggle={() => setOpen(open.includes(g.style) ? open.filter((x) => x !== g.style) : [...open, g.style])} />
      ))}
    </fieldset>
  );
}
