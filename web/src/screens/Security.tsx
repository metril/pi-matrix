import { useContext, useEffect, useState } from 'preact/hooks';
import { IconCopy, IconDownload } from '../icons';
import { Button, Group, Row, TextField } from '../components/controls';
import { ConfirmInline } from '../components/ConfirmInline';
import { client } from '../lib/api';
import { errorText } from '../lib/copy';
import { AppCtx } from '../lib/store';
import { expiryText, namesText, shortFingerprint, tlsTokens, type Tok, type TlsInfo } from '../lib/tls';

/** System, Security: the HTTPS certificate and the tokens a certificate manager uses. */
export function Security({ unit }: { unit: string }) {
  const st = useContext(AppCtx);
  const [info, setInfo] = useState<TlsInfo | null>(null);
  const [toks, setToks] = useState<Tok[]>([]);
  const [name, setName] = useState('');
  const [secret, setSecret] = useState('');
  const [err, setErr] = useState('');
  const [busy, setBusy] = useState(false);
  const toast = (toast: string) => st.set({ toast });
  const loadInfo = () => void client.GET('/system/tls').then((r) => r.data && setInfo(r.data)).catch(() => {});
  const loadToks = () => void client.GET('/auth/tokens').then((r) => r.data && setToks(tlsTokens(r.data))).catch(() => {});
  useEffect(() => { loadInfo(); loadToks(); }, []);

  const pem = async () => {
    try {
      const r = await client.GET('/system/tls/certificate', { parseAs: 'text' });
      if (r.response.ok && typeof r.data === 'string') return r.data;
      toast(errorText('generic', r.response.status, unit));
    } catch { toast(errorText('generic', 'network', unit)); }
    return '';
  };
  const copyCert = async () => {
    const t = await pem();
    if (!t) return;
    try { await navigator.clipboard.writeText(t); toast('Certificate copied'); } catch { toast("Couldn't copy"); }
  };
  const download = async () => {
    const t = await pem();
    if (!t) return;
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([t], { type: 'application/x-pem-file' }));
    a.download = `${unit}.pem`;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 60000);
  };
  const reset = async () => {
    try {
      const r = await client.DELETE('/system/tls');
      if (r.data) { setInfo(r.data); toast('Using a new self-signed certificate'); }
      else toast(errorText('generic', r.response.status, unit));
    } catch { toast(errorText('generic', 'network', unit)); }
  };
  const create = async () => {
    setBusy(true);
    setErr('');
    try {
      const r = await client.POST('/auth/tokens/tls', { body: { name: name.trim() } });
      if (r.data) { setSecret(r.data.token); setName(''); loadToks(); }
      else if (r.response.status === 422) setErr('Use 1 to 64 characters.');
      else setErr(errorText('generic', r.response.status, unit));
    } catch { setErr(errorText('generic', 'network', unit)); }
    setBusy(false);
  };
  const copySecret = async () => {
    try { await navigator.clipboard.writeText(secret); toast('Token copied'); } catch { toast("Couldn't copy"); }
  };
  const revoke = async (id: string) => {
    try {
      const r = await client.DELETE('/auth/tokens/{id}', { params: { path: { id } } });
      if (r.response.status === 204 || r.response.status === 404) { toast('Token removed'); loadToks(); }
      else toast(errorText('generic', r.response.status, unit));
    } catch { toast(errorText('generic', 'network', unit)); }
  };
  const day = (u: number) => new Date(u * 1000).toLocaleDateString();
  return (
    <Group title="Security" footer="A certificate token can only read and replace the HTTPS certificate. Use it in a certificate manager such as CertForge.">
      {info && (
        <>
          <Row label="HTTPS certificate" secondary={`${namesText(info)}. ${expiryText(info)}`}>
            {info.self_signed && <span class="chip">Self-signed</span>}
          </Row>
          <Row label="Issuer" secondary={<span class="mono">{shortFingerprint(info)}</span>}><span class="num">{info.issuer}</span></Row>
          <Row label="Certificate">
            <button type="button" class="iconbtn" aria-label="Copy certificate" title="Copy certificate" onClick={() => void copyCert()}><IconCopy /></button>
            <button type="button" class="iconbtn" aria-label="Download certificate" title="Download certificate" onClick={() => void download()}><IconDownload /></button>
          </Row>
          {!info.self_signed && (
            <div class="pad"><ConfirmInline label="Replace with self-signed" question={`Replace the certificate on ${unit} with a new self-signed one?`} confirmLabel="Replace" onConfirm={() => void reset()} /></div>
          )}
        </>
      )}
      {toks.map((t) => (
        <Row key={t.id} label={t.name} secondary={`Certificate token, created ${day(t.created_unix)}${t.last_used_unix ? `, used ${day(t.last_used_unix)}` : ''}`}>
          <ConfirmInline label="Remove" question={`Remove ${t.name}?`} confirmLabel="Remove" onConfirm={() => void revoke(t.id)} />
        </Row>
      ))}
      <div class="pad">
        <TextField label="New certificate token" placeholder="CertForge" maxLength={64} value={name} error={err} onInput={(e) => setName(e.currentTarget.value)} />
        <div class="acts mt12"><Button kind="primary" busy={busy} disabled={!name.trim()} onClick={() => void create()}>Create token</Button></div>
        {secret && (
          <div role="status">
            <p class="help">Copy this token now. It is not shown again.</p>
            <p class="mono">{secret}</p>
            <div class="acts"><Button onClick={() => void copySecret()}>Copy token</Button><Button onClick={() => setSecret('')}>Done</Button></div>
          </div>
        )}
      </div>
    </Group>
  );
}
