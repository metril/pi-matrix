import { useEffect, useRef, useState } from 'preact/hooks';
import { client } from '../lib/api';
import { setToken } from '../lib/auth';
import { errorText } from '../lib/copy';
import { COOLDOWN_MS, CODE_MS, browserName, countdown, type PairPhase } from '../lib/pair';
import { href } from '../lib/router';
import { useApp, useUnitName } from '../lib/store';
import { Button, TextField } from '../components/controls';
import { CodeInput } from '../components/CodeInput';
import { DotName } from '../components/DotName';

const C = 2 * Math.PI * 24;
const mmss = (s: number) => `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;

export function Pair() {
  const name = useUnitName();
  const host = useApp((s) => s.health?.hostname) || name;
  const [phase, setPhase] = useState<PairPhase>('idle');
  const [t0, setT0] = useState(0);
  const [now, setNow] = useState(0);
  const [code, setCode] = useState('');
  const [codeErr, setCodeErr] = useState('');
  const [status, setStatus] = useState('');
  const [label, setLabel] = useState(() => browserName(navigator.userAgent));
  const [busy, setBusy] = useState(false);
  const [starting, setStarting] = useState(false);
  const codeBox = useRef<HTMLDivElement>(null);
  const timed = phase === 'live' || phase === 'cooldown';

  useEffect(() => {
    if (!timed) return;
    const id = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(id);
  }, [timed]);

  const total = phase === 'cooldown' ? COOLDOWN_MS : CODE_MS;
  const left = timed ? countdown(t0, now, total) : 0;
  useEffect(() => {
    if (!timed || left > 0) return;
    if (phase === 'live') {
      setPhase('expired');
      setStatus('The code expired. Show a new one.');
    } else {
      setPhase('idle');
      setStatus('');
    }
  }, [timed, left, phase]);

  async function start() {
    setStarting(true);
    setCodeErr('');
    try {
      const s = (await client.POST('/pair/start')).response.status;
      const t = Date.now();
      if (s === 204) {
        setT0(t);
        setNow(t);
        setPhase('live');
        setStatus('');
        codeBox.current?.querySelector('input')?.focus();
      } else if (s === 409) {
        setPhase('already');
        setStatus(errorText('pair-start', 409, name));
        codeBox.current?.querySelector('input')?.focus();
      } else if (s === 429) {
        setT0(t);
        setNow(t);
        setPhase('cooldown');
        setStatus(errorText('pair-start', 429, name));
      } else setStatus(errorText('pair-start', s, name));
    } catch {
      setStatus(errorText('pair-start', 'network', name));
    } finally {
      setStarting(false);
    }
  }

  async function submit(c: string) {
    if (busy) return;
    if (c.length !== 6) {
      setCodeErr(errorText('pair', 422, name));
      return;
    }
    setBusy(true);
    setCodeErr('');
    try {
      const r = await client.POST('/pair', { body: { code: c, name: label.trim().slice(0, 64) || browserName(navigator.userAgent) } });
      const s = r.response.status;
      if (s === 200 && r.data) {
        setToken(r.data.token);
        location.hash = href({ name: 'now' });
      } else if (s === 403) {
        setCode('');
        setCodeErr(errorText('pair', 403, name));
        codeBox.current?.querySelector('input')?.focus();
      } else if (s === 429) {
        setCode('');
        setCodeErr(errorText('pair', 429, name));
        setPhase('expired');
        setStatus('');
      } else setCodeErr(errorText('pair', s, name));
    } catch {
      setCodeErr(errorText('pair-start', 'network', name));
    } finally {
      setBusy(false);
    }
  }

  const startLabel = phase === 'idle' ? 'Show code on panels' : 'Show a new code';
  const startOff = phase === 'live' || phase === 'cooldown';
  const startReason = phase === 'cooldown' ? 'Wait for the timer to end.' : 'A code is on the panels.';
  return (
    <div class="barecol">
      <h1 class="title">Pair this browser</h1>
      <div class="pairname">
        <DotName text={host} pitch={6} />
        <p class="sec">{host}.local</p>
      </div>
      <p class="lead">A code will appear on {name}’s panels for 2 minutes.</p>
      <Button kind={phase === 'idle' ? 'primary' : 'secondary'} block busy={starting} disabled={startOff} reason={startReason} onClick={start}>{startLabel}</Button>
      <div class="coderow mt16" ref={codeBox}>
        <CodeInput label="Code from the panels" value={code} error={codeErr} disabled={busy} onChange={(v) => { setCode(v); setCodeErr(''); }} onComplete={submit} />
        {phase === 'live' && (
          <div class="ring" role="img" aria-label={`Code expires in ${mmss(left)}`}>
            <svg width="56" height="56" viewBox="0 0 56 56" aria-hidden="true">
              <circle class="trk" cx="28" cy="28" r="24" fill="none" stroke-width="4" />
              <circle class="bar" cx="28" cy="28" r="24" fill="none" stroke-width="4" stroke-linecap="round" stroke-dasharray={C.toFixed(1)} stroke-dashoffset={(C * (1 - left / (CODE_MS / 1000))).toFixed(1)} />
            </svg>
            <span class="rt" aria-hidden="true">{mmss(left)}</span>
          </div>
        )}
      </div>
      <div class="mt16">
        <TextField label="Name this browser" value={label} maxLength={64} helper="Helps you recognise this browser later." onInput={(e) => setLabel(e.currentTarget.value)} />
      </div>
      <Button kind="primary" block class="mt24" busy={busy} onClick={() => submit(code)}>Pair</Button>
      <p class="help" role="status" aria-live="polite">{status}</p>
      {phase === 'cooldown' && <p class="help" aria-hidden="true">{mmss(left)}</p>}
    </div>
  );
}
