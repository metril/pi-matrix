import { render } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { client } from './lib/api';
import { connect } from './lib/ws';
import { getToken, onUnauthorized, subscribe } from './lib/auth';
import { closeNotify, href, initialRoute, noteRoute, parseRoute } from './lib/router';
import { appStore, useApp } from './lib/store';
import { applyIdentity, unitHue, unitName } from './lib/unit';
import { Shell } from './components/Shell';
import { Setup } from './screens/Setup';
import { Pair } from './screens/Pair';
import { Now } from './screens/Now';
import { Library } from './screens/library/Library';
import { Hardware } from './screens/Hardware';
import { System } from './screens/System';
import { LivingWindow } from './screens/LivingWindow';
import { Notify } from './screens/Notify';
import './styles/tokens.css';
import './styles/base.css';
import './styles/components.css';
import './styles/screens.css';

let session: ReturnType<typeof connect> | null = null;

function stopSession() {
  session?.stop();
  session = null;
  appStore.reset();
}

function startSession() {
  const token = getToken();
  if (!token || session) return;
  client.GET('/capabilities').then((r) => r.data && appStore.set({ caps: r.data })).catch(() => {});
  session = connect(token, (e) => appStore.apply(e), {
    onStatus: (conn) => appStore.set({ conn }),
    onAuthClose: onUnauthorized,
    probe: () => client.GET('/state').then((r) => r.response.status),
  });
}

function syncSession() {
  if (getToken()) {
    appStore.set({ unauth: false });
    startSession();
  } else {
    const had = !!session;
    stopSession();
    if (had) appStore.set({ unauth: true });
  }
}

function App() {
  const [hash, setHash] = useState(location.hash);
  const [, tick] = useState(0);
  const setupMode = useApp((s) => !!s.health?.setup_mode);
  useEffect(() => {
    const onHash = () => setHash(location.hash);
    window.addEventListener('hashchange', onHash);
    const un = subscribe(() => tick((n) => n + 1));
    return () => {
      window.removeEventListener('hashchange', onHash);
      un();
    };
  }, []);
  const parsed = parseRoute(hash, location.pathname);
  noteRoute(parsed.notify);
  const route = initialRoute(parsed, { token: !!getToken(), setupMode });
  const retryNow = () => session?.retryNow();
  return (
    <Shell route={route} retryNow={retryNow}>
      {route.name === 'setup' ? <Setup /> : route.name === 'pair' ? <Pair /> : route.name === 'library' ? <Library tab={route.tab} id={route.id} /> : route.name === 'living' ? <LivingWindow /> : route.name === 'hardware' ? <Hardware /> : route.name === 'system' ? <System /> : <Now />}
      {route.name !== 'setup' && route.name !== 'pair' && <Notify open={parsed.notify} onClose={closeNotify} />}
    </Shell>
  );
}

async function boot() {
  // `/setup` (captive portal) serves this page without a hash.
  if (location.pathname === '/setup' && !location.hash) location.hash = href({ name: 'setup' });
  const identity = () => {
    const { health, conn } = appStore.get();
    const name = unitName(health, location.host);
    applyIdentity(name, health ? unitHue(health.unit_id) : '#7CC4FF', conn.kind);
  };
  let kind = appStore.get().conn.kind;
  appStore.sub(() => {
    const k = appStore.get().conn.kind;
    if (k !== kind) {
      kind = k;
      identity();
    }
  });
  let dropped = false;
  let fallback: ReturnType<typeof setTimeout> | undefined;
  appStore.sub(() => {
    const { power, conn } = appStore.get();
    if (power !== 'pending') return;
    const fin = () => {
      session?.stop();
      session = null;
      appStore.set({ power: 'off' });
    };
    fallback ??= setTimeout(fin, 30000);
    // Link dropped: stop reconnecting, show the final screen shortly after.
    if (!dropped && (conn.kind === 'reconnecting' || conn.kind === 'down')) {
      dropped = true;
      clearTimeout(fallback);
      session?.stop();
      session = null;
      setTimeout(fin, 5000);
    }
  });
  subscribe(syncSession);
  syncSession();
  try {
    const r = await client.GET('/health', { signal: AbortSignal.timeout(5000) });
    if (r.data) {
      appStore.set({ health: r.data });
      identity();
    }
  } catch {
    /* unit unreachable at boot: the banner covers it once a session starts */
  }
  render(<App />, document.getElementById('app')!);
}

void boot();
