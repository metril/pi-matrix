/* Desert Caravan: a loose string of six big two-humped camels and a calf walks by itself through a high cold desert (cold enough for snow), roped nose to saddle.
   The string is longer than the picture: the eye drifts slowly from the leader to the last camel and back, so the land always slides by in layers, on the march and at rest.
   Camels, first to last: A tawny leader, teal rug, great bell - B tall white mother with chests - K her fuzzy calf - C short chestnut with a flopped hump, green sacks, copper pots -
   F long-legged cream youngster with jars in baskets - E shaggy dark one with rolled carpets - G old red-gold one with a grey muzzle, felt rolls and water skins.
   Land, far to near: snow range and flat-topped mountains, two chains of dunes, great dune / mushroom rocks / arch / ruined fort / pool under golden poplars, the ground with a dry river bed.
   clear march, mirage | march in long shadows | rest under the stars      partly cloud shadows | copper clouds | by lantern
   windy sand smoke, tumbleweed | same against the light | swinging lanterns  cloudy grazing | lie and chew | some asleep
   fog waist-deep ground mist | gold mist | lanterns in mist               rain march, flowers open | lie in the rain | lanterns on wet ground
   downpour wading the flooded river bed x3                               hail stand, heads low | march | lie
   sleet the chestnut has sat down | march | lie steaming                   snow march | march | asleep in the snow
   lightning stand and look | same | lie and look                           storm all lie with necks low, sand banks up on them */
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
function poly(p, x) { if (x <= p[0][0]) return p[0][1]; for (var i = 1; i < p.length; i++) if (x <= p[i][0]) return lerp(p[i - 1][1], p[i][1], (x - p[i - 1][0]) / (p[i][0] - p[i - 1][0])); return p[p.length - 1][1]; }
function wrap(v, n) { return ((v % n) + n) % n; }
function ease(a, b, m) { return a < b ? Math.min(b, a + m) : Math.max(b, a - m); }
var HOUR = { day: 0, dusk: 1, night: 2 }, SUX = 46, SUY = 23, MOX = 86, MOY = 7;
/* s sky top, middle, horizon by day, dusk, night; a light on the land; r light on the cast; z haze; u sun; m moon; w wind; v pace */
var SC = {
  clear: { s: [['#2c90e0', '#7cc8f4', '#e4f4ec'], ['#3c4c9c', '#e88c80', '#ffd884'], ['#141c5c', '#2c4898', '#7ca4dc']], a: ['#ffffff', '#e89c84', '#6078c4'], r: ['#ffffff', '#e0a894', '#8c90c8'], z: 0.05, u: 1, m: 1, w: 0.1, v: 10.5 },
  partly: { s: [['#1c78d8', '#5cb4f0', '#cce8f8'], ['#1c7c94', '#90c8b0', '#ffb860'], ['#10385c', '#2c6488', '#7cb4c8']], a: ['#fffaf0', '#d4a0a4', '#5488a8'], r: ['#fffcf4', '#dcb4a4', '#94a4c4'], z: 0.04, u: 0.95, m: 0.9, w: 0.22, v: 11 },
  windy: { s: [['#1470dc', '#54b4f4', '#fce8b8'], ['#8c4870', '#f09050', '#ffe484'], ['#201c60', '#4850a4', '#b0b0e8']], a: ['#fff8dc', '#f09464', '#7070c0'], r: ['#fffcec', '#e4a880', '#8484c8'], z: 0.12, u: 1, m: 1, w: 1, v: 11 },
  cloudy: { s: [['#a4b4c4', '#c8d2d8', '#ece8dc'], ['#465270', '#8c8c9c', '#ffd0a4'], ['#242e44', '#546880', '#b0c4cc']], a: ['#dcdce0', '#ac9cac', '#8090ac'], r: ['#e6e4e4', '#b8a4a0', '#a09cb0'], z: 0.06, u: 0, m: 0, w: 0.1, v: 9.5 },
  fog: { s: [['#ccd4dc', '#dce2e6', '#eeeeea'], ['#c89c90', '#e4bc9c', '#fce0b0'], ['#3c5870', '#5c8494', '#94b8b8']], a: ['#e4e4e8', '#c89c8c', '#64889c'], r: ['#e4e4e6', '#c8a090', '#7898a4'], z: 0.8, u: 0.12, m: 0.2, w: 0.02, v: 7 },
  rain: { s: [['#7088b0', '#94aac4', '#c4d2dc'], ['#30446c', '#5c7494', '#b4a4b0'], ['#182c5c', '#305084', '#6c8cb8']], a: ['#b4bcd0', '#7c84a4', '#5874a8'], r: ['#d0d2de', '#a4a4b8', '#8890b4'], z: 0.22, u: 0, m: 0, w: 0.2, v: 9.5 },
  downpour: { s: [['#7c9c98', '#a0b8ac', '#d4dcc4'], ['#345450', '#688c7c', '#d0bc88'], ['#183c40', '#34686c', '#78a89c']], a: ['#b0c4c4', '#889c98', '#548488'], r: ['#c8d4c8', '#a4ac94', '#749894'], z: 0.26, u: 0, m: 0, w: 0.08, v: 9 },
  hail: { s: [['#4484c4', '#98d0f0', '#f8fcf0'], ['#24507c', '#8cb4b4', '#ffe49c'], ['#14345c', '#3c7ca8', '#9cd4e0']], a: ['#ecf4fc', '#b4a49c', '#689cc0'], r: ['#f0f6fc', '#ccb4a0', '#94a4c8'], z: 0, u: 0.8, m: 0.7, w: 0.25, v: 9.5 },
  sleet: { s: [['#8c94a0', '#acb2b8', '#dcd6cc'], ['#484660', '#908498', '#f0d0b8'], ['#2c3444', '#525e6c', '#909ca8']], a: ['#bcc4d8', '#b0a4b8', '#7084b0'], r: ['#d0d4de', '#c4b0b8', '#9c9cb4'], z: 0.2, u: 0, m: 0, w: 0.3, v: 7.5 },
  snow: { s: [['#b0c4e8', '#d4e0f4', '#fcf2e8'], ['#2c549c', '#88a4dc', '#ffdcc8'], ['#20387c', '#4c6cb4', '#a0bcec']], a: ['#f0f2fc', '#bcc0f0', '#7090d0'], r: ['#ecf0f8', '#bcb4cc', '#8498c4'], z: 0.12, u: 0, m: 0, w: 0.06, v: 8.5 },
  lightning: { s: [['#4470e0', '#90c4fc', '#fcfcf0'], ['#6c2c50', '#dc6c58', '#ffcc80'], ['#1c1448', '#7460b4', '#fce0f0']], a: ['#f4ecf8', '#c88078', '#7c74bc'], r: ['#f8f4fc', '#dca89c', '#b4a8dc'], z: 0, u: 0.1, m: 0, w: 0, v: 9 },
  storm: { s: [['#c08c90', '#f0b898', '#fff0b0'], ['#7c3868', '#dc7068', '#ffd880'], ['#342c60', '#8474ac', '#f0c8bc']], a: ['#ecc4b0', '#d08c88', '#8878b0'], r: ['#e8d0c4', '#d0a098', '#988cb4'], z: 0.2, u: 0, m: 0, w: 1.3, v: 9 }
};
var PN = Object.keys(SC);
/* what the string does by day, dusk, night: m walk, stand, graze, sit; hd heads (else each its own); lie who lies in a standing rest; l lanterns; p where the eye starts along the string (0 leader .. 0.5 last); o place in view at the start, and its x */
var CAST = {
  clear: [{ m: 'walk', p: 0.02, o: ['dune', 66] }, { m: 'walk', p: 0.2, o: ['pool', 74] }, { m: 'sit', l: 1, p: 0.06, o: ['dune', 34] }],
  partly: [{ m: 'walk', p: 0.3, o: ['arch', 40] }, { m: 'walk', p: 0.46, o: ['fort', 72] }, { m: 'walk', l: 1, p: 0.12, o: ['rocks', 58] }],
  windy: [{ m: 'walk', p: 0.12, o: ['dune', 78] }, { m: 'walk', p: 0.36, o: ['rocks', 34] }, { m: 'walk', l: 1, p: 0.25, o: ['dune', 40] }],
  cloudy: [{ m: 'graze', p: 0.22, o: ['fort', 80] }, { m: 'sit', l: 1, p: 0.4, o: ['arch', 84] }, { m: 'stand', lie: [1, 0, 1, 1, 0, 1], hd: ['s', 'w', 's', 'w', 'l', 's'], l: 1, p: 0.1, o: ['pool', 88] }],
  fog: [{ m: 'walk', p: 0.42, o: ['arch', 92] }, { m: 'walk', p: 0.02, o: ['rocks', 60] }, { m: 'walk', l: 1, p: 0.3, o: ['fort', 90] }],
  rain: [{ m: 'walk', p: 0.24, o: ['pool', 96] }, { m: 'sit', l: 1, p: 0.1, o: ['fort', 40] }, { m: 'walk', l: 1, p: 0.42, o: ['arch', 80] }],
  downpour: [{ m: 'walk', p: 0.05, o: ['arch', 58] }, { m: 'walk', l: 1, p: 0.28, o: ['fort', 70] }, { m: 'walk', l: 1, p: 0.46, o: ['rocks', 70] }],
  hail: [{ m: 'stand', hd: ['x', 'x', 'x', 'x', 'x', 'x'], p: 0.14, o: ['pool', 64] }, { m: 'walk', p: 0.04, o: ['arch', 100] }, { m: 'sit', hd: ['x', 'l', 'x', 's', 'x', 'x'], l: 1, p: 0.34, o: ['rocks', 84] }],
  sleet: [{ m: 'stand', lie: [0, 0, 1, 0, 0, 0], hd: ['w', 'l', 'u', 'w', 'l', 'l'], p: 0.24, o: ['rocks', 44] }, { m: 'walk', l: 1, p: 0.44, o: ['pool', 60] }, { m: 'sit', hd: ['l', 'x', 's', 'l', 's', 'x'], l: 1, p: 0.02, o: ['fort', 74] }],
  snow: [{ m: 'walk', p: 0.44, o: ['fort', 88] }, { m: 'walk', p: 0.02, o: ['pool', 40] }, { m: 'sit', hd: ['s', 'l', 's', 's', 's', 's'], l: 1, p: 0.24, o: ['arch', 70] }],
  lightning: [{ m: 'stand', hd: ['u', 'u', 'u', 'u', 'u', 'w'], p: 0.0, o: ['rocks', 112] }, { m: 'stand', hd: ['u', 'u', 'w', 'u', 'u', 'u'], p: 0.4, o: ['dune', 112] }, { m: 'sit', hd: ['u', 'u', 'u', 'u', 'u', 'w'], l: 1, p: 0.2, o: ['pool', 112] }],
  storm: [{ m: 'sit', hd: ['s', 's', 's', 's', 's', 's'], p: 0.05, o: ['arch', 76] }, { m: 'sit', hd: ['s', 's', 's', 's', 's', 's'], p: 0.3, o: ['fort', 60] }, { m: 'sit', hd: ['s', 's', 's', 's', 's', 's'], l: 1, p: 0.45, o: ['dune', 60] }]
};
var HOLD = ['w', 'u', 'l', 'w', 'w', 'l'];
var D, U, N, S, t, dt, w1, pr, SK, AMB, DAMB, HZ, HZC, SUN, MOON, WD, LC, RC, RIM, RIA, cv, slu, fld, wet, fl, TOPL, BED0, BED1, CX, DRY;
function mixw(f) { var r = 0, i, v; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) r += f(SC[PN[i]]) * v; return r; }
function mixc(f) { var r = 0, g = 0, b = 0, i, j, v, e, q, hw = [D, U, N]; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) { e = f(SC[PN[i]]); for (j = 0; j < 3; j++) if ((q = hw[j] * v)) { var c = C(e[j]); r += c[0] * q; g += c[1] * q; b += c[2] * q; } } return [r, g, b]; }
/* land: light of the hour, then haze by distance (z 0 near, 1 far) */
function A(col, z) { var k = z || 0, m = LC[k] || (LC[k] = {}), e = m[col]; if (e) return e; e = C(col); return (m[col] = mix([e[0] * AMB[0] / 255, e[1] * AMB[1] / 255, e[2] * AMB[2] / 255], HZC, clamp(HZ * (0.45 + 0.55 * k) + k * 0.3, 0, 0.95))); }
/* cast: light of the hour plus lamp or fire light L (0-1), a little haze */
function R(col, L) { var k = L ? Math.round(clamp(L, 0, 1) * 8) : 0, m = RC[k] || (RC[k] = {}), e = m[col]; if (e) return e; e = C(col); var l = k / 8, h = HZ * 0.22; return (m[col] = mix([Math.min(255, e[0] * (DAMB[0] / 255 + 0.5 * l)), Math.min(255, e[1] * (DAMB[1] / 255 + 0.32 * l)), Math.min(255, e[2] * (DAMB[2] / 255 + 0.08 * l))], HZC, h)); }

/* ---------- sky ---------- */
/* fair-weather clouds: flat foot, stepped tops, four calm tones; map made once */
var CLOUD = {
  partly: { x: 66, w: 58, h: 15, sd: 4, t: [[0, 13], [4, 10], [8, 6], [13, 5], [16, 1], [25, 0], [30, 2], [33, 6], [41, 5], [46, 7], [51, 11], [57, 14]] },
  partly2: { x: 4, w: 40, h: 8, sd: 7, t: [[0, 7], [6, 4], [12, 1], [20, 0], [25, 3], [33, 4], [39, 7]] },
  windy: { x: 12, w: 62, h: 9, sd: 11, t: [[0, 8], [14, 6], [22, 2], [31, 0], [37, 3], [46, 3], [52, 6], [61, 8]], y: 12 },
  windy2: { x: 92, w: 44, h: 7, sd: 14, t: [[0, 6], [10, 4], [17, 1], [27, 0], [34, 3], [43, 6]], y: 3 }
}, CIDS = Object.keys(CLOUD); CLOUD.partly.y = 2; CLOUD.partly2.y = 15;
function growCloud(m) {
  var x, y, d, v, T = [], o = new Uint8Array(m.w * m.h); for (x = 0; x < m.w; x++) T[x] = Math.round(poly(m.t, x) + 1.7 * (n1(x / 3.1, m.sd) - 0.5));
  function inn(x, y) { return x >= 0 && x < m.w && y < m.h && y >= T[Math.round(x)]; }
  for (x = 0; x < m.w; x++) for (y = Math.max(0, T[x]); y < m.h; y++) { if (y === m.h - 1 && (x < 3 || x > m.w - 4 || n1(x / 5, m.sd + 5) < 0.3)) continue; for (d = 1; d < 12; d++) if (!inn(x + d * 0.5, y - d)) break; v = d + 2.4 * (n1(x / 5.5 + y * 0.3, m.sd + 2) - 0.5); o[y * m.w + x] = y >= m.h - 2 ? 4 : v < 3.6 ? 1 : v < 6 ? 2 : 3; } return o;
}
function clouds() {
  var i, n, m, X, x, y, v, p, c, T = [0, mix(mix(C('#ffffff'), mix(SK[1], '#c47880', 0.72), U), mix(SK[2], '#ffffff', 0.4), N), mix(mix(C('#e4eefa'), mix(SK[1], '#f08c78', 0.72), U), mix(SK[2], SK[1], 0.35), N), mix(mix(C('#c4d6f0'), mix(SK[2], '#ff9458', 0.45), U), mix(SK[1], SK[0], 0.25), N), mix(mix(C('#a4bce4'), mix(SK[2], '#fff0b0', 0.35), U), mix(SK[0], SK[1], 0.4), N)];
  for (n = 0; n < 4; n++) { m = CLOUD[CIDS[n]]; X = Math.round(S.m[CIDS[n]] + Math.sin(t * 0.05 + m.x) * 3); if (X >= W || X < -m.w) continue; if (!m.d) m.d = growCloud(m); for (y = 0; y < m.h; y++) for (x = Math.max(0, -X), i = Math.min(m.w, W - X); x < i; x++) if ((v = m.d[y * m.w + x])) { c = T[v]; p = ((m.y + y) * W + X + x) * 3; fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; } }
}
var EDGEP = { cloudy: [[0, 12], [34, 15], [62, 11], [90, 14], [128, 9]], rain: [[0, 20], [30, 17], [66, 21], [100, 17], [128, 20]], downpour: [[0, 23], [44, 25], [84, 22], [128, 25]], hail: [[0, -9], [66, -7], [84, 0], [96, 3], [106, 8], [116, 10], [128, 14]], sleet: [[0, 17], [36, 20], [70, 16], [128, 20]], snow: [[0, 17], [44, 14], [90, 17], [128, 14]] };
function sheet(n, a, c, c2, amp) { var p = EDGEP[n], x, y, u; if (a < 0.02) return; for (x = 0; x < W; x++) { y = Math.round(poly(p, x) + amp * (n1((x + S.cl * 1.6) / 17, 31) - 0.5) + amp * 0.5 * (n1((x + S.cl * 1.6) / 4, 33) - 0.5) - (1 - sm(a)) * 30); if (y < 1) continue; vl(x, 0, y, c); u = Math.round(2 + 2 * n1((x + S.cl) / 23, 9)); vl(x, y - u, u, c2); } }
function streaks(n, a, col, y0, y1, th, sd) { for (var i = 0; i < n; i++) { var L = 44 + hsh(i * 3 + sd) * 46, x = wrap(i * 57 + hsh(i + sd) * 40 + S.cl * (1.2 + hsh(i * 7) * 1.1), 214) - 84, y = y0 + (y1 - y0) * hsh(i * 5.3 + sd), b, c; for (b = 0; b < L; b++) { c = th * Math.pow(Math.sin(b / L * PI), 0.8) * (0.5 + n1(b / 9, i + sd)); if (c > 0.4) vl(Math.round(x + b), Math.round(y), Math.round(c), col, a); } } }
var STAR = null;
function starry() {
  var a = N * clamp(w1.clear + w1.partly * 0.6 + w1.windy * 0.8 + w1.hail * 0.35, 0, 1), i, x, y, q, v; if (a < 0.05) return; if (!STAR) { STAR = []; for (i = 0; i < 110; i++) { x = Math.floor(hsh(i * 17.3 + 4) * W); y = i < 56 ? Math.floor(hsh(i * 29.7 + 8) * 27) : Math.round(23 - x * 0.17 + 9 * (hsh(i * 7.9) - 0.5)); if (y >= 0) STAR.push([x, y, i]); } }
  if (w1.clear > 0.05) for (x = 0; x < W; x++) { y = 23 - x * 0.17 + 2 * n1(x / 19, 8); q = a * w1.clear; v = 5 + 2.4 * n1(x / 9, 9); vl(x, Math.round(y - v), Math.round(v * 2), '#8c9cf0', 0.13 * q); v *= 0.55; vl(x, Math.round(y - v), Math.round(v * 2), '#c8c4ff', 0.13 * q); if (n1(x / 7, 12) > 0.45) vl(x, Math.round(y - 1), 2, '#ffe8f4', 0.14 * q); }
  for (i = 0; i < STAR.length; i++) { q = STAR[i]; if (q[2] >= 56 && w1.clear < 0.5 || Math.abs(q[0] - MOX) < 8 && q[1] < 15) continue; px(q[0], q[1], q[2] % 6 ? '#c0ccff' : '#ffffff', a * (0.3 + 0.45 * hsh(q[2]) + 0.15 * Math.sin(t * 0.8 + q[2]))); }
}
function sky() {
  var y, x, q, c, i, a;
  for (y = 0; y < 38; y++) { q = Math.min(2, y / 30 * 2); c = q < 1 ? mix(SK[0], SK[1], q) : mix(SK[1], SK[2], q - 1); hl(0, y, W, c); }
  starry();
  /* the sun is out of the picture while a rainbow stands opposite */
  a = SUN * (1 - N) * (1 - sm(w1.lightning * 2)); x = Math.round(lerp(82, SUX, sm(U + N))); y = Math.round(lerp(7, SUY, sm(U + N)) + N * 16 + (1 - clamp((SUN - 0.3) * 2.5, 0, 1)) * (U > 0.5 ? 14 : -40) - S.rb * D * 24);
  if (a > 0.02) { glow(x, y, U > 0.3 ? 34 : 13, mix('#fff0b0', mix(SK[2], '#ff9840', 0.4), U), (0.26 + 0.18 * U) * a); disc(x, y, U > 0.5 ? 6 : 5, mix(SK[2], mix('#fff4a8', '#fffbdc', U), clamp(a * 1.3, 0, 1))); }
  if (N * MOON > 0.03) { y = MOY + Math.round((1 - N) * 26); glow(MOX, y, 15, '#90b0f0', 0.36 * N * MOON * (1 - sm(w1.lightning * 2))); disc(MOX, y, 4, mix(SK[1], '#fffae0', clamp(MOON * 1.2, 0, 1)), (1 - sm(w1.lightning * 2))); if (MOON > 0.6 && w1.lightning < 0.2) { rect(MOX - 1, y - 2, 2, 2, '#e0d8c8'); px(MOX + 1, y + 1, '#e0d8c8'); } }
  clouds();
  sheet('cloudy', w1.cloudy, mix(SK[0], SK[1], 0.25), mix(SK[0], SK[2], 0.4), 3); a = w1.cloudy; if (a > 0.03) streaks(4, 0.5 * a, mix(SK[1], SK[2], 0.3), 2, 9, 2, 5);
  sheet('sleet', w1.sleet, mix(SK[0], SK[1], 0.2), mix(SK[0], SK[2], 0.25), 5);
  sheet('rain', w1.rain, mix(SK[0], SK[1], 0.25), mix(SK[0], SK[2], 0.22), 4); a = w1.rain; if (a > 0.03) streaks(5, 0.5 * a, mix(SK[0], '#182448', 0.14), 1, 13, 3.4, 7);
  sheet('downpour', w1.downpour, mix(SK[0], SK[1], 0.3), mix(SK[0], SK[2], 0.2), 3);
  sheet('hail', w1.hail, mix(SK[0], '#3c5888', 0.4), mix(SK[0], mix(SK[2], '#ffffff', 0.3), 0.5), 3);
  sheet('snow', w1.snow, mix(SK[0], SK[1], 0.4), mix(SK[1], SK[2], 0.35), 3);
  if (S.sfr.on) STORMF.draw(S.sfr, fb, 128, 64, [D, U, N], SK, null, null);
}
function rainbow() { var a = S.rb * D; if (a < 0.02) return; var cols = ['#ff6c6c', '#ffb850', '#fff080', '#70d890', '#68b0ff', '#b088f4'], x, i, r, d, y; for (x = 0; x < 58; x++) for (i = 0; i < 6; i++) { r = 46 - i; d = r * r - (x - 8) * (x - 8); if (d < 0) continue; y = Math.round(58 - Math.sqrt(d)); if (y < 36) px(x, y, cols[i], a * 0.5); } }
/* golden eagle: rides a circle seen from the side; broad wings, fanned tail; tilts into the turn, a few beats now and then */
function eagle() {
  var e = S.eg; if (e > 40) return; var h = t * 0.42, X = 60 + Math.sin(h) * 15 + e * 1.4, Y = 12 - Math.cos(h) * 3 - e * 0.3, fx = Math.cos(h), fy = Math.sin(h) * 0.34, q = wrap(t, 9), fp = q < 2.2 ? Math.sin(q * 8.6) * 2.4 : 0, dk = R('#74485c'), md = R('#a06c60'), lt = R('#d8a078'), gd = R('#ffcc70'), i, k, s, u, v, x, y, wx, wy, bx, by;
  function P(x, y, c) { px(Math.round(X + x), Math.round(Y + y), c); }
  /* tail fan */ for (i = 0; i < 4; i++) for (k = -i; k <= i; k++) { u = -3 - i; v = k * 0.55; P(fx * u - fy * v * 2, fy * u + (Math.abs(fx) * 0.75 + 0.25) * v, i === 1 ? lt : i === 3 ? dk : md); }
  for (s = 1; s > -2; s -= 2) for (i = 0; i <= 18; i++) { u = i / 18; wx = -Math.sin(h) * 8.4 * s * u - fx * 1.6 * u * u; wy = Math.cos(h) * 3.2 * s * u - (2 + fp) * u * (1.25 - 0.4 * u) + s * 2.6 * u * (Math.cos(h) > 0 ? 1 : -1); k = lerp(3.4, 2, u); for (v = 0; v <= 6; v++) { bx = lerp(k * 0.55, -k * 0.65, v / 6); P(wx + (fx * 0.75 + (fx < 0 ? -0.25 : 0.25)) * bx, wy + fy * bx + (1 - Math.abs(fx)) * -bx * 0.5, v < 2 ? dk : v > 4 && i < 14 ? lt : i > 15 ? dk : md); } }
  /* body, head, bill */ for (i = -3; i < 4; i++) { P(fx * i, fy * i, dk); if (i > -3 && i < 3) P(fx * i, fy * i + 1, md); } i = fx < 0 ? -1 : 1; P(fx * 4, fy * 4, gd); P(fx * 4, fy * 4 - 1, gd); P(fx * 4 + i, fy * 4, gd); P(fx * 4 + i * 2, fy * 4 + 0.6, R('#6c5c70'));
}

/* ---------- far range: snow peaks and flat-topped mountains, a wide strip that slides by very slowly ---------- */
/* 1 lit rock, 2 dark rock, 3 lit snow, 4 shaded snow, 5 foot, 6 band in the cliffs */
var MM = null, MH = 24, MB = 40, RW = 512;
var PEAK = [[8, 11, 15, 16], [26, 15, 14, 13], [46, 9, 14, 13], [66, 16, 17, 13], [79, 14, 12, 15], [96, 8, 14, 16], [246, 9, 15, 15], [262, 16, 15, 14], [282, 13, 13, 17], [303, 16, 18, 14], [318, 11, 11, 15], [338, 7, 14, 14], [500, 8, 13, 16]],
  MESA = [[124, 10, 30], [158, 14, 22], [178, 8, 40], [212, 12, 16], [226, 7, 20], [362, 9, 26], [394, 14, 36], [418, 11, 18], [446, 7, 34], [472, 13, 17]];
function growRange() {
  var m = new Uint8Array(RW * MH), i, x, y, p, h, r, b, d, X, tp, n = PEAK.length, k;
  for (x = 0; x < RW; x++) for (y = MH - 5; y < MH; y++) m[y * RW + x] = 5;
  for (k = 0; k < n; k++) { i = (k * 5) % n; p = PEAK[i]; for (x = p[0] - p[2]; x < p[0] + p[3]; x++) { r = x < p[0] ? (p[0] - x) / p[2] : (x - p[0]) / p[3]; h = p[1] * (1 - Math.pow(r, 0.9)) + (r > 0.08 ? 2.2 * (n1(x / 2.2, i + 3) - 0.5) : 0); X = wrap(x, RW); for (y = Math.max(0, Math.round(MH - 5 - h)); y < MH; y++) { d = y - (MH - 5 - p[1]); b = p[0] + d * 0.34 + 3.2 * (n1(y / 2.3, i + 9) - 0.5); var sn = p[1] > 12 && d < p[1] * 0.3 + 3.4 * n1(x / 1.9, i + 20), lt = x < b || (x > b + 5 && n1((x - d * 0.5) / 3.4, i + 40) > 0.62); m[y * RW + X] = y > MH - 6 ? 5 : sn ? (lt ? 3 : 4) : lt ? 1 : 2; } } }
  for (i = 0; i < MESA.length; i++) { p = MESA[i]; for (x = -p[2] / 2 - 7; x < p[2] / 2 + 7; x++) { d = Math.abs(x) - p[2] / 2 + 1.6 * (n1((p[0] + x) / 2.4, 60) - 0.5); h = d < 0 ? p[1] - (n1((p[0] + x) / 6, 61) > 0.62 ? 1 : 0) : p[1] * 0.52 * (1 - d / 7); if (h < 1) continue; X = wrap(Math.round(p[0] + x), RW); tp = Math.round(MH - 5 - h); for (y = tp; y < MH - 5; y++) { b = x > p[2] / 2 - 4 - 2 * n1(y / 2, i) || (y > tp + 1 && d < 0 && n1((p[0] + x) / 2.1, 63 + i) > 0.7); m[y * RW + X] = y === tp && d < 0 ? 3 : (MH - 5 - y) > p[1] * 0.5 && y % 4 === 2 ? 6 : b ? 2 : 1; } } }
  return m;
}
function range() {
  if (!MM) MM = growRange(); var x, y, v, c = [0, A('#b8a4d0', 0.9), A('#9484bc', 0.9), A('#ffffff', 0.6), A('#c4ccf0', 0.7), A('#c8b4d0', 1), A('#a898c8', 0.9)], p, q, X, o = Math.floor(CX * 0.045), c7 = mix(A('#d8c0d4', 0.8), c[3], sm(cv));
  q = sm(cv); if (q > 0) { c[1] = mix(c[1], c[4], 0.6 * q); c[2] = mix(c[2], c[4], 0.35 * q); c[5] = mix(c[5], c[3], 0.5 * q); } if (N > 0.5) { q = c[1]; c[1] = c[2]; c[2] = q; q = c[3]; c[3] = c[4]; c[4] = q; }
  q = U * SUN; if (q > 0.05) { c[1] = mix(c[1], SK[2], 0.32 * q); c[3] = mix(c[3], mix(SK[2], '#ff9c80', 0.4), 0.7 * q); c[2] = mix(c[2], SK[0], 0.25 * q); c[6] = mix(c[6], SK[0], 0.1 * q); }
  for (y = 0; y < MH; y++) for (x = 0; x < W; x++) { X = wrap(x + o, RW); v = MM[y * RW + X]; if (v) { p = ((y + MB - MH) * W + x) * 3; q = v === 3 && ((X > 112 && X < 236) || (X > 346 && X < 484)) ? c7 : c[v]; fb[p] = q[0]; fb[p + 1] = q[1]; fb[p + 2] = q[2]; } }
}
/* ---------- dunes: strips that repeat after four minutes and more; 1 lit face, 2 slip face, 3 crest, 4 ripple on the lit face, 5 streak on the slip face ---------- */
var DP = 768, D1 = null, D2 = null, PK1 = [], PK2 = [];
function growDunes(h, n, amp, sd, PK) {
  var m = new Uint8Array(DP * h), i, k, x, y, X, p, hh, wl, wr, r, tp, b, d, v; for (x = 0; x < DP; x++) for (y = h - 4; y < h; y++) m[y * DP + x] = 1;
  for (k = 0; k < n; k++) { i = (k * 3) % n; p = Math.round((i + 0.5 * hsh(i * 3 + sd)) * DP / n); hh = amp * (0.45 + 0.55 * hsh(i * 7 + sd)); wl = DP / n * (0.8 + 0.5 * hsh(i + sd)); wr = DP / n * (0.55 + 0.35 * hsh(i * 5 + sd)); PK[i] = [p, h - 2 - hh, i, k];
    for (x = Math.ceil(-wl); x < wr; x++) { r = x < 0 ? -x / wl : x / wr; tp = h - 2 - hh * (x < 0 ? Math.pow(1 - r, 1.35) : Math.pow(1 - r, 1.7)); X = wrap(p + x, DP); for (y = Math.max(0, Math.round(tp)); y < h; y++) { d = y - (h - 2 - hh); b = d * 0.9 + 3.4 * Math.sin(d * 0.42 + i); v = d - 0.25 * x + 1.6 * Math.sin(x * 0.13 + i); m[y * DP + X] = y === Math.round(tp) && x < b + 1 ? 3 : x < b ? (y > tp + 2 && wrap(v, 5) < 1 && n1((x + y * 2) / 7, i + 31) > 0.36 ? 4 : 1) : x < b + 1.2 && d > 1 ? 3 : 2; } } }
  return m;
}
function dunes(m, h, yb, off, T) { var x, y, v, p, q, o = wrap(Math.floor(off), DP), X, Y = yb - h; for (y = 0; y < h; y++) for (x = 0, p = (Y + y) * W * 3; x < W; x++, p += 3) { X = x + o; if (X >= DP) X -= DP; v = m[y * DP + X]; if (v) { q = T[v]; fb[p] = q[0]; fb[p + 1] = q[1]; fb[p + 2] = q[2]; } } }
var SAND = ['#ffe0a4', '#f8c488', '#dc9c88', '#fff0c8'];
var SANDN = ['#e4d4e4', '#ccb8d0', '#a088b4', '#f0e4f0'];
/* thin snow lies on the shaded sides and the crests; the sunny face stays half bare. fv 1: a sunny face */
function sandc(i, z, fv) { var c = A(SAND[i], z), w; if (N > 0.02) c = mix(c, A(SANDN[i], z), 0.75 * N); w = Math.max(wet * 0.95, slu * 0.7); if (w > 0.02) c = mix(c, A(['#d8a8a4', '#c09098', '#98789c', '#e8c4bc'][i], z), w); if (cv > 0) c = mix(c, A(['#ffffff', '#eef2fc', '#d0dcf8', '#ffffff'][i], z), sm(cv) * (fv ? 0.5 : 0.95)); if (S.ha > 0.02) c = mix(c, A('#ffffff', z), S.ha * 0.35); return c; }
function faces(z, k) { var l = sandc(0, z, 1), s = sandc(2, z), c = sandc(3, z - 0.05), q = U * SUN, r; if (q > 0.05) { l = mix(l, SK[2], k * q); c = mix(c, SK[2], 0.7 * q); s = mix(s, SK[0], 0.36 * q); } if (N > 0.5 && cv < 0.5) { q = l; l = scl(mix(l, s, 0.8), 1 - 0.14 * MOON); s = mix(s, q, 0.85); c = mix(c, '#dce8ff', 0.35 * MOON); } r = mix(l, s, 0.3 + 0.12 * U); if (cv > 0) r = mix(r, sandc(3, z), cv * 0.8); return [0, l, s, c, r, mix(s, l, 0.4)]; }
var F2 = null;
function land() {
  if (!D1) { D1 = growDunes(16, 11, 13, 3, PK1); D2 = growDunes(23, 8, 21, 11, PK2); } var f = faces(0.7, 0.35), o1 = CX * 0.14, o2 = CX * 0.4;
  rect(0, 36, W, 6, mix(f[1], f[2], 0.3)); dunes(D1, 16, 42, o1, f); mirage(); fennec(o2); F2 = f = faces(0.35, 0.25); rect(0, 42, W, 9, mix(f[1], f[2], 0.3)); dunes(D2, 23, 50, o2, f); slides(o2, f); smoke(o2, f); devil();
}
/* sand smoking off the crests: thin on a calm day, long torn banners in a wind */
function smoke(o2, f) { var i, x, P, a = clamp(0.22 + (WD - 0.1) * 1.3, 0, 1) * DRY, c = mix(f[3], SK[2], 0.4); if (a < 0.05) return; for (i = 0; i < 8; i++) { P = PK2[i]; x = Math.round(wrap(P[0] - o2 + 80, DP) - 80); if (x < -45 || x > 134) continue; plume(x, 27 + Math.round(P[1]), i, a, c); } }
function plume(x, y, i, a, c) { var j, h, n = Math.round(10 + 22 * clamp(WD, 0, 1)), sp = 5 + 12 * clamp(WD, 0, 1.2); for (j = 0; j < n; j++) { h = 0.6 + j * 0.09 * (0.5 + WD) + 2.2 * (n1((j - t * sp) / 4.4, i) - 0.3) * (0.5 + 0.5 * a); if (h < 0.5) continue; vl(x + j, Math.round(y - j * 0.1 - h * 0.6 + 1.3 * n1((j - t * sp) / 7, i + 4)), Math.max(1, Math.round(h)), c, a * 0.8 * (1 - j / n)); } }
/* a slide: a tongue of loose sand (or snow) runs down a slip face, slows, and settles */
function slides(o2, f) { var P = S.sl, i, x; if (P.age > 11) return; if (P.k < 0) return; i = PK2[P.k]; x = Math.round(wrap(i[0] - o2 + 80, DP) - 80); if (x < -40 || x > W + 10) return; tongue(P.age, x, 27, Math.round(i[1]), 23, f, function (xx, y) { var v = D2[y * DP + wrap(xx + Math.floor(o2), DP)]; return v === 2 || v === 5; }, i[2]); }
function tongue(age, x, Y, tp, h, f, ok, sd) { var y, u, d, fr = age * 6.5 - age * age * 0.28, w, c, a = 1 - sm((age - 6) / 5), q, lt = mix(f[1], f[3], 0.5), md = mix(f[2], f[1], 0.45); if (age > 7) fr = 6.5 * 7 - 49 * 0.28; for (y = tp + 1; y < h; y++) { d = y - tp; if (d > fr) break; w = 2.4 + d * 0.36; c = 3 + d * 1.15 + 2.4 * Math.sin(d * 0.34 + sd) ; for (u = Math.floor(c - w); u <= c + w; u++) { q = Math.abs(u - c) / w; if (q > 0.8 && n1(y / 2.5, u > c ? sd : sd + 1) < 0.5 || !ok(x + u, y)) continue; q = n1((d - age * 7) / 5.5, (Math.round(u - c) >> 1) * 3 + sd); px(x + u, Y + y, q > 0.55 || d > fr - 1.6 ? lt : md, a); } } if (age < 6 && fr < h - tp) for (u = 0; u < 5; u++) if (hsh(u * 3.1 + Math.floor(age * 6)) > 0.4) px(x + 3 + fr * 1.15 + u * 1.6 - 3 + 2.4 * Math.sin(fr * 0.34 + sd), Y + tp + fr - 1 - 2 * hsh(u + Math.floor(age * 6)), lt, 0.7); }
/* mirage: a sheet of sky lies on the far flat, its ends breathe in and out */
function mirage() { var a = S.mi, y, x0, x1, c = mix(SK[0], SK[1], 0.7), w = mix(SK[2], '#ffffff', 0.6), i, q; if (a < 0.02) return; for (y = 39; y < 43; y++) { q = [6, 0, 3, 14][y - 39]; x0 = Math.round(20 + q + 2.6 * Math.sin(t * 1.7 + y * 1.9) + 6 * Math.sin(t * 0.11)); x1 = Math.round(100 - q * 1.3 + 2.6 * Math.sin(t * 1.4 + y * 2.3) + 7 * Math.sin(t * 0.13 + 1)); hl(x0, y, x1 - x0, y === 39 ? w : c, a * (y === 39 ? 0.55 : 0.8)); hl(x0 - 4, y, 3, c, a * 0.5); hl(x1 + 2, y, 4, c, a * 0.4); } for (i = 0; i < 5; i++) { x0 = 30 + i * 14 + Math.round(2 * Math.sin(t * 1.1 + i)); hl(x0, 40 + (i % 3), 5 + i % 4, w, a * (0.4 + 0.4 * Math.sin(t * 1.9 + i * 1.7))); } }
/* a fennec looks over a far crest: comes up from behind it, sits, turns its ears, and goes down again */
function fennec(o2) { var P = S.fx, i, x, y, u, c, d, e, h; if (P.k < 0 || P.age > 13) return; i = PK2[P.k]; x = Math.round(wrap(i[0] - o2 + 80, DP) - 80) - 1; if (x < -8 || x > W + 8) return; u = sm(P.age / 1.4) * sm((13 - P.age) / 1.2); y = 27 + Math.round(i[1]) + 1 + Math.round((1 - u) * 9); c = A('#f8b480', 0.15); d = A('#fff0dc', 0.1); e = A('#a05c60', 0.1); h = P.age > 5 && P.age < 8.5 ? -1 : 1; if (N > 0.5) { c = mix(c, '#fff0dc', 0.25); d = mix(d, '#ffffff', 0.3); }
  rect(x, y - 3, 3, 4, c); vl(x + (h > 0 ? 2 : 0), y - 2, 2, d); rect(x, y - 5, 3, 2, c); px(x + (h > 0 ? 3 : -1), y - 4, d); px(x + (h > 0 ? 2 : 0), y - 5, e); u = wrap(P.age, 3) > 2.7 ? 1 : 0; vl(x - 1, y - 7 + u, 2, c); px(x, y - 6, c); vl(x + 3, y - 7, 2, c); px(x + 2, y - 6, c); }
/* a dust devil: a thin leaning column of sand that wanders along the foot of the dunes, torn at the top */
function devil() { var P = S.dd, a = P.age, j, i, H, w, c, x, l, s; if (a > 24) return; H = Math.round(21 * sm(a / 4) * sm((24 - a) / 4)); if (H < 2) return; x = P.x - CX * 0.55; if (x < -14 || x > W + 14) return; l = mix(F2[3], SK[2], 0.25); s = mix(F2[1], F2[2], 0.6); for (j = 0; j < H; j++) { w = 1 + 4.2 * Math.pow(j / 21, 1.3) + 0.8 * n1(j / 2 - t * 3, 3); c = x + j * 0.22 + 1.5 * Math.sin(t * 1.5 - j * 0.33); for (i = Math.round(-w); i <= w; i++) { if (j > H * 0.75 && Math.abs(i) > w * (1.9 - 1.5 * j / H + 0.7 * (n1(j / 1.6 + t * 1.2, i > 0 ? 4 : 5) - 0.5))) continue; px(Math.round(c + i), 48 - j, i > w * 0.35 || w > 2 && Math.abs(i / w - 1.3 * Math.sin(t * 1.3 - j * 0.24)) < 0.28 ? s : l, 0.8 * (1 - 0.5 * j / H)); } } for (i = -5; i < 6; i++) if (n1(i + t * 3, 8) > 0.35) vl(Math.round(x + i), 49 - Math.round(2 * n1(i - t * 3, 5)), 2, l, 0.7); }

/* ---------- the places along the way: maps made once, foot at y 49 ---------- */
var PM_ = {};
function mapOf(w, h, f) { var m = { w: w, h: h, d: new Uint8Array(w * h) }; f(function (x, y, v) { x = Math.round(x); y = Math.round(y); if (x >= 0 && x < w && y >= 0 && y < h) m.d[y * w + x] = v; }, function (x, y) { return x >= 0 && x < w && y >= 0 && y < h ? m.d[y * w + x] : 0; }); return m; }
function box(p, x, y, w, h, v) { var i, j; for (j = 0; j < h; j++) for (i = 0; i < w; i++) p(x + i, y + j, v); }
/* 1 lit, 2 middle, 3 dark, 4 top edge, 5 hollow, 6 band, 7.. extra */
function growPlaces() {
  /* the great dune: knife edge, ripples on the lit face */
  PM_.dune = mapOf(158, 37, function (p) { var x, y, tp, b, v; for (x = 0; x < 158; x++) { tp = x < 78 ? 36 - 35 * Math.pow(x / 78, 1.55) : 36 - 35 * Math.pow(1 - (x - 78) / 80, 1.5); for (y = Math.round(tp); y < 37; y++) { b = 78 + y * 0.9 - 9 * Math.sin(y * 0.17); v = y - 0.34 * (x - 78) + 2 * Math.sin(x * 0.12); p(x, y, x < b ? (y === Math.round(tp) ? 4 : y > tp + 2 && wrap(v, 6) < 1 && n1((x + y * 2) / 9, 5) > 0.34 ? 6 : 1) : x < b + 1.5 ? 4 : y > 22 && x > b + 28 - (y - 22) ? 2 : 3); } } });
  PM_.arch = mapOf(54, 34, function (p) { var x, y, tp, q, O = [[0, 33], [2, 22], [5, 11], [10, 5], [17, 1], [27, 0], [36, 2], [43, 7], [47, 14], [50, 25], [53, 33]], v, str; for (x = 0; x < 54; x++) { tp = poly(O, x) + 2.4 * (n1(x / 2.6, 3) - 0.5); for (y = Math.max(0, Math.round(tp)); y < 34; y++) { q = Math.pow((x - 27 - 1.4 * Math.sin(y * 0.4)) / 11.5, 2) + Math.pow((y - 34) / 21.5, 2); if (q < 1) continue; str = (y + Math.round(1.6 * n1(x / 9, 7))) % 7; v = x < 9 + 3 * n1(y / 3, 5) || (x > 38 && x < 43 + 2 * n1(y / 2, 6)) ? 1 : x > 47 || (q < 1.4 && x < 30) ? 3 : 2; if (str === 5 && v !== 3) v = v === 1 ? 2 : 6; if (y - tp < 1.3) v = 4; p(x, y, v); } } });
  PM_.fort = mapOf(72, 27, function (p, g) { var i, x, y; function tower(x0, w, h, cr) { for (y = 0; y < h; y++) { var k = Math.round((h - y) * 0.09); for (x = x0 + 2 - k; x < x0 + w - 2 + k; x++) p(x, 27 - h + y, x < x0 + 3 ? 1 : x > x0 + w - 4 ? 3 : 2); } for (i = 0; i < cr.length; i++) if (cr.charAt(i) === '#') box(p, x0 + 1 + i, 27 - h - 2, 1, 3, i < 2 ? 1 : 2); }
    for (x = 8; x < 66; x++) { y = 27 - 14 - (x < 34 ? 0 : 1) + (x > 48 && x < 56 ? Math.round(5 * Math.sin((x - 48) / 8 * PI) + n1(x / 1.3, 4)) : 0) - (x % 4 < 2 && (x < 46 || x > 57) ? 2 : 0); for (i = Math.round(y); i < 27; i++) p(x, i, i === Math.round(y) ? 4 : i > 23 ? 3 : (i === 18 && x % 3) ? 6 : 2); }
    tower(0, 13, 20, '##..##..##'); tower(24, 11, 24, '##.##.##'); tower(36, 11, 24, '##.##.##'); tower(61, 11, 17, '##...###'); box(p, 31, 13, 9, 14, 2); hlm(p, 31, 12, 9, 4); for (y = 0; y < 10; y++) for (x = 0; x < 7; x++) if (y > 2 || Math.abs(x - 3) < y + 1) p(32 + x, 17 + y, 5); box(p, 5, 11, 1, 3, 5); box(p, 28, 8, 1, 3, 5); box(p, 40, 8, 1, 3, 5); box(p, 65, 15, 1, 3, 5); });
  /* wind-carved rocks on narrow feet: heavy slanting heads in beds of stone */
  PM_.rocks = mapOf(76, 30, function (p) { var Q = [[17, 29, [[0, 5], [2, 11], [5, 13], [9, 11], [12, 7], [16, 3.6], [23, 3.4], [29, 6.5]], 3], [47, 22, [[0, 7], [2, 13], [5, 14], [8, 9], [11, 5], [15, 4], [22, 7]], 8], [68, 12, [[0, 2], [3, 5], [6, 5.4], [8, 2.6], [12, 4]], 12]], k, q, x, y, w, l, r, Y, c; for (k = 0; k < 3; k++) { q = Q[k]; for (y = 0; y < q[1]; y++) { w = poly(q[2], y); c = q[0] + (y < q[1] * 0.45 ? (k === 1 ? 2 : -1.5) : 0); l = Math.round(c - w * (k === 1 ? 0.86 : 1) + 2 * (n1(y / 1.4, q[3]) - 0.5)); r = Math.round(c + w * (k === 1 ? 1.1 : 0.9) + 2 * (n1(y / 1.7, q[3] + 1) - 0.5)); Y = 30 - q[1] + y; for (x = l; x <= r; x++) p(x, Y, y === 0 || (y < 3 && (x < l + 2)) ? 4 : (x - l) / (r - l + 1) > 0.7 || (y > q[1] * 0.3 && y < q[1] * 0.58 && x > l + 1) ? 3 : (y + (x >> 4)) % 5 === 3 ? 6 : x < l + 3 + w * 0.3 ? 1 : 2); } } });
  /* poplars by the pool: slender torn crowns; 7 light leaf, 8 leaf, 9 dark leaf, 10 stem */
  PM_.pool = mapOf(66, 35, function (p) { var k, x, y, q, r, P = [[8, 27, 5, 5], [21, 34, 6, 9], [33, 24, 4.6, 14], [56, 30, 5.6, 21]]; for (k = 0; k < 4; k++) { q = P[k]; for (y = q[1] - 10; y < q[1]; y++) { p(q[0], 35 - q[1] + y, 10); p(q[0] + 1, 35 - q[1] + y, 10); } for (y = 0; y < q[1] - 4; y++) { r = y / (q[1] - 4); r = q[2] * Math.pow(Math.sin(Math.min(1, r * 0.86 + 0.06) * PI), 0.6) * (0.7 + 0.5 * n1(y / 1.7, q[3])); for (x = Math.ceil(-r); x <= r + (n1(y / 1.2, q[3] + 3) - 0.5) * 2; x++) p(q[0] + x, 35 - q[1] + y, x < -r * 0.25 + 1.4 * (n1(y / 2, q[3] + 7) - 0.5) ? 7 : x > r * 0.4 || n1((x + y * 0.7) / 2.4, k + 21) > 0.76 ? 9 : 8); } } });
}
function hlm(p, x, y, w, v) { for (var i = 0; i < w; i++) p(x + i, y, v); }
function stampM(m, X, Y, col, lean) { var x, y, v, p, q, o = m.w, sx; for (y = 0; y < m.h; y++) { if (Y + y < 0 || Y + y > 50) continue; sx = lean ? Math.round(lean * Math.pow(1 - y / m.h, 1.6)) : 0; for (x = Math.max(0, -X - sx); x < o && X + x + sx < W; x++) { v = m.d[y * o + x]; if (!v) continue; q = col[v]; p = ((Y + y) * W + X + x + sx) * 3; fb[p] = q[0]; fb[p + 1] = q[1]; fb[p + 2] = q[2]; } } }
function toneSwap(l, d) { return N > 0.5 ? [mix(d, l, 0.25), mix(l, d, 0.15)] : [l, d]; }
/* what stands where: one place every 144 steps, in a new order each time round */
var KINDS = ['dune', 'rocks', 'fort', 'arch', 'pool'], SPC = 144, PF = 0.73, ORD = [[0, 1, 2, 0, 3, 4], [1, 0, 2, 3, 0, 4], [1, 2, 0, 3, 0, 4]];
function kindAt(i) { var b = Math.floor(i / 6); return KINDS[ORD[wrap(b, 3)][i - b * 6]]; }
function spotAt(i) { return i * SPC + 26 * (hsh(i * 3.7) - 0.5); }
function places(f) { var a = Math.floor((CX * PF - 90) / SPC), i, k; for (k = 0; k < 2; k++) for (i = a; i < a + 4; i++) { var X = Math.round(spotAt(i) - CX * PF), kd = kindAt(i); if (X < -84 || X > W + 84 || (kd === 'dune') !== !k) continue; f(kd, X, i); } }
function place(k, X, id) {
  if (!PM_.dune) growPlaces(); var m = PM_[k], Y, c, q, u = U * SUN, sn = sm(cv), wh = A('#fbfcff', 0.2), i, x, y, z = 0.25;
  Y = 49 - m.h + 1; X -= m.w >> 1;
  if (k === 'dune') { q = faces(z, 0.25); stampM(m, X, Y, [0, q[1], mix(q[1], q[2], 0.35), q[2], q[3], 0, q[4]], 0); if (DRY > 0.3) plume(X + 79, Y + 1, 40 + id, clamp(0.25 + (WD - 0.1) * 1.3, 0, 1) * DRY, mix(q[3], SK[2], 0.4)); if (S.sl.k === -2 && S.sl.id === id && S.sl.age < 11) tongue(S.sl.age, X + 78, Y, 1, 35, q, function (xx, yy) { xx -= X; return xx >= 0 && xx < m.w && m.d[yy * m.w + xx] === 3; }, 2); return; }
  if (k === 'arch') c = [0, A('#f8b09c', z), A('#e08c8c', z), A('#b86c84', z), A('#ffd0b0', z), 0, A('#d07c84', z)];
  if (k === 'rocks') c = [0, A('#ffc498', z), A('#ec9c8c', z), A('#b87088', z), A('#ffdcb4', z), 0, A('#d8888c', z)];
  if (k === 'fort') c = [0, A('#ffe0b4', z), A('#f0c09c', z), A('#c8948c', z), A('#ffecc8', z), A('#8c6078', z), A('#dca890', z)];
  if (k === 'pool') { c = [0, 0, 0, 0, 0, 0, 0, A('#ffe468', z), A('#f4bc48', z), A('#d0903c', z), A('#d8c0b8', z)]; q = toneSwap(c[7], c[9]); c[7] = q[0]; c[9] = q[1]; if (sn > 0) { c[7] = mix(c[7], wh, sn * 0.9); c[8] = mix(c[8], wh, sn * 0.25); } } else { q = toneSwap(c[1], c[3]); c[1] = q[0]; c[3] = q[1]; if (sn > 0) { c[4] = mix(c[4], wh, sn); c[1] = mix(c[1], wh, sn * 0.25); } }
  i = k === 'pool' ? 7 : 1; if (u > 0.05) { c[i] = mix(c[i], SK[2], 0.4 * u); c[i + 2] = mix(c[i + 2], SK[0], 0.25 * u); } q = Math.max(wet, slu); if (q > 0.05 && k !== 'pool') for (i = 1; i < 7; i++) if (c[i]) c[i] = scl(c[i], 1 - 0.13 * q);
  stampM(m, X, Y, c, k === 'pool' ? WD * 2.4 * (0.7 + 0.3 * Math.sin(t * 2.1)) : 0);
  if (sn > 0.4 && k !== 'pool') for (x = 0; x < m.w; x++) for (y = 0; y < m.h; y++) if (m.d[y * m.w + x]) { if (m.d[y * m.w + x] === 4) px(X + x, Y + y - 1, wh, sn); break; }
  /* golden leaves come off in the wind and in the fall of the year */
  if (k === 'pool' && WD > 0.08 && cv < 0.4) for (i = 0; i < 5 + 9 * WD; i++) { q = wrap(t * (0.12 + 0.2 * WD) + hsh(i * 3.3), 1); px(X + 6 + hsh(i * 7) * 50 + q * (12 + 60 * WD), Y + 6 + hsh(i * 5) * 12 + q * 24 + 1.5 * Math.sin(q * 17 + i), i % 3 ? c[7] : c[8]); }
  /* water pours off edges in the downpour: thin and broken */
  if (pr.downpour > 0.1 && k !== 'pool') { q = { arch: [[13, 6, 0], [27, 13, 20], [46, 13, 0]], fort: [[10, 13, 0], [22, 13, 0], [51, 17, 0]], rocks: [[6, 8, 0], [28, 9, 0], [62, 15, 0]] }[k]; for (i = 0; i < 3; i++) for (y = q[i][1]; y < (q[i][2] ? 33 : m.h); y++) if (wrap(y - Math.floor(t * 26) + i * 3, 7) < 5) { px(X + q[i][0] + (i === 0 && k === 'arch' ? -Math.round((y - 6) * 0.2) : 0), Y + y, mix(SK[2], '#ffffff', 0.4), 0.85 * pr.downpour); if (y % 3) px(X + q[i][0] + 1, Y + y, mix(SK[1], '#ffffff', 0.3), 0.6 * pr.downpour); } }
}
/* the pool itself lies in front of its trees, a bent sheet of water with reeds; it freezes in the snow */
function poolWater(k, X) {
  if (k !== 'pool') return; var y, w, q, ic = sm(cv), c = mix(mix(A('#48b4d8'), SK[1], 0.3 + 0.3 * (U + N)), A('#dcecfc'), ic * 0.8), h = mix(mix(SK[2], '#ffffff', 0.4), '#ffffff', ic * 0.5), b = mix(sandc(2, 0.1), c, 0.25), i, x; X += 4;
  for (y = 48; y < 54; y++) { q = (y - 51) / 3.2; w = Math.round(25 * Math.sqrt(Math.max(0, 1 - q * q)) + 1.5 * n1(y, 6)); x = X - w + (y - 48) * 2; hl(x - 1, y, w * 2 + 3, b); if (w > 2) hl(x + 1, y, w * 2 - 1, c); if (y < 51) hl(x + 6, y, w, mix(c, A('#e0a848', 0.2), 0.5 * (1 - ic * 0.7))); }
  for (i = 0; i < 5; i++) { x = X - 15 + i * 8 + (ic > 0.5 ? 0 : Math.round(2 * Math.sin(t * 0.9 + i * 2))); hl(x, 49 + (i * 3) % 5, 3 + i % 3 * 2, h, 0.5 + (ic > 0.5 ? 0 : 0.35 * Math.sin(t * 1.6 + i))); }
  if (pr.rain + pr.downpour > 0.2) for (i = 0; i < 5; i++) { q = wrap(t * 0.9 + i * 0.37, 1); hl(Math.round(X - 14 + i * 7 - q * 2), 49 + (i * 2) % 5, 1 + Math.round(q * 4), h, 1 - q); }
  for (i = 0; i < 9; i++) { x = X + 17 + i; y = 4 + Math.round(4 * hsh(i * 3.1)); line(x, 53, x + Math.round(WD * 2 * (0.6 + 0.4 * Math.sin(t * 2.6 + i * 0.4))) + (i & 1), 53 - y, A(i % 3 ? '#a8b86c' : '#e8cc78', 0.1)); if (cv > 0.5) px(x + (i & 1), 53 - y, '#ffffff'); }
}

/* ---------- the ground they walk on ---------- */
var GT = 48, GM = null, GP = 512;
function growGround() { var m = new Uint8Array(GP * 16), i, j, x, y, L; for (i = 0; i < 92; i++) { y = 1 + Math.floor(hsh(i * 3.3) * 15); x = Math.floor(hsh(i * 7.7) * GP); L = 6 + Math.floor(hsh(i * 5.1) * (6 + y)); for (j = 0; j < L; j++) { m[y * GP + (x + j) % GP] = 1; if (y < 15 && j > 1) m[(y + 1) * GP + (x + j) % GP] = 2; } } for (i = 0; i < 44; i++) { y = 2 + Math.floor(hsh(i * 9.3 + 2) * 13); x = Math.floor(hsh(i * 11.7) * GP); m[y * GP + x] = 3; m[y * GP + (x + 1) % GP] = 4; } return m; }
function rf(y) { return 0.76 + (y - GT) * 0.03; }
function bedX(e, y) { return e + (56 - y) * 0.5 + 3 * (n1(y / 2.2, 5) - 0.5); }
function track() {
  if (!GM) GM = growGround(); var x, y, v, p, q, o, a = sandc(1, 0.1), b = sandc(0, 0), l = sandc(3, 0), s = mix(b, sandc(2, 0), 0.42), st = A('#b89cac'), st2 = A('#e8d8dc'), u = U * SUN, c, x0, x1, g = mix(b, A('#d4c8d8'), 0.6), gd = mix(b, A('#a898b4'), 0.6), T; if (u > 0.05) { a = mix(a, SK[2], 0.12 * u); l = mix(l, SK[2], 0.5 * u); } if (cv > 0.4) { st = mix(st, s, cv); st2 = mix(st2, l, cv); }
  for (y = GT - 1; y < H; y++) { q = y - GT; c = mix(a, b, clamp(q / 9, 0, 1)); T = [0, l, mix(c, s, 0.6), st, st2]; o = wrap(Math.floor(CX * rf(Math.max(GT, y))), GP); x0 = Math.round(bedX(BED0, y)); x1 = Math.round(bedX(BED1, y)); p = y * W * 3; for (x = 0; x < W; x++, p += 3) { if (y === GT - 1 && n1((x + o) / 13, 4) < 0.5) continue; v = q < 0 ? 0 : GM[q * GP + ((x + o) & 511)]; if (x >= x0 && x < x1) { v = v === 1 ? st2 : v === 2 ? gd : v > 2 ? T[v] : x < x0 + 3 ? gd : x > x1 - 3 ? st2 : g; if (cv > 0.3) v = mix(v, l, cv * 0.7); } else v = v ? T[v] : c; fb[p] = v[0]; fb[p + 1] = v[1]; fb[p + 2] = v[2]; } }
  prints(s); if (slu > 0.03) slush(); if (wet > 0.05 && fld < 0.9) puddles();
}
function dip(x) { return Math.round(2 * sm((x - BED0) / 9) * sm((BED1 - x) / 9)); }
function prints(s) { var i, e, x, d = mix(s, sandc(2, 0), 0.6), a; for (i = 0; i < S.fp.length; i++) { e = S.fp[i]; x = Math.round(e.x - CX); if (x < -4 || x > W) continue; a = clamp((e.l - e.a) / 4, 0, 1) * (1 - 0.8 * fld); hl(x, e.y, e.w, d, a * 0.9); if (cv > 0.5 && e.w > 1) hl(x, e.y + 1, e.w, mix(d, '#ffffff', 0.7), a * 0.8); } }
/* dry grass, and the flowers that a rain brings out: b in front of the camels or behind */
function herbs(front) {
  var y, i, i0, x, r, f, c, d, n, bl = S.bl, h, w, u, gd = sandc(3, 0), C4 = ['#ff7cb8', '#ffe05c', '#ffffff', '#c890ff', '#ff9c6c']; for (y = front ? 60 : 50; y < (front ? 64 : 56); y += 2) { f = rf(y); i0 = Math.floor((CX * f - 8) / 9); for (i = i0; i < i0 + 17; i++) { r = hsh(i * 3.17 + y * 7.3); x = Math.round(i * 9 + r * 6 - CX * f); if (x < -3 || x > W + 2 || (x > BED0 - 4 && x < BED1 + 2)) continue;
    if (r > 0.86) { /* tuft */ n = 2 + Math.floor(hsh(i * 5 + y) * 2); w = WD * 1.2 * (0.6 + 0.4 * Math.sin(t * 2.7 + x * 0.1)); c = mix(A('#e0b070', 0.1), A('#90b868', 0), bl * 0.7); d = mix(A('#f8dc94', 0.1), A('#b4d47c', 0), bl * 0.7); if (N > 0) { c = mix(c, gd, 0.55 * N); d = mix(d, gd, 0.3 * N); } for (h = 0; h < 7; h++) { u = Math.round(n - Math.abs(h - 3) * 0.7 + (h & 1 ? 0.8 : -0.3)); if (u < 1) continue; vl(x + h - 3, y - u + 1, u, h & 1 ? c : d); if (u > 1 && w > 0.4) { px(x + h - 3, y - u + 1, d); px(x + h - 2, y - u + 1, h & 1 ? c : d); } } if (cv > 0.4) hl(x - 1, y - n + 1, 3, A('#ffffff', 0), cv); }
    else if (bl > 0.02 && r < 0.66 && n1((i * 9 + y * 1.7) / 31, 41) > 0.42) { h = clamp(bl * 1.7 - hsh(i * 9.1 + y) * 0.7, 0, 1); if (h < 0.15) continue; u = Math.round(h * (2.4 + 2 * hsh(i * 4.3 + y))); c = A('#78b878', 0); d = A('#a4d088', 0); hl(x - u, y, u * 2, c); if (u > 1) { hl(x - u + 1 + (i & 1), y - 1, u * 2 - 3, c); hl(x - u + 1, y - 1, 2, d); } if (h < 0.6) continue; n = C4[Math.floor(n1((i * 9 + y * 1.7) / 31, 47) * 4.99)]; c = mix(A(n, 0), n, 0.4); d = mix(c, '#ffffff', 0.35); w = Math.round(WD * 0.8 * Math.sin(t * 2.3 + x)); hl(x - u + 1 + w, y - 2, 2, c); px(x - u + 1 + w, y - 3, d); if (h > 0.75) { hl(x + u - 2 + w, y - 2, 2, c); px(x + u - 1 + w, y - 1, c); } if (h > 0.9 && u > 2) { hl(x - 1 + w, y - 3, 2, c); px(x + w, y - 4, d); }  } } }
}
function pool(i) { var x = wrap(i * 47 + hsh(i) * 20 - CX * 1.05, 188) - 30; return [Math.round(x), [51, 59, 61, 60][i % 4], 15 + Math.round(hsh(i * 3) * 12)]; }
function puddles() { var i, p, r, w, c = mix(SK[1], SK[2], 0.4), k = sm(wet); for (i = 0; i < 4; i++) { p = pool(i); w = Math.round(p[2] * k * (1 - fld)); if (w < 4) continue; hl(p[0] - (w >> 1) + 2, p[1] - 1, w - 5, c); hl(p[0] - (w >> 1), p[1], w, c); hl(p[0] - (w >> 1) + 3, p[1] + 1, w - 4, mix(c, SK[2], 0.5)); if (pr.rain + pr.downpour > 0.2) for (r = 0; r < 2; r++) { var q = wrap(t * 1.1 + i * 0.4 + r * 0.5, 1); hl(Math.round(p[0] - w * 0.3 + r * w * 0.5 - q * 2), p[1], 1 + Math.round(q * 4), mix(SK[2], '#ffffff', 0.6), 1 - q); } } }
function slush() { var i, p, w, k = sm(slu), x, c = mix(mix(SK[0], SK[1], 0.3), A('#7088a8'), 0.4), ic = A('#f4f8ff'), g = A('#d8dce8'); for (i = 0; i < 12; i++) { x = Math.round(wrap(i * 31 + hsh(i * 9) * 18 - CX * 1.05, 188) - 30); w = Math.round((9 + hsh(i * 4) * 16) * k); if (w < 3) continue; p = 50 + (i * 5) % 13; hl(x, p, w, g); hl(x + 2, p + 1, w - 3, g); hl(x + 1, p, Math.max(1, w - 6), ic); } for (i = 0; i < 4; i++) { p = pool(i); w = Math.round(p[2] * 0.9 * k); if (w < 5) continue; hl(p[0] - (w >> 1) - 1, p[1] - 1, w, ic); hl(p[0] - (w >> 1) + 1, p[1] - 1, w - 5, c); hl(p[0] - (w >> 1) - 1, p[1], w + 2, ic); hl(p[0] - (w >> 1), p[1], w, c); hl(p[0] - (w >> 1) + 2, p[1] + 1, w - 3, ic); } }
/* the flood runs from right to left down the river bed; what stands in it stands behind its surface */
function floodC() { return [mix(A('#a8d0c4'), SK[1], 0.4), mix(A('#84b4b0'), SK[0], 0.3), mix(SK[2], '#ffffff', 0.45)]; }
function flood(front) {
  if (fld < 0.02) return; var y0 = Math.round(64 - 14.5 * fld), y, x, x0, x1, c = floodC(), a = front ? Math.max(54, y0) : y0, b = front ? H : 54, i, w, q; for (y = a; y < b; y++) { x0 = Math.max(0, Math.round(bedX(BED0, y)) + 1); x1 = Math.min(W, Math.round(bedX(BED1, y)) - 1); if (x1 <= x0) continue; hl(x0, y, x1 - x0, mix(c[0], c[1], clamp((y - 50) / 9, 0, 1))); if (y === y0) hl(x0, y, x1 - x0, c[2], 0.7); }
  for (i = 0; i < 18; i++) { y = 51 + (i * 5) % 13; if (y < y0 || y < a || y >= b) continue; w = 5 + Math.floor(hsh(i * 3) * (4 + y - 48)); x = Math.round(wrap(hsh(i * 7) * 170 - t * (15 + (y - 50) * 1.3) - CX, 170) - 25); q = Math.round(Math.sin(t * 2 + i)); if (x < bedX(BED0, y) + 1 || x + w > bedX(BED1, y)) continue; hl(x, y, w, i % 3 ? mix(c[0], c[2], 0.6) : c[2]); hl(x + 3, y + 1, w - 2, mix(c[1], C('#3c6c80'), 0.25)); if (i % 6 === 0 && y < 62) hl(x + 1 + q, y - 1, w >> 1, c[2]); }
  if (!front) return; /* a branch rides past */ x = Math.round(wrap(-t * 21, 260) - 40); if (x < W && x > bedX(BED0, 60) && fld > 0.8) { y = 60 + Math.round(Math.sin(t * 2.2)); q = A('#a87478'); hl(x, y, 13, q); line(x + 4, y, x + 1, y - 3, q); line(x + 8, y, x + 11, y - 2, q); hl(x - 3, y + 1, 5, c[2]); } }
function wake(x, w) { if (fld < 0.3 || x < BED0 || x > BED1) return; var c = floodC()[2], i, q = t * 3 + x; hl(x - (w >> 1) - 1, 54, w + 2, c); for (i = 1; i < 4; i++) { hl(x - (w >> 1) - 2 - i * 2, 54 + i, 3, c, 0.9 - i * 0.18); hl(x + (w >> 1) + i, 54 + i, 2, c, 0.9 - i * 0.2); } px(x + (w >> 1) + 1, 52 - Math.round(Math.abs(Math.sin(q)) * 1.5), c); px(x - (w >> 1) - 2, 53 - Math.round(Math.abs(Math.cos(q)) * 1.5), c); }

/* ---------- a camel is built in a small index picture, then set down lit and shadowed ---------- */
var FW = 76, FH = 62, OX = 34, OY = 54, FB_ = new Uint8Array(FW * FH), SHD = new Uint8Array(W * 17), TOPY = new Int16Array(W), fx0, fx1, fy0, fy1, LX = 46;
function fnew() { FB_.fill(0); fx0 = FW; fx1 = 0; fy0 = FH; fy1 = 0; }
function fs(x, y, v) { x = Math.round(x) + OX; y = Math.round(y) + OY; if (x < 0 || y < 0 || x >= FW || y >= FH) return; FB_[y * FW + x] = v; if (x < fx0) fx0 = x; if (x > fx1) fx1 = x; if (y < fy0) fy0 = y; if (y > fy1) fy1 = y; }
function fr(x, y, w, h, v) { x = Math.round(x); y = Math.round(y); for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) fs(x + i, y + j, v); }
function fl_(x0, y0, x1, y1, th, v) { var n = Math.max(1, Math.ceil(Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0)))), i, x, y, k; for (i = 0; i <= n; i++) { x = Math.round(x0 + (x1 - x0) * i / n); y = Math.round(y0 + (y1 - y0) * i / n); for (k = 0; k < th; k++) fs(x + k - ((th - 1) >> 1), y, v); } }
function fsp(rows, map, x, y) { var i, j, r, v; for (j = 0; j < rows.length; j++) { r = rows[j]; for (i = 0; i < r.length; i++) if ((v = map[r.charAt(i)])) fs(x + i, y + j, v); } }
var COL_ = [];
function stamp(X, Y, pal, L, snow, late) {
  var i, j, v, p, c, col = COL_, top, sn, w1_ = R('#fafcff', L), w2_ = R('#c8d4f4', L), rx = late ? (X < LX ? 1 : -1) : N > U ? 1 : -1, x, y; col.length = 0;
  for (i = fx0; i <= fx1; i++) { x = X + i - OX; if (x < 0 || x >= W) continue; top = true; sn = 0; for (j = fy0; j <= fy1; j++) { v = FB_[j * FW + i]; if (!v) continue; y = Y + j - OY; if (y < 0 || y >= H) { top = false; continue; } c = col[v] || (col[v] = R(pal[v], L)); if (RIA > 0.05 && v !== 7 && (!FB_[j * FW + i + rx] || (RIA > 0.4 && !FB_[(j - 1) * FW + i]))) c = mix(c, RIM, RIA * 0.75); if (TOPL > 0.03 && !FB_[(j - 1) * FW + i]) c = mix(c, '#ffffff', TOPL); if (top) { if (y < TOPY[x]) TOPY[x] = y; if (snow > 0.1 && j < OY - 8) sn = i < OX + 12 ? Math.round(snow * (3.2 + 1.6 * hsh(i >> 1))) : 1; top = false; } if (sn > 0 && v !== 7) { c = sn > 1 || snow < 0.5 ? w1_ : w2_; sn--; } p = (y * W + x) * 3; fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; } }
}
/* shadow of the camel in the buffer, laid on the ground: long to the right at dusk, short by day, to the left by moon */
function shade(X, Y, up) { var lx = (U * 1.5 * SUN - N * 0.8 * MOON + D * 0.12), ly = U * SUN * 0.2 + N * MOON * 0.24 + D * 0.12 + 0.02, i, j, x, y, h; for (j = fy0; j <= fy1; j++) { h = OY - j + (up || 0); if (h < 0) h = 0; y = Math.round(Y + h * ly + 0.6) - 47; if (y < 0 || y > 16) continue; for (i = fx0; i <= fx1; i++) { if (!FB_[j * FW + i]) continue; x = Math.round(X + i - OX + h * lx); if (x >= 0 && x < W) SHD[y * W + x] = 1; } } }
function layShade() { var a = clamp(D * (0.2 + 0.32 * SUN) + U * (0.12 + 0.5 * SUN) + N * (0.14 + 0.36 * MOON), 0, 0.6) * (1 - 0.5 * w1.fog) * (1 - fld * 0.7), c = mix(mix(sandc(2, 0), '#4c4888', 0.45), SK[0], 0.3 * (U + N)), i, p = 47 * W * 3; for (i = 0; i < W * 17; i++, p += 3) if (SHD[i]) { fb[p] += (c[0] - fb[p]) * a; fb[p + 1] += (c[1] - fb[p + 1]) * a; fb[p + 2] += (c[2] - fb[p + 2]) * a; } }

/* ---------- camels ---------- */
/* 1 coat 2 light 3 shade 4 dark hair 5 far leg 6 muzzle 7 eye 8 blanket 9 trim 10 load 11 load light 12 strap 13 halter 14 nostril 15 load shade 16 second cloth; 20+ things */
var THING = { 20: '#e88c54', 21: '#ffcc98', 22: '#a8604c', 23: '#ffd048', 24: '#fff2a8', 25: '#d08c3c', 26: '#ffffff', 27: '#e8485c', 28: '#58405c', 29: '#58a8f8', 30: '#fff0d4', 31: '#d8b48c' };
function palette(a) { var p = [], i; for (i in THING) p[i] = THING[i]; for (i = 0; i < a.length; i++) p[i + 1] = a[i]; return p; }
/* s size, leg, P stride, off place behind the leader, top line of the back in body units */
var CAM = {
  A: { s: 1.36, leg: 15.2, P: 31, off: 0, tuft: 4, pal: palette(['#f0a45c', '#ffc884', '#cc7850', '#94504c', '#b0685c', '#ffdca8', '#48304c', '#2ca0a8', '#ffd468', '#e8586c', '#ff9088', '#fff0d0', '#e04058', '#7c4048', '#b83c5c', '#1c7890']), top: [[-9, 4], [-8, 6], [-6.5, 9], [-5.4, 13], [-4, 14], [-3, 12], [-1.6, 8.4], [1, 8.4], [2.4, 12], [3.4, 14.4], [4.8, 13.4], [6.4, 10], [8, 8.4], [9, 6]],
    head: ['..te.......', '.tttmm.....', 'ttmmmmmm...', 'tmmmmymmm..', '.mmrmmmmmo.', '.mmrmmlllll', '..mrrllllo.', '....llll...'] },
  B: { s: 1.34, leg: 16.8, P: 33, off: 46, tuft: 4, pale: 1, pal: palette(['#fff0dc', '#ffffff', '#dcc4c4', '#e0b890', '#bca4b4', '#ffffff', '#4c3858', '#e44c68', '#ffe07c', '#f4a848', '#ffcc70', '#a8586c', '#3c98d0', '#a8788c', '#c8783c', '#b8345c']), top: [[-9, 4], [-8, 7], [-7, 9.4], [-5.8, 13], [-4.6, 14.2], [-3.4, 12], [-2.2, 8], [1.6, 8], [2.8, 11.4], [4.2, 14.6], [5.6, 13], [6.8, 9.6], [8, 8], [9, 6]],
    head: ['..te.......', '.tmmmm.....', '.mmmmmmm...', '.mmmmyymm..', '..mmrmmmmm.', '..mmrmmlllo', '...mrrllll.', '.....lll...'] },
  C: { s: 1.2, leg: 10.8, P: 25, off: 122, tuft: 4, pal: palette(['#b4686c', '#d88c7c', '#8c4c64', '#643a54', '#744460', '#dca494', '#fff0d0', '#6c60d0', '#ffd860', '#58b478', '#88d494', '#fff0d0', '#ffc048', '#4c2c44', '#3c8c70', '#4c44a8']), top: [[-9.4, 5], [-8.6, 9.6], [-7.8, 11.4], [-6.4, 11.6], [-4.6, 9.8], [-3, 8.6], [-1.6, 8], [1, 8.2], [2.2, 12], [3.4, 14], [5, 13], [6.4, 10], [8, 8.4], [9.4, 6]],
    head: ['.tte......', 'tttttm....', 'tttmmmm...', 'tmmmmymm..', '.mmrmmmmm.', '.tmrmmllll', '.ttrrlllo.', '..tt.lll..'] },
  F: { s: 1.2, leg: 16, P: 30, off: 168, tuft: 4, pal: palette(['#e8cca8', '#fff0cc', '#c0a090', '#a87c70', '#a48880', '#fff6e4', '#48304c', '#4078d8', '#ffffff', '#dca058', '#ffd488', '#a86850', '#f08040', '#906860', '#b07848', '#2c58b0']), top: [[-9, 4], [-8, 7], [-6.8, 9], [-5.6, 11.6], [-4.4, 12], [-3.2, 10.6], [-2, 8], [1.4, 8], [2.6, 10.6], [3.8, 12.4], [5, 11.6], [6.4, 9.4], [8, 8], [9, 5.4]],
    head: ['..ee......', '.tmmm.....', '.mmmmmm...', '.mmmylmm..', '..mmrlmmm.', '..mmrmllll', '...mrrllo.', '.....ll...'] },
  E: { s: 1.42, leg: 13.6, P: 30, off: 215, tuft: 4, pal: palette(['#8c6480', '#b488a0', '#6c4868', '#4c3454', '#58405c', '#c09cac', '#fff0d0', '#f08848', '#fff0c8', '#e84c5c', '#fff0d4', '#58405c', '#58c8c0', '#382840', '#b43858', '#c05c40']), top: [[-9.4, 4], [-8.4, 8], [-7, 11], [-5.8, 13.6], [-4.4, 14.4], [-3, 13], [-1.6, 9], [1, 9], [2.2, 12.6], [3.6, 15], [5.2, 14], [6.6, 11.6], [8.2, 9.6], [9.4, 6]],
    head: ['.tttt......', 'ttttttt....', 'ttttttmm...', 'tmmtmymmm..', '.mmrmmmmm..', '.tmrmmlllll', '.ttrrllllo.', '.ttt.lll...'] },
  G: { s: 1.3, leg: 14.2, P: 29, off: 262, tuft: 4, pal: palette(['#e07c50', '#ffac74', '#b85c50', '#8c4450', '#a05458', '#dcd4d4', '#48304c', '#e058a0', '#ffe07c', '#f4ecdc', '#ffffff', '#58a870', '#58b478', '#84586c', '#ccbcc4', '#a83c80']), top: [[-9, 3.6], [-8, 6], [-6.8, 8.6], [-5.8, 11.6], [-4.8, 13], [-3.6, 11.4], [-2.2, 7.6], [1.2, 7.4], [2.6, 10], [4, 12.6], [5.2, 12.4], [6.6, 9.4], [8, 7.4], [9, 5]],
    head: ['..te.......', '.tmmmm.....', '.mmmmmmm...', '.mmmmymml..', '.mmrmmmlll.', '..mrmllllll', '..mrrllllo.', '....lllll..'] },
  K: { s: 0.82, leg: 9.4, P: 17, off: 82, tuft: 4, pal: palette(['#f0905c', '#ffbc84', '#d07458', '#94504c', '#b4685c', '#fff0d8', '#543450', '#fcc48c', '#fcc48c', '#fff', '#fff', '#fff', '#3ca8c8', '#a8606c', '#fff', '#fff']), top: [[-9, 6], [-8, 9], [-6, 11], [-5, 13.4], [-3.6, 13.4], [-2, 10], [1, 10], [2.6, 13.4], [4.2, 13.8], [6, 11], [8, 10], [9, 7]],
    head: ['.tte...', 'tmmmm..', 'mmmymm.', '.mrmllo', '.mrlll.', '...ll..'] }
};
var CID = ['A', 'B', 'K', 'C', 'F', 'E', 'G'], BIG = ['A', 'B', 'C', 'F', 'E', 'G'], HMAP = { t: 4, e: 3, m: 1, y: 7, r: 13, l: 6, o: 14 };
/* head pose: forward of the chest, height over the belly (third: over the ground) */
var HP = { w: [15.5, 13.5], u: [14.2, 16], l: [17.2, 8.6], x: [16.4, 9.8], g: [17.5, 4.4, 1], s: [16.2, 4.4, 1] };
function headAt(a) { var k = CAM[a.id], q = HP[a.hd] || HP.w, s = k.s, hf = hgt(k, a.d)[1]; return a.id === 'K' ? [q[0] * 0.8, q[2] ? q[1] - 0.6 : hf + q[1] * 0.8] : [q[0] * (0.5 + s * 0.5), q[2] ? q[1] : hf + q[1] * s]; }
function hgt(k, d) { return [lerp(k.leg, 0.6, sm((d - 0.4) / 0.6)), lerp(k.leg, 0.8, sm(d * 1.8))]; }
function legIK(x0, y0, x1, y1, len, bend, near, s, up) {
  var dx = x1 - x0, dy = y1 - y0, d = Math.sqrt(dx * dx + dy * dy), h = Math.sqrt(Math.max(0, len * len / 4 - d * d / 4)), kx = 0, ky = 0, v = near ? 1 : 5, big = s > 1; h *= 0.3 + 0.5 * up; kx = (x0 + x1) / 2 + bend * h * dy / (d || 1); ky = (y0 + y1) / 2 - bend * h * dx / (d || 1); ky = Math.min(ky, -1);
  fl_(x0, y0, kx, ky, big ? 4 : 3, v); fl_(kx, ky, x1, y1 - 1, big ? 3 : 2, v); if (near) { fl_(x0 - 1, y0 + 2, kx - 1, ky, 1, 3); if (big) { fl_(kx - 1, ky + 1, x1 - 1, y1 - 2, 1, 3); fr(kx, ky - 1, 2, 2, 2); } } if (big) fr(x1 - 1, y1 - 1, 4, 2, near ? 3 : 5); else fr(x1 - 1, y1, 3, 1, near ? 3 : 5);
}
function gaitX(ph, P) { ph -= Math.floor(ph); var du = 0.62, st = P * du; return ph < du ? [st / 2 - ph * P, 0] : [-st / 2 + st * sm((ph - du) / (1 - du)), Math.sin((ph - du) / (1 - du) * PI)]; }
function camel(a) {
  var k = CAM[a.id], s = k.s, h = hgt(k, a.d), hr = h[0], hf = h[1], u, y, b, tp, i, j, x0 = Math.round(-9 * s), x1 = Math.round(9 * s), n, ph = a.ph, am = a.am, bob = Math.round(am * 0.9 * Math.abs(Math.sin(ph * TAU))), kk = a.id === 'K', dn = a.d > 0.6, br = dn && Math.sin(t * 1.1 + a.o) > 0.4 ? 1 : 0, leg = k.leg + 2 * s + 0.35, w, q, sk = a.shk > 0 ? Math.sin(t * 17 + a.o) * Math.min(1, a.shk * 1.6) : 0, wv = WD * (0.75 + 0.25 * Math.sin(t * 3.1 + a.o));
  fnew(); hr += bob; hf += bob;
  function lg(far, fore) { var p = ph + (far ? 0.5 : 0) + (fore ? 0 : 0.06), q = gaitX(p, k.P), X = (fore ? 6 : -6.2) * s + (far ? (fore ? -2 : 2.4) * s : 0), fx = X + q[0] * am + (fore ? 0.6 : -0.8) * s, fy = -q[1] * am * 2.6 * s; legIK(X, -((fore ? hf : hr) + 2 * s), fx, fy, leg, fore ? 1 : -1, !far, s, q[1] * am); }
  if (!dn) { lg(1, 0); lg(1, 1); }
  /* tail: swings, streams forward under the belly side in a following wind */
  for (i = 0; i < 8 * s; i++) { u = x0 - 0.6 - 0.5 * Math.sin(t * 1.4 + a.o) * i / 5 + wv * i * 0.12; y = -(hr + 6 * s) + i; if (y > -1) break; fs(u, y, i > 4.5 * s ? 4 : 3); if (i > 4.5 * s || s > 1) fs(u - 1, y, 4); }
  /* neck: down from the chest and up to the head */
  var hx = a.hx + (am > 0.3 ? 0.9 * Math.sin(ph * TAU * 2 + 0.6) : 0) + sk * 2, hy = a.hy + bob * 0.5, p0x = 6.6 * s, p0y = -(hf + 5.4 * s), p2x = hx, p2y = -hy, up = clamp((p0y - p2y) / 8, -1, 1), p1x = p0x + (4.5 + 1.5 * up) * s, p1y = p0y + (2.4 + up) * s - (up < 0 ? -up * 1.5 : 0), nx, ny, th, bx = 0, by = 0; if (a.hd === 's') p1y = Math.min(p1y, -3);
  n = Math.round(18 * Math.max(1, s)); for (i = 0; i <= n; i++) { j = i / n; nx = (1 - j) * (1 - j) * p0x + 2 * j * (1 - j) * p1x + j * j * p2x; ny = (1 - j) * (1 - j) * p0y + 2 * j * (1 - j) * p1y + j * j * p2y; th = lerp(5.8, 3.3, j) * s * (kk ? 1.1 : 1); w = Math.round(th); fr(nx - th / 2, ny - th / 2, w, w, 1); fs(nx - th / 2, ny - th / 2, 2); fs(nx - th / 2 + 1, ny - th / 2, 2); fs(nx + th / 2 - 1, ny + th / 2 - 1, 3); if (j > 0.42 && !bx) { bx = nx + th * 0.3; by = ny + th / 2; }
    if (!kk) { q = a.id === 'E' ? 4 : a.id === 'F' || k.pale ? 1 : 2; if (j < 0.86) for (y = 0; y < q; y++) if (hsh(i * 3 + y * 7) > 0.25) fs(nx + th / 2 - 0.5 + (y ? wv * 0.8 : 0), ny + th / 2 + y - 0.5, 4); if (a.id !== 'F' && i > n * 0.5) fs(nx - th / 2, ny - th / 2 - (a.id === 'E' ? 1 : 0), 4); } }
  /* trunk with the humps: light back, shaded belly, rounded flank */
  for (u = x0; u <= x1; u++) { b = -lerp(hr, hf, (u - x0) / (x1 - x0)); i = u / s; b -= i < -7 ? 2.6 * s : i > 7.6 ? 1.7 * s : i < 0 ? 0.8 : 0; n = poly(k.top, i); if (n > 9.5) n += (n - 9.5) / 5 * 0.5 * am * Math.sin(ph * TAU * 2 - 0.7); tp = b - n * s - br * (i > -5 && i < 5 ? 1 : 0); b = Math.round(b); tp = Math.round(tp); w = Math.round(n > 9.5 ? sk : 0); for (y = tp; y < b; y++) fs(u + (y < tp + 4 ? w : 0), y, y < tp + 2 ? 2 : y >= b - (kk ? 1 : 3) ? 3 : i < -7.4 ? 3 : i > 4.6 && i < 6 && y > b - 7 * s ? 2 : 1); if (!k.pale && !kk && !dn && hsh(u * 1.7) > (a.id === 'E' ? 0.15 : 0.4)) { fs(u, b, i > 3 || a.id === 'E' ? 4 : 3); if (a.id === 'E' && u & 1) fs(u, b + 1, 4); }
    if (n > (k.pale ? 10 : a.id === 'F' ? 10.8 : 11.6)) { fs(u + w, tp, 4); if (n > (k.pale ? 11.6 : 12.6)) fs(u + w, tp + 1, 4); if ((u & 1) && s > 1) fs(u + w + wv, tp - 1, 4); } }
  if (!dn) { lg(0, 0); lg(0, 1); fr(-7.6 * s, -(hr + 5.4 * s), 6, 5, 1); fr(-7 * s, -(hr + 5.4 * s), 3, 2, 2); fr(4.6 * s, -(hf + 4.4 * s), 5, 4, 1); } else { /* folded legs under the body */ i = Math.round(s); fr(-7.4 * s, -2 * s, 8 * s, 2 * i, 1); fr(-7.4 * s, -1, 9 * s, 1, 3); fr(4 * s, -2 * s, 6 * s, 2 * i, 1); fr(4 * s, -1, 6.6 * s, 1, 3); }
  b = -Math.round((hr + hf) / 2); a.seat = b - Math.round(8 * s) - br; a.sway = am * Math.sin(ph * TAU * 2) * 1.2 + wv * 1.4 + a.ring; if (!kk) LOADS[a.id](a, a.seat, dn ? 7 : 10, Math.round(a.sway), wv);
  /* breast strap, bell under the neck */ HMAP.y = a.sh > 0.5 ? 3 : 7;
  if (!kk) { n = Math.round(a.sway * 0.8); fs(bx - 1, by, 12); fs(bx, by, 12); if (a.id === 'A') { fr(bx - 1 + n, by + 1, 3, 1, 23); fr(bx - 2 + n, by + 2, 5, 2, 23); fr(bx - 2 + n, by + 2, 1, 2, 24); fr(bx - 2 + n, by + 4, 5, 1, 25); fs(bx + n, by + 5, 28); } else { fr(bx - 1 + n, by + 1, 3, 2, 23); fs(bx - 1 + n, by + 1, 24); fr(bx - 1 + n, by + 3, 3, 1, 25); } } else { fs(bx, by, 13); fs(bx, by + 1, 23); }
  /* head */ fsp(k.head, HMAP, Math.round(p2x) - (kk ? 2 : 3), Math.round(p2y) - (kk ? 3 : 4)); q = Math.round(p2x); y = Math.round(p2y); if (a.chew && Math.sin(t * 5 + a.o) > 0) fr(q + (kk ? 2 : 3), y + (kk ? 3 : 4), 3, 1, 6);
  if (a.id === 'A') { fr(q - 2, y - 6, 2, 2, 27); fs(q - 1 + wv * 2, y - 7, 27); fs(q + wv * 2, y - 7, 23); } if (a.id === 'G') { fs(q - 1, y + 1, 9); fs(q - 1, y + 3, 9); }
  a.mx = q + 5; a.my = y + 1; a.nx = q + 7;
}
/* what each one carries: j the saddle line between the humps, w how far the rug hangs, n how far hanging things swing */
function rug(j, w, l, r, pat) { var x, y; for (y = 0; y < w; y++) for (x = l; x <= r; x++) fs(x, j + y, y === 0 || y === w - 1 || x === l || x === r ? 9 : pat(x - l, y)); }
var LOADS = {
  A: function (a, j, w, n) { fr(-13, j + 1, 5, 5, 10); fr(-13, j + 1, 5, 1, 11); fr(-13, j + 5, 5, 1, 15); fr(-11, j + 1, 1, 5, 12); rug(j, w, -6, 6, function (x, y) { var q = Math.abs((x % 6) - 3) + Math.abs(y - 4); return q === 0 ? 26 : q === 2 ? 9 : y > 6 ? 16 : 8; }); if (w > 8) for (var i = -6; i < 7; i += 2) { fs(i + (n > 1 ? 1 : 0), j + w, 27); fs(i + (n > 1 ? 1 : 0), j + w + 1, 27); } fr(-5, j - 2, 9, 2, 10); fr(-5, j - 2, 9, 1, 11); },
  B: function (a, j, w) { rug(j, w, -7, 7, function (x, y) { return (x + y) % 4 === 0 ? 16 : 8; }); fr(-9, j + 2, 7, 7, 10); fr(-9, j + 2, 7, 1, 11); fr(-9, j + 8, 7, 1, 15); fr(-7, j + 2, 1, 7, 12); fr(-4, j + 2, 1, 7, 12); fs(-6, j + 5, 23); fs(-5, j + 5, 23); fr(2, j + 2, 7, 7, 10); fr(2, j + 2, 7, 1, 11); fr(2, j + 8, 7, 1, 15); fr(4, j + 2, 1, 7, 12); fr(7, j + 2, 1, 7, 12); fs(5, j + 5, 23); fs(6, j + 5, 23); fr(-4, j - 3, 8, 3, 29); fr(-4, j - 3, 8, 1, 26); fr(-2, j - 3, 1, 3, 26); fr(1, j - 3, 1, 3, 26); },
  C: function (a, j, w, n) { rug(j, w - 1, -5, 5, function (x, y) { return y === 2 || y === 6 ? 30 : y === 4 ? 16 : 8; }); fr(-11, j + 2, 6, 6, 10); fr(-10, j + 1, 4, 1, 11); fr(-11, j + 2, 6, 1, 11); fr(-11, j + 7, 6, 1, 15); fs(-8, j + 0, 12); fr(-9, j + 3, 1, 4, 15); /* pots */ fs(7, j + 2, 12); fs(7, j + 3, 12); fr(6 + n, j + 4, 4, 1, 22); fr(5 + n, j + 5, 6, 3, 20); fr(5 + n, j + 5, 2, 2, 21); fr(6 + n, j + 8, 4, 1, 22); fs(-3 + n, j + 8, 12); fr(-5 + n, j + 9, 5, 1, 21); fr(-5 + n, j + 10, 5, 2, 20); fr(-4 + n, j + 12, 3, 1, 22); },
  F: function (a, j, w) { rug(j, w - 1, -5, 5, function (x, y) { return (y + Math.abs((x % 4) - 2)) % 4 === 2 ? 9 : 8; }); function bask(x) { var i, y; for (y = 0; y < 5; y++) for (i = 0; i < 6; i++) fs(x + i, j + 3 + y, y === 0 ? 11 : (i + y) & 1 ? 10 : 15); fr(x + 1, j, 4, 3, 26); fr(x + 1, j + 1, 4, 1, 29); fr(x + 2, j - 1, 2, 1, 29); } bask(-10); bask(3); fr(-4, j - 1, 7, 1, 11); },
  E: function (a, j, w, n) { var i; rug(j, w, -6, 6, function (x, y) { return y === 7 ? 16 : 8; }); function roll(x, y, L, c) { fr(x, y, L, 4, c); fr(x, y, L, 1, 11); fr(x, y + 3, L, 1, 15); fr(x + L - 1, y, 1, 4, 11); fr(x, y, 1, 4, 11); } roll(-13, j + 3, 11, 10); roll(2, j + 3, 10, 10); roll(-6, j - 4, 12, 16); fr(-3, j - 4, 1, 5, 12); fr(3, j - 4, 1, 5, 12); if (w > 8) for (i = -6; i < 7; i += 3) fs(i + (n > 1 ? 1 : 0), j + w, 9); },
  G: function (a, j, w, n) { rug(j, w, -5, 5, function (x, y) { return y === 2 || y === 6 ? 9 : (x + (y > 4 ? 2 : 0)) % 4 === 2 ? 26 : y > 6 ? 16 : 8; }); fr(-12, j, 7, 6, 10); fr(-12, j, 7, 2, 11); fr(-12, j + 5, 7, 1, 15); fr(-10, j, 1, 6, 12); fr(-7, j, 1, 6, 12); fs(5, j + 1, 12); fr(4 + n, j + 2, 3, 2, 25); fr(3 + n, j + 4, 5, 4, 25); fr(3 + n, j + 4, 1, 3, 31); fr(4 + n, j + 8, 3, 1, 22); fr(-3, j - 2, 6, 2, 11); fr(-3, j - 1, 6, 1, 15); }
};
function lampAt(x) { var i, l = 0, d, q; for (i = 0; i < S.lp.length; i++) { q = S.lp[i]; d = Math.abs(q[0] - x) / 26; if (d < 1) l = Math.max(l, (1 - d) * q[2]); } return l * (1 - D * 0.6); }
function addp(x, y, r, g, b, a) { if (x < 0 || x >= W || y < 0 || y >= H) return; var p = (y * W + x) * 3; fb[p] = Math.min(255, fb[p] + r * a); fb[p + 1] = Math.min(255, fb[p + 1] + g * a); fb[p + 2] = Math.min(255, fb[p + 2] + b * a); }
function groundPool(x, w, a) { var y, i, h; for (y = 50; y < 63; y++) { h = w * Math.sqrt(Math.max(0, 1 - Math.pow((y - 57) / 7.5, 2))); for (i = Math.ceil(-h); i <= h; i++) addp(Math.round(x + i), y, 255, 176, 84, a * (1 - Math.abs(i) / (h + 1)) * 0.62); } }
/* small lanterns hang behind the saddles and swing with the step */
function lampPos(a) { return [Math.round(a.sx - 9 * CAM[a.id].s - 3 + a.sway * 0.9), 57 + a.dy + a.seat + 9]; }
function lantern(x, y) { var f = R('#58405c', 0); x = Math.round(x); vl(x, y - 3, 2, f); hl(x - 1, y - 1, 3, f); rect(x - 1, y, 3, 3, '#fff0a0'); px(x - 1, y + 1, '#ffc850'); px(x + 1, y + 2, '#ffc850'); hl(x - 1, y + 3, 3, f); }

/* ---------- what falls and blows ---------- */
function falling() {
  var i, q, n, x, y, a, c = mix(SK[2], '#ffffff', 0.72), c2 = mix(SK[1], '#ffffff', 0.45), j, sf, v, X;
  a = pr.rain; for (i = 0; i < 40 * a; i++) { q = t + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * 142 - 14 + q * 12; y = q * 66; for (j = 0; j < 3; j++) vl(x - j * 0.5, y - j * 2, 2, i & 1 ? c : c2, 0.62 - j * 0.14); }
  a = pr.downpour; for (i = 0; i < 66 * a; i++) { q = t * 1.55 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * W; y = q * 74 - 10; vl(x, y, 9, i & 1 ? c : c2, 0.48); }
  a = Math.max(pr.downpour, pr.rain * 0.35); if (a > 0.05) for (i = 0; i < 36 * a; i++) { q = t * 1.3 + hsh(i * 4.3); n = Math.floor(q); q -= n; x = Math.floor(hsh(i * 3.3 + n * 2.3) * W); if (i % 3 === 0 && TOPY[x] < 60) { if (q < 0.4) { px(x - 1 - Math.round(q * 4), TOPY[x] - 1 - Math.round(q * 3), c, 0.8); px(x + 1 + Math.round(q * 4), TOPY[x] - 1 - Math.round(q * 2), c, 0.8); } continue; } y = 50 + Math.floor(hsh(i * 7.1 + n * 1.7) * 13); if (y < 58 && (TOPY[x] < 60 || fld < 0.5)) continue; if (q < 0.3) vl(x, y - 1, 2, c, 0.8); else hl(x - 1 - Math.round(q * 2), y, 3 + Math.round(q * 4), c, 0.6 * (1 - q)); }
  a = pr.sleet; for (i = 0; i < 46 * a; i++) { q = t * (i & 1 ? 0.85 : 0.5) + hsh(i * 3.7); n = Math.floor(q); q -= n; x = hsh(i * 5.9 + n * 1.3) * 148 - 22 + q * 22; y = q * 62; if (i & 1) { vl(x, y, 2, c, 0.7); vl(x - 1, y - 2, 1, c, 0.5); } else rect(x, y, 2, 2, '#f4f8ff', 0.9); }
  a = pr.snow; for (i = 0; i < 62 * a; i++) { q = hsh(i * 3.9) + t * (0.1 + 0.07 * hsh(i * 2)); n = Math.floor(q); q -= n; x = wrap(hsh(i * 9.7 + n) * W + Math.sin(t * 0.7 + i) * 3 + q * 14, W); y = Math.round(q * (i % 4 ? 63 : 52)); rect(Math.round(x), y, i % 3 ? 1 : 2, i % 3 ? 1 : 2, '#ffffff'); }
  /* hail rings off humps, chests and pots, then off the ground */
  a = pr.hail; for (i = 0; i < 44 * a; i++) { q = t * 0.72 + hsh(i * 4.7); n = Math.floor(q); q = (q - n) / 0.72; x = hsh(i * 7.3 + n * 2.1) * W; X = Math.floor(x); v = hsh(i + n * 5) - 0.5; sf = i % 3 && TOPY[X] < 60 ? TOPY[X] - 1 : 56 + Math.floor(hsh(i * 3 + n) * 7); if (q < 0.4) y = sf - (0.4 - q) * 130; else if (q < 0.85) { j = (q - 0.4) / 0.45; y = sf - Math.sin(j * PI) * 8; x += v * 18 * j; } else { j = (q - 0.85) / 0.54; x += v * (18 + 10 * j); y = sf < 54 ? sf + j * j * 40 : sf - Math.max(0, Math.sin(j * 2 * PI)) * 3; if (y > 60 && sf < 54) continue; } rect(Math.round(x), Math.round(y), 2, 2, '#ffffff'); }
  if (S.ha > 0.02) for (i = 0; i < 100 * S.ha; i++) { y = 50 + Math.floor(hsh(i * 8.1) * 13); x = Math.round(wrap(hsh(i * 3.3) * 170 - CX * rf(y), 170) - 20); if (x < 0 || x >= W || y < 58 && TOPY[x] < 60) continue; rect(x, y, i % 3 ? 1 : 2, 1, '#ffffff', 0.95); }
}
/* sand running along the ground with the wind, in long low waves */
function sandRun(front) { var a = (front ? 0.75 : 1) * clamp((WD - 0.55) * 1.7, 0, 1) * DRY, i, j, x, y, L, c, s = w1.storm; if (a < 0.03) return; c = mix(sandc(3, 0), SK[2], 0.45); for (i = front ? 0 : 1; i < 12 + 9 * s; i++) { if (front ? i % 5 : !(i % 5)) continue; L = 16 + Math.floor(hsh(i * 3) * 26); x = wrap(hsh(i * 7) * 190 + S.sr * (1 + 0.5 * hsh(i * 5)) - CX, 190) - 40; y = 49 + (i * 5) % 14 - (s > 0.3 && i > 12 ? 8 : 0); for (j = 0; j < L; j += 2) hl(Math.round(x + j), Math.round(y + 1.2 * Math.sin((x + j) * 0.09 + i)), 2, c, a * (0.55 + 0.2 * s) * Math.sin(j / L * PI)); } }
/* tumbleweed: a torn tangle of twigs, rolling and hopping before the wind */
var WEED = [['...aab...', '.aa..bab.', 'ab.ab..a.', 'a.ac.ab.b', '.bab.c..a', 'a..cab.ab', '.ab..aba.', '..babb...'], ['..ab.aa..', '.a.bb..a.', 'ab.a.ca.b', '.bac..b.a', 'a..bcab.b', 'ba.a.b.a.', '.ab.aa.b.', '...bb.a..'], ['...ba.ab.', '.aab.a..a', 'a..cab.ab', 'b.ab..ca.', '.a..bab.b', 'ab.ac..a.', '.b.a.bab.', '..aab....']];
function weeds() { var i, q, x, y, r, j, u, P, a, c, d, e; if (S.we < 0.02) return; c = A('#d8a468', 0); d = A('#a87864', 0); e = A('#f8d49c', 0); for (i = 0; i < 2; i++) { P = 13 + i * 6; if (i === 1 !== weeds.b) continue; q = wrap(t / P + hsh(i * 7.7), 1); if (S.wq[i] === undefined) S.wq[i] = 0; if (q < 0.03) S.wq[i] = S.we > 0.5 && (i === 1 || S.pg === 'windy') ? 1 : 0; if (!S.wq[i]) continue; x = Math.round(-10 + q * 150); y = [60, 52, 62][i] - 7 - Math.round(Math.abs(Math.sin(t * 2.3 + i * 2)) * (i === 1 ? 3 : 6)); r = WEED[Math.floor(t * 5 + i) % 3]; for (j = 0; j < 8; j++) for (u = 0; u < 9; u++) { a = r[j].charAt(u); if (a !== '.') px(x + u, y + j + (i === 1 ? 1 : 0), a === 'a' ? c : a === 'b' ? d : e); } } }
var NM = null;
function growNoise() { NM = new Float32Array(256 * 64); var x, y, o, v, f, a; function g(x, y, p, s) { var i = Math.floor(x), j = Math.floor(y), u = x - i, w = y - j; u = u * u * (3 - 2 * u); w = w * w * (3 - 2 * w); function h(i, j) { return hsh((i % p) * 1.7 + j * 37.3 + s); } return lerp(lerp(h(i, j), h(i + 1, j), u), lerp(h(i, j + 1), h(i + 1, j + 1), u), w); } for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { v = 0; f = 1 / 32; a = 0.5; for (o = 0; o < 4; o++) { v += a * g(x * f, y * f * 1.7, 256 * f, o * 9); f *= 2; a *= 0.5; } NM[y * 256 + x] = v / 0.94; } }
/* the wall of dust: one mass that comes up from behind, torn front, slow rolling folds, open sky left low ahead */
function dustWall(a) { if (a < 0.01) return; if (!NM) growNoise(); var x, y, e, v, p, c, b = [mix(SK[0], '#6c3c50', 0.1), SK[0], mix(SK[0], SK[1], 0.3), mix(SK[0], SK[1], 0.62), mix(SK[1], SK[2], 0.3)], s1 = Math.floor(S.dw * 5), s2 = Math.floor(S.dw * 9), edge = lerp(200, 22, sm(a)), i, r1, r2, X; for (y = 0; y < 50; y++) { r1 = y * 256; r2 = ((y + 23) & 63) * 256; for (X = 0, p = (y * W + W - 1) * 3; X < W; X++, p -= 3) { v = NM[r1 + (((X >> 1) + y + (y >> 1) + s1) & 255)] * 0.6 + NM[r2 + (((X * 3 >> 2) - y + s2) & 255)] * 0.4; e = X - edge - (y > 14 ? (y - 14) * 1.7 : (y - 14) * 1.2) + (v - 0.5) * 74; if (e < 0) continue; i = Math.floor((v - 0.26) * 8.2 + (e < 5 ? 1.4 : e < 11 ? 0.6 : 0) - y * 0.012); c = b[i < 0 ? 0 : i > 4 ? 4 : i]; fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; } } }
/* fog: soft banks between the layers, and a sea of mist on the ground with a torn, slowly heaving surface */
function fogBank(y0, y1, a, sd) { if (a < 0.02) return; if (!NM) growNoise(); var y, x, p, q, c = HZC, m = (y0 + y1) / 2, hh = (y1 - y0) / 2, s = Math.floor(S.cl * (1.4 + sd) + CX * (0.2 + sd * 0.1)); for (y = y0; y < y1; y++) { q = 1 - Math.abs(y - m) / hh; for (x = 0, p = y * W * 3; x < W; x++, p += 3) { var v = a * q * clamp((NM[((y + sd * 11) & 63) * 256 + ((x + s) & 255)] - 0.22) * 2.4, 0, 1); fb[p] += (c[0] - fb[p]) * v; fb[p + 1] += (c[1] - fb[p + 1]) * v; fb[p + 2] += (c[2] - fb[p + 2]) * v; } } }
/* in the storm sand streams through the air in long pale waves, in front of everything */
function veil(a) { if (a < 0.02) return; if (!NM) growNoise(); var x, y, p, v, c = mix(SK[1], SK[2], 0.45), s = Math.floor(t * 46), r, o; for (y = 26; y < H; y++) { r = ((y * 3 >> 1) & 63) * 256; o = s - (y >> 1) * 3; for (x = 0, p = y * W * 3; x < W; x++, p += 3) { v = NM[r + (((x - o) >> 1) & 255)]; v = v < 0.44 ? 0.06 : v < 0.58 ? 0.2 : 0.34; v *= a * Math.min(1, (y - 25) / 8); fb[p] += (c[0] - fb[p]) * v; fb[p + 1] += (c[1] - fb[p + 1]) * v; fb[p + 2] += (c[2] - fb[p + 2]) * v; } } }
function mistSea(yb, h, y1, a, sd, f) { if (a < 0.02) return; var x, y, T, u, v, c = mix(HZC, SK[2], 0.35), hi = mix(SK[2], '#ffffff', 0.35 * (1 - U * 0.5)), k; for (x = 0; x < W; x++) { u = x + CX * f; T = Math.round(yb - h * (n1(u / 23 - t * 0.12, sd) + 0.4 * n1(u / 7 + t * 0.2, sd + 2) - 0.5) + (1 - sm(a)) * 14); for (y = T; y < y1; y++) { v = y - T; k = a * (v < 1 ? 0.5 : v < 3 ? 0.72 : 0.84); px(x, y, v < 2 ? hi : c, k); } } }
function cloudShade(a) { var k, i, d, q; if (a < 0.03) return; for (k = 0; k < 2; k++) { q = Math.round(wrap(k * 125 - S.cs - CX * 0.4, 250) - 74); for (i = 0; i < 72; i++) { d = a * sm(Math.min(i, 71 - i) / 9); vl(q + i, 38, H - 38, '#4858a8', 0.36 * d); } } }
function mirror() { var a = clamp(wet * 0.4 * (1 - fld) + fld * 0.32 + slu * 0.12, 0, 0.6), y, x, p, q, so, x0, x1; if (a < 0.05) return; for (y = 59; y < H; y++) { so = Math.round(Math.sin(y * 1.9 + t * 1.6) * (0.5 + fld)); for (x = 2; x < 126; x++) { q = ((58 - (y - 58) * 3) * W + x + so) * 3; p = (y * W + x) * 3; fb[p] += (fb[q] - fb[p]) * a; fb[p + 1] += (fb[q + 1] - fb[p + 1]) * a; fb[p + 2] += (fb[q + 2] - fb[p + 2]) * a; } } }
/* sand (or snow) banked up against what lies in the wind's way */
function drifts(front) { var i, q, x, u, h, k, l = mix(sandc(3, 0), '#fffbe8', 0.3), m = mix(sandc(3, 0), sandc(0, 0), 0.4), s = mix(sandc(2, 0), sandc(1, 0), 0.15), g; for (i = 0; i < S.df.length; i++) { q = S.df[i]; x = Math.round(q.x - CX); if (q.g < 0.04 || x < -40 || x > W + 40) continue; g = q.g * q.s; for (u = -30; u < 20; u++) { if (front) { h = u < -12 || u > 19 ? 0 : g * poly([[-12, 1], [-6, 3], [1, 4.6], [6, 3.2], [12, 1.6], [19, 0.6]], u + 3 * hsh(i * 3)) + 1.4 * n1(u / 3.4, 7 + i) - 0.7; } else { h = u < -7 ? 15 * g * Math.pow((u + 30) / 23, 1.6) : 15 * g * Math.max(0, 1 - (u + 7) / 9); h += n1(u / 5, 9 + i) - 0.5; } h = Math.round(h); if (h < 1) continue; vl(x + u, 58 - h, h, u < -7 || front ? m : s); px(x + u, 58 - h, l); if (!front && h > 3 && u < -7) { k = Math.round(h * 0.35); vl(x + u, 58 - k, k, mix(m, s, 0.5)); if (h > 6 && ((u + i * 3) & 3) === 0) px(x + u, 58 - h + 3, mix(m, s, 0.4)); } if (front && h > 2) hl(x + u, 57, 1, mix(m, s, 0.6)); } } }

/* ---------- the string ---------- */
/* x along the way of each camel; the eye (CX) goes with the string and drifts along it */
W3.add({ id: 'desertcaravan', name: 'Desert Caravan', how: 'Six big two-humped camels, no two alike, and a calf walk roped together through a high cold desert, past knife-edged dunes, wind-carved rocks, an arch, a ruined fort and a pool under golden poplars, while the eye drifts slowly along the string: sand smoke and tumbleweed in the wind, flowers after the rain, a flooded river bed, thin snow on the shaded slopes, lanterns behind the saddles at night, and all of them down with necks low when the sandstorm comes',
  ev: [{ id: 'meteor', mean: 500, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var a = env(e.p, 0.15, 0.6), i; for (i = 0; i < 12; i++) ep(62 - e.p * 36 + i, 5 + e.p * 9 - i * 0.24, i < 2 ? '#ffffff' : '#b8c8ff', a * (1 - i / 12)); } }],
  draw: function (c, o) {
    var pg = o.page || (o.wx === 'clear' ? (o.wind > 20 ? 'windy' : 'clear') : o.wx), hr = HOUR[o.tod] || 0, first = !c.st.jdc3; if (!SC[pg]) pg = 'clear'; t = c.t; dt = Math.min(0.1, c.dt || 0);
    if (first) c.st.jdc3 = { w: {}, pr: {}, h: [0, 0, 0], pg: pg, hr: hr, tw: 99, v: 1e-9, hx: 0, pp: 0, m: {}, b0: 1e6, b1: 1e6 + 60, fp: [], df: [], lp: [], wq: [], sl: { age: 6.5, k: -1, id: 0 }, sln: 9, fx: { age: 99, k: -1 }, fxn: 16, dd: { age: 99, x: 0 }, ddn: 12, eg: 0, cs: 40, sr: 0, dw: 40, cl: 0, rb: 0, rw: 0, rt: 0, fq: 2.5, fa: 0, fn: 0, mi: 0, we: 0, bl: 0, hl: 0, ck: '', mt: 99, a: {} };
    S = c.st.jdc3; if (S.pg !== pg) { if (/rain|downpour|hail|sleet/.test(S.pg) && S.tw > 6 && (pg === 'clear' || pg === 'partly')) { S.rw = 1; S.rt = 0; } else if (pg !== 'clear' && pg !== 'partly') S.rw = 0; S.pg = pg; S.tw = 0; } S.tw += dt; S.hr = hr;
    weights(pg, hr, first); mood(pg, hr, first); march(pg, hr, first); events(pg, hr, first); paint(pg, hr);
  }
});
function weights(pg, hr, first) {
  var i, n, q, sum = 0; w1 = S.w; pr = S.pr; for (i = 0; i < 12; i++) { n = PN[i]; if (first) w1[n] = pr[n] = n === pg ? 1 : 0; w1[n] = n === pg ? Math.min(1, w1[n] + dt / 10) : Math.max(0, w1[n] - dt / 10); sum += w1[n]; } for (i = 0; i < 12; i++) { n = PN[i]; w1[n] /= sum; pr[n] = n === pg ? (S.tw > 3.2 ? Math.min(1, pr[n] + dt / 8) : pr[n]) : Math.max(0, pr[n] - dt / 6); }
  if (first) S.h[hr] = 1; for (i = 0; i < 3; i++) S.h[i] = clamp(S.h[i] + (i === hr ? dt : -dt) / 9, 0, 1); q = S.h[0] + S.h[1] + S.h[2]; D = sm(S.h[0] / q); U = sm(S.h[1] / q); N = sm(S.h[2] / q); q = D + U + N; D /= q; U /= q; N /= q;
}
function mood(pg, hr, first) {
  var i, q, n, a; function go(k, to, up, dn, dly) { if (first) S[k] = to; else if (S[k] < to) { if (S.tw > (dly || 0)) S[k] = Math.min(to, S[k] + dt / up); } else S[k] = Math.max(to, S[k] - dt / dn); return S[k]; }
  cv = go('cv', pg === 'snow' ? 1 : 0, 14, 13, 5); slu = go('slu', pg === 'sleet' ? 1 : 0, 12, 12, 5); fld = go('fld', pg === 'downpour' ? 1 : 0, 13, 13, 4); wet = go('wet', { rain: 1, downpour: 1, sleet: 0.6, hail: 0.15 }[pg] || 0, 10, 15, 4); go('ha', pg === 'hail' ? 1 : 0, 10, 12, 5);
  go('bl', pg === 'rain' ? 1 : pg === 'downpour' ? 0.5 : 0, 22, /snow|sleet|storm|hail/.test(pg) ? 9 : 70, 8); go('mi', pg === 'clear' && hr === 0 ? 1 : 0, 6, 4, 6); go('we', pg === 'windy' || pg === 'storm' ? 1 : 0, 4, 1e9, 3); if (S.we > 0.5 && pg !== 'windy' && pg !== 'storm') S.we = 0.4;
  WD = mixw(function (e) { return e.w; }); HZ = mixw(function (e) { return e.z; }); SUN = mixw(function (e) { return e.u; }); MOON = mixw(function (e) { return e.m; }); DRY = clamp(1 - wet * 1.6 - slu * 2 - fld, 0, 1) * (1 - 0.6 * cv) * (1 - w1.fog);
  SK = [0, 1, 2].map(function (m) { return mixc(function (e) { return [e.s[0][m], e.s[1][m], e.s[2][m]]; }); }); AMB = mixc(function (e) { return e.a; }); DAMB = mixc(function (e) { return e.r; }); HZC = mix(SK[1], SK[2], 0.6); LC = {}; RC = {};
  RIM = N > 0.5 ? C('#d4e2ff') : mix(SK[2], '#fff0b8', 0.4); RIA = Math.max(U * SUN * 0.95, N * MOON * 0.7); TOPL = 0; S.late = 0;
  if (pg === 'lightning') { S.fq -= dt; if (S.fq <= 0) { S.fn++; S.fq = 5.2 + hsh(S.fn) * 2.2; S.fa = 0.95; } } S.fa = Math.max(0, S.fa - dt); q = S.fa > 0.6 ? (0.95 - S.fa) / 0.35 : S.fa / 0.6; fl = 0; var sf = S.sfr || (S.sfr = STORMF.make({ id: 'desertcaravan', x0: 0, x1: 128, y1: 36, top: 2, base: 19, ground: 34, free: [10, 62], light: 1, from: -1, size: 'small', designs: 'AB', haze: 0.35, tint: 0.4 })); STORMF.step(sf, w1.lightning, t); fl = Math.max(fl, sf.flash); if (sf.on) LX = Math.round(sf.fx); q = sm((w1.lightning - 0.3) / 0.6); if (q > 0) { TOPL = q * (D * 0.2 + (U + N) * 0.08 + fl * 0.5); if (q * (0.2 + 0.75 * fl) > RIA) { RIA = q * (0.2 + 0.75 * fl); S.late = 1; RIM = C(D > 0.5 ? '#ffffff' : U > 0.5 ? '#ffd8a8' : '#f0e4ff'); } } if (fl > 0.02) { SK[2] = mix(SK[2], '#fff8f0', fl * 0.4); SK[1] = mix(SK[1], '#ece8ff', fl * 0.14); }
  if (w1.storm > 0.1 && U > 0.3) { q = w1.storm * U * 0.6; if (q > RIA) { RIA = q; RIM = C('#ffc070'); } }
  for (i = 0; i < 4; i++) { n = CIDS[i]; a = n.replace('2', '') === pg; if (first) S.m[n] = a ? CLOUD[n].x : 132; q = S.m[n]; if (a) { if (q > 131) q = -72; S.m[n] = q + clamp(CLOUD[n].x - q, -14 * dt, 14 * dt); } else if (q < 131) S.m[n] = q + 13 * dt; }
  S.cl += dt * (0.5 + WD * 3); S.sr += dt * 34 * clamp(WD, 0.4, 1.3); S.dw += dt; S.cs += 13 * dt; S.rt += dt; q = S.rw && S.rt > 8 && S.rt < 85 && hr === 0; S.rb = clamp(S.rb + (q ? dt / 7 : -dt / 10), 0, 1);
  a = hr === 0 && (pg === 'clear' || pg === 'partly'); S.eg = first ? (a ? 0 : 60) : ease(S.eg, a ? 0 : 60, dt * 12);
}
function lead(p) { return 98 + 92 * (1 - Math.cos(p * TAU)); }
function march(pg, hr, first) {
  var K = CAST[pg][hr], i, a, k, q, m, want, busy = 0, key = pg + hr, h, sp, v, p0, d0, big; if (S.ck !== key) { S.ck = key; S.mt = 0; }
  S.mt += dt;
  if (first) {
    S.pp = K.p; S.v = K.m === 'walk' ? SC[pg].v : 1e-9; for (i = -40; i < 60; i++) if (kindAt(i) === K.o[0] && i >= 0) { S.hx = (spotAt(i) - K.o[1]) / PF + lead(S.pp); break; }
    CX = S.hx - lead(S.pp); if (pg === 'downpour') { S.b0 = CX - 600; S.b1 = CX + 500; } else { S.b0 = CX + 300; S.b1 = S.b0 + 62; }
  }
  for (m = 0; m < 7; m++) { i = CID[m]; k = CAM[i]; big = BIG.indexOf(i); want = K.m === 'sit' ? 1 : K.lie && big >= 0 ? K.lie[big] : 0;
    if (first) { a = S.a[i] = { id: i, d: want + 1e-9, hd: 'w', ph: m * 0.29, am: K.m === 'walk' ? 1 : 1e-9, sh: 1e-9, hx: 0, hy: 0, o: m * 1.9, j: 1e-9, seat: -20.5, sway: 1e-9, ring: 1e-9, shk: 1e-9, sk0: 0, dirty: 0, chew: 0, sx: 0, dy: 0, mx: 0, my: 0, nx: 0, fb: new Uint8Array(FW * FH), b: [0, 0, 0, 0] }; if (want === 0) a.d = 0; }
    a = S.a[i]; q = 0.5 + m * 0.42; if (S.mt > q && S.v < 0.05) { d0 = a.d; a.d = ease(a.d, want, dt / 2.3); }
    if (a.d > 0 && want === 0 || a.shk > 0) busy = 1; if (S.tw > 7 && /storm|snow|rain|downpour|hail|sleet/.test(pg)) a.dirty = pg === 'storm' ? 1 : pg === 'snow' || pg === 'hail' ? 2 : 3; else if (first && /storm|snow/.test(pg)) a.dirty = pg === 'storm' ? 1 : 2;
    /* when it is over they shake it off, one after another; in rain and snow now and then */
    if (a.dirty && S.tw < 40 && S.tw > 4 + m * 0.5 && a.d === want && !/storm|snow|rain|downpour|hail|sleet/.test(pg)) { a.sk0 = a.dirty; a.dirty = 0; a.shk = 1.5; } if (a.shk > 0) a.shk = Math.max(0, a.shk - dt); else if (/rain|snow|sleet|downpour/.test(pg) && S.tw > 9 && big >= 0 && Math.floor(t / 5) % 6 === big && wrap(t, 5) < dt * 1.01) { a.shk = 1.4; a.sk0 = pg === 'snow' ? 2 : 3; }
  }
  want = K.m === 'walk' && !busy ? SC[pg].v : 0; if (first && want) S.v = want; S.v = want > S.v ? Math.min(want, S.v + 5 * dt) : Math.max(want, S.v - 7 * dt); S.hx += S.v * dt;
  S.pp = wrap(S.pp + dt / (S.v > 0.5 ? 135 : 170), 1); CX = S.hx - lead(S.pp);
  if (pg === 'downpour') { if (S.b1 < CX || S.b0 > CX + W + 8) S.b0 = CX + W + 8; S.b1 = Math.max(S.b1, CX + W + 80); } else if (S.b1 < CX - 200) { S.b0 = CX + 480; S.b1 = S.b0 + 62; } else if (S.b1 > CX + W + 70 && S.b0 < CX + W) S.b1 = CX + W + 20; BED0 = S.b0 - CX; BED1 = S.b1 - CX;
  for (m = 0; m < 7; m++) {
    i = CID[m]; a = S.a[i]; k = CAM[i]; big = BIG.indexOf(i); q = (i === 'K' ? 3.5 : 1.6) * Math.sin(t * (i === 'K' ? 0.5 : 0.21) + m * 1.7); q *= clamp(S.v / 6, 0, 1); if (first) a.j = q; v = clamp(q - a.j, -2.4 * dt, 2.4 * dt); a.j += v; sp = S.v + (dt ? v / dt : 0); p0 = a.ph;
    a.ph += sp * dt / k.P; a.am = ease(a.am, S.v > 1.2 ? 1 : 0, dt * 2.4); a.x = S.hx - k.off + a.j; a.sx = a.x - CX; if (S.v > 1) feet(a, k, p0, pg);
    /* heads: each its own way of holding it, a look round now and then */
    q = big < 0 ? (K.m === 'sit' && (hr === 2 || pg === 'storm' || pg === 'snow') ? 's' : 'w') : K.hd ? K.hd[big] : K.m === 'graze' ? 'g' : HOLD[big]; a.chew = 0; h = wrap(t + m * 5.3, 15.7);
    if (K.m === 'graze' && big >= 0) { a.chew = 1; if (h > 10) q = 'w'; } else if (h < 2.6 && !/[sx]/.test(q) && pg !== 'lightning') q = q === 'u' ? 'w' : 'u'; else if (K.m === 'sit' && q !== 's' && pg !== 'lightning' && pg !== 'hail') a.chew = 1;
    if (q === 's' && a.d < 0.85 || q === 'g' && S.v > 0.3) q = 'w'; if (a.shk > 0) q = a.d > 0.6 ? 'l' : 'w'; a.hd = q; h = headAt(a); if (first) { a.hx = h[0]; a.hy = h[1]; } a.hx = ease(a.hx, h[0], dt * 9); a.hy = ease(a.hy, h[1], dt * 12); a.sh = first ? (q === 's' || q === 'x' ? 1 : 0) : ease(a.sh, q === 's' || q === 'x' ? 1 : 0, dt * 2); a.ring = pr.hail > 0.3 ? 1.1 * Math.sin(t * 9 + m) * pr.hail : 0;
  }
  /* what the wind banks up against them stays behind when they go */
  q = K.m === 'sit' && (pg === 'storm' ? 1 : pg === 'snow' ? 0.4 : 0); if (q && S.a.A.d > 0.9 && (!S.df.length || Math.abs(S.df[0].h - S.hx) > 1)) { S.df = BIG.map(function (i) { return { h: S.hx, x: S.a[i].x, g: first ? q * 0.62 : 0, s: CAM[i].s / 1.3 }; }); }
  for (i = 0; i < S.df.length; i++) { a = S.df[i]; if (q && Math.abs(a.h - S.hx) < 1) { if (S.tw > 3) a.g = ease(a.g, q, dt / 24); } else a.g = ease(a.g, 0, dt / 26); }
  for (i = S.fp.length - 1; i >= 0; i--) { q = S.fp[i]; q.a += dt; if (q.a > q.l || q.x < CX - 240) S.fp.splice(i, 1); }
  if (first && K.m === 'walk') for (i = 0; i < 90; i++) S.fp.push({ x: CX - 60 + i * 2.9, y: 57 + (i % 2) * 2, w: 3, a: 1, l: pg === 'snow' ? 60 : 16 });
  S.hl = first ? (K.l ? 1 : 0) : ease(S.hl, K.l ? 1 : 0, dt / 3);
}
function feet(a, k, p0, pg) { if (a.sx < -14 || a.sx > 142) return; for (var i = 0; i < 4; i++) { var off = (i & 1 ? 0.5 : 0) + (i & 2 ? 0.06 : 0) - 0.62; if (Math.floor(a.ph + off) > Math.floor(p0 + off)) { if (S.fp.length > 190) S.fp.shift(); S.fp.push({ x: a.x + (i & 2 ? -6.2 : 6) * k.s - k.P * 0.31, y: (i & 1 ? 57 : 58) + dip(a.sx), w: k.s > 1 ? 3 : 2, a: 0, l: pg === 'snow' ? 60 : 16 }); } } }
/* the larger things that happen on their own */
function events(pg, hr, first) {
  var q, i, b, x, d, o2 = CX * 0.4, calm = !/storm|rain|downpour|fog|sleet|hail/.test(pg);
  function near(lo, hi) {  b = -1; d = 1e9; for (i = 0; i < 8; i++) { x = wrap(PK2[i][0] - o2 + 80, DP) - 80; if (x > lo && x < hi && Math.abs(x - 66) < d) { d = Math.abs(x - 66); b = i; } } return b; }
  if (!PK2.length) return; q = S.sl; q.age += dt; S.sln -= dt; if (S.sln < 0) { S.sln = 3; if (!/rain|downpour|sleet/.test(pg)) { q.k = -1; places(function (k, X, i) { if (k === 'dune' && X > -4 && X < 100) { q.k = -2; q.id = i; } }); if (q.k === -1) q.k = near(4, 112); if (q.k !== -1) { q.age = 0; S.sln = 19 + 6 * hsh(Math.floor(t)); } } }
  q = S.fx; q.age += dt; S.fxn -= dt; if (S.fxn < 0) { S.fxn = 4; if (calm && pg !== 'windy') { q.k = near(16, 112); if (q.k >= 0) places(function (k, X, i) { if (q.k >= 0 && Math.abs(X - (wrap(PK2[q.k][0] - o2 + 80, DP) - 80)) < (k === 'dune' ? 60 : 42)) q.k = -1; }); if (q.k >= 0) { q.age = 0; S.fxn = 38; } } }
  q = S.dd; q.age += dt; q.x += dt * 3.2; S.ddn -= dt; if (S.ddn < 0) { S.ddn = 3; if (hr < 2 && /clear|partly|windy|cloudy|lightning/.test(pg) && DRY > 0.8) { q.age = 0; q.x = CX * 0.55 + 40 + 60 * hsh(Math.floor(t)); S.ddn = 46; } }
}
function ropes() { var i, a, b, x0, y0, x1, y1, n, j, q, c = R('#ffe8c0', 0.2), sag; for (i = 1; i < 6; i++) { a = S.a[BIG[i]]; b = S.a[BIG[i - 1]]; x0 = a.sx + a.mx - 1; y0 = 57 + a.dy + a.my + 1; x1 = b.sx - 9 * CAM[b.id].s; y1 = 57 + b.dy + b.seat + 3; if (x1 < 0 || x0 > W) continue; n = Math.max(1, Math.round(x1 - x0)); sag = clamp(3.5 - n * 0.02 + Math.sin(t * 1.3 + i) * 0.5, 1, 4); for (j = 0; j <= n; j++) { q = j / n; px(Math.round(x0 + j), Math.min(60, Math.round(y0 + (y1 - y0) * q + sag * 4 * q * (1 - q))), c); } } }
/* breath in the cold, and what flies off when they shake */
function puffs() { var m, a, q, i, c, cold = Math.max(w1.snow, w1.sleet, w1.hail * 0.6, N * 0.5 * w1.clear), x, y; for (m = 0; m < 7; m++) { a = S.a[CID[m]]; if (a.sx < -30 || a.sx > 150) continue; if (cold > 0.1) { q = wrap(t * 0.34 + m * 0.37, 1); if (q < 0.6) { x = a.sx + a.nx + 1 + q * 6 + WD * q * 9; y = 57 + a.dy + a.my + 1 - q * 4; hl(x, y, 2 + Math.round(q * 3), '#ffffff', cold * 0.55 * (1 - q / 0.6)); hl(x + 1, y - 1, 1 + Math.round(q * 3), '#ffffff', cold * 0.4 * (1 - q / 0.6)); } }
    if (a.shk > 0) { c = a.sk0 === 1 ? sandc(3, 0) : a.sk0 === 2 ? C('#ffffff') : mix(SK[2], '#ffffff', 0.6); for (i = 0; i < 18; i++) { q = (1.5 - a.shk) - hsh(i * 3.3) * 0.7; if (q < 0 || q > 0.75) continue; x = a.sx - 11 + hsh(i * 7.1) * 24; y = 57 + a.dy + a.seat - 2 - 4 * hsh(i * 2.2); x += (hsh(i * 5.7) - 0.5) * 34 * q; y += -26 * q + 62 * q * q; px(x, y, c); if (i % 3 === 0) px(x + 1, y, c); } } } }
function paint(pg, hr) {
  var i, a, k, q, kl; 
  sky(); rainbow(); range(); fogBank(18, 40, w1.fog * 0.7, 1); eagle(); land(); mistSea(40, 5, 50, w1.fog * 0.9, 21, 0.4); dustWall(w1.storm); places(place); fogBank(30, 52, w1.fog * 0.5, 5); track(); places(poolWater); flood(0); herbs(0); cloudShade(w1.partly * D);
  weeds.b = true; weeds(); S.lp.length = 0; kl = clamp(N + U * 0.85 + D * 0.4, 0, 1) * S.hl;
  for (i = 0; i < 7; i++) { a = S.a[CID[i]]; a.dy = dip(a.sx); if (a.sx < -50 || a.sx > 166) continue; FB_ = a.fb; camel(a); a.b[0] = fx0; a.b[1] = fx1; a.b[2] = fy0; a.b[3] = fy1; if (kl > 0.05 && a.id !== 'K') { q = lampPos(a); S.lp.push([q[0], q[1], kl]); } }
  SHD.fill(0); TOPY.fill(99); for (i = 0; i < 7; i++) { a = S.a[CID[i]]; if (a.sx < -50 || a.sx > 166) continue; use(a); shade(Math.round(a.sx), 57 + a.dy, 0); } layShade(); sandRun(0); drifts(0);
  for (i = 6; i >= 0; i--) { if (i === 2) ropes(); a = S.a[CID[i]]; if (a.sx < -50 || a.sx > 166) continue; use(a); stamp(Math.round(a.sx), 57 + a.dy, CAM[a.id].pal, S.lp.length ? lampAt(a.sx) : 0, Math.max(cv, S.ha > 0.6 && a.d > 0.5 ? 0.5 : 0), S.late); }
  drifts(1); if (fld > 0.02) { flood(1); for (i = 0; i < 7; i++) { a = S.a[CID[i]]; if (a.sx > -20 && a.sx < 148) { wake(a.sx - 6 * CAM[a.id].s, 5); wake(a.sx + 6 * CAM[a.id].s, 5); } } }
  if (S.hl > 0.5) for (i = 0; i < 6; i++) { a = S.a[BIG[i]]; if (a.sx > -20 && a.sx < 160) { q = lampPos(a); lantern(q[0], q[1]); } } for (i = 0; i < S.lp.length; i++) { q = S.lp[i]; glow(q[0], q[1] + 1, 10 + Math.round(5 * w1.fog), '#ffb850', q[2] * (0.42 - 0.18 * D) * (1 + 0.05 * Math.sin(t * 5 + i * 2))); groundPool(q[0], 15, q[2] * (0.3 * N + 0.2 * U)); }
  puffs(); herbs(1); mirror(); sandRun(1); veil(w1.storm); weeds.b = false; weeds(); mistSea(53, 8, 64, w1.fog, 27, 1.05); falling();
}
function use(a) { FB_ = a.fb; fx0 = a.b[0]; fx1 = a.b[1]; fy0 = a.b[2]; fy1 = a.b[3]; }
})(Math);
