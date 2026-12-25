/* City Tram: a small old yellow and cream tram climbs and descends the steep streets of a harbour city. No people anywhere.
   One round is 2880 px of street, heading left: quay, first climb with a tunnel of blossom, square with the church, second climb, viewpoint on the crest, first descent, viaduct, second descent, quay.
   The horizon is always level. Street, rails, wires and tram share one height curve, so the tram stands on its rails and tilts exactly with them; houses stay upright on stepped footings.
   Climbing, the lower town sinks (every layer has its own share of the height), until on the crest the whole bay lies open. */
(function (Math) {
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function hsh(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mix(a, b, t) { if (typeof a === 'string') a = C(a); if (typeof b === 'string') b = C(b); return [(a[0] + (b[0] - a[0]) * t + 0.5) | 0, (a[1] + (b[1] - a[1]) * t + 0.5) | 0, (a[2] + (b[2] - a[2]) * t + 0.5) | 0]; }
function rect(x, y, w, h, c, a) {
  if (typeof c === 'string') c = C(c);
  var x0 = Math.floor(x), y0 = Math.floor(y), x1 = x0 + Math.ceil(w), y1 = y0 + Math.ceil(h), i, j, p, r = c[0], g = c[1], b = c[2];
  if (x0 < 0) x0 = 0; if (y0 < 0) y0 = 0; if (x1 > W) x1 = W; if (y1 > H) y1 = H;
  if (a === undefined || a >= 1) { for (j = y0; j < y1; j++) for (i = x0, p = (j * W + x0) * 3; i < x1; i++, p += 3) { fb[p] = r; fb[p + 1] = g; fb[p + 2] = b; } }
  else if (a > 0) for (j = y0; j < y1; j++) for (i = x0, p = (j * W + x0) * 3; i < x1; i++, p += 3) { fb[p] += (r - fb[p]) * a; fb[p + 1] += (g - fb[p + 1]) * a; fb[p + 2] += (b - fb[p + 2]) * a; }
}
function px(x, y, c, a) {
  x = Math.floor(x); y = Math.floor(y); if (x < 0 || x >= W || y < 0 || y >= H) return; if (typeof c === 'string') c = C(c); var p = (y * W + x) * 3;
  if (a === undefined || a >= 1) { fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; } else if (a > 0) { fb[p] += (c[0] - fb[p]) * a; fb[p + 1] += (c[1] - fb[p + 1]) * a; fb[p + 2] += (c[2] - fb[p + 2]) * a; }
}
function hl(x, y, w, c, a) { rect(x, y, w, 1, c, a); }
function vl(x, y, h, c, a) { rect(x, y, 1, h, c, a); }
function disc(cx, cy, r, c, a) { var rr = r * r + r * 0.6, j, i; for (j = -r; j <= r; j++) { i = r; while (i * i + j * j > rr) i--; rect(cx - i, cy + j, i * 2 + 1, 1, c, a); } }
function glow(cx, cy, r, col, a) {
  if (a < 0.02) return; col = C(col); cx = Math.round(cx); cy = Math.round(cy); if (cx < -r || cx > W + r || cy < -r || cy > H + r) return; var i, j, d, x, y, p, r2 = r * r;
  for (j = -r; j <= r; j++) { y = cy + j; if (y < 0 || y >= H) continue; for (i = -r; i <= r; i++) { x = cx + i; d = i * i + j * j; if (d > r2 || x < 0 || x >= W) continue; d = a * (1 - Math.sqrt(d) / r); p = (y * W + x) * 3; fb[p] += (255 - fb[p]) * col[0] / 255 * d; fb[p + 1] += (255 - fb[p + 1]) * col[1] / 255 * d; fb[p + 2] += (255 - fb[p + 2]) * col[2] / 255 * d; } }
}
/* soft-edged line for wires and the trolley arm: always at least as wide as w, never stepped */
function thin(x0, y0, x1, y1, c, a, w) {
  if (typeof c === 'string') c = C(c); var dx = x1 - x0, dy = y1 - y0, st = Math.abs(dy) > Math.abs(dx), n, i, u, f, q; if (st) { q = x0; x0 = y0; y0 = q; q = x1; x1 = y1; y1 = q; } if (x0 > x1) { q = x0; x0 = x1; x1 = q; q = y0; y0 = y1; y1 = q; }
  w = (w || 1) / 2; for (i = Math.round(x0); i <= Math.round(x1); i++) { u = x1 - x0 < 0.01 ? y0 : lerp(y0, y1, clamp((i - x0) / (x1 - x0), 0, 1)); for (n = Math.floor(u - w); n <= Math.floor(u + w); n++) { f = Math.min(n + 1, u + w) - Math.max(n, u - w); if (f > 0.04) { if (st) px(n, i, c, f * a); else px(i, n, c, f * a); } } }
}
function sm(q) { q = clamp(q, 0, 1); return q * q * (3 - 2 * q); }
function n1(x, s) { var i = Math.floor(x), f = x - i; f = f * f * (3 - 2 * f); return lerp(hsh(i + s * 131), hsh(i + 1 + s * 131), f); }
function poly(p, x) { for (var i = 1; i < p.length; i++) if (x <= p[i][0]) return lerp(p[i - 1][1], p[i][1], (x - p[i - 1][0]) / (p[i][0] - p[i - 1][0])); return p[p.length - 1][1]; }
function wrap(v, n) { return ((v % n) + n) % n; }

var HZN = 25, SXU = 27, SYU = 21, MX = 74, MY = 9, HOUR = { day: 0, dusk: 1, night: 2 };
/* s sky top, middle, horizon by day, dusk, night; q sea; a light on the city; r light on the tram; l lamps; v speed; z haze; u sun; m moon; w wind */
var SC = {
  clear: { s: [['#2c98ec', '#78ccf4', '#dcf4ec'], ['#3c60a0', '#e89c88', '#ffd074'], ['#141c5c', '#2c4498', '#6c8cd4']], q: ['#1c9ccc', '#6c749c', '#20408c'], a: ['#ffffff', '#c49c98', '#6078bc'], r: ['#ffffff', '#ecbca4', '#8c94cc'], l: [0, 0.5, 0.85], v: 13, z: 0.03, u: 1, m: 1, w: 0.12 },
  partly: { s: [['#2488dc', '#68bcec', '#ccecf8'], ['#54408c', '#c8708c', '#ffb488'], ['#103460', '#285c8c', '#68a8c4']], q: ['#208cc4', '#745c98', '#1c4c78'], a: ['#ffffff', '#b48ca4', '#5484a8'], r: ['#fffcf4', '#dcaca8', '#7c98bc'], l: [0, 0.7, 0.75], v: 13, z: 0.04, u: 0.95, m: 0.9, w: 0.25 },
  windy: { s: [['#1874d8', '#44a8f0', '#b8e8fc'], ['#1c7c94', '#90bc98', '#fce478'], ['#1c1858', '#443c9c', '#8c88d4']], q: ['#1470b8', '#387c90', '#282c80'], a: ['#ffffff', '#b0a48c', '#7070bc'], r: ['#fcffff', '#e8c898', '#8c8cc8'], l: [0, 0.6, 0.8], v: 14, z: 0, u: 1, m: 1, w: 1 },
  cloudy: { s: [['#a4b4c4', '#c4d0d8', '#e8e8e0'], ['#646480', '#a08c9c', '#f0b498'], ['#30344c', '#585c70', '#a0a0a8']], q: ['#6ca0ac', '#6c7088', '#40505c'], a: ['#e0e4e8', '#a08c9c', '#747c94'], r: ['#e8e8e4', '#c0a4a4', '#9098a4'], l: [0, 0.85, 1], v: 10, z: 0.05, u: 0.2, m: 0, w: 0.12 },
  fog: { s: [['#a8bcc8', '#c4d4d8', '#dce4e0'], ['#b08c90', '#dcac98', '#f8d4ac'], ['#445870', '#647c90', '#94acb4']], q: ['#c4d0d4', '#c89c90', '#5c7488'], a: ['#dce0e4', '#b89090', '#6c809c'], r: ['#ececec', '#d4a898', '#8898ac'], l: [0.75, 0.95, 1], v: 5, z: 0.42, u: 0.3, m: 0, w: 0.03 },
  rain: { s: [['#5c80a8', '#84a4c0', '#b8ccd8'], ['#30407c', '#6870a0', '#c09cac'], ['#1c2858', '#344880', '#6c80b4']], q: ['#4c7ca0', '#445884', '#24386c'], a: ['#b4c4d4', '#807ca8', '#5c6ca8'], r: ['#ccd8dc', '#a89cb8', '#8088b4'], l: [0.8, 1, 1], v: 11, z: 0.16, u: 0, m: 0, w: 0.25 },
  downpour: { s: [['#6c9494', '#94b4b0', '#c8dcd0'], ['#305458', '#6c8c80', '#c8b88c'], ['#183c44', '#386468', '#78a49c']], q: ['#649494', '#50746c', '#305860'], a: ['#b0c8c4', '#789488', '#5c8488'], r: ['#c8d8d0', '#a4ac98', '#7c9c9c'], l: [0.75, 1, 1], v: 8, z: 0.2, u: 0, m: 0, w: 0.1 },
  hail: { s: [['#4484c0', '#98d4f0', '#f4fcf0'], ['#344878', '#8490a8', '#fcd894'], ['#18345c', '#4078a4', '#98ccdc']], q: ['#3490bc', '#506c94', '#245880'], a: ['#ecf8fc', '#a494ac', '#6c9cc0'], r: ['#f0f8fc', '#d0b4a0', '#88a8c4'], l: [0, 0.75, 0.85], v: 10, z: 0, u: 0.8, m: 0.7, w: 0.3 },
  sleet: { s: [['#848c98', '#a4acb4', '#d8d0c8'], ['#64546c', '#988090', '#d8a898'], ['#303444', '#585c6c', '#949098']], q: ['#74909c', '#6c6880', '#44505f'], a: ['#c4ccd4', '#988ca4', '#70789c'], r: ['#d4d8dc', '#b8a0a4', '#8c90a0'], l: [0.65, 1, 1], v: 6, z: 0.16, u: 0, m: 0, w: 0.35 },
  snow: { s: [['#acc4e8', '#d0dcf4', '#fcf4ec'], ['#4c6cb4', '#a0a4d8', '#fcc8bc'], ['#243880', '#4c68b4', '#a0b8e4']], q: ['#64a0c8', '#5470b0', '#2c4c90'], a: ['#ecf2fc', '#a4a4d8', '#7088d0'], r: ['#ecf0f8', '#c0b0cc', '#94a0cc'], l: [0.3, 1, 0.95], v: 8, z: 0.1, u: 0.2, m: 0, w: 0.08 },
  lightning: { s: [['#4c80e0', '#98ccfc', '#f4fff4'], ['#6c2c54', '#d46464', '#ffc480'], ['#281c58', '#7058a8', '#e4c0e0']], q: ['#589ce0', '#94506c', '#443c88'], a: ['#d0dcf8', '#b48490', '#7874bc'], r: ['#f4f8fc', '#e4b0a8', '#ac9cdc'], l: [0, 0.6, 0.7], v: 13, z: 0, u: 0.2, m: 0, w: 0 },
  storm: { s: [['#4c5c74', '#84989c', '#ecf0b8'], ['#30304c', '#70586c', '#f4a058'], ['#142c44', '#345c70', '#80b8b4']], q: ['#40707c', '#4c5068', '#24505c'], a: ['#a0b4b8', '#84748c', '#587c8c'], r: ['#c0c8c8', '#a88c8c', '#7c98a0'], l: [0.85, 1, 1], v: 10, z: 0.06, u: 0.1, m: 0, w: 1.2 }
};
var PN = Object.keys(SC);
/* where each picture opens on the round (distance from the quay, tram position) */
var OPEN = { clear: [1590, 1640, 1060], partly: [470, 1880, 2500], windy: [2020, 330, 1500], cloudy: [830, 2480, 440], fog: [1700, 1990, 2110], rain: [1010, 520, 860], downpour: [340, 2420, 1010], hail: [2480, 1090, 1880], sleet: [1130, 830, 330], snow: [1830, 960, 1690], lightning: [1470, 1470, 1470], storm: [30, 2810, 2090] };
var STOPS = [30, 1470, 2130, 850];

/* ---------- the street ---------- */
var L = 2880, TX = 82, G = null, GI = null, HM = 0;
function build() {
  var K = [[0, 0], [190, 0], [270, 0.27], [730, 0.27], [800, 0], [880, 0], [950, 0.28], [1270, 0.28], [1350, 0], [1560, 0], [1640, -0.26], [1960, -0.26], [2030, 0], [2230, 0], [2310, -0.27], [2720, -0.27], [2800, 0], [2880, 0]], i, k, u, d = 0, v = 0, sl = new Float64Array(L), h = new Float64Array(L + 1), f;
  for (i = 0; i < L; i++) { for (k = 1; k < K.length - 1 && i >= K[k][0]; k++); u = sm((i - K[k - 1][0]) / (K[k][0] - K[k - 1][0])); sl[i] = lerp(K[k - 1][1], K[k][1], u); if (sl[i] > 0) d += sl[i]; else v -= sl[i]; }
  f = d / v; for (i = 0; i < L; i++) h[i + 1] = h[i] + (sl[i] > 0 ? sl[i] : sl[i] * f); HM = d;
  G = new Float64Array(L + 1); GI = new Int32Array(L); for (i = 0; i <= L; i++) G[i] = -h[L - i]; for (i = 0; i < L; i++) GI[i] = Math.round(G[i]);
  bake3(); bake2(); bake1(); bake0(); trams(); crowns();
}
function gy(x) { x = wrap(x, L); var i = Math.floor(x); return G[i] + (G[i + 1] - G[i]) * (x - i); }
function slope(x) { return (gy(x + 3) - gy(x - 3)) / 6; } /* > 0: falls to the right, the tram climbs */
function X(s) { return wrap(L - s, L); }
/* the picture is lifted a little on the viaduct, so that its arches show */
function lift(s) { return 50 - 10 * sm((s - 1950) / 110) * (1 - sm((s - 2200) / 130)); }

/* ---------- palette: every baked pixel is a material that answers to light and weather ---------- */
var PAL = [null], PIX = {}, NP = 1;
/* k: 0 plain, 1 window (p order of lighting), 2 cap that takes snow (p depth), 3 glazed tile, 4 edge towards the evening sun, 5 stair tread (p step), 6 leaf, 7 blossom, 8 water */
function m(col, k, p) { k = k || 0; p = p || 0; var n = col + k + '.' + p, e; if (PIX[n]) return PIX[n]; e = C(col); PAL.push({ r: e[0] + 1e-7, g: e[1] + 1e-7, b: e[2] + 1e-7, k: k, p: p, n: col, w: clamp((Math.min(e[0], e[1]) - e[2]) / 140, 0, 1) }); PIX[n] = NP; return NP++; }
function sc(col, f) { var e = C(col); return '#' + [0, 1, 2].map(function (i) { return ('0' + Math.round(clamp(e[i] * f, 0, 255)).toString(16)).slice(-2); }).join(''); }
function mx(a, b, f) { var e = mix(a, b, f); return '#' + e.map(function (v) { return ('0' + v.toString(16)).slice(-2); }).join(''); }

/* ---------- layer 3: what stands on the street ---------- */
var UP = 76, RH = 118, S3 = null, TOP3 = null, STK = [], TRE = [], DRN = [], FRT = [], FAC = ['#f8c84c', '#f47c6c', '#58b4c4', '#fcf0dc', '#f4a4b0', '#5888d0', '#90d0a8', '#f89c50', '#b8a4e0', '#fcfcf8'];
function p3(x, y, i) { x = wrap(x, L); var r = y - GI[x] + UP; if (r >= 0 && r < RH) S3[x * RH + r] = i; }
function b3(x, y, w, h, i) { for (var a = 0; a < w; a++) for (var b = 0; b < h; b++) p3(x + a, y + b, i); }
function lvl(x, w) { var a, b = 1e9; for (a = 0; a < w; a++) b = Math.min(b, GI[wrap(x + a, L)]); return b - 10; }
function foot(x, y, w, col) { var a, b, e, c = m(col), d = m(sc(col, 0.9)); for (a = 0; a < w; a++) { e = GI[wrap(x + a, L)] - 8; for (b = y; b < e; b++) p3(x + a, b, wrap(b - y, 4) === 3 ? d : c); } }
function win(x, y, w, h, fr, g) { b3(x - 1, y - 1, w + 2, h + 2, m(fr)); b3(x, y, w, h, m('#6ca4c8', 1, g)); b3(x - 1, y + h, w + 2, 1, m(sc(fr, 0.86), 2, 0)); }
function box(x, y, w, s) { /* flower box on an iron balcony */ var a, q; for (a = 0; a < w; a++) { p3(x + a, y + 1, m('#3c6470')); p3(x + a, y, a % 3 === 1 ? m(['#fc5c70', '#ff9848', '#fc6c9c', '#f47cc0'][s % 4], 7) : m(a & 1 ? '#48a070' : '#58b478', 6)); } for (a = 0; a < w; a += 2) p3(x + a, y + 2, m('#3c6470')); }
function house(x, w, fl, s) {
  var q = hsh(s * 7.7), col = FAC[s % 10], til = [0, 1, 2, 0, 1, 2, 3, 0, 3, 1][s % 10], fr = s % 10 === 3 || s % 10 === 9 ? '#9cc4dc' : '#fff8ec', FH = 12, y1 = lvl(x, w), y0 = y1 - fl * FH - 3, a, b, i, n, g, c1 = m(col, til ? 3 : 0), c2 = m(til === 1 ? mx(col, '#ffffff', 0.26) : til === 2 ? mx(col, '#ffffff', 0.4) : sc(col, 0.93), til ? 3 : 0), sh = m(sc(col, 0.84), til ? 3 : 0), ed = m(col, 4), t0;
  for (a = 0; a < w; a++) for (b = y0; b < y1; b++) { i = c1; if (til === 1 && ((a >> 1) + ((b - y0) >> 1)) % 2) i = c2; if (til === 2 && a % 4 === 1 && (b - y0) % 4 === 1) i = c2; if (til === 3 && (b - y0) % 3 === 2) i = c2; if (a >= w - 2) i = sh; if (a < 2) i = ed; if (b < y0 + 2 && a >= 2) i = sh; p3(x + a, b, i); }
  foot(x, y1, w, '#d8c8bc');
  /* roof */
  t0 = s % 3; if (t0 < 2) { n = t0 ? 7 : 5; for (b = 0; b < n; b++) for (a = -1 + (b * (t0 ? 1.7 : 1) | 0); a < w + 1 - (b * (t0 ? 1.7 : 1) | 0); a++) p3(x + a, y0 - 1 - b, b === n - 1 ? m('#f8a078') : m((a + b) % 4 === 0 ? '#d8604c' : '#ec7858')); } else { b3(x - 1, y0 - 3, w + 2, 2, m('#fff4e4')); b3(x, y0 - 5, w, 2, m(sc(col, 0.95))); for (a = 1; a < w - 1; a += 5) b3(x + a, y0 - 7, 2, 2, m('#fff4e4')); }
  b3(x - 1, y0, w + 2, 1, m('#fff4e4')); if (q > 0.35) { a = x + 3 + Math.floor(q * (w - 9)); b3(a, y0 - 12, 3, 8, m('#e8d0c0')); b3(a - 1, y0 - 13, 5, 1, m('#c87060')); STK.push([a + 1, y0 - 14, s]); }
  /* windows, balconies */
  n = Math.floor((w - 3) / 9); g = (w - n * 4) / (n + 1); for (i = 0; i < fl; i++) for (a = 0; a < n; a++) { b = y0 + 4 + i * FH; t0 = x + Math.round(g + a * (4 + g)); if (i === fl - 1) continue; win(t0, b, 4, 6, fr, Math.floor(hsh(s * 3 + i * 5 + a * 1.7) * 6)); if (s % 4 === 1) { b3(t0 - 2, b, 1, 6, m('#48907c')); b3(t0 + 5, b, 1, 6, m('#48907c')); } if ((s + i) % 2 === 0 && hsh(s + a * 2.3) > 0.25) box(t0 - 2, b + 5, 8, s + a); }
  /* ground floor: door with steps, window or shop */
  b = y1 - 11; t0 = s % 2 ? x + w - 9 : x + 4; b3(t0 - 1, b + 1, 7, 10, m(fr)); b3(t0, b + 2, 5, 9, m(['#48907c', '#4c78b8', '#c85058', '#58a0a0'][s % 4])); b3(t0 + 1, b + 3, 3, 2, m('#6ca4c8', 1, 2)); for (a = 0; a < 3; a++) b3(t0 - 1 - a, y1 + a * 2, 7 + 2 * a, 2, m(a & 1 ? '#e8dccc' : '#fcf4e4', 5, a));
  t0 = s % 2 ? x + 4 : x + 13; a = w - 18; if (a > 9 && s % 3 !== 1) { win(t0, b + 4, a, 5, fr, 0); for (i = -2; i < a + 2; i++) { p3(t0 + i, b + 2, m((i & 3) < 2 ? '#fff8ec' : ['#e8586c', '#3c98a8', '#f0a040'][s % 3])); p3(t0 + i, b + 3, m((i & 3) < 2 ? '#f0e4d8' : ['#d04c60', '#348898', '#dc9038'][s % 3])); } } else if (a > 4) win(t0 + (a - 4 >> 1), b + 3, 4, 5, fr, 1);
}
function wallrow(x, w, hh, col, cap) { var a, b, y; for (a = 0; a < w; a++) { y = GI[wrap(x + a, L)] - 9; y = Math.round((GI[wrap(x + Math.floor(a / 12) * 12 + 11, L)] + GI[wrap(x + Math.floor(a / 12) * 12, L)]) / 2) - 9 - hh; for (b = y; b < GI[wrap(x + a, L)] - 8; b++) p3(x + a, b, b < y + 2 ? m(cap || '#fff4e4', 2, b - y) : m(wrap(b, 4) === 0 ? sc(col, 0.92) : col)); } }
function stairs(x, w) { /* steps climbing away between two walls */
  var y1 = lvl(x, w) + 4, k, j, xa, ww; foot(x, y1 - 2, w, '#d8c8bc'); for (k = 0; k < 17; k++) { j = Math.round(k * 0.22); xa = x + 2 + j; ww = w - 4 - 2 * j; b3(xa, y1 - k * 2, ww, 1, m('#fcf4e4', 5, k % 4)); b3(xa, y1 - k * 2 + 1, ww, 1, m('#d0c4c4', 5, k % 4 + 4)); b3(xa - 2, y1 - k * 2 - 4, 2, 6, m('#f0c8b0')); b3(xa + ww, y1 - k * 2 - 4, 2, 6, m('#d8b0a8')); p3(xa - 2, y1 - k * 2 - 5, m('#fff4e4', 2, 0)); p3(xa + ww + 1, y1 - k * 2 - 5, m('#fff4e4', 2, 0)); }
  for (k = 0; k < w + 2; k++) { j = Math.round(3.5 + 3 * n1(k / 2.3, x)); b3(x - 1 + k, y1 - 39 - j, 1, j + (k > 3 && k < w - 4 ? 0 : 6), m(k % 5 < 2 ? '#48a078' : '#5cb888', 6)); }
}
function rail(x, w) { /* viewpoint: stone balusters */ var a, y; for (a = 0; a < w; a++) { y = GI[wrap(x + a, L)] - 9; p3(x + a, y - 7, m('#fff8ec', 2, 0)); p3(x + a, y - 6, m('#e8d8d0', 2, 1)); if (wrap(x + a, 16) < 3) b3(x + a, y - 8, 1, 9, m('#fcf0e0')); else if (wrap(x + a, 3) === 0) b3(x + a, y - 5, 1, 4, m('#f0dcd0')); b3(x + a, y - 1, 1, 2, m('#dccac4')); } }
function church(x) {
  var y = lvl(x, 58), a, b, i; b3(x, y - 34, 58, 34, m('#fff8ec')); b3(x, y - 34, 2, 34, m('#fff8ec', 4)); b3(x + 55, y - 34, 3, 34, m('#e4d8dc')); foot(x, y, 58, '#e4d4c8');
  for (i = 0; i < 2; i++) { a = x + i * 44; b3(a, y - 48, 14, 48, m('#fffaf0')); b3(a, y - 48, 2, 48, m('#fffaf0', 4)); b3(a + 11, y - 48, 3, 48, m('#e4d8dc')); b3(a + 5, y - 45, 4, 8, m('#6c88b0')); b3(a + 6, y - 43, 2, 3, m('#f0b848')); b3(a - 1, y - 49, 16, 2, m('#f4c470')); for (b = 0; b < 9; b++) b3(a + 1 + Math.round(b * b * 0.075), y - 50 - b, 12 - 2 * Math.round(b * b * 0.075), 1, m('#5890d0', 3)); b3(a + 5, y - 30, 4, 7, m('#6ca4c8', 1, 3)); b3(a, y - 20, 14, 1, m('#f4c470')); }
  for (b = 0; b < 8; b++) b3(x + 14 + b * 2, y - 35 - b, 30 - b * 4, 1, m('#fffaf0')); b3(x + 14, y - 34, 30, 2, m('#f4c470')); for (a = 16; a < 42; a++) for (b = 0; b < 12; b++) p3(x + a, y - 30 + b, m((a * 3 + b * 5) % 7 < 2 ? '#ffffff' : '#6ca0dc', 3)); for (a = -5; a < 5; a++) for (b = -5; b < 5; b++) if (a * a + b * b + a + b < 22) p3(x + 29 + a, y - 24 + b, a * a + b * b + a + b < 13 ? m('#fcc860', 1, 0) : m('#fffaf0'));
  b3(x + 23, y - 13, 12, 13, m('#f4c470')); b3(x + 25, y - 11, 8, 11, m('#48808c')); for (a = 0; a < 4; a++) b3(x + 20 - a * 2, y + a, 18 + a * 4, 1, m('#fff4e4', 5, a));
}
function panel(x, w) { /* a long glazed wall: blue ships on white tiles */ var a, b, y = lvl(x, w) - 14; b3(x - 2, y - 2, w + 4, 18, m('#f4c878')); b3(x - 2, y - 3, w + 4, 1, m('#fff4e4', 2, 0)); for (a = 0; a < w; a++) for (b = 0; b < 13; b++) p3(x + a, y + b, m(b > 8 + Math.round(Math.sin(a * 0.8)) ? '#5c90d4' : '#f8fcff', 3)); for (a = 8; a < w - 8; a += 26) { b3(x + a, y + 7, 9, 2, m('#3c70c0', 3)); for (b = 0; b < 6; b++) b3(x + a + 1, y + 1 + b, 1 + b, 1, m('#6ca0e0', 3)); b3(x + a + 8, y + 3, 1, 4, m('#3c70c0', 3)); } foot(x - 2, y + 15, w + 4, '#d8c8bc'); }
function kiosk(x) { /* small green pavilion, closed */ var y = lvl(x, 16), b; b3(x + 1, y - 15, 14, 15, m('#58b0a0')); b3(x + 1, y - 15, 1, 15, m('#58b0a0', 4)); b3(x + 3, y - 12, 4, 7, m('#6ca4c8', 1, 1)); b3(x + 9, y - 12, 4, 7, m('#6ca4c8', 1, 1)); b3(x - 1, y - 17, 18, 2, m('#fff4e4')); for (b = 0; b < 5; b++) b3(x + 1 + b, y - 18 - b, 14 - 2 * b, 1, m('#ec7858')); foot(x, y, 16, '#d8c8bc'); }
function tree(s, k, h) { TRE.push([X(s), k, h, hsh(s)]); }
function under() { /* below the street: level stone courses under a sloping edge, vaults with old doors, ivy, drains; the viaduct is open */
  var x, y, s, r, v, c, a, d, via; for (x = 0; x < L; x++) { s = L - x; via = s > 2010 && s < 2250; v = wrap(x, 64); for (r = UP + 6; r < RH; r++) { y = r - UP + GI[x]; d = r - UP; c = m(wrap(y, 5) === 0 ? '#e3c1b3' : wrap(x + (wrap(Math.floor(y / 5), 2) ? 6 : 0), 12) === 0 ? '#e5c4b6' : '#ecccbc');
      if (via) { a = wrap(x, 44); c = m(a < 3 ? '#fce4d0' : a > 38 || a < 7 ? '#ecccbc' : wrap(y, 5) === 0 ? '#e7c6b8' : '#f0d0c0'); if (a > 7 && a < 38 && d > 14 && s + a - 44 > 2010 && s + a < 2250) { v = (a - 22.5) / 15; if (d > 14 + 11 * (1 - Math.sqrt(Math.max(0, 1 - v * v)))) c = 0; else if (d > 12 + 11 * (1 - Math.sqrt(Math.max(0, 1 - v * v)))) c = m('#d4a8a4'); } if (d === 12) c = m('#fff0dc', 2, 0); }
      S3[x * RH + r] = c; } }
  for (s = 0; s < L; s += 64) { x = X(s); d = GI[wrap(x + 32, L)]; if (s > 1920 && s < 2300) continue; y = Math.max(GI[wrap(x + 25, L)], GI[wrap(x + 41, L)]) + 13; for (a = -8; a < 9; a++) { v = Math.round(8 - Math.sqrt(Math.max(0, 72 - a * a))); b3(x + 32 + a, y + v, 1, 34, m('#fbe0cc')); if (Math.abs(a) < 7) { v = Math.round(7 - Math.sqrt(Math.max(0, 49 - a * a))); b3(x + 32 + a, y + 2 + v, 1, 30, a === 0 || Math.abs(a) === 6 ? m('#4c8c94') : m('#6ca4c8', 1, (s / 64) % 5)); b3(x + 32 + a, y + 12, 1, 24, m(wrap(a, 3) === 0 ? '#4c8c94' : '#5ca0a4')); } }
    if (s < 1950 || s > 2340) for (a = 0; a < 26; a++) { v = Math.round((3 + 8 * n1(a / 3.1, s)) * Math.min(1, a / 4, (26 - a) / 5)); b3(x + 50 + a, GI[wrap(x + 50 + a, L)] + 7, 1, v, m(a % 5 < 2 ? '#50a47c' : '#62b88c', 6)); if (hsh(a + s) > 0.8) p3(x + 50 + a, GI[wrap(x + 50 + a, L)] + 6 + v, m('#f484b4', 7)); } y = GI[wrap(x + 14, L)] + 12; b3(x + 12, y, 5, 3, m('#c49ca0')); b3(x + 13, y + 1, 3, 1, m('#7c6c88')); DRN.push([wrap(x + 14, L), 0]); }
}
function bake3() {
  S3 = new Uint16Array(L * RH); under(); var s, i, x, a, b, k, r, T;
  /* back to front along the round: [kind, width, floors, look] measured from s */
  function row(s0, list) { list.forEach(function (e) { var w = e[1], xx = L - s0 - w; if (e[0] === 'h') house(xx, w, e[2], e[3]); else if (e[0] === 's') stairs(xx, w); else if (e[0] === 'w') wallrow(xx, w, e[2] || 7, e[3] || '#f4d0b8'); else if (e[0] === 'r') rail(xx, w); else if (e[0] === 'c') church(xx); else if (e[0] === 'p') panel(xx + 2, w - 4); else if (e[0] === 'k') { rail(xx, w); kiosk(xx + 6); } s0 += w; }); return s0; }
  row(-86, [['r', 60], ['k', 34], ['r', 90], ['p', 60], ['h', 30, 3, 5], ['h', 26, 3, 0], ['s', 18], ['h', 32, 4, 4], ['h', 24, 3, 6], ['w', 40, 9], ['h', 28, 3, 1], ['s', 20], ['h', 30, 4, 9]]);
  row(536, [['w', 214, 8]]);
  row(750, [['r', 20], ['c', 58], ['r', 60], ['k', 30], ['h', 30, 3, 2], ['h', 24, 4, 7], ['s', 18], ['h', 34, 3, 5], ['w', 46, 8, '#f8dcb4'], ['h', 26, 3, 14], ['h', 30, 4, 11], ['s', 20], ['h', 28, 3, 8], ['h', 24, 2, 10], ['w', 50, 7], ['h', 30, 2, 16]]);
  row(1322, [['r', 100], ['k', 30], ['r', 130], ['w', 30, 6]]);
  row(1612, [['h', 28, 2, 3], ['w', 40, 6], ['h', 24, 2, 15], ['h', 30, 3, 6], ['s', 18], ['w', 44, 7, '#f8dcb4'], ['h', 26, 2, 21], ['h', 28, 2, 10], ['w', 36, 6], ['h', 30, 2, 9]]);
  row(1916, [['r', 70]]); for (i = 1986; i < 2275; i++) { x = L - i; k = GI[x] - 9; for (b = 0; b < 7; b++) if (b < 2 || b > 5 || wrap(x, 6) === 0) p3(x, k - 6 + b, b === 0 ? m('#fff8ec', 2, 0) : m('#e8c8c0')); }
  row(2275, [['w', 40, 7], ['h', 28, 3, 25], ['h', 26, 3, 12], ['s', 20], ['h', 30, 3, 19], ['w', 60, 8, '#f8dcb4'], ['h', 28, 3, 7], ['h', 32, 4, 24], ['s', 18], ['h', 26, 3, 13], ['h', 30, 3, 20], ['w', 40, 7], ['h', 30, 2, 18], ['p', 50], ['r', 80]]);
  /* what lies open to the sky takes snow, three pixels deep */
  TOP3 = new Int16Array(L); for (x = 0; x < L; x++) { TOP3[x] = 999; for (r = 0; r < UP - 9; r++) { a = S3[x * RH + r]; if (a && !(r && S3[x * RH + r - 1])) { for (b = 0; b < 5; b++) { k = S3[x * RH + r + b]; T = PAL[k]; if (!k) break; if (T.k !== 5 && T.k !== 1 && (b < 3 || T.n === '#d8604c' || T.n === '#ec7858')) S3[x * RH + r + b] = m(T.n, 2, b); } if (TOP3[x] === 999) TOP3[x] = r - UP + GI[x]; } } }
  /* trees: o orange, j jacaranda in blossom, p palm */
  [48, -46].forEach(function (q) { tree(q, 'p', 30); }); [[452, 13], [474, 12], [866, 13], [898, 12], [1104, 13], [1130, 12], [1292, 12], [1336, 13], [1386, 12], [1514, 13], [1546, 12], [1592, 13], [1652, 12], [1670, 13], [1770, 12], [1798, 13], [1870, 12], [1932, 13], [1964, 12], [2288, 12], [2304, 13], [2388, 12], [2408, 13], [2430, 12], [2610, 13], [2632, 12]].forEach(function (q) { tree(q[0], 'o', q[1]); });
  for (i = 0; i < 6; i++) tree(552 + i * 36, 'j', 29 + (i * 7) % 5); for (i = 0; i < 4; i++) FRT.push([X(560 + i * 57), 'J', 41 + (i * 5) % 4, hsh(i + 3)]);
}

/* ---------- layer 2: the town below, layer 1: the far shore, layer 0: the horizon ---------- */
var L2 = 1080, F2 = 0.375, V2 = 0.3, H2 = 74, S2 = null, T2 = null, L1 = 360, F1 = 0.125, V1 = 0.1, H1 = 44, S1 = null, L0 = 180, S0 = null, WL = 40;
var WANT = [[0, 66], [170, 66], [330, 27], [560, 30], [760, 33], [900, 34], [1020, 30], [1250, 32], [1400, 45], [1560, 46], [1700, 40], [1950, 36], [2050, 38], [2230, 37], [2350, 31], [2580, 28], [2720, 66], [2880, 66]];
function p2(x, y, i) { x = wrap(x, L2); var r = y - T2[x] + 18; if (r >= 0 && r < H2) S2[x * H2 + r] = i; }
function b2(x, y, w, h, i) { for (var a = 0; a < w; a++) for (var b = 0; b < h; b++) p2(x + a, y + b, i); }
function bake2() {
  var x, s, r, w, h, y, n = 0, c, a, b, q, cols = ['#fcf0dc', '#f8d488', '#f4a898', '#a8d4dc', '#fcfaf4', '#f0c0c4', '#b8dcc0', '#f8b880']; S2 = new Uint16Array(L2 * H2); T2 = new Int32Array(L2);
  for (x = 0; x < L2; x++) { s = wrap(L - (x - 52) / F2, L); T2[x] = Math.round(poly(WANT, s) + V2 * G[Math.round(wrap(L - s, L))] + 5 * (n1(x / 36, 3) - 0.5)); }
  for (r = 0; r < 7; r++) for (x = 0; x < L2; x += w) { n++; w = 7 + Math.floor(hsh(n * 3.1) * 7); if (x + w > L2) w = L2 - x; h = 5 + Math.floor(hsh(n * 5.7) * 5); y = T2[wrap(x + (w >> 1), L2)] + 7 + r * 8 + Math.floor(hsh(n * 1.9) * 3); q = hsh(n * 2.7);
    if (q < 0.2) { for (a = -1; a < w + 1; a++) { c = Math.round(h * (0.55 + 0.6 * n1(a / 2.1, n)) * Math.sqrt(Math.max(0, 1 - Math.pow((a - w / 2) / (w / 2 + 1), 2)))); b2(x + a, y - c, 1, c + 14, m('#58a884', 6)); b2(x + a, y - c, 1, 2, m('#74c098', 2, 1)); } continue; }
    c = cols[Math.floor(hsh(n * 4.3) * 8)]; b2(x, y - h, w, h + 14, m(c)); b2(x, y - h, 1, h + 14, m(c, 4)); b2(x + w - 1, y - h, 1, h + 14, m(sc(c, 0.86))); for (a = 1; a < w - 2; a += 3) b2(x + a, y - h + 2, 2, 2, m('#7ca8c8', 1, Math.floor(hsh(n + a) * 6)));
    b2(x - 1, y - h - 1, w + 2, 1, m('#dc6c58')); b2(x, y - h - 2, w, 1, m('#f08868', 2, 1)); if (hsh(n * 9.1) > 0.4) b2(x + 1, y - h - 3, w - 2, 1, m('#f08868', 2, 0)); }
  /* landmarks: domed basilica, bell towers, cypresses */
  [90, 330, 520, 716, 905].forEach(function (x, i) { y = T2[x] + 8; if (i % 2 === 0) { b2(x - 9, y - 10, 18, 20, m('#fff8ec')); b2(x + 6, y - 10, 3, 20, m('#e0d4dc')); b2(x - 4, y - 14, 9, 4, m('#fcecd8')); for (a = 0; a < 6; a++) b2(x - 4 + Math.round(a * a * 0.13), y - 15 - a, 9 - 2 * Math.round(a * a * 0.13), 1, m(a > 3 ? '#a8e0dc' : '#80ccd0', a > 3 ? 2 : 0, 0)); b2(x, y - 23, 1, 3, m('#f8c860')); b2(x - 7, y - 6, 2, 4, m('#7ca8c8', 1, 1)); b2(x - 1, y - 6, 3, 5, m('#7ca8c8', 1, 2)); } else { b2(x - 3, y - 20, 7, 30, m('#fcecd8')); b2(x - 3, y - 20, 1, 30, m('#fcecd8', 4)); b2(x + 3, y - 20, 1, 30, m('#dccccc')); b2(x - 1, y - 17, 3, 4, m('#7088ac')); for (a = 0; a < 5; a++) b2(x - 4 + a, y - 21 - a, 9 - 2 * a, 1, m('#ec7858', a ? 2 : 0, a > 2 ? 0 : 1)); } });
}
function p1(x, y, i) { x = wrap(x, L1); if (y >= 0 && y < H1) S1[x * H1 + y] = i; }
function b1(x, y, w, h, i) { for (var a = 0; a < w; a++) for (var b = 0; b < h; b++) p1(x + a, y + b, i); }
/* height of the far shore over the water */
function far1(x) { x = wrap(x, L1); return Math.max(0, 30 * Math.pow(Math.max(0, 1 - Math.pow((x - 96) / 74, 2)), 0.9) + 2 * n1(x / 7, 5) * (x > 24 && x < 168 ? 1 : 0), 19 * Math.pow(Math.max(0, 1 - Math.pow((x - 222) / 58, 2)), 0.8)); }
var FUN = [122, 168]; /* foot and head of the funicular on the castle hill's right flank are taken from far1 */
function bake1() {
  var x, y, h, r, n = 0, w, a, c, q, hh; S1 = new Uint16Array(L1 * H1);
  for (x = 0; x < L1; x++) { h = Math.round(far1(x)); if (h < 1) continue; for (y = WL - h; y < WL; y++) p1(x, y, m(y < WL - h + 2 ? '#80c898' : '#64b08c', y < WL - h + 2 ? 2 : 6, y - WL + h)); p1(x, WL - 1, m('#f0dcc4')); }
  for (r = 0; r < 6; r++) for (x = 22 + r; x < 276; x += w) { n++; w = 3 + Math.floor(hsh(n * 3.3) * 4); h = far1(x + w / 2); y = WL - Math.round(h * (0.86 - r * 0.15)); if (h < 5 || y > WL - 3 || hsh(n * 1.7) < (r < 2 ? 0.5 : 0.22)) continue; hh = 3 + Math.floor(hsh(n * 7) * 2); c = ['#fcf0dc', '#f8d8a0', '#f4b4a4', '#fcfaf4', '#c8dce4'][Math.floor(hsh(n * 2.1) * 5)]; b1(x, y, w, hh, m(c)); b1(x, y, 1, hh, m(c, 4)); b1(x, y - 1, w, 1, m('#e88068', 2, 0)); if (w > 3) p1(x + 1 + n % 2, y + 1, m('#8cb0cc', 1, n % 6)); }
  /* the castle */
  y = WL - 30; for (a = 74; a < 118; a++) b1(a, y - (wrap(a, 4) < 2 ? 1 : 0), 1, 6, m('#f0d8b8')); [[72, 5, 8], [86, 7, 11], [100, 5, 9], [114, 5, 7]].forEach(function (e) { b1(e[0], y + 5 - e[2], e[1], e[2], m('#f8e4c4')); b1(e[0], y + 5 - e[2], 1, e[2], m('#f8e4c4', 4)); b1(e[0] + e[1] - 1, y + 5 - e[2], 1, e[2], m('#d8bcb0')); for (q = 0; q < e[1]; q += 2) p1(e[0] + q, y + 4 - e[2], m('#f8e4c4', 2, 0)); p1(e[0] + 2, y + 7 - e[2], m('#8cb0cc', 1, 1)); });
  /* track of the funicular: a straight cleared strip down the flank */
  for (x = 128; x < 160; x++) { y = funY(x); b1(x, y, 1, 3, m('#f0d4b8')); p1(x, y + 1, m('#a87c80')); } b1(125, funY(128) - 3, 5, 5, m('#f8d060')); b1(124, funY(128) - 4, 7, 1, m('#dc6c58', 2, 0)); b1(159, funY(159) - 3, 6, 5, m('#f8d060')); b1(158, funY(159) - 4, 8, 1, m('#dc6c58', 2, 0));
  /* harbour wall with its light */
  for (x = 288; x < 344; x++) { b1(x, WL - 3, 1, 3, m(x % 7 ? '#e0ccc4' : '#c8b4b4')); p1(x, WL - 4, m('#fff4e4', 2, 0)); } b1(291, WL - 13, 4, 10, m('#fffaf0')); b1(291, WL - 10, 4, 2, m('#ec5c5c')); b1(291, WL - 6, 4, 2, m('#ec5c5c')); b1(290, WL - 14, 6, 1, m('#5c7ca0')); b1(291, WL - 16, 4, 2, m('#ffe8a0', 1, 0)); b1(292, WL - 17, 2, 1, m('#ec5c5c', 2, 0));
}
function funY(x) { return Math.round(lerp(WL - 22, WL - 5, (x - 128) / 31)); }
function bake0() { /* far hills on the horizon and the long red bridge; rows 0..15 stand on the horizon */
  var x, h, y, a; S0 = new Uint16Array(L0 * 16); function p(x, y, i) { x = wrap(x, L0); if (y >= 0 && y < 16) S0[x * 16 + y] = i; }
  for (x = 0; x < L0; x++) { h = Math.round(Math.max(1.5, 2 + 4 * n1(x / 22.5, 7) + 1.2 * n1(x / 6, 8))); if (x > 92 && x < 160) h = Math.min(h, 1 + Math.round(Math.max(0, Math.abs(x - 126) - 28) / 2)); for (y = 16 - h; y < 16; y++) p(x, y, m('#88b8b8', 6)); }
  for (x = 90; x < 163; x++) { p(x, 11, m('#e87064')); a = x < 109 ? (x - 90) / 19 : x > 143 ? (162 - x) / 19 : Math.pow(Math.abs(x - 126) / 17, 2); y = Math.round(10 - 8 * a); p(x, y, m('#e87064')); if (x % 4 === 1) for (h = y; h < 11; h += 1) p(x, h, m('#e4a49c')); } [109, 143].forEach(function (q) { for (y = 1; y < 16; y++) { p(q, y, m('#dc5c54')); p(q + 1, y, m('#dc5c54')); } });
}

/* ---------- the trams: painted at four times the size, then turned as a whole, so every edge stays straight ---------- */
var TW = 224, TH = 132, TA = null, TB = null, TI = {}, TL = [null], PO = null;
function k_(col, k) { var n = col + (k || ''); if (TI[n]) return TI[n]; TL.push([col, k || '']); return (TI[n] = TL.length - 1); }
function trams() {
  var B, i, x; function r(x0, y0, x1, y1, i) { for (var y = Math.round((y0 + 32) * 4); y < Math.round((y1 + 32) * 4); y++) for (var x = Math.round((x0 + 28) * 4); x < Math.round((x1 + 28) * 4); x++) if (x >= 0 && x < TW && y >= 0 && y < TH) B[y * TW + x] = i; }
  function seat(x) { r(x, -17, x + 2, -15, k_('#cc8c60', 'i')); r(x, -17.5, x + 2, -17, k_('#f0c080', 'i')); }
  /* yellow and cream, five windows, clerestory roof */
  B = TA = new Uint8Array(TW * TH); r(-14, -6, 14, -3, k_('#5c5878')); r(-12, -5, 12, -4, k_('#847c98')); r(-26, -5, -20, -4, k_('#6c6484')); r(20, -5, 26, -4, k_('#6c6484')); r(-27, -6, -25, -5, k_('#6c6484')); r(25, -6, 27, -5, k_('#6c6484'));
  r(-25, -14, 25, -5, k_('#fcc428')); r(-25, -7, 25, -5, k_('#e8a424')); r(-24, -14, 24, -13, k_('#ffdc60')); r(-25, -10, 25, -9, k_('#fff4d8')); r(-25, -24, 25, -14, k_('#fff4dc')); r(-25, -15, 25, -14, k_('#f0dcc0')); r(-25, -23, 25, -22, k_('#fcc428'));
  for (i = 0; i < 5; i++) { x = -17 + i * 7; r(x, -22, x + 6, -15, k_('#a8d8ec', 'g')); r(x, -22, x + 6, -21, k_('#fff4cc', 'l')); if (i % 2 === 0) { seat(x + 0.7); seat(x + 3.3); } else r(x + 2.6, -21, x + 3.4, -15, k_('#f8c040', 'i')); }
  r(-24, -22, -19, -14, k_('#7cb4d4', 'c')); r(-24, -22, -22, -18, k_('#d8f0f8', 'c')); r(-18.6, -22, -18, -6, k_('#e8a424')); r(19, -22, 24, -7, k_('#a8d8ec', 'g')); r(19, -22, 24, -21, k_('#fff4cc', 'l')); r(21.2, -21, 22, -7, k_('#f8c040', 'i')); r(19, -9, 24, -7, k_('#c89c90', 'i')); r(24, -14, 25, -5, k_('#e8a424'));
  r(-26, -26, 26, -24, k_('#f4f0f4', 'r')); r(-26, -24.4, 26, -24, k_('#c8c0d0')); r(-25, -27, 25, -26, k_('#fcfcff', 'r')); r(-17, -29, 17, -27, k_('#fff4dc')); r(-17, -28.2, 17, -27.4, k_('#e0dce4')); r(-18, -30, 18, -29, k_('#f4f0f4', 'r'));
  r(-25, -30, -18, -26, k_('#e8a424')); r(-24, -29, -19, -27, k_('#fff4c8', 'l')); r(-27, -12, -25, -9, k_('#fff8d8', 'h')); r(25, -11, 26, -9, k_('#e85050'));
  /* the other line: sea green, four broad windows, plain round roof, longer body */
  B = TB = new Uint8Array(TW * TH); r(-17, -6, 17, -3, k_('#5c5878')); r(-28, -13, 28, -5, k_('#48b0a0')); r(-28, -7, 28, -5, k_('#38948c')); r(-28, -12, 28, -11, k_('#f8fcf4')); r(-28, -23, 28, -13, k_('#f8fcf4'));
  for (i = 0; i < 4; i++) { x = -18 + i * 9.5; r(x, -21, x + 7.5, -14, k_('#a8d8ec', 'g')); r(x, -21, x + 7.5, -20, k_('#fff4cc', 'l')); r(x + 1, -16, x + 3, -14, k_('#7c98c8', 'i')); r(x + 4.5, -16, x + 6.5, -14, k_('#7c98c8', 'i')); } r(-27, -21, -20, -14, k_('#a8d8ec', 'g')); r(20.5, -21, 27, -13, k_('#7cb4d4', 'c')); r(20.5, -21, 23, -17, k_('#d8f0f8', 'c')); r(-27, -24, 27, -23, k_('#48b0a0')); r(-25, -26, 25, -24, k_('#dce4ec', 'r')); r(-21, -27, 21, -26, k_('#ecf4f8', 'r')); r(27, -11, 28, -8, k_('#fff8d8', 'h')); r(-28, -10, -27, -8, k_('#e85050'));
  for (i = 0; i < 6; i++) for (x = 0; x < 6 - i * 1; x += 0.25) { }
  PO = new Float64Array(3 * 80);
}
/* tree crowns: irregular leafy outlines, three tones */
var CR = {};
function crowns() {
  function mk(w, h, a, b, c, dots, sd) { var g = [], x, y, t, u, k, v; for (y = 0; y < h; y++) g.push(new Uint16Array(w)); for (x = 0; x < w; x++) { u = 1 - Math.pow((x - w / 2 + 0.5) / (w / 2), 2); t = Math.round(h * (0.62 - 0.52 * Math.pow(u, 0.55)) + 3.4 * (n1(x / 2.1, sd) - 0.45)); v = Math.round(h * (0.66 + 0.3 * Math.pow(u, 0.5)) + 3.6 * (n1(x / 1.7, sd + 1) - 0.6)); for (y = Math.max(0, t); y < Math.min(h, v); y++) { k = y - t < 2 + 2.4 * n1(x / 2.6, sd + 2) ? a : y > v - 1 - h * 0.24 * (0.5 + n1(x / 3, sd + 3)) ? c : b; g[y][x] = y - t < 4 && (y - t < 2 || k === a) ? m(PAL[k].n, 2, y - t) : k; if (dots && y - t > 2 && hsh(x * 3.1 + y * 7.7 + sd) > 0.86 && !(x && g[y][x - 1] === dots) && !(y && g[y - 1][x] === dots)) g[y][x] = dots; } } return g; }
  CR.o = [0, 1, 2].map(function (i) { return mk(15 + i, 12, m('#7ccc88', 6), m('#54b078', 6), m('#40946c', 6), m('#ff9c38', 7), 11 + i * 5); });
  CR.j = [0, 1, 2].map(function (i) { return mk(40, 21 + i, m('#d8a8f4', 7), m('#b484e4', 7), m('#9468cc', 7), 0, 31 + i * 5); });
  CR.J = [0, 1, 2].map(function (i) { return mk(44, 20 + i, m('#e4b8fc', 7), m('#c090ec', 7), m('#a074d8', 7), 0, 51 + i * 5); });
}

/* ---------- light ---------- */
var D, U, N, S, t, dt, w1, pr, SK, AMB, DAMB, WQ, LMP, HZ, HZC, SUN, MOON, WD, LC, RIM, RIA, NLIT, cv, slu, fld, wet, chop, fl, VS, CX3, CY3, CYF, HGT, BASE, SLP;
var B0 = new Uint8Array(6000), B1 = new Uint8Array(6000), B2 = new Uint8Array(6000), B3 = new Uint8Array(6000), PT = new Uint8Array(400);
function mixw(f) { var r = 1e-9, i, v; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) r += f(SC[PN[i]]) * v; return r; }
function mixc(f) { var r = 1e-7, g = 1e-7, b = 1e-7, i, j, v, e, q, hw = [D, U, N]; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) { e = f(SC[PN[i]]); for (j = 0; j < 3; j++) if ((q = hw[j] * v)) { var c = C(e[j]); r += c[0] * q; g += c[1] * q; b += c[2] * q; } } return [r, g, b]; }
function A(col, z) { var k = z || 0, q = LC[k] || (LC[k] = {}), e = q[col]; if (e) return e; e = C(col); return (q[col] = mix([e[0] * AMB[0] / 255, e[1] * AMB[1] / 255, e[2] * AMB[2] / 255], HZC, clamp(HZ * (0.3 + 0.7 * k) + k * 0.34, 0, 0.94))); }
/* a whole layer's colours, once per frame */
function tones(o, z) {
  var i, e, k, r, g, b, q, f, haz = clamp(HZ * (0.12 + 0.88 * z) + z * 0.36, 0, 0.92), gold = U * SUN, w = mix(SK[2], '#ffffff', 0.75), sn = mix(AMB, '#ffffff', 0.35), ap = [0, 0, 0, 0, 0, 0, 0, 0], tr = S.fa2, leaf = 1 - 0.1 * cv;
  var g0 = mix(SK[0], SK[1], 0.55), lt = [C('#ffd878'), C('#ffc060'), C('#ffe8a4'), C('#ffb058'), C('#ffdc90'), C('#ffcc68')]; for (i = 0; i < 4; i++) { ap[i] = tr * (0.5 + 0.45 * Math.cos(t * 5 - i * PI / 2)); ap[i + 4] = tr * (0.35 + 0.35 * Math.cos(t * 5 - i * PI / 2 - 0.8)); }
  for (i = 1; i < NP; i++) {
    e = PAL[i]; k = e.k; r = e.r * AMB[0] / 255; g = e.g * AMB[1] / 255; b = e.b * AMB[2] / 255; q = haz; if (e.w > 0) { r *= 1 + 0.42 * e.w * N; g *= 1 - 0.06 * e.w * N; b *= 1 + 0.5 * e.w * N; }
    if (k === 1) { f = clamp((NLIT - 0.12 - e.p * 0.13) * 6, 0, 1); r = lerp(lerp(r, g0[0], 0.45), lt[e.p % 6][0], f); g = lerp(lerp(g, g0[1], 0.45), lt[e.p % 6][1], f); b = lerp(lerp(b, g0[2], 0.45), lt[e.p % 6][2], f); if (gold > 0.05 && f < 0.5) { r = lerp(r, 255, 0.5 * gold); g = lerp(g, 190, 0.4 * gold); } q *= 1 - 0.55 * f; }
    else if (k === 2) { f = clamp(cv * 5 - e.p * 1.1 - z, 0, 1); f = Math.max(f, clamp(S.ha * 3 - e.p * 3, 0, 0.8), clamp(slu * 3.4 - e.p * 2.2, 0, 0.85)); if (RIA > 0.02 && e.p < 2) { r += (RIM[0] - r) * RIA * 0.5; g += (RIM[1] - g) * RIA * 0.5; b += (RIM[2] - b) * RIA * 0.5; } r += (sn[0] - r) * f; g += (sn[1] - g) * f; b += (sn[2] - b) * f; }
    else if (k === 3) { r += (255 - r) * gold * 0.34; g += (184 - g) * gold * 0.34; b += (84 - b) * gold * 0.4; if (wet > 0.05) { r += (SK[1][0] - r) * wet * 0.12; g += (SK[1][1] - g) * wet * 0.12; b += (SK[1][2] - b) * wet * 0.12; } }
    else if (k === 4) { r += (RIM[0] - r) * RIA * 0.8; g += (RIM[1] - g) * RIA * 0.8; b += (RIM[2] - b) * RIA * 0.8; }
    else if (k === 5) { f = clamp(cv * 3 - (e.p > 3 ? 1.6 : 0.4), 0, e.p > 3 ? 0.55 : 1) + clamp(slu * 1.2 - (e.p > 3 ? 1 : 0.4), 0, 0.7); r += (sn[0] - r) * f; g += (sn[1] - g) * f; b += (sn[2] - b) * f; f = ap[e.p]; r += (w[0] - r) * f; g += (w[1] - g) * f; b += (w[2] - b) * f; }
    else if (k === 6) { r *= leaf; g *= leaf; }
    if (fl > 0.02 && (k === 4 || k === 2)) { r += (255 - r) * fl * 0.55; g += (248 - g) * fl * 0.55; b += (255 - b) * fl * 0.55; }
    k = i * 3; o[k] = r + (HZC[0] - r) * q; o[k + 1] = g + (HZC[1] - g) * q; o[k + 2] = b + (HZC[2] - b) * q;
  }
}
function gust(x) { var u = (t * 34 - x) / 170, n = Math.floor(u); u -= n; return clamp(0.2 + (0.6 + 0.35 * hsh(n * 3.1)) * (u < 0.22 ? sm(u / 0.22) : sm((1 - u) / 0.6)), 0, 1); }

/* ---------- sky ---------- */
/* one cloud mass with a flat base: outline from points, small steps on top, three flat tones lit from the left */
function mass(x0, e, hi, md, lo, n) { var x, a, b, w = e.t[e.t.length - 1][0], h, k; for (x = 0; x <= w; x++) { if (x0 + x < 0 || x0 + x >= W) continue; a = Math.round(poly(e.t, x) + 2.6 * (n1(x / 3.1, n + 2) - 0.5) + 1.6 * (n1(x / 8, n + 4) - 0.5)); b = Math.round(poly(e.b, x) + 1.4 * n1(x / 9, n)); h = b - a; if (h < 1) continue; vl(x0 + x, a, h, md); k = Math.round(clamp(h * (0.5 - 0.3 * x / w) + 1.6 * (n1(x / 4.3, n + 7) - 0.4), 1, h)); vl(x0 + x, a, k, hi); if (h > 3) { k = Math.max(1, Math.round(h * (0.2 + 0.2 * x / w))); vl(x0 + x, b - k, k, lo); } } }
var CLOUD = {
  partly: { x: 66, t: [[0, 13], [5, 10], [12, 8], [16, 4], [27, 3], [31, 6], [41, 5], [46, 8], [56, 9], [64, 13]], b: [[0, 14], [20, 15], [64, 14]] },
  partly2: { x: 8, t: [[0, 13], [8, 11], [13, 8], [21, 7], [26, 10], [36, 12], [44, 14]], b: [[0, 14], [22, 15], [44, 14]] },
  windy: { x: 8, t: [[0, 13], [12, 11], [24, 9], [38, 8], [50, 10], [66, 13]], b: [[0, 14], [30, 13], [66, 14]] },
  windy2: { x: 76, t: [[0, 11], [10, 9], [20, 6], [34, 5], [46, 9]], b: [[0, 12], [22, 11], [46, 10]] }
};
var EDGEP = { cloudy: [[0, 10], [30, 13], [58, 11], [84, 14], [110, 9], [128, 7]], rain: [[0, 16], [34, 19], [60, 17], [88, 20], [128, 16]], downpour: [[0, 21], [50, 20], [90, 22], [128, 20]], hail: [[0, 2], [28, 5], [52, 8], [74, 13], [100, 14], [128, 17]], sleet: [[0, 17], [26, 14], [50, 18], [90, 15], [128, 17]], snow: [[0, 10], [40, 13], [80, 11], [128, 15]], storm: [[0, 21], [18, 20], [40, 17], [62, 19], [84, 13], [108, 9], [128, 5]] };
function sheet(n, a, c, c2, amp) { var p = EDGEP[n], x, y, u; if (a < 0.02) return; for (x = 0; x < W; x++) { y = Math.round(poly(p, x) + amp * (n1((x + S.cl * 1.6) / 17, 31) - 0.5) - (1 - sm(a)) * 30); if (y < 1) continue; vl(x, 0, y, c); u = Math.round(2 + 2 * n1((x + S.cl) / 23, 9)); vl(x, y - u, u, c2); } }
function streaks(n, a, col, y0, y1, th, sd) { for (var i = 0; i < n; i++) { var K = 44 + hsh(i * 3 + sd) * 46, x = wrap(i * 57 + hsh(i + sd) * 40 + S.cl * (1.2 + hsh(i * 7) * 1.1), 214) - 84, y = y0 + (y1 - y0) * hsh(i * 5.3 + sd), b, c; for (b = 0; b < K; b++) { c = th * Math.pow(Math.sin(b / K * PI), 0.8) * (0.5 + n1(b / 9, i + sd)); if (c > 0.4) vl(Math.round(x + b), Math.round(y), Math.round(c), col, a); } } }
function sky() {
  var y, x, q, c, i, a, hi, md, lo, e, n, xs = ['partly', 'partly2', 'windy', 'windy2'];
  for (y = 0; y <= HZN; y++) { q = Math.floor(y / 2) * 2 / (HZN - 1) * 2; c = q < 1 ? mix(SK[0], SK[1], q) : mix(SK[1], SK[2], Math.min(1, q - 1)); hl(0, y, W, c); }
  a = N * clamp(w1.clear + w1.partly * 0.7 + w1.windy * 0.8 + w1.hail * 0.3, 0, 1); if (a > 0.05) for (i = 0; i < 34; i++) px(Math.floor(hsh(i * 17.3 + 9) * W), Math.floor(hsh(i * 29.7 + 3) * 21), i % 6 ? '#c0ccff' : '#ffffff', a * (0.3 + 0.4 * hsh(i) + 0.15 * Math.sin(t * 0.8 + i)));
  a = SUN * (1 - N) * (1 - sm(w1.lightning * 2)); x = Math.round(lerp(98, SXU, sm(U + N))); y = Math.round(lerp(9, SYU, sm(U + N)) + N * 14 + (1 - clamp((SUN - 0.3) * 2.5, 0, 1)) * (U > 0.5 ? 14 : -60) - 60 * sm(S.sh) * D);
  if (a > 0.02) { glow(x, y, U > 0.3 ? 34 : 13, mix('#fff0b0', mix(SK[2], '#ff9840', 0.5), U), (0.26 + 0.12 * U) * a); disc(x, y, 4 + Math.round(U), mix(SK[2], mix('#fff4a8', '#fffad8', U), clamp(a * 1.3, 0, 1))); }
  if (N * MOON > 0.03) { y = MY + Math.round((1 - N) * 24); glow(MX, y, 15, '#90b0f0', 0.36 * N * MOON * (1 - sm(w1.lightning * 2))); disc(MX, y, 4, mix(SK[1], '#fffae0', clamp(MOON * 1.2, 0, 1)), (1 - sm(w1.lightning * 2))); if (MOON > 0.6 && w1.lightning < 0.2) { rect(MX + 1, y - 2, 2, 2, '#e4dccc'); px(MX - 2, y + 2, '#e4dccc'); } }
  hi = mix(mix(C('#ffffff'), mix(SK[2], '#ffffff', 0.25), U), mix(SK[2], '#ffffff', 0.35), N); md = mix(mix(C('#e8f4fa'), mix(SK[1], SK[2], 0.35), U), mix(SK[1], SK[2], 0.5), N); lo = mix(mix(C('#bcd8ec'), mix(SK[0], SK[1], 0.75), U), mix(SK[0], SK[1], 0.8), N);
  for (n = 0; n < 4; n++) { e = CLOUD[xs[n]]; i = S.m[xs[n]]; if (i > 129 || i < -75) continue; mass(Math.round(i + Math.sin(t * 0.05 + e.x) * 3), e, hi, md, lo, e.x + 9); }
  overcast(); if (S.sfr.on) STORMF.draw(S.sfr, fb, 128, 64, [D, U, N], SK, null, null);
}
function overcast() {
  var a, x, y; sheet('cloudy', w1.cloudy, mix(SK[0], SK[1], 0.25), mix(SK[0], SK[2], 0.4), 3); a = w1.cloudy; if (a > 0.03) streaks(4, 0.5 * a, mix(SK[1], SK[2], 0.3), 3, 11, 2, 5);
  sheet('sleet', w1.sleet, mix(SK[0], SK[1], 0.2), mix(SK[0], SK[2], 0.25), 4); a = w1.sleet; if (a > 0.03) streaks(3, 0.5 * a, mix(SK[0], '#201c30', 0.12), 2, 9, 3, 15);
  sheet('rain', w1.rain, mix(SK[0], SK[1], 0.25), mix(SK[0], SK[2], 0.22), 3); a = w1.rain; if (a > 0.03) streaks(5, 0.5 * a, mix(SK[0], '#142040', 0.16), 1, 13, 3.4, 7);
  sheet('downpour', w1.downpour, mix(SK[0], SK[1], 0.3), mix(SK[0], SK[2], 0.2), 2); sheet('hail', w1.hail, mix(SK[0], '#3c5888', 0.4), mix(SK[0], mix(SK[2], '#ffffff', 0.3), 0.55), 4); sheet('snow', w1.snow, mix(SK[0], SK[1], 0.4), mix(SK[1], SK[2], 0.35), 2);
  sheet('storm', w1.storm, mix(SK[0], '#182438', 0.16), mix(SK[0], SK[2], 0.24), 6); a = w1.storm; if (a > 0.3) for (x = 0; x < W; x++) { y = Math.round(poly(EDGEP.storm, x) * 0.5 + 4 * n1((x - S.cl) / 19, 8)); vl(x, y, 3, mix(SK[0], SK[1], 0.32), a); }
}
/* PLACEHOLDER for the shared storm cloud (on hold): one long quiet front far out over the bay, glowing from inside */
var FRONT = { t: [[0, 9], [6, 6], [20, 5], [27, 3], [44, 4], [52, 3], [66, 6], [74, 7], [84, 11]], b: [[0, 13], [30, 14], [84, 13]] };
function rainbow() { var a = S.rb * D, cols, x, i, r, d, y; if (a < 0.02) return; cols = ['#ff6c6c', '#ffb850', '#fff080', '#70d890', '#68b0ff', '#b088f4']; for (x = 0; x < 96; x++) for (i = 0; i < 6; i++) { r = 47 - i; d = r * r - (x - 46) * (x - 46); if (d < 0) continue; y = Math.round(54 - Math.sqrt(d)); if (y <= HZN) px(x, y, cols[i], a * 0.5); } }

/* ---------- the bay ---------- */
function sea() {
  var y, q, c, i, x, top = mix(SK[2], WQ, 0.45), deep = mix(WQ, '#103068', 0.1 + 0.08 * D), lt = mix(SK[2], '#ffffff', 0.4), gl = clamp(SUN * (D + U) + MOON * N, 0, 1);
  for (y = HZN + 1; y < H; y++) { q = Math.floor(Math.pow((y - HZN) / 38, 0.7) * 8) / 8; c = q < 0.5 ? mix(top, WQ, q * 2) : mix(WQ, deep, q * 2 - 1); hl(0, y, W, c); }
  hl(0, HZN + 1, W, mix(top, deep, 0.35), 0.5);
  if (U * SUN > 0.05) path(SXU, U * SUN, mix(SK[2], '#fff0a8', 0.5)); if (N * MOON > 0.05) path(MX, N * MOON * 0.9, C('#dce8ff'));
  if (gl > 0.05 && D > 0.02) for (i = 0; i < 54; i++) { y = HZN + 2 + Math.floor(hsh(i * 7.7) * 34); x = Math.floor(hsh(i * 3.3) * 124); q = Math.sin(t * (0.9 + hsh(i)) + i * 2.4); if (q > 0) hl(x, y, 2 + ((y - HZN) >> 3), '#ffffff', q * 0.75 * gl * D * (1 - chop * 0.7)); }
  for (i = 0; i < 18; i++) { q = hsh(i * 5.7); y = HZN + 3 + Math.floor(q * 30); x = wrap(hsh(i * 3.9) * 170 - VS * (0.0625 + 0.08 * q) + t * WD * 4, 170) - 26; hl(Math.round(x), y, 6 + Math.round(q * 13), i & 1 ? lt : deep, (i & 1 ? 0.24 : 0.3)); }
  if (chop > 0.04) for (i = 0; i < 22; i++) crest(i, lt, deep);
}
function path(x0, a, col) { for (var y = HZN + 1; y < H; y++) { var q = y - HZN, n = Math.sin(t * 1.2 + y * 1.7), k = Math.sin(t * 0.9 + y * 2.9 + 1), w = 5 + Math.round(q * 0.3 + 2.2 * n), s = 1 - chop * 0.35; hl(Math.round(x0 - w / 2 + k * (0.4 + q * 0.09)), y, w, col, a * 0.85 * s); if ((y & 1) && k > 0) hl(Math.round(x0 + (n > 0 ? 6 : -10) + q * 0.1), y, 4, col, a * 0.5 * s); } }
/* whitecap: a thin rising crest line that runs before the wind, foam streaks behind it */
function crest(i, lt, deep) { var q = hsh(i * 6.1), y = Math.round(HZN + 3 + q * q * 32), z = 0.5 + q, u = Math.sin(t * 0.8 + i * 2.1), w, x; if (u < 0 || hsh(i * 9.1) > chop * 1.1) return; x = Math.round(wrap(hsh(i * 5.1) * 180 - VS * 0.12 + t * (6 + 5 * z), 180) - 30); w = Math.round((3 + 9 * z) * u); hl(x, y, w, '#ffffff', 0.9 * Math.min(1, u * 2)); hl(x + (w >> 1), y - 1, Math.round(w * 0.45), '#ffffff', 0.8 * Math.min(1, u * 2)); hl(x - w - 1, y + 1, w, lt, 0.4 * u); if (w > 5) hl(x + 1, y + 1, w - 1, deep, 0.5); }
/* ships: far freighter on the horizon, ferry and sails nearer; all keep to the open bay */
function ships() {
  var y = Math.round(HGT * 0.045), x, c = A('#fcfcfc', 0.6), d = A('#dc6c60', 0.6), n = Math.max(NLIT, 0), i, e, o = VS * 0.0625;
  x = Math.round(wrap(90 - o - t * 0.7, 260) - 40); hl(x, HZN - 1, 19, d); hl(x + 1, HZN, 17, d); hl(x + 3, HZN - 2, 10, A('#f0c070', 0.6)); rect(x + 14, HZN - 5, 3, 4, c); if (n > 0.3) px(x + 15, HZN - 4, '#ffe0a0', n);
  /* ferry with a lit row */ x = Math.round(wrap(150 - VS * 0.09 + t * 2.1, 300) - 60); i = HZN + 5 + y; hl(x, i, 16, c); hl(x + 1, i + 1, 14, A('#48a4a0', 0.4)); hl(x + 3, i - 1, 10, n > 0.3 ? mix(c, '#ffd880', n) : A('#80b0cc', 0.4)); hl(x + 3, i - 2, 11, c); rect(x + 9, i - 4, 2, 2, A('#f0a050', 0.4)); hl(x - 8, i + 1, 7, '#ffffff', 0.4);
  if (chop < 0.5) for (e = 0; e < 3; e++) { x = Math.round(wrap(40 + e * 71 - VS * 0.075 - t * (0.9 + 0.3 * e), 230) - 40); i = HZN + 3 + e * 2 + Math.round(y * (0.6 + e * 0.3)); for (d = 0; d < 5 + e; d++) hl(x + 1, i - 6 - e + d, 1 + Math.round(d * 0.6), e === 1 ? A('#ffd49c', 0.3) : A('#ffffff', 0.3)); hl(x - 1, i - 1, 6, A('#6c7ca8', 0.3)); }
}

/* ---------- drawing the layers ---------- */
function blit(o, off, pal, len, hh, y0) { var x, y, X, a, b, i, p, q; for (x = 0; x < W; x++) { X = wrap(x + off, len) * hh; a = y0 < 0 ? -y0 : 0; b = Math.min(hh, H - y0); for (y = a, p = ((y0 + a) * W + x) * 3; y < b; y++, p += W * 3) if ((i = o[X + y])) { q = i * 3; fb[p] = pal[q]; fb[p + 1] = pal[q + 1]; fb[p + 2] = pal[q + 2]; } } }
function blitv(o, off, pal, len, hh, top, y0) { /* columns with their own heights */ var x, y, X, a, b, i, p, q, yy; for (x = 0; x < W; x++) { X = wrap(x + off, len); yy = top[X] + y0; X *= hh; a = yy < 0 ? -yy : 0; b = Math.min(hh, H - yy); for (y = a, p = ((yy + a) * W + x) * 3; y < b; y++, p += W * 3) if ((i = o[X + y])) { q = i * 3; fb[p] = pal[q]; fb[p + 1] = pal[q + 1]; fb[p + 2] = pal[q + 2]; } else if (hh === H2 && y > 30) { } } }
/* fog lies in the low town like a slow tide, its top torn, towers stand out of it */
function bank(y0, amp, sp, sd, a) { if (a < 0.02) return; var x, y, h, c = mix(SK[2], '#ffffff', 0.55 * D + 0.12 * U + 0.06 * N); for (x = 0; x < W; x++) { h = y0 - amp * n1((x + t * sp * 6 + VS * sp * 0.3) / 26, sd) - amp * 0.4 * n1((x + t * sp * 9) / 9, sd + 1); y = Math.floor(h); vl(x, y - 2, 2, c, a * 0.4); vl(x, y, 3, c, a * 0.75); vl(x, y + 3, H - y - 3, c, a); } }
function funicular() { /* two little cars change places on the far slope */
  var o = Math.round(VS * F1), y0 = Math.round(HGT * V1), q = 0.5 - 0.5 * Math.cos(t * 0.16), i, x, u, y; for (i = 0; i < 2; i++) { u = 131 + 24 * (i ? 1 - q : q); x = Math.round(wrap(u - o, L1)); if (x > 200) x -= L1; if (x < -6 || x > W) continue; y = funY(u) + y0 - 3 - (i ? 0 : 1); rect(x, y, 4, 3, i ? A('#fcf4dc', 0.4) : A('#f06058', 0.4)); hl(x + 1, y + 1, 2, NLIT > 0.4 ? mix(A('#90bcd8', 0.4), '#ffdc88', NLIT) : A('#90bcd8', 0.4)); } }
/* the light on the harbour wall, and in storm the seas that break over it */
function mole() {
  var o = Math.round(VS * F1), y0 = Math.round(HGT * V1) + WL, x = wrap(292 - o, L1), i, a, q, h, k, c = mix(SK[2], '#ffffff', 0.7), v; if (x > 220) x -= L1; a = clamp(NLIT * 1.2, 0, 1) * Math.pow(0.5 + 0.5 * Math.sin(t * 1.05), 3); glow(x + 1, y0 - 15, 9, '#ffe8a0', a * 0.9);
  if (w1.storm < 0.1) return; for (k = 0; k < 3; k++) { q = wrap(t / 4.4 + k * 0.37, 1); v = Math.floor(t / 4.4 + k * 0.37); q /= 0.6; if (q > 1) continue; i = x + 4 + Math.floor(hsh(v * 3.1 + k) * 34); plume(i, y0 - 2, 15, 17 * w1.storm, q, v + k * 7, c); } }
/* spray thrown up by a breaking sea: a leaning fan of uneven pointed tongues with torn tips */
function plume(x, y, w, hh, q, sd, c) {
  var j, k, h, e, v, f = Math.sin(Math.min(1, q * 1.05) * PI), c2 = mix(c, WQ, 0.35), c3 = mix(c, WQ, 0.6); for (j = 0; j < w; j++) { e = Math.pow(Math.min(1, (j + 1) / (w * 0.3), (w - j) / (w * 0.45)), 0.6); h = Math.round(hh * f * e * (0.35 + 0.75 * n1(j / 4.1, sd) + 0.22 * (hsh((j >> 1) * 3.7 + sd) - 0.3)));
    for (k = 0; k < h; k++) { v = n1(j * 0.62 + k * 0.1, sd + 9) + 0.35 * (k / h - 0.4); if (k > h * 0.7 && v < 0.42) continue; px(x + j + Math.round(k * 0.34), y - k, k > h - 2 || v > 0.58 ? c : v > 0.36 ? c2 : c3); } if (h > 5 && q > 0.3 && j % 3 === 1) px(x + j + Math.round(h * 0.4) + 1, y - h - 1 - Math.round(q * 3 * hsh(j)), c); } }
/* boats in the harbour basin behind the quay */
var BOAT = [[-70, '#f07060', 24], [-22, '#5cb0d0', 19], [26, '#fcf4e4', 27], [74, '#58b494', 21]];
function boats() { var i, j, x, y, e, b; for (i = 0; i < 4; i++) { e = BOAT[i]; x = scrX(X(e[0])); if (x < -24 || x > W + 24) continue; b = Math.sin(t * (0.9 + WD * 0.8) + i * 2) * (0.6 + 1.6 * chop); y = GI[X(e[0])] - CY3 - 13 + Math.round(b); vl(x + 9, y - e[2], e[2], A('#a88c94')); thin(x + 9, y - e[2], x + 1, y - 3, A('#d0c4d0'), 0.7, 0.7); thin(x + 9, y - e[2], x + 19, y - 3, A('#d0c4d0'), 0.7, 0.7); hl(x, y - 3, 20, A('#fffaf0')); for (j = 0; j < 8; j++) hl(x + 1 + (j >> 1), y - 2 + j, 18 - j, A(e[1])); rect(x + 11, y - 6, 6, 3, A('#fffaf0')); hl(x + 12, y - 5, 4, NLIT > 0.4 ? mix(A('#80a8c0'), '#ffdc88', NLIT) : A('#80a8c0')); } }
function scrX(w) { var x = wrap(w - CX3, L); return x > L / 2 ? x - L : x; }
function crown(e, front) {
  var x = scrX(e[0]), i, j, r, g, q, y, w, k, sh, tw = 2, le = WD * (0.6 + 2.6 * gust(x)), P = front ? B3 : B3; if (x < -30 || x > W + 30) return; g = CR[e[1]][Math.floor(e[3] * 3) % 3]; w = g[0].length; y = GI[e[0]] - CY3 + (front ? 9 : -9); for (j = 0; j < e[2]; j++) rect(x - (tw >> 1) + Math.round(le * 0.5 * Math.pow(j / e[2], 2)), y - j, tw, 1, A(front ? '#a07c94' : '#b08c98')); y -= e[2] + g.length - (e[1] === 'o' ? 4 : 6);
  for (j = 0; j < g.length; j++) { r = g[j]; sh = x - (w >> 1) + Math.round(le * (1 - 0.5 * j / g.length)); q = y + j; if (q < 0 || q >= H) continue; for (i = 0; i < w; i++) if ((k = r[i]) && sh + i >= 0 && sh + i < W) { var p = (q * W + sh + i) * 3; k *= 3; fb[p] = P[k]; fb[p + 1] = P[k + 1]; fb[p + 2] = P[k + 2]; } } }
function palm(e) { var x = scrX(e[0]), y = GI[e[0]] - CY3 - 9, j, i, k, X0 = x, le = WD * (1 + 3 * gust(x)), c = [A('#58b47c'), A('#40987c'), A('#78cc90')], a, u, xx, yy; if (x < -20 || x > W + 20) return; for (j = 0; j < e[2]; j++) { u = j / e[2]; X0 = x + Math.round(2 * u * u + le * u * u); rect(X0, y - j, 2, 1, A(j % 4 ? '#c89c90' : '#a87c84')); } y -= e[2]; for (k = 0; k < 7; k++) { a = [-3.0, -2.55, -2.1, -1.5, -0.95, -0.5, -0.1][k] + 0.06 * Math.sin(t * 1.3 + k); for (i = 0; i < 12; i++) { u = i / 12; xx = X0 + 1 + Math.cos(a) * i * 0.95 + le * u; yy = y + Math.sin(a) * i * 0.75 + 7 * u * u; rect(Math.round(xx), Math.round(yy), 2, i > 2 && i < 9 ? 2 : 1, c[k % 3]); } } if (cv > 0.4) for (k = 0; k < 5; k++) hl(X0 - 4 + k * 2, y - 2 + (k % 2), 2, A('#ffffff')); }
function smoke() { var i, j, e, x, y, q, a = clamp((w1.cloudy + w1.snow + w1.rain * 0.6 + w1.sleet + w1.lightning + w1.clear * 0.5 * (1 - D) + w1.fog * 0.4), 0, 1), c = mix(SK[2], '#ffffff', 0.35); if (a < 0.05) return; for (i = 0; i < STK.length; i++) { e = STK[i]; if (e[2] % 2) continue; x = scrX(wrap(e[0], L)); if (x < -5 || x > W + 25) continue; y = e[1] - CY3; for (j = 0; j < 7; j++) { q = wrap(t * 0.17 + j / 7 + hsh(i), 1); hl(Math.round(x + q * q * 14 * (0.5 + WD) + Math.sin(q * 7 + i) * 1.2), Math.round(y - q * 15), 2 + Math.round(q * 3), c, a * 0.7 * Math.min(1, q * 6) * (1 - q)); hl(Math.round(x + q * q * 14 * (0.5 + WD)) + 1, Math.round(y - q * 15) - 1, 1 + Math.round(q * 2), c, a * 0.55 * Math.min(1, q * 6) * (1 - q)); } } }

/* ---------- street, rails, wires ---------- */
var RD = new Float64Array(3 * 100), GS = new Float64Array(W), POLE = 96;
/* bands across the street, in quarter pixels from 12 above the near rail to 9 below it */
function street() {
  var i, d, c, x, y, k, p, r, g, b, o, xw, q, u, f, flo, sl, a, rd = mix(A('#c4b8c8'), SK[1], 0.05 + wet * 0.2), wt = mix(mix(SK[1], SK[2], 0.6), '#ffffff', 0.2), kb = A('#f8ecdc'), pv = A('#e8d8d0'), st = mix(A('#787494'), '#ffffff', 0.05), sh = mix(st, mix(SK[2], '#ffffff', 0.5), 0.75), gt = A('#a898b0'), sn = mix(AMB, '#ffffff', 0.35), wh = clamp(cv * 1.15, 0, 1), ss = mix(sn, rd, 0.45), W1 = mix(wt, '#ffffff', 0.45);
  if (N > 0.2 || U > 0.2) rd = mix(rd, mix(SK[0], SK[1], 0.5), 0.2 * N); if (wet > 0.02) { rd = mix(rd, mix(SK[0], SK[1], 0.6), wet * 0.3); gt = mix(gt, wt, wet * 0.75); }
  rd = mix(rd, sn, wh * 0.88); rd = mix(rd, ss, slu * 0.55); kb = mix(kb, sn, wh); pv = mix(pv, sn, wh); if (S.ha > 0.02) { rd = mix(rd, sn, S.ha * 0.35); pv = mix(pv, sn, S.ha * 0.5); } gt = mix(gt, sn, wh * 0.7); gt = mix(gt, mix(ss, st, 0.3), slu * 0.5);
  for (i = 0; i < 84; i++) { d = -12 + i / 4; c = d < -10 ? pv : d < -9 ? kb : d < -8 ? gt : d < 4 ? rd : d < 5 ? gt : d < 7 ? kb : pv; q = d >= -7 && d < -6.25 || d >= -5 && d < -4 ? 0.6 : d >= -2 && d < -1.25 ? 0.7 : d >= 0 && d < 1 ? 1 : 0; if (q) c = mix(c, d >= 0 && d < 0.5 ? sh : st, q * (1 - 0.72 * wh)); RD[i * 3] = c[0]; RD[i * 3 + 1] = c[1]; RD[i * 3 + 2] = c[2]; }
  for (x = 0; x < W; x++) { g = GS[x] = gy(VS + x + 0.5 - TX) - CYF; }
  streetPix(); flow();
}
function streetPix() { var x, y, g, k, i, p, d, xw, r, a, b, e, f, n; for (x = 0; x < W; x++) { g = GS[x]; xw = x + CX3; n = Math.min(H, Math.ceil(g + 9)); for (y = Math.max(0, Math.floor(g - 12)); y < n; y++) { r = a = b = 1e-9; e = 0; for (k = 0; k < 4; k++) { i = Math.floor((y + k / 4 + 0.125 - g + 12) * 4); if (i < 0 || i > 83) continue; i *= 3; r += RD[i]; a += RD[i + 1]; b += RD[i + 2]; e++; } if (!e) continue; d = Math.floor(y - g + 12.5); f = d > 3 && d < 17 && d !== 12 ? ((xw + (d >> 1) * 4) % 7 === 0 ? 0.945 : (xw + (d >> 1) * 4) % 7 < 3 && (d & 1) ? 1.03 : 1) : d > 16 && wrap(xw, 10) === 0 ? 0.94 : 1; f *= 1 / e; p = (y * W + x) * 3; if (e < 4) { e /= 4; fb[p] += (r * f - fb[p]) * e; fb[p + 1] += (a * f - fb[p + 1]) * e; fb[p + 2] += (b * f - fb[p + 2]) * e; } else { fb[p] = Math.min(255, r * f); fb[p + 1] = Math.min(255, a * f); fb[p + 2] = Math.min(255, b * f); } } } }
/* water always runs down the slope; on the level it stands in puddles */
function flow() {
  var x, xw, s, dir, a, q, k, c = mix(SK[2], '#ffffff', 0.75), c2 = mix(mix(WQ, SK[1], 0.6), '#ffffff', 0.15), y, n = Math.max(wet, slu * 0.7), lane = [-8.5, 4.5, -3.4, 2.5, -6]; if (n > 0.05) for (x = 0; x < W; x++) { xw = x + VS - TX; s = slope(xw); dir = s > 0 ? 1 : -1; a = clamp(Math.abs(s) * 5, 0.12, 1); xw = Math.floor(xw); for (k = 0; k < 5; k++) { if (k > 1 && fld < 0.1) break; q = n1((xw * 1 - dir * t * (18 + 5 * k)) / (4.5 + k), 60 + k); y = GS[x] + lane[k]; if (k < 2) { if (q > 0.42) px(x, y, c, n * a * (q > 0.62 ? 0.95 : 0.5)); if (fld > 0.2) px(x, y - 1, q > 0.5 ? c : c2, fld * a * 0.7); } else if (q > 0.5) px(x, y, q > 0.68 ? c : c2, fld * a * 0.85); } }
  if (wet > 0.1) for (k = 0; k < 9; k++) { xw = Math.floor((VS - TX) / 41 + k - 1); q = xw * 41 + 20; s = Math.abs(slope(q)); if (s > 0.06) continue; x = Math.round(q - VS + TX); for (s = -6; s < 7; s++) if (x + s >= 0 && x + s < W) px(x + s, GS[x + s] + 2.2, c2, wet * 0.85); hl(x - 3 + Math.round(2 * Math.sin(t * 2 + k)), GS[clamp(x, 0, 127)] + 2.2, 3, c, wet * 0.8); }
  if (S.ha > 0.05) for (k = 0; k < 46; k++) { q = Math.floor((VS - TX) / 3) + k; if (hsh(q * 3.7) > S.ha * 0.85) continue; s = slope(q * 3); xw = k % 4 === 0 ? (s > 0 ? 1 : -1) * wrap(t * 9 + hsh(q) * 12, 12) * clamp(Math.abs(s) * 8, 0, 1) : 0; x = Math.round(q * 3 + xw - VS + TX); if (x < 0 || x >= W) continue; y = GS[x] - 8 + 13 * hsh(q * 5.3); if (k % 4 === 0) y = GS[x] + 4; rect(x, y, hsh(q) > 0.6 ? 2 : 1, 1, '#ffffff', 0.95); }
  if (slu > 0.1) for (x = 0; x < W; x++) { xw = x + CX3; q = n1(xw / 2.4, 77); if (q > 0.4) px(x, GS[x] + 1.6, '#eef4fa', slu * 0.75); if (q < 0.45) px(x, GS[x] - 2.8, '#dce4ee', slu * 0.7); }
  if (cv > 0.2) { c = mix(A('#8c88a8'), '#ffffff', 0.05); for (x = Math.max(0, TX - 8); x < W; x++) { px(x, GS[x] + 0.3, c, cv * 0.75); px(x, GS[x] - 1.8, c, cv * 0.45); } }
}
/* contact wires follow the street, 36 px over the rails; between two poles they sag a little and swing in the wind */
function wireY(xs, off) { var xw = xs + VS - TX, u = wrap(xw, POLE) / POLE; return gy(xw) - CYF - 35.5 + off + 4 * u * (1 - u) * (1.1 + (WD + 0.7 * chop) * 1.1 * Math.sin(t * 2.1 + Math.floor(xw / POLE) * 2)); }
function wires() { var x, c = mix(A('#5c6484'), SK[1], 0.2), y, y2, f; for (x = 0; x < W; x++) { y = wireY(x + 0.5, 0) - 0.4; f = Math.floor(y); px(x, f, c, 0.85 * (1 - y + f)); px(x, f + 1, c, 0.85 * (y - f)); y2 = wireY(x + 0.5, -6) - 0.4; f = Math.floor(y2); px(x, f, c, 0.5 * (1 - y2 + f)); px(x, f + 1, c, 0.5 * (y2 - f)); if (cv > 0.3) px(x, f - 1, '#ffffff', (cv - 0.3) * 0.5); } }
function poles(k) { /* iron poles on the far pavement carry wires and lanterns */
  var i, x, y, xw, c = A('#4c7c8c'), c2 = A('#6ca0a8'), a, q, g; for (i = -1; i < 3; i++) { xw = (Math.floor((VS - TX) / POLE) + i) * POLE; x = Math.round(xw - Math.round(VS) + TX); if (x < -20 || x > W + 20) continue; y = Math.round(gy(xw) - CYF); if (k === 0) { vl(x, y - 45, 36, c); vl(x + 1, y - 45, 36, c2); rect(x - 1, y - 12, 4, 3, c); hl(x - 1, y - 45, 4, c); hl(x + 1, y - 30, 5, c); vl(x + 5, y - 30, 2, c); if (cv > 0.3) hl(x - 1, y - 46, 4, '#ffffff'); }
      /* lantern hangs clear of the wires */ q = Math.round(Math.sin(t * 2.3 + xw) * chop * 1.2); g = mix(A('#e8ecf0'), '#fff0b0', clamp(LMP * 1.2, 0, 1)); if (k === 0) { hl(x + 3 + q, y - 28, 5, c); rect(x + 4 + q, y - 27, 3, 3, g); px(x + 5 + q, y - 24, c); if (cv > 0.3) hl(x + 3 + q, y - 29, 5, '#ffffff'); } else if (LMP > 0.05) { a = LMP * (1 - 0.45 * D); glow(x + 5 + q, y - 26, 15, '#ffbc60', a * 0.62); pool(x + 5, a); } } }
function pool(x0, a) { var i, x, y, k, p, c; for (i = -15; i < 16; i++) { x = x0 + i; if (x < 0 || x >= W) continue; c = a * 0.4 * (1 - i * i / 256); for (y = Math.max(0, Math.floor(GS[x] - 11)); y < Math.min(H, GS[x] + 7); y++) { k = c * (1 - Math.abs(y - GS[x] + 3) / 12); p = (y * W + x) * 3; fb[p] = Math.min(255, fb[p] + 255 * k); fb[p + 1] = Math.min(255, fb[p + 1] + 196 * k); fb[p + 2] = Math.min(255, fb[p + 2] + 110 * k); } } }

/* ---------- the trams ---------- */
function tramTones() { /* colours by day, dusk, lamplight; panes and lamps by what lies behind them */
  var i, e, c, k, gz = 1 - 0.13 * S.we * (1 - N), li = clamp(NLIT * 1.1 + D * 0.35 * clamp(pr.rain + pr.downpour + pr.storm + w1.fog + pr.sleet, 0, 1), 0, 1), s1 = mix(mix(SK[1], SK[2], 0.5), '#ffffff', 0.2 * D), q, sn = mix(DAMB, '#ffffff', 0.45); for (i = 1; i < TL.length; i++) { e = TL[i]; k = e[1]; c = C(e[0]); q = [c[0] * DAMB[0] / 255, c[1] * DAMB[1] / 255, c[2] * DAMB[2] / 255];
    if (k === 'g') q = mix(mix(q, s1, 0.5), '#ffcc70', li * 0.92); else if (k === 'i') q = mix(q, mix(c, '#ffb860', 0.2), li * 0.9); else if (k === 'l') q = mix(q, '#fffbe0', li); else if (k === 'c') q = mix(q, mix(SK[0], SK[1], c[0] > 180 ? 0.9 : 0.3), 0.6); else if (k === 'h') q = mix(q, '#fffbe4', S.hl); else if (k === 'r') q = mix(q, RIM, RIA * 0.35); else if (k === '') { q = [Math.min(255, q[0] * (1 + 0.12 * li)), Math.min(255, q[1] * (1 + 0.09 * li)), q[2]]; if (S.we > 0.02) q = [q[0] * (gz + 0.05 * S.we), q[1] * gz, q[2] * gz]; if (c[0] > c[2] + 90) q = mix(q, [c[0], c[1] * 0.93, c[2]], 0.62 * li); } else q = sn;
    if (fl > 0.02) q = mix(q, '#ffffff', fl * 0.2); k = i * 3; PT[k] = q[0]; PT[k + 1] = q[1]; PT[k + 2] = q[2]; } }
/* the tram stands with both axles on the rail: the line through its wheels gives its tilt */
function pose(xs, off, wb) { var a = gy(xs - TX + VS - wb) - CYF + off, b = gy(xs - TX + VS + wb) - CYF + off, n = Math.atan2(b - a, 2 * wb); return { x: xs, y: (a + b) / 2, c: Math.cos(n), s: Math.sin(n) }; }
function tram(B, P, Q, wb, turn) { /* P: the wheels on the rail, Q: the body on its springs */
  var c = Q.c, s = Q.s, a = Math.abs(s); body(B, Q, Math.max(0, Math.floor(P.x - 30 * c - 34 * a)), Math.min(W, Math.ceil(P.x + 30 * c + 34 * a)), Math.max(0, Math.floor(P.y - 34 - 30 * a)), Math.min(H, Math.ceil(P.y + 2 + 30 * a))); wheel(P, -wb, turn); wheel(P, wb, turn);
}
var SUB = [1 / 6, 0.5, 5 / 6];
function texel(B, u, v) { var a = u | 0, b = v | 0; return u < 0 || v < 0 || a >= TW || b >= TH ? 0 : B[b * TW + a]; }
function body(B, P, x0, x1, y0, y1) {
  var x, y, i, j, k, n, p, q, w, U1, V1, r, g, b, c = P.c * 4 + 1e-12, s = P.s * 4 + 1e-12, ox = P.x + 1e-9, oy = P.y + 1e-9, t3 = 1 / 3;
  for (y = y0; y < y1; y++) for (x = x0; x < x1; x++) {
    U1 = (x + 0.5 - ox) * c + (y + 0.5 - oy) * s + 112; V1 = (y + 0.5 - oy) * c - (x + 0.5 - ox) * s + 128; if (U1 < -4 || U1 > 228 || V1 < -4 || V1 > 134) continue;
    k = texel(B, U1, V1); p = (y * W + x) * 3; n = 0; r = 1e-9; g = 1e-9; b = 1e-9;
    if (k === texel(B, U1 - t3 * (c + s), V1 - t3 * (c - s)) && k === texel(B, U1 + t3 * (c - s), V1 - t3 * (c + s)) && k === texel(B, U1 - t3 * (c - s), V1 + t3 * (c + s)) && k === texel(B, U1 + t3 * (c + s), V1 + t3 * (c - s))) { if (k) { q = k * 3; fb[p] = PT[q]; fb[p + 1] = PT[q + 1]; fb[p + 2] = PT[q + 2]; } continue; }
    for (j = -1; j < 2; j++) for (i = -1; i < 2; i++) { k = texel(B, U1 + t3 * (i * c + j * s), V1 + t3 * (j * c - i * s)); if (k) { q = k * 3; r += PT[q]; g += PT[q + 1]; b += PT[q + 2]; n++; } }
    if (n) { w = n / 9; fb[p] += (r / n - fb[p]) * w; fb[p + 1] += (g / n - fb[p + 1]) * w; fb[p + 2] += (b / n - fb[p + 2]) * w; } } }
function at(P, u, v) { return [P.x + u * P.c - v * P.s, P.y + u * P.s + v * P.c]; }
/* ---------- what the weather does to the tram ---------- */
function sway(P) { var a = (0.012 * chop + 0.013 * chop * gust(P.x)) * Math.sin(t * 2.9) + 0.006 * chop * Math.sin(t * 4.7 + 1), c, s; if (chop < 0.02) return P; c = P.c * Math.cos(a) - P.s * Math.sin(a); s = P.s * Math.cos(a) + P.c * Math.sin(a); return { x: P.x + 3 * s - 3 * P.s, y: P.y + 0.25 * chop * Math.sin(t * 3.7 + 2), c: c, s: s }; }
function snowC(k) { return k ? mix(mix(mix(DAMB, '#ffffff', 0.12), SK[0], 0.5), '#7f9cd8', 0.45 * D) : mix(DAMB, '#ffffff', 0.55); }
/* a soft-edged bar fixed to the tram */
function dab(P, u, v, w, h, col, al) {
  var c = P.c, s = P.s, mx = P.x + (u + w / 2) * c - (v + h / 2) * s, my = P.y + (u + w / 2) * s + (v + h / 2) * c, rx = w / 2 + h * 0.2 + 1, ry = h / 2 + w * 0.2 + 1, x, y, a, b, du, dv, x1 = Math.min(W - 1, Math.ceil(mx + rx)), y1 = Math.min(H - 1, Math.ceil(my + ry));
  for (y = Math.max(0, Math.floor(my - ry)); y <= y1; y++) for (x = Math.max(0, Math.floor(mx - rx)); x <= x1; x++) { du = Math.abs((x + 0.5 - mx) * c + (y + 0.5 - my) * s); dv = Math.abs((y + 0.5 - my) * c - (x + 0.5 - mx) * s); a = Math.min(1, w / 2 + 0.5 - du, w); b = Math.min(1, h / 2 + 0.5 - dv, h); if (a > 0.04 && b > 0.04) px(x, y, col, a * b * al); }
}
/* a layer of snow or slush lying on a level of the tram: uneven top, rounded ends, darker underside */
var HF = new Float64Array(260);
function lay(P, u0, u1, v0, h, sd, col, lo) {
  var c = P.c, s = P.s, n = Math.ceil((u1 - u0) * 4) + 1, i, x, y, u, v, a, k, m0 = at(P, u0, v0), m1 = at(P, u1, v0), xa, xb, ya, yb; for (i = 0; i <= n; i++) { u = i / 4; k = Math.min(u, u1 - u0 - u); HF[i] = h * (0.78 + 0.3 * n1(u / 4.7, sd)) * Math.sqrt(clamp((k + 0.3) / (0.6 + h * 0.7), 0, 1)); }
  xa = Math.max(0, Math.floor(Math.min(m0[0], m1[0]) - 2)); xb = Math.min(W - 1, Math.ceil(Math.max(m0[0], m1[0]) + 2)); for (x = xa; x <= xb; x++) { k = m0[1] + (x + 0.5 - m0[0]) * s / c; ya = Math.max(0, Math.floor(k - h * 1.3 - 1)); yb = Math.min(H - 1, Math.ceil(k + 1)); for (y = ya; y <= yb; y++) { u = (x + 0.5 - P.x) * c + (y + 0.5 - P.y) * s - u0; v = v0 - ((y + 0.5 - P.y) * c - (x + 0.5 - P.x) * s); if (u < -0.5 || u > u1 - u0 + 0.5) continue; k = HF[Math.max(0, Math.min(n, Math.round(u * 4)))]; a = Math.min(1, k - v + 0.5, v + 0.5, u + 0.5, u1 - u0 - u + 0.5, k * 1.5); if (a > 0.04) px(x, y, v < Math.min(1.3, k * 0.4) ? lo : col, a); } }
}
function dress(P) { if (D * SUN > 0.4 && S.we < 0.1 && S.cap < 0.1) glint(P); if (S.we > 0.02) wetShine(P); wiper(P); if (S.ic > 0.02) ice(P); if (S.cap > 0.02) snowLoad(P); if (S.ha > 0.02) grains(P); if (S.sh2 > 0.02) sheetOff(P); if (w1.fog > 0.05) fogLamps(P); }
/* sun runs slowly along the clean paint */
function glint(P) { var u = wrap(t * 9 + VS * 0.4, 110) - 30; if (u < 21 && u > -24) { dab(P, u, -13, 2.6, 3, '#ffffff', 0.5 * D * SUN); dab(P, u - 1, -8.6, 2.2, 2, '#ffffff', 0.32 * D * SUN); } }
/* rain: bright roof edge, broad pale reflections on the paint, drops that run down and fall from the eaves */
function wetShine(P) {
  var i, q, u, a = S.we, c = mix(SK[2], '#ffffff', 0.7), c2 = mix(SK[1], '#ffffff', 0.45); dab(P, -25.5, -26.2, 51, 0.8, c, 0.75 * a); dab(P, -17, -30, 34, 0.7, c, 0.6 * a); dab(P, -24.5, -13.4, 49, 0.8, c, 0.6 * a);
  for (i = 0; i < 5; i++) dab(P, -21 + i * 9.6 + 1.2 * Math.sin(t * 0.7 + i * 2), -12.4, 2.4 + (i & 1), 5.2, c2, 0.3 * a);
  for (i = 0; i < 11; i++) { q = wrap(t * (0.55 + 0.25 * hsh(i)) + hsh(i * 3.7), 1); if (hsh(i * 2.3) > a) continue; u = -23 + i * 4.5; if (q < 0.7) dab(P, u + 0.6 * Math.sin(i + q * 5), -24 + q * 26, 0.8, 1.8, c, 0.7); } }
/* one wiper on the front pane, at rest it lies on the sill */
function wiper(P) { var a = lerp(-1.5, -0.7 + 0.72 * Math.sin(S.wa), sm(S.wp)), k = 4.3 + 2.2 * Math.cos(a), p = at(P, -19.6, -14.5), q = at(P, -19.6 + k * Math.sin(a), -14.5 - k * Math.cos(a)); if (S.ic > 0.05) { dab(P, -24, -15.6, 5, 1.6, '#e8f0f8', 0.7 * S.ic); dab(P, -24, -22, 5, 0.9, '#e8f0f8', 0.7 * S.ic); } thin(p[0], p[1], q[0], q[1], mix(DAMB, '#28243c', 0.75), 0.95, 0.9); }
/* sleet: icicles under the eaves, grey slush thrown over the front and lying on the roof */
function ice(P) {
  var i, h, u, q, a = S.ic, c = mix(DAMB, '#f0fcff', 0.75), c2 = mix(c, SK[0], 0.6), g = mix(DAMB, '#e4ecf4', 0.35), g2 = mix(g, SK[0], 0.3); lay(P, -18, 18, -30, 1.3 * a, 21, g, g2); lay(P, 18, 26, -27, 1.1 * a, 22, g, g2); lay(P, -25, -18, -30, 1.1 * a, 24, g, g2); dab(P, -26, -25, 52, 0.9, c, 0.85 * a);
  for (i = 0; i < 17; i++) { u = -25 + i * 3.05 + 0.8 * hsh(i * 3.1); h = a * (2 + 4.6 * hsh(i * 5.7 + 2)); dab(P, u, -24.4, 1.5, h * 0.6, c, 1); dab(P, u + 0.3, -24.4 + h * 0.55, 0.9, h * 0.5, c, 1); if (h > 3) dab(P, u + 1.1, -24, 0.6, h * 0.5, c2, 0.8); if (i % 4 === 1) { q = wrap(t * 0.6 + hsh(i), 1); if (q < 0.6) dab(P, u + 0.2, -24 + h + q * q * 44, 0.8, 1.2, c, 0.8 * a); } }
  for (i = 0; i < 9; i++) { h = a * (1.4 + 6.4 * n1(i / 1.9, 91) * (0.35 + i / 12)); dab(P, -25.4, -14 + i, h, 1.05, i % 4 === 2 ? g2 : g, 0.95); } dab(P, -27.4, -12.8 + 0.2 * a, 2.6, 1.3 * a, g, 0.95); }
/* snow: thick white load on roof, sign, front lamp and sills */
function snowLoad(P) {
  var a = S.cap, c = snowC(0), lo = snowC(1), i, h; lay(P, 16.6, 26.8, -26.2, 3.6 * a, 12, c, lo); lay(P, -26.8, -17.2, -29.3, 3.4 * a, 14, c, lo); lay(P, -18.8, 18.8, -28.8, 4.9 * a, 11, c, lo); dab(P, -26, -24.7, 52, 1.1, lo, 0.9 * a);
  for (i = 0; i < 26; i++) { h = a * (0.5 + 1.7 * n1(i / 2.1, 33)); dab(P, -26 + i * 2, -26.2, 2.05, h, c, 0.95); } lay(P, -28.4, -24.6, -11.8, 1.9 * a, 15, c, lo); dab(P, -25, -14.7, 50, 0.9 * a, c, 0.9 * a); lay(P, -27.4, -20, -4.9, 1.2 * a, 16, c, lo); }
/* hail lies in the gutters of the roof; now and then a few stones roll off its low end */
function grains(P) {
  var i, u, q, a = S.ha, c = '#ffffff', c2 = mix(SK[1], '#ffffff', 0.55), d = P.s > 0.02 ? 1 : P.s < -0.02 ? -1 : 0; for (i = 0; i < 21; i++) { if (hsh(i * 3.9) > a * 0.92) continue; u = -17.6 + i * 1.68; dab(P, u, -31.5, 1.6, 1.6, i % 3 ? c : c2, 1); if (hsh(i * 7.1) < 0.4 * a) dab(P, u + 0.8, -32.8, 1.5, 1.4, c, 1); }
  for (i = 0; i < 5; i++) if (hsh(i * 2.9 + 5) < a * 0.9) { dab(P, 18.4 + i * 1.6, -28.4, 1.5, 1.5, i & 1 ? c : c2, 1); if (i < 4) dab(P, -25 + i * 1.7, -31.4, 1.5, 1.5, i & 1 ? c2 : c, 1); } if (hsh(1) < a) dab(P, -27.2, -13, 2.2, 1.1, c, a);
  if (d) for (i = 0; i < 3; i++) { q = wrap(t * 0.34 + i / 3, 1); u = q * 34; if (u < 27) dab(P, d * u, u < 18 ? -31.2 : -28, 1.2, 1.2, c, a); else { q = (u - 27) / 7; dab(P, d * (u + 0.6), -27 + 27 * q * q, 1.3, 1.3, c, a); } } }
/* downpour: the roof cannot hold it, water comes off the whole edge in a torn curtain */
function sheetOff(P) {
  var x, y, u, p, v, a = S.sh2, c = mix(SK[2], '#ffffff', 0.72), c2 = mix(SK[1], '#ffffff', 0.4), e, h, k; for (x = Math.max(0, Math.floor(P.x + 24.4 * P.s - 27)); x < Math.min(W, P.x + 24.4 * P.s + 28); x++) { u = (x + 0.5 - P.x - 24.4 * P.s) / P.c; p = P.y + u * P.s - 24.4 * P.c; if (u < -26.5 || u > 26.5) continue; k = n1(u / 1.9, 41) * 0.7 + 0.3 * n1(u / 1.3 + t * 0.9, 42); e = Math.abs(u) > 24.8 ? 1 : k; h = a * (6 + 19 * e); y = Math.floor(p); px(x, y, c, 0.9 * a); px(x, y - 1, c, 0.45 * a);
    for (v = 1; v < h && y + v < H; v++) { k = n1(v / 3.4 - t * 11 + u * 0.7, 43 + (x % 5)); if (e > 0.7) px(x, y + v, k > 0.38 ? c : c2, a * (0.72 - v * 0.012)); else if (v < 7 || k > 0.6) px(x, y + v, c2, a * (v < 7 ? 0.42 - v * 0.05 : 0.14)); } } }
/* fog: every lamp of the tram wears a halo */
function fogLamps(P) { var a = w1.fog * clamp(LMP * 1.2, 0, 1), i, p; p = at(P, -21.5, -28); glow(p[0], p[1], 9, '#ffe0a0', 0.5 * a); p = at(P, 26, -10); glow(p[0], p[1], 6, '#ff7060', 0.6 * a); for (i = 0; i < 3; i++) { p = at(P, -12 + i * 14, -19); glow(p[0], p[1], 13, '#ffd890', 0.26 * a); } }
/* a small snow blade swings down from under the front platform */
function blade(P) {
  var k = sm(S.bl), u = 7 * (1 - k), v = -6 * (1 - k), i, c = mix(DAMB, '#e0584c', 0.72), c2 = mix(DAMB, '#a83c48', 0.72), l = mix(DAMB, '#ffd0a8', 0.6); dab(P, -27 + u, -4.6 + v, 5, 1.2, mix(DAMB, '#5c5878', 0.75), 1); for (i = 0; i < 6; i++) dab(P, -29.4 - [0.6, 0.1, 0, 0.3, 0.9, 1.7][i] + u, -7.4 + i * 1.15 + v, 3.2, 1.3, i < 1 ? l : i < 5 ? c : c2, 1); }
/* the bank it pushes, and the ridge it leaves beside the wheels */
function berm(P) {
  var k = sm(S.bl) * cv, x, y, g, h, u, xf = P.x - 30 * P.c, c = snowC(0), lo = snowC(1), i, q, a, m = 0.6 + 0.4 * clamp(S.v / 6, 0, 1); for (x = Math.max(0, Math.floor(xf - 13)); x < W; x++) { u = x + 0.5 - xf; if (u < 1.5) h = 7 * m * Math.pow(clamp((u + 12.5) / 12, 0, 1), 1.3) * (0.72 + 0.4 * n1((x + VS * 1.6) / 2.6, 81)); else h = (u < 58 ? 5.6 : lerp(5.6, 3.4, clamp((u - 58) / 16, 0, 1))) * (0.84 + 0.22 * n1((x + CX3) / 4.3, 82)); h *= k; if (h < 0.3) continue; g = GS[x] + 2.6; for (y = Math.floor(g - h); y <= g; y++) { a = Math.min(1, y + 1 - (g - h), g - y + 0.3); if (y >= 0 && y < H && a > 0) px(x, y, y > g - 1.4 || (u < 1.5 && y > g - h * 0.5) ? lo : c, a); } }
  if (S.v > 1) for (i = 0; i < 9; i++) { q = wrap(t * (1.1 + 0.5 * hsh(i)) + hsh(i * 3.3), 1); x = Math.round(xf - 5 - q * (5 + 7 * hsh(i * 5))); if (x >= 0 && x < W) rect(x, GS[x] - 3 - Math.sin(q * PI) * (2 + 4 * hsh(i * 7)), i % 3 ? 1 : 2, 1, c, k * (1 - q * 0.6)); } }
/* iron wheel with three spokes */
function wheel(P, u, an) { var q = at(P, u, -3.2), x, y, i, j, d, a, n, r, g, b, k, p, T = mix(DAMB, '#28243c', 0.72), R = mix(DAMB, '#8c90ac', 0.6), K = mix(DAMB, '#d8dce8', 0.3); for (y = Math.floor(q[1] - 4); y <= q[1] + 4; y++) for (x = Math.floor(q[0] - 4); x <= q[0] + 4; x++) { if (x < 0 || x >= W || y < 0 || y >= H) continue; n = 0; r = g = b = 1e-9; for (j = 0; j < 3; j++) for (i = 0; i < 3; i++) { d = x + SUB[i] - q[0]; a = y + SUB[j] - q[1]; k = Math.sqrt(d * d + a * a); if (k > 3.3) continue; if (k > 2.3) k = R; else if (k < 0.8) k = K; else k = Math.cos((Math.atan2(a, d) - an) * 3) > 0.45 ? K : T; r += k[0]; g += k[1]; b += k[2]; n++; } if (!n) continue; p = (y * W + x) * 3; k = n / 9; fb[p] += (r / n - fb[p]) * k; fb[p + 1] += (g / n - fb[p + 1]) * k; fb[p + 2] += (b / n - fb[p + 2]) * k; } }
/* the pole leans back from the roof and its wheel runs under the wire, wherever the wire is */
function trolley(P) {
  var sw = chop * (Math.sin(t * 2.3) + 0.5 * Math.sin(t * 3.7 + 1)), a = at(P, 4, -30), x = at(P, 22 + 1.5 * sw, -36)[0], y = wireY(x, 0), c = mix(DAMB, '#4c4c68', 0.72), q, b = [(a[0] + x) / 2 - 0.6 * sw, (a[1] + y) / 2 + 1.25 * sw]; if (chop < 0.02) thin(a[0], a[1], x, y + 0.6, c, 1, 1.25); else { thin(a[0], a[1], b[0], b[1], c, 1, 1.25); thin(b[0] + 0.5, b[1], x, y + 0.6, c, 1, 1.25); } rect(Math.round(a[0]) - 2, Math.round(a[1]) - 1, 4, 2, c); rect(Math.round(x) - 1, Math.floor(y), 2, 2, mix(DAMB, '#e0a850', 0.6)); S.wx = x; S.wy = y;
  if (S.sp > 0) { q = S.sp / 0.5; glow(x, y, 8, '#a8d0ff', 0.9 * q); px(x, y - 1, '#ffffff', q); px(x - 1, y - 1, '#ffffff', q); for (a = 0; a < 5; a++) px(x + (a - 1.5) * (1 - q) * 5, y + 1 + (1 - q) * (3 + 6 * hsh(a + S.sn)), a & 1 ? '#fff4c0' : '#c0e4ff', q); } }
function tramShadow(P, hw, k) { var x, i, y, c = mix(SK[0], '#282850', 0.6), so = Math.round(U * SUN * 16); for (x = Math.round(P.x - hw); x < P.x + hw + so; x++) if (x >= 0 && x < W) for (i = -3; i < (U * SUN > 0.3 ? 3 : 2); i++) px(x, GS[x] + i + (k || 0), c, 0.36 * (1 - 0.4 * N) * (x > P.x + hw ? 1 - (x - P.x - hw) / (so + 1) : 1)); }
function beam(P) { /* headlamp: a cone in the thick air, a pool on the rails, both along the slope */
  var a = S.hl, k, i, q, h, y, p, c = C('#ffe4a0'), air = 0.08 + 0.4 * clamp(HZ + 0.4 * (pr.rain + pr.downpour + pr.snow + pr.sleet), 0, 1), x = 999; if (a < 0.03) return; for (i = 1; i < 44; i++) { p = at(P, -27 - i, -10.5 + i * 0.05); h = 1 + i * 0.16; q = 1 - i / 44; k = x; x = Math.floor(p[0]); if (x === k) continue; for (y = Math.floor(p[1] - h); y <= p[1] + h; y++) px(x, y, c, a * air * q * (1 - Math.abs(y - p[1]) / (h + 1)) * (1.4 - 0.7 * D)); if (x >= 0 && x < W) for (y = -4; y < 4; y++) px(x, GS[x] + y, c, a * (0.6 - 0.4 * D) * Math.min(1, i / 9) * q * (1 - Math.abs(y + 0.5) / 5)); } p = at(P, -26, -10.5); glow(p[0], p[1], 7, '#ffd880', (0.75 - 0.4 * D) * a); if (w1.fog > 0.02) glow(p[0] - 1, p[1], 15, '#ffe0a0', (0.75 - 0.2 * D) * a * w1.fog); }
/* wet stones give back tram, lamps and houses */
function mirror() { var a = clamp(wet * 0.5 + fld * 0.12 + slu * 0.1, 0, 0.6), x, y, g, p, q, so, k; if (a < 0.04) return; for (x = 0; x < W; x++) { g = GS[x]; for (y = Math.max(0, Math.ceil(g + 1)); y < Math.min(H, g + 5); y++) { so = Math.round(Math.sin(y * 1.9 + t * 1.6) * (0.5 + fld)); k = clamp(x + so, 0, 127); q = Math.round(g - (y - g) * 3.4); if (q < 0) continue; q = (q * W + k) * 3; p = (y * W + x) * 3; fb[p] += (fb[q] - fb[p]) * a; fb[p + 1] += (fb[q + 1] - fb[p + 1]) * a; fb[p + 2] += (fb[q + 2] - fb[p + 2]) * a; } } }
function spray(P) { /* water, slush or powder off the wheels, low torn fans leaning back; ahead a small bow wave in the flood */
  var a = clamp(S.v / 8, 0, 1) * clamp(wet * 0.5 + fld * 1.1 + slu * 0.8 + sm(cv) * 0.5, 0, 1.3), k, i, h, x, y, c = mix(SK[2], '#ffffff', 0.75), c2 = mix(mix(WQ, SK[2], 0.6), '#ffffff', 0.35); if (a > 0.05) for (k = 0; k < 3; k++) { if (k === 2 && fld < 0.2) break; for (i = 0; i < 13 + 5 * fld; i++) { h = Math.round((1.4 + (4.4 + 2.6 * fld) * a * (k ? 1 : 0.7)) * Math.pow(1 - i / (14 + 5 * fld), 0.8) * (0.35 + n1(i / 1.6 - t * 9, k + 51)) * (k === 2 ? Math.min(1, (i + 1) / 5) : 1)); x = Math.round(P.x) + (k === 2 ? -20 - i : (k ? 11 : -5) + i); if (h < 1 || x < 0 || x >= W) continue; y = Math.round(GS[x]) + 1; vl(x, y - h, h, c2, 0.85 - 0.25 * fld); vl(x, y - h, 1 + (h > 3 ? 1 : 0), c, 0.95); } }
  /* wheel slip in the slush: sparks along the rail */ if (S.sl > 0.02) for (i = 0; i < 9; i++) { k = wrap(t * 3 + i * 0.37, 1); x = Math.round(P.x + (i & 1 ? 9 : -7) + k * 13); if (x >= 0 && x < W) px(x, GS[x] - 1 - Math.sin(k * PI) * (2 + 4 * hsh(i)), i % 3 ? '#ffd870' : '#fff8d0', S.sl * (1 - k)); } }

/* ---------- what falls and flies ---------- */
function inTram(x, y, P) { var dx = x - P.x, dy = y - P.y, u = dx * P.c + dy * P.s, v = dy * P.c - dx * P.s; return u > -26 && u < 26 && v > -29 && v < 0; }
function falling(P) {
  var i, q, n, x, y, a, c = mix(SK[2], '#ffffff', 0.72), c2 = mix(SK[1], '#ffffff', 0.4), j, sf, v;
  a = pr.rain; for (i = 0; i < 46 * a; i++) { q = t * 1.05 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * 142 - 14 + q * 14; if (!inTram(x, q * 66, P)) for (j = 0; j < 3; j++) vl(x - j * 0.6, q * 66 - j * 2, 2, i & 1 ? c : c2, 0.6 - j * 0.12); }
  a = pr.storm; for (i = 0; i < 52 * a; i++) { q = t * 1.6 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * 200 - 66 + q * 66; if (!inTram(x, q * 66, P)) for (j = 0; j < 6; j++) px(x - j * 1.05, q * 66 - j, i & 1 ? c : c2, 0.62 - j * 0.08); }
  a = pr.downpour; for (i = 0; i < 66 * a; i++) { q = t * 1.55 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * W; if (!inTram(x, q * 74 - 4, P)) vl(x, q * 74 - 10, 9, i & 1 ? c : c2, 0.5); }
  a = Math.max(pr.downpour, pr.rain * 0.4, pr.storm * 0.5); if (a > 0.05) for (i = 0; i < 24 * a; i++) { q = t * 1.3 + hsh(i * 4.3); n = Math.floor(q); q -= n; x = Math.floor(hsh(i * 3.3 + n * 2.3) * W); y = GS[x] - 8 + hsh(i * 7.1 + n * 1.7) * 13; if (inTram(x, y - 2, P)) y = roofY(x, P); if (q < 0.3) vl(x, y - 1, 2, c, 0.8); else hl(x - 1 - Math.round(q * 2), y, 3 + Math.round(q * 4), c, 0.6 * (1 - q)); }
  a = pr.sleet; for (i = 0; i < 46 * a; i++) { q = t * (i & 1 ? 0.85 : 0.5) + hsh(i * 3.7); n = Math.floor(q); q -= n; x = hsh(i * 5.9 + n * 1.3) * 148 - 22 + q * 22; y = q * 66; if (inTram(x, y, P)) continue; if (i & 1) { vl(x, y, 2, c, 0.7); px(x - 1, y - 1, c, 0.5); } else rect(x, y, 2, 2, '#f4f8ff', 0.9); }
  a = pr.snow; for (i = 0; i < 62 * a; i++) { q = hsh(i * 3.9) + t * (0.1 + 0.07 * hsh(i * 2)); n = Math.floor(q); q -= n; x = wrap(hsh(i * 9.7 + n) * W + Math.sin(t * 0.7 + i) * 3 + q * 20 - VS * 0.25, W); y = Math.round(q * 66); if (!inTram(x, y, P)) rect(Math.round(x), y, i % 3 ? 1 : 2, i % 3 ? 1 : 2, '#ffffff'); }
  if (pr.hail > 0.02) hail(P);
}
function roofY(x, P) { return P.y + (x - P.x) * P.s / P.c - 29 / P.c; }
/* hailstones jump off tram, street and every second one off a roof */
function hail(P) { var i, q, n, x, y, v, sf, j, a = pr.hail; for (i = 0; i < 50 * a; i++) { q = t * 0.72 + hsh(i * 4.7); n = Math.floor(q); q = (q - n) / 0.72; x = Math.floor(hsh(i * 7.3 + n * 2.1) * W); v = hsh(i + n * 5) - 0.5; sf = TOP3[wrap(x + CX3, L)] - CY3; if (i & 1 || sf > 60 || sf < 2) sf = GS[x] - 8 + 12 * hsh(i * 3 + n); if (Math.abs(x - P.x) < 24) sf = roofY(x, P); if (q < 0.4) y = sf - (0.4 - q) * 130; else if (q < 0.85) { j = (q - 0.4) / 0.45; y = sf - Math.sin(j * PI) * 8; x += v * 16 * j; } else { j = (q - 0.85) / 0.54; if (j > 1) continue; y = sf - Math.max(0, Math.sin(j * 2 * PI)) * 3; x += v * (16 + 8 * j); } if (!inTram(x, y, P)) rect(Math.round(x), Math.round(y) - 1, 2, 2, '#ffffff'); } }
function petals(a, P, col) { var i, q, x, y, g; for (i = 0; i < 28; i++) { q = t * (0.3 + 0.16 * hsh(i * 2.7)) + hsh(i * 5.1); q -= Math.floor(q); x = q * 170 - 20; g = gust(x); if (hsh(i * 3.3) > a * (0.3 + g)) continue; y = 6 + 44 * hsh(i * 8.7) + 7 * Math.sin(q * 9 + i) - 6 * g; if (inTram(x, y, P)) continue; rect(Math.round(x), Math.round(y), 2, 1, A(i % 3 ? '#dcacf8' : i % 2 ? '#ffe08c' : '#f884ac')); } }
/* in the tunnel of blossom petals drift down and lie on the stones */
function fallen(P) { var i, q, n, x, y, xw, k = bloom(); for (i = 0; i < 44; i++) { xw = Math.floor((VS - TX) / 3) + i; q = L - wrap(xw * 3, L); if (q < 545 || q > 760 || hsh(xw * 2.9) < 0.35) continue; x = Math.round(xw * 3 - VS + TX); if (x >= 0 && x < W) px(x, GS[x] - 9 + 14 * hsh(xw * 7.7), A(xw & 1 ? '#d8b0f4' : '#b88ce4'), 1 - cv * 0.8); } if (k > 0.02) for (i = 0; i < 16 * k; i++) { q = t * (0.13 + 0.05 * hsh(i)) + hsh(i * 3.7); n = Math.floor(q); q -= n; x = wrap(hsh(i * 9.1 + n) * W - VS * 0.8 + Math.sin(q * 9 + i) * 3, W); y = 6 + q * 48; if (!inTram(x, y, P)) rect(Math.round(x), Math.round(y), i % 3 ? 1 : 2, 1, A('#e4c0fc')); } }
function bloom() { var s = L - wrap(VS, L); return clamp(Math.min((s - 500) / 50, (800 - s) / 50), 0, 1); }
/* spouts in the wall under the street and streams off the viaduct */
function spouts() { var a = S.fa2, i, j, x, y, c = mix(SK[2], '#ffffff', 0.7), e; if (a < 0.1) return; for (i = 0; i < DRN.length; i++) { e = DRN[i]; x = scrX(e[0]); if (x < -4 || x > W) continue; y = GI[e[0]] - CY3 + 14; for (j = 0; j < 30 * a; j++) { if (y + j > H) break; hl(x, y + j, a > 0.5 && j > 1 && n1(j / 3 - t * 9, i) > 0.4 ? 2 : 1, c, (n1(j / 2.2 - t * 9, i + 5) > 0.4 ? 0.9 : 0.5) - j * 0.01); } } }
/* swifts: slim dark sickles, long glides, a few quick beats */
function swifts() { var i, x, y, q, a = S.sw, b, c = mix(A('#58607c', 0.2), SK[0], 0.15); if (a < 0 || a > 1) return; for (i = 0; i < 4; i++) { q = a * 1.35 - i * 0.11; if (q < 0 || q > 1) continue; x = Math.round(-8 + q * 146); y = Math.round(8 + 12 * sm(x / 100) + [0, 3, -3, 1][i] + Math.sin(q * 9 + i * 1.6)); b = Math.sin(q * 30 + i) > 0.3 && i !== 2 ? 1 : 0; hl(x - 1, y, 3, c); hl(x - 3, y - 1 + b * 2, 2, c); hl(x + 2, y - 1 + b * 2, 2, c); } }
function cloudShade(a) { var q = Math.round(150 - S.cs), i, d; for (i = 0; i < 84; i++) { d = a * sm(Math.min(i, 83 - i) / 12); vl(q + i, HZN + 1, 38, '#284c8c', 0.33 * d); vl(q + i + 12, 12, HZN - 11, '#284c8c', 0.0 * d); } }
/* the quay in storm: seas burst over the wall behind the street */
function surge() { var i, q, v, x, xw, c = mix(SK[2], '#ffffff', 0.72); if (w1.storm < 0.2) return; for (i = 0; i < 5; i++) { q = t / 3.6 + i * 0.215; v = Math.floor(q); q = (q - v) / 0.62; if (q > 1) continue; xw = Math.floor((VS - TX) / 60 + 0.3 + i * 0.5) * 60 + Math.floor(hsh(v * 3.3 + i) * 30); x = L - wrap(xw, L); if (x > 118 && x < L - 118) continue; x = scrX(wrap(xw, L)); plume(x, GI[wrap(xw, L)] - CY3 - 9, 36, (17 + 8 * hsh(v + i)) * w1.storm, q, v * 3 + i, c); } }

/* ---------- the run of things ---------- */
W3.add({ id: 'citytram', name: 'City Tram', how: 'A small old yellow and cream tram climbs and descends the steep streets of a harbour city, leaning exactly with its rails, past tiled houses, stairways, orange trees, a tunnel of blossom, a church, a viaduct and a viewpoint over the whole bay: gutters run downhill, stairs turn into cascades, fog fills the lower town, snow whitens roofs and rails, and storm seas break over the harbour wall',
  ev: [],
  draw: function (c, o) { var pg = o.page || (o.wx === 'clear' ? (o.wind > 20 ? 'windy' : 'clear') : o.wx); if (!SC[pg]) pg = 'clear'; t = c.t; dt = Math.min(0.1, c.dt || 0); var first = !c.st.ctram, hr = HOUR[o.tod] || 0; if (!G) build(); if (first) c.st.ctram = fresh(pg, hr); S = c.st.ctram; weather(pg, hr, first); drive(pg, hr, first); traffic(pg, hr); paint(); }
});
function fresh(pg, hr) {
  var s = { w: {}, pr: {}, h: [0, 0, 0], pg: pg, tw: 99, V: L - OPEN[pg][hr] + 1e-3, v: SC[pg].v + 1e-9, left: 1e-9, hk: 0, hl: 1e-9, cl: 1e-9, m: {}, rb: 0, sh: 1e-9, rw: 0, rt: 0, fq: 2.5, fa: 1e-9, fn: 0, cs: 60, cap: 0, ic: 0, we: 0, sh2: 0, bl: 1e-9, wp: 1e-9, wa: 1e-9, cv: 0, slu: 0, fld: 0, wet: 0, ha: 0, fa2: 0, wh: 1e-9, sp: 1e-9, sn: 0, sq: 1.6, sl: 1e-9, sg: 2.01, o: 1e9, on: 2.01 + 13 * hsh(PN.indexOf(pg) * 3 + hr), ov: 1e-9, sw: 9.01, swn: 7.01, wx: 1e-9, wy: 1e-9 }, i, n;
  for (i = 0; i < 12; i++) s.w[PN[i]] = s.pr[PN[i]] = PN[i] === pg ? 1 : 0; s.h[hr] = 1; for (n in CLOUD) s.m[n] = n.replace('2', '') === pg ? CLOUD[n].x : 132; if (pg === 'lightning') s.v = 0; return s;
}
function go(k, to, up, dn, dly, first) { if (first) S[k] = to; else if (S[k] < to) { if (S.tw > dly) S[k] = Math.min(to, S[k] + dt / up); } else S[k] = Math.max(to, S[k] - dt / dn); return S[k]; }
var RAINY = { rain: 1, downpour: 1, storm: 1, sleet: 0.6, hail: 0.25 };
function weather(pg, hr, first) {
  var i, n, q, sum = 1e-9; if (S.pg !== pg) { if ((S.pg === 'rain' || S.pg === 'downpour') && S.tw > 6 && (pg === 'clear' || pg === 'partly')) { S.rw = 1; S.rt = 0; } else if (pg !== 'clear' && pg !== 'partly') S.rw = 0; S.pg = pg; S.tw = 0; } S.tw += dt; w1 = S.w; pr = S.pr; q = dt / 10;
  for (i = 0; i < 12; i++) { n = PN[i]; w1[n] = n === pg ? Math.min(1, w1[n] + q) : Math.max(0, w1[n] - q); sum += w1[n]; pr[n] = n === pg ? (S.tw > 3.2 ? Math.min(1, pr[n] + dt / 8) : pr[n]) : Math.max(0, pr[n] - dt / 6); } for (i = 0; i < 12; i++) w1[PN[i]] /= sum;
  for (i = 0; i < 3; i++) S.h[i] = clamp(S.h[i] + (i === hr ? dt : -dt) / 9, 0, 1); q = S.h[0] + S.h[1] + S.h[2]; D = sm(S.h[0] / q); U = sm(S.h[1] / q); N = sm(S.h[2] / q); q = D + U + N; D /= q; U /= q; N /= q;
  cv = go('cv', pg === 'snow' ? 1 : 0, 14, 13, 5, first); slu = go('slu', pg === 'sleet' ? 1 : 0, 12, 12, 5, first); fld = go('fld', pg === 'downpour' ? 1 : pg === 'storm' ? 0.12 : 0, 14, 13, 4, first); wet = go('wet', RAINY[pg] || 0, 10, 15, 4, first); go('ha', pg === 'hail' ? 1 : 0, 10, 12, 5, first); go('fa2', pg === 'downpour' ? 1 : pg === 'rain' ? 0.4 : pg === 'storm' ? 0.6 : 0, 12, 12, 5, first); go('cap', pg === 'snow' ? 1 : 0, 17, 14, 6, first); go('ic', pg === 'sleet' ? 1 : 0, 14, 11, 6, first); go('we', { rain: 1, downpour: 1, storm: 1, sleet: 0.5 }[pg] || 0, 9, 14, 4, first); go('sh2', pg === 'downpour' ? 1 : 0, 9, 7, 6, first); go('bl', S.cap > 0.25 ? 1 : 0, 3, 3, 0, first); go('wp', /rain|downpour|sleet|snow|storm/.test(pg) ? 1 : 0, 1.5, 1.5, 4, first); S.wa = wrap(S.wa + dt * (pg === 'downpour' || pg === 'storm' ? 6.2 : 4.4), 2 * PI);
  WD = mixw(function (e) { return e.w; }); chop = clamp((WD - 0.38) * 1.45, 0, 1); HZ = mixw(function (e) { return e.z; }); SUN = mixw(function (e) { return e.u; }); MOON = mixw(function (e) { return e.m; });
  SK = [0, 1, 2].map(function (k) { return mixc(function (e) { return [e.s[0][k], e.s[1][k], e.s[2][k]]; }); }); WQ = mixc(function (e) { return e.q; }); AMB = mixc(function (e) { return e.a; }); DAMB = mixc(function (e) { return e.r; }); LMP = 1e-9; for (i = 0; i < 12; i++) { q = SC[PN[i]].l; LMP += w1[PN[i]] * (q[0] * D + q[1] * U + q[2] * N); }
  NLIT = clamp(U * 0.8 + N + D * (w1.storm + w1.rain + w1.downpour + w1.fog * 0.8 + w1.sleet) * 0.6, 0, 1); HZC = mix(SK[1], SK[2], 0.55); LC = {}; RIM = N > 0.5 ? C('#d0e0ff') : mix(SK[2], '#fff0b8', 0.4); RIA = Math.max(U * SUN * 0.95, N * MOON * 0.6);
  if (pg === 'storm' || pg === 'lightning') { S.fq -= dt; if (S.fq <= 0) { S.fn++; S.fq = 5.1 + hsh(S.fn * 7) * 2; S.fa = 0.95; } } S.fa = Math.max(0, S.fa - dt); q = S.fa > 0.6 ? (0.95 - S.fa) / 0.35 : S.fa / 0.6; fl = sm(q) * (w1.storm * 0.35); var sf = S.sfr || (S.sfr = STORMF.make({ id: 'citytram', x0: 0, x1: 128, y1: 26, top: 2, base: 19, ground: 25, free: [30, 92], light: -1, from: -1, size: 'small', designs: 'AB', haze: 0.35, tint: 0.4 })); STORMF.step(sf, w1.lightning, t); fl = Math.max(fl, sf.flash); if (fl > 0.02) { SK[2] = mix(SK[2], '#fff8f0', fl * 0.4); SK[1] = mix(SK[1], '#e8e4ff', fl * 0.14); }
  if (w1.lightning > 0.1) RIA = Math.max(RIA, w1.lightning * 0.35 * (U + N));
  S.rt += dt; q = S.rw && S.rt > 8 && S.rt < 85 && hr === 0; S.rb = clamp(S.rb + (q ? dt / 7 : -dt / 10), 0, 1); q = S.rw && S.rt < 96 && hr === 0; S.sh = clamp(S.sh + (q ? dt / 1.5 : S.rb > 0 ? 0 : -dt / 14), 0, 1);
}
/* in dry lightning the tram draws in at the next open place and waits */
function aim(pg, first) { var i, d, b = 1e9, s; if (pg !== 'lightning') { S.hk = 0; return SC[pg].v * (1 - 0.9 * SLP); } if (!S.hk) { S.hk = 1; s = L - wrap(S.V, L); for (i = 0; i < 4; i++) { d = wrap(STOPS[i] - s, L); if (first) d = d > L - 5 || d < 5 ? 0 : d; if (!first && d < S.v * S.v / 14 + 3) d += L; if (d < b) b = d; } S.left = b; } return S.left > 0.02 ? Math.max(0.5, Math.min(19.5, Math.sqrt(12 * S.left) + 0.6)) : 0; }
function drive(pg, hr, first) {
  var q, a, k; SLP = slope(wrap(S.V, L)); q = aim(pg, first);
  /* slush: every few seconds the wheels lose their grip for a moment */ if (pg === 'sleet' && S.tw > 9) { S.sg -= dt; if (S.sg < -1.1) S.sg = 4.5 + 2 * hsh(Math.floor(t)); k = S.sg < 0 ? 1 : 0; } else k = 0; S.sl = clamp(S.sl + (k ? dt : -dt) / 0.35, 0, 1); q *= 1 - 0.55 * S.sl;
  S.v += clamp(q - S.v, -(S.hk ? 8 : 5) * dt, 4 * dt); if (S.v < 0.02 && q === 0) S.v = 0; a = S.v * dt; if (S.hk && !first) { a = Math.min(a, S.left); S.left -= a; if (S.left <= 0.02) { a += S.left; S.left = 0; S.v = 0; } }
  S.V = wrap(S.V - a, L); S.wh = wrap(S.wh - a / 3.2 - S.sl * dt * 9, 2 * PI); VS = S.V; q = L - VS; BASE = lift(q); CYF = gy(VS) - BASE; CY3 = Math.round(CYF); CX3 = Math.round(VS) - TX; HGT = -gy(VS); S.cl += dt * (0.5 + WD * 3); q = LMP > 0.35 ? 1 : 0; S.hl = first ? q : clamp(S.hl + (q ? dt : -dt) / 0.7, 0, 1);
  /* sparks where the wheel under the wire passes a hanger, and now and then between */ S.sp = Math.max(0, S.sp - dt); S.sq -= dt * clamp(S.v / 8, 0, 1) * (1 + 2.2 * chop + slu); if (S.sq <= 0) { S.sn++; S.sq = 2.6 + 3 * hsh(S.sn * 3.3); S.sp = 0.5; }
}
function traffic(pg, hr) {
  var n, q, x; for (n in CLOUD) { q = S.m[n]; if (n.replace('2', '') === pg) { if (q > 131) q = S.m[n] = -72; S.m[n] = q + clamp(CLOUD[n].x - q, -14 * dt, 14 * dt); } else if (q < 131) S.m[n] = q + 13 * dt; }
  /* the green tram of the other line: comes down (or up) from the left on the far track, at its own speed */
  if (S.o > 1e8) { S.on -= dt; if (S.on <= 0) S.o = -38; } else { q = pg === 'lightning' ? 11 : 0.9 * SC[pg].v + 3; S.o += (S.v + q) * dt; S.ov = wrap(S.ov + q * dt / 3.2, 2 * PI); if (S.o > W + 38) { S.o = 1e9; S.on = 19 + 12 * hsh(Math.floor(t)); } }
  if (S.sw < 1.05) S.sw += dt / 7.5; else if (N < 0.3 && /clear|partly|cloudy|windy|lightning/.test(pg)) { S.swn -= dt; if (S.swn <= 0) { S.sw = 1e-9; S.swn = 13 + 9 * hsh(Math.floor(t * 3)); } } S.cs = wrap(S.cs + 11 * dt, 300);
}
function paint() {
  var i, f = w1.fog, P, Q, R, y1 = Math.round(HGT * V1), y2 = Math.round(HGT * V2); tones(B0, 0.8); tones(B1, 0.42); tones(B2, 0.2); tones(B3, 0); tramTones();
  sky(); swifts(); rainbow(); blit(S0, Math.round(VS * 0.0625), B0, L0, 16, HZN - 15); sea(); ships(); if (f > 0.02) bank(32 + y1 * 0.16, 6, 0.15, 3, 0.85 * f);
  blit(S1, Math.round(VS * F1), B1, L1, H1, y1); funicular(); mole(); if (f > 0.02) bank(35 + y1, 8, 0.3, 7, 0.85 * f);
  blitv(S2, Math.round(VS * F2), B2, L2, H2, T2, y2 - 18); if (f > 0.02) bank(BASE - 6, 13, 0.5, 11, 0.8 * f);
  P = pose(TX, 0, 8); boats(); surge(); blitv(S3, CX3, B3, L, RH, GI, -UP - CY3); smoke(); street(); spouts(); for (i = 0; i < TRE.length; i++) if (TRE[i][1] === 'p') palm(TRE[i]); else crown(TRE[i]); poles(0); poles(1); wires();
  if (S.o < 1e8) { Q = pose(S.o, -6, 11); tramShadow(Q, 25, -6); tram(TB, Q, Q, 11, S.ov); if (S.cap > 0.02) lay(Q, -25, 25, -27, 2.6 * S.cap, 7, snowC(0), snowC(1)); bow(Q); if (S.hl > 0.05) { i = at(Q, 28, -9.5); glow(i[0], i[1], 8, '#ffe0a0', 0.6 * S.hl); } }
  tramShadow(P, 25); beam(P); R = sway(P); if (S.bl > 0.01) blade(P); tram(TA, P, R, 8, S.wh); dress(R); trolley(R); if (NLIT > 0.3) spill(P); mirror(); if (S.bl > 0.01) berm(P); spray(P); fallen(P); for (i = 0; i < FRT.length; i++) crown(FRT[i], 1); if (w1.windy > 0.05) petals(w1.windy, P); falling(P); if (w1.partly * D > 0.05) cloudShade(w1.partly * D);
}
/* bow collector of the green tram, pressed against its own wire */
function bow(Q) { var a = at(Q, -7, -26), b = at(Q, 5, -26), c = mix(DAMB, '#4c5870', 0.72), x = Q.x - 1, y = wireY(x, -6); thin(a[0], a[1], x - 4, y + 0.6, c, 1, 1); thin(b[0], b[1], x + 4, y + 0.6, c, 1, 1); thin(x - 5, wireY(x - 5, -6) + 0.4, x + 5, wireY(x + 5, -6) + 0.4, c, 1, 1); }
/* window light falls on the stones beside the tram */
function spill(P) { var i, x, y, p, k; for (i = -18; i < 24; i++) { x = Math.round(P.x + i); if (x < 0 || x >= W) continue; for (y = 1; y < 7; y++) { k = (NLIT - 0.3) * 0.34 * (1 - y / 8) * (i % 7 === 3 ? 0.5 : 1); p = Math.floor(GS[x] + y); if (p < 0 || p >= H) continue; p = (p * W + x) * 3; fb[p] = Math.min(255, fb[p] + 255 * k); fb[p + 1] = Math.min(255, fb[p + 1] + 190 * k); fb[p + 2] = Math.min(255, fb[p + 2] + 90 * k); } } }
})(Math);
