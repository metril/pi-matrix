/* Model Railway: a landscape on a table under an attic window, seen close, built as real small geometry (boxes, roofs, a height map) and looked at through one camera,
   so that trains keep both axles on the rails in bends and on slopes, pass behind houses and under arches, and every shadow falls away from the real sun or moon.
   One loop, two trains half a lap apart: along the front, up through the hill, over the viaduct. What the weather does out there reaches the tiny land at true size:
   by the light of the window, and through the tilted middle pane (leaves as big as the station, hailstones like boulders, powder snow, mist, draught). */
var PG = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'], N = W * H, M = Math;
var CLR = 0, PAR = 1, WIN = 2, CLO = 3, FOG = 4, RAI = 5, DOW = 6, HAI = 7, SLE = 8, SNO = 9, LIG = 10, STO = 11, Z0 = 1.1e-7;
function hx(h) { var v = parseInt(h.charAt(0) === '#' ? h.slice(1) : h, 16); return [(v >> 16) + Z0, (v >> 8 & 255) + Z0, (v & 255) + Z0]; }
function cols(s) { return s.split('|').map(function (r) { return r.split(' ').map(hx); }); }
function sm(a) { return a <= 0 ? 0 : a >= 1 ? 1 : a * a * (3 - 2 * a); }
function mx3(a, b, t) { return [a[0] + (b[0] - a[0]) * t + Z0, a[1] + (b[1] - a[1]) * t + Z0, a[2] + (b[2] - a[2]) * t + Z0]; }
function tow(v, g, r) { return v < g ? M.min(g, v + r) : M.max(g, v - r); }
var HT = new Float32Array(4096); for (var q0 = 0; q0 < 4096; q0++) HT[q0] = hsh(q0 * 1.37 + 3);
function h2(X, Y) { return HT[(X * 73 + Y * 151 + 90000) & 4095]; }
function nz(x, y) { var X = M.floor(x), Y = M.floor(y), u = x - X, v = y - Y; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); var a = h2(X, Y), b = h2(X + 1, Y), c = h2(X, Y + 1), d = h2(X + 1, Y + 1); return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v; }
/* ---- camera ---- */
var TH = 27 * M.PI / 180, CS = M.cos(TH), SN = M.sin(TH), FO = 205, DI = 215, CY = 2 + SN * DI, CZ = 20 - CS * DI, PY = 40.5;
function prj(x, y, z) { var dy = y - CY, dz = z - CZ, d = -SN * dy + CS * dz, k = FO / d; return [64 + x * k, PY - (CS * dy + SN * dz) * k, d, k]; }
/* ---- the line: one closed loop, points every half unit [x, y, z, heading] ---- */
var RL = [], RN, FRX = 0, PORT1, PORT2;
(function () {
  function add(x, y, z) { RL.push(x + Z0, y + Z0, z + Z0); }
  var P = [], i, a, n, x, z, p, q, d, acc = 0, out, L = 0;
  for (x = -80; x < 27; x += .25) P.push([x, 1.4, 10]);
  for (a = 0; a < 90; a += .6) P.push([27 + 26 * M.sin(a * M.PI / 180), 1.4 + 2.6 * sm(a / 90), 36 - 26 * M.cos(a * M.PI / 180)]);
  for (i = 0; i <= 160; i++) { a = i / 160; n = 1 - a; P.push([53 * n * n * n + 3 * 53 * n * n * a + 3 * 58 * n * a * a + 32 * a * a * a, 4 + 10 * sm(a), 36 * n * n * n + 3 * 49 * n * n * a + 3 * 50 * n * a * a + 50 * a * a * a]); }
  for (x = 32; x > -86; x -= .25) P.push([x, 14, 50]);
  for (a = 0; a < 180; a += .8) P.push([-86 - 20 * M.sin(a * M.PI / 180), 14 - 12.6 * sm(a / 180), 30 + 20 * M.cos(a * M.PI / 180)]);
  for (x = -86; x < -80.1; x += .25) P.push([x, 1.4, 10]);
  P.push(P[0]); out = 0; add(P[0][0], P[0][1], P[0][2]);
  for (i = 1; i < P.length; i++) { p = P[i - 1]; q = P[i]; d = M.sqrt((q[0] - p[0]) * (q[0] - p[0]) + (q[2] - p[2]) * (q[2] - p[2])); while (acc + d >= .5) { a = (.5 - acc) / d; p = [p[0] + (q[0] - p[0]) * a, p[1] + (q[1] - p[1]) * a, p[2] + (q[2] - p[2]) * a]; add(p[0], p[1], p[2]); d -= .5 - acc; acc = 0; } acc += d; }
  RL = new Float32Array(RL); RN = RL.length / 3; })();
var LEN = RN * .5, RPX = Z0, RPY = Z0, RPZ = Z0;
function rail(s) { s = s / LEN; s = (s - M.floor(s)) * RN; var i = M.floor(s), f = s - i, j; if (i >= RN) i = 0; j = i + 1 >= RN ? 0 : i + 1; i *= 3; j *= 3; RPX = RL[i] + (RL[j] - RL[i]) * f; RPY = RL[i + 1] + (RL[j + 1] - RL[i + 1]) * f; RPZ = RL[i + 2] + (RL[j + 2] - RL[i + 2]) * f; }
/* distance to the visible rails on the ground, for ballast and rails */
function nearRail(x, z, hi) { var b = 99, i, dx, dz, d; if (hi) return M.abs(z - 50); if (x <= 27) return M.abs(z - 10); if (z > 36) return M.abs(x - 53); dx = x - 27; dz = z - 36; return M.abs(M.sqrt(dx * dx + dz * dz) - 26); }
/* ---- the land ---- */
function rivX(z) { return -9 + 5 * M.sin(z * .075 + .6) - z * .06; }
function rivW(z) { return 6.2 - z * .02; }
function land(x, z) {
  var h, d, r, e, k; d = (x - 50) / 33; e = (z - 61) / 23; r = d * d + e * e; h = 29 * M.exp(-M.pow(r, 1.35) * 1.25) * (1 + .1 * M.sin(x * .19 + 1 + z * .1)); if (h < 1) h *= h;
  d = (x + 34) / 30; e = (z - 74) / 11; h = M.max(h, 4 * M.exp(-(d * d + e * e)));
  /* room for the lines and the yard */
  k = nearRail(x, z, false); if (x > 10 && z < 40) h = M.min(h, 1 + (4 - 1) * sm((M.atan2(x - 27, 36 - z)) / 1.5) + M.max(0, k - 4.5) * 1.5); 
  if (z < 40 && x < 50) h = M.min(h, 1 + M.max(0, z - 36) * 1.2);
  d = M.abs(x - rivX(z)); r = rivW(z); if (d < r + 3) h = M.min(h, d < r ? -1.6 : -1.6 + (d - r) * .9); 
  k = M.abs(z - 50); if (x > 6 && x < 30) { if (k < 3.6) h = 14; else if (z < 50) h = M.min(h, 14 - (k - 3.6) * 1.7); else h = M.min(M.max(h, 14 - (k - 3.6) * 2), 14 + (x < 28 ? 0 : (k - 3.6) * 1.8)); if (z < 50 && k >= 3.6) h = M.max(h, 14 - (k - 3.6) * 1.7); } if (x >= 28 && x < 40 && z > 53.6) h = M.min(h, 14 + (x - 28) * 1.7); if (x >= 28 && x < 48) h = M.max(h, 24.5 * sm((x - 27.6) / 3) - M.max(0, z - 52) * 9 - M.max(0, 45.2 - z) * (z < 41.6 ? 9 : 1.5) - M.max(0, x - 40) * 1.2); if (x <= 6 && x > -12) h = M.min(h, 1 + M.max(0, x) * .3 + M.max(0, z - 60) * .5); k = nearRail(x, z, false);
  if (k < 3.2 && d > r + 2.4 && h < 6) h = M.max(h, x > 27 ? h : 1);
  return M.max(h, d < r + 3 ? -1.6 : .2 + .5 * nz(x * .1, z * .1)); }
var GX = 176, GZ = 100, HG = null;
function hAt(x, z) { x += 88; if (x < 0 || x > GX - 2 || z < 0 || z > GZ - 2) return -50; var X = x | 0, Z = z | 0, u = x - X, v = z - Z, i = Z * GX + X, a = HG[i], b = HG[i + 1], c = HG[i + GX], d = HG[i + GX + 1]; return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v; }
/* ---- solid things: boxes, gable roofs (ridge along x or z), a pyramid roof; col side, front, top ---- */
var BX = [], WN = [], LP = []; /* boxes, windows of houses, lamps */
function B(x0, x1, y0, y1, z0, z1, c, kind, o) { o = o || {}; var b = { x0: x0, x1: x1, y0: y0, y1: y1, z0: z0, z1: z1, c: hx(c), k: kind || 0, t: o.t || 0, s: o.s === undefined ? 1 : o.s, id: BX.length, w: o.w || null, c2: o.c2 ? hx(o.c2) : null }; BX.push(b); return b; }
/* a house: x, z of the middle, width, depth, wall height, roof height, wall and roof colour, ridge along x? */
function soft(c) { c = mx3(hx(c), [214, 206, 226], .24); return '#' + ((1 << 24) + (c[0] << 16) + (c[1] << 8) + (c[2] | 0)).toString(16).slice(1); }
function house(x, z, w, d, h, rh, wc, rc, rx) { var y = .3; wc = soft(wc); rc = soft(rc); B(x - w / 2, x + w / 2, y, y + h, z - d / 2, z + d / 2, wc, 0, { t: 1, w: [w, h] }); B(x - w / 2 - .7, x + w / 2 + .7, y + h - .1, y + h + rh, z - d / 2 - .7, z + d / 2 + .7, rc, rx ? 1 : 2, { c2: wc }); }
(function () {
  /* town */
  house(-60, 30, 9, 7, 6, 4, '#ffd9a0', '#e8584c', true); house(-36.5, 29, 8, 7, 5.5, 4, '#ffb0a0', '#2c9c94', true);
  house(-51, 40, 8, 7, 7, 4, '#c8e8a8', '#d84860', false); house(-32, 38, 8, 7, 6.5, 4, '#f8c0dc', '#6c58b8', true); 
  /* church with its spire */
  B(-45.4, -40.6, .3, 12.5, 37, 42, '#fff4e0', 0, { t: 2 }); B(-46, -40, 12.4, 20, 36.4, 42.6, '#3c74c0', 3);
  /* station: platform, building, canopy */
  B(-62, -32, .3, 2.2, 13.4, 18, '#f4dcc8', 0, { t: 3 }); B(-54, -40, 2.2, 7, 15.6, 18.6, '#f07868', 0, { t: 4 }); B(-56, -38, 7, 8.2, 13.8, 19, '#fff0d0', 4, {});
  /* viaduct */
  B(-90, 8, 12.2, 14, 46.6, 53.4, '#f8d8c4', 0, { t: 5 }); B(-90, 8, 6.4, 12.2, 47.2, 52.8, '#e8b8a8', 5, {}); for (var x = -86; x < 8; x += 10) B(x - 1.5, x + 1.5, -2, 7, 47, 53, '#f0c4b0', 0, { t: 6 });
  B(-90, 8, 14, 15, 46.4, 47, '#fff0dc', 0, {}); 
  /* girder bridge of the front line */
  B(-19, 2, .2, 1.1, 7, 13, '#c8d4e4', 0, {}); B(-19, 2, 1.1, 2.6, 6.6, 7.1, '#e8605c', 0, { t: 7 });
  /* upper tunnel mouth, lower tunnel mouth */
  B(48.2, 57.8, 3, 14.6, 40, 42, '#e8c0b4', 6, {}); B(47.4, 58.6, 14.6, 16, 39.6, 42, '#fff0dc', 0, {});
  B(29, 32, 13, 24.6, 45.4, 54.6, '#e8c0b4', 0, { t: 6 }); B(28.4, 32.6, 24.6, 26, 44.8, 55, '#fff0dc', 0, {});
  /* engine shed with three stalls, coal stage */
  B(17, 41, .3, 8, 34, 40, '#e89878', 0, { t: 8 }); B(16, 42, 8, 11.4, 33.4, 41, '#4c70b0', 1, { c2: '#e89878' });
})();
function shedArch(u, y) { var c = u - M.floor(u / 8) * 8 - 4; return M.abs(c) < 2.7 && y < 4 + M.sqrt(M.max(0, 7.3 - c * c)); }
/* one ray against one thing. Result in HT_ (distance), HN (normal axis code), HP (position) */
var hT = Z0, hF = 0, hX = Z0, hY = Z0, hZ = Z0;
function hit(b, ox, oy, oz, dx, dy, dz, tm) {
  var t0 = -1e9, t1 = tm, a, c, f = 0;
  a = (b.x0 - ox) / dx; c = (b.x1 - ox) / dx; if (a > c) { a += c; c = a - c; a -= c; } if (a > t0) { t0 = a; f = dx > 0 ? 1 : 2; } if (c < t1) t1 = c;
  a = (b.z0 - oz) / dz; c = (b.z1 - oz) / dz; if (a > c) { a += c; c = a - c; a -= c; } if (a > t0) { t0 = a; f = dz > 0 ? 3 : 4; } if (c < t1) t1 = c;
  a = (b.y0 - oy) / dy; c = (b.y1 - oy) / dy; if (a > c) { a += c; c = a - c; a -= c; } if (a > t0) { t0 = a; f = dy < 0 ? 5 : 6; } if (c < t1) t1 = c;
  if (t0 >= t1 || t1 < 1e-3) return false;
  if (b.k === 1 || b.k === 2 || b.k === 3) return roof(b, ox, oy, oz, dx, dy, dz, M.max(t0, 1e-3), t1, f);
  if (t0 < 1e-3) return false; hT = t0; hF = f;
  if (b.k === 5) { /* arches: the front wall has holes */ a = ox + dx * t0; c = oy + dy * t0; a = a + 86; a = a - M.floor(a / 10) * 10 - 5; if (c < 7 + M.sqrt(M.max(0, 12.2 - a * a)) && M.abs(a) < 3.5) { t0 = (b.z1 - .01 - oz) / dz; if (t0 < t1) { a = ox + dx * t0 + 86; a = a - M.floor(a / 10) * 10 - 5; c = oy + dy * t0; if (c > 7 + M.sqrt(M.max(0, 12.2 - a * a)) || M.abs(a) > 3.5) { hT = t0 - 1; hF = 7; return true; } } return false; } }
  return true; }
function roof(b, ox, oy, oz, dx, dy, dz, t0, t1, f) { /* step along the short way through the box */
  var i, t, p, u, g, w = (b.x1 - b.x0) / 2, d = (b.z1 - b.z0) / 2, mx = b.x0 + w, mz = b.z0 + d, h = b.y1 - b.y0, a, c; for (i = 0; i <= 14; i++) { t = t0 + (t1 - t0) * i / 14; p = oy + dy * t - b.y0; a = M.abs(oz + dz * t - mz) / d; c = M.abs(ox + dx * t - mx) / w; u = b.k === 1 ? a : b.k === 2 ? c : M.max(a, c); if (p <= h * (1 - u) + .05) { hT = t; if (i === 0 && (b.k === 1 ? f < 3 : b.k === 2 ? f === 3 || f === 4 : false)) hF = f + 20; else if (b.k === 1 || b.k === 3 && a >= c) hF = oz + dz * t < mz ? 13 : 14; else hF = ox + dx * t < mx ? 11 : 12; return true; } } return false; }
/* nearest thing on a ray; tm limits it. Returns box index, -2 land, -1 nothing */
function trace(ox, oy, oz, dx, dy, dz, tm, any, list) {
  var best = -1, bt = tm, bf = 0, i, L = list || BX, t, a, b, y, st, k, lo; dx += 1e-6; dy += 1e-6; dz += 1e-6;
  for (i = 0; i < L.length; i++) if (hit(L[i], ox, oy, oz, dx, dy, dz, bt)) { if (any) return 1; bt = hT; best = L[i].id; bf = hF; }
  /* land: march, then halve */
  st = any ? 1.3 : 1.5; a = any ? .6 : M.max(0, (40 - oy) / dy, (0 - oz) / dz); lo = a;
  for (k = 0; k < 90; k++) { if (a > bt) break; y = oy + dy * a; t = oz + dz * a; if (dy > 0 && y > 40 || t > 75 || dy < 0 && y < -4) break; if (y < hAt(ox + dx * a, t)) { if (any) return 1; b = a; for (i = 0; i < 6; i++) { t = (lo + b) / 2; if (oy + dy * t < hAt(ox + dx * t, oz + dz * t)) b = t; else lo = t; } if (b < bt) { bt = b; best = -2; } break; } lo = a; a += st; }
  if (any) return 0; hT = bt; hF = bf; hX = ox + dx * bt; hY = oy + dy * bt; hZ = oz + dz * bt; return best; }
/* ---- trees: x, z, height, kind (0 bottle-brush fir, 1 leafy) ---- */
var TR = [[13, 45, 7, 0], [37, 44, 9, 0], [44, 47, 9, 0], [62, 45, 10, 1], [70, 50, 12, 0], [40, 62, 10, 0], [50, 66, 11, 0], [59, 60, 11, 0], [68, 66, 10, 1], [-65, 31, 9, 0], [66, 24, 8, 1], [72, 32, 10, 0]];
var LDIR = [[-.56, .72, -.4], [-.34, .4, .85], [.2, .62, .76]];
LDIR.forEach(function (d) { var l = M.sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]); d[0] /= l; d[1] /= l; d[2] /= l; });
/* ---- maps made once, on the first picture ---- */
var RDY = false, REG, ALB, SHD, SKY_, DEP, SNW, WET, WID, WIW, WXM, WYM, WZM, LID, LVA, RFW, RFI, RVM, SNR;
/* lamps that stand or hang on something: x, y, z, reach, group */
var LAMPS = [[-60, 8, 17.4, 15], [-34, 8, 17.4, 15], [-20.5, 8, 30, 13], [29, 7, 31.5, 16], [7, 9, 28, 13], [53, 11, 37, 11], [-50, 7, 31, 12], [24, 21, 54, 10]];
var gR = Z0, gG = Z0, gB = Z0, gx = Z0, gy = 1 + Z0, gz = Z0, gS = Z0, gW = -1, gM = 0;
function col3(c, k) { gR = c[0] * k; gG = c[1] * k; gB = c[2] * k; }
var K_GRA = cols('5cc060|74d068|90dc70|48ac68')[0].concat ? [hx('5cbc60'), hx('78d068'), hx('9ade70'), hx('46a86c')] : 0, K_ROC = [hx('e8ccc8'), hx('d0b0bc'), hx('b498b0')], K_BAL = hx('c0a8bc'), K_SLE = hx('8c6c90'), K_RAI = hx('f0f4ff'), K_ROA = hx('c4c0d4'), K_RIV = hx('38b8e0'), K_SAN = hx('f4e0a8'), K_PIT = hx('8890b0'), K_COA = hx('484868'), K_WHI = hx('ffffff'), K_WIN = hx('6888b0'), K_DAR = hx('403858');
function landSurf(x, y, z) {
  var e = .7, hx1 = hAt(x + e, z) - hAt(x - e, z), hz1 = hAt(x, z + e) - hAt(x, z - e), l = M.sqrt(hx1 * hx1 + hz1 * hz1 + 4 * e * e), d, n, k, a, r; gx = -hx1 / l; gy = 2 * e / l; gz = -hz1 / l; gS = 1; gM = 1; if (z < .5) { col3(y > -.6 ? EDF[1] : EDF[0], 1); gx = 0; gy = 0; gz = -1; gS = 0; return; }
  d = M.abs(x - rivX(z)); r = rivW(z); if (d < r + .6 && y < 0) { col3(K_RIV, 1); gM = 2; gx = gz = 0; gy = 1; gS = 0; return; } if (d < r + 1.6 && y < .4) { col3(K_SAN, 1); return; }
  k = nearRail(x, z, false); if (k < 3.6 && (z < 41 && (x < 28 || k < 3.6))) { if (x > 27 && z < 9) k = 9; else { gS = k < 2.8 ? .22 : .8; a = x <= 27 ? x : z > 36 ? z : 26 * M.atan2(x - 27, 36 - z); if (M.abs(k - 1.7) < .42) { col3(K_RAI, 1); gS = .25; } else if (k < 2.7 && (a - M.floor(a / 2.4) * 2.4) < 1.05) col3(K_SLE, 1.14); else col3(K_BAL, 1); return; } }
  k = nearRail(x, z, true); if (k < 3 && x > 5 && x < 34 && y < 15) { col3(k > 1.3 && k < 2.1 ? K_RAI : K_BAL, 1); gS = .25; return; }
  /* turntable pit and yard track */
  d = M.sqrt((x - TTX) * (x - TTX) + (z - TTZ) * (z - TTZ)); if (d < 9.6 && y < 2) { col3(d > 8.6 ? K_BAL : K_PIT, d > 8.6 ? 1.14 : 1); return; }
  if (y < 1.6 && x > 14 && x < 44 && z > 26 && z < 35) { a = x - 17; a = a - M.floor(a / 8) * 8 - 4; a = M.abs(a); if (M.abs(a - 1.6) < .4) col3(K_RAI, 1); else col3(K_BAL, a < 2.4 ? .92 : 1); return; }
  if (y < 1.6 && x > 3 && x < 48 && z > 14.5 && z < 36) { col3(K_BAL, 1); return; }
  /* road over the crossing, town square */
  a = -23 + 0 * z; if (y < 1.6 && z > 0 && z < 34 && M.abs(x + 20.8) < 2.1) { col3(K_ROA, M.abs(x + 20.8) < .3 && (z - M.floor(z / 3) * 3) < 1.6 ? 1.15 : 1); gM = 3; return; }
  if (y < 1.6 && z > 29.5 && z < 33.5 && x < -18.7) { col3(K_ROA, 1); gM = 3; return; }
  if (y < 1.6 && z > 2 && z < 6 && x > -19 && x < 3 && 0) return;
  n = nz(x * .13, z * .16) * .7 + nz(x * .4, z * .5) * .3; if (gy < .5 && y > 3) { a = (y + n * 3 + x * .12) / 3.1; a = a - M.floor(a); col3(K_ROC[a < .3 ? 1 : a < .42 ? 2 : 0], 1); gS = .3; return; }
  if (z < 46 && x < 48) { col3(mx3(K_GRA[0], K_GRA[1], n > .55 ? .85 : .5), 1); return; } col3(K_GRA[n > .62 ? 2 : n > .42 ? 1 : n > .27 ? 0 : 3], 1); }
var EDF = [hx('5890c4'), hx('a8dcec')]; var TTX = 29, TTZ = 24;
/* colour of a solid thing where the ray met it */
function boxSurf(b, f, x, y, z) {
  var u, v, n, w, a, c, r2, cc = b.c, k = 1, nx = 0, ny = 0, nz1 = 0; gS = 0; gW = -1; gM = 1;
  if (f > 20) { f -= 20; cc = b.c2 || cc; } if (f === 1) nx = -1; else if (f === 2) nx = 1; else if (f === 3) nz1 = -1; else if (f === 4) nz1 = 1; else if (f === 5) { ny = 1; gS = 1; } else if (f === 7) { ny = -.4; nz1 = -.4; k = .55; }
  else if (f > 10) { r2 = b.k === 3 ? 1.9 : 1.2; ny = .72; if (f === 11) nx = -.69; else if (f === 12) nx = .69; else if (f === 13) nz1 = -.69; else nz1 = .69; gS = b.k === 3 ? .35 : .92; v = y - b.y0; if (b.k !== 3) k = (v / 1.3 - M.floor(v / 1.3)) < .3 ? .9 : 1.03; }
  col3(cc, k); gx = nx; gy = ny; gz = nz1;
  if (b.t === 1 && f < 5) { u = f < 3 ? z - b.z0 : x - b.x0; w = f < 3 ? b.z1 - b.z0 : b.x1 - b.x0; n = M.max(1, M.round(w / 3.4)); a = u / w * n; c = M.floor(a); a = (a - c - .5) * w / n; v = y - b.y0; r2 = v > 3.9 ? 1 : 0; if (f === 3 && c === (n >> 1) && r2 === 0 && v < 3) { if (M.abs(a) < .85) col3(K_DAR, 1.2); } else if (M.abs(a) < .95 && (r2 ? v > 4.2 && v < 5.9 : v > 1.4 && v < 3.1)) { col3(K_WIN, 1); gW = (b.id * 3 + c * 2 + r2) % 24; } else if (v > b.y1 - b.y0 - .5) col3(cc, 1.1); }
  else if (b.t === 2 && f < 5) { v = y - b.y0; u = f < 3 ? z - 39.5 : x + 43; if (v > 8.4 && v < 11.6 && M.abs(u) < 1.5) { col3(K_WHI, 1); gW = 24; } else if (v > 3 && v < 6.6 && M.abs(u) < .9) { col3(K_WIN, 1); gW = 25; } }
  else if (b.t === 3 && f === 5) { if (z < 14.4) col3(K_WHI, 1); }
  else if (b.t === 4 && f === 3) { u = (x - b.x0) / 2.8; a = u - M.floor(u); if (a > .22 && a < .8 && y > 3.4 && y < 6.2) { col3(K_WIN, 1); gW = 26 + (M.floor(u) & 1); } }
  else if (b.k === 5 && f === 3) { u = x + 86; u = u - M.floor(u / 10) * 10 - 5; a = M.sqrt(u * u + (y - 7) * (y - 7)); if (y > 7 && a > 3.4 && a < 4.5) col3(cc, 1.12); else if (((M.floor(y / 1.6) + M.floor(x / 3)) & 3) === 0) col3(cc, .94); }
  else if (b.t === 5 && f === 3) { if (y < 12.8) col3(cc, .86); }
  else if (b.t === 5 && f === 5) { k = M.abs(z - 50); a = x - M.floor(x / 2.2) * 2.2; if (M.abs(k - 1.6) < .5) { col3(K_RAI, 1); gS = .15; } else { gS = .25; col3(a < 1 && k < 2.6 ? K_SLE : K_BAL, 1); } }
  else if (b.t === 7 && f === 3) { u = x - M.floor(x / 5) * 5; a = M.abs(M.abs(u - 2.5) - (y - 1.1) * 1.6); if (y < 2.1 && a > .7) { col3(K_DAR, 1.4); } }
  else if (b.k === 6 && f === 3) { u = x - 53; if (M.abs(u) < 3.4 && y < 9 + M.sqrt(M.max(0, 11.6 - u * u))) { col3(K_DAR, .8); gW = 30; } else if (M.sqrt(u * u + (y > 9 ? (y - 9) * (y - 9) : 0)) < 4.4) col3(K_WHI, .97); }
  else if (b.t === 9 && f === 3) { u = (x - b.x0) / 1.7; if (y > 2 && y < 3 && u - M.floor(u) > .25) col3(K_WIN, .9); }
  else if (b.t === 8 && f === 3) { u = x - 17; if (shedArch(u, y - .3)) { col3(K_DAR, 1); gW = 28; } else if (y > 7) col3(cc, 1.1); } }
function sunAt(x, y, z, d) { var i, t, a, b, r, h, q, T; if (trace(x, y, z, d[0], d[1], d[2], 90, true, CST)) return 0; for (i = 0; i < TR.length; i++) { T = TR[i]; a = T[0] - x; b = T[1] - z; t = (a * d[0] + b * d[2]) / (d[0] * d[0] + d[2] * d[2]); if (t < .5) continue; q = y + d[1] * t - T[4]; if (q < 1 || q > T[2]) continue; r = (1.05 - q / T[2]) * T[2] * .3; a -= d[0] * t; b -= d[2] * t; if (a * a + b * b < r * r) return 0; } return 1; }
var CST = null;
function build() {
  var x, y, p, i, j, s, P, L, id, d, cx, cy, dx, dy, dz, o = CZ, w, n, a, b, e, q, r, l, T; RDY = true; buildSky();
  HG = new Float32Array(GX * GZ); for (y = 0; y < GZ; y++) for (x = 0; x < GX; x++) HG[y * GX + x] = land(x - 88, y);
  for (i = 0; i < TR.length; i++) TR[i][4] = hAt(TR[i][0], TR[i][1]);
  REG = new Uint8Array(N); D4 = new Float32Array(SW * SH2); ALB = new Float32Array(N * 3); SHD = new Float32Array(N * 3); SKY_ = new Float32Array(N); DEP = new Float32Array(N); SNW = new Float32Array(N); WID = new Int8Array(N).fill(-1); WIW = new Float32Array(N); WXM = new Float32Array(N); WYM = new Float32Array(N); WZM = new Float32Array(N); LID = new Int8Array(N).fill(-1); LVA = new Float32Array(N); RVM = new Float32Array(N); RFW = new Float32Array(N); RFI = new Int8Array(N).fill(-1);
  for (i = 0; i < BX.length; i++) { b = BX[i]; b.a = [1e9, 1e9, -1e9, -1e9]; for (j = 0; j < 8; j++) { q = prj(j & 1 ? b.x1 : b.x0, j & 2 ? b.y1 : b.y0, j & 4 ? b.z1 : b.z0); b.a[0] = M.min(b.a[0], q[0] - 1); b.a[2] = M.max(b.a[2], q[0] + 1); b.a[1] = M.min(b.a[1], q[1] - 1); b.a[3] = M.max(b.a[3], q[1] + 1); } }
  CST = BX.filter(function (b) { return b.t !== 5 || b.k !== 0; });
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) { p = y * W + x; L = []; for (i = 0; i < BX.length; i++) { b = BX[i].a; if (x + 1 >= b[0] && x <= b[2] && y + 1 >= b[1] && y <= b[3]) L.push(BX[i]); } n = 0; for (s = 0; s < 4; s++) D4[(y * 2 + (s >> 1)) * SW + x * 2 + (s & 1)] = 1e4;
    for (s = 0; s < 4; s++) { cx = x + (s & 1 ? .75 : .25) - 64; cy = PY - y - (s & 2 ? .75 : .25); dx = cx / FO; dy = -SN + CS * cy / FO; dz = CS + SN * cy / FO; l = M.sqrt(dx * dx + dy * dy + dz * dz); dx /= l; dy /= l; dz /= l; gW = -1; id = trace(0, CY, CZ, dx, dy, dz, 1e3, false, L); if (id === -1) continue; if (id === -2 && hZ < 0) continue; n++; 
      P = [hX, hY, hZ]; d = hT / l; D4[(y * 2 + (s & 2 ? 1 : 0)) * SW + x * 2 + (s & 1)] = d; if (id === -2) landSurf(hX, hY, hZ); else boxSurf(BX[id], hF, hX, hY, hZ);
      ALB[p * 3] += gR; ALB[p * 3 + 1] += gG; ALB[p * 3 + 2] += gB; DEP[p] += d; SNW[p] += gS * (gy > .5 ? 1 : .3); if (gW >= 0) { WID[p] = gW; WIW[p] += .25; } if (gM === 2) RVM[p] += .25; if (gM === 3) RFW[p] += .25; WXM[p] += P[0]; WYM[p] += P[1]; WZM[p] += P[2]; SKY_[p] += .72 + .28 * gy - .1 * gz;
      if (s === 0 || s === 3) for (i = 0; i < 3; i++) { T = LDIR[i]; a = gx * T[0] + gy * T[1] + gz * T[2]; if (a > 0.02) SHD[p * 3 + i] += 2 * M.min(1, a * 1.25 + .1) * sunAt(P[0] + gx * .25, P[1] + gy * .25 + .1, P[2] + gz * .25, T); }
      if (s === 0) for (i = 0; i < LAMPS.length; i++) { T = LAMPS[i]; a = T[0] - P[0]; b = T[1] - P[1]; e = T[2] - P[2]; r = M.sqrt(a * a + b * b + e * e); q = 1 - r / T[3]; if (q > 0) { a = q * q * (.35 + .65 * M.max(0, (a * gx + b * gy + e * gz) / r)) * 1.5; if (a > LVA[p]) { LVA[p] = a; LID[p] = i; } } } }
    if (n >= 2) { REG[p] = 1; for (i = 0; i < 3; i++) { ALB[p * 3 + i] /= n; SHD[p * 3 + i] /= n; } DEP[p] /= n; SNW[p] /= n; WXM[p] /= n; WYM[p] /= n; WZM[p] /= n; SKY_[p] /= n; } else { DEP[p] = 1e4; WID[p] = -1; } }  buildMore(); FOGM = new Float32Array(N); for (p = 0; p < N; p++) if (REG[p] === 1) FOGM[p] = fogAt(WXM[p], WYM[p], WZM[p]); }
/* ---- moving things: drawn four samples to a pixel into one buffer with depth, then laid over the land ---- */
var SW = 256, SH2 = 128, D4 = null, ZB = new Float32Array(SW * SH2), CR_ = new Float32Array(SW * SH2), CG_ = new Float32Array(SW * SH2), CB_ = new Float32Array(SW * SH2), DX0 = 0, DX1 = 0, DY0 = 0, DY1 = 0, PZ = new Float32Array(N);
var Opx = Z0, Opy = Z0, Opz = Z0, Oux = 1 + Z0, Ouz = Z0, Osl = Z0, Osn = Z0, Ofg = Z0, Olm = Z0;
var La = new Float64Array(3), Lb = new Float64Array(3), Ld = new Float64Array(3), Lh = new Float64Array(3), Lw = new Float64Array(3); /* sky light, sun light, direction, haze, lamps */
function obj(x, y, z, ux, uz, sl) { Opx = x; Opy = y; Opz = z; Oux = ux; Ouz = uz; Osl = sl; }
var RR = Z0, RG = Z0, RB = Z0, OSF = 1 + Z0;
/* a colour under the light: normal in the thing's own frame; em: shines by itself */
function shade(c, nx, ny, nz1, k, em) {
  var X = nx * Oux - nz1 * Ouz, Z = nx * Ouz + nz1 * Oux, d = X * Ld[0] + ny * Ld[1] + Z * Ld[2], a = .8 + .24 * ny - .12 * Z, s = d > 0 ? d * OSF : 0, w = Olm * (.75 + .25 * ny - .15 * Z); s = s > 0 ? s * 1.1 + .06 : 0; a *= k; s *= k; w *= k;
  RR = c[0] * ((La[0] * a + Lb[0] * s + Lw[0] * w) * (1 - em) + 255 * em) / 255; RG = c[1] * ((La[1] * a + Lb[1] * s + Lw[1] * w) * (1 - em) + 255 * em) / 255; RB = c[2] * ((La[2] * a + Lb[2] * s + Lw[2] * w) * (1 - em) + 255 * em) / 255;
  if (Ofg > .01 && em < .5) { RR += (Lh[0] - RR) * Ofg; RG += (Lh[1] - RG) * Ofg; RB += (Lh[2] - RB) * Ofg; } }
function put(i, d) { ZB[i] = d; CR_[i] = RR; CG_[i] = RG; CB_[i] = RB; }
var bX0 = 0, bX1 = 0, bY0 = 0, bY1 = 0;
function bounds(x0, x1, y0, y1, z0, z1) {
  var i, lx, ly, lz, X, Y, Z, a0 = 1e9, a1 = -1e9, b0 = 1e9, b1 = -1e9, d, k, sx, sy; for (i = 0; i < 8; i++) { lx = i & 1 ? x1 : x0; ly = i & 2 ? y1 : y0; lz = i & 4 ? z1 : z0; X = Opx + lx * Oux - lz * Ouz; Z = Opz + lx * Ouz + lz * Oux - CZ; Y = Opy + ly + Osl * lx - CY; d = -SN * Y + CS * Z; k = FO / d; sx = 64 + X * k; sy = PY - (CS * Y + SN * Z) * k; if (sx < a0) a0 = sx; if (sx > a1) a1 = sx; if (sy < b0) b0 = sy; if (sy > b1) b1 = sy; }
  bX0 = M.max(0, M.floor(a0 * 2)); bX1 = M.min(SW - 1, M.ceil(a1 * 2)); bY0 = M.max(0, M.floor(b0 * 2)); bY1 = M.min(SH2 - 1, M.ceil(b1 * 2)); if (bX0 > bX1 || bY0 > bY1) return false;
  if (bX0 < DX0) DX0 = bX0; if (bX1 > DX1) DX1 = bX1; if (bY0 < DY0) DY0 = bY0; if (bY1 > DY1) DY1 = bY1; return true; }
var F0 = new Float64Array(9), F1 = new Float64Array(9), F2 = new Float64Array(9);
function faces(c, ct, em) { /* colours of the six sides: -x +x -z +z top bottom */ shade(c, -1, 0, 0, 1, em); F0[1] = RR; F1[1] = RG; F2[1] = RB; shade(c, 1, 0, 0, 1, em); F0[2] = RR; F1[2] = RG; F2[2] = RB; shade(c, 0, 0, -1, 1, em); F0[3] = RR; F1[3] = RG; F2[3] = RB; shade(c, 0, 0, 1, 1, em); F0[4] = RR; F1[4] = RG; F2[4] = RB; shade(Osn > .02 && !em ? mx3(ct, K_WHI, Osn) : ct, 0, 1, 0, 1, em); F0[5] = RR; F1[5] = RG; F2[5] = RB; shade(c, 0, -1, 0, .7, em); F0[6] = RR; F1[6] = RG; F2[6] = RB; }
/* box; tex 1 coach side, 2 cab window, 3 planks */
var TXA = [Z0, Z0, Z0], TXB = [Z0, Z0, Z0], TXC = [Z0, Z0, Z0];
function pbox(x0, x1, y0, y1, z0, z1, c, ct, em, tex) {
  if (!bounds(x0, x1, y0, y1, z0, z1)) return; faces(c, ct || c, em || 0);
  var ax = -Opx, az = CZ - Opz, ox = ax * Oux + az * Ouz, oz = -ax * Ouz + az * Oux, oy = CY - Opy - Osl * ox, i, j, cx, cy, wx, wy, wz, dx, dy, dz, t0, t1, a, b, f, p, u, v;
  for (j = bY0; j <= bY1; j++) { cy = (PY - (j + .5) * .5) / FO; wy = -SN + CS * cy; wz = CS + SN * cy; for (i = bX0; i <= bX1; i++) { wx = ((i + .5) * .5 - 64) / FO; dx = wx * Oux + wz * Ouz + 1e-7; dz = -wx * Ouz + wz * Oux + 1e-7; dy = wy - Osl * dx;
    a = (x0 - ox) / dx; b = (x1 - ox) / dx; f = 1; if (a > b) { t0 = b; t1 = a; f = 2; } else { t0 = a; t1 = b; }
    a = (z0 - oz) / dz; b = (z1 - oz) / dz; if (a > b) { if (b > t0) { t0 = b; f = 4; } if (a < t1) t1 = a; } else { if (a > t0) { t0 = a; f = 3; } if (b < t1) t1 = b; } if (t0 >= t1) continue;
    a = (y0 - oy) / dy; b = (y1 - oy) / dy; if (a > b) { if (b > t0) { t0 = b; f = 5; } if (a < t1) t1 = a; } else { if (a > t0) { t0 = a; f = 6; } if (b < t1) t1 = b; }
    if (t0 >= t1) continue; p = j * SW + i; if (t0 >= ZB[p]) continue; RR = F0[f]; RG = F1[f]; RB = F2[f];
    if (tex && f < 5) { u = f < 3 ? oz + dz * t0 : ox + dx * t0; v = oy + dy * t0; tex(f, u, v); }
    put(p, t0); } } }
/* round body along the thing: middle y, radius */
function pcyl(x0, x1, yc, r, c, cf, em, bands) {
  if (!bounds(x0, x1, yc - r, yc + r, -r, r)) return; var ax = -Opx, az = CZ - Opz, ox = ax * Oux + az * Ouz, oz = -ax * Ouz + az * Oux, oy = CY - Opy - Osl * ox - yc, i, j, cx, cy, wx, wy, wz, dx, dy, dz, A, Bb, Cc, D, t, x, p, n, y, z, q, k; Cc = oy * oy + oz * oz - r * r;
  for (k = 0; k < 7; k++) { n = (k - 3) / 3 * 1.45; shade(Osn > .02 && k > 4 ? mx3(c, K_WHI, Osn) : c, 0, M.sin(n), (oz < 0 ? -1 : 1) * M.cos(n), 1 + (k === 5 ? .16 : 0), em || 0); TB0[k] = RR; TB1[k] = RG; TB2[k] = RB; } shade(cf, ox < 0 ? -1 : 1, 0, 0, 1, em || 0); TB0[7] = RR; TB1[7] = RG; TB2[7] = RB;
  for (j = bY0; j <= bY1; j++) { cy = (PY - (j + .5) * .5) / FO; wy = -SN + CS * cy; wz = CS + SN * cy; for (i = bX0; i <= bX1; i++) { wx = ((i + .5) * .5 - 64) / FO; dx = wx * Oux + wz * Ouz + 1e-7; dz = -wx * Ouz + wz * Oux + 1e-7; dy = wy - Osl * dx;
    A = dy * dy + dz * dz; Bb = oy * dy + oz * dz; D = Bb * Bb - A * Cc; if (D <= 0) continue; t = (-Bb - M.sqrt(D)) / A; x = ox + dx * t; k = -1;
    if (x < x0 || x > x1) { t = ((ox < x0 ? x0 : x1) - ox) / dx; if (t < 0 || ox > x0 && ox < x1) continue; y = oy + dy * t; z = oz + dz * t; if (y * y + z * z > r * r) continue; k = 7; } else { y = (oy + dy * t) / r; k = y > .85 ? 6 : y > .6 ? 5 : y > .25 ? 4 : y > -.2 ? 3 : y > -.6 ? 2 : 1; }
    p = j * SW + i; if (t >= ZB[p]) continue; q = bands && k < 7 && M.abs(x - bands) < .4 ? 1.3 : 1; RR = TB0[k] * q; RG = TB1[k] * q; RB = TB2[k] * q; put(p, t); } } }
var TB0 = new Float64Array(8), TB1 = new Float64Array(8), TB2 = new Float64Array(8);
/* a wheel on the side the eye sees: rim, disc and one bright counterweight that goes round */
function pwheel(xc, yc, r, zs, ph, rim, face) {
  var ax = -Opx, az = CZ - Opz, ox = ax * Oux + az * Ouz, oz = -ax * Ouz + az * Oux, oy = CY - Opy - Osl * ox, s = oz < 0 ? -zs : zs, i, j, cy, wx, wy, wz, dx, dy, dz, t, x, y, p, d, a; if (!bounds(xc - r, xc + r, yc - r, yc + r, s, s + .01)) return;
  shade(rim, 0, .3, oz < 0 ? -1 : 1, 1.05, 0); TXA[0] = RR; TXA[1] = RG; TXA[2] = RB; shade(face, 0, 0, oz < 0 ? -1 : 1, 1, 0); TXB[0] = RR; TXB[1] = RG; TXB[2] = RB; var cs = M.cos(ph), sn = M.sin(ph);
  for (j = bY0; j <= bY1; j++) { cy = (PY - (j + .5) * .5) / FO; wy = -SN + CS * cy; wz = CS + SN * cy; for (i = bX0; i <= bX1; i++) { wx = ((i + .5) * .5 - 64) / FO; dx = wx * Oux + wz * Ouz + 1e-7; dz = -wx * Ouz + wz * Oux + 1e-7; dy = wy - Osl * dx; t = (s - oz) / dz; if (t < 0) continue; x = ox + dx * t - xc; y = oy + dy * t - yc; d = x * x + y * y; if (d > r * r) continue; p = j * SW + i; if (t - .15 >= ZB[p]) continue; a = x * cs - y * sn; 
    if (d > r * r * .62 || a > r * .25) { RR = TXA[0]; RG = TXA[1]; RB = TXA[2]; } else { RR = TXB[0]; RG = TXB[1]; RB = TXB[2]; } put(p, t - .15); } } }
/* ---- rolling stock ---- */
var RED = hx('f04848'), REL = hx('ff8068'), CRE = hx('fff0cc'), GOL = hx('ffd050'), NAV = hx('4c5080'), TEA = hx('38a8a0'), BLU = hx('4080f0'), BLL = hx('78b0ff'), YEL = hx('ffc840'), GRE = hx('58c878'), ORA = hx('ff9048'), COA = hx('54507c'), WOO = hx('f8c890'), GLA = hx('88b8e0'), WLT = hx('ffe090'), TAR = hx('90a0d0'), LIL = hx('c8a0f0'), SIV = hx('d8e0f0');
var WG = Z0, SOFT = Z0; /* light in the carriage windows */
function tint(c, k, em) { RR = c[0] * k; RG = c[1] * k; RB = c[2] * k; }
function winCol(f) { var k = f === 3 || f === 4 ? 1 : .8; RR = WNC[0] * k; RG = WNC[1] * k; RB = WNC[2] * k; }
var WNC = new Float64Array(3);
function texCoach(f, u, v) { if (f < 3) { if (v > 3.6 && v < 5.6 && M.abs(u) < 1.5 && M.abs(u) > .3) winCol(f); return; } var a = (u + 6.6) / 2.64, c = a - M.floor(a); if (v > 3.7 && v < 5.7 && c > .2 && c < .82) winCol(f); else if (v < 3) { RR *= STR[0]; RG *= STR[1]; RB *= STR[2]; } }
var STR = [.95, .34, .34];
function texCab(f, u, v) { if (f < 3) { if (v > 5.2 && v < 7 && M.abs(u) < 1.9 && M.abs(u) > .5) winCol(f); return; } if (v > 5 && v < 7.1 && u > CBX && u < CBX + 2.1) winCol(f); }
var CBX = -2.6;
function texPlank(f, u, v) { var a = u / 2.2; if (a - M.floor(a) < .2) { RR *= .8; RG *= .8; RB *= .8; } }
function wheels(L, r, z, ph, rim, face) { for (var i = 0; i < L.length; i++) pwheel(L[i], r + .3, r, z, ph / r + i * .9, rim, face); }
function rod2(xa, xb, r, z, ph) { var y = r + .3 - r * .55 * M.sin(ph / r), x = r * .55 * M.cos(ph / r), s = seen() * z; pbox(xa + x, xb + x, y - .28, y + .28, M.min(s, s + seen() * .3), M.max(s, s + seen() * .3), SIV, SIV, .15); }
function seen() { return Opx * Ouz + (CZ - Opz) * Oux < 0 ? -1 : 1; }
var W1 = [1.2, 5, 8.8], W2 = [-11, -6.4], W3_ = [-5, -2.9, 2.9, 5], W4 = [-4.2, 0, 4.2], W5 = [-3, 3];
function redLoco(ph, lt) {
  pbox(-.5, 11.6, 1.7, 2.9, -1.7, 1.7, NAV, NAV); wheels(W1, 1.75, 1.9, ph, CRE, RED); rod2(1.2, 8.8, 1.75, 2.1, ph); pbox(11.3, 12.2, 1.5, 3, -2.3, 2.3, RED, REL);
  pcyl(0, 10, 5, 2.15, RED, NAV, 0, 3.2); pcyl(9.2, 11.4, 5, 2.2, NAV, NAV, 0, 0); pbox(9.6, 10.9, 6.8, 9.4, -.65, .65, NAV, NAV); pbox(9.4, 11.1, 9.3, 9.9, -.85, .85, GOL, GOL); pbox(5.2, 6.8, 6.8, 8.1, -.7, .7, GOL, GOL); CBX = -2.7;
  pbox(-3.6, .6, 2.4, 7.9, -2.5, 2.5, RED, RED, 0, texCab); pbox(-4.2, 1, 7.9, 8.7, -2.8, 2.8, NAV, TAR); pbox(11.4, 11.9, 6.2, 7.4, -.6, .6, WLT, WLT, lt);
  wheels(W2, 1.2, 1.8, ph, CRE, NAV); pbox(-12.2, -4.6, 2.3, 5.8, -2.3, 2.3, RED, RED); pbox(-12.3, -4.5, 5.2, 5.9, -2.4, 2.4, GOL, GOL); pbox(-11.6, -5.2, 5.6, 6.5, -1.7, 1.7, COA, COA); }
function coach(ph, i) { wheels(W3_, 1, 1.7, ph, SIV, NAV); pbox(-6.8, 6.8, 1.5, 2.1, -1.9, 1.9, NAV, NAV); pbox(-6.8, 6.8, 2.1, 6.3, -2.4, 2.4, CRE, CRE, 0, texCoach); pbox(-6.8, 6.8, 6.3, 7.2, -2.1, 2.1, TEA, TEA); if (i === 2) pbox(-7.1, -6.7, 2.6, 3.4, -1.9, -1.1, REL, REL, .9); }
function blueLoco(ph, lt) {
  pbox(-6.6, 6.6, 1.6, 2.7, -1.9, 1.9, NAV, NAV); wheels(W4, 1.55, 1.95, ph, GOL, BLU); rod2(-4.2, 4.2, 1.55, 2.15, ph); pbox(6.4, 7, 1.5, 2.9, -2.2, 2.2, RED, REL);
  pcyl(-1, 6.2, 4.5, 1.9, BLU, NAV, 0, 0); pbox(-.6, 3.6, 2.7, 5.5, -2.4, 2.4, BLU, BLL); pbox(4.4, 5.6, 6, 8.2, -.6, .6, NAV, NAV); pbox(4.2, 5.8, 8, 8.6, -.8, .8, GOL, GOL); pbox(1, 2.4, 5.6, 7, -.6, .6, GOL, GOL); CBX = -5; pbox(-6.4, -1.4, 2.6, 7.2, -2.4, 2.4, BLU, BLU, 0, texCab); pbox(-6.9, -.9, 7.2, 7.9, -2.7, 2.7, NAV, TAR); pbox(6.2, 6.7, 5.6, 6.7, -.55, .55, WLT, WLT, lt); }
/* small wagons: 0 coal, 1 timber, 2 tank, 3 guard's van, 4 sheeted, 5 full of hailstones, 6 fir trees, 7 the green engine pushing, 8 flat */
var HST = hx('f8fcff'), HSD = hx('d4e4f8'), FRD = hx('34a878'), FRL = hx('6cd098'), SHT = hx('3c88a8'), SHL = hx('78c4d8');
function wagon(k, ph) {
  if (k === 7) { shunter(ph); return; } wheels(W5, 1.05, 1.7, ph, SIV, NAV); pbox(-4.5, 4.5, 1.6, 2.3, -1.9, 1.9, NAV, NAV);
  if (k === 2) { pcyl(-4.2, 4.2, 4.1, 1.95, SIV, SIV, 0, .01); pbox(-.7, .7, 5.7, 6.7, -.7, .7, RED, REL); return; }
  if (k === 3) { pbox(-4.4, 4.4, 2.3, 5.9, -2.2, 2.2, LIL, LIL, 0, texPlank); pbox(-4.7, 4.7, 5.9, 6.6, -2.4, 2.4, NAV, TAR); pbox(-4.7, -4.4, 3, 3.8, -.6, .6, REL, REL, .9); return; }
  if (k === 8) { pbox(-4.5, 4.5, 2.3, 3, -2.1, 2.1, ORA, WOO); return; }
  if (k === 6) { pbox(-4.5, 4.5, 2.3, 3.6, -2.1, 2.1, RED, REL, 0, texPlank); for (var j = -1; j < 2; j++) { pbox(j * 2.9 - 1.35, j * 2.9 + 1.35, 3.5, 5, -1.7, 1.7, FRD, FRL); pbox(j * 2.9 - .95, j * 2.9 + .95, 5, 6.6, -1.2, 1.2, FRD, FRL); pbox(j * 2.9 - .45, j * 2.9 + .45, 6.6, 8.2, -.5, .5, FRD, FRL); } return; }
  var c = k === 0 || k === 5 ? YEL : GRE; pbox(-4.5, 4.5, 2.3, 4.7, -2.2, 2.2, c, c, 0, texPlank);
  if (k === 0) { pbox(-4, 4, 4.5, 5.2, -1.8, 1.8, COA, COA); pbox(-2.6, 2.2, 5.1, 5.9, -1.2, 1.2, COA, COA); } else if (k === 5) { pbox(-4.1, 4.1, 4.5, 5.7, -1.9, 1.9, HSD, HST, 0, texBall); pbox(-2.9, 2.6, 5.6, 6.9, -1.3, 1.3, HSD, HST, 0, texBall); pbox(-1, 1.4, 6.8, 7.8, -.7, .7, HSD, HST); }
  else if (k === 4) { pbox(-4.7, 4.7, 3.4, 5, -2.4, 2.4, SHT, SHL); pbox(-4.6, 4.6, 5, 6, -1.7, 1.7, SHT, SHL); pbox(-4.4, 4.4, 6, 6.7, -.8, .8, SHT, SHL); } else { pbox(-4.2, 4.2, 4.5, 5.6, -1.7, 1.7, WOO, WOO, 0, texPlank); pbox(-3.6, 3.6, 5.6, 6.5, -.9, .9, WOO, WOO); } }
function texBall(f, u, v) { if (((M.floor(u / 1.1) + M.floor(v / 1.1)) & 1)) { RR *= .9; RG *= .92; RB *= .97; } }
/* long vehicles behind the red engine */
function hopper(ph) { wheels(W3_, 1, 1.7, ph, SIV, NAV); pbox(-6.7, 6.7, 1.6, 2.4, -1.9, 1.9, NAV, NAV); pbox(-6.6, 6.6, 2.4, 5.4, -2.3, 2.3, TAR, TAR, 0, texPlank); pbox(-6.1, 6.1, 5.2, 5.9, -1.9, 1.9, COA, COA); pbox(-4.8, -.6, 5.8, 6.9, -1.3, 1.3, COA, COA); pbox(.8, 4.8, 5.8, 6.7, -1.3, 1.3, COA, COA); }
function breakdown(ph) { wheels(W3_, 1, 1.7, ph, SIV, NAV); pbox(-6.7, 6.7, 1.6, 2.6, -2.1, 2.1, NAV, NAV); pbox(-5.6, -.6, 2.6, 6.6, -2.2, 2.2, YEL, YEL, 0, texCab); pbox(-5.9, -.3, 6.6, 7.2, -2.4, 2.4, NAV, TAR); pbox(-1, 1, 4, 5.4, -.7, .7, ORA, ORA); pbox(.8, 3, 5, 6.4, -.6, .6, ORA, ORA); pbox(2.8, 5, 6, 7.4, -.6, .6, ORA, ORA); pbox(4.8, 7.4, 7, 8.4, -.6, .6, ORA, ORA); pbox(6.7, 7.1, 3.6, 7, -.2, .2, SIV, SIV); }
function shunter(ph) { wheels(W5, 1.2, 1.8, ph, GOL, GRE); pbox(-5, 5, 1.8, 2.8, -2, 2, NAV, NAV); pbox(-1, 4.6, 2.8, 5.2, -1.5, 1.5, GRE, GRE); pbox(3, 4, 5.2, 6.6, -.5, .5, NAV, NAV); CBX = -3.6; pbox(-4.4, -.8, 2.8, 7, -2.1, 2.1, GRE, GRE, 0, texCab); pbox(-4.8, -.4, 7, 7.7, -2.3, 2.3, YEL, YEL); }
/* ---- lay the samples over the picture ---- */
function begin() { ZB.set(D4); DX0 = SW; DX1 = 0; DY0 = SH2; DY1 = 0; CR_.fill(-1); PZ.set(DEP); }
function resolve() {
  var x, y, x0 = DX0 >> 1, x1 = M.min(127, DX1 >> 1), y0 = DY0 >> 1, y1 = M.min(63, DY1 >> 1), a, b, c, d, n, r, g, e, F = fb, q, k, z; for (y = y0; y <= y1; y++) for (x = x0; x <= x1; x++) { a = y * 2 * SW + x * 2; b = a + 1; c = a + SW; d = c + 1; n = 0; r = g = e = 1e-7; z = 1e4;
    if (CR_[a] >= 0) { n++; r += CR_[a]; g += CG_[a]; e += CB_[a]; z = ZB[a]; } if (CR_[b] >= 0) { n++; r += CR_[b]; g += CG_[b]; e += CB_[b]; z = M.min(z, ZB[b]); } if (CR_[c] >= 0) { n++; r += CR_[c]; g += CG_[c]; e += CB_[c]; z = M.min(z, ZB[c]); } if (CR_[d] >= 0) { n++; r += CR_[d]; g += CG_[d]; e += CB_[d]; z = M.min(z, ZB[d]); }
    if (!n) continue; q = (y * W + x) * 3; k = 1 - n / 4; F[q] = M.min(255, F[q] * k + r / 4); F[q + 1] = M.min(255, F[q + 1] * k + g / 4); F[q + 2] = M.min(255, F[q + 2] * k + e / 4); if (n > 1) PZ[y * W + x] = z; } }
/* ---- the trains ---- */
var TOFF = [[0, 20.8, 36, 51.2], [0, 12.9, 23.2, 33.5, 43.8]]; /* where each vehicle's middle runs behind the engine's */
var AXL = [[7, 4], [4, 3]];
function carAt(s, ax) { rail(s + ax); var x = RPX, y = RPY, z = RPZ, d; rail(s - ax); d = M.sqrt((x - RPX) * (x - RPX) + (z - RPZ) * (z - RPZ)) + Z0; obj((x + RPX) / 2, (y + RPY) / 2, (z + RPZ) / 2, (x - RPX) / d, (z - RPZ) / d, (y - RPY) / d); }
function gone() { return Opx < -84 || Opz > 66 || Opz > 44 && Opx > 31 && Opy > 5 || Opx > 47 && Opz > 47; }
function trainShadow(L) { /* dark under and beside a vehicle, away from the light */
  var x, y, p, q, F = fb, ex = -Ld[0] / Ld[1] * 3, ez = -Ld[2] / Ld[1] * 3, a, b, dx, dz, u, v, k, i, m = M.max(1, M.ceil(M.sqrt(ex * ex + ez * ez) / 2)); if (m > 5) m = 5; if (!bounds(-L + M.min(0, ex), L + M.max(0, ex), 0, .4, -3 + M.min(0, ez), 3 + M.max(0, ez))) return;
  for (y = bY0 >> 1; y <= bY1 >> 1; y++) for (x = bX0 >> 1; x <= bX1 >> 1; x++) { p = y * W + x; if (REG[p] !== 1 || M.abs(WYM[p] - Opy) > 2.4) continue; dx = WXM[p] - Opx; dz = WZM[p] - Opz; k = 0; for (i = 0; i <= m; i++) { a = dx - ex * i / m; b = dz - ez * i / m; u = a * Oux + b * Ouz; v = -a * Ouz + b * Oux; if (M.abs(u) < L && M.abs(v) < 2.3) { k = 1; break; } } if (!k) continue; q = p * 3; F[q] *= .66; F[q + 1] *= .66; F[q + 2] *= .74; } }
/* ---- light by weather and hour: sky light, sun or moon light ---- */
function tab() { var a = [].slice.call(arguments).map(cols), o = []; for (var i = 0; i < 12; i++) o.push([a[0][i], a[1][i], a[2][i]]); return o; }
var LGT = tab('a8b4e4 a89870|a0b0e4 a08c60|a8c0dc a8986c|c8cee0 3c2c28|d4d8e0 201c18|98b8e8 2c2824|7cb0cc 1c2c28|a4c4e8 7c8890|b8c0cc 201c1c|c4d0f4 3c3840|b0a8e4 7c6440|7c94cc 484028',
  '9080bc f09048|a87cb8 ec8078|9c6890 f87c34|948cb4 4c3438|c49ca4 68403c|6c88cc 382c30|4890a4 1c3028|7490c4 e8b85c|8c8cac 2c2830|a894d8 985c78|a068ac d05c44|7c78b8 c87838',
  '5868a8 6070ac|6058a8 6464b4|4478a0 5090ac|7880c0 303c58|7c90b4 283448|5878c8 243c64|307c94 103838|5878b4 7098c0|5c6894 1c2840|7088c8 5c74b0|6850a8 443c8c|486c98 203840');
var SKY = tab('48a4f8 80c8fc c8ecfc|5890ec 90b8f8 dce8fc|28b0e4 78d8ec dcf8dc|b0b8cc c0c6d4 dcdce0|e8ecf0 f0f2f4 f8f6f4|6c90bc 88a8cc b0c8dc|4c7490 648ca4 88acb8|60bce8 a8e0f4 ecf8fc|8c98a4 a4b0b8 c4ccd0|b8c8f0 d0dcf8 f0f4fc|8078d8 b8a0e8 fcd8d0|4c6090 6c88b0 f4e8a8',
  '40609c c08c90 ffc868|6c54a8 dc8498 ffb888|983c58 ec7044 ffcc48|686c90 988ca0 dcb0a0|b09ca4 dcb8a8 fcdcb0|345090 64789c c89ca4|1c5470 3c7c8c 84aca4|3870ac 90a8bc ffe498|50586c 78808c b8a4a0|6470bc b098d0 fccccc|44287c 98508c ffa078|383c64 645070 fca854',
  '101c60 203c84 4468ac|201c60 3c3c88 6464a8|0c3854 185c7c 3c90a4|282c4c 3c4464 5c6480|50647c 688098 8ca0b0|102450 1c3c70 3c5c94|083040 14505c 2c747c|183c74 306ca0 74acd0|202c40 344454 546c7c|243478 4860a8 7490d0|1c0c48 3c2474 785098|101c30 243848 64705c');
/* lamps by day, dusk, night */
var LMP = [[0, 0, 0, .25, .55, .5, .8, .1, .5, .4, .35, .7], [.75, .75, .7, .8, .85, .9, 1, .7, .85, .85, .75, .95], [1, 1, 1, 1, .95, 1, 1.1, 1, 1, 1, .95, 1]];
var SPD = [13, 12, 15, 9.5, 7.5, 10, 7.5, 10, 7, 8, 12, 8.5], TOUT = [Z0, Z0, Z0], WND = [.16, .3, 1, .12, .06, .15, .22, .35, .2, .1, .04, 1.35];
function mk(now, ph) {
  var i, S = { w: new Float64Array(12), h: new Float64Array(3), t: Z0, last: now, q: 188 + Z0, sp: SPD[now] + Z0, hold: Z0, lap: 0, gt: Z0, tt: 14 + Z0, ta: Z0, tx: Z0, cr: Z0, sn: Z0, sl: Z0, hh: Z0, wi: WND[now] + Z0, wp: Z0, wl: Z0, gu: Z0, fl: Z0, ft: 4 + Z0, fq: Z0, fn: 0, fx: 78, wh: Z0, slp: Z0, run: Z0, pu: [], pa: Z0, le: [], ba: [], fk: [], win: new Float64Array(32), lamp: new Float64Array(8), sm: Z0, sf: STORMF.make({ id: 'modelrailway', x0: 2, x1: 100, y0: 0, y1: 16, top: 0, base: 9, ground: 14, size: 'medium', designs: 'AB' }), kit: [[1, 1, 1, 1], [1, 1, 1, 1, 1]] };
  S.w[now] = 1; S.h[ph] = 1; for (i = 0; i < 34; i++) S.pu.push({ x: Z0, y: Z0, z: Z0, a: 9 + Z0, r: Z0, n: i * 13 }); for (i = 0; i < 9; i++) S.le.push({ x: Z0, y: Z0, z: Z0, a: -1 - i * .9 + Z0, st: 0, n: i * 11 + 1, k: i, vx: Z0, vy: Z0, r: Z0 }); for (i = 0; i < 16; i++) S.ba.push({ x: Z0, y: Z0, z: Z0, vx: Z0, vy: Z0, vz: Z0, a: -.1 - i * .33 + Z0, st: 0, n: i * 7 }); for (i = 0; i < 46; i++) S.fk.push({ x: hsh(i) * 170 - 85, y: hsh(i + .3) * 44, z: hsh(i + .7) * 80, v: 3 + 3 * hsh(i * 3.1), n: i * 3 });
  if (now === LIG) { S.q = QST + Z0; S.sp = Z0; S.hold = 3 + Z0; S.tt = 8 + Z0; } if (now === SNO) S.sn = 1; if (now === SLE) S.sl = 1; if (now === HAI) S.hh = .7; if (now === FOG) S.sm = 1; if (now === DOW) S.wl = 1;
  for (i = 0; i < 4; i++) S.kit[0][i] = KIT[now][0][i]; for (i = 0; i < 5; i++) S.kit[1][i] = KIT[now][1][i]; if (!WORK[now] || now === LIG) S.cr = Z0; if (!WORK[now]) { S.tt = Z0; S.cr = Z0; }
  for (i = 0; i < 32; i++) S.win[i] = lampOn(LMP[ph][now], i); for (i = 0; i < 8; i++) S.lamp[i] = lampOn(LMP[ph][now], i + 40); return S; }
/* which train goes out in which weather. Red engine: 1 coaches, 2 long coal hoppers, 3 breakdown crane; first figure 2: a leaf on its buffers.
   Blue engine: 4 coal, 5 timber, 6 tank, 7 guard's van, 8 sheeted wagon, 9 wagon full of hailstones, 10 fir trees, 11 the green engine pushing, 12 flat wagon. Vehicles are exchanged only while they are out of sight */
var KIT = [[[1, 1, 1, 1], [1, 4, 5, 6, 7]], [[1, 1, 1, 0], [1, 5, 4, 5, 7]], [[2, 1, 1, 1], [1, 5, 12, 5, 7]], [[1, 2, 2, 2], [1, 4, 4, 4, 7]], [[1, 1, 1, 0], [1, 6, 4, 7, 0]], [[1, 1, 1, 1], [1, 8, 8, 8, 7]], [[1, 1, 1, 0], [1, 6, 6, 6, 7]], [[1, 1, 1, 1], [1, 9, 9, 9, 7]], [[1, 1, 1, 0], [1, 8, 4, 7, 11]], [[1, 1, 1, 1], [1, 10, 10, 10, 7]], [[1, 1, 1, 1], [1, 5, 6, 4, 7]], [[1, 3, 1, 0], [1, 12, 8, 8, 7]]];
/* 1: the green engine and the crane work; 2: only the crane; else both finish and rest */
var WORK = [1, 1, 1, 3, 0, 0, 0, 0, 0, 0, 3, 0];
function lampOn(l, i) { return l > .12 + .62 * hsh(i * 2.7 + 1) ? 1 : 0; }
var QST = 238; /* the red engine stands high on the viaduct, the blue one then waits below in the open bend */
var QS2 = 118.5; /* the lower signal: where the blue engine stands when the red one is at QST */
var GAP = 248; /* the blue train runs so far ahead that one of the two is always out in the open while the other is hidden */
function step(S, now, ph, dt) {
  var i, g, k, a, b, t, z, sp; S.t += dt; S.last = now; for (i = 0; i < 12; i++) S.w[i] = tow(S.w[i], i === now ? 1 : 0, dt / 10); for (i = 0; i < 3; i++) S.h[i] = tow(S.h[i], i === ph ? 1 : 0, dt / 11);
  S.wi += (WND[now] - S.wi) * (1 - M.exp(-dt * .35)); S.gu = S.wi * (1 + .45 * M.sin(S.t * .9) * M.sin(S.t * .37 + 1)); S.wp += dt * (1.5 + 5.5 * M.min(1.2, S.wi)); S.run += dt * (.6 + 2.2 * S.wi);
  S.sn = tow(S.sn, now === SNO ? 1 : 0, dt / (now === SNO ? 14 : 11)); S.sl = tow(S.sl, now === SLE ? 1 : 0, dt / 10); S.hh = tow(S.hh, now === HAI ? .7 : 0, dt / (now === HAI ? 16 : 9)); S.sm = tow(S.sm, now === FOG ? 1 : 0, dt / 11); S.wl = tow(S.wl, now === DOW ? 1 : now === RAI ? .55 : now === STO ? .7 : now === SLE ? .3 : now === HAI ? .1 : 0, dt / 10);
  /* one speed for both trains, so they always keep their distance */
  k = (S.q - QST) - M.floor((S.q - QST) / LEN) * LEN; b = LEN - k; if (now === STO) { /* in the storm the red engine is also held below, at the signal before the tunnel */ g = QS2 - S.q; if (g < 0) g += LEN; if (g < b) b = g; } sp = SPD[now] * (now === SLE ? .62 + .55 * M.sin(S.t * 1.05) : now === STO ? .8 + .3 * M.sin(S.t * .7) : 1); i = now === LIG || (now === CLO || now === RAI || now === SNO || now === FOG || now === STO || ph > 0) || (S.lap & 1);
  if (S.hold > 0) { S.hold -= now === LIG ? 0 : dt; sp = 0; if (S.hold <= 0) S.lap++; }
  else if (i && b < 17 && b > .05) { g = M.sqrt(2 * 4.2 * b) + .25; if (g < sp) sp = g; if (b < .25) { S.hold = now === LIG ? 3 : now === STO ? 7 : now === RAI || now === CLO ? 5 : 4; S.q += b + .001; sp = 0; S.sp = 0; } }
  S.ap = (now === LIG || now === STO) && S.hold <= 0 && b < 22 && b > .05 ? 1 : 0; /* the signals turn red before the train gets there */
  S.sp += clamp(sp - S.sp, -dt * 5.2, dt * (now === SLE ? 1.4 : 2.6)); if (S.sp < 0) S.sp = 0; S.q += S.sp * dt; if (S.q > LEN) S.q -= LEN; 
  S.slp = tow(S.slp, now === SLE && S.sp < SPD[now] - .5 && S.hold <= 0 && S.sp > .1 ? 1 : 0, dt * 2); S.wh += dt * (S.sp + 9 * S.slp);
  /* gates fall when a train is near the crossing */
  g = near(S.q) || near(S.q + GAP) ? 1 : 0; S.gt = tow(S.gt, g, dt / 2.2);
  /* the little green engine: out of the shed, round on the table, back in. The table rests while nothing is on it */
i = WORK[now]; if (i || S.tt > .2) S.tt += dt * (i === 3 ? .7 : 1); if (S.tt > 46) S.tt = i ? S.tt - 46 : Z0; t = S.tt; S.tx = 15 * (1 - sm((t - 3) / 7) + sm((t - 32) / 7)); S.ta = sm((t - 12) / 17);
  if (WORK[now] && now !== LIG && ph < 2 || S.cr > .1) S.cr += dt * (now === CLO ? 1.25 : 1); if (S.cr > 16) S.cr = WORK[now] && now !== LIG && ph < 2 ? S.cr - 16 : Z0;
  for (i = 0; i < 32; i++) S.win[i] = tow(S.win[i], lampOn(LMP[ph][now], i), dt * .8); for (i = 0; i < 8; i++) { a = LMP[ph][now]; if (now === PAR && ph === 0 && cloudAt(S, LAMPS[i][0], LAMPS[i][2]) < .5) a = .9; S.lamp[i] = tow(S.lamp[i], lampOn(a, i + 40), dt * 1.1); }
  /* far flashes, times from a fixed list */
  STORMF.step(S.sf, S.w[LIG], S.t); S.fl += ((S.sf.flash || 0) * (S.w[LIG] > .02 ? 1 : 0) - S.fl) * (1 - M.exp(-dt * 8)); if (S.fl < .002) S.fl = Z0; S.fx = S.sf.fx || 50;
  puffs(S, now, dt); leaves(S, now, dt); stones(S, now, dt); }
function near(s) { s -= M.floor(s / LEN) * LEN; return s > 34 && s < 116 && !(s < QST + 1.5 && s > QST - 3 && 0); }
function cloudAt(S, x, z) { var a = x * .9 + z * .55 - S.t * 7.5; a = a / 118; a = (a - M.floor(a)) * 118; return a < 59 ? sm((a - 0) / 9) * sm((59 - a) / 9) : 0; }
/* steam: from each chimney while it pulls, slower when it stands */
function puffs(S, now, dt) {
  var i, z, k, s; S.pa -= dt * (S.sp > .5 ? 1 : .5); if (S.pa <= 0) { S.pa = .27; S.pk = (S.pk || 0) + 1; k = S.pk & 1; s = S.q + (k ? GAP : 0); carAt(s - 12 - (k ? -5 : 0), 3); if (!gone()) { z = null; for (i = 0; i < S.pu.length; i++) if (S.pu[i].a > 3.6) { z = S.pu[i]; break; } if (z) { a_ = k ? 5 : 10.2; z.x = Opx + Oux * a_; z.z = Opz + Ouz * a_; z.y = Opy + (k ? 8.8 : 10); z.a = Z0; z.r = 1.1 + Z0; } } }
  for (i = 0; i < S.pu.length; i++) { z = S.pu[i]; if (z.a > 3.6) continue; z.a += dt; z.y += dt * (5 - z.a * .9) * (1 - .45 * M.min(1, S.wi)); z.x += dt * S.gu * 20 * M.min(1, z.a * 1.2) + dt * M.sin(z.n + z.a * 2) * .6; z.r = 1 + z.a * .85; } }
var a_ = Z0;
/* leaves from the garden, at their true size as big as the station */
var REST = [[-47, 16], [14, 13], [60, 14], [34, 40], [-30, 44], [10, 26], [70, 30], [-8, 58], [46, 50]];
function leaves(S, now, dt) {
  var i, z, g, on = now === WIN || now === STO, u, h; for (i = 0; i < S.le.length; i++) { z = S.le[i]; if (z.st === 0) { if (!on && z.a > -.1) z.a = -.1 - i * .8; else z.a += dt; if (!on || z.a < 0 || now === WIN && i > 5) continue; z.st = 1; z.a = Z0; z.x = 6 + 14 * hsh(z.n); z.z = 84; z.y = 34 + 8 * hsh(z.n + S.t); z.vx = (hsh(z.n * 1.3 + M.floor(S.t)) - .62) * 34; z.vy = Z0; z.n += 17; z.g = i % 3 ? 0 : 1; }
    z.a += dt; if (z.st === 1) { z.r += dt * (3.4 + i * .2); z.z -= dt * (17 + 9 * S.wi); z.x += dt * (z.vx + 9 * M.sin(z.a * 1.7 + i)); z.y += dt * (-4.5 + 9 * M.sin(z.a * 2.1 + i * 2)); h = topAt(z.x, z.z); if (z.y < h + .6) { if (z.g && z.z < 62 && z.z > 4) { z.y = h + .6; z.st = 2; z.a = Z0; } else z.y = h + .6; } if (z.z < -30 || z.x < -100 || z.x > 100) { z.st = 0; z.a = -.4 - 2 * hsh(z.n); } }
    else if (z.st === 2) { if (z.a > 3.5 + 3 * hsh(z.n)) { z.st = 1; z.g = 0; z.vx = -12 - 14 * hsh(z.n); z.y += 1.5; z.a = 0.4; } } } }
function topAt(x, z) { return M.max(0, hAt(x, z), z > 45 && z < 55 && x < 8 ? 15 : 0, x > -60 && x < -20 && z > 12 && z < 42 ? 10 : 0); }
/* hailstones hop in over the pane, bounce, run down the hill and melt */
function stones(S, now, dt) {
  var i, z, h, hx1, hz1, on = now === HAI; for (i = 0; i < S.ba.length; i++) { z = S.ba[i]; if (z.st === 0) { if (!on && z.a > -.1) z.a = -.1 - i * .2; else z.a += dt; if (!on || z.a < 0) continue; z.st = 1; z.a = Z0; z.n += 5; z.x = 2 + 34 * hsh(z.n * 1.7); z.y = 40 + 5 * hsh(z.n); z.z = 78; z.vx = (hsh(z.n * 2.3) - .5) * 44; z.vz = -14 - 34 * hsh(z.n * 3.1); z.vy = 4 + Z0; }
    z.a += dt; if (z.a > 5.5) { z.st = 0; z.a = -.1 - .8 * hsh(z.n); continue; } z.vy -= 62 * dt; z.x += z.vx * dt; z.z += z.vz * dt; z.y += z.vy * dt; if (z.z < -1) { if (z.y < -26) { z.st = 0; z.a = -.3; } continue; } h = topAt(z.x, z.z) + .7; if (z.y < h) { hx1 = hAt(z.x + 1, z.z) - hAt(z.x - 1, z.z); hz1 = hAt(z.x, z.z + 1) - hAt(z.x, z.z - 1); z.y = h; z.vy = z.vy < -9 ? -z.vy * .46 : Z0; z.vx = z.vx * (z.vy ? .72 : 1 - 1.3 * dt) - hx1 * 26 * dt; z.vz = z.vz * (z.vy ? .72 : 1 - 1.3 * dt) - hz1 * 26 * dt; } } }
/* ---- what the frame needs ---- */
function mixT(T, S) { var o = [Z0, Z0, Z0], i, j, k, c; for (i = 0; i < 12; i++) if (S.w[i] > 0) for (j = 0; j < 3; j++) { k = S.w[i] * S.h[j]; if (k <= 0) continue; c = T[i][j]; o[0] += c[0] * k; o[1] += c[1] * k; o[2] += c[2] * k; } return o; }
function split(T, n) { return T.map(function (r) { return r.map(function (h) { return h[n]; }); }); }
var LG = [split(LGT, 0), split(LGT, 1)], SK3 = [split(SKY, 0), split(SKY, 1), split(SKY, 2)];
var V = { A: 0, B: 0, sk: 0, wt: Z0, ht: Z0 };
function frame(S) {
  var i, s = Z0, h = S.h, w = S.w, k, n; for (i = 0; i < 12; i++) s += w[i]; for (i = 0; i < 12; i++) w[i] /= s; s = h[0] + h[1] + h[2]; for (i = 0; i < 3; i++) h[i] /= s;
  V.A = mixT(LG[0], S); V.B = mixT(LG[1], S); for (i = 0; i < 3; i++) { V.A[i] *= .84 * h[0] + 1.04 * h[1] + .8 * h[2]; V.B[i] *= .86 * h[0] + .95 * h[1] + h[2]; } V.s0 = mixT(SK3[0], S); V.s1 = mixT(SK3[1], S); V.s2 = mixT(SK3[2], S); V.dy = h[0]; V.du = h[1]; V.ni = h[2];
  k = S.fl * 60; for (i = 0; i < 3; i++) { V.A[i] += k * (i === 2 ? 1.1 : .9); }
  V.lm = 1 + (w[STO] > .01 ? -.35 * w[STO] * sm(M.sin(S.t * 1.9) * M.sin(S.t * .83) * 2 - .5) : 0); n = V.du * .85 + V.ni * 1 + V.dy * .5; V.L = [255 * n * V.lm, 186 * n * V.lm, 92 * n * V.lm];
  V.wn = mx3([150, 196, 236], [66, 84, 140], V.ni + V.du * .5); V.fc = mx3(V.s2, V.s1, .35); V.fg = S.sm; V.clr = w[CLR] + w[PAR] + w[WIN] + w[HAI] * .8 + w[SNO] * .15 + w[LIG] * .7;
  for (i = 0; i < 3; i++) { La[i] = V.A[i]; Lb[i] = V.B[i] * 1.1; Lh[i] = V.fc[i]; Ld[i] = LDIR[0][i] * h[0] + LDIR[1][i] * h[1] + LDIR[2][i] * h[2]; } s = M.sqrt(Ld[0] * Ld[0] + Ld[1] * Ld[1] + Ld[2] * Ld[2]); for (i = 0; i < 3; i++) Ld[i] /= s; }
/* ---- out of the window ---- */
var CTX = null, FARH = new Uint8Array(W), FAR2 = new Uint8Array(W);
function buildSky() {
  var x, y, a, b, n; CTX = new Float32Array(256 * 26); for (y = 0; y < 26; y++) for (x = 0; x < 256; x++) { a = nz(x * .03 + 40 + y * .06, y * .2 + 3) * .72 + nz(x * .09, y * .42 + 21) * .28; b = nz((x - 256) * .03 + 40 + y * .06, y * .2 + 3) * .72 + nz((x - 256) * .09, y * .42 + 21) * .28; CTX[y * 256 + x] = a + (b - a) * sm((x - 180) / 76); }
  for (x = 0; x < W; x++) { FARH[x] = M.round(12.6 - 2.4 * M.exp(-M.pow((x - 30) / 15, 2)) - 1.6 * M.exp(-M.pow((x - 64) / 9, 2)) - nz(x * .2, 3)); FAR2[x] = M.round(15.2 - 1.6 * M.exp(-M.pow((x - 8) / 12, 2)) - 1.4 * nz(x * .3, 8)); }
}
var CLD = [['......3333.........', '...33333333.333....', '..3333333333333333.', '333333332233332222.', '.2222222222222222222', '..1111111111111111.'], ['.....333......', '..33333333.33.', '33333332233333', '.2222222222222', '...11111111...']].map(function (R) { var o = []; R.forEach(function (r, y) { for (var x = 0; x < r.length; x++) if (r.charAt(x) !== '.') o.push(x, y, +r.charAt(x)); }); return o; });
function dot(x, y, c, a) { x |= 0; y |= 0; if (x < 0 || x > 127 || y < 0 || y > 63) return; var q = (y * W + x) * 3, F = fb, v; v = F[q] + (c[0] - F[q]) * a; F[q] = v > 255 ? 255 : v; v = F[q + 1] + (c[1] - F[q + 1]) * a; F[q + 1] = v > 255 ? 255 : v; v = F[q + 2] + (c[2] - F[q + 2]) * a; F[q + 2] = v > 255 ? 255 : v; }
function glow(x, y, c, a) { x |= 0; y |= 0; if (x < 0 || x > 127 || y < 0 || y > 63) return; var q = (y * W + x) * 3, F = fb; F[q] = M.min(255, F[q] + c[0] * a); F[q + 1] = M.min(255, F[q + 1] + c[1] * a); F[q + 2] = M.min(255, F[q + 2] + c[2] * a); }
function out(x, y, c, a) { if (x < 0 || x > 127 || y < 0 || y > 25) return; if (REG[(y | 0) * W + (x | 0)] === 0) dot(x, y, c, a); }
var SKB = 25;
function sky(S) {
  var x, y, p, c, F = fb, a, w = S.w, ov = w[CLO] + w[RAI] + w[DOW] + w[SLE] + w[SNO] * .8 + w[FOG] * .2 + w[STO], amp = (w[CLO] * .5 + w[RAI] * .55 + w[DOW] * .6 + w[SLE] * .5 + w[SNO] * .35 + w[STO] * 1.15 + w[FOG] * .12), sh = M.floor(S.t * (1.2 + 7 * w[STO] + 2 * w[DOW])), n, st = w[STO], b0, b1, b2, lo = V.s0, mi = V.s1, hz = V.s2, fl = S.fl;
  for (y = 0; y < SKB; y++) { a = M.min(1, y / 14); c = a < .5 ? mx3(lo, mi, a * 2) : mx3(mi, hz, a * 2 - 1); b0 = c[0]; b1 = c[1]; b2 = c[2]; for (x = 0; x < W; x++) { p = y * W + x; if (REG[p] === 1) continue; n = 1e-7; if (amp > .02) { a = CTX[y * 256 + (x + sh & 255)]; n = a > .62 ? .2 : a > .52 ? .07 : a > .42 ? -.05 : -.16; n *= amp; if (st > .02 && y > 11.5 + 2.6 * (CTX[(x + sh * 2 & 255)] - .5) * 2) n = n * (1 - st) + .12 * st; else n -= st * .16; } a = 1 + n + fl * .35 * M.max(0, 1 - M.abs(x - S.fx) / 60); p *= 3; F[p] = M.min(255, b0 * a); F[p + 1] = M.min(255, b1 * a); F[p + 2] = M.min(255, b2 * a); } } }
var STAR = []; for (q0 = 0; q0 < 22; q0++) STAR.push([M.floor(hsh(q0 * 3.3) * 84), M.floor(hsh(q0 * 5.1 + 2) * 12), hsh(q0)]);
function orb(cx, cy, r, c, a) { for (var y = -r - 1; y <= r + 1; y++) for (var x = -r - 1; x <= r + 1; x++) { var d = r + .4 - M.sqrt(x * x + y * y); if (d > 0) out(cx + x, cy + y, c, a * M.min(1, d)); } }
function heavens(S) {
  var i, j, k, w = S.w, a, c, x, y, sw, z, X, Y; k = V.ni * (w[CLR] + w[WIN] * .9 + w[PAR] * .6 + w[LIG] * .3 + w[HAI] * .3); if (k > .03) for (i = 0; i < STAR.length; i++) out(STAR[i][0], STAR[i][1], K_WHI, k * (.35 + .5 * STAR[i][2]) * (.8 + .2 * M.sin(S.t + i)));
  /* the low sun, the moon */
  k = V.du * (w[CLR] + w[PAR] * .9 + w[WIN] + w[HAI] * .7) * sm(V.du * 1.4 - .2); if (k > .02) { y = 11 - 6 * (1 - V.du); for (j = -13; j <= 13; j++) for (i = -16; i <= 16; i++) { a = 1 - M.sqrt(i * i + j * j * 1.4) / 16; if (a > 0) out(50 + i, y + j, SUNG, k * a * a * .5); } orb(50, y, 4, SUNC, k); }
  k = V.ni * (w[CLR] + w[PAR] * .9 + w[WIN] + w[HAI] * .7 + w[SNO] * 0) * sm(V.ni * 1.6 - .4); if (k > .02) { for (j = -9; j <= 9; j++) for (i = -9; i <= 9; i++) { a = 1 - M.sqrt(i * i + j * j) / 10; if (a > 0) out(73 + i, 5 + j, MOOG, k * a * .4); } orb(73, 5, 3, MOOC, k); if (k > .5) { out(72, 4, MOOD, .8); out(73, 4, MOOD, .8); out(74, 6, MOOD, .7); } }
  /* fair clouds with flat feet */
  k = w[PAR]; if (k > .01) for (i = 0; i < 3; i++) { x = ((S.t * 1.5 + i * 47 + 20) % 150) - 22; y = [3, 8, 1][i]; y -= M.round(14 * (1 - sm(k))); z = CLD[i & 1]; for (j = 0; j < z.length; j += 3) { c = z[j + 2]; out(M.floor(x) + z[j], y + z[j + 1], c === 3 ? V.c3 : c === 2 ? V.c2 : V.c1, 1); } }
  if (w[HAI] + w[WIN] > .02) { k = w[HAI] + w[WIN]; for (i = 0; i < 2; i++) { x = ((S.t * (1.2 + 3 * w[WIN]) + i * 71 + 34) % 146) - 20; y = [2, 9][i] - M.round(12 * (1 - sm(k))); z = CLD[1 - i]; for (j = 0; j < z.length; j += 3) { c = z[j + 2]; out(M.floor(x) + z[j], y + z[j + 1], c === 3 ? V.c3 : V.c2, 1); } } }
}
var SUNC = hx('fff0b0'), SUNG = hx('ffd070'), MOOC = hx('fdf8e0'), MOOG = hx('a8c0f8'), MOOD = hx('d8d4d0');
var FAC = hx('78c8a0'), FAD = hx('88a0b8'), FRC = hx('fff4e8'), ROFC = hx('e07868');
function garden(S) {
  var x, y, i, w = S.w, wh = sm(S.sn * 1.4), am = [V.A[0] * .9 + V.B[0] * .5, V.A[1] * .9 + V.B[1] * .5, V.A[2] * .9 + V.B[2] * .5], hz = .45 + .4 * w[RAI] + .5 * w[DOW] + .5 * w[SLE] + .3 * w[SNO] + .25 * w[CLO] + .5 * w[FOG], c1, c2, t, sx, wn = V.fg; hz = M.min(.93, hz);
  t = mx3(V.s2, V.s0, V.du * .55); c1 = lt3(mx3(FAC, K_WHI, wh * .8), am); c2 = mx3(c1, t, M.min(.97, hz + .2)); c1 = mx3(c1, t, M.min(.95, hz - .15));
  for (x = 0; x < 120; x++) { for (y = FARH[x]; y < 23; y++) out(x, y, c2, 1 - .8 * wn); for (y = FAR2[x]; y < 24; y++) out(x, y, c1, 1 - .7 * wn); }
  /* far roofs of the village, one lit window each when it is dark */
  for (i = 0; i < 4; i++) { x = [5, 21, 38, 57][i]; y = FAR2[x + 2] - 1; t = mx3(mx3(lt3(wh > .5 ? K_WHI : ROFC, am), V.s2, M.min(.9, hz + .1)), c1, .45 + .4 * V.du); for (sx = 0; sx < 5; sx++) out(x + sx, y, t, 1 - wn * .8); for (sx = 1; sx < 4; sx++) out(x + sx, y - 1, t, 1 - wn * .8); if (V.ni + V.du * .7 > .4) out(x + 1 + (i & 1), y + 1, WLT, (V.ni + V.du * .6) * .9 * (1 - wn * .5)); } }
function lt3(c, a) { return [M.min(255, c[0] * a[0] / 255), M.min(255, c[1] * a[1] / 255), M.min(255, c[2] * a[2] / 255)]; }
/* rain, hail, snow beyond the glass; water on it; the frame */
function falling(S) {
  var i, x, y, u, w = S.w, n, a, c = mx3(V.s2, K_WHI, .5), l; n = w[RAI] * 26 + w[DOW] * 60 + w[STO] * 34 + w[SLE] * 14; for (i = 0; i < n; i++) { u = S.t * (1.9 + .5 * hsh(i)) * (1 + .4 * w[DOW]) + hsh(i * 3.7); u -= M.floor(u); a = i > n - 1 ? n - i : 1; y = u * 30 - 5; x = hsh(i * 1.9) * 104 - (w[STO] * 16) * u + w[STO] * 12; l = 3 + 3 * w[DOW]; for (var j = 0; j < l; j++) out(M.floor(x - j * -.45 * w[STO]), M.floor(y - j), c, a * .38); }
  n = w[SNO] * 40 + w[SLE] * 16; for (i = 0; i < n; i++) { u = S.t * (.16 + .1 * hsh(i * 2.2)) * (1 + w[SLE]) + hsh(i * 5.3); u -= M.floor(u); x = hsh(i * 7.9) * 104 + 3 * M.sin(S.t * .7 + i); y = u * 25; out(M.floor(x), M.floor(y), K_WHI, .95); if (i % 3 === 0) out(M.floor(x) + 1, M.floor(y), K_WHI, .8); }
  n = w[HAI] * 26; for (i = 0; i < n; i++) { u = S.t * (1.5 + .4 * hsh(i)) + hsh(i * 3.1); u -= M.floor(u); x = hsh(i * 4.7) * 104; y = u * 27 - 2; out(M.floor(x), M.floor(y), K_WHI, 1); out(M.floor(x), M.floor(y) - 1, K_WHI, .5); }
  /* water on the panes: beads that run; slush that creeps */
  n = w[RAI] * 13 + w[DOW] * 22 + w[STO] * 12; c = mx3(V.s2, K_WHI, .75); for (i = 0; i < n; i++) { u = S.t * (.1 + .12 * hsh(i * 2)) * (1 + w[DOW]) + hsh(i * 9.1); u -= M.floor(u); u = u < .3 ? u * .3 : .09 + (u - .3) * 1.35; x = 3 + hsh(i * 6.1) * 90 + M.sin(u * 11 + i); y = u * 23; for (var q = 0; q < 5; q++) out(M.floor(x), M.floor(y) - q, c, q ? .4 - q * .07 : .9); }
  if (w[SLE] > .02) slush(S); }
function slush(S) { /* a wet sheet that creeps down the glass, hangs in uneven tongues, lets go and gathers again */
  var x, y, k = S.w[SLE], u, l, c0 = mx3(V.s1, K_WHI, .42 - .14 * V.ni), c1 = mx3(V.s2, K_WHI, .2), i; for (x = 2; x < 100; x++) { for (i = 0; TON[i + 1] <= x; i++); u = S.t * (.028 + .02 * hsh(i * 2.7)) + hsh(i * 4.4); u -= M.floor(u); l = (x - TON[i] + .5) / (TON[i + 1] - TON[i]); l = k * (2 + 2 * nz(x * .3, 9) + (u < .8 ? u * 1.25 : (1 - u) * 5) * (5 + 7 * hsh(i * 3.9)) * M.sqrt(4 * l * (1 - l)) * (.75 + .25 * nz(x * .5, 2))); for (y = 0; y < l; y++) out(x, y, y > l - 1 ? c1 : c0, y > l - 1 ? .55 : .92); } }
var TON = [2, 8, 20, 25, 39, 49, 54, 69, 77, 90, 101]; var SLU = [hx('f0f4f8'), hx('ccd4e0')];
function windowFrame(S) { /* white painted frame: rail above, jambs, one stout bar, a deep sill that runs behind the whole viaduct */
  var x, y, k, c, d, s, i, w = S.w, e; c = [0, 0, 0]; for (i = 0; i < 3; i++) c[i] = M.min(255, FRC[i] * (V.A[i] * 1.42 + V.L[i] * .07 + V.B[i] * .3) / 255); d = mx3(c, NAV, .3); e = mx3(c, NAV, .55);
  for (y = 0; y < 25; y++) { out(0, y, c, 1); out(1, y, c, 1); out(2, y, d, 1); out(64, y, d, 1); out(65, y, c, 1); out(66, y, c, 1); out(67, y, c, 1); out(68, y, d, 1); out(119, y, d, 1); out(120, y, c, 1); out(121, y, c, 1); for (x = 122; x < 128; x++) out(x, y, d, 1); }
  for (x = 0; x < 122; x++) { out(x, 0, c, 1); out(x, 1, d, 1); }
  /* the gutter runs over in a downpour: broken streams in front of the glass */
  k = w[DOW]; if (k > .02) for (x = 0; x < 3; x++) for (y = 0; y < 16; y++) { s = nz(x * 9 + 2, y * .32 - S.t * 9); i = x === 0 ? 58 : x === 1 ? 76 : 30; if (s > .3) out(i, y, K_WHI, k * .55); if (s > .45) out(i + 1, y, K_WHI, k * .38); } d = mx3(c, NAV, .3);
  s = sm(S.sn * 1.2 - .1); for (x = 3; x < 118; x++) { if (x > 63 && x < 69) continue; k = s * (3.2 + 2 * nz(x * .13, 5) + (x < 14 ? (14 - x) * .2 : 0)) + sm(S.hh * 1.4) * 1.3 + S.sl * 1.6; for (y = 0; y + h2(x, 3) * .95 < k; y++) out(x, 14 - y, y > k - 1.3 ? K_WHI : mx3(SLU[1], V.s1, .2), 1); }
  for (x = 0; x < 122; x++) { out(x, 15, d, 1); out(x, 16, c, 1); out(x, 17, c, 1); out(x, 18, c, 1); for (y = 19; y < 25; y++) out(x, y, y === 19 ? e : d, 1); } }
/* ---- the land under today's light ---- */
var SLT = new Float32Array(256), CLT = new Float32Array(256);
function groundLight(S) { /* light on every point: sky, sun, lamps, snow, water light from the panes */
  var p, q, F = fb, a, s, l, r, g, b, k, n, A = V.A, B = V.B, L = V.L, d = V.dy, e = V.du, m = V.ni, ar = A[0] / 255, ag = A[1] / 255, ab = A[2] / 255, br = B[0] / 255, bg = B[1] / 255, bb = B[2] / 255, lr = L[0] / 255, lg = L[1] / 255, lb = L[2] / 255, w = S.w, par = w[PAR], wl = S.wl * (V.dy + .7 * V.du + .55 * V.ni), sn = S.sn, sl = S.sl, hh = S.hh, cov, i, wr = V.wn[0], wg = V.wn[1], wb = V.wn[2], x, y, ph, wv, ho = V.lm, dwn = wl * (w[DOW] + w[STO] * .6), rnn = wl * 1.8 * (w[RAI] + w[SLE] * .8 + w[STO] * .3 + w[HAI]), sr = V.s1[0] * .2, sg = V.s1[1] * .2, sb = V.s1[2] * .2, gl = .8 * wl;
  if (par > .01) for (i = 0; i < 256; i++) CLT[i] = 1 - par * .85 * (1 - cloudAt(S, (i - 100) / .9, 0));
  for (p = 0; p < N; p++) { if (REG[p] !== 1) continue; q = p * 3; s = SHD[q] * d + SHD[q + 1] * e + SHD[q + 2] * m; a = SKY_[p];
    if (par > .01) { i = M.floor(WXM[p] * .9 + WZM[p] * .55) + 100 & 255; k = CLT[i]; s *= k; a *= .9 + .1 * k; }
    if (wl > .01) { x = p & 127; y = p >> 7; wv = FLOWM[((y - S.fy & 127) << 7) + (x + SWB[y] & 127)]; k = 1 + dwn * (wv - .42) * .52 + rnn * (wv > .9 ? .3 : wv > .7 ? .13 : -.06); a *= k; s *= k; }
    l = LVA[p] > 0 ? LVA[p] * S.lamp[LID[p]] : 0; r = ALB[q]; g = ALB[q + 1]; b = ALB[q + 2]; if (e > 0 && g > r && g > b) { k = M.min(1, (g - M.max(r, b)) / 40) * e; b += 62 * k; r -= 22 * k; }
    cov = SNW[p]; if (cov > .15 && (sn > .01 || sl > .01 || hh > .01)) { n = SNR[p]; k = (sn * 1.35 - n) * 4; k = k < 0 ? 0 : k > 1 ? 1 : k; i = (sl * .85 - n) * 5; if (i > .75) i = .75; if (i > k) { k = i; r += (212 - r) * k * cov; g += (220 - g) * k * cov; b += (232 - b) * k * cov; } else { k *= cov; r += (246 - r) * k; g += (250 - g) * k; b += (255 - b) * k; } if (hh > .01 && HLM[p] < hh * .2) { r = 250; g = 252; b = 255; } }
    if (WIW[p] > 0) { k = S.win[WID[p]] * WIW[p]; if (k > 0) { F[q] = M.min(255, r * (ar * a + br * s) * (1 - k) + 255 * k * ho); F[q + 1] = M.min(255, g * (ag * a + bg * s) * (1 - k) + 206 * k * ho); F[q + 2] = M.min(255, b * (ab * a + bb * s) * (1 - k) + 110 * k * ho); continue; } }
    r *= ar * a + br * s + lr * l; g *= ag * a + bg * s + lg * l; b *= ab * a + bb * s + lb * l; k = RFW[p] * gl; if (k > 0) { r += k * sr * 2 + k * lr * l * 90; g += k * sg * 2 + k * lg * l * 80; b += k * sb * 2 + k * lb * l * 50; }
    F[q] = r > 255 ? 255 : r; F[q + 1] = g > 255 ? 255 : g; F[q + 2] = b > 255 ? 255 : b; } }
var FLOWM = null, SWB = new Int16Array(64), HLM = null, RIVP = null, RAILS = null;
function buildMore() {
  var x, y, p, a, b, L = []; FLOWM = new Float32Array(128 * 128); for (y = 0; y < 128; y++) for (x = 0; x < 128; x++) { a = nz(x * .25, y / 128 * 6) ; b = nz(x * .25 - 32, y / 128 * 6); a = a + (b - a) * sm((x - 90) / 38); b = nz(x * .25, (y - 128) / 128 * 6) * 1; a = y > 96 ? a + (b - a) * sm((y - 96) / 32) : a; FLOWM[y * 128 + x] = a > .64 ? 1 : a > .52 ? .72 : a > .38 ? .42 : .1; }
  SNR = new Float32Array(N); HLM = new Float32Array(N); for (p = 0; p < N; p++) if (REG[p] === 1) { SNR[p] = .1 + .75 * nz(WXM[p] * .2, WZM[p] * .27) + .12 * hsh(p * .37); y = p >> 7; HLM[p] = y & 1 ? 1 : hsh(((p & 127) + (y >> 1) % 3 >> 1) * 1.91 + y * 7.7) * (1.5 - nz(WXM[p] * .3, WZM[p] * .3 + 9)); if (RVM[p] > 0) L.push(p); } RIVP = new Int16Array(L);
  /* sun on the line, for the trains */
  RAILS = new Float32Array(RN * 3 / 4 | 0); for (x = 0; x < RAILS.length / 3; x++) { rail(x * 2); for (y = 0; y < 3; y++) RAILS[x * 3 + y] = sunAt(RPX, RPY + 5, RPZ, LDIR[y]) * .6 + sunAt(RPX, RPY + 2, RPZ - 1, LDIR[y]) * .4; } }
function sunOnLine(s) { s -= M.floor(s / LEN) * LEN; var n = RAILS.length / 3, i = s / 2, f = i - M.floor(i), j; i = M.floor(i) % n; j = (i + 1) % n; return (RAILS[i * 3] * (1 - f) + RAILS[j * 3] * f) * V.dy + (RAILS[i * 3 + 1] * (1 - f) + RAILS[j * 3 + 1] * f) * V.du + (RAILS[i * 3 + 2] * (1 - f) + RAILS[j * 3 + 2] * f) * V.ni; }
/* the river: blue cellophane that ripples in the draught and carries the sky */
function river(S) {
  var i, p, q, F = fb, x, z, a, k, wi = M.min(1.3, S.wi), c = V.s2, d = V.s0, sp = S.run, gl = .35 + .4 * M.min(1, wi), l = V.du * 1.1 + V.ni * .8 + V.dy * .7, cl = V.clr; for (i = 0; i < RIVP.length; i++) { p = RIVP[i]; q = p * 3; x = WXM[p]; z = WZM[p]; a = nz(x * .2 + z * .1 + sp * .3 * wi, z * (.42 + .25 * wi) + sp * .8); k = a > .66 ? .85 : a > .55 ? .4 : a < .3 ? -.22 : 0; k *= RVM[p]; if (k > 0) { k *= gl; F[q] += (c[0] - F[q]) * k; F[q + 1] += (c[1] - F[q + 1]) * k; F[q + 2] += (c[2] - F[q + 2]) * k; if (a > .7 && cl > .3) { k = RVM[p] * l * cl * .55; F[q] = M.min(255, F[q] + V.B[0] * k); F[q + 1] = M.min(255, F[q + 1] + V.B[1] * k); F[q + 2] = M.min(255, F[q + 2] + V.B[2] * k); } } else if (k < 0) { F[q] *= 1 + k; F[q + 1] *= 1 + k; F[q + 2] *= 1 + k * .6; } } }
/* mist lying in the valley, thicker behind and below; two slow layers */
function fogAt(x, y, z) { return clamp(.1 + .62 * sm((z - 8) / 60) + .34 * sm((z - 16) / 20) * clamp(1 - y / 13, 0, 1), 0, .94); }
function mist(S) { var p, q, F = fb, k = V.fg, a, c = V.fc, t = S.t; if (k < .01) return; for (p = 0; p < N; p++) { q = p * 3; if (REG[p] !== 1) continue; a = CTX[((p >> 7) * 26 >> 6) * 256 + ((p & 127) + (t * 2.4 | 0) & 255)]; a = FOGM[p] * (1.05 + (a > .6 ? .28 : a > .5 ? .1 : a > .4 ? -.08 : -.3)); if (a > .96) a = .96; a *= k; F[q] += (c[0] - F[q]) * a; F[q + 1] += (c[1] - F[q + 1]) * a; F[q + 2] += (c[2] - F[q + 2]) * a; } }
var FOGM = null;
/* ---- small things of the railway ---- */
var GTC = [hx('ffffff'), hx('f04848')], LRD = hx('ff4a40'), LGN = hx('50ff98');
function halo2(x, y, c, r, a) { for (var j = -r; j <= r; j++) for (var i = -r; i <= r; i++) { var d = 1 - M.sqrt(i * i + j * j) / (r + .5); if (d > 0) glow(x + i, y + j, c, a * d * d); } }
function gates(S) { var i, z, a = 1.45 * (1 - sm(S.gt)), c = M.cos(a), s = M.sin(a), k, bl = S.gt > .05 && (S.t % 1.1) < .55; for (i = 0; i < 2; i++) { z = i ? 15 : 5; obj(-24.4, 1, z, 1, 0, 0); pbox(-.6, .6, 0, 5.4, -.5, .5, K_WHI, K_WHI); pbox(-.75, .75, 4.2, 5.8, -.8, .4, bl === !i && S.gt > .05 ? LRD : NAV, NAV, bl === !i && S.gt > .05 ? .95 : 0); for (k = 0; k < 4; k++) pbox(.4 + k * 1.75 * c, .5 + (k + 1) * 1.75 * c + .25, 2.6 + k * 1.75 * s, 3.4 + (k + 1) * 1.75 * s, -.35, .35, GTC[k & 1], GTC[k & 1], .1); } }
function signal(x, y, z, go) { obj(x, y, z, 1, 0, 0); pbox(-.5, .5, 0, 8, -.4, .4, K_WHI, K_WHI); pbox(-2.5, 2.5, 6, 14, -.6, .5, NAV, NAV); pbox(-1.8, 1.8, 9.8, 13.4, -.8, -.5, go ? NAV : LRD, NAV, go ? 0 : 1); pbox(-1, 1, 7, 8.9, -.8, -.5, go ? LGN : NAV, NAV, go ? 1 : 0); }
function crane(S) { /* takes coal from the heap to the wagon on the siding */
  var u = (S.cr % 16) / 16, a, d, g, x = 9, z = 28.5, L = 8.6, ux, uz, hy = 11.5, f; a = u < .1 ? 0 : u < .4 ? sm((u - .1) / .3) : u < .56 ? 1 : u < .9 ? 1 - sm((u - .56) / .34) : 0; d = u < .1 ? 1 - sm(u / .1) : u < .4 ? .0 : u < .56 ? sm(M.min((u - .4) / .06, (.56 - u) / .06)) * .55 : u > .9 ? sm((u - .9) / .1) : 0; f = u > .02 && u < .47; g = -2.5 + 2.0 * a;
  ux = M.cos(g); uz = M.sin(g); obj(x, 1, z, ux, uz, 0); pbox(-1.8, 1.8, 0, 1.2, -1.8, 1.8, NAV, NAV); pbox(-1.1, 1.1, 1.2, 7, -1.1, 1.1, CRB, CRB); pbox(-3, 1.6, 7, 10, -1.6, 1.6, CRB, SIV, 0, texCab2); pbox(1, L + .4, 10, 11, -.45, .45, ORA, ORA); pbox(-3.4, -2, 7.2, 9.4, -1.2, 1.2, NAV, NAV); d = 8.6 - d * 6.4; pbox(L - .25, L + .25, d + 1.4, 10.2, -.25, .25, NAV, NAV); pbox(L - 1.2, L + 1.2, d, d + 1.6, -1, 1, f ? COA : SIV, SIV); S.cu = u; }
function texCab2(f, u, v) { if (v > 8 && v < 9.4 && M.abs(u - .2) < 1) winCol(f); }
function yard(S) {
  var a = S.ta * M.PI + M.PI / 2, ux = M.cos(a), uz = M.sin(a), d; obj(TTX, .6, TTZ, ux, uz, 0); pbox(-8.4, 8.4, 0, .9, -2.4, 2.4, NAV, TAR); pbox(-8.4, 8.4, .9, 1.4, 1.2, 1.7, K_WHI, K_WHI); pbox(-8.4, 8.4, .9, 1.4, -1.7, -1.2, K_WHI, K_WHI);
  d = S.tx; if (d < 14.6) { if (d > .01) { obj(TTX, .9, TTZ + d, 0, S.tt < 20 ? -1 : 1, 0); if (S.tt >= 20) obj(TTX, .9, TTZ + d, 0, 1, 0); } else obj(TTX, .9, TTZ, -ux * -1 * (0 - 1), -uz * -1 * (0 - 1), 0); if (Opz < 34) shunter((15 - d) * (S.tt < 20 ? 1 : -1)); }
  /* siding with its wagon, coal heap */
  obj(14, 1, 19, 1, 0, 0); pbox(-4.5, 4.5, 1, 4.4, -2.2, 2.2, CRB, TAR); pbox(-4, 4, 4.3, 5, -1.8, 1.8, COA, COA); obj(3.5, .8, 22.5, 1, 0, 0); pbox(-3, 3, 0, 1.3, -2.4, 2.4, COA, COA); pbox(-1.9, 1.7, 1.3, 2.5, -1.4, 1.4, COA, COA); pbox(-.8, .7, 2.5, 3.2, -.7, .7, COA, COA); }
/* trees bend from the foot, stiff below, loose at the tip */
var FIR = [hx('2c9c70'), hx('48bc80'), hx('1c7c6c')], LEA = [hx('74c850'), hx('a8e068'), hx('48a858')];
function trees(S) {
  var i, T, q, k, h, bw, y0, x0, sw, j, r, s, n, d, x, xa, xb, p, sh, c, wn = S.sn, col = new Array(3), sun, m, g = S.gu, v; Oux = 1; Ouz = 0;
  for (i = 0; i < TR.length; i++) { T = TR[i]; if (T[5] === undefined) { T[5] = [0, 1, 2].map(function (j) { return sunAt(T[0], T[4] + T[2] * .6, T[1] - .1, LDIR[j]); }); q = prj(T[0], T[4], T[1]); T[6] = q; } q = T[6]; k = q[3]; h = T[2] * k * CS * 2; x0 = q[0] * 2; y0 = q[1] * 2; sun = T[5][0] * V.dy + T[5][1] * V.du + T[5][2] * V.ni; Olm = Z0; Ofg = V.fg * fogAt(T[0], T[4] + 4, T[1]); c = T[3] ? LEA : FIR; OSF = sun; if (S.w[PAR] > .01) OSF *= 1 - S.w[PAR] * .85 * (1 - cloudAt(S, T[0], T[1]));
    shade(c[0], 0, .35, -.5, 1, 0); col[0] = [RR, RG, RB]; shade(c[1], -.55, .75, -.2, 1.06, 0); col[1] = [RR, RG, RB]; shade(c[2], .7, .1, -.3, .96, 0); col[2] = [RR, RG, RB]; shade(K_WHI, -.2, .95, -.1, 1, 0); sh = [RR, RG, RB]; shade(K_SLE, 0, 0, -1, 1, 0); r = [RR, RG, RB];
    sw = (g * (2.6 + 1.6 * S.w[STO]) * (.55 + .45 * M.sin(S.wp * .62 + T[0] * .07 + i)) + .25 * M.sin(S.t * 1.1 + i)) * h / 18; 
    for (j = 0; j <= h; j++) { n = j / h; y0 = M.round(q[1] * 2 - j); if (y0 < 0 || y0 >= SH2) continue; x = x0 + sw * M.pow(n, 1.6); if (n < .16) { bw = 1.1; m = 9; } else if (T[3]) { v = (n - .16) / .84; bw = h * .3 * M.sqrt(M.max(0, 1 - M.pow(v * 1.9 - .85, 2))) * (.86 + .3 * h2(i * 5, j >> 1)); m = 0; } else { v = (n - .16) / .84; d = v * 4 - M.floor(v * 4); bw = h * .32 * (1 - v * .9) * (1.12 - .42 * d); m = d; }
      xa = M.max(0, M.round(x - bw)); xb = M.min(SW - 1, M.round(x + bw - .01)); if (xa > xb) continue; if (xa < DX0) DX0 = xa; if (xb > DX1) DX1 = xb; if (y0 < DY0) DY0 = y0; if (y0 > DY1) DY1 = y0;
      for (s = xa; s <= xb; s++) { p = y0 * SW + s; d = q[2] - 1.2; if (d >= ZB[p]) continue; if (n < .16) v = r; else { d = (s + .5 - x) / (bw + .5); v = T[3] ? (d + (1 - n) * .8 + (h2(s >> 1, (j >> 1) + i * 7) - .5) * .7 < .1 ? col[1] : d > .35 || n < .36 ? col[2] : col[0]) : (d < -.2 && m > .1 ? col[1] : d > .3 || m < .16 ? col[2] : col[0]); if (wn > .02 && (T[3] ? n > .55 + .3 * (1 - wn) + .12 * h2(s >> 1, i) - .1 * (1 - M.abs(d)) : m > .3 + .7 * (1 - wn) - .0 && d < .55)) v = sh; } RR = v[0]; RG = v[1]; RB = v[2]; put(p, q[2] - 1.2); } } } }
/* ---- trains: shadow first, bodies later ---- */
function trainsLight(S, s, x, z) { OSF = sunOnLine(s); if (S.w[PAR] > .01) OSF *= 1 - S.w[PAR] * .85 * (1 - cloudAt(S, x, z)); Ofg = V.fg * fogAt(x, Opy + 3, z) * .5; Osn = S.sn * .92; Olm = .25 + .34 * S.w[DOW] + .3 * S.w[STO] + .12 * S.w[RAI] + .5 * S.lamp[0] * (x < -20 && z < 20 ? 1 : 0) + .3 * (S.lamp[3] * (x > 20 && z < 45 ? 1 : 0)); }
function eachCar(S, fn) { var t, i, s, L; for (t = 0; t < 2; t++) { s = S.q + t * GAP; L = TOFF[t]; for (i = 0; i < L.length; i++) { carAt(s - (t ? 7.2 : 12.4) - L[i], i ? (t ? 3 : 4.2) : (t ? 4 : 6)); if (gone()) S.kit[t][i] = KIT[S.last][t][i]; else if (S.kit[t][i]) fn(S, t, i, s - (t ? 7.2 : 12.4) - L[i]); } } }
function doShadow(S, t, i, s) { trainShadow(i ? (t ? 4.6 : 7) : (t ? 6.6 : 11.8)); if (S.lamp[1] + V.lt > .3 && (V.du + V.ni + V.dy * .5) > .3) spill(S, t, i); }
function spill(S, t, i) { /* warm patches beside lit carriages */ if (t || !i) return; var j, q, u, a = V.lt * (.16 * V.ni + .1 * V.du); if (a < .02) return; for (j = -2; j <= 2; j++) { q = prj(Opx + Oux * j * 2.64, Opy, Opz + Ouz * j * 2.64 - 5); for (u = 0; u < 3; u++) { glow(q[0], q[1] + u, WLT, a * (1 - u * .28)); glow(q[0] + 1, q[1] + u, WLT, a * (1 - u * .28)); } } }
function doCar(S, t, i, s) { var ph = S.wh, lt = V.lt; trainsLight(S, s, Opx, Opz); var k = S.kit[t][i], l; if (S.w[PAR] > .01 && V.ni < .5) { l = clamp(V.wl + S.w[PAR] * V.dy * (1 - cloudAt(S, Opx, Opz)), 0, 1); winSet(l); } if (t) { if (i) wagon(k - 4, ph); else blueLoco(ph, lt); } else if (i) { if (k === 1) coach(ph, i < 3 && S.kit[0][i + 1] ? 0 : 2); else if (k === 2) hopper(ph); else breakdown(ph); } else { redLoco(ph, lt); if (k === 2) leafOn(S); } if (S.w[PAR] > .01) winSet(V.wl); }
function winSet(l) { WNC[0] = V.wn[0] * (1 - l) * V.A[0] / 200 + 255 * l; WNC[1] = V.wn[1] * (1 - l) * V.A[1] / 200 + 214 * l; WNC[2] = V.wn[2] * (1 - l) * V.A[2] / 200 + 124 * l; }
/* a leaf from the garden caught on the buffers */
function leafOn(S) { var w = .5 * M.sin(S.t * 5) * S.wi; pbox(12.3, 12.8, 1.2, 7.4 + w, -3.6, 3, LFC[0], LFC[2]); pbox(12.3, 14.8, .8, 1.5, -3, 2.4, LFC[0], LFC[2]); pbox(11.4, 12.3, 5.8, 7.2 + w, -4.4 + w, -2.4, LFC[1], LFC[0]); pbox(12.2, 12.9, 7.2 + w, 9 + w, -1.4, .6, LFC[0], LFC[2]); }
function beams(S) { /* headlamps: a pool of light running ahead on the line */
  var t, s, i, q, k = V.lt * (.5 * V.dy + .8 * V.du + V.ni) * (1 + .8 * V.fg), f, r, a; if (k < .02) return; for (t = 0; t < 2; t++) { s = S.q + t * GAP; for (i = 0; i < 11; i++) { rail(s + 2 + i * 2.6); Opx = RPX; Opz = RPZ; Opy = RPY; if (gone()) continue; q = prj(RPX, RPY + .6, RPZ); f = 1 - i / 11; r = 2 + (i >> 2); a = k * .16 * f; for (var y = -r; y <= r; y++) for (var x = -r - 1; x <= r + 1; x++) if (x * x * .7 + y * y * 1.6 <= r * r) glow(q[0] + x, q[1] + y, WLT, a * (1 - .35 * V.fg)); } } }
function lampHeads(S) { var i, L, q, k, n = V.dy * .5 + V.du * .8 + V.ni; for (i = 0; i < 5; i++) { L = LAMPS[i]; if (i === 3) continue; q = prj(L[0], L[1], L[2]); if (i !== 6) { obj(L[0], .5, L[2], 1, 0, 0); OSF = .6; Olm = .4; Ofg = V.fg * fogAt(L[0], 5, L[2]); pbox(-.3, .3, 0, L[1] - .6, -.3, .3, NAV, NAV); pbox(-.9, .9, L[1] - .8, L[1] + .5, -.7, .7, WLT, NAV, S.lamp[i] * V.lm); } } }
function haloes(S) { var i, L, q, n = (V.dy * .3 + V.du * .6 + V.ni * .8) * V.lm, go; for (i = 0; i < 5; i++) { if (i === 3) continue; L = LAMPS[i]; q = prj(L[0], L[1], L[2]); if (S.lamp[i] > .02) halo2(q[0], q[1], WLT, 4 + (V.fg > .4 ? 3 : 0), n * .5 * S.lamp[i]); } n = .25 * V.dy + .5 * V.du + .7 * V.ni; q = prj(SG1[0], SG1[1] + (S.go ? 8 : 11.6), SG1[2] - 1); halo2(q[0], q[1], S.go ? LGN : LRD, (S.go ? 3 : 5) + (V.fg > .4 ? 3 : 0), n * (S.go ? .8 - .4 * V.fg : 1 - .5 * V.fg)); if (!S.go) for (i = 0; i < 9; i++) dot(M.floor(q[0]) + i % 3 - 1, M.floor(q[1]) + (i / 3 | 0) - 1, LRD, .75 - .35 * V.fg); /* steam never hides the red */ q = prj(SG2[0], SG2[1] + (S.go ? 8 : 11.6), SG2[2] - 1); halo2(q[0], q[1], S.go ? LGN : LRD, S.go ? 3 : 5, n * (S.go ? .8 : 1)); }
var CRB = hx('98a4cc'), SG1 = [43, 1.4, 27], SG2 = [-35, 14, 54.5];
/* light in the tunnels before a train comes out */
function tunnel(S) { var s = S.q, i, d, x, y, q, k, t; for (t = 0; t < 2; t++) { s = S.q + t * GAP; s -= M.floor(s / LEN) * LEN; d = 146 - s; if (d < 8 && d > -40) { k = d > 0 ? 1 - d / 8 : d > -4 ? 1 : clamp(1 + (d + 4) / 34, 0, 1); q = prj(53, 5, 40); for (y = -4; y <= 4; y++) for (x = -3; x <= 3; x++) if (WIW[(M.floor(q[1] + y)) * W + M.floor(q[0] + x)] > .3 && WID[(M.floor(q[1] + y)) * W + M.floor(q[0] + x)] === 30) glow(q[0] + x, q[1] + y, WLT, k * .55 * (1 - (M.abs(y - 2) + M.abs(x)) / 11)); } } }
/* ---- steam, leaves, stones, snow in the air ---- */
function steam(S) { var i, z, q, r, x, y, a, c1, c2, n, p, X, Y, e; c1 = [M.min(255, V.A[0] * 1.05 + V.B[0] * .5 + 22), M.min(255, V.A[1] * 1.05 + V.B[1] * .5 + 22), M.min(255, V.A[2] * 1.05 + V.B[2] * .5 + 22)]; c2 = mx3(c1, V.A, .45); for (i = 0; i < S.pu.length; i++) { z = S.pu[i]; if (z.a > 3.6) continue; q = prj(z.x, z.y, z.z); r = z.r * q[3]; e = sm((3.6 - z.a) / 2.2) * .85; for (y = M.floor(-r - 1); y <= r + 1; y++) for (x = M.floor(-r * 1.5 - 1); x <= r * 1.5 + 1; x++) { a = x / (r * 1.45); n = h2(x + z.n + 40, (y >> 1) + z.n) * .55; a = a * a + y * y / (r * r) + n; if (a > 1.12) continue; X = M.floor(q[0]) + x; Y = M.floor(q[1]) + y; if (X < 0 || X > 127 || Y < 0 || Y > 63 || PZ[Y * W + X] < q[2] - 1) continue; dot(X, Y, y > r * .3 ? c2 : c1, e * (a > .85 ? .45 : .9) * (1 - V.fg * .5)); } } }
var LF = [['...22..', '.22222.', '2221222', '.21222.', '3.222..'], ['....22.', '..2222.', '.22122.', '.2122..', '322....'], ['.......', '.22222.', '3212222', '..222..'], ['..2222.', '.221222', '3122222', '..2222.']].map(function (R) { var o = []; R.forEach(function (r, y) { for (var x = 0; x < r.length; x++) if (r.charAt(x) !== '.') o.push(x - 3, y - 2, +r.charAt(x)); }); return o; });
var LFC = [hx('ffb030'), hx('f86840'), hx('ffd850')];
function foliage(S) { var i, z, q, k, j, c, d, f, g, X, Y, s, am = [M.min(255, V.A[0] + V.B[0] * .7), M.min(255, V.A[1] + V.B[1] * .7), M.min(255, V.A[2] + V.B[2] * .7)]; for (i = 0; i < S.le.length; i++) { z = S.le[i]; if (z.st === 0) continue; g = topAt(z.x, z.z); if (z.z > 0) { q = prj(z.x, g, z.z); if (z.y - g < 22) for (j = -3; j <= 3; j++) { X = M.floor(q[0]) + j; Y = M.floor(q[1]); if (X >= 0 && X < 128 && Y < 64 && Y >= 0 && REG[Y * W + X]) dot(X, Y, NAV, .3); } }
    q = prj(z.x, z.y, z.z); k = z.st === 2 ? 3 : M.floor((z.r % 4 + 4) % 4); f = LF[k]; c = lt3(LFC[i % 3], am); d = mx3(c, RED, .35); s = z.st === 2 ? 1 : (i & 1 ? 1 : -1); for (j = 0; j < f.length; j += 3) { X = M.floor(q[0]) + f[j] * s; Y = M.floor(q[1]) + f[j + 1]; if (X < 0 || X > 127 || Y < 0 || Y > 63 || PZ[Y * W + X] < q[2] - 4) continue; dot(X, Y, f[j + 2] === 2 ? c : d, 1); } } }
function hail(S) { var i, z, q, X, Y, c = [M.min(255, V.A[0] * 1.1 + V.B[0] * .5 + 30), M.min(255, V.A[1] * 1.1 + V.B[1] * .5 + 30), M.min(255, V.A[2] * 1.1 + V.B[2] * .5 + 30)], d = mx3(c, V.A, .6); for (i = 0; i < S.ba.length; i++) { z = S.ba[i]; if (z.st === 0) continue; q = prj(z.x, z.y, z.z); X = M.floor(q[0]); Y = M.floor(q[1]); if (X < 0 || X > 126 || Y < 1 || Y > 63 || PZ[Y * W + X] < q[2] - 3) continue; dot(X, Y, c, 1); if (z.a < 5) { dot(X, Y - 1, c, 1); dot(X + 1, Y - 1, c, 1); dot(X + 1, Y, d, 1); } } }
function powder(S, dt) { var i, z, q, n = S.w[SNO] * S.fk.length + S.w[SLE] * 14, c = [M.min(255, V.A[0] + V.B[0] + 40), M.min(255, V.A[1] + V.B[1] + 40), M.min(255, V.A[2] + V.B[2] + 40)], X, Y; if (n < .5) return; for (i = 0; i < n; i++) { z = S.fk[i]; z.y -= dt * z.v * (1 + S.w[SLE]); z.x += dt * (1.5 * M.sin(S.t * .8 + z.n) - 1); z.z -= dt * 1.6; if (z.y < topAt(z.x, z.z) || z.z < -4) { z.n += 7; z.y = 34 + 9 * hsh(z.n); z.x = hsh(z.n * 1.7) * 170 - 85; z.z = 10 + hsh(z.n * 2.9) * 74; } q = prj(z.x, z.y, z.z); X = M.floor(q[0]); Y = M.floor(q[1]); if (X < 0 || X > 127 || Y < 0 || Y > 63 || PZ[Y * W + X] < q[2] - 1) continue; dot(X, Y, c, i > n - 1 ? n - i : 1); } }
/* ---- the edge of the board, the table, a pencil, a cork, a mug of tea ---- */
function table(S) {
  var x, y, p, q, F = fb, A = V.A, B = V.B, c, k, i, a, s, t0 = TBC[0], t1 = TBC[1], g; for (y = 48; y < 64; y++) for (x = 0; x < W; x++) { p = y * W + x; if (REG[p] === 1) continue; q = p * 3; if (y < EDG) { c = y === EDG - 5 ? EDC[1] : EDC[0]; k = .92; s = 0; } else { c = y < 60 ? t0 : t1; k = y === EDG ? .6 : y === EDG + 1 ? .82 : 1; s = V.dy * .8 + V.du * .3 + V.ni * .35; } a = LVT[x] * (y < EDG ? .14 : .12); F[q] = M.min(255, c[0] * (A[0] * k + B[0] * s + V.L[0] * a) / 255); F[q + 1] = M.min(255, c[1] * (A[1] * k + B[1] * s + V.L[1] * a) / 255); F[q + 2] = M.min(255, c[2] * (A[2] * k + B[2] * s + V.L[2] * a) / 255); }
  props(S); }
var EDG = 56, EDC = [hx('4890b8'), hx('98d8e8')], TBC = [hx('f4a4a8'), hx('e690a0')], LVT = new Float32Array(W); for (q0 = 0; q0 < W; q0++) LVT[q0] = 1 - M.abs(q0 - 60) / 90;
function spx(x, y, c, k) { dot(x, y, [M.min(255, c[0] * (V.A[0] * .85 + V.B[0] * .55) * k / 255 + V.L[0] * .06), M.min(255, c[1] * (V.A[1] * .85 + V.B[1] * .55) * k / 255 + V.L[1] * .06), M.min(255, c[2] * (V.A[2] * .85 + V.B[2] * .55) * k / 255 + V.L[2] * .04)], 1); }
var MUG = [hx('58c0c8'), hx('fff4e4'), hx('b87868')], CRK = hx('f0c898'), PNK = hx('ff98a8');
function props(S) {
  var x, y, i, u, a, k, n, e; for (x = 62; x < 88; x++) { spx(x, 61, x < 65 ? CRE : YEL, x === 62 ? .5 : 1.1); spx(x, 62, x < 65 ? CRE : YEL, x < 64 ? .5 : .84); dot(x + 1, 63, NAV, .28); } for (y = 61; y < 63; y++) { spx(86, y, SIV, 1); spx(87, y, SIV, 1); spx(88, y, PNK, 1); spx(89, y, PNK, 1); }
  for (y = 0; y < 3; y++) for (x = 0; x < 5; x++) spx(96 + x, 60 + y, CRK, (y === 0 ? 1.12 : y === 1 ? .98 : .82) * (x === 4 ? .85 : 1)); dot(98, 61, NAV, .12); for (x = 0; x < 6; x++) dot(97 + x, 63, NAV, .28);
  /* mug */
  for (y = 0; y < 13; y++) for (x = 0; x < 11; x++) { u = (x - 5) / 5.4; if (y > 11 && (x < 1 || x > 9)) continue; k = u < -.55 ? .98 : u < .2 ? 1.12 : u < .65 ? .92 : .76; spx(111 + x, 49 + y, y > 4 && y < 8 ? MUG[1] : MUG[0], k); } for (x = 1; x < 10; x++) { spx(111 + x, 48, MUG[0], 1.2); spx(111 + x, 49, x === 1 || x === 9 ? MUG[0] : MUG[2], x < 4 ? .85 : 1.05); } [[122, 52], [122, 53], [123, 52], [124, 53], [124, 54], [124, 55], [124, 56], [123, 57], [122, 57], [122, 58]].forEach(function (e) { spx(e[0], e[1], MUG[0], e[1] > 55 ? .75 : .95); });
}
W3.add({ id: 'modelrailway', name: 'Model Railway', how: 'A model railway on a table under an attic window: a red express and a blue goods train share one long line, below past the little town and high above on the stone viaduct. A green engine rides the turntable, a crane loads coal, gates and signals work by themselves. The light of the window and what comes in over its tilted pane, leaves, hail, powder snow and mist at their true size, make the weather of the tiny land',
  ev: [],
  draw: function (c, o) {
    wk(c, o); if (!RDY) build(); var S = c.st.modelrailway, now = o.page ? PG.indexOf(o.page) : o.wx === 'rain' ? RAI : o.wx === 'snow' ? SNO : o.wx === 'storm' ? STO : o.wx === 'cloudy' ? CLO : o.wind > 20 ? WIN : CLR, ph = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0, dt = M.min(.1, c.dt || 0); if (now < 0) now = CLR;
    if (!S) { S = c.st.modelrailway = mk(now, ph); for (var i = 0; i < 90; i++) step(S, now, ph, .05); }
    step(S, now, ph, dt); frame(S); prep(S); sky(S); heavens(S); garden(S); falling(S); windowFrame(S); groundLight(S); river(S); mist(S); table(S); eachCar(S, doShadow); beams(S); tunnel(S);
    begin(); var g = V.L; Lw[0] = g[0]; Lw[1] = g[1]; Lw[2] = g[2]; trees(S); eachCar(S, doCar); still(S); resolve(); steam(S); haloes(S); foliage(S); hail(S); powder(S, dt); props(S);
  } });
function prep(S) {
  var i, l = 0, w = S.w, k = V.du * .5; for (i = 0; i < 12; i++) l += w[i] * (LMP[0][i] * V.dy + LMP[1][i] * V.du + LMP[2][i] * V.ni); V.lt = clamp(l * 1.2, 0, 1) * V.lm; l = clamp(l * 1.25 - .1, 0, 1) * V.lm; V.wl = l; winSet(l);
  S.fy = M.floor(S.t * (3 + 12 * w[DOW] + 5 * w[STO])); for (i = 0; i < 64; i++) SWB[i] = M.round(2.2 * M.sin(i * .16 + S.t * .5) + (w[STO] + w[DOW] * .3) * i * .5); S.go = S.hold <= .8 && !S.ap && (S.sp > .5 || S.last !== LIG);
  V.c3 = [M.min(255, V.A[0] * .75 + V.B[0] * .95 + 40), M.min(255, V.A[1] * .75 + V.B[1] * .9 + 40), M.min(255, V.A[2] * .75 + V.B[2] * .85 + 40)]; V.c2 = mx3(V.c3, V.s1, .4); V.c1 = mx3(V.c3, V.s0, .62); }
function still(S) { Osn = S.sn * .9; Olm = .4 * S.lamp[3]; OSF = 1; Ofg = V.fg * .42; yard(S); crane(S); Olm = .4 * S.lamp[2]; gates(S); Ofg = V.fg * .3; signal(SG1[0], SG1[1], SG1[2], S.go); Ofg = V.fg * .6; signal(SG2[0], SG2[1], SG2[2], S.go); Ofg = Z0; lampHeads(S); }
