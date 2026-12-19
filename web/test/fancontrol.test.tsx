import { expect, test } from 'vitest';
import { render } from 'preact-render-to-string';
import { FanControl } from '../src/components/FanControl';

const curve = [{ temp_c: 40, percent: 30 }, { temp_c: 70, percent: 100 }];
const html = (s: Record<string, unknown>) => render(<FanControl n={1} settings={{ curve, ...s } as never} onSave={async () => true} />);

test('auto mode shows the hysteresis field with the unit value or the 2 degC default', () => {
  const h = html({ mode: { mode: 'auto' }, hysteresis_c: 5 });
  expect(h).toContain('Hysteresis (°C)');
  expect(h).toMatch(/value="5"/);
  expect(html({ mode: { mode: 'auto' } })).toMatch(/value="2"/);
});

test('manual mode hides it', () => {
  expect(html({ mode: { mode: 'manual', percent: 50 } })).not.toContain('Hysteresis');
});
