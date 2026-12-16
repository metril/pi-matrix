import { expect, test } from 'vitest';
import { render } from 'preact-render-to-string';
import { DotName } from '../src/components/DotName';

test.each(['pi-matrix', 'a-very-long-unit-name'])('DotName svg scales: class and viewBox for %s', (name) => {
  const out = render(<DotName text={name} pitch={4} />);
  expect(out).toMatch(/<svg[^>]*class="dotname"/);
  expect(out).toMatch(/viewBox="0 0 \d+ \d+"/);
});
