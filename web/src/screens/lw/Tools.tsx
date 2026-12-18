import { useState } from 'preact/hooks';
import { Button, Fold, Select } from '../../components/controls';
import { client } from '../../lib/api';
import type { Cards } from '../../lib/lw';
import type { components } from '../../schema.d.ts';

const MIN = [15, 30, 60, 120, 480];

export function Tools({ cards }: { cards: Cards }) {
  const [card, setCard] = useState('');
  const [min, setMin] = useState(30);
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState('');
  const act = async (body: components['schemas']['LwControlReq'], done: string) => {
    setBusy(true);
    try { const r = await client.POST('/lw/control', { body }); setMsg(r.data ? done : 'Could not do that.'); } catch { setMsg('Could not reach the unit.'); }
    setBusy(false);
  };
  return (
    <Fold title="Tools">
      <Select label="Test card" value={card || cards[0]?.id} onChange={(e) => setCard(e.currentTarget.value)}>{cards.map((c) => <option value={c.id}>{c.title}</option>)}</Select>
      <div class="acts">
        <Button busy={busy} onClick={() => void act({ action: 'test_card', id: card || cards[0]?.id || '' }, 'Test card showing for 60 s.')}>Show test card</Button>
        <Button busy={busy} onClick={() => void act({ action: 'release' }, 'Back to normal.')}>Back to normal</Button>
      </div>
      <Select label="Pause events for" value={String(min)} onChange={(e) => setMin(Number(e.currentTarget.value))}>{MIN.map((m) => <option value={m}>{m < 60 ? `${m} minutes` : `${m / 60} h`}</option>)}</Select>
      <div class="acts">
        <Button busy={busy} onClick={() => void act({ action: 'pause_events', on: true, minutes: min }, 'Events paused.')}>Pause events</Button>
        <Button busy={busy} onClick={() => void act({ action: 'pause_events', on: false }, 'Events resumed.')}>Resume events</Button>
      </div>
      {msg && <p class="help" role="status">{msg}</p>}
    </Fold>
  );
}
