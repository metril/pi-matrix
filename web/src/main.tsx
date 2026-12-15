import { render } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { client } from './api';
import { connect } from './ws';
import { getToken, getView, onUnauthorized, subscribe } from './auth';
import { Pair } from './views/Pair';
import { Setup } from './views/Setup';
import './app.css';

const route = () => location.hash.replace(/^#\/?/, '') || 'home';

function Home() {
  const [rev, setRev] = useState(0);
  useEffect(() => {
    const t = getToken();
    if (!t) return;
    return connect(t, () => setRev((n) => n + 1), {
      onAuthClose: onUnauthorized,
      probe: () => client.GET('/state').then((r) => r.response.status),
    });
  }, []);
  return (
    <main>
      <h1>pi-matrix</h1>
      <p>Connected ({rev} events). <a href="#/setup">Network setup</a></p>
    </main>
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
