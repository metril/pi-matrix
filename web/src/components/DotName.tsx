import { dotPositions } from '../lib/dotfont';

export function DotName({ text, pitch, hue }: { text: string; pitch: 3 | 4 | 6; hue?: string }) {
  const { w, h, dots } = dotPositions(text);
  const r = pitch * 0.4;
  return (
    <svg
      class="dotname"
      role="img"
      aria-label={text}
      width={w * pitch}
      height={h * pitch}
      viewBox={`0 0 ${w * pitch} ${h * pitch}`}
      style={{ fill: hue ?? 'var(--hue)' }}
    >
      {dots.map(([x, y]) => (
        <circle key={`${x},${y}`} cx={x * pitch + pitch / 2} cy={y * pitch + pitch / 2} r={r} />
      ))}
    </svg>
  );
}
