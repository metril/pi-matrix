// Regenerates the world and event scenarios in scenarios.json (deterministic, idempotent).
// Hand-authored scenarios (ids not starting with "w-" or "ev-") are kept as they are.
//   node app/lw-ref/gen-scenarios.mjs && node app/lw-ref/render.mjs
// Per world: w-<id>-{day-clear,dusk-cloudy,night-clear,day-rain,night-snow,dusk-storm}, w-<id>-fut
//   (day clear, +3h rain, future wind 25), w-<id>-np (skyline, tide, aurora: night playlist).
// Per event: ev-<world>-<event> with forceEvent, the first tod/wx/wind that satisfies ok(), warm-up
//   round(min(dur/2, 2)/0.05) frames so the capture lands at tt = min(dur/2, 2) s.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { load } from './render.mjs';

const dir = path.dirname(fileURLToPath(import.meta.url));
const file = path.join(dir, 'scenarios.json');
const { lw } = load({ ev: 1, amb: 1 });
const kept = JSON.parse(fs.readFileSync(file, 'utf8')).scenarios.filter((s) => !/^(w|ev)-/.test(s.id));

const out = [];
let n = 0;
function add(id, world, state, warmup) {
  n++;
  out.push({ id, scene: 'world:' + world, world, t: 12.35, warmup, seeds: { ev: 2000 + n, amb: 6000 + n }, state: { world, ...state }, opts: {} });
}

const VARIANTS = [
  ['day-clear', { tod: 'day', wx: 'clear' }],
  ['dusk-cloudy', { tod: 'dusk', wx: 'cloudy' }],
  ['night-clear', { tod: 'night', wx: 'clear' }],
  ['day-rain', { tod: 'day', wx: 'rain' }],
  ['night-snow', { tod: 'night', wx: 'snow' }],
  ['dusk-storm', { tod: 'dusk', wx: 'storm' }],
];
const NP = ['skyline', 'tide', 'aurora'];
const TODS = ['day', 'dusk', 'night'], WXS = ['clear', 'cloudy', 'rain', 'snow', 'storm'];

function stateFor(def) {
  for (const haze of [undefined, 0.5]) for (const wind of [undefined, 25]) for (const tod of TODS) for (const wx of WXS) {
    const st = { tod, wx };
    if (wind !== undefined) st.wind = wind;
    if (haze !== undefined) st.haze = haze;
    const q = lw.evCtx(lw.wnorm(st), { t: 0, dt: 0.05 });
    if (!def.ok || def.ok(q)) return st;
  }
  throw new Error('no state satisfies ok() for ' + def.id);
}

for (const w of lw.WORLD_IDS) {
  for (const [name, st] of VARIANTS) add(`w-${w}-${name}`, w, st, 20);
  add(`w-${w}-fut`, w, { tod: 'day', wx: 'clear', future: 'rain', futureWind: 25 }, 20);
  if (NP.includes(w)) add(`w-${w}-np`, w, { tod: 'night', wx: 'clear', nightPlaylist: true }, 20);
}
for (const w of lw.WORLD_IDS) {
  for (const d of lw.EVD[w] || []) {
    add(`ev-${w}-${d.id}`, w, { ...stateFor(d), forceEvent: d.id }, Math.round(Math.min(d.dur / 2, 2) / 0.05));
  }
}
fs.writeFileSync(file, JSON.stringify({ scenarios: [...kept, ...out] }, null, 1) + '\n');
console.log(`${kept.length} kept, ${out.length} generated`);
