/* Comet Pass: a great comet stands over a still lake on a wild world. Nobody is here. Its tails point away from the sun: at dusk the sun sits on the
   horizon exactly on the line of the gas tail, by day it is out of the picture on the left, at night it is under the horizon.
   Fixed: dark crystal crag on the left, low far range, a skerry, the ice cliff on the right that calves, the slope of comet lilies in front.
   The weather is the comet's own: every scene changes its head, both tails and so its mirror image (tables CS..DT). Wind comes from the left, the way the tails stream. */
var HZ = 37, HX = 44, HY = 25, MB = 44; /* horizon; head of the comet; waterline of the near cliffs */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
/* sky top, middle, low | veil light, dark | slope | water ; day / dusk / night */
var PAL = [
  ['2860cc 6c98ee ffd4c0 ffffff c8c8f0 58b49c 4c74d0', '1c2c70 8c5ca4 ffb468 ffc890 6c4c84 4c6c84 343c84', '080c3c 1c2c80 3c6cbc 8098d0 283470 24608c 101c60'],
  ['1c94c8 80d4e4 fff4dc fff8f0 a4bce4 68bc84 2c94c0', '3c2470 c45494 ffa884 ffb898 74407c 58607c 5c3880', '16124c 3c3490 7874c4 a0a4e4 3c3884 3c6490 201c64'],
  ['2ca08c 9cdca4 fff0a0 ffffe8 b8dcb8 80c460 2ca094', '642050 d45448 ffc454 ffc080 843850 80604c 7c3050', '043444 107078 5cc0a4 90d8c8 1c5c68 24806c 084854'],
  ['a098c0 c4b8d0 ecdcd4 e4dadc a89cbc 80a09c 8c88b4', '544c74 947c98 e0a48c c49ca0 60547c 5c6880 5c5480', '2c2e58 4c4c7c 78749c 7c7ca8 34365c 3c6078 303460'],
  ['a4ccdc c0e0e4 ecf4ec ecf6f2 b4d4dc 84c0ac 98c4d0', '8c7094 c89ca0 fcd09c f4c8a8 a07c98 7c7c88 98789c', '2c546c 4c8294 84b8bc 90c0c4 38647c 3c8088 34647c'],
  ['4c78ac 6c96be a8c8d4 a0bcd4 5c7ca8 4c9c94 4c7cac', '342c6c 60549c b07ca8 8c78b4 40387c 3c5c80 383478', '10224c 2a4a80 507cac 5c84b4 1c3260 1c5c78 142a5c'],
  ['2c7478 4c948c 94c4a8 8cbcb0 3c7c80 3c946c 308080', '1c4c54 407c7c b4b888 7ca49c 285c64 34685c 205458', '053438 145c56 448c78 4c9484 0c4444 14604c 083c40'],
  ['1464dc 5cb0fc e4f8ff ffffff a0c8f0 58b8b4 2470d8', '143c84 5098c4 ffe8a0 ffe8b8 5884b4 4c80a0 24508c', '041e68 1c5cb4 74c0f0 b0dcf8 2c64b0 2478ac 0c3484'],
  ['74708e 908ca4 b8b4be bcb8c4 7c7894 78908c 7c7c98', '403c50 6c6478 a89090 948894 4c475c 545c68 484458', '2a2834 4c4a58 7c7888 74727f 34323e 40565c 32313e'],
  ['7c9ce4 a8c0f4 f0e4f4 dce8fc 98b0ec dce8fc a4c0f0', '7868b0 c094c8 ffccc0 f0c8d4 8c78b8 c4b4dc 8874b8', '34468c 6078bc a4b8e8 a4b8e8 40549c 90a8e0 3c5098'],
  ['5c3cc0 a060dc ffb0dc e0b0f0 6848b8 4c90b4 5444bc', '2a1060 90308c ff8478 d06c98 4c2070 444c84 401c70', '180a44 481c84 9850c0 9060c0 2c1258 2c5490 220e58'],
  ['5a4c84 886ca4 e4a09c a484a8 50447c 588890 5c5490', '2c143c 842c4c ff8844 a84c5c 401c44 4c4458 4c2044', '0e0e22 2c2446 70487c 584870 18162c 204450 181830']
].map(function (r) { return r.map(function (s) { return s.split(' ').map(function (h) { return C('#' + h).slice(); }); }); });
/* per scene: comet strength, veil in front, dark mass behind, how far the veil parts round the comet */
var CS = [1, 1, 1, 1, 0.95, 1, 1, 1, 1, 1, 1, 1], OV = [0, 0, 0, 0.74, 0.3, 0.7, 0.95, 0.06, 0.9, 0.5, 0, 0], BK = [0, 0, 0.12, 0.1, 0, 0.2, 0.3, 0.05, 0.3, 0, 0, 1], PT = [0, 0, 0, 0.7, 0.3, 0.78, 0.8, 0.5, 0.8, 0.75, 0, 0];
/* THE COMET ITSELF. dust tail: strength, width, droop, contrast of its clumps, graininess; gas tail: strength, waves, spread of its rays, knots; head: size, hoods, ice halo; rain that hangs from the tail */
var DA = [1.08, 1.1, 0.8, 1.05, 0.34, 1.05, 1.05, 1.05, 1.1, 1.05, 0.5, 0.95], DW = [1, 1.05, 0.72, 1.5, 1.2, 0.95, 0.8, 0.8, 0.85, 1.5, 0.75, 0.85], DC = [1, 1.05, 0.45, 0.95, 1, 1.1, 1.2, 0.85, 1.15, 0.9, 1, 0.55], DK = [1, 2.5, 1.7, 0.45, 0.3, 1, 1.2, 3.2, 3, 0.7, 1, 2.6], GN = [0, 0, 0.1, 0, 0, 0.1, 0.1, 0.95, 0.6, 0.2, 0, 0.3];
var GA = [1, 0.85, 1.25, 0.05, 0.12, 0.45, 0.3, 1.4, 0.25, 0.1, 1.5, 1.35], GM = [0.5, 0.5, 2.1, 0.4, 0.2, 0.4, 0.3, 0.12, 0.8, 0.2, 0.7, 2.5], RS = [1, 1, 1.1, 1, 1, 1, 1, 0.45, 1, 1, 2.7, 1.5], KN = [0.6, 0.6, 0.9, 0.3, 0.2, 0.5, 0.4, 0.5, 1.2, 0.3, 0.9, 1.5];
var CR = [1, 1.1, 0.9, 1.3, 1.45, 0.95, 0.85, 0.78, 0.85, 1.5, 1.1, 0.8], HO = [1, 2.2, 1, 0.4, 0.2, 0.6, 0.4, 0.5, 1.6, 0.4, 2.2, 1.5], HL = [0, 0, 0, 0.25, 1, 0.1, 0, 0, 0, 0.45, 0, 0], VG = [0, 0, 0, 0, 0, 0.75, 1.25, 0, 0.4, 0, 0, 0];
var DT = [['#fff0b0', 0], ['#ffe08c', 0.25], ['#fff27c', 0.35], ['#f4dcc0', 0.4], ['#ffffff', 0.35], ['#c4e8ff', 0.7], ['#c0fce4', 0.8], ['#d8f4ff', 0.6], ['#dcd8ec', 0.7], ['#f8fbff', 0.8], ['#ff98dc', 0.7], ['#ff8058', 0.55]], GT = [['#ffffff', 0], ['#ffffff', 0], ['#7cfff0', 0.5], ['#ffffff', 0], ['#ffffff', 0.4], ['#a0c8ff', 0.4], ['#80ffe0', 0.4], ['#40c0ff', 0.45], ['#c8c8e8', 0.5], ['#ffffff', 0.4], ['#90ffc4', 0.7], ['#c890ff', 0.7]];
var RO = [0.3, 0.5, 1.3, 0.35, 0.16, 0.55, 1.1, 0.6, 0.5, 0.2, 0.25, 2.3], OP = [1, 1, 0.8, 0.55, 1, 0.45, 0.1, 0.1, 0.05, 0, 1, 0.1], WI = [0.12, 0.25, 1, 0.12, 0.05, 0.15, 0.25, 0.2, 0.2, 0.08, 0.05, 1.5], STA = [1, 0.8, 0.8, 0, 0.1, 0, 0, 1, 0, 0.2, 0.9, 0.15];
var NP = [0, 0, 16, 0, 0, 50, 130, 60, 78, 110, 0, 64], PK = [0, 0, 7, 0, 0, 0, 6, 1, 2, 4, 0, 5], NPT = 130;
/* larger events: 0 the gas tail snaps, 1 a piece breaks off, 2 shooting stars, 3 the ice calves, 4 a small moon passes, 5 the veil opens */
var EVS = [[3, 1, 2, 4, 0], [1, 3, 4, 2], [0, 1, 0, 3], [5, 3], [5, 3], [3, 5], [3], [1, 3, 2], [3, 5], [2, 3, 1], [0, 3, 1], [0, 3]], EDUR = [9, 22, 9, 12, 24, 11];
/* lilies: x, foot y, height, size 0-2, colour, own openness offset */
var LIL = [[69, 63, 6, 0, 0, 0.1], [77, 62, 8, 1, 2, 0], [85, 61, 7, 0, 1, 0.2], [92, 59, 9, 1, 0, 0.12], [106, 56, 8, 0, 2, 0], [115, 54, 9, 1, 1, 0.16], [124, 53, 8, 0, 0, 0.06], [99, 63, 11, 2, 1, 0.04], [112, 64, 12, 2, 0, 0.1], [123, 64, 10, 1, 2, 0.2], [88, 66, 7, 0, 2, 0.1]];
var LC = [['#ffe9a0', '#ffb43c', '#e06c3c'], ['#ffd0e8', '#f46ca8', '#a83c90'], ['#d4fff4', '#48d4d8', '#1c80b4']].map(function (r) { return r.map(function (h) { return C(h).slice(); }); });
var LSP = [
  [['..a..', '..b..', '.abd.', '.bbd.', '..d..'], ['.a.a.', '.bcb.', '.bbd.', '..d..'], ['a...a', 'ab.bd', '.bcd.', '..d..']],
  [['...a...', '...b...', '..abd..', '..abd..', '..bbd..', '...d...'], ['..a.a..', '..acb..', '.abcbd.', '..bbd..', '...d...'], ['a.....a', 'ab.c.bd', '.abcbd.', '..bbd..', '...d...']],
  [['....a....', '....b....', '...abd...', '..aabdd..', '..abbbd..', '...bdd...', '....d....'], ['..a...a..', '..ab.bd..', '..abcbd..', '..abcbd..', '...bdd...', '....d....'], ['a.......a', 'ab..c..bd', '.abbcbbd.', '..abcbd..', '...bdd...', '....d....']]];
function rgb3() { return [1e-7, 1e-7, 1e-7]; }
function s01(x, a, b) { x = (x - a) / (b - a); x = x < 0 ? 0 : x > 1 ? 1 : x; return x * x * (3 - 2 * x); }
function val(T, w) { var i, s = 1e-9; for (i = 0; i < 12; i++) s += T[i] * w[i]; return s; }
function tint(T, w, c) { var i, a, r = c[0], g = c[1], b = c[2], q; for (i = 0; i < 12; i++) if (w[i] > 0.001 && T[i][1]) { a = T[i][1] * w[i]; q = C(T[i][0]); r += (q[0] - c[0]) * a; g += (q[1] - c[1]) * a; b += (q[2] - c[2]) * a; } return [r, g, b]; }
function tone(S, i, o) { var a, b, p, r = 0, g = 0, l = 0, w = S.w, dw = S.dw; for (a = 0; a < 12; a++) if (w[a] > 0) for (b = 0; b < 3; b++) if (dw[b] > 0) { p = PAL[a][b][i]; var q = w[a] * dw[b]; r += p[0] * q; g += p[1] * q; l += p[2] * q; } o[0] = r; o[1] = g; o[2] = l; }
function build(S) {
  var x, y, i, q, u, f;
  S.nz = tile(47, 9, 8); S.n2 = tile(83, 14, 9); S.oc = tile(29, 2, 7); S.od = tile(71, 3, 6); S.du = tile(61, 7, 6); S.star = mkStars(70, 36, 37); S.g1 = new Float32Array(256); for (i = 0; i < 256; i++) S.g1[i] = S.n2[(20 << 8) + i];
  /* solid land: 0 nothing, else index into the colour list */
  S.ld = new Uint8Array(W * H); S.mb = new Int16Array(W); for (x = 0; x < W; x++) S.mb[x] = HZ;
  /* far range */
  [[16, 34], [23, 35.5], [30, 33], [36, 35], [47, 35.6], [56, 34], [62, 32.4], [68, 34.6], [78, 35.4], [88, 32.6], [95, 34], [104, 33], [112, 35]].forEach(function (q, n, A) { var p = A[n + 1]; if (p) for (x = q[0]; x < p[0]; x++) { u = q[1] + (p[1] - q[1]) * (x - q[0]) / (p[0] - q[0]); for (y = MT.round(u); y <= HZ; y++) S.ld[y * W + x] = y < u + 1 ? 2 : 1; } });
  /* skerry of dark crystal in the lake: apex x, apex y, x from, x to */
  function prism(ax, ay, x0, x1, base, slL, slR) { for (var x = x0; x <= x1; x++) { var t = MT.round(ay + (x < ax ? (ax - x) * slL : (x - ax) * slR)); for (var y = t; y <= base; y++) S.ld[y * W + x] = y === t && x >= ax ? 5 : x < ax ? 3 : 4; S.mb[x] = base; } }
  prism(88, 39, 85, 92, 41, 0.8, 0.5); prism(82, 36, 78, 86, 41, 1.3, 1.1); prism(76, 38, 71, 79, 41, 0.6, 1);
  /* the crag */
  prism(16, 36, 13, 21, MB, 1.4, 1.5); prism(3, 20, 0, 8, MB, 1.5, 1.6); prism(11, 28, 8, 15, MB, 1.6, 1.8);
  /* ice cliff: 6 shade, 7 middle, 8 lit, 9 cap, 10 crack */
  var F = [[100, 105], [106, 109], [110, 116], [117, 121], [122, 128]], TP = [20, 17, 19, 15, 13]; S.ie = new Int16Array(H);
  for (y = 0; y < H; y++) S.ie[y] = 101 + [0, 0, 1, 0, 0, -1, -1, 0, 0, 1, 1, 0][(y >> 1) % 12] + (y < 23 ? 1 : 0) + (y > 41 ? 1 : 0);
  for (f = 0; f < 5; f++) for (x = F[f][0]; x <= F[f][1] && x < W; x++) { var tp = TP[f] + (x - F[f][0] > 3 ? 1 : 0); S.mb[x] = MB; for (y = tp; y <= MB; y++) { if (x < S.ie[y]) continue; u = x - F[f][0] + (y > 30 ? 1 : 0) + (y > 37 ? -1 : 0); q = u < 2 ? 8 : u < 4 ? 7 : 6; if (y < tp + 2) q = 9; else if ((y === 27 + f || y === 36 - (f & 1)) && u > 0) q = MT.max(6, q - 1); else if (y > 40 && q > 6) q -= 1; if (x === F[f][0] && f && y > tp + 3 && y < 40 - f * 2) q = 10; S.ld[y * W + x] = q; } }
  /* the slope */
  S.bk = new Float32Array(W); for (x = 0; x < W; x++) S.bk[x] = x < 58 ? 99 : 64.5 - 13 * s01(x, 60, 128) - 1.2 * MT.sin((x - 60) * 0.11) - 0.9 * hsh((x >> 1) * 1.7);
  S.bt = new Uint8Array(W * 20); S.bn = new Float32Array(W * 20); for (y = 44; y < 64; y++) for (x = 0; x < W; x++) { q = S.nz[(((y * 5) & 63) << 8) + ((x * 3) & 255)]; i = (y - 44) * W + x; S.bt[i] = q > 0.63 ? 1 : q < 0.36 ? 2 : 0; S.bn[i] = S.n2[(((y * 7) & 63) << 8) + ((x * 5) & 255)]; }
  S.zn = new Float32Array(W * H); for (y = 0; y < H; y++) for (x = 0; x < W; x++) S.zn[y * W + x] = (1 - 0.36 * s01(x, 88, 106) * s01(-y, -14, -7)) * (1 - 0.25 * s01(-x, -66, -56) * s01(-y, -19, -13));
  S.moss = []; for (i = 0; i < 26; i++) { x = 66 + (hsh(i * 3.7) * 61 | 0); y = MT.ceil(S.bk[x]) + 1 + hsh(i * 7.1) * (62 - S.bk[x]) | 0; if (y < 64) S.moss.push([x, y, i % 3, hsh(i)]); }
  S.cu = [cloud(44, [[0, 5, 12], [3, 11, 9], [9, 16, 5], [11, 15, 4], [15, 28, 1], [18, 24, 0], [27, 33, 3], [32, 37, 7], [36, 43, 11]], 15), cloud(29, [[0, 4, 9], [3, 12, 4], [5, 10, 3], [11, 17, 6], [16, 23, 5], [22, 28, 9]], 11), cloud(38, [[0, 7, 9], [5, 13, 6], [12, 17, 8], [16, 24, 3], [20, 30, 2], [29, 37, 7]], 13)];
}
/* fair-weather cloud: flat base, stepped top, lit from the left; 1 light 2 half 3 shade 4 rim */
function cloud(w, s, h) {
  var m = new Uint8Array(w * h), x, y, i, tp = []; for (x = 0; x < w; x++) { tp[x] = h; for (i = 0; i < s.length; i++) if (x >= s[i][0] && x <= s[i][1]) tp[x] = MT.min(tp[x], s[i][2] + (x === s[i][0] || x === s[i][1] ? 1 : 0)); }
  for (x = 0; x < w; x++) for (y = tp[x]; y < h - (x < 4 || x > w - 6 ? 2 : x < 9 || x > w - 12 ? 1 : 0); y++) { var u = y - tp[x], l = 0; while (l < 9 && x - l > 0 && tp[x - l] <= y) l++; var e = h * 0.66 + 1.3 * MT.sin(x * 0.45) + 0.8 * MT.sin(x * 1.1 + 1) - x * 0.05; m[y * w + x] = u < 1 && l < 7 ? 4 : y > e && u > 1 ? 3 : u + l * 0.45 < 4.4 ? 1 : 2; }
  return { w: w, h: h, m: m };
}
function init(S, sc, k) {
  var i; S.v = new Float64Array(12); S.w = new Float64Array(12); S.dw = new Float64Array(3); S.v[sc] = 1; S.sc = sc; S.since = 99 + 1e-9; S.el = k.el; S.clk = 20.5 + 1e-9; S.gt = 9 + 1e-9; S.dt = 5 + 1e-9; S.wo = 1e-9; S.mo = 1e-9;
  S.pc = []; for (i = 0; i < 7; i++) S.pc.push(rgb3()); S.sk = new Float32Array(H * 3); S.lc = []; for (i = 0; i < 11; i++) S.lc.push(rgb3());
  S.cv = new Float64Array(180); S.cw = new Float64Array(180); S.df = new Float64Array(180); S.dh = new Float64Array(180); S.gw = new Float64Array(180); S.gi = new Float64Array(180); S.gh = new Float64Array(180); S.al = new Float64Array(H); S.shd = new Float64Array(W);
  S.px = new Float64Array(NPT); S.py = new Float64Array(NPT); S.vx = new Float64Array(NPT); S.vy = new Float64Array(NPT); S.pg = new Float64Array(NPT); S.pk = new Int8Array(NPT); S.pb = new Uint8Array(NPT); S.pw = new Float64Array(NPT); for (i = 0; i < NPT; i++) { S.pk[i] = -1; S.pw[i] = i / NPT * 0.9; }
  S.rx = new Float64Array(28); S.ry = new Float64Array(28); S.ra = new Float64Array(28); for (i = 0; i < 28; i++) S.ra[i] = 9; S.rn = 0;
  S.op = new Float64Array(LIL.length); S.lv = new Float64Array(LIL.length); S.cx = [60 + 1e-9, 2 + 1e-9, -56 + 1e-9]; i = sc === 1 ? 1 : 0; S.con = [i, i, i];
  S.ev = -1; S.et = 1e-9; S.ew = 4 + 1e-9; S.en = 0; S.ed = 1e-9; S.cal = 99 + 1e-9; S.live = 0; S.bg = new Uint8Array(W * H * 3);
  S.cc = {}; S.fc = {}; S.wc = {}; S.sc2 = {}; for (i = 0; i < LIL.length; i++) S.op[i] = OP[sc];
}
function weigh(S, sc, dt) { var i, s = 1e-12, q; for (i = 0; i < 12; i++) { q = S.v[i]; q += i === sc ? dt / 9 : -dt / 9; S.v[i] = q = q < 0 ? 0 : q > 1 ? 1 : q; q = q * q * (3 - 2 * q); S.w[i] = q; s += q; } for (i = 0; i < 12; i++) S.w[i] /= s; }
/* ---------- sky ---------- */
function skyPx(sk, gx, gy, gc, ga) {
  var y, x, p = 0, r, g, b, F = fb, d, yy; for (y = 0; y <= HZ; y++) { r = sk[y * 3]; g = sk[y * 3 + 1]; b = sk[y * 3 + 2]; yy = (y - gy) * 1.5; yy *= yy; for (x = 0; x < W; x++, p += 3) { if (ga > 0.01) { d = 1 - (yy + (x - gx) * (x - gx)) / 2600; if (d > 0) { d = d * d * ga; F[p] = r + (gc[0] - r) * d; F[p + 1] = g + (gc[1] - g) * d; F[p + 2] = b + (gc[2] - b) * d; continue; } } F[p] = r; F[p + 1] = g; F[p + 2] = b; } }
}
/* long uneven streaks. open: how far they part round the comet */
function veilPx(A, B, a0, c1, c2, off, open, cs, sn) {
  var x, y, p = 0, q, a, F = fb, lv = [c2, mix(c2, c1, 0.3), mix(c2, c1, 0.55), mix(c2, c1, 0.8), c1], u, v, o2 = off * 1.7 | 0;
  for (y = 0; y < HZ; y++) for (x = 0; x < W; x++, p += 3) {
    q = A[(y << 8) + ((x - off) & 255)] * 0.6 + B[(((y * 2) & 63) << 8) + ((x - o2) & 255)] * 0.4; a = a0 * (0.72 + 0.5 * q) * (y > 27 ? 1 - (y - 27) / 17 : 1);
    if (open > 0.01) { u = (x - HX) * cs - (y - HY) * sn; v = (x - HX) * sn + (y - HY) * cs - (u > 0 ? u * 0.16 : 0); v = v / (9 + (u > 0 ? u * 0.13 : 0) + 7 * (q - 0.5)); u = u < 0 ? u * 0.09 : u * 0.0105; u = 1 - u * u - v * v; if (u > 0) a *= 1 - open * (u > 0.4 ? 1 : u * 2.5); }
    if (a > 1) a = 1; q = lv[q < 0.36 ? 0 : q < 0.45 ? 1 : q < 0.54 ? 2 : q < 0.65 ? 3 : 4]; F[p] += (q[0] - F[p]) * a; F[p + 1] += (q[1] - F[p + 1]) * a; F[p + 2] += (q[2] - F[p + 2]) * a;
  }
}
/* the storm's dark mass of dust, heavy on the right, torn below; it leaves a lit gap low on the left */
function massPx(A, B, up, c1, c2, off) {
  var x, y, q, e, p, F = fb, lv = [c2, mix(c2, c1, 0.25), mix(c2, c1, 0.5), mix(c2, c1, 0.75)], a;
  for (x = 0; x < W; x++) { e = 15 + 17 * s01(x, 34, 112) + (A[(30 << 8) + ((x * 2 - off * 2) & 255)] - 0.5) * 11 + (B[(9 << 8) + ((x * 4 - off * 4) & 255)] - 0.5) * 5 - 44 * (1 - s01(up * 1.6 - x * 0.0047, 0, 1));
    for (y = 0; y < e && y <= HZ; y++) { q = A[(((y * 2) & 63) << 8) + ((x - off + y) & 255)] * 0.6 + B[(((y * 3) & 63) << 8) + ((x - off * 2) & 255)] * 0.4; a = e - y < 1 ? e - y : 1; q = lv[e - y < 2.2 ? 3 : q < 0.4 ? 0 : q < 0.5 ? 1 : q < 0.62 ? 2 : 3]; p = (y * W + x) * 3; a *= 0.94; F[p] += (q[0] - F[p]) * a; F[p + 1] += (q[1] - F[p + 1]) * a; F[p + 2] += (q[2] - F[p + 2]) * a; } }
}
/* tables along the tails for this frame */
function tails(S, t, D, w, gap) {
  var u, a, g = S.gt, amp = val(GM, w), kn = val(KN, w), dc = val(DC, w) * (0.6 + 0.4 * (1 - D)) * 25, dw = val(DW, w), sw = 0.4 + w[2] * 1.4 + w[11] * 1.8, brk = 0.9 * w[11] + 0.5 * w[8], d;
  for (u = 0; u < 180; u++) {
    S.cv[u] = dc * MT.pow(u / 90, 1.55) + sw * u / 70 * MT.sin(u * 0.07 - t * 0.9); S.cw[u] = (3.2 + u * 0.135) * dw; S.df[u] = MT.min(1, 0.25 + u / 9) * (1 - 0.5 * s01(u, 20, 110));
    S.dh[u] = w[8] < 0.01 || u < 10 ? 1 : 1 - 0.85 * w[8] * MT.min(1, (u - 9) / 8) * s01(MT.sin(u * 0.21 - S.dt * 0.21) + 0.7 * MT.sin(u * 0.47 - S.dt * 0.47 + 2), 0.1, 0.9);
    S.gw[u] = amp * MT.min(1.4, u / 46) * (MT.sin(u * 0.15 - g * 0.17) * 1.5 + MT.sin(u * 0.33 - g * 0.3 + 1) * 0.7);
    a = S.g1[(u * 3 - g * 3 | 0) & 255]; d = a; a = 0.5 + kn * MT.max(0, a - 0.45) * 2.4; if (brk > 0.02 && d < 0.42) a *= 1 - brk * MT.min(1, (0.42 - d) * 9);
    if (gap >= 0) { d = MT.abs(u - gap) - 2 - gap * 0.08; if (d < 0) a = 0; else if (d < 3) a *= d / 3; else if (d < 9 && u > gap) a *= 1.7; }
    S.gi[u] = a * MT.min(1, u / 5) * (1 - 0.35 * s01(u, 40, 120)); S.gh[u] = 0.9 + u * 0.02 + MT.max(0, a - 0.8) * 1.5;
  }
}
/* the comet: dust tail, gas tail with two or four side rays, coma with hoods of gas blown off towards the sun */
function cometPx(S, cs, sn, c, t) {
  var x, y, p, dx, dy, u, v, i, q, a, n, r, g, b, F = fb, T = S.du, E = S.n2, o = (S.dt * 1.7) | 0, o2 = (S.dt * 1.9) | 0, cv = S.cv, cw = S.cw, df = S.df, gw = S.gw, gi = S.gi, gh = S.gh, h1 = c.d1, h2 = c.d2, h3 = c.d3, gc = c.g, w, z, cz = c.cz, dk = c.dk, gn = c.gn, rs = c.rs, icr = 1 / c.cr, ho = c.ho, hl = c.hl, da = c.da * cz, ga = c.ga * cz, fan = clamp(rs - 1.3, 0, 1), zn = S.zn, dh = S.dh, rag = S.w[8] > 0.01;
  for (y = 0; y <= HZ; y++) for (x = HX - 18; x < W; x++) {
    dx = x - HX; dy = y - HY; u = dx * cs - dy * sn; v = dx * sn + dy * cs; p = (y * W + x) * 3; r = F[p]; g = F[p + 1]; b = F[p + 2]; z = zn[y * W + x];
    if (u > 0) { i = u | 0;
      q = (v - cv[i]) / cw[i]; if (q > -1.1 && q < 1.1) { n = T[(((q * 17 + 32 + u * 0.05) & 63) << 8) + ((u * 1.7 - o) & 255)]; if (gn > 0.01) n += (E[(((q * 26 + 32) & 63) << 8) + ((u * 1.9 - o2) & 255)] - n) * gn; n = 0.5 + (n - 0.5) * dk; a = (1 - q * q * 0.83) * (q < 0 ? 1 : 1 - q * 0.45) * df[i] * (0.44 + 1.0 * n); if (rag) { w = u + q * 9 + (T[(((q * 40 + 32) & 63) << 8) + ((u * 1.2 - S.dt * 1.2) & 255)] - 0.5) * 34 | 0; a *= dh[w < 0 ? 0 : w > 179 ? 179 : w]; } a = (a * 9 | 0) / 9; if (a > 0) { w = a > 0.62 ? h1 : a > 0.36 ? h2 : h3; a *= da * z; if (a > 0.95) a = 0.95; r += (w[0] - r) * a; g += (w[1] - g) * a; b += (w[2] - b) * a; } }
      a = 0; q = (v - gw[i]) / gh[i]; if (q > -1 && q < 1) a = (1 - q * q) * gi[i] * 1.15; q = v + u * 0.075 * rs - gw[i] * 1.6; if (q > -0.8 && q < 0.8) a += gi[(i + 40) % 180] * 0.5 * (1 - u * 0.007); q = v + u * 0.14 * rs - gw[i] * 0.7; if (q > -0.7 && q < 0.7) a += gi[(i + 90) % 180] * 0.32 * (1 - u * 0.009);
      if (fan > 0.01) { q = v - u * 0.11 * rs - gw[i]; if (q > -0.8 && q < 0.8) a += gi[(i + 65) % 180] * 0.55 * fan; q = v - u * 0.2 * rs - gw[i] * 1.3; if (q > -0.8 && q < 0.8) a += gi[(i + 120) % 180] * 0.45 * fan; }
      if (a > 0) { a *= ga * z; if (a > 0.95) a = 0.95; r += (gc[0] - r) * a; g += (gc[1] - g) * a; b += (gc[2] - b) * a; } }
    /* coma: round towards the sun, drawn out along the tails */
    q = u > 0 ? u * 0.62 : u; q = MT.sqrt(q * q + v * v) * icr; if (q < 13 || hl > 0.02 && u < 16 && u > -16 && v < 16 && v > -16) { a = q < 12.5 ? 1 - q / 12.5 : 0; n = q > 3 ? 0.5 + 0.5 * MT.sin(q * 1.25 - t * 2.1) : 0; a = a * a * 0.9 + (u < 3 ? n * a * 0.34 * ho * (1 - (u > 0 ? u / 3 : 0)) : 0); if (hl > 0.02) { n = MT.sqrt(u * u + v * v); n = 1 - MT.abs(n - 14.2) / 1.3; if (n > 0) a += n * 0.5 * hl; } a *= cz; if (a > 1) a = 1; w = c.h; r += (w[0] - r) * a; g += (w[1] - g) * a; b += (w[2] - b) * a; if (q < 4.6) { a = 1.35 - q / 3.4; a = a > 1 ? 1 : a < 0 ? 0 : a; a *= cz; r += (255 - r) * a; g += (255 - g) * a; b += (250 - b) * a; } }
    F[p] = r; F[p + 1] = g; F[p + 2] = b;
  }
}
/* the tail melts and hangs down as rain: soft falling strands from the lower edge of the dust tail to the horizon */
function virga(S, cs, sn, vg, c, t) {
  var x, y, u, i, y0, a, n, F = fb, p, G = S.g1, T = S.n2, e;
  for (x = HX + 6; x < W; x++) { u = (x - HX) / cs; i = MT.min(170, u | 0); y0 = HY - u * sn + (S.cv[i] + S.cw[i] * 0.3) / 1; e = G[(x * 7 + (t * 2 | 0)) & 255] * 0.6 + G[(x * 3 - (t * 3 | 0)) & 255] * 0.4; e = MT.max(0, e - 0.36) * 2.6 * vg; if (e < 0.02) continue; if (y0 < 0) y0 = 0; for (y = y0 | 0; y <= HZ; y++) { n = T[(((y * 3 - t * 60) & 63) << 8) + ((x * 9) & 255)]; a = e * (0.35 + 0.75 * n) * MT.min(1, (y - y0 + 1) / 4) * S.zn[y * W + x]; if (a > 0.8) a = 0.8; p = (y * W + x) * 3; F[p] += (c[0] - F[p]) * a; F[p + 1] += (c[1] - F[p + 1]) * a; F[p + 2] += (c[2] - F[p + 2]) * a; } }
}
/* charged air: tall curtains hang down from the tail */
function curtains(S, t, a0, pulse, n) {
  var x, y, c, b, h, a, p, q, F = fb, G = S.g1, e, r;
  for (c = 0; c < 2; c++) for (x = 0; x < W; x++) {
    b = (c ? 33 : 27) - (c ? 5 : 9) * s01(x, 20, 120) + 3.2 * MT.sin(x * 0.055 + t * (c ? -0.32 : 0.27) + c * 2) + 1.4 * MT.sin(x * 0.17 - t * 0.5 + c); h = (c ? 17 : 22) + 5 * MT.sin(x * 0.043 - t * 0.21 + c * 4);
    e = G[(x * 5 + t * (c ? 9 : -7) | 0) & 255] * 0.65 + G[(x * 2 - t * 5 + 90 | 0) & 255] * 0.5; e = MT.max(0, e - 0.2) * 2.3 * a0 * (c ? 0.75 : 1) * (0.55 + 0.45 * MT.sin(x * 0.03 - t * 0.35 + c * 2.2)); e *= 1 + pulse * MT.max(0, 1 - MT.abs(x - n) / 26);
    for (y = b | 0; y > b - h && y >= 0; y--) { q = (b - y) / h; a = e * (q < 0.1 ? 0.7 + q * 4 : 1.1 - q); a *= 1 - (1 - S.zn[(y < 0 ? 0 : y) * W + x]) * 1.8; if (y > HZ || a <= 0) continue; if (a > 0.85) a = 0.85; p = (y * W + x) * 3; r = q < 0.45 ? 110 + q * 60 : 137 + (q - 0.45) * 190; F[p] += (r - F[p]) * a; F[p + 1] += ((q < 0.45 ? 255 - q * 90 : 214 - (q - 0.45) * 250) - F[p + 1]) * a; F[p + 2] += (200 + q * 55 - F[p + 2]) * a; }
  }
}
function cloudPx(q, x0, y0, c) { var x, y, v, m = q.m; x0 = MT.round(x0); for (y = 0; y < q.h; y++) for (x = 0; x < q.w; x++) { v = m[y * q.w + x]; if (v) px(x + x0, y + y0, c[v], 1); } }
/* small moon: a dark face with its rim lit from the sun's side */
function moon(x, y, c1, c2) { for (var j = -4; j <= 4; j++) for (var i = -4; i <= 4; i++) { var d = i * i + j * j; if (d > 14.5 || y + j > HZ) continue; d = j * 0.55 - i * 0.84; px(x + i, y + j, d > 1.7 ? c1 : d > 0.5 ? mix(c2, c1, 0.45) : d < -1.9 ? mix(c2, '#000000', 0.12) : c2, 1); } }
/* ---------- land, water, slope ---------- */
function landPx(S, ed, crack, fall) {
  var x, y, i, m, q, F = fb, L = S.lc, ie = S.ie, cap = S.capn, sn = S.snow;
  for (y = 12; y <= MB; y++) for (x = 0; x < W; x++) { m = S.ld[y * W + x]; if (!m) continue; if (m > 5) { if (x < ie[y] + ed) { if (y < 34 || y > HZ) continue; m = y === 34 ? 2 : 1; } else if (ed > 0.5 && x < ie[y] + ed + 1.5) m = 8; if (m > 5 && crack > 0 && x === ie[y] + 6 + (y >> 2 & 1) && y < 19 + crack * 26) m = 10; } q = L[m]; if (m === 4 && (sn > 0.3 && S.ld[(y - 1) * W + x] === 5 || sn > 0.6 && (x & 3) < 2 && S.ld[(y - 2) * W + x] === 5)) q = cap; if (m === 3 && sn > 0.5 && S.ld[(y - 1) * W + x] < 3) q = cap; if (m === 5 && sn > 0.02) q = mix(q, cap, sn); if (m === 1 && sn > 0.5 && S.ld[(y - 1) * W + x] === 0) q = cap; i = (y * W + x) * 3; F[i] = q[0]; F[i + 1] = q[1]; F[i + 2] = q[2]; }
  if (fall > 0) for (y = 19; y <= MB; y++) { m = y + fall | 0; if (m > MB) break; for (x = ie[y]; x < ie[y] + 6; x++) { q = S.ld[y * W + x]; if (q > 5) px(x - (fall * 0.12 | 0), m, L[q], 1); } }
}
/* the lake: what is above, turned over, broken by ripples; glints under comet and sun; a ring of waves after a calving; ice, slush, snow */
function lakePx(S, c) {
  var x, y, n, d, p, s, sx, sy, r, g, b, F = fb, B = S.bg, A = S.nz, E = S.n2, mb, o1 = S.wo | 0, o2 = S.wo * 0.7 | 0, am = c.amp, wt = c.wt, tk, a, R = c.ring, hx, fz = c.frz, sl = c.slu, sn = c.snow, i1 = c.i1, i2 = c.i2, sh = S.shd, bk = S.bk, q, e, dc = c.deep, wc = c.wc, cg = c.cg, yy, m, ed = S.ed, sol, tk0;
  for (y = HZ + 1; y < H; y++) { d = y - HZ; tk0 = 0.14 + d * 0.011; hx = 3 + d * 0.3; yy = (y - MB) * 4.2; yy *= yy;
    for (x = 0; x < W; x++) {
      mb = S.mb[x]; if (y <= mb) { m = S.ld[y * W + x]; if (m && (m < 6 || x >= S.ie[y] + ed)) continue; } if (y >= bk[x]) break; p = (y * W + x) * 3;
      sol = 0; n = A[(((y * 6) & 63) << 8) + ((x * 2 + o1) & 255)] * 0.5 + E[(((y * 5 + 11) & 63) << 8) + ((x - o2) & 255)] * 0.5 - 0.5; e = 0;
      if (R > 0) { q = MT.sqrt((x - 101) * (x - 101) + yy) - R; if (q > -13 && q < 2) { e = MT.sin(q * 1.15) * (q > -5 ? 1 : 0.55) * c.ra; } }
      sx = x + (n * am * 14 + e * 2.5) | 0; q = n * am * (5 + d * 0.5) + e * 4; if (sx < 0) sx = 0; if (sx > 127) sx = 127; sy = 2 * mb - y + q | 0; if (mb > HZ && (y <= mb || sy < 12 || (m = S.ld[(sy > mb ? mb : sy) * W + sx]) === 0 || m < 3 || (m > 5 && sx < S.ie[sy > mb ? mb : sy] + ed))) { sy = 2 * HZ - y + q | 0; mb = HZ; } else if (mb > HZ) sol = 0.26; if (sy < 0) sy = 0; if (sy > mb) sy = mb; s = (sy * W + sx) * 3; tk = tk0 + sol; r = B[s]; g = B[s + 1]; b = B[s + 2];
      r += (wt[0] - r) * tk; g += (wt[1] - g) * tk; b += (wt[2] - b) * tk;
      a = n * am; if (a > 0.1) { a = MT.min(0.5, (a - 0.08) * 1.7); r += (wc[0] - r) * a; g += (wc[1] - g) * a; b += (wc[2] - b) * a; } else if (a < -0.08) { a = MT.min(0.5, -(a + 0.06) * 1.7); r += (dc[0] - r) * a; g += (dc[1] - g) * a; b += (dc[2] - b) * a; }
      if (y === S.mb[x] + 1 && mb > HZ && fz < 0.5) { a = 0.3 + 0.25 * MT.sin(x * 0.9 + S.clk * 1.3); r += (wc[0] - r) * a; g += (wc[1] - g) * a; b += (wc[2] - b) * a; }
      if (e > 0.3) { a = (e - 0.3) * 0.75; r += (wc[0] - r) * a; g += (wc[1] - g) * a; b += (wc[2] - b) * a; }
      q = x - HX; if (q < 0) q = -q; if (q < hx && n > 0.02 - 0.1 * (1 - q / hx)) { a = (1 - q / hx) * c.gl * (1 - 0.5 * s01(y, 50, 58)); r += (cg[0] - r) * a; g += (cg[1] - g) * a; b += (cg[2] - b) * a; }
      if (c.sg > 0.02) { q = MT.abs(x - c.sx); if (q < 4 + d * 0.16 && n > -0.02) { a = (1 - q / (4 + d * 0.16)) * c.sg * (y > 53 ? 0.55 : 1); r += (255 - r) * a; g += (214 - g) * a; b += (130 - b) * a; } }
      if (sh[x] > 0.02) { a = 0.42 * sh[x]; r += (dc[0] - r) * a; g += (dc[1] - g) * a; b += (dc[2] - b) * a; }
      if (fz > 0.02 || sl > 0.02) { q = E[(((y * 4) & 63) << 8) + ((x * 2 + 40) & 255)]; if (sl > 0.02 && q < sl * 0.47) { a = q > sl * 0.47 - 0.05 ? 0.4 : 0.8; r += (i2[0] - r) * a; g += (i2[1] - g) * a; b += (i2[2] - b) * a; } if (fz > 0.02 && q < fz * 1.1) { r += (i2[0] - r) * 0.42; g += (i2[1] - g) * 0.42; b += (i2[2] - b) * 0.42; q = A[(((y * 5) & 63) << 8) + ((x + 90) & 255)]; if (q < sn * 0.62) { a = q > sn * 0.62 - 0.07 ? 0.5 : 0.9; r += (i1[0] - r) * a; g += (i1[1] - g) * a; b += (i1[2] - b) * a; } q = (x - HX) / 17; e = (y - 49) / 7; q = 1 - q * q - e * e; if (q > 0) { a = q * c.gl * 0.75 * fz; r += (cg[0] - r) * a; g += (cg[1] - g) * a; b += (cg[2] - b) * a; } } }
      F[p] = r > 255 ? 255 : r; F[p + 1] = g > 255 ? 255 : g; F[p + 2] = b > 255 ? 255 : b;
    } }
}
/* storm and gale: slanting swells with thin foam crests running to the right */
function crests(S, a, c, c2, t) {
  var i, x, y, L, j, p, h; for (i = 0; i < 13; i++) { y = 41 + (i * 7 % 21); p = t * (7 + y * 0.12) + hsh(i * 3.3) * 170; x = p % 170 - 24; h = MT.sin(((p % 170) / 170) * PI * 5 + i); L = (4 + (y - 38) * 0.42) * MT.max(0, h) * a; if (L < 2) continue; for (j = 0; j < L; j++) { var X = MT.round(x + j), Y = y - (j > L * 0.55 ? 1 : 0); if (X < 0 || X > 127 || Y <= S.mb[X] + 1 || Y >= S.bk[X] - 1) continue; h = X < 52 && Y > 53 ? 0.4 : 1; px(X, Y, c, (j > L - 3 ? 1 : 0.75) * h); if (j < L * 0.7 && j % 3) px(X - 1, Y + 1, c2, 0.6 * h); } }
}
function slopePx(S, c) {
  var x, y, q, i, F = fb, bk = S.bk, sn = S.snow, sl = S.slu, ha = S.hail, a, r, g, b, k, n;
  for (x = 58; x < W; x++) for (y = MT.max(44, MT.ceil(bk[x])); y < H; y++) { i = (y - 44) * W + x; k = y - bk[x]; n = S.bn[i]; q = k < 1.2 ? c.rim : S.bt[i] === 1 ? c.lt : S.bt[i] === 2 ? c.dp : c.gl; if (sn > 0.02 && n < sn * 1.15) q = S.bt[i] === 2 && k > 1.2 ? c.w2 : c.w1; else if (sl > 0.02 && n < sl * 0.55) q = n < sl * 0.4 ? c.s1 : c.s2; else if (ha > 0.02 && n < ha * 0.5) q = (x * 7 + y * 3) % 5 < 3 ? c.w1 : c.w2; r = q[0]; g = q[1]; b = q[2]; a = MT.min(0.45, k * 0.035); r += (c.gd[0] - r) * a; g += (c.gd[1] - g) * a; b += (c.gd[2] - b) * a; if (S.shd[x] > 0.02) { a = 1 - 0.3 * S.shd[x]; r *= a; g *= a; b *= a; } i = (y * W + x) * 3; F[i] = r; F[i + 1] = g; F[i + 2] = b; }
}
/* one lily: two blades, a stem that bends with the wind, a bud that opens in steps and glows from its heart */
function lily(S, n, c, t, wi) {
  var q = LIL[n], h = q[2], s = q[3], o = S.op[n], sp = LSP[s][o < 0.34 ? 0 : o < 0.72 ? 1 : 2], x0 = q[0], y0 = q[1], bend = wi * (h * 0.42) * (0.75 + 0.35 * MT.sin(t * 1.7 - x0 * 0.09)) + 0.55 * MT.sin(t * 0.8 + n * 1.9), dr = c.droop * h * 0.16, i, j, x, y, u, L = LC[q[4]], lm = c.lm, g = S.lv[n], col, w = sp[0].length, k, B = c.lb;
  for (i = 0; i <= h; i++) { u = i / h; x = x0 + bend * u * u; px(x, y0 - i + (u > 0.6 ? dr * (u - 0.6) : 0), i > h * 0.5 ? c.st : c.sd, 1); if (s === 2 && i < h * 0.5) px(x + 1, y0 - i, c.sd, 1); }
  for (i = 0; i < h * 0.72; i++) { u = i / (h * 0.72); x = x0 - 1 - u * (1.6 + s) + bend * u * u * 0.7; y = y0 - i * (1 - 0.18 * u); px(x, y, c.st, 1); if (s && u < 0.75) px(x + 1, y, c.sd, 1); if (i < h * 0.55) { x = x0 + 1 + u * (2 + s) + bend * u * u * 0.8; y = y0 - i * 0.9; px(x, y, c.sd, 1); if (s && u < 0.6) px(x - 1, y, c.sd, 1); } }
  x = MT.round(x0 + bend); y = MT.round(y0 - h - sp.length + 1 + dr * 0.4); k = w >> 1;
  if (g * c.gw > 0.05) glow(x, y + 2, s === 2 ? 9 : 7, L[1], g * c.gw);
  for (j = 0; j < sp.length; j++) for (i = 0; i < w; i++) { col = sp[j].charAt(i); if (col === '.') continue; if (col === 'c') { px(x - k + i, y + j, mix(L[0], '#ffffff', 0.35 + 0.4 * g), 1); continue; } u = col === 'a' ? 0 : col === 'b' ? 1 : 2; var a = MT.min(1, lm + g * (u === 2 ? 0.35 : 0.6)); px(x - k + i, y + j, mix(B, L[u], a), 1); }
  if (S.snow > 0.35 || S.slu > 0.5) for (i = 0; i < w; i++) for (j = 0; j < sp.length; j++) if (sp[j].charAt(i) !== '.') { px(x - k + i, y + j - (S.snow > 0.7 && MT.abs(i - k) < 2 ? 1 : 0), c.w1, 1); if (S.snow > 0.7 && MT.abs(i - k) < 2) px(x - k + i, y + j, c.w1, 1); break; }
}
/* ---------- what falls ---------- */
function spawn(S, i, sc, pre) {
  var n = NP[sc], k = PK[sc], r = MT.random; if (S.since < 3 && !pre) n = 0; else if (S.since < 12) n *= (S.since - 2) / 10; if (i >= n || S.v[sc] < 0.15) { S.pk[i] = -1; S.pw[i] = 0.3 + r() * 0.5; return; }
  if (k === 2 && i % 5 < 3) k = 3; S.pk[i] = k; S.pb[i] = 0; S.py[i] = -2 - r() * 10; S.pg[i] = HZ + 3 + r() * 24; var z = 0.6 + 0.4 * (S.pg[i] - HZ) / 26; S.vy[i] = [46, 52, 40, 24, 9, 34, 74, 4][k] * z; S.vx[i] = [4, 7, 7, 6, 2.5, 62, 2, 40][k] * z; S.px[i] = r() * 132 - 4 - (k === 5 ? 50 * r() : 0); if (k === 7) { S.px[i] = -4; S.py[i] = 24 + r() * 34; S.vx[i] = 26 + r() * 22; S.vy[i] = -2 + r() * 5; }
}
function fallTick(S, dt, sc) {
  var i, k, x, y, g; S.live = 0;
  for (i = 0; i < NPT; i++) { k = S.pk[i]; if (k < 0) { S.pw[i] -= dt; if (S.pw[i] < 0) spawn(S, i, sc, false); continue; } S.live = 1; x = S.px[i] += S.vx[i] * dt; if (k === 1 && S.pb[i]) S.vy[i] += 90 * dt; if (k === 7) S.py[i] += MT.sin(S.clk * 4 + i) * 5 * dt; y = S.py[i] += S.vy[i] * dt; if (k === 4) S.px[i] += MT.sin(S.clk * 1.1 + i) * 2.5 * dt;
    if (x > 130) { spawn(S, i, sc, false); continue; } g = S.pg[i]; if (k !== 7 && y >= g) { var X = clamp(x | 0, 0, 127), wet = g < S.bk[X] && g > S.mb[X] + 1; if (k === 1 && !wet && S.pb[i] < 2) { S.pb[i]++; S.py[i] = g - 0.1; S.vy[i] = S.pb[i] === 1 ? -24 : -13; S.vx[i] = (MT.random() - 0.4) * 12; continue; } if (wet && k !== 4 && k !== 3 && S.frz < 0.4 && (k !== 6 || i % 3 === 0) && k !== 5) ringAt(S, x, g); spawn(S, i, sc, false); } }
}
function ringAt(S, x, y) { var n = S.rn; S.rn = (n + 1) % 28; S.rx[n] = x; S.ry[n] = y; S.ra[n] = 0; }
function ringsPx(S, dt, c, a0) { var i, r, a, x, y, w; for (i = 0; i < 28; i++) { if (S.ra[i] > 1) continue; S.ra[i] += dt * 1.25; r = 1 + S.ra[i] * (2 + (S.ry[i] - HZ) * 0.2); a = (1 - S.ra[i]) * a0; if (a <= 0) continue; x = MT.round(S.rx[i]); y = MT.round(S.ry[i]); w = MT.round(r); if (x < 52 && y > 53) a *= 0.6; var X = clamp(x, 0, 127); if (y >= S.bk[X] - 1) continue; hl(x - w + 1, y + (r > 2.6 ? 1 : 0), w * 2 - 1, c, a); if (r > 2.6) hl(x - w + 1, y - 1, w * 2 - 1, c, a * 0.7); px(x - w, y, c, a); px(x + w, y, c, a); } }
function fallPx(S, c) {
  var i, k, x, y, a, j; for (i = 0; i < NPT; i++) { k = S.pk[i]; if (k < 0) continue; x = S.px[i]; y = S.py[i]; a = x < 62 && y < 18 ? 0.5 : 1;
    if (k === 0 || k === 2) { px(x, y, c.rn, 0.75 * a); px(x, y - 1, c.rn, 0.6 * a); if (S.pg[i] > 48) px(x, y - 2, c.rn, 0.4 * a); }
    else if (k === 6) { for (j = 0; j < 5; j++) px(x, y - j, c.rn, (0.75 - j * 0.1) * a); }
    else if (k === 1) { px(x, y, c.wh, a); if (S.pg[i] > 46) { px(x + 1, y, c.hs, a); px(x, y + 1, c.hs, a); } if (!S.pb[i]) { px(x, y - 2, c.gd, 0.55 * a); px(x, y - 3, c.gd, 0.3 * a); } }
    else if (k === 3 || k === 4) { px(x, y, c.wh, a); if (S.pg[i] > 52) { px(x + 1, y, c.wh, a * (k === 4 ? 1 : 0.7)); if (k === 4) { px(x, y + 1, c.wh, a); px(x + 1, y + 1, c.hs, a); } } }
    else if (k === 5) { for (j = 0; j < 5; j++) px(x - j, y - j * 0.55, j ? c.rn : c.wh, (0.85 - j * 0.15) * a); }
    else { j = c.lc[i % 3]; px(x, y, j[0], 1); px(x - 1, y, j[1], 1); if (MT.sin(S.clk * 6 + i) > 0) px(x - 1, y - 1, j[1], 1); else px(x, y + 1, j[1], 1); } }
}
/* water over the edges in a downpour, a thin melt fall on other mild days */
var FAL = [[110, 20, 0], [111, 20, 1], [118, 17, 1], [119, 17, 1], [15, 38, 1], [8, 31, 1], [105, 22, 1]];
function falls(S, v, melt, c, t) {
  var i, y, q, a; for (i = 0; i < 7; i++) { q = FAL[i]; a = q[2] ? v : MT.max(v, melt); if (a < 0.04) continue; for (y = q[1]; y <= MB; y++) { if ((y - q[1]) / (MB - q[1]) > a * 1.3) break; if (hsh((y - (t * (20 + i) | 0) >> 1) * 1.3 + i * 17) < 0.36) continue; px(q[0], y, y < q[1] + 3 ? c.wh : c.rn, 0.85); } if (a > 0.7) hl(q[0] - 1 - (t * 3 + i & 1), MB + 1, 4, c.wh, 0.7); }
}
function icicles(S, a, c, t) { var x, L, e; for (x = 100; x < 127; x += 2) { e = 23 + (x * 5 % 7); L = a * (2 + (x * 7 % 5)); for (var j = 0; j < L; j++) if (S.ld[(e + j) * W + x]) px(x, e + j, j < 2 ? c.wh : c.hs, 1); if (a > 0.7 && x % 6 === 0) { e = (t * 0.6 + x * 0.37) % 1.6; if (e < 1) px(x, 30 + e * e * 14, c.wh, 1); } } }
function mistPx(T, col, al, off) { var x, y, i, a, n, F = fb; for (y = 10; y < H; y++) { if (al[y] < 0.01) continue; for (x = 0; x < W; x++) { n = T[(((y * 2) & 63) << 8) + ((x + off) & 255)]; a = al[y] * (n > 0.62 ? 1.25 : n > 0.5 ? 1 : n > 0.38 ? 0.72 : 0.42); if (a > 0.96) a = 0.96; i = (y * W + x) * 3; F[i] += (col[0] - F[i]) * a; F[i + 1] += (col[1] - F[i + 1]) * a; F[i + 2] += (col[2] - F[i + 2]) * a; } } }
/* colours in steps of four: not visible, and the brightness pass meets far fewer colours */
function calm(S) { var A = S.u4 && S.u4.buffer === fb.buffer ? S.u4 : S.u4 = new Uint32Array(fb.buffer, fb.byteOffset, W * H * 3 >> 2), i, n = A.length; for (i = 0; i < n; i++) A[i] = A[i] & 0xfcfcfcfc | 0x02020202; }
/* shooting stars: they part from the comet's path and fall fan-wise */
function shower(e, a) { var i, p, x, y, j, u, dx, dy; for (i = 0; i < 9; i++) { u = (e - 0.4 - i * 0.75) / 1.3; if (u < 0 || u > 1.35) continue; x = 60 + hsh(i * 3.1) * 40; y = 4 + hsh(i * 5.3) * 10; dx = i % 3 === 0 ? -24 : 16 + hsh(i) * 16; dy = 18 + hsh(i * 2.7) * 12; for (j = 0; j < 12; j++) { p = u - j * 0.028; if (p < 0 || p > 1) continue; var Y = y + dy * p; if (Y < HZ) px(x + dx * p, Y, j < 2 ? '#ffffff' : '#bfeaff', a * (1 - j / 12)); } } }
function events(S, dt, sc) {
  if (S.ev < 0) { S.ew -= dt; if (S.ew < 0 && S.since > 9) { var L = EVS[sc]; S.ev = L[S.en % L.length]; S.en++; S.et = 1e-9; if (S.ev === 3) S.cal = 1e-9; } } else { S.et += dt; if (S.et > EDUR[S.ev]) { S.ev = -1; S.ew = 5 + 1e-9; } }
}
W3.add({
  id: 'cometpass', name: 'Comet Pass',
  how: 'A great comet stands low over a still lake on a wild, empty world, its golden dust tail and thin blue gas tail streaming away from the sun, everything doubled in the water. The weather is the comet\'s own: its head and tails swell, whip, clump, hang down as rain, break into grains or knots, and the lake shows it all again. Dark crystal crags on the left, an ice cliff on the right that calves, a slope of lilies that open and glow in the comet light. Pieces break off, the gas tail snaps and grows again, shooting stars fall, a small moon passes the head.',
  ev: [],
  draw: function (c, o) {
    var k = wk(c, o), S = c.st.sp_cmt, first = !S, dt = k.dt, i, j, q, r, a, x, y, u;
    if (!S) { S = c.st.sp_cmt = {}; build(S); }
    var sc = o.page && IX[o.page] !== undefined ? IX[o.page] : k.wx === 'clear' ? (k.wind > (S.sc === 2 ? 16 : 20) ? 2 : 0) : k.wx === 'cloudy' ? 3 : k.wx === 'rain' ? 5 : k.wx === 'snow' ? 9 : 11;
    if (first) init(S, sc, k); if (S.sc !== sc) { S.sc = sc; S.since = 1e-9; }
    S.since += dt; S.clk += dt; S.el += clamp(k.el - S.el, -0.06 * dt, 0.06 * dt); k.el = S.el; var t = S.clk; weigh(S, sc, dt);
    var w = S.w, D = num3(k, 1, 0, 0), U = num3(k, 0, 1, 0), N = num3(k, 0, 0, 1), late = S.since > 5 || first, dark = MT.min(1, U + N); S.dw[0] = D; S.dw[1] = U; S.dw[2] = N;
    var P = S.pc; for (i = 0; i < 7; i++) tone(S, i, P[i]); var ct = P[0], cm = P[1], cl = P[2], va = P[3], vb = P[4], gr = P[5], wt = P[6];
    function eas(key, on, up, dn) { on = on ? 1 : 0; S[key] = first ? on + 1e-9 : S[key] + clamp(on - S[key], -dt / dn, dt / up); return S[key]; }
    var snow = eas('snow', sc === 9 && late, 13, 12), frz = eas('frz', sc === 9 && late, 11, 11), slu = eas('slu', sc === 8 && late, 10, 9), hail = eas('hail', sc === 7 && late, 14, 10), pour = eas('pour', sc === 6 && late, 8, 8), cz = val(CS, w), ov = val(OV, w), bk = val(BK, w), wi = val(WI, w), am = val(RO, w), vg = val(VG, w), sto = w[11], fog = w[4], el = w[10];
    events(S, dt, sc);
    var gap = S.ev === 0 ? S.et * 13 - 1 : -1, open = S.ev === 5 ? s01(S.et, 0, 3) * (1 - s01(S.et, 8, 11)) : 0;
    /* light */
    var sn0 = 0.24 * D + 0.5 * U + 0.56 * N, cs = 1 / MT.sqrt(1 + sn0 * sn0), sn = sn0 * cs, sx = -14 * D + 21 * U + 14 * N, sy = 33 * D + 35 * U + 45 * N, sun = MT.max(0, 1 - MT.min(1, ov * 1.05 + 0.75 * fog) - 0.35 * sto);
    S.gt += dt * (15 + 12 * w[2] + 22 * sto + 8 * w[7] - 8 * w[8]); S.dt += dt * (9 + 6 * w[2] + 12 * sto + 8 * w[7] - 4 * (w[3] + w[4] + w[9]));
    var sk = S.sk; for (y = 0; y <= HZ; y++) { a = MT.floor(y / 2) * 2 / 36; if (a < 0.55) { q = ct; r = cm; a /= 0.55; } else { q = cm; r = cl; a = (a - 0.55) / 0.45; } for (j = 0; j < 3; j++) sk[y * 3 + j] = q[j] + (r[j] - q[j]) * a; }
    skyPx(sk, sx, sy, mix(cl, '#fff4c8', 0.6), sun * (0.7 * D + 0.62 * U));
    a = val(STA, w) * (N + 0.3 * U); if (a > 0.03) for (i = 0; i < S.star.length; i++) { q = S.star[i]; if (q.x < 62 && q.y < 18 && i % 3) continue; px(q.x, q.y, q.c > 0.7 ? '#ffe0b0' : '#e8f4ff', a * q.b * (0.72 + 0.28 * MT.sin(t * 1.5 + q.p))); }
    if (bk > 0.02) { S.mo += dt * 5; if (sto > 0.01) massPx(S.oc, S.od, MT.min(1, sto * 1.05), va, vb, S.mo | 0); }
    if (U > 0.05 && sun > 0.05 && sy < 40) { glow(sx, sy, 17, '#fff0b0', U * sun * 0.8); aaDisc(sx, sy, 3.6, '#fff4cc', U * MT.min(1, sun * 1.3)); }
    if (ov > 0.01) veilPx(S.oc, S.od, ov, va, vb, t * 2.5 | 0, MT.max(open, val(PT, w)), cs, sn);
    var pt = S.clk % 6.5, pulse = s01(pt, 0, 0.7) * (1 - s01(pt, 1.6, 3.4)), pn = 40 + (S.clk / 6.5 | 0) * 37 % 80;
    if (el > 0.02) curtains(S, t, el * (0.72 + 0.2 * N), pulse * 0.9, pn);
    /* the comet, as this weather makes it */
    tails(S, t, D, w, gap);
    q = S.cc; q.d1 = tint(DT, w, mix('#fffbe0', '#fff0c0', dark)); q.d2 = tint(DT, w, mix(mix('#ffec9c', '#ffc868', U), '#ffdc98', N)); q.d3 = tint(DT, w, mix(mix('#ffd0b8', '#ff9c60', U), '#e08890', N)); q.g = tint(GT, w, mix('#d8f8ff', '#6cc8ff', dark * 0.75)); q.h = tint(GT, w, mix('#e8ffff', '#7ce4f4', dark * 0.8));
    q.d3 = mix(q.d3, cm, 0.12 + 0.12 * dark); q.da = val(DA, w) * (1 + 0.32 * D + 0.15 * N); q.ga = val(GA, w) * (1 + 0.5 * pulse * el); q.dk = val(DK, w); q.gn = val(GN, w); q.rs = val(RS, w); q.cr = val(CR, w) * (1 + 0.05 * MT.sin(t * 0.6)) + 0.1 * pulse * el; q.ho = val(HO, w); q.hl = val(HL, w); q.cz = MT.min(1, cz + open * 0.3);
    if (vg > 0.02) virga(S, cs, sn, vg, mix(q.d2, cl, 0.35), t);
    cometPx(S, cs, sn, q, t);
    if (S.ev === 1) { u = 2 + S.et * 4.4; i = u | 0; a = S.cv[i] + s01(S.et, 0, 6) * (3 + u * 0.05); x = HX + u * cs + a * sn; y = HY - u * sn + a * cs; r = s01(S.et, 0.2, 2); for (j = 0; j < 15; j++) px(x + j * cs, y - j * sn + j * j * 0.012, j < 5 ? '#ffffff' : q.g, (1 - j / 15) * 0.85 * r * cz); glow(x, y, 6, '#ffffff', 0.9 * r * cz); rect(MT.round(x) - 1, MT.round(y) - 1, 2, 2, '#ffffff', r * cz); }
    if (S.ev === 2) shower(S.et, 0.95);
    if (S.ev === 4) { u = S.et / 24; moon(MT.round(24 + u * 74), MT.round(41 - u * 60 + 14 * u * u), mix(mix('#fff8e8', '#ffd090', U), '#c0e8ff', N), mix(mix(cm, '#5c5c98', 0.5), '#1c2450', N * 0.6)); }
    /* thin streaks of the veil drift across the tails too */
    if (ov > 0.05) veilPx(S.oc, S.od, ov * 0.17 * (1 - open), va, vb, t * 2.5 | 0, 0, cs, sn);
    /* sailing clouds: they come in from the left and leave on the right */
    for (i = 0; i < W; i++) S.shd[i] = 0; r = 0;
    for (i = 0; i < 3; i++) { if (!S.con[i]) { if (sc === 1 && S.since > 1 + i * 26) { S.con[i] = 1; S.cx[i] = -52; } else continue; } S.cx[i] += dt * (sc === 1 ? 2.3 + 8 * (1 - s01(S.since, 3, 10)) : 15); if (S.cx[i] > 129) { S.con[i] = 0; if (sc === 1) { S.con[i] = 1; S.cx[i] = -50; } continue; } r = 1; for (x = 0; x < W; x++) { a = 1 - MT.abs(x - S.cx[i] - 14 - i * 8) / 32; if (a > 0) S.shd[x] = MT.min(1, S.shd[x] + s01(a, 0, 0.6)); } }
    if (r) { q = [null, mix(va, '#ffffff', 0.5 * D + 0.1), mix(va, vb, 0.38), mix(mix(va, vb, 0.75), cm, 0.2), mix(mix('#ffffff', '#ffe4a8', U), '#e4f4ff', N)]; if (S.con[1]) cloudPx(S.cu[1], S.cx[1], 25, q); if (S.con[2]) cloudPx(S.cu[2], S.cx[2], 10, q); if (S.con[0]) cloudPx(S.cu[0], S.cx[0], 6, q); }
    /* land */
    var L = S.lc, sh = 1 - 0.55 * MT.min(1, ov), M3 = function (a, b, c) { return mix(mix(a, b, U), c, N); }, hz = 0.14 + 0.3 * MT.min(1, ov * 0.6 + fog), hc = mix(cm, cl, 0.4), fl = pulse * el * 0.25;
    L[1] = mix(M3('#8c98d8', '#7c4c84', '#24407c'), cl, 0.35); L[2] = mix(M3('#a8b4ec', '#a4648c', '#3c62a4'), cl, 0.35); L[3] = mix(M3('#645cac', '#3c2458', '#182458'), hc, hz); L[4] = mix(M3('#8478c4', '#5c3468', '#243474'), hc, hz); L[5] = mix(L[4], M3('#e4ecff', '#ffc484', '#a4e4ff'), MT.min(1, 0.35 + 0.5 * sh + fl));
    r = 0.6 * (1 - sh); L[6] = mix(M3('#78a8e0', '#5c4c90', '#28529c'), hc, hz); L[7] = mix(M3('#a8d8f4', '#b87ca4', '#4888c8'), hc, hz + r * 0.2); L[8] = mix(mix(M3('#e8faff', '#ffcc90', '#90d8fc'), L[7], r), '#ffffff', fl); L[9] = mix(M3('#ffffff', '#ffe4bc', '#c4ecff'), L[7], r * 0.7); L[10] = mix(L[6], M3('#4c7cc8', '#3c2c6c', '#143070'), 0.7); S.capn = mix(M3('#ffffff', '#f4d4e0', '#b8d4fc'), L[4], 0.08);
    /* the ice cliff cracks, sinks, throws a wave */
    var cal = S.cal += dt, crack = cal < 2.2 ? cal / 2.2 : 0, fall = cal > 2.2 && cal < 4 ? 14 * (cal - 2.2) * (cal - 2.2) : 0; if (cal < 60) S.ed = cal < 2.2 ? S.ed : cal < 20 ? 6 : MT.max(0, 6 - (cal - 20) * 0.25);
    landPx(S, S.ed, crack, fall);
    q = S.fc; q.wh = mix(M3('#ffffff', '#fff0e0', '#d4ecff'), cl, 0.06); q.hs = mix(q.wh, wt, 0.35); q.rn = mix(cl, '#e8f8ff', 0.6 - 0.15 * N); q.gd = mix('#bfe8ff', '#ffe0a0', U); q.lc = LC;
    falls(S, pour, frz < 0.3 && slu < 0.5 ? 0.8 * (1 - fog * 0.4) : 0, q, t); if (slu > 0.05) icicles(S, slu, q, t);
    S.bg.set(fb);
    /* lake */
    S.wo += dt * (4 + 9 * w[2] + 18 * sto + 5 * pour); r = S.wc; r.amp = am * (1 - 0.92 * frz) * (0.9 + 0.1 * MT.sin(t * 0.5)); r.wt = wt; r.deep = mix(wt, ct, 0.5); r.wc = mix(cl, '#ffffff', 0.35); r.cg = mix('#ffffff', '#c4f4ff', dark * 0.5); r.gl = (0.62 + 0.3 * N) * cz * (1 - 0.35 * frz) * (1 - 0.4 * sto); r.sg = U * sun; r.sx = sx; r.frz = frz; r.slu = slu; r.snow = snow; r.i1 = mix(S.capn, cm, 0.1); r.i2 = mix(mix(wt, S.capn, 0.6), cm, 0.2); r.ring = cal > 3.3 && cal < 10 ? (cal - 3.3) * 21 : 0; r.ra = (1 - s01(cal, 5.5, 10)) * (1 - 0.8 * frz);
    lakePx(S, r); if (w[2] + sto > 0.05) crests(S, clamp(w[2] * 0.7 + sto * 1.1, 0, 1.1), q.wh, q.rn, t);
    if (cal > 3.1 && cal < 5.4) { u = cal - 3.1; for (i = 0; i < 26; i++) { a = 14 + 16 * hsh(i * 3.3); x = 103 + (hsh(i * 1.9) - 0.62) * 30 * u; y = MB + 1 - a * u + 17 * u * u; if (y < MB + 1) { px(x, y, q.wh, 1); if (i % 3 === 0) px(x, y + 1, q.rn, 1); } } }
    if (cal > 3.6 && cal < 40 && frz < 0.5) for (i = 0; i < 3; i++) { u = cal - 3.6; j = MT.max(0, [6, 4, 3][i] - u / 6.5 | 0); x = MT.round(98 - i * 5 - (1 - MT.exp(-u * 0.12)) * (18 + i * 11)); y = MB + 3 + i * 3 + (MT.sin(t * 1.6 + i * 2) > 0.3 ? 1 : 0); if (j > 1) { hl(x, y, j, L[8], 1); if (j > 3) hl(x + 1, y - 1, j - 2, L[9], 1); hl(x, y + 1, j, L[6], 0.8); } }
    ringsPx(S, dt, r.wc, 0.8);
    i = MT.floor(t / 3.1); if (frz < 0.2 && !(sc > 4 && sc < 9) && sc !== 11 && sc !== 2 && i !== MT.floor((t - dt) / 3.1)) ringAt(S, 24 + hsh(i) * 60, 46 + hsh(i * 2.3) * 10);
    if (fog > 0.02) { for (y = 0; y < H; y++) S.al[y] = fog * (y < 14 ? 0 : y < 32 ? 0.08 + (y - 14) * 0.02 : y < 48 ? 0.78 - (y - 32) * 0.014 : 0.42 - (y - 48) * 0.012) * (1 - 0.35 * open); mistPx(S.oc, va, S.al, -t * 4 | 0); }
    /* the slope and its lilies */
    r = S.sc2; r.gl = gr; r.gd = mix(gr, wt, 0.7); r.lt = mix(gr, cl, 0.22); r.dp = mix(gr, wt, 0.32); r.rim = mix(gr, M3('#ffffff', '#ffc890', '#90e8ff'), 0.42 * sh + 0.1); r.w1 = S.capn; r.w2 = mix(S.capn, wt, 0.25); r.s1 = mix(S.capn, gr, 0.3); r.s2 = mix(wt, gr, 0.4);
    slopePx(S, r); r.st = mix(mix(M3('#48b088', '#64807c', '#38a09c'), gr, 0.25), cm, 0.15 * MT.min(1, ov)); r.sd = mix(r.st, M3('#2c6c90', '#302c5c', '#102c60'), 0.5); r.lb = mix(gr, cm, 0.5); r.lm = 0.86 * D + 0.72 * U + 0.62 * N - 0.12 * MT.min(1, ov); r.gw = 0.16 * D + 0.6 * U + 0.8 * N; r.droop = pour + slu;
    /* the light runs up the slope about once in nine seconds */
    var wv = (t % 9) / 5 * 90 + 50; if (snow < 0.6) for (i = 0; i < S.moss.length; i++) { q = S.moss[i]; a = MT.max(0, 1 - MT.abs(q[0] - wv) / 16) * (1 - snow); px(q[0], q[1], mix(LC[q[2]][1], '#ffffff', 0.3 * a), (0.35 + 0.25 * N + 0.6 * a) * (1 - snow)); }
    for (i = 0; i < LIL.length; i++) { q = LIL[i]; a = clamp(val(OP, w) + q[5] * 0.6 - 0.1 - 0.62 * S.shd[q[0]] * (w[1] > 0.3 ? 1 : 0) + 0.34 * MT.max(0, 1 - MT.abs(q[0] - wv) / 18) * (late && snow < 0.3 && pour < 0.3 && hail < 0.3 ? 1 : 0) - 0.12 * MT.sin(t * 0.4 + i * 2.4), 0, 1); S.op[i] += clamp(a - S.op[i], -0.45 * dt, 0.45 * dt); a = MT.max(0, 1 - MT.abs(q[0] - wv) / 20); a = 0.3 + 0.7 * a; a *= 0.25 + 0.75 * S.op[i]; if (el > 0.1) a = MT.min(1, a + el * 0.4 * pulse); S.lv[i] = a; lily(S, i, r, t, wi); }
    if (fog > 0.02) { for (y = 0; y < H; y++) S.al[y] = fog * (y < 40 ? 0 : 0.4 * MT.sin((y - 40) / 24 * PI)); mistPx(S.od, mix(va, cl, 0.3), S.al, -t * 7 | 0); }
    if (first && NP[sc]) { for (i = 0; i < NPT; i++) { spawn(S, i, sc, true); if (S.pk[i] >= 0 && S.pk[i] !== 7) S.py[i] = -10 + MT.random() * (S.pg[i] + 8); } for (i = 0; i < 90; i++) fallTick(S, 0.05, sc); }
    fallTick(S, dt, sc); if (S.live) fallPx(S, S.fc);
    calm(S);
  }
});
