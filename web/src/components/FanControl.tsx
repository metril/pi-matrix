import { useEffect, useRef, useState } from 'preact/hooks';
import { IconWarning } from '../icons';
import type { CurvePoint } from '../lib/curve';
import { TS } from '../lib/format';
import { sameJson } from '../lib/forms';
import type { components } from '../schema.d.ts';
import { Button, Segmented, Slider } from './controls';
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
  onSave: (s: FanSettings, what: 'curve' | 'mode') => Promise<boolean>;
  onCopy?: (curve: CurvePoint[]) => void;
};

const snap = (n: number) => Math.min(100, Math.max(0, Math.round(n / 10) * 10));

export function FanControl({ n, reading, settings, tempC, onSave, onCopy }: P) {
  const [draft, setDraft] = useState<CurvePoint[] | null>(null);
  const [busy, setBusy] = useState(false);
  const prev = useRef(settings?.curve);
  // a saved curve from elsewhere replaces the draft only when nothing is being edited
  useEffect(() => {
    if (draft && prev.current && !sameJson(draft, prev.current)) { prev.current = settings?.curve; return; }
    prev.current = settings?.curve;
    setDraft(null);
  }, [settings]);

  const mode: FanMode = reading?.mode ?? settings?.mode ?? { mode: 'auto' };
  const curve = draft ?? settings?.curve ?? [];
  const dirty = !!draft && !!settings && !sameJson(draft, settings.curve);
  const send = async (s: FanSettings, what: 'curve' | 'mode') => { setBusy(true); const ok = await onSave(s, what); setBusy(false); return ok; };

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
            onChange={(m) => void send({ curve: settings.curve, mode: m === 'auto' ? { mode: 'auto' } : { mode: 'manual', percent: reading?.percent ? snap(reading.percent) : 50 } }, 'mode')}
          />
          {mode.mode === 'manual' ? (
            <div class="pad">
              <Slider label="Speed" unit="%" min={0} max={100} step={10} value={mode.percent} onInput={() => {}} onCommit={(v) => onSave({ curve: settings.curve, mode: { mode: 'manual', percent: snap(v) } }, 'mode')} />
            </div>
          ) : (
            <>
              <CurveEditor curve={curve} onChange={setDraft} tempC={tempC} actualPct={reading?.percent} />
              {dirty && (
                <div class="unsaved">
                  <span>Unsaved curve</span>
                  <Button kind="primary" busy={busy} onClick={() => void send({ curve, mode: settings.mode }, 'curve').then((ok) => ok && setDraft(null))}>Save curve</Button>
                  <Button onClick={() => setDraft(null)}>Discard</Button>
                </div>
              )}
            </>
          )}
          {onCopy && <Button class="mt12" onClick={() => onCopy(curve)}>Copy curve to fan 2</Button>}
        </>
      )}
    </div>
  );
}
