// Living Window parity harness. `node app/lw-ref/render.mjs` regenerates fixtures/, goldens.json (deterministic).
// `--check` additionally renders every scenario twice and fails if outputs differ.
//
// scenarios.json: { "scenarios": [ Scenario... ] }, Scenario:
//   id      string, also the fixture basename: fixtures/<id>.png and fixtures/<id>.strip.json
//   scene   REF scene name (PM.scenes key): "fonts" | "night" | "washer" | "weather"
//   world   world id (also copied into state.world by the author), or null for non-world scenes
//   t       final frame time in seconds (c.t of the captured frame)
//   warmup  N: before the captured frame, N frames are rendered with the same `st` object at
//           t-(N-i)*0.05 for i=0..N-1 (dt is always 0.05), then the captured frame at t. N=0 means a single frame.
//   seeds   { ev, amb } mulberry32 seeds of the two streams (see seq.mjs / rng.rs Seq):
//           ev  = crypto.getRandomValues source (REF rU/rR/rI/rE, Rust Rand::u() = (x+1)/2^32),
//           amb = Math.random (Rust Rand::frac() = x/2^32). Both start at index 0 and are consumed across warm-up + capture.
//   state   REF `state` object (c.s) passed unchanged on every frame
//   opts    REF `opts` object (c.opts), usually {}
// fixtures/<id>.png: 128x64 RGB fb of the captured frame after lint+floor, before bright.
// fixtures/<id>.strip.json: { draws: { ev, amb }, strip: [[r,g,b] x46] }; draws = u32 values consumed
//   from each stream over the whole scenario (warm-up included). ev counts values actually used (not the 512 prefetch).
// goldens.json: { floor: [{rgb,lm,out}], measure: [{font,str,scale,w}] }; out = packed 0xRRGGBB from floorColor.
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';
import { Seq } from './seq.mjs';
import { encodePng } from './png.mjs';

const dir = path.dirname(fileURLToPath(import.meta.url));
const SRC = fs.readFileSync(path.join(dir, 'matrix-sim.js'), 'utf8');
const TAIL = "})(typeof window !== 'undefined' ? window : this);";
const at = SRC.lastIndexOf(TAIL);
if (at < 0) throw new Error('REF tail not found');
const INJECT =
  'root.__LW={MOTE_SRC:MOTE_SRC,GLYPH_SRC:GLYPH_SRC,SLAB_G:SLAB_G,FONTS:FONTS,P:P,MASTER:MASTER,PROG:PROG,floorColor:floorColor,toLab:toLab,measure:measure,cri:function(){return CRI;},EVD:EVD,WORLD_IDS:WORLD_IDS,wnorm:wnorm,evCtx:evCtx};\n';
const CODE = SRC.slice(0, at) + INJECT + SRC.slice(at);

export function load(seeds) {
  const ev = new Seq(seeds.ev), amb = new Seq(seeds.amb);
  let fills = 0;
  const sandbox = {
    crypto: { getRandomValues(a) { fills++; for (let i = 0; i < a.length; i++) a[i] = ev.next(); return a; } },
  };
  const ctx = vm.createContext(sandbox);
  vm.runInContext('Math.random = function () { return __amb() / 4294967296; };', Object.assign(ctx, { __amb: () => amb.next() }));
  vm.runInContext(CODE, ctx, { filename: 'matrix-sim.js' });
  const PM = vm.runInContext('this.PM', ctx);
  PM.floor = 0.22;
  const lw = vm.runInContext('this.__LW', ctx);
  const evDraws = () => (fills === 0 ? 0 : fills * 512 - (512 - lw.cri()));
  return { PM, lw, ev, amb, evDraws };
}

function renderScenario(sc) {
  const { PM, evDraws, amb } = load(sc.seeds);
  const st = {}, N = sc.warmup | 0;
  for (let i = 0; i < N; i++) PM._render(sc.scene, sc.t - (N - i) * 0.05, sc.state, st, sc.opts);
  const r = PM._render(sc.scene, sc.t, sc.state, st, sc.opts);
  return {
    png: encodePng(r.fb, 128, 64),
    strip: JSON.stringify({ draws: { ev: evDraws(), amb: amb.n }, strip: Array.from(r.strip, (c) => Array.from(c)) }) + '\n',
  };
}

function goldens() {
  const { lw } = load({ ev: 1, amb: 1 });
  const rs = new Seq(77), floor = [];
  const pick = (m) => rs.next() % m;
  for (let i = 0; i < 200; i++) {
    const hi = i >= 150 ? 256 : i >= 100 ? 151 : 80;
    const rgb = [pick(hi), pick(hi), pick(hi)];
    if (i < 6) rgb.fill(0), (rgb[i % 3] = i < 3 ? 1 : 255);
    const lm = i % 4 === 0 ? 0.3 : 0.22;
    floor.push({ rgb, lm, out: lw.floorColor(rgb[0], rgb[1], rgb[2], lm) });
  }
  const strs = [
    ['mote', 'ABCDEFGHIJKLMNOPQRSTUVWXYZ', 1], ['mote', '0123456789 :.-/%°+', 1], ['mote', 'H14', 1], ['mote', '32.4 KM/H', 1],
    ['glyph', 'The quick brown fox', 1], ['glyph', 'jumps over 0123456789', 1], ['glyph', 'Autosoak 30', 1], ['glyph', 'Detecting', 1],
    ['slab', '0123456789', 1], ['slab', '12:%°WMH-', 1], ['slab', '23:10', 2], ['mote', 'RAIN 3PM', 1], ['glyph', 'Cottons Medium', 1],
  ];
  const measure = strs.map(([font, str, scale]) => ({ font, str, scale, w: lw.measure(font, str, scale) }));
  return { floor, measure };
}

function main() {
  const check = process.argv.includes('--check');
  const { scenarios } = JSON.parse(fs.readFileSync(path.join(dir, 'scenarios.json'), 'utf8'));
  const fx = path.join(dir, 'fixtures');
  fs.mkdirSync(fx, { recursive: true });
  const keep = new Set();
  for (const sc of scenarios) {
    const a = renderScenario(sc);
    if (check) {
      const b = renderScenario(sc);
      if (!a.png.equals(b.png) || a.strip !== b.strip) throw new Error('non-deterministic: ' + sc.id);
    }
    fs.writeFileSync(path.join(fx, sc.id + '.png'), a.png);
    fs.writeFileSync(path.join(fx, sc.id + '.strip.json'), a.strip);
    keep.add(sc.id + '.png').add(sc.id + '.strip.json');
  }
  for (const f of fs.readdirSync(fx)) if (!keep.has(f)) fs.unlinkSync(path.join(fx, f));
  fs.writeFileSync(path.join(dir, 'goldens.json'), JSON.stringify(goldens(), null, 1) + '\n');
  console.log(scenarios.length + ' scenarios');
}
if (process.argv[1] && fs.realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) main();
