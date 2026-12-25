/* Waterfall Gorge, twelve weathers, nobody there. One mighty fall in three drops fills a mossy gorge: ropes of water with wet rock between them, a second fall
   far behind a rock arch, side ribbons down basalt columns, a jade pool, an old rope bridge, a fallen trunk, great ferns in front.
   The place is painted once into maps (material, shade, height for snow, light at each hour); each frame builds one palette and sends it through them.
   Water is colour cycling: a tileable strip of streaks runs through maps of "how far along the drop"; how much of it shows is a threshold against the strength of the river. */
var WX = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
/* materials, six shades dark to light; l = lush after rain */
var MT = [null,
  { z: 0.8, d: '78b0bc 88c0bc 98ccc0 acd8c4 c4e4d0 d8f0dc' },                                                  /* 1 far ridge */
  { z: 0.5, d: '2f7c74 3a9076 4ca878 68c07c 94d888 c0eca0', l: '247468 2c8c68 38a868 54c46c 88de74 bcf090' },   /* 2 trees on the rim */
  { z: 0.3, d: '5c7098 6c82a6 7e94b2 94a8c0 b0c0d0 d0dae2', l: '4c6494 5a74a2 6c88b0 82a0c0 a0bcd2 c4dae6' },   /* 3 cliff on the left */
  { z: 0.25, d: '56649a 6676a8 7a8ab6 94a2c6 b4c0d8 d8e0ec', l: '465894 566aa2 6a80b2 849ac4 a6bad8 cce0f0' },  /* 4 basalt */
  { z: 0.35, d: '3c5c8c 466a98 5278a2 6088ae 789cbc 98b8cc' },                                                 /* 5 wet wall behind the fall */
  { z: 0.2, d: '2c8864 389c60 50b45c 78cc5c a8e068 dcf490', l: '1c7c5c 28945a 3cb458 64d058 9cea60 d8fc8c' },   /* 6 moss */
  { z: 0.62, d: '7cb4c8 8cc4cc 9cd0cc b0dcd0 c8e8d8 e0f4e4' },                                                 /* 7 the bright valley behind the arch */
  { z: 0.1, d: '62749c 7686ac 90a0be aebccf ccd6e0 e8eef0', l: '50669a 6278aa 7a92bc 9cb2ce c0d2e2 e4f0f6' },   /* 8 boulders */
  { z: 0, d: '247c5c 30945c 46ae58 6cc85a a0de68 d8f498', l: '187258 208c58 30aa56 58c858 94e462 d4fa90' },     /* 9 ferns */
  { z: 0.05, d: '7c6484 94788e ae929c c8aeac deccc0 f0e4d8' },                                                 /* 10 old wood */
  { z: 0.06, d: '9cb4e4 b4c8f0 ccdcf8 e0ecff f2f8ff ffffff' },                                                 /* 11 snow */
  { z: 0.06, d: '849cb8 98aec6 acc0d2 c2d2de d8e4ea eef4f6' },                                                 /* 12 slush */
  { z: 0.1, d: '68b0e4 88c8f2 a4dafa c0e8ff dcf4ff ffffff' },                                                  /* 13 ice */
  { z: 0.1, d: '88b8e0 a8d0f0 c4e0f8 dceeff eef8ff ffffff' },                                                  /* 14 hail */
  { z: 0.3, w: 1, d: '2068ac 2e92bc 4cbcbc 8ce0d0 d0f8ec ffffff', g: '3870a4 5890bc 84b4d4 b0d2e6 dcecf4 fcfeff', m: '94685a b4866c d0ab90 e6ceb6 f6e8da ffffff' }, /* 15 the fall: deep blue, jade, white; g under cloud, m in flood */
  { z: 0.12, w: 1, d: '1c84a4 28a0ac 40b8b0 6cd0bc a8e8d4 f0fff8', g: '4c84a0 5c96ae 70a8ba 8cbecc b0d6de e4f4f6', m: 'a47c6c b8907c cca68e dec0a4 eedabf fff2e0' }, /* 16 the pool */
  { z: 0.62, w: 1, d: '78bcd4 90ccd8 acdce0 c8ecea e4f8f4 ffffff', g: '90b4c8 a0c2d2 b4d0dc cadfe7 e0eef2 ffffff', m: 'b8a4a4 c8b4ac d8c6ba e6d8cc f2eae0 ffffff' }]; /* 17 the far fall */
var DW = ['6c64a8 a07cb0 e09c94 ffc890 ffe6b8 fffaec', '3c549c 4c70b4 6890c8 90b4dc bcd4ee e8f2fc', '20387c 3458a0 5c84c4 90b4e4 c8e0fc ffffff'].map(function (l) { return l.split(' ').map(function (h) { return C('#' + h); }); });
var MN = MT.length, NM = MN * 24;
MT.forEach(function (m) { if (m) ['d', 'l', 'g', 'm'].forEach(function (q) { if (m[q]) m[q] = m[q].split(' ').map(function (h) { return C('#' + h); }); }); });
/* numbers of each weather: v strength of the fall, bl wind, mu mud, ice, ff side ribbons, fg fog, hz haze, oc overcast, ms storm mass, th far thundercloud, lu lush,
   gw grey water, su direct sun or moon, sn snow, ha hail, sl slush, fl flood, sh moving cloud shadow, rn rain, hl hail, st sleet, fk flakes, sp blown spray */
var NUM = {
  clear: { v: 0.6, ff: 0.2, su: 1 },
  partly: { v: 0.66, bl: 0.1, ff: 0.2, su: 0.9, sh: 1, lu: 0.3 },
  windy: { v: 0.54, bl: 1, ff: 0.14, su: 1 },
  cloudy: { v: 0.7, ff: 0.3, oc: 0.85, gw: 0.7 },
  fog: { v: 0.66, ff: 0.2, fg: 1, gw: 0.5, oc: 0.2, su: 0.3 },
  rain: { v: 0.86, ff: 0.66, oc: 1, gw: 0.35, lu: 1, hz: 0.25, rn: 0.5, fl: 0.15 },
  downpour: { v: 1.3, ff: 1, mu: 1, oc: 0.8, gw: 0.5, lu: 0.7, hz: 0.5, rn: 1, fl: 1 },
  hail: { v: 0.72, ff: 0.35, oc: 0.4, ms: 0.45, su: 0.6, hl: 1, ha: 1, bl: 0.12 },
  sleet: { v: 0.72, ff: 0.2, oc: 1, gw: 1, st: 1, sl: 1, ice: 0.45, hz: 0.3, bl: 0.12 },
  snow: { v: 0.2, oc: 0.35, gw: 0.4, fk: 1, sn: 1, ice: 1, hz: 0.15, su: 0.5 },
  lightning: { v: 0.53, ff: 0.05, th: 1, su: 0.6 },
  storm: { v: 1.02, bl: 0.8, ff: 0.8, mu: 0.12, oc: 0.6, ms: 1, gw: 0.9, lu: 0.4, rn: 0.8, fl: 0.45, hz: 0.2, sp: 1 }
};
var KEYS = ['v', 'bl', 'mu', 'ice', 'ff', 'fg', 'hz', 'oc', 'ms', 'th', 'lu', 'gw', 'su', 'sn', 'ha', 'sl', 'fl', 'sh', 'rn', 'hl', 'st', 'fk', 'sp'], SLOW = ['sn', 'ha', 'sl', 'fl', 'ice', 'ff', 'mu', 'v'], UP = [14, 13, 13, 14, 10, 11, 9, 9];
/* light of each weather by day, dusk, night: sky top, middle, foot | shade | light | air | cloud dark, cloud lit */
var LT = {
  clear: ['4aa4f0 84c8f8 cdebfc b0c4f0 fffaec dceefa c0d4f0 ffffff', '2c5490 a87c94 ffc878 6c6cb0 ffcc94 f0b8a8 7c4c88 ffb070', '0a1440 162a68 3a5aa0 40589c c8e0ff 5068a8 26387c 6880c0'],
  partly: ['3c94ea 78bcf6 c0e2fc a4b8ec fff6dc d0e4f8 a4bce4 ffffff', '2c7490 7cacb0 ffd8b0 5870a4 ffd4a8 ecd0c0 5c6ca0 ffe4b8', '14184c 343c84 6870b8 4c549c d4d8ff 6874b8 505aa8 a4b0e8'],
  windy: ['2478e0 58a8f4 b0dcfc a8bcf0 fffce8 d0e8fc b8d0f4 ffffff', '4c2464 c04468 ff9c70 74488c ffa07c e88c84 8c2c60 ffa878', '06242c 104c58 3c8c8c 306068 b8f4e8 408484 184450 6cb4ac'],
  cloudy: ['a8b4cc bcc6da d2dae6 b8c2dc eceef6 ccd4e4 98a6c4 dce2ee', '46506c 6c7490 f0c4a0 6c7aa0 f0ccb0 a0a0b4 404a68 a8a0b0', '161c30 28324c 4c5a78 4c5c80 a8bcdc 56647c 20283e 48566f'],
  fog: ['c4d0dc d2dce4 e0e6ea c4d0e0 f6f2ea dbe4ec c0ccd8 eceff2', '94809c d49c94 fcc89c 9480a0 ffd0a0 ecb4a0 a88898 fcd0a8', '2c3c50 4c6c84 7ca4b8 40586f d4f0ff 6c90a8 3c5068 98b8cc'],
  rain: ['7c90b0 94a8c4 b0c2d4 a4b8d4 d8e4f0 b0c4d6 6c80a4 a8bad0', '1c4450 34686c 9cc8a0 4c7c84 c0e4c4 6ca09c 1c4048 5c948c', '081c2c 103440 2c6064 24646c 84d0c0 38706c 0a222c 285458'],
  downpour: ['66768e 8090a6 a4b2c0 98a4c0 ccd4de acb6c6 566684 94a2ba', '20264c 3c4478 8c94cc 5c64a4 b8bcf4 7c84b8 1c2248 646cac', '080c20 141c40 34447c 344284 94acee 465694 0a0e26 3a4a88'],
  hail: ['4a8cac 88c0cc ddf2e4 a8c4d4 fcfff0 d4eae8 5c8ca8 e4f4f0', '1c2c48 58688c fcd8a4 506890 ffe0b4 d0c4b8 2c3c60 c8b094', '0c2440 1c4c74 58a0c4 386894 c4eeff 5c94b4 12304c 5498bc'],
  sleet: ['8c9aa8 a0acb8 b8c4cc a4b2c4 d2dce4 b4c0ca 7c8a9a b4c0ca', '40484c 646c6c c0bca0 70808a d0d0ba 9ca49c 363e42 8c9088', '141a1e 263236 50666a 4a6068 acc8cc 5c7478 182024 465a5e'],
  snow: ['94b4dc b4cdec dce9f6 b4c8ec ffffff d8e6f6 a8c0e0 f4f9ff', '3450a0 7c88cc f8c0cc 6c84cc ffd0d4 b4b4e0 5c70b4 f8c8d4', '101c50 203c88 4c78c4 3c60b0 d4e8ff 5c84c8 2c4890 84a8e4'],
  lightning: ['7c78f4 c8b0ff ffe4c8 989cf0 fff0f0 dcc8f4 5c50a8 fff4f8', '34205c b0507c ffc890 543a88 ffc0a4 b06c90 3c2464 ffac90', '0c0820 28184c 6c4c9c 48388c c0a4ff 584088 241a54 a088e0'],
  storm: ['3c4c64 b4bc98 fff0b4 6c80a6 c8d8e2 8c9ca8 3c4a64 7c8c98', '182838 3c5464 f0a868 405e78 f0bc98 687484 142434 5c6c74', '040a10 101e28 4c7c78 285058 a0e4d0 34585c 060c12 2c4c50']
};
for (var q0 in LT) LT[q0] = LT[q0].map(function (l) { return l.split(' ').map(function (h) { return C('#' + h); }); });

/* ================= the place ================= */
var G = null, OX = 40, FWD = 80; /* the fall has maps of its own: 80 wide from x 40 */
/* the ropes of the fall, lip to pool: x at the lip, x at the pool, half width above and below, how strong the river must be, its own two ledges */
var RP = [[80, 78.5, 3.3, 4.6, 0, 30, 43], [73.6, 69.8, 2.1, 3.2, 0.12, 25, 40], [87, 88.8, 2.2, 3.4, 0.16, 33, 47], [91, 95.5, 1.2, 2, 0.42, 26, 38], [70.4, 64.8, 1.2, 2, 0.5, 29.5, 45], [76.8, 74, 0.9, 1.5, 0.74, 35, 42], [83.8, 84, 0.9, 1.5, 0.7, 28, 46]], RN = RP.length;
/* where a rope is at height y: each ledge throws it a little further out */
function ropeX(q, y) { var f = (y - 16) / 39, o = q[1] - q[0], a = smooth01(y, q[5], q[5] + 4), b = smooth01(y, q[6], q[6] + 4); return q[0] + o * (0.24 * f + 0.38 * a + 0.38 * b) + 0.35 * Math.sin(y * 0.31 + q[0]); }
function ropeW(q, y) { var w = q[2] + (q[3] - q[2]) * (y - 16) / 39, n; for (n = 5; n < 7; n++) { if (y >= q[n] && y < q[n] + 2) w *= 1.18; else if (y >= q[n] + 2 && y < q[n] + 5) w *= 0.86; else if (y < q[n] && y > q[n] - 3) w *= 1.08; } return w; }
function rimL(x) { return x < 24 ? 16.5 + x * 0.12 + 0.9 * Math.sin(x * 0.7) * Math.sin(x * 0.21) : x < 48 ? 19.4 + 1.2 * Math.sin((x - 24) / 24 * PI) : 19.4 - 5.4 * smooth01(x, 47, 61); }
function archR(y) { return 41.5 - Math.pow(clamp((37 - y) / 11, 0, 1), 2.1) * 13 + Math.sin(y * 0.55) * 0.8; } /* right side of the opening */
function archL(y) { return 15.5 + Math.pow(clamp((38 - y) / 12, 0, 1), 1.7) * 10 + Math.sin(y * 0.6 + 1) * 0.7; }
function shore(x) { return x < 16 ? 52.6 - 0.6 * Math.sin(x * 0.5) : x < 42 ? 49.4 : x < 56 ? 52.2 + 0.7 * Math.sin(x * 0.8) : x < 100 ? 53.4 : 55 + (x - 100) * 0.2 + Math.sin(x * 0.6); }
/* chiselled rock: long upright blocks, each with one tone, lit on the left, a dark crack on the right */
function block(x, y, su, sv, sd) {
  var u = x / su + wnoise(y * 0.07 + sd, 3) * 0.9, v = y / sv, xi = Math.floor(u), yi = Math.floor(v), a = 9, b = 9, i, j, h, e, dx, dy, d, bx = 0, by = 0;
  for (j = -1; j < 2; j++) for (i = -1; i < 2; i++) { h = (xi + i) * 13.7 + (yi + j) * 71.3 + sd; dx = u - (xi + i) - 0.2 - 0.6 * hsh(h); dy = v - (yi + j) - 0.2 - 0.6 * hsh(h + 5.1); d = dx * dx + dy * dy; if (d < a) { b = a; a = d; e = h; bx = dx; by = dy; } else if (d < b) b = d; }
  return { t: hsh(e + 9), e: Math.sqrt(b) - Math.sqrt(a), x: bx, y: by };
}
/* basalt: columns left to right [x, width, top], back row and the stepped front row */
var COL = [[93, 4, 17], [97, 5, 14], [102, 4, 12.5], [106, 5, 14.5], [111, 5, 11.5], [116, 4, 13], [120, 5, 10.5], [125, 4, 12]], COF = [[99, 5, 47], [104, 5, 43], [109, 5, 45], [114, 5, 38], [119, 5, 34], [124, 5, 36]];
function colAt(L, x) { for (var n = L.length - 1; n >= 0; n--) if (x >= L[n][0] && x < L[n][0] + L[n][1]) return n; return -1; }
function colShade(u, w, y, n) { var v = u === 0 ? 4 : u === 1 ? 3 : u >= w - 1 ? 0 : 2; if (m1(y + n * 5, 11) === 0) v = Math.max(0, v - 1); else if (m1(y + n * 5, 11) === 1 && u < 3) v = Math.min(5, v + 1); return v; }
/* boulders: x, y of the waterline, half width, height, seed */
var BD = [[47, 54, 6, 5, 1], [4, 54, 6, 4, 2], [60.5, 58.5, 6, 4.6, 3], [98, 60, 5, 5, 4], [13.5, 52.5, 3, 2.4, 5]];
function rock(m, sh, q) {
  for (var x = Math.floor(q[0] - q[2]); x <= q[0] + q[2]; x++) { var u = (x - q[0]) / q[2], top = q[1] - q[3] * Math.pow(Math.max(0, 1 - Math.pow(Math.abs(u + 0.12), 2.4)), 0.55) * (0.82 + 0.3 * wnoise(x * 0.45, q[4] * 7)), y, f;
    for (y = Math.round(top); y < q[1]; y++) { if (x < 0 || x > 127) continue; f = (y - top) / q[3]; m[y * W + x] = 8; sh[y * W + x] = f < 0.3 ? (u < 0.35 ? 5 : 4) : f < 0.62 ? (u < -0.1 ? 4 : 2) : u < -0.3 ? 2 : 1; if (hsh(q[4] * 3.3) > 0.3 && f < 0.24 && u > -0.75 && u < 0.5) { m[y * W + x] = 6; sh[y * W + x] = u < 0 ? 5 : 4; } } }
}
function build() {
  var x, y, i, j, n, d, f, v, a, b, r, q, h, m = new Uint8Array(NP), sh = new Uint8Array(NP), top, B;
  G = { m: m, sh: sh, z: new Float32Array(NP), sn: new Float32Array(NP).fill(9), sl: new Float32Array(NP).fill(9), ha: new Float32Array(NP).fill(9), fl: new Float32Array(NP).fill(9), L: [new Uint8Array(NP), new Uint8Array(NP), new Uint8Array(NP)], pb: new Float32Array(NP), pa: new Float32Array(NP), pp: new Float32Array(NP), ip: new Float32Array(NP).fill(9), ik: new Uint8Array(NP), nb: new Float32Array(256 * 64), st: new Float32Array(256 * 64), tx: new Float32Array(128 * 64), ed: new Uint8Array(NP) };
  /* tileable clouds of noise and the strip of streaks that every fall uses */
  for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) {
    a = smooth01(x / 256, 0.75, 1); b = smooth01(y / 64, 0.7, 1);
    r = function (sx, sy, o) { return (wfbm(x * sx, y * sy + o) * (1 - a) + wfbm((x - 256) * sx, y * sy + o) * a) * (1 - b) + (wfbm(x * sx, (y - 64) * sy + o) * (1 - a) + wfbm((x - 256) * sx, (y - 64) * sy + o) * a) * b; };
    G.nb[y * 256 + x] = r(0.075, 0.13, 7); G.st[y * 256 + x] = r(0.022, 0.17, 3); }
  for (y = 0; y < 128; y++) for (x = 0; x < 64; x++) { b = smooth01(y / 128, 0.75, 1); a = hsh((x >> 1) * 3.3) * 40; G.tx[y * 64 + x] = clamp((wnoise((x >> 1) * 1.7, y * 0.11 + a) * (1 - b) + wnoise((x >> 1) * 1.7, (y - 128) * 0.11 + a) * b - 0.5) * 1.35 + 0.5, 0, 1); }
  /* ---- land ---- */
  for (x = 0; x < W; x++) for (y = 0; y < H; y++) {
    i = y * W + x; h = 0; v = 2;
    /* the ridge far away in the saddle */
    a = 17.4 - 1.8 * wnoise(x * 0.16, 4) - 1.1 * hsh((x >> 1) * 1.7); if (x < 66 && y >= a) { h = 1; v = y < a + 1 ? 4 : y < a + 2.5 ? 3 : 2; }
    /* cliff on the left with its arch */
    top = rimL(x); if (x < 65 && y >= top && y < shore(x)) {
      h = 3; B = block(x, y, 7.5, 13, 3); v = 1.3 + B.t * 2.1 - B.x * 1.7 - (B.e < 0.1 ? 1.2 : 0) - B.y * 0.8; if (y > 46) v -= 0.6;
      if (y > 25 && x > archL(y) && x < archR(y)) { h = 7; v = 2.6 + (y - 26) * 0.05 + (wnoise(x * 0.35, y * 0.12) - 0.5) * 2.2; if (x > 34) v -= 0.8; if (y > 44 - 1.6 * hsh((x >> 1) * 2.3)) { h = 1; v = y > 46 ? 1 : 2; } }
      else if (y > 22 && x > archL(Math.max(26, y)) - 2.2 && x < archR(Math.max(26, y)) + (y < 38 ? 1.8 : 1.2) && y > 24.4) v = x > 30 ? 0.4 : 1; /* the dark underside */
      a = 1.4 + 1.8 * wnoise(x * 0.4, 9) + (hsh(x * 2.9) > 0.6 ? 1.6 : 0); if (y < top + a) { h = 6; v = y < top + 1 ? 5 : y < top + 2 ? 3.6 : 2; }
      /* moss drapes on two broken ledges and round the foot */
      [[0, 13, 28, 0.12], [44, 60, 32, -0.1], [2, 16, 41, -0.05], [43, 56, 44.5, 0.1]].forEach(function (g, n) { var t = g[2] + (x - g[0]) * g[3] + Math.sin(x * 0.5 + n) * 0.6, l = 1.6 + 3.4 * wnoise(x * 0.55, n * 6 + 2) * (hsh((x >> 1) * 4.7 + n) > 0.35 ? 1 : 0.4); if (h === 3 && x >= g[0] && x < g[1] && y >= t && y < t + l) { h = 6; v = y < t + 1 ? 4.6 : y < t + 2 ? 3.2 : 1.6 + hsh(x * 3.1) * 1.2; } });
    }
    /* wet wall behind the fall */
    if (x >= 58 && x < 103 && y >= 14.6 + 0.8 * Math.sin(x) && y < 55) { if (!(x < 62 && h === 6) && !(x < 62.5 + 1.6 * Math.sin(y * 0.4))) { h = 5; B = block(x, y, 4.6, 9, 8); v = 0.6 + B.t * 2.6 - B.x * 1.2 - (B.e < 0.12 ? 0.8 : 0); } }
    /* basalt */
    n = colAt(COL, x); if (n >= 0 && y >= COL[n][2]) { b = COL[n]; h = 4; v = colShade(x - b[0], b[1], y, n) - (y > 40 ? 0.5 : 0); a = 1.2 + 1.6 * hsh(x * 5.3) + (hsh(x * 1.9) > 0.7 ? 2 : 0); if (y < b[2] + a) { h = 6; v = y < b[2] + 1 ? 5 : 3 - (x - b[0] > 2 ? 1 : 0); } if (y > 23 + n && y < 23 + n + 3.4 * wnoise(x * 0.6, 5) && n % 3 === 1) { h = 6; v = 3 - (y - 23 - n); } }
    n = colAt(COF, x); if (n >= 0 && y >= COF[n][2] && y < 63) { b = COF[n]; h = 4; v = colShade(x - b[0], b[1], y, n + 3) + 0.3; a = 1.8 + 1.2 * hsh(x * 7.3) + (hsh(x * 2.9) > 0.72 ? 2 : 0); if (y < b[2] + a) { h = 6; v = y < b[2] + 1 ? 5 : y < b[2] + 2 ? 4 : 2; } }
    /* the river comes to the lip between two banks, out of the hills behind */
    if (x > 57 && x < 104 && y < 18) { a = 80.5 + (16 - y) * 0.7 + (y < 13 ? (13 - y) * 1.6 : 0); b = 10.8 - (16 - y) * 1.25; f = x < a ? 12.2 - 1.6 * smooth01(x, 60, 70) + 0.8 * Math.sin(x * 0.9) : 11.4 + 0.8 * Math.sin(x * 0.8 + 1);
      if (Math.abs(x - a) < b && y > 9 && y < 16.4 + 2.2 * Math.pow((x - 80.5) / 10.5, 2)) { h = 15; v = 3; } else if (y >= f && h !== 4 && !(h === 6 && x > 96) && y < 17) { h = y > 14 && (x < 66 || x > 94) ? 3 : 6; v = h === 3 ? 2 : y < f + 1 ? 5 : y < f + 2 ? 3 : Math.abs(x - a) < b + 1.2 ? 1 : 2; } else if (h === 0 && y >= 9.6 - 1.4 * Math.sin((x - 66) * 0.09) + 0.6 * hsh(x >> 1) && x > 66) { h = 1; v = y < 10 ? 4 : 2; } }
    /* trees on the rim beside the lip, a few small ones on the far left */
    [[64, 12.5, 7, 2.4], [58, 15.5, 6, 2.2], [96, 12, 6, 2.2], [17, 18.5, 5, 1.9], [21, 19.4, 7, 2.3], [4, 17, 5, 2]].forEach(function (t) { var u = y - (t[1] - t[2]), w = 0.3 + u / t[2] * t[3] - m1(u, 3) * 0.45 + (m1(u, 3) < 1 ? -0.4 : 0.2); if (u >= 0 && y < t[1] + 1 && Math.abs(x - t[0]) <= w) { h = 2; v = x < t[0] - 0.4 ? 3.4 - m1(u, 3) * 0.6 : 1.6 - m1(u, 3) * 0.4; } });
    /* water of the pool */
    if ((h === 0 || h === 3 || h === 1) && y >= shore(x) || (h === 0 && y > 54)) { h = 16; v = 2; }
    if (h === 4 && x < 104 && y > 57 || h === 5 && y > 53) { h = 16; v = 2; }
    m[i] = h; sh[i] = clamp(Math.round(v), 0, 5);
  }
  BD.forEach(function (q) { rock(m, sh, q); });
  /* rock horns that part the water, moss on their heads */
  G.hn = new Uint8Array(NP); for (x = 61; x < 101; x++) for (n = 0; n < RN; n++) for (j = 5; j < 7; j++) { q = RP[n]; a = Math.round(q[j]) + 1; if (Math.abs(x - ropeX(q, a) - 0.5) > ropeW(q, a) * 1.25 + 1.6) continue; for (d = 0; d < 3; d++) { i = (a + d) * W + x; if (m[i] === 5 || m[i] === 3 && x > 60) { m[i] = n === 4 || n === 3 ? (d < 1 ? 6 : 5) : 5; sh[i] = d < 1 ? 4 : d < 2 ? 2 : 0; } } }
  /* the fallen trunk, from the right bank into the pool */
  for (n = 0; n <= 70; n++) { f = n / 70; x = 119 - 33 * f; y = 54.5 + 6 * f - 1.2 * Math.sin(f * PI); a = 4 - 1.6 * f; for (j = 0; j < a; j++) { i = Math.round(y + j - a / 2) * W + Math.round(x); m[i] = j < 1 && f > 0.12 && f < 0.66 && hsh(Math.round(x / 2) * 1.3) > 0.25 ? 6 : 10; sh[i] = j < 1 ? 5 : j < 2 ? 3 : j < 3 ? 1 : 0; } }
  [[96, 58, -2, -4], [106, 56, 3, -5]].forEach(function (q) { for (n = 0; n <= 5; n++) { i = Math.round(q[1] + q[3] * n / 5) * W + Math.round(q[0] + q[2] * n / 5); m[i] = 10; sh[i] = n > 3 ? 5 : 3; } });
  /* ---- light, depth, where things settle ---- */
  for (i = 0; i < NP; i++) {
    x = i % W; y = (i / W) | 0; h = m[i]; var up = y ? m[i - W] : 0, open = h && h !== 16 && h !== 7 && h !== 1 && (up !== h && !(up === 3 && h === 6) && !(up === 6 && (h === 3 || h === 4)) && up !== 16) && !(up === 3 || up === 4 && h === 6 && y > 20 && !G.hn[i]) ? 1 : 0; G.ed[i] = open;
    G.z[i] = h === 0 ? 1 : h === 15 ? 0.85 : h === 1 ? (y > 40 ? 0.72 : 0.95) : h === 2 ? 0.8 : h === 7 ? 0.84 : h === 3 ? 0.62 - (y - 17) * 0.004 : h === 5 ? 0.86 - (y - 15) * 0.014 : h === 4 ? (x > 98 && y > 34 && colAt(COF, x) >= 0 && y >= COF[colAt(COF, x)][2] ? 0.26 : 0.56) : h === 16 ? 0.16 + (63 - y) * 0.028 : h === 8 ? 0.2 : h === 10 ? 0.12 : (x > 98 && y > 33 ? 0.26 : 0.58);
    /* day: sun high on the left; dusk: the last band over the opposite wall and the upper fall; night: moon behind the lip */
    a = h === 7 ? 3 : h === 5 ? 2 : x < 60 ? (y < 24 ? 3 : 2) : 3; if (h === 3 && sh[i] === 0) a = 1; if (y > 47 && h !== 16) a = Math.min(a, 2); if (open) a = 3; G.L[0][i] = a;
    b = 28 + (x - 76) * -0.09 + (x > 92 ? 3 : 0); a = x >= 58 && y < b ? 3 : x >= 58 && y < b + 1.5 ? 2 : h === 7 ? 3 : h === 1 ? 2 : h === 16 ? (Math.abs(x - 29.5) < 12 - (y - 49) * 0.9 + 2.5 * Math.sin(y * 2.9) ? 2 : 1) : x < 58 ? (y < rimL(x) + 1.2 ? 3 : y < 23 ? 1 : 1) : 1; if (h === 3 && sh[i] < 2 && a < 2) a = 0; if (h === 3 && x > archL(30) && y > 24 && y < 27) a = 2; if (h === 1 && y > 40) a = 2; if (open && a < 2) a = 2; if (y > 50 && h !== 16 && !open) a = Math.min(a, 1); G.L[1][i] = a;
    a = h === 7 ? 2 : h === 1 ? 1 : h === 5 ? 1 : h === 4 ? (sh[i] > 2 ? 2 : 0) : h === 3 ? (x > 42 && sh[i] > 2 ? 2 : sh[i] > 3 ? 1 : 0) : h === 16 ? 1 : h === 8 || h === 10 ? (sh[i] > 3 ? 3 : 1) : 1; if (h === 16) a = Math.abs(x - 76) < 25 - (y - 52) * 1.4 + 3 * Math.sin(y * 2.9) ? 3 : Math.abs(x - 76) < 38 + 4 * Math.sin(y * 1.9) ? 2 : 1; if (h === 6) a = sh[i] > 3 ? 2 : 1; if (open) a = 3; G.L[2][i] = a;
  }
  for (x = 0; x < W; x++) { d = 99; for (y = 0; y < H; y++) { i = y * W + x; h = m[i]; if (G.ed[i] || h === 6 && sh[i] > 3) d = 0; else d++; if (h === 15) { a = 80.5 + (16 - y) * 0.7 + (y < 13 ? (13 - y) * 1.6 : 0); b = 10.8 - (16 - y) * 1.25; G.pp[i] = (y - 9) * 6; G.pb[i] = 30 + Math.round((x - a) / b * 6) * 2; } if (!h || h === 7 || h === 16 || h === 15) continue; n = wnoise(x * 0.4, y * 0.3); r = hsh((x >> 1) * 7.1 + (y >> 1) * 13.3);
    if (h === 1) { G.sn[i] = 0.3 + 0.5 * n; G.ha[i] = 1.4; continue; }
    if (h === 5) { G.sn[i] = 1.4; continue; }
    G.sn[i] = d < 1 ? 0.1 + 0.2 * n : h === 2 ? (sh[i] > 2 ? 0.4 + 0.4 * n : 1.4) : 0.3 + d * 0.16 + (n - 0.5) * 0.5 + (h === 3 || h === 4 ? 0.25 : 0) + (h === 6 ? -0.1 : 0);
    G.sl[i] = d < 1 ? 0.2 + 0.3 * n : 0.62 + d * 0.22 + (n - 0.5) * 0.4 + (h === 2 ? 0.3 : 0); G.ha[i] = d < 1 ? 0.15 + 0.5 * r : d < 2.6 && h !== 2 ? 0.45 + 0.8 * r : h === 2 && r > 0.6 ? 0.9 : 1.6;
    if (y > 47) G.fl[i] = h === 8 ? 0.25 + clamp((shore(x) + 4 - y) / 7, 0, 1) * 1.3 : h === 10 ? 0.6 + (61 - y) * 0.09 : (shore(x) + 0.5 - y) / 4 + (h === 6 ? 0.15 : 0) + (x > 98 ? (62 - y) / 9 : 0); } }
  /* pool: rings that run out from the foot, bright under the fall and under the arch, quiet near us */
  for (i = 0; i < NP; i++) if (m[i] === 16 || G.fl[i] < 1.3 || y > 50) { x = i % W; y = (i / W) | 0; if (y < 47) continue; a = (x - 76) / 1.9; b = (y - 52) * 1.25; r = Math.sqrt(a * a + b * b); G.pp[i] = r * 3.1 + wnoise(x * 0.11, y * 0.35) * 14 ; G.pp[i] = m1(G.pp[i], 64);
    v = 1 + 0.5 * wnoise(x * 0.06, y * 0.25); v += 2.3 * Math.exp(-r * r / 70) + (Math.abs(x - 29.5 - 1.5 * Math.sin(y * 2.3)) < 6.5 - (y - 49) * 0.45 - (y % 2) * 1.5 ? 0.9 : 0); if (y > 60) v -= 0.4; if (y - shore(x) < 1.2 && x < 56) v -= 0.8; G.pb[i] = v; G.pa[i] = 0.35 + 1.5 * Math.exp(-r / 9); if (x < 52 && y > 53) G.pa[i] = Math.min(G.pa[i], 0.42);
    G.ip[i] = clamp(1.25 - r / 34 + (y - shore(x) < 2 ? -0.25 : 0), 0.3, 1.4) + 0.36 * (wnoise(x * 0.13, y * 0.4) - 0.5); a = Math.abs(wfbm(x * 0.05, y * 0.16 + 5) - 0.5); G.ik[i] = a < 0.012 ? 5 : wnoise(x * 0.07, y * 0.3 + 20) > 0.55 ? 4 : 3; }
  /* ---- the fall: threshold, place along the rope, streak column, tone. Each pixel belongs to the rope that reaches it first ---- */
  G.ft = new Float32Array(FWD * H).fill(9); G.fq = new Float32Array(FWD * H); G.fc = new Uint8Array(FWD * H); G.fb = new Float32Array(FWD * H); G.fi = new Float32Array(FWD * H).fill(9); G.fs = new Uint8Array(FWD * H);
  var QS = RP.map(function (q) { var o = [], z = 0, y, d; for (y = 0; y < H; y++) { o.push(z); d = y < q[5] ? y - 13 : y < q[6] ? y - q[5] + 2.5 : y - q[6] + 2.5; if (y > 14) z += 5.4 / Math.sqrt(d + 1.5); } return o; });
  for (y = 15; y < 55; y++) for (x = 20; x < 62; x++) { j = y * FWD + x; b = 9; for (n = 0; n < RN; n++) { q = RP[n]; a = (x + OX + 0.5 - ropeX(q, y)) / ropeW(q, y); v = q[4] + Math.abs(a) * 0.5; if (v < b) { b = v; d = n; f = a; } } if (b < 1.4) b -= 0.42 * (1 - smooth01(y, 26, 34));
    q = RP[d]; a = f; G.ft[j] = (y < 16 + 2.2 * Math.pow((x + OX - 80.5) / 10.5, 2) - 0.6 * hsh((x >> 1) * 3.1) ? 9 : b) + (b > 1.15 ? (b - 1.15) * 3 : 0); G.fq[j] = QS[d][y] + d * 23; G.fc[j] = (d * 13 + 8 + Math.round(a * ropeW(q, y))) & 63;
    v = a > -0.66 && a < 0.12 ? 4.1 : a > -1 && a < 0.66 ? 2.5 : Math.abs(a) < 1.2 ? 1.3 : 0.4; if (y < 20) v = Math.min(v, 1.7 + (y - 16) * 0.6); if (y > 18 && y < 28) v = Math.max(v, 2.3); for (n = 5; n < 7; n++) if (y >= q[n] && y < q[n] + 2.2 && Math.abs(a) < 0.85) v = 4.5; G.fb[j] = v; }
  /* ice hangs from the lip and from every ledge, in long uneven teeth */
  for (x = 24; x < 60; x++) { d = 0; b = 99; for (n = 0; n < RN; n++) { a = Math.abs(x + OX + 0.5 - ropeX(RP[n], 30)); if (a < b) { b = a; d = n; } } q = RP[d]; r = [15.6 + 0.8 * hsh(x), q[5] + 0.5, q[6] + 0.5, 56]; h = 0.3 + 0.72 * hsh((x >> 1) * 3.7); for (y = 15; y < 55; y++) { n = y < r[1] ? 0 : y < r[2] ? 1 : 2; j = y * FWD + x; f = (y - r[n]) / (r[n + 1] - r[n]); a = Math.abs(x + OX + 0.5 - 79 + (y - 16) * 0.03) - 11 - (y - 16) * 0.16; G.fi[j] = f < 0 ? 9 : f / (h * (0.75 + 0.25 * n)) + 0.08 + Math.max(0, a) * 0.3 + (Math.abs(x + OX + 0.5 - ropeX(RP[0], y)) < 2.4 ? 2 : 0); G.fs[j] = clamp(Math.round(1 + 3 * hsh(x * 1.9) + (x % 2 ? 0.8 : -0.3) - f * 0.6), 1, 5); } }
  /* the far fall behind the arch */
  G.af = []; for (y = 26; y < 49; y++) for (x = 24; x < 35; x++) { i = y * W + x; if (m[i] !== 7 && m[i] !== 1) continue; f = (y - 26) / 23; a = Math.abs(x - 29.5 + 0.7 * Math.sin(y * 0.2)) / (2.2 + 1.6 * f); if (a < 1.5) G.af.push([i, 30 * Math.sqrt(f + 0.1), (x * 3) & 63, a]); }
  /* side ribbons: threshold, x, top, foot, lean, width */
  G.rb = [[0.02, 105, 15, 43, 0.4], [0.1, 53, 18, 32, -0.7], [0.1, 57, 34, 53, -0.6], [0.45, 112, 14, 45, 0.6], [0.5, 9, 18, 52, 1], [0.6, 121, 13, 34, -0.4], [0.72, 46, 20, 50, 0.8], [0.8, 3, 17, 52, -0.6], [0.55, 117, 40, 60, 0.5]];
  G.surf = new Float32Array(W); for (x = 0; x < W; x++) { G.surf[x] = shore(x); }
}

/* ================= what the weather is just now ================= */
var P = {}, SK = [], CUR = [], HW = [1, 0, 0], PAL = [new Float32Array(NM * 3), new Float32Array(NM * 3), new Float32Array(NM * 3)], HS = [0], VR = new Float32Array(H), DX = new Float32Array(H);
(function () { var i, j; for (i = 0; i < 3; i++) { SK.push([]); for (j = 0; j < 8; j++) SK[i].push(new Float64Array(3)); } for (j = 0; j < 8; j++) CUR.push(new Float64Array(3)); })();
function ease_(w, n, dt, T) { var z, t, i; if (w[n] >= 1) return; t = Math.min(1, w[n] + dt / T); i = (1 - t) / (1 - w[n]); for (z = 0; z < w.length; z++) w[z] *= i; w[n] = t; }
function gust(s, x) { var p = m1(s.gt - x / 260, 1); return smooth01(p, 0, 0.25) * (1 - smooth01(p, 0.45, 0.9)); }
function state(k, s, o) {
  var sc = o.page && NUM[o.page] ? o.page : o.wx === 'cloudy' ? 'cloudy' : o.wx === 'rain' ? 'rain' : o.wx === 'snow' ? 'snow' : o.wx === 'storm' ? 'storm' : o.wind > 22 ? 'windy' : 'clear', n = { day: 0, dusk: 1, night: 2 }[o.tod] || 0, i, j, w, q, dt = k.dt, a, b, t, v, z;
  if (!s.wt) { s.wt = new Float64Array(12); s.wt[WX.indexOf(sc)] = 1; s.hw = new Float64Array(3); s.hw[n] = 1; s.g = new Float64Array(8); s.g0 = 1; s.sc = sc; s.hr = n; s.ka = 99; s.gt = k.t / 6 % 1; s.ft = k.t * 20 % 128; s.wp = k.t * 5 % 64; s.mt = k.t * 5 % 1024; s.dd = k.t * 1.5 % 2048; s.sw = k.t * 1.1; s.bow = -1; s.bi = 0; s.et = 4 + 1e-9; s.en = 0; s.ev = {}; s.sg = 99.5; s.lg = 99.5; s.rk = 99.5; s.bd = 99.5; s.sf = 99.5; s.ib = 99.5; s.sd = 99.5; }
  if (s.sc !== sc) { if ((sc === 'clear' || sc === 'partly') && (s.sc === 'rain' || s.sc === 'downpour') && s.ka > 6) s.bow = 0; else if (sc !== 'clear' && sc !== 'partly') s.bow = -1; s.sc = sc; s.ka = 0; }
  s.hr = n; s.ka += dt; ease_(s.wt, WX.indexOf(sc), dt, 10); ease_(s.hw, n, dt, 12); HW = s.hw;
  for (j = 0; j < KEYS.length; j++) { v = 0; q = KEYS[j]; for (w = 0; w < 12; w++) if (s.wt[w] > 0) v += (NUM[WX[w]][q] || 0) * s.wt[w]; P[q] = v; }
  for (j = 0; j < 8; j++) { q = SLOW[j]; t = NUM[sc][q] || 0; v = s.g[j]; if (s.g0) v = t; else if (s.ka > (j > 5 || j === 4 && t > v ? 2 : 4)) v = v < t ? Math.min(t, v + dt / UP[j]) : Math.max(t, v - dt / (UP[j] + (j > 6 ? 9 * P.ice + 5 : 0))); s.g[j] = v; P[q] = v; } s.g0 = 0;
  s.gt += dt / (6.5 - 1.5 * P.sp); s.ft = m1(s.ft + dt * (14.5 + 3.5 * P.v), 128); s.wp = m1(s.wp + dt * (4.5 + 2.5 * P.v + 3 * P.bl), 64); s.mt += dt * (3.5 + 3 * P.v); s.dd += dt * (1.2 + 7 * P.bl + 2 * P.ms); s.sw += dt * (0.9 + 1.6 * P.bl);
  HS = []; for (j = 0; j < 8; j++) CUR[j].fill(0);
  for (i = 0; i < 3; i++) { if (s.hw[i] < 0.001) continue; HS.push(i); for (j = 0; j < 8; j++) { a = SK[i][j]; a.fill(0); for (w = 0; w < 12; w++) if (s.wt[w] > 0.001) { b = LT[WX[w]][i][j]; t = s.wt[w]; a[0] += b[0] * t; a[1] += b[1] * t; a[2] += b[2] * t; } for (z = 0; z < 3; z++) CUR[j][z] += a[z] * s.hw[i]; } }
  return sc;
}
/* one palette per hour: material x shade x four steps of light */
function pals(fa) {
  var hh, h, m, s, l, z, a, c, r, b, e, g, t, sh, li, md = [0, 0, 0], am, L4 = [0, 0.36, 0.72, 1.04], K = SK, air, y, lm;
  for (hh = 0; hh < HS.length; hh++) { h = HS[hh]; sh = K[h][3]; li = K[h][4]; air = K[h][5]; e = 0.5 * (1 - P.su) * (h ? 1 : 0.4);
    for (m = 1; m < MN; m++) { a = MT[m]; am = a.z * (0.1 + 0.4 * P.hz + (h ? 0.12 : 0.04)); g = h === 0 ? 1 : a.w ? (h === 1 ? 1.08 : 1.12) : h === 1 ? 1.04 : 1.02;
      for (s = 0; s < 6; s++) { c = a.d[s]; lm = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15;
        for (l = 0; l < 4; l++) { t = L4[l]; t += (0.5 - t) * (a.w && h === 1 ? Math.min(0.95, e * 1.9) : e); if (a.w && h) t = 0.18 + 0.82 * t; r = ((m * 6 + s) * 4 + l) * 3;
          for (z = 0; z < 3; z++) { b = c[z]; if (a.l) b += (a.l[s][z] - b) * P.lu; if (a.w) { if (h) b += ((h === 2 ? DW[2][s][z] : l > 1 && m !== 16 ? DW[1][s][z] + (DW[0][s][z] - DW[1][s][z]) * P.su : DW[1][s][z]) - b) * 0.85; b += (a.g[s][z] - b) * P.gw * (h ? 0.4 : 1); b += (a.m[s][z] - b) * P.mu * 0.92; }
            if (h && !a.w) b += (lm - b) * (h === 1 ? m === 6 || m === 9 || m === 2 ? 0.35 : 0.65 : 0.1); if (h && a.w) y = b * (150 + (sh[z] + (li[z] - sh[z]) * t) * 0.42) / 255 * (l < 2 ? 0.78 + (h === 1 ? 0.14 * (1 - P.su) : 0) : h === 1 ? 1 - 0.06 * (1 - P.su) : 1); else y = b * (sh[z] + (li[z] - sh[z]) * t) / 255 * g; if (h && (m === 6 || m === 9 || m === 2)) y += (c[z] * (h === 1 ? 0.62 : 0.5) - y) * 0.3; y += (air[z] - y) * am; if (fa > 0.01) y += ([226, 216, 255][z] - y) * fa * (a.w ? 0.5 : m === 5 ? 0.3 : l > 2 ? 0.4 : 0.08); PAL[h][r + z] = y > 255 ? 255 : y; } } } } }
}
function put(i, m, s) { var h, n, q, w, r = 0, g = 0, b = 0, j = i * 3, k; for (n = 0; n < HS.length; n++) { h = HS[n]; w = HW[h]; k = ((m * 6 + s) * 4 + G.L[h][i]) * 3; q = PAL[h]; r += q[k] * w; g += q[k + 1] * w; b += q[k + 2] * w; } fb[j] = r; fb[j + 1] = g; fb[j + 2] = b; }
function putF(i, s, d) { var h, n, q, w, r = 0, g = 0, b = 0, j = i * 3, k; for (n = 0; n < HS.length; n++) { h = HS[n]; w = HW[h]; k = ((90 + s) * 4 + (h === 1 ? G.L[1][i] : d)) * 3; q = PAL[h]; r += q[k] * w; g += q[k + 1] * w; b += q[k + 2] * w; } fb[j] = r; fb[j + 1] = g; fb[j + 2] = b; }
/* a colour out of the palette, light given by hand */
function hue(m, s, l) { var h, n, k, c = [0, 0, 0], z; for (n = 0; n < HS.length; n++) { h = HS[n]; k = ((m * 6 + s) * 4 + (typeof l === 'number' ? l : l[h])) * 3; for (z = 0; z < 3; z++) c[z] += PAL[h][k + z] * HW[h]; } return c; }
function wt(s, n) { return s.wt[WX.indexOf(n)]; }

/* ================= sky ================= */
/* two fair-weather clouds with flat feet and stepped heads: [first x, last x, last lit x] per row */
var FCL = [[[16, 21, 20], [12, 25, 22], [11, 28, 23], [6, 30, 25], [3, 33, 24], [1, 36, 21], [0, 38, 0], [3, 35, -1]], [[9, 14, 13], [5, 17, 15], [4, 21, 15], [1, 23, 12], [0, 25, 0], [3, 22, -1]]];
function flash(k, s) { var T = 6.5, n = Math.floor(k.t / T), u = k.t - n * T - 2, a = u < 0 ? 0 : u < 0.25 ? u / 0.25 : Math.exp(-(u - 0.25) * 1.9); return { a: a < 0.02 ? 0 : a, n: n & 3 }; }
/* the far thundercloud is the shared storm front; s.dfa fades sun and moon while it is up */
function storm_(k, s) { var f = s.sfr || (s.sfr = STORMF.make({ id: 'waterfallgorge', x0: 0, x1: 128, y1: 22, top: 0, base: 9, ground: 16, size: 'small', designs: 'AB', free: [6, 52], light: -1, from: -1 })); STORMF.step(f, smooth01(wt(s, 'lightning'), 0, 0.45), k.t); s.dfa = s.dfa === undefined ? (f.on ? 0 : 1) : clamp(s.dfa + (f.on ? -k.dt : k.dt) / 1.5, 0, 1); }
function heaven(k, s, F) {
  var x, y, i = 0, j, f, c = [0, 0, 0], a, v, z, w = s.hw, top = 22, d = Math.floor(s.dd), c0 = CUR[6], c1 = CUR[7], q, X;
  for (y = 0; y < top; y++) { f = Math.floor(y / top * 11) / 10 * 2; j = f < 1 ? 0 : 1; f = Math.min(1, f - j); for (z = 0; z < 3; z++) c[z] = CUR[j][z] + (CUR[j + 1][z] - CUR[j][z]) * f; for (x = 0; x < W; x++, i += 3) { fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; } }
  var open = clamp(1 - P.oc * 1.2 - P.ms * 0.6 - P.fg - P.th * 0.4, 0, 1), sa = w[2] * open; if (sa > 0.02) for (i = 0; i < 34; i++) { x = Math.floor(hsh(i * 3.1) * 128); y = Math.floor(hsh(i * 7.7) * 15); px(x, y, i % 5 ? '#d0dcff' : '#ffe8d0', sa * (0.35 + 0.5 * hsh(i * 1.9)) * (x < 58 ? 0.55 : 1)); }
  if (w[1] > 0.02) puff(56, 21, 40, SK[1][4], 0.5 * w[1] * (0.3 + 0.7 * P.su));
  if (w[2] > 0.02 && P.su > 0.05) { a = smooth01(P.su, 0.25, 0.8) * w[2] * s.dfa; y = 5 + Math.round(20 * (1 - smooth01(w[2], 0, 0.85))); puff(71, y, 15, SK[2][4], 0.5 * P.su * w[2] * s.dfa); disc(71, y, 3, '#f6f6ec', a); px(72, y - 1, '#d8dce6', a); px(73, y, '#dce0ea', a); px(70, y + 1, '#e0e4ec', a); }
  if (W3.strip) return;
  if (P.oc > 0.02) for (y = 0, i = 0; y < top; y++) for (x = 0; x < W; x++, i += 3) { v = G.st[(y + 8) * 256 + ((x - (d >> 1)) & 255)]; a = clamp((v - 0.78 + P.oc * 0.5) * 5, 0, 1); if (a > 0) { f = clamp((G.st[(y + 9) * 256 + ((x - (d >> 1)) & 255)] - 0.36) * 3 + y * 0.012, 0, 1); f = Math.floor(f * 4) / 4; a *= 0.8; fb[i] += (c0[0] + (c1[0] - c0[0]) * f - fb[i]) * a; fb[i + 1] += (c0[1] + (c1[1] - c0[1]) * f - fb[i + 1]) * a; fb[i + 2] += (c0[2] + (c1[2] - c0[2]) * f - fb[i + 2]) * a; } }
  /* fair clouds sail in from the left, and out on the right */
  a = wt(s, 'partly'); if (a > 0.01) for (j = 0; j < 2; j++) { q = FCL[j]; X = Math.round(m1(s.dd * 0.7 + [44, 128][j], 190) - 45 - (1 - smooth01(a, 0, 1)) * 60 * (s.sc === 'partly' ? 1 : -1)); for (y = 0; y < q.length; y++) for (x = q[y][0]; x <= q[y][1]; x++) px(x + X, y + [4, 3][j], q[y][2] < 0 ? mix(c0, CUR[1], 0.35) : x <= q[y][2] ? c1 : x <= q[y][2] + 6 && y < q.length - 2 ? mix(c0, c1, 0.6) : c0); }
  /* wind clouds: long torn streaks, thin at both ends */
  a = wt(s, 'windy'); if (a > 0.01) for (j = 0; j < 4; j++) { X = m1(s.dd * (0.9 + j * 0.13) + j * 53, 210) - 60; f = 34 - j * 4; for (x = 0; x < f; x++) { v = Math.sin(x / f * PI) * (1.2 + (j & 1)) * smooth01(a, 0, 1); for (y = 0; y < v; y++) px(X + x, 3 + j * 3.6 - x * 0.07 + y, y < 1 ? c1 : mix(c0, c1, 0.5), 0.75); } }
  if (F.a > 0 && !s.sfr.on) puff(P.th > 0.5 ? 70 : 84, 14, 34, '#efe6ff', F.a * 0.6);
  if (P.ms > 0.02) mass(s, F);
  if (s.sfr.on) STORMF.draw(s.sfr, fb, W, H, w, [CUR[0], CUR[1], CUR[2]], null, null);
  if (P.fg > 0.02) for (i = 0; i < top * W * 3; i += 3) bl3(i, CUR[2], P.fg);
}
/* storm: one black mass, low on the left, torn along its foot, a lit strip open towards the lip */
function mass(s, F) {
  var x, y, b, v, a = P.ms, c0 = CUR[6], c1 = CUR[7], c2 = mix(c0, c1, 0.4), c3 = mix(c0, c1, 0.75), d = s.dd * 0.35, up = (1 - smooth01(a, 0, 1)) * 20, e;
  for (x = 0; x < W; x++) { b = 17 - 9 * smooth01(x, 46, 104) + (wnoise((x - d) * 0.16, 2) - 0.5) * 7 + (hsh(Math.floor((x - d) / 3) * 1.7) - 0.5) * 2 - up; for (y = 0; y < b; y++) { v = G.nb[((y * 2 + 9) & 63) * 256 + (Math.floor(x * 0.7 - d) & 255)] - y * 0.006; e = F.a * Math.exp(-(x - 60) * (x - 60) / 700) * 0.5; px(x, y, e > 0.03 ? mix(b - y < 1.5 ? c3 : v > 0.56 ? c2 : c0, '#f4ecff', e) : b - y < 1.5 ? c2 : v > 0.6 ? c3 : v > 0.47 ? c2 : c0); } }
}
/* ================= land, pool, falls ================= */
var RW = new Float32Array(64); (function () { for (var i = 0; i < 64; i++) RW[i] = Math.pow(0.5 + 0.5 * Math.sin(i / 64 * TAU), 2.2) * 2 - 0.62; })();
function land(s) {
  var i, m, sh, sn = P.sn * 1.02, sl = P.sl, ha = P.ha, fl = P.fl, set = sn + sl + ha + fl > 0.02, wp = s.wp, t, ip = P.ice * 0.98 + P.sl * 0.05, wet = P.rn * 0.3;
  for (i = 8 * W; i < NP; i++) { m = G.m[i]; if (!m) continue; sh = G.sh[i];
    if (m === 15) { t = 1.2 + 3.4 * G.tx[((G.pp[i] - s.ft) & 127) * 64 + (G.pb[i] & 63)] + (i < 13 * W ? 1 : 0); putF(i, t < 1 ? 1 : t > 5 ? 5 : t | 0, 3); continue; }
    if (set && m !== 16) { if (G.fl[i] < fl) m = 16; else if (G.sn[i] < sn) { m = 11; sh = Math.min(5, (sh >> 1) + 2 + G.ed[i]); } else if (G.ha[i] < ha) { m = 14; sh = Math.min(5, 3 + (sh >> 1)); } else if (G.sl[i] < sl) { m = 12; sh = Math.min(5, (sh >> 1) + 1 + G.ed[i]); } }
    if (m === 16) { if (G.ip[i] < ip) { put(i, 13, G.ip[i] > ip - 0.05 ? 5 : G.ik[i]); continue; } t = G.pb[i] + (G.pa[i] + wet) * RW[(G.pp[i] - wp) & 63] + 0.35; sh = t < 0 ? 0 : t > 5 ? 5 : t | 0; }
    put(i, m, sh); }
}
/* the water strength row by row, how far the wind bends each row */
function river(s) {
  var y, d, f, a = s.sg, su, base = 0, b = P.bl * (0.55 + 0.45 * gust(s, 76)) + 0.03 * Math.sin(s.sw), n;
  for (y = 8; y < 56; y++) { su = a < 12 ? 0.42 * smooth01(a * 15 - (y - 15), 0, 5) * (1 - smooth01(a - (y - 15) / 15, 3.2, 7)) : 0; VR[y] = P.v + su * (1 - 0.6 * P.ice) * (P.v > 1.1 ? 0.4 : 1); }
  for (y = 15; y < 56; y++) DX[y] = b * 15 * Math.pow((y - 15) / 40, 1.35);
}
function falls(s) {
  var x, y, j, i, xs, T, v, t, q, dx, ft = s.ft, tx = G.tx, ice = P.ice * 1.05, wob, ibx = s.ib < 9 ? 1 - smooth01(s.ib, 0.4, 0.5) * (1 - smooth01(s.ib, 4, 9)) : 1;
  if (ice > 0.02) for (y = 15; y < 55; y++) for (x = 0; x < FWD; x++) { j = y * FWD + x; T = G.fi[j]; if (y > 27 && y < 45 && x > 23 && x < 31) T /= Math.max(0.05, ibx); if (T < ice) put(y * W + x + OX, 13, T > ice - 0.12 ? 5 : G.fs[j]); }
  for (y = 15; y < 55; y++) { v = VR[y]; dx = DX[y]; for (x = 50; x < 119; x++) { xs = Math.round(x - dx) - OX; if (xs < 0 || xs >= FWD) continue; j = y * FWD + xs; T = v - G.ft[j]; if (T < 0) continue;
    t = G.fb[j] + 0.5 + (tx[((G.fq[j] - ft) & 127) * 64 + G.fc[j]] - 0.5) * (2 - 0.7 * P.mu) + 0.35 * P.mu + 0.5 * P.sp; putF(y * W + x, t < 0 ? 0 : t > 5 ? 5 : t | 0, 3); } }
  leaps(s);
}
/* where a rope strikes its ledge, water leaps out in a few short arcs */
function leaps(s) {
  var n, j, q, u, i, x, y, o, c = hue(15, 5, 3); for (n = 0; n < RN; n++) { q = RP[n]; if (P.v < q[4] + 0.12 || P.ice > 0.6 && n) continue; for (j = 5; j < 7; j++) for (i = 0; i < 2; i++) { u = m1(s.mt * 0.14 + hsh(n * 5.1 + i * 3.3 + j), 1); o = i & 1 ? 1 : -1; y = q[j] + 1 - 7 * u * (1 - u) * (0.7 + 0.6 * hsh(i + n)) + 5 * u * u; x = ropeX(q, q[j]) + o * (ropeW(q, q[j]) * 0.8 + u * 3.4) + DX[Math.round(q[j])]; px(x, y, c, u < 0.75 ? 0.95 : 0.6); } }
}
function ribbons(s) {
  var n, r, a, y, x, w, u, t, i, f = P.ff + 0.02, ft = s.ft * 0.8, c, e;
  for (n = 0; n < G.rb.length; n++) { r = G.rb[n]; a = clamp((f - r[0]) * 3.2 + 0.25, 0, 1); if (f < r[0]) continue; e = r[2] + (r[3] - r[2]) * smooth01((f - r[0]) * 12, 0, 1);
    for (y = r[2]; y < e; y++) { u = (y - r[2]) / (r[3] - r[2]); x = r[1] + r[4] * Math.sin(y * 0.23 + n) + u * u * 5 * P.bl * gust(s, r[1]) + (y > r[2] + 12 ? r[4] : 0); w = 0.8 + 1.7 * a * (0.55 + 0.45 * u); for (t = 0; t < w; t++) { c = G.tx[((y * 2.1 - ft + n * 23) & 127) * 64 + ((n * 7 + t) & 63)]; if (c < 0.36 - 0.25 * a) continue; i = y * W + clamp(Math.round(x + t), 0, 127); put(i, 15, clamp(Math.floor(c * 4 + 1.4), 0, 5)); } }
    if (e > r[3] - 1) for (t = -2; t < 4; t++) if (hsh(t * 3.1 + Math.floor(s.ft / 6) + n * 7) < 0.5 * a) { i = (r[3] - 1) * W + clamp(Math.round(r[1] + r[4] + t + 5 * P.bl * gust(s, r[1])), 0, 127); put(i, 15, 5); } }
  /* the far fall */
  for (n = 0; n < G.af.length; n++) { r = G.af[n]; if (r[3] > 0.55 + 0.6 * P.v) continue; if (P.ice > 0.4 && r[3] > 0.45) { put(r[0], 13, 3 + (r[2] & 1)); continue; } put(r[0], 17, clamp(Math.floor(G.tx[((r[1] - ft * 0.6) & 127) * 64 + r[2]] * 3.4 + 2.4 - r[3]), 1, 5)); }
}
/* foam that boils at the foot, plumes with torn tips, mist drifting off */
var MD = null;
function foam(k, s) {
  var x, y, h, i, v = VR[53] * (1 - 0.5 * P.ice), sh = DX[53] * 0.7, t = s.mt * 0.16, u, w, n, hw = 11.5 + 5.5 * v;
  for (x = Math.floor(79 - hw + sh); x < 79 + hw + sh; x++) { u = Math.abs(x - 79 - sh) / hw; w = (1 - u * u) * v; h = w * (1 + 8.5 * Math.pow(wnoise(x * 0.42, t * 2.2 + 3), 1.6) * (0.5 + 0.8 * hsh(Math.floor(x / 2) * 5.7))); for (y = 0; y < h; y++) { i = clamp(Math.round(54 - y), 0, 63) * W + clamp(Math.round(x + y * P.bl * 0.7), 0, 127); put(i, 15, y > h - 1.4 ? 4 : 5); }
    n = 2 + Math.floor(w * 2.6 * wnoise(x * 0.3, t + 9)); for (y = 0; y < n; y++) if (wnoise(x * 0.33 - (x > 79 ? 1 : -1) * t, y * 1.3 + t) > 0.3 + y * 0.09) { i = (55 + y) * W + clamp(x, 0, 127); if (G.m[i] === 16) put(i, 15, y < 1 ? 5 : 4); } }
}
function mist(k, s, F) {
  var x, y, i, j, a, e, v = clamp(VR[50], 0.1, 1.4), dx = DX[53], sx = Math.floor(s.mt * (0.5 + 1.6 * P.bl)), sy = Math.floor(s.mt), nb = G.nb, dn, c0, c1, c, bl = P.bl, amp = (0.42 + 0.62 * v) * (1 - 0.55 * P.ice) * (1 - 0.35 * wt(s, 'lightning')) * (1 - 0.4 * P.mu), x1, X0, r;
  c0 = mix(hue(15, 5, [3, 1, 2]), CUR[5], 0.35); c1 = mix(hue(15, 5, 3), CUR[5], 0.15); c0 = mix(c0, [c0[0] * 1.04, c0[1] * 0.96, c0[2] * 0.84], P.mu);
  for (y = 24; y < 63; y++) for (x = 34; x < W; x++) {
    e = (x - 79 - dx * 1.1) / (21 + 14 * bl + 6 * v); if (bl > 0.05 && e > 0) e *= 1 - 0.45 * bl; r = (y - 54) / (y < 54 ? 8 + 4 * v : 6); dn = Math.exp(-(e * e + r * r) * 1.5);
    if (dn < 0.12) continue;
    a = (nb[((y + sy) & 63) * 256 + ((x - sx) & 255)] * 0.75 + 0.18) * dn * amp * 1.75 - 0.2; if (a <= 0.06) continue; a = Math.min(4, Math.ceil(a * 6)) * 0.155; j = (y * W + x) * 3; bl3(j, y < 31 && HW[1] > 0.5 ? c1 : c0, a); }
  /* gusts of a storm throw spray right across the picture */
  if (P.sp > 0.02 || bl > 0.4) { e = Math.max(P.sp, (bl - 0.4) * 0.6); sx = Math.floor(s.mt * 5); for (y = 16; y < H; y++) for (x = 60; x < W; x++) { a = (nb[((y * 2 + (x >> 1) + 11) & 63) * 256 + ((x - sx) & 255)] - 0.5) * 3 * smooth01(x, 66, 90) * (0.5 + 0.5 * gust(s, x)); if (a > 0.05) bl3((y * W + x) * 3, c0, Math.min(3, Math.ceil(a * 3)) * 0.1 * e * smooth01(y, 26, 44)); } }
}
/* light that wanders: cloud shadow in partly, shafts in clear air */
function light(k, s) {
  var x, y, j, a, b, d, c, L;
  if (P.sh > 0.02) for (y = 14; y < H; y++) { b = y * 0.55 + 3 * Math.sin(y * 0.21) - k.t * 6.5; for (x = 0; x < W; x++) { if (!G.m[y * W + x]) continue; a = clamp((G.nb[37 * 256 + (((x + b) * 0.42) & 255)] - 0.47) * 8, 0, 1); a = Math.ceil(a * 3) / 3; if (a > 0) { a *= 0.32 * P.sh; j = (y * W + x) * 3; fb[j] *= 1 - a * 1.1; fb[j + 1] *= 1 - a * 0.95; fb[j + 2] *= 1 - a * 0.55; } } }
  b = wt(s, 'clear') + 0.8 * wt(s, 'partly') + 0.4 * wt(s, 'windy') + 0.5 * wt(s, 'fog'); if (b < 0.02) return; a = s.sf < 10 ? smooth01(s.sf, 0, 3) * (1 - smooth01(s.sf, 7, 10)) : 0; L = b * (HW[0] * (0.16 + 0.24 * a) + HW[2] * (0.1 + 0.16 * a) + HW[1] * 0.05); c = HW[2] > 0.5 ? [150, 190, 255] : [255, 246, 200];
  for (d = 0; d < 3; d++) { var X = 52 + d * 11 + 5 * Math.sin(k.t * 0.13 + d * 2) + (s.sf < 10 ? s.sf * 1.2 : 0), w = [5, 3, 6][d]; for (y = 16; y < 58; y++) for (x = Math.floor(X + (y - 16) * 0.55); x < X + (y - 16) * 0.55 + w + (y - 16) * 0.08; x++) if (x < W && x > 0) { j = (y * W + x) * 3; bl3(j, c, L * (1 - Math.abs(y - 36) / 36)); } }
}
function fogs(k, s) {
  var x, y, i, z, a, n, f = P.fg, c = CUR[5], c2 = CUR[2], d1 = Math.floor(s.mt * 0.5), th = 0.12 * Math.sin(k.t * 0.21), e, cc;
  for (y = 0, i = 0; y < H; y++) { e = clamp((y - 22) / 26, 0, 1); cc = [c2[0] + (c[0] - c2[0]) * e, c2[1] + (c[1] - c2[1]) * e, c2[2] + (c[2] - c2[2]) * e]; for (x = 0; x < W; x++, i++) { z = y < 14 && !G.m[i] ? 1 : x > 104 && y < 24 ? 0.4 : G.z[i]; n = G.nb[(y + 5 & 63) * 256 + ((x + d1) & 255)] - 0.47; e = (x - 76) / 26; a = z * 1.18 - 0.06 + th * z + n * 1.3 * (1 - Math.abs(z - 0.5)) - 0.28 * Math.exp(-e * e - (y - 48) * (y - 48) / 160); a = Math.min(12, Math.floor(a * 12)) / 12 * f; if (a > 0) bl3(i * 3, cc, Math.min(0.95, a)); } }
}

/* ================= things that hang, bend and glow ================= */
/* one great fern frond: a stem that arches over, leaflets on both sides, longest in the lower middle */
function frond(s, bx, by, an, len, cv, w, ph, tn, sn) {
  var n = 0, x = bx, y = by, u, l, q, sw = (0.05 * Math.sin(s.sw * 1.3 + ph) + P.bl * (0.1 + 0.36 * gust(s, bx)) * 0.9), ca, sa, c0 = FNC[tn], c1 = FNC[tn + 1], c2 = FNC[tn + 2], c, fl_ = Math.cos(an) + cv * 6 > 0 ? 1 : -1;
  an += sw * 0.35; for (n = 0; n < len; n++) { u = n / len; an += (cv + sw * 0.05 + sn * 0.02 * (cv > 0 ? 1 : -1)) * (0.4 + u); ca = Math.cos(an); sa = Math.sin(an); x += ca; y += sa;
    if (u > 0.08) { l = w * Math.pow(Math.sin(Math.min(1, u * 0.96 + 0.08) * PI), 0.75) * [1, 0.72, 0.4][n % 3]; for (q = 1; q <= l + 0.3; q += 0.5) { c = q > l - 0.8 && n % 3 === 0 ? c2 : c1; if (sn > 0.4 && q > l * 0.3) c = SNC; px(x + ca * q * 0.5 - fl_ * sa * q, y + sa * q * 0.5 + fl_ * ca * q, c0); px(x + ca * q * 0.5 + fl_ * sa * q, y + sa * q * 0.5 - fl_ * ca * q, c); } }
    px(x, y, c1); }
}
var FNC = [], SNC = null, FR = [[-3, 57, -1.25, 20, 0.055, 2.4, 0, 0], [-4, 57, -0.8, 21, 0.06, 2.6, 2, 1], [-3, 58, -0.35, 15, 0.055, 2.2, 4, 2], [131, 60, -2.0, 30, -0.05, 2.6, 1, 0], [131, 64, -2.35, 37, -0.05, 3, 3, 1], [118, 67, -1.45, 22, 0.075, 2.6, 5, 0], [121, 67, -2.2, 27, -0.075, 2.8, 0.5, 1], [124, 67, -1.75, 26, -0.07, 3, 2.5, 2], [126, 68, -2.6, 22, -0.03, 2.6, 4.2, 2]];
function near_(k, s) {
  var i, q, x, y, n, u, l, a, sn = Math.max(P.sn, P.ha * 0.45, P.sl * 0.5), c, w, wd = P.bl * (0.3 + gust(s, 115)), wood = [hue(10, 1, [2, 1, 1]), hue(10, 3, [3, 2, 2])], ms = [hue(6, 1, [2, 1, 1]), hue(6, 2, [2, 2, 1]), hue(6, 4, [3, 2, 2])], ic = hue(13, 4, [3, 2, 3]), wc = hue(15, 5, [3, 2, 3]), sno = hue(11, 5, [3, 2, 3]);
  /* moss hanging inside the arch and from the bough at the right */
  for (n = 0; n < 7; n++) { x = 21 + n * 2.6; l = (3 + 5 * hsh(n * 3.7)) ; y = 24.5 + 0.09 * (x - 30) * (x - 30) * 0.6; for (q = 0; q < l; q++) px(x + 0.5 + Math.round((Math.sin(s.sw + n) * 0.5 + wd * 2.5) * q / l * 0.8), y + q, q > l - 2 ? ms[2] : ms[1]); if (P.ice > 0.1) for (q = 0; q < P.ice * 6 * hsh(n * 2.3); q++) px(x + 1.5, y + q, ic); }
  for (i = 0; i < 24; i++) { x = 127 - i; y = 13.4 - 2.6 * Math.sin(i / 24 * 2.4) + (i > 18 ? (i - 18) * 0.35 : 0); px(x, y, i < 20 ? wood[1] : wood[0]); if (i < 19) px(x, y + 1, wood[0]); if (i < 9) px(x, y + 2, wood[0]); if (sn > 0.25) px(x, y - 1, sno);  else if (hsh(i * 1.7) > 0.4) px(x, y - 1, ms[2]);
    l = hsh((i >> 1) * 5.3) > 0.3 ? (4 + 11 * hsh((i >> 1) * 2.1)) * (i & 1 ? 0.72 : 1) * (1 - 0.3 * (i > 14 ? 1 : 0)) : 1.5; for (q = 1; q < l; q++) { u = q / l; px(x + Math.round((Math.sin(s.sw * 0.9 + i * 0.35) * 0.9 + wd * 7) * u * u), y + 1 + q - wd * 2 * u * u, u > 0.8 ? ms[2] : i & 1 ? ms[0] : ms[1]); } if (P.ice > 0.1 && i % 3 === 0) for (q = 0; q < P.ice * (3 + 6 * hsh(i * 3.9)); q++) px(x, y + 2 + q, ic); }
  /* drips fall from the tips: slow in dry air, a string of them in rain */
  if (P.ice < 0.9) for (n = 0; n < 7; n++) { u = m1(k.t * (0.32 + 0.4 * P.rn) + hsh(n * 7.7), 1) * 1.9; if (u > 1) continue; x = n < 3 ? 23 + n * 6 : 107 + (n - 3) * 5; y = (n < 3 ? 31 : 25) + u * u * (n < 3 ? 18 : 26); px(x + wd * 6 * u, y, wc); if (u > 0.4) px(x + wd * 6 * u, y - 1, wc, 0.5); }
}
function ferns(s) {
  var n, q, sn = Math.max(P.sn, P.ha * 0.45, P.sl * 0.5); SNC = P.sn > 0.5 || P.ha > 0.3 ? hue(11, 5, [3, 2, 3]) : hue(12, 4, [3, 2, 2]); FNC = [hue(9, 0, [2, 0, 0]), hue(9, 1, [3, 1, 1]), hue(9, 2, [3, 1, 1]), hue(9, 3, [3, 2, 2]), hue(9, 5, [3, 2, 2])];
  for (n = 0; n < FR.length; n++) { q = FR[n]; frond(s, q[0], q[1], q[2], q[3], q[4], q[5], q[6], q[7], sn); }
}
/* the rope bridge, from cliff to cliff in front of the fall: two sagging hand ropes, a footway with a few boards gone, nobody on it */
function bridge(k, s) {
  var x, u, y, g = P.bl * gust(s, 76), y0, y1, d, c = hue(10, 0, [1, 1, 0]), c1 = hue(10, 4, [3, 3, 2]), r = hue(10, 1, [1, 1, 1]), r2 = hue(10, 2, [2, 2, 2]), sno = hue(11, 5, [3, 3, 3]), sn = Math.max(P.sn, P.sl * 0.7, P.ha * 0.7), sg, w;
  for (x = 49; x <= 103; x++) { u = (x - 49) / 54; sg = 4 * u * (1 - u); w = sg * (0.55 * Math.sin(k.t * 0.95 + u * 1.5) + P.bl * (0.7 * Math.sin(k.t * 2.4 + u * 6)) - g * 1.6); d = 18.5 - u * 5 + 10 * sg + w; y = Math.round(d); y0 = Math.round(18.5 - u * 5 - 5 + 10.8 * sg + w * 1.15); y1 = y0 - 1;
    px(x, y0, r); if (x === 53 || x === 58 || x === 64 || x === 69 || x === 81 || x === 87 || x === 94 || x === 99) for (d = y0 + 1; d < y; d++) px(x, d, r2); if (x === 66 || x === 67 || x === 90) { px(x, y + 1, r); continue; } px(x, y, x % 3 === 2 ? r2 : c1); px(x, y + 1, c); if (sn > 0.25) px(x, y - (sn > 0.6 ? 1 : 0), sno); }
  for (y = 0; y < 8; y++) { px(48, 12 + y, r2); px(49, 12 + y, c); px(103, 7 + y, r2); px(104, 7 + y, c); } if (sn > 0.25) { px(48, 11, sno); px(49, 11, sno); px(103, 6, sno); px(104, 6, sno); }
}
/* foxfire: little shelves of glowing fungus in the moss, breathing slowly */
var FG_ = [[8, 30, 3], [12, 43, 4], [48, 33, 3], [52, 46, 4], [112, 47, 4], [121, 37, 3], [103, 57, 4], [92, 60, 3], [57, 56, 2]];
function fungi(k) {
  var n, a, b = (HW[2] + 0.35 * HW[1]) * (1 - 0.55 * P.sn) , q, x, c = ['#7cffd0', '#a4ff9c', '#7ce4ff']; if (b < 0.03) return;
  for (n = 0; n < FG_.length; n++) { q = FG_[n]; if (q[1] > 54 && P.fl > 0.6) continue; a = b * (0.72 + 0.28 * Math.sin(k.t * 0.7 + n * 1.9)) * (n === 3 ? 1 - smooth01(P.v, 0.88, 1.1) : 1); puff(q[0] + 1, q[1], 7 + q[2], c[n % 3], 0.34 * a); for (x = 0; x < q[2]; x++) { px(q[0] + x, q[1] + (x & 1), c[n % 3], a); if (x & 1) px(q[0] + x, q[1] - 1, c[n % 3], a * 0.5); } }
}
function bow(s, dt, a) {
  var x, y, d, i, cl = [[255, 110, 110], [255, 186, 90], [255, 240, 120], [124, 228, 140], [110, 194, 255], [168, 140, 244]]; if (a < 0.01) return;
  for (y = 22; y < 56; y++) for (x = 45; x < W; x++) { d = 33 - Math.sqrt((x - 80) * (x - 80) + (y - 60) * (y - 60)); if (d < 0 || d >= 5.5) continue; i = Math.floor(d / 5.5 * 6); bl3((y * W + x) * 3, cl[i], a * 0.6 * (0.45 + 0.55 * smooth01(y, 22, 40)) * smooth01(x, 46, 60)); }
}

/* ================= now and then something larger ================= */
var EV = { clear: ['sg', 'bd', 'lg', 'sf'], partly: ['sf', 'sg', 'bd', 'lg'], windy: ['lg', 'sf', 'bd', 'sg'], cloudy: ['rk', 'bd', 'sg', 'lg'], fog: ['sg', 'sf', 'lg'], rain: ['rk', 'sg', 'lg'], downpour: ['lg', 'rk', 'sg'], hail: ['rk', 'sg', 'lg'], sleet: ['ib', 'rk', 'sg'], snow: ['ib', 'sd', 'ib', 'bd'], lightning: ['rk', 'bd', 'lg'], storm: ['lg', 'sg', 'rk'] }, EVK = ['sg', 'lg', 'rk', 'bd', 'sf', 'ib', 'sd'];
function events(s, dt) {
  var i, q, L = EV[s.sc]; for (i = 0; i < 7; i++) if (s[EVK[i]] < 90) s[EVK[i]] += dt;
  s.et -= dt; if (s.et <= 0) { q = L[s.en % L.length]; s.en++; if (q === 'bd' && HW[2] > 0.5) q = 'sg'; if (s[q] > 14) s[q] = 0; s.et = 9 + 3 * hsh(s.en * 3.7); }
}
function splash(x, y, u, h, c) { /* a crown of water: uneven pointed jets that rise and fall */ var i, a, b; if (u < 0 || u > 1) return; for (i = -4; i <= 4; i++) { a = h * (1 - Math.abs(i) / 5.5) * (0.6 + 0.6 * hsh(i * 3.3 + x)) * Math.sin(u * PI); for (b = 0; b < a; b++) px(x + i * (0.8 + u * 0.7), y - b, c, b > a - 1.5 ? 0.75 : 1); } }
function ringw(x, y, u, c) { var r = 2 + u * 11, i, X; if (u < 0 || u > 1) return; for (i = 0; i < 40; i++) { X = i / 40 * TAU; var a = Math.round(x + Math.cos(X) * r), b = Math.round(y + Math.sin(X) * r * 0.3); if (a >= 0 && a < W && b > 49 && b < H && G.m[b * W + a] === 16) px(a, b, c, (1 - u) * 0.8); } }
/* a trunk comes over the lip, tips, dives through all three drops, comes up again and floats off to the left */
function log(k, s) {
  var u = s.lg, x, y, a, l = 9, i, c, d, f; if (u > 24) return; var W5 = hue(15, 5, [3, 2, 3]), D = [hue(10, 0, [1, 1, 1]), hue(10, 2, [2, 2, 2]), hue(10, 4, [3, 3, 3])];
  if (u < 1.6) { x = 84 - u * 1.5; y = 14.6; a = 0.05; } else if (u < 2.3) { f = (u - 1.6) / 0.7; x = 81.6; y = 14.6 + f * f * 4; a = f * 1.35; } else if (u < 3.7) { f = (u - 2.3) / 1.4; y = 18.6 + 37 * f * (0.45 + 0.55 * f); x = 81.6 - 6 * f + DX[clamp(Math.round(y), 15, 54)] * 0.5; a = 1.35 + 0.5 * Math.sin(f * 7); if (y > 54) return; } else if (u < 5) { splash(75.6, 55, (u - 3.7) / 1.1, 13, W5); ringw(75, 57, (u - 3.7) / 1.3, W5); if (u < 4.6) return; f = (u - 4.6) / 0.4; x = 72; y = 61 - f * 2; a = 0.5 * (1 - f) + 0.1; } else { x = 72 - (u - 5) * 4.6; y = 59.4 + 1.4 * smooth01(u, 5, 9) + 0.5 * Math.sin(k.t * 1.6); a = 0.1 * Math.sin(k.t * 0.9); if (x < -9) return; c = hue(16, 4, 2); for (i = 0; i < 6 + 3 * Math.sin(u * 2); i++) if (i % 4 !== 3) { px(x + 6 + i, y + 1, c, 0.7); if (i > 2) px(x + 5 + i, y + 2, c, 0.4); } }
  for (i = -l / 2; i <= l / 2; i += 0.5) for (d = 0; d < 3; d++) { var X = Math.round(x + Math.cos(a) * i - Math.sin(a) * (d - 1)), Y = Math.round(y + Math.sin(a) * i + Math.cos(a) * (d - 1)); if (u >= 4.6 && d === 2 || u < 1.7 && Y > 15) continue; if (u > 2.3 && u < 3.7 && m1(i * 3 + d * 5 + Math.floor(u * 9), 7) < 1) continue; px(X, Y, a > 0.8 ? D[d === 0 ? 1 : d === 1 ? 2 : 0] : D[2 - d]); }
  if (u > 2 && u < 2.3 || u >= 4.6) return; [29, 43].forEach(function (Y, n) { splash(80 - n * 3, Y, (u - (n ? 3.32 : 2.95)) / 0.6, 6, W5); });
}
/* four stones break off beside the lip, knock on a ledge and drop into the pool */
function rocks(k, s) {
  var u = s.rk, n, t, x, y, c, w = hue(15, 5, [3, 2, 3]); if (u > 6) return; c = [hue(10, 2, [2, 2, 2]), hue(10, 0, [1, 1, 0])];
  for (n = 0; n < 4; n++) { t = u - n * 0.32 - (n > 2 ? 0.4 : 0); if (t < 0) continue; if (t < 1.05) { x = 94.5 - n * 2.6 + Math.sin(t * 9) * 0.3; y = 17 + 27 * t * t; } else if (t < 1.85) { x = 94.5 - n * 2.6 - (t - 1.05) * (9 - n * 5); y = 46.5 - 13 * (t - 1.05) + 32 * (t - 1.05) * (t - 1.05); } else { x = 94.5 - n * 2.6 - 0.8 * (9 - n * 5); splash(x, 56, (t - 1.85) / 0.8, 5 + 2 * (n & 1), w); ringw(x, 57.5, (t - 1.85) / 1.5, w); continue; } px(x, y, c[0]); px(x + 1, y, c[0]); px(x, y + 1, c[1]); px(x + 1, y + 1, c[1]); if (n < 2) { px(x - 1, y + 1, c[1]); px(x - 1, y, c[0]); px(x, y + 2, c[1]); px(x + 1, y + 2, c[1]); px(x, y - 1, c[0]); } }
}
/* a kingfisher crosses low over the pool: once out, the next time home */
var KF = [['..b.....', '..bb....', 'kbbbbhh.', '..ooohwk'], ['........', 'kbbbbhh.', '..bbohwk', '..bb....']];
function bird(k, s) { var u = s.bd / 2.7, f = s.en & 1, x, y; if (u > 1.05) return; x = f ? 134 - 146 * u : -10 + 146 * u; y = 49 - 9 * Math.sin(u * PI) + Math.sin(u * 9); sprite(KF[Math.floor(k.t * 6) & 1], { b: mix('#28b4e8', CUR[3], 0.35 * (1 - HW[0])), h: mix('#1c8ccc', CUR[3], 0.35 * (1 - HW[0])), o: '#ff9850', w: '#ffffff', k: mix('#3c4c84', CUR[3], 0.3) }, x, y, f); }
/* a piece of the ice curtain lets go; snow slides off the rim */
function breaks(k, s) {
  var u = s.ib - 0.4, i, x, y, c, w; if (u > 0 && u < 2.4 && P.ice > 0.3) { c = [hue(13, 5, 3), hue(13, 2, 2)]; w = hue(15, 5, [3, 2, 3]); for (i = 0; i < 7; i++) { y = 30 + (i % 3) * 3 + 22 * Math.max(0, u - i * 0.03) * Math.max(0, u - i * 0.03) + 3 * u; x = 63.5 + i * 1.2; if (y < 54) for (var q = 0; q < 4 + i % 3; q++) { px(x, y + q, c[(q + i) & 1]); } else splash(x + (i - 3) * 2, 55, (u - 0.95 - i * 0.02) / 1, 7, w); } ringw(66, 57, (u - 1) / 1.3, w); }
  u = s.sd; if (u < 3.4 && P.sn > 0.4) { c = hue(11, 5, [3, 2, 3]); for (i = 0; i < 46; i++) { x = 47 + 9 * hsh(i * 3.7); w = u - hsh(i * 1.3) * 1.5; y = 19 + 17 * w * w + 3 * w; if (w < 0 || y > 52) continue; px(x + Math.sin(i + u * 2), y, c, i % 3 ? 0.9 : 0.55); if (i % 2) px(x + Math.sin(i + u * 2) + 1, y, c, 0.7); } }
}

/* ================= what falls from the sky ================= */
function sky_(k, s) {
  if (W3.strip) return; var R = s.rn, i, q, a, dt = k.dt, x, y, n, sl = P.bl * 0.55 + 0.04, big = clamp((P.rn - 0.5) * 2, 0, 1), rn = clamp((P.rn - 0.1) * 1.2, 0, 1), hl = clamp((P.hl - 0.25) * 1.35, 0, 1), st = clamp((P.st - 0.25) * 1.35, 0, 1), fk = clamp((P.fk - 0.25) * 1.35, 0, 1), c, l;
  if (!R) { R = s.rn = []; for (i = 0; i < 170; i++) R.push({ x: hsh(i * 3.3) * 170 - 40, y: hsh(i * 5.1) * 70 + 1e-9, r: hsh(i * 1.9), k: -1, b: 1e-9, g: 52.5 + hsh(i * 9.7) * 11 }); for (i = 0; i < 170; i++) R[i].k = kind(R[i].r, rn, hl, st, fk); }
  var cr = mix(hue(15, 5, [3, 2, 3]), [255, 255, 255], 0.3), cs = hue(11, 5, [3, 2, 3]), rp = hue(16, 5, 3);
  for (i = 0; i < 170; i++) { q = R[i];
    if (q.b > 0.001) { /* a hailstone hops where it struck */ q.b += dt; a = q.b / 0.55; if (a > 1) { q.b = 1e-9; q.y = -3; q.x = hsh(i * 3.3 + k.t) * 150 - 14; q.k = kind(q.r, rn, hl, st, fk); } else { x = q.x + (hsh(i) - 0.5) * 9 * a; px(x, q.g - 5 * Math.sin(a * PI), cs); px(x + 1, q.g - 5 * Math.sin(a * PI), cs); } continue; }
    n = q.k; if (n < 0) { q.y += dt * 60; if (q.y > 64) { q.y = -3 - 20 * hsh(i * 2.2); q.k = kind(q.r, rn, hl, st, fk); q.x = hsh(i * 3.3 + k.t) * (150 + 40 * sl) - 14 - 40 * sl; } continue; }
    q.y += dt * (n === 0 ? 64 + 26 * q.r + 14 * big : n === 1 ? 62 : n === 2 ? 34 + 12 * hsh(i * 1.3) : 7 + 5 * hsh(i * 1.3)); q.x += dt * (n === 0 ? 70 : n === 1 ? 12 : n === 2 ? 16 : 7 + 20 * P.bl) * (sl + (n === 3 ? 0.1 : 0)); x = q.x; y = q.y;
    if (y > q.g || y > 64) { if (n === 1 && y <= 66) { q.b = 0.01; continue; } if (n === 0 && i % 2 && x > 0 && x < 100) { px(x - 1, q.g, rp, 0.8); px(x + 1, q.g, rp, 0.8); if (big > 0.5) px(x, q.g - 1, rp, 0.8); } q.y = -3; q.x = hsh(i * 3.3 + k.t) * (150 + 60 * sl) - 14 - 60 * sl; q.k = kind(q.r, rn, hl, st, fk); continue; }
    if (n === 0) { l = 3 + 3 * big; for (a = 0; a < l; a++) px(x - a * sl * 0.9, y - a, cr, (0.66 + 0.2 * big) * (1 - a / l * 0.6)); }
    else if (n === 1) { px(x, y, cs); px(x + 1, y, cs); px(x, y + 1, cs); px(x + 1, y + 1, cs, 0.8); }
    else if (n === 2) { px(x, y, cs); px(x - 0.3, y - 1, i % 3 ? cr : cs, 0.75); if (i % 3 === 0) px(x + 1, y, cs, 0.8); }
    else { x += Math.sin(k.t * 0.9 + i) * 2; px(x, y, cs); if (i % 3 === 0) { px(x + 1, y, cs, 0.9); px(x, y + 1, cs, 0.9); } } }
  /* rings on the pool: rain, and hail that peppers it */
  a = Math.max(rn, hl, st * 0.6); if (a > 0.03) for (i = 0; i < 26; i++) { if (hsh(i * 6.1) > a) continue; n = k.t * (1.1 + 0.4 * hsh(i * 2.7)) + hsh(i * 9.1); y = Math.floor(n); n -= y; x = hsh(y * 1.7 + i * 11.3) * 104; y = 55 + hsh(y * 3.1 + i * 7.9) * 8; l = 1 + n * 3; if (hl > 0.5 && n < 0.35) { px(x, y - 1, cs); px(x, y - 2, cs, 0.7); } px(x - l, y, rp, (1 - n) * 0.8); px(x + l, y, rp, (1 - n) * 0.8); if (n > 0.3) { px(x - l + 1, y - 1, rp, (1 - n) * 0.5); px(x + l - 1, y - 1, rp, (1 - n) * 0.5); } }
  /* leaves stream past in a gale */
  a = Math.max(wt(s, 'windy'), 0.6 * wt(s, 'storm')); if (a > 0.05) for (i = 0; i < 9; i++) { if (i / 9 > a) continue; n = m1(k.t * (0.17 + 0.05 * hsh(i * 3.1)) + hsh(i * 5.7), 1); x = -6 + n * 142; y = 20 + 34 * hsh(i * 8.3) + 5 * Math.sin(n * 11 + i); c = hue(i % 3 ? 6 : 9, i % 2 ? 5 : 4, 3); px(x, y, c); px(x + 1, y + (Math.floor(k.t * 3 + i) & 1 ? 1 : 0), c); if (i % 2) px(x + 2, y + (Math.floor(k.t * 3 + i) & 1 ? 1 : 0), c); }
}
function kind(r, rn, hl, st, fk) { return r < rn * 0.95 ? 0 : r < hl * 0.27 ? 1 : r < st * 0.45 ? 2 : r < fk * 0.52 ? 3 : -1; }

W3.add({ id: 'waterfallgorge', name: 'Waterfall Gorge', how: 'One mighty fall in three drops fills a mossy gorge; a second one shows through a rock arch, ribbons run down basalt columns, ferns nod in front. The weather is the water: ropes of jade and white in the sun, bent sideways by the wind, brown and huge in a downpour, curtains of ice in snow, lit from behind by lightning; at dusk one band of sun is left on the upper fall, at night the water is silver and foxfire glows in the moss', ev: [], draw: function (c, o) {
  var k = wk(c, o), s = c.st.wfg || (c.st.wfg = {}), F, a; if (!G) build(); k.s = s; state(k, s, o); events(s, k.dt);
  storm_(k, s); F = flash(k, s); F.a *= Math.max(wt(s, 'lightning'), wt(s, 'storm') * 0.75); if (F.a < 0.02) F.a = 0;
  if (s.sfr.on && wt(s, 'storm') < 0.5) F = { a: s.sfr.flash, n: F.n };
  pals(F.a); heaven(k, s, F);
  river(s); land(s); ribbons(s); falls(s); rocks(k, s); log(k, s); breaks(k, s); foam(k, s); bridge(k, s); mist(k, s, F); light(k, s);
  if (s.bow >= 0) { s.bow += k.dt; if (s.bow > 85) s.bow = -1; } s.bi = clamp(s.bi + (s.bow > 6 && s.hr === 0 ? k.dt / 7 : -k.dt / 12), 0, 1); bow(s, k.dt, smooth01(s.bi, 0, 1) * HW[0]);
  near_(k, s); if (P.fg > 0.02) fogs(k, s); bird(k, s); fungi(k); ferns(s); sky_(k, s);
} });
