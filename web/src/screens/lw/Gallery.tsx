import { useEffect, useState } from 'preact/hooks';
import { Button, Row, Select, Slider, TextField, Toggle } from '../../components/controls';
import { client } from '../../lib/api';
import { useGallery, type Gallery, type LwSettings } from '../../lib/lw';
import { Fold } from './Fold';

type P = { lw: LwSettings; setLw: (v: LwSettings) => void; unit: string };

const PANEL = [
  ['display_black_l', 'Panel black level', 0, 0.4, 0.01, 0.12],
  ['reflectance', 'Panel reflectance', 0, 0.3, 0.01, 0.05],
  ['peak', 'Panel peak', 0.3, 1, 0.05, 1],
] as const;

const TONE = [
  ['brightness', 'Photo brightness', -0.2, 0.2, 0.01, 0],
  ['contrast', 'Photo contrast', 0.5, 1.5, 0.05, 1],
  ['saturation', 'Photo saturation', 0, 2, 0.05, 1],
  ['warmth', 'Photo warmth', -1, 1, 0.05, 0],
  ['tint', 'Photo tint', -1, 1, 0.05, 0],
  ['sharpen', 'Photo sharpening', 0, 1, 0.05, 0.3],
] as const;

export function GalleryPreview({ k }: { k: string }) {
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

export function Layout({ lw, setLw, unit }: P) {
  const { setG, setN, err } = useGallery(lw, setLw, unit);
  const g = lw.gallery;
  return (
    <Fold title="Gallery: Layout">
      <div class="pad">
        <Select label="Portrait photos" value={g.portrait} onChange={(e) => void setG({ portrait: e.currentTarget.value as 'crop_fit' | 'skip' | 'fit' | 'crop' })} helper="Crop and fit: a square crop over a blurred copy. Skip keeps the last landscape photo.">
          <option value="crop_fit">Crop and fit</option>
          <option value="skip">Skip</option>
          <option value="fit">Fit with bars</option>
          <option value="crop">Wide crop</option>
        </Select>
        <Select label="Portrait crop shape" value={g.portrait_crop_aspect} onChange={(e) => void setG({ portrait_crop_aspect: e.currentTarget.value as Gallery['portrait_crop_aspect'] })} helper="Width over height of the crisp part.">
          <option value="1:1">1:1</option>
          <option value="4:5">4:5</option>
          <option value="3:4">3:4</option>
        </Select>
        <Select label="Landscape photos" value={g.landscape} onChange={(e) => void setG({ landscape: e.currentTarget.value as Gallery['landscape'] })} helper="Crop fills the panel with a 2:1 slice; fit shows the whole photo with bars.">
          <option value="crop">Crop to 2:1</option>
          <option value="fit">Fit whole photo</option>
        </Select>
        <TextField label="Landscape threshold" type="number" inputMode="decimal" step={0.05} min={1} max={2} value={g.landscape_threshold} onChange={(e) => setN('landscape_threshold', e.currentTarget.value)} helper="Photos wider than this (width over height) count as landscape (1 to 2)." />
        <Select label="Crop focus" value={g.focus} onChange={(e) => void setG({ focus: e.currentTarget.value as Gallery['focus'] })} helper="Auto follows the detail in portraits and centres landscapes.">
          <option value="auto">Auto</option>
          <option value="center">Centre</option>
          <option value="top">Top</option>
          <option value="upper_third">Upper third</option>
        </Select>
        <Select label="Bar fill" value={g.bar_fill} onChange={(e) => void setG({ bar_fill: e.currentTarget.value as Gallery['bar_fill'] })}>
          <option value="blur">Blurred copy</option>
          <option value="solid_dominant">Dominant colour</option>
          <option value="black">Black</option>
        </Select>
        <TextField label="Bar darkening" type="number" inputMode="numeric" step={1} min={0} max={80} value={g.bar_darken} onChange={(e) => setN('bar_darken', e.currentTarget.value)} helper="Percent (0 to 80)." />
        <Select label="Photo motion" value={g.motion} onChange={(e) => void setG({ motion: e.currentTarget.value as Gallery['motion'] })} helper="Off keeps the photo still. Follow Mosaic drifts only while Mosaic has Ken Burns on.">
          <option value="off">Off</option>
          <option value="ken_burns">Ken Burns</option>
          <option value="follow_mosaic">Follow Mosaic</option>
        </Select>
        <TextField label="Motion speed" type="number" inputMode="decimal" step={0.05} min={0.25} max={4} value={g.motion_speed} onChange={(e) => setN('motion_speed', e.currentTarget.value)} helper="0.25 to 4." />
        <TextField label="Minimum hold" type="number" inputMode="numeric" step={1} min={0} max={3600} value={g.min_hold_s} onChange={(e) => setN('min_hold_s', e.currentTarget.value)} helper="Seconds a photo stays up; a sooner Mosaic switch keeps it. 0 follows Mosaic exactly." />
        {err && <p class="errmsg" role="alert">{err}</p>}
      </div>
    </Fold>
  );
}

export function Tone({ lw, setLw, unit }: P) {
  const { setG, setN, err } = useGallery(lw, setLw, unit);
  const g = lw.gallery;
  return (
    <Fold title="Gallery: Colour and tone" open>
      <div class="pad">
        <div class="lwprev"><GalleryPreview k={JSON.stringify(g)} /></div>
        <Select label="Photo style" value={g.style ?? 'pixel_art'} onChange={(e) => void setG({ style: e.currentTarget.value as 'pixel_art' | 'faithful' })} helper="Pixel art uses a palette and dither. Faithful keeps full colour and adapts the tone curve to the panel and room light.">
          <option value="pixel_art">Pixel art</option>
          <option value="faithful">Faithful</option>
        </Select>
        {g.style === 'faithful' ? (
          <>
            <Select label="Tone curve" value={g.tone_map ?? 'mantiuk_simple'} onChange={(e) => void setG({ tone_map: e.currentTarget.value as Gallery['tone_map'] })}>
              <option value="mantiuk_simple">Display-adaptive</option>
              <option value="reinhard">Reinhard</option>
              <option value="aces">ACES</option>
              <option value="hable">Hable</option>
            </Select>
            {PANEL.map(([k, label, min, max, step, def]) => (
              <Slider key={k} label={label} min={min} max={max} step={step} value={g[k] ?? def} onInput={() => {}} onCommit={(v) => setG({ [k]: v })} />
            ))}
          </>
        ) : (
        <Select label="Gallery palette" value={g.palette} onChange={(e) => void setG({ palette: e.currentTarget.value as 'fixed' | 'adaptive' })} helper="Adaptive picks 24 colours from each photo.">
          <option value="fixed">Fixed</option>
          <option value="adaptive">Adaptive</option>
        </Select>
        )}
        {g.style !== 'faithful' && <TextField label="Photo shadow lift" type="number" inputMode="decimal" step={0.05} min={0.4} max={1} value={g.shadow_gamma} onChange={(e) => setN('shadow_gamma', e.currentTarget.value)} helper="Lower brightens shadows more (0.4 to 1)." />}
        {g.style !== 'faithful' && <><TextField label="Photo floor, day" type="number" inputMode="decimal" step={0.01} min={0} max={0.6} value={g.floor_day} onChange={(e) => setN('floor_day', e.currentTarget.value)} helper="Darkest level of a photo by day (0 to 0.6)." />
        <TextField label="Photo floor, night" type="number" inputMode="decimal" step={0.01} min={0} max={0.6} value={g.floor_night} onChange={(e) => setN('floor_night', e.currentTarget.value)} /></>}
        <Row label="Photo auto contrast"><Toggle label="Photo auto contrast" checked={g.auto_levels} onChange={(a) => void setG({ auto_levels: a })} /></Row>
        <Slider label="Auto contrast strength" min={0} max={1} step={0.05} value={g.auto_levels_strength ?? 1} onInput={() => {}} onCommit={(v) => setG({ auto_levels_strength: v })} />
        {TONE.map(([k, label, min, max, step, def]) => (
          <Slider key={k} label={label} min={min} max={max} step={step} value={g[k] ?? def} onInput={() => {}} onCommit={(v) => setG({ [k]: v })} />
        ))}
        <Slider label="Highlight roll-off" min={0} max={1} step={0.05} value={g.highlight_rolloff ?? 0} onInput={() => {}} onCommit={(v) => setG({ highlight_rolloff: v })} />
        {err && <p class="errmsg" role="alert">{err}</p>}
      </div>
    </Fold>
  );
}

export function Advanced({ lw, setLw, unit }: P) {
  const { setG, setN, reset, err } = useGallery(lw, setLw, unit);
  const [busy, setBusy] = useState(false);
  const g = lw.gallery;
  return (
    <Fold title="Gallery: Advanced">
      <div class="pad">
        {g.style !== 'faithful' && (
          <>
            <Select label="Pixel-art downscale" value={g.downscale ?? 'area'} onChange={(e) => void setG({ downscale: e.currentTarget.value as 'area' | 'feature' })} helper="Keep thin features preserves fine lines that an average washes out.">
              <option value="area">Area</option>
              <option value="feature">Keep thin features</option>
            </Select>
            <Slider label="Palette colours" min={8} max={64} step={1} value={g.colors ?? 24} onInput={() => {}} onCommit={(v) => setG({ colors: v })} />
            <Select label="Gallery dither" value={g.dither} onChange={(e) => void setG({ dither: e.currentTarget.value as Gallery['dither'] })}>
              <option value="bayer">Bayer</option>
              <option value="blue_noise">Blue noise</option>
              <option value="floyd_steinberg">Floyd-Steinberg</option>
              <option value="none">None</option>
            </Select>
            <TextField label="Dither strength" type="number" inputMode="decimal" step={0.05} min={0} max={1} value={g.dither_strength} onChange={(e) => setN('dither_strength', e.currentTarget.value)} helper="0 to 1." />
          </>
        )}
        {err && <p class="errmsg" role="alert">{err}</p>}
        <div class="acts"><Button disabled={busy} onClick={() => { setBusy(true); void reset().finally(() => setBusy(false)); }}>Reset gallery defaults</Button></div>
      </div>
    </Fold>
  );
}
