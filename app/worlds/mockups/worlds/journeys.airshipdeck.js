/* Airship Deck: we stand on the empty wooden foredeck of an airship, bow to the right, under the coral belly of its gas bag, and a whole country passes far below. Nobody is aboard: the wheel is turned by a rod from the autopilot box.
   Fixed: ribbed gas bag, ropes, engine with its propeller at the left, brass rail, telescope, coil of rope, wheel, autopilot box with gauge and gear, stem with bow lamp, bowsprit with a hanging lantern.
   Country: one plane seen from above, a round of 2600 near pixels (over four minutes): farmland, river, walled town | woods, castle crag, mountain pass | sea with coast, cape with lighthouse, islands, sails | villages, vineyards, river again.
   Every row of the plane has its own speed; hills, towns and woods stand on it. x = 64 + (X - S.d) * q / 34, q = rows below the horizon. Light always comes from the right, from ahead.
   clear     geese keep pace, the river flashes            | sun ahead, brass on fire            | moon, silver river, lit towns
   partly    cloud islands and their shadows, we dive through one | clouds lit from below         | moon over a floor of cloud
   windy     ship heels, rags of cloud race by, gusts cross the corn   cloudy  the orange airship keeps us company
   fog       only peaks and towers stand out of a white floor, the bow lamp feels its way
   rain      drops run off the bag   downpour  a curtain of water, flooded fields   hail  balls hop on the planks
   sleet     icicles, glazed ropes   snow  heaped rail and bow, white country
   lightning still and dry, we creep along the coast, a thunderhead glows ahead    storm  the horizon pitches, a lit gap ahead */
(function (Math) {
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function hsh(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mix(a, b, t) { if (typeof a === 'string') a = C(a); if (typeof b === 'string') b = C(b); return [(a[0] + (b[0] - a[0]) * t + 0.5) | 0, (a[1] + (b[1] - a[1]) * t + 0.5) | 0, (a[2] + (b[2] - a[2]) * t + 0.5) | 0]; }
function scl(c, k) { if (typeof c === 'string') c = C(c); return [clamp((c[0] * k + 0.5) | 0, 0, 255), clamp((c[1] * k + 0.5) | 0, 0, 255), clamp((c[2] * k + 0.5) | 0, 0, 255)]; }
function rect(x, y, w, h, c, a) {
  if (typeof c === 'string') c = C(c);
  var x0 = Math.floor(x), y0 = Math.floor(y), x1 = x0 + Math.ceil(w), y1 = y0 + Math.ceil(h), i, j, p, r = c[0], g = c[1], b = c[2];
  if (x0 < clip.x0) x0 = clip.x0; if (y0 < clip.y0) y0 = clip.y0; if (x1 > clip.x1) x1 = clip.x1; if (y1 > clip.y1) y1 = clip.y1;
  if (a === undefined || a >= 1) { for (j = y0; j < y1; j++) for (i = x0, p = (j * W + x0) * 3; i < x1; i++, p += 3) { fb[p] = r; fb[p + 1] = g; fb[p + 2] = b; } }
  else if (a > 0) for (j = y0; j < y1; j++) for (i = x0, p = (j * W + x0) * 3; i < x1; i++, p += 3) { fb[p] += (r - fb[p]) * a; fb[p + 1] += (g - fb[p + 1]) * a; fb[p + 2] += (b - fb[p + 2]) * a; }
}
function px(x, y, c, a) {
  x = Math.floor(x); y = Math.floor(y); if (x < clip.x0 || x >= clip.x1 || y < clip.y0 || y >= clip.y1) return; if (typeof c === 'string') c = C(c); var p = (y * W + x) * 3;
  if (a === undefined || a >= 1) { fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; } else if (a > 0) { fb[p] += (c[0] - fb[p]) * a; fb[p + 1] += (c[1] - fb[p + 1]) * a; fb[p + 2] += (c[2] - fb[p + 2]) * a; }
}
function hl(x, y, w, c, a) { rect(x, y, w, 1, c, a); }
function vl(x, y, h, c, a) { rect(x, y, 1, h, c, a); }
function disc(cx, cy, r, c, a) { var rr = r * r + r * 0.6, j, i; for (j = -r; j <= r; j++) { i = r; while (i * i + j * j > rr) i--; rect(cx - i, cy + j, i * 2 + 1, 1, c, a); } }
function line(x0, y0, x1, y1, c, a) {
  x0 = Math.round(x0); y0 = Math.round(y0); x1 = Math.round(x1); y1 = Math.round(y1);
  var dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0), sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1, e = dx + dy, n = 0, q;
  for (;;) { px(x0, y0, c, a); if ((x0 === x1 && y0 === y1) || n++ > 300) break; q = 2 * e; if (q >= dy) { e += dy; x0 += sx; } if (q <= dx) { e += dx; y0 += sy; } }
}
function glow(cx, cy, r, col, a) {
  if (a < 0.02) return; col = C(col); cx = Math.round(cx); cy = Math.round(cy); var i, j, d, x, y, p, r2 = r * r;
  for (j = -r; j <= r; j++) { y = cy + j; if (y < 0 || y >= H) continue; for (i = -r; i <= r; i++) { x = cx + i; d = i * i + j * j; if (d > r2 || x < 0 || x >= W) continue; d = a * (1 - Math.sqrt(d) / r); p = (y * W + x) * 3; fb[p] = Math.min(255, fb[p] + col[0] * d); fb[p + 1] = Math.min(255, fb[p + 1] + col[1] * d); fb[p + 2] = Math.min(255, fb[p + 2] + col[2] * d); } }
}
function sm(q) { q = clamp(q, 0, 1); return q * q * (3 - 2 * q); }
function n1(x, s) { var i = Math.floor(x), f = x - i; f = f * f * (3 - 2 * f); return lerp(hsh(i + s * 131), hsh(i + 1 + s * 131), f); }
function spr(rows, pal, x, y, flip) { var i, j, r, n, q; for (j = 0; j < rows.length; j++) { r = rows[j]; n = r.length; for (i = 0; i < n; i++) if ((q = pal[r.charAt(flip ? n - 1 - i : i)])) px(x + i, y + j, q); } }

var HY = 23, QN = 44, RL = 2600, SXU = 98, SYU = 17, MX = 97, MY = 11, HOUR = { day: 0, dusk: 1, night: 2 };
/* s sky top, middle, horizon by day, dusk, night; a light on the land; r light on the ship; l lamps; v speed; z haze; u sun; m moon; w wind; k tilt; f floor of cloud by hour; i cloud islands by hour */
var SC = {
  clear: { s: [['#2f94e4', '#7cc8f4', '#e8f4ec'], ['#1c7480', '#84c4ac', '#ffd47c'], ['#0e1c54', '#24429a', '#6494dc']], a: ['#ffffff', '#a8a0c0', '#5c80c0'], r: ['#ffffff', '#e4b88c', '#7084c0'], l: [0, 0.6, 0.75], v: 13, z: 0.06, u: 1, m: 1, w: 0.12, k: 1, f: [0, 0, 0], i: [0, 0, 0] },
  partly: { s: [['#2888e0', '#80ccf6', '#f0f6e8'], ['#2c68b8', '#88b8e4', '#ffc890'], ['#122c5c', '#245484', '#64a0c4']], a: ['#ffffff', '#98a8d4', '#5888b0'], r: ['#fffaf2', '#d8b0b0', '#8094c0'], l: [0, 0.6, 0.6], v: 13, z: 0.05, u: 0.95, m: 1, w: 0.2, k: 1, f: [0, 0, 1], i: [1, 1, 1] },
  windy: { s: [['#1c7cd8', '#58b8f0', '#d0f2f8'], ['#581840', '#c83c4c', '#ff9850'], ['#0a1a50', '#1c4094', '#4c84c8']], a: ['#ffffff', '#c87c8c', '#5c84c8'], r: ['#fcffff', '#dc8c80', '#6c8ccc'], l: [0, 0.65, 0.65], v: 21, z: 0, u: 0.95, m: 1, w: 1, k: 2.4, f: [0, 0, 0], i: [0, 0, 0] },
  cloudy: { s: [['#9cabbc', '#c0cad2', '#e8e4d8'], ['#586880', '#8c98a8', '#ecc49c'], ['#28344c', '#445470', '#7c8c98']], a: ['#dce4e4', '#98a0ac', '#607488'], r: ['#e4e4e6', '#b8acb0', '#808498'], l: [0, 0.85, 1], v: 9, z: 0.05, u: 0.1, m: 0, w: 0.15, k: 0.8, f: [0, 0, 0], i: [0, 0, 0] },
  fog: { s: [['#b8c8d8', '#d4dee4', '#f2f2ea'], ['#b098a0', '#dcb8a4', '#fcdca4'], ['#34486c', '#54708c', '#8ca8b4']], a: ['#d0dce0', '#b89c98', '#607c90'], r: ['#e0e6ea', '#d0a898', '#7890a8'], l: [0.6, 0.9, 1], v: 6, z: 0.5, u: 0, m: 0, w: 0.05, k: 0.5, f: [1, 1, 1], i: [0, 0, 0] },
  rain: { s: [['#5878a4', '#7c9cc0', '#acc4d8'], ['#2c4480', '#4c68a0', '#909cc8'], ['#142254', '#263c7c', '#4c68a4']], a: ['#b0c4dc', '#7484b4', '#5870ac'], r: ['#c4c8dc', '#9c98bc', '#7480b4'], l: [0.8, 1, 1], v: 10, z: 0.2, u: 0, m: 0, w: 0.2, k: 1, f: [0, 0, 0], i: [0, 0, 0] },
  downpour: { s: [['#74909c', '#94b0b8', '#c4d8d4'], ['#2c5464', '#508490', '#98c0b0'], ['#123440', '#28585f', '#54908f']], a: ['#acc8c8', '#70989c', '#50808c'], r: ['#c0d0d0', '#90b0b4', '#68989c'], l: [0.7, 1, 1], v: 8, z: 0.22, u: 0, m: 0, w: 0.1, k: 0.6, f: [0, 0, 0], i: [0, 0, 0] },
  hail: { s: [['#4c80b4', '#a8dcf0', '#fdfde8'], ['#344c7c', '#a4a898', '#fff0a0'], ['#122c58', '#306494', '#80b8d4']], a: ['#eaf6fc', '#a8a0a4', '#6ca0c0'], r: ['#ecf6fc', '#c8b4a4', '#7ca4c4'], l: [0, 0.65, 0.7], v: 11, z: 0, u: 0.9, m: 0.7, w: 0.35, k: 1.4, f: [0, 0, 0], i: [0, 0, 0] },
  sleet: { s: [['#808a9e', '#a4aab8', '#d8d0c8'], ['#54546c', '#84849c', '#ccb4b4'], ['#222e48', '#42526c', '#7488a0']], a: ['#bcc4d0', '#847ea0', '#64789a'], r: ['#ccd0da', '#a89cb0', '#7c84a0'], l: [0.65, 1, 1], v: 8, z: 0.2, u: 0, m: 0, w: 0.4, k: 1.4, f: [0, 0, 0], i: [0, 0, 0] },
  snow: { s: [['#a8bce4', '#ccd8f0', '#fcf0e4'], ['#3c64b8', '#7ca0e0', '#c8dcf8'], ['#1e3070', '#3c58a8', '#88a0d8']], a: ['#e8eefc', '#8ca4e0', '#6c84cc'], r: ['#e8ecf8', '#acacd4', '#848cc4'], l: [0.45, 1, 0.9], v: 9, z: 0.12, u: 0, m: 0, w: 0.12, k: 0.8, f: [0, 0, 0], i: [0, 0, 0] },
  lightning: { s: [['#3c70dc', '#84bcf8', '#f0fcff'], ['#4c2458', '#c45c64', '#ffc880'], ['#1c1c54', '#5848a0', '#d8b4e4']], a: ['#c4d0f8', '#a87890', '#6464b4'], r: ['#ecf0fc', '#d49c9c', '#8880cc'], l: [0, 0.5, 0.6], v: 11, z: 0, u: 0, m: 0, w: 0, k: 0.5, f: [0, 0, 0], i: [0, 0, 0] },
  storm: { s: [['#445c6c', '#7c9894', '#ecec9c'], ['#28304c', '#6c607c', '#ffb454'], ['#0e2634', '#265864', '#68aca8']], a: ['#90acac', '#8c84ac', '#4c8088'], r: ['#acb8bc', '#ac9ca4', '#6c9098'], l: [0.8, 1, 1], v: 16, z: 0.05, u: 0, m: 0, w: 1.2, k: 5, f: [0, 0, 0], i: [0, 0, 0] }
};
var PN = Object.keys(SC);
/* where each picture opens */
var OPEN = { clear: [330, 90, 60], partly: [2230, 60, 1000], windy: [700, 2350, 300], cloudy: [2420, 420, 2300], fog: [900, 980, 940], rain: [420, 300, 2240], downpour: [120, 2380, 480], hail: [1560, 700, 1500], sleet: [600, 430, 100], snow: [840, 2250, 390], lightning: [1520, 1520, 1520], storm: [1420, 1400, 1440] };
var D, U, N, S, t, dt, w1, pr, SK, AMB, DAMB, LMP, HZ, HZC, SUN, MOON, WD, TILT, RC, NLIT, cv, slu, fld, wet, ha, fl, GX, GA, LMX, LMY, TL = new Int16Array(128), TA = 0, HE = 0;

function mixw(f) { var r = 1e-9, i, v; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) r += f(SC[PN[i]]) * v; return r; }
function hw3(a) { return a[0] * D + a[1] * U + a[2] * N; }
function mixc(f) { var r = 1e-7, g = 1e-7, b = 1e-7, i, j, v, e, q, hw = [D, U, N]; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) { e = f(SC[PN[i]]); for (j = 0; j < 3; j++) if ((q = hw[j] * v)) { var c = C(e[j]); r += c[0] * q; g += c[1] * q; b += c[2] * q; } } return [r, g, b]; }
function A(col) { col = C(col); return [col[0] * AMB[0] / 255, col[1] * AMB[1] / 255, col[2] * AMB[2] / 255]; }
/* the ship: light of the hour plus lamplight L */
function R(col, L) { var k = L ? Math.round(L * 48) : 0, m = RC[k] || (RC[k] = {}), e = m[col]; if (e) return e; e = C(col); var l = k / 48 * LMP; return (m[col] = [Math.min(254.99, e[0] * (DAMB[0] / 255 + 0.5 * l) + 1e-7), Math.min(254.99, e[1] * (DAMB[1] / 255 + 0.34 * l) + 1e-7), Math.min(254.99, e[2] * (DAMB[2] / 255 + 0.12 * l) + 1e-7)]); }
/* light of the bow lantern and of the lamp over the box */
function Lx(x, y) { return clamp(1.08 - Math.sqrt((x - 114) * (x - 114) + (y - 40) * (y - 40) * 1.6) / 62, 0, 1); }
function gust(x) { var u = (t * 34 + x) / 170, n = Math.floor(u); u -= n; return clamp(0.2 + (0.6 + 0.35 * hsh(n * 3.1)) * (u < 0.22 ? sm(u / 0.22) : sm((1 - u) / 0.6)), 0, 1); }
function poly(p, x) { for (var i = 1; i < p.length; i++) if (x <= p[i][0]) return lerp(p[i - 1][1], p[i][1], (x - p[i - 1][0]) / (p[i][0] - p[i - 1][0])); return p[p.length - 1][1]; }
function wrap(v, n) { return ((v % n) + n) % n; }
function tl(x) { return Math.round(HE + TA * (x - 64) / 64); }

/* ---------- the country ---------- */
/* paints: colour, share of snow it takes, share of flood water it takes */
var PT = [['#000000', 0, 0], ['#90da8c', 0.95, 0], ['#78cc98', 0.9, 0.9], ['#acE298', 0.95, 0], ['#fae49c', 0.86, 0], ['#fff2c0', 0.97, 0.85], ['#ccbcf0', 0.84, 0.7], ['#88d4a4', 0.93, 0], ['#bce88c', 0.97, 0], ['#58ac84', 0.3, 0], ['#58ac88', 0.42, 0], ['#f4e8d4', 0.8, 0.3], ['#fff0c4', 0.7, 0], ['w', 0, 0], ['d', 0, 0], ['h', 0, 0], ['#90cc98', 0.95, 0], ['#a8b4d0', 0.75, 0],
  ['#fff4e4', 0, 0], ['#dcc0d4', 0, 0], ['#ec6850', 0.92, 0], ['#b85070', 0.75, 0], ['#6c90d4', 0.92, 0], ['#4c6cb0', 0.75, 0], ['#ece4e8', 0.2, 0], ['#b4a8c8', 0.12, 0], ['#64bc8c', 0.86, 0], ['#3c987c', 0.4, 0], ['#94d494', 0.97, 0], ['#5cac8c', 0.8, 0], ['#bcc4e4', 0.7, 0], ['#8894c8', 0.4, 0], ['#ffffff', 1, 0], ['#c4d4f4', 0.2, 0], ['#f06054', 0, 0], ['l', 0, 0], ['#5c587c', 0, 0], ['#78c48c', 0.9, 0], ['#f4a058', 0.9, 0]];
var K = { grass: 1, hedge: 9, wood: 10, road: 11, sand: 12, wat: 13, deep: 14, shal: 15, alp: 16, scree: 17, wl: 18, ws: 19, rf: 20, rs: 21, bl: 22, bs: 23, st: 24, ss: 25, tr: 26, ts: 27, hl: 28, hs: 29, pk: 30, ps: 31, sn: 32, sd: 33, red: 34, win: 35, dk: 36, hm: 37, or: 38 };
var LIT = []; [16, 18, 20, 22, 24, 26, 28, 30, 32, 34, 37].forEach(function (i) { LIT[i] = i === 18 || i === 20 || i === 30 || i === 34 ? 1 : 0.4; }); [19, 21, 23, 25, 27, 29, 31, 33].forEach(function (i) { LIT[i] = -1; }); for (var li = 0; li < 64; li++) LIT[li] = LIT[li] || (li > 0 && li < 9 ? 0.2 : 0);
var NP = PT.length, LEV = 11, LUT = new Float64Array(LEV * NP * 3), GM = null, GW = null, SP = null, QH = new Uint8Array(64), FLR = null, ISL = null;
var EDG = [0, 2.6, 3.6, 4.8, 6.4, 8.4, 11, 14.2, 18, 22.6, 28, 34.5, 60];
function seaL(q) { return 1345 + 60 * n1(q / 5.5, 71) + 26 * n1(q / 1.9, 72) - q * 1.4; }
function seaR(q) { return 2030 - 70 * n1(q / 6.5, 73) - 26 * n1(q / 2.1, 74) + q * 1.2; }
function rivQ(X) { return 18.5 + 7.5 * Math.sin(X / 41) * (0.7 + 0.5 * Math.sin(X / 230)) + 3 * Math.sin(X / 97 + 1); }
function matAt(X, q) {
  var sl = seaL(q), sr = seaR(q), Z = 34 / q, j = 0, s, w, u, i, h, e, c;
  if (X > sl && X < sr) { s = Math.min(X - sl, sr - X) / Z; return s < 1.6 ? K.sand : s < 5 + 2 * n1(X / 30, 5) ? K.shal : s < 16 + 8 * n1(X / 60 + q, 6) ? K.wat : K.deep; }
  if (X > 2010 || X < 890) { e = rivQ(X); s = (rivQ(X + 1) - e) * Z; w = (0.62 + q * 0.066) * clamp((900 - (X > 2000 ? X - RL : X)) / 160, 0.25, 1); if (Math.abs(q - e) / Math.sqrt(1 + s * s) < w) return K.wat; if (Math.abs(q - e) / Math.sqrt(1 + s * s) < w + 0.7 && q > 9) return X % 90 < 50 ? K.hedge : 8; }
  /* the pass: alpine meadow, scree */
  h = sm((X - 880) / 70) * sm((1300 - X) / 60); if (h > 0.5 + 0.4 * (n1(X / 23, 8) - 0.5) + 0.3 * (n1(q / 3, 9) - 0.5)) { e = n1(X / 34 + q * 0.5, 12) * 0.6 + n1(X / 13 - q, 13) * 0.4; return e > 0.62 ? K.scree : e < 0.33 ? K.wood : K.alp; }
  e = n1(X / 46 + q * 0.33, 21) * 0.62 + n1(X / 17 - q * 0.21, 22) * 0.38 + (X > 640 && X < 900 ? 0.17 : 0); if (e > 0.72 && q > 3) return K.wood;
  if (q > 24 && Math.abs(q - 30.5 - 1.6 * Math.sin(X / 70)) < 0.62) return K.road;
  while (EDG[j + 1] <= q) j++; if (q > 12 && q - EDG[j] < 0.62 && n1(X / 40, j) > 0.4) return K.hedge;
  w = (10 + EDG[j] * 0.95) * 34 / ((EDG[j] + Math.min(EDG[j + 1], 41)) / 2); u = (X + (q - EDG[j]) * (hsh(j * 4.4) - 0.5) * 1.4 * Z) / w; i = Math.floor(u + 0.55 * (hsh(Math.floor(u) * 3.7 + j) - 0.5)); c = Math.floor(hsh(i * 2.71 + j * 17.3) * 8) + 1; if (c === Math.floor(hsh((i - 1) * 2.71 + j * 17.3) * 8) + 1) c = c % 8 + 1; return c;
}
var B = null;
function sprite(w, h) { return (B = { w: w, h: h, d: new Uint8Array(w * h) }); }
function br(x, y, w, h, c) { for (var j = Math.max(0, y); j < Math.min(B.h, y + h); j++) for (var i = Math.max(0, x); i < Math.min(B.w, x + w); i++) B.d[j * B.w + i] = c; }
/* a house with its gable to the side: lit wall to the right */
function hs(x, yb, w, h, c, sd) { br(x, yb - h, w, h, K.ws); br(x + (w >> 1), yb - h, w - (w >> 1), h, K.wl); br(x, yb - h - 1, w, 1, c === 1 ? K.bl : K.rf); if (w > 3) br(x + 1, yb - h - 2, w - 2, 1, c === 1 ? K.bl : K.rf); if (w > 5) br(x + 2, yb - h - 3, w - 4, 1, c === 1 ? K.bs : K.rs); if (h > 1 && hsh(sd) < 0.75) br(x + 1 + Math.floor(hsh(sd + 3) * (w - 2)), yb - 2, 1, 1, K.win); }
function tower(x, yb, w, h, roof) { br(x, yb - h, w, h, K.st); br(x, yb - h, w >> 1, h, K.ss); if (roof) { for (var i = 0; i * 2 < w + 1; i++) br(x + i, yb - h - 1 - i * 2, w - i * 2, 2, i ? K.bl : K.bs); } else { for (i = 0; i < w; i += 2) br(x + i, yb - h - 1, 1, 1, K.st); } if (h > 5) br(x + (w >> 1), yb - h + 2, 1, 2, K.win); }
/* one mountain or hill: drawn outline, ridge wandering down from the top, light side to the right */
function mount(w, top, sd, l, s, snow, cr) { var h = B.h, x, y, k, ap = 0, best = 99, T = [], q, e; for (x = 0; x < w; x++) { T[x] = Math.round(poly(top, x) + (n1(x / 2.3, sd) - 0.5) * cr + (n1(x / 6, sd + 1) - 0.5) * cr * 1.4); if (T[x] < best) { best = T[x]; ap = x; } } for (x = 0; x < w; x++) for (y = Math.max(0, T[x]); y < h; y++) { e = ap - (y - best) * 0.32 + 3.4 * (n1(y / 3.4, sd + 2) - 0.5) * 2; q = x > e; if (q && n1((x - (y - best) * 0.9) / 5.5, sd + 5) > 0.7 && y > best + 3) q = 0; else if (!q && n1((x + (y - best) * 0.8) / 6, sd + 6) > 0.76 && y > best + 4) q = 1; k = q ? l : s; if (snow && y < best + snow + 5 * (n1(x / 2.6, sd + 7) - 0.5) * 2 - Math.abs(x - ap) * 0.16) k = q ? K.sn : K.sd; else if (snow && y > h - 5 - 4 * n1(x / 5, sd + 8)) k = q ? K.hm : K.hs; B.d[y * B.w + x] = k; } }
/* conifer wood: one mass with a jagged crown */
function grove(w, h, sd) { sprite(w, h + 3); var x, y, a; for (x = 0; x < w; x++) { a = h * Math.pow(Math.sin((x + 0.8) / (w + 0.6) * PI), 0.45) * (0.55 + 0.45 * n1(x / 6, sd)); a += (x + Math.floor(hsh(sd) * 3)) % 3 === 0 ? 1.6 : (x + Math.floor(hsh(sd) * 3)) % 3 === 1 ? 0.6 : -0.7; y = B.h - Math.max(1, Math.round(a)); br(x, y, 1, B.h - y, K.ts); br(x, y, 1, Math.max(1, Math.round(a * (x % 3 === 1 ? 0.6 : 0.4))), K.tr); } return B; }
function town() { sprite(50, 21); var i, r = [[3, 15, 6, 3, 0], [8, 13, 5, 3, 1], [13, 14, 7, 4, 0], [19, 11, 6, 3, 0], [31, 12, 6, 3, 0], [36, 14, 6, 4, 0], [41, 15, 5, 3, 1], [27, 14, 6, 3, 0], [6, 18, 7, 3, 0], [14, 18, 6, 3, 0], [21, 17, 6, 4, 1], [29, 18, 7, 3, 0], [37, 18, 6, 3, 0]]; tower(24, 14, 4, 7, 1); for (i = 0; i < r.length; i++) hs(r[i][0], r[i][1], r[i][2], r[i][3], r[i][4], i * 3 + 1); br(1, 17, 48, 4, K.st); br(1, 17, 48, 1, K.wl); for (i = 2; i < 48; i += 3) br(i, 16, 2, 1, K.st); br(1, 20, 48, 1, K.ss); tower(0, 21, 4, 8, 0); tower(46, 21, 4, 9, 1); tower(17, 21, 3, 7, 0); tower(31, 21, 3, 7, 0); br(24, 18, 2, 3, K.dk); return B; }
function castle() { sprite(38, 23); mount(38, [[0, 22], [5, 19], [9, 14], [13, 12], [25, 12], [29, 15], [33, 19], [37, 22]], 31, K.hl, K.hs, 0, 1.4); tower(11, 13, 4, 7, 1); tower(23, 14, 4, 8, 1); br(14, 8, 10, 6, K.st); br(14, 8, 4, 6, K.ss); tower(17, 9, 5, 6, 1); br(16, 10, 1, 1, K.win); br(21, 10, 1, 1, K.win); return B; }
function cape() { sprite(44, 23); mount(44, [[0, 22], [6, 17], [14, 14], [26, 14], [36, 16], [40, 19], [43, 22]], 41, K.pk, K.ps, 0, 1.2); var x, y; for (x = 0; x < 44; x++) for (y = 0; y < 23; y++) if (B.d[y * 44 + x]) { br(x, y, 1, 2, x > 20 ? K.hl : K.hm); break; } br(24, 3, 4, 12, K.wl); br(24, 3, 1, 12, K.ws); br(24, 6, 4, 2, K.red); br(24, 10, 4, 2, K.red); br(23, 2, 6, 1, K.dk); br(24, 0, 4, 2, K.win); br(25, -1, 2, 1, K.red); hs(31, 15, 6, 3, 0, 1); return B; }
function village(n, sd) { sprite(n * 6 + 4, 11); var i; if (n > 2) tower(n * 3, 9, 3, 6, 1); for (i = 0; i < n; i++) hs(i * 6 + Math.floor(hsh(i + sd) * 2), 8 + (i & 1) * 3, 5 + Math.floor(hsh(i * 3 + sd) * 2), 2 + (i % 3 ? 1 : 0), hsh(i * 7 + sd) < 0.2 ? 1 : 0, i * 5 + sd); return B; }
function hill(w, h, sd) { sprite(w, h); var p = [[0, h - 1], [w * 0.16, h * 0.62], [w * (0.3 + 0.2 * hsh(sd)), 1], [w * (0.58 + 0.1 * hsh(sd + 1)), h * 0.24], [w * 0.8, h * 0.6], [w - 1, h - 1]]; mount(w, p, sd * 7 + 2, K.hl, K.hs, 0, 0.8); return B; }
function peak(w, h, sd, a, b) { sprite(w, h); mount(w, [[0, h - 1], [w * a * 0.45, h * 0.62], [w * a * 0.8, h * 0.26], [w * a, 1], [w * (a + 0.08), h * 0.16], [w * b, h * 0.36], [w * (b + 0.1), h * 0.44], [w * 0.86, h * 0.76], [w - 1, h - 1]], sd, K.pk, K.ps, h * 0.36, 1.8); return B; }
function isle(w, h, sd) { sprite(w, h); mount(w, [[0, h - 1], [w * 0.2, h * 0.4], [w * 0.45, 1], [w * 0.7, h * 0.5], [w - 1, h - 1]], sd, K.hl, K.hs, 0, 1.2); br(0, h - 1, w, 1, K.sand); return B; }
function build() {
  var q, x, i, w; GM = []; GW = []; for (q = 0; q <= QN; q++) { w = Math.max(1, Math.round(RL * q / 34)); GW[q] = w; var m = new Uint8Array(w + 1); if (q) for (x = 0; x < w; x++) m[x] = matAt((x + 0.5) / w * RL, q + 0.3); m[w] = m[0]; GM[q] = m; }
  SP = []; function put(X, q, s) { SP.push({ X: X, q: q, s: s }); }
  put(470, 20, town()); put(655, 9, castle()); put(1330, 22, cape());
  put(905, 8, peak(58, 25, 3, 0.44, 0.66)); put(1005, 11, peak(76, 31, 5, 0.56, 0.74)); put(1100, 7, peak(50, 22, 8, 0.36, 0.6)); put(1165, 13, peak(70, 28, 12, 0.4, 0.62)); put(985, 21, hill(64, 11, 15)); put(1120, 25, hill(52, 9, 16)); put(1240, 9, hill(48, 9, 17));
  put(80, 4, hill(46, 6, 1)); put(330, 5, hill(58, 8, 2)); put(560, 6, hill(40, 7, 4)); put(780, 6, hill(56, 9, 6)); put(2130, 5, hill(60, 9, 9)); put(2330, 4, hill(44, 6, 10)); put(2520, 7, hill(50, 8, 11));
  put(95, 14, village(4, 2)); put(255, 28, village(5, 5)); put(735, 17, village(3, 8)); put(2120, 24, village(5, 11)); put(2215, 11, village(3, 14)); put(2400, 27, village(4, 17)); put(2300, 16, village(2, 20)); put(355, 11, village(2, 23)); put(2065, 14, village(3, 26));
  [[30, 25, 26, 6], [160, 19, 22, 5], [200, 9, 26, 4], [330, 32, 34, 8], [405, 14, 20, 4], [560, 30, 40, 8], [600, 15, 28, 5], [690, 27, 46, 8], [745, 12, 34, 5], [800, 22, 40, 7], [830, 33, 52, 9], [870, 15, 30, 5], [940, 30, 34, 7], [1065, 33, 44, 8], [1200, 31, 38, 8], [1250, 19, 26, 6], [2090, 32, 30, 7], [2180, 19, 24, 5], [2270, 30, 40, 8], [2350, 13, 24, 4], [2450, 21, 26, 5], [2530, 33, 38, 8], [2570, 15, 22, 4]].forEach(function (g, n) { put(g[0], g[1], grove(g[2], g[3], n + 40)); });
  put(1500, 5, isle(34, 6, 51)); put(1700, 8, isle(26, 7, 52)); put(1820, 21, isle(40, 9, 53)); put(1600, 28, isle(30, 7, 54));
  SP.sort(function (a, b) { return a.q - b.q; });
  floorBuild(); islBuild();
}
function luts() {
  var l, i, k, h, c, e, wa = mix(mix(SK[0], SK[1], 0.5), mix(SK[1], SK[2], 0.42), N + U * 0.8), sh = mix(mix(SK[1], SK[2], 0.6 * (N + U)), A('#8cf0e0'), 0.5 - 0.25 * N), dp = mix(SK[0], SK[1], 0.16 + 0.5 * (N + U)), wh = [AMB[0] * 0.99, AMB[1] * 0.995, Math.min(255, AMB[2] * 1.03)], win = NLIT, du = U * SUN, fw = mix(SK[2], '#ffffff', 0.12), r, g, b, s, ds = 0.06 * U + 0.3 * (w1.storm + w1.downpour) + 0.2 * (w1.rain + w1.sleet), sno = sm(cv * 1.1) + 0.5 * slu * (1 - cv);
  for (i = 1; i < NP; i++) {
    e = PT[i]; k = e[0]; if (k === 'w') c = wa; else if (k === 'd') c = dp; else if (k === 'h') c = sh; else if (k === 'l') c = mix(A('#7c90b8'), '#ffdc84', win); else c = A(k);
    r = c[0]; g = c[1]; b = c[2]; if (i > 12 && i < 16 || i === 35) s = 0; else { s = r * 0.3 + g * 0.5 + b * 0.2; r += (s - r) * ds; g += (s - g) * ds; b += (s + 5 - b) * ds; s = e[2] * fld; if (s > 0) { r += (fw[0] - r) * s; g += (fw[1] - g) * s; b += (fw[2] - b) * s; } s = Math.min(1, e[1] * sno); r += (wh[0] - r) * s; g += (wh[1] - g) * s; b += (wh[2] - b) * s;
      /* low sun: what looks ahead glows, what looks away turns violet */ if (du > 0.02) { if (LIT[i] > 0) { s = du * 0.36 * LIT[i]; r += (255 - r) * s; g += (168 - g) * s; b += (128 - b) * s; } else if (LIT[i] < 0) { s = -du * 0.34 * LIT[i]; r += (92 - r) * s; g += (72 - g) * s; b += (136 - b) * s; } } }
    for (l = 0; l < LEV; l++) { h = l / (LEV - 1) * 0.94; if (i === 35) h *= 1 - 0.6 * win; k = (l * NP + i) * 3; LUT[k] = r + (HZC[0] - r) * h; LUT[k + 1] = g + (HZC[1] - g) * h; LUT[k + 2] = b + (HZC[2] - b) * h; }
  }
  for (i = 1; i < 64; i++) QH[i] = Math.round(clamp(Math.pow(1 - Math.min(1, i / 24), 2.2) * 0.72 + HZ * (1.05 - i / 70) + 0.1 * (1 - w1.windy - w1.hail * 0.7) * (D + 0.4 * U), 0, 1) * (LEV - 1));
}
/* one row of the plane; the fraction of a pixel is shared by the whole row */
function row(q, off) {
  var m = GM[q], w = GW[q], i = Math.floor(off), f = off - i, lo = QH[q] * NP * 3, x, y, p, a, b, n, r, g, l, wa, gx = GX, ga = GA * (0.62 + 0.38 * Math.sin(q * 2.4 + t * 1.7)), gu = w1.windy * 0.34, c0 = GC[0], c1 = GC[1], c2 = GC[2];
  i = wrap(i, w);
  for (x = 0; x < W; x++) {
    y = HY + q + TL[x]; a = m[i]; b = m[i + 1]; if (++i >= w) i = 0; if (y > 63 || y < 0) continue; p = (y * W + x) * 3; wa = a > 12 && a < 16; a = lo + a * 3; b = lo + b * 3;
    r = LUT[a] + (LUT[b] - LUT[a]) * f; g = LUT[a + 1] + (LUT[b + 1] - LUT[a + 1]) * f; n = LUT[a + 2] + (LUT[b + 2] - LUT[a + 2]) * f;
    if (wa) { if (ga > 0.01) { l = ga * (1 - Math.abs(x - gx) / 20); if (l > 0) { r += (c0 - r) * l; g += (c1 - g) * l; n += (c2 - n) * l; } } }
    else if (gu > 0.01) { l = Math.sin((x + off * 0.4) / 15 + q / 7 + t * 2.1); if (l > 0.45) { l = (l - 0.45) * gu; r += (255 - r) * l; g += (255 - g) * l; n += (215 - n) * l; } }
    fb[p] = r; fb[p + 1] = g; fb[p + 2] = n;
  }
}
var GC = [255, 250, 220];
function land() { for (var q = 1; q <= QN; q++) row(q, S.d * q / 34 - 64); }
function blit(s, x0, y0, lev) { var x, y, p, k, d = s.d, w = s.w, lo = lev * NP * 3, xa = Math.max(0, -x0), xb = Math.min(w, W - x0), ya = Math.max(0, -y0), yb = Math.min(s.h, 64 - y0); for (y = ya; y < yb; y++) for (x = xa, p = ((y0 + y) * W + x0 + xa) * 3; x < xb; x++, p += 3) if ((k = d[y * w + x])) { k = lo + k * 3; fb[p] = LUT[k]; fb[p + 1] = LUT[k + 1]; fb[p + 2] = LUT[k + 2]; } }
function sx(X, q) { var L = RL * q / 34, v = wrap((X - S.d) * q / 34 + 64 + 90, L) - 90; return v; }
function things(q0, q1) {
  var i, e, x, y, g; for (i = 0; i < SP.length; i++) { e = SP[i]; if (e.q < q0 || e.q >= q1) continue; x = Math.round(sx(e.X, e.q)); if (x - (e.s.w >> 1) > W || x + (e.s.w >> 1) + 1 < 0) continue; y = HY + e.q + tl(x) + 1 - e.s.h; blit(e.s, x - (e.s.w >> 1), y, Math.round(QH[e.q] * 0.85)); if (e.X === 1330) lightH(x + 4, y); else if (NLIT > 0.3 && e.s.lit === undefined) e.s.lit = 0; if (N + U > 0.4 && (e.X === 470 || e.s.h === 11)) glow(x, y + e.s.h - 4, Math.min(13, e.s.w >> 1), '#ff9c48', 0.24 * NLIT * (1 - HZ)); }
  for (i = 0; i < BO.length; i++) { e = BO[i]; if (e[1] >= q0 && e[1] < q1) boat(e, i); }
}
/* the lighthouse turns: a wedge sweeps to one side, then the other */
function lightH(x, y) { var a = NLIT, u, s, L, j, w; if (a < 0.1) return; u = t * 0.7; s = Math.cos(u); glow(x - 1, y + 1, 4 + Math.round(3 * Math.max(0, Math.sin(u))), '#ffe8a0', a * (0.35 + 0.45 * Math.max(0, Math.sin(u)))); L = Math.round(Math.abs(s) * 46); for (j = 2; j < L; j++) { w = Math.round(j / 9); vl(x - 1 + (s > 0 ? j : -j), y - w + 1, w * 2 + 1, '#fff0b8', a * 0.34 * (1 - j / 48)); } }
/* sails on the sea: X, q, size */
var BO = [[1440, 12, 2], [1560, 17, 3], [1665, 24, 4], [1770, 14, 2], [1880, 29, 5], [1945, 18, 3], [1490, 31, 5]];
function boat(e, n) { var x = sx(e[0] + 9 * Math.sin(t * 0.02 + n), e[1]), y, k, i, z = e[2], lo = QH[e[1]] * NP * 3, c, h, away = w1.storm > 0.5 ? 1 : 0; if (x < -8 || x > W + 8) return; x = Math.round(x); y = HY + e[1] + tl(x); k = lo + K.sn * 3; c = [LUT[k], LUT[k + 1], LUT[k + 2]]; k = lo + K.sd * 3; h = [LUT[k], LUT[k + 1], LUT[k + 2]]; for (i = 0; i < z; i++) { if (!away) { hl(x + 1, y - 1 - i, Math.max(1, Math.round((z - i) * 0.8)), c); if (i < z - 1) hl(x - Math.max(1, (z - i) >> 1), y - 1 - i, Math.max(1, (z - i) >> 1), h); } } hl(x - (z >> 1), y, z + 1, A('#c85868')); if (N > 0.5) px(x, y - 1, '#ffd070'); hl(x - z - 3, y + 1, z + 2, SK[2], 0.35); }
/* thin torn crests on the open sea when it blows */
function caps() { var a = clamp((WD - 0.45) * 1.7, 0.3, 1), i, q, X, x, y, u, c; if (S.d < 1000 || S.d > 2350) return; c = mix(mix(SK[1], SK[2], 0.6), mix(mix(A('#ffffff'), '#ffffff', 0.5 * D + 0.25), SK[2], 0.2), sm((a - 0.3) / 0.4)); for (i = 0; i < 150; i++) { q = 5 + Math.floor(Math.pow(hsh(i * 3.3), 0.8) * 30); X = 1420 + hsh(i * 7.9) * 560; x = Math.round(sx(X, q)); if (x < -5 || x > W || X < seaL(q) + 30 || X > seaR(q) - 30) continue; u = (t * 0.33 + hsh(i * 5.1)) % 1; if (u > 0.7) continue; y = HY + q + tl(x); u = Math.sin(u / 0.7 * PI); hl(x, y, Math.max(1, Math.round(u * (1.4 + q / 5))), c, a * 0.9); if (q > 14) hl(x - Math.round(u * q / 5), y + 1, Math.round(u * q / 6), c, a * 0.4); } }

/* ---------- clouds below: five long banks that make a floor, and single islands ---------- */
var FQ = [3, 8, 14, 21, 30, 44];
/* each bank: long level tops, steps, now and then a leaning tower; no two alike, 420 pixels round */
function floorBuild() { FLR = []; for (var j = 0; j < 5; j++) { var T = new Int8Array(420), x = 0, h = 2, to, L, z = 0.45 + j * 0.2, i, n = 0; while (x < 420) { L = Math.round((7 + 22 * hsh(j * 31 + n * 3.1)) * (0.6 + j * 0.13)); to = Math.pow(hsh(j * 17 + n * 5.7), 1.6) * 8.5 * z; for (i = 0; i < L && x < 420; i++, x++) { h += clamp(to - h, -0.9, hsh(x * 1.7 + j) < 0.5 ? 1.6 : 0.4); T[x] = Math.round(h + (n1(x / 2.4, j + 60) - 0.5) * 1.5); } n++; } for (i = 0; i < 14; i++) T[419 - i] = Math.round(lerp(T[0], T[419 - i], i / 14)); FLR.push(T); } }
var CT = [[0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0]];
function cloudTones() { var hi, md, lo, f = w1.fog; hi = mix(mix(C('#ffffff'), mix(SK[2], '#ffb890', 0.45), U), mix(SK[2], '#f4fbff', 0.3), N); md = mix(mix(C('#e4f0fa'), '#dca4ac', U), mix(SK[1], SK[2], 0.72), N); lo = mix(mix(C('#bcd4ee'), '#9088bc', U), mix(SK[1], SK[2], 0.2), N); hi = mix(hi, mix(SK[2], '#ffffff', 0.4 * D + 0.1), f); md = mix(md, mix(SK[1], SK[2], 0.62), f); lo = mix(lo, mix(SK[0], SK[1], 0.62), f); CT = [null, hi, md, mix(md, lo, 0.6), lo, mix(lo, mix(SK[0], SK[1], 0.4), 0.45)]; }
function bank(j) {
  var s = S.fb[j], a = s.a, b = s.b, T = FLR[j], x, y, y0, y1, h, u, o = Math.floor(s.o), q = FQ[j], k, z, c1, c2, c3, c4, hz = [0.62, 0.36, 0.16, 0.05, 0][j], gl; if (a > W + 4 || b < -4) return; o = wrap(o, 420);
  c1 = mix(CT[1], HZC, hz); c2 = mix(CT[2], HZC, hz); c3 = mix(CT[3], HZC, hz); c4 = mix(CT[4], HZC, hz); y1 = HY + FQ[j + 1] + 3;
  for (x = Math.max(0, Math.floor(a)); x < W && x < b; x++) { u = x + o; if (u >= 420) u -= 420; h = T[u]; k = Math.min((x - a) / (26 + j * 5), (b - x) / (26 + j * 5)); if (k < 1) h = Math.round(h * k - (1 - k) * (q * 0.32 + 5) + 1.4 * n1(u / 2, 5)); y0 = HY + q - h + TL[x] - Math.round(S.lift * (0.6 + j * 0.25)); y = y1 + TL[x]; if (k < 0.6) y = Math.min(y, y0 + Math.round(k * 24) + (u % 5 === 0 ? 1 : 0)); if (y <= y0) continue; vl(x, y0, y - y0, c4); z = Math.min(y - y0, 5 + j + Math.round(4 * n1(u / 13, j + 9))); vl(x, y0, z, c3); z = Math.min(y - y0, 2 + (j >> 1) + Math.round((2 + j * 0.6) * n1(u / 8, j + 19))); vl(x, y0, z, c2); vl(x, y0, Math.min(y - y0, j > 3 ? 3 : j > 0 ? 2 : 1), c1);
    if (N * MOON > 0.1 || U * SUN > 0.1) { gl = (1 - Math.abs(x - GX) / 26) * (N * MOON + U * SUN); if (gl > 0) vl(x, y0, Math.min(y - y0, 3), GC, gl * 0.7); } }
}
/* fair-weather clouds at our height: level foot, stepped tops, light from the right. Three near and three farther ones, each group with its own speed; b = row of the foot under the horizon */
var IO = [
  { b: 18, w: 54, t: [[0, 11], [2, 9], [9, 8], [11, 5], [18, 4], [20, 1], [33, 0], [35, 3], [41, 4], [43, 8], [51, 9], [53, 11]] }, { b: 21, w: 46, t: [[0, 11], [2, 7], [8, 6], [10, 2], [20, 1], [22, 5], [30, 6], [32, 4], [38, 4], [40, 8], [44, 9], [45, 11]] }, { b: 16, w: 50, t: [[0, 11], [2, 9], [12, 9], [14, 6], [23, 5], [25, 1], [36, 0], [38, 2], [42, 3], [44, 7], [48, 8], [49, 11]] },
  { b: 9, w: 36, t: [[0, 7], [1, 5], [7, 5], [9, 2], [18, 1], [20, 3], [27, 3], [29, 5], [34, 6], [35, 7]] }, { b: 11, w: 30, t: [[0, 7], [1, 5], [10, 5], [12, 1], [21, 0], [22, 3], [28, 5], [29, 7]] }, { b: 8, w: 42, t: [[0, 6], [1, 4], [10, 4], [12, 3], [20, 3], [22, 0], [31, 0], [33, 3], [40, 5], [41, 6]] }], IG = [[4.6, 90], [2.3, 84]];
function islBuild() { ISL = IO.map(function (e, n) { var h = 0, x, y, d, r, T = [], s; for (x = 0; x < e.t.length; x++) h = Math.max(h, e.t[x][1]); h += n < 3 ? 5 : 3; s = { w: e.w, h: h, d: new Uint8Array(e.w * h) }; for (x = 0; x < e.w + 6; x++) T[x] = x < e.w ? Math.max(0, Math.round(poly(e.t, x) + 1.5 * (n1(x / 2.4, n + 80) - 0.5))) : h - 2; for (x = 0; x < e.w; x++) for (y = T[x]; y < h; y++) { if (y > h - 3 && (x < 3 + (y - h + 3) * 2 || x > e.w - 4 - (y - h + 3) * 2)) continue; r = (y - T[x]) / (h - T[x]); d = r * 0.5 + y / h * 0.3 + 0.34 * (1 - x / e.w) + 0.24 * (n1(x / 4.5, n + 50) - 0.5) + 0.12 * clamp((T[x] - T[x + 4]) / 4, -1, 1); s.d[y * e.w + x] = y > h - 3 ? 5 : d < 0.42 ? 1 : d < 0.6 ? 2 : d < 0.78 ? 3 : 4; } return s; }); }
function island(i) { var s = ISL[i], x0 = Math.round(S.is[i]), q = IO[i].b, y0, x, y, k, c, hz = i > 2 ? 0.2 : 0, T, d = s.d, p; if (x0 > W || x0 + s.w < 0) return; T = [0, 1, 2, 3, 4, 5].map(function (m) { return m ? mix(CT[m], HZC, hz) : 0; }); y0 = HY + q - s.h + tl(x0 + s.w / 2); for (y = 0; y < s.h; y++) for (x = 0; x < s.w; x++) if ((k = d[y * s.w + x])) { if (x0 + x < 0 || x0 + x >= W || y0 + y > 63) continue; c = T[k]; p = ((y0 + y) * W + x0 + x) * 3; fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; } }
/* their shadows lie on the country to the left of and below them */
function shades() { var i, s, x0, y, x, k, p, n, a = 0.4 * (D + U * 0.75 + N * 0.5) * sm(S.iw * 2), yy; if (a < 0.02) return; for (i = 0; i < 6; i++) { s = ISL[i]; if (S.is[i] > W + 24 || S.is[i] + s.w < -10) continue; x0 = Math.round(S.is[i] - (i < 3 ? 14 : 7)); n = i < 3 ? 6 : 3; for (y = 0; y < n; y++) { k = Math.round(s.w * 0.34 * Math.pow(Math.abs((y + 0.5) / n * 2 - 1), 1.6) + 4 * n1(y * 1.7, i + 3)); for (x = k; x < s.w - k; x++) { if (x0 + x < 0 || x0 + x >= W) continue; yy = HY + IO[i].b + (i < 3 ? 5 : 4) + y + TL[x0 + x]; if (yy > 63) continue; p = (yy * W + x0 + x) * 3; fb[p] *= 1 - a; fb[p + 1] *= 1 - a * 0.85; fb[p + 2] *= 1 - a * 0.5; } } } }

/* ---------- sky ---------- */
function streaks(n, a, col, y0, y1, th, sd) { for (var i = 0; i < n; i++) { var L = 34 + hsh(i * 3 + sd) * 44, x = wrap(i * 47 + hsh(i + sd) * 40 - S.cl * (1.4 + hsh(i * 7) * 1.2), 190) - 60, y = y0 + (y1 - y0) * hsh(i * 5.3 + sd), b, c; for (b = 0; b < L; b++) { c = th * Math.pow(Math.sin(b / L * PI), 0.8) * (0.5 + n1(b / 9, i + sd)); if (c > 0.4) vl(Math.round(x + b), Math.round(y), Math.round(c), col, a); } } }
var EDGE = { rain: [[0, 17], [40, 16], [70, 13], [100, 11], [128, 14]], downpour: [[0, 22], [128, 21]], hail: [[0, 17], [60, 15], [84, 12], [104, 6], [128, 3]], sleet: [[0, 17], [60, 15], [90, 16], [128, 12]], snow: [[0, 15], [70, 11], [128, 9]], storm: [[0, 20], [50, 18], [74, 19], [90, 16], [110, 17], [128, 14]] };
function sheet(n, a, c, c2, amp) { var p = EDGE[n], x, y, u; if (a < 0.02) return; for (x = 0; x < W; x++) { y = Math.round(poly(p, x) + amp * (n1((x + S.cl * 1.6) / 15, 31) - 0.5) + 0.4 * amp * (n1((x + S.cl * 1.6) / 4, 32) - 0.5) - (1 - sm(a)) * 26); if (y < 1) continue; vl(x, 0, y, c); u = Math.round(1.6 + 2 * n1((x + S.cl) / 19, 9)); vl(x, y - u, u, c2); } }
function sky() {
  var y, x, q, c, a, i;
  for (y = 0; y < HY + 8; y++) { q = Math.min(1, y / HY) * 2; c = q < 1 ? mix(SK[0], SK[1], q) : mix(SK[1], SK[2], q - 1); hl(0, y, W, c); }
  a = N * clamp(w1.clear + w1.partly * 0.7 + w1.windy * 0.8 + w1.hail * 0.3, 0, 1); if (a > 0.05) for (i = 0; i < 40; i++) if (Math.abs(hsh(i * 17.3 + 4) * W - MX) > 9 || a * MOON < 0.3) px(Math.floor(hsh(i * 17.3 + 4) * W), Math.floor(hsh(i * 29.7 + 8) * 19), i % 6 ? '#c0ccff' : '#ffffff', a * (0.35 + 0.4 * hsh(i) + 0.15 * Math.sin(t * 0.8 + i)));
  /* evening sun straight ahead over the bow, at one fixed spot */
  a = SUN * (1 - N) * (1 - sm(w1.lightning * 2)) * sm(U * 1.4); y = SYU + tl(SXU) - Math.round(D * 22) + Math.round(N * 12) - Math.round((1 - clamp((SUN - 0.3) * 2, 0, 1)) * 34); if (a > 0.03) { glow(SXU, y, 30, mix('#ffb040', mix(SK[2], '#ff9040', 0.4), 0.5), 0.36 * a); disc(SXU, y, 5, mix(SK[2], '#fffce0', clamp(a * 1.3, 0, 1))); }
  a = N * MOON; if (a > 0.03) { y = MY + tl(MX) + Math.round((1 - N) * 20); glow(MX, y, 15, '#8cacf0', 0.36 * a * (1 - sm(w1.lightning * 2))); disc(MX, y, 4, mix(mix(SK[1], SK[2], 0.5), '#fffae0', clamp(MOON * 1.3, 0, 1)), (1 - sm(w1.lightning * 2))); if (MOON > 0.6 && w1.lightning < 0.2) { rect(MX - 2, y - 2, 2, 2, '#e4dcc4'); px(MX + 1, y + 2, '#e4dcc4'); px(MX + 2, y, '#ece4cc'); } }
  c = mix(SK[2], '#ffffff', 0.55); if (U > 0.3) c = mix(c, '#ffc890', 0.5 * U);
  a = w1.clear * 0.6 + w1.partly * 0.7; if (a > 0.03) streaks(4, a, c, 6, 19, 1.4, 3);
  a = w1.windy; if (a > 0.03) streaks(7, 0.75 * a, c, 2, 19, 1.7, 9);
  a = w1.cloudy; if (a > 0.03) { streaks(7, 0.5 * a, mix(SK[0], '#34405c', 0.16), 0, 17, 2.8, 5); streaks(3, 0.5 * a, mix(SK[2], '#ffffff', 0.3), 14, 19, 1.5, 15); }
  sheet('rain', w1.rain, mix(SK[0], SK[1], 0.2), mix(SK[0], SK[2], 0.24), 4); if (w1.rain > 0.03) streaks(5, 0.5 * w1.rain, mix(SK[0], '#142040', 0.18), 0, 12, 3.2, 7);
  sheet('downpour', w1.downpour, mix(SK[0], SK[1], 0.35), mix(SK[0], SK[2], 0.3), 3);
  sheet('hail', w1.hail, mix(SK[0], '#3c5888', 0.35), mix(SK[0], mix(SK[2], '#ffffff', 0.3), 0.5), 5);
  sheet('sleet', w1.sleet, mix(SK[0], SK[1], 0.2), mix(SK[0], SK[2], 0.3), 5);
  sheet('snow', w1.snow, mix(SK[0], SK[1], 0.4), mix(SK[1], SK[2], 0.3), 4);
  a = w1.storm; sheet('storm', a, mix(SK[0], '#142030', 0.16), mix(SK[0], SK[2], 0.24), 4); if (a > 0.3) { streaks(5, 0.55 * a, mix(SK[0], '#0c1828', 0.35), 1, 13, 3.6, 17); streaks(3, 0.5 * a, mix(SK[0], SK[1], 0.45), 5, 15, 2, 27); if (fl > 0.02) glow(76, 10, 26, '#e8f0ff', fl * 0.8); }
  if (S.sfr.on) STORMF.draw(S.sfr, fb, 128, 64, [D, U, N], SK, null, null);
}
/* mountains at the edge of the world */
function ridge() { var x, u, h, c = mix(mix(SK[1], A('#7088c8'), 0.5), SK[2], 0.25), s = mix(c, '#ffffff', 0.3 + 0.4 * cv), o = S.d * 0.035; for (x = 0; x < W; x++) { u = x + o; h = Math.round(1 + 4.6 * Math.pow(n1(u / 21, 41), 1.8) + 1.3 * n1(u / 5, 42)); vl(x, HY + TL[x] - h, h + 2, c); if (h > 3) vl(x, HY + TL[x] - h, h > 4 ? 2 : 1, s); } }
function rainbow() { var a = S.rb * D, cols = ['#ff6c6c', '#ffb850', '#fff080', '#70d890', '#68b0ff', '#b088f4'], x, i, r, d, y; if (a < 0.02) return; for (x = 0; x < 84; x++) for (i = 0; i < 6; i++) { r = 45 - i; d = r * r - (x - 36) * (x - 36); if (d < 0) continue; y = Math.round(62 - Math.sqrt(d)); if (y < 54) px(x, y, cols[i], a * 0.5 * clamp((54 - y) / 12, 0, 1)); } }

/* ---------- beside us ---------- */
function other() {
  var e = S.o, x0 = Math.round(e.x), y0 = Math.round(e.y + Math.sin(t * 0.5) * (0.8 + WD) + tl(x0) * 0.6), fz = clamp(w1.fog * (0.34 + 0.4 * sm(0.5 + 0.9 * Math.sin(t * 0.19 + 2.4))) + pr.downpour * 0.25 + pr.snow * 0.15, 0, 0.94), x, y, h, q, c, Z = function (col) { return fz > 0.01 ? mix(A(col), HZC, fz) : A(col); }, K1, K2, K3, fn, f2, bl, rim, lit = function (h) { h = C(h); return [h[0] * DAMB[0] / 255, h[1] * DAMB[1] / 255, h[2] * DAMB[2] / 255]; };
  if (x0 < -28 || x0 > W + 28) return; K1 = mix(lit('#fff4dc'), HZC, fz); K2 = Z('#ffa468'); K3 = Z('#e06c60'); fn = Z('#48a0b4'); f2 = Z('#347c98');
  if (U > 0.2) { c = 0.5 * U * SUN * (1 - fz); K3 = mix(K3, '#ffb070', c); K2 = mix(K2, '#ffb868', c * 0.6); K1 = mix(K1, '#ffd8a8', c * 0.9); }
  rim = mix(mix(K1, '#ffffff', 0.35 + 0.4 * D), N > 0.5 ? '#c8dcff' : '#fff4c8', (0.6 * U + 0.55 * N) * (0.35 + 0.65 * Math.max(SUN, MOON))); rim = mix(rim, K1, w1.fog);
  for (y = 0; y < 6; y++) { hl(x0 - 21 + (y >> 1), y0 - 8 + y, 6, fn); hl(x0 - 21 + (y >> 1), y0 + 8 - y, 6, f2); } rect(x0 - 22, y0 - 1, 5, 2, fn);
  for (x = -18; x <= 18; x++) { q = x < 0 ? 1 - Math.pow(-x / 19, 2.2) * 0.86 : Math.sqrt(1 - Math.pow(x / 18.6, 2.4)); h = Math.round(7 * q); for (y = -h; y <= h; y++) px(x0 + x, y0 + y, y < -h * 0.3 ? K1 : y < h * 0.42 ? K2 : K3); if (h > 0) px(x0 + x, y0 - h, rim); if (x > 15) px(x0 + x, y0 - h + 1, rim); if (cv > 0.2 && h > 1) vl(x0 + x, y0 - h, cv > 0.6 && h > 4 ? 2 : 1, A('#ffffff')); }
  vl(x0 - 6, y0 + 7, 3, K3); vl(x0 + 7, y0 + 7, 3, K3); rect(x0 - 8, y0 + 9, 18, 4, Z('#8c5c84')); hl(x0 - 7, y0 + 13, 15, Z('#6c4870')); hl(x0 - 6, y0 + 10, 14, mix(Z('#c4ecf4'), '#ffdc88', NLIT * (1 - fz) * 0.9)); hl(x0 - 6, y0 + 11, 14, mix(Z('#94c4dc'), '#ffb868', NLIT * (1 - fz) * 0.9));
  q = Math.sin(t * 11) * 2; vl(x0 - 10, y0 + 11 - Math.abs(q), 1 + Math.abs(q) * 2, Z('#f4ecf0'), 0.75);
  /* it greets with its lamp: two slow blinks */
  u = (t % 7) / 7; bl = Math.max(sm(1 - Math.abs(u - 0.12) / 0.07), sm(1 - Math.abs(u - 0.3) / 0.07)); var u; px(x0 + 12, y0 + 11, mix(Z('#ffe8b0'), '#ffffff', bl)); if (bl > 0.05) { glow(x0 + 12, y0 + 11, 9, '#ffe8a0', bl * (0.55 + 0.4 * (U + N))); rect(x0 + 11, y0 + 10, 2, 2, '#fffbe0', bl); }
}
var GO = { big: [['....ww..........', '....www.........', '.....wwww.......', '.....wwwwww.....', 'tt.bbbbbbbb..hh.', '.tbbbbbbbbbnnhho', '...vvvvvvv......'], ['tt.bbbbbbbb..hh.', '.wwwwwwwwbbnnhho', '..wwwwwwwvv.....'], ['tt.bbbbbbbb..hh.', '.tbbwwwwwbbnnhho', '...vwwwwwv......', '...wwwww........', '..wwww..........', '..ww............']],
  small: [['...ww.......', '...www......', '....www.....', 't.bbbbbb.hh.', '.tbbbbbnnhho', '...vvvv.....'], ['t.bbbbbb.hh.', '.wwwwwwnnhho', '..wwwwv.....'], ['t.bbbbbb.hh.', '.tbwwwbnnhho', '..vwwwv.....', '..www.......', '..ww........']] };
function goose(x, y, v, ph) {
  var u = (t * (v === 1 || v === 3 ? 2.3 : 2) + ph) % 1, fr = u < 0.28 ? 0 : u < 0.45 ? 1 : u < 0.78 ? 2 : 1, g = GO[v === 1 || v === 3 ? 'small' : 'big'][fr], b = ['#fffaf4', '#ffffff', '#f4ecf4', '#fff6ec', '#f4f0ff'][v], pal = { b: A(b), n: A(v === 2 ? '#fff4ec' : b), h: A(v === 0 ? '#8c7494' : v === 2 ? '#6c5c80' : b), w: A(['#5c5c84', '#746c90', '#4c5078', '#645878', '#8488b0'][v]), v: A('#ffffff'), t: A(v === 3 ? '#ffffff' : '#6c5c80'), o: A('#ff9040') };
  spr(g, pal, Math.round(x) - 8, Math.round(y - Math.cos(u * TAU) * 0.6) - (fr === 0 ? (g.length === 7 ? 4 : 3) : 0), false);
}
function geese() { var i, g = S.g; if (g < -10 || g > 190) return; [[0, 0, 2], [-16, -5, 1], [-19, 6, 0], [-34, -8, 2]].forEach(function (q, v) { goose(g + q[0] + Math.sin(t * 0.31 + v * 1.7) * 1.4, 31 + q[1] * 0.9 + Math.sin(t * 0.43 + v * 2), v, v * 0.37); }); }
/* engine on its struts, propeller behind it: a turning disc with two soft gleams */
function engine() {
  var x, y, q, a, g, sp = 1 - 0.55 * w1.lightning, ps = R('#7c6480', 0), c1, c2, i, j; line(15, 13, 16, 27, ps); line(26, 13, 23, 27, ps); line(26, 13, 17, 27, R('#a08cac', 0));
  for (i = 0; i < 4; i++) { q = (t * 0.5 + i / 4) % 1; a = 0.42 * (1 - q); y = Math.round(33 - q * 4 + Math.sin(i * 3 + t) * 1.2); rect(Math.round(4 - q * 14), y, 4 + Math.round(q * 4), 2, '#f4f4fa', a); hl(Math.round(2 - q * 14), y + 2, 3 + Math.round(q * 3), '#f4f4fa', a * 0.6); }
  c1 = R('#54a4b0', 0); c2 = R('#38788c', 0); rect(13, 27, 13, 9, c1); rect(12, 28, 16, 6, c1); rect(13, 33, 13, 3, c2); hl(13, 27, 13, R('#a4dcd8', 0)); rect(25, 28, 2, 7, R('#ffd060', 0)); rect(27, 29, 2, 5, R('#d8a048', 0)); vl(17, 28, 7, c2); vl(21, 28, 7, c2); rect(9, 30, 4, 3, R('#ffd060', 0)); if (cv > 0.4) hl(13, 26, 13, R('#ffffff', 0)); if (U * SUN > 0.1) vl(28, 29, 5, '#ffd890', U * SUN);
  for (y = -12; y <= 12; y++) for (x = -4; x <= 4; x++) { q = x * x / 18 + y * y / 150; if (q > 1) continue; g = Math.atan2(y / 12, x / 4.2) - t * 3.6 * sp; g = Math.pow(Math.abs(Math.cos(g * 1.5)), 6); px(8 + x, 31 + y, R(q > 0.74 ? '#fff0c8' : '#fcf4ec', 0), 0.26 + 0.44 * g + (q > 0.74 ? 0.26 : 0)); }
  rect(7, 30, 3, 3, R('#c89448', 0)); px(8, 30, R('#fff0b0', 0));
}
/* we fly into a cloud: a torn wall comes from ahead, all is white, then it falls behind and the light bursts back */
function plunge() {
  var p = S.pl, x, y, u, a, b, k, c1, c2, c3; if (p > 150 || p < -210) return; c1 = CT[1]; c2 = CT[2]; c3 = CT[3];
  for (y = 0; y < 56; y++) { a = p + 20 * n1(y / 7, 3) + 7 * n1(y / 2.2, 4) + (y - 28) * 0.35; b = p + 170 + 18 * n1(y / 6, 5) + 8 * n1(y / 1.9, 6) - (y - 28) * 0.3; for (x = Math.max(0, Math.round(a)); x < W && x < b; x++) { u = x - p; k = n1(u / 34 + y * 0.05, 7) * 0.7 + n1(u / 13 - y * 0.12, 8) * 0.3 + (y - 28) * 0.006 - 0.2 * clamp(1 - (b - x) / 26, 0, 1); px(x, y, k < 0.4 ? c1 : k < 0.58 ? c2 : c3); } }
}
/* torn rags of cloud rush by when it blows */
function rags() { var a = Math.max(w1.windy * 0.9, w1.storm), i, x, y, w, b, h, c, c2, z; if (a < 0.05) return; c = mix(mix(CT[1], SK[0], w1.storm * 0.62), SK[2], 0.12); c2 = mix(c, SK[0], 0.28); for (i = 0; i < 4; i++) { if (hsh(i * 3.7 + 1) > a) continue; w = 34 + hsh(i * 2.9) * 30; x = Math.round(150 - ((t * (26 + 9 * hsh(i)) + i * 71) % 290)); y = [27, 40, 19, 34][i] + tl(64); for (b = 0; b < w; b++) { if (x + b < 0 || x + b >= W) continue; z = Math.pow(Math.sin((b + 0.5) / w * PI), 0.7); h = Math.round(z * (1.2 + 3.4 * n1(b / 7, i + 3)) + 0.7 * n1(b / 2, i)); if (h < 1) continue; z = y - Math.round(h * 0.6 + 2 * n1(b / 11, i + 8)); vl(x + b, z, h, c, 0.86); if (h > 2) vl(x + b, z + h - 1, 1, c2, 0.86); } } }

/* ---------- what falls ---------- */
function falling() {
  var i, q, n, x, y, a, c = mix(SK[2], '#ffffff', 0.7), c2 = mix(SK[1], '#ffffff', 0.4), j;
  a = pr.rain; for (i = 0; i < 40 * a; i++) { q = t * 1.05 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * 140 - q * 12; for (j = 0; j < 5; j++) px(x + j * 0.25, q * 66 - j, i & 1 ? c : c2, 0.55 - j * 0.08); }
  a = pr.storm; for (i = 0; i < 54 * a; i++) { q = t * 1.6 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * 200 - q * 66; for (j = 0; j < 6; j++) px(x + j * 1.05, q * 66 - j, i & 1 ? c : c2, 0.6 - j * 0.08); }
  a = pr.downpour; for (i = 0; i < 40 * a; i++) { q = t * 1.5 + hsh(i * 3.1); n = Math.floor(q); q -= n; vl(hsh(i * 5.3 + n * 1.7) * W, q * 74 - 10, 8, i & 1 ? c : c2, 0.4); }
  a = pr.sleet; for (i = 0; i < 44 * a; i++) { q = t * (i & 1 ? 0.85 : 0.5) + hsh(i * 3.7); n = Math.floor(q); q -= n; x = hsh(i * 5.9 + n * 1.3) * 146 - q * 20; y = q * 60; if (i & 1) { px(x, y, c, 0.7); px(x, y - 1, c, 0.6); px(x + 1, y - 2, c, 0.5); } else rect(x, y, 2, 2, '#f4f8ff', 0.9); }
  a = pr.snow; for (i = 0; i < 52 * a; i++) { q = hsh(i * 3.9) + t * (0.1 + 0.07 * hsh(i * 2)); n = Math.floor(q); q -= n; x = wrap(hsh(i * 9.7 + n) * W + Math.sin(t * 0.7 + i) * 3 - q * 20 - t * 3, W); rect(Math.round(x), Math.round(q * 62), i % 3 ? 1 : 2, i % 3 ? 1 : 2, '#ffffff'); }
}
/* driven in under the bag: flakes over the bow, hail that hops on rail and planks */
function onDeck() {
  var i, q, n, x, y, a, j, v, sf; a = pr.snow; for (i = 0; i < 12 * a; i++) { q = hsh(i * 4.9) + t * 0.13; n = Math.floor(q); q -= n; x = 70 + hsh(i * 8.7 + n) * 62 - q * 16; y = 16 + q * (DK[clamp(Math.round(x), 0, 127)] - 10); rect(Math.round(x), Math.round(y), i & 1 ? 1 : 2, i & 1 ? 1 : 2, '#ffffff'); }
  a = pr.hail; for (i = 0; i < 44 * a; i++) { q = t * 0.72 + hsh(i * 4.7); n = Math.floor(q); q = (q - n) / 0.72; x = hsh(i * 7.3 + n * 2.1) * W; j = clamp(Math.round(x), 0, 127); sf = i % 5 === 0 ? RT[j] - 2 : DK[j] + 1 + Math.floor(hsh(i * 3 + n) * (62 - DK[j])); v = hsh(i + n * 5) - 0.6; if (q < 0.4) { y = sf - (0.4 - q) * 130; x += (0.4 - q) * 24; } else if (q < 0.85) { j = (q - 0.4) / 0.45; y = sf - Math.sin(j * PI) * 9; x += v * 14 * j; } else { j = (q - 0.85) / 0.54; y = sf - Math.max(0, Math.sin(j * 2 * PI)) * 3; x += v * (14 + 7 * j); } if (y < EY[clamp(Math.round(x), 0, 127)]) continue; rect(Math.round(x), Math.round(y), 2, 2, '#ffffff'); }
}
/* water leaves the lower edge of the bag */
function drips() {
  var i, q, x, u, y, n, a = Math.max(wet, slu * 0.8) * (1 - pr.downpour), c = mix(SK[2], '#ffffff', 0.72); if (a > 0.04) for (i = 0; i < 15; i++) { q = (t * (0.75 + 0.3 * hsh(i)) + i * 0.29) % 1; x = 3 + i * 7 - (i & 1) * 2; if (hsh(i * 2.2) < a * 1.1) { vl(x - Math.round(q * 3), EY[x] + q * q * 44, 2 + Math.round(q * 2), c, 0.85); if (q < 0.2) px(x, EY[x], c); } }
  a = pr.downpour; if (a > 0.02) for (i = 0; i < 26; i++) { if (hsh(i * 4.1) > a * 1.05) continue; x = 1 + i * 4 - (i % 3); if (x > 100) break; y = EY[x]; for (n = 0; n < 4; n++) { u = (t * 0.9 + hsh(i * 2.7) + (n + 0.4 * hsh(n + i * 5)) / 4) % 1; vl(x - Math.round(u * 2), y + u * u * 50, 3 + Math.round(u * (4 + 5 * hsh(i + n * 7))), c, 0.8 - 0.35 * u); } px(x, y, '#ffffff', 0.7); }
}

/* ---------- the ship ---------- */
var EY = [], RT = [], DK = [], EM = null;
(function () { var x, y, e, g, c, r; EM = new Uint8Array(W * 16); for (x = 0; x < W; x++) { e = x < 93 ? 14.4 * Math.sqrt(1 - Math.pow(x / 93, 2.8)) : 0; EY[x] = Math.round(e); RT[x] = Math.round(x <= 112 ? 45 - 7 * Math.pow(x / 112, 2.4) : 38 + (x - 112) * 0.75); DK[x] = Math.round(x <= 112 ? 55 - 8 * Math.pow(x / 112, 2.4) : 47 + (x - 112)); }
  /* 1 coral gore, 2 pale gore, 3 seam, 4 rib, 5 lower rim, 6 stitch */
  for (x = 0; x < 93; x++) for (y = 0; y < EY[x]; y++) { e = EY[x]; g = y / Math.max(3, 14.4 * Math.sqrt(1 - Math.pow(x / 93, 2.8))); c = g < 0.3 ? 1 : g < 0.68 ? 2 : 1; r = (x + (e - y) * 0.5 + 3) % 17; if (r < 1) c = 4; if (y >= e - 1) c = 5; else if (e > 5 && (Math.abs(y - Math.round(e * 0.3)) < 0.5 || Math.abs(y - Math.round(e * 0.68)) < 0.5)) c = x % 3 ? 3 : 6; EM[y * W + x] = c; } })();
function bag() {
  var x, y, k, c, L, s, p, T = [], g = N * MOON, u = Math.max(U * SUN, g * 0.7), rip = w1.windy + w1.storm * 0.7, q; for (L = 0; L <= 24; L++) T[L] = [0, R('#e87860', L / 48), R('#f6b494', L / 48), R('#d06858', L / 48), R('#cc6c60', L / 48), R('#a84c5c', L / 48), R('#ffd8b8', L / 48)];
  s = N > 0.5 ? C('#b8ccff') : C('#ffc878');
  for (x = 0; x < 93; x++) { for (y = 0; y < EY[x]; y++) { L = clamp(Math.round((x + y * 1.5 - 60) / 2), 0, 24); q = rip > 0.05 ? rip * 0.045 * (1 + Math.sin((x + (EY[x] - y) * 1.6) / 6 + t * 2.6)) : 0; k = EM[y * W + x]; c = T[L][k]; if (q && k < 4) c = [c[0] * (1 - q), c[1] * (1 - q), c[2] * (1 - q)]; if (u > 0.05 && y > EY[x] - 6 && x > 58) c = mix(c, s, u * 0.6 * clamp((x - 58) / 34, 0, 1) * (1 - (EY[x] - y) / 8)); p = (y * W + x) * 3; fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; } }
  if (slu > 0.05) for (x = 2; x < 100; x += 3) { k = Math.round(slu * (1 + 4.4 * hsh(x * 3.3))); if (k > 0) vl(x, EY[x], k, R('#eaf8ff', 0.2)); }
  if (w1.lightning > 0.1) for (x = 60; x < 93; x++) if (EY[x]) px(x, EY[x] - 1, '#fff4d8', w1.lightning * (0.25 + 0.6 * fl));
}
var RP = [[31, 43, 14, 44], [66, 79, 11, 42], [84, 100, 6, 39]];
function ropes() { var i, r, j, y, x, ro = R('#ecc89c', 0.3), hum = Math.max(0, w1.windy - 0.3) + w1.storm * 0.6; for (i = 0; i < RP.length; i++) { r = RP[i]; line(r[0], r[2], r[1], r[3], ro); rect(r[0] - 1, r[2] - 1, 3, 1, R('#ffd060', 0.3)); if (hum > 0.1) { /* the rope hums: a pale twin beside it */ for (j = 5; j < r[3] - r[2] - 5; j++) { x = r[0] + (r[1] - r[0]) * j / (r[3] - r[2]) + (Math.sin(t * 9 + i * 2) > 0 ? 1 : -1); px(Math.round(x), r[2] + j, ro, 0.4 * Math.min(1, hum) * Math.sin(j / (r[3] - r[2]) * PI)); } } if (slu > 0.4) for (y = r[2] + 4; y < r[3] - 2; y += 5) vl(Math.round(lerp(r[0], r[1], (y - r[2]) / (r[3] - r[2]))), y, 2, R('#f0fbff', 0.4)); if (cv > 0.5) for (y = r[2] + 5; y < r[3] - 1; y += 4) px(Math.round(lerp(r[0], r[1], (y - r[2]) / (r[3] - r[2]))), y, R('#ffffff', 0.4)); } }
var BX = [4, 20, 36, 51, 66, 92, 101];
function deck() {
  var x, y, i, q, c, L, e1, k, a, D1 = '#ecb498', D2 = '#e0a48c', D3 = '#c48880', sh;
  for (x = 0; x < W; x++) { L = Lx(x, 58); c = R(D1, L); e1 = R(D3, L); for (y = DK[x]; y < H; y++) { /* planks run together at the stem */ q = (y - DK[x]) / (66 - DK[x]); k = Math.floor(q * 3.4 + (x > 112 ? (x - 112) * 0.04 : 0)); px(x, y, k & 1 ? R(D2, L) : c); } for (i = 1; i < 4; i++) { y = Math.round(DK[x] + (66 - DK[x]) * i / 3.4); if (y < H) px(x, y, e1, 0.7); } px(x, DK[x], R('#a87880', L)); }
  /* long shadows of posts and ropes, away from sun or moon */
  a = 0.3 * Math.max(U * SUN, N * MOON * 0.8); if (a > 0.02) { sh = N > 0.5 ? '#101840' : '#58244c'; for (i = 0; i < 8; i++) { x = i === 7 ? 111 : BX[i]; for (y = DK[x] + 1; y < H; y++) hl(x - Math.round((y - DK[x]) * (1.1 + (112 - x) * 0.012)) - S.sw * 2, y, 2, sh, a); } }
  if (D * SUN > 0.3) for (y = 57; y < H; y++) hl(0, y, W, '#4c3060', 0.05 * (y - 56) * D * SUN * 0.3);
  if (wet > 0.02) wetDeck(); if (pr.downpour > 0.05) flow(); if (Math.max(pr.downpour, pr.rain * 0.4, pr.storm * 0.6) > 0.05) splash(); if (slu > 0.02) slush(); if (cv > 0.02) snowDeck(); if (ha > 0.02) hailDeck();
}
function wetDeck() { var x, y, i, q, k, n, a, sk = mix(SK[1], '#ffffff', 0.2); if (wet > 0.02) for (x = 0; x < W; x++) for (y = DK[x] + 1; y < H; y++) { q = n1(x / 10 + y * 1.3, 60 + (y >> 1)) + pr.downpour * 0.4; if (q > 0.5) px(x, y, mix(sk, '#ffd890', LMP * 0.55 * clamp(1 - Math.abs(x - 108) / 34, 0, 1)), 0.5 * wet); } }
function flow() { var x, y, i, q, k, n, a; a = pr.downpour; if (a > 0.05) for (i = 0; i < 16 * a; i++) { q = (t * 0.55 + hsh(i * 2.3)) % 1; x = Math.round(118 - q * 130); y = 57 + (i % 7); if (x > 0 && y > DK[clamp(x, 0, 127)] + 1) hl(x, y, 5 + (i % 4), '#f4fcff', 0.5); } }
function splash() { var x, y, i, q, k, n, a; a = Math.max(pr.downpour, pr.rain * 0.4, pr.storm * 0.6); if (a > 0.05) for (i = 0; i < 16 * a; i++) { q = t * 1.9 + hsh(i * 2.9); n = Math.floor(q); q -= n; x = Math.floor(hsh(i * 7.7 + n * 1.9) * 126); y = DK[x] + 1 + Math.floor(hsh(i * 3.1 + n) * (62 - DK[x])); if (q < 0.5) { px(x - 1, y - 1, '#f0faff'); px(x + 1, y - 1, '#f0faff'); } else hl(x - 1, y, 3, '#f0faff', 0.8 * (1 - q)); } }
function slush() { var x, y, i, q, k, n, a; if (slu > 0.02) for (x = 0; x < W; x++) for (y = DK[x] + 1; y < H; y++) { q = n1(x / 8 + y * 0.6, 70 + (y >> 1)) + (x > 84 ? 0.1 : 0); if (q > 1.05 - slu * 0.62) px(x, y, R(q > 1.2 - slu * 0.62 ? '#f0f6fc' : '#b8c8dc', 0.3)); } }
function snowDeck() { var x, y, i, q, k, n, a; if (cv > 0.02) for (x = 0; x < W; x++) { k = Math.round(cv * (2.5 * clamp((x - 70) / 42, 0, 1) * (x > 112 ? 0.6 : 1) + 1.2 * n1(x / 7, 14))); for (y = DK[x] - k; y < H; y++) if (y <= DK[x] || n1(x / 9 + y * 0.4, 80 + (y >> 1)) < cv * 1.2) px(x, y, R(y < DK[x] + 2 || !(y % 3) ? '#fbfdff' : '#e4ecfa', Lx(x, y) * 0.7)); } }
function hailDeck() { var x, y, i, q, k, n, a; if (ha > 0.02) for (i = 0; i < 110; i++) if (hsh(i * 1.9) < ha) { x = Math.floor(Math.pow(hsh(i * 5.7), i & 1 ? 0.5 : 1) * 126); y = DK[x] + 1 + Math.floor(Math.pow(hsh(i * 3.3), i % 3 ? 1.8 : 0.8) * (62 - DK[x])); rect(x, y, 2, 1, i & 3 ? R('#ffffff', 0.4) : '#ffffff'); } }
function rail() {
  var i, x, y, h, L, g = R('#fff0a8', 0.2), b, d, u, a, X = BX.concat([118, 125]);
  for (i = 0; i < X.length; i++) { x = X[i]; y = RT[x]; h = DK[x] - y; L = Lx(x, y); rect(x, y + 2, 2, h - 1, R('#c89448', L)); rect(x - 1, y + 4, 4, Math.max(2, Math.round(h * 0.4)), R('#ffd060', L)); vl(x + 2, y + 4, Math.max(2, Math.round(h * 0.4)), R('#fff4c0', L)); }
  a = Math.max(U * SUN, N * MOON * 0.6); for (x = 0; x < W; x++) { L = Lx(x, 42); g = R('#fff0a8', L); b = R('#ffd060', L); d = R('#c48c50', L); y = RT[x]; if (a > 0.05) { u = a * clamp(0.15 + x / 90, 0, 1); g = mix(g, N > 0.5 ? '#dce8ff' : '#fff0b0', u); b = mix(b, N > 0.5 ? '#90a8d8' : '#ffb048', u * 0.6); } if (w1.lightning > 0.1) g = mix(g, '#fffbe8', w1.lightning * (0.3 + 0.6 * fl)); px(x, y, g); px(x, y + 1, b); px(x, y + 2, d); px(x, DK[x] - 1, d);
    if (slu > 0.02) { px(x, y, R('#e8f6ff', 0.3), slu * 0.9); if (x % 3 === 0) { i = Math.round(slu * 4.8 * hsh(x * 1.7)); if (i > 1) vl(x, y + 3, i, R('#e8f6ff', 0.3)); } }
    if (cv > 0.02) { i = Math.round(cv * (1.2 + 1.5 * n1(x / 8, 12) + 1.4 * clamp((x - 76) / 34, 0, 1))); if (i > 0) vl(x, y - i + 1, i, R('#fbfdff', L * 0.6)); } }
  if (wet > 0.3) for (i = 0; i < 9; i++) { u = (t * 0.7 + hsh(i * 3.1)) % 1; x = 6 + i * 13; if (x < 112) px(x, RT[x] + 3 + Math.floor(u * u * 9), '#f0faff', 0.9); }
}
/* stem post with the bow lamp, bowsprit with the hanging lantern */
function prow() {
  var c = R('#c07c74', 0.7), c2 = R('#8c5468', 0.6), y, a, L = LMP, x; line(113, 37, 127, 30, R('#d8948c', 0.8)); line(113, 38, 127, 31, c); line(113, 39, 127, 32, c2); line(112, 45, 125, 33, R('#a87888', 0.4));
  rect(110, 36, 5, 13, c); rect(110, 36, 2, 13, c2); vl(114, 36, 13, R('#e8a898', 0.8)); rect(109, 34, 7, 2, R('#ffd060', 0.8)); hl(109, 34, 7, R('#fff4c0', 0.8)); if (cv > 0.4) { hl(109, 33, 7, R('#ffffff', 0.4)); line(116, 35, 127, 29, R('#ffffff', 0.4)); }
  /* bow lamp: a brass drum that looks out over the bow side */
  rect(110, 30, 4, 4, R('#d8a048', 0.6)); hl(110, 30, 4, R('#fff0a8', 0.6)); rect(109, 30, 1, 4, mix(R('#c8ecf0', 0.3), '#fffbe0', S.bl)); if (S.bl > 0.05) glow(109, 32, 6, '#ffe8a8', 0.5 * S.bl * (1 - 0.7 * D));
  a = (WD * 0.3 + w1.storm * 0.2) * Math.sin(t * 1.9) + 0.07 * Math.sin(t * 1.1) - WD * 0.12; x = Math.round(122 + Math.sin(a) * 9); y = 36; line(122, 33, x, y - 1, R('#6c4c68', 0.5)); if (L > 0.03) glow(x, y + 3, 15, '#ff9838', 0.44 * L * (1 - 0.6 * w1.fog * D)); hl(x - 1, y - 1, 3, R('#c89448', 0.8)); hl(x - 2, y, 5, R('#ffd060', 0.8)); rect(x - 2, y + 1, 5, 5, mix(A('#c8ecf0'), '#fff0b4', clamp(L * 2, 0, 1))); if (L > 0.1) rect(x - 1, y + 2, 3, 3, '#ffffff', L); hl(x - 2, y + 6, 5, R('#ffd060', 0.8)); if (cv > 0.4) hl(x - 2, y - 1, 5, R('#ffffff', 0.6)); LMX = x; LMY = y;
}
/* the lamp's cone feels slowly over fog and dark country */
function beam() { var a = S.bl, u, x, y, w, i, m, e; if (a < 0.04) return; u = 0.2 * Math.sin(t * 0.23) + 0.06; e = 0.52 * a; for (i = 1; i < 104; i++) { x = 109 - i; m = 32 + i * u; w = 1 + i * 0.085; y = Math.round(m - w); var y2 = Math.round(m + w); if (y < EY[x]) y = EY[x]; if (y2 > RT[x] - 1) y2 = RT[x] - 1; if (y2 > y) { vl(x, y, y2 - y, '#fff2c4', e * (1 - i / 112)); if (y2 - y > 4) vl(x, y + 2, y2 - y - 4, '#fff8dc', e * 0.4 * (1 - i / 112)); } } }
function scope() { var b = R('#5474a8', 0.35), d = R('#ffd060', 0.4), hi = R('#90b4dc', 0.35), le = R('#8c6078', 0.25), i; line(49, 46, 44, 60, le); line(50, 46, 50, 61, le); line(51, 46, 56, 60, le); rect(48, 44, 4, 3, R('#c48c50', 0.3)); for (i = 0; i < 14; i++) { var y = 44 - (i >> 1); rect(43 + i, y, 1, i > 9 ? 4 : 3, i > 9 || i === 5 ? d : b); if (!(i > 9 || i === 5)) px(43 + i, y, hi); } vl(57, 36, 6, d); px(57, 38, R('#d8f4ff', 0.4)); if (cv > 0.4) for (i = 0; i < 14; i++) px(43 + i, 43 - (i >> 1), R('#ffffff', 0.3)); if (slu > 0.4) { vl(46, 47, 3, R('#e8f6ff', 0.3)); vl(54, 43, 3, R('#e8f6ff', 0.3)); } }
function coil() { /* a round coil seen from above, its loose end lies on the planks */
  var c = R(cv > 0.5 ? '#ffffff' : '#fff0c8', 0.6), d = R('#c08c78', 0.5), h = R('#6c4460', 0.3), x, y, r, E = [[59, 60], [58, 61], [57, 61], [56, 62], [55, 62], [54, 62], [53, 61], [52, 61], [51, 61], [50, 62]], i; for (y = -4; y <= 4; y++) for (x = -7; x <= 7; x++) { r = Math.sqrt(x * x / 54 + y * y / 18.5); if (r > 1) continue; px(66 + x, 58 + y, r > 0.78 ? c : r > 0.58 ? d : r > 0.34 ? c : h); if (r > 0.8 && y > 1) px(66 + x, 59 + y, d); } for (i = 0; i < E.length; i++) { px(E[i][0], E[i][1], c); px(E[i][0], E[i][1] + 1, d); } }
/* wheel: eight straight spokes, turned by the rod from the box */
function wheel() {
  var i, a, x = 80, y = 46, q = S.wh, c = R('#e89470', 0.7), d = R('#a85c5c', 0.7), g = R('#ffe080', 0.7), hi = R('#ffc09c', 0.8), w; rect(x - 1, y, 4, 15, R('#8c6088', 0.6)); vl(x + 2, y, 15, R('#b888a8', 0.6)); rect(x - 4, 60, 10, 2, R('#6c4c78', 0.6)); hl(x - 4, 60, 10, R('#a47ca0', 0.6));
  for (i = 0; i < 8; i++) { a = q + i * TAU / 8; line(x, y, x + Math.cos(a) * 10.4, y + Math.sin(a) * 12.4, d); w = [Math.round(x + Math.cos(a) * 11), Math.round(y + Math.sin(a) * 13)]; px(w[0], w[1], g); }
  for (i = 0; i < 72; i++) { a = i / 72 * TAU; px(Math.round(x + Math.cos(a) * 8.5), Math.round(y + Math.sin(a) * 10), a > PI && a < TAU - 0.3 ? hi : c); px(Math.round(x + Math.cos(a) * 7.5), Math.round(y + Math.sin(a) * 9), d); }
  rect(x - 1, y - 1, 3, 3, g); px(x, y, d); if (cv > 0.4) for (i = -5; i <= 5; i++) vl(x + i, y - Math.round(10 * Math.sqrt(1 - i * i / 76)) - 1, 2, R('#ffffff', 0.5)); if (slu > 0.4) for (i = -4; i <= 4; i += 4) vl(x + i, y + Math.round(10 * Math.sqrt(1 - i * i / 76)) + 1, 2 + (i & 1), R('#e8f6ff', 0.4));
}
/* the box that steers: one large gauge, a gear, a rod to the wheel, a small steam valve */
function box() {
  var x = 97, y = 45, a, i, c = R('#4c98a4', 0.8), d = R('#34708c', 0.8), h = R('#94d4d0', 0.8), b = R('#ffd060', 0.8), g = S.wh * 1.6; line(82, 49 + Math.round(Math.sin(S.wh) * 2), 99, 56 + Math.round(Math.cos(g) * 1.4), R('#fff0c0', 0.7));
  rect(x, y + 1, 12, 15, c); rect(x, y + 1, 2, 15, d); hl(x, y + 1, 12, h); rect(x - 1, y + 16, 14, 1, R('#2c5470', 0.6)); disc(x + 6, y + 5, 3, b); disc(x + 6, y + 5, 2, R('#fff8e4', 0.9)); a = -2.3 + 1.1 * Math.min(1.3, S.v / 14) + 0.12 * Math.sin(t * 7) * (0.4 + WD) + 0.12 * Math.sin(t * 2.3); line(x + 6, y + 5, x + 6 + Math.round(Math.cos(a) * 2.2), y + 5 + Math.round(Math.sin(a) * 2.2), '#c03848');
  for (i = 0; i < 6; i++) { a = g + i * TAU / 6; px(Math.round(x + 5 + Math.cos(a) * 3), Math.round(y + 12 + Math.sin(a) * 3), b); } disc(x + 5, y + 12, 2, b); px(x + 5, y + 12, d); vl(x + 10, y - 3, 4, R('#c89448', 0.7)); rect(x + 9, y - 4, 3, 1, b); if (cv > 0.4) { hl(x, y, 9, R('#ffffff', 0.5)); hl(x + 1, y - 1, 6, R('#ffffff', 0.5)); }
  /* a puff every quarter of a minute */
  a = (t + 6) % 15; if (a < 3.2) for (i = 0; i < 6; i++) { g = a - i * 0.12; if (g < 0 || g > 2.6) continue; var w = 2 + Math.round(g * 2.4), X = Math.round(x + 10 - g * g * (4 + WD * 8) - i), Y = Math.round(y - 5 - g * 8 - (i & 1) * 2); hl(X, Y, w, '#ffffff', 0.75 * (1 - g / 2.6)); hl(X - 1, Y + 1, w - 1 + (i % 3), mix(SK[2], '#ffffff', 0.7), 0.75 * (1 - g / 2.6)); }
}

/* ---------- time ---------- */
function fresh(pg, hr) {
  var s = { w: {}, pr: {}, h: [0, 0, 0], pg: pg, hr: hr, tw: 99, d: OPEN[pg][hr] + 1e-3, v: SC[pg].v + 1e-9, cl: 1e-9, rb: 1e-9, rw: 0, rt: 1e-9, fq: 2.5, fa: 1e-9, fn: 0, cv: 0, slu: 0, fld: 0, wet: 0, ha: 0, wh: 1e-9, k: SC[pg].k + 1e-9, sw: 0, bl: 1e-9, lift: 1e-9, pl: -300.01, pt: 9.01, bu: 1e-9, o: { x: -60.01, y: 27.01, on: 0, w: 4.01 }, g: -70.01, gw: 0.01, fb: [], is: [], iw: 1e-9 }, i;
  for (i = 0; i < 12; i++) s.w[PN[i]] = s.pr[PN[i]] = PN[i] === pg ? 1 : 0; s.h[hr] = 1; s.o.w = { clear: [40, 3, 26], partly: [30, 44, 9], windy: [24, 50, 34], rain: [46, 18, 30], downpour: [99, 34, 50], hail: [8, 28, 44], sleet: [36, 6, 60], snow: [28, 40, 3] }[pg]; s.o.w = s.o.w ? s.o.w[hr] + 0.01 : 20.01; for (i = 0; i < 5; i++) s.fb.push(SC[pg].f[hr] ? { a: -90.01, b: 9999, o: i * 77.01 } : { a: 9999, b: 9999, o: i * 77.01 }); for (i = 0; i < 8; i++) if (i < 6) s.is.push(SC[pg].i[hr] ? [66, 156, -24, 34, 118, -50][i] + 0.01 : -200.01);
  if (pg === 'clear' && hr === 0) s.g = 74.01; if (pg === 'cloudy') { s.o.x = 58.01; s.o.on = 1; } if (pg === 'fog' && hr !== 1) { s.o.x = 70.01; s.o.on = 1; } if (pg === 'partly') s.pt = 22.01; if (pg === 'lightning') s.v = 1.21; return s;
}
function go(k, to, up, dn, dly, first) { if (first) S[k] = to; else if (S[k] < to) { if (S.tw > dly) S[k] = Math.min(to, S[k] + dt / up); } else S[k] = Math.max(to, S[k] - dt / dn); return S[k]; }
function weather(pg, hr, first) {
  var i, n, q, sum = 1e-9; if (S.pg !== pg) { if ((S.pg === 'rain' || S.pg === 'downpour') && S.tw > 6 && (pg === 'clear' || pg === 'partly')) { S.rw = 1; S.rt = 0; } else if (pg !== 'clear' && pg !== 'partly') S.rw = 0; S.pg = pg; S.tw = 0; } S.tw += dt; w1 = S.w; pr = S.pr; q = dt / 10;
  for (i = 0; i < 12; i++) { n = PN[i]; w1[n] = n === pg ? Math.min(1, w1[n] + q) : Math.max(0, w1[n] - q); sum += w1[n]; pr[n] = n === pg ? (S.tw > 3.2 ? Math.min(1, pr[n] + dt / 8) : pr[n]) : Math.max(0, pr[n] - dt / 6); } for (i = 0; i < 12; i++) w1[PN[i]] /= sum;
  for (i = 0; i < 3; i++) S.h[i] = clamp(S.h[i] + (i === hr ? dt : -dt) / 9, 0, 1); q = S.h[0] + S.h[1] + S.h[2]; D = sm(S.h[0] / q); U = sm(S.h[1] / q); N = sm(S.h[2] / q); q = D + U + N; D /= q; U /= q; N /= q;
  cv = go('cv', pg === 'snow' ? 1 : 0, 14, 13, 5, first); slu = go('slu', pg === 'sleet' ? 1 : 0, 12, 12, 5, first); fld = go('fld', pg === 'downpour' ? 1 : pg === 'storm' ? 0.2 : 0, 14, 13, 4, first); wet = go('wet', { rain: 0.8, downpour: 1, storm: 1, sleet: 0.5, hail: 0.15 }[pg] || 0, 10, 13, 4, first); ha = go('ha', pg === 'hail' ? 1 : 0, 10, 12, 5, first);
  WD = mixw(function (e) { return e.w; }); HZ = mixw(function (e) { return e.z; }); SUN = mixw(function (e) { return e.u; }); MOON = mixw(function (e) { return e.m; }); SUN *= 1 - S.rb;
  SK = [0, 1, 2].map(function (m) { return mixc(function (e) { return [e.s[0][m], e.s[1][m], e.s[2][m]]; }); }); AMB = mixc(function (e) { return e.a; }); DAMB = mixc(function (e) { return e.r; }); LMP = 0; for (i = 0; i < 12; i++) { q = SC[PN[i]].l; LMP += w1[PN[i]] * hw3(q); }
  NLIT = clamp((U + N) * 0.95 + D * (w1.storm + w1.rain * 0.8 + w1.downpour + w1.fog + w1.sleet * 0.8) * 0.7, 0, 1); HZC = mix(SK[1], SK[2], 0.62); RC = {};
  q = w1.fog * (0.75 * D + 0.9 * U + N) + (w1.storm * 0.55 + w1.downpour * 0.4 + w1.sleet * 0.4) * (N + 0.5 * U); S.bl = clamp(q, 0, 1); q = w1.fog * 3.4; S.lift = q; GX = N > 0.5 ? MX : SXU; GA = clamp(D * SUN * 0.6 + U * SUN * 0.95 + N * MOON * 0.9, 0, 1); GC = N > 0.5 ? [226, 236, 255] : U > 0.5 ? [255, 236, 168] : [255, 252, 226];
  if (pg === 'storm' || pg === 'lightning') { S.fq -= dt; if (S.fq <= 0) { S.fn++; S.fq = 5.2 + hsh(S.fn * 7) * 2; S.fa = 0.95; } } S.fa = Math.max(0, S.fa - dt); q = S.fa > 0.6 ? (0.95 - S.fa) / 0.35 : S.fa / 0.6; fl = sm(q) * (w1.storm * 0.4); var sf = S.sfr || (S.sfr = STORMF.make({ id: 'airshipdeck', x0: 0, x1: 128, y1: 26, top: 3, base: 19, ground: 23, free: [66, 112], light: 1, from: -1, size: 'small', designs: 'AB', haze: 0.35, tint: 0.4 })); STORMF.step(sf, w1.lightning, t); fl = Math.max(fl, sf.flash); if (fl > 0.02) { SK[2] = mix(SK[2], '#fff8f0', fl * 0.4); SK[1] = mix(SK[1], '#e8e4ff', fl * 0.14); }
  S.rt += dt; q = S.rw && S.rt > 8 && S.rt < 85 && hr === 0; S.rb = clamp(S.rb + (q ? dt / 7 : -dt / 10), 0, 1);
}
function fly(pg, hr, first) {
  var q, i, e, f, x; q = SC[pg].v; if (pg === 'lightning') q = S.d > 1440 && S.d < 1690 ? 1.2 : 24; S.v += clamp(q - S.v, -2.2 * dt, 1.6 * dt); S.d = wrap(S.d + S.v * dt, RL); S.cl += dt * (0.4 + WD * 2.4 + S.v * 0.03);
  /* banking: the whole horizon leans, slowly; in the storm it pitches as well */
  S.k += clamp(SC[pg].k - S.k, -0.5 * dt, 0.5 * dt); q = clamp((S.k - 2.4) / 2.6, 0, 1); TA = S.k * (0.95 * Math.sin(t * (0.17 + 0) + 0.6) + 0.4 * Math.sin(t * 0.41)) * (1 - 0.25 * q); HE = q * 2.6 * Math.sin(t * 0.62) + 0.2; for (x = 0; x < W; x++) TL[x] = Math.round(HE + TA * (x - 64) / 64); S.wh = -TA * 0.16 + 0.12 * Math.sin(t * 0.5) + 0.05 * Math.sin(t * 1.3) * (1 + WD); S.sw = Math.round(1.2 * Math.sin(t * 0.17 + 0.6));
  /* floor of cloud: its front comes from ahead, its end passes too */
  f = SC[pg].f[hr]; for (i = 0; i < 5; i++) { e = S.fb[i]; q = 5 + i * 3.4 + S.v * FQ[i] / 34 * 1.3; e.o = wrap(e.o + (S.v * FQ[i] / 34 * 1.3 + 0.35) * dt, 420); if (f) { if (e.a > 9000 && S.tw > 1) { e.a = 134.01 + i * 7; e.b = 9999; } } else if (e.b > 9000 && e.a < 9000) e.b = 134.01 + i * 7; if (e.a < 9000 && e.a > -90) e.a -= (q + 9) * dt; if (e.b < 9000) { e.b -= (q + 9) * dt; if (e.b < -8) e.a = e.b = 9999; } }
  f = SC[pg].i[hr]; S.iw = clamp(S.iw + (f ? dt / 14 : -dt / 5), 0, 1); if (first) S.iw = f; for (i = 0; i < 6; i++) { e = IG[i < 3 ? 0 : 1]; x = S.is[i]; if (x < -100) { if (!f || S.tw < 1) continue; q = i < 3 ? 0 : 3; x = Math.max(132, Math.max(S.is[q], S.is[q + 1], S.is[q + 2]) + e[1]); } else if (!f && x > 130) x = -200.01; if (x > -100) x -= (e[0] + (f ? 13 * (1 - sm(S.iw)) : 17)) * dt; if (x > -100 && x < -IO[i].w - 3) x = f ? x + 3 * e[1] : -200.01; S.is[i] = x; }
  /* dive through a cloud */
  S.pt -= dt; if (pg === 'partly' && S.pt <= 0 && S.pl < -215) { S.pl = 151; S.pt = 38; } if (pg !== 'partly') S.pt = Math.max(S.pt, 12); q = S.pl; if (S.pl > -215) S.pl -= 44 * dt; S.bu = clamp(S.bu + (S.pl > -170 && S.pl < -60 ? dt / 1.4 : -dt / 2.6), 0, 1);
  /* the orange airship */
  e = S.o; f = pg === 'cloudy' ? 58 + 9 * Math.sin(t * 0.07) : pg === 'fog' ? 66 + 8 * Math.sin(t * 0.06) : 999; e.w -= dt; if (f < 900) { if (e.x < -40 || e.x > 160) { if (S.tw > 2) e.x = 158; } else e.x += clamp((f - e.x) * 0.5, -9, 6) * dt; } else if (e.x > -42) e.x -= 6.5 * dt * (pg === 'storm' ? 1.6 : 1); else if (e.w <= 0 && pg !== 'lightning' && pg !== 'storm' && S.g < -60 && !(pg === 'clear' && hr === 0 && S.gw < 12)) { e.x = 152; e.w = 62; }
  /* wild geese: beside us for half a minute, then they draw ahead and are gone for a while */
  q = (pg === 'clear' || pg === 'partly') && hr === 0; S.gw += dt; if (S.g < -60) { if (q && S.gw > 26 && (e.x < -40 || e.x > 190)) { S.g = -12; S.gw = 0; } } else if (q && S.gw < 34) S.g += clamp((76 + 5 * Math.sin(t * 0.13) - S.g) * 0.5, -4, 9) * dt; else { S.g += 13 * dt; if (S.g > 186) { S.g = -70; S.gw = 0; } }
}
function paint() {
  var i, y; luts(); cloudTones(); sky(); ridge(); land(); if (WD > 0.45) caps(); if (S.iw > 0.01) shades(); for (i = 0; i < 5; i++) { things(i ? FQ[i - 1] + (i > 1 ? 2 : 0) : 0, i < 4 ? FQ[i] + (i ? 2 : 0) : 60); bank(i); } rainbow(); if (S.iw > 0.01) for (i = 0; i < 6; i++) island([5, 3, 4, 2, 0, 1][i]); if (w1.windy + w1.storm > 0.05) rags(); other(); beam(); falling(); geese(); plunge(); drips(); engine(); bag(); ropes(); deck(); rail(); scope(); coil(); box(); wheel(); prow(); onDeck();
  if (S.bu > 0.02) for (y = 0; y < H; y++) hl(0, y, W, mix(SK[2], '#fff8e0', 0.5 * D), S.bu * 0.24 * (1 - N * 0.4));
}
W3.add({ id: 'airshipdeck', name: 'Airship Deck', how: 'The empty foredeck of an airship under its coral gas bag, wheel turned by an autopilot, propeller humming, and a whole country passing far below: patchwork fields, a flashing river, a walled town, a mountain pass, a coast with a lighthouse, cloud islands we dive through, floods, snow, a glowing thunderhead and a pitching storm',
  ev: [{ id: 'meteor', mean: 900, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var a = env(e.p, 0.15, 0.6), i; for (i = 0; i < 12; i++) ep(76 + e.p * 40 - i, 13 + e.p * 6 - i * 0.2, i < 2 ? '#ffffff' : '#b8c8ff', a * (1 - i / 12)); } }],
  draw: function (c, o) { var pg = o.page || (o.wx === 'clear' ? (o.wind > 20 ? 'windy' : 'clear') : o.wx), first = !c.st.jad3, hr = HOUR[o.tod] || 0; if (!SC[pg]) pg = 'clear'; t = c.t; dt = Math.min(0.1, c.dt || 0); if (!GM) build(); if (first) c.st.jad3 = fresh(pg, hr); S = c.st.jad3; weather(pg, hr, first); fly(pg, hr, first); paint(); }
});
})(Math);
