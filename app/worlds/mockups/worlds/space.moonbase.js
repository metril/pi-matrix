/* Moon Base: a working robot base in a big crater on our Moon. Nobody is here. The picture is a true small landscape: a height field seen in perspective,
   with its slopes and its shadow lengths worked out once for three lights (high sun, sun on the crater rim, Earth), so shadows really creep when the sun moves.
   Fixed: the pit of ice in eternal shade at the lower left, the dish on its knoll, the garden dome, two half-buried domes, the melt tank, the launch rail on the far wall,
   the landing pad, the rover's vault at the right. The Earth is small, lit by the same sun, and barely turns.
   No air: nothing billows. Dust and ice fly in plain arcs and fall slowly; shadows are hard; the sky is black but for glowing dust or solar wind near the horizon. */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
/* sky top, sky at the horizon, sunlight, light in the shade: day / dusk / night */
var PAL = [
  ['05070f 141c3c fffaf0 3a4470', '080614 5c3428 ffc890 4c3e7c', '02030c 101a40 98b4f8 2c3868'],
  ['060a1a 20305c f4f6ff 36427c', '0a0818 703850 ffa890 44447c', '03041a 181e58 a0b0ff 303078'],
  ['03141c 0c4a50 f0fff0 2c5668', '041418 2c6450 ffe49c 2c5c64', '021018 0c4c48 88d8d4 1e4c5c'],
  ['0a0c14 2a3044 fff2d8 808cac', '0a0a18 444060 ffb060 6a6c98', '05060e 1c2238 a8bcf0 4a567c'],
  ['14161f 7c849c b4b8c8 646c88', '1a1214 a8706c f4b8a0 7c5868', '0a1018 48607c 88a8c0 385070'],
  ['060a18 243c68 a4b8e4 34467c', '0c0820 503c78 e0a8d8 4a3e88', '04081a 1c3060 88acec 2c4078'],
  ['0e0814 4a2c50 f0b4ac 5c3a6c', '14080c 743024 ff9858 68364e', '0c0616 3c2458 bc98d8 463464'],
  ['04142c 2468a8 f4ffff 4878b0', '061020 3c6890 ffe0a0 4870a8', '021024 1c5490 b0e0ff 305c90'],
  ['0c0e12 343c44 ccd4d0 4a545c', '100c14 4c4050 d8b0a0 564e66', '080a10 2c343c a4b4bc 3c4854'],
  ['081830 5088c0 ffffff 7c9cd0', '100c24 a06890 ffd0cc 7874b4', '061030 3c64a8 c8dcff 5070b4'],
  ['100828 6a48b8 ece0ff 5a4898', '14041c 88307c ffa0b0 5c3478', '0c0424 5030a0 b09cf4 443088'],
  ['18040c 8c2428 cc8494 502044', '1c0206 a01c10 ff6454 5c1e3a', '140208 701828 d87480 50203e']
].map(function (r) { return r.map(function (s) { return s.split(' ').map(function (h) { return [parseInt(h.slice(0, 2), 16), parseInt(h.slice(2, 4), 16), parseInt(h.slice(4), 16)]; }); }); });
/* materials: base colour, 1 = shines by itself (inside light) */
var GR = 0, WL = 1, BK = 2, HU = 3, GL = 4, WI = 5, ME = 6, OR = 7, PD = 8, G1 = 9, G2 = 10, G3 = 11, SO = 12, RB = 13, WA = 14, IC = 15, FR = 16, BL = 17, DK = 18, GO = 19, FT = 20, SL = 21, NM = 22;
var MATS = ['#e6e6ea', '#cfd2de', '#d2d0d2', '#ffffff', '#c8f4e0', '#ffe09a', '#8890a4', '#ff8c3c', '#707890', '#1f8a48', '#46b84e', '#a4dc58', '#8a6a78', '#e8fff4', '#48b8f0', '#b4ecff', '#f8fcff', '#3c68c8', '#343c5c', '#f0b848', '#ff6858', '#dfe4f0'].map(C);
var F = 100, HY = 22, CH = 0.41, KK = F * CH;
function wz(sy) { return KK / (sy - HY); }

/* ---------- the landscape, worked out once ---------- */
var GEO = null;
/* craters by screen place: x, y, half width in px, depth */
var CRS = [[10, 57, 19, 0.2], [56, 53, 5, 0.04], [62, 61.5, 9, 0.045], [22, 44, 6, 0.06], [60, 38, 6, 0.08], [99, 40, 4, 0.05], [30, 35.5, 7, 0.1], [84, 34, 9, 0.12], [92, 62, 4, 0.03], [40, 51, 4, 0.03], [52, 32.5, 6, 0.09], [118, 32.5, 7, 0.1]];
/* buildings that throw shadows: screen x, foot y, half width, height */
var BLK = [[44, 46, 16, 18, 1], [72, 46, 9, 10, 1], [87, 43, 6, 6.5, 1], [98.5, 46, 2.5, 13, 0], [114, 58, 10, 17, 0]];
function geo() {
  if (GEO) return GEO;
  var g = GEO = {}, NX = 320, NZ = 240, X0 = -6, DX = 12 / NX, Z0 = 0.85, DZ = 7.6 / NZ, hm = new Float32Array(NX * NZ), bm = new Float32Array(NX * NZ), i, j, q, x, y, n = W * H, p;
  var cr = CRS.map(function (c) { var z = wz(c[1]); return [(c[0] - 64) * z / F, z, c[2] * z / F, c[3]]; }), bl = BLK.map(function (b) { var z = wz(b[1]); return [(b[0] - 64) * z / F, z, b[2] * z / F, b[3] * z / F, b[4]]; });
  for (j = 0; j < NZ; j++) for (i = 0; i < NX; i++) {
    var X = X0 + i * DX, z = Z0 + j * DZ, h = 0, sx = X * F / z + 64;
    for (q = 0; q < cr.length; q++) { var c = cr[q], dx = (X - c[0]) / c[2], dz = (z - c[1]) / c[2], r = MT.sqrt(dx * dx + dz * dz); if (r < 1) h += c[3] * (MT.pow(r, 3) * 1.28 - 1); else if (r < 1.7) h += c[3] * 0.28 * (1.7 - r) * (1.7 - r) / 0.49; }
    h += (wnoise(X * 1.7 + 9, z * 1.7) - 0.5) * 0.035 * smooth01(z, 1.2, 2.5);
    /* far wall with terraces and buttresses */
    var u = (z - 4.3 - 0.35 * MT.sin(X * 1.1 + 1)) / 2.4; if (u > 0) { u = MT.min(1, u); var te = u * 3, fl = MT.floor(te); te = (fl + smooth01(te - fl, 0.25, 1)) / 3; h += te * (0.3 + 0.5 * wnoise(X * 0.9 + 3.4, 2) + 0.16 * wnoise(X * 2.3, 5)) + 0.34 * u * (1 - u * 0.5) * (wnoise(X * 1.9 + 20, z * 0.5) - 0.5) * 2; if (z > 6.9) h -= (z - 6.9) * 0.35; }
    q = (sx - 14) / 13; dz = (z - 3.05) / 0.5; r = q * q + dz * dz; if (r < 1 && z < 4) { r = 1 - r; h += (0.3 + 0.12 * (wnoise(X * 5, z * 5) - 0.5)) * r * r * (3 - 2 * r); } /* the dish's knoll */
    hm[j * NX + i] = h;
    var b = 0; for (q = 0; q < bl.length; q++) { dx = (X - bl[q][0]) / bl[q][2]; dz = (z - bl[q][1] - (bl[q][4] ? bl[q][2] * 0.6 : 0.05)) / bl[q][2]; r = dx * dx + dz * dz; if (r < 1) b = MT.max(b, bl[q][3] * (bl[q][4] ? MT.sqrt(1 - r) : 1)); }
    bm[j * NX + i] = h + b;
  }
  function at(m, X, z) { var a = (X - X0) / DX, b = (z - Z0) / DZ; if (a < 0) a = 0; if (a > NX - 1.01) a = NX - 1.01; if (b < 0) b = 0; if (b > NZ - 1.01) b = NZ - 1.01; var i = a | 0, j = b | 0, k = j * NX + i; a -= i; b -= j; return (m[k] * (1 - a) + m[k + 1] * a) * (1 - b) + (m[k + NX] * (1 - a) + m[k + NX + 1] * a) * b; }
  g.m = new Uint8Array(n).fill(NM); g.m2 = new Uint8Array(n).fill(NM); g.st = new Float32Array(n).fill(9); g.t = [new Uint8Array(n), new Uint8Array(n), new Uint8Array(n)]; g.s = [new Float32Array(n), new Float32Array(n), new Float32Array(n)]; g.t2 = [new Uint8Array(n), new Uint8Array(n), new Uint8Array(n)];
  g.wx = new Float32Array(n); g.wh = new Float32Array(n); g.ly = new Uint8Array(n); g.fr = new Float32Array(n).fill(9); g.nz = tile(31, 7, 6); g.nl = tile(77, 4, 14); g.ns = tile(91, 3, 7); g.la = new Float32Array(n); g.lb = new Float32Array(n);
  var LD = [[-0.86, 0.42, -0.36], [-0.5, 0.3, 0.8], [0.42, 0.62, 0.22]].map(function (v) { var l = MT.sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]); return [v[0] / l, v[1] / l, v[2] / l]; }); g.LD = LD;
  function tone(d) { return d < 0.12 ? 1 : d < 0.62 ? 2 : d < 1.3 ? 3 : d < 1.75 ? 4 : 5; }
  var gz = new Float32Array(n);
  for (x = 0; x < W; x++) { var top = H; for (z = 0.98; z < 8.3 && top > 0; z += 0.004 * z) { X = (x + 0.5 - 64) * z / F; h = at(hm, X, z); y = HY + (CH - h) * F / z; for (j = top - 1; j >= y && j >= 0; j--) { p = j * W + x; g.m[p] = z > 4.4 ? WL : GR; g.wx[p] = X; g.wh[p] = h; gz[p] = z; top = j; } } }
  g.rim = new Uint8Array(W); for (x = 0; x < W; x++) { for (y = 0; y < H && g.m[y * W + x] === NM; y++); g.rim[x] = y; }
  for (p = 0; p < n; p++) if (g.m[p] !== NM) {
    X = g.wx[p]; z = gz[p]; h = g.wh[p]; var e = 0.02 * z + 0.01, nx = -(at(hm, X + e, z) - at(hm, X - e, z)) / (2 * e), nn = -(at(hm, X, z + e) - at(hm, X, z - e)) / (2 * e), l = MT.sqrt(nx * nx + nn * nn + 1);
    for (i = 0; i < 3; i++) {
      var v = LD[i], hv = MT.sqrt(v[0] * v[0] + v[2] * v[2]), vx = v[0] / hv, vz = v[2] / hv, hor = -1; g.t[i][p] = tone((nx * v[0] + v[1] + nn * v[2]) / l / v[1]);
      if (i === 1 && g.m[p] === WL) g.t[i][p] = nx < -0.12 ? 3 : 1;
      for (var d = 0.03; d < 3.6; d *= 1.16) { if (i === 1 && z + vz * d > 4.2) break; if (z + vz * d < 0.9) break; q = (at(bm, X + vx * d, z + vz * d) - h - 0.004) / d; if (q > hor) hor = q; }
      g.s[i][p] = hor;
    }
    x = p % W; y = p / W | 0; g.fr[p] = 0.15 + 0.75 * g.nz[(MT.floor(y * 1.6) & 63) * 256 + (x & 255)] + (g.m[p] === WL ? 0.12 : 0); if (nn > 0.5) g.fr[p] += 0.3;
    /* bottom of the pit: old ice that never saw the sun */
    q = (x - 10) / 19; r = (y - 57) / 6.4; if (q * q + r * r < 0.8) { g.fr[p] = 9; for (i = 0; i < 3; i++) { g.s[i][p] = 9; } if (y > 58 && g.nz[((y * 5) & 63) * 256 + ((x * 6) & 255)] > 0.56) { g.m[p] = IC; for (i = 0; i < 3; i++) { g.t[i][p] = 2; g.s[i][p] = -1; } } }
  }
  /* calm edges: middle value of three neighbours */
  for (i = 0; i < 3; i++) for (j = 0; j < 2; j++) { q = j ? g.t[i] : g.s[i]; var cp = q.slice(); for (p = W + 1; p < n - W - 1; p++) if (g.m[p] !== NM && g.m[p - 1] === g.m[p] && g.m[p + 1] === g.m[p]) { var va = cp[p - 1], vb = cp[p], vc = cp[p + 1]; q[p] = MT.max(MT.min(va, vb), MT.min(MT.max(va, vb), vc)); } }
  /* ---- buildings, drawn as solids with slopes ---- */
  function put(x, y, m, nx, ny, nz, ly) { if (x < 0 || x >= W || y < 0 || y >= H) return; var p = y * W + x, i, l = MT.sqrt(nx * nx + ny * ny + nz * nz) || 1; g.m[p] = m; g.ly[p] = ly || 1; g.fr[p] = m === WI || m === GL || (y > 43 && x < 62) || (m >= G1 && m <= SO) || m === FT || m === OR || m === ME || m === PD || nz > ny * 1.5 + 0.2 || ny < 0.25 ? 9 : 0.3 + 0.4 * g.nz[(y * 3 & 63) * 256 + (x * 3 & 255)]; for (i = 0; i < 3; i++) { var d = (nx * LD[i][0] + ny * LD[i][1] - nz * LD[i][2]) / l; g.t[i][p] = d < 0.05 ? 1 : d < 0.35 ? 2 : d < 0.7 ? 3 : d < 0.9 ? 4 : 5; g.s[i][p] = -1; } }
  function dome(cx, by, rx, ht, m, f) { for (var y = by - ht; y <= by; y++) for (var x = cx - rx; x <= cx + rx; x++) { var a = (x - cx) / (rx + 0.3), b = (by - y) / (ht + 0.3), q = a * a + b * b; if (q <= 1) { var mm = f ? f(x, y, a, b) : m; if (mm !== null) put(x, y, mm, a, b, MT.sqrt(1 - q)); } } }
  function box(x, y, w, h, m, ly) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) put(x + i, y + j, m, i === 0 ? -0.8 : i === w - 1 ? 0.8 : -0.1, j === 0 ? 0.8 : 0.3, 0.6, ly); }
  /* launch rail on trestles up the far wall */
  g.rail = []; for (x = 62; x <= 105; x++) { y = MT.round(31 - (x - 62) * 14 / 43); g.rail.push([x, y]); put(x, y, SL, 0, 1, 0.2); put(x, y + 1, ME, 0, -0.2, 1); if ((x - 62) % 7 === 3) for (j = y + 2; j < 60 && (g.m[j * W + x] === NM || g.m[j * W + x] === WL) && j < y + 8; j++) put(x, j, ME, 0, 0, 1); }
  /* pad */
  for (y = 34; y <= 38; y++) for (x = 101; x <= 127; x++) { q = (x - 114) / 12.5; r = (y - 36) / 2.4; l = q * q + r * r; if (l <= 1) { put(x, y, l > 0.72 ? SL : PD, 0, 1, 0.1); g.s[0][y * W + x] = -1; } }
  /* the pad is a thick block with buttresses, set in the ground; a ramp leads down from it */
  for (x = 101; x <= 127; x++) { q = (x - 114) / 12.5; y = 36 + MT.round(2.4 * MT.sqrt(MT.max(0, 1 - q * q))); for (j = 1; j <= 3; j++) { put(x, y + j, (x - 101) % 5 === 0 ? ME : HU, -0.3, -0.1, 1); for (i = 0; i < 3; i++) g.t[i][(y + j) * W + x] = (x - 101) % 5 === 0 ? 1 : 2; } }
  for (y = 37; y <= 42; y++) for (x = 101 - (y - 36) * 2; x < 104 - (y - 36); x++) if (x > 88) put(x, y, PD, 0, 1, 0.1);
  box(66, 45, 1, 1, ME); box(59, 42, 6, 4, HU); box(80, 41, 3, 3, HU);
  /* hab domes: white fronts under a thick bank of moon soil */
  function hab(cx, by, rx, ht) { return function (x, y, a, b) { if (a * 0.5 + b > 0.74 + 0.08 * MT.sin(x * 1.3)) return BK; if ((y === by - 3 || y === by - 4) && (x - cx + 61) % 5 < 2 && MT.abs(x - cx) < rx - 1) return WI; if ((x - cx + 61) % 5 === 3 && y < by) return SL; return y === by ? OR : HU; }; }
  dome(87, 43, 6, 6, HU, hab(87, 43, 6, 6)); dome(72, 46, 9, 10, HU, hab(72, 46, 9, 10)); vline(77, 32, 6, ME); dome(82, 46, 3, 5, HU, function (x, y) { return y === 46 ? OR : x > 80 && x < 84 && y > 42 ? DK : HU; });
  function vline(x, y, h, m) { for (var j = 0; j < h; j++) put(x, y + j, m, -0.5, 0.5, 0.6); }
  /* melt tank: glass cylinder between two caps */
  hl2(94, 47, 10); function hl2(x, y, n) { for (var i = 0; i < n; i++) { put(x + i, y, ME, 0, 0, 1); put(x + i, y - 1, ME, 0, 0.6, 1); } }
  box(96, 33, 6, 2, HU); box(96, 44, 6, 3, HU); box(96, 35, 6, 9, GL); for (y = 35; y < 44; y++) for (x = 96; x < 102; x++) { p = y * W + x; g.ly[p] = 3; }
  /* garden dome */
  dome(44, 46, 16, 18, GL, function (x, y, a, b) {
    var u = a / MT.sqrt(MT.max(0.02, 1 - b * b)), rib = MT.abs(MT.abs(u) - 0.36) < 0.035 || MT.abs(MT.abs(u) - 0.76) < 0.045 || y === 40 || y === 33, ed = a * a + b * b > 0.885;
    if (y >= 45) return y === 46 && (x - 28) % 4 === 1 ? OR : HU; if (ed) return RB;
    var tr = MT.abs(x - 47) < 7 ? 13.4 - (x - 47) * (x - 47) * 0.17 : 0, ti = x < 40 ? 4.5 + (x - 30) * 0.42 : x > 52 ? 6.5 - (x - 52) * 0.35 : 4, nq = hsh((x >> 1) * 7 + (y >> 1) * 31), up = 45 - y;
    if (tr && up > 7 - (x & 1) && up < tr + (hsh(x * 3.1) - 0.5) * 2) { return up > tr - 2.4 - nq ? G3 : nq > 0.45 ? G2 : G1; } if ((x === 47 || x === 46) && up <= 8 && up > 2) return SO;
    if (up < ti + (hsh(x * 5.7 + 2) - 0.5) * 2.4) return up < 2 ? SO : up > ti - 1.4 ? G3 : hsh(x * 9 + y * 3) > 0.93 ? FT : nq > 0.5 ? G2 : G1;
    return rib ? RB : GL;
  });
  for (y = 28; y < 45; y++) for (x = 28; x <= 60; x++) { p = y * W + x; if (g.m[p] === GL || g.m[p] === RB || (g.m[p] >= G1 && g.m[p] <= SO) || g.m[p] === FT) { g.m2[p] = (x - 44) % 6 === 3 ? ME : HU; g.st[p] = (45 - y) / 17; for (i = 0; i < 3; i++) g.t2[i][p] = g.t[i][p]; } }
  /* vault at the right, its front wall hides the rover */
  for (y = 43; y <= 58; y++) for (x = 101; x < 104; x++) { put(x, y, DK, 0, -1, -1); g.t[0][y * W + x] = g.t[1][y * W + x] = g.t[2][y * W + x] = 1; }
  for (y = 40; y <= 61; y++) for (x = 103; x < W; x++) {
    if (x < 107) { if (y > 40 || x > 103 && x < 106) { put(x, y, y > 58 ? ME : HU, x === 103 ? -1 : 0.1, y < 42 ? 0.8 : 0.3, x > 105 ? -0.2 : 0.6, 2); } continue; }
    q = 42 + (x > 119 ? 1 : 0) + (x > 124 ? 1 : 0) - (x > 109 && x < 116 ? 1 : 0); if (y < q) continue; i = y - q;
    j = (x - 108) % 7; put(x, y, y > 58 ? ME : y === 55 ? OR : j === 6 && i > 0 && y < 54 ? SL : y > 49 && y < 53 && j > 0 && j < 5 ? WI : HU, i < 2 ? -0.5 : -0.1, i < 2 ? 1 : i < 5 ? 0.6 : i < 8 ? 0.3 : 0.1, i < 2 ? 0.2 : 0.8, 2); if (j === 6 && i > 0 && y < 54) for (j = 0; j < 3; j++) g.t[j][y * W + x] = 1;
  }
  /* pools of lamplight, in flat steps */
  function pool2(m, cx, cy, rx, ry, a) { for (var p = 0; p < n; p++) { var dx = (p % W - cx) / rx, dy = ((p / W | 0) - cy) / ry, q = 1 - MT.sqrt(dx * dx + dy * dy); if (q > 0) m[p] = MT.max(m[p], MT.ceil(q * 5) / 5 * a); } }
  pool2(g.la, 73, 49, 24, 8, 1); pool2(g.la, 87, 46, 13, 5, 0.8); pool2(g.la, 101, 59, 22, 7, 1); pool2(g.la, 114, 37, 18, 5, 0.7); pool2(g.lb, 44, 48, 33, 10, 1);
  for (p = 0; p < n; p++) if (g.m[p] === NM || g.m[p] === WL || g.m[p] === WI) { g.la[p] = 0; g.lb[p] = 0; }
  g.sr = new Float32Array(W); for (x = 0; x < W; x++) g.sr[x] = 0.16 * wnoise(x * 0.055 + 4, 9) + 0.05 * wnoise(x * 0.2, 3);
  g.star = mkStars(130, 30, 5); g.globe = mkGlobe(84, 9.5, 3.6, 0.35, bandTex(4, [1, 0, 1, 0, 0, 1, 0, 0, 1, 0, 1, 1], 26, []));
  /* sprites: letters to materials, light on the edges for each of the three lights */
  g.rov = spr(['..kkk....................', '..kHk....................', '...m.....................', '...m...bbbbbb............', '.HHHHHHHHHHHH............', '.HHHHHHHHHHHH............', '.HHkkkkHHHHHH............', '.oooooooooooo............', '.HHHHHHHHHHHHmmmmmmmmmmm.', '.lHHHHHHHHHHHmmmmmmmmmml.', '..mmmmmmmmmmmmmmmmmmmmm..']);
  g.bed = spr(['H..........H', 'H..........H', 'HHHHHHHHHHHH', 'HHHHHHHHHHHH', '.oooooooooo.']);
  g.lan = spr(['...HHHHHHH...', '..HHHHHHHHH..', '..HHkkkHHHH..', '..HHHHHHHHH..', '..ooooooooo..', '.yyyyyyyyyyy.', '.yyyyyyyyyyy.', '.yyyymmmyyyy.', 'm..m.mmm.m..m', 'm..m.....m..m', 'mm.........mm']);
  g.far = spr(['.m......', '.m..HHHH', 'HHHHHHHH', 'HoooHHHH', 'mm.mm.mm']);
  g.box = spr(['HHoHH', 'HHoHH', 'kkkkk']);
  return g;
}
var CMAP = { H: HU, k: DK, m: ME, o: OR, b: BL, l: WI, y: GO };
function spr(R) {
  var L = [], y, x, h = R.length, w = R[0].length; function on(x, y) { return y >= 0 && y < h && x >= 0 && x < w && R[y][x] !== '.'; }
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) if (on(x, y)) { var t = on(x, y - 1), l = on(x - 1, y), r = on(x + 1, y), u = on(x, y + 1); L.push(x, y, CMAP[R[y][x]], !t || !l ? 5 : !r || !u ? 2 : 4, !t || !l ? 5 : 1, !t ? 4 : !u ? 1 : 2); }
  return new Int16Array(L);
}
function sprite(S, L, X, Y, x1, dim) { /* x1: right clip */
  var b = S.lb, q = S.li, U = S.LU, i, p, c, d; X = MT.round(X); Y = MT.round(Y);
  for (i = 0; i < L.length; i += 6) { var x = X + L[i], y = Y + L[i + 1]; if (x < clip.x0 || x >= x1 || x >= clip.x1 || y < 0 || y >= H) continue; p = (y * W + x) * 3; c = (L[i + 2] * 6 + (dim ? 1 : L[i + 3 + q])) * 3; d = (L[i + 2] * 6 + (dim ? 1 : L[i + 4 + q])) * 3; fb[p] = U[c] + (U[d] - U[c]) * b; fb[p + 1] = U[c + 1] + (U[d + 1] - U[c + 1]) * b; fb[p + 2] = U[c + 2] + (U[d + 2] - U[c + 2]) * b; }
}
/* colours of all materials in all six tones */
function mkLut(S, L, A, inn, winC) {
  var U = S.LU, m, t, j, k = 0, f = [0, 0, 0.52, 0.86, 0.95, 1.06], s = [0.72, 1, 0.5, 0, 0, 0];
  for (m = 0; m < NM; m++) for (t = 0; t < 6; t++) for (j = 0; j < 3; j++) {
    var b = MATS[m][j], v; if (m === WI) v = winC[j]; else if (m === GL || m === RB || (m >= G1 && m <= SO) || m === FT) v = b * inn[j] / 255 * (m === GL ? 0.7 : 1); else v = b / 255 * (L[j] * f[t] + A[j] * s[t]);
    U[k++] = v > 255 ? 255 : v;
  }
}
/* the ground and everything that stands still */
function ground(S, g, x0, y0, x1, y1, ly, e0, e1) {
  var i0 = S.li, bl = S.lb, U = S.LU, tA = g.t[i0], sA = g.s[i0], tB = g.t[i0 + 1], sB = g.s[i0 + 1], rB = g.t2, m0 = g.m, y, x, p, m, a, b, c, d, i, fr = S.frost, sh = S.shut, wf = S.wall, la = S.lamp, lb = S.glow, two = bl > 0.004, sp = S.shipA, sd = S.shd > 0.5 ? 1 : 0, X, v, LC = S.lc, GC = S.gc, st = g.st, FRR = g.fr, frm = S.frm, trk = S.trk;
  for (y = y0; y < y1; y++) for (x = x0; x < x1; x++) {
    p = y * W + x; m = m0[p]; if (m === NM || (ly && g.ly[p] !== ly)) continue;
    if (st[p] < sh) { m = g.m2[p]; a = rB[i0][p]; b = rB[i0 + 1][p]; } else { a = sA[p] > e0 ? 0 : tA[p]; b = sB[p] > e1 ? 0 : tB[p]; }
    if (wf > 0) { if ((m === WL ? g.wh[p] < wf * (0.17 + g.sr[x]) : wf * 1.25 - 0.08 > (x + (64 - y) * 0.6) / 166) || (g.ly[p] && wf > 0.15 + (x - 28) / 160)) { if (a > 1) a = 1; if (b > 1) b = 1; } }
    if (sp && sd) { X = x - 64 - g.wh[p] * 26 + (y - HY) * 0.35; v = X - S.shipX; if ((v > -11 && v < 11 && !(v > 3 && v < 5)) || (v > -26 && v < -15) ) { if (a > 0) a = a > 2 ? 1 : 1; if (b > 0) b = b > 2 ? 1 : 1; } }
    if (fr > FRR[p] && !(trk[x] > 0 && m === GR && (y === 57 || y === 59))) m = frm;
    c = (m * 6 + a) * 3; i = p * 3; var r0 = U[c], g0 = U[c + 1], b1 = U[c + 2]; if (two) { d = (m * 6 + b) * 3; r0 += (U[d] - r0) * bl; g0 += (U[d + 1] - g0) * bl; b1 += (U[d + 2] - b1) * bl; }
    v = g.la[p] * la; if (v > 0) { r0 += LC[0] * v; g0 += LC[1] * v; b1 += LC[2] * v; } v = g.lb[p] * lb; if (v > 0) { r0 += GC[0] * v; g0 += GC[1] * v; b1 += GC[2] * v; }
    fb[i] = r0 > 255 ? 255 : r0; fb[i + 1] = g0 > 255 ? 255 : g0; fb[i + 2] = b1 > 255 ? 255 : b1;
  }
}
function skyRows(a, b, k, n) { for (var y = 0; y < 34; y++) { var u = (MT.floor(y / 3) * 3 + 1) / 26, i; u = u > 1 ? 1 : u; u = u * u * k; var r = a[0] + (b[0] - a[0]) * u, g = a[1] + (b[1] - a[1]) * u, q = a[2] + (b[2] - a[2]) * u; for (i = y * W * 3; i < (y + 1) * W * 3; i += 3) { fb[i] = r; fb[i + 1] = g; fb[i + 2] = q; } } }
/* long streams of charged particles; they part round the base (bend) */
function streams(g, y0, y1, dr, sl, bend, c1, c2, a, th, ys) {
  var nl = ys ? g.ns : g.nl, x, y, v, yy, p, q, c; for (x = 0; x < W; x++) { var q0 = (x - 76) / 34, bd = bend * MT.exp(-q0 * q0); for (y = y0; y < y1; y++) { yy = y * (ys || 2) + x * sl + bd * (y / 24); v = nl[((yy | 0) & 63) * 256 + ((x * 0.8 - dr) & 255)]; if (v < th) continue; c = v > th + 0.16 ? c2 : c1; q = a * (v > th + 0.08 ? 1 : 0.6); if (x < 74) q *= 0.55 + 0.45 * smooth01(x, 40, 74); p = (y * W + x) * 3; fb[p] += (c[0] - fb[p]) * q; fb[p + 1] += (c[1] - fb[p + 1]) * q; fb[p + 2] += (c[2] - fb[p + 2]) * q; } }
}
/* a flat sheet of floating dust with a long wavy top */
function sheet(y0, y1, am, ph, c, a) { var x, y, p, t, q; if (a < 0.02) return; for (x = 0; x < W; x++) { t = y0 + am * (MT.sin(x * 0.045 + ph) + 0.6 * MT.sin(x * 0.11 - ph * 0.7 + 1)); for (y = MT.max(0, MT.round(t)); y < y1; y++) { q = a * (y < t + 2 ? 0.45 : y > y1 - 3 ? 0.5 : 0.85); p = (y * W + x) * 3; fb[p] += (c[0] - fb[p]) * q; fb[p + 1] += (c[1] - fb[p + 1]) * q; fb[p + 2] += (c[2] - fb[p + 2]) * q; } } }
/* the dish: a real bowl, turned about its mast */
function dish(S, cx, cy, yaw, tilt) {
  var ax = MT.sin(yaw) * MT.cos(tilt), ay = MT.sin(tilt), az = -MT.cos(yaw) * MT.cos(tilt), x, y, R = 7.4, U = S.LU, D = GEO.LD, i = S.li;
  for (y = -8; y <= 8; y++) for (x = -8; x <= 8; x++) {
    /* ray along z through (x,-y): bowl points q with q.a = |q|^2/(2f); take the nearest hit inside the rim */
    var f = 6.2, Y = -y, k = 1 / (2 * f), pa = x * ax + Y * ay, A = k * (1 - az * az), B = -2 * k * az * pa - az, Cc = k * (x * x + Y * Y - pa * pa) - pa, z = null, zs, j;
    if (MT.abs(A) < 1e-4) zs = [-Cc / B]; else { var q = B * B - 4 * A * Cc; if (q < 0) continue; q = MT.sqrt(q); zs = [(-B - q) / (2 * A), (-B + q) / (2 * A)]; if (zs[0] > zs[1]) zs.reverse(); }
    for (j = 0; j < zs.length && z === null; j++) { var d = pa + zs[j] * az, r2 = x * x + Y * Y + zs[j] * zs[j] - d * d; if (r2 <= R * R) z = zs[j]; } if (z === null) continue;
    d = pa + z * az; var nx = ax - (x - d * ax) / f, ny = ay - (Y - d * ay) / f, nz = az - (z - d * az) / f, l = MT.sqrt(nx * nx + ny * ny + nz * nz), inn = nz < 0; if (!inn) { nx = -nx; ny = -ny; nz = -nz; }
    var t0 = (nx * D[i][0] + ny * D[i][1] + nz * D[i][2]) / l, t1 = (nx * D[i + 1][0] + ny * D[i + 1][1] + nz * D[i + 1][2]) / l; t0 += (t1 - t0) * S.lb; r2 = x * x + Y * Y + z * z - d * d;
    j = r2 > R * R * 0.78 ? 5 : t0 < 0 ? 1 : t0 < 0.35 ? 2 : t0 < 0.65 ? 3 : 4; j = ((inn ? HU : ME) * 6 + j) * 3; px(cx + x, cy + y, [U[j], U[j + 1], U[j + 2]]);
  }
  j = (OR * 6 + 4) * 3; if (az < 0.3) { px(cx + ax * 6, cy - ay * 6, [U[j], U[j + 1], U[j + 2]]); px(cx + ax * 3, cy - ay * 3, lutc(S, ME, 3)); }
}
function lutc(S, m, t) { var j = (m * 6 + t) * 3, U = S.LU; return [U[j], U[j + 1], U[j + 2]]; }
function wheel(S, x, y, a) { var d = lutc(S, DK, 3), r = lutc(S, DK, 5), h = lutc(S, ME, 4), i, q; x = MT.round(x); hl(x - 1, y - 3, 3, r); hl(x - 1, y + 3, 3, r); vl(x - 3, y - 1, 3, r); vl(x + 3, y - 1, 3, r); rect(x - 2, y - 2, 5, 5, d); for (i = 0; i < 3; i++) { q = a + i * 2.094; px(MT.round(x + 2 * MT.cos(q)), MT.round(y + 2 * MT.sin(q)), h); } px(x, y, lutc(S, OR, 4)); }
/* grains: no air, so plain arcs and a slow fall */
function grain1(S, x, y, vx, vy, gy, c, g) { var P = S.P, i = S.pn; S.pn = (i + 1) % 260; P[i * 7] = x; P[i * 7 + 1] = y; P[i * 7 + 2] = vx; P[i * 7 + 3] = vy; P[i * 7 + 4] = gy; P[i * 7 + 5] = c; P[i * 7 + 6] = g || 9; }
function grains(S, dt, cols, hi) { var P = S.P, i, o; for (o = 0; o < 1820; o += 7) if (P[o + 5] >= 0) { if (hi) { if (P[o + 1] < 52) px(P[o], P[o + 1], cols[P[o + 5]], 0.9); continue; } P[o + 3] += P[o + 6] * dt; P[o] += P[o + 2] * dt; P[o + 1] += P[o + 3] * dt; if (P[o + 1] > P[o + 4] && P[o + 3] > 0) { P[o + 5] = -1; continue; } if (P[o + 1] >= 52) px(P[o], P[o + 1], cols[P[o + 5]], 0.9); } }
function fan(S, x, y, n, v, c) { for (var i = 0; i < n; i++) { var a = (i + MT.random()) / n * 2 - 1, u = v * (0.5 + 0.5 * MT.random()); grain1(S, x, y - 1, a * u * 0.75, -u * (1 - 0.3 * MT.abs(a)), y + 1 - (i & 1) * 2 - MT.random() * 3, c, 9); } }
/* mode of the rover per scene */
var MODE = ['haul', 'sun', 'foil', 'bank', 'crawl', 'peek', 'hide', 'sweep', 'grind', 'ride', 'still', 'hide'], TILT = [0.5, 0.6, 0.15, 0.5, 0.5, -0.4, 0.95, 0.95, 0.3, 0.5, 0.5, 0.95], FLY = [1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0], AWAY = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1], RAIL = [1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0], SHUT = [0, 0, 0, 0, 0, 0.3, 1.05, 0.62, 0, 0, 0, 1.05], LAMP = [0, 0.15, 0, 0.35, 0.6, 0.2, 0.7, 0, 0.2, 0, 0, 0.6], SPOTS = [[52, 34], [78, 57], [34, 33], [92, 52], [64, 40], [24, 32]];
function rover(S, md, dt, first) {
  var R = S.R, to = R.x, dig = 0, arm = 0, sp = 6, tip = 0, foil = 0, wing = 0, q;
  if (md === 'haul') {
    if (R.ph === 0) { to = 32; if (MT.abs(R.x - 32) < 0.3) { arm = 1; if (R.arm > 0.95) { dig = 1; R.load += dt / 9; } if (R.load >= 1) { R.load = 1; R.ph = 1; } } else if (R.arm > 0.05 && MT.abs(R.x - 32) > 3) to = R.x; }
    else if (R.ph === 1) { if (R.arm > 0.05) to = R.x; else { to = 74; if (R.x > 73.7) R.ph = 2; } }
    else { tip = 1; to = R.x; if (R.tip > 0.95) R.load = MT.max(0, R.load - dt / 2.6); if (R.load <= 0) { R.tip2 = 1; tip = 0; if (R.tip < 0.05) R.ph = 0; } }
  } else {
    if (md === 'foil') { to = 56; foil = MT.abs(R.x - 56) < 0.5 ? 1 : 0; }
    if (md === 'bank') { to = 80; if (MT.abs(R.x - to) < 0.5) { arm = 0.75; dig = R.arm > 0.7 ? 2 : 0; } }
    if (md === 'peek') to = 97; if (md === 'hide') to = 117;
    if (md === 'sweep') { arm = 0.9; sp = 4; if (R.x < 38) R.dir = 1; if (R.x > 72) R.dir = -1; to = R.dir > 0 ? 73 : 37; dig = 3; R.load = MT.min(1, R.load + dt / 40); }
    if (md === 'grind') { to = 32; if (MT.abs(R.x - to) < 0.5) { arm = 1; dig = R.arm > 0.95 ? 4 : 0; R.load = MT.min(1, R.load + dt / 20); } }
    if (md === 'sun') { /* by day it runs on its sun panel: when the station's shadow falls on it, it stops; at night it keeps to the station's light */
      if (S.d > 1.5) { sp = 4; to = S.shq > 0 ? clamp(S.shipX * 0.42 + 40, 34, 73) : R.x; } else { sp = 5; wing = 1; if (R.x < 36) R.dir = 1; if (R.x > 72) R.dir = -1; to = R.dir > 0 ? 73 : 35; q = R.x - 40 - S.shipX; R.dk = S.shq > 0 && q > -26 && q < 11 ? 1 : 0; if (R.dk) to = R.x; }
    }
    if (md === 'crawl') { sp = 2.5; if (R.x < 36) R.dir = 1; if (R.x > 72) R.dir = -1; to = R.dir > 0 ? 73 : 35; }
    if (md === 'ride') { sp = 5; if (R.x < 36) R.dir = 1; if (R.x > 72) R.dir = -1; to = R.dir > 0 ? 73 : 35; }
    if (md === 'still') to = 58; if (md !== 'sweep' && md !== 'grind') R.ph = R.load > 0.5 ? 1 : 0; else R.ph = R.load > 0.9 ? 1 : 0;
  }
  if (R.x > 104 && S.door > 0.05 || S.door > 0.05 && to > 78 && R.x > 74 && R.x < 104) to = R.x; if (R.wing > 0.05 && md === 'hide' || R.wing > 0.05 && md === 'peek') to = R.x; R.wing += clamp(wing - R.wing, -dt / 2.5, dt / 2.5); if (R.foil > 0.05 && !foil || R.tip > 0.05 && md !== 'haul') to = R.x;
  if (first) { R.x = to; R.arm = arm; R.foil = foil; R.wing = wing; if (md === 'haul') { R.arm = 1; R.load = 0.35; } }
  var v = clamp(to - R.x, -1, 1) * sp; R.v += clamp(v - R.v, -5 * dt, 5 * dt); if (MT.abs(to - R.x) < 0.25) R.v *= 0.8; R.x += R.v * dt; R.a += R.v * dt / 3;
  R.arm += clamp(arm - R.arm, -dt / 1.6, dt / 1.6); R.tip += clamp(tip - R.tip, -dt / 1.8, dt / 1.8); R.foil += clamp(foil - R.foil, -dt / 3, dt / 3); if (dig || R.arm > 0.6) R.dr -= dt * 5; R.dig = dig;
}
function drawRover(S, g, dt) {
  var a, hh, dy, R = S.R, X = MT.round(R.x), Y = 43, i, q, c; if (X > 113) return;
  /* near-side shadow */
  var d = S.li + S.lb, c0 = lutc(S, S.frost > 0.6 && S.frm === FR ? FR : GR, 0), len = d < 1 ? 9 + 14 * d : d < 1.5 ? 20 : 3; for (i = 0; i < 4; i++) { q = X + 2 + (d < 1 ? i : i * 3); for (var x = q; x < X + 24 + len - i * 2; x++) if (x < 104) { c = (58 + i) * W + x; if (GEO.m[c] !== IC) px(x, 58 + i, c0); } }
  /* arm and drum */
  var an = lerp(2.75, 3.62, R.arm), sx = X + 2, sy = Y + 7, ex = sx - 8.5 * MT.cos(an - PI) , ey = sy - 1 - 9 * MT.sin(PI - an) + 0; ey = MT.min(ey, 56.5); var m = lutc(S, ME, 4); line(sx, sy, ex, ey, m); line(sx, sy + 1, ex, ey + 1, lutc(S, ME, 2)); ex = MT.round(ex); ey = MT.round(ey);
  rect(ex - 1, ey - 2, 3, 5, lutc(S, GO, 4)); rect(ex - 2, ey - 1, 5, 3, lutc(S, GO, 3)); px(MT.round(ex + 1.6 * MT.cos(R.dr)), MT.round(ey + 1.6 * MT.sin(R.dr)), lutc(S, DK, 1)); px(MT.round(ex - 1.6 * MT.cos(R.dr)), MT.round(ey - 1.6 * MT.sin(R.dr)), lutc(S, DK, 1)); R.ex = ex; R.ey = ey;
  sprite(S, g.rov, X, Y, 128);
  /* bed with ice: it tips over its rear edge */
  q = MT.round(R.tip * 4); var bx = X + 13; if (R.load > 0.05) { c = lutc(S, S.dirty > 0.5 ? SL : IC, 4); i = MT.max(1, MT.round(R.load * 4)); for (x = 1; x < 11; x++) { hh = MT.max(0, i - (x < 2 || x > 9 ? 1 : 0) - (x * 7 % 3 === 0 ? 1 : 0)), dy = MT.round(q * (11 - x) / 11); vl(bx + x, Y + 5 - hh - dy, hh + 1, c); if (x % 3 === 1 && hh) px(bx + x, Y + 5 - hh - dy, lutc(S, FR, 5)); } }
  for (i = 0; i < g.bed.length; i += 6) { x = g.bed[i]; dy = MT.round(q * (11 - x) / 11); px(bx + x, Y + 3 + g.bed[i + 1] - dy, lutc(S, g.bed[i + 2], g.bed[i + 3 + (d > 0.5 ? d > 1.5 ? 2 : 1 : 0)])); }
  if (R.foil > 0.02) { q = MT.round(R.foil * 13); vl(X + 8, Y + 3 - q, q, m); var fh = MT.round(R.foil * 10); rect(X + 5, Y + 3 - q, 8, fh, lutc(S, GO, 4)); vl(X + 5, Y + 3 - q, fh, lutc(S, GO, 5)); for (i = 0; i < fh; i++) { x = (i + S.t * 3) % 10; if (x < 3) hl(X + 6, Y + 3 - q + i, 6, S.teal, 0.55); } }
  if (R.wing > 0.02) { q = MT.round(R.wing * 7); vl(X + 9, Y + 3 - q, q, m); vl(X + 10, Y + 3 - q, q, m); var wl = MT.round(4 + 7 * R.wing); for (i = -wl; i <= wl; i++) { hh = Y + 2 - q - (i < -4 ? 0 : i < 4 ? 1 : 2) * (R.wing > 0.6 ? 1 : 0); for (x = 0; x < 4; x++) px(X + 10 + i, hh + x - 2, x === 0 ? lutc(S, HU, R.dk ? 1 : 5) : (i + 12) % 4 === 0 || x === 3 ? lutc(S, IC, R.dk ? 1 : 3) : lutc(S, BL, R.dk ? 1 : 5)); } if (R.dk) { px(X, Y + 9, '#fff0c0'); px(X + 24, Y + 9, '#fff0c0'); halo(X - 1, Y + 9, 4, '#ffe0a0', 0.5); halo(X + 25, Y + 9, 4, '#ffe0a0', 0.5); } }
  q = S.frost; if (q > 0.3) { c = lutc(S, S.frm, S.li + S.lb > 0.7 ? 4 : 5); hh = S.sc === 9 && q > 0.7 ? 2 : 1; for (x = 0; x < 12; x++) if (x < 14 * q) { vl(X + 1 + x, Y + 4 - (x > 1 && x < 11 ? hh : 1), x % 5 === 2 ? hh + 1 : hh, c); if (S.sc === 9 && q > 0.7) px(X + 13 + x, Y + 2 - (x % 4 ? 1 : 0), c); } if (S.frm === SL) for (x = 1; x < 24; x += 3) vl(X + x, Y + 10, MT.round((1 + x % 4) * MT.min(1, q * 2)), lutc(S, IC, 3)); }
  if (S.fog > 0.05) { a = S.fog * (MT.sin(S.t * 2.4) > 0 ? 1 : 0.3); px(X + 3, Y - 1, '#ffb040', a); px(X + 4, Y - 1, '#ffb040', a); halo(X + 3, Y - 1, 7, '#ffa030', 0.7 * a); }
  rect(X + 4, 53, 17, 4, lutc(S, DK, 1));
  for (i = 0; i < 3; i++) wheel(S, X + 4 + i * 8, 56, R.a + i);
}

W3.add({
  id: 'moonbase', name: 'Moon Base',
  how: 'A working robot base in a big crater on our Moon, with nobody there. Hard shadows creep over silver ground under a black sky. A white six-wheeled rover digs ice in a pit that never sees the sun, throws it into its bed in slow arcs and brings it to the melt tank; the dish turns, a lander comes and goes on its pad, a rail on the far wall shoots containers into space, a second rover crosses the rim, a meteorite throws up a clean fan of dust. The garden dome is the only green. Partly: a space station passes and its hard shadow sweeps the base. Windy: solar wind glows and parts round the base while the rover holds up a collecting foil. Cloudy: the crater wall shades the floor. Fog: charged dust floats in flat sheets. Rain and downpour: light and heavy showers of grit from space. Hail: ice pellets from a comet. Sleet: the rover grinds dirty ice. Snow: vapour from the pit freezes and falls as frost. Lightning: charged dust glows over the rim with small sparks. Storm: a solar storm, everything shut and in shelter.',
  ev: [],
  draw: function (ctx, o) {
    var c, k = wk(ctx, o), g = geo(), S = ctx.st.sp_moon, dt = k.dt, t = k.t, i, j, x, y, q, a, first = !S;
    if (!S) S = ctx.st.sp_moon = { sink: 1e-9, cov: 1e-9, shq: 1e-9, fog: 1e-9, v: new Float64Array(12), w: new Float64Array(12), LU: new Float32Array(NM * 18), P: new Float32Array(1820).fill(-1), pn: 0, trk: new Float32Array(W), sc: 0, since: 1e-9, d: 1e-9, t: 1e-9, li: 0, lb: 1e-9, frost: 1e-9, frm: FR, shut: 1e-9, wall: 1e-9, lamp: 1e-9, glow: 1e-9, lc: [0, 0, 0], gc: [0, 0, 0], shipA: 1e-9, shipX: 1e-9, teal: [0, 0, 0], door: 1e-9, dirty: 0, dr: 1e-9, ev: 6 + 1e-9, ln: 1e-9, lnb: 1e-9, tank: 0.75, acc: 1e-9, pits: [], sk: [], strike: 1e-9, ps: 0, dish: 0.7, dt2: 0.5, foun: 1e-9, com: 1e-9, cur: 1e-9, R: { x: 32 + 1e-9, v: 1e-9, a: 1e-9, arm: 1e-9, dr: 1e-9, load: 0.4, tip: 1e-9, foil: 1e-9, wing: 1e-9, dk: 0, ph: 0, dir: 1, dig: 0, ex: 0, ey: 0, tip2: 0 } };
    var sc = o.page && IX[o.page] !== undefined ? IX[o.page] : k.wx === 'clear' ? (k.wind > (S.sc === 2 ? 16 : 20) ? 2 : 0) : k.wx === 'cloudy' ? 3 : k.wx === 'rain' ? 5 : k.wx === 'snow' ? 9 : 11, tg = o.tod === 'dusk' ? 1 : o.tod === 'night' ? 2 : 0;
    if (first) { S.v[sc] = 1; S.sc = sc; S.d = tg + 1e-9; } if (sc !== S.sc) { S.sc = sc; S.since = 1e-9; } S.since += dt; S.t += dt; S.ev += dt;
    var w = S.w, sum = 1e-7; for (i = 0; i < 12; i++) { S.v[i] = clamp(S.v[i] + (i === sc ? 1 : -1) * dt / 9, 0, 1); q = S.v[i]; w[i] = q * q * (3 - 2 * q); sum += w[i]; } for (i = 0; i < 12; i++) w[i] /= sum;
    S.d += clamp(tg - S.d, -dt / 9, dt / 9); var dd = S.d < 1 ? smooth01(S.d, 0, 1) : 1 + smooth01(S.d, 1, 2), D = MT.max(0, 1 - dd), N = MT.max(0, dd - 1), Us = 1 - D - N; S.li = dd >= 1 ? 1 : 0; S.lb = dd - S.li; if (S.li === 0) S.lb = smooth01(S.lb, 0.35, 1);
    var tw = [D, Us, N];
    function eas(key, to, up, dn) { S[key] = first ? to + 1e-9 : S[key] + clamp(to - S[key], -dt / dn, dt / up); return S[key]; }
    function pal(n) { var r = 1e-7, gg = 1e-7, b = 1e-7, i, j, c, m; for (i = 0; i < 12; i++) if (w[i] > 0.001) for (j = 0; j < 3; j++) if (tw[j] > 0.001) { c = PAL[i][j][n]; m = w[i] * tw[j]; r += c[0] * m; gg += c[1] * m; b += c[2] * m; } return [r, gg, b]; }
    function k3(d, u, n) { d = C(d); u = C(u); n = C(n); return [d[0] * D + u[0] * Us + n[0] * N, d[1] * D + u[1] * Us + n[1] * N, d[2] * D + u[2] * Us + n[2] * N]; }
    function sm(T) { var r = 1e-7, i; for (i = 0; i < 12; i++) r += T[i] * w[i]; return r; }
    var top = pal(0), low = pal(1), L = scl(pal(2), 1 - 0.14 * N), A = pal(3), late = first || S.since > 4; WFLOOR = 0.2 * D + 0.2 * Us + 0.17 * N;
    /* solar storm: slow red pulse of the warning lamps; sparks of charged dust from a fixed list */
    var pul = 0.5 + 0.5 * MT.sin(S.t * 2.6), sp = (S.t + 1) % 6.4, si = MT.floor((S.t + 1) / 6.4) % 4, fla = w[10] < 0.05 ? 0 : w[10] * smooth01(sp, 0, 0.3) * (1 - smooth01(sp, 0.7, 2.2));
    if (fla > 0) { L = mix(L, '#f4e8ff', fla * 0.25); A = mix(A, '#b898ff', fla * 0.3); }
    S.shd = 1 - N; S.fog = w[4];
    /* what the machines do */
    var ec = S.ev % 64; eas('shut', MT.max(SHUT[sc], sc < 2 && ec > 40 && ec < 47 ? 0.95 : 0), 4.5, 5.5); eas('door', MODE[sc] === 'hide' && S.R.x > 113 ? 1 : 0, 2, 2); if (first && MODE[sc] === 'hide') S.door = 1;
    eas('wall', sc === 3 ? 1 : 0, 9, 9); eas('frost', sc === 9 ? 1 : sc === 7 ? 0.42 : sc === 8 ? 0.5 : 0, 13, 11); S.frm = S.frost < 0.02 ? (sc === 8 ? SL : FR) : S.frm; if (sc === 9 || sc === 7) S.frm = FR; if (sc === 8 && w[8] > 0.6) S.frm = SL; S.dirty = sc === 8 ? 1 : 0;
    eas('foun', sc === 9 ? 1 : 0, 6, 5); eas('com', sc === 7 ? 1 : 0, 10, 8); eas('cur', sc === 10 ? 1 : 0, 9, 8);
    if (first) S.shq = sc === 1 ? 9 : 0; if (S.shq > 0 || sc === 1) S.shq += dt * (sc === 1 ? 1 : 2.2); if (S.shq >= 26) S.shq = 0; q = S.shq; S.shipA = q > 0 ? 1 : 0; /* a pass once begun is flown to its end */ S.shipX = -90 + q * 8; var shx = -10 + q * 5.75;
    q = clamp(N * 1 + Us * 0.75 + D * sm(LAMP), 0, 1); S.lamp = q * (0.6 - 0.22 * N) * (1 - 0.8 * w[10]); S.lc = mix(k3('#ffb45c', '#ffb45c', '#ffd0a4'), '#ff4838', w[11] * 0.7); S.glow = (N + Us * 0.6 + D * w[4] * 0.4) * (1 - S.shut) * (1 - 0.6 * w[10]) * (0.42 - 0.14 * N); S.gc = k3('#a0ffc8', '#b0ffb8', '#7cf0b0');
    var win = mix(k3('#ffd888', '#ffcc70', '#ffd078'), '#ff5040', w[11] * 0.65); win = mix(win, scl(A, 0.6), w[10] * 0.8); var inn = mix(k3('#ffffff', '#f4ecc8', '#dcf0d0'), low, 0.08); inn = scl(inn, 1 - 0.42 * w[10]);
    mkLut(S, L, A, inn, win); S.teal = k3('#7cffe0', '#a8ffb0', '#60ffe0');
    rover(S, MODE[sc], dt, first); var R = S.R; if (R.tip2) { R.tip2 = 0; S.tank = 1; } S.tank = MT.max(0.25, S.tank - dt * 0.008);
    for (i = 0; i < W; i++) if (S.trk[i] > 0) S.trk[i] -= dt / 40; if (MT.abs(R.v) > 0.3 && R.x < 104) for (i = 0; i < 3; i++) { x = MT.round(R.x) + 4 + i * 8; if (x < W) S.trk[x] = 1; }
    if (first && sc === 9) for (x = 36; x < 98; x++) S.trk[x] = 0.8;

    /* ---------- sky ---------- */
    skyRows(top, low, 1);
    a = sm([1, 0.9, 0.7, 0.8, 0.35, 0.8, 0.5, 0.8, 0.8, 0.6, 0.5, 0.3]) * (0.25 * D + 0.55 * Us + N); for (i = 0; i < g.star.length; i++) { q = g.star[i]; x = D * 0.8 + Us * 0.4; if (q.b * 1.02 - 0.45 < x * 0.55) continue; px(q.x, q.y, q.c > 0.7 ? '#ffe0b8' : '#e4ecff', a * q.b * (0.8 + 0.2 * MT.sin(t * 0.8 + q.p)) * (q.x < 62 && q.y < 18 ? 0.55 : 1)); if (q.big && N > 0.5 && q.x > 62) px(q.x + 1, q.y, '#c8d8ff', a * 0.4); }
    if (N > 0.02) milky(g, N * sm([0.5, 0.4, 0.2, 0.35, 0.1, 0.3, 0.15, 0.3, 0.3, 0.2, 0.1, 0]));
    if (Us > 0.02) { /* the sun stands on the rim, with its pale corona */ a = Us * (1 - w[3] * 0.85) * (1 - w[4] * 0.4); y = 17 + MT.round((D + N) * 9); corona(34, y, k3('#fff0c0', w[11] > 0.5 ? '#ff7040' : '#ffd890', '#ffc080'), a * 0.55, S.t); aaDisc(34, y, 2.6, '#fffbe8', Us * (1 - w[3])); }
    if (w[2] > 0.01) streams(g, 1, 30, S.t * 26, 0.08, -11, k3('#1c8c84', '#4c9c5c', '#14847c'), k3('#8cffe4', '#e4f890', '#68f8d8'), w[2] * 0.75, 0.55);
    if (w[11] > 0.01) { streams(g, 0, 30, S.t * 46, -0.36, 0, k3('#b83030', '#d83c14', '#a02038'), k3('#ff8c5c', '#ffb050', '#f0606c'), w[11] * 0.7, 0.5, 1.1); }
    if (S.com > 0.01) comet(90 + (1 - S.com) * 50 + MT.sin(S.t * 0.05), 6 + (1 - S.com) * -4, k3('#a0e0ff', '#ffe8c0', '#a8dcff'), S.t);
    if (S.cur > 0.01) curtain(S, g, k3('#8c68e0', '#b04494', '#6840c0'), k3('#d8c0ff', '#ff9cc0', '#a888ff'), fla, si);
    q = [k3('#3c78d8', '#3c68b8', '#4c8cf0'), k3('#b8d4f4', '#b0b8dc', '#c4dcff')]; drawGlobe(g.globe, q, mix(top, '#1c3060', 0.35), [-0.8 * D - 0.85 * Us - 0.15 * N, 0.05 * D + 0.35 * Us - 0.15 * N, 0.75 * D + 0.1 * Us + 1 * N], S.t * 0.25, null, 0.05);
    if (S.shipA > 0.01) station(S, shx, 4, N, t);
    /* the second rover, far away on the rim */
    var rc = (S.ev + 34) % 64; if (first) S.ps = 1; if (rc < 0.1) S.ps = sc < 4 || sc > 7 && sc < 10 ? 1 : 0; if (rc < 32 && S.ps) { x = 103 - rc * 1.5; q = 99; for (i = 1; i < 7; i++) q = MT.min(q, g.rim[MT.round(x) + i]); sprite(S, g.far, x, q - 4 + 6 * (1 - smooth01(rc, 0, 3.5) + smooth01(rc, 28, 32)), 128); }

    /* ---------- the crater ---------- */
    var cre = 0.5 + 0.5 * MT.sin(S.t * TAU / 80 + 1), e0 = lerp(lerp(0.24, 0.5, cre), 0.1, MT.min(1, S.d)), e1 = lerp(lerp(0.13, 0.24, cre), 0.05, clamp(S.d - 1, 0, 1)); if (S.li) { e0 = e1; e1 = lerp(0.95, 0.8, cre); }
    ground(S, g, 0, 12, W, H, 0, e0, e1);
    if (S.shipA && N > 0.02) { pool(shx - 14, 46, 24, 7, '#dce8ff', 0.5 * N * smooth01(S.shq, 0, 4) * (1 - smooth01(S.shq, 22, 26))); }
    /* fresh craters of the grit showers, cooling */
    for (i = S.pits.length - 1; i >= 0; i--) { q = S.pits[i]; q[2] -= dt; if (q[2] <= 0) { S.pits.splice(i, 1); continue; } a = MT.min(1, q[2] / 3); hl(q[0] - 1, q[1], 3, lutc(S, GR, 0), a); hl(q[0] - 1, q[1] + 1, 3, lutc(S, GR, 5), a); if (q[3]) hl(q[0] - 1, q[1], 3, '#ff9c50', clamp((q[2] - 4) / 4, 0, 1)); }
    if (S.strike > 0) { S.strike -= dt; q = SPOTS[S.si || 0]; rays(S, q[0], q[1], MT.min(1, S.strike / 12)); }
    /* garden: a grow lamp glides over the beds */
    if (S.shut < 0.6) { x = MT.round(44 + 9 * MT.sin(S.t * 0.33)); hl(x - 2, 34, 5, '#ffffff', 0.95 * (1 - S.shut)); beam(x, g, 0.3 * (1 - S.shut)); }
    /* melt tank */
    q = MT.round(9 * S.tank); for (y = 44 - q; y < 44; y++) hl(97, y, 4, mix(lutc(S, WA, 4), '#50c8ff', 0.35)); if (q) hl(97, 44 - q, 4, '#d8f8ff'); for (i = 0; i < 2; i++) { y = 43 - ((S.t * 2.2 + i * 4) % 9); if (y > 44 - q) px(98 + i * 2 - (S.t * 0.3 & 1), y, '#d8f8ff', 0.8); }
    if (sc === 8 || S.frost > 0.2 && S.frm === SL) { a = clamp(S.frost * 2.2, 0, 1); for (i = 0; i < 5; i++) { q = MT.round([3, 5, 2, 4, 3][i] * a); vl(96 + i + (i > 2 ? 1 : 0), 35, q, lutc(S, IC, 4)); } for (i = 0; i < 6; i++) { q = MT.round([2, 4, 3, 5, 2, 3][i] * a); vl(105 + i * 4 - (i ? 1 : 0), 47, q, lutc(S, IC, 4)); } }
    /* hatch of the ice intake */
    hl(99, 59, 5, lutc(S, ME, 2)); hl(100, 59, 3, '#58c8ff', 0.5 + 0.4 * R.tip);
    /* dish */
    eas('dt2', TILT[sc], 7, 7); eas('sink', sc === 11 ? 1 : 0, 7, 7); q = sc === 1 ? (S.shq > 0 ? MT.atan((shx - 14) / 34) : 1) : sc === 2 ? -1.1 : sc === 8 || sc === 10 || sc === 5 ? 0.75 : sc === 6 || sc === 7 || sc === 11 ? 0.4 : 1.2 * MT.sin(S.t * 0.16 + 0.5); if (first) S.dish = q; S.dish += clamp(q - S.dish, -0.28 * dt, 0.28 * dt); y = 23 + MT.round(S.sink * 5); rect(13, y - 1, 3, 34 - y, lutc(S, ME, 3)); vl(15, y - 1, 34 - y, lutc(S, ME, 1)); hl(12, 33, 6, lutc(S, HU, 2)); dish(S, 14, y, S.dish, S.dt2);
    if (w[7] > 0.3 || w[9] > 0.3) { a = MT.max(w[7], w[9]); q = w[7] > w[9]; x = 14 + MT.round(4 * MT.sin(S.dish) * MT.cos(S.dt2)); i = y - MT.round(4.4 * MT.sin(S.dt2)); c = lutc(S, FR, 5); if (q) { hl(x - 4, i, 9, c, a); hl(x - 3, i - 1, 6, c, a); if (a > 0.7) hl(x - 1, i - 2, 3, c); } }
    if (S.frm === SL && S.frost > 0.2) for (i = 0; i < 4; i++) vl(10 + i * 3, y - 1 + (i % 2), MT.round([4, 6, 3, 5][i] * MT.min(1, S.frost * 2.2)), lutc(S, IC, 4));
    /* rail launch: the container runs up the track and away into space */
    rail(S, g, dt, sc, first);
    lander(S, g, dt, sc, first, e0);
    /* small lights */
    lights(S, g, w, pul, D, fla, sc);
    if (w[2] > 0.02) { q = S.teal; a = w[2] * (0.6 + 0.4 * pul); halo(77, 31, 4, q, 0.5 * a); hl(75, 31, 5, q, a); px(74, 30, q, a); px(80, 30, q, a); }

    /* ---------- things that fly, fall and float ---------- */
    var fogC = mix(pal(1), k3('#ffffff', '#ffdcd0', '#c4e0f0'), 0.72), v = w[4];
    if (v > 0.01) { sheet(17, 27, 2.4, S.t * 0.16, mix(fogC, low, 0.35), v * 0.75); sheet(28, 38, 2.6, -S.t * 0.2 + 3, fogC, v * 0.95); sheet(42, 53, 2.4, S.t * 0.24 + 2, fogC, v * 0.95); }
    weather(S, g, dt, sc, w, L, A, late, R);
    S.gcol = [lutc(S, GR, 5), lutc(S, IC, 5), lutc(S, SL, 3), [255, 255, 255], lutc(S, GR, 3), mix(L, '#ffffff', 0.5)]; grains(S, dt, S.gcol, 0);
    if (R.x < 114) { if (N + Us > 0.3 || w[4] > 0.3) headlight(R, clamp(N + Us * 0.7 + w[4], 0, 1) * (1 - w[10]), w[4]); drawRover(S, g, dt); ground(S, g, 104, 40, W, 62, 2, e0, e1); }
    if (S.door > 0.01) { q = MT.round(S.door * 16); for (y = 0; y < q; y++) hl(101, 43 + y, 2, (y >> 1) % 2 ? lutc(S, OR, 3) : lutc(S, SL, 3)); }
    work(S, R, dt);
    if (v > 0.01) { sheet(57, 64, 1.8, -S.t * 0.28 + 4, fogC, v * 0.95); for (i = 0; i < 26; i++) { y = 60 - (S.t * (1.2 + i % 3 * 0.5) + i * 7.3) % 34; px(i * 37 % 128 + 2 * MT.sin(S.t * 0.2 + i), y, '#ffffff', v * 0.55 * smooth01(y, 26, 34)); } }
    if (w[11] > 0.01) streams(g, 54, 64, S.t * 60, 0.1, 0, k3('#8c3040', '#b03818', '#702038'), k3('#e88868', '#ff9850', '#c85868'), w[11] * 0.45, 0.56);
    grains(S, 0, S.gcol, 1);
  }
});
function milky(g, a) { var x, y, v; for (x = 56; x < W; x++) for (y = 0; y < 24; y++) { v = 1 - MT.abs(y - 24 + (x - 56) * 0.36) / 7; if (v > 0) { v *= 0.4 + g.nz[((y * 2) & 63) * 256 + (x * 2 & 255)]; if (v > 0.35) px(x, y, '#90a0e8', a * (v > 0.75 ? 0.5 : 0.28)); } } }
function corona(cx, cy, c, a, t) { var x, y; for (y = -13; y < 9; y++) for (x = -24; x <= 24; x++) { var r = MT.sqrt(x * x + y * y * 2.2), an = MT.atan2(y * 1.5, x), q = 1 - r / (17 + 5 * MT.sin(an * 3 + 1) + 2 * MT.sin(an * 5 + t * 0.15)); if (q > 0) px(cx + x, cy + y, c, a * MT.ceil(q * 5) / 5 * q); } }
function pool(cx, cy, rx, ry, c, a) { var x, y; c = C(c); for (y = -ry; y <= ry; y++) for (x = -rx; x <= rx; x++) { var q = x * x / (rx * rx) + y * y / (ry * ry); if (q < 1) px(cx + x, cy + y, c, q < 0.55 ? a : a * 0.6); } }
function comet(x, y, c, t) { var i, h, j; for (i = 0; i < 30; i++) { h = 1 + i * 0.1; for (j = -MT.floor(h); j <= h; j++) px(x + 2 + i, y + i * 0.18 + j, c, 0.75 * (1 - i / 30) * (MT.abs(j) > h * 0.6 ? 0.5 : 1)); } rect(x - 1, y - 1, 4, 3, '#ffffff'); px(x - 2, y, c); }
/* charged dust over the far rim: one ragged luminous band, with small sparks between the peaks */
function curtain(S, g, c1, c2, fla, si) {
  var x, y, a = S.cur, nz = g.nz, h, T = [106, 110, 76, 114][si]; for (x = 0; x < W; x++) { h = (6 + 11 * nz[(20 << 8) + ((x + S.t * 1.2) & 255)] + 2 * nz[(41 << 8) + ((x * 5) & 255)]) * a; h *= 0.72 + 0.28 * smooth01(x, 40, 80); for (y = 0; y < h; y++) { var q = MT.exp(-(x - T) * (x - T) / 500) * fla; px(x, g.rim[x] - 1 - y, y < h * 0.4 ? c2 : c1, (y > h - 3 ? 0.35 : 0.7) * 0.7); if (q > 0.01) px(x, g.rim[x] - 1 - y, c2, q * (y > h - 3 ? 0.4 : 0.75)); } }
  if (fla > 0.45) { /* a thin crooked spark, from one height to the next */
    var P0 = [[94, 119], [98, 123], [66, 86], [103, 125]][si], J = [0, 2, 1, 4, 3, 5, 3, 4, 2, 3, 1, 2, 0], n = 12, px0 = P0[0], py0 = g.rim[px0] - 2, j; for (j = 1; j <= n; j++) { var X = MT.round(P0[0] + (P0[1] - P0[0]) * j / n), Y = MT.round(g.rim[P0[0]] - 2 + (g.rim[P0[1]] - g.rim[P0[0]]) * j / n) - J[(j + si) % 12 === 0 ? 0 : j === n ? 0 : (j + si) % 12]; line(px0, py0, X, Y, '#ffffff', fla); if (j === 7) { line(X, Y, X + 2, Y - 3, '#e8dcff', fla * 0.8); line(X + 2, Y - 3, X + 3, Y - 4, '#e8dcff', fla * 0.6); } px0 = X; py0 = Y; }
  }
}
/* the space station that passes in front of the sun */
function station(S, x, y, N, t) { var h = lutc(S, HU, 5), s = lutc(S, ME, 4), b = lutc(S, BL, 5), l = lutc(S, IC, 4), i; x = MT.round(x); for (i = 0; i < 4; i++) { var X = x + [-11, -7, 5, 9][i]; rect(X, y - 3, 3, 7, b); vl(X, y - 3, 7, l); } hl(x - 11, y, 23, h); rect(x - 3, y - 2, 7, 4, h); hl(x - 3, y + 2, 7, s); hl(x - 2, y, 5, '#ffd070'); vl(x, y - 3, 1, s); if (MT.sin(t * 2.2) > 0.2) px(x, y + 3, '#ff5048'); }
/* bright rays of a fresh strike, fading */
function rays(S, x, y, a) { var c = lutc(S, FR, 5), i; hl(x - 2, y, 5, lutc(S, GR, 0), a); hl(x - 2, y + 1, 5, c, a); for (i = 0; i < 7; i++) { var q = -2.9 + i * 0.95; line(x + 4 * MT.cos(q), y + 1.6 * MT.sin(q), x + (8 + i % 3 * 2) * MT.cos(q), y + (3 + i % 3) * MT.sin(q), c, a * 0.6); } }
function beam(x, g, a) { for (var y = 35; y < 45; y++) for (var i = -2 - ((y - 35) >> 2); i <= 2 + ((y - 35) >> 2); i++) { var m = g.m[y * W + x + i]; if (m >= G1 && m <= G3 || m === GL) px(x + i, y, '#fffbd0', a); } }
function rail(S, g, dt, sc, first) {
  S.rl = S.rl === undefined ? 0 : S.rl; var u = S.rl; if (u < 14 || RAIL[sc] || u > 14.05) S.rl += dt; if (S.rl > 40) S.rl = 0; u = S.rl; var n = g.rail.length, q, p, i;
  if (u < 18) { p = g.rail[2 + MT.round(MT.min(1, u / 6) * 4)]; sprite(S, g.box, p[0] - 2, p[1] - 3, 128); if (u > 14) for (i = 0; i < n; i += 4) if (i / n < (u - 14) / 3.6) px(g.rail[i][0], g.rail[i][1], '#8cf0ff'); }
  else { q = (u - 18); q = 6 + q * q * 34; if (q < 90) { i = MT.round(q); p = i < n ? g.rail[i] : [62 + i, 31 - i * 14 / 43]; if (p[0] < 134) { sprite(S, g.box, p[0] - 2, p[1] - 3, 128); for (i = 1; i < 7; i++) px(p[0] - 2 - i, p[1] - 1 + i * 0.33, '#a8f4ff', 0.8 - i * 0.1); } } }
}
function lander(S, g, dt, sc, first, e0) {
  var u, hgt = 0, fire = 0, c, i, CY = 52; if (first) S.ln = AWAY[sc] ? 30 : 4; u = S.ln; /* 0-16 stands, 16-26 up, 26-32 away, 32-46 down, 46-52 stands */
  var hold = u < 16 && !(FLY[sc] || AWAY[sc]) || u >= 26 && u < 32 && (AWAY[sc] || sc === 6 || S.cov > 0.02); if (!hold) S.ln += dt * (AWAY[sc] && u < 16 && S.since > 1 ? 20 : 1); if (S.ln >= CY) S.ln -= CY; u = S.ln;
  if (u >= 16 && u < 26) { hgt = (u - 17) > 0 ? (u - 17) * (u - 17) * 0.75 : 0; fire = 1; } else if (u >= 26 && u < 32) { cover(S, dt, sc, first, 1); return; } else if (u >= 32 && u < 46) { i = (46 - u) / 14; hgt = 50 * i * i; fire = u < 45.8 ? 1 : 0; }
  if (hgt > 48) return; var X = 108, y = 26 - hgt; c = lutc(S, GR, 0);
  /* its shadow leaves the feet as it climbs */
  i = MT.round(114 + 3 + hgt * 0.5); if (S.li + S.lb < 1.4) for (var x = i - 6; x <= i + 6; x++) for (var j = 0; j < 2; j++) if (GEO.ly[(37 + j) * W + x] < 2) px(x, 37 + j, c, x < W ? 1 : 0);
  if (fire) { var f = 3 + MT.sin(S.t * 9) * 0.6; for (j = 0; j < f + 2; j++) { hl(113 - (j >> 1), y + 9 + j, 3 + (j >> 1) * 2, '#a8d8ff', 0.7 - j * 0.1); hl(113, y + 9 + j, 3, '#ffffff', 0.9 - j * 0.12); }
    if (hgt < 16) { pool(114, 37, 12, 2, '#cfe8ff', 0.35 * (1 - hgt / 16)); S.acc += dt * 46 * (1 - hgt / 16); while (S.acc > 1) { S.acc--; i = MT.random() < 0.5 ? -1 : 1; grain1(S, 114 + i * (4 + MT.random() * 5), 37, i * (16 + MT.random() * 18), -2 - MT.random() * 6, 38 + MT.random() * 3, 0, 9); } } }
  sprite(S, g.lan, X, y, 128); cover(S, dt, sc, first, hgt < 0.1 ? 1 : 0);
}
/* two armour shells rise round the lander in the heavy shower */
function cover(S, dt, sc, first, ok) {
  var to = sc === 6 && ok ? 1 : 0, y, x, h, t, d = S.li + S.lb; S.cov = first ? to + 1e-9 : S.cov + clamp(to - S.cov, -dt / 4, dt / 4); if (S.cov < 0.01) return;
  for (y = 0; y < 17 * S.cov; y++) { h = MT.round(10 * MT.sqrt(1 - y * y / 300)); for (x = -h; x <= h; x++) { t = d < 0.5 ? (x < -5 ? 5 : x < 1 ? 4 : x < 6 ? 2 : 1) : d < 1.5 ? (x < 1 - h ? 5 : 1) : y > 12 ? 4 : x > 2 ? 3 : 2; px(114 + x, 38 - y, x === 0 ? lutc(S, ME, 1) : y === 0 ? lutc(S, OR, t) : lutc(S, HU, t)); } }
}
function lights(S, g, w, pul, D, fla, sc) {
  var a = 1 - D * 0.35, r = w[11], i, q, b; b = MT.sin(S.t * 1.9) > 0.3 ? 1 : 0.25; /* slow blinking */
  px(77, 31, '#ff5a48', b); if (b > 0.5) halo(77, 31, 3, '#ff4030', 0.35 * a); for (i = 0; i < 6; i++) { q = (MT.floor(S.t * 1.5) % 6 === i) ? 1 : 0.45; px([102, 107, 113, 119, 124, 114][i], [36, 34, 34, 34, 35, 38][i], '#ffe070', q); }
  px(98, 32, '#60ff9c', 0.4 + 0.6 * (1 - b)); hl(104, 42, 3, r > 0.5 ? '#ff4838' : '#ffc060', 0.6 + 0.3 * b);
  if (r > 0.02) { q = [[77, 31], [44, 27], [87, 36], [105, 41]]; for (i = 0; i < 4; i++) { px(q[i][0], q[i][1], '#ff5a40', r); px(q[i][0] + 1, q[i][1], '#ff5a40', r); halo(q[i][0], q[i][1], 7, '#ff3020', 0.55 * r * (i % 2 ? pul : 1 - pul)); } }
  if (w[10] > 0.02) { q = [[77, 31], [14, 15], [114, 25], [98, 32]]; for (i = 0; i < 4; i++) { px(q[i][0], q[i][1], '#f0e8ff', w[10]); halo(q[i][0], q[i][1], 4, '#a070ff', w[10] * (0.35 + 0.2 * pul + 0.3 * fla)); } }
}
function headlight(R, a, fog) { var X = MT.round(R.x), i, j, s = R.v > 0.5 ? 1 : -1, x0 = s > 0 ? X + 25 : X, h; for (i = 1; i < 24; i++) { h = 1 + i * 0.14; for (j = -MT.round(h * (fog > 0.3 ? 1 : 0)); j <= h; j++) if (x0 + s * i < 104) px(x0 + s * i, (fog > 0.3 ? 53 : 58) + j + (fog > 0.3 ? i * 0.12 : 0), '#fff0c0', a * 0.6 * (1 - i / 24)); } }
/* what the rover throws */
function work(S, R, dt) {
  var i, u, X = R.x; if (X > 108) return; S.ra = (S.ra || 0) + dt;
  if (R.dig === 1) while (S.ra > 0.09) { S.ra -= 0.09; grain1(S, R.ex, R.ey - 2, 14 + MT.random() * 4, -15 - MT.random() * 2, 47, 1, 9.5); } /* ice, over the housing into the bed */
  else if (R.dig === 2) while (S.ra > 0.06) { S.ra -= 0.06; grain1(S, R.ex, R.ey - 2, -3 - MT.random() * 6, -17 - MT.random() * 3, 37 + MT.random() * 4, 0, 9.5); } /* soil onto the bank */
  else if (R.dig === 3) while (S.ra > 0.14) { S.ra -= 0.14; grain1(S, R.ex, R.ey - 2, 13 + MT.random() * 5, -15 - MT.random() * 2, 47, 3, 9.5); }
  else if (R.dig === 4) while (S.ra > 0.028) { S.ra -= 0.028; u = MT.random(); if (u < 0.35) grain1(S, R.ex, R.ey - 2, 12 + MT.random() * 6, -15 - MT.random() * 2, 47, 2, 9.5); else grain1(S, R.ex, R.ey, -6 - MT.random() * 20, -7 - MT.random() * 13, 56 + MT.random() * 7, u < 0.7 ? 2 : 1, 9.5); }
  else S.ra = 0;
  if (R.tip > 0.8 && R.load > 0.05) for (i = 0; i < 2; i++) grain1(S, X + 25, 48 + MT.random() * 2, 1 + MT.random() * 6, -1, 59, i ? 1 : 3, 12);
  if (MT.abs(R.v) > 2 && X < 100 && MT.random() < dt * 22) { u = R.v > 0 ? -1 : 1; grain1(S, X + 4 + MT.floor(MT.random() * 3) * 8, 58, u * (3 + MT.random() * 6), -3 - MT.random() * 5, 60, S.frost > 0.5 ? 3 : 0, 9); }
}
function weather(S, g, dt, sc, w, L, A, late, R) {
  var i, q, x, y, r5 = w[5], r6 = w[6], n, F0 = S.sk, on = sc === 5 || sc === 6 || sc === 7, ev = S.ev % 64;
  /* single meteorite in quiet scenes */
  if ((sc < 4 || sc === 9 || sc === 10) && ev > 22 && ev - dt <= 22) { S.si = MT.floor(S.ev / 64) % SPOTS.length; S.strike = 34; q = SPOTS[S.si]; S.hit = 1.2; for (i = 0; i < 46; i++) { x = (i + MT.random()) / 23 - 1; y = 0.35 + 0.65 * MT.sqrt(MT.random()); grain1(S, q[0], q[1] - 1, x * 13 * y, -(19 - 5 * MT.abs(x)) * y, q[1] + 1 + MT.abs(x) * 2, 5, 8); } }
  if (S.hit > 0) { S.hit -= dt; q = SPOTS[S.si]; halo(q[0], q[1], 6, '#fff0c0', 0.8 * MT.max(0, S.hit)); }
  /* falling grit (5, 6) and ice pellets (7): list of [x, y, speed, slant, foot, kind] */
  n = (sc === 5 ? 24 : sc === 6 ? 44 : sc === 7 ? 15 : 0) * (S.since > 3 || S.sk.f ? MT.min(1, w[sc] * 1.2) : 0); if (on) S.sk.f = 1; else S.sk.f = 0; S.fa = (S.fa || 0) + dt * n;
  while (S.fa > 1) { S.fa--; y = 33 + MT.random() * 31; x = MT.random() * 140 - 8; for (i = 0; i < BLK.length; i++) { q = BLK[i]; if (MT.abs(x - q[0]) < q[2] - 1 && y < q[1] + 6 && y > q[1] - 14) y = q[1] - q[3] * (i > 2 ? 1 : MT.sqrt(1 - (x - q[0]) * (x - q[0]) / (q[2] * q[2]))); } F0.push([x - (sc === 5 ? y * 0.4 : 0), -4, sc === 5 ? 58 : sc === 6 ? 92 : 34, sc === 5 ? 0.4 : 0, y, sc]); }
  for (i = F0.length - 1; i >= 0; i--) { q = F0[i]; q[1] += q[2] * dt; q[0] += q[2] * dt * q[3]; if (q[1] >= q[4]) { x = q[0]; y = q[4]; F0.splice(i, 1); if (x < 0 || x > 127) continue; n = g.ly[MT.floor(y + 1) * W + MT.floor(x)] || 0; if (q[5] === 7) { grain1(S, x, y - 1, (MT.random() - 0.5) * 10, -10 - MT.random() * 7, y + MT.random() * 2, 3, 9); if (n) grain1(S, x, y - 1, (MT.random() - 0.5) * 16, -8, y + 6, 3, 9); } else { fan(S, x, y, q[5] === 6 ? 7 : 5, q[5] === 6 ? 14 : 9, 5); if (!n && y > 34 && S.pits.length < 26 && !S.pits.some(function (e) { return MT.abs(e[0] - x) < 6 && MT.abs(e[1] - y) < 5; })) S.pits.push([MT.round(x), MT.round(y), q[5] === 6 ? 9 : 5, q[5] === 6 && MT.random() < 0.4 ? 1 : 0]); } continue; }
    if (q[5] === 7) { rect(MT.round(q[0]), MT.round(q[1]), 2, 2, '#ffffff'); } else { n = q[5] === 6 ? 10 : 7; for (y = 0; y < n; y++) px(q[0] - y * q[3], q[1] - y, q[5] === 6 ? '#ffe4c8' : '#f0f8ff', (q[1] < 18 && q[0] < 62 ? 0.4 : 0.95) * (1 - y / n)); } }
  /* gravel runs down the far wall in the heavy shower */
  if (r6 > 0.05) for (i = 0; i < 4; i++) { x = [40, 63, 92, 121][i]; q = g.rim[x]; for (y = q + 1; y < q + 12; y++) { n = (y * 0.7 - S.t * 6 + i * 3) % 4; if (n < 0) n += 4; if (n < 2.4) { px(x + ((y - q) >> 2) * (i % 2 ? 1 : -1), y, lutc(S, GR, 5), r6); px(x + 1 + ((y - q) >> 2) * (i % 2 ? 1 : -1), y, lutc(S, GR, 4), r6 * 0.8); } } }
  /* pellets that lie about */
  if (w[7] > 0.05) for (i = 0; i < 46; i++) { x = i * 53 % 128; y = 47 + (i * 29 % 17); if (i / 46 < w[7] * 1.1 && !g.ly[y * W + x] && !(x < 30 && y > 50)) { px(x, y, '#ffffff'); if (i % 3 === 0) px(x + 1, y, '#ffffff'); px(x + 1, y + 1, lutc(S, GR, 0), 0.7); } }
  /* vapour from the pit freezes: a tall slow fountain, and crystals coming down everywhere */
  if (S.foun > 0.01) { S.fq = (S.fq || 0) + dt * 26 * S.foun; while (S.fq > 1) { S.fq--; grain1(S, 7 + MT.random() * 9, 57, (MT.random() - 0.35) * 9, -15 - MT.random() * 5, 58, 3, 8); }
    for (i = 0; i < 44; i++) { if (i / 44 > S.foun * 1.05) break; y = (S.t * (3.4 + i % 4 * 0.7) + i * 23.7) % 72 - 5; x = (i * 47.3 + 3) % 128; q = i % 3 ? 0.85 : 1; if (x < 62 && y < 18) q *= 0.45; if (y > 33 + (i * 17 % 30)) continue; px(x, y, '#ffffff', q); if (i % 3 === 0) px(x + 1, y, '#e0f0ff', q); if (i % 6 === 0) { px(x, y + 1, '#e0f0ff', q); px(x + 1, y + 1, '#ffffff', q); } } }
}
