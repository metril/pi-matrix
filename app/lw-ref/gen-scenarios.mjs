// Regenerates the world and event scenarios in scenarios.json (deterministic, idempotent).
// Hand-authored scenarios (ids not starting with "w-", "ev-", "sc-", "np-", "gal-", "printer-", "vacuum-", "ride-" or "ridesum-") are kept as they are.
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
const kept = JSON.parse(fs.readFileSync(file, 'utf8')).scenarios.filter((s) => !/^(w|ev|sc|np|gal|printer|vacuum|ride|ridesum)-/.test(s.id));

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
// sc-*: M4 scenes. Frame t is 6.25 unless noted (sentinel phases: banner <6 s, alert 6-12 s, digest >=12 s of 18 s).
function sc(id, scene, state, t = 6.25, warmup = 0) {
  n++;
  out.push({ id, scene, world: null, t, warmup, seeds: { ev: 3000 + n, amb: 7000 + n }, state, opts: {} });
}
sc('sc-dryer-single', 'dryer', { view: 'single' });
sc('sc-dryer-split', 'dryer', { view: 'split' });
sc('sc-dryer-dissolve', 'dryer', {}, 7.75);
for (const m of [42, 12, 0]) sc(`sc-calendar-min${m}`, 'calendar', { min: m });
sc('sc-air-defaults', 'air', {});
sc('sc-air-outdoor50', 'air', { outdoor: 50 });
sc('sc-air-fan1', 'air', { fan: 1 });
for (const m of ['normal', 'peak', 'outage']) sc(`sc-energy-${m}`, 'energy', { mode: m });
for (const t of [3, 0.1, 8, 15]) sc(`sc-sentinel-t${t}`, 'sentinel', {}, t);
// np-*: S11 now playing (REF procedural album). t picks vinyl phase, marquee offset and progress.
for (const t of [1, 6.25, 41]) sc(`np-t${t}`, 'nowplaying', {}, t);
// gal-*: S12 gallery (REF procedural photos, caption bar dropped by the harness). Warm-up frames set the
// pan phase (phase = warmup * 0.05 s, wraps at 24 s) and the block-resolve state (phase < 0.9 s).
for (const [i, k, w] of [[0, 'f', 100], [0, 'a', 20], [1, 'f', 400], [1, 'a', 300], [2, 'f', 10], [2, 'a', 200]]) {
  sc(`gal-${i}-${k}`, 'gallery', { palette: k === 'a' ? 'adaptive' : 'fixed', photo: i }, 25, w);
}
// printer-*, vacuum-*: S6 printer and S7 vacuum, driven by the pushed fields (temperatures in Celsius).
const PR = { progress: 62, eta: 5400, layer: 192, layers: 310, nozzle: 215, bed: 60 };
sc('printer-62', 'printer', { state: 'printing', ...PR }, 3.1);
sc('printer-f', 'printer', { state: 'printing', ...PR, unit: 'f' }, 7.4);
sc('printer-paused', 'printer', { state: 'paused', ...PR }, 3.1);
sc('printer-prep', 'printer', { state: 'prepare', progress: 0, eta: null, layer: null, layers: null, nozzle: 140, bed: 35, stage: 'Heatbed preheating' }, 2);
sc('printer-done', 'printer', { state: 'finish', progress: 100, eta: 0, layer: 310, layers: 310, nozzle: 30, bed: 28 }, 5);
sc('printer-fail', 'printer', { state: 'failed', progress: 41, eta: null, layer: 127, layers: 310, nozzle: 20, bed: 20, error: 'Filament ran out' }, 5);
const VC = { battery: 76, area: 18, min: 26, progress: 58, room: 'Kitchen' };
sc('vacuum-clean', 'vacuum', { state: 'cleaning', activity: 'segment', ...VC }, 4.5);
sc('vacuum-return', 'vacuum', { state: 'returning', activity: null, ...VC, battery: 41, progress: 100 }, 6);
sc('vacuum-dock', 'vacuum', { state: 'docked', activity: 'emptying', battery: 64, area: 112, min: 74, progress: 100, room: null }, 3);
sc('vacuum-err', 'vacuum', { state: 'error', activity: null, ...VC, error: 'Main brush jammed' }, 8);
// ride-*, ridesum-*: S13 ride HUD and summary, driven by the accumulated fields (speed and distance in metric).
const hist = (base, amp, n = 64) => Array.from({ length: n }, (_, i) => Math.round((base + amp * Math.sin(i * 0.4) + 20 * Math.sin(i * 1.1)) / 5) * 5);
sc('ride-t5', 'ride', { watts: 176, rpm: 90, speed: 32.4, elapsed: 1517, ftp: 200, hist: hist(170, 45), unit: 'c' }, 5);
sc('ride-t41', 'ride', { watts: 196, rpm: 96, speed: 38.6, elapsed: 3725, ftp: 200, hist: hist(190, 40), unit: 'f' }, 41);
sc('ride-dash', 'ride', { watts: null, rpm: null, speed: null, elapsed: null, ftp: 200, hist: [], unit: 'c' }, 8);
sc('ride-max', 'ride', { watts: 1000, rpm: 120, speed: 160.8, elapsed: 359999, ftp: 200, hist: hist(900, 100), unit: 'f' }, 3);
sc('ridesum', 'ridesum', { elapsed: 4260, dist: 33.8, kcal: 712, avg: 189, max: 412, ftp: 200, zones: [180, 640, 1400, 1640, 400], est: 210, unit: 'f' }, 5);
sc('ridesum-noest', 'ridesum', { elapsed: 840, dist: 7.4, kcal: 118, avg: 150, max: 301, ftp: 200, zones: [60, 400, 380, 0, 0], est: null, unit: 'c' }, 5);
sc('ridesum-empty', 'ridesum', { elapsed: null, dist: null, kcal: null, avg: null, max: null, ftp: 200, zones: [0, 0, 0, 0, 0], est: null, unit: 'c' }, 5);
fs.writeFileSync(file, JSON.stringify({ scenarios: [...kept, ...out] }, null, 1) + '\n');
console.log(`${kept.length} kept, ${out.length} generated`);
