import { useEffect, useRef, useState } from 'preact/hooks';
import { IconWarning } from '../icons';
import type { CurvePoint } from '../lib/curve';
import { TS } from '../lib/format';
import { sameJson } from '../lib/forms';
import { ECHO_HOLD_MS } from '../lib/throttle';
import type { components } from '../schema.d.ts';
import { Button, Segmented, Slider, TextField } from './controls';
import { CurveEditor } from './CurveEditor';

type FanSettings = components['schemas']['FanSettings'];
type FanReading = components['schemas']['FanReading'];
type FanMode = components['schemas']['FanMode'];

type P = {
  n: number;
  reading?: FanReading;
  settings: FanSettings | null;
  tempC?: number | null;
  /** Resolves true when the unit accepted the settings. */
  onSave: (s: Partial<FanSettings>, what: 'curve' | 'mode') => Promise<boolean>;
  onCopy?: (curve: CurvePoint[]) => void;
  canCopy?: boolean;
};

const snap = (n: number) => Math.min(100, Math.max(0, Math.round(n / 10) * 10));

export function FanControl({ n, reading, settings, tempC, onSave, onCopy, canCopy = true }: P) {
  const [draft, setDraft] = useState<CurvePoint[] | null>(null);
  const [busy, setBusy] = useState(false);
  const [hv, setHv] = useState<string | null>(null);
  const foc = useRef(false);
  const prev = useRef(settings?.curve);
  // a saved curve from elsewhere replaces the draft only when nothing is being edited
  useEffect(() => {
    if (draft && prev.current && !sameJson(draft, prev.current)) { prev.current = settings?.curve; return; }
    prev.current = settings?.curve;
    setDraft(null);
    if (!foc.current) setHv(null);
  }, [settings]);

  const [pend, setPend] = useState<FanMode | null>(null);
  const pt = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(pt.current), []);
  // hold the chosen mode until a reading agrees (or the hold lapses) so the control never snaps back
  useEffect(() => { if (pend && reading?.mode.mode === pend.mode) { clearTimeout(pt.current); setPend(null); } }, [reading, pend]);
  const hold = (m: FanMode) => { clearTimeout(pt.current); setPend(m); pt.current = setTimeout(() => setPend(null), ECHO_HOLD_MS / 2); };
  const mode: FanMode = pend ?? reading?.mode ?? settings?.mode ?? { mode: 'auto' };
  const curve = draft ?? settings?.curve ?? [];
  const dirty = !!draft && !!settings && !sameJson(draft, settings.curve);
  const hys = settings?.hysteresis_c ?? 2;
  const hn = Number(hv);
  const herr = hv != null && (hv.trim() === '' || !(hn >= 0 && hn <= 10)) ? 'Enter 0 to 10.' : undefined;
  const send = async (s: Partial<FanSettings>, what: 'curve' | 'mode') => { setBusy(true); const ok = await onSave(s, what); setBusy(false); return ok; };
  const setMode = (nm: FanMode) => { hold(nm); return send({ curve: settings!.curve, mode: nm }, 'mode').then((ok) => { if (!ok) { clearTimeout(pt.current); setPend(null); } return ok; }); };

  return (
    <div class="fan">
      <div class="fanh">
        <h3>Fan {n}</h3>
        <span class="num">{reading ? `${reading.rpm}${TS}rpm` : ''}</span>
        {reading?.fault && <span class="chip dan"><IconWarning size={14} />Not spinning</span>}
      </div>
      {!settings ? <p class="help">Loading fan settings</p> : (
        <>
          <Segmented
            name={`fan-mode-${n}`}
            label={`Fan ${n} mode`}
            options={[['auto', 'Auto'], ['manual', 'Manual']]}
            value={mode.mode}
            onChange={(m) => {
              void setMode(m === 'auto' ? { mode: 'auto' } : { mode: 'manual', percent: reading?.percent ? snap(reading.percent) : 50 });
            }}
          />
          {mode.mode === 'manual' ? (
            <div class="pad">
              <Slider label="Speed" unit="%" min={0} max={100} step={10} value={mode.percent} onInput={() => {}} onCommit={(v) => setMode({ mode: 'manual', percent: snap(v) })} />
            </div>
          ) : (
            <>
              <CurveEditor curve={curve} onChange={setDraft} tempC={tempC} actualPct={reading?.percent} />
              <TextField
                label="Hysteresis (°C)"
                helper="Speed falls only when this much cooler. 0 follows the curve exactly."
                type="number" inputMode="decimal" step="0.5" min={0} max={10}
                value={hv ?? String(hys)}
                error={herr}
                onFocus={() => { foc.current = true; }}
                onBlur={() => { foc.current = false; }}
                onInput={(e) => setHv((e.currentTarget as HTMLInputElement).value)}
                onChange={() => { if (hv != null && !herr && hn !== hys) void send({ hysteresis_c: hn }, 'mode').then(() => setHv(null)); else if (!herr) setHv(null); }}
              />
              {dirty && (
                <div class="unsaved">
                  <span>Unsaved curve</span>
                  <Button kind="primary" busy={busy} onClick={() => void send({ curve, mode: settings.mode }, 'curve').then((ok) => ok && setDraft(null))}>Save curve</Button>
                  <Button onClick={() => setDraft(null)}>Discard</Button>
                </div>
              )}
            </>
          )}
          {onCopy && <Button class="mt12" disabled={!canCopy} reason={`Waiting for fan 2's settings`} onClick={() => onCopy(curve)}>Copy curve to fan 2</Button>}
        </>
      )}
    </div>
  );
}
