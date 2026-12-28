import type { ComponentChildren, JSX } from 'preact';
import { useEffect, useId, useMemo, useRef, useState } from 'preact/hooks';
import { IconChevr, IconWarning } from '../icons';
import { TS } from '../lib/format';
import { useOffline, useUnitName } from '../lib/store';
import { acceptRemote, createSender, ECHO_HOLD_MS } from '../lib/throttle';

/** Disabled state plus reason; offline locks controls with "Waiting for {name}". */
function useLock(disabled?: boolean, reason?: string): { dis: boolean; why?: string } {
  const off = useOffline();
  const name = useUnitName();
  const dis = !!disabled || off;
  return { dis, why: dis ? (disabled ? reason : `Waiting for ${name}`) : undefined };
}

export function Group({ title, footer, children }: { title?: string; footer?: ComponentChildren; children?: ComponentChildren }) {
  return (
    <section class="group">
      {title && <h2 class="gh">{title}</h2>}
      <div class="gb">{children}</div>
      {footer && <p class="foot">{footer}</p>}
    </section>
  );
}

type RowProps = { label: ComponentChildren; secondary?: ComponentChildren; href?: string; children?: ComponentChildren; for?: string };
export function Row({ label, secondary, href, children, for: htmlFor }: RowProps) {
  const lbl = (
    <span class="lbl">
      <span>{label}</span>
      {secondary && <span class="sec">{secondary}</span>}
    </span>
  );
  if (href) {
    return (
      <a class="row" href={href}>
        {lbl}
        {children}
        <IconChevr class="muted" />
      </a>
    );
  }
  const Tag = htmlFor ? 'label' : 'div';
  return (
    <Tag class="row" for={htmlFor}>
      {lbl}
      {children}
    </Tag>
  );
}

type ToggleProps = { checked: boolean; onChange: (v: boolean) => void; pending?: boolean; disabled?: boolean; reason?: string; label: string };
export function Toggle({ checked, onChange, pending, disabled, reason, label }: ToggleProps) {
  const { dis, why } = useLock(disabled, reason);
  const rid = useId();
  return (
    <span class={`tgw${pending ? ' pending' : ''}`} title={why}>
      <input
        class="tg"
        type="checkbox"
        role="switch"
        aria-label={label}
        aria-busy={pending || undefined}
        aria-describedby={why ? rid : undefined}
        checked={checked}
        disabled={dis}
        onChange={(e) => onChange((e.currentTarget as HTMLInputElement).checked)}
      />
      {pending && <i class="tgs" aria-hidden="true" />}
      {why && <span class="vh" id={rid}>{why}</span>}
    </span>
  );
}

type SliderProps = {
  value: number; min: number; max: number; step?: number; unit?: string;
  onInput: (v: number) => void; onCommit: (v: number) => Promise<unknown> | void;
  disabled?: boolean; reason?: string; label: string;
};
export function Slider({ value, min, max, step = 1, unit, onInput, onCommit, disabled, reason, label }: SliderProps) {
  const { dis, why } = useLock(disabled, reason);
  const id = useId();
  const rid = `${id}-r`;
  const [local, setLocal] = useState(value);
  const st = useRef({ dragging: false, releasedAt: -Infinity });
  const commit = useRef(onCommit);
  commit.current = onCommit;
  const sender = useMemo(() => createSender<number>((v) => Promise.resolve(commit.current(v))), []);
  const latest = useRef(value);
  latest.current = value;
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);

  // accept remote values only when not dragging and past the echo hold
  useEffect(() => {
    if (acceptRemote(Date.now(), st.current.dragging, st.current.releasedAt)) setLocal(value);
  }, [value]);

  const set = (v: number) => { setLocal(v); onInput(v); sender.push(v); };
  const p = max > min ? ((local - min) / (max - min)) * 100 : 0;
  const u = unit ? ` ${unit}` : '';
  const hold = () => { st.current.dragging = true; clearTimeout(timer.current); };
  const release = () => {
    st.current.dragging = false;
    st.current.releasedAt = Date.now();
    clearTimeout(timer.current);
    timer.current = setTimeout(() => setLocal(latest.current), ECHO_HOLD_MS);
  };
  return (
    <div class={`sl${dis ? ' is-dis' : ''}`} title={why}>
      <div class="rowtop">
        <label for={id}>{label}</label>
        <span class="num" aria-hidden="true">{local}{u}</span>
      </div>
      <input
        id={id}
        type="range"
        min={min}
        max={max}
        step={step}
        value={local}
        disabled={dis}
        aria-valuetext={`${local}${u}`}
        aria-describedby={why ? rid : undefined}
        ref={(el) => el?.style.setProperty('--p', `${p}%`)}
        onPointerDown={hold}
        onPointerUp={release}
        onPointerCancel={release}
        onKeyDown={(e) => {
          if (e.key === 'PageUp' || e.key === 'PageDown') {
            e.preventDefault();
            set(Math.min(max, Math.max(min, local + (e.key === 'PageUp' ? 10 : -10))));
            release();
          }
        }}
        onInput={(e) => set(Number((e.currentTarget as HTMLInputElement).value))}
        onChange={() => { release(); }}
      />
      {why && <p class="help" id={rid}>{why}</p>}
    </div>
  );
}

type SegProps<T extends string | number> = { options: [T, string][]; value: T; onChange: (v: T) => void; name: string; scroll?: boolean; label: string; disabled?: boolean; reason?: string };
export function Segmented<T extends string | number>({ options, value, onChange, name, scroll, label, disabled, reason }: SegProps<T>) {
  const { dis, why } = useLock(disabled, reason);
  return (
    <div class={`seg${scroll ? ' scroll' : ''}`} role="radiogroup" aria-label={label} title={why}>
      {options.map(([v, text]) => (
        <label key={String(v)}>
          <input type="radio" name={name} checked={v === value} disabled={dis} onChange={() => onChange(v)} />
          <span>{text}</span>
        </label>
      ))}
    </div>
  );
}

type BtnProps = Omit<preact.ButtonHTMLAttributes<HTMLButtonElement>, 'icon'> & { kind?: 'primary' | 'secondary' | 'danger'; busy?: boolean; icon?: ComponentChildren; block?: boolean; reason?: string };
export function Button({ kind = 'secondary', busy, icon, block, reason, children, disabled, class: cls, ...rest }: BtnProps) {
  const cname = kind === 'primary' ? 'pri' : kind === 'danger' ? 'dan' : 'sec';
  return (
    <button
      type="button"
      {...rest}
      class={`btn ${cname}${block ? ' block' : ''}${cls ? ` ${cls}` : ''}`}
      disabled={disabled || busy}
      aria-busy={busy || undefined}
      title={disabled && reason ? reason : rest.title}
    >
      {busy ? <i class="spin" aria-hidden="true" /> : icon}
      {children}
    </button>
  );
}

type FieldBase = { label: string; error?: string; helper?: string };
function Field({ label, error, helper, id, children }: FieldBase & { id: string; children: ComponentChildren }) {
  return (
    <div class={`field${error ? ' err' : ''}`}>
      <label class="fl" for={id}>{label}</label>
      {children}
      {error && <p class="errmsg" id={`${id}-e`}><IconWarning />{error}</p>}
      {helper && <p class="help" id={`${id}-h`}>{helper}</p>}
    </div>
  );
}
const described = (id: string, error?: string, helper?: string) => [error && `${id}-e`, helper && `${id}-h`].filter(Boolean).join(' ') || undefined;

/** `end`: a button inside the box's right edge, such as show/hide. */
export function TextField({ label, error, helper, end, ...rest }: FieldBase & { end?: ComponentChildren } & preact.InputHTMLAttributes<HTMLInputElement>) {
  const id = useId();
  const input = <input {...rest} id={id} class="inp" aria-invalid={error ? true : undefined} aria-describedby={described(id, error, helper)} />;
  return <Field {...{ label, error, helper, id }}>{end ? <div class="inwrap">{input}{end}</div> : input}</Field>;
}
export function Select({ label, error, helper, children, disabled, ...rest }: FieldBase & preact.SelectHTMLAttributes<HTMLSelectElement>) {
  const id = useId();
  const { dis, why } = useLock(!!disabled);
  return (
    <Field {...{ label, error, helper, id }}>
      <div class="selwrap">
        <select {...rest} id={id} class="inp" disabled={dis} title={why} aria-invalid={error ? true : undefined} aria-describedby={described(id, error, helper)}>{children}</select>
        <IconChevr class="ic" />
      </div>
    </Field>
  );
}
export function Textarea({ label, error, helper, ...rest }: FieldBase & preact.TextareaHTMLAttributes<HTMLTextAreaElement>) {
  const id = useId();
  return (
    <Field {...{ label, error, helper, id }}>
      <textarea {...rest} id={id} class="inp" aria-invalid={error ? true : undefined} aria-describedby={described(id, error, helper)} />
    </Field>
  );
}

/** A collapsible card. `onReset` adds a "Reset section" button; content stays in the DOM when closed. */
export function Fold({ title, open, onReset, children }: { title: string; open?: boolean; onReset?: () => void; children?: ComponentChildren }) {
  return (
    <section class="group fold">
      <details open={open}>
        <summary class="gh">{title}</summary>
        <div class="gb pad">
          {children}
          {onReset && <div class="acts"><Button onClick={onReset}>Reset section</Button></div>}
        </div>
      </details>
    </section>
  );
}

/** A labelled segmented control in form-field layout. */
export function SegField<T extends string | number>({ label, ...rest }: SegProps<T>) {
  return <div class="field"><span class="fl">{label}</span><Segmented label={label} {...rest} /></div>;
}

/** A disclosure row: label, live one-line summary, rotating chevron. Content stays in the DOM when closed. */
export function FoldRow({ title, summary, open, onReset, children }: { title: string; summary?: string; open?: boolean; onReset?: () => void; children?: ComponentChildren }) {
  return (
    <details class="dsc" open={open}>
      <summary>
        <span class="lbl"><span>{title}</span>{summary && <span class="sec">{summary}</span>}</span>
        <IconChevr />
      </summary>
      <div class="pad">
        {children}
        {onReset && <div class="acts"><Button onClick={onReset}>Reset section</Button></div>}
      </div>
    </details>
  );
}

/** A compact -/+ stepper (no free typing); the buttons lock at the ends. */
export function Stepper({ value, min, max, step, unit, label, verbs = ['Shorter', 'Longer'], onChange }: { value: number; min: number; max: number; step: number; unit: string; label: string; verbs?: [string, string]; onChange: (v: number) => void }) {
  const { dis } = useLock();
  return (
    <span class="step" role="group" aria-label={label}>
      <button type="button" aria-label={`${verbs[0]} ${label}`} disabled={dis || value <= min} onClick={() => onChange(Math.max(min, value - step))}>{'\u2212'}</button>
      <output aria-live="polite">{value}{unit && `${TS}${unit}`}</output>
      <button type="button" aria-label={`${verbs[1]} ${label}`} disabled={dis || value >= max} onClick={() => onChange(Math.min(max, value + step))}>+</button>
    </span>
  );
}
