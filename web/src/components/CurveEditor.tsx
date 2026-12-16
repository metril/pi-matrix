import { useEffect, useRef, useState } from 'preact/hooks';
import { addInWidestGap, addPoint, curveError, interp, MAX_PTS, MIN_PTS, movePoint, removePoint, X, Y, type CurvePoint } from '../lib/curve';
import { fmtPct, fmtTemp, TS } from '../lib/format';

const W = 400, H = 200, L = 34, R = 390, T = 12, B = 170;
const px = (t: number) => L + ((t - X[0]) / (X[1] - X[0])) * (R - L);
const py = (p: number) => B - ((p - Y[0]) / (Y[1] - Y[0])) * (B - T);
const GT = [20, 30, 40, 50, 60, 70, 80];
const GP = [0, 25, 50, 75, 100];

type P = { curve: CurvePoint[]; onChange: (c: CurvePoint[]) => void; tempC?: number | null; actualPct?: number };

export function CurveEditor({ curve, onChange, tempC, actualPct }: P) {
  const svg = useRef<SVGSVGElement>(null);
  const press = useRef<ReturnType<typeof setTimeout>>(undefined);
  const drag = useRef(-1);
  const [err, setErr] = useState<string | null>(null);
  const [sel, setSel] = useState<number | null>(null);
  const last = useRef(curve);
  const emit = (n: CurvePoint[]) => { last.current = n; onChange(n); };
  // A curve replaced from outside (reload, preset) invalidates the selection.
  useEffect(() => { if (curve !== last.current) { last.current = curve; setSel(null); } }, [curve]);
  const start = useRef<[number, number]>([0, 0]);

  const toData = (e: PointerEvent): [number, number] => {
    const r = svg.current!.getBoundingClientRect();
    const x = ((e.clientX - r.left) / r.width) * W, y = ((e.clientY - r.top) / r.height) * H;
    return [X[0] + ((x - L) / (R - L)) * (X[1] - X[0]), Y[0] + ((B - y) / (B - T)) * (Y[1] - Y[0])];
  };
  const stop = () => { clearTimeout(press.current); drag.current = -1; };
  const moved = (e: PointerEvent) => Math.hypot(e.clientX - start.current[0], e.clientY - start.current[1]) > 6;

  const key = (i: number, e: KeyboardEvent) => {
    const c = curve[i];
    let next: CurvePoint[] | null = null;
    if (e.key === 'ArrowLeft') next = movePoint(curve, i, c.temp_c - 1, c.percent);
    else if (e.key === 'ArrowRight') next = movePoint(curve, i, c.temp_c + 1, c.percent);
    else if (e.key === 'ArrowUp') next = movePoint(curve, i, c.temp_c, c.percent + 10);
    else if (e.key === 'ArrowDown') next = movePoint(curve, i, c.temp_c, c.percent - 10);
    else if (e.key === 'Delete' || e.key === '-') {
      next = removePoint(curve, i);
      if (next !== curve) setSel(null);
      if (next !== curve) requestAnimationFrame(() => (svg.current?.querySelectorAll<SVGElement>('.cp')[Math.min(i, next!.length - 1)])?.focus());
    }
    else if (e.key === '+' || e.key === '=') {
      const j = i < curve.length - 1 ? i : i - 1;
      const t = Math.round((curve[j].temp_c + curve[j + 1].temp_c) / 2);
      next = addPoint(curve, t, interp(curve, t));
    }
    if (next) { e.preventDefault(); if (next !== curve) { emit(next); setErr(null); } }
  };

  const canAdd = curve.length < MAX_PTS && addInWidestGap(curve) !== curve;
  const canRemove = curve.length > MIN_PTS;
  const sel1 = sel != null && sel < curve.length ? sel : null;
  const add = () => {
    const next = addInWidestGap(curve);
    if (next === curve) return;
    const t = next.find((q, j) => curve[j]?.temp_c !== q.temp_c)!.temp_c;
    emit(next); setErr(null); setSel(next.findIndex((q) => q.temp_c === t));
  };
  const remove = (i: number) => {
    const next = removePoint(curve, i);
    if (next === curve) return;
    emit(next); setErr(null); setSel(null);
  };

  const cell = (i: number, k: 'temp_c' | 'percent', e: Event) => {
    const el = e.currentTarget as HTMLInputElement;
    const next = curve.map((q, j) => (j === i ? { ...q, [k]: Number(el.value) } : q));
    const m = el.value === '' ? 'Enter a number.' : curveError(next);
    if (m) { setErr(m); el.value = String(curve[i][k]); } else { setErr(null); emit(next); }
  };

  const pts = curve.map((q) => `${px(q.temp_c)},${py(q.percent)}`).join(' ');
  const hasT = tempC != null && tempC >= X[0] && tempC <= X[1];
  return (
    <div class="curve">
      <svg
        ref={svg}
        viewBox={`0 0 ${W} ${H}`}
        class="curvesvg"
        role="group"
        aria-label="Fan curve: speed by temperature"
        onPointerMove={(e) => {
          if (drag.current < 0) return;
          if (!moved(e)) return;
          clearTimeout(press.current);
          const [t, p] = toData(e);
          const next = movePoint(curve, drag.current, t, p);
          if (next !== curve) emit(next);
        }}
        onPointerUp={stop}
        onPointerCancel={stop}
      >
        {GT.map((t) => (
          <g key={t}>
            <line class="cg" x1={px(t)} x2={px(t)} y1={T} y2={B} />
            <text class="ct" x={px(t)} y={B + 16} text-anchor="middle">{t}</text>
          </g>
        ))}
        {GP.map((p) => (
          <g key={p}>
            <line class="cg" x1={L} x2={R} y1={py(p)} y2={py(p)} />
            <text class="ct" x={L - 6} y={py(p) + 4} text-anchor="end">{p}</text>
          </g>
        ))}
        <text class="ct" x={(L + R) / 2} y={H - 2} text-anchor="middle">°C</text>
        <rect
          class="cbg"
          x={L} y={T} width={R - L} height={B - T}
          fill="transparent"
          onPointerDown={(e) => { start.current = [e.clientX, e.clientY]; }}
          onPointerUp={(e) => {
            if (moved(e)) return;
            const [t, p] = toData(e);
            const next = addPoint(curve, t, p);
            if (next !== curve) { emit(next); setErr(null); }
          }}
        />
        <polyline class="cl" points={pts} fill="none" />
        {hasT && (
          <g>
            <line class="cnow" x1={px(tempC)} x2={px(tempC)} y1={T} y2={B} stroke-dasharray="4 4" />
            <circle class="cdot" cx={px(tempC)} cy={py(interp(curve, tempC))} r="5" />
            <text class="ct" x={px(tempC) > R - 80 ? px(tempC) - 6 : px(tempC) + 6} y={T + 10} text-anchor={px(tempC) > R - 80 ? 'end' : 'start'}>
              {fmtTemp(tempC)}{actualPct != null ? `, ${fmtPct(actualPct)}` : ''}
            </text>
          </g>
        )}
        {curve.map((q, i) => (
          <g
            key={i}
            class={sel1 === i ? 'cp sel' : 'cp'}
            onFocus={() => setSel(i)}
            role="slider"
            tabIndex={0}
            aria-label={`Point ${i + 1} of ${curve.length}`}
            aria-valuemin={X[0]}
            aria-valuemax={X[1]}
            aria-valuenow={q.temp_c}
            aria-valuetext={`${q.temp_c}${TS}°C, ${q.percent}${TS}%`}
            onKeyDown={(e) => key(i, e)}
            onTouchStart={(e) => e.preventDefault()}
            onContextMenu={(e) => { e.preventDefault(); stop(); remove(i); }}
            onPointerDown={(e) => {
              e.stopPropagation();
              if (e.button > 0) return;
              setSel(i);
              start.current = [e.clientX, e.clientY];
              (e.target as Element).setPointerCapture?.(e.pointerId);
              drag.current = i;
              clearTimeout(press.current);
              press.current = setTimeout(() => { drag.current = -1; const n = removePoint(curve, i); if (n !== curve) { emit(n); setSel(null); } }, 700);
            }}
          >
            <circle cx={px(q.temp_c)} cy={py(q.percent)} r="22" fill="transparent" />
            <circle class="cpd" cx={px(q.temp_c)} cy={py(q.percent)} r="10" />
          </g>
        ))}
      </svg>
      <div class="curvebar">
        <button type="button" class="btn" disabled={!canAdd} onClick={add}>Add point</button>
        <button type="button" class="btn" disabled={!canRemove || sel1 == null} onClick={() => sel1 != null && remove(sel1)}>Remove point</button>
      </div>
      <p class="help">Tap the chart to add a point (up to {MAX_PTS}). Tap a point to select it, then use Remove point (at least {MIN_PTS}). Right-click or hold a point to remove it too.</p>
      <details class="disc">
        <summary>Edit as numbers</summary>
        <table class="ctab">
          <thead><tr><th>Temperature (°C)</th><th>Speed (%)</th><th /></tr></thead>
          <tbody>
            {curve.map((q, i) => (
              <tr key={`${i}-${q.temp_c}-${q.percent}`}>
                <td><input class="inp num" type="number" aria-label={`Point ${i + 1} temperature`} min={X[0]} max={X[1]} step="1" value={q.temp_c} onChange={(e) => cell(i, 'temp_c', e)} /></td>
                <td><input class="inp num" type="number" aria-label={`Point ${i + 1} speed`} min={Y[0]} max={Y[1]} step="10" value={q.percent} onChange={(e) => cell(i, 'percent', e)} /></td>
                <td><button type="button" class="btn ghost" aria-label={`Remove point ${i + 1}`} disabled={!canRemove} onClick={() => remove(i)}>✕</button></td>
              </tr>
            ))}
          </tbody>
        </table>
        <button type="button" class="btn" disabled={!canAdd} onClick={add}>Add row</button>
        {err && <p class="errmsg" role="alert">{err}</p>}
      </details>
    </div>
  );
}
