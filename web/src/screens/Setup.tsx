import { useState } from 'preact/hooks';
import { client } from '../lib/api';
import { errorText } from '../lib/copy';
import { countryOptions, defaultCountry } from '../lib/country';
import { href } from '../lib/router';
import { isFieldError } from '../lib/forms';
import { fieldFor, hostInput, toRequest, validateSetup, wifiDefaults, type NetworkStatus, type SetupDraft } from '../lib/setupForm';
import { useApp, useUnitName } from '../lib/store';
import { Button, Group, Row, Select, TextField } from '../components/controls';
import { CodeInput } from '../components/CodeInput';
import { IconCheck, IconCopy, IconEye, IconEyeoff, IconWarning } from '../icons';

type Props = { embedded?: boolean; initial?: NetworkStatus; onDone?: () => void };

const zones = (): string[] | null => {
  try {
    return (Intl as unknown as { supportedValuesOf?: (k: string) => string[] }).supportedValuesOf?.('timeZone') ?? null;
  } catch {
    return null;
  }
};
const browserZone = () => {
  try {
    return Intl.DateTimeFormat().resolvedOptions().timeZone || '';
  } catch {
    return '';
  }
};

export function Setup({ embedded = false, initial, onDone }: Props) {
  const name = useUnitName();
  const unitHost = useApp((s) => s.health?.hostname) || 'pi-matrix';
  const [d, setD] = useState<SetupDraft>(() => ({
    ...wifiDefaults(initial),
    psk: '',
    country: embedded ? (initial?.country ?? '') : defaultCountry(navigator.language),
    timezone: embedded ? (initial?.timezone ?? '') : browserZone(),
    hostname: '',
    code: '',
  }));
  const [errs, setErrs] = useState<Record<string, string>>({});
  const [formErr, setFormErr] = useState<string[]>([]);
  const [noSetup, setNoSetup] = useState(false);
  const [busy, setBusy] = useState(false);
  const [done, setDone] = useState<null | 'ok' | 'net'>(null);
  // The Wi-Fi being joined, fixed at submit (`initial` reloads afterwards).
  const [joined, setJoined] = useState('');
  const [reveal, setReveal] = useState(false);
  const [copy, setCopy] = useState('');
  const [countries] = useState(() => countryOptions(navigator.language));
  const [tzs] = useState(zones);

  const set = (p: Partial<SetupDraft>) => {
    setD((o) => ({ ...o, ...p }));
    setErrs((e) => {
      const n = { ...e };
      for (const k of Object.keys(p)) delete n[k];
      return n;
    });
  };
  const addr = `https://${d.hostname || unitHost}.local`;
  const wifiChanged = embedded && !!toRequest(d, initial).wifi;
  // With a cable connected, joining Wi-Fi does not move the unit off it.
  const wired = !!initial?.connections?.some((c) => c.interface === 'ethernet' && c.connected);

  async function submit(ev: Event) {
    ev.preventDefault();
    const v = validateSetup(d, { embedded, initial });
    setErrs(v);
    setFormErr([]);
    setNoSetup(false);
    if (Object.keys(v).length) return;
    setBusy(true);
    setJoined(toRequest(d, initial).wifi?.ssid ?? '');
    try {
      const r = await client.POST('/setup', { body: toRequest(d, initial) });
      const s = r.response.status;
      if (s === 202) {
        setDone('ok');
        onDone?.();
      } else if (s === 403) setErrs({ code: errorText('setup', 403, name) });
      else if (s === 401) {
        setNoSetup(true);
        setFormErr([errorText('setup', 401, name)]);
      } else if (s === 422 && isFieldError(r.error)) {
        const f = fieldFor(r.error);
        if (f) setErrs({ [f]: r.error.message });
        else setFormErr([`${r.error.field}: ${r.error.message}`]);
      } else setFormErr([errorText('setup', s, name)]);
    } catch {
      setDone('net');
    } finally {
      setBusy(false);
    }
  }

  async function copyAddr() {
    try {
      await navigator.clipboard.writeText(addr);
      setCopy('Copied');
    } catch {
      setCopy("Couldn't copy. Select the address instead.");
    }
  }

  if (done) {
    const joining = joined ? ` is joining “${joined}”.` : ' saved the new settings.';
    return (
      <div class="barecol">
        <div class="success" role="status">
          <div class="okic"><IconCheck /></div>
          <h1 class="title">{embedded ? 'Saved' : 'Settings saved'}</h1>
          <p>{name}{joining}{done === 'net' && ` ${name} may already be switching networks.`}</p>
          <ol>
            {joined && !wired && <li>Reconnect this phone to {joined}.</li>}
            <li>
              Open <span class="addr">{addr}</span>
              <div class="mt12">
                <Button icon={<IconCopy />} onClick={copyAddr}>Copy address</Button>
                {copy && <p class="help" role="status">{copy}</p>}
              </div>
            </li>
          </ol>
          {!wired && <p class="sec">If {name} can’t join in about a minute, its hotspot comes back.</p>}
          <Button class="ghost mt16" onClick={() => setDone(null)}>Back to the form</Button>
        </div>
      </div>
    );
  }

  const form = (
    <form onSubmit={submit} noValidate>
      <Group title="Network">
        <Row label="Use Wi-Fi" secondary={d.useWifi ? undefined : 'Using Ethernet'} for="setup-wifi">
          <span class="tgw">
            <input id="setup-wifi" class="tg" type="checkbox" role="switch" checked={d.useWifi} onChange={(e) => set({ useWifi: e.currentTarget.checked })} />
          </span>
        </Row>
        {d.useWifi && (
          <div class="row col">
            <TextField label="Wi-Fi name" value={d.ssid} maxLength={32} autocapitalize="none" autocorrect="off" spellcheck={false} error={errs.ssid} onInput={(e) => set({ ssid: e.currentTarget.value })} />
            <div class="inwrap">
              <TextField
                label="Password"
                type={(reveal ? 'text' : 'password') as 'password'}
                value={d.psk}
                maxLength={63}
                autocomplete="off"
                error={errs.psk}
                onInput={(e) => set({ psk: e.currentTarget.value })}
              />
              <button type="button" class="iconbtn" aria-pressed={reveal} aria-label={`${reveal ? 'Hide' : 'Show'} password`} title={`${reveal ? 'Hide' : 'Show'} password`} onClick={() => setReveal(!reveal)}>
                {reveal ? <IconEyeoff /> : <IconEye />}
              </button>
            </div>
            <Select label="Country" value={d.country} helper="Sets the legal Wi-Fi channels." error={errs.country} onChange={(e) => set({ country: e.currentTarget.value })}>
              <option value="">Choose a country</option>
              {countries.map(([c, n]) => <option key={c} value={c}>{n}</option>)}
            </Select>
          </div>
        )}
      </Group>
      <Group title="Location">
        <div class="pad">
          {tzs ? (
            <Select label="Time zone" value={d.timezone} error={errs.timezone} onChange={(e) => set({ timezone: e.currentTarget.value })}>
              {d.timezone && !tzs.includes(d.timezone) && <option value={d.timezone}>{d.timezone}</option>}
              {tzs.map((z) => <option key={z}>{z}</option>)}
            </Select>
          ) : (
            <TextField label="Time zone" value={d.timezone} placeholder="Europe/Berlin" error={errs.timezone} onInput={(e) => set({ timezone: e.currentTarget.value })} />
          )}
        </div>
      </Group>
      <Group title="Name">
        <div class="pad">
          <TextField
            label="Hostname"
            value={d.hostname}
            placeholder={unitHost}
            autocapitalize="none"
            autocorrect="off"
            spellcheck={false}
            error={errs.hostname}
            helper={`Address will be ${addr}`}
            onInput={(e) => {
              const v = hostInput(e.currentTarget.value);
              if (v !== e.currentTarget.value) e.currentTarget.value = v;
              set({ hostname: v });
            }}
          />
        </div>
      </Group>
      {!embedded && (
        <Group title="Code on the panels">
          <div class="pad">
            <CodeInput label="Code on the panels" value={d.code} error={errs.code} onChange={(v) => set({ code: v })} onComplete={() => {}} />
            <p class="help">Shown on the panels next to the hotspot name.</p>
          </div>
        </Group>
      )}
      {wifiChanged && (
        <div class="alert warn mt16">
          <IconWarning />
          <p>{wired ? `${name} stays on Ethernet while it joins the new Wi-Fi.` : `${name} will reconnect. If the new network is wrong, it opens its setup hotspot after a minute.`}</p>
        </div>
      )}
      {formErr.length > 0 && (
        <div class="alert mt16" role="alert">
          <IconWarning />
          <div>
            {formErr.map((m) => <p key={m}>{m}</p>)}
            {noSetup && <p><a href={href({ name: 'pair' })}>Pair this browser</a></p>}
          </div>
        </div>
      )}
      <Button type="submit" kind="primary" block class="mt24" busy={busy}>{embedded ? 'Save' : 'Save and connect'}</Button>
    </form>
  );

  if (embedded) return <div><h1 class="title">Network and location</h1>{form}</div>;
  return (
    <div class="barecol">
      <div class="brand"><h1>pi-matrix setup</h1></div>
      <p class="lead">Set up this unit. The panels show a 6-digit code.</p>
      {form}
    </div>
  );
}
