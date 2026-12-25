/* River Barge: a long houseboat glides left down one wide river. Nobody is to be seen; the river, the banks and the barge with its roof garden are the picture.
   The barge: deep green hull with a red foot, brass rings, anchor; red cabin with brass portholes; on the roof tomatoes, a ginger cat, stove pipe, lemon tree, bicycle; varnished wheelhouse with lamplight; bow mast with lantern and a line of bulbs.
   The river (one round 3600 px, seven to eight minutes): village with church and quay, stone bridge, willow reach with swans and a tied dinghy, orchard and farm, poplar avenue, windmill, reeds with a heron, a lock that lowers us eight pixels, vineyards below the castle ruin, water mill, brick bridge, woods, granaries.
   Layers: hills 0.05, castle hill, farms and a steam railway 0.3, bank 1, water up to 2.5, lily pads 2.4. Bridges and lock gates are upright planes in true perspective.
   clear     still mirror | copper and rose river, sun ahead | moon road beside the bow      partly  cloud shadow sweeps over      windy  poplars bow, whitecaps, bicycle wheels turn
   cloudy    soft grey      fog  banks melt, only the lanterns, another barge goes by      rain  rings, wet shining roof      downpour  brown flood, spouts off the roof, driftwood
   hail      stones hop on the roof      sleet  slush, icicles      snow  white garden, ice plates      lightning  dry, slow, thundercloud behind the castle      storm  bow bursts through waves */
(function (Math) {
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function hsh(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mix(a, b, t) { if (typeof a === 'string') a = C(a); if (typeof b === 'string') b = C(b); return [(a[0] + (b[0] - a[0]) * t + 0.5) | 0, (a[1] + (b[1] - a[1]) * t + 0.5) | 0, (a[2] + (b[2] - a[2]) * t + 0.5) | 0]; }
function scl(c, k) { if (typeof c === 'string') c = C(c); return [clamp((c[0] * k + 0.5) | 0, 0, 255), clamp((c[1] * k + 0.5) | 0, 0, 255), clamp((c[2] * k + 0.5) | 0, 0, 255)]; }
function rect(x, y, w, h, c, a) {
  if (typeof c === 'string') c = C(c);
  var x0 = Math.floor(x), y0 = Math.floor(y) + OY, x1 = x0 + Math.ceil(w), y1 = y0 + Math.ceil(h), i, j, p, r = c[0], g = c[1], b = c[2];
  if (x0 < clip.x0) x0 = clip.x0; if (y0 < clip.y0) y0 = clip.y0; if (x1 > clip.x1) x1 = clip.x1; if (y1 > clip.y1) y1 = clip.y1;
  if (a === undefined || a >= 1) { for (j = y0; j < y1; j++) for (i = x0, p = (j * W + x0) * 3; i < x1; i++, p += 3) { fb[p] = r; fb[p + 1] = g; fb[p + 2] = b; } }
  else if (a > 0) for (j = y0; j < y1; j++) for (i = x0, p = (j * W + x0) * 3; i < x1; i++, p += 3) { fb[p] += (r - fb[p]) * a; fb[p + 1] += (g - fb[p + 1]) * a; fb[p + 2] += (b - fb[p + 2]) * a; }
}
function px(x, y, c, a) {
  x = Math.floor(x); y = Math.floor(y) + OY; if (x < clip.x0 || x >= clip.x1 || y < clip.y0 || y >= clip.y1) return; if (typeof c === 'string') c = C(c); var p = (y * W + x) * 3;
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
/* light round the barge's lamps waits in GQ until the shadow of a bridge has been laid */
var GQ = null;
function glow(cx, cy, r, col, a) {
  if (GQ) { GQ.push([cx, cy, r, col, a]); return; }
  if (a < 0.02) return; col = C(col); cx = Math.round(cx); cy = Math.round(cy) + OY; var i, j, d, x, y, p, r2 = r * r;
  for (j = -r; j <= r; j++) { y = cy + j; if (y < 0 || y >= H) continue; for (i = -r; i <= r; i++) { x = cx + i; d = i * i + j * j; if (d > r2 || x < 0 || x >= W) continue; d = a * (1 - Math.sqrt(d) / r); p = (y * W + x) * 3; fb[p] = Math.min(255, fb[p] + col[0] * d); fb[p + 1] = Math.min(255, fb[p + 1] + col[1] * d); fb[p + 2] = Math.min(255, fb[p + 2] + col[2] * d); } }
}
function sm(q) { q = clamp(q, 0, 1); return q * q * (3 - 2 * q); }
function n1(x, s) { var i = Math.floor(x), f = x - i; f = f * f * (3 - 2 * f); return lerp(hsh(i + s * 131), hsh(i + 1 + s * 131), f); }
function spr(rows, pal, x, y, flip) { var i, j, r, n, q; for (j = 0; j < rows.length; j++) { r = rows[j]; n = r.length; for (i = 0; i < n; i++) if ((q = pal[r.charAt(flip ? n - 1 - i : i)])) px(x + i, y + j, q); } }

/* the river plane: horizon row HV, a point at depth Z (1 far bank, 0.5 the barge) and height h over it lies at 64 + X / Z, HV - h / Z */
var OY = 0, PER = 3600, PM3 = 1080, SX = 13, SY = 24, MX = 17, MY = 21, HV = 28, WH = 14, STEP = 8, HOUR = { day: 0, dusk: 1, night: 2 };
/* s sky top, middle, horizon for day, dusk, night; q the water's own colour; a light on the land; r light on board; l lamps; v speed; z haze; u low sun; m moon; w wind */
var SC = {
  clear: { s: [['#3c9ce8', '#8cd0f4', '#e4f6f0'], ['#54508c', '#d07c84', '#ffb468'], ['#101c58', '#2c4c9c', '#6c9cd8']], q: ['#58b8cc', '#a05c64', '#203c80'], a: ['#ffffff', '#a8809c', '#5474b4'], r: ['#ffffff', '#e8b098', '#7084c0'], l: [0, 0.7, 0.8], v: 8, z: 0.08, u: 1, m: 1, w: 0.1 },
  partly: { s: [['#2c90dc', '#78c4ec', '#d8f0f4'], ['#1c5c70', '#5c9c98', '#f0a470'], ['#14305c', '#28588c', '#70acc8']], q: ['#3ca4c8', '#2c6470', '#1c4870'], a: ['#ffffff', '#6c8c9c', '#5480a8'], r: ['#fffcf4', '#d8a890', '#7090b8'], l: [0, 0.7, 0.75], v: 8, z: 0.06, u: 0.9, m: 0.95, w: 0.25 },
  windy: { s: [['#1c84dc', '#4cb0ec', '#c0ecf8'], ['#3c5c90', '#b8b484', '#ffe868'], ['#0c1c50', '#1c4490', '#5090cc']], q: ['#2080c4', '#3c6880', '#183c80'], a: ['#ffffff', '#8898a4', '#5880bc'], r: ['#fcffff', '#d4b88c', '#7090c8'], l: [0, 0.6, 0.65], v: 11, z: 0, u: 1, m: 1, w: 1 },
  cloudy: { s: [['#a4b0c0', '#c4ccd4', '#e4e4dc'], ['#58647c', '#848c9c', '#f0b49c'], ['#2c3850', '#4c5c74', '#8094a0']], q: ['#88a8b4', '#5c6c80', '#384c64'], a: ['#d8dce0', '#8c8898', '#5c6c80'], r: ['#e4e4e6', '#b4a4ac', '#84889c'], l: [0, 0.85, 1], v: 7, z: 0.08, u: 0, m: 0, w: 0.12 },
  fog: { s: [['#c4d0dc', '#d8e0e4', '#eef0ec'], ['#b89c88', '#dcbc94', '#f8dca0'], ['#3c5470', '#5c7c90', '#90acb4']], q: ['#c4d0d4', '#c4a888', '#587888'], a: ['#dce4e8', '#a89488', '#607c8c'], r: ['#e4e8ea', '#c49c80', '#708898'], l: [0.75, 0.9, 1], v: 4, z: 0.7, u: 0.4, m: 0.3, w: 0.02 },
  rain: { s: [['#6480a8', '#849cbc', '#b4c8d8'], ['#343c70', '#54609c', '#a49cb8'], ['#18285c', '#304880', '#5c7cb0']], q: ['#5c7ca0', '#3c4878', '#243c70'], a: ['#a8bcd0', '#7074a0', '#5068a0'], r: ['#c0c8d8', '#9c94b4', '#6c7cac'], l: [0.75, 1, 1], v: 7, z: 0.24, u: 0, m: 0, w: 0.25 },
  downpour: { s: [['#7c9498', '#9cb0b0', '#c8d4cc'], ['#34585c', '#5c847c', '#b4b898'], ['#183c40', '#305c5c', '#649890']], q: ['#ccb098', '#94806c', '#647474'], a: ['#b0c0bc', '#648888', '#507878'], r: ['#c0ccc8', '#90a098', '#68908c'], l: [0.7, 1, 1], v: 10, z: 0.26, u: 0, m: 0, w: 0.1 },
  hail: { s: [['#5488b8', '#a4d8ec', '#f8fce8'], ['#2c3c6c', '#7c88a0', '#ffd478'], ['#14305c', '#3870a0', '#8cc4d8']], q: ['#4c9cbc', '#4c6484', '#24507c'], a: ['#ecf8fc', '#848cac', '#6498b8'], r: ['#ecf6fc', '#c4ac9c', '#789cbc'], l: [0, 0.75, 0.75], v: 7, z: 0, u: 0.8, m: 0.7, w: 0.3 },
  sleet: { s: [['#88909f', '#a8aeb8', '#d8d0cc'], ['#54546c', '#847c90', '#c8a8a4'], ['#282e44', '#4c5468', '#80889c']], q: ['#94a0ac', '#686880', '#444e64'], a: ['#bcc4cc', '#847c90', '#646c88'], r: ['#c8ccd4', '#a498a4', '#787c94'], l: [0.6, 1, 1], v: 6, z: 0.22, u: 0, m: 0, w: 0.35 },
  snow: { s: [['#b0c0e4', '#d0daf0', '#fbf0e6'], ['#4068b0', '#88a4d8', '#f8d4c0'], ['#203478', '#4460ac', '#90a8dc']], q: ['#7ca4cc', '#4c70b0', '#2c4890'], a: ['#ecf0fc', '#8c9cd4', '#6880c8'], r: ['#e8ecf6', '#a8a4c8', '#8088bc'], l: [0.3, 1, 0.95], v: 6, z: 0.14, u: 0, m: 0, w: 0.08 },
  lightning: { s: [['#5478ec', '#98c4fc', '#f8ffff'], ['#54284c', '#c45c60', '#ffbc84'], ['#1c1c50', '#5c50a4', '#dcbcec']], q: ['#6494e8', '#8c4c68', '#3c3880'], a: ['#b8c8f4', '#a07488', '#6468ac'], r: ['#f0f4fc', '#d4a4a4', '#9c94cc'], l: [0, 0.4, 0.5], v: 3, z: 0, u: 0, m: 0, w: 0 },
  storm: { s: [['#4c5c74', '#a0ac98', '#f4eca4'], ['#282c48', '#5c5c60', '#f0983c'], ['#10243c', '#2c5468', '#70b0a8']], q: ['#5c7c88', '#4c5060', '#285060'], a: ['#8ca4a4', '#66708c', '#4c7880'], r: ['#b0b8bc', '#948880', '#70908c'], l: [0.75, 1, 1], v: 7, z: 0.06, u: 0, m: 0, w: 1.2 }
};
var PN = Object.keys(SC);
/* where each picture opens on the river (left edge of the frame) */
var OPEN = { clear: [560, 1450, 1190], partly: [1040, 700, 3080], windy: [1525, 1260, 1640], cloudy: [130, 60, 2760], fog: [2060, 1700, 640], rain: [3080, 2760, 200], downpour: [2800, 200, 1380], hail: [3380, 1620, 3380], sleet: [1180, 3380, 1900], snow: [1360, 160, 40], lightning: [2330, 2330, 2330], storm: [1560, 3120, 2360] };
var D, U, N, S, t, dt, w1, pr, SK, AMB, DAMB, WQ, LMP, HZ, HZC, SUN, MOON, WD, LC, RC, RIM, RIA, EDGE, BY, cv, slu, fld, chop, fl, NLIT, TOPL = 0;

function mixw(f) { var r = 0, i, v; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) r += f(SC[PN[i]]) * v; return r; }
function mixc(f) { var r = 0, g = 0, b = 0, i, j, v, e, q, hw = [D, U, N]; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) { e = f(SC[PN[i]]); for (j = 0; j < 3; j++) if ((q = hw[j] * v)) { var c = C(e[j]); r += c[0] * q; g += c[1] * q; b += c[2] * q; } } return [r, g, b]; }
/* things on the bank: light of the hour, then haze */
function A(col) { var e = LC[col]; if (e) return e; e = C(col); return (LC[col] = mix([e[0] * AMB[0] / 255, e[1] * AMB[1] / 255, e[2] * AMB[2] / 255], HZC, 0.17 + HZ * 0.78)); }
function far1(col) { return mix(A(col), HZC, 0.3 + HZ * 0.3); }
/* things on board: light of the hour plus lamplight L */
function R(col, L) { var k = L ? Math.round(L * 8) : 0, m = RC[k] || (RC[k] = {}), e = m[col]; if (e) return e; e = C(col); var l = k / 8 * LMP; return (m[col] = [Math.min(255, e[0] * (DAMB[0] / 255 + 0.55 * l)), Math.min(255, e[1] * (DAMB[1] / 255 + 0.38 * l)), Math.min(255, e[2] * (DAMB[2] / 255 + 0.14 * l))]); }
function Lx(x) { var a = 1 - Math.abs(x - 33) / 22, b = 1 - Math.abs(x - 109) / 24; return clamp(Math.max(a, b), 0.15, 1); }
function gust(x) { var u = (t * 30 + x) / 170, n = Math.floor(u); u -= n; return clamp(0.2 + (0.6 + 0.35 * hsh(n * 3.1)) * (u < 0.22 ? sm(u / 0.22) : sm((1 - u) / 0.6)), 0, 1); }
/* ---------- sky ---------- */
function streaks(n, a, col, y0, y1, th, sd) { for (var i = 0; i < n; i++) { var L = 40 + hsh(i * 3 + sd) * 46, x = ((i * 53 + hsh(i + sd) * 40 - S.cl * (1.2 + hsh(i * 7) * 1.1)) % 210 + 210) % 210 - 80, y = y0 + (y1 - y0) * hsh(i * 5.3 + sd), b, c; for (b = 0; b < L; b++) { c = th * Math.pow(Math.sin(b / L * PI), 0.8) * (0.5 + n1(b / 9, i + sd)); if (c > 0.4) vl(Math.round(x + b), Math.round(y), Math.round(c), col, a); } } }
function poly(p, x) { for (var i = 1; i < p.length; i++) if (x <= p[i][0]) return lerp(p[i - 1][1], p[i][1], (x - p[i - 1][0]) / (p[i][0] - p[i - 1][0])); return p[p.length - 1][1]; }
/* one cloud mass: drawn outline above, ragged flat base below */
function mass(x0, m, hi, md, lo, n) { var x, a, b, w = m.t[m.t.length - 1][0], h; for (x = 0; x <= w; x++) { if (x0 + x < 0 || x0 + x >= W) continue; a = Math.round(poly(m.t, x)); b = Math.round(poly(m.b, x) + 1.6 * n1(x / 7, n)); h = b - a; if (h < 1) continue; vl(x0 + x, a, h, md); vl(x0 + x, a, Math.min(h, h > 7 ? 3 : h > 3 ? 2 : 1), hi); if (h > 3) vl(x0 + x, b - Math.max(1, Math.round(h * 0.28)), Math.max(1, Math.round(h * 0.28)), lo); } }
var CLOUD = {
  partly: { x: 66, t: [[0, 15], [2, 12], [9, 11], [11, 7], [17, 6], [19, 3], [29, 3], [31, 5], [36, 6], [38, 9], [44, 9], [46, 6], [54, 6], [57, 9], [62, 10], [64, 13]], b: [[0, 16], [20, 17], [40, 15], [64, 15]] },
  partly2: { x: 4, t: [[0, 23], [5, 21], [8, 19], [16, 18], [19, 20], [31, 21], [36, 24]], b: [[0, 24], [18, 25], [36, 24]] },
  windy: { x: 78, t: [[0, 13], [3, 10], [12, 9], [16, 6], [30, 5], [36, 7], [44, 9]], b: [[0, 13], [16, 13], [30, 11], [44, 9]] },
  windy2: { x: 26, t: [[0, 21], [5, 19], [12, 18], [22, 19], [30, 21]], b: [[0, 21], [14, 22], [30, 21]] }
};
var EDGEP = { /* overcast sheets: lower edge */
  cloudy: [[0, 12], [22, 14], [40, 13], [61, 16], [80, 18], [100, 14], [128, 11]], rain: [[0, 21], [26, 19], [48, 22], [70, 20], [96, 23], [128, 20]], downpour: [[0, 25], [40, 26], [84, 24], [128, 26]], hail: [[0, 5], [30, 8], [58, 7], [78, 12], [100, 17], [128, 19]], sleet: [[0, 15], [30, 17], [55, 14], [82, 19], [110, 18], [128, 21]], snow: [[0, 16], [24, 18], [52, 16], [76, 20], [104, 17], [128, 19]], storm: [[0, 24], [16, 25], [34, 22], [52, 23], [70, 17], [88, 13], [108, 9], [128, 4]]
};
function sheet(n, a, c, c2, amp) { var p = EDGEP[n], x, y, u; if (a < 0.02) return; for (x = 0; x < W; x++) { y = Math.round(poly(p, x) + amp * (n1((x + S.cl * 1.6) / 15, 31) - 0.5) - (1 - sm(a)) * 30); if (y < 1) continue; vl(x, 0, y, c); u = Math.round(2 + 2 * n1((x + S.cl) / 21, 9)); vl(x, y - u, u, c2); } }
function sky() {
  var y, x, q, c, i, a, hi, md, lo, m, n, H0 = 36;
  for (y = 0; y < H0; y++) { q = y / (H0 - 4) * 2; c = q < 1 ? mix(SK[0], SK[1], q) : mix(SK[1], SK[2], Math.min(1, q - 1)); hl(0, y, W, c); }
  a = N * clamp(w1.clear + w1.partly * 0.6 + w1.windy * 0.8 + w1.hail * 0.3, 0, 1); if (a > 0.05) for (i = 0; i < 40; i++) px(Math.floor(hsh(i * 3.3) * W), Math.floor(hsh(i * 7.1) * 24), i % 6 ? '#c0ccff' : '#ffffff', a * (0.3 + 0.4 * hsh(i) + 0.15 * Math.sin(t * 0.8 + i)));
  q = clamp((U + N) * 1.05, 0, 1); a = SUN * (1 - N) * (1 - sm(w1.lightning * 2)); y = SY - Math.round((1 - q) * 40) + Math.round(N * 14);
  if (a > 0.02 && U > 0.02) { glow(SX, y, 34, mix(SK[2], '#ffa840', 0.5), 0.4 * a * U); disc(SX, y, 7, mix(SK[2], '#fff0a0', 0.6), 0.5 * a); disc(SX, y, 6, mix(SK[2], '#fffce0', clamp(a * 1.3, 0, 1))); }
  if (N * MOON > 0.03) { y = MY + Math.round((1 - N) * 22); glow(MX, y, 18, '#90b0f0', 0.4 * N * MOON * (1 - sm(w1.lightning * 2))); disc(MX, y, 4, mix(SK[1], '#fffae0', clamp(MOON * 1.2, 0, 1)), (1 - sm(w1.lightning * 2))); if (MOON > 0.6 && w1.lightning < 0.2) { rect(MX - 2, y - 1, 2, 2, '#e4dccc'); px(MX + 2, y + 1, '#ece4cc'); } }
  /* cloud masses: each has its own place, drifts in from the right and out to the left */
  hi = mix(mix(C('#ffffff'), '#ffb880', U), mix(SK[2], '#ffffff', 0.35), N); md = mix(mix(C('#ecf4fa'), mix(SK[1], '#a86470', 0.6), U), mix(SK[1], SK[2], 0.55), N); lo = mix(mix(C('#c0d8ec'), mix(SK[0], '#6c4868', 0.45), U), mix(SK[0], SK[1], 0.8), N);
  if (w1.windy > 0.3) { hi = mix(hi, '#fff4b0', 0.6 * U); md = mix(md, '#c8a070', 0.6 * U); }
  if (U > 0.02) { q = sm(U * 1.2 - 0.1); x = hi; n = md; hi = mix(hi, md, q); md = mix(md, lo, q); lo = mix(lo, x, q); }
  for (i = 0; i < CN.length; i++) { m = CLOUD[CN[i]]; q = S.m[CN[i]]; if (q > 129 || q < -75) continue; mass(Math.round(q + Math.sin(t * 0.05 + m.x) * 3), m, hi, md, lo, m.x); }
  a = w1.clear; if (a > 0.03) streaks(2, a * 0.6, mix(SK[1], '#ffffff', 0.5), 19, 25, 1.4, 3);
  if (w1.cloudy > 0.02) { sheet('cloudy', w1.cloudy, mix(SK[0], SK[1], 0.25), mix(SK[0], SK[2], 0.38), 3); streaks(4, 0.5 * w1.cloudy, mix(SK[1], SK[2], 0.3), 2, 10, 2, 5); }
  if (w1.sleet > 0.02) sheet('sleet', w1.sleet, mix(SK[0], SK[1], 0.2), mix(SK[0], SK[2], 0.25), 4);
  if (w1.rain > 0.02) { sheet('rain', w1.rain, mix(SK[0], SK[1], 0.25), mix(SK[0], SK[2], 0.22), 3); streaks(5, 0.5 * w1.rain, mix(SK[0], '#142040', 0.18), 1, 14, 3.4, 7); }
  if (w1.downpour > 0.02) sheet('downpour', w1.downpour, mix(SK[0], SK[1], 0.3), mix(SK[0], SK[2], 0.2), 2);
  if (w1.hail > 0.02) sheet('hail', w1.hail, mix(SK[0], '#3c5888', 0.45), mix(SK[0], mix(SK[2], '#ffffff', 0.3), 0.55), 4);
  if (w1.snow > 0.02) sheet('snow', w1.snow, mix(SK[0], SK[1], 0.4), mix(SK[1], SK[2], 0.35), 2);
  a = w1.storm; if (a > 0.02) { sheet('storm', a, mix(SK[0], '#182438', 0.2), mix(SK[0], SK[2], 0.24), 6); if (a > 0.3) for (x = 0; x < W; x++) { y = Math.round(poly(EDGEP.storm, x) * 0.45 + 4 * n1((x + S.cl) / 19, 8)); vl(x, y, 3, mix(SK[0], SK[1], 0.35), a); } }
  if (S.sfr.on) STORMF.draw(S.sfr, fb, 128, 64, [D, U, N], SK, null, null);
}
var CN = Object.keys(CLOUD);
function rainbow() { var a = S.rb * D; if (a < 0.02) return; var cols = ['#ff6c6c', '#ffb850', '#fff080', '#70d890', '#68b0ff', '#b088f4'], x, i, y; for (x = 0; x < 78; x++) for (i = 0; i < 6; i++) { var r = 50 - i, d = r * r - (x - 26) * (x - 26); if (d < 0) continue; y = Math.round(58 - Math.sqrt(d)); if (y > 5 && y < 37) vl(x, y, 1, cols[i], a * 0.5); } }

/* ---------- far country (0.05), then a middle layer (0.3) with the castle hill, farms and the railway ---------- */
var CAS = 700, CP = [[-86, 34], [-70, 31], [-52, 27], [-40, 25], [-34, 23], [-26, 21], [-16, 20], [10, 20], [16, 21], [20, 24], [34, 26], [44, 29], [66, 32], [84, 34]];
function midx(X) { X = X - S.V * 0.3 + S.md; X = ((X + 200) % PM3 + PM3) % PM3 - 200; return X; }
function midy(X) { return 33 - 1.5 * Math.sin(TAU * X * 5 / PM3 + 1) - 1.1 * Math.sin(TAU * X * 13 / PM3); }
var MID = [[60, 'g', 9, 1], [96, 'f', 0, 0], [118, 'g', 6, 2], [196, 'v', 0, 0], [262, 'g', 12, 3], [330, 'f', 1, 0], [346, 'g', 5, 5], [410, 'g', 8, 6], [470, 'f', 0, 0], [528, 'g', 14, 7], [590, 'g', 6, 8], [622, 'f', 1, 0], [868, 'g', 10, 9], [920, 'f', 1, 0], [975, 'v', 0, 0], [1030, 'g', 9, 4]];
function far() {
  var x, y, u, c0 = mix(mix(SK[1], A('#78a8c0'), 0.45), SK[2], 0.25), c1 = far1('#90cc98'), wh = A('#f0f4ff'), sn = sm(cv);
  if (sn > 0) { c0 = mix(c0, wh, 0.35 * sn); c1 = mix(c1, wh, 0.8 * sn); } if (U * SUN > 0.1) c0 = mix(c0, mix(SK[0], SK[2], 0.3), 0.5 * U * SUN);
  for (x = 0; x < W; x++) { u = x - S.d * 0.05; y = Math.round(30 - 5 * n1(u / 31, 41) - 1.5 * n1(u / 11, 42)); vl(x, y, 36 - y, c0); }
  middle(c1, wh, sn);
}
function middle(c1, wh, sn) {
  var x, X, y, i, e, w, h, u, c2 = far1('#64a884'), cx = midx(CAS), v = S.V * 0.3 - S.md, wl = far1('#fff0dc'), rf = sn > 0.5 ? wh : far1('#d87868'), lt = mix('#ffd070', HZC, HZ * 0.7);
  if (sn > 0) c2 = mix(c2, wh, 0.3 * sn);
  if (cx > -90 && cx < W + 90) castle(cx, wh, sn);
  for (x = 0; x < W; x++) { y = Math.round(midy(x + v)); vl(x, y, 48 - y, c1); }
  for (i = 0; i < MID.length; i++) { e = MID[i]; x = Math.round(midx(e[0])); if (x < -30 || x > W + 30) continue; y = Math.round(midy(e[0]));
    if (e[1] === 'g') { w = e[2]; for (u = -w; u <= w; u++) { h = Math.round(3.4 * Math.pow(1 - u * u / (w * w + 1), 0.4) + 2.4 * n1((u + 40) / 2.6, e[3])); vl(x + u, y - h, h + 2, c2); if (h > 3 && (u & 3) === 1) px(x + u, y - h, mix(c2, c1, 0.5)); } }
    else if (e[1] === 'f') { rect(x, y - 4, 8, 5, wl); hl(x - 1, y - 5, 10, rf); hl(x, y - 6, 8, rf); hl(x + 1, y - 7, 6, rf); if (NLIT > 0.3) { rect(x + 2, y - 3, 2, 2, lt, NLIT); } else rect(x + 2, y - 3, 1, 2, c2); }
    else { rect(x - 10, y - 4, 6, 5, wl); hl(x - 11, y - 5, 8, rf); hl(x - 10, y - 6, 6, rf); rect(x + 5, y - 3, 7, 4, wl); hl(x + 4, y - 4, 9, rf); hl(x + 5, y - 5, 7, rf); rect(x - 2, y - 7, 4, 8, wl); for (u = 0; u < 5; u++) hl(x - 2 + (u >> 1), y - 8 - u, 4 - (u >> 1) * 2 || 1, far1('#7890b4')); if (NLIT > 0.3) { px(x - 8, y - 2, lt, NLIT); px(x + 8, y - 1, lt, NLIT); px(x, y - 4, lt, NLIT); } } }
  train(wh, sn);
}
function castle(cx, wh, sn) { /* vineyard rows climb the hill; on top a broken keep and a length of wall */
  var x, y, k, c = mix(far1('#7cb47c'), HZC, 0.08), v1 = far1('#549870'), v2 = far1('#c8d888'), s = far1('#d8c4bc'), s2 = far1('#a894a4'), hole = mix(SK[1], SK[2], 0.6), X = Math.round(cx), rk = far1('#b8a4a4'), i;
  if (sn > 0) { c = mix(c, wh, 0.75 * sn); v2 = mix(v2, wh, 0.9 * sn); v1 = mix(v1, wh, 0.25 * sn); }
  for (x = -86; x <= 84; x++) { if (X + x < 0 || X + x >= W) continue; y = Math.round(poly(CP, x)); vl(X + x, y, 36 - y, c); if (x > 14 && x < 24) vl(X + x, y + 1, Math.min(4, 34 - y), rk); for (k = 3; k < 14; k += 3) if (y + k < 33 && (x < 12 || x > 26) && Math.abs(x) < 62) { if (((x + k) & 3) < 3) px(X + x, y + k, v1); px(X + x, y + k + 1, v2, 0.6); } px(X + x, y, mix(c, v2, 0.5)); }
  /* keep with a torn top, gate wall with an empty window */
  y = 20; for (i = 0; i < 10; i++) { k = [11, 11, 9, 11, 11, 9, 11, 10, 7, 6][i]; vl(X - 9 + i, y - k, k, i > 6 ? s2 : s); if (sn > 0.4) px(X - 9 + i, y - k, wh); } vl(X - 6, y - 7, 3, hole); vl(X - 3, y - 7, 3, hole); hl(X - 9, y - 8, 9, s2, 0.6);
  for (i = 0; i < 15; i++) { k = [6, 4, 4, 6, 6, 4, 4, 6, 6, 4, 3, 3, 2, 1, 1][i]; vl(X + 1 + i, y - k, k, i > 9 ? s2 : s); if (sn > 0.4) px(X + 1 + i, y - k, wh); } rect(X + 5, y - 3, 3, 3, s2); hl(X + 6, y - 4, 1, s2); for (i = 0; i < 9; i++) { k = [2, 2, 3, 5, 5, 3, 3, 5, 5][i]; vl(X - 18 + i, y + 1 - k, k, s); if (sn > 0.4) px(X - 18 + i, y + 1 - k, wh); }
  if (RIA > 0.1) { vl(X - 9, y - 11, 11, RIM, 0.7 * RIA); vl(X - 15, y - 4, 4, RIM, 0.5 * RIA); }
}
/* a small steam train on the embankment; its windows are plain glass or plain lamplight */
function train(wh, sn) {
  var x, i, j, q, c, X = Math.round(S.tr), y = 33, bk = far1('#c4b4a4'), dk = far1('#4c5478'), rd = far1('#c05860'), cr = far1('#ffecc8'), gl = NLIT > 0.25 ? mix('#ffd880', HZC, HZ * 0.6) : far1('#b8dcec'), st = mix(mix(SK[1], '#ffffff', 0.66), HZC, HZ * 0.5);
  hl(0, y + 1, W, sn > 0.4 ? wh : bk); hl(0, y + 2, W, far1('#90a48c'));
  if (X < -90 || X > W + 74) return;
  /* loco on the right end, tender, four carriages */
  rect(X - 9, y - 2, 9, 2, dk); rect(X - 5, y - 4, 5, 2, dk); rect(X - 9, y - 5, 4, 5, dk); hl(X - 10, y - 6, 6, rd); rect(X - 8, y - 4, 2, 2, NLIT > 0.25 ? mix('#ff9c50', HZC, HZ * 0.6) : gl); vl(X - 2, y - 6, 2, dk); px(X - 4, y - 5, far1('#e8b858')); hl(X - 9, y, 9, rd); q = Math.floor(S.tr * 0.5) & 1; px(X - 7 + q, y, cr); px(X - 3 + q, y, cr); px(X, y - 1, NLIT > 0.25 ? '#fff0b0' : cr); if (NLIT > 0.25) glow(X + 1, y - 1, 5, '#ffc870', 0.35 * NLIT);
  rect(X - 15, y - 3, 5, 3, dk); hl(X - 15, y, 5, rd);
  for (i = 0; i < 4; i++) { x = X - 27 - i * 13; rect(x, y - 4, 11, 4, i & 1 ? rd : far1('#589080')); hl(x - 0, y - 5, 11, sn > 0.5 ? wh : cr); for (j = 1; j < 10; j += 3) rect(x + j, y - 3, 2, 1, gl); hl(x + 1, y, 9, dk); px(x + 11, y - 1, dk); }
  /* steam hangs over the train and thins out behind it */
  for (i = 0; i < 26; i++) { q = (i + (S.tr * 0.35) % 1) / 26; x = X - 2 - q * 62; j = Math.round(1 + 2.4 * Math.sin(Math.min(1, q * 2.2) * PI * 0.5) * (0.7 + 0.6 * hsh(Math.floor(S.tr * 0.35) - i))); rect(x - 1 - WD * 8 * q, y - 7 - Math.round(q * 4 * (1 - 0.5 * WD) + hsh((Math.floor(S.tr * 0.35) - i) * 3.1) * 2) - (j >> 1), 4, j, st, 0.85 * (1 - q) * Math.min(1, 0.35 + q * 9)); }
}

/* ---------- the bank ---------- */
/* a hanging willow, kept as a small map: 0 empty, 1 light, 2 middle, 3 dark, 4 trunk */
function growWillow(w, h, sd) {
  var m = new Uint8Array(w * h), x, y, q, st, top, bot, c = w / 2 - 0.5, tw = 3;
  for (x = 0; x < w; x++) { q = (x - c) / (w / 2); st = Math.floor((x + 1.4 * Math.sin(x * 0.9 + sd)) / 2.4); top = h * (0.03 + 0.5 * Math.pow(Math.abs(q + 0.12 * Math.sin(sd)), 2.4)) + 1.5 * n1(x / 4, sd); bot = h * (0.66 + 0.26 * hsh(st * 3.1 + sd) + (Math.abs(q) > 0.75 ? -0.12 : 0)); for (y = Math.round(top); y < bot; y++) m[y * w + x] = y < top + 2 ? 1 : 1 + ((st * 7 + (y > h * 0.36 + 3 * hsh(st) ? 1 : 0) + (q > 0.25 ? 1 : 0)) % 3); }
  for (y = Math.round(h * 0.35); y < h; y++) for (x = 0; x < tw + (y > h - 3 ? 2 : 0); x++) { q = Math.round(c - 1 - (y > h - 3 ? 1 : 0) + x + (h - y) * 0.06 * (sd % 2 ? 1 : -1)); if (!m[y * w + q] || y > h * 0.86) m[y * w + q] = 4; }
  return { w: w, h: h, m: m };
}
/* any other crown: an uneven leafy outline, light from the upper left in broken clumps */
function growTree(w, h, sd, tr) {
  var m = new Uint8Array(w * h), x, y, dx, dy, d, v, hh = h - tr, c = (w - 1) / 2; for (y = 0; y < hh; y++) for (x = 0; x < w; x++) { dx = (x - c) / (w / 2); dy = (y - hh * 0.54) / (hh * 0.54); d = dx * dx * (w < 10 ? 0.9 + 3.6 * clamp(-dy - 0.1, 0, 1) : 1) + dy * dy * 0.94 + 0.62 * (n1(x / 2.6 + y * 0.21, sd) - 0.5) + 0.5 * (n1(y / 2.2 - x * 0.17, sd + 3) - 0.42); if (d > 0.88) continue; v = -dx * 0.55 - dy * 0.55 + 0.9 * (n1(x / 3 + Math.floor(y / 3) * 1.7, sd + 7) - 0.5); m[y * w + x] = v > 0.24 ? 1 : v > -0.24 ? 2 : 3; }
  for (y = Math.floor(hh * 0.6); y >= 0; y--) for (x = 0; x < w; x++) if (m[y * w + x] && !m[(y + 1) * w + x] && !(x && m[(y + 1) * w + x - 1] && m[y * w + x - 1]) && !(x < w - 1 && m[(y + 1) * w + x + 1] && m[y * w + x + 1])) m[y * w + x] = 0; /* no loose leaves in the air */
  d = w > 12 ? 3 : w > 6 ? 2 : 1; for (y = Math.floor(hh * 0.8); y < h; y++) for (x = 0; x < d; x++) if (!m[y * w + Math.floor(c) + x] || y >= hh - 1) m[y * w + Math.floor(c) + x] = 4;
  return { w: w, h: h, m: m };
}
var TREE = null;
var GRN = [['#a4dc78', '#80c870', '#5cac74'], ['#98d484', '#6cbc80', '#489c7c'], ['#b8dc7c', '#90c874', '#68ac70'], ['#8cd09c', '#64b490', '#449484'], ['#fff0f4', '#ffc8d8', '#e89cb8']];
function tree(x, k, g) {
  var o = TREE[k], w = o.w, h = o.h, m = o.m, y, j, c, u, sh, x0 = Math.round(x - w / 2), y0 = 38 - h, wl = k < 3, L = [0, A(GRN[g][0]), A(GRN[g][1]), A(GRN[g][2]), A('#a88c80')], wh = A('#f4f8ff'), le = WD * (wl ? 2.5 + 7.5 * gust(x) * (0.5 + 0.5 * WD) : 0.6 + 2.6 * gust(x)) * (wl ? 1 : h / 20), sg = Math.sin(t * 0.9 + x * 0 + k * 2) * (wl ? 0.9 : 0.5 + WD), rim = mix(L[1], RIM, 0.62 * RIA), s2 = sm(cv), iy = slu * 0.5, p;
  if (s2 > 0) { L[1] = mix(L[1], wh, 0.88 * s2); L[2] = mix(L[2], wh, 0.42 * s2); L[3] = mix(L[3], wh, 0.2 * s2); } else if (iy > 0) L[1] = mix(L[1], wh, iy);
  for (y = 0; y < h; y++) { u = wl ? y / h : 1 - y / h; sh = Math.round(-le * u * u + sg * u * (0.4 + WD) * (wl ? 1 : u)); for (j = 0; j < w; j++) { c = m[p = y * w + j]; if (!c) continue; px(x0 + j + (c === 4 ? 0 : sh), y0 + y, RIA > 0.1 && c !== 4 && j < w * 0.6 && (j < 2 || !m[p - 2]) ? rim : L[c]); } }
}
function house(x, w, h, wall, roof, k) {
  var y = 38, i, rh = Math.min(8, Math.round(w * 0.36)), wc = A(wall), rc = A(roof), wh = A('#f6faff'), lx = 0, n;
  rect(x, y - h, w, h, wc); vl(lx ? x : x + w - 1, y - h, h, scl(wc, 0.85)); if (RIA > 0.1) vl(lx ? x + w - 1 : x, y - h, h, mix(wc, RIM, 0.7 * RIA));
  for (i = 0; i < rh; i++) { n = k & 1 ? Math.round(i * (w / 2) / rh) : Math.round(i * 0.7); hl(x - 1 + n, y - h - 1 - i, w + 2 - n * 2, i > rh - 1 - Math.round(cv * rh) ? wh : rc); } if (cv > 0.5) hl(x - 1, y - h - 1, w + 2, rc);
  if (k & 2) { rect(x + w - 5, y - h - rh - 2, 2, 4, A('#d08880')); if (k > 5) puffs(x + w - 4, y - h - rh - 3, 0.5, k); }
  n = NLIT; for (i = 2; i < w - 3; i += 5) { rect(x + i, y - h + 2, 2, 3, n > 0.1 && hsh(x + i) < 0.75 ? mix(A('#7c9cb4'), mix('#ffd870', HZC, HZ * 0.6), n) : A('#7c9cb4')); if (h > 11 && i !== 7) rect(x + i, y - h + 8, 2, 3, n > 0.1 && hsh(x + i * 3) < 0.7 ? mix(A('#7c9cb4'), mix('#ffc860', HZC, HZ * 0.6), n) : A('#7c9cb4')); }
  rect(x + 7, y - 5, 3, 5, A('#a8646c')); if (n > 0.2) glow(x + (w >> 1), y - h + 5, 9, '#ff9c40', 0.22 * n * (1 - HZ));
}
function puffs(x, y, a, sd) { /* chimney smoke of the village: a slim plume leaning with the wind */ for (var i = 0; i < 5; i++) { var q = (t * 0.16 + i / 5 + sd * 0.13) % 1; rect(x - WD * 22 * q + Math.sin(i * 2 + t * 0.4), y - q * lerp(9, 3, Math.min(1, WD)), q > 0.4 ? 2 : 1, q > 0.4 ? 2 : 1, mix(SK[1], '#ffffff', 0.4), a * (1 - q)); } }
function win(x, y, w, h) { var n = NLIT; rect(x, y, w, h, n > 0.1 && hsh(x * 0 + y * 3 + w + h) >= 0 ? mix(A('#7c9cb4'), mix('#ffd070', HZC, HZ * 0.6), n) : A('#7c9cb4')); }
function church(x) { var y = 38, w = A('#fff0dc'), w2 = A('#dcc8cc'), r = A('#6c8cbc'), r2 = A('#5474a8'), i, wh = A('#f6faff'), k = cv > 0.5; rect(x - 6, y - 18, 10, 18, w); rect(x + 2, y - 18, 2, 18, w2); for (i = 0; i < 11; i++) { hl(x - 6 + Math.round(i * 0.46), y - 19 - i, Math.max(1, 10 - Math.round(i * 0.92)), k && i > 1 && i < 8 ? wh : r); if (i < 8) px(x + 3 - Math.round(i * 0.46), y - 19 - i, r2); } hl(x - 7, y - 19, 12, w2); rect(x + 4, y - 11, 21, 11, w); for (i = 0; i < 6; i++) hl(x + 4, y - 12 - i, 22 - i, cv * 6 > 5 - i ? wh : r); hl(x + 4, y - 12, 22, r2); rect(x - 3, y - 16, 4, 4, A('#fffaf0')); px(x - 2, y - 15, A('#50507c')); px(x - 1, y - 14, A('#50507c')); for (i = 0; i < 4; i++) win(x + 7 + i * 5, y - 9, 2, 5); win(x - 3, y - 10, 3, 3); rect(x - 3, y - 6, 4, 6, A('#a8646c')); if (RIA > 0.1) vl(x - 6, y - 18, 18, mix(w, RIM, 0.75 * RIA)); if (NLIT > 0.2) glow(x + 14, y - 7, 10, '#ff9c40', 0.22 * NLIT * (1 - HZ)); }
/* tower mill: tapered white tower, blue cap, six straight sails */
function windmill(x) {
  var y = 38, i, w, a, j, wl = A('#fff4e4'), w2 = A('#d8c4c8'), cp = A('#5c84b4'), sl = A('#d06c64'), ar = A('#8c6c74'), wh = A('#f6faff'), hx = x - 5, hy = y - 22; for (i = 0; i < 21; i++) { w = 6 - Math.round(i * 0.13); hl(x - w, y - 1 - i, w * 2 + 1, wl); hl(x + w - 2, y - 1 - i, 3, w2); } for (i = 0; i < 4; i++) hl(x - 4 + (i > 2 ? 1 : 0), y - 22 - i, 9 - (i > 2 ? 2 : 0), cv > 0.5 && i > 1 ? wh : cp); win(x, y - 15, 2, 3); win(x - 2, y - 8, 2, 3); rect(x - 1, y - 4, 3, 4, A('#a8646c')); hl(x - 7, y - 11, 15, w2); if (RIA > 0.1) vl(x - 5, y - 20, 9, mix(wl, RIM, 0.7 * RIA));
  for (i = 0; i < 6; i++) { a = S.wh + i * TAU / 6; for (j = 2; j < 15; j++) { px(hx + Math.cos(a) * j, hy + Math.sin(a) * j, ar); if (j > 4) px(hx + Math.cos(a) * j - Math.sin(a) * 1.3, hy + Math.sin(a) * j + Math.cos(a) * 1.3, sl); } } rect(hx - 1, hy - 1, 3, 3, ar);
}
var MZ = null;
function mill(x) { /* stone foot, timber top, wheel on its left turning in the side stream */
  var y = 38, w = A('#ffe8d0'), st = A('#c8bcc8'), r = A('#c86c74'), wh = A('#f6faff'), i, a, wx = x - 8, wy = y - 1, c = A('#a87c84'), c2 = A('#7c5c78'), b = A('#dce8f0'); rect(x, y - 16, 24, 16, w); rect(x, y - 6, 24, 6, st); for (i = 0; i < 8; i++) hl(x - 1 + i, y - 17 - i, 26 - 2 * i, cv * 8 > 7 - i ? wh : r); for (i = 0; i < 3; i++) { rect(x + 4 + i * 7, y - 13, 3, 4, NLIT > 0.1 ? mix(A('#7c9cb4'), mix('#ffd070', HZC, HZ * 0.6), NLIT) : A('#7c9cb4')); } rect(x + 14, y - 6, 4, 6, A('#8c5c70')); if (NLIT > 0.2) glow(x + 12, y - 11, 12, '#ff9c40', 0.22 * NLIT * (1 - HZ)); if (RIA > 0.1) vl(N > U ? x + 23 : x, y - 16, 16, mix(w, RIM, 0.7 * RIA));
  for (i = 0; i < 44; i++) { a = i / 44 * TAU; px(wx + Math.round(Math.cos(a) * 8), wy + Math.round(Math.sin(a) * 8), c); px(wx + Math.round(Math.cos(a) * 7), wy + Math.round(Math.sin(a) * 7), c); } for (i = 0; i < 8; i++) { a = S.wh + i * TAU / 8; line(wx, wy, wx + Math.cos(a) * 7, wy + Math.sin(a) * 7, c2); rect(wx + Math.cos(a) * 9 - 0.5, wy + Math.sin(a) * 9 - 0.5, 2, 2, Math.sin(a) < 0 && Math.cos(a) < 0.3 ? b : c); } rect(wx - 1, wy - 1, 3, 3, c2); }
/* three old gabled granaries */
function granary(x) { var y = 38, i, j, k, c, h, wh = A('#f6faff'); for (k = 0; k < 3; k++) { c = A(['#d8806c', '#f0c890', '#c87880'][k]); h = [15, 13, 17][k]; j = x + k * 15; rect(j, y - h, 14, h, c); for (i = 0; i < 7; i++) { rect(j + i, y - h - 1 - i, 14 - i * 2, 1, c); if (k !== 1 || i % 2 === 0) { px(j + i, y - h - 1 - i, cv > 0.4 ? wh : A('#fff0dc')); px(j + 13 - i, y - h - 1 - i, cv > 0.4 ? wh : A('#fff0dc')); } } vl(j + 13, y - h, h, scl(c, 0.86)); hl(j, y - 7, 13, A('#fff0dc'), 0.7); win(j + 6, y - h - 2, 2, 3); for (i = 0; i < 3; i++) { win(j + 2 + i * 4, y - h + 2, 2, 3); if (i !== 1) win(j + 2 + i * 4, y - 5, 2, 3); } rect(j + 5, y - 5, 4, 5, A('#7c5c78')); if (RIA > 0.1) vl(j, y - h, h, mix(c, RIM, 0.6 * RIA)); } if (NLIT > 0.2) glow(x + 22, y - 10, 16, '#ff9c40', 0.2 * NLIT * (1 - HZ)); }
/* rows of vines on wires, low enough to see the castle over them */
function vines(x, w) { var i, a = A('#8cc870'), b = A('#5ca06c'), p = A('#a88c88'), g = A('#a878b8'), wh = A('#f4f8ff'); for (i = 0; i < w; i += 6) { if (x + i < -6 || x + i > W) continue; vl(x + i + 2, 34, 4, p); rect(x + i, 32, 5, 3, b); hl(x + i + (i % 12 ? 1 : 0), 31, 4, cv > 0.4 ? wh : a); px(x + i + 1, 33, a); if (cv < 0.4) px(x + i + 3, 34, g); } }
function lamp(x, h) { var c = A('#7c849c'), y = 38; vl(x, y - h, h, c); rect(x - 1, y - h - 3, 3, 3, mix(A('#e8f0f0'), '#fff0b8', NLIT)); hl(x - 1, y - h - 4, 3, c); glow(x, y - h - 2, 8, '#ffb858', 0.5 * NLIT); }
/* a small boat tied up by its bow line to a ring post; it swings in the wake, nobody in it */
function skiff(x, y, c1, c2, sd) { var b = Math.round(Math.sin(t * 1.1 + sd) * (0.6 + chop)), i, dx = Math.round(Math.sin(t * 0.5 + sd) * 2.5), c = A(c1), d = A(c2), l = A('#fff4e4'); x += dx; y += b; hl(x - 7, y - 3, 15, l); hl(x - 6, y - 2, 13, c); hl(x - 5, y - 1, 11, d); px(x - 8, y - 4, l); px(x + 7, y - 4, l); hl(x - 3, y - 3, 3, d); hl(x + 2, y - 3, 3, d); hl(x - 6, y, 13, mix(SK[2], '#ffffff', 0.4), 0.45); if (cv > 0.4) hl(x - 5, y - 4, 11, A('#f6faff')); vl(x - 14 - dx, y - 7 - b, 7, A('#fffaf0')); line(x - 14 - dx, y - 6 - b, x - 8, y - 3, A('#e8d8c0')); }

/* what stands where: x, kind, ... */
var MAP = [[36, 'h', 20, 15, '#ffdcd0', '#c8687c', 3], [59, 'h', 16, 12, '#fff0c8', '#dc8058', 6], [92, 'h', 22, 17, '#d8e4f4', '#cc6c64', 7], [117, 't', 8, 2], [130, 'h', 17, 13, '#ffe0b8', '#a86c94', 2], [158, 's'], [196, 'h', 21, 15, '#f8f0ec', '#dc7c60', 3], [219, 'h', 16, 11, '#f4c8c4', '#8078ac', 6], [246, 'h', 20, 14, '#d4e8d8', '#b8646c', 7], [276, 'h', 18, 12, '#fff4e4', '#d87468', 3], [84, 'l'], [152, 'l'], [240, 'l'], [306, 't', 7, 0],
  [402, 't', 6, 1], [426, 't', 8, 3], [512, 't', 7, 2], [538, 't', 0, 0], [592, 't', 1, 2], [640, 't', 2, 0], [702, 't', 0, 2], [748, 't', 1, 0], [806, 't', 2, 2],
  [872, 't', 9, 4], [890, 'h', 22, 10, '#fff4e4', '#d87468', 7], [924, 't', 10, 4], [946, 't', 9, 0], [964, 't', 10, 4], [982, 't', 9, 4], [1002, 't', 10, 0], [1050, 't', 6, 3],
  [1112, 't', 3, 1], [1131, 't', 4, 0], [1158, 't', 5, 1], [1180, 't', 3, 3], [1196, 't', 4, 1], [1228, 't', 5, 0], [1247, 't', 3, 1], [1276, 't', 4, 3], [1293, 't', 5, 1], [1318, 't', 3, 0], [1346, 't', 4, 1], [1364, 't', 5, 3], [1392, 't', 3, 1], [1418, 't', 4, 0], [1436, 't', 5, 1], [1466, 't', 3, 1],
  [1500, 'h', 18, 9, '#ffe8d0', '#a86c94', 7], [1524, 't', 8, 0], [1575, 'x'], [1606, 'h', 20, 10, '#fff4e4', '#c8687c', 6], [1642, 't', 7, 1], [1690, 't', 1, 2],
  [1838, 't', 0, 0], [1905, 't', 7, 0], [1974, 'h', 20, 11, '#ffdcd0', '#6c8cbc', 7], [2004, 't', 9, 4], [2046, 't', 6, 0], [2080, 't', 8, 2], [2128, 't', 4, 1], [2146, 't', 3, 1],
  [2190, 'v', 150], [2352, 't', 9, 2], [2372, 'v', 190], [2590, 't', 5, 3], [2606, 't', 3, 1], [2660, 'm'], [2716, 't', 2, 0], [2752, 'h', 18, 12, '#fff0c8', '#c8687c', 3], [2790, 't', 6, 1], [2852, 't', 7, 1], [2890, 't', 6, 3],
  [3002, 't', 8, 1], [3036, 't', 6, 0], [3064, 't', 7, 3], [3094, 't', 6, 1], [3120, 't', 8, 0], [3154, 't', 0, 2], [3190, 't', 7, 1], [3216, 't', 6, 3],
  [3300, 'a'], [3356, 't', 9, 0], [3384, 'l'], [3392, 'h', 19, 12, '#d8e4f4', '#dc8058', 7], [3440, 't', 7, 2], [3474, 't', 3, 1], [3496, 't', 4, 1], [3534, 't', 1, 0], [3572, 't', 8, 1]];
var GATE = 1950, BRG = [[462, 14, 0], [2946, 14, 1]];
function quay(X) { return (X > 24 && X < 312) || (X > 3284 && X < 3410); }
function inlock(X) { return X >= GATE - 14 && X < GATE + 156; }
function wrapX(X) { return X < 0 ? X + PER : X >= PER ? X - PER : X; }
function sxOf(X) { X = Math.round(X - S.V); return X < -PER / 2 ? X + PER : X > PER / 2 ? X - PER : X; }
function bank() { /* drawn in two halves at different heights while a lock step is in sight */
  var g = sxOf(GATE), E = 42 - Math.round(fld * 5); EDGE = E; S.gx = g; S.lkv = g > 0 && g < W;
  if (!TREE) TREE = [growWillow(33, 25, 3), growWillow(27, 22, 6), growWillow(37, 24, 9), growTree(8, 28, 3, 3), growTree(8, 25, 5, 3), growTree(9, 29, 8, 3), growTree(23, 24, 11, 6), growTree(19, 21, 14, 5), growTree(21, 19, 17, 6), growTree(13, 13, 21, 4), growTree(15, 14, 24, 4)];
  if (!S.lkv) { OY = g <= 0 ? -Math.round(S.lev) : 0; bankPart(); OY = 0; return; }
  clip.x1 = g; OY = STEP - Math.round(S.lev); bankPart(); clip.x1 = W; clip.x0 = g; OY = -Math.round(S.lev); bankPart(); clip.x0 = 0; OY = 0;
}
function bankPart() {
  var x, i, e, g1 = A('#a4dc94'), g2 = A('#88cc88'), g3 = A('#6cb484'), pa = A('#f4e0b8'), wh = A('#f6faff'), sn = sm(cv), q, X;
  if (sn > 0) { g1 = mix(g1, wh, 0.95 * sn); g2 = mix(g2, wh, 0.9 * sn); g3 = mix(g3, A('#c8d4ec'), 0.85 * sn); pa = mix(pa, A('#e4e8f4'), sn); } if (slu > 0) { g1 = mix(g1, A('#d0d8dc'), slu * 0.55); pa = mix(pa, A('#c8c8d4'), slu * 0.6); }
  hl(0, 35, W, g2); rect(0, 36, W, 2, g1); hl(0, 38, W, pa); rect(0, 39, W, 2, g2); rect(0, 41, W, 9, g3);
  if (S.ha > 0.02) for (i = 0; i < 60; i++) if (hsh(i * 1.9) < S.ha) { X = ((hsh(i * 5.7) * 1200 - S.V) % 137 + 137) % 137; px(X, 36 + (i % 5), '#ffffff'); }
  if (w1.windy > 0.1) for (x = 0; x < W; x++) { q = gust(x); if (q > 0.6) vl(x, 35, 2, '#ffffff', (q - 0.6) * 0.8 * w1.windy * D); }
  stone(sn, pa, wh);
  if (U * SUN + N * MOON > 0.1) shadows(mix(g3, '#2c2850', 0.45));
  for (i = 0; i < MAP.length; i++) { e = MAP[i]; x = sxOf(e[0]); if (x < -200 || x > W + 26 || (x < -60 && e[1] !== 'v')) continue; switch (e[1]) { case 't': tree(x, e[2], e[3]); break; case 'h': house(x, e[2], e[3], e[4], e[5], e[6]); break; case 's': church(x); break; case 'm': mill(x); break; case 'x': windmill(x); break; case 'a': granary(x); break; case 'v': vines(x, e[2]); break; case 'l': lamp(x, 12); break; } }
  edge(wh);
}
function stone(sn, pa, wh) { /* quay walls and the deep lock wall */
  var x, X, y, s = A('#dccccc'), s2 = A('#b8a8b4'), s3 = A('#90a498'), l = A('#fff0e4'); for (x = clip.x0; x < clip.x1; x++) { X = wrapX(S.V + x); if (quay(X)) { vl(x, 37, 2, sn > 0.4 ? wh : pa); vl(x, 39, 6, X % 7 === 0 ? s2 : s); if (sn < 0.5) px(x, 39, l); if (X % 7 && ((X / 7 | 0) & 1)) px(x, 41, s2); }
    else if (inlock(X)) { vl(x, 37, 2, sn > 0.4 ? wh : pa); vl(x, 39, 13, s); px(x, 39, sn > 0.4 ? wh : l); for (y = 42; y < 52; y += 3) { px(x, y, s2); if ((X + (y & 1) * 5) % 9 === 0) vl(x, y + 1, 2, s2); } for (y = 43; y < 52; y++) if ((X + y) % 3) px(x, y, s3, 0.6); if (X === GATE + 20 || X === GATE + 92) for (y = 40; y < 52; y += 2) hl(x, y, 4, A('#68788c')); } }
}
function shadows(sh) { var i, e, x, y, w; for (i = 0; i < MAP.length; i++) { e = MAP[i]; if (e[1] === 'v' || e[1] === 'l') continue; x = sxOf(e[0]); if (x < -60 || x > W + 60) continue; w = e[1] === 'h' ? e[2] : e[1] === 'a' ? 44 : 12; for (y = 36; y < 41; y++) hl(x + (e[1] === 't' || e[1] === 'x' ? -6 : 0) + (y - 35) * 4, y, w, sh, 0.5 * Math.max(U * SUN, N * MOON)); } }
/* reeds and white mooring posts stand at the water's edge */
function edge(wh) {
  var x, i, k, h, c = A('#94c878'), c2 = A('#70ac78'), b = A('#b08070'), w = A('#fffaf0'), w2 = A('#d4c4cc'), le, X, rd;
  for (k = Math.floor((S.V - 6) / 4); k * 4 < S.V + W + 6; k++) { X = ((k * 4) % PER + PER) % PER; h = hsh(X * 3.3); if (quay(X) || inlock(X) || inlock(X + 10)) continue; rd = (X > 1690 && X < 1870) || (X > 800 && X < 860) || (X > 3230 && X < 3280); if (h > (rd ? 0.8 : 0.16)) continue; x = Math.round(k * 4 - S.V + h * 4); h = 3 + Math.round(hsh(X * 1.7) * (rd ? 7 : 2)); le = WD * (1 + 2 * gust(x)) + Math.sin(t * 1.1 + X) * 0.3; for (i = 0; i < h; i++) { px(x - Math.round(le * i * i / h / h * 1.6), 42 - i, cv > 0.4 && i > h - 2 ? wh : i > h - 3 && h > 6 ? b : c); if (i < h - 1) px(x + 1 - Math.round(le * i * i / h / h * 1.6), 42 - i, c2); } }
  for (k = 60; k < PER; k += 180) { if (quay(k) || inlock(k)) continue; x = sxOf(k); if (x < -3 || x > W) continue; rect(x, 34, 3, 9, w); vl(x + 2, 35, 8, w2); rect(x, 36, 3, 2, A('#e05c5c')); if (cv > 0.3) hl(x, 33, 3, wh); }
}

/* ---------- the river ---------- */
function water() {
  var E = EDGE, y, q, lt = mix(SK[2], '#ffffff', 0.35), i, k, n, x, w0 = mix(SK[2], WQ, 0.4), rough = clamp(chop + pr.rain * 0.25 + pr.downpour * 0.45 + pr.hail * 0.2, 0, 1.2), str = 1 - 0.5 * Math.min(1, rough) - 0.45 * fld - 0.35 * slu - 0.2 * cv, E2 = E + STEP - Math.round(S.lev), dx = S.gx - 64;
  for (y = E; y < H; y++) { q = S.lkv ? clamp(Math.round(64 + dx * (y - HV) / WH), 0, W) : 0; if (q < W) level(y, E, q, W, rough, str, w0); if (q > 0 && y >= E2) level(y, E2, 0, q, rough, str, w0); }
  i = mix(WQ, '#1c2c58', 0.3); hl(S.lkv ? S.gx : 0, E, W, i, 0.5); if (S.lkv) for (x = 0; x < S.gx; x++) if (x < 64 + dx * (E2 - HV) / WH) px(x, E2, i, 0.5);
  /* sun and moon lay a path of short bars */
  if (U * SUN > 0.05) path(SX, U * SUN, mix(SK[2], '#fff0a8', 0.55), E); if (N * MOON > 0.05) path(MX, N * MOON * 0.9, C('#dce8ff'), E);
  /* long calm ripples travelling with the river, faster the nearer they are */
  for (i = 0; i < 18; i++) { q = hsh(i * 7.7); y = E + 2 + Math.floor(q * (H - E - 3)); k = (y - HV) / WH; n = 170; x = ((hsh(i * 3.3) * n + S.d * k - t * WD * 5) % n + n) % n - 26; hl(Math.round(x), y, 5 + Math.round(q * 12), lt, 0.28 * (1 - chop * 0.6)); }
  if (fld > 0.05) for (i = 0; i < 18; i++) { q = hsh(i * 4.7); y = E + 2 + Math.floor(q * (H - E - 3)); x = ((hsh(i * 2.3) * 180 + t * (22 + 18 * q)) % 180 + 180) % 180 - 30; hl(Math.round(x), y, 9 + Math.round(q * 14), i & 1 ? mix(WQ, '#ffffff', 0.3) : mix(WQ, '#604860', 0.3), 0.6 * fld); }
  if (chop > 0.05) for (i = 0; i < 40; i++) wave(i, E);
}
function level(y, E, x0, x1, rough, str, w0) { var q = (y - E) / (H - E), s = sm(q * 1.5); waterRow(y, clamp(2 * E - 1 - y, 0, E - 1), Math.round(Math.sin(y * 1.1 + t * 1.5) * (0.35 + rough * 1.8) * (0.3 + q * 1.5)), clamp(lerp(0.8, 0.45, q) * str, 0.06, 0.9), lerp(w0[0], WQ[0], s), lerp(w0[1], WQ[1], s), lerp(w0[2], WQ[2], s), x0, x1); }
function waterRow(y, sy, so, am, r, g, b, x0, x1) { var p = (y * W + x0) * 3, o = sy * W * 3, x, q; for (x = x0; x < x1; x++, p += 3) { q = x + so; if (q < 0) q = 0; else if (q > 127) q = 127; q = o + q * 3; fb[p] = r + (fb[q] - r) * am; fb[p + 1] = g + (fb[q + 1] - g) * am; fb[p + 2] = b + (fb[q + 2] - b) * am; } }
function path(x0, a, col, E) { /* one bright column, broken by the ripples, wider as it comes nearer */
  for (var y = E; y < H; y++) { var q = y - E, n = Math.sin(t * 1.2 + y * 1.7), m = Math.sin(t * 0.9 + y * 2.9 + 1), f = y > 53 ? 0.6 : 0.85, w = 7 + Math.round(q * 0.22 + 2.4 * n), s = 1 - chop * 0.35; hl(Math.round(x0 - w / 2 + m * (0.4 + q * 0.09)), y, w, col, a * f * s); if ((y & 1) && m > 0) hl(Math.round(x0 + (n > 0 ? 6 : -10) + q * 0.1), y, 4, col, a * f * s * 0.6); } }
/* a wave: thin bright crest falling away to one side, foam streaks behind it */
function wave(i, E) { var q = (i + hsh(i * 3.7)) / 40, y = Math.round(E + 2 + q * q * 19), z = 0.5 + q * 1.1, n = 176, x = Math.round(((hsh(i * 5.1) * n + S.d * (y - HV) / WH + t * (3 + 3 * z)) % n + n) % n - 24), u = 0.5 + 0.5 * Math.sin(t * 1.5 + i * 2.1), w = Math.round((6 + 10 * z) * (0.5 + 0.5 * u)), h = chop * (0.4 + 0.6 * u) * z, bd, cr; if (hsh(i * 9.1) > chop) return; bd = mix(WQ, '#183058', 0.2); cr = mix(SK[2], '#ffffff', 0.6); hl(x + 1, y + 1, w, bd, 0.55); hl(x, y, w, mix(WQ, cr, 0.45), 0.9); if (h > 0.35) hl(x + 1, y - 1, Math.round(w * 0.6), cr); if (h > 0.8) { hl(x + 3, y - 2, Math.round(w * 0.28), cr); hl(x + Math.round(w * 0.7), y + 2, Math.round(w * 0.4), cr, 0.5); } }
/* front: rows below the barge; back: rows between bank and barge */
function onWater(front) {
  var i, q, y, x, w, k, n, c, c2, a, E = EDGE, z, j;
  function lane(i, m) { q = hsh(i * 3.9); y = front ? 58 + Math.floor(q * 6) : 44 + Math.floor(q * 9); k = (y - HV) / WH; n = 196; z = (y - 38) / 24; x = Math.round(((hsh(i * 6.3 + m) * n + S.d * k) % n + n) % n - 40); }
  if (cv > 0.04) for (i = front ? 1 : 0; i < 22; i += 2) { lane(i, 1); w = Math.round((10 + 14 * hsh(i * 2.1)) * z * sm(cv * 1.5 - 0.5 * hsh(i))); if (w < 2) continue; c = mix(SK[2], '#ffffff', 0.55); c2 = mix(WQ, SK[1], 0.55); hl(x + 1, y - 1, w - 2, c); hl(x, y, w, c); if (z > 0.6) hl(x + 2, y + 1, w - 3, c); hl(x + 1, y + (z > 0.6 ? 2 : 1), w - 2, c2); px(x + (w >> 1), y, c2); }
  if (slu > 0.04) for (i = front ? 1 : 0; i < 30; i += 2) { lane(i, 2); w = Math.round((9 + 15 * hsh(i * 2.7)) * z * sm(slu * 1.5 - 0.5 * hsh(i))); if (w < 2) continue; c = mix(mix(SK[1], SK[2], 0.6), '#ffffff', 0.25); c2 = mix(WQ, SK[1], 0.5); for (j = 0; j < 3; j++) hl(x + Math.round(3 * hsh(i * 5 + j)), y - 1 + j, w - Math.round(5 * hsh(i + j * 3)), j === 2 ? c2 : c, 0.92); }
  a = Math.max(pr.rain, pr.downpour, pr.storm * 0.6, pr.sleet * 0.4); c = mix(SK[2], '#ffffff', 0.6); if (a > 0.03) for (i = front ? 1 : 0; i < 44 * a; i += 2) { q = t * (pr.downpour > 0.5 ? 1.5 : 0.95) + hsh(i * 4.3); n = Math.floor(q); q -= n; z = hsh(i * 7.1 + n * 1.7); y = front ? 57 + Math.floor(z * 7) : E + 2 + Math.floor(z * (55 - E)); x = Math.floor(hsh(i * 3.3 + n * 2.3) * W); w = 1 + Math.round(q * (1 + (y - 40) * 0.12)); if (q < 0.25) { px(x, y - 1, c, 0.8); px(x, y, c, 0.6); } else { hl(x - w + 1, y - 1, w * 2 - 1, c, 0.6 * (1 - q)); px(x - w, y, c, 0.7 * (1 - q)); px(x + w, y, c, 0.7 * (1 - q)); hl(x - w + 1, y + 1, w * 2 - 1, c, 0.6 * (1 - q)); } }
  a = pr.hail; if (a > 0.03) for (i = front ? 1 : 0; i < 26 * a; i += 2) { q = t * 1.2 + hsh(i * 4.1); n = Math.floor(q); q -= n; z = hsh(i * 7.9 + n * 1.3); y = front ? 58 + Math.floor(z * 6) : E + 3 + Math.floor(z * 9); x = Math.floor(hsh(i * 2.9 + n * 2.7) * W); if (q < 0.4) { w = Math.round(Math.sin(q / 0.4 * PI) * 3); hl(x - 1, y, 3, '#ffffff'); if (w > 0) { px(x - 1 - (w > 1 ? 1 : 0), y - w, '#ffffff'); px(x + 1 + (w > 1 ? 1 : 0), y - w, '#ffffff'); px(x, y - 1, '#ffffff'); } } else { w = 1 + Math.round(q * 3); px(x - w, y, c, 1 - q); px(x + w, y, c, 1 - q); hl(x - w + 1, y + 1, w * 2 - 1, c, 0.7 * (1 - q)); } }
}
/* lily pads and drifting leaves close to the viewer; they sink from sight in ice and flood */
function pads() { var k, i, x, y, X, w, z = clamp(1 - cv - fld - slu, 0, 1) * (1 - chop * 0.6), c = A('#6cbc7c'), c2 = A('#a0dc88'), b = S.V0 * 2.4; if (z < 0.1) return; for (k = Math.floor((b - 12) / 9); k * 9 < b + W + 8; k++) { X = ((k % 960) + 960) % 960; if (n1(X / 11, 71) < 0.62) continue; i = hsh(X * 3.1); x = Math.round(k * 9 - b + i * 6); y = 60 + Math.floor(hsh(X * 5.7) * 4); w = Math.round((3 + i * 5) * z); if (w < 2) continue; hl(x, y, w, c2); if (w > 4) hl(x + 1, y + 1, w - 2, c); } }

/* ---------- upright planes in true perspective ---------- */
function wallq(x1, z1, x2, z2, hT, hB, col, col2, rail) { var a = 64 + x1 / z1, b = 64 + x2 / z2, i1 = 1 / z1, i2 = 1 / z2, s, u, iz, T, B, e, w; if (a > b) { s = a; a = b; b = s; s = i1; i1 = i2; i2 = s; } if (b < 0 || a > W || b - a < 0.5) return; for (s = Math.max(0, Math.round(a)); s < Math.min(W, Math.round(b)); s++) { u = (s - a) / (b - a); iz = lerp(i1, i2, u); T = Math.round(HV - hT * iz); B = Math.round(HV - hB * iz); w = u * i2 / iz; e = Math.floor(w * 9); vl(s, T, B - T, e & 1 ? col : col2); if (rail) { vl(s, T, Math.max(1, Math.round(iz)), rail); T = Math.round(HV - (hT - 3.2) * iz); vl(s, T, Math.max(1, Math.round(iz * 0.7)), col2); T = Math.round(HV - lerp(hT - 1, hB + 1, clamp(w, 0, 1)) * iz); if (T < B) vl(s, T, 1, rail, 0.5); } } }
/* the gate ahead: two leaves, the far one folds back along the far wall, the near one swings out of the frame */
function gate() {
  if (S.gx < -40 || S.gx > W + 40) return; var d = S.V0 - Math.floor(S.V0), dx = S.gx - 64 - d * 0, a = lerp(0.15, -PI / 2, sm(S.op)), g = A('#6c9c94'), g2 = A('#588880'), w = cv > 0.4 ? A('#f6faff') : A('#fffaf0'), top = -WH + 4 + S.lev, sn = 32 * Math.sin(a), cs = 0.355 * Math.cos(a), i, q, x, z, y;
  wallq(dx, 1, dx + sn, 1 - cs, top, -WH, g, g2, w); if (S.op < 0.75) wallq(dx, 0.3, dx + sn, 0.3 + cs, top, -WH, g, g2, w);
  /* the stone cheek with its signal: red while the gate is shut, green when it opens */
  OY = S.gx > 0 ? STEP - Math.round(S.lev) : 0; if (!S.lkv) OY = 0; x = S.gx - 21; vl(x + 1, 25, 13, A('#7c849c')); rect(x, 21, 3, 5, A('#50587c')); q = S.op > 0.05 || S.ls > 2 ? 1 : 0; rect(x, q ? 24 : 21, 3, 2, q ? '#60f0a0' : '#ff6058'); glow(x + 1, q ? 24 : 22, 6, q ? '#40e080' : '#ff5040', 0.3 + 0.2 * (U + N)); OY = 0;
  /* water squirts through the joint on the way down */
  if (S.lev > 0.5 && S.op < 0.4) for (i = 0; i < 7; i++) { q = (t * 1.3 + i / 7) % 1; z = 0.64; x = 64 + (dx + 5) / z; y = HV + (WH - 1 - S.lev * 0.4) / z; rect(x - 2 - q * 9 * (i & 1 ? 1 : 0.6), y - 8 + q * q * 9, 2, 1, '#ffffff', 0.8 * (1 - q)); }
}
/* a stone or brick bridge over the river in true perspective: one abutment on the far bank, a flat arch over the barge, a slender pier with a cutwater between us and the barge, and a second arch over the viewer to the near bank */
var USZ = null, ZP = 0.36;
function hu(z) { var q = z > ZP ? (z - 0.68) / 0.32 : z > 0.2 ? (z - 0.2) / 0.16 : 0; return 4.5 + 4 * Math.sqrt(Math.max(0, 1 - q * q)); }
function soffit() { /* where a sight line meets the vault: rows 0-27 the nearest place, 28-55 the far half seen under the edge */ var y, z; USZ = []; for (y = 0; y < 28; y++) { for (z = 0.12; z < 1; z += 0.002) if (hu(z) / z <= HV - y) break; USZ.push(z < 1 ? z : 0); } for (y = 0; y < 28; y++) { for (z = 1; z > 0.5; z -= 0.002) if (hu(z) / z >= HV - y) break; USZ.push(z > 0.501 && z < 0.999 ? z : 0); } }
function B(col) { var e = C(col); return mix([e[0] * DAMB[0] / 255, e[1] * DAMB[1] / 255, e[2] * DAMB[2] / 255], HZC, 0.05 + HZ * 0.5); }
var STONE = [['#f4e4c8', '#dcc4a8', '#b8a098', '#94808c', '#7c6c80'], ['#f0c0a0', '#d08870', '#b06860', '#8c5460', '#704860']];
function bridgeAt(b) { return ((b[0] - S.V0 - 64 + PER / 2) % PER + PER) % PER - PER / 2 + 0.5; }
function bridge(b) {
  var d = bridgeAt(b), w = b[1], p = STONE[b[2]], c0 = B(p[0]), c1 = B(p[1]), c2 = B(p[2]), c3 = B(p[3]), c4 = B(p[4]), y, z, x, x0, x1, R1 = d + w < 0, fc = R1 ? c2 : c1, e0, i, X = sxOf(b[0]); if (cv > 0.4) c0 = B('#f6faff'); if (RIA > 0.1 && !R1) c0 = mix(c0, RIM, 0.5 * RIA); if (!USZ) soffit();
  S.b0 = 64 + d * 2; S.b1 = 64 + (d + w) * 2;
  /* far abutment: a solid block on the bank, its foot in the water */
  rect(X, HV - 11, w, 26, c2); vl(X, HV - 11, 26, c1); vl(X + 1, HV - 11, 26, c1); for (y = HV - 2; y < 42; y += 4) hl(X + 2, y, w - 2, c3); rect(X - 2, 41, w + 4, 2, c3); hl(X - 2, 40, w + 4, c1);
  /* the vault from below: dark, with ribs that run away from us */
  for (e0 = 55; e0 >= 0; e0--) { y = e0 % 28; if (!(z = USZ[e0])) continue; x0 = 64 + d / z; x1 = 64 + (d + w) / z; rect(Math.round(x0), e0 > 27 ? y - 1 : y, Math.round(x1) - Math.round(x0), e0 > 27 ? 3 : 1, c3); if (z < 0.6) for (i = 1; i < 4; i++) { x = Math.round(lerp(x0, x1, i / 4)); hl(x - Math.round(0.4 / z), y, Math.max(1, Math.round(0.8 / z)), c4); } }
  if (d >= 0 || R1) side(R1 ? d + w : d, R1, fc, c0, R1 ? c1 : c0, c3);
}
/* the side turned to us: wall, arch ring, string course and parapet with a lit coping */
function side(xf, R1, fc, top, ring, line) { var s, z, i, T, Bt, h; for (s = R1 ? 0 : 64; s < (R1 ? 64 : W); s++) { z = xf / (s + 0.5 - 64); if (!(z > 0.12 && z <= 1)) continue; i = 1 / z; T = Math.round(HV - 11.5 * i); Bt = Math.round(HV - hu(z) * i); if (Bt < 1) continue; vl(s, Math.max(0, T), Bt - Math.max(0, T), fc); if (xf > -7 && xf < 7) continue; h = Math.max(1, Math.round(1.1 * i)); vl(s, Bt - h, h, ring); if (HV - 9 * i > 0) vl(s, Math.round(HV - 9.2 * i), Math.max(1, Math.round(0.6 * i)), line); if (T > -2) vl(s, T, Math.max(1, Math.round(0.8 * i)), top); } }
/* the near pier, in front of the barge */
function pier(b) {
  var d = bridgeAt(b), w = b[1], p, x, x0, x1, y, k, c1, c2, c3, c0; if (d > 30 || d < -50) return; p = STONE[b[2]]; c0 = B(cv > 0.4 ? '#f6faff' : p[0]); c1 = B(p[1]); c2 = B(p[2]); c3 = B(p[3]); x = 64 + (d + w / 2) / ZP; x0 = Math.round(x - 6); x1 = x0 + 12; if (x1 < -8 || x0 > W + 8) return;
  /* corbels spread to the width of the deck, then a plain shaft, then the pointed foot with foam */
  for (y = 10; y < 17; y++) { k = Math.round((w / ZP / 2 - 6) * Math.pow((16 - y) / 6, 1.6)); hl(x0 - k, y, 12 + k * 2, c3); hl(x0 - k, y, 3, c1); }
  rect(x0, 16, 12, 48, c2); rect(x0, 16, 3, 48, c1); rect(x0 + 9, 16, 3, 48, c3); if (RIA > 0.1) vl(x0, 16, 40, RIM, 0.6 * RIA); for (y = 21; y < 57; y += 6) { hl(x0 + 3, y, 6, mix(c2, c3, 0.45)); }
  for (y = 56; y < H; y++) { k = Math.min(3, y - 55); hl(x0 - k, y, 12 + k * 2, y === 56 ? c0 : c2); hl(x0 - k, y, 3, y === 56 ? c0 : c1); } hl(x0 - 6, 63, 24, mix(SK[2], '#ffffff', 0.6), 0.8); hl(x0 - 8, 62, 5, mix(SK[2], '#ffffff', 0.6), 0.6); hl(x0 + 15, 62, 6, mix(SK[2], '#ffffff', 0.6), 0.6);
}
/* its shadow: over the water in perspective; over the barge one step darker, bent at every form it falls on */
function shadeWater(b) { var d = bridgeAt(b), w = b[1], y, z; if (d > 60 || d < -90) return; for (y = 43; y < H; y++) { z = (y - HV) / WH; hl(Math.round(64 + d * z), y, Math.round(w * z), mix(WQ, '#1c2850', 0.6), 0.1 + 0.14 * shy()); } }
function shy() { return clamp(D * (1 - w1.rain - w1.downpour - w1.sleet - w1.fog - w1.storm * 0.8 - w1.cloudy * 0.5) + (U * SUN + N * MOON) * 0.4, 0, 1); }
function shadeBoat() {
  var x, y, p, k, o, a = 0.91 - 0.11 * shy(), x0, x1; if (S.b1 < 16 || S.b0 > 140) return;
  for (y = 14; y < 57; y++) { o = y > 46 ? 5 - (y - 46) * 0.5 : y > 37 ? (46 - y) * 0.5 : y > 34 ? 4 + (37 - y) * 3 : 9 + (34 - y) * 0.45; x0 = Math.max(18, Math.round(S.b0 + o)); x1 = Math.min(127, Math.round(S.b1 + o)); for (x = x0, p = (y * W + x0) * 3; x < x1; x++, p += 3) { if (fb[p] === SNAP[p] && fb[p + 1] === SNAP[p + 1] && fb[p + 2] === SNAP[p + 2]) continue; k = fb[p] + fb[p + 1] > 420 && LMP > 0.3 ? 1 : a; fb[p] *= k; fb[p + 1] *= k; fb[p + 2] *= k > 0.99 ? 1 : k + 0.04; } }
}
function dry(x, y) { return x > S.b0 && x < S.b1 && y > 12; }

/* ---------- wake and mirror ---------- */
function wake() { /* bow wave, foam along the side, a long wave running out behind, churned water at the stern; ahead of the bow two faint ribs */
  var a = clamp(S.v / 7, 0, 1.5), x, y, q, i, c = mix(SK[2], '#ffffff', 0.6), d = mix(WQ, '#1c2c5c', 0.25), ph = S.d * 2; if (a < 0.05) return;
  q = Math.round(1.6 * Math.min(1.4, a)); hl(27 - q, 55, 6 + q, c, Math.min(1, a)); hl(25 - q, 56, 12 + q * 2, c, Math.min(1, a * 0.9)); hl(27, 57, 8 + q, c, 0.5 * Math.min(1, a)); if (a > 0.9) hl(26, 54, 4, c);
  for (i = 0; i < 3; i++) { q = (S.d * 0.12 + i / 3) % 1; x = 24 - q * 17; y = 57 + q * 1.5; hl(Math.round(x), Math.round(y), 5, c, 0.5 * Math.min(1, a) * (1 - q)); hl(Math.round(x + 3), Math.round(54 - q * 7), 4, c, 0.45 * Math.min(1, a) * (1 - q)); }
  for (x = 32; x < W + 4; x++) { y = 57.4 + (x - 32) * 0.055 + 0.6 * Math.sin((x - ph) * 0.24); q = 0.5 + 0.5 * Math.sin((x - ph) * 0.31); i = Math.min(1, a) * (1 - (x - 32) / 140); vl(x, Math.round(y), 1, c, i * (0.35 + 0.5 * q)); vl(x, Math.round(y) + 1, 1, d, i * 0.5); if (x > 36 && x < 120 && Math.sin((x - ph) * 0.5) + Math.sin((x - ph) * 0.23) > 0.7) px(x, 56, c, 0.75 * Math.min(1, a)); }
  for (i = 0; i < 9; i++) { q = (t * 1.1 + i / 9) % 1; rect(120 + q * 10, 53 + (i * 5) % 5, 2 + (i & 1), 1, c, Math.min(1, a) * (1 - q * 0.6)); }
}
var SNAP = new Uint8Array(W * H * 3);
function mirrorBoat() { var y, so, r = clamp(chop + pr.downpour * 0.4 + pr.rain * 0.2, 0, 1); for (y = 56; y < H; y++) { so = Math.round(Math.sin(y * 1.3 + t * 1.7) * (0.45 + r * 1.6)); mirRow(y, 111 - y + BY, so, (0.74 - (y - 56) * 0.045) * (1 - 0.4 * r) * (1 - 0.35 * fld - 0.3 * slu)); } }
function mirRow(y, sy, so, a) { var x, p, q; for (x = 23; x < 126; x++) { q = (sy * W + clamp(x + so, 0, 127)) * 3; if (fb[q] === SNAP[q] && fb[q + 1] === SNAP[q + 1] && fb[q + 2] === SNAP[q + 2]) continue; p = (y * W + x) * 3; fb[p] += (fb[q] * 0.92 - fb[p]) * a; fb[p + 1] += (fb[q + 1] * 0.94 - fb[p + 1]) * a; fb[p + 2] += (fb[q + 2] - fb[p + 2]) * a; } }
/* lamplight drawn long in the water */
function gleam(x, w, col, a) { var y, k; if (a < 0.04) return; for (y = 57; y < H; y++) { k = Math.sin(t * 1.4 + y * 2.5 + x); hl(Math.round(x - w / 2 + k * (0.6 + chop)), y, w + (k > 0.3 ? 1 : 0), col, a * (1 - (y - 57) * 0.1)); } }

/* ---------- the barge ---------- */
var X0 = [24, 23, 22, 22, 22, 23, 23, 24, 25, 26, 27, 28, 30, 32, 34, 36], X1 = [126, 126, 126, 126, 126, 125, 125, 125, 124, 124, 123, 123, 122, 121, 119, 117];
function sheer(x) { return x < 42 ? 46 - Math.round(Math.pow((42 - x) / 20, 1.8) * 5) : x > 106 ? 46 - Math.round(Math.pow((x - 106) / 20, 2) * 3) : 46; }
function hull(yb) {
  var x, y, s, L, i, q, w, B = 56, cr = '#fff0cc', gd = '#ffd060', cols;
  for (x = 22; x < 126; x++) { s = sheer(x); L = Lx(x) * 0.75; for (y = 0; y < 16 && (x < X0[y] || x >= X1[y] || y + 41 < s); y++); if (y >= 16) continue; w = y + 41; for (i = 15; i > 0 && (x < X0[i] || x >= X1[i]); i--); q = i + 42;
    cols = L; vl(x, w + yb, Math.min(q, 56 - yb) - w, R('#2f9c76', cols)); vl(x, w + yb, 1, R(cr, cols)); if (w + 1 < q) px(x, w + 1 + yb, R('#48b88c', cols)); y = s + 5; if (y < q) { vl(x, y + yb, Math.max(0, Math.min(q, 56 - yb) - y), R('#237c64', cols)); px(x, y - 1 + yb, R(gd, cols)); } if (53 < q) vl(x, 53 + yb, Math.min(q, 56 - yb) - 53, R('#d44c50', cols)); }
  if (yb < 0) for (y = 56 + yb; y < 56; y++) hl(36, y, 81, R('#a83c50', 0.3));
  /* brass rings hang along the strake, an anchor is stowed at the bow */
  for (i = 0; i < 5; i++) { x = [45, 60, 75, 90, 105][i]; L = Lx(x) * 0.6 + 0.2; rect(x, 48 + yb, 3, 3, R(gd, L)); px(x + 1, 49 + yb, R('#2f9c76', L)); }
  L = 0.8; vl(29, 44 + yb, 6, R(cr, L)); hl(28, 45 + yb, 3, R(cr, L)); hl(27, 49 + yb, 5, R(cr, L)); px(26, 48 + yb, R(cr, L)); px(32, 48 + yb, R(cr, L));
  if (RIA > 0.1) { for (x = 22; x < 40; x++) px(x, sheer(x) + yb, RIM, 0.75 * RIA); for (y = 42; y < 52; y++) px(X0[y - 41], y + yb, RIM, 0.6 * RIA); }
}
function cabin(yb, lit) {
  var x, L, i, X, q, c, n = lit; for (x = 41; x < 102; x += 3) { L = Lx(x) * 0.8; rect(x, 38 + yb, 3, 8, R('#d8504c', L)); hl(x, 45 + yb, 3, R('#a83c50', L)); hl(x, 38 + yb, 3, R('#b4404c', L)); }
  for (i = 0; i < 5; i++) { X = [45, 56, 67, 78, 89][i]; q = 40 + yb; c = mix(R('#a4dcec', 0.2), i & 1 ? '#ffc858' : '#ffdc80', n); hl(X, q - 1, 4, R('#ffd060', 0.7)); hl(X, q + 4, 4, R('#ffd060', 0.7)); vl(X - 1, q, 4, R('#ffd060', 0.7)); vl(X + 4, q, 4, R('#ffd060', 0.7)); rect(X, q, 4, 4, c); if (n < 0.4) { px(X, q, R('#ffffff', 0)); px(X + 1, q, R('#ffffff', 0)); px(X, q + 1, R('#ffffff', 0)); } else hl(X, q, 4, '#fff4d0', 0.5); if (n > 0.2) glow(X + 2, q + 2, 7, '#ff9c40', 0.3 * n); }
  /* two painted panels between the lights, then the roof with its cream edge */
  for (x = 40; x < 103; x += 3) { L = Lx(x); hl(x, 36 + yb, 3, R('#fff0cc', L)); hl(x, 37 + yb, 3, R('#58b8a8', L)); }
  if (RIA > 0.1) hl(40, 36 + yb, 40, RIM, 0.5 * RIA);
  /* coamings and a coil of rope on the fore deck */
  rect(38, 43 + yb, 3, 3, R('#fff0cc', 0.8)); hl(38, 43 + yb, 3, R('#58b8a8', 0.8));
}
function wheelhouse(yb, lit) {
  var i, x, c, w = R('#e8a860', 0.8), w2 = R('#c88050', 0.8), cr = R('#fff0cc', 0.8), y = 25 + yb, g1 = R('#b8e4f0', 0.2), g2 = R('#8cc4dc', 0.2), l1 = C('#ffe49c'), l2 = C('#ffc868'); g1 = mix(g1, l1, lit); g2 = mix(g2, l2, lit);
  rect(101, y, 19, 21, w); for (x = 104; x < 119; x += 4) vl(x, y + 11, 10, w2); hl(101, y + 10, 19, cr); hl(101, y + 20, 19, w2); vl(119, y, 20, w2);
  rect(103, y + 2, 15, 7, g1); rect(103, y + 6, 15, 3, g2); if (lit < 0.5) for (i = 0; i < 4; i++) { px(105 + i, y + 5 - i, '#ffffff', 0.7 * (1 - lit)); px(113 + i, y + 6 - i, '#ffffff', 0.7 * (1 - lit)); }
  if (lit > 0.2) { rect(110, y + 2, 2, 2, '#ffffff', lit); glow(111, y + 5, 16, '#ff9c40', 0.26 * lit); }
  if (S.ct.m === 'in') cat(yb);
  vl(106, y + 2, 7, w); vl(102, y + 1, 9, cr); vl(118, y + 1, 9, cr); hl(102, y + 1, 17, cr);
  /* roof, and a lifebuoy on the wall */ hl(99, y - 1, 23, R('#d8504c', 0.7)); hl(99, y - 2, 23, cr); hl(101, y - 3, 19, cr); buoy(110, y + 15);
  if (RIA > 0.1) { vl(101, y, 20, RIM, 0.6 * RIA); hl(99, y - 2, 10, RIM, 0.6 * RIA); }
  /* stern rail and lamp */ hl(120, 39 + yb, 5, cr); vl(124, 39 + yb, 5, cr); vl(121, 36 + yb, 7, w2);
}
function buoy(x, y) { var a = R('#f8704c', 0.8), b = R('#fffaf0', 0.8); hl(x - 1, y - 3, 3, a); hl(x - 1, y + 3, 3, a); vl(x - 3, y - 1, 3, a); vl(x + 3, y - 1, 3, a); px(x - 2, y - 2, b); px(x + 2, y - 2, b); px(x - 2, y + 2, b); px(x + 2, y + 2, b); hl(x - 1, y - 2, 3, a); hl(x - 1, y + 2, 3, a); vl(x - 2, y - 1, 3, a); vl(x + 2, y - 1, 3, a); }
function lantern(x, y, on, r) { rect(x - 1, y, 3, 4, mix(R('#d8ecec', 0), '#ffe890', on)); hl(x - 1, y - 1, 3, R('#d89840', 0.6)); hl(x - 1, y + 4, 3, R('#d89840', 0.6)); if (on > 0.05) { glow(x, y + 1, r, '#ff9c3c', 0.62 * on * (1 - 0.55 * D * w1.fog) * (1 - 0.3 * U * w1.fog)); px(x, y + 1, '#ffffff', on); } }
/* the roof garden, from the bow: tomatoes in a box, the cat's place, stove pipe, lemon tree, bicycle; tub of flowers on the fore deck */
function snowy(o, i, j) { var n = 0; while (j >= 0 && o.m[j * o.w + i]) { j--; n++; } return n; }
function garden(yb) {
  var y = 35 + yb, i, x, h, le, b = 1.4 * WD * gust(60), c, gn = R('#58b468', 0.35), g2 = R('#3c9468', 0.35), g3 = R('#8cd46c', 0.35), st = R('#f0d0a0', 0.4), o, m, j, wt = R('#fffaf0', 0.4);
  /* tomatoes tied to three stakes */
  for (i = 0; i < 4; i++) { x = 44 + i * 3; h = [8, 10, 9, 7][i]; vl(x, y - 2 - h, h, st); for (j = 1; j < h; j++) { le = Math.round(-b * j / h + 0.4 * Math.sin(t * 1.3 + i + j)); o = hsh(i * 7 + j * 3); hl(x + le - (o > 0.35 ? 1 : 0), y - 2 - j, o > 0.7 ? 3 : 2, o > 0.66 ? g3 : o > 0.3 ? gn : g2); } }
  for (i = 0; i < 6; i++) { x = [43, 46, 49, 52, 45, 51][i]; j = [30, 28, 31, 30, 32, 27][i]; if (cv < 0.5 || (i & 1)) rect(x - Math.round(b * 0.5), j + yb, 2, 2, R(i === 3 ? '#ffc040' : '#f44c40', 0.4)); }
  rect(42, y - 2, 13, 3, R('#c87850', 0.4)); hl(42, y - 2, 13, R('#f0a870', 0.4)); vl(46, y - 1, 2, R('#a05c50', 0.4)); vl(50, y - 1, 2, R('#a05c50', 0.4)); for (i = 0; i < 4; i++) { h = [8, 10, 9, 7][i]; x = 43 + i * 3; if (cv > 0.25) { hl(x, y - 2 - h, 3, wt); if (cv > 0.6) { hl(x - 1, y - 1 - h, 4, wt); hl(x + (i & 1), y + 2 - h, 2, wt); } } else if (slu > 0.4) hl(x, y - 2 - h, 2, R('#d8e4ec', 0.3)); } if (cv > 0.3) hl(42, y - 3, 13, wt);
  /* stove pipe */ rect(70, y - 8, 3, 9, R('#64709c', 0.5)); vl(70, y - 8, 9, R('#8c9cc4', 0.5)); hl(69, y - 9, 5, R('#8c9cc4', 0.5)); hl(70, y - 3, 3, R('#ffd060', 0.5));
  /* lemon tree in a blue and white pot */
  o = LEM; m = o.m; for (j = 0; j < o.h; j++) { le = Math.round(-b * (1 - j / o.h) + 0.35 * Math.sin(t * 1.1 + j * 0.3)); for (i = 0; i < o.w; i++) if ((c = m[j * o.w + i])) px(74 + i + (c === 4 ? 0 : le), y - 17 + j, cv > 0.15 && snowy(o, i, j) < 1 + cv * 2.4 ? wt : c === 1 ? g3 : c === 2 ? gn : c === 3 ? g2 : R('#a07c74', 0.3)); }
  for (i = 0; i < 6; i++) { x = [76, 81, 78, 84, 74, 82][i]; j = [21, 20, 25, 24, 26, 27][i]; if (cv < 0.5 || i > 2) rect(x - Math.round(b * 0.7), j + yb, 2, 2, R('#ffe040', 0.4)); }
  rect(77, y - 4, 7, 5, R('#5090d0', 0.4)); hl(76, y - 4, 9, wt); hl(77, y - 2, 7, wt);
  if (cv > 0.3) hl(76, y - 5, 9, wt); else if (slu > 0.4) { for (i = 0; i < 5; i++) px(76 + i * 2, y - 16 + (i === 0 || i === 4 ? 2 : 0), R('#e4eef4', 0.3)); hl(77, y - 5, 6, R('#d8e4ec', 0.3)); }
  /* fore deck tub */
  x = 35; h = sheer(35) + yb; for (i = 0; i < 6; i++) { j = 2 + Math.round(hsh(i * 3.3) * 2); le = Math.round(-b * 0.7); vl(x - 1 + i, h - 3 - j, j, i & 1 ? gn : g3); if (i !== 2) rect(x - 1 + i + le, h - 4 - j, 1 + (i & 1), 1 + (i & 1), cv > 0.5 ? wt : R(['#ff70a4', '#ffd850', '#ffffff', '#ff8858', '#d094f8', '#ff70a4'][i], 0.6)); } rect(x - 1, h - 3, 6, 4, R('#c87850', 0.7)); hl(x - 1, h - 3, 6, R('#f0a870', 0.7));
  bike(90, y, yb);
}
var LEM = null, RIMW = null;
/* the bicycle on its stand: two round wheels, frame, saddle, handlebar and basket */
function bike(x, y, yb) {
  var f = R('#f0486c', 0.6), k = R('#546088', 0.6), s = R('#c8d4e4', 0.6), i, a, w = [x, x + 9];
  for (i = 0; i < 2; i++) { hl(w[i] - 1, y - 6, 3, k); hl(w[i] - 1, y, 3, k); vl(w[i] - 3, y - 4, 3, k); vl(w[i] + 3, y - 4, 3, k); px(w[i] - 2, y - 5, k); px(w[i] + 2, y - 5, k); px(w[i] - 2, y - 1, k); px(w[i] + 2, y - 1, k); px(w[i], y - 3, s); a = S.bk + i; px(w[i] + Math.round(Math.cos(a) * 1.5), y - 3 + Math.round(Math.sin(a) * 1.5), s); }
  line(x, y - 3, x + 2, y - 8, f); line(x + 2, y - 7, x + 5, y - 3, f); hl(x + 2, y - 7, 5, f); line(x + 5, y - 3, x + 7, y - 8, f); hl(x + 5, y - 3, 4, f); hl(x + 6, y - 9, 3, R('#6c4c5c', 0.6)); px(x + 2, y - 9, s); hl(x + 1, y - 10, 2, s); rect(x - 4, y - 9, 4, 3, R('#e8b878', 0.6)); hl(x - 4, y - 9, 4, R('#fff0cc', 0.6)); if (cv > 0.4) { hl(x - 4, y - 10, 4, '#fbfdff'); hl(x + 6, y - 10, 3, '#fbfdff'); hl(x + 8, y - 7, 3, '#fbfdff'); }
}
/* bulbs on a line from the bow mast to a post among the pots; they come on one after another */
function bulbs(yb) {
  var i, x, y, a = clamp((U + N) * (1 - w1.lightning * 0.2) * 1.3 - 0.15, 0, 1), sw = Math.sin(t * (0.8 + WD)) * (0.4 + WD * 1.2), pc = R('#fff0cc', 0.5), c, on; vl(31, 21 + yb, 22, pc); rect(31, 36 + yb, 2, 7, pc); vl(57, 23 + yb, 13, pc); px(31, 20 + yb, R('#ffd060', 0.5));
  for (i = 0; i <= 26; i++) { x = 31 + i; y = 22 + yb + Math.round(3.4 * Math.sin(i / 26 * PI) + i * 0.05); if (i % 5 !== 3) px(x - Math.round(sw * Math.sin(i / 26 * PI) * 0.5), y, R('#8c8498', 0.3), 0.8); else { on = clamp(a * 5 - (i - 3) / 5 * 0.8, 0, 1); c = ['#ff9068', '#ffe070', '#88e0a8', '#ffb0d0', '#80c8ff'][(i / 5) | 0]; x -= Math.round(sw * Math.sin(i / 26 * PI) * 0.5); rect(x, y, 2, 2, mix(R(c, 0), c, on)); if (on > 0.1) glow(x, y + 1, 5, c, 0.32 * on); } }
}
/* snow, slush, stones and wet shine on what lies open to the sky */
function cover(yb) {
  var x, q, w = R('#fbfdff', 0.5), y = 36 + yb, a, i; if (cv > 0.05) { for (x = 40; x < 103; x++) { if (S.ct.m !== 'in' && Math.abs(x - S.ct.x) < 6) continue; q = Math.round(cv * (0.9 + 1.4 * n1(x / 7, 12))); if (q > 0) vl(x, y - q + 1, q, w); } if (cv > 0.4) { hl(99, 21 + yb, 23, w); hl(101, 20 + yb, 18, w); hl(69, 25 + yb, 5, w); hl(120, 38 + yb, 5, w); } for (x = 24; x < 40; x++) if (n1(x / 5, 15) < cv) px(x, sheer(x) + yb, w); }
  if (slu > 0.05) { for (x = 41; x < 102; x++) { if (slu > n1(x / 4, 23)) px(x, y, R('#dce8f0', 0.4)); if (x % 3 === 0) { q = Math.round(slu * (1 + 3.2 * hsh(x * 1.7))); if (q > 0) vl(x, y + 2, q, R('#ecf8ff', 0.3)); } } for (x = 100; x < 121; x += 3) vl(x, 25 + yb, Math.round(slu * (1 + 3 * hsh(x))), R('#ecf8ff', 0.3)); }
  if (S.ha > 0.02) for (i = 0; i < 46; i++) if (hsh(i * 2.7) < S.ha) { x = 41 + Math.floor(hsh(i * 4.9) * 60); if (i > 34) px(99 + Math.floor(hsh(i) * 22), 22 + yb, '#ffffff'); else rect(x, y - (hsh(i) > 0.6 ? 1 : 0), 1 + (i & 1), 1, '#ffffff'); }
  a = S.wet; if (a > 0.05) { for (x = 41; x < 102; x++) if (n1((x + 3) / 6, 33) > 0.45) px(x, y, mix(SK[2], '#ffffff', 0.5), 0.75 * a); for (x = 44; x < 120; x++) if (n1(x / 8, 37) > 0.55) px(x, sheer(x) + 2 + yb, mix(SK[2], '#ffffff', 0.4), 0.55 * a); }
}

/* ---------- the ginger cat: sleeps between the tomatoes and the warm pipe; in the wet it lies on the wheelhouse sill ---------- */
var CATP = { curl: ['....aaaaa..', '..aabaabaa.', 'a.aabaabaaa', 'aaaaaabaaaa', 'aeaawaaaabb', '.wwaaabbbb.'], up: ['...........', 'a.a......b.', 'aaaaabaabb.', 'eaaaaaabaa.', 'waa.aaabaa.', '.aa..a..aa.'], w0: ['..........b', 'a.a......b.', 'aaaaabaaba.', 'eaaaaabaaa.', 'waawaaaaaa.', '..a.a..a.a.', '..a..a.a.a.'], w1: ['.........b.', 'a.a......b.', 'aaaaabaaba.', 'eaaaaabaaa.', 'waawaaaaaa.', '...aa...aa.', '...aa...aa.'], sit: ['.a.a.....', '.aaaa....', '.eaae....', '.awwa....', '..waab...', '..waaba..', '..waaaa..', '..waaab.b', '..aa.aabb'] };
function cat(yb) {
  var k = S.ct, L = 0.5, p = { a: R('#f89840', L), b: R('#d06830', L), w: R('#fff0dc', L), e: R(k.m === 'sleep' ? '#a85028' : '#405838', L) }, y = 35 + yb, r;
  if (k.m === 'in') { clip.x0 = 107; clip.x1 = 118; if (k.t > 1.2) { r = CATP.curl; spr(r, p, 107, 28 + yb + Math.round((1 - sm((k.t - 1.2) / 1.5)) * 7), false); } clip.x0 = 0; clip.x1 = W; return; }
  if (k.m === 'sleep') { r = CATP.curl; spr(r, p, 58, y - 5, false); if (Math.sin(t * 1.4) > 0.1) hl(63, y - 6, 3, p.a); if (Math.sin(t * 0.7) > 0.86) px(59, y - 4, p.a); return; }
  if (k.m === 'sit') { r = CATP.sit; spr(r, p, 59, y - 8, false); if (Math.sin(t * 0.9) > 0.5) px(68, y - 2, p.b); return; }
  if (k.m === 'up') { spr(CATP.up, p, Math.round(k.x) - 5, y - 5, k.d > 0); return; }
  clip.x1 = 102; spr((k.x * 0.45 | 0) & 1 ? CATP.w0 : CATP.w1, p, Math.round(k.x) - 5, y - 6, k.d > 0); clip.x1 = W;
}
function catStep(want) {
  var k = S.ct; k.t += dt; switch (k.m) {
    case 'sleep': if (want !== 'sleep' && k.t > 0.6) { k.m = 'up'; k.t = 0; k.n = want === 'in' ? 'walk' : 'sit'; k.d = -1; } break;
    case 'sit': if (want !== 'sit' && k.t > 0.6) { k.m = 'up'; k.t = 0; k.n = want === 'in' ? 'walk' : 'sleep'; k.d = -1; } break;
    case 'up': if (k.t > 0.5) { if (k.n === 'walk' && k.d < 0) { k.d = 1; k.t = 0.1; } else { k.m = k.n; k.t = 0; } } break;
    case 'walk': k.d = want === 'in' ? 1 : -1; k.x += k.d * 15 * dt; if (k.d > 0 && k.x > 110) { k.m = 'in'; k.t = 0; } else if (k.d < 0 && k.x <= 63) { k.x = 63; k.m = 'up'; k.t = 0; k.n = want; } break;
    case 'in': if (want !== 'in' && k.t > 3) { k.m = 'walk'; k.t = 0; k.x = 109; k.d = -1; } break; }
}

/* ---------- air ---------- */
function smoke() { /* bends the way the wind goes; the barge leaves it behind in still air */
  var i, q, x, y, r, y0 = 25 + BY, n = 14, dr = S.sk, c = mix(mix(SK[1], '#ffffff', 0.62), SK[0], 0.35 * (1 - N) * (w1.fog + w1.snow)), a = 0.7 * (1 - 0.5 * pr.downpour) * (1 - 0.75 * w1.lightning); for (i = 0; i < n; i++) { q = (t * 0.15 + i / n) % 1; x = 71 + dr * Math.pow(q, 1.25) + Math.sin(q * 7 + t * 0.6) * 1.6 * q; y = y0 - q * lerp(18, 6, clamp(Math.abs(dr) / 60, 0, 1)); r = 1 + Math.round(q * 2.6); hl(x - r, y, r * 2, c, a * (1 - q) * Math.min(1, q * 8)); hl(x - r + 1 + (i & 1), y - 1, r + 1, c, a * (1 - q) * Math.min(1, q * 8)); if (r > 2) hl(x - r + 2 - (i & 1) * 2, y + 1, r, c, a * (1 - q)); }
}
/* two storks, one smaller and behind: long neck, white body, black flight feathers; slow full wing strokes, then a glide */
var STK = [[['.......kk..kk....', '.......wkk.wkk...', '.......wwk..wwk..', '........www.wwk..', '.........wwwww...', '...ww.wwwwwwww...', 'rrwwwwwwwwwwwwwrr', '..w....wwwww.....'],
  ['', '', '.............kkk.', '.........wwwwkkk.', '........wwwwwk...', '...ww.wwwwwwww...', 'rrwwwwwwwwwwwwwrr', '..w....swwwsk....', '........sssskk...'],
  ['', '', '', '', '', '...ww.wwwwwwww...', 'rrwwwwwwwwwwwwwrr', '..w....wwwwww....', '........www.sss..', '.........wwk.ssk.', '..........kk..kk.']],
  [['.....kk.kk...', '.....wk..wk..', '.....wwk.wk..', '......wwwww..', '..ww.wwwwww..', 'rwwwwwwwwwwrr', '.....www.....'],
  ['', '', '.........kkk.', '......wwwkk..', '..ww.wwwwww..', 'rwwwwwwwwwwrr', '.....swwsk...', '......sskk...'],
  ['', '', '', '', '..ww.wwwwww..', 'rwwwwwwwwwwrr', '.....wwwww...', '......ww.ss..', '.......kk.sk.']]];
function storks() { var g = S.sto, i, q, f, p; if (g.x < -30 || g.x > W + 40) return; p = { w: mix(A('#ffffff'), mix(SK[2], '#ffffff', 0.7), 0.55), s: mix(A('#ccd8ec'), SK[1], 0.2), k: A('#3c4468'), r: A('#f87850') }; for (i = 0; i < 2; i++) { q = (t * 0.21 + i * 0.37) % 1; f = q > 0.72 ? 1 : [0, 1, 2, 1][Math.floor(t * 5.2 + i * 1.7) % 4]; spr(STK[i][f], p, Math.round(g.x + i * 24), Math.round((i ? 2 : 6) + Math.sin(t * 0.5 + i) * 1.4), false); } }
/* swans of the willow reach */
function swans() { var i, x, y, w = A('#ffffff'), w2 = A('#d8e0f0'), r = [0, 15, 27, 33, 39], gx = sxOf(690) + Math.sin(t * 0.13) * 5; if (gx < -50 || gx > W + 10 || !S.swo) return; for (i = 4; i >= 0; i--) { x = Math.round(gx + r[i] + Math.sin(t * 0.4 + i * 1.7) * 1.4); y = 48 + (i === 1 ? -2 : i > 1 ? (i & 1) : 0); if (i > 1) { rect(x, y - 1, 3, 2, A('#d4ccd8')); rect(x - 1, y - 2, 2, 2, A('#c4bccc')); px(x - 2, y - 1, A('#706080')); hl(x - 1, y + 1, 5, '#ffffff', 0.35); continue; } hl(x - 3, y - 1, 9, w); hl(x - 2, y - 2, 9, w); hl(x, y - 3, i ? 6 : 8, w); hl(x - 2, y, 7, w2); px(x + 6, y - 3, w); vl(x - 3, y - 6 + i, 5 - i, w); vl(x - 2, y - 3, 2, w); rect(x - 5, y - 7 + i, 3, 2, w); px(x - 6, y - 6 + i, A('#ff9040')); px(x - 5, y - 6 + i, A('#50406c')); hl(x - 4, y + 1, 11, '#ffffff', 0.4); vl(x - 3, y + 2, 3, w, 0.35); } }
function heron() { [[1748, 1], [842, 0], [3262, 1]].forEach(function (h) { var x = sxOf(h[0]), y = 42, c = A(h[1] ? '#a4b0c8' : '#b4bcd0'), d = A('#5c6484'), w = A('#f0f0f4'), q; if (x < -8 || x > W + 8) return; q = Math.sin(t * 0.3 + h[1]) > 0.4 ? 1 : 0; vl(x, y - 3, 4, A('#d8a880')); vl(x + 2, y - 3, 4, A('#d8a880')); rect(x - 1, y - 7, 5, 4, c); hl(x + 1, y - 4, 4, d); vl(x - 2, y - 11 + q, 5 - q, w); hl(x - 3, y - 12 + q, 2, w); px(x - 1, y - 12 + q, d); hl(x - 6, y - 12 + q, 3, A('#ffb850')); }); }
/* in the fog another barge goes by along the far side: only a shape and its lamp */
function stranger() { var x = Math.round(S.gh), y = 46, c, z = 0.3 + 0.2 * sm(1 - Math.abs(x - 40) / 70); if (x < -34 || x > W + 34) return; c = mix(HZC, mix(SK[0], '#304060', 0.7), z); hl(x - 20, y - 3, 41, c); hl(x - 19, y - 2, 39, c); hl(x - 18, y - 1, 36, c); rect(x - 14, y - 7, 22, 4, c); rect(x + 9, y - 13, 8, 10, c); hl(x + 8, y - 14, 10, c); vl(x - 18, y - 11, 8, c); rect(x - 19, y - 12, 3, 3, '#ffe8a8'); glow(x - 18, y - 11, 10, '#ffa848', 0.5); rect(x + 11, y - 11, 4, 3, '#ffd890', 0.7); for (c = 0; c < 6; c++) hl(x - 19 + Math.round(Math.sin(c * 2 + t * 2)), y + 1 + c, 3, '#ffd890', 0.4 - c * 0.05); }
/* what the flood carries: a barrel, a branch, planks */
function flotsam() { var i, f, x, y = 60, c, c2, u; for (i = 0; i < 3; i++) { f = S.fo[i]; if (f < -24 || f > W + 20) continue; x = Math.round(f); u = y + Math.round(Math.sin(t * 1.4 + i * 2) * 0.8) - (i & 1); if (i === 0) { c = R('#f0a868', 0.4); c2 = R('#c87c60', 0.4); rect(x - 5, u - 3, 11, 4, c); vl(x - 3, u - 3, 4, c2); vl(x + 3, u - 3, 4, c2); hl(x - 4, u - 4, 9, c); } else if (i === 1) { c = R('#a87c84', 0.4); hl(x - 9, u, 19, c); hl(x - 7, u - 1, 14, R('#c89890', 0.4)); line(x - 3, u - 1, x - 7, u - 5, c); line(x + 3, u - 1, x + 6, u - 4, c); rect(x - 9, u - 6, 4, 2, R('#7cc478', 0.4)); rect(x + 5, u - 5, 3, 2, R('#7cc478', 0.4)); } else { c = R('#e4d0c8', 0.4); hl(x - 8, u - 1, 17, c); hl(x - 6, u, 17, R('#c0a4a4', 0.4)); } hl(x - 8, u + 1, 17, mix(SK[2], '#ffffff', 0.5), 0.5); } }
/* petals and leaves torn off the banks, running with the gusts */
function leaves() { var a = w1.windy + w1.storm * 0.6, i, q, n, x, y, c; if (a < 0.1) return; for (i = 0; i < 12 * a; i++) { q = t * (0.24 + 0.08 * hsh(i)) + hsh(i * 3.7); n = Math.floor(q); q -= n; x = 134 - q * 150; y = 12 + hsh(i * 5.1 + n) * 30 + Math.sin(q * 9 + i) * 4; c = A(['#ffb8d0', '#a8dc78', '#ffe08c'][i % 3]); px(x, y, c); px(x + 1, y + ((q * 14 | 0) & 1), c); } }
/* storm: every few seconds the bow goes into a sea, which bursts up in torn plumes and runs off over the fore deck */
function burst() {
  var a = Math.max(w1.storm, w1.windy * 0.42), p, q, i, j, h, x, w, n, c = mix(SK[2], '#ffffff', 0.72), c2 = mix(c, WQ, 0.4); if (a < 0.2 || chop < 0.2) return; p = t / 3.3; n = Math.floor(p); p -= n; q = p / 0.5;
  if (q < 1) for (i = 0; i < 9; i++) { /* each plume leans its own way, thick at the foot, torn at the tip */
    h = a * [7, 13, 18, 24, 20, 25, 17, 12, 7][i] * (0.8 + 0.3 * hsh(i * 3 + n)) * Math.pow(Math.sin(q * PI), 0.8); w = (i - 3.6) * (0.2 + 0.42 * q); for (j = 0; j < h; j++) { x = 25 + i * 1.6 + w * j / 5 + (q > 0.5 ? (q - 0.5) * j * 0.3 : 0); if (j > h * 0.4 && hsh(i * 7 + j + n) < 0.4) continue; rect(x, 56 - j + (q > 0.5 ? (q - 0.5) * j * 0.5 : 0), j < h * 0.3 ? 3 : j < h * 0.65 ? 2 : 1, 1, j > h * 0.4 || i < 4 ? c : c2); } }
  if (p > 0.2 && p < 0.75 && w1.storm > 0.4) { q = (p - 0.2) / 0.55; for (x = 26; x < 41; x++) if (n1(x / 2.4 - q * 6, 5) > 0.35 + q * 0.4) px(x, sheer(x) + BY, c); for (i = 0; i < 4; i++) { x = [27, 33, 39, 44][i]; h = Math.round(6 * Math.sin(q * PI) * (0.6 + 0.4 * hsh(i))); vl(x, sheer(x) + BY + 1, h, c, 0.8); } }
}

/* ---------- what falls ---------- */
function falling() {
  var i, q, n, x, y, a, c = mix(SK[2], '#ffffff', 0.72), c2 = mix(SK[1], '#ffffff', 0.4), j, sf, v;
  a = pr.rain; for (i = 0; i < 44 * a; i++) { q = t * 1.05 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * 142 - q * 14; if (dry(x, q * 66)) continue; for (j = 0; j < 5; j++) px(x + j * 0.25, q * 66 - j, i & 1 ? c : c2, 0.6 - j * 0.08); }
  a = pr.storm; for (i = 0; i < 52 * a; i++) { q = t * 1.6 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * 200 - q * 66; for (j = 0; j < 6; j++) px(x + j * 1.05, q * 66 - j, i & 1 ? c : c2, 0.62 - j * 0.08); }
  a = pr.downpour; for (i = 0; i < 64 * a; i++) { q = t * 1.55 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * W; if (!dry(x, q * 74)) vl(x, q * 74 - 10, 9, i & 1 ? c : c2, 0.5); }
  if (a > 0.05) spouts(a, c);
  a = pr.sleet; for (i = 0; i < 44 * a; i++) { q = t * (i & 1 ? 0.85 : 0.5) + hsh(i * 3.7); n = Math.floor(q); q -= n; x = hsh(i * 5.9 + n * 1.3) * 148 - q * 22; y = q * 62; if (dry(x, y)) continue; if (i & 1) { px(x, y, c, 0.7); px(x, y - 1, c, 0.6); px(x + 1, y - 2, c, 0.5); } else rect(x, y, 2, 2, '#f4f8ff', 0.9); }
  a = Math.max(slu * 0.8, pr.rain * 0.7) * (1 - pr.downpour); if (a > 0.05) for (i = 0; i < 8; i++) { q = (t * (0.7 + 0.3 * hsh(i)) + i * 0.29) % 1; if (hsh(i * 2.2) < a) rect(42 + i * 8, 38 + BY + q * q * 17, 1, 2, '#eef8ff', 0.85); }
  a = pr.snow; for (i = 0; i < 58 * a; i++) { q = hsh(i * 3.9) + t * (0.1 + 0.07 * hsh(i * 2)); n = Math.floor(q); q -= n; x = ((hsh(i * 9.7 + n) * W + Math.sin(t * 0.7 + i) * 3 + q * 14) % W + W) % W; if (!dry(x, q * 63)) rect(Math.round(x), Math.round(q * 63), i % 3 ? 1 : 2, i % 3 ? 1 : 2, '#ffffff'); }
  a = pr.hail; for (i = 0; i < 40 * a; i++) { q = t * 0.72 + hsh(i * 4.7); n = Math.floor(q); q = (q - n) / 0.72; x = hsh(i * 7.3 + n * 2.1) * W; sf = x > 98 && x < 122 ? 21 : x > 40 && x < 99 ? 35 : x > 23 && x < 41 ? 43 : 0; v = hsh(i + n * 5) - 0.5; if (!sf) { y = q * 78 - 4; if (y > 44 + hsh(i + n) * 16) continue; } else { sf += BY; if (q < 0.4) y = sf - (0.4 - q) * 120; else if (q < 0.8) { j = (q - 0.4) / 0.4; y = sf - Math.sin(j * PI) * 8; x += v * 14 * j; } else if (q < 1.05) { j = (q - 0.8) / 0.25; y = sf - Math.sin(j * PI) * 3; x += v * (14 + 6 * j); } else { y = sf + (q - 1.05) * 70; x += v * 22; if (y > 56) continue; } } rect(Math.round(x), Math.round(y), 2, 2, '#ffffff'); }
}
/* roof water leaves through short spouts and breaks up as it drops */
function spouts(a, c) { var i, j, q, x; for (i = 0; i < 6; i++) { x = [43, 53, 64, 75, 86, 97][i]; hl(x - 1, 38 + BY, 3, R('#ffd060', 0.5)); for (j = 0; j < 5; j++) { q = (t * 1.5 + i * 0.37 + j / 5) % 1; if (hsh(i * 1.3) < a + 0.2) rect(x + q * 2, 39 + BY + q * q * 17, q > 0.6 ? 1 : 2, 2 + (j & 1), c, 0.85); } if (a > 0.5) { q = (t * 2 + i * 0.3) % 1; hl(x + 1 - q * 3, 56, 2 + q * 5, c, 0.8 * (1 - q)); } } for (i = 0; i < 3; i++) { x = [100, 109, 120][i]; for (j = 0; j < 3; j++) { q = (t * 1.6 + i * 0.3 + j / 3) % 1; rect(x, 25 + BY + q * q * 19, 1, 2, c, 0.7 * a); } } }

var WET = { clear: 'sleep', partly: 'sleep', cloudy: 'sleep', fog: 'sit', lightning: 'sit' };

function setup(c, pg, hr) {
  var i, n, s = c.st.jrb3 = { w: {}, pr: {}, h: [0, 0, 0], pg: pg, tw: 99, V0: OPEN[pg][hr] + 1e-9, V: OPEN[pg][hr], md: 0, d: 1e-9, v: SC[pg].v + 1e-9, cl: 1e-9, m: {}, cv: 0, wet: 0, slu: 0, fld: 0, ha: 0, sk: 0, rb: 0, rw: 0, rt: 0, fq: 2.2, fa: 0, fn: 0, wh: 0.2, bk: 0.1, tr: -60.01, tq: 6, sto: { x: 200.01 }, sq: 9, gh: -60.01, gq: 1, swo: 1, fo: pg === 'downpour' ? [96.1, 10.1, 150.1] : [-60, -60, -60], lev: 0, op: 0, ls: 0, lt: 0, gx: 0, lkv: false, b0: -999, b1: -999, ct: { m: WET[pg] || 'in', x: 63.01, d: -1, t: 9.01, n: '' } };
  for (i = 0; i < 12; i++) s.w[PN[i]] = s.pr[PN[i]] = PN[i] === pg ? 1 : 0; s.h[hr] = 1; for (i = 0; i < CN.length; i++) { n = CN[i]; s.m[n] = n.replace('2', '') === pg ? CLOUD[n].x : 132; }
  if (!LEM) LEM = growTree(13, 17, 31, 4);
  return s;
}
function go(k, to, up, dn, dly, first) { if (first) S[k] = to; else if (S[k] < to) { if (S.tw > (dly || 0)) S[k] = Math.min(to, S[k] + dt / up); } else S[k] = Math.max(to, S[k] - dt / dn); return S[k]; }
/* weights of weather and hour, palettes, lights */
function mood(pg, hr, first) {
  var q, i, n, sum = 0, hw; w1 = S.w; pr = S.pr; q = dt / 10; for (i = 0; i < 12; i++) { n = PN[i]; w1[n] = n === pg ? Math.min(1, w1[n] + q) : Math.max(0, w1[n] - q); sum += w1[n]; } for (i = 0; i < 12; i++) w1[PN[i]] /= sum;
  for (i = 0; i < 12; i++) { n = PN[i]; pr[n] = n === pg ? (S.tw > 3.2 ? Math.min(1, pr[n] + dt / 8) : pr[n]) : Math.max(0, pr[n] - dt / 6); }
  for (i = 0; i < 3; i++) S.h[i] = clamp(S.h[i] + (i === hr ? dt : -dt) / 9, 0, 1); q = S.h[0] + S.h[1] + S.h[2]; hw = [S.h[0] / q, S.h[1] / q, S.h[2] / q]; D = sm(hw[0]); U = sm(hw[1]); N = sm(hw[2]); q = D + U + N; D /= q; U /= q; N /= q;
  cv = go('cv', pg === 'snow' ? 1 : 0, 14, 13, 5, first); slu = go('slu', pg === 'sleet' ? 1 : 0, 12, 12, 5, first); fld = go('fld', pg === 'downpour' ? 1 : pg === 'storm' ? 0.2 : 0, 15, 14, 4, first); go('ha', pg === 'hail' ? 1 : 0, 10, 12, 5, first); go('wet', pg === 'rain' || pg === 'downpour' || pg === 'storm' ? 1 : pg === 'sleet' ? 0.5 : 0, 8, 16, 4, first);
  WD = mixw(function (e) { return e.w; }); chop = clamp((WD - 0.38) * 1.45, 0, 1); HZ = mixw(function (e) { return e.z; }); SUN = mixw(function (e) { return e.u; }); MOON = mixw(function (e) { return e.m; });
  SK = [0, 1, 2].map(function (m) { return mixc(function (e) { return [e.s[0][m], e.s[1][m], e.s[2][m]]; }); }); WQ = mixc(function (e) { return e.q; }); AMB = mixc(function (e) { return e.a; }); DAMB = mixc(function (e) { return e.r; }); LMP = 0; for (i = 0; i < 12; i++) { q = SC[PN[i]].l; LMP += w1[PN[i]] * (q[0] * D + q[1] * U + q[2] * N); } NLIT = clamp(U + N * 0.85 + D * (w1.storm + w1.rain + w1.downpour + w1.fog + w1.sleet) * 0.75, 0, 1);
  HZC = mix(SK[1], SK[2], 0.55); LC = {}; RC = {}; RIM = N > 0.5 ? C('#d0e0ff') : mix(SK[2], '#fff0b8', 0.4); RIA = Math.max(U * SUN * 0.9, N * MOON * 0.6);
  if (pg === 'storm' || pg === 'lightning') { S.fq -= dt; if (S.fq <= 0) { S.fn++; S.fq = 5.6 + hsh(S.fn * 3.7) * 3; S.fa = 0.95; } } S.fa = Math.max(0, S.fa - dt); q = S.fa > 0.6 ? (0.95 - S.fa) / 0.35 : S.fa / 0.6; fl = sm(q) * (w1.storm * 0.4); var sf = S.sfr || (S.sfr = STORMF.make({ id: 'riverbarge', x0: 0, x1: 128, y1: 34, top: 2, base: 20, ground: 32, free: [50, 100], light: -1, from: -1, size: 'small', designs: 'AB', haze: 0.35, tint: 0.4 })); STORMF.step(sf, w1.lightning, t); fl = Math.max(fl, sf.flash); if (fl > 0.02) { SK[2] = mix(SK[2], '#f8f4ff', fl * 0.4); SK[1] = mix(SK[1], '#e8e0ff', fl * 0.12); }
  if (w1.lightning > 0.2) { RIA = Math.max(RIA, w1.lightning * (0.3 + 0.7 * fl)); RIM = mix(RIM, '#fff4d8', w1.lightning * 0.7); }
}
/* the river road: the barge slows for the closed gate, sinks with the chamber, waits for the leaves and goes on */
function voyage(pg, first) {
  var g = ((S.V0 + 64 - GATE + PER / 2) % PER + PER) % PER - PER / 2, left = g - 27, v = SC[pg].v, q; /* g: how far the gate still lies ahead */
  S.lt += dt; if (S.ls === 0 && left > -1 && left < 34) { v = clamp(left * 0.35, 0.5, v); if (left <= 0.15) { S.ls = 1; S.lt = 0; v = 0; } }
  if (S.ls === 1) { v = 0; if (S.lt > 1.6) { S.lev = Math.min(STEP, S.lev + dt * 0.95); if (S.lev >= STEP) { S.ls = 2; S.lt = 0; } } }
  if (S.ls === 2) { v = 0; if (S.lt > 1) { S.op = Math.min(1, S.op + dt / 4.5); if (S.op >= 0.92) { S.ls = 3; } } }
  if (S.ls === 3) { S.op = Math.min(1, S.op + dt / 4.5); if (g < -66) { S.ls = 0; S.lev = 0; S.op = 0; } }
  S.v += clamp(v - S.v, -5 * dt, 1.6 * dt); if (S.ls === 1 || S.ls === 2) S.v = 0; S.V0 -= S.v * dt; S.d += S.v * dt; if (S.V0 < 0) S.V0 += PER; S.V = Math.floor(S.V0); S.cl += dt * (0.5 + WD * 3); S.wh -= dt * (0.35 + WD * 0.9 + fld * 0.3); S.bk += dt * WD * WD * 3;
  q = S.v * 1.7 - WD * 62; if (first) S.sk = q; S.sk += (q - S.sk) * Math.min(1, dt * 0.8);
}
function others(pg, hr, first) {
  var i, n, q; for (i = 0; i < CN.length; i++) { n = CN[i]; q = S.m[n]; if (n.replace('2', '') === pg) { if (q < -70) q = 132; S.m[n] = q + clamp(CLOUD[n].x - q, -13 * dt, 13 * dt); } else if (q < 131) S.m[n] = q < -72 ? 132 : q - 13 * dt; }
  S.tq -= dt; if (S.tr > W + 80) { if (S.tq < 0) S.tr = -8; } else if (S.tr > -50 || S.tq < 0) { if (S.tr < -20) S.tr = -8; S.tr += (15 + S.v * 0.3) * dt; if (S.tr > W + 80) S.tq = 17; }
  S.sq -= dt; q = pg === 'clear' && hr < 2; /* white birds need a plain sky behind them */ if (S.sto.x < -30) { S.sto.x = 200; S.sq = 24; } if (S.sto.x < 190 || (q && S.sq < 0)) { if (S.sto.x >= 190) S.sto.x = 136; S.sto.x -= (q ? 9 : 17) * dt; }
  S.gq -= dt; if (S.gh > -40 || (pg === 'fog' && S.tw > 6 && S.gq < 0)) { if (S.gh < -40) S.gh = -36; S.gh += (pg === 'fog' ? 8 : 16) * dt; if (S.gh > W + 34) { S.gh = -60; S.gq = 9; } } if (first && pg === 'fog') S.gh = -30;
  for (i = 0; i < 3; i++) { q = S.fo[i]; if (q > W + 22) q = -60; if (q < -40 && pg === 'downpour' && S.tw > 7) q = -26 - i * 34 * hsh(i + S.fn + 1); if (q > -40 || pg === 'downpour') q += 17 * dt; if (q < -26 && pg !== 'downpour') q = -60; S.fo[i] = q; }
  q = sxOf(690); if (first || q < -52 || q > W + 12) S.swo = pg === 'clear' || pg === 'partly' || pg === 'cloudy' || pg === 'fog' ? 1 : 0;
  S.rt += dt; q = S.rw && S.rt > 8 && S.rt < 85 && hr === 0; S.rb = clamp(S.rb + (q ? dt / 7 : -dt / 10), 0, 1);
}
function shadowBand() { var q = 156 - ((t * 11) % 260), i, a = w1.partly * D; for (i = 0; i < 74; i++) vl(q - 90 + i, 33, H - 33, '#284c8c', 0.26 * a * sm(Math.min(i, 73 - i) / 14)); }
function paint() {
  var i, b, lit = clamp(LMP * 1.25, 0, 1), sw;
  sky(); rainbow(); far(); S.b0 = S.b1 = -999; bank(); if (S.sto.x < 170) storks(); heron(); water(); onWater(false); swans(); skiff(sxOf(610), 47, '#e86c5c', '#b84c5c', 1); skiff(sxOf(214), 47, '#58a8d0', '#3c7ca8', 2.6); skiff(sxOf(3330), 47, '#f0c050', '#c08848', 4); if (S.gh > -40) stranger(); gate();
  for (i = 0; i < 2; i++) { shadeWater(BRG[i]); } sw = -999; for (i = 0; i < 2; i++) { b = sxOf(BRG[i][0]) - 64; if (b < 66 && b > -80) { bridge(BRG[i]); sw = 1; } } if (sw < 0) S.b0 = S.b1 = -999;
  smoke(); SNAP.set(fb); GQ = []; hull(BY); cabin(BY, lit); bulbs(BY); garden(BY); wheelhouse(BY, lit); cover(BY); if (S.ct.m !== 'in') cat(BY);
  lantern(31, 28 + BY, clamp(LMP * 1.2, 0, 1), Math.round(13 + 7 * w1.fog)); lantern(121, 33 + BY, clamp(LMP * 1.2, 0, 1), 8); shadeBoat(); b = GQ; GQ = null; for (i = 0; i < b.length; i++) glow(b[i][0], b[i][1], b[i][2], b[i][3], b[i][4]);
  mirrorBoat(); wake(); pads(); onWater(true); for (i = 0; i < 5; i++) gleam([47, 58, 69, 80, 91][i], 3, '#ffc060', 0.5 * lit * (0.35 + 0.65 * (U + N))); gleam(111, 9, '#ffb850', 0.55 * lit * (0.35 + 0.65 * (U + N))); gleam(30, 3, '#ffc868', 0.5 * lit * (0.35 + 0.65 * (U + N))); flotsam();
  leaves(); burst(); for (i = 0; i < 2; i++) pier(BRG[i]); falling(); if (w1.partly * D > 0.05) shadowBand();
}

W3.add({ id: 'riverbarge', name: 'River Barge', how: 'A long green and red houseboat with a garden on its roof glides down one wide river, past poplars, willows, a windmill, a village, a castle on its vineyard hill and through a lock, under stone bridges that slide over the deck, in still mirrors, brown flood, fog with one lantern, and ice',
  ev: [{ id: 'kingfisher', mean: 800, dur: 5, ok: function (q) { return q.day && !q.storm; }, draw: function (e, q, c) { var x = Math.round(26 - e.p * 34), y = Math.round(48 - 5 * Math.sin(e.p * PI)), a = env(e.p, 0.1, 0.9), u = Math.floor(c.t * 5) & 1; er(x, y, 4, 2, '#1c98d8', a); er(x, y + 1, 2, 1, '#ff9040', a); ep(x - 1, y, '#30506a', a); er(x + 1, u ? y - 2 : y + 2, 2, 2, '#50d0f0', a); } },
    { id: 'meteor', mean: 900, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var a = env(e.p, 0.15, 0.6), i; for (i = 0; i < 12; i++) ep(20 + e.p * 46 - i, 5 + e.p * 10 - i * 0.24, i < 2 ? '#ffffff' : '#b8c8ff', a * (1 - i / 12)); } }],
  draw: function (c, o) {
    var pg = o.page || (o.wx === 'clear' ? (o.wind > 20 ? 'windy' : 'clear') : o.wx), q, hr = HOUR[o.tod] || 0, first = !c.st.jrb3; if (!SC[pg]) pg = 'clear'; t = c.t; dt = Math.min(0.1, c.dt || 0); OY = 0; GQ = null;
    S = c.st.jrb3 || setup(c, pg, hr);
    if (S.pg !== pg) { q = { rain: 1, downpour: 1, hail: 1, sleet: 1 }; if (q[S.pg] && S.tw > 6 && (pg === 'clear' || pg === 'partly')) { S.rw = 1; S.rt = 0; } else if (pg !== 'clear' && pg !== 'partly') S.rw = 0; S.pg = pg; S.tw = 0; } S.tw += dt;
    mood(pg, hr, first); voyage(pg, first); others(pg, hr, first); if (!first) catStep(S.tw > 1.5 ? WET[pg] || 'in' : S.ct.m === 'in' ? 'in' : S.ct.m === 'sit' ? 'sit' : S.ct.m === 'sleep' ? 'sleep' : WET[pg] || 'in');
    BY = Math.min(1, Math.round(-2 * fld + Math.sin(t * (0.9 + chop * 0.9)) * (0.42 + chop * 1.1) - (chop > 0.4 ? 0.5 : 0)));
    paint();
  }
});
})(Math);
