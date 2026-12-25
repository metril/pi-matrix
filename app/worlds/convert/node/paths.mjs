// Where the converter reads and writes. PORT_MOCKUPS and PORT_OUT point it elsewhere for trials.
import fs from 'node:fs'; import path from 'node:path'; import os from 'node:os';
const WORLDS_DIR = path.resolve(import.meta.dirname, '../..');
export const MOCKUPS = path.resolve(process.env.PORT_MOCKUPS || path.join(WORLDS_DIR, 'mockups'));
export const STYLES_DIR = path.resolve(process.env.PORT_OUT || path.join(WORLDS_DIR, 'styles'));
export const TMP = path.resolve(process.env.PORT_TMP || path.join(os.tmpdir(), 'pim-port'));
export const outDir = style => path.join(STYLES_DIR, style, 'src');
/** Styles with generated worlds. */
export const builtStyles = () => fs.existsSync(STYLES_DIR) ? fs.readdirSync(STYLES_DIR).filter(s => fs.existsSync(outDir(s))).sort() : [];
/** [style, id] of every approved world whose mockup is here. */
export function mockupWorlds() {
  const ok = fs.readFileSync(path.join(MOCKUPS, 'approved.txt'), 'utf8').split(/\s+/);
  const list = fs.readdirSync(path.join(MOCKUPS, 'worlds')).filter(f => f.endsWith('.js')).sort().map(f => f.split('.').slice(0, 2)).filter(([, id]) => ok.includes(id));
  // Torii Shore has no file of its own: it lives in the woodblock style
  if (fs.existsSync(path.join(MOCKUPS, 'styles/woodblock.js'))) list.push(['woodblock', 'toriishore']);
  return list;
}
