// Builds the combined simulator: lw-ref reference + shared registration + style files (all in one closure).
import fs from 'node:fs'; import path from 'node:path'; import vm from 'node:vm'; import { fileURLToPath } from 'node:url';
export const DIR = path.dirname(fileURLToPath(import.meta.url));
export const REF = path.resolve(DIR, '../../lw-ref');
const REG = `
var W3LIST = [];
var W3 = { add: function (w) {
  var old = -1; for (var i = 0; i < W3LIST.length; i++) if (W3LIST[i].id === w.id) old = i;
  if (worlds[w.id] && !(W3.redo && old >= 0)) throw new Error('duplicate world id ' + w.id);
  if (old >= 0) delete SOFT_DIM[w.id];
  worlds[w.id] = { name: w.name, how: w.how, draw: w.draw }; EVD[w.id] = w.ev || []; if (w.softDim) SOFT_DIM[w.id] = 1;
  W3LIST[old >= 0 ? old : W3LIST.length] = ({ id: w.id, name: w.name, how: w.how, style: W3.style, events: EVD[w.id].map(function (e) { return e.id; }) });
  scenes['world:' + w.id] = { nice: 5, draw: function (c) { var o = wnorm(c.s); o.page = c.s.page || (o.wx === 'clear' || o.wx === 'cloudy' ? null : o.wx); worldFrame(c, o, w.id); if (c.s.overlay) drawOverlay(c, o, w.id); }, strip: function () { return sampleRows(38, 44); } };
} };
/* the twelve named scenes and the simulator state each one stands for */
W3.skies = { clear: { wx: 'clear', wind: 7 }, partly: { wx: 'clear', wind: 7 }, windy: { wx: 'clear', wind: 28 }, cloudy: { wx: 'cloudy', wind: 7 }, fog: { wx: 'cloudy', wind: 3 }, rain: { wx: 'rain', wind: 7 }, downpour: { wx: 'rain', wind: 12 }, hail: { wx: 'rain', wind: 14 }, sleet: { wx: 'snow', wind: 12 }, snow: { wx: 'snow', wind: 7 }, lightning: { wx: 'storm', wind: 14 }, storm: { wx: 'storm', wind: 30 } };
for (var sk in W3.skies) W3.skies[sk].page = sk;
`;
export const STYLES = ['woodblock', 'cycled', 'painted', 'papercut', 'inside', 'journeys', 'space', 'tiny'];
/* worlds/<style>.<id>.js redraws one world: it runs inside its style's closure (all its helpers in scope) but in a scope of its own.
   A tool that names a world on its command line loads only that world's file; otherwise every one listed in approved.txt is loaded. */
export const approved = () => fs.readFileSync(path.join(DIR, 'approved.txt'), 'utf8').split(/\s+/).filter(Boolean);
function redone(s) {
  const all = fs.readdirSync(path.join(DIR, 'worlds')).filter(f => f.startsWith(s + '.') && f.endsWith('.js')).map(f => f.split('.')[1]);
  const named = all.filter(id => process.argv.slice(2).some(a => a.split(',').includes(id)));
  return (named.length ? named : all.filter(id => approved().includes(id))).map(id => `W3.redo = true;\n(function () {\n${fs.readFileSync(path.join(DIR, 'worlds', s + '.' + id + '.js'), 'utf8')}\n})();\nW3.redo = false;`).join('\n');
}
export function source(only) {
  let src = fs.readFileSync(path.join(REF, 'matrix-sim.js'), 'utf8');
  let at = src.lastIndexOf('root.PM = {'); if (at < 0) throw new Error('PM marker missing');
  let add = REG + fs.readFileSync(path.join(DIR, 'stormcloud/front.js'), 'utf8');
  for (const s of only ? [only] : STYLES) {
    const f = path.join(DIR, 'styles', s + '.js'); if (!fs.existsSync(f)) continue; // a style whose worlds are not converted yet
    add += `\nW3.style = ${JSON.stringify(s)};\n(function () {\n${fs.readFileSync(f, 'utf8')}\n${redone(s)}\n})();\n`;
  }
  /* a world may lower the brightness floor for its own frame by setting WFLOOR (0..1) while drawing; it is reset every frame. Lets a sky fade to true black. */
  const fp = 'floorPass(root.PM ? root.PM.floor : 0.22, sc);'; if (src.split(fp).length !== 2) throw new Error('floor marker');
  src = src.replace(fp, 'floorPass(Math.min(root.PM ? root.PM.floor : 0.22, WFLOOR), sc);').replace('function renderFrame(sc, ctx) {', 'var WFLOOR = 1;\nfunction renderFrame(sc, ctx) {\n  WFLOOR = 1;');
  at = src.lastIndexOf('root.PM = {');
  return (src.slice(0, at) + add + '\nroot.W3LIST = W3LIST; root.W3 = W3;\n' + src.slice(at)).replace("root.PM = {", "root.PM = { _fb: function () { return fb; },");
}
export function load(only) {
  const ctx = vm.createContext({ console, crypto: { getRandomValues: (a) => globalThis.crypto.getRandomValues(a) } });
  vm.runInContext(source(only), ctx, { filename: 'worlds3-combined.js' });
  return { PM: vm.runInContext('this.PM', ctx), list: vm.runInContext('this.W3LIST', ctx), W3: vm.runInContext('this.W3', ctx) };
}
export const FLOOR = { day: 0.5, dusk: 0.36, night: 0.22 };
