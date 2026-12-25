/* Coast Road: a small coral and cream car of the fifties drives left along a cliff road above the sea. No people anywhere: its windows only give back sky, horizon and water sliding by.
   The coast is the hero. Six strips move at their own speeds: far capes with a small train (0.1), lighthouse cape, needles, white town, rock gate and chapel islet out in the water (0.3), terraces, cove, fishing village and red cliff below the road (0.6), road with wall, pines, stone arches, bow bridge and a rock tunnel (1), grass and shrubs nearest (1.6). All strips meet again after 6000 px, over six minutes.
   clear     glitter, sails | sun behind the capes, its path on the water | moon, lit town, lamplit fishing boat
   partly    cloud shadows cross sea, cliffs and car | copper clouds | moonlit clouds
   windy     whitecaps, surf on the rocks, bent pines, petals racing over the road
   cloudy    low water, sand round the rocks | lamps come on | chimney smoke, lit village
   fog       banks lie between the rocks, a ship passes, the lighthouse sweeps
   rain      the road mirrors the car, wiper, thin falls   downpour  road a brook, falls off every cliff, bow wave
   hail      the car draws in and waits, grains heap up on roof, cases and road   sleet  slush and ruts   snow  white coast, tracks behind the car
   the car   polished gleam when clear | strap flutters, body leans in gusts | side lights when cloudy | yellow fog lamps | canvas unrolled over the cases, wiper and spray in rain, downpour, sleet and storm, slush rim in sleet, loose corner and rocking in storm | thick white cap in snow
   lightning the car draws in at a viewpoint with open sky, dry and still; a thundercloud glows far out, sails run home
   storm     surf climbs the rocks and bursts over the wall, or behind the houses where the village lies between */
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

var HZN = 26, SXU = 44, SYU = 23, MX = 119, MY = 15, HOUR = { day: 0, dusk: 1, night: 2 };
/* s sky top, middle, horizon by day, dusk, night; q sea; a light on the land; r light on the van; l lamps; v speed; z haze; u sun; m moon; w wind */
var SC = {
  clear: { s: [['#3ca4ec', '#88d4f4', '#e4f8f0'], ['#1c6c84', '#7cbca4', '#ffb070'], ['#14205c', '#2c4c98', '#7898d4']], q: ['#1c94cc', '#2c7c90', '#20448c'], a: ['#ffffff', '#a48c94', '#5c78b8'], r: ['#ffffff', '#e0b0a0', '#7484c0'], l: [0, 0.4, 0.8], v: 16, z: 0.05, u: 1, m: 1, w: 0.12 },
  partly: { s: [['#2c94e0', '#74c4f0', '#d4f0f8'], ['#2c4c94', '#8c90b8', '#ffc484'], ['#10345c', '#285c88', '#6cacc4']], q: ['#2488c4', '#3c5c94', '#1c4c74'], a: ['#ffffff', '#9c8ca0', '#5484a4'], r: ['#fffcf4', '#d8ac9c', '#6c8cb0'], l: [0, 0.7, 0.55], v: 14, z: 0.04, u: 0.95, m: 0.9, w: 0.25 },
  windy: { s: [['#1c80e0', '#4cb0f0', '#c4ecfc'], ['#44547c', '#c89c5c', '#ffe05c'], ['#101c58', '#24489c', '#5c94d4']], q: ['#1470b8', '#54648c', '#183c84'], a: ['#ffffff', '#94889c', '#5c84c0'], r: ['#fcffff', '#dcb488', '#6c8cc4'], l: [0, 0.6, 0.65], v: 20, z: 0, u: 1, m: 1, w: 1 },
  cloudy: { s: [['#a8b8c4', '#c8d4d8', '#e8ece4'], ['#5c6c80', '#949ca4', '#f4b8a0'], ['#28344c', '#50646c', '#94a8a4']], q: ['#6ca0ac', '#5c7080', '#3c5460'], a: ['#dce4e8', '#949098', '#647c8c'], r: ['#e4e4e2', '#b4a4a4', '#808890'], l: [0, 0.8, 1], v: 7, z: 0.06, u: 0.2, m: 0, w: 0.12 },
  fog: { s: [['#c4d0d8', '#d4dee2', '#e8eeec'], ['#c09c84', '#dcb890', '#f4d8a4'], ['#40586c', '#5c7c8c', '#88a8ac']], q: ['#c0d0d4', '#c8a88c', '#587c88'], a: ['#dce4e6', '#b09884', '#607c88'], r: ['#e4e8e8', '#cca488', '#748c98'], l: [0.75, 0.9, 1], v: 4, z: 0.86, u: 0.4, m: 0.2, w: 0.03 },
  rain: { s: [['#6888ac', '#8ca8c0', '#bcd0d8'], ['#28486c', '#54789c', '#a4a4b8'], ['#182c5c', '#304c80', '#6080b0']], q: ['#4c80a0', '#34587c', '#24406c'], a: ['#b0c4d0', '#7080a0', '#5470a0'], r: ['#c8d0d8', '#98a0b4', '#6c80a8'], l: [0.75, 1, 1], v: 12, z: 0.22, u: 0, m: 0, w: 0.25 },
  downpour: { s: [['#80a09c', '#a0b8b0', '#ccdccc'], ['#2c5854', '#588878', '#b4bc90'], ['#183c3c', '#346460', '#70a094']], q: ['#6c9c98', '#4c7470', '#305c5c'], a: ['#b4c8c0', '#6c9088', '#547c78'], r: ['#c4d0c8', '#94a898', '#70948c'], l: [0.7, 1, 1], v: 9, z: 0.24, u: 0, m: 0, w: 0.1 },
  hail: { s: [['#4c88c0', '#a0d8f0', '#f8fcec'], ['#28406c', '#7894a4', '#ffdc80'], ['#14345c', '#3c78a4', '#94ccdc']], q: ['#3494bc', '#446c8c', '#245880'], a: ['#ecf8fc', '#8c94ac', '#689cb8'], r: ['#ecf6fc', '#c0ac98', '#78a0bc'], l: [0, 0.75, 0.75], v: 8, z: 0, u: 0.8, m: 0.7, w: 0.3 },
  sleet: { s: [['#889098', '#a8b0b4', '#d8d4cc'], ['#5c5864', '#8c8488', '#ccb09c'], ['#2c3440', '#505c64', '#889498']], q: ['#7c949c', '#64707c', '#44565f'], a: ['#c4ccd4', '#8c88a0', '#647c94'], r: ['#ccd0d4', '#ac9c9c', '#808890'], l: [0.6, 1, 1], v: 3, z: 0.2, u: 0, m: 0, w: 0.35 },
  snow: { s: [['#b4c8e8', '#d4e0f4', '#fcf4e8'], ['#3c70b4', '#84acd8', '#fcd8b4'], ['#20387c', '#4868b0', '#98b4e0']], q: ['#6ca4c8', '#4478b0', '#2c5090'], a: ['#ecf2fc', '#90a4d4', '#6c88cc'], r: ['#e8eef6', '#b0b0c8', '#8090bc'], l: [0.3, 1, 0.9], v: 8, z: 0.12, u: 0.25, m: 0, w: 0.08 },
  lightning: { s: [['#4878e4', '#94c8fc', '#f4fffc'], ['#5c2438', '#c86050', '#ffc478'], ['#201c54', '#6c58a8', '#e8c8e4']], q: ['#5c9ce4', '#94505c', '#403c84'], a: ['#b8c8f0', '#ac7c88', '#6c70b4'], r: ['#f0f4fc', '#dcaca4', '#a49cd4'], l: [0, 0.45, 0.5], v: 16, z: 0, u: 0.2, m: 0, w: 0 },
  storm: { s: [['#485c70', '#8ca49c', '#f4f0b0'], ['#28304c', '#5c5c64', '#f4a848'], ['#102840', '#2c5868', '#78b8b0']], q: ['#40707c', '#445064', '#24505c'], a: ['#90a8a8', '#70748c', '#507c84'], r: ['#b0b8b8', '#948880', '#708c90'], l: [0.8, 1, 1], v: 10, z: 0.06, u: 0.15, m: 0, w: 1.2 }
};
var PN = Object.keys(SC);
/* where each picture opens on the coast, one round is 6000 */
var OPEN = { clear: [2450, 3450, 4850], partly: [40, 4860, 1830], windy: [3420, 2450, 5850], cloudy: [1900, 1230, 3640], fog: [2050, 3250, 60], rain: [1020, 3650, 2250], downpour: [3010, 1060, 4450], hail: [2400, 5400, 3600], sleet: [640, 4700, 1240], snow: [4830, 3020, 2040], lightning: [1800, 1800, 1800], storm: [4485, 2050, 20] };

var D, U, N, S, t, dt, w1, pr, SK, AMB, DAMB, WQ, LMP, HZ, HZC, SUN, MOON, WD, LC, RC, RIM, RIA, NLIT, BY, cv, slu, fld, wet, chop, fl, V, VS, BEAM, TOPL, LN = 0;

function mixw(f) { var r = 0, i, v; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) r += f(SC[PN[i]]) * v; return r; }
function mixc(f) { var r = 0, g = 0, b = 0, i, j, v, e, q, hw = [D, U, N]; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) { e = f(SC[PN[i]]); for (j = 0; j < 3; j++) if ((q = hw[j] * v)) { var c = C(e[j]); r += c[0] * q; g += c[1] * q; b += c[2] * q; } } return [r, g, b]; }
/* the land: light of the hour, then haze by distance (z 0 near, 1 far) */
function A(col, z) { var k = z || 0, m = LC[k] || (LC[k] = {}), e = m[col]; if (e) return e; e = C(col); return (m[col] = mix([e[0] * AMB[0] / 255, e[1] * AMB[1] / 255, e[2] * AMB[2] / 255], HZC, clamp(HZ * (0.36 + 0.64 * k) + k * 0.36, 0, 0.94))); }
/* van and people: light of the hour plus lamplight L */
function R(col, L) { var k = L ? Math.round(L * 8) : 0, m = RC[k] || (RC[k] = {}), e = m[col]; if (e) return e; e = C(col); var l = k / 8 * LMP; return (m[col] = [Math.min(255, e[0] * (DAMB[0] / 255 + 0.5 * l)), Math.min(255, e[1] * (DAMB[1] / 255 + 0.36 * l)), Math.min(255, e[2] * (DAMB[2] / 255 + 0.14 * l))]); }
function gust(x) { var u = (t * 34 - x) / 170, n = Math.floor(u); u -= n; return clamp(0.2 + (0.6 + 0.35 * hsh(n * 3.1)) * (u < 0.22 ? sm(u / 0.22) : sm((1 - u) / 0.6)), 0, 1); }
function poly(p, x) { for (var i = 1; i < p.length; i++) if (x <= p[i][0]) return lerp(p[i - 1][1], p[i][1], (x - p[i - 1][0]) / (p[i][0] - p[i - 1][0])); return p[p.length - 1][1]; }
function wrap(v, n) { return ((v % n) + n) % n; }

/* ---------- sky ---------- */
/* one cloud mass: drawn outline above, nearly flat base; x stays whole so its edge never crawls */
function mass(x0, m, hi, md, lo, n) { var x, a, b, w = m.t[m.t.length - 1][0], h; for (x = 0; x <= w; x++) { if (x0 + x < 0 || x0 + x >= W) continue; a = Math.round(poly(m.t, x) + 3.4 * (n1(x / 2.7, n + 2) - 0.5) + 2 * (n1(x / 7, n + 4) - 0.5)); b = Math.round(poly(m.b, x) + 1.5 * n1(x / 9, n) + 2.4 * (n1(x / 3.3, n + 6) - 0.5)); if (x < 7 || x > w - 7) { if (n1(x / 1.6, n + 8) < 0.36) continue; } h = b - a; if (h < 1) continue; vl(x0 + x, a, h, md); vl(x0 + x, a, Math.min(h, h > 7 ? 3 : h > 3 ? 2 : 1), hi); if (h > 3) { a = Math.max(1, Math.round(h * 0.3)); vl(x0 + x, b - a, a, lo); } } }
var CLOUD = {
  partly: { x: 62, t: [[0, 15], [3, 13], [12, 12], [15, 8], [22, 7], [26, 3], [37, 2], [41, 5], [47, 6], [50, 10], [60, 11], [65, 14]], b: [[0, 16], [22, 17], [48, 16], [65, 15]] },
  partly2: { x: -8, t: [[0, 22], [9, 20], [15, 18], [26, 19], [30, 21], [40, 23]], b: [[0, 24], [18, 25], [40, 24]] },
  windy: { x: 2, t: [[0, 25], [10, 23], [22, 20], [34, 19], [42, 20], [54, 24]], b: [[0, 26], [24, 25], [40, 24], [54, 25]] },
  windy2: { x: 84, t: [[0, 13], [14, 11], [26, 8], [38, 8], [48, 11]], b: [[0, 14], [20, 14], [36, 12], [48, 12]] }
};
var EDGEP = { /* overcast sheets: lower edge */
  cloudy: [[0, 15], [30, 13], [58, 17], [84, 14], [110, 9], [128, 7]], rain: [[0, 18], [34, 22], [60, 20], [88, 22], [128, 18]], downpour: [[0, 25], [50, 24], [90, 26], [128, 24]], hail: [[0, 18], [24, 14], [52, 13], [70, 8], [100, 6], [128, 2]], sleet: [[0, 20], [26, 18], [50, 21], [90, 17], [128, 19]], snow: [[0, 14], [40, 17], [80, 15], [128, 19]], storm: [[0, 6], [14, 11], [30, 14], [46, 20], [66, 23], [90, 22], [110, 25], [128, 24]]
};
function sheet(n, a, c, c2, amp) { var p = EDGEP[n], x, y, u; if (a < 0.02) return; for (x = 0; x < W; x++) { y = Math.round(poly(p, x) + amp * (n1((x + S.cl * 1.6) / 17, 31) - 0.5) - (1 - sm(a)) * 30); if (y < 1) continue; vl(x, 0, y, c); u = Math.round(2 + 2 * n1((x + S.cl) / 23, 9)); vl(x, y - u, u, c2); } }
function streaks(n, a, col, y0, y1, th, sd) { for (var i = 0; i < n; i++) { var L = 44 + hsh(i * 3 + sd) * 46, x = wrap(i * 57 + hsh(i + sd) * 40 + S.cl * (1.2 + hsh(i * 7) * 1.1), 214) - 84, y = y0 + (y1 - y0) * hsh(i * 5.3 + sd), b, c; for (b = 0; b < L; b++) { c = th * Math.pow(Math.sin(b / L * PI), 0.8) * (0.5 + n1(b / 9, i + sd)); if (c > 0.4) vl(Math.round(x + b), Math.round(y), Math.round(c), col, a); } } }
function sky() {
  var y, x, q, c, i, a, hi, md, lo, m, n;
  for (y = 0; y < HZN + 1; y++) { q = y / HZN * 2; c = q < 1 ? mix(SK[0], SK[1], q) : mix(SK[1], SK[2], Math.min(1, q - 1)); hl(0, y, W, c); }
  a = N * clamp(w1.clear + w1.partly * 0.7 + w1.windy * 0.8 + w1.hail * 0.3, 0, 1); if (a > 0.05) for (i = 0; i < 38; i++) px(Math.floor(hsh(i * 17.3 + 4) * W), Math.floor(hsh(i * 29.7 + 8) * 22), i % 6 ? '#c0ccff' : '#ffffff', a * (0.3 + 0.4 * hsh(i) + 0.15 * Math.sin(t * 0.8 + i)));
  /* the sun: high over the van by day, on the water ahead at dusk */
  a = SUN * (1 - N) * (1 - sm(w1.lightning * 2)); x = Math.round(lerp(82, SXU, sm(U + N))); y = Math.round(lerp(8, SYU, sm(U + N)) + N * 16 + (1 - clamp((SUN - 0.3) * 2.5, 0, 1)) * (U > 0.5 ? 14 : -60) - 60 * sm(S.sh) * D);
  if (a > 0.02) { glow(x, y, U > 0.3 ? 32 : 13, mix('#fff0b0', mix(SK[2], '#ff9840', 0.5), U), (0.26 + 0.16 * U) * a); disc(x, y, 5 + Math.round(U), mix(SK[2], mix('#fff4a8', '#fffad8', U), clamp(a * 1.3, 0, 1))); }
  if (N * MOON > 0.03) { y = MY + Math.round((1 - N) * 22); glow(MX, y, 15, '#90b0f0', 0.36 * N * MOON * (1 - sm(w1.lightning * 2))); disc(MX, y, 4, mix(SK[1], '#fffae0', clamp(MOON * 1.2, 0, 1)), (1 - sm(w1.lightning * 2))); if (MOON > 0.6 && w1.lightning < 0.2) { rect(MX - 1, y - 2, 2, 2, '#e0d8c8'); px(MX - 2, y + 1, '#e0d8c8'); px(MX + 2, y + 1, '#ece4cc'); } }
  hi = mix(mix(C('#ffffff'), mix(SK[0], SK[1], 0.6), U), mix(SK[2], '#ffffff', 0.35), N); md = mix(mix(C('#ecf6fa'), mix(SK[1], '#b87478', 0.55), U), mix(SK[1], SK[2], 0.5), N); lo = mix(mix(C('#bcd8ec'), mix(SK[2], '#ff9068', 0.45), U), mix(SK[0], SK[1], 0.8), N);
  for (n in CLOUD) { m = CLOUD[n]; i = S.m[n]; if (i > 129 || i < -75) continue; mass(Math.round(i + Math.sin(t * 0.05 + m.x) * 3), m, hi, md, lo, m.x + 9); }
  a = w1.clear; if (a > 0.03) streaks(2, a * 0.55, mix(SK[1], '#ffffff', 0.5), 21, 25, 1.4, 3);
  sheet('cloudy', w1.cloudy, mix(SK[0], SK[1], 0.25), mix(SK[0], SK[2], 0.4), 3); a = w1.cloudy; if (a > 0.03) streaks(4, 0.5 * a, mix(SK[1], SK[2], 0.3), 3, 11, 2, 5);
  sheet('sleet', w1.sleet, mix(SK[0], SK[1], 0.2), mix(SK[0], SK[2], 0.25), 4);
  sheet('rain', w1.rain, mix(SK[0], SK[1], 0.25), mix(SK[0], SK[2], 0.22), 3); a = w1.rain; if (a > 0.03) streaks(5, 0.5 * a, mix(SK[0], '#142040', 0.16), 1, 13, 3.4, 7);
  sheet('downpour', w1.downpour, mix(SK[0], SK[1], 0.3), mix(SK[0], SK[2], 0.2), 2);
  sheet('hail', w1.hail, mix(SK[0], '#3c5888', 0.4), mix(SK[0], mix(SK[2], '#ffffff', 0.3), 0.55), 4);
  sheet('snow', w1.snow, mix(SK[0], SK[1], 0.4), mix(SK[1], SK[2], 0.35), 2);
  sheet('storm', w1.storm, mix(SK[0], '#182438', 0.16), mix(SK[0], SK[2], 0.24), 6); a = w1.storm; if (a > 0.3) for (x = 0; x < W; x++) { y = Math.round(poly(EDGEP.storm, x) * 0.5 + 4 * n1((x - S.cl) / 19, 8)); vl(x, y, 3, mix(SK[0], SK[1], 0.32), a); }
  if (S.sfr.on) STORMF.draw(S.sfr, fb, 128, 64, [D, U, N], SK, null, null);
}
function rainbow() { /* only while the sun stands behind the viewer: both feet in the sea, its centre below the horizon */
  var a = S.rb * D, cols, x, i, r, d, y; if (a < 0.02) return; cols = ['#ff6c6c', '#ffb850', '#fff080', '#70d890', '#68b0ff', '#b088f4']; for (x = 0; x < 92; x++) for (i = 0; i < 6; i++) { r = 45 - i; d = r * r - (x - 42) * (x - 42); if (d < 0) continue; y = Math.round(55 - Math.sqrt(d)); if (y < HZN + 1) px(x, y, cols[i], a * 0.5); } }

/* ---------- the sea ---------- */
var SEAB = 45;
function sea() {
  var y, q, c, i, x, w, top = mix(SK[2], WQ, 0.5), deep = mix(WQ, '#103068', 0.12 + 0.1 * D), lt = mix(SK[2], '#ffffff', 0.4), gl = clamp(SUN * (D + U) + MOON * N, 0, 1);
  for (y = HZN + 1; y < SEAB; y++) { q = Math.floor(Math.pow((y - HZN) / 18, 0.75) * 7) / 7; c = q < 0.5 ? mix(top, WQ, q * 2) : mix(WQ, deep, q * 2 - 1); hl(0, y, W, c); }
  hl(0, HZN + 1, W, mix(top, deep, 0.35), 0.5);
  if (U * SUN > 0.05) path(SXU, U * SUN, mix(SK[2], '#fff0a8', 0.5)); if (N * MOON > 0.05) path(MX, N * MOON * 0.9, C('#dce8ff'));
  /* glitter: calm bars on a fixed grid, thick under the sun */
  if (gl > 0.05 && D > 0.02) for (i = 0; i < 46; i++) { y = HZN + 2 + Math.floor(hsh(i * 7.7) * 17); x = Math.floor(hsh(i * 3.3) * 74 + (hsh(i * 9.1) - 0.5) * 30); q = Math.sin(t * (0.9 + hsh(i)) + i * 2.4); if (q > 0) hl(x, y, 2 + ((y - HZN) >> 3) + (hsh(i * 2) > 0.6 ? 2 : 0), '#ffffff', q * 0.85 * gl * D * (1 - chop * 0.7)); }
  /* long slow swell lines */
  for (i = 0; i < 14; i++) { q = hsh(i * 5.7); y = HZN + 3 + Math.floor(q * 15); x = wrap(hsh(i * 3.9) * 170 + S.T * (0.18 + 0.3 * q) + t * WD * 4, 170) - 26; hl(Math.round(x), y, 6 + Math.round(q * 13), i & 1 ? lt : deep, (i & 1 ? 0.24 : 0.3) * (1 - chop * 0.5)); }
  if (chop > 0.04) for (i = 0; i < 18; i++) if (i % 3 || chop < 0.8) wave(i);
}
function path(x0, a, col) { for (var y = HZN + 1; y < SEAB; y++) { var q = y - HZN, n = Math.sin(t * 1.2 + y * 1.7), m = Math.sin(t * 0.9 + y * 2.9 + 1), w = 5 + Math.round(q * 0.3 + 2.2 * n), s = 1 - chop * 0.35; hl(Math.round(x0 - w / 2 + m * (0.4 + q * 0.09)), y, w, col, a * 0.85 * s); if ((y & 1) && m > 0) hl(Math.round(x0 + (n > 0 ? 6 : -10) + q * 0.1), y, 4, col, a * 0.5 * s); } }
/* a wave: long slanting back, pointed lip leaning with the wind, steep dark front, foam running off behind the crest */
function wave(i) {
  var q = (i + hsh(i * 3.7)) / 18, y = Math.round(HZN + 4 + q * q * 14), z = 0.4 + q * 1.1, u = 0.5 + 0.5 * Math.sin(t * 0.9 + i * 2.1), x = Math.round(wrap(hsh(i * 5.1) * 180 + S.T * (0.18 + 0.35 * q) + t * (7 + 6 * z), 180) - 34), w = Math.round(9 + 19 * z), h = chop * (0.35 + 0.65 * u) * (1.6 + 5.4 * z), j, f, e, bd, dk, cr, top, cx; if (hsh(i * 9.1) > chop * 1.1 || h < 1) return;
  bd = mix(WQ, SK[1], 0.42); dk = mix(WQ, '#102448', 0.42); cr = mix(mix(SK[2], '#ffffff', 0.7), WQ, 0.12); cx = Math.round(w * 0.7);
  for (j = 0; j < w; j++) { f = j < cx ? Math.pow(j / cx, 1.7) : 1 - (j - cx) / (w - cx); e = Math.round(h * f); top = y - e; if (j < cx) { vl(x + j, top, e + 1, bd); if (e > 0 && j > cx * 0.78) vl(x + j, top, 1 + (j > cx - 4 && h > 3 ? 1 : 0), cr); } else { vl(x + j, top, e + 1, dk); } }
  if (h > 2.4) { hl(x + cx - 1, y - Math.round(h), 4, cr); px(x + cx + 3, y - Math.round(h) + 1, cr); if (h > 4.5 && u > 0.6) { px(x + cx + 1, y - Math.round(h) - 1, cr); px(x + cx - 2, y - Math.round(h) - 2, cr); px(x + cx - 5, y - Math.round(h) - 1, cr); } }
  hl(x + 2, y + 1, w - 3, dk, 0.55);
}
var GUL = [[14, 21, 5, 0], [36, 24, 4, 1.7], [54, 19, 6, 3.1]];
function gulls() { for (var i = 0; i < 3; i++) { var g = S.gu[i], e = GUL[i], x = Math.round(g + Math.sin(t * 0.5 + e[3]) * 4), y = Math.round(e[1] + Math.sin(t * 0.8 + e[3] * 2) * 2), q = Math.sin(t * 4.2 + e[3]) * (Math.sin(t * 0.6 + e[3]) > 0 ? 1 : 0.15), c = mix(A('#ffffff'), '#ffffff', 0.3 * D), w = e[2] >> 1, u; if (x < -8 || x > W + 8) continue; hl(x - 1, y, 3, c); px(x - 2, y, A('#f0a848')); u = Math.round(q * 1.6); hl(x - w - 1, y - 1 - u, w, c); hl(x + 2, y - 1 - u, w, c); px(x - w - 2, y - 1 - (u >> 1) - u, A('#8c98b0')); px(x + w + 2, y - 1 - (u >> 1) - u, A('#8c98b0')); } }
function pine(x, h) { /* umbrella pine: slim leaning stem, flat crown; the wind comes from the left */
  var b = 44, i, u, le = 1 + WD * (3 + 4 * gust(x)), sn = sm(cv), g1 = A('#58ac80'), g2 = A('#74c490'), g3 = A('#40907c'), st = A('#b88084'), X = 0, wh = A('#f6f9ff'), lx = N > U; for (i = 0; i < h; i++) { u = i / h; X = Math.round(x + le * u * u); rect(X, b - i, 2, 1, st); } var y = b - h; for (i = -11; i < 12; i++) { u = 1 - i * i / 132; var n0 = n1(i / 1.9 + h * 3, 41), t0 = Math.round(y - 3.6 * Math.pow(u, 0.7) - 2.6 * n0 + (i > 4 ? 1 : 0)), b0 = Math.round(y + 0.4 + 2.6 * n1(i / 1.6 + h, 43) * u); if (b0 < t0) continue; vl(X + i, t0, b0 - t0 + 1, g1); vl(X + i, b0 - 1, 2, g3); vl(X + i, t0, sn > 0.6 ? 3 : n0 > 0.45 || sn > 0.3 ? 2 : 1, sn > 0.3 ? wh : g2); } if (RIA > 0.1) { hl(lx ? X + 5 : X - 10, y - 1, 6, RIM, 0.75 * RIA); hl(lx ? X + 4 : X - 9, y - 2, 6, RIM, 0.6 * RIA); } }
function cypress(x, h) { var b = 44, i, u, r, le = WD * (2.4 + 3 * gust(x)), sn = sm(cv), g1 = A('#48987c'), g2 = A('#68b48c'), wh = A('#f6f9ff'), X, lx = N > U; for (i = 0; i < h; i++) { u = i / h; r = Math.round(2.9 * Math.pow(Math.sin(PI * clamp(0.08 + 0.88 * u, 0, 1)), 0.7)); X = Math.round(x + le * u * u) + (hsh(i * 1.9 + h) > 0.7 ? 1 : 0); if (r > 1 && hsh(i * 2.7 + h) > 0.62) r--; hl(X - r, b - i, r * 2 + 1, g1); hl(X - r, b - i, r, sn > 0.4 && i % 5 > 2 ? wh : g2); if (RIA > 0.1) px(lx ? X + r : X - r, b - i, RIM, RIA); } }
function burst(b, a, up) { /* a slanting swell runs in, stands up against the wall and goes over it: dense white foot, uneven pointed plumes leaning with the wind, foam over the road */
  var q = b.a, x0 = Math.round(b.x - VS), i, j, k, u, h, w, cx, y, n, p, e, bt, c = mix(SK[2], '#ffffff', 0.72), c2 = mix(mix(WQ, SK[2], 0.55), '#ffffff', 0.25), bd = mix(WQ, SK[2], 0.3), dk = mix(WQ, '#0c2040', 0.55), G = 34; if (q > 2.3 || x0 < -40 || x0 > W + 40) return;
  if (q < 0.5) { p = clamp((q + 1.4) / 1.4, 0, 1); w = 30 + 14 * p; h = (3 + 9 * p) * a * (q > 0 ? 1 - q / 0.5 : sm(p * 3)); bt = Math.round(37 - up * 0.6 + 8 * p); cx = Math.round(x0 - 16 + 18 * p); for (i = 0; i < w; i++) { u = i / w; e = Math.round(h * (u < 0.76 ? Math.pow(u / 0.76, 1.5) : 1 - (u - 0.76) / 0.24) - 0.6 * n1(i / 2 + b.n, 4)); if (e < 1) continue; j = Math.round(cx - w * 0.76 + i); vl(j, bt - e, e, u < 0.76 ? bd : dk); if (u > 0.42) vl(j, bt - e, u > 0.66 && u < 0.84 ? 2 : 1, c); if (u < 0.7 && (i + b.n) % 7 < 3) px(j, bt - (e >> 1), c2); } if (h > 5) { hl(cx + 1, bt - Math.round(h), 4, '#ffffff'); hl(cx + 4, bt - Math.round(h) + 1, 3, c); } }
  if (q <= 0) return;
  /* five plumes of their own height and lean, wide at the wall, pointed, torn; shaded on the lee side */
  for (k = 0; k < 6; k++) { u = [-1, 0.95, -0.55, 0.6, -0.12, 0.25][k]; n = 0.46 + 0.24 * hsh(k * 1.7 + b.n); h = b.h * a * [0.42, 0.5, 0.72, 0.62, 1, 0.8][k] * (0.8 + 0.35 * hsh(k * 3.1 + b.n)) * Math.max(0, 1 - Math.pow((q - n) / n, 2)); if (q > n * 2 || h < 1) continue; w = [3, 3, 3.6, 3.4, 4.2, 3.6][k]; for (y = 0; y < h; y++) { p = y / h; cx = x0 + u * (9 + 15 * y / b.h) + 9 * Math.pow(y / b.h, 1.6) + 1.2 * (n1(y / 2.3 + k * 9, 8) - 0.5); j = w * Math.pow(1 - p, 0.85) * (0.75 + 0.5 * n1(y / 1.9 + k * 4, b.n)); if (p > 0.7 && (y + k) % 3 === 0) continue; hl(Math.round(cx - j), 43 - up - y, Math.max(1, Math.round(j * 2)), p > 0.55 || k > 3 ? '#ffffff' : c); if (j > 1) hl(Math.round(cx + j * 0.2), 43 - up - y, Math.round(j * 0.85), c2); } }
  /* the foot along the wall */ e = Math.min(1, q / 0.18) * (q > 0.9 ? Math.max(0, 1 - (q - 0.9) / 0.9) : 1); for (i = -20; i < 24; i++) { h = Math.round((5 * n1(i / 1.7 + b.n, 6) + 3) * Math.pow(1 - Math.abs(i - 2) / 24, 0.6) * e * a); if (h > 0) { vl(x0 + i, 44 - up - h, h, h > 3 ? c2 : c); vl(x0 + i, 44 - up - h, Math.max(1, Math.round(h * 0.6)), '#ffffff'); } }
  for (i = 0; i < 16; i++) { w = (hsh(i * 3.7 + b.n) - 0.26) * 28; y = 44 - (25 + 24 * hsh(i * 9.1 + b.n)) * a * q + G * q * q / 2; if (q < 0.4 || y > (up ? 40 : 53)) continue; vl(Math.round(x0 + w * q), Math.round(y), 1 + i % 3, i & 1 ? c : '#ffffff'); } }
/* what came over runs across the road and thins out: drawn on the road */
function overrun(b, a) { /* thin torn tongues of foam that slide over the road and break up */
  var q = b.a, x0 = Math.round(b.x - VS), i, x, u, k, w, c = mix(SK[2], '#ffffff', 0.6); if (q < 0.7 || q > 2.3) return; u = sm((q - 0.7) / 0.9); k = clamp((q - 1.2) / 1.1, 0, 1); for (i = 0; i < 9 * u; i++) { w = 20 - i * 0.8; for (x = -w; x < w; x++) if (n1(x / 4.2 + i * 5.3 + b.n, 5) > 0.42 + 0.5 * k + 0.25 * Math.abs(x) / w + (i & 1 ? 0.1 : 0)) px(x0 + x + i, 45 + i, c, a * (0.85 - 0.4 * k)); } }

/* ---------- the coast as strips: small maps of tone numbers, coloured once per frame for light, weather and distance ---------- */
/* 1 2 3 rock lit, middle, dark; 4 5 grass; 6 ledge that takes snow; 7 wet foot; 9 10 edge to the left, to the right; 11-15 walls; 16 17 roofs, 18 blue roof; 19-22 windows that light one group after the other; 24 25 sand; 26 27 28 trees; 29 30 dressed stone; 31 32 water of an inlet; 33 red; 34 lamp room; 35 36 blossom; 37 inside of a tunnel; 38 39 rail; 40 41 wall edges; 42 roof ridge */
function strip(w, y0, y1) { return { w: w, y0: y0, h: y1 - y0, m: new Uint8Array(w * (y1 - y0)) }; }
function put(s, x, y, v) { y -= s.y0; if (y < 0 || y >= s.h) return; x = wrap(x, s.w); s.m[y * s.w + x] = v; }
function got(s, x, y) { y -= s.y0; return y < 0 || y >= s.h ? 0 : s.m[y * s.w + wrap(x, s.w)]; }
function box(s, x, y, w, h, v) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) put(s, x + i, y + j, v); }
/* a cliff: outline p, foot at b; buttresses run down it, lit on the left, in shade on the right, grass or bare on top */
function cliff(s, p, b, sd, gr, rough) {
  var x0 = p[0][0], x1 = p[p.length - 1][0], x, y, tp, sl, q, v, d, tops = [], r = rough === undefined ? 1.6 : rough;
  for (x = x0; x <= x1; x++) tops.push(Math.round(poly(p, x) + r * (n1(x / 3.1, sd) - 0.5) + r * 0.8 * (n1(x / 8, sd + 2) - 0.5)));
  for (x = x0; x <= x1; x++) { tp = tops[x - x0]; sl = poly(p, x + 4) - poly(p, x - 4); for (y = tp; y < b; y++) { d = y - tp; q = x + d * 0.28 + 2 * n1(y / 6, sd + 5); v = (n1(q / 5.5, sd + 7) - n1(q / 5.5 + 0.55, sd + 7)) * 1.5 + sl * 0.11 + 0.1; v = v < -0.22 ? 1 : v < 0.24 ? 2 : 3; if (d < gr) v = d < gr - 1 || gr === 1 ? 4 : 5; else if (d > 3 && hsh(Math.floor(q / 6) * 3.1 + Math.floor((y + Math.floor(q / 6) * 3) / 7) * 1.7 + sd) > 0.6 && (y + Math.floor(q / 6) * 3) % 7 === 0) v = 6; if (y > b - 3 && v !== 4) v = 7; put(s, x, y, v); } }
}
function edges(s) { var o = new Uint8Array(s.m), x, y, v, l, r, w = s.w; for (y = 0; y < s.h; y++) for (x = 0; x < w; x++) { v = o[y * w + x]; if (!v) continue; l = o[y * w + (x + w - 1) % w]; r = o[y * w + (x + 1) % w]; if (v < 4 || v === 6) { if (!l) s.m[y * w + x] = 9; else if (!r) s.m[y * w + x] = 10; } else if (v > 10 && v < 16) { if (!l || (l > 3 && l < 8) || (l > 15 && l < 19)) s.m[y * w + x] = 40; else if (!r || (r > 3 && r < 8)) s.m[y * w + x] = 41; } } }
function home(s, x, y, w, h, wall, roof, k) { /* y foot; low roof with a ridge; windows two pixels tall */
  var i, j; box(s, x, y - h, w, h, wall); if (roof) { hrow(s, x - 1, y - h - 1, w + 2, roof); hrow(s, x + 1, y - h - 2, w - 2, 42); } else hrow(s, x, y - h, w, 42);
  for (j = h > 8 ? 3 : 2; j + 3 <= h; j += 6) for (i = 2; i + 2 < w; i += w > 9 ? 4 : 3) if (hsh(i * 3.1 + j * 1.7 + k * 5.3) > 0.16) box(s, x + i, y - h + j, w > 9 ? 2 : 1, w > 9 ? 3 : 2, 19 + Math.floor(hsh(i * 1.3 + j + k * 2.9) * 3.99)); }
function hrow(s, x, y, w, v) { for (var i = 0; i < w; i++) put(s, x + i, y, v); }
function tree(s, x, y, h) { var i, r; for (i = 0; i < h; i++) { r = i > h - 3 ? 0 : i > h * 0.7 || i < 2 ? 1 : h > 9 ? 2 : 1; if (hsh(i * 2.3 + x) > 0.75 && r) r--; hrow(s, x - r, y - i, r * 2 + 1, 26); hrow(s, x - r, y - i, r, 27); } }
function bush(s, x, y, w, h, v, sd) { var i, q, e; for (i = 0; i < w; i++) { q = 1 - Math.pow(i / w * 2 - 1, 2); e = Math.round(h * Math.pow(q, 0.45) * (0.5 + 0.75 * n1(i / 2.1, sd))); for (var j = 0; j < e; j++) put(s, x + i, y - j, v && hsh(i * 3.7 + j * 9.1 + sd) > 0.5 && j > 0 ? v : j >= e - 1 - (i & 1) ? 27 : 26); } }
var L0 = null, L1, L2, L3, L4, L5, L6, TUN, FEET, FALL;
function build() {
  var i, j, x, y, q, e, s;
  /* across the bay: pale capes, one tenth of the speed */
  s = L0 = strip(300, 8, 27);
  cliff(s, [[4, 27], [14, 23], [24, 22], [36, 18], [47, 19], [60, 22], [76, 21], [90, 23], [112, 25], [134, 27]], 27, 5, 3, 1.4);
  cliff(s, [[262, 27], [267, 24], [274, 25], [280, 27]], 27, 12, 1, 1); for (x = 2; x < 134; x++) if (got(s, x, 25)) put(s, x, 25, x % 5 === 2 ? 3 : 29); edges(s);
  /* out in the water: lighthouse cape, needles, white town, rock gate, chapel islet; a third of the speed */
  s = L1 = strip(600, 2, 42);
  cliff(s, [[18, 38], [21, 27], [27, 19], [36, 17], [54, 16], [68, 19], [80, 24], [92, 26], [106, 32], [126, 38]], 38, 21, 3);
  for (y = 3; y < 17; y++) { i = y > 11 ? 3 : 2; box(s, 41 - i, y, i * 2, 1, y < 4 ? 33 : y < 7 ? 34 : y === 7 ? 33 : y > 9 && y < 13 ? 33 : 11); if (y > 7) put(s, 40 + i, y, y > 9 && y < 13 ? 33 : 12); } hrow(s, 38, 7, 7, 33); hrow(s, 40, 2, 2, 33); home(s, 49, 17, 10, 5, 11, 16, 3);
  cliff(s, [[160, 39], [162, 30], [165, 17], [168, 12], [172, 11], [175, 18], [178, 28], [181, 39]], 39, 31, 1); cliff(s, [[184, 41], [187, 30], [191, 23], [199, 21], [206, 24], [210, 34], [213, 41]], 41, 33, 2); cliff(s, [[219, 40], [222, 33], [226, 31], [229, 35], [231, 40]], 40, 35, 1);
  cliff(s, [[262, 38], [270, 32], [282, 27], [300, 18], [318, 13], [334, 15], [352, 22], [372, 28], [392, 33], [412, 38]], 38, 41, 3);
  for (j = 0; j < 5; j++) for (x = 276 + j * 7 + (j & 1) * 3; x < 398 - j * 14; ) { i = 6 + Math.floor(hsh(x * 1.3 + j) * 4); y = 37 - j * 4 - (j > 1 ? 1 : 0); e = poly([[262, 38], [300, 18], [318, 13], [334, 15], [372, 28], [412, 38]], x + 3); if (y - 4 > e && hsh(x * 2.1 + j * 7) > 0.14) home(s, x, y, i, 5, [11, 11, 13, 14, 15][Math.floor(hsh(x * 3.3 + j) * 4.99)], hsh(x + j * 3) > 0.45 ? 16 : 0, x + j); else if (y - 6 > e) tree(s, x + 2, y, 7); x += i + 1; }
  box(s, 316, 9, 7, 7, 11); box(s, 317, 7, 5, 2, 18); box(s, 318, 6, 3, 1, 18); box(s, 319, 4, 1, 2, 12); box(s, 319, 11, 1, 3, 20); box(s, 268, 36, 140, 4, 29);
  cliff(s, [[432, 40], [436, 28], [441, 19], [450, 13], [466, 11], [482, 14], [490, 21], [496, 30], [500, 40]], 40, 51, 2); for (y = 17; y < 40; y++) for (x = 455; x < 489; x++) { q = Math.pow((x - 473 - (y < 30 ? (30 - y) * 0.25 : 0)) / 11.5, 2) + (y < 32 ? Math.pow((y - 32) / 14, 2) : 0) + 0.12 * (n1(x / 2 + y / 3, 6) - 0.5); if (q < 1) put(s, x, y, 0); else if (q < 1.32 && x > 473) put(s, x, y, 3); }
  cliff(s, [[532, 39], [536, 33], [544, 30], [558, 29], [570, 32], [576, 35], [580, 39]], 39, 61, 2); home(s, 546, 30, 8, 5, 11, 18, 5); box(s, 547, 21, 2, 4, 11); put(s, 547, 20, 18); put(s, 548, 20, 18); tree(s, 560, 30, 10); tree(s, 565, 31, 7); edges(s);
  /* this side of the water, below the road: terraces, sandy cove, fishing village, red cliff; three fifths of the speed */
  s = L2 = strip(900, 10, 45);
  cliff(s, [[24, 45], [34, 37], [52, 30], [74, 26], [104, 25], [128, 28], [146, 33], [160, 38], [176, 45]], 45, 71, 3); for (j = 0; j < 4; j++) for (x = 44 + j * 5; x < 146 - j * 6; x++) if ((y = 31 + j * 4 + Math.round(1.5 * Math.sin(x / 17))) - 4 > poly([[24, 45], [52, 30], [74, 26], [104, 25], [146, 33], [176, 45]], x)) { put(s, x, y, x % 5 < 3 ? 27 : 26); put(s, x, y + 1, 29); } home(s, 86, 27, 14, 7, 13, 16, 9); tree(s, 106, 27, 13); tree(s, 111, 27, 10);
  for (x = 176; x < 330; x++) { q = Math.sin((x - 176) / 154 * PI); y = Math.round(45 - 6 * Math.pow(q, 0.6)); for (i = y; i < 45; i++) put(s, x, i, i === y ? 25 : 24); } bush(s, 300, 44, 36, 13, 0, 4); bush(s, 176, 44, 24, 9, 0, 5);
  cliff(s, [[372, 45], [384, 38], [410, 34], [470, 33], [530, 35], [556, 40], [572, 45]], 45, 81, 3); [[380, 44, 15, 12, 13, 1], [397, 45, 18, 18, 14, 2], [417, 43, 13, 13, 11, 3], [444, 45, 17, 21, 15, 4], [463, 44, 14, 14, 13, 5], [479, 45, 20, 17, 11, 6], [501, 45, 14, 21, 14, 7], [517, 44, 19, 13, 15, 8], [538, 45, 14, 10, 11, 10]].forEach(function (h) { home(s, h[0], h[1], h[2], h[3], h[4], 16, h[5]); }); box(s, 431, 18, 9, 27, 11); box(s, 438, 18, 2, 27, 12); hrow(s, 430, 26, 11, 12); box(s, 434, 20, 3, 5, 20); for (i = 0; i < 4; i++) hrow(s, 431 + i, 17 - i, 9 - i * 2, 18); tree(s, 562, 44, 15); tree(s, 568, 45, 11); tree(s, 375, 45, 12);
  cliff(s, [[618, 45], [622, 39], [632, 36], [642, 40], [648, 45]], 45, 85, 1); cliff(s, [[694, 45], [700, 34], [708, 24], [722, 19], [748, 18], [768, 21], [786, 26], [806, 33], [822, 39], [836, 45]], 45, 91, 3); bush(s, 812, 44, 30, 9, 0, 14); edges(s);
  /* beside the road: white wall, open rail at the two viewpoints and on the bridge, bushes behind it */
  s = L3 = strip(1200, 14, 45);
  for (x = 0; x < 1200; x++) { e = x % 600 < 134; i = x > 862 && x < 982; if (!e && !i && !(x > 384 && x < 500)) { y = Math.round(1.4 + 4.4 * n1(x / 9, 12) * n1(x / 37, 14)); for (j = 0; j < y; j++) put(s, x, 42 - j, j > y - 2 ? 27 : 26); } if (e || i) { put(s, x, 39, 38); put(s, x, 42, 38); if (x % 8 === 3) for (j = 39; j < 45; j++) put(s, x, j, 39); put(s, x, 44, 29); } else if (x > 384 && x < 500) { box(s, x, 41, 1, 4, x % 24 > 21 ? 30 : 29); put(s, x, 40, 42 + 1); } else { j = x % 13; if (j < 9) { box(s, x, 41, 1, 4, j === 8 ? 30 : 29); put(s, x, 40, 43); } else box(s, x, 43, 1, 2, 30); } }
  bush(s, 744, 43, 34, 11, 36, 6); bush(s, 784, 43, 20, 8, 36, 8); bush(s, 820, 43, 26, 8, 35, 9); bush(s, 520, 43, 24, 7, 35, 3); bush(s, 1010, 43, 24, 8, 35, 7); for (x = 744; x < 850; x++) if (got(s, x, 41) !== 36 && got(s, x, 41) !== 35) { j = x % 13; if (j < 9) box(s, x, 41, 1, 4, j === 8 ? 30 : 29); }
  for (i = 0; i < 112; i++) { q = (i - 55.5) / 55.5; y = Math.round(16 + 26 * q * q); for (j = 0; j < 3; j++) put(s, 866 + i, y + j, j > 1 ? 30 : 43); if (i % 11 === 5 && y < 36) for (j = y + 3; j < 39; j++) put(s, 866 + i, j, 30); }
  /* in front of the road: grass bank, stone arches over an inlet, piers of the bridge */
  s = L4 = strip(1200, 54, 64);
  for (x = 0; x < 1200; x++) { e = x > 384 && x < 500; i = x > 866 && x < 978; if (e || i) { for (y = 54; y < 64; y++) put(s, x, y, y > 60 ? 32 : 31); if (e) { j = (x - 385) % 23; q = Math.abs(j - 11); y = Math.round(56 + (q > 8 ? 9 : 5 - 5 * Math.sqrt(1 - q * q / 72))); box(s, x, 54, 1, Math.min(10, y - 54), q > 9 ? 30 : 29); put(s, x, 54, 12); } else { box(s, x, 54, 1, 2, 12); put(s, x, 55, 30); if (x < 874 || x > 970) box(s, x, 56, 1, 8, 29); } } else { q = n1(x / 13, 21) + 0.4 * n1(x / 4, 22); for (y = 54; y < 64; y++) put(s, x, y, y - 54 < 2.4 + q * 2.2 ? 4 : y - 54 < 5.4 + 3 * n1(x / 9, 25) ? 5 : 44); if (hsh(x * 1.7) > 0.93) put(s, x, 55 + (x % 3), x % 2 ? 35 : 36); } }
  for (i = 0; i < 4; i++) { x = [384, 499, 866, 977][i]; e = i & 1 ? 1 : -1; for (j = 0; j < 12; j++) for (y = 54 + j; y < 64; y++) if (i & 1 ? j < 10 : 1) put(s, x - e * j * 0.8 | 0, y, y === 54 + j ? 6 : 3); }
  /* nearest of all: grass and shrubs at the lower edge, faster than the road */
  s = L6 = strip(480, 55, 64); for (i = 0; i < 480; i++) { q = Math.max(0, n1(i / 19, 95) - 0.42) * 1.7 * (0.55 + 0.9 * n1(i / 2.3, 96)); y = Math.round(8.4 * q); for (j = 0; j < y; j++) put(s, i, 63 - j, j === y - 1 && n1(i / 3, 97) > 0.4 ? 5 : 44); }
  /* a rock with three arches the road runs through */
  TUN = { o: 268, w: 104 }; s = L5 = strip(104, 0, 64); cliff(s, [[0, 54], [2, 36], [6, 22], [14, 13], [28, 8], [46, 6], [64, 9], [82, 14], [94, 23], [100, 36], [103, 54]], 64, 101, 3);
  for (y = 24; y < 54; y++) for (x = 0; x < 104; x++) for (i = 0; i < 3; i++) { q = x - [21, 52, 83][i]; e = 11.6 + 0.8 * n1(y / 4, i + 40); j = y > 36 ? Math.abs(q) / e : Math.sqrt(q * q / (e * e) + Math.pow((36 - y) / 11, 2)); if (j < 1) put(s, x, y, j > 0.84 && q > 0 ? 37 : 0); } for (y = 54; y < 64; y++) for (x = 0; x < 104; x++) put(s, x, y, got(L4, 200 + x, y)); edges(s);
  /* feet of the rocks in the water: where, how wide, how low, how far surf climbs; edges that rain water leaps from */
  FEET = [[18, 108, 38, 9], [160, 21, 39, 14], [184, 29, 41, 11], [219, 12, 40, 7], [262, 150, 40, 0], [432, 25, 40, 13], [484, 16, 40, 12], [532, 48, 39, 8]];
  FALL = [[1, 29, 19, 38], [1, 78, 24, 38], [1, 195, 23, 41], [1, 444, 18, 40], [1, 360, 25, 38], [2, 712, 22, 44], [2, 738, 19, 44], [2, 774, 23, 44], [2, 60, 29, 44], [2, 132, 30, 44]];
}
var BASE = [0, '#f8ccb0', '#e8b0a0', '#c88c94', '#80c488', '#5ca484', '#f0c0a8', '#a87c8c', '#ffffff', '#fcd4b8', '#c08490', '#fffaf0', '#d4d0dc', '#ffdcbc', '#ffe8a4', '#ffc4b8', '#dc7860', '#c46460', '#5c9cd0', '#7c94b4', '#7c94b4', '#84a0b8', '#748cb0', '#5cac9c', '#ffe8b4', '#e8c89c', '#48907c', '#70b888', '#b88084', '#fff4e4', '#d4ccd4', '#5cc4c8', '#94e0d8', '#e4584c', '#a4c4d4', '#ffd45c', '#f0709c', '#a47c8c', '#f8fcff', '#84a8c4', '#fffaf0', '#ccc4d4', '#e08468', '#fffaf0', '#4c9880'];
/* how much of a tone turns white under snow */
var SNOWY = [0, 0.12, 0.05, 0, 0.98, 0.72, 0.98, 0, 0, 0.1, 0, 0, 0, 0, 0, 0, 0.9, 0.5, 0.8, 0, 0, 0, 0, 0, 0.85, 0.6, 0.3, 0.92, 0, 0.1, 0, 0, 0, 0, 0, 0.8, 0.7, 0, 0.5, 0, 0, 0, 1, 1, 0.55];
var PB = [];
function tones(k, z) {
  var P = PB[k] || (PB[k] = new Float64Array(135)), i, c, q, wh = A('#f6f9ff', z), sn = sm(cv), on, lx = N > U, r = RIA * (1 - 0.6 * HZ); for (i = 1; i < 45; i++) { c = A(BASE[i], z); q = SNOWY[i] * Math.max(sn, slu * 0.55); if (q > 0) c = mix(c, wh, q); 
    if (i > 18 && i < 23) { on = sm(clamp((NLIT - 0.12 - (i - 19) * 0.13) / 0.16, 0, 1)) * (1 - HZ * 0.55); c = mix(c, '#ffd468', on); } else if (i === 34) c = mix(c, '#fff4b8', clamp(LMP * 1.2, 0, 1)); else if (i === 31 || i === 32) c = mix(mix(WQ, SK[2], i === 31 ? 0.18 : 0.36), A(BASE[i], z), 0.35 * D);
    else if (i === 9 || i === 40) { if (!lx) c = mix(c, RIM, 0.75 * r); } else if (i === 10 || i === 41) { if (lx) c = mix(c, RIM, 0.75 * r); } else if ((i === 1 || i === 6) && !lx || (i === 3 && lx)) c = mix(c, RIM, 0.2 * r); P[i * 3] = c[0]; P[i * 3 + 1] = c[1]; P[i * 3 + 2] = c[2]; }
  return P;
}
function blit(s, off, P) { var y, x, p, v, r, w = s.w, m = s.m, o; off = wrap(off, w); for (y = 0; y < s.h; y++) { p = (s.y0 + y) * W * 3; r = y * w; o = off; for (x = 0; x < W; x++, p += 3) { v = m[r + o] * 3; if (v) { fb[p] = P[v]; fb[p + 1] = P[v + 1]; fb[p + 2] = P[v + 2]; } if (++o === w) o = 0; } } }
function at(o, f, L) { var x = wrap(o - Math.round(VS * f), L); return x > L - 170 ? x - L : x; }

/* ---------- life on the water and the far shore ---------- */
function train() { /* a small train along the far shore, in and out of the capes */
  var q = wrap(t * 4.2 + 60, 190), x = Math.round(130 - q), i, c = A('#f4705c', 0.6), l = mix(A('#dcecf4', 0.6), '#ffdc80', NLIT), X; for (i = 0; i < 22; i++) { X = x + i; if (X < 8 || X > 124 || (X > 34 && X < 46) || (X > 78 && X < 88)) continue; X = at(X, 0.1, 300); if (i % 6 === 5) continue; vl(X, 23, 2, c); if (i % 6 > 0 && i % 2) px(X, 23, l); } }
function lighthouse() { var x = at(41, 0.3, 600), a = BEAM, ph = t * TAU / 9, c = Math.cos(ph), q, L, i; if (x < -90 || x > W + 90 || a < 0.03) return; for (q = 0; q < 2; q++) { L = Math.round((q ? -c : c) * (74 + 40 * w1.fog)); for (i = 3; i < Math.abs(L); i++) vl(x + (L < 0 ? -i : i), 4 + Math.round(i * 0.02), 2 + Math.round(i * 0.11), '#fff0b4', a * (0.62 + 0.38 * Math.abs(c)) * (1 - i / Math.abs(L)) * (1 - i / 150)); } glow(x, 5, 8, '#ffe49c', a * (1 - 0.6 * w1.fog * D) * (0.55 + 0.35 * Math.abs(Math.sin(ph)))); }
/* low water on grey days: sand comes out round every rock; foam lies at the foot; surf climbs it in wind */
function feet() {
  var i, e, x, j, q, h, f = mix(SK[2], '#ffffff', 0.6), sa = A('#ecd8b4', 0.35), s2 = mix(A('#d4bc9c', 0.35), SK[1], 0.35), br, w, a = clamp((chop - 0.35) * 1.5, 0, 1), td = S.td; for (i = 0; i < FEET.length; i++) { e = FEET[i]; x = at(e[0], 0.3, 600); w = e[1]; if (x > W + 30 || x + w < -30) continue; br = 0.5 + 0.5 * Math.sin(t * 1.15 + i * 1.9);
    if (td > 0.03) { q = Math.round(td * 15); hl(x - q, e[2], w + q * 2, sa); hl(x - Math.round(q * 1.6), e[2] + 1, w + Math.round(q * 2.8), s2); if (td > 0.6) hl(x + 3 - q, e[2] + 1, 12, sa); }
    hl(x - 2 - Math.round(br * 2) - Math.round(td * 20), e[2] + (td > 0.5 ? 2 : 0), w + 4 + Math.round(br * 4) + Math.round(td * 40), f, 0.75); hl(x + 2 - Math.round(br * 4), e[2] + 1 + (td > 0.5 ? 1 : 0), Math.round(w * 0.6), f, 0.4 * (1 - td));
    if (a > 0.05 && e[3]) surf(x, e, a, f, i); }
}
function surf(x, e, a, f, i) { /* a plume with a broad foot and two torn tips climbs the rock and falls back */
  var k, q, h, y, j, n, c2 = mix(mix(WQ, SK[2], 0.5), '#ffffff', 0.25), wh = mix(f, '#ffffff', 0.5); for (k = 0; k < 2; k++) { q = wrap(t * 0.27 + i * 0.37 + k * 0.5, 1); if (q > 0.55) continue; n = Math.floor(t * 0.27 + i * 0.37 + k * 0.5); q /= 0.55; h = e[3] * a * (0.7 + 0.5 * hsh(i * 3 + k)) * 4 * q * (1 - q) * (1 + 0.4 * w1.storm); for (j = -7; j < 10; j++) { y = Math.round(h * Math.pow(1 - Math.abs(j - 1) / 9, 1.1) * (0.45 + 0.75 * n1(j / 2.7, n + i * 7)) * (j === -2 || j === 3 ? 1.15 : 1)); if (y < 1) continue; vl(x + (k ? 2 : -1) + j, e[2] - y, y, c2); vl(x + (k ? 2 : -1) + j, e[2] - y, Math.max(1, Math.round(y * (0.35 + 0.4 * n1(j / 1.7, n + 3)))), wh); } } }
/* rain water leaps off the cliffs in broken falls */
function falls(l) {
  var a = S.fa2, i, e, x, k, y, q, h, m, c = mix(SK[2], '#ffffff', 0.5), c2 = mix(SK[1], '#ffffff', 0.3), c3 = mix(SK[1], SK[2], 0.5); if (a < 0.03) return; for (i = 0; i < FALL.length; i++) { e = FALL[i]; if (e[0] !== l) continue; x = l === 1 ? at(e[1], 0.3, 600) : at(e[1], 0.6, 900); if (x < -6 || x > W + 4) continue; h = Math.round((e[3] - e[2]) * Math.min(1, a * 2)); k = Math.max(1, Math.round((l === 1 ? 3 : 4) * a));
    for (m = 0; m < k; m++) for (y = 0; y < h; y++) { q = n1((y - t * 20) / 3.4, i * 5 + m * 11); if (q < 0.3 && m !== 1) continue; px(x + m + (y > h * 0.55 && m === k - 1 ? 1 : 0), e[2] + y, q > 0.62 ? c : q > 0.42 ? c2 : c3); } if (a > 0.6) hl(x - 2, e[3] - 1, k + 4, c, 0.6); } }
/* fog lies in banks between the rocks and creeps along the water */
function bank(y, th, sp, sd, a) { var x, h, b, c = mix(HZC, '#ffffff', 0.2 * D), u; if (a < 0.03) return; for (x = 0; x < W; x++) { u = x - V * sp - t * (2 + sp * 3); h = Math.round(th * (0.25 + 0.9 * n1(u / 23, sd)) + 2 * n1(u / 5.5, sd + 1)); vl(x, y - h, h, c, a); vl(x, y - h - 1, 1, c, a * 0.45); } }
function boats() { var b = S.bo, x, i, l = Math.round(WD * 2), y, c; x = Math.round(b[0]); if (x > -16 && x < W + 12) { y = 32 + (Math.sin(t * 1.1) > 0.3 ? 1 : 0); for (i = 0; i < 8; i++) { hl(x + 1 + Math.round(l * (8 - i) / 8), y - 10 + i, 1 + Math.round(i * 0.6), A('#ffffff', 0.25)); if (i > 1) { c = Math.round(i * 0.5); hl(x - c + Math.round(l * (8 - i) / 8), y - 10 + i, c, A('#ff9c60', 0.25)); } } rect(x - 4, y - 1, 9, 1, A('#e8604c', 0.25)); hl(x - 3, y, 7, A('#f4f0e8', 0.25)); hl(x - 5, y + 1, 12, mix(SK[2], '#ffffff', 0.5), 0.5); if (NLIT > 0.3) glow(x + l, y - 11, 4, '#ffb850', 0.5 * NLIT); }
  x = Math.round(b[1]); if (x > -22 && x < W + 14) { y = 34 + (Math.sin(t * 1.4 + 1) > 0.2 ? 1 : 0); rect(x - 7, y - 1, 15, 2, A('#4c84b8', 0.25)); hl(x - 8, y - 2, 4, A('#4c84b8', 0.25)); hl(x - 6, y + 1, 12, A('#d06058', 0.25)); rect(x + 1, y - 5, 5, 4, A('#fff8ec', 0.25)); hl(x + 2, y - 4, 3, mix(A('#5c7c9c', 0.25), '#ffd870', NLIT)); hl(x, y - 6, 7, A('#e07454', 0.25)); vl(x - 3, y - 9, 8, A('#a88088', 0.25)); if (NLIT + D * HZ > 0.2) { rect(x - 4, y - 10, 2, 2, '#fff0b0', clamp(NLIT + HZ, 0, 1)); glow(x - 3, y - 9, 6, '#ffb850', 0.4 * clamp(NLIT + HZ, 0, 1)); for (i = 0; i < 5; i++) hl(x - 5 + (i & 1), y + 3 + i, 4 - (i >> 1), '#ffc870', 0.6 * NLIT * (1 - i / 6)); } hl(x - 9, y + 2, 26, mix(SK[2], '#ffffff', 0.5), 0.45); } }
function ship() { var x = Math.round(S.gh), y = 31, c = mix(HZC, mix(SK[0], '#405468', 0.75), 0.42), i; if (x < -60 || x > W + 10) return; for (i = 0; i < 5; i++) hl(x + i, y - 5 + i, 54 - i * 2 + (i < 2 ? 1 : 0), c); hl(x - 1, y - 6, 9, c); rect(x + 34, y - 12, 14, 7, c); rect(x + 37, y - 15, 8, 3, c); rect(x + 41, y - 18, 4, 3, c); vl(x + 14, y - 14, 9, c); vl(x + 15, y - 14, 9, c); glow(x + 14, y - 14, 5, '#ffe0a0', 0.5); rect(x + 14, y - 15, 2, 2, '#fff4d0'); for (i = 0; i < 3; i++) rect(x + 36 + i * 4, y - 10, 2, 2, '#ffe8b0', 0.85); }
/* ahead of the far thunder small sails run home over the still water, and every flash lies on the sea */
var SAIL = [['#fff8ec', 5], ['#f08c5c', 4], ['#ffe08c', 6]];
function fleet() { var i, j, x, y, h, c, q; for (i = 0; i < 3; i++) { x = Math.round(S.sl[i]); if (x < -8 || x > W + 6) continue; h = SAIL[i][1]; y = 29 + i; c = A(SAIL[i][0], 0.4); for (j = 0; j < h; j++) hl(x - Math.round(j * 0.6), y - h + j, 1 + Math.round(j * 0.6), c); hl(x - 4, y, 6, A(i & 1 ? '#4c84b8' : '#d06058', 0.4)); hl(x - 9, y + 1, 9, mix(SK[2], '#ffffff', 0.5), 0.4); }
  if (fl > 0.03 && w1.lightning > 0.3) for (y = HZN + 2; y < 44; y++) { q = 9 + Math.round((y - HZN) * 0.5 + 3 * Math.sin(y * 2.3 + t)); if ((y * 7) % 5 < 3) hl(Math.round(S.sfr.fx) - (q >> 1) + Math.round(2 * Math.sin(y * 1.7)), y, q, '#fff4dc', 0.55 * fl); } }
/* smoke from two chimneys of the village below the road */
function smoke() { var k, i, q, x, y, w, a = clamp(U + N + D * (cv + slu + w1.cloudy + w1.rain), 0, 1) * (1 - w1.storm), c = mix(HZC, '#ffffff', 0.35); if (a < 0.05) return; for (k = 0; k < 2; k++) { x = at([406, 510][k], 0.6, 900); if (x < -14 || x > W + 14) continue; y = 25 - k * 3; for (i = 0; i < 13; i++) { q = i / 13; w = 2 + 2.6 * q + 1.6 * (n1(i / 2.2 - t * 1.5, k + 7) - 0.5); hl(Math.round(x + i * WD * 0.9 + 4.5 * (n1(i / 4.5 - t * 0.8, k + 3) - 0.5) * q * 2), y - i, Math.round(w), c, a * 0.62 * (1 - q * q)); } } }

/* ---------- road, bank, tunnel ---------- */
var TREES = [[142, 'p', 24], [160, 'p', 29], [184, 'p', 22], [206, 'p', 27], [228, 'c', 21], [516, 'c', 22], [530, 'c', 26], [546, 'c', 19], [566, 'p', 25], [1002, 'p', 25], [1040, 'p', 30], [1062, 'p', 23], [1094, 'c', 24], [1106, 'c', 20], [1150, 'p', 27]];
function trees() { for (var i = 0; i < TREES.length; i++) { var e = TREES[i], x = at(e[0], 1, 1200); if (x < -16 || x > W + 14) continue; if (e[1] === 'p') pine(x, e[2]); else cypress(x, e[2]); } }
function road() {
  var x, y, o, u, c0 = A('#c8c4d0'), c1 = A('#d8d4dc'), ln = A('#fffaf0'), wh = A('#f8faff'), sn = sm(cv), k, h, a, c; if (sn > 0) { c0 = mix(c0, mix(wh, SK[0], 0.12), 0.94 * sn); c1 = mix(c1, wh, 0.94 * sn); ln = mix(ln, c1, sn); }
  for (y = 45; y < 54; y++) hl(0, y, W, y === 45 || y > 51 ? c0 : c1); hl(0, 53, W, ln); for (x = 0; x < W; x++) if (wrap(V + x, 16) < 8) px(x, 47, ln);
  if (sn > 0.1) { c = mix(A('#94a4c8'), SK[0], 0.25); hl(CX + 10, 50, W, c, 0.85 * sn); hl(CX + 34, 48, W, c, 0.6 * sn); hl(CX + 10, 51, W, c, 0.4 * sn); }
  a = wet * (1 - fld); if (a > 0.03) wetRoad(a); if (slu > 0.03) slush();
  if (S.ha > 0.02) for (k = 0; k < 130; k++) if (hsh(k * 1.9) < S.ha) { x = Math.round(wrap(hsh(k * 5.7) * 1200 - V, 200)); if (x < W) rect(x, 45 + (k * 7) % 9, k % 3 ? 1 : 2, 1, '#ffffff'); }
  if (fld > 0.03) flood();
}
function wetRoad(a) { var x, y, h, o, wd = mix(A('#8890a8'), mix(SK[1], SK[2], 0.4), 0.3), wt = mix(SK[1], SK[2], 0.6); for (y = 45; y < 54; y++) hl(0, y, W, wd, 0.55 * a); for (x = 0; x < W; x++) { o = V + x; for (y = 0; y < 3; y++) { h = n1(o / (11 + y * 4), 60 + y); if (h > 0.5) vl(x, 46 + y * 3, 2, wt, 0.75 * a * Math.min(1, (h - 0.5) * 6)); } } }
function slush() { var x, y, h, o, sl = A('#f0f6f8'), wd = mix(A('#8890a8'), SK[1], 0.3); for (x = 0; x < W; x++) { o = V + x; for (y = 0; y < 4; y++) { h = n1(o / (6 + y * 2), 90 + y); if (h > 0.62 - 0.22 * slu) vl(x, 45 + Math.round(y * 2.4), h > 0.6 ? 2 : 1, sl, 0.9 * slu); } if (x > CX + 10) hl(x, 50, 1, wd, 0.8 * slu); if (x > CX + 34) hl(x, 48, 1, wd, 0.6 * slu); } }
function flood() { /* the road is a brook: it runs across and pours over the bank in front */
  var y, i, x, q, h, c = mix(WQ, SK[2], 0.42), l = mix(SK[2], '#ffffff', 0.55), d = mix(WQ, '#204858', 0.3), n = Math.round(9 * fld); for (y = 54 - n; y < 54; y++) hl(0, y, W, c, Math.min(1, fld * 5) * (0.55 + 0.3 * fld)); for (i = 0; i < 30; i++) { q = hsh(i * 4.7); y = 45 + Math.floor(q * 9); if (y < 54 - n) continue; x = wrap(hsh(i * 2.3) * 176 - V - t * (13 + 9 * q), 176) - 26; hl(Math.round(x), y, 7 + Math.round(q * 13), i % 3 ? l : d, 0.62 * fld); }
  if (fld > 0.3) for (x = 0; x < W; x++) { q = wrap(V + x, 1200); if (n1(q / 6, 33) < 0.62) continue; h = Math.round(10 * Math.min(1, (fld - 0.3) * 2)); for (y = 0; y < h; y++) if (n1((y - t * 15) / 2.6 + q * 0.7, 35) > 0.42) px(x, 54 + y, q & 1 ? l : c, 0.5 * fld); } }
function inlet() { /* light and small waves on the water under the two bridges */ var i, x, y, o, l = mix(SK[2], '#ffffff', 0.35); for (i = 0; i < 26; i++) { y = 56 + i % 8; o = Math.round((i < 13 ? 386 : 868) + (i % 13) * 9 + 3 * Math.sin(t * 0.8 + i * 2)); x = at(o, 1, 1200); if (x < -6 || x > W || got(L4, o, y) < 31 || got(L4, o + 4, y) < 31 || got(L4, o, y) > 32) continue; hl(x, y, 4, l, 0.3 + 0.2 * Math.sin(t * 1.3 + i)); } }
function tunnel(P) { var x0 = at(TUN.o, 1, 1200), s = L5, y, x, v, p; if (x0 > W || x0 < -104) return; for (y = 0; y < 64; y++) for (x = Math.max(0, x0); x < Math.min(W, x0 + 104); x++) { v = s.m[y * 104 + x - x0] * 3; if (v) { p = (y * W + x) * 3; fb[p] = P[v]; fb[p + 1] = P[v + 1]; fb[p + 2] = P[v + 2]; } } }
function tunnelShade() { var x0 = at(TUN.o, 1, 1200), x, a; if (x0 > W || x0 < -104) return; for (x = Math.max(0, x0 + 6); x < Math.min(W, x0 + 98); x++) { a = Math.min(1, (x - x0 - 5) / 8, (x0 + 98 - x) / 8); vl(x, 41, 13, '#384068', 0.4 * a); } }

/* ---------- the little car ---------- */
var CX = 70, CY = 33, CAR = [
  '...............CCCCCCCCCCCCC............',
  '............CCCCCCCCCCCCCCCCCCC.........',
  '...........CcccccccccccccccccccC........',
  '..........CWWcWWWWWWWcWWWWWWWcWWC.......',
  '.........CWWWcWWWWWWWcWWWWWWWWcWWC......',
  '........CWWWcWWWWWWWWcWWWWWWWWcWWWC.....',
  '.......CWWWWcWWWWWWWWcWWWWWWWWWcWWC.....',
  '.......CWWWcWWWWWWWWWcWWWWWWWWWcWWWC....',
  '...PPPPHHHHHHHHHHHHHHHHHHHHHHHHHHHHHPP..',
  '.PPRRRPPPPRRRRRRRRRRRrRRRRRRRPPPPPRRRRR.',
  '.RRRRPRRRRRPRRRRRRRRRrRhhRRRPRRRRRPRRRRR',
  'RRRRPRKKKKRRPRRRRRRRRrRRRRRPRRKKKKRRRRRR',
  'RRRRRKKKKKKRRRRRRRRRRrRRRRRRRKKKKKKRRRRR',
  'HHRRKKKKKKKKRRRRRRRRRrRRRRRRKKKKKKKKRRHH',
  'HHHrKKKKKKKKrrrrrrrrrrrrrrrrKKKKKKKKrHHH'];
function car() {
  var i, j, r, ch, x, y, c, b = BY, L = 0.25, a, n, sn = sm(cv), lx = N > U, q, C0 = { C: R('#fff4dc', L), c: R('#dccfc8', L), P: R('#ff948c', L), R: R('#f0605c', L), r: R('#c44858', L), H: R('#f8fcff', L), h: R('#fff0d8', L), K: R('#54405c', 0) };
  /* shadow: under it by day, thrown to the right by the low sun, to the left by the moon */
  a = clamp(D + U * SUN + N * MOON, 0, 1); c = A('#50548c'); q = (1 - 0.5 * wet) * (1 - fld) * (0.45 + 0.3 * a); for (y = 49; y < 53; y++) { n = Math.round(U * SUN * (y - 47) * 3); i = Math.round(N * MOON * (y - 47) * 3); hl(CX + [3, 2, 2, 4][y - 49] - i, y, [35, 37, 37, 33][y - 49] + n + i, c, y === 52 ? q * 0.6 : q); }
  luggage(L, b);
  for (j = 0; j < 15; j++) { r = CAR[j]; for (i = 0; i < 40; i++) { ch = r.charAt(i); if (ch === '.' || ch === 'W') continue; c = C0[ch]; px(CX + i + (j < 3 ? LN : 0), CY + j + b, c); } }
  shine(b);
  panes(); if (RIA > 0.1) for (j = 0; j < 13; j++) { r = CAR[j]; i = lx ? 39 : 0; while (r.charAt(i) === '.') i += lx ? -1 : 1; var ln = j < 3 ? LN : 0; px(CX + ln + i, CY + j + b, RIM, 0.8 * RIA); px(CX + ln + i + (lx ? -1 : 1), CY + j + b, RIM, 0.35 * RIA); } if (RIA > 0.1) hl(CX + (lx ? 20 : 13), CY + b, 9, RIM, 0.6 * RIA);
  /* the glint that runs along the chrome line */ if (D + U > 0.3) { q = wrap(V * 1.3, 90); if (q < 26 && SUN > 0.4) hl(CX + 8 + q, CY + 8 + b, 3, '#ffffff'); }
  /* lamps */ rect(CX, CY + 9 + b, 2, 3, Math.max(S.hl, w1.cloudy * 0.6) > 0.05 ? mix(R('#fff0c0', 0.3), '#fffbe0', Math.max(S.hl, w1.cloudy * 0.6)) : R('#fff8dc', 0.3)); vl(CX + 2, CY + 9 + b, 3, C0.H); rect(CX + 39, CY + 10 + b, 1, 2, S.hl > 0.1 || S.br > 0.1 ? '#ff5450' : R('#d83848', 0)); if (S.hl > 0.05) { glow(CX, CY + 10 + b, 8, '#ffd880', (0.6 - 0.3 * D) * S.hl); glow(CX + 40, CY + 11 + b, 5, '#ff4c40', 0.45 * S.hl); }
  dressed(L, b);
  wheel(CX + 8, 46 + 0); wheel(CX + 32, 46);
}
/* two cases on the rack, with a rolled canvas at the front end. In rain, sleet and storm the wind of the drive unrolls it backwards over them; afterwards it rolls up again */
var TOP = [-3, -5, -6, -6, -6, -6, -6, -6, -6, -5, -5, -5, -5, -5, -5, -4, -2];
function luggage(L, b) {
  var x = CX + LN, y = CY + b, i, k, n = Math.round(S.tp * 17), c1 = R('#fff0c0', L), c2 = R('#f8d078', L), c3 = R('#cc9858', L), h, q; hl(x + 14, y - 1, 14, R('#a8b4c8', L)); rect(x + 15, y - 5, 7, 4, R('#40a8a8', L)); hl(x + 15, y - 5, 7, R('#74ccc4', L)); vl(x + 18, y - 5, 4, R('#fff0c8', L)); rect(x + 23, y - 4, 5, 3, R('#f49048', L)); hl(x + 23, y - 4, 5, R('#ffb878', L));
  for (k = 0; k < n; k++) { h = TOP[k]; vl(x + 13 + k, y + h, -h, k === 5 || k === 11 || k > 14 ? c3 : c2); vl(x + 13 + k, y + h, k > 14 ? 1 : 2, c1); } if (n < 17) { rect(x + 12 + n, y - 3, 2, 3, c2); hl(x + 12 + n, y - 3, 2, c1); }
  if (S.fp > 0.05) { /* a loose corner beats in the storm */ k = Math.round(6 * S.fp); for (i = 0; i < k; i++) { h = [5, 4, 4, 3, 2, 1][i]; q = y - 4 + Math.round(i * 0.35 + Math.sin(t * 8 - i * 0.7) * i * 0.32); vl(x + 28 + i, q, h, c2); px(x + 28 + i, q, c1); if (i === 3) px(x + 28 + i, q + h - 1, c3); } }
  if (S.st > 0.05) { /* the end of a strap flutters in dry wind */ k = Math.round((4 + 5 * gust(100)) * S.st); for (i = 0; i < k; i++) px(x + 28 + i, y - 3 + Math.round(Math.sin(t * 7 - i * 0.9) * Math.min(1.6, 0.3 + i * 0.25)), R('#fff4dc', L)); }
}
/* clear days: a wide gleam runs over the polished paint now and then */
function shine(b) { var j, i, q, a = w1.clear * (D * 0.75 + U * 0.55 + N * 0.35); if (a < 0.04) return; hl(CX + 10, CY + 9 + b, 19, '#ffe8dc', a * 0.45); hl(CX + 14 + LN, CY + b, 13, '#ffffff', a * 0.6); q = wrap(t * 16, 100) - 6; for (j = 9; j < 14; j++) for (i = 0; i < 5; i++) if (CAR[j].charAt(Math.floor(q) - j + 9 + i) === 'R') px(CX + Math.floor(q) - j + 9 + i, CY + j + b, '#fffaf0', a * (i === 4 ? 0.35 : i === 3 ? 0 : 0.7)); }
/* what the weather lays on it: a white cap in snow, a rim of slush in sleet, heaped grains in hail */
function dressed(L, b) {
  var sn = sm(cv), w = mix(R('#fafcff', L), '#f4f8ff', 0.5 * (U + N)), g = mix(R('#a4bae0', L), '#c0d0f0', 0.4 * (U + N)), i, k, y, x = CX + LN, Y = CY + b; if (sn > 0.05) {
    /* one soft cap over both cases, sagging between them, its edge hanging a little over */
    k = Math.round(sn * 4); if (k) { for (i = 14; i < 29; i++) { y = i < 22 ? -5 : -4; vl(x + i, Y + y + 1 - Math.min(k, i === 14 || i === 28 ? 1 : i === 15 || i === 27 ? 3 : i > 20 && i < 24 ? 3 : 4), Math.min(k, i === 14 || i === 28 ? 1 : i === 15 || i === 27 ? 3 : i > 20 && i < 24 ? 3 : 4), w); if (k > 3 && (i === 17 || i === 20 || i === 25)) px(x + i, Y + y + 1, w); if (k > 2 && i % 5 < 2) px(x + i, Y + y + 1, g); } }
    k = Math.round(sn * 3); if (k) { rect(x + 12, Y + 1 - Math.min(2, k), 2, Math.min(2, k), w); rect(x + 28, Y + 1 - Math.min(2, k), 2, Math.min(2, k), w); hl(x + 11, Y + 1, 2, w); hl(x + 30, Y + 1, 2, w); if (k > 1) hl(x + 13, Y, 16, w); if (k > 2) hl(x + 13, Y + 1, 16, g);
      hl(CX + 3, Y + 8, 5, w); hl(CX + 34, Y + 8, 4, w); if (k > 1) { hl(CX + 3, Y + 7, 4, w); hl(CX + 1, Y + 9, 6, w); hl(CX + 36, Y + 9, 3, w); hl(CX + 35, Y + 7, 2, w); } if (k > 2) { hl(CX + 4, Y + 10, 2, g); px(CX + 2, Y + 10, w); px(CX + 38, Y + 10, g); hl(CX + 13, Y + 14, 14, g); } } }
  if (slu > 0.05) for (i = 1; i < 39; i++) { y = hsh(i * 1.7); if (y > slu) continue; k = slu > 0.6 && hsh(Math.floor(i / 2) * 3.7) > 0.45 ? 2 : 1; if (i > 11 && i < 31) vl(x + i, Y + (i < 13 || i > 29 ? 1 : 0), k, i & 1 ? w : g); if ((i > 2 && i < 38)) px(CX + i, Y + 8, i % 3 ? w : g); if (i > 11 && i < 28) vl(CX + i, Y + 14, k, k > 1 ? g : w); if (S.tp > 0.9 && i > 13 && i < 29 && k > 1) px(x + i, Y - 1, w); if (S.tp > 0.9 && i > 13 && i < 29 && hsh(Math.floor(i / 3) * 5.3) < 0.62 * slu) px(x + i, Y + TOP[i - 13], w); if (i > 0 && i < 8 && slu > 0.4) px(CX + i, Y + (i < 3 ? 10 : 9), i & 1 ? w : g); if (i > 35 && slu > 0.5) px(CX + i, Y + 9, w); }
  if (S.hg > 0.02) for (i = 3; i < 38; i++) { k = Math.round(S.hg * (i > 14 && i < 28 ? 2.4 : 1.9) + S.hg * (n1(i / 2.3, 88) - 0.5) * 2); if (!k) continue; if (i > 6 && i < 11 || i > 31 && i < 35) continue; y = i < 7 || i > 34 ? 8 : i > 14 && i < 22 ? -5 : i > 22 && i < 28 ? -4 : i === 22 ? -2 : i < 13 || i > 29 ? 1 : 0; if (i < 7 || i > 34) k = Math.min(k, 2); for (var j = 0; j < k; j++) px((y === 8 ? CX : x) + i, Y + y - 1 - j, hsh(i * 3.1 + j * 7.7) > 0.25 ? w : g); }
  if (S.fg > 0.03) { rect(CX, Y + 12, 2, 2, mix(R('#ffe08c', 0.2), '#ffe860', S.fg)); glow(CX, Y + 13, 6, '#ffc838', 0.55 * S.fg); }
  if (pr.downpour > 0.1 || pr.storm > 0.1) for (i = 0; i < 4; i++) { /* water runs off the canvas */ y = wrap(t * 1.7 + i * 0.29, 1); if (hsh(i) < pr.downpour + pr.storm * 0.6) vl(x + [30, 12, 31, 11][i], Y - 1 + y * y * 13, 2, mix(SK[2], '#ffffff', 0.5), 0.85); }
}
/* the low yellow fan of the fog lamps, close to the road */
function fogBeam() { var i, h, q, a = S.fg; if (a < 0.03) return; for (i = 1; i < 40; i++) { q = 1 - i / 40; h = 2 + Math.round(i * 0.1); vl(CX - i, 47 + Math.round(i * 0.05), h, '#ffd850', a * 0.62 * q); } }
/* the panes give back sky, horizon and sea sliding by, a dark tree now and then, and a slanting gleam; nothing is seen inside */
function panes() {
  var i, j, r, y, c, u, hx, tr, b = BY, s0 = mix(mix(SK[0], SK[1], 0.6), '#ffffff', 0.16 * D), s1 = mix(SK[2], '#ffffff', 0.2), se = mix(WQ, '#284878', 0.18), s2 = mix(se, SK[2], 0.35), tc = mix(A('#48907c'), se, 0.55), gl = mix(SK[2], '#ffffff', 0.75), w = clamp(pr.rain + pr.downpour + pr.storm + pr.sleet, 0, 1), dr = mix(SK[2], '#ffffff', 0.5), lit = NLIT * (1 - HZ);
  for (j = 3; j < 8; j++) { r = CAR[j]; for (i = 8; i < 36; i++) { if (r.charAt(i) !== 'W') continue; u = i - VS * 0.55; hx = 5.4 - 2.6 * n1(u / 11, 71) * (n1(u / 37, 72) > 0.42 ? 1 : 0.2); tr = j > 3 && Math.abs(wrap(u, 31) - 15) < (j - 2.6) * 0.62; y = j; c = y < hx ? (y < 4 ? s0 : s1) : tr ? tc : y === 7 ? s2 : se; if (tr && y > 3) c = tc; if (lit > 0.3 && y === 6 && hsh(Math.floor(u / 2) * 3.3) > 0.86) c = mix(c, '#ffd070', lit); hx = wrap(i + j + VS * -0.9, 46); if (hx < 2) c = mix(c, gl, 0.8); else if (hx > 4 && hx < 5) c = mix(c, gl, 0.5); px(CX + i, CY + j + b, c); } }
  if (w > 0.1) { for (i = 0; i < 9; i++) { u = wrap(t * 0.7 + i * 0.37, 1); j = 3 + Math.floor(u * 5); y = 13 + ((i * 7) % 18) + Math.round(u * 2); if (CAR[j].charAt(y) === 'W' && hsh(i) < w) px(CX + y, CY + j + b, dr, 0.8); }
    }
  /* the wiper: lies along the screen while it is dry, swings in the wet */ u = 0.5 - 0.5 * Math.cos(S.wp); line(CX + 10, CY + 7 + b, CX + 9 + Math.round(3 * u), CY + (u < 0.05 ? 5 : 4) + b, R('#403850', 0)); }
function wheel(cx, cy) { /* thick tyre, thin white wall, chrome cap with a gleam that goes round */
  var j, i, d, q = VS / 4, T = R('#54486a', 0), w = R('#f4ece4', 0.1), h = R('#a4b0c4', 0.1); for (j = -4; j <= 4; j++) for (i = -4; i <= 4; i++) { d = i * i + j * j; if (d > 18) continue; px(cx + i, cy + j, d > 5 ? T : d > 2 ? w : h); } px(cx + Math.round(1.2 * Math.cos(q)), cy - Math.round(1.2 * Math.sin(q)), R('#ffffff', 0.3)); px(cx + Math.round(3.4 * Math.cos(q + 2)), cy - Math.round(3.4 * Math.sin(q + 2)), R('#8c82a0', 0)); if (sm(cv) > 0.3) hl(cx - 2, cy + 4, 5, A('#f8faff')); }
function beams() { var a = S.hl, i, y, q, cy, hh, c = C('#ffe4a0'), air = 0.1 + 0.34 * clamp(HZ + 0.4 * (pr.rain + pr.downpour + pr.snow + pr.sleet), 0, 1); if (a < 0.03) return; for (i = 1; i < 50; i++) { q = 1 - i / 50; vl(CX - i, 42 + BY - Math.round(i * 0.1), 3 + Math.round(i * 0.2), c, a * air * q * 1.4); } for (i = 0; i < 58; i++) { q = Math.min(1, (i + 2) / 12) * Math.pow(1 - i / 58, 1.1); cy = 48 + Math.min(1.6, i * 0.1); hh = 1 + i * 0.07; for (y = Math.max(45, Math.floor(cy - hh)); y <= Math.min(53, Math.ceil(cy + hh)); y++) px(CX - 1 - i, y, c, a * 0.75 * q * Math.max(0, 1 - Math.abs(y - cy) / (hh + 1))); } }
/* the wet road gives back what stands on it */
function mirror() { var a = clamp(wet * 0.55 + fld * 0.15 + slu * 0.12, 0, 0.62), y, x, p, q, so; if (a < 0.04) return; for (y = 51; y < 54; y++) { so = Math.round(Math.sin(y * 1.9 + t * 1.6) * (0.5 + fld)); for (x = 2; x < 126; x++) { q = ((50 - (y - 50) * 3) * W + x + so) * 3; p = (y * W + x) * 3; fb[p] += (fb[q] - fb[p]) * a; fb[p + 1] += (fb[q + 1] - fb[p + 1]) * a; fb[p + 2] += (fb[q + 2] - fb[p + 2]) * a; } } }
/* water, slush or powder thrown up by the wheels: low torn fans that lean back */
function spray() {
  var a = clamp(S.v / 9, 0, 1) * clamp(wet * 0.55 + fld * 1.1 + slu * 0.8 + sm(cv) * 0.45, 0, 1.3), k, i, h, x, y, c = mix(SK[2], '#ffffff', 0.75), c2 = mix(mix(WQ, SK[2], 0.6), '#ffffff', 0.35); if (a < 0.05) return; for (k = 0; k < 2; k++) { x = CX + (k ? 35 : 11); for (i = 0; i < 13 + 5 * fld; i++) { h = Math.round((1.4 + 4.6 * a * (k ? 1 : 0.7)) * Math.pow(1 - i / (14 + 5 * fld), 0.8) * (0.35 + 1.0 * n1(i / 1.6 - t * 9, k + 51))); if (h < 1) continue; y = 51 - Math.round(i * 0.12); vl(x + i, y - h, h, c2, 0.85); vl(x + i, y - h, 1 + (h > 3 ? 1 : 0), c, 0.95); } } if (fld > 0.2) for (i = 0; i < 16; i++) { h = Math.round(fld * 6 * Math.pow(1 - i / 16, 0.7) * (0.5 + 0.8 * n1(i / 1.8 + t * 7, 57))); if (h > 0) { vl(CX + 5 - i, 51 - h, h, c2, 0.9); px(CX + 5 - i, 51 - h, c); } } }

/* ---------- what falls and flies ---------- */
function inCar(x, y) { return x > CX + 6 && x < CX + 36 && y > CY && y < 50; }
function falling() {
  var i, q, n, x, y, a, c = mix(SK[2], '#ffffff', 0.72), c2 = mix(SK[1], '#ffffff', 0.4), j, sf, v;
  a = pr.rain; for (i = 0; i < 44 * a; i++) { q = t * 1.05 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * 142 - 14 + q * 14; if (!inCar(x, q * 66)) for (j = 0; j < 3; j++) vl(x - j * 0.6, q * 66 - j * 2, 2, i & 1 ? c : c2, 0.6 - j * 0.12); }
  a = pr.storm; for (i = 0; i < 52 * a; i++) { q = t * 1.6 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * 200 - 66 + q * 66; if (!inCar(x, q * 66)) for (j = 0; j < 6; j++) px(x - j * 1.05, q * 66 - j, i & 1 ? c : c2, 0.62 - j * 0.08); }
  a = pr.downpour; for (i = 0; i < 64 * a; i++) { q = t * 1.55 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * W; if (!inCar(x, q * 74 - 4)) vl(x, q * 74 - 10, 9, i & 1 ? c : c2, 0.5); }
  a = Math.max(pr.downpour, pr.rain * 0.4, pr.storm * 0.5); if (a > 0.05) for (i = 0; i < 24 * a; i++) { q = t * 1.3 + hsh(i * 4.3); n = Math.floor(q); q -= n; y = 46 + Math.floor(hsh(i * 7.1 + n * 1.7) * 8); x = Math.floor(hsh(i * 3.3 + n * 2.3) * W); if (inCar(x, y - 2)) { x = CX + 12 + x % 18; y = CY + 1; } if (q < 0.3) vl(x, y - 1, 2, c, 0.8); else hl(x - 1 - Math.round(q * 2), y, 3 + Math.round(q * 4), c, 0.6 * (1 - q)); }
  a = pr.sleet; for (i = 0; i < 46 * a; i++) { q = t * (i & 1 ? 0.85 : 0.5) + hsh(i * 3.7); n = Math.floor(q); q -= n; x = hsh(i * 5.9 + n * 1.3) * 148 - 22 + q * 22; y = q * 62; if (inCar(x, y)) continue; if (i & 1) { vl(x, y, 2, c, 0.7); px(x - 1, y - 1, c, 0.5); } else rect(x, y, 2, 2, '#f4f8ff', 0.9); }
  a = pr.snow; for (i = 0; i < 62 * a; i++) { q = hsh(i * 3.9) + t * (0.1 + 0.07 * hsh(i * 2)); n = Math.floor(q); q -= n; x = wrap(hsh(i * 9.7 + n) * W + Math.sin(t * 0.7 + i) * 3 + q * 20 + S.T * 0.25, W); y = Math.round(q * (i % 4 ? 63 : 48)); if (!inCar(x, y)) rect(Math.round(x), y, i % 3 ? 1 : 2, i % 3 ? 1 : 2, '#ffffff'); }
  a = pr.hail; for (i = 0; i < 46 * a; i++) { q = t * 0.72 + hsh(i * 4.7); n = Math.floor(q); q = (q - n) / 0.72; x = hsh(i * 7.3 + n * 2.1) * W; v = hsh(i + n * 5) - 0.5; sf = x > CX + 14 && x < CX + 28 ? CY - 7 : x > CX + 11 && x < CX + 31 ? CY - 1 : 46 + Math.floor(hsh(i * 3 + n) * 8); if (q < 0.4) y = sf - (0.4 - q) * 130; else if (q < 0.85) { j = (q - 0.4) / 0.45; y = sf - Math.sin(j * PI) * 9; x += v * 16 * j; } else { j = (q - 0.85) / 0.54; y = sf - Math.max(0, Math.sin(j * 2 * PI)) * 3; x += v * (16 + 8 * j); } if (!inCar(x, y)) rect(Math.round(x), Math.round(y), 2, 2, '#ffffff'); }
}
/* dry wind: petals off the pink bushes and pine needles race over the road in gusts */
function petals(a) { var i, q, x, y, g; for (i = 0; i < 26; i++) { q = t * (0.34 + 0.16 * hsh(i * 2.7)) + hsh(i * 5.1); q -= Math.floor(q); x = q * 170 - 20; g = gust(x); if (hsh(i * 3.3) > a * (0.3 + g)) continue; y = 14 + 34 * hsh(i * 8.7) + 7 * Math.sin(q * 9 + i) - 6 * g; if (inCar(x, y)) continue; rect(Math.round(x), Math.round(y), 2, 1, i % 3 ? A('#f884ac') : A('#ffe08c')); } }
function cloudShade(a) { var q = Math.round(150 - S.cs), i, d, y; for (i = 0; i < 84; i++) { d = a * sm(Math.min(i, 83 - i) / 12); for (y = 0; y < 3; y++) vl(q + i - y * 9, [HZN + 1, 38, 50][y], [11, 12, 14][y], '#284c8c', 0.33 * d); } }

/* ---------- which way the day goes ---------- */
/* does the sea come right up to the road wall at road place o? */
function nearSea(o, v) { var i, n = 0, x = o - Math.round(v); for (i = -12; i < 13; i += 3) { var g = got(L2, x + i + Math.round(v * 0.6), 42); if (g && g !== 24 && g !== 25) n++; } return n < 4; }
/* the thundercloud stands in the widest piece of open sky at the viewpoint the car will reach */
function openSky(v) { var q, x, i, y, n, b = 1e9, r = 20; for (x = 8; x < 82; x += 2) { n = Math.abs(x - 22) * 0.4; for (i = 0; i < 44; i += 2) for (y = 4; y < 27; y += 2) { q = y < 21 ? 3 : 0.5; if (got(L0, x + i + Math.round(v * 0.1), y)) n += q * 0.6; if (got(L1, x + i + Math.round(v * 0.3), y) || got(L2, x + i + Math.round(v * 0.6), y)) n += q; } if (n < b) { b = n; r = x; } } return b > 25 ? -1 : r; }
/* two weathers make the car draw in and wait: hail at the next viewpoint, dry thunder at the next one with open sky */
function aim(pg, first) {
  var d, j, k = pg === 'lightning' ? 2 : pg === 'hail' ? 1 : 0; if (!k) { S.hk = 0; return SC[pg].v; }
  if (S.hk !== k) { S.hk = k; d = first ? 0 : wrap(S.V, 600); if (!first) { if (S.v < 0.05 && (d < 0.5 || d > 599.5)) d = 0; else if (d < S.v * S.v / 34 + 3) d += 600; } if (k === 2) for (j = 0; j < 4 && !first && openSky(wrap(S.V - d, 6000)) < 0; j++) d += 600; S.left = d; S.stop = wrap(S.V - d, 6000); if (k === 2 && (first || w1.lightning < 0.08)) S.tx = Math.max(6, openSky(S.stop)); }
  return S.left > 0.02 ? Math.max(0.5, Math.min(30, Math.sqrt(34 * S.left) + 1)) : 0;
}
W3.add({ id: 'coastroad', name: 'Coast Road', how: 'A small coral and cream car of the fifties follows a cliff road above the sea, sky and water sliding over its windows, past capes, needles, a rock gate, a white town and a lighthouse, through a rock tunnel and over two bridges: glitter and whitecaps, banks of fog, waterfalls and a flooded road, tracks in the snow, a glowing thunderhead, and surf that bursts over the wall in the storm',
  ev: [{ id: 'dolphins', mean: 700, dur: 9, ok: function (q) { return q.day && !q.storm && !q.rain; }, draw: function (e) { var i, j, p, u, v, x0; for (i = 0; i < 3; i++) { p = (e.p * 3 + i * 0.22) % 1; if (p > 0.5) continue; u = p / 0.5; x0 = 8 + i * 13 + Math.floor(e.p * 3 + i * 0.22) * 4; for (j = 0; j < 9; j++) { v = u - j * 0.045; if (v > 0 && v < 1) er(Math.round(x0 + v * 15), Math.round(39 - Math.sin(v * PI) * (6 + i)), 2, j > 1 && j < 6 ? 2 : 1, '#406c98', 1); } } } },
    { id: 'meteor', mean: 900, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var a = env(e.p, 0.15, 0.6), i; for (i = 0; i < 12; i++) ep(66 + e.p * 40 - i, 4 + e.p * 8 - i * 0.2, i < 2 ? '#ffffff' : '#b8c8ff', a * (1 - i / 12)); } }],
  draw: function (c, o) { var pg = o.page || (o.wx === 'clear' ? (o.wind > 20 ? 'windy' : 'clear') : o.wx); if (!SC[pg]) pg = 'clear'; t = c.t; dt = Math.min(0.1, c.dt || 0); var first = !c.st.jcr3, hr = HOUR[o.tod] || 0; if (!L0) build(); if (first) c.st.jcr3 = fresh(pg, hr); S = c.st.jcr3; weather(pg, hr, first); drive(pg, hr, first); traffic(pg, hr, first); paint(); }
});
function fresh(pg, hr) {
  var s = { w: {}, pr: {}, h: [0, 0, 0], pg: pg, tw: 99, V: OPEN[pg][hr] + 3e6 + 1e-3, T: 1e-9, v: SC[pg].v + 1e-9, left: 1e-9, stop: 0, hk: 0, tx: 20, hl: 1e-9, br: 1e-9, cl: 1e-9, m: {}, rb: 0, sh: 1e-9, rw: 0, rt: 0, fq: 2.5, fa: 1e-9, fn: 0, cs: 60, bo: [22.01, -39.99], gu: [0.01, 0.01, 0.01], gh: -80.01, sl: pg === 'lightning' ? [14.01, 52.01, -14.01] : [140.01, 140.01, 140.01], bu: [], bt: 1e-9, bk: 0, cv: 0, slu: 0, fld: 0, wet: 0, ha: 0, td: 0, fa2: 0, tp: 0, fp: 0, st: 0, hg: 0, fg: 0, wp: 1e-9 }, i, n;
  for (i = 0; i < 12; i++) s.w[PN[i]] = s.pr[PN[i]] = PN[i] === pg ? 1 : 0; s.h[hr] = 1; for (n in CLOUD) s.m[n] = n.replace('2', '') === pg ? CLOUD[n].x : 132; for (i = 0; i < 3; i++) s.bu.push({ a: 9.01, x: 0.01, h: 20.01, n: i, far: 0 }); if (pg === 'lightning' || pg === 'hail') s.v = 0; if (pg === 'fog') s.gh = 6.01; if (/cloudy|rain|downpour|sleet|snow|lightning/.test(pg) || (pg === 'clear' && hr === 2)) s.bo = [-60, 30.01]; if (/storm|hail|fog/.test(pg)) s.bo = [-60, -60]; for (i = 0; i < 3; i++) s.gu[i] = hr === 0 && /clear|windy|partly|cloudy/.test(pg) ? GUL[i][0] : -30 - i * 7; return s;
}
function go(k, to, up, dn, dly, first) { if (first) S[k] = to; else if (S[k] < to) { if (S.tw > dly) S[k] = Math.min(to, S[k] + dt / up); } else S[k] = Math.max(to, S[k] - dt / dn); return S[k]; }
function weather(pg, hr, first) {
  var i, n, q, sum = 1e-9, f; if (S.pg !== pg) { if ((S.pg === 'rain' || S.pg === 'downpour') && S.tw > 6 && (pg === 'clear' || pg === 'partly')) { S.rw = 1; S.rt = 0; } else if (pg !== 'clear' && pg !== 'partly') S.rw = 0; S.pg = pg; S.tw = 0; } S.tw += dt; w1 = S.w; pr = S.pr; q = dt / 10;
  for (i = 0; i < 12; i++) { n = PN[i]; w1[n] = n === pg ? Math.min(1, w1[n] + q) : Math.max(0, w1[n] - q); sum += w1[n]; pr[n] = n === pg ? (S.tw > 3.2 ? Math.min(1, pr[n] + dt / 8) : pr[n]) : Math.max(0, pr[n] - dt / 6); } for (i = 0; i < 12; i++) w1[PN[i]] /= sum;
  for (i = 0; i < 3; i++) S.h[i] = clamp(S.h[i] + (i === hr ? dt : -dt) / 9, 0, 1); q = S.h[0] + S.h[1] + S.h[2]; D = sm(S.h[0] / q); U = sm(S.h[1] / q); N = sm(S.h[2] / q); q = D + U + N; D /= q; U /= q; N /= q;
  cv = go('cv', pg === 'snow' ? 1 : 0, 14, 13, 5, first); slu = go('slu', pg === 'sleet' ? 1 : 0, 12, 12, 5, first); fld = go('fld', pg === 'downpour' ? 1 : pg === 'storm' ? 0.12 : 0, 14, 13, 4, first); wet = go('wet', { rain: 1, downpour: 1, storm: 1, sleet: 0.6, hail: 0.25 }[pg] || 0, 10, 15, 4, first); go('ha', pg === 'hail' ? 1 : 0, 10, 12, 5, first); go('td', pg === 'cloudy' ? 1 : 0, 14, 12, 3, first); go('fa2', pg === 'downpour' ? 1 : pg === 'rain' ? 0.45 : 0, 12, 12, 5, first);
  go('tp', /rain|downpour|sleet|storm/.test(pg) ? 1 : 0, 6, 9, 3.5, first); go('fp', pg === 'storm' ? 1 : 0, 6, 4, 9, first); go('st', pg === 'windy' ? 1 : 0, 6, 5, 3, first); go('hg', pg === 'hail' ? 1 : 0, 26, 11, 6, first); go('fg', pg === 'fog' ? 1 : 0, 3, 3, 4, first);
  /* wiper: keeps its phase, and always finishes its last sweep */ q = clamp(pr.rain + pr.downpour + pr.storm + pr.sleet, 0, 1); if (q > 0.1) S.wp = (S.wp + dt * (2.6 + 0.8 * q + 2 * pr.downpour)) % TAU; else if (S.wp > 0) S.wp = S.wp + dt * 2.6 >= TAU ? 0 : S.wp > 0.01 ? S.wp + dt * 2.6 : 0;
  WD = mixw(function (e) { return e.w; }); chop = clamp((WD - 0.38) * 1.45, 0, 1); HZ = mixw(function (e) { return e.z; }); SUN = mixw(function (e) { return e.u; }); MOON = mixw(function (e) { return e.m; });
  SK = [0, 1, 2].map(function (m) { return mixc(function (e) { return [e.s[0][m], e.s[1][m], e.s[2][m]]; }); }); WQ = mixc(function (e) { return e.q; }); AMB = mixc(function (e) { return e.a; }); DAMB = mixc(function (e) { return e.r; }); LMP = 0; for (i = 0; i < 12; i++) { q = SC[PN[i]].l; LMP += w1[PN[i]] * (q[0] * D + q[1] * U + q[2] * N); }
  NLIT = clamp(U * 0.9 + N * 0.9 + D * (w1.storm + w1.rain + w1.downpour + w1.fog + w1.sleet) * 0.7, 0, 1); BEAM = clamp(N * 0.42 + U * 0.3 + D * (w1.fog * 0.75 + w1.storm * 0.4 + w1.downpour * 0.25) + w1.fog * 0.25 * (U + N), 0, 0.8);
  HZC = mix(SK[1], SK[2], 0.55); LC = {}; RC = {}; RIM = N > 0.5 ? C('#d0e0ff') : mix(SK[2], '#fff0b8', 0.4); RIA = Math.max(U * SUN * 0.9, N * MOON * 0.6);
  if (pg === 'storm' || pg === 'lightning') { S.fq -= dt; if (S.fq <= 0) { S.fn++; S.fq = 5.1 + hsh(S.fn * 7) * 2; S.fa = 0.95; } } S.fa = Math.max(0, S.fa - dt); q = S.fa > 0.6 ? (0.95 - S.fa) / 0.35 : S.fa / 0.6; fl = sm(q) * (w1.storm * 0.35); var sf = S.sfr || (S.sfr = STORMF.make({ id: 'coastroad', x0: 0, x1: 128, y1: 27, top: 2, base: 19, ground: 26, free: [S.tx, S.tx + 50], light: -1, from: -1, size: 'small', designs: 'AB', haze: 0.35, tint: 0.4 })); if (!sf.on) sf.free = [S.tx, S.tx + 50]; STORMF.step(sf, w1.lightning, t); fl = Math.max(fl, sf.flash); if (fl > 0.02) { SK[2] = mix(SK[2], '#fff8f0', fl * 0.4); SK[1] = mix(SK[1], '#e8e4ff', fl * 0.14); }
  if (w1.lightning > 0.1) RIA = Math.max(RIA, w1.lightning * (0.35 * (U + N) + 0.6 * fl));
  S.rt += dt; q = S.rw && S.rt > 8 && S.rt < 85 && hr === 0; S.rb = clamp(S.rb + (q ? dt / 7 : -dt / 10), 0, 1);
  /* the sun keeps behind the viewer until the bow has gone, then comes back slowly from above */
  q = S.rw && S.rt < 96 && hr === 0; S.sh = clamp(S.sh + (q ? dt / 1.5 : S.rb > 0 ? 0 : -dt / 14), 0, 1);
}
function drive(pg, hr, first) {
  var q = aim(pg, first), n = S.v, a; S.v += clamp(q - S.v, -(S.hk ? 20 : 6) * dt, (S.hk ? 14 : 5) * dt); if (S.v < 0.02 && q === 0) S.v = 0; a = S.v * dt; if (S.hk && !first) { a = Math.min(a, S.left); S.left -= a; if (S.left <= 0.02) { a += S.left; S.left = 0; S.v = 0; } }
  S.br = clamp(S.br + (S.v < n - 0.01 ? dt * 4 : -dt * 4), 0, 1); S.V = wrap(S.V - a, 6e6); S.T += a; if (S.T > 244800) S.T -= 244800; VS = S.V; V = Math.round(VS); S.cl += dt * (0.5 + WD * 3); a = wrap(V + CX - TUN.o, 1200); q = (LMP > 0.35 && !(S.hk === 2 && S.v === 0)) || (a < 100 || a > 1165); S.hl = first ? (q ? 1 : 0) : clamp(S.hl + (q ? dt : -dt) / 0.7, 0, 1);
  BY = S.v > 0.5 && (n1(VS / 7, 3) > 0.8 || (slu > 0.5 && n1(VS / 3, 8) > 0.6)) ? -1 : 0; LN = 0;
  /* gusts lean it over, the storm rocks it */ if (w1.windy > 0.4 && gust(90) > 0.55) LN = 1; if (w1.storm > 0.5) { q = Math.sin(t * 3.1) + 0.6 * Math.sin(t * 1.9); BY = q > 0.75 ? -1 : 0; LN = Math.sin(t * 3.1 - 1.3) + 0.6 * Math.sin(t * 1.9 - 1) > 0.6 ? 1 : 0; }
}
function traffic(pg, hr, first) {
  var n, q, a, i; for (n in CLOUD) { q = S.m[n]; if (n.replace('2', '') === pg) { if (q > 131) q = S.m[n] = -72; S.m[n] = q + clamp(CLOUD[n].x - q, -14 * dt, 14 * dt); } else if (q < 131) S.m[n] = q + 13 * dt; }
  q = S.bo; a = (pg === 'clear' && hr < 2) || pg === 'partly' || pg === 'windy'; q[0] += (a ? clamp((22 + 14 * Math.sin(t * 0.05)) - q[0], -5, 7) : q[0] > -40 ? -11 : 0) * dt; a = /cloudy|rain|downpour|sleet|snow|lightning/.test(pg) || (pg === 'clear' && hr === 2); q[1] += (a ? clamp((28 + 16 * Math.sin(t * 0.06 + 2)) - q[1], -5, 6) : q[1] > -40 ? -10 : 0) * dt; if (q[0] < -40) q[0] = -40; if (q[1] < -40) q[1] = -40;
  a = (pg === 'clear' || pg === 'windy' || pg === 'partly' || pg === 'cloudy') && hr === 0; for (i = 0; i < 3; i++) { q = a ? GUL[i][0] : -30 - i * 7; S.gu[i] += clamp(q - S.gu[i], -13, 13) * dt; }
  for (i = 0; i < 3; i++) if (S.sl[i] < 135) S.sl[i] += (2.5 + i * 0.5) * dt; else if (pg === 'lightning' && S.tw > 4 + i * 6) S.sl[i] = -10 - i * 9;
  if (pg === 'fog') { if (first || S.tw > 5) S.gh += 2.6 * dt; if (S.gh > 132) S.gh = -62; } else if (S.gh > -61 && S.gh < 132) S.gh += 12 * dt; else S.gh = -62;
  if (w1.storm > 0.35) { S.bt -= dt; if (S.bt <= 0) { S.bt = 2.1 + hsh(Math.floor(t * 3)) * 1.2; for (i = 0; i < 3; i++) if (S.bu[i].a > 2.3) { q = S.bu[i]; q.a = -1.4; q.n = Math.floor(t * 11) % 97; S.bk = (S.bk + 1) % 3; q.x = S.V + [16, 52, 34][S.bk] - 14 + hsh(q.n) * 3; q.h = 26 + hsh(q.n * 3) * 9; q.far = nearSea(Math.round(q.x), S.V) ? 0 : 1; break; } } } for (i = 0; i < 3; i++) S.bu[i].a += dt;
  S.cs = wrap(S.cs + 11 * dt, 300);
}
function paint() {
  var i, P0, P1, P2, P3, f = w1.fog, st = clamp(w1.storm * 1.2, 0, 1); P0 = tones(0, 0.85); P1 = tones(1, 0.45); P2 = tones(2, 0.2); P3 = tones(3, 0);
  sky(); rainbow(); blit(L0, Math.round(VS * 0.1), P0); train(); sea(); if (S.gh > -61) ship(); if (S.sl[0] < 134 || S.sl[1] < 134 || S.sl[2] < 134 || w1.lightning > 0.3) fleet(); boats(); bank(33, 5, 0.15, 3, 0.5 * f); blit(L1, Math.round(VS * 0.3), P1); falls(1); lighthouse(); feet(); bank(42, 7, 0.4, 7, 0.55 * f); gulls();
  for (i = 0; i < 3; i++) if (S.bu[i].far && S.bu[i].a < 2.3) burst(S.bu[i], st, 6); blit(L2, Math.round(VS * 0.6), P2); falls(2); smoke(); bank(46, 5, 0.8, 11, 0.5 * f); for (i = 0; i < 3; i++) if (!S.bu[i].far && S.bu[i].a < 2.3) burst(S.bu[i], st, 0); trees(); blit(L3, V, P3); road(); for (i = 0; i < 3; i++) if (!S.bu[i].far && S.bu[i].a < 2.3) overrun(S.bu[i], st); blit(L4, V, P3); inlet(); tunnelShade(); beams(); fogBeam(); car(); mirror(); spray(); tunnel(P3); blit(L6, Math.round(VS * 1.6), P3); if (w1.windy > 0.05) petals(w1.windy); falling(); if (w1.partly * D > 0.05) cloudShade(w1.partly * D);
}
})(Math);
