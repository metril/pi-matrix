/* Ice Cave, twelve weathers, nobody in it. We stand deep inside a glacier cave: a scalloped ceiling runs away to a wide mouth over a lagoon of drifting ice,
   the glacier front and the mountains. A melt stream runs from our feet to the mouth and mirrors the ice; a hole in the roof on the left lets the weather in;
   on the right a pillar of clear ice bends the view. The ice is true colour cycling: every point keeps one number (phase and tone), only the palette moves.
   s.wt weather weights, s.hw hour weights, s.g slow ground (level, snow, hail, slush, icicles), s.et the clock of the larger events. */
var WX = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
/* materials, five shades dark to light; m silty, c cold, g storm, l wet */
var MT = [null,
  { d: ['#a4c0ec', '#c0d6f6', '#dae8fb', '#f0f7ff', '#ffffff'] },                                              /* 1 snow of the mountains */
  { d: ['#6c84b8', '#7c94c4', '#90a6d0', '#a4b8dc', '#bccce8'] },                                              /* 2 rock of the mountains */
  { d: ['#6cb4e4', '#8ccaf0', '#b0def8', '#d4effc', '#f6fdff'] },                                              /* 3 the glacier */
  { d: ['#58627e', '#66728e', '#7684a0', '#8c9ab4', '#b0bed2'], l: ['#40506c', '#4c607e', '#5c7494', '#7894b4', '#a4c4dc'] },   /* 4 black sand */
  { d: ['#4c98d0', '#64b0e0', '#84c8ec', '#a8def4', '#d0f2fc'] },                                              /* 5 cut edge of the floor */
  { d: ['#b8cef0', '#ccdef8', '#e0ecfc', '#f2f8ff', '#ffffff'] },                                              /* 6 new snow */
  { d: ['#8ca4b8', '#a0b6c6', '#b4c8d4', '#ccdce4', '#e8f0f4'] },                                              /* 7 slush */
  { d: ['#d4e4f4', '#e4f0fa', '#f0f8ff', '#ffffff', '#ffffff'] },                                              /* 8 hail */
  { d: ['#8098b0', '#94acc0', '#a8c0d0', '#c0d4e0', '#dce8f0'] },                                              /* 9 spare */
  { d: ['#1c88b4', '#2ca0c4', '#48b8d0', '#74d0dc', '#b4ecec'], m: ['#5c94a8', '#70a6b6', '#88b8c4', '#a4cad2', '#cce4e8'], c: ['#246ca8', '#3484bc', '#509ccc', '#7cb8dc', '#b8dcf0'], g: ['#2c6478', '#407c8c', '#5894a0', '#7cb0b4', '#b0d4d0'] },  /* 10 the lagoon */
  { d: ['#48c0d4', '#68d0dc', '#8ce0e4', '#b4eef0', '#dcfafa'], m: ['#84b0ba', '#98c0c8', '#b0d0d4', '#c8e0e2', '#e4f0f2'], c: ['#5ca4d0', '#78b8dc', '#98cce8', '#b8def2', '#dcf2fb'], g: ['#5c98a4', '#74acb4', '#90c0c4', '#b0d4d4', '#d4eae8'] },  /* 11 shallows and stream */
  { d: ['#b8e8f0', '#d0f2f8', '#e8fafc', '#ffffff', '#ffffff'] }];                                             /* 12 foam */
MT.forEach(function (m) { if (m) for (var q in m) m[q] = m[q].map(function (h) { return C(h).map(function (v) { return v + 1e-7; }); }); });
var NM = MT.length, WAT = 50;
/* lv level, fo foam, si silt, co cold water, gr storm water, bl wind, su low sun, mo moon, au northern lights, wl wet floor, oc overcast, ms storm mass, lc torn low cloud, fg fog, hz haze,
   sh moving shade, th thundercloud, rn rain, hl hail, st sleet, fk flakes, sn snow, ha lying hail, sl slush, ic icicles, ld dim, dr drip rate */
var NUM = {
  clear: { lv: 0.46, fo: 0.2, su: 1, au: 1, ic: 0.45, dr: 0.4 },
  partly: { lv: 0.46, fo: 0.25, su: 0.85, mo: 1, sh: 1, bl: 0.12, ic: 0.4, dr: 0.5 },
  windy: { lv: 0.5, fo: 0.8, su: 1, au: 0.75, bl: 1, ic: 0.35, dr: 0.2 },
  cloudy: { lv: 0.44, fo: 0.2, oc: 0.9, co: 0.35, ic: 0.5, dr: 0.3 },
  fog: { lv: 0.44, fo: 0.15, fg: 1, ic: 0.45, dr: 0.5, wt: 0.3 },
  rain: { lv: 0.62, fo: 0.4, oc: 1, hz: 0.2, rn: 0.5, wt: 0.7, si: 0.2, gr: 0.25, ic: 0.25, dr: 0.9 },
  downpour: { lv: 0.98, fo: 0.7, oc: 0.4, lc: 1, hz: 0.42, rn: 1, wt: 1, si: 1, ic: 0.08, dr: 1.2 },
  hail: { lv: 0.48, fo: 0.35, oc: 0.4, su: 0.3, mo: 0.8, hl: 1, ha: 1, bl: 0.15, co: 0.4, ic: 0.6, dr: 0.2 },
  sleet: { lv: 0.54, fo: 0.3, oc: 1, st: 1, sl: 1, hz: 0.28, bl: 0.25, co: 0.6, gr: 0.6, ic: 0.85, wt: 0.7, dr: 1 },
  snow: { lv: 0.36, fo: 0.15, oc: 0.3, fk: 1, sn: 1, hz: 0.12, su: 0.3, mo: 0.7, co: 1, ic: 1 },
  lightning: { lv: 0.42, fo: 0.12, th: 1, su: 0.25, ic: 0.5, dr: 0.3 },
  storm: { lv: 0.72, fo: 1.1, bl: 1.25, ms: 1, rn: 0.7, gr: 1, hz: 0.14, ic: 0.2, wt: 0.9, dr: 0.6 }
};
var KEYS = ['lv', 'fo', 'si', 'co', 'gr', 'bl', 'su', 'mo', 'au', 'wt', 'oc', 'ms', 'lc', 'fg', 'hz', 'sh', 'th', 'rn', 'hl', 'st', 'fk', 'sn', 'ha', 'sl', 'ic', 'dr'];
/* light by day, dusk, night: sky top, middle, foot | shade | light | air | cloud dark, cloud lit. At dusk the sun stands on the lagoon and shines straight in. */
var LT = {
  clear: ['3c94ec 78c0f8 d0f0fc a8c4ec fffcf0 d8effa a0c0ec ffffff', '3c3c90 c0648c ffc070 6c4c94 ffc884 f0a890 7c5090 ffb488', '08184c 143c70 2c7890 2c5494 c4f4f0 3c7c98 1c3c6c 5c9cc0'],
  partly: ['2c7ce0 60acf4 b8e0fc 98b4ec fff8e4 cce4f8 94acdc ffffff', '3c5c9c 9c94c4 ffd0b8 5c6cac ffd4bc d8b0c0 7470a8 ffc8b8', '18205c 30449c 6c88d0 4c5cac e0e4ff 7084c4 303c80 a4b0ec'],
  windy: ['1860cc 38a0f0 98e0f4 90b8ec fffef0 c4ecf8 98c4ec ffffff', '1c4c6c 5c9890 fcdc6c 4c7484 ffe890 c8b888 3c6070 f4d078', '042c44 085064 289c8c 1c6878 b4fce0 389484 104c58 68c4ac'],
  cloudy: ['a4b2c4 b8c6d4 d8e2e8 b4c4d6 eef2f2 ccd8e0 94a6bc e2eaf0', '50587c 84809c e8a898 6c7098 ecbcac a498ac 505878 b0a0b0', '1c2844 34405c 607890 4c6484 b4cce0 64788c 283450 5c6c88'],
  fog: ['c8d8e0 d6e4e8 e6f0f0 c4d8e0 f8f8f2 dfebee c4d4dc f0f6f6', 'a48ca8 d8a8a8 ffc8a0 a084a4 ffd4b0 ecb8a8 b098a8 ffd4b8', '304874 5078a0 94bcd4 2c5080 e0f4fc 7098bc 405c84 90b4d0'],
  rain: ['6890ac 84acc0 a8ccd4 98b8cc d0e4e8 a8c8d4 587c98 a4c4d0', '2c4068 587498 d0b4ac 547098 dcc8c4 8c9cb4 2c4060 7c90b0', '0c2040 1c4064 40789c 2c5880 98d0e4 447498 102c4c 38648c'],
  downpour: ['586c78 748890 98a8a4 8ca0a8 c4ccc0 a0b0ac 4c5c68 8c9c9c', '342c4c 6c4c68 c0887c 6c5880 dca898 94707c 382c4c 7c6070', '14182c 2c3050 58648c 48508c a8b4e0 5c6490 181c34 485078'],
  hail: ['3890c8 80c8e4 dcf6f0 a4d0e8 fcfff6 d0f0f0 4c98c0 ecfcf8', '1c5058 5c9488 ecdc98 50888c f4e4a8 b4c49c 245450 c4cc98', '0c3850 1c6880 6cc4cc 34809c d0fcff 64a8b8 144860 6cb8c4'],
  sleet: ['8894a0 9caab2 b8c6ca a4b2be c8d4d8 b0bec4 70808c b0bcc4', '485468 74788c c4acac 6c7488 ccb8b8 9898a4 404c5c 90909c', '18242c 2c4050 5c7880 4c6874 acc8d0 607c88 1c2c38 4c6470'],
  snow: ['98bce4 bcd8f2 e6f2fa b4ccee ffffff dcebf8 a8c8e8 fcfeff', '606cb0 c89cc0 ffd4c8 8c84bc ffe0d0 e4b8c4 8c84b4 fcd4cc', '18307c 3060ac 74a8dc 4874c0 e0f4ff 78a4d8 34589c 90b8e8'],
  lightning: ['4c94ec 98c8fc fcecd4 a4a8ec fff0e0 dcd4f2 7c84cc fff0ec', '2c3c80 74689c ffb07c 684488 ffb888 c88084 3c2c60 e08874', '0c1c44 1c3c70 5074ac 4c448c ccbcfc 6c589c 201c44 5c50a0'],
  storm: ['38505c 648488 dce8c8 6c8c98 bcd0cc 84a0a4 2c444c 647c84', '18242c 384c5c d8784c 3c5c70 f0a080 6c7078 14202c 504c60', '081018 14303c 48787c 305c68 a0dcd8 447478 081820 2c505c']
};
/* the ice itself: deep, sapphire side, turquoise side, glow */
var IC = {
  clear: ['3478d0 4c9cec 44d4e4 dcfffc', '2c3c8c 5a58b4 c870a0 ffd08c', '142c70 1c60b0 24b0b8 b4f8dc'],
  partly: ['4078d0 6098ec 68c8f0 e0f6ff', '34489c 6878c4 d498c0 ffdcc0', '28307c 4460b8 60a0dc d8e8ff'],
  windy: ['2068c8 2894e8 2cd4d8 ccfff0', '1c4878 2c7c98 78b898 fff0a0', '044458 0c7c84 2cc498 c8ffd4'],
  cloudy: ['6c8cb4 84a8cc 98c0d0 dceaf0', '404c78 646c9c a48cac f0c4b4', '283854 446888 609ca8 c8e4e0'],
  fog: ['80a4bc 98bccc acd0d4 e8f6f4', '6c6c9c a080a8 e8a8a4 ffdcc0', '38588c 5488b4 7cbccc dcf4f4'],
  rain: ['4880a8 5ca0c0 64bcc0 b8e8e8', '24406c 3c6890 7890ac e8c4a4', '143058 205c88 3c98ac a8e4e4'],
  downpour: ['507484 68909c 7caca4 b8d4cc', '382c5c 5c4c80 a07490 e8b8a0', '202c54 44588c 6488b8 c0d0f0'],
  hail: ['4c94d0 70c0e8 84e4e8 f4ffff', '1c4c68 34808c 90bc98 f8f0b8', '10485c 2088a4 48c4d0 d0ffff'],
  sleet: ['647c94 7c98b0 90acb4 ccdce0', '3c4864 5c6884 9090a4 dcccc8', '283c48 446878 6c9ca8 c8e4e8'],
  snow: ['7cace4 98c8f4 a4dcf4 f8feff', '4c58a4 8088cc e0a0c4 fff0dc', '20448c 3c7cc4 68b4ec e8f8ff'],
  lightning: ['6868c8 848ce4 90bcf0 f4e8ff', '38307c 6c4c98 d87c80 ffd098', '282060 5448a8 8c80dc e4d0ff'],
  storm: ['3c5c70 4c7c90 5c98a0 a8ccc8', '1c3448 2c5068 8c6070 f8a468', '102830 1c5058 3c888c a8e4d8']
};
[LT, IC].forEach(function (T) { for (var q in T) T[q] = T[q].map(function (l) { return l.split(' ').map(function (h) { return C('#' + h); }); }); });


/* ---- the place ---- */
var G = null, HY = 36, SUNX = 84, SUNY = 32, MOONX = 93, MOONY = 18, HX = 27, HOY = 22, CX = 27, CY = 54, PX = 105;
function lat(x, y, a, b, sd) { var xi = Math.floor(x), yi = Math.floor(y), u = x - xi, v = y - yi, x1 = (xi + 1) % a, y1 = (yi + 1) % b; xi %= a; yi %= b; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); var p = hsh(xi + yi * 57 + sd), q = hsh(x1 + yi * 57 + sd), r = hsh(xi + y1 * 57 + sd), s = hsh(x1 + y1 * 57 + sd); return p + (q - p) * u + (r - p) * v + (p - q - r + s) * u * v; }
function tile(a, b, sd, w) { var N = new Float32Array(256 * 64), x, y; for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) N[y * 256 + x] = lat(x / 256 * a, y / 64 * b, a, b, sd) * w[0] + lat(x / 128 * a, y / 32 * b, a * 2, b * 2, sd + 9) * w[1] + lat(x / 64 * a, y / 16 * b, a * 4, b * 4, sd + 23) * w[2]; return N; }
function sm_(N, x, y) { var xi = Math.floor(x), yi = Math.floor(y), u = x - xi, v = y - yi, a = (yi & 63) << 8, b = (yi + 1 & 63) << 8, z = xi + 1 & 255; xi &= 255; return (N[a + xi] * (1 - u) + N[a + z] * u) * (1 - v) + (N[b + xi] * (1 - u) + N[b + z] * u) * v; }
function pl(P_, x) { for (var i = 1; i < P_.length; i++) if (x <= P_[i][0]) { var a = P_[i - 1], b = P_[i]; return a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]); } return P_[P_.length - 1][1]; }
/* the mouth of the cave, from the left foot over the roof to the right foot */
var MO = [[43, 50], [43.4, 43], [45.4, 36], [47, 31], [51.5, 24.6], [56, 20], [62.5, 14.6], [69, 11.6], [77, 9.4], [86, 9.8], [94, 12.4], [101, 16], [107, 21.6], [111, 28], [113.4, 35], [113.6, 42], [113, 50]];
(function () { for (var z = 0; z < 2; z++) { var o = [MO[0]], i, a, b; for (i = 1; i < MO.length; i++) { a = MO[i - 1]; b = MO[i]; o.push([a[0] * 0.75 + b[0] * 0.25, a[1] * 0.75 + b[1] * 0.25], [a[0] * 0.25 + b[0] * 0.75, a[1] * 0.25 + b[1] * 0.75]); } o.push(MO[MO.length - 1]); MO = o; } })();
var SHORE = [[0, 47], [44, 46.6], [58, 47.4], [70, 48.4], [84, 48.6], [96, 47.6], [108, 46.8], [128, 46]], FOOT = [[0, 56.5], [14, 53], [30, 49.6], [44, 46.8], [112, 46.8], [120, 50.5], [128, 54.5]];
/* the stream: its middle and its half width, row by row */
function midS(y) { return 80 - 8.5 * Math.sin(clamp((y - 46) / 19, 0, 1.1) * 2.5) + (y > 56 ? (y - 56) * 0.25 : 0); }
function halfS(y) { var u = Math.max(0, y - 46) / 17; return 4.6 + 13 * Math.pow(u, 1.25); }
/* peaks: x, y, fall to the left, fall to the right */
var PK = [[59, 24.4, 0.95, 0.8], [101, 23.2, 0.8, 0.9], [51, 28, 0.6, 0.6], [92, 28.4, 0.62, 0.5], [110, 27, 0.6, 0.6], [68, 29.6, 0.5, 0.5], [82, 34, 0.12, 0.12]];
/* clear blocks of old ice stranded on the black sand: x, foot, rows of tones */
var CH = [[43, 53, ['..42..', '.4331.', '44322.', '443211']], [34, 50, ['.43.', '4421', '4321']], [50, 58, ['...4....', '..443...', '.444321.', '44332211', '43322111']], [97, 55, ['..44...', '.4433..', '4432211', '4332111']], [118, 60, ['....44...', '..44432..', '.4443322.', '444332211', '433322111', '332211111']], [11, 58, ['..44...', '.44332.', '4433211', '4332211']], [90, 50, ['.43.', '4321']], [58, 50, ['.4.', '431']]];
function toMouth(x, y) { var i, b = 1e9, r = null, L = 0; for (i = 1; i < MO.length; i++) { var p = MO[i - 1], q = MO[i], dx = q[0] - p[0], dy = q[1] - p[1], l = Math.sqrt(dx * dx + dy * dy), t = clamp(((x - p[0]) * dx + (y - p[1]) * dy) / l / l, 0, 1), ex = x - p[0] - dx * t, ey = y - p[1] - dy * t, d = Math.sqrt(ex * ex + ey * ey); if (d < b) { b = d; r = { d: d, s: L + l * t, side: dx * ey - dy * ex > 0 }; } L += l; } return r; }
/* long shallow hollows between sharp crests: jittered cells in arc and depth; gives own number, place inside, distance to the crest */
function scoop(a, q) { var i, j, n = Math.floor(a), m = Math.floor(q), b = 9, c = 9, o = null, d, x, y, u, v; for (j = m - 1; j <= m + 1; j++) for (i = n - 1; i <= n + 1; i++) { x = i + 0.5 + (hsh(i * 7.3 + j * 31.7) - 0.5) * 0.62 + (j & 1) * 0.5; y = j + 0.5 + (hsh(i * 13.1 + j * 17.9 + 4) - 0.5) * 0.5; u = a - x; v = (q - y) * 1.15; d = u * u + v * v; if (d < b) { c = b; b = d; o = [hsh(i * 3.7 + j * 9.1), u, v]; } else if (d < c) c = d; } o.push(Math.sqrt(c) - Math.sqrt(b)); return o; }
function build() {
  var f = function () { return new Float32Array(NP); }, x, y, i, n, m, v, z, a, b, d, q, p, t, L0, L1, L2, sn, fl, r, k, c, u, w;
  G = { m: new Uint8Array(NP), sh: new Uint8Array(NP), z: f(), sn: f(), ha: f(), sl: f(), fl: f(), L: [f(), f(), f()], T: [f(), f(), f()], ph: new Uint8Array(NP), nb: tile(16, 8, 3, [0.55, 0.29, 0.16]), st: tile(5, 12, 71, [0.55, 0.29, 0.16]), wn: tile(16, 8, 31, [0.6, 0.4, 0]), op: new Uint8Array(NP), tx: new Uint8Array(NP), ty: f(), w0: f(), rv: [], wm: new Uint8Array(NP), wall: [], wi: new Uint16Array(NP), kind: new Uint8Array(NP), hole: [], str: [], ash: new Uint8Array(NP), cap: [] };
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) {
    i = y * W + x; r = toMouth(x + 0.5, y + 0.5); m = 0; v = 0.5; z = 1; L0 = 0.9; L1 = 0.2; L2 = 0.2; sn = 9; fl = 9; G.sl[i] = 9; G.ha[i] = 9;
    var sh_ = pl(SHORE, x) + (wnoise(x * 0.4, 7) - 0.5) * 1.2, foot = pl(FOOT, x) + (wnoise(x * 0.3, 3) - 0.5) * 1.4, hx = ((x + 0.5 - HX) * 0.94 - (y + 0.5 - HOY) * 0.342) / 13, hy = ((x + 0.5 - HX) * 0.342 + (y + 0.5 - HOY) * 0.94) / 5.2, hd = Math.sqrt(hx * hx + hy * hy);
    if (!r.side && y < foot && hd < 1) {                                                                         /* the hole in the roof: sky above, the lit rim of thick ice below */
      G.hole.push(i); G.kind[i] = 5; m = 255; z = 0; a = hy - 0.62 * Math.sqrt(Math.max(0, 1 - hx * hx)) + 0.5; G.sh[i] = a > 0.12 ? 1 : 0; G.ph[i] = Math.floor(x * 1.2 + 20) & 63; G.T[0][i] = G.T[1][i] = G.T[2][i] = a < 0.34 ? 1 : a < 0.6 ? 0.82 : 0.66;
    } else if (!r.side && y < foot) {                                                                            /* the ice */
      u = Math.log(1 + r.d / 7); q = scoop(r.s / 13.5 * (1 + 0.1 * u) + u * (x < 46 && y > 26 ? 0.5 + 0.9 * smooth01(y, 26, 40) : 0.5) + (wnoise(x * 0.06, y * 0.06 + 3) - 0.5) * 0.7, u * 2.35 + (wnoise(r.s * 0.05, u + 2) - 0.5) * 0.5 + (x < 46 ? smooth01(y, 24, 44) * (wnoise(x * 0.09 + 20, y * 0.12) - 0.2) * 1.5 : 0)); var rim = r.d < 1.25, calm = x < 62 && y < 18 || x > 99 && y < 10 ? 0.6 : 1, crest = q[3] * (5 + r.d * 0.42) < 1.25 && q[2] > -0.35 ? 1 : 0, big = wnoise(x * 0.045 + 3, y * 0.06 + 8) - 0.5, hg = Math.exp(-Math.pow(Math.max(0, hd - 1) / 1.1, 2));
      p = clamp(0.5 + q[2] * 0.95 + q[1] * 0.22, 0, 1); if (hd < 1.55) crest = 0; p = (crest ? 0.4 : (p - 0.55) * 0.6 + (q[0] - 0.5) * 0.2) * calm; c = hd < 1.3 ? (hy > 0 ? 0.34 : -0.2) : 0;
      d = 0.34 * Math.exp(-(Math.pow((x - 31) / 14, 2) + Math.pow((y - 39) / 10, 2))); if (y > 25 && x < 47) hg = 0; if (hd < 1.55) { crest = 0; p *= smooth01(hd, 1.25, 1.55); hg *= 0.6; c = hd < 1.2 ? (hy > 0.1 ? 0.3 : -0.16) : 0; } G.T[0][i] = rim ? 1 : clamp(0.62 - 0.13 * u + p * (1 - d) + big * 0.2 + hg * 0.22 + c - d, 0.03, 0.98);
      G.T[1][i] = rim ? 1 : clamp(0.78 - 0.3 * u + p * 0.8 + big * 0.14 + hg * 0.08 + c * 0.5, 0.03, 0.98);
      G.T[2][i] = rim ? 0.98 : clamp(0.64 - 0.2 * u + p * 0.85 + big * 0.14 + hg * 0.16 + c * 0.7, 0.03, 0.96);
      G.ph[i] = Math.floor(u * 25 + q[0] * 20 + q[3] * 9 + 64) & 63;
      /* black ash of old eruptions, frozen in as bands that run towards the mouth */
if (!rim && r.d > 1.2) if (x > 113 || x < 45) { a = (x < 78 ? 31 + x * 0.12 : 33.5 - (x - 113) * 0.62) + (wnoise(x * 0.09, 2) - 0.5) * 6; w = 0.5 + 0.55 * Math.abs(x - 78) / 50; p = y + 0.5 - a; if (Math.abs(p) < w * (0.15 + 1.3 * wnoise(x * 0.16, 8)) || Math.abs(p - 3.2 * w - 1.1) < w * (1.3 * wnoise(x * 0.13, 28) - 0.25) || Math.abs(p - 11 * w - (wnoise(x * 0.12, 51) - 0.5) * 4) < w * (1.5 * wnoise(x * 0.12, 38) - 0.2)) G.ash[i] = 1; }
      G.wall.push(i); G.kind[i] = 1; m = 255; z = 0.04 + 0.1 * Math.exp(-r.d / 4);
    } else if (r.side && y < sh_ && y >= HY) {                                                                   /* the lagoon */
      m = 10; var sc = (y - HY + 2.4) / 15; a = (x - 80) / sc * 0.6; G.tx[i] = Math.floor(a + 512) & 255; G.ty[i] = 34 * Math.log(y - HY + 3.2); z = 0.74 - (y - HY) * 0.036; fl = Math.max(0.02, 0.4 - (sh_ - y) * 0.1); G.rv.push(i); G.kind[i] = 2; G.op[i] = 1;
      G.w0[i] = (y < HY + 2 ? 0.16 : 0) + (wnoise(x * 0.06, y * 0.25) - 0.5) * 0.3 + (y - HY) * 0.006;
    } else if (y < HY) {
      G.op[i] = 1; for (n = 0, b = 99; n < PK.length; n++) { p = PK[n]; t = p[1] + (x < p[0] ? (p[0] - x) * p[2] : (x - p[0]) * p[3]) + (n < 6 ? (wnoise(x * 0.55 + n * 9, n * 7) - 0.5) * 2.6 : (wnoise(x * 0.3, 2) - 0.5)) - (x === p[0] ? 0.6 : 0); if (y >= t) { b = n; break; } }
      if (b < 99) { p = PK[b]; q = p[0] + (wnoise(y * 0.7, b * 5) - 0.5) * 4 * clamp((y - p[1]) / 6, 0, 1); a = x < q; d = p[1] + 6 + (wnoise(x * 0.5, b * 3) - 0.5) * 6; m = y < d ? 1 : 2; v = a ? 0.33 : 0.84; if (((x - p[0]) * (a ? 0.9 : -0.9) + (y - p[1]) * 1.7 + b * 3) % 8 > 5.4 && y > p[1] + 3) v += a ? 0.2 : -0.2; z = b < 2 ? 0.88 : 0.95; L1 = (x < SUNX ? !a : a) ? 0.66 : 0.14; L2 = (x < MOONX ? !a : a) ? 0.75 : 0.25; sn = m === 2 ? 0.5 + 0.6 * wnoise(x * 0.4, y * 0.4) : 9; }
      /* the glacier comes down between the peaks and ends in a blue cliff */
      a = 31 - 2.4 * Math.exp(-Math.pow((x - 68) / 5, 2)) + (x < 63 ? (63 - x) * 0.9 : 0) + (x > 75 ? (x - 75) * 0.9 : 0) + (wnoise(x * 0.5, 40) - 0.5) * 1.2; if (y >= a) { m = 3; d = y - (32 + (wnoise(x * 0.7, 3) - 0.5) * 1.4); if (d > 0) { v = 0.3 + 0.24 * (wnoise(x * 0.5, 6) > 0.5 ? 1 : 0); L1 = 0.35; } else { v = 0.92; L1 = 0.55; } L2 = 0.55; z = 0.8; }
    } else {                                                                                                      /* black sand, and the stream through it */
      m = 4; d = y - Math.min(sh_, foot); z = 0.12 + 0.3 * Math.exp(-Math.max(0, y - 46) / 2.4); G.kind[i] = 3; a = x + 0.5 - midS(y); q = Math.abs(a) - halfS(y) - (wnoise(y * 0.35, a > 0 ? 9 : 3) - 0.5) * 2.6;
      fl = Math.min(0.4 + q * 0.05, 1.3); if (r.side) fl = Math.min(fl, 0.44 + Math.max(0, y - sh_) * 0.09);
      /* when the roof pours, a second stream runs from the plunge pool to the first */
      b = CY + 1 + (x - CX) * 0.1; t = Math.abs(y + 0.5 - b - (wnoise(x * 0.12, 5) - 0.5) * 2) / (1.6 + (x < CX ? 0 : 0.03 * (x - CX))); if (x > 15 && x < 64) fl = Math.min(fl, 0.76 + t * 0.1 + (x < CX ? (CX - x) * 0.02 : 0));
      v = 0.4 + (wnoise(x * 0.06 + 5, y * 0.42) - 0.5) * 0.7 + (Math.abs(q - 1.2) < 1 ? 0.14 : 0); if (q < 1) v = 0.24;
      L0 = 0.66 + 0.3 * Math.exp(-Math.pow((y - 46) / 5, 2)); L1 = 0.14 + 0.34 * Math.exp(-Math.pow((x - SUNX - (y - 48) * 0.1) / (9 + (y - 48) * 0.9), 2)) + 0.25 * Math.exp(-Math.pow((y - 46) / 4, 2)); L2 = 0.3 + 0.4 * Math.exp(-(Math.pow((x - CX) / 13, 2) + Math.pow((y - CY) / 5, 2))) + 0.3 * Math.exp(-Math.pow((y - 46) / 6, 2)) * (x > 40 ? 1 : 0.3);
      t = Math.sqrt(Math.pow((x - CX) / 24, 2) + Math.pow((y - CY) / 7, 2)); a = Math.sqrt(Math.pow((x - 78) / 44, 2) + Math.pow((y - 46) / 10, 2)); t = Math.min(t, a) * 0.62; w = (wnoise(x * 0.14, y * 0.36) - 0.5) * 0.5; sn = t * 0.86 + 0.06 + w * 0.6; if (sn > 0.66) sn = 0.66 + 0.29 * (1 - Math.exp(-(sn - 0.66) / 0.29)); G.sl[i] = t * 0.62 + 0.05 + w; G.ha[i] = t * 0.82 + w * 0.6 + 0.3 * hsh((x >> 1) * 7.1 + (y >> 1) * 13.3);
      if (fl < 1.1) { G.rv.push(i); G.kind[i] = 4; G.str.push(i); if (x < 52 && q > 6) { G.tx[i] = Math.floor((y - b) * 5 + 60) & 255; G.ty[i] = -x * 1.1; } else { G.tx[i] = Math.floor((x + 0.5 - midS(y)) / halfS(y) * 30 + 512) & 255; G.ty[i] = 40 * Math.log(y - 40); } G.w0[i] = 0.05; }
    }
    v += (bayer(x, y) - 0.5) * 0.02; G.m[i] = m; if (G.kind[i] !== 5) G.sh[i] = clamp(Math.floor(v * 5), 0, 4); G.z[i] = m ? z : 1; G.sn[i] = sn; G.fl[i] = fl; G.L[0][i] = clamp(L0, 0, 1); G.L[1][i] = clamp(L1, 0, 1); G.L[2][i] = clamp(L2, 0, 1);
  }
  /* the stranded blocks glow with the same cycling light as the cave */
  CH.forEach(function (c, n) { c[2].forEach(function (R, j) { for (var q = 0; q < R.length; q++) { if (R[q] === '.') continue; x = c[0] + q; y = c[1] - c[2].length + 1 + j; if (x >= W || y >= H) continue; i = y * W + x; v = (R.charCodeAt(q) - 48) / 4; if (G.kind[i] !== 1) G.wall.push(i); if (G.kind[i] === 4) { G.rv.splice(G.rv.indexOf(i), 1); G.str.splice(G.str.indexOf(i), 1); } G.kind[i] = 6; G.m[i] = 255; G.ash[i] = 0; G.fl[i] = 9; G.op[i] = 0; G.z[i] = 0.1; G.T[0][i] = 0.3 + 0.66 * v; G.T[1][i] = 0.12 + 0.62 * v; G.T[2][i] = 0.2 + 0.62 * v; G.ph[i] = (n * 23 + q * 4 + j * 5) & 63; if (!j || R[q] !== '.' && (c[2][j - 1][q] || '.') === '.') G.cap.push(i); } }); });
  G.wa = Uint16Array.from(G.wall); G.lip = Array.from({ length: W }, function (_, x) { for (var y = 1; y < 50; y++) if (G.op[y * W + x]) return y; return 50; });
  /* what the light does on the water */
  for (i = 0; i < NP; i++) if (G.kind[i] === 2 || G.kind[i] === 4 && G.fl[i] < 0.42) { x = i % W; y = i / W | 0; G.L[0][i] = 0.9; a = Math.abs(x - SUNX) / (2.4 + (y - HY) * 0.3); G.L[1][i] = Math.min(1, 0.12 + 0.82 * Math.exp(-a * a) + 0.14 * Math.exp(-Math.abs(x - SUNX) / 24)); a = Math.abs(x - MOONX + (y - HY) * 0.5) / (3 + (y - HY) * 0.3); G.L[2][i] = Math.min(1, 0.4 + 0.42 * Math.exp(-a * a) + 0.1 * Math.exp(-Math.abs(x - 80) / 26)); }
}

/* ---- what the weather is just now ---- */
var P = {}, SK = null, CUR = null, HWT = null, UP = { lv: 12, si: 10, sn: 13, ha: 12, sl: 12, ic: 14, wt: 9 };
var HRS = [0, 1, 2], UPS = Object.keys(UP), NV = WX.map(function (w) { return Float64Array.from(KEYS, function (q) { return NUM[w][q] || 0; }); }); KEYS.forEach(function (q) { P[q] = 1e-9; }); P.dk = P.cold = P.ed = P.wood = 1e-9;
function ease_(w, L, n, dt, T) { var z; if (w[n] >= 1) return; var t = Math.min(1, w[n] + dt / T), i = (1 - t) / (1 - w[n]); for (z = 0; z < L.length; z++) w[L[z]] *= i; w[n] = t; }
function gust(k, x) { var p = m1(k.s.gt - x / 220, 1); return smooth01(p, 0, 0.22) * (1 - smooth01(p, 0.45, 0.85)); }
function setup(s, sc, n) { s.first = true; s.wt = {}; WX.forEach(function (w) { s.wt[w] = 1e-12; }); s.wt[sc] = 1; s.hw = new Float64Array(3); s.hw[n] = 1; s.bow = undefined; s.bi = 1e-9; s.g = {}; UPS.forEach(function (q) { s.g[q] = (NUM[sc][q] || 0) + 1e-9; }); s.sc = sc; s.hr = n; s.ka = 99.001; s.kh = 99.001; s.gt = 0.3; s.wp = 1e-9; s.rp = 1e-9; s.cy = 1e-9; s.dd = 1e-9; s.bd = 0.001 + 37 * hsh(WX.indexOf(sc) * 3.1 + n * 7.7); s.rg = []; s.pq = (sc === 'cloudy' || sc === 'snow' ? 1 : 0) + 1e-9; s.gh = -1; s.cal = -1; s.roll = -1; s.seal = -1; s.ra = 1e-9; s.et = 56 * hsh(WX.indexOf(sc) * 5.3 + n * 2.9 + 1); }
function turned(s, sc) { if ((sc === 'clear' || sc === 'partly') && (s.sc === 'rain' || s.sc === 'downpour') && s.ka > 6) s.bow = 0; else if (sc !== 'clear' && sc !== 'partly') s.bow = undefined; s.sc = sc; s.ka = 1e-9; }
function sums(s) { var i, j, v; for (i = 0; i < KEYS.length; i++) { v = 1e-12; for (j = 0; j < 12; j++) v += NV[j][i] * s.wt[WX[j]]; P[KEYS[i]] = v; } }
function ground(s, sc, dt) { var i, q, v, t; for (i = 0; i < UPS.length; i++) { q = UPS[i]; v = s.g[q]; t = NUM[sc][q] || 0; if (s.ka > 4 || v > t && s.ka > 2) v = v < t ? Math.min(t, v + dt / UP[q]) : Math.max(t, v - dt / UP[q]); s.g[q] = P[q] = v; } }
function mixset(s, T, n) {
  var i, j, z, t, a, b, o = [null, null, null]; for (i = 0; i < 3; i++) { if (s.hw[i] < 0.001) continue; o[i] = []; for (j = 0; j < n; j++) { a = [1e-7, 1e-7, 1e-7]; o[i].push(a); for (z = 0; z < 12; z++) { t = s.wt[WX[z]]; if (t > 0.001) { b = T[WX[z]][i][j]; a[0] += b[0] * t; a[1] += b[1] * t; a[2] += b[2] * t; } } } } return o;
}
function hues(s) { var i, j, t; SK = mixset(s, LT, 8); CUR = []; for (j = 0; j < 8; j++) { CUR.push([1e-7, 1e-7, 1e-7]); for (i = 0; i < 3; i++) if (SK[i]) for (t = 0; t < 3; t++) CUR[j][t] += SK[i][j][t] * s.hw[i]; } }
function state(k, s, o) {
  s.T = k.t;
  var sc = o.page && NUM[o.page] ? o.page : o.wx === 'cloudy' ? 'cloudy' : o.wx === 'rain' ? 'rain' : o.wx === 'snow' ? 'snow' : o.wx === 'storm' ? 'storm' : o.wind > 22 ? 'windy' : 'clear', n = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0, dt = k.dt, v;
  if (!s.wt) setup(s, sc, n); if (s.sc !== sc) turned(s, sc); if (s.hr !== n) { s.hr = n; s.kh = 1e-9; }
  s.ka += dt; s.kh += dt; ease_(s.wt, WX, sc, dt, 10); ease_(s.hw, HRS, n, dt, 12); HWT = s.hw; sums(s); ground(s, sc, dt);
  s.gt += dt / (6.5 - 2 * Math.min(1, P.bl)); s.wp += dt * (2.2 + 6 * P.bl); s.rp += dt * (13 + 22 * Math.max(0, P.lv - 0.4)); s.cy += dt * (5.5 + 5 * P.bl); s.dd += dt * (1.2 + 8 * P.bl); s.bd += dt * (0.42 + 0.9 * P.bl); hues(s);
  P.dk = 1 - s.hw[0]; P.cold = Math.max(clamp((P.sn - 0.3) * 1.5, 0, 1), P.sl * 0.7); return sc;
}
/* a colour standing in light L (one value per hour, or a number) */
function lit(c, L, bo) { var r = [1e-7, 1e-7, 1e-7], i, j, m = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15, w, l, u, q; for (i = 0; i < 3; i++) { w = HWT[i]; if (w < 0.001) continue; l = typeof L === 'number' ? L : L[i]; q = i ? 0.76 : 0.97; for (j = 0; j < 3; j++) { u = c[j] * q + m * (1 - q); r[j] += w * u * (SK[i][3][j] * (1 - l) * (i ? bo || 1 : 1) + SK[i][4][j] * l) / 255; } } for (j = 0; j < 3; j++) r[j] = Math.min(255, r[j]); return r; }
function white(L, lean) { var c = lit([255, 255, 255], L), m = Math.max(c[0], c[1], c[2]), l = lean === undefined ? 0.6 : lean; return [m + (c[0] - m) * l, m + (c[1] - m) * l, m + (c[2] - m) * l]; }
function tint(c, l) { return lit(C(c), l || [0.9, 0.35, 0.55], 1.4); }

/* ---- sky ---- */
function skyRows() {
  var y, x, i = 0, f, A, B, r, g, b; for (y = 8; y < HY; y++) { f = Math.min(2, Math.floor(clamp(y - 8, 0, 25) / 26 * 10) / 9 * 2) + 1e-9; if (f < 1) { A = CUR[0]; B = CUR[1]; } else { A = CUR[1]; B = CUR[2]; f -= 1; }
    r = A[0] + (B[0] - A[0]) * f; g = A[1] + (B[1] - A[1]) * f; b = A[2] + (B[2] - A[2]) * f; for (x = 43, i = (y * W + 43) * 3; x < 115; x++, i += 3) { fb[i] = r; fb[i + 1] = g; fb[i + 2] = b; } }
}
/* only a sliver of sky shows in the mouth: no cloud here, just the shared storm's flashes and their light */
function storm_(k, s) { var f = s.sfr || (s.sfr = STORMF.make({ id: 'icecave', x0: 43, x1: 115, y1: 36, top: 8, base: 18, ground: 30, size: 'medium', free: [50, 100], light: -1, from: -1 })); STORMF.step(f, smooth01(s.wt.lightning, 0, 0.45), k.t); }
function starry(sa) { var i, x, y; for (i = 0; i < 34; i++) { x = Math.floor(46 + hsh(i * 3.3 + 2) * 66); y = Math.floor(11 + hsh(i * 8.1 + 4) * 15); px(x, y, i % 5 ? '#d0e8ff' : '#ffe8d0', sa * (0.4 + 0.5 * hsh(i * 1.9)) * (x < 62 && y < 18 ? 0.55 : 1)); } }
function heaven(k, s) {
  var a, w = s.hw, su = P.su, open, sa; skyRows(); open = clamp(1 - P.oc * 1.3 - P.ms - P.fg - P.lc - P.th * 0.4, 0, 1); sa = open * smooth01(w[2], 0.5, 1); if (sa > 0.02) starry(sa);
  var sy = SUNY - 44 * w[0] + 22 * w[2], my = MOONY + 24 * (1 - smooth01(w[2], 0, 0.9));
  if (w[1] > 0.02) { puff(SUNX, SUNY - 2, 40, SK[1][4], 0.62 * w[1] * (0.15 + 0.85 * su)); if (su > 0.4) { a = Math.min(1, w[1] * 12) * smooth01(su, 0.4, 0.8); puff(SUNX, sy, 13, '#fff4c8', 0.7 * a); disc(SUNX, Math.round(sy), 3, '#fff8dc', a); } }
  if (w[2] > 0.02 && P.mo > 0.4) { a = smooth01(P.mo, 0.4, 0.7) * smooth01(w[2], 0.1, 0.5); puff(MOONX, my, 15, SK[2][4], 0.45 * a); disc(MOONX, Math.round(my), 3, '#f4f6ea', a); px(MOONX - 1, Math.round(my) - 1, '#d0d6dc', a); px(MOONX + 1, Math.round(my) + 1, '#d8dce4', a); }
}
/* northern lights: two hanging curtains of fine upright rays, bright at the hem and thinning upward; AUR keeps the light of each column for the water */
var AUR = new Float32Array(W), AUC = [[86, 240, 150], [70, 220, 190], [140, 120, 236]];
function aurora(k, s) {
  var a = P.au * smooth01(s.hw[2], 0.35, 1) * clamp(1 - P.oc - P.ms - P.fg - P.lc, 0, 1), n, x, y, h, b, v, t = k.t * (0.5 + 0.7 * s.wt.windy), u, c, wi = s.wt.windy > 0.5 ? 1 : 0; AUR.fill(0); if (a < 0.01) return;
  for (n = 0; n < 2; n++) for (x = 44; x < 114; x++) {
    h = (n ? 20 : 27) + 3.4 * Math.sin(x * 0.055 + t * 0.16 + n * 2.4) + 1.8 * Math.sin(x * 0.13 - t * 0.23 + n); u = smooth01(sm_(G.nb, x * 1.3 + n * 90 + t * 1.6, 9 + n * 20), 0.3, 0.72); v = u * (0.55 + 0.45 * sm_(G.nb, x * 9 + t * 5, 40 + n * 9)) * (n ? 0.6 : 1) * (x < 60 ? 0.62 : 1); AUR[x] = Math.max(AUR[x], v * a); if (v < 0.05) continue;
    var len = 9 + 8 * v + (n ? 0 : 3); for (y = Math.max(2, Math.ceil(h - len)); y <= h + 1; y++) { b = (h - y) / len; b = b < 0 ? 0.5 : Math.pow(1 - b, 1.25); c = b > 0.5 ? AUC[wi] : AUC[2]; if (b > 0.32 && b <= 0.5) c = AUC[1]; bl3((y * W + x) * 3, c, Math.min(0.86, b * v * a * 1.05)); } }
}
/* clouds laid out by hand, row by row: column:tone*length, 0 dark foot .. 4 lit */
function sprite(R) {
  var w = 0, h = R.length, o, x, y, g, L = R.map(function (r) { return r.split(' ').map(function (q) { q = q.split(/[:*]/).map(Number); w = Math.max(w, q[0] + q[2]); return q; }); }); o = { w: w, h: h, a: new Int8Array(w * h).fill(-1), e: new Float32Array(w * h) };
  L.forEach(function (l, y) { l.forEach(function (q) { for (var n = 0; n < q[2]; n++) o.a[y * w + q[0] + n] = q[1]; }); });
  function at(x, y) { return x >= 0 && x < w && y >= 0 && y < h && o.a[y * w + x] >= 0; }
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { for (g = 1; g < 7; g++) if (!at(x - g, y) || !at(x + g, y) || !at(x, y + g) || y - g >= 0 && !at(x, y - g)) break; o.e[y * w + x] = g + wnoise(x * 0.4, y * 0.4) * 3; } return o;
}
/* fair weather: a long bank that climbs to the left, and a small one */
var CU1 = sprite(['9:4*5', '7:4*8 15:3*2', '6:4*7 13:3*4 20:4*3', '5:4*6 11:3*5 16:2*2 18:4*6 24:3*2', '3:4*6 9:3*4 13:2*4 17:4*5 22:3*5', '2:4*5 7:3*6 13:2*3 16:3*7 23:3*4 27:2*2 30:4*5', '1:4*4 5:3*6 11:2*6 17:3*6 23:2*5 28:4*4 32:3*5', '0:3*7 7:2*9 16:2*4 20:3*4 24:2*6 30:3*5 35:2*5 40:3*2', '1:2*11 12:1*8 20:2*10 30:2*9 39:2*4', '3:1*15 18:1*13 33:1*9']);
var CU2 = sprite(['7:4*4', '3:4*3 6:4*5 11:3*2', '2:4*4 6:3*5 11:3*3 14:4*2', '1:3*5 6:2*4 10:3*4 14:3*3', '0:2*7 7:2*6 13:2*5', '2:1*13']);
function show(S, X, Y, cs, w) { var x, y, q, i, a, c, th = (1 - w) * 11; if (w < 0.01) return; X = Math.round(X); Y = Math.round(Y); for (y = 0; y < S.h; y++) for (x = 0; x < S.w; x++) { q = y * S.w + x; if (S.a[q] < 0 || X + x < 0 || X + x >= W || Y + y < 0) continue; a = clamp(S.e[q] - th, 0, 1); if (a > 0) bl3(((Y + y) * W + X + x) * 3, cs[S.a[q]], a); } }
function tones(n, a, b) { var o = []; for (var i = 0; i < n; i++) o.push(mix(CUR[6], CUR[7], a + (b - a) * i / (n - 1))); return o; }
function flash(k, s) { var f = s.sfr; return { a: f.on ? f.flash : 0, n: f.nb | 0, x: f.fx || 64, y: f.fy || 10 }; }
function overcast_(k, s) {
  var w = s.wt, x, y, i, v = 1e-9, a, f, cov, d = s.dd, c0 = CUR[6], c1 = CUR[7], q, g = 0.5; q = 11 * w.rain + 29 * w.sleet + 47 * w.snow + 20 * w.downpour + 38 * w.hail;
  for (y = 8; y < 35; y++) for (x = 43, i = (y * W + 43) * 3; x < 115; x++, i += 3) { if (x & 1) { v = sm_(G.st, x * 0.9 - d * 0.45, y * 0.72 + 14 + q); g = v > 0.5 - P.oc * 0.1 || P.oc > 0.5 ? sm_(G.st, x * 0.9 - d * 0.45 + 40, y * 0.72 + 17 + q) : 0.5; } a = clamp((v - 0.78 + P.oc * 0.55) * 4, 0, 1) * (1 - (y - 6) / 36); if (a > 0) { f = clamp((g - 0.3) * 2.6 + y * 0.012, 0, 1); f = Math.floor(f * 5) / 5; cov = a * 0.88; fb[i] += (c0[0] + (c1[0] - c0[0]) * f - fb[i]) * cov; fb[i + 1] += (c0[1] + (c1[1] - c0[1]) * f - fb[i + 1]) * cov; fb[i + 2] += (c0[2] + (c1[2] - c0[2]) * f - fb[i + 2]) * cov; } }
}
function streamers(k, s) { var w = s.wt, x, y, i, v, d = s.dd, c1 = CUR[7], c2 = mix(CUR[6], c1, 0.6); for (y = 9; y < 26; y++) for (x = 43, i = (y * W + 43) * 3; x < 115; x++, i += 3) { v = sm_(G.nb, x * 0.7 - d * 0.5 + y * 3, y * 3 + 41) - 0.57 - (1 - w.windy) * 0.3 - Math.abs(y - 16) * 0.012 - HWT[2] * 0.12; if (v > 0) bl3(i, v > 0.07 ? c1 : c2, Math.min(0.85, v * 14)); } }
/* storm: one heavy mass leaning in from the right, a low ragged slit of light over the glacier */
function stormMass(k, s) {
  var x, y, v, a, f, d = s.dd, q = tones(6, 0, 1); for (x = 43; x < 115; x++) { f = 31 - 7 * (1 - smooth01(x, 88, 100)) + 7 * (1 - smooth01(x, 56, 68)) + (sm_(G.nb, x * 2.1 + d * 0.6, 20) - 0.5) * 8 + (sm_(G.nb, x * 6 + d * 0.8, 40) - 0.5) * 3.4 - (1 - P.ms) * 36; for (y = 8; y < Math.min(HY - 1, f); y++) { v = clamp((f - y) / 1.8, 0, 1); a = clamp(0.6 + (sm_(G.nb, x * 1.4 + y * 1.8 + d * 0.7, y * 3 + 45 - x * 0.6) - 0.5) * 2.8 - (f - y) * 0.012 + (f - y < 2 ? 0.2 : 0), 0, 1); bl3((y * W + x) * 3, q[Math.floor(a * 5)], v * 0.97); } }
}
function lowCloud(k, s) {
  var x, y, v, f, d = s.dd, q = tones(4, 0.15, 1.05), g; for (y = 8; y < 34; y++) for (x = 43; x < 115; x++) { f = 29 - 5 * smooth01(x, 60, 70) + 4 * smooth01(x, 88, 104) - (1 - P.lc) * 38; if (f - y + 8 <= 0) continue; g = sm_(G.nb, x * 1.5 - y * 1.2 - d * 1.2, y * 2.2 + x * 0.5 + 7) - 0.5; v = f - y + g * 13; if (v <= 0) continue; bl3((y * W + x) * 3, q[clamp(Math.floor((0.42 + g * 2.1 + (v < 3 ? 0.25 : 0)) * 4), 0, 3)], Math.min(0.94, v * 0.3)); }
}
function clouds(k, s, F) {
  var w = s.wt, d = s.dd, q; if (w.partly > 0.01) { q = tones(5, 0.1, 1); show(CU1, m1(92 + d * 0.45, 140) - 34, 13, q, smooth01(w.partly, 0, 1)); show(CU2, m1(24 + d * 0.45, 140) - 34, 17, q, smooth01(w.partly, 0, 1)); }
  if (P.oc > 0.02) overcast_(k, s); if (w.windy > 0.01) streamers(k, s); if (P.ms > 0.02) stormMass(k, s); if (P.lc > 0.02) lowCloud(k, s);
}
function bow_(cx, cy, R, w, a) { var x, y, d, i, cl = [[255, 96, 96], [255, 176, 80], [255, 238, 112], [112, 224, 128], [96, 184, 255], [160, 128, 240]]; if (a < 0.01) return; for (y = 9; y < HY; y++) for (x = 44; x < 114; x++) { i = y * W + x; if (!G.op[i] || G.m[i] === 3) continue; d = R - Math.sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)); if (d < 0 || d >= w) continue; bl3(i * 3, cl[Math.floor(d / w * 6)], a * (G.m[i] ? 1 - smooth01(y, 26, 35) : 1)); } }

/* ---- the ice: phase and tone fixed, palette cycled ---- */
/* ---- the ice: phase and tone fixed, palette cycled ---- */
var WPAL = new Float32Array(2 * 64 * 16 * 3);
function icePal(s, F) {
  var i, p, t, j, o = mixset(s, IC, 4), h, u, w, a, b, c, n, q, dp, ph, sh, fa = F.a * 0.75; WPAL.fill(0);
  for (i = 0; i < 3; i++) if (o[i]) for (p = 0; p < 64; p++) { ph = (p - s.cy) / 64 * TAU; h = 0.5 - 0.5 * Math.cos(ph); dp = 0.13 * Math.sin(ph + 0.9) - P.oc * 0.02; sh = P.sh > 0.01 && i < 1 ? P.sh * 0.17 * smooth01(Math.sin(s.dd * 0.13 + p / 64 * 1.6), 0, 0.7) : 1e-9;
    for (t = 0; t < 16; t++) { u = clamp(t / 15 + dp * (1 - Math.abs(t / 7.5 - 1) * 0.5) - sh, 1e-7, 0.9999999); n = (p * 16 + t) * 3; w = s.hw[i];
      for (j = 0; j < 3; j++) { b = o[i][1][j] + (o[i][2][j] - o[i][1][j]) * h; if (u < 0.5) { a = o[i][0][j]; q = a + (b - a) * u * 2; } else { c = o[i][3][j]; q = b + (c - b) * (u - 0.5) * 2; } if (fa > 0.01) q += ([236, 224, 255][j] - q) * fa * Math.max(0, u - 0.25); WPAL[n + j] += q * w; } } }
}
function iceTone(s) {
  var A = G.wa, T0 = G.T[0], T1 = G.T[1], T2 = G.T[2], w0 = s.hw[0], w1 = s.hw[1], w2 = s.hw[2], su = 0.12 * (1 - P.su) * w1, i, q, v, key = w1 * 7 + w2 * 131 + su * 17; if (s.tk === key) return; s.tk = key; s.wi = s.wi || new Uint16Array(A.length);
  for (q = 0; q < A.length; q++) { i = A[q]; v = T0[i] * w0 + T1[i] * w1 + T2[i] * w2 - su; s.wi[q] = (G.ash[i] << 10) + (G.ph[i] << 4) + clamp(Math.round(v * 15), 0, 15); }
}
function walls(s, F) { var A = G.wa, I, q, j, n, a; icePal(s, F); iceTone(s); I = s.wi; for (n = 0; n < 1024; n++) { q = n * 3; a = WPAL[q] * 0.3 + WPAL[q + 1] * 0.5 + WPAL[q + 2] * 0.2; for (j = 0; j < 3; j++) WPAL[3072 + q + j] = (WPAL[q + j] * 0.5 + a * 0.5) * 0.66 + j * 6; } for (q = 0; q < A.length; q++) { j = A[q] * 3; n = I[q] * 3; fb[j] = WPAL[n]; fb[j + 1] = WPAL[n + 1]; fb[j + 2] = WPAL[n + 2]; } }


/* ---- mountains, floor and water ---- */
var PA = [0, 1, 2].map(function () { return new Float32Array(NM * 15); }), PB = [0, 1, 2].map(function () { return new Float32Array(NM * 15); }), NN = new Uint8Array(NP);
function pals() {
  var m, j, h, t, n, c, l, q, u, a, wet; function to(b, u) { for (var z = 0; z < 3; z++) c[z] += (b[z] - c[z]) * u; }
  for (m = 1; m < NM; m++) for (j = 0; j < 5; j++) { a = MT[m]; c = a.d[j].slice(); if (a.l) to(a.l[j], P.wt); if (a.c) to(a.c[j], P.co); if (a.g) to(a.g[j], P.gr); if (a.m) to(a.m[j], P.si); l = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15; n = (m * 5 + j) * 3; wet = m > 9;
    for (h = 0; h < 3; h++) if (SK[h]) { q = h ? 0.74 : 0.97; for (t = 0; t < 3; t++) { u = c[t] * q + l * (1 - q); PA[h][n + t] = u * SK[h][3][t] / 255; PB[h][n + t] = u * SK[h][4][t] / 255; if (m === 4 && h) { PA[h][n + t] *= 1.55; if (h === 1) PB[1][n + t] = SK[1][4][t] * (0.78 + j * 0.06) * (t ? t > 1 ? 1.12 : 0.8 : 1); } if (wet && h) { PA[h][n + t] = h === 1 ? PA[1][n + t] * 0.3 + 0.7 * (SK[1][3][t] * 0.78 + (SK[1][1][t] * 1.12 - SK[1][3][t] * 0.78) * (0.14 + j * 0.24 + (m > 10 ? 0.15 : 0))) : PA[h][n + t] * 0.82 + u * 0.1; PB[h][n + t] = Math.min(255, PB[h][n + t] * (h === 1 ? 0.06 : 0.72) + SK[h][4][t] * ((h === 1 ? 0.8 : 0.16) + j * 0.06)); } } } }
}
function wear() {
  var M = G.m, SH = G.sh, SN = G.sn, SL = G.sl, HA = G.ha, sn = P.sn * 0.98, sl = P.sl * 0.66, ha = P.ha * 0.74, i, m, n; for (i = 0; i < NP; i++) { m = M[i]; if (m === 0 || m === 255) { NN[i] = 0; continue; } if (SN[i] < sn) n = 30 + (SH[i] > 2 ? 4 : 2 + (SH[i] + 1 >> 1)); else if (SL[i] < sl) n = 35 + (SH[i] > 3 ? 4 : 1 + SH[i]); else if (HA[i] < ha) n = 41 + (SH[i] > 2 ? 2 : 1); else n = m * 5 + SH[i]; NN[i] = n; }
}
/* a wave that runs in lifts the water row by row, quickly in front and slowly draining behind */
var RB = new Float32Array(64);
function stormFront(t, n) { var u = m1(t / 7.4 + n * 0.5, 1) * 7.4; return [u, 38 + u * 1.7 + u * u * 0.42]; }
function swash(s) {
  var y, n, a = clamp((P.bl - 0.6) * 1.7, 0, 1) * P.ms, f, A, d; RB.fill(0); for (n = 0; n < 3; n++) { if (n < 2) { if (a < 0.02) continue; f = stormFront(s.T, n)[1]; A = 0.62 * a; } else { if (s.cal < 2.6 || s.cal > 16) continue; f = front(s.cal); A = 0.24 * (1 - P.ms); } for (y = 46; y < 64; y++) { d = f - y; d = d < 0 ? smooth01(d, -3, 0) : Math.exp(-d / 5); RB[y] = Math.max(RB[y], A * d); } }
}
function water(s) {
  var R = G.rv, FL = G.fl, TX_ = G.tx, TY_ = G.ty, W0 = G.w0, N = G.wn, WM = G.wm, KI = G.kind, lv = P.lv, ice = P.cold * 0.045, slu = 1.1 - P.sl * 0.44, chop = P.bl * 0.24 * (1 - 0.8 * P.ms), rough = 0.62 + P.bl * 0.85 * (1 - P.ms) + P.rn * 0.25, q, i, d, n, e, a, b, v, u, L = R.length, ph, k4; swash(s);
  for (q = 0; q < L; q++) { i = R[q]; d = lv + (KI[i] > 2 ? RB[i >> 7] : 0) - FL[i]; if (d <= 0) { WM[i] = 0; continue; } WM[i] = 1; k4 = KI[i] === 4; ph = k4 ? s.rp : s.wp;
    u = TY_[i] - ph; a = Math.floor(u); u -= a; a = (a & 63) << 8; b = a + 256 & 16128; e = TX_[i]; n = N[a + e] * (1 - u) + N[b + e] * u; e = e * 2 + 71 & 255; v = N[(a + 5632 & 16128) + e] * 0.6 + n * 0.4;
    if (d < ice) { NN[i] = 34; continue; }
    if (v + n * 0.3 + (d < 0.03 ? 0.14 : 0) + (k4 ? 0.06 + P.fo * 0.22 : chop) > 1.05) { NN[i] = 60 + (v > 0.55 ? 3 : v > 0.42 ? 2 : 1); continue; }
    if (v > slu) { NN[i] = 37; continue; }
    v = 0.44 + (k4 ? 0 : P.ms * 0.04) + (n - 0.5) * (k4 ? 1.2 : rough) + W0[i] + (v - 0.5) * 0.25; n = v < 0 ? 0 : v > 0.99 ? 4 : Math.floor(v * 5); NN[i] = (k4 || d < 0.1 ? 55 : 50) + n; }
}
function relight(A, B, L_, q, dim, CS, first) { var i, n, j = 0, L, K; for (i = 0; i < NP; i++, j += 3) { n = NN[i]; if (n === 0) continue; L = L_[i] * dim; n *= 3; if (CS) L *= CS[i]; K = (1 - L) * q; L *= q; if (first) { fb[j] = A[n] * K + B[n] * L; fb[j + 1] = A[n + 1] * K + B[n + 1] * L; fb[j + 2] = A[n + 2] * K + B[n + 2] * L; } else { fb[j] += A[n] * K + B[n] * L; fb[j + 1] += A[n + 1] * K + B[n + 1] * L; fb[j + 2] += A[n + 2] * K + B[n + 2] * L; } } }
var CSH = new Float32Array(NP);
function shadeAt(x, y, off) { return clamp((sm_(G.nb, x * 0.5 - off, y * 0.7 + 9) - 0.44) * 9, 0, 1); }
function cloudShade(s) { var x, y, i = 0, q = 0, off = s.dd * 0.7; for (y = 0; y < H; y++) for (x = 0; x < W; x++, i++) { if (!(x & 1)) q = shadeAt(x, y, off); CSH[i] = 1 - P.sh * q * 0.72; } }
function land(k, s, F) { var h, one = true, cs = P.sh > 0.01 ? CSH : null; pals(); wear(); water(s); if (cs) cloudShade(s); for (h = 0; h < 3; h++) if (s.hw[h] > 0.001) { relight(PA[h], PB[h], G.L[h], s.hw[h], h === 2 ? 1 : 1, cs, one); one = false; } }
/* colours of moving water: 0 dark trough .. 3 light, 4 lip */
function wcol(j, x, y) { var i = clamp(Math.round(y), HY, 63) * W + clamp(Math.round(x), 0, 127), n = (j === 4 ? 63 : j === 3 ? 58 : 50 + j) * 3, h, r = [1e-7, 1e-7, 1e-7], t, l; for (h = 0; h < 3; h++) if (HWT[h] > 0.001) { l = G.L[h][i]; for (t = 0; t < 3; t++) r[t] += HWT[h] * (PA[h][n + t] * (1 - l) + PB[h][n + t] * l); } return r; }
/* the lagoon carries the northern lights */
function auroraWater(k) { var x, y, i, v, a = P.au * HWT[2], c = P.bl > 0.5 ? [70, 226, 190] : [80, 226, 160]; if (a < 0.02) return; for (y = HY; y < 49; y++) for (x = 44; x < 114; x++) { i = y * W + x; if (!G.wm[i] || G.kind[i] !== 2) continue; v = AUR[clamp(x + Math.round(Math.sin(y * 1.3 + k.t) * 1.4), 0, 127)]; if (v > 0.12) bl3(i * 3, c, v * a * (0.6 - (y - HY) * 0.012) * (NN[i] % 5 > 1 ? 1 : 0.55)); } }
/* storm swell: slanting backs, a steep dark front, a pointed lip that throws torn plumes forward, foam running off behind */
var SW = [[40, 2.6, 19, 3], [44.4, 4.6, 29, 5]];
function swell_(k, n) {
  var q = SW[n], A = q[1] * clamp((P.bl - 0.4) / 0.85, 0, 1) * (0.2 + 0.8 * P.ms), x, u, c, h, y, y0, j, i, v, C, id, g, w, D, off = k.t * q[3], f, e; if (A < 0.4) return; C = [wcol(0, 50, q[0]), wcol(1, 50, q[0]), wcol(2, 50, q[0]), wcol(3, 50, q[0]), wcol(4, 50, q[0])]; D = [C[0][0], C[0][1], C[0][2]].map(function (v, i) { return v * ([0.76, 0.79, 0.83][i] + (0.2 - i * 0.03) * HWT[2] + 0.06 * HWT[1]); }); w = clamp(P.ms * 1.6, 0, 1); y0 = Math.round(q[0]);
  for (x = 44; x < 114; x++) { u = (x - off) / q[2] + n * 0.41 + 0.1; id = Math.floor(u); c = u - id; g = 0.7 + 0.45 * hsh(m1(id, 97) * 5.3 + n); v = sm_(G.nb, x * 6 - off * 6, n * 15 + 3); f = c < 0.7; e = f ? c / 0.7 : (1 - c) / 0.3; h = A * g * (f ? Math.pow(e, 1.7) : Math.pow(e, 1.25)) + (e > 0.2 ? (v - 0.5) * 0.8 : 0); j = Math.round(h); if (j < 1) continue;
    for (y = 0; y < j; y++) { i = (y0 - y) * W + x; if (y0 - y > 48 || !G.op[i] && !G.wm[i]) continue; u = j - 1 - y;
      /* back: light over middle, foam running down it in a few slanting threads; front: dark, steep, under a white lip */
      bl3(i * 3, f || c < 0.7 + u / (A + 1) * 0.17 ? (u < 1 && e > 0.45 || e > 0.8 && u < 2 ? C[4] : u < 1 || u < A * 0.3 && e > 0.5 ? C[3] : e > 0.35 && (Math.round(x - off) + u * 2 + 9900) % 11 < 2 && u < 5 ? C[3] : u < A * 0.55 ? C[2] : C[1]) : (u < 1 && e > 0.8 ? C[4] : D), w * 0.97); }
    if (n > 0 && e > 0.86) for (i = 0; i < 4; i++) { v = hsh(id * 3.1 + i * 7.7 + Math.round(x - off) * 1.7); if (v > 0.5) px(x + 1 + i * 1.5, y0 - j + (i > 2 ? 1 : 0) - (i < 3 ? i * 0.8 : 0), C[4], w * (0.95 - i * 0.2)); } }
}
function haze(c) { var i, j, a, h = P.hz * 0.75; for (i = 0, j = 0; i < NP; i++, j += 3) { if (!G.m[i] || G.kind[i] === 1) continue; a = Math.floor(h * G.z[i] * 16) / 16; if (a > 0.02) bl3(j, c, a); } }
function fogs(c, t) { var i = 0, j = 0, x, y, a, nz = 1e-9, zz = P.fg * 1.32 + P.hz * 0.75, f = P.fg, z = G.z, nb = G.nb, st = G.st, wm = G.wm; for (y = 0; y < H; y++) for (x = 0; x < W; x++, i++, j += 3) { if (z[i] < 0.03 || z[i] === 1 && y < HY) continue; if (!(x & 1)) nz = f * (-0.12 - 0.1 * HWT[2] + 0.7 * (sm_(nb, x - t * 1.3, y * 1.1 + 20) - 0.5) + 0.3 * (sm_(st, x - t * 2, y * 1.6) - 0.5)); a = Math.floor(Math.min(0.94, z[i] * zz + nz * (G.kind[i] === 1 ? 0.3 : 1) + (wm[i] ? f * 0.1 : 0)) * 16) / 16; if (a > 0.02) bl3(j, c, a); } }
function fogc(x, y, z, t) { return clamp(P.fg * (z * 1.32 - 0.12 + 0.7 * (sm_(G.nb, x - t * 1.3, y * 1.1 + 20) - 0.5)) + P.hz * z * 0.75, 0, 0.94); }
function mist(k) { if (P.fg > 0.01) fogs(CUR[5], k.t); else if (P.hz > 0.01) haze(CUR[5]); }


/* ---- drifting ice ---- */
function rows(R) { var w = 0; R.forEach(function (r) { w = Math.max(w, r.length); }); return { w: w, h: R.length, r: R }; }
var BG = { slab: rows(['...44444444...', '..4444444433..', '.45555554433..', '44444443333222', '33333332222222']), arch: rows(['...444...', '..44333..', '.443..32.', '4443..332', '3332..222']), far: rows(['..44....', '.4433.4.', '44433332']), chip: rows(['.44..', '44332']), pan: rows(['.4444444.', '333322222']), tall: rows(['...........4......', '..........444.....', '....4....4443.....', '...444...44433....', '...4443.444333....', '..44443344433332..', '..44443344433332..', '.444433444333322..', '.4444334444333222.', '.4455344443333222.', '444553444433332222', '444433444433332222', '333333333222222222']) };
var DR = [{ b: 'far', x: 94, a: 3, p: 0.3, y: 37.6, v: 0.35, z: 0.74 }, { b: 'arch', x: 102, a: 2.6, p: 2, y: 39.4, v: 0.45, z: 0.62 }, { b: 'slab', x: 48, a: 6, p: 2.4, y: 41, v: 0.5, z: 0.56 }, { b: 'chip', x: 62, a: 12, p: 0.8, y: 45, v: 1, z: 0.4 }, { b: 'chip', x: 98, a: 9, p: 2.2, y: 45.6, v: 0.8, z: 0.36 }];
/* X,Y foot; the sprite in the light of the hour, its foot under water and its mirror image */
function floeAt(k, s, B, x, y0, z, n, dim) {
  var bob = Math.sin(k.t * (1 + P.bl) + n * 2) * (0.35 + Math.max(0, P.bl - 0.4) * 2.4 * (1.3 - z)) - wash(s, y0) * 1.4, y = Math.round(y0 + bob), i, j, c, X, Y, f = P.fg > 0.02 || P.hz > 0.02 ? fogc(x + B.w / 2, y0, z, k.t) : 0, le = x + B.w / 2 < SUNX, cs, ph = 0.5 + 0.5 * Math.sin(s.cy * 0.07 + n * 1.7), r; x = Math.round(x); f = Math.max(f, dim || 0);
  cs = [null, null, [0.55, le ? 0.6 : 0.12, 0.3], [0.8, le ? 0.35 : 0.4, 0.45], [1, le ? 0.3 : 0.85, 0.85]].map(function (L, t) { return L ? mix(lit(C(t === 2 ? '#8cc4ec' : t === 3 ? '#c4e4f8' : '#ffffff'), L, 1.25), CUR[5], f) : null; }); cs.push(mix(lit(C(ph > 0.5 ? '#54c4e4' : '#5cb0ec'), [0.9, 0.35, 0.5], 1.4), CUR[5], f)); r = mix(wcol(3, x + B.w / 2, y), CUR[5], f);
  for (j = 0; j < B.h; j++) for (i = 0; i < B.r[j].length; i++) { c = B.r[j].charCodeAt(i) - 48; if (c < 0) continue; X = x + i; Y = y - B.h + 1 + j; if (X < 0 || X >= W || !G.op[Y * W + X]) continue; bl3((Y * W + X) * 3, cs[c], 1); }
  for (i = 0; i < B.w; i++) { X = x + i; if (X < 0 || X >= W) continue; for (j = 1; j < Math.min(5, B.h); j++) { c = B.r[B.h - j].charCodeAt(i) - 48; if (!(c > 0) && j > 1) continue; Y = y + j; if (!G.wm[Y * W + X] || G.kind[Y * W + X] !== 2) continue; bl3((Y * W + X) * 3, j === 1 ? r : cs[Math.min(4, c)] || r, (j === 1 ? 0.8 : 0.42 - j * 0.05) * (1 - 0.6 * Math.min(1, P.bl))); } }
}
function berg(k, s, n) { var q = DR[n]; floeAt(k, s, BG[q.b], q.x - q.a * Math.cos(s.bd * q.v / q.a + q.p), q.y, q.z, n); }
/* grey, foggy and snowy days: a line of flat pans drifts through; in the fog one tall berg passes close by */
function pans(k, s) { var i, x, w = s.wt, a = Math.max(w.cloudy, w.snow), u; s.pq = clamp(s.pq + (s.sc === 'cloudy' || s.sc === 'snow' ? k.dt : -k.dt) / 9, 0, 1); if (s.pq > 0.01) for (i = 0; i < 5; i++) { u = m1(s.bd * 1.6 + i * 17, 85); x = 116 - u - (1 - smooth01(s.pq, 0, 1)) * -70; floeAt(k, s, BG.pan, x - 4, [42.5, 45, 40.5, 46, 43.6][i], 0.46, i + 5); } }
function ghost(k, s) { var on = s.sc === 'fog'; if (s.first) s.gh = on ? 40 : -1; if (s.gh < 0) { if (on && P.fg > 0.6) s.gh = 1e-9; else return; } s.gh += k.dt * (on || s.gh < 12 ? 1 : 2.4); if (s.gh > 90) s.gh = on ? 1e-9 : -1; if (s.gh >= 0) { var u = s.gh / 90; floeAt(k, s, BG.tall, 116 - u * 92, 43.6, 0.3, 11, 0.2 * P.fg); } }
/* the great berg: a true body that floats and, now and then, rolls over; what comes up is smooth old blue ice. Points round the centre, y up */
var BO = [[-9.6, 0.5], [-8.0, 3.9], [-5.0, 5.0], [-3.0, 9.8], [-0.7, 11.9], [1.6, 8.0], [4.1, 6.6], [6.4, 2.7], [9.3, 0.7], [9.3, -3.0], [6.4, -4.6], [3.9, -10.7], [0.9, -7.5], [-2.7, -8.9], [-5.0, -4.6], [-8.0, -3.6]];
function inside(x, y) { var i, j, r = false, a, b; for (i = 0, j = BO.length - 1; i < BO.length; j = i++) { a = BO[i]; b = BO[j]; if (a[1] > y !== b[1] > y && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0]) r = !r; } return r; }
function bigBerg(k, s) {
  var u = s.roll, A = s.ra, x0 = 87.5 + 3 * Math.sin(s.bd * 0.05 + 1), y0 = 42.4 + Math.sin(k.t * (0.9 + P.bl)) * (0.4 + Math.max(0, P.bl - 0.4) * 1.6) - wash(s, 42) * 1.4, a = A + 0.05 * Math.sin(k.t * 0.8) * (1 + P.bl), x, y, X, Y, c, q, e, ca, sa, f, cs, le = x0 < SUNX, up, i, R = Math.round(y0), top = {}, w;
  if (u >= 0) { a = A + PI * (smooth01(u, 0.4, 3.4) + (u > 2.6 ? 0.2 * Math.sin((u - 2.6) * 2.4) * Math.exp(-(u - 2.6) * 0.7) * smooth01(u, 2.6, 3.2) : 0)); y0 += 0.8 * Math.sin(Math.min(u, 5) * 2) * Math.exp(-Math.abs(u - 2.4) * 0.6); R = Math.round(y0); }
  ca = Math.cos(a); sa = Math.sin(a); f = P.fg > 0.02 || P.hz > 0.02 ? fogc(x0, 42, 0.5, k.t) : 0;
  cs = [['#64b4e8', [0.5, le ? 0.55 : 0.1, 0.25]], ['#9cd4f4', [0.75, le ? 0.35 : 0.3, 0.42]], ['#ffffff', [1, le ? 0.35 : 0.8, 0.85]], ['#2c7cd8', [0.6, le ? 0.6 : 0.12, 0.3]], ['#48acf4', [0.8, 0.35, 0.45]], ['#b8f0ff', [1, le ? 0.4 : 0.8, 0.85]]].map(function (q) { return mix(lit(C(q[0]), q[1], 1.3), CUR[5], f); }); w = mix(wcol(4, x0, 43), CUR[5], f * 0.7);
  for (x = -11; x <= 11; x++) { e = 0; for (y = 11; y >= -4; y--) { X = Math.round(x0) + x; Y = R - y; if (Y > 47) break; q = Y * W + X; c = [x * ca + y * sa, -x * sa + y * ca]; if (!inside(c[0] + 1e-4, c[1] + 1e-4)) continue; if (!e) top[x] = y; e++;
    if (!G.op[q]) continue; up = x + (wnoise(y * 0.5, 3) - 0.5) * 3 + (y > 5 ? 0 : 0.6); i = e < 2 || up < -1.5 && (x * 0.9 + y) % 5 > -1 ? 2 : up < 2 ? 1 : 0; if (i === 2 && up < -1.5 && Math.abs(x + 5.5 + y * 0.5) < 0.8 && e > 2) i = 1; if (c[1] < 0.4) i += 3; if (y > 0) bl3(q * 3, cs[i], 1); else if (G.wm[q]) bl3(q * 3, cs[c[1] < 0.4 ? 4 : 1], y === 0 ? 0.75 : 0.34 - 0.07 * -y); } }
  for (x = -11; x <= 11; x++) if (top[x] > 0 || top[x - 1] > 0 || top[x + 1] > 0) { Y = R + ((x + 40 + Math.floor(k.t * 1.2)) % 9 > 4 ? 1 : 0); X = Math.round(x0) + x; if (G.wm[Y * W + X]) bl3((Y * W + X) * 3, w, u >= 0.6 && u < 5 ? 0.95 : 0.45); }
  /* water pours off the new face, torn sheets of spray at both ends */
  if (u > 0.8 && u < 5) { e = Math.sin((u - 0.8) / 4.2 * PI); for (i = 0; i < 26; i++) { q = hsh(i * 3.3); c = m1(u * (0.9 + q * 0.4) + hsh(i * 1.7), 1); x = (i & 1 ? 1 : -1) * (6 + q * 3 + c * 5); y = (4 + 7 * hsh(i * 5.1)) * 4 * c * (1 - c) * e; X = Math.round(x0 + x); Y = Math.round(R + 1 - y); for (e_ = 0; e_ < 2; e_++) if (Y + e_ > 0 && Y + e_ < H && G.op[(Y + e_) * W + X]) bl3(((Y + e_) * W + X) * 3, w, 0.9 * (1 - c * 0.5)); } for (x = -9; x < 10; x++) for (y = 0; y < (top[x] || 0) - 1; y++) if (sm_(G.nb, x * 9, y * 4 + k.t * 30) > 0.62) { q = (R - y) * W + Math.round(x0) + x; if (G.op[q]) bl3(q * 3, w, 0.6 * e); } }
}
var e_ = 0;
/* a slab leaves the glacier front, tips over into the lagoon; plume, then a wave comes to us */
function calve(k, s) {
  var u = s.cal, x, y, a, X, Y, i, c, d, w, h, q, f = P.fg > 0.02 || P.hz > 0.02 ? fogc(72, 36, 0.76, k.t) : 0; if (u < 0) return; c = mix(lit(C('#ffffff'), [1, 0.95, 0.95]), CUR[5], f); d = mix(lit(C('#68b8ec'), [0.8, 0.3, 0.5], 1.2), CUR[5], f); w = d;
  /* the fresh wound in the cliff, slowly whitening again */
  a = smooth01(u, 0.5, 0.9) * (1 - smooth01(u, 22, 34)); if (a > 0.01) for (y = 31; y < 36; y++) for (x = 71; x < 76; x++) if (G.m[y * W + x] === 3) bl3((y * W + x) * 3, x & 1 ? d : mix(d, c, 0.22), a * 0.9);
  if (u < 2.6) { h = Math.max(0, u - 0.8); a = Math.min(1.35, h * h * 0.9); for (y = 0; y < 5; y++) for (x = 0; x < 5; x++) { X = Math.round(76 + (x - 4) * Math.cos(a) + y * Math.sin(a)); Y = Math.round(35 + h * h * 1.7 - y * Math.cos(a) + (x - 4) * Math.sin(a)); if (Y < 37 && G.op[Y * W + X]) bl3((Y * W + X) * 3, y > 3 || u > 0.8 && x < 1 ? c : x & 1 ? mix(c, d, 0.6) : d, 1); } }
  if (u > 1.5 && u < 5.5) { h = (u - 1.5) / 4; for (i = 0; i < 17; i++) { q = (hsh(i * 4.7) + hsh(i * 4.7 + 4.7) + (i & 1) * 0.3) / 2.3; a = (4 + 14 * q) * Math.pow(Math.sin(Math.min(1, h * 1.05) * PI), 0.8) * (1 - Math.abs(i - 7) / 11); X = 67 + i; for (y = 0; y < a; y++) if (G.op[(37 - y) * W + X] && (y < a - 2 || hsh(i * 7 + y * 3 + Math.floor(u * 5)) > 0.4)) bl3(((37 - y) * W + X) * 3, y > a * 0.4 ? c : mix(c, d, 0.35), 0.97 * (1 - h * h * 0.7)); } }
}
/* where the wave of the calving is now, and how much it lifts what floats at row y */
function front(u) { u -= 2.6; return u < 0 ? -99 : 37 + u * 2.1 + u * u * 0.3; }
function wash(s, y) { if (s.cal < 2.6 || s.cal > 13) return 0; var d = (y - front(s.cal)) / 2.2; return Math.exp(-d * d); }
/* one wave running up to us over lagoon and stream: light back, white torn lip, dark steep face */
function bore(k, s, Y0, A, n) {
  var x, y, h, y0, i, v, g, C4 = wcol(4, 64, 50), C3 = wcol(3, 64, 50), C1 = wcol(0, 62, 50), sc = clamp((Y0 - 36) / 22, 0.05, 1.2); if (A < 0.05 || Y0 > 70) return; g = Math.min(1, A * 1.3); C1 = mix([C1[0] * 0.82, C1[1] * 0.86, C1[2] * 0.88].map(function (v, i) { return v + (C3[i] - v) * 0.22 * (P.dk + 0.3); }), CUR[5], P.fg * 0.75);
  for (x = 12; x < 122; x++) { v = sm_(G.nb, x * 5 + n * 40, n * 9 + k.t * 5); y0 = Math.round(Y0 + Math.sin(x * 0.09 + n * 2) * (0.8 + 1.2 * sc) + (v - 0.5) * (0.8 + 2.4 * sc) - Math.abs(x - 78) * 0.05); if (y0 < 37 || y0 > 63 + 8) continue; i = Math.min(63, y0) * W + x; if (!G.wm[i]) continue; h = Math.max(1, Math.round((1 + 5.4 * sc * A) * (0.6 + 0.8 * v)));
    for (y = -2; y < h + 1; y++) { i = (y0 - h + y) * W + x; if (y0 - h + y > 63 || y0 - h + y < 37 || G.kind[i] < 2 || G.kind[i] > 4) continue; if (sc < 0.45 && v < (y > 0 ? 0.62 : 0.5)) continue; bl3(i * 3, y < 0 ? C3 : y < 1 + (h > 3 && v > 0.55 ? 1 : 0) ? C4 : y < h ? C1 : C4, g * (y < 0 ? 0.4 : y < 1 ? 0.95 : y < h ? (sc < 0.45 ? 0.5 : 0.95) : v > 0.5 ? 0.7 : 0.25)); } }
}
/* where it strikes the stranded ice: a fan of uneven torn plumes, blown inward */
function burst(k, u, X, Y, a, n) { var i, y, e, h, c, d, q; if (u < 0 || u > 1.3) return; u /= 1.3; c = wcol(4, 64, 50); d = wcol(3, 64, 50); for (i = 0; i < 9; i++) { h = hsh(n * 7.3 + i * 3.1); e = (2 + 13 * h * (0.4 + 0.6 * Math.sin((i + 1) / 10 * PI))) * a * 4 * u * (1 - u); for (y = 0; y < e; y++) { q = Math.round(X - 4 + i + (i - 4) * y * 0.12 - u * 2); px(q, Y - y, y > e - 2 || h > 0.6 ? c : d, y > e * 0.5 && hsh(i * 5 + y * 3 + n) > 0.7 ? 0 : 0.95 * (1 - u * 0.4)); } } }
function storms(k, s) { var a = clamp((P.bl - 0.6) * 1.7, 0, 1) * P.ms, n, u, f; if (a > 0.05) for (n = 0; n < 2; n++) { f = stormFront(s.T, n); u = f[0]; bore(k, s, f[1], a * (1 - smooth01(u, 5.4, 7.2) * 0.6), n + 1); burst(k, u - 3.2, 57, 52, a, 1); burst(k, u - 3.7, 98, 54, a * 1.15, 2); burst(k, u - 4.4, 48, 57, a * 0.8, 3); } if (s.cal > 2.6 && s.cal < 11) bore(k, s, front(s.cal), 0.5 * (1 - P.ms) * (1 - smooth01(s.cal, 8, 11)), 0); }

/* ---- the seal of the lagoon comes up for air, looks round and goes down again ---- */
var SEAL = [['......BBB...', '.....bBBeb..', '.....bbbbbn.', '.BBBbbbbmm..', 'BbbbbbbbB...'], ['.......BBn..', '......bBebm.', '.....bbbbm..', '.BBBbbbbB...', 'BbbbbbbB....']];
function seal(k, s) {
  var u = s.seal, y, i, j, c, X, Y, up, p, w, L; if (u < 0) return; up = smooth01(u, 0, 1.1) * (1 - smooth01(u, 7, 8)); p = { b: tint('#66728e', [0.9, 0.4, 0.75]), B: tint('#a4b0c8', [1, 0.6, 0.9]), e: tint('#10141c', 0.6), n: tint('#20242c', 0.6), m: tint('#e8ecf8', [1, 0.6, 0.9]) }; L = SEAL[u > 2.4 && u < 5 ? 1 : 0]; y = 45.4 + (1 - up) * 5 + Math.sin(k.t * 1.7) * 0.4; X = 57 + u * 0.8; w = wcol(4, 68, 46);
  for (j = 0; j < 5; j++) for (i = 0; i < 12; i++) { c = L[j].charAt(i); Y = Math.round(y) - 4 + j; if (c === '.' || Y > 45) continue; if (G.op[Y * W + Math.round(X) + i]) px(Math.round(X) + i, Y, p[c]); }
  if (up > 0.2) for (i = -3; i < 13; i++) if ((i + Math.floor(k.t * 2)) % 3) { Y = 46 + (i < 0 || i > 9 ? 0 : 1); if (G.wm[Y * W + Math.round(X) + i]) px(Math.round(X) + i, Y, w, 0.7 * up); }
}

/* ---- the stream mirrors the cave ---- */
function mirror(k, s) {
  var L = G.str, q, i, x, y, j, a, w, m = clamp(0.74 - P.si * 0.42 - P.ms * 0.3 - P.gr * 0.06 - P.sl * 0.2, 0, 0.8), t = k.t, yy, ch = 0.6 + P.rn * 0.7 + P.bl * 0.8 + P.dr * 0.2, wv, c; if (m < 0.03) return;
  for (q = 0; q < L.length; q++) { i = L[q]; if (!G.wm[i]) continue; y = i / W | 0; x = i % W; c = NN[i]; if (c === 34 || c === 37) continue; wv = Math.sin(y * 1.9 - t * 2.6 + x * 0.05) + Math.sin(y * 0.9 + t * 1.3 + x * 0.11); w = x + wv * ch * (0.3 + (y - 46) * 0.05); if (wash(s, y) > 0.2) w += 3; yy = Math.round(36 - (y - 37) * 1.28 + wv * 0.35); j = (clamp(yy, 0, 35) * W + clamp(Math.round(w), 0, 127)) * 3; a = c > 60 ? m * 0.35 : m * (c > 57 ? 0.8 : 1); i *= 3; fb[i] += (fb[j] * 0.96 - fb[i]) * a; fb[i + 1] += (fb[j + 1] * 0.97 - fb[i + 1]) * a; fb[i + 2] += (fb[j + 2] - fb[i + 2]) * a; }
}

/* ---- the hole in the roof and what comes through it ---- */
function icol(ph, t) { var n = ((Math.floor(ph) & 63) * 16 + clamp(Math.round(t * 15), 0, 15)) * 3; return [WPAL[n], WPAL[n + 1], WPAL[n + 2]]; }
function hole(k, s, F) {
  var q, i, L = G.hole, y, x, f, u, v, n, A, B, fg = P.fg, oc = clamp(P.oc + P.ms + P.lc, 0, 1), sh = clamp(P.sh, 0, 1), c = [1e-7, 1e-7, 1e-7], sn = P.sn, d = white([1, 0.4, 0.8]), D = CUR[6], E = CUR[7], au = P.au * s.hw[2] * (1 - oc) * (1 - fg);
  for (q = 0; q < L.length; q++) { i = L[q]; x = i % W; y = i / W | 0; if (G.sh[i]) { v = icol(G.ph[i], G.T[0][i] * s.hw[0] + (G.T[1][i] - 0.08) * s.hw[1] + (G.T[2][i] - 0.06) * s.hw[2]); fb[i * 3] = v[0]; fb[i * 3 + 1] = v[1]; fb[i * 3 + 2] = v[2]; continue; }
    /* the same sky as in the mouth, row by row, with its cloud drifting over */
    f = clamp(Math.floor((y - 16) / 1.6) / 5, 0, 1) * 1.2 + 1e-9; A = f < 1 ? CUR[0] : CUR[1]; B = f < 1 ? CUR[1] : CUR[2]; f = f < 1 ? f : f - 1; u = 1e-9; if (oc > 0.02) { n = Math.floor(sm_(G.st, x * 0.9 - s.dd * 0.45, y * 0.9 + 14) * 5) / 5; u = oc * 0.85; } else n = 0.5;
    v = sh > 0.02 ? sh * smooth01(sm_(G.nb, k.t * 0.8 - (x - HX) * 0.4 - (y - HOY) * 0.7, 9), 0.49, 0.53) * (y > 21 ? 0.72 : 0.92) : 0;
    for (n = n + 1e-9, y = 0; y < 3; y++) { c[y] = A[y] + (B[y] - A[y]) * f; c[y] += (D[y] + (E[y] - D[y]) * n - c[y]) * u; c[y] += (E[y] - c[y]) * v; c[y] += (CUR[5][y] - c[y]) * fg; if (au > 0.02) c[y] += (AUC[0][y] - c[y]) * au * 0.3 * f; if (F.a > 0.01) c[y] += (240 - c[y]) * F.a * 0.5; fb[i * 3 + y] = c[y]; } }
  if (s.hw[2] > 0.5 && oc < 0.4) for (q = 0; q < 4; q++) { x = [21, 27, 31, 35][q]; y = [22, 20, 18, 17][q]; if (G.kind[y * W + x] === 5 && !G.sh[y * W + x]) px(x, y, '#d8ecff', (s.hw[2] - 0.5) * 1.6 * (1 - oc) * (1 - fg) * (1 - sh * 0.6)); }
  if (sn > 0.05) for (x = HX - 8; x < HX + 9; x++) for (y = 21; y < 28; y++) { i = y * W + x; if (G.kind[i] === 5 && G.kind[i + W] === 1) { px(x, y, d, Math.min(1, sn * 1.4)); break; } }
}
/* the slow shaft: by day the sun, wandering over the sand, by night the moon */
function shaft(k, s) {
  var day = s.hw[0] * P.su * (1 - P.th * 0.4) * (1 - P.fg), moon = s.hw[2] * (P.mo > 0.4 ? P.mo : 0) * 0.7, a = Math.max(day, moon), y, x, c, u, x0, x1, xc, v, i, dim = 1 - P.sh * smooth01(sm_(G.nb, k.t * 0.8, 9), 0.4, 0.62); a *= dim; if (P.fg > 0.02) a = Math.max(a, P.fg * 0.5); if (P.oc > 0.3) a = Math.max(a, 0.22 * s.hw[0] * P.oc * (1 - P.sl)); if (a < 0.02) return;
  xc = CX + 3 + 13 * Math.sin(k.t * 0.09 + 0.6) * (1 - Math.max(P.oc, P.fg)); c = white([1, 0.7, 1]); if (day > 0.1) c = mix(c, '#fffae4', 0.9);
  for (y = HOY + 2; y < 57; y++) { u = (y - HOY - 2) / 32; x0 = HX - 5.5 + (xc - 7 - HX + 5.5) * u; x1 = HX + 5.5 + (xc + 7 - HX - 5.5) * u; if (y > 49) { v = Math.sqrt(1 - Math.pow((y - 53) / 3.8, 2)) || 0; x0 = xc - 8 * v; x1 = xc + 8 * v; } for (x = Math.ceil(x0); x < x1; x++) { i = y * W + x; u = (x - x0) / (x1 - x0); v = y > 49 ? (u > 0.16 && u < 0.84 && y > 50 && y < 56 ? 0.85 : 0.55) : (u > 0.24 && u < 0.8 ? 0.56 : 0.36) - (y - 24) * 0.004; bl3(i * 3, c, Math.min(1, a * v)); } }
  if (day > 0.3) for (i = 0; i < 9; i++) { u = m1(k.t * 0.05 + hsh(i * 3.1), 1); y = 28 + u * 24; x = HX + (xc - HX) * (y - 24) / 30 + (hsh(i * 7.7) - 0.5) * 9 + Math.sin(k.t * 0.5 + i) * 1.4; px(x, y, '#ffffff', 0.55 * a * Math.sin(u * PI)); }
}
/* what gathers under the hole: a clean cone of snow, a low heap of hail, a grey one of slush */
function cone(k, s) {
  var h = 10.5 * P.sn + 4.6 * P.ha + 4 * P.sl, w = 7 + h * 1.05, x, y, t, a, b, c, d, u, i, e; if (h < 0.6) return; t = P.sl / (P.sn + P.ha + P.sl + 1e-6); a = mix(lit([255, 255, 255], [1, 0.5, 0.95], 1.2), lit(C('#b4c8d4'), [1, 0.5, 0.9]), t); b = mix(lit(C('#d8e8fa'), [0.9, 0.3, 0.6], 1.3), lit(C('#94a8b8'), 0.6), t); c = mix(lit(C('#a8c4ec'), [0.75, 0.2, 0.35], 1.4), lit(C('#7c90a4'), 0.5), t);
  for (x = Math.ceil(CX - w); x <= CX + w; x++) { u = Math.abs(x - CX + 0.4) / w; e = h * Math.pow(1 - u, P.sn > 0.3 ? 1.15 : 0.8) + (wnoise(x * 0.5, 7) - 0.5) * 1.4 * (1 - u); if (e < 0.5) continue; for (y = 0; y < e + (1 - u) * 1.6; y++) { i = Math.round(CY + 0.6 + (1 - u) * 1.4 - y); d = x - CX + (wnoise(i * 0.6, 2) - 0.5) * 4; px(x, i, y > e + (1 - u) * 1.6 - 1.6 && d < 5 ? a : d < -h * 0.12 ? a : d < h * 0.45 + 1 ? b : c); } }
  /* a little slide now and then */
  if (P.sn > 0.4) { u = m1(k.t / 9, 1); if (u < 0.3) { u /= 0.3; for (i = 0; i < 6; i++) px(CX + 2 + u * w * 0.8 + hsh(i) * 3 - i * 0.6, CY + 1 - h * (1 - u * 0.92) * 0.9 + (i % 3), a, 0.95); } }
}
/* thin broken strings in the rain, a leaping fall in the downpour */
function pour(k, s) {
  var e, r = clamp(P.rn * 1.3 * (1 - P.ms * 0.35), 0, 1), f = P.lc, n, x, y, v, u, c, d, y0, X, w; if (r < 0.04 && P.wt < 0.1) return; c = white([1, 0.7, 0.9]); d = mix(lit(C('#90d0e8'), [0.9, 0.5, 0.6], 1.3), c, 0.35);
  /* the body of the fall: one closed sheet, wider towards the foot, so that no gaps add up to a shape */
  if (f > 0.02) for (y = 22; y < CY + 1; y++) { u = Math.max(0, y - 25) / 29; for (x = Math.round(HX - 1 - u * 2); x <= HX + 4 + u * 2.4; x++) { if (y < 25 && (G.kind[y * W + x] !== 5 || !G.sh[y * W + x])) continue; v = sm_(G.nb, x * 23 + 5, y * 1.5 - u * 12 - k.t * 30); px(x, y, v > 0.53 ? c : d, f * (v > 0.38 ? 0.95 : 0.78)); } }
  for (n = 0; n < 8; n++) { if (n > 2 && f < (n - 2) * 0.14) continue; x = HX + [1, 3, 5, -1, 6, 0, 4, -2][n]; y0 = 24 - Math.round((x - HX) * 0.36); for (y = y0; y < CY + 1; y++) { u = (y - y0) / 30; v = sm_(G.nb, n * 37 + 5, y * 1.9 - u * 14 - k.t * (30 + n * 2)); e = 0.6 - r * 0.1 - f * 0.1 + u * 0.05 + (n > 4 ? 0.06 : 0); if (v < e) continue; X = x + [-0.6, 0.4, 2, -1.6, 3, -1, 1, -2.4][n] * u * u * f + P.bl * u * 3; px(X, y, v > (f > 0.3 ? 0.5 : e + 0.07) ? c : d, (0.6 + 0.4 * f) * (n < 3 ? 1 - 0.85 * f : 1)); if (f > 0.3 && n > 2 && n < 6) px(X + 1, y, v > 0.44 ? c : d, (v > e + 0.04 ? 0.95 : 0.4) * f); } }
  /* the plunge: torn plumes, rings of foam */
  v = r * 0.5 + f; for (n = 0; n < 12; n++) { u = m1(k.t * (1.1 + hsh(n) * 0.5) + hsh(n * 3.3), 1); x = CX + 2 * f + (hsh(n * 7.1 + 1) - 0.5) * (5 + 9 * f) * (0.6 + u); y = CY - (2 + 6 * f * hsh(n * 1.9)) * 4 * u * (1 - u); if (n < 3 + 9 * f) { px(x, y, c, 0.85 * Math.min(1, v)); if (f > 0.3) px(x + (n & 1 ? 1 : -1), y + 1, d, 0.6 * f); } }
  if (f > 0.05) for (x = -11; x < 12; x++) { y = CY + 1 + Math.round(Math.abs(x) * -0.05 + sm_(G.nb, x * 9 + k.t * 9, 4) * 2.4 - 0.6); px(CX + x, y, c, f * (1 - Math.abs(x) / 13) * 0.9); }
}
/* wind drives powder down through the hole and in at the mouth in long thin sheets */
function spin(k, s) {
  var a = clamp(P.bl * (1 - P.oc) * (1 - P.ms * 0.55) - 0.2, 0, 1), i, j, u, x, y, v, c, g; if (a < 0.03) return; c = white([1, 0.95, 0.9]);
  for (i = 0; i < 3; i++) for (j = 0; j < 34; j++) { u = j / 34; v = sm_(G.nb, j * 5 - k.t * 30 + i * 60, 14 + i * 11); g = gust(k, i * 40); if (v < 0.5 - g * 0.14 + u * 0.1) continue; x = HX - 3 + i * 3 + u * u * 22 + Math.sin(u * 5 - k.t * 2 + i) * 1.5; y = 25 + u * 29 - (u > 0.75 ? (u - 0.75) * 16 : 0); px(x, y, c, a * 0.8 * (1 - u * 0.5)); if (v > 0.58) px(x + 1, y, c, a * 0.5 * (1 - u)); }
  for (i = 0; i < 4; i++) for (j = 0; j < 46; j++) { u = j / 46; v = sm_(G.nb, j * 4 + k.t * (26 + i * 3) + i * 70, 40 + i * 6); g = gust(k, i * 60 + 20); if (v < 0.54 - g * 0.16 + u * 0.06) continue; x = 100 - i * 4 - u * 60 - i * u * 7; y = 48.5 + i * 2.4 + u * i * 2 + Math.sin(u * 7 + k.t * 1.6 + i * 2) * 0.9; if (y < 63) { px(x, y, c, a * 0.75 * (1 - u * 0.7)); px(x - 1, y, c, a * 0.4 * (1 - u)); } }
}

/* ---- the clear pillar: a lens that shows the mouth small inside itself ---- */
function pillar(k, s, F) {
  var x, y, h, e, cx, i, j, a, c, hi = white([1, 0.95, 0.95]), g, sl = P.sl, ph = s.cy, sx, sy; for (y = 8; y < 59; y++) { h = 4 + 10 * Math.exp(-(y - 8) / 3.6) + 5.5 * Math.exp(-(58 - y) / 2.6) + (wnoise(y * 0.25, 6) - 0.5) * 1.3; cx = PX + 1.2 * Math.sin(y * 0.11 + 1) + 2 * Math.exp(-(y - 8) / 5); g = smooth01(y, 12, 17) * (1 - smooth01(y, 52, 57) * 0.7);
    for (x = Math.ceil(cx - h); x < cx + h; x++) { if (x > 127) break; e = (x + 0.5 - cx) / h; i = (y * W + x) * 3; sx = Math.round(78 + e * 19 + Math.sin(y * 0.5) * 0.8); sy = clamp(Math.round(33 + (y - 33) * 0.86), 10, 47); j = (sy * W + sx) * 3; c = icol(y * 1.7 + e * 9 + 200, 0.8 - 0.36 * Math.abs(e + 0.25) - 0.2 * HWT[1] - 0.16 * HWT[2] + 0.08 * Math.sin(y * 0.4 + e * 3)); a = 1 - g * (0.78 - 0.4 * e * e);
      fb[i] = fb[j] * (1 - a) + c[0] * a; fb[i + 1] = fb[j + 1] * (1 - a) + c[1] * a; fb[i + 2] = fb[j + 2] * (1 - a) + c[2] * a;
      if (x < cx - h + 1) bl3(i, hi, 0.9); else if (x + 1 >= cx + h) bl3(i, hi, 0.5); else if (Math.abs(e + 0.42) < 0.5 / h + 0.02 && y > 14 && y < 52 && (y + 60 - Math.floor(k.t * 1.5)) % 23 > 5) bl3(i, hi, 0.6); if (sl > 0.05 && g > 0.25 && sm_(G.nb, x * 14, y * 1.8 - k.t * 3) > 0.66 - sl * 0.1) bl3(i, hi, sl * 0.55); } }
}

/* ---- icicles, drips and rings ---- */
var ICI = [[50, 4], [52, 6], [58, 3], [60, 6], [61, 4], [73, 4], [75, 7], [76, 4], [89, 5], [91, 8], [92, 4], [98, 4]], BIG = [[63, -1, 6], [66, -1, 11], [70, -1, 8], [90, -1, 7], [93, -1, 10]];
/* a drop: column, where it lets go, row where it lands, pace, offset */
var DRP = [[66, 12, 57, 0.23, 0], [93, 11, 55, 0.19, 0.4], [75, 15, 52, 0.26, 0.7], [64, 11, 60, 0.21, 0.2], [91, 19, 48, 0.24, 0.55], [80, 9, 55, 0.2, 0.85], [78, 5, 60, 0.27, 0.33], [60, 20, 47, 0.25, 0.1], [73, 3, 62, 0.24, 0.62], [68, 6, 61, 0.29, 0.93]];
function icicles(k, s) {
  var tip = {}, i, q, y, n, y0, c = white([0.95, 0.75, 0.8]), d = lit(C('#8cd0f0'), [0.9, 0.45, 0.6], 1.3), e = lit(C('#58acdc'), [0.8, 0.3, 0.4], 1.3), u, x, r, v, a;
  for (i = 0; i < ICI.length; i++) { q = ICI[i]; y0 = G.lip[q[0]]; n = Math.round(q[1] * P.ic * 1.1); tip[q[0]] = y0 + n; for (y = 0; y < n; y++) { px(q[0], y0 + y, y < n - 2 ? c : d); if (y < n * 0.4 && q[1] > 4) px(q[0] + 1, y0 + y, d); } }
  for (i = 0; i < BIG.length; i++) { q = BIG[i]; n = Math.round(q[2] * (0.62 + 0.55 * P.ic)); tip[q[0]] = q[1] + n; for (y = 0; y < n; y++) { u = y / n; px(q[0], q[1] + y, c); if (u < 0.66) px(q[0] + 1, q[1] + y, d); if (u < 0.3 && q[2] > 6) { px(q[0] - 1, q[1] + y, c, 0.8); px(q[0] + 2, q[1] + y, e); } } }
  for (i = 0; i < DRP.length; i++) { if (i > 4 && P.dr < 0.5 + (i - 5) * 0.09) continue; q = DRP[i]; u = m1(k.t * q[3] * (i < 5 ? 1 : 1.6) + q[4], 1); r = 0.5; x = q[0]; y0 = tip[x] || (q[1] > 8 ? G.lip[x] : q[1]); if (u < r) { if (u > 0.3) px(x, y0, '#ffffff', (u - 0.3) / 0.2); v = u / r; a = 0; } else { v = (u - r) / 0.2; if (v < 1) { y = y0 + (q[2] - y0) * v * v; px(x, y, '#ffffff', 0.95); px(x, y - 1, c, 0.7); px(x, y - 2, d, 0.4 + 0.3 * v); } }
    v = (m1(u - 0.7, 1)) / 0.5; if (v < 1 && (P.sn < 0.5 || q[2] > 50)) ring(x, q[2], v * (2 + (q[2] - 44) * 0.42), 1 - v, c); }
}
/* a ring on flat water: a long low ellipse, light on its near edge */
function ring(x, y, r, a, c) { var i, n = Math.ceil(r * 5) + 6, X, Y, q; for (i = 0; i < n; i++) { q = i / n * TAU; X = Math.round(x + Math.cos(q) * r); Y = Math.round(y + Math.sin(q) * r * 0.34); if (X < 0 || X >= W || Y < 0 || Y >= H || !G.wm[Y * W + X]) continue; bl3((Y * W + X) * 3, c, a * (Math.sin(q) > 0 ? 0.8 : 0.45)); } if (r < 1.6) { px(x, y - 1, c, a); px(x - 1, y - 2, c, a * 0.5); px(x + 1, y - 2, c, a * 0.5); } }
/* heavy rain: threads of water fall off the lip of the mouth */
var THR = [52, 58, 66, 71, 80, 87, 95, 100];
function threads(k, s) { var a = clamp(P.rn * 1.5 - 0.5, 0, 1) * (1 - P.ms * 0.4), c = white([1, 0.8, 0.8]), i, x, y, y0, v, u, e; if (a < 0.03) return; for (i = 0; i < 8; i++) { if (i % 3 && P.lc < 0.3) continue; x = THR[i]; y0 = G.lip[x]; e = 48; for (y = y0; y < e; y++) { v = sm_(G.nb, i * 40 + 9, y * 2.6 - k.t * 44); u = (y - y0) / 40; if (v < 0.56 - P.lc * 0.08 + u * 0.08) continue; px(x + P.bl * u * 5, y, c, 0.8 * a); if (P.lc > 0.4 && i % 2 && v > 0.55) px(x + 1, y, c, 0.55 * P.lc); } if (G.wm[e * W + x]) { px(x - 1, e, c, 0.7 * a); px(x + 1, e - 1, c, 0.6 * a); } } }

/* ---- falling things: beyond the mouth, and through the hole ---- */
function rain_(k, s) {
  var i, q, j, a, dt = k.dt, R = s.rn || (s.rn = []), c = mix(white(0.95), '#dcecff', 0.35), sl, Lh, x, y, g, rn = clamp((P.rn - 0.1) * 1.12, 0, 1);
  if (!R.length) for (i = 0; i < 80; i++) R.push({ x: 30 + hsh(i * 3.3) * 90, y: 8 + hsh(i * 5.1) * 40, g: 37 + hsh(i * 9.7) * 12, on: s.first && hsh(i * 1.9) < rn, r: hsh(i * 1.9), d: i % 3 });
  g = s.rg; sl = Math.min(0.85, P.bl * 0.62) + 0.04; for (i = 0; i < 80; i++) { q = R[i]; a = (q.d ? 52 : 40) * (0.9 + q.r * 0.2); q.y += a * dt; q.x += a * sl * dt; if (q.y > q.g) { if (q.on && (P.ms < 0.4 || i % 4 === 0) && q.x > 44 && q.x < 113 && G.wm[Math.floor(q.g) * W + Math.floor(q.x)]) g.push([Math.floor(q.x), Math.floor(q.g), 0]); q.y = 4 - Math.random() * 10; q.x = 42 + Math.random() * (72 + 20 * sl) - 36 * sl; q.g = 37 + Math.random() * 12; q.on = Math.random() < rn; } if (!q.on) continue; Lh = Math.round((q.d ? 4 : 2) + P.lc * 3); for (j = 0; j < Lh; j++) { x = Math.floor(q.x - j * sl); y = Math.floor(q.y - j); if (x >= 0 && x < W && y >= 0 && y < H && G.op[y * W + x]) bl3((y * W + x) * 3, c, (q.d ? 0.6 : 0.34) * (1 - j / Lh * 0.6)); } }
}
/* on 1 snow, 2 sleet; every fourth one comes down through the hole */
function flakes(k, s) {
  var i, q, dt = k.dt, t = k.t, n, x, y, st = clamp((P.st - 0.25) * 1.35, 0, 1), fk = clamp((P.fk - 0.25) * 1.35, 0, 1), F = s.fk || (s.fk = []), wc = mix(white(0.95), '#ffffff', 0.4), sc_ = mix(wc, CUR[5], 0.12), g = s.rg, h; if (!F.length) for (i = 0; i < 88; i++) { h = i % 4 === 0; F.push({ x: h ? HX - 6 + hsh(i * 4.1) * 12 : 42 + hsh(i * 4.1) * 72, y: h ? 23 + hsh(i * 6.3) * 28 : 8 + hsh(i * 6.3) * 40, g: h ? 45 + hsh(i * 2.9) * 10 : 38 + hsh(i * 2.9) * 14, on: !s.first ? 0 : hsh(i * 2.3) < fk ? 1 : hsh(i * 2.3) < st ? 2 : 0, v: 5 + hsh(i) * 4, b: i % 3 === 0 }); }
  for (i = 0; i < 88; i++) { q = F[i]; h = i % 4 === 0; q.y += dt * (q.on === 2 ? 32 : q.v); q.x += dt * (h ? 0.3 : (1.2 + P.bl * 20) * (q.on === 2 ? 1.6 : 1)); if (q.y > q.g) { x = clamp(Math.floor(q.x), 0, 127); if (q.on === 2 && G.wm[Math.floor(q.g) * W + x]) g.push([x, Math.floor(q.g), 0]); q.y = h ? 23 : 6 - Math.random() * 6; q.x = h ? HX - 6 + Math.random() * 12 : 42 + Math.random() * 74; q.g = h ? 45 + Math.random() * 10 : 38 + Math.random() * 14; n = Math.random(); q.on = n < fk ? 1 : Math.random() < st ? 2 : 0; } if (!q.on) continue; x = Math.floor(q.x + (q.on === 1 ? Math.sin(t * 0.8 + i) * 2 : 0)); y = Math.floor(q.y); if (x < 0 || x >= W || y < 0 || y >= H) continue; n = y * W + x; if (!h && !G.op[n] && G.kind[n] !== 3 && G.kind[n] !== 4) continue; if (q.on === 2) { px(x, y, sc_, 0.95); px(x, y - 1, sc_, 0.6); if (q.b) { px(x + 1, y, sc_, 0.85); px(x + 1, y + 1, sc_, 0.5); } } else { px(x, y, wc, 0.95); if (q.b && y > 14) { px(x + 1, y, wc, 0.85); px(x, y + 1, wc, 0.85); px(x + 1, y + 1, wc, 0.65); } } }
}
/* hail: what strikes the edge springs in over the sand; a third rattles down through the hole */
function hail_(k, s) {
  var i, q, dt = k.dt, n, x, g = s.rg, wc = mix(white(0.95), '#ffffff', 0.4), wd = mix(wc, '#8cb4d8', 0.45), hl = clamp((P.hl - 0.25) * 1.35, 0, 1), Q = s.hb || (s.hb = []), h; if (!Q.length) for (i = 0; i < 48; i++) { h = i % 3 === 0; Q.push({ x: h ? HX - 5 + hsh(i * 4.7) * 10 : 46 + hsh(i * 4.7) * 66, y: h ? 23 + hsh(i * 5.9) * 24 : 10 + hsh(i * 5.9) * 30, g: h ? 52 + hsh(i * 8.1) * 4 : 39 + hsh(i * 8.1) * 14, v: 54.001, b: 0, k: 1e-9, z: 1e-9, on: s.first && hsh(i * 3.9) < hl }); }
  for (i = 0; i < 48; i++) { q = Q[i]; h = i % 3 === 0; if (q.b) { q.v += 120 * dt; q.g += q.z * dt; } q.y += q.v * dt; q.x += dt * (q.b ? q.k : h ? 0.5 : 5);
    if (q.y >= q.g && q.v > 0) { x = clamp(Math.floor(q.x), 0, 127); n = Math.floor(clamp(q.g, 0, 63)) * W + x; if (q.b < 3 && !G.wm[n] && (G.kind[n] === 3 || G.kind[n] === 4)) { q.y = q.g; q.v = [-44, -27, -14][q.b]; q.b++; q.k = (Math.random() - (h ? 0.35 : 0.6)) * 26; q.z = 1.5 + Math.random() * 5; } else { if (q.on && q.b < 3 && G.wm[n]) g.push([x, Math.floor(q.g), 0]); q.y = h ? 22 : 4 - Math.random() * 26; q.x = h ? HX - 5 + Math.random() * 10 : 46 + Math.random() * 66; q.g = h ? 51 + Math.random() * 5 : i % 5 < 3 ? pl(SHORE, q.x) + 1 + Math.random() * 5 : 38 + Math.random() * 9; q.v = 54.001; q.b = 0; q.on = Math.random() < hl; } }
    if (!q.on) continue; x = Math.floor(q.x); n = Math.floor(q.y); if (x < 0 || x >= W || n < 0 || n >= H || !h && !q.b && !G.op[n * W + x] && n < 46) continue; px(x, n, '#ffffff', 1); px(x + 1, n, wc, 1); px(x, n + 1, wc, 1); px(x + 1, n + 1, wd, 1); }
}
function rings(k, g, c) { var i, q, a, j, X, Y; if (g.length > 40) g.splice(0, g.length - 40); for (i = g.length - 1; i >= 0; i--) { q = g[i]; q[2] += k.dt * 1.6; if (q[2] >= 1) { g.splice(i, 1); continue; } a = 1 + Math.floor(q[2] * 2.4); Y = 0.8 * (1 - q[2]); if (q[2] < 0.25) { px(q[0], q[1], c, 0.95); px(q[0], q[1] - 1, c, 0.7); } for (j = -1; j < 2; j += 2) { X = q[0] + j * a; if (X >= 0 && X < W && G.wm[q[1] * W + X]) px(X, q[1], c, Y); } } }
/* powder snow torn off the peaks by the wind */
function powder(k, s) { var a = P.bl * (1 - P.oc) * (1 - P.ms * 0.7), i, u, x, y, q, c, j, v; if (a < 0.2) return; c = white([1, 0.9, 0.9]); for (i = 0; i < 2; i++) { q = [[60, 24], [101, 23]][i]; for (j = 0; j < 17; j++) { u = j / 17; v = sm_(G.nb, j * 9 - k.t * 34 + i * 50, 12 + i * 9); if (v < 0.36 + u * 0.24) continue; x = Math.round(q[0] + 1 + j); y = Math.round(q[1] - 1 - u * 4 + Math.sin(j * 0.5 - k.t * 3) * u * 1.6); if (x < W && G.op[y * W + x]) { px(x, y, c, a * (1 - u) * 0.9); if (v > 0.55 && G.op[(y + 1) * W + x]) px(x, y + 1, c, a * (1 - u) * 0.6); } } } }
/* snow, hail and slush lie on the stranded blocks too */
function caps(k, s) { var a = Math.min(1, P.sn * 1.3 + P.ha * 0.8 + P.sl * 0.6), i, c; if (a < 0.05) return; c = white([1, 0.4, 0.8]); for (i = 0; i < G.cap.length; i++) bl3(G.cap[i] * 3, c, a * 0.95); }

/* ---- the larger events, one after the other: 6 s a slab calves, 26 s the great berg rolls, 41 s the seal ---- */
var CALM = { clear: 1, partly: 1, cloudy: 1, rain: 1, snow: 1, sleet: 1, lightning: 1, hail: 0 };
function events(k, s) {
  var e = s.et, dt = k.dt; s.et = m1(e + dt, 56); if (e < 6 && s.et >= 6 && s.cal < 0) s.cal = 1e-9; if (e < 26 && s.et >= 26 && s.roll < 0) s.roll = 1e-9; if (e < 41 && s.et >= 41 && s.seal < 0 && CALM[s.sc]) s.seal = 1e-9;
  if (s.cal >= 0) { s.cal += dt; if (s.cal > 34) s.cal = -1; } if (s.roll >= 0) { s.roll += dt; if (s.roll > 9) { s.roll = -1; s.ra = m1(s.ra + PI, TAU); } } if (s.seal >= 0) { s.seal += dt; if (s.seal > 8.2) s.seal = -1; }
}
W3.add({ id: 'icecave', name: 'Ice Cave', how: 'Deep in a glacier the scalloped ice ripples with light in turquoise, sapphire and violet; the weather comes in at the wide mouth over a lagoon of drifting icebergs and through a hole in the roof, and a melt stream mirrors it all', ev: [], draw: function (c, o) {
  var k = wk(c, o), s = c.st.icv || (c.st.icv = {}), sc, f; if (!G) build(); k.s = s; sc = state(k, s, o); events(k, s);
  storm_(k, s); f = flash(k, s); P.ed = f.a * 0.9; heaven(k, s); aurora(k, s); clouds(k, s, f); land(k, s, f); auroraWater(k); walls(s, f); caps(k, s);
  if (s.bow !== undefined) { s.bow += k.dt; if (s.bow > 80) s.bow = undefined; } s.bi = clamp(s.bi + (s.bow > 5 && s.hr === 0 ? k.dt / 7 : -k.dt / 11), 0, 1); bow_(80, 46, 31, 5, smooth01(s.bi, 0, 1) * 0.6 * s.hw[0]);
  mist(k); calve(k, s); berg(k, s, 0); berg(k, s, 1); swell_(k, 0); berg(k, s, 2); pans(k, s); bigBerg(k, s); swell_(k, 1); ghost(k, s); seal(k, s); berg(k, s, 3); berg(k, s, 4); powder(k, s); if (P.rn > 0.02) rain_(k, s);
  hole(k, s, f); mirror(k, s); storms(k, s); cone(k, s); shaft(k, s); pour(k, s); threads(k, s); icicles(k, s);
  if (P.st > 0.02 || P.fk > 0.02 || s.fk) flakes(k, s); if (P.hl > 0.02 || s.hb) hail_(k, s); rings(k, s.rg, white(0.95)); spin(k, s); pillar(k, s, f); s.first = false;
} });
