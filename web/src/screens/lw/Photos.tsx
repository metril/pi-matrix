import { useContext, useEffect, useState } from 'preact/hooks';
import { Button, Fold, Group, Row, Select, Slider, TextField, Textarea, Toggle } from '../../components/controls';
import { ConfirmInline } from '../../components/ConfirmInline';
import { Sheet } from '../../components/Sheet';
import { client } from '../../lib/api';
import { errorText } from '../../lib/copy';
import { GDEF, lines, putLw, useLw, type Gallery, type Looks, type LwSettings } from '../../lib/lw';
import { AppCtx, useApp } from '../../lib/store';
import { PhotoOrder } from './PhotoOrder';
import { mosaicText } from './Status';

type P = { lw: LwSettings; setLw: (v: LwSettings) => void; unit: string };
type F = {
  k: keyof Gallery; l: string; h?: string;
  w?: (g: Gallery) => boolean; // shown only when true
  r?: [min: number, max: number, step: number, mul: number, unit?: string]; // slider, shown as value * mul
  o?: [string, string][]; // select
  n?: [min: number, max: number, step: number]; // number box
};

const px = (g: Gallery) => g.style !== 'faithful';
const fa = (g: Gallery) => g.style === 'faithful';
const fit = (g: Gallery) => g.portrait === 'crop_fit' || g.portrait === 'fit' || g.landscape === 'fit';
const FOLDS: [id: string, title: string, open: boolean, fields: F[]][] = [
  ['adjust', 'Adjust', true, [
    { k: 'brightness', l: 'Photo brightness', r: [-20, 20, 1, 100, '%'] },
    { k: 'contrast', l: 'Photo contrast', r: [0.5, 1.5, 0.05, 1, '×'] },
    { k: 'saturation', l: 'Photo saturation', r: [0, 2, 0.05, 1, '×'] },
    { k: 'warmth', l: 'Photo warmth', r: [-100, 100, 5, 100, '%'] },
    { k: 'tint', l: 'Photo tint', r: [-100, 100, 5, 100, '%'] },
    { k: 'sharpen', l: 'Photo sharpening', r: [0, 100, 5, 100, '%'] },
    { k: 'highlight_rolloff', l: 'Photo highlight roll-off', r: [0, 100, 5, 100, '%'], h: 'Softens the brightest areas so they do not glare.' },
    { k: 'auto_levels', l: 'Photo auto contrast' },
    { k: 'auto_levels_strength', l: 'Auto contrast strength', r: [0, 100, 5, 100, '%'], w: (g) => g.auto_levels },
  ]],
  ['framing', 'Framing', false, [
    { k: 'portrait', l: 'Portrait photos', h: 'Crop and fit: a square crop over a blurred copy. Skip keeps the last landscape photo.', o: [['crop_fit', 'Crop and fit'], ['skip', 'Skip'], ['fit', 'Fit with bars'], ['crop', 'Wide crop']] },
    { k: 'portrait_crop_aspect', l: 'Portrait crop shape', h: 'Width over height of the crisp part.', o: [['1:1', '1:1'], ['4:5', '4:5'], ['3:4', '3:4']], w: (g) => g.portrait === 'crop_fit' },
    { k: 'landscape', l: 'Landscape photos', h: 'Crop fills the panel with a 2:1 slice; fit shows the whole photo with bars.', o: [['crop', 'Crop to 2:1'], ['fit', 'Fit whole photo']] },
    { k: 'focus', l: 'Crop focus', h: 'Auto follows the detail in portraits and centres landscapes.', o: [['auto', 'Auto'], ['center', 'Centre'], ['top', 'Top'], ['upper_third', 'Upper third']] },
    { k: 'bar_fill', l: 'Bar fill', o: [['blur', 'Blurred copy'], ['solid_dominant', 'Dominant colour'], ['black', 'Black']], w: fit },
    { k: 'bar_darken', l: 'Bar darkening', r: [0, 80, 1, 1, '%'], w: fit },
  ]],
  ['motion', 'Motion', false, [
    { k: 'motion', l: 'Photo motion', h: 'Follow Mosaic drifts only while Mosaic has Ken Burns on.', o: [['off', 'Off'], ['ken_burns', 'Ken Burns'], ['follow_mosaic', 'Follow Mosaic']] },
    { k: 'motion_speed', l: 'Motion speed', r: [0.25, 4, 0.05, 1, '×'], w: (g) => g.motion !== 'off' },
    { k: 'min_hold_s', l: 'Minimum hold (seconds)', n: [0, 3600, 1], h: 'A sooner Mosaic switch keeps the current photo. 0 follows Mosaic exactly.' },
  ]],
  ['advanced', 'Advanced', false, [
    { k: 'style', l: 'Photo style', h: 'Pixel art uses a limited palette; faithful keeps full colour and adapts to the panel.', o: [['pixel_art', 'Pixel art'], ['faithful', 'Faithful']] },
    { k: 'tone_map', l: 'Photo tone curve', o: [['mantiuk_simple', 'Mantiuk'], ['reinhard', 'Reinhard'], ['aces', 'ACES'], ['hable', 'Hable']], w: fa },
    { k: 'display_black_l', l: 'Panel black level (L)', n: [0, 0.4, 0.01], h: 'How dark the panel looks behind its diffuser.', w: fa },
    { k: 'reflectance', l: 'Diffuser reflectance', n: [0, 0.3, 0.01], h: 'Room light reflected off the diffuser.', w: fa },
    { k: 'peak', l: 'Peak brightness', n: [0.3, 1, 0.05], h: 'Relative to the panel maximum.', w: fa },
    { k: 'downscale', l: 'Photo downscale', o: [['area', 'Area'], ['feature', 'Keep features']], w: px },
    { k: 'palette', l: 'Photo palette', h: 'Adaptive picks colours from each photo.', o: [['fixed', 'Fixed'], ['adaptive', 'Adaptive']], w: px },
    { k: 'colors', l: 'Palette colours', r: [8, 64, 1, 1], w: (g) => px(g) && g.palette === 'adaptive' },
    { k: 'dither', l: 'Photo dither', o: [['bayer', 'Bayer'], ['blue_noise', 'Blue noise'], ['floyd_steinberg', 'Floyd-Steinberg'], ['none', 'None']], w: px },
    { k: 'dither_strength', l: 'Dither strength', r: [0, 100, 5, 100, '%'], w: (g) => px(g) && g.dither !== 'none' },
    { k: 'shadow_gamma', l: 'Photo shadow lift', r: [0.4, 1, 0.05, 1], h: 'Lower brightens shadows more.' },
    { k: 'floor_day', l: 'Photo black level, day', r: [0, 60, 1, 100, '%'], h: 'The darkest a photo gets by day.' },
    { k: 'floor_night', l: 'Photo black level, night', r: [0, 60, 1, 100, '%'] },
    { k: 'landscape_threshold', l: 'Landscape threshold (width ÷ height)', n: [1, 2, 0.05], h: 'Photos wider than this count as landscape.' },
  ]],
];

function GalleryPreview({ k }: { k: string }) {
  const [u, setU] = useState('');
  const [w, setW] = useState(0);
  useEffect(() => {
    let dead = false;
    const t = setTimeout(() => {
      void client.GET('/preview', { params: { query: { scale: 1 } }, parseAs: 'blob' }).then((r) => {
        if (!dead && r.data) setU((o) => { if (o) URL.revokeObjectURL(o); return URL.createObjectURL(r.data as Blob); });
      }).catch(() => {});
    }, 1000);
    return () => { dead = true; clearTimeout(t); };
  }, [k]);
  useEffect(() => () => setU((o) => { if (o) URL.revokeObjectURL(o); return ''; }), []);
  if (!u) return null;
  return <img src={u} alt="Panel preview" onLoad={(e) => setW(e.currentTarget.naturalWidth)} style={{ imageRendering: 'pixelated', width: w ? `${w * 2}px` : undefined, maxWidth: '100%' }} />;
}

function Field({ f, g, setG }: { f: F; g: Gallery; setG: (p: Partial<Gallery>) => void }) {
  const k = f.k;
  const v = (g[k] ?? GDEF[k]) as never as string | number | boolean;
  if (f.r) {
    const m = f.r[3];
    return <Slider label={f.l} unit={f.r[4]} min={f.r[0]} max={f.r[1]} step={f.r[2]} value={+(Number(v) * m).toFixed(2)} onInput={() => {}} onCommit={(x) => setG({ [k]: +(x / m).toFixed(3) })} />;
  }
  if (f.o) return <Select label={f.l} helper={f.h} value={String(v)} onChange={(e) => setG({ [k]: e.currentTarget.value })}>{f.o.map(([x, t]) => <option value={x}>{t}</option>)}</Select>;
  if (f.n) {
    return <TextField label={f.l} helper={f.h} type="number" inputMode="decimal" min={f.n[0]} max={f.n[1]} step={f.n[2]} value={String(v)} onChange={(e) => { const n = Number(e.currentTarget.value); if (e.currentTarget.value.trim() && Number.isFinite(n) && n !== v) setG({ [k]: n }); }} />;
  }
  return <Row label={f.l}><Toggle label={f.l} checked={!!v} onChange={(a) => setG({ [k]: a })} /></Row>;
}

function Connection({ lw, setLw, unit, done }: P & { done: () => void }) {
  const st = useContext(AppCtx);
  const [d, setD] = useState({ base_url: lw.mosaic.base_url, group_id: lw.mosaic.group_id, endpoint_id: lw.mosaic.endpoint_id, key: '', hosts: lw.images.allowed_hosts.join('\n') });
  const [err, setErr] = useState('');
  const [busy, setBusy] = useState(false);
  const set = (k: keyof typeof d) => (e: { currentTarget: { value: string } }) => setD({ ...d, [k]: e.currentTarget.value });
  const save = async (extra: { clear_api_key?: boolean } = {}) => {
    setBusy(true);
    setErr('');
    try {
      const mosaic = { ...lw.mosaic, base_url: d.base_url.trim(), group_id: d.group_id.trim(), endpoint_id: d.endpoint_id.trim(), ...(d.key ? { api_key: d.key } : {}), ...extra };
      const r = await putLw({ mosaic, images: { allowed_hosts: lines(d.hosts) } });
      if (r.data) { setLw(r.data); st.set({ toast: 'Photo source saved' }); done(); }
      else if (r.response.status === 422) setErr((r.error as { message?: string } | undefined)?.message ?? 'Check the Mosaic settings.');
      else setErr(errorText('generic', r.response.status, unit));
    } catch { setErr(errorText('generic', 'network', unit)); }
    setBusy(false);
  };
  return (
    <>
      <TextField label="Mosaic address" value={d.base_url} inputMode="url" spellcheck={false} autocapitalize="none" placeholder="http://mosaic.local:8000" onInput={set('base_url')} helper="Plain http works only on your own network. Empty turns the feed off." />
      <TextField label="Mosaic group" value={d.group_id} spellcheck={false} autocapitalize="none" onInput={set('group_id')} />
      <TextField label="Display name" value={d.endpoint_id} spellcheck={false} autocapitalize="none" onInput={set('endpoint_id')} helper="Letters, digits, - and _." />
      <TextField label="Mosaic API key" type="password" autocomplete="new-password" value={d.key} placeholder={lw.mosaic.has_api_key ? 'Saved' : ''} onInput={set('key')} helper="Stored on the unit and never shown again. Leave blank to keep it." />
      <Textarea class="mono" label="Other image hosts" rows={2} value={d.hosts} error={err} spellcheck={false} autocapitalize="none" onInput={set('hosts')} helper="One per line, up to 8. The Mosaic host is always allowed." />
      <div class="acts">
        <Button kind="primary" busy={busy} onClick={() => void save()}>Save</Button>
        {lw.mosaic.has_api_key && <Button disabled={busy} onClick={() => void save({ clear_api_key: true })}>Remove key</Button>}
      </div>
    </>
  );
}

export function Photos({ lw, setLw, unit, looks = [] }: P & { looks?: Looks }) {
  const st = useContext(AppCtx);
  const { put, err } = useLw(setLw, unit);
  const m = useApp((s) => s.full?.lw_live?.mosaic);
  const [edit, setEdit] = useState(false);
  const g = lw.gallery;
  const setG = (p: Partial<Gallery>) => void put({ gallery: { ...g, ...p } });
  const resetAll = async () => {
    const r = await client.POST('/lw/gallery/reset').catch(() => null);
    if (r?.data) { setLw(r.data); st.set({ toast: 'Photo settings restored' }); } else st.set({ toast: errorText('generic', r ? r.response.status : 'network', unit) });
  };
  return (
    <>
      <PhotoOrder {...{ lw, setLw, unit }} />
      <Group title="Photos">
        {looks.length > 0 && <div class="pad"><Select label="Look" value={g.look ?? 'pixel_art'} onChange={(e) => setG({ look: e.currentTarget.value as Gallery['look'] })}>{looks.map((l) => <option value={l.id}>{l.name}</option>)}</Select></div>}
        <Row label="Photo source" secondary={m?.last_error ?? undefined}><span class="num">{lw.mosaic.base_url ? mosaicText(m) : 'Not set up'}</span></Row>
        <div class="pad">
          <Button onClick={() => setEdit(true)}>Edit connection</Button>
          <div class="lwprev"><GalleryPreview k={JSON.stringify(g)} /></div>
        </div>
        <Sheet open={edit} onClose={() => setEdit(false)} title="Photo source"><Connection {...{ lw, setLw, unit }} done={() => setEdit(false)} /></Sheet>
      </Group>
      {FOLDS.map(([id, title, open, fields]) => (
        <Fold key={id} title={title} open={open} onReset={id === 'advanced' ? undefined : () => setG(Object.fromEntries(fields.map((f) => [f.k, GDEF[f.k]])))}>
          {fields.filter((f) => !f.w || f.w(g)).map((f) => <Field key={f.k} f={f} g={g} setG={setG} />)}
          {id === 'advanced' && <ConfirmInline label="Reset all photo settings" question="Reset every photo setting to its default?" confirmLabel="Reset all" onConfirm={() => void resetAll()} />}
          {err && <p class="errmsg" role="alert">{err}</p>}
        </Fold>
      ))}
    </>
  );
}
