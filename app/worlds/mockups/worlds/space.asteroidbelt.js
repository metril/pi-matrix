/* Asteroid Belt: adrift in a dense, colourful belt. Nobody lives here. Great rocks tumble at four depths, each a true solid with its own cut, colour and spin,
   so the shadows in its craters turn as it rolls. In front lies the giant, a coral rock with a deep terraced crater; on its floor works a small unmanned mine:
   two domes, a drill with sparks, a belt that carries glowing ore into a silo, a pad for the drone, and an ore barge on a tether above the ridge.
   Fixed: the giant and its mine, the slate rock with glowing veins at the left, the small banded planet between them, the dust lane.
   Every weather is belt weather: dust, solar wind, a crumbling rock (rain), one that breaks open (downpour), a shattered ice boulder (hail), a dirty comet (sleet), a clean one (snow). */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
var CX = 90, CY = 46, HX = 25, HY = 37, PLX = 50, PLY = 25;
/* sky top, middle, low | sunlight | light in the shade | dust lane ; day / dusk / night */
var PAL = [
  ['3c5cc8 9088e0 ffd4b0 fff6dc 9c90d8 ffe0a4', '2c1c5c a8406c ffb050 ffc470 6c4488 ffb868', '0c1244 2c3088 6468c0 98b4f8 4c54a8 8c94f0'],
  ['3488e4 84c4f8 e4f0f4 ffffff 90a4dc ffe8d0', '243c78 7c78b4 ffc49c ffd09c 685c98 f0b8b8', '102058 305098 78a0d8 b4ccff 4c68b0 a0bcf4'],
  ['148098 5cc0b0 e8f4b4 fffad0 74a8b8 c4fce0', '18404c 3c8870 f8d45c ffe07c 4c7078 a4f0a0', '082848 145c70 48a898 94ecd8 387090 6cf4c8'],
  ['a4aabc c4c4cc e4dcd4 f4ece4 a4a0b4 ecdccc', '5c5474 988498 dcb4a0 f0c4a4 746484 d4b0a4', '182444 3c4c7c 8ca4d8 c0d0fc 485488 98a4cc'],
  ['dcc8b4 ecdcc4 f8ecd4 fff0d8 bca8a4 fff4dc', '78485c c08464 fcd890 ffd498 805870 ffd8a4', '18384c 3c7480 a8dcc8 c8f0e0 40708c a8d4c0'],
  ['5478b0 80a4d0 b8d4e4 dcecfc 7c90c0 a4c0e0', '30265c 705c9c d0a8c4 f0c0d0 5c4c88 b494c8', '182858 30508c 6090c4 98c0f0 445c98 78a4dc'],
  ['2c6c70 589c94 a8ccb4 d8f0d4 64908c 94c0ac', '1c4450 407874 b8b47c dcd094 4c7074 94ac8c', '0c3440 20605f 509c90 90dcc4 3c7078 68b09c'],
  ['2c9cec 88d4fc f0fcff ffffff 98b8e8 ffffff', '1c4c8c 6ca8d0 ffe4bc ffe8c4 6c7cb0 e8ecf0', '0c2c70 2c68b4 7cc4f0 c0e8ff 4c78bc b0e4ff'],
  ['7c8494 a0a8b0 c8c8c4 e4e8e4 888c9c b8bcbc', '444054 7c6c80 c89c88 e4b89c 645870 b09894', '242c44 444c6c 7480a0 a4b0d0 505878 848cac'],
  ['a0c4f0 d0e4fc fcf8fc ffffff b4bce8 ffffff', '5c60a8 b098d0 ffd4d4 ffe0d8 8480b8 ffe8ec', '1c3c7c 4c78bc a4c8f4 d0e4ff 607cc0 cce0ff'],
  ['7060d8 ac94f0 fcdcc8 fff0e0 9880d0 e8ccf8', '40186c 98407c ff9c70 ffb088 743c84 e080a8', '180c4c 3c2484 7450b0 ac9cf4 5444a0 9c78d8'],
  ['8c4444 b86850 f4ac64 ffd098 8c5c74 e4885c', '541c38 98303c f8803c ffa858 6c3454 dc5c40', '240c38 501c50 90446c d898b4 583c70 9c4c78']
].map(function (r) { return r.map(function (s) { return s.split(' ').map(function (h) { return C('#' + h).slice(); }); }); });
var VEIL = [0, 0, 0, 0.95, 0.7, 0.9, 0.95, 0, 0.98, 0.55, 0, 0.3], SUNV = [1, 1, 1, 0, 0, 0, 0, 0.9, 0, 0, 0, 0], RAYV = [1, 0.9, 0.7, 0, 0, 0, 0, 0.5, 0, 0, 0, 0],
  LANE = [1, 0.8, 0.7, 0.2, 0.1, 0.25, 0.2, 0.7, 0.2, 0.5, 0.75, 0.5], FLAT = [0, 0, 0, 0.6, 0.55, 0.45, 0.5, 0, 0.6, 0.25, 0, 0.15], PLV = [1, 1, 1, 0.25, 0.1, 0.35, 0.1, 1, 0.2, 0.6, 1, 0.3],
  STAR = [1, 0.8, 0.8, 0, 0, 0, 0, 0.8, 0, 0.1, 0.8, 0.2];
/* bad weather for the drone, the barge, the shutters */
var MEET = [1, 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0], PARK = [0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 1, 1], REEL = [0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 1, 1], SHUT = [0, 0, 0, 0, 0, 0, 1, 1, 0.45, 0, 0, 1];

/* ---------- rocks: true solids. A rock is cut by planes and dented by craters; every step of its spin is worked out once with its light and shadow ---------- */
function unit(x, y, z) { var l = MT.sqrt(x * x + y * y + z * z) || 1; return [x / l, y / l, z / l]; }
var ON = 80;
function octa(x, y, z) { var s = MT.abs(x) + MT.abs(y) + MT.abs(z), u = x / s, v = y / s, t; if (z < 0) { t = (1 - MT.abs(v)) * (u < 0 ? -1 : 1); v = (1 - MT.abs(u)) * (v < 0 ? -1 : 1); u = t; } OU = (u + 1) * 0.5 * (ON - 1); OV = (v + 1) * 0.5 * (ON - 1); }
var OU = 0.5, OV = 0.5;
function radAt(T, x, y, z) { octa(x, y, z); var i = OU | 0, j = OV | 0, a = OU - i, b = OV - j, p = j * ON + i, q = i < ON - 1 ? 1 : 0, r = j < ON - 1 ? ON : 0; return (T[p] * (1 - a) + T[p + q] * a) * (1 - b) + (T[p + r] * (1 - a) + T[p + r + q] * a) * b; }
function nearAt(x, y, z) { var s = 1 / ((x < 0 ? -x : x) + (y < 0 ? -y : y) + (z < 0 ? -z : z)), u = x * s, v = y * s, t; if (z < 0) { t = (1 - (v < 0 ? -v : v)) * (u < 0 ? -1 : 1); v = (1 - (u < 0 ? -u : u)) * (v < 0 ? -1 : 1); u = t; } return ((v + 1) * 0.5 * (ON - 1) + 0.5 | 0) * ON + ((u + 1) * 0.5 * (ON - 1) + 0.5 | 0); }
/* light: day from above, a little left; dusk from the low left and behind; night from above right */
var LDIR = [unit(-0.45, -0.75, 0.5), unit(-0.85, -0.35, 0.12), unit(0.5, -0.62, 0.5)];
function bake(o) {
  var P = [], i, j, k, n = o.pl || 17, T = new Float32Array(ON * ON), M = new Uint8Array(ON * ON), sd = o.seed, u, v, s, x, y, z, d, r, a, b, best, c, rm = 0;
  for (i = 0; i < n; i++) { z = 1 - 2 * (i + 0.5) / n; r = MT.sqrt(1 - z * z); a = i * 2.39996 + hsh(sd + i * 1.7) * 0.9; d = unit(r * MT.cos(a), r * MT.sin(a), z + (hsh(sd + i * 5.1) - 0.5) * 0.3); P.push([d[0], d[1], d[2], (0.8 + 0.2 * hsh(sd * 3 + i * 2.9)) * MT.sqrt(d[0] * d[0] * o.s[0] * o.s[0] + d[1] * d[1] * o.s[1] * o.s[1] + d[2] * d[2] * o.s[2] * o.s[2])]); }
  var cr = o.cr.map(function (q) { var e = unit(q[0], q[1], q[2]); return [e[0], e[1], e[2], q[3], q[4]]; });
  for (j = 0; j < ON; j++) for (i = 0; i < ON; i++) {
    u = i / (ON - 1) * 2 - 1; v = j / (ON - 1) * 2 - 1; z = 1 - MT.abs(u) - MT.abs(v); if (z < 0) { x = (1 - MT.abs(v)) * (u < 0 ? -1 : 1); y = (1 - MT.abs(u)) * (v < 0 ? -1 : 1); } else { x = u; y = v; } d = unit(x, y, z); x = d[0]; y = d[1]; z = d[2];
    r = 9; best = 0; for (k = 0; k < n; k++) { a = P[k][0] * x + P[k][1] * y + P[k][2] * z; if (a > 0.05 && P[k][3] / a < r) { r = P[k][3] / a; best = k; } } r = MT.min(r, 1.25 * MT.max(o.s[0], o.s[1], o.s[2]));
    c = hsh(best * 3.3 + sd) > 0.6 ? 2 : 1;
    for (k = 0; k < cr.length; k++) { a = MT.acos(clamp(cr[k][0] * x + cr[k][1] * y + cr[k][2] * z, -1, 1)) / cr[k][3]; if (a < 1) { r -= cr[k][4] * MT.min(1, (1 - a * a) * 1.7); if (a < 0.62) c = 4; } else if (a < 1.3) r += cr[k][4] * 0.22 * (1.3 - a) / 0.3; }
    if (o.vein) for (k = 0; k < o.vein.length; k++) { b = o.vein[k]; a = b[0] * x + b[1] * y + b[2] * z - b[3] + 0.05 * MT.sin(x * 6 + k) + 0.05 * MT.sin(y * 8 + z * 3); if (MT.abs(a) < (o.vw || 0.07)) c = 3; }
    p2: T[j * ON + i] = r; M[j * ON + i] = c; if (r > rm) rm = r;
  }
  var h = MT.ceil(o.r * rm + 0.5), w = h * 2 + 1;
  return { F: new Uint8Array(o.n * w * w * 5), ok: new Uint8Array(o.n), T: T, M: M, rm: rm, a0: o.a0 || 0, ax: unit(o.ax[0], o.ax[1], o.ax[2]), n: o.n, w: w, h: h, r: o.r, arc: o.arc || TAU };
}
/* one step of the spin, worked out the first time it is needed and then kept */
function step(o, f) {
  var a = o.a0 + f / o.n * o.arc, T = o.T, M = o.M, R = o.r, rm = o.rm, h = o.h, w = o.w, F = o.F, L = LDIR, e = 0.05, st = MT.max(0.07, 0.6 / R), i, j, k, u, v, b, x, y, z, q, d, t, g, l, ok, s2;
  var ca = MT.cos(a), sa = MT.sin(a), ic = 1 - ca, X = o.ax[0], Y = o.ax[1], Z = o.ax[2], m0 = ca + X * X * ic, m1 = X * Y * ic - Z * sa, m2 = X * Z * ic + Y * sa, m3 = Y * X * ic + Z * sa, m4 = ca + Y * Y * ic, m5 = Y * Z * ic - X * sa, m6 = Z * X * ic - Y * sa, m7 = Z * Y * ic + X * sa, m8 = ca + Z * Z * ic, B = new Float64Array(9);
  for (k = 0; k < 3; k++) { g = L[k]; B[k * 3] = m0 * g[0] + m1 * g[1] + m2 * g[2]; B[k * 3 + 1] = m3 * g[0] + m4 * g[1] + m5 * g[2]; B[k * 3 + 2] = m6 * g[0] + m7 * g[1] + m8 * g[2]; }
  o.ok[f] = 1;
  for (j = -h; j <= h; j++) for (i = -h; i <= h; i++) {
    u = i / R; v = j / R; b = rm * rm - u * u - v * v; if (b <= 0) continue; z = MT.sqrt(b); ok = false; var bx = m0 * u + m1 * v, by = m3 * u + m4 * v, bz = m6 * u + m7 * v;
    for (t = z; t > -z; t -= st) { x = bx + m2 * t; y = by + m5 * t; q = bz + m8 * t; d = T[nearAt(x, y, q)]; if (x * x + y * y + q * q < d * d) { ok = true; break; } }
    if (!ok) continue; g = st / 2; for (k = 0; k < 4; k++) { t += nrm(T, x, y, q) < 0 ? g : -g; g /= 2; x = bx + m2 * t; y = by + m5 * t; q = bz + m8 * t; }
    var gx = nrm(T, x + e, y, q) - nrm(T, x - e, y, q), gy = nrm(T, x, y + e, q) - nrm(T, x, y - e, q), gz = nrm(T, x, y, q + e) - nrm(T, x, y, q - e); g = MT.sqrt(gx * gx + gy * gy + gz * gz) || 1; gx /= g; gy /= g; gz /= g; l = ((f * w + j + h) * w + i + h) * 5;
    F[l + 3] = M[nearAt(x, y, q)]; F[l + 4] = clamp(MT.round(128 - 127 * (m1 * gx + m4 * gy + m7 * gz)), 1, 255);
    for (k = 0; k < 9; k += 3) { b = gx * B[k] + gy * B[k + 1] + gz * B[k + 2]; if (b > 0.02) for (s2 = 0.12; s2 < 0.42; s2 += 0.09) { var xx = x + gx * 0.03 + B[k] * s2, yy = y + gy * 0.03 + B[k + 1] * s2, zz = q + gz * 0.03 + B[k + 2] * s2; d = T[nearAt(xx, yy, zz)]; if (xx * xx + yy * yy + zz * zz < d * d) { b = 0; break; } } F[l + k / 3] = clamp(MT.round(b * 255), 0, 255); }
  }
}
function nrm(T, x, y, z) { return MT.sqrt(x * x + y * y + z * z) - radAt(T, x, y, z); }
/* the rocks of the belt */
var SPEC = {
  hero: { r: 12.5, n: 84, seed: 3, pl: 20, s: [1.05, 0.92, 0.95], ax: [0.35, 1, 0.25], cr: [[0.25, -0.35, 1, 0.5, 0.34], [1, 0.1, -0.2, 0.3, 0.2], [-0.5, 0.1, -0.9, 0.55, 0.36], [-0.95, -0.35, 0.4, 0.36, 0.24], [0.6, 0.75, 0.5, 0.3, 0.2], [-0.3, 0.8, 0.5, 0.36, 0.24]], vein: [[0.85, 0.3, 0.45, 0.1]], vw: 0.085 },
  och: { r: 7, n: 46, seed: 11, s: [1.3, 0.85, 0.9], ax: [0.3, 0.4, 1], cr: [[0.3, 0, 1, 0.5, 0.24], [-0.8, 0.4, 0.5, 0.4, 0.2], [0.6, 0.6, -0.8, 0.5, 0.2]] },
  ice: { r: 6, n: 38, seed: 23, pl: 12, s: [0.9, 1.15, 0.9], ax: [1, 0.5, 0.2], cr: [[0.3, 0.6, 1, 0.45, 0.18], [-0.4, -0.7, -0.8, 0.5, 0.2]] },
  rose: { r: 5, n: 32, seed: 37, pl: 13, s: [1.15, 0.9, 1], ax: [0.2, -1, 0.5], cr: [[0.5, 0, 1, 0.55, 0.26], [-1, 0.1, -0.2, 0.5, 0.2]] },
  mal: { r: 8.5, n: 54, seed: 41, s: [0.95, 1.1, 1], ax: [-0.5, 1, 0.4], cr: [[0, 0.3, 1, 0.45, 0.24], [1, -0.4, 0, 0.5, 0.24], [-0.7, -0.4, -0.7, 0.4, 0.2], [-0.8, 0.5, 0.4, 0.34, 0.16]] },
  rust: { r: 4, n: 26, seed: 53, pl: 12, s: [1.25, 0.9, 0.9], ax: [0.6, 0.3, 1], cr: [[0.4, 0.2, 1, 0.6, 0.26]] },
  slate: { r: 14, n: 40, arc: 1.4, a0: 0.4, seed: 67, pl: 24, s: [1.5, 0.75, 0.9], ax: [1, 0.15, 0.1], cr: [[0.3, 0.6, 0.8, 0.34, 0.2], [-0.8, 0.3, 0.6, 0.3, 0.18], [0.9, 0.3, 0.3, 0.3, 0.18]], vein: [[0.9, 0.3, 0.2, 0.1]], vw: 0.03 },
  berg: { r: 11, n: 40, arc: 1.4, seed: 71, pl: 14, s: [1.35, 0.8, 0.9], ax: [0.9, 0.3, 0.1], cr: [[-0.3, 0.4, 0.8, 0.4, 0.16]] },
  near: { r: 26, n: 44, arc: 1.5, seed: 85, pl: 44, s: [1.1, 0.95, 1], ax: [0.2, 0.5, -1], cr: [[0.45, -0.35, 0.8, 0.46, 0.22], [-0.15, 0.75, 0.6, 0.2, 0.1], [-0.75, 0.3, 0.6, 0.14, 0.07]] },
  loom: { r: 14, n: 60, arc: 2.6, a0: 0.2, seed: 104, pl: 24, s: [1.6, 0.8, 1], ax: [1, 0.18, 0.12], cr: [[0.6, 0.05, 0.75, 0.34, 0.3], [-0.4, -0.9, -0.2, 0.28, 0.22]] },
  hulk: { r: 14, n: 40, arc: 1, a0: 0.25, seed: 212, pl: 24, s: [1.6, 0.8, 1], ax: [1, 0.18, 0.12], cr: [[-0.55, -0.15, 0.8, 0.3, 0.26]] },
  s1: { r: 2.7, n: 16, seed: 91, pl: 10, s: [1.2, 0.9, 1], ax: [0.3, 0.6, 1], cr: [] }, s2: { r: 2, n: 14, seed: 97, pl: 9, s: [1, 1.2, 0.9], ax: [1, 0.4, 0.3], cr: [] }
};
var KIN = { hero: '#8494e0', och: '#f0b44c', ice: '#9cdcf4', rose: '#f088a4', mal: '#5cbc98', rust: '#dc7048', slate: '#8094b8', berg: '#d4f0ff', near: '#9468a0', loom: '#a898c8', hulk: '#8878a8', giant: '#f49470' };
var GEO = null, F3 = new Float64Array(3);
/* the giant: outline, faces, crater with two terraces */
var RIDGE = [[43, 66], [46, 58], [51, 51], [54, 44], [59, 38], [66, 34], [72, 29], [81, 27], [89, 29], [98, 25], [108, 24], [117, 27], [123, 30], [128, 35]];
var LAMP = [[69, 44], [90, 41], [104, 45], [120, 46], [109, 51]];
function ellq(x, y, cy, rx, ry) { x = (x - CX) / rx; y = (y - cy) / ry; return x * x + y * y; }
function geo() {
  if (GEO) return GEO; var g = GEO = {}, i, j, k, x, y, q, d, a, b, n, s, l; g.R = {}; 
  g.nz = tile(47, 9, 8); g.st = tile(29, 2, 8); g.fi = tile(58, 7, 11); g.lt = tile(71, 3, 6); g.star = mkStars(70, 60, 31);
  g.top = new Float32Array(W); for (x = 0; x < W; x++) { g.top[x] = 99; for (i = 1; i < RIDGE.length; i++) if (x >= RIDGE[i - 1][0] && x < RIDGE[i][0]) g.top[x] = lerp(RIDGE[i - 1][1], RIDGE[i][1], (x - RIDGE[i - 1][0]) / (RIDGE[i][0] - RIDGE[i - 1][0])); }
  /* pixel lists: where, kind (0 outside, 1 riser, 2 bench, 3 floor), light by the three suns, how level, depth in the pit */
  var P = [], seeds = []; for (j = 0; j < 7; j++) for (i = 0; i < 14; i++) { x = 40 + i * 7 + (j & 1) * 3.5 + (hsh(i * 3.1 + j * 7.7) - 0.5) * 6; y = 24 + j * 7 + (hsh(i * 5.3 + j * 3.9) - 0.5) * 5; q = unit((x - 92) / 46 + (hsh(i * 9.1 + j) - 0.5) * 0.7, (y - 47) / 28 + (hsh(i * 2.3 + j * 5) - 0.5) * 0.6, 0.62); seeds.push([x, y, q]); }
  var pits = [[62, 41.5, 2.6, 1.7], [54.5, 53, 3.2, 2.2], [77, 31, 2.4, 1.2], [103, 28.5, 3.6, 1.6], [121, 36, 2.4, 2], [66, 61.5, 3.6, 1.5], [104, 62, 3, 1.2]];
  for (y = 22; y < H; y++) for (x = 40; x < W; x++) {
    if (y < g.top[x]) continue; var kind = 0, nn, up = 0, dep = 0, al = 1; q = ellq(x, y, CY, 33, 13);
    if (q < 1) {
      a = MT.atan2((y - CY) / 13, (x - CX) / 33); s = MT.floor((a + PI) * 3.2 + 0.4 * hsh(MT.floor(y / 4))); s = (s + 0.5) / 3.2 - PI + (hsh(s * 2.7) - 0.5) * 0.5;
      if (ellq(x, y, 48.4, 31, 11.2) >= 1) { kind = 1; dep = 0.2; } else if (ellq(x, y, 49, 27.5, 9.6) >= 1) { kind = 2; dep = 0.45; } else if (ellq(x, y, 51.4, 25.5, 7.8) >= 1) { kind = 1; dep = 0.65; } else { kind = 3; dep = 1; }
      if (kind === 1) { nn = unit(-MT.cos(s), 0.12 - 0.3 * MT.sin(s), 0.55); up = 0.1; al = 0.94; } else { nn = unit(0.05 * (hsh(MT.floor(x / 5) + MT.floor(y / 2) * 7) - 0.5), -0.8, 0.6); up = 0.95; al = kind === 3 ? 0.94 + 0.1 * (g.nz[((y * 4 & 63) << 8) + (x * 3 & 255)] > 0.55 ? 1 : 0) : 1.04; }
    } else {
      b = 1e9; k = 0; for (i = 0; i < seeds.length; i++) { d = (seeds[i][0] - x) * (seeds[i][0] - x) + (seeds[i][1] - y) * (seeds[i][1] - y) * 1.7; if (d < b) { b = d; k = i; } } nn = seeds[k][2]; up = clamp(-nn[1] * 1.1 + 0.1, 0, 1); al = 0.94 + 0.12 * hsh(k * 3.7);
      if (q < 1.13 && y < 60) { nn = unit(nn[0] * 0.5, -0.8, 0.5); up = 0.9; al = 1.06; } if (y - g.top[x] < 1.4) { up = MT.max(up, 0.9); nn = unit(nn[0], nn[1] - 0.5, nn[2]); }
      for (i = 0; i < pits.length; i++) { d = pits[i]; a = (x - d[0]) / d[2]; b = (y - d[1]) / d[3]; if (a * a + b * b < 1) { nn = unit(-a * 1.1, -b * 1.1 - 0.1, 0.45); al = 0.9; up = b > 0 ? 0.6 : 0; } }
    }
    l = 0; if (x > 60) for (i = 0; i < LAMP.length; i++) { d = MT.sqrt((x - LAMP[i][0]) * (x - LAMP[i][0]) + (y - LAMP[i][1] - 6) * (y - LAMP[i][1] - 6) * 3); l = MT.max(l, clamp(1.15 - d / 13, 0, 1)); } if (!kind) l *= 0.45; l = MT.min(1, MT.floor(l * 5 + 0.5) / 5);
    P.push([x, y, kind, clamp(nn[0] * LDIR[0][0] + nn[1] * LDIR[0][1] + nn[2] * LDIR[0][2], 0, 1), clamp((nn[0] * LDIR[1][0] + nn[1] * LDIR[1][1] + nn[2] * 0.3) * 1.15, 0, 1), clamp(nn[0] * LDIR[2][0] + nn[1] * LDIR[2][1] + nn[2] * LDIR[2][2], 0, 1), up, al, l, dep]);
  }
  n = P.length; g.n = n; g.i = new Uint16Array(n); g.k = new Uint8Array(n); ['d', 'u', 'm', 'up', 'al', 'la', 'dep', 'so'].forEach(function (k) { g[k] = new Float32Array(n); });
  for (i = 0; i < n; i++) { q = P[i]; g.i[i] = q[1] * W + q[0]; g.k[i] = q[2]; g.d[i] = q[3]; g.u[i] = q[4]; g.m[i] = q[5]; g.up[i] = q[6]; g.al[i] = q[7]; g.la[i] = q[8]; g.dep[i] = q[9]; g.so[i] = g.nz[((q[1] * 5 & 63) << 8) + (q[0] * 2 & 255)] * 0.92 + 0.08 * hsh(q[0] * 1.3 + q[1] * 7.7); }
  /* glowing crystal in the pit wall and the floor */
  g.cry = []; [[70, 40, 2], [73, 42, 3], [77, 42, 2], [113, 40, 3], [116, 42, 2], [110, 41, 2], [96, 56, 1], [103, 56, 1]].forEach(function (q) { g.cry.push(q); });
  g.ld = new Float32Array(W * H); for (y = 0; y < H; y++) for (x = 0; x < W; x++) { d = (y - 34 + (x - 64) * 0.2 + 3 * MT.sin(x * 0.045)) / 15; g.ld[y * W + x] = MT.max(0, 1 - d * d) * (1 - 0.5 * clamp((62 - x) / 20, 0, 1) * clamp((22 - y) / 9, 0, 1)); }
  /* ball of the planet */
  g.pl = []; for (y = -7; y <= 7; y++) for (x = -7; x <= 7; x++) { d = MT.sqrt(x * x + y * y); if (d < 6.7) { a = MT.sqrt(MT.max(0, 45 - x * x - y * y)) / 6.7; q = y * 0.97 + x * 0.24; g.pl.push([x, y, [0, 1, 2, 1, 3, 1, 0, 2, 3, 1][clamp(MT.floor((q + 6.7) / 1.35), 0, 9)], -0.55 * x / 6.7 - 0.45 * y / 6.7 + 0.5 * a, -0.9 * x / 6.7 + 0.1 * a, MT.min(1, 6.9 - d)]); } }
  return g;
}
/* the two charged dust clouds (lightning): soft thin drifts of dust, place and box, then where they light up */
var CLOUDS = [{ x: 50, y: 0, w: 64, h: 26, sd: 5, fx: [[21, 8], [35, 15], [18, 15], [36, 8]] }, { x: 101, y: 4, w: 30, h: 17, sd: 31, fx: [[13, 8]] }];
var CLC = [null, ['#5c4ca8', '#3c1c64', '#1c1250'], ['#8474d0', '#702c78', '#382880'], ['#b09ce4', '#b04884', '#5444a4'], ['#e0c8f4', '#ec7c80', '#7c68cc'], ['#fff4ec', '#ffc08c', '#b0a0f4']].map(function (r) { return r && r.map(function (h) { return C(h).slice(); }); });
var AW = 7, TONE = [0, 0.1, 0.32, 0.55, 0.76, 0.92, 1];

/* ---------- pixels ---------- */
function skyPx(R) { var y, x, p = 0, r, g, b, F = fb; for (y = 0; y < H; y++) { r = R[y * 3]; g = R[y * 3 + 1]; b = R[y * 3 + 2]; for (x = 0; x < W; x++, p += 3) { F[p] = r; F[p + 1] = g; F[p + 2] = b; } } }
/* the dust lane: a slanting river of dust in clean flat tones */
function lanePx(g, off, c, c2, a) {
  var x, y, p = 0, q, v, F = fb, T = g.st, L = g.ld, o = off | 0, f = off - o, j; if (a < 0.02) return;
  for (y = 0; y < H; y++) for (x = 0; x < W; x++, p++) { v = L[p]; if (v <= 0) continue; j = (((y + (x >> 2)) * 2 & 63) << 8); v *= T[j + (x + o & 255)] * (1 - f) + T[j + (x + o + 1 & 255)] * f; q = v > 0.52 ? 0.62 : v > 0.4 ? 0.44 : v > 0.3 ? 0.27 : v > 0.2 ? 0.12 : 0; if (!q) continue; q *= a; var k = v > 0.46 && v < 0.5 ? c2 : c, i = p * 3; F[i] += (k[0] - F[i]) * q; F[i + 1] += (k[1] - F[i + 1]) * q; F[i + 2] += (k[2] - F[i + 2]) * q; }
}
/* sun rays: every rock on the way cuts its own shadow out of the light */
function rayMap(S, sx, sy) { var x, y, p = 0, A = S.ra, D = S.rd; for (y = 0; y < H; y++) for (x = 0; x < W; x++, p++) { A[p] = (MT.atan2(y - sy, x - sx) / TAU + 1) * 256 & 255; D[p] = MT.sqrt((x - sx) * (x - sx) + (y - sy) * (y - sy)); } S.rx = sx; S.ry = sy; }
function block(S, x, y, r) { var dx = x - S.rx, dy = y - S.ry, d = MT.sqrt(dx * dx + dy * dy); if (d < r * 0.7) return; var a = MT.atan2(dy, dx) / TAU * 256 + 512, w = MT.asin(MT.min(1, r / d)) / TAU * 256, i; for (i = MT.ceil(a - w); i <= a + w; i++) if (S.rb[i & 255] > d) S.rb[i & 255] = d; }
function rayPx(S, c, a, t, len) {
  if (a < 0.02) return; var p, i, k, d, q, F = fb, A = S.ra, D = S.rd, B = S.rb, V = S.rv; for (i = 0; i < 256; i++) { q = MT.sin(i * TAU / 256 * 7 + t * 0.05) + 0.8 * MT.sin(i * TAU / 256 * 13 - t * 0.07 + 1) + 0.6 * MT.sin(i * TAU / 256 * 5 + t * 0.03); V[i] = q > 0.9 ? 1 : q > 0.1 ? 0.62 : q > -0.7 ? 0.3 : 0.1; }
  for (p = 0; p < 8192; p++) { d = D[p]; if (d > len) continue; k = A[p]; if (d > B[k]) continue; q = 1 - d / len; q = (d < 16 ? V[k] + (1 - V[k]) * (1 - d / 16) : V[k]) * q * a; if (q > 0.95) q = 0.95; i = p * 3; F[i] += (c[0] - F[i]) * q; F[i + 1] += (c[1] - F[i + 1]) * q; F[i + 2] += (c[2] - F[i + 2]) * q; }
}
/* a smooth dust veil: long uneven streaks in five tones */
/* kind 0 broad calm swells, 1 slanting driven streaks, 2 long level streaks */
function veilPx(g, off, a, c, y1, kd) {
  if (a < 0.02) return; var x, y, p = 0, i, q, k, F = fb, T = g.lt, o = off | 0, f = off - o, j; for (y = 0; y < y1; y++) for (x = 0; x < W; x++, p++) { j = (kd ? kd > 1 ? (y + (x >> 4)) * 2 & 63 : y * 2 + (x >> 1) & 63 : (y * 5 - x * 2 >> 2) + 128 & 63) << 8; q = T[j + (x + o & 255)] * (1 - f) + T[j + (x + o + 1 & 255)] * f; k = c[q < 0.3 ? 0 : q < 0.43 ? 1 : q < 0.56 ? 2 : q < 0.7 ? 3 : 4]; i = p * 3; F[i] += (k[0] - F[i]) * a; F[i + 1] += (k[1] - F[i + 1]) * a; F[i + 2] += (k[2] - F[i + 2]) * a; }
}
function hazePx(g, x0, x1, y0, y1, a, off, c, sd, lo) {
  if (a < 0.02) return; var x, y, i, q, F = fb, T = g.lt, o = off | 0, f = off - o, j, e; for (y = y0; y < y1; y++) { j = ((y * 2 + sd) & 63) << 8; e = MT.min(1, (y - y0 + 1) / 8); for (x = x0; x < x1; x++) { q = T[j + (x + o & 255)] * (1 - f) + T[j + (x + o + 1 & 255)] * f; q = (q > 0.62 ? 1 : q > 0.5 ? 0.82 : q > 0.38 ? 0.62 : lo) * a * e; i = (y * W + x) * 3; F[i] += (c[0] - F[i]) * q; F[i + 1] += (c[1] - F[i + 1]) * q; F[i + 2] += (c[2] - F[i + 2]) * q; } }
}
/* one rock at one step of its spin. LU: 4 kinds x 7 tones; sn: how much snow lies on it */
function rockPx(R, an, cx, cy, LU, D, U, N, sn, sh) {
  var f = MT.floor((an / R.arc - MT.floor(an / R.arc)) * R.n) % R.n, w = R.w, x0 = MT.round(cx) - R.h, y0 = MT.round(cy) - R.h, i, j, p, q, l, m, F = fb, A = R.F, X, Y, u, th = 262 - 120 * sn; if (!R.ok[f]) step(R, f);
  for (j = 0; j < w; j++) { Y = y0 + j; if (Y < 0 || Y > 63) continue; p = (f * w + j) * w * 5; for (i = 0; i < w; i++, p += 5) { m = A[p + 3]; if (!m) continue; X = x0 + i; if (X < 0 || X > 127) continue; l = (A[p] * D + A[p + 1] * U + A[p + 2] * N) * sh; u = l < 14 ? 0 : l < 50 ? 1 : l < 90 ? 2 : l < 130 ? 3 : l < 172 ? 4 : l < 216 ? 5 : 6;
    q = ((A[p + 4] > th ? 4 : m - 1) * AW + u) * 3; X = (Y * W + X) * 3; F[X] = LU[q]; F[X + 1] = LU[q + 1]; F[X + 2] = LU[q + 2]; } }
}
/* the giant, with the shadow of its own rim wandering over the pit, the shadows of passing rocks, lamplight, snow, grit */
function giantPx(g, S, c) {
  var n = g.n, i, p, x, y, l, q, k, r, v, b, F = fb, D = c.D, U = c.U, N = c.N, A = c.A, M = c.M, sn = c.snow, sl = c.slu, hl = c.hail, gr = c.gr, sh = c.sh, dx = c.sx, dy = c.sy, B = S.bx, la = c.la, LC = c.lc, W0 = c.w0, W1 = c.w1, G0 = c.g0, G1 = c.g1, S0 = c.s0, S1 = c.s1, so, up, fl = c.flat, a;
  for (i = 0; i < n; i++) {
    p = g.i[i]; x = p & 127; y = p >> 7; k = g.k[i]; l = g.d[i] * D + g.u[i] * U + g.m[i] * N;
    if (k) { q = g.dep[i]; r = (x - CX + dx * q) / 33; v = (y - CY + dy * q) / 13; r = r * r + v * v; if (r > 1) l *= r > 1.06 ? 0.12 : 0.5; }
    if (sh > 0.01) { for (b = 0; b < 3; b++) { r = (x - B[b]) / 15; v = (y - 45) / 26; r = r * r + v * v; if (r < 1) l *= 1 - sh * (r < 0.85 ? 0.85 : 0.45); } }
    l = l * (1 - fl) + (0.4 + 0.2 * g.up[i]) * fl; l = l < 0.05 ? 0.02 : l < 0.2 ? 0.16 : l < 0.36 ? 0.33 : l < 0.52 ? 0.5 : l < 0.68 ? 0.68 : l < 0.84 ? 0.86 : 1; a = g.al[i];
    r = (A[0] + M[0] * l) * a; v = (A[1] + M[1] * l) * a; b = (A[2] + M[2] * l) * a; up = g.up[i]; so = g.so[i];
    if (gr > 0.02 && k === 3 && so < gr * 1.25 - 0.15) { q = so < gr * 0.7 - 0.15 ? G0 : G1; r = q[0]; v = q[1]; b = q[2]; }
    if (sl > 0.02 && up > 0.35 && so < sl * 0.72) { q = so < sl * 0.5 ? S0 : S1; r = q[0]; v = q[1]; b = q[2]; }
    if (hl > 0.02 && up > 0.3 && so < hl * 0.55) { q = l > 0.4 ? W0 : W1; r = q[0]; v = q[1]; b = q[2]; }
    if (sn > 0.02 && up + so * 0.35 > 1.3 - sn * 0.95) { q = l < 0.4 ? W1 : W0; r = q[0]; v = q[1]; b = q[2]; }
    q = g.la[i] * la; if (q > 0.01) { r += (LC[0] - r) * q; v += (LC[1] - v) * q; b += (LC[2] - b) * q; }
    q = p * 3; F[q] = r > 255 ? 255 : r; F[q + 1] = v > 255 ? 255 : v; F[q + 2] = b > 255 ? 255 : b;
  }
}
function planetPx(g, C4, dk, D, N, al) { var i, q, l, c; for (i = 0; i < g.pl.length; i++) { q = g.pl[i]; l = q[3] * (D + N) + q[4] * (1 - D - N); c = C4[q[2]]; px(PLX + q[0], PLY + q[1], l > 0.28 ? c : l > 0.08 ? mix(c, dk, 0.35) : l > -0.12 ? mix(c, dk, 0.65) : mix(c, dk, 0.86), q[5] * al); } }
/* rx, rg: a soft glow that runs along the drift, brightest in its denser strands */
function cloudPx(N, c, dx, a, T, gl, wc, rx, rg) {
  var x, y, u, v, n, m, e, k, t, i, j, z, q, p = c.fx[c.gi] || c.fx[0], F = fb;
  for (y = 0; y < c.h; y++) for (x = 0; x < c.w; x++) { i = c.x + dx + x; j = c.y + y; if (i < 0 || i >= W || j < 0) continue;
    u = x / c.w * 2 - 1; v = y / c.h * 2 - 1 + 0.45 * u + (N[((c.sd & 63) << 8) + (x * 2 + c.sd & 255)] - 0.5) * 0.7; e = (1 - u * u) * (1 - v * v); if (u * u >= 1 || v * v >= 1) continue;
    n = N[(((y * 3 + (x >> 2) + c.sd) & 63) << 8) + ((x + y + c.sd * 7) & 255)]; m = a * MT.min(0.72, e * (0.25 + 1.15 * n)); if (m < 0.03) continue;
    t = clamp(2.9 - v * 1.3 - u * 0.6 + (n - 0.5) * 2.4, 1, 4.99); k = t | 0; t -= k; i = (j * W + i) * 3; q = gl > 0.02 ? clamp(1 - MT.sqrt((x - p[0]) * (x - p[0]) * 0.5 + (y - p[1]) * (y - p[1]) * 1.6) / 14, 0, 1) * gl : 0; var r2 = 1e-9; if (rg > 0.01) { z = 1 - MT.abs(i - rx - (y - 12) * 0.5) / 11; if (z > 0) { r2 = rg * z * z * (3 - 2 * z) * clamp(n * 2.4 - 0.5, 0, 1); q = MT.min(1, q + r2); } }
    for (z = 0; z < 3; z++) { var col = T[k][z] + (T[k + 1][z] - T[k][z]) * t; col += (wc[z] - col) * q; F[i + z] += (col - F[i + z]) * MT.min(0.9, m + q * e * 0.3 + r2 * MT.min(1, e * 2) * 0.4); } }
}
/* storm: one heavy wall of dust, deepest at the right, torn along its lower edge */
function wallPx(g, off, v, c) {
  if (v < 0.02) return; var x, y, e, q, i, k, F = fb, N = g.nz, T = g.st, o = off | 0; for (x = 0; x < W; x++) { q = x + o; e = 15 + 13 * smooth01(x, 30, 100) + (T[(20 << 8) + (q & 255)] - 0.5) * 10 + (N[(9 << 8) + (q * 2 & 255)] - 0.5) * 7 - 44 * (1 - smooth01(v * 1.6 - (127 - x) * 0.0045, 0, 1));
    for (y = 0; y < e && y < H; y++) { k = T[((y * 2 & 63) << 8) + (x + o + (y >> 1) & 255)] + (e - y < 3 ? -0.3 : 0); k = c[k < 0.3 ? 0 : k < 0.46 ? 1 : k < 0.62 ? 2 : 3]; i = (y * W + x) * 3; F[i] = k[0]; F[i + 1] = k[1]; F[i + 2] = k[2]; } }
}
/* solar wind: thin fast streaks, and curtains of plasma over the ridge */
function streamPx(g, t, v, c, c2) { if (v < 0.03) return; var i, x, y, n, j, a; for (i = 0; i < 26; i++) { if (i > v * 26) break; n = 8 + hsh(i * 3.7) * 22; x = (hsh(i * 9.1) * 200 + t * (22 + 16 * hsh(i * 2.3))) % 200 - 36; y = 4 + (i * 2.37 % 59) + 1.6 * MT.sin(x * 0.03 + i); a = (y < 18 && x < 62 ? 0.3 : 0.72) * v; for (j = 0; j < n; j++) if (y < 27 || y > 62 || ellq(x - j, y, 45, 34, 17) > 1) px(x - j, y - j * 0.12 + 0.5, j < 3 ? c2 : c, a * (1 - j / n)); /* the pit lies sheltered */ } }
function plasmaPx(g, t, v, c, c2, dark) {
  if (v < 0.02) return; var x, y, h, b, a, k, N = g.st, q; for (x = 44; x < W; x++) { b = (x < 66 ? 34 - (66 - x) * 0.1 : g.top[x]) - 2; q = N[(12 << 8) + ((x + t * 5) & 255)]; h = 7 + 12 * q + 3 * MT.sin(x * 0.21 - t * 1.3); a = (0.35 + 0.65 * N[(40 << 8) + ((x * 3 - t * 9) & 255)]) * v * smooth01(x, 44, 62); for (y = 0; y < h; y++) { k = 1 - y / h; px(x, b - y - 1.5 * MT.sin(x * 0.12 + t * 0.5), y > h * 0.55 ? c2 : c, a * (k > 0.6 ? 0.8 : k > 0.3 ? 0.55 : 0.28) * dark); } }
}
/* dust that the wind tears off a rock */
function tailPx(g, t, x, y, r, v, c) { if (v < 0.03) return; var i, j, n, s, yy; for (j = -r; j <= r; j++) { n = (16 + 14 * g.nz[((j * 5 + 40 & 63) << 8) + (t * 14 & 255)]) * v; s = MT.sqrt(MT.max(0, r * r - j * j)); for (i = 0; i < n; i++) { if (g.nz[((j * 6 + 90 & 63) << 8) + ((i * 4 - t * 60) & 255)] < 0.36 + 0.4 * i / n) continue; yy = y + j * (1 + i * 0.012) - i * 0.12; px(x + s + i - 1, yy, c, (1 - i / n) * 0.75 * v); } } }
/* grains that fall: each one starts and stops only at the top, so nothing blinks out. P: count, speed.. */
function pool(n) { return { on: new Uint8Array(n), q: new Float64Array(n), j: new Float64Array(n), n: n }; }
function tick(P, i, rate, dt, want, first) { if (first) { P.q[i] = hsh(i * 7.13 + 0.3); P.j[i] = MT.floor(hsh(i * 3.3) * 900); P.on[i] = want ? 1 : 0; } P.q[i] += rate * dt; if (P.q[i] >= 1) { P.q[i] -= MT.floor(P.q[i]); P.j[i] = (P.j[i] + 1) % 997; P.on[i] = want ? 1 : 0; } return P.on[i]; }
function land(g, x, h) { x = clamp(MT.round(x), 0, 127); return x < 44 ? 70 : MT.max(g.top[x], 0) + (h < 0.35 ? h * 6 : h * (60 - g.top[x])); }
/* rain: glittering grit from the crumbling rock */
function gritPx(S, dt, amt, kind, c, c2, first, front) {
  var P = kind ? S.pd : S.pr, i, x, y, y1, q, x0, g = S.g, n = P.n, h, l, xx, k; for (i = 0; i < n; i++) {
    if (front) { if (!P.on[i]) continue; } else if (!tick(P, i, (kind ? 1.05 : 0.5) * (0.85 + 0.3 * hsh(i)), dt, i < amt * n, first)) continue; h = hsh(i * 3.1 + P.j[i] * 0.77); if ((h > 0.35) !== front) continue;
    x0 = kind ? 48 + 78 * hsh(i * 1.9 + P.j[i] * 1.31) : 46 + 78 * hsh(i * 1.9 + P.j[i] * 1.31); y1 = MT.min(62, land(g, x0, h)); q = P.q[i]; k = 0.8; x = x0; var xs = kind ? x0 < 98 ? 58 + (x0 - 48) * 0.78 : 100 + (x0 - 98) * 0.95 : 66 + (x0 - 46) * 0.5, ys = 5 + 8 * hsh(i * 4.7 + P.j[i]); if (q < k) x = xs + (x0 - xs) * MT.min(1, q / k * 1.25);
    if (q < k) { y = ys + (y1 - ys) * (q / k) * (0.6 + 0.4 * q / k); l = kind ? 5 : 3; for (var j = 0; j < l; j++) if (y - j > ys - 1) px(x + (kind ? 0 : j * 0.3), y - j, j ? c : c2, kind ? 0.92 - j * 0.12 : 1 - j * 0.3); }
    else { q = (q - k) / (1 - k); xx = 3 * q; y = y1 - 5 * q * (1 - q) * 2; px(x - xx, y, c2, 1); if (kind) px(x + xx + 1, y + 0.5, c, 1); }
  }
}
/* hail: white lumps of ice; the pull is weak, so they bounce high and slowly */
function hailPx(S, dt, amt, c, c2, first) {
  var P = S.ph, i, q, x, y, y1, h, b, g = S.g, s, vx; for (i = 0; i < P.n; i++) { if (!tick(P, i, 0.22 + 0.08 * hsh(i), dt, i < amt * P.n, first)) continue; h = hsh(i * 3.1 + P.j[i] * 0.77); s = i % 3 ? 2 : 1; vx = -6 + 12 * hsh(i * 5 + P.j[i]); x = 52 + 70 * hsh(i * 1.9 + P.j[i] * 1.31); y1 = MT.min(61, land(g, x, h)); q = P.q[i] * 4.2;
    if (q < 1) y = 8 + (y1 - 8) * q * (0.5 + 0.5 * q); else if (q < 2.5) { b = (q - 1) / 1.5; y = y1 - 15 * 4 * b * (1 - b) * 0.8; x += vx * b; } else if (q < 3.5) { b = q - 2.5; y = y1 - 5 * 4 * b * (1 - b); x += vx * (1 + b * 0.4); } else { y = y1; x += vx * 1.4; }
    rect(x, y - s + 1, s, s, c); if (s > 1) px(x + 1, y, c2); }
}
/* snow and sleet: ice grains from a comet, drifting */
function flakePx(S, dt, amt, kind, c, c2, first, front) {
  var P = kind ? S.pl : S.ps, i, q, x, y, z, a; for (i = 0; i < P.n; i++) { if (front) { if (!P.on[i]) continue; } else if (!tick(P, i, (kind ? 0.24 : 0.085) * (0.8 + 0.5 * (i % 3) / 2), dt, i < amt * P.n, first)) continue; z = i % 3; if ((z > 0) !== front) continue; q = P.q[i]; x = 150 * hsh(i * 1.9 + P.j[i] * 1.31) - 6 - q * (kind ? 14 : 22) + 2 * MT.sin(S.ck * 0.6 + i); y = -3 + q * 70; a = x < 62 && y < 18 ? 0.5 : 0.95;
    if (kind) { if (i & 1) { px(x, y, c2, a); px(x + 0.4, y - 1, c, a * 0.7); px(x + 0.8, y - 2, c, a * 0.4); } else rect(x, y, 1 + (z > 1 ? 1 : 0), 1, c, a); } else rect(x, y, z > 1 ? 2 : 1, z > 1 ? 2 : 1, c, a); }
}
/* gravel that pours over the lips: broken streams */
function spillPx(t, v, c, c2) { if (v < 0.05) return; var i, y, x, q, L = [[70, 36.5, 7], [71, 36.5, 7], [97, 34, 9], [98, 34, 9], [99, 34, 8], [114, 38, 7], [57, 47, 17], [55, 50, 14], [60, 46, 9], [52, 55, 9], [82, 59, 5], [83, 59, 5], [85, 59, 5]]; for (i = 0; i < L.length; i++) { q = L[i]; for (y = 0; y < q[2] * v; y++) { x = hsh(MT.floor(y * 0.7 - t * 9 - i * 5) * 1.3 + i * 31); if (x < 0.45) continue; px(q[0] - (i > 5 && i < 10 ? y * 0.45 : 0), q[1] + y, x > 0.68 ? c2 : c); } } }
function iciPx(g, v, c, c2) { if (v < 0.04) return; var i, x, y, n, j; for (i = 0; i < 17; i++) { x = 60 + i * 3.7 + hsh(i) * 1.5; q0 = (x - CX) / 33; y = CY - 13 * MT.sqrt(MT.max(0, 1 - q0 * q0)) + 0.6; n = MT.round((1.4 + 4 * hsh(i * 3.7)) * v); for (j = 0; j < n; j++) { px(x, y + j, j < n - 1 ? c : c2); if (j < n - 2) px(x + 1, y + j, c2); } } }
var q0 = 0.5;

/* ---------- the mine ---------- */
function arcX(r, j) { return MT.sqrt(MT.max(0, r * r - j * j)); }
function domePx(cx, by, r, K, sh, wi) { /* a glass dome with white ribs on an orange foot; steel lids slide up from the foot */
  var j, x, w, l, c, h = r - 1; for (j = 0; j < h; j++) { w = MT.round(arcX(r, (j + 0.2) * r / h)); for (x = -w; x <= w; x++) { l = -x / (r + 0.5) * K.dx + j / h * 0.45; if (j > h - 2 || MT.abs(x) === w || x === 0 || (r > 5 && MT.abs(x) === 4 && j < h - 2)) c = l > 0.1 ? K.w0 : K.w2; else c = wi > 0.02 ? mix(l > 0.3 ? K.gl : K.gd, K.wn, wi * 0.85) : l > 0.34 ? K.gl : l > 0 ? K.gm : K.gd; if (j < sh * (h - 1)) c = x === 0 || MT.abs(x) === 4 ? K.m3 : l > 0.1 ? K.m1 : K.m2; px(cx + x, by - 2 - j, c); } }
  hl(cx - r - 1, by - 1, r * 2 + 3, K.o1); hl(cx - r - 1, by, r * 2 + 3, K.o2);
}
function minePx(S, g, K, t) {
  var i, j, x, y, a, q = S.drill, wk = S.wk;
  /* cables lie on the floor */ for (x = 84; x < 116; x++) px(x, 55 + 1.4 * MT.sin(x * 0.2), K.sh, 0.5);
  /* silo */ for (x = 0; x < 6; x++) for (y = 0; y < 12; y++) px(86 + x, 43 + y, x < 2 ? K.w0 : x < 5 ? K.w1 : K.w3); hl(85, 42, 8, K.o1); hl(86, 49, 6, K.o2); rect(88, 45, 1, 3, K.cr);
  /* derrick: two straight legs, three braces */ for (y = 0; y < 23; y++) { a = MT.round(5 * (y / 22)); px(101 - a, 31 + y, K.o1); px(103 + a, 31 + y, K.o1); } [5, 20].forEach(function (y) { a = MT.round(5 * y / 22); hl(102 - a, 31 + y, a * 2 + 1, K.o2); }); rect(100, 29, 5, 2, K.o1); rect(100, 31, 5, 1, K.o3);
  /* the drill string goes slowly down and is drawn up again */ y = 34 + 8 * S.dy; rect(101, y, 3, 4, K.w0); rect(103, y, 1, 4, K.w2); for (j = y + 4; j < 53; j++) px(102, j, (j + MT.floor(q * 6)) % 3 ? K.w3 : K.w0); rect(101, 53, 3, 1, K.w2);
  /* ore belt up to the silo */ for (i = 0; i <= 8; i++) { x = 99 - i; y = 52 - i * 1.4; px(x, y + 1, K.w3); px(x, y + 2, K.m2); px(x, y + 3, K.m3); } for (i = 0; i < 3; i++) { a = (S.belt + i / 3) % 1; x = 98 - a * 8; rect(x, 52 - a * 11.2, 2, 1, K.cr); px(x, 51 - a * 11.2, K.c2); }
  /* domes */ domePx(76, 55, 7, K, S.shut, S.lit); domePx(65, 52, 3, K, S.shut, S.lit);
  /* pad and its lights */ for (x = -6; x <= 6; x++) for (y = -1; y <= 1; y++) if (x * x / 42 + y * y / 2.4 < 1) px(113 + x, 54 + y, y < 0 ? K.w1 : y ? K.m2 : K.m1); hl(109, 55, 9, K.m3); for (i = 0; i < 5; i++) { a = (S.ck * 0.5 - i * 0.16) % 1; a = a < 0 ? a + 1 : a; px(107 + i * 3, 55 + (i % 4 ? 1 : 0), mix(K.o1, '#fff4c0', a < 0.3 ? 1 : 0.25)); }
  /* lamp posts */ for (i = 1; i < 2; i++) { x = 120; y = 41; vl(x, y + 1, 10, K.m3); rect(x - 1, y, 3, 1, S.lit > 0.5 ? K.ll : K.w1); }
  /* sparks at the bit */ if (wk > 0.05) for (i = 0; i < 9; i++) { a = (S.ck * (1.5 + hsh(i)) + hsh(i * 5)) % 1; if (i > 9 * wk) break; x = 102 + (hsh(i * 3 + MT.floor(S.ck * (1.5 + hsh(i)) + hsh(i * 5)) * 1.7) - 0.5) * 15 * a; y = 54 - 9 * a * (1.3 - a); px(x, y, a < 0.4 ? '#fffbe0' : a < 0.75 ? '#ffd860' : '#ff9040'); } if (wk > 0.3) { px(101, 54, '#fff4b0'); px(103, 54, '#fff4b0'); px(102, 54, '#ffffff'); }
}
function crystals(g, t, K, a) { var i, q, h, x, y, j, p; for (i = 0; i < g.cry.length; i++) { q = g.cry[i]; h = q[2]; p = 0.5 + 0.5 * MT.sin(t * 0.8 + i * 1.9); for (j = 0; j <= h; j++) { px(q[0], q[1] - j, j === h ? K.c2 : K.cr); if (j < h) px(q[0] + 1, q[1] - j, K.c3); } px(q[0] - 1, q[1], K.c3); if (a > 0.05) for (y = -4; y <= 4; y++) for (x = -5; x <= 5; x++) { j = 1 - MT.sqrt(x * x + y * y * 1.7) / 5.5; if (j > 0) px(q[0] + x, q[1] - 1 + y, K.cr, MT.ceil(j * 3) / 3 * 0.34 * a * (0.55 + 0.45 * p)); } } }
/* the ore barge, on its tether */
function bargePx(S, g, K, x, y, sw) {
  var i, u, bx = MT.round(x), by = MT.round(y), n = 14, ax = 113, ay = g.top[113] + 0.5; for (i = 0; i <= n; i++) { u = i / n; px(bx + (ax - bx) * u + MT.sin(u * PI) * sw * 2, by + 4 + (ay - by - 4) * u, i & 1 ? K.w2 : K.m3); }
  rect(bx - 8, by, 17, 1, K.o1); rect(bx - 8, by + 1, 17, 2, K.w1); rect(bx - 7, by + 3, 15, 1, K.w3); rect(bx - 8, by + 1, 2, 2, K.o2); rect(bx + 6, by + 1, 3, 2, K.m2); px(bx - 3, by + 2, K.m3); px(bx + 1, by + 2, K.m3); px(bx + 4, by + 2, K.m3);
  [[-6, 1], [-5, 2], [-4, 2], [-3, 3], [-2, 2], [0, 1], [1, 2], [2, 3], [3, 2], [4, 1]].forEach(function (q, i) { for (var j = 1; j <= q[1]; j++) px(bx + q[0], by - j, i % 3 === 1 ? K.c2 : i % 3 ? K.cr : K.c3); }); rect(bx + 6, by - 2, 2, 2, K.w1);
  px(bx - 9, by + 1, S.ck % 2 < 1 ? '#ff5048' : K.o3); px(bx + 9, by + 1, (S.ck + 1) % 2 < 1 ? '#50ff9c' : K.m3);
}
function dronePx(x, y, K, load, th, dir, lit) {
  var bx = MT.round(x), by = MT.round(y), i; rect(bx - 4, by - 1, 9, 3, K.y1); rect(bx - 4, by + 1, 9, 1, K.y2); rect(bx - 2, by - 2, 5, 1, K.w1); rect(bx - 1, by, 3, 1, K.m3); rect(bx - 5, by - 1, 1, 3, K.m2); rect(bx + 5, by - 1, 1, 3, K.m2); px(bx + (dir > 0 ? 4 : -4), by, lit > 0.3 ? '#fffce0' : K.w0);
  if (th > 0.05) for (i = 0; i < 5; i++) px(bx - dir * (6 + i), by + (i & 1 && MT.floor(x) & 1 ? 1 : 0), i < 2 ? '#e8ffff' : '#60c8ff', (1 - i / 6) * th);
  if (load) { px(bx, by + 2, K.m3); px(bx, by + 3, K.m3); rect(bx - 1, by + 4, 3, 3, K.cr); px(bx, by + 4, K.c2); px(bx, by + 5, K.c2); px(bx, by + 7, K.c3); px(bx + 1, by + 6, K.c3); }
}
/* the drone's round: from the slate rock to the pad with a crystal, back for the next one */
function droneAt(S, p) { var u, a, b, ph = S.hx, py = S.hy; S.dl = 1; S.dth = 0; S.dd = 1; S.dcut = 0;
  if (p < 4) { S.dx = ph + 18; S.dyy = py - 1 + 0.6 * MT.sin(p * 1.7); S.dcut = p > 0.6 && p < 3.6 ? 1 : 0; S.dl = p > 3.6 ? 1 : 0; return; }
  if (p < 14) { u = smooth01(p, 4, 14); S.dth = p < 12 ? 1 : 0.3; } else if (p < 17) { S.dx = 113; S.dyy = 51; S.dl = p < 15.5 ? 1 : 0; if (p < 15.5) S.dyy = 47; else S.dyy = 47 + 4 * smooth01(p, 15.5, 17); return; } else if (p < 26) { u = 1 - smooth01(p, 17, 26); S.dl = 0; S.dth = p > 18 ? 1 : 0.3; S.dd = -1; }
  a = ph + 18; b = py - 1; q0 = S.dl ? 47 : 51; S.dx = a + (113 - a) * u; S.dyy = b + (q0 - b) * u - 4 * 21 * u * (1 - u) * (0.75 + 0.25 * (1 - u)); }
/* a comet with a fan of a tail; sp: spread */
function cometPx(g, t, x, y, len, sp, c, c2, a) { if (a < 0.02 || x < -len || x > W + 8) return; var i, j, h, q; for (i = 1; i < len; i++) { h = 1 + i * sp; for (j = -h; j <= h; j++) { q = g.nz[(((j / h * 9 + 20) * 2 & 63) << 8) + ((i * 2 - t * 26) & 255)]; q = (1 - i / len) * (1 - MT.abs(j) / (h + 1) * 0.6) * (q > 0.55 ? 1 : q > 0.4 ? 0.7 : 0.42); px(x + i, y - i * 0.34 + j, i < 9 ? c2 : c, a * q * 0.9); } } rect(x - 1, y - 1, 3, 3, c2, a); px(x - 2, y, c2, a); px(x, y - 2, c2, a * 0.7); px(x, y + 2, c2, a * 0.7); }

function beamPx(ca, sa, a, c) { var x, y, u, d, w, i, F = fb; for (y = 0; y < 34; y++) for (x = 0; x < 100; x++) { u = (x - 81) * ca + (y - 20) * sa; if (u < 2 || u > 78) continue; d = MT.abs((x - 81) * sa - (y - 20) * ca); w = 0.7 + u * 0.075; d = w + 0.5 - d; if (d <= 0) continue; if (d > 1) d = 1; w = MT.ceil((1 - u / 78) * 6) / 6 * 0.5 * a * d * (x < 60 && y < 18 ? 0.6 : 1); i = (y * W + x) * 3; F[i] += (c[0] - F[i]) * w; F[i + 1] += (c[1] - F[i + 1]) * w; F[i + 2] += (c[2] - F[i + 2]) * w; } }
var MIDS = [['och', 0, 50, 2.4, 0.16, 1], ['ice', 70, 21, 1.6, -0.2, 0.7], ['mal', 118, 56, 3, -0.12, 1], ['rose', 40, 24, 1.3, 0.24, 0.6], ['rust', 150, 45, 1.9, 0.3, 0.8], ['och', 91, 28, 1.1, -0.15, 0.4, 0, '#80a0d8'], ['mal', 24, 60, 3.6, 0.1, 1, 0, '#c87cc8'], ['rust', 182, 33, 1.5, -0.25, 0.6, 0, '#f0c060'], ['ice', 165, 58, 2.7, 0.2, 0.9, 0, '#f0885c']];
W3.add({
  id: 'asteroidbelt', name: 'Asteroid Belt',
  how: 'Adrift in a dense, colourful asteroid belt. Great rocks tumble at four depths; each is a true solid, cut and dented, lit by one small sun, so the shadows in its craters turn as it rolls. The coral giant in front holds a small unmanned mine in a terraced crater: domes, a drill with sparks, a belt of glowing ore, a drone that hauls crystals, a tethered barge. Rocks collide, a comet passes, one rock rolls by close to us. Weather is belt weather: dust, solar wind, crumbling rocks, a shattered ice boulder, comet snow, charged dust, a racing swarm.',
  ev: [],
  draw: function (c, o) {
    var k = wk(c, o), S = c.st.sp_abelt, g = geo(), x, y, i, j, q, a, t = k.t, dt = k.dt, first = !S;
    if (!S) S = c.st.sp_abelt = { g: g, v: new Float64Array(12), w: new Float64Array(12), vv: new Float64Array(12), bx: new Float64Array(3), sc: 0, since: 1e-9, el: k.el + 1e-9, ck: 1e-9, dr: 20 + 1e-9, sw: 1e-9, ev: 0.5, dp: 4.5 + 1e-9, drill: 1e-9, dy: 1e-9, belt: 1e-9, wk: 1e-9, shut: 1e-9, lit: 1e-9, reel: 1e-9, snow: 1e-9, slu: 1e-9, hail: 1e-9, gr: 1e-9, ici: 1e-9, big: 1e-9, brk: 1e-9, berg: 1e-9, com: 1e-9, dc: 1e-9, hx: HX + 1e-9, hy: HY + 1e-9, dx: 1e-9, dyy: 1e-9, dl: 1, dth: 1e-9, dd: 1, dcut: 0, cs: 0, co: 99.5, ft: 1.5, fk: 0,
      ra: new Uint8Array(W * H), rd: new Float32Array(W * H), rb: new Float64Array(256), rv: new Float64Array(256), rx: -99, ry: -99, sky: new Float32Array(H * 3), pr: pool(150), pd: pool(120), ph: pool(46), ps: pool(110), pl: pool(80), psw: pool(26), LU: {}, sfl: 1e-9, evw: 1e-9, evh: 0 };
    var sc = o.page && IX[o.page] !== undefined ? IX[o.page] : k.wx === 'clear' ? (k.wind > (S.sc === 2 ? 16 : 20) ? 2 : 0) : k.wx === 'cloudy' ? 3 : k.wx === 'rain' ? 5 : k.wx === 'snow' ? 9 : 11;
    if (first) { S.v[sc] = 1; S.sc = sc; } if (S.sc !== sc) { S.since = 1e-9; S.sc = sc; } S.since += dt; S.el += clamp(k.el - S.el, -0.06 * dt, 0.06 * dt); k.el = S.el; S.ck += dt;
    var w = S.w, v = S.vv, sum = 1e-7; for (i = 0; i < 12; i++) { S.v[i] = clamp(S.v[i] + (i === sc ? 1 : -1) * dt / 10, 0, 1); v[i] = S.v[i] * S.v[i] * (3 - 2 * S.v[i]); sum += v[i]; } for (i = 0; i < 12; i++) w[i] = v[i] / sum;
    var D = num3(k, 1, 0, 0), U = num3(k, 0, 1, 0), N = num3(k, 0, 0, 1), dw = [D, U, N], late = S.since > 4 || first;
    function col(n) { var r = 1e-7, g = 1e-7, b = 1e-7, i, j, c, m; for (i = 0; i < 12; i++) if (w[i] > 0.001) for (j = 0; j < 3; j++) if (dw[j] > 0.001) { c = PAL[i][j][n]; m = w[i] * dw[j]; r += c[0] * m; g += c[1] * m; b += c[2] * m; } return [r, g, b]; }
    function k3(d, u, n) { d = C(d); u = C(u); n = C(n); return [d[0] * D + u[0] * U + n[0] * N, d[1] * D + u[1] * U + n[1] * N, d[2] * D + u[2] * U + n[2] * N]; }
    function eas(key, to, up, dn) { S[key] = first ? to + 1e-9 : S[key] + clamp(to - S[key], -dt / dn, dt / up); return S[key]; }
    function sm(T) { var r = 1e-7, i; for (i = 0; i < 12; i++) r += T[i] * w[i]; return r; }
    var sa = col(0), sb = col(1), sl = col(2), lg = col(3), am = col(4), la = col(5), WH = [255, 252, 255], flat = sm(FLAT), fog = v[4], dark = U * 0.8 + N, on = function (n) { return sc === n && late ? 1 : 0; };
    eas('snow', on(9), 11, 12); eas('slu', on(8), 11, 11); eas('hail', on(7), 12, 10); eas('gr', on(6), 14, 14); eas('ici', on(8), 14, 9); eas('shut', SHUT[sc], 3, 4); eas('reel', REEL[sc], 7, 9); eas('lit', clamp(dark * 1.4 + (sc === 4 || sc === 6 || sc === 11 || sc === 3 && 0 ? 0.8 : 0), 0, 1), 2.5, 3);
    eas('big', sc === 5 || sc === 6 ? 1 : 0, 9, 9); eas('brk', sc === 6 ? 1 : 0, 9, 7); eas('berg', sc === 7 ? 1 : 0, 9, 8); eas('com', sc === 9 ? 1 : 0, 14, 10); eas('dc', sc === 8 ? 1 : 0, 10, 9); eas('wk', sc === 11 || sc === 10 || sc === 6 ? 0 : 1, 3, 3);
    var rn = eas('evw', 1, 1, 1), I = sm([1, 1, 1.5, 1, 0.8, 1, 1, 1, 1, 0.8, 0.8, 2.6]); S.dr += dt * I; S.sw += dt * (1 + 2 * v[2] + 2 * v[11]);
    S.drill += dt * S.wk; S.dy = 0.5 - 0.5 * MT.cos(S.drill * 0.5); S.belt = (S.belt + dt * 0.16 * S.wk) % 1; S.hx = HX + 2.4 * MT.sin(S.ck * 0.11); S.hy = HY + 1.4 * MT.sin(S.ck * 0.16 + 1);
    /* drone: it finishes its trip and waits on the pad while the weather is bad */
    if (first && PARK[sc]) S.dp = 17; if (!(PARK[sc] && S.dp >= 17 && S.dp < 17.2)) S.dp += dt; if (S.dp >= 26) S.dp -= 26; droneAt(S, S.dp);
    /* flashes: soft, from inside the dust, every 6 s */
    S.ft += dt; if (S.ft >= 6.2) { S.ft -= 6.2; S.fk = (S.fk + 1) % 12; } q = S.ft; var fla = v[10] < 0.05 ? 0 : (smooth01(q, 0, 0.35) * (1 - smooth01(q, 0.6, 1.9)) + 0.45 * smooth01(q, 2.2, 2.5) * (1 - smooth01(q, 2.6, 3.6))) * v[10], ru = smooth01(q, 0.5, 0.9) * (1 - smooth01(q, 1.7, 2.3)) * v[10], ra = 60 + 26 * hsh(S.fk * 3.7), rux = S.fk & 1 ? ra + 17 * (q - 0.5) : 172 - ra - 17 * (q - 0.5);
    /* passing giants (partly) and their shadows; a rock close by */
    for (i = 0; i < 3; i++) { x = 166 - (S.ck * 5.2 + i * 57 + 34) % 171; S.bx[i] = x; } S.ev += dt; var nq = S.ev % 47; nq = nq > 25 && nq < 38 ? (nq - 25) / 13 : -1; if (nq >= 0 && nq < 0.02) S.evh = sc === 11 || sc === 6 ? 0 : 1; if (nq < 0) S.evh = first ? 0 : S.evh; var near = nq >= 0 && S.evh ? smooth01(nq, 0, 0.3) * (1 - smooth01(nq, 0.6, 1)) : 0;

    var fl = fla * 0.35, amb = [am[0], am[1], am[2]], lgt = [lg[0], lg[1], lg[2]], sS = mix(sl, WH, 0.75 * D + 0.35 * U + 0.4 * N), sS2 = mix(am, WH, 0.42 * D + 0.2 * U + 0.22 * N), vg = k3('#58f0e0', '#60ffe0', '#60fff0');

    /* ---------- sky ---------- */
    q = S.sky; for (y = 0; y < H; y++) { a = (MT.floor(y / 4) * 4 + 2) / H; j = a < 0.5 ? a * 2 : (a - 0.5) * 2; for (i = 0; i < 3; i++) q[y * 3 + i] = a < 0.5 ? sa[i] + (sb[i] - sa[i]) * j : sb[i] + (sl[i] - sb[i]) * j; } skyPx(q);
    a = (N + 0.4 * U) * sm(STAR); if (a > 0.03) for (i = 0; i < g.star.length; i++) { q = g.star[i]; px(q.x, q.y, q.c > 0.7 ? '#ffe0b8' : '#e8f0ff', a * q.b * (0.8 + 0.2 * MT.sin(t * 0.8 + q.p)) * (q.x < 62 && q.y < 18 ? 0.5 : 1)); }
    lanePx(g, S.dr * 0.8, la, mix(la, sb, 0.4), sm(LANE) * (0.85 * D + 0.9 * U + 0.8 * N));
    var sx = MT.round(77 * D + 12 * U + 4 * N), sy = MT.round(9 * D + 27 * U + 88 * N), sv = sm(SUNV), sr = sm(RAYV) * (D + U); if (sv * (D + U) > 0.02 && (S.rx !== sx || S.ry !== sy)) rayMap(S, sx, sy);
    /* rocks: places first, because they cut the rays */
    var mx = []; for (i = 0; i < 9; i++) { q = MIDS[i]; mx.push(170 - (q[1] + S.dr * q[3]) % 200); }
    var co = (S.ev + 3) % 33, ca = co < 7 ? co / 7 : 1, cA = [57 + 18 * ca - 2, -12 + 26 * ca], cB = [139 - 58 * ca, 26 - 10 * ca]; if (first || co < S.co) S.cs = MEET[sc]; S.co = co;
    if (sr > 0.02) { S.rb.fill(999); block(S, S.hx, S.hy, 11.5); for (i = 0; i < 9; i++) block(S, mx[i], MIDS[i][2], SPEC[MIDS[i][0]].r); if (v[1] > 0.3) for (i = 0; i < 3; i++) block(S, S.bx[i], pasY(S.bx[i], i), 7); if (co < 7 && S.cs) { block(S, cA[0], cA[1], 5); block(S, cB[0], cB[1], 5); } rayPx(S, mix(lg, k3('#fff4c8', '#ffc850', '#ffffff'), 0.5), sr * (0.5 * D + 0.72 * U), t, 100 * D + 122 * U + 60); }
    if (sv * (D + U) > 0.02) { aaDisc(sx, sy, 6 * D + 7 * U, k3('#fff4c0', '#ffd060', '#ffffff'), 0.5 * sv * (D + U)); aaDisc(sx, sy, 3.4 * D + 4.4 * U, k3('#fffef0', '#fff2b8', '#ffffff'), sv * (D + U)); }
    planetPx(g, [k3('#f8d8a8', '#e8a070', '#c8c0f0'), k3('#e8a878', '#d07068', '#a098e0'), k3('#fff0d0', '#ffd090', '#e8ecff'), k3('#c87868', '#a04868', '#7c74c8')], mix(sa, am, 0.35), D, N, sm(PLV));
    var ve = sm(VEIL), v5 = [mix(sa, am, 0.3), mix(sa, sb, 0.5), sb, mix(sb, sl, 0.5), mix(sl, WH, 0.15 * D)]; q = w[3] + w[4]; if (q > 0.01) veilPx(g, S.dr * 1.6, MT.min(1, q * 1.3) * 0.95, [mix(sa, sb, 0.2), mix(sa, sb, 0.6), sb, mix(sb, sl, 0.4), mix(sb, sl, 0.8)], H, 0); q = w[5] + w[6]; if (q > 0.01) veilPx(g, S.dr * 2.2, MT.min(1, q * 1.3) * 0.92, [mix(sa, sb, 0.12), mix(sa, sb, 0.36), mix(sa, sb, 0.7), sb, mix(sb, sl, 0.4)], H, 1); q = w[8] + w[9] * 0.6 + w[11] * 0.3; if (q > 0.01) veilPx(g, S.dr * 2.2, MT.min(1, q * 1.3) * 0.92, v5, H, 2);
    if (v[3] > 0.02) { q = (S.ck * 2.4 + 64) % 176; rock('loom', q / 176 * 2.55, 156 - q, 14 - (1 - v[3]) * 60, null, 0.26, 1, 1, 0.1); }
    if (v[11] > 0.01) wallPx(g, S.dr * 2.4, v[11], [mix(sa, '#201028', 0.42), mix(sa, '#201028', 0.18), mix(sa, sb, 0.35), mix(sb, sl, 0.22)]);
    if (v[10] > 0.01) { var T5 = CLC.map(function (r) { return r && k3(r[0], r[1], r[2]); }); q = k3('#fffdf0', '#fff0c8', '#e8ecff'); for (i = 0; i < 2; i++) { CLOUDS[i].gi = i ? 0 : S.fk % 4; cloudPx(g.nz, CLOUDS[i], MT.round((1 - v[10]) * (i ? 42 : 74)), v[10], T5, fla * (i ? 0.7 : 1), q, rux, ru * 0.9); } for (x = 0; x < 26; x++) for (y = 0; y < 9; y++) if (g.nz[((y >> 1) + 9 << 8) + (x * 5 + y * 3 + (S.ck * 4 | 0) & 255)] > 0.42) px(68 + x - y * 0.8, 25 + y, T5[2], v[10] * v[10] * 0.42 * (1 - y / 9)); }
    if (S.com > 0.005) cometPx(g, S.ck, 74 + (1 - S.com) * 74 - 3 * MT.sin(S.ck * 0.07), 15, 58, 0.3, mix(la, WH, 0.6), WH, 0.95);
    if (S.dc > 0.005) dirty();
    /* the comet of clear evenings and nights */
    q = (S.ev + 27) % 41; if (q < 15) cometPx(g, S.ck, 134 - q * 13, 4 + q * 1.5, 26, 0.13, mix(lg, k3('#e0f8ff', '#ffe8c0', '#b0f0ff'), 0.7), WH, sm([1, 0.8, 0, 0, 0, 0, 0, 0.7, 0, 0, 0, 0]) * (0.7 * D + U + N) * 0.95);
    /* crumbs along the lane */
    var cr = [mix(am, la, 0.2), mix(lg, la, 0.4)]; for (i = 0; i < 44; i++) { x = (hsh(i * 3.3) * 190 + 190 - S.dr * (0.5 + 0.9 * hsh(i * 1.9)) % 190) % 190 - 20; y = 34 - (x - 64) * 0.2 - 3 * MT.sin(x * 0.045) + (hsh(i * 7.7) - 0.5) * 26; if (x < 62 && y < 19) continue; a = (1 - 0.8 * fog) * (i % 4 ? 0.75 : 1); px(x, y, cr[0], a); if (i % 4 === 0) { rect(x, y, 2, 2, cr[0], a); px(x, y, cr[1], a); px(x + 1, y - 0.2, cr[1], a); } }

    /* ---------- light on stone ---------- */
    function lut(key, hex, hz, dim, flt) {
      if (flt === undefined) flt = flat; var L = S.LU[key] || (S.LU[key] = new Float64Array(105)), A = C(hex), m, u, i, s, l, z, f, gl; for (m = 0; m < 5; m++) for (u = 0; u < 7; u++) for (i = 0; i < 3; i++) { f = TONE[u] * (1 - flt) + 0.48 * flt; s = amb[i] * (0.42 + 0.58 * A[i] / 255) * (0.74 - 0.05 * N); l = lgt[i] * (0.14 + 0.98 * A[i] / 255) * (1 - 0.1 * N); if (m === 1) { l *= 0.9; s *= 0.94; } if (m === 3) { l *= 0.84; s *= 0.9; } z = s + (l - s) * f; if (m === 2) z = z * 0.15 + (u > 4 ? vg[i] * 0.45 + 140 : vg[i]) * 0.85; if (m === 4) z = u > 2 ? sS[i] : sS2[i]; z *= dim; z += (sb[i] * 0.5 + sl[i] * 0.5 - z) * hz; z = z > 255 ? 255 : z; L[(m * AW + u) * 3 + i] = z; } return L; }
    function rock(key, an, x, y, hex, hz, dim, sh, flt) { var R = g.R[key] || (g.R[key] = bake(SPEC[key])); if (x < -R.h || x > 127 + R.h || y < -R.h || y > 63 + R.h) return; rockPx(R, an, x, y, lut(key, hex || KIN[key], hz, dim || 1, flt), D, U, N, MT.max(S.snow, S.slu * 0.7), sh || 1); }
    function pasY(x, i) { return [9, 7, 10][i] + (x > 77 ? (x - 77) * 0.1 : -(77 - x) * (77 - x) * 0.018) - (1 - v[1]) * 40; }
    function dirty() { /* sleet: a dirty comet in pieces, grey tails, melting */ var i, x, y, j, P = [[60, 6, 2], [73, 10, 3], [88, 7, 2], [99, 13, 2], [116, 12, 2]], c1 = mix(sl, WH, 0.4), c2 = mix(sa, am, 0.4), e = (1 - S.dc) * 80; for (i = 0; i < 5; i++) { x = P[i][0] + e + 2 * MT.sin(S.ck * 0.13 + i); y = P[i][1]; for (j = 1; j < 22 - i; j++) { rect(x + j, y - j * 0.36 - (j > 8 ? 1 : 0), 1, 1 + P[i][2] * j / 11, c1, (1 - j / 23) * 0.72); } rect(x - 1, y - 1, P[i][2] + 1, P[i][2], c1); rect(x, y + P[i][2] - 1, P[i][2], 1, c2); px(x - 2, y, c1); } }
    /* two rocks meet and break */
    if (S.cs) { if (co < 7) { rock('rose', S.ck * 0.5, cA[0], cA[1], '#f0a060', 0.12); rock('ice', S.ck * -0.6, cB[0], cB[1], '#c0a0f0', 0.12); } else if (co < 19) smash(co - 7); }
    function smash(u) { var i, a, r, x, y, d; if (u < 0.7) { d = 2 + u * 14; for (i = 0; i < 26; i++) { a = i / 26 * TAU; r = d * (0.6 + 0.5 * hsh(i * 3.1)); px(76 + r * MT.cos(a), 15 + r * 0.7 * MT.sin(a), '#fff8e0', 1 - u); px(76 + r * 0.6 * MT.cos(a), 15 + r * 0.45 * MT.sin(a), '#ffffff', 1 - u); } }
      rock('rust', S.ck * 0.7, 74 - u * 5.5, 16 + u * 1.2, '#f0a060', 0.05); for (i = 0; i < 9; i++) { a = i * 2.4 + 1.6 * hsh(i * 1.3); r = 1 + u * (2.5 + 11 * hsh(i * 3.7 + 0.4)); x = 76 - u * 2.2 + r * MT.cos(a) * 1.3; y = 15 + r * MT.sin(a) * 0.75; rock(i & 1 ? 's1' : 's2', S.ck * (0.8 + hsh(i)) * (i & 2 ? 1 : -1) + i, x, y, i % 3 ? '#f0a060' : '#c0a0f0', 0.05); }
      for (i = 0; i < 26; i++) { a = i * 2.4; r = 1 + u * (4 + 14 * hsh(i * 1.7)); q = MT.sin(S.ck * 3 + i * 2) > 0 ? '#ffffff' : i & 1 ? '#ffe0a0' : '#c8f4ff'; px(76 + r * MT.cos(a) * 1.3, 15 + r * MT.sin(a), q, 0.95); } }
    /* rocks of the middle distance */
    for (i = 8; i >= 0; i--) { q = MIDS[i]; y = q[2] + 1.5 * MT.sin(S.ck * 0.1 + i * 2); if (v[2] > 0.03) tailPx(g, S.ck + i * 9, mx[i], y, SPEC[q[0]].r * 0.8, v[2], mix(la, WH, 0.3)); rock(q[0], S.ck * q[4] * (1 + v[11]), mx[i], y, q[7] || null, clamp((1 - q[5]) * 0.5 + fog * (0.62 - 0.3 * q[5]) + 0.12 * ve, 0, 0.96), 1 - 0.18 * fog, 1, flat * (1 - 0.85 * fog)); }
    if (v[1] > 0.02) for (i = 0; i < 3; i++) rock(['mal', 'och', 'rust'][i], S.ck * [0.13, -0.17, 0.2][i] + i, S.bx[i], pasY(S.bx[i], i), ['#b888c0', '#e09868', '#80a8c8'][i], 0.05);
    if (fog > 0.02) { q = (S.ck + 16) % 60; x = 142 - q * 2.9; if (x > -44) ghost(x, fog); hazePx(g, 0, W, 0, H, fog * (0.62 - 0.12 * U - 0.2 * N), S.dr * 3, mix(sl, WH, 0.15 * D), 11, 0.35); }
    function ghost(x, f) { /* the mystery in the dust: a second mine on a dark rock, only its shape and three lamps */ rock('hulk', clamp((150 - x) / 200, 0, 1) * 0.4, x, 14 - (1 - f) * 50, null, 0.24, 0.95, 1, 0.1); var c = k3('#fff0b0', '#ffe8a0', '#ffecb0'); [[3, 15], [8, 17], [11, 14]].forEach(function (q) { px(x + q[0], q[1] + (150 - x) / 50 - (1 - f) * 50, c, f); px(x + q[0] + 1, q[1] + (150 - x) / 50 - (1 - f) * 50, c, f * 0.6); }); }
    /* the sources: the crumbling rock, the one that breaks open, the ice boulder */
    if (S.big > 0.005) { q = smooth01(S.big, 0, 1); a = smooth01(S.brk, 0, 1); if (a > 0.01) rock('berg', S.ck * 0.02 + 0.5, 100 + 11 * a, 4 - (1 - q) * 30 - (1 - a) * 4, '#c08c94', 0); rock('slate', S.ck * 0.022, 86 - 11 * a, 3 - (1 - q) * 30, '#a48cb8', 0); }
    if (S.berg > 0.005) { q = smooth01(S.berg, 0, 1); for (i = 0; i < 7; i++) { a = [58, 66, 71, 98, 104, 112, 120][i]; rock(i & 1 ? 's1' : 's2', S.ck * (0.3 + 0.2 * hsh(i)) + i, a + 1.5 * MT.sin(S.ck * 0.2 + i), [6, 11, 4, 5, 12, 6, 11][i] - (1 - q) * 30, '#d8f4ff', 0); } rock('berg', S.ck * 0.03, 85, 4 - (1 - q) * 30, null, 0); }

    /* ---------- grains behind, then the slate rock ---------- */
    var gc = k3('#f4f0e8', '#f8d8c8', '#c8dcff'), gd = k3('#9cb0cc', '#a08cb4', '#7894cc'), pc = k3('#e8f0dc', '#e8dca0', '#a8e8d4'), pd = k3('#88aca0', '#8c9c80', '#5c9c98'), wr = v[5] > 0.01 || sc === 5, wd = v[6] > 0.01 || sc === 6, wh = v[7] > 0.01 || sc === 7, ws = v[9] > 0.01 || sc === 9, wl = v[8] > 0.01 || sc === 8, ramp = first ? 1 : smooth01(S.since, 3, 12), sno = k3('#ffffff', '#fff4f0', '#e8f4ff'), slc = k3('#eef4f4', '#ecd8d0', '#c0ccdc'), sld = k3('#8c9cac', '#847890', '#6878a0');
    if (first) { for (i = 0; i < 1; i++) { gritPx(S, 0, sc === 5 ? 1 : 0, 0, gd, gc, true, false); gritPx(S, 0, sc === 6 ? 1 : 0, 1, pd, pc, true, false); hailPx(S, 0, sc === 7 ? 1 : 0, sno, gd, true); flakePx(S, 0, sc === 9 ? 1 : 0, 0, sno, sno, true, false); flakePx(S, 0, sc === 8 ? 1 : 0, 1, slc, sld, true, false); for (j = 0; j < 26; j++) tick(S.psw, j, 0, 0, sc === 11, true); } }
    if (wr) gritPx(S, dt, sc === 5 ? ramp : 0, 0, gd, gc, false, false); if (wd) gritPx(S, dt, sc === 6 ? ramp : 0, 1, pd, pc, false, false); if (ws) flakePx(S, dt, sc === 9 ? ramp : 0, 0, sno, sno, false, false); if (wl) flakePx(S, dt, sc === 8 ? ramp : 0, 1, slc, sld, false, false);
    if (v[2] > 0.03) tailPx(g, S.ck, S.hx, S.hy, 11, v[2], mix(la, WH, 0.35));
    rock('hero', S.ck * 0.17 + 0.25, S.hx, S.hy, null, fog * 0.36 + 0.08 * ve);
    if (dark > 0.05) { a = dark * (1 - fog * 0.5) * (0.24 + 0.05 * MT.sin(S.ck * 0.9)); for (y = -17; y <= 17; y++) for (x = -17; x <= 17; x++) { q = MT.sqrt(x * x + y * y); if (q > 12.5 && q < 17) px(S.hx + x, S.hy + y, vg, a * (1 - (q - 12) / 5)); } }

    /* ---------- the giant and its mine ---------- */
    q = (w[6] * 0.8 + w[4] * 0.5 + w[2] * 0.35) * (1 - 0.3 * U); var A = mix(k3(KIN.giant, '#f48c70', '#c49cf4'), k3('#f49cac', '#f08c94', '#d8a4f8'), MT.min(1, q)), Q = S.Q || (S.Q = {}); Q.D = D; Q.U = U; Q.N = N; Q.A = [0, 0, 0]; Q.M = [0, 0, 0]; for (i = 0; i < 3; i++) { a = amb[i] * (0.42 + 0.58 * A[i] / 255) * (0.8 - 0.1 * N); q = lgt[i] * (0.1 + 0.95 * A[i] / 255) * (1 - 0.08 * N) + fl * 60; Q.A[i] = a; Q.M[i] = q - a; if (fog > 0.01) { Q.A[i] += (sl[i] * 0.8 - Q.A[i]) * fog * (0.45 - 0.2 * N); Q.M[i] *= 1 - (0.5 - 0.35 * N) * fog; } }
    Q.snow = S.snow; Q.slu = S.slu; Q.hail = S.hail; Q.gr = S.gr; Q.sh = v[1] * 0.95; Q.sx = -(13 + 6 * MT.sin(S.ck * 0.09)) * D - 24 * U + 9 * N; Q.sy = -(3 + 1.5 * MT.cos(S.ck * 0.09)) * D - 2 * U - 3 * N; Q.la = S.lit * (0.12 * D + 0.42 * U + 0.62 * N + 0.1 * fog); Q.lc = [255, 214, 140]; Q.w0 = sS; Q.w1 = sS2; Q.g0 = mix(pc, am, 0.2); Q.g1 = pd; Q.s0 = mix(slc, am, 0.1); Q.s1 = sld; Q.flat = flat;
    var K = S.K || (S.K = {}), tn = function (h, f) { h = C(h); var r = [0, 0, 0], i, s, l; for (i = 0; i < 3; i++) { s = amb[i] * (0.35 + 0.65 * h[i] / 255) * 0.86; l = lgt[i] * h[i] / 250; r[i] = MT.min(255, s + (l - s) * (f * (1 - flat * 0.5) + 0.2 * flat) + 50 * fl); } return r; };
    K.dx = 0.7 * D + 0.95 * U - 0.6 * N; K.w0 = tn('#ffffff', 1); K.w1 = tn('#f0ecf4', 0.75); K.w2 = tn('#dcd8ec', 0.4); K.w3 = tn('#b0a8cc', 0.15); K.m1 = tn('#a8b0c8', 0.7); K.m2 = tn('#7884a8', 0.4); K.m3 = tn('#485078', 0.2); K.o1 = tn('#ffa030', 1); K.o2 = tn('#f07028', 0.6); K.o3 = tn('#a84840', 0.3); K.y1 = tn('#ffe050', 1); K.y2 = tn('#e8a030', 0.5); K.sh = tn('#604868', 0.1); K.gl = tn('#c8f8ff', 1); K.gm = tn('#88dcec', 0.8); K.gd = tn('#58b8d8', 0.5); K.wn = C('#ffd880'); K.ll = C('#fff8d0'); K.cr = mix(tn('#40d8d0', 1), vg, 0.7); K.c2 = mix(K.cr, WH, 0.7); K.c3 = mix(K.cr, am, 0.45);
    if (v[2] > 0.02) plasmaPx(g, S.ck, v[2], k3('#50e8b0', '#a0ff90', '#50ffb8'), k3('#e8a0f0', '#ff90b0', '#b070ff'), 0.62 * D + 0.8 * U + 0.8 * N);
    if (fog > 0.02) { q = mix(sb, sl, 0.6); for (i in K) if (K[i].length) K[i] = mix(K[i], q, fog * (i === 'wn' || i === 'll' ? 0.1 : 0.3)); }
    /* barge */ q = smooth01(S.reel, 0, 1); a = MT.sin(S.sw * 0.45); x = 112 + a * (1.5 + 2 * v[2]) + v[2] * 4; y = 16 + 0.9 * MT.sin(S.sw * 0.6) + q * 19 - v[2] * 1.5; if (q < 0.99) bargePx(S, g, K, x, y, a + v[2] * 0.5);
    /* the comet drone passes behind the ridge only on its way in */
    giantPx(g, S, Q); crystals(g, S.ck, K, 0.35 * D + 0.8 * U + N); /* masts on the ridge */ rect(81, 24, 1, 5, K.w3); hl(79, 28, 5, K.m2); hl(80, 23, 4, K.w2); hl(79, 22, 5, K.w1); px(78, 21, K.w0); px(79, 21, K.w0); px(83, 21, K.w0); px(84, 21, K.w1); px(81, 20, S.ck % 2.4 < 1.2 ? '#ff6050' : K.o3); px(81, 21, K.m2);
    if (S.ici > 0.03) iciPx(g, S.ici, slc, mix(slc, sld, 0.5)); if (S.gr > 0.04 || v[6] > 0.3) spillPx(S.ck, MT.min(1, v[6] * 1.2), pd, pc);
    minePx(S, g, K, t); caps();
    function caps() { if (S.snow > 0.05) { a = S.snow; q = MT.ceil(a * 6.4); for (j = 0; j < q && j < 5; j++) { if (j < 4) hl(76 - [3, 5, 6, 6][j], 47 + j, [7, 11, 9, 4][j], j > 2 ? sS2 : sS); } hl(64, 48, 3, sS); hl(63, 49, 4, sS); hl(85, 41, 8, sS); if (a > 0.6) hl(86, 40, 6, sS); hl(100, 28, 5, sS); hl(119, 40, 3, sS); } if (S.slu > 0.1) { hl(85, 41, 8, slc); hl(100, 28, 5, slc); for (i = 0; i < 6; i++) vl(86 + i, 43, 1 + (i * 7 % 3), slc, S.slu); hl(72, 48, 9, slc); [70, 73, 77, 80, 82].forEach(function (x, i) { vl(x, 49 + (i & 1), 1 + i % 3, slc, S.slu); }); } if (S.gr > 0.1) for (x = 66; x < 118; x++) { q = MT.round(S.gr * (1 + 2.4 * g.nz[(7 << 8) + (x * 5 & 255)])); for (j = 0; j < q; j++) px(x, 56 - j, j === q - 1 ? pc : hsh(x * 2.3 + j * 7) > 0.4 ? pd : Q.g0); } if (S.hail > 0.1) for (x = 66; x < 118; x++) { q = MT.round(S.hail * 2.6 * g.nz[(27 << 8) + (x * 7 & 255)]); for (j = 0; j < q; j++) px(x, 57 - j, j < q - 1 && hsh(x * 3.7 + j) > 0.6 ? sS2 : sS); } }
    if (v[10] > 0.05) { /* charged tips glow */ a = v[10] * (0.5 + 0.3 * MT.sin(S.ck * 2.2)); [[102, 28], [81, 19], [120, 40]].forEach(function (q) { for (y = -2; y <= 2; y++) for (x = -2; x <= 2; x++) if (x * x + y * y < 6) px(q[0] + x, q[1] + y, '#c8b8ff', a * (x || y ? 0.45 * (1 - (x * x + y * y) / 6.5) : 1)); }); }
    /* drone */ if (S.dcut) for (i = 0; i < 5; i++) { a = (S.ck * 2 + i * 0.21) % 1; px(S.hx + 12 + a * 4 * MT.sin(i * 2.2), S.hy - 1 + a * 6 * MT.cos(i * 1.7), a < 0.5 ? '#ffffff' : '#a0fff0'); } dronePx(S.dx, S.dyy, K, S.dl && S.dp > 3.6, S.dth, S.dd, dark);
    /* light of the search lamp: night and dust */ a = MT.max(N * 0.8 * (1 - ve), fog * 0.9); if (a > 0.03) beam(a);
    function beam(a) { var an = -2.2 + 0.6 * MT.sin(S.ck * 0.19); beamPx(MT.cos(an), MT.sin(an), a, k3('#fffdf0', '#fff4d0', '#d8f0ff')); px(81, 20, '#ffffff', a); }

    /* ---------- in front ---------- */
    if (wr) gritPx(S, dt, 0, 0, gd, gc, false, true); if (wd) gritPx(S, dt, 0, 1, pd, pc, false, true); if (wh) hailPx(S, dt, sc === 7 ? ramp : 0, sno, gd, false); if (ws) flakePx(S, dt, 0, 0, sno, sno, false, true); if (wl) flakePx(S, dt, 0, 1, slc, sld, false, true);
    if (v[2] > 0.03) streamPx(g, S.ck * 1.5, v[2], mix(la, WH, 0.35), WH);
    if (v[11] > 0.01 || sc === 11) swarm();
    function swarm() { var i, P = S.psw, q, x, y, n, u, x0, y1, z, c1 = k3('#ffc890', '#ff9050', '#e0a0c8'), c2 = k3('#f8b078', '#f07048', '#a86098'); for (i = 0; i < 26; i++) { if (!tick(P, i, 0.3 + 0.14 * hsh(i * 3), dt, sc === 11 && i < ramp * 26, false)) continue; q = P.q[i]; z = i % 4; x0 = 40 + 150 * hsh(i * 1.7 + P.j[i] * 0.91); y1 = 40 + 22 * hsh(i * 2.9 + P.j[i]); x = x0 - 74 * q * 1.25; y = -8 + (y1 + 8) * q * 1.25; if (q < 0.8) { if (x < 66 && y < 18 && z) continue; for (n = 3; n < (z ? 8 : 16); n++) { px(x + n * 0.86, y - n * 0.78, n < 7 ? c1 : c2, (1 - n / 17) * 0.6); if (!z) px(x + n * 0.86 + 1, y - n * 0.78 + 1, c2, (1 - n / 17) * 0.45); } if (z === 0) rock(i % 8 ? 'rose' : 'rust', S.ck * 1.4 + i, x, y, ['#d08068', '#b088a8', '#e0a060'][i % 3], 0); else rock(z === 1 ? 's1' : 's2', S.ck * 2 + i, x, y, z === 2 ? '#e0a060' : '#c07878', 0); }
        else { u = (q - 0.8) / 0.2; x = x0 - 74; if (x > 48 && x < 128) for (n = 0; n < 9; n++) { a = -2.9 + n * 0.32; px(x + MT.cos(a) * u * (5 + 8 * hsh(n * 3 + i)), y1 + MT.sin(a) * u * (4 + 9 * hsh(n + i)) + 6 * u * u, n % 3 ? c1 : '#fff0d0'); } } } }
    if (fog > 0.02) hazePx(g, 0, W, 22, H, fog * (0.42 - 0.1 * U - 0.16 * N), S.dr * 6 + 70, mix(sl, WH, 0.2 * D), 37, 0.15);
    /* dust close to us */ q = mix(la, WH, 0.4); for (i = 0; i < 16; i++) { x = (hsh(i * 5.9) * 150 + 150 - S.dr * (5 + 4 * hsh(i)) % 150) % 150 - 10; y = 20 + 42 * hsh(i * 2.7) + 2 * MT.sin(S.ck * 0.3 + i); if (y > 52 && x < 54) continue; px(x, y, q, 0.7); }
    /* a rock rolls close past us and takes the light with it */
    if (nq >= 0 && S.evh) { dim(1 - 0.2 * near); x = -36 + 78 * nq; y = 46 + 60 * nq * nq; rock('near', nq * 1.45, x, y, null, 0, 0.78); }
    function dim(f) { if (f > 0.995) return; var p, F = fb; for (p = 0; p < 24576; p++) F[p] = F[p] * (p % 3 > 1 ? 0.5 + f * 0.5 : f); }
  }
});
