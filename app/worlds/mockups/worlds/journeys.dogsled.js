/* Snow Plough Train (id dogsled): a red steam engine pushes a rotary snow plough through the far north, always going left round one loop. Nobody in view: lit windows, smoke, turning wheels.
   The loop (1200 px, driven from high to low): glacier front - trestle over a gorge with a frozen fall - signal, station and water tower - frozen lake with pressure ridges - spruce forest.
   What the train does follows the weather; the big wheel has five broad blades, one yellow, and spins up and runs down with the work.
   snow      full work, tall fan, the line buried, drifts swallow the train     storm  the same in a whiteout, the fan torn off by the wind
   clear, partly  the day after: separate long drifts, big fan in each, wheel idling on the cleared line between them
   windy     new short drifts blow over the rails: bursts of fan blown back, ground blizzard, smoke flat
   cloudy    line clear, unhurried, sooty smoke, wheel turning lazily     fog  creeps from signal to signal, waits at red, whistles, goes on green
   rain      no fan; wet rails, brown grass and rock come out, brooks     downpour  water off the wheels, flood, trestle over a high brown river
   hail      no fan; stones bounce and roll off the roofs     sleet  heavy slush thrown low in lumps, icicles
   lightning the train stands at a station, lamps lit, letting off steam; the storm is far away
   Larger events: drifts, an avalanche on a far slope, the trestle, stations and signals, reindeer now and then on the lake. */
(function (Math) {
/* the train is drawn TX to the right of its own drawing board */
var OX = 0, TX = 8;
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function hsh(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mix(a, b, t) { if (typeof a === 'string') a = C(a); if (typeof b === 'string') b = C(b); return [(a[0] + (b[0] - a[0]) * t + 0.5) | 0, (a[1] + (b[1] - a[1]) * t + 0.5) | 0, (a[2] + (b[2] - a[2]) * t + 0.5) | 0]; }
function scl(c, k) { if (typeof c === 'string') c = C(c); return [clamp((c[0] * k + 0.5) | 0, 0, 255), clamp((c[1] * k + 0.5) | 0, 0, 255), clamp((c[2] * k + 0.5) | 0, 0, 255)]; }
function rect(x, y, w, h, c, a) {
  if (typeof c === 'string') c = C(c);
  var x0 = Math.floor(x + OX), y0 = Math.floor(y), x1 = x0 + Math.ceil(w), y1 = y0 + Math.ceil(h), i, j, p, r = c[0], g = c[1], b = c[2];
  if (x0 < 0) x0 = 0; if (y0 < 0) y0 = 0; if (x1 > W) x1 = W; if (y1 > H) y1 = H;
  if (a === undefined || a >= 1) { for (j = y0; j < y1; j++) for (i = x0, p = (j * W + x0) * 3; i < x1; i++, p += 3) { fb[p] = r; fb[p + 1] = g; fb[p + 2] = b; } }
  else if (a > 0) for (j = y0; j < y1; j++) for (i = x0, p = (j * W + x0) * 3; i < x1; i++, p += 3) { fb[p] += (r - fb[p]) * a; fb[p + 1] += (g - fb[p + 1]) * a; fb[p + 2] += (b - fb[p + 2]) * a; }
}
function px(x, y, c, a) {
  x = Math.floor(x + OX); y = Math.floor(y); if (x < 0 || x >= W || y < 0 || y >= H) return; if (typeof c === 'string') c = C(c); var p = (y * W + x) * 3;
  if (a === undefined || a >= 1) { fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; } else if (a > 0) { fb[p] += (c[0] - fb[p]) * a; fb[p + 1] += (c[1] - fb[p + 1]) * a; fb[p + 2] += (c[2] - fb[p + 2]) * a; }
}
function hl(x, y, w, c, a) { rect(x, y, w, 1, c, a); }
function vl(x, y, h, c, a) { rect(x, y, 1, h, c, a); }
function disc(cx, cy, r, c, a) { var rr = r * r + r * 0.6, j, i; for (j = -r; j <= r; j++) { i = r; while (i * i + j * j > rr) i--; rect(cx - i, cy + j, i * 2 + 1, 1, c, a); } }
/* a stroke of even thickness w (whole pixels), any slope */
function dl(x0, y0, x1, y1, c, w, a) { x0 = Math.round(x0); y0 = Math.round(y0); x1 = Math.round(x1); y1 = Math.round(y1); var n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1), i; for (i = 0; i <= n; i++) rect(Math.round(x0 + (x1 - x0) * i / n), Math.round(y0 + (y1 - y0) * i / n), w || 1, 1, c, a); }
function glow(cx, cy, r, col, a) {
  if (a < 0.02) return; col = C(col); cx = Math.round(cx + OX); cy = Math.round(cy); var i, j, d, x, y, p, r2 = r * r;
  for (j = -r; j <= r; j++) { y = cy + j; if (y < 0 || y >= H) continue; for (i = -r; i <= r; i++) { x = cx + i; d = i * i + j * j; if (d > r2 || x < 0 || x >= W) continue; d = a * (1 - Math.sqrt(d) / r); p = (y * W + x) * 3; fb[p] = Math.min(255, fb[p] + col[0] * d); fb[p + 1] = Math.min(255, fb[p + 1] + col[1] * d); fb[p + 2] = Math.min(255, fb[p + 2] + col[2] * d); } }
}
function sm(q) { q = clamp(q, 0, 1); return q * q * (3 - 2 * q); }
function n1(x, s) { var i = Math.floor(x), f = x - i; f = f * f * (3 - 2 * f); return lerp(hsh(i + s * 131), hsh(i + 1 + s * 131), f); }
function n2(x, y, s) { var i = Math.floor(y), f = y - i; f = f * f * (3 - 2 * f); return lerp(n1(x + i * 17.3, s + i * 3), n1(x + (i + 1) * 17.3, s + (i + 1) * 3), f); }
function wrap(v, n) { return ((v % n) + n) % n; }
/* noise that closes after per pixels; per / l must be whole */
function np(o, l, s, per) { var n = Math.round(per / l), u = wrap(o, per) / l, i = Math.floor(u), f = u - i; f = f * f * (3 - 2 * f); return lerp(hsh(i % n + s * 131), hsh((i + 1) % n + s * 131), f); }
function poly(p, x) { for (var i = 1; i < p.length; i++) if (x <= p[i][0]) return lerp(p[i - 1][1], p[i][1], (x - p[i - 1][0]) / (p[i][0] - p[i - 1][0])); return p[p.length - 1][1]; }
function spr(rows, pal, x, y, flip) { var i, j, r, n, q; for (j = 0; j < rows.length; j++) { r = rows[j]; n = r.length; for (i = 0; i < n; i++) if ((q = pal[r.charAt(flip ? n - 1 - i : i)])) px(x + i, y + j, q); } }
var HZN = 38, PER = 1200, GY = 50, SXU = 13, SYU = 20, SXD = 70, SYD = 9, MX = 66, MY = 9, HOUR = { day: 0, dusk: 1, night: 2 }, FX = 55, FY = 21;
/* s sky top, middle, horizon by day, dusk, night; a light on the snow; r light on dogs and people; l lamps; v speed; z haze; u sun; m moon; w wind (from behind, blowing left) */
var SC = {
  clear: { s: [['#2c8ce8', '#74c4f8', '#d8f4fc'], ['#3c5498', '#a890c4', '#ffb4a4'], ['#0c2450', '#185068', '#40988c']], a: ['#ffffff', '#b8a8d0', '#5c98a4'], r: ['#ffffff', '#f0b8b8', '#90b4b8'], l: [0, 0.7, 0.95], v: [32, 28, 27], z: 0, u: 1, m: 0, w: 0.1 },
  partly: { s: [['#3c9ce0', '#8cd0f0', '#ecf8f4'], ['#28708c', '#74b0b0', '#ff9c74'], ['#142c64', '#345c9c', '#84acd8']], a: ['#fbfdff', '#b0a4cc', '#6c8cc4'], r: ['#ffffff', '#f0b8c0', '#7c94c0'], l: [0, 0.75, 0.6], v: [30, 27, 25], z: 0.02, u: 0.95, m: 1, w: 0.18 },
  windy: { s: [['#1c78d8', '#54b0f4', '#d0ecfc'], ['#6c6470', '#dca488', '#ffdc94'], ['#101c50', '#2c4c9c', '#8cb4ec']], a: ['#ffffff', '#c0a8c0', '#7494d0'], r: ['#ffffff', '#f0c4c4', '#849cd0'], l: [0, 0.4, 0.45], v: [34, 31, 29], z: 0, u: 1, m: 1, w: 1 },
  cloudy: { s: [['#a4b0c4', '#c0ccd8', '#e8ecf0'], ['#3c4870', '#9088a4', '#ffc098'], ['#2c3850', '#4c5c74', '#8498a8']], a: ['#dce4ee', '#9c90b0', '#64788c'], r: ['#e8ecf0', '#c4b0b4', '#8490a0'], l: [0, 0.9, 1], v: [20, 18, 17], z: 0.05, u: 0, m: 0, w: 0.1 },
  fog: { s: [['#ccd8e4', '#dce4ec', '#ecf0f2'], ['#8c5c7c', '#cc9098', '#ffdcb8'], ['#3c5474', '#587894', '#84a4b4']], a: ['#e4ecf4', '#a87c90', '#6c8ca4'], r: ['#e8ecf2', '#d0a4a0', '#8098b0'], l: [0.8, 0.95, 1], v: [15, 14, 14], z: 0.82, u: 0, m: 0, w: 0.02 },
  rain: { s: [['#6c84a4', '#90a8bc', '#c0d0d4'], ['#28406c', '#4c7090', '#90a8a8'], ['#142850', '#2c4878', '#5c80a8']], a: ['#b4c4d4', '#7488a4', '#5470a0'], r: ['#c8d0dc', '#98a4b4', '#7084b0'], l: [0.75, 1, 1], v: [24, 22, 20], z: 0.2, u: 0, m: 0, w: 0.15 },
  downpour: { s: [['#7c9898', '#9cb4ac', '#ccd8c4'], ['#305450', '#5c8474', '#a8b488'], ['#143438', '#2c5c5c', '#64948c']], a: ['#b0c4c0', '#6c8c84', '#4c7878'], r: ['#c4d0cc', '#94a89c', '#6c9090'], l: [0.7, 1, 1], v: [24, 22, 21], z: 0.24, u: 0, m: 0, w: 0.05 },
  hail: { s: [['#4484c0', '#94d0ec', '#f8fce4'], ['#30406c', '#7898a0', '#fce4b8'], ['#143860', '#3c7ca0', '#9cd0d8']], a: ['#f0f8fc', '#a4a8bc', '#6ca0b4'], r: ['#f4faff', '#d0c4cc', '#80a4b8'], l: [0, 0.75, 0.8], v: [28, 25, 23], z: 0, u: 0.7, m: 0.7, w: 0.22 },
  sleet: { s: [['#8c94a0', '#acb4bc', '#dcd8d0'], ['#4c4660', '#84788c', '#e0b098'], ['#2c303c', '#505864', '#848c94']], a: ['#bcc8d0', '#746e88', '#687480'], r: ['#ccd4d8', '#b0a0a4', '#848c98'], l: [0.6, 1, 1], v: [16, 15, 14], z: 0.16, u: 0, m: 0, w: 0.3 },
  snow: { s: [['#b0c4e4', '#ccdaf0', '#f4f0ec'], ['#304890', '#7c98d4', '#ffdccc'], ['#1c3070', '#4460a8', '#90a8dc']], a: ['#f0f4fc', '#8498d0', '#7088cc'], r: ['#f0f2f8', '#a8a8cc', '#8c98c4'], l: [0.3, 1, 1], v: [20, 18, 17], z: 0.12, u: 0, m: 0, w: 0.06 },
  lightning: { s: [['#4c80e0', '#9cd0fc', '#fcfff4'], ['#5c2040', '#c4584c', '#ff9c80'], ['#241c58', '#6450a4', '#d8b4e0']], a: ['#d0dcf8', '#b088ac', '#7874bc'], r: ['#f8faff', '#e0a49c', '#a49cd8'], l: [0.8, 0.95, 0.95], v: [0, 0, 0], z: 0, u: 0.15, m: 0, w: 0 },
  storm: { s: [['#5c7090', '#94a8b8', '#e8eef0'], ['#303858', '#646478', '#dca094'], ['#182c4c', '#3c5c80', '#88b4c4']], a: ['#a8b8cc', '#80809c', '#5c7ca0'], r: ['#c0c8d4', '#a49cb8', '#7c90b0'], l: [0.7, 1, 1], v: [13, 12, 12], z: 0.74, u: 0, m: 0, w: 1.25 }
};
var PN = Object.keys(SC);
/* where the journey stands when a picture opens (world place of the left edge) by day, dusk, night */
var OPEN = { clear: [1190, 730, 640], partly: [560, 1140, 210], windy: [500, 640, 1160], cloudy: [560, 250, 760], fog: [768, 334, 764], rain: [905, 1130, 730], downpour: [955, 900, 930], hail: [690, 1160, 250], sleet: [180, 640, 520], snow: [240, 330, 700], lightning: [643, 153, 1013], storm: [330, 700, 150] };
/* halts (where the train stands in a dry thunderstorm), the two signals and the places where one waits for them */
var HALTS = [643, 153, 1013], SIGO = [728, 306], SIGV = [716, 294];
var D, U, N, S, t, dt, w1, pr, SK, AMB, DAMB, LMP, HZ, HZC, SUN, MOON, WD, LC, RC, RIM, RIA, V, fl, wet, slu, fld, deep, cap, NT = null, RBO = 0;

function mixw(f) { var r = 1e-9, i, v; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) r += f(SC[PN[i]]) * v; return r; }
function mixc(f) { var r = 1e-7, g = 1e-7, b = 1e-7, i, j, v, e, q, hw = [D, U, N], c; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) { e = f(SC[PN[i]]); for (j = 0; j < 3; j++) if ((q = hw[j] * v)) { c = C(e[j]); r += c[0] * q; g += c[1] * q; b += c[2] * q; } } return [r, g, b]; }
/* land: light of the hour, then haze by distance (z 0 near, 1 far) */
function A(col, z) { var k = z || 0, m = LC[k] || (LC[k] = {}), e = m[col]; if (e) return e; e = C(col); return (m[col] = mix([e[0] * AMB[0] / 255, e[1] * AMB[1] / 255, e[2] * AMB[2] / 255], HZC, clamp(HZ * (0.55 + 0.45 * k) + k * 0.3, 0, 0.95))); }
/* dogs, people and sled: light of the hour plus lamplight L */
function R(col, L) { var k = L ? Math.round(L * 8) : 0, m = RC[k] || (RC[k] = {}), e = m[col]; if (e) return e; e = C(col); var l = k / 8 * LMP; return (m[col] = [Math.min(255, e[0] * (DAMB[0] / 255 + 0.5 * l) + 1e-7), Math.min(255, e[1] * (DAMB[1] / 255 + 0.36 * l) + 1e-7), Math.min(255, e[2] * (DAMB[2] / 255 + 0.14 * l) + 1e-7)]); }
function gust(x) { var u = (t * 40 - x) / 190, n = Math.floor(u); u -= n; return clamp(0.25 + (0.55 + 0.35 * hsh(n * 3.1)) * (u < 0.22 ? sm(u / 0.22) : sm((1 - u) / 0.6)), 0, 1); }
/* ---------- things grown once ---------- */
/* a cloud as a small map of tones 1 light .. 5 dark: soft field of billows broken by noise, flat torn foot */
function growCloud(o) {
  var w = o.w, h = o.h, m = new Uint8Array(w * h), x, y, i, b, f = new Float32Array(w * h), sf = new Float32Array(w * h), z = o.z || 1, q, e, v, g, d;
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { v = -1; for (i = 0; i < o.b.length; i++) { b = o.b[i]; q = (x - b[0]) / b[2]; e = (y - b[1]) / b[3]; q = 1 - q * q - e * e; if (q > v) v = q; } sf[y * w + x] = v + 0.5 * (n2(x / 6.5 / z, y / 4.2 / z, o.s + 20) - 0.5); f[y * w + x] = v + 0.62 * (n2(x / 4.3, y / 3.1, o.s) - 0.5) + 0.42 * (n2(x / 1.9, y / 1.6, o.s + 40) - 0.5); }
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) {
    v = f[y * w + x]; b = o.base + 1.6 * (n1(x / 5, o.s + 7) - 0.5) + 1.2 * (n1(x / 1.7, o.s + 8) - 0.5); if (v < 0 || y > b) continue;
    i = Math.min(h - 1, y + 2) * w + Math.min(w - 1, Math.max(0, x + 2 * o.l)); d = (sf[i] - sf[y * w + x]) * (z > 1 ? 1.5 : 1); g = (b - y) / o.base; q = 3.1 - d * 4.2 - g * 1.5 + (b - y < 2.6 ? 1.6 : 0) + (b - y < 5 ? 0.6 : 0); m[y * w + x] = clamp(Math.round(q), 1, 5); }
  /* no lone crumbs */
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) if (m[y * w + x]) { g = 0; for (i = -1; i < 2; i++) for (d = -1; d < 2; d++) if (x + i >= 0 && x + i < w && y + d >= 0 && y + d < h && m[(y + d) * w + x + i]) g++; if (g < 4) m[y * w + x] = 0; }
  return { w: w, h: h, m: m };
}
/* b: billows [x, y, rx, ry]; l: light from the left 1 or right -1 */
var CS = {
  partly: { w: 58, h: 16, base: 12, s: 11, l: 1, b: [[12, 10, 10, 4], [22, 6.5, 10, 6.5], [35, 8, 10, 5], [46, 10.5, 9, 3]] },
  partly2: { w: 36, h: 10, base: 7, s: 23, l: 1, b: [[9, 6, 8, 3], [18, 4, 8, 4], [27, 6, 8, 2.4]] },
  windy: { w: 60, h: 10, base: 8, s: 31, l: 1, b: [[12, 5.4, 11, 4], [26, 6, 15, 3], [43, 6.8, 16, 1.7]] },
  windy2: { w: 34, h: 7, base: 5, s: 37, l: 1, b: [[8, 3.6, 8, 3], [20, 4.4, 13, 1.7]] },
  storm: { w: 150, h: 34, base: 30, s: 47, l: -1, z: 2.6, b: [[112, 6, 60, 19], [74, 4, 46, 17], [100, 16, 34, 10], [36, 2, 34, 10], [132, 18, 24, 11], [66, 14, 20, 7], [8, 0, 20, 7]] },
  hail: { w: 140, h: 22, base: 18, s: 53, l: -1, z: 2.4, b: [[30, 2, 46, 12], [70, 0, 50, 10], [20, 9, 22, 7], [56, 8, 20, 5], [112, -1, 34, 7]] }
};
var CX = { partly: 58, partly2: 4, windy: 66, windy2: 22, thunder: 45, storm: -14, hail: -6 }, CYY = { partly: 6, partly2: 19, windy: 5, windy2: 20, thunder: 0, storm: -2, hail: -1 };
/* spruce: a slim northern spire with hanging branches. 1 dark 2 mid 3 light 4-7 snow lying there when there is that much of it 9 trunk */
function growTree(h, sd) {
  var w = Math.round(h * 0.42) | 1, c = w >> 1, m = new Uint8Array(w * h), j, i, l, r, p, tier, u;
  for (j = 0; j < h - 2; j++) { tier = 3 + (j / h * 3 | 0); u = (j % tier) / tier; p = 0.6 + (c - 0.6) * Math.pow(j / (h - 3), 0.85) * (0.58 + 0.42 * u); l = Math.round(p * (0.82 + 0.36 * hsh(j * 1.7 + sd))); r = Math.round(p * (0.82 + 0.36 * hsh(j * 2.3 + sd + 9))); if (j < 3) l = r = j > 1 ? 1 : 0;
    for (i = -Math.min(c, l); i <= Math.min(c, r); i++) { p = i < -l * 0.35 ? 3 : i > r * 0.35 ? 1 : 2; if (u > 0.7 && hsh(i * 3.1 + j * 1.3 + sd) > 0.5) p = 1; if (u < 0.3 && j > 1) { q0 = hsh(i * 0.9 + j * 5.1 + sd); if (Math.abs(i) > (l + r) * 0.12 || q0 > 0.5) p = 4 + (q0 * 3.99 | 0); } m[j * w + c + i] = p; } }
  var q0; m[(h - 2) * w + c] = m[(h - 1) * w + c] = 9; return { w: w, h: h, m: m, c: c };
}
var TREES = null, FELL = null, BELT = null, GRD = null, PUD = null, BAR = null, EXT = null, CLD = null, FP = 288, G0 = 16, GH = 48;
/* a tile of soft noise, 128 x 128, closing on itself: snow dust, smoke and drift are cut from it */
function growNoise() { var x, y, i, a, b, lo = 9, hi = -9; NT = new Float32Array(16384);
  function oc(c, sd, x, y) { var m = 128 / c, xi = Math.floor(x / c), yi = Math.floor(y / c), f = x / c - xi, g = y / c - yi, q = function (u, v) { return hsh((u % m) * 7.31 + (v % m) * 113.7 + sd); }; f = f * f * (3 - 2 * f); g = g * g * (3 - 2 * g); return lerp(lerp(q(xi, yi), q(xi + 1, yi), f), lerp(q(xi, yi + 1), q(xi + 1, yi + 1), f), g); }
  for (y = 0; y < 128; y++) for (x = 0; x < 128; x++) { a = 0.62 * oc(8, 1, x, y) + 0.38 * oc(4, 5, x, y); NT[y * 128 + x] = a; if (a < lo) lo = a; if (a > hi) hi = a; }
  for (i = 0; i < 16384; i++) NT[i] = clamp((NT[i] - lo) / (hi - lo) * 1.3 - 0.15, 0, 1); }
/* materials at the line: 0 lit snow 1 snow 2 shade 3 deep shade 5 ice 6 pale ice 7 crack 9 rock 10 dark rock 11 12 icefall 13 14 back of the gorge 15 19 slab light, shade 16 17 18 glacier light, mid, cleft 21 22 glacier where meltwater comes down; 255 nothing */
var LK0 = 318, LK1 = 598, GA = 760, GB = 940, IA = 962, IB = 1188;
function growGround() {
  var g = new Uint8Array(PER * GH).fill(255), p = new Uint8Array(PER * GH), b = new Uint8Array(PER * GH), ex = new Uint8Array(PER * GH), o, y, i, m, l, r, q, d, y0, tp, c, w, h, k, e, u;
  function put(o, y, m) { if (y >= G0 && y < 64) g[(y - G0) * PER + wrap(Math.round(o), PER)] = m; }
  /* the glacier: one broken wall of ice, a jagged top under snow, leaning faces, blue clefts that thin out downwards */
  for (o = IA; o < IB; o++) { d = Math.min(o - IA, IB - o); tp = 19.5 + 5.5 * np(o, 15, 91, PER) + 4 * Math.pow(Math.abs((o * 0.071 + 0.6 * np(o, 40, 95, PER)) % 1 - 0.5) * 2, 3) + 1.6 * hsh(o >> 1) * (hsh(o >> 3) > 0.5 ? 1 : 0) + Math.pow(Math.max(0, 40 - d) / 40, 1.6) * 24; h = Math.round(tp);
    for (y = h; y < 47; y++) { u = o + (y - 20) * (0.28 + 0.3 * np(o, 60, 97, PER)) + 3 * n1(y / 5, 99); k = Math.floor(u / 11); q = u / 11 - k; e = hsh(k * 3.3); m = q < 0.3 + 0.35 * e ? 16 : 17; if (q > 0.9 - 0.1 * e && y < h + 9 + 16 * hsh(k * 1.7)) m = 18; if (y > h + 5 && Math.abs(y - 30 - 9 * hsh(k * 2.9) - (q - 0.5) * 5) < 0.7 && q > 0.2) m = 18; if (y > 41 && n1(o / 3 + y, 101) > 0.55) m = 16; if (k % 5 === 1 && q > 0.3 && q < 0.62 && y > h + 1) m = m === 16 ? 21 : 22; if (y < h + 2 + (hsh(o >> 2) > 0.6 ? 1 : 0)) m = 0; put(o, y, m); } }
  for (o = 0; o < PER; o++) { tp = Math.round(39.4 + 1.6 * np(o, 60, 7, PER)); for (y = tp; y < 64; y++) {
    if (o > IA - 2 && o < IB && y < 45 - 1.5 * np(o, 6, 9, PER)) continue;
    m = 1; for (i = 0; i < 5; i++) { y0 = [41, 44, 48, 57, 61][i] + 3.2 * np(o, [60, 75, 48, 80, 60][i], 3 + i, PER) - 1.4; q = y - Math.round(y0); if (q === 0 || (q === 1 && i > 2)) m = 0; else if (q > 0 && q < (i > 2 ? 3 : 2) && np(o, 30, 13 + i, PER) > 0.45) m = 2; }
    if (y === tp) m = 0;
    l = LK0 + (y - 38) * 0.5 + 5 * n1(y / 3, 31); r = LK1 - (y - 38) * 0.4 + 6 * n1(y / 4, 33);
    if (o > l && o < r && (y < 48 || y > 53)) { q = n2(o / 17, y / 1.8, 35); m = q > 0.62 ? 0 : q > 0.5 ? 6 : 5; if (m === 5 && Math.abs(n2(o / 13, y / 5, 37) - 0.5) < 0.022) m = 7; if (y < 41) m = 6; } else if (y !== tp && (Math.abs(o - l) < 1.2 || Math.abs(o - r) < 1.2)) m = 2;
    /* the gorge: rock down both sides, its back wall far behind, an icefall in the middle */
    if (o >= GA && o <= GB && y > 40) { k = (y - 41) * 1.75; e = Math.floor(y / 4); l = GA + k + 5 * hsh(e * 1.3); r = GB - k * 0.86 - 6 * hsh(e * 2.1 + 3); c = 856 + 1.5 * Math.sin(y * 0.5);
      if (o > l && o < r) { m = y < 50 ? 13 : 14; if (y % 7 < 2 && np(o + y * 3, 15, 40 + Math.floor(y / 7), PER) > 0.62) m = 13; q = 4.4 + (y - 41) * 0.16 + 1.5 * hsh(Math.floor(y / 3) * 1.9); if (Math.abs(o - c) < q) m = o - c < -q * 0.1 ? 11 : 12; }
      else { q = o <= l ? l - o : o - r; m = q < 3 + 11 * hsh(e * 3.1) || (y - 41) * 0.5 > q ? (o <= l ? 10 : 9) : 1; if (y % 4 === 0 && q < 11) m = 0; } }
    g[(y - G0) * PER + o] = m;
    if (m < 9 && y > 42) { q = 0.55 * np(o, 24, 51 + (y >> 1), PER) + 0.45 * np(o, 40, 57 + (y >> 2), PER); if (m > 4) q += 0.14; p[(y - G0) * PER + o] = clamp(Math.round((1.02 - q) * 200), 1, 255); if (m < 5) { q = 0.6 * np(o + y * 2, 30, 71 + (y / 3 | 0), PER) + 0.4 * np(o, 12, 77 + (y >> 1), PER); b[(y - G0) * PER + o] = clamp(Math.round((1.05 - q) * 200), 1, 255); } } } }
  /* under the snow: brown grass between dark rocks */
  for (y = 42; y < 64; y++) for (o = 0; o < PER; o++) { m = g[(y - G0) * PER + o]; if (m > 4) continue; k = 0.6 * np(o + y * 2, 40, 121 + (y / 4 | 0), PER) + 0.4 * np(o, 10, 127 + (y >> 1), PER); ex[(y - G0) * PER + o] = k > 0.5 ? 1 : 0; }
  /* brooks: down the slope behind the line, under it, and on towards us */
  [44, 124, 212, 287, 634, 718, 958, 1064, 1142].forEach(function (c, i) { for (y = 41; y < 64; y++) { q = c + (y - 41) * (i % 2 ? -1.3 : 1.1) + 3.5 * Math.sin(y * 0.55 + i * 2); w = 1 + (y > 47 ? 1 : 0) + (y > 57 ? 1 : 0); for (k = 0; k <= w; k++) { o = wrap(Math.round(q + k), PER); if (g[(y - G0) * PER + o] < 5) ex[(y - G0) * PER + o] = 2; } } });
  /* pressure ridges on the lake: slabs of ice pushed up on edge, no two alike */
  function slab(o, by, h, w, ln) { var j, i, u, a, z, x; for (j = 0; j < h; j++) { u = j / h; a = o + ln * (1 - u) + (j > h * 0.5 ? 1 : 0); z = Math.max(1, Math.round(w * Math.pow(u, 0.75))); for (i = 0; i < z; i++) { x = Math.round(a + i - z * 0.4); put(x, by - h + 1 + j, j < 1 || (i === 0 && j < h * 0.5) ? 0 : i < z * 0.52 ? 15 : 19); } } }
  [[338, 5], [352, 8], [359, 6], [368, 4], [430, 5], [441, 10], [450, 7], [457, 9], [466, 5], [527, 6], [536, 9], [545, 7], [553, 4]].forEach(function (e, i) { slab(e[0], 45 + i % 2, e[1], Math.round(e[1] * (0.9 + 0.5 * hsh(i))), (hsh(i * 3.3) - 0.35) * 5); });
  [[388, 5], [395, 7], [403, 4], [496, 5], [504, 6]].forEach(function (e, i) { slab(e[0], 62, e[1], Math.round(e[1] * 1.3), (hsh(i * 2.3) - 0.5) * 5); });
  GRD = g; PUD = p; BAR = b; EXT = ex;
}
/* far range: sharp summits, a lit side and a blue side each */
var PEAK = [[22, 16], [58, 21], [92, 14], [131, 22], [166, 17], [204, 20], [246, 15]];
function growFar() {
  var x, y, i, a, sd, P = [[0, 28]], e, q, xs; PEAK.forEach(function (e, i) { var n = PEAK[(i + 1) % 7], g = (n[0] > e[0] ? n[0] : n[0] + FP) - e[0]; P.push([e[0] - 9, e[1] + 6.5]); P.push([e[0], e[1]]); P.push([e[0] + 6, e[1] + 3.4]); P.push([e[0] + g * 0.5, 29 + 3 * hsh(i)]); }); P.push([FP, 28]);
  FELL = new Uint8Array(FP * 28); for (x = 0; x < FP; x++) { a = Math.round(poly(P, x) + 1.2 * (np(x, 6, 71, FP) - 0.5)); for (y = Math.max(12, a); y < 40; y++) { sd = 1; for (i = 0; i < 7; i++) { e = PEAK[i]; q = x - e[0]; xs = (y - e[1]) * 0.35 + 2.4 * (n1(y / 2.3, 73 + i) - 0.5); if (q > xs && q < (y - e[1]) * 1.5 + 2) sd = 2; } if (sd === 1 && n2(x / 5 + y * 0.5, y / 2.6, 77) > 0.74 && y > a + 2) sd = 3; if (sd === 2 && n2(x / 5 - y * 0.6, y / 2.6, 79) > 0.72 && y > a + 1) sd = 4; FELL[(y - 12) * FP + x] = sd; } }
  BELT = new Uint8Array(240 * 9); for (x = 0; x < 240; x++) { a = np(x, 40, 81, 240) < 0.3 ? 0 : 1.6 + 2.6 * np(x, 20, 83, 240) + 2.4 * (1 - Math.abs(((x + 2 * np(x, 12, 85, 240)) % 4) - 2) / 2) * (0.5 + np(x, 5, 87, 240)); for (y = 0; y < 9; y++) BELT[y * 240 + x] = y >= 8 ? 2 : 8 - y <= a ? 1 : 0; }
}
function grow() { var n; growNoise(); TREES = [21, 25, 29, 32, 27, 31, 23].map(function (h, i) { return growTree(h, i * 7.3 + 2); }); growGround(); growFar(); CLD = {}; for (n in CS) CLD[n] = growCloud(CS[n]); }
/* ---------- sky ---------- */
function cloud(n, x0, y0, T, a, F) {
  var o = CLD[n], w = o.w, h = o.h, m = o.m, x, y, v, c, p, xa = Math.max(0, -x0), xb = Math.min(w, W - x0), ya = Math.max(0, -y0), k; if (xa >= xb || a < 0.02) return;
  for (y = ya; y < h; y++) for (x = xa; x < xb; x++) { if (!(v = m[y * w + x])) continue; c = T[v - 1]; p = ((y0 + y) * W + x0 + x) * 3; k = a; if (F) { k = F(x, y, v); fb[p] = c[0] + (255 - c[0]) * k; fb[p + 1] = c[1] + (244 - c[1]) * k; fb[p + 2] = c[2] + (210 - c[2]) * k; } else { fb[p] += (c[0] - fb[p]) * a; fb[p + 1] += (c[1] - fb[p + 1]) * a; fb[p + 2] += (c[2] - fb[p + 2]) * a; } }
}
function tone3(d, u, n) { var o = [], i, j, a, b, c; for (i = 0; i < 5; i++) { a = C(d[i]); b = C(u[i]); c = C(n[i]); o.push([0, 1, 2].map(function (h) { return a[h] * D + b[h] * U + c[h] * N; })); } return o; }
/* smooth overcast with a torn lower edge and a few long uneven streaks */
var EDG = { cloudy: [[0, 17], [34, 14], [70, 19], [104, 12], [128, 10]], rain: [[0, 20], [40, 24], [76, 21], [128, 23]], downpour: [[0, 27], [60, 25], [128, 28]], sleet: [[0, 22], [30, 19], [66, 24], [96, 18], [128, 21]], snow: [[0, 15], [50, 19], [90, 16], [128, 21]] };
function sheet(n, a, c, c2, amp, sk) { var p = EDG[n], x, y, u, i, q; if (a < 0.02) return; for (x = 0; x < W; x++) { y = Math.round(poly(p, x) + amp * (n1((x + S.cl * 1.4) / 19, 31) - 0.5) + 2 * (n1((x + S.cl * 1.4) / 4, 32) - 0.5) - (1 - sm(a)) * 34); if (y < 1) continue; vl(x, 0, y, c); u = Math.round(2 + 2.4 * n1((x + S.cl) / 21, 9)); vl(x, y - u, u, c2); }
  for (i = 0; i < 4; i++) { u = 40 + 40 * hsh(i * 3 + amp); q = wrap(i * 61 + S.cl * (1 + hsh(i * 7)), 220) - 86; y = 2 + hsh(i * 5.3 + amp) * 13; for (x = 0; x < u; x++) { p = 2.6 * Math.pow(Math.sin(x / u * PI), 0.8) * (0.4 + n1(x / 8, i + amp)); if (p > 0.6) vl(Math.round(q + x), Math.round(y), Math.round(p), sk, 0.5 * a); } } }
function sky() {
  var y, x, q, c, i, a, n, T;
  for (y = 0; y < HZN + 1; y++) { q = y / HZN * 2; c = q < 1 ? mix(SK[0], SK[1], q) : mix(SK[1], SK[2], Math.min(1, q - 1)); hl(0, y, W, c); }
  a = N * clamp(w1.clear + w1.partly * 0.7 + w1.windy * 0.8 + w1.hail * 0.3, 0, 1); if (a > 0.05) for (i = 0; i < 40; i++) px(Math.floor(hsh(i * 13.3 + 2) * W), Math.floor(hsh(i * 27.7 + 5) * 24), i % 7 ? '#b8d0f8' : '#ffffff', a * (0.3 + 0.4 * hsh(i) + 0.12 * Math.sin(t * 0.8 + i)));
  a = SUN * (1 - N) * (1 - sm(w1.lightning * 2)); q = sm(U + N); x = Math.round(lerp(SXD, SXU, q)); y = Math.round(lerp(SYD, SYU, q) + N * 20 - RBO * D * 26 - (1 - clamp((SUN - 0.3) * 2.5, 0, 1)) * (U > 0.5 ? -18 : 26));
  if (a > 0.02) { glow(x, y, U > 0.3 ? 30 : 14, mix('#fff4c0', mix(SK[2], '#ff8848', 0.6), U), (0.28 + 0.2 * U) * a); disc(x, y, 4 + Math.round(U), mix(SK[2], mix('#fffad0', '#fff4d8', U), clamp(a * 1.3, 0, 1))); }
  if (N * MOON > 0.03) { y = MY + Math.round((1 - N) * 26); glow(MX, y, 14, '#90b4f0', 0.36 * N * MOON * (1 - sm(w1.lightning * 2))); disc(MX, y, 4, mix(SK[1], '#fffbe8', clamp(MOON * 1.2, 0, 1)), (1 - sm(w1.lightning * 2))); if (MOON > 0.6 && w1.lightning < 0.2) { rect(MX - 2, y - 2, 2, 2, '#dcd8cc'); px(MX + 2, y + 1, '#dcd8cc'); } }
  if (w1.clear * N > 0.03) aurora(w1.clear * N);
  T = null; for (i = 0; i < 4; i++) { n = ['partly', 'partly2', 'windy', 'windy2'][i]; q = S.m[n]; if (q > 129 || q < -62) continue; T = T || [mix(mix('#ffffff', mix(SK[0], SK[1], 0.75), U), mix(SK[2], '#ffffff', 0.45), N), mix(mix('#f4faff', mix(SK[1], '#c8808c', 0.35), U), mix(SK[2], SK[1], 0.25), N), mix(mix('#dcebf8', mix(SK[1], '#e88c7c', 0.7), U), mix(SK[1], SK[2], 0.4), N), mix(mix('#c0d8f0', mix(SK[2], '#ff8c60', 0.4), U), mix(SK[1], SK[0], 0.1), N), mix(mix('#a8c8ec', mix(SK[2], '#ffb878', 0.4), U), mix(SK[1], SK[0], 0.4), N)]; cloud(n, Math.round(q), CYY[n], T, 1); }
  a = w1.cloudy; sheet('cloudy', a, mix(SK[0], SK[1], 0.3), mix(SK[0], SK[2], 0.4), 3, mix(SK[1], SK[2], 0.4));
  sheet('sleet', w1.sleet, mix(SK[0], SK[1], 0.15), mix(SK[0], SK[2], 0.28), 4, mix(SK[0], '#404858', 0.2));
  sheet('rain', w1.rain, mix(SK[0], SK[1], 0.2), mix(SK[0], SK[2], 0.22), 3.4, mix(SK[0], '#142040', 0.2));
  sheet('downpour', w1.downpour, mix(SK[0], SK[1], 0.3), mix(SK[0], SK[2], 0.2), 2, mix(SK[0], SK[1], 0.6));
  sheet('snow', w1.snow, mix(SK[0], SK[1], 0.4), mix(SK[1], SK[2], 0.35), 2.4, mix(SK[1], SK[2], 0.3));
  a = w1.hail; if (a > 0.02) cloud('hail', CX.hail, CYY.hail - Math.round((1 - sm(a)) * 5), [mix(SK[2], '#ffffff', 0.2), mix(SK[1], SK[2], 0.4), mix(SK[0], SK[1], 0.5), mix(SK[0], '#3c5078', 0.35), mix(SK[0], '#304468', 0.6)], sm(a * 1.15));
  a = w1.storm; if (a > 0.02) { q = Math.round((1 - sm(a)) * 36); rect(0, 0, W, Math.max(0, 7 - q), mix(SK[0], '#202c48', 0.1)); cloud('storm', CX.storm + Math.round(3 * Math.sin(t * 0.07)), CYY.storm - q, [mix(SK[0], SK[2], 0.55), mix(SK[0], SK[1], 0.6), mix(SK[0], SK[1], 0.2), mix(SK[0], '#202c48', 0.12), mix(SK[0], '#18243c', 0.3)], sm(a * 1.6)); }
  if (S.sfr.on) STORMF.draw(S.sfr, fb, 128, 64, [D, U, N], SK, null, null);
}
/* slow curtains of northern light: two long folded bands, bright at the hem, fading upwards */
function aurora(a) {
  var b, x, y, h, p, k, q, u, g, st;
  for (b = 0; b < 2; b++) for (x = 0; x < W; x++) { u = x / 128; g = (b ? 17 : 27) + 5 * Math.sin(u * 4.1 + t * 0.07 + b * 2) + 2.4 * Math.sin(u * 9.3 - t * 0.11 + b); st = a * (b ? 0.6 : 1) * (0.3 + 0.7 * n1(x / 31 + t * 0.045 + b * 7, 91)) * (0.75 + 0.35 * n1(x / 12 - t * 0.09, 93 + b)) * (x < 58 ? 0.55 + 0.45 * x / 58 : 1); h = 13 + 9 * n1(x / 24 - t * 0.05, 95 + b); g = Math.round(g);
    for (y = 0; y < h; y++) { if (g - y < 0 || g - y > 36) continue; q = y / h; k = st * (y < 2 ? 0.5 + 0.25 * y : Math.pow(1 - q, 1.3)) * 0.8; p = ((g - y) * W + x) * 3; fb[p] = Math.min(255, fb[p] + (q < 0.5 ? 40 + 60 * q : 70 + 100 * (q - 0.5)) * k); fb[p + 1] = Math.min(255, fb[p + 1] + (235 - 190 * q) * k); fb[p + 2] = Math.min(255, fb[p + 2] + (130 + 90 * q) * k); } }
}
function rainbow() { var a = S.rb * D; if (a < 0.02) return; var cols = ['#ff6c6c', '#ffb850', '#fff080', '#70d890', '#68b0ff', '#b088f4'], x, i, r, d, y; for (x = 0; x < 84; x++) for (i = 0; i < 6; i++) { r = 58 - i; d = r * r - (x - 26) * (x - 26); if (d < 0) continue; y = Math.round(62 - Math.sqrt(d)); if (y < 40) px(x, y, cols[i], a * 0.45); } }
/* ---------- land ---------- */
var WW = new Float64Array(128), WCL = null, PF = new Uint8Array(128 * GH), GM = new Uint8Array(128 * GH);
function farLand() {
  var o = Math.floor(wrap(S.V2 * 0.1, FP)), x, y, v, p, c, s1 = A('#f8fbff', 0.8), s2 = A('#b8cdf0', 0.8), s3 = A('#dce8f8', 0.8), s4 = A('#9cb8e4', 0.8), q, b1 = A('#80a8b4', 0.6), b2 = A('#eef4fc', 0.6), F;
  /* the last sun on the summits */ if (U * SUN > 0.05) { s1 = mix(s1, mix(SK[2], '#ff9c8c', 0.4), 0.7 * U * SUN); s3 = mix(s3, mix(SK[2], '#e88c9c', 0.6), 0.6 * U * SUN); } if (S.thaw > 0.02) { s3 = mix(s3, A('#7c8cb0', 0.7), S.thaw * 0.75); s4 = mix(s4, A('#7080a8', 0.7), S.thaw * 0.75); } F = [null, s1, s2, s3, s4];
  for (y = 0; y < 28; y++) for (x = 0, q = o; x < W; x++, q = q === FP - 1 ? 0 : q + 1) { if (!(v = FELL[y * FP + q])) continue; c = F[v]; p = ((y + 12) * W + x) * 3; fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; }
  rect(0, 39, W, 8, b2); avalanche(o, s1, s2); if (w1.windy > 0.05) banners(o, s1);
  o = Math.floor(wrap(S.V2 / 3, 240)); if (cap > 0.5) b1 = mix(b1, b2, (cap - 0.5) * 0.5);
  for (y = 0; y < 9; y++) for (x = 0, q = o; x < W; x++, q = q === 239 ? 0 : q + 1) { if (!(v = BELT[y * 240 + q])) continue; c = v === 1 ? b1 : b2; p = ((y + 31) * W + x) * 3; fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; }
}
function banners(o, c) { var i, x, y, j, h, e, n; for (i = 0; i < 7; i++) { e = PEAK[i]; x = wrap(e[0] - o, FP); if (x > W + 4) x -= FP; if (x < -26 || x > W) continue; for (j = 0; j < 24; j++) { n = NT[(((e[1] + i * 9) & 127) << 7) | (Math.floor(j - t * 14) & 127)]; h = Math.round((0.6 + 3.4 * Math.sin(Math.min(1, j / 13) * PI * 0.5) * (1 - j / 24)) * (0.4 + n)); y = e[1] - (j >> 3) + 1; if (h > 0) vl(x + j, y - (h >> 1), h, c, w1.windy * (0.95 - 0.028 * j)); } } }
/* snow lets go under a summit, runs down the gully and bursts at its foot */
function avalanche(o, c, c2) {
  var q = S.av, e = PEAK[S.ai], p, i, x, y, w, f, n, j, a = clamp(1 - HZ * 1.6, 0, 1); if (q < 0 || a < 0.05) return; x = wrap(e[0] - o, FP); if (x > W + 8) x -= FP; f = Math.min(1, q / 6); f = f * f * (3 - 2 * f); n = Math.round(f * 20);
  for (i = 2; i < n; i++) { w = 1.4 + i * 0.2; if (q > 7) w *= clamp(1 - (q - 7) / 5, 0, 1); y = e[1] + i; if (y > 38) break; if (w > 0.6) hl(x + 2 + i * 0.95 - w / 2 + 1.4 * Math.sin(i * 0.6), y, Math.round(w), c, a); }
  if (n > 3) { y = Math.min(38, e[1] + n + 1); w = 3 + n * 0.45 + Math.max(0, q - 5) * 1.8; for (j = -Math.round(w); j <= w; j++) { i = 1 - Math.abs(j) / (w + 1); f = NT[(((S.ai * 17) & 127) << 7) | (Math.floor(j * 1.5 - t * 4) & 127)]; i = Math.round((1 + n * 0.46) * Math.sqrt(i) * (0.35 + f) * clamp(1 - (q - 6.5) / 4.5, 0, 1)); if (i > 0) { p = x + 2 + n * 0.95 + j; vl(p, y - i + 1, i, c, a); if (i > 3) vl(p, y - 1, 2, c2, a * 0.7); } } }
}
function groundPal(z) {
  var i = mix(mix(SK[1], SK[2], 0.5), A('#98d8ec', z), 0.5 + 0.35 * D), k = mix(SK[1], A('#5c9cb8', z), 0.5), sn = A('#f8faff', z), s1 = A('#dbe6f8', z), s2 = A('#bccff0', z), dp = clamp(wet * 0.5, 0, 0.5), m = mix(A('#98b0c4', z), k, 0.3), rk = mix(A('#94a4cc', z), A('#7088b0', z), wet), rd = mix(A('#7484b4', z), A('#54709c', z), wet);
  if (dp > 0) { sn = mix(sn, m, dp * 0.35); s1 = mix(s1, m, dp * 0.5); s2 = mix(s2, m, dp * 0.6); }
  return [sn, s1, s2, scl(s2, 0.86), s2, i, mix(i, sn, 0.55), mix(i, k, 0.5), s1, rk, rd, A('#e4f6fc', z), A('#a8dcf0', z), A('#7c98c8', z + 0.12), A('#6480b4', z + 0.12), A('#d0f4fa', z), A('#d4f2fc', z), A('#98d4f0', z), A('#5ca4d8', z), A('#78bcdc', z), s1, A('#d4f2fc', z), A('#98d4f0', z)];
}
function ground() {
  var y, x, q, p, v, c, r, g, b, lim = wet * 60 + slu * 20 + fld * 116, ba = wet * 84 + S.thaw * 62, sl = slu * 34, z, pal = null, pu, pe, su, bk, bl, wk0, k, zz = -1, wr = WCL[0], wg = WCL[1], wb = WCL[2], u, wt = lim > 2 || sl > 2, fo = mix(SK[2], '#ffffff', 0.6), fm = mix(A('#dcc8cc', 0.1), SK[1], 0.3), n, ty = Math.floor(t * 34), gr, gr2, e, th = S.thaw, lv = 64 - fld * 8.5 - th * 1.5, r1 = mix(A('#b48878'), SK[1], 0.12), r2 = mix(A('#8c6470'), SK[1], 0.12), r3 = mix(A('#f0dccc'), SK[2], 0.2);
  for (y = 0; y < GH; y++) {
    z = y < 22 ? 0.36 : y < 27 ? 0.2 : y < 32 ? 0.1 : 0; if (z !== zz) { pal = groundPal(z); zz = z; pu = mix(mix(SK[1], SK[2], 0.35), A('#7c98b4', z), 0.4); pe = slu > 0.2 ? mix(pu, A('#ffffff', z), 0.7) : mix(pu, SK[2], 0.6); su = A('#b4c4d0', z); bk = A('#6c7ca4', z); bl = A('#a4b8d0', z); gr = A('#b89490', z); gr2 = A('#d0b0a0', z); }
    wk0 = (y < 24 ? 0.35 : y < 34 ? 0.7 : 0.95 - (y - 34) * 0.02) * WCL[3];
    for (x = 0, q = V, u = y * W; x < W; x++, u++, q = q === PER - 1 ? 0 : q + 1) {
      v = GRD[y * PER + q]; GM[u] = v; PF[u] = v === 5 || v === 6 ? 2 : 0; if (v === 255) continue; c = pal[v]; r = c[0]; g = c[1]; b = c[2];
      if (wt && v < 9) { z = BAR[y * PER + q]; if (z && z < ba) { c = z > ba - 7 ? bl : EXT[y * PER + q] === 1 ? (NT[(((y * 9) & 127) << 7) | ((q * 2) & 127)] > 0.62 ? gr2 : gr) : bk; r = c[0]; g = c[1]; b = c[2]; } e = th > 0.25 && EXT[y * PER + q] === 2; if (e) { n = NT[(((y * 2 - ty) & 127) << 7) | ((q * 5) & 127)]; c = n > 0.56 ? fo : fm; r += (c[0] - r) * th; g += (c[1] - g) * th; b += (c[2] - b) * th; } z = PUD[y * PER + q]; if (!e && z && z < lim) { c = z > lim - 6 ? pe : pu; PF[u] = 1; r = c[0]; g = c[1]; b = c[2]; } else if (z && z < lim + sl) { r = su[0]; g = su[1]; b = su[2]; } }
      else if (wet > 0.05 && (v === 11 || v === 12 || v > 20)) { n = NT[(((y - ty) & 127) << 7) | ((q * 5) & 127)]; c = n > 0.52 ? fo : fm; r += (c[0] - r) * wet; g += (c[1] - g) * wet; b += (c[2] - b) * wet; }
      /* the river in the gorge comes up brown */ if (v > 8 && v < 15 && y + G0 > lv - 2 && y + G0 >= lv + 1.4 * Math.sin(q * 0.21 + t * 3.1) + 0.8 * Math.sin(q * 0.5 - t * 4.3)) { n = Math.sin(q * 0.13 + y * 1.9 + t * 3.4 + 4 * NT[((y * 7 & 127) << 7) | (((q + ty) >> 2) & 127)]) + (y + G0 < lv + 1.5 ? 0.5 : 0); c = n > 0.84 ? r3 : n > -0.25 ? r1 : r2; r = c[0]; g = c[1]; b = c[2]; }
      k = WW[x] * wk0; if (v > 4 && v < 8) k *= 1.25; if (k > 0.01) { if (k > 0.9) k = 0.9; r += (wr - r) * k; g += (wg - g) * k; b += (wb - b) * k; }
      p = ((y + G0) * W + x) * 3; fb[p] = r; fb[p + 1] = g; fb[p + 2] = b;
    }
  }
}
function X0(o) { var x = Math.round(wrap(o - V, PER)); return x > PER - 260 ? x - PER : x; }
function tree(T, x, by, z, ln) {
  var w = T.w, h = T.h, m = T.m, y, i, v, p, c, k = [null, A('#2c8080', z), A('#409c90', z), A('#60b8a0', z), null, null, null, null, null, A('#8c6c84', z)], sn = A('#f8fbff', z), s2 = A('#d4e4f8', z), sh, X, lv = cap * 5; if (x < -20 || x > W + 20) return;
  if (cap > 0.7) { v = (cap - 0.7) * 2.6; k[3] = mix(k[3], sn, v); k[2] = mix(k[2], s2, v * 0.7); }
  if (cap < 0.2) { k[1] = mix(k[1], SK[0], 0.12); k[2] = mix(k[2], SK[0], 0.12); }
  for (y = 0; y < h; y++) { sh = 1 - y / h; X = x - T.c + Math.round(ln * sh * sh * h / 26); for (i = 0; i < w; i++) { if (!(v = m[y * w + i]) || X + i < 0 || X + i >= W) continue; c = v > 3 && v < 8 ? (v - 3.5 < lv ? (i > T.c + 1 ? s2 : sn) : k[i < T.c ? 3 : 2]) : k[v]; p = ((by - h + 1 + y) * W + X + i) * 3; fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; }
    if (RIA > 0.1) { i = N > U ? w - 1 : (x < SXU ? w - 1 : 0); for (; i >= 0 && i < w && !m[y * w + i]; i += i > T.c ? -1 : 1); px(X + i, by - h + 1 + y, RIM, 0.6 * RIA); } }
}
var BT = [[8, 0], [20, 6], [31, 1], [44, 0], [70, 6], [81, 1], [92, 6], [103, 0], [115, 1], [128, 6], [160, 0], [172, 6], [184, 0], [300, 6], [312, 0], [560, 0], [574, 6], [640, 1], [652, 0], [664, 6], [676, 0], [690, 1], [770, 6], [781, 0], [792, 1]];
var FT = [[6, 2, 0], [22, 4, 0], [37, 3, 0], [55, 0, 1], [70, 5, 0], [88, 1, 0], [103, 3, 0], [119, 6, 1], [136, 2, 0], [168, 4, 0], [183, 5, 0], [199, 1, 1], [214, 3, 0], [231, 0, 0], [246, 2, 0], [262, 5, 0], [280, 6, 1], [301, 1, 0], [612, 1, 0], [626, 6, 0], [748, 0, 0], [948, 6, 0]];
function trees(back) { var i, e, x, sh, T; if (back) { for (i = 0; i < BT.length; i++) { e = BT[i]; x = Math.round(wrap(e[0] - S.V2 * 2 / 3, 800)); if (x > 600) x -= 800; if (x > -20 && x < W + 20) tree(TREES[e[1]], x, 42, 0.42, WD * (1 + 2.4 * gust(x))); } return; }
  for (i = 0; i < FT.length; i++) { e = FT[i]; x = X0(e[0]); if (x < -20 || x > W + 20) continue; T = TREES[e[1]]; tree(T, x, 47 + e[2], 0.1, WD * (2 + 5 * gust(x))); if (wet > 0.1) drips(x, T.h, 47, wet); else if (cap > 0.3) shed(x, T.h, i); } }
/* a branch lets its snow go as the train thunders past */
function shed(x, h, i) { var q, y, j, c, n; if (hsh(i * 3.7 + 1) > 0.35 + 0.6 * w1.cloudy + 0.3 * w1.windy) return; q = (x - 8 - 60 * hsh(i * 1.9)) / 34; if (q < 0 || q > 1) return; c = A('#f8fbff', 0.05); y = 47 - h * 0.72 + q * q * h * 0.66; for (j = -3; j <= 3; j++) { n = Math.round((4 + 5 * q) * (1 - Math.abs(j) / 4) * (0.5 + hsh(j * 1.3 + i)) * (1 - q * 0.5)); if (n > 0) vl(x - 3 + j + q * 2, y - n, n, c, 0.95 - 0.5 * q); } }
/* thaw: drops let go of the branches one after the other */
function drips(x, h, by, a) { var i, q, n, c = mix(SK[2], '#ffffff', 0.5); for (i = 0; i < 3; i++) { q = t * 0.8 + hsh(i * 3.3 + x * 0 + h); n = Math.floor(q); q -= n; if (hsh(n * 1.7 + i) > a) continue; vl(x - 4 + i * 4, by - h * 0.5 + q * q * h * 0.5, 2, c, 0.8); } }
/* wires along the line, the station with its water tower, signals */
function poles() { var o, x, c = A('#a094b4', 0.2), i, y; for (o = 52; o < PER; o += 82) { if (o > GA - 6 && o < GB + 6 || o > 640 && o < 712) continue; x = X0(o); if (x < -3 || x > W + 3) continue; vl(x, 25, 22, c); hl(x - 2, 25, 5, c); if (cap > 0.4) hl(x - 2, 24, 5, A('#f8fbff', 0.1)); } }
function station(at, kind) {
  var x = X0(at), i, n = clamp(LMP * 1.1, 0, 1), sn = A('#f8fbff', 0.05), s2 = A('#ccdcf4', 0.05), w1c = A(['#48a4b0', '#e4b468', '#a8b4dc'][kind], 0.08), w2c = A(['#348498', '#c89058', '#8494c8'][kind], 0.08), rf = A(['#5c6490', '#8c6484', '#4c7488'][kind], 0.08), lx = x + (kind === 1 ? 42 : 3), pl = A('#b0a0b8', 0.05), wd = A('#a8849c', 0.08), wl, k = 1 + Math.round(cap * 2.4); if (x > W + 6 || x < -90) return; wl = mix(mix(SK[1], '#ffffff', 0.35), '#ffd878', n);
  rect(x, 46, 78, 2, pl); if (cap > 0.2) hl(x, 45, 78, sn);
  rect(x + 8, 32, 28, 13, w1c); for (i = 0; i < 7; i++) vl(x + 10 + i * 4, 33, 12, w2c); hl(x + 8, 32, 28, w2c); for (i = 0; i < 6; i++) hl(x + 11 - i, 26 + i, 22 + i * 2, rf); if (cap > 0.15) for (i = 0; i < k; i++) hl(x + 12 - i, 25 + i, 20 + i * 2, i === k - 1 ? s2 : sn);
  rect(x + 29, 21, 4, 6, A('#c87484', 0.08)); hl(x + 28, 20, 6, cap > 0.2 ? sn : rf); 
  for (i = 0; i < 2; i++) { rect(x + 11 + i * 14, 35, 7, 6, A('#fff4e4', 0.05)); rect(x + 12 + i * 14, 36, 5, 4, wl); vl(x + 14 + i * 14, 36, 4, A('#fff4e4', 0.05)); if (n > 0.1) glow(x + 14 + i * 14, 38, 9, '#ffb050', 0.42 * n * (1 - 0.6 * D)); }
  rect(x + 20, 36, 4, 9, w2c); smoke(x + 31, 19, 0.5, 3);
  /* lamp on the platform */ vl(lx, 33, 13, A('#606890', 0.05)); hl(lx - 1, 28, 3, A('#606890', 0.05)); rect(lx - 1, 29, 3, 3, mix(A('#f0f0f4', 0.05), '#fff0b0', n)); hl(lx - 1, 32, 3, A('#606890', 0.05)); if (n > 0.1) glow(lx, 30, 10, '#ffb858', 0.5 * n * (1 - 0.5 * D));
  if (kind) { if (kind === 1) { rect(x + 50, 39, 14, 6, wd); hl(x + 50, 38, 14, cap > 0.2 ? sn : rf); } return; }
  /* water tower */ i = x + 56; dl(i - 5, 45, i - 3, 30, wd, 1); dl(i + 6, 45, i + 4, 30, wd, 1); vl(i, 30, 15, wd); vl(i + 1, 30, 15, scl(wd, 0.86)); hl(i - 5, 38, 11, wd); rect(i - 8, 19, 18, 11, A('#d88c80', 0.08)); rect(i + 3, 19, 7, 11, A('#b87080', 0.08)); hl(i - 8, 22, 18, rf); hl(i - 8, 27, 18, rf); for (n = 0; n < 5; n++) hl(i - 9 + n * 2, 18 - n, 20 - n * 4, n > 4 - k ? sn : n === 4 - k ? s2 : rf); dl(i - 9, 28, i - 13, 33, rf, 1);
  if (wet > 0.3) fall(i - 8, 30, 45, 0.8 * wet); if (slu > 0.3) for (n = 0; n < 5; n++) vl(i - 7 + n * 4, 30, 1 + Math.round(slu * (1 + 2 * hsh(n * 2.1))), sn);
}
/* water coming off an edge: thin broken stream */
function fall(x, y0, y1, a) { var y, c = mix(SK[2], '#ffffff', 0.55); for (y = y0; y < y1; y++) if (NT[(((y - Math.floor(t * 40)) & 127) << 7) | ((x * 9) & 127)] > 0.36) px(x + ((y - y0) >> 4), y, c, a); }
function signal(i) { var x = X0(SIGO[i]), c = A('#606890', 0.03), g = S.sg[i]; if (x < -8 || x > W + 8) return; vl(x, 24, 23, c); vl(x + 1, 24, 23, scl(c, 0.85)); rect(x - 2, 14, 6, 11, c); if (cap > 0.2) hl(x - 2, 13, 6, A('#f8fbff', 0.05)); rect(x, 16, 2, 3, g < 0.5 ? '#ff4c48' : mix(c, '#803848', 0.5)); rect(x, 20, 2, 3, g > 0.5 ? '#58f0a0' : mix(c, '#286858', 0.5)); glow(x, g < 0.5 ? 17 : 21, 8 + Math.round(HZ * 5), g < 0.5 ? '#ff4040' : '#30e090', (0.5 - 0.2 * D) * Math.abs(g - 0.5) * 2); }
/* reindeer: three, all different, seldom: an old bull, a pale cow with her head down, a calf */
var RD = [{ o: 482, r: ['a..a.a.....', 'aa.aa......', '..aa.......', '.cca.......', 'nccccccccw.', '..wwcccccw.', '..wwcccccc.', '...cc..cc..', '...d...d...', '...d...d...'], g: 0, c: '#a898b4', w: '#f0e8f0' }, { o: 499, r: ['...ccccccw', '..cccccccc', '.wwccwwwc.', 'ccw.cc..cc', 'nc..d...d.', '.a..d...d.'], g: 0, c: '#e4dce8', w: '#ffffff' }, { o: 513, r: ['..cc.....', '.nccc....', '...cccccw', '...cccccc', '...d...d.', '...d...d.'], g: 1, c: '#c8a4a8', w: '#fff0e8' }];
function reindeer() { var i, e, x, p, z = 0.15; for (i = 0; i < 3; i++) { e = RD[i]; x = X0(e.o); if (x < -12 || x > W + 2) continue; p = { a: A('#806c94', z), c: A(e.c, z), w: A(e.w, z), n: A('#4c4468', z), d: A('#8c7c9c', z) }; spr(e.r, p, x, 45 - e.r.length, e.g); } }
/* ---------- smoke, thrown snow, drift ---------- */
var TS = null;
/* one torn plume, lit from above, streaming off to the right; sp how fast the air passes */
function plume(x0, y0, len, h0, gr, rise, sc, sp, sd, a) {
  var i, x, y, c, h, e, n, q, ya, yb, col, p, off = Math.floor(t * sp), u; for (i = 0; i < len; i++) { x = x0 + i; if (x < 0) continue; if (x >= W) break; u = i / len; c = y0 - rise * (1 - Math.exp(-i / sc)); h = (h0 + gr * Math.pow(i, 0.7)) * (0.82 + 0.22 * Math.sin((i - t * sp) * 0.3)); ya = Math.max(0, Math.floor(c - h * 1.3)); yb = Math.min(63, Math.ceil(c + h * 1.2));
    for (y = ya; y <= yb; y++) { e = (y - c) / h; n = NT[(((y + sd) & 127) << 7) | ((i - off) & 127)]; q = 1.1 - e * e + (n - 0.5) * 1.7 - u * u * 0.9; if (q < 0.3) continue; e += (n - 0.5) * 0.7; col = TS[e > 0.45 ? 3 : e > 0.05 ? 2 : e > -0.4 ? 1 : 0]; if (a < 1) { p = (y * W + x) * 3; fb[p] += (col[0] - fb[p]) * a; fb[p + 1] += (col[1] - fb[p + 1]) * a; fb[p + 2] += (col[2] - fb[p + 2]) * a; } else { p = (y * W + x) * 3; fb[p] = col[0]; fb[p + 1] = col[1]; fb[p + 2] = col[2]; } } }
}
function smoke(x, y) { var w = 5 + 46 * WD; plume(x, y, 26, 1.2, 0.22, clamp(130 / w, 3, 12), 3 + w * 0.25, w, 40, 0.9); }
/* the snow fan: every place in it belongs to one throw (vy) at one age (a), so clots fly along true arcs */
function fan() {
  var k, wn = clamp(WD, 0, 1.3), vx = (38 - 9 * wn) * (1 - 0.3 * slu), vt, vb = -46, x, y, a, vy, v, q, n, m, c, p, dx, off = Math.floor(t * 36), g = 88, T = FT3, ln = 55, sh, up = (1 - 0.42 * slu) * (1 - 0.2 * wn), lump = slu, any = 0; for (k = 0; k < 34; k++) if (S.eh[k] > 0.03) any = 1; if (!any) return;
  for (dx = 1; dx <= ln; dx++) { x = FX - dx; if (x < 0) break; a = dx / vx; q = a * 20; n = Math.min(32, q | 0); q = Math.min(1, q - n); k = S.eh[n] * (1 - q) + S.eh[n + 1] * q; if (k < 0.04) continue; vt = 39 * (0.5 + 0.5 * k) * up + 5 * S.hit; if (lump > 0.05) k *= 1 - lump * 0.6 * (0.5 + 0.5 * Math.sin((t - a) * 9 + 2 * Math.sin((t - a) * 2.3))); sh = Math.floor(a * 26) - off; for (y = 6; y < 52; y++) {
      vy = (FY - y + g * a * a * 0.5) / a; v = (vy - vb) / (vt - vb); if (v < 0 || v > 1.1) continue; n = NT[((Math.floor(v * 74 + 9) & 127) << 7) | (sh & 127)]; m = NT[((Math.floor(v * 34 + 70) & 127) << 7) | ((sh >> 1) & 127)];
      q = Math.min(1, (1.1 - v) * 4.5) * (0.6 + 0.34 * v) * (0.25 + 0.75 * k) + (n - 0.5) * (0.6 + 0.6 * a) + (m - 0.5) * (1 - 0.45 * v) - 0.17 * a + 0.12 * S.hit; if (q < 0.4) continue; c = T[q < 0.5 ? 3 : n + (v - 0.5) * 1.3 < 0.34 ? 2 : n + (v - 0.5) * 1.3 < 0.66 ? 1 : 0]; p = (y * W + x) * 3; fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; } }
}
/* the plough in a deep drift: everything in front goes white */
function burst() { var h = S.hit, x, y, q, n, c, p, T = FT3, ox = Math.floor(t * 42), oy = Math.floor(t * 12), H0, u, e, w; if (h < 0.03) return;
  /* a bow wave of powder: steep and tall over the scoop, torn plumes on top, trailing off along the train */
  for (x = 12; x < W; x++) { u = x < 50 ? (50 - x) / (16 + 20 * h) : (x - 50) / (14 + 62 * h); if (u >= 1) continue; w = x < 50 ? 1 - u * u : Math.pow(1 - u, 0.8); H0 = h * 33 * w * (0.72 + 0.62 * NT[(12 << 7) | ((x - ox >> 1) & 127)]); if (H0 < 1) continue;
    for (y = Math.max(6, Math.floor(50 - H0 * 1.25)); y < 54; y++) { n = NT[(((y + oy + (x >> 2)) & 127) << 7) | ((x - ox) & 127)]; e = (53 - y) / H0; q = 1.12 - e + (n - 0.5) * (0.25 + 0.75 * e); if (q < 0.12) continue; e += (n - 0.5) * 0.7 - u * 0.2; c = T[q < 0.2 ? 3 : e < 0.12 ? 2 : e < 0.42 ? 1 : 0]; p = (y * W + x) * 3; fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; } } }
var MP = [[0, 0], [10, 0.16], [22, 0.5], [31, 0.86], [36, 1], [41, 0.9], [46, 0.1]], FT3 = null;
function moundH(u) { var v = S.ml - u, h; if (u < 0 || v < 0) return 0; if (S.ml < 47) return poly(MP, u * 46 / S.ml) * S.mh; h = v < 4 ? 0.3 + v * 0.23 : v < 22 ? 1.22 - (v - 4) * 0.026 : 0.75; return S.mh * h * Math.min(1, u / 20) * (0.82 + 0.36 * NT[(44 << 7) | (Math.floor(u * 1.5) & 127)]); }
/* the line ahead lies buried until the plough has been there */
function ahead() { var x, h, o, y, c0 = A('#ffffff'), c1 = A('#d4e2f8'), c2 = A('#a4bce8'), j; for (x = 0; x < 56; x++) { o = V + x; if (o >= PER) o -= PER; h = S.ds * (0.55 + 0.9 * np(o, 24, 33, PER)) + Math.max(0, x - 44) * 0.35 * Math.min(1, S.ds / 3); if (S.mh > 0) h += moundH(wrap(o - S.mo + 200, PER) - 200) * (0.93 + 0.14 * hsh(Math.floor(o / 3))); h = Math.round(h); if (h < 1) continue; y = 52 - h; if (h > 4) px(x, y - 1, c2, 0.7); vl(x, y, h + 1, c1); vl(x, y, Math.min(2, 1 + (h >> 2)), c0); vl(x, 53 - Math.ceil(h * (0.25 + 0.2 * np(o, 12, 37, PER))), Math.ceil(h * 0.45), c2); hl(x, 53, 1, c1); } }
function drift(front) { var a = clamp(w1.windy + w1.storm * 1.1 - 0.05, 0, 1), x, y, h, g, c = FT3[0], c2 = FT3[1], b = front ? 63 : 49, sp = front ? 88 : 66, n, o = Math.floor(t * sp), q, H0 = Math.round((front ? 11 : 13) * (1 + 0.5 * w1.storm)); if (a < 0.03) return;
  /* long torn streamers, thicker near the ground, coming in gusts */ for (x = 0; x < W; x++) { g = a * (0.35 + 0.65 * gust(x)); for (y = 0; y < H0; y++) { n = NT[((y * 11 + (front ? 5 : 60)) & 127) << 7 | ((x - o - y * 9 >> 2) & 127)]; q = g * (1.15 - y / H0) + (n - 0.5) * 0.9 * (1 - 0.5 * y / H0); if (q < 0.62) continue; px(x, b - y, q > 0.8 ? c : c2, 0.92); } } }

/* ---------- the line and the train ---------- */
function gorge(x) { var v = GM[(62 - G0) * W + clamp(x, 0, 127)]; return V + x > GA + 12 && wrap(V + x, PER) > GA + 8 && wrap(V + x, PER) < GB - 8 || (v > 8 && v < 15); }
function track() {
  var x, o, r = A('#eaf0fc'), r2 = A('#7884ac'), sl = A('#8c7898'), sh = A('#c4d4f0'), b1 = A('#b890a0'), b2 = A('#8c6c8c'), b3 = A('#dcb4b0'), y, X, i, e;
  for (x = 0; x < W; x++) { o = V + x; if (o >= PER) o -= PER; px(x, 50, r); if (o > GA + 4 && o < GB - 4) { px(x, 51, r2); px(x, 52, o % 5 < 2 ? b2 : b3); px(x, 53, b1); px(x, 54, b2); } else { px(x, 51, o % 6 < 3 ? sl : r2); px(x, 52, o % 6 < 3 ? scl(sl, 0.85) : sh); } }
  X = X0(GA); if (X > W || X < -182) return; function leg(x0, y0, x1, y1, c, w) { var n = Math.max(Math.abs(y1 - y0), Math.abs(x1 - x0)), k, xx, yy, v, j; for (k = 0; k <= n; k++) { xx = Math.round(x0 + (x1 - x0) * k / n); yy = Math.round(y0 + (y1 - y0) * k / n); for (j = 0; j < w; j++) { if (xx + j < 0 || xx + j >= W) continue; v = GM[(yy - G0) * W + xx + j]; if (v > 8 && v < 15) px(xx + j, yy, c); } } }
  for (i = 0; i < 7; i++) { e = X + 12 + i * 26; if (e < -30 || e > W + 6) continue; if (i < 6) { leg(e + 3, 55, e + 25, 63, b2, 1); leg(e + 25, 55, e + 3, 63, b2, 1); } leg(e, 55, e - 1, 63, b1, 2); leg(e + 3, 55, e + 5, 63, b2, 2); }
}
/* x-range and height of what sticks up: roofs for snow, hail and water */
var ROOF = [[40, 16, 25, 0.7], [57, 12, 21, 1], [69, 11, 27, 1], [102, 17, 22, 1], [119, 9, 24, 1]];
function topY(x) { var i; x -= TX; for (i = 0; i < 5; i++) if (x >= ROOF[i][0] && x < ROOF[i][0] + ROOF[i][1]) return ROOF[i][2]; return x > 82 && x < 102 ? 30 : x > 40 ? 32 : 99; }
function wheel(cx, cy, r, an, c, c2, hub) { var i, j, d, rr = r * r + r * 0.6, wx = Math.cos(an), wy = Math.sin(an); for (j = -r; j <= r; j++) for (i = -r; i <= r; i++) { d = i * i + j * j; if (d > rr) continue; px(cx + i, cy + j, d > (r - 1) * (r - 1) + 1 ? c : r > 2 && i * wx + j * wy > r * 0.3 ? c : c2); } rect(cx, cy, 1, 1, hub); if (r > 2) { px(cx + Math.round(2.4 * wx), cy + Math.round(2.4 * wy), hub); px(cx - 1, cy, hub); } }
function win(x, y, w, h, wl, w2, fr) { rect(x - 1, y - 1, w + 2, h + 2, fr); rect(x, y, w, h, wl); hl(x, y + h - 1, w, w2); }
function train() { OX = TX; train0(); OX = 0; }
function train0() {
  var L = 0.35, rd = R('#f0424a', L), r2 = R('#c02c48', L), r3 = R('#ff7c68', L), r4 = R('#8c2448', L), ch = R('#4c5480', L), c2 = R('#353c62', L), c3 = R('#7480a8', L), go = R('#ffcc54', L), g2 = R('#d89848', L), cr = R('#fff2dc', L), c4 = R('#d8c8c8', L), st = R('#d4dcf0', L), rf = R('#646c98', L), n = clamp(LMP * 1.15, 0, 1), wl = mix(mix(SK[1], '#eaf6ff', 0.45), '#ffdc80', n), w2 = mix(mix(SK[0], SK[1], 0.6), '#f0a050', n), a = -S.ang, i, x, y, q, e, j;
  /* underframes and small wheels */ rect(57, 44, 24, 2, c2); rect(118, 44, 10, 2, c2); hl(78, 43, 6, c2);
  for (i = 0; i < 3; i++) wheel(62 + i * 7, 47, 2, a * 2, c3, c2, st); wheel(85, 47, 2, a * 2, c3, c2, st); wheel(124, 47, 2, a * 2, c3, c2, st);
  /* plough house */ rect(59, 29, 20, 15, rd); vl(78, 29, 15, r2); hl(59, 42, 20, r2); hl(59, 43, 20, r4); hl(59, 39, 20, cr); rect(58, 27, 22, 2, rf); hl(58, 28, 22, c2); rect(59, 23, 9, 5, rd); vl(67, 23, 5, r2); rect(57, 21, 12, 2, rf); win(60, 24, 6, 3, wl, w2, r2); win(62, 32, 5, 4, wl, w2, cr); win(70, 32, 5, 4, wl, w2, cr);
  rect(74, 22, 3, 5, ch); hl(73, 22, 5, c3);
  /* the scoop, turned a little towards us, with the big wheel in it */
  for (i = 0; i < 6; i++) vl(54 + i, 25 + (i >> 1), 24 - i, i < 2 ? r2 : r4); rect(39, 25, 16, 24, rd); vl(39, 25, 24, r3); hl(39, 25, 16, r3); rect(41, 27, 13, 21, c2); rotor(47, 37, S.rot, S.bl, R('#252a48', 0.35), [R('#f0f4ff', 0.35), R('#a8b4d8', 0.35), R('#7480a8', 0.35)], [R('#fff0a0', 0.35), R('#ffc830', 0.35), R('#d89030', 0.35)], ch); rect(38, 48, 19, 2, st); hl(38, 49, 19, c3); hl(41, 26, 13, r2);
  rect(45, 21, 6, 4, r2); vl(45, 21, 4, rd); hl(44, 21, 7, go); 
  /* engine: smokebox, boiler, chimney, dome, tank, cab */
  rect(82, 41, 3, 4, r2); rect(81, 42, 1, 2, st); rect(84, 31, 7, 10, ch); vl(83, 32, 8, c3); vl(84, 31, 10, c3); hl(85, 30, 6, c3); rect(91, 31, 13, 11, rd); hl(91, 30, 13, r3); hl(91, 31, 13, r3); rect(91, 38, 13, 4, r2); vl(94, 30, 9, go); vl(99, 30, 9, go);
  rect(86, 23, 4, 8, ch); vl(86, 23, 8, c3); hl(85, 22, 6, go); hl(85, 21, 6, g2); rect(95, 27, 5, 3, go); hl(96, 26, 3, cr); vl(99, 27, 3, g2);
  hl(82, 41, 36, go); hl(82, 42, 36, r4); rect(104, 24, 13, 17, rd); vl(116, 24, 17, r2); hl(104, 38, 13, cr); win(107, 28, 6, 6, wl, w2, cr); rect(102, 22, 17, 2, rf); hl(103, 24, 15, c2); rect(110, 42, 7, 3, r2);
  /* rods and big wheels */ for (i = 0; i < 3; i++) wheel(93 + i * 10, 45, 4, a, r3, r4, go); x = Math.round(2.4 * Math.cos(a)); y = Math.round(2.4 * Math.sin(a)); rect(83, 43, 6, 4, ch); hl(83, 43, 6, c3); rect(89, 45, 3 + x, 1, st); dl(91 + x, 45, 103 + x, 45 + y, st, 1); hl(93 + x, 45 + y, 21, st); hl(93 + x, 46 + y, 21, c3);
  /* the first carriage */ rect(119, 26, 9, 12, cr); rect(119, 37, 9, 7, rd); hl(119, 43, 9, r2); vl(119, 26, 18, c4); rect(118, 24, 10, 2, rf); win(122, 29, 6, 6, wl, w2, r2); vl(118, 40, 3, c2);
  /* rim of the low sun, the moon or the lights */ if (RIA > 0.1) { q = 0.55 * RIA; hl(57, 21, 12, RIM, q); hl(69, 27, 11, RIM, q); hl(102, 22, 17, RIM, q); hl(118, 24, 10, RIM, q); hl(91, 30, 13, RIM, q); if (U > 0.4) { vl(41, 25, 23, RIM, q); vl(83, 32, 8, RIM, q); vl(86, 23, 7, RIM, q); vl(59, 23, 5, RIM, q); vl(104, 24, 14, RIM, q); } }
  if (n > 0.1) { for (i = 0; i < 5; i++) glow([64, 72, 110, 125, 63][i], [34, 34, 31, 32, 25][i], [8, 8, 10, 9, 6][i], '#ffa848', 0.3 * n * (1 - 0.7 * D)); }
  roofs();
}
/* the big wheel seen a little aslant: five broad blades, bright leading edge, one of them yellow so that the eye can follow the turn; a glint as they pass the top, a trail behind them at full work */
function rotor(cx, cy, an, sp, bg, pl, yl, rim) {
  var i, j, u, v, d, q, n, c, w; for (j = -10; j <= 10; j++) for (i = -6; i <= 6; i++) { u = i / 6.4; v = j / 10.5; d = u * u + v * v; if (d > 1) continue; if (d < 0.05) { px(cx + i, cy + j, d < 0.012 ? yl[1] : rim); continue; }
    q = wrap((Math.atan2(v, u) + an) / (PI * 2), 1) * 5; n = Math.floor(q); q -= n; w = n ? pl : yl; c = q < 0.17 ? w[0] : q < 0.42 ? w[1] : q < 0.6 ? w[2] : q < 0.8 && sp > 0.5 ? mix(bg, w[2], (0.8 - q) * 2.6 * (sp - 0.5) * 2) : bg; if (q < 0.6 && v < -0.45 && u > -0.55 && u < 0.35) c = mix(c, w[0], 0.6); if (d > 0.9 && q > 0.6) c = rim; px(cx + i, cy + j, c); }
}
/* what the weather leaves on the roofs */
function roofs() {
  var i, j, e, h, c = R('#ffffff', 0.15), c2 = R('#ccdcf6', 0.15), n = S.rs, m; for (i = 0; i < 5; i++) { e = ROOF[i]; for (j = 0; j < e[1] && e[0] + j < W; j++) { m = Math.min(1, (j + 1) / 3, i === 4 ? 1 : (e[1] - j) / 3); h = Math.round(n * e[3] * m * (0.75 + 0.5 * NT[((i * 23 & 127) << 7) | (j * 3)])); if (h > 0) { vl(e[0] + j, e[2] - h, h, c); if (h > 1 && j > e[1] * 0.6) px(e[0] + j, e[2] - 1, c2); } } }
  if (n > 1.4) { hl(85, 21 - 1, 0, c); hl(91, 29, 4, c); hl(100, 29, 3, c); }
  /* icicles and a glaze of ice */ m = slu; if (m > 0.05) { for (i = 0; i < 26; i++) { e = [58, 80, 42, 102, 118][i % 5] + (hsh(i * 2.7) * [20, 10, 12, 16, 10][i % 5] | 0); h = Math.round(m * (1 + 4 * hsh(i * 1.7))); j = [29, 43, 27, 24, 26][i % 5]; if (e < W && !(i % 5 === 1 && e > 84)) vl(e, j, h, i & 1 ? '#f0faff' : c2, 0.9); } hl(91, 31, 13, '#e8f8ff', 0.7 * m); hl(59, 30, 19, '#e8f8ff', 0.5 * m); vl(42, 26, 21, '#e8f8ff', 0.7 * m); hl(104, 26, 12, '#e8f8ff', 0.5 * m); hl(85, 31, 5, '#d8ecff', 0.6 * m); hl(119, 27, 8, '#ffffff', 0.5 * m); }
  if (S.ha > 0.05) for (i = 0; i < 26; i++) if (hsh(i * 3.1) < S.ha) { e = ROOF[i % 5]; px(e[0] + (hsh(i * 1.9) * e[1] | 0), e[2] - 1 - (i % 3 ? 0 : 1), '#ffffff'); }
  /* the scoop drips in the rain */ if (S.thaw > 0.2) { h = S.thaw; for (i = 0; i < 4; i++) { j = wrap(t * 0.9 + hsh(i * 3.7), 1); vl(42 + i * 3, 27 + j * j * 19, 2, '#e4f4ff', 0.9 * h * (1 - j * 0.4)); } }
  if (wet > 0.2) { h = wet * (0.4 + 0.6 * fld); fall(80, 29, 49, 0.9 * h); fall(101, 24, 41, 0.9 * h); fall(118, 26, 49, 0.9 * h); fall(57, 29, 47, 0.9 * h); if (fld > 0.4) { fall(79, 29, 49, 0.7 * fld); fall(119, 26, 49, 0.7 * fld); fall(70, 28, 43, 0.6 * fld); } }
}

/* ---------- light and water on the ground ---------- */
function shadows() {
  var a = D * SUN * 0.34 + U * SUN * 0.5 + N * MOON * 0.42, sk = 0.55 * U * SUN, x, y, sx, p, h, c = mix(A('#6c8cd0'), '#28407c', 0.2 + 0.3 * (U + N)), ln = 3.2 - 1.3 * U * SUN; if (a < 0.04) return;
  for (y = 52; y < 63; y++) { h = (y - 51) * ln; for (x = 44; x < W; x++) { sx = Math.round(x - (y - 51) * (0.3 + sk * 3)); if (sx < 47 || sx > 127) continue; if (50 - h < topY(sx)) continue; p = GM[(y - G0) * W + x]; if (p > 8 && p < 15) continue; p = (y * W + x) * 3; fb[p] += (c[0] - fb[p]) * a; fb[p + 1] += (c[1] - fb[p + 1]) * a; fb[p + 2] += (c[2] - fb[p + 2]) * a; } }
}
var POOL = [[76, 12], [118, 7]];
function pools() { var n = clamp(LMP, 0, 1) * (U * 0.45 + N) * 0.75, i, x, y, e, w, p, q; if (n < 0.05) return; for (i = 0; i < 2; i++) { e = POOL[i]; for (y = 53; y < 61; y++) { w = e[1] / 2 + (y - 52) * 0.55; for (x = Math.round(e[0] - w); x <= e[0] + w; x++) { if (x < 0 || x >= W) continue; p = GM[(y - G0) * W + x]; if (p > 8 && p < 15) continue; q = n * (1 - (y - 53) / 9) * 0.62; q *= Math.min(1, (w + 1 - Math.abs(x - e[0])) / 3); p = (y * W + x) * 3; fb[p] += (255 - fb[p]) * q; fb[p + 1] += (200 - fb[p + 1]) * q; fb[p + 2] += (124 - fb[p + 2]) * q; } } } }
function mirror() { var y, x, p, q, so, sy, k; for (y = 53; y < 64; y++) { sy = Math.round(50 - (y - 53) * 2.3); so = Math.round(Math.sin(y * 1.9 + t * 1.8) * (wet * 0.6 + fld * 0.7)); for (x = 46; x < 126; x++) if ((k = PF[(y - G0) * W + x])) { if (sy < topY(x)) continue; k = k === 1 ? 0.55 : 0.34 * (1 - 0.03 * (y - 53)); q = (sy * W + x + so) * 3; p = (y * W + x) * 3; fb[p] += (fb[q] - fb[p]) * k; fb[p + 1] += (fb[q + 1] - fb[p + 1]) * k; fb[p + 2] += (fb[q + 2] - fb[p + 2]) * k; } } }
/* the lamp on the scoop and its beam */
function beam(f) { var a = f * clamp(LMP, 0, 1) * (0.16 * U + 0.34 * N + 0.75 * HZ * (1 - 0.35 * D)), x, y, h, c, p, q, k, m; if (a < 0.03) return; for (x = 0; x < 62; x++) { q = 62 - x; h = 1.5 + q * 0.15; c = 23.5 + q * 0.2; k = a * (1.1 - q / 80); for (y = Math.max(0, Math.round(c - h)); y <= c + h; y++) { m = Math.abs(y - c) / h; m = k * (m < 0.3 ? 1 : m < 0.6 ? 0.66 : 0.3); p = (y * W + x) * 3; fb[p] += (255 - fb[p]) * m; fb[p + 1] += (232 - fb[p + 1]) * m; fb[p + 2] += (176 - fb[p + 2]) * m; } } }
function lamp() { var n = clamp(LMP * 1.2, 0, 1), c = R('#4c5480', 0.3); OX = TX; rect(53, 22, 4, 3, c); rect(52, 22, 2, 3, mix(R('#f0f4ff', 0.3), '#fff4c0', n)); glow(52, 23, 9 + Math.round(HZ * 7), '#ffc868', (0.55 - 0.2 * D) * n); OX = 0; }
/* steam let off: cylinder cocks low down, the safety valve or whistle on top */
function steam() { var a = S.st, i, y, h, n, X; if (a > 0.03) plume(98, 49, 24, 1.5 + 1.6 * a, 0.35, 3, 9, 26, 30, 0.92 * Math.min(1, a * 1.6));
  a = S.wh; if (a < 0.03) return; for (i = 0; i < 17 * Math.min(1, a * 1.5); i++) { y = 24 - i; if (y < 4) break; n = NT[(((i - Math.floor(t * 30)) & 127) << 7) | 77]; h = (0.9 + i * 0.24) * (0.7 + 0.6 * n); X = 106 + i * i * 0.012 + (n - 0.5) * 2; hl(Math.round(X - h), y, Math.max(1, Math.round(h * 2)), TS[0]); if (h > 1.4) px(Math.round(X + h) - 1, y, TS[1]); } }
/* in a gale the top of the fan is torn off and streams back over the roofs */
function blown() { var s = TS, k = S.fan * clamp((WD - 0.4) * 1.6, 0, 1); TS = FT3; plume(FX - 3, 19, 73, 1.2 + 1.6 * k, 0.32, 5, 16, 62, 61, Math.min(1, k * 1.3)); TS = s; }
/* water flying from the wheels and the blade */
function spray() { var a = wet * (0.5 + 0.5 * fld) * clamp(S.v / 18, 0, 1.2), x, h, c = FT3[0], c2 = FT3[2], o = Math.floor(t * 40), n; if (a < 0.05) return; for (x = 34; x < W; x++) { n = NT[(33 << 7) | ((x - o) & 127)]; h = Math.round(a * (x < 52 ? 9 * (x - 34) / 18 : 5) * (n * 1.6 - 0.25)); if (h < 1) continue; vl(x, 52 - h, h, c2, 0.75); px(x, 52 - h, c, 0.95); } }

/* ---------- what falls ---------- */
function falling() {
  var i, q, n, x, y, a, c = mix(SK[2], '#ffffff', 0.7), c2 = mix(SK[1], '#ffffff', 0.45), j, v, sf;
  a = pr.rain; for (i = 0; i < 40 * a; i++) { q = t + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * 144 - 16 + q * 16; for (j = 0; j < 3; j++) vl(x - j * 0.5, q * 66 - j * 2, 2, i & 1 ? c : c2, 0.6 - j * 0.13); }
  a = pr.downpour; for (i = 0; i < 66 * a; i++) { q = t * 1.6 + hsh(i * 3.1); n = Math.floor(q); q -= n; vl(hsh(i * 5.3 + n * 1.7) * W, q * 74 - 10, 9, i & 1 ? c : c2, 0.5); }
  a = Math.max(pr.rain * 0.7, pr.downpour); if (a > 0.05) for (i = 0; i < 34 * a; i++) { q = t * 1.3 + hsh(i * 4.3); n = Math.floor(q); q -= n; x = Math.floor(hsh(i * 3.3 + n * 2.3) * W); if (i & 1) { y = topY(x); if (y < 40 && q < 0.35) { px(x - 1, y - 2, c, 0.8); px(x + 1, y - 2, c, 0.8); px(x, y - 1, c, 0.8); } continue; } y = 54 + Math.floor(hsh(i * 7.1 + n * 1.7) * 9); if (PF[(y - G0) * W + x] !== 1) continue; if (q < 0.3) vl(x, y - 1, 2, c, 0.8); else hl(x - 1 - Math.round(q * 2), y, 3 + Math.round(q * 4), c, 0.65 * (1 - q)); }
  a = pr.sleet; for (i = 0; i < 48 * a; i++) { q = t * (i & 1 ? 0.8 : 0.45) + hsh(i * 3.7); n = Math.floor(q); q -= n; x = hsh(i * 5.9 + n * 1.3) * 156 - 28 + q * 26; y = q * 63; if (i & 1) { vl(x, y, 2, c, 0.7); px(x - 1, y - 2, c, 0.5); } else rect(x, y, 2, 2, '#f4f8ff', 0.92); }
  a = pr.snow; for (i = 0; i < 64 * a; i++) { q = hsh(i * 3.9) + t * (0.1 + 0.07 * hsh(i * 2)); n = Math.floor(q); q -= n; x = wrap(hsh(i * 9.7 + n) * W + Math.sin(t * 0.7 + i) * 3 + q * 16 + S.T * 0.5, W); y = Math.round(q * 64); rect(Math.round(x), y, i % 3 ? 1 : 2, i % 3 ? 1 : 2, '#ffffff'); }
  a = pr.storm; for (i = 0; i < 120 * a; i++) { v = i % 3; q = t * [0.62, 0.8, 1.05][v] + hsh(i * 3.7); n = Math.floor(q); q -= n; x = -14 + q * 160; y = hsh(i * 7.9 + n * 1.3) * 66 - 6 + q * 14 + 2 * Math.sin(q * 7 + i); hl(Math.round(x), Math.round(y), v + 2, '#ffffff', 0.55 + 0.2 * v); if (v === 2) px(Math.round(x) - 1, Math.round(y) - 1, '#ffffff', 0.4); }
  a = pr.hail; for (i = 0; i < 50 * a; i++) { q = t * 0.6 + hsh(i * 4.7); n = Math.floor(q); q = (q - n) / 0.6; x = hsh(i * 7.3 + n * 2.1) * W; v = hsh(i + n * 5) - 0.4; sf = topY(Math.floor(x)); if (sf > 90 || i % 3 === 0) sf = 53 + Math.floor(hsh(i * 3 + n) * 9); if (q < 0.4) y = sf - (0.4 - q) * 130; else if (q < 0.85) { j = (q - 0.4) / 0.45; y = sf - 1 - Math.sin(j * PI) * 8; x += v * 14 * j + (sf > 52 ? S.v * (q - 0.4) : 0); } else { /* then they roll: along the ground, or down the roof and off its edge */ j = q - 0.85; x += v * 14 + (sf > 52 ? S.v * (q - 0.4) + v * 8 * j : 0); y = sf - 1; if (sf < 52) { x += j * 26; n = topY(Math.floor(x)); if (n !== sf) { if (n < sf) continue; y = sf + j * j * 90; if (y > 60) continue; } } } rect(Math.round(x), Math.round(y), 2, 2, '#ffffff'); if (q > 0.4) px(Math.round(x) + 1, Math.round(y) + 1, '#b8cce8'); }
  if (S.ha > 0.02) for (i = 0; i < 90; i++) if (hsh(i * 1.9) < S.ha) { x = Math.round(wrap(hsh(i * 5.7) * PER - V, PER / 5)); if (x < W) { y = 53 + (i * 7) % 11; n = GM[(y - G0) * W + x]; if (n < 9) rect(x, y, i % 3 ? 1 : 2, 1, '#ffffff'); } }
}
function cloudShade(a, tr) { var q, i, d, m, x, y, y0, c = C('#3058a4'), p; for (m = 0; m < 3; m++) { q = Math.round(S.cs + m * 118 - 90); for (i = 0; i < 90; i++) { x = q + i - 24; if (x < 0 || x >= W) continue; y0 = tr ? Math.min(topY(x), 50) : 39; for (y = y0; y < (tr ? 54 : H); y++) { d = i - (y - 30) * 0.8; if (d < 0 || d > 62) continue; d = 0.34 * a * Math.min(1, d / 7, (62 - d) / 7, tr ? 1 : (y - 38) / 5); p = (y * W + x) * 3; fb[p] += (c[0] - fb[p]) * d; fb[p + 1] += (c[1] - fb[p + 1]) * d; fb[p + 2] += (c[2] - fb[p + 2]) * d; } } } }
/* in the fog the lamp and lit windows of another train pass far across the flats, going the other way */
function otherTrain(a) { var x = Math.round(wrap(t * 9 + 22, 175) - 30), c = mix(HZC, mix(SK[0], '#505c88', 0.55), 0.6), i, n = 0.45 + 0.55 * (1 - D), l = mix(HZC, '#ffdc90', n); rect(x + 13, 33, 9, 4, c, a); rect(x + 19, 30, 2, 3, c, a); rect(x + 13, 31, 4, 2, c, a); rect(x, 32, 12, 5, c, a); rect(x - 14, 32, 13, 5, c, a); for (i = 0; i < 6; i++) rect(x - 12 + i * 4 + (i > 2 ? 2 : 0), 33, 2, 2, l, a); rect(x + 22, 33, 2, 2, mix(HZC, '#fff4d0', 0.5 + 0.5 * n), a); glow(x + 23, 34, 8, '#ffd890', 0.5 * a * n); for (i = 0; i < 16; i++) rect(x + 18 - i, 28 - Math.round(Math.sqrt(i) * 0.9), 1, 1 + (i >> 2), c, a * (0.7 - i * 0.03)); }
/* long low banks lying over the land, one behind the train and one before it */
function fogBank(y0, h, sp, a) { var x, y, n, o = Math.floor(t * sp + S.T * 0.3), c = HZC, e; for (y = 0; y < h; y++) { e = 1 - Math.abs(y - h / 2) / (h / 2); for (x = 0; x < W; x++) { n = NT[(((y * 2 + y0) & 127) << 7) | (((x - o) >> 1) & 127)]; if (n + e * 0.55 > 0.78) px(x, y0 + y, c, a); } } }

W3.add({ id: 'dogsled', name: 'Snow Plough Train', how: 'A red steam engine pushes a rotary snow plough through the far north, throwing a tall fan of snow: past a glacier, over a high trestle, by a tiny lit station, across a frozen lake and through snow-laden spruces; it dives into deep drifts, an avalanche runs down a far slope, signals turn green, and northern lights burn over the line at night',
  ev: [{ id: 'meteor', mean: 900, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var a = env(e.p, 0.15, 0.6) * clamp(w1.clear * 2 - 1, 0, 1) * N, i; if (a > 0.02) for (i = 0; i < 12; i++) ep(66 + e.p * 40 - i, 4 + e.p * 8 - i * 0.2, i < 2 ? '#ffffff' : '#b8f0e0', a * (1 - i / 12)); } }],
  draw: function (c, o) {
    var pg = o.page || (o.wx === 'clear' ? (o.wind > 20 ? 'windy' : 'clear') : o.wx), hr = HOUR[o.tod] || 0; if (!SC[pg]) pg = 'clear'; if (!TREES) grow(); t = c.t; dt = Math.min(0.1, c.dt || 0); S = c.st.jds3; step(c, pg, hr, !S); show();
  }
});
function mk(pg, hr) { var i, n, s = { w: {}, pr: {}, h: [1e-9, 1e-9, 1e-9], pg: pg, hr: hr, tw: 99.5, V: OPEN[pg][hr] + 1e-9, V2: OPEN[pg][hr] + 1e-9, T: 1e-9, v: SC[pg].v[hr] + 1e-9, cl: 1e-9, m: {}, rb: 1e-9, rw: 0, rt: 1e-9, fq: 2.5, fa: 1e-9, fn: 0, cs: 50.5, ang: 1e-9, fan: 1e-9, hit: 1e-9, mo: 1e-9, ml: 46 + 1e-9, mh: 1e-9, mt: 3.5 + 6 * hsh(PN.indexOf(pg) * 3.1 + hr * 1.7), bl: 1e-9, rot: 1e-9, st: 1e-9, wh: 1e-9, wt: 5.5, thaw: 1e-9, eh: new Float64Array(35), et: 1e-9, sg: [1e-9, 1e-9], rel: -1, hs: -1, hl: -1, ht: 1e-9, hk: '', av: -9.5, ai: 0, ds: 1e-9, rs: 1e-9, ha: 1e-9, wet: 1e-9, slu: 1e-9, fld: 1e-9, deep: 1e-9, cap: 1e-9, rein: 1, sun: 1 }; for (i = 0; i < 12; i++) s.w[PN[i]] = s.pr[PN[i]] = (PN[i] === pg ? 1 : 0) + 1e-9; s.h[hr] = 1; for (n in CX) s.m[n] = (n.replace('2', '') === pg ? CX[n] : 134) + 1e-9; return s; }
/* how deep the line lies buried; where it is 0 the snow comes in separate drifts (LONG: height, length, pause) or not at all */
var DS = { clear: 0, partly: 0, windy: 0, cloudy: 0, fog: 0, rain: 0, downpour: 0, hail: 0, sleet: 3, snow: 11, lightning: 0, storm: 9 }, LONG = { clear: [10, 125, 2.6], partly: [9, 115, 2.8], windy: [9, 58, 1.3] }, FN = { clear: 1.05, partly: 1, windy: 0.95, cloudy: 0.8, fog: 0.8, rain: 0.5, downpour: 0.4, hail: 0.8, sleet: 1, snow: 1.12, lightning: 0.8, storm: 1 }, RSN = { clear: 2, partly: 2, windy: 0.8, cloudy: 2.6, fog: 2, rain: 0, downpour: 0, hail: 0.6, sleet: 1, snow: 4.4, lightning: 1.6, storm: 3 }, MHT = { snow: 15, storm: 13 }, CPN = { clear: 0.62, partly: 0.6, windy: 0.3, cloudy: 0.85, fog: 0.7, rain: 0.1, downpour: 0, hail: 0.5, sleet: 0.35, snow: 1, lightning: 0.55, storm: 1 };
function go(k, to, up, dn, dly, first) { if (first) S[k] = to + 1e-9; else if (S[k] < to) { if (S.tw > dly) S[k] = Math.min(to, S[k] + dt * up); } else S[k] = Math.max(to, S[k] - dt * dn); return S[k]; }
function step(c, pg, hr, first) {
  var i, n, q, k, a, sum; if (first) S = c.st.jds3 = mk(pg, hr);
  if (S.pg !== pg) { if (/rain|downpour|hail|sleet/.test(S.pg) && S.tw > 6 && (pg === 'clear' || pg === 'partly')) { S.rw = 1; S.rt = 0; } else if (pg !== 'clear' && pg !== 'partly') S.rw = 0; S.pg = pg; S.tw = 0; } S.tw += dt;
  w1 = S.w; pr = S.pr; q = dt / 10; sum = 1e-9; for (i = 0; i < 12; i++) { n = PN[i]; w1[n] = n === pg ? Math.min(1, w1[n] + q) : Math.max(0, w1[n] - q); sum += w1[n]; } for (i = 0; i < 12; i++) w1[PN[i]] /= sum;
  for (i = 0; i < 12; i++) { n = PN[i]; pr[n] = n === pg ? (S.tw > 3.2 ? Math.min(1, pr[n] + dt / 8) : pr[n]) : Math.max(0, pr[n] - dt / 6); }
  for (i = 0; i < 3; i++) S.h[i] = clamp(S.h[i] + (i === hr ? dt : -dt) / 9, 0, 1); q = S.h[0] + S.h[1] + S.h[2]; D = sm(S.h[0] / q); U = sm(S.h[1] / q); N = sm(S.h[2] / q); q = D + U + N; D /= q; U /= q; N /= q;
  wet = go('wet', { rain: 1, downpour: 1, sleet: 0.6, hail: 0.08 }[pg] || 0, 1 / 11, 1 / 13, 4, first); slu = go('slu', pg === 'sleet' ? 1 : 0, 1 / 11, 1 / 11, 5, first); fld = go('fld', pg === 'downpour' ? 1 : 0, 1 / 12, 1 / 12, 5, first); deep = go('deep', pg === 'snow' ? 1 : pg === 'storm' ? 0.7 : 0, 1 / 14, 1 / 12, 5, first); cap = go('cap', CPN[pg], 1 / 16, 1 / 14, 4, first); go('ha', pg === 'hail' ? 1 : 0, 0.1, 1 / 12, 5, first); go('ds', DS[pg], 0.7, 1.5, 4, first); go('thaw', pg === 'rain' || pg === 'downpour' ? 1 : 0, 1 / 13, 1 / 13, 4, first); go('rs', RSN[pg], 0.3, 0.35, 5, first);
  WD = mixw(function (e) { return e.w; }); HZ = mixw(function (e) { return e.z; }); SUN = mixw(function (e) { return e.u; }); MOON = mixw(function (e) { return e.m; });
  SK = [0, 1, 2].map(function (m) { return mixc(function (e) { return [e.s[0][m], e.s[1][m], e.s[2][m]]; }); }); AMB = mixc(function (e) { return e.a; }); DAMB = mixc(function (e) { return e.r; }); LMP = 1e-9; for (i = 0; i < 12; i++) { q = SC[PN[i]].l; LMP += w1[PN[i]] * (q[0] * D + q[1] * U + q[2] * N); }
  HZC = mix(SK[1], SK[2], 0.6); LC = {}; RC = {}; RIM = N > 0.5 ? (w1.clear > 0.5 ? C('#a0f0d0') : C('#d4e4ff')) : mix(SK[2], '#fff0b8', 0.4); RIA = Math.max(U * SUN * 0.9, N * MOON * 0.6, N * w1.clear * 0.5);
  k = U * SUN * 0.75 + N * MOON * 0.3 + N * w1.clear * 0.24; WCL = N > U ? (w1.clear > 0.5 ? [120, 236, 190, k] : [214, 230, 255, k]) : mix(SK[2], '#ffd0b0', 0.35).concat(k); q = N > U ? (w1.clear > 0.5 ? 80 : MX) : SXU; for (i = 0; i < W; i++) { k = (i - q) / (N > U ? 44 : 32); WW[i] = 0.22 + 0.78 * Math.exp(-k * k); }
  if (pg === 'lightning') { S.fq -= dt; if (S.fq <= 0) { S.fn++; S.fq = [6.4, 5.3, 7.6, 5.1, 6.2][S.fn % 5]; S.fa = 0.95; } } S.fa = Math.max(0, S.fa - dt); q = S.fa > 0.6 ? (0.95 - S.fa) / 0.35 : S.fa / 0.6; fl = 0; var sf = S.sfr || (S.sfr = STORMF.make({ id: 'dogsled', x0: 0, x1: 128, y1: 39, top: 2, base: 20, ground: 36, free: [40, 92], light: -1, from: -1, size: 'small', designs: 'AB', haze: 0.35, tint: 0.4 })); STORMF.step(sf, w1.lightning, t); fl = Math.max(fl, sf.flash); if (fl > 0.02) { SK[2] = mix(SK[2], '#fff8f0', fl * 0.35); SK[1] = mix(SK[1], '#e8e4ff', fl * 0.12); RIA = Math.max(RIA, fl); RIM = C('#fffaf0'); for (i = 0; i < 3; i++) AMB[i] = Math.min(255, AMB[i] + 26 * fl); }
  drive(pg, hr, first); plough(pg, first);
  /* avalanche on whichever summit stands clear */ if (S.av >= 0) { S.av += dt; if (S.av > 12) S.av = -22; } else { S.av += dt; if (S.av >= 0) { S.av = -1; if (HZ < 0.3 && !/rain|downpour|sleet|storm/.test(pg)) for (i = 0; i < 7; i++) { q = wrap(PEAK[i][0] - Math.floor(wrap(S.V2 * 0.1, FP)), FP); if (q > FP - 9 || q < 13) { S.ai = i; S.av = 0; } } } }
  /* reindeer come and go only while their shore is out of sight */ q = X0(505); if (q > W + 40 || q < -50) S.rein = /clear|partly|cloudy|lightning/.test(pg) && Math.floor(S.T / PER) % 2 === 0 ? 1 : 0;
  for (n in CX) { q = S.m[n]; if (n === 'thunder' || n === 'storm' || n === 'hail') continue; if (n.replace('2', '') === pg) { if (q > 131) q = S.m[n] = 133; S.m[n] = q + clamp(CX[n] + 4 * Math.sin(t * 0.06 + CX[n]) - q, -13 * dt, 13 * dt); } else if (q < 134) S.m[n] = q > -66 ? q - 13 * dt : 134; }
  S.cs += (S.v + 7) * dt; if (S.cs >= 118) S.cs -= 118; S.rt += dt; q = S.rw && S.rt > 9 && S.rt < 85 && hr === 0; S.rb = clamp(S.rb + (q ? dt / 7 : -dt / 10), 0, 1); q = S.rw && S.rt < 95 && hr === 0; S.sun = clamp(S.sun + (q ? -dt / 3 : dt / 6), 0, 1); RBO = 1 - S.sun;
}
/* the drive: slower in a deep drift; in fog it waits at the red signal, in a dry thunderstorm it stands at the next halt */
function drive(pg, hr, first) {
  var i, d, bd = 1e9, L = pg === 'fog' ? SIGV : pg === 'lightning' ? HALTS : null, dec = pg === 'fog' ? 6 : 9, tv = SC[pg].v[hr], a, x;
  if (S.hk !== pg) { S.hk = pg; S.hs = -1; S.rel = -1; S.hl = -1; S.ht = 0; }
  if (L && S.hs < 0) for (i = 0; i < L.length; i++) { d = wrap(S.V - L[i], PER); if (L[i] === S.hl || (d > 0.6 && d < S.v * S.v / (2 * dec) + 3)) continue; if (d < bd) { bd = d; S.hs = L[i]; S.ht = 0; } }
  d = S.hs >= 0 ? wrap(S.V - S.hs, PER) : -1; if (d > PER - 1) d = 0; if (d >= 0) { if (pg === 'lightning') tv = 52; tv = d < 0.05 ? 0 : Math.min(tv, Math.sqrt(2 * dec * d) + 0.5); }
  if (d < 0) tv *= 1 - 0.3 * S.hit; if (first) S.v = pg === 'lightning' ? 1e-9 : tv; else S.v = S.v < tv ? Math.min(tv, S.v + dt * (pg === 'lightning' ? 8 : 5)) : Math.max(tv, S.v - dt * 13);
  a = S.v * dt; if (d >= 0 && a > d) a = d; if (d === 0) S.v = 0;
  if (d >= 0 && d < 0.05) { S.ht += dt; if (pg === 'fog') { if (S.ht > 4) S.rel = L.indexOf(S.hs); if (S.ht > 6) { S.hl = S.hs; S.hs = -1; } } }
  S.V = wrap(S.V - a, PER); S.V2 -= a; if (S.V2 < -720000) S.V2 += 720000; if (S.V > PER - 1e-6) S.V = 0; S.T += a; if (S.T > 72000) S.T -= 72000; S.ang += a / 6.2; V = Math.floor(S.V + 1e-6) % PER; S.cl += dt * (1 + WD * 3);
  for (i = 0; i < 2; i++) { x = X0(SIGO[i]); d = x > 74 || x < -8 ? 0 : pg === 'fog' ? (S.rel === i || x > 14 ? 1 : 0) : x > 20 ? 1 : 0; if (first) S.sg[i] = d; else S.sg[i] += clamp(d - S.sg[i], -dt / 0.4, dt / 0.4); }
  /* steam: standing at a halt it blows off now and then; the whistle before starting and through the fog */
  x = S.v < 0.5 ? 1 : 0; S.wt -= dt; if (S.wt < -1.4) S.wt = 7; d = wrap(t, 7); a = x && d < 3 ? 1 : pg === 'fog' && S.v > 0.5 && S.v < 9 && S.hl >= 0 ? 0.8 : 0; S.st += clamp(a - S.st, -dt / 0.9, dt / 0.5); a = pg === 'lightning' && x && d > 3.6 && d < 6 ? 1 : pg === 'fog' && (S.ht > 4.6 && S.ht < 5.8 || S.wt < 0) ? 1 : 0; S.wh += clamp(a - S.wh, -dt / 0.6, dt / 0.3);
}
/* snow on the line, wheel and fan. Drifts are put down out of sight and lie still; snow leaves the chute only while there is some in the scoop */
function plough(pg, first) {
  var L = LONG[pg], q, u, len, inn = 0, near = 0, a = 0, w, i;
  if (first && L) { S.ml = L[1]; S.mh = L[0]; S.mo = wrap(V + 12 - L[1], PER); }
  if (!first && S.mh > 0.01 && !L && !MHT[pg]) S.mh = Math.max(0.01, S.mh - dt * 1.4);
  S.mt -= dt; if (S.mt <= 0 && S.mh <= 0.011) { S.mt = 0.4; if (L && S.ds < 1 && S.tw > 3) { len = L[1] * (0.8 + 0.4 * hsh(Math.floor(S.T))); q = V - 8; if (q >= GB && q - len < GB) len = q - GB; if (q > GA - 6 && q < GB) q = GA - 6; /* none on the trestle: the next one waits behind it */ if (len > 30) { S.ml = len; S.mh = L[0]; S.mo = wrap(q - len, PER); } } else if (MHT[pg] && S.tw > 7) { q = wrap(V - 50, PER); if (!(q > GA - 50 && q < GB + 4)) { S.ml = 46; S.mh = MHT[pg]; S.mo = q; } } }
  if (S.mh > 0.011) { u = wrap(V + 50 - S.mo + 300, PER) - 300; if (u < -6) { S.mh = 1e-9; S.mt = L ? L[2] : 9; } else { q = moundH(u); if (q > 1.5) inn = 1; if (u > S.ml && u < S.ml + 48) near = 1; if (u <= S.ml && S.mh > 4) { if (S.ml < 47) a = q > S.mh * 0.3 ? 1 : 0; else if (u > S.ml - 26) a = 0.85; } } }
  S.hit += clamp(a - S.hit, -dt / 1.7, dt / 0.7); if (S.ds > 1.2) inn = 1; if (S.ds > 0.5) near = 1;
  /* with nothing to clear the wheel turns over lazily; at a halt or signal it stands */ w = inn || near ? 1 : S.v > 1 ? 0.15 : 0; if (first && S.ds < 1) S.bl = w; S.bl = first && S.ds > 1 ? 1 : S.bl + clamp(w - S.bl, -dt / 3.2, dt / 1.3); S.rot += dt * 3.6 * S.bl; if (S.rot > 62.8318) S.rot -= 62.8318;
  w = inn && S.bl > 0.5 ? FN[pg] * Math.min(1, 0.35 + Math.max(S.ds, S.mh) / 5) : 0; if (first && S.ds > 1) { S.fan = FN[pg]; for (i = 0; i < 35; i++) S.eh[i] = S.fan; } else S.fan += clamp(w - S.fan, -dt / 0.5, dt / 0.6);
  S.et += dt; while (S.et >= 0.05) { S.et -= 0.05; for (i = 34; i > 0; i--) S.eh[i] = S.eh[i - 1]; S.eh[0] = S.fan; }
}
function tones() { var l = R('#ffffff'), i, k = 0.3 * U * SUN, a = mix(l, mix(SK[2], '#ffffff', 0.35), k + 0.25 * N), b = mix(R('#dfe9fa'), mix(SK[1], SK[2], 0.6), k), d = mix(R('#b9cbee'), SK[1], 0.25), e = mix(R('#cfdcf4'), SK[1], 0.35), s = 0.5 * w1.cloudy, m = R('#7c80a0'); FT3 = [a, b, d, e]; TS = [a, b, d, mix(d, R('#7c8cbc'), 0.45)]; if (s > 0.02) for (i = 0; i < 4; i++) TS[i] = mix(TS[i], m, s * (0.7 + 0.2 * i));
  /* slush and water instead of snow */ if (wet > 0.05) { FT3 = [a, mix(b, mix(SK[1], '#ffffff', 0.3), wet * 0.6), mix(d, mix(SK[1], SK[0], 0.35), wet * 0.6), mix(e, SK[1], wet * 0.5)]; if (slu > 0.05) { i = A('#6c7c94'); FT3 = [mix(FT3[0], i, 0.05 * slu), mix(FT3[1], i, 0.3 * slu), mix(FT3[2], i, 0.75 * slu), mix(FT3[3], i, 0.6 * slu)]; } } }
function show() {
  var i, a, sp = Math.max(11, S.v + 30 * WD); tones(); sky(); rainbow(); farLand(); if (w1.fog > 0.05) otherTrain(w1.fog); if (w1.fog > 0.05) fogBank(27, 14, 3, 0.5 * w1.fog); trees(true); ground(); if (w1.partly * D > 0.02) cloudShade(w1.partly * D, 0); if (S.rein) reindeer(); trees(false); poles(); station(640, 0); station(150, 1); station(1010, 2); signal(0); signal(1); if (w1.fog > 0.05) fogBank(34, 13, 5, 0.42 * w1.fog); drift(false);
  track(); shadows(); pools(); ahead(); beam(1); plume(94, 20, 54, 2.3, 0.28, clamp(8 + 40 / (sp + 6) - 5 * WD, 3, 10), clamp(sp * 0.35, 4, 22), sp, 7, 1); plume(83, 21, 22, 0.8, 0.12, clamp(5 - 3 * WD, 1, 5), 7, sp, 90, 0.85);
  train(); if (w1.partly * D > 0.02) cloudShade(w1.partly * D, 1); lamp(); spray(); steam(); fan(); if (WD > 0.4 && S.fan > 0.05) blown(); beam(0.4); burst(); mirror(); drift(true); if (w1.fog > 0.05) fogBank(52, 12, 8, 0.3 * w1.fog);
  falling();
}
})(Math);
