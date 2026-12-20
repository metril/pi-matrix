import { readFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';
import { fileURLToPath } from 'node:url';

export const JS_MAX = 73728; // 72 KiB gzip
export const CSS_MAX = 8192;
const gz = (f) => gzipSync(readFileSync(f), { level: 9 }).length;

export function checkBudget(dir) {
  const js = gz(`${dir}/app.js`);
  const css = gz(`${dir}/app.css`);
  return { js, css, ok: js <= JS_MAX && css <= CSS_MAX };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const r = checkBudget(process.argv[2] ?? '../app/assets/web');
  console.log(`js ${r.js}/${JS_MAX} css ${r.css}/${CSS_MAX}`);
  if (!r.ok) process.exit(1);
}
