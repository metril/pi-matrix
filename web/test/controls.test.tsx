import { expect, test } from 'vitest';
import { render } from 'preact-render-to-string';
import { Slider, TextField, Toggle } from '../src/components/controls';
import { hexToRgb, rgbToHex } from '../src/components/ColourPicker';
import { cleanCode } from '../src/components/CodeInput';
import { QuotaBar } from '../src/components/misc';

test('cleanCode', () => {
  expect(cleanCode('4a8 2-9')).toBe('4829');
  expect(cleanCode('12345678')).toBe('123456');
});

test('hex round trip', () => {
  expect(hexToRgb('#FFB36B')).toEqual({ r: 255, g: 179, b: 107 });
  expect(rgbToHex({ r: 255, g: 179, b: 107 }).toUpperCase()).toBe('#FFB36B');
});

test('QuotaBar levels', () => {
  expect(render(<QuotaBar used={90} total={100} label="x" />)).toContain('warn');
  expect(render(<QuotaBar used={96} total={100} label="x" />)).toContain('danger');
  expect(render(<QuotaBar used={50} total={100} label="x" />)).not.toMatch(/warn|danger/);
});

test('Toggle is a switch', () => {
  expect(render(<Toggle checked onChange={() => {}} label="Power" />)).toContain('role="switch"');
});

test('disabled Slider shows reason', () => {
  const h = render(<Slider value={5} min={1} max={100} onInput={() => {}} onCommit={() => {}} disabled reason="Panels are off" label="Brightness" />);
  expect(h).toContain('Panels are off');
});

test('Toggle and Slider link reason via aria-describedby', () => {
  const t = render(<Toggle checked={false} onChange={() => {}} label="Power" disabled reason="Why" />);
  expect(t).toMatch(/aria-describedby="([^"]+)"[\s\S]*id="\1"/);
  const s = render(<Slider value={5} min={1} max={100} onInput={() => {}} onCommit={() => {}} disabled reason="Why" label="B" />);
  expect(s).toMatch(/aria-describedby="([^"]+)"[\s\S]*id="\1"/);
});

test('the show/hide button shares a box with the input, not the label', () => {
  const h = render(<TextField label="Password" end={<button type="button" aria-label="Show password" />} />);
  expect(h).toMatch(/<div class="inwrap"><input[^>]*><button[^>]*aria-label="Show password"[^>]*><\/button><\/div>/);
  expect(h.indexOf('</label>')).toBeLessThan(h.indexOf('class="inwrap"'));
});
