/* Twin Suns: a warm shallow sea of terraced pools with leaning stone sails, under a large orange sun and a small blue-white one. Nobody lives here.
   The suns circle each other once a minute. Every tall thing throws two shadows: where the orange sun is hidden the ground is blue, where the blue one
   is hidden it is rosy, where both are hidden violet; the shadows swing and cross as the suns move. The great leaves turn to the stronger sun.
   Twice in a turn the suns stand in line: once the small one is behind the large one and the light goes wholly orange; both times their pull
   lifts the sea over the first rim and a wave spills down from pool to pool.
   Fixed: horizon with ring islands, five steps of pools, five sails, two great plants and three small far ones. */
var HZ = 27, TURN = 60, CX = 80;
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
/* sky top, middle, low | water light, deep | cloud light, dark | far land | light of the open sky ; day / dusk / night */
var PAL = [
  ['8c9cf0 d4b8f0 ffd8b4 b4f8e8 54c8dc ffffff c8c0f0 a088d0 70709a', '28347c a04c94 ff9c54 b880c4 4c4c9c ffb080 7c4c90 6c4488 80608c', '10104c 2c2878 6c50a8 3c78b8 1c2c78 7870c0 302c70 403c8c 4c5090'],
  ['68a8f4 b4c8f8 ffe4c8 b8f8ec 58c0dc ffffff b4b4e4 9890d4 7a7ea8', '1c4484 6c6cac ffb47c 9c94d0 3c5aa4 ffc8a0 785890 5c5090 80688c', '101c58 303c8c 7470b8 4484c0 1c3880 98a0dc 3c4488 444890 505894'],
  ['4cc0dc b4e4d8 fff0b0 c0fcdc 48c4bc ffffff dce8d8 88a4c8 7a8098', '3c2c6c b4506c ffb044 cc9094 5c4c84 ffb080 844c78 743c70 846078', '082c50 20607c 60a09c 48a4a8 14506c 90c0c8 285870 305c80 485c84'],
  ['b0b4d0 c4c4d8 e0d4d8 a0d4d0 5c9cb0 e0dce8 a4a8c4 a09cbc dcdcec', '343464 847898 fcc8a4 bcaccc 3c4478 c4acb4 484470 686084 ac94ac', '28305c 40487c 6c78a4 5880a4 2c487c 6c74a4 343c6c 40487c 6870a0'],
  ['d8d4e8 e8e0ec f8ece4 b4dcdc 80b4c4 f8f4f8 d0cce0 c8c0dc d4d0e4', '6c6494 b490a4 f4c49c c0a4b4 7c7ca0 f0c4b0 80709c a084a4 a88ca0', '283c74 48689c 84a8c8 5c94b4 345c8c 90b4d4 3c5890 54709c 6480a8'],
  ['8c84b4 a498c4 ccb4d0 90c0d4 5080b0 bcb0d4 80789c 8878a8 c4bcdc', '40346c 745488 c88490 8c7cac 4c4c88 9c749c 503c74 604478 90749c', '1c2050 343878 5c60a0 4870a0 203c74 5c5c98 282c60 383c78 5860a0'],
  ['4c7494 6494a8 a0c0c0 88d0c0 3c8c98 88b0bc 44687c 587c98 a4bcc4', '30305c 604c78 b07480 7c809c 40587c 846480 3c345c 503c68 806c94', '101c44 20385c 446c88 407c8c 184860 446080 182848 28405c 4c648c'],
  ['78b8dc b8dce8 f0f4e0 c4f8f4 6cc8e0 ffffff a8c4e0 90a8d4 8c98b4', '205484 5c94ac e8d49c 98bcc4 447ca4 f0d8b8 607c9c 54749c 74809c', '0c3058 285c88 70a4b8 58a4c0 24588c a0c8dc 346088 3c6890 546c98'],
  ['94a0b0 acb8c4 d0d4d0 a8c8cc 6c98a8 d0d4dc 8894a8 8c94b0 bcc4d4', '3c4874 6c7098 bca4bc 90a0b4 505c88 a49cb4 4c5478 5c6088 848cac '.trim(), '20284c 3c4868 687c94 587890 304464 6c7c98 303c5c 3c4868 606c90'],
  ['b8bce0 d0d0ec f0e0f0 70d0d8 2c98b8 f4f0fc bcc0e0 b0b0dc d8dcf4', '58589c 9c84b4 f4b8b4 7ca0c4 3c6ca4 e4bccc 8078ac 8878ac a094b8', '283470 4c5c9c 8894c8 4c98c0 205890 8c9ccc 404c88 5464a0 7484b8'],
  ['6cb4e8 b8d8e8 fff0b8 b0f0e0 50b0c8 f4f0f0 8c94c0 8888c0 9c98b4', '342460 98446c ffa850 a87ca0 50488c ec9088 6c4478 643c78 886480', '0c1440 28306c 5c5ca0 3c74a4 1c3470 6464a4 282c60 343870 505890'],
  ['5c6494 a08ca4 fff0a8 5c98ac 24547c 8488b4 3c4070 50548c a4a4c8', '28244c 703c60 ff9838 745c94 30346c 84547c 2c2448 442c58 8c6c90', '0c1438 24345c 84b4b4 386880 142c54 4c6084 141c40 243054 505c90']
].map(function (r) { return r.map(function (h) { return h.split(' ').map(function (c) { return C('#' + c).slice(); }); }); });
var OV = [0, 0, 0, 0.95, 0.55, 1, 1, 0.08, 1, 0.92, 0, 0.2], SV = [1, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0], SL = [1, 1, 0.95, 0, 0.14, 0, 0, 0.8, 0, 0.06, 0.55, 0.05], STV = [1, 0.7, 0.8, 0, 0, 0, 0, 0.7, 0, 0, 0.5, 0], NP = [0, 0, 0, 0, 0, 90, 200, 70, 110, 130, 0, 150];
/* the leaves: how far open, how far they hang, how the wind bends them; how much water runs over the rims; how the water moves */
var OPN = [1, 1, 0.62, 1.2, 0.8, 0.95, 0.8, 0.13, 0.42, 0.2, 0.3, 0.45], DRP = [0.35, 0.35, 0.3, 0.5, 0.75, 0.3, 1.5, 0.02, 1.25, 0.06, -0.12, 0.6], BND = [0, 0.12, 1, 0, 0, 0.05, 0.12, 0.05, 0.12, 0, 0, 1.8];
var FLO = [0.2, 0.2, 0.3, 0.08, 0.14, 0.55, 1.15, 0.12, 0, 0.16, 0.06, 0.42], WAV = [0.3, 0.35, 1, 0.04, 0.08, 0.25, 0.5, 0.1, 0.1, 0.12, 0.06, 1.1];
/* the stone sails: foot x, foot y, height, half profile [part of the height, left edge, right edge], colour of the layers, haze */
var SAIL = [
  { x: 121, y: 37, h: 16, p: [[0, -5, 7], [0.3, -3, 4.5], [0.55, -4, 5], [0.74, -8, 6], [0.86, -9, 6], [1, -6, 1]], z: 0.42 },
  { x: 52, y: 36, h: 10, p: [[0, -4, 4], [0.4, -2.4, 2.4], [0.7, -5.5, 3], [0.85, -6, 2.5], [1, -4, 0]], z: 0.5 },
  { x: 37, y: 41, h: 19, p: [[0, -7, 7], [0.25, -3.6, 4.4], [0.5, -4, 4], [0.7, -8, 5.5], [0.85, -10, 5], [0.94, -8.5, 2.5], [1, -6, -1]], z: 0.22 },
  { x: 80, y: 43, h: 26, p: [[0, -11, 11], [0.12, -8, 8.5], [0.32, -4.6, 6], [0.5, -5, 6.2], [0.66, -9.5, 8.2], [0.8, -15, 9.4], [0.89, -16, 7.6], [0.95, -13.5, 3], [1, -10, -2]], z: 0 },
  { x: 2, y: 51, h: 30, p: [[0, -12, 11], [0.2, -8, 6.6], [0.42, -7, 5], [0.62, -9, 7.6], [0.78, -10, 9.6], [0.9, -10, 7], [1, -9, 1]], z: 0 }
];
/* the plants: x, foot y, height of the stem, length and width of a leaf, number, kind (0 fan, 1 leaves along the stem), colours: light half, dark half, rib */
var PLANT = [
  { x: 60, y: 36.5, h: 5, l: 5, w: 1.1, n: 5, k: 0, c: 2 },
  { x: 94, y: 41, h: 3.5, l: 4.5, w: 1.1, n: 5, k: 0, c: 1 },
  { x: 13, y: 38.5, h: 6, l: 6, w: 1.2, n: 5, k: 0, c: 1 },
  { x: 23, y: 49, h: 21, l: 12.5, w: 2.5, n: 6, k: 1, c: 1 },
  { x: 107, y: 49, h: 17, l: 19, w: 3.1, n: 7, k: 0, c: 0 }
];
var LCOL = [['#ff6c98', '#c43c8c', '#ffd884'], ['#58d490', '#1c94a0', '#e0ffa8'], ['#ffa468', '#dc5c7c', '#ffe8a0']].map(function (r) { return r.map(function (h) { return C(h).slice(); }); });
var STO = ['#ffe8d0', '#ffd0b0', '#f8b4a0', '#ffdcc0', '#ec9ca0'].map(function (h) { return C(h.toLowerCase()).slice(); }), RIMC = [255, 240, 220], RISC = [248, 200, 192];
/* rims of the five steps: middle height, how far the bowls bulge, height of the face, where bowls meet */
var RIM = [
  { y: 32.6, b: 0.9, f: 1, c: [-6, 9, 22, 37, 48, 60, 73, 88, 99, 112, 124, 138] },
  { y: 37.6, b: 1.9, f: 1.3, c: [-14, 6, 19, 41, 62, 84, 97, 118, 137] },
  { y: 45, b: 3, f: 2, c: [-22, 11, 29, 57, 98, 117, 150] },
  { y: 56.6, b: 4.6, f: 3, c: [-28, 15, 44, 66, 112, 160] },
  { y: 74, b: 2, f: 4, c: [-60, 190, 420] }
];
/* fair-weather clouds: flat base, stepped top; [from, to, top, base] */
var CU = [
  { w: 44, s: [[0, 7, 9, 11], [4, 13, 6, 12], [11, 16, 3, 12], [15, 23, 1, 12], [22, 27, 4, 12], [26, 34, 3, 12], [33, 38, 7, 12], [37, 43, 9, 11]] },
  { w: 27, s: [[0, 6, 6, 8], [5, 10, 3, 8], [9, 17, 1, 8], [16, 21, 4, 8], [20, 26, 6, 8]] },
  { w: 34, s: [[0, 8, 6, 9], [7, 15, 4, 9], [13, 20, 2, 9], [19, 24, 5, 9], [23, 33, 7, 9]] }
];
function mkCu(q, n, seed) {
  var h = 13, m = new Uint8Array(q.w * h), x, y, i, s, u, v, e;
  for (i = 0; i < q.s.length; i++) { s = q.s[i]; for (x = s[0]; x <= s[1]; x++) for (y = s[2] + ((x === s[0] || x === s[1]) ? 1 : 0); y <= s[3]; y++) if (x < q.w) {
    u = y - s[2]; v = n[((y * 4 + seed) & 63) * 256 + ((x * 3 + seed * 9) & 255)] * 3; e = s[1] - x; m[y * q.w + x] = y >= s[3] - 1 ? 3 : u + e * 0.2 < 2.4 + v ? 1 : 2; } }
  return { w: q.w, h: h, m: m };
}
function prof(p, u, i) { for (var j = 1; j < p.length; j++) if (u <= p[j][0]) { u = (u - p[j - 1][0]) / (p[j][0] - p[j - 1][0]); u = u * u * (3 - 2 * u) * 0.5 + u * 0.5; return p[j - 1][i] + (p[j][i] - p[j - 1][i]) * u; } return p[p.length - 1][i]; }
/* how far a point is from the nearest wall between two pools of one step */
function ridge(q, l, x, y, bot, top) { var e = 9, j, a = (bot - y) / (bot - top + 0.01), u; if (!l || y < top) return e; for (j = 0; j < q.length; j++) { u = MT.abs(x + 0.5 - q[j] - (74 - q[j]) * (bot - y) / (RIM[l].y - HZ + 16) - 1.6 * MT.sin(a * 3 + j * 2) * (l > 1 ? 1 : 0.4)); if (u < e && a < 0.45 + 0.9 * hsh(j * 3 + l * 5)) e = u; } return e; }
function build(S) {
  var x, y, i, j, q, r, u, v, l, a, top, bot, e;
  S.star = mkStars(70, 27, 57); S.nz = tile(23, 9, 8); S.oc = [tile(41, 2, 7), tile(17, 3, 5), tile(67, 2, 10)]; S.gn = tile(83, 6, 10); S.cu = CU.map(function (q, n) { return mkCu(q, S.nz, n * 13 + 3); });
  S.ht = new Float64Array(1024); for (i = 0; i < 1024; i++) S.ht[i] = hsh(i * 1.37);
  /* ground: T kind (0 water, 1 rim, 2 face), V step, E how near the edge, F place across the spill, P how far back in the pool */
  S.T = new Uint8Array(W * H); S.V = new Uint8Array(W * H); S.E = new Float32Array(W * H); S.F = new Float32Array(W * H); S.P = new Float32Array(W * H); S.O = new Uint8Array(W * H);
  S.ry = RIM.map(function (R, n) { var a = new Float32Array(W); for (x = 0; x < W; x++) { for (j = 0; j < R.c.length - 2 && x >= R.c[j + 1]; j++); u = (x - R.c[j]) / (R.c[j + 1] - R.c[j]); v = 2 * u - 1; a[x] = R.y - R.b * 0.5 + R.b * MT.sqrt(1 - v * v * v * v) + 0.6 * MT.sin(x * 0.05 + n * 2); } return a; });
  for (x = 0; x < W; x++) for (y = HZ + 1; y < H; y++) {
    i = y * W + x; for (l = 0; l < 5; l++) if (y < S.ry[l][x] + RIM[l].f) break; if (l > 4) { l = 4; }
    S.V[i] = l; bot = S.ry[l][x]; top = l ? S.ry[l - 1][x] + RIM[l - 1].f : HZ + 1; q = RIM[l].c; e = 9; e = ridge(q, l, x, y, bot, top);
    S.P[i] = clamp((bot - y) / (bot - top + 0.01), 0, 1); r = l < 2 ? 0.5 : l < 3 ? 0.8 : l < 4 ? 1.1 : 1.4; S.T[i] = y >= bot ? 2 : y >= bot - (l < 3 ? 1 : 1.5) || e < r ? 1 : 0; S.E[i] = MT.min(bot - (l < 3 ? 1 : 1.5) - y, y - top + 0.5, l ? (e - r) : 9);
    for (j = 0; j < q.length - 2 && x >= q[j + 1]; j++); u = (q[j] + q[j + 1]) / 2 + (q[j + 1] - q[j]) * 0.22 * (hsh(l * 7 + j) - 0.5); S.F[i] = MT.abs(x - u) / (q[j + 1] - q[j]) * 2 + 0.16 * (S.ht[(x * 7 + l * 91) & 1023] - 0.5); S.O[i] = 1 + (l * 5 + j * 3) % 4;
  }
  /* sails: layer and turn of the surface for every pixel, once */
  S.sl = SAIL.map(function (Q, n) { var a = [], L, R, m, k, y0 = Q.y - Q.h, b; for (y = y0; y <= Q.y; y++) { u = (Q.y - y) / Q.h; b = MT.floor((Q.y - y) / (Q.h > 15 ? 2.7 : 2)); L = Q.x + prof(Q.p, u, 1) + (hsh(b * 1.7 + n) - 0.5) * (Q.h > 15 ? 1.9 : 0.8); R = Q.x + prof(Q.p, u, 2) + (hsh(b * 2.9 + n) - 0.5) * (Q.h > 15 ? 1.9 : 0.8); for (x = MT.floor(L); x <= MT.ceil(R); x++) { k = MT.min(1, x + 1 - L, R + 1 - x); if (k <= 0.05 || x < 0 || x > 127) continue; m = clamp((x + 0.5 - (L + R) / 2) / (R - L + 1) * 2, -1, 1);
    b = y + (x - Q.x) * 0.24 + 1.6 * MT.sin(x * 0.16 + n) + n * 3; e = Q.h > 15 ? 3.6 : 2.6; v = b / e - MT.floor(b / e); b = MT.floor(b / e); r = v > 1 - 1 / e ? 0.86 : v < 1 / e ? 1.06 : 1; i = MT.min(1, (Q.y - y + 5) / Q.h); if (u < 0.9 && (x < Q.x + prof(Q.p, u, 1) + (prof(Q.p, u, 1) - prof(Q.p, i, 1)) * 0.55 || x > Q.x + prof(Q.p, u, 2) - (prof(Q.p, i, 2) - prof(Q.p, u, 2)) * 0.4)) r *= 0.84; a.push([x, y, k > 0.75 ? 1 : k, MT.round(m * 2.6) / 2.6, (b * 7 + n) % 5 | 0, u, 0, r]); } }
    a.forEach(function (q) { q[6] = 0; }); var tp = {}; a.forEach(function (q) { if (tp[q[0]] === undefined || tp[q[0]] > q[1]) tp[q[0]] = q[1]; }); a.forEach(function (q) { q[6] = q[1] - tp[q[0]]; }); return a; });
  S.A = new Float32Array(W * H); S.B = new Float32Array(W * H); S.M = new Float32Array(W * H); S.MC = new Uint8Array(W * H);
  /* ring islands far out: broken ovals of rock, the near side in front of the still water they hold */
  S.isl = []; [[70, 28.6, 11, 1.1, 5], [106, 28.2, 14, 1, 9], [31, 28.8, 13, 1.2, 14], [50, 27.8, 6, 0.6, 3], [90, 27.7, 5, 0.5, 7]].forEach(function (r) { for (i = 0; i < 60; i++) { u = i / 60 * TAU; x = r[0] + r[2] * MT.cos(u); y = r[1] + r[3] * MT.sin(u); v = S.ht[(i >> 2) + r[4] * 40]; if (v < 0.16) continue; S.isl.push([x | 0, MT.round(y), MT.round((v * 2.6 + 0.7 + 0.8 * MT.sin(i * 0.8)) * (r[2] > 9 ? 1 : 0.6)), MT.sin(u) > 0 ? 1 : 0]); } }); S.isl.sort(function (a, b) { return a[1] - b[1]; });
}
/* ---------- filling a shape: P holds x,y pairs; edges are smooth. To a picture (colour) or to a shadow map ---------- */
var AC = new Float32Array(W + 2), PX = new Float64Array(24), SX = new Float64Array(24), QX = new Float64Array(24);
function fill(P, n, buf, c0, c1, c2, op, clipY) {
  var y0 = 99, y1 = -9, i, j, y, s, yy, a, b, ya, yb, l, r, X0, X1, x, k, F = fb, p; for (i = 0; i < n; i++) { y = P[i * 2 + 1]; if (y < y0) y0 = y; if (y > y1) y1 = y; } y0 = MT.max(clipY, MT.floor(y0)); y1 = MT.min(H - 1, MT.floor(y1));
  for (y = y0; y <= y1; y++) { X0 = 999; X1 = -1;
    for (s = 0; s < 2; s++) { yy = y + 0.25 + s * 0.5; l = 999.5; r = -99.5; for (i = 0, j = n - 1; i < n; j = i++) { ya = P[i * 2 + 1]; yb = P[j * 2 + 1]; if (ya > yy !== yb > yy) { a = P[i * 2] + (yy - ya) / (yb - ya) * (P[j * 2] - P[i * 2]); if (a < l) l = a; if (a > r) r = a; } }
      if (l < 0) l = 0; if (r > W) r = W; if (r <= l) continue; a = MT.floor(l); b = MT.min(W - 1, MT.floor(r)); if (a < X0) { X0 = a; } if (b > X1) X1 = b; for (x = a; x <= b; x++) { k = MT.min(r, x + 1) - MT.max(l, x); if (k > 0) AC[x] += k * 0.5; } }
    for (x = X0; x <= X1; x++) { k = AC[x]; AC[x] = 0; if (k < 0.02) continue; p = y * W + x; if (buf) { k *= op; if (k > buf[p]) buf[p] = k; } else { k = MT.min(1, k * 1.15) * op; p *= 3; F[p] += (c0 - F[p]) * k; F[p + 1] += (c1 - F[p + 1]) * k; F[p + 2] += (c2 - F[p + 2]) * k; } } }
}
/* one leaf: middle line PX (5 points), side points; a = heading (0 up, + right), bd = how it bends towards its tip */
var CAP = [2, 0, 1, 1, 2, 1, 3, 1, 0, 2, 1, 2, 2, 2, 3, 2, 4, 2, 0, 3, 1, 3, 3, 3, 4, 3, 0, 4];
var WD = [[0.12, 0.26, 1, 0.84, 0.04], [0.16, 0.74, 1, 0.72, 0.02]];
function leafGeo(x, y, a, l, w, bd, kd) { var i, Z = WD[kd], u = a, st = l / 4; for (i = 0; i < 5; i++) { PX[i * 2] = x; PX[i * 2 + 1] = y; SX[i * 2] = MT.cos(u) * w * Z[i]; SX[i * 2 + 1] = MT.sin(u) * w * Z[i]; x += MT.sin(u) * st; y -= MT.cos(u) * st; u += bd * (0.16 + i * 0.12); } }
function half(sg) { for (var i = 0; i < 5; i++) { QX[i * 2] = PX[i * 2]; QX[i * 2 + 1] = PX[i * 2 + 1]; QX[18 - i * 2] = PX[i * 2] + SX[i * 2] * sg; QX[19 - i * 2] = PX[i * 2 + 1] + SX[i * 2 + 1] * sg; } }
function whole() { for (var i = 0; i < 5; i++) { QX[i * 2] = PX[i * 2] - SX[i * 2]; QX[i * 2 + 1] = PX[i * 2 + 1] - SX[i * 2 + 1]; QX[18 - i * 2] = PX[i * 2] + SX[i * 2]; QX[19 - i * 2] = PX[i * 2 + 1] + SX[i * 2 + 1]; } }
/* a shape standing at foot (fx, fy) thrown on the ground: every row up goes kx aside and ky down */
var TX = new Float64Array(24);
function throwIt(P, n, fx, fy, kx, ky, buf, op) { for (var i = 0; i < n; i++) { var h = fy - P[i * 2 + 1]; TX[i * 2] = P[i * 2] + h * kx; TX[i * 2 + 1] = fy + h * ky; } fill(TX, n, buf, 0, 0, 0, op, MT.floor(fy) - 1); }
/* where the stem of a plant is at part u of its height */
var SP2 = new Float64Array(2);
function stem(S, n, u) { var q = PLANT[n]; SP2[0] = q.x + S.wb[n] * -0.32 * q.h * u * u + (n === 3 ? 3.5 * MT.sin(u * 2.6) : n === 4 ? -2.4 * MT.sin(u * 2.2) : 0); SP2[1] = q.y - q.h * u + MT.abs(S.wb[n]) * 0.08 * q.h * u; }
/* calls for every leaf of a plant: the picture (md 0), the shadow of one sun (1, 2), or the mirror in a pool (3) */
function plantLeaves(S, n, md, c, kx, ky, buf, op) {
  var q = PLANT[n], i, a, m, u, l, w, sp, bd, wb = S.wb[n], th = S.th[n], O = S.op[n], D = S.dr[n], nn = q.n, o;
  for (o = 0; o < nn; o++) {
    if (q.k === 0) { i = o < nn - 1 ? (o & 1 ? nn - 1 - (o >> 1) : o >> 1) : nn >> 1; m = i / (nn - 1) - 0.5; stem(S, n, 1); a = th * 0.8 + m * (0.22 + 2.3 * O); l = q.l * (1 - 0.34 * MT.abs(m) - 0.05 * (i & 1)); w = q.w * (0.5 + 0.5 * MT.min(1, O)); bd = D * clamp(a * 1.4, -1, 1); }
    else { i = o; u = 0.36 + 0.64 * i / (nn - 1); stem(S, n, u); m = i & 1 ? 1 : -1; a = i === nn - 1 ? th * 0.8 : m * (0.2 + 1.05 * O) * (1.2 - 0.45 * u) + th * 0.55; l = q.l * (1.06 - 0.42 * MT.abs(u - 0.62)); w = q.w * (0.6 + 0.4 * MT.min(1, O)); bd = D * clamp(a * 1.4, -1, 1); }
    a += -wb * (0.75 + 0.25 * MT.sin(i * 1.3)) * (0.9 + 0.35 * a) + 0.03 * MT.sin(S.clk * 0.9 + i * 1.1 + n); bd += -wb * 0.7; if (n > 2) a += S.tip[(n - 3) * 7 + i];
    leafGeo(SP2[0], SP2[1], a, l, w, bd, q.k);
    if (md) { whole(); if (md === 3) throwIt(QX, 10, q.x, q.y, 0, 0.62, buf, op); else throwIt(QX, 10, q.x, q.y, kx, ky, buf, op); continue; }
    leafDraw(S, n, i, a, c, q);
  }
}
function leafDraw(S, n, i, a, c, q) {
  var K = LCOL[q.c], s, r, g, b, A, fa, fb2, j, hz = n < 3 ? 0.3 + 0.4 * c.fog : c.fog * 0.16, sn = c.snow, sd, k, gl = c.N * 0.3, x, y, x1, y1, m;
  for (s = -1; s < 2; s += 2) { half(s); A = K[(s > 0) === (a > S.th[n]) ? 1 : 0]; sd = s * MT.cos(a) ; fa = c.wa * (0.62 + 0.5 * s * MT.cos(a) * S.da[n] - 0.1 * a * s); fb2 = c.cb * (0.62 + 0.5 * s * MT.cos(a) * S.db[n]); 
    r = A[0] * (c.am[0] + c.WA[0] * fa + c.CB[0] * fb2 + gl); g = A[1] * (c.am[1] + c.WA[1] * fa + c.CB[1] * fb2 + gl); b = A[2] * (c.am[2] + c.WA[2] * fa + c.CB[2] * fb2 + gl);
    k = sn * (-s * MT.sin(a) * 0.5 + 0.25 > 0 ? 0.24 : 0); r += (c.sn[0] - r) * k; g += (c.sn[1] - g) * k; b += (c.sn[2] - b) * k; r += (c.hz[0] - r) * hz; g += (c.hz[1] - g) * hz; b += (c.hz[2] - b) * hz; fill(QX, 10, null, MT.min(255, r), MT.min(255, g), MT.min(255, b), 1, 0); }
  if (n < 3) return; S.lx[(n - 3) * 7 + i] = PX[8]; S.ly[(n - 3) * 7 + i] = PX[9]; /* the rib, in which the light climbs at night */
  for (j = 0; j < 12; j++) { m = j / 12 * 3.4; s = MT.floor(m); m -= s; x = PX[s * 2] + (PX[s * 2 + 2] - PX[s * 2]) * m; y = PX[s * 2 + 1] + (PX[s * 2 + 3] - PX[s * 2 + 1]) * m; k = 0.5 + 0.5 * MT.sin(S.clk * 1.5 - j * 0.5 + i * 0.9); k = 0.3 + 0.5 * c.N * k + 0.15 * c.U + 0.4 * c.tipg * (j / 12); r = K[2]; pxs(x, y, r, k * (1 - hz), c.N * 0.35 + c.U * 0.12 + 0.6 * (c.am[1] + 0.3 * c.wa) ); }
  if (sn > 0.05 || c.ice > 0.1) { x = PX[8]; y = PX[9]; if (sn > 0.05) { for (j = 1; j < 9; j++) { m = 1.4 + j * 0.3; s = MT.min(3, MT.floor(m)); m -= s; if (S.ht[(j * 3 + i * 17 + n) & 1023] < 0.2) continue; k = MT.abs(SX[s * 2 + 1]); if (k < 0.8 && j < 8) continue; pxs(PX[s * 2] + (PX[s * 2 + 2] - PX[s * 2]) * m, PX[s * 2 + 1] + (PX[s * 2 + 3] - PX[s * 2 + 1]) * m - k * 0.7, c.sn, sn, 1); if (n === 4 && i === 3 && S.op[4] < 0.4) for (j = 0; j < 14; j++) pxs(x - 2 + CAP[j * 2], y - 1 + CAP[j * 2 + 1], CAP[j * 2] > 3 ? c.i1 : c.sn, clamp(sn * 3 - j * 0.12, 0, 1), 1); } } if (c.ice > 0.1) { x1 = 1 + 2.6 * S.ht[i * 7 + n]; for (y1 = 0; y1 < x1 * c.ice; y1++) pxs(x, y + 1 + y1, c.icc, 0.9, 1); if (i % 2) for (y1 = 0; y1 < x1 * c.ice; y1++) pxs(PX[4], PX[5] + 2 + y1, c.icc, 0.8, 1); } }
}
function pxs(x, y, c, a, m) { x = MT.floor(x); y = MT.floor(y); if (x < 0 || x >= W || y < 0 || y >= H || a <= 0) return; if (a > 1) a = 1; if (m > 1.2) m = 1.2; var i = (y * W + x) * 3, F = fb, r = c[0] * m, g = c[1] * m, b = c[2] * m; F[i] += ((r > 255 ? 255 : r) - F[i]) * a; F[i + 1] += ((g > 255 ? 255 : g) - F[i + 1]) * a; F[i + 2] += ((b > 255 ? 255 : b) - F[i + 2]) * a; }
function stalkDraw(S, n, c) {
  var q = PLANT[n], y, u, x, w = n === 4 ? 1.5 : n === 3 ? 1.1 : 0.6, A = LCOL[q.c][1], hz = n < 3 ? 0.35 : 0.1 * c.fog, i, r, k; for (y = MT.floor(q.y); y > q.y - q.h - 1; y--) { u = clamp((q.y - y) / q.h, 0, 1); stem(S, n, u); for (i = -1; i < 2; i++) { k = MT.min(1, w * (1.25 - 0.5 * u) + 0.5 - MT.abs(i)); if (k <= 0) continue; r = i * S.da[n] > 0 ? 1.15 : i ? 0.72 : 0.92; r = [A[0] * (c.am[0] + c.WA[0] * c.wa * 0.7) * r, A[1] * (c.am[1] + c.WA[1] * c.wa * 0.7) * r, A[2] * (c.am[2] + c.CB[2] * c.cb) * r]; if (hz > 0.02) r = mix(r, c.hz, hz); px(SP2[0] + i, y, r, k); } }
}
/* the seed head: a spindle in the heart of the leaves; before it bursts it swells */
function seedHead(S, n, c) { var x, y, i, j, v, g, r, sh; stem(S, n, 1); x = MT.round(SP2[0]); y = MT.round(SP2[1]); v = S.sd[n - 3]; r = MT.round(1 + 2.2 * v); g = 0.55 + 0.5 * c.N + 0.4 * c.wa + 0.2 * c.am[1]; for (j = 0; j < r + 2; j++) for (i = -1; i < 2; i++) if (MT.abs(i) < 1 || j > 0 && j < r + 1) pxs(x + i, y - j + 1, i + S.da[n] * 0.5 > 0.4 ? SEEDL : SEED, v > 0.05 ? 1 : 0.7, g); }
var SEED = [240, 160, 60], SEEDL = [255, 232, 140];
/* ---------- shadows ---------- */
function sailShadow(n, kx, ky, buf, op) { /* row by row on the ground */
  var Q = SAIL[n], y, h, u, l, r, x, a, b, k, q, o, y1 = MT.min(H - 1, Q.y + Q.h * ky); for (y = Q.y - 1; y <= y1; y++) { h = MT.max(0, (y + 0.5 - Q.y) / ky); u = h / Q.h; if (u > 1) break; l = Q.x + prof(Q.p, u, 1) + h * kx; r = Q.x + prof(Q.p, u, 2) + h * kx; if (l < 0) l = 0; if (r > W) r = W; if (r <= l) continue; o = op * (1 - 0.18 * u); a = MT.floor(l); b = MT.min(W - 1, MT.floor(r)); for (x = a; x <= b; x++) { k = (MT.min(r, x + 1) - MT.max(l, x)) * o; q = y * W + x; if (k > buf[q]) buf[q] = k; } }
}
function stemShadow(S, n, kx, ky, buf, op) { var q = PLANT[n], y, h, u, x, w = n === 4 ? 2.2 : 1.5, i, a, k, p, y1 = MT.min(H - 1, q.y + q.h * ky); for (y = MT.floor(q.y); y <= y1; y++) { h = MT.max(0, (y + 0.5 - q.y) / ky); u = MT.min(1, h / q.h); stem(S, n, u); x = SP2[0] + h * kx - w / 2; a = MT.floor(x); for (i = a; i <= a + 3; i++) { k = (MT.min(x + w, i + 1) - MT.max(x, i)) * op; if (k <= 0 || i < 0 || i >= W) continue; p = y * W + i; if (k > buf[p]) buf[p] = k; } } }
function shadows(S, sx, gain, ky, buf, op, mr) { var n, q, k; for (n = 0; n < SAIL.length; n++) { q = SAIL[n]; k = mr ? 0 : clamp((q.x - sx) * gain, -1.1, 1.1); sailShadow(n, k, ky, buf, op * (n < 2 ? 0.8 : 1)); } for (n = 3; n < PLANT.length; n++) { q = PLANT[n]; k = mr ? 0 : clamp((q.x - sx) * gain, -1.1, 1.1); stemShadow(S, n, k, ky, buf, op); plantLeaves(S, n, mr ? 3 : 1, null, k, ky, buf, op * 0.92); } }
/* the quiet mirror: the sails stand on their heads in the pools */
/* ---------- ground: pools, rims, faces, with the light of two suns worked out for every point ---------- */
function groundPx(S, c) { for (var y = HZ + 1; y < H; y++) groundRow(S, c, y); }
function groundRow(S, c, y) {
  var x, i, p, F = fb, T = S.T, V = S.V, E = S.E, FF = S.F, P = S.P, O = S.O, A = S.A, B = S.B, M = S.M, N = S.nz, GN = S.gn, HT = S.ht, am0 = c.am[0], am1 = c.am[1], am2 = c.am[2], wr = c.WA[0] * c.wa, wg = c.WA[1] * c.wa, wb = c.WA[2] * c.wa, cr = c.CB[0] * c.cb, cg = c.CB[1] * c.cb, cb = c.CB[2] * c.cb;
  var n0 = 1 / c.nm[0], n1 = 1 / c.nm[1], n2 = 1 / c.nm[2], r, g, b, a, sa, sb, l0, l1, l2, q, t, lv, e, u, k, wl = c.wl, wd = c.wd, sh = c.sh, ro = (S.wo * (0.6 + y * 0.012) + S.ht[y * 9] * 200) | 0, r2 = (S.wo * 0.5 + 90 - y * 2) | 0, gw = 4.5 + (y - HZ) * 0.24, sn = c.snow, sl = c.slu, hl = c.hail, fz = c.frz, wv = c.wave, flood = c.flood, fl, cy = clamp((y - 52) / 4, 0, 1), gx, em, ph, ks = 1e-9;
  for (x = 0; x < W; x++) {
    p = y * W + x; i = p * 3; t = T[p]; lv = V[p]; sa = A[p]; sb = B[p]; q = x < 54 ? cy * MT.min(1, (54 - x) / 8) * 0.45 : 0; if (q > 0) { sa *= 1 - q; sb *= 1 - q; }
    if (sh > 0.01) { k = patch(x, y); a = (k & 1) * sh * 0.95; if (a > sa) sa = a; a = (k >> 1) * sh * 0.95; if (a > sb) sb = a; }
    sa = 1 - sa; sb = 1 - sb; l0 = am0 + wr * sa + cr * sb; l1 = am1 + wg * sa + cg * sb; l2 = am2 + wb * sa + cb * sb; e = E[p]; fl = c.fl[lv];
    if (t === 0 || t === 1 && flood > 0.02 && lv > 0 && e > -2.2 * flood + 0.9 * HT[(x * 3 + lv * 50) & 1023]) {
      u = P[p]; a = e < 0.9 ? 0.86 : e < 2 ? 0.56 : 0.16 + 0.34 * u; if (lv === 0) a = 0.3 + 0.2 * (y - HZ) / 6; r = wd[0] + (wl[0] - wd[0]) * a; g = wd[1] + (wl[1] - wd[1]) * a; b = wd[2] + (wl[2] - wd[2]) * a;
      if (lv) { q = HUE[O[p]]; r *= q[0]; g *= q[1]; b *= q[2]; }
      q = N[(((y * 7) & 63) << 8) + ((x + ro) & 255)]; if (wv > 0.02) { k = N[(((y * 5 + 13) & 63) << 8) + ((x * 2 + r2) & 255)]; if (k > 0.56) { k = MT.min(0.55, (k - 0.56) * 3.4 * wv); r += (c.fo[0] - r) * k; g += (c.fo[1] - g) * k; b += (c.fo[2] - b) * k; } else if (k < 0.34) { k = 1 - 0.2 * MT.min(1, wv); r *= k; g *= k; b *= k; } }
      r *= l0 * n0; g *= l1 * n1; b *= l2 * n2; k = M[p] * c.mr; if (k > 0.01) { k *= 0.9 - 0.25 * q; r += (c.rc[0] - r) * k; g += (c.rc[1] - g) * k; b += (c.rc[2] - b) * k; }
      if (c.ecl > 0.01) { k = c.ecl * (0.74 - 0.2 * (1 - sa)); r += (252 * (0.4 + 0.6 * sa) - r) * k; g += ((160 + 36 * a) * (0.4 + 0.6 * sa) - g) * k; b += (118 - b) * k; }
      /* the paths of light, one of each colour */
      gx = x - c.ax; gx = gx < 0 ? -gx : gx; if (gx < gw * 1.7 && c.ga > 0.02) { k = 1 - gx / (gw * 1.7); if (q > 0.8 - 0.32 * k) { k = MT.min(0.9, c.ga * (0.3 + 0.7 * k)) * (0.25 + 0.75 * sa); r += (c.gc[0] - r) * k; g += (c.gc[1] - g) * k; b += (c.gc[2] - b) * k; } }
      gx = x - c.bx; gx = gx < 0 ? -gx : gx; if (gx < gw * 1.2 && c.gb > 0.02) { k = 1 - gx / (gw * 1.2); u = N[(((y * 7 + 31) & 63) << 8) + ((x + 77 + ro) & 255)]; if (u > 0.8 - 0.32 * k) { k = MT.min(0.9, c.gb * (0.3 + 0.7 * k)) * (0.25 + 0.75 * sb); r += (c.bc[0] - r) * k; g += (c.bc[1] - g) * k; b += (c.bc[2] - b) * k; } }
      /* the wave that runs from pool to pool */
      ph = c.tw[lv]; if (ph > 0 && ph < 1.25) { k = (1 - P[p]) - ph + 0.07 * MT.sin(x * 0.17 + lv); if (k > 0 && k < 0.16) { k = 0.3 * c.tws; r *= 1 - k; g *= 1 - k; b *= 1 - k * 0.6; } k = -k; if (k >= 0 && k < 0.55) { k = (k < 0.2 ? 0.95 : k < 0.36 ? 0.5 : 0.22) * c.tws; r += (c.fo[0] * l0 * n0 - r) * k; g += (c.fo[1] * l1 * n1 - g) * k; b += (c.fo[2] * l2 * n2 - b) * k; } }
      if (c.gl > 0.01 && lv) { em = GLOW[O[p]]; k = c.gl * (0.3 + 0.36 * (e < 2.2 ? 1 : 0.35 + 0.65 * GN[(((y * 6) & 63) << 8) + ((x * 2 + r2) & 255)]) + 0.4 * c.pul[lv]) * (0.55 + 0.45 * sb); r += em[0] * k; g += em[1] * k; b += em[2] * k; }
      if (fz > 0.02 && lv) { q = fz * 1.7 - (e < 0.5 ? 0 : e * 0.55) - 0.5 * GN[(((y * 6) & 63) << 8) + ((x * 3) & 255)]; if (q > 0) { q = q > 0.16 ? 0.9 : 0.55; r += (c.i1[0] - r) * q; g += (c.i1[1] - g) * q; b += (c.i1[2] - b) * q; } }
      if (sl > 0.02 && lv) { q = GN[(((y * 7 + 9) & 63) << 8) + ((x * 2 + (r2 >> 2)) & 255)]; q = sl * 0.5 - q; if (q > 0) { q = q > 0.07 ? c.s1 : c.s2; r = q[0]; g = q[1]; b = q[2]; } }
      if (hl > 0.02 && lv && e < 2.5 && GN[(((y * 9) & 63) << 8) + ((x * 4) & 255)] < hl * 0.42) { q = HT[(x * 13 + y * 77) & 1023] > 0.3 ? c.wh : c.hs; r = q[0]; g = q[1]; b = q[2]; }
    } else {
      q = t === 1 ? RIMC : RISC; r = q[0]; g = q[1]; b = q[2]; if (t === 2) { k = y - S.ry[lv][x]; k = k < 1 ? 0.8 : k < 2 ? 0.92 : 1; if (lv > 1 && HT[(x * 5 + lv * 33) & 1023] > 0.86) k *= 0.93; r *= k; g *= k; b *= k + 0.03; }
      if (c.wet > 0.02) { k = 1 - 0.13 * c.wet; r *= k; g *= k; b *= k + 0.06 * c.wet; }
      ks = 0; if (sn > 0.01) { k = t === 1 ? sn * 1.3 : sn * 1.25 - 0.9 * HT[(x * 5 + lv * 33) & 1023] * (y - S.ry[lv][x]) * 0.3; if (k > 0.3) { k = MT.min(1, (k - 0.3) * 4); ks = k * 0.55; r += (250 - r) * k; g += (250 - g) * k; b += (255 - b) * k; } }
      r *= l0; g *= l1; b *= l2; if (ks > 0) { r += (c.sn[0] - r) * ks; g += (c.sn[1] - g) * ks; b += (c.sn[2] - b) * ks; } if (q > 0 && x < 54 && y > 53) { k = MT.min(1, (54 - x) / 8) * 0.4; r += (wl[0] * 0.85 - r) * k; g += (wl[1] * 0.85 - g) * k; b += (wl[2] * 0.85 - b) * k; }
      if (hl > 0.02 && GN[(((y * 9) & 63) << 8) + ((x * 4) & 255)] < hl * (t === 1 ? 0.52 : 0.3)) { q = HT[(x * 13 + y * 77) & 1023] > 0.3 ? c.wh : c.hs; r = q[0]; g = q[1]; b = q[2]; }
      if (sl > 0.02 && GN[(((y * 7) & 63) << 8) + ((x * 3) & 255)] < sl * (t === 1 ? 0.56 : 0.3)) { q = c.s1; r = q[0]; g = q[1]; b = q[2]; }
      if (c.ice > 0.05 && t === 2 && y - S.ry[lv][x] < c.ice * (9 * N[((lv * 11) << 8) + ((x * 7) & 255)] - 2.6)) { q = c.i1; r = q[0]; g = q[1]; b = q[2]; }
      /* water over the edge */
      if (fl > 0.02 && FF[p] < fl) { k = N[(((y * 2 - S.wf) & 63) << 8) + ((x * 13 + lv * 40) & 255)]; k = k > 0.6 ? 0.92 : k > 0.42 ? 0.6 : 0.24; if (t === 1) k *= 0.7; if (FF[p] > fl - 0.16) k *= 0.55; q = c.fw; r += (MT.min(255, q[0] * l0 * n0) - r) * k; g += (MT.min(255, q[1] * l1 * n1) - g) * k; b += (MT.min(255, q[2] * l2 * n2) - b) * k; }
      if (c.gl > 0.01) { em = GLOW[O[p]]; k = c.gl * (t === 1 ? 0.34 : 0.12); r += em[0] * k; g += em[1] * k; b += em[2] * k; }
    }
    F[i] = r > 255 ? 255 : r; F[i + 1] = g > 255 ? 255 : g; F[i + 2] = b > 255 ? 255 : b;
  }
}
var HUE = [[1, 1, 1], [1, 1, 1], [1.08, 0.96, 1.04], [0.9, 1.03, 0.9], [1.24, 0.9, 1.0]].map(function (r) { return new Float64Array(r); });
var GLOW = [[0, 0, 0], [20, 190, 170], [70, 110, 230], [30, 210, 130], [170, 80, 200]].map(function (r) { return new Float64Array(r); });
/* a sail in the light of both suns */
function sailPx(S, n, c) {
  var L = S.sl[n], Q = SAIL[n], i, q, m, u, A, fa, fb2, r, g, b, k, F = fb, p, da = clamp((c.ax - Q.x) / 14, -1, 1), db = clamp((c.bx - Q.x) / 14, -1, 1), hz = clamp(Q.z * (0.7 + 0.5 * c.fog) + c.fog * (n === 3 ? 0.32 : n === 4 ? 0.16 : 0.42), 0, 0.93), sn = c.snow, wt = c.wet, sc = n === 3 ? S.scar : 0, t;
  for (i = 0; i < L.length; i++) { q = L[i]; m = q[3]; u = q[5]; A = STO[q[4]]; fa = 0.44 + 0.85 * m * da; if (MT.abs(m) > 0.72) fa += 0.3 * (1 - MT.abs(da)); fa = fa < 0.04 ? 0.04 : fa > 1.1 ? 1.1 : fa; fb2 = 0.4 + 1.0 * m * db; fb2 = fb2 < 0 ? 0 : fb2 > 1.3 ? 1.3 : fb2; fa *= c.wa * 0.95; fb2 *= c.cb * 0.95; t = 0.98 * q[7]; fa *= q[7] > 0.9 ? 1 : 0.7;
    r = A[0]; g = A[1]; b = A[2]; if (sc > 0.02 && u > 0.5 && u < 0.72 && m > 0.35) { r += (255 - r) * 0.7 * sc; g += (244 - g) * 0.7 * sc; b += (220 - b) * 0.7 * sc; }
    if (wt > 0.02) { k = 1 - 0.2 * wt; r *= k; g *= k; b *= k + 0.1 * wt; if (S.ht[(q[0] * 7 + n * 40) & 1023] > 1 - 0.34 * wt && ((q[1] - S.wf * 0.4 + S.ht[q[0]] * 40) & 7) < 3) { r += (c.fw[0] - r) * 0.5; g += (c.fw[1] - g) * 0.5; b += (c.fw[2] - b) * 0.5; } }
    r *= t * c.am[0] + c.WA[0] * fa + c.CB[0] * fb2 + c.rw[0] * MT.max(0, m * da) * 1.2; g *= t * c.am[1] + c.WA[1] * fa + c.CB[1] * fb2 + c.rw[1] * MT.max(0, m * da) * 1.2; b *= t * c.am[2] + c.WA[2] * fa + c.CB[2] * fb2 + c.rw[2] * MT.max(0, m * da) * 1.2;
    if (sn > 0.02 && q[6] < sn * (3.2 - 1.2 * S.ht[(q[0] * 3 + n) & 1023]) || c.hail > 0.3 && q[6] < 1 && S.ht[(q[0] * 9) & 1023] < c.hail * 0.6) { r = c.sn[0]; g = c.sn[1]; b = c.sn[2]; }
    if (c.f10 > 0.02) { k = c.f10 * MT.max(0, -(c.fx < Q.x ? m : -m) * 0.7 + 0.1) * 0.7; r += (255 - r) * k; g += (250 - g) * k; b += (255 - b) * k; }
    r += (c.hz[0] - r) * hz; g += (c.hz[1] - g) * hz; b += (c.hz[2] - b) * hz; k = q[2]; p = (q[1] * W + q[0]) * 3; F[p] += ((r > 255 ? 255 : r) - F[p]) * k; F[p + 1] += ((g > 255 ? 255 : g) - F[p + 1]) * k; F[p + 2] += ((b > 255 ? 255 : b) - F[p + 2]) * k; }
  /* where stone and water meet */
  k = Q.h > 15 ? 1 : 0; for (i = MT.floor(Q.x + Q.p[0][1]) - k; i <= Q.x + Q.p[0][2] + k; i++) pxs(i, Q.y + 1 + (MT.abs(i - Q.x) < 5 && k ? 1 : 0), c.fw, 0.45 * (1 - hz) + 0.1 * MT.sin(S.clk * 1.3 + i), 1);
}
/* ---------- sky ---------- */
function skyPx(sk, s2, U) { var y, x, p = 0, r, g, b, F = fb, j, k; for (y = 0; y < HZ + 2; y++) { j = y * 3; r = sk[j]; g = sk[j + 1]; b = sk[j + 2]; if (U < 0.01) for (x = 0; x < W; x++, p += 3) { F[p] = r; F[p + 1] = g; F[p + 2] = b; } else for (x = 0; x < W; x++, p += 3) { k = ((x - y * 0.5 - 52) / 9 | 0) * 0.17; k = (k < 0 ? 0 : k > 1 ? 1 : k) * U; F[p] = r + (s2[j] - r) * k; F[p + 1] = g + (s2[j + 1] - g) * k; F[p + 2] = b + (s2[j + 2] - b) * k; } } }
function overPx(T, w0, w1, w2, lv, off, ov) {
  var x, y, p = 0, j, q, a, F = fb, A = T[0], B = T[1], E = T[2];
  for (y = 0; y < HZ + 1; y++) for (x = 0; x < W; x++, p += 3) { j = ((y * 1.3 | 0) << 8) + ((x + off) & 255); q = A[j] * w0 + B[j] * w1 + E[j] * w2; q = lv[q < 0.34 ? 0 : q < 0.45 ? 1 : q < 0.56 ? 2 : q < 0.68 ? 3 : 4]; a = ov * (y > 17 ? 1 - (y - 17) / 13 : 1); F[p] += (q[0] - F[p]) * a; F[p + 1] += (q[1] - F[p + 1]) * a; F[p + 2] += (q[2] - F[p + 2]) * a; }
}
/* the storm: one heavy mass, lowest on the right, torn along its lower edge, over a low ragged strip of light */
function massPx(T, N, c, up, off, fl) {
  var x, y, e, j, q, F = fb, i, t, a;
  for (x = 0; x < W; x++) { q = x + off; e = 17 + 5.5 * smooth01(x, 14, 110) + (T[(29 << 8) + (q & 255)] - 0.5) * 6 + 1.8 * hsh((q >> 3) % 97) + 1.2 * hsh((q >> 1) % 89 + 7) - 38 * (1 - smooth01(up * 1.7 - x * 0.0055, 0, 1)); e = MT.min(22, e - 1.5);
    for (y = 0; y < e; y++) { a = e - y < 1 ? e - y : 1; j = ((y * 2 & 63) << 8) + ((q + (y >> 1)) & 255); q = T[j] * 0.7 + N[((y * 2 + 9) & 63) * 256 + ((x + off) & 255)] * 0.3; t = e - y < 1.6 ? 4 : e - y < 4 ? 0 : q < 0.36 ? 0 : q < 0.48 ? 1 : q < 0.62 ? 2 : 3; q = c[t]; i = (y * W + x) * 3; F[i] += (q[0] + fl - F[i]) * a; F[i + 1] += (q[1] + fl - F[i + 1]) * a; F[i + 2] += (q[2] + fl - F[i + 2]) * a; q = x + off; } }
}
function mistPx(T, col, al, y0, y1, off) {
  var x, y, i, a, n, F = fb, c0 = col[0], c1 = col[1], c2 = col[2]; for (y = y0; y < y1; y++) { if (al[y] < 0.01) continue; for (x = 0; x < W; x++) { n = T[(((y * 2) & 63) << 8) + ((x + off + y) & 255)]; a = al[y] * (n > 0.6 ? 1.15 : n > 0.4 ? 0.9 : 0.62); if (a > 1) a = 1; i = (y * W + x) * 3; F[i] += (c0 - F[i]) * a; F[i + 1] += (c1 - F[i + 1]) * a; F[i + 2] += (c2 - F[i + 2]) * a; } }
}
var CY = [3, 13, 11], CS = [-2.6, -2.1, -1.7];
function clouds(S, sc, dt, first) { var i, on = sc === 1, sp; S.cn = 0; if (first && !on) S.cx = [150.5, 190.5, 230.5]; for (i = 0; i < 3; i++) { if (!on && S.cx[i] >= 128) S.cx[i] = 130 + i * 44; else { sp = -CS[i] + (on ? (S.cx[i] > [62, 108, 128][i] && S.v[1] < 0.98 ? 11 : 0) : 13); S.cx[i] -= sp * dt; if (S.cx[i] < -46) S.cx[i] = on ? 129.5 : 130 + i * 44; } if (S.cx[i] < 128) S.cn++; } }
function cloudPx(q, x0, y0, c) { var x, y, m, i, X; x0 = MT.round(x0); for (y = 0; y < q.h; y++) for (x = 0; x < q.w; x++) { m = q.m[y * q.w + x]; X = x0 + x; if (!m || X < 0 || X >= W) continue; i = ((y0 + y) * W + X) * 3; m = c[m]; fb[i] = m[0]; fb[i + 1] = m[1]; fb[i + 2] = m[2]; } }
/* a great calm glider of the high air, far off: a long body, two broad slow wings, a trailing tail; it crosses in three quarters of a minute */
function glider(S, t, col, lit, a) {
  var p = t / 46, x, y, f, g, P = TX, d = C(col), e = C(lit); if (p < 0 || p > 1 || a < 0.02) return; x = 146 - 178 * p; y = 20.5 + 1.4 * MT.sin(p * 9); f = MT.sin(t * 1.2); g = MT.sin(t * 1.2 - 0.7);
  P[0] = x - 4; P[1] = y - 0.6; P[2] = x + 7; P[3] = y - 0.4; P[4] = x + 7.5; P[5] = y - 1.6 - 1.6 * f; P[6] = x + 9; P[7] = y - 2.6 - 3.6 * g; P[8] = x + 5; P[9] = y - 2.4 - 2.6 * f; P[10] = x; P[11] = y - 1.8 - 0.9 * f; fill(P, 6, null, e[0], e[1], e[2], 0.85 * a, 0);
  P[0] = x - 8; P[1] = y + 0.3; P[2] = x - 6; P[3] = y - 1.2; P[4] = x - 1; P[5] = y - 1.9; P[6] = x + 6; P[7] = y - 1; P[8] = x + 13; P[9] = y + 0.5 * f - 0.4; P[10] = x + 22; P[11] = y + 1.6 * g; P[12] = x + 13; P[13] = y + 0.5 + 0.5 * f; P[14] = x + 5; P[15] = y + 1.4; P[16] = x - 3; P[17] = y + 1.9; P[18] = x - 7; P[19] = y + 1.3; fill(P, 10, null, d[0], d[1], d[2], a, 0);
  P[0] = x - 4; P[1] = y; P[2] = x + 7; P[3] = y + 0.2; P[4] = x + 8.5; P[5] = y + 1.8 - 2.4 * f; P[6] = x + 10; P[7] = y + 3.4 - 5 * g; P[8] = x + 5; P[9] = y + 3.4 - 3.6 * f; P[10] = x - 1; P[11] = y + 2.2 - 1.2 * f; fill(P, 6, null, (d[0] + e[0]) / 2, (d[1] + e[1]) / 2, (d[2] + e[2]) / 2, a, 0);
}
/* ---------- what moves on the water and through the air ---------- */
function ring(S, x, y, life, r) { if (S.rg.length < 30) S.rg.push([x, y, 1e-9, life, r]); }
function rings(S, dt, c, k) {
  var i, n = 0, q, p, x, y, rx, ry, a, d, dy, j, F = fb; for (i = 0; i < S.rg.length; i++) { q = S.rg[i]; q[2] += dt; if (q[2] >= q[3]) continue; S.rg[n++] = q; p = q[2] / q[3]; rx = 1 + q[4] * MT.sqrt(p); ry = MT.max(0.7, rx * 0.3); a = (1 - p) * k * 0.75 * MT.min(1, p * 8); if (a < 0.03) continue;
    for (y = MT.max(29, MT.floor(q[1] - ry - 1)); y <= q[1] + ry + 1 && y < H; y++) { dy = (y - q[1]) / ry; for (x = MT.max(0, MT.floor(q[0] - rx - 1)); x <= q[0] + rx + 1 && x < W; x++) { j = y * W + x; if (S.T[j]) continue; d = (x - q[0]) / rx; d = MT.sqrt(d * d + dy * dy) - 1; d = 1 - MT.abs(d) * ry * 1.25; if (d <= 0) continue; d *= a; j *= 3; F[j] += (c[0] - F[j]) * d; F[j + 1] += (c[1] - F[j + 1]) * d; F[j + 2] += (c[2] - F[j + 2]) * d; } } }
  S.rg.length = n;
}
/* a fan of torn water where something strikes: p 0..1 */
var PLM = [[-1, 0.5, -0.6], [-0.7, 0.75, -0.35], [-0.25, 1, -0.1], [0.2, 0.82, 0.12], [0.55, 0.95, 0.34], [1, 0.45, 0.7]];
function plume(S, x, y, r, p, c) { var i, q, h, a, P = TX, d; if (p <= 0 || p >= 1) return; for (i = 0; i < 6; i++) { q = PLM[i]; h = r * q[1] * MT.min(1, 3.2 * p) * (1 - p * p * p); d = p * p * r * 0.5; a = p > 0.5 ? 1.7 * (1 - p) : 0.85; P[0] = x + q[0] * r * 0.3 - r * 0.17; P[1] = y + 0.5; P[2] = x + q[0] * r * 0.3 + r * 0.17; P[3] = y + 0.5; P[4] = x + q[0] * r * (0.42 + 0.5 * p) + r * 0.05; P[5] = y - h * 0.62 + d; P[6] = x + q[0] * r * (0.55 + 0.75 * p) + q[2] * 3; P[7] = y - h + d; P[8] = x + q[0] * r * (0.36 + 0.5 * p) - r * 0.07; P[9] = y - h * 0.5 + d; fill(P, 5, null, c[0], c[1], c[2], a, 0); } }
function seedsTick(S, dt, wind, c, still) {
  var i, n = 0, q, a, g; for (i = 0; i < S.se.length; i++) { q = S.se[i]; q[4] += dt; q[2] += (-(1.6 + 26 * wind) * (0.8 + 0.4 * q[5]) - q[2]) * dt * 0.8; q[3] += ((1.1 + q[5] * 0.8 - 4 * wind * MT.sin(q[4] * 1.3 + q[5] * 9)) - q[3]) * dt * 0.9; q[0] += (q[2] + 1.6 * MT.sin(q[4] * 1.1 + q[5] * 20)) * dt; q[1] += q[3] * dt; g = 34 + q[5] * 26; if (q[1] > g) { ring(S, q[0], g, 2, 5); continue; } if (q[0] < -3 || q[4] > 60) continue; S.se[n++] = q; if (q[0] > 65 && q[0] < 91 && q[1] > 16 && q[1] < 44) continue; /* behind the stone */ a = MT.min(1, q[4] * 3); if (q[0] < 60 && q[1] < 18) a *= 0.6; pxs(q[0], q[1], c, a, 1); pxs(q[0] + (q[5] > 0.5 ? 1 : 0), q[1] - 1, c, a * 0.7, 1); pxs(q[0] + (q[5] > 0.5 ? 0 : 1), q[1] - 1, c, a * 0.35, 1); } S.se.length = n;
}
function wring(S, x, y) { x = MT.round(x); y = MT.round(y); if (x > 1 && x < 126 && y > 30 && y < H && !S.T[y * W + x]) ring(S, x, y, 0.8, y > 44 ? 3.8 : 2.4); }
function fallTick(S, n, dt, w, first, WI) {
  var i, p, kind = w[9] > 0.5 ? 3 : w[8] > 0.5 ? 2 : w[7] > 0.5 ? 1 : 0, vy;
  while (S.pt.length < 200) { i = S.pt.length; S.pt.push({ x: hsh(i * 3.1) * 140 - 4 + 1e-9, y: hsh(i * 7.7) * 70 - 6 + 1e-9, z: hsh(i * 5.3), k: kind, on: 0, vy: 1e-9, vx: 1e-9, b: 0, g: 40.5 }); }
  for (i = 0; i < 200; i++) { p = S.pt[i];
    if (!p.on) { if (i < n && (first || hsh(i * 1.7 + MT.floor(S.clk * 4)) < 0.12)) { p.on = 1; p.k = kind; p.b = 0; if (!first) p.y = -2 - p.z * 14; p.x = hsh(i * 3.3 + S.clk) * (150 + 76 * WI) - 6; p.g = 33 + hsh(p.x * 1.7 + i) * 30; p.vy = 0; p.vx = 0; } else continue; }
    if (p.k === 0) { vy = 60 + p.z * 24 + 30 * w[6]; p.y += vy * dt; p.x -= WI * vy * 1.25 * dt; }
    else if (p.k === 1) { if (p.b === 0) { p.y += 58 * dt; if (p.y >= p.g) { p.y = p.g; p.b = 1; p.vy = -14 - 14 * p.z; p.vx = (p.z - 0.5) * 16; if (i % 3 === 0) wring(S, p.x, p.g); } } else { p.vy += 70 * dt; p.y += p.vy * dt; p.x += p.vx * dt; if (p.y > p.g) p.y = 99; } }
    else if (p.k === 2) { p.y += (34 + p.z * 12) * dt; p.x -= (5 + WI * 10) * dt; }
    else { p.y += (7 + p.z * 5) * dt; p.x += (MT.sin(S.clk * 0.9 + i) * 2.4 - 1.5) * dt; }
    if (p.y >= p.g && p.k !== 1 || p.y > 64 || p.x < -8) { if (p.k === 0 && i % 3 === 0) wring(S, p.x, p.g); p.on = i < n ? 1 : 0; p.k = kind; p.b = 0; p.y = -2 - hsh(i + S.clk) * 8; p.x = hsh(i * 3.3 + S.clk) * (150 + 76 * WI) - 6; p.g = 33 + hsh(p.x * 1.7 + i) * 30; }
  }
}
function fallPx(S, c, w, WI) {
  var i, p, x, y, j, L; for (i = 0; i < 200; i++) { p = S.pt[i]; if (!p.on) continue; x = p.x; y = p.y; if (y < -5) continue; j = x < 62 && y < 18 ? 0.5 : 1;
    if (p.k === 0) { L = p.z > 0.45 ? 4 + w[6] * 2 : 3; for (j = 0; j < L; j++) px(MT.floor(x) + (j * WI * 1.25 | 0), y - j, c.rn, (x < 62 && y < 18 ? 0.36 : 0.7) * (p.z > 0.45 ? 1 : 0.6)); }
    else if (p.k === 1) { px(x, y, c.wh, j); if (p.z > 0.3) { px(x + 1, y, c.hs, j); px(x, y + 1 > 63 ? 63 : y + 1, c.hs, j); } }
    else if (p.k === 2) { if (i % 3) { px(x, y, c.rn, 0.8 * j); px(x, y - 1, c.rn, 0.6 * j); } else { px(x, y, c.wh, j); px(x + 1, y, c.wh, 0.8 * j); } }
    else { px(x, y, c.wh, j); if (p.z > 0.55) { px(x + 1, y, c.wh, j); px(x, y + 1, c.wh, j); px(x + 1, y + 1, c.wh, j * 0.8); } } }
}
/* water that falls from the overhangs of the sails and from the leaves that tip over */
function stream(S, x, y0, y1, a, c, wide) { var y, k, n = 0; for (y = MT.round(y0); y < y1; y++, n++) { k = S.ht[((((y - S.wf * 0.9) | 0) >> 1) * 13 + (x | 0) * 7) & 1023]; if (k < 0.24) continue; pxs(x, y, c, a * (0.6 + 0.4 * k), 1); if (wide && k > 0.45) pxs(x + 1, y, c, a * 0.6, 1); } }
function spouts(S, v, c) { var i, q; for (i = 0; i < SPT.length; i++) { q = SPT[i]; stream(S, q[0], q[1], q[1] + (q[2] - q[1]) * MT.min(1, v * 1.4), 0.9 * MT.min(1, v * 2), c, q[3]); if (v > 0.8 && hsh(MT.floor(S.clk * 5) + i * 9) < 0.06) wring(S, q[0] + 1, q[2] + 1); } }
var SPT = [[66, 20, 42, 1], [69, 21, 42, 0], [26, 25, 40, 1], [90, 30, 42, 0], [9, 36, 49, 1], [30, 34, 40, 0]];
function tipping(S, dt, on, c) {
  var i, q, u, a; S.tk += dt; if (S.tk > 1.15) { S.tk = 0; if (on) { S.tq = (S.tq + 5) % 14; if (S.tq !== 13 && S.ta[S.tq] <= 0) S.ta[S.tq] = 2.6; } }
  for (i = 0; i < 14; i++) { if (S.ta[i] > 0) { S.ta[i] -= dt; u = 1 - S.ta[i] / 2.6; a = smooth01(u, 0, 0.35) * (1 - smooth01(u, 0.6, 1)); S.tip[i] = a * 0.6 * (S.lx[i] < PLANT[3 + (i / 7 | 0)].x ? -1 : 1); if (u > 0.22 && u < 0.75) stream(S, S.lx[i], S.ly[i] + 1, i < 7 ? 51 : 54, 0.95, c, 1); if (u > 0.5 && u - dt / 2.6 <= 0.5) ring(S, S.lx[i], i < 7 ? 52 : 55, 1.6, 7); } else S.tip[i] *= 0.9; }
}
/* icicles under the overhangs */
function icicles(S, ice, c) { var i, q, y, L, n, Q, u, x; for (n = 2; n < 5; n++) { Q = SAIL[n]; for (i = 0; i < 7; i++) { u = 0.62 + i * 0.055; x = MT.round(Q.x + prof(Q.p, u, 1) + 0.4); if (x < 0) continue; y = MT.round(Q.y - u * Q.h); L = ice * (1.5 + 5 * S.ht[i * 9 + n * 50]); for (q = 0; q < L; q++) pxs(x, y + q, q < L - 1 ? c.icc : c.i1, 0.95, 1); } } }
/* now and then the hero stone sheds a slab from its flank */
function slab(S, dt, c, sn) {
  var q = S.sb, x, y, i, j, k, A; if (q[0] < 0) return; q[0] += dt; k = q[0]; if (k < 0.7) { x = 86 + 0.4 * MT.sin(k * 22) * k; y = 28; } else { k -= 0.7; x = 86 + 5 * k; y = 28 + 30 * k * k; } if (y < 45) { A = sn > 0.4 ? c.sn : [0, 1, 2].map(function (i) { return STO[2][i] * (c.am[i] + 0.62 * c.WA[i] * c.wa + 0.5 * c.CB[i] * c.cb); }); if (q[0] > 0.72) S.scar = 1; for (j = 0; j < 3; j++) for (i = 0; i < 4 - (j === 0 ? 1 : 0); i++) pxs(x + i, y + j, A, 1, i < 2 ? 1 : 0.82); q[1] = 0; return; } if (!q[1]) { q[1] = 1e-9; ring(S, 91, 46, 3, 15); ring(S, 91, 46, 2, 9); ring(S, 91, 46, 4, 20); } q[1] += dt; plume(S, 91, 46, 8, q[1] / 1.1, c.fw); if (q[1] > 1.1) q[0] = -1;
}
/* balls of ice afloat in the pools */
function floaters(S, v, c) { var i, x, y; for (i = 0; i < 40; i++) { if (i / 40 > v) return; x = MT.round(hsh(i * 4.7) * 126 + 0.8 * MT.sin(S.clk * 0.8 + i)); y = MT.round(38 + hsh(i * 8.3) * 24); if (x < 1 || x > 126 || S.T[y * W + x] || x < 52 && y > 53 && i % 3) continue; px(x, y, c.wh, 1); px(x + 1, y, c.hs, 1); if (y > 46) px(x, y + 1, c.hs, 0.8); } }
/* ---------- */
function rgb3() { return new Float64Array(3); }
function setc(o, c) { o[0] = c[0]; o[1] = c[1]; o[2] = c[2]; }
var ZERO = [0, 0, 0], NUMS = 'ecl ax bx wa cb f10 fx fog N U snow wet ice hail slu frz tipg tws wave flood sh gl ga gb mr'.split(' ');
function weigh(S, sc, dt) {
  var i, q, a = 0, b = 0, v = S.v, g = S.vg, p = S.pr; for (i = 0; i < 12; i++) { q = i === sc ? 1 : -1; v[i] = clamp(v[i] + q * dt / 10, 0, 1); if (S.since > 4) g[i] = clamp(g[i] + q * dt / 12, 0, 1); if (q < 0 || S.since > 3) p[i] = clamp(p[i] + q * dt / (q > 0 ? 9 : 6), 0, 1); S.w[i] = v[i] * v[i] * (3 - 2 * v[i]); S.wg[i] = g[i] * g[i] * (3 - 2 * g[i]); a += S.w[i]; b += S.wg[i]; }
  for (i = 0; i < 12; i++) { S.w[i] /= a || 1; S.wg[i] /= b || 1; }
}
function tone(S, n, w, o) { var r = 1e-7, g = 1e-7, b = 1e-7, i, j, c, m; for (i = 0; i < 12; i++) if (w[i] > 0.001) for (j = 0; j < 3; j++) if (S.dw[j] > 0.001) { c = PAL[i][j][n]; m = w[i] * S.dw[j]; r += c[0] * m; g += c[1] * m; b += c[2] * m; } o[0] = r; o[1] = g; o[2] = b; }
function val(L, w) { var s = 1e-9, i; for (i = 0; i < 12; i++) s += L[i] * w[i]; return s; }
function init(S, sc, k) {
  var i; S.v = new Float64Array(12); S.vg = new Float64Array(12); S.pr = new Float64Array(12); S.w = new Float64Array(12); S.wg = new Float64Array(12); S.dw = new Float64Array(3); S.v[sc] = S.vg[sc] = S.pr[sc] = 1; S.sc = sc; S.since = 99 + 1e-9; S.el = k.el; S.clk = 0.5 + 1e-9;
  S.pc = []; for (i = 0; i < 9; i++) S.pc.push(rgb3()); S.sk = new Float32Array(H * 3); S.s2 = new Float32Array(H * 3); S.lv = [0, 0, 0, 0, 0]; S.al = new Float32Array(H); S.cc = [ZERO, ZERO, ZERO, ZERO]; S.mc = [ZERO, ZERO, ZERO, ZERO, ZERO];
  S.cx = [62.5, 108.5, 150.5]; S.cn = 0; S.pt = []; S.rg = []; S.se = []; S.live = 0; S.od = 1e-9; S.md = 1e-9; S.wo = 1e-9; S.wf = 1e-9; S.ph = 0.64 + 1e-9; S.tt = 3 + 1e-9; S.lsp = 1e-9; S.scar = 1e-9; S.sb = [-1, 1e-9, 24]; S.sd = [0.55, 0.8]; S.tk = 1e-9; S.tq = 0;
  S.wb = new Float64Array(5); S.th = new Float64Array(5); S.op = new Float64Array(5); S.dr = new Float64Array(5); S.da = new Float64Array(5); S.db = new Float64Array(5); S.tip = new Float64Array(14); S.ta = new Float64Array(14); S.lx = new Float64Array(14); S.ly = new Float64Array(14);
  for (i = 0; i < 9; i++) S.se.push([14 + hsh(i * 3.7) * 108, 14 + hsh(i * 9.1) * 22, -2, 1e-9, 1e-9, hsh(i * 5.3)]);
  S.sf = STORMF.make({ id: 'twinsuns', x0: 0, x1: 128, y0: 0, y1: 27, top: 1, base: 19, ground: 27, free: [54, 100], light: 1, from: 1, size: 'wide' });
  S.g = { sn: rgb3(), icc: rgb3(), i1: rgb3(), wh: rgb3(), hs: rgb3(), s1: rgb3(), s2: rgb3(), fw: rgb3(), hz: rgb3(), wl: rgb3(), wd: rgb3(), fo: rgb3(), rc: rgb3(), gc: rgb3(), bc: rgb3(), rn: rgb3(), am: rgb3(), WA: rgb3(), CB: rgb3(), nm: rgb3(), rw: rgb3(), fl: new Float64Array(5), tw: new Float64Array(5), pul: new Float64Array(5) }; for (i = 0; i < NUMS.length; i++) S.g[NUMS[i]] = 1e-9; S.hw = [1, 1e-9, 1e-9];
}
function mx3(o, d, u, n, D, U, N) { o[0] = d[0] * D + u[0] * U + n[0] * N; o[1] = d[1] * D + u[1] * U + n[1] * N; o[2] = d[2] * D + u[2] * U + n[2] * N; }
var WAd = [0.6, 0.42, 0.16], WAu = [0.5, 0.2, 0.02], WAn = [0.2, 0.09, 0.1], CBd = [0.1, 0.24, 0.42], CBu = [0.14, 0.3, 0.44], CBn = [0.2, 0.3, 0.42];
W3.add({
  id: 'twinsuns', name: 'Twin Suns',
  how: 'A warm shallow sea of stepped pools with leaning, layered stone sails, under a large orange sun and a small blue-white one that circle each other once a minute. Every tall thing throws two shadows, one blue and one rosy, violet where they cross, and they swing as the suns move. Great leaves turn to the stronger sun and open or fold with the weather. When the small sun passes behind the large one the light goes wholly orange and a tide wave spills from pool to pool. Seed heads burst, a slab drops from the stone, far off a great glider crosses. At night leaves and pools glow under two moons',
  ev: [{ id: 'meteor', mean: 700, dur: 5, ok: function (q) { return q.clear; }, night: true, draw: function (e) { meteor(e, 66, 4, 26, 12, '#d8f8ff'); } }],
  draw: function (c, o) {
    var k = wk(c, o), S = c.st.sp_twin3, first = !S, dt = k.dt, t = k.t, i, j, q, a, b, x, y, n, r;
    if (!S) { S = c.st.sp_twin3 = {}; build(S); }
    var sc = o.page && IX[o.page] !== undefined ? IX[o.page] : k.wx === 'clear' ? (k.wind > (S.sc === 2 ? 16 : 20) ? 2 : 0) : k.wx === 'cloudy' ? 3 : k.wx === 'rain' ? 5 : k.wx === 'snow' ? 9 : 11;
    if (first) init(S, sc, k);
    if (S.sc !== sc) { S.sc = sc; S.since = 0; } S.since += dt; S.clk += dt; S.el += clamp(k.el - S.el, -0.06 * dt, 0.06 * dt); k.el = S.el;
    weigh(S, sc, dt);
    var w = S.w, wg = S.wg, D = num3(k, 1, 0, 0), U = num3(k, 0, 1, 0), N = num3(k, 0, 0, 1), v = S.v, late = S.since > 5 || first, dark = MT.min(1, U + N), G = S.g;
    S.dw[0] = D; S.dw[1] = U; S.dw[2] = N; for (i = 0; i < 9; i++) tone(S, i, w, S.pc[i]);
    var ct = S.pc[0], cm = S.pc[1], cl = S.pc[2], ca = S.pc[5], cb = S.pc[6], fa = S.pc[7], ov = val(OV, w), sunv = val(SV, w), sl = val(SL, w), sto = v[11], fog = smooth01(v[4], 0, 1);
    function eas(key, to, up, dn) { S[key] = first ? to : S[key] + clamp(to - S[key], -dt / dn, dt / up); return S[key]; }
    var snow = eas('snow', sc === 9 && S.since > 4 ? 1 : 0, 13, 12), slu = eas('slu', sc === 8 && late ? 1 : 0, 10, 9), hail = eas('hail', sc === 7 && late ? 1 : 0, 12, 10), flood = eas('flood', late ? sc === 6 ? 1 : sc === 11 ? 0.45 : sc === 5 ? 0.2 : 0 : S.flood || 0, 13, 14), wet = eas('wet', late && (sc === 5 || sc === 6 || sc === 8 || sc === 11) ? 1 : 0, 9, 14), frz = eas('frz', late ? sc === 8 ? 0.62 : sc === 9 ? 0.3 : sc === 7 ? 0.12 : 0 : S.frz || 0, 13, 10), ice = eas('ice', sc === 8 && late ? 1 : 0, 12, 8);
    S.sf.on || v[10] > 0 ? 0 : 0; STORMF.step(S.sf, w[10], S.clk); var f10 = S.sf.flash || 0, stf = S.sf.on ? 1 - smooth01(S.sf.u || 0, 0, 0.4) * 0 : 1;
    /* the suns circle each other: ph 0 small one in front, 0.5 behind */
    S.ph += dt / TURN; if (S.ph >= 1) S.ph -= 1; a = S.ph * TAU; var sp = MT.sin(a), cp = MT.cos(a), drift = MT.sin(S.clk * 0.09);
    var ax = num3(k, CX - 5 * sp, 70, 67 + drift), ay = num3(k, 9.5 + 0.6 * sp, 37, 7), bx = num3(k, CX + 22 * sp, 92 + 3 * drift, 86 + 2 * drift), by = num3(k, 9 - 2.6 * sp, 10, 9), ecl = 0; if (N > 0.001) { if (N <= 0.5) { ax = 70; ay = 37; bx = 92 + 3 * drift; by = 10 + 56 * N; } else { ax = 67 + drift; ay = 7 + 62 * (1 - N); bx = 86 + 2 * drift; by = 9 + 56 * (1 - N); } } /* the suns set, then the moons come up */ if (cp < 0) ecl = D * (1 - smooth01(MT.abs(bx - ax), 3, 10)); if (D < 0.5 && N < 0.02) ecl *= D;
    var night = N > 0.5 ? 2 * N - 1 : 0, sgone = N < 0.5 ? 1 - 2 * N : 0, cgA = 1, cgB = 1; clouds(S, sc, dt, first); if (S.cn) for (i = 0; i < 3; i++) { q = S.cx[i] + S.cu[i].w / 2; j = S.cu[i].w / 2 + 2; if (MT.abs(CY[i] + 6 - ay) < 9) cgA = MT.min(cgA, 1 - 0.9 * clamp((j - MT.abs(q - ax)) / 6, 0, 1)); if (MT.abs(CY[i] + 6 - by) < 7) cgB = MT.min(cgB, 1 - 0.9 * clamp((j - MT.abs(q - bx)) / 5, 0, 1)); }
    var IA = sl * (D + 0.7 * night), IB = sl * (D * (0.95 + 0.25 * cp) * (1 - ecl) + U + (N > 0 ? night : 0)); if (N > 0.02 && N <= 0.5) IB = sl * U * sgone;
    /* light */
    for (i = 0; i < 3; i++) G.am[i] = S.pc[8][i] / 255; mx3(G.WA, WAd, WAu, WAn, D, U, N); mx3(G.CB, CBd, CBu, CBn, D, U, N); for (i = 0; i < 3; i++) G.nm[i] = G.am[i] + G.WA[i] * sl * (D + N * 0.7) + G.CB[i] * sl;
    if (ecl > 0) { G.am[0] *= 1 + 0.12 * ecl; G.am[1] *= 1 - 0.12 * ecl; G.am[2] *= 1 - 0.34 * ecl; } for (i = 0; i < 3; i++) G.am[i] += f10 * [0.12, 0.11, 0.16][i];
    G.ecl = ecl; G.ax = ax; G.bx = bx; G.wa = IA; G.cb = IB; G.f10 = f10; G.fx = S.sf.fx || 76; G.fog = fog; G.N = N; G.U = U; G.snow = snow; G.wet = wet; G.ice = ice; G.hail = hail; G.slu = slu; G.frz = frz; G.tipg = v[10];
    a = U * MT.max(sunv, 0.55 * w[10] + 0.3 * w[4] + 0.25 * w[3] + 0.3 * sto); G.rw[0] = 0.75 * a; G.rw[1] = 0.34 * a; G.rw[2] = 0.08 * a;
    setc(G.sn, mix(cl, '#ffffff', 0.75 * D + 0.35 * dark)); if (N > 0.02) setc(G.sn, mix(G.sn, '#8ca8dc', 0.45 * N)); setc(G.icc, mix(G.sn, '#c8f0ff', 0.6)); setc(G.i1, mix(G.sn, S.pc[3], 0.34)); setc(G.wh, mix(G.sn, '#ffffff', 0.5)); setc(G.hs, mix(G.sn, '#88a4d4', 0.5)); setc(G.s1, mix(G.sn, cb, 0.28)); setc(G.s2, mix(G.sn, S.pc[4], 0.55)); setc(G.fw, mix(S.pc[3], '#ffffff', 0.62 - 0.22 * dark)); setc(G.hz, mix(fa, cl, 0.45));
    /* sky */
    var sk = S.sk, s2 = S.s2; for (y = 0; y < HZ + 2; y++) { a = MT.floor(y / 3) * 3 / 26; if (a < 0.5) { q = ct; r = cm; a *= 2; } else { q = cm; r = cl; a = MT.min(1, a * 2 - 1); } j = f10 * 12; for (i = 0; i < 3; i++) { x = q[i] + (r[i] - q[i]) * a; if (ecl > 0) x += (ECL[i] * (0.8 + 0.2 * y / 26) - x) * 0.42 * ecl; sk[y * 3 + i] = MT.min(255, x + j); } if (U > 0.01) { a = y / 26; s2[y * 3] = 34 + 100 * a; s2[y * 3 + 1] = 74 + 122 * a; s2[y * 3 + 2] = 132 + 84 * a; } }
    skyPx(sk, s2, U * MT.min(1, sunv + 0.25 * w[10]) * 0.85);
    a = val(STV, w) * (N + 0.3 * U) * (S.sf.on ? 1 - w[10] : 1); if (a > 0.03) for (i = 0; i < S.star.length; i++) { q = S.star[i]; px(q.x, q.y, q.c > 0.7 ? '#ffe0b0' : '#e8f4ff', a * (q.x < 62 && q.y < 18 ? 0.5 : 1) * q.b * (0.8 + 0.2 * MT.sin(t * 0.7 + q.p))); if (q.big && q.x > 62) px(q.x + 1, q.y, '#e8f4ff', a * 0.5); }
    if (U > 0.02 && sunv + w[10] > 0.02) glow(70, 28, 36, mix(cl, '#ffb050', 0.6), U * MT.max(sunv, w[10] * 0.6) * 0.75);
    a = fog * D * 0.6; if (a > 0.02) { glow(ax, ay, 15, '#ffd0a0', a); glow(bx, by, 8, '#e8f8ff', a); }
    if (sunv > 0.02) { if (cp < 0) { small(bx, by, sunv, D, U, N); large(ax, ay, sunv, D, U, N); } else { large(ax, ay, sunv, D, U, N); small(bx, by, sunv, D, U, N); } }
    if (sc < 4 || sc === 4) { a = (S.clk + 38) % 96 - 48; glider(S, a, mix(mix(fa, cb, 0.3), cl, 0.12), mix(fa, cl, 0.4), (sc === 4 ? 0.55 : 0.9) * MT.min(1, S.since / 8)); }
    if (ov > 0.01) { S.od += dt * (1.2 + k.wf * 7); for (i = 0; i < 5; i++) S.lv[i] = mix(cb, ca, i / 4); q = w[3] + w[5] + 1e-6; a = w[4] + w[8]; r = w[6] + w[9] + w[11]; j = q + a + r + 1e-6; overPx(S.oc, q / j, a / j, r / j, S.lv, S.od | 0, MT.min(1, ov * 1.05) * (1 - 0.6 * fog)); }
    if (S.cn > 0) { q = S.cc; q[1] = mix(ca, '#ffffff', D * 0.6); q[2] = mix(ca, cb, 0.42); q[3] = mix(cb, D > 0.5 ? '#f0b8c0' : cl, 0.3); if (U > 0.05) { q[2] = mix(q[2], '#c0688c', U * 0.7); q[3] = mix(q[3], '#ff9c60', U * 0.75); } for (i = 2; i >= 0; i--) if (S.cx[i] < 128) cloudPx(S.cu[i], S.cx[i], CY[i], q); }
    if (S.sf.on) { q = S.hw; q[0] = D; q[1] = U; q[2] = N; STORMF.draw(S.sf, fb, W, H, q, [ct, cm, cl], null, null); }
    if (sto > 0.01) { S.md += dt * 5; q = S.mc; q[0] = cb; q[1] = mix(cb, ca, 0.35); q[2] = mix(cb, ca, 0.62); q[3] = ca; q[4] = mix(cb, cl, 0.3); massPx(S.oc[0], S.nz, q, sto, S.md | 0, 0); }
    /* pools */
    S.wo += dt * (2.2 + 9 * w[2] + 18 * w[11] + 2 * w[6]); S.wf += dt * (13 + 9 * w[6] + 6 * w[11]); if (S.wf > 7168) S.wf -= 7168; var stm = smooth01(sto, 0.3, 1);
    j = stm > 0.5 ? 5.4 : 10; S.tt += dt; if (stm < 0.5 && !first && sp * S.lsp < 0) S.tt = 99; S.lsp = sp; if (S.tt > j + 2 * (stm > 0.5 ? 0 : 1)) { S.tt = 0; } a = MT.abs(sp); q = 1 - smooth01(a, 0.1, 0.55); S.big = first ? q : S.tt < 0.2 ? q : S.big;
    G.tws = MT.max(0.35 + 0.65 * S.big, stm) * (1 - 0.8 * MT.max(slu, w[3], w[10] * 0.7)); for (i = 0; i < 5; i++) { q = (S.tt - i * 1.35) / (i < 2 ? 1.3 : 1.7); G.tw[i] = q; a = smooth01(q, 0.7, 1.1) * (1 - smooth01(q, 1.5, 2.6)); G.fl[i] = (val(FLO, wg) + a * G.tws * 0.75) * (1 - slu); a = MT.cos(S.clk * 1.05 - i * 0.85); G.pul[i] = a > 0 ? a * a * a : 0; }
    G.wave = val(WAV, wg); setc(G.wl, S.pc[3]); setc(G.wd, S.pc[4]); setc(G.fo, mix(S.pc[3], '#ffffff', 0.55 - 0.2 * dark)); G.flood = flood; G.sh = smooth01(v[1], 0.1, 0.9); G.gl = N * (0.62 - 0.25 * snow - 0.2 * slu + 0.12 * w[10]) + U * 0.1; setc(G.rc, mix(mix(fa, '#a05070', 0.35), S.pc[4], 0.3)); setc(G.rc, [G.rc[0] * 0.82, G.rc[1] * 0.8, G.rc[2] * 0.84]);
    G.ga = MT.min(1, sunv * (D * 0.85 * cgA + U) + night * 0.45 * sunv + w[10] * U * 0.6); G.gb = MT.min(1, sunv * (D * 0.95 * cgB * (1 - ecl) + U * sgone + night * 0.7)); setc(G.gc, mix(mix('#ffd48c', '#ff9c4c', U), '#ffb8a0', N)); setc(G.bc, mix('#f4fdff', '#c8e4ff', N)); G.mr = 0.6 * (1.1 * w[3] + 0.7 * w[10] + 0.4 * w[4] + 0.45 * N * (1 - w[11]) + 0.35 * w[5]) * (1 - G.sh); if (G.mr > 0.65) G.mr = 0.65;
    var pp = S.clk * 4.6; PG2 = S.gn; PP = pp;
    /* leaves */
    var opn = val(OPN, w) * (1 - 0.1 * U - 0.06 * N), drp = val(DRP, w), bnd = val(BND, w), wB = smooth01(cp, -0.35, 0.35) * (1 - ecl), one = MT.min(1, sl * 2.2); if (cgA < 0.5) wB = MT.max(wB, 1 - cgA); if (cgB < 0.5) wB *= cgB * 2; if (dark > 0.5) wB = 1;
    for (i = 0; i < 5; i++) { q = PLANT[i]; x = ax + (bx - ax) * wB; a = clamp((x - q.x) / 42, -0.85, 0.85) * one; if (first) { S.th[i] = a; S.op[i] = opn; S.dr[i] = drp; } S.th[i] += clamp(a - S.th[i], -0.2 * dt, 0.2 * dt); S.op[i] += clamp(opn - S.op[i], -0.16 * dt, 0.16 * dt); S.dr[i] += clamp(drp - S.dr[i], -0.2 * dt, 0.2 * dt); a = bnd * (0.62 + 0.24 * MT.sin(S.clk * 1.5 - q.x * 0.05) + 0.14 * MT.sin(S.clk * 2.7 - q.x * 0.09)); S.wb[i] = a * 0.8 + 0.025 * MT.sin(S.clk * 0.7 + i * 2); S.da[i] = clamp((ax - q.x) / 12, -1, 1); S.db[i] = clamp((bx - q.x) / 12, -1, 1); }
    /* shadows, one map for each sun; a third for the mirror */
    S.A.fill(0); S.B.fill(0); a = num3(k, 0.6, 0.72, 0.55); if (IA > 0.03) shadows(S, ax, 0.036, a, S.A, 0.94, 0); if (IB > 0.03) shadows(S, bx, 0.036, a, S.B, 0.94, 0); if (G.mr > 0.03) { S.M.fill(0); shadows(S, 0, 0, 0.62, S.M, 1, 1); }
    groundPx(S, G); farIsles(S, mix(fa, cl, 0.34), mix(fa, cl, 0.12), mix(fa, D > 0.5 ? '#fff0d8' : cl, 0.6)); if (S.rg.length) rings(S, dt, G.fo, 1 - 0.7 * slu); if (hail > 0.1) floaters(S, hail, G);
    if (fog > 0.02) { for (y = 0; y < H; y++) S.al[y] = fog * (y < 14 ? 0.1 : y < 28 ? 0.1 + (y - 14) * 0.05 : y < 44 ? 0.8 - (y - 28) * 0.036 : 0.16); mistPx(S.oc[1], G.hz, S.al, 12, 52, S.clk * 3 | 0); }
    if (cgA < 1 || cgB < 1) { G.wa *= cgA; G.cb *= cgB; }
    r = G.wa; if (U > 0) G.wa += 0.5 * U * MT.max(sunv, w[10] * 0.5); q = G.wa;
    G.wa = r; sailPx(S, 1, G); G.wa = q; plant(S, 0, G); plant(S, 1, G); G.wa = r; sailPx(S, 0, G); G.wa = q; plant(S, 2, G);
    if (fog > 0.02) { for (y = 0; y < H; y++) S.al[y] = fog * (y < 26 ? 0 : y < 46 ? 0.42 - MT.abs(y - 37) * 0.03 : 0); mistPx(S.oc[2], mix(G.hz, '#ffffff', 0.2 * D), S.al, 26, 48, S.clk * 5 | 0); }
    G.wa = r; sailPx(S, 2, G); sailPx(S, 3, G); sailPx(S, 4, G);
    slab(S, dt, G, snow); S.scar = MT.max(0, S.scar - dt / 40); S.sb[2] -= dt; if (S.sb[2] < 0) { S.sb[2] = 44; if (fog < 0.3 && slu < 0.3) S.sb[0] = 0; }
    if (ice > 0.05) icicles(S, ice, G); if (wet > 0.3 && (w[6] > 0.02 || w[11] > 0.02)) spouts(S, MT.min(1, w[6] + 0.6 * w[11]) * wet, G.fw);
    G.wa = q; plant(S, 3, G); plant(S, 4, G); tipping(S, dt, sc === 5 && S.since > 6, G.fw);
    if (N > 0.05) { a = N * (0.36 + 0.1 * MT.sin(S.clk * 1.05)); stem(S, 4, 1); glow(SP2[0], SP2[1] - 6, 17, '#ff70a8', a); stem(S, 3, 0.7); glow(SP2[0], SP2[1], 12, '#58e8a8', a * 0.8); }
    if (stm > 0.02) surf(S, stm, mix(G.fw, '#ffffff', 0.35 * D + 0.1));
    /* seed heads swell, burst, and the seeds drift off */
    for (i = 0; i < 2; i++) { S.sd[i] += dt / 26; if (S.sd[i] >= 1) { S.sd[i] = 0; if (snow < 0.3 && slu < 0.3 && sc !== 5 && sc !== 6 && sc !== 8 && sc !== 9) { stem(S, 3 + i, 1); for (j = 0; j < 7; j++) { a = -0.2 - 2.7 * j / 6; b = 7 + 9 * hsh(j * 3.1); S.se.push([SP2[0], SP2[1] - 2, MT.cos(a) * b, MT.sin(a) * b, 1e-9, hsh(j * 7.7 + i)]); } } } }
    seedsTick(S, dt, 0.9 * w[2] + 1.3 * w[11], mix(mix('#fff8dc', cl, 0.2), '#b8ffe0', N * 0.6), 0);
    if (v[2] > 0.05 && MT.floor(S.clk * 3.2) !== MT.floor((S.clk - dt) * 3.2) && S.se.length < 26) S.se.push([129, 10 + 34 * hsh(S.clk), -22, 1e-9, 1e-9, hsh(S.clk * 3)]); else if (S.se.length < 5 && sc < 5 && MT.floor(S.clk * 0.5) !== MT.floor((S.clk - dt) * 0.5)) S.se.push([129, 12 + 14 * hsh(S.clk), -4, 1e-9, 1e-9, hsh(S.clk * 3)]);
    if (w[3] > 0.3 && MT.floor(S.clk / 1.1) !== MT.floor((S.clk - dt) / 1.1)) { q = SPG[MT.floor(S.clk / 1.1) % 6]; ring(S, q[0], q[1], 4.2, q[2]); }
    /* what falls */
    setc(G.rn, mix(cl, '#e8f8ff', 0.6 - 0.15 * N));
    n = 0; for (i = 5; i < 12; i++) n += NP[i] * (i === sc ? smooth01(S.pr[i], 0, 1) : S.pr[i] * S.pr[i]); if (n > 0 || S.live) { a = 0.12 + 0.7 * w[11]; fallTick(S, n | 0, dt, w, first, a); if (first) for (i = 0; i < 40; i++) fallTick(S, n | 0, 0.05, w, false, a); fallPx(S, G, w, a); S.live = 0; for (i = 0; i < 200; i++) if (S.pt[i].on) { S.live = 1; break; } }
    a = MT.max(0.7 * fog, 0.55 * snow, 0.3 * w[5] * 0); if (a > 0.02) { for (y = 0; y < H; y++) S.al[y] = a * (y < 40 ? 0 : 0.3 * MT.sin((y - 40) / 24 * PI)); mistPx(S.oc[2], mix(G.hz, G.sn, 0.4), S.al, 40, H, S.clk * 6 | 0); }
    calm(S);
  }
});
var SPG = [[36, 52, 15], [104, 41, 9], [84, 52, 20], [55, 43, 11], [48, 62, 14], [14, 44, 8]]; /* springs that well up from below */
var PG2 = null, PP = 1e-9;
/* cloud shadows drift over the pools; each cloud throws two: bit 1 hides the orange sun, bit 2 the blue one */
function patch(x, y) { var e = (PG2[(((y * 3) & 63) << 8) + ((x + 256) & 255)] - 0.5) * 13, u = (x + PP + (y - 44) * 1.1 + e) % 92, z = (x + PP + 26 - (y - 44) * 0.6 + e) % 92; return (u > 4 && u < 44 ? 1 : 0) | (z > 4 && z < 40 ? 2 : 0); }
var ECL = [255, 158, 78];
function plant(S, n, G) { stalkDraw(S, n, G); if (n > 2 && S.op[n] > 0.3) { seedHead(S, n, G); } plantLeaves(S, n, 0, G, 0, 0, null, 1); }
function large(x, y, a, D, U, N) { if (y > 35) return; var n = N > 0.5; if (n) { moon(x, y, 2.4, '#ffd8c0', a); return; } glow(x, y, 17, '#ffb060', 0.75 * a * MT.max(D, 0.3)); aaDisc(x, y, 6.2, '#ff8c34', a); aaDisc(x, y - 0.3, 5, '#ffa844', a); aaDisc(x - 0.4, y - 0.8, 3.4, '#ffc460', a); }
function small(x, y, a, D, U, N) { if (y > 35) return; if (N > 0.5) { glow(x, y, 13, '#a8c8ff', 0.4 * a); moon(x, y, 4.2, '#e4f0ff', a); return; } glow(x, y, 11 + 5 * U, '#d0f0ff', 0.8 * a); aaDisc(x, y, 2.5, '#d8f4ff', a); aaDisc(x, y, 1.6, '#ffffff', a); }
/* a moon lit from the left, its dark part hardly lighter than the sky */
function moon(x, y, r, c, a) { var i, j, d, s, C1 = C(c), R = MT.ceil(r + 1), X = MT.round(x), Y = MT.round(y); for (j = -R; j <= R; j++) for (i = -R; i <= R; i++) { d = r + 0.4 - MT.sqrt(i * i + j * j); if (d <= 0) continue; s = i + 0.2 * j < r * 0.32 ? 1 : 0.24; px(X + i, Y + j, C1, a * MT.min(1, d) * s); } }
function farIsles(S, c1, c2, c3) { var i, j, q, L = S.isl; for (i = 0; i < L.length; i++) { q = L[i]; for (j = 0; j < q[2]; j++) px(q[0], q[1] - j, j === q[2] - 1 && q[2] > 1 ? c3 : q[3] ? c2 : c1, 1); } }
/* storm: where the seas strike stone they burst */
function surf(S, a, c) { var i, q, p; for (i = 0; i < SRF.length; i++) { q = SRF[i]; p = ((S.clk + q[3]) % 5.4) / 1.9; plume(S, q[0], q[1], q[2] * a, p, c); } }
var SRF = [[69, 45, 19, 0.4], [92, 46, 13, 2.1], [29, 43, 13, 3.3], [116, 39, 9, 1.2], [14, 53, 15, 4.6], [47, 37, 7, 2.7]];
/* colours in steps of four: the eye sees no difference, and the later passes meet far fewer colours */
function calm(S) { var A = S.u4 && S.u4.buffer === fb.buffer ? S.u4 : S.u4 = new Uint32Array(fb.buffer, fb.byteOffset, W * H * 3 >> 2), i, n = A.length; for (i = 0; i < n; i++) A[i] = A[i] & 0xfcfcfcfc | 0x02020202; }
