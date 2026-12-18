import type { ComponentChildren } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { DotName } from './DotName';
import { IconBell, IconGear, IconSun, IconLayers, IconLock, IconMatrix, IconPulse, IconWifioff } from '../icons';
import { href, openNotify, type Route } from '../lib/router';
import { appStore, useApp, useOffline, useUnitName } from '../lib/store';
import { cap1 } from '../lib/system';
import { TS } from '../lib/format';
import type { ConnStatus } from '../lib/ws';

const NAV = [
  ['now', 'Now', IconMatrix, { name: 'now' }],
  ['library', 'Library', IconLayers, { name: 'library', tab: 'pages' }],
  ['living', 'Living Window', IconSun, { name: 'living' }],
  ['hardware', 'Hardware', IconPulse, { name: 'hardware' }],
  ['system', 'System', IconGear, { name: 'system' }],
] as const;

const UNRESPONSIVE_MS = 120_000;

function useNow(active: boolean): number {
  const [n, setN] = useState(Date.now());
  useEffect(() => {
    if (!active) return;
    const t = setInterval(() => setN(Date.now()), 1000);
    return () => clearInterval(t);
  }, [active]);
  return active ? Math.max(n, Date.now()) : n;
}

const cls = (k: ConnStatus['kind']) => (k === 'live' ? '' : k === 'down' || k === 'busy' ? ' danger' : ' warn');

export function ConnectionDot({ status }: { status: ConnStatus }) {
  const txt = status.kind === 'live' ? 'Live' : status.kind === 'down' || status.kind === 'busy' ? 'Offline' : 'Reconnecting';
  return (
    <span class="conn">
      <span class={`cdot${cls(status.kind)}`} aria-hidden="true" />
      <span class="vh">{txt}</span>
    </span>
  );
}

const secs = (at: number, now: number) => Math.max(0, Math.ceil((at - now) / 1000));
const hhmm = (t: number) => new Date(t).toTimeString().slice(0, 5);

function connLine(c: ConnStatus, now: number): string {
  switch (c.kind) {
    case 'live': return 'Live';
    case 'connecting': return 'Connecting';
    case 'reconnecting': return `Reconnecting in ${secs(c.retryAt, now)}${TS}s`;
    case 'down': return `Offline since ${hhmm(c.since)}`;
    case 'busy': return 'Offline';
  }
}

function Banner({ route, retryNow }: { route: Route; retryNow?: () => void }) {
  const conn = useApp((s) => s.conn);
  const unauth = useApp((s) => s.unauth);
  const name = useUnitName();
  const now = useNow(conn.kind === 'reconnecting' || conn.kind === 'down');
  if (route.name === 'pair') {
    return unauth ? (
      <div class="banner danger" role="status">
        <IconLock />
        <p>{name} no longer accepts this browser. Pair again.</p>
      </div>
    ) : null;
  }
  if (route.name === 'setup' || conn.kind === 'live' || conn.kind === 'connecting') return null;
  const busy = conn.kind === 'busy';
  const long = conn.kind === 'down' && now - conn.since > UNRESPONSIVE_MS;
  const text = busy
    ? `Too many open windows on ${name} (8). Close one, then retry.`
    : long
      ? `${name} isn't responding. It may be restarting or off the network.`
      : `Connection to ${name} lost. Reconnecting in ${secs(conn.kind === 'down' ? (conn.retryAt ?? now) : conn.retryAt, now)}${TS}s.`;
  return (
    <div class={`banner${busy || long ? ' danger' : ''}`}>
      <IconWifioff />
      <span class="vh" role="status">{busy ? text : long ? text : `Connection to ${name} lost.`}</span>
      <p aria-hidden="true">{text}</p>
      <button type="button" class="btn ghost" onClick={retryNow}>{busy ? 'Retry' : 'Retry now'}</button>
    </div>
  );
}

function ToastHost() {
  const toast = useApp((s) => s.toast);
  useEffect(() => {
    if (!toast) return;
    const t = setTimeout(() => appStore.set({ toast: null }), 4000);
    return () => clearTimeout(t);
  }, [toast]);
  return (
    <div class="toastw" role="status">
      {toast && <div class="toast" key={toast}>{toast}</div>}
    </div>
  );
}

const go = openNotify;

export function Shell({ route, children, retryNow }: { route: Route; children: ComponentChildren; retryNow?: () => void }) {
  const conn = useApp((s) => s.conn);
  const power = useApp((s) => s.power);
  const health = useApp((s) => s.health);
  const name = useUnitName();
  const offline = useOffline();
  const now = useNow(conn.kind === 'reconnecting');
  const bare = route.name === 'setup' || route.name === 'pair';
  const send = (c: string) => (
    <button type="button" class={c} onClick={go} disabled={offline} title={offline ? `Waiting for ${name}` : undefined} aria-label={c === 'iconbtn' ? 'Send message' : undefined}>
      <IconBell />
      {c !== 'iconbtn' && 'Send message'}
    </button>
  );
  const links = (cur: string) =>
    NAV.map(([k, label, Ico, r]) => (
      <a key={k} href={href(r)} aria-current={cur === k ? 'page' : undefined}>
        <Ico />
        <span>{label}</span>
      </a>
    ));
  if (power) {
    return (
      <div class="restart" role="status">
        <h1 class="title">{power === 'off' ? `${cap1(name)} is shut down.` : 'Shutting down…'}</h1>
        {power === 'off' ? <p>It's safe to unplug.</p> : <div class="meter ind" aria-hidden="true"><i /></div>}
        <button type="button" class="btn ghost" onClick={() => location.reload()}>Reconnect</button>
      </div>
    );
  }
  return (
    <div class={`app${bare ? ' bare' : ''}`}>
      {!bare && (
        <header class="topbar">
          <span class="unitname"><DotName text={name} pitch={3} /></span>
          <ConnectionDot status={conn} />
          <span class="spacer" />
          {send('iconbtn')}
        </header>
      )}
      <div class="app-inner">
        {!bare && (
          <aside class="sidebar">
            <div class="sb-id">
              <span class="unitname"><DotName text={name} pitch={4} /></span>
              <div class="sb-host">{name}.local</div>
              <div class="sb-ver">v{health?.version ?? ''}</div>
            </div>
            <nav class="nav" aria-label="Main">{links(route.name)}</nav>
            <div class="sb-foot">
              {send('btn sec')}
              <div class="connline">
                <span class={`cdot${cls(conn.kind)}`} aria-hidden="true" />
                <span class="vh" role="status">{conn.kind === 'live' ? 'Live' : conn.kind === 'connecting' ? 'Connecting' : conn.kind === 'reconnecting' ? 'Reconnecting' : 'Offline'}</span>
                <span aria-hidden="true">{connLine(conn, now)}</span>
              </div>
            </div>
          </aside>
        )}
        <div class="col">
          <main class="main">
            <Banner route={route} retryNow={retryNow} />
            <div class="content">{children}</div>
          </main>
          {!bare && <nav class="tabbar" aria-label="Main">{links(route.name)}</nav>}
        </div>
      </div>
      <ToastHost />
    </div>
  );
}
