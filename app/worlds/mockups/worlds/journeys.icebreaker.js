/* Icebreaker: a mighty red ship goes right through a frozen sea, seen from the side and a little from ahead, the ice in true perspective (every row of it glides at its own speed).
   Nobody is seen. The bow rides up on the pack, a star of cracks runs ahead, plates snap and stand up with blue bellies, black water with drifting plates stays behind.
   Passing, each layer at its own speed: dark peaks and a glacier front, icebergs with caves (they calve), a lonely red hut, ridges, leads that split the whole pack, a whale coming up for breath.
   clear sun dogs, glitter | low rose sun, violet shadows | green aurora, searchlights      partly cloud shadows and light on blue leads      windy open leads, snow snakes
   cloudy grey iceberg alley      fog sea smoke, searchlights      rain blue melt pools | downpour flooded ice, water off every deck      hail white balls on decks and ice
   sleet glazed hull, icicles      snow deep snow on roofs, crane and bow, it slides off      lightning far thundercloud over the open sea      storm blizzard, two cones of light */
(function (Math) {
var cx0 = 0, cy0 = 0, cx1 = 128, cy1 = 64;
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function hsh(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mix(a, b, t) { if (typeof a === 'string') a = C(a); if (typeof b === 'string') b = C(b); return [(a[0] + (b[0] - a[0]) * t + 0.5) | 0, (a[1] + (b[1] - a[1]) * t + 0.5) | 0, (a[2] + (b[2] - a[2]) * t + 0.5) | 0]; }
function scl(c, k) { if (typeof c === 'string') c = C(c); return [clamp((c[0] * k + 0.5) | 0, 0, 255), clamp((c[1] * k + 0.5) | 0, 0, 255), clamp((c[2] * k + 0.5) | 0, 0, 255)]; }
function rect(x, y, w, h, c, a) {
  if (typeof c === 'string') c = C(c);
  var x0 = Math.floor(x), y0 = Math.floor(y), x1 = x0 + Math.ceil(w), y1 = y0 + Math.ceil(h), i, j, p, r = c[0], g = c[1], b = c[2];
  if (x0 < cx0) x0 = cx0; if (y0 < cy0) y0 = cy0; if (x1 > cx1) x1 = cx1; if (y1 > cy1) y1 = cy1;
  if (a === undefined || a >= 1) { for (j = y0; j < y1; j++) for (i = x0, p = (j * W + x0) * 3; i < x1; i++, p += 3) { fb[p] = r; fb[p + 1] = g; fb[p + 2] = b; } }
  else if (a > 0) for (j = y0; j < y1; j++) for (i = x0, p = (j * W + x0) * 3; i < x1; i++, p += 3) { fb[p] += (r - fb[p]) * a; fb[p + 1] += (g - fb[p + 1]) * a; fb[p + 2] += (b - fb[p + 2]) * a; }
}
function px(x, y, c, a) {
  x = Math.floor(x); y = Math.floor(y); if (x < cx0 || x >= cx1 || y < cy0 || y >= cy1) return; if (typeof c === 'string') c = C(c); var p = (y * W + x) * 3;
  if (a === undefined || a >= 1) { fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; } else if (a > 0) { fb[p] += (c[0] - fb[p]) * a; fb[p + 1] += (c[1] - fb[p + 1]) * a; fb[p + 2] += (c[2] - fb[p + 2]) * a; }
}
function hl(x, y, w, c, a) { rect(x, y, w, 1, c, a); }
function vl(x, y, h, c, a) { rect(x, y, 1, h, c, a); }
function disc(cx, cy, r, c, a) { var rr = r * r + r * 0.6, j, i; for (j = -r; j <= r; j++) { i = r; while (i * i + j * j > rr) i--; rect(cx - i, cy + j, i * 2 + 1, 1, c, a); } }
/* a stroke of even thickness w (whole pixels), any slope */
function dl(x0, y0, x1, y1, c, w, a) { x0 = Math.round(x0); y0 = Math.round(y0); x1 = Math.round(x1); y1 = Math.round(y1); var n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1), i; for (i = 0; i <= n; i++) rect(Math.round(x0 + (x1 - x0) * i / n), Math.round(y0 + (y1 - y0) * i / n), w || 1, 1, c, a); }
function glow(cx, cy, r, col, a) {
  if (a < 0.02) return; col = C(col); cx = Math.round(cx); cy = Math.round(cy); var i, j, d, x, y, p, r2 = r * r;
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

var HY = 31, WL = 53, PER = 1200, CX = 60, HOUR = { day: 0, dusk: 1, night: 2 }, SUX = 117, SUY = 27, MX = 112, MY = 18, BOW = 77;
/* s sky top, middle, horizon by day, dusk, night; a light on ice; r light on the ship; l lamps; v speed; t how far the leads are open; z haze; u sun; m moon; w wind to the right; x where the stern is on screen; b searchlights */
var SC = {
  clear: { s: [['#2c90dc', '#84d0f0', '#fff4dc'], ['#3c4c90', '#d8809c', '#ffd094'], ['#0c1c4c', '#1c4c78', '#4c9c9c']], a: ['#ffffff', '#dcb0c4', '#6c94c4'], r: ['#ffffff', '#f4c4b4', '#a4acd8'], l: [0, 0.6, 0.8], v: [14, 13, 12], t: 7, z: 0, u: 1, m: 0, w: -0.2, x: 16, b: [0, 0, 0.7] },
  partly: { s: [['#4c98e0', '#a4d4f8', '#f4f8f0'], ['#2c7c98', '#9cccb8', '#ffe49c'], ['#183470', '#3c68ac', '#98bce0']], a: ['#fbfdff', '#bcc4b8', '#7494cc'], r: ['#ffffff', '#ecd4b0', '#a0b0dc'], l: [0, 0.6, 0.7], v: [13, 12, 11], t: 22, z: 0.02, u: 0.95, m: 1, w: 0.12, x: 20, b: [0, 0, 0] },
  windy: { s: [['#1c84d0', '#5cc0ec', '#d4f4ec'], ['#3c3c84', '#8c6cb4', '#ff9c8c'], ['#0c2c58', '#28649c', '#90c8dc']], a: ['#ffffff', '#c09cc8', '#70a0c8'], r: ['#ffffff', '#ecb4b8', '#98b4dc'], l: [0, 0.6, 0.7], v: [15, 14, 13], t: 62, z: 0, u: 1, m: 1, w: -1, x: 12, b: [0, 0, 0] },
  cloudy: { s: [['#a8b4c8', '#c4ced8', '#e4e8e4'], ['#54607c', '#948ea0', '#e8b890'], ['#303850', '#505c80', '#8c94b4']], a: ['#dce6ee', '#a49cac', '#6c7ca0'], r: ['#e8ecf0', '#ccbcbc', '#949cbc'], l: [0.1, 0.9, 1], v: [12, 11, 11], t: 14, z: 0.05, u: 0, m: 0, w: -0.15, x: 16, b: [0, 0, 0.4] },
  fog: { s: [['#bcd0d8', '#d4e2e6', '#e8f0ec'], ['#a07468', '#d0a484', '#f4d4a0'], ['#2c4c60', '#4c7484', '#80a8a8']], a: ['#e0ecf0', '#c0987c', '#6890a0'], r: ['#e4ecee', '#dcb894', '#88a8b4'], l: [0.75, 0.95, 1], v: [8, 8, 8], t: 34, z: 0.6, u: 0, m: 0, w: -0.03, x: 13, b: [0.8, 0.9, 1] },
  rain: { s: [['#7884ac', '#9ca8c8', '#ccd4e4'], ['#3c3c6c', '#6c6c98', '#b8a4b4'], ['#1c2450', '#3c4880', '#6c80b0']], a: ['#ccd6e6', '#9894b8', '#6878b0'], r: ['#ccd4e4', '#aca4c4', '#8890c4'], l: [0.75, 1, 1], v: [11, 10, 10], t: 8, z: 0.14, u: 0, m: 0, w: -0.2, x: 16, b: [0, 0, 0.3] },
  downpour: { s: [['#64909c', '#88b0b4', '#bcd4cc'], ['#2c4c5c', '#4c7c80', '#94b09c'], ['#143444', '#2c5c68', '#5c9494']], a: ['#b4d0d0', '#7ca49c', '#548894'], r: ['#c0d4d0', '#9cb4a4', '#7ca0a8'], l: [0.7, 1, 1], v: [10, 9, 9], t: 14, z: 0.2, u: 0, m: 0, w: -0.04, x: 18, b: [0, 0.3, 0.5] },
  hail: { s: [['#5c7cd0', '#a4c8f4', '#fffce8'], ['#44386c', '#8c7894', '#f8d07c'], ['#20305c', '#4c70a4', '#a8d4e4']], a: ['#f0f6fc', '#b8a498', '#7098bc'], r: ['#f4faff', '#e0c098', '#90acc8'], l: [0, 0.8, 0.8], v: [13, 12, 12], t: 12, z: 0, u: 0.7, m: 0.7, w: -0.25, x: 14, b: [0, 0, 0] },
  sleet: { s: [['#8c98a0', '#a8b4b8', '#ccd4cc'], ['#4c5060', '#7c7c84', '#d0a888'], ['#2c3440', '#4c5868', '#808c94']], a: ['#b8c8cc', '#8c8488', '#687884'], r: ['#ccd6d8', '#b8aca4', '#8c98a4'], l: [0.6, 1, 1], v: [9, 9, 9], t: 20, z: 0.14, u: 0, m: 0, w: -0.4, x: 14, b: [0, 0, 0.3] },
  snow: { s: [['#b8c4dc', '#d4dcec', '#f8f0e8'], ['#50508c', '#9c94c0', '#ffd0c0'], ['#203868', '#4870a4', '#98b8dc']], a: ['#f2f4fa', '#a49cc8', '#7490c4'], r: ['#f0f2f6', '#c4b4cc', '#94a4cc'], l: [0.62, 1, 1], v: [10, 10, 9], t: 2, z: 0.12, u: 0, m: 0, w: -0.05, x: 21, b: [0, 0, 0.4] },
  lightning: { s: [['#58a0e8', '#b0dcf8', '#fffbe0'], ['#50245c', '#b4547c', '#ffac7c'], ['#1c2060', '#4c50a0', '#b0a8dc']], a: ['#e0ecfc', '#b87c98', '#7c78bc'], r: ['#f8faff', '#e8acac', '#a8a4e0'], l: [0, 0.6, 0.6], v: [9, 8, 8], t: 18, z: 0, u: 0, m: 0, w: 0, x: 2, b: [0, 0, 0] },
  storm: { s: [['#4c6480', '#7088a0', '#b4c8d0'], ['#3c4458', '#706c7c', '#d09480'], ['#1c3048', '#34546c', '#7098a8']], a: ['#98acc0', '#8c8490', '#5c7c98'], r: ['#b4c4d4', '#b8a4a0', '#84a0b4'], l: [0.75, 1, 1], v: [8, 8, 8], t: 34, z: 0.34, u: 0, m: 0, w: -1.2, x: 18, b: [0.9, 1, 1] }
};
var PN = Object.keys(SC);
var D, U, N, S, t, dt, w1, pr, SK, AMB, DAMB, LMP, HZ, HZC, SUN, MOON, WD, LC, RC, RIM, RIA, WCL, fl, FN, TOPL, wet, slu, fld, cap, sea, TH, CAM, SX, PY = new Int8Array(128), WW = new Float64Array(128);

function mixw(f) { var r = 1e-9, i, v; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) r += f(SC[PN[i]]) * v; return r; }
function mixc(f) { var r = 1e-7, g = 1e-7, b = 1e-7, i, j, v, e, q, hw = [D, U, N], c; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) { e = f(SC[PN[i]]); for (j = 0; j < 3; j++) if ((q = hw[j] * v)) { c = C(e[j]); r += c[0] * q; g += c[1] * q; b += c[2] * q; } } return [r, g, b]; }
/* ice and land: light of the hour, then haze by distance (z 0 near, 1 far) */
function A(col, z) { var k = z || 0, m = LC[k] || (LC[k] = {}), e = m[col]; if (e) return e; e = C(col); return (m[col] = mix([e[0] * AMB[0] / 255, e[1] * AMB[1] / 255, e[2] * AMB[2] / 255], HZC, clamp(HZ * (0.3 + 0.7 * k) + k * 0.3, 0, 0.95))); }
/* ship, people, animals: light of the hour plus lamplight L */
function R(col, L) { var k = L ? Math.round(L * 8) : 0, m = RC[k] || (RC[k] = {}), e = m[col]; if (e) return e; e = C(col); var l = k / 8 * LMP; return (m[col] = [Math.min(255, e[0] * (DAMB[0] / 255 + 0.5 * l) + 1e-7), Math.min(255, e[1] * (DAMB[1] / 255 + 0.34 * l) + 1e-7), Math.min(255, e[2] * (DAMB[2] / 255 + 0.12 * l) + 1e-7)]); }
function gust(x) { var u = (t * 40 - x) / 190, n = Math.floor(u); u -= n; return clamp(0.3 + (0.5 + 0.35 * hsh(n * 3.1)) * (u < 0.3 ? sm(u / 0.3) : sm((1 - u) / 0.6)), 0, 1); }
function tone3(d, u, n) { var o = [], i, a, b, c; for (i = 0; i < d.length; i++) { a = C(d[i]); b = C(u[i]); c = C(n[i]); o.push([a[0] * D + b[0] * U + c[0] * N, a[1] * D + b[1] * U + c[1] * N, a[2] * D + b[2] * U + c[2] * N]); } return o; }
function inPoly(p, x, y) { var i, j, r = false; for (i = 0, j = p.length - 2; i < p.length; j = i, i += 2) if ((p[i + 1] > y) !== (p[j + 1] > y) && x < (p[j] - p[i]) * (y - p[i + 1]) / (p[j + 1] - p[i + 1]) + p[i]) r = !r; return r; }

/* ---------- grown once ---------- */
/* every row of ice has its own length, so nothing has to be sampled down: ED distance to the crack, TN tone of the ice, PL how wet it must be for a melt pool, WV ripples */
var RR = new Float64Array(64), RL = new Int32Array(64), ED = null, TN = [], PL = [], WV = [], BERG = null, RIDGE = null, CLD = null, TM = null;
function growIce() {
  var G = 75, nx = PER / G, nz = 9, PX = [], PZ = [], i, j, y, x, X, Z, a, b, d, d1, d2, id, q, e, n, k, r; ED = [];
  for (j = 0; j < nz; j++) for (i = 0; i < nx; i++) { PX.push((i + 0.12 + 0.76 * hsh(i * 7.1 + j * 31.7)) * G); PZ.push((j + 0.12 + 0.76 * hsh(i * 11.3 + j * 57.1 + 3)) * G); }
  for (y = 32; y < 64; y++) {
    r = RR[y] = (y - HY) / (WL - HY); n = RL[y] = Math.round(PER * r); ED[y] = new Uint8Array(n); TN[y] = new Uint8Array(n); PL[y] = new Uint8Array(n); WV[y] = new Uint8Array(n); Z = y > 44 ? (64 - y) * 9.4 : 188 + (44 - y) * 17;
    for (x = 0; x < n; x++) { X = x / n * PER; d1 = d2 = 1e9; id = 0; i = Math.floor(X / G); j = Math.floor(Z / G);
      for (b = -1; b < 2; b++) for (a = -1; a < 2; a++) { k = wrap(j + b, nz) * nx + wrap(i + a, nx); q = PX[k] + (i + a - wrap(i + a, nx)) * G - X; e = PZ[k] + (j + b - wrap(j + b, nz)) * G - Z; d = Math.sqrt(q * q + e * e); if (d < d1) { d2 = d1; d1 = d; id = k; } else if (d < d2) d2 = d; }
      d = d2 - d1 + 5 * (np(X, 12, y >> 1, PER) - 0.5); if (y < 37) d = 30 * np(X, 200, y + 5, PER) + 10 * (np(X, 100, y >> 1, PER) - 0.5) - 3; ED[y][x] = clamp(Math.round(d * 3.4), 1, 255);
      q = hsh(id * 1.9 + 4); k = q > 0.55 ? 0 : q > 0.2 ? 1 : 2; q = np(X, 100, 40 + (y >> 1), PER) * 0.7 + np(X, 50, 60 + (y >> 1), PER) * 0.3; if (q > 0.68) k = Math.max(0, k - 1); else if (q < 0.27) k = Math.min(3, k + 1); TN[y][x] = k;
      PL[y][x] = y < 37 ? 255 : clamp(Math.round(120 - d * 2.6 + hsh(id * 2.3 + 1) * 60 + 26 * (np(X, 40, 90 + (y >> 1), PER) - 0.5)), 1, 255);
      q = np(X, y < 44 ? 60 : 24, 200 + y, PER) * 0.75 + np(X, 8, 240 + y, PER) * 0.25; WV[y][x] = q > 0.64 ? 2 : q < 0.38 ? 1 : 0; }
  }
}
/* icebergs built of flat faces: [tone, x,y, x,y ...]; 1 lit 2 pale 3 shade 4 deep 5 blue ice 6 cave */
var BG = [
  { w: 46, h: 16, p: [[2, 0, 16, 1, 5, 9, 2, 38, 0, 44, 3, 46, 16], [1, 1, 5, 9, 2, 38, 0, 44, 3, 30, 4, 12, 5], [3, 0, 16, 1, 5, 7, 5, 8, 16], [3, 16, 16, 17, 9, 20, 6, 22, 16], [3, 33, 16, 32, 8, 35, 5, 37, 16], [5, 9, 16, 10, 11, 13, 9, 16, 11, 17, 16], [6, 11, 16, 12, 12, 14, 11, 15, 16], [5, 24, 16, 25, 9, 28, 7, 31, 10, 32, 16], [6, 26, 16, 27, 10, 29, 9, 30, 16], [5, 0, 16, 0, 14, 46, 14, 46, 16]] },
  { w: 36, h: 18, p: [[2, 0, 18, 4, 10, 9, 8, 14, 1, 18, 4, 22, 9, 28, 7, 32, 12, 36, 18], [3, 0, 18, 4, 10, 9, 8, 14, 1, 13, 8, 10, 13, 11, 18], [1, 14, 1, 18, 4, 22, 10, 20, 14, 15, 10], [3, 22, 9, 28, 7, 26, 13, 23, 18, 19, 18], [1, 28, 7, 32, 12, 34, 16, 28, 13], [5, 0, 18, 1, 16, 35, 16, 36, 18]] },
  { w: 34, h: 15, p: [[2, 0, 15, 2, 8, 24, 0, 31, 2, 34, 15], [1, 2, 8, 24, 0, 31, 2, 22, 5, 8, 9], [3, 0, 15, 2, 8, 8, 9, 10, 15], [4, 20, 15, 22, 5, 25, 5, 24, 15], [5, 12, 15, 13, 11, 16, 9, 19, 12, 19, 15], [6, 14, 15, 15, 11, 17, 12, 17, 15], [5, 0, 15, 0, 13, 34, 13, 34, 15]] },
  { w: 44, h: 19, p: [[2, 0, 19, 2, 9, 7, 3, 13, 1, 18, 5, 27, 6, 34, 4, 40, 8, 44, 19, 32, 19, 31, 13, 27, 10, 23, 11, 20, 19], [1, 7, 3, 13, 1, 18, 5, 17, 11, 11, 9], [3, 0, 19, 2, 9, 7, 3, 9, 10, 8, 19], [1, 27, 6, 34, 4, 40, 8, 34, 10], [5, 19, 19, 20, 12, 25, 9, 31, 12, 32, 16, 30, 13, 27, 10, 23, 11, 21, 19], [3, 40, 8, 44, 19, 38, 19], [5, 0, 19, 1, 17, 21, 17, 21, 19], [5, 32, 19, 32, 17, 43, 17, 44, 19]] },
  { w: 26, h: 9, p: [[2, 0, 9, 2, 4, 12, 1, 20, 2, 26, 9], [1, 2, 4, 12, 1, 20, 2, 12, 4], [3, 0, 9, 2, 4, 6, 4, 7, 9], [3, 17, 9, 18, 4, 21, 9], [5, 0, 9, 0, 8, 26, 8, 26, 9]] }
];
function growPoly(o) { var m = new Uint8Array(o.w * o.h), x, y, i; for (i = 0; i < o.p.length; i++) { var q = o.p[i].slice(1); for (y = 0; y < o.h; y++) for (x = 0; x < o.w; x++) if (inPoly(q, x + 0.5, y + 0.5)) m[y * o.w + x] = o.p[i][0]; } return { w: o.w, h: o.h, m: m }; }
function growRidge(w, h, sd) {
  var m = new Uint8Array(w * h), i, n = Math.round(w / 4), x, y, cx, an, l, th, c, s, u, v, hh; for (i = 0; i < n; i++) { cx = (i + 0.5) / n * (w - 8) + 4; hh = h * (0.35 + 0.65 * Math.sin((i + 0.6) / n * PI)) * (0.6 + 0.4 * hsh(i + sd)); an = (hsh(i * 3.3 + sd) - 0.5) * 2.1 + (i < n / 2 ? 0.5 : -0.5); l = hh * 0.95; th = 1.5 + 1.2 * hsh(i * 5.1 + sd); c = Math.cos(an); s = Math.sin(an);
    for (y = 0; y < h; y++) for (x = 0; x < w; x++) { u = (x - cx) * c + (y - h) * s; v = -(x - cx) * s + (y - h) * c; if (v < 1 && v > -l && Math.abs(u) < th * 1.5) m[y * w + x] = v < -l + 1.4 ? 1 : u * (c > 0 ? 1 : -1) > th * 0.3 ? 1 : u > -th * 0.5 ? 2 : hsh(i * 7 + sd) > 0.6 ? 5 : 3; } }
  for (x = 1; x < w - 1; x++) { m[(h - 1) * w + x] = m[(h - 1) * w + x] || 2; } return { w: w, h: h, m: m };
}
function growCloud(o) {
  var w = o.w, h = o.h, m = new Uint8Array(w * h), x, y, i, b, q, top, k, e, g, z = o.z || 1;
  for (i = 0; i < o.b.length; i++) { b = o.b[i]; for (x = 0; x < w; x++) { q = (x - b[0]) / b[1]; if (q < -1 || q > 1) continue; k = Math.pow(1 - Math.pow(Math.abs(q), 2.6), 0.62); k = Math.round(k * 5 + 1.1 * (n1(x / (3.2 * z), o.s + i * 7) - 0.5)) / 5; top = b[3] - (b[3] - b[2]) * k + 1.8 * (n1(x / 2.1, o.s + i * 3) - 0.5); e = b[3] + 1.6 * (n1(x / 4.3, o.s + 50 + i) - 0.5) + (n1(x / 1.6, o.s + 60) - 0.5); for (y = Math.max(0, Math.round(top)); y <= e && y < h; y++) { g = (y - top) / Math.max(3, b[3] - b[2]) + q * 0.32 * (o.l || -1) + 0.34 * (n2(x / (5 * z), y / 2.4, o.s + 30 + i) - 0.5); m[y * w + x] = e - y < 1.6 ? 5 : g < 0.14 ? 1 : g < 0.4 ? 2 : g < 0.68 ? 3 : 4; } } }
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) if ((q = m[y * w + x])) { k = 0; for (i = 0; i < 4; i++) { g = x + [1, -1, 0, 0][i]; e = y + [0, 0, 1, -1][i]; if (g >= 0 && g < w && e >= 0 && e < h && m[e * w + g]) k++; } if (k < 2) m[y * w + x] = 0; }
  return { w: w, h: h, m: m };
}
function growFront(o) {
  var w = o.w, h = o.h, m = new Uint8Array(w * h), x, y, b, q, f = function (x, y) { return n2(x / 19 + y * 0.06, y / 6.5, o.s) + 0.42 * n2(x / 8 - y * 0.08, y / 3.4, o.s + 9); }, g;
  for (x = 0; x < w; x++) { b = poly(o.e, x) + 3.4 * (n1(x / 6.5, o.s + 3) - 0.5) + 2 * (n1(x / 2.3, o.s + 4) - 0.5); for (y = 0; y <= b && y < h; y++) { g = b - y; q = 2.9 - 6.5 * (f(x + 2.4, y - 1.6) - f(x, y)) * -1 - 0; q += g < 2 ? 1.5 : g < 5 ? 0.7 : g < 9 ? 0 : -0.3; m[y * w + x] = clamp(Math.round(q), 1, 5); } }
  return { w: w, h: h, m: m };
}
var CS = {
  partly: { w: 40, h: 13, s: 5, b: [[11, 10, 5, 10], [29, 10, 4, 10.4], [20, 12, 1, 10]] },
  partly2: { w: 44, h: 10, s: 19, b: [[30, 12, 3, 7.4], [16, 14, 1, 7]] },
  windy: { w: 60, h: 9, s: 29, z: 1.6, b: [[26, 25, 3, 6.4], [42, 17, 1, 5], [12, 11, 4, 7]] },
  windy2: { w: 40, h: 6, s: 41, z: 1.6, b: [[24, 15, 1, 4], [10, 9, 2, 4.6]] },
  hail: { w: 100, h: 26, s: 61, e: [[0, -3], [9, 5], [20, 9], [34, 11], [46, 17], [66, 20], [80, 15], [90, 13], [100, 9]] },
  storm: { w: 150, h: 30, s: 83, e: [[0, 14], [22, 17], [40, 23], [66, 26], [84, 21], [104, 19], [116, 11], [132, 7], [150, 8]] }
};
var CPX = { partly: 85, partly2: 4, windy: 62, windy2: 8, hail: 34, storm: -10 }, CPY = { partly: 1, partly2: 15, windy: 3, windy2: 21, hail: -1, storm: -1 };
function grow() { var n; growIce(); BERG = BG.map(growPoly); RIDGE = [growRidge(26, 7, 3), growRidge(18, 5, 9), growRidge(34, 9, 17), growRidge(22, 6, 29), growRidge(30, 6, 37)]; CLD = {}; for (n in CS) CLD[n] = CS[n].e ? growFront(CS[n]) : growCloud(CS[n]); }

/* ---------- sky ---------- */
function stamp(o, x0, y0, T, a, y9) { var w = o.w, m = o.m, x, y, v, c, p, xa = Math.max(0, -x0), xb = Math.min(w, W - x0), yb = Math.min(o.h, (y9 || H) - y0); if (xa >= xb || a < 0.02) return; for (y = Math.max(0, -y0); y < yb; y++) for (x = xa; x < xb; x++) { if (!(v = m[y * w + x])) continue; c = T[v - 1]; p = ((y0 + y) * W + x0 + x) * 3; if (a >= 1) { fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; } else { fb[p] += (c[0] - fb[p]) * a; fb[p + 1] += (c[1] - fb[p + 1]) * a; fb[p + 2] += (c[2] - fb[p + 2]) * a; } } }
var EDG = { cloudy: [[0, 12], [44, 16], [86, 11], [128, 15]], rain: [[0, 23], [36, 19], [80, 23], [128, 18]], downpour: [[0, 26], [70, 28], [128, 25]], sleet: [[0, 19], [40, 24], [80, 17], [128, 22]], snow: [[0, 19], [50, 14], [100, 18], [128, 15]] };
function sheet(n, a, c, c2, amp, sk) {
  var p = EDG[n], x, y, u, i, q, h, l, sd = amp * 7; if (a < 0.02) return; h = (1 - sm(a)) * 32; for (x = 0; x < W; x++) { q = (x - S.cl * 1.6) / 17; y = Math.round(poly(p, x) + amp * (n1(q, sd) - 0.5) + 2 * (n1(q * 4.3, sd + 1) - 0.5) - h); if (y < 1) continue; vl(x, 0, y, c); u = Math.round(1.6 + 2.6 * n1(q * 0.8, sd + 3)); vl(x, Math.max(0, y - u), Math.min(u, y), c2); }
  for (i = 0; i < 3; i++) { l = 50 + 34 * hsh(i * 3 + sd); q = wrap(i * 71 + hsh(sd + i) * 40 + S.cl * (0.8 + 0.6 * hsh(i * 7)), 220) - 88; y = 3 + hsh(i * 5.3 + sd) * 10; for (x = 0; x < l; x++) { p = 2.8 * Math.pow(Math.sin(x / l * PI), 0.8) * (0.35 + n1(x / 9, i + sd)); if (p > 0.6) vl(Math.round(q + x), Math.round(y - h), Math.round(p), sk, 0.5 * a); } }
}
function sky() {
  var y, x, q, c, i, a, n, T, r; for (y = 0; y < HY + 2; y++) { q = y / HY * 2; c = q < 1 ? mix(SK[0], SK[1], q) : mix(SK[1], SK[2], Math.min(1, q - 1)); hl(0, y, W, c); }
  a = N * clamp(w1.clear + w1.partly * 0.6 + w1.windy * 0.9 + w1.hail * 0.3 + w1.lightning * 0.25, 0, 1); if (a > 0.05) for (i = 0; i < 36; i++) px(Math.floor(hsh(i * 17.3 + 5) * W), Math.floor(hsh(i * 23.7 + 8) * 25), i % 6 ? '#c0c8f8' : '#ffffff', a * (0.3 + 0.4 * hsh(i * 3) + 0.12 * Math.sin(t * 0.7 + i)));
  a = SUN * (1 - N) * (1 - sm(w1.lightning * 2)); q = sm(U + N); x = Math.round(lerp(103, SUX, q)); y = Math.round(lerp(17, SUY, q) - 44 * sm(S.rb * 1.6) + N * 14 + (1 - clamp((SUN - 0.3) * 2.5, 0, 1)) * (U > 0.5 ? 14 : -40)); r = 3 + Math.round(2 * U);
  if (a > 0.02) { glow(x, y, U > 0.3 ? 32 : 16, mix('#fff4c4', mix(SK[2], '#ffa040', 0.6), U), (0.3 + 0.16 * U) * a); disc(x, y, r, mix(SK[2], '#fffce0', clamp(a * 1.3, 0, 1))); }
  if (S.dg > 0.02 && a > 0.3) sundog(x, y, S.dg * a * w1.clear);
  if (N * MOON > 0.03) { y = MY + Math.round((1 - N) * 22); glow(MX, y, 16, '#98b8f4', 0.36 * N * MOON * (1 - sm(w1.lightning * 2))); disc(MX, y, 4, mix(SK[1], '#fffbe8', clamp(MOON * 1.2, 0, 1)), (1 - sm(w1.lightning * 2))); if (MOON > 0.6 && w1.lightning < 0.2) { rect(MX, y - 2, 2, 2, '#e0dccc'); rect(MX - 2, y + 1, 2, 1, '#e0dccc'); } }
  if (w1.clear * N > 0.03) aurora(w1.clear * N);
  T = null; for (i = 0; i < 4; i++) { n = ['partly', 'partly2', 'windy', 'windy2'][i]; q = S.m[n]; if (q > 131 || q < -68) continue; T = T || [mix(mix('#ffffff', mix(SK[2], '#ffffff', 0.35), U), mix(SK[2], '#ffffff', 0.35), N), mix(mix('#f0f8ff', mix(SK[2], SK[1], 0.35), U), mix(SK[2], SK[1], 0.2), N), mix(mix('#d8e8f8', mix(SK[1], SK[2], 0.2), U), mix(SK[1], SK[2], 0.45), N), mix(mix('#bcd8f0', mix(SK[1], SK[0], 0.3), U), mix(SK[1], SK[0], 0.1), N), mix(mix('#a8c8ea', mix(SK[1], SK[0], 0.5), U), mix(SK[1], SK[0], 0.35), N)]; stamp(CLD[n], Math.round(q), CPY[n], T, 1); }
  sheet('cloudy', w1.cloudy, mix(SK[0], SK[1], 0.25), mix(SK[0], SK[2], 0.42), 4, mix(SK[1], SK[2], 0.35)); sheet('sleet', w1.sleet, mix(SK[0], SK[1], 0.15), mix(SK[0], SK[2], 0.3), 5, mix(SK[0], '#38444c', 0.18)); sheet('rain', w1.rain, mix(SK[0], SK[1], 0.2), mix(SK[0], SK[2], 0.22), 3.4, mix(SK[0], '#202850', 0.2)); sheet('downpour', w1.downpour, mix(SK[0], SK[1], 0.25), mix(SK[0], SK[2], 0.2), 2, mix(SK[0], SK[1], 0.6)); sheet('snow', w1.snow, mix(SK[0], SK[1], 0.4), mix(SK[1], SK[2], 0.35), 2.7, mix(SK[1], SK[2], 0.3));
  a = w1.hail; if (a > 0.02) stamp(CLD.hail, CPX.hail + Math.round((1 - sm(a)) * 96), CPY.hail, [mix(SK[1], SK[2], 0.62), mix(SK[1], SK[2], 0.28), mix(SK[0], SK[1], 0.62), mix(SK[0], SK[1], 0.25), mix(SK[0], '#404c80', 0.35)], 1);
  a = w1.storm; if (a > 0.02) { q = Math.round((1 - sm(a)) * 34); rect(0, 0, W, Math.max(0, 5 - q), mix(SK[0], '#202c38', 0.12)); stamp(CLD.storm, CPX.storm + Math.round(3 * Math.sin(t * 0.07)), CPY.storm - q, [mix(SK[0], SK[2], 0.4), mix(SK[0], SK[1], 0.55), mix(SK[0], SK[1], 0.2), mix(SK[0], '#203038', 0.12), mix(SK[0], '#182830', 0.35)], 1); }
}
function sundog(x, y, a) { var i, k, q; for (k = -1; k < 2; k += 2) { rect(x + k * 17 - 1, y - 2, 3, 5, '#fff0d8', 0.35 * a); rect(x + k * 17, y - 3, 1, 7, '#fff4dc', 0.5 * a); rect(x + k * 17, y - 1, 1, 3, '#fffae8', 0.8 * a); } for (i = 0; i < 40; i++) { q = -PI + i / 39 * PI; px(x + Math.cos(q) * 17, y + Math.sin(q) * 17, '#ffffff', 0.32 * a); } }
/* northern lights: tall rays fanning out from one place below the horizon, green at the foot, violet above, slowly walking along the fan */
function aurora(a) {
  var x, y, p, dx, an, d, ray, f0, f1, k, g, cy = 66, cx = 70, r, C0 = new Float64Array(3); for (y = 0; y <= HY; y++) for (x = 0; x < W; x++) { dx = x - cx; d = cy - y; an = dx / d; f0 = 37 + 4.4 * Math.sin(an * 3.1 + t * 0.11) + 1.6 * Math.sin(an * 8 - t * 0.14); if (d < f0) continue; ray = n1(an * 6 + 40 + t * 0.14, 3) * 0.62 + n1(an * 17 + 40 - t * 0.22, 4) * 0.38; f1 = 20 + 21 * n1(an * 2.6 + 30 - t * 0.07, 5); k = (d - f0) / f1; if (k > 1) continue; g = a * Math.pow(ray, 1.25) * 1.3 * (k < 0.16 ? k / 0.16 : Math.pow(1 - k, 0.8)) * (1 - 0.45 * sm((66 - x) / 20) * sm((20 - y) / 10)); r = sm(k * 1.5 - 0.35); p = (y * W + x) * 3; fb[p] = Math.min(255, fb[p] + (20 + 130 * r) * g); fb[p + 1] = Math.min(255, fb[p + 1] + (220 - 130 * r) * g); fb[p + 2] = Math.min(255, fb[p + 2] + (110 + 70 * r) * g); }
}
function rainbow() { var a = S.rb * D, cols = ['#ff7878', '#ffb860', '#fff088', '#78dc98', '#70b8ff', '#b894f4'], x, i, r, d, y; if (a < 0.02) return; for (x = 0; x < 66; x++) for (i = 0; i < 6; i++) { r = 60 - i; d = r * r - (x - 4) * (x - 4); if (d < 0) continue; y = Math.round(68 - Math.sqrt(d)); if (y < HY) px(x, y, cols[i], a * 0.42); } }

/* ---------- far coast: dark peaks and a glacier front, one pixel a second ---------- */
function coast() {
  var x, X, h, g, q, s, y, i, r = 0.07, off = CAM * r, dk = A('#4c648c', 0.45), md = A('#7090b8', 0.45), sn = mix(A('#f4f8ff', 0.6), WCL, 0.4 * WCL[3]), ic = A('#d4ecf8', 0.75), bl = A('#8cccE4', 0.75), lo = w1.lightning * 0.8 + w1.fog * 0.5, hp, hn;
  if (lo > 0.02) { dk = mix(dk, SK[2], lo); md = mix(md, SK[2], lo); sn = mix(sn, SK[2], lo * 0.8); ic = mix(ic, SK[2], lo * 0.7); bl = mix(bl, SK[2], lo * 0.8); }
  for (x = -1; x <= W; x++) { X = Math.floor(off) + x; h = pk(X); if (x < 0) { hp = h; continue; } hn = pk(X + 1); g = 6 * sm((n1(X / 70, 71) - 0.42) * 6);
    y = HY + 1 - h; if (h > 0) { s = hn > h ? 0 : 1; vl(x, y, h, s ? dk : md); q = Math.round((h - 4) * (0.45 + 0.35 * n1(X / 2.2, 73))); if (q > 0) vl(x, y, q, s ? mix(sn, md, 0.35) : sn); }
    if (g > 1) { g = Math.round(g - 1.4 * n1(X / 9, 75)); vl(x, HY + 1 - g, g, ic); vl(x, HY + 1 - g, 1, sn); if (hsh(X * 1.7) > 0.72) vl(x, HY + 2 - g, g - 1, bl); }
  }
}
function pk(X) { var a = Math.floor(X / 17), i, h = 0, c, w, q; for (i = a - 1; i < a + 2; i++) { c = (i + 0.5 + 0.5 * (hsh(i * 3.3) - 0.5)) * 17; w = 9 + 8 * hsh(i * 5.7); q = (4 + 8 * hsh(i * 7.9 + 2)) * (1 - Math.abs(X - c) / w); if (q > h) h = q; } return Math.round(Math.max(0, h + 1.6 * (n1(X / 3, 81) - 0.5) - 1)); }

/* ---------- icebergs, the hut: one slot after the other, never the same row twice ---------- */
var BR = 6 / 22, BSP = 86, BY = 37;
function bergTones(z) { return [mix(A('#ffffff', z), WCL, WCL[3] * 0.6), A('#dcebf8', z), A('#aacbe8', z), A('#8cb4dc', z), A('#5ccce4', z), A('#2c8cbc', z)]; }
var LIKE = { clear: [0, 3, 1], partly: [2, 5, 0], windy: [1, 4, 2], cloudy: [0, 2, 3], fog: [3, 1, 0], rain: [2, 5, 1], downpour: [4, 1, 2], hail: [1, 2, 4], sleet: [2, 4, 1], snow: [5, 0, 3], lightning: [4, 4, 4], storm: [1, 3, 2] };
function kindOf(i, first) { var k = S.bk[i]; if (k === undefined) { k = LIKE[S.pg][wrap(i, 3)]; if (first === undefined && S.lk === k) k = (k + 1 + Math.floor(hsh(i * 3) * 3)) % 6; S.lk = k; S.bk[i] = k; delete S.bk[i - 5]; } return k; }
function bergs() {
  var a = Math.floor((CAM * BR - CX) / BSP) - 1, i, k, x, o, T = bergTones(clamp(0.55, 0, 1)), z, c;
  if (S.bk[a + 2] === undefined && S.bk[a + 1] === undefined) { S.lk = -1; for (i = a; i < a + 4; i++) kindOf(i, 1); }
  for (i = a; i < a + 4; i++) { x = Math.round((i + 0.24 * hsh(i * 3.7)) * BSP - CAM * BR + CX); if (x > W || x < -50) continue; k = kindOf(i);
    if (k === 5) { hut(x, BY, i); continue; }
    o = BERG[k]; hl(x - 2, BY, o.w + 4, mix(T[2], WTR[0], 0.5), 0.8); if (k === 0 || k === 2) calving(o, x, i, T); else stamp(o, x, BY - o.h, T, 1); if (fld > 0.05) runoff(x, BY, o); }
}
/* a slice leans out of the wall, drops, throws up water; the wall behind it is fresh blue */
function calving(o, x, i, T) {
  var e = S.cv[i], w = 11, c0 = o.w - w, q, f, y, j, h, c;
  if (e === undefined && (x + o.w < 127 && x + o.w > 119 || x + o.w < 52 && x > -4) && S.sp > 2 && (hsh(i * 9.1) > 0.25 || w1.cloudy > 0.5)) { e = S.cv[i] = 1e-9; delete S.cv[i - 4]; }
  if (e === undefined) { stamp(o, x, BY - o.h, T, 1); return; }
  q = S.cv[i] = e + dt; cx1 = Math.min(W, x + c0); stampC(o, x, BY - o.h, T, cx1); cx1 = W; f = q < 1.2 ? 0 : Math.pow(Math.min(2.2, q - 1.2), 2) * 6;
  vl(x + c0 - 1, BY - o.h + 3, o.h - 3, T[4]); vl(x + c0, BY - o.h + 5, o.h - 5, T[5]); vl(x + c0 + 1, BY - 5, 5, T[4]);
  if (f < o.h) for (j = 0; j < w; j++) { h = o.h - f + (q > 0.4 ? Math.min(2, q) * (w - j) / w * -1 : 0); for (y = Math.max(0, Math.round(f)); y < o.h; y++) if ((c = o.m[(y - Math.round(f)) * o.w + c0 + j])) px(x + c0 + j + Math.round(Math.min(2, q * 1.4)), BY - o.h + y, T[c - 1]); }
  h = q - 1.8; if (h > 0 && h < 3.4) { c = mix(T[0], SK[2], 0.2); for (j = 0; j < 15; j++) { f = (5 + 8 * hsh(j * 3.1 + i)) * Math.max(0, h * 2.2 - h * h * 0.95) * (1 - Math.abs(j - 7) / 11); if (f > 0.6) vl(x + c0 - 2 + j + (j - 7) * h * 0.25, BY - f, f, c, j & 1 ? 0.95 : 0.75); } }
  if (h > 0.4 && h < 7) { j = 5 + h * 5; hl(x + c0 + 5 - j, BY + 1, j * 2, T[0], 0.7 * (1 - h / 7)); hl(x + c0 + 5 - j * 0.6, BY + 3, j * 1.2, T[0], 0.5 * (1 - h / 7)); }
}
function stampC(o, x0, y0, T, xe) { var x, y, v; for (y = 0; y < o.h; y++) for (x = Math.max(0, -x0); x < o.w && x0 + x < xe; x++) if ((v = o.m[y * o.w + x])) px(x0 + x, y0 + y, T[v - 1]); }
function runoff(x, y, o) { var i, j, q, c = mix(SK[2], '#ffffff', 0.5); for (i = 0; i < 3; i++) for (j = 0; j < 3; j++) { q = wrap(t * 0.9 + i * 0.37 + j / 3, 1); if (hsh(i * 3 + o.w) < fld) vl(x + o.w * (0.25 + i * 0.22), y - o.h * 0.55 + q * o.h * 0.5, 2, c, 0.8); } }
/* a lonely red hut with a thin mast on a snowy rock */
function hut(x, y, i) {
  var sn = A('#ffffff', 0.45), s2 = A('#c4d8ec', 0.45), rk = A('#64789c', 0.5), rd = mix(R('#e04438', 0.2), HZC, HZ * 0.8), r2 = mix(R('#a83040', 0.2), HZC, HZ * 0.8), rf = cap > 0.6 ? sn : A('#e4ecf8', 0.4), n = clamp(LMP, 0, 1), wi = mix(A('#5c80a8', 0.4), '#ffe08c', n), j, q;
  for (j = 0; j < 40; j++) { q = Math.round(5 * Math.pow(Math.sin((j + 0.5) / 40 * PI), 0.6) + 1.5 * n1(j / 5, 9)); vl(x + j, y - q, q, j < 9 || j > 33 ? s2 : sn); if (q > 3 && hsh(j * 2.1) > 0.6) vl(x + j, y - 2, 2, rk); } hl(x + 2, y - 1, 36, rk);
  rect(x + 14, y - 12, 13, 7, rd); rect(x + 24, y - 12, 3, 7, r2); hl(x + 13, y - 13, 15, rf); hl(x + 14, y - 14, 12, rf); hl(x + 16, y - 15, 8, rf); rect(x + 16, y - 10, 2, 2, wi); rect(x + 20, y - 10, 2, 2, wi); if (n > 0.3) glow(x + 19, y - 9, 7, '#ffb060', 0.35 * n);
  vl(x + 32, y - 22, 17, A('#7c8cac', 0.3)); hl(x + 31, y - 18, 3, A('#7c8cac', 0.3)); hl(x + 31, y - 14, 3, A('#7c8cac', 0.3)); q = 0.35 + 0.65 * sm(0.5 + 0.8 * Math.sin(t * 1.4)); px(x + 32, y - 23, mix('#a84850', '#ff7c64', q)); if (n > 0.3) glow(x + 32, y - 23, 5, '#ff6050', 0.5 * q * n);
  if (n > 0.2 || w1.snow > 0.5) for (j = 0; j < 7; j++) hl(x + 23 + j * 0.8 * (WD < -0.5 ? -1.6 : -0.5) + Math.sin(t * 0.9 + j * 0.8) * 0.6, y - 16 - j, 1 + (j >> 2), mix(SK[2], '#ffffff', 0.5), 0.6 - j * 0.07);
}

/* ---------- the pack ---------- */
var ICE = null, WTR = null, FA = new Int8Array(128), NY = new Float64Array(128), CLOSED = 0, PALS = [];
function icePal(z) {
  var pk = clamp(wet * 0.15 + slu * 0.45, 0, 0.6), g = A('#8cb4c4', z), sn = A('#fafdff', z), i0 = A('#eaf4fb', z), i1 = A('#d6e8f5', z), i2 = A('#c0dbee', z), i3 = A('#acd0e8', z), c = clamp((cap - 0.5) * 2, 0, 1) * 0.65; if (pk > 0) { i0 = mix(i0, g, pk * 0.5); i1 = mix(i1, g, pk * 0.6); i2 = mix(i2, g, pk * 0.7); i3 = mix(i3, g, pk * 0.8); sn = mix(sn, g, pk * 0.3); }
  if (c > 0) { i1 = mix(i1, i0, c); i2 = mix(i2, i1, c); i3 = mix(i3, i2, c); } return [i0, i1, i2, i3, sn, A('#5cd4e8', z), A('#2ca4cc', z)];
}
function wx2s(X, y) { return CX + (X - CAM) * RR[y]; }
function ice() {
  var y, x, r, n, m, p, v, q, z, zz = -1, pal, E, T, P, V, off, c, k, kk, w0, wa, w2, pu, pe, su, lim = wet * 112 + fld * 62 + slu * 14, fh, R0, G0, B0, wr = WCL[0], wg = WCL[1], wb = WCL[2], ch, xb, xs, vo, f, wn = w1.windy * 0.8, wc = mix(A('#ffffff'), SK[2], 0.2);
  for (x = 0; x < W; x++) { FA[x] = 0; q = CAM + (x - CX) / RR[56]; NY[x] = 56.6 + 2.6 * n1(q / 9, 31) + 1.2 * n1(q / 3.1, 32); }
  for (y = 32; y < H; y++) {
    r = RR[y]; n = RL[y]; z = y < 34 ? 0.9 : y < 37 ? 0.7 : y < 41 ? 0.42 : y < 46 ? 0.2 : 0;
    if (z !== zz) { pal = icePal(z); zz = z; w0 = mix(A('#1c6c98', z), SK[1], 0.14 + z * 0.3); wa = mix(A('#125478', z), SK[0], 0.12 + z * 0.2); w2 = mix(w0, SK[2], 0.24); pu = mix(mix(SK[1], SK[2], 0.4), A('#34c4e4', z), 0.86 - 0.3 * fld); pe = slu > 0.3 ? A('#dce8ec', z) : A('#a8e8f4', z); su = A('#b4c4cc', z); if (z === 0) ICE = pal; WTR = [w0, wa, w2]; }
    E = ED[y]; T = TN[y]; P = PL[y]; V = WV[y]; off = wrap(Math.floor(CAM * r) - CX, n); vo = Math.floor(t * (1.2 + (y % 3) * 0.7)); fh = y < 45 ? 0 : y < 50 ? 1 : 2; ch = y > 47 && y < 60; xb = CX + (S.V + BOW - 3 - (y < 52 ? 6 : 0) - CAM) * r; xs = TH + (y < 37 ? OPEN * (38 - y) * 60 : y < 46 ? 0.6 / r : 0); kk = (y < 40 ? 0.4 + (y - 32) * 0.05 : y < 54 ? 0.9 : 0.9 - (y - 54) * 0.05) * WCL[3];
    for (x = 0, m = off; x < W; x++, m = m === n - 1 ? 0 : m + 1) {
      v = E[m]; p = (y * W + x) * 3; k = WW[x] * kk; f = FA[x];
      if (v < xs || ch && x < xb && (y < 55 || y < NY[x])) {
        if (f > 0 && f < 9) { c = f > 1 ? pal[5] : fh > 1 ? pal[6] : pal[5]; FA[x] = f - 1; k *= 0.6; } else { q = V[(m + vo) % n]; c = q === 2 ? w2 : q ? wa : w0; k *= 1.5; if (wn > 0.1 && q === 2 && V[(m + vo + 3) % n] !== 2 && y > 40) c = wc; }
      } else { c = v < xs + 5 ? pal[4] : pal[T[m]]; FA[x] = fh; if (lim > 2 && P[m] < lim && v > xs + 8) { c = P[m] > lim - 6 ? pe : slu > 0.4 && P[m] > lim * 0.4 ? su : pu; k *= 1.3; } }
      R0 = c[0]; G0 = c[1]; B0 = c[2]; if (k > 0.01) { if (k > 0.9) k = 0.9; R0 += (wr - R0) * k; G0 += (wg - G0) * k; B0 += (wb - B0) * k; } fb[p] = R0; fb[p + 1] = G0; fb[p + 2] = B0;
    }
  }
}
/* pressure ridges [place, row, form]: far ones behind the ship, near ones in front of it */
var RP = [[40, 41, 0], [170, 42, 1], [300, 40, 3], [455, 42, 4], [610, 41, 2], [760, 43, 1], [905, 40, 0], [1060, 42, 3], [120, 62, 2], [430, 63, 4], [700, 62, 0], [1010, 63, 2]];
function ridges(near) { var i, e, x, o, T = null, y, d; for (i = near ? 8 : 0; i < (near ? 12 : 8); i++) { e = RP[i]; y = e[1]; d = wrap(e[0] - CAM + PER / 2, PER) - PER / 2; o = RIDGE[e[2]]; x = Math.round(CX + d * RR[y]) - (o.w >> 1); if (x > W || x < -o.w) continue; T = T || [mix(A('#ffffff', 0.2), WCL, WCL[3] * 0.7), A('#dceaf6', 0.2), A('#b0d0e8', 0.2), A('#90bcdc', 0.2), A('#54c4dc', 0.2)]; stamp(o, x, y - o.h + 1, T, 1); hl(x + 2, y + 1, o.w - 4, A('#a8c8e4', 0.2), 0.7); if (w1.windy > 0.05) spin(x + 2, y - o.h * 0.6, o.w, w1.windy); } }
/* loose snow torn off a ridge, blown to the left */
function spin(x, y, w, a) { var i, h, c = mix(SK[2], '#ffffff', 0.75); for (i = 0; i < w + 14; i++) { h = 5 * n1((x - i + t * 26) / 6 + 900, 3) * n1((x - i + t * 34) / 2.2 + 900, 5) * (i < w ? 1 : 1 - (i - w) / 14) + 0.3; if (h > 1) vl(x + w - i, y - h + i * 0.1, h, c, 0.55 * a); } }

/* a lead across the whole pack: a jagged line jumps from the shore to our feet, then opens. One about every 25 s */
var CSP = 370;
function rift() {
  var i, a = Math.floor((S.V - 40) / CSP), X, y, x, e, w, k, q, p = 0, c, l, lx;
  for (i = a; i < a + 3; i++) { X = i * CSP + 90 * hsh(i * 3.9); x = CX + (X - CAM) * RR[50]; e = S.rf[i]; if (e === undefined) { if (x > 121 || S.sp < 1.5) continue; if (x < 60) { S.rf[i] = 9; continue; } e = S.rf[i] = 1e-9; delete S.rf[i - 4]; } S.rf[i] = e + dt; if (x < -90) continue;
    l = 33 + 31 * sm(e / 1.1); w = 11 * sm((e - 0.9) / 2.6) + 0.9; lx = 0;
    for (y = 33; y < l; y++) { q = (y - 33) * 1.05; k = X + (n1(y / 3.4, i * 7 + 3) - 0.5) * 30 - q * 0.9 + (n1(y / 1.5, i * 7) - 0.5) * 9; x = Math.round(CX + (k - CAM) * RR[y]); q = Math.max(1, Math.round(w * RR[y] * (0.7 + 0.6 * n1(y / 2, i)))); hl(x, y, q, WTR[1]); if (lx && Math.abs(x - lx) > q) { if (x > lx) hl(lx, y, x - lx, WTR[1]); else hl(x, y, lx - x, WTR[1]); } if (q > 2) px(x + q - 1, y, WTR[0]); if (y > 40) { px(x - 1, y, ICE[4]); if (y > 44 && q > 1) px(x + q, y, ICE[5]); } lx = x; } }
}
/* cracks that run ahead of the bow, one star at every ram */
function rams(m) { return m * 34 + 12 * hsh(m * 1.7); }
function cracks() {
  var B = S.V + BOW, m = Math.floor(B / 34) + 2, i, k, j, l, X, y, x, u, v, s, c = mix(WTR[1], ICE[6], 0.35), n;
  for (i = m - 5; i <= m; i++) { X = rams(i); u = B - rams(i - 1); s = (rams(i) - rams(i - 1)); u = u / s; if (u < 0.3) continue; for (k = 0; k < 3; k++) { l = [66, 48, 40][k] * sm((u - 0.3 - k * 0.12) / 0.5) * (0.7 + 0.5 * hsh(i + k * 3)); if (l < 1) continue; y = 53; v = 0; n = CX + (X - CAM) * RR[53];
      for (j = 0; j < l; j++) { if (j % 5 === 0) v = [0.03, 0.16, -0.17][k] + (hsh(i * 13 + k * 5 + (j / 5 | 0)) - 0.5) * 0.42; y += v; if (y < 41 || y > 62.4) break; x = CX + (X + j - CAM) * RR[Math.round(y)]; if (x < SX + BOW - 9 && y < 55) continue; rect(Math.round(x), Math.round(y), y > 52 ? 2 : 1, k || j > l - 12 ? 1 : 1 + (j < l * 0.4 ? 1 : 0), c); if (k === 0 && j < l - 14) px(x, Math.round(y) - 1, ICE[4]); } } }
}
/* broken plates: each stands up against the hull with its blue belly out, falls back and floats off astern */
var L2 = 0;
function slab(x, y, w, h, sd, lean, T) {
  var i, q, g, hh, x0 = Math.round(x), b; for (i = 0; i < w; i++) { q = (i + 0.5) / w; hh = h * (lean > 0 ? (0.25 + 0.75 * q) * (i > w - 4 ? 1 - 0.16 * (i - w + 4) : 1) : lean < 0 ? 1 - 0.75 * q : 1) * (i === 0 || i >= w - 1 ? 0.6 : 1) + (hsh(sd * 7 + (i >> 1)) - 0.5) * Math.min(1.6, h * 0.4); g = Math.max(1, Math.round(hh)); b = y + (i === 0 || i >= w - 1 ? 0 : 1); if (hh > 1.6) { vl(x0 + i, b - g, g, i > w * 0.55 ? T[6] : T[5]); if (g > 4) vl(x0 + i, b - 2, 2, T[7]); vl(x0 + i, b - g - (h > 3 ? 1 : 0), h > 3 ? 2 : 1, T[4]); } else { b = y; px(x0 + i, b - 1, i < w * 0.6 ? T[4] : T[1]); if (i > 0 && i < w - 1) px(x0 + i, b, T[i & 3 ? 5 : 6]); if (w > 9 && i > 1 && i < w - 3) px(x0 + i, b - 2, T[4]); } }
}
function plates(L) {
  L2 = L; var i, b, X, x, u, h, w, sp = 9, T = ICE.concat([mix(ICE[6], WTR[1], 0.4)]), y, r = L ? RR[55] : RR[49], sw = sea * 1.6, z; b = S.V + BOW + 5;
  for (i = Math.floor(b / sp); ; i--) { X = i * sp + 7 * hsh(i * 3.1 + L * 40); x = CX + (X - CAM) * r; if (x < -20) break; u = b - X; z = hsh(i * 6.7 + L); if (u < 0 || z < 0.24) continue; w = Math.round(L ? 5 + 11 * hsh(i * 1.3) * hsh(i * 4.1) + 4 * z : 4 + 7 * hsh(i * 2.3)); if (!L) { if (x > SX - w + 1) continue; slab(x, 50 + (i % 3 & 1) + Math.round(sw * Math.sin(t * 1.3 + i)), w, 0, i, 0, T); continue; }
    h = (3.4 + 5.6 * hsh(i * 4.7)) * sm(u / 9) * (1 - sm((u - 15) / 17)); if (z > 0.74) h = Math.max(h, 7 * Math.sin(clamp((u - 26 - 30 * hsh(i * 8.3)) / 26, 0, 1) * PI)); y = 56 + Math.floor(3 * hsh(i * 5.9)) + Math.round(0.6 * Math.sin(t * 1.1 + i * 2) + sw * Math.sin(t * 1.3 + i)); slab(x - w * 0.5, y, h > 2 ? Math.max(8, w) : w, h, i, hsh(i * 9.7) > 0.5 ? 1 : -1, T); }
}
/* the plate under the forefoot: snaps and tips its far end into the air */
function bigSlab() { var B = S.V + BOW, m, R0, L, u, i; for (i = 0; i < 2; i++) { m = Math.floor(B / 34) + 1 - i; R0 = rams(m); L = rams(m + 1) - R0; u = B - (R0 - L * 0.12); if (u < 0 || u > 30) continue; u = u / 30; slab(CX + (R0 + 6 - CAM) * RR[54], 55, 19, 11 * Math.pow(Math.sin(Math.pow(u, 0.6) * PI), 0.8), m * 3.1, 1, ICE.concat([mix(ICE[6], WTR[1], 0.4)])); } }

/* a whale comes up for breath in its own lead beside the track; one about every 55 s */
var WSP = 640;
function whale() {
  var i = Math.floor((CAM + 100) / WSP), X = i * WSP + 300 + 120 * hsh(i * 5), y = 42, x = Math.round(CX + (X - CAM) * RR[y]), e, j, q, c, d, h, bx; if (x < -50 || x > 170) return;
  for (j = -30; j < 30; j++) { q = 1 - j * j / 900; h = Math.round(5.6 * Math.sqrt(q) + 1.6 * n1(j / 4 + 40, i)); vl(x + j, y - (h >> 1), h, WTR[0]); if (h > 2) px(x + j, y - (h >> 1) + 1, WTR[1]); px(x + j, y - (h >> 1), ICE[5]); px(x + j, y - (h >> 1) + h, ICE[4]); }
  if (S.wi !== i) { if (x > 119 || S.sp < 1) return; S.wi = i; S.wa = x > 100 ? 1e-9 : 9; } e = S.wa += dt; if (e > 5.5) return;
  bx = Math.round(x - 11 + e * S.v * RR[42] * 0.85); c = R('#3c5070', 0.1); d = R('#7c98b4', 0.1); h = 4.6 * Math.pow(Math.max(0, Math.sin(e / 5.5 * PI)), 0.7); for (j = 0; j < 17; j++) { q = Math.round(h * Math.pow(Math.max(0, Math.sin((j + 1) / 18 * PI)), 0.8) + (j === 5 ? h * 0.4 : 0)); if (q > 0) { vl(bx + j, y + 1 - q, q, c); px(bx + j, y + 1 - q, d); } } hl(bx - 2, y + 1, 21, WTR[2]);
  q = e - 1; if (q > 0 && q < 2.4) { c = mix(SK[2], '#ffffff', 0.7); for (j = 0; j < 9; j++) { h = 9 * sm(q / 0.5) * (1 - 0.35 * hsh(j * 3)) - Math.abs(j - 4) * 1.1; if (h > 1 && !(q > 1.2 && j % 3 === 1)) vl(bx + 9 + j - 2 - q * 2, y - 3 - h + q * 1.4, Math.max(1, h * (1 - q / 2.6)), c, 0.85 * (1 - q / 2.6)); } }
}
/* snow snakes: long low bands of drift racing to the left over ice and water */
function snakes() {
  var a = Math.max(w1.windy, w1.storm * 0.8), i, x, y, q, u, n, x0, l, w, c = mix(mix(SK[2], '#ffffff', 0.75), WCL, 0.4 * WCL[3]), s = mix(ICE[2], SK[1], 0.3), g; if (a < 0.03) return;
  for (i = 0; i < 9; i++) { q = 0.16 + 0.05 * hsh(i * 3) + 0.012 * i; q = t * q + hsh(i * 5.7); n = Math.floor(q); q -= n; y = 41 + i * 2.5; l = 34 + 40 * hsh(i + n * 3); x0 = Math.round(W + 6 - q * (W + l + 12)); for (x = Math.max(0, x0); x < x0 + l && x < W; x++) { u = (x - x0) / l; g = Math.round(y + 2.2 * Math.sin((x + t * 9) / 11 + i) + 0.8 * Math.sin(x / 4.1 + i)); w = Math.sin(u * PI) * (1.6 + 2.8 * n1((x + t * 20) / 6 + 50, i)); if (w < 0.7) continue; w = Math.round(w); if (g < 56 && x > SX - 2 && x < SX + STX[clamp(g - 5, 0, 63)] + 4) continue; vl(x, g - w + 1, w, c, 0.8 * a); px(x, g + 1, s, 0.5 * a); } }
}
function cloudShade(a) { var y, x, k, r, p, xs = S.cs; for (y = 32; y < H; y++) { r = RR[y]; for (x = Math.max(0, Math.floor(xs - (y - 32) * 0.7)); x < Math.min(W, xs + 62 - (y - 32) * 0.7); x++) { k = Math.min(x - xs + (y - 32) * 0.7, xs + 62 - (y - 32) * 0.7 - x) / 12; k = a * 0.34 * sm(k); p = (y * W + x) * 3; fb[p] += (60 - fb[p]) * k; fb[p + 1] += (104 - fb[p + 1]) * k; fb[p + 2] += (172 - fb[p + 2]) * k; } } }


/* ---------- the ship, 87 long: x along the ship from the stern, y as on a level sea ---------- */
var DK = new Int8Array(88), KL = new Int8Array(88), FL = new Int8Array(64), OX = 0, OY = 0; (function () { var i, q; for (i = 0; i < 88; i++) { DK[i] = i < 33 ? 40 : i < 36 ? 38 : i < 58 ? 37 : Math.round(37 - 6.4 * Math.pow((i - 58) / 29, 1.5)); q = poly([[0, 49], [2, 54], [5, 56], [69, 56], [72, 53], [79, 45], [84, 37], [87, 32], [88, 31]], i); KL[i] = Math.round(q); } for (i = 30; i < 60; i++) FL[i] = Math.round(poly([[30, 67], [37, 65], [47, 61], [56, 57]], i)); })();
function py(x) { return Math.round(S.hv + S.pb * (x - 28) / 58); }
function B(x, y, w, h, c) { rect(OX + x, OY + y, w, h, c); }
function smoke(x, y) { var i, u, w, X, c = mix(mix(SK[2], '#ffffff', 0.3), SK[0], 0.28), be = clamp(WD, -0.9, 0.9), rise = 1 - Math.abs(be) * 0.6; for (i = 0; i < 26; i++) { u = i / 26; w = (2.4 + 6.5 * u) * (0.55 + 0.9 * n1(i / 2.2 - t * 1.5 + 90, 7)); X = x + be * i * (0.5 + u) - (4 + S.v * 1.5) * u * u - S.v * u * 0.5 + 3 * (n1(i / 5 - t * 0.7 + 50, 9) - 0.5) * u * 2.4; hl(Math.round(X - w * 0.5), Math.round(y - i * rise * 0.85), Math.max(1, Math.round(w)), c, 0.8 * (1 - u) * (1 - 0.5 * pr.downpour)); } }
/* what lies on a level surface: snow, hail or a glaze of ice; a part of it slides off now and then */
var TOPS = [[2, 40, 5, 0], [9, 35, 9, 0], [19, 35, 7, 0], [28, 33, 11, 0], [39, 26, 3, 1], [66, 26, 2, 1], [40, 19, 26, 1], [38, 11, 31, 1], [71, 33, 6, 2]];
function load() {
  var i, j, e, h, c = R('#ffffff', 0.15), c2 = R('#c8d8f0', 0.15), g = R('#dcf6fc', 0.2), g2 = R('#a0dcec', 0.2), q = S.dk, k = S.cr, l, u; if (q < 0.03 && k < 0.03 && S.ha < 0.03) return;
  for (i = 0; i < 9; i++) { e = TOPS[i]; OY = py(e[0] + e[2] / 2); if (q > 0.03) for (j = 0; j < e[2]; j++) { h = q * (3 + 1.4 * n1(j / 3 + i * 9, 5)) * (j === 0 || j === e[2] - 1 ? 0.6 : 1); if (i === 7 && j > 17) h *= SLD; h = Math.round(h); if (h > 0) { B(e[0] + j, e[1] - h, 1, h, c); if (h > 1) B(e[0] + j, e[1] - 1, 1, 1, c2); } }
    if (S.ha > 0.03) for (j = 0; j < e[2]; j++) if (hsh(j * 3.3 + i * 7) < S.ha * 0.7) B(e[0] + j, e[1] - 1 - (hsh(j * 7 + i) < S.ha * 0.35 ? 1 : 0), 1, 1 + (hsh(j * 7 + i) < S.ha * 0.35 ? 1 : 0), c);
    if (k > 0.03) { B(e[0], e[1], e[2], 1, k > 0.5 ? g : mix(g2, g, k)); for (j = 0; j < e[2]; j++) { l = Math.round(k * (hsh(i * 11 + j * 2.7) * 5 - 1)); if (l > 0 && j % 2 === 0) B(e[0] + j, e[1] + 1, 1, l, j % 4 ? g : g2); } } }
  if (q > 0.05 || S.ha > 0.3) for (j = 58; j < 86; j++) { h = Math.round(Math.max(q * (1.6 + n1(j / 4, 6)), S.ha)); if (h > 0) vl(SX + j, DK[j] + py(j) - h, h, c); }
}
var SLD = 1;
function slide() { var u, c; SLD = 1; if (S.dk < 0.7) return; u = wrap(t, 13) - 7; if (u < 0) return; SLD = clamp((u - 1.4) / 4, 0, 1); if (u < 1.1) { c = R('#ffffff', 0.15); OY = py(60); B(57 + u * 2, 10 + u * u * 24, 11, 2, c); B(59 + u * 2, 8 + u * u * 22, 6, 2, c); } else if (u < 2.2) { u -= 1.1; for (c = 0; c < 9; c++) rect(SX + 67 + (c - 3) * (1 + u * 1.6), 34 + py(66) - 5 * Math.sin(Math.min(1, u) * PI) * hsh(c * 3) + u * u * 3, 2, 1, R('#ffffff', 0.15)); } }
function castWin(x, y, w, h, on) { B(x, y, w, h, on); }
function ship() {
  var i, x, y, w, L = clamp(LMP, 0, 1), W0, W1, W2, W3c, wi, gl, yl, y2, rd, r1, r2, r3, dk0, d, k, Lw, sd = N > 0.5 || U > 0.5 ? 1 : 0, q, a, tx, ty, wr;
  OX = SX; wr = clamp(wet, 0, 1); W0 = mix(R('#fbfcff', 0.3), WCL, 0.55 * WCL[3]); W1 = R('#e2e9f4', 0.3); W2 = R('#b8c6dc', 0.3); W3c = R('#8c9cbc', 0.2); Lw = clamp(L * 2.4 - 0.5, 0, 1), wi = mix(R('#3c6c98'), '#ffd67c', Lw); gl = mix(R('#285880'), '#ffe49c', Lw * 0.9); yl = R('#ffc42c', 0.35); y2 = R('#d08c1c', 0.35);
  rd = mix(R('#e43c2c', 0.3), R('#b82c30', 0.3), wr * 0.4); r1 = mix(R('#ff6a48', 0.35), WCL, 0.45 * WCL[3]); r2 = R('#b42834', 0.3); r3 = R('#741c38', 0.25); dk0 = R('#5c4868', 0.2);
  /* funnel and its house */
  OY = py(34); smoke(SX + 34, 19 + OY); B(28, 33, 12, 8, W1); B(28, 33, 12, 1, W0); B(37, 34, 3, 7, W2); B(30, 36, 2, 2, wi); B(34, 36, 2, 2, wi); B(31, 21, 7, 12, rd); B(36, 21, 2, 12, r1); B(31, 25, 7, 3, W0); B(31, 21, 7, 2, dk0); B(32, 20, 5, 1, dk0);
  /* containers on the after deck */
  OY = py(14); B(9, 35, 9, 6, R('#28a0a4', 0.3)); B(9, 35, 9, 1, R('#64ccc4', 0.3)); B(11, 36, 1, 5, R('#1c7c8c', 0.3)); B(14, 36, 1, 5, R('#1c7c8c', 0.3)); B(17, 36, 1, 5, R('#1c7c8c', 0.3)); B(2, 38, 1, 3, W2); B(5, 38, 1, 3, W2); B(1, 37, 7, 1, W1);
  crane(yl, y2, wi);
  /* the white house: three decks, the side to us, the narrow front to the right */
  OY = py(54); k = mix(mix(W1, W0, D * SUN * 0.5), W3c, 0.42 * U + 0.3 * N + 0.12 * (1 - SUN) * D);
  B(39, 26, 29, 12, k); B(63, 26, 5, 12, sd ? W0 : W2); B(39, 26, 29, 1, W0); B(39, 31, 24, 1, W2); for (i = 0; i < 6; i++) { B(41 + i * 4, 28, 2, 2, wi); B(41 + i * 4, 33, 2, 2, hsh(i * 3 + 1) > 0.3 ? wi : mix(wi, W3c, 0.7)); } B(64, 28, 1, 2, wi); B(66, 28, 1, 2, wi); B(64, 33, 1, 2, wi); B(66, 33, 1, 2, wi);
  B(41, 19, 25, 7, k); B(61, 19, 5, 7, sd ? W0 : W2); B(41, 25, 25, 1, W3c); B(55, 21, 2, 2, wi); B(58, 21, 2, 2, wi); B(62, 21, 1, 2, wi); B(64, 21, 1, 2, wi);
  B(42, 21, 10, 3, R('#ff8c30', 0.4)); B(43, 24, 8, 1, R('#c85c30', 0.3)); B(44, 20, 6, 1, R('#ffb058', 0.4)); B(42, 20, 1, 5, W3c); B(51, 20, 1, 5, W3c);
  B(38, 11, 31, 8, k); B(63, 11, 6, 8, sd ? W0 : W2); B(38, 11, 31, 1, W0); B(39, 13, 29, 3, gl); for (i = 0; i < 5; i++) B(43 + i * 5, 13, 1, 3, k); B(66, 13, 1, 3, W2); B(38, 18, 31, 1, W3c); if (D > 0.3) { B(44, 13, 2, 1, mix(gl, '#b4e4f8', 0.6 * D)); B(54, 13, 2, 1, mix(gl, '#b4e4f8', 0.6 * D)); }
  mast(W0, W1, W2, yl); hull(rd, r1, r2, r3, W0, W1); load(); slide();
  if (L > 0.2) { OY = py(54); glow(SX + 53, 16 + OY, 15, '#ffb458', 0.24 * L * (1 - D * 0.6)); glow(SX + 50, 33 + OY, 12, '#ff9c48', 0.2 * L * (1 - D * 0.6)); }
}
/* yellow deck crane: it rests over the after deck and nods with the ship, its hook swings free */
function crane(yl, y2, wi) { var i, x, y, q, sw = Math.sin(t * 1.25) * (0.8 + 2.4 * w1.windy + 2.4 * w1.storm) + S.pb * 0.4, n; OY = py(22); q = 0.8 * Math.sin(t * 0.6); B(20, 29, 5, 12, yl); B(24, 29, 1, 12, y2); B(19, 28, 7, 5, yl); B(20, 29, 3, 2, wi); B(19, 33, 7, 1, y2); for (i = 0; i < 22; i++) { x = 21 - i; y = 28 - i * 0.42 + q * i / 22; B(x, y - 1, 1, 2, yl); if (i % 4 > 1) B(x, y + 1, 1, 1, y2); } B(0, 27.5 - 9.3 + q, 2, 2, y2); vl(SX + 23, 23 + OY, 5, y2); dl(SX + 23, 22 + OY, SX + 8, 21 + OY + q * 0.6, y2, 1); n = 8 + Math.round(2 * Math.sin(t * 0.21)); for (i = 0; i < n; i++) px(SX + 1 + sw * i / 9, 21 + OY + i + q, R('#5c6484', 0.2)); rect(SX + 0 + sw * n / 9, 21 + OY + n + q, 3, 2, yl); if (S.dk > 0.2) for (i = 1; i < 21; i++) B(21 - i, 28 - i * 0.42 + q * i / 22 - 2, 1, 1 + (S.dk > 0.8 ? 1 : 0), R('#ffffff', 0.15)); if (S.cr > 0.1) for (i = 2; i < 21; i += 2) { x = Math.round(S.cr * (1 + 4.5 * hsh(i * 3.9))); B(21 - i, 28 - i * 0.42 + 2, 1, x, R(i % 4 ? '#e4fafc' : '#a4e0f0', 0.2)); } }
function mast(W0, W1, W2, yl) { var a = t * 2.2, w = Math.abs(Math.cos(a)) * 5.5 + 0.6; OY = py(54); B(52, 3, 2, 8, W1); B(51, 7, 1, 4, W2); B(54, 7, 1, 4, W2); B(48, 6, 10, 1, W1); B(48, 4, 1, 2, W2); B(57, 4, 1, 2, W2); rect(SX + 53 - w, 2 + OY, w * 2, 1, yl); B(59, 8, 4, 3, W0); B(60, 7, 2, 1, W0); B(62, 8, 1, 3, W2); B(65, 9, 3, 2, W2); B(67, 9, 1, 2, mix(R('#ffffff'), '#fff4c0', S.bm > 0.1 ? 1 : 0.3)); OY = py(76); B(75, 21, 2, 13, W1); B(73, 25, 6, 1, W2); B(74, 20, 4, 1, W2); B(71, 32, 6, 3, R('#28a0a4', 0.3)); B(71, 32, 6, 1, R('#64ccc4', 0.3)); k9(76, 19 + OY); }
function k9(x, y) { var n = clamp(LMP, 0, 1); rect(SX + x - 1, y - 1, 2, 2, mix(R('#f8f0d8'), '#fff4c0', n)); if (n > 0.2) glow(SX + x, y, 8, '#ffd890', 0.45 * n * (1 - 0.5 * D)); }
function hull(rd, r1, r2, r3, W0, W1) {
  var x, y, o, d, k, X, f, c, p, y9, sl, gz = S.cr * 0.55, ic = R('#c8ecf4', 0.2), s, ps = R('#ff8c60', 0.4), pw = mix(R('#58202c'), '#ffe090', clamp(LMP * 2.4 - 0.5, 0, 1)), g = 0;
  /* the far bulwark shows inside the lifted bow */
  for (x = 66; x < 87; x++) { o = py(x); vl(SX + x, DK[x] + o - (x > 72 ? 1 : 0), 2, r2); }
  for (x = 0; x < 87; x++) { o = py(x); d = DK[x]; k = KL[x]; X = SX + x; if (X < 0 || X >= W) continue; for (y = d; y < k; y++) { y9 = y + o; if (y9 < 0 || y9 > 63) continue; f = x > FL[clamp(y, 30, 59)]; c = y < d + 1 ? W0 : y === d + 1 ? r1 : y > 51 ? r3 : f ? (x > k9x(y) - 3 ? r1 : mixf(rd, r1)) : y > 48 ? r2 : rd; sl = x + (y - 38) * 0.5; if (y > d + 1 && y < 52) { if (sl > 47 && sl < 53) c = y > 48 ? W1 : W0; else if (sl >= 54 && sl < 56) c = y > 48 ? W1 : W0; } p = (y9 * W + X) * 3; if (gz > 0.02 && y > d) { s = gz * (y < d + 2 + 5 * hsh(x * 1.7) ? 1 : y > 50 ? 0.6 : 0.22); fb[p] = c[0] + (ic[0] - c[0]) * s; fb[p + 1] = c[1] + (ic[1] - c[1]) * s; fb[p + 2] = c[2] + (ic[2] - c[2]) * s; } else { fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; } } }
  for (x = 0; x < 8; x++) { o = [5, 11, 17, 23, 29, 35, 40, 64][x]; if (x < 7) rect(SX + o, 43 + py(o), 2, 1, pw); }
  x = SX + 73; y = 40 + py(73); vl(x, y - 1, 5, dkc()); hl(x - 1, y, 3, dkc()); hl(x - 2, y + 3, 5, dkc()); px(x - 2, y + 2, dkc()); px(x + 2, y + 2, dkc());
}
function dkc() { return R('#4c2038', 0.2); }
function mixf(a, b) { return MF || (MF = mix(a, b, 0.4)); }
var MF = null, STX = new Int8Array(64); (function () { for (var y = 0, x; y < 64; y++) { STX[y] = 0; for (x = 60; x < 88; x++) if (KL[x] > y) STX[y] = x; } })();
function k9x(y) { return STX[y]; }
/* water off the decks through the scuppers: thin when it rains, broken falls in a downpour */
function scuppers() { var i, j, q, a = clamp(wet * 0.4 + fld * 0.7, 0, 1), c = mix(SK[2], '#ffffff', 0.6), x, y; if (a < 0.05) return; for (i = 0; i < 9; i++) { if (hsh(i * 3.3 + 1) > a) continue; x = [38, 60, 26, 8, 68, 17, 31, 54, 2][i]; y = DK[x] + 2 + py(x); for (j = 0; j < 5; j++) { q = wrap(t * 1.6 + i * 0.31 + j / 5, 1); rect(SX + x + q * 2 * fld, y + q * q * 13, 1, 2 + (j & 1), c, 0.75); } if (fld > 0.4) { q = wrap(t * 2 + i * 0.3, 1); hl(SX + x - q * 2, 56, 3 + q * 4, c, 0.8 * (1 - q)); } } if (fld > 0.1) for (i = 0; i < 4; i++) for (j = 0; j < 3; j++) { q = wrap(t * 1.8 + i * 0.4 + j / 3, 1); x = [40, 48, 58, 67][i]; if (hsh(i + 5) < fld) vl(SX + x, 19 + py(54) + q * q * 7, 2, c, 0.8); } }
/* white water squeezed out under the bow at every ram, and the churned wake */
function foam() {
  var i, b, q, x, y, c = mix(mix('#ffffff', SK[2], 0.25), A('#ffffff'), 0.5), a = clamp(S.sg, 0, 1), n = S.v / 14; for (i = 0; i < 9; i++) { q = wrap(t * (0.5 + 0.3 * hsh(i * 3)) + hsh(i * 7), 1); x = SX - 1 - q * 26; y = 50 + (i * 5) % 6 + q; hl(x, y, 2 + 5 * Math.sin(q * PI), c, 0.75 * (1 - q) * Math.min(1, n)); }
  for (i = 0; i < 6; i++) { x = SX + 4 + i * 12 - wrap(t * S.v, 12); hl(x, 56, 3 + 3 * hsh(i * 3), c, 0.35); }
  if (a > 0.04) { y = Math.floor(S.V / 34) * 7; for (i = 0; i < 6; i++) { b = (4 + 6 * hsh(i * 3.7 + y)) * (1.1 - i * 0.13) * a; for (q = 0; q < b; q++) { x = SX + BOW - 9 + i * 3.2 + (0.3 + 0.16 * i) * q; hl(Math.round(x - (1 - q / b) * 3), Math.round(56 - q + (1 - a) * 3), Math.max(1, Math.round((1 - q / b) * 6.2)), q < b * 0.35 && i & 1 ? mix(c, ICE[5], 0.35) : c); } } if (a < 0.95) for (i = 0; i < 6; i++) rect(SX + BOW - 8 + i * 3 + (i - 2) * 5 * (1 - a), 44 + 9 * (1 - a) * (1 - a) - 3 * hsh(i * 3 + y) + 3, 1, 1, c, a * 1.4); }
}
/* long shadow of the ship on the ice, away from sun or moon */
function shade() { var a = D * SUN * 0.26 + U * SUN * 0.5 + N * MOON * 0.36, y, ln = U > 0.5 ? 1.5 : 1.1, c = mix(A('#5878c0'), U > 0.5 ? '#5c3c8c' : '#28407c', 0.35 + 0.2 * (U + N)); if (a < 0.03) return; for (y = 56; y < H; y++) { hl(SX - (y - 55) * 3.4 * ln, y, 82 - (y - 55) * 1.4, c, a * (1 - (y - 56) / 14)); if (y < 62) hl(SX + 34 - (y - 55) * 3.4 * ln, y, 34, c, a * 0.5); } }
/* lamplight from ports and decks on the near ice */
function pool() { var n = clamp(LMP, 0, 1) * (1 - 0.85 * D), x, y, q, p, X = SX + 44, d; if (n < 0.05) return; for (y = 55; y < 64; y++) for (x = Math.max(0, X - 50); x < X + 50 && x < W; x++) { q = (x - X) / 50; d = (y - 54) / 11; q = 1 - q * q - d * d; if (q <= 0) continue; q *= 0.42 * n; p = (y * W + x) * 3; fb[p] = Math.min(255, fb[p] + 170 * q); fb[p + 1] = Math.min(255, fb[p + 1] + 105 * q); fb[p + 2] = Math.min(255, fb[p + 2] + 24 * q); } }
/* two searchlights: from the bridge and from the foremast, feeling over the ice ahead */
function beams() {
  var a = S.bm * (1 - 0.35 * D - 0.3 * D * w1.fog), i, x0, y0, sl, x, q, hw, L, y, k, p, sp, ex, ey, st = pr.storm * 0.7 + w1.fog * 0.25; if (a < 0.03) return;
  for (i = 0; i < 2; i++) { x0 = SX + [69, 78][i]; y0 = [10, 19][i] + py(x0 - SX); sl = [0.52 + 0.2 * Math.sin(t * 0.37), 0.5 + 0.22 * Math.sin(t * 0.29 + 2)][i]; for (x = Math.max(0, x0); x < W; x++) { q = x - x0; hw = 0.8 + q * 0.15; L = y0 + q * sl; for (y = Math.max(0, Math.round(L - hw)); y <= L + hw && y < H; y++) { k = a * (1 - Math.abs(y - L) / (hw + 0.6) * 0.7) * (1 - q / 110) * (i ? 0.6 : 0.8) * (1 + st); p = (y * W + x) * 3; fb[p] = Math.min(255, fb[p] + 84 * k); fb[p + 1] = Math.min(255, fb[p + 1] + 80 * k); fb[p + 2] = Math.min(255, fb[p + 2] + 58 * k); } } glow(x0, y0, 5, '#fff0c0', 0.4 * a); }
}
/* sea smoke: torn banks of steam that stand up from the open leads, in three depths */
function seaSmoke(lay) {
  var a = w1.fog, x, h, y, b = [37, 47, 63][lay], q, c = mix(mix(HZC, '#ffffff', 0.35), SK[2], 0.2), p, k, m; if (a < 0.03) return;
  for (x = 0; x < W; x++) { q = x + t * [2.5, 6, 11][lay] * (lay === 1 ? 0.6 : 1); h = [12, 20, 21][lay] * (0.2 + n1(q / [17, 21, 27][lay] + 60, 3 + lay)) * (0.55 + 0.75 * n1(q / 5.5 + t * 0.35 + 60, 13 + lay)); if (lay === 2) h *= 0.6 + 0.4 * sm(x / 60); if (lay === 1 && x > SX && x < SX + 84) continue; m = Math.round(h); for (y = b - m; y <= b; y++) { if (y < 0 || y > 63) continue; k = (y - b + m + 1) / (m + 1); k = a * [0.8, 0.75, 0.72][lay] * Math.min(1, k * 2); p = (y * W + x) * 3; fb[p] += (c[0] - fb[p]) * k; fb[p + 1] += (c[1] - fb[p + 1]) * k; fb[p + 2] += (c[2] - fb[p + 2]) * k; } }
}
/* the blizzard: walls of driven snow, thick and thin, racing to the left */
function blizzard() {
  var a = pr.storm, x, y, k, p, c = mix(mix(SK[1], SK[2], 0.6), '#ffffff', 0.12), g, u, e; if (a < 0.03) return;
  for (y = 8; y < H; y++) { g = 0.5 + 0.4 * Math.min(1, (y - 8) / 20); for (x = 0; x < W; x += 2) { u = x + t * 62 + y * 1.4; k = n1(u / 46 + 40, 91) * 0.75 + n1((u + t * 26) / 15 + 40, 92 + (y >> 3)) * 0.35; k = a * g * clamp((k - 0.42) * 2, 0, 0.56); if (k < 0.02) continue; for (p = (y * W + x) * 3, e = p + 6; p < e; p += 3) { fb[p] += (c[0] - fb[p]) * k; fb[p + 1] += (c[1] - fb[p + 1]) * k; fb[p + 2] += (c[2] - fb[p + 2]) * k; } } }
}
/* sparkle of the frost: a few slow glints */
function glitter() { var a = w1.clear * (D + 0.5 * U + 0.5 * N), i, X, y, x, q; if (a < 0.05) return; for (i = 0; i < 26; i++) { y = 40 + (i * 11) % 23; X = i * 46 + 30 * hsh(i * 3.3); x = Math.round(CX + (wrap(X - CAM + 600, PER) - 600) * RR[y]); if (x < 1 || x > 126 || y < 57 && x > SX - 2 && x < SX + 84) continue; q = Math.sin(t * 1.3 + i * 2.4); if (q > 0.3) { q = (q - 0.3) / 0.7 * a; px(x, y, '#ffffff', q); px(x - 1, y, '#ffffff', q * 0.4); px(x + 1, y, '#ffffff', q * 0.4); px(x, y - 1, '#ffffff', q * 0.4); } } }

/* ---------- what falls ---------- */
function falling() {
  var i, q, n, x, y, a, c = mix(SK[2], '#ffffff', 0.7), c2 = mix(SK[1], '#ffffff', 0.45), j, v, sf, L;
  a = pr.rain; for (i = 0; i < 40 * a; i++) { q = t * 1.0 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * 142 - q * 12; for (j = 0; j < 3; j++) vl(x + j * 0.5, q * 66 - j * 2, 2, i & 1 ? c : c2, 0.6 - j * 0.13); }
  a = pr.downpour; for (i = 0; i < 66 * a; i++) { q = t * 1.6 + hsh(i * 3.1); n = Math.floor(q); q -= n; vl(hsh(i * 5.3 + n * 1.7) * W, q * 74 - 10, 9, i & 1 ? c : c2, 0.5); }
  a = Math.max(pr.rain * 0.7, pr.downpour); if (a > 0.05) for (i = 0; i < 20 * a; i++) { q = t * 1.3 + hsh(i * 4.3); n = Math.floor(q); q -= n; y = 57 + Math.floor(hsh(i * 7.1 + n * 1.7) * 7); x = Math.floor(hsh(i * 3.3 + n * 2.3) * W); if (q < 0.3) vl(x, y - 1, 2, c, 0.8); else hl(x - 1 - Math.round(q * 2), y, 3 + Math.round(q * 4), c, 0.6 * (1 - q)); }
  a = pr.sleet; for (i = 0; i < 48 * a; i++) { q = t * (i & 1 ? 0.8 : 0.45) + hsh(i * 3.7); n = Math.floor(q); q -= n; x = hsh(i * 5.9 + n * 1.3) * 156 - q * 24; y = q * 63; if (i & 1) { vl(x, y, 2, c, 0.7); px(x + 1, y - 2, c, 0.5); } else rect(x, y, 2, 2, '#f4f8ff', 0.92); }
  a = pr.snow; for (i = 0; i < 62 * a; i++) { q = hsh(i * 3.9) + t * (0.1 + 0.07 * hsh(i * 2)); n = Math.floor(q); q -= n; x = wrap(hsh(i * 9.7 + n) * W + Math.sin(t * 0.7 + i) * 3 - q * 14, W); y = Math.round(q * 64); rect(Math.round(x), y, i % 3 ? 1 : 2, i % 3 ? 1 : 2, '#ffffff'); }
  a = pr.storm; for (i = 0; i < 74 * a; i++) { v = i % 3; q = t * [0.7, 0.9, 1.15][v] + hsh(i * 3.7); n = Math.floor(q); q -= n; x = 140 - q * 160; y = hsh(i * 7.9 + n * 1.3) * 66 - 8 + q * 14; hl(x, y, 3 + v, '#ffffff', 0.45 + 0.17 * v); }
  a = pr.hail; for (i = 0; i < 44 * a; i++) { q = t * 0.72 + hsh(i * 4.7); n = Math.floor(q); q = (q - n) / 0.72; x = hsh(i * 7.3 + n * 2.1) * W; v = hsh(i + n * 5) - 0.5; L = x - SX; sf = L > 38 && L < 68 ? 10 : L > 58 && L < 84 ? 33 : L > 26 && L < 38 ? 31 : L > 2 && L < 26 ? 35 : 57 + Math.floor(hsh(i * 3 + n) * 6); if (q < 0.4) y = sf - (0.4 - q) * 130; else if (q < 0.85) { j = (q - 0.4) / 0.45; y = sf - Math.sin(j * PI) * 9; x += v * 18 * j - (sf > 53 ? S.v * (q - 0.4) : 0); } else { j = (q - 0.85) / 0.54; x += v * (18 + 8 * j) - (sf > 53 ? S.v * (q - 0.4) : 0); y = sf > 40 ? sf - Math.max(0, Math.sin(j * PI)) * 3 : sf + j * j * 48; } rect(Math.round(x), Math.round(y), 2, 2, '#ffffff'); }
  if (S.ha > 0.02) for (i = 0; i < 90; i++) if (hsh(i * 1.9) < S.ha) { y = 57 + (i * 5) % 7; x = Math.round(wrap(hsh(i * 5.7) * 260 - CAM * RR[y], 260)); if (x < W) rect(x, y, i % 3 ? 1 : 2, 1, '#ffffff'); }
}
/* ride up, crack, drop: told by the way the ship has made */
function ride() {
  var B0 = S.V + BOW, m = Math.floor(B0 / 34) + 1, i, a, b, c, k = 1, lift = 0, sw, d; while (rams(m) > B0) m--; a = rams(m); b = rams(m + 1); c = (B0 - a) / (b - a);
  k = c < 0.12 ? 1.3 : c < 0.6 ? 1.3 - 0.8 * sm((c - 0.12) / 0.45) : c < 0.76 ? 0.5 + 1.2 * sm((c - 0.6) / 0.16) : 1.7 - 0.4 * sm((c - 0.76) / 0.24); lift = c < 0.62 ? -4.6 * sm(c / 0.56) : c < 0.78 ? -4.6 + 6 * sm((c - 0.62) / 0.16) : 1.4 * (1 - sm((c - 0.78) / 0.2));
  sw = clamp(1 - (TH - 40) / 40, 0.35, 1); lift *= sw * (1 - 0.35 * w1.lightning); k = 1 + (k - 1) * sw; S.V += S.v * k * dt; S.lf += (lift - S.lf) * Math.min(1, dt * 7); d = c > 0.62 && c < 0.8 ? 1 : 0; S.sg += clamp(d - S.sg, -dt * 0.9, dt * 3.5);
  S.wp = wrap(S.wp + dt / 4.2, 1); S.pb = S.lf + sea * 3.4 * Math.cos(S.wp * TAU) + 0.4 * Math.sin(t * 0.7); S.hv = sea * 1.2 * Math.cos(S.wp * TAU + 1.1) + 0.4;
}
var OPEN = 0;

W3.add({ id: 'icebreaker', name: 'Icebreaker', how: 'A mighty red icebreaker climbs onto the pack and breaks it: the bow lifts and drops, cracks race ahead, plates stand up with blue bellies and black water opens astern, while ridges, a rare red hut, calving icebergs, a glacier coast and dark peaks travel past in layers; searchlights, sea smoke, melt pools, icicles and blizzard',
  ev: [{ id: 'sundog', mean: 800, dur: 40, ok: function (q) { return !q.night && q.clear; }, draw: function () { if (S) S.dog = 1; } }],
  draw: function (c, o) {
    var pg = o.page || (o.wx === 'clear' ? (o.wind > 20 ? 'windy' : 'clear') : o.wx), i, q, n, hr = HOUR[o.tod] || 0, first = !c.st.jib3, sum, k; if (!SC[pg]) pg = 'clear'; if (!ED) grow(); t = c.t; dt = Math.min(0.1, c.dt || 0); S = c.st.jib3; noClip();
    if (first) {
      S = c.st.jib3 = { w: {}, pr: {}, h: [1e-9, 1e-9, 1e-9], pg: pg, tw: 99.5, V: 1300.5 + PN.indexOf(pg) * 431 + hr * 157, sx: SC[pg].x + 1e-9, v: SC[pg].v[hr] + 1e-9, lf: 1e-9, hv: 1e-9, pb: 1e-9, wp: 1e-9, sg: 1e-9, sp: 1e-9, cl: 1e-9, m: {}, rb: 1e-9, rw: 0, rt: 1e-9, fq: 2.5, fa: 1e-9, fn: 0, cs: -60.5, dog: 1e-9, bk: {}, cv: {}, rf: {}, lk: -1, wi: -99, wa: 9.5, bm: 1e-9, dk: 1e-9, cr: 1e-9, ha: 1e-9, wet: 1e-9, slu: 1e-9, fld: 1e-9, cap: 1e-9, sea: 1e-9, op: 1e-9, th: SC[pg].t + 1e-9 };
      for (i = 0; i < 12; i++) S.w[PN[i]] = S.pr[PN[i]] = (PN[i] === pg ? 1 : 0) + 1e-9; S.h[hr] = 1; for (n in CPX) S.m[n] = (n.replace('2', '') === pg ? CPX[n] : 136) + 1e-9;
    }
    if (S.pg !== pg) { if (/rain|downpour|hail|sleet/.test(S.pg) && S.tw > 6 && (pg === 'clear' || pg === 'partly')) { S.rw = 1; S.rt = 0; } else if (pg !== 'clear' && pg !== 'partly') S.rw = 0; S.pg = pg; S.tw = 0; } S.tw += dt;
    w1 = S.w; pr = S.pr; q = dt / 10; sum = 1e-9; for (i = 0; i < 12; i++) { n = PN[i]; w1[n] = n === pg ? Math.min(1, w1[n] + q) : Math.max(0, w1[n] - q); sum += w1[n]; } for (i = 0; i < 12; i++) w1[PN[i]] /= sum;
    for (i = 0; i < 12; i++) { n = PN[i]; pr[n] = n === pg ? (S.tw > 3.2 ? Math.min(1, pr[n] + dt / 8) : pr[n]) : Math.max(0, pr[n] - dt / 6); }
    for (i = 0; i < 3; i++) S.h[i] = clamp(S.h[i] + (i === hr ? dt : -dt) / 9, 0, 1); q = S.h[0] + S.h[1] + S.h[2]; D = sm(S.h[0] / q); U = sm(S.h[1] / q); N = sm(S.h[2] / q); q = D + U + N; D /= q; U /= q; N /= q;
    function go(k, to, up, dn, dly) { if (first) S[k] = to + 1e-9; else if (S[k] < to) { if (S.tw > (dly || 0)) S[k] = Math.min(to, S[k] + dt / up); } else S[k] = Math.max(to, S[k] - dt / dn); return S[k]; }
    wet = go('wet', { rain: 1, downpour: 1, sleet: 0.7, hail: 0.1 }[pg] || 0, 11, 13, 4); slu = go('slu', pg === 'sleet' ? 1 : 0, 11, 11, 5); fld = go('fld', pg === 'downpour' ? 1 : 0, 12, 12, 5); q = { rain: 0.1, downpour: 0, sleet: 0.3, snow: 1, storm: 0.9 }[pg]; cap = go('cap', q === undefined ? 0.5 : q, 16, 14, 5); go('ha', pg === 'hail' ? 1 : 0, 10, 12, 5); go('dk', pg === 'snow' ? 1 : pg === 'storm' ? 0.45 : 0, 14, 9, 6); go('cr', pg === 'sleet' ? 1 : 0, 12, 9, 6); sea = go('sea', pg === 'storm' ? 1 : pg === 'windy' ? 0.35 : 0, 9, 11, 3); OPEN = go('op', pg === 'lightning' ? 1 : 0, 9, 9, 1);
    WD = mixw(function (e) { return e.w; }); HZ = mixw(function (e) { return e.z; }); SUN = mixw(function (e) { return e.u; }); MOON = mixw(function (e) { return e.m; }); q = SC[pg].t; S.th += clamp(q - S.th, -5 * dt, 5 * dt); TH = S.th;
    SK = [0, 1, 2].map(function (m) { return mixc(function (e) { return [e.s[0][m], e.s[1][m], e.s[2][m]]; }); }); AMB = mixc(function (e) { return e.a; }); DAMB = mixc(function (e) { return e.r; }); LMP = mixw(function (e) { return e.l[0] * D + e.l[1] * U + e.l[2] * N; });
    if (typeof WFLOOR === 'number') WFLOOR = 0.24; HZC = mix(SK[1], SK[2], 0.6); LC = {}; RC = {}; MF = null;
    k = U * SUN * 0.8 + N * MOON * 0.34 + N * w1.clear * 0.24; WCL = N > U ? (w1.clear > 0.5 ? [120, 230, 190, k] : [214, 230, 255, k]) : mix(SK[2], '#ffd090', 0.35).concat(k); q = N > U ? (w1.clear > 0.5 ? 104 : MX) : SUX; for (i = 0; i < W; i++) { k = (i - q) / (N > U ? 34 : 27); WW[i] = 0.18 + 0.82 * Math.exp(-k * k); }
    if (pg === 'lightning') { S.fq -= dt; if (S.fq <= 0) { S.fn++; S.fq = [5.6, 5.1, 6.7, 5.3, 6.1][S.fn % 5]; S.fa = S.fn % 5 === 2 ? 0.7 : 0.95; } } S.fa = Math.max(0, S.fa - dt); q = S.fa > 0.6 ? (0.95 - S.fa) / 0.35 : S.fa / 0.6; fl = 0; var sf = S.sfr || (S.sfr = STORMF.make({ id: 'icebreaker', x0: 0, x1: 128, y1: 32, top: 2, base: 21, ground: 31, free: [84, 124], light: 1, from: -1, size: 'small', designs: 'AB', haze: 0.35, tint: 0.4 })); STORMF.step(sf, w1.lightning, t); fl = Math.max(fl, sf.flash); FN = S.fn; if (fl > 0.02) { SK[2] = mix(SK[2], '#fff8f0', fl * 0.35); SK[1] = mix(SK[1], '#e8e4ff', fl * 0.12); q = 1 + fl * 0.16 * (1 - D * 0.6); AMB = [Math.min(255, AMB[0] * q), Math.min(255, AMB[1] * q), Math.min(255, AMB[2] * q)]; LC = {}; k = 0.45 * fl; WCL = mix(WCL, '#f0ecff', fl).concat(WCL[3] + k); }

    /* the voyage */
    q = SC[pg].x - S.sx; S.sx += clamp(q * 0.4, -2.5, 2.5) * dt; if (Math.abs(q) < 0.02) S.sx = SC[pg].x; SX = Math.round(S.sx); q = SC[pg].v[hr]; S.v += clamp(q - S.v, -dt * 1.2, dt * 1.2); ride(); CAM = S.V - S.sx + CX; S.cl += dt * (0.5 + Math.abs(WD) * 3); S.sp += dt; if (first) for (i = 0; i < 40; i++) { dt = 0.1; S.V -= S.v * 0.1; ride(); }
    q = SC[pg].b[hr]; go('bm', q, 4, 4, 2);
    for (n in CPX) { q = S.m[n]; if (n === 'storm' || n === 'hail') continue; if (n.replace('2', '') === pg) { if (q > 133) q = S.m[n] = 135; S.m[n] = q + clamp(CPX[n] + 4 * Math.sin(t * 0.06 + CPX[n]) - q, -13 * dt, 13 * dt); } else if (q < 136) S.m[n] = q > -72 ? q - 13 * dt : 136; }
    S.cs += 12 * dt; if (S.cs > 190) S.cs = -100; S.rt += dt; q = S.rw && S.rt > 8 && S.rt < 85 && hr === 0; S.rb = clamp(S.rb + (q ? dt / 7 : -dt / 10), 0, 1);

    /* ---- draw ---- */
    if (w1.clear * (D + U) > 0.6) S.dog = 1; S.dg = (S.dg || 0) + clamp((S.dog ? 1 : 0) - (S.dg || 0), -dt / 4, first ? 1 : dt / 4); S.dog = 0;
    sky(); if (S.sfr.on) STORMF.draw(S.sfr, fb, 128, 64, [D, U, N], SK, null, null); rainbow(); coast(); ice(); rift(); bergs(); seaSmoke(0); whale(); ridges(false); if (w1.partly * D > 0.05) cloudShade(w1.partly * D); seaSmoke(1);
    shade(); cracks(); plates(0); ship(); bigSlab(); plates(1); foam(); scuppers(); pool(); snakes(); ridges(true); glitter(); seaSmoke(2); blizzard(); beams(); falling();
  }
});
})(Math);
