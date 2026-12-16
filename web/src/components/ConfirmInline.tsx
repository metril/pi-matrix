import { useEffect, useRef, useState } from 'preact/hooks';
import { Button } from './controls';

type P = { label: string; question: string; confirmLabel: string; onConfirm: () => void };
export function ConfirmInline({ label, question, confirmLabel, onConfirm }: P) {
  const [ask, setAsk] = useState(false);
  const back = useRef(false);
  const trigger = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!ask && back.current) { back.current = false; trigger.current?.querySelector('button')?.focus(); }
    if (!ask) return;
    const t = setTimeout(() => { back.current = true; setAsk(false); }, 5000);
    return () => clearTimeout(t);
  }, [ask]);
  return (
    <div ref={trigger}>
      {!ask ? <Button kind="danger" onClick={() => setAsk(true)}>{label}</Button> : (
    <div class="confirm" role="group" aria-label={question}>
      <p>{question}</p>
      <Button kind="danger" autoFocus onClick={() => { back.current = true; setAsk(false); onConfirm(); }}>{confirmLabel}</Button>
      <Button kind="secondary" onClick={() => { back.current = true; setAsk(false); }}>Cancel</Button>
    </div>
      )}
    </div>
  );
}
