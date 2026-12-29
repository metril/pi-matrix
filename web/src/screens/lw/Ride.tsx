import { Button, Group, TextField } from '../../components/controls';
import { useLw, type LwSettings } from '../../lib/lw';
import { useApp } from '../../lib/store';

export function Ride({ lw, setLw, unit }: { lw: LwSettings; setLw: (v: LwSettings) => void; unit: string }) {
  const { put, err } = useLw(setLw, unit);
  const ftp = lw.ride?.ftp_w ?? 200;
  const est = useApp((s) => s.full?.lw?.est_ftp_w);
  return (
    <Group title="Ride">
      <div class="pad">
        <TextField label="FTP (watts)" type="number" inputMode="numeric" min={50} max={1000} step={1} value={String(ftp)} helper="Functional threshold power. The Ride scene's power zones are fractions of it." onChange={(e) => { const n = Math.round(Number(e.currentTarget.value)); if (e.currentTarget.value.trim() && Number.isFinite(n) && n !== ftp) void put({ ride: { ftp_w: n } }); }} />
        {est != null && (
          <>
            <p class="help">{`Estimated from your last ride: ${est} W (best 20 minutes × 0.95).`}</p>
            {est !== ftp && est >= 50 && est <= 1000 && <Button onClick={() => void put({ ride: { ftp_w: est } })}>{`Use ${est} W`}</Button>}
          </>
        )}
        {err && <p class="errmsg" role="alert">{err}</p>}
      </div>
    </Group>
  );
}
