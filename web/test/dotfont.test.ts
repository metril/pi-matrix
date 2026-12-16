import { expect, it } from 'vitest';
import { GLYPHS, dotPositions } from '../src/lib/dotfont';

it('glyph table', () => {
  for (const c of 'abcdefghijklmnopqrstuvwxyz0123456789-.') {
    expect(GLYPHS[c], c).toHaveLength(5);
    for (const b of GLYPHS[c]) expect(b).toBeLessThan(128);
  }
});
it('positions', () => {
  expect(dotPositions('l').h).toBe(7);
  expect(dotPositions('ab').w).toBe(11);
  expect(dotPositions('a?').w).toBe(9);
});
