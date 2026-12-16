import { mkdtempSync, writeFileSync } from 'node:fs';
import { randomBytes } from 'node:crypto';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { expect, it } from 'vitest';
// @ts-expect-error plain mjs
import { checkBudget } from '../scripts/budget.mjs';

it('within budget', () => {
  const d = mkdtempSync(join(tmpdir(), 'bud-'));
  writeFileSync(join(d, 'app.js'), 'console.log(1)');
  writeFileSync(join(d, 'app.css'), 'a{b:c}');
  expect(checkBudget(d).ok).toBe(true);
});
it('over budget', () => {
  const d = mkdtempSync(join(tmpdir(), 'bud-'));
  writeFileSync(join(d, 'app.js'), randomBytes(90 * 1024).toString('base64'));
  writeFileSync(join(d, 'app.css'), 'a{b:c}');
  expect(checkBudget(d).ok).toBe(false);
});
