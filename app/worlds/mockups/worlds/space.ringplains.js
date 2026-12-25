/* Ring Plains: a moon of pale ice close beneath a colossal ringed giant. Nobody lives here.
   The giant stands on the horizon and fills a third of the sky, its bands flow; the near half of its ring is a broad bright arch over the whole picture. Small moons run
   along the ring and drop their shadows on the bands. Below: a plain of ice plates with steaming cracks, a frozen methane river that holds the ring, a wind-carved
   ice arch close by on the left (the evening sun sets inside it), a second one farther off on the right, crystals. Every fifteen seconds an ice geyser shoots up
   behind the river and falls as glitter. One small automatic rover works along the river and shelters under the far arch. */
var HZ = 45, PX = 86, PY = 43, PR = 39, TI = -0.1, SQ = 0.3, RIN = 47, ROU = 91, SUX = 25, GEX = 69, GEY = 48, GPER = 15;
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
/* sky top, middle, low | ground light, ground dark | cloud light, cloud dark ; day / dusk / night */
var PAL = [
  ['1f9db4 5cc6bc ffe0ac e8b0cc a26cac ffffff c8d8e8', '0c4458 3c9484 ffd070 f0a878 643c70 ffd890 4c6878', '0c1650 1c3c84 4474ac 6c84c8 34448c 7088c0 283c78'],
  ['2c8cd0 80c8e4 fff0d0 f0bcd4 ac7cbc ffffff bcc4ec', '1c3468 6888a0 ffb878 e89c84 5c4078 ffc088 584c78', '101c50 28407c 5078a0 6478b8 303c80 a0b0d8 34447c'],
  ['4ca4b4 b4cc9c ffd888 f8c88c cc8878 fff0c8 e0b898', '6c3c40 cc7848 ffd878 f8ac58 84404c ffd088 94504c', '241c4c 4c4078 94789c 9084ac 48407c a894b4 443c70'],
  ['a4a0c0 c8b8c8 f4dccc dcacb4 ac7c98 dcd0d8 b4a8c0', '343850 6c6c80 ffd894 b8948c 544864 b09c94 484c64', '1c2444 34406c 5c6c94 6474a0 343c70 5c6c98 2c3860'],
  ['acb8cc c8ccd8 ece8ea ccc0d8 a898c0 e4e4ec b8bcd0', '5c6c78 a8a490 f4dca4 ccac90 746478 f0dcb0 8c8c88', '20305c 40588c 7090b4 7894bc 44588c 88a4c8 3c5084'],
  ['2878a4 54acbc a8e4d4 8c88cc 5c58a8 74bccc 3c8cb0', '143c58 387484 a4c094 8c8c98 443c6c 58909c 204c64', '0c2048 1c4070 407894 5470a8 283c78 386890 182c58'],
  ['347480 509494 90c4b0 849cb4 5c74a0 74aeac 40808c', '0c3840 246058 78a880 6c8c84 304c60 488878 184c50', '082434 144c58 389084 4c809c 24487c 2c6c74 103440'],
  ['4ca0e4 94d4f4 f4fcff d8dcf4 98a4d4 ffffff b4d0f0', '1c4064 589cac e8f4b0 c0c49c 505c84 e4f0c0 50808c', '0c2860 2c5c9c 78acd0 809ccc 3c5498 90b8dc 2c5490'],
  ['586890 8498b4 e0e4d0 b4ccd4 7490a8 a4b4c4 647898', '2c3448 585f74 bca89c 8c8490 484860 80808c 3c4458', '182038 343c58 64708c 68748c 384060 505c7c 242c48'],
  ['8cb8e4 b8d8f4 fcf4fc ffffff c0d0f0 f0f8ff b0ccec', '2c4888 8094c8 ffd8c0 fcd8d0 7078b8 e8c8d4 6070ac', '182c68 3c5ca0 88a8d4 a8bce8 5870b8 90a8dc 3c5498'],
  ['6858a0 a074b0 f4b898 b888bc 7c5c9c d0a0c4 80609c', '341c50 74386c f08860 b8706c 4c2c58 c06c70 502c5c', '180c40 3c2468 7c5094 7864a8 3c3078 705498 2c1c54'],
  ['5c5488 7c609c f4b484 9474a8 645088 9c7c9c 504c7c', '241018 642430 f07840 a45450 481c30 9c4440 341420', '140c28 34204c 90587c 6c5088 382c5c 5c406c 201838']
].map(function (r) { return r.map(function (s) { return s.split(' ').map(function (h) { return C('#' + h).slice(); }); }); });
/* overcast, veil over the giant, sun disc in the evening, stars, haze that falls: how many */
var OV = [0, 0, 0.05, 0.8, 0.3, 0.62, 0.86, 0, 0.8, 0.42, 0, 0.3], VE = [0, 0.03, 0.12, 0.4, 0.5, 0.3, 0.55, 0.04, 0.5, 0.3, 0, 0.12], SV = [1, 0.95, 0.9, 0.12, 0.6, 0, 0, 0.9, 0, 0.55, 0.8, 0.2], STV = [1, 0.7, 0.6, 0, 0, 0, 0, 0.8, 0, 0.15, 0.9, 0.2], NP = [0, 0, 0, 0, 0, 80, 170, 60, 80, 100, 0, 40];
/* the giant's bands: deep, coral, peach, cream, rose ; by day, dusk (lit side), night (lit side) ; and when storms cover it */
var GC = ['c8605c f08c68 ffc48c fff0cc e8a0a0', 'c04850 f0704c ffb060 ffe098 d8687c', 'c47c70 f0a47c ffd09c fff4d8 d8a4b0', '46347c 5c4694 7a5cac 9a7cc4 52408a'].map(function (s) { return s.split(' ').map(function (h) { return C('#' + h).slice(); }); });
var RC = ['f8dcb8 fff6e0 ffe8c4 d8b0a8', 'ffb878 ffe4b0 ffcc90 c07c84', 'd8c4c8 fffaf0 f4e0d0 8c84b4'].map(function (s) { return s.split(' ').map(function (h) { return C('#' + h).slice(); }); }), RA = [0.72, 0.97, 0.94, 0.5];
var WHITE = [255, 255, 255], ZERO = [0, 0, 0];
function rgb3() { return [1e-7, 1e-7, 1e-7]; }
function mx(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
function hx(s) { return C('#' + s); }
function put(F, i, r, g, b) { F[i] = r > 255 ? 255 : r < 0 ? 0 : r; F[i + 1] = g > 255 ? 255 : g < 0 ? 0 : g; F[i + 2] = b > 255 ? 255 : b < 0 ? 0 : b; }
function bl(x, y, c, a) { x = MT.floor(x); y = MT.floor(y); if (x < 0 || y < 0 || x >= W || y >= H) return; if (a > 1) a = 1; var i = (y * W + x) * 3, F = fb; F[i] += (c[0] - F[i]) * a; F[i + 1] += (c[1] - F[i + 1]) * a; F[i + 2] += (c[2] - F[i + 2]) * a; }

/* ---------- things that never change: worked out once ---------- */
var CT = MT.cos(TI), ST = MT.sin(TI), CI = MT.sqrt(1 - SQ * SQ), UU = [CT, ST, 0], VV = [ST * SQ, -CT * SQ, CI], NN = [ST * CI, -CT * CI, -SQ];
/* ring point seen at a place of the picture */
function ringXZ(x, y, o) { var dx = x - PX, dy = y - PY; o[0] = dx * CT + dy * ST; o[1] = (dx * ST - dy * CT) / SQ; }
function buildSky(S) {
  var x, y, i, o = [0, 0], n = 0, d, dx, dy, nz, a, r, f, b, L = [], n1 = tile(3, 8, 5), v, seq = [1, 2, 1, 0, 1, 3, 2, 3, 4, 1, 2, 3, 2, 0, 1, 2, 4, 3, 2, 1, 0, 2];
  /* bands with waves on their edges, one long oval storm */
  S.tx = new Uint8Array(256 * 64); for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { v = (y + (n1[y * 256 + x] - 0.5) * 7) / 64; i = seq[clamp(MT.floor(v * 22), 0, 21)]; [[60, 15, 17, 4], [170, 41, 22, 5]].forEach(function (s) { var a = (x - s[0]) / s[2], b = (y - s[1]) / s[3], q = a * a + b * b; if (q < 1.25) i = q < 0.4 ? 3 : q < 0.8 ? 1 : 0; }); S.tx[y * 256 + x] = i; }
  for (y = 0; y < HZ + 1; y++) for (x = 0; x < W; x++) { dx = (x - PX) / PR; dy = (y - PY) / PR; d = MT.sqrt(dx * dx + dy * dy); a = clamp((1 - d) * PR + 0.5, 0, 1); if (a <= 0) continue; if (d > 0.998) { dx *= 0.998 / d; dy *= 0.998 / d; } nz = MT.sqrt(1 - dx * dx - dy * dy); v = dx * NN[0] + dy * NN[1] + nz * NN[2]; L.push([y * W + x, dx, dy, nz, a, clamp(MT.floor((MT.asin(clamp(v, -1, 1)) / PI + 0.5) * 64), 0, 63) << 8, MT.floor((MT.atan2(dx * UU[0] + dy * UU[1], dx * VV[0] + dy * VV[1] + nz * VV[2]) / TAU + 1) * 256)]); }
  n = L.length; S.gn = n; S.gi = new Int32Array(n); S.gx = new Float32Array(n * 3); S.ga = new Float32Array(n); S.gt = new Int32Array(n); S.gl = new Int32Array(n); S.gs = new Uint8Array(n); L.forEach(function (q, k) { S.gi[k] = q[0]; S.gx[k * 3] = q[1]; S.gx[k * 3 + 1] = q[2]; S.gx[k * 3 + 2] = q[3]; S.ga[k] = q[4]; S.gt[k] = q[5]; S.gl[k] = q[6]; });
  L = []; for (y = 0; y < HZ + 1; y++) for (x = 0; x < W; x++) { ringXZ(x, y, o); r = MT.sqrt(o[0] * o[0] + o[1] * o[1]); a = clamp(MT.min(r - RIN, ROU - r) * 0.3 + 0.5, 0, 1); dx = x - PX; dy = y - PY; if (a <= 0 || o[1] < 0 && dx * dx + dy * dy < PR * PR) continue; f = (r - RIN) / (ROU - RIN); if (f > 0.5 && f < 0.6) continue; if (f > 0.5 && f < 0.63 || f < 0.5 && f > 0.47) a *= 0.7;
    b = f < 0.14 ? 3 : f < 0.24 ? 0 : f < 0.4 ? 1 : f < 0.5 ? 2 : f < 0.72 ? 2 : f < 0.86 ? 1 : f < 0.93 ? 0 : 3; L.push([y * W + x, b, a, (MT.floor(MT.atan2(o[1], o[0]) / TAU * 512) + 1024) & 511, (MT.floor(f * 26) & 63) << 8, o[0], o[1]]); }
  n = L.length; S.rn = n; S.ri = new Int32Array(n); S.rb = new Uint8Array(n); S.ra = new Float32Array(n); S.rt = new Int32Array(n); S.rf = new Int32Array(n); S.rx = new Float32Array(n); S.rz = new Float32Array(n); S.rs = new Float32Array(n); L.forEach(function (q, k) { S.ri[k] = q[0]; S.rb[k] = q[1]; S.ra[k] = q[2]; S.rt[k] = q[3]; S.rf[k] = q[4]; S.rx[k] = q[5]; S.rz[k] = q[6]; });
}
/* where the sun stands: light and shade on the giant, the ring's shadow on it, and the giant's shadow on the ring */
function relight(S, L) {
  var i, n = S.gn, G = S.gx, a = L[0], b = L[1], c = L[2], x, y, z, v, t, hx1, hy1, hz1, r, ln = a * NN[0] + b * NN[1] + c * NN[2], R0 = RIN / PR, R1 = ROU / PR, q, A = S.gs, X, Y, Z, d;
  for (i = 0; i < n; i++) { x = G[i * 3]; y = G[i * 3 + 1]; z = G[i * 3 + 2]; v = x * a + y * b + z * c; q = clamp(v * 2.3 + 0.22, 0, 1); t = -(x * NN[0] + y * NN[1] + z * NN[2]) / ln; if (t > 0 && v > 0) { hx1 = x + a * t; hy1 = y + b * t; hz1 = z + c * t; r = (MT.sqrt(hx1 * hx1 + hy1 * hy1 + hz1 * hz1) - R0) / (R1 - R0); if (r > 0.08 && r < 1 && !(r > 0.5 && r < 0.6)) q *= 0.52; } A[i] = MT.round(q * 6); }
  for (i = 0, n = S.rn; i < n; i++) { X = S.rx[i] * UU[0] + S.rz[i] * VV[0]; Y = S.rx[i] * UU[1] + S.rz[i] * VV[1]; Z = S.rz[i] * VV[2]; v = X * a + Y * b + Z * c; if (v >= 0) { S.rs[i] = 1; continue; } d = MT.sqrt(X * X + Y * Y + Z * Z - v * v); S.rs[i] = clamp((d - PR) / 5 + 0.5, 0, 1); }
}
/* far crystal ridges: [x, top y, slope left, slope right] ; second row paler and farther */
var PK = [[[-2, 34, 1, 0.8], [5, 39, 0.9, 0.55], [44, 40, 0.5, 0.8], [51, 37.5, 0.7, 1.1], [57, 41, 0.6, 0.9], [92, 41.5, 0.35, 0.8], [98, 39.5, 0.8, 0.7], [119, 36, 0.7, 1], [127, 32, 1.1, 1]], [[14, 41.5, 0.22, 0.3], [35, 41, 0.3, 0.25], [66, 42, 0.25, 0.35], [78, 43, 0.2, 0.2], [106, 41, 0.3, 0.25]]];
function buildLand(S) {
  var x, y, i, k, u, v, z, wx1, best, sec, d, q, jx, jy, gx, gy, id;
  S.rd = new Uint8Array(W * H); for (k = 1; k >= 0; k--) for (x = 0; x < W; x++) { best = 99; id = 0; PK[k].forEach(function (p) { var t = p[1] + MT.abs(x - p[0]) * (x < p[0] ? p[2] : p[3]); if (t < best) { best = t; id = x < p[0] - 0.4 ? 1 : 2; } }); for (y = MT.max(0, MT.round(best)); y < HZ + 1; y++) S.rd[y * W + x] = (k ? 3 : 0) + (y === MT.round(best) && best < 44 ? 3 : id) + (k ? 1 : 0); }
  /* 1 lit, 2 dark, 3 crest ; 5 6 7 the same, paler */
  /* plates of ice in perspective: tone, crack, lit lip */
  S.pt = new Uint8Array(W * H); S.cr = new Uint8Array(W * H); S.so = new Float32Array(W * H); S.hp = new Float32Array(W * H); S.dn = new Float32Array(W * H); var ids = new Int32Array(W * H);
  for (y = HZ; y < H; y++) for (x = 0; x < W; x++) { z = 210 / (y - 37.5); wx1 = (x - 70) * z / 12 + 90; u = wx1 / 23; v = MT.log(y - 39.5) * 1.75; u += v * 0.45; best = 99; id = 0;
    for (gy = MT.floor(v) - 1; gy <= MT.floor(v) + 1; gy++) for (gx = MT.floor(u) - 1; gx <= MT.floor(u) + 1; gx++) { jx = gx + 0.15 + 0.7 * hsh(gx * 3.1 + gy * 17.3); jy = gy + 0.2 + 0.6 * hsh(gx * 7.7 + gy * 5.9 + 2); d = MT.abs(u - jx) * 0.75 + MT.sqrt((u - jx) * (u - jx) + (v - jy) * (v - jy)); if (d < best) { best = d; id = gx * 31 + gy * 57 + 9999; } }
    i = y * W + x; ids[i] = id; S.pt[i] = MT.floor(hsh(id * 1.31) * 3);
    u = x < 52 ? 0 : 1; S.so[i] = S.g1[(((y * 3) & 63) << 8) + ((x + 20) & 255)] * 0.8 + S.nz[((y * 3) & 63) * 256 + x] * 0.2;
    /* where balls of ice gather: at the feet of arches and crystals, and in the lee of plates */
    q = 9; [[12, 60, 15], [36, 61, 13], [54, 53, 9], [97, 52, 8], [116, 53, 9], [112, 61, 12], [24, 50, 14], [80, 49, 12]].forEach(function (p) { d = MT.sqrt((x - p[0]) * (x - p[0]) + (y - p[1]) * (y - p[1]) * 9) / p[2]; if (d < q) q = d; }); S.dn[i] = MT.sin(x * 0.085 + y * 0.42 + 0.6 * MT.sin(x * 0.05)) + 0.5 * MT.sin(x * 0.19 - y * 0.3 + 2) + (S.so[i] - 0.5) * 0.8; S.hp[i] = clamp(q * 0.62 + (S.nz[((y * 7) & 63) * 256 + ((x * 3) & 255)] - 0.5) * 0.35, 0, 1.4); }
  for (y = HZ + 1; y < H; y++) for (x = 1; x < W; x++) { i = y * W + x; if (y < 49) continue; if (ids[i] !== ids[i - W] || ids[i] !== ids[i - 1] && ids[i - 1] === ids[i - 1 - W]) S.cr[i] = 1; else if (S.cr[i - W] === 1 && y > 50) S.cr[i] = 2; }
}
/* the river: middle and half width of a row; fl lets it rise */
function rivC(y) { var u = y - HZ; return 84 - 11 * smooth01(u, 0, 7) + 6 * smooth01(u, 6, 18) + 0.8 * MT.sin(y * 1.3); }
function rivW(y, fl) { var u = y - HZ; return (0.8 + 0.7 * u + 0.055 * u * u) * (1 + 0.6 * fl) + fl * 2 * MT.min(1, u / 4); }
/* carved ice arches: tubes along a path [x, y, half width], lit as round bodies with grooves the wind has cut along them */
var ARN = [[-2, 72, 14], [0, 60, 10], [1, 48, 7.6], [6, 37, 6.6], [16, 28.5, 5.4], [28, 26, 4.4], [38, 31, 4.4], [43.5, 42, 4.6], [45, 54, 6.2], [46, 70, 10.5]], ARM = [[95.5, 62, 5], [96, 54, 3.8], [97, 46, 2.9], [100, 38, 2.6], [107, 34, 2.4], [114, 38, 2.5], [117, 46, 2.9], [118, 54, 3.6], [118.5, 62, 5]];
/* crystals: foot x, foot y, lean, height, half width, colour */
var CRY = [[113.5, 60, -0.34, 13, 2, 1], [126, 62, 0.16, 30, 4, 1], [119, 64, -0.12, 25, 3.8, 0], [124, 66, 0.3, 17, 3.4, 0], [114, 65, -0.42, 11, 2.6, 0], [62.5, 52, 0.34, 6, 1.5, 1], [59.5, 53, -0.12, 9, 1.9, 0]];
/* cut in flat facets like broken ice: rings of uneven corners along the path, four faces across */
function tube(P, rough, seed, step, nf) {
  var o = [], V = [], i, j, u, n = P.length, A, B, C0, D0, m, L = [], x, y, k, d, b, bk, dx, dy, r, s, tx, ty, f, an, h, len = 0;
  function cr(a, b, c, d, u) { return 0.5 * (2 * b + (c - a) * u + (2 * a - 5 * b + 4 * c - d) * u * u + (3 * b - a - 3 * c + d) * u * u * u); }
  for (i = 0; i < n - 1; i++) for (j = 0; j < 40; j++) { u = j / 40; A = P[MT.max(0, i - 1)]; B = P[i]; C0 = P[i + 1]; D0 = P[MT.min(n - 1, i + 2)]; m = o.length; o.push([cr(A[0], B[0], C0[0], D0[0], u), cr(A[1], B[1], C0[1], D0[1], u), cr(A[2], B[2], C0[2], D0[2], u), 0]); if (m) len += MT.sqrt((o[m][0] - o[m - 1][0]) * (o[m][0] - o[m - 1][0]) + (o[m][1] - o[m - 1][1]) * (o[m][1] - o[m - 1][1])); o[m][3] = len / step; }
  function wd(v, side) { var a = MT.floor(v), q = v - a; return 1 + rough * (lerp(hsh(a * 3.3 + seed + side * 7), hsh(a * 3.3 + 3.3 + seed + side * 7), q) - 0.5) * 2; }
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) { b = 99; bk = 0; for (k = 0; k < o.length; k++) { dx = x - o[k][0]; dy = y - o[k][1]; d = (dx * dx + dy * dy) / (o[k][2] * o[k][2]); if (d < b) { b = d; bk = k; } } if (b > 2.2) continue; q0(bk); }
  function q0(bk) { var a = o[MT.max(0, bk - 2)], c = o[MT.min(o.length - 1, bk + 2)], R = o[bk][2], v = o[bk][3]; tx = c[0] - a[0]; ty = c[1] - a[1]; r = MT.sqrt(tx * tx + ty * ty) || 1; tx /= r; ty /= r; dx = x - o[bk][0]; dy = y - o[bk][1]; s = (dx * ty - dy * tx) / R; d = MT.sqrt(dx * dx + dy * dy) / R; if (s < 0) d /= wd(v, 0); else d /= wd(v, 1); if (d > 1) return; s = s < 0 ? -d : d;
    m = MT.floor(v + s * 0.45 * (hsh(MT.floor(v) + seed) > 0.5 ? 1 : -1)); f = clamp(MT.floor((s * 0.5 + 0.5) * nf + (hsh(m * 1.7 + seed) - 0.5) * 0.7), 0, nf - 1); an = ((f + 0.5) / nf - 0.5) * 2.5 + (hsh(m * 5.1 + f * 3.7 + seed) - 0.5) * 0.7; h = (hsh(m * 2.9 + f * 7.3 + seed) - 0.5) * 0.7; L.push([x, y, MT.sin(an) * ty + h * tx, -MT.sin(an) * tx + h * ty, MT.cos(an), 0, 0, s]); }
  return L;
}
function crystal(q) {
  var L = [], x, y, u, v, w, s = MT.sin(q[2]), c = MT.cos(q[2]), tip = q[3] * 0.3; for (y = 0; y < H; y++) for (x = 0; x < W; x++) { u = (x - q[0]) * c + (y - q[1]) * s; v = (x - q[0]) * s - (y - q[1]) * c; if (v < 0 || v > q[3]) continue; w = q[4] * (v > q[3] - tip ? (q[3] - v) / tip : 1) + 0.25; u /= w; if (MT.abs(u) > 1) continue; w = u < -0.3 ? 0 : u < 0.36 ? 1 : 2; if (v > q[3] - tip * (0.9 + 0.5 * u)) L.push([x, y, w === 2 ? 0.55 : -0.5, -0.6, 0.55, 0, 1 + q[5], u]); else L.push([x, y, [-0.85, -0.12, 0.85][w], [-0.1, -0.2, -0.05][w], [0.5, 0.95, 0.5][w], MT.abs(u + 0.3) * q[4] < 0.45 ? 2 : 0, 1 + q[5], u]); }
  return L;
}
/* one body of solid things: lists for light by day, evening and night, for snow and for what hangs or drips below */
function solid(parts, id, clear) {
  var own = new Int32Array(W * H).fill(-1), all = [], o = {}, n, i, p, q, dx, dy, d, k, low = {}; parts.forEach(function (L) { L.forEach(function (q) { own[q[1] * W + q[0]] = all.length; all.push(q); }); }); all = all.filter(function (q, i) { return own[q[1] * W + q[0]] === i; }); own.fill(0); all.forEach(function (q) { own[q[1] * W + q[0]] = 1; });
  n = o.n = all.length; o.i = new Int32Array(n); o.d = new Float32Array(n); o.u = new Float32Array(n); o.m = new Float32Array(n); o.k = new Uint8Array(n); o.g = new Uint8Array(n); o.t = new Uint8Array(n); o.e = new Float32Array(n); o.cap = []; o.und = [];
  for (i = 0; i < n; i++) { q = all[i]; p = q[1] * W + q[0]; o.i[i] = p; o.k[i] = q[6]; o.g[i] = q[5]; o.d[i] = clamp((q[2] * -0.62 + q[3] * -0.62 + q[4] * 0.48) * 0.62 + 0.4, 0, 1); dx = SUX - q[0]; dy = 41 - q[1]; d = MT.sqrt(dx * dx + dy * dy) + 1; o.u[i] = 0.3 * clamp(0.5 + q[3] * -0.6 + q[2] * 0.35, 0, 1) + clamp((q[2] * dx / d + q[3] * dy / d) * 1.6 - 0.3 * q[4], 0, 1) * clamp(1.25 - d / 105, 0.2, 1); o.m[i] = clamp((q[2] * 0.6 + q[3] * -0.6 + q[4] * 0.45) * 0.62 + 0.34, 0, 1);
    for (k = 0; k < 7 && q[1] - k - 1 >= 0 && own[p - (k + 1) * W]; k++); o.t[i] = q[6] === 0 && q[3] > -0.12 || q[6] > 0 && k > 1 ? 9 : k; if (k === 0 && q[3] < -0.3) o.cap.push([q[0], q[1], q[6] ? 0.5 : 1]); if (q[6] === 0 && q[1] < H - 1 && !own[p + W] && q[3] > 0.2) o.und.push([q[0], q[1]]); o.e[i] = (q[0] === 0 || !own[p - 1] ? 1 : 0) + (q[0] === W - 1 || !own[p + 1] ? 2 : 0); }
  return o;
}
/* fair-weather clouds of ice vapour: flat foot, stepped crown leaning with the wind [from, to, top, foot] */
var CU = [{ w: 40, h: 11, s: [[0, 9, 8, 10], [6, 15, 5, 10], [13, 20, 3, 10], [19, 29, 0, 10], [28, 34, 2, 9], [33, 39, 6, 9]] }, { w: 26, h: 7, s: [[0, 8, 4, 6], [7, 17, 1, 6], [15, 21, 0, 5], [20, 25, 3, 5]] }, { w: 33, h: 9, s: [[0, 6, 6, 8], [5, 13, 3, 8], [12, 18, 4, 8], [17, 26, 1, 8], [25, 32, 5, 7]] }], CY = [3, 13, 17], CSP = [2.4, 1.7, 1.3];
function mkCu(q, seed) { var m = new Uint8Array(q.w * q.h), i, s, x, y, e; for (i = 0; i < q.s.length; i++) { s = q.s[i]; for (x = s[0]; x <= s[1]; x++) for (y = s[2] + (x === s[0] || x === s[1] ? 1 : 0) + (hsh(x * 0.37 + seed) > 0.72 ? 1 : 0); y <= s[3]; y++) if (x < q.w) { e = y - s[2] + (x - s[0]) * 0.22; m[y * q.w + x] = y >= q.h - 2 ? 3 : e < 3.4 ? 1 : e < 6 ? 2 : 3; } } return { w: q.w, h: q.h, m: m }; }
function build(S) {
  var i; S.star = mkStars(60, 40, 5); S.nz = tile(47, 9, 8); S.g1 = tile(58, 6, 10); S.oc = [tile(23, 2, 7), tile(71, 3, 5), tile(93, 2, 10)]; S.fn = tile(37, 7, 6);
  buildSky(S); buildLand(S); S.mid = solid([tube(ARM, 0.16, 5, 5, 2).filter(function (q) { return q[1] < 54 || q[1] === 54 && q[0] % 4 !== 1; })]); S.near = solid([tube(ARN, 0.17, 2, 8, 3)].concat(CRY.slice(0, 5).map(crystal))); S.sm = solid(CRY.slice(5).map(crystal)); S.cu = CU.map(function (q, i) { return mkCu(q, i * 9 + 4); });
  S.ht = new Float64Array(1024); for (i = 0; i < 1024; i++) S.ht[i] = hsh(i * 1.37);
}
/* ---------- painters ---------- */
function skyPx(sk) { var y, x, p = 0, r, g, b, F = fb; for (y = 0; y < HZ + 1; y++) { r = sk[y * 3]; g = sk[y * 3 + 1]; b = sk[y * 3 + 2]; for (x = 0; x < W; x++, p += 3) { F[p] = r; F[p + 1] = g; F[p + 2] = b; } } }
/* the giant: ten colours (band, plain or streaked) by seven steps of light */
function giantPx(S, lut, rot, a0) {
  var i, n = S.gn, F = fb, I = S.gi, A = S.ga, T = S.gt, L = S.gl, G = S.gs, X = S.tx, N = S.fn, r1 = rot | 0, r2 = rot * 1.7 | 0, j, p, a, t;
  for (i = 0; i < n; i++) { t = T[i]; j = L[i]; p = (X[t + ((j + r1) & 255)] * 2 + (N[t + ((j + r2) & 255)] > 0.6 ? 1 : 0)) * 21 + G[i] * 3; j = I[i] * 3; a = A[i] * a0; F[j] += (lut[p] - F[j]) * a; F[j + 1] += (lut[p + 1] - F[j + 1]) * a; F[j + 2] += (lut[p + 2] - F[j + 2]) * a; }
}
/* the ring: four tones, darker in the giant's shadow; thick and thin places run along it */
function ringPx(S, lut, off, a0) {
  var i, n = S.rn, F = fb, I = S.ri, B = S.rb, A = S.ra, T = S.rt, Q = S.rf, G = S.rs, N = S.fn, o = off | 0, p, j, a, v, s, r, g, b;
  for (i = 0; i < n; i++) { v = N[Q[i] + ((T[i] + o) & 255)]; p = B[i] * 6; s = G[i]; r = lut[p + 3] + (lut[p] - lut[p + 3]) * s; g = lut[p + 4] + (lut[p + 1] - lut[p + 4]) * s; b = lut[p + 5] + (lut[p + 2] - lut[p + 5]) * s; a = RA[B[i]] * A[i] * a0; if (v > 0.62) { v = 0.4 * s; r += (255 - r) * v; g += (255 - g) * v; b += (255 - b) * v; } else if (v < 0.36) a *= 0.72; j = I[i] * 3; F[j] += (r - F[j]) * a; F[j + 1] += (g - F[j + 1]) * a; F[j + 2] += (b - F[j + 2]) * a; }
}
function ringPos(f, an, o) { var r = RIN + (ROU - RIN) * f, X = r * MT.cos(an), Z = r * MT.sin(an); o[0] = PX + X * UU[0] + Z * VV[0]; o[1] = PY + X * UU[1] + Z * VV[1]; o[2] = Z * VV[2]; o[3] = o[0] - PX; o[4] = o[1] - PY; }
function lightAt(L, x, y, z) { var v = x * L[0] + y * L[1] + z * L[2]; if (v >= 0) return 1; return clamp((MT.sqrt(x * x + y * y + z * z - v * v) - PR) / 4 + 0.5, 0, 1); }
/* a small round body: lit side, dark side */
function ball(cx, cy, r, L, lit, dk, a, cr) {
  var x, y, dx, dy, d, v, k, c; for (y = MT.max(0, MT.floor(cy - r - 1)); y <= cy + r + 1 && y < HZ + 1; y++) for (x = MT.floor(cx - r - 1); x <= cx + r + 1; x++) { dx = (x - cx) / r; dy = (y - cy) / r; d = MT.sqrt(dx * dx + dy * dy); k = clamp((1 - d) * r + 0.5, 0, 1); if (k <= 0) continue; if (d > 0.99) { dx *= 0.99 / d; dy *= 0.99 / d; } v = dx * L[0] + dy * L[1] + MT.sqrt(1 - dx * dx - dy * dy) * L[2]; v = clamp(v * 2.4 + 0.3, 0, 1); v = MT.round(v * 4) / 4; if (cr && ((dx + 0.3) * (dx + 0.3) * 0.6 + (dy - 0.05) * (dy - 0.05) < 0.11 || (dx - 0.42) * (dx - 0.42) + (dy + 0.5) * (dy + 0.5) < 0.04)) v *= 0.72; c = mx(dk, lit, v); bl(x, y, c, k * a); }
}
/* the large moon, lit by the same sun as the giant: bright limb, soft terminator, and a dark side in dim planetshine with plains and craters of its own */
var CRT = [[-0.32, 0.12, 0.34, 0.24, 0.8], [0.36, -0.42, 0.22, 0.2, 0.84], [0.42, 0.36, 0.3, 0.17, 0.86], [-0.1, -0.62, 0.2, 0.13, 0.88]];
function bigMoon(cx, cy, r, L, lit, dk) {
  var x, y, dx, dy, d, v, k, i, q, m, c; for (y = MT.max(0, MT.floor(cy - r - 1)); y <= cy + r + 1 && y < HZ + 1; y++) for (x = MT.floor(cx - r - 1); x <= cx + r + 1; x++) { dx = (x - cx) / r; dy = (y - cy) / r; d = MT.sqrt(dx * dx + dy * dy); k = clamp((1 - d) * r + 0.5, 0, 1); if (k <= 0) continue; if (d > 0.98) { dx *= 0.98 / d; dy *= 0.98 / d; } v = clamp((dx * L[0] + dy * L[1] + MT.sqrt(1 - dx * dx - dy * dy) * L[2]) * 3.2 + 0.52, 0, 1); v = MT.round(v * 5) / 5;
    m = 1; for (i = 0; i < 4; i++) { q = CRT[i]; if ((dx - q[0]) * (dx - q[0]) / q[2] / q[2] + (dy - q[1]) * (dy - q[1]) / q[3] / q[3] < 1) m = q[4]; } c = mx(dk, lit, v); m = 1 - (1 - m) * (v > 0.7 ? 0.7 : 1); bl(x, y, [c[0] * m, c[1] * m, c[2] * m], k); }
}
/* its dot of shadow on the bands: from the body straight away from the sun */
function shadowDot(cx, cy, cz, r, L, dk, a) {
  var b = cx * L[0] + cy * L[1] + cz * L[2], q = cx * cx + cy * cy + cz * cz - PR * PR, D = b * b - q, t, x, y, z, i, j, k; if (D <= 0 || b <= 0) return; t = b - MT.sqrt(D); if (t < 0) return; x = cx - L[0] * t; y = cy - L[1] * t; z = cz - L[2] * t; if (z < 3) return; q = MT.max(0.5, z / PR); x += PX; y += PY;
  for (j = -3; j <= 3; j++) for (i = -3; i <= 3; i++) { k = clamp(r + 0.5 - MT.sqrt(i * i / (q * q) + j * j), 0, 1); if (k > 0 && y + j < HZ) bl(MT.round(x) + i, MT.round(y) + j, dk, a * k); }
}
/* smooth overcast in long uneven streaks */
function overPx(T, w0, w1, w2, lv, off, ov, lo) {
  var x, y, p = 0, j, q, a, F = fb, A = T[0], B = T[1], E = T[2]; for (y = 0; y < HZ; y++) { a = MT.min(1, ov * (y > 16 ? 1 - (y - 16) / lo : 1)); if (a < 0.01) return; for (x = 0; x < W; x++, p += 3) { j = (y << 8) + ((x + off) & 255); q = A[j] * w0 + B[j] * w1 + E[j] * w2; q = lv[q < 0.32 ? 0 : q < 0.44 ? 1 : q < 0.56 ? 2 : q < 0.7 ? 3 : 4]; F[p] += (q[0] - F[p]) * a; F[p + 1] += (q[1] - F[p + 1]) * a; F[p + 2] += (q[2] - F[p + 2]) * a; } }
}
/* the storm: one wall of dust and ice coming from the left, its torn edge rising to the right */
function wallPx(T, S1, N, c, up, off, gl, ga) {
  var x, y, e, j, q, F = fb, i, t, a; for (x = 0; x < W; x++) { q = x - off; e = 35 - 27 * smooth01(x, 26, 122) + (T[(23 << 8) + (q & 255)] - 0.5) * 9 + 2.4 * hsh((q >> 3) & 63) + 1.5 * hsh((q >> 1) & 127) - 50 * (1 - smooth01(up * 1.7 - x * 0.0055, 0, 1)); if (e > 40) e = 40;
    for (y = 0; y < e; y++) { a = e - y < 1 ? e - y : 1; j = ((y * 2 & 63) << 8) + ((q + y * 3) & 255); q = S1[j] * 0.75 + N[((y * 3 + 9) & 63) * 256 + ((q + y * 2) & 255)] * 0.25 + (e - y - 14) * 0.004; t = e - y < 1.7 ? 4 : e - y < 4.5 ? 3 : q < 0.38 ? 0 : q < 0.52 ? 1 : 2; q = c[t]; i = (y * W + x) * 3; F[i] += (q[0] - F[i]) * a; F[i + 1] += (q[1] - F[i + 1]) * a; F[i + 2] += (q[2] - F[i + 2]) * a; q = x - off; } }
}
/* curtains of charged light: a bright foot, rays above it, green below and rose above */
function auroraPx(S, al, x0) {
  var k, x, y, b, h, a, u, n, F = fb, i, T = S.fn, t = S.clk, r, g, l; for (k = 0; k < 3; k++) for (x = x0; x < W; x++) { b = [29, 22, 15][k] + 4 * MT.sin(x * 0.055 + t * 0.23 + k * 2.1) + 2 * MT.sin(x * 0.13 - t * 0.31 + k); n = T[((k * 17 + 5) << 8) + ((x * 3 + (t * 5 | 0) + k * 60) & 255)]; h = 9 + 13 * n; a = al * (0.25 + 0.95 * n) * MT.min(1, (x - x0) / 14); if (a < 0.03) continue;
    for (y = MT.max(0, MT.ceil(b - h)); y <= b + 1; y++) { u = (b - y) / h; n = (u < 0 ? 0.5 : (1 - u) * (1 - u * 0.4)) * a; i = (y * W + x) * 3; r = 70 + 150 * u; g = 255 - 170 * u; l = 170 + 50 * u; F[i] += (r - F[i]) * n * 0.7; F[i + 1] += (g - F[i + 1]) * n * 0.7; F[i + 2] += (l - F[i + 2]) * n * 0.7; } }
}
function cloudPx(q, x0, y0, c) { var x, y, m, i, X; x0 = MT.round(x0); for (y = 0; y < q.h; y++) for (x = 0; x < q.w; x++) { m = q.m[y * q.w + x]; X = x0 + x; if (!m || X < 0 || X >= W) continue; i = ((y0 + y) * W + X) * 3; m = c[m]; fb[i] = m[0]; fb[i + 1] = m[1]; fb[i + 2] = m[2]; } }
function ridgePx(S, c) { var i, m, q, F = fb; for (i = 31 * W; i < (HZ + 1) * W; i++) { m = S.rd[i]; if (!m) continue; q = c[m]; F[i * 3] = q[0]; F[i * 3 + 1] = q[1]; F[i * 3 + 2] = q[2]; } }
/* mist in long torn layers; al[y] is its strength per row */
function mistPx(T, col, al, y0, y1, off) { var x, y, i, a, n, F = fb, c0 = col[0], c1 = col[1], c2 = col[2]; for (y = y0; y < y1; y++) { if (al[y] < 0.01) continue; for (x = 0; x < W; x++) { n = T[(((y * 2) & 63) << 8) + ((x + off + y) & 255)]; a = al[y] * (n > 0.6 ? 1.12 : n > 0.4 ? 0.9 : 0.62); if (a > 1) a = 1; i = (y * W + x) * 3; F[i] += (c0 - F[i]) * a; F[i + 1] += (c1 - F[i + 1]) * a; F[i + 2] += (c2 - F[i + 2]) * a; } } }
/* the plain: plates, cracks (dry, steaming or running), what lies on them, shadow bands of the ring, the evening's path of light */
function plainRow(S, c, y) {
  var x, i, p, q, F = fb, PT = S.pt, CR = S.cr, SO = S.so, HT = S.ht, sn = c.snow, sl = c.slu, hc = c.hail, bd = c.band, ro = c.roll, G = c.g, r, g, b, a, l = S.rl[y], h = S.rr[y], k = clamp((y - HZ) / 15, 0, 1), f = c.far, run = c.run, cg = c.cg, lp = c.path, sx, w;
  sx = SUX + (y - 41) * 0.35; w = 3 + (y - HZ) * 0.75; k = (1 - k) * (1 - k) * 0.55;
  for (x = 0; x < W; x++) {
    if (x > l && x < h) continue; p = y * W + x; i = p * 3; q = G[PT[p]]; r = q[0]; g = q[1]; b = q[2]; a = CR[p];
    if (a === 1) { q = c.ck; if (run > 0.02) { a = S.nz[(((y * 3) & 63) << 8) + ((x * 2 - ro) & 255)]; a = run * (a > 0.6 ? 1 : 0.72); r = q[0] + (c.rn[0] - q[0]) * a; g = q[1] + (c.rn[1] - q[1]) * a; b = q[2] + (c.rn[2] - q[2]) * a; } else { r = q[0]; g = q[1]; b = q[2]; } if (cg > 0.01) { a = cg * (0.7 + 0.3 * MT.sin(x * 0.13 - S.clk * 0.9)); r += (96 - r) * a; g += (236 - g) * a; b += (232 - b) * a; } } else if (a === 2) { q = c.lip; r = q[0]; g = q[1]; b = q[2]; }
    r += (f[0] - r) * k; g += (f[1] - g) * k; b += (f[2] - b) * k; a = SO[p];
    if (sl > 0.02 && (q = (S.dn[p] + 1.6) * 0.31) < sl * 0.45) { q = q < sl * 0.36 ? c.s1 : c.s2; r = q[0]; g = q[1]; b = q[2]; }
    if (hc > 0.02 && (S.hp[p] < hc * 0.52 || HT[(x * 29 + y * 131) & 1023] < hc * 0.07)) { q = HT[(x * 13 + y * 77) & 1023] > 0.3 ? c.wh : c.hs; r = q[0]; g = q[1]; b = q[2]; }
    if (sn > 0.01 && a < sn * 1.25 - 0.1) { q = S.dn[p]; q = q > 0.75 ? c.w2 : q > 0.1 ? c.w3 : c.w1; r = q[0]; g = q[1]; b = q[2]; }
    if (bd > 0.01) { a = 1 - 0.36 * bd * band(S, x, y); r *= a; g *= a; b *= 1 - (1 - a) * 0.55; }
    if (lp > 0.01) { a = 1 - MT.abs(x - sx) / w; if (a > 0) { a *= lp; r += (c.sun[0] - r) * a; g += (c.sun[1] - g) * a; b += (c.sun[2] - b) * a; } a = (x - 34 - (y - 46) * 0.9) / 5; if (x < sx) a = (sx - 12 - (y - HZ) * 0.5 - x) / 5; if (a > 0 && y > 47) { a = MT.min(1, a) * lp * 0.3 * (x < 62 + (y - 46) * 1.4 ? 1 : 0.35); r *= 1 - a; g *= 1 - a; b *= 1 - a * 0.7; } }
    if (y >= 50 && y < 55 && sn > 0.3 && S.trk[x] > 0.05 && (y === 51 || y === 53)) { a = S.trk[x] * 0.4 * sn; r += (c.w2[0] * 0.8 - r) * a; g += (c.w2[1] * 0.8 - g) * a; b += (c.w2[2] * 0.9 - b) * a; }
    put(F, i, r, g, b);
  }
}
/* the shadow of the ring moves over the plain: broad stripes with a bright gap between them */
function band(S, x, y) { var u = (x + (y - 45) * 1.5 - S.clk * 5.5 + (S.g1[(((y * 2) & 63) << 8) + ((x + 90) & 255)] - 0.5) * 5) % 104, d; if (u < 0) u += 104; if (u < 34) d = MT.min(u, 34 - u) / 3; else if (u < 42) d = 0; else if (u < 62) d = MT.min(u - 42, 62 - u) / 3; else d = 0; return d > 1 ? 1 : d; }
/* the river: ice that holds the ring, or running methane */
function riverRow(S, c, y) {
  var x, i, j, F = fb, l = S.rl[y], h = S.rr[y], x0 = MT.max(0, MT.ceil(l + 0.001)), x1 = MT.min(W - 1, MT.ceil(h) - 1), m = HZ - 1 - MT.round((y - HZ) * 2.05), k = c.rf - (y - HZ) * 0.006, w = c.w, r, g, b, a, q, N = S.nz, liq = c.liq, dx = c.amp * (MT.sin(y * 1.9 - S.clk * 1.7) + 0.7 * MT.sin(y * 0.83 + S.clk * 1.1)), X, G = S.g1, ro = c.roll, sn = c.snow, fl = c.slu, hc = c.hail, v, u; if (m < 1) m = 1;
  for (x = x0; x <= x1; x++) {
    X = x + MT.round(dx); X = X < 1 ? 1 : X > 126 ? 126 : X; j = (m * W + X) * 3; r = (F[j] + F[j - 381]) * 0.5 * k + w[0] * (1 - k); g = (F[j + 1] + F[j - 380]) * 0.5 * k + w[1] * (1 - k); b = (F[j + 2] + F[j - 379]) * 0.5 * k + w[2] * (1 - k); i = (y * W + x) * 3; u = y * W + x;
    if (liq > 0.02) { v = N[(((y * 5) & 63) << 8) + ((x + y * 3 - ro) & 255)]; if (v > 0.52) { a = MT.min(0.6, (v - 0.52) * 3 * liq * c.wv); r += (c.lt[0] - r) * a; g += (c.lt[1] - g) * a; b += (c.lt[2] - b) * a; } else if (v < 0.34) { a = 1 - 0.24 * liq * c.wv; r *= a; g *= a; b *= a; } }
    if (liq < 0.98) { v = (x - 60) * 0.55 + y * 1.9 + 5 * MT.sin(y * 0.5) + 3 * MT.sin(x * 0.17); v -= MT.floor(v / 17) * 17; if (v < 0.9) { a = 0.55 * (1 - liq); r += (c.lt[0] - r) * a; g += (c.lt[1] - g) * a; b += (c.lt[2] - b) * a; } }
    if (sn > 0.02) { a = G[(((y * 6) & 63) << 8) + ((x * 2 + 40) & 255)]; v = MT.min(x - l, h - x) / (h - l + 1); if (a * 0.7 + v * 0.75 < sn * 0.52) { q = a > 0.5 ? c.w2 : c.w1; r = q[0]; g = q[1]; b = q[2]; } }
    if (fl > 0.02) { a = G[(((y * 5) & 63) << 8) + ((x * 2 - (ro >> 2)) & 255)]; v = fl * 0.52 - a; if (v > 0) { q = v > 0.05 ? c.s1 : c.s2; r = q[0]; g = q[1]; b = q[2]; } }
    if (hc > 0.05 && S.ht[(x * 29 + y * 131) & 1023] < hc * 0.13) { r = c.wh[0]; g = c.wh[1]; b = c.wh[2]; }
    if (x === x0 && x > 0 || x === x1 && x < 127) { a = 0.45; r += (c.lip[0] - r) * a; g += (c.lip[1] - g) * a; b += (c.lip[2] - b) * a; }
    put(F, i, r, g, b);
  }
}
/* arches and crystals: five clean tones; the grooves one tone deeper; snow, frost and light from below */
function solidPx(o, P, D, U, N, sn, fg, fc, fo, cg) {
  var i, n = o.n, F = fb, v, t, q, j, r, g, b, k, sd = sn * 7, a, x;
  for (i = 0; i < n; i++) { v = o.d[i] * D + o.u[i] * U + o.m[i] * N + fo; k = o.k[i]; t = v > 0.8 ? 4 : v > 0.6 ? 3 : v > 0.4 ? 2 : v > 0.22 ? 1 : 0; if (o.g[i] === 1 && t > 0) t--; else if (o.g[i] === 2 && t < 4) t++; q = P[k][t]; r = q[0]; g = q[1]; b = q[2]; j = o.i[i];
    if (k && cg > 0.02) { a = cg * (0.55 + 0.2 * MT.sin(j * 0.0021 + fo)) * (t > 0 ? 1 : 0.7); q = P[k][5]; r += (q[0] - r) * a; g += (q[1] - g) * a; b += (q[2] - b) * a; }
    if (sd > 0.2) { x = j & 127; if (o.t[i] < sd * (0.5 + 0.22 * MT.sin(x * 0.6) + 0.12 * MT.sin(x * 1.7)) * (k ? 0.4 : 1)) { q = t > 1 ? P[3] : P[4]; r = q[0]; g = q[1]; b = q[2]; } }
    if (fg > 0.01) { r += (fc[0] - r) * fg; g += (fc[1] - g) * fg; b += (fc[2] - b) * fg; }
    put(F, j * 3, r, g, b); }
}
/* snow standing up on the upper edges, thicker in the middle of a span */
function capPx(o, sn, c1, c2, sl) { var i, q, h, y, v, d; if (sn < 0.05) return; for (i = 0; i < o.cap.length; i++) { q = o.cap[i]; v = q[0]; d = sl && v > sl[0] - 5 && v < sl[0] + 5 ? 0 : 1; h = sn * q[2] * (1.4 + 1.1 * MT.sin(v * 0.31 + 1) + 0.5 * hsh(v)) * d; for (y = 1; y <= h + 0.5; y++) bl(v, q[1] - y, y > h - 0.8 && v % 3 ? c1 : c1, MT.min(1, h + 1 - y)); } }
/* steam and geysers: one torn column, lit on one side */
function plume(S, x0, y0, h, w0, w1, lean, a, c1, c2, seed, spd) {
  var j, u, w, cx, x, s, n, d, T = S.fn, o = S.clk * spd | 0, y, xa, xb; if (h < 1 || a < 0.02) return;
  for (j = 0; j < h; j++) { y = y0 - j; if (y < 0) return; u = j / h; w = w0 + (w1 - w0) * MT.pow(u, 0.7); cx = x0 + lean * MT.pow(u, 1.6); xa = MT.ceil(cx - w); xb = MT.floor(cx + w); n = (((y * 3 + o) & 63) << 8); for (x = xa; x <= xb; x++) { s = (x - cx) / w; d = (1 - s * s) * 1.2 - u * u * 0.9 + (T[n + ((x * 6 + seed) & 255)] - 0.5) * 1.5; if (d <= 0.12) continue; bl(x, y, s < 0.15 - (d - 0.6) * 0.3 ? c1 : c2, MT.min(1, d * 1.7) * a); } }
}
/* the eruption: a narrow jet that breaks up into uneven pointed streams, each falling back in its own arc */
function geyser(S, pw, age, wind, a, c1, c2) {
  var x, y, u, h = 41 * pw, T = S.fn, cx, s, w, n, d, f = MT.max(0, 1 - (age - 0.9) * 0.55), o = S.clk * 80 | 0, o2 = S.clk * 34 | 0, y0 = MT.max(1, MT.ceil(GEY - h)), k, cut = (age - 5) * 0.75, die = clamp((age - 5.6) / 3.2, 0, 1); if (pw < 0.03 || die >= 1) return;
  for (y = y0; y <= GEY; y++) { u = (GEY - y) / h; cx = GEX + wind * 24 * MT.pow(u, 1.7) * pw; k = u > f ? MT.min(1, (u - f) * 5) : 0; if (u > 1.02 - die * 0.5) k *= MT.max(0, 1 - die * 1.5);
    /* the falling veil, in streaks */
    if (k > 0) { w = (12 * MT.pow(MT.max(0, 1 - u), 0.62) * (0.5 + 0.5 * MT.min(1, u * 2)) + 1.5) * (0.6 + 0.4 * MT.min(1, age / 4)); for (x = MT.ceil(cx - w); x <= cx + w; x++) { s = (x - cx) / w; n = T[(((y - o2 * (0.8) | 0) & 63) << 8) + ((x * 23 + (x >> 1) * 40) & 255)]; d = (1 - MT.abs(s)) * 1.3 + (n - 0.5) * 1.7 - 0.05 - (1 - u) * 0.35 - die * 1.5; if (d > 0) bl(x + wind * 9 * (1 - u) * u * 2, y, s + (n - 0.5) * 0.5 < 0.05 ? c1 : c2, (d > 0.45 ? 0.9 : 0.6) * a * MT.min(1, pw * 1.3) * k * (0.4 + 0.6 * u)); } }
    /* the jet */
    if (u < cut) continue; w = (1.1 + 2.1 * MT.min(1, u * 1.5)) * (u > 0.6 ? 1 - (u - 0.6) * 2.1 : 1) + 0.4; n = T[(((y * 1.6 + o * 0.6 | 0) & 63) << 8) + 77]; w *= 0.62 + 0.8 * n; cx += (n - 0.5) * 2.2 * u; if (u - cut < 0.25) w *= (u - cut) * 4; for (x = MT.floor(cx - w - 1); x <= cx + w + 1; x++) { s = x - cx; n = T[(((y * 2 + o) & 63) << 8) + ((x * 14) & 255)]; d = w + 0.5 - MT.abs(s) + (n - 0.5) * (1.6 + 2.4 * u); if (d > 0) bl(x, y, s < w * 0.35 ? c1 : mx(c1, c2, 0.6), MT.min(1, d) * a); } }
}
var BOLT = [ /* fixed places in the storm belts: root, then the forks */
  [[96, 36], [[78, 38, 86, 34], [86, 34, 94, 37], [94, 37, 103, 33], [103, 33, 109, 35], [86, 34, 90, 31], [94, 37, 97, 41]]], [[92, 10], [[76, 13, 84, 9], [84, 9, 92, 12], [92, 12, 100, 9], [100, 9, 106, 12], [92, 12, 95, 15], [84, 9, 87, 6]]], [[74, 34], [[60, 33, 67, 36], [67, 36, 75, 32], [75, 32, 83, 35], [75, 32, 78, 39], [83, 35, 88, 33]]], [[80, 11], [[66, 14, 73, 10], [73, 10, 81, 13], [81, 13, 88, 8], [88, 8, 94, 10], [81, 13, 84, 16]]], [[104, 34], [[90, 33, 97, 36], [97, 36, 106, 32], [106, 32, 114, 35], [97, 36, 99, 41], [106, 32, 109, 29]]]];
/* lightning inside the giant's clouds: a cloud-shaped patch lights from within, and thin forks run through it */
function boltPx(S, n, f, c, core) {
  var q = BOLT[n % 5], cx = q[0][0], cy = q[0][1], x, y, d, i, T = S.fn, L; for (y = MT.max(0, cy - 14); y < cy + 14 && y < HZ; y++) for (x = cx - 28; x < cx + 28; x++) { i = (x - PX) * (x - PX) + (y - PY) * (y - PY); if (i > PR * PR - 40) continue; d = 1 - MT.sqrt((x - cx) * (x - cx) / 4 + (y - cy) * (y - cy)) / 13 + (T[(((y * 4) & 63) << 8) + ((x * 3) & 255)] - 0.5) * 0.9; if (d > 0) bl(x, y, c, (d > 0.55 ? 0.9 : d > 0.25 ? 0.62 : 0.34) * f); }
  if (core > 0.03) for (L = q[1], i = 0; i < L.length; i++) { line(L[i][0], L[i][1], L[i][2], L[i][3], '#ffffff', core); if (i < 4) line(L[i][0], L[i][1] + 1, L[i][2], L[i][3] + 1, '#fff4ff', core * 0.8); }
}
/* the rover: box on six small wheels, a sun panel, a low camera arm, an aerial with a lamp */
function rover(S, x, y, K, lamp, head, D, snow, wc) {
  var i, w = S.rw, f = S.rd2; x = MT.round(x); y = MT.round(y); function r(dx, dy, w2, h, c) { rect(f > 0 ? x + dx : x - dx - w2 + 1, y + dy, w2, h, c, 1); }
  r(-4, -5, 8, 3, K[0]); r(-4, -4, 2, 1, K[1]); r(2, -4, 2, 1, K[1]); r(-4, -3, 8, 1, K[5]); r(-6, -6, 7, 1, snow > 0.4 ? wc : K[2]); r(2, -8, 2, 2, K[3]); r(2, -9, 3, 2, K[0]); r(4, -9, 1, 1, K[4]); r(-5, -9, 1, 4, K[3]); for (i = -1; i < 2; i++) { r(i * 4 - 1, -1, 3, 2, K[3]); r(i * 4 - 1 + ((w * 1.4 + i | 0) % 3 + 3) % 3, -1, 1, 1, K[6]); } r(-4, -2, 8, 1, K[5]);
  i = f > 0 ? x - 5 : x + 5; if (lamp > 0.02) { glow(i, y - 10, 4, '#ff5040', lamp * 0.6); bl(i, y - 10, [255, 110, 84], lamp); bl(i, y - 10, WHITE, lamp * 0.3); }
  if (head > 0.03) { for (i = 0; i < 17; i++) for (var j = -(i * 0.16 | 0); j <= 1 + i * 0.12; j++) bl(x + f * (7 + i), y - 3 + j, [255, 236, 170], head * (1 - i / 17) * 0.6); r(4, -5, 1, 2, '#fff4c0'); }
}
/* ---------- things that fall ---------- */
function groundAt(S, x) { return 46.5 + 17 * MT.sqrt(hsh(x * 1.7 + S.fs++ * 0.37)); }
function newDrop(S, p, i, kind, up) { p.k = kind; p.b = 0; p.y = up; p.x = hsh(i * 3.3 + S.clk + S.fs * 0.1) * 150 - 14; p.g = groundAt(S, p.x); p.vy = 0; p.vx = 0; }
function fallTick(S, n, dt, w, first, WI) {
  var i, p, kind = w[9] > 0.5 || w[11] > 0.5 ? 3 : w[8] > 0.5 ? 2 : w[7] > 0.5 ? 1 : 0, vy;
  for (i = 0; i < 180; i++) { p = S.pp[i]; if (!p.on) { if (i < n && (first || hsh(i * 1.7 + MT.floor(S.clk * 4)) < 0.12)) { p.on = 1; newDrop(S, p, i, kind, first ? hsh(i * 7.7) * 64 - 4 : -2 - p.z * 14); } else continue; }
    if (p.k === 0) { vy = 44 + p.z * 16 + 26 * w[6]; p.y += vy * dt; p.x += WI * vy * 0.4 * dt; } else if (p.k === 1) { if (p.b === 0) { p.y += 46 * dt; p.x += 3 * dt; if (p.y >= p.g) { p.y = p.g; p.b = 1; p.vy = -17 - 15 * p.z; p.vx = (p.z - 0.4) * 14; } } else { p.vy += 44 * dt; p.y += p.vy * dt; p.x += p.vx * dt; if (p.y > p.g) p.y = 99; } } else if (p.k === 2) { p.y += (28 + p.z * 10) * dt; p.x += (4 + WI * 8) * dt; } else { p.y += (6 + p.z * 5 + 16 * w[11]) * dt; p.x += (MT.sin(S.clk * 0.9 + i) * 2.2 + 1.5 + 62 * w[11]) * dt; }
    if (p.y >= p.g && p.k !== 1 || p.y > 64 || p.x > 134) { if (p.k === 0 && i % 2 === 0 && p.y < 64) splash(S, p.x, p.g); p.on = i < n ? 1 : 0; if (p.on) { newDrop(S, p, i, kind, -2 - hsh(i + S.clk) * 8); if (w[11] > 0.5) { p.y = hsh(i * 2.1 + S.clk) * 56; p.x = -3 - p.z * 20; } } } }
}
function splash(S, x, y) { var q = S.rg[S.rgi = (S.rgi + 1) % 26]; q[0] = MT.round(x); q[1] = MT.round(y); q[2] = 0; }
function ringsPx(S, dt, c, a0) { var i, q, u, r, a, y; for (i = 0; i < 26; i++) { q = S.rg[i]; if (q[2] > 0.8) continue; q[2] += dt; u = q[2] / 0.8; y = q[1]; if (y > 63 || y < 46) continue; a = (1 - u) * a0; if (q[0] > S.rl[y] + 2 && q[0] < S.rr[y] - 2) { r = 1 + u * 3.5; bl(q[0] - r, y, c, a); bl(q[0] + r, y, c, a); if (r < 3) { bl(q[0], y - 1, c, a * 0.8); bl(q[0], y + 1, c, a * 0.8); } } else if (u < 0.4) { bl(q[0] - 1, y - 1, c, a * 0.7); bl(q[0] + 1, y - 1, c, a * 0.7); } } }
function fallPx(S, c, w, WI) { var i, p, x, y, j, L; for (i = 0; i < 180; i++) { p = S.pp[i]; if (!p.on || p.y < -5) continue; x = p.x; y = p.y; j = x < 62 && y < 18 ? 0.5 : 1; if (p.k === 0) { L = (p.z > 0.4 ? 3 : 2) + w[6] * 3; for (j = 0; j < L; j++) bl(x - j * WI * 0.4, y - j, c.rn, (x < 62 && y < 18 ? 0.4 : 0.78) * (p.z > 0.4 ? 1 : 0.6)); } else if (p.k === 1) { bl(x, y, c.wh, j); if (p.z > 0.3) { bl(x + 1, y, c.hs, j); bl(x, y + 1, c.hs, j); } } else if (p.k === 2) { if (i % 3) { bl(x, y, c.rn, 0.8 * j); bl(x, y - 1, c.rn, 0.6 * j); } else { bl(x, y, c.wh, j); bl(x + 1, y, c.wh, 0.8 * j); } } else { bl(x, y, c.wh, j); if (w[11] > 0.5) { bl(x - 1, y, c.wh, j * 0.6); bl(x - 2, y, c.wh, j * 0.3); } else if (p.z > 0.55) { bl(x + 1, y, c.wh, j); bl(x, y + 1, c.wh, j); bl(x + 1, y + 1, c.wh, j * 0.8); } } } }
/* wind: loose snow runs over the plain in long low snakes and smokes off the tops of the arches */
function driftPx(S, v, c, top) {
  var x, y, n, a, T = S.g1, o = S.wo * 3 | 0, i, q, L = S.near.cap, k, u; for (y = 45; y < H; y++) for (x = 0; x < W; x++) { n = T[(((y * 7 + (MT.sin(x * 0.05 + S.clk) * 1.5 | 0)) & 63) << 8) + ((x - o - y * 5) & 255)]; if (n > 0.53) bl(x, y, c, (n > 0.62 ? 0.85 : 0.45) * v * (x < 52 && y > 53 ? 0.6 : 1)); }
  for (k = 0; k < 2; k++) for (L = k ? S.mid.cap : S.near.cap, i = 0; i < L.length; i++) { q = L[i]; if (q[2] < 1 || q[1] > 40) continue; for (x = 0; x < (k ? 8 : 20); x++) { u = x / (k ? 8 : 20); n = S.fn[(((q[0] + 40 * k) >> 3 & 63) << 8) + (((q[0] + x) * 3 - o * 2) & 255)] - 0.36 - u * 0.4; if (n > 0) { a = MT.min(0.5, n * 1.6) * v * top * (q[1] < 19 && q[0] < 62 ? 0.5 : 1); y = q[1] - 1 - u * 6 + MT.sin(u * 5 - S.clk * 2.2 + (q[0] >> 3)); bl(q[0] + x, y, c, a); bl(q[0] + x, y - 1, c, a * 0.6); } } }
}
/* melt and rain leave the arches at fixed places: threads that break up as they fall */
function spouts(S, v, c1, c2, thick) { var k, q, n, y, x, b, U, t = S.clk; for (k = 0; k < 2; k++) for (U = k ? S.mid.und : S.near.und, n = 0; n < U.length; n++) { q = U[n]; if (n % (k ? 4 : 5) !== 2 || hsh(n * 3.1 + k) > v) continue; b = k ? 51 : 57; for (y = q[1] + 1; y < b; y++) { x = q[0]; if (hsh(((y * 1.0 - (t * (22 + n % 7) | 0)) >> 1) + n * 31 + k * 9) < 0.5 - 0.3 * thick) continue; bl(x, y, y - q[1] < 3 ? c1 : c2, 0.85); if (thick > 0.5 && !k && hsh((y >> 1) + n) > 0.2) bl(x + 1, y, c2, 0.6); } if ((t * 2.2 + n) % 1 < 0.06) splash(S, q[0], b + 1); } }
/* icicles grow under the arches, let go one at a time and break on the plates */
function icicles(S, ice, c1, c2) { var k, n, U, q, L, y, m = 0, u; for (k = 0; k < 2; k++) for (U = k ? S.mid.und : S.near.und, n = 0; n < U.length; n++) { q = U[n]; if (n % 2) continue; L = ice * (1.5 + (k ? 3 : 7) * hsh(n * 7.1 + k)); u = (S.clk * 0.16 + hsh(n * 2.3)) % 1; if (n % 6 === 4 && ice > 0.7) { if (u < 0.2) { y = q[1] + 60 * u * u * 25; for (m = 0; m < L; m++) if (y + m < (k ? 51 : 58)) bl(q[0], y + m, m > L - 2 ? c2 : c1, 1); continue; } L *= clamp((u - 0.25) / 0.5, 0, 1); } for (y = 0; y < L; y++) bl(q[0], q[1] + 1 + y, y > L - 2 ? c2 : c1, 0.95); } }
/* the glitter that comes down after a geyser */
function glit(S, dt, on, WI, c) { var i, p, n = 0, L = S.gt2; for (i = 0; i < 70; i++) { p = L[i]; if (p[4] <= 0) { if (on > 0.2 && n < 2 && hsh(i + S.clk * 7) < 0.3) { n++; p[0] = GEX + (hsh(i * 3.1 + S.clk) - 0.5) * 3; p[1] = GEY - 26 * on * hsh(i * 1.9 + S.clk * 3); p[2] = (hsh(i * 5.3 + S.clk) - 0.5) * 9; p[3] = -12 - 13 * on * hsh(i * 9.1); p[4] = 5.2; } else continue; } p[4] -= dt; p[3] += 7.5 * dt; p[2] += (WI * 26 - p[2] * 0.12) * dt; p[0] += p[2] * dt; p[1] += p[3] * dt; if (p[1] > GEY + hsh(i * 2.7) * 8) { p[4] = 0; continue; } if (p[0] < 62 && p[1] < 18) continue; bl(p[0], p[1], c, 0.6 + 0.4 * MT.sin(S.clk * 5 + i * 1.7)); } }
/* ---------- the state and one frame ---------- */
function init(S, sc, k) {
  var i; S.v = new Float64Array(12); S.vg = new Float64Array(12); S.pr = new Float64Array(12); S.w = new Float64Array(12); S.wg = new Float64Array(12); S.dw = new Float64Array(3); S.v[sc] = S.vg[sc] = S.pr[sc] = 1; S.sc = sc; S.since = 99 + 1e-9; S.el = k.el; S.clk = 3.5 + 1e-9;
  S.pc = []; for (i = 0; i < 7; i++) S.pc.push(rgb3()); S.sk = new Float32Array(H * 3); S.lv = [0, 0, 0, 0, 0]; S.al = new Float32Array(H); S.lutG = new Float32Array(10 * 21); S.lutR = new Float32Array(24); S.L = [9, 9, 9]; S.rl = new Float32Array(H); S.rr = new Float32Array(H); S.trk = new Float32Array(W); S.GC = {};
  S.pp = []; for (i = 0; i < 180; i++) S.pp.push({ x: 1e-9, y: 1e-9, z: hsh(i * 5.3), k: 0, on: 0, vy: 1e-9, vx: 1e-9, b: 0, g: 40.5 }); S.fs = 0; S.rg = []; for (i = 0; i < 26; i++) S.rg.push([0, 0, 9.5]); S.rgi = 0; S.gt2 = []; for (i = 0; i < 70; i++) S.gt2.push([1e-9, 1e-9, 1e-9, 1e-9, 0]);
  S.cx = [16.5, 98.5, 60.5]; S.cn = 0; S.wo = 1e-9; S.ro = 1e-9; S.od = 1e-9; S.md = 1e-9; S.ft = 5 + 1e-9; S.fn2 = 0; S.live = 0; S.wd = 1e-9; S.x = 100.5; S.rw = 1e-9; S.rd2 = -1; S.go = 88.5; S.ps = 2 + 1e-9; S.gn2 = 0; S.sl = [-99, 1]; S.slt = 1e-9; S.fall = [];
}
function weigh(S, sc, dt) {
  var i, q, a = 0, b = 0, v = S.v, g = S.vg, p = S.pr; for (i = 0; i < 12; i++) { q = i === sc ? 1 : -1; v[i] = clamp(v[i] + q * dt / 10, 0, 1); if (S.since > 4) g[i] = clamp(g[i] + q * dt / 12, 0, 1); if (q < 0 || S.since > 3) p[i] = clamp(p[i] + q * dt / (q > 0 ? 9 : 6), 0, 1); S.w[i] = v[i] * v[i] * (3 - 2 * v[i]); S.wg[i] = g[i] * g[i] * (3 - 2 * g[i]); a += S.w[i]; b += S.wg[i]; }
  for (i = 0; i < 12; i++) { S.w[i] /= a || 1; S.wg[i] /= b || 1; }
}
function tone(S, n, w, o) { var r = 1e-7, g = 1e-7, b = 1e-7, i, j, c, m; for (i = 0; i < 12; i++) if (w[i] > 0.001) for (j = 0; j < 3; j++) if (S.dw[j] > 0.001) { c = PAL[i][j][n]; m = w[i] * S.dw[j]; r += c[0] * m; g += c[1] * m; b += c[2] * m; } o[0] = r; o[1] = g; o[2] = b; }
function val(L, w) { var s = 1e-9, i; for (i = 0; i < 12; i++) s += L[i] * w[i]; return s; }
function tod3(S, A, o) { var d = S.dw; return [A[0][o][0] * d[0] + A[1][o][0] * d[1] + A[2][o][0] * d[2], A[0][o][1] * d[0] + A[1][o][1] * d[1] + A[2][o][1] * d[2], A[0][o][2] * d[0] + A[1][o][2] * d[1] + A[2][o][2] * d[2]]; }
/* clouds sail with the wind from the left and leave on the right; none is ever faded */
function clouds(S, sc, dt, first) { var i, on = sc === 1; S.cn = 0; if (first && !on) for (i = 0; i < 3; i++) S.cx[i] = -60.5; for (i = 0; i < 3; i++) { if (!on && S.cx[i] <= -45) S.cx[i] = -46 - i * 24; else { S.cx[i] += dt * (CSP[i] + (on ? (S.cx[i] < [8, 60, 40][i] && S.v[1] < 0.98 ? 9 : 0) : 13)); if (S.cx[i] > 128) S.cx[i] = on ? -44.5 : -60.5 - i * 20; } if (S.cx[i] > -44) S.cn++; } }
var STOPS = [88.5, 101.5, 84.5, 95.5, 104.5];
/* the rover: drives a little, forwards or in reverse, stands and samples; in rain, hail and storm it waits under the far arch */
function drive(S, sc, dt, first) {
  var home = sc > 4 && sc < 9 || sc === 11, to = home ? 105.5 : S.go, d; if (first && home) { S.x = to; S.ps = 0; } if (S.ps > 0 && !home) { S.ps -= dt; return; } d = to - S.x; if (MT.abs(d) < 0.15) { if (!home) { S.gn2 = (S.gn2 + 1) % 5; S.go = STOPS[S.gn2]; S.ps = 3.5; } return; }
  d = (d > 0 ? 1 : -1) * MT.min(MT.abs(d), (home ? 4.2 : 2.6) * dt); S.x += d; S.rw -= d;
}
/* snow gathers on the big arch until a stretch of it slides off and falls in a veil */
function slides(S, dt, sn, c) { var i, q, n = 0, u, y, w; S.slt += dt; if (sn > 0.9 && S.slt > 13) { S.slt = 0; S.sl[0] = [22, 33, 12][S.sln = ((S.sln || 0) + 1) % 3]; S.sl[1] = 0; S.fall.push([S.sl[0], 26, 1e-9]); } S.sl[1] = MT.min(1, S.sl[1] + dt / 9); if (S.sl[1] >= 1) S.sl[0] = -99; for (i = 0; i < S.fall.length; i++) { q = S.fall[i]; q[2] += dt; u = q[2] / 2.2; if (u >= 1) continue; S.fall[n++] = q; for (y = 0; y < 16; y++) for (w = -4; w <= 4; w++) if (hsh(w * 3.7 + y * 9.1 + (q[2] * 6 | 0) * 0.1) > 0.34 + u * 0.5) bl(q[0] + w * (1 + u * 0.4), MT.min(58, q[1] + 6 * u + 34 * u * u - y * u * 1.2 + (w & 1)), c, 0.95 - u * 0.35); } S.fall.length = n; }
var O5 = [0, 0, 0, 0, 0], MOONS = [[0.55, 0.115, 2.3, 0.7], [1.05, 0.085, 1.7, 2.9], [0.02, 0.15, 1.4, 4.6]];
/* small moons on the ring, sparks that run along it, and now and then a large moon rising across the giant */
function moons(S, L, lit, dk, sh, a, N) {
  var i, q, an, o = O5, k, u, x, y; for (i = 0; i < 3; i++) { q = MOONS[i]; an = q[3] - S.clk * q[1]; ringPos(q[0], an, o); if (o[2] > 0) shadowDot(o[3], o[4], o[2], q[2] * 0.9, L, sh, 0.8 * a * (1 - N)); }
  if (S.clk % 74 < 58) { u = (S.clk % 74) / 58; x = 46 + 74 * u; y = 56 - 74 * u + 10 * u * u; shadowDot(x + 14 - PX, y + 4 - PY, 60, 2.8, L, sh, 0.6 * a * (1 - N)); }
  for (i = 0; i < 7; i++) { an = 3.3 - ((S.clk * (0.1 + 0.02 * hsh(i)) + i * 0.47) % 3.3); ringPos([0.3, 0.7, 0.2, 0.8, 0.4, 0.65, 0.34][i], an, o); k = lightAt(L, o[3], o[4], o[2]) * a * (0.65 + 0.35 * MT.sin(S.clk * 2 + i * 2)); if (o[1] > HZ || k < 0.05) continue; bl(o[0], o[1], WHITE, k); bl(o[0] + 1, o[1], WHITE, k); bl(o[0] - 1, o[1], WHITE, k * 0.45); bl(o[0] + 2, o[1], WHITE, k * 0.45); bl(o[0], o[1] - 1, WHITE, k * 0.45); bl(o[0], o[1] + 1, WHITE, k * 0.45); }
  for (i = 0; i < 3; i++) { q = MOONS[i]; an = q[3] - S.clk * q[1]; ringPos(q[0], an, o); if (o[1] < HZ + 3 && (o[2] > 0 || o[3] * o[3] + o[4] * o[4] > PR * PR)) { k = 0.35 + 0.65 * lightAt(L, o[3], o[4], o[2]); ball(o[0], o[1], q[2], L, mx(dk, lit, k), dk, a, 0); } }
  if (S.clk % 74 < 58) bigMoon(x, y, 6.2, L, lit, dk);
}
W3.add({
  id: 'ringplains', name: 'Ring Plains',
  how: 'A moon of pale ice close beneath a colossal ringed giant that stands on the horizon. Its bands flow, the near half of its ring is a broad arch across the whole picture, small moons run along it and drop dot shadows. Below: ice plates with steaming cracks, a frozen methane river that mirrors the ring, wind-carved ice arches, crystals, a small automatic rover. Every fifteen seconds an ice geyser shoots up and falls as glitter; now and then a large moon rises across the giant. The evening sun sets inside the near arch, at night the giant is a crescent and its shadow cuts the ring',
  ev: [{ id: 'meteor', mean: 700, dur: 5, ok: function (q) { return q.clear; }, night: true, draw: function (e) { meteor(e, 64, 5, -8, 16, '#d8f8ff'); } }],
  draw: function (c, o) {
    var k = wk(c, o), S = c.st.sp_ring2, first = !S, dt = k.dt, i, j, q, a, x, y, r, g, b; if (!S) { S = c.st.sp_ring2 = {}; build(S); }
    var sc = o.page && IX[o.page] !== undefined ? IX[o.page] : k.wx === 'clear' ? (k.wind > (S.sc === 2 ? 16 : 20) ? 2 : 0) : k.wx === 'cloudy' ? 3 : k.wx === 'rain' ? 5 : k.wx === 'snow' ? 9 : 11; if (first) init(S, sc, k); if (S.sc !== sc) { S.sc = sc; S.since = 0; } S.since += dt; S.clk += dt; S.el += clamp(k.el - S.el, -0.06 * dt, 0.06 * dt); k.el = S.el; weigh(S, sc, dt);
    var w = S.w, wg = S.wg, v = S.v, D = num3(k, 1, 0, 0), U = num3(k, 0, 1, 0), N = num3(k, 0, 0, 1), dark = MT.min(1, U + N), late = S.since > 5 || first, P = S.pc; S.dw[0] = D; S.dw[1] = U; S.dw[2] = N; for (i = 0; i < 7; i++) tone(S, i, i === 3 || i === 4 ? wg : w, P[i]);
    var ct = P[0], cm = P[1], cl = P[2], gl = P[3], gd = P[4], ca = P[5], cb = P[6], ov = val(OV, w), ve = val(VE, w), sun = val(SV, w), sto = smooth01(v[11], 0, 1), fog = smooth01(v[4], 0, 1), elc = smooth01(v[10], 0, 1);
    function eas(key, to, up, dn) { S[key] = first ? to : S[key] + clamp(to - S[key], -dt / dn, dt / up); return S[key]; }
    var snow = eas('snow', sc === 9 && S.since > 4 ? 1 : 0, 13, 12), slu = eas('slu', sc === 8 && late ? 1 : 0, 10, 9), hail = eas('hail', sc === 7 && late ? 1 : 0, 12, 10), flood = eas('flood', late ? sc === 6 ? 1 : sc === 5 ? 0.3 : 0 : S.flood || 0, 14, 15), liq = eas('liq', late ? sc === 5 || sc === 6 ? 1 : sc === 8 ? 0.7 : 0 : S.liq || 0, 9, 11), ice = eas('ice', sc === 8 && late ? 1 : 0, 12, 7), wet = eas('wet', late ? sc === 6 ? 1 : sc === 5 ? 0.35 : 0 : S.wet || 0, 9, 10), beam = eas('beam', dark > 0.4 || sc === 4 || sc === 6 || sc === 11 ? 1 : 0, 3, 3);
    var wind = 0.1 + 0.75 * w[2] + 1.3 * w[11]; S.wo += dt * (4 + 26 * w[2] + 46 * w[11]); S.ro += dt * (4 + 8 * w[5] + 20 * w[6]);
    for (y = HZ; y < H; y++) { a = rivC(y); q = rivW(y, flood); S.rl[y] = a - q; S.rr[y] = a + q; }
    /* the sun: high on the left by day, behind the ring's left foot in the evening, then below the ground */
    var L = [-0.6 * D - 0.8 * U - 0.8 * N, -0.45 * D + 0.02 * U - 0.12 * N, 0.66 * D - 0.46 * U - 0.68 * N]; a = MT.sqrt(L[0] * L[0] + L[1] * L[1] + L[2] * L[2]); L = [L[0] / a, L[1] / a, L[2] / a]; if (MT.abs(L[0] - S.L[0]) + MT.abs(L[1] - S.L[1]) + MT.abs(L[2] - S.L[2]) > 0.002) { S.L = L; relight(S, L); }
    /* lightning in the giant's clouds: a slow swell and a short second one, places from a list */
    S.ft += dt; if (S.ft > 5.6) { S.ft = 0; S.fn2 = (S.fn2 + 1) % 5; } q = S.ft; var fla = smooth01(q, 0.1, 0.7) * (1 - smooth01(q, 1, 2.2)) + 0.6 * smooth01(q, 1.8, 2.4) * (1 - smooth01(q, 2.6, 3.8)), core = smooth01(q, 0.3, 0.6) * (1 - smooth01(q, 0.9, 1.5)), fl = fla * MT.max(elc, 0.5 * sto);
    /* sky */
    var sk = S.sk; for (y = 0; y < HZ + 1; y++) { a = MT.floor(y / 3) * 3 / 43; if (a < 0.5) { q = ct; r = cm; a *= 2; } else { q = cm; r = cl; a = MT.min(1, a * 2 - 1); } j = fl * 14; sk[y * 3] = MT.min(255, q[0] + (r[0] - q[0]) * a + j); sk[y * 3 + 1] = MT.min(255, q[1] + (r[1] - q[1]) * a + j); sk[y * 3 + 2] = MT.min(255, q[2] + (r[2] - q[2]) * a + j); } skyPx(sk);
    a = val(STV, w) * (N + 0.3 * U); if (a > 0.03) for (i = 0; i < S.star.length; i++) { q = S.star[i]; bl(q.x, q.y, q.c > 0.7 ? [255, 224, 176] : [232, 244, 255], a * (q.x < 62 && q.y < 18 ? 0.5 : 1) * q.b * (0.8 + 0.2 * MT.sin(S.clk * 0.7 + q.p))); }
    /* the giant */
    var dk = mx(mx(ct, [92, 40, 104], 0.45 * U), [44, 36, 104], 0.5 * N), veil = mx(cm, cl, 0.4), lt = S.lutG, hv = [0.45 * U + 0.5 * N, 0]; if (D > 0.02) dk = mx(dk, [140, 84, 132], D * 0.8);
    for (i = 0; i < 5; i++) { q = tod3(S, GC, i); if (elc > 0.01) q = mx(q, mx(GC[3][i], q, 0.25), elc * (0.9 * D + 0.55 * dark)); for (j = 0; j < 2; j++) { r = j ? mx(q, WHITE, 0.2) : q; for (x = 0; x < 7; x++) { g = mx(mx(dk, r, 0.13), r, x / 6); g = mx(g, veil, ve); a = (i * 2 + j) * 21 + x * 3; lt[a] = g[0]; lt[a + 1] = g[1]; lt[a + 2] = g[2]; } } }
    giantPx(S, lt, S.clk * 3.4, 1);
    if (elc > 0.02) boltPx(S, S.fn2, fla * elc, [232, 214, 255], core * elc); else if (N > 0.3 && (sc === 0 || sc === 2 || sc === 7)) boltPx(S, S.fn2, fla * 0.35 * N, [180, 170, 255], 0);
    lt = S.lutR; for (i = 0; i < 4; i++) { q = mx(tod3(S, RC, i), veil, ve * 0.9); r = mx(mx(q, dk, 0.72), veil, ve * 0.5); for (j = 0; j < 3; j++) { lt[i * 6 + j] = q[j]; lt[i * 6 + 3 + j] = r[j]; } } ringPx(S, lt, S.clk * 6, 1 - 0.35 * ve);
    moons(S, L, mx([236 * D + 255 * U + 246 * N, 232 * D + 226 * U + 250 * N, 244 * D + 178 * U + 255 * N], veil, ve * 0.3), mx([126 * D + 122 * U + 92 * N, 124 * D + 90 * U + 96 * N, 158 * D + 118 * U + 146 * N], veil, ve * 0.6), mx(dk, [60, 24, 60], 0.4), 1 - ve * 0.6, N);
    /* the sun itself */
    y = num3(k, -14, 40.5, 62); if (sun > 0.02 && y > -8 && y < 52) { glow(SUX, y, 30, mx(cl, [255, 224, 150], 0.5), sun * 0.75 * MT.min(1, U * 1.4)); aaDisc(SUX, y, 4.6, '#fff0b8', sun); aaDisc(SUX, y, 3.2, '#ffffe8', sun); }
    /* what hangs in the air */
    if (S.clk % 19 < 1.3 && dark > 0.2 && ov < 0.4) { q = (S.clk % 19) / 1.3; j = MT.floor(S.clk / 19) % 3; for (i = 0; i < 13; i++) { a = q - i * 0.022; if (a > 0) bl([70, 104, 88][j] + a * 38, [2, 4, 3][j] + a * 17, WHITE, (1 - i / 13) * dark * MT.sin(MT.min(1, q * 1.05) * PI)); } }
    if (ov > 0.01) { S.od += dt * (1.6 + 5 * w[2]); for (i = 0; i < 5; i++) S.lv[i] = mx(cb, ca, i / 4); q = w[3] + w[5] + 1e-6; a = w[4] + w[8]; r = w[6] + w[9] + w[11]; j = q + a + r; overPx(S.oc, q / j, a / j, r / j, S.lv, S.od | 0, ov * 1.08, 30 + 22 * (w[6] + w[8]) + 6 * w[3]); }
    if (sto > 0.01) { auroraPx(S, smooth01(v[11], 0.3, 1) * (0.8 * D + dark), 34); S.md += dt * 6; r = mx(cb, ca, 0.3); q = [cb, r, mx(cb, ca, 0.6), mx(r, [70, 200, 170], 0.22), mx(r, [130, 255, 210], 0.42 * v[11] * v[11] * v[11])]; wallPx(S.oc[0], S.g1, S.nz, q, sto, S.md | 0); }
    clouds(S, sc, dt, first); if (S.cn > 0) { q = [ZERO, mx(ca, WHITE, 0.6 * D), mx(ca, cb, 0.4), mx(cb, cl, 0.4 * U)]; if (U > 0.05) { q[1] = mx(q[1], [255, 176, 132], U * 0.6); q[3] = mx(q[3], [255, 206, 140], U * 0.45); } for (i = 2; i >= 0; i--) if (S.cx[i] > -44) cloudPx(S.cu[i], S.cx[i], CY[i], q); }
    /* far ridges, distant steam, the middle arch */
    var hz = mx(cl, gl, 0.35), fr = mx(gl, WHITE, 0.3 * D + 0.1 * N), G = S.GC, st1 = mx(mx(cl, WHITE, 0.75 * D + 0.4 * dark), ca, 0.15), st2 = mx(st1, mx(cm, gd, 0.3), 0.36); if (U > 0.05) { st1 = mx(st1, [255, 214, 168], 0.5 * U * MT.max(0.3, sun)); st2 = mx(st2, [150, 92, 140], 0.4 * U); }
    q = [ZERO, mx(gl, hz, 0.2), mx(mx(gl, gd, 0.55), hz, 0.2), fr, ZERO, mx(gl, hz, 0.62), mx(mx(gl, gd, 0.4), hz, 0.6), mx(fr, hz, 0.5)]; if (snow > 0.02) { for (i = 1; i < 8; i++) if (i !== 4) q[i] = mx(q[i], WHITE, snow * (i % 4 === 2 ? 0.25 : 0.55) * (0.5 + 0.5 * D)); } ridgePx(S, q);
    var gp = S.clk % GPER, er = smooth01(gp, 1.2, 3.2) * (1 - smooth01(gp, 10.4, 11.4)), ej = er * (1 - smooth01(gp, 6, 8.5)), rum = 0.6 + 0.3 * MT.sin(S.clk * 1.9), sh = 1 - 0.35 * sto, le = wind * 22;
    plume(S, 91, 46, 9 + 2 * MT.sin(S.clk * 0.7), 1, 3.5, le * 0.4, 0.75, st1, st2, 30, 26); plume(S, 30, 45, 7 + 2 * MT.sin(S.clk * 0.9 + 2), 1, 3, le * 0.3, 0.7, st1, st2, 90, 26);
    plume(S, GEX, GEY, 9 * rum + 5, 1.3, 3.4, le * 0.35, 0.85, st1, st2, 0, 40); geyser(S, er * sh, gp - 1.4, wind, 0.95, mx(st1, WHITE, 0.35 * D + 0.2 * dark), st2);
    if (fog > 0.02) { for (y = 0; y < H; y++) S.al[y] = fog * clamp((y - 14) * 0.032, 0, 0.75); mistPx(S.oc[1], mx(hz, WHITE, 0.12 * D), S.al, 14, HZ + 1, S.clk * 3 | 0); }
    /* the plain and the river */
    q = mx(gl, WHITE, 0.62 * D + 0.2 * N); G.g = [mx(gl, q, 0.45), mx(gl, gd, 0.12), mx(gl, q, 0.9)]; G.ck = mx(gd, [40, 70, 140], 0.4); G.lip = mx(gl, WHITE, 0.7 * D + 0.35 * dark); G.far = mx(hz, gl, 0.4); G.snow = snow; G.slu = slu; G.hail = hail; G.run = MT.max(wet, liq * 0.8); G.rn = mx(mx(cl, cm, 0.4), [150, 240, 232], 0.45); G.cg = (0.16 * D + 0.3 * U + 0.55 * N) * (1 - G.run) * (1 - snow) + 0.5 * sto * (0.6 + 0.4 * fla); if (G.cg > 0.9) G.cg = 0.9; G.roll = S.ro * 2 | 0;
    G.band = smooth01(v[1], 0.1, 0.9) * (1 - 0.4 * N) + 0.45 * (w[0] + w[2]) * D; G.path = U * sun * 0.85; G.sun = mx(cl, [255, 226, 150], 0.45); G.wh = mx(gl, WHITE, 0.9 * D + 0.62 * dark); G.hs = mx(mx(gl, [136, 170, 220], 0.5), WHITE, 0.2); G.s1 = mx(gl, [214, 226, 238], 0.5); G.s2 = mx(gd, [124, 140, 172], 0.4); G.w1 = mx(gl, WHITE, 0.6 * D + 0.42 * U + 0.36 * N); G.w3 = mx(G.w1, gd, 0.2); G.w2 = mx(G.w1, gd, 0.44);
    G.w = mx(mx(gd, ct, 0.45), D > 0.5 ? [120, 190, 220] : [40, 60, 130], 0.45); if (liq > 0.01) G.w = mx(G.w, mx(mx(cm, gd, 0.3), [70, 176, 184], 0.45), liq * 0.8); G.lt = mx(mx(cl, WHITE, 0.4), cm, 0.2); G.rf = 0.82 - 0.2 * liq - 0.22 * w[6]; G.amp = liq * (0.9 + 1.4 * w[6]); G.liq = liq; G.wv = 0.55 + 0.6 * w[6];
    solidPx2(S, S.sm, gl, gd, cl, D, U, N, snow, fog, hz, fl, sto, sun);
    for (y = HZ; y < H; y++) { plainRow(S, G, y); riverRow(S, G, y); }
    if (N > 0.05) { a = N * (1 - ov * 0.6) * 0.32; glowEll(80, 53, 46, 11, mx(cl, WHITE, 0.4), a); }
    solidPx2(S, S.sm, gl, gd, cl, D, U, N, snow, fog, hz, fl, sto, sun); solidPx2(S, S.mid, gl, gd, cl, D, U, N, snow, fog * 0.42, hz, fl, sto, sun); 
    glit(S, dt, ej, wind, G.wh); plume(S, 58, 56, 7 + 2 * MT.sin(S.clk * 0.8 + 1), 0.8, 2.6, le * 0.3, 0.55 * (1 - 0.6 * snow), st1, st2, 150, 24);
    drive(S, sc, dt, first); for (x = 0; x < W; x++) S.trk[x] = MT.max(0, S.trk[x] - dt / 40); if (snow > 0.3) S.trk[clamp(MT.round(S.x), 0, 127)] = S.trk[clamp(MT.round(S.x - S.rd2), 0, 127)] = 1;
    a = 0.62 * D + 0.55 * U + 0.55 * N; q = mx(gd, cm, 0.4); q = [mx(q, [255, 250, 240], a + 0.12), mx(q, [240, 150, 92], a), mx(q, [44, 88, 184], a), mx(q, [52, 44, 88], 0.75), [90, 200, 240], mx(q, [190, 190, 216], a), mx(q, [104, 100, 150], a)];
    rover(S, S.x, 52, q, clamp(MT.sin(S.clk * 2.6) * 2 - 0.7, 0, 1), beam * (0.25 * D + 0.75 * dark + 0.4 * fog), D, snow, G.w1);
    if (fog > 0.02) { for (y = 0; y < H; y++) S.al[y] = fog * (y < 30 ? 0.12 : y < 50 ? 0.12 + (y - 30) * 0.024 : 0.5); mistPx(S.oc[2], mx(hz, WHITE, 0.2 * D + 0.06 * dark), S.al, 22, H, S.clk * 5 | 0); }
    if (wet > 0.02) spouts(S, wet * 1.1, G.wh, G.rn, smooth01(wet, 0.5, 1));
    if (ice > 0.03) icicles(S, ice, mx(G.s1, WHITE, 0.4), mx(G.rn, WHITE, 0.3)); if (v[2] > 0.02 || sto > 0.02) driftPx(S, MT.max(v[2], sto) * (0.75 + 0.2 * sto), mx(gl, WHITE, 0.92 * D + 0.6 * N + 0.6 * U), 1);
    q = solidPx2(S, S.near, gl, gd, cl, D, U, N, snow, fog * 0.1, hz, fl, sto, sun); if (snow > 0.05) { capPx(S.near, snow, G.w1, G.w2, S.sl); capPx(S.mid, snow * 0.7, G.w1, G.w2); } if (snow > 0.05 || S.fall.length) slides(S, dt, snow, G.w1);
    if (liq > 0.1) ringsPx(S, dt, G.lt, 0.7);
    j = 0; for (i = 5; i < 12; i++) j += NP[i] * (i === sc ? smooth01(S.pr[i], 0, 1) : S.pr[i] * S.pr[i]); if (j > 0 || S.live) { a = 0.1 + 0.12 * w[6]; fallTick(S, j | 0, dt, w, first, a); if (first) for (i = 0; i < 40; i++) fallTick(S, j | 0, 0.05, w, false, a); fallPx(S, { rn: mx(G.rn, WHITE, 0.35), wh: G.wh, hs: G.hs }, w, a); S.live = 0; for (i = 0; i < 180; i++) if (S.pp[i].on) { S.live = 1; break; } }
    if (fog > 0.02) { for (y = 0; y < H; y++) S.al[y] = fog * (y < 46 ? 0 : 0.5 * MT.sin((y - 46) / 18 * PI)); mistPx(S.oc[2], mx(hz, WHITE, 0.25 * D + 0.08 * dark), S.al, 46, H, S.clk * 7 | 0); }
  }
});
/* colours of ice and crystal for this light, then the body itself */
function solidPx2(S, o, gl, gd, cl, D, U, N, snow, fg, fc, fl, sto, sun) {
  var ic = [[118, 150, 204], [156, 190, 228], [192, 220, 240], [222, 240, 250], [250, 255, 255]], c1 = [[36, 104, 150], [48, 142, 178], [84, 188, 206], [140, 226, 228], [214, 255, 248], [120, 255, 232]], c2 = [[84, 64, 160], [116, 88, 196], [152, 124, 224], [192, 170, 246], [236, 222, 255], [196, 150, 255]], P = [[], [], [], 0, 0], i, m = D + 0.6 * U + 0.62 * N, a, q, sh = mx(gd, [44, 40, 100], 0.4 * dark2(U, N)), wm = mx(cl, [255, 196, 120], 0.55);
  for (i = 0; i < 5; i++) { a = i / 4; q = mx(ic[i], mx(gd, gl, a), 0.42 * D + 0.4 * U + 0.42 * N); q = mx(sh, q, m * (0.8 + 0.2 * D)); if (U > 0.02) { q = mx(q, i > 2 ? wm : sh, U * (i > 2 ? [0, 0, 0, 0.62, 0.85][i] * MT.max(0.35, sun) : 0.16)); } if (N > 0.02 && i > 2) q = mx(q, [214, 226, 255], N * (i - 2) * 0.26); P[0].push(q); }
  for (i = 0; i < 6; i++) { q = mx(sh, c1[i], m * 0.92); if (U > 0.02 && i > 2 && i < 5) q = mx(q, wm, U * 0.5); P[1].push(q); q = mx(sh, c2[i], m * 0.92); if (U > 0.02 && i > 2 && i < 5) q = mx(q, wm, U * 0.5); P[2].push(q); }
  P[1][5] = c1[5]; P[2][5] = c2[5]; P[3] = mx(gl, WHITE, 0.66 * D + 0.5 * U + 0.42 * N); P[4] = mx(P[3], gd, 0.3); solidPx(o, P, D, U, N, snow, fg, fc, fl * 0.3 + 1e-9, 0.42 * N + 0.2 * U + 0.4 * sto + 0.35 * fl);
}
function dark2(U, N) { return U + N > 1 ? 1 : U + N; }
function glowEll(cx, cy, rx, ry, c, a) { var x, y, u, d; for (y = MT.max(HZ, MT.ceil(cy - ry)); y < H && y <= cy + ry; y++) { u = (y - cy) / ry; u *= u; for (x = MT.max(0, cx - rx); x < W && x <= cx + rx; x++) { d = 1 - u - (x - cx) * (x - cx) / rx / rx; if (d > 0) bl(x, y, c, d * a); } } }
