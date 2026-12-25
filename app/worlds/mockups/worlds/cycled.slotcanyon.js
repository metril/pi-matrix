/* Slot Canyon, twelve weathers, nobody there. We stand on the sand between two walls that swirl like frozen waves; a ribbon of sky winds
   above, everything leads to a glowing bend with a twisted juniper, an old flood log is wedged high between the walls.
   The stone is one map of light (level per pixel) read through a ramp from violet over magenta and coral to apricot; waves of light run
   along the bands by cycling the lookup. Weather and hour are eased numbers. s.wt weather weights, s.hw hour weights, s.g slow ground. */
var WX = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
/* be beam, su sun behind passing cloud, sf sand falls, bl wind, oc overcast, lc low torn cloud, ms storm mass, th thundercloud, fg fog, hz haze, rn rain,
   hl hail, st sleet, fk flakes | slow: lu wet walls, wf water over the rims, fl water level, sp mud, pd pool size, sn snow, ha lying hail, sl slush, ic icicles */
var NUM = {
  clear: { be: 1, sf: 0.4, pd: 0.76 },
  partly: { be: 0.95, sh: 1, sf: 0.3, bl: 0.1, pd: 0.76 },
  windy: { be: 0.8, sf: 1, bl: 1, pd: 0.56 },
  cloudy: { oc: 0.85, sf: 0.24, pd: 0.76 },
  fog: { fg: 1, be: 0.1, sf: 0.08, pd: 0.78 },
  rain: { oc: 1, rn: 0.5, hz: 0.15, lu: 0.8, wf: 0.4, fl: 0.2, pd: 1 },
  downpour: { lc: 1, oc: 0.4, rn: 1, hz: 0.3, lu: 1, wf: 1, fl: 0.62, sp: 0.45, pd: 1 },
  hail: { hc: 1, be: 0.35, hl: 1, ha: 1, lu: 0.25, pd: 0.7, bl: 0.12 },
  sleet: { oc: 1, st: 1, sl: 1, ic: 1, lu: 0.65, hz: 0.2, wf: 0.12, pd: 0.85, bl: 0.12 },
  snow: { oc: 0.35, fk: 1, sn: 1, be: 0.25, pd: 0.72 },
  lightning: { th: 1, sf: 0.3, pd: 0.7 },
  storm: { ms: 1, rn: 0.85, bl: 1, lu: 0.9, wf: 0.8, fl: 1, sp: 1, pd: 1 }
};
var KEYS = ['be', 'sh', 'sf', 'bl', 'oc', 'lc', 'ms', 'hc', 'th', 'fg', 'hz', 'rn', 'hl', 'st', 'fk', 'lu', 'wf', 'fl', 'sp', 'pd', 'sn', 'ha', 'sl', 'ic'];
var UP = { lu: 8, wf: 8, fl: 13, sp: 8, pd: 10, sn: 13, ha: 11, sl: 12, ic: 12 }, COME = { lu: 3, wf: 4.5, fl: 6, sp: 5, pd: 4, sn: 4, ha: 3.5, sl: 4, ic: 5 }, UPS = Object.keys(UP);
/* by day, dusk, night: sky top, middle, foot | cloud dark, lit | stone, five stops from shade to light | light | air */
var LT = {
  clear: ['2484dc 58b4f0 b8e8f8 b0c0e0 ffffff 7c3c98 bc4488 f0645c ff9c54 ffdc98 fff4d0 f4c8b0', '40388c a85c98 ffac74 744880 ffb888 482070 84287c d84058 ff8038 ffd070 ffdc9c d07888', '0c1450 243484 5468b8 1c2868 98a8e8 2c2468 4c3488 744894 a870a8 d8b0c4 dce8ff 5058a0'],
  partly: ['2c6cd8 6ca4f4 c8e0fc 98a8dc ffffff 6c44a4 a84c98 e06878 fc9c74 ffdcb0 fff0dc e4c4d0', '205c84 78a8a4 fce0a0 58649c ffe0a8 38306c 783870 c05860 f09858 ffe094 ffe8b0 c8a498', '1c1858 44348c 8468bc 3c3078 b8a8f0 342468 583c8c 885098 b47cb4 dcb8dc e4dcff 6850a0'],
  windy: ['1074c4 50acdc ffe4b0 e4c49c fff4d8 98406c d05860 f88048 ffb450 ffe89c fff8d0 fcd0a0', '6c2050 dc5038 ffb440 8c3450 ffa858 542048 a02c48 e85030 ff9830 ffe078 ffe090 e08058', '083040 145c6c 54a09c 184c5c 88c8c4 1c3c60 38547c 647c88 98a894 d8dcb8 d0f8ec 4c8890'],
  cloudy: ['98a0c0 b4b8d0 d8d4e0 98a0c0 dcdcec 70549c 9c609c c47c94 e0a094 f4ccb4 f4e8ec d0c0d4', '4c4878 90789c e8b0a4 4c446c b48ca4 443468 744878 a86478 d08c80 f0c4a0 f0ccb8 a08cac', '18244c 384c84 8c9cd4 24305c 6474a8 283060 3c447c 5c5c90 8480a8 b8b4cc c8d4fc 5c6898'],
  fog: ['dcd4e4 e8dce4 f4e8e4 d0c8d8 fcf4f4 9c6ca0 c07c9c e09890 f8b890 ffe0b8 fff4e8 ecd8e0', '9c80a8 d898a0 fcc8a0 a87ca0 fcd0b0 6c4080 a05484 d87474 f8a070 ffd498 ffdcb0 e0a0a0', '3c4c80 6478b0 acbce4 485484 a4b4dc 2c3470 404888 6868a4 989cc4 d0ccE4 dce8ff 7488c0'],
  rain: ['6890ac 84acc0 b0d0d8 5c80a0 a8c8d4 583c80 8c4078 bc5468 d87c68 f0b890 dcf0f4 9cb4c8', '2c4c68 58808c b4d0b4 284860 7ca8a8 302854 603060 983c54 c86850 ecac74 cce8d8 74909c', '0c2440 1c5478 70b8dc 103450 4884a8 1c2450 343464 584c78 847490 b4acb8 c0f0ff 4478a0'],
  downpour: ['4c6880 6884a0 98b8c8 40607c 88a8b8 4c4480 784478 a05070 bc746c dcac94 c8e4ec 88a4bc', '302858 54489c 9484d0 2c2450 6c60ac 2c1c58 542468 883c78 b86480 e4a89c bcb4f4 6c60a8', '0c1c30 1c3c54 40748c 0c2438 387080 182c50 284464 446080 6c8898 a4bcbc 8ce0e0 346880'],
  hail: ['348cc0 78c4d4 ecf8e0 5488b4 f4fcfc 604ca0 a04c98 e06c74 fca070 ffe4b8 fcfff8 d4dcec', '204c5c 60907c f4ec8c 2c4c5c bcc480 342c60 703064 b85050 e8904c fce484 f8f4a8 a8b490', '0c3448 1c647c 70c0cc 14445c 70bcc8 1c3058 2c5078 507494 88a4ac c0dcd4 d4fcff 5898ac'],
  sleet: ['8088a4 98a0b8 bcc4d4 707890 b4b8cc 504c84 78588c 9c6c94 b898b0 dcccd8 dce0ec acb0c4', '4c4060 786c7c d0b098 443c54 98848c 382c54 5c4068 885c74 ac808c d4b0ac dcc0b4 90808c', '1c2434 30405c 6478a0 202840 58688c 242844 38405c 545878 787c98 a8b0c4 b0c4e4 546488'],
  snow: ['7cacdc acd0f0 f0f4fc 98b8e0 fcfcff 7458ac ac64a8 e08094 fcac8c ffe0c0 ffffff e0e0f8', '4444a0 a088cc ffd0c0 6860b0 fccccc 3c3080 744094 c06098 f09488 ffd4a8 ffe0d0 b098d0', '142460 2c4894 6c94d4 345098 98bcec 283474 40509c 6870b4 989cc8 ccd0e8 e0f0ff 6488c4'],
  lightning: ['4468e0 8c9cfc ffd4d0 6858b0 fff0f0 6438a0 a44098 e05c80 fc946c ffd4a0 fff0e0 d4b0e0', '281858 84406c ffa468 3c2060 f89888 3c1868 7c2470 c83858 f47440 ffc470 ffc890 a85c80', '0c0c34 302870 8860c4 1c1444 9080dc 301c64 543088 804ca4 ac78c4 dcb4ec d0bcff 6848a4'],
  storm: ['50607c 7c8ca0 fce0a0 445470 9ca8b8 4c3c70 74406c a04c5c c07058 e4a880 ecdccc 988ca0', '1c1834 483050 f48c50 181428 68485c 2c1c48 58244c 903440 c86438 f4a45c fcb88c 785068', '0c1020 1c2444 586cac 0c1024 34406c 1c2048 303460 505080 7c749c b0a4bc a8bcf8 48588c']
};
for (var q0 in LT) LT[q0] = LT[q0].map(function (l) { return l.split(' ').map(function (h) { return C('#' + h).map(function (v) { return v + 1e-7; }); }); });
/* how strong: open sky on the stone, glow of the bend, the burning upper walls; day dusk night */
var LW = {
  clear: [0.72, 0.56, 0.12, 0.5, 0.75, 0.75, 0.74, 0.4, 0], partly: [0.74, 0.5, 0.1, 0.56, 0.7, 0.6, 0.74, 0.4, 0], windy: [0.96, 0.5, 0.14, 0.52, 0.5, 0.7, 0.8, 0.36, 0],
  cloudy: [0.92, 0.36, 0, 0.8, 0.5, 0.1, 0.8, 0.44, 0], fog: [0.66, 0.85, 0, 0.62, 0.9, 0, 0.72, 0.6, 0], rain: [0.8, 0.34, 0, 0.74, 0.5, 0, 0.8, 0.44, 0],
  downpour: [0.82, 0.24, 0, 0.8, 0.36, 0, 0.88, 0.4, 0], hail: [0.92, 0.5, 0.08, 0.66, 0.6, 0.3, 0.84, 0.4, 0], sleet: [0.86, 0.26, 0, 0.8, 0.42, 0, 0.88, 0.4, 0],
  snow: [0.96, 0.5, 0, 0.72, 0.6, 0.2, 0.82, 0.44, 0], lightning: [0.8, 0.56, 0, 0.56, 0.75, 0.24, 0.74, 0.5, 0], storm: [0.8, 0.4, 0, 0.68, 0.7, 0, 0.84, 0.44, 0]
};
for (q0 in LW) LW[q0] = Float64Array.from(LW[q0]);
var NV = WX.map(function (w) { return Float64Array.from(KEYS, function (q) { return NUM[w][q] || 0; }); }), HRS = [0, 1, 2];

/* ---- the place ---- */
var G = null, VX = 76, VY = 33, NT = 20;
function pl(P_, x) { for (var i = 1; i < P_.length; i++) if (x <= P_[i][0]) { var a = P_[i - 1], b = P_[i], u = (x - a[0]) / (b[0] - a[0]); u = clamp(u, 0, 1); u = u * u * (3 - 2 * u); return a[1] + (b[1] - a[1]) * u; } return P_[P_.length - 1][1]; }
/* the walls, farthest first: side, edge at height y, rim, foot at the edge and its fall towards us, depth */
var WL = [
  { s: 0, e: [[0, 74], [40, 90]], r: function (x) { return 19 - (x < 81 ? 81 - x : 0) * 0.62 - (x > 84 ? x - 84 : 0) * 1.5 + 0.7 * Math.sin(x * 0.8); }, f: 37, g: 0, z: 0.8, all: 1 },
  { s: 1, e: [[0, 95], [7, 93], [16, 86], [27, 87.5], [37, 83.5]], r: function (x) { return 5 - (x - 86) * 0.5; }, f: 38.5, g: 0.1, z: 0.66 },
  { s: 0, e: [[0, 66], [6, 63.5], [16, 70.5], [27, 66], [38, 67]], r: function (x) { return 6 - (68 - x) * 0.6; }, f: 39.5, g: 0.1, z: 0.6 },
  { s: 1, e: [[0, 99], [10, 94], [19, 96], [31, 90], [42, 93]], r: function () { return -9; }, f: 43, g: 0.2, z: 0.4 },
  { s: 0, e: [[0, 63.5], [9, 58], [20, 61.5], [33, 56.5], [44, 59]], r: function () { return -9; }, f: 44.5, g: 0.2, z: 0.36 },
  { s: 1, e: [[0, 111], [11, 104], [21, 101], [24, 105], [36, 109], [50, 103]], r: function () { return -9; }, f: 49, g: 0.36, z: 0.14 },
  { s: 0, e: [[0, 53], [12, 41], [25, 45], [28, 46], [32, 39], [44, 34], [52, 36]], r: function () { return -9; }, f: 49.5, g: 0.3, z: 0.12 }
];
/* ledges: where the thin falls come from. x, top, foot, half width in flood, near(0)..far(1) */
var FALL = [{ x: 45.5, y: 27, b: 48.5, w: 2.4 }, { x: 101, y: 21, b: 47.5, w: 2 }, { x: 72.5, y: 17, b: 37.5, w: 1.1 }, { x: 93.5, y: -1, b: 43, w: 1.4 }];
var RIV = [[36, 78], [41, 75], [47, 70], [54, 66], [64, 70]];
function build() {
  var f = function () { return new Float32Array(NP); }, x, y, i, n, q, d, a, b, e;
  G = { m: new Uint8Array(NP), z: f(), A: f(), B: f(), U: f(), K: f(), M: f(), sn: f(), ha: f(), sl: f(), fl: f(), pd: f(), ph: new Uint8Array(NP), p2: new Uint8Array(NP), wl: new Int8Array(NP), N: tile(16, 8, 3), S: tile(40, 6, 71), lv: f(), sky: [], u: new Int16Array(NP), v: new Int16Array(NP), mi: new Int16Array(NP), ed: f(), cv: new Uint8Array(NP) };
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) {
    i = y * W + x; var m = 0, z = 1, A = 0, B = 0, U = 0, K = 0, M = 0, sn = 9, ha = 9, sl = 9, fl_ = 9, pd = 9, wl = -1, st = 0, ed = 0;
    if (y >= 37) { /* the sand */
      m = 2; z = Math.max(0.04, 0.74 - (y - 37) * 0.027); a = pl(RIV, y); e = Math.abs(x - a); d = 2.4 + (y - 36) * 0.2;
      A = 0.56 - 0.1 * smooth01(e, 14, 52); B = 0.5 * Math.exp(-((x - 77) * (x - 77) / 260 + (y - 37) * (y - 37) / 90)); M = 0.3;
      b = Math.sin(y * 1.25 + 1.8 * Math.sin(x * 0.055 + 1) + x * 0.045); K = b > 0.62 ? 0.055 : b < -0.72 ? -0.055 : 0; st = y * 0.4 + x * 0.02;
      n = wnoise(x * 0.12, y * 0.35); sn = 0.16 + 0.3 * n + 0.5 * smooth01(e, 20, 50) + 0.16 * smooth01(y, 58, 64);
      ha = 0.2 + 0.72 * wfbm(x * 0.17, y * 0.5); sl = 0.12 + 0.86 * wfbm(x * 0.15 + 9, y * 0.55);
      fl_ = Math.max(0.03, 0.07 + (e - d * 0.4 + (wnoise(x * 0.35, y * 0.6) - 0.5) * 2) / (11 + (y - 36) * 1.9)); if (fl_ > 0.5) fl_ = 0.5 + 0.14 * (1 - Math.exp((0.5 - fl_) * 3));
      a = (x - 83 + (y - 53) * 0.7) / 29; b = (y - 53.4) / 8.4; a = Math.sqrt(a * a + b * b) + (wnoise(x * 0.16 + 3, y * 0.3) - 0.5) * 0.2 + 0.05 * Math.sin(x * 0.24); pd = a; G.mi[i] = clamp(Math.round(39 - (y - 47) * 1.35), 2, 45);
      var pr = 34 / (y - 32); G.u[i] = Math.round((x - pl(RIV, y)) * pr * 1.8 + 400); G.v[i] = Math.round(pr * 34); }
    for (n = 0; n < WL.length; n++) {
      q = WL[n]; e = pl(q.e, y); d = q.s ? x - e : e - x; if (q.all) d = x > 62 && x < 92 ? 6 + (x - 62) * 0.3 : -1; if (d < 0 || y < q.r(x)) continue;
      a = q.f + d * q.g + 0.7 * Math.sin(x * 0.4 + n); if (y >= a) continue;
      m = 1; z = q.z; wl = n; fl_ = 9; pd = 9; ed = d;
      /* bands: level strata run to the vanishing point, bent by the old water */
      var dd = Math.abs(x - VX) * 0.5 + (n < 3 ? 16 : 21), h = (VY - y) / dd * (n < 3 ? 4.4 : n < 5 ? 5.6 : 7.4), X = q.s ? 127 - x : x;
      var sw = 1.15 * Math.sin(X * 0.085 + y * 0.055 + n * 1.3) + 0.7 * Math.sin(X * 0.16 - y * 0.1 + n * 2.1), sc = Math.cos(X * 0.085 + y * 0.055 + n * 1.3) + 0.6 * Math.cos(X * 0.16 - y * 0.1 + n * 2.1);
      st = h + sw + n * 0.7; b = st - Math.floor(st);
      if (n < 3) sw *= 0.7; K = b < 0.16 ? 0.075 : b < 0.5 ? 0.02 : b < 0.84 ? -0.02 : -0.075;
      /* hollows: the side turned to the slit is light, the overhang dark */
      A = 0.36 + 0.13 * sc + 0.3 * Math.exp(-d / (n > 4 ? 7 : 5)) + 0.1 * (1 - y / 45) + (n === 0 ? 0.24 : n < 3 ? 0.12 : 0); if (n > 4) A += 0.06 - 0.16 * smooth01(d, 14, 60);
      if (d < 1.3 && n) A += 0.12;
      e = Math.sqrt((x - 78) * (x - 78) + (y - 27) * (y - 27) * 1.3); B = Math.exp(-e / (n === 0 ? 30 : n < 3 ? 17 : 24)) * (n === 0 ? 0.92 : 0.8) * (0.86 + 0.24 * sc);
      a = q.s ? 7 : 24 - (60 - x) * 0.1; U = n === 0 ? 0.35 : (y < a + 2.2 * Math.sin(X * 0.13 + n) ? 1 : y < a + 3 + 2.2 * Math.sin(X * 0.13 + n) ? 0.55 : 0) * (q.s ? 0.5 : 0.8) * (0.8 + 0.25 * sc);
      M = (0.5 + 0.4 * Math.exp(-d / 12)) * smooth01(y, -6, 40) * (n === 0 ? 0.3 : 1) * (0.8 + 0.3 * sc);
      a = q.f + d * q.g - y; if (a < 2.5) A -= 0.07; /* a little shade at the foot */
      sn = b < 0.36 && sc < 0.75 && d < 60 ? 0.7 + b * 0.8 + 0.75 * (wnoise(X * 0.07 + n * 3, Math.floor(st) * 1.7) - 0.3) + (Math.floor(st) & 1 ? 0.35 : 0) - (y < q.r(x) + 1.6 ? 0.5 : 0) : 9; if (n === 0 && y < q.r(x) + 1.7) sn = 0.15; if ((n === 1 || n === 2) && y < q.r(x) + 1.7) sn = 0.15; ha = sn < 9 ? sn + 0.24 : 9; sl = sn < 9 ? sn + 0.16 : 9;
      fl_ = 0.6 + Math.max(0, a) / (3 + (1 - q.z) * 19); G.mi[i] = 0; if (y > 36) { pr = 34 / (y - 32); G.u[i] = Math.round((x - pl(RIV, y)) * pr * 1.8 + 400); G.v[i] = Math.round(pr * 34); } else { G.u[i] = 400 + x; G.v[i] = 280 + x * 5; }
    }
    /* left ledge */
    a = 27 + 0.9 * Math.sin(x * 0.2) * smooth01(46 - x, 2, 12) + (x < 22 ? (22 - x) * 0.2 : 0); d = 46.8 - x;
    if (d > 0 && x > 7 && y >= a && y < a + 5 * smooth01(x, 6, 22) + 0.4) { b = y - a; m = b < 1.8 ? 2 : 1; wl = 8; z = 0.1; pd = fl_ = 9; K = 0; ed = d; A = b < 1 ? 0.74 : b < 1.8 ? 0.6 : b < 3 ? 0.4 : 0.26; B = b < 1.8 ? 0.2 : 0.06; U = 0; M = b < 1.8 ? 0.7 : 0.35; sn = b < 1.8 ? 0.2 : 9; ha = b < 1 ? 0.3 + 0.5 * hsh(x >> 1) : 9; sl = b < 1.8 ? 0.35 : 9; if (d < 1.5) A += 0.12; }
    /* right ledge */
    a = 21 - (x - 101) * 0.05 + 0.8 * Math.sin(x * 0.24); d = x - 99.6;
    if (d > 0 && x < 124 && y >= a && y < a + 4.6 * smooth01(124 - x, 0, 12) + 0.4) { b = y - a; m = b < 1.8 ? 2 : 1; wl = 8; z = 0.12; pd = fl_ = 9; K = 0; ed = d; A = b < 1 ? 0.72 : b < 1.8 ? 0.58 : b < 3 ? 0.38 : 0.24; B = b < 1.8 ? 0.24 : 0.08; U = 0; M = b < 1.8 ? 0.7 : 0.35; sn = b < 1.8 ? 0.2 : 9; ha = b < 1 ? 0.3 + 0.5 * hsh(x >> 1) : 9; sl = b < 1.8 ? 0.35 : 9; }
    /* a low bench of worn stone at the right */
    a = 50.5 + Math.pow(Math.max(0, 112 - x) / 7, 2) * 2.4 + 0.6 * Math.sin(x * 0.3); if (x > 101 && y >= a && y < 60.5 + 0.8 * Math.sin(x * 0.4)) { b = y - a; m = 1; wl = 9; z = 0.05; pd = 9; ed = x - 101; e = (b + 1.2 * Math.sin(x * 0.11)) / 3.1; e -= Math.floor(e); K = e < 0.24 ? 0.05 : e > 0.75 ? -0.05 : 0; A = b < 1.2 ? 0.74 : b < 2.4 ? 0.6 : 0.46 - b * 0.02; B = 0.1; U = 0; M = b < 2.4 ? 0.7 : 0.45; sn = b < 2.6 ? 0.24 + b * 0.08 : 9; ha = b < 1.4 ? 0.35 + 0.4 * hsh(x >> 1) : 9; sl = b < 2 ? 0.4 : 9; fl_ = 0.66 + (60 - y) * 0.055; G.mi[i] = 0; }
    G.m[i] = m; G.z[i] = z; G.A[i] = A; G.B[i] = B; G.U[i] = U; G.K[i] = K; G.M[i] = M; G.sn[i] = sn; G.ha[i] = ha; G.sl[i] = sl; G.fl[i] = fl_; G.pd[i] = pd; G.wl[i] = wl; G.ed[i] = ed;
    e = Math.sqrt((x - VX) * (x - VX) + (y - 30) * (y - 30)); G.ph[i] = m1(Math.round(-e * 4.6 + st * 26 + (x < VX ? 90 : 0)), 256); G.p2[i] = m1(Math.round(st * 64 + e * 1.4), 256);
    if (!m) G.sky.push(i);
  }
}
function lat(x, y, a, b, sd) { var xi = Math.floor(x), yi = Math.floor(y), u = x - xi, v = y - yi, x1 = (xi + 1) % a, y1 = (yi + 1) % b; xi %= a; yi %= b; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); var p = hsh(xi + yi * 57 + sd), q = hsh(x1 + yi * 57 + sd), r = hsh(xi + y1 * 57 + sd), s = hsh(x1 + y1 * 57 + sd); return p + (q - p) * u + (r - p) * v + (p - q - r + s) * u * v; }
function tile(a, b, sd) { var N = new Float32Array(256 * 64), x, y; for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) N[y * 256 + x] = lat(x / 256 * a, y / 64 * b, a, b, sd) * 0.55 + lat(x / 128 * a, y / 32 * b, a * 2, b * 2, sd + 9) * 0.29 + lat(x / 64 * a, y / 16 * b, a * 4, b * 4, sd + 23) * 0.16; return N; }
function sm_(N, x, y) { var xi = Math.floor(x), yi = Math.floor(y), u = x - xi, v = y - yi, a = (yi & 63) << 8, b = (yi + 1 & 63) << 8, z = xi + 1 & 255; xi &= 255; return (N[a + xi] * (1 - u) + N[a + z] * u) * (1 - v) + (N[b + xi] * (1 - u) + N[b + z] * u) * v; }

/* ---- what the weather is just now ---- */
var P = {}, CUR = null, LV = new Float64Array(3), WR = new Uint8Array(NT * 3), SR = new Uint8Array(NT * 3), CW = null, WV = new Float32Array(256), BX = new Float32Array(W), PAL = {};
KEYS.forEach(function (q) { P[q] = 1e-9; }); P.sun = P.fa = P.bq = P.nt = P.dk = 1e-9;
function setup(s, sc, n) { s.first = true; s.wt = new Float64Array(12); s.wt[WX.indexOf(sc)] = 1; s.hw = new Float64Array(3); s.hw[n] = 1; s.g = {}; UPS.forEach(function (q) { s.g[q] = (NUM[sc][q] || 0) + 1e-9; }); s.sc = sc; s.hr = n; s.ka = 99.001; s.cv = 6.001; s.ft = 1.001; s.cy = 0.001; s.bp = 2.8 + 1e-9; s.dd = 1e-9; s.wp = 1e-9; s.et = 8.001; s.ev = null; s.gt = 0.2 + 1e-9; s.hp = 0.6 + 1e-9; s.fo = 1e-9; s.rg = []; s.ne = 0; }
function ease_(w, n, dt, T) { var z; if (w[n] >= 1) return; var t = Math.min(1, w[n] + dt / T), i = (1 - t) / (1 - w[n]); for (z = 0; z < w.length; z++) w[z] *= i; w[n] = t; }
function ground(s, sc, dt) { var i, q, v, t; for (i = 0; i < UPS.length; i++) { q = UPS[i]; v = s.g[q]; t = NUM[sc][q] || 0; if (q === 'fl' && s.ev && (s.ev.n === 'branch' || s.ev.n === 'trunk')) t = Math.max(t, Math.min(v, 0.17)); if (s.ka > COME[q] || v > t && s.ka > 2) v = v < t ? Math.min(t, v + dt / UP[q]) : Math.max(t, v - dt / UP[q] * (q === 'fl' ? 1.3 : 1)); s.g[q] = P[q] = v; } }
var FLS = [[2.2, 74, 0.8], [2.75, 80, 1], [9.4, 84, 0.75], [15.8, 71, 1], [16.4, 76, 0.7], [23.1, 80, 0.9]];
function hues(s) {
  var i, j, z, t, w, c, b, u; CUR = []; for (j = 0; j < 12; j++) CUR.push([1e-7, 1e-7, 1e-7]); LV[0] = LV[1] = LV[2] = 1e-9;
  for (z = 0; z < 12; z++) for (i = 0; i < 3; i++) { w = s.wt[z] * s.hw[i]; if (w < 0.0008) continue; b = LT[WX[z]][i]; for (j = 0; j < 12; j++) { c = CUR[j]; t = b[j]; c[0] += t[0] * w; c[1] += t[1] * w; c[2] += t[2] * w; } t = LW[WX[z]]; for (j = 0; j < 3; j++) LV[j] += t[i * 3 + j] * w; }
  /* stone and sand ramps; wet stone deepens, a flash turns everything violet-white */
  var fv = [186, 128, 255], wd = 1 - 0.1 * P.lu;
  for (i = 0; i < NT; i++) { u = i / (NT - 1) * 4; j = Math.min(3, Math.floor(u)); t = u - j; for (z = 0; z < 3; z++) { w = CUR[5 + j][z] + (CUR[6 + j][z] - CUR[5 + j][z]) * t; w *= wd + 0.12 * P.lu * (i / NT); w += (fv[z] * (0.35 + 0.65 * i / NT) - w) * P.fa * 0.66; WR[i * 3 + z] = w; } }
  for (i = 0; i < NT; i++) { u = i / (NT - 1) * 3; j = Math.min(2, Math.floor(u)); t = u - j; for (z = 0; z < 3; z++) { w = CUR[6 + j][z] + (CUR[7 + j][z] - CUR[6 + j][z]) * t; w += (CUR[10][z] * (0.45 + 0.55 * i / NT) - w) * 0.34; w *= wd; w += (fv[z] * (0.4 + 0.6 * i / NT) - w) * P.fa * 0.4; SR[i * 3 + z] = w; } }
  PAL.wh = mix(CUR[10], '#ffffff', 0.35 + 0.35 * s.hw[0]); PAL.snS = mix(CUR[10], CUR[6], 0.42 + 0.1 * P.dk); PAL.snM = mix(CUR[10], CUR[7], 0.2 + 0.1 * P.dk); PAL.snL = PAL.wh;
  PAL.w0 = mix(mix(CUR[5], CUR[1], 0.42), CUR[7], P.sp * 0.45); PAL.w1 = mix(mix(CUR[6], CUR[1], 0.6), CUR[7], P.sp * 0.42); PAL.w3 = mix(mix(CUR[10], CUR[9], 0.2 * P.sp), CUR[1], 0.24 * P.sp); PAL.w2 = mix(mix(PAL.w1, PAL.w3, 0.55), CUR[7], 0.16 * P.sp);
}
function state(k, s, o) {
  var sc = o.page && NUM[o.page] ? o.page : o.wx === 'cloudy' ? 'cloudy' : o.wx === 'rain' ? 'rain' : o.wx === 'snow' ? 'snow' : o.wx === 'storm' ? 'storm' : o.wind > 22 ? 'windy' : 'clear', n = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0, dt = k.dt, i, j, v, a, u;
  if (!s.wt) setup(s, sc, n); if (s.sc !== sc) { s.sc = sc; s.ka = 1e-9; s.et = Math.max(s.et % 15, 6.001); } s.hr = n; s.ka += dt;
  ease_(s.wt, WX.indexOf(sc), dt, 10); ease_(s.hw, n, dt, 12);
  for (i = 0; i < KEYS.length; i++) { v = 1e-12; for (j = 0; j < 12; j++) v += NV[j][i] * s.wt[j]; P[KEYS[i]] = v; } ground(s, sc, dt);
  P.nt = s.hw[2]; P.dk = 1 - s.hw[0];
  s.cy += dt * (1 + 0.7 * P.bl + 0.3 * P.lu); s.dd += dt * (1 + 9 * P.bl); s.wp += dt * (9 + 10 * P.fl + 7 * P.sp); s.gt += dt / 6; s.bp += dt * 0.075; s.cv += dt; s.fo += dt;
  s.bx = 73 + 15 * Math.sin(s.bp); v = m1(s.cv, 21); P.sun = 1 - P.sh * smooth01(v, 5, 8) * (1 - smooth01(v, 14, 17));
  P.bq = P.be * P.sun * (s.hw[0] + 0.92 * s.hw[2] + 0.08 * s.hw[1]); s.hp = clamp(s.hp + (P.sf > 0.6 ? dt : -dt * 0.4) / 18, 0.5, 1);
  /* lightning behind the rim: soft, from a fixed list */
  s.ft = m1(s.ft + dt, 29); a = 1e-9; s.fx = 78; for (i = 0; i < FLS.length; i++) { u = s.ft - FLS[i][0]; if (u >= 0 && u < 2.4) { v = (u < 0.2 ? u / 0.2 : Math.exp(-(u - 0.2) * 2.2)) * FLS[i][2]; if (v > a) { a = v; s.fx = FLS[i][1]; s.fu = u; s.fn = i; } } }
  if (!s.sfr) s.sfr = STORMF.make({ id: 'slotcanyon', x0: 62, x1: 100, y1: 20, top: 0, base: 11, ground: 19, size: 'small', free: [72, 92], designs: 'AB', light: -1, from: 1, haze: 0.1, tint: 0.7 }); STORMF.step(s.sfr, smooth01(P.th, 0, 1), k.t); if (s.sfr.on && P.ms < 0.1) { a = s.sfr.flash; s.fx = s.sfr.fx; }
  P.fa = a * (P.th + 0.8 * P.ms); if (P.fa < 0.015) P.fa = 1e-9;
  hues(s); return sc;
}

/* ---- the ribbon of sky ---- */
function spr(R) { var w = 0, a, i, x; for (i = 0; i < R.length; i++) w = Math.max(w, R[i].length); a = new Uint8Array(w * R.length); for (i = 0; i < R.length; i++) for (x = 0; x < R[i].length; x++) { var c = R[i][x]; a[i * w + x] = c === '.' ? 0 : c >= '0' && c <= '9' ? +c : c.charCodeAt(0); } return { w: w, h: R.length, a: a }; }
var CU = spr([
  '..............5555.................',
  '...........555555554...............',
  '......5555.5555555444..............',
  '....55555555555554444.5555.........',
  '...5555555555554444445555444.......',
  '.555555544444444444444444443333....',
  '5554444444444444433333333333333333.',
  '..3333333333333333322222222222222..']);
var CV = 0, SKYMASK = null;
function sky(k, s) {
  var L = G.sky, n = L.length, i, q, x, y, u, v, a, j = 0, c = [0, 0, 0], R = [], t = k.t, d = CUR[3], l = CUR[4], N = G.N, S = G.S, cl = [], z, cx = m1(s.cv, 21) * 4.6 + 21, ov = P.oc, wi = P.bl * (1 - P.ms), ms = P.ms, lc = P.lc, hc = P.hc, fa = P.fa, cu = P.sh, w;
  for (z = 0; z < 6; z++) cl.push(mix(d, l, z === 0 ? 0 : (z - 1) / 4));
  for (y = 0; y < 40; y++) { u = Math.floor(clamp(y / 18, 0, 1) * 9) / 9; a = u < 0.5 ? mix(CUR[0], CUR[1], u * 2) : mix(CUR[1], CUR[2], u * 2 - 1); R.push(a); }
  for (q = 0; q < n; q++) {
    i = L[q]; x = i & 127; y = i >> 7; a = R[y]; c[0] = a[0]; c[1] = a[1]; c[2] = a[2]; w = 0; CV = 0;
    if (ov > 0.02) { v = sm_(N, x * 0.8 + s.dd * 1.5 + 30, y * 1.9 + x * 0.3 + 5) + (ov - 1) * 0.5; w = v > 0.6 ? 2 : v > 0.5 ? 3 : v > 0.4 ? 4 : 0; if (w) bl_(c, cl[w], 0.55 * Math.min(1, ov * 1.4)); }
    if (wi > 0.05) { v = sm_(N, x * 1.1 - s.dd * 2.2 + y * 1.6, y * 2.6 - x * 0.5 + 40) - (1 - wi) * 0.4; if (v > 0.56) CV = 1; if (v > 0.56) bl_(c, cl[v > 0.66 ? 5 : 4], 0.85); }
    if (hc > 0.05) { v = sm_(N, x * 0.7 + s.dd * 2, y * 1.6 + 12) + (74 - x) * 0.012 - y * 0.012 - (1 - hc) * 0.7; if (v > 0.5) CV = 1; if (v > 0.5) bl_(c, cl[v > 0.72 ? 1 : v > 0.6 ? 2 : v > 0.54 ? 3 : 4], 1); }
    if (lc > 0.05) { v = sm_(N, x * 1.1 + s.dd * 4, y * 1.5 + 50) - y * 0.006 - (1 - lc) * 0.8; if (v > 0.36) bl_(c, cl[v > 0.62 ? 0 : v > 0.52 ? 1 : v > 0.44 ? 2 : 3], 1); }
    if (ms > 0.05) { v = (sm_(N, x * 1.3 + s.dd * 0.9, y * 2.2 + x * 0.5 + 30) - 0.5) * 2.2 + 0.4 + (11 - y - (x - 78) * 0.22) * 0.05 - (1 - ms) * 1.4; if (v > 0.32) { w = v > 1.08 ? 0 : v > 0.84 ? 1 : v > 0.6 ? 2 : v > 0.42 ? 3 : 4; bl_(c, cl[w], 1); if (fa > 0.02) bl_(c, [214, 206, 255], fa * 0.6 * Math.exp(-(x - s.fx) * (x - s.fx) / 120) * (w > 1 ? 1 : 0.5)); } }
    if (cu > 0.02) { u = Math.floor(x - cx + 17); v = y - 3 - Math.round((1 - cu) * 14 * -1); if (u >= 0 && u < CU.w && v >= 0 && v < CU.h && CU.a[v * CU.w + u]) { CV = 1; w = CU.a[v * CU.w + u]; c[0] = cl[w][0]; c[1] = cl[w][1]; c[2] = cl[w][2]; } }
    j = i * 3; fb[j] = c[0]; fb[j + 1] = c[1]; fb[j + 2] = c[2]; G.cv[i] = CV;
  }
  /* the far thundercloud: the shared storm front, only where sky shows; no stars in front of it */
  if (s.sfr.on) { if (!SKYMASK) { SKYMASK = new Uint8Array(W * H); for (i = 0; i < W * H; i++) SKYMASK[i] = G.m[i] ? 0 : 1; } STORMF.draw(s.sfr, fb, W, H, s.hw, [CUR[0], CUR[1], CUR[2]], null, SKYMASK); for (q = 0; q < n; q++) if (L[q] < 13 * W) G.cv[L[q]] = 1; }
}
function bl_(c, d, a) { c[0] += (d[0] - c[0]) * a; c[1] += (d[1] - c[1]) * a; c[2] += (d[2] - c[2]) * a; }
function inSky(x, y) { x = Math.floor(x); y = Math.floor(y); return x >= 0 && x < W && y >= 0 && y < H && !G.m[y * W + x]; }
function open_(x, y) { return inSky(x, y) && !G.cv[Math.floor(y) * W + Math.floor(x)]; }
function nightSky(k, s) {
  var i, x, y, a = s.hw[2] * clamp(1 - P.oc * 1.3 - P.lc - P.ms - P.fg - P.sh * 0.1, 0, 1), c = CUR[10]; if (a < 0.03) return;
  for (i = 0; i < 26; i++) { x = 60 + Math.floor(hsh(i * 3.3) * 38); y = Math.floor(hsh(i * 7.9) * 17); if (open_(x, y)) px(x, y, c, a * (0.55 + 0.45 * hsh(i)) * (0.78 + 0.22 * Math.sin(k.t * 0.9 + i * 2))); }
  a *= clamp(1 - P.th * 1.5 - P.fk, 0, 1); if (a < 0.03) return;
  /* the moon that sends the pale beam */
  for (y = -4; y < 5; y++) for (x = -4; x < 5; x++) { i = x * x + y * y; if (i < 13 && open_(85 + x, 6 + y)) px(85 + x, 6 + y, i < 9 && x + y < 2 ? [250, 250, 240] : [214, 222, 244], a); else if (i < 24 && open_(85 + x, 6 + y)) px(85 + x, 6 + y, c, a * 0.16); }
}

/* ---- stone, sand, snow, water: one pass each ---- */
function waves(s) { /* the cycled light: a long wave and a short one, both slow */
  var i, u, sh1 = s.cy * 21; for (i = 0; i < 256; i++) { u = m1(i + sh1, 256) / 256; u = u < 0.34 ? Math.sin(u / 0.34 * PI) : -0.3 * Math.sin((u - 0.34) / 0.66 * PI); WV[i] = u; }
}
function stone(s) {
  var i, j, l, m, a = LV[0], b = LV[1], c = LV[2], A = G.A, B = G.B, U = G.U, K = G.K, M = G.M, ph = G.ph, p2 = G.p2, lv = G.lv, wv = 0.14 * (1 - 0.35 * P.oc - 0.3 * P.fg), w2 = 0.045, s2 = Math.round(s.cy * 17), bq = P.bq, fa = P.fa * 0.25, T, Q = G.m, x, ko = 1 + 0.35 * P.lu;
  for (x = 0; x < W; x++) { l = (x - s.bx) / 17; BX[x] = bq * 0.52 / (1 + l * l * 1.3); }
  for (i = 0, j = 0; i < NP; i++, j += 3) { m = Q[i]; if (!m) continue;
    if (m === 1) l = A[i] * a + B[i] * b + U[i] * c + K[i] * ko + wv * WV[ph[i]] + w2 * WV[(p2[i] + s2) & 255] + BX[i & 127] * M[i] + fa; else l = A[i] * a + B[i] * b + K[i] + 0.03 * WV[ph[i]] + BX[i & 127] * M[i] * 0.55 + fa;
    lv[i] = l; l = l * NT | 0; if (l < 0) l = 0; else if (l >= NT) l = NT - 1; l *= 3; T = m === 1 ? WR : SR; fb[j] = T[l]; fb[j + 1] = T[l + 1]; fb[j + 2] = T[l + 2]; }
}
function polish(k, s) { /* rain runs down the walls in bright threads */
  var i, j, x, y, S = G.S, lu = P.lu, c = CUR[10], a, v, w = Math.floor(s.fo * 14), wl = G.wl, lv = G.lv; if (lu < 0.03) return;
  for (y = 0; y < 52; y++) for (x = 0; x < W; x++) { i = y * W + x; if (G.m[i] !== 1 || wl[i] > 8) continue; v = S[2304 + (x * 11 + (y >> 4) * 53 & 255)]; if (v < 0.62 - 0.06 * lu) continue; a = ((y * 3 - w * 1 + ((x * 37) & 63)) & 31) < 9 ? 0.34 : 0.05; j = i * 3; a *= lu * (0.35 + lv[i]); fb[j] += (c[0] - fb[j]) * a; fb[j + 1] += (c[1] - fb[j + 1]) * a; fb[j + 2] += (c[2] - fb[j + 2]) * a; }
}
function put(j, c) { fb[j] = c[0]; fb[j + 1] = c[1]; fb[j + 2] = c[2]; }
function cover(s) { /* snow, hail and slush lie on what faces the sky */
  var i, j, sn = P.sn, ha = P.ha, sl = P.sl, lv = G.lv, c, l, S = [PAL.snS, PAL.snM, PAL.snL], I = [mix(PAL.snS, CUR[1], 0.35), mix(PAL.snM, CUR[1], 0.3), mix(PAL.snM, CUR[10], 0.5)];
  if (sn < 0.02 && ha < 0.02 && sl < 0.02) return;
  for (i = 0, j = 0; i < NP; i++, j += 3) { if (!G.m[i]) continue; l = lv[i]; c = l > 0.52 ? 2 : l > 0.36 ? 1 : 0; if (G.sn[i] < sn) put(j, S[c]); else if (G.ha[i] < ha * 0.62) put(j, S[c]); else if (G.sl[i] < sl * 0.6) put(j, I[c]); }
}
var RF = new Uint8Array(NP * 3);
function pool(k, s) { /* the mirror: the bend stands on its head in it */
  var x, y, i, j, z, v, p = P.pd, q, t = k.t, r = 0.4 + 1.5 * P.bl + 0.8 * P.rn + 0.4 * P.hl, c = PAL.w1, ed = PAL.w3, a, ice = Math.max(P.sl * 0.8, P.sn * 0.66), I = mix(PAL.snM, CUR[1], 0.4); if (p < 0.02) return;
  for (y = 46; y < 63; y++) for (x = 52; x < 114; x++) { i = y * W + x; v = G.pd[i]; if (v >= p) continue; j = i * 3;
    if (ice > 0.05 && v > p - 0.3 * ice) { put(j, v > p - 0.14 * ice ? PAL.snM : I); continue; }
    z = G.mi[i] * W + clamp(x + Math.round(Math.sin(y * 1.1 + t * 1.5) * r + (x - 83) * -0.12), 0, 127); q = z * 3; a = 0.2 + 0.1 * (v > p - 0.1 ? 1 : 0); fb[j] = fb[q] + (c[0] - fb[q]) * a; fb[j + 1] = fb[q + 1] + (c[1] - fb[q + 1]) * a; fb[j + 2] = fb[q + 2] + (c[2] - fb[q + 2]) * a;
    if (v > p - 0.075 && y < 54) bl3(j, ed, 0.4); else if (((y * 5 + Math.round(Math.sin(t * 0.5 + y) * 6) + x) & 31) < 5 && (y & 1)) bl3(j, ed, 0.3); }
}
function water(k, s) { /* stream, then flood: it comes round the bend and climbs the walls */
  var i = 36 * W, j, u, v, l, F = P.fl, sp = P.sp, N = G.N, S = G.S, U = G.u, V = G.v, f = G.fl, w = s.wp, T = [PAL.w0, mix(PAL.w0, PAL.w1, 0.6), mix(PAL.w1, PAL.w2, 0.25), PAL.w2, PAL.w3], fr, su = s.su === undefined ? -1 : s.su, y; if (F < 0.03) return;
  for (j = i * 3; i < NP; i++, j += 3) { v = f[i]; if (v >= F) continue; y = i >> 7; u = U[i];
    l = sm_(N, u * 0.95, V[i] * 0.5 + w * 0.6); l = l * 0.72 + sm_(N, u * 1.5 + 40, V[i] * 0.95 + w * 1.3) * 0.44 + (0.05 + 0.07 * F) * Math.sin(V[i] * 0.34 + w * 0.3 + l * 9 + u * 0.03) + (F - 0.5) * 0.1 - 0.02;
    if (v > F - 0.045) l += 0.14 * (l - 0.2); if (su > 0) { fr = y - su + (i % W - 72) * (i % W - 72) * 0.0022 - 5 * (N[((i & 127) * 3 & 255) + 2560] - 0.5); if (fr < 0 && fr > -3 - (su - 36) * 0.24) l += 0.22 * (1 + fr / (3 + (su - 36) * 0.24)) + 0.06; }
    put(j, T[l > 0.8 ? 4 : l > 0.7 ? 3 : l > 0.58 ? 2 : l > 0.47 ? 1 : 0]); }
}

/* ---- log and juniper ---- */
var LG = { x0: 56, y0: 25.5, x1: 95, y1: 21.5 };
function log_(k, s) {
  var x, y, v, c, b = [mix(CUR[5], '#3c2438', 0.35), mix(CUR[6], '#7c5868', 0.45), mix(CUR[8], '#c8a898', 0.45), mix(CUR[9], CUR[10], 0.35)], yy, h, sn = P.sn + P.sl * 0.6 + P.ha * 0.7, i, q, bq;
  for (x = LG.x0; x <= LG.x1; x++) { v = (x - LG.x0) / (LG.x1 - LG.x0); yy = LG.y0 + (LG.y1 - LG.y0) * v; h = 3.6 - v * 1.1; if (G.wl[Math.floor(yy) * W + x] > 4) continue; bq = BX[x] * 0.7; for (y = Math.round(yy); y < Math.round(yy + h); y++) { q = y - yy; c = q < 0.8 ? 2 : q < 2 ? 1 : 0; if (bq > 0.2 && c < 2) c++; if (q < 0.8 && (bq > 0.2 || LV[1] > 0.7)) c = 3; if (((x * 3 + y * 5) % 17) < 3 && c) c--; px(x, y, b[c], 1); } if (sn > 0.25) { px(x, Math.round(yy) - 1, PAL.snM, clamp(sn * 2 - 0.5, 0, 1)); if (sn > 0.6) px(x, Math.round(yy), PAL.snL, 1); } }
  /* broken boughs and dry grass hanging from the last flood */
  q = Math.sin(k.t * (1 + 2 * P.bl)) * (0.3 + P.bl); eline(66, 27, 64, 32, b[1], 1); eline(65, 27, 67 + q, 30, b[1], 1); eline(83, 25, 85, 28, b[0], 1); eline(87, 22, 90, 17, b[1], 1); eline(88, 20, 87, 17, b[1], 1);
  if (P.ic > 0.15) for (i = 0; i < 6; i++) { x = [60, 70, 74, 79, 82, 91][i]; h = [3, 4, 2, 5, 3, 3][i] * smooth01(P.ic, 0.1 + i * 0.05, 0.9); yy = LG.y0 + (LG.y1 - LG.y0) * (x - LG.x0) / 39 + 3; if (s.ev && s.ev.n === 'icicle' && i === 3 && s.ev.t > 0.6) continue; for (y = 0; y < h; y++) px(x, yy + y, y > h - 2 ? PAL.wh : PAL.snM, 0.95); }
}
var JU = spr([
  '......gGGg.......',
  '...gGGGGGGGg.....',
  '.gGGGGgggGGGGGg..',
  'gGGggg.bb.ggGGGGg',
  '..gg...bb...gggg.',
  '........bbb.bb...',
  '.gGGg....bbbb....',
  'gGGGGgg..bbb.....',
  '..ggg.bbbbb......',
  '.......bbbb......',
  '........bbbb.....',
  '.......bbbbb.....',
  '......bbb.bbbb...']);
function juniper(k, s) {
  var x, y, c, w, i, bo = P.bl, sn = P.sn + 0.5 * P.sl, X, g0 = mix(CUR[5], '#14705c', 0.7), g1 = mix(mix(CUR[7], '#58b878', 0.74), CUR[10], 0.1), b = [mix(CUR[5], '#2c1430', 0.55), mix(CUR[7], '#a07880', 0.5)];
  /* the hump of rock it grips */
  for (y = 0; y < 4; y++) for (x = -8; x < 9; x++) if (x > [-3, -5, -7, -7][y] && x < [3, 4, 6, 8][y]) { i = 71 + x; px(i, 39 + y, y < 1 || y === 1 && x < -3 ? (sn > 0.35 ? PAL.snL : CUR[8]) : (y + (x >> 2)) & 1 ? mix(CUR[6], CUR[7], x < 0 ? 0.75 : 0.45) : mix(CUR[6], CUR[7], x < 0 ? 0.4 : 0.1), 1); }
  for (y = 0; y < JU.h; y++) { w = Math.pow((JU.h - y) / JU.h, 1.5) * (bo * (1.6 + 1.1 * Math.sin(k.t * 3.1)) + 0.35 * Math.sin(k.t * 0.9)); for (x = 0; x < JU.w; x++) { c = JU.a[y * JU.w + x]; if (!c) continue; X = 64 + x + Math.round(w); if (c === 98) c = b[JU.a[y * JU.w + x - 1] === 98 ? 1 : 0]; else c = c === 71 ? g1 : g0; if (sn > 0.3 && y < 9 && (!y || !JU.a[(y - 1) * JU.w + x]) && JU.a[y * JU.w + x] !== 98) c = PAL.snL; px(X, 27 + y, c, 1); } }
}

/* ---- sand, water, snow over the ledges ---- */
function falls(k, s, far) {
  var n, f, x, y, v, w, S = G.S, sd = P.sf * (1 - P.wf) * (1 - P.sn) * (1 - P.ha) , c0, c1, a, i, t = s.fo, wa = P.wf, bm, sl = s.ev && s.ev.n === 'slip' ? s.ev : null, q, X, dr;
  for (n = 0; n < 4; n++) { if ((n === 2) !== far) continue; f = FALL[n];
    if (sd > 0.02 && n < 3) { w = (n === 2 ? 0.4 : 0.7 + 1.1 * sd) * Math.min(1, sd * 5); c0 = [SR[45], SR[46], SR[47]]; c1 = PAL.wh; var c2 = [SR[30], SR[31], SR[32]];
      for (y = f.y; y < f.b; y++) { v = (y - f.y) / (f.b - f.y); dr = P.bl * v * v * (3 + 2 * Math.sin(t * 1.1 + n)) + Math.min(1, v * 6) * (n === 1 ? -0.6 : 0.6); for (x = Math.round(f.x - w); x <= Math.round(f.x + w); x++) { i = S[((x * 19 + n * 40) & 255) + ((Math.floor(y * 1.3 - t * 34) & 63) << 8)]; if (x !== Math.round(f.x) && i < 0.6 - sd * 0.12) continue; X = Math.round(x + dr); bm = BX[clamp(X, 0, 127)]; a = bm > 0.1 && ((x * 11 + Math.floor(y - t * 26) * 7) & 31) < 3 ? 1 : 0; px(X, y, a ? c1 : i > 0.53 ? c0 : c2, a ? 0.95 : 0.85); } } }
    if (wa > 0.03) { w = f.w * clamp(wa * 1.5 - (n === 3 ? 0.5 : 0.1), 0, 1.5); if (w <= 0.05) continue; c0 = PAL.w2; c1 = PAL.w3;
      for (y = f.y; y < f.b; y++) { v = (y - f.y) / (f.b - f.y); if (v > wa * 9) break; X = f.x + P.bl * v * v * 3 + (n === 1 ? -1 : n === 3 ? 0 : 1) * Math.min(1.5, v * 7); q = w * (0.75 + 0.5 * v); for (x = Math.round(X - q); x <= Math.round(X + q); x++) { i = S[((x * 17 + n * 40) & 255) + ((Math.floor(y * 0.9 - t * 26) & 63) << 8)]; if (i < 0.38 + 0.2 * Math.abs(x - X) / (q + 0.5)) continue; px(x, y, i > 0.56 ? c1 : c0, 0.92); } }
      /* where it strikes: torn spray */
      if (wa > 0.3) for (i = 0; i < 7; i++) { v = m1(t * 1.4 + hsh(i * 3 + n), 1); x = f.x + (hsh(i * 7 + n * 5) - 0.5) * 12 * w * v; y = f.b - Math.sin(v * PI) * (1.5 + 3 * hsh(i + n * 9)) * w * 0.7; px(x, y, c1, 0.85); if (i & 1) px(x + 1, y, c1, 0.6); } } }
  if (!far && P.wf < 0.2 && P.fl < 0.3) heap(s);
}
function heap(s) { var x, y, h = (1.2 + 3.4 * s.hp) * (1 - P.wf * 4.8), v, a = P.sn > 0.4 ? [PAL.snS, PAL.snL] : [[SR[27], SR[28], SR[29]], [SR[45], SR[46], SR[47]]]; for (x = 37; x < 57; x++) { v = h - Math.abs(x - 46.5) * (x < 46 ? 0.55 : 0.46); if (v <= 0) continue; for (y = Math.ceil(49.5 - v); y < 50; y++) px(x, y, x < 47 ? a[1] : a[0], 1); } }
function drips(k, s) { /* cold and wet: icicles on the ledges, drops from them */
  var i, x, y, h, a = P.ic, y0; if (a < 0.1) return; for (i = 0; i < 11; i++) { x = i < 6 ? 19 + i * 5 + (i & 1) : 101 + (i - 6) * 5; y0 = i < 6 ? 31 : 25; h = (2 + 3.4 * hsh(i * 3.7)) * smooth01(a, 0.1 + 0.4 * hsh(i), 1); while (y0 < 40 && G.wl[y0 * W + x] === 8) y0++; for (y = 0; y < h; y++) { px(x, y0 + y, y > h - 2 ? PAL.wh : PAL.snM, 0.95); if (y < h - 2) px(x + 1, y0 + y, PAL.snS, 0.9); } y = m1(k.t * 0.5 + hsh(i * 9), 1); if (y > 0.5) { y = y0 + h + (y - 0.5) * (y - 0.5) * 4 * 20; if (y < 50) px(x, y, PAL.w3, 0.9); } }
}

/* ---- the beam ---- */
function beam(k, s) {
  var y, x, u, xt, w, a = P.bq, c = CUR[10], v, e, B = 49 + 3 * Math.sin(s.bp * 0.7), i, q; if (a < 0.02) return;
  /* a pool of light on the sand (or on the water, which throws it up the right wall) */
  for (y = Math.floor(B - 4); y < B + 5; y++) for (x = Math.floor(s.bx - 13); x < s.bx + 14; x++) { u = (x - s.bx) / 12; v = (y - B) / 3.7; e = u * u + v * v; if (e < 1 && G.m[y * W + x] === 2) bl3((y * W + x) * 3, c, a * (e < 0.4 ? 0.85 : e < 0.72 ? 0.58 : 0.3)); }
  for (y = 0; y < B; y++) { u = y / B; xt = 83 + (s.bx - 83) * u; w = 2.4 + 6 * u; for (x = Math.ceil(xt - w); x <= xt + w; x++) { v = Math.abs(x - xt) / w; if (x < 0 || x > 127) continue; e = G.m[y * W + x] ? 1 : 0.45; bl3((y * W + x) * 3, c, a * (v < 0.45 ? 0.62 : v < 0.8 ? 0.44 : 0.2) * (0.7 + 0.3 * u) * e); } }
  e = G.pd[Math.floor(B) * W + Math.round(s.bx)]; q = a * (1 - smooth01(e, 0.35, 0.8)) * smooth01(P.pd, 0.2, 0.5); if (q > 0.04) for (y = 24; y < 47; y++) for (x = 92; x < 124; x++) { i = y * W + x; if (G.m[i] !== 1 || G.wl[i] === 8) continue; v = Math.abs(Math.sin(x * 0.3 + Math.sin(y * 0.36 + k.t * 0.8) * 1.7 + k.t * 0.4) + Math.sin(y * 0.44 - x * 0.12 - k.t * 0.6)); if (v < 0.3) bl3(i * 3, c, q * 0.42 * (1 - (x - 92) / 40)); }
  for (i = 0; i < 20; i++) { u = m1(hsh(i * 5.1) + k.t * (0.012 + 0.014 * hsh(i)) * (1 + 3 * P.bl), 1); y = u * (B - 1); xt = 83 + (s.bx - 83) * u; w = 1.6 + 4.6 * u; x = xt + w * Math.sin(i * 2.4 + k.t * 0.35 * (i & 1 ? 1 : -1)); v = 0.5 + 0.5 * Math.sin(k.t * 1.6 + i * 1.9); if (v > 0.3) px(x, y, '#ffffff', a * v * 0.95); if (i < 5 && v > 0.6) px(x + 1, y, c, a * 0.7); }
}
/* last light of the evening on the way out of the bend */
function evening(k, s) { var a = s.hw[1] * clamp(1 - P.oc - P.lc - P.fg * 0.6 - P.ms * 0.5 - P.hc * 0.2, 0, 1), x, y, u, c = CUR[9]; if (a < 0.03) return; for (y = 38; y < 60; y++) { u = (y - 38) / 22; for (x = Math.round(77 - u * 13 - 3 - u * 3); x < 77 - u * 13 + 4 + u * 5; x++) if (G.m[y * W + x] === 2) bl3((y * W + x) * 3, c, a * 0.62 * (1 - u) * (x < 77 - u * 13 - 1 || x > 77 - u * 13 + 2 + u * 3 ? 0.55 : 1)); } }

/* ---- in the air ---- */
/* what falls comes in at the slit and spreads over the floor in front */
function drop0(q, first) { var u = Math.random(); q.g = u < 0.6 ? 44 + Math.random() * 19 : 38 + Math.random() * 8; q.x = q.g > 46 ? 30 + Math.random() * 78 : 58 + Math.random() * 40; q.y = first ? Math.random() * q.g : -2 - Math.random() * 12; q.on = false; q.b = 0; q.v = 0.001; q.k = 1e-9; }
function rain_(k, s) {
  var i, q, n, a = clamp((P.rn - 0.08) * 1.1, 0, 1), R = s.rn || (s.rn = []), c = PAL.w3, dt = k.dt, L = 4 + 4 * P.lc + 1.5 * P.ms, sl = 0.75 * P.bl, g = s.rg; if (a <= 0.01 && !s.rnl) return; if (!R.length) for (i = 0; i < 80; i++) { q = { x: 0.1, y: 0.1, g: 0.1, v: 0.1, k: 0.1, b: 0, on: false }; drop0(q, true); q.on = s.first && hsh(i * 2.7) < a; R.push(q); }
  s.rnl = 0; for (i = 0; i < 80; i++) { q = R[i]; q.y += dt * (62 + (i % 5) * 5 + 26 * P.lc); q.x += dt * 62 * sl; if (q.y > q.g) { if (q.on && q.x > 0 && q.x < 128) { n = Math.floor(q.g) * W + Math.floor(q.x); if (G.pd[n] < P.pd || G.fl[n] < P.fl) g.push([Math.floor(q.x), Math.floor(q.g), 0.001]); else { px(q.x - 1, q.g - 1, c, 0.7); px(q.x + 1, q.g - 1, c, 0.7); } } drop0(q); q.on = Math.random() < a; } if (!q.on) continue; s.rnl++; for (n = 0; n < L; n++) px(q.x - n * sl, q.y - n, c, n < 2 ? 0.8 : 0.5); }
}
function flakes(k, s) {
  var i, q, fk = clamp((P.fk - 0.08) * 1.1, 0, 1), st = clamp((P.st - 0.08) * 1.1, 0, 1), F = s.fk, dt = k.dt, c = PAL.wh, n, x; if (fk <= 0.01 && st <= 0.01 && !s.fl) return; if (!F) { F = s.fk = []; for (i = 0; i < 90; i++) { q = { x: 0.1, y: 0.1, g: 0.1, v: 0.1, k: 0.1, b: 0, on: false }; drop0(q, true); n = hsh(i * 2.3); q.on = s.first && n < Math.max(fk, st); q.b = st > fk ? 1 : 0; F.push(q); } }
  s.fl = 0; for (i = 0; i < 90; i++) { q = F[i]; q.y += dt * (q.b ? 36 + (i % 4) * 3 : 6.5 + (i % 5)); q.x += dt * (q.b ? 9 : 1.5 * Math.sin(k.t * 0.7 + i) + 1); if (q.y > q.g) { if (q.on && q.b) { n = Math.floor(q.g) * W + clamp(Math.floor(q.x), 0, 127); if (G.pd[n] < P.pd) s.rg.push([Math.floor(q.x), Math.floor(q.g), 0.3]); } drop0(q); n = Math.random(); q.b = n < fk ? 0 : 1; q.on = n < fk || Math.random() < st; } if (!q.on) continue; s.fl++; x = Math.floor(q.x); if (q.b) { px(x, q.y, c, 0.9); px(x, q.y - 1, c, 0.7); if (i & 1) px(x - 1, q.y - 2, c, 0.4); } else { px(x, q.y, c, 1); if (i % 3 === 0) { px(x + 1, q.y, c, 1); px(x, q.y + 1, c, 0.8); px(x + 1, q.y + 1, c, 0.8); } } }
}
function hail_(k, s) {
  var i, q, a = clamp((P.hl - 0.08) * 1.1, 0, 1), Q = s.hb, dt = k.dt, w = PAL.wh, d = mix(w, CUR[1], 0.4), n; if (a <= 0.01 && !s.hbl) return; if (!Q) { Q = s.hb = []; for (i = 0; i < 46; i++) { q = { x: 0.1, y: 0.1, g: 0.1, v: 0.1, k: 0.1, b: 0, on: false }; drop0(q, true); q.v = 60.001; q.on = s.first && hsh(i * 3.1) < a; Q.push(q); } }
  s.hbl = 0; for (i = 0; i < 46; i++) { q = Q[i]; if (q.b) q.v += 130 * dt; else q.v = 60 + i % 7; q.y += q.v * dt; q.x += q.k * dt; if (q.y > q.g && q.v > 0) { n = Math.floor(clamp(q.g, 0, 63)) * W + clamp(Math.floor(q.x), 0, 127); if (q.on && q.b < 3 && G.pd[n] >= P.pd) { q.y = q.g; q.v = [-46, -28, -15][q.b]; q.b++; q.k = (Math.random() - 0.5) * 24; } else { if (q.on && q.b < 3) s.rg.push([Math.floor(q.x), Math.floor(q.g), 0.001]); drop0(q); q.on = Math.random() < a; } } if (!q.on) continue; s.hbl++; px(q.x, q.y, '#ffffff', 1); px(q.x + 1, q.y, w, 1); px(q.x, q.y + 1, w, 1); px(q.x + 1, q.y + 1, d, 1); }
}
function rings(k, g) { var i, q, a, X, j, c = PAL.w3; if (g.length > 40) g.splice(0, g.length - 40); for (i = g.length - 1; i >= 0; i--) { q = g[i]; q[2] += k.dt * 1.7; if (q[2] >= 1) { g.splice(i, 1); continue; } a = 1 + Math.floor(q[2] * 3); for (j = -1; j < 2; j += 2) { X = q[0] + j * a; px(X, q[1], c, 0.8 * (1 - q[2])); if (a > 1) px(X - j, q[1] + j, c, 0.5 * (1 - q[2])); } } }
function sheets(k, s) { /* sand running low along the floor, gust after gust */
  var a = P.bl * (1 - P.lu), x, y, g, v, c = PAL.wh, N = G.S, i, q; if (a < 0.04) return;
  for (y = 40; y < 64; y++) { q = (y - 34) / 26; for (x = 0; x < W; x++) { i = y * W + x; if (G.m[i] !== 2) continue; g = m1(s.gt * 1.1 - x / 190 + y * 0.004, 1); g = smooth01(g, 0, 0.2) * (1 - smooth01(g, 0.4, 0.8)); if (g < 0.08) continue; v = N[((Math.floor(x * 0.42 / q - s.fo * 26) & 255)) + ((y & 63) << 8)]; if (v > 0.58 - 0.1 * g) bl3(i * 3, c, a * g * (v > 0.64 ? 0.8 : 0.5)); } }
  /* and streaming off the ledges and the log */
  for (i = 0; i < 26; i++) { v = m1(s.fo * (0.7 + 0.4 * hsh(i)) + hsh(i * 3), 1); q = i % 3; x = [46, 60, 88][q] + v * 24; y = [26, 23, 20][q] - 3 * Math.sin(v * 3) - 2 * hsh(i * 5) + v * v * 5; px(x, y, c, a * (1 - v) * 0.8); px(x - 1, y, c, a * (1 - v) * 0.5); }
}
function haze(k, s) { /* fog fills the slot from above; low down the glow stays */
  var i = 0, j = 0, x, y, a, f = P.fg, h = P.hz, z = G.z, N = G.N, c = CUR[11], g = CUR[2], d, n = 1e-9, r = 1e-9, t = s.fo, q, u; if (f < 0.02 && h < 0.02) return;
  for (y = 0; y < H; y++) { u = f * (0.86 - 0.7 * smooth01(y, 8, 50)); q = y * 0.8 - t * 1.7; for (x = 0; x < W; x++, i++, j += 3) { if (!(x & 1)) n = f * (sm_(N, x * 0.8 + t * 1.4, q) - 0.5) * 1.25; d = z[i]; a = u * (0.5 + 0.7 * d) + n * (0.75 - 0.25 * d) + (f * 0.36 + h * 0.8) * d; if (a > 0.05) { if (a > 0.9) a = 0.9; a = (a * 14 | 0) / 14; r = d * f * 0.6; fb[j] += (c[0] + (g[0] - c[0]) * r - fb[j]) * a; fb[j + 1] += (c[1] + (g[1] - c[1]) * r - fb[j + 1]) * a; fb[j + 2] += (c[2] + (g[2] - c[2]) * r - fb[j + 2]) * a; } } }
}
function bolt(s) { if (P.ms < 0.5 || P.fa < 0.12 || s.fu > 0.5 || s.fn % 2) return; var x = s.fx, y, n = s.fn, a = clamp(1.2 - s.fu * 2.2, 0, 1); for (y = 3; y < 20; y++) { if (inSky(x, y)) { px(x, y, '#fff4ff', a); px(x + 1, y, '#e0d0ff', a * 0.7); } if (y % 3 === 0) x += hsh(n * 9 + y) > 0.42 ? 2 : -2; } }

/* ---- the larger events, one after another ---- */
var EV = {
  clear: ['slip', 'bird', 'lizard', 'bird'], partly: ['bird', 'slip', 'lizard', 'slip'], windy: ['tumble', 'slip', 'tumble2', 'bird'], cloudy: ['lizard', 'slip', 'bird', 'slip'],
  fog: ['pour', 'drop', 'pour', 'drop'], rain: ['branch', 'surge', 'branch', 'drop'], downpour: ['surge', 'branch', 'surge', 'trunk'], hail: ['slip', 'slip', 'drop', 'slip'],
  sleet: ['icicle', 'slip', 'icicle', 'slip'], snow: ['slip', 'bird', 'slip', 'drop'], lightning: ['slip', 'tumble', 'bird', 'slip'], storm: ['surge', 'trunk', 'surge', 'branch']
};
var DUR = { slip: 5, bird: 4.4, lizard: 7, tumble: 6.5, tumble2: 6.5, pour: 11, drop: 3, branch: 8, trunk: 6.5, surge: 5, icicle: 2.6 };
function events(k, s) {
  var e = s.ev, n; s.et += k.dt; if (e) { e.t += k.dt; if (e.t > DUR[e.n]) s.ev = e = null; }
  if (!e && s.et > 11) { s.et = 1e-9; n = EV[s.sc][s.ne % 4]; s.ne++; if (n === 'lizard' && s.hr) n = 'slip'; if (s.ka > 9 || s.first) s.ev = { n: n, t: 1e-9, k: s.ne, w: P.sn > 0.4 || P.ha > 0.3 || P.sl > 0.4, n8: P.nt > 0.5 }; }
  s.su = s.ev && s.ev.n === 'surge' ? 36 + 30 * Math.pow(s.ev.t / 5, 1.6) : -1;
}
function slip(k, e) { /* a load slides off the left ledge: sand, hail, slush or snow */
  var i, u, x, y, t = e.t, w = e.w, c0 = w ? PAL.snM : [SR[39], SR[40], SR[41]], c1 = w ? PAL.wh : [SR[54], SR[55], SR[56]], v, r = e.k % 2 && !w ? 1 : 0, f = FALL[r], d = r ? -1 : 1;
  var hd = f.y + 46 * t * t, tl = t > 2.6 ? f.y + 46 * (t - 2.6) * (t - 2.6) : f.y, wd, X;
  for (y = f.y; y < Math.min(hd, f.b + 1); y++) { if (y < tl) continue; v = (y - f.y) / 22; wd = (1.2 + 2.2 * Math.min(1, v)) * (0.75 + 0.5 * smooth01(t, 0, 0.8)); X = f.x + d * Math.min(2.4, 0.5 + v * 2) + P.bl * v * v * 3; for (x = Math.round(X - wd); x <= Math.round(X + wd); x++) { i = G.S[((x * 29) & 255) + ((Math.floor(y * 2.3 - t * 70) & 63) << 8)] - 0.12 * Math.abs(x - X) / wd; if (i > 0.36) px(x, y, i > 0.5 ? c1 : c0, 1); } }
  /* dust rolls out at the foot, torn at its edge */
  u = clamp((t - 0.8) / 4, 0, 1); if (u > 0 && u < 1) for (y = 0; y < 9; y++) for (x = -15; x < 16; x++) { v = Math.abs(x) / (4 + 13 * u) + (9 - y) / (3 + 7 * u) + (sm_(G.N, x * 3 + t * 5, y * 4 + t * 3) - 0.5) * 1.1; if (v < 0.9) px(f.x + x, f.b - 7.5 + y, c1, 0.8 * (1 - u) * (v < 0.55 ? 1 : 0.55)); }
}
var RAV = [spr(['.....b.......', '.....bb......', '......bbb....', '......bbbb...', 'kbbbbbbbbbbbb', '..bbbbbb...bb']), spr(['.............', '.............', '..........bb.', '......bbbb...', 'kbbbbbbbbbbbb', '..bbbbbb...bb']), spr(['.............', '.............', '.............', '.............', 'kbbbbbbbbbbbb', '..bbbbbb...bb', '.....bbbb....', '......bbb....', '.......bb....'])];
var OWL = [spr(['.....dd......', '.....lldd....', '.....llld....', '.ll..llldd...', 'lklllllllll..', '.lllllll.dd..']), spr(['.............', '.............', '.........dd..', '.ll..llldd...', 'lklllllllll..', '.lllllll.dd..']), spr(['.............', '.............', '.............', '.ll..........', 'lklllllllll..', '.lllllll.dd..', '....llld.....', '.....lldd....', '......dd.....'])];
function bird(k, s, e) { var n = e.n8, u = e.t / DUR.bird, x = 104 - u * 56, y = 4.5 + 2 * Math.sin(u * 3) - u * 2, ph = m1(e.t * (n ? 1.6 : 2.1), 1), S = (n ? OWL : RAV)[ph < 0.25 ? 0 : ph < 0.5 ? 1 : ph < 0.75 ? 2 : 1], X, Y, c, D = [mix(CUR[5], '#141024', 0.85), mix(CUR[10], '#c8b8c0', 0.5), mix(CUR[1], '#807090', 0.6)]; for (Y = 0; Y < S.h; Y++) for (X = 0; X < S.w; X++) { c = S.a[Y * S.w + X]; if (!c || !inSky(x + X, y + Y)) continue; px(x + X, y + Y, c === 108 ? D[1] : c === 100 ? D[2] : D[0], 1); } }
var LZ = [spr(['..........ggg.', '....gggggggkgg', 'ggggglllllggg.', '.....g....g...']), spr(['..........ggg.', '....gggggggkgg', '.ggggllllgggg.', 'gg.....g.g....'])];
function lizard(k, s, e) { /* out of the crack, a dash, a stop, two bows, away over the edge of the frame */
  var t = e.t, x = t < 1.1 ? 128 - t / 1.1 * 19 : t < 5.6 ? 109 : 109 + (t - 5.9) / 1.1 * 20, run = t < 1.1 || t > 5.9, S, X, Y, c, l = t > 5.7, by = t > 2 && t < 3.6 ? Math.sin((t - 2) * 8) > 0 ? 1 : 0 : 0, D = [mix(CUR[5], '#187868', 0.7), mix(CUR[9], '#9ce0a8', 0.6), [30, 20, 40]]; if (t > 5.6 && t < 5.9) x = 109; S = LZ[run && m1(t * 9, 1) > 0.5 ? 1 : 0];
  for (Y = 0; Y < S.h; Y++) for (X = 0; X < S.w; X++) { c = S.a[Y * S.w + X]; if (!c) continue; px(x + (l ? X : S.w - 1 - X), 48 + Y - (Y < 3 && X > 6 ? by : 0), c === 108 ? D[1] : c === 107 ? D[2] : D[0], 1); }
}
function tumble(k, s, e) { /* a dry tangle bounds down the canyon and away round the bend, or out of it towards us */
  var u = e.t / DUR.tumble, d = e.n === 'tumble' ? u : 1 - u, g = 1 - d, z = 0.22 + 0.78 * g * g, x = e.n === 'tumble' ? 79 - g * 14 - g * g * 74 : 79 + g * 6 + g * g * 52, y = 38 + 21 * g * g, r = 6.4 * z, b = Math.abs(Math.sin(e.t * 2.9)) * 7 * z, a = e.t * 5 * (e.n === 'tumble' ? 1 : -1), X, Y, v, q, c0 = mix(CUR[6], '#a06848', 0.6), c1 = mix(CUR[8], '#dca868', 0.55), c2 = mix(CUR[5], '#5c3040', 0.7);
  if (g < 0.05) return; for (X = -r; X <= r; X++) px(x + X, y + r * 0.8, c2, 0.35 * (1 - Math.abs(X) / r)); y -= b;
  for (Y = -Math.ceil(r + 1); Y <= r + 1; Y++) for (X = -Math.ceil(r + 1); X <= r + 1; X++) { q = Math.sqrt(X * X + Y * Y) / r; v = Math.atan2(Y, X) + a; if (q > 0.86 + 0.24 * Math.sin(v * 3) + 0.12 * Math.sin(v * 7 + 1)) continue; v = Math.sin(v * 2 + q * 6) + Math.sin(v * 5 - q * 4) * 0.6; px(x + X, y + Y, v > 0.6 && q < 0.9 ? c1 : v > -0.55 ? c0 : c2, 1); }
}
function drift(k, s, e) { /* flood wood comes round the bend, low in the water */
  var T = DUR[e.n], big = e.n === 'trunk', u = Math.pow(e.t / T, 1.5), y = 38 + 32 * u, x = pl(RIV, Math.min(64, y)) + (big ? 5 : -2) * u + 2 * Math.sin(e.t * 1.3) * u, L = (big ? 16 : 8) * (0.18 + 0.95 * u), a = 0.25 * Math.sin(e.t * 0.9 + 1), i, h = (big ? 4.6 : 2.6) * (0.3 + 0.8 * u), Y, c0 = mix(CUR[5], '#2c1428', 0.75), c1 = mix(CUR[8], '#e8a078', 0.6);
  for (i = -L; i <= L; i++) for (Y = 0; Y < h; Y++) px(x + i, y + i * a + Y, Y < h * 0.4 ? c1 : c0, 1); for (i = -L - 1; i <= L + 1; i++) if (hsh(Math.floor(i + e.t * 5)) > 0.3) px(x + i, y + i * a + h, PAL.w3, 0.85);
  if (u > 0.2) { eline(x + L * 0.4, y + L * 0.4 * a, x + L * 0.62, y + L * 0.4 * a - h - 1, c0, 1); if (big) eline(x - L * 0.5, y - L * 0.5 * a, x - L * 0.72, y - L * 0.5 * a - h - 2, c1, 1); }
}
function pour(k, s, e) { /* fog spills over the ledge like slow water */
  var u = e.t / DUR.pour, x, y, v, c = PAL.wh, q, f = smooth01(u, 0, 0.35) * 26; for (y = 0; y < f; y++) for (x = -9; x < 11; x++) { v = Math.abs(x - y * 0.12) / (4 + y * 0.22) + (sm_(G.N, x * 2.4, y * 1.5 - e.t * 6) - 0.5) * 1.7 + (y > f - 6 ? (y - f + 6) * 0.1 : 0); if (v < 0.75) px(43 + x, 25 + y, c, 0.5 * P.fg * (1 - smooth01(u, 0.6, 1)) * (v < 0.35 ? 1 : 0.55)); }
}
function dropFall_(s, e) { /* one heavy drop from the log into the mirror */
  var y = 26 + 60 * e.t * e.t, i, r, a, x; if (y < 52) { px(79, y, PAL.w3, 1); px(79, y - 1, PAL.w3, 0.8); if (e.n === 'icicle') { px(79, y - 2, PAL.wh, 1); px(79, y - 3, PAL.wh, 1); px(80, y - 2, PAL.snM, 1); } } else { r = (e.t - 0.66) * 7; for (i = 0; i < 40; i++) { a = i / 40 * TAU; x = Math.round(79 + Math.cos(a) * r); y = Math.round(52.5 + Math.sin(a) * r * 0.3); if (x > 0 && x < W && y < H && G.pd[y * W + x] < P.pd) px(x, y, PAL.w3, 0.7 * clamp(1 - (e.t - 0.66) / 2, 0, 1)); } }
}
function happen(k, s, late) {
  var e = s.ev, n; if (!e) return; n = e.n;
  if (!late) { if (n === 'bird') bird(k, s, e); return; }
  if (n === 'slip') slip(k, e); else if (n === 'lizard') { lizard(k, s, e); } else if (n === 'tumble' || n === 'tumble2') tumble(k, s, e); else if ((n === 'branch' || n === 'trunk') ) drift(k, s, e); else if (n === 'pour') pour(k, s, e); else if (n === 'drop' || n === 'icicle') dropFall_(s, e);
}
W3.add({ id: 'slotcanyon', name: 'Slot Canyon', how: 'Bands of apricot, coral, magenta and violet light run along sandstone walls that swirl like frozen waves; a sunbeam walks over the sand and a mirror pool to a glowing bend with a twisted juniper. Sand trickles from the ledges, rain polishes the stone, a flash flood climbs it and carries wood past the old log wedged high above', ev: [], draw: function (c, o) {
  var k = wk(c, o), s = c.st.slt || (c.st.slt = {}), sc; if (!G) build(); sc = state(k, s, o); events(k, s); waves(s);
  sky(k, s); nightSky(k, s); bolt(s); happen(k, s, 0); stone(s); polish(k, s); cover(s); evening(k, s);
  falls(k, s, true); juniper(k, s); log_(k, s); beam(k, s); pool(k, s); water(k, s); falls(k, s, false); drips(k, s); sheets(k, s); haze(k, s); happen(k, s, 1);
  rain_(k, s); flakes(k, s); hail_(k, s); rings(k, s.rg); s.first = false;
} });
