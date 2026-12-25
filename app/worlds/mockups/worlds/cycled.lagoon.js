/* Lagoon, twelve weathers, nobody here. Fixed place: jagged green-black volcanic peaks with a ribbon waterfall behind a wide clear lagoon, the reef
   line on the left horizon, a coconut palm leaning out from a spit of sand, a thatched hut on stilts with a ladder, an empty outrigger canoe on its rope.
   The water is the main actor: a 24 step ramp whose bands are cycled through it, a net of light on the sand below, and swells that run in over the reef.
   s.wt weather weights, s.hw hour weights, s.g slow ground (snow, hail, slush, tide), s.ev larger events. */
var WX = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
/* materials: five shades, dark to light */
var MT = [null,
  { d: ['#7cb0c4', '#8cbcc8', '#9cc8cc', '#b0d4d0', '#c4e0d8'] },                                              /* 1 far island */
  { d: ['#dcc0a0', '#ecd2ae', '#f6e0bc', '#fcecce', '#fff6e0'] },                                              /* 2 sand */
  { d: ['#2c8c6c', '#3ca468', '#58b866', '#80cc68', '#acdf7c'], l: ['#1c8c60', '#28a060', '#40b85c', '#68d05c', '#98e470'] }, /* 3 leaves */
  { d: ['#bc9478', '#d8b084', '#ecca94', '#f8dca8', '#fff0c8'], l: ['#94807c', '#ac9688', '#c4ac94', '#d8c4a4', '#e8d8b8'] }, /* 4 thatch */
  { d: ['#8c6878', '#a87c7c', '#c49488', '#dcb09c', '#f0d0b4'] },                                              /* 5 wood */
  { d: ['#54687c', '#607488', '#6c8090', '#788c98', '#889ca4'] },                                              /* 6 shade under the roof */
  { d: ['#b49c94', '#c4aca0', '#d0baaa', '#dcc8b6', '#e8d6c4'] },                                              /* 7 wet sand */
  { d: ['#a4b8dc', '#c4d4ee', '#e0eafa', '#f2f7ff', '#ffffff'] },                                              /* 8 snow, hail */
  { d: ['#94a8b8', '#a8bac8', '#bccad6', '#d0dce4', '#e6eef2'] },                                              /* 9 slush */
  { d: ['#3c6878', '#447870', '#58946c', '#80b870', '#b4dc88'], l: ['#386c74', '#3c8070', '#4c9c6c', '#70bc70', '#a4dc84'] }]; /* 10 the peaks */
MT.forEach(function (m) { if (m) for (var q in m) m[q] = m[q].map(C); });
/* numbers of each weather. nt sun net, cl clear water, wv wind waves, sw great swell, mi mirror, dm rain rings, bt beaten white, td water level, en size of the shore waves,
   bl wind, fg fog, hz haze, oc overcast, ms cloud mass, su sun or moon, sh cloud shadow, sn snow low down, pk snow on the peaks, ha hail, sl slush, fl streams on the land, lu wet green,
   rn rain, hl hail, st sleet, fk flakes, sm steam, bd blind, cp cloud caught on the summit, lb cloud lying low over the peaks */
var NUM = {
  clear: { nt: 1, cl: 1, en: 0.4, su: 1, bl: 0.1, cp: 0.8 },
  partly: { nt: 0.8, cl: 0.9, en: 0.5, su: 0.9, sh: 1, wv: 0.12, bl: 0.18, cp: 0.6 },
  windy: { nt: 0.3, cl: 0.5, wv: 1, en: 0.85, su: 1, bl: 0.9, oc: 0.12, td: 1, cp: 1 },
  cloudy: { cl: 0.55, wv: 0.12, mi: 0.45, en: 0.4, oc: 0.85, bl: 0.12, lb: 0.35 },
  fog: { mi: 0.75, en: 0.12, fg: 1, su: 0.6, cl: 0.3, bl: 0.03 },
  rain: { dm: 1, en: 0.35, oc: 1, hz: 0.25, rn: 0.5, lu: 1, fl: 0.45, bl: 0.12, cl: 0.3, td: 1, lb: 0.6 },
  downpour: { bt: 1, dm: 0.4, en: 0.5, oc: 0.8, hz: 0.55, rn: 1, lu: 1, fl: 1, td: 3, bl: 0.05, lb: 1 },
  hail: { cl: 0.5, dm: 0.15, en: 0.5, ms: 0.55, oc: 0.2, su: 0.6, hl: 1, ha: 1, bl: 0.2, wv: 0.25, pk: 0.3 },
  sleet: { mi: 0.15, cl: 0.2, en: 0.4, oc: 1, hz: 0.35, st: 1, sl: 1, fl: 0.45, bl: 0.3, wv: 0.3, lu: 0.4, pk: 0.62, lb: 0.3 },
  snow: { mi: 0.4, cl: 0.5, en: 0.25, oc: 0.4, fk: 1, sn: 1, su: 0.5, sm: 1, bl: 0.04, pk: 1 },
  lightning: { mi: 0.8, cl: 0.75, en: 0.06, td: -2, bl: 0.02 },
  storm: { sw: 1, wv: 0.4, en: 1.3, oc: 0.6, ms: 1, rn: 0.7, lu: 0.6, fl: 0.7, td: 4, bl: 1.25, bd: 1, hz: 0.15, lb: 0.5 }
};
var KEYS = ['nt', 'cl', 'wv', 'sw', 'mi', 'dm', 'bt', 'td', 'en', 'bl', 'fg', 'hz', 'oc', 'ms', 'su', 'sh', 'sn', 'pk', 'ha', 'sl', 'fl', 'lu', 'rn', 'hl', 'st', 'fk', 'sm', 'bd', 'cp', 'lb'];
var SLOW = { sn: 14, pk: 12, ha: 11, sl: 13, fl: 13, td: 15, sw: 12, bd: 6, en: 10 };
/* light of each weather by day, dusk, night: sky top, middle, foot | shade | light | air | cloud dark, cloud lit | water deep, middle, shallow, glint */
var LT = {
  clear: ['3c9cf0 7cc8f8 d4f2f8 b4c8ec fffaec d4eef8 b8d4f0 ffffff 1468c0 20b8d0 a4f2dc f8fff4', '24648c 74aca4 ffc48c 5c6c9c ffc080 f0b89c 4c6c90 ffc494 1c5478 2c8494 68bcac ffdcac', '081440 163474 3c70ac 40609c c4e4ff 4c74ac 24407c 6c98cc 0e2f68 165490 3488b0 b8ecff'],
  partly: ['2c8cec 70b4f6 c8e8fc a0b4e4 fff6dc c8e4f8 a4bce8 ffffff 2060c0 30a4d8 90e8e0 ffffff', '34509c b094b8 ffe08c 5c6ca8 ffdc7c e4c8a8 5c5c98 ffdc94 24448c 4474ac 88b0bc ffe8a8', '101848 303c84 6474b8 4c5ca0 d4d8ff 6474b0 343c80 8c98d8 182c68 2c5094 5484b8 dce0ff'],
  windy: ['1c70e0 4ca4f4 b0e0fc a8bcf0 fffce8 c4e4fc b8d4f4 ffffff 1264bc 1c94cc 58d0d4 ffffff', '64285c e0586c ffb45c 6c4078 ffa868 e08c78 8c3464 ffac64 243c7c 34649c 509cb0 ffd09c', '06282c 105058 409490 306870 b4f0dc 488c88 1c4c54 74b8ac 0c4458 18707c 48a49c ccfff0'],
  cloudy: ['a8b8c6 bcc8d2 d8e2e6 c0ccdc eaeef2 ccd8e0 94a8bc e0e8ec 6098a4 80b4b4 acd4c4 ecf6ec', '48546c 747890 f4b88c 74809c f0c8a8 a4a4b0 404c68 b0a4ac 34485c 4c6878 809ca4 f4ccb0', '141c2c 2c384c 54687c 50647c acc4d4 5c7080 202c3c 505f74 1c3444 34545f 5c8488 c0dcd8'],
  fog: ['ccd6dc dae2e4 ecefec c8d4de f8f4ea e0e8ea c4d0d8 f0f2f0 b0ccd0 c8dede dcebe6 ffffff', '625678 c08c90 ffd8a0 645488 ffd49c dcaa9c 88789c fcd0a4 605e80 a08290 cca494 ffecc4', '2c4454 5c8094 98c0cc 446478 d0f0f8 7498a8 40586c 98bcc8 30505c 58808c 90b8bc dcfcff'],
  rain: ['7c98ac 98b2be b8ced0 a8bccc d0e0e4 b0c8cc 6c8ca0 a8c0c8 3c8890 54a498 88c8a8 dcf6e8', '1c4c50 3c6c6c a8c894 4c7c7c c0dcb0 70a090 1c4450 609488 1c5c5c 308478 58a890 c0e8c4', '08202c 104448 307068 286468 80ccb8 3c7870 0c2830 2c6060 0c3c44 186460 409484 b0ecd4'],
  downpour: ['64748c 8090a0 a4b4bc 98a8bc c0ccd4 a8b6be 586880 94a4b0 70909c 90acb0 bcbcac ecf2f0', '2c3054 4c5484 98a0cc 5c64a0 b8bcf0 8088b4 242c50 7078b0 343c68 505c8c 8c94b8 ccd4f4', '0a0e28 1a2450 40548c 384884 94ace8 4c60a0 10163a 44588c 1c2858 34487c 6078a4 b4c8f4'],
  hail: ['4c94b4 94d0d0 ecf8e8 a8c4d8 fcfff0 d8f0ec 5c90b0 ecfaf4 2090b0 48b8c0 98e4d4 ffffff', '243450 5c6c70 ffe07c 4c6480 ffe48c c8c89c 24344c b4b468 24586c 40848c 88bca4 fff0b0', '0c2848 1c5078 60acc8 386890 c4f0ff 6098b8 143450 589cc0 104464 1c6c8c 50a8b8 d8fbff'],
  sleet: ['8c98a4 a4b0b8 bec9cd a8b4c0 ccd4da b8c4c8 7c8896 b4bec4 5c7c8c 7898a0 a4b6b4 e0eaea', '40484c 687070 c8c4a4 6c787c d0ccb4 a0a89c 383f44 8c908c 384c50 54686c 88988c dce0c8', '161e22 2a383c 546a6e 4c6064 a8c4c4 607a7c 1c2628 4a5c60 20383c 3c585a 68888a c8e0dc'],
  snow: ['94b8e0 b8d2f4 e4eef8 b8ccec ffffff dce8f6 a8c0e4 f4f9ff 1c6c98 3490ac 74bcc0 ffffff', '3c54a4 8c90d0 ffc8cc 7088cc ffd4d4 b8b8e0 6474b8 fcccd8 2c4c8c 4474ac 80acc8 ffe0e0', '101c54 24408c 5480c8 4064b0 d4e8ff 5c88c8 2c4c90 84ace4 103468 20588c 4890b0 dcf0ff'],
  lightning: ['5080dc 9cc0f4 fff0b8 94a4d0 fff4d0 b8c8d8 4854a0 b4b0e4 10a0b8 30ccc4 94f4dc ffffff', '482c80 a85898 ffbc88 54488c ffd0b0 b87898 3c2464 dc849c 1c5484 2c88a4 64c0b8 ffdcc4', '0a1638 183c6c 4c94a4 305880 a0f4ec 407c94 1c2c5c 5488ac 084458 107c84 40bcac c4fff0'],
  storm: ['54646c a4ac94 fff0b0 7c90a0 d0dce0 9cacac 44545f 8c9a9c 4c7078 688c8c 9caca0 f4f8ec', '141c24 34443c dc943c 4c6468 f0b45c 707c70 141c24 5c6454 243c40 3c5c5c 6c8880 f0d8a8', '060c14 142428 5c8874 345c60 a4e4cc 44706c 08101a 34585a 102c34 28504f 54807a c4f0dc']
};
for (var q0 in LT) LT[q0] = LT[q0].map(function (l) { return l.split(' ').map(function (h) { return C('#' + h); }); });
var NC = 12;

/* ---- the place ---- */
var G = null, HY = 23, CN = 128, CF = 36, RN = 24; /* maps; size and frames of the moving net; steps of the water ramp */
var HUT = { x: 108, eave: 33, floor: 47 }, SUN = [10, 20], MOON = [59, 9], LAMP = [108, 38], REEF = 26, CROWN = [35, 31];
function shoreX(y) { return -6 + 17 * smooth01(y, 43, 52) + (y - 43) * 1.05 + 0.8 * Math.sin(y * 0.6); }
function gust(k, x) { var p = m1(k.s.gt - x / 220, 1); return smooth01(p, 0, 0.22) * (1 - smooth01(p, 0.42, 0.85)); }
function hailmap(x, y) { return 0.1 + 1.25 * wfbm(x * 0.12 + 5, y * 0.24 + 8) - (hsh(x * 7.13 + y * 13.7) > 0.93 ? 0.5 : 0) + 0.22 * (hsh(x * 3.7 + y * 5.9) - 0.5); }
/* the peaks: ragged spurs of old lava, back to front. [top x, top y, run left, run right, where the ridge falls, tone] */
var SPUR = [
  [70, 13, 0.75, 1.2, 0.2, 0], [121, 11, 1.1, 1.4, 0.3, 0], [102, 9, 0.8, 1, 0.1, 0], [78, 9, 0.7, 1.1, 0.2, 0], [92, 7.5, 0.6, 1, 0.3, 0],
  [85, 2.5, 0.42, 0.62, 0.16, 0.1], [74, 15, 0.9, 0.6, -0.1, 0.1], [97, 13, 0.7, 1.2, 0.35, 0.1], [112, 14, 0.9, 1.1, 0.1, 0.12], [89, 13, 0.5, 0.7, 0.25, 0.15],
  [66, 18.5, 1.3, 1.4, 0.3, 0.2], [82, 17, 0.55, 0.9, -0.2, 0.2], [104, 18, 1.2, 1.3, 0.2, 0.2], [122, 17.5, 1.2, 1.3, 0.1, 0.2], [94, 19, 1, 1.2, 0.2, 0.25]];
/* falls: [x, first row, last row, half width in rain, amount of water that wakes it] */
var FALLS = [[78, 13, 24, 1, -1], [92, 12, 21, 0, 0.35], [71, 16, 24, 0, 0.55], [100, 14, 24, 0, 0.5], [86, 9, 18, 0, 0.7], [115, 16, 24, 0, 0.6]];
var CORAL = [[24, 38, 9, 2], [55, 34, 8, 1.6], [48, 43, 7, 2.2], [82, 37, 7, 1.9], [66, 41, 5, 1.6], [74, 60, 10, 2.8], [100, 33, 6, 1.4], [40, 58, 7, 2.4], [12, 31, 8, 1.3]];
function maps() {
  var F = Float32Array; G = { m: new Uint8Array(NP), sh: new Uint8Array(NP), cu: new Uint8Array(NP), cv: new Uint8Array(NP), wu: new Uint8Array(NP), wv: new Int16Array(NP), ph: new Uint8Array(NP), L: [new F(NP), new F(NP), new F(NP)], st: new F(256 * 64), nb: new F(256 * 64), wt: new F(128 * 128), ca: new Uint8Array(CN * CN * CF) };
  'z sn ha sl fl sd dp ch qt ps'.split(' ').forEach(function (q) { G[q] = new F(NP); });
  var x, y, i, j, a, b, d, v, f;
  for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { a = x / 256; b = smooth01(a, 0.75, 1); G.st[y * 256 + x] = wfbm(x * 0.022, y * 0.17 + 3) * (1 - b) + wfbm((x - 256) * 0.022, y * 0.17 + 3) * b; G.nb[y * 256 + x] = wfbm(x * 0.05, y * 0.06 + 9) * (1 - b) + wfbm((x - 256) * 0.05, y * 0.06 + 9) * b; }
  /* long wind waves, tiling both ways */
  function wn(x, y) { return wfbm(x * 0.055 + 20, y * 0.2 + 31); }
  for (y = 0; y < 128; y++) for (x = 0; x < 128; x++) { a = smooth01(x / 128, 0.7, 1); b = smooth01(y / 128, 0.7, 1); G.wt[y * 128 + x] = (wn(x, y) * (1 - a) + wn(x - 128, y) * a) * (1 - b) + (wn(x, y - 128) * (1 - a) + wn(x - 128, y - 128) * a) * b; }
  /* the net of light: cell borders whose centres circle, bent by a slow warp so no line runs straight; a perfect loop */
  var CC = 8, cs = CN / CC, P_ = []; for (i = 0; i < CC * CC; i++) P_.push([hsh(i * 3.1 + 1), hsh(i * 7.3 + 2), hsh(i * 5.7) * TAU]);
  for (f = 0; f < CF; f++) { var ph = f / CF * TAU, pts = P_.map(function (p, i) { return [(i % CC + 0.5 + (p[0] - 0.5) * 0.6 + 0.28 * Math.cos(p[2] + ph)) * cs, ((i / CC | 0) + 0.5 + (p[1] - 0.5) * 0.6 + 0.28 * Math.sin(p[2] * 1.7 + ph)) * cs]; });
    for (y = 0; y < CN; y++) for (x = 0; x < CN; x++) { var X = m1(x + 3.2 * Math.sin(y / CN * TAU * 5 + ph) + 1.5 * Math.sin(y / CN * TAU * 9), CN), Y = m1(y + 3.2 * Math.sin(x / CN * TAU * 4 + 1 - ph) + 1.4 * Math.sin(x / CN * TAU * 10 + 2), CN); a = b = 1e9; var cx = X / cs | 0, cy = Y / cs | 0; for (j = -1; j < 2; j++) for (i = -1; i < 2; i++) { var ux = cx + i, uy = cy + j, wx_ = (ux + CC) % CC, wy_ = (uy + CC) % CC, p = pts[wy_ * CC + wx_], dx = p[0] + (ux - wx_) * cs - X, dy = p[1] + (uy - wy_) * cs - Y; d = dx * dx + dy * dy; if (d < a) { b = a; a = d; } else if (d < b) b = d; } v = (Math.sqrt(b) - Math.sqrt(a)) / cs; G.ca[(f * CN + y) * CN + x] = v < 0.055 ? 3 : v < 0.115 ? 2 : v < 0.19 ? 1 : 0; } }
}
function peaks() {
  var n, q, y, d, xl, xr, xs, x, i, v, lt, h, t;
  /* a low far island on the open horizon */
  for (x = 14; x < 58; x++) { h = 3.6 * Math.exp(-Math.pow((x - 41) / 8, 2)) + 2.2 * Math.exp(-Math.pow((x - 30) / 7, 2)) - 0.5; for (y = HY - 1; HY - y <= h; y--) { i = y * W + x; G.m[i] = 1; G.sn[i] = 0.75; G.sl[i] = G.ha[i] = 9; G.sh[i] = HY - y > h - 1.1 ? 3 : x < 40 ? 2 : 1; G.z[i] = 0.86; G.L[0][i] = 0.8; G.L[1][i] = HY - y > h - 1.2 ? 0.6 : 0.15; G.L[2][i] = 0.3; } }
  for (n = 0; n < SPUR.length; n++) { q = SPUR[n]; for (y = Math.floor(q[1]); y < 25; y++) { d = y - q[1]; if (d < 0) d = 0; t = Math.pow(d, 1.13); xl = q[0] - q[2] * t - 0.4 - 1.3 * (wnoise(y * 0.8, n * 7.3) - 0.35) * Math.min(1, d); xr = q[0] + q[3] * t + 0.4 + 1.3 * (wnoise(y * 0.8, n * 7.3 + 3) - 0.35) * Math.min(1, d); xs = q[0] + q[4] * d + 1.6 * (wnoise(y * 0.55, n * 5.1 + 9) - 0.5) * Math.min(1, d * 0.5);
    for (x = Math.max(58, Math.round(xl)); x <= Math.min(W - 1, xr); x++) { i = y * W + x; lt = x < xs; v = lt ? 0.62 + 0.22 * (wnoise(x * 0.7 + n, y * 0.35) - 0.4) + (x < xl + 1.3 ? 0.16 : 0) - (xs - x < 1.1 ? -0.14 : 0) : 0.14 + 0.2 * wnoise(x * 0.8, y * 0.35 + n) + (x > xr - 0.8 ? 0.12 : 0); v += q[5] * (lt ? 0.7 : 0.9) + (y > 21 ? 0.12 : 0) - (d < 2.5 && !lt ? -0.05 : 0);
      G.m[i] = 10; G.sh[i] = clamp(Math.floor(v * 5), 0, 4); G.z[i] = 0.58 - q[5] * 0.6; G.L[0][i] = lt ? 0.95 : 0.55; G.L[1][i] = lt ? (x < xl + 1.4 ? 1.05 : 0.72) : 0.08; G.L[2][i] = lt ? (x < xl + 1.4 ? 0.95 : 0.55) : 0.1; G.sn[i] = 0.12 + (y - 3) * 0.042 + 0.2 * wnoise(x * 0.6, y * 0.6) + (lt ? 0 : 0.1); G.sl[i] = G.ha[i] = 9; } } }
  /* the shore of the big island: a pale beach with low palms and trees behind it, far away */
  for (x = 60; x < W; x++) { h = 1.6 + 1.4 * wnoise(x * 0.45, 4) + (x < 64 ? (x - 64) * 0.5 : 0); for (y = 24; y > 24 - h; y--) { i = y * W + x; G.m[i] = 3; v = y < 25 - h ? 0.75 : 0.2 + 0.25 * wnoise(x * 0.9, y); G.sh[i] = clamp(Math.floor(v * 5), 0, 4); G.z[i] = 0.42; G.L[0][i] = 0.9; G.L[1][i] = y < 25 - h ? 0.75 : 0.12; G.L[2][i] = y < 25 - h ? 0.7 : 0.15; G.sn[i] = 0.85; G.sl[i] = G.ha[i] = 9; } i = 25 * W + x; if (wnoise(x * 0.12, 8) > 0.3 || x < 72) { G.m[i] = 2; G.sh[i] = 3; G.z[i] = 0.4; G.L[0][i] = 0.9; G.L[1][i] = 0.6; G.L[2][i] = 0.6; G.sn[i] = 0.7; G.sl[i] = G.ha[i] = 9; } }
}
function lagoon() {
  var x, y, i, a, b, d, u, w, v, sb;
  for (y = HY; y < H; y++) for (x = 0; x < W; x++) {
    i = y * W + x; if (G.m[i]) { G.sd[i] = -99; continue; }
    sb = (x - shoreX(y)) * 0.55 + (y < 43 ? (43 - y) * 0.8 : 0); if (y < 40) sb = 60; G.sd[i] = sb; G.m[i] = 11; G.z[i] = clamp(0.62 - (y - HY) * 0.017, 0.03, 0.62); G.L[0][i] = 0.85; G.L[1][i] = G.L[2][i] = 0.5;
    a = clamp((y - 27) / 36, 0, 1); G.dp[i] = y < 27 ? 0 : clamp(0.06 + 0.66 * Math.pow(a, 0.85) + 0.5 * Math.exp(-sb / 8) + (x > 58 ? 0.4 * Math.exp(-(y - 26) / 2.6) * smooth01(x, 58, 66) : 0) + 0.42 * (wnoise(x * 0.035 + y * 0.03 + 4, y * 0.13 + 2) - 0.5) - 0.1 * smooth01(x, 96, 126) * a, 0, 1);
    G.ph[i] = Math.floor(256 * m1(G.dp[i] * 2.4 + 1.3 * wnoise(x * 0.03 + 9, y * 0.12), 1));
    a = y > 25 ? y : 25; u = (x - 60) / (a - 8) * 40; w = 84 * Math.log(a - 8); G.cu[i] = m1(Math.floor(u + 960), CN); G.cv[i] = m1(Math.floor(w), CN); G.wu[i] = m1(Math.floor(u * 0.95 + 1291), 128); G.wv[i] = Math.floor(w * 0.66);
    CORAL.forEach(function (q, n) { var a = (x - q[0]) / q[2], b = (y - q[1]) / q[3], d = a * a + b * b + (wnoise(x * 0.3, y * 0.55 + n * 5) - 0.5) * 1.3; if (d < 1) G.ch[i] = Math.max(G.ch[i], d < 0.5 ? 1 : 0.55); });
    /* the crown's shadow on the bottom, torn into fingers */
    a = (x - 45) / 15; b = (y - 47) / 4.6; d = a * a + b * b; v = 0.5 + 0.5 * Math.sin(Math.atan2(b, a) * 9 + 1); G.ps[i] = d < 0.25 + 0.75 * v ? 1 : 0;
    G.qt[i] = 1 - 0.45 * (1 - smooth01(x, 46, 58)) * smooth01(y, 50, 55);
    if (sb < 7) { v = 0.6 + clamp(-sb * 0.02, 0, 0.2) + (wnoise(x * 0.12, y * 0.3) - 0.5) * 0.3 + (bayer(x, y) - 0.5) * 0.06; G.sh[i] = clamp(Math.floor(v * 5), 0, 4); G.L[0][i] = 0.92; G.L[1][i] = 0.72 - 0.35 * smooth01(wnoise(x * 0.12 - y * 0.2, y * 0.5), 0.5, 0.7); G.L[2][i] = 0.62; if (y > 54 && x > 4 && y < 58) { G.L[1][i] = 0.3; G.L[2][i] = 0.4; } G.sn[i] = 0.35 + 0.75 * wnoise(x * 0.16 + 4, y * 0.4); G.ha[i] = hailmap(x, y); G.sl[i] = 0.2 + 0.85 * wfbm(x * 0.1 + 2, y * 0.3); a = Math.abs(y - 51 - (x - 2) * 0.45 - Math.sin(x * 0.4)); G.fl[i] = 0.2 + a * 0.35; } else G.fl[i] = 9;
  }
}
function shelter() {
  var x, y, a, b, i, m, v, L0, L1, L2, n, sn, E = HUT.eave, Fl = HUT.floor, T = E - 11;
  for (y = T; y <= Fl + 1; y++) for (x = 88; x < W; x++) {
    i = y * W + x; a = Math.abs(x + 0.5 - HUT.x); m = 0; sn = 9;
    if (y >= E && y < Fl && a < 11.5) { m = 6; v = 0.2 + 0.5 * (y - E) / 13; L0 = 0.8; L1 = x < 102 ? 0.4 : 0.1; L2 = 0.12;
      if (y > E + 2 && y < E + 9 && a > 3) { m = 4; v = (x + (y >> 1)) & 1 ? 0.15 : 0.35; L0 = 0.35; }                                       /* woven back wall with an open door in the middle */
      if (y >= E + 9) { m = 4; v = (x + (y >> 1)) & 1 ? 0.3 : 0.6; L0 = 0.62; L1 = x < 106 ? 0.7 : 0.25; L2 = x < 106 ? 0.4 : 0.15; if (y === E + 9) { m = 5; v = 0.7; L0 = 0.9; } }
      if ((a > 5.4 && a < 6.6)) { m = 5; v = 0.45; L0 = 0.65; L1 = x < 108 ? 0.5 : 0.2; } if (a > 10.4) { m = 5; v = x < 108 ? 0.75 : 0.45; L0 = 0.9; L1 = x < 108 ? 1 : 0.15; L2 = x < 108 ? 0.85 : 0.2; } }
    if (y >= Fl && a < 18.5) { m = 5; v = y === Fl ? 0.85 : 0.35; L0 = 0.92; L1 = y === Fl ? 0.7 : 0.4; L2 = y === Fl ? 0.7 : 0.3; if (y === Fl && a > 11.5) sn = 0.75 + 0.2 * wnoise(x * 0.6, 2); }
    if (y <= E + 1) { b = 4 + (y - T) * 1.12 + (y > E - 1 ? 0.6 : 0); if (y === T) b = 3.2; if (a < b && (y <= E || (x % 5) !== 1 && (x % 5) !== 3)) { m = 4; n = (y - T) % 3; v = 0.62 + (n === 0 ? 0.24 : n === 2 ? -0.18 : 0) + (hsh(x * 1.7 + ((y - T) / 3 | 0) * 9) - 0.5) * 0.24 - (y > E ? 0.35 : 0) + (y < T + 2 ? 0.2 : 0) - (x > HUT.x + 4 + (y - T) * 0.5 ? 0.14 : 0); sn = 0.2 + (y - T) * 0.05 + 0.4 * wnoise(x * 0.4, y * 0.5); L0 = 0.92; L1 = x < HUT.x - 3 - (y - T) * 0.35 ? 1 : y < T + 1 ? 0.85 : 0.24; L2 = x < HUT.x - 1 - (y - T) * 0.2 ? 0.95 : y < T + 1 ? 0.8 : 0.22; } }
    if (!m) continue; v += (bayer(x, y) - 0.5) * 0.05; G.m[i] = m; G.sh[i] = clamp(Math.floor(v * 5), 0, 4); G.z[i] = 0.12; G.sd[i] = -99; G.sn[i] = sn; G.sl[i] = sn; G.fl[i] = 9; G.ha[i] = m === 4 && y <= E ? 0.12 + hailmap(x * 1.3 + 40, y * 0.8) : y === Fl && a > 11.5 ? 0.2 + hsh(x * 3.3) * 0.7 : 9; G.L[0][i] = L0; G.L[1][i] = L1; G.L[2][i] = L2;
  }
}
function build() { maps(); peaks(); lagoon(); shelter(); }
/* ---- what the weather is just now ---- */
var P = { dk: 0.5, gw: 0.5, li: 0.5 }, SK = null, CUR = null, HWT = null;
function ease_(w, n, dt, T) { var z; if (w[n] >= 1) return; var t = Math.min(1, w[n] + dt / T), i = (1 - t) / (1 - w[n]); for (z in w) w[z] *= i; w[n] = t; }
function state(k, s, o) {
  var sc = o.page && NUM[o.page] ? o.page : o.wx === 'cloudy' ? 'cloudy' : o.wx === 'rain' ? 'rain' : o.wx === 'snow' ? 'snow' : o.wx === 'storm' ? 'storm' : o.wind > 22 ? 'windy' : 'clear', n = { day: 0, dusk: 1, night: 2 }[o.tod] || 0, i, j, w, q, dt = k.dt, a, b, t;
  if (!s.wt) { s.first = true; s.wt = {}; WX.forEach(function (w) { s.wt[w] = 0; }); s.wt[sc] = 1; s.hw = [0, 0, 0]; s.hw[n] = 1; s.g = {}; s.sc = sc; s.hr = n; s.ka = 99; s.gt = 0.3; s.wp = 0; s.sp = 0; s.dd = 0; s.cy = 0; }
  if (s.sc !== sc) { if ((sc === 'clear' || sc === 'partly') && { rain: 1, downpour: 1 }[s.sc] && s.ka > 6) s.bow = 0; else if (sc !== 'clear' && sc !== 'partly') s.bow = undefined; s.sc = sc; s.ka = 0; } if (s.hr !== n) { s.hr = n; }
  s.ka += dt; ease_(s.wt, sc, dt, 10); ease_(s.hw, n, dt, 12); HWT = s.hw; for (i = 0; i < 3; i++) if (HWT[i] < 0.001) HWT[i] = 0;
  KEYS.forEach(function (q) { var v = 0; for (w in s.wt) v += (NUM[w][q] || 0) * s.wt[w]; P[q] = v; });
  for (q in SLOW) { var v = s.g[q]; t = NUM[sc][q] || 0; a = q === 'td' ? 8 : 1; if (v === undefined) v = t; else if (s.ka > 4 || v > t && s.ka > 2) v = v < t ? Math.min(t, v + dt * a / SLOW[q]) : Math.max(t, v - dt * a / (q === 'sn' || q === 'pk' ? 9 : SLOW[q])); s.g[q] = P[q] = v; }
  s.gt += dt / (6.5 - 2.2 * P.bl); s.wp += dt * (3 + 6 * P.wv + 3 * P.sw); s.sp += dt * (0.10 + 0.035 * P.en); s.dd += dt * (1.2 + 9 * P.bl + 2 * P.ms); s.cy += dt * (0.055 + 0.05 * P.en);
  CUR = []; for (j = 0; j < NC; j++) CUR.push([0, 0, 0]); SK = [null, null, null];
  for (i = 0; i < 3; i++) { if (s.hw[i] < 0.001) continue; q = SK[i] = []; for (j = 0; j < NC; j++) { a = q[j] = [0, 0, 0]; for (w in s.wt) if (s.wt[w] > 0.001) { b = LT[w][i][j]; t = s.wt[w]; a[0] += b[0] * t; a[1] += b[1] * t; a[2] += b[2] * t; } for (t = 0; t < 3; t++) CUR[j][t] += a[t] * s.hw[i]; } }
  P.dk = 1 - s.hw[0]; return sc;
}
/* a colour standing in light L (one value per hour, or a number) */
function lit(c, L, bo) { var r = [0, 0, 0], i, j, m = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15, w, l, u, q; for (i = 0; i < 3; i++) { w = HWT[i]; if (w < 0.001) continue; l = typeof L === 'number' ? L : L[i]; q = i ? 0.72 : 0.95; for (j = 0; j < 3; j++) { u = c[j] * q + m * (1 - q); r[j] += w * u * (SK[i][3][j] * (1 - l) * (i ? bo || 1 : 1) + SK[i][4][j] * l) / 255; } } for (j = 0; j < 3; j++) r[j] = Math.min(255, r[j]); return r; }
function bow_(cx, cy, R, w, a, y1) { var x, y, d, i, cl = [[255, 96, 96], [255, 176, 80], [255, 238, 112], [112, 224, 128], [96, 184, 255], [160, 128, 240]]; if (a < 0.01) return; for (y = Math.max(0, Math.floor(cy - R - 1)); y < y1; y++) for (x = Math.max(0, Math.floor(cx - R - 1)); x < Math.min(W, cx + R + 1); x++) { d = R - Math.sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)); if (d < 0 || d >= w) continue; i = Math.floor(d / w * 6); bl3((y * W + x) * 3, cl[i], a); } }
/* ---- sky ---- */
var SR = new Float32Array(HY * 3);
/* the far thundercloud is the shared storm front; s.dfa fades sun and moon while it is up */
function storm_(k, s) { var f = s.sfr || (s.sfr = STORMF.make({ id: 'lagoon', x0: 0, x1: 128, y1: 26, top: 0, base: 15, ground: 21, size: 'wide', free: [8, 58], light: -1, from: -1 })); STORMF.step(f, smooth01(s.wt.lightning, 0, 0.45), k.t); s.dfa = s.dfa === undefined ? (f.on ? 0 : 1) : clamp(s.dfa + (f.on ? -k.dt : k.dt) / 1.5, 0, 1); }
function heaven(k, s) {
  var x, y, i, f, c, a, v, w = s.hw, N = 9;
  for (y = 0, i = 0; y < HY; y++) { f = Math.floor(y / HY * N) / (N - 1) * 2; var j = f < 1 ? 0 : 1; f = Math.min(1, f - j); c = [0, 1, 2].map(function (n) { return CUR[j][n] + (CUR[j + 1][n] - CUR[j][n]) * f; }); SR[y * 3] = c[0]; SR[y * 3 + 1] = c[1]; SR[y * 3 + 2] = c[2]; for (x = 0; x < W; x++, i += 3) { fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; } }
  var open = clamp(1 - P.oc * 1.2 - P.ms * 0.9 - P.fg, 0, 1), sa = open * smooth01(w[2], 0.5, 1);
  if (sa > 0.02) for (i = 0; i < 44; i++) { x = Math.floor(hsh(i * 3.1) * 128); y = Math.floor(hsh(i * 7.7) * 15); px(x, y, i % 5 ? '#d0dcff' : '#ffe8d0', sa * (0.4 + 0.5 * hsh(i * 1.9)) * (x < 62 ? 0.6 : 1)); }
  /* the sun rides high by day, meets the sea at dusk behind the palm, and is gone by night when the moon comes up beside the peaks */
  var up = smooth01(w[0], 0, 1), sy = SUN[1] - 40 * up + 16 * w[2] * (1 - up), my = MOON[1] + 20 * (1 - smooth01(w[2], 0, 0.9)), sv = smooth01(P.su, 0.25, 0.8);
  if (w[1] > 0.02) { a = SK[1][4]; puff(SUN[0], Math.min(sy, 21), 40, a, 0.7 * w[1] * (0.3 + 0.7 * P.su)); if (P.su > 0.05) { puff(SUN[0], sy, 13, '#fff0b8', 0.75 * P.su * Math.min(1, w[1] * 3) * s.dfa); disc(SUN[0], Math.round(sy), 4, '#fff8d4', sv * Math.min(1, w[1] * 3) * s.dfa); } }
  if (w[2] > 0.02 && P.su > 0.05) { puff(MOON[0], my, 15, SK[2][4], 0.5 * P.su * w[2] * s.dfa); a = sv * w[2] * s.dfa; disc(MOON[0], Math.round(my), 3, '#f8f6e8', a); px(MOON[0] + 1, Math.round(my) - 1, '#d8dadf', a); px(MOON[0] - 1, Math.round(my) + 1, '#e0e2e6', a); }
  var d = Math.floor(s.dd), c0 = CUR[6], c1 = CUR[7], cov;
  if (P.oc > 0.02) for (y = 0, i = 0; y < HY; y++) for (x = 0; x < W; x++, i += 3) { v = G.st[(y + 8) * 256 + ((x - (d >> 1)) & 255)]; a = clamp((v - 0.78 + P.oc * 0.5) * 5, 0, 1) * (y > 17 ? (HY - y) / 6 : 1); if (a > 0) { f = clamp((G.st[((y + 9) & 63) * 256 + ((x - (d >> 1)) & 255)] - 0.36) * 3 + y * 0.012, 0, 1); f = Math.floor(f * 4) / 4; cov = a * 0.85; fb[i] += (c0[0] + (c1[0] - c0[0]) * f - fb[i]) * cov; fb[i + 1] += (c0[1] + (c1[1] - c0[1]) * f - fb[i + 1]) * cov; fb[i + 2] += (c0[2] + (c1[2] - c0[2]) * f - fb[i + 2]) * cov; } }
  trades(k, s, c0, c1);
  /* one heavy mass far out, high on the left and lowest on the right, leaving a lit gap over the sea */
  if (P.ms > 0.02) for (x = 0; x < W; x++) { f = 9.5 + 6 * smooth01(x, 62, 118) - 3 * smooth01(x, 26, 52) * (1 - smooth01(x, 60, 84)) + (G.nb[10 * 256 + ((x - (d >> 1)) & 255)] - 0.5) * 9 - (1 - P.ms) * 18; for (y = 0; y < Math.min(HY - 2, f); y++) { v = clamp((f - y) / 4, 0, 1); a = clamp(0.15 + (f - y) * 0.09 + (G.st[y * 256 + ((x - (d >> 1)) & 255)] - 0.5), 0, 1); bl3((y * W + x) * 3, [c1[0] + (c0[0] - c1[0]) * a, c1[1] + (c0[1] - c1[1]) * a, c1[2] + (c0[2] - c1[2]) * a], v * 0.95); } }
}
/* partly: small trade-wind clouds with flat feet, sailing in a loose low line, each its own shape, leaning with the wind */
var TRD = [
  ['............www.......', '......ww...wwwww......', '.....wwwwwwwwwwww.....', '..ww.wwwwwwwwwmmwwww..', '.wwwwwwwmmwwwmmmmwwmm.', 'wwwwwmmmmmmmmmmmmmmmms', '.ssssssssssssssssssss.'],
  ['...ww......', '..wwwww....', '.wwwwmmww..', 'wwwmmmmmmms', '.sssssssss.'],
  ['..........www...', '....ww..wwwwww..', '..wwwwwwwwwmmmw.', '.wwwwmmwwmmmmmms', '..sssssssssssss.'],
  ['..www..', 'wwwwmmw', '.sssss.'],
  ['...............ww.....', '..............wwwww...', '...www.....wwwwwwmmw..', '..wwwwww.wwwwwwmmmmmw.', 'wwwwwmmmwwwmmmmmmmmmms', '..sssssssssssssssssss.']];
function trades(k, s, c0, c1) { var p = s.wt.partly, md = mix(c0, c1, 0.6); if (p < 0.01) return; [[0, 4, 12], [2, 38, 7], [3, 63, 14], [4, 88, 11], [1, 122, 8], [3, 141, 15]].forEach(function (q, n) { var R = TRD[q[0]], h = R.length, w = R[0].length, i, j, ch, x0 = Math.floor(m1(q[1] + s.dd * (1.1 - q[2] * 0.045) + 24, 164) - 24), pw = clamp(p * 1.5 - n * 0.08, 0, 1); for (j = 0; j < h; j++) for (i = 0; i < w; i++) { ch = R[j].charAt(i); if (ch === '.' || 0.55 * (h - 1 - j) / h + 0.75 * Math.abs(i - w / 2) / w * 2 > pw * 1.35) continue; px(x0 + i, q[2] - h + 1 + j, ch === 'w' ? c1 : ch === 'm' ? md : c0, Math.min(1, pw * 1.6) * (q[2] > 13 ? 0.8 : 1)); } }); }
/* the cloud caught on the summit: ragged steps that hang about the top, thin out and tear off over the lee side; the very peak looks out */
var CAPS = [[93, 7, 17, 0], [80, 8, 9, 3], [106, 9, 14, 5], [90, 9.5, 8, 8]];
function capcloud(k, s, front) {
  var a = P.cp * (1 - P.fg), c0, c1, cm, e, x, y, v, n, i, q, t = Math.floor(s.dd * 0.8), up, dn, w, X; if (a < 0.03) return; c0 = mix(CUR[6], CUR[7], 0.25); c1 = CUR[7]; cm = mix(CUR[6], c1, 0.68);
  for (i = front ? 3 : 0; i < (front ? 4 : 3); i++) { q = CAPS[i]; w = q[2] * clamp(a * 1.5 - i * 0.12, 0, 1) * (1 + 0.25 * P.bl); if (w < 2) continue; X = q[0] + (i > 1 ? 4 * P.bl : 0) + 1.5 * Math.sin(k.t * 0.11 + i * 2); for (x = Math.ceil(X - w); x <= X + w; x++) { v = (x - X) / w; e = G.nb[(q[3] * 6 + 4) * 256 + (x * 3 - t & 255)]; n = (1 - v * v) * (0.1 + 2.2 * e); e = clamp((e - 0.16 - 0.3 * Math.abs(v)) * 9, 0, 1); if (e < 0.08) continue; n *= e; up = Math.round(q[1] - n * (i ? 2.3 : 3.2)); dn = Math.round(q[1] + (1 - Math.abs(v)) * 1.6 * e - (v > 0.5 ? 1 : 0)); for (y = Math.max(0, up); y <= dn; y++) px(x, y, y === dn && dn > up + 1 ? c0 : y - up < 1 + (v < 0 ? 1 : 0) ? c1 : cm, 0.95); } }
}
/* wet days: the cloud base lies on the peaks and swallows the tops */
function lowcloud(k, s) {
  var a = P.lb, x, y, b, t = Math.floor(s.dd * 0.5), c = mix(CUR[6], CUR[7], 0.35), c2 = mix(CUR[6], CUR[7], 0.6), v; if (a < 0.02) return;
  for (x = 56; x < W; x++) { b = -3 + a * 16 + (G.nb[24 * 256 + (x - t & 255)] - 0.48) * 13; for (y = 0; y < b && y < HY; y++) { v = clamp((b - y) / 4, 0, 1); v = Math.floor(v * 4 + 0.5) / 4; bl3((y * W + x) * 3, G.st[(y + 20) * 256 + (x - t & 255)] > 0.5 ? c2 : c, v * smooth01(x, 56, 74) * 0.94); } }
}
function flash(k, s) { var f = s.sfr; return { a: f.on ? f.flash : 0, n: f.nb | 0, x: f.fx || 64, y: f.fy || 10 }; }
/* ---- larger events: every scene has its own round of them ---- */
var ROUND = {
  clear: ['manta', 'coco', 'swell', 'turtle'], partly: ['turtle', 'swell', 'manta'], windy: ['frond', 'swell', 'coco'], cloudy: ['turtle', 'manta', 'swell'], fog: ['rift', 'turtle', 'rift', 'coco'],
  rain: ['squall', 'turtle'], downpour: ['coco', 'swell', 'frond'], hail: ['burst', 'coco'], sleet: ['slide', 'swell'], snow: ['slide', 'manta'], lightning: ['turtle', 'manta'], storm: ['frond', 'coco'] };
var NS = 6;
function events(k, s) {
  var R = ROUND[s.sc], dt = k.dt, i, e, q, a;
  if (s.first) { s.nx = s.sc === 'snow' || s.sc === 'sleet' ? 9 : 2.5; s.ec = 0; s.et = s.sc; s.sws = []; for (i = 0; i < NS; i++) s.sws.push({ p: 2.5, a: 1e-9, f: 1e-9, n: i }); s.swt = 0.5; s.sn_ = 0; s.pend = 0; if (s.sc === 'storm') for (i = 0; i < 4; i++) { s.sws[i].p = 0.2 + i * 0.27; s.sws[i].a = 1; s.sws[i].f = 1; } }
  if (s.et !== s.sc) { s.et = s.sc; s.ec = 0; s.nx = Math.max(s.nx, 8); }
  s.nx -= dt; if (s.nx <= 0 && R[s.ec % R.length] === 'slide' && Math.max(P.sn, P.sl) < 0.7) s.nx = 2; if (s.nx <= 0) { e = R[s.ec % R.length]; s.ec++; s.nx = e === 'manta' ? 13 : e === 'turtle' ? 19 : e === 'squall' ? 17 : 11.5; if (e === 'swell') { s.pend = 3; s.swt = 0; } else if (s[e] < 0) s[e] = 0; }
  q = ['manta', 'turtle', 'coco', 'rift', 'squall', 'burst', 'slide', 'frond']; a = [15, 27, 16, 11, 19, 6, 14, 9]; for (i = 0; i < 8; i++) if (s[q[i]] >= 0) { s[q[i]] += dt; if (s[q[i]] > a[i]) s[q[i]] = -1; }
  /* swells: born outside the reef, each runs in to the beach; the storm sends them without end */
  s.swt -= dt; if (P.sw > 0.25 && s.swt <= 0) { newswell(s, 0.55 + 0.45 * P.sw, P.sw); s.swt = 3.1 + 0.9 * hsh(s.sn_ * 3.3); } else if (s.pend > 0 && s.swt <= 0) { newswell(s, [0.45, 0.7, 0.5][3 - s.pend], 0.25); s.pend--; s.swt = 2.4; }
  for (i = 0; i < NS; i++) { e = s.sws[i]; if (e.p < 1.6) e.p += dt * (0.085 + 0.03 * P.sw); }
}
function newswell(s, a, f) { var i, e; for (i = 0; i < NS; i++) { e = s.sws[i]; if (e.p >= 1.6) { e.p = -0.06; e.a = a; e.f = f; e.n = s.sn_++; return; } } }
/* where swell e stands at column x */
function swellY(e, x) { var p = e.p; return 25 + 40 * p * (0.35 + 0.65 * p) + (1 + 3.4 * p) * Math.sin(x * 0.036 + e.n * 1.9) + (0.4 + p) * Math.sin(x * 0.11 + e.n * 4) + (x - 64) * 0.03 * (e.n & 1 ? 1 : -1); }
/* how far the sea lifts a floating thing at (x, y), and how it tips it */
function heave(s, x, y) { var i, e, d, h = 0; for (i = 0; i < NS; i++) { e = s.sws[i]; if (e.p >= 1.6) continue; d = (y - swellY(e, x)) / (3 + 4 * e.p); if (d > -2 && d < 2) h += e.a * Math.cos(d * PI / 4) * Math.cos(d * PI / 4); } return h; }

/* ---- land and water, all in one pass ---- */
var NM = 11, PA = [0, 1, 2].map(function () { return new Float32Array(NM * 15); }), PB = [0, 1, 2].map(function () { return new Float32Array(NM * 15); }), RM = new Float32Array(RN * 3), BD = new Float32Array(256), FR = new Float32Array(120), FD_ = new Float32Array(120), WET = new Uint8Array(NP), SWX = new Float32Array(W), SWL = new Float32Array(NS * W), SWH = new Float32Array(NS), SQ = new Float32Array(200), FW = new Float32Array(W), SFO = new Float32Array(W);
function shade_(s, x, y) { return clamp((G.nb[(y >> 1) * 256 + (((x >> 1) + (y >> 2) - (Math.floor(s.dd * 1.7) >> 1)) & 255)] - 0.46) * 9, 0, 1) * 0.9; }
function ramps(k, s) {
  var i, j, n, m, t, c, a, b, l, h, q, v, hw = s.hw, t_ = k.t, x, en = P.en;
  for (m = 1; m < NM; m++) for (j = 0; j < 5; j++) { c = MT[m].d[j].slice(); if (MT[m].l) for (t = 0; t < 3; t++) c[t] += (MT[m].l[j][t] - c[t]) * P.lu; l = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15; n = (m * 5 + j) * 3; for (h = 0; h < 3; h++) if (SK[h]) { q = h ? 0.7 : 0.97; if (m === 10 && h === 1) { c = mix(c, j > 2 ? '#e8b4b4' : '#8c7898', 0.6); l = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15; } for (t = 0; t < 3; t++) { v = c[t] * q + l * (1 - q); PA[h][n + t] = v * SK[h][3][t] / 255; PB[h][n + t] = v * SK[h][4][t] / 255 * (m === 10 && h === 1 ? t === 1 ? 0.86 : t ? 1.5 : 1.0 : 1); } } }
  /* the water ramp: deep, middle, shallow, milky at the very edge */
  c = [CUR[8], CUR[9], CUR[10], mix(CUR[10], CUR[11], 0.4)]; for (i = 0; i < RN; i++) { v = i / (RN - 1); j = v < 0.42 ? 0 : v < 0.82 ? 1 : 2; v = j === 0 ? v / 0.42 : j === 1 ? (v - 0.42) / 0.4 : (v - 0.82) / 0.18; for (t = 0; t < 3; t++) RM[i * 3 + t] = c[j][t] + (c[j + 1][t] - c[j][t]) * v; }
  /* cycled bands: each contour of depth carries a light and a dark band that wander outward from the beach */
  a = (1.5 + 0.9 * P.cl) * (1 - 0.6 * P.bt) * (1 - 0.5 * P.fg); n = Math.floor(s.cy * 256); for (i = 0; i < 256; i++) { v = ((i + n) & 255) / 256; BD[i] = a * (v < 0.1 ? 1.5 : v < 0.24 ? 0.8 : v < 0.5 ? 0 : v < 0.72 ? -0.7 : v < 0.9 ? -1.3 : 0); }
  for (i = 0; i < 120; i++) FR[i] = FD_[i] = 0;
  for (n = 0; n < 3; n++) { q = m1(s.sp + n / 3, 1); a = 20 * Math.pow(1 - q, 0.9); b = (0.45 + en * 1.3) * (0.5 + q); v = Math.min(1, q * 3) * clamp(0.25 + en * 1.1, 0, 1) * smooth01(q, 0, 0.12); for (i = 0; i < 116; i++) { t = i / 4 - a; if (t >= -b && t < 0.1) FR[i] = Math.max(FR[i], v * (q > 0.4 ? 1 : 0.6)); else if (t < -b && t > -b - 1.6 - en * 1.4) FD_[i] = Math.max(FD_[i], v * 0.5); } }
  for (x = 0; x < W; x++) { SWX[x] = P.td + (0.35 + en * 1.5) * Math.sin(t_ * 0.75 + x * 0.09) * 0.8; SFO[x] = 0.45 * wnoise1(m1(x * 2 - Math.floor(t_ * 1.5), 128), 3) + 0.28 + 0.2 * Math.sin(t_ * 0.7 + x * 0.21) + 0.14 * Math.sin(t_ * 1.3 - x * 0.37); }
  for (n = 0; n < NS; n++) { c = s.sws[n]; if (c.p < 1.6 && c.a > 0.02) { SWH[n] = (1.3 + 4.6 * clamp(c.p, 0, 1)) * (0.55 + 0.6 * c.a) * (1 + 0.6 * P.sw * c.f); for (x = 0; x < W; x++) SWL[n * W + x] = swellY(c, x) + P.sw * 1.6 * (wnoise1(x, n) - 0.5); } else SWH[n] = 0; }
  /* the squall: a grey curtain that walks in across the water, leaning with the wind */
  v = s.squall < 0 ? -99 : -60 + s.squall * 13; for (x = 0; x < 200; x++) { SQ[x] = v < -90 ? 0 : clamp((x - 30 - v + 24) / 7, 0, 1) * clamp((v + 24 - x + 30) / 5, 0, 1); }
  v = s.rift < 0 ? 0 : smooth01(s.rift, 0, 3) * (1 - smooth01(s.rift, 7, 11)); for (x = 0; x < W; x++) FW[x] = v * Math.exp(-Math.pow((x - 70 - (s.rift < 0 ? 0 : s.rift) * 2.4) / 20, 2));
}
function swellAt(x, y) { var n, d, h, r = 0; for (n = 0; n < NS; n++) { h = SWH[n]; if (h === 0) continue; d = y - SWL[n * W + x]; if (d < -h * 1.6 || d > h) continue; r = d >= 0 ? (d < 1 ? 9 : -(1 - d / h) - 0.25) : 1 + d / (h * 1.6); if (r) return r + 100 * n; } return -999; }
function land(k, s) {
  var i, j, n, m, a, c, b, x, y, h, q, v, r, g, bb, L, t_ = k.t, hw = s.hw, hs = [], t;
  for (h = 0; h < 3; h++) if (hw[h] > 0.001) hs.push(h);
  var gl = CUR[11].slice(), glow = P.gw, foam = [gl[0] + (92 - gl[0]) * glow, gl[1] + (255 - gl[1]) * glow, gl[2] + (236 - gl[2]) * glow], en = P.en;
  var reach = P.td * 0.6 + 1.2 + en * 1.4, fr = (Math.floor(t_ * 7) % CF) * CN * CN, wp = Math.floor(s.wp), wq = Math.floor(s.wp * 0.55), sh = P.sh, nt = P.nt * (1 - 0.55 * hw[2]) * (1 - 0.45 * hw[1]), mi = P.mi, sn = P.sn, pk = P.pk, ha = P.ha, sl = P.sl, fl = P.fl, cl = P.cl, bt = P.bt, btf = Math.floor(t_ * 5), spd = hw[1] * smooth01(P.su, 0.1, 0.8), spm = hw[2] * smooth01(P.su, 0.1, 0.8), C4 = hw[1] ? SK[1][4] : gl, z, sd, d, dk, hi, nsw = 0, ssh = cl * (hw[0] + 0.45 * hw[2] * P.su) * (1 - P.oc) * 0.5, su = hw[1] > 0.01 ? [Math.min(255, C4[0] + 20), Math.min(255, C4[1] + 24), Math.min(255, C4[2] + 20)] : gl, px_ = Math.round(1.4 * Math.sin(t_ * 0.9)), rs = s.slide >= 0 ? s.slide : -1, rx, Lt = P.li;
  for (n = 0; n < NS; n++) if (SWH[n] > 0) nsw++;
  var ca = G.ca, ch = G.ch, cu = G.cu, cv = G.cv, dp = G.dp, gm = G.m, gn = G.nb, gs = G.st, wt = G.wt, wu = G.wu, wv = G.wv, ph = G.ph, ps = G.ps, gsd = G.sd, qts = G.qt, p_wv = P.wv, pa, pb, pm, sf, rr, ro, bay;
  for (y = 0, i = 0; y < H; y++) { sf = 1 - smooth01(y, 46, 61) * 0.7; pa = 2 + (y - HY) * 0.13 + 1.6 * Math.sin(y * 2.1 + t_ * 1.1) + (y & 1 ? 1.5 : -0.8); pb = 0.8 * Math.sin(y * 1.3 - t_ * 0.9); pm = 1.8 + (y - HY) * 0.14 + 1.5 * Math.sin(y * 1.9 + t_ * 1.2) + (y & 1 ? 1.5 : -0.5);
    rr = y > 25 ? 50 - y : 45 - y; if (rr < 0) rr = 0; if (rr > HY + 1) rr = HY + 1; ro = Math.round(Math.sin(y * 1.9 + t_ * 1.2) * (0.5 + P.wv * 2 + (y - 25) * 0.04));
    for (x = 0; x < W; x++, i++) {
    m = gm[i]; WET[i] = 0; if (!m) continue; n = i * 3; var cs = sh > 0.01 && y > 9 ? shade_(s, x, y) * sh : 0;
    if (m === 11) {
      sd = gsd[i] + SWX[x];
      if (sd > 0) { /* ---- water ---- */
        WET[i] = 1; z = dp[i]; hi = dk = 0; var qt = qts[i];
        d = z * (RN - 1) + (y > 26 ? BD[ph[i]] * (0.35 + 0.65 * qt) : 0) + (bayer(x, y) - 0.5) * 0.25;
        if (nsw && y > 24) { v = swellAt(x, y); if (v > -900) { j = Math.round(v / 100); v -= j * 100; c = s.sws[j]; if (v > 8) { a = c.f * (0.55 + 0.5 * P.sw); if (wnoise1((x * 2 + (c.n * 37)) & 127, c.n) < 0.25 + a || y < 28) hi = 0.95; else hi = 0.45; } else if (v < 0) { d += v * 5.5 * c.a; dk = -v * (0.12 + 0.3 * P.sw) * c.a; } else { d += v * 3 * c.a; if (c.f > 0.4 && gn[((y * 5 + c.n * 9) & 63) * 256 + ((x * 3 + c.n * 40) & 255)] > 1.12 - 0.72 * v) hi = 0.95; else if (c.f > 0.1 && v > 0.3 && gs[((y * 3) & 63) * 256 + ((x + c.n * 40) & 255)] < 0.34 + 0.26 * c.f * v) hi = 0.55 * c.f; } } }
        j = clamp(Math.floor(d + 0.5), 0, RN - 1) * 3; r = RM[j]; g = RM[j + 1]; bb = RM[j + 2];
        if (y > 26) {
          if (ch[i] > 0 && cl > 0.02) dk += ch[i] * cl * 0.3;
          if (ssh > 0.02) { if (ps[y * W + clamp(x - px_, 0, 127)] > 0) dk += ssh; else if (y > 48 && y < 59 && x > 91 - (y & 1) && x + y * 0.7 > 130) dk += ssh * 0.9; }
          if (nt > 0.02) { v = ca[fr + (cv[i] - (wq >> 1) & 127) * CN + (cu[i] + (wq >> 2) & 127)]; if (v) hi = Math.max(hi, (v === 3 ? 0.85 : v === 2 ? 0.38 : 0.08) * nt * clamp((y - 31) / 13, 0, 1) * (0.45 + 0.55 * z) * (1 - 0.5 * ch[i]) * (dk > 0.3 ? 0.5 : 1)); }
          if (p_wv > 0.02) { v = wt[(wv[i] - wp & 127) * 128 + ((wu[i] - wq) & 127)]; a = 0.73 - 0.12 * p_wv; if (v > a) hi = Math.max(hi, (v > a + 0.07 ? 0.95 : 0.45) * Math.min(1, p_wv * 1.3)); else if (v < 0.42) dk += 0.18 * p_wv; else if (v < 0.5) dk += 0.08 * p_wv; }
          if (y > 42 && sd < 26) { j = Math.floor((sd + 1.5 * Math.sin(y * 0.35 + 1)) * 4); if (j >= 0 && j < 116) { a = FR[j]; if (a > 0 && wnoise1(y * 2 + 7 & 127, Math.floor(s.sp * 3 + j / 90)) < 0.4 + en) hi = Math.max(hi, a); else if (FD_[j] > 0) dk += FD_[j] * 0.3; } }
        } else if (y < 25) { v = gs[((y * 7) & 63) * 256 + ((x + (wq >> 1)) & 255)]; if (v > 0.55) hi = Math.max(hi, 0.14 + 0.3 * p_wv); }
        else if (x < 66) { /* the reef: the sea breaks there in a broken white line */ v = SFO[x] + (y === 26 ? -0.1 : 0.12) + (x > 60 ? (x - 60) * 0.05 : 0); a = en * 0.2 + 0.1; hi = Math.max(hi, v < 0.42 + a ? 0.95 : v < 0.56 + a ? 0.5 : 0.12); }
        if (sd < 0.9 + en * 0.6) hi = Math.max(hi, 0.92);
        if (bt > 0.02 && y > 26) { v = HT[((x >> 1) * 37 + y * 113 + (btf + ((x >> 1) * 5 + y * 3 & 7) >> 0) * 19) & 1023]; if (v > 0.88) hi = Math.max(hi, bt * 0.5); v = gs[((y * 2 - btf) & 63) * 256 + ((x + y * 5) & 255)]; if (v > 0.5) hi = Math.max(hi, bt * (v > 0.6 ? 0.45 : 0.25)); }
        /* still water holds the sky and the peaks upside down */
        a = (mi + 0.05 * (1 - p_wv) * (1 - bt)) * (hi > 0.5 ? 0.3 : 1); if (a > 0.03 && y > 25) { v = gs[(y & 63) * 256 + ((x + (wq >> 1)) & 255)]; a *= (v > 0.55 ? 0.9 : v > 0.44 ? 0.72 : 0.5) * (1 - z * 0.5) * (y > 49 ? 0.6 : 1); j = (rr * W + clamp(x + ro, 0, 127)) * 3; r += (fb[j] - r) * a; g += (fb[j + 1] - g) * a; bb += (fb[j + 2] - bb) * a; }
        if (sl > 0.02 && y > 30 && sd < 7) { v = gs[(y + 5 & 63) * 256 + ((x - Math.floor(s.dd)) & 255)] * 0.6 + gn[(y * 2 & 63) * 256 + ((x * 2 - Math.floor(s.dd) * 2) & 255)] * 0.55 + 0.22 * (1 - smooth01(sd, 1, 9)); if (v > 0.88 - sl * 0.2) hi = Math.max(hi, v > 0.91 - sl * 0.2 ? 0.7 : 0.4); }
        if (x > 90 && y > 47 && y < 57) hi *= 0.45; /* under the hut it is shady */
        dk *= qt; hi *= hi > 0.9 ? 0.6 + 0.4 * qt : qt; if (dk) { a = 1 - dk; r *= a * (1 - dk * 0.35); g *= a; bb *= 1 - dk * 0.55; }
        if (cs > 0.01) { a = cs * 0.62 * (1 - 0.35 * P.dk); r *= 1 - a * 0.72; g *= 1 - a * 0.55; bb *= 1 - a * 0.2; }
        /* the way of the sun and of the moon over the water lies only on the ripples */
        if (spd > 0.02 && x < 60) { v = Math.abs(x + 0.5 - SUN[0] - pb); if (v < pa + 5) { a = (v < pa ? 0.9 : y % 3 === 0 ? 0.35 : 0) * spd * sf; r += (su[0] - r) * a; g += (su[1] - g) * a; bb += (su[2] - bb) * a; } }
        if (spm > 0.02 && x > 40 && x < 84) { v = Math.abs(x + 0.5 - MOON[0]); if (v < pm) { a = spm * sf * (y & 1 ? 0.8 : 0.42); r += (gl[0] - r) * a; g += (gl[1] - g) * a; bb += (gl[2] - bb) * a; } }
        hi = Math.floor(hi * 6 + 0.5) / 6; if (hi > 0) { c = hi > 0.5 || glow > 0.3 && hi > 0.3 ? foam : gl; r += (c[0] - r) * hi; g += (c[1] - g) * hi; bb += (c[2] - bb) * hi; }
        fb[n] = r; fb[n + 1] = g; fb[n + 2] = bb; continue;
      }
      /* ---- sand ---- */
      var s0 = -gsd[i], we = s0 < reach; b = G.sh[i];
      if (we) q = 35 + clamp(b + 1, 0, 4); else if (G.fl[i] < fl) q = 35 + (G.fl[i] < fl - 0.3 ? 0 : 1);
      else if (s0 > reach + 0.7 && G.sn[i] < sn * 0.8) q = 40 + clamp(b, 2, 4); else if (s0 > reach + 0.5 && G.sl[i] < sl * 0.72) q = 45 + clamp(b, 1, 4); else if (G.ha[i] < ha * 0.62) q = 40 + (HT[i * 7 & 1023] < 0.3 ? 2 : HT[i * 7 & 1023] < 0.6 ? 3 : 4);
      else q = 10 + b;
    } else if (m === 10 || m === 3 || m === 2) { q = G.sh[i]; if (G.sn[i] < pk * 1.02) q = (pk < 0.8 && sl > 0.3 ? 45 : 40) + Math.min(4, q + (m === 10 ? 0 : 1)); else q += m * 5; }
    else { q = G.sh[i]; a = 1; if (m === 4 && rs >= 0 && x < HUT.x + 2) { v = clamp((rs - 0.4 - (y - 22) * 0.05) * 4, 0, 1); a = 1 - v * (1 - smooth01(rs, 5, 14)); } if (G.sn[i] < sn * a) q = 41 + Math.min(3, q); else if (G.sn[i] < sl * 0.8 * a) q = 45 + clamp(q, 1, 4); else if (G.ha[i] < ha * 0.62) q = HT[i * 7 & 1023] < 0.4 ? 42 : 44; else q += m * 5; }
    q *= 3; r = g = bb = 0; for (j = 0; j < hs.length; j++) { h = hs[j]; L = G.L[h][i] * (1 - cs * 0.7); if (m === 10) L *= 1 - 0.45 * P.oc - 0.35 * P.ms; if (L > 1) L = 1; v = hw[h]; r += v * (PA[h][q] * (1 - L) + PB[h][q] * L); g += v * (PA[h][q + 1] * (1 - L) + PB[h][q + 1] * L); bb += v * (PA[h][q + 2] * (1 - L) + PB[h][q + 2] * L); }
    if (cs > 0.01) { a = cs * 0.3; r *= 1 - a * 1.2; g *= 1 - a; bb *= 1 - a * 0.4; }
    if (m === 10) { a = 0.1 + 0.1 * P.oc; r += (CUR[5][0] - r) * a; g += (CUR[5][1] - g) * a; bb += (CUR[5][2] - bb) * a; }
    else if (m === 11 && !we && P.lu > 0.02) { a = P.lu * 0.13; r *= 1 - a; g *= 1 - a * 0.9; bb *= 1 - a * 0.6; } else if (m === 11 && we) { a = 0.22 + 0.2 * mi; r += (CUR[2][0] - r) * a; g += (CUR[2][1] - g) * a; bb += (CUR[2][2] - bb) * a; }
    fb[n] = r > 255 ? 255 : r; fb[n + 1] = g > 255 ? 255 : g; fb[n + 2] = bb > 255 ? 255 : bb;
  } }
}
var HT = new Float32Array(1024); (function () { for (var i = 0; i < 1024; i++) HT[i] = hsh(i * 1.37 + 5); })();
var W1 = new Float32Array(1024); (function () { for (var i = 0; i < 1024; i++) W1[i] = wnoise((i & 127) * 0.14, (i >> 7) * 7.3); })();
function wnoise1(x, n) { return W1[((n & 7) << 7) + x]; }
/* ---- mist, rain curtain and sea smoke over everything behind the palm, the canoe and the hut ---- */
function mist(k, s) {
  var i, j, x, y, z, a, c = CUR[5], c0 = c[0], c1 = c[1], c2 = c[2], u = Math.floor(k.t * 1.6), v = Math.floor(k.t * 2.4), fg = P.fg, hz = P.hz * 0.8, nb = G.nb, st = G.st, m = G.m, Z = G.z, r1, r2, fv, sq = s.squall >= 0 ? 1 : 0, q, g; if (fg + hz < 0.01 && !sq) return; g = mix(CUR[5], CUR[6], 0.35);
  for (y = 0, i = 0, j = 0; y < H; y++) { r1 = ((y >> 1) + 20 & 63) * 256; r2 = (y & 63) * 256; fv = y < 23 ? 0.28 + 0.62 * smooth01(y, 5, 21) : 0.9 - 0.62 * smooth01(y, 30, 58);
    for (x = 0; x < W; x++, i++, j += 3) { z = m[i] ? Z[i] : 0.6; if (z < 0.13 && m[i] !== 11) continue; a = hz * z; if (fg > 0.004) a += fg * clamp(fv + (z - 0.4) * 0.25 + 0.7 * (nb[r1 + (x - u & 255)] - 0.5) + 0.4 * (st[r2 + (x - v & 255)] - 0.5), 0, 0.95) * (1 - FW[x] * (y < 27 ? 0.85 : 0.4));
      if (a > 0.0625) { a = (a > 0.94 ? 15 : a * 16 | 0) / 16; fb[j] += (c0 - fb[j]) * a; fb[j + 1] += (c1 - fb[j + 1]) * a; fb[j + 2] += (c2 - fb[j + 2]) * a; }
      if (sq) { q = SQ[x + 30 + ((40 - y) >> 2)]; if (q > 0.02) { a = q * (y < 27 ? 0.72 : 0.72 - 0.42 * smooth01(y, 27, 56)) * (0.8 + 0.25 * HT[(x * 3 + (y >> 4)) & 1023]); a = Math.floor(a * 12) / 12; fb[j] += (g[0] - fb[j]) * a; fb[j + 1] += (g[1] - fb[j + 1]) * a; fb[j + 2] += (g[2] - fb[j + 2]) * a; } } } }
}
/* warm sea under freezing air: it smokes in slow low wisps */
function smoke(k, s) { if (P.sm < 0.02) return; var x, y, i, v, a, c = mix(CUR[5], '#ffffff', 0.35 * HWT[0]), t = Math.floor(k.t * 2.2), u = Math.floor(k.t * 1.4); for (y = 25; y < 54; y++) for (x = 0; x < W; x++) { i = y * W + x; if (WET[i] !== 1) continue; v = G.nb[((y + (u >> 1)) & 63) * 256 + (((x >> 1) - t) & 255)] * 0.35 + 0.65 * G.st[((y + u) & 63) * 256 + ((x - t) & 255)]; a = clamp((v - 0.44) * 4.5, 0, 1) * P.sm * 0.8 * (1 - Math.abs(y - 36) / 20); if (a > 0.03) bl3(i * 3, c, Math.floor(a * 7) / 7); } }
/* ---- waterfalls on the peaks: one always, more when it pours ---- */
function falls(k) {
  var i, q, y, x, w, h, v, c = lit([255, 255, 255], [0.95, 0.55, 0.75]), c2 = mix(c, CUR[9], 0.35), t = k.t * 9, y1; 
  for (i = 0; i < FALLS.length; i++) { q = FALLS[i]; v = clamp((P.fl - q[4]) * 4, 0, 1); if (v <= 0) continue; y1 = q[1] + Math.round((q[2] - q[1]) * v); w = 1 + (q[3] ? 1 + Math.round(P.fl * 0.9) : P.fl > 0.8 ? 1 : 0);
    for (y = q[1]; y <= y1; y++) { x = q[0] + (y > 17 && i === 0 ? 1 : 0) - (i === 4 && y > 13 ? 1 : 0); for (h = 0; h < w; h++) px(x + h, y, m1(y * 1.0 - t + h * 2, 6) < 2 ? c2 : c, 0.95); }
    if (i === 0) { v = Math.sin(k.t * 3); hl(x - 1 - (P.fl > 0.5 ? 1 : 0), 24, 4 + (P.fl > 0.5 ? 2 : 0), c, 0.8); px(x - 1 + (v > 0 ? 3 : 0), 23, c, 0.6); } }
}
/* the reef takes the big seas: pointed plumes stand up along it, one after another */
function plumes(k, s) {
  var a = P.sw + P.wv * 0.3, i, j, u, x, h, y, hh, c = mix(CUR[11], '#ffffff', 0.3 * HWT[0]), e; for (i = 0; i < NS; i++) { e = s.sws[i]; if (e.p < 0.12) a = Math.max(a, e.a * 0.8); } if (P.gw > 0.05) c = mix(c, '#5cffec', P.gw); if (a < 0.1) return;
  for (i = 0; i < 6; i++) { u = m1(k.t * 0.2 + i * 0.37, 1); x = [6, 20, 47, 56, 31, 38][i] + u * 4; h = Math.sin(clamp(u / 0.55, 0, 1) * PI) * (1.5 + 6 * a); if (u > 0.55 || h < 1) continue; for (j = -5; j <= 5; j++) { hh = h * (1 - Math.abs(j + 1) / 7) * (0.35 + 0.95 * hsh(i * 9 + j * 1.7)); for (y = 0; y < hh; y++) px(x + j + y * (0.25 + 0.5 * P.bl), 26 - y, c, 0.92 - y / hh * 0.3); } }
}
/* ---- life in the water ---- */
function wpx(x, y, c, a) { x = Math.floor(x); y = Math.floor(y); if (x < 0 || x >= W || y < 27 || y >= H) return; var i = y * W + x; if (WET[i] === 1) bl3(i * 3, c, a); }
var SHO = [{ n: 7, x: 56, rx: 27, y: 45, ry: 6, w: 0.17, p: 0.5, c: '#ffe440', d: '#f0a830', sx: 12, sy: 5.5 }, { n: 6, x: 88, rx: 22, y: 57, ry: 3, w: 0.21, p: 3.1, c: '#ff8058', d: '#ffd0a0', sx: 9, sy: 3.5 }, { n: 7, x: 33, rx: 18, y: 36, ry: 2.5, w: 0.13, p: 2, c: '#fff0b0', d: '#5088e0', sx: 8, sy: 2.4 }];
function fish(k, s) {
  var al = smooth01(P.cl, 0.12, 0.6), i, j, q, a, X, Y, v, f, c, d, big, t = k.t, g = P.gw, sp = s.coco >= 0.4 && s.coco < 3 ? 1 + 1.2 * Math.sin((s.coco - 0.4) / 2.6 * PI) : 1; if (al < 0.03) return;
  for (i = 0; i < 3; i++) { q = SHO[i]; c = mix(lit(C(q.c), [1, 0.85, 0.75], 1.6), CUR[9], 0.12); d = mix(lit(C(q.d), [0.9, 0.6, 0.5], 1.6), CUR[9], 0.2);
    for (j = 0; j < q.n; j++) { a = t * q.w + q.p - j * 0.045; X = q.x + q.rx * Math.sin(a) + (hsh(j * 3.1 + i) - 0.5) * 2 * q.sx * sp + 0.8 * Math.sin(t * 1.1 + j * 2); Y = q.y + q.ry * Math.sin(a * 2 + 1) + (((j * 5) % q.n) / (q.n - 1) - 0.5) * 2 * q.sy * sp + 0.5 * Math.sin(t * 0.9 + j) + (hsh(j * 7.7 + i * 3) - 0.5) * q.sy; v = Math.cos(a); f = v > 0 ? 1 : -1; big = Y > 41; X = Math.floor(X); Y = Math.floor(Y);
      if (g > 0.05) for (a = 2; a < 9; a++) wpx(X - f * a, Y + (a > 5 && (a + j & 1) ? 1 : 0), [100, 255, 226], g * 0.8 * (1 - a / 9)); /* plankton lights up behind them */
      if (P.cl > 0.4 && P.dk < 0.9) for (a = -1; a < 2; a++) wpx(X + a + 1, Y + (big ? 5 : 3), [12, 52, 110], 0.4 * al * (1 - P.dk)); /* and the shadow slides over the sand below */
      if (Math.abs(v) < 0.14) { wpx(X, Y, c, al); wpx(X, Y + 1, d, al * 0.8); continue; } wpx(X, Y, c, al); wpx(X - f, Y, c, al); if (big) { wpx(X, Y + 1, d, al * 0.9); wpx(X - f, Y + 1, c, al * 0.9); wpx(X - 2 * f, Y, c, al); wpx(X - 3 * f, Y + (Math.sin(t * 7 + j * 2) > 0 ? 1 : 0), d, al * 0.8); } else wpx(X - 2 * f, Y, d, al * 0.8); } }
}
/* the great ray: a shadow with slow wings that comes in from below, swings round between palm and canoe and is gone behind the hut. Drawn in the plane of the sea floor, so it turns as it steers */
function manta(k, s) {
  if (s.manta < 0) return; var u = Math.min(1, s.manta / 15), n = 1 - u, X = n * n * n * 38 + 3 * n * n * u * 44 + 3 * n * u * u * 72 + u * u * u * 142, Y = n * n * n * 76 + 3 * n * n * u * 36 + 3 * n * u * u * 30 + u * u * u * 40, vx = 3 * n * n * 6 + 6 * n * u * 28 + 3 * u * u * 70, vy = -3 * n * n * 40 - 6 * n * u * 6 + 3 * u * u * 10, sq = 0.62, L, S = 9 + clamp(Y - 32, 0, 34) * 0.3, fl = 1 - 0.13 * (0.5 + 0.5 * Math.sin(s.manta * 2.3)), x, y, lx, ly, v, w, f, e, g = P.gw, dark = mix(CUR[8], [8, 26, 62], 0.55), rim = g > 0.05 ? mix(CUR[9], [92, 255, 232], g) : mix(CUR[9], CUR[11], 0.25), al = 0.45 + 0.37 * P.cl, dx, dy, b;
  vy /= sq; L = Math.sqrt(vx * vx + vy * vy); vx /= L; vy /= L;
  for (y = Math.max(27, Math.floor(Y - S * 1.2)); y <= Math.min(H - 1, Y + S * 1.2); y++) for (x = Math.max(0, Math.floor(X - S * 1.4)); x <= Math.min(W - 1, X + S * 1.4); x++) { dx = x + 0.5 - X; dy = (y + 0.5 - Y) / sq; w = (dx * vx + dy * vy) / S; ly = (-dx * vy + dy * vx) / S; v = Math.abs(ly) / fl; if (v < 1) { f = 0.44 - 0.44 * Math.pow(v, 1.7) - 0.16 * Math.pow(v, 6); b = -0.46 + 0.54 * Math.pow(v, 0.6) - 0.28 * v * v * v; if (w < f && w > b) { e = f - w < 1.1 / S && v > 0.2; wpx(x, y, e ? rim : dark, e ? 0.4 * al + 0.45 * g : al); continue; } } if (v > 0.1 && v < 0.22 && w > 0.3 && w < 0.6) wpx(x, y, dark, al); else if (v < 0.75 / S && w < -0.4 && w > -1.15) wpx(x, y, dark, al * (1.25 + w * 0.7)); }
}
var TSW = [
  ['......FF..........', '.......FFF........', '....sssssFF.......', '..ssgGsgGss.......', '.sgGGsGGsgGs..fff.', 'fsgggsggsggsffffef', '.sggsgggsggsffffff', 'f.ssgggsggs...ff..', '....sssssfff......', '......ffffff......', '....fffff.........', '..ffff............'],
  ['..................', '........FFF.......', '....sssssFFF......', '..ssgGsgGss.......', 'fsgGGsGGsgGs..fff.', '.sgggsggsggsffffef', '.sggsgggsggsffffff', 'f.ssgggsggs...ff..', '....sssssffff.....', '.......ffffff.....', '.......fffff......', '.......fff........'],
  ['...........FF.....', '.........FFF......', '....ssssFFF.......', '..ssgGsgGss.......', '.sgGGsGGsgGs..fff.', 'fsgggsggsggsffffef', 'fsggsgggsggsffffff', '..ssgggsggs...ff..', '....sssssffff.....', '........fffffff...', '...........ffffff.', '..............fff.']];
function turtle(k, s) {
  if (s.turtle < 0) return; var u = s.turtle, x, y, up = 0, a, R, pal, dx, dy, v, sp, t = k.t, al = clamp(0.55 + 0.45 * P.cl, 0, 0.95) * (1 - P.fg * 0.3), c;
  /* in from under the hut, up for air in front of the canoe, down again and away under the palm */
  if (u < 9) { x = 138 - 8 * u; y = 58; } else if (u < 14) { x = 66 - 1.6 * (u - 9); y = 58; up = smooth01(u, 9, 9.6) * (1 - smooth01(u, 13, 14)); } else { x = 58 - 7 * (u - 14); y = 58 - 21 * smooth01(u, 14, 20); } if (u >= 14) x = Math.max(-14, x); x = Math.round(x); y = Math.round(y + heave(s, x, y) * -1.5);
  R = TSW[[0, 1, 2, 1][Math.floor(t * (up > 0.5 ? 0.9 : 1.7)) % 4]]; pal = { s: mix(lit(C('#6c5848'), 0.7), CUR[8], 0.25), g: mix(lit(C('#c89858'), 0.85), CUR[9], 0.12), G: mix(lit(C('#ecc47c'), 0.95), CUR[9], 0.1), f: mix(lit(C('#a8d898'), 0.9), CUR[9], 0.1), F: mix(lit(C('#6cac80'), 0.8), CUR[9], 0.18), e: [24, 32, 48] };
  if (P.cl > 0.3) for (dy = 0; dy < 3; dy++) for (dx = -7 + dy; dx < 8 - dy; dx++) wpx(x + dx + 3, y + 9 + dy, [10, 40, 90], 0.3 * P.cl * (1 - P.dk * 0.6));
  if (P.gw > 0.05) for (dx = 0; dx < 14; dx++) wpx(x + 9 + dx, y - 2 + (dx * 5 % 7), [92, 255, 232], P.gw * 0.7 * (1 - dx / 14));
  for (dy = 0; dy < R.length; dy++) for (dx = 0; dx < 18; dx++) { v = R[dy].charAt(17 - dx); if (v !== '.') wpx(x - 8 + dx, y - 5 + dy, pal[v], al); }
  if (up > 0.05) { c = P.gw > 0.3 ? [92, 255, 232] : CUR[11]; px(x - 8, y - 1, pal.f); px(x - 9, y - 1, pal.f, up); px(x - 9, y, pal.f, up); a = m1(u - 9, 1.7) / 1.7; hl(x - 12 - a * 4, y + 2, 9 + a * 8, c, 0.8 * up * (1 - a)); hl(x - 10 - a * 3, y - 3 - a, 6 + a * 6, c, 0.55 * up * (1 - a)); }
}
/* ---- the palm: a long trunk leaning out over the water, fronds with hanging leaflets ---- */
var FRO = [[-3.05, 0.6, 0], [-0.05, 0.62, 0], [-1.12, 0.9, 0], [-1.85, 0.62, 0], [-2.85, 1.02, 1], [-0.22, 1.05, 1], [-2.42, 1.05, 1], [-0.68, 1.1, 1], [-1.68, 0.75, 1]];
function palm(k, s) {
  var g = gust(k, 40), b = P.bl * (0.35 + 0.65 * g), t = k.t, sway = Math.sin(t * (0.7 + P.bl * 0.9)) * (0.6 + P.bl * 0.7), tx = CROWN[0] + sway + b * 5, ty = CROWN[1] + b * 1.6 + sway * 0.3 + 1.2 * (P.sn + P.sl * 0.6) + P.bt * 0.7, bx = 3, by = 55, qx = 23, qy = 52, i, j, u, x, y, c, q, lf = [], tr, fz = P.fg * 0.22 + P.hz * 0.12, r = 19, air = CUR[5];
  function mk(c, L, bo) { return mix(lit(c, L, bo), air, fz); }
  function p(x, y, c) { x = Math.round(x); y = Math.round(y); if (x < 0 || y < 0 || x >= W || y >= H) return; var i = (y * W + x) * 3; fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; }
  for (i = 0; i < 5; i++) { c = MT[3].d[i].slice(); for (j = 0; j < 3; j++) c[j] += (MT[3].l[i][j] - c[j]) * P.lu; lf.push(mk(c, [0.92, i > 2 ? 0.8 : 0.1 + i * 0.12, i > 2 ? 0.85 : 0.16 + i * 0.1])); } lf.push(mk(MT[8].d[4], [0.95, 0.5, 0.8])); lf.push(mk(MT[9].d[3], [0.9, 0.3, 0.5]));
  tr = [mk(MT[5].d[4], [0.95, 0.95, 0.8]), mk(MT[5].d[2], [0.88, 0.4, 0.4]), mk(MT[5].d[0], [0.85, 0.12, 0.15])];
  /* trunk, thick at the foot, ringed */
  for (i = 0; i <= 90; i++) { u = i / 90; x = (1 - u) * (1 - u) * bx + 2 * u * (1 - u) * qx + u * u * tx; y = (1 - u) * (1 - u) * by + 2 * u * (1 - u) * qy + u * u * ty; j = Math.floor(i / 5) & 1; q = u < 0.12 ? 4 : u < 0.6 ? 3 : 2; p(x, y - 1, P.sn > 0.5 && i % 7 < 4 ? lf[5] : tr[0]); p(x, y, j ? tr[1] : tr[0]); if (q > 2) p(x, y + 1, tr[j ? 2 : 1]); if (q > 3) p(x, y + 2, tr[2]); if (u > 0.6) p(x + 1, y, tr[j ? 2 : 1]); }
  var dr = 0.8 + 0.2 * (P.bt + P.sn * 0.8 + P.sl * 0.8);
  for (i = 0; i < FRO.length; i++) { q = FRO[i]; var an = q[0] + 0.05 * Math.sin(t * 0.9 + i * 1.7), up = -Math.sin(an), dx = Math.cos(an), kk = clamp(b, 0, 1) * (0.72 + 0.28 * Math.sin(t * 4.6 + i * 1.7)), rl = r * q[1], ph = 0, flu = 0.6 + P.bl * 1.2; dx += (1.1 - dx) * kk * 0.8; up = up * (1 - kk * 0.5) + (dx < 0.4 ? 0 : kk * 0.2 * Math.sin(t * 5 + i * 2)); if (Math.abs(dx) < 0.3) dx = dx < 0 ? -0.3 : 0.3;
    for (j = 0; j <= 36; j++) { u = j / 36; x = tx + dx * rl * u; y = ty - up * rl * u * 0.92 + u * u * r * dr * (q[2] ? 0.78 : 0.6) * (1 - kk * 0.55) + Math.sin(t * 2.2 - u * 3 + i) * u * flu * 0.6; var ll = Math.round(3.6 * Math.sin(PI * Math.pow(u * 0.94 + 0.03, 0.8)) * (j % 4 === 0 ? 0.3 : 1)), tn = q[2] ? 3 : 1, sw = P.sn * 0.75 > hsh(i * 7 + j * 1.3) ? 5 : P.sl * 0.55 + P.ha * 0.2 > hsh(i * 7 + j * 1.3) ? 6 : -1;  ph = kk * 1.2 + (dx > 0 ? 0.25 : -0.25); for (c = ll; c > 0; c--) p(x + ph * c, y + c, lf[c > 2 ? 0 : c > 1 ? Math.max(0, tn - 2) : Math.max(0, tn - 1)]); p(x, y, sw >= 0 ? lf[sw] : lf[Math.min(4, tn + (u > 0.15 && u < 0.7 ? 1 : 0))]); } }
  /* nuts in the heart of the crown */
  c = mk(C('#d8a45c'), [0.9, 0.7, 0.6]); q = mk(C('#8c6470'), [0.8, 0.3, 0.3]); [[-2, 2], [0, 3], [2, 2]].forEach(function (o) { p(tx + o[0], ty + o[1], c); p(tx + o[0] + 1, ty + o[1], c); p(tx + o[0], ty + o[1] + 1, c); p(tx + o[0] + 1, ty + o[1] + 1, q); });
}
/* a nut lets go: it drops, throws up a splash, and bobs away towards us */
function splash(x, y, u, h, n) { var j, hh, i, c = P.gw > 0.05 ? mix(CUR[11], '#5cffec', P.gw) : mix(CUR[11], '#ffffff', 0.4 * HWT[0]), v; if (u < 0) return; if (u < 0.8) for (j = -4; j <= 4; j++) { hh = h * Math.sin(u / 0.8 * PI) * (1 - Math.abs(j) / 5.5) * (0.4 + 0.8 * hsh(j * 3.7 + n)); for (i = 0; i < hh; i++) px(x + j * (0.7 + u), y - i, c, 0.95); } for (v = 0; v < 3; v++) { i = u - v * 0.5; if (i > 0 && i < 2.6) { j = 2 + i * 6; hh = Math.max(1, Math.round(i * 1.7)); ringe(x, y + 1, j, hh, c, 0.7 * (1 - i / 2.6)); } } }
function ringe(x, y, rx, ry, c, a) { var j, n; for (j = -Math.round(rx); j <= rx; j++) { n = Math.round(ry * Math.sqrt(Math.max(0, 1 - j * j / rx / rx))); wpx(x + j, y - n, c, a * 0.8); if (n) wpx(x + j, y + n, c, a); } }
function coconut(k, s) { var u = s.coco, x, y, c, d; if (u < 0) return; c = lit(C('#d8a45c'), [0.95, 0.75, 0.7]); d = lit(C('#805868'), [0.8, 0.4, 0.4]); if (u < 0.55) { x = CROWN[0] + 1 + u * 3; y = 34 + 46 * u * u; } else { splash(37, 48, u - 0.55, 8, 1); if (u < 1) return; x = 37 + (u - 1) * 1.3; y = 48 + (u - 1) * 1.15 - heave(s, x, y || 50) * 2 + 0.6 * Math.sin(u * 2.3); hl(x - 1, y + 2, 4, CUR[11], 0.6); } px(x, y, c); px(x + 1, y, c); px(x, y + 1, c); px(x + 1, y + 1, d); }
/* a loose frond: torn off, tumbles down the wind and is carried off over the water */
function frond(k, s) { var u = s.frond, x, y, an, i, c, d; if (u < 0) return; if (u < 1.8) { x = 42 + 21 * u; y = 30 + 7 * u + 2.2 * Math.sin(u * 5); an = u * 4; } else { x = 80 + (u - 1.8) * 8; y = 43 + (u - 1.8) * 0.5 - heave(s, x, 43) * 2; an = 0.1 * Math.sin(u * 2); } c = lit(MT[3].d[3], [0.9, 0.7, 0.7]); d = lit(MT[3].d[1], [0.85, 0.3, 0.3]); for (i = -4; i <= 4; i++) { var pt = u > 1.8 ? wpx : px; pt(x + i * Math.cos(an), y + i * Math.sin(an) * 0.8, c, 1); if (i & 1) pt(x + i * Math.cos(an) + Math.sin(an) * 1.2, y + i * Math.sin(an) * 0.8 + 1, d, 1); } if (u > 1.8) for (i = -5; i < 6; i++) wpx(x + i, y + 2, CUR[11], 0.4); }
/* ---- the empty canoe with its outrigger, tugging at the rope ---- */
function canoe(k, s) {
  var t = k.t, rough = P.wv * 0.5 + P.sw, hv = heave(s, 68, 51), hv2 = heave(s, 76, 51), tug = Math.sin(t * (0.42 + 0.3 * P.bl)) * (1.6 + 0.8 * P.bl) - P.bl * -1.2, x = Math.round(66 + tug), full = P.bt * 0.9, y = Math.round(51 - P.td * 0.3 - hv * 3.2 + Math.sin(t * 1.15) * (0.5 + rough * 0.8) + full * 1.2), tilt = clamp((hv - hv2) * 5 + Math.sin(t * 0.9 + 1) * (0.35 + rough * 0.9), -2, 2), i, j, c, v, yo, top, bot, sl, X, Y, wr, W1_ = lit(C('#ffe8b0'), [1, 0.9, 0.85]), R1 = lit(C('#ff6444'), [0.95, 0.75, 0.7], 1.2), R2 = lit(C('#c83c4c'), [0.85, 0.35, 0.4], 1.2), D = lit(C('#7c4458'), [0.8, 0.25, 0.3]), N = lit(C('#fffaf0'), [1, 0.9, 0.9]), wd = lit(C('#f0d0a0'), [0.95, 0.85, 0.8]), wk_ = lit(C('#b88c7c'), [0.85, 0.35, 0.4]), sc = lit(MT[8].d[4], [0.95, 0.5, 0.8]), gl = P.gw > 0.05 ? mix(CUR[11], '#5cffec', P.gw) : CUR[11], fz = P.fg * 0.15;
  if (fz > 0.01) { W1_ = mix(W1_, CUR[5], fz); R1 = mix(R1, CUR[5], fz); R2 = mix(R2, CUR[5], fz); }
  /* its shadow lies on the sand below, a little to the side */
  v = P.cl * (1 - P.oc * 0.8) * (1 - P.dk * 0.55) * 0.55; if (v > 0.03) { for (j = 0; j < 3; j++) for (i = -11 + j; i < 12 - j; i++) wpx(x + 5 + i + (j === 1 ? 0 : 0), 59 + j, [8, 60, 112], v); for (i = -6; i < 8; i++) wpx(x + 6 + i, 63, [8, 60, 112], v * 0.7); }
  /* hull seen upside down in still water */
  v = 0.18 + 0.5 * P.mi; for (i = -11; i < 12; i++) { wpx(x + i, y + 2, R2, v); if (Math.abs(i) < 10) wpx(x + i + (y & 1), y + 3, R1, v * 0.7); }
  /* the rope to the first post */
  sl = 2.2 - tug * 0.9; X = x + 13; Y = y - 3 + Math.round(tilt); for (i = 0; i <= 12; i++) { v = i / 12; px(X + (91 - X) * v, Y + (51 - Y) * v + Math.sin(v * PI) * clamp(sl, 0.2, 4), wd); }
  for (i = -13; i < 14; i++) { j = Math.abs(i); yo = y + Math.round(tilt * i / 13); top = -2 - (j > 9 ? Math.round((j - 9) * 0.7) : 0); bot = 1 - (j > 8 ? Math.round((j - 8) * 0.75) : 0); for (v = top; v <= bot; v++) px(x + i, yo + v, j > 11 ? N : v === top ? W1_ : v === bot ? R2 : R1); if (j < 9) px(x + i, yo - 3, full > 0.3 ? gl : D, 0.95); if (j < 9 && (i === -4 || i === 4)) px(x + i, yo - 3, wd); if ((P.sn > 0.4 || P.sl > 0.5 && (i & 3) || P.ha > 0.5 && i % 3 === 0) && j < 10) px(x + i, yo - 3 - (P.sn > 0.7 && j < 7 ? 1 : 0), sc); if (P.wv > 0.5 && i % 5 === 0) px(x + i, yo + bot + 1, gl, 0.8); }
  /* two bent poles and the float on our side */
  for (v = -1; v < 2; v += 2) { i = v * 6; yo = y + Math.round(tilt * i / 13); px(x + i, yo - 3, wd); px(x + i, yo - 2, wd); px(x + i, yo - 1, wd); px(x + i, yo, wd); px(x + i, yo + 1, wk_); px(x + i, yo + 2, wd); px(x + i, yo + 3, wk_); } yo = y + 4; for (i = -9; i < 11; i++) { px(x + i, yo + Math.round(tilt * i / 16), i < -7 || i > 8 ? N : wd); if (i > -8 && i < 9) px(x + i, yo + 1 + Math.round(tilt * i / 16), wk_); } for (i = -9; i < 11; i += 1) if (m1(i * 3 + Math.floor(t * 3), 7) < 3) wpx(x + i, yo + 2, gl, 0.6);
  hl(x - 11 - (Math.floor(t * 2) & 1), y + 2, 3, gl, 0.7); hl(x + 9 + (Math.floor(t * 2) & 1), y + 2, 3, gl, 0.7);
}
/* ---- what the hut stands on ---- */
function legs(k, s) {
  var wl = 58 - Math.round(P.td * 0.55), i, x, y, c1 = lit(C('#e8c8b0'), [0.95, 0.9, 0.85]), c2 = lit(C('#94707c'), [0.85, 0.25, 0.3]), cs = mix(c1, c2, 0.7), t = k.t, gl = P.gw > 0.05 ? mix(CUR[11], '#5cffec', P.gw) : CUR[11], h, a, X;
  for (y = 49; y < 54; y++) for (x = 90; x < 127; x++) wpx(x, y, [16, 44, 84], (0.42 - (y - 49) * 0.07));
  X = [91, 98, 108, 118, 125]; for (i = 0; i < 5; i++) { x = X[i]; h = Math.round(heave(s, x, 57) * 3); a = i === 2 ? 3 : 0; for (y = 49; y < wl - h - a; y++) { px(x, y, y < 52 ? cs : c1); px(x + 1, y, c2); } for (; y < wl + 6 - a; y++) { h = Math.round(Math.sin(y * 1.6 + t * 1.6) * 0.7); wpx(x + h, y, c2, 0.5 * (1 - (y - wl) / 9)); wpx(x + 1 + h, y, c2, 0.35 * (1 - (y - wl) / 9)); } y = wl - a - Math.round(heave(s, x, 57) * 3); hl(x - 1 - (Math.sin(t * 1.4 + i) > 0 ? 1 : 0), y, 4, gl, 0.75); }
  /* the ladder down into the water */
  c1 = lit(C('#fce0b8'), [1, 0.95, 0.95]); c2 = lit(C('#c49c88'), [0.9, 0.5, 0.5]); h = wl - Math.round(heave(s, 103, 57) * 3); for (y = 45; y < wl + 4; y++) { a = y < h ? 1 : 0.4 * (1 - (y - h) / 8); px(101, y, c1, a); px(105, y, c2, a); if (y > 47 && (y & 1) === 0) { px(102, y, c1, a); px(103, y, c1, a); px(104, y, c1, a); } } hl(100, h, 7, gl, 0.45);
}
var LO = 0;
function lamplight(k, s) {
  var want = P.dk > 0.35 || P.sw > 0.5 || P.bt > 0.6, t = k.t, i, x, y, v, d, n, c; if (s.first) s.lp = want ? 1 : 0; s.lp = clamp(s.lp + (want ? 1 : -1) * k.dt * 0.6, 0, 1); LO = s.lp * (0.55 + 0.45 * P.dk);
  if (LO > 0.02) for (y = 31; y < 58; y++) for (x = 86; x < W; x++) { i = y * W + x; d = ((x - LAMP[0]) * (x - LAMP[0]) + (y - LAMP[1] - 3) * (y - LAMP[1] - 3) * 1.4) / 430; if (d >= 1) continue; v = (1 - d) * (1 - d) * LO; if (y <= HUT.eave + 1) v *= 0.35; else if (y < 47 && Math.abs(x + 0.5 - HUT.x) > 3) v *= 0.62; else if (y > 48) v *= 0.4; if (v < 0.03) continue; v = Math.ceil(v * 8) / 8; bl3(i * 3, [255, 162 + G.sh[i] * 16, 84], v * (0.4 + 0.42 * P.dk)); }
  /* its light in the water, broken by the ripples */
  if (LO > 0.05) for (y = 52; y < H; y++) { d = Math.sin(y * 1.9 + t * 1.5) * 1.6; n = 3 + (y - 52) * 0.25 + (y & 1 ? 1.5 : 0); for (x = -n; x <= n; x++) wpx(LAMP[0] + d + x, y, [255, 196, 104], LO * (y & 1 ? 0.62 : 0.34) * (1 - (y - 52) / 22)); }
  c = lit(C('#a87860'), 0.4); d = Math.round(P.bl * 1.6 * Math.sin(t * 2.4)); x = LAMP[0] + d; px(LAMP[0], 34, c); px(LAMP[0] + Math.round(d * 0.5), 35, c); px(x, 36, c); if (LO > 0.03) puff(x + 0.5, 39, 9, '#ffc868', 0.75 * s.lp);
  for (i = 0; i < 2; i++) { px(x + i, 37, c); px(x + i, 38, mix(mix(c, '#e8f0f0', 0.5), i ? '#ffe890' : '#fff4c0', s.lp)); px(x + i, 39, mix(mix(c, '#c0c8d0', 0.3), i ? '#ffb840' : '#ffd058', s.lp)); px(x + i, 40, c); }
}
/* roof water: broken streams off the thatch when it pours, drips while it is wet or thawing */
function eaves(k, s) {
  var a = clamp(P.rn * 1.25 - 0.35, 0, 1) * (P.fl > 0.2 ? 1 : 0), i, y, x, c = mix(CUR[11], CUR[10], 0.25), v, wl = 57 - P.td * 0.5, y0; if (P.fl < 0.05 && P.sl < 0.1 && P.sn < 0.3) return;
  for (i = 0; i < 10; i++) { x = 92 + i * 3.4; y0 = 36; if (Math.abs(x - 108) < 5) { x += x < 108 ? -2 : 2; } if (a > 0.15 && (i !== 4 && i !== 5)) for (y = y0; y < y0 + (wl - y0) * Math.min(1, a * 1.5); y++) { v = wnoise(i * 9, y * 0.34 - k.t * 8); if (v < 0.62 - 0.36 * a) continue; px(x + P.bl * (y - y0) * 0.22, y, c, 0.55 + 0.35 * a); } else { v = m1(k.t * (0.55 + 0.5 * a) + hsh(i * 3.3), 1); if (hsh(i * 5.7) < Math.max(P.fl, P.sl, P.sn * 0.45)) { y = y0 + v * v * 22; if (y < wl) { px(x, y, c, 0.9); if (v > 0.5) px(x, y - 1, c, 0.5); } } } if (a > 0.3 && wnoise(i * 4, k.t * 6) > 0.4) { px(x - 1 + P.bl * 4, wl, c, 0.8 * a); px(x + 1 + P.bl * 4, wl, c, 0.8 * a); px(x + P.bl * 4, wl - 1, c, 0.6 * a); } }
}
/* what the thatch cannot hold slides off in one heavy sheet */
function slide(k, s) { var u = s.slide, i, y, c, d; if (u < 0.55 || u > 4.6) return; u -= 0.55; c = lit(P.sn > 0.4 ? MT[8].d[4] : MT[9].d[4], [0.95, 0.6, 0.85]); d = lit(P.sn > 0.4 ? MT[8].d[2] : MT[9].d[1], [0.9, 0.4, 0.6]); if (Math.max(P.sn, P.sl) > 0.3) { y = 35 + 34 * u * u; for (i = 0; i < 9; i++) { var Y = y + hsh(i * 3.3) * 2.6 - (i > 6 ? 2 : 0); if (Y < 56) { px(92 + i, Y, c); px(92 + i, Y + 1, c); if (hsh(i * 1.9) > 0.3) px(92 + i, Y + 2, d); if (hsh(i * 7.1) > 0.7) px(92 + i, Y - 2, c); } } } splash(96, 57, u - 0.78, 9, 7); }
/* the woven blind on the weather side comes down in a storm */
function blind(k, s) { if (P.bd < 0.03) return; var h = Math.round(12 * P.bd), y, x, a = lit(MT[4].d[2], [0.7, 0.4, 0.3]), b = lit(MT[4].d[0], [0.7, 0.25, 0.25]); for (y = 0; y < h; y++) for (x = 97; x < 103; x++) px(x + (y > 5 ? Math.round(Math.sin(k.t * 3 + y * 0.4) * 0.5) : 0), 34 + y, (x + (y >> 1)) & 1 ? a : b); }
/* ---- falling things and what they do to the water ---- */
function falling(k, s) {
  var i, q, j, a, dt = k.dt, t = k.t, R = s.rn || (s.rn = []), c = mix(CUR[11], '#e0ecff', 0.3), n, sl = P.bl * 0.5 + 0.03, Lh, x, y, rn = clamp((P.rn - 0.12) * 1.15, 0, 1), st = clamp((P.st - 0.25) * 1.35, 0, 1), hl = clamp((P.hl - 0.25) * 1.35, 0, 1), fk = clamp((P.fk - 0.25) * 1.35, 0, 1), dry = function (x, y) { return y > 34 && y < 48 && x > 97 && x < 119; };
  /* rings: in steady rain the whole lagoon is dimpled */
  var g = s.rg || (s.rg = []); if (!g.length) for (i = 0; i < 60; i++) g.push([hsh(i * 3.7) * 128, 27 + hsh(i * 8.3) * 36, hsh(i * 5.1), hsh(i * 1.7) < P.dm]);
  for (i = 0; i < 60; i++) { q = g[i]; q[2] += dt * (0.62 + 0.25 * hsh(i)); if (q[2] >= 1) { q[2] = 0; q[0] = Math.random() * 128; q[1] = 27 + Math.pow(Math.random(), 0.8) * 36; q[3] = Math.random() < P.dm; } if (!q[3]) continue; x = Math.floor(q[0]); y = Math.floor(q[1]); if (y > 63 || WET[y * W + x] !== 1) continue; var big = 2.4 + (y - 24) * 0.12, rx = Math.max(1, Math.round((0.3 + q[2]) * big * 0.8)), ry = Math.round(q[2] * big * 0.38); a = 0.95 * (1 - q[2] * q[2]) * (x < 52 && y > 52 ? 0.55 : 1); if (rx < 2) { px(x - 1, y, c, a); px(x + 1, y, c, a); } else for (j = -rx; j <= rx; j++) { n = Math.round(ry * Math.sqrt(1 - j * j / rx / rx)); px(x + j, y - n, c, a * 0.75); if (n) px(x + j, y + n, c, a); } if (q[2] < 0.2) px(x, y - 1, c, 0.9); }
  if (!R.length) for (i = 0; i < 130; i++) R.push({ x: hsh(i * 3.3) * 150 - 20, y: hsh(i * 5.1) * 70, g: 27 + hsh(i * 9.7) * 37, on: hsh(i * 1.9) < rn, r: hsh(i * 1.9), d: i % 3 });
  for (i = 0; i < 130; i++) { q = R[i]; a = (q.d ? 58 : 44) * (0.9 + q.r * 0.2); q.y += a * dt; q.x += a * sl * dt; if (q.y > q.g) { if (q.on && q.x > 0 && q.x < W && P.bt > 0.2 && !dry(q.x, q.g)) { px(q.x - 1, q.g - 1, c, 0.8); px(q.x + 1, q.g - 1, c, 0.8); px(q.x, q.g, c, 0.7); } q.y = -4 - Math.random() * 14; q.x = Math.random() * (W + 68 * sl) - 60 * sl; q.g = 27 + Math.random() * 37; q.on = Math.random() < Math.max(rn, SQ[clamp(Math.floor(q.x) + 30, 0, 199)]); } if (!q.on) continue; Lh = Math.round((q.d ? 4 : 2) + P.bt * 4); for (j = 0; j < Lh; j++) { x = Math.floor(q.x - j * sl); y = Math.floor(q.y - j); if (x >= 0 && x < W && y >= 0 && y < H && !dry(x, y)) bl3((y * W + x) * 3, c, (q.d ? 0.6 + 0.16 * P.bt : 0.34) * (1 - j / Lh * 0.6)); } }
  var F = s.fk || (s.fk = []); if (!F.length) for (i = 0; i < 80; i++) F.push({ x: hsh(i * 4.1) * W, y: hsh(i * 6.3) * 64, on: hsh(i * 2.3) < fk ? 1 : i < 60 && hsh(i * 2.3) < st ? 2 : 0, v: 5 + hsh(i) * 4, b: i % 3 === 0 }); var wc = mix(lit([255, 255, 255], 0.95), '#ffffff', 0.4), sc_ = mix(wc, CUR[5], 0.15);
  for (i = 0; i < 80; i++) { q = F[i]; q.y += dt * (q.on === 2 ? 30 : q.v); q.x += dt * (1 + P.bl * 20) * (q.on === 2 ? 2 : 1); if (q.y > (q.b ? 63 : 34 + 29 * hsh(i * 8))) { q.y = -2 - Math.random() * 8; q.x = Math.random() * 132 - 4; n = Math.random(); q.on = n < fk ? 1 : i < 60 && Math.random() < st ? 2 : 0; } if (!q.on) continue; x = q.x + (q.on === 1 ? Math.sin(t * 0.8 + i) * 2 : 0); y = q.y; if (dry(x, y)) continue; if (q.on === 2) { px(x, y, sc_, 0.9); px(x, y - 1, sc_, 0.6); if (q.b) { px(x + 1, y, sc_, 0.8); px(x, y - 2, sc_, 0.35); } } else { px(x, y, wc, 0.95); if (q.b) { px(x + 1, y, wc, 0.8); px(x, y + 1, wc, 0.8); px(x + 1, y + 1, wc, 0.6); } } }
  /* hail: white balls bounce on sand and roof; in the water each throws up a little crown */
  var sh_ = mix(wc, '#7890b8', 0.6), Q = s.hb || (s.hb = []), land_ = function (q) { q.x = Math.random() * W; q.g = q.x < 30 && Math.random() < 0.75 ? 48 + Math.random() * 15 : 28 + Math.random() * 35; if (Math.abs(q.x - 108) < 15) q.g = Math.random() < 0.75 ? 22 + Math.abs(q.x - 108) * 0.85 : 58 + Math.random() * 5; }; if (!Q.length) for (i = 0; i < 48; i++) { q = { v: 58, b: 0, on: hsh(i * 3.9) < hl * 0.75, k: 0, c: 0 }; land_(q); q.y = q.g * hsh(i * 5.9); Q.push(q); }
  for (i = 0; i < 48; i++) { q = Q[i]; if (q.c > 0) { q.c -= dt * 2.6; if (q.on) { a = 1 - q.c; j = 1 + Math.round(a * 2); px(q.x - j, q.g - 1 - Math.sin(a * PI) * 2, '#ffffff', 0.95); px(q.x + j, q.g - 1 - Math.sin(a * PI) * 2, '#ffffff', 0.95); px(q.x, q.g - 1 - Math.sin(a * PI) * 3.4, '#ffffff', 0.95); px(q.x, q.g, wc, 0.8); } if (q.c <= 0) { q.y = -3 - Math.random() * 24; land_(q); q.v = 58; q.b = 0; q.rl = q.rf = 0; q.on = Math.random() < hl * (s.burst >= 0 ? 1 : 0.65); } continue; }
    if (q.rl > 0) { q.rl -= dt; if (q.rf) { q.y += 13 * dt; q.x += (q.x < 108 ? -1 : 1) * 15 * dt * Math.min(1, (1 + Math.abs(q.x - 108)) / 5); if (q.y >= 35) { q.rl = 0; q.rf = 2; q.g = 57 + hsh(i) * 4; q.v = 14; q.b = 2; q.k = 0; } } else { q.x += q.k * Math.min(1, q.rl) * dt; q.y = q.g; if (q.rl <= 0) q.c = 0.01; } if (q.on && WET[clamp(Math.floor(q.y), 0, 63) * W + clamp(Math.floor(q.x), 0, 127)] !== 1) { px(q.x, q.y, '#ffffff'); if (q.rf || q.rl > 0.35) { px(q.x + 1, q.y, wc); px(q.x + 1, q.y + 1, sh_); } px(q.x, q.y + 1, sh_); } continue; }
    q.v += 130 * dt * (q.b ? 1 : 0); q.y += q.v * dt; q.x += dt * (q.b ? q.k : 7); if (q.y >= q.g && q.v > 0) { n = WET[clamp(Math.floor(q.g), 0, 63) * W + clamp(Math.floor(q.x), 0, 127)]; if (n === 1) { q.c = 1; continue; } else if (q.g < 36 && Math.abs(q.x - 108) < 15.5 && !q.rf) { q.y = q.g; q.rf = 1; q.rl = 3; continue; } else if (q.b > 1) { q.rf = 0; q.y = q.g; q.rl = 1.6; q.k = (q.k < 0 ? -1 : 1) * (7 + 8 * hsh(i * 1.3)); continue; } else { q.y = q.g; q.b++; q.v = q.b === 1 ? -34 : -18; q.k = (Math.random() - 0.5) * 26; } } if (!q.on || q.rf !== 2 && dry(q.x, q.y)) continue; px(q.x, q.y, '#ffffff', 1); px(q.x + 1, q.y, wc, 1); px(q.x, q.y + 1, wc, 1); px(q.x + 1, q.y + 1, mix(wc, '#90b0d0', 0.4), 1); }
}
/* the whole state in one fixed shape */
function ST() { var i, q = 'dd dt gt hr ka lp sp wp cy nx ec swt sn_ pend'.split(' '); for (i = 0; i < q.length; i++) this[q[i]] = 0.5; this.sc = this.et = ''; this.first = false; this.wt = this.hw = this.g = this.sws = this.rn = this.rg = this.lf = this.hb = this.fk = null; this.bow = undefined; this.manta = this.turtle = this.coco = this.rift = this.squall = this.burst = this.slide = this.frond = -1; }
/* every branch of the big loops runs a few times right after the maps are built, so no later change of weather meets cold code */
function warmup(c, o) { var s = new ST(), i, n, w, q, r = Math.random, d = 7; Math.random = function () { d = (d * 16807) % 2147483647; return d / 2147483647; }; for (n = 0; n < 16; n++) { var k = wk(c, o); frame(k, s, o); for (w in s.wt) s.wt[w] = n & 1 ? 1 / 12 : w === WX[n % 12] ? 0.6 : 0.4 / 11; s.hw = n % 3 ? [0.3, 0.4, 0.3] : [0, 0.5, 0.5]; for (q in SLOW) s.g[q] = q === 'td' ? 2 : 0.7; s.lp = 0.8; s.ka = 5; s.pend = 2; s.manta = s.squall = s.turtle = 6; s.coco = s.slide = s.rift = s.frond = 1; } Math.random = r; }
function frame(k, s, o) {
  var f, i, a; k.s = s; state(k, s, o); events(k, s); P.gw = s.hw[2] * clamp(s.wt.clear + s.wt.windy * 0.8 + s.wt.partly * 0.7 + s.wt.lightning * 0.55 + s.wt.cloudy * 0.3, 0, 1);
  storm_(k, s); heaven(k, s); f = flash(k, s); if (s.sfr.on) STORMF.draw(s.sfr, fb, W, H, s.hw, [CUR[0], CUR[1], CUR[2]], null, null);
  if (s.bow !== undefined) { s.bow += k.dt; if (s.bow > 90) s.bow = undefined; } a = s.bow === undefined ? 0 : smooth01(s.bow, 5, 11) * (1 - smooth01(s.bow, 80, 90)) * s.hw[0] * (s.wt.clear + s.wt.partly); bow_(66, 44, 38, 5, a * 0.5, 26);
  capcloud(k, s, 0); ramps(k, s); land(k, s);
  if (f.a > 0.01) for (i = 27 * W; i < NP; i++) if (WET[i] && G.st[((i / W | 0) & 63) * 256 + (i & 127)] > 0.48) bl3(i * 3, [244, 240, 255], f.a * 0.35 * Math.max(0, 1 - Math.abs(i % W - f.x) / 44));
  falls(k); capcloud(k, s, 1); lowcloud(k, s); plumes(k, s); fish(k, s); manta(k, s); turtle(k, s); smoke(k, s); mist(k, s);
  legs(k, s); lamplight(k, s); blind(k, s); slide(k, s); coconut(k, s); canoe(k, s); frond(k, s); palm(k, s); eaves(k, s); falling(k, s); s.first = false;
}
W3.add({ id: 'lagoon', name: 'Lagoon', how: 'Cycled turquoise ramps and a moving net of light on the sand; swells run in over the reef and rock an empty canoe beside a hut on stilts, volcanic peaks with a waterfall behind; a great ray, a turtle, a falling coconut, rain curtains and glowing plankton take their turns', ev: [], draw: function (c, o) {
  if (!G) { build(); warmup(c, o); } frame(wk(c, o), c.st.lgn || (c.st.lgn = new ST()), o);
} });
