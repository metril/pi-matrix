/* Pulsar: a forest of glass on a mossy planet, round a dark glassy pool. Nobody lives here. A tiny brilliant star turns two soft beams round the sky;
   once in 18 s one of them walks over the valley from left to right, every glass stalk it touches fills with light and goes on ringing, and rings of
   its colour run out over the pool. While the beam is away the forest answers by itself, one colour after another.
   Fixed: near stalks on the left bank, a cluster on an islet, tall ones close by on the right, thinner ones all over the valley, far spires, pool,
   a small unmanned observatory on its knoll. Day light comes from an ordinary second sun, which sets in the valley. */
var HZ = 36, SX = 90, SY = 10, HALF = 18; /* horizon; star; seconds of one sweep */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
/* sky top, middle, low | moss light, deep | cloud light, dark | far land ; day / dusk / night */
var PAL = [
  ['28a4cc 8ce0dc fff8d0 c4a8f0 8c6cd0 ffffff c8e0ec 84c8d0', '0c3c68 3c989c ffe07c a480c4 503c8c ffe0a0 6c8ca4 2c7088', '0a0c3c 28207c 6444b4 6c60c0 382f80 7c78d0 2c2870 383488'],
  ['3898f0 9cd8fc fff0dc b8acf4 7c74d0 ffffff b0c8ec 88bce4', '2c2c80 b86ca0 ffb870 b484bc 5c3c88 ffc498 7c5494 744c90', '0e1650 303c90 7478d0 7c80d0 404094 a8b0ec 3c4090 444c9c'],
  ['4cb8e0 d0f0d4 ffe8a0 d4ace4 a074c8 ffffff e8e0c8 a0d0bc', '4c1c50 cc4c58 ffa850 b46c94 602c6c ffb080 8c4068 843c60', '0c2450 20587f 64a4b8 6484c0 344c90 90c0d0 2c5078 305888'],
  ['b0b8c4 c8d0d4 ececdc b4a8cc 887ca8 e4e8e8 a4acbc a0acbc', '4c5070 8c8494 e8bc9c 9080a0 584c70 bcaaa8 5c607c 645f7c', '242c54 404c78 7088ac 6c78a8 404478 6c78a4 303864 3c4878'],
  ['d0dce4 e4ecf0 f8f8f0 d4cce8 aca0c8 f8fcfc c4d0dc c8d4e0', '70648c b08c9c f4c4a4 b898b4 78608c ecc4b0 90789c a08498', '2c3c74 4868a4 8cb8dc 7c90c8 4858a0 98bce4 485ca4 5470ac'],
  ['a070b8 c89ccc f4d0e0 a08cd8 6854ac e4c0e0 9068b0 a488c4', '543070 985c90 f4a490 8060a4 44306c b880a0 583a74 644484', '2c1c58 50388c 9870c0 6c58ac 3a2c70 7c5cac 342464 443480'],
  ['2c7c8c 5ca8a8 a8dcc8 7c98c8 4c689c 78b8b8 307888 54949c', '143c50 2c6c74 8cc0a4 5474a0 2c4c74 509090 1c4c5c 306474', '0e2c4c 205474 5494b0 4c70a4 284278 3c7094 143a58 205070'],
  ['2c88e8 88ccfc f0fcff ccd8f8 909cd8 ffffff b0d0f4 90bce8', '1c4c94 64a4cc ffecc0 acb8e0 586cb0 f0e4d0 6084b4 648cb8', '0e2874 3064b4 8cc4f0 94ace8 4c64b4 a4c8f0 3058a0 3c68b0'],
  ['889094 a8b0b0 ccd0c8 acacb8 787890 b4bcbc 747f8c 8c98a4', '484854 747078 c8a488 88808a 504c60 8c848c 4c4c5c 605e70', '242c42 40505f 788c98 70808f 404c66 607080 303c50 40506a'],
  ['a8b8e8 d4dcf8 fcf4fc f0ecfc bcb8e4 f4f4fc c0c8ec b4bce4', '5c4c94 b088bc ffccbc e0c8e4 9080bc e8c4d8 8470b0 947cbc', '20286c 4050a4 90a0e0 b0b4ec 686cbc 8894d8 40489a 505cac'],
  ['5474e0 a0b8f4 ffe8b0 d0ace0 9474bc f0e4f0 7068b4 9ca8d8', '301c5c 8c3c78 ff9464 ac7098 5c3474 e08c88 4c2c64 703c6c', '0e0a38 2c206c 6444a0 6c58ac 342c74 6450a0 1c1850 383074'],
  ['485470 788898 e4ecb0 8484a4 505074 606c84 344060 54647c', '303048 784c6c ff9c78 706088 3c3858 5c5470 282842 54406c', '18204c 344e74 88bcbc 4c5488 2c3464 344470 141c44 2a3c64']
].map(function (r) { return r.map(function (s) { return s.split(' ').map(function (h) { return C('#' + h).slice(); }); }); });
var OV = [0, 0, 0, 0.96, 0.5, 1, 1, 0.12, 1, 0.92, 0, 0], SV = [1, 1, 1, 0, 0, 0, 0, 0.9, 0, 0, 0, 0], STV = [1, 0.55, 0.7, 0, 0, 0, 0, 0.6, 0, 0, 0.75, 0], NP = [0, 0, 0, 0, 0, 100, 190, 42, 72, 84, 0, 116];
var PV = [1, 1, 1, 0, 0.25, 0, 0, 1, 0, 0, 1, 0]; /* is the star itself to be seen */
var AIR = [[0.3, 0.3, 0.28, 0.24, 0.62, 0.26, 0.26, 0.24, 0.22, 0.3, 0.2, 0.34], [0.34, 0.34, 0.32, 0.28, 0.62, 0.34, 0.32, 0.36, 0.3, 0.36, 0.32, 0.4], [0.42, 0.4, 0.4, 0.34, 0.66, 0.4, 0.38, 0.42, 0.36, 0.42, 0.36, 0.42]]; /* how well the air shows the beam */
/* ---------- the charged dust cloud: a soft thin drift, lit along its upper right ---------- */
var TW = 58, THH = 27, TX0 = 34, FXP = [[36, 8], [22, 15], [38, 15], [25, 9], [41, 7]];
var TCOL = [null, ['#5c5ca8', '#40286c', '#1c1850'], ['#8084c8', '#74427f', '#343080'], ['#a8b0e4', '#b05c8c', '#4c48a0'], ['#dcdffa', '#f09484', '#7470cc'], ['#fffcf4', '#ffd4a4', '#a8a4f0'], ['#fffbe8', '#fff0d0', '#e4e8ff']].map(function (r) { return r && r.map(function (h) { return C(h).slice(); }); });
/* fair-weather clouds: flat base, stepped top; [from, to, top, base] */
var CU = [
  { w: 46, s: [[0, 6, 9, 11], [5, 12, 7, 12], [10, 15, 5, 12], [15, 20, 2, 12], [20, 28, 0, 12], [28, 31, 3, 12], [31, 38, 4, 12], [37, 45, 9, 12]] },
  { w: 30, s: [[0, 8, 5, 8], [7, 12, 3, 8], [12, 17, 1, 8], [17, 22, 4, 8], [21, 29, 6, 8]] },
  { w: 36, s: [[0, 9, 7, 9], [8, 13, 5, 10], [13, 18, 6, 10], [18, 26, 2, 10], [25, 30, 4, 10], [29, 35, 8, 10]] }
];
function mkCu(q, n, seed) {
  var h = 13, m = new Uint8Array(q.w * h), x, y, i, s, u, v, e;
  for (i = 0; i < q.s.length; i++) { s = q.s[i]; for (x = s[0]; x <= s[1]; x++) for (y = s[2] + ((x === s[0] || x === s[1]) ? 1 : 0) + (hsh(x * 0.41 + seed) > 0.7 ? 1 : 0); y <= s[3]; y++) if (x < q.w) {
    u = y - s[2]; v = n[((y * 5 + seed) & 63) * 256 + ((x * 4 + seed * 9) & 255)] * 3; e = s[1] - x; m[y * q.w + x] = y >= s[3] - 1 + (v > 1.6 ? 1 : 0) ? 3 : u + e * 0.25 < 2.6 + v ? 1 : u + e * 0.5 > 6.5 + v ? 3 : 2; } }
  return { w: q.w, h: h, m: m };
}
/* the glass: [x, foot y, mouth y, half width, colour, lean at the top, how limp, slant of the mouth]; colours: 0 amber 1 rose 2 aqua 3 violet 4 mint */
var RD = [
  /* 0-20: thin ones all over the valley */
  [2, 45, 27, 1.5, 0, -1, 1, 0.5], [14, 45, 25, 1.6, 2, -0.8, 1.1, 0.5], [19, 44, 29, 1.3, 4, 1.4, 1, 0.5], [26, 45, 22, 1.7, 1, 0.8, 1.2, -0.5], [35, 45, 24, 1.5, 3, 0.4, 1.1, 0.5], [41, 44, 27, 1.5, 0, 1.6, 1, -0.5], [46, 44, 31, 1.3, 2, -0.6, 0.9, 0.5], [50, 43, 29, 1.2, 1, 1.2, 0.9, -0.5], [54, 43, 34, 1.1, 4, 0.8, 0.7, 0.5], [59, 42, 35, 0.9, 3, -0.6, 0.6, 0.5],
  [69, 43, 36, 1, 2, 0.6, 0.6, 0.5], [73, 42, 35, 0.9, 0, -0.5, 0.6, 0.5], [79, 43, 34, 1.1, 1, 0.8, 0.7, -0.5], [83, 43, 37, 0.9, 4, 0.8, 0.5, 0.5], [88, 44, 37, 1, 3, -0.5, 0.5, 0.5], [104, 43, 31, 1.2, 2, 0.8, 0.8, 0.5], [108, 44, 34, 1.2, 4, 0.9, 0.7, 0.5], [113, 44, 25, 1.4, 1, -0.6, 1, -0.5], [122, 45, 23, 1.6, 0, 0.8, 1.1, 0.5], [126, 44, 28, 1.3, 3, 0.6, 1, -0.5], [98, 43, 36, 0.9, 0, 0.5, 0.5, 0.5],
  /* 21-26: near ones on the left bank */
  [36, 49, 28, 2.4, 4, 3, 1, 0.45], [29, 50, 34, 2.4, 0, 3.4, 0.9, 0.4], [12, 51, 32, 2.8, 1, 3.6, 0.9, -0.4], [21, 51, 20, 3.4, 3, -2.6, 1.2, 0.42], [43, 48, 37, 1.9, 2, 3.4, 0.8, 0.45], [5, 52, 21, 3.7, 2, -2, 1.2, 0.42],
  /* 27-29: the islet */
  [70, 53, 41, 2, 1, -1.4, 0.7, -0.45], [82, 53, 43, 1.8, 0, 1.8, 0.6, 0.45], [76, 54, 35, 2.5, 2, 0.8, 0.8, 0.42],
  /* 30-33: close by on the right */
  [101, 60, 44, 2.2, 2, -2, 0.7, -0.45], [126, 64, 29, 3.4, 4, 2, 1, 0.4], [110, 62, 24, 3.6, 0, -1.2, 0.35, -0.4], [118, 66, 15, 4.6, 1, 1.6, 1.2, 0.4]];
var NMID = 21, NLEFT = 27, NISLE = 30, NRD = RD.length, RCOL = [['#ffb03c', '#ffec98', '#ec7450'], ['#f45890', '#ffc0d8', '#a42c78'], ['#20b0e4', '#a4f4ff', '#1468b0'], ['#8858e8', '#d8bcff', '#5030a8'], ['#38cc90', '#bcffd8', '#187c80']].map(function (r) { return r.map(function (h) { return C(h).slice(); }); });
/* across a stalk, left to right: how much goes to the light, to white, to the deep colour, and how much of the picture behind shows through */
var PA = [0.55, 0.42, 0.05, 0, 0, 0.22, 0, 0], PW = [0.14, 0.3, 0, 0, 0, 0.12, 0, 0.1], PE = [0, 0, 0.14, 0.3, 0.2, 0, 0.6, 0.8], PG = [0.1, 0.1, 0.42, 0.56, 0.46, 0.2, 0.3, 0.1];
var FARR = [];
(function () { var i, x, y; for (i = 0; i < 46; i++) { x = 38 + hsh(i * 2.7 + 3) * 88; y = 37 + (i / 46) * 6; FARR.push([x | 0, y | 0, 2 + (y - 36) * 0.55 + hsh(i * 5.1) * 2.4 | 0, i * 3 % 5]); } })();
var SPIRE = [[49, 29, 2], [54, 31, 1], [66, 27, 2], [72, 31, 1], [79, 29, 1]]; /* far off: the oldest and tallest of all */
function build(S) {
  var x, y, i, q, r, v, u, d, a;
  S.star = mkStars(64, 34, 31); S.nz = tile(47, 9, 8); S.oc = [tile(29, 2, 7), tile(71, 3, 5), tile(93, 2, 10)]; S.gn = tile(58, 6, 10); S.cu = CU.map(function (q, n) { return mkCu(q, S.nz, n * 11 + 5); });
  S.bm = new Float32Array(W * H); S.bg = new Uint8Array(W * H * 3);
  S.fc = new Uint8Array(W * H); [[0, 31, 40, 1], [36, 31, 57, 1], [42, 29, 52, 1], [64, 32, 90, 1], [72, 30, 84, 1], [96, 31, 127, 1], [0, 34, 34, 2], [38, 34, 63, 2], [56, 33, 61, 2], [68, 34, 127, 2]].forEach(function (q) { for (x = q[0]; x <= q[2]; x++) for (y = q[1] + (x < q[0] + 2 || x > q[2] - 2 ? 1 : 0); y < 39; y++) S.fc[y * W + x] = y === q[1] ? 3 : q[3]; });
  /* lines of the land: where moss begins (with the knoll), the far shore, the near bank */
  S.gy = new Float32Array(W); S.sh0 = new Float32Array(W); S.nb = new Float32Array(W); S.sy = new Int16Array(W);
  for (x = 0; x < W; x++) { u = clamp(1 - MT.abs(x - 94) / 15, 0, 1); S.gy[x] = HZ + 0.8 + 0.8 * MT.sin(x * 0.07 + 0.6) - 4 * smooth01(u, 0, 0.75);
    S.sh0[x] = 44.6 + 7.6 * smooth01(46 - x, 0, 22) + 1.6 * smooth01(x, 96, 124) + 0.7 * MT.sin(x * 0.21) + 0.5 * MT.sin(x * 0.53 + 1); S.nb[x] = 64.5 - 6 * smooth01(x, 94, 114) + 0.8 * MT.sin(x * 0.3) + (x < 92 ? 9 : 0); }
  S.mp = new Uint8Array(W * 28); S.so = new Float32Array(W * 28); S.gp = new Float32Array(W * 28);
  for (y = 0; y < 28; y++) for (x = 0; x < W; x++) { i = y * W + x; v = S.gn[(((y * 4) & 63) << 8) + ((x * (y < 9 ? 3 : 2)) & 255)]; S.gp[i] = v; S.mp[i] = v > 0.66 ? 1 : v < 0.33 ? 2 : 0; S.so[i] = S.gn[(((y * 5) & 63) << 8) + ((x * 2) & 255)] * 0.75 + S.nz[((y * 3) & 63) * 256 + x] * 0.25; }
  S.isl = []; for (y = 50; y < 56; y++) for (x = 62; x < 91; x++) { u = (x - 76) / [5, 8.5, 11.5, 13, 13.5, 11][y - 50]; if (MT.abs(u) + 0.3 * hsh(x * 1.7 + y * 9) < 1) S.isl.push([x, y]); }
  S.zn = new Float32Array(W * H); for (y = 0; y < H; y++) for (x = 0; x < W; x++) S.zn[y * W + x] = 1 - 0.5 * clamp((78 - x) / 20, 0, 1) * clamp((26 - y) / 9, 0, 1); /* the clock's corner stays calm, without an edge */
  /* the star's old shell: torn arcs of thin gas round it, teal inside, rose outside */
  S.sh = []; for (y = 0; y < HZ + 1; y++) for (x = 36; x < W; x++) { u = (x - SX) / 1.35; v = (y - SY); d = MT.sqrt(u * u + v * v); r = MT.atan2(v, u); q = S.oc[1][((MT.floor(d * 1.6) & 63) << 8) + ((MT.floor(r * 40.7) + 512) & 255)]; i = S.nz[((y * 3) & 63) * 256 + ((x * 2) & 255)];
    a = MT.max(0, 1 - MT.abs(d - 18 - q * 5) / 4.5) * (0.35 + 0.9 * q); v = MT.max(0, 1 - MT.abs(d - 26 - q * 5) / 5) * (0.3 + 0.9 * (1 - q)); u = MT.max(0, 1 - d / 26) * 0.3; if (a + v + u < 0.06) continue; r = MT.min(0.72, (a * 0.62 + v * 0.62 + u) * (0.7 + 0.5 * i)); q = a / (a + v + 0.001); S.sh.push([(y * W + x) * 3, r, 200 + (70 - 200) * q, 88 + (210 - 88) * q, 196 + (214 - 196) * q]); }
}
function skyPx(sk) { var y, x, p = 0, r, g, b, F = fb; for (y = 0; y < HZ + 3; y++) { r = sk[y * 3]; g = sk[y * 3 + 1]; b = sk[y * 3 + 2]; for (x = 0; x < W; x++, p += 3) { F[p] = r; F[p + 1] = g; F[p + 2] = b; } } }
function beamPx(bm, bx, by) { var x, y, p = 0, dx, dy, u, d, w; for (y = 0; y < H; y++) { dy = y - SY; for (x = 0; x < W; x++, p++) { dx = x - SX; u = dx * bx + dy * by; if (u < 0) u = -u; d = dx * by - dy * bx; w = 2.4 + u * 0.21; d = d / w; d = 1 - d * d; bm[p] = d > 0 ? d * d * (u < 7 ? u / 7 : 1) : 0; } } }
function airPx(bm, c, a, top, y1, zn) { var x, y, p, i, q, k, F = fb, r = c[0], g = c[1], b = c[2]; for (y = 0; y < y1; y++) { k = a * (top > 0 ? clamp((y - 13) / 15, 1 - top, 1) : 1) * (y > 36 ? 1 - (y - 36) * 0.03 : 1); p = y * W; for (x = 0; x < W; x++, p++) { q = bm[p]; if (q < 0.004) continue; q *= k; if (y < 26 && x < 78) q *= zn[p]; i = p * 3; F[i] += (r - F[i]) * q; F[i + 1] += (g - F[i + 1]) * q; F[i + 2] += (b - F[i + 2]) * q; } } }
/* smooth overcast: long uneven streaks; the three patterns flow into one another */
function overPx(T, w0, w1, w2, lv, off, ov) {
  var x, y, p = 0, j, q, a, F = fb, A = T[0], B = T[1], E = T[2];
  for (y = 0; y < HZ; y++) for (x = 0; x < W; x++, p += 3) { j = (y << 8) + ((x + off) & 255); q = A[j] * w0 + B[j] * w1 + E[j] * w2; q = lv[q < 0.32 ? 0 : q < 0.44 ? 1 : q < 0.56 ? 2 : q < 0.7 ? 3 : 4]; a = ov * (y > 24 ? 1 - (y - 24) / 18 : 1); F[p] += (q[0] - F[p]) * a; F[p + 1] += (q[1] - F[p + 1]) * a; F[p + 2] += (q[2] - F[p + 2]) * a; }
}
/* the storm: one heavy mass, lowest on the left, torn along its lower edge; under it a low ragged strip of light */
function massPx(T, N, c, up, off, fl) {
  var x, y, e, j, q, F = fb, i, t;
  for (x = 0; x < W; x++) { q = x + off; e = 32 - 3.5 * smooth01(x, 30, 116) + (T[(23 << 8) + (q & 255)] - 0.5) * 7 + 2.6 * hsh((q >> 3) % 97) + 1.7 * hsh((q >> 1) % 89 + 7) - 46 * (1 - smooth01(up * 1.7 - (127 - x) * 0.0055, 0, 1)); e = MT.min(36, e);
    for (y = 0; y < e; y++) { var a = e - y < 1 ? e - y : 1; j = ((y * 2 & 63) << 8) + ((x + off + (y >> 1)) & 255); q = T[j] * 0.7 + N[((y * 2 + 9) & 63) * 256 + ((x + off) & 255)] * 0.3; t = e - y < 1.6 ? 4 : e - y < 4 ? 0 : q < 0.36 ? 0 : q < 0.48 ? 1 : q < 0.62 ? 2 : 3; q = c[t]; i = (y * W + x) * 3; F[i] += (q[0] + fl - F[i]) * a; F[i + 1] += (q[1] + fl - F[i + 1]) * a; F[i + 2] += (q[2] + fl - F[i + 2]) * a; } }
}
function farPx(S, c1, c2, c3) { var x, y, i, m, q, F = fb; for (y = 28; y < 39; y++) for (x = 0; x < W; x++) { m = S.fc[y * W + x]; if (!m) continue; q = m === 1 ? c1 : m === 2 ? c2 : c3; i = (y * W + x) * 3; F[i] = q[0]; F[i + 1] = q[1]; F[i + 2] = q[2]; } }
/* mist in long torn layers; a(y) is its strength per row */
function mistPx(T, col, al, y0, y1, off, bm, bk) {
  var x, y, i, a, n, F = fb, c0 = col[0], c1 = col[1], c2 = col[2]; for (y = y0; y < y1; y++) { if (al[y] < 0.01) continue; for (x = 0; x < W; x++) { n = T[(((y * 2) & 63) << 8) + ((x + off + y) & 255)]; a = al[y] * (n > 0.6 ? 1.1 : n > 0.4 ? 0.92 : 0.7); if (a > 1) a = 1; i = (y * W + x) * 3; n = bm[y * W + x] * bk; F[i] += (MT.min(255, c0 + n) - F[i]) * a; F[i + 1] += (MT.min(255, c1 + n) - F[i + 1]) * a; F[i + 2] += (MT.min(255, c2 + n) - F[i + 2]) * a; } }
}
/* moss: three tones by depth, cloud shadow, snow, balls of ice, and the beam on all of it */
function groundPx(S, c, patch) { for (var y = 31; y < H; y++) groundRow(S, c, patch, y); }
function groundRow(S, c, patch, y) {
  var x, i, p, q, F = fb, SO = S.so, M = S.mp, BM = S.bm, gy = S.gy, sy = S.sy, nb = S.nb, sn = c.snow, sl = c.slu, hc = c.hail, sh = c.sh, a, bc = c.bc, bs = c.bs, r, g, l, b, k, s0 = c.s0, wh = c.wh, hs = c.hs;
  for (x = 0; x < W; x++) {
    if (y < gy[x] || y >= sy[x] && y < nb[x]) continue; p = (y - 31 < 28 ? y - 31 : y - 36) * W + x; if (p >= 3584) p -= 640; i = (y * W + x) * 3; k = y >= nb[x] ? 0.42 : (y - gy[x]) * 0.045; b = sh > 0.02 ? patch(x, y) * sh : 0;
    q = M[p] === 1 ? c.lt : M[p] === 2 ? c.dp : c.gl; r = q[0] + (c.gd[0] - q[0]) * k; g = q[1] + (c.gd[1] - q[1]) * k; l = q[2] + (c.gd[2] - q[2]) * k; a = SO[p];
    if (sl > 0.02 && a < sl * 0.6) { q = a < sl * 0.42 ? c.s1 : c.s2; r = q[0]; g = q[1]; l = q[2]; }
    if (hc > 0.02 && a < hc * 0.62) { if (hc) { q = S.ht[(x * 13 + y * 77) & 1023] > 0.42 ? wh : hs; r = q[0]; g = q[1]; l = q[2]; } }
    if (sn > 0.01 && a < sn * 1.2 - 0.06) { q = M[p] === 2 ? c.w2 : c.w1; r = q[0]; g = q[1]; l = q[2]; }
    if (y - sy[x] === -1 && sn < 0.5) { r *= 0.86; g *= 0.86; l *= 0.94; }
    if (b > 0.01) { a = 1 - 0.34 * b * s0; r *= a; g *= 1 - 0.3 * b * s0; l *= 1 - 0.14 * b * s0; }
    a = BM[y * W + x]; if (a > 0.004) { a *= bs; r += (bc[0] - r) * a; g += (bc[1] - g) * a; l += (bc[2] - l) * a; }
    F[i] = r; F[i + 1] = g; F[i + 2] = l;
  }
}
/* the pool: a dark glass in which the whole valley stands on its head; wind breaks it into bands, frost closes it */
function poolPx(S, c) { for (var y = 41; y < H; y++) poolRow(S, c, y); }
function poolRow(S, c, y) {
  var x, i, j, d, F = fb, sy = S.sy, nb = S.nb, N = S.nz, G = S.gn, BM = S.bm, SO = S.so, am = c.amp, wv = c.wv, o = c.off + S.ht[y * 9] | 0, w0 = c.w[0], w1 = c.w[1], w2 = c.w[2], l0 = c.lt[0], l1 = c.lt[1], l2 = c.lt[2], bc = c.bc, bs = c.bs, ice = c.ice, sl = c.slu, r, g, b, k, q, X, a, m, dx, n, y0;
  dx = am * (MT.sin(y * 1.9 - c.t * 1.7) + 0.7 * MT.sin(y * 0.83 + c.t * 1.1)); 
    for (x = 0; x < W; x++) {
      y0 = sy[x]; if (y < y0 || y >= nb[x]) continue; d = y - y0; X = x + MT.round(dx * (0.4 + d * 0.09)); X = X < 0 ? -X : X > 127 ? 254 - X : X; m = y0 - 1 - d * 2; if (m < 1) m = 1; j = (m * W + X) * 3; i = (y * W + x) * 3;
      k = (c.rf - d * 0.011) * (y > 51 && x < 60 ? 1 - 0.3 * MT.min(1, (y - 51) / 5) * MT.min(1, (60 - x) / 12) : 1); n = X > 0 ? 3 : 0; r = (F[j - n] + F[j - 381]) * 0.5 * k + w0 * (1 - k); g = (F[j + 1 - n] + F[j - 380]) * 0.5 * k + w1 * (1 - k); b = (F[j + 2 - n] + F[j - 379]) * 0.5 * k + w2 * (1 - k);
      if (wv > 0.02) { q = N[(((y * 5) & 63) << 8) + ((x + o + y * 3) & 255)]; if (q > 0.5) { a = (q - 0.5) * 3.2 * wv; if (a > 0.6) a = 0.6; r += (l0 - r) * a; g += (l1 - g) * a; b += (l2 - b) * a; } else if (q < 0.34) { a = 1 - 0.3 * wv; r *= a; g *= a; b *= 1 - 0.16 * wv; } }
      if (d === 0) { r += (l0 - r) * 0.3; g += (l1 - g) * 0.3; b += (l2 - b) * 0.3; }
      if (ice > 0.01 || sl > 0.01) { a = SO[(y - 36 < 28 ? y - 36 : 27) * W + x]; n = y > 53 && x < 56 ? 0.06 : 0;
        if (ice > 0.01) { q = ice * 0.62 + n - a; if (q > 0) { q = q > 0.07 ? 0.92 : 0.5; r += (c.i1[0] - r) * q; g += (c.i1[1] - g) * q; b += (c.i1[2] - b) * q; } else { q = ice * 0.16; r += (l0 - r) * q; g += (l1 - g) * q; b += (l2 - b) * q; } }
        if (sl > 0.01) { a = G[(((y * 6) & 63) << 8) + ((x * 2 + (o >> 1)) & 255)]; q = sl * 0.46 - a; if (q > 0) { X = q > 0.06 ? c.s1 : c.s2; r = X[0]; g = X[1]; b = X[2]; } } }
      a = BM[y * W + x]; if (a > 0.004) { a *= bs; r += (bc[0] - r) * a; g += (bc[1] - g) * a; b += (bc[2] - b) * a; }
      F[i] = r > 255 ? 255 : r; F[i + 1] = g > 255 ? 255 : g; F[i + 2] = b > 255 ? 255 : b;
    }
}
/* one hollow stalk of glass with smooth edges: rim lights, the picture behind turned round inside it, joints, an open mouth cut at a slant.
   It bends as a whole curve, fills with rain or ice, wears frost, and glows while it rings. mir: as seen upside down in the pool.
   TB: the resting colour of its eight bands, worked out once a frame; EZ: how round it is at each band */
var TB = new Float64Array(24), EZ = [0.48, 0.78, 0.93, 0.99, 0.99, 0.93, 0.78, 0.48];
function bands(q, c, li, hz) {
  var K = RCOL[q[4]], B = K[0], A = K[1], E = K[2], z, i, k, v, m = c.m * (0.94 + 0.12 * li) + c.sl, left = q[0] < 62, wi = c.wi * (0.35 + 0.65 * li);
  for (z = 0; z < 8; z++) for (i = 0; i < 3; i++) { v = B[i] + (A[i] - B[i]) * PA[z]; v += (E[i] - v) * PE[z]; v = v * m + c.a[i]; v += (255 - v) * PW[z] * (0.5 + 0.5 * li); k = left ? z > 5 : z < 2; if (k) v += (c.wc[i] - v) * wi; v += (c.hc[i] - v) * hz; TB[z * 3 + i] = v; }
}
function stalk(S, n, c, mir) {
  var q = RD[n], b = q[1], t = q[2], h = b - t, big = q[3] > 1.85, mh = big ? q[3] * 0.44 : 0.3, sl = q[7] * q[3], R = S.R[n], hz = n < NMID ? c.hz : c.hz * 0.3, y, u, cx, w, a, ys, op = big ? 1 : 0.94, y0 = MT.floor(t - mh - MT.abs(sl)), d = S.bd[n], j1 = b - h * 0.3, j2 = b - h * 0.68, y1 = t + mh + MT.abs(sl) + 1, B = RCOL[q[4]][0], bu = (S.clk * 0.06 + S.h2[n]) % 1 * (h * 1.1 + 8) - 4, k, g;
  bands(q, c, S.li[n], hz);
  for (y = y0 < 0 ? 0 : y0; y <= b; y++) {
    if (mir && (b - y & 1)) continue; u = (b - y) / h; cx = q[0] + q[5] * (u * u * 0.8 + u * 0.2) + d * u * u * (1.1 - 0.1 * u); w = q[3] * (0.84 + 0.49 * u * (1.05 - u)); a = 1 - (y - t) / (h * 0.24); if (a > 0) w += q[3] * 0.3 * (a > 1 ? 1 : a * a); g = 0; if (big) { a = MT.min(MT.abs(y - j1), MT.abs(y - j2)); if (a < 1.6) w += (1.6 - a) * 0.34; if (a < 2.5) g = 1; }
    ys = y; if (mir) { ys = b + ((b - y) >> 1) + 1; if (ys > 63) break; cx += MT.sin(ys * 1.9 - S.clk * 1.7) * c.shw; op = 0.62 - (ys - b) * 0.03; } if (y < y1) g += 2;
    k = 1 - MT.abs(b - y - bu) / 3.2; a = R > 0.01 ? R * (0.8 + 0.2 * MT.sin((b - y) * 0.5 - S.clk * 3.1 + n)) * (1 - hz) : 1e-9;
    stalkRow(S, q, n, c, cx, w, y, ys, op + 1e-9, g, k > 0 ? k * c.bub : 1e-9, a + 1e-9, mir);
    if (R > 0.08 && !mir && y > t) haloRow(fb, y, cx, w, B, R * c.ln * (1 - 0.35 * u) * (1 - hz), big ? 6 : 3);
  }
}
/* g: 1 near a joint, 2 near the mouth; kb the climbing light, kr the ringing */
function stalkRow(S, q, n, c, cx, w, y, ys, op, g, kb, kr, mir) {
  var F = fb, G = S.bg, T = TB, K = RCOL[q[4]], B = K[0], A = K[1], b = q[1], t = q[2], hw = q[3], h = b - t, big = hw > 1.85, mh = big ? hw * 0.44 : 0.3, sl = q[7] * hw, x0 = MT.max(0, MT.ceil(cx - w - 0.5)), x1 = MT.min(127, MT.floor(cx + w + 0.5)), x, s, cv, e, yc, i, j, z, k, r, v, l, ub = b - y, lv = h * S.lv2[n] * 0.92, wat = lv > 0.3 && ub < lv, hl = h * c.hl * (0.35 + 0.5 * S.h1[n]), fr = c.fr, wt = c.wt, wh = c.wh, hs = c.hs, iw = 1 / w, pg = big ? 0.5 : 0.55;
  for (x = x0; x <= x1; x++) {
    cv = x > cx ? w + 0.5 - x + cx : w + 0.5 + x - cx; if (cv <= 0) continue; if (cv > 1) cv = 1; s = (x - cx) * iw; if (s > 1) s = 1; else if (s < -1) s = -1; z = (s + 1) * 3.999 | 0; e = EZ[z];
    if (g > 1) { e = MT.sqrt(1 - s * s); yc = t + sl * s; k = y - (yc - mh * e) + 0.5; if (k <= 0) continue; if (k < 1) cv *= k; }
    i = z * 3; r = T[i]; v = T[i + 1]; l = T[i + 2];
    if (!mir) { k = PG[z] * pg; j = cx - s * w * 2.7 + 0.5 | 0; j = j < 0 ? 0 : j > 125 ? 125 : j; j = (y * W + j) * 3; if (big) { r += (G[j] + G[j + 6] - r - r) * k; v += (G[j + 1] + G[j + 7] - v - v) * k; l += (G[j + 2] + G[j + 8] - l - l) * k; } else { r += (G[j] - r) * k; v += (G[j + 1] - v) * k; l += (G[j + 2] - l) * k; } }
    if (g > 0) {
      if (g > 1 && y < yc + mh * e - 0.2) { if (big && y >= yc - mh * e * 0.35) { r *= 0.62; v *= 0.62; l *= 0.72; } else { r += (255 - r) * 0.42; v += (255 - v) * 0.42; l += (255 - l) * 0.42; } }
      else if (g & 1 && (MT.abs(y - b + h * 0.3 - mh * e) < 0.5 || MT.abs(y - b + h * 0.68 - mh * e) < 0.5)) { r += (255 - r) * 0.36; v += (255 - v) * 0.36; l += (255 - l) * 0.36; }
    }
    if (wat) { if (ub > lv - 1.1) { r = wt[0]; v = wt[1]; l = wt[2]; } else { k = z > 5 ? 0.3 : q[4] === 0 ? 0.26 : 0.44; r += (wt[0] * 0.8 - r) * k; v += (wt[1] * 0.84 - v) * k; l += (wt[2] - l) * k; } }
    if (hl > 0.3 && ub < hl + e * 1.5 && z > 0 && z < 7) { j = ub >> 1; k = S.ht[(((x - q[0] + 40 + (j & 1)) >> 1) * 37 + j * 113 + n * 7) & 1023]; if (k > 0.62) { r += (wh[0] - r) * 0.95; v += (wh[1] - v) * 0.95; l += (wh[2] - l) * 0.95; } else { k = k > 0.3 ? 0.78 : 0.5; r += (hs[0] - r) * k; v += (hs[1] - v) * k; l += (hs[2] - l) * k; } }
    if (kb > 0.01) { k = kb * e; r += (A[0] - r) * k; v += (A[1] - v) * k; l += (A[2] - l) * k; }
    if (kr > 0.01) { k = kr * (0.62 + 0.34 * e); j = e * e * 0.95; r += (B[0] + 20 + (A[0] - B[0] - 10) * j - r) * k; v += (B[1] + 20 + (A[1] - B[1] - 10) * j - v) * k; l += (B[2] + (A[2] - B[2]) * j - l) * k; }
    if (fr > 0.02 && (y - t < fr * (3 + 4 * S.h2[n]) + (S.ht[(x * 31 + n) & 1023] - 0.5) * 3 * (fr < 0.25 ? fr * 4 : 1) - 0.8 * (1 - fr) - S.h1[n] * (1 - fr) || s > 1.25 - fr * (0.35 + 0.85 * S.nz[((n * 7 & 63) << 8) + ((y * 5) & 255)]))) { r += (c.fc[0] - r) * 0.86; v += (c.fc[1] - v) * 0.86; l += (c.fc[2] - l) * 0.86; }
    cv *= op; i = (ys * W + x) * 3; r = F[i] + (r - F[i]) * cv; v = F[i + 1] + (v - F[i + 1]) * cv; l = F[i + 2] + (l - F[i + 2]) * cv; F[i] = r > 255 ? 255 : r; F[i + 1] = v > 255 ? 255 : v; F[i + 2] = l > 255 ? 255 : l;
  }
}
function haloRow(F, y, cx, w, B, k, n) { var j, a, i, x, x0 = MT.ceil(cx - w - 0.5), x1 = MT.floor(cx + w + 0.5); for (j = 1; j <= n; j++) { a = 1 - j / (n + 1); a *= a * k * 0.6; if (a < 0.01) return; x = x0 - j; if (x >= 0 && x < W) { i = (y * W + x) * 3; F[i] += (B[0] - F[i]) * a; F[i + 1] += (B[1] - F[i + 1]) * a; F[i + 2] += (B[2] - F[i + 2]) * a; } x = x1 + j; if (x >= 0 && x < W) { i = (y * W + x) * 3; F[i] += (B[0] - F[i]) * a; F[i + 1] += (B[1] - F[i + 1]) * a; F[i + 2] += (B[2] - F[i + 2]) * a; } } }
/* snow on the mouth of a stalk: flat below, lopsided, no two alike */
function capPx(S, n, c) {
  var q = RD[n], v = clamp(S.cap[n] * 1.35 - S.h2[n] * 0.35, 0, 1), a = v < 0.3 ? v / 0.3 : 1, k, w = q[3] * 1.12 + 1, cx = q[0] + q[5] + S.bd[n], x, s, h, yc, y, d = S.h1[n] - 0.5; if (v < 0.01) return;
  for (x = MT.ceil(cx - w); x <= MT.floor(cx + w); x++) { s = (x - cx) / w; h = v * (1.6 + q[3] * 0.72) * (1 - MT.pow(MT.abs(s - d * 0.5), 2.4) * 0.8) + (S.ht[(x * 23 + n * 5) & 1023] - 0.5) * 1.1 * v; yc = q[2] + q[7] * q[3] * s; for (y = MT.floor(yc - h); y <= MT.round(yc + 0.4); y++) { k = y + 1 - yc + h; px(x, y, y >= MT.round(yc) || s > 0.6 ? c.w2 : c.w1, k < 1 ? k * a : a); } }
}
var CLUMP = ['.www.', 'wwwwb', '.wbb.', '..b..'];
function clumps(S, dt, c) { var i, n = 0, q, j, k, s; for (i = 0; i < S.cl.length; i++) { q = S.cl[i]; q[4] += dt; q[2] += 46 * dt; q[1] += q[2] * dt; if (q[1] > q[3]) { if (q[5] < 0) q[5] = q[4]; s = (q[4] - q[5]) / 0.7; if (s > 1) continue; for (j = -2; j < 3; j++) px(q[0] + j * (1 + s * 1.6), q[3] - (1 - (s * 2 - 1) * (s * 2 - 1)) * (3 - MT.abs(j)) * 1.1, c.w1, 1 - s * 0.7); } else for (j = 0; j < 4; j++) for (k = 0; k < 5; k++) { s = CLUMP[j].charAt(k); if (s !== '.') px(q[0] + k - 2, q[1] + j - 2, s === 'w' ? c.w1 : c.w2, 1); } S.cl[n++] = q; } S.cl.length = n; }
/* soft pool of colour on moss and water */
function soft(cx, cy, rx, ry, c, a) { var x, y, u, d, i, F = fb, y1 = MT.min(H - 1, cy + ry | 0); if (a < 0.02) return; for (y = MT.max(0, MT.ceil(cy - ry)); y <= y1; y++) { u = (y - cy) / ry; u *= u; for (x = MT.max(0, MT.ceil(cx - rx)); x < W && x <= cx + rx; x++) { d = (x - cx) / rx; d = 1 - u - d * d; if (d <= 0) continue; d *= a; i = (y * W + x) * 3; F[i] += (c[0] - F[i]) * d; F[i + 1] += (c[1] - F[i + 1]) * d; F[i + 2] += (c[2] - F[i + 2]) * d; } } }
/* rings that run out over the water: [x, y, age, life, radius, colour] */
function rings(S, dt, k) {
  var i, n = 0, q, p, x, y, rx, ry, a, d, dy, j, F = fb, c; for (i = 0; i < S.rg.length; i++) { q = S.rg[i]; q[2] += dt; if (q[2] >= q[3]) continue; S.rg[n++] = q; p = q[2] / q[3]; rx = 1 + q[4] * MT.sqrt(p) ; ry = MT.max(0.7, rx * 0.27); a = (1 - p) * k * (q[4] > 6 ? 0.62 : 0.6) * MT.min(1, p * 8); c = q[5]; if (a < 0.02) continue;
    for (y = MT.max(43, MT.floor(q[1] - ry - 1)); y <= q[1] + ry + 1 && y < H; y++) { dy = (y - q[1]) / ry; for (x = MT.max(0, MT.floor(q[0] - rx - 1)); x <= q[0] + rx + 1 && x < W; x++) { if (y < S.sy[x] || y >= S.nb[x]) continue; d = (x - q[0]) / rx; d = MT.sqrt(d * d + dy * dy) - 1; d = 1 - MT.abs(d) * ry * 1.25; if (d <= 0) continue; d *= a; j = (y * W + x) * 3; F[j] += (c[0] - F[j]) * d; F[j + 1] += (c[1] - F[j + 1]) * d; F[j + 2] += (c[2] - F[j + 2]) * d; } } }
  S.rg.length = n;
}
function ring(S, x, y, life, r, c) { if (S.rg.length < 34) S.rg.push([x, y, 1e-9, life, r, c]); }
/* notes of light that rise from ringing mouths */
function notes(S) { var n, q, R, p, t = S.clk, c, x, y; for (n = 4; n < NRD; n++) { R = S.R[n]; if (R < 0.12 || n < NMID && n % 3) continue; q = RD[n]; c = RCOL[q[4]][1]; p = (t * 0.28 + hsh(n)) % 1; x = q[0] + q[5] + S.bd[n] + MT.sin(p * 5 + n) * 1.8; y = q[2] - 2 - p * 9; R = MT.min(1, R * 1.4) * (1 - p) * MT.min(1, p * 6) * (x < 62 && y < 18 ? 0.45 : 1); px(x, y, c, R); if (q[3] > 2.5) { px(x + 1, y, c, R); px(x, y + 1, c, R); px(x + 1, y + 1, c, R); } } }
function rgb3() { return [1e-7, 1e-7, 1e-7]; }
var ZERO = [0, 0, 0];
function weigh(S, sc, dt) {
  var i, q, a = 0, b = 0, v = S.v, g = S.vg, p = S.pr; for (i = 0; i < 12; i++) { q = i === sc ? 1 : -1; v[i] = clamp(v[i] + q * dt / 10, 0, 1); if (S.since > 4) g[i] = clamp(g[i] + q * dt / 12, 0, 1); if (q < 0 || S.since > 3) p[i] = clamp(p[i] + q * dt / (q > 0 ? 9 : 6), 0, 1); S.w[i] = v[i] * v[i] * (3 - 2 * v[i]); S.wg[i] = g[i] * g[i] * (3 - 2 * g[i]); a += S.w[i]; b += S.wg[i]; }
  for (i = 0; i < 12; i++) { S.w[i] /= a || 1; S.wg[i] /= b || 1; }
}
function tone(S, n, w, o) { var r = 1e-7, g = 1e-7, b = 1e-7, i, j, c, m; for (i = 0; i < 12; i++) if (w[i] > 0.001) for (j = 0; j < 3; j++) if (S.dw[j] > 0.001) { c = PAL[i][j][n]; m = w[i] * S.dw[j]; r += c[0] * m; g += c[1] * m; b += c[2] * m; } o[0] = r; o[1] = g; o[2] = b; }
function val(L, w) { var s = 1e-9, i; for (i = 0; i < 12; i++) s += L[i] * w[i]; return s; }
var CY = [4, 15, 21], CS = [-2.8, -2.2, -1.6];
/* fair-weather clouds sail in from the right and leave to the left; none is ever faded */
function clouds(S, sc, dt, first) {
  var i, on = sc === 1, sp; S.cn = 0; if (first && !on) S.cx = [150.5, 190.5, 230.5];
  for (i = 0; i < 3; i++) { if (!on && S.cx[i] >= 128) S.cx[i] = 130 + i * 44; else { sp = -CS[i] + (on ? (S.cx[i] > [54, 100, 128][i] && S.v[1] < 0.98 ? 11 : 0) : 13); S.cx[i] -= sp * dt; if (S.cx[i] < -48) S.cx[i] = on ? 129.5 : 130 + i * 44; } if (S.cx[i] < 128) S.cn++; }
}
function cloudPx(q, x0, y0, c) { var x, y, m, i, X; x0 = MT.round(x0); for (y = 0; y < q.h; y++) for (x = 0; x < q.w; x++) { m = q.m[y * q.w + x]; X = x0 + x; if (!m || X < 0 || X >= W) continue; i = ((y0 + y) * W + X) * 3; m = c[m]; fb[i] = m[0]; fb[i + 1] = m[1]; fb[i + 2] = m[2]; } }
function thunder(S, c, off, fl, n, al) {
  var x, y, u, v, nn, m, e, k, t, i, X, z, a, col, q = FXP[n % 5], lt = c[6], N = S.nz, F = fb;
  for (y = 0; y < THH; y++) for (x = 0; x < TW; x++) { X = TX0 + x + off; if (X >= W) break;
    u = x / TW * 2 - 1; v = y / THH * 2 - 1 + 0.45 * u + (N[(5 << 8) + (x * 2 + 9 & 255)] - 0.5) * 0.7; if (u * u >= 1 || v * v >= 1) continue; e = (1 - u * u) * (1 - v * v);
    nn = N[(((y * 3 + (x >> 2)) & 63) << 8) + ((x + y + 35) & 255)]; m = al * MT.min(0.72, e * (0.25 + 1.15 * nn)); if (m < 0.03) continue;
    t = clamp(2.9 - v * 1.3 + u * 0.6 + (nn - 0.5) * 2.4, 1, 4.99); k = t | 0; t -= k; i = ((y + 1) * W + X) * 3; a = fl > 0.01 ? clamp(1 - MT.sqrt((x - q[0]) * (x - q[0]) * 0.5 + (y - q[1]) * (y - q[1]) * 1.6) / 15, 0, 1) * fl : 0;
    for (z = 0; z < 3; z++) { col = c[k][z] + (c[k + 1][z] - c[k][z]) * t; col += (lt[z] - col) * a; F[i + z] += (col - F[i + z]) * MT.min(0.9, m + a * e * 0.3); } }
}
function shell(S, a) { var i, q, L = S.sh, F = fb, k; for (i = 0; i < L.length; i++) { q = L[i]; k = q[1] * a; F[q[0]] += (q[2] - F[q[0]]) * k; F[q[0] + 1] += (q[3] - F[q[0] + 1]) * k; F[q[0] + 2] += (q[4] - F[q[0] + 2]) * k; } }
/* ---------- the unmanned observatory on its knoll: a hut with a lamp that comes on by itself, and a dish that turns after the beam ---------- */
function obs(S, L, dark, lamp, snow, ice) {
  var m = L.m, a = L.a, i, x, y; function lt(h) { var c = C(h); return [MT.min(255, c[0] * m + a[0]), MT.min(255, c[1] * m + a[1]), MT.min(255, c[2] * m + a[2])]; }
  var wl = lt('#5c88dc'), wd = lt('#4464b4'), rf = lt('#fff0dc'), rd = lt('#f07c5c'), st = lt('#7c88c4'), wn = mix(lt('#38508c'), '#ffd070', lamp * (0.35 + 0.65 * dark));
  rect(85, 28, 9, 6, wl, 1); rect(92, 28, 2, 6, wd, 1); rect(84, 27, 11, 1, rf, 1); rect(86, 24, 4, 3, lt('#ece0d0'), 1); rect(89, 24, 1, 3, lt('#c8b8c0'), 1); rect(85, 23, 6, 1, rd, 1); rect(86, 30, 3, 2, wn, 1); rect(90, 30, 2, 4, rd, 1);
  rect(98, 25, 2, 9, st, 1); rect(97, 32, 4, 2, wd, 1);
  if (snow > 0.05) { for (x = 84; x < 95; x++) if (hsh(x * 1.3) < snow * 1.2) px(x, 26, L.sc, 1); for (x = 85; x < 91; x++) if (hsh(x * 1.9) < snow * 1.2) px(x, 22, L.sc, 1); }
  if (ice > 0.2) for (x = 85; x < 94; x += 2) for (y = 0; y < ice * (1 + 2 * hsh(x)); y++) px(x, 28 + y, '#f0fcff', 0.8);
  dish(S, L, lt, snow);
  if (lamp > 0.05 && dark > 0.05) { glow(87, 30, 7, '#ffc060', 0.42 * lamp * dark); soft(87, 35.5, 7, 1.8, C('#ffc060'), 0.4 * lamp * dark); }
}
function dish(S, L, lt, snow) {
  var yaw = S.yaw * (1 - S.v[11]) - 0.95 * S.v[11], pit = -0.5 + 0.2 * S.v[11], nx = MT.sin(yaw) * MT.cos(pit), ny = MT.sin(pit), nz = MT.cos(yaw) * MT.cos(pit), R = 5.6, cx = 99, cy = 20.5, x, y, k, X, Y, z, q, n, r, g, b, c, pl = [lt('#5c68b0'), lt('#ff8464'), lt('#ffffff'), lt('#dcdcf4'), lt('#a8b0e0')], u, rr;
  for (y = 13; y < 29; y++) for (x = 91; x < 108; x++) { n = 0; r = g = b = 0; for (k = 0; k < 4; k++) { X = x + 0.25 + (k & 1) * 0.5 - cx; Y = y + 0.25 + (k >> 1) * 0.5 - cy; z = -(nx * X + ny * Y) / nz; rr = X * X + Y * Y + z * z; if (rr <= R * R) { u = (-nx * X * 0.9 + Y * 0.75 + 0.4) / R; c = rr > 24 ? pl[1] : snow > 0.3 && Y > 2.2 ? L.sc : u > 0.3 ? pl[2] : u > -0.2 ? pl[3] : pl[4]; } else { q = 1.9; X += nx * q; Y += ny * q; z = -(nx * X + ny * Y) / nz; if (X * X + Y * Y + z * z > 17) continue; c = pl[0]; } n++; r += c[0]; g += c[1]; b += c[2]; }
    if (n) px(x, y, [r / n, g / n, b / n], n / 4); }
  c = lt('#98a0d8'); for (k = 1; k <= 5; k++) px(cx + nx * k, cy + ny * k, c, 0.9); px(cx + nx * 5.6, cy + ny * 5.6, '#ffd058', 1);
}
/* far fields and spires */
function farThings(S, L, hz, hc, fa) {
  var i, q, c, y, R, w, x; for (i = 0; i < SPIRE.length; i++) { q = SPIRE[i]; R = S.FR[FARR.length + i]; c = RCOL[[2, 3, 1, 0, 4][i]][1]; for (y = q[1]; y < 37; y++) { w = y < q[1] + 2 ? q[2] : q[2] + 1; for (x = 0; x < w; x++) px(q[0] + x, y, mix(mix(x === q[2] ? mix(fa, '#3c3c80', 0.24) : fa, hc, hz * 0.85), c, 0.36 * (1 - hz) + 0.06 + R * 0.6), 0.9 * (1 - hz * 0.35) + hz * 0.3 * R); } }
  for (i = 0; i < FARR.length; i++) { q = FARR[i]; if (q[1] - q[2] < S.gy[q[0]] - 5) continue; R = S.FR[i]; c = RCOL[q[3]]; c = mix(mix([c[0][0] * L.m + L.a[0], c[0][1] * L.m + L.a[1], c[0][2] * L.m + L.a[2]], hc, 0.25 + 0.5 * hz), c[1], R * 0.9); for (y = 0; y <= q[2]; y++) px(q[0], q[1] - y, c, y === q[2] ? 0.6 : 0.92); }
}
/* ---------- weather that moves ---------- */
function ground0(S, x) { return x >= 96 ? 58 + hsh(x) * 5 : 46 + hsh(x * 1.7) * 17; }
function fallTick(S, n, dt, w, first, WI) {
  var i, p, kind = w[9] > 0.5 ? 3 : w[8] > 0.5 ? 2 : w[7] > 0.5 ? 1 : 0, vy;
  while (S.pt.length < 210) { i = S.pt.length; S.pt.push({ x: hsh(i * 3.1) * 140 - 4 + 1e-9, y: hsh(i * 7.7) * 70 - 6 + 1e-9, z: hsh(i * 5.3), k: kind, on: 0, vy: 1e-9, vx: 1e-9, b: 0, g: 40.5 }); }
  for (i = 0; i < 210; i++) { p = S.pt[i];
    if (!p.on) { if (i < n && (first || hsh(i * 1.7 + MT.floor(S.clk * 4)) < 0.12)) { p.on = 1; p.k = kind; p.b = 0; if (!first) p.y = -2 - p.z * 14; p.x = hsh(i * 3.3 + S.clk) * 150 - 6; p.g = ground0(S, p.x); p.vy = 0; p.vx = 0; } else continue; }
    if (p.k === 0) { vy = 60 + p.z * 24 + 30 * w[6]; p.y += vy * dt; p.x -= WI * vy * 0.55 * dt; }
    else if (p.k === 1) { if (p.b === 0) { p.y += 58 * dt; if (p.y >= p.g) { p.y = p.g; p.b = 1; p.vy = -14 - 14 * p.z; p.vx = (p.z - 0.5) * 16; if (i % 3 === 0) wring(S, p.x, p.g); } } else { p.vy += 70 * dt; p.y += p.vy * dt; p.x += p.vx * dt; if (p.y > p.g) p.y = 99; } }
    else if (p.k === 2) { p.y += (34 + p.z * 12) * dt; p.x -= (5 + WI * 10) * dt; }
    else { p.y += (7 + p.z * 5) * dt; p.x += (MT.sin(S.clk * 0.9 + i) * 2.4 - 1.5) * dt; }
    if (p.y >= p.g && p.k !== 1 || p.y > 64 || p.x < -8) { if (p.k === 0 && i % 3 === 0) wring(S, p.x, p.g); p.on = i < n ? 1 : 0; p.k = kind; p.b = 0; p.y = -2 - hsh(i + S.clk) * 8; p.x = hsh(i * 3.3 + S.clk) * 158 - 6; p.g = ground0(S, p.x); }
  }
}
function wring(S, x, y) { x = MT.round(x); y = MT.round(y); if (x > 1 && x < 126 && y > S.sy[x] && y < S.nb[x]) ring(S, x, y, 0.8, 3.4, S.rn); }
function fallPx(S, c, w, WI) {
  var i, p, x, y, j, L; for (i = 0; i < 210; i++) { p = S.pt[i]; if (!p.on) continue; x = p.x; y = p.y; if (y < -5) continue; j = x < 62 && y < 18 ? 0.5 : 1;
    if (p.k === 0) { L = p.z > 0.45 ? 4 + w[6] * 2 : 3; for (j = 0; j < L; j++) px(x + j * WI * 0.55, y - j, c.rn, (x < 62 && y < 18 ? 0.36 : 0.7) * (p.z > 0.45 ? 1 : 0.6)); }
    else if (p.k === 1) { px(x, y, '#ffffff', j); if (p.z > 0.3) { px(x + 1, y, c.hs, j); px(x, y + 1 > 63 ? 63 : y + 1, c.hs, j); } }
    else if (p.k === 2) { if (i % 3) { px(x, y, c.rn, 0.8 * j); px(x, y - 1, c.rn, 0.6 * j); } else { px(x, y, c.wh, j); px(x + 1, y, c.wh, 0.8 * j); } }
    else { px(x, y, c.wh, j); if (p.z > 0.55) { px(x + 1, y, c.wh, j); px(x, y + 1, c.wh, j); px(x + 1, y + 1, c.wh, j * 0.8); } } }
}
/* balls of ice afloat on the pool, rocking a little */
function floaters(S, v, c) { var i, x, y; for (i = 0; i < 46; i++) { if (i / 46 > v) return; x = MT.round(hsh(i * 4.7) * 126 + 0.8 * MT.sin(S.clk * 0.8 + i)); y = MT.round(48 + hsh(i * 8.3) * 15); if (x < 1 || x > 126 || y <= S.sy[x] || y >= S.nb[x] || x < 52 && y > 53 && i % 3) continue; px(x, y, c.wh, 1); px(x + 1, y, c.hs, 1); px(x, y + 1, c.hs, 0.7); } }
/* slim glass splinters that sail on the gusts */
function seedPx(S, t, v) { var i, p, x, y, c; for (i = 0; i < 20; i++) { p = (t * (0.12 + 0.05 * hsh(i)) + hsh(i * 3.7)) % 1; if (i / 20 > v) continue; x = 126 - p * 134; y = 20 + hsh(i * 9) * 34 + 5 * MT.sin(p * 8 + i); c = S.sp[i % 5]; px(x, y, c, 1); px(x + 1, y, c, 0.8); if (MT.sin(t * 5 + i) > 0) px(x + 2, y, c, 0.6); } }
/* downpour: full stalks run over, water falls from their mouths */
function spoutPx(S, t, v, c) { var i, q, y, x, n, f, y1; for (i = NMID; i < NRD; i++) { q = RD[i]; f = clamp((S.lv2[i] - 0.86) * 9, 0, 1) * v; if (f < 0.05) continue; for (n = 0; n < 2; n++) { x = MT.round(q[0] + q[5] + S.bd[i] + (n ? q[3] + 0.8 : -q[3] - 0.8)); y1 = MT.min(63, q[1]); for (y = q[2] + (n ? 2 : 1); y < y1; y++) { if ((y - q[2]) / (y1 - q[2]) > f * 1.2) break; if (hsh(((y - (t * (24 + i % 5) | 0)) >> 1) + i * 31 + n * 7) < 0.34) continue; px(x, y, y - q[2] < 4 ? c.wh : c.rn, 0.85); if (q[3] > 3 && hsh(y + i) > 0.4) px(x + (n ? 1 : -1), y, c.rn, 0.5); } } if (f > 0.8 && (t * 2 + i) % 3 < 0.06) wring(S, q[0] + (i & 1 ? 4 : -4), q[1] + 2); } }
/* sleet: icicles under the slanted rims, and their drops */
function icicles(S, ice, t) { var i, q, x, y, n, L; for (i = NMID; i < NRD; i++) { q = RD[i]; for (n = 0; n < 2; n++) { x = MT.round(q[0] + q[5] + S.bd[i] + (n ? q[3] + 0.6 : -q[3] - 0.6)); L = ice * (2 + 4 * S.ht[i * 9 + n * 50]); for (y = 0; y < L; y++) px(x, q[2] + 1 + y, '#f0fcff', 0.92); } y = (t * 0.45 + S.h1[i]) % 1; if (ice > 0.6 && y < 0.5) { y *= 2; px(x, q[2] + 6 + y * y * (q[1] - q[2] - 6), '#e8fcff', 0.9); } } }
/* the drop that falls from a mouth into the still pool now and then */
var DRP = [24, 33, 29, 32, 22, 27, 30];
function drop(S, dt, on) { var q, d = S.drp; d[0] += dt; if (d[0] > 3.6) { d[0] = 0; d[1] = (d[1] + 1) % 7; d[2] = on ? 1 : 0; } if (!d[2]) return; q = RD[DRP[d[1]]]; var side = q[0] < 100 ? 1 : -1, x = q[0] + q[5] + S.bd[DRP[d[1]]] + side * (q[3] + 1), y = q[2] + 1, y1 = MT.min(61, q[1] + 4), c = RCOL[q[4]][1], u = d[0] - 1; if (u < 0) { px(x, y, c, 1); if (u > -0.5) px(x, y + 1, c, (u + 0.5) * 2); return; } y += 34 * u * u; if (y < y1) { px(x, y, c, 1); px(x, y - 1, c, 0.7); px(x, y - 2, c, 0.35); } else { d[2] = 0; ring(S, x, y1, 2.2, 10, c); ring(S, x, y1, 1.2, 5, c); } }
function init(S, sc, k) {
  var i; S.v = new Float64Array(12); S.vg = new Float64Array(12); S.pr = new Float64Array(12); S.w = new Float64Array(12); S.wg = new Float64Array(12); S.dw = new Float64Array(3); S.v[sc] = S.vg[sc] = S.pr[sc] = 1; S.sc = sc; S.since = 99 + 1e-9; S.el = k.el; S.clk = 0.5 + 1e-9;
  S.pc = []; for (i = 0; i < 8; i++) S.pc.push(rgb3()); S.sk = new Float32Array(H * 3); S.lv = [0, 0, 0, 0, 0]; S.al = new Float32Array(H); S.cc = [ZERO, ZERO, ZERO, ZERO]; S.tc = [ZERO]; for (i = 1; i < 7; i++) S.tc.push(rgb3()); S.mc = [ZERO, ZERO, ZERO, ZERO, ZERO]; S.gc = {}; S.rc = {}; S.fc2 = {}; S.wc = {}; S.rn = ZERO;
  S.cx = [54.5, 100.5, 150.5]; S.cn = 0; S.pt = []; S.rg = []; S.cl = []; S.live = 0; S.od = 1e-9; S.md = 1e-9; S.wo = 1e-9; S.ft = 5.5 + 1e-9; S.fn = 0; S.ph = 0.3 + 1e-9; S.xf = 1e-9; S.yaw = 1e-9; S.R = new Float64Array(NRD); S.lv2 = new Float64Array(NRD); S.bd = new Float64Array(NRD); S.li = new Float64Array(NRD); S.cap = new Float64Array(NRD); S.up = new Uint8Array(NRD); S.sl = new Uint8Array(NRD); S.FR = new Float64Array(FARR.length + SPIRE.length); S.drp = [1e-9, 0, 0]; if (sc === 9) S.cap.fill(1);
  S.h1 = new Float64Array(NRD); S.h2 = new Float64Array(NRD); S.ht = new Float64Array(1024); for (i = 0; i < NRD; i++) { S.h1[i] = hsh(i * 3.3); S.h2[i] = hsh(i * 1.9); } for (i = 0; i < 1024; i++) S.ht[i] = hsh(i * 1.37);
  S.L = { m: 1e-7, a: rgb3(), sc: ZERO };
}
/* what the beam, the drops and the forest's own answer do to every stalk */
function ringing(S, dt, sc, w, v) {
  var i, q, a, R, k, n = MT.floor(S.clk * 2.4), wet = v[5] > 0.3 || v[6] > 0.3 || v[8] > 0.4 || v[7] > 0.4, cp = (S.ph > 0.5 ? S.ph - 0.8 : S.ph + 0.2) * HALF, up = 1 - MT.exp(-dt * 2.4), dn = 1 - MT.exp(-dt * 0.3), up2 = 1 - MT.exp(-dt * 2.2), dn2 = 1 - MT.exp(-dt * 0.6);
  for (i = 0; i < S.FR.length; i++) { if (i < FARR.length) { q = FARR[i]; a = S.bm[(q[1] - 2) * W + q[0]]; } else { q = SPIRE[i - FARR.length]; a = S.bm[30 * W + q[0]]; } S.FR[i] += (a - S.FR[i]) * (a > S.FR[i] ? up2 : dn2); }
  for (i = 0; i < NRD; i++) { q = RD[i]; a = S.bm[MT.min(62, (q[1] * 0.55 + q[2] * 0.45) | 0) * W + clamp(q[0], 0, 127)]; a = MT.min(1, a * 1.15);
    k = cp - q[4] * 1.25 - q[0] * 0.006; if (k > 0 && k < 2.4) { k = MT.sin(k / 2.4 * PI) * 0.62; if (k > a) a = k; }
    if (wet && (n * 7 + (n >> 2) * 3) % NRD === i && a < 0.6) a = 0.6;
    R = S.R[i]; R += (a - R) * (a > R ? up : dn); S.R[i] = R;
    if (i >= NMID && R > 0.5 && !S.up[i]) { S.up[i] = 1; if (S.frz < 0.4) { k = q[0]; a = MT.min(60, i < NLEFT ? MT.max(q[1] + 1, S.sy[k] + 1) : i < NISLE ? 55 : 58); ring(S, i < NISLE ? k : k - 6, a, 3.6, 13, RCOL[q[4]][1]); } if (S.cap[i] > 0.7) { S.cl.push([q[0] + q[5] + (q[0] < 62 ? 1 : -1) * (q[3] + 1), q[2], 1e-9, MT.min(62, q[1] + 1), 1e-9, -1]); S.sl[i] = 1; } } else if (R < 0.3) S.up[i] = 0; }
}
W3.add({
  id: 'pulsar', name: 'Pulsar',
  how: 'A forest of tall hollow glass stalks round a dark glassy pool on a mossy planet, under a tiny brilliant star that turns two soft beams round the sky like a lighthouse. Every eighteen seconds a beam walks over the valley: the stalks fill with light one after the other, ring on, and send coloured rings over the water; in between the forest answers colour by colour. The glass bends the picture behind it, fills with rain, wears frost and snow. A small unmanned observatory turns its dish on a far knoll; an ordinary sun gives the day and sets in the valley, at night the torn shell of the old star shines',
  ev: [{ id: 'meteor', mean: 700, dur: 5, ok: function (q) { return q.clear; }, night: true, draw: function (e) { meteor(e, 64, 5, -8, 16, '#d8f8ff'); } }],
  draw: function (c, o) {
    var k = wk(c, o), S = c.st.sp_puls, first = !S, dt = k.dt, t = k.t, i, j, q, a, x, y, n, r;
    if (!S) { S = c.st.sp_puls = {}; build(S); }
    var sc = o.page && IX[o.page] !== undefined ? IX[o.page] : k.wx === 'clear' ? (k.wind > (S.sc === 2 ? 16 : 20) ? 2 : 0) : k.wx === 'cloudy' ? 3 : k.wx === 'rain' ? 5 : k.wx === 'snow' ? 9 : 11;
    if (first) init(S, sc, k);
    if (S.sc !== sc) { S.sc = sc; S.since = 0; } S.since += dt; S.clk += dt; S.el += clamp(k.el - S.el, -0.06 * dt, 0.06 * dt); k.el = S.el;
    weigh(S, sc, dt);
    var w = S.w, wg = S.wg, D = num3(k, 1, 0, 0), U = num3(k, 0, 1, 0), N = num3(k, 0, 0, 1), v = S.v, late = S.since > 5 || first, dark = MT.min(1, U + N);
    S.dw[0] = D; S.dw[1] = U; S.dw[2] = N; for (i = 0; i < 8; i++) tone(S, i, i === 3 || i === 4 ? wg : w, S.pc[i]);
    var ct = S.pc[0], cm = S.pc[1], cl = S.pc[2], gl = S.pc[3], gd = S.pc[4], ca = S.pc[5], cb = S.pc[6], fa = S.pc[7], ov = val(OV, w), sunv = val(SV, w), pv = val(PV, w), sto = v[11], fog = smooth01(v[4], 0, 1);
    function eas(key, to, up, dn) { S[key] = first ? to : S[key] + clamp(to - S[key], -dt / dn, dt / up); return S[key]; }
    var snow = eas('snow', sc === 9 && S.since > 4 ? 1 : 0, 13, 12), frz = eas('frz', sc === 9 && late ? 1 : 0, 13, 11), slu = eas('slu', sc === 8 && late ? 1 : 0, 10, 9), hail = eas('hail', sc === 7 && late ? 1 : 0, 12, 10), flood = eas('flood', late ? sc === 6 ? 1 : sc === 5 || sc === 11 ? 0.4 : 0 : S.flood || 0, 14, 16), fro = eas('fro', sc === 8 && late ? 1 : sc === 9 && late ? 0.25 : 0, 11, 8), ice = eas('ice', sc === 8 && late ? 1 : 0, 12, 7), lamp = eas('lamp', dark > 0.4 || sc > 3 && sc < 7 || sc === 8 || sc === 11 ? 1 : 0, 3, 3), fill = eas('fill', late ? sc === 6 ? 1 : sc === 5 ? 0.6 : sc === 11 ? 0.35 : 0 : S.fill || 0, 12, 14);
    for (x = 0; x < W; x++) S.sy[x] = MT.round(S.sh0[x] - 2.6 * flood);
    /* the beam: S.ph runs 0..1 in 18 s; xf is where its middle meets the ground; the second beam lies opposite */
    S.ph += dt / HALF; if (S.ph >= 1) S.ph -= 1; a = S.ph - 0.5; S.xf = 58 + 60 * a + 30 * MT.tan(PI * clamp(a, -0.4995, 0.4995)); x = S.xf - SX; y = 44; q = MT.sqrt(x * x + y * y); var bx = x / q, by = y / q; beamPx(S.bm, bx, by);
    var bc = mix(N > 0.5 ? '#a8f0ff' : '#e0ffff', '#fff4e0', U * 0.4), bs = (0.3 * D + 0.36 * U + 0.38 * N) * (1 + 0.25 * v[4]);
    q = -0.82 + 0.34 * clamp((S.xf - 64) / 60, -1, 1); a = 0.12 * dt; S.yaw = first ? q : S.yaw + clamp(q - S.yaw, -a, a);
    /* the sun: high over the valley, setting in it */
    var gx = num3(k, 70.5, 62, 62), gy = num3(k, 8, 34, 48), cg = 0; clouds(S, sc, dt, first); for (i = 0; i < 2; i++) cg = MT.max(cg, clamp((S.cu[i].w * 0.5 + 3 - MT.abs(S.cx[i] + S.cu[i].w / 2 - gx)) / 6, 0, 1));
    var shp = smooth01(v[1], 0.1, 0.9), p0 = (S.clk * 5 % 190) - 30; if (first) S.p0 = p0;
    /* cloud shadows walk through the forest with light between them */
    function patch(x, y) { var e = (S.gn[(((y * 3) & 63) << 8) + ((x + 256) & 255)] - 0.5) * 12, u = (x + S.clk * 6 + (y - 44) * 1.2 + e) % 96, d = u < 48 ? u - 6 : 90 - u; return d < 0 ? 0 : d > 7 ? 1 : d / 7; }
    S.ft += dt; if (S.ft > 6.4) { S.ft = 0; S.fn = (S.fn + 1) % 5; } q = S.ft; var fla = smooth01(q, 0.1, 1) * (1 - smooth01(q, 1.2, 2.6)) + 0.45 * smooth01(q, 2, 2.7) * (1 - smooth01(q, 2.8, 4)), f10 = fla * v[10], f11 = fla * smooth01(sto, 0.4, 1);
    var L = S.L, dull = MT.min(1, ov), sunl = MT.max(sunv, 0.7 * w[10]);
    L.m = D * (1 - 0.12 * dull - 0.14 * sto) + 0.66 * U + 0.6 * N; q = mix(mix(gd, cm, 0.5), N > U ? '#3c48a0' : '#6c4468', 0.35); a = 0.06 * D * dull + 0.26 * U + 0.32 * N; for (i = 0; i < 3; i++) L.a[i] = q[i] * a; L.sc = mix(gl, '#ffffff', 0.55);
    /* sky */
    var sk = S.sk; for (y = 0; y < HZ + 3; y++) { a = MT.floor(y / 3) * 3 / 35; if (a < 0.5) { q = ct; r = cm; a *= 2; } else { q = cm; r = cl; a = MT.min(1, a * 2 - 1); } j = f10 * 22 + f11 * 20; sk[y * 3] = MT.min(255, q[0] + (r[0] - q[0]) * a + j); sk[y * 3 + 1] = MT.min(255, q[1] + (r[1] - q[1]) * a + j); sk[y * 3 + 2] = MT.min(255, q[2] + (r[2] - q[2]) * a + j * 1.1); }
    skyPx(sk);
    a = val(STV, w) * (N + 0.25 * U); if (a > 0.03) { shell(S, a * MT.min(1, N * 1.1 + 0.1)); for (i = 0; i < S.star.length; i++) { q = S.star[i]; px(q.x, q.y, q.c > 0.7 ? '#ffe0b0' : '#e8f4ff', a * (q.x < 62 && q.y < 18 ? 0.5 : 1) * q.b * (0.8 + 0.2 * MT.sin(t * 0.7 + q.p))); if (q.big && q.x > 62) px(q.x + 1, q.y, '#e8f4ff', a * 0.5); } }
    if (U > 0.02 && (sunv > 0.02 || v[10] > 0.1)) glow(62, 34, 34, mix(cl, '#fff0b0', 0.5), U * MT.max(sunv, v[10] * 0.7) * 0.7);
    if (sunv > 0.02 && gy < 39) { if (D > 0.1) glow(gx, gy, 15, '#fff4c0', 0.7 * sunv * D); aaDisc(gx, gy, 4.4, mix('#ffdc60', '#ffb040', U), sunv); aaDisc(gx - 0.4, gy - 0.4, 2.8, mix('#fff0a0', '#ffd878', U), sunv); }
    if (pv > 0.02) { a = MT.min(1, pv); glow(SX, SY, 13, N > 0.3 ? '#8ce8ff' : '#ffffff', a * (0.62 + 0.1 * MT.sin(t * 0.7))); if (pv > 0.5) { a = (pv - 0.5) * 2; for (i = 1; i < 5; i++) { r = a * (1 - i / 5.5); px(SX - i, SY, '#ffffff', r); px(SX + i, SY, '#ffffff', r); px(SX, SY - i, '#ffffff', r); px(SX, SY + i, '#ffffff', r); } rect(SX - 1, SY - 1, 3, 3, '#ffffff', a); } }
    if (ov > 0.01) { S.od += dt * (1.2 + k.wf * 7); for (i = 0; i < 5; i++) S.lv[i] = mix(cb, ca, i / 4); q = w[3] + w[5] + 1e-6; a = w[4] + w[8]; r = w[6] + w[9] + w[11]; j = q + a + r + 1e-6; overPx(S.oc, q / j, a / j, r / j, S.lv, S.od | 0, MT.min(1, ov * 1.05) * (1 - 0.5 * fog)); a = MT.min(1, ov) * (0.2 * D + 0.26 * U + 0.3 * N); ellGlow(SX + bx * 26, 9, 34, 13, bc, a * smooth01(by, 0.03, 0.4), S.zn); }
    if (S.cn > 0) { q = S.cc; q[1] = mix(ca, '#ffffff', D * 0.6); q[2] = mix(ca, cb, 0.4); q[3] = U > 0.3 ? mix(cb, cl, 0.55 * U) : cb; if (U > 0.05) { q[1] = mix(q[1], '#f4a490', U); q[2] = mix(q[2], '#dc7c98', U); q[3] = mix(q[3], '#ffcc94', U); } for (i = 2; i >= 0; i--) if (S.cx[i] < 128) cloudPx(S.cu[i], S.cx[i], CY[i], q); }
    if (v[10] > 0.01) { q = S.tc; for (i = 1; i < 7; i++) { r = TCOL[i]; for (j = 0; j < 3; j++) q[i][j] = r[0][j] * D + r[1][j] * U + r[2][j] * N; } thunder(S, q, MT.round((1 - smooth01(v[10], 0, 1)) * 90), f10, S.fn, v[10]); }
    if (sto > 0.01) { S.md += dt * 5; q = S.mc; q[0] = cb; q[1] = mix(cb, ca, 0.35); q[2] = mix(cb, ca, 0.62); q[3] = ca; q[4] = mix(cb, ca, 0.2); massPx(S.oc[0], S.nz, q, sto, S.md | 0, f11 * 44); }
    farPx(S, mix(fa, cl, 0.42), mix(fa, cl, 0.12), snow > 0.4 ? L.sc : mix(fa, cl, 0.62));
    /* moss, observatory, forest */
    S.wo += dt * (3 + 11 * S.w[2] + 26 * S.w[11]); q = S.gc; q.gl = gl; q.gd = gd; q.lt = mix(gl, '#ffffff', 0.13); q.dp = mix(gl, gd, 0.34); q.snow = snow; q.slu = slu; q.hail = hail; q.sh = shp; q.s0 = 0.4 + 0.6 * D; q.bc = bc; q.bs = bs * 1.1; q.wh = mix(gl, '#ffffff', 0.85 * D + 0.6 * dark); q.hs = mix(gl, '#88a8d8', 0.55); q.s1 = mix(gl, '#e4f0f8', 0.6); q.s2 = mix(gd, '#7c8cac', 0.4); q.w1 = mix(gl, '#ffffff', 0.4 * D + 0.3 * U + 0.25 * N); q.w2 = mix(q.w1, gd, 0.24);
    ringing(S, dt, sc, w, v);
    for (i = 0; i < NRD; i++) { q = RD[i]; a = fill * (i % 3 === 0 ? 1 : i % 3 === 1 ? 0.74 : 0.52); if (fill > 0.6) a += (1 - a) * (fill - 0.6) * 2.5; S.lv2[i] = a; a = v[2] * (2.4 + 1.9 * MT.sin(t * 1.25 + q[0] * 0.055)) + smooth01(sto, 0, 1) * (6.6 + 1.9 * MT.sin(t * 1.7 + q[0] * 0.06)) + 0.3 * MT.sin(t * 0.5 + i); S.bd[i] = -a * q[6] * (i < NMID ? 0.75 : 1); S.li[i] = sunl * (1 - shp * patch(q[0], 44) * 0.9); if (S.sl[i]) { S.cap[i] -= 2.4 * dt; if (S.cap[i] < 0.12) S.sl[i] = 0; } S.cap[i] = clamp(S.cap[i] + (sc === 9 && S.since > 6 ? dt / 13 : -dt / 9), 0, 1); }
    farThings(S, L, fog, mix(fa, cl, 0.4), mix(fa, cl, 0.25)); groundPx(S, S.gc, patch); obs(S, L, dark, lamp, snow, ice);
    if (fog > 0.02) { for (y = 0; y < H; y++) S.al[y] = fog * (y < 18 ? 0.1 : y < 32 ? 0.1 + (y - 18) * 0.04 : y < 47 ? 0.66 - (y - 32) * 0.02 : 0.2); mistPx(S.oc[1], mix(cl, gl, 0.25), S.al, 16, 50, S.clk * 3 | 0, S.bm, 26 * D + 50 * dark); }
    q = S.rc; q.m = L.m * (1 + 0.04 * dull); q.a = L.a; q.fr = fro; q.fc = mix(gl, '#f0fcff', 0.75); q.wt = mix(cl, '#a0f0ff', 0.55); q.sl = 0.34 * N + 0.16 * U; q.ln = 0.55 * D + 0.9 * U + N; q.hc = mix(cl, fa, 0.3); q.hz = fog * 0.5; q.hl = hail * 0.9; q.wh = S.gc.wh; q.hs = S.gc.hs; q.wi = 0.26 * D * sunl + U * (0.12 + 0.62 * MT.max(sunv, w[10])) + f10 * 0.5 + f11 * 0.3; q.wc = mix(cl, U > 0.3 ? '#ffc868' : '#fff4d0', 0.55); q.bub = 0.3 + 0.2 * dark + 0.4 * w[3] + 0.2 * w[4]; q.shw = 0.4 + 0.8 * (v[2] + sto); q.w1 = S.gc.w1; q.w2 = S.gc.w2;
    S.bg.set(fb); for (i = 0; i < NMID; i++) { stalk(S, i, q, 0); capPx(S, i, q); }
    if (fog > 0.02) { for (y = 0; y < H; y++) S.al[y] = fog * (y < 24 ? 0 : y < 46 ? (y - 24) * 0.016 : 0.3); mistPx(S.oc[2], mix(cl, gl, 0.3), S.al, 24, 50, S.clk * 5 | 0, S.bm, 30); }
    a = 0; for (i = 0; i < 3; i++) a += val(AIR[i], w) * S.dw[i]; airPx(S.bm, bc, a, MT.min(1, ov + sto), 47, S.zn);
    for (i = NMID; i < NRD; i++) if (i < NLEFT) glassFoot(S, i, gx, D * sunl, U * sunv, N, 0);
    S.bg.set(fb); for (i = NMID; i < NLEFT; i++) { stalk(S, i, q, 0); capPx(S, i, q); }
    /* the pool and what stands in and before it */
    r = S.wc; r.t = S.clk; r.off = S.wo; r.amp = 0.5 + 0.5 * (w[5] + w[8]) + 1.1 * w[6] + 2.2 * w[2] + 3 * w[11] - 0.5 * w[3] - 0.4 * w[10]; r.amp *= 1 - frz; r.wv = (0.8 * w[2] + w[11] + 0.45 * w[6] + 0.22 * w[5] + 0.12 * w[0] + 0.2 * w[1]) * (1 - frz); r.w = mix(mix(gd, ct, 0.4), D > 0.5 ? '#285898' : '#141c58', 0.45); r.lt = mix(mix(cl, cm, 0.35), '#c87cac', 0.6 * U * sto); r.rf = 0.8 - 0.16 * w[11] - 0.12 * w[6]; r.bc = bc; r.bs = bs * 0.7; r.ice = frz; r.slu = slu; r.i1 = mix(q.w1, gd, 0.06); r.s1 = S.gc.s1; r.s2 = mix(S.gc.s1, gd, 0.35);
    poolPx(S, r); S.rn = mix(cl, '#e8f8ff', 0.6 - 0.15 * N);
    for (i = NLEFT; i < NISLE; i++) stalk(S, i, q, 1); if (hail > 0.1) floaters(S, hail, S.gc);
    for (i = NMID; i < NRD; i++) glassFoot(S, i, gx, D * sunl, U * sunv, N, 1);
    if (S.rg.length) rings(S, dt, (0.75 * D + dark) * (1 - 0.9 * frz)); drop(S, dt, frz < 0.1 && slu < 0.3 && n !== 1 && !(sc > 4 && sc < 8) && sc !== 11 && sc !== 2);
    islet(S, S.gc, snow, slu, hail, bs); S.bg.set(fb); for (i = NLEFT; i < NRD; i++) { stalk(S, i, q, 0); capPx(S, i, q); }
    if (S.cl.length) clumps(S, dt, q); if (ice > 0.05) icicles(S, ice, t); if (v[10] > 0.05) tips(S, v[10] * (0.35 + 0.65 * fla), t); notes(S);
    if (v[2] > 0.02 || sto > 0.4) for (S.sp = [], i = 0; i < 5; i++) S.sp.push(mix(RCOL[i][1], q.wc, 0.45)); if (v[2] > 0.02) seedPx(S, t, v[2]); if (sto > 0.4) seedPx(S, t * 1.4, (sto - 0.4) * 0.7);
    /* what falls */
    q = S.fc2; q.rn = S.rn; q.wh = mix(gl, '#ffffff', D > 0.5 ? 1 : 0.7); q.hs = mix(gl, '#a8c4e8', 0.6); if (fill > 0.8) spoutPx(S, t, clamp((fill - 0.8) * 5, 0, 1), q);
    n = 0; for (i = 5; i < 12; i++) n += NP[i] * (i === sc ? smooth01(S.pr[i], 0, 1) : S.pr[i] * S.pr[i]); if (n > 0 || S.live) { a = 0.12 + 0.7 * w[11]; fallTick(S, n | 0, dt, w, first, a); if (first) for (i = 0; i < 40; i++) fallTick(S, n | 0, 0.05, w, false, a); fallPx(S, q, w, a); S.live = 0; for (i = 0; i < 210; i++) if (S.pt[i].on) { S.live = 1; break; } }
    if (fog > 0.02) { for (y = 0; y < H; y++) S.al[y] = fog * (y < 46 ? 0 : 0.34 * MT.sin((y - 46) / 18 * PI)); mistPx(S.oc[2], mix(cl, gl, 0.4), S.al, 46, H, S.clk * 6 | 0, S.bm, 30); }
    calm(S);
  }
});
/* coloured light under a stalk: the sun falls through the glass, and its own light when it rings */
function glassFoot(S, n, gx, day, dusk, N, water) { var q = RD[n], a = day * S.li[n] * 0.34 + dusk * 0.34, R = S.R[n] * (0.4 + 0.2 * N), x = q[0] + clamp((q[0] - gx) * 0.13, -7, 7), y = q[1] + (water ? 3 : 0); if (n < NLEFT && water) y = MT.max(y, S.sy[clamp(q[0], 0, 127)] + 2); if (n >= NISLE) { y = 60; x = q[0] - 7; } soft(x, y, q[3] * 1.5 + 3, 2.2, RCOL[q[4]][1], MT.min(0.6, a + R)); }
function islet(S, c, snow, slu, hail, bs) { var i, q, x, y, p, r, a; for (i = 0; i < S.isl.length; i++) { q = S.isl[i]; x = q[0]; y = q[1]; p = S.so[(y - 36) * W + x]; r = y < 52 ? c.lt : y < 54 ? c.gl : y < 55 ? c.dp : mix(c.dp, c.gd, 0.6); if (snow > 0.05 && p < snow * 1.2) r = y < 54 ? c.w1 : c.w2; else if (slu > 0.1 && p < slu * 0.6) r = c.s1; else if (hail > 0.1 && p < hail * 0.8 && (x + y) % 3) r = (x & 1) ? c.wh : c.hs; a = S.bm[y * W + x] * bs; px(x, y, a > 0.02 ? mix(r, c.bc, a) : r, 1); } }
/* before the far lightning the air is charged: the mouths of the tall ones shine softly */
function tips(S, v, t) { var i, q; for (i = NMID; i < NRD; i++) { q = RD[i]; if (q[3] < 2.2) continue; glow(q[0] + q[5] + S.bd[i], q[2] - 1, 5, '#e0f0ff', v * (0.5 + 0.12 * MT.sin(t * 1.3 + i))); } }
/* colours in steps of four: the eye sees no difference, and the later passes meet far fewer colours */
function calm(S) { var A = S.u4 && S.u4.buffer === fb.buffer ? S.u4 : S.u4 = new Uint32Array(fb.buffer, fb.byteOffset, W * H * 3 >> 2), i, n = A.length; for (i = 0; i < n; i++) A[i] = A[i] & 0xfcfcfcfc | 0x02020202; }
/* the beam behind a closed cloud deck: a broad soft brightening that wanders with it */
function ellGlow(cx, cy, rx, ry, c, a, zn) { var x, y, u, d, i, F = fb, y1 = MT.min(H, cy + ry | 0); for (y = 0; y < y1; y++) { u = (y - cy) / ry; u *= u; for (x = MT.max(0, cx - rx | 0); x < W && x < cx + rx; x++) { d = 1 - u - (x - cx) * (x - cx) / rx / rx; if (d <= 0) continue; d *= d * a; if (y < 26 && x < 78) d *= zn[y * W + x]; i = (y * W + x) * 3; F[i] += (c[0] - F[i]) * d; F[i + 1] += (c[1] - F[i + 1]) * d; F[i + 2] += (c[2] - F[i + 2]) * d; } } }
