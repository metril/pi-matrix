/* Night Flight: beside the port wing of a jet, looking out and a little back. The wing comes in from the lower left, its engine hangs in front of it, the red-lamped winglet stands at the horizon. Nobody to be seen.
   The plane keeps still in the picture; the world outside leans and heaves when we bank. We fly to the right, so everything passes to the left.
   Outside is built in depth slices, each with its own speed: LAND (a round of 5000 units, over two minutes): farmland with a river, cities | snow mountains | long lake | sea with islands and ships | big city with airport.
   Above it CLOUD, a deck with canyons whose cover grows and shrinks with the weather, 4000 units round.
   Light: by day the sun stands in the picture, at dusk it has set behind us (wing and cloud tops burn, the earth's shadow rises ahead), at night the moon.
   clear land and sea, a far jet draws a trail | partly cloud islands, we plunge through one | windy torn cirrus, bouncing wing | cloudy under a grey roof beside another airliner
   fog grey-out with the lamps pulsing, a tear shows the ground | rain low, drops run back over the glass | downpour on approach over flooded land, slats out, landing light
   hail balls hop over the wing | sleet ice grows on the edges and breaks off | snow white country, flakes lit by the strobe | lightning a lit thunderhead we steer around | storm heaving wing, dark cloud walls, a lit gap */
(function (Math) {
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function hsh(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function sm(q) { q = clamp(q, 0, 1); return q * q * (3 - 2 * q); }
function mix(a, b, t) { if (typeof a === 'string') a = C(a); if (typeof b === 'string') b = C(b); return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
function wrap(v, n) { v = v % n; return v < 0 ? v + n : v; }
function n1(x, s) { var i = Math.floor(x), f = x - i; f = f * f * (3 - 2 * f); return lerp(hsh(i + s * 131), hsh(i + 1 + s * 131), f); }
/* value noise, m cells round the world */
var PR = null;
function pn(x, z, m, sd) {
  var i, a, b, c, d, xi = Math.floor(x), zi = Math.floor(z), fx = x - xi, fz = z - zi, x1; if (!PR) { PR = new Float64Array(4096); for (i = 0; i < 4096; i++) PR[i] = hsh(i * 1.37 + 5); }
  fx = fx * fx * (3 - 2 * fx); fz = fz * fz * (3 - 2 * fz); xi = wrap(xi, m); x1 = xi + 1 === m ? 0 : xi + 1;
  a = PR[(xi * 57 + zi * 269 + sd * 911) & 4095]; b = PR[(x1 * 57 + zi * 269 + sd * 911) & 4095]; c = PR[(xi * 57 + zi * 269 + 269 + sd * 911) & 4095]; d = PR[(x1 * 57 + zi * 269 + 269 + sd * 911) & 4095];
  return lerp(lerp(a, b, fx), lerp(c, d, fx), fz);
}

/* ---------- the twelve skies: day, dusk, night ---------- */
/* s sky top, middle, horizon; c cloud lit, half, shade, deep; a light on the land; w light on the wing: lit, shade
   H height over the land, K height over the cloud, T cover (0 none .. 1 closed), A height of the cloud, z haze, v speed, b bank, x flex, e bounce, l wing lamp, u sun, m moon, r roof of cloud */
var SC = {
  clear: { s: [['#1458c0', '#4ca4ec', '#d4f0f8'], ['#285498', '#f0a4b0', '#7484b4'], ['#0a164c', '#1c388c', '#5c8cd0']], c: [['#ffffff', '#cce0fa', '#a0c0ec', '#7898d4'], ['#ffc48c', '#e88c88', '#8c6cac', '#54508c'], ['#9cb4e8', '#6c88c8', '#40589c', '#283c78']], a: ['#ffffff', '#a48cb4', '#50689c'], w: [['#ffffff', '#a4b8dc'], ['#ffb468', '#7c5c98'], ['#8ca4dc', '#3c4c8c']], H: 100, K: 62, T: 0.12, A: 14, z: 0.1, v: 34, b: 1.6, x: 0.12, e: 0.12, l: [0, 0.25, 0.5], u: 1, m: 0, r: 0 },
  partly: { s: [['#1c6cd4', '#64b8f4', '#e4f6f8'], ['#34689c', '#ffd4a0', '#b48cb8'], ['#101c50', '#2c4c94', '#7ca0d4']], c: [['#ffffff', '#cadef8', '#98b8ec', '#6c88cc'], ['#ffc078', '#f08474', '#9860a4', '#54428c'], ['#dce8fc', '#90aadc', '#4c68ac', '#283c80']], a: ['#fcffff', '#9c84b8', '#48609c'], w: [['#ffffff', '#a0b4dc'], ['#ffa85c', '#7c5490'], ['#b0c4f0', '#40549c']], H: 100, K: 54, T: 0.5, A: 38, z: 0.08, v: 34, b: 2, x: 0.18, e: 0.2, l: [0, 0.25, 0.35], u: 1, m: 1, r: 0 },
  windy: { s: [['#0c64c4', '#38a4e4', '#b8ecf0'], ['#642858', '#e85c54', '#ffc468'], ['#081c44', '#145070', '#4ca89c']], c: [['#ffffff', '#d4f0fc', '#94c8ec', '#64a4d8'], ['#ffd880', '#f47c58', '#a43c68', '#5c2c60'], ['#b4e4e0', '#64a8b8', '#347090', '#1c4068']], a: ['#f8ffff', '#b0689c', '#507498'], w: [['#ffffff', '#94b8d8'], ['#ff9c54', '#883c68'], ['#a4c8e4', '#345888']], H: 84, K: 50, T: 0.3, A: 18, z: 0.03, v: 48, b: 3.4, x: 0.6, e: 1.1, l: [0, 0.25, 0.3], u: 0.95, m: 0, r: 0 },
  cloudy: { s: [['#94a4b8', '#b4c0cc', '#e4e4e0'], ['#5c6484', '#988ca4', '#f0bc98'], ['#303c58', '#4c5c7c', '#8c9cb0']], c: [['#f0f0f4', '#d4dae2', '#b0bac8', '#909cb0'], ['#dcb0a4', '#ac90a4', '#7c7090', '#585474'], ['#98a8bc', '#6c7c98', '#4c5c7c', '#34425c']], a: ['#d4dce0', '#9088a0', '#546488'], w: [['#ecf0f4', '#98a4b8'], ['#e4ac98', '#706888'], ['#98a4c0', '#445070']], H: 84, K: 52, T: 0.3, A: 16, z: 0.1, v: 30, b: 1.2, x: 0.12, e: 0.12, l: [0, 0.5, 0.75], u: 0, m: 0, r: 0.75 },
  fog: { s: [['#ccd8e0', '#dce4e8', '#f0f0ec'], ['#b494a4', '#dcb0a8', '#f8d4ac'], ['#3c5070', '#587090', '#84a0b4']], c: [['#f8f8f4', '#e4eaec', '#ccd6dc', '#b4c4d0'], ['#fcd4b0', '#d49c9c', '#986c94', '#745c84'], ['#9cb4c4', '#6c88a4', '#506c8c', '#3c5474']], a: ['#d8e4e8', '#b498a4', '#647c98'], w: [['#f0f4f4', '#a8b8c8'], ['#fcc49c', '#84647c'], ['#8ca4bc', '#486080']], H: 80, K: 42, T: 0.3, A: 12, z: 0.5, v: 26, b: 0.6, x: 0.06, e: 0.1, l: [0.4, 0.8, 1], u: 0, m: 0, r: 0.4 },
  rain: { s: [['#4c6c98', '#7090b8', '#a8c0d8'], ['#2c3c78', '#5464a0', '#b0a0c8'], ['#141e50', '#28407c', '#5474ac']], c: [['#c4d4e8', '#98b0d0', '#7490b8', '#587499'], ['#a890c0', '#7c74b0', '#545894', '#3c4078'], ['#7088bc', '#4c6498', '#344878', '#22305c']], a: ['#a4bcdc', '#6c78b0', '#4c64a4'], w: [['#c8d8ec', '#7088ac'], ['#a094c4', '#4c5088'], ['#7488c0', '#344478']], H: 64, K: 40, T: 0.34, A: 14, z: 0.2, v: 30, b: 1.8, x: 0.2, e: 0.35, l: [0.5, 1, 1], u: 0, m: 0, r: 1 },
  downpour: { s: [['#6c8c94', '#88a8ac', '#b8d0c8'], ['#284c5c', '#4c7c84', '#a4c0a4'], ['#10343c', '#245858', '#549484']], c: [['#c8dcd8', '#a0bcbc', '#7c9ca0', '#608088'], ['#88b0a8', '#608c8c', '#446c74', '#30505c'], ['#64a094', '#407874', '#2c585c', '#1c4048']], a: ['#b0d0c8', '#6c9c9c', '#4c8080'], w: [['#d0e0dc', '#7898a0'], ['#b0b8b8', '#4c687c'], ['#88b0bc', '#2c5468']], H: 48, K: 34, T: 0.22, A: 12, z: 0.26, v: 24, b: 1.4, x: 0.25, e: 0.4, l: [0.6, 1, 1], u: 0, m: 0, r: 1 },
  hail: { s: [['#3c78b8', '#8cd0f0', '#fcfce0'], ['#30507c', '#88b8a8', '#fcec9c'], ['#102c5c', '#2c6498', '#84c0dc']], c: [['#ffffff', '#d4e8f4', '#98bcd8', '#688cb4'], ['#fcf0b4', '#c8c0a0', '#808c98', '#4c5c7c'], ['#c0dcf0', '#7ca4c8', '#4c74a0', '#2c4c78']], a: ['#f0fcff', '#a0a49c', '#6094b4'], w: [['#fcffff', '#94b0cc'], ['#fcdc94', '#60708c'], ['#a8d0ec', '#3c6490']], H: 72, K: 44, T: 0.5, A: 26, z: 0.04, v: 34, b: 2.2, x: 0.35, e: 0.6, l: [0, 0.4, 0.5], u: 0, m: 0, r: 0.4 },
  sleet: { s: [['#7c8498', '#a0a4b4', '#d4ccc8'], ['#545068', '#847c98', '#d4b0b4'], ['#242c44', '#444e68', '#78869c']], c: [['#d8d8e0', '#b4b8c8', '#9498ac', '#787c94'], ['#c4a4b4', '#9484a0', '#6c6484', '#504c6c'], ['#8490a8', '#5c6884', '#444e6c', '#303850']], a: ['#c0c4d0', '#887ca0', '#606c90'], w: [['#d8dce8', '#8088a4'], ['#c8a4b4', '#605c80'], ['#8894b4', '#3c4868']], H: 62, K: 40, T: 0.5, A: 14, z: 0.24, v: 28, b: 1.6, x: 0.25, e: 0.45, l: [0.55, 1, 1], u: 0, m: 0, r: 1 },
  snow: { s: [['#98b0dc', '#c0d0ec', '#f8f0ec'], ['#3458ac', '#7c98dc', '#d8dcf8'], ['#1c2c6c', '#3c58a4', '#94acdc']], c: [['#ffffff', '#e8eefc', '#c4d2f0', '#a4b6e0'], ['#ccdcfc', '#94aae4', '#6880c4', '#4c60a4'], ['#a4bcec', '#7088c8', '#4c64a4', '#34488c']], a: ['#f0f4ff', '#94a8e0', '#6c84c8'], w: [['#f8fcff', '#a0b0d8'], ['#b8c8f8', '#5468ac'], ['#98b0e8', '#405498']], H: 58, K: 40, T: 0.4, A: 14, z: 0.14, v: 26, b: 1.2, x: 0.12, e: 0.2, l: [0.3, 0.9, 0.9], u: 0, m: 0, r: 0.7 },
  lightning: { s: [['#2c60d0', '#70b0f8', '#f0f8fc'], ['#3c2860', '#a05080', '#ffb47c'], ['#1a1854', '#4c4498', '#b8a0e0']], c: [['#ffffff', '#e0e8fc', '#b0c0f0', '#8894d8'], ['#fcac84', '#c46c84', '#744c8c', '#44346c'], ['#b0a4ec', '#786cc4', '#4c4490', '#302c68']], a: ['#ecf4ff', '#8c68a4', '#5c5ca0'], w: [['#fcfcff', '#a0acdc'], ['#f8a07c', '#6c4880'], ['#a49ce4', '#444088']], H: 100, K: 60, T: 0.36, A: 18, z: 0.05, v: 28, b: 1.6, x: 0.1, e: 0.1, l: [0, 0.3, 0.4], u: 0, m: 0, r: 0 },
  storm: { s: [['#3c5060', '#64808c', '#e4e494'], ['#241c3c', '#5c4868', '#fca850'], ['#0c2030', '#20485c', '#74b4b0']], c: [['#a4b8bc', '#748c98', '#506878', '#3c505f'], ['#b4848c', '#785c7c', '#4c4060', '#30284c'], ['#6ca4a8', '#40707c', '#28505f', '#183444']], a: ['#94acb0', '#8074a0', '#487c88'], w: [['#c4d0cc', '#64788c'], ['#dc9880', '#54446c'], ['#94b0c4', '#304c68']], H: 80, K: 44, T: 0.64, A: 26, z: 0.08, v: 48, b: 7, x: 1.1, e: 2.2, l: [0.55, 0.9, 1], u: 0, m: 0, r: 1 }
};
var PN = Object.keys(SC), IX = {}, LST = [], HOUR = { day: 0, dusk: 1, night: 2 };
PN.forEach(function (n, i) { var e = SC[n], j, a = []; IX[n] = i; for (j = 0; j < 3; j++) a.push(e.s[j].concat(e.c[j], [e.a[j]], e.w[j]).map(function (q) { q = C(q); return [q[0] + 1e-7, q[1] + 1e-7, q[2] + 1e-7]; })); LST.push({ p: a, e: e }); });
/* where each picture opens over the land */
var OPEN = { clear: [3700, 1250, 4080], partly: [300, 2650, 700], windy: [2750, 4200, 1700], cloudy: [3000, 4150, 200], fog: [4100, 300, 4200], rain: [4150, 50, 4180], downpour: [200, 4180, 250], hail: [2500, 3700, 3500], sleet: [450, 1900, 4350], snow: [1100, 2000, 700], lightning: [3300, 2900, 3900], storm: [3600, 1100, 4100] };

/* ---------- the outside is painted on a taller sheet, then leaned ---------- */
var BH = 90, MG = 13, HY = 23, HW = HY + MG, wb = new Float32Array(W * BH * 3), WM = new Uint8Array(W * BH), TL = new Int16Array(W);
function wp(x, y, c, a) { if (x < 0 || y < 0 || x >= W || y >= BH) return; var p = (y * W + x) * 3; if (a >= 1) { wb[p] = c[0]; wb[p + 1] = c[1]; wb[p + 2] = c[2]; } else if (a > 0) { wb[p] += (c[0] - wb[p]) * a; wb[p + 1] += (c[1] - wb[p + 1]) * a; wb[p + 2] += (c[2] - wb[p + 2]) * a; } }
function wh(x, y, w, c, a) { x = Math.round(x); for (var i = 0; i < w; i++) wp(x + i, y, c, a); }
function wglow(cx, cy, r, c, a) { if (a < 0.02) return; var i, j, d, p; cx = Math.round(cx); cy = Math.round(cy); for (j = -r; j <= r; j++) for (i = -r; i <= r; i++) { d = Math.sqrt(i * i + j * j) / r; if (d >= 1 || cx + i < 0 || cx + i >= W || cy + j < 0 || cy + j >= BH) continue; p = ((cy + j) * W + cx + i) * 3; d = a * (1 - d) * (1 - d); wb[p] += (c[0] - wb[p]) * d; wb[p + 1] += (c[1] - wb[p + 1]) * d; wb[p + 2] += (c[2] - wb[p + 2]) * d; } }
function blit() { var x, y, p, q, d; for (x = 0; x < W; x++) { d = MG - TL[x]; p = x * 3; q = (d * W + x) * 3; for (y = 0; y < H; y++, p += W * 3, q += W * 3) { fb[p] = wb[q] + 0.5; fb[p + 1] = wb[q + 1] + 0.5; fb[p + 2] = wb[q + 2] + 0.5; } } }

/* ---------- land ---------- */
/* paints: colour, share of snow, share of flood */
var PT = [['#000000', 0, 0], ['#9cd890', 0.96, 0.6], ['#74c494', 0.92, 0.95], ['#c0e498', 0.96, 0.5], ['#f4e09c', 0.9, 0.9], ['#fcf0bc', 0.97, 0], ['#a8d8a0', 0.94, 0.6], ['#84cca4', 0.93, 0.8], ['#d4e8a4', 0.96, 0.7], ['#4c9c80', 0.35, 0], ['#3c84d8', 0, 0], ['#54a4e4', 0, 0], ['#90dce4', 0.1, 0], ['#fff4d0', 0.85, 0.2], ['#84c094', 0.95, 0], ['#a4acc8', 0.8, 0], ['#7484b4', 0.45, 0], ['#ffffff', 1, 0], ['#a8c0ec', 0.2, 0], ['#e4d4d0', 0.75, 0], ['#d49c94', 0.8, 0], ['#fcf0e4', 0.4, 0], ['#94a0b4', 0.5, 0.1], ['#fcfcfc', 0.3, 0], ['#fcfcfc', 0, 0], ['#60ac8c', 0.7, 0]];
var G = { wood: 9, deep: 10, wat: 11, shal: 12, sand: 13, alp: 14, rl: 15, rs: 16, sn: 17, ss: 18, blk: 19, rf: 20, str: 21, run: 22, rlt: 23, ship: 24, sh: 25 };
var RL = 5000, CL = 4000, LS = null, CS = null, CITY = [[430, 290, 100], [860, 480, 130], [4340, 270, 170], [4760, 560, 120], [2330, 620, 70], [90, 640, 60], [2560, 250, 46], [1120, 330, 44], [4080, 700, 80], [660, 190, 40], [250, 480, 50], [1010, 900, 120], [2420, 460, 46], [3030, 330, 34], [3560, 250, 30], [4560, 380, 60], [4950, 230, 50], [600, 1000, 130], [4500, 1100, 150], [2380, 1100, 110], [3400, 800, 70]], SHIPS = [[2900, 240], [3130, 420], [3320, 205], [3480, 330], [3640, 520], [3780, 250], [2780, 640]];
function seaAt(X, Z) { var a = sm((X - 2560) / 260) * sm((4010 - X) / 200) * 1.5 - 0.62, f = X > 3900 || X < 500 ? sm((Z - 900) / 700) * 1.2 * (X > 3900 ? 1 : sm((500 - X) / 300)) - 0.5 : -1; a = Math.max(a, f) + 0.55 * (pn(X / RL * 34, Z / 210, 34, 3) - 0.5) + 0.26 * (pn(X / RL * 110, Z / 70, 110, 4) - 0.5); if (X > 2750 && X < 3850) a -= 2.1 * Math.max(0, pn(X / RL * 26, Z / 240, 26, 9) - 0.66) * 3; return a; }
/* the range: some thirty faceted peaks, lit on the right, larger towards the middle */
var PK = [], PF = 0; (function () { var i, z = 118, x; for (i = 0; i < 46; i++) { z = 118 * Math.pow(1.071, i); x = 1230 + hsh(i * 5.31) * 900; PK.push([x, z, (46 + 34 * hsh(i * 2.7)) * (1 + z / 900), (26 + 30 * hsh(i * 7.9)) * (1 - 0.3 * Math.abs(x - 1700) / 500) * (1 + z / 2600), 0.3 * (hsh(i * 3.3) - 0.5)]); } })();
function peak(X, Z) { var i, p, a, b, h = 0, q; PF = 0; X += 5 * (pn(X / RL * 200, Z / 26, 200, 5) - 0.5); for (i = 0; i < PK.length; i++) { p = PK[i]; a = (X - p[0] + (Z - p[1]) * p[4]) / p[2]; b = (Z - p[1]) / (p[2] * 0.8); if (a < -1.2 || a > 1.2 || b < -1.2 || b > 1.2) continue; q = p[3] * (1.04 - Math.max(Math.abs(a) * 0.8 + Math.abs(b) * 0.4, Math.abs(b) * 0.85 + Math.abs(a) * 0.3)); if (q > h) { h = q; PF = a > 0.03 + 0.12 * Math.sin(b * 9 + i) ? 1 : 0; } } return h; }
function rivZ(X) { return 300 + 85 * Math.sin(X / RL * TAU * 9) + 46 * Math.sin(X / RL * TAU * 23 + 1) + 14 * Math.sin(X / RL * TAU * 57); }
function build() {
  var i, j, n, s, Z, X, m, h, st, e, r, a, z2, k, u, w, c, hm, hq, P;
  LS = []; for (i = 1; i <= 112; i += i < 54 ? 1 : 2) {
    s = i / 100; n = Math.round(RL * s); Z = 84 / s; P = { s: s, n: n, m: new Uint8Array(n), h: new Uint8Array(n), hi: 0 }; hq = 0;
    for (j = n - 1; j >= -2; j--) {
      X = wrap(j / n * RL, RL); h = X > 1100 && X < 2280 ? peak(X, Z) : 0;
      if (j >= 0) { m = matAt(X, Z, s, h, PF); P.m[j] = m; P.h[j] = Math.round(h * 4); if (h * s > 0.8) P.hi = 1; } hq = h;
    }
    LS.push(P);
  }
  CS = []; for (i = 1; i <= 60; i++) { s = i / 56; n = Math.round(CL * s); Z = 84 / s; st = new Float32Array(n + 1); for (j = 0; j < n; j++) { u = j / n; r = clamp(s * 7, 0, 1); a = clamp(s * 2.6 - 0.1, 0, 1); st[j] = 0.55 * pn(u * 15, Z / 250, 15, 21) + 0.33 * (r * pn(u * 41, Z / 92, 41, 22) + (1 - r) * 0.5) + 0.06 * (a * pn(u * 90, Z / 40, 90, 23) + (1 - a) * 0.5) + 0.03; } st[n] = st[0]; CS.push({ s: s, n: n, c: st }); }
}
function matAt(X, Z, s, h, hq) {
  var g = seaAt(X, Z), i, c, dx, dz, r, a, k, iz, w, u;
  if (g > 0) { for (i = 0; i < SHIPS.length; i++) { c = SHIPS[i]; if (Math.abs(X - c[0]) < 1.6 / s && Math.abs(Z - c[1]) < 0.5 * Z * Z / 8400) return G.ship; } return g < 0.05 ? G.shal : g < 0.2 + 0.12 * pn(X / RL * 60, Z / 50, 60, 7) ? G.wat : G.deep; }
  if (g > -0.045) return G.sand;
  /* mountains */
  if (h > 2) { k = hq; a = h + 5 * (pn(X / RL * 160, Z / 60, 160, 11) - 0.5); if (a > 20) return k ? G.sn : G.ss; if (a > 9) return k ? G.rl : G.rs; return k ? G.alp : G.sh; }
  /* the long lake */
  dx = (X - 2330) / 190; dz = (Z - 315 - 26 * Math.sin(X / 46)) / 46; r = dx * dx + dz * dz; if (r < 1) return r > 0.8 ? G.shal : G.wat; if (r < 1.18) return G.sand;
  /* the river, from the mountains round to the sea */
  if (X > 3960 || X < 1250) { u = rivZ(X); w = (rivZ(X + 4) - u) / 4; w = Math.abs(Z - u) / Math.sqrt(1 + w * w); a = 7 + (X > 3960 ? 5 : 0); if (w < Math.max(a, 0.5 * Z * Z / 8400)) return G.wat; }
  /* the airport */
  if (Math.abs(X - 4590) < 150 && Math.abs(Z - 196) < 20) { dz = Math.abs(Z - 196); if (dz < 6) return G.run; if (dz < 11.5) return wrap(X, 15) < 5 ? G.rlt : 1; if (X > 4560 && X < 4650 && dz > 10 && dz < 16 && dz > 12 && Z > 196) return G.blk; return 1; }
  for (i = 0; i < CITY.length; i++) { c = CITY[i]; dx = X - c[0]; dz = Z - c[1]; r = Math.sqrt(dx * dx + dz * dz * 1.4) / c[2] + 0.5 * (pn(X / RL * 120, Z / 40, 120, 14) - 0.5); if (r < 1) { k = 17 + 5 * (i % 3); a = Math.max(18, 1.2 * Z * Z / 8400 * 2.4); u = wrap(X + (i % 2 ? 0.35 : -0.25) * Z, k); if (u < Math.max(3.2, 0.9 / s) || wrap(Z, a) < a * 0.3) return hsh(Math.floor(X / 9) + Math.floor(Z / a) * 37) < 1.15 - r * 0.75 ? G.str : G.blk; return hsh(Math.floor((X) / k) * 3.1 + Math.floor(Z / a) * 7.7) < 0.4 ? G.rf : hsh(Math.floor(X / k) + Math.floor(Z / a) * 3.3) < 0.25 ? G.wood : G.blk; } }
  /* the highway */ a = 415 + 40 * Math.sin(X / RL * TAU * 6); if ((X < 1150 || X > 4020) && Math.abs(Z - a) < 0.45 * Z * Z / 8400) return wrap(X, 24) < 9 ? G.str : 5;
  a = Z > 700 ? pn(X / RL * 34, Math.log(Z) * 4, 34, 12) : 0.6 * pn(X / RL * 60, Z / 90, 60, 12) + 0.4 * pn(X / RL * 190, Z / 30, 190, 13); if (a > 0.63) return G.wood; if (Z > 1500) return a > 0.5 ? 6 : 1;
  iz = Math.floor(Math.log(Z) * 5 + 0.3 * Math.sin(X / RL * TAU * 40)); w = 26 + 0.13 * Z; k = Math.round(RL / w); u = X / RL * k + iz * 0.37 + Z * 0.012; i = wrap(Math.floor(u), k); c = Math.floor(hsh(i * 2.71 + iz * 17.3) * 8) + 1; return c === Math.floor(hsh(wrap(i - 1, k) * 2.71 + iz * 17.3) * 8) + 1 ? c % 8 + 1 : c;
}

/* ---------- light of this frame ---------- */
var D, U, N, S, t, dt, w1, pr, PC, SK, CT, AMB, WL, WS, HL, KC, COV, CAH, HAZ, VEL, BNK, FLX, BNC, LMP, SUN, MOON, ROOF, NLIT, NP = PT.length, LEV = 12, LUT = new Float64Array(LEV * NP * 3), CLT = new Float64Array(61 * 6 * 3), cv, slu, fld, wet, ha, fl, STB, HX = 0, RCH = {}, GX, GA, GC;
function mixw(k) { var r = 1e-9, i; for (i = 0; i < 12; i++) if (w1[i]) r += LST[i].e[k] * w1[i]; return r; }
function colours() {
  var i, j, c, q, p, r, g, b, h = [D, U, N]; PC = []; for (c = 0; c < 10; c++) { r = g = b = 1e-7; for (i = 0; i < 12; i++) if (w1[i]) for (j = 0; j < 3; j++) if (h[j]) { p = LST[i].p[j][c]; q = w1[i] * h[j]; r += p[0] * q; g += p[1] * q; b += p[2] * q; } PC.push([r, g, b]); }
}
function luts() {
  var l, m, p, z, c, w, r, g, b, q, hz = mix(SK[2], SK[1], 0.35), sno = [255, 255, 255], fc = mix(SK[1], SK[2], 0.6), k, tw = [lerp(210, 255, U), 206, 120], x;
  for (l = 0; l < LEV; l++) { z = clamp(HAZ + (1 - HAZ) * 0.92 * Math.pow(1 - l / (LEV - 1), 2.3), 0, 0.97); for (m = 0; m < NP; m++) {
    c = PT[m]; if (!c.v) c.v = C(c[0]); r = c.v[0]; g = c.v[1]; b = c.v[2]; if (cv > 0) { q = cv * c[1]; r += (252 - r) * q; g += (253 - g) * q; b += (255 - b) * q; } if (slu > 0) { q = slu * c[1] * 0.45; r += (226 - r) * q; g += (228 - g) * q; b += (236 - b) * q; }
    r *= AMB[0] / 255; g *= AMB[1] / 255; b *= AMB[2] / 255; if (fld > 0) { q = fld * c[2]; r += (fc[0] - r) * q; g += (fc[1] - g) * q; b += (fc[2] - b) * q; }
    if (m >= G.deep && m <= G.shal) { q = m === G.shal ? 0.1 : 0.3; r += (SK[1][0] - r) * q; g += (SK[1][1] - g) * q; b += (SK[1][2] - b) * q; }
    if (U > 0 && (m === G.sn || m === G.rl)) { q = 0.7 * U * (1 - ROOF); r += (WL[0] - r) * q; g += (WL[1] - g) * q; b += (WL[2] - b) * q; }
    q = m === G.str || m === G.ship ? NLIT : m === G.rlt ? Math.max(NLIT, 0.3) : m === G.blk || m === G.rf ? NLIT * 0.36 : 0; if (q > 0) { x = m === G.rlt || m === G.ship; r += (255 - r) * q; g += ((x ? 250 : 204) - g) * q; b += ((x ? 220 : 116) - b) * q; }
    x = m === G.str || m === G.rlt ? z * 0.65 : z; k = (l * NP + m) * 3; LUT[k] = r + (hz[0] - r) * x; LUT[k + 1] = g + (hz[1] - g) * x; LUT[k + 2] = b + (hz[2] - b) * x;
  } }
  /* cloud: six tones for every slice */
  var T6 = [mix(CT[0], '#ffffff', 0.25 * D), CT[0], CT[1], CT[2], mix(CT[2], CT[3], 0.55), CT[3]]; for (l = 0; l <= 60; l++) { z = clamp(0.85 * Math.pow(1 - l / 60, 5) + HAZ * 0.4, 0, 0.9); for (m = 0; m < 6; m++) { k = (l * 6 + m) * 3; c = T6[m]; CLT[k] = c[0] + (hz[0] - c[0]) * z; CLT[k + 1] = c[1] + (hz[1] - c[1]) * z; CLT[k + 2] = c[2] + (hz[2] - c[2]) * z; } }
}
/* light on the plane: k 0 shade .. 1 lit, L share of lamplight */
function R(col, k, L) { var i = Math.round(clamp(k, 0, 1.25) * 12), j = Math.round((L || 0) * 14), m = RCH[i * 16 + j] || (RCH[i * 16 + j] = {}), e = m[col], q, l; if (e) return e; e = C(col); q = i / 12; l = j / 14 * LMP; return (m[col] = [Math.min(254, e[0] * ((WS[0] + (WL[0] - WS[0]) * q) / 255 + 0.5 * l) + 1e-7), Math.min(254, e[1] * ((WS[1] + (WL[1] - WS[1]) * q) / 255 + 0.34 * l) + 1e-7), Math.min(254, e[2] * ((WS[2] + (WL[2] - WS[2]) * q) / 255 + 0.17 * l) + 1e-7)]); }

/* ---------- sky ---------- */
function sky() {
  var y, x, q, r, g, b, p, c, i; for (y = -MG; y < BH + MG; y++) { q = clamp((y - MG + 2) / (HY + 2), 0, 1); q = Math.round(q * 17) / 17; if (q < 0.62) c = mix(SK[0], SK[1], q / 0.62); else c = mix(SK[1], SK[2], (q - 0.62) / 0.38); r = c[0]; g = c[1]; b = c[2]; for (x = 0; x < W; x++) { i = y - TL[x]; if (i < 0 || i >= BH) continue; p = (i * W + x) * 3; wb[p] = r; wb[p + 1] = g; wb[p + 2] = b; } }
}
var MW = null, STR = []; (function () { for (var i = 0; i < 70; i++) STR.push([Math.floor(hsh(i * 3.7) * 128), Math.floor(hsh(i * 9.1 + 2) * 27), hsh(i * 5.3), hsh(i * 7.7) * 6]); })();
function stars(a) {
  var i, s, x, y, q, c = [220, 232, 255], c2 = [150, 170, 235], c3 = [190, 170, 235], d; if (a < 0.03) return;
  /* the Milky Way: one broad slanting river of light with a dark lane, brightest over the wing tip */
  d = a * w1[0]; if (d > 0.03) { if (!MW) { MW = new Float32Array(W * HW); for (y = 0; y < HW; y++) for (x = 30; x < W; x++) { q = (x - 104 + (y - MG) * 1.5) * 0.55 + 5 * (n1((x - y) / 15, 5) - 0.5); s = 1.05 - Math.abs(q) / 13 + 0.7 * (pn(x / 9, y / 6, 64, 61) - 0.5); if (Math.abs(q + 1.5 - 5 * (n1((x - y) / 10, 8) - 0.5)) < 1.5 * n1((x - y) / 6, 6) + 0.6) s *= 0.45; MW[y * W + x] = s > 0.8 ? 0.62 : s > 0.55 ? 0.42 : s > 0.28 ? 0.22 : s > 0.05 ? 0.09 : 0; } }
    for (y = 0; y < HW; y++) for (x = 30; x < W; x++) { s = MW[y * W + x]; if (s) wp(x, y, s > 0.4 ? c3 : c2, s * d * clamp((HW + 2 - y) / 10, 0, 1)); } }
  for (i = 0; i < 70; i++) { s = STR[i]; if (s[0] < 62 && s[1] < 30 && s[1] > 12 && s[2] < 0.6) continue; q = a * (0.45 + 0.5 * s[2]) * (0.85 + 0.15 * Math.sin(t * (0.5 + s[2]) + s[3])) * (1 - s[1] / 40); wp(s[0], s[1] + 5, c, q); }
}
function orbs() {
  var a = SUN * (D > 0.001 ? 1 : 0), x = Math.round(90 + 56 * Math.max(sm((1 - D) * 1.6), sm(S.rb * 1.4))), y = HW - 15, c, i; if (a > 0.02) { wglow(x, y, 26, [255, 250, 220], 0.55 * a); c = [255, 250, 214]; for (i = -4; i <= 4; i++) wh(x - [4, 4, 4, 3, 2][Math.abs(i)] + (Math.abs(i) === 4 ? 1 : 0), y + i, [9, 9, 9, 7, 3][Math.abs(i)], c, a); }
  /* the moon rises in the earth's shadow at dusk and stands high at night */
  a = U * (w1[0] + w1[1]) + N * w1[1]; if (a > 0.02) { x = 108; y = Math.round(HW + 5 - 10 * a - 8 * N * a); a = 1; wglow(x, y, 18, [220, 226, 255], 0.4 * a); c = mix('#f4f0e4', '#ffd8b8', U); for (i = -3; i <= 3; i++) wh(x - [3, 3, 3, 1][Math.abs(i)], y + i, [7, 7, 7, 3][Math.abs(i)], c, a); wh(x - 1, y - 1, 2, mix(c, SK[1], 0.3), a); wh(x + 1, y + 1, 2, mix(c, SK[1], 0.22), a); }
}
/* aurora far to the north: three hanging folds along the horizon, windy nights only */
function aurora(a) {
  var x, u, b, h, j, g = [120, 255, 190], v = [150, 130, 250], q, k; if (a < 0.02) return;
  for (k = 0; k < 2; k++) for (x = 0; x < W; x++) { u = x + 9 * Math.sin(x / 19 + t * 0.16 + k * 2) + 5 * Math.sin(x / 9 - t * 0.23 + k); b = HW - 5 - k * 4 - 3.5 * Math.sin(x / 27 + k * 1.9 + t * 0.1) ; h = 9 + 7 * n1(u / 6 + k * 40, 31); q = (0.35 + 0.65 * n1(u / 13 + t * 0.12, 33 + k)) * a * (k ? 0.5 : 0.8) * sm((x + 6) / 40); for (j = 0; j < h; j++) wp(x, Math.round(b - j), j > h * 0.62 ? v : g, q * (j < 2 ? 0.55 + 0.2 * j : 1 - j / h) * 0.85); }
}
/* shadows of the clouds on land and water */
function shades() {
  var a = (w1[1] + 0.8 * w1[0] + 0.7 * w1[2] + 0.7 * w1[7] + 0.6 * w1[10]) * (D + 0.5 * N * MOON) * 0.3, y, x, s, e, i, p, T = 0.80 - 0.62 * COV, n; if (a < 0.02) return;
  for (y = HW + 5; y < BH; y++) { s = (y - HW) / HL; i = Math.min(59, Math.max(0, Math.round(s * 56) - 1)); e = CS[i]; n = e.n; i = Math.floor(wrap(S.d + 240, CL) * e.s) % n; for (x = 0, p = y * W * 3; x < W; x++, p += 3) { if (e.c[i] > T) { wb[p] *= 1 - a; wb[p + 1] *= 1 - a * 0.85; wb[p + 2] *= 1 - a * 0.6; } if (++i >= n) i = 0; } }
}
/* the roof of cloud: long uneven streaks, sweeping faster the higher they hang */
var RT = null;
function mkRoof() { var y, x; RT = new Float32Array(512 * HW); for (y = 0; y < HW; y++) for (x = 0; x < 512; x++) RT[y * 512 + x] = 0.62 * pn(x / 512 * 7, y / 4.6, 7, 41) + 0.38 * pn(x / 512 * 19, y / 2.1, 19, 42); }
function roof() {
  var y, x, q, off, i, v, a = ROOF, c1 = mix(SK[0], CT[3], 0.55), c2 = mix(SK[0], CT[1], 0.34), z, row, k, p, c; if (a < 0.02) return;
  for (y = 0; y < HW - 3; y++) { q = HW - y; off = S.d * q / 170 * 1; i = Math.floor(off); row = y * 512; z = a * clamp((q - 3) / 9, 0, 1); for (x = 0; x < W; x++) { v = RT[row + ((x + i) & 511)]; if (v > 0.44 && v < 0.6) continue; c = v < 0.44 ? c1 : c2; k = z * (v < 0.36 || v > 0.68 ? 0.8 : 0.42); p = (y * W + x) * 3; wb[p] += (c[0] - wb[p]) * k; wb[p + 1] += (c[1] - wb[p + 1]) * k; wb[p + 2] += (c[2] - wb[p + 2]) * k; } }
}

/* ---------- land and clouds, slice by slice, far to near ---------- */
function land() {
  var i, e, s, y0, y1, n, off, x, idx, h, m, top, k, p, y, r, g, b, lk, wt, hi, m0, HS = 0.25 * clamp(HL / 96, 0, 1); WM.fill(0);
  for (i = 0; i < LS.length; i++) {
    e = LS[i]; s = e.s; y0 = Math.floor(HW + HL * s); if (y0 >= BH) break; y1 = i + 1 < LS.length ? Math.floor(HW + HL * LS[i + 1].s) : BH; if (y1 > BH) y1 = BH; if (y1 === y0 && !e.hi) continue; n = e.n; idx = Math.floor(wrap(S.d, RL) * s) % n; k = clamp(Math.floor(Math.pow((y0 - HW) / 42, 0.62) * (LEV - 1) + 0.5), 0, LEV - 1) * NP; m0 = -1; hi = e.hi;
    for (x = 0; x < W; x++) { m = e.m[idx]; h = hi ? e.h[idx] : 0; if (++idx >= n) idx = 0; if (m !== m0) { lk = (k + m) * 3; r = LUT[lk]; g = LUT[lk + 1]; b = LUT[lk + 2]; wt = m >= 10 && m <= 12 ? 1 : 0; m0 = m; } top = h ? Math.floor(y0 - h * HS * s) : y0; for (y = top, p = (y * W + x) * 3; y < y1; y++, p += W * 3) { wb[p] = r; wb[p + 1] = g; wb[p + 2] = b; WM[y * W + x] = wt; } }
  }
}
function glitter() {
  var y, x, w, q, a = GA, i, u, x0; if (a > 0.03) for (y = HW + 1; y < BH; y++) { q = y - HW; w = 3 + q * 0.42; for (i = 0; i < 2 + q / 9; i++) { u = hsh(y * 3.3 + i * 7.1); x0 = Math.round(GX + (u - 0.5) * 2 * w + 1.5 * Math.sin(t * (0.6 + u) + y)); u = 2 + Math.floor(hsh(y + i * 5) * (2 + q * 0.14)); for (x = x0; x < x0 + u; x++) if (x >= 0 && x < W && WM[y * W + x]) wp(x, y, GC, a * (0.55 + 0.4 * Math.sin(t * 1.1 + y * 2.1 + i))); } }
  /* whitecaps in the wind */
  a = w1[IX.windy] + 0.8 * w1[IX.storm]; if (a > 0.05) for (i = 0; i < 90; i++) { q = 6 + hsh(i * 2.7) * 44; y = HW + Math.floor(q); x = Math.round(wrap(hsh(i * 7.9) * 150 - S.d * q / HL, 150)) - 10; u = Math.sin(t * 0.9 + i * 2.4); if (u < 0) continue; for (w = 0; w < 1 + q / 13; w++) if (x + w >= 0 && x + w < W && WM[y * W + x + w]) wp(x + w, y, CT[0], a * u * 0.85); }
}
function deck(i0, i1) {
  var i, e, s, n, off, x, f, a, c, st, h, hp, T = 0.80 - 0.62 * COV, y0, yb, top, y, p, tn, k, q, A = CAH, sl, d0, w; if (COV < 0.03) return;
  for (i = i0; i < i1; i++) {
    e = CS[i]; s = e.s; yb = HW + KC * s; y0 = Math.floor(HW + KC * (s + 1 / 56)); if (yb > BH + A * s) break; n = e.n; st = e.c; off = wrap(S.d + 300, CL) * s + W; a = Math.floor(off); f = off - a; a = a % n; c = st[a] + (st[a + 1] - st[a]) * f - T; hp = c > 0 ? cloudH(c, A) : 0; w = Math.max(2, 9 * s);
    for (x = W - 1; x >= 0; x--) {
      if (--a < 0) a = n - 1; c = st[a] + (st[a + 1] - st[a]) * f - T; if (c <= 0) { hp = 0; continue; } h = cloudH(c, A); sl = (h - hp) * s; hp = h;
      q = 2.9 - 1.9 * h / A - clamp(sl * 5, -1.7, 1.6); top = Math.round(yb - h * s); if (top < 0) top = 0; if (y0 > BH) y0 = BH;
      for (y = top, p = (y * W + x) * 3, d0 = 0; y < y0; y++, p += W * 3, d0++) { tn = q + d0 / w; tn = tn < 0 ? 0 : tn > 5 ? 5 : tn | 0; k = (i * 6 + tn) * 3; wb[p] = CLT[k]; wb[p + 1] = CLT[k + 1]; wb[p + 2] = CLT[k + 2]; }
    }
  }
}
function cloudH(c, A) { var e = c * 5.4; if (e > 1) e = 1; e = 1 - e; return A * (0.7 - 0.6 * e * e + 0.3 * Math.min(1, c * 2.6)); }

/* ---------- the far thundercloud: the shared storm front, drawn between the two halves of the cloud deck ---------- */
var SHW = [1e-7, 1e-7, 1e-7];
function front() { SHW[0] = D; SHW[1] = U; SHW[2] = N; HX = 100; STORMF.draw(S.sfr, wb, W, BH, SHW, SK, null, null); }

/* ---------- traffic ---------- */
var jetP = { w: '#fcfcff', g: '#a8b8d4', r: '#e8505c', d: '#4c5c88', y: '#ffd058' };
var FAR = ['rr......', '.wwwwwww', '...gg...', '..g.....'], CO = ['rr........................', 'rrr.......................', '.rrr......................', '.rrrwwwwwwwwwwwwwwwwww....', 'rrwwwwdwdwdwdwdwdwdwwwdw..', '...ggwwwwwwwwwwwwwwwwwwww.', '......gggggwwwwggggggggg..', '.........gwwwgdd..........', '.......wwwg...............', '.....www..................'];
function spr(rows, x, y, lf) { var i, j, q; for (j = 0; j < rows.length; j++) for (i = 0; i < rows[j].length; i++) if ((q = rows[j].charAt(i)) !== '.') wp(x + i, y + j, mix(R(jetP[q], q === 'g' ? 0.3 : 0.95), SK[2], lf), 1); }
/* a far jet, once every half minute; its trail stays, broadens and is carried off */
function jet() {
  var p = S.jt, x, y, i, a, c, age, X = -16 + p * 11; if (p > 26 || S.jw < 0.02) return; c = mix(CT[0], '#ffffff', 0.3); for (i = Math.min(X, W + 12); i > -16; i--) { age = (X - i) / 11; if (age < 0.4) continue; y = HW - 6; a = S.jw * clamp(1.15 - age / 13, 0, 1) * (p > 20 ? (26 - p) / 6 : 1); x = Math.round(i - age * 0.4); wp(x, Math.floor(y), c, a * 0.95); if (age > 3) wp(x, Math.floor(y) - 1, c, a * 0.5 * n1(i / 7, 4)); }
  if (X < W + 8 && S.jw > 0.5) { spr(FAR, Math.round(X), HW - 8, 0.12); if (NLIT > 0.3) wp(Math.round(X) + 3, HW - 6, [255, 90, 80], 1); }
}
function company() {
  if (S.co > 150) return; var x = Math.round(S.co), y = HW - 13 + Math.round(1.4 * Math.sin(t * 0.31)), a; spr(CO, x, y, 0.1); if (NLIT > 0.3) { for (a = 6; a < 20; a += 2) wp(x + a, y + 4, [255, 220, 140], NLIT); wp(x + 5, y + 9, [255, 80, 80], 1); a = Math.pow(Math.max(0, Math.sin(t * 1.9 + 2)), 10); wglow(x + 1, y, 5, [255, 255, 255], a * 0.8); }
}
/* torn cirrus and storm rags at our own height: slanting strips with frayed ends */
function rags(a, dark) {
  var i, x, y, w, h, j, k, u, c, c2, v; if (a < 0.03) return; c = dark ? mix(CT[2], CT[3], 0.5) : CT[0]; c2 = dark ? CT[2] : mix(CT[0], CT[1], 0.6);
  for (i = 0; i < 7; i++) { u = hsh(i * 3.1 + dark * 9); v = 0.5 + 0.9 * hsh(i * 5.7); w = 34 + 40 * u; x = wrap(hsh(i * 7.3) * 300 - S.cl * v * 3.2, 290) - 90; y = HW - 14 + Math.floor(hsh(i * 9.9 + dark) * 30); if (dark) y -= 3; h = dark ? 5 + 5 * u : 2 + 2.6 * u; if (i / 7 > a * 1.2) continue;
    for (k = 0; k < w; k++) { if (x + k < 0 || x + k >= W) continue; u = k / w; j = h * Math.pow(Math.sin(Math.PI * Math.pow(u, 0.62)), 0.8) * (0.55 + 0.6 * n1((k + i * 40) / 5, 9)); v = Math.round(y - k * 0.13 + 1.6 * n1(k / 11 + i, 12)); for (var m = 0; m < j; m++) wp(Math.round(x + k), v + m, m < j * 0.45 ? c2 : c, (dark ? 0.9 : 0.8) * Math.min(1, a * 1.6)); } }
}
/* storm: one dark mass over us, ragged below, higher on the right where the gap is lit */
function mass(a) {
  var x, y, b, d, v, c1 = mix(SK[0], CT[3], 0.6), c2 = mix(CT[3], CT[2], 0.55), c3 = mix(CT[2], CT[1], 0.35), up = (1 - sm(a)) * 40, o = S.d * 0.22; if (a < 0.02) return;
  for (x = 0; x < W; x++) { b = HW - 6 - up - 7 * sm((x - 50) / 60) + 5 * (n1((x + o) / 17, 51) - 0.5) + 4 * (n1((x + o) / 6, 52) - 0.5); for (y = 0; y < b; y++) { d = b - y; v = pn(wrap((x + o) / 21, 64), y / 5 + 4, 64, 53) + (d < 4 ? 0.2 - d * 0.04 : 0); wp(x, y, v > 0.66 ? c3 : v > 0.46 ? c2 : c1, 1); } }
}
/* rain curtains hanging far out under the roof */
function curtains(a) { var i, x, y, X, c; if (a < 0.03) return; c = mix(SK[1], CT[3], 0.5); for (i = 0; i < 3; i++) { X = wrap(i * 97 + 40 - S.d * 0.1, 290) - 60; for (y = HW - 14; y < HW + 5; y++) for (x = 0; x < 24 + i * 7; x++) wp(Math.round(X + x - (y - HW) * 0.5), y, c, a * 0.4 * Math.min(1, x / 5, (24 + i * 7 - x) / 5) * (0.75 + 0.25 * hsh(x + i * 9))); } }
function rainbow() { var a = S.rb, x, y, d, i, B = [[250, 90, 90], [255, 176, 80], [255, 240, 120], [110, 220, 140], [90, 170, 250], [170, 120, 240]]; if (a < 0.02) return; for (y = 0; y < HW + 8; y++) for (x = 60; x < W; x++) { d = Math.sqrt((x - 87.5) * (x - 87.5) + (y - HW - 16) * (y - HW - 16)); i = Math.floor(37 - d); if (i >= 0 && i < 6) wp(x, y, B[i], a * 0.42); } }

/* ---------- in and out of cloud ---------- */
/* S.pl counts the seconds since the wall of cloud came up on the right; its ragged front and back sweep past, inside it streams */
function plunge(front) {
  var p = S.pl, x, y, a, b, c, v, e, c1, c2, c3, q, o; if (p < 0 || p > 7) return; a = 150 - p * 120; b = p > 4.2 ? 150 - (p - 4.2) * 110 : 999; c1 = CT[0]; c2 = mix(CT[1], CT[2], 0.35 * U + 0.1); c3 = mix(mix(CT[1], CT[2], 0.7), CT[3], 0.6 * U); o = Math.floor(t * 46);
  if (!front) { for (y = 0; y < BH; y++) { e = 26 * (n1(y / 9, 61) - 0.5) + 12 * (n1(y / 3.5, 62) - 0.5); for (x = Math.max(0, Math.round(a + e)); x < W && x < b + e; x++) { v = RT[(y % HW) * 512 + ((x + o + (y >> 5) * 90) & 511)]; wp(x, y, x < a + e + 3 ? CT[0] : v > 0.6 ? c1 : v > 0.42 ? c2 : c3, 1); } } }
  else for (y = 0; y < H; y++) { e = 26 * (n1((y + MG) / 9, 61) - 0.5); for (x = Math.max(0, Math.round(a + e)); x < W && x < b + e; x++) { v = RT[(y % HW) * 512 + ((x + o * 2) & 511)]; q = (0.12 + 0.38 * sm(x / 80) + (v > 0.6 ? 0.12 : 0)) * (1 - 0.35 * U); px(x, y, c2, q); } }
}
function greyout(front) {
  var a = w1[IX.fog], y, x, v, q, c1, c2, c3, o, te, u; if (a < 0.02) return; c1 = CT[0]; c2 = mix(CT[1], CT[0], 0.4); c3 = mix(CT[1], CT[2], 0.5); u = wrap(t + 5, 21); te = sm(u / 3) * sm((11 - u) / 3);
  if (!front) for (y = 0; y < BH; y++) { o = Math.floor(t * (9 + (y % HW > 18 ? 5 : 0) + (y > HW ? 9 : 0))); for (x = 0; x < W; x++) { v = RT[(y % HW) * 512 + ((x + o) & 511)]; q = 0.93; if (te > 0) { q -= te * 0.88 * clamp((1.5 - Math.abs(y - HW - 20 + 4 * Math.sin(x / 17) + 9 * (v - 0.5)) / 12 - Math.abs(x - 100 + (y - HW) * 0.4) / 46) * 1.8, 0, 1); } wp(x, y, v > 0.62 ? c1 : v > 0.42 ? c2 : c3, q * sm(a)); } }
  else for (y = 0; y < H; y++) for (x = 0; x < W; x++) { v = RT[(y % HW) * 512 + ((x + Math.floor(t * 34)) & 511)]; q = a * (0.1 + 0.5 * sm((x - 16) / 66) + (v > 0.6 ? 0.1 : 0)); if (x > 82) q *= clamp(1 - (x - 82) / 8, 0, 1); px(x, y, c2, q); }
}

/* ---------- the plane ---------- */
var TH = 0.80, CO1 = Math.cos(TH), SI1 = Math.sin(TH), FO = 78, EN = null, WX0 = 62;
function pj(x, d, h) { var z = -x * SI1 + d * CO1; return [WX0 + FO * (x * CO1 + d * SI1) / z, HY - FO * h / z]; }
function leX(d) { return -3.2 - 0.58 * (d - 1); }
function teX(d) { return d < 6 ? -9.6 - 0.05 * (d - 1) : -9.85 - 0.36 * (d - 6); }
function upH(d) { var q = (d - 1) / 15; return -1.95 + 0.085 * (d - 1) + (0.7 + S.fx) * q * q; }
/* the engine is worked out once, ray by ray: material and the way each spot faces */
function mkEngine() {
  var de = 8.6, he = -2.62, xl = -3.5, LN = 4.0, RR = 1.12, x, y, k, rx, rd, ru, q, X, D1, H1, u, r, rad, hit, z; EN = [];
  for (y = 26; y < 64; y++) for (x = 40; x < 118; x++) {
    q = (x + 0.5 - WX0) / FO; rx = -SI1 + CO1 * q; rd = CO1 + SI1 * q; ru = (HY - y - 0.5) / FO; hit = 0;
    for (k = 5; k < 15; k += 0.02) { X = rx * k; D1 = rd * k - de; H1 = ru * k - he; u = (xl - X) / LN; if (u < 0 || u > 1) continue; rad = Math.sqrt(D1 * D1 + H1 * H1);
      r = RR * (u < 0.1 ? 0.88 + 0.12 * Math.sqrt(1 - (1 - u / 0.1) * (1 - u / 0.1)) : u < 0.4 ? 1 : 1 - 0.42 * Math.pow((u - 0.4) / 0.6, 1.5)); if (rad > r) continue;
      if (u < 0.03 && rad < RR * 0.8) { /* down the intake */ z = (xl - 0.16) / rx; D1 = rd * z - de; H1 = ru * z - he; rad = Math.sqrt(D1 * D1 + H1 * H1) / RR; hit = rad < 0.36 ? 5 : rad < 0.8 ? 4 : 6; EN.push([x, y, hit, 0, D1 / RR, H1 / RR, rad, u]); break; }
      hit = u < 0.12 ? 1 : u > 0.86 ? 7 : u > 0.6 && u < 0.7 ? 3 : 2; EN.push([x, y, hit, u < 0.1 ? 1 - u / 0.1 : 0, D1 / rad, H1 / rad, rad, u]); break; }
  }
}
function engine() {
  var i, e, k, c, dy = Math.round((pj(-5, 8.6, upH(8.6))[1] - S.e0) * 0.8), a, g, L, tw, ic = clamp(S.ice, 0, 1), bx = -TILTN() * 0.035; S.edy = dy;
  /* pylon */
  for (i = 0; i < 9; i++) rect(55 + i, 33 + dy + Math.floor(i * 0.8), 10, 4, R('#3c98a8', 0.35, 0.3));
  for (i = 0; i < EN.length; i++) {
    e = EN[i]; k = e[2]; if (k === 4) { a = Math.atan2(e[5], e[4]) - S.fan; a = Math.cos(a - e[6] * 1.6); c = R(a > 0.7 ? '#a4b4d8' : a > 0.1 ? '#6474a4' : '#4c5888', 0.6, 0.2); }
    else if (k === 5) { c = R(e[5] > 0.05 ? '#a8b8e0' : '#8494c4', 0.8, 0.2); }
    else if (k === 6) c = R(e[4] < 0 ? '#b8c4dc' : '#7484ac', e[5] < 0 ? 0.7 : 0.3, 0.4);
    else { g = 0.36 + 0.62 * e[5] - 0.24 * e[4] + 0.34 * e[3] + bx * e[5]; L = clamp(0.35 - 0.7 * e[4] + 0.2 * e[5], 0, 1); g = Math.round(g * 5) / 5; if (k === 1) c = R(g > 0.75 ? '#ffffff' : '#dce4f0', g + 0.12, L); else if (k === 2) c = R(N > 0.5 ? (g > 0.75 ? '#ffd498' : g > 0.5 ? '#ffb468' : g > 0.25 ? '#f4946c' : '#d47c78') : g > 0.75 ? '#ffd850' : g > 0.5 ? '#ffbc3c' : g > 0.25 ? '#fc9c44' : '#ec7c50', 0.45 + 0.6 * g, Math.max(L, 0.35 - 0.2 * D)); else c = R(k === 3 ? '#2c94a4' : '#9ca4bc', g, L); if (ic > 0.05 && k === 1 && hsh(e[1] * 3.3 + e[0] * 7.1) < ic * 1.3 && e[7] > 0) c = R('#f8fcff', 0.95, L); }
    if (e[1] + dy >= 0) px(e[0], e[1] + dy, c);
  }
  /* a glint walks along the cowl as we lean */
  a = sm(1 - ROOF) * (0.5 + 0.5 * D + 0.4 * U); if (a > 0.1) { g = wrap(t * 0.11 + 0.3, 1.6); for (i = 0; i < EN.length; i++) { e = EN[i]; if (e[2] === 2 && e[5] > 0.5 && e[5] < 0.86 && Math.abs(e[7] - g) < 0.08) px(e[0], e[1] + dy, mix(WL, '#ffffff', 0.5), 0.75 * a); } }
}
function TILTN() { return S.tl; }
var VL = [0, 0.1, 0.27, 0.45, 0.72, 0.9, 1], WY = [], WSX = [], PLO = [];
(function () { for (var i = 0; i < 7; i++) { WY.push(new Float64Array(W)); WSX.push(new Float64Array(W)); } })();
function wingLines() {
  var v, i, d, p, q, x, x0, a, NS = 12, y, s; S.e0 = S.e0 || pj(-5, 8.6, -1.95 + 0.085 * 7.6 + 0.7 * Math.pow(7.6 / 15, 2))[1];
  for (v = 0; v < 7; v++) { WY[v].fill(v ? 99 : 99); WSX[v].fill(0); q = null; for (i = 0; i <= NS; i++) { d = 0.6 + (16 - 0.6) * i / NS; p = pj(lerp(teX(d), leX(d), VL[v]), d, upH(d) + (v === 6 ? -0.06 : 0) - (v === 5 || v === 6 ? 0.1 * S.slat : 0)); p.push(d); if (q) for (x = Math.max(0, Math.ceil(q[0])); x <= p[0] && x < W; x++) { a = (x - q[0]) / (p[0] - q[0]); WY[v][x] = lerp(q[1], p[1], a); WSX[v][x] = lerp(q[2], p[2], a); } q = p; } S['te' + v] = q; }
}
function wing() {
  var x, y, v, y0, y1, d, c, g, tip = Math.floor(S.te6[0]), L, gp, k, w, ds, e, q, sp, ic = clamp(S.ice, 0, 1), n, gl = (0.35 + 0.65 * (D + U)) * (1 - 0.65 * ROOF); gp = 8.5 + 6.5 * Math.sin(t * 0.21 + S.tl * 0.3);
  var CO2 = ['#c8d4e8', '#dce4f0', '#eef2f8', '#fcfcff', '#e8eef8', '#ffffff'];
  for (x = 0; x <= tip; x++) for (v = 0; v < 6; v++) {
    y0 = WY[v][x]; y1 = WY[v + 1][x]; if (y0 > 70) continue; if (y1 > 70) y1 = 66; y0 = Math.round(y0); y1 = Math.round(y1); if (v === 5 && y1 <= y0) y1 = y0 + 1; d = WSX[v][x];
    for (y = y0; y < y1 && y < H; y++) { ds = d + (WSX[v + 1][x] && y1 > y0 ? (WSX[v + 1][x] - d) * (y - y0) / (y1 - y0) : 0); g = [0.42, 0.55, 0.62, 0.72, 0.82, 1][v] - 0.05 * S.tl; e = Math.abs(ds - gp); g += gl * (e < 0.8 ? 0.34 : e < 1.9 ? 0.18 : 0); if (v === 5) g += 0.06; L = clamp(0.95 - ds / 10, 0, 0.75) * (v > 2 ? 1 : 0.6); px(x, y, R(CO2[v], Math.round(g * 7) / 7, L)); }
  }
  /* root fairing at the lower left stays quiet; hinge lines, spoilers, flap tracks */
  ln3(1, 3, 0.96, '#8494b8', 0.4); seg(5.9, 0, 0.27); seg(11.2, 0, 0.1); seg(4, 0.27, 0.45); seg(6.6, 0.27, 0.45); seg(9.4, 0.27, 0.45); seg(12, 0.27, 0.45); ln3(2, 4, 12, '#8494b8', 0.45); ln3(5, 1, 15, '#7484ac', 0.55);
  if (S.spo > 0.03) spoilers(); if (ic > 0.03) iceEdge(ic);
  winglet(tip);
}
function yv(v, d) { return pj(lerp(teX(d), leX(d), v), d, upH(d)); }
function ln3(v, d0, d1, col, k) { var x, c = R(col, k, 0.3), y; for (x = 0; x < 80; x++) { y = WY[v][x]; if (y < 70 && WSX[v][x] > d0 && WSX[v][x] < d1) px(x, Math.round(y), c, 0.75); } }
function seg(d, v0, v1) { var a = yv(v0, d), b = yv(v1, d), i, n = Math.ceil(Math.max(Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1]))), c = R('#8494b8', 0.4, 0.3); for (i = 0; i <= n; i++) px(Math.round(lerp(a[0], b[0], i / n)), Math.round(lerp(a[1], b[1], i / n)), c, 0.6); }
/* four panels stand up from the wing when we slow down or turn hard */
function spoilers() {
  var i, a, b, x, y, h, h0, c = R('#fcfcff', 1, 0.3), c2 = R('#a8b8d4', 0.4, 0.3), y0, y1; for (i = 0; i < 4; i++) { a = yv(0.45, 4.2 + i * 2.7); b = yv(0.45, 6.3 + i * 2.7); h0 = S.spo * (6.5 - i * 1.2); for (x = Math.round(a[0]); x < Math.round(b[0]); x++) { y = Math.round(WY[3][x]); h = Math.round(h0 * (1 - 0.15 * (x - a[0]) / (b[0] - a[0]))); for (y0 = y - h; y0 < y; y0++) px(x - 1, y0, y0 === y - h ? c : c2); } }
}
/* ice builds outwards from the leading edge in knobs, then a stretch lets go */
function iceEdge(ic) { var x, y, h, q, c = R('#ffffff', 1.1, 0.5), c2 = R('#b8d4f4', 0.7, 0.5); for (x = 18; x < S.te6[0]; x++) { y = WY[6][x]; if (y > 66) continue; q = S.icb > 0 && Math.abs(x - S.icx) < 7 ? clamp(1 - S.icb / 1.0, 0, 1) : 1; if (S.icb > 9) q = 1; h = Math.round((2.2 + 4 * hsh(Math.floor(x / 2) * 3.7)) * ic * (S.icb > 0 && Math.abs(x - S.icx) < 7 ? clamp((14 - S.icb) / 9, 0, 1) < 1 ? sm(1 - S.icb / 13) : 1 : 1)); for (var j = 0; j < h; j++) px(x, Math.round(y) - 1 + j, j === 0 || j === h - 1 ? c2 : c); } }
function winglet(tip) {
  var a = S.te6, b = S.te0, x0 = b[0], x1 = a[0] + 1, y0 = Math.round((a[1] + b[1]) / 2) + 1, h = 11, j, q, l, r, i, c, g; S.lx = Math.round(x1); S.ly = y0; S.sx = Math.round(x0 - 1); S.sy = y0;
  for (j = 0; j <= h; j++) { q = j / h; l = x0 + 0.5 - q * 2.2 - q * q * 0.5; r = x1 + 0.2 - q * 5.2; if (j === h) r = l + 1.6; for (i = Math.round(l); i <= Math.round(r); i++) { g = i >= Math.round(r) ? 1.05 : i > l + 2 ? 0.8 : 0.5; c = j > 7 ? (N > 0.5 ? '#ffc078' : '#ffc440') : j < 1 ? '#f4f8fc' : '#2c9cac'; px(i, y0 - j, R(c, g - 0.05 * S.tl, 0)); } }
}
function lamps() {
  var a = clamp(NLIT + 0.35 * ROOF + 0.4 * w1[IX.fog], 0.15, 1), x = S.lx, y = S.ly - 1, q = STB, F = w1[IX.fog] + 0.7 * w1[IX.snow] + 0.4 * w1[IX.rain] + 0.3 * w1[IX.sleet] + 0.5 * w1[IX.downpour] + (S.pl > 0.6 && S.pl < 5 ? 0.9 : 0), z = 0.45 + 0.55 * a; F = clamp(F, 0, 1);
  rect(x - 1, y, 2, 2, mix('#c83848', '#ff5058', a)); glow(x, y, 7 + Math.round(F * 7), [255, 60, 60], (0.35 + 0.35 * F) * a * (F > 0.5 ? 0.72 + 0.28 * Math.sin(t * 1.7) : 1));
  if (q > 0.03) { glow(S.sx, S.sy - 1, 6 + Math.round(F * 18), [200, 216, 255], q * z * (0.5 + 0.1 * F) * (1 - (0.45 + 0.3 * F) * D)); rect(S.sx - 1, S.sy - 2, 2, 2, [255, 255, 255], q); }
  /* landing light in the thick of it */
  a = S.ll; if (a > 0.03) { var p = yv(1, 2.1), i, w, k; x = Math.round(p[0]); y = Math.round(p[1]); for (i = 0; i < 74; i++) { w = 1 + i * 0.2; k = a * (0.1 + 0.2 * (1 - D)) * Math.pow(1 - i / 74, 0.8); rect(x + 2 + i, y + i * 0.05 - w * 0.5, 1, w, [255, 244, 204], k); } glow(x + 1, y, 5, [255, 240, 196], a * (0.4 + 0.35 * (1 - D))); rect(x, y - 1, 2, 2, [255, 252, 236], a); }
}
function glow(cx, cy, r, col, a) {
  if (a < 0.02) return; cx = Math.round(cx); cy = Math.round(cy); var i, j, d, x, y, p, r2 = r * r;
  for (j = -r; j <= r; j++) { y = cy + j; if (y < 0 || y >= H) continue; for (i = -r; i <= r; i++) { x = cx + i; d = i * i + j * j; if (d > r2 || x < 0 || x >= W) continue; d = 1 - Math.sqrt(d) / r; d = a * d * d; p = (y * W + x) * 3; fb[p] = Math.min(255, fb[p] + col[0] * d); fb[p + 1] = Math.min(255, fb[p + 1] + col[1] * d); fb[p + 2] = Math.min(255, fb[p + 2] + col[2] * d); } }
}

/* ---------- what flies past ---------- */
function outer() {
  var i, m, u, x, y, v, a, c, w; c = mix(CT[0], '#ffffff', 0.5);
  a = pr[IX.rain] + pr[IX.sleet] * 0.6 + pr[IX.storm]; m = Math.round(30 * Math.min(1, a)); for (i = 0; i < m; i++) { u = hsh(i * 3.7); v = 80 + 60 * u; x = wrap(hsh(i * 9.1) * 180 - t * v, 180) - 26; y = wrap(hsh(i * 5.9) * 74 + t * (12 + 9 * u), 74) - 6; w = 4 + Math.floor(u * 6); for (var j = 0; j < w; j++) px(x + j, y - j * 0.16, c, 0.3); }
  a = pr[IX.downpour]; m = Math.round(120 * a); for (i = 0; i < m; i++) { u = hsh(i * 4.7); v = 60 + 60 * u; x = wrap(hsh(i * 8.1) * 170 - t * v, 170) - 26; y = wrap(hsh(i * 6.9) * 84 + t * (60 + 40 * u), 84) - 10; w = 4 + Math.floor(u * 7); for (j = 0; j < w; j++) px(x + j * 0.6, y - j, c, 0.3 + 0.3 * u); }
  a = pr[IX.snow]; m = Math.round(64 * a); for (i = 0; i < m; i++) { u = hsh(i * 2.9); v = 16 + 34 * u * u; x = wrap(hsh(i * 6.1) * 150 - t * v, 150) - 10; y = wrap(hsh(i * 4.3) * 74 + t * (4 + 4 * u) + 2 * Math.sin(t * 0.9 + i), 74) - 5; y = Math.floor(y); if (x < 62 && y < 18 && i % 3) continue; rect(x, y, u > 0.6 ? 2 : 1, u > 0.8 ? 2 : 1, '#ffffff', clamp(0.55 + 0.35 * u + 0.5 * STB, 0, 1)); }
  a = pr[IX.sleet]; m = Math.round(26 * a); for (i = 0; i < m; i++) { u = hsh(i * 2.3 + 4); x = wrap(hsh(i * 6.7) * 160 - t * (50 + 40 * u), 160) - 14; y = wrap(hsh(i * 4.9) * 76 + t * (14 + 9 * u), 76) - 6; rect(x, y, 3, 1, '#f4f4fc', 0.75); px(x + 3, Math.floor(y) - 1, '#dce0ec', 0.5); }
  /* hail: hard balls straight past, and those that hop over the wing */
  a = pr[IX.hail]; m = Math.round(34 * a); for (i = 0; i < m; i++) { u = hsh(i * 3.3 + 1); x = wrap(hsh(i * 7.7) * 150 - t * (44 + 40 * u), 150) - 10; y = wrap(hsh(i * 5.1) * 78 + t * (26 + 14 * u), 78) - 8; rect(x, y, u > 0.35 ? 2 : 1, u > 0.35 ? 2 : 1, '#ffffff'); }
  m = Math.round(20 * a); for (i = 0; i < m; i++) { u = wrap(t * (0.75 + 0.3 * hsh(i)) + hsh(i * 3.9), 1); w = 8 + 50 * hsh(i * 7 + Math.floor(t * (0.75 + 0.3 * hsh(i)) + hsh(i * 3.9)) * 3.1); v = Math.round(w - u * 26); if (v < 0 || v > 66) continue; y = WY[3][v]; if (y > 66) continue; y = y - Math.abs(Math.sin(u * 9.4)) * 9 * (1 - u) - 1; rect(v, y, 2, 2, '#ffffff'); }
}
/* water and slush on the glass: beads gather, then run back to the left */
function glass() {
  var i, a = clamp(pr[IX.rain] * 0.75 + pr[IX.downpour] + pr[IX.storm] * 0.9 + pr[IX.sleet] * 0.45, 0, 1), m = Math.round(26 * a), u, x, y, y0, j, T, n, c = mix(SK[2], '#ffffff', 0.55), sl, L, hx; if (m < 1) return;
  for (i = 0; i < m; i++) { T = 3.4 + 3.5 * hsh(i * 3.1); n = Math.floor(t / T + hsh(i * 7.9)); u = t / T + hsh(i * 7.9) - n; y0 = 2 + Math.floor(hsh(i * 5.3 + n * 1.7) * 60); hx = 40 + hsh(i * 2.2 + n * 3.9) * 92; if (u < 0.35) { px(Math.round(hx), y0, c, u * 1.5); if (u > 0.18) px(Math.round(hx) + 1, y0, c, 0.4); continue; } u = (u - 0.35) / 0.65; x = hx - u * u * 150; L = 5 + u * 26; for (j = 0; j < L; j++) { hx = x + j; if (hx < 0 || hx >= W || hx > 40 + hsh(i * 2.2 + n * 3.9) * 92) continue; px(hx, y0 + Math.round(1.7 * n1(hx / 13, i) + (100 - hx) * 0.045), c, (j < 2 ? 0.8 : 0.36 * (1 - j / L)) * (0.6 + 0.4 * a)); } }
}
/* water torn off the wing: sheets run back over the skin, spray streams from the rear edge */
function runoff() {
  var a = clamp(pr[IX.downpour] + 0.45 * pr[IX.rain] + 0.7 * pr[IX.storm], 0, 1), i, u, d, p, q, c = mix(CT[0], '#ffffff', 0.4), x, y, j, l; if (a < 0.05) return; for (i = 0; i < 24 * a; i++) { u = wrap(t * (0.8 + 0.5 * hsh(i)) + hsh(i * 3.3), 1); d = 2.4 + 12.6 * hsh(i * 7.1); p = yv(1 - u, d); q = yv(Math.max(0, 1 - u - 0.12), d); line2(p, q, c, 0.5); }
  /* a torn band of spray streams off the rear edge */
  d = 0.35 * a + 0.65 * pr[IX.downpour]; for (x = 0; x < 66; x++) { y = WY[0][x]; if (y > 66) continue; y = Math.round(y); l = d * (0.8 + 7.5 * Math.pow(n1((x + t * 17) / 6.5, 71), 1.6) * (0.5 + 0.7 * n1((x + t * 11) / 19, 72))); for (j = 0; j < l; j++) px(x - Math.floor(j * 0.7), y - 1 - j, c, 0.8 * (1 - 0.8 * j / l)); }
}
function line2(p, q, c, a) { var n = Math.ceil(Math.max(Math.abs(p[0] - q[0]), Math.abs(p[1] - q[1]))), i; for (i = 0; i <= n; i++) px(Math.round(lerp(p[0], q[0], i / Math.max(1, n))), Math.round(lerp(p[1], q[1], i / Math.max(1, n))), c, a); }
/* the thin white rope that spins off the wing tip in damp air */
function vortex() { var a = clamp(w1[IX.rain] + w1[IX.downpour] + 0.8 * w1[IX.sleet] + 0.7 * w1[IX.cloudy] + 0.6 * w1[IX.storm], 0, 1) * 0.55, i, c; if (a < 0.03) return; c = mix(CT[0], '#ffffff', 0.4); for (i = 0; i < 60; i++) px(S.sx - 2 - i, S.sy + Math.round(0.8 * Math.sin(i / 5 + t * 5) - i * 0.03), c, a * (1 - i / 60)); }
function chunks() { var i, u, x, y; if (S.icb <= 0 || S.icb > 2 || S.ice < 0.3) return; for (i = 0; i < 6; i++) { u = S.icb * (0.8 + 0.4 * hsh(i)); x = S.icx - 6 + i * 2.4 - u * u * 60; y = WY[6][clamp(Math.round(S.icx), 0, 70)] + 2 - u * 10 + u * u * 16 * hsh(i * 3) + (i % 3); rect(x, y, 2 + (i & 1), 1 + (i % 2), i % 3 ? '#ffffff' : '#c0d8f4'); } }

/* ---------- time ---------- */
function fresh(pg, hr) {
  var s = { w: new Float64Array(12), pr: new Float64Array(12), h: [0, 0, 0], pg: pg, tw: 99.01, d: OPEN[pg][hr] + 1e-3, cl: 1e-3, cv: 0, slu: 0, fld: 0, wet: 0, ha: 0, ice: pg === 'sleet' ? 0.9 : 1e-9, icb: -4.01, icx: 48.01, icn: 0, fx: 1e-9, fv: 1e-9, tl: 1e-9, he: 1e-9, slat: 1e-9, spo: 1e-9, ll: 1e-9, fan: 1e-9, jt: pg === 'clear' ? 3.01 : 30.01, jw: pg === 'clear' ? 1 : 1e-9, co: pg === 'cloudy' ? 88.01 : 200.01, pl: pg === 'partly' ? -11.01 : -16.01, rb: 1e-9, rw: 0, rt: 1e-9, fq: 2.5, fa: 1e-9, fn: 0, top: 0, bt: 1e-9, e0: 0, edy: 0, lx: 0, ly: 0, sx: 0, sy: 0 };
  s.w[IX[pg]] = s.pr[IX[pg]] = 1; s.h[hr] = 1; return s;
}
function go(k, to, up, dn, dly, first) { if (first) S[k] = to; else if (S[k] < to) { if (S.tw > dly) S[k] = Math.min(to, S[k] + dt / up); } else S[k] = Math.max(to, S[k] - dt / dn); return S[k]; }
function weather(pg, hr, first) {
  var i, q, sum = 1e-9, id = IX[pg]; if (S.pg !== pg) { if ((S.pg === 'rain' || S.pg === 'downpour') && S.tw > 6 && (pg === 'clear' || pg === 'partly')) { S.rw = 1; S.rt = 0; } else if (pg !== 'clear' && pg !== 'partly') S.rw = 0; S.pg = pg; S.tw = 0; } S.tw += dt; w1 = S.w; pr = S.pr; q = dt / 10; S.top = id;
  for (i = 0; i < 12; i++) { w1[i] = i === id ? Math.min(1, w1[i] + q) : Math.max(0, w1[i] - q); sum += w1[i]; pr[i] = i === id ? (S.tw > 3.2 ? Math.min(1, pr[i] + dt / 8) : pr[i]) : Math.max(0, pr[i] - dt / 6); } for (i = 0; i < 12; i++) w1[i] /= sum;
  for (i = 0; i < 3; i++) S.h[i] = clamp(S.h[i] + (i === hr ? dt : -dt) / 9, 0, 1); q = S.h[0] + S.h[1] + S.h[2]; D = sm(S.h[0] / q); U = sm(S.h[1] / q); N = sm(S.h[2] / q); q = D + U + N; D /= q; U /= q; N /= q;
  cv = go('cv', pg === 'snow' ? 1 : 0, 13, 13, 4, first); slu = go('slu', pg === 'sleet' ? 1 : 0, 12, 12, 4, first); fld = go('fld', pg === 'downpour' ? 1 : pg === 'storm' ? 0.2 : 0, 14, 13, 4, first);
  HL = mixw('H'); KC = mixw('K'); COV = mixw('T'); CAH = mixw('A'); HAZ = mixw('z'); VEL = mixw('v'); BNK = mixw('b'); FLX = mixw('x'); BNC = mixw('e'); SUN = mixw('u'); MOON = mixw('m'); ROOF = mixw('r'); LMP = 1e-9; for (i = 0; i < 12; i++) { q = LST[i].e.l; LMP += w1[i] * (q[0] * D + q[1] * U + q[2] * N); }
  colours(); SK = PC.slice(0, 3); CT = PC.slice(3, 7); AMB = PC[7]; WL = PC[8]; WS = PC[9]; NLIT = clamp(U * 0.85 + N + D * (w1[11] + w1[5] * 0.7 + w1[6] + w1[8] * 0.6 + w1[4]) * 0.7, 0, 1); RCH = {};
  if (pg === 'storm' || pg === 'lightning') { S.fq -= dt; if (S.fq <= 0) { S.fn = (S.fn + 1) % 60; S.fq = 5.2 + hsh(S.fn * 7) * 1.6; S.fa = 1.3; } } S.fa = Math.max(0, S.fa - dt); q = S.fa > 0.9 ? (1.3 - S.fa) / 0.4 : S.fa / 0.9; fl = sm(q) * (w1[10] + w1[11] * 0.55); if (!S.sfr) S.sfr = STORMF.make({ id: 'nightflight', x0: 0, x1: 128, y1: HW + 14, top: HW - 24, base: HW + 3, ground: HW + 11, size: 'wide', free: [82, 122], light: 1, from: 1, haze: 0.3 }); S.sfr.only = D > 0.5 ? 'ABD' : 'ABCD'; /* no dark front by day */ STORMF.step(S.sfr, sm(w1[10]), t); if (w1[10] > 0.5) fl = S.sfr.flash; if (fl > 0.02) { SK[2] = mix(SK[2], '#fff8e8', fl * 0.3); CT[0] = mix(CT[0], '#fff8f0', fl * 0.4); CT[1] = mix(CT[1], '#f0e8fc', fl * 0.3 * (w1[11] > 0.5 ? 1.4 : 1)); WL = mix(WL, '#ffffff', fl * 0.4); }
  S.rt += dt; q = S.rw && S.rt > 8 && S.rt < 85 && hr === 0; S.rb = clamp(S.rb + (q ? dt / 7 : -dt / 10), 0, 1); luts();
  GX = N > 0.5 ? 108 : 90; GA = clamp(D * SUN * (1 - S.rb) * 0.75 + N * MOON * 0.85 + U * w1[0] * 0.35, 0, 1); GC = N > 0.5 ? [220, 232, 255] : U > 0.5 ? [255, 214, 190] : [255, 253, 236];
}
function fly(pg, hr, first) {
  var x, q, e; S.d = wrap(S.d + VEL * dt, RL * CL / 1000); S.cl += dt * VEL * 0.32; S.fan = wrap(S.fan + dt * 4.2, TAU * 2); S.bt += dt * (0.8 + 0.25 * BNC);
  q = BNK * (0.85 * Math.sin(t * 0.23 + 0.7) + 0.45 * Math.sin(t * 0.47)); S.tl += clamp(q - S.tl, -3 * dt, 3 * dt); if (first) S.tl = q; S.he = BNC * 1.15 * Math.sin(S.bt * 0.9) + BNC * 0.6 * Math.sin(S.bt * 1.7 + 1); S.he = clamp(S.he, -4.5, 4.5); for (x = 0; x < W; x++) TL[x] = clamp(Math.round(S.he + S.tl * (x - 64) / 64), -MG, MG - 1);
  /* the wing answers every bump a moment later */
  S.fx = FLX * (0.62 * Math.sin(S.bt * 0.9 - 0.7) + 0.4 * Math.sin(S.bt * 2.1) + 0.24 * Math.sin(S.bt * 3.3 + 1)) + 0.1 * Math.sin(t * 0.8); S.pt = 0;
  go('slat', pg === 'downpour' || pg === 'rain' ? 1 : 0, 4, 4, 3, first); go('ll', pg === 'downpour' || pg === 'storm' || pg === 'fog' ? 1 : 0, 2, 2, 5, first); q = wrap(t, 19) < 6 && (pg === 'downpour' || pg === 'storm') || (pg === 'clear' && wrap(t, 31) > 26) ? 1 : 0; S.spo = clamp(S.spo + (q ? dt : -dt) / 1.2, 0, 1);
  /* ice */
  S.ice = clamp(S.ice + (pg === 'sleet' && S.tw > 4 ? dt / 16 : pg === 'snow' ? (S.ice < 0.35 ? dt / 20 : -dt / 14) : -dt / 9), 0, 1); S.icb += dt; if (S.icb > 14) { S.icb = 0.01; S.icn = (S.icn + 1) % 40; S.icx = 34 + hsh(S.icn * 3.3) * 30; }
  /* the strobe, a soft single beat */
  q = wrap(t, 1.7); STB = q < 0.12 ? q / 0.12 : q < 0.6 ? 1 - (q - 0.12) / 0.48 : 0;
  S.jt += dt; e = pg === 'clear' || pg === 'windy'; S.jw = clamp(S.jw + (e ? dt / 3 : -dt / 3), 0, 1); if (S.jt > 33 && e) S.jt = 0.01;
  /* the other airliner draws level, keeps us company, falls back */
  if (pg === 'cloudy') { q = 88 + 7 * Math.sin(t * 0.11); if (S.co > 170) { if (S.tw > 2.5) S.co = 134; } else S.co += clamp((q - S.co) * 0.4, -9, 4) * dt; } else if (S.co < 170) { S.co += 13 * dt; if (S.co > 140) S.co = 200; }
  S.pl += dt; if (S.pl > 7) { S.pl = -(17 + 6 * hsh(Math.floor(t))); } if (S.pl > -0.1 && S.pl <= 0 && !(pg === 'partly' || pg === 'snow' || pg === 'storm' || (pg === 'hail')) || (S.pl < 0 && S.tw < 9)) S.pl = Math.min(S.pl, -3);
}
function paint() {
  sky(); stars(N * (1 - ROOF) * (1 - w1[IX.fog]) * (w1[10] * 0.4 + 1 - w1[10])); aurora(N * w1[IX.windy]); orbs(); jet(); roof(); mass(w1[IX.storm]); rainbow(); curtains(w1[IX.rain] + 0.5 * w1[IX.sleet]); company(); land(); shades(); glitter(); if (S.sfr.on) { deck(0, 17); front(); deck(17, 60); } else deck(0, 60); rags(w1[IX.windy], 0); rags(w1[IX.storm], 1); greyout(0); plunge(0); blit();
  wingLines(); engine(); vortex(); wing(); runoff(); chunks(); greyout(1); plunge(1); lamps(); outer(); glass();
}
W3.add({ id: 'nightflight', name: 'Night Flight', how: 'Beside the great wing of a jet, its yellow engine humming and a red lamp on the winglet, while cloud canyons, coasts, mountains and glowing cities stream past far below, through cloud, rain, ice and around a lit thunderhead',
  ev: [{ id: 'meteor', mean: 600, dur: 3, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var a = env(e.p, 0.15, 0.6), i; for (i = 0; i < 14; i++) ep(70 + e.p * 46 - i, 5 + e.p * 9 - i * 0.2, i < 2 ? '#ffffff' : '#b8c8ff', a * (1 - i / 14)); } }],
  draw: function (c, o) { var pg = o.page || (o.wx === 'clear' ? (o.wind > 20 ? 'windy' : 'clear') : o.wx), first = !c.st.jnf9, hr = HOUR[o.tod] || 0; if (!SC[pg]) pg = 'clear'; t = c.t; dt = Math.min(0.1, c.dt || 0); if (!LS) { build(); mkEngine(); mkRoof(); } if (first) c.st.jnf9 = fresh(pg, hr); S = c.st.jnf9; weather(pg, hr, first); fly(pg, hr, first); paint(); }
});
})(Math);
