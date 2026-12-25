/* Cumulus Meadow: one great cloud over a rolling meadow with a mill. Nobody about. The cloud is a height field of a dozen lobes; each weather has its own twelve, and a change of weather lets it grow, lean, spread or sink there. Wind comes from the left. */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
/* sky top, middle, horizon | cloud deep, shade, light, crest | woods | grass far, near, bright | water */
var PD = ['#2f86ea #64b0f8 #c8eefa #7ea4e2 #b0ccf6 #f2f7ff #fff3d0 #4f9fae #b8ec6a #4cba5e #e6fa96 #8cc8f4', '#4c9ce4 #90caf4 #f0f4ea #8896d0 #b4c0ea #f6f4fa #ffeec4 #5aa0b0 #cbe878 #5cb46c #f6f6a4 #94ccec', '#1c9cdc #5cc8ec #d8f8ea #649cc8 #a0d0ea #eefcff #ffffff #3c9c9c #a4e880 #32ac7c #ecffb8 #5cb4dc', '#b4bccc #c8ccd4 #ece2d4 #8c93aa #a4aabc #bfc3ce #d6d5da #6c96a0 #a8c884 #6ca078 #c2d698 #b0bccc', '#ccd6e2 #dfe3e6 #f6ecd8 #c4ccd8 #d2d8e0 #e2e6ea #f2f0ec #a8bcc4 #c4d4bc #9cbca8 #d8e0cc #d4dee2', '#7890b0 #94acc2 #ccdad6 #566e92 #6c84a4 #879db8 #aabccc #4c8090 #78b87c #3f8c70 #9cd094 #84a8c0', '#56797f #6e9698 #98b8ae #48686f #58797f #6b8d92 #86a8a8 #44767a #62a480 #3c8070 #84bc94 #7cacae', '#3486d4 #78bcec #dcf4fa #5a74b8 #8ca6d8 #d6e6fc #ffffff #4c90a8 #9cdc8c #48a880 #d0f4b0 #84c4e8', '#8c92a2 #a6a8b2 #cac4bc #71778a #868c9e #9da2b0 #b6b9c2 #667e8a #9caa90 #748e82 #bac0a4 #94a4b0', '#b0c0e4 #cfd9f0 #f8eaea #9cacd8 #bac6e8 #dce3f6 #fbf7fa #88a4c0 #eef4fc #c8d8f2 #ffffff #b4d0ec', '#6870ac #a08cbc #f8c4a0 #5c5694 #8068a4 #b48cb8 #f4c0b4 #5c6c9c #90ac84 #587c80 #b8c490 #b49cc0', '#66748c #7c9094 #f0dc94 #56607e #666f8c #7a839c #9ea6b0 #3c6c74 #98b468 #4c886c #c4d484 #84a0a8'],
  PU = ['#2c5fa8 #8fb0c4 #ffd89c #565f9c #b0708c #ff9a68 #ffe8a4 #46607c #78a068 #2c6468 #f4c65c #ffc88c', '#5486b0 #b8c4b4 #ffeab0 #6c74a0 #b89496 #f4b888 #fff2c0 #607c88 #a4a460 #447464 #fbd878 #ffdca4', '#146c8c #5cac9c #f8ec90 #2c5c80 #5c9094 #ecb45c #fff4a4 #2c6470 #90a84c #226858 #f8e468 #f4e08c', '#5c687c #727c8a #ffce9d #4a5468 #5c667a #7b8192 #c2a79c #3b4d59 #5c7c70 #2a4346 #bcaf8f #b8a090', '#b09c94 #d8b898 #ffdcA0 #a8a09c #bcaca0 #d8c0a4 #f8dcac #8c8c8c #b8a880 #7c8c78 #e4cc98 #e8c8a0', '#30486c #4c6a8a #a8b0a0 #283c5c #38506f #506888 #8c9498 #305468 #487c60 #26544c #7c9c70 #7894a4', '#22504f #357069 #7ca88c #1c4244 #28585a #3c706c #6c9c88 #245450 #3c7c5c #205048 #6ca47c #64a090', '#2454a4 #6494c0 #ffe098 #3c4c88 #7c80b4 #ffb494 #fff4d4 #38648c #7ca070 #2c6c68 #f0dc88 #f0d0a4', '#4c5668 #6a7078 #c0aa98 #3e4658 #50586a #6a707e #a09690 #445660 #70786c #485c5c #a0a08c #94989c', '#4c64ac #94a0cc #ffd0b0 #5c6cac #8c90c4 #d8b4cc #ffe4cc #58709c #b8c0e4 #7488c4 #ffe0cc #b4b4d8', '#40346c #90506c #ff9858 #342c60 #5c4070 #a85c70 #ffa870 #3c3c64 #7c6484 #40446c #e8906c #d08470', '#2f3c48 #4c5c58 #e8b050 #28323f #38444e #4e5a62 #90846c #28484c #4c7860 #28505c #b8b060 #a09c70'],
  PN = ['#0c1a4c #1c3a80 #4c70b4 #28408a #4464ac #8cacE0 #eef4ff #1c3868 #3c7090 #1c4468 #90bcd4 #a8ccf8', '#102848 #24507c #6c98b8 #2c4c78 #4c74a0 #98bcd8 #f0f8fc #20445c #44787c #205058 #a0c8bc #a4d0e4', '#1a1850 #34388c #7078c4 #30348c #5054b0 #9ca4ec #f0f0ff #2c3470 #4c6ca4 #28407c #a8b8f4 #a4b0f4', '#28344a #40526a #8498ac #202c40 #384a60 #64788e #9cb0c2 #283c4c #4a7070 #243f48 #7ca09a #8ca4bc', '#4c6494 #6c88b0 #9cb4cc #58709c #7088b0 #90a8c8 #b8cce0 #4c6890 #6c8cac #4c6c94 #90acc4 #98b4d0', '#14243c #223c5c #4c7090 #14233a #1e3350 #30486c #587898 #1a3448 #28546c #173448 #5488a0 #6ca0c4', '#0a2c30 #164a4c #408480 #0c2a2e #144044 #225a5c #4c8c88 #103c3c #205c50 #103c3c #54988a #70bcb0', '#101c50 #243f84 #6c94c4 #20306c #4058a0 #8ca8e0 #ecf4ff #1c3c64 #387080 #1a4458 #8cc0c0 #90c0e4', '#202a38 #344250 #6c7c84 #1f2936 #2d3a48 #435260 #6c7e88 #26363e #40545a #293c44 #6c8488 #7c94a0', '#1c3474 #3c60a4 #88a8d8 #28468c #4468b0 #7898d0 #b4ccf0 #345890 #88a8e4 #5478c0 #c4d8fc #5c84c4', '#160e34 #3c1f60 #a04c7c #281a50 #482a74 #8450a0 #e8a0c0 #28204c #3c4870 #20284c #7870a0 #7c609c', '#141c28 #2c3c44 #789078 #141b2a #202b3a #34424e #64787c #1a2e34 #365848 #1a3834 #6c8c6c #7ca49c'];
PD = PD.map(sp); PU = PU.map(sp); PN = PN.map(sp);
function sp(s) { return s.toLowerCase().split(' ').map(C); }
/* the twelve lobes: crown, crown side, throat, right shoulder, left chest, body, right body, left foot, base left, base right, far left, far right; x y rx ry */
var LB0 = [
  [74, 10, 13, 9, 85, 15, 12, 9, 70, 22, 13, 11, 97, 27, 12, 9, 61, 29, 11, 9, 77, 32, 19, 13, 92, 38, 18, 9, 48, 39, 10, 6, 66, 43, 18, 7, 94, 45, 20, 5, 33, 44, 11, 3, 116, 43, 12, 5],
  [80, 17, 10, 7, 90, 23, 11, 7, 76, 27, 11, 8, 111, 31, 9, 6, 64, 35, 9, 5, 84, 36, 14, 9, 101, 39, 14, 6, 52, 41, 9, 4, 70, 43, 16, 5, 96, 45, 20, 4, 14, 42, 12, 3.4, 119, 40, 12, 5],
  [106, 11, 15, 5, 94, 14, 15, 7, 84, 22, 13, 9, 118, 16, 12, 4, 68, 30, 10, 7, 79, 32, 16, 11, 93, 38, 16, 7, 51, 40, 11, 4, 66, 42, 17, 6, 88, 45, 20, 4, 34, 43, 13, 2.5, 112, 43, 14, 3],
  [20, 2, 44, 10, 70, 3, 46, 13, 112, 1, 40, 12, 98, 12, 34, 8, 38, 11, 34, 6, 72, 16, 40, 6, 116, 21, 30, 5, 8, 22, 26, 3, 44, 27, 34, 2.5, 96, 31, 36, 3, 18, 36, 24, 1.6, 74, 38, 30, 1.6],
  [74, 58, 13, 5, 85, 59, 12, 5, 70, 60, 13, 5, 97, 60, 12, 5, 61, 60, 11, 5, 77, 61, 19, 5, 92, 61, 18, 5, 48, 60, 10, 5, 66, 61, 20, 5, 30, 22, 40, 2, 98, 15, 34, 2, 116, 60, 12, 5],
  [66, 2, 30, 11, 92, 6, 32, 16, 118, 8, 30, 20, 112, 20, 24, 12, 48, 4, 26, 7, 86, 17, 24, 9, 104, 28, 26, 6, 30, 1, 24, 5, 66, 14, 20, 6, 122, 30, 20, 5, 6, -4, 20, 4, 124, 12, 20, 20],
  [20, 4, 40, 18, 66, 6, 44, 20, 110, 4, 40, 22, 118, 18, 30, 10, 6, 12, 30, 12, 66, 18, 40, 9, 98, 22, 34, 8, 14, 22, 26, 6, 44, 24, 30, 5, 84, 27, 30, 4, 0, 6, 24, 16, 126, 10, 24, 18],
  [84, 5, 17, 10, 100, 7, 17, 12, 78, 17, 14, 11, 114, 16, 16, 13, 66, 23, 11, 8, 86, 24, 21, 11, 108, 27, 20, 8, 56, 30, 9, 4, 72, 31, 17, 4, 100, 33, 24, 4, 30, 43, 12, 2.5, 124, 28, 12, 9],
  [16, 6, 36, 12, 58, 9, 38, 13, 104, 7, 40, 15, 84, 19, 32, 6, 30, 17, 28, 6, 62, 22, 30, 5, 112, 22, 28, 7, 6, 24, 22, 4, 40, 30, 26, 2.5, 90, 31, 30, 3, 14, 37, 22, 1.8, 104, 38, 26, 1.8],
  [64, 24, 24, 7, 88, 20, 24, 9, 72, 30, 26, 8, 108, 24, 24, 10, 50, 32, 20, 5, 80, 35, 34, 7, 106, 35, 30, 8, 30, 37, 20, 4, 58, 40, 30, 4, 98, 42, 36, 4, 12, 41, 16, 2.5, 124, 34, 16, 9],
  [70, 11, 13, 7, 80, 14, 11, 8, 72, 21, 10, 9, 90, 24, 9, 7, 62, 28, 9, 7, 75, 30, 14, 10, 86, 36, 13, 7, 52, 38, 9, 4, 66, 41, 15, 5, 86, 43, 15, 4, 40, 43, 10, 2.5, 102, 43, 9, 2.5],
  [48, 1, 26, 11, 76, 4, 30, 17, 108, 4, 32, 22, 116, 20, 26, 13, 34, 6, 18, 6, 82, 19, 24, 9, 104, 28, 26, 6, 22, 3, 18, 4, 62, 14, 20, 6, 120, 31, 20, 5, 8, -4, 16, 4, 126, 14, 18, 22]];
/* billow, stretch of the billows, edge firmness, darkening to the base, height of the flat base */
var CP = [[1, 1, 1, 0.35, 47], [0.95, 1.1, 0.9, 0.35, 46], [0.85, 2.2, 0.65, 0.3, 46], [0.28, 5, 0.3, 0.5, 60], [0.15, 6, 0.2, 0.2, 60], [0.5, 2.6, 0.45, 0.75, 60], [0.35, 3.4, 0.4, 0.8, 60], [1, 1, 0.9, 0.8, 34], [0.4, 3.6, 0.36, 0.55, 60], [0.45, 2.2, 0.5, 0.3, 47], [1, 1, 1, 0.4, 46], [0.75, 1.7, 0.6, 0.85, 60]];
/* tiling value noise */
var NV = (function () { var a = new Float32Array(1024), i; for (i = 0; i < 1024; i++) a[i] = hsh(i * 1.37 + 5); return a; })();
function n2(x, y) { var i = Math.floor(x), j = Math.floor(y), f = x - i, g = y - j; f = f * f * (3 - 2 * f); g = g * g * (3 - 2 * g); var a = (j & 31) << 5, b = (j + 1 & 31) << 5, c = i & 31, d = i + 1 & 31, p = NV[a + c], q = NV[b + c]; p += (NV[a + d] - p) * f; q += (NV[b + d] - q) * f; return p + (q - p) * g; }
var CH = 44, CW = 128, CN = CW * CH;
/* one row of the height field */
function crow(J, y) {
  var L = J.L, p = J.p, A = p[0], sx = 1 / p[1], x, i, o = y * CW, up = J.up, H0 = J.h, D0 = J.d, fb0 = p[4];
  for (x = 0; x < CW; x++) {
    var u = x * sx, wa = n2(u * 0.12 + 3, y * 0.13 + up * 0.5) - 0.5, wb = n2(u * 0.12 + 40, y * 0.13 + 9 + up * 0.5) - 0.5, wc = n2(u * 0.34 + 11, y * 0.36 + up) - 0.5;
    var X = x + (wa * 6.4 + wc * 2) * A * (p[1] > 2 ? 2 : 1), Y = y + (wb * 4.6 + wc * 1.4) * (0.35 + 0.65 * A), d = -9, s = 0;
    for (i = 0; i < 48; i += 4) { var a = (X - L[i]) / L[i + 2], b = (Y - L[i + 1]) / L[i + 3], q = a * a + b * b; if (q > 2.2) continue; q = (1 - Math.sqrt(q)) * Math.min(L[i + 2], L[i + 3] * 1.3); if (q > d) { s = d; d = q; } else if (q > s) s = q; }
    if (s > 0 && d > 0) d += Math.min(d, s) * 0.25; if (y > fb0) d -= (y - fb0) * 2;
    var b1 = n2(u * 0.2 + 21 + wc * 0.5, y * 0.21 + up * 0.9) - 0.5, b2 = n2(u * 0.4 + 5, y * 0.42 + up * 1.6) - 0.5; b1 = Math.sqrt(b1 * b1 * 4 + 0.02); b2 = Math.sqrt(b2 * b2 * 4 + 0.03);
    D0[o + x] = d + (b1 * 2.8 + b2 * 1.5 - 1.5) * A; H0[o + x] = Math.sqrt(Math.max(0, d) * 16);
  }
}
/* light on that row, and how solid it is. One side faces the light as a whole; the billows only push the border of each tone in and out */
function ctone(J, y) {
  var o = y * CW, x, H0 = J.h, D0 = J.d, p = J.p, A = p[0], V = J.v, M = J.a, lx = J.lx, ly = J.ly, u = y > 2 ? CW * 3 : y * CW, dn = y < CH - 3 ? CW * 3 : (CH - 1 - y) * CW, sx = 1 / p[1], up = J.up, side = lx * (0.004 + 0.0125 * A), wn = 0.2 + 0.06 * A, ed = p[2] * (1 + A * 1.6), base = 0.56 + (0.5 - y / Math.min(46, p[4])) * p[3] * 0.62;
  for (x = 0; x < CW; x++) { var j = o + x, l = x > 2 ? 3 : x, r = x < CW - 3 ? 3 : CW - 1 - x, gx = (H0[j + r] - H0[j - l]) * 0.1, gy = (H0[j + dn] - H0[j - u]) * 0.1, t = gx * -lx + gy * -ly; t = t / Math.sqrt(1 + gx * gx + gy * gy);
    V[j] = clamp(base + t * 0.29 + (x - J.cx + (y - 24) * 0.5 * (lx < 0 ? 1 : -1)) * side + (n2(x * sx * 0.13 + 50, y * 0.16 + up * 0.7) - 0.5) * wn + (n2(x * sx * 0.34 + 20, y * 0.36 + up * 1.4) - 0.5) * wn * 0.35, 0, 0.999); M[j] = clamp(D0[j] * ed + 0.4, 0, 1); }
}
function cinit() { return { h: new Float32Array(CN), d: new Float32Array(CN), v: new Float32Array(CN), a: new Float32Array(CN) }; }
function cset(S, k, J) {
  var i, n, a; J.L = new Float32Array(48); J.p = [0, 0, 0, 0, 0]; for (n = 0; n < 12; n++) if (S.w[n] > 0.002) { for (i = 0; i < 48; i++) J.L[i] += LB0[n][i] * S.w[n]; for (i = 0; i < 5; i++) J.p[i] += CP[n][i] * S.w[n]; }
  /* the tower breathes: for half a minute it climbs and leans over, then it settles and swells at the foot */
  a = S.w[0] + S.w[1] * 0.7 + S.w[7] * 0.4; var u = Math.sin(k.t * 0.13), l = Math.sin(k.t * 0.083 + 1);
  for (i = 0; i < 48; i += 4) { n = clamp((34 - J.L[i + 1]) / 24, 0, 1); J.L[i] += Math.sin(k.t * 0.13 + i) * 1.1 + a * n * l * 5; J.L[i + 1] += Math.sin(k.t * 0.19 + i * 1.7) * 1.2 - a * n * u * 2.5; J.L[i + 2] *= 1 + a * (1 - n) * 0.12 * -u; }
  J.cx = 84; J.up = S.up; J.lx = k.lx; J.ly = k.ly;
}
/* the field is worked out a few rows a frame and blended from one state to the next, so it boils without a step */
function cfield(S, k) {
  var y, m = S.ct < 9 ? 8 : S.ct < 22 ? 6 : 4.4; if (!S.A) { S.A = cinit(); S.B = cinit(); S.N = cinit(); [S.A, S.B].forEach(function (J, i) { if (i) S.up += 0.04; cset(S, k, J); for (y = 0; y < CH; y++) crow(J, y); for (y = 0; y < CH; y++) ctone(J, y); }); cset(S, k, S.N); S.cy = 0; S.cy2 = 0; }
  S.cy2 += m; while (S.cy < S.cy2 && S.cy < CH + 1) { if (S.cy < CH) crow(S.N, S.cy); if (S.cy > 1) ctone(S.N, S.cy - 2); if (S.cy === CH) ctone(S.N, CH - 1); S.cy++; }
  if (S.cy2 >= CH + 3) { var a = S.A; S.A = S.B; S.B = S.N; S.N = a; S.cy = 0; S.cy2 = 0; cset(S, k, S.N); }
}
function cshade(S, R, lf, g) {
  var f = Math.min(1, S.cy2 / (CH + 3)), a = S.A, b = S.B, av = a.v, bv = b.v, aa = a.a, ba = b.a, i, j = 0, m, v, z, q, h, dx, dy, a0, a1, a2, fl = lf > 0.01, lx = S.lx, ly = S.ly, off = S.off | 0;
  for (i = 0; i < CN; i++, j += 3) {
    m = i - off; if (off && ((i & 127) - off < 0 || (i & 127) - off > 127)) continue; v = aa[m] + (ba[m] - aa[m]) * f; if (v < 0.03) continue; z = av[m] + (bv[m] - av[m]) * f; q = R[z * 16 | 0]; a0 = q[0]; a1 = q[1]; a2 = q[2];
    if (fl) { dx = (i & 127) - lx; dy = (i >> 7) - ly; h = 1 - (dx * dx + dy * dy * 1.6) / 900; if (h > 0) { h = h * h * lf * (0.4 + 0.9 * z); if (h > 0.9) h = 0.9; a0 += (g[0] - a0) * h; a1 += (g[1] - a1) * h; a2 += (g[2] - a2) * h; } }
    fb[j] += (a0 - fb[j]) * v; fb[j + 1] += (a1 - fb[j + 1]) * v; fb[j + 2] += (a2 - fb[j + 2]) * v; }
}
/* the summer tower: billows stacked and staggered, open sky between crown and shoulders */
LB0[0] = [[80, 9, 11, 8], [92, 13, 9, 7], [69, 20, 11, 8], [84, 22, 15, 11], [101, 24, 11, 8], [60, 32, 11, 8], [80, 34, 20, 11], [105, 35, 13, 8], [47, 39, 9, 5], [66, 42, 18, 6], [98, 42, 22, 6], [119, 40, 9, 4.5]].reduce(function (a, b) { return a.concat(b); });
/* in changeable weather the small cloud that sails by is the companion, no second one on the horizon */
LB0[1][12] = 98; LB0[1][13] = 30; LB0[1][44] = 100; LB0[1][45] = 42;
CP[7] = [0.55, 1.5, 0.9, 0.8, 34];
LB0[10] = LB0[0].slice(); CP[10] = CP[0]; /* lightning: the fair cloud keeps its shape and drifts out, the shared storm has the sky */
/* ---------- the land: fixed. Material * 8 + step of shade. 1 far hills 2 nearer hills 3 far meadow 4 middle meadow 5 near meadow 6 our own hill on the right 7 woods 8 dry stone wall ---------- */
var TM = null, SM = null, HX = null, BD = null, BP = null, BI = null;
function curve(P, n) { var o = [], i, s, j; for (i = 0; i < P.length - 1; i++) { var a = P[Math.max(0, i - 1)], b = P[i], c = P[i + 1], d = P[Math.min(P.length - 1, i + 2)]; for (s = 0; s < n; s++) { var t = s / n, q = []; for (j = 0; j < 2; j++) q.push(0.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t * t * t)); o.push(q); } } return o; }
function country() {
  if (TM) return; TM = new Uint8Array(W * H); SM = new Float32Array(W * H); HX = new Float32Array(W); BD = new Float32Array(W * H).fill(99); BP = new Float32Array(W * H); var x, y, i, m, s, h, v, n;
  for (x = 0; x < W; x++) {
    var r1 = Math.round(37.4 - 4.4 * Math.exp(-Math.pow((x - 40) / 24, 2)) - 3 * Math.exp(-Math.pow((x - 112) / 20, 2)) - N1(x * 0.03 + 5) * 1.4), r2 = Math.round(40.2 - 2.4 * Math.exp(-Math.pow((x - 74) / 20, 2)) - 1.8 * Math.exp(-Math.pow((x - 2) / 16, 2)) - N1(x * 0.05 + 31)),
      F = [41, 44.6 + Math.sin(x * 0.05 + 0.6) * 1.5, 49.2 + Math.sin(x * 0.043 + 3.4) * 1.9, 70]; h = HX[x] = Math.round(64.5 - 17 * smooth01(x, 60, 126));
    for (y = r1; y < H; y++) { i = y * W + x; n = (N1(x * 0.035 + y * 0.05 + 11) - 0.5) * 2.4;
      if (y >= h) { m = 6; s = (y - h) * 0.55 + n; } else if (y < r2) { m = 1; s = (y - r1) * 0.9; } else if (y < 41) { m = 2; s = (y - r2) * 1.6; }
      else if (y < F[1]) { m = 3; s = (y - 41) * 1.5 + n; } else if (y < F[2]) { m = 4; s = (y - F[1]) * 1.4 + n; } else { m = 5; s = (y - F[2]) * 0.5 + n; }
      TM[i] = m * 8 + clamp(Math.round(s), 0, 7); SM[i] = (y < 41 ? 0.5 : 0.2) + N1(x * 0.05 + y * 0.13) * 0.5 + hsh(x * 1.7 + y * 5.3) * 0.08; }
  }
  /* small far woods in the folds */
  [[56, 43, 13, 3], [84, 42, 8, 2], [104, 43, 12, 3], [120, 44, 8, 3], [48, 44, 5, 2]].forEach(function (w, j) { for (x = 0; x < w[2]; x++) { h = Math.round(w[3] * (0.5 + 0.5 * Math.sin((x + 0.5) / w[2] * PI)) + (hsh(x * 2.3 + j * 7) > 0.55 ? 0.7 : 0)); for (y = 0; y < h; y++) { i = (w[1] - y) * W + w[0] + x; if (w[0] + x < W) TM[i] = 56 + (y === h - 1 ? 1 : 4) + (x > w[2] * 0.6 ? 2 : 0); } } });
  /* three tall far trees that stand out of the fog */
  [[63, 6, 1], [66, 8, 1], [73, 7, 1]].forEach(function (w, j) { for (y = 0; y < w[1]; y++) for (x = -w[2]; x <= w[2]; x++) { if (Math.abs(x) + (y > w[1] - 3 ? 1 : 0) + (hsh(y * 3.1 + x + j) > 0.75 ? 1 : 0) > w[2]) continue; TM[(43 - y) * W + w[0] + x] = 56 + (x < 0 ? 1 : x ? 5 : 3); } });
  /* the wall: capstones, two courses. It follows the crest of our hill, and another piece runs up to the house */
  function wall(xa, xb, f) { for (x = xa; x < xb; x++) { h = f(x); for (y = 0; y < 4; y++) { i = (h - y) * W + x; n = y === 3 ? Math.floor(x / 4) : Math.floor((x + y * 2) / 3); s = y === 3 ? 0 : hsh(n * 3.3 + y * 7) * 3 + 2; if (y < 3 && (x + y * 2) % 3 === 0) s = 6; if (y === 0) s = Math.max(s, 5); TM[i] = 64 + Math.min(7, Math.round(s)); SM[i] = y === 3 ? 0.12 : y === 2 ? 0.75 + hsh(x) * 0.5 : 3; } } }
  wall(80, 128, function (x) { return HX[x] + 1; }); wall(0, 22, function (x) { return 51 + (x < 9 ? 1 : 0); });
  /* the stream comes out of the far folds, passes under the wheel, turns and runs away below us */
  var C9 = curve([[126, 42.6], [112, 43.6], [98, 44.6], [92, 46], [96, 47.6], [86, 49.4], [70, 50.4], [56, 51.6], [45, 53.4], [43, 55.6], [53, 57.6], [66, 59.4], [71, 61.6], [68, 65]], 16), len = 0;
  C9.forEach(function (p, j) { if (j) len += Math.abs(p[0] - C9[j - 1][0]) + 2 * Math.abs(p[1] - C9[j - 1][1]); var d = Math.max(0, p[1] - 42.4) / 21, rx = 1.6 + d * 7.6, ry = 0.5 + d * 1.7; for (y = Math.max(41, Math.floor(p[1] - ry * 4)); y <= Math.min(H - 1, p[1] + ry * 4); y++) for (x = Math.max(0, Math.floor(p[0] - rx * 4)); x <= Math.min(W - 1, p[0] + rx * 4); x++) { var a = (x - p[0]) / rx, b = (y - p[1]) / ry, q = Math.sqrt(a * a + b * b); i = y * W + x; if (q < BD[i] && TM[i] < 48) { BD[i] = q; BP[i] = len; } } });
  BI = []; for (i = 0; i < W * H; i++) if (BD[i] < 3.4) BI.push(i);
}
/* the shades of all land of this frame, summer and snow */
function two(L, m, a, b, c) { var i, t; for (i = 0; i < 8; i++) { t = i / 7 * 2; L[m * 8 + i] = t < 1 ? mix(a, b, t) : mix(b, c, t - 1); } }
function lands(k, S, Q, SQ) {
  var hz = Q[2], G = S.G, N = S.NL, gA = Q[8], gB = Q[9], hi = Q[10], wd = Q[7], dk = mix(gB, wd, 0.4), s0 = SQ[2], s1 = SQ[1], s2 = mix(SQ[1], SQ[3], 0.35), s3 = mix(SQ[1], SQ[3], 0.75), st = nq(k, '#e8dcd4'), sm = nq(k, '#b8acbc'), sd = nq(k, '#7c7494');
  two(G, 1, mix(wd, hz, 0.62), mix(wd, hz, 0.68), mix(wd, hz, 0.78)); two(G, 2, mix(mix(wd, gB, 0.3), hz, 0.32), mix(wd, hz, 0.4), mix(wd, hz, 0.55));
  two(G, 3, mix(hi, hz, 0.2), mix(gA, hz, 0.22), mix(mix(gA, gB, 0.6), hz, 0.15)); two(G, 4, mix(hi, gA, 0.35), mix(gA, gB, 0.25), mix(gB, wd, 0.2)); two(G, 5, mix(hi, gA, 0.55), mix(gA, gB, 0.6), mix(gB, dk, 0.4)); two(G, 6, hi, mix(gA, gB, 0.45), mix(gB, dk, 0.75));
  two(G, 7, mix(wd, gA, 0.4), wd, mix(wd, dk, 0.5)); two(G, 8, st, sm, sd);
  two(N, 1, mix(s3, Q[3], 0.35), mix(s3, Q[3], 0.45), mix(s3, Q[3], 0.3)); two(N, 2, mix(s0, s3, 0.7), s3, mix(s3, Q[3], 0.3)); two(N, 3, s0, mix(s0, s1, 0.7), s2); two(N, 4, s0, mix(s0, s1, 0.8), s3); two(N, 5, s0, mix(s0, s1, 0.7), s2); two(N, 6, s0, mix(s0, s1, 0.6), s3); two(N, 7, s0, mix(wd, s1, 0.4), wd); two(N, 8, k.wt, mix(sm, k.wt, 0.4), sd);
}
function paint(S, y0, y1) {
  var i, j, q, sn = S.sn * 1.35, G = S.G, N = S.NL, m, z, p; for (i = y0 * W, j = i * 3; i < y1 * W; i++, j += 3) { m = TM[i]; if (!m) continue; q = G[m]; z = (sn - SM[i]) * 5; if (z > 0) { p = N[m]; if (z >= 1) q = p; else { fb[j] = q[0] + (p[0] - q[0]) * z; fb[j + 1] = q[1] + (p[1] - q[1]) * z; fb[j + 2] = q[2] + (p[2] - q[2]) * z; continue; } } fb[j] = q[0]; fb[j + 1] = q[1]; fb[j + 2] = q[2]; }
}
/* the gusts: one field for grass and flowers alike, so the flowers bow when the bright wave gets to them */
function gust(S, x, y) { var f = (y - 41) / 22; return N1((x - 64) / (0.3 + f) * 0.045 + 90 - S.gp + f * 1.9 + Math.sin(x * 0.05 + y * 0.7) * 0.05); }
function waves(k, S, Q) {
  var x, y, i, j, v, a, u, hi = mix(Q[10], '#ffffff', 0.12 * k.dw), dk = mix(Q[9], Q[7], 0.35), am = S.am * (1 - 0.8 * S.sn), z, m; if (am < 0.03) return;
  for (y = 42; y < H; y++) { i = y * W; j = i * 3; for (x = 0; x < W; x++, i++, j += 3) { m = TM[i] >> 3; if (m < 3 || m > 6) continue; v = gust(S, x, y); if (v > 0.56) { a = (v - 0.56) * 6 * am; if (a > 0.85) a = 0.85; u = hi; } else if (v < 0.4) { a = (0.4 - v) * 5 * am; if (a > 0.6) a = 0.6; u = dk; } else continue; fb[j] += (u[0] - fb[j]) * a; fb[j + 1] += (u[1] - fb[j + 1]) * a; fb[j + 2] += (u[2] - fb[j + 2]) * a; } }
}
/* the shadow of the great cloud slides over hill, house and stream; in the storm, and when the rain has passed, it is a pool of light instead */
function shades(k, S, Q) {
  var v = S.sh, g = S.po, x, y, j, a, b, f, w, q = mix(Q[3], Q[7], 0.5), p = mix(Q[6], '#ffd880', 0.4), X = S.shx, X2 = X + (X > 66 ? -130 : 130), fd; if (v < 0.02 && g < 0.02) return;
  for (y = 38; y < H; y++) { f = (y - 38) / 26; w = 1 / (17 + f * 17); j = y * W * 3; fd = Math.min(1, (y - 36) / 7); var e = (N1(y * 0.23 + 3) - 0.5) * 7 + (y - 50) * 0.9; for (x = 0; x < W; x++, j += 3) { a = Math.abs(x - e - X) * w; if (a > 1.2) { a = Math.abs(x - e - X2) * w * 1.3; if (a > 1.2) continue; } a = (a < 0.8 ? 1 : (1.2 - a) * 2.5) * fd;
    if (v > 0.02) { b = a * v; f = 1 - b * 0.9; b *= 0.42; fb[j] = fb[j] * f + q[0] * b; fb[j + 1] = fb[j + 1] * f + q[1] * b; fb[j + 2] = fb[j + 2] * f + q[2] * b; } if (g > 0.02) { b = a * g; fb[j] += (p[0] - fb[j]) * b; fb[j + 1] += (p[1] - fb[j + 1]) * b; fb[j + 2] += (p[2] - fb[j + 2]) * b; } } }
}
/* the stream: the sky and the cloud stand in it, glints run down it; it leaves its bed in rain and freezes from the banks in snow */
function stream(k, S, Q, SQ) {
  var n, i, j, x, y, d, th = 1 + S.pu * 1.25, wq = mix(Q[11], mix(SQ[3], Q[7], 0.45), S.sn * 0.9), rf = 0.62 - 0.4 * S.sn, ed = mix(Q[9], Q[7], 0.45), gl = mix(wq, '#ffffff', 0.62 - 0.2 * k.nW), ice = mix(SQ[0], SQ[3], 0.35), sp = S.fl, jj, r, a, q0, q1, q2, bank = mix(ed, SQ[1], S.sn);
  for (n = 0; n < BI.length; n++) { i = BI[n]; d = BD[i]; if (d >= th + 0.32) continue; j = i * 3; if (d >= th) { a = 0.75; fb[j] += (bank[0] - fb[j]) * a; fb[j + 1] += (bank[1] - fb[j + 1]) * a; fb[j + 2] += (bank[2] - fb[j + 2]) * a; continue; }
    x = i & 127; y = i >> 7; jj = (clamp(Math.round(35 - (y - 43) * 1.35), 2, 35) * W + clamp(x + Math.round(Math.sin(y * 1.7 + k.t * 1.1) * 1.3), 0, 127)) * 3; q0 = wq[0] + (S.kb[jj] - wq[0]) * rf; q1 = wq[1] + (S.kb[jj + 1] - wq[1]) * rf; q2 = wq[2] + (S.kb[jj + 2] - wq[2]) * rf;
    r = n2(BP[i] * 0.2 - sp + 900, (d / th) * 2.4 + (y & 1) * 5 + 3); if (r > 0.66) { a = Math.min(0.8, (r - 0.66) * 6); q0 += (gl[0] - q0) * a; q1 += (gl[1] - q1) * a; q2 += (gl[2] - q2) * a; }
    if (S.sn > 0.3) { a = clamp((S.sn - 0.3) * 1.43 - (1 - d / th) * 2.4, 0, 1) * 3; if (a > 1) a = 1; q0 += (ice[0] - q0) * a; q1 += (ice[1] - q1) * a; q2 += (ice[2] - q2) * a; }
    fb[j] = q0; fb[j + 1] = q1; fb[j + 2] = q2; }
}
/* ---------- far off: a small train on its way along the foot of the hills ---------- */
function train(k, S, Q) {
  var x = S.tx, i, q, y = 40, hz = Q[2], f = 1 - S.w[4] * 0.9, r = mix(nq(k, '#e0503c'), hz, 0.15), c = mix(nq(k, '#fff0d8'), hz, 0.12), d = mix(nq(k, '#4c4868'), hz, 0.2), st = mix(hz, '#ffffff', 0.55 - 0.25 * k.nW), li = mix(nq(k, '#7488b0'), '#ffd878', 1 - k.dw); if (x < -40 || x > 190) return;
  for (i = 0; i < 9; i++) { var p = (k.t * 0.35 + i / 9) % 1, X = x + 2 - p * 26 + p * p * (6 + S.wd * 22), Y = 37.5 - p * 5 * (1 - S.wd * 0.6); rect(X, Y, p > 0.3 ? 3 : 2, p > 0.5 ? 2 : 1, st, 0.8 * (1 - p)); if (p > 0.25) px(X + 1, Y - 1, st, 0.6 * (1 - p)); }
  if (f < 0.12) return; rect(x, y - 1, 5, 2, r, f); rect(x, y - 2, 2, 1, r, f); px(x + 3, y - 2, d, f); hl(x, y + 1, 5, d, f); for (i = 1; i < 4; i++) { X = x - i * 6; rect(X, y - 1, 5, 2, c, f); hl(X, y - 2, 5, r, f); px(X + 1, y - 1, li, f); px(X + 3, y - 1, li, f); hl(X, y + 1, 5, d, f); hl(X + 5, y + 1, 1, d, f); }
}
/* ---------- house, wheel and poplars ---------- */
function poplar(k, S, Q, X, top, w, ph) {
  var y, x, h = 50 - top, f, hw, L, D, M, Hh, s, sw = Math.sin(k.t * (1.1 + S.wd) + ph) * (0.5 + S.wd * 1.1) + S.wd * 3.4 + S.gu * S.wd * 2, sn = S.sn, l;
  M = mix(Q[7], Q[9], 0.5); D = mix(mix(Q[7], Q[3], 0.2), '#142440', 0.22); L = mix(Q[9], Q[10], 0.45); Hh = mix(L, Q[10], 0.7); vl(X, 49, 3, nq(k, '#8c6c70')); vl(X + 1, 49, 3, nq(k, '#6c5060'));
  for (y = 0; y < h; y++) { f = y / h; hw = w * Math.pow(Math.sin(Math.min(1, f * 1.15 + 0.06) * PI * 0.62), 0.8) * (f > 0.88 ? (1 - f) * 8 : 1); s = sw * (1 - f) * (1 - f); for (x = -Math.ceil(hw + 1); x <= hw + 1; x++) { l = hsh(x * 3.7 + y * 1.3 + ph); if (Math.abs(x) > hw + (l - 0.5) * 1.3) continue; var u = (x / (hw + 0.5)) * -k.lx + (hsh((x >> 1) * 2.1 + (y + x >> 1) * 5.9 + ph) - 0.5) * 1.1, q = u > 0.75 ? Hh : u > 0.2 ? L : u > -0.5 ? M : D; if (sn > 0.1 && hsh(x * 9.1 + y * 2.7) < sn * 0.5 && u > -0.4) q = k.wt; px(X + Math.round(s) + x, top + y, q); } }
}
function house(k, S, Q) {
  var i, w = nq(k, '#fff4e4'), w2 = nq(k, '#d4c4d4'), r = nq(k, '#ec5440'), r2 = nq(k, '#c43c44'), r3 = nq(k, '#ff8860'), d = nq(k, '#6c4c60'), b = nq(k, '#a87064'), g = nq(k, '#4c8ca4'), sn = S.sn, lit = S.lp, y, a, li = mix(nq(k, '#5c7ca4'), '#ffd46c', lit), lft = k.nW > 0.5;
  rect(22, 43, 21, 8, w); rect(lft ? 22 : 36, 43, 7, 8, w2); hl(22, 50, 21, nq(k, '#a49cb0')); hl(22, 43, 21, mix(w2, d, 0.35));
  /* the roof: long and red, its ridge a little shorter than the eaves */
  for (y = 0; y < 8; y++) { a = Math.floor(y * 0.6); i = 25 - a; hl(i, 35 + y, 33 - 2 * 6 + a * 2 - (y > 6 ? 0 : 1) - 1, y === 0 ? r3 : y < 3 ? mix(r3, r, 0.6) : (y & 1) ? r : r2); } for (i = 0; i < 6; i++) hl(26 + (i * 7) % 15, 37 + i, 3, i & 1 ? r3 : r2, 0.7);
  if (sn > 0.05) { for (y = 0; y < 7; y++) { a = clamp(sn * 9 - y * 0.8, 0, 1); if (a > 0) hl(25 - Math.floor(y * 0.6), 35 + y, 20 + Math.floor(y * 0.6) * 2, y > 4 ? mix(k.wt, Q[3], 0.35) : mix(k.wt, Q[3], 0.08), a); } hl(24, 34, 20, k.wt, clamp(sn * 3 - 1.5, 0, 1)); }
  rect(28, 31, 4, 6, nq(k, '#c87c68')); hl(27, 31, 6, nq(k, '#e8b098')); vl(31, 32, 5, nq(k, '#94586c')); if (sn > 0.4) hl(27, 30, 6, k.wt, clamp(sn * 3 - 1.2, 0, 1));
  rect(24, 45, 3, 3, li); rect(34, 45, 3, 3, li); px(25, 46, mix(li, d, 0.35)); vl(23, 45, 3, g); vl(27, 45, 3, g); vl(33, 45, 3, g); vl(37, 45, 3, g); rect(29, 46, 3, 5, b); vl(31, 46, 5, d); hl(28, 45, 5, d);
  if (sn > 0.5) { hl(24, 48, 3, k.wt); hl(34, 48, 3, k.wt); }
  /* hanging ice under the eaves */
  a = Math.max(S.sn, S.slu * 0.8); if (a > 0.4) for (i = 0; i < 6; i++) vl(24 + i * 3 + (i & 1), 43, Math.round((a - 0.3) * (2 + i % 2)), k.wt, 0.9);
  if (lit > 0.03) { a = 0.42 * lit * (1 - 0.75 * k.dw); gl9(k, 25, 46, 10, '#ffb050', a); gl9(k, 35, 46, 11, '#ffb050', a); }
}
function gl9(k, x, y, r, q, a) { S9.push([x, y, r, q, a]); }
var S9 = [];
/* the wheel: eight straight spokes, soft at the edge so that they never step, sixteen paddles on the rim; it stands on the house wall with its foot in the stream, which drives it from below */
function mill(k, S, Q) {
  var x, y, r, a, p, i, X = 48, Y = 46, q1 = nq(k, '#f0b87c'), q2 = nq(k, '#8c5850'), q3 = nq(k, '#ffe4b0'), dk = nq(k, '#4c4468'), st = TAU / 8, an = S.wa, wt = mix(Q[11], '#ffffff', 0.75), wq = mix(Q[11], Q[2], 0.2), sg = k.nW > 0.5 ? -1 : 1, sn = S.sn, n;
  for (y = -8; y <= 8; y++) for (x = -8; x <= 8; x++) { r = Math.sqrt(x * x + y * y); if (r > 7.45) continue; if (r > 6.2) { a = x * sg + y; px(X + x, Y + y, a < -3 ? q3 : a < 6 ? q1 : mix(q1, q2, 0.5)); continue; } px(X + x, Y + y, dk, 0.72); a = (Math.atan2(y, x) - an) / st; a = (a - Math.round(a)) * st; if (r < 1.5) px(X + x, Y + y, q3); else { p = 1.08 - Math.abs(Math.sin(a) * r); if (p > 0.08) px(X + x, Y + y, q1, Math.min(1, p * 1.25)); } }
  for (i = 0; i < 16; i++) { a = an + i * TAU / 16; px(X + Math.round(Math.cos(a) * 8.1), Y + Math.round(Math.sin(a) * 8.1), q2); }
  if (sn > 0.4) { a = clamp(sn * 2 - 0.8, 0, 1); hl(X - 3, Y - 8, 7, k.wt, a); hl(X - 5, Y - 7, 3, k.wt, a); hl(X + 3, Y - 7, 3, k.wt, a); vl(X - 7, Y + 3, 3, k.wt, a); vl(X + 6, Y + 3, 2, k.wt, a); }
  /* the foot stands in the water */
  hl(X - 6, Y + 6, 13, wq, 0.62); hl(X - 7, Y + 7, 15, wq, 0.85); hl(X - 7, Y + 8, 15, wq, 1);
  n = clamp(S.wv * 1.3, 0, 1) * (1 - sn); if (n < 0.05) return;
  /* paddles come up on the left and let their water fall; white water where they leave the stream */
  for (i = 0; i < 9; i++) { p = (k.t * (0.9 + (i % 3) * 0.13) + i * 0.29) % 1; a = Math.PI - 0.75 + (i % 5) * 0.3; x = X + Math.cos(a) * 8.4 - p * 1.2; y = Y + Math.sin(a) * 8; y += (53 - y) * p * p; px(Math.round(x), Math.round(y), wt, 0.95 * n); if (p > 0.3) px(Math.round(x), Math.round(y) - 1, wt, 0.5 * n); }
  for (i = 0; i < 8; i++) { p = (k.t * (1.3 + i * 0.11) + i * 0.37) % 1; px(Math.round(X - 6 - p * 5), Math.round(Y + 7 - Math.sin(p * PI) * (1.4 + S.pu * 2.6) * (0.5 + (i % 3) * 0.4)), wt, 0.95 * n); }
  hl(X - 10 + Math.round(Math.sin(k.t * 2)), Y + 7, 5, wt, 0.8 * n); hl(X - 8, Y + 8, 6, wt, 0.6 * n);
}
function smoke(k, S, Q) {
  var i, v = 1 - S.w[6] * 0.5 - S.w[10] * 0.3, p, x, y, q = mix(mix(Q[2], '#ffffff', 0.35 + 0.35 * k.dw), Q[4], 0.25), n = 22, wd = S.wd; for (i = 0; i < n; i++) { p = (S.ph * 0.07 + i / n) % 1; y = 30 - p * (17 - wd * 11); x = 29 + p * p * (9 + wd * 34) + p * wd * 12 + Math.sin(p * 7 + i * 0.3 + k.t * 0.5) * (0.4 + p * 1.6); var h = (p > 0.55 ? 3 : 2) + Math.round(wd * p * 3); rect(x, y, h, p > 0.3 ? 2 : 1, q, 0.8 * v * (1 - p)); if (p > 0.4) px(x + 1, y - 1, q, 0.6 * v * (1 - p)); }
}
/* ---------- the flowers at our feet. x, height, kind, phase. 0 poppy 1 ox-eye daisy 2 larkspur 3 plumed grass 4 buttercup ---------- */
var FL = [[122, 27, 3, 0.4], [92, 19, 3, 2.1], [109, 24, 2, 1.2], [126, 21, 2, 3.3], [99, 20, 2, 4.4], [84, 13, 3, 5.2], [116, 22, 1, 0.9], [104, 15, 0, 2.7], [88, 12, 1, 3.9], [121, 15, 0, 5.6], [95, 13, 0, 0.2], [111, 13, 1, 4.9], [80, 8, 4, 1.8], [100, 8, 4, 3.1], [115, 8, 4, 0.6], [75, 6, 0, 2.2], [125, 9, 1, 1.5], [62, 5, 4, 4.1], [57, 4, 1, 5.0]];
var HD = [
  [['.HRRR.', 'HRRRRD', 'RRKKRD', '.RRDD.'], ['.RD.', '.RD.', '.GD.']],
  [['.W.W.', 'WWWWW', 'WYYWW', '.WWS.'], ['.W.', 'WWS', '.G.']],
  null, null, [['YHY', 'YYO'], ['YO', 'G.']]];
function flowers(k, S, Q) {
  var i, j, n, F, x, h, f, B, X, Y, q, v, cl = S.cl9, hd, s, r, c, L = nq(k, '#58a850'), Ld = nq(k, '#2c7058'), sn = S.sn, wet = S.dr, col = { H: nq(k, '#ff8c60'), R: nq(k, '#f0402c'), D: nq(k, '#b82844'), K: nq(k, '#4c2848'), W: nq(k, '#fffaf0'), S: nq(k, '#c4c8e8'), Y: nq(k, '#ffd040'), O: nq(k, '#e8943c'), G: L }, bl = nq(k, '#5c74e8'), b2 = nq(k, '#94a8ff'), b3 = nq(k, '#4048b0'), gd = nq(k, '#f4d890'), g2 = nq(k, '#c89c74'), hl9 = mix(col.H, col.H, 0);
  if (sn > 0.02) { q = nq(k, '#a08898'); v = sn * 0.45; for (c in col) col[c] = mix(col[c], q, v); L = mix(L, q, sn * 0.6); Ld = mix(Ld, q, sn * 0.5); bl = mix(bl, q, v); b2 = mix(b2, q, v); b3 = mix(b3, q, v); }
  var rl = k.k1 * 0.75 + S.lfl * 0.7, rm = k.k2 * 0.55, rq = mix(k.gold, '#fff0e0', S.lfl * 0.6), rn = C('#d4e4ff');
  for (i = 0; i < FL.length; i++) { F = FL[i]; x = F[0]; h = F[1] * (1 - 0.14 * wet - 0.2 * sn); v = smooth01(gust(S, x, 60), 0.36, 0.7); B = h * (0.05 + S.wd * 0.3 + v * (0.12 + S.wd * 0.42) + (wet * 0.22 + sn * 0.42) * (i % 3 === 1 ? -1 : 1)) + Math.sin(k.t * (1.4 + F[3] * 0.1) + F[3]) * (0.5 + S.wd * 0.7) * h / 20 - S.hit[i] * 2; n = Math.ceil(h); var dh = Math.min(h * 0.4, B * B / h * 0.5) + S.hit[i] * 1.5, w = F[2], px0 = 0, py0 = 0;
    for (j = 0; j <= n; j++) { f = j / n; X = Math.round(x + B * Math.pow(f, 1.7)); Y = Math.round(64 - (h - dh * f) * f); px(X, Y, j < n * 0.45 ? Ld : L); if (w !== 3 && j === (n * 0.35 | 0) && h > 9) { px(X - 1, Y, L); px(X - 2, Y - 1, L); px(X + 1, Y - 1, Ld); px(X + 2, Y - 2, L); }
      if (w === 2 && f > 0.42) { var ta = f > 0.86 ? 0 : 1; if (ta) { px(X - 1, Y, (j & 1) ? bl : b2); px(X + 1, Y, b3); if (j % 3 === 0 && f < 0.7) { px(X - 2, Y, bl); px(X + 2, Y, b3); } } px(X, Y, (j & 1) ? b2 : bl); if (rl > 0.03) px(X - ta, Y, rq, rl); if (rm > 0.03) px(X + ta, Y, rn, rm); if (sn > 0.35 && j % 3 === 0) px(X - 1, Y, k.wt); }
      if (w === 3 && f > 0.6) { px(X, Y, gd); if (f < 0.93) { px(X + 1, Y, (j & 1) ? gd : g2); if (j & 1) px(X - 1, Y, gd); } if (rl > 0.03) px(X - 1, Y, rq, rl * 0.7); if (sn > 0.35 && (j & 1)) px(X, Y, k.wt); }
      px0 = X; py0 = Y; }
    if (HD[w]) { hd = HD[w][w !== 4 && cl > 0.5 + (i % 4) * 0.1 - 0.15 ? 1 : w === 4 && cl > 0.9 ? 1 : 0]; r = hd[0].length >> 1; for (j = 0; j < hd.length; j++) { s = hd[j]; for (n = 0; n < s.length; n++) if (s[n] !== '.') { X = px0 - r + n; Y = py0 - hd.length + 1 + j; px(X, Y, col[s[n]]); if (rl > 0.03 && (n === 0 || s[n - 1] === '.')) px(X, Y, rq, rl); if (rm > 0.03 && (n === s.length - 1 || s[n + 1] === '.')) px(X, Y, rn, rm); } } if (sn > 0.3) { hl(px0 - r + 1, py0 - hd.length, Math.max(2, r * 2 - 1), k.wt, clamp(sn * 3 - 1, 0, 1)); hl(px0 - r, py0 - hd.length + 1, Math.max(2, r * 2), k.wt, clamp(sn * 3 - 1.4, 0, 1)); } } }
}
/* long grass round their feet */
var BLD = null;
function grass(k, S, Q) {
  var i, j, b, h, B, v, q, f; if (!BLD) { BLD = []; for (i = 0; i < 104; i++) { var x = 54 + Math.pow(hsh(i * 3.7), 0.75) * 74; BLD.push([x, 2.5 + (x - 50) / 78 * 7 * (0.5 + hsh(i * 7.9) * 0.8), i % 4, hsh(i * 1.9) * 6]); } BLD.sort(function (a, c) { return c[1] - a[1]; }); }
  var A = [mix(Q[9], Q[7], 0.55), mix(Q[9], Q[7], 0.15), mix(Q[9], Q[8], 0.4), mix(Q[8], Q[10], 0.5)], wt = k.wt, wd = S.wd, sn = S.sn; if (sn > 0.02) for (i = 0; i < 4; i++) A[i] = mix(A[i], mix(Q[7], wt, 0.25 + i * 0.12), sn * 0.7);
  for (i = 0; i < BLD.length; i++) { b = BLD[i]; h = b[1] * (1 - 0.25 * sn); v = smooth01(gust(S, b[0], 61), 0.36, 0.7); B = h * (0.1 + wd * 0.35 + v * (0.2 + wd * 0.6) + (b[2] === 1 ? -0.25 : 0) * (1 - wd)) + Math.sin(k.t * 1.7 + b[3]) * 0.6; q = A[b[2]]; for (j = 0; j < h; j++) { f = j / h; px(Math.round(b[0] + B * f * f), 63 - Math.round(j * (1 - Math.min(0.4, Math.abs(B) / h * 0.3))), f > 0.7 && b[2] > 0 ? A[Math.min(3, b[2] + 1)] : q); } if (sn > 0.4 && (i & 1)) px(b[0] + B, 63 - h * 0.85, wt); }
}
/* petals, seed fluff and, in the storm, torn leaves on the wind */
function drift(k, S) {
  var P = S.lf, i, p, want = S.w[2] * 24 + S.w[11] * 20 + S.w[0] * 9 + S.w[1] * 7 + S.w[3] * 4 + S.w[10] * 3 + S.w[7] * 4, q, v = 5 + S.wd * 34, cs = [nq(k, '#ffffff'), nq(k, '#ff6048'), nq(k, '#ffffff'), nq(k, '#ffc4d4'), nq(k, '#8098ff'), nq(k, '#fff0a0')], lf = nq(k, '#78b060');
  for (i = 0; i < 26; i++) { p = P[i]; if (!p) p = P[i] = { x: S.ct > 90 && i < want ? Math.random() * 128 : 140, y: 20 + Math.random() * 40, f: Math.random() * 6, s: 0.7 + Math.random() * 0.6, c: i % 6 }; if (p.x > 134) { if (i >= want) continue; p.x = -3 - Math.random() * 30; p.y = 26 + Math.random() * 36; p.s = 0.7 + Math.random() * 0.6; }
    p.x += v * p.s * k.dt; p.y += (Math.sin(k.t * 1.3 + p.f) * 5 - 0.6 - S.wd * 1.5) * k.dt; q = S.w[11] > 0.5 && (i & 1) ? lf : cs[p.c]; if (p.x < 0) continue; if ((p.c & 1) || S.wd > 0.3 && p.c !== 2) { if (Math.sin(k.t * 5 + p.f) > 0) rect(p.x, p.y, 2, 1, q); else { px(p.x, p.y, q); px(p.x + 1, p.y - 1, q); } } else px(p.x, p.y, q); }
}
function stars(k, S, v) {
  var i, a, r, x, y, b, q = C('#dce8ff'); if (v < 0.03) return; for (i = 0; i < 230; i++) { r = 6 + Math.sqrt(hsh(i * 2.9)) * 116; a = hsh(i * 5.3) * TAU + S.sr; x = 26 + Math.cos(a) * r; y = 6 + Math.sin(a) * r; if (x < 0 || x > 127 || y < 0 || y > 36) continue; b = i % 7 === 0 ? 1 : 0.42 + hsh(i) * 0.4; px(x, y, q, b * v); if (i % 21 === 0) { px(x + 1, y, q, 0.4 * v); px(x, y + 1, q, 0.4 * v); } } px(26, 6, '#ffffff', v);
  b = (k.t % 17) / 0.9; if (b < 1) for (i = 0; i < 10; i++) px(8 + b * 46 - i * 1.6, 19 + b * 8 - i * 0.28, '#ffffff', v * (1 - i / 10) * Math.sin(b * PI)); }
function sail() { return bk('cmsail', function () { var J = cinit(), y, x, m = { a: new Float32Array(74 * 24) }, L = [[34, 13, 13, 7], [44, 11, 10, 7], [24, 17, 12, 5], [54, 16, 12, 6], [40, 19, 20, 5], [62, 19, 9, 3], [14, 20, 10, 2.5], [30, 9, 6, 4]]; J.L = new Float32Array(48).fill(-99); for (y = 0; y < 8; y++) J.L.set(L[y], y * 4); for (y = 8; y < 12; y++) J.L.set([-99, -99, 1, 1], y * 4); J.p = [0.85, 1.3, 0.8, 0.5, 22]; J.up = 3; J.cx = 36; [['v', -0.72, -0.7], ['u', -0.9, 0.3], ['n', 0.8, -0.6]].forEach(function (q) { J.lx = q[1]; J.ly = q[2]; for (y = 0; y < CH; y++) crow(J, y); for (y = 0; y < CH; y++) ctone(J, y); m[q[0]] = new Float32Array(74 * 24); for (y = 0; y < 24; y++) for (x = 0; x < 74; x++) { m[q[0]][y * 74 + x] = clamp(J.v[y * CW + x] + 0.12 - Math.max(0, y - 14) * 0.03, 0, 0.99); m.a[y * 74 + x] = J.a[y * CW + x] * clamp((24 - y) / 3, 0, 1); } }); return m; }); }
/* five clean tones, no more */
function flat5(Q, k) { var a = [mix(Q[3], Q[4], 0.25), mix(Q[4], Q[3], 0.1), mix(Q[4], Q[5], 0.52), Q[5], mix(Q[5], Q[6], 0.8 - 0.25 * (k ? k.dw : 1))], o = [], i; for (i = 0; i < 16; i++) o.push(a[i < 4 ? 0 : i < 7 ? 1 : i < 9 ? 2 : i < 12 ? 3 : 4]); return o; }
function heavens(k, S, Q, lf, gq) {
  var w = S.w, x, y, q, v, bow = smooth01(S.bl, 0, 1) * clamp(1 - k.nW * 4, 0, 1); for (y = 0; y < CH; y++) row(y, g3([Q[0], Q[1], Q[2]], y / 42));
  if (k.nW > 0.02) stars(k, S, (w[0] + w[1] + w[2] + w[7] * 0.7 + w[10] * 0.6 + w[9] * 0.3) * k.nW);
  v = (k.k1 + w[4] * 0.7 * k.uW) * (1 - bow); v *= (1 - smooth01(w[10], 0, 0.5)); if (v > 0.02) { q = mix('#ffb060', Q[6], 0.3); halo(11, 34, 48, q, 0.42 * v); halo(11, 34, 18, q, 0.6 * v); v = k.uW * (w[0] + w[1] + w[2] + w[7] + w[10] + w[4] * 0.7) * (1 - bow); disc(11, Math.round(33 + 14 * k.nW), 5, '#fff2c0', Math.min(1, v * 1.4)); }
  v = w[4] * k.dw; if (v > 0.02) { halo(52, 24, 28, '#fff4d0', 0.5 * v); disc(52, 24, 5, '#fffcee', 0.75 * v); }
  v = (w[0] + w[1] + w[2] + w[4] * 0.7 + w[7] * 0.8 + w[10]) * k.nW * (1 - smooth01(w[10], 0, 0.5)); if (v > 0.02) { x = 118; y = Math.round(15 + 26 * (1 - k.nW)); halo(x, y, 28, '#8ca4e8', 0.5 * v); if (w[4] > 0.05) halo(x, y, 44, '#a8bce8', 0.4 * w[4] * k.nW); disc(x, y, 4, '#fbf4dc', v); rect(x - 2, y - 1, 2, 2, '#d8d4cc', v); px(x + 1, y + 2, '#d8d4cc', v); }
  if (S.sfr.on) STORMF.draw(S.sfr, fb, W, H, [k.dw, k.uW, k.nW], [Q[0], Q[1], Q[2]], null, null);
  cshade(S, flat5(Q, k), lf, gq); if (w[1] > 0.03) { var sc = sail(), X = Math.round(S.slx), i, da = (1 - w[1]) * 1.3, SR = flat5(Q, k), sv = k.nW > 0.5 ? sc.n : k.uW > 0.5 ? sc.u : sc.v; for (y = 0; y < 24; y++) for (x = Math.max(0, X); x < X + 74 && x < W; x++) { i = y * 74 + x - X; v = clamp(sc.a[i] - da, 0, 1); if (v > 0.03) px(x, y + 8, SR[sv[i] * 16 | 0], v); } }
  if (bow > 0.02) { var RQ = ['#ff6464', '#ffac48', '#fff080', '#68e8a0', '#58b4ff', '#b088f4'].map(C); for (y = 2; y < CH; y++) for (x = 30; x < W; x++) { var rd = Math.sqrt((x - 96) * (x - 96) + (y - 66) * (y - 66)); if (rd < 60 && rd >= 52) px(x, y, RQ[Math.min(5, (60 - rd) / 8 * 6 | 0)], 0.6 * bow * Math.min(1, (60 - rd) * 1.2, (rd - 51.4) * 1.2)); } }
}
/* the shower walks over the hills: a slanting veil between cloud and land */
function veil(k, q, xc, wd, y0, y1, v, sl) { var x, y, a, b, j; if (v < 0.02) return; for (y = y0; y < y1; y++) for (x = Math.max(0, Math.floor(xc - wd - 14)); x < Math.min(W, xc + wd + 14); x++) { a = (x - xc + (y - 40) * sl) / wd; a = 1 - a * a; if (a <= 0) continue; b = 0.4 + 0.8 * n2((x + y * sl) * 0.4 - k.t * 0.25 + 400, y * 0.05 + 2); b *= Math.min(1, a * 2) * Math.min(1, (y - y0 + 1) / 7) * Math.min(1, (y1 - y) / 4) * v; j = (y * W + x) * 3; fb[j] += (q[0] - fb[j]) * b; fb[j + 1] += (q[1] - fb[j + 1]) * b; fb[j + 2] += (q[2] - fb[j + 2]) * b; } }
/* the cloud come down to earth: a bank whose top rises and sinks */
function fog(k, q, v, tp0, y1, sd, sp, amp) { var x, y, tp, d, a, j; if (v < 0.02) return; for (x = 0; x < W; x++) { tp = tp0 + (N1(x * 0.014 - k.t * sp + sd) - 0.5) * amp + (N1(x * 0.05 - k.t * sp * 2 + sd * 3) - 0.5) * amp * 0.3; d = v * clamp(0.45 + (N1(x * 0.02 + sd * 5 + k.t * sp * 0.7) - 0.2) * 1.3, 0.35, 1); for (y = Math.max(0, Math.round(tp)); y < y1; y++) { a = d * Math.min(1, (y - tp + 0.5) / 5) * Math.min(1, (y1 - y) / 5); j = (y * W + x) * 3; fb[j] += (q[0] - fb[j]) * a; fb[j + 1] += (q[1] - fb[j + 1]) * a; fb[j + 2] += (q[2] - fb[j + 2]) * a; } } }
/* ---------- what lies on the ground ---------- */
var LAY = null;
function lying(k, S, Q) {
  var i, x, y, n, q, v; if (!LAY) { LAY = []; for (i = 0; i < 150; i++) { x = Math.floor(hsh(i * 3.3) * 128); y = 44 + Math.floor(Math.pow(hsh(i * 2.3 + 1), 0.8) * 20); if (x > 20 && x < 44 && y < 51) y += 8; if (BD[y * W + x] > 1.4 && TM[y * W + x] < 64) LAY.push([x, y]); } }
  if (S.hl > 0.02) { q = k.wt; for (i = 0; i < LAY.length * S.hl; i++) rect(LAY[i][0], LAY[i][1], LAY[i][1] > 52 ? 2 : 1, LAY[i][1] > 58 ? 2 : 1, q); v = clamp(S.hl * 2 - 0.7, 0, 1); for (x = 80; x < 128; x++) if (x % 5 !== 1) px(x, HX[x] - 3, q, v); for (x = 0; x < 20; x++) if (x % 4) px(x, 47 + (x < 9 ? 1 : 0), q, v); hl(24, 42, 18, q, v * 0.9); }
  if (S.slu > 0.03) { q = mix(mix(Q[9], nq(k, '#eef2fa'), 0.68), Q[2], 0.15); var d = mix(Q[11], Q[3], 0.3); for (i = 0; i < 34; i++) { x = LAY[i][0]; y = LAY[i][1]; n = Math.round((3 + (y - 42) * 0.42 + i % 4) * clamp(S.slu * 1.7 - (i % 7) * 0.1, 0, 1)); if (n < 2) continue; if (i % 3 === 0) { hl(x - (n >> 1), y, n, d); hl(x - (n >> 1) - 1, y - 1, n - 1, q); } else { hl(x - (n >> 1), y, n, q); if (y > 52) hl(x - (n >> 1) + 2, y + 1, n - 3, q); } } v = clamp(S.slu * 2 - 0.8, 0, 1); for (x = 80; x < 128; x++) if (x % 7 > 1) px(x, HX[x] - 2, q, v); hl(24, 40, 8, q, v); hl(35, 41, 7, q, v); }
}
/* water off the roof, and the meadow under water */
function spill(k, S, Q) {
  var v = clamp(S.pu * 1.5 - 0.35, 0, 1) * clamp(S.rn, 0, 1), i, j, y, n, q = mix(Q[11], '#ffffff', 0.6), w = mix(Q[11], Q[2], 0.3), f = clamp(S.pu * 2.4 - 1.35, 0, 1);
  if (f > 0.02) for (i = 0; i < 40; i++) { y = 53 + (i * 7) % 11; n = Math.round((7 + (i * 5) % 13) * f); j = ((i * 29 + k.t * (3 + i % 3)) % 150) - 14; if (n > 1) { for (var x = Math.max(0, Math.round(j)); x < Math.min(W, j + n); x++) if (TM[y * W + x] < 48 && BD[y * W + x] > 1) px(x, y, i % 4 ? w : q, 0.75); } }
  if (v > 0.03) for (i = 0; i < 14; i++) { j = i & 1 ? 21 : 43; y = 43 + ((k.t * 26 + i * 5.3) % 9); if (i < 14 * v) vl(j + (i % 3 === 0 ? (i & 1 ? -1 : 1) : 0), y, 2, q, 0.85); }
}
/* ---------- rain, snow, hail: one pool; each piece falls to its own spot and keeps the weather it started in ---------- */
var SLO = [0.16, 0.03, 0.1, 0.24, 0.3, 0.68], VEL = [66, 106, 72, 52, 6.5, 92], AMT = [0.42, 0.98, 0.34, 0.42, 0.44, 0.72], KND = [5, 6, 7, 8, 9, 11];
function pick(S, q, warm) { var I = S.I, r = Math.random(), z = 0, m; q.k = -1; for (m = 0; m < 6; m++) { z += I[m]; if (r < z) { q.k = m; break; } } q.w = Math.random() * 0.9; if (q.k < 0) return; q.y = warm ? Math.random() * 60 : -2 - Math.random() * 26; q.s = SLO[q.k]; q.l = 45 + Math.random() * 18; q.x = Math.random() * 128 - q.s * (q.l - q.y); q.b = 0; q.h = Math.random() * 6; q.v = VEL[q.k] * (0.85 + Math.random() * 0.3) * (q.k === 4 ? 0.8 + q.f * 0.3 : 1); if (q.y > q.l) q.y = q.l - 1; }
function fall(k, S) {
  var I = S.I, i, q, n = 175, x, y, j, A = S.dp, to, sum = 0, L, f; for (i = 0; i < 6; i++) { to = S.on === KND[i] && S.ct > 3 ? AMT[i] : 0; I[i] = to > I[i] ? Math.min(to, I[i] + k.dt * (0.012 + I[i] * 0.45)) : Math.max(to, I[i] - k.dt * (0.02 + I[i] * 0.4)); sum += I[i]; }
  if (!A) { A = S.dp = []; for (i = 0; i < n; i++) A.push({ k: -1, w: 1e-9, f: i % 3 ? 1 : 0.7, x: 1e-9, y: 1e-9, s: 1e-9, l: 1e-9, v: 1e-9, b: 0, h: 1e-9, vy: 1e-9 }); if (S.ct > 90) { sum = 0; for (i = 0; i < 6; i++) sum += I[i] = S.on === KND[i] ? AMT[i] : 0; for (i = 0; i < n; i++) pick(S, A[i], 1); } }
  S.rn = I[0] + I[1] + I[5]; if (sum < 0.002 && !S.live && !S.sp.length) return; var c1 = nq(k, '#f4faff'), c2 = nq(k, '#b4ccec'), cs = k.wt; if (k.dw < 1) c1 = mix(c1, '#c4d8f8', 0.5 * (1 - k.dw)); S.live = 0;
  for (i = 0; i < n; i++) { q = A[i]; if (q.k < 0) { q.w -= k.dt; if (q.w < 0 && sum > 0.004) pick(S, q); continue; } S.live = 1;
    if (q.b) { q.vy += 95 * k.dt; q.y += q.vy * k.dt; q.x += q.s * k.dt; if (q.y > q.l) { q.y = q.l; q.b++; q.vy = -15 / q.b; if (q.b > 3) { q.k = -1; continue; } } rect(q.x, q.y - 1, 2, 2, cs); continue; }
    q.y += q.v * k.dt; q.x += q.v * q.s * k.dt;
    if (q.y >= q.l) { if (q.k === 2) { if (q.x > 74) { for (j = 0; j < 12; j++) if (Math.abs(FL[j][0] - q.x) < 2) S.hit[j] = 1; } q.b = 1; q.y = q.l; q.vy = -20 - Math.random() * 14; q.s = Math.random() * 18 - 8; continue; } if (q.k !== 4 && S.sp.length < 46) S.sp.push([q.x, q.l, 1e-9, q.k]); pick(S, q); if (q.k >= 0) { y = -2 - Math.random() * 20; q.x += q.s * (y - q.y); q.y = y; } continue; }
    x = q.x; y = q.y; if (q.k === 4) { x = Math.round(x + Math.sin(k.t * 0.9 + q.h) * 1.8); y = Math.round(y); if (q.f === 1) rect(x, y, 2, 2, cs); else px(x, y, cs); continue; } if (q.k === 2) { rect(x, y, 2, 2, cs); continue; }
    if (q.k === 3) { if (i & 1) { px(x, y, cs); px(x + 1, y, cs); px(x, y + 1, c2); } else for (j = 0; j < 3; j++) px(x - j * q.s, y - j, c2, 0.9 - j * 0.2); continue; }
    L = [4, 9, 0, 0, 0, 6][q.k] - (q.f < 1 ? 2 : 0); for (j = 0; j < L; j++) px(x - j * q.s, y - j, j < 2 && q.f === 1 ? c1 : c2, (q.f < 1 ? 0.55 : 0.9) * (1 - j / L * 0.6)); }
  for (i = S.sp.length - 1; i >= 0; i--) { q = S.sp[i]; q[2] += k.dt * 3.6; f = q[2]; if (f > 1) { S.sp.splice(i, 1); continue; } j = clamp(q[1] | 0, 0, 63) * W + clamp(q[0] | 0, 0, 127); if (BD[j] < 1 + S.pu * 1.25) { hl(q[0] - 1 - f * 3, q[1], 2, c1, 0.8 * (1 - f)); hl(q[0] + f * 3, q[1], 2, c1, 0.8 * (1 - f)); } else { px(q[0] - 1 - f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); px(q[0] + 1 + f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); if (q[3] === 1) px(q[0], q[1] - 2 - f * 2, c1, 0.8 * (1 - f)); } }
}
/* long shadows at dusk away from the low sun, short soft ones under the moon */
function longs(k, S, Q) {
  var v = k.k1 * 0.5, i, y, q = mix(Q[7], '#141c40', 0.45); if (v > 0.03) { for (i = 0; i < 26; i++) { hl(5 + i * 0.5, 52 + (i >> 2), 3 + (i >> 3), q, v * 0.5 * (1 - i / 30)); } for (y = 0; y < 4; y++) hl(22 + y * 3, 51 + y, 18 - y, q, v); for (i = 82; i < 128; i++) { y = HX[i] + 2; vl(i, y, 3, q, v); } }
  v = k.k2 * 0.35; if (v > 0.03) { for (y = 0; y < 3; y++) hl(16 - y * 3, 51 + y, 22, q, v * (1 - y * 0.25)); }
}
function keep(B, h, back) { if (back) fb.set(B, 0); else B.set(fb.subarray(0, W * h * 3)); }
var PUL = [0, 0, 0, 0, 0.05, 0.42, 1, 0.15, 0.45, 0, 0, 0.55], SUN9 = [1, 0.9, 1, 0.1, 0, 0, 0, 1, 0.05, 0.55, 0.7, 0.25], MOO9 = [1, 0.9, 1, 0.1, 0, 0, 0, 0.9, 0, 0.35, 0.8, 0];
var WSP = [0.7, 0.7, 0.9, 0.6, 0.45, 1.2, 2, 0.9, 0.9, 0.12, 0.6, 1.7], CLO = [0, 0, 0.1, 0.35, 0.7, 0.75, 1, 0.75, 1, 1, 0.1, 0.9], DRO = [0, 0, 0, 0.1, 0.2, 0.6, 1, 0.3, 1, 0.4, 0, 0.3];
var SHD = [0.42, 0.6, 0.42, 0, 0, 0, 0, 0.3, 0, 0, 0.12, 0], POO = [0, 0, 0, 0.1, 0, 0.12, 0, 0, 0, 0.14, 0, 0.42];
W3.add({ id: 'cumulusmeadow', name: 'Cumulus Meadow', how: 'One great summer cloud lives over a rolling meadow with a red-roofed mill, and is never the same twice. Clear: the tower climbs, leans and settles while its shadow slides over hill and stream. Partly: smaller clouds deal out shade and light. Windy: it is torn, gusts run through grass and flowers in bright waves, petals fly. Cloudy: it spreads into a soft lid. Fog: it has come down and only roof and treetops stand out. Rain and downpour walk over the hills to us and the stream leaves its bed. Hail knocks at the flowers; sleet and snow bend them. Lightning: the thunderhead glows from inside, far off. Storm: one pool of light runs under a black sky. At dusk the tower burns from the left and the window is lit; at night the moon silvers it while the stars wheel. A small train passes far away',
  ev: [
    { id: 'plane', mean: 700, dur: 16, noNight: true, ok: function (q) { return !q.storm && !q.rain && !q.snow; }, draw: function (e, q) { var x = -8 + e.p * 70, y = 26 - e.p * 13, i, a = env(e.p, 0.05, 0.85); for (i = 3; i < 26; i++) ep(x - i, y + i * 0.186, '#ffffff', a * 0.7 * (1 - i / 26)); er(x - 2, y, 4, 1, '#ffffff', a); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), t = k.t, S = c.st.cm9, i, j, n, q, v, on = o.page && IX[o.page] !== undefined ? IX[o.page] : k.storm ? 11 : k.snow ? 9 : k.rain ? 5 : k.cloudy ? 3 : o.wind >= 20 ? 2 : 0, fresh = !S; k.fl = 0; country();
    if (!S) { S = c.st.cm9 = { on: on, w: new Float64Array(12), v: new Float64Array(12), gw: new Float64Array(12), ct: 99, up: 1e-9, el: k.el, sn: on === 9 ? 1 : 1e-9, slu: on === 8 ? 1 : 1e-9, hl: on === 7 ? 1 : 1e-9, pu: PUL[on] + 1e-9, I: new Float64Array(6), sp: [], dp: null, live: 0, rn: 1e-9, hit: new Float64Array(FL.length), lf: [], G: [], NL: [], shx: 18.5, slx: -30.5, sh: SHD[on] + 1e-9, po: POO[on] + 1e-9, gp: 1e-9, am: 1e-9, wd: 1e-9, gu: 1e-9, wa: 1e-9, wv: WSP[on], fl: 1e-9, ph: 1e-9, tx: 24.5, sr: 1e-9, ln: 2.5, n9: 0, lt: 1e-9, lx: 80, ly: 20, lfl: 1e-9, wet: 0, stm: 0, bt: -1, bl: 0, hold: 75, gold: 1e-9, cl9: 1e-9, dr: DRO[on] + 1e-9, lp: 1e-9, fr: 0, kb: new Float32Array(W * CH * 3), sfr: null, off: 0, cdir: 1, A: null, B: null, N: null, cy: 0, cy2: 0, TL: null, TR: null, ty: 1 }; S.w[on] = S.v[on] = 1; S.gw[on === 9 ? 3 : on] = 1; S.wd = on === 2 ? 1 : on === 11 ? 1.15 : 0; }
    if (S.on !== on) { S.on = on; S.ct = 0; } S.ct += k.dt; var w = S.w, e = 1 - Math.exp(-k.dt * 0.5), dt = k.dt; for (i = 0; i < 12; i++) { S.v[i] += ((i === on ? 1 : 0) - S.v[i]) * e; w[i] += (S.v[i] - w[i]) * e; if (on !== 9 && S.ct > 3) S.gw[i] += ((i === on ? 1 : 0) - S.gw[i]) * (1 - Math.exp(-dt * 0.28)); }
    S.el += (k.el - S.el) * (1 - Math.exp(-dt * 0.35)); k.el = S.el; k.dw = clamp((k.el - 0.12) / 0.5, 0, 1); if (k.dw > 0.996) k.dw = 1; if (k.dw < 0.004) k.dw = 0; k.nW = k.dw > 0 ? 0 : 1 - clamp((k.el + 0.4) / 0.5, 0, 1); if (k.nW > 0.996) k.nW = 1; k.uW = 1 - k.dw - k.nW;
    k.lx = -0.72 * k.dw - 0.95 * k.uW + 0.8 * k.nW; k.ly = -0.7 * k.dw + 0.12 * k.uW - 0.6 * k.nW;
    var go = function (n, to, r, d) { if (S.ct > (d || 0)) S[n] += clamp(to - S[n], -r * dt, r * dt); };
    go('sn', on === 9 ? 1 : 0, 0.075, on === 9 ? 5 : 2.5); go('slu', on === 8 ? 1 : 0, 0.08, on === 8 ? 5 : 2.5); go('hl', on === 7 ? 1 : 0, 0.09, on === 7 ? 4.5 : 2.5); go('pu', PUL[on], on === 6 ? 0.08 : 0.05, 4); go('dr', DRO[on], 0.08, 3); go('sh', SHD[on], 0.06); go('wv', WSP[on], 0.12, 2);
    v = CLO[on]; if (k.nW > 0.4) v = 1; else if (k.uW > 0.5) v = Math.max(v, 0.62); if (S.sn > 0.25) v = 1; if (fresh) S.cl9 = v; S.cl9 += clamp(v - S.cl9, -0.09 * dt, 0.09 * dt);
    v = k.dw < 0.7 || on === 6 || on === 11 || on === 5 ? 1 : 0; if (fresh) S.lp = v; S.lp += clamp(v - S.lp, -0.4 * dt, 0.4 * dt);
    /* wind, and everything it carries on */
    S.wd += (w[2] + w[11] * 1.15 + w[7] * 0.15 - S.wd) * Math.min(1, dt); S.gp += dt * (0.16 + S.wd * 0.75); v = 0.55 + 0.45 * S.wd - 0.3 * (w[3] + w[5] + w[8] + w[4]) - 0.2 * w[6] + 0.1 * w[0]; S.am = v; S.gu = smooth01(gust(S, 14, 50), 0.36, 0.7); S.up += dt * (0.085 + w[0] * 0.05 + w[2] * 0.04 + w[11] * 0.06); S.shx += dt * (5.5 + S.wd * 9); if (S.shx > 196) S.shx -= 260; S.slx += dt * (5.5 + S.wd * 9); if (S.slx > 138) S.slx -= 212; S.wa += dt * S.wv; S.fl += dt * (0.7 + S.wv * 0.9); S.ph += dt * (1 + S.wd); S.sr += dt * 0.007; S.tx += dt * 7; if (S.tx > 200) S.tx = -30; for (i = 0; i < FL.length; i++) S.hit[i] *= Math.exp(-dt * 5);
    /* a bow stands opposite the sun, and gold light runs over the land, only after a wet spell */
    if (on === 5 || on === 6 || on === 11) { S.wet = Math.min(10, S.wet + dt); S.bt = -1; S.gold = Math.min(1, S.wet / 10); } else if (on > 1 || k.nW > 0.05) { S.wet = 0; S.bt = -1; } else { if (S.wet >= 9) { S.bt = 0; S.hold = S.stm ? 34 : 65 + Math.random() * 20; } S.wet = 0; } if (on === 11) S.stm = 1; else if (on === 5 || on === 6) S.stm = 0; if (S.bt >= 0) { S.bt += dt; if (S.bt > S.hold + 9) S.bt = -1; } S.bl = clamp(S.bl + dt * (S.bt > 6 && !S.stm ? 0.17 : on < 2 ? -0.1 : -0.35), 0, 1);
    v = S.bt >= 0 && S.bt < 34 ? 0.38 * (1 - k.nW) : POO[on]; S.po += clamp(v - S.po, -0.05 * dt, 0.05 * dt);
    /* colours of the hour */
    var Q = [], ww, a0, a1, a2; for (j = 0; j < 12; j++) { a0 = a1 = a2 = 1e-7; ww = j > 7 ? S.gw : w; for (i = 0; i < 12; i++) if (ww[i] > 0.002) { n = ww[i]; q = PD[i][j]; v = n * k.dw; a0 += q[0] * v; a1 += q[1] * v; a2 += q[2] * v; q = PU[i][j]; v = n * k.uW; a0 += q[0] * v; a1 += q[1] * v; a2 += q[2] * v; q = PN[i][j]; v = n * k.nW; a0 += q[0] * v; a1 += q[1] * v; a2 += q[2] * v; } Q.push([a0, a1, a2]); }
    var SQ = [8, 9, 10, 11].map(function (j) { return [0, 1, 2].map(function (n) { return PD[9][j][n] * k.dw + PU[9][j][n] * k.uW + PN[9][j][n] * k.nW; }); });
    k.k1 = k.k2 = 0; for (i = 0; i < 12; i++) { k.k1 += w[i] * SUN9[i] * k.uW; k.k2 += w[i] * MOO9[i] * k.nW; } k.gold = mix('#ffd488', Q[6], 0.4); k.A1 = mix(mix(Q[9], Q[3], 0.5), '#1c2038', 0.2); k.A2 = mix(mix(Q[10], Q[5], 0.5), '#4c64b0', 0.4); k.b1 = 1.04; k.b2 = 0.74 + 0.1 * w[9]; k.wl = 0; k.tc = {}; k.wt = T3(k, '#ffffff', '#fff0e4', '#d4e2ff'); S9.length = 0;
    /* the sky is worked out on every other frame, the cloud on the frames between */
    S.ln -= dt; if (S.ln < 0 && (on === 11 && w[11] > 0.8)) { S.lt = 1; S.ln = 6 + (S.n9 % 3) * 1.3; S.n9 = (S.n9 + 1) % 5; S.lx = on === 10 ? [84, 74, 92, 78, 88][S.n9] : [100, 70, 114, 88, 60][S.n9]; S.ly = on === 10 ? [12, 24, 9, 20, 14][S.n9] : [10, 14, 18, 8, 12][S.n9]; } S.lt = Math.max(0, S.lt - dt * 0.62); var lf = Math.pow(Math.sin(S.lt * PI), 2) * (w[11] * 0.7), gq = C(mix('#ffe8c8', '#f4dcff', k.nW)); 
    var sf = S.sfr || (S.sfr = STORMF.make({ id: 'cumulusmeadow', x0: 0, x1: 128, y1: 42, top: 1, base: 29, ground: 40, size: 'wide', free: [48, 112], light: -1, from: -1 })); STORMF.step(sf, w[10], k.t); S.lfl = Math.max(lf, sf.flash) * 0.8;
    /* the fair cloud leaves to the right as the storm comes, and sails back in from the left after it */
    v = smooth01(w[10], 0.02, 0.85); if (on === 10) S.cdir = 1; else if (v > 0.995) S.cdir = -1; S.off = v < 0.005 ? 0 : Math.round(v * (S.cdir < 0 ? -130 : 96));
    if (fresh || S.fr & 1) cfield(S, k); if (fresh || !(S.fr & 1)) { heavens(k, S, Q, lf, gq); keep(S.kb, CH); } else keep(S.kb, CH, 1); S.fr++;
    lands(k, S, Q, SQ); q = mix(Q[4], Q[5], 0.35); paint(S, 30, H);
    v = w[5] * 0.8 + w[6] * 0.6 + w[8] * 0.5 + w[11] * 0.8; veil(k, q, 96 + Math.sin(t * 0.1) * 16, 24, 32, 47, w[7] * 0.7, -0.35); veil(k, q, (t * 3.4 + 30) % 190 - 30, 17, 16, 47, v, -0.35); veil(k, q, (t * 3.4 + 125) % 190 - 30, 13, 16, 47, v * 0.85, -0.35); 
    train(k, S, Q); waves(k, S, Q); stream(k, S, Q, SQ); lying(k, S, Q); if (S.pu > 0.2) spill(k, S, Q);
    var fq = mix(Q[2], '#ffffff', 0.1 * k.dw); fog(k, fq, w[4] * 0.9, 38, 52, 3, 0.012, 7); if (k.dw < 0.9) fog(k, mix(Q[2], '#ffffff', 0.12), (w[0] * 0.5 + w[1] * 0.35 + w[9] * 0.3 + w[3] * 0.3) * (1 - k.dw), 42.5, 50, 9, 0.01, 4);
    longs(k, S, Q); poplar(k, S, Q, 17, 25, 2.6, 1.3); poplar(k, S, Q, 4, 21, 3, 4.1); smoke(k, S, Q); house(k, S, Q); mill(k, S, Q); wallfront(k, S);
    fog(k, fq, w[4] * 0.95, 43, 63, 17, 0.016, 7); shades(k, S, Q);
    for (i = 0; i < S9.length; i++) { q = S9[i]; halo(q[0], q[1], q[2], q[3], q[4]); } if (S.lp > 0.05 && k.dw < 0.8) for (i = 0; i < 5; i++) hl(39 + Math.sin(t * 1.4 + i * 1.9) * 1.6 + (i & 1), 54 + i, 5 - i % 3, '#ffc868', 0.55 * S.lp * (1 - k.dw) * (1 - w[4] * 0.7) * (BD[(54 + i) * W + 42] < 1 + S.pu ? 1 : 0));
    grass(k, S, Q); flowers(k, S, Q); drift(k, S); fall(k, S);
  } });
/* the wall by the house stands before the poplars */
function wallfront(k, S) { var x, y, i, q; for (y = 47; y < 53; y++) for (x = 0; x < 22; x++) { i = y * W + x; if (TM[i] < 64) continue; q = S.sn * 1.35 > SM[i] ? S.NL[TM[i]] : S.G[TM[i]]; px(x, y, q); } }
