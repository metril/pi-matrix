import { useContext, useState } from 'preact/hooks';
import { Button, Select, TextField } from '../components/controls';
import { ColourPicker } from '../components/ColourPicker';
import { Sheet } from '../components/Sheet';
import { Skeleton } from '../components/misc';
import { buildContent, AppCtx, type Content, type Rgb } from '../lib/store';
import { useLibrary } from '../lib/library';
import { putPanel } from '../lib/panel';
import { href } from '../lib/router';

const KINDS: [Content['type'], string][] = [
  ['playlist', 'Playlist'], ['page', 'Page'], ['text', 'Text'], ['solid', 'Colour'], ['test_pattern', 'Test pattern'], ['blank', 'Blank'],
];
const WHITE: Rgb = { r: 255, g: 255, b: 255 };

function Body({ onClose }: { onClose: () => void }) {
  const st = useContext(AppCtx);
  const cur = st.get().full?.panel.content;
  const lib = useLibrary(['pages', 'playlists']);
  const [kind, setKind] = useState<Content['type']>(cur?.type ?? 'blank');
  const [color, setColor] = useState<Rgb>(cur && 'color' in cur ? cur.color : WHITE);
  const [text, setText] = useState(cur?.type === 'text' ? cur.text : '');
  const [id, setId] = useState(cur && 'id' in cur ? cur.id : '');
  const [busy, setBusy] = useState(false);

  const list = kind === 'page' ? lib.pages : kind === 'playlist' ? lib.playlists : undefined;
  const picking = kind === 'page' || kind === 'playlist';
  const chosen = picking ? (list ?? []).find((x) => x.id === id)?.id ?? list?.[0]?.id ?? '' : '';
  const blocked = picking && !chosen;

  async function show() {
    setBusy(true);
    const ok = await putPanel(st, { content: buildContent(kind, { color, text, id: chosen || id }) });
    setBusy(false);
    if (ok) onClose();
  }

  return (
    <div>
      <div class="pad"><Select label="Content" value={kind} onChange={(e) => setKind(e.currentTarget.value as Content['type'])}>{KINDS.map(([v, t]) => <option value={v}>{t}</option>)}</Select></div>
      <div class="pad">
        {picking && !list && !lib.error && <Skeleton rows={1} />}
        {picking && lib.error && <p class="help">Couldn't load the library. <button type="button" class="btn ghost" onClick={lib.reload}>Retry</button></p>}
        {picking && list && list.length === 0 && (
          <p class="help">{kind === 'page' ? 'No pages yet. ' : 'No playlists yet. '}<a href={href({ name: 'library', tab: kind === 'page' ? 'pages' : 'playlists' })}>{kind === 'page' ? 'Create a page' : 'Create a playlist'}</a></p>
        )}
        {picking && list && list.length > 0 && (
          <Select label={kind === 'page' ? 'Page' : 'Playlist'} value={chosen} onChange={(e) => setId(e.currentTarget.value)}>
            {list.map((x) => <option key={x.id} value={x.id}>{x.name}</option>)}
          </Select>
        )}
        {kind === 'text' && <TextField label="Text" value={text} maxLength={200} onInput={(e) => setText(e.currentTarget.value)} />}
        {(kind === 'text' || kind === 'solid') && <ColourPicker value={color} onChange={setColor} />}
      </div>
      <Button kind="primary" block busy={busy} disabled={blocked} onClick={show}>Show</Button>
    </div>
  );
}

export function ContentSheet({ open, onClose }: { open: boolean; onClose: () => void }) {
  return (
    <Sheet open={open} onClose={onClose} title="Show on the panels">
      {open && <Body onClose={onClose} />}
    </Sheet>
  );
}
