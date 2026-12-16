import { IconPlus } from '../icons';
import type { components } from '../schema.d.ts';
import { useOffline } from '../lib/store';

export type Rgb = components['schemas']['Rgb'];

export const PRESETS: [string, string][] = [
  ['#FFFFFF', 'White'], ['#FFB36B', 'Warm white'], ['#FF3B30', 'Red'],
  ['#34C759', 'Green'], ['#0A84FF', 'Blue'], ['#BF5AF2', 'Purple'],
];

export const hexToRgb = (h: string): Rgb => {
  const n = parseInt(h.replace('#', ''), 16);
  return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
};
export const rgbToHex = ({ r, g, b }: Rgb): string =>
  '#' + [r, g, b].map((x) => Math.max(0, Math.min(255, x)).toString(16).padStart(2, '0')).join('').toUpperCase();

export function ColourPicker({ value, onChange, disabled }: { value: Rgb; onChange: (v: Rgb) => void; disabled?: boolean }) {
  const dis = !!disabled || useOffline();
  const hex = rgbToHex(value);
  const preset = PRESETS.some(([c]) => c === hex);
  return (
    <div>
      <div class="sw" role="group" aria-label="Colour">
        {PRESETS.map(([c, n]) => (
          <button key={c} type="button" class="swb" aria-label={n} title={n} aria-pressed={c === hex} disabled={dis} onClick={() => onChange(hexToRgb(c))}>
            <i ref={(el) => el?.style.setProperty('--c', c)} />
          </button>
        ))}
        {!preset && (
          <button type="button" class="swb sel" aria-label={`Custom colour ${hex}`} aria-pressed="true" disabled={dis}>
            <i ref={(el) => el?.style.setProperty('--c', hex)} />
          </button>
        )}
        <label class="swb cust" title="Custom colour">
          <input type="color" value={hex.toLowerCase()} disabled={dis} aria-label={`Custom colour, ${hex}`} onInput={(e) => onChange(hexToRgb((e.currentTarget as HTMLInputElement).value))} />
          <i ref={(el) => el?.style.setProperty('--c', hex)} />
          <span class="plus"><IconPlus /></span>
        </label>
      </div>
      <p class="sec num">{hex}</p>
    </div>
  );
}
