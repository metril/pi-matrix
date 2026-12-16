import { useId } from 'preact/hooks';
import { IconWarning } from '../icons';

export const cleanCode = (s: string): string => s.replace(/\D/g, '').slice(0, 6);

type P = { value: string; onChange: (v: string) => void; onComplete: (v: string) => void; error?: string; disabled?: boolean; label: string };
export function CodeInput({ value, onChange, onComplete, error, disabled, label }: P) {
  const id = useId();
  return (
    <div class="field">
      <label class="fl" for={id}>{label}</label>
      <input
        id={id}
        class="code"
        inputMode="numeric"
        autocomplete="one-time-code"
        pattern="\d{6}"
        maxLength={6}
        value={value}
        disabled={disabled}
        aria-invalid={error ? true : undefined}
        aria-describedby={error ? `${id}-e` : undefined}
        onInput={(e) => {
          const el = e.currentTarget as HTMLInputElement;
          const v = cleanCode(el.value);
          if (el.value !== v) el.value = v;
          onChange(v);
          if (v.length === 6) onComplete(v);
        }}
      />
      {error && <p class="errmsg" id={`${id}-e`}><IconWarning />{error}</p>}
    </div>
  );
}
