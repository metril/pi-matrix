import { expect, test } from 'vitest';
import { removeRow, type Pic } from '../src/lib/photoorder';

const a: Pic = { kind: 'media', id: 'a', enabled: false };
const m: Pic = { kind: 'mosaic', enabled: true };

test('removing a row keeps the others', () => {
  expect(removeRow([m, a], a)).toEqual([m]);
});

test('removing the only row leaves the default Mosaic row', () => {
  expect(removeRow([a], a)).toEqual([{ kind: 'mosaic', enabled: true }]);
});
