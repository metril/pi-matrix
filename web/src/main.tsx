import { render } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { client } from './api';
import { connect } from './ws';
import { getToken, getView, onUnauthorized, subscribe } from './auth';
import { Pair } from './views/Pair';
import { Setup } from './views/Setup';
import { Control } from './views/Control';
import { System } from './views/System';
import { applyEvent, StateCtx, type FullState } from './store';
import './app.css';

const route = () => location.hash.replace(/^#\/?/, '') || 'home';

function Home() {
  const [st, setSt] = useState<FullState | null>(null);
  useEffect(() => {
    const t = getToken();
    if (!t) return;
    return connect(t, (e) => setSt((s) => (e.type === 'full' || s ? applyEvent(s as FullState, e) : s)), {
      onAuthClose: onUnauthorized,
      probe: () => client.GET('/state').then((r) => r.response.status),
    });
  }, []);
  return (
    <StateCtx.Provider value={st}>
      <main>
        <h1>pi-matrix</h1>
        <nav><a href="#/">Control</a> | <a href="#/system">System</a></nav>
        {route() === 'system' ? <System /> : <Control />}
      </main>
    </StateCtx.Provider>
  );
}
function App() {
  const [, tick] = useState(0);
  useEffect(() => {
    const bump = () => tick((n) => n + 1);
    window.addEventListener('hashchange', bump);
    const un = subscribe(bump);
    return () => {
      window.removeEventListener('hashchange', bump);
      un();
    };
  }, []);
  if (route() === 'setup') return <Setup />;
  return getView() === 'pair' ? <Pair /> : <Home />;
}

// `/setup` (captive portal) serves this page without a hash.
if (location.pathname === '/setup' && !location.hash) location.hash = '#/setup';
render(<App />, document.getElementById('app')!);
