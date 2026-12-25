/* Snowmelt River, twelve weathers, nobody there. Early spring in a high valley: a glacier ends in an ice front with a blue cave, a river bursts out of it,
   takes in a side stream, drops over a small step and races toward us between boulders. On the left bank an old snow bridge spans a brook.
   Every point near the river knows its height above the bed, so the level truly rises and falls. The water runs in lanes that bend round the stones
   (solved once from the shape of the bed); every lane has its own ramp and its own speed, quick in the middle, slow at the edge.
   s.wt weather weights, s.hw hour weights, s.g slow ground (level, mud, snow, hail, slush), s.e events. */
var WX = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
/* materials, five shades dark to light; l lush or wet, y dry, m mud, c cold, g storm */
var MT = [null,
  { d: ['#9cb8e4', '#b8d0f0', '#d4e4f8', '#eaf4ff', '#ffffff'] },                                              /* 1 snow of the peaks */
  { d: ['#8498c4', '#90a4cc', '#a0b2d6', '#b0c0de', '#c4d0e8'] },                                              /* 2 rock of the peaks */
  { d: ['#5ca890', '#6cb494', '#80c49c', '#98d2a4', '#b4e0b0'], l: ['#4c9c8c', '#5ca890', '#70b898', '#88c8a0', '#a4d8ac'] },  /* 3 far larch woods */
  { d: ['#64b45c', '#7cc464', '#98d470', '#b4e080', '#d4ee9c'], l: ['#40a45c', '#54b464', '#70c86c', '#90d87c', '#b4e898'], y: ['#a0bc70', '#b4cc7c', '#c8d88c', '#dce4a0', '#eef0bc'] },   /* 4 spring grass */
  { d: ['#a49cb4', '#b8b0c0', '#ccc4cc', '#dcd6d8', '#eeeae8'], l: ['#8884a4', '#9c98b0', '#b0acbe', '#c4c0cc', '#d8d6dc'] },  /* 5 gravel */
  { d: ['#6c7ca4', '#8494b4', '#a4b0c8', '#c8d0dc', '#f0f0ec'], l: ['#54688c', '#6c80a4', '#8c9cb8', '#b0bccc', '#d4dce0'] },  /* 6 boulders */
  { d: ['#906478', '#ac7c80', '#c4968c', '#d8b09c', '#eccab0'] },
  null,
  null,
  { d: ['#a4bce4', '#bcd0f0', '#d4e2f8', '#e8f2ff', '#ffffff'] },                                              /* 10 snow */
  { d: ['#8ca4bc', '#a0b6ca', '#b4c8d8', '#c8dae6', '#e2eef4'] },                                              /* 11 slush */
  { d: ['#8cbcd8', '#a4d0e4', '#bce2f0', '#d8f2fa', '#ffffff'] },                                              /* 12 ice, puddles */
  { d: ['#3c6cac', '#5088c0', '#6ca4d4', '#8cc0e4', '#acd8f0'] },                                              /* 13 blue hollow under the snow bridge */
  { d: ['#1484a8', '#209cb8', '#38b8c4', '#64d0cc', '#a8ecde'], m: ['#a08e90', '#b8a29a', '#d0baa8', '#d0d2d4', '#e6ecee'], c: ['#1c6490', '#2c7ca4', '#4498b8', '#70b8cc', '#a8dce4'], g: ['#3c7484', '#508c94', '#6ca4a4', '#90bcb8', '#c0dcd4'] },  /* 14 the river */
  { d: ['#54bcb4', '#74ccbc', '#94dcc8', '#b4e8d4', '#d4f4e4'], m: ['#b8a49c', '#c8b2a4', '#d8c4b2', '#dcdcda', '#eef0ee'], c: ['#4c94b0', '#68acc0', '#88c4d0', '#a8d8e0', '#c8ecf0'], g: ['#6c98a0', '#80acac', '#98bcb8', '#b0ccc8', '#ccdcd8'] },  /* 15 clear shallows over pebbles */
  { d: ['#a0dce8', '#c0ecf0', '#dcf8f8', '#f2fffc', '#ffffff'], m: ['#d8d8d8', '#e4e4e4', '#f4f4f4', '#ffffff', '#ffffff'] },
  { d: ['#4c94d0', '#7cbce4', '#a8daf2', '#d0f0fa', '#ffffff'] },                                              /* 17 ice of the glacier */
  { d: ['#2058a8', '#2c78c8', '#409ce0', '#68c4f0', '#b0ecfc'] }];                                             /* 18 inside of the ice cave */    /* 16 foam */
MT.forEach(function (m) { if (m) for (var q in m) m[q] = m[q].map(function (h) { return C(h).map(function (v) { return v + 1e-7; }); }); });
var NM = MT.length;
/* lv level of the river, fo foam, qt quiet smooth water, ic ice shelves, mu mud, co cold water, gr grey storm water, bl wind, su sun or moon showing, lu lush or wet, dr dry, oc streaked overcast, ms storm mass, lc low torn
   cloud, fg fog, hz haze, sh moving shade, th far thundercloud, rn rain, hl hail, st sleet, fk flakes, sn snow, ha lying hail, sl slush, pd puddles, ld dim */
var NUM = {
  clear: { lv: 0.64, fo: 0.85, su: 1, sn: 0.3 },
  partly: { lv: 0.64, fo: 0.75, su: 0.85, sh: 1, bl: 0.12, sn: 0.3, lu: 0.3 },
  windy: { lv: 0.52, fo: 0.42, su: 1, bl: 1, sn: 0.26, dr: 0.2 },
  cloudy: { lv: 0.33, fo: 0.2, qt: 0.75, oc: 0.85, sn: 0.31, lu: 0.2, co: 0.95, gr: 0.3 },
  fog: { lv: 0.42, fo: 0.15, qt: 0.85, fg: 1, sn: 0.3, lu: 0.3, co: 0.2 },
  rain: { lv: 0.76, fo: 0.75, oc: 1, hz: 0.2, rn: 0.5, lu: 1, sn: 0.2, mu: 0.08, gr: 0.25, pd: 0.55, wt: 0.7 },
  downpour: { lv: 1, fo: 1.05, oc: 0.4, lc: 1, hz: 0.4, rn: 1, lu: 0.9, sn: 0.1, mu: 1, pd: 1, wt: 1 },
  hail: { lv: 0.46, fo: 0.4, qt: 0.35, oc: 0.4, su: 0.3, hl: 1, ha: 1, bl: 0.12, sn: 0.26, co: 0.3 },
  sleet: { lv: 0.5, fo: 0.12, qt: 0.7, oc: 1, st: 1, sl: 1, hz: 0.25, bl: 0.18, sn: 0.3, co: 0.5, gr: 0.6, pd: 0.8, wt: 0.6 },
  snow: { lv: 0.42, fo: 0.15, qt: 0.6, ic: 1, oc: 0.3, fk: 1, sn: 1, hz: 0.1, su: 0.3, co: 1 },
  lightning: { lv: 0.18, fo: 0.01, qt: 1, th: 1, dr: 1, sn: 0.17, su: 0.25, ld: 0.06 },
  storm: { lv: 0.88, fo: 0.8, bl: 1.25, ms: 1, rn: 0.75, lu: 0.5, sn: 0.13, gr: 1, pd: 0.8, hz: 0.14, ld: 0.28, wt: 1 }
};
var KEYS = ['lv', 'fo', 'mu', 'co', 'gr', 'bl', 'su', 'lu', 'dr', 'oc', 'ms', 'lc', 'fg', 'hz', 'sh', 'th', 'rn', 'hl', 'st', 'fk', 'sn', 'ha', 'sl', 'pd', 'ld', 'wt', 'qt', 'ic'];
/* light by day, dusk, night: sky top, middle, foot | shade | light | air | cloud dark, cloud lit. Evening: the sun goes down in the gap of the valley and the river carries it to us. */
var LT = {
  clear: ['2c80e4 6cb4f6 d4eefa a4bcec fffdf4 d8ecf8 a8c0e8 ffffff', '3450a8 9c80bc ffb8a0 5c6cb4 ffb4a4 e0a8b0 6468a8 ffb8a4', '0a1644 183c80 3c7cb8 345ca0 d0ecff 4c7cb4 1c3870 6494cc'],
  partly: ['2474dc 5ca8f0 bce0fa 98b0e4 fff6dc cce2f4 94a8dc ffffff', '186878 5cb0a4 ffd8a0 3c7c88 ffcc94 c8c4a0 3c7884 ffc49c', '141c50 2c3c88 6080c4 4858a4 dcdcff 6878b8 2c3474 94a0e0'],
  windy: ['1464d4 3c9cf0 a0dcf8 9cbcf0 fffcec cceafa a0c4f0 ffffff', '3c3c6c a07078 fce068 64608c fce480 d4ac80 584c74 f4b868', '04243c 0c4c68 3c9498 2c6474 b8f4ec 40848c 14485c 74b8b8'],
  cloudy: ['a8b4c4 bcc8d4 dae2e6 bcc8d8 f0f2ee d0d8de 98a8bc e4eaee', '58607c 8c8ca0 f4b8a0 787ca0 f4c4b0 b0a4b0 545c7c b8a8b4', '1c2438 343c58 5c6c8c 545e84 b0c0e0 64708c 28304c 586484'],
  fog: ['ccd8dc d8e2e4 e8eeec c8d6dc faf6ee e0e9ea c8d4d8 f2f6f4', '7c88ac c4a8b0 fcc8a8 7480a8 ffd0b0 e0b4ac 98a0b4 fcd0b8', '2c4064 547498 9cbcd8 203860 e4f6ff 7094b8 3c5078 90acd0'],
  rain: ['6c94a8 88b0bc acd0d0 a0bccc d4e6e4 acccd0 5c8498 a8c8cc', '2c3c64 586c94 b0b4c8 586c98 ccccdc 8894b0 2c3c60 7c88ac', '0c1c3c 1c3c64 3c6c90 2c5480 98c8e8 447098 102848 345c84'],
  downpour: ['5c6470 787c84 a09c98 9c9ca8 d0c8bc aca49c 505864 94948c', '3c3048 644c5c b08878 6c5c74 d4a890 907078 342c44 786068', '141428 282844 505878 44486c a8a8d0 585c80 181830 444868'],
  hail: ['2c8cbc 74c4d8 dcf4e8 a0cce0 fafff2 d0eeea 4c90b4 ecfaf4', '1c4458 4c8080 f8d8b0 4c8090 f8dcb8 b4c0a8 204454 c0c4a0', '0c3048 1c5c78 64b4c0 347c94 ccf8ff 60a0b4 14405c 68acbc'],
  sleet: ['8c98a0 a0acb0 b8c4c4 a8b4bc ccd6d8 b4c0c2 788890 b4c0c0', '4c5868 747c88 c4b4b4 70788c ccc0c0 9c9ca4 404c5c 90949c', '18202c 2c3c48 587078 4c6470 acc4cc 607880 1c2834 4c606c'],
  snow: ['94b8dc b8d4ec e4eef6 b8ccea ffffff dceaf6 a8c4e0 fafcff', '4c6cac 9cb0d8 ffd8b4 7c98d0 ffe0c4 c8c4dc 6c88c0 fcd8c4', '142c64 285094 5c90cc 4470b8 dcf0ff 6c98cc 305498 8cb0e4'],
  lightning: ['5c88e8 a8bcf8 ffe8c4 a4acec fff2dc dcd6f0 7884cc fff0ec', '34386c 8c5c84 ffb880 5c4c88 ffc89c c08890 342c5c e09480', '10123c 2c286c 7064ac 484088 c4b4fc 64509c 1c1840 5c50a0'],
  storm: ['3c5058 708888 ececc0 74909c c4d4cc 90a8a8 30444c 6c8488', '1c2434 44485c d88c5c 40649c f4bc98 6c7490 181c2c 585c74', '08101c 182838 4c7080 304c64 a4d4e0 486878 0c1420 30485c']
};
for (var q0 in LT) LT[q0] = LT[q0].map(function (l) { return l.split(' ').map(function (h) { return C('#' + h); }); });

/* ---- the place ---- */
var G = null, HY = 26, SUNX = 67, MOONX = 75;
function lat(x, y, a, b, sd) { var xi = Math.floor(x), yi = Math.floor(y), u = x - xi, v = y - yi, x1 = (xi + 1) % a, y1 = (yi + 1) % b; xi %= a; yi %= b; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); var p = hsh(xi + yi * 57 + sd), q = hsh(x1 + yi * 57 + sd), r = hsh(xi + y1 * 57 + sd), s = hsh(x1 + y1 * 57 + sd); return p + (q - p) * u + (r - p) * v + (p - q - r + s) * u * v; }
function tile(a, b, sd, w) { var N = new Float32Array(256 * 64), x, y; for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) N[y * 256 + x] = lat(x / 256 * a, y / 64 * b, a, b, sd) * w[0] + lat(x / 128 * a, y / 32 * b, a * 2, b * 2, sd + 9) * w[1] + lat(x / 64 * a, y / 16 * b, a * 4, b * 4, sd + 23) * w[2]; return N; }
function sm_(N, x, y) { var xi = Math.floor(x), yi = Math.floor(y), u = x - xi, v = y - yi, a = (yi & 63) << 8, b = (yi + 1 & 63) << 8, z = xi + 1 & 255; xi &= 255; return (N[a + xi] * (1 - u) + N[a + z] * u) * (1 - v) + (N[b + xi] * (1 - u) + N[b + z] * u) * v; }
function pl(P_, x) { for (var i = 1; i < P_.length; i++) if (x <= P_[i][0]) { var a = P_[i - 1], b = P_[i]; return a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]); } return P_[P_.length - 1][1]; }
/* left and right edge of the river at middle level */
var LB = [[34, 73], [36, 73], [38, 75], [40, 76], [42, 75], [44, 71], [46, 65], [48, 59], [50, 54], [52, 49], [54, 47], [56, 47.5], [58, 51], [60, 55], [62, 57], [64, 58]], RB = [[34, 87], [36, 87.5], [38, 92], [40, 98], [42, 103], [44, 106], [46, 107], [48, 107.5], [50, 109], [53, 112], [56, 116], [59, 121], [62, 127], [64, 131]];
/* peaks: x, y, fall to the left, fall to the right, seed */
var PK = [[101, 6.4, 0.86, 0.78, 3], [122, 14, 0.7, 0.4, 8], [47, 19.4, 0.4, 0.5, 5], [21, 16.6, 0.36, 0.34, 1], [66, 24.5, 0.15, 0.15, 6]];
/* stones: middle, foot, outline from the left foot over the top to the right foot (x off the middle, height), how far they stand out of the bed, where the bright top ends and the dark side begins */
var ST = [
  { x: 96, y: 43.6, o: [[-3.4, 0], [-3.1, 2.2], [-0.8, 3.4], [2.2, 2.6], [3.4, 0]], H: 1.05, r: 3.4, k: 0.5 },
  { x: 73, y: 49, o: [[-5.4, 0], [-5.2, 3], [-3, 5.6], [1.8, 6], [4.4, 3.6], [5.4, 0]], H: 1.35, r: 5.4, k: 0.8 },
  { x: 100.5, y: 60.4, o: [[-9.4, 0], [-9, 5], [-6.6, 8.6], [-1.8, 9.8], [3, 8.8], [7, 6], [9, 3], [9.4, 0]], H: 1.75, r: 9.4, k: 1.4 },
  { x: 65, y: 58.4, o: [[-4.2, 0], [-4, 2], [-1.4, 3.8], [2, 3], [4, 1.4], [4.2, 0]], H: 1.15, r: 4.2, k: 0.2 }];
function stone(x, y) { for (var n = ST.length - 1; n >= 0; n--) { var b = ST[n], d = x - b.x, t; if (y > b.y + 0.7 - 2 * Math.pow(Math.abs(d) / b.r, 3) || Math.abs(d) > b.r) continue; t = pl(b.o, d) + (wnoise(x * 0.6 + n * 9, y * 0.4) - 0.5) * 0.9; if (b.y - y <= t) return { b: b, d: d, u: b.y - y, t: t, n: n }; } return null; }
/* the deep line of the bed; low stones that only show when the river falls: middle, foot, half width, height of the top above the bed */
var DEEP = [[34, 81], [40, 84], [44, 88], [48, 87], [54, 85], [60, 82], [64, 81]];
var LOW = [[83, 41.4, 2, 0.4], [91, 41, 2.2, 0.44], [79, 46.8, 2.2, 0.38], [95.6, 49.4, 2.6, 0.42], [103, 49, 2.6, 0.5], [67, 51.6, 2.8, 0.47], [78.4, 53.6, 3, 0.4], [92, 55.6, 2.6, 0.31], [70, 55.4, 2.2, 0.36], [51.6, 56, 2.6, 0.48], [74, 60.6, 3.4, 0.42], [88.6, 62.4, 2.8, 0.28], [113, 59, 3, 0.49], [62, 62.8, 3, 0.52], [106, 45.6, 1.8, 0.5]];
/* pools that stay when nearly everything else has run dry */
var POOL = [[58, 54.6, 9, 3], [111, 51.8, 6.5, 2.2], [82, 51, 9, 2.6], [80, 61.4, 11, 2.7], [87, 43.2, 6, 1.9], [118, 60.6, 6, 2.4], [65, 49.4, 4.4, 1.4]];
function bed(x, y, l, r) { var c = pl(DEEP, y), t = x < c ? (c - x) / (c - l + 0.1) : (x - c) / (r - c + 0.1), v, n, q, a, b; t = clamp(t, 0, 1); v = 0.05 + 0.45 * Math.pow(t, 0.85) + (wnoise(x * 0.16 + 3, y * 0.42) - 0.5) * 0.34 * Math.min(1, t * 4, (1 - t) * 5) + Math.min(1, 0.35 + t * 5) * (0.17 * Math.exp(-Math.pow((y - 57 - 1.2 * Math.sin(x * 0.4)) / 1.3, 2)) + 0.15 * Math.exp(-Math.pow((y - 46.8 - Math.sin(x * 0.5)) / 1.2, 2))); for (n = 0; n < POOL.length; n++) { q = POOL[n]; a = (x - q[0]) / q[2]; b = (y - q[1]) / q[3]; a = a * a + b * b; if (a < 1.6) v = Math.min(v, 0.05 + 0.1 * a + 0.3 * Math.max(0, a - 1)); } return clamp(v, 0.02, 0.5); }
function low(x, y) { for (var n = 0; n < LOW.length; n++) { var b = LOW[n], a = (x - b[0]) / b[2], c = (y - b[1]) / (b[2] * 0.62), d = a * a + c * c + (hsh(x * 3 + y * 7) - 0.5) * 0.16; if (d < 1) return { f: b[3] - 0.07 * d - Math.max(0, c) * 0.05, a: a, c: c }; } return null; }
function scale_(y) { return clamp((y - 24) / 38, 0.2, 1.05); }
/* the step: a ledge right across the river; it stands higher at the sides, the main tongue pours through the gap at x 84-93 */
function ledge(x) { return 45.4 + 0.9 * Math.sin(x * 0.21 + 1) + (wnoise(x * 0.5, 7) - 0.5) * 1.2; }
/* ice front of the glacier and the cave in it */
var CX = 80, CY = 36.6;
function iceTop(x) { return pl([[53, 35], [55, 31.6], [58, 30.4], [60, 28.4], [65, 27.6], [67, 25.8], [73, 25.4], [75, 24.4], [88, 24], [90, 25.4], [95, 25.8], [97, 28], [102, 29.4], [104, 34]], x) + (wnoise(x * 0.5, 3) - 0.5) * 1; }
function cave(x, y) { var a = (x - CX) / 9.2, b = (CY - y) / 9.4; return b < -0.05 ? 9 : Math.pow(Math.pow(Math.abs(a + 0.1 * b), a > 0 ? 2 : 2.8) + Math.pow(Math.max(0, b), 2.1), 0.45) + (wnoise(x * 0.4, y * 0.4 + 20) - 0.5) * 0.3; }
/* snow bridge over the brook on the left bank */
function deck(x) { return 43 + 0.6 * Math.sin(x * 0.3) + (wnoise(x * 0.4, 2) - 0.5) * 1.2 + (x > 40 ? (x - 40) * 0.75 : 0) + (x < 14 ? (14 - x) * 0.5 : 0); }
function vault(x) { var q = (x - 30.5) / 9.4; return Math.abs(q) >= 1 ? 99 : 51 - 5.4 * Math.pow(1 - q * q, 0.42) + (wnoise(x * 0.7, 8) - 0.5) * 0.8; }
function brookY(x) { return 50.2 + 3.2 * smooth01(x, 30, 47); }
function build() {
  var f = function () { return new Float32Array(NP); }, x, y, i, n, m, v, z, a, b, d, L1, L2, sn, fl, j, p, q, t, sc, yb;
  G = { m: new Uint8Array(NP), sh: new Uint8Array(NP), z: f(), sn: f(), ha: f(), sl: f(), fl: f(), pd: f(), L: [f(), f(), f()], nb: tile(16, 8, 3, [0.55, 0.29, 0.16]), st: tile(5, 12, 71, [0.55, 0.29, 0.16]), wn: tile(22, 64, 31, [0.7, 0.3, 0]), dry: new Uint8Array(NP), ln: new Uint8Array(NP), ty: f(), fo: f(), w0: f(), rv: [], wm: new Uint8Array(NP), cv: [], gap: [], ed: new Uint8Array(NP), psi: f(), br: new Uint8Array(NP) };
  G.wl = [f(), f(), f()]; G.stn = new Int8Array(NP).fill(-1);
  var tops = [], rank = []; for (x = 0; x < W; x++) tops.push(27 - wnoise(x * 0.12, 4) * 1.6);
  for (x = 0, n = 0; x < 130; n++) { var h = 2 + hsh(n * 3.7) * 3.2; for (j = -2; j < 3; j++) if (x + j >= 0 && x + j < W) tops[x + j] = Math.min(tops[x + j], 27.4 - h + Math.abs(j) * (1.3 + hsh(n + 4))); x += 2 + Math.floor(hsh(n * 7.1) * 2.4); }
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) {
    i = y * W + x; m = 0; v = 0.5; z = 1; L1 = 0.1; L2 = 0.2; sn = 9; fl = 9; G.sl[i] = 9; G.pd[i] = 9; sc = scale_(y);
    /* peaks: ribs and gullies fan out from every summit */
    for (n = 0, b = 99; n < PK.length; n++) { p = PK[n]; t = p[1] + (x < p[0] ? (p[0] - x) * p[2] : (x - p[0]) * p[3]) + (wnoise(x * 0.33 + n * 9, n * 7) - 0.5) * 3 * smooth01(Math.abs(x - p[0]), 0, 6); if (y >= t) { b = n; break; } }
    if (b < 99) { p = PK[b]; a = (x - p[0]) / (y - p[1] + 3); q = a * 2.6 + p[4] * 5 + (wnoise(x * 0.18, y * 0.18 + b * 4) - 0.5) * 0.9; d = q - Math.floor(q); a = a < (wnoise(y * 0.35, p[4]) - 0.5) * 0.5 + 0.06; t = d < 0.55; m = 1; v = a ? (t ? 0.92 : 0.66) : (t ? 0.42 : 0.14); q = wnoise(x * 0.42 + p[4], y * 0.3); if (y - p[1] > 2.5 && q > (a ? 0.7 : 0.6) - Math.min(0.16, (y - p[1]) * 0.012)) { m = 2; v = a ? 0.7 : 0.25; }
      /* the avalanche tracks on the right flank stay smooth and white */
      if (b === 0 && !a) { q = Math.abs(x - 101 - (y - 6) * 0.72 + Math.sin(y * 0.4) * 1.2); if (q < 1 + (y - 6) * 0.1) { m = 1; v = 0.62; } else if (q < 2 + (y - 6) * 0.1) { m = 2; v = 0.2; } }
      z = b === 0 ? 0.84 : 0.93; L1 = a ? (t ? 1 : 0.72) : 0.1; L2 = a ? (t ? 0.85 : 0.6) : 0.2; sn = m === 2 ? 0.5 + 0.7 * wnoise(x * 0.4, y * 0.4) : 9; }
    /* far larch woods along the foot of the slopes */
    if (y >= tops[x] && (x < 62 || x > 98)) { m = 3; v = 0.45 + (y - tops[x] < 1 ? 0.3 : 0) - (y - 24) * 0.04; z = 0.78; L1 = y - tops[x] < 1 ? 0.4 : 0.06; L2 = y - tops[x] < 1 ? 0.6 : 0.2; sn = 0.5 + (y - tops[x]) * 0.18 + hsh(x * 3) * 0.3; }
    /* the glacier: down from the hollow under the summit, bent bands of crevasses, moraine along its sides */
    if (y >= 13 && y < 28) { a = pl([[13, 91], [15, 86], [17, 80], [19, 76], [21, 72.5], [23, 69], [25, 63], [27, 57]], y) + (wnoise(5, y * 0.6) - 0.5) * 1; b = pl([[13, 93], [15, 95], [18, 96], [21, 97.5], [24, 99], [27, 101]], y); if (x >= a && x <= b) { q = (x - a) / (b - a); d = 9; for (n = 0; n < 3; n++) { t = 17 + n * 3.4 + [3, 3.6, 3][n] * Math.sin(q * PI) - q * 2; if (Math.abs(y - t) < 0.5 && q > [0.42, 0.26, 0.34][n] && q < [0.86, 0.8, 0.9][n]) d = 0; } m = 17; v = d < 1 ? (q > 0.72 ? 0.1 : 0.3) : q < 0.45 ? 0.95 : q < 0.74 ? 0.7 : 0.5; if (q > 0.93) { m = 5; v = 0.35; } z = 0.8; sn = m === 17 ? (v < 0.4 ? 0.8 : 0.34 + 0.5 * wnoise(x * 0.2, y * 0.5)) : 0.7; L1 = 0.75 * (1 - q) + 0.15; L2 = 0.7 - q * 0.3; } }
    if (y >= HY + 1) {
      var l = pl(LB, y) + (wnoise(3, y * 0.5) - 0.5) * 3 * sc, r = pl(RB, y) + (wnoise(9, y * 0.45) - 0.5) * 3 * sc, bk = false; d = y < 35 ? -9 : Math.min(x - l, r - x); if (y >= 35) d += (wnoise(x * 0.35, y * 0.55) - 0.5) * 2.4 * sc;
      if (y >= 36 && d > 0) var bd = bed(x, y, l, r); else bd = 9;
      /* side stream from the right */
      if (x > 95) { a = 41.4 - (x - 104) * 0.045 + 0.5 * Math.sin(x * 0.25); a = (1.25 - Math.abs(y - a)) * 1.6; if (a > d) d = a; }
      fl = d > 0 ? bd < 9 ? Math.min(bd, Math.max(0.5 - d * 0.03 / sc, x > 95 && y < 44 ? 0.02 : bd)) : Math.max(0.02, 0.5 - d * 0.052 / sc) : 0.5 - d * 0.07 / sc;
      if (x > 21 && x < 52) { a = brookY(x); a = 0.3 + (Math.abs(y - a) - 1.4 - smooth01(x, 30, 48) * 1.4) * 0.2; if (a < fl) { fl = Math.max(0.1, a); bk = true; } }
      z = 0.72 - (y - HY) * 0.018; if (y > 28 || x < 58 || x > 100) {
        if (fl < 0.8 && y > 34) { m = 5; v = 0.5 + (fl < 0.46 ? (wnoise(x * 0.3, y * 0.7) - 0.5) * 0.8 + (hsh(x * 3.1 + y * 9.7) > 0.9 ? 0.22 : 0) : (wnoise(x * 0.8, y * 1.1) - 0.5) * 0.9); L1 = 0.2; L2 = 0.45; sn = 0.9 - (fl - 0.5) * 0.7 + (wnoise(x * 0.3, y * 0.5) - 0.5) * 0.4; }
        else { m = 4; a = (wnoise(x * 0.07 + 5, y * 0.2) - 0.5); v = 0.56 + a * 0.8; L1 = 0.16 + 0.4 * clamp(a + 0.3, 0, 1); L2 = 0.42 + a * 0.5; sn = y > 57 && x > 28 && x < 48 ? 0.5 : 5; rank.push([wnoise(x * 0.062 + 2, y * 0.21 + 6) + (wnoise(x * 0.23 + 4, y * 0.5) - 0.5) * 0.34, i]);
          if (fl < 0.92) v -= 0.12; a = (x - 20) / 12; b = (y - 58.6) / 1.9; if (a * a + b * b < 1.2) G.pd[i] = 0.35 + 0.5 * (a * a + b * b); a = (x - 118) / 7; b = (y - 48) / 1; if (a * a + b * b < 1.2) G.pd[i] = 0.5 + 0.4 * (a * a + b * b); } }
      /* the ice front */
      t = iceTop(x); if (x > 52 && x < 105 && y >= t && y < CY + (Math.abs(x - CX) > 9 ? (wnoise(x * 0.5, 9) - 0.5) * 1.6 - 0.6 : 0)) { q = cave(x, y); fl = 9; z = 0.6; a = wnoise(x * 0.42 + (y - 30) * 0.05, 6 + y * 0.05); sn = 9; m = 17; v = a > 0.66 ? 0.95 : a > 0.5 ? 0.7 : a > 0.34 ? 0.5 : 0.24; L1 = v > 0.6 ? 0.5 : 0.18; L2 = v > 0.6 ? 0.8 : 0.4; if (y < t + 1.4) { v = 0.95; L1 = 0.8; L2 = 0.95; sn = 0.4; } else if (y > CY - 2 && a < 0.5) { m = 5; v = 0.3; } G.br[i] = 0;
        if (q < 1.12) { v = 0.95; L1 = 0.4; L2 = 0.8; m = 17; sn = 9; } if (q < 1.02) { m = 18; if (y > CY - 1.2) q = Math.min(q, 0.6); v = q > 0.86 ? 0.95 : q > 0.7 ? 0.72 : q > 0.52 ? 0.5 : q > 0.34 ? 0.3 : 0.1; L1 = 0.12; L2 = 0.4; G.cv.push([i, clamp(q, 0.2, 1)]); sn = 9; } }
      if (y >= CY - 0.6 && Math.abs(x - CX) < 7.6 && y < 38) { fl = Math.min(fl, 0.03 + 0.05 * Math.abs(x - 81)); }
      q = fl < 0.5 && y > 37 && !bk ? low(x, y) : null; if (q && q.f > fl) { fl = q.f; m = 6; a = -q.a * 0.7 - q.c; v = a > 0.5 ? 0.9 : a > -0.1 ? 0.6 : a > -0.7 ? 0.35 : 0.15; L1 = a > 0 ? 0.6 : 0.2; L2 = a > 0 ? 0.85 : 0.25; sn = a > 0.1 ? 0.45 : 0.9; }
      /* stones in the stream */
      q = stone(x, y); if (q) { b = q.b; m = 6; a = q.d / b.r; t = q.t - q.u; var kx = b.k + (q.u - q.t) * 0.3, tl = q.t < 3 ? 1 : q.t * 0.28 * clamp(1 - q.d / b.r * 0.7, 0.3, 1.4) + 0.6; if (t < tl) { v = t < 1 ? 0.9 : 0.75; L1 = 0.62; L2 = 0.95; } else if (q.d < kx) { v = 0.5; L1 = 0.4; L2 = 0.45; } else { v = q.u < 1.2 ? 0.15 : 0.3; L1 = 0.24; L2 = 0.24; }
        fl = 0.34 + q.u / Math.max(1, q.t) * b.H * (q.t / pl(b.o, 0)); sn = t < 1.4 ? 0.42 : t < 2.6 ? 0.68 : v > 0.7 ? 0.8 : 9; z = 0.62 - (y - HY) * 0.016; G.sl[i] = t < 1.4 ? 0.3 : 9; G.stn[i] = q.n; }
      /* the snow bridge */
      if (x > 6 && x < 50 && y > 40 && y < 53) { a = deck(x); b = vault(x); d = 50.6 - (x > 40 ? 0 : 0) - (x < 21 ? (21 - x) * 0.22 : 0); if (y >= a && y < b && y < d) { m = 10; v = y < a + 1.2 ? 0.95 : y > Math.min(b, d) - 1.3 ? 0.25 : y < a + 3.4 ? 0.7 : 0.5; if (Math.abs(y - a - 3.8 - Math.sin(x * 0.3) * 0.8) < 0.5) v = 0.3; L1 = y < a + 1.2 ? 0.5 : x < 16 ? 0.4 : 0.14; L2 = y < a + 1.2 ? 0.95 : 0.45; sn = 9; fl = 9; z = 0.4; G.pd[i] = 9; if (x > 22 && x < 39) G.gap.push([i, Math.abs(x - 30.5) / 8.6 + (wnoise(y * 0.8, 3) - 0.5) * 0.35, y > 48.6 ? 2 : y > 46.4 + wnoise(x * 0.5, 31) * 1.8 ? 1 : 0]); }
        else if (b < 99 && y >= b && y < 49.4) { m = 13; G.gap.push([i, Math.abs(x - 30.5) / 9.6, y > 47.4 + wnoise(x * 0.4, 5) * 1.4 ? 2 : 1]); v = 0.2 + (y - b) * 0.12; L1 = 0.1; L2 = 0.25; sn = 9; z = 0.4; fl = 9; } }
      if (bk && m !== 10 && m !== 13) G.br[i] = 1;
    }
    v += (bayer(x, y) - 0.5) * (m === 4 ? 0.05 : 0.02);
    G.m[i] = m; G.sh[i] = clamp(Math.floor(v * 5), 0, 4); G.z[i] = m ? z : 1; G.sn[i] = sn; G.fl[i] = fl; G.L[0][i] = m === 18 || m === 13 ? 0.75 : m === 10 ? 0.55 + 0.45 * v : 0.92; G.L[1][i] = clamp(L1, 0, 1); G.L[2][i] = clamp(L2, 0, 1);
    if (m === 18 || m === 13) G.dry[i] = 1; /* nothing falls in front of the dark openings */
    if (fl < 1.15) G.rv.push(i);
  }
  /* last snow lies in whole patches with a clean edge; the share follows the weather */
  rank.sort(function (a, b) { return a[0] - b[0]; }); rank.forEach(function (q, n) { if (G.sn[q[1]] === 5) G.sn[q[1]] = Math.pow((n + 1) / rank.length, 1.5) * 0.99; });
  for (i = 0; i < NP; i++) { x = i % W; y = i / W | 0; m = G.m[i]; sn = G.sn[i]; if (G.sl[i] === 9 && sn < 1.2 && m > 3 && m !== 17) G.sl[i] = 0.1 + sn * 0.75 + (m === 6 ? 0.2 : 0);
    G.ha[i] = m > 2 && sn < 1.1 ? 0.12 + Math.max(0, sn - 0.5) * 0.4 + (m === 6 || m === 3 ? 0.3 + 0.6 * hsh((x >> 1) * 7.1 + (y >> 1) * 13.3) : 0.95 * wfbm(x * 0.17, y * 0.5) + 0.35 * hsh((x >> 1) * 7.1 + (y >> 1) * 13.3)) : 9;
    G.wl[0][i] = 0.9; if (y >= HY) { a = Math.abs(x - 84 + (y - 40) * 0.3) / (7 + (y - 30) * 0.7); G.wl[1][i] = Math.min(1, 0.1 + 0.85 * Math.exp(-a * a)); a = Math.abs(x - 83 + (y - 40) * 0.12) / (3 + (y - 30) * 0.3); G.wl[2][i] = Math.min(1, 0.36 + 0.55 * Math.exp(-a * a)); } }
  flow();
}
/* the bed decides where the water goes: lanes from the stream function, distance along them, foam behind everything that stands in the way */
function flow() {
  var psi = G.psi, on = new Uint8Array(NP), D = new Float32Array(NP).fill(1e6), i, x, y, n, it, a, b, c, q, R = G.rv, sn = new Float32Array(ST.length), sk = new Float32Array(ST.length), nb = [1, -1, W, -W], j, p, sc, F, W0, l;
  R.forEach(function (i) { if (!G.br[i]) on[i] = 1; }); for (i = 34 * W; i < NP; i++) if (G.stn[i] >= 0) on[i] = 2;
  for (i = 0; i < NP; i++) { x = i % W; y = i / W | 0; psi[i] = on[i] ? 0.3 + (x - 75) * 0.006 : y < 42 && x > 86 ? 0.74 : x > 90 ? 1 : 0; }
  for (it = 0; it < 420; it++) { for (n = 0; n < ST.length; n++) sn[n] = sk[n] = 0;
    for (n = 0; n < R.length; n++) { i = R[n]; if (on[i] !== 1) continue; x = i % W; y = i / W | 0; a = c = 0; for (j = 0; j < 4; j++) { if (j === 0 && x === 127 || j === 1 && x === 0 || j === 2 && y === 63 || j === 3 && y < 37) continue; q = i + nb[j]; a += psi[q]; c++; if (on[q] === 2) { l = G.stn[q]; sn[l] += psi[i]; sk[l]++; } } psi[i] += (a / c - psi[i]) * (it < 320 ? 1.5 : 0.8); }
    for (i = 38 * W; i < NP; i++) if (on[i] === 2) { l = G.stn[i]; if (sk[l]) psi[i] += (sn[l] / sk[l] - psi[i]) * 0.6; } }
  /* distance run since the cave (or the right edge) in ground lengths */
  for (n = 0; n < R.length; n++) { i = R[n]; if (on[i] === 1 && ((i / W | 0) === 36 || i % W === 127 && (i / W | 0) < 44)) D[i] = i % W === 127 ? 12 : 0; }
  for (it = 0; it < 10; it++) for (l = 0; l < R.length; l++) { i = R[it & 1 ? R.length - 1 - l : l]; if (on[i] !== 1) continue; x = i % W; y = i / W | 0; sc = Math.pow(scale_(y), 0.9); for (a = -1; a < 2; a++) for (b = -1; b < 2; b++) { if (!a && !b || x + a < 0 || x + a > 127 || y + b < 36 || y + b > 63) continue; q = i + b * W + a; if (on[q] === 1) D[i] = Math.min(D[i], D[q] + Math.sqrt(a * a * 0.7 + b * b * 1.7) / sc); } }
  for (n = 0; n < R.length; n++) { i = R[n]; x = i % W; y = i / W | 0; sc = scale_(y); F = 0; W0 = 0;
    if (G.br[i]) { p = clamp((y - brookY(x) + 3) / 6, 0, 0.99); G.ln[i] = 56 + Math.floor(p * 6); G.ty[i] = x * 1.1 + y; F = 0.18 + 0.3 * Math.exp(-Math.pow((x - 40) / 3, 2)); }
    else { p = clamp(psi[i], 0, 0.999); G.ln[i] = y < 48 ? Math.floor(p * 16) : 16 + Math.floor(p * 40); G.ty[i] = D[i] > 1e5 ? x * 0.4 + y * 2 : D[i];
      for (j = 0; j < ST.length; j++) { q = ST[j]; b = y - q.y; if (b > -q.r * 0.5 && b < q.r * 1.9) { a = psi[(Math.min(63, Math.round(q.y - 1)) | 0) * W + Math.round(q.x)]; c = (p - a) * (y < 48 ? 16 : 40); if (b > 0.4 && Math.abs(x - q.x) < q.r * 1.7) { { l = Math.abs(x - q.x) - q.r * (0.95 - 0.3 * b / q.r); F = Math.max(F, (1 - b / (q.r * 1.9)) * 0.8 * Math.exp(-l * l / (0.8 + q.r * 0.08))); } if (Math.abs(c) < 1.2 && b < q.r * 0.9) W0 -= 0.12; } a = Math.abs(x - q.x) - q.r; if (b < 1.6 && a < 1.8 && a > -1) F = Math.max(F, 0.7); if (b >= 0 && b < 1.8 && a < 0) F = Math.max(F, 0.66); } }
      /* over the step */
      a = y - ledge(x); b = Math.exp(-Math.pow((x - 88) / 4.6, 2)); if (y > 42 && x < 109) { if (a > -1.6 && a <= 0) { W0 += 0.5; F = 0; } else if (a > 0 && a < 3.4) { F = 1.15 - 0.95 * b; W0 += a < 1.2 ? 0.16 - 0.5 * b : -0.12 - 0.12 * b; } else if (a >= 3.4 && a < 4.8) F = 1.3; else if (a >= 4.8 && a < 8) { F = Math.max(F, 0.55 - (a - 4.8) * 0.16); } }
      /* the dark smooth tongue below it */
      a = (x - 85 - (y - 54) * 0.05) / 4; b = (y - 57) / 5.5; q = a * a + b * b; if (q < 1) { W0 -= 0.2 * (1 - q); F *= 0.4 + 0.6 * q; }
      if (y < 40) F = Math.max(F, 0.3 * (1 - (y - 36) / 5));
      /* slack water in the bay on the left turns slowly round */
      a = (x - 55.5) / 7; b = (y - 55) / 3; q = a * a + b * b; if (q < 1) { G.ln[i] = 62 + (q > 0.4 ? 0 : 1); G.ty[i] = Math.atan2(b, a) / TAU * 34.9 + 100; W0 -= 0.1; F = 0.1; } }
    if (!G.br[i]) for (j = 0; j < ST.length; j++) { q = ST[j]; b = y - q.y; a = (x - q.x) / q.r; if (G.stn[i] === j) { G.ln[i] = 56 + (y & 1); G.ty[i] = Math.abs(a) * q.r * 1.3 + y * 5; F = 0.72; W0 = 0.1; } else if (b > 0 && b < q.r * 0.75 && Math.abs(a) < 0.95 - b / q.r) { G.ln[i] = 57 + (y % 5); G.ty[i] = Math.abs(a) * q.r * 0.8 + y * 9; F = b < 1.6 ? 0.62 : 0.15; W0 = -0.1; } }
    G.fo[i] = F; G.w0[i] = W0; }
  /* smooth copy of both coordinates for the wide glints of evening and storm */
  G.gx = new Float32Array(NP); G.gy = new Float32Array(NP); G.gl = tile(16, 16, 91, [0.86, 0.14, 0]); var A = new Float32Array(NP), B = new Float32Array(NP);
  for (n = 0; n < R.length; n++) { i = R[n]; A[i] = G.br[i] ? (i % W) * 1.1 : D[i] > 1e5 ? -1 : D[i]; B[i] = G.br[i] ? ((i / W | 0) - brookY(i % W)) * 3 + 40 : psi[i] * 120; }
  for (it = 0; it < 5; it++) for (n = 0; n < R.length; n++) { i = R[n]; if (it < 1 && A[i] < 0) { A[i] = A[i - W] >= 0 ? A[i - W] + 1 : 40; continue; } a = A[i]; b = B[i]; c = 1; for (j = 0; j < 4; j++) { q = i + nb[j]; if (q < NP && (on[q] || G.br[q]) && G.br[q] === G.br[i] && A[q] > 0) { a += A[q]; b += B[q]; c++; } } A[i] = a / c; B[i] = b / c; }
  for (n = 0; n < R.length; n++) { i = R[n]; G.gx[i] = A[i] * 1.15; G.gy[i] = B[i] + 128; }
  /* ways for things that float: x for every row, at a few places across the stream */
  G.way = [0.24, 0.36, 0.46, 0.55, 0.64].map(function (v) { var o = [], x, y, last = 80; for (y = 36; y < 66; y++) { var yy = Math.min(63, y), g = -1; for (x = Math.round(pl(LB, yy)); x < pl(RB, yy); x++) if (G.psi[yy * W + x] >= v && G.stn[yy * W + x] < 0) { g = x; break; } last = g < 0 ? last : g; o.push(last + 1e-7); } for (var n = 0; n < 3; n++) o = o.map(function (q, i) { return (o[Math.max(0, i - 1)] + q * 2 + o[Math.min(29, i + 1)]) / 4; }); return o; });
  G.sp = new Float32Array(64); for (n = 0; n < 64; n++) { p = n < 16 ? n / 16 : (n - 16) / 40; G.sp[n] = n > 61 ? 0.16 : n > 55 ? 0.55 : (0.34 + 0.66 * (1 - Math.pow(Math.abs(p - 0.42) / 0.58, 2.4))) * (0.88 + 0.24 * hsh(n * 3.1)); }
}
/* ---- what the weather is just now ---- */
var P = {}, SK = null, CUR = null, HWT = null, UP = { lv: 24, ic: 12, fo: 11, mu: 10, sn: 13, ha: 12, sl: 12, pd: 11, lu: 8, dr: 10 };
var HRS = [0, 1, 2], UPS = Object.keys(UP), NV = WX.map(function (w) { return Float64Array.from(KEYS, function (q) { return NUM[w][q] || 0; }); }); KEYS.forEach(function (q) { P[q] = 1e-9; }); P.dk = P.cold = P.ed = P.cl = 1e-9;
function ease_(w, L, n, dt, T) { var z; if (w[n] >= 1) return; var t = Math.min(1, w[n] + dt / T), i = (1 - t) / (1 - w[n]); for (z = 0; z < L.length; z++) w[L[z]] *= i; w[n] = t; }
function gust(k, x) { var p = m1(k.s.gt - x / 260, 1); return smooth01(p, 0, 0.22) * (1 - smooth01(p, 0.45, 0.85)); }
function setup(s, sc, n) { s.first = true; s.wt = {}; WX.forEach(function (w) { s.wt[w] = 1e-12; }); s.wt[sc] = 1; s.hw = new Float64Array(3); s.hw[n] = 1; s.bow = undefined; s.bi = 1e-9; s.g = {}; UPS.forEach(function (q) { s.g[q] = (NUM[sc][q] || 0) + 1e-9; }); s.sc = sc; s.hr = n; s.ka = 99.001; s.kh = 99.001; s.gt = 0.3; s.wp = 1e-9; s.dd = 1e-9; s.sunx = 38.001; s.br = 1e-9; s.brt = 1e-9; s.surf = 1e-9; s.sura = 1e-9; s.sury = 1e-9; s.wt2 = 1e-9; s.ph = new Float64Array(64); for (var i = 0; i < 64; i++) s.ph[i] = hsh(i * 7.7) * 200 + 1e-7; }
function turned(s, sc) { if ((sc === 'clear' || sc === 'partly') && (s.sc === 'rain' || s.sc === 'downpour') && s.ka > 6) s.bow = 0; else if (sc !== 'clear' && sc !== 'partly') s.bow = undefined; s.sc = sc; s.ka = 1e-9; }
function sums(s) { var i, j, v; for (i = 0; i < KEYS.length; i++) { v = 1e-12; for (j = 0; j < 12; j++) v += NV[j][i] * s.wt[WX[j]]; P[KEYS[i]] = v; } }
function ground(s, sc, dt) { var i, q, v, t; for (i = 0; i < UPS.length; i++) { q = UPS[i]; v = s.g[q]; t = NUM[sc][q] || 0; if (s.ka > (q === 'lu' ? 2 : 4) || v > t && s.ka > 2) v = v < t ? Math.min(t, v + dt / UP[q]) : Math.max(t, v - dt / UP[q]); s.g[q] = P[q] = v; } }
function hues(s) {
  var i, j, q, a, b, t, z, m; CUR = []; for (j = 0; j < 8; j++) CUR.push([1e-7, 1e-7, 1e-7]); SK = [null, null, null];
  for (i = 0; i < 3; i++) { if (s.hw[i] < 0.001) continue; q = SK[i] = []; for (j = 0; j < 8; j++) { a = [1e-7, 1e-7, 1e-7]; q.push(a); for (z = 0; z < 12; z++) { t = s.wt[WX[z]]; if (t > 0.001) { b = LT[WX[z]][i][j]; a[0] += b[0] * t; a[1] += b[1] * t; a[2] += b[2] * t; } } m = CUR[j]; for (t = 0; t < 3; t++) m[t] += a[t] * s.hw[i]; } }
}
function state(k, s, o) {
  var sc = o.page && NUM[o.page] ? o.page : o.wx === 'cloudy' ? 'cloudy' : o.wx === 'rain' ? 'rain' : o.wx === 'snow' ? 'snow' : o.wx === 'storm' ? 'storm' : o.wind > 22 ? 'windy' : 'clear', n = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0, dt = k.dt, v = 1e-9;
  if (!s.wt) setup(s, sc, n); if (s.sc !== sc) turned(s, sc); if (s.hr !== n) { s.hr = n; s.kh = 1e-9; }
  s.ka += dt; s.kh += dt; ease_(s.wt, WX, sc, dt, 10); ease_(s.hw, HRS, n, dt, 12); HWT = s.hw; sums(s); ground(s, sc, dt);
  /* fair weather: when a cloud shadow lies on the valley the melt slackens, when it has passed the river swells and shines again */
  v = shadeAt(84, 52, s.dd * 0.5) * 0.6 + shadeAt(70, 56, s.dd * 0.5) * 0.4; if (s.first) s.cl = v + 1e-9; s.cl += (v - s.cl) * Math.min(1, dt / 2); P.cl = s.cl * s.wt.partly; P.lv -= 0.24 * P.cl; P.fo -= 0.35 * P.cl;
  s.gt += dt / (6.5 - 2 * Math.min(1, P.bl)); if (s.wp * 1.15 > 256) s.wp -= 256 / 1.15; v = dt * Math.max(5, 8 + 30 * P.lv - 9 * Math.max(clamp((P.sn - 0.4) * 1.7, 0, 1), P.sl * 0.7) + 14 * s.sura) * (1 - 0.6 * P.qt) * (1 - 0.3 * P.cl); for (var i = 0; i < 64; i++) { s.ph[i] += v * 0.55 * G.sp[i >= 16 && i < 56 ? i & 62 : i < 16 ? i & 62 : i]; if (s.ph[i] > 256) s.ph[i] -= 256; } s.wt2 += dt * 9; s.wp += v * 0.85; s.dd += dt * (1.2 + 8 * P.bl); s.sunx = 38 + 10 * Math.sin(k.t * 0.17 + 1.2); hues(s);
  P.dk = 1 - s.hw[0]; P.cold = Math.max(clamp((P.sn - 0.4) * 1.7, 0, 1), P.sl * 0.7); return sc;
}
/* a colour standing in light L (one value per hour, or a number) */
function lit(c, L, bo) { var r = [1e-7, 1e-7, 1e-7], i, j, m = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15, w, l, u, q; for (i = 0; i < 3; i++) { w = HWT[i]; if (w < 0.001) continue; l = typeof L === 'number' ? L : L[i]; q = i ? 0.74 : 0.97; for (j = 0; j < 3; j++) { u = c[j] * q + m * (1 - q); r[j] += w * u * (SK[i][3][j] * (1 - l) * (i ? bo || 1 : 1) + SK[i][4][j] * l) / 255; } } for (j = 0; j < 3; j++) r[j] = Math.min(255, r[j]); return r; }
function white(L, lean) { var c = lit([255, 255, 255], L), m = Math.max(c[0], c[1], c[2]), l = lean === undefined ? 0.6 : lean; return [m + (c[0] - m) * l, m + (c[1] - m) * l, m + (c[2] - m) * l]; }
function tint(c, l) { return lit(C(c), l || [0.9, 0.35, 0.55], 1.4); }
/* ---- sky ---- */
function skyRows() {
  var y, x, i = 0, f, A, B, r, g, b; for (y = 0; y < 28; y++) { f = Math.min(2, Math.floor(Math.min(y, 23) / 24 * 10) / 9 * 2) + 1e-9; if (f < 1) { A = CUR[0]; B = CUR[1]; } else { A = CUR[1]; B = CUR[2]; f -= 1; }
    r = A[0] + (B[0] - A[0]) * f; g = A[1] + (B[1] - A[1]) * f; b = A[2] + (B[2] - A[2]) * f; for (x = 0; x < W; x++, i += 3) { fb[i] = r; fb[i + 1] = g; fb[i + 2] = b; } }
}
function starry(sa) { var i, x, y; for (i = 0; i < 44; i++) { x = Math.floor(hsh(i * 3.3 + 2) * 128); y = Math.floor(hsh(i * 8.1 + 4) * 17); px(x, y, i % 5 ? '#d0e0ff' : '#ffe8d0', sa * (0.4 + 0.5 * hsh(i * 1.9)) * (x < 62 ? 0.6 : 1)); } }
function heaven(k, s) {
  var a, w = s.hw; skyRows();
  var open = s.mo * clamp(1 - P.oc * 1.3 - P.ms - P.fg - P.lc, 0, 1), sa = open * smooth01(w[2], 0.5, 1); if (sa > 0.02) starry(sa);
  var sy = -14 * w[0] + 20 * w[1] + 40 * w[2], my = 8 + 24 * (1 - smooth01(w[2], 0, 0.9)), su = P.su * s.mo;
  if (w[1] > 0.02) { puff(SUNX, 22, 38, SK[1][4], 0.6 * w[1] * (0.15 + 0.85 * su)); if (su > 0.4) { a = Math.min(1, w[1] * 12) * smooth01(su, 0.4, 0.8); puff(SUNX, sy, 12, '#fff4c8', 0.7 * a); disc(SUNX, Math.round(sy), 4, '#fff8dc', a); } }
  if (w[2] > 0.02 && su > 0.4) { a = smooth01(su, 0.4, 0.8) * smooth01(w[2], 0.1, 0.5); puff(MOONX, my, 14, SK[2][4], 0.45 * a); disc(MOONX, Math.round(my), 3, '#f4f6ea', a); px(MOONX - 1, Math.round(my) - 1, '#d0d6dc', a); px(MOONX + 1, Math.round(my) + 1, '#d8dce4', a); }
}
/* clouds laid out by hand, row by row: column:tone*length, 0 dark foot .. 4 lit */
function sprite(R) {
  var w = 0, h = R.length, o, x, y, g, L = R.map(function (r) { return r.split(' ').map(function (q) { q = q.split(/[:*]/).map(Number); w = Math.max(w, q[0] + q[2]); return q; }); }); o = { w: w, h: h, a: new Int8Array(w * h).fill(-1), e: new Float32Array(w * h) };
  L.forEach(function (l, y) { l.forEach(function (q) { for (var n = 0; n < q[2]; n++) o.a[y * w + q[0] + n] = q[1]; }); });
  function at(x, y) { return x >= 0 && x < w && y >= 0 && y < h && o.a[y * w + x] >= 0; }
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { for (g = 1; g < 7; g++) if (!at(x - g, y) || !at(x + g, y) || !at(x, y + g) || y - g >= 0 && !at(x, y - g)) break; o.e[y * w + x] = g + wnoise(x * 0.4, y * 0.4) * 3; } return o;
}
/* fair weather: a long low bank with one tower on its right, and a small wedge */
var CU1 = sprite(['25:4*4', '23:4*7 30:3*1', '22:4*6 28:3*4', '13:4*3 21:4*5 26:3*6 32:2*1', '11:4*7 20:4*4 24:3*5 29:4*4 33:2*1', '10:4*5 15:3*4 19:4*3 22:3*4 26:4*5 31:3*2 33:2*3', '4:4*4 8:3*2 10:4*3 13:3*5 18:3*6 24:3*5 29:2*4 33:3*3 36:2*3', '2:4*5 7:3*4 11:3*3 14:2*4 18:3*3 21:2*6 27:3*5 32:2*4 36:3*3 39:2*3', '1:3*5 6:2*6 12:3*4 16:2*7 23:2*7 30:2*6 36:2*7', '3:1*11 14:1*13 27:1*12', '8:1*7 19:1*14']);
var CU2 = sprite(['8:4*3', '6:4*5 11:3*2', '5:4*4 9:3*4 13:4*3', '2:4*3 5:3*5 10:3*3 13:3*4 17:2*2', '1:3*5 6:2*4 10:3*3 13:2*7', '3:1*8 11:1*7']);
function show(S, X, Y, cs, w, F) {
  var x, y, q, i, a, c, d, th = (1 - w) * 11; if (w < 0.01) return; X = Math.round(X); Y = Math.round(Y);
  for (y = 0; y < S.h; y++) for (x = 0; x < S.w; x++) { q = y * S.w + x; if (S.a[q] < 0 || X + x < 0 || X + x >= W || Y + y < 0) continue; a = clamp(S.e[q] - th, 0, 1); if (a <= 0) continue; c = cs[S.a[q]]; i = ((Y + y) * W + X + x) * 3; d = 0;
    if (F && F.a > 0.01) d = F.a * Math.exp(-((x - F.x) * (x - F.x) + (y - F.y) * (y - F.y) * 1.8) / 120) * (0.5 + 0.12 * S.a[q]);
    fb[i] += (c[0] + (255 - c[0]) * d - fb[i]) * a; fb[i + 1] += (c[1] + (246 - c[1]) * d - fb[i + 1]) * a; fb[i + 2] += (c[2] + (255 - c[2]) * d - fb[i + 2]) * a; }
}
function tones(n, a, b) { var o = []; for (var i = 0; i < n; i++) o.push(mix(CUR[6], CUR[7], a + (b - a) * i / (n - 1))); return o; }
/* the storm all worlds share: comes over the ridge from the left, leaves on the right; peaks and glacier stand in front of it */
var SFC = { id: 'snowmeltriver', x0: 0, x1: 128, y0: 0, y1: 27, top: 1, base: 17, free: [28, 80], light: -1, from: -1, size: 'wide' };
function skyline() { var o = [], x, y; for (x = 0; x < W; x++) { for (y = 4; y < 40 && !G.m[y * W + x]; y++); o.push(y + 1); } return o; }
function storm_(k, s) { if (!s.sf) { SFC.ground = SFC.ground || skyline(); s.sf = STORMF.make(SFC); s.mo = s.wt.lightning > 0.5 ? 1e-9 : 1; } STORMF.step(s.sf, s.wt.lightning, k.t); s.mo = clamp(s.mo + (s.sf.on ? -k.dt : k.dt) / 9, 0, 1); }
function overcast_(k, s) {
  var w = s.wt, x, y, i, v = 1e-9, a, f, cov, d = s.dd, c0 = CUR[6], c1 = CUR[7], q, o1, g = 0.5;
  q = 23 * w.rain + 41 * w.sleet + 9 * w.snow + 52 * w.downpour + 30 * w.hail; o1 = -d * 0.5; for (y = 0, i = 0; y < 25; y++) for (x = 0; x < W; x++, i += 3) { if (!(x & 1)) { v = sm_(G.st, x + o1, y * 0.8 + 30 + q); g = v > 0.5 - P.oc * 0.1 || P.oc > 0.5 ? sm_(G.st, x + o1 + 30, y * 0.8 + 32 + q) : 0.5; } a = clamp((v - 0.78 + P.oc * 0.55) * 4, 0, 1) * (1 - y / 33); if (a > 0) { f = clamp((g - 0.3) * 2.6 + y * 0.012, 0, 1); f = Math.floor(f * 5) / 5; cov = a * 0.88; fb[i] += (c0[0] + (c1[0] - c0[0]) * f - fb[i]) * cov; fb[i + 1] += (c0[1] + (c1[1] - c0[1]) * f - fb[i + 1]) * cov; fb[i + 2] += (c0[2] + (c1[2] - c0[2]) * f - fb[i + 2]) * cov; } }
}
function streamers(k, s) { var w = s.wt, x, y, i = 0, v, d = s.dd, c1 = CUR[7], c2 = mix(CUR[6], c1, 0.6); for (y = 0; y < 14; y++) for (x = 0; x < W; x++, i += 3) { v = sm_(G.nb, x * 0.8 - d * 0.55 + y * 2.6, y * 3 + 14) - 0.55 - (1 - w.windy) * 0.3 - Math.abs(y - 6) * 0.012 - HWT[2] * 0.3 * Math.exp(-((x - MOONX) * (x - MOONX) + (y - 8) * (y - 8) * 2) / 50); if (v > 0) bl3(i, v > 0.07 ? c1 : c2, Math.min(0.85, v * 14)); } }
/* storm: one heavy mass leaning in from the left, a low ragged slit of light over the valley */
function stormMass(k, s) {
  var x, y, v, a, f, d = s.dd, q = tones(6, 0, 1); for (x = 0; x < W; x++) { f = 24 - 9 * smooth01(x, 50, 74) + 8 * smooth01(x, 92, 124) + (sm_(G.nb, x * 2.3 - d * 0.6, 20) - 0.5) * 8 + (sm_(G.nb, x * 6 - d * 0.8, 40) - 0.5) * 3.4 - (1 - P.ms) * 34; for (y = 0; y < Math.min(27, f); y++) { v = clamp((f - y) / 1.8, 0, 1); a = clamp(0.62 + (sm_(G.nb, x * 1.5 - y * 1.7 - d * 0.7, y * 3.1 + 5 + x * 0.6) - 0.5) * 2.8 - (f - y) * 0.012 + (f - y < 2 ? 0.2 : 0), 0, 1); bl3((y * W + x) * 3, q[Math.floor(a * 5)], v * 0.97); } }
}
function lowCloud(k, s) {
  var x, y, v, f, d = s.dd, q = tones(4, 0.15, 1.05), g; for (y = 0; y < 26; y++) for (x = 0; x < W; x++) { f = 22 - 5 * smooth01(x, 60, 78) + 4 * smooth01(x, 88, 112) - (1 - P.lc) * 34; if (f - y + 8 <= 0) continue; g = sm_(G.nb, x * 1.5 + y * 1.2 - d * 1.2, y * 2.4 - x * 0.5 + 27) - 0.5; v = f - y + g * 13; if (v <= 0) continue; bl3((y * W + x) * 3, q[clamp(Math.floor((0.42 + g * 2.1 + (v < 3 ? 0.25 : 0)) * 4), 0, 3)], Math.min(0.94, v * 0.3)); }
}
function clouds(k, s) {
  var w = s.wt, d = s.dd, q; if (w.partly > 0.01) { q = tones(5, 0.1, 1); show(CU1, m1(62 + d * 0.8, 200) - 50, 3, q, smooth01(w.partly, 0, 1)); show(CU2, m1(150 + d * 0.8, 200) - 50, 7, q, smooth01(w.partly, 0, 1)); }
  if (s.sf.on) STORMF.draw(s.sf, fb, W, H, s.hw, [CUR[0], CUR[1], CUR[2]], null, null); if (P.oc > 0.02) overcast_(k, s); if (w.windy > 0.01) streamers(k, s); if (P.ms > 0.02) stormMass(k, s); if (P.lc > 0.02) lowCloud(k, s);
}
function bow_(cx, cy, R, w, a) { var x, y, d, cl = [[255, 96, 96], [255, 176, 80], [255, 238, 112], [112, 224, 128], [96, 184, 255], [160, 128, 240]]; if (a < 0.01) return; for (y = 2; y < 40; y++) for (x = 40; x < W; x++) { d = R - Math.sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)); if (d < 0 || d >= w || G.m[y * W + x] > 4) continue; bl3((y * W + x) * 3, cl[Math.floor(d / w * 6)], a * (G.m[y * W + x] ? 1 - smooth01(y, 22, 34) : 1)); } }
/* ---- land and river ---- */
var PA = [0, 1, 2].map(function () { return new Float32Array(NM * 15); }), PB = [0, 1, 2].map(function () { return new Float32Array(NM * 15); }), NN = new Uint8Array(NP);
var DTEAL = C('#245c80'), GLT = [0.04, 0.1, 0.2, 0.42, 0.66];
function pals() {
  var l_ = 1e-9, m, j, h, t, n, c, l, q, u, a, wet; function to(b, u) { for (var z = 0; z < 3; z++) c[z] += (b[z] - c[z]) * u; }
  for (m = 1; m < NM; m++) for (j = 0; j < 5; j++) { a = MT[m]; if (!a) continue; c = a.d[j].slice(); if (a.l) to(a.l[j], P.lu); if (a.y) to(a.y[j], P.dr); if (a.c) to(a.c[j], P.co); if (a.g) to(a.g[j], P.gr); if (a.m) { to(a.m[j], P.mu); if (m < 16) to([148 + j * 20, 178 + j * 16, 140 + j * 20], 2.2 * P.mu * (1 - P.mu)); } /* silt first turns it milky green */ l = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15; n = (m * 5 + j) * 3; wet = m > 13 && m < 17;
    for (h = 0; h < 3; h++) if (SK[h]) { q = h === 1 && wet ? 0.24 + 0.4 * P.mu : h ? 0.72 : 0.97; for (t = 0; t < 3; t++) { u = c[t] * q + l * (1 - q); PA[h][n + t] = u * SK[h][3][t] / 255; PB[h][n + t] = u * SK[h][4][t] / 255; if (wet && !h) { PA[0][n + t] += (u * 0.84 - PA[0][n + t]) * 0.8 * P.mu; PB[0][n + t] += (u * 0.98 - PB[0][n + t]) * 0.8 * P.mu; } if (wet && h) { PA[h][n + t] = PA[h][n + t] * 0.8 + u * (0.1 + (h === 1 ? 0.14 * P.ms : 0)); if (h === 1) { /* evening: the body stays dark blue-teal, only the smooth crests take the sky */ a = DTEAL[t] * 0.6 + SK[1][3][t] * 0.3; a *= m === 16 ? 1.25 : 0.86 + 0.09 * j; if (m === 16) a += (SK[1][5][t] - a) * (0.16 + 0.06 * j); PA[1][n + t] += (a - PA[1][n + t]) * (1 - 0.75 * P.mu); l_ = m === 16 ? 0.5 + 0.08 * j : GLT[j]; PB[1][n + t] += (a * (1 - l_) + SK[1][4][t] * l_ - PB[1][n + t]) * (1 - 0.75 * P.mu); } PB[h][n + t] = Math.min(255, PB[h][n + t] * (h === 1 ? 0.5 + 0.5 * (1 - P.mu) : 0.72) + SK[h][4][t] * ((h === 1 ? (0.34 - 0.07 * P.ms) * P.mu : 0.16) + (h === 1 ? P.mu : 1) * j * 0.05)); } } } }
}
function shadeAt(x, y, off) { return clamp((sm_(G.nb, x * 0.45 - y * 0.35 - off, y * 0.4 + 9) - 0.46) * 9, 0, 1); }
/* which paint every point of the land wears just now */
function wear() {
  var M = G.m, SH = G.sh, PD = G.pd, SN = G.sn, SL = G.sl, HA = G.ha, pd = P.pd, sn = P.sn, sl = P.sl * 0.62, ha = P.ha * 0.92, icy = P.sl > 0.3, x, y, i = 4 * W, m, n;
  for (y = 4; y < H; y++) for (x = 0; x < W; x++, i++) { m = M[i]; if (m === 0) { NN[i] = 0; continue; }
    if (PD[i] < pd) n = 60 + (icy && PD[i] > pd - 0.14 ? 4 : 1);
    else if (SN[i] < sn) n = 50 + (m === 4 && y < 63 && SN[i + W] >= sn && SN[i + W] < 2 ? 1 : SH[i] > 2 ? 4 : 2 + (SH[i] + 1 >> 1));
    else if (SL[i] < sl) n = 55 + (SH[i] > 3 ? 4 : 1 + SH[i]);
    else if (HA[i] < ha) n = 53 + (SH[i] > 2 ? 1 : 0);
    else n = m * 5 + SH[i];
    NN[i] = n; }
}
/* the river: every wet point looks up its lane, and the lane slides along at its own speed; foam gathers where stones and step break the flow */
function river(s) {
  var R = G.rv, FL = G.fl, LN = G.ln, TY_ = G.ty, FO = G.fo, W0 = G.w0, N = G.wn, WM = G.wm, PH = s.ph, lv = P.lv, fo = 0.3 + P.fo * 0.62, ice = P.cold * 0.05 + P.ic * 0.2, qt = P.qt,  slu = 1.1 - P.sl * 0.5, rough = 1 + P.fo * 0.55, mud = P.mu > 0.5, up = P.ms, deep = lv > 0.62 ? (lv - 0.62) * 0.2 : 0, hd = s.surf, ha = s.sura * (0.1 + 0.3 * Math.min(0.66, P.lv)), q, i, d, n, e, a, v, u, l, g, f, L = R.length, z, ut = s.wt2, sm = clamp(HWT[1] + HWT[2] * clamp(P.oc + P.lc + P.fg + P.ms + s.wt.lightning, 0, 1) + P.ms + qt, 0, 1), lim = 1.14, own = 0.5, GX = G.gx, GY = G.gy, GL = G.gl, gp = s.wp * 1.15, w;
  for (q = 0; q < L; q++) { i = R[q]; e = TY_[i]; g = 0;
    if (ha > 0.004) { z = e - hd; if (z < 3 && z > -22) g = z > 0 ? 1 - z / 3 : Math.exp(z * 0.17); if (LN[i] > 55) g *= 0.4; }
    d = lv + g * ha - FL[i]; if (d <= 0) { WM[i] = 0; if (d > -0.05 && NN[i] >= 25 && NN[i] < 35 && NN[i] % 5 > 0) NN[i]--; continue; } WM[i] = 1;
    l = LN[i]; u = e * 0.55 + 512 - PH[l]; a = Math.floor(u); u -= a; z = l < 56 ? l >> 1 : l; l = l * 11 & 63; z = z * 7 + 5 & 63; n = (N[(l << 8) + (a & 255)] * (1 - u) + N[(l << 8) + (a + 1 & 255)] * u) * own; a += 40; n += (N[(z << 8) + (a & 255)] * (1 - u) + N[(z << 8) + (a + 1 & 255)] * u) * (1 - own); n = 0.5 + (n - 0.5) * 1.3; l = z * 3 + 17 & 63; v = N[(l << 8) + (a * 2 & 255)] * (1 - u) + N[(l << 8) + (a * 2 + 2 & 255)] * u;
    if (d < ice && G.stn[i] < 0) { WM[i] = 0; z = d / ice + (sm_(G.nb, (i & 127) * 5, (i >> 7) * 9) - 0.5) * 0.5; NN[i] = z < 0.6 * P.ic ? 53 : z < 0.82 ? 64 : 62; continue; }
    f = v * 0.62 + n * 0.62 + FO[i] * fo * 0.7 + (d < 0.03 ? 0.14 : 0) - deep; if (sm > 0.01) { w = sm_(GL, GX[i] + 512 - gp, GY[i]); f += (0.5 + (w - 0.5) * 1.05 + FO[i] * Math.min(0.66, 0.08 + fo * 0.62) * (i < 6016 ? 0.4 : G.stn[i] >= 0 && d > 0.06 ? 0.35 : 1) - f) * sm; }
    f -= qt * 0.3; if (g > 0.02) { f += g * ha * (0.45 - 0.45 * sm); if (z > -1.4) f += ha * (1.4 - 0.4 * sm); else if (z < -3 && z > -6) f -= ha * 0.7; }
    if (up > 0.05) { z = (e + ut) / 13 + n * 0.3; z -= Math.floor(z); f -= up * (z < 0.5 ? 0.3 : 0.16); }
    if (f > lim) { NN[i] = 80 + (f > lim + 0.12 ? 4 : f > lim + 0.05 ? 3 : 2); continue; }
    if (v > slu) { NN[i] = v > slu + 0.06 ? 58 : 57; continue; }
    v = 0.44 + (n - 0.5) * rough * 1.25 + W0[i] + FO[i] * 0.12 + (v - 0.5) * 0.25; if (sm > 0.01) v += (0.3 + (w - 0.5) * (1.25 - 0.5 * qt) + W0[i] * 0.4 - v) * sm; if (qt > 0.7) v += (0.4 + (sm_(G.nb, (i & 127) * 5 + ut * 0.12, (i >> 7) * 11) - 0.5) * 1.3 - v) * (qt - 0.7) * 3.3; n = v < 0 ? 0 : v > 0.99 ? 4 : Math.floor(v * 5);
    NN[i] = (d < 0.07 && !mud ? 75 : 70) + n; }
}
function relight(A, B, L_, WL, q, dim, CS, first, wd) {
  var i, n, j = 4 * W * 3, L, K; for (i = 4 * W; i < NP; i++, j += 3) { n = NN[i]; if (n === 0) continue; L = (n > 69 && n < 85 ? WL[i] * wd : L_[i]) * dim; n *= 3; if (CS) L *= CS[i]; K = (1 - L) * q; L *= q; if (first) { fb[j] = A[n] * K + B[n] * L; fb[j + 1] = A[n + 1] * K + B[n + 1] * L; fb[j + 2] = A[n + 2] * K + B[n + 2] * L; } else { fb[j] += A[n] * K + B[n] * L; fb[j + 1] += A[n + 1] * K + B[n + 1] * L; fb[j + 2] += A[n + 2] * K + B[n + 2] * L; } }
}
var CSH = new Float32Array(NP);
function cloudShade(s) { var x, y, i = 4 * W, q = 0, L, g, off = s.dd * 0.5, sh = P.sh; for (y = 4; y < H; y++) for (x = 0; x < W; x++, i++) { if (!(x & 1)) q = shadeAt(x, y, off); L = (x - s.sunx - (y - 48) * 0.2) / 16; g = (y - 50) / 10; g = L * L + g * g; CSH[i] = 1 - sh * Math.min(0.95, q) * (g > 1.2 ? 1 : smooth01(g, 0.7, 1.2)) * 0.8; } }
function grass_(k, a) { var x, y, i, n, q; for (y = HY; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; n = NN[i]; if (n < 20 || n > 24) continue; q = gust(k, x * 1.6 + y); NN[i] = 20 + clamp(n - 20 + Math.floor(q * a * 2.4 - 0.2), 0, 4); } }
function land(k, s) {
  var h, one = true, a = P.bl * (1 - P.cold), cs = P.sh > 0.01 ? CSH : null; pals(); wear(); gapped(s); river(s); if (a > 0.1) grass_(k, a); if (cs) cloudShade(s);
  for (h = 0; h < 3; h++) if (s.hw[h] > 0.001) { relight(PA[h], PB[h], G.L[h], G.wl[h], s.hw[h], h ? 1 : 1 - P.ld, cs, one, (h ? 0.6 + 0.42 * P.su + 0.4 * P.mu : 0.8 + 0.27 * P.su) * (1 - 0.3 * P.cl)); one = false; }
}
/* colours of the moving water things: 0 dark trough .. 4 white lip, in the light of the open river */
function wcol(j, x, y) { var i = clamp(Math.round(y), HY, 63) * W + clamp(Math.round(x), 0, 127), n = (j === 4 ? 84 : j === 3 ? 82 : j === 5 ? 74 : 70 + j) * 3, h, r = [1e-7, 1e-7, 1e-7], t, l; for (h = 0; h < 3; h++) if (HWT[h] > 0.001) { l = G.wl[h][i] * (h ? 1 : 1 - P.ld); for (t = 0; t < 3; t++) r[t] += HWT[h] * (PA[h][n + t] * (1 - l) + PB[h][n + t] * l); } return r; }
/* standing waves below the step and the stones: they keep their place while the water runs through them. x, foot, half width, height */
var WV = [[87, 54.6, 5, 1.5], [86, 58.4, 6, 2], [84, 63, 7.5, 2.4], [110, 56.5, 3.6, 1.1], [75.6, 59, 4.6, 1.5], [94, 47.4, 3, 0.7], [84, 44, 2.6, 0.7]];
function waves(k, s) {
  var n, q, i, w, A, h, y0, j, x, t = k.t, v, c0, c1, c2, c3, a, b, sl = 1 + 0.5 * P.bl; for (n = 0; n < WV.length; n++) { q = WV[n]; A = q[3] * clamp((P.lv - 0.3) * 3.2 + P.bl * 0.4, 0, 2.1) * (1 - 0.8 * P.qt) * (1 - clamp(HWT[1] + HWT[2] * clamp(P.oc + P.lc + P.fg, 0, 1) + P.ms, 0, 1)); if (A < 0.35) continue; c0 = wcol(0, q[0], q[1]); c1 = wcol(1, q[0], q[1]); c2 = wcol(5, q[0], q[1]); c3 = wcol(4, q[0], q[1]);
    A *= 0.86 + 0.14 * Math.sin(t * 2.3 + n * 1.9); w = q[2] * (0.8 + 0.3 * P.lv);
    for (i = -Math.ceil(w); i <= w; i++) { b = i / w; a = 1 - b * b; if (a <= 0) continue; x = Math.round(q[0] + i); v = sm_(G.nb, i * 15 + n * 50, t * 7); h = A * (b < -0.25 ? (b + 1) / 0.75 : (1 - b) / 1.25) * (0.95 + v * 0.45) * 1.35; y0 = q[1] + Math.round(b * (n & 1 ? 0.9 : -0.9)); if (x < 0 || x >= W || y0 > 64) continue; j = Math.round(h); if (j < 1) continue;
      if (!G.wm[(Math.min(63, y0) | 0) * W + x] || G.m[(Math.min(63, y0 - j) | 0) * W + x] === 6 && !G.wm[(Math.min(63, y0 - j) | 0) * W + x]) continue; px(x, y0 + 1, c0, 0.8 * Math.min(1, h)); for (var g = 0; g < j; g++) px(x, y0 - g, g > j - 2 ? (v > 0.3 || j > 2 ? c3 : c2) : g > j - 3 ? c2 : g > 0 ? c1 : c0, 0.95); if (j > 2 && v > 0.56) px(x + 1, y0 - j, c3, 0.9); } }
}
/* the gale drives rollers up the river against the current: a dark steep front, a torn white lip, foam trailing off behind */
function rollers(k) {
  var n, u, y, sc, w, h, i, b, x, v, g, j, y0, c0, c1, c2, c3, p, cx; if (P.ms < 0.05) return;
  for (n = 0; n < 2; n++) { u = m1(k.t * 0.13 + n / 2, 1); y = 66 - 13 * u; sc = scale_(Math.min(63, y)); cx = way(n ? 2 : 1, Math.min(63, y)) - 3 * sc; w = (n ? 11 : 14) * sc; h = 7.6 * sc * Math.min(1, u * 6, (1 - u) * 4) * P.ms; if (h < 0.8) continue; c0 = wcol(0, cx, y); c1 = wcol(1, cx, y); c2 = wcol(3, cx, y); c3 = mix(wcol(4, cx, y), '#ffffff', 0.35 - 0.2 * P.dk);
    for (i = -Math.ceil(w); i <= w; i++) { b = i / w; v = sm_(G.nb, i * 3 + n * 60, k.t * 2.5); g = h * (b < -0.55 ? Math.max(0, (b + 1) / 0.45) : Math.pow((1 - b) / 1.55, 1.7)) * (0.85 + v * 0.3); j = Math.round(g); if (j < 1) continue; x = Math.round(cx + i); y0 = Math.round(y - b * 3.4 * sc); if (x < 0 || x >= W || y0 > 66) continue; p = Math.min(63, y0) * W + x; if (!G.wm[p] || G.stn[p] >= 0) continue;
      for (var q = 0; q < j; q++) { px(x, y0 - q, q >= j - 2 ? c3 : q === j - 3 ? c2 : c1); } if (b < -0.2 && v > 0.5 && (i & 3) < 2) px(x + 2, y0 - j - 1, c3, 0.85); } }
}
/* what each weather does to the water itself */
function wet(x, y) { x = Math.floor(x); y = Math.floor(y); return x >= 0 && x < W && y > 35 && y < H && G.wm[y * W + x] ? 1 : 0; }
/* sun and moon break into sparks on the swift water */
function sparkle(k, s) { var a = (s.wt.clear + s.wt.partly * (1 - s.cl) * 0.9 + s.wt.windy * 0.5) * P.su, n, u, c, i, h, R = G.rv, b, N = 60; if (a < 0.05) return; b = mix(wcol(4, 84, 54), '#ffffff', 0.75 - 0.25 * HWT[1]); for (n = 0; n < N; n++) { h = hsh(n * 3.7); if (h > a) continue; u = k.t * (0.9 + 0.5 * h) + h * 17; c = Math.floor(u); u -= c; i = R[Math.floor(hsh(n * 5.3 + (c % 97) * 1.9) * R.length)]; if (!G.wm[i] || G.br[i]) continue; h = HWT[0] + (1 - HWT[0]) * clamp((HWT[1] * G.wl[1][i] + HWT[2] * G.wl[2][i]) / (1 - HWT[0] + 1e-9) * 2.2 - 0.7, 0, 1); u = Math.sin(u * PI) * h * 1.3; if (u < 0.15) continue; bl3(i * 3, b, Math.min(1, u)); if (u > 0.9 && (i & 127) < 127) bl3(i * 3 + 3, b, 0.7); } }
/* the wind tears the crests off and carries them away to the right in long flat veils */
var TORN = [[70, 47], [78, 44], [86, 47], [94, 48], [60, 53], [76, 53], [85, 54], [66, 57], [79, 58], [87, 60], [57, 58], [104, 54], [72, 62]];
function torn(k, s) { var a = clamp(s.wt.windy + s.wt.storm * 0.3, 0, 1), n, j, i, u, q, g, x, y, c, d; if (a < 0.05) return; c = mix(mix(wcol(4, 82, 50), '#ffffff', 0.45 * (1 - HWT[1])), CUR[5], 0.45 * HWT[1]); for (n = 0; n < TORN.length; n++) { q = TORN[n]; if (!wet(q[0], q[1])) continue; g = a * (0.45 + 0.55 * gust(k, q[0])); if (g < 0.15) continue; d = 11 + 12 * hsh(n * 5.1); y = q[1] - 1; for (j = 0; j < d * g; j++) { u = j / d; x = sm_(G.nb, j * 5 - k.t * 62 + n * 37, n * 9) - 0.3 - u * 0.34; if (x < 0) continue; i = y - (1.2 + 1.3 * hsh(n)) * scale_(y) * Math.sin(Math.min(1, u * 1.7) * PI / 2) + (sm_(G.nb, j * 4 - k.t * 50, n * 5) - 0.5) * 1.2; px(q[0] + j, i, c, Math.min(0.95 - 0.3 * HWT[1], x * 8)); if (x > 0.2 && u < 0.4) px(q[0] + j, i + 1, c, 0.7); } } }
/* fog: the cold river steams, slow wisps lean over and thin out */
function steam(k, s) { var a = s.wt.fog, n, u, q, x, y, i, j, c, r, d, h; if (a < 0.03) return; c = mix(CUR[5], '#ffffff', 0.55 - 0.3 * P.dk); for (n = 0; n < STM.length; n++) { u = m1(k.t * 0.075 + n * 0.382, 1); q = STM[n]; if (!wet(q[0], q[1])) continue; r = (5 + 9 * u) * (0.45 + scale_(q[1]) * 0.6); y = q[1] - 2 - 12 * u; x = q[0] + 7 * u; d = a * Math.min(1, u * 4) * (1 - u) * 1.1; for (j = -4; j <= 4; j++) for (i = -Math.ceil(r); i <= r; i++) { h = 1 - i * i / (r * r) - Math.abs(j + i * 0.22 + Math.sin(i * 0.5 + n * 2 + k.t * 0.5) * 0.9) / (1.4 + 1.6 * u) + (sm_(G.nb, (x + i) * 4 + n * 30, (y + j) * 6 - k.t * 3) - 0.5) * 1.1; if (h > 0) px(x + i, y + j, c, d * Math.min(1, h * 1.5)); } } }
var STM = [[82, 42], [86, 53], [60, 54], [80, 61], [88, 47], [70, 51], [112, 52], [84, 57], [66, 61]];
/* hail: the stones float, white, in loose rafts, and heap up in the slack behind the boulders */
var HEAP = [[73, 50.4, 5.4, 2.2], [100, 61.8, 9, 2], [65, 59.8, 4.4, 1.9], [96, 44.8, 3.4, 1.5], [54, 54.6, 6.6, 2.4]];
function hailraft(k, s) { var a = P.ha * clamp(1.3 - P.mu, 0, 1), n, i, j, q, x, y, h, c, d, D, sc, w, u, v; if (a < 0.04) return; c = mix(white([1, 0.8, 1], 0.35), '#ffffff', 0.25); d = mix(c, wcol(1, 82, 54), 0.4);
  for (n = 0; n < HEAP.length; n++) { q = HEAP[n]; for (j = -3; j <= 3; j++) for (i = -10; i <= 10; i++) { x = Math.round(q[0] + i); y = Math.round(q[1] + j); h = i * i / (q[2] * q[2]) + j * j / (q[3] * q[3]) + (hsh(x * 7.1 + y * 13.7) - 0.5) * 0.9; if (h < a * 1.05 && wet(x, y)) px(x, y, hsh(x * 3.3 + y * 5.9) > 0.32 ? c : d); } }
  D = s.hr_ || (s.hr_ = [0, 1, 2, 3, 4, 5, 6, 7].map(function (i) { return { y: 38.001 + i * 3.6, w: (i * 2) % 5, n: i }; })); for (n = 0; n < 8; n++) { q = D[n]; sc = scale_(q.y); q.y += k.dt * (3 + 9 * P.lv) * sc; if (q.y > 68) { q.y = 37; q.w = (q.w + 1) % 5; } if (n / 8 > a) continue; w = way(q.w, Math.min(64, q.y)); for (j = -3; j <= 3; j++) for (i = -8; i <= 8; i++) { h = hsh(i * 3.7 + j * 9.1 + n * 11); u = i / (7.5 * sc); v = j / (2.6 * sc) + Math.sin(i * 0.5 + n + k.t * 0.5) * 0.25; if (u * u + v * v + h * 0.7 > 1.15) continue; x = w + i + (n % 3 - 1) * 3 * sc; y = q.y + j; if (wet(x, y)) px(x, y, h > 0.42 ? d : c); } } }
/* sleet: thin plates of ice, turning as they go: pale face, white rim on the near side, dark water line under it */
function plates(k, s) { var a = P.sl, n, q, D, sc, x, y, i, j, r, c, d, e, g, u, v, an; if (a < 0.05) return; c = lit(C('#d4ecf4'), [0.95, 0.6, 0.85]); d = lit(C('#ffffff'), [1, 0.9, 1]); e = lit(C('#7cacc8'), [0.8, 0.3, 0.45]); D = s.pl_ || (s.pl_ = [0, 1, 2, 3, 4, 5].map(function (i) { return { y: 40.001 + i * 4.9, w: (i * 3 + 1) % 5, n: i }; })); D.sort(function (a, b) { return a.y - b.y; });
  for (n = 0; n < 6; n++) { q = D[n]; sc = scale_(q.y); q.y += k.dt * (2.4 + 8 * P.lv) * sc; if (q.y > 69) { q.y = 37; q.w = (q.w + 2) % 5; } if (q.n / 6 > a * 1.1) continue; x = way(q.w, Math.min(64, q.y)) + [-13, 5, -4, 9, -18, 1][q.n] * sc; y = q.y; r = (4.4 + 1.8 * hsh(q.n * 3)) * sc; an = k.t * (q.n & 1 ? 0.4 : -0.32) + q.n; for (j = -Math.ceil(r); j <= Math.ceil(r); j++) for (i = -Math.ceil(r * 1.2); i <= Math.ceil(r * 1.2); i++) { u = (i * Math.cos(an) + j * 1.9 * Math.sin(an)) / r; v = (-i * Math.sin(an) + j * 1.9 * Math.cos(an)) / r; g = Math.max(Math.abs(u), Math.abs(u * 0.5 + v * 0.95), Math.abs(u * 0.5 - v * 0.7)); if (g < 1 && wet(x + i, y + j)) { px(x + i, y + j, g > 0.72 ? d : c); if (j > 0 && g > 0.6 && wet(x + i, y + j + 1)) px(x + i, y + j + 1, e, 0.9); } } } }
/* the far lightning stands in the still pools */
function mirrored(k, s, f) { var i, n, R = G.rv, x, a, c = [244, 232, 255], g = f * (0.12 + 0.73 * P.qt * (1 - smooth01(P.lv, 0.2, 0.42))); if (g < 0.02) return; for (n = 0; n < R.length; n++) { i = R[n]; if (!G.wm[i]) continue; x = i & 127; a = Math.exp(-Math.pow((x - 40 - s.sf.fx * 0.5) / 26, 2)); bl3(i * 3, c, g * (0.35 + 0.65 * a) * (0.55 + 0.6 * sm_(G.nb, x * 5, (i >> 7) * 11))); } }
/* spray thrown off the stones and the step when the river is high or the wind tears the crests: short uneven darts */
var SP = [[92, 53, -1], [98, 51, 0.4], [69, 45, -1], [76, 45, 0.6], [97, 47, -0.4], [62, 56, -1], [108, 56, 1], [66, 49, -0.6]];
function spray(k, s) { var a = clamp((P.lv - 0.52) * 2.4, 0, 1) * (1 - P.qt) + P.bl * 0.55, n, j, u, q, x, y, c, h, w; if (a < 0.1) return; c = mix(wcol(4, 82, 50), wcol(5, 82, 50), 0.7 * HWT[1]); for (n = 0; n < SP.length; n++) for (j = 0; j < 5; j++) { h = hsh(n * 7.3 + j * 3.1); if (h > a) continue; u = m1(k.t * (0.75 + 0.3 * h) + h * 9 + j * 0.21, 1); q = SP[n]; w = 4 + 5 * hsh(n + j * 5.7); x = q[0] + (q[2] * 3 + (j - 2) * 1.5) * u + P.bl * 13 * u * u; y = q[1] - (4 * w * u * (1 - u)) * (0.5 + 0.35 * a); px(x, y, c, 0.95 * (1 - u * 0.6)); if (u < 0.6) px(x - q[2] * 0.7, y + 1, c, 0.7); } }
function puffs_(i, j, a, c) { fb[j] += (c[0] - fb[j]) * a; fb[j + 1] += (c[1] - fb[j + 1]) * a; fb[j + 2] += (c[2] - fb[j + 2]) * a; }
function haze(c) { var i, j, a, h = P.hz * 0.75; for (i = 0, j = 0; i < NP; i++, j += 3) { a = Math.floor(h * G.z[i] * 16) / 16; if (a > 0.02) puffs_(i, j, a, c); } }
function fogs(c, t) { var i = 0, j = 0, x, y, a, nz = 1e-9, zz = P.fg * 1.42 + P.hz * 0.75, f = P.fg, z = G.z, nb = G.nb, st = G.st, wm = G.wm; for (y = 0; y < H; y++) for (x = 0; x < W; x++, i++, j += 3) { if (!z[i]) continue; if (!(x & 1)) nz = f * (-0.1 - 0.17 * HWT[2] - 0.12 * HWT[1] + 0.62 * (sm_(nb, x - t * 1.3, y * 0.6 + 20) - 0.5) + 0.34 * (sm_(st, x - t * 2, y * 1.3) - 0.5)); a = Math.floor(Math.min(0.93, z[i] * zz + nz + (wm[i] && y > 34 ? f * 0.07 : 0)) * 16) / 16; if (a > 0.02) puffs_(i, j, a, c); } }
function fogc(x, y, z, t) { return clamp(P.fg * (z * 1.42 - 0.1 + 0.62 * (sm_(G.nb, x - t * 1.3, y * 0.6 + 20) - 0.5)) + P.hz * z * 0.75, 0, 0.93); }
function mist(k) { if (P.fg > 0.01) fogs(CUR[5], k.t); else if (P.hz > 0.01) haze(CUR[5]); }
/* meltwater: drips from the lip of the cave, one thread only (pairs of dots look like eyes); icicles instead when it is cold */
var DRP = [[74, 30, 7], [77, 28, 9], [82, 28, 9], [86, 31, 6]];
function drips(k, s) { var i, q, u, y, c = white([0.95, 0.6, 0.85]), w = clamp(1 - P.cold * 1.2, 0, 1), d = lit(MT[12].d[2], [0.95, 0.4, 0.8]), n, r = 0.45 + 0.5 * P.su * HWT[0] + 0.4 * P.rn; for (i = 0; i < DRP.length; i++) { q = DRP[i]; n = Math.round(P.cold * (2 + 2.4 * hsh(i * 3))); for (y = 0; y < n; y++) px(q[0], q[1] + y, y < n - 1 ? c : d); if (i === 3 && w > 0.2) { u = m1(k.t * r * (0.8 + 0.4 * hsh(i)) + hsh(i * 5), 1); if (u > 0.35) { u = (u - 0.35) / 0.65; y = q[1] + u * u * q[2]; px(q[0], y, c, w); px(q[0], y - 1, c, 0.8 * w); if (u > 0.4) px(q[0], y - 2, c, 0.5 * w); } else px(q[0], q[1], c, w * u * 2); } } }
/* light that has passed through the ice: the cave is blue from inside; by night it glows faintly, a flash lights it up */
function caveglow(k, f) { var i, q, a = 0.16 * HWT[0] * P.su + 0.2 * HWT[1] + (0.32 + 0.05 * Math.sin(k.t * 0.8)) * HWT[2] + f * 0.8, v, j, c = [70, 170, 255]; if (P.fg > 0) a *= 1 - 0.5 * P.fg; for (i = 0; i < G.cv.length; i++) { q = G.cv[i]; v = Math.min(0.72, a * (0.3 + 0.7 * q[1])); j = q[0] * 3; if (NN[q[0]] > 69 && NN[q[0]] < 85) v *= 0.5; fb[j] += (c[0] - fb[j]) * v; fb[j + 1] += (c[1] - fb[j + 1]) * v; fb[j + 2] += (c[2] - fb[j + 2]) * v; } }
/* ---- larches in their first green: airy, drooping, no two whorls alike ---- */
var LAR = [[3, 42.5, 24, 5.4, 1], [11, 38, 19, 4.2, 2], [17, 35, 12, 3, 3], [34, 39, 21, 4.8, 5], [42, 35, 13, 3.4, 7], [47, 34, 9, 2.6, 9], [122, 40, 25, 5.4, 11], [111, 35.4, 14, 3.4, 13]].map(function (q) { var r = [], j, u; for (j = 0; j < q[2]; j++) { u = j / q[2]; var a = (1 - u * 0.96) * q[3] * (0.72 + 0.62 * hsh(q[4] * 13 + (j >> 1) * 3.3)), b = (1 - u * 0.96) * q[3] * (0.72 + 0.62 * hsh(q[4] * 29 + (j + 1 >> 1) * 5.1)); if (j < 3) a = b = 0; else if (hsh(q[4] * 7 + j) > 0.8) { a *= 0.4; b *= 0.55; } r.push([Math.round(a), Math.round(b)]); } return { x: q[0], y: q[1], h: q[2], n: q[4], r: r, z: q[1] < 35.5 ? 0.6 : 0.5 }; });
function larches(k) {
  var c, f, i, j, b, u, dx, e, L, x, y, base = [0, 1, 2, 3].map(function (i) { return mix(['#4c9c60', '#74b85c', '#98d060', '#c4e884'][i], ['#a89858', '#bcac60', '#d0c070', '#e4d890'][i], P.dr * 0.35); }), snowy = Math.max(clamp((P.sn - 0.4) * 1.7, 0, 1), P.sl * 0.45, P.ha * 0.3);
  LAR.forEach(function (T) {
    f = P.fg * (T.z * 1.35 - 0.05) + P.hz * 0.4; c = [mix(lit(base[0], [0.7, 0.05, 0.12]), CUR[5], f), mix(lit(base[1], [0.85, 0.1, 0.2]), CUR[5], f), mix(lit(base[2], [0.9, 0.25, 0.45]), CUR[5], f), mix(lit(base[3], [1, 0.85, 0.85]), CUR[5], f), mix(lit(MT[10].d[4], [0.9, 0.5, 0.75]), CUR[5], f), mix(lit(C('#94707c'), [0.7, 0.25, 0.35]), CUR[5], f)];
    b = P.bl * (0.25 + 0.75 * gust(k, T.x)) * 5 + Math.sin(k.t * (1 + P.bl * 1.4) + T.n) * (0.22 + P.bl * 0.6);
    for (j = 0; j < T.h; j++) { u = j / T.h; dx = Math.round(b * Math.pow(u, 1.7)); e = T.r[j]; if (j < 3 || (j & 3) === 1 && u < 0.6) px(T.x + dx, T.y - j, c[5]); if (j < 3) continue; for (i = -e[0]; i <= e[1]; i++) { if (i === 0 && (j & 3) === 1 && u < 0.6) continue; x = T.x + i + dx; y = T.y - j + (Math.abs(i) > 1 && (i === -e[0] || i === e[1]) ? 1 : 0); L = i === (T.x < SUNX ? e[1] : -e[0]) ? 3 : i < 0 ? 2 : i > e[1] * 0.4 ? 0 : 1; if ((j & 1) === 0 && L > 0) L--; if (snowy > 0.05 && ((i === -e[0] || i === e[1]) && hsh(i * 5.1 + T.n * 31 + j * 7.7) > 1.02 - snowy * 0.75 || snowy > 0.6 && j === T.h - 1)) L = 4; px(x, y, c[L]); } }
  });
}
/* early flowers: crocuses in the grass, gentians nearer the water; they shut when it is cold, wet or dark */
var FLW = (function () { var o = [], i, x, y; for (i = 0; i < 90; i++) { x = Math.floor(3 + hsh(i * 3.7) * 50); y = Math.floor(53 + hsh(i * 9.1) * 10); if (i > 58) { x = Math.floor(109 + hsh(i * 3.7) * 18); y = Math.floor(44 + hsh(i * 9.1) * 14); } o.push({ x: x, y: y, k: x > 44 && x < 60 || x > 108 && i % 2 ? 1 : i % 3 === 0 ? 2 : 0, h: hsh(i * 1.7) }); } return o; })().filter(function (f, i, A) { for (var j = 0; j < i; j++) if (Math.abs(A[j].x - f.x) < 5 && Math.abs(A[j].y - f.y) < 3) return false; return true; }).sort(function (a, b) { return a.y - b.y; });
function flowers(k, s) {
  var op = clamp(1.1 - P.rn * 1.4 - P.cold * 1.5 - P.ha - s.hw[2] * 1.2 - P.fg * 0.4 - P.oc * 0.3, 0, 1), c = [tint('#a470f0'), tint('#3c64f0'), tint('#fff4ff')], d = [tint('#7c4cc8'), tint('#2844b8'), tint('#c8a8ec')], g = tint('#4c9c58'), i, f, n, b, x, y, up; for (i = 0; i < FLW.length; i++) { f = FLW[i]; n = f.y * W + f.x; if (G.m[n] !== 4 || G.fl[n] < P.lv + 0.12) continue; up = 3 - Math.floor(clamp((Math.max(P.sn - 0.35, P.sl * 0.35) - f.h * 0.2) * 5, 0, 3)); if (up < 1 || G.sn[n] < P.sn + 0.02) continue; b = Math.round(P.bl * gust(k, f.x) * 1.4); x = f.x; y = f.y + 3 - up;
    if (f.x < 46 && f.y < 57 && f.y > 52 && f.h > 0.6) continue; px(x, y, g); if (up > 1) px(x + (b >> 1), y - 1, d[f.k]); if (up > 2) { if (op > f.h * 0.6 + 0.1) { px(x - 1 + b, y - 2, c[f.k]); px(x + b, y - 1, d[f.k]); px(x + 1 + b, y - 2, c[f.k]); if (f.k !== 1) px(x + b, y - 2, tint('#ffb840')); } else px(x + b, y - 2, c[f.k]); } }
}
/* ---- things the river carries: pieces of ice from the glacier ---- */
function sc_(y) { return scale_(y); }
function way(w, y) { var o = G.way[w], a = clamp(y - 36, 0, 28.99), i = Math.floor(a); i = o[i] + (o[i + 1] - o[i]) * (a - i); return i + (pl(DEEP, clamp(y, 34, 64)) - i) * (1 - smooth01(P.lv - P.ic * 0.22, 0.12, 0.5)) * 0.85; }
function floeAt(x, y, w, h, tilt, n, dirt, calm) {
  var a, i, c = lit(C(dirt ? '#d4c8c0' : '#ffffff'), [0.97, 0.75, 0.9]), d = lit(C(dirt ? '#a09498' : '#8cc8ec'), [0.95, 0.35, 0.55]), e = wcol(4, x, y), t; x = Math.round(x); y = Math.round(y);
  for (i = -w; i <= w; i++) { t = h - (Math.abs(i) > w - 1 ? 1 : 0) - (hsh(n * 3 + i) > 0.7 && w > 1 ? 1 : 0); a = Math.round(i * tilt); for (var g = 0; g < t; g++) px(x + i, y - g + a, g === t - 1 || i < -w * 0.3 ? c : d); if (t < 1) px(x + i, y + a, c); }
  if (calm) return; px(x - w - 1, y + 1, e, 0.8); px(x + w + 1, y + 1, e, 0.8); if (w > 1) px(x, y + 1, e, 0.6);
}
function drift(k, s) {
  var D = s.dr || (s.dr = [0, 1, 2, 3, 4, 5].map(function (i) { return { y: 38.001 + i * 4.7, w: (i * 3) % 5, z: 0.8 + hsh(i * 7) * 0.5 }; })), i, q, x, sc, j, w, v, a, up = Math.min(1, P.lv * 0.8 + 0.2);
  for (i = 0; i < 6; i++) { q = D[i]; sc = sc_(q.y); v = (7 + 12 * P.lv - 5 * P.cold) * Math.pow(sc, 1.25) * (q.w === 0 || q.w === 4 ? 0.75 : 1); if (Math.abs(q.y - 47.5) < 2) v *= 1.8; if (s.sura > 0.1 && Math.abs(q.y - s.sury) < 4) v *= 1.5; q.y += k.dt * v; if (q.y > 68) { q.y = 36.5; q.w = (q.w + 2 + (i & 1)) % 5; q.z = 0.75 + hsh(i * 3 + Math.floor(k.t)) * 0.55; } x = way(q.w, Math.min(64, q.y)); if (P.qt > 0.2 && !wet(x, Math.min(63, q.y)) || i / 6 >= 1.3 - 1.4 * P.qt - 0.6 * P.sl) continue; j = q.y + Math.sin(k.t * 3 + i * 1.7) * 0.8 * sc; if (Math.abs(q.y - 48) < 1.5) j += 0.6;
    w = Math.round(3 * sc * q.z); floeAt(x, j, w, w > 1 ? 2 : 1, Math.sin(k.t * 1.8 + i) * 0.22, i * 5, P.mu > 0.5); }
  /* a few small pieces circle in the slack bay */
  for (i = 0; i < 3; i++) { a = k.t * 0.32 + i * 2.2; x = 55.5 + Math.cos(a) * (5.4 - i * 0.7); j = 55.4 + Math.sin(a) * (2 - i * 0.3); if (!G.wm[Math.round(j) * W + Math.round(x)]) continue; floeAt(x, j, i === 1 ? 2 : 1, i === 1 ? 2 : 1, 0, 40 + i, P.mu > 0.5, true); }
}
/* ---- larger events, one after the other: each has a cause in the weather and runs to its end once begun ---- */
var EVS = {
  clear: ['calve', 'fall', 'aval'], partly: ['fall', 'calve', 'aval'], windy: ['aval', 'calve'], cloudy: ['calve', 'fall'], fog: ['calve', 'fall'], rain: ['trunk', 'calve', 'fall'], downpour: ['trunk', 'calve', 'trunk'],
  hail: ['calve', 'aval'], sleet: ['slip', 'aval', 'calve'], snow: ['slip', 'aval'], lightning: ['aval', 'fall'], storm: ['trunk', 'calve']
}, LEN = { calve: 11, fall: 7, aval: 15, trunk: 11, slip: 7, mend: 7 };
function events(k, s) {
  var e = s.e || (s.e = { n: '', t: 1e-9, w: 2.501, i: 0 }), L = EVS[s.sc], dt = k.dt; if (e.sc !== s.sc) { e.sc = s.sc; e.i = 0; }
  if (e.n) { e.t += dt; if (e.t > LEN[e.n]) { e.n = ''; e.w = 4.001; } }
  else { e.w -= dt; if (e.w < 0) { if (s.br > 0.9 && s.brt > 16) { e.n = 'mend'; } else { e.n = L[e.i % L.length]; e.i++; if (e.n === 'fall' && s.br > 0.1) e.n = 'calve'; } e.t = 1e-9; } }
  /* the block hits the water at 1.1 s and sends a wave down the river */
  s.sura = 1e-9; s.sury = 0; if (e.n === 'calve' && e.t > 1.05) { s.surf = (e.t - 1.05) * (11 + 5 * P.lv) - 1; s.sura = smooth01(e.t, 1.05, 1.5) * (1 - smooth01(e.t, 8.5, 10.8)); s.sury = 37 + 27 * clamp((e.t - 1.05) / 6, 0, 1); }
  if (e.n === 'fall') { s.br = smooth01(e.t, 0.6, 1.2); s.brt = 1e-9; } else if (e.n === 'mend') s.br = 1 - smooth01(e.t, 2.4, 5.5); else if (s.br > 0.5) s.brt += dt;
}
/* the open gap in the snow bridge: bank and brook show where the snow has gone */
function gapped(s) { var i, q, h = s.br * 1.35 - 0.12, mend = s.e.n === 'mend'; if (s.br < 0.01) return; for (i = 0; i < G.gap.length; i++) { q = G.gap[i]; if ((mend ? 1.15 - q[1] : q[1]) > h && !(mend && q[1] < 1 && s.br > 0.98)) continue; if (mend ? s.br * 1.2 - 0.1 < 1 - q[1] && s.br < 0.98 : false) continue; if (q[1] > 1) continue; NN[q[0]] = q[2] === 2 ? 71 : q[2] === 1 ? (P.sn > 0.8 ? 52 : 25 + (q[0] * 7 % 5 > 2 ? 1 : 2)) : P.sn > 0.6 ? 53 : P.sl > 0.5 ? 58 : 22; } }
function block(x, y, w, h, n) { var c = lit(MT[10].d[4], [0.97, 0.6, 0.92]), d = lit(C('#8cb8e8'), [0.95, 0.3, 0.5]), i, j; for (j = 0; j < h; j++) for (i = 0; i < w; i++) { if ((j === 0 || j === h - 1) && (i === 0 || i === w - 1) && hsh(n + i + j * 3) > 0.35) continue; px(x + i, y - j, j > h - 2 || i < w * 0.35 ? c : d); } }
function splash(x, y, u, R, n) { var j, a, c, X, Y, h; if (u <= 0 || u >= 1) return; c = wcol(4, x, y); for (j = 0; j < n; j++) { h = hsh(j * 5.3 + x); a = (j / (n - 1) * 2 - 1); X = x + a * R * (0.35 + u) + (h - 0.5) * 2; Y = y - R * (1.5 - Math.abs(a) * 0.7) * (0.6 + 0.6 * h) * 4 * u * (1 - u) * 0.9; if (u > 0.55 + 0.4 * h) continue; px(X, Y, c); px(X, Y + 1, c, 0.9); if (h > 0.4) px(X + 1, Y + 1, c, 0.8); if (u < 0.5) { px(X, Y + 2, c, 0.7); } } }
function calve(k, s, t) {
  var u, y, i, q, c; /* a slab of the lip over the cave lets go: crack, fall, splash, then it comes up and rides the wave */
  c = lit(C('#409ce0'), [0.95, 0.2, 0.4]); q = 1 - smooth01(t, 7, 11); for (i = 0; i < 8; i++) { y = [28, 26, 25, 25, 26, 26, 27, 29][i]; px(81 + i, y, c, q * smooth01(t, 0.05, 0.4)); for (u = y + 1; u < 31 && !(G.m[u * W + 81 + i] === 18); u++) px(81 + i, u, c, q * smooth01(t, 0.5, 0.7)); }
  if (t < 1.15) { u = Math.max(0, t - 0.45); y = 29 + u * u * 17; if (y < 38) block(82, y, 6, 4, 3); }
  splash(85, 37, (t - 1.05) / 1.1, 6, 13); splash(82, 38, (t - 1.3) / 1.2, 4, 9);
  if (t > 1.6) for (i = 0; i < 3; i++) { u = t - 1.6 - i * 0.5; if (u < 0) continue; y = 37 + 2.2 * u + 0.42 * u * u; if (y > 68) continue; q = Math.max(1, Math.round((i ? 3 : 5) * sc_(y))); floeAt(way([2, 1, 3][i], Math.min(64, y)), y + Math.sin(t * 4 + i) * 0.6 + 1 - smooth01(u, 0, 0.6), q, q > 3 ? 4 : q > 1 ? 3 : 2, Math.sin(t * 2.2 + i * 2) * 0.24, 20 + i, P.mu > 0.5); }
}
function bridgefall(k, s, t) {
  var i, u, y, x; if (t < 0.6) return; for (i = 0; i < 4; i++) { u = t - 0.6 - i * 0.09; x = 23 + i * 4.4; y = 47 + i % 2 + u * u * 16; if (y < 51.5) { block(x, y, 5 - (i & 1), 4, i * 7); continue; } u = t - 1.25 - i * 0.55; if (u < 0) u = 0; x += u * 7; if (x > 60) { continue; } y = Math.min(brookY(x) + 1 + Math.sin(t * 3 + i) * 0.4 + (x > 47 ? (x - 47) * 0.25 : 0), 56); block(x, y, x > 48 ? 3 : 4, x > 52 ? 1 : x > 44 ? 2 : 3, i * 7); }
  splash(30, 50, (t - 1.05) / 1, 5, 13); splash(37, 51, (t - 1.3) / 0.9, 3, 7);
}
/* powder: one torn mass with a lit side, made of noise that rolls; r the radius it has reached */
function powder(k, cx, cy, rx, ry, w, sd, y1) { var x, y, a, b, d, g, c = [lit(C('#ffffff'), [1, 1, 1]), lit(C('#eaf2ff'), [0.97, 0.7, 0.75]), lit(C('#c0d4f4'), [0.95, 0.3, 0.45])], f = P.fg * 1.1, t = k.t; if (f > 0.02) c = c.map(function (q) { return mix(q, CUR[5], Math.min(0.9, f)); }); for (y = Math.max(4, Math.floor(cy - ry * 1.4)); y <= Math.min(y1, cy + ry); y++) for (x = Math.max(0, Math.floor(cx - rx * 1.4)); x <= Math.min(127, cx + rx * 1.4); x++) { a = (x - cx) / rx; b = (y - cy) / ry; g = sm_(G.nb, x * 3 + sd - t * 4, y * 4 + t * 6); d = a * a + b * b + (g - 0.5) * 1.7; if (d > w) continue; g = -b * 0.9 - a * 0.6 + (g - 0.5) * 1; px(x, y, c[g > 0.25 ? 0 : g > -0.35 ? 1 : 2], d > w - 0.18 ? 0.6 : 0.95); } }
function avalanche(k, s, t) { var u = smooth01(t, 0, 4.2), y = 11 + 14 * u * u, x = 104.6 + (y - 11) * 0.76, w = smooth01(t, 0, 0.8) * (1 - smooth01(t, 8, 15) * 1.6), i, c = lit(C('#ffffff'), [1, 0.9, 0.9]); if (w > 0) { powder(k, x, y, 3 + 11 * u, 2.6 + 4 * u, w, 0, 29); if (t > 1) powder(k, x - 5 * u, y - 5 * u, 2 + 5 * u, 2 + 2 * u, w * 0.8 * (1 - smooth01(t, 5, 9)), 60, 28); } }
/* a trunk torn from the side valley: comes in on the side stream, swings into the current, noses over the step and shoots past */
var TRK = [[0, 134, 41], [2, 112, 41.6], [3.4, 98, 42.4], [4.6, 90, 45], [5.3, 88, 49], [6.2, 87, 53], [7.6, 85, 58], [9.4, 82, 67], [11, 80, 78]];
function trunk(k, s, t) {
  var i, a, b, u, x, y, an, L, c = tint('#d8a088', [0.97, 0.22, 0.6]), d = tint('#6c4850', [0.9, 0.05, 0.2]), e, X, Y, n, sc; for (i = 1; i < TRK.length - 1 && t > TRK[i][0]; i++); a = TRK[i - 1]; b = TRK[i]; u = clamp((t - a[0]) / (b[0] - a[0]), 0, 1); x = a[1] + (b[1] - a[1]) * u; y = a[2] + (b[2] - a[2]) * u; sc = sc_(Math.min(y, 64)); L = 11 * sc + 1.5; e = wcol(4, clamp(x, 0, 127), Math.min(y, 63));
  an = pl([[0, 0.04], [3, 0.1], [4.3, 0.5], [5, 1.15], [5.8, 0.75], [6.8, 0.35], [8, 0.15], [11, -0.1]], t); if (t > 5.2) y += Math.sin((t - 5.2) * 3) * 1.4 * (1 - smooth01(t, 6, 8));
  n = Math.ceil(L * 2); for (i = -n; i <= n; i++) { X = x - i / n * L * Math.cos(an); Y = y + i / n * L * Math.sin(an); for (a = 0; a < Math.max(2, Math.round(sc * 3.4)); a++) px(X, Y - a, a >= Math.max(2, Math.round(sc * 3.4)) - 1 ? c : d); if (i % 5 === 0) px(X, Y + 1, e, 0.9); }
  /* root plate and a stub of branch */
  X = x + L * Math.cos(an); Y = y - L * Math.sin(an); for (i = -2; i <= 2; i++) px(X + (i & 1), Y + i * sc * 1.2 - 1, d); px(X + 1.6 * sc, Y - 2 * sc, d); px(x - 2 * sc, y - 3 * sc, d); px(x - 3 * sc, y - 4 * sc, tint('#6cb068')); if (t > 4.9) splash(88, 50, (t - 4.9) / 1.2, 6, 13);
}
/* wet or fresh snow slips off the larches: the boughs spring up, a veil of snow comes down */
function slip(k, s, t) { var i, u, x, y, n, q, c = lit(MT[10].d[4], [0.97, 0.6, 0.85]), d = lit(MT[10].d[2], [0.95, 0.4, 0.6]); for (n = 0; n < 3; n++) { u = (t - n * 1.7) / 2.1; if (u <= 0 || u >= 1) continue; q = LAR[[1, 3, 6][n]]; for (i = 0; i < 26; i++) { x = q.x + (hsh(i * 3.3 + n) - 0.5) * (6 + 5 * u); y = q.y - q.h * (0.85 - 0.5 * hsh(i * 7.1)) + u * u * q.h * (0.9 + 0.4 * hsh(i)); if (y > q.y + 1) continue; px(x, y, c); px(x + 1, y, i & 1 ? c : d); px(x, y + 1, d); } } }
/* a sheet of snow slides off the bank above and closes the bridge again */
function mend(k, s, t) { var u = smooth01(t, 0.3, 2.6), w = smooth01(t, 0, 0.7) * (1 - smooth01(t, 3.4, 6.6) * 1.5); if (w > 0) powder(k, 22 + 9 * u, 35 + 11 * u, 5 + 6 * u, 2.6 + 2.6 * u, w, 90, 51); }
function happen(k, s) { var e = s.e, t = e.t; if (e.n === 'calve') calve(k, s, t); else if (e.n === 'fall') bridgefall(k, s, t); else if (e.n === 'trunk') trunk(k, s, t); else if (e.n === 'mend') mend(k, s, t); }
/* snow blown off the summits */
function plumes(k, s) { var x, y, g, w = clamp(P.bl * 1.1 - 0.25, 0, 1) * (1 - P.fg), c, n, q, L, a; if (w < 0.02) return; c = [lit(C('#ffffff'), [1, 1, 1]), lit(C('#dce8fc'), [0.95, 0.6, 0.7])]; for (n = 0; n < 3; n++) { q = [[102, 6, 24], [122, 13.5, 9], [47, 19, 12]][n]; L = q[2] * w; for (x = 0; x < L; x++) { a = 0.6 + x * 0.09; for (y = -Math.ceil(a); y <= a; y++) { g = sm_(G.nb, x * 2.4 - k.t * 34 + n * 40, y * 7 + 20 + x * 0.4); g = (g - 0.36 - x / L * 0.3 - Math.abs(y) / a * 0.1) * 7; if (g > 0) px(q[0] + x, q[1] + y + x * 0.05, c[y < 0 ? 0 : 1], Math.min(0.8, g) * (1 - x / L * 0.6)); } } } }
/* ---- falling things ---- */
function inn(x, y) { return x >= 0 && x < W && y >= 0 && y < H && G.dry[y * W + x]; }
function falling(k, s) { if (P.rn > 0.02 || s.rn) rain_(k, s); if (P.st > 0.02 || P.fk > 0.02 || s.fk) flakes(k, s); if (P.hl > 0.02 || s.hb) hail_(k, s); if (P.bl > 0.2 || s.lf) seeds(k, s); }
function rain_(k, s) {
  var i, q, j, a, dt = k.dt, R = s.rn || (s.rn = []), c = mix(white(0.95), '#dce8ff', 0.35), n, sl, Lh, x, y, g, X, Y, rn = clamp((P.rn - 0.1) * 1.12, 0, 1);
  if (!R.length) for (i = 0; i < 130; i++) R.push({ x: hsh(i * 3.3) * 150 - 20, y: hsh(i * 5.1) * 70, g: 30 + hsh(i * 9.7) * 34, on: s.first && hsh(i * 1.9) < rn, r: hsh(i * 1.9), d: i % 3 });
  g = s.rg || (s.rg = []); sl = Math.min(0.85, P.bl * 0.62) + 0.04; for (i = 0; i < 130; i++) { q = R[i]; a = (q.d ? 58 : 44) * (0.9 + q.r * 0.2); q.y += a * dt; q.x += a * sl * dt; if (q.y > q.g) { if (q.on && q.x > 0 && q.x < W) g.push([Math.floor(q.x), Math.floor(q.g), 0]); q.y = -4 - Math.random() * 14; q.x = Math.random() * (W + 34 * sl * 2) - 60 * sl; q.g = 29 + Math.random() * 35; q.on = Math.random() < rn; } if (!q.on) continue; Lh = Math.round((q.d ? 4 : 2) + P.lc * 4); for (j = 0; j < Lh; j++) { x = Math.floor(q.x - j * sl); y = Math.floor(q.y - j); if (x >= 0 && x < W && y >= 0 && y < H && !G.dry[y * W + x]) bl3((y * W + x) * 3, c, (q.d ? 0.6 : 0.34) * (1 - j / Lh * 0.6)); } }
  if (g.length > 40) g.splice(0, g.length - 40); for (i = g.length - 1; i >= 0; i--) { q = g[i]; q[2] += dt * 1.6; if (q[2] >= 1) { g.splice(i, 1); continue; } n = q[1] * W + q[0]; if (G.dry[n]) continue; if (G.wm[n]) { a = 1 + Math.floor(q[2] * 2.4); Y = 0.75 * (1 - q[2]); if (q[2] < 0.25) { px(q[0], q[1], c, 0.95); px(q[0], q[1] - 1, c, 0.7); } for (j = -1; j < 2; j += 2) { X = q[0] + j * a; if (X >= 0 && X < W && G.wm[q[1] * W + X]) px(X, q[1], c, Y); } } else if (q[2] < 0.45 && q[1] > 40 && (q[0] > 52 || q[0] & 1)) { px(q[0] - 1, q[1] - 1, c, 0.6); px(q[0] + 1, q[1] - 1, c, 0.6); } }
}
function flakes(k, s) {
  var i, q, dt = k.dt, t = k.t, n, x, y, st = clamp((P.st - 0.25) * 1.35, 0, 1), fk = clamp((P.fk - 0.25) * 1.35, 0, 1), F = s.fk || (s.fk = []), wc = mix(white(0.95), '#ffffff', 0.4), sc_ = mix(wc, CUR[5], 0.15); if (!F.length) for (i = 0; i < 90; i++) F.push({ x: hsh(i * 4.1) * W, y: hsh(i * 6.3) * 64, on: !s.first ? 0 : hsh(i * 2.3) < fk ? 1 : i < 64 && hsh(i * 2.3) < st ? 2 : 0, v: 6 + hsh(i) * 5, b: i % 3 === 0 });
  for (i = 0; i < 90; i++) { q = F[i]; q.y += dt * (q.on === 2 ? 30 : q.v); q.x += dt * (1 + P.bl * 26) * (q.on === 2 ? 3 : 1); x = Math.floor(clamp(q.x, 0, 127)); y = Math.floor(clamp(q.y, 0, 63)); if (q.y > (q.b ? 63 : 50 + 13 * hsh(i * 8)) || q.y > 0 && G.wm[y * W + x] && q.on === 1 && hsh(i * 3 + Math.floor(q.y)) > 0.8) { q.y = -2 - Math.random() * 8; q.x = Math.random() * 134 - 5; n = Math.random(); q.on = n < fk ? 1 : i < 64 && Math.random() < st ? 2 : 0; } if (!q.on) continue; x = q.x + (q.on === 1 ? Math.sin(t * 0.8 + i) * 2 : 0); y = q.y; if (inn(Math.floor(x), Math.floor(y))) continue; if (q.on === 2) { px(x, y, sc_, 0.9); px(x, y - 1, sc_, 0.6); if (q.b) { px(x + 1, y, sc_, 0.8); px(x, y - 2, sc_, 0.35); } } else { px(x, y, wc, 0.95); if (q.b) { px(x + 1, y, wc, 0.8); px(x, y + 1, wc, 0.8); px(x + 1, y + 1, wc, 0.6); } } }
}
function hail_(k, s) {
  var i, q, dt = k.dt, n, x, g = s.rg || (s.rg = []), wc = mix(white(0.95), '#ffffff', 0.4), wd = mix(wc, '#90b0d0', 0.4), hl = clamp((P.hl - 0.25) * 1.35, 0, 1), Q = s.hb || (s.hb = []); if (!Q.length) for (i = 0; i < 42; i++) Q.push({ x: hsh(i * 4.7) * W, y: hsh(i * 5.9) * 60 - 4, g: 0, v: 58, b: 0, k: 1e-9, on: s.first && hsh(i * 3.9) < hl });
  for (i = 0; i < 42; i++) { q = Q[i]; if (!q.g) { q.g = q.x < 28 && i % 2 ? 25 + hsh(i) * 4 : 32 + hsh(i * 8.1 + q.x) * 29; if (q.x < 29 && q.g > 29) q.g = Math.max(52, q.g); } q.v += 130 * dt * (q.b ? 1 : 0); q.y += q.v * dt; q.x += dt * (q.b ? q.k : 7); if (q.y >= q.g && q.v > 0) { x = clamp(Math.floor(q.x), 0, 127); n = Math.floor(clamp(q.g, 0, 63)) * W + x; if (q.b < 2 && !G.wm[n]) { q.y = q.g; q.b++; q.v = q.b === 1 ? -34 : -18; q.k = (Math.random() - 0.5) * 26 + (q.g < 30 ? 14 : 0); } else { if (q.on && G.wm[n]) g.push([x, Math.floor(q.g), 0]); q.y = -3 - Math.random() * 30; q.x = Math.random() * W; q.g = 0; q.v = 58; q.b = 0; q.on = Math.random() < hl; } } if (!q.on || inn(Math.floor(q.x), Math.floor(q.y))) continue; px(q.x, q.y, '#ffffff', 1); px(q.x + 1, q.y, wc, 1); px(q.x, q.y + 1, wc, 1); px(q.x + 1, q.y + 1, wd, 1); }
  if (P.rn < 0.02) rings(k, g, wc);
}
function rings(k, g, c) { var i, q, a, j, X, Y; if (g.length > 40) g.splice(0, g.length - 40); for (i = g.length - 1; i >= 0; i--) { q = g[i]; q[2] += k.dt * 1.6; if (q[2] >= 1) { g.splice(i, 1); continue; } a = 1 + Math.floor(q[2] * 2.4); Y = 0.8 * (1 - q[2]); if (q[2] < 0.3) { px(q[0], q[1] - 1, c, 0.95); px(q[0], q[1] - 2, c, 0.7); } for (j = -1; j < 2; j += 2) { X = q[0] + j * a; if (X >= 0 && X < W && G.wm[q[1] * W + X]) px(X, q[1], c, Y); } } }
/* larch needles, petals and dry grass on the wind */
function seeds(k, s) {
  var i, q, dt = k.dt, t = k.t, a, c, j, Z = s.lf || (s.lf = []); if (!Z.length) for (i = 0; i < 12; i++) Z.push({ x: hsh(i * 3.1) * 150, y: 22 + hsh(i * 7.9) * 32, on: s.first && hsh(i * 5.5) < P.bl }); var lc = [lit(C('#d8f080'), 0.8), lit(C('#b890f4'), 0.8), lit(C('#fff0b0'), 0.8)];
  for (i = 0; i < 12; i++) { q = Z[i]; a = 16 + 34 * gust(k, q.x); q.x += a * dt * (0.8 + 0.4 * hsh(i)); q.y += (Math.sin(t * 1.6 + i * 2) * 7 + 1) * dt; if (q.x > 132) { q.x = -4 - Math.random() * 30; q.y = 20 + Math.random() * 34; q.on = Math.random() < (P.bl - 0.3) * 1.5; } if (!q.on || inn(Math.floor(q.x), Math.floor(q.y))) continue; c = lc[i % 3]; j = Math.floor(t * 4 + i) % 3; px(q.x, q.y, c); px(q.x + 1, q.y + (j === 1 ? 1 : 0), c); if (j === 2) px(q.x, q.y + 1, c); }
}
W3.add({ id: 'snowmeltriver', name: 'Snowmelt River', how: 'Early spring in a high valley: a river bursts out of the blue cave of a glacier and races toward us round boulders and over a step; it rises brown in the rain, runs dark and low between white banks in the snow', ev: [], draw: function (c, o) {
  var k = wk(c, o), s = c.st.smr || (c.st.smr = {}), sc, f, i; if (!G) build(); k.s = s; sc = state(k, s, o); events(k, s);
  storm_(k, s); f = { a: s.sf.on ? s.sf.flash : 0 }; P.ed = f.a * 0.9; heaven(k, s); clouds(k, s); land(k, s); caveglow(k, f.a); if (s.e.n === 'aval') avalanche(k, s, s.e.t); plumes(k, s);
  if (s.bow !== undefined) { s.bow += k.dt; if (s.bow > 80) s.bow = undefined; } s.bi = clamp(s.bi + (s.bow > 5 && s.hr === 0 ? k.dt / 7 : -k.dt / 11), 0, 1); bow_(72, 44, 40, 6, smooth01(s.bi, 0, 1) * 0.6 * s.hw[0]);
  if (f.a > 0.01) mirrored(k, s, f.a); sparkle(k, s); waves(k, s); rollers(k); hailraft(k, s); plates(k, s); drift(k, s); happen(k, s); spray(k, s); torn(k, s); drips(k, s); mist(k); steam(k, s); larches(k); if (s.e.n === 'slip') slip(k, s, s.e.t); flowers(k, s);
  if (f.a > 0.01) for (i = 14 * W; i < NP; i++) if (NN[i] && NN[i] < 70 && G.sh[i] > 3) bl3(i * 3, [240, 226, 255], f.a * 0.42);
  falling(k, s); s.first = false;
} });
