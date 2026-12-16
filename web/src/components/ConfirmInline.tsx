import { useEffect, useState } from 'preact/hooks';
import { Button } from './controls';

type P = { label: string; question: string; confirmLabel: string; onConfirm: () => void };
export function ConfirmInline({ label, question, confirmLabel, onConfirm }: P) {
  const [ask, setAsk] = useState(false);
  useEffect(() => {
    if (!ask) return;
    const t = setTimeout(() => setAsk(false), 5000);
    return () => clearTimeout(t);
  }, [ask]);
  if (!ask) return <Button kind="danger" onClick={() => setAsk(true)}>{label}</Button>;
  return (
    <div class="confirm" role="group" aria-label={question}>
      <p>{question}</p>
      <Button kind="danger" autoFocus onClick={() => { setAsk(false); onConfirm(); }}>{confirmLabel}</Button>
      <Button kind="secondary" onClick={() => setAsk(false)}>Cancel</Button>
    </div>
  );
}
