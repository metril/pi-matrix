/* Ice Moon: the hidden ocean of a frozen moon, seen in cross-section. Nobody lives here.
   Fixed, top to bottom: airless sky with the striped giant half risen behind the ridge; jagged blue ice; the thick shell with three cracks (x25, x60, x111) and lenses
   of light; the ocean; the sea floor with mineral chimneys (two on the left, three on the right) and rose crystal towers in the right corner. A small unmanned melt-probe hangs on its cable from a
   sledge-borne winch through a borehole at x44 and sweeps the dark with its lamp.
   Swimmers: the Ribbon (long, mint), the Kite (rosy wings, one long tail), the Great One (seldom, dims everything).
   Large events: the middle crack opens (geyser above, bubbles below); an ice block breaks from the ceiling, dips and freezes on again; a chimney collapses and grows back; the Great One. */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
/* sky top, low | giant light, middle, dark | ice light, middle, dark | glow | ocean top, middle, deep | rock light, dark ; day / dusk / night */
var PAL = [
  ['241c5c 5848a8 fff0d8 f0a878 b86890 f8feff a8dcf8 64a8e0 70fff0 58dcd4 22a4b0 1c7494 8c78b8 4c4484', '1c1444 a04468 ffd890 f08850 8c3c68 ffe0a8 f09878 8c5c98 ffd080 d8a070 4c7c88 243c6c b87088 3c2c60', '060820 141c48 a0b8f0 3c3c78 181c44 88d8f0 3480b8 1c4880 60fff0 1c98a8 10607c 0c3458 7468c0 28245c'],
  ['2c2468 6c60b8 fff4e0 f4b890 c07898 fffcf0 c0dcf4 7cacdc 8cfff0 74e4e0 38b0c4 2c80a8 9484bc 544c90', '1c2050 7868a4 ffe4b8 e8a08c 7c5088 ffdcd0 c090b8 6868a8 ffc0b0 c094b8 5c74a4 344878 a478a4 443868', '0a0e2c 202c60 b0c0f0 48508c 202854 98c8f4 4478bc 28488c 80f0ff 2890b8 1c5c90 143464 7078c0 2c2c64'],
  ['541c64 c0508c ffecc8 ffac68 c85c78 fff4e8 f0c4d8 b484c0 9cffd8 68e4b8 2ca894 207884 a07cac 5c4484', '380c3c d03c48 ffd070 ff7840 94284c ffd090 e07070 803c70 ffe070 e09058 687850 2c4c58 b86470 48284c', '180830 40206c c8a8f0 603c80 2c1c4c a0e0d0 40908c 285c74 90ffc0 28a084 14686c 104050 9060a8 34205c'],
  ['282c44 585c80 c8bcc4 8c8094 50486c dce4f0 a4b4d0 7488b0 a0e8e8 84b8c0 5c8c9c 44687c 84849c 50506c', '20243c 5c5464 b09c94 746470 3c3450 d0b8a8 90889c 5c6080 e8d0a8 a49c94 647480 3c4c60 88747c 403c54', '10121c 24283c 8088a0 343850 1c2034 90a4b8 506880 344860 90d0d0 48808c 2c5464 1c3848 606c88 282c44'],
  ['5c6c8c a8b8c8 ece4dc d4bcb4 a894a4 f4f8f8 cce0e8 98bccc c8fff4 b8e0d8 8cc0c0 68a0a8 98a4b0 687888', '6c4c74 d88ca0 ffe0c0 f0b0a0 b07c90 ffe0d0 e4a8b0 9c78a0 ffe8c0 ecb4b0 b48ca8 705c90 a880a0 604c74', '1c2c3c 3c5468 a0b8c0 586c7c 384858 a0c8cc 648c98 406474 b0fff0 64a8a4 44807c 2c5c68 688890 345060'],
  ['242868 4c58a8 e0d4e8 b08cc0 6c5498 dce8ff 8ca8ec 5870c8 90e0ff 7c9cf0 4c68c8 3c4ca0 8c78c0 4c3c88', '281848 744078 f0c0b8 b0709c 5c3874 e8b8d8 9470b8 5c4894 ffb0e0 b07cc0 6450a0 3c3074 a068a0 40285c', '0c0c30 202458 a0a0e8 444080 20204c 88a0f0 4458b4 2c3480 80c0ff 3c5cd0 2c3c98 1c2460 7c58c0 302060'],
  ['103c4c 2c7474 d4e4c8 88b498 487c7c dcfcf0 80d0bc 409494 a8ffd0 5cc49c 28907c 1c6868 789098 3c5468', '142c30 5c6c48 f0d890 b89c60 5c6050 e4dc98 8ca47c 487064 f0ff98 a8b470 4c8468 245450 8c8868 3c4440', '04181c 103c40 98c8b0 345c58 183438 88dcb8 34806c 205454 90ffb8 24946c 186450 104040 4c8478 1c3c40'],
  ['1c3c90 4c8ce0 ffffff f4c0a4 c480a4 ffffff c4ecff 74bcf4 c0ffff a0f0fc 4cc0ec 3090cc a0a0d8 5c5ca8', '1c2c70 dc8880 fff0d8 f8b08c a86888 fff0e0 b8c0e0 6484c0 ffe8c0 c4c8d0 5c98c0 345c94 b090b0 4c4878', '081440 1c3c80 c0d8ff 50649c 243464 c0ecff 5c9cdc 3060a0 b0f8ff 44a8e0 2470b0 184478 7888d0 303874'],
  ['3c3850 746c88 d4ccd0 a898a8 74687c e8ecec b0bcc8 7c88a0 b8dce0 98acb8 707c94 585c78 8c8498 585068', '30244c 905070 e0b0b8 a07490 584468 dcc0d0 987ca8 5c4c80 ffd8d0 b890ac 745c90 443868 9c7898 483860', '14141c 303040 98949c 484454 282838 a8b4b8 647080 404858 a8dcd8 587c88 3c5464 283848 707088 34344c'],
  ['4858a4 98acdc fff8f8 f0ccd0 bc98c0 ffffff dcecfc a4c4ec c8fcff c4ecf8 88c4e8 6498c8 b4bce0 7480b8', '403c78 d894a8 ffe8dc f4b4b0 a87098 fff0ec dcb8d4 9080b8 ffdcd8 e4c0d0 9488bc 5c5890 c8a0bc 6c5c90', '182050 384888 d0d8ff 707cb4 3c4880 d0e4ff 84a4e0 5070b4 c0f4ff 6ca8e0 4474b4 304c84 94a0d8 4c5898'],
  ['2c1070 6c34b8 ffe8f8 d084c8 7c3c98 f8f4ff b0a8ff 6c60dc c0f8ff 8098ff 4c58dc 3c3ca8 a47cd8 54389c', '1c0848 903090 ffc0c8 d06098 602870 f8c0e8 9868d0 5038a0 ffb8f8 a878e0 5040b4 2c2478 a85cb8 3c2068', '10042c 2c1064 d0a0f0 5c3090 2c1858 b0a0ff 5c48c8 342884 b0f0ff 5048e0 3828a0 20186c 8c50d0 341c70'],
  ['3c2064 90385c ffc8a0 cc6c50 782c48 d0dce0 7c98a8 4c647c 90ffe0 4c8c90 305c6c 284454 7c709c 443a68', '30103c a82c30 ffb060 d04c30 5c1828 e09888 8c5478 482c60 ff9850 90685c 3c4c58 202c3c 8c5068 3c2444', '100820 3c1838 c08080 542830 281420 8ca0a8 445868 2c3c4c ffa060 2c6470 1c404c 142834 745080 2c2048']
].map(function (r) { return r.map(function (s) { return s.split(' ').map(function (h) { return C('#' + h).slice(); }); }); });
/* per scene: how strong the light shafts are; how strong the middle geyser stays between eruptions; seconds between eruptions; current (smoke, motes); particles in the sky; in the ocean; swimmers about */
var SHV = [1, 1.1, 0.8, 0.12, 0.5, 0.5, 0.3, 1.2, 0.3, 0.7, 0.55, 0.25], GB = [0.2, 0.3, 0.6, 0.12, 0.15, 0.5, 0.9, 0.55, 0.4, 0.7, 0.2, 0.85], GP = [15, 14, 11, 19, 17, 13, 10, 10, 14, 13, 16, 9];
var CUR = [0.25, 0.35, 1.5, 0.1, 0.12, 0.2, 0.3, 0.3, 0.2, 0.15, 0.05, 2], NA = [0, 0, 0, 0, 0, 16, 30, 22, 26, 34, 0, 10], NO = [0, 0, 0, 0, 0, 70, 90, 62, 64, 66, 0, 26], SWM = [1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 0];
var SX = [[0, 13], [3, 11], [4, 12], [8, 15], [13, 15], [19, 10], [21, 12], [23, 15], [27, 16], [31, 15], [35, 12], [37, 15], [39, 16], [51, 16], [55, 12], [56, 14], [59, 16], [62, 16], [66, 13], [68, 15], [75, 15], [80, 17], [87, 15], [90, 17], [98, 17], [103, 13], [105, 15], [109, 16], [113, 16], [117, 10], [119, 12], [123, 6], [127, 11]];
var BX = [[0, 31], [4, 36], [6, 32], [10, 28], [17, 27], [23, 29], [28, 28], [31, 35], [33, 31], [38, 27], [47, 26], [51, 29], [54, 32], [56, 28], [59, 26], [63, 26], [66, 28], [78, 28], [82, 25], [92, 25], [97, 27], [101, 29], [104, 34], [106, 29], [110, 26], [116, 26], [120, 31], [122, 30], [126, 37], [127, 37]];
var FX = [[0, 56], [8, 57], [18, 58], [28, 60], [40, 62], [56, 62], [68, 61], [76, 59], [84, 58], [96, 57], [106, 59], [114, 60], [127, 58]];
var FAR = [[62, 15], [67, 13], [71, 15], [78, 13], [83, 15], [90, 14], [95, 12], [100, 15], [107, 13], [112, 15], [127, 14]];
function poly(P, x) { for (var i = 1; i < P.length; i++) if (x <= P[i][0]) return P[i - 1][1] + (P[i][1] - P[i - 1][1]) * (x - P[i - 1][0]) / (P[i][0] - P[i - 1][0]); return P[P.length - 1][1]; }
/* chimneys: x, foot, mouth, half width at the foot, lean, smoke 1 gold 0 dark ; the last but one (x100) is the one that collapses */
var CH = [[7, 59, 49, 2.2, -1, 1], [16, 60, 43, 3, 1, 0], [91, 60, 40, 3.8, 1, 1], [101, 60, 44, 2.6, 2, 0], [81, 61, 48, 2.3, -1.5, 1]], FALLS = 3;
/* crystals: foot x, foot y, half width, height, lean */
var CR = [[125, 62, 2.6, 19, 3], [119, 63, 3.2, 26, -2.5], [112, 62, 2, 14, -3], [122, 64, 1.8, 11, 4], [66, 63, 1.5, 7, 2], [62, 63, 1.8, 10, -2], [70, 63, 1, 4, 2.5]];
var LENS = [[13, 22, 5, 1.6, 0.12], [52, 22, 4, 1.5, 0.1], [83, 21, 7, 1.8, -0.08], [119, 21, 5, 1.7, 0.1]];
var CRX = [25, 60, 111], SHF = [[13, 3], [26, 2], [34, 2.5], [59, 3.5], [80, 4.5], [97, 2.5], [111, 3], [119, 3]];
var BRI = [[6, 34], [18, 27], [31, 34], [54, 30], [84, 26], [104, 32], [116, 27], [122, 32]], BLK = [2, 3, 5, 8, 7, 7, 5, 5, 3, 2, 1];
function rgb3() { return [1e-7, 1e-7, 1e-7]; }
function build(S) {
  var x, y, i, j, q, r, u, v, w, d, d2, e, h, n;
  S.star = mkStars(44, 15, 77); S.nz = tile(47, 9, 8); S.wd = tile(29, 5, 6); S.st = tile(83, 14, 9);
  S.sy = new Int16Array(W); S.by = new Int16Array(W); S.fy = new Int16Array(W); S.fr = new Int16Array(W); S.syn = new Int16Array(W); S.byn = new Int16Array(W); S.lit = new Int8Array(W); S.pl = new Uint8Array(W);
  for (x = 0; x < W; x++) { S.sy[x] = MT.round(poly(SX, x)); S.by[x] = MT.round(poly(BX, x)); S.fy[x] = MT.round(poly(FX, x) + 0.7 * MT.sin(x * 0.5)); S.fr[x] = MT.round(poly(FAR, x)); S.pl[x] = x < 25 ? 0 : x < 60 ? 1 : x < 111 ? 2 : 3;
    u = poly(SX, MT.min(127, x + 1)) - poly(SX, MT.max(0, x - 1)); S.lit[x] = u < -0.3 ? 1 : u > 0.3 ? -1 : 0; }
  /* the shell: large slanting facets of clear and clouded ice */
  S.ic = new Float32Array(W * H); q = []; for (i = 0; i < 13; i++) q.push([i * 10.5 + hsh(i * 3.7 + 1) * 7 - 3, 15 + hsh(i * 5.9 + 2) * 15, [-1, 0.7, -0.3, 1, -0.7, 0.3][i % 6]]);
  for (y = 6; y < 40; y++) for (x = 0; x < W; x++) { d = d2 = 1e9; e = 0; for (i = 0; i < q.length; i++) { u = (x - q[i][0]) * 0.62 + (y - q[i][1]) * 0.35; v = (y - q[i][1]); w = u * u + v * v; if (w < d) { d2 = d; d = w; e = q[i][2]; } else if (w < d2) d2 = w; } S.ic[y * W + x] = e; }
  /* cracks and the trees of light a discharge draws in the ice */
  S.ck = CRX.map(function (x0, n) { var a = [], x = x0, y; for (y = 0; y < 40; y++) { a.push(x); if (y > 11) x += [0, 1, 0, -1, -1, 0, 1, 0][(y * 5 + n * 3) & 7]; } return a; });
  S.tr = [
    [[8, 14, 12, 19, 19, 18, 22, 23, 30, 21, 34, 25, 41, 24], [22, 23, 25, 27]],
    [[66, 14, 70, 19, 78, 18, 82, 23, 91, 21, 95, 24], [78, 18, 83, 16, 88, 17]],
    [[122, 11, 119, 17, 112, 18, 108, 23, 100, 21, 95, 24, 86, 22], [108, 23, 105, 29]],
    [[51, 16, 55, 20, 63, 19, 67, 24, 76, 22, 80, 25]]
  ].map(function (T, n) { var L = [], i, j, q, k, m, d, k0; for (i = 0; i < T.length; i++) { q = T[i]; k = i ? 7 : 0; for (j = 2; j < q.length; j += 2) { d = MT.max(MT.abs(q[j] - q[j - 2]), MT.abs(q[j + 1] - q[j - 1])); for (m = 0; m < d; m++) L.push([MT.round(q[j - 2] + (q[j] - q[j - 2]) * m / d), MT.round(q[j - 1] + (q[j + 1] - q[j - 1]) * m / d), k++, i]); } } return L; });
  /* the giant */
  S.pn = []; var tx = bandTex(23, [2, 1, 1, 0, 0, 2, 1, 3, 3, 1, 0, 0, 1, 2, 3, 3, 0, 1, 0, 0, 2, 3, 1, 0, 0, 1, 3, 2, 1, 0, 2, 3, 1, 0], 3, [[96, 17, 13, 3, 3, 0], [205, 12, 10, 2, 0, 2]]);
  for (y = 0; y < 18; y++) for (x = 58; x < 117; x++) { u = (x - 87) / 26.5; v = (y - 26) / 26.5; d = MT.sqrt(u * u + v * v); e = clamp((1 - d) * 26.5 + 0.5, 0, 1); if (e <= 0) continue; if (d > 0.998) { u *= 0.998 / d; v *= 0.998 / d; } w = MT.sqrt(1 - u * u - v * v); r = u * 0.985 - v * 0.17; h = v * 0.985 + u * 0.17; S.pn.push([y * W + x, u, v, w, e, clamp(MT.floor((MT.asin(h) / PI + 0.5) * 64), 0, 63), MT.floor((MT.atan2(r, w) / TAU + 1) * 256), d]); }
  S.tx = tx;
  /* scenery under water: tone and kind of every pixel, and how far below open water it lies */
  S.sc = new Uint8Array(W * H); S.id = new Uint8Array(W * H); S.tp = new Uint8Array(W * H).fill(9); S.tn = new Float32Array(W * H);
  function put(x, y, k, id, t) { if (x < 0 || x > 127 || y < 0 || y > 63) return; var i = y * W + x; S.sc[i] = k; S.id[i] = id; S.tn[i] = t; }
  for (n = 0; n < CH.length; n++) { q = CH[n]; for (y = q[2]; y < 64; y++) { u = clamp((y - q[2]) / (q[1] - q[2]), 0, 1); e = [0.9, -0.5, 0.2, 1.3, 0, -0.6, 0.6][(y * 3 + n * 5) % 7]; w = q[3] * (0.55 + 0.5 * u) + e * 0.55; r = q[0] + q[4] * (1 - u); for (x = MT.floor(r - w); x <= r + w; x++) { v = (x + 0.5 - r) / (w + 0.3); put(x, y, y < q[2] + 2 ? 3 : 2, 20 + n, (v < -0.35 ? 0.95 : v < 0.3 ? 0.55 : 0.12) + (e > 0.8 ? 0.2 : 0) - 0.25 * u); } } }
  for (x = 0; x < W; x++) for (y = S.fy[x]; y < H; y++) { v = S.nz[(((y * 5) & 63) << 8) + ((x * 3) & 255)]; put(x, y, 1, 0, y === S.fy[x] ? 0.95 : (y - S.fy[x] < 2 + v * 2 ? 0.62 : 0.3) + (v > 0.6 ? 0.14 : 0)); }
  for (n = 0; n < CR.length; n++) { q = CR[n]; for (y = 0; y < q[3]; y++) { u = y / q[3]; w = q[2] * (u < 0.74 ? 0.8 + 0.27 * u : 1 * (1 - u) / 0.26); r = q[0] + q[4] * u; for (x = MT.floor(r - w + 0.5); x <= r + w; x++) { v = (x + 0.5 - r) / (w + 0.01); put(x, q[1] - y, 4, n + 1, v < -0.3 ? 0.9 : v < 0.35 ? 0.55 : 0.15); } } }
  for (x = 0; x < W; x++) { d = 0; for (y = 27; y < H; y++) { i = y * W + x; if (S.sc[i]) { S.tp[i] = MT.min(9, d); d++; } else d = 0; } }
  /* warm light of the vents, rose light of the crystals */
  S.gw = new Float32Array(W * H); S.gr = new Float32Array(W * H);
  for (y = 24; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; e = 0; for (n = 0; n < CH.length; n++) { q = CH[n]; u = (x - q[0] - q[4]) / (q[3] * 2.4 + 1); v = (y - q[2]) / (q[3] * 1.8 + 1); d = 1 - MT.sqrt(u * u + v * v); if (d > 0) e += d * d * 0.8; } S.gw[i] = MT.min(1, MT.floor(e * 11) / 10); e = 0; for (n = 0; n < CR.length; n++) { q = CR[n]; u = (x - q[0] - q[4] * 0.5) / (q[2] * 5.5); v = (y - q[1] + q[3] * 0.55) / (q[3] * 0.95); d = 1 - MT.sqrt(u * u + v * v); if (d > 0) e += d * 0.6; } S.gr[i] = MT.min(0.9, MT.floor(e * 9) / 9); }
  S.lf = new Float32Array(W * H); S.mo = []; for (i = 0; i < 54; i++) S.mo.push([hsh(i * 2.3) * 128, 29 + hsh(i * 4.9) * 30, hsh(i * 7.1), hsh(i * 9.7) * 6.28]);
}
function init(S, sc, k) {
  var i; S.v = new Float64Array(12); S.vg = new Float64Array(12); S.w = new Float64Array(12); S.wg = new Float64Array(12); S.dw = new Float64Array(3); S.v[sc] = S.vg[sc] = 1; S.sc0 = sc; S.since = 99 + 1e-9; S.el = k.el; S.clk = 0.5 + sc * 5.3 + 1e-9;
  S.pc = []; for (i = 0; i < 14; i++) S.pc.push(rgb3()); S.ri = new Uint8Array(33 * 3); S.ro = new Uint8Array(33 * 3); S.pt = []; S.bb = []; S.db = [];
  for (i = 0; i < 150; i++) S.pt.push({ x: 1e-9, y: 1e-9, z: hsh(i * 5.3), k: -1, on: 0, vy: 1e-9, a: i < 40 ? 1 : 0, g: 1e-9, b: 0 });
  for (i = 0; i < 40; i++) S.bb.push({ x: 1e-9, y: -9 + 1e-9, z: hsh(i * 3.1), on: 0 }); for (i = 0; i < 26; i++) S.db.push({ x: 1e-9, y: 1e-9, vx: 1e-9, vy: 1e-9, l: 1e-9 });
  S.gt = [8, 11, 5, 2, 9, 4, 1, 7, 3, 10, 12, 6][sc] + 1e-9; S.kt = [29, 35, 14, 24, 12, 38, 18, 26, 33, 16, 21, 5][sc] + 1e-9; S.ct = [24, 48, 34, 58, 30, 20, 26, 42, 52, 16, 36, 55][sc] + 1e-9; S.wt = [30, 20, 36, 44, 32, 26, 49, 22, 40, 18, 47, 41][sc] + 1e-9; S.fall = 1e-9; S.dr = 1e-9; S.ft = 3.4 + 1e-9; S.fn = 0; S.cur = 1e-9; S.rb = [62, -20, 40, 110, 20, 84, -30, 130, 50, 100, 10, 74][sc] + 1e-9; S.rv = sc % 2 ? -1 : 1; if (sc === 1) S.rv = 1; S.kb = [-14, 100, 30, -4, 120, 24, 60, 40, 140, 6, 112, -20][sc] + 1e-9; S.kv = [1, -1, 1, 1, -1, 1, 1, 1, -1, 1, -1, 1][sc]; S.rw = 0; S.kw = 0; S.mx = 66 + (sc * 23) % 50 + 1e-9; S.my = 14 + (sc * 31) % 90 + 1e-9; S.be = 1e-9; S.dv = 0; S.sh = 1e-9; S.pd = 1e-9; S.live = 0;
}
function weigh(S, sc, dt) {
  var i, q, a = 0, b = 0, v = S.v, g = S.vg; for (i = 0; i < 12; i++) { q = i === sc ? 1 : -1; v[i] = clamp(v[i] + q * dt / 10, 0, 1); if (S.since > 4) g[i] = clamp(g[i] + q * dt / 12, 0, 1); S.w[i] = v[i] * v[i] * (3 - 2 * v[i]); S.wg[i] = g[i] * g[i] * (3 - 2 * g[i]); a += S.w[i]; b += S.wg[i]; }
  for (i = 0; i < 12; i++) { S.w[i] /= a || 1; S.wg[i] /= b || 1; }
}
function tone(S, n, w, o) { var r = 1e-7, g = 1e-7, b = 1e-7, i, j, c, m; for (i = 0; i < 12; i++) if (w[i] > 0.001) for (j = 0; j < 3; j++) if (S.dw[j] > 0.001) { c = PAL[i][j][n]; m = w[i] * S.dw[j]; r += c[0] * m; g += c[1] * m; b += c[2] * m; } o[0] = r; o[1] = g; o[2] = b; }
function val(L, w) { var s = 1e-9, i; for (i = 0; i < 12; i++) s += L[i] * w[i]; return s; }
/* ramps of 33 tones: deep, middle at 14, top at 26, on towards the glow */
function ramp(o, a, b, c, d) { var i, j, u, p, q; for (i = 0; i < 33; i++) { if (i < 14) { p = a; q = b; u = i / 14; } else if (i < 26) { p = b; q = c; u = (i - 14) / 12; } else { p = c; q = d; u = (i - 26) / 7; } for (j = 0; j < 3; j++) o[i * 3 + j] = p[j] + (q[j] - p[j]) * u; } }
function skyPx(a, b, U, sx) { var x, y, p = 0, r, u, F = fb; for (y = 0; y < 20; y++) { r = MT.floor(y / 3) * 3 / 15; if (r > 1) r = 1; for (x = 0; x < W; x++, p += 3) { u = r; F[p] = a[0] + (b[0] - a[0]) * u; F[p + 1] = a[1] + (b[1] - a[1]) * u; F[p + 2] = a[2] + (b[2] - a[2]) * u; } } }
function giantPx(S, c, L, rot, ecl, fla, spot) {
  var i, q, p, e, v, t, r, g, b, F = fb, n = S.pn.length, l = MT.sqrt(L[0] * L[0] + L[1] * L[1] + L[2] * L[2]), lx = L[0] / l, ly = L[1] / l, lz = L[2] / l, a, k;
  for (i = 0; i < n; i++) { q = S.pn[i]; p = q[0] * 3; v = (q[1] * lx + q[2] * ly + q[3] * lz) * 1.25 + 0.22; v = v < 0 ? 0 : v > 1 ? 1 : MT.floor(v * 6) / 6 + 0.08; if (v > 1) v = 1; v *= 1 - 0.8 * ecl; t = S.tx[q[5] * W * 2 + ((q[6] + rot) & 255)]; a = t === 0 ? c[0] : t === 1 ? c[1] : t === 2 ? c[2] : c[3]; k = c[4];
    r = k[0] + (a[0] - k[0]) * v; g = k[1] + (a[1] - k[1]) * v; b = k[2] + (a[2] - k[2]) * v;
    if (ecl > 0.02 && q[7] > 0.9) { e = MT.min(1, (q[7] > 0.95 ? 1 : 0.45) * ecl * (0.85 - 0.3 * q[1])); r += (255 - r) * e; g += (226 - g) * e; b += (176 - b) * e; }
    if (spot > 0.02) { e = (q[1] - spot0) / 0.3; t = (q[2] + 0.72 + q[1] * 0.2) / 0.1; e = 1 - e * e - t * t; if (e > 0) { e = (e > 0.4 ? 0.85 : 0.5) * spot; r += (c[5][0] + (255 - c[5][0]) * fla - r) * e; g += (c[5][1] + (240 - c[5][1]) * fla - g) * e; b += (c[5][2] + (255 - c[5][2]) * fla - b) * e; } }
    e = q[4]; F[p] += (r - F[p]) * e; F[p + 1] += (g - F[p + 1]) * e; F[p + 2] += (b - F[p + 2]) * e; }
}
var spot0 = 0.12;
/* a geyser on an airless moon: a fan of streams that rise, spread and fall back, torn at the top */
var JH = [0.66, 0.9, 0.78, 1, 0.7, 0.86, 0.74];
function plume(S, x0, y0, h, wd, lean, t, c1, c2, a, sd) {
  var x, y, u, hw, cx, d, n, p, F = fb, c, k, j, f, q = (t * 20 + sd * 40) | 0; if (h < 1.5 || a < 0.03) return;
  for (y = y0; y > y0 - h - 1 && y >= 0; y--) { u = (y0 - y) / h; hw = 1 + wd * MT.pow(u, 1.1); cx = x0 + lean * u * u * h * 0.6; for (x = MT.max(0, MT.floor(cx - hw)); x <= cx + hw && x < W; x++) { d = (x + 0.5 - cx) / hw; if (d < -1 || d > 1) continue; f = (d + 1) * 3 + 0.5; j = f | 0; f -= j; f = f < 0.5 ? 1 - 2 * f : 2 * f - 1; k = JH[(j + sd) % 7] * (0.9 + 0.1 * MT.sin(t * 2.1 + j * 2.4 + sd)) * (1 - 0.13 * f) * (1 - 0.35 * d * d); n = S.st[(((y * 2 + q) & 63) << 8) + ((j * 37 + x * 5) & 255)]; k = k - u + (n - 0.5) * 0.5 * (0.3 + u); if (k < 0) continue; c = f < 0.4 && k > 0.2 || MT.abs(d) < 0.25 && u < 0.6 ? c1 : c2; k = a * (c === c1 ? 0.95 : k > 0.12 ? 0.75 : 0.45) * (x < 56 ? 0.75 : 1); p = (y * W + x) * 3; F[p] += (c[0] - F[p]) * k; F[p + 1] += (c[1] - F[p + 1]) * k; F[p + 2] += (c[2] - F[p + 2]) * k; } }
}
function aurora(S, t, a, fla, c) {
  var x, y, b, h, n, p, k, F = fb; for (x = 40; x < W; x++) { b = 11 + 2.6 * MT.sin(x * 0.075 + t * 0.22) + 1.3 * MT.sin(x * 0.17 - t * 0.31); h = 7 + 3 * MT.sin(x * 0.05 - t * 0.17); n = S.st[(20 << 8) + ((x * 3 + t * 5) & 255)]; for (y = MT.max(0, MT.floor(b - h)); y <= b; y++) { k = 1 - (b - y) / h; k = 1.5 * a * (0.12 + 0.88 * k) * (0.3 + 0.95 * n) * (0.6 + 0.4 * fla) * MT.min(1, (x - 40) / 24); if (k <= 0) continue; if (k > 0.95) k = 0.95; p = (y * W + x) * 3; F[p] += (c[0] - F[p]) * k; F[p + 1] += (c[1] - F[p + 1]) * k; F[p + 2] += (c[2] - F[p + 2]) * k; } }
}
function patchAt(x, y, t) { var u = (x - t * 7 + y * 0.5 + 9000) % 92, d = u < 46 ? u : 92 - u; return d < 19 ? 1 : d > 27 ? 0 : (27 - d) / 8; }
/* the shell of ice */
function shellPx(S, q) {
  var x, y, a, b, h, l, p, i, j, k, F = fb, R = S.ri, o, G = q.gl, lit, t = S.clk;
  for (x = 0; x < W; x++) { a = S.syn[x]; b = S.byn[x]; h = b - a; o = a - S.sy[x]; lit = S.lit[x]; k = q.sh > 0.01 ? q.sh * patchAt(x, 20, t) : 0;
    for (y = a; y < b; y++) { i = y - a; l = S.ic[(y - o) * W + x]; j = b - 1 - y;
      if (i < 3 + (lit > 0 ? 1 : 0)) l = i === 0 ? 26 : lit > 0 ? 25 : lit < 0 ? 15 : 21; else l = 19 - 13 * i / h + l * 2.4;
      l += q.add - 5 * k + (j < 4 ? (4 - j) * q.under : 0); if (i < q.snow) l = 28; if (q.fla > 0.02) l += q.fla * 2.5; l = l < 0 ? 0 : l > 32 ? 32 : l | 0; p = (y * W + x) * 3; F[p] = R[l * 3]; F[p + 1] = R[l * 3 + 1]; F[p + 2] = R[l * 3 + 2];
      if (j < 2) { k = 0; } if (j === 0) { F[p] += (G[0] - F[p]) * 0.62; F[p + 1] += (G[1] - F[p + 1]) * 0.62; F[p + 2] += (G[2] - F[p + 2]) * 0.62; } k = q.sh > 0.01 ? q.sh * patchAt(x, y, t) : 0; } }
}
function lenses(S, q, t) {
  var n, L, x, y, u, v, e, a, c = q.gl; for (n = 0; n < LENS.length; n++) { L = LENS[n]; a = 0.5 + 0.28 * MT.sin(t * 0.5 + n * 2.1) + q.fla * 0.5; a *= 1 - 0.6 * q.sh * patchAt(L[0], 20, t); var o = S.syn[L[0]] - S.sy[L[0]]; for (y = MT.floor(L[1] - L[3] - 1); y <= L[1] + L[3] + 1; y++) for (x = L[0] - L[2]; x <= L[0] + L[2]; x++) { v = (y - L[1] - (x - L[0]) * L[4]) / L[3]; u = MT.abs(x - L[0]) / (L[2] + 0.5); e = 1 - u - v * v * 0.8; if (e > 0.05) px(x, y + o, e > 0.5 ? q.lw : c, a * (e > 0.28 ? 1 : 0.6)); } }
}
function cracks(S, q, t, op) {
  var n, y, x, a, b, k, w; for (n = 0; n < 3; n++) { b = S.byn[CRX[n]]; w = op[n]; for (y = S.syn[CRX[n]]; y < b; y++) { x = S.ck[n][y]; k = 0.5 + 0.5 * MT.sin(y * 0.45 + t * 1.9 + n * 2); k = k * k; a = MT.min(1, 0.42 + 0.4 * k + w); px(x, y, w > 0.5 ? q.lw : q.gl, a); if (w > 0.12) { px(x + 1, y, q.gl, MT.min(1, w * 1.6)); if (w > 0.6) px(x - 1, y, q.gl, w * 0.8); } } }
}
function trees(S, n, f, age, c1, c2) { var L = S.tr[n], i, q, k; for (i = 0; i < L.length; i++) { q = L[i]; if (q[2] > age * 90) continue; k = q[3] ? 0.8 : 1; px(q[0], q[1], c1, f * k); if (!q[3]) px(q[0] + 1, q[1], c1, f * 0.85); px(q[0] - 1, q[1], c2, f * 0.4); px(q[0], q[1] + 1, c2, f * 0.35); } }
/* the light in the water: brightest under the ice, shafts from cracks and lenses, slow masses */
function lightF(S, q) {
  var x, y, n, i, s, w, a, c, l, u, L = S.lf, N = S.wd, t = S.clk, o = (S.dr * 2 | 0), rw; for (y = 24; y < H; y++) { u = (y - 25) / 36; l = q.top * MT.pow(MT.max(0, 1 - u), 1.35) + q.deep * u; rw = (((y * 2 + (t * 0.7 | 0)) & 63) << 8); i = y * W; for (x = 0; x < W; x++, i++) { a = N[rw + ((x + o) & 255)]; L[i] = l + (a > 0.6 ? 1.7 : a < 0.4 ? -1.7 : 0); } }
  for (n = 0; n < SHF.length; n++) { s = SHF[n]; for (y = S.byn[s[0]]; y < 60; y++) { u = (y - 26) / 34; c = s[0] + (y - 26) * q.sl; w = s[1] * 0.55 + u * 2.6; a = q.shf * (1 - 0.85 * u) * (0.72 + 0.28 * MT.sin(t * 0.55 + n * 1.9)); if (q.sh > 0.01) a *= 1 - 0.9 * q.sh * patchAt(s[0], 26, t); a += q.fla * 9 * (1 - 0.6 * u); for (x = MT.max(0, MT.ceil(c - w)); x <= c + w && x < W; x++) L[y * W + x] += a; } }
}
function waterPx(S, q) {
  var x, y, i, p, l, g, e, F = fb, R = S.ro, L = S.lf, A = q.wc, B = q.rc, GW = S.gw, GR = S.gr, m = q.dim, r1, g1, b1; for (x = 0; x < W; x++) for (y = S.byn[x]; y < H; y++) { i = y * W + x; if (S.sc[i] === 1) break; l = L[i] * m; l = l < 0 ? 0 : l > 31 ? 31 : l | 0; p = i * 3; r1 = R[l * 3]; g1 = R[l * 3 + 1]; b1 = R[l * 3 + 2]; g = GW[i] * q.wa * m; if (g > 0) { r1 += (A[0] - r1) * g; g1 += (A[1] - g1) * g; b1 += (A[2] - b1) * g; } e = GR[i] * q.ra * m; if (e > 0) { r1 += (B[0] - r1) * e; g1 += (B[1] - g1) * e; b1 += (B[2] - b1) * e; } F[p] = r1; F[p + 1] = g1; F[p + 2] = b1; }
}
/* mineral smoke: torn columns that rise, lean with the current and spread below the ice */
function smoke(S, n, x0, y0, wd, cur, t, c1, c2, c3, str) {
  var x, y, h, u, hw, cx, d, k, p, c, r, g, b, F = fb, a, top = S.byn[clamp(x0 + cur * 6 | 0, 0, 127)] + 1, L = MT.max(8, y0 - top), l, rr;
  for (y = y0; y > top; y--) { h = y0 - y; u = h / L; a = str * (1 - MT.pow(u, 2.2)) * 0.95; if (a < 0.04) break; hw = wd * 0.75 + 0.35 + h * 0.17; cx = x0 + cur * h * 0.55 + (0.15 + h * 0.055) * MT.sin(h * 0.3 - t * 1.3 + n * 1.7); l = hw + 0.35 * MT.sin(h * 0.75 - t * 2.6 + n) * MT.min(1, h * 0.2); rr = hw + 0.35 * MT.sin(h * 0.62 - t * 2.3 + n * 2 + 2) * MT.min(1, h * 0.2);
    r = c1[0] + (c3[0] - c1[0]) * u; g = c1[1] + (c3[1] - c1[1]) * u; b = c1[2] + (c3[2] - c1[2]) * u;
    for (x = MT.max(0, MT.floor(cx - l)); x <= cx + rr && x < W; x++) { if (y < S.byn[x]) continue; d = x + 0.5 - cx; d = d < 0 ? -d / l : d / rr; if (d > 1) continue; k = a * (d > 0.74 ? 0.55 : 1); c = d > 0.74 ? 0.3 : x + 0.5 < cx + hw * 0.12 ? 0 : 0.16; p = (y * W + x) * 3; F[p] += (r + (c2[0] - r) * c - F[p]) * k; F[p + 1] += (g + (c2[1] - g) * c - F[p + 1]) * k; F[p + 2] += (b + (c2[2] - b) * c - F[p + 2]) * k; } }
}
/* floor, chimneys and crystals from the map */
function sceneryPx(S, q) {
  var x, y, i, k, p, v, a, b, F = fb, t = S.clk, n, e, m = q.dim, r, g, bl, tt; for (y = 37; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; k = S.sc[i]; if (!k) continue; n = S.id[i]; if (n === 20 + FALLS && y < q.ft) continue; v = S.tn[i]; p = i * 3;
    if (k === 1) { a = q.k1; b = q.k2; } else if (k === 4) { a = q.x1; b = q.x2; e = MT.sin(y * 0.36 + t * 1.5 + n * 1.7); v += e > 0.3 ? (e - 0.3) * 0.7 : 0; } else { a = q.h1; b = q.h2; if (k === 3) { a = b = q.hot; } else { tt = S.nz[(((y * 6) & 63) << 8) + ((x * 9) & 255)]; if (tt > 0.66 && v > 0.2) { b = a; a = q.hot; v = 0.45 + 0.4 * MT.sin(t * 1.3 + y * 0.5 + n); } } }
    v = v < 0 ? 0 : v > 1 ? 1 : v; r = b[0] + (a[0] - b[0]) * v; g = b[1] + (a[1] - b[1]) * v; bl = b[2] + (a[2] - b[2]) * v;
    if (k === 1) { e = S.gw[i] * q.wa * 0.55; r += (q.wc[0] - r) * e; g += (q.wc[1] - g) * e; bl += (q.wc[2] - bl) * e; e = S.gr[i] * q.ra * 0.7; r += (q.rc[0] - r) * e; g += (q.rc[1] - g) * e; bl += (q.rc[2] - bl) * e; }
    if (q.snow > 0.02 && k !== 3) { tt = S.tp[i]; e = q.snow * (k === 1 ? 6 : 2.6) - tt - 1.6 * S.nz[(9 << 8) + ((x * 4) & 255)]; if (e > 0) { a = tt === 0 || e > 0.7 ? q.w1 : q.w2; r = a[0]; g = a[1]; bl = a[2]; } }
    if (m < 0.99) { r *= m; g *= m; bl *= m; } F[p] = r; F[p + 1] = g; F[p + 2] = bl; }
}
/* the block of ice in the ceiling: rows below its flat top */
function block(S, q, dy) { var x, y, o = S.byn[70] - S.by[70], h, l, R = S.ri, c = [0, 0, 0]; for (x = 0; x < BLK.length; x++) { h = BLK[x]; for (y = 0; y < h; y++) { l = clamp((x < 4 ? 18 : x < 7 ? 14 : 11) - y * 0.6 + (y === h - 1 ? 6 : 0) + q.add + MT.min(7, dy * 1.5), 0, 32) | 0; c[0] = R[l * 3]; c[1] = R[l * 3 + 1]; c[2] = R[l * 3 + 2]; px(67 + x, 28 + o + y + dy, c); if (y === h - 1) px(67 + x, 28 + o + y + dy, q.gl, 0.55); } if (dy > 0 && x < 10) px(67 + x, 28 + o + dy, q.gl, 0.5); } }
function winch(q, t, dark) {
  var i, a = t * 0.4; hl(37, 16, 14, q.m2); rect(38, 14, 12, 2, q.m1); hl(38, 13, 5, q.m0); hl(46, 13, 4, q.m0); disc(44, 12, 2, q.m2); px(44, 12, q.m0); px(44 + MT.round(1.5 * MT.cos(a)), 12 + MT.round(1.5 * MT.sin(a)), q.m1); vl(39, 9, 4, q.m2); px(37, 6, q.m0); px(37, 7, q.m0); px(38, 8, q.m0); px(39, 9, q.m0); px(40, 9, q.m0); px(39, 7, q.m1); px(49, 12, MT.sin(t * 2) > 0 ? '#ff7050' : q.m2);
}
function probe(S, q, X, Y, yc) {
  var y, x, i, u; for (y = 17; y < yc; y++) { px(44, y, q.lw, 0.55); px(45, y, q.gl, 0.3); }
  var x0 = 44; for (y = 14; y < Y - 3; y++) { u = y < yc ? 0 : (y - yc) / (Y - 3 - yc); x = MT.round(44 + (X - 44) * u * u); px(x, y, q.cab); while (x0 < x - 1) { x0++; px(x0, y, q.cab); } while (x0 > x + 1) { x0--; px(x0, y, q.cab); } x0 = x; }
  X = MT.round(X); Y = MT.round(Y); hl(X - 1, Y - 3, 3, q.m2); for (i = 0; i < 5; i++) { px(X - 2, Y - 2 + i, q.m0); px(X - 1, Y - 2 + i, i === 1 ? '#ff6c48' : q.m0); px(X, Y - 2 + i, i === 1 ? '#ff6c48' : q.m1); px(X + 1, Y - 2 + i, i === 1 ? '#d04838' : q.m1); px(X + 2, Y - 2 + i, q.m2); } hl(X - 1, Y + 3, 3, '#fff6c8'); hl(X - 1, Y + 4, 3, '#ffe890');
}
function cone(S, X, Y, th, a, c) {
  var x, y, dx, dy, r, u, v, k, p, F = fb, s = MT.sin(th), co = MT.cos(th), R = 27; for (y = MT.max(28, MT.floor(Y - 6)); y < H && y < Y + R; y++) for (x = MT.max(0, X - R | 0); x < W && x < X + R; x++) { dx = x - X; dy = y - Y; u = dx * s + dy * co; if (u < 0.5 || u > R) continue; if (y < S.byn[x]) continue; v = MT.abs(dx * co - dy * s); r = 1 + u * 0.3; if (v > r) continue; k = a * (1 - u / R) * (v < r * 0.55 ? 1 : 0.55); k = MT.ceil(k * 10) / 10; p = (y * W + x) * 3; F[p] += (c[0] - F[p]) * k; F[p + 1] += (c[1] - F[p + 1]) * k; F[p + 2] += (c[2] - F[p + 2]) * k; }
}
/* the Ribbon: one long band of mint light, thin fringe above, a run of lights along the body */
function ribbon(S, hx, dir, t, c) {
  var i, x, y, h, j, L = 40, u, g; for (i = L; i >= 0; i--) { x = MT.round(hx - i * dir); if (x < 0 || x > 127) continue; u = i / L; y = 45 + 4.5 * MT.sin(x * 0.045 + 1) + MT.sin(i * 0.26 - t * 2.1) * (0.5 + 3.4 * u); h = i < 2 ? 1 : i < 5 ? 2 : u < 0.55 ? 3 : u < 0.82 ? 2 : 1; y = MT.round(y - h / 2); for (j = 0; j < h; j++) px(x, y + j, j === 0 ? c.r1 : j === h - 1 && h > 1 ? c.r3 : c.r2, 0.95); g = MT.sin(i * 0.26 - t * 2.1 + 1.3); if (i > 4 && u < 0.86) { px(x, y - 1, c.r1, 0.5); if (g > -0.2) px(x, y - 2, c.r1, 0.32); } if (h > 1 && ((i + (t * 5 | 0)) % 7) < 2) px(x, y + 1, '#ffffff', 0.9); }
}
/* the Kite: a soft rounded glider seen half from the side, two wide wings that beat slowly, one long trailing tail */
function wing(X0, hy, dir, side, h1, h2, c0, c1, c2) { /* h1, h2: how far the middle and the tip of the wing stand off the body on the picture */
  var i, j, v, y, x, ch, a, py = 999, n = 30, k, d; for (i = 0; i <= n; i++) { v = i / n; y = MT.round(hy + side * (2 * v * (1 - v) * h1 + v * v * h2)); if (y === py) continue; d = py < 999 && MT.abs(y - py) > 1 ? 2 : 1; a = 5.4 + v + 8.6 * v * v * v; ch = MT.round(13.8 + 2.4 * v * v - 1.4 * v * (1 - v)) + 1; a = MT.round(a); ch -= a; if (ch < 2) ch = 2; for (j = 0; j < ch; j++) { x = X0 - dir * (a + j); k = v > 0.72 ? c2 : j > ch * 0.62 ? c2 : j < 1 && v < 0.5 ? c0 : c1; px(x, y, k); if (d > 1) px(x, y - side, k); } py = y; }
}
function kite(S, hx, hy, dir, t, c) {
  var x, y, h, X0 = MT.round(hx), ph = t * 1.7, b = MT.sin(ph), g = MT.sin(ph - 0.9), q; hy += 0.9 * MT.cos(ph);
  for (x = 0; x < 20; x++) { y = MT.round(hy + 0.5 + MT.sin(x * 0.34 - t * 1.9) * (0.2 + x * 0.1)); px(X0 - dir * (18 + x), y, x < 12 ? c.k2 : c.k3, 1 - x * 0.03); if (x < 6) px(X0 - dir * (18 + x), y + 1, c.k3); }
  wing(X0, hy - 1, dir, -1, 1.6 + 1.8 * b, 3 + 3.4 * g, c.k2, c.k3, c.k3);
  wing(X0, hy + 1, dir, 1, 5.6 - 2 * b, 8 - 3.6 * g, c.k0, c.k1, c.k2);
  for (x = 0; x < 20; x++) { h = x < 5 ? 2.1 * MT.sqrt(1 - (5.4 - x) * (5.4 - x) / 31) : 2.1 * (1 - (x - 5) / 17); for (y = MT.round(hy - h); y <= MT.round(hy + h); y++) px(X0 - dir * x, y, y < hy - 0.9 && x > 1 && x < 12 ? c.k0 : y > hy + 1 ? c.k2 : c.k1); }
}
/* the Great One: far bigger than the picture's middle, dark, with rows of lights that run along its ribs */
function great(S, hx, t, c, a) {
  var i, x, y, u, top, bot, p, k, F = fb, cy, L = 112, e, w, v, f = MT.sin(t * 0.95), fx, n;
  for (i = 0; i < L; i++) { x = MT.round(hx + i); if (x < 0 || x > 127) continue; u = i / L; cy = 45 + (0.6 + 5 * u) * MT.sin(u * 4.6 - t * 1.1); e = u < 0.3 ? MT.pow(MT.sin(u / 0.3 * PI / 2), 0.8) : u < 0.86 ? 1 - 0.9 * MT.pow((u - 0.3) / 0.56, 0.8) : 0.1; w = u > 0.86 ? 9 * MT.pow((u - 0.86) / 0.14, 0.9) * (0.5 + 0.45 * MT.abs(MT.cos(u * 4.6 - t * 1.1))) : 0; top = cy - 0.6 - 6.4 * e - w; bot = cy + 0.6 + 5 * e + w * 0.8;
    for (y = MT.max(S.byn[x], MT.round(top)); y <= bot && y < H; y++) { p = (y * W + x) * 3; v = (y - top) / (bot - top + 0.1); if (u > 0.91 && MT.abs(v - 0.5) < (u - 0.91) * 5.4) continue; k = y === MT.round(top) ? c.g1 : v < 0.4 ? c.g2 : v < 0.74 ? c.g3 : c.g4; F[p] += (k[0] - F[p]) * a; F[p + 1] += (k[1] - F[p + 1]) * a; F[p + 2] += (k[2] - F[p + 2]) * a; }
    k = MT.sin(t * 1.7 - u * 16); if (u > 0.07 && u < 0.85 && k > -0.45) { px(x, cy - 2.6 * e, c.g0, 0.35 + 0.6 * k); if (k > 0.2) px(x, cy + 2.4 * e + 1, c.g1, k); } }
  /* one broad wing on the near side, beating slowly, edged with light */
  for (i = 0; i < 30; i++) { v = i / 29; n = MT.round(3 + 19 * MT.pow(1 - v, 0.75)); fx = hx + 22 + 9 * v + 16 * v * v; cy = 45 + (0.6 + 1.4) * MT.sin(1.3 - t * 1.1) + 1 + MT.pow(v, 0.8) * (10 + 7 * f); for (x = 0; x < n; x++) { y = cy + x * 0.12; if (y < S.byn[clamp(fx + x | 0, 0, 127)]) continue; px(fx + x, y, x < 1 ? c.g0 : x < 2 ? c.g1 : x < n * 0.6 ? c.g2 : c.g3, x < 1 ? 0.45 + 0.3 * MT.sin(t * 2 - i * 0.3) : MT.min(1, a + 0.05)); px(fx + x, y + 1, x < 1 ? c.g1 : x < n * 0.6 ? c.g2 : c.g3, MT.min(1, a + 0.05)); } }
}
function motes(S, dt, n, cur, c1, c2, a) { var i, p, L = S.mo, k; for (i = 0; i < n; i++) { p = L[i]; p[0] += dt * (0.8 + p[2] + cur * (6 + 5 * p[2])); p[1] -= dt * (0.5 + p[2] * 0.7); if (p[0] > 128) p[0] -= 128; if (p[1] < 27) p[1] = 60; if (p[1] < S.byn[p[0] | 0] + 1 || p[1] > S.fy[p[0] | 0]) continue; k = a * (0.55 + 0.45 * MT.sin(S.clk * 0.8 + p[3])); px(p[0], p[1], i % 4 ? c1 : c2, k); if (i % 5 === 0) px(p[0] + 1, p[1], c1, k * 0.8); if (cur > 0.8) { px(p[0] - 1, p[1], c1, k * 0.6); px(p[0] - 2, p[1], c1, k * 0.35); } } }
function bubbles(S, dt, on, c1, c2) {
  var i, b, x, L = S.bb; for (i = 0; i < L.length; i++) { b = L[i]; if (!b.on) { if (on > 0.05 && hsh(i * 1.9 + MT.floor(S.clk * 5)) < 0.09 * on + 0.02) { b.on = 1; b.x = 56 + b.z * 8; b.y = 62; } else continue; } b.y -= (17 + 12 * b.z) * dt; x = b.x + (60 - b.x) * (62 - b.y) / 50 + MT.sin(b.y * 0.4 + i) * 1.2; if (b.y < S.byn[60] - 3) { b.on = 0; continue; } px(x, b.y, c1, 0.95); if (b.z > 0.35) { px(x + 1, b.y, c1, 0.75); px(x, b.y + 1, c2, 0.8); px(x + 1, b.y + 1, c2, 0.6); } }
}
/* the chimney at x101 breaks: pieces tumble, a cloud of glitter hangs and settles */
function collapse(S, dt, p, q) {
  var i, d, x, y, k, n, e; if (p < 0.1 && !S.dv) { S.dv = 1; var Q = rng(91); for (i = 0; i < 26; i++) { d = S.db[i]; d.x = i < 6 ? 100 + (i & 1) * 2 : 98 + Q() * 9; d.y = i < 6 ? 44 + i * 1.6 : 42 + Q() * 12; d.vx = (Q() - 0.4) * (i < 6 ? 6 : 12); d.vy = -6 * Q(); d.l = 0; } } if (p > 12) { S.dv = 0; return; }
  for (y = 40; y < 62; y++) for (x = 88; x < 120; x++) { e = 1 - MT.pow((x - 102 - p * 0.5) / (4 + p * 2.6), 2) - MT.pow((y - 55) / (8 - p * 0.25), 2); if (e < 0) continue; n = S.nz[(((y * 4 + (p * 6 | 0)) & 63) << 8) + ((x * 3) & 255)]; k = e + (n - 0.5) * 0.9 - 0.1; if (k > 0) px(x, y, y < 53 ? q.s1 : q.s2, (k > 0.45 ? 0.62 : k > 0.2 ? 0.42 : 0.22) * MT.min(1, p * 1.5) * (1 - p / 12)); }
  for (i = 0; i < 26; i++) { d = S.db[i]; if (d.y < 60) { d.vy += 9 * dt; if (d.vy > 9) d.vy = 9; d.x += d.vx * dt; d.y += d.vy * dt; d.vx *= 1 - dt * 0.6; } k = d.y >= 60 ? (d.l += dt, MT.max(0, 1 - d.l / 2)) : 1; if (i < 6) { hl(d.x, d.y, 3, q.h1, k); hl(d.x + (i & 1), d.y + 1, 2, q.h2, k); } else px(d.x, d.y, '#fff0b0', k * (0.55 + 0.45 * MT.sin(p * 4 + i))); }
}
/* what falls: in the sky the geysers' own ice; in the ocean brine (down), ice pellets (up), slush, pale flakes. k 0 rain 1 hail 2 sleet 3 snow */
function spawn(S, p, i, kind, any) { p.k = kind; p.b = 0; p.vy = 0; p.x = hsh(i * 3.3 + S.clk * 1.7) * 128; if (kind === 1 && !p.a) { var gap = S.sc0 === 11 ? 26 : 13; p.x *= 1 - gap / 128; if (p.x > 37) p.x += gap; } /* pellets rise clear of the swinging cable */ var x = p.x | 0; if (p.a) { p.y = any ? hsh(i * 7.7) * 14 : -1 - p.z * 3; p.g = S.sy[x]; } else if (kind === 1) { p.g = S.by[x]; p.y = any ? 30 + hsh(i * 7.7) * 28 : S.fy[x]; } else { p.g = S.fy[x]; p.y = any ? 28 + hsh(i * 7.7) * 30 : S.byn[x]; } }
function fallTick(S, dt, na, no, kind, cur, first) {
  var i, p, n, L = S.pt; S.live = 0; for (i = 0; i < 150; i++) { p = L[i]; n = p.a ? i < na : i - 40 < no; if (!p.on) { if (kind >= 0 && n && (first || hsh(i * 1.7 + MT.floor(S.clk * 5)) < 0.06)) { p.on = 1; spawn(S, p, i, kind, first); } else continue; } S.live = 1;
    if (p.a) { p.y += dt * (p.k === 3 ? 4 + 3 * p.z : p.k === 1 ? 26 : 17); p.x += dt * (p.k === 3 ? 1 + cur * 3 : 3 + cur * 5); }
    else if (p.k === 0) p.y += dt * (24 + 14 * p.z); else if (p.k === 2) { p.y += dt * (i % 3 ? 17 : 6 + 3 * p.z); } else if (p.k === 3) { p.y += dt * (4.5 + 3.5 * p.z); p.x += dt * (MT.sin(S.clk * 0.8 + i) * 2 + cur * 5); }
    else { if (p.b === 0) { p.y -= dt * (17 + 9 * p.z); if (p.y <= S.byn[clamp(p.x | 0, 0, 127)] + 1) { p.b = 1; p.vy = 9 + 7 * p.z; } } else { p.vy -= 24 * dt; p.y += p.vy * dt; p.x += (p.z - 0.5) * 9 * dt; if (p.y <= S.byn[clamp(p.x | 0, 0, 127)] + 1) { p.b++; p.vy = 6; } } }
    if (p.x > 129 || p.x < -2 || (p.k === 1 && !p.a ? p.b > 2 : p.y >= p.g)) { if (n && kind >= 0) spawn(S, p, i, kind, false); else p.on = 0; } }
}
function fallPx(S, q, w6) {
  var i, p, j, x, y, a, L; for (i = 0; i < 150; i++) { p = S.pt[i]; if (!p.on) continue; x = p.x; y = p.y; a = x < 62 && y < 17 ? 0.55 : 1; if (p.a) { if (p.k === 3) px(x, y, q.wh, a); else if (p.k === 1) { px(x, y, '#ffffff', a); px(x - 1, y - 1, q.wh, a * 0.9); px(x - 1, y - 2, q.wh, a * 0.6); } else { px(x, y, q.wh, a * 0.85); px(x, y - 1, q.wh, a * 0.5); } continue; }
    if (p.k === 0) { L = (p.z > 0.5 ? 5 : 3) + w6 * 2; for (j = 0; j < L; j++) if (y - j >= S.byn[x | 0]) px(x, y - j, q.br, 0.95 - j * 0.12); if (y > p.g - 1.5) hl((x | 0) - 1, p.g - 1, 3, q.br, 0.7); }
    else if (p.k === 1) { px(x, y, '#ffffff'); px(x + 1, y, '#ffffff'); px(x, y + 1, q.h2w); px(x + 1, y + 1, q.h2w); }
    else if (p.k === 2) { if (i % 3) { for (j = 0; j < 3; j++) px(x, y - j, q.br, 0.8 - j * 0.2); } else { px(x, y, q.wh); px(x + 1, y, q.wh); px(x + 2, y, q.h2w, 0.8); px(x + 1, y + 1, q.h2w, 0.8); } }
    else { px(x, y, q.wh); if (p.z > 0.4) { px(x + 1, y, q.wh, 0.9); px(x, y + 1, q.h2w, 0.9); px(x + 1, y + 1, q.h2w, 0.8); } } }
}
/* under the ceiling: pellets pack in, slush hangs in rags */
function pack(S, hail, slu, q) { var x, y, b, n, h; for (x = 0; x < W; x++) { if (x > 66 && x < 78 && hail < slu) continue; b = S.byn[x]; n = S.nz[(12 << 8) + ((x * 7) & 255)]; h = hail * (3.4 * n + 0.8) + slu * (4.6 * n * n + 0.6); for (y = 0; y < h - 0.4; y++) { n = ((x >> 1) + ((b + y) >> 1)) & 1; if (hail > slu) px(x, b + y, n ? '#ffffff' : q.h2w); else px(x, b + y, y > h - 1.6 ? q.sl2 : q.sl1); } } }
/* tubes of ice that cold brine freezes round itself, growing down from the keels */
function brinicles(S, len, t, q, run) { var i, b, y, x, L; for (i = 0; i < BRI.length; i++) { b = BRI[i]; L = MT.round(len * (0.45 + 0.75 * hsh(i * 4.4 + 2))); if (L < 1) continue; x = b[0]; b = S.byn[x]; for (y = 0; y < L; y++) { px(x, b + y, q.wh, 0.95); if (y < L * 0.7) px(x + 1, b + y, q.gl2, 0.95); if (y < L * 0.42) px(x - 1, b + y, q.wh, 0.9); if (y < L * 0.2) px(x + 2, b + y, q.gl2, 0.9); } if (run > 0.05) for (y = L; y < 12 + L && b + y < S.fy[x]; y++) if (((y * 3 - t * 28 + i * 20) % 12 + 12) % 12 < 8) px(x + (y > L + 7 ? MT.round(MT.sin(y * 0.6 - t * 2)) : 0), b + y, q.br, run * (0.85 - (y - L) * 0.05)); } }
/* downpour: brine pours from every crack and keel in torn falls and gathers in a pale lake on the floor */
var FALL = [[5, 3], [19, 2], [25, 4], [32, 3], [54, 3], [60, 5], [84, 3], [104, 4], [111, 4], [123, 4]];
function pour(S, v, t, lake, q) {
  var n, f, x, y, k, w, b, o = (t * 34) | 0, y1; for (n = 0; n < FALL.length; n++) { f = FALL[n]; b = S.byn[f[0]]; y1 = MT.min(lake, S.fy[f[0]]); for (y = b; y < y1; y++) { w = f[1] * (0.5 + 0.5 * (y - b) / 26); for (x = -MT.ceil(w); x <= w; x++) { k = S.st[((((y * 2 - o) & 63)) << 8) + (((x * 19 + n * 37) + 256) & 255)] + 0.35 - MT.abs(x) / (w + 0.8) * 0.55; if (k > 0.5 + (1 - v) * 0.6) px(f[0] + x, y, k > 0.72 ? q.br : q.br2, k > 0.72 ? 0.9 : 0.55); } } }
}
function lakePx(S, y0, t, q) { var x, y, h; if (y0 > 63.4) return; for (x = 0; x < W; x++) { h = MT.round(y0 + 0.8 * MT.sin(x * 0.16 + t * 1.6) + 0.5 * MT.sin(x * 0.37 - t * 2.1)); for (y = h; y < H; y++) px(x, y, y === h ? q.br : y < h + 2 ? q.lk1 : q.lk2, y === h ? 0.9 : 0.72); } }
/* haze: smoke that no longer rises lies in long torn layers */
function haze(S, c1, c2, a, y0, y1, o, side) { var x, y, p, n, k, F = fb, e; for (y = y0; y < y1; y++) { e = MT.min(1, (y - y0 + 1) / 7) * a; for (x = 0; x < W; x++) { if (y < S.byn[x] && y0 > 20) continue; n = S.wd[(((y * 3) & 63) << 8) + ((x + o) & 255)]; k = e * (n > 0.62 ? 1 : n > 0.48 ? 0.78 : n > 0.34 ? 0.5 : 0.28); if (side) { k *= clamp((side - x + (y - 40) * 1.1 + n * 26) / 20, 0, 1); } if (k < 0.02) continue; p = (y * W + x) * 3; var c = n > 0.55 ? c1 : c2; F[p] += (c[0] - F[p]) * k; F[p + 1] += (c[1] - F[p + 1]) * k; F[p + 2] += (c[2] - F[p + 2]) * k; } } }
/* ion wind: long streams of glowing dust that tear off the ridges */
function ion(S, t, v, c1, c2) { var i, x, y, j, L, u; for (i = 0; i < 15; i++) { u = (t * (0.3 + 0.12 * hsh(i * 2.2)) + hsh(i * 5.5)) % 1; x = u * 176 - 30; y = 3 + (i * 5) % 13 + MT.sin(u * 7 + i) * 1.2; L = 9 + hsh(i) * 12; for (j = 0; j < L; j++) if (x - j >= 0 && x - j < W && y < S.syn[(x - j) | 0]) px(x - j, y + MT.sin((x - j) * 0.12) * 0.8, i % 3 ? c1 : c2, v * (1 - j / L) * (x < 62 ? 0.4 : 0.8)); }
  for (i = 0; i < 9; i++) { u = (t * 0.55 + hsh(i * 8.8)) % 1; j = [5, 20, 35, 54, 65, 77, 104, 118, 122][i]; x = j + u * 15; px(x, S.syn[j] - 1 - u * 3 + MT.sin(u * 9), '#ffffff', v * (1 - u)); px(x - 1, S.syn[j] - 1 - u * 3, c1, v * (1 - u) * 0.7); } }
/* the current in the sea on such days: long pale threads */
function drift(S, t, v, c) { var i, j, x, y, u, L; for (i = 0; i < 16; i++) { u = (t * (0.13 + 0.07 * hsh(i * 3.2)) + hsh(i * 6.1)) % 1; L = 12 + 12 * hsh(i * 2.9); x = u * 170 - 16; for (j = 0; j < L; j++) { y = 32 + (i * 7) % 25 + 2.4 * MT.sin((x - j) * 0.07 + i); if (x - j < 0 || x - j > 127 || y < S.byn[(x - j) | 0] || y > S.fy[(x - j) | 0]) continue; px(x - j, y, c, v * 0.6 * MT.sin(j / L * PI)); } } }
function calm(S) { var A = S.u4 && S.u4.buffer === fb.buffer ? S.u4 : S.u4 = new Uint32Array(fb.buffer, fb.byteOffset, W * H * 3 >> 2), i, n = A.length; for (i = 0; i < n; i++) A[i] = A[i] & 0xfcfcfcfc | 0x02020202; }
function moonlet(x, y, r, c1, c2) { var i, j; x = MT.round(x); for (j = -r; j <= r; j++) for (i = -r; i <= r; i++) if (i * i + j * j <= r * r + 1) px(x + i, y + j, i + j * 0.5 < r * 0.35 ? c1 : c2); }
W3.add({
  id: 'icemoon', name: 'Ice Moon',
  how: 'The hidden ocean of a frozen moon in cross-section: jagged ice with geysers under a striped giant, a glowing ice shell with cracks and lenses of light, and below it a deep sea with smoking mineral chimneys, rose crystal towers, slow glowing swimmers and an unmanned probe on a cable. Weather acts on the surface and is answered below: eclipse, ion wind, falling brine, ice that rises, auroras that flash through the ice, tides that crack the shell.',
  ev: [],
  draw: function (c, o) {
    var k = wk(c, o), S = c.st.sp_icem, first = !S, dt = k.dt, t, i, q, a, b, x, y, p, r;
    if (!S) { S = c.st.sp_icem = {}; build(S); }
    var sc = o.page && IX[o.page] !== undefined ? IX[o.page] : k.wx === 'clear' ? (k.wind > (S.sc0 === 2 ? 16 : 20) ? 2 : 0) : k.wx === 'cloudy' ? 3 : k.wx === 'rain' ? 5 : k.wx === 'snow' ? 9 : 11;
    if (first) init(S, sc, k); if (S.sc0 !== sc) { S.sc0 = sc; S.since = 0; } S.since += dt; S.clk += dt; t = S.clk; S.el += clamp(k.el - S.el, -0.06 * dt, 0.06 * dt); k.el = S.el;
    weigh(S, sc, dt); var w = S.w, v = S.v, D = num3(k, 1, 0, 0), U = num3(k, 0, 1, 0), N = num3(k, 0, 0, 1), late = S.since > 5 || first, sto = w[11], fog = w[4];
    S.dw[0] = D; S.dw[1] = U; S.dw[2] = N; for (i = 0; i < 14; i++) tone(S, i, i > 11 ? S.wg : w, S.pc[i]); var P = S.pc; WFLOOR = 0.43 * D + 0.33 * U + 0.2 * N;
    function eas(key, to, up, dn) { S[key] = first ? to : S[key] + clamp(to - S[key], -dt / dn, dt / up); return S[key]; }
    var snow = eas('snow', sc === 9 && late ? 1 : 0, 13, 11), hail = eas('hail', sc === 7 && late ? 1 : 0, 12, 10), slu = eas('slu', sc === 8 && late ? 1 : 0, 11, 10), lake = eas('lake', sc === 6 && late ? 1 : 0, 12, 11), bri = eas('bri', late ? sc === 8 ? 1 : sc === 5 ? 0.45 : 0 : 0, 12, 10);
    S.cur = first ? CUR[sc] : S.cur + (val(CUR, w) - S.cur) * MT.min(1, dt * 0.5); var cur = S.cur * (0.8 + 0.25 * MT.sin(t * 0.5) + 0.15 * MT.sin(t * 1.1)); S.dr += dt * (0.7 + cur * 7);
    /* the tide: four plates of the shell grind up and down */
    for (x = 0; x < W; x++) { i = S.pl[x]; y = sto > 0.1 ? MT.round(sto * 1.5 * MT.sin(t * 0.62 + i * 2.1)) : 0; S.syn[x] = S.sy[x] + y; S.byn[x] = S.by[x] + y; }
    /* events */
    S.gt += dt; if (S.gt > val(GP, w)) S.gt = 0; var er = smooth01(S.gt, 1, 2.6) * (1 - smooth01(S.gt, 5.5, 8.5)), bu = smooth01(S.gt, 0, 0.8) * (1 - smooth01(S.gt, 4, 6)); er = MT.max(er, val(GB, w) * (0.8 + 0.2 * MT.sin(t * 0.8)));
    S.kt += dt; if (S.kt > (sto > 0.5 ? 13 : 41)) S.kt = 0; var bd = S.kt < 11 ? 5 * MT.exp(-0.28 * S.kt) * (1 - MT.cos(1.35 * S.kt)) : 0; bd = MT.round(bd);
    S.ct += dt; if (S.ct > 66) S.ct = 0; var ft = S.ct < 0.3 ? 44 + S.ct * 30 : S.ct < 14 ? 53 : S.ct < 48 ? 53 - 9 * (S.ct - 14) / 34 : 44; ft = MT.round(ft);
    S.wt += dt; if (S.wt > (sc === 4 ? 44 : 58)) S.wt = 0; var gx = 134 - S.wt * 15, gd = S.wt < 17.5 ? smooth01(S.wt, 0.5, 4) * (1 - smooth01(S.wt, 12, 17)) : 0;
    S.ft += dt; if (S.ft > 6.4) { S.ft = 0; S.fn = (S.fn + 1) % 4; } var fl = (smooth01(S.ft, 0, 0.3) * (1 - smooth01(S.ft, 0.5, 2.6)) + 0.5 * smooth01(S.ft, 2.4, 2.9) * (1 - smooth01(S.ft, 3, 4.4))), fla = fl * w[10];
    /* colours */
    var gl = P[8], lw = mix(gl, '#ffffff', 0.55), dark = MT.min(1, U + N); q = S.ri; ramp(q, P[7], P[6], P[5], [255, 255, 255]); ramp(S.ro, P[11], P[10], P[9], mix(P[9], gl, 0.75));
    /* sky */
    skyPx(P[0], P[1]); a = 1 - fog; if (a > 0.05) for (i = 0; i < S.star.length; i++) { q = S.star[i]; px(q.x, q.y, q.c > 0.7 ? '#ffe0b0' : '#e8f4ff', a * q.b * (0.45 + 0.4 * N + 0.12 * U) * (q.x < 62 ? 0.6 : 1) * (0.85 + 0.15 * MT.sin(t * 0.7 + q.p))); }
    var sunv = U * (1 - w[3]) * (1 - 0.5 * fog); if (sunv > 0.03) { glow(57, 13, 15, mix(P[1], '#ffe0a0', 0.7), sunv * 0.8); if (fog < 0.5) aaDisc(57, 12, 1.4, '#fff4d0', sunv); }
    if (w[3] > 0.03) { a = mix(P[1], '#ffe8c0', 0.55); for (y = 0; y < 17; y++) for (x = 52; x < 123; x++) { b = MT.sqrt((x - 87) * (x - 87) + (y - 26) * (y - 26)); if (b > 26 && b < 34) px(x, y, a, w[3] * MT.ceil((34 - b) / 2) * 0.17); } } S.pd += dt * 0.7; q = [P[2], mix(P[2], P[3], 0.55), P[3], mix(P[3], P[4], 0.6), mix(P[4], P[0], 0.45 + 0.2 * N), mix(P[4], P[0], 0.4)]; giantPx(S, q, [-0.62 * D - 0.9 * U - 0.8 * N, -0.45 * D + 0.1 * U - 0.15 * N, 0.7 * D + 0.1 * U - 0.42 * N], S.pd | 0, w[3], fl, w[10]);
    S.mx += dt * (0.9 + 1.6 * w[1]); if (S.mx > 132) S.mx = -5; S.my += dt * (0.5 + 1.1 * w[1]); if (S.my > 132) S.my = -4; if (fog < 0.98) { rect(MT.round(S.my), 10, 2, 2, P[6]); px(MT.round(S.my) + 1, 11, P[7]); moonlet(S.mx, 5, 2, P[5], P[7]); }
    if (w[10] > 0.02) aurora(S, t, w[10] * 0.95, fl, mix('#78ffd8', '#d0a8ff', 0.3 + 0.35 * MT.sin(t * 0.2)));
    q = mix(P[7], P[1], 0.4); for (x = 62; x < W; x++) vl(x, S.fr[x], 5, q);
    if (fog > 0.02) for (y = 4; y < 18; y++) hl(0, y, W, P[1], fog * MT.min(0.85, (y - 3) * 0.075) * 0.8);
    /* geysers */
    a = 0.12 + S.cur * 0.55; p = mix(P[5], '#ffffff', 0.5); r = mix(P[6], P[5], 0.45); if (sunv > 0.1) { p = mix(p, '#fff0b8', sunv * 0.6); r = mix(r, '#ffb468', sunv * 0.5); }
    plume(S, 111, 16, 3 + 12 * val([0.3, 0.35, 0.6, 0.2, 0.2, 0.6, 0.95, 0.7, 0.4, 0.8, 0.3, 1], w) * (0.85 + 0.15 * MT.sin(t * 0.9 + 2)), 5, a, t + 3, p, r, 0.9 - 0.3 * fog, 2); plume(S, 25, 15, 2 + 8 * val([0.2, 0.3, 0.5, 0.1, 0.1, 0.5, 0.9, 0.5, 0.3, 0.7, 0.2, 0.9], w) * (0.85 + 0.15 * MT.sin(t * 0.7)), 3.5, a, t + 7, p, r, 0.8 - 0.3 * fog, 5); plume(S, 60, 16, 17 * er, 9, a, t, p, r, 1 - 0.3 * fog, 0);
    /* the shell */
    q = S.q || (S.q = {}); q.gl = gl; q.lw = lw; q.sh = smooth01(v[1], 0.05, 0.9); q.add = -1.5 * w[3] + 1.5 * w[9] - 5.5 * w[10]; q.under = 0.5 + 1.6 * N + 0.5 * w[7]; q.snow = snow * 3.4 + hail * 1.6; q.fla = fla; shellPx(S, q); lenses(S, q, t); S.op = S.op || [0, 0, 0]; S.op[0] = 0.55 * lake + 0.7 * sto + 0.3 * fla; S.op[1] = MT.min(1, er * 0.9 + 0.4 * sto); S.op[2] = 0.55 * lake + 0.8 * sto + 0.2 * fla; cracks(S, q, t, S.op);
    if (w[10] > 0.03 && fl > 0.03) { trees(S, S.fn, MT.min(1, fla * 1.5), S.ft, '#ffffff', gl); trees(S, (S.fn + 2) % 4, MT.min(1, fla * 0.8), S.ft - 2.4, lw, gl); }
    /* the water */
    q.top = 25 - 2 * w[3]; q.deep = 2 + 1.5 * w[9]; q.sl = 0.22 * D + 0.75 * U + 0.05 * N; q.shf = val(SHV, w) * (6.5 * D + 9 * U + 4 * N); q.dim = 1 - 0.3 * gd - 0.1 * sto; q.wc = mix('#ffb868', '#ffdc98', D); q.wa = (0.42 * D + 0.78 * U + 0.95 * N) * (0.9 + 0.1 * MT.sin(t * 1.3)) * (1 - 0.35 * fog); q.rc = mix('#f478d0', P[10], 0.25 * D); q.ra = (0.4 * D + 0.55 * U + 0.8 * N) * (0.9 + 0.1 * MT.sin(t * 0.9)) + 0.3 * fla; lightF(S, q); waterPx(S, q);
    if (w[2] > 0.03 || sto > 0.05) drift(S, t, MT.max(w[2], sto * 0.8), mix(P[9], '#ffffff', 0.45));
    /* smoke */
    var pw = mix(P[9], '#ffffff', 0.5), g1 = mix('#ffd88c', P[9], 0.1), g2 = mix('#e8a878', P[10], 0.25), g3 = mix(pw, '#fff0cc', 0.5), d1 = mix(mix(P[13], P[12], 0.75), '#b0a0dc', 0.3), d2 = mix(P[13], P[10], 0.3), d3 = mix(pw, '#d8ccf4', 0.45);
    for (i = 0; i < CH.length; i++) { b = CH[i]; a = i === FALLS ? ft : b[2]; if (b[5]) smoke(S, i, b[0] + b[4] + 0.5, a - 1, b[3] * 0.75, cur, t, g1, g2, g3, 0.95 - 0.25 * gd); else smoke(S, i, b[0] + b[4] + 0.5, a - 1, b[3] * 0.8, cur, t, d1, d2, d3, 0.92); }
    if (gd > 0 && fog > 0.5) { }
    q.ft = ft; q.snow = snow; q.k1 = P[12]; q.k2 = P[13]; q.h1 = mix(P[12], '#ffb4a4', 0.5 - 0.15 * N); q.h2 = mix(P[13], '#582860', 0.3); q.hot = mix('#ff9838', '#ffd070', 0.5 + 0.5 * MT.sin(t * 1.1)); q.x1 = mix('#ffd4f4', P[9], 0.12); q.x2 = mix(mix('#a848c4', '#e060c0', 0.3), P[11], 0.28); if (fla > 0.02) { q.x1 = mix(q.x1, '#ffffff', fla * 0.6); q.x2 = mix(q.x2, '#ff90f0', fla * 0.6); } q.w1 = mix(P[5], '#ffffff', 0.4 * D); q.w2 = P[6];
    sceneryPx(S, q); if (S.dv || S.ct < 0.2) { q.s1 = g3; q.s2 = mix(g3, P[12], 0.35); collapse(S, dt, S.ct, q); }
    /* swimmers: a new pass begins only in scenes that have them */
    var z = S.z || (S.z = {}); z.r1 = mix('#d8ffe8', P[9], 0.1); z.r2 = mix('#5cf0b8', P[9], 0.18); z.r3 = mix('#28a898', P[10], 0.25); z.k0 = mix('#ffe0d0', P[9], 0.14); z.k1 = mix('#fcb4ac', P[9], 0.16); z.k2 = mix('#dc8cb0', P[9], 0.18); z.k3 = mix('#a870b0', P[10], 0.22);
    if (S.rw <= 0) { S.rb += dt * 8.5 * S.rv; if (S.rb > 172 || S.rb < -44) { S.rw = 1.5; S.rv = -S.rv; } } else if (SWM[sc]) S.rw -= dt; if (S.kw <= 0) { S.kb += dt * 6.5 * S.kv; if (S.kb > 156 || S.kb < -28) { S.kw = 3; S.kv = -S.kv; } } else if (SWM[sc]) S.kw -= dt;
    var ky = 40 + 5 * MT.sin(S.kb * 0.04 + 0.6) + 7.5 * MT.exp(-(S.kb - 60 - 6 * S.kv) * (S.kb - 60 - 6 * S.kv) / 1000) + 1.2 * MT.sin(t * 1.5);
    if (fog > 0.02) { if (S.wt < 17.5) { z.g0 = lw; z.g1 = mix(P[11], gl, 0.25); z.g2 = mix(P[11], P[13], 0.35); z.g3 = mix(P[11], P[13], 0.6); z.g4 = mix(P[11], P[13], 0.8); } }
    kite(S, S.kb, ky, S.kv, t, z);
    if (fog > 0.02) haze(S, mix(P[9], '#ffffff', 0.25 * D), P[10], fog * 0.8, 32, 64, S.dr * 2 | 0, 0);
    if (sto > 0.05) haze(S, mix(P[13], P[12], 0.35), P[13], sto * 0.85, 27, 64, (S.dr | 0) & 255, 34);
    if (first || S.wt < 17.5 || !z.g0) { z.g0 = lw; z.g1 = mix(P[11], gl, 0.45); z.g2 = mix(P[11], P[13], 0.45); z.g3 = mix(mix(P[11], P[13], 0.7), '#101030', 0.25); z.g4 = mix(mix(P[11], P[13], 0.8), '#080820', 0.4); }
    motes(S, dt, 54, cur, mix(P[9], '#ffffff', 0.6), mix(z.k0, P[9], 0.2), 0.75 + 0.25 * N); ribbon(S, S.rb, S.rv, t, z);
    /* ice, brine */
    q.wh = mix(P[5], '#ffffff', 0.6 * D + 0.3); q.h2w = mix(P[5], P[6], 0.55); q.br = mix(P[9], '#ffffff', 0.62); q.br2 = mix(P[9], '#ffffff', 0.2); q.gl2 = mix(P[6], gl, 0.4); q.sl1 = mix(P[5], P[6], 0.3); q.sl2 = mix(P[6], P[7], 0.35); q.lk1 = mix(P[9], '#ffffff', 0.28); q.lk2 = P[9];
    block(S, q, bd); if (hail > 0.03 || slu > 0.03) pack(S, hail, slu, q); if (bri > 0.03) brinicles(S, bri * 13, t, q, MT.min(1, bri * 2)); if (w[6] > 0.05) pour(S, w[6], t, 63 - 8 * lake, q);
    bubbles(S, dt, MT.max(bu, 0.7 * sto), '#ffffff', mix(gl, P[9], 0.4));
    /* the probe */
    q.m0 = mix('#fff4dc', P[5], 0.25 + 0.3 * N); q.m1 = mix('#ffc048', P[6], 0.12 + 0.2 * N); q.m2 = mix('#584878', P[7], 0.2); q.cab = mix('#fff0c8', P[9], 0.2); a = (0.35 + 9 * w[2] + 11 * sto) ; var bx = 44 + (w[2] + sto) * 5.5 + a * 0.62 * MT.sin(t * (1.05 + 0.1 * sto)) + 0.8 * MT.sin(t * 0.33), by = 36.5 + 2 * MT.sin(t * 0.16) - (w[2] + sto) * 1.5, th = 0.95 * MT.sin(t * 0.42 + 0.7) - 0.02 * (bx - 44);
    cone(S, bx, by + 4, th, (0.42 * D + 0.6 * U + 0.72 * N) + 0.14 * fog, C('#fff4b4')); probe(S, q, bx, by, S.byn[44]); winch(q, t, dark);
    /* weather in motion */
    b = sc === 5 || sc === 6 ? 0 : sc === 7 ? 1 : sc === 8 ? 2 : sc === 9 ? 3 : sc === 11 ? 1 : -1; if (S.since < 3) b = -1; a = first ? 1 : smooth01(v[sc], 0.15, 1); if (b >= 0 || S.live) { fallTick(S, dt, NA[sc] * a, NO[sc] * a, b, S.cur * 0.4, first); fallPx(S, q, w[6]); }
    if (lake > 0.01) lakePx(S, 64 - 9 * lake, t, q); if (w[2] > 0.03 || sto > 0.05) ion(S, t, MT.max(w[2], sto * 0.55), mix('#ffd0f0', P[2], 0.4), '#a0ffe0');
    if (S.wt < 17.5) great(S, gx, t, z, 0.93 - 0.35 * fog);
    calm(S);
  }
});
