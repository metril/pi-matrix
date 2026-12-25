import { useState } from 'preact/hooks';
import { Button, Select } from '../../components/controls';
import { Sheet } from '../../components/Sheet';
import { Thumb } from '../../components/WorldPicker';
import { IconPlay } from '../../icons';
import type { Worlds } from '../../lib/lw';
import { HOLDS, previewBody, SKIES, TODS, type Sky, type Tod, type World } from '../../lib/worlds';

type P = {
  worlds: Worlds;
  world: World | null;
  /** Name of the world being previewed, if a preview is running. */
  showing: string;
  error: string;
  onShow: (body: ReturnType<typeof previewBody>, name: string, hold: number) => void;
  onStop: () => void;
  onClose: () => void;
};

export function PreviewForm({ worlds, world, showing, error, onShow, onStop }: Omit<P, 'world' | 'onClose'> & { world: World }) {
  const [sky, setSky] = useState<Sky | ''>('');
  const [tod, setTod] = useState<Tod | ''>('');
  const [hold, setHold] = useState(60);
  return (
    <>
      <div class="wprev"><Thumb worlds={worlds} world={world} /></div>
      <p class="help">{world.how}</p>
      <Select label="Weather" value={sky} onChange={(e) => setSky(e.currentTarget.value as Sky | '')}>
        <option value="">Current</option>
        {SKIES.map(([v, t]) => <option value={v}>{t}</option>)}
      </Select>
      <Select label="Time of day" value={tod} onChange={(e) => setTod(e.currentTarget.value as Tod | '')}>
        <option value="">Current</option>
        {TODS.map(([v, t]) => <option value={v}>{t}</option>)}
      </Select>
      <Select label="Show for" value={String(hold)} onChange={(e) => setHold(Number(e.currentTarget.value))} helper="Your settings are not changed.">
        {HOLDS.map(([v, t]) => <option value={String(v)}>{t}</option>)}
      </Select>
      <div class="acts">
        <Button kind="primary" icon={<IconPlay size={18} />} onClick={() => onShow(previewBody(world.id, sky, tod, hold), world.name, hold)}>Show on panel</Button>
        {showing && <Button onClick={onStop}>Stop preview</Button>}
      </div>
      {showing && <p class="help" role="status">Showing {showing} on the panel.</p>}
      {error && <p class="errmsg" role="alert">{error}</p>}
    </>
  );
}

export function PreviewSheet({ world, onClose, ...p }: P) {
  return (
    <Sheet open={!!world} onClose={onClose} title={world ? `Preview ${world.name}` : 'Preview'}>
      {world && <PreviewForm key={world.id} world={world} {...p} />}
    </Sheet>
  );
}
