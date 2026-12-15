import { build } from 'esbuild';
import { copyFileSync, mkdirSync } from 'node:fs';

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
