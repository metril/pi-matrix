import { build } from 'esbuild';
import { copyFileSync, mkdirSync } from 'node:fs';
import { checkBudget, JS_MAX, CSS_MAX } from './scripts/budget.mjs';

const out = '../app/assets/web';
mkdirSync(out, { recursive: true });
await build({
  entryPoints: { app: 'src/main.tsx' },
  outdir: out,
  bundle: true,
  minify: true,
  target: 'es2019',
  jsx: 'automatic',
  jsxImportSource: 'preact',
  legalComments: 'none',
  loader: { '.css': 'css' },
});
copyFileSync('src/index.html', `${out}/index.html`);
const b = checkBudget(out);
console.log(`js ${b.js}/${JS_MAX} css ${b.css}/${CSS_MAX}`);
if (!b.ok) process.exit(1);
