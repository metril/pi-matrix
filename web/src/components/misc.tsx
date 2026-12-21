import type { ComponentChildren } from 'preact';
import { IconBell, IconLayers, IconList, IconLock, IconPlay, IconSun, IconWarning } from '../icons';
import { TS } from '../lib/format';
import type { components } from '../schema.d.ts';

export function Skeleton({ rows }: { rows: number }) {
  return (
    <div class="skel" aria-hidden="true">
      {Array.from({ length: rows }, (_, i) => <i key={i} />)}
    </div>
  );
}

export function EmptyState({ icon, text, action }: { icon: ComponentChildren; text: string; action?: ComponentChildren }) {
  return (
    <div class="empty">
      {icon}
      <p>{text}</p>
      {action}
    </div>
  );
}

type Level = 'warn' | 'danger';
type TileP = { icon?: ComponentChildren; label: string; value: string | number | null; unit?: string; level?: Level; reason?: string; note?: string; spark?: number[] };

function Spark({ data }: { data: number[] }) {
  const lo = Math.min(...data), hi = Math.max(...data), span = hi - lo || 1;
  const pts = data.map((v, i) => `${(i / Math.max(1, data.length - 1)) * 100},${30 - ((v - lo) / span) * 28 - 1}`).join(' ');
  return (
    <svg class="spark" viewBox="0 0 100 30" preserveAspectRatio="none" aria-hidden="true">
      <polyline points={pts} fill="none" stroke="var(--accent)" stroke-width="1.5" vector-effect="non-scaling-stroke" />
    </svg>
  );
}

export function StatTile({ icon, label, value, unit, level, reason, note, spark }: TileP) {
  return (
    <div class={`tile${level ? ` ${level}` : ''}`}>
      <span class="tl">{icon}{label}</span>
      {value === null
        ? <span class="tv">Not available</span>
        : <span class="tv">{value}{unit && <span class="tu">{` ${unit}`}</span>}</span>}
      {level && reason && <span class="th"><IconWarning size={14} /> {reason}</span>}
      {note && !(level && reason) && <span class="th">{note}</span>}
      {spark && spark.length > 1 && <Spark data={spark} />}
    </div>
  );
}

export function QuotaBar({ used, total, label }: { used: number; total: number; label: string }) {
  const pct = total > 0 ? (used / total) * 100 : 0;
  const lvl = pct > 95 ? ' danger' : pct > 85 ? ' warn' : '';
  return (
    <div class="quota">
      <div class={`meter${lvl}`} role="progressbar" aria-label={label} aria-valuemin={0} aria-valuemax={total} aria-valuenow={used}>
        <i ref={(el) => el?.style.setProperty('--w', `${Math.min(100, pct)}%`)} />
      </div>
      <span>{label}</span>
    </div>
  );
}

type Source = components['schemas']['Source'];
const SRC: Record<Source, [string, (p: { size?: number }) => preact.JSX.Element]> = {
  notification: ['Message', IconBell],
  page: ['Page', IconList],
  playlist: ['Playlist', IconLayers],
  override: ['Override', IconPlay],
  content: ['Fixed content', IconLock],
};
/** `lw`: the playlist is a Living Window mode. */
export function SourceChip({ source, lw }: { source: Source; lw?: boolean }) {
  const [text, Ic] = lw && source === 'playlist' ? (['Living Window', IconSun] as const) : SRC[source];
  return <span class="chip acc"><Ic size={14} />{text}</span>;
}
