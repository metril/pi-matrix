/* Marble Run: a big, colourful marble run stands on a garden table, out in the real weather. Nobody is here; the machine runs itself.
   Way of a marble: great wheel with eight cups (right) > red rail > loop > glass funnel > blue rail > xylophone > see-saw > back into the wheel.
   The wheel turns by the pinwheel on its axle (wind) and by the water that runs over from the pail (rain). Small marbles drop through a gap in the red rail into the pail; when all are in, it tips them into the tray, and the wheel scoops them up again.
   Along the front edge runs a groove for one giant marble that comes by now and then: it fells the dominoes, and a rod sets them up again.
   Motion: every way is a table of places over time, reckoned from gravity, so a marble hurries downhill and slows on the rise. */
var M = Math, N = W * H, PG = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
function hx(h) { return C('#' + h).slice(); }
function tab(s) { return s.trim().split(/\s*\|\s*/).map(function (r) { return r.split(/\s+/).map(hx); }); }
/* one entry per scene: day dusk night. 0-2 sky top, middle, low; 3 cloud light, 4 cloud dark; 5 far hills, 6 near trees, 7 lawn; 8 table; 9 light in the shade, 10 light from the sun or moon */
var TB = [
  tab('2c94f0 285c94 122058|3c84ec 5c4c9c 1c2464|189cd0 14648c 083c5c|a0acc0 54608c 28305c|d4dcdc b88c94 3c5460|6c98a8 3c5c6c 14384c|48609c 342c60 1c1c4c|4890e4 3c4ca4 143478|6a8eae 4c4962 212a51|86a9d9 5064ad 203781|5870d8 38307c 1c1448|34445c 2c2c48 14242c'),
  tab('6cc0fc 90a0a8 24407c|78b4f8 cc7cac 3c4488|60c8dc 6ca49c 186480|bcc4d0 947c98 404c7c|e4e8e4 dcac98 5c7880|94b4bc 6c8488 2c5c6c|6880ac 645080 343470|88c4f8 8478b8 2c5c9c|80a5c3 6a6f88 374572|a0bde4 8683bc 3d5da6|94a0ec 944c90 3c2868|a8a88c b86450 486460'),
  tab('d0f0fc ffcc70 4c74a8|d0e8fc ffb8a4 7070b0|c8f0e0 ffb050 48949c|d8dce0 dca094 60709c|f0f0e8 f8d0a4 84a0a0|bcd0d0 b4a890 507c84|9cb4cc b080a4 505090|d4f0fc f4d8a0 6090c4|95bcd8 929aa1 4f6499|bdd2e8 caa9bc 6a8aca|fce0d0 fc9870 744c8c|f0e498 ffa850 7c9484'),
  tab('ffffff ffe4b0 b0c4e8|ffffff ffc8b0 b8b8f0|ffffff ffd490 a0d8dc|e0e4ec c4a0a4 7484b0|f4f4f0 fcdcb8 94b0b0|b8c8cc 94989c 4c7480|98acc8 906c98 4c5090|f0f8ff e4c4c4 84acdc|95bcd8 8992a5 4f6490|c3d5eb b6a9ce 7694d9|fffcf0 ffb090 a48cd0|8898a4 94748c 4c6468'),
  tab('b8d8f4 c08c84 405c94|a4bce4 a4649c 5458a0|a0d8e4 b87c6c 2c7088|a4acbc 6c6484 384474|d8dcdc cca09c 587480|7c94a0 505c70 204858|4c6094 382e60 28285c|8cb0e4 7468a8 2c5090|6a8aa5 555877 2b3a62|90acd9 7072b4 364f97|9ca4e0 74407c 3c2c68|38445c 3c3450 1c3038'),
  tab('80bce0 a88898 345488|78a8e0 a06ca0 4c549c|60b8c0 8c7c78 206878|94a4b0 7c7088 40507c|d8dedc d8ac98 6c8890|7ca0a4 607074 2c5c68|6480a4 584474 38386c|90c0e8 8878ac 3468a0|7096b2 676c83 374977|a0bae0 8383bc 4d6bb1|8c98d8 884878 443070|5c7080 685070 2c4850'),
  tab('58a884 5c7480 204868|5098a0 744c7c 343c78|38a484 3c7070 105460|7c9890 5c587c 303c64|c4d0cc c0948c 587478|548880 444c60 1c4450|406c74 342c58 28285c|68acac 5c6094 205484|5b8394 4f587b 28365d|80a2ca 636ead 334f97|6c84b0 603868 302458|3c5c60 504868 1c343c'),
  tab('94d468 a4b06c 2c6c70|78c078 b87c84 3c5c88|80d060 b0ac54 1c7870|a0b890 807888 445c78|ccd8c4 c8a48c 688884|74a884 647464 28605c|609484 584c74 34406c|98d8a0 9c98a0 2c7898|709aa1 6a7b88 374d6e|c0d4e8 ada5ca 6383c7|8cb8a0 9c5c74 443c70|689470 4c5c60 2c5048'),
  tab('fce8d8 ecb488 6070a8|e8e0ec dca8b0 7078b4|fcf0cc fcb868 4c8898|d8d4dc a894ac 6474a0|f0ece4 f0c8ac 8098a0|b4bcc0 8c8c94 487484|9cb4cc a888bc 4c5490|f0f8fc c8b4c8 6890c4|8cadcc 7d8ea5 465c88|e1eaf7 d4c1d9 89a4e9|f8e0e8 e08c84 6c549c|a4acb4 8c7c8c 486468'),
  tab('b0bcdc 8478a4 6078b4|a8b0dc 806ca4 6c74b8|a8c0d0 84708c 5088a4|bcc0d0 7c7498 6478a4|dce0e4 b8989c 7c98a4|a0b4c0 6c7888 4c7c90|8c9cc0 705c94 5c60a4|b0c4e4 7c7cb0 5484b8|a8a8b8 847488 646890|ccd8f0 988cc4 7490d4|b4b0e4 744c88 6850a0|8490a0 746c88 4c6c74'),
  tab('fff4d8 ffb464 8cacf0|fff0d8 ff9c84 9c9cf0|fff8c8 ffa43c 74c0d4|646470 604c50 4c5880|585858 604838 404c58|4c5860 484440 2c4450|485068 543c54 2c2c50|ece8ff ffd484 7cb4f0|4c4c58 504450 3c3c58|545c70 604c64 5068a8|ffe8d8 ff8460 9c74d8|74705c a05c38 344844')];
var NC = TB.length, CUR = [], HW = new Float64Array(3); (function () { for (var i = 0; i < NC; i++) CUR.push(new Float64Array(3)); })();
/* levels per scene: oc overcast, cu clouds, wi wisps, th thundercloud, ms storm mass, fg fog, ra rain, hl hail, sl sleet, fk flakes, sn snow lying, ic ice, wt wet, fl water in the rails, wn wind, pt cloud shadows, su sun or moon free */
var LV = {
  oc: [0, 0, 0, 1, .4, 1, 1, .5, 1, .75, 0, .2], cu: [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], wi: [0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], th: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0], ms: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
  fg: [0, 0, 0, 0, 1, .1, .22, 0, .12, .06, 0, .06], ra: [0, 0, 0, 0, 0, .42, 1, 0, 0, 0, 0, .7], hl: [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], sl: [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], fk: [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0],
  sn: [0, 0, 0, 0, 0, 0, 0, 0, .34, 1, 0, 0], ic: [0, 0, 0, 0, 0, 0, 0, 0, 1, .35, 0, 0], wt: [0, 0, 0, 0, .3, .8, 1, .15, .7, 0, 0, .9], fl: [0, 0, 0, 0, 0, .34, 1, 0, .1, 0, 0, .5],
  wn: [.08, .14, 1, .06, .02, .12, .1, .2, .2, .05, .04, .8], pt: [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], su: [1, .85, 1, 0, 0, 0, 0, .55, 0, 0, .7, .1] };
var LT = { oc: [.3, 9, 9], cu: [.5, 10, 9], wi: [.5, 9, 9], th: [.5, 11, 10], ms: [.3, 10, 10], fg: [.5, 11, 11], ra: [3.4, 8.5, 7], hl: [3.4, 8, 5], sl: [3.4, 8, 6], fk: [3.4, 8, 5.5], sn: [6, 13, 13], ic: [6, 11, 9], wt: [4.2, 9, 13], fl: [5, 10, 10], wn: [.5, 7, 7], pt: [.5, 8, 7], su: [.3, 8, 8] };
var LK = Object.keys(LV);

/* ---- noise ---- */
var NZ = (function () { var n = new Float32Array(256 * 64), x, y, i, o = [], q; for (i = 0; i < 14; i++) o.push([1 + M.floor(hsh(i * 3.7) * 9), 1 + M.floor(hsh(i * 5.9) * 5), hsh(i * 7.1) * 6.283, .6 + .5 * hsh(i * 9.7)]);
  for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { q = 0; for (i = 0; i < 14; i++) q += M.sin((x * o[i][0] / 256 + y * (i & 1 ? 1 : -1) * o[i][1] / 64) * 6.283185 + o[i][2]) * o[i][3]; n[y * 256 + x] = clamp(.5 + q / 9, 0, 1); } return n; })();
function nz(x, y) { return NZ[((y + 6400 | 0) & 63) * 256 + ((x + 8192 | 0) & 255)]; }
var CD = new Float32Array(256 * 64), CL = new Float32Array(256 * 64); (function () {
  function v(x, y, qx, qy, sd) { var i = M.floor(x), j = M.floor(y), u = x - i, w = y - j, a; u = u * u * (3 - 2 * u); w = w * w * (3 - 2 * w); function g(a, b) { return hsh(((a % qx) + qx) % qx * 7.13 + ((b % qy) + qy) % qy * 41.7 + sd); } a = g(i, j) + (g(i + 1, j) - g(i, j)) * u; return a + (g(i, j + 1) + (g(i + 1, j + 1) - g(i, j + 1)) * u - a) * w; }
  var x, y, q, wx; for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { wx = v(x / 16, y / 8, 16, 8, 7) * 8; q = v((x + wx) / 42.667, y / 10.667, 6, 6, 19) * .6 + v((x + wx) / 16, y / 5.333, 16, 12, 29) * .28 + v(x / 6.4, (y + wx * .3) / 3.2, 40, 20, 43) * .12; CD[y * 256 + x] = clamp((q - .5) * 1.8 + .5, 0, 1); }
  for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { q = (CD[y * 256 + x] - CD[((y + 61) & 63) * 256 + ((x + 253) & 255)]); CL[y * 256 + x] = clamp(.5 + q * 1.5 + (CD[y * 256 + x] - .5) * .5, 0, 1); }
})();
function cdn(x, y) { return ((y + 6400 | 0) & 63) * 256 + ((x + 8192 | 0) & 255); }
function bl(i, r, g, b, a) { fb[i] += (r - fb[i]) * a; fb[i + 1] += (g - fb[i + 1]) * a; fb[i + 2] += (b - fb[i + 2]) * a; }
var OX = 0;
function dot(x, y, c, a) { x = M.round(x) + OX; y = M.round(y); if (x < 0 || x >= W || y < 0 || y >= H || a <= 0) return; bl((y * W + x) * 3, c[0], c[1], c[2], a > 1 ? 1 : a); }
function mx(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
function glow(cx, cy, r, c, a) { if (a < .01) return; cx += OX; var x, y, d, x0 = M.max(0, M.ceil(cx - r)), x1 = M.min(W - 1, cx + r), y0 = M.max(0, M.ceil(cy - r)), y1 = M.min(H - 1, cy + r), i; for (y = y0; y <= y1; y++) for (x = x0; x <= x1; x++) { d = 1 - M.sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)) / r; if (d <= 0) continue; d = d * d * a; i = (y * W + x) * 3; fb[i] = M.min(255, fb[i] + c[0] * d); fb[i + 1] = M.min(255, fb[i + 1] + c[1] * d); fb[i + 2] = M.min(255, fb[i + 2] + c[2] * d); } }

/* ---- the way of the marbles: contact line, normal, time, length ---- */
var QX = [], QY = [], QN = [], QM = [], QT = [], QL = [], QZ = [], QE = {}; /* QZ: 0 red rail, 1 loop, 2 rise, 3 funnel, 4 drop, 5 blue rail, 6 xylophone, 7 see-saw, 8 feeder */
var WXC = 104, WYC = 31, WR = 19, FX = 37, FY = 22, BARS = [], SEE = [69, 53.4], GRAV = 46;
(function () {
  var t = 0, l = 0, v2 = 90, lx = -1, ly = 0;
  function add(x, y, nx, ny, dt, z) { if (lx >= 0) l += M.hypot(x - lx, y - ly); lx = x; ly = y; t += dt; QX.push(x); QY.push(y); QN.push(nx); QM.push(ny); QT.push(t); QL.push(l); QZ.push(z); }
  /* roll along a line of points; dir -1 leftwards, 1 rightwards */
  function roll(f, n, z, dir, loss, vmin) { var i, p, q, d, tx, ty; p = f(0); for (i = 1; i <= n; i++) { q = f(i / n); d = M.hypot(q[0] - p[0], q[1] - p[1]) + 1e-9; tx = (q[0] - p[0]) / d; ty = (q[1] - p[1]) / d; v2 = M.max(vmin * vmin, v2 + 2 * GRAV * (q[1] - p[1]) - loss * d); add(q[0], q[1], dir < 0 ? -ty : ty, dir < 0 ? tx : -tx, d / M.sqrt(v2), z); p = q; } }
  function bez(a, b, c, d) { return function (u) { var w = 1 - u; return [w * w * w * a[0] + 3 * w * w * u * b[0] + 3 * w * u * u * c[0] + u * u * u * d[0], w * w * w * a[1] + 3 * w * w * u * b[1] + 3 * w * u * u * c[1] + u * u * u * d[1]]; }; }
  function ln(a, b) { return function (u) { return [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]; }; }
  roll(ln([97, 15], [79, 17]), 40, 0, -1, 1, 9); QE.a = QT.length;
  roll(bez([79, 17], [73, 17.5], [80, 35], [64, 35]), 60, 0, -1, 2, 9);
  roll(function (u) { var a = PI / 2 + u * TAU; return [64 + 8 * M.cos(a), 27 + 8 * M.sin(a)]; }, 110, 1, -1, 3, 16);
  roll(bez([64, 35], [56, 35], [55, 30], [51.5, 25]), 34, 2, -1, 3, 9); QE.f0 = QT.length;
  /* funnel: wide slow rounds, then tight fast ones */
  (function () { var en = [QN[QN.length - 1], QM[QM.length - 1]], w, q, i, n = 260, f = 0, u, r, da, x, y, px0 = 0, sp; for (i = 1; i <= n; i++) { u = i / n; r = 1 - .84 * M.pow(u, 1.25); da = TAU * 3.75 / n * (.72 + .56 * u); f -= da; x = FX + 11.4 * r * M.cos(f); y = FY + 1.8 + 2.1 * r * M.sin(f) + (1 - r) * 8; sp = 19 + 13 * u; w = smooth01(u, 0, .09); q = M.hypot(en[0] * (1 - w), en[1] * (1 - w) - w); add(x, y, en[0] * (1 - w) / q, (en[1] * (1 - w) - w) / q, da * 11.4 * r / sp + .0025, 3); } })(); QE.f1 = QT.length;
  (function () { var i, n = 14, y0 = QY[QY.length - 1], x0 = QX[QX.length - 1], u; for (i = 1; i <= n; i++) { u = i / n; add(x0 + (FX - 2 - x0) * u, y0 + (38 - y0) * u * u, 0, -1, .03, 4); } })();
  v2 = 40; roll(ln([FX - 2, 38], [13.5, 40.5]), 60, 5, -1, .4, 7); QE.b1 = QT.length;
  (function () { var i, n = 14, u; for (i = 1; i <= n; i++) { u = i / n; add(13.5 - 5 * M.sin(u * PI / 2), 40.5 + 9 * u * u, 0, -1, .034, 4); } })();
  /* xylophone: hop, hop, hop */
  (function () { var b, i, n = 12, u, x0 = 8.5, y0 = 49.5, w = 8.7; for (b = 0; b < 6; b++) { BARS.push([M.round(x0) - 4, M.round(y0), QT[QT.length - 1]]); for (i = 1; i <= n; i++) { u = i / n; add(x0 + w * u, y0 + .55 * u - 2.6 * u * (1 - u), 0, -1, .5 / n, 6); } x0 += w; y0 += .55; } })();
  v2 = 160; roll(ln([QX[QX.length - 1], 52.8], [77, 53.8]), 34, 7, 1, 5, 7); QE.s1 = QT.length;
  v2 = 130; roll(ln([78, 54.6], [92, 55]), 28, 8, 1, 3, 6);
})();
var QC = QT.length, QEND = QT[QC - 1], QA = new Float64Array(QT), QB = new Float64Array(QL);
QX = new Float64Array(QX); QY = new Float64Array(QY); QN = new Float64Array(QN); QM = new Float64Array(QM);
var GAPT = (function () { for (var i = 0; i < QC; i++) if (QX[i] < 82) return QA[i]; })(), POURT = QA[QE.a + 5];
function at(m) { /* place of the marble from its time on the way */
  var i = m.q, t = m.u; while (i < QC - 2 && QA[i + 1] < t) i++; while (i > 0 && QA[i] > t) i--; m.q = i; var f = clamp((t - QA[i]) / (QA[i + 1] - QA[i] + 1e-9), 0, 1), r = m.r; m.l = QB[i] + (QB[i + 1] - QB[i]) * f; m.x = QX[i] + (QX[i + 1] - QX[i]) * f + QN[i] * r; m.y = QY[i] + (QY[i + 1] - QY[i]) * f + QM[i] * r; m.z = QZ[i]; }

/* ---- fixed picture of the machine: material and light, painted once ---- */
var MT = new Uint8Array(N), SH = new Float32Array(N), RM = new Float32Array(N), MFR = new Uint8Array(N), SHF = new Float32Array(N);
var MAT = ['000000', 'f4cc88', 'f04c3c', 'ffbc20', '30c8bc', '3c80ec', 'e04c9c', '7450d8', 'fcf4e4', 'f04848', 'ff8c30', 'ffd030', '6cd048', '28c0a8', '3c94f0', '7c60e8', 'e85cb8'].map(hx), NM = MAT.length;
(function () {
  function put(x, y, m, s, r) { x = M.round(x); y = M.round(y); if (x < 0 || x >= W || y < 0 || y >= H) return; var p = y * W + x; MT[p] = m; SH[p] = clamp(s, 0, 1); RM[p] = r; }
  function post(x, y0, y1, w) { for (var y = y0; y <= y1; y++) for (var i = 0; i < w; i++) put(x + i, y, 1, i === 0 ? .92 : .55, i === 0 ? .8 : .42); }
  function foot(x, w) { for (var i = 0; i < w; i++) { put(x + i, 55, 1, .95, .7); put(x + i, 56, 1, .45, .1); } }
  var i, x, y, d, z, s, mt;
  post(4, 34, 55, 2); foot(2, 6); post(39, 38, 55, 2); foot(37, 6); post(16, 41, 55, 2); foot(14, 6); post(50, 26, 55, 2); foot(48, 6); post(63, 36, 55, 2); foot(60, 8); post(75, 9, 55, 2); foot(73, 6);
  for (y = 0; y < 6; y++) { put(49 - y, 33 - y, 1, .9, .7); put(49 - y, 34 - y, 1, .5, .3); }
  for (var pass = 0; pass < 2; pass++) for (i = 1; i < QC; i++) { z = QZ[i]; if ((z === 1) !== (pass === 0)) continue; if (z > 2 && z !== 5) continue; if (z === 0 && i < QE.a && QX[i] < 84.5 && QX[i] > 80.4) continue; mt = z === 0 ? (i > QE.a && QY[i] > 28 ? 3 : 2) : z === 1 ? 3 : z === 2 ? 3 : z === 5 ? 5 : 1;
    s = z === 1 ? .84 + .3 * QN[i] * -QM[i] - .12 * QM[i] : .98; for (d = 1.6; d > .1; d -= .5) put(QX[i] - QN[i] * d - .01, QY[i] - QM[i] * d - .01, mt, d > 1 ? s * .66 : s, d > 1 ? .15 : .85); }
  for (x = 36; x < 42; x++) { put(x, 37, 5, .98, .85); put(x, 38, 5, .6, .15); }
  /* wooden brackets that carry it on its two posts */
  for (i = 0; i < 3; i++) { put(38 - i, 41 - i, 1, .9, .7); put(38 - i, 42 - i, 1, .5, .3); put(18 + i, 43 - i, 1, .9, .7); put(18 + i, 44 - i, 1, .5, .3); }
  /* end stop of the blue rail, beams under the xylophone */
  for (y = 36; y < 53; y++) { put(3, y, 5, .95, .9); put(4, y, 5, .6, .2); }
  for (i = 0; i < 6; i++) for (x = 0; x < 9; x++) put(BARS[i][0] + x, BARS[i][1] + 3, 1, .5, .3);
  /* foot of the see-saw */
  for (y = 0; y < 3; y++) for (x = -y - 1; x <= y + 1; x++) put(SEE[0] + x, 55 + y, 3, .95 - .15 * (x > 0) - y * .1, .5);
})();
/* funnel of thin glass: 1 back rim, 2 inside, 3 front rim, 4 outside of the cone, 5 spout */
var FU = new Uint8Array(N), FUS = new Float32Array(N); (function () { var x, y, a, w, p, u; for (y = FY - 6; y < FY + 13; y++) for (x = FX - 16; x <= FX + 16; x++) { p = y * W + x; u = (x - FX) / 14.5; a = u * u + (y - FY) * (y - FY) / 9.6; w = y <= FY ? 14.5 : M.max(3.9, 14.6 - (y - FY - .5) * 1.3);
  if (a <= 1.12) { if (a > .84) FU[p] = y > FY ? 3 : 1; else FU[p] = 2; FUS[p] = y > FY ? .9 : .8; } if (!FU[p] && y > FY && y < FY + 11 && M.abs(x - FX) <= w) { FU[p] = y > FY + 8 ? 5 : 4; } if (FU[p] === 2 || FU[p] > 3) FUS[p] = clamp(.62 - (x - FX) / (w + 1) * .42, .1, 1); } })();

/* ---- ways for the weather: every place where snow can lie, water can run ---- */
var CEL = [], CX = [], CY = [], CT = [], CZ = [], NCEL; (function () { var i, lx = 999, z; for (i = 1; i < QC; i++) { z = QZ[i]; if (z === 1 || z === 3 || z === 4 || z > 5 || (z === 0 && QM[i] > -.6) || (z === 2 && QM[i] > -.6)) { lx = 999; continue; } if (M.round(QX[i] - .01) === lx) continue; if (i < QE.a && QX[i] < 84.5 && QX[i] > 80.4) continue; lx = M.round(QX[i] - .01); CX.push(lx); CY.push(M.round(QY[i] + .5 - .01) - 1); CT.push(QA[i]); CZ.push(z); }
  for (i = 0; i < 6; i++) for (z = 0; z < 8; z++) { CX.push(BARS[i][0] + z); CY.push(BARS[i][1] - 1); CT.push(BARS[i][2] + (z - 3) * .06); CZ.push(6); }
  for (i = 0; i < CX.length; i++) if (CZ[i] === 5) { for (z = 36; z < 42; z++) { CX.push(z); CY.push(37); CT.push(CT[i]); CZ.push(5); } break; } NCEL = CX.length; })();

/* ---- state ---- */
var BIG = [[3.5, 'f03848', 'ffd860'], [3, '2c8cf8', 'f4fcff'], [3.5, '28c878', 'f0ff90'], [3, 'ff8c20', 'fff0b0'], [3.5, '9048e8', 'ff9ce0'], [3, '18c4d8', 'f8f8ff'], [3.5, 'f060b0', 'ffffff']].map(function (b) { return [b[0], hx(b[1]), hx(b[2])]; });
var TINY = ['ff5868', '58b8ff', 'ffd848', '68e088', 'd880ff', 'ff9848', '78f0f0'].map(hx), NB = BIG.length, NT = 8, GIANT = [6.5, hx('2450d8'), hx('50e8e0')], EVP = 58;
function sceneOf(o) { var i = PG.indexOf(o.page); if (i >= 0) return i; return o.wx === 'storm' ? 11 : o.wx === 'snow' ? 9 : o.wx === 'rain' ? 5 : o.wind >= 18 ? 2 : o.wx === 'cloudy' ? 3 : 0; }
function hourOf(o) { return o.tod === 'dusk' ? 1 : o.tod === 'night' ? 2 : 0; }
function setup(c, o) {
  var s = c.st.mrun2 = { sc: sceneOf(o), hr: hourOf(o), t: 1e-9, dt: .05, ch: 60.5, hc: 60.5, w: new Float64Array(12), w0: new Float64Array(12), h: new Float64Array(3), h0: new Float64Array(3), L: {}, wa: .3 + 1e-9, wv: .48, dr: 20 + 1e-9, rp: 1e-9, fp: 1e-9, wp: 1e-9, gu: 1e-9, m: [], bt: 1e-9, bs: 0, bc: 1e-9, bk: 1e-9, see: -1 + 1e-9, sv: 1e-9, bar: new Float64Array(6), gt: EVP - 9.5, gx: -30.5, gr: 1e-9, dom: new Float64Array(7), dv: new Float64Array(7), ds: 0, rod: 1e-9, shk: 1e-9, lamp: 1e-9, bow: -1.5, wet: 1e-9, sn: new Float64Array(NCEL), fa: 1e-9, fx: 1e-9, fy: 1e-9, cup: new Float64Array(8), ro: 1e-9, hs: [], tl: 1e-9 }, i, m;
  s.w[s.sc] = s.w0[s.sc] = 1; s.h[s.hr] = s.h0[s.hr] = 1; LK.forEach(function (k) { s.L[k] = LV[k][s.sc] + 1e-9; }); s.lamp = lampOn(s) + 1e-9; s.sn.fill(s.L.sn);
  for (i = 0; i < NB + NT; i++) { m = { id: i, big: i < NB ? 1 : 0, r: i < NB ? BIG[i][0] : 2, c1: i < NB ? BIG[i][1] : TINY[i % 7], c2: i < NB ? BIG[i][2] : TINY[i % 7], md: 0, u: 1e-9, q: 0, l: 1e-9, x: 1e-9, y: 1e-9, z: 0, ro: i * 1.7 + 1e-9, k: 1e-9, hx: 1e-9, hy: 1e-9, cp: -1, sl: 0, hop: 1e-9, wt: 1e-9 }; if (i < NB) { m.u = QEND * (.045 + .94 * i / NB) + 1e-9; at(m); } else { m.md = 5; m.sl = i - NB; pile(m, 0); } s.m.push(m); }
  for (i = 0; i < 60; i++) s.hs.push({ md: 0, x: 1e-9, y: 1e-9, vx: 1e-9, vy: 1e-9, u: 1e-9, q: 0, r: 1, l: 1e-9, z: 0, t: 1.5 * hsh(i * 3.3), n: i });
  s.bk = 10; return s;
}
function lampOn(s) { return s.hr === 2 ? 1 : s.hr === 1 ? .8 : [0, 0, 0, 0, .45, 0, .5, 0, .3, 0, 0, .8][s.sc]; }
function levels(s, dt) { var L = s.L, i, n, T, a, v, p; for (i = 0; i < LK.length; i++) { n = LK[i]; T = LV[n][s.sc]; if (T === L[n]) continue; a = LT[n]; if (s.ch < (T < L[n] ? M.min(a[0], .6) : a[0])) continue; v = L[n]; if (T > v) L[n] = M.min(T, v + dt / a[1] * (.25 + 1.1 * M.min(1, T - v + .2))); else L[n] = M.max(T, v - dt / a[2] * (.25 + 1.1 * M.min(1, v - T + .2))); } }
function hues(s) { var i, a, h, j, r, g, b, w, d; for (i = 0; i < NC; i++) { r = g = b = 1e-7; for (a = 0; a < 12; a++) { w = s.w[a]; if (w < .003) continue; d = TB[i][a]; for (h = 0; h < 3; h++) { j = w * s.h[h]; if (j < .001) continue; r += j * d[h][0]; g += j * d[h][1]; b += j * d[h][2]; } } CUR[i][0] = r; CUR[i][1] = g; CUR[i][2] = b; } }
function state(k, c, o) {
  var s = c.st.mrun2 || setup(c, o), dt = k.dt, sc = sceneOf(o), hr = hourOf(o), i, q, P; s.t += dt; s.dt = dt;
  if (sc !== s.sc) { if (s.wet > 5 && s.sc > 4 && s.sc < 9 && sc < 2 && hr === 0) s.bow = 1e-9; else if (sc > 1) s.bow = s.bow > 5 ? 85 : -1.5; s.sc = sc; s.ch = 1e-9; } if (hr !== s.hr) { s.hr = hr; s.hc = 1e-9; if (hr && s.bow > 5) s.bow = 85; }
  s.ch += dt; s.hc += dt; s.wet = sc > 4 && sc < 9 ? M.min(20, s.wet + dt) : M.max(0, s.wet - dt * .6); if (s.bow >= 0) { s.bow += dt; if (s.bow > 100) s.bow = -1.5; }
  q = 1 - M.exp(-dt * .5); for (i = 0; i < 12; i++) { s.w0[i] += ((i === sc ? 1 : 0) - s.w0[i]) * q; s.w[i] += (s.w0[i] - s.w[i]) * q; } for (i = 0; i < 3; i++) { s.h0[i] += ((i === hr ? 1 : 0) - s.h0[i]) * q; s.h[i] += (s.h0[i] - s.h[i]) * q; HW[i] = s.h[i]; }
  levels(s, dt); P = s.L; hues(s); q = lampOn(s); if (M.min(s.ch, s.hc) > 2) s.lamp += clamp(q - s.lamp, -dt / 5, dt / 6);
  s.gu = .55 + .45 * M.sin(s.t * .8) * M.sin(s.t * .43 + 1); s.dr += dt * (.8 + 5 * P.wn); s.rp += dt * (46 + 30 * P.ra); s.fp += dt * (6 + 5 * P.wn); s.wp += dt * (1 + 3 * P.wn * s.gu);
  q = .5 + .4 * P.wn * (.6 + .6 * s.gu) + .34 * P.fl - .27 * P.sn - .08 * P.sl - .25 * P.th; s.wv += (q - s.wv) * (1 - M.exp(-dt * .8)); i = wrap(s.t / 1.5, 1); s.wa += s.wv * dt * (1 + P.sl * ((i < .5 ? 4 * M.pow(M.sin(i * TAU), 2) : 0) - 1)); /* in sleet it sticks and breaks free */ if (s.wa > TAU * 40) s.wa -= TAU * 40;
  move(s, dt); return s;
}

/* ---- machine ---- */
function cupX(s, i) { return WXC + WR * M.cos(i * PI / 4 - s.wa); }
function cupY(s, i) { return WYC + WR * M.sin(i * PI / 4 - s.wa); }
var PLX = [-2, 1.6, -.4, -2.2, 2, 0, -1.8, 1.6, -.2, -1.6, 1.4], PLY = [0, 0, -1.4, -2.6, -2.8, -3.6, -4.6, -4.8, -5.6, -6, -6];
var BKX = 80, BKY = 25;
function pile(m, tilt) { m.x = BKX + PLX[m.sl]; m.y = BKY - 1.4 + PLY[m.sl] * .75; if (tilt > .001) { var a = -smooth01(tilt, 0, 1) * 1.95, co = M.cos(a), si = M.sin(a), u = BKX + 4 - m.x, v = m.y - BKY + 5; m.x = BKX + 4 - u * co + v * si; m.y = BKY - 5 + u * si + v * co; } }
function hopTo(m, md) { m.md = md; m.k = 1e-9; m.hx = m.x; m.hy = m.y; }
var ORD = [];
function move(s, dt) {
  var P = s.L, i, j, m, a, n = 0, cp, x, y, sp = 1 - .42 * P.sn - .1 * P.fl - .4 * P.th, slide = P.ic * (1 - P.sn * .8), last = 1e9, ox, gap, full, u, load;
  for (i = 0; i < 8; i++) s.cup[i] = 0; for (i = 0; i < 6; i++) s.bar[i] = M.max(0, s.bar[i] - dt * 1.7); ORD.length = 0;
  for (i = 0; i < s.m.length; i++) { m = s.m[i]; if (m.md === 0) ORD.push(m); else if (m.md === 1 || m.md === 2) s.cup[m.cp] += m.big ? 2 : 1; }
  ORD.sort(function (a, b) { return b.u - a.u; });
  /* on the way: first come first, nobody through another */
  for (i = 0; i < ORD.length; i++) { m = ORD[i]; ox = m.l; u = m.u; a = sp * (m.big ? 1 : .96) * (.94 + m.r * .02); m.u = M.min(QEND, m.u + dt * a); at(m); gap = (m.r + (i ? ORD[i - 1].r : 0) + .4) * (m.z === 3 ? 1.7 : 1); if (i && m.l > last - gap) { m.u = M.max(u - dt * .5, m.u - (m.l - last + gap) / 14); m.u = M.max(0, m.u); at(m); } last = m.l;
    m.ro += (m.l - ox) / m.r * (m.z > 5 ? 1 : -1) * (1 - slide * .85); for (j = 0; j < 6; j++) if (u < BARS[j][2] && m.u >= BARS[j][2]) s.bar[j] = 1;
    if (!m.big && u < GAPT && m.u >= GAPT) { full = 0; for (j = NB; j < s.m.length; j++) if (s.m[j].md > 3 && s.m[j].md < 6) full++; m.sl = full; hopTo(m, 4); }
    if (m.z === 7) m.y += s.see * (m.x - SEE[0]) / 8 * 1.6;
    if (m.u >= QEND - .28 && (i === 0 || ORD[0].md)) { load = -1; for (j = 0; j < 8; j++) { x = cupX(s, j); y = cupY(s, j); if (y > WYC + 14 && x > 95 && x < 102 && s.cup[j] + (m.big ? 2 : 1) <= 2) load = j; } if (load >= 0) { m.cp = load; m.sl = s.cup[load]; s.cup[load] += m.big ? 2 : 1; hopTo(m, 1); } } }
  /* see-saw follows the weight */
  a = -1; for (i = 0; i < ORD.length; i++) if (ORD[i].md === 0 && ORD[i].z === 7 && ORD[i].x > SEE[0] + .5) a = 1; s.sv += ((a - s.see) * 60 - s.sv * 9) * dt; s.see = clamp(s.see + s.sv * dt, -1.05, 1.05);
  for (i = 0; i < s.m.length; i++) { m = s.m[i];
    if (m.md === 1 || m.md === 2) { x = cupX(s, m.cp) + (m.big ? 0 : (m.sl ? 2 : -2)); y = cupY(s, m.cp) + 3.4 - m.r; if (m.md === 1) { m.k += dt / .3; u = M.min(1, m.k); m.x = m.hx + (x - m.hx) * u; m.y = m.hy + (y - m.hy) * u - 5 * u * (1 - u); m.ro += dt * 5; if (u >= 1) m.md = 2; } else { m.x = x; m.y = y; if (y < WYC - 12 && cupX(s, m.cp) < 101) { u = 1; for (j = 0; j < ORD.length; j++) if (ORD[j].md === 0 && ORD[j].l < m.r + ORD[j].r + 1.5) u = 0; for (j = 0; j < s.m.length; j++) if (s.m[j].md === 3) u = 0; if (u) hopTo(m, 3); } } }
    else if (m.md === 3) { m.k += dt / .28; u = M.min(1, m.k); m.x = m.hx + (QX[1] - m.hx) * u; m.y = m.hy + (15 - m.r - m.hy) * u; m.ro -= dt * 5; if (u >= 1) { m.md = 0; m.u = 1e-9; m.q = 0; at(m); } }
    else if (m.md === 4) { m.k += dt / .34; u = M.min(1, m.k); x = BKX + PLX[m.sl]; y = BKY - 1.4 + PLY[m.sl] * .75; m.x = m.hx + (x - m.hx) * u; m.y = m.hy + (y - m.hy) * u * u; if (u >= 1) m.md = 5; }
    else if (m.md === 5) { pile(m, s.bt); }
    else if (m.md === 7) { m.x = TRX(m.sl); m.y = TRY(m.sl); }
    else if (m.md === 6) { m.k += dt / .75; u = M.min(1, m.k); m.x = m.hx + (TRX(m.sl) - m.hx) * u; m.y = m.hy + (TRY(m.sl) - m.hy) * u * u; m.ro += dt * 4; if (u >= 1) m.md = 7; } }
  scoop(s); pail(s, dt); giant(s, dt);
}
function TRX(i) { return 82 + (i % 4) * 3.7 + (i > 3 ? 1.6 : 0); }
function TRY(i) { return 51.6 - (i > 3 ? 3 : 0); }
/* an empty cup takes two small ones out of the tray, unless a big one is waiting */
function scoop(s) { var i, j, x, m, n = 0, top = null; if (s.bs) return; for (i = 0; i < ORD.length; i++) if (ORD[i].md === 0 && ORD[i].u > QEND - 1.1) return; for (i = NB; i < s.m.length; i++) if (s.m[i].md === 6) return; for (j = 0; j < 8; j++) { x = cupX(s, j); if (cupY(s, j) > WYC + 14 && x > 95 && x < 100 && s.cup[j] < 2) { for (i = NB; i < s.m.length; i++) { m = s.m[i]; if (m.md === 7 && (!top || m.sl > top.sl)) top = m; } if (top) { top.cp = j; top.sl = s.cup[j]; s.cup[j]++; hopTo(top, 1); } return; } } }
function pail(s, dt) { var i, n = 0, m; for (i = NB; i < s.m.length; i++) if (s.m[i].md === 5) n++;
  if (!s.bs) { s.bt = M.max(0, s.bt - dt * .9); if (n === NT) { s.bk += dt; if (s.bk > 13) { s.bs = 1; s.bc = 1e-9; } } else s.bk = 1e-9; }
  else { s.bt = M.min(1, s.bt + dt * 1.1); if (s.bt > .5) { s.bc += dt; if (s.bc > .17) for (i = NB; i < s.m.length; i++) { m = s.m[i]; if (m.md === 5 && m.sl === n - 1) { hopTo(m, 6); m.sl = NT - n; s.bc = 1e-9; break; } } } if (!n && s.bt >= 1) { s.bs = 0; s.bk = 1e-9; } } }
/* the giant in the front groove, and the dominoes */
var DX0 = 60, DGAP = 10, ND = 7;
function giant(s, dt) { var i, v, up; s.gt += dt; if (s.gt > EVP) { s.gt = 1e-9; s.gx = -8; s.ds = 1; }
  if (s.gx > -20 && s.gx < 140) { v = 19 + 3 * M.sin(s.gx * .09); s.gx += v * dt; s.gr += v * dt / 6.5; if (s.gx > 139) { s.gx = -30.5; s.rod = 1e-9; } }
  s.shk = s.gx > 40 && s.gx < 135 ? M.min(1, s.shk + dt) : M.max(0, s.shk - dt * 1.4);
  if (s.ds === 1) for (i = 0; i < ND; i++) { if (s.dom[i] < 1 && (i ? s.dom[i - 1] > .5 : s.gx + 7 > DX0)) { s.dv[i] += dt * (7 + 26 * s.dom[i]); s.dom[i] = M.min(1, s.dom[i] + s.dv[i] * dt); } }
  if (s.ds === 1 && s.gx > 128) { s.ds = 2; s.rod = 1e-9; }
  if (s.ds === 2) { s.rod += dt; up = 0; for (i = 0; i < ND; i++) { v = clamp((s.rod - .1 - (ND - 1 - i) * .16) / .7, 0, 1); s.dom[i] = M.min(s.dom[i], 1 - smooth01(v, 0, 1)); s.dv[i] = 1e-9; if (s.dom[i] > .001) up = 1; } if (!up) s.ds = 0; } }

/* ---- light: every material in 12 steps, reckoned once per frame ---- */
var LS = 12, LUT = new Float32Array(NM * LS * 3), AMB = new Float64Array(3), KEY = new Float64Array(3);
function lights(s) { var i, j, q, a, P = s.L, f = s.fa * .5; for (j = 0; j < 3; j++) { AMB[j] = CUR[9][j] / 255 * (.8 + .12 * HW[0] + .1 * HW[2]); KEY[j] = CUR[10][j] / 255 * (.5 + .22 * HW[1]) + f; }
  for (i = 0; i < NM; i++) for (q = 0; q < LS; q++) for (j = 0; j < 3; j++) { a = MAT[i][j]; LUT[(i * LS + q) * 3 + j] = M.min(255, a * (AMB[j] * (.6 + .4 * q / (LS - 1)) + KEY[j] * q / (LS - 1))); } }
function mp(x, y, m, l) { x += OX; if (x < 0 || x >= W || y < 0 || y >= H) return; var i = (y * W + x) * 3, q = (m * LS + (l < 0 ? 0 : l > 1 ? LS - 1 : l * (LS - 1) + .5 | 0)) * 3; fb[i] = LUT[q]; fb[i + 1] = LUT[q + 1]; fb[i + 2] = LUT[q + 2]; }
function ml(x0, y0, x1, y1, m, l) { x0 = M.round(x0); y0 = M.round(y0); x1 = M.round(x1); y1 = M.round(y1); var n = M.max(M.abs(x1 - x0), M.abs(y1 - y0)), i; for (i = 0; i <= n; i++) mp(M.round(x0 + (x1 - x0) * i / (n || 1)), M.round(y0 + (y1 - y0) * i / (n || 1)), m, l); }

/* ---- sky and garden ---- */
var MOX = 88, MOY = 6, SUX = 13;
function skyFill() { var y, x, i, f, A, B, r, g, b; for (y = 0; y < 42; y++) { f = M.floor(M.min(1, y / 38) * 12) / 12 * 2; if (f < 1) { A = CUR[0]; B = CUR[1]; } else { A = CUR[1]; B = CUR[2]; f -= 1; } r = A[0] + (B[0] - A[0]) * f; g = A[1] + (B[1] - A[1]) * f; b = A[2] + (B[2] - A[2]) * f; i = y * W * 3; for (x = 0; x < W; x++, i += 3) { fb[i] = r; fb[i + 1] = g; fb[i + 2] = b; } } }
function heavens(s) {
  var P = s.L, op = clamp(1 - P.oc * 1.3 - P.ms - P.fg - P.th * .5, 0, 1), i, x, y, a, q;
  if (HW[2] > .3 && op > .05) for (i = 0; i < 40; i++) { x = M.floor(hsh(i * 3.7 + 9) * 127); y = M.floor(hsh(i * 6.1 + 4) * 32); if (M.abs(x - MOX) < 7 && M.abs(y - MOY) < 7) continue; dot(x, y, [214, 226, 255], op * smooth01(HW[2], .3, 1) * (.35 + .5 * hsh(i * 1.9)) * (x < 62 && y < 18 ? .55 : 1)); }
  if (HW[1] > .02) { a = HW[1] * (.25 + .75 * P.su); glow(SUX, 37, 34, CUR[2], .5 * a); glow(SUX, 36, 17, [255, 226, 160], .6 * a * P.su); y = 34 - 60 * smooth01(HW[0], 0, 1) + 16 * smooth01(HW[2], 0, .7); a = P.su * M.min(1, HW[1] * 8); if (a > .3) ell(SUX, y, 5, 5, '#fff6cc', smooth01(a, .3, .7)); }
  if (HW[2] > .02) { y = MOY + 46 * (1 - smooth01(HW[2], 0, .95)); q = clamp(P.su * 1.2 - P.th * .85, 0, 1); a = q * smooth01(HW[2], .1, .5); if (a > .03) { glow(MOX, y, 17, [170, 196, 255], .45 * a); ell(MOX, y, 4, 4, '#f8f6e8', a); dot(MOX + 1, y - 1, [186, 194, 214], a); dot(MOX - 2, y + 1, [218, 222, 228], a); dot(MOX - 1, y + 2, [212, 216, 224], a); } }
}
function rows(R) { var o = []; R.forEach(function (r, y) { for (var x = 0; x < r.length; x++) if (r.charAt(x) !== '.') o.push(x, y, +r.charAt(x)); }); return new Float32Array(o); }
var CU1 = rows(['............4444..................', '.........4444444444...............', '........444444444443..4444........', '...4444.4444444444333444444.......', '..4444444444444433334444444333....', '.444444444444333334444444433333...', '4444443333333333333333333333333322', '..22222222222222222222222222222...']);
var CU2 = rows(['.......44444......', '....4444444444....', '..44444444443333..', '.4444333333333333.', '222222222222222222']);
var CS = new Float64Array(18);
function showCloud(A, X, Y, a) { var i, x, c; X = M.round(X); for (i = 0; i < A.length; i += 3) { x = X + A[i]; if (x < 0 || x >= W) continue; c = A[i + 2] * 3; bl(((Y + A[i + 1]) * W + x) * 3, CS[c], CS[c + 1], CS[c + 2], a); } }
function wrap(v, n) { v %= n; return v < 0 ? v + n : v; }
function cumuli(s) { var i, j, a = smooth01(s.L.cu, 0, .8); for (i = 0; i < 5; i++) for (j = 0; j < 3; j++) CS[i * 3 + j] = CUR[4][j] + (CUR[3][j] - CUR[4][j]) * M.max(0, (i - 1.6) / 2.4); showCloud(CU1, wrap(s.dr * 1.2 + 24, 180) - 36, 7, a); showCloud(CU2, wrap(s.dr * 1.2 + 104, 180) - 36, 4, a); showCloud(CU1, wrap(s.dr * 1.2 + 140, 180) - 36, 19, a); }
function overcast2(s) { var P = s.L, w = s.w, y, x, i, v, f, a, d = M.floor(s.dr), oc = M.min(1, P.oc), c0 = CUR[4], c1 = CUR[3], q = 20 * w[5] + 40 * w[8] + 9 * w[9] + 52 * w[6] + 31 * w[7], th, dp = 24 + 12 * w[6] + 6 * w[5] - 8 * w[7] - 3 * w[3];
  for (y = 0; y < 38; y++) { th = y * .9 + q; for (x = 0; x < W; x++) { v = cdn(x - d + q * 5, th); a = (dp + (CD[v] - .5) * 36 - y) / 9 + (w[3] + w[8]) * .3; a = a < 0 ? 0 : a > 1 ? 1 : a; a *= oc * .9; if (a < .02) continue; f = M.floor(CL[v] * 4.99) / 4; i = (y * W + x) * 3; bl(i, c0[0] + (c1[0] - c0[0]) * f, c0[1] + (c1[1] - c0[1]) * f, c0[2] + (c1[2] - c0[2]) * f, a); } } }
function wisps(s) { var y, x, v, a = s.L.wi, d = s.dr * 1.5, c = CUR[3], c2 = CUR[4]; for (y = 3; y < 27; y++) for (x = 0; x < W; x++) { v = nz(x * .6 - d + y * 2.6, y * 2.3 + 34) - .67 + (a - 1) * .33; if (v > 0) bl((y * W + x) * 3, v > .05 ? c[0] : (c[0] + c2[0]) / 2, v > .05 ? c[1] : (c[1] + c2[1]) / 2, v > .05 ? c[2] : (c[2] + c2[2]) / 2, M.min(.75, v * 11)); } }
/* storm: one heavy mass leaning in from the right, a low ragged slit of light at the left */
function stormMass(s) { var x, y, v, a, f, d = s.dr * .7, m = s.L.ms, c0 = CUR[4], c1 = CUR[3], q; for (x = 0; x < W; x++) { f = 26 + 11.5 * smooth01(x, 40, 92) + (nz(x * 4 - d * 2, 20) - .5) * 3 - (1 - m) * 60; for (y = 0; y < M.min(40, f + 8); y++) { q = cdn(x - M.floor(d), y + 22); v = clamp((f - y + (CD[q] - .5) * 4) / 1.6, 0, 1); if (v < .02) continue; a = clamp(CL[q] * .95 - .1 + (v < .9 ? .2 : 0), 0, 1); a = M.floor(a * 4.99) / 4; bl((y * W + x) * 3, c0[0] + (c1[0] - c0[0]) * a, c0[1] + (c1[1] - c0[1]) * a, c0[2] + (c1[2] - c0[2]) * a, v * .96); } } }
var RBC = [[250, 90, 90], [252, 170, 80], [250, 232, 110], [110, 220, 130], [90, 170, 250], [160, 120, 230]];
function rainbow(s) { var a = smooth01(s.bow, 7, 14) * (1 - smooth01(s.bow, 84, 95)) * .62 * HW[0], x, y, d; if (a < .01) return; for (y = 2; y < 42; y++) for (x = 40; x < W; x++) { d = 56 - M.sqrt((x - 106) * (x - 106) + (y - 64) * (y - 64)) ; if (d < 0 || d >= 6) continue; bl((y * W + x) * 3, RBC[d | 0][0], RBC[d | 0][1], RBC[d | 0][2], a); } }
/* land: far hills, a line of garden trees (an uneven hedge, two poplars, a broad old pear tree at the right), lawn */
var HIL = [], TRE = [], TRK = []; (function () { for (var x = 0; x < W; x++) { HIL.push(M.round(35 - 3.5 * M.sin(x * .036 + .6) - 1.4 * M.sin(x * .093))); var t = 41 - 2.6 * nz(x * 2.2, 11) - 1.4 * hsh((x >> 1) * 3.1), q; if (x > 82) t = M.min(t, 24 + 14 * M.pow(M.abs((x - 110) / 27), 2.4) - 3.2 * nz(x * 5, 40) + 1.6 * hsh((x >> 1) * 7.7)); TRE.push(t); } })();
function land(s) {
  var x, y, i, P = s.L, sway, t, h, a = CUR[5], b = CUR[6], c = CUR[7], sn = clamp(P.sn, 0, 1), b2 = mx(b, CUR[2], .24), b3 = mx(b, [20, 40, 70], .16), w = mx(CUR[8], [255, 255, 255], .3), c2 = mx(c, CUR[10], .16 * P.su + .05), c3 = mx(c, b, .3), q, lx = HW[1] > .5 ? 1 : 0;
  for (x = 0; x < W; x++) { sway = P.wn * 1.6 * M.sin(s.wp * .9 - x * .05); t = M.round(TRE[clamp(M.round(x - sway * (TRE[x] < 34 ? 1 : .4)), 0, W - 1)]); for (y = HIL[x]; y < 42; y++) { i = (y * W + x) * 3; if (y < t) { q = .92; bl(i, a[0], a[1], a[2], 1); } else { h = nz(x * 1.9 + 7, y * 3.1 + 3) * 1.1 - (y - t) * .022 - .1; h = h > .5 ? b2 : h > .26 ? b : b3; if (y - t < 1 + sn * 1.6 && sn > .1) { fb[i] = h[0] + (w[0] - h[0]) * sn; fb[i + 1] = h[1] + (w[1] - h[1]) * sn; fb[i + 2] = h[2] + (w[2] - h[2]) * sn; } else { fb[i] = h[0]; fb[i + 1] = h[1]; fb[i + 2] = h[2]; } } }
    if (t < HIL[x]) for (y = t; y < HIL[x]; y++) { i = (y * W + x) * 3; h = nz(x * 1.9 + 7, y * 3.1 + 3) * 1.1 - (y - t) * .022 - .1; h = h > .5 ? b2 : h > .26 ? b : b3; q = y - t < 1 + sn ? sn : sn > .1 && nz(x * 6, y * 9) > .66 ? sn * .7 : 0; fb[i] = h[0] + (w[0] - h[0]) * q; fb[i + 1] = h[1] + (w[1] - h[1]) * q; fb[i + 2] = h[2] + (w[2] - h[2]) * q; }
    for (y = 42; y < 53; y++) { i = (y * W + x) * 3; q = ((x + (y - 42) * (x - 64) * .05 + 640) / 9 | 0) & 1; h = y < 43 ? c3 : q ? c : c2; fb[i] = h[0]; fb[i + 1] = h[1]; fb[i + 2] = h[2]; } }
}
/* flower border right behind the table: long stems that bend in the wind, heads shut and hang in cold and wet */
var FLW = []; (function () { for (var i = 0; i < 15; i++) { var x = 66 + i * 4.3 + 2 * hsh(i * 4.1); FLW.push([x, 44.5 + 4 * hsh(i * 7.3), i % 4]); } })();
var FLC = ['ff6c88', 'fff4d0', 'b088f8', 'ffb040'].map(hx);
function border(s) { var P = s.L, i, f, x, y, d, c, st = mx(CUR[6], CUR[7], .4), h = clamp(P.sn + P.ic * .5 + P.ra * .4 + P.hl * .3, 0, 1), k, L = [AMB[0] + KEY[0] * .5, AMB[1] + KEY[1] * .5, AMB[2] + KEY[2] * .5]; for (i = 0; i < FLW.length; i++) { f = FLW[i]; d = (P.wn * (1.6 + 1.6 * s.gu) * (.6 + .4 * M.sin(s.wp * 2.2 - f[0] * .12)) + .4 * M.sin(s.t * .7 + i)); y = f[1] + h * 1.6; for (k = 53; k > y; k--) { x = f[0] + d * M.pow((53 - k) / 8, 2); dot(x, k, st, 1); } x = M.round(f[0] + d * M.pow((53 - y) / 8, 2)); y = M.round(y); k = FLC[f[2]]; c = [M.min(255, k[0] * L[0]), M.min(255, k[1] * L[1]), M.min(255, k[2] * L[2])]; if (P.sn > .5) c = mx(c, [250, 252, 255], .6 * P.sn); dot(x, y - 1, c, 1); dot(x + 1, y - 1, c, 1); dot(x, y, mx(c, st, .35), 1); dot(x + 1, y, c, 1); if (h < .5) dot(x - 1, y, c, 1); } }
/* table: pale painted boards; cloud shadows wander over lawn and table */
function table(s) { var P = s.L, x, y, i, c = CUR[8], e = mx(c, [255, 255, 255], .22), j = mx(c, CUR[4], .34), g = mx(c, CUR[4], .14), w = [252, 253, 255], h, q, sn; w = mx(w, CUR[8], .35); for (y = 52; y < H; y++) for (x = 0; x < W; x++) { i = (y * W + x) * 3; h = y === 52 ? e : y === 57 || y === 61 ? j : y > 57 && y < 61 ? c : y < 57 ? c : g; fb[i] = h[0]; fb[i + 1] = h[1]; fb[i + 2] = h[2]; if (P.sn > .02) { q = clamp(P.sn * 1.7 - .8 * nz(x * 4, y * 9), 0, 1); q = q > .5 ? M.min(1, P.sn * 1.6) : q; bl(i, w[0], w[1], w[2], q * .92); } } }
function cloudShade(s) { var a = s.L.pt * (.34 * HW[0] + .2 * HW[1] + .22 * HW[2]), y, x, v, i, d = s.dr * 2.2; if (a < .01) return; for (y = 34; y < H; y++) for (x = 0; x < W; x++) { v = nz(x * .55 - d + (y - 34) * .5, y * .4 + 8) - .47; if (v < 0) continue; v = v > .06 ? a : a * v / .06; i = (y * W + x) * 3; fb[i] *= 1 - v; fb[i + 1] *= 1 - v * .9; fb[i + 2] *= 1 - v * .6; } }
/* shadow of the machine on the table */
function castShadow(s) { var a = (.3 * HW[0] + .42 * HW[1] + .3 * HW[2]) * s.L.su + .1, k, i, x, y, w; for (k = 0; k < 7; k++) { x = [6, 41, 52, 64, 76, 96, 116][k]; w = k > 4 ? 5 : 3; for (y = 57; y < H; y++) for (i = 0; i < w; i++) { var X = x + i + M.round((y - 56) * (HW[1] > .5 ? 1.1 : .9)); if (X < 0 || X >= W) continue; var p = (y * W + X) * 3; fb[p] *= 1 - a; fb[p + 1] *= 1 - a * .92; fb[p + 2] *= 1 - a * .7; } } }

/* ---- the machine ---- */
var RIM = []; (function () { for (var y = -21; y <= 21; y++) for (var x = -21; x <= 21; x++) { var d = M.sqrt(x * x + y * y); if (d >= 17.4 && d < 19.6) RIM.push(WXC + x, WYC + y, d > 18.5 ? .55 - .4 * (x + y) / 27 : .3); } })();
var DISC = []; (function () { for (var y = -11; y <= 11; y++) for (var x = -11; x <= 11; x++) { var d = M.sqrt(x * x + y * y); if (d < 11.2) DISC.push(WXC + x, WYC + y, M.atan2(y, x), d, .62 - .3 * (x + y) / 15); } })();
var BLD = [9, 11, 12, 13, 15, 16], CUPM = [9, 11, 13, 10, 14, 12, 15, 16];
function strut() { ml(103, 31, 93, 56, 8, .8); ml(104, 31, 94, 56, 8, .4); ml(105, 31, 115, 56, 8, .8); ml(104, 31, 114, 56, 8, .5); }
function wheel(s, dx) {
  var i, a, x, y, u, f, dk = HW[1], l; strut();
  for (i = 0; i < RIM.length; i += 3) { l = RIM[i + 2]; if (dk > .02) l = l * (1 - dk) + dk * (RIM[i] < WXC - 6 ? .95 : .25); mp(RIM[i], RIM[i + 1], 7, l); }
  for (i = 0; i < 8; i++) { a = i * PI / 4 - s.wa; ml(WXC + 10 * M.cos(a), WYC + 10 * M.sin(a), WXC + 17 * M.cos(a), WYC + 17 * M.sin(a), 8, .75); }
  for (i = 0; i < DISC.length; i += 5) { u = (DISC[i + 2] + s.wa + DISC[i + 3] * .07) / TAU * 6; u -= M.floor(u / 6) * 6; f = u - M.floor(u); if (DISC[i + 3] < 1.8) mp(DISC[i], DISC[i + 1], 8, .9); else mp(DISC[i], DISC[i + 1], f < .14 ? 8 : BLD[M.floor(u) % 6], f < .14 ? .75 : (1.05 - f * .75) * (.6 + DISC[i + 4] * .6)); }
}
function cups(s, front) { var i, x, y, j, m, P = s.L, sn = P.sn, sl = P.ic * (1 - P.sn), c = SNC[0], b = SNC[1], g = SNC[2]; for (i = 0; i < 8; i++) { x = M.round(cupX(s, i)); y = M.round(cupY(s, i)); m = CUPM[i];
  if (!front) { for (j = -4; j <= 4; j++) for (var k = 1; k < 4; k++) mp(x + j, y + k, m, .45); mp(x, y, 8, .9); if (sn > .02) for (j = -4; j <= 4; j++) heap(x + j, y + 3, 4.4 * sn * (1 - j * j / 40), c, b); if (sl > .02) for (j = -4; j <= 4; j++) heap(x + j, y + 3, sl * (4.4 - j * j * .14 + (i + j & 1) * .5), g, mx(g, CUR[4], .5)); }
  else { for (j = -4; j <= 4; j++) { mp(x + j, y + 4, m, .55 - j * .05); if (j > -4 && j < 4) mp(x + j, y + 5, m, .32); } mp(x - 4, y + 3, m, .95); mp(x + 4, y + 3, m, .5); mp(x - 4, y + 2, m, 1); mp(x + 4, y + 2, m, .7); if (sn > .02) for (j = -4; j <= 4; j++) { dot(x + j, y + 3, b, sn); dot(x + j, y + 2, c, j * j > 8 ? sn : sn * .9); }
    if (sl > .02) { for (j = -4; j <= 4; j++) dot(x + j, y + 3, (i * 3 + j & 3) ? g : mx(g, FA, .5), sl); for (j = -3; j < 4; j += 2) { m = sl * (1 + 2.6 * hsh(i * 5.3 + j)); for (k = 0; k < m; k++) dot(x + j, y + (j * j > 8 ? 5 : 6) + k, ICC[k > m - 1.5 ? 1 : 0], M.min(1, m - k)); } } } } }
function frame(s) { var p, i, q, l, dk = HW[1]; for (p = 0; p < N; p++) { if (!MT[p]) continue; l = SH[p] * (1 - dk) + RM[p] * dk; q = (MT[p] * LS + (l * (LS - 1) + .5 | 0)) * 3; i = (p + OX) * 3; fb[i] = LUT[q]; fb[i + 1] = LUT[q + 1]; fb[i + 2] = LUT[q + 2]; } }
var BARM = [9, 10, 11, 12, 14, 15];
function bars(s) { var i, b, x, g, m; for (i = 0; i < 6; i++) { b = BARS[i]; m = BARM[i]; g = s.bar[i]; for (x = 0; x < 8; x++) { mp(b[0] + x, b[1], m, 1); mp(b[0] + x, b[1] + 1, m, .7); mp(b[0] + x, b[1] + 2, m, .35); if (g > .02) { dot(b[0] + x, b[1], mx(MAT[m], [255, 255, 255], .75), g); dot(b[0] + x, b[1] + 1, mx(MAT[m], [255, 255, 255], .3), g); } } if (g > .02) glow(b[0] + 3.5, b[1], 7, MAT[m], g * (.25 + .45 * (HW[1] + HW[2]))); } }
function seesaw(s) { var x, y; for (x = -8; x <= 8; x++) { y = M.round(SEE[1] + s.see * x / 8 * 1.6 + .4); mp(SEE[0] + x, y, 6, .98); mp(SEE[0] + x, y + 1, 6, .4); } }
/* the light of a flash runs from left to right over all that is glass or polished */
function run(s, x) { if (!(s.fr < 1.3)) return 0; var d = (x + 14 - s.fr * 130) / 11; return d > 2 || d < -2 ? 0 : s.fk * M.exp(-d * d); }
function sheen(s) { if (!(s.fr < 1.3)) return; var x, y, p, a; for (x = 0; x < W; x++) { a = run(s, x); if (a < .03) continue; for (y = 0; y < 56; y++) { p = y * W + x; if (FU[p]) bl(p * 3, 255, 252, 255, a * .85); else if (MT[p] === 3 || MT[p] === 5) bl(p * 3, 255, 250, 235, a * .6); } } }
/* one marble: a round glass ball with a swirl that turns as it rolls */
function ball(m, x, y, r, ro, c1, c2, s, em) {
  var X = M.floor(x - r + .5), Y = M.floor(y - r + .5), n = M.round(r * 2), i, j, u, v, d, c, l, q, a, co = M.cos(ro), si = M.sin(ro), k0 = AMB[0] * .95 + KEY[0] * .5, k1 = AMB[1] * .95 + KEY[1] * .5, k2 = AMB[2] * .95 + KEY[2] * .5, dk = HW[1], R2 = n / 2, rr = n < 4 ? 2.6 : R2 * R2 + .1 * R2; if (em > 0) { k0 = k0 + (1.02 - k0) * em; k1 = k1 + (1.02 - k1) * em; k2 = k2 + (1.02 - k2) * em; }
  for (j = 0; j < n; j++) for (i = 0; i < n; i++) { u = i + .5 - R2; v = j + .5 - R2; d = u * u + v * v; if (d > rr) continue; if (X + i + OX < 0 || X + i + OX >= W || Y + j < 0 || Y + j >= H) continue; q = ((Y + j) * W + X + i + OX) * 3; u /= R2; v /= R2; d = u * co + v * si; a = v * co - u * si; c = n > 3 && M.abs(d + .5 * a * a * (a > 0 ? 1 : -1)) < .3 ? c2 : c1; l = 1.02 - .32 * (u * .6 + v * .8); if (u * .6 + v * .75 > .5) l += .26; if (dk > .05) l += dk * (u < -.35 ? .42 : -.1); fb[q] = M.min(255, c[0] * k0 * l); fb[q + 1] = M.min(255, c[1] * k1 * l); fb[q + 2] = M.min(255, c[2] * k2 * l); }
  a = .75 + .25 * (HW[0] + em); if (n < 4) dot(X, Y + (n > 2 ? 0 : 0), [255, 255, 255], a * .8); else { dot(X + (n > 4 ? 1 : 1), Y + 1, [255, 255, 255], a); if (n > 5) dot(X + 2, Y + 1, [255, 255, 255], a); }
  if (s.fr < 1.3) { a = run(s, x); if (a > .03) { glow(x, y, r + 4, [200, 200, 255], a * .7); for (j = 0; j < n; j++) for (i = 0; i < n; i++) { u = i + .5 - R2; v = j + .5 - R2; if (u * u + v * v <= rr) dot(X + i, Y + j, FA, a * (u < 0 ? .9 : .5)); } } }
}
function mar(s, m) { var em = smooth01(HW[2] + .35 * HW[1], .2, 1) * .8, dy = m.md === 0 ? M.max(0, M.sin(s.t * 13 + m.id * 1.9)) * s.shk * (m.z > 2 && m.z < 5 ? 0 : 1.1) : 0; if (em > .1 && m.big) glow(m.x, m.y, m.r + 5, m.c1, em * .42); ball(m, m.x, m.y - dy, m.r, m.ro, m.c1, m.c2, s, em); }
function funnel(s, front) { var p, x, y, i, k, c = MAT[4], P = s.L, a, r = AMB[0] + KEY[0] * .5, g = AMB[1] + KEY[1] * .5, b = AMB[2] + KEY[2] * .5, f, hi = mx(c, [255, 255, 255], .6), dk = mx(c, [0, 40, 90], .3), em = HW[2] * .4 + HW[1] * .2; for (y = FY - 6; y < FY + 13; y++) for (x = FX - 16; x <= FX + 16; x++) { p = y * W + x; k = FU[p]; if (!k) continue; i = (p + OX) * 3; if (!front) { if (k === 1) bl(i, hi[0] * r, hi[1] * g, hi[2] * b, 1); else if (k === 2) bl(i, dk[0] * r, dk[1] * g, dk[2] * b, .5); } else { if (k === 3) bl(i, M.min(255, hi[0] * (r + em)), M.min(255, hi[1] * (g + em)), M.min(255, hi[2] * (b + em)), 1); else if (k > 3) { f = FUS[p]; f = f > .85 ? hi : f > .4 ? c : dk; bl(i, M.min(255, f[0] * (r + em * .8)), M.min(255, f[1] * (g + em * .6)), M.min(255, f[2] * (b + em * .6)), k === 5 ? .9 : .74); } } } }
function pailDraw(s) { var t = smooth01(s.bt, 0, 1), a = -t * 1.95, co = M.cos(a), si = M.sin(a), x, y, u, v, m = 14, px1 = BKX + 4, py = BKY - 5, P = s.L, w; /* turns round its right upper edge, held by a wooden bracket */
  ml(77, 28, 85, 28, 1, .9); ml(77, 29, 85, 29, 1, .4); ml(85, 20, 85, 27, 1, .8);
  for (y = BKY - 14; y < BKY + 6; y++) for (x = BKX - 5; x < BKX + 16; x++) { u = (px1 - x - .5) * co + (y + .5 - py) * si; v = -(px1 - x - .5) * si + (y + .5 - py) * co; if (v < 0 || v > 7.2) continue; w = 7.6 - v * .16; if (u < v * .16 - .3 || u > w) continue; w = 7.6 - u; mp(x, y, m, v < 1.1 ? 1 : w < 2.2 ? .85 : w < 5 ? .6 : .3); if (v >= 3 && v < 4.2) mp(x, y, 8, .9 - w * .06); }
  if (P.fl > .1 && t < .1) for (x = 0; x < 6; x++) dot(BKX - 2 + x, BKY - 5, mx(CUR[2], [120, 200, 255], .5), M.min(1, P.fl * 3)); }
/* front lip of the troughs: every marble sits in its track; front wall of the tray by the wheel */
function lips(s) { var i, x, y; for (i = 0; i < NCEL; i++) if (CZ[i] === 5 || CZ[i] === 0 && CX[i] > 75) mp(CX[i], CY[i], CZ[i] ? 5 : 2, 1); for (y = 52; y < 58; y++) for (x = 79; x < 97; x++) if (y > 52 || x < 80 || x > 95) mp(x, y, 13, y === 53 ? 1 : y > 56 ? .3 : .62); }
/* glass balls on the posts that take in light by day and shine after dark */
var LMP = [[4.5, 31.5, 28], [75.5, 6, 30], [104, 31, 26], [50.5, 22.5, 24]], LMAP = (function () { var m = new Float32Array(N), p, i, d; for (p = 0; p < N; p++) { for (i = 0; i < 4; i++) { d = M.hypot(p % W + .5 - LMP[i][0], ((p / W | 0) + .5 - LMP[i][1]) * 1.05) / (LMP[i][2] * 1.5); if (d < 1) m[p] += (1 - d) * (1 - d) * (i === 2 ? .7 : 1); } if (m[p] < .01) m[p] = 0; } return m; })();
function lampBalls(s) { var i, x, y, l = s.lamp; for (i = 0; i < 4; i++) { if (i === 2) continue; x = LMP[i][0]; y = LMP[i][1]; var c = mx([210 * (AMB[0] + KEY[0] * .4), 225 * (AMB[1] + KEY[1] * .4), 235 * (AMB[2] + KEY[2] * .4)], [255, 226, 150], l); if (l > .02) glow(x, y, 12, [255, 170, 80], l * (.35 + .35 * HW[2])); ell(x + OX, y, 2.2, 2.2, c, 1); dot(x - 1, y - 1, [255, 255, 255], 1); } }
function lampLight(s) { var a = s.lamp * (.35 + .5 * HW[1] + 1.15 * HW[2]) * (.25 + .75 * (HW[1] + HW[2])), p, i, v; if (a < .02) return; for (p = 28 * W * 0; p < N; p++) { v = LMAP[p]; if (!v) continue; if (p < 42 * W && !(MT[p])) v *= .1; i = p * 3; v *= a; fb[i] = M.min(255, fb[i] * (1 + v) + 26 * v); fb[i + 1] = M.min(255, fb[i + 1] * (1 + v * .72) + 14 * v); fb[i + 2] = M.min(255, fb[i + 2] * (1 + v * .25)); } }
function rimBulbs(s) { var i, a, l = s.lamp * (HW[2] + HW[1] * .6), x, y; if (l < .02) return; for (i = 0; i < 16; i++) { a = i * PI / 8 - s.wa + PI / 16; x = WXC + 18.5 * M.cos(a); y = WYC + 18.5 * M.sin(a); if (i & 1) glow(x, y, 5, [255, 150, 70], l * .5); dot(x, y, i & 1 ? [255, 236, 170] : [255, 170, 120], l); } }
/* a tall flat tile; falls to the right round its lower edge and lies flat, with a gap to the next */
function domino(s, i) { var a = smooth01(s.dom[i], 0, 1) * 1.571, co = M.cos(a), si = M.sin(a), px0 = DX0 + i * DGAP + 3, x, y, u, v; for (y = 53; y < 62; y++) for (x = px0 - 4; x < px0 + 9; x++) { u = (x + .5 - px0) * co + (y + .5 - 62) * si; v = (x + .5 - px0) * si - (y + .5 - 62) * co; if (u > 0 || u < -3 || v < 0 || v > 7.6) continue; mp(x, y, a < .3 && v > 3 && v < 4 && u < -1 && u > -2 ? 8 : i & 1 ? 11 : 7, u < -2 || v > 7 ? 1 : u < -1 ? .75 : .35); } }
function front(s) { var i, x, c = CUR[8]; c = mx(c, CUR[4], .42); var e = mx(CUR[8], [255, 255, 255], .3); for (x = 0; x < W; x++) { dot(x, 62, c, 1); dot(x, 63, e, 1); } for (i = ND - 1; i >= 0; i--) { domino(s, i); if (s.L.sn > .02 && s.dom[i] < .1) for (x = 0; x < 3; x++) heap(DX0 + i * DGAP + x, 54, s.L.sn * 2.6 * (1 - s.dom[i] * 10), SNC[0], SNC[1]); } if (s.gx > -20 && s.gx < 140) { x = s.gx; var hopp = M.abs(M.sin(x * .7)) * (x > DX0 && x < 122 ? .7 : 0); if (HW[2] > .2) glow(x, 55, 15, GIANT[1], HW[2] * .5); ball(0, x, 55.5 - hopp, 6.5, s.gr, GIANT[1], GIANT[2], s, HW[2] * .6); } }
/* coloured light that the low sun throws through the glass */
function spots(s) { var a = HW[1] * s.L.su + HW[0] * s.L.su * .4, i, m, x, y, h, j, k, d, c; if (a < .04) return; for (i = 0; i < NB; i++) { m = s.m[i]; if (m.md > 0 && m.md !== 2) continue; h = (52 - m.y) / 42; if (h < .05) continue; x = m.x + 6 + h * 16; y = 55 + h * 6; c = m.c1; for (j = -3; j <= 3; j++) for (k = -5; k <= 5; k++) { d = k * k / 22 + j * j / 5; if (d > 1) continue; dot(x + k + j, y + j, mx(c, [255, 255, 255], d < .25 ? .4 : 0), a * (.75 - d * .35)); } } }

/* ---- weather on the machine ---- */
var FA = [255, 255, 255], ICX = []; (function () { var i; for (i = 0; i < NCEL; i++) if ((CZ[i] === 5 || CZ[i] === 0 || CZ[i] === 6 || CZ[i] === 8) && hsh(i * 7.7) > .5) ICX.push(CX[i], CY[i] + (CZ[i] === 6 ? 5 : 3), 2 + 4 * hsh(i * 3.9)); for (i = -14; i < 15; i += 2) if (M.abs(i) > 5) ICX.push(FX + i, FY + 1 + M.ceil((14.6 - M.abs(i)) / 1.3), 2 + 3 * hsh(i * 5.1 + 80)); for (i = -7; i < 8; i++) if (i & 1 && M.abs(i + .5) > 1) ICX.push(64 + i, M.round(27 + M.sqrt(94 - i * i)), 1.6 + 4.2 * hsh(i * 3.3 + 40)); })();
function white(s) { return mx([M.min(255, 250 * (AMB[0] + KEY[0] * .45) + 24), M.min(255, 252 * (AMB[1] + KEY[1] * .45) + 24), M.min(255, 255 * (AMB[2] + KEY[2] * .45) + 24)], [255, 255, 255], .25 * HW[0]); }
/* snow lies on every rail and edge: white heaps with a blue foot; a marble presses a dark groove that slowly fills again. In sleet it is grey slush. */
var SNC = [[0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0]], ICC = [[0, 0, 0], [0, 0, 0]], GLB = [[4, 28], [75, 3], [50, 19]];
function heap(x, y, h, c, b) { for (var k = 0; k < h; k++) dot(x, y - k, k ? c : b, h - k); }
function snowTones(s) { var P = s.L, u = P.ic * (1 - P.sn), h, w = mx(mx(white(s), [255, 255, 255], .5 * HW[0] + .25 * HW[2]), [255, 232, 228], .8 * HW[1]), j; h = function (a, b, c) { return [a[0] * HW[0] + b[0] * HW[1] + c[0] * HW[2], a[1] * HW[0] + b[1] * HW[1] + c[1] * HW[2], a[2] * HW[0] + b[2] * HW[1] + c[2] * HW[2]]; };
  SNC[2] = h([182, 196, 210], [170, 162, 184], [128, 144, 186]); SNC[0] = mx(w, SNC[2], u); SNC[1] = mx(h([96, 146, 224], [138, 104, 186], [74, 98, 206]), mx(SNC[2], CUR[4], .55), u); SNC[3] = h([44, 62, 118], [70, 40, 92], [20, 24, 74]);
  ICC[0] = h([150, 212, 246], [186, 176, 226], [120, 170, 246]); ICC[1] = h([246, 253, 255], [255, 236, 232], [222, 238, 255]); }
function snowRails(s) { var P = s.L, dt = s.dt, i, j, m, h, a = M.max(P.sn, P.ic * .6), n = 1.2 * a, c = SNC[0], b = SNC[1], k; if (a < .02) { if (s.sn[0] > 0) s.sn.fill(0); return; }
  for (i = 0; i < NCEL; i++) { h = s.sn[i]; s.sn[i] = h + clamp(a - h, -dt * .2, dt * (.03 + .1 * P.fk)); }
  for (j = 0; j < s.m.length; j++) { m = s.m[j]; if (m.md) continue; for (i = 0; i < NCEL; i++) if (M.abs(CX[i] - m.x) < m.r && M.abs(CY[i] - m.y - m.r) < (CZ[i] === 6 ? 1.3 : 2.5)) s.sn[i] = M.max(0, s.sn[i] - dt * 9); }
  for (i = 0; i < NCEL; i++) heap(CX[i], CY[i] - 1, n + 1.1 * s.sn[i], c, c);
  for (i = -8; i < 9; i++) heap(64 + i, M.round(27 - M.sqrt(94 - i * i)), P.sn * (3.6 - i * i * .035), c, b);
  for (j = 0; j < 3; j++) for (i = -1; i < 3; i++) heap(GLB[j][0] + i, GLB[j][1] + (i < 0 || i > 1 ? 1 : 0), P.sn * 3, c, b);
  for (i = 0; i < 4; i++) heap(2 + i, 35, P.sn * 2.6, c, b);
  for (i = 0; i < 29; i++) { h = (i - 14) / 14.5; heap(FX - 14 + i, M.round(FY - 3.1 * M.sqrt(1 - h * h)), P.sn * (3.4 - h * h), c, b); } }
/* the front of it: groove or blue foot, the rim of the funnel, the spray of a rolling marble */
function snowFront(s) { var P = s.L, i, j, m, h, k, a = M.max(P.sn, P.ic * .6), c = SNC[0], b = SNC[1]; if (a < .02) return;
  for (i = 0; i < NCEL; i++) dot(CX[i], CY[i], mx(SNC[3], b, smooth01(s.sn[i] / a, .25, .85)), M.min(1, a * 1.4));
  for (i = 0; i < 29; i++) { h = (i - 14) / 14.5; heap(FX - 14 + i, M.round(FY + 3.1 * M.sqrt(1 - h * h)), P.sn * 2, c, b); }
  for (j = 0; j < s.m.length; j++) { m = s.m[j]; if (m.md || (m.z !== 0 && m.z !== 5)) continue; for (i = 0; i < 3; i++) if (hsh(i + M.floor(s.t * 7) * 3 + j * 11) < P.sn * .8) dot(m.x - m.r - .5 - i * .8, m.y + m.r - 1 - 2.5 * hsh(i * 7 + M.floor(s.t * 7) + j), c, .9); }
  if (s.bt < .1) for (i = 0; i < 8; i++) heap(BKX - 4 + i, BKY - 5, P.sn * 2.4 * (1 - s.bt * 10), c, b); }
function icicles(s) { var a = clamp(s.L.ic, 0, 1), i, j, n; if (a < .05) return; for (i = 0; i < ICX.length; i += 3) { if (ICX[i + 1] > 60) continue; n = ICX[i + 2] * a; for (j = 0; j < n; j++) dot(ICX[i], ICX[i + 1] + j, ICC[j > n - 1.4 ? 1 : 0], M.min(1, n - j)); } }
/* rain makes gutters of the rails; it falls from edge to edge down the whole machine */
var FALLS = [[82, 18, 21, 0], [11, 42, 48, .1], [10, 42, 48, .5], [64, 37, 52, .55], [52, 28, 52, .75], [61, 54, 60, .35], [38, 34, 37, .1], [36, 34, 37, .3], [87, 21, 33, .05], [88, 22, 35, .3], [86, 22, 32, .6]];
function gutters(s) { var P = s.L, f = P.fl, i, j, c = mx(mx(CUR[2], [96, 186, 255], .5), CUR[8], .1), hi = mx(white(s), c, .12), u, q, a, x, y; if (f < .02) return; a = M.min(1, f * 2.4);
  for (i = 0; i < NCEL; i++) { q = CZ[i] === 6 ? CX[i] * .7 - s.t * 9 : CZ[i] === 8 ? CX[i] * .6 - s.t * 10 : -CX[i] * .5 - s.t * (8 + 6 * f); u = wrap(q, 6); dot(CX[i], CY[i], u < 1.3 ? hi : c, a * (u < 1.3 ? .95 : .8)); if (f > .5) { u = wrap(q * .7 + 2, 5); dot(CX[i], CY[i] - 1, u < 1 ? hi : c, clamp(f * 2 - 1, 0, 1) * (CZ[i] === 6 ? (u < 1.6 ? .8 : 0) : .75)); } }
  for (i = 0; i < FALLS.length; i++) { q = FALLS[i]; a = clamp((f - q[3]) * 5, 0, 1); if (a < .02) continue; for (y = q[1]; y <= q[2]; y++) { u = wrap(y * .9 - s.t * 13 - (y - q[1]) * .04 + i * 2.7, 5); if (u > (f > .6 ? 3.9 : 2.6)) continue; dot(q[0] + (y - q[1] > 9 && i & 1 ? 1 : 0) * 0, y, u < 1.2 ? hi : c, a * .92); } u = wrap(s.t * 3 + i * .37, 1); if (q[2] > 32) { dot(q[0] - 1 - u * 2.4, q[2] - 2.5 * u * (1 - u) * 4 + 1, hi, a * (1 - u)); u = wrap(u + .5, 1); dot(q[0] + 1 + u * 2.4, q[2] - 2.2 * u * (1 - u) * 4 + 1, hi, a * (1 - u)); } }
  /* bow wave of a marble in a full rail */
  if (f > .25) for (i = 0; i < s.m.length; i++) { q = s.m[i]; if (q.md || q.z === 3 || q.z === 4 || q.z === 1) continue; x = q.z > 5 ? 1 : -1; for (j = 0; j < 3; j++) { u = wrap(s.t * 4 + j * .33 + i * .21, 1); dot(q.x + x * (q.r + u * 2.6), q.y + q.r - 1 - 9 * u * (1 - u) * f - j * .4, hi, (1 - u) * M.min(1, f * 1.6)); } } }
/* the table: wet boards mirror the lamps and the colours, drops make rings */
function wetTable(s) { var P = s.L, a = P.wt, x, y, i, j, u, c = CUR[1], q, hi = white(s); if (a < .02) return; for (y = 53; y < 62; y++) for (x = 0; x < W; x++) { i = (y * W + x) * 3; j = ((105 - y) * W + x + (((y * 3 + s.t * 3) & 3) === 0 && x < 126 ? 1 : 0)) * 3; q = a * (.2 + .32 * P.fl + .12 * HW[2]); bl(i, c[0], c[1], c[2], q * .4); bl(i, fb[j], fb[j + 1], fb[j + 2], q * (x < 52 ? .6 : .9)); }
  if (s.lamp > .1) for (j = 0; j < 4; j++) { x = LMP[j][0]; for (y = 53; y < 62; y++) for (i = -1; i < 2; i++) dot(x + i + M.sin(y * 2.1 + s.t * 2.4) * .8, y, [255, 214, 130], a * s.lamp * (.28 + .4 * HW[2]) * (i ? .5 : 1)); }
  if (P.ra > .05) for (i = 0; i < 26; i++) { if (i / 26 > P.ra) break; u = wrap(s.t * 1.5 + hsh(i * 3.1), 1); q = M.floor(s.t * 1.5 + hsh(i * 3.1)); x = 2 + 124 * hsh(i * 7.7 + q * 1.3); y = 54 + M.floor(8 * hsh(i * 5.3 + q * 2.1)); if (u < .25) { dot(x, y - 1, hi, .8); } else { j = 1 + u * 2.6; dot(x - j, y, hi, (1 - u) * .7); dot(x + j, y, hi, (1 - u) * .7); if (u < .7) dot(x, y + 1, hi, (1 - u) * .5); } } }
function rainFall(s) { var r = s.L.ra, n = M.round(26 + 74 * r) * (r > .02 ? 1 : 0), i, j, x, y, L, c = mx(white(s), CUR[2], .3), sl = s.L.wn * .5 * (.7 + .5 * s.gu), v; if (!n) return; n = M.min(n, M.round(260 * r)); L = 2 + M.round(3 * r); for (i = 0; i < n; i++) { v = .8 + .4 * hsh(i * 2.3); y = wrap(s.rp * v + hsh(i * 9.1) * 80, 80) - 10; x = wrap(hsh(i * 5.7 + M.floor((s.rp * v + hsh(i * 9.1) * 80) / 80) * .61) * 150 + y * sl, 150) - 10; for (j = 0; j < L; j++) dot(x - j * sl, y - j, c, (.42 + .36 * hsh(i * 3.7)) * (x < 62 && y < 18 ? .7 : 1)); } }
function flakes(s) { var P = s.L, n = M.round(115 * P.fk + 110 * P.sl), i, x, y, v, c = mx(white(s), [255, 255, 255], .5), sl = P.sl > P.fk ? 1 : 0, j; for (i = 0; i < n; i++) { v = (sl ? 3.6 : 1) * (.7 + .6 * hsh(i * 2.9)); y = wrap(s.fp * v + hsh(i * 9.7) * 70, 70) - 4; x = wrap(hsh(i * 4.3) * 140 + s.dr * .6 + (sl ? y * .25 : 2.4 * M.sin(y * .12 + i)), 140) - 6; dot(x, y, c, sl ? .75 : .95); if (sl && i % 3) dot(x - .3, y - 1, c, .5); else if (!sl && i % 5 === 0) dot(x + 1, y, c, .8); } }
/* hailstones: they fall, bounce, and those that land on a rail roll along with the marbles for a while */
function hail(s, dt) { var a = s.L.hl, i, h, c = [255, 255, 255], d = mx([170, 190, 225], CUR[4], .3), j, y, fl; for (i = 0; i < 60; i++) { h = s.hs[i];
    if (h.md === 0) { h.t -= dt; if (h.t < 0 && a > (i + 1) / 64) { h.md = 1; h.t = 0; h.n = (h.n + 31) % 997; h.x = 4 + 122 * hsh(h.n * 3.71); h.y = -3 - 6 * hsh(h.n * 1.9); h.vx = 3; h.vy = 48; h.l = i & 1 ? 54 + 7 * hsh(h.n * 5.3) : 99; h.q = 0; } continue; }
    if (h.md === 1 || h.md === 2) { h.vy += 90 * dt; y = h.y; h.x += h.vx * dt; h.y += h.vy * dt; fl = h.l; if (fl > 90) { for (j = 0; j < NCEL; j++) if (M.abs(CX[j] - h.x) < .8 && y <= CY[j] && h.y >= CY[j]) { if (h.q > 0) { h.md = 3; h.u = CT[j]; h.z = CZ[j] > 5 ? 1 : -1; h.t = 2.4; } else { h.q = 1; h.y = CY[j]; h.vy = -26; h.vx = (hsh(h.n * 2.3) - .5) * 5; } break; } if (h.y > 56) { h.l = 56 + 5 * hsh(h.n * 2.1); } }
      if (h.y >= h.l) { h.y = h.l; if (++h.q > 3) { h.md = 4; h.t = 1 + 1.6 * hsh(h.n); } else { h.vy = -40 / (h.q + .6); h.vx = (hsh(h.n * 7.7 + h.q) - .5) * 22; } } }
    else if (h.md === 3) { h.t -= dt; h.x += h.z * 13 * dt; for (j = 0; j < NCEL; j++) if (M.abs(CX[j] - h.x) < .8 && M.abs(CY[j] - h.y) < 3) { h.y = CY[j]; break; } if (j === NCEL || h.t < 0) { h.md = 2; h.l = 55 + 6 * hsh(h.n * 2.1); h.vy = 1e-9; h.vx = h.z * 9; h.q = 1; } }
    else { h.t -= dt; if (h.t < 0) { h.md = 0; h.t = .3 * hsh(h.n); } }
    if (h.md) { if (h.md === 4 && h.t < .8) dot(h.x, h.y, c, h.t / .8); else { dot(h.x, h.y, d, 1); dot(h.x + 1, h.y, d, 1); dot(h.x, h.y - 1, c, 1); dot(h.x + 1, h.y - 1, c, 1); } } } }
function hailLie(s) { var a = clamp(s.L.hl * 1.2, 0, 1), i, x, y, c = white(s), d = mx(c, CUR[4], .4); if (a < .05) return; for (i = 0; i < 74; i++) { if (hsh(i * 1.7) > a) continue; x = i < 26 ? 1 + M.floor(50 * hsh(i * 3.3)) : 50 + M.floor(77 * hsh(i * 3.3)); y = 53 + M.floor(8 * hsh(i * 7.1)); dot(x, y, c, 1); dot(x + 1, y, c, 1); dot(x, y + 1, d, .8); dot(x + 1, y + 1, d, .8); } }
/* leaves: gusts drive them along the tracks and over the boards */
var LFC = ['f8c030', 'f07038', 'a0d048', 'f4e070', 'e04858'].map(hx);
function leaves(s, back) { var w = smooth01(s.L.wn, .3, .9), i, x, y, c, f, n = 20, u, e, q; if (w < .02) return; for (i = 0; i < n; i++) { if ((i + 1) / n > w * 1.05) break; q = s.dr * (4.4 + 1.6 * hsh(i * 3.1)) + hsh(i * 9.3) * 190; x = wrap(q, 190) - 20; e = i % 4; if ((e > 0) !== back) continue; if (e === 0) y = 59 - M.abs(M.sin(x * .16 + i)) * 4; else if (e === 1) y = 34 + (x > 8 && x < 36 ? 0 : 3 * M.sin(x * .1)) + 1.5 * M.sin(x * .3 + i); else if (e === 2) y = 44 + 4 * M.sin(x * .07 + i * 2); else y = 12 + 7 * M.sin(x * .05 + i) + x * .04; c = LFC[i % 5]; c = [M.min(255, c[0] * (AMB[0] + KEY[0] * .6)), M.min(255, c[1] * (AMB[1] + KEY[1] * .6)), M.min(255, c[2] * (AMB[2] + KEY[2] * .6))]; f = wrap(M.floor(x / 5 + i), 3); dot(x, y, c, 1); if (f === 0) { dot(x + 1, y, c, 1); dot(x + 1, y - 1, c, 1); dot(x + 2, y - 1, mx(c, [60, 30, 30], .25), 1); } else if (f === 1) { dot(x + 1, y, c, 1); dot(x + 2, y, mx(c, [255, 255, 255], .3), 1); dot(x - 1, y, c, 1); } else { dot(x, y - 1, mx(c, [255, 255, 255], .25), 1); dot(x + 1, y + 1, c, 1); dot(x + 1, y, c, 1); } } }
/* fog: the garden goes first; slow banks pass in front of the machine; dew hangs on the rails and drops */
function fogBack(s) { var a = s.L.fg, x, y, i, c = CUR[1], v, q; if (a < .02) return; for (y = 26; y < 53; y++) { q = M.min(1, a * (y < 42 ? 1 : 1 - (y - 42) * .03)) * .97; for (x = 0; x < W; x++) { v = q * (.86 + .14 * nz(x - s.t * 1.6, y * 2)); i = (y * W + x) * 3; bl(i, c[0], c[1], c[2], v > .98 ? .98 : v); } } }
function fogFront(s) { var a = s.L.fg, x, y, i, c = mx(CUR[1], CUR[3], .4), v; if (a < .02) return; for (y = 14; y < H; y++) for (x = 0; x < W; x++) { v = nz(x * .5 - s.t * 2.1, y * .8 + 12) * 1.25 - .28 + (y - 34) * .003; if (v <= 0) continue; v = M.min(.62, v * .8) * a; i = (y * W + x) * 3; bl(i, c[0], c[1], c[2], v); } }
function dew(s) { var a = clamp(s.L.fg * 1.3 - .3 + s.L.ra * .5, 0, 1), i, u, x, y, c = mx(white(s), [255, 255, 255], .5); if (a < .05) return; for (i = 0; i < NCEL; i += 4) { x = CX[i]; y = CY[i] + (CZ[i] === 6 ? 5 : 3); u = wrap(s.t * .16 + hsh(i * 3.3), 1); if (u < .8) { if (u > .15) dot(x, y, c, a * M.min(1, (u - .15) * 4)); } else { u = (u - .8) * 5; dot(x, y + u * u * 16, c, a * (y + u * u * 16 < 60 ? 1 : 0)); } } }
function star(s) { var u = wrap(s.t + 8, 23), a = HW[2] * clamp(1 - s.L.oc - s.L.ms - s.L.fg - s.L.wi, 0, 1), i; if (u > 1.1 || a < .3) return; for (i = 0; i < 7; i++) dot(18 + u * 34 - i * 1.4, 4 + u * 11 - i * .45, [230, 240, 255], a * (1 - i / 7) * M.sin(u / 1.1 * PI)); }
/* the machine sways in the storm and trembles under the giant: moved by parts of a pixel, so that it never jumps */
function rock(s) { var a = s.L.ms * (.55 + .8 * s.gu); return 1.05 * M.sin(s.t * 2.1) * a + .2 * M.sin(s.t * 12) * s.shk * (1 - s.L.ms); }
var BGC = new Uint8Array(N * 3), RWD = new Float32Array(W * 3 + 12);
function sway(v) { var n = M.floor(v), f = v - n, y, x, i, a = 6 - n * 3, d; for (y = 0; y < 60; y++) { i = y * W * 3; d = 0; for (x = 0; x < W * 3; x++) { RWD[x + 6] = fb[i + x] - BGC[i + x]; if (RWD[x + 6]) d = 1; } if (!d) continue; for (x = 0; x < W * 3; x++) { d = BGC[i + x] + (1 - f) * (RWD[x + a] || 0) + f * (RWD[x + a - 3] || 0); fb[i + x] = d < 0 ? 0 : d > 255 ? 255 : d; } } }

W3.add({ id: 'marblerun', name: 'Marble Run', how: 'A big colourful marble run on a garden table: glass marbles race from a great wheel through loop, funnel and xylophone, and the weather plays along', ev: [],
  draw: function (c, o) {
    var k = wk(c, o), s = state(k, c, o), P = s.L, i, m; OX = 0; var sf = s.sfr || (s.sfr = STORMF.make({ id: 'marblerun', x0: 0, x1: 128, y1: 42, top: 1, base: 23, ground: 36, free: [6, 62], light: 1, from: -1, size: 'medium', designs: 'AB' })); STORMF.step(sf, P.th, s.t); s.fa = Math.max(1e-9, sf.flash); if (s.fa > .12 && !(s.fr < 1.3)) { s.fr = 1e-9; s.fk = 1e-9; } if (s.fr < 1.3) { s.fr += s.dt * 1.5; s.fk = M.max(s.fk - s.dt * .5, M.min(s.fa * 1.6, .95)); } lights(s); snowTones(s);
    if (typeof WFLOOR === 'number') WFLOOR = .5 * HW[0] + .36 * HW[1] + .22 * HW[2];
    skyFill(); heavens(s); star(s); if (P.cu > .01) cumuli(s); if (P.wi > .01) wisps(s); if (P.oc > .01) overcast2(s); if (P.ms > .01) stormMass(s); if (s.sfr.on) STORMF.draw(s.sfr, fb, 128, 64, HW, [CUR[0], CUR[1], CUR[2]], null, null); if (s.bow > 0) rainbow(s);
    land(s); border(s); fogBack(s); table(s); castShadow(s); spots(s); hailLie(s);
    leaves(s, true); var sw = rock(s); if (M.abs(sw) > .02) BGC.set(fb); wheel(s); cups(s, 0); for (i = 0; i < s.m.length; i++) if (s.m[i].md === 2) mar(s, s.m[i]); cups(s, 1);
    funnel(s, 0); frame(s); bars(s); seesaw(s); lampBalls(s); icicles(s); snowRails(s);
    for (i = 0; i < s.m.length; i++) if (s.m[i].md === 7) mar(s, s.m[i]);
    for (i = 0; i < s.m.length; i++) { m = s.m[i]; if (m.md !== 2 && m.md < 4) mar(s, m); } funnel(s, 1); lips(s);
    for (i = 0; i < s.m.length; i++) { m = s.m[i]; if (m.md > 3 && m.md < 7) mar(s, m); } pailDraw(s); snowFront(s); sheen(s); gutters(s); dew(s); if (M.abs(sw) > .02) sway(sw);
    wetTable(s); front(s); if (P.pt > .01) cloudShade(s); OX = M.round(sw); rimBulbs(s); OX = 0; lampLight(s); fogFront(s); leaves(s, false); hail(s, s.dt); if (P.ra > .01) rainFall(s); if (P.fk + P.sl > .01) flakes(s);
  } });
