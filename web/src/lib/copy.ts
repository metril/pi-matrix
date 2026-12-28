export type Ctx = 'pair-start' | 'pair' | 'setup' | 'delete' | 'page' | 'notify' | 'update' | 'media' | 'restore' | 'ssh' | 'ssh-load' | 'primary' | 'generic';
type Extra = { referrers?: string[] };

export function referrerText(refs: string[], names: Record<string, string>): string[] {
  return refs.map((r) => (r === 'panel' ? 'the panels' : r.startsWith('playlist:') ? `playlist ${names[r.slice(9)] ?? r.slice(9)}` : r));
}

export const rollbackText = (unit: string, v: string, old: string) =>
  `${v} didn't start properly, so ${unit} went back to ${old}. It won't retry this version automatically.`;

const list = (a: string[]) => (a.length > 1 ? `${a.slice(0, -1).join(', ')} and ${a[a.length - 1]}` : (a[0] ?? 'something else'));

export function errorText(ctx: Ctx, status: number | 'network', unit: string, extra: Extra = {}): string {
  if (status === 'network') return `Can't reach ${unit}. Check that you're on the same network.`;
  const k = `${ctx}:${status}`;
  switch (k) {
    case 'pair-start:409': return 'A code is already on the panels. Enter it below.';
    case 'pair:422': return 'Enter the 6 digits from the panels.';
    case 'page:507': return `${unit}'s storage is full. Delete media or pages first.`;
    case 'media:413': return 'Too large';
    case 'media:422': return `Not an image ${unit} can show (use PNG, GIF or JPEG)`;
    case 'media:507': return 'Storage full. Delete something first.';
    case 'restore:413': return 'That file is too large to restore.';
    case 'restore:422': return "That file isn't a pi-matrix backup. Nothing was changed.";
    case 'restore:429': return 'A backup or restore is already running.';
    case 'restore:507': return `The backup doesn't fit ${unit}'s storage limits.`;
    case 'primary:503':
    case 'ssh:503': return `${unit} can't do this right now (helper unavailable). Try again in a minute.`;
    case 'ssh-load:503':
    case 'ssh-load:500': return `Couldn't read the SSH status from ${unit}. Reload the page to try again.`;
    case 'update:503': return "Updates aren't available on this system (development image).";
    case 'pair-start:429': return 'Too many attempts. Try again in a minute.';
    case 'pair:403': return "That code doesn't match, or it expired. Check the panels and try again.";
    case 'pair:429': return 'Too many wrong codes. The code on the panels was cancelled. Wait a while, then show a new code.';
    case 'setup:401': return `${unit} isn't in setup mode. Pair this browser to change settings.`;
    case 'setup:403': return "That code doesn't match the panels. After 5 wrong codes the panels show a new one.";
    case 'setup:429': return 'Too many wrong codes in the last hour. Wait, then try again.';
    case 'delete:409': return `Used by ${list(extra.referrers ?? [])}. Remove it there first.`;
    case 'notify:429': return `${unit} already has 16 messages waiting. Clear some, then send.`;
    case 'update:409': return 'An update is already installing or waiting to be confirmed.';
  }
  switch (status) {
    case 401: return `${unit} no longer accepts this browser. Pair again.`;
    case 422: return 'Check the highlighted fields.';
    case 503: return `Too many open windows on ${unit} (8). Close one, then retry.`;
    case 507: return `${unit}'s storage is full. Delete some media first.`;
    default: return `${unit} couldn't save that. Try again; if it keeps failing, restart ${unit}.`;
  }
}
