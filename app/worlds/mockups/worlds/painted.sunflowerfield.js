/* Sunflower Field, nobody about. We stand in the field: Old Bend hangs over from the left, the Dame stands in full bloom on the right, the Young One and the Late One in front of her. A dirt lane runs between the rows to a white farmhouse and a round stone tower that carries a wind wheel, violet hills behind. The sun goes down in the gap left of the tower; the moon comes up behind the Dame. Wind blows to the right. */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
function sp(s) { return s.split(' ').map(C); }
/* sky top, middle, horizon | cloud deep, shade, light, crest | hills, far field | leaf light, middle, dark | petal light, middle, deep | yard light, shade | shade tint */
var PD = [
  '#1f74e0 #62b4f6 #dcf2ec #8cb0e0 #c0d8f4 #f4faff #ffffff #86b2dc #f8d050 #98dc5c #48b05c #1f8068 #fff484 #ffce24 #f48a1c #fbe8c4 #e8c09c #6c88b8',
  '#3f8ad8 #8cc4ec #fbf0dc #7c9ad0 #b0c6e8 #f8f4f0 #fffdf4 #94b2d6 #f2cc5c #9cd864 #4cac60 #247c6c #fff280 #ffcc2c #f08c24 #f8e6c8 #dcb8a4 #6470a8',
  '#2a5cdc #6ea4f6 #fbf6cc #7ca4e8 #b4d0f8 #f4f8ff #ffffff #7ca4dc #fcd848 #b0ec5c #54bc58 #1c8868 #fff890 #ffd428 #f89018 #fdecc4 #ecc498 #6480c0',
  '#b4b6c2 #cecbcb #f2e6d2 #989cb0 #b4b4c0 #d4d0d0 #e8e2da #9ca8ba #dcc070 #98c478 #5c9c74 #3c7470 #f8e07c #ecb83c #d08040 #e8dccc #ccb4a8 #78789c',
  '#ece2cc #f6e9ca #fff1cc #e8dcc8 #efe4cc #f8eed4 #fff6de #e0d4c0 #eed694 #a8c884 #70a47c #588c80 #fbe680 #f0c048 #d88c44 #f4e6cc #dcc8b0 #a89890',
  '#8a8fac #aca8bc #e2cec6 #70749c #888cac #a8a8c0 #c4c0cc #8c94b4 #c8a868 #84b874 #4c9074 #306874 #f4d870 #e4ac3c #c07448 #c8b8c0 #a494ac #5c5c90',
  '#3e5088 #566ea2 #94a6c2 #3c4c80 #4c6090 #6880a8 #8498b8 #6478a0 #a09868 #6ca878 #3c8078 #285870 #e4cc70 #d0a044 #a86c50 #98a0b8 #7880a8 #384478',
  '#1c94dc #7cd0f0 #f4fdfa #5080c0 #84b0e0 #dcecfc #ffffff #84b8dc #ecd06c #98dc80 #44b080 #1c8080 #fff498 #fcd044 #e89038 #ecece4 #c8c8d0 #5878b0',
  '#8a9a9c #a6b2b0 #cdd2c6 #748488 #8c9a9c #a8b4b2 #c0c8c4 #8c9ca4 #b8a888 #a0a880 #74887c #54706c #e4cc80 #cca458 #a07858 #c4c8c4 #a0a8ac #5c6c7c',
  '#a4b8e4 #c6d3f1 #f3eef4 #94a8d8 #b4c4e8 #d8e0f4 #f8f8ff #a4b4dc #dcd8e8 #d8c8a0 #b49c88 #8c7c84 #f0d890 #dcb468 #b08868 #e2dee6 #c2c0d2 #7c88bc',
  '#3f7cd0 #9cb4ea #ffceac #6868ac #9890c8 #e4ccdc #fff4e0 #8c9cc8 #fcc050 #a8d864 #4ca868 #246c70 #fff08c #ffc430 #f07c30 #fce0c0 #d8a8a4 #5c5890',
  '#40446c #84708c #f8a870 #30345a #44486e #5c6088 #7c80a4 #6c6c94 #d89c5c #74a468 #447870 #2c5468 #ecc460 #d4983c #a8604c #9098b8 #686c98 #2c3058'].map(sp);
var PU = [
  '#4a50a0 #e87c60 #ffd860 #8c4c80 #d8685c #ffa050 #ffe890 #84548c #ffb03c #c0b848 #587c58 #28485c #fff490 #ffb42c #d05c30 #f8b070 #8c5c7c #503c70',
  '#3e74b4 #dca4b4 #ffdcac #6c6ca4 #b87c9c #f89c88 #ffd8a8 #786c9c #f8b868 #a8c068 #508070 #2c4c68 #fff09c #fcb444 #c86848 #f4bc9c #846890 #483c74',
  '#1c4c8c #5ca0b4 #fcf090 #40708c #88948c #f8c070 #fff4b0 #4c7c94 #fcd858 #b8d058 #488c64 #1c5464 #fffaa0 #fcc83c #c87830 #f0cc88 #706c88 #344870',
  '#5a5e7a #7a7a92 #f4a878 #4c5070 #646884 #888498 #d89c88 #606484 #b88c68 #7c9870 #4c706c #34505f #f0c870 #d09448 #98604c #ac98a0 #706c8c #3c4064',
  '#b8948c #d8a88c #fccc90 #a8888c #c49c8c #e0b094 #f8c89c #b89490 #dca878 #a09870 #6c7c70 #50646c #fcd480 #e8a850 #b87050 #dcb090 #a88890 #6c5c74',
  '#3a4068 #6c6c92 #e4bcac #30365c #4c5278 #7c80a4 #aca8c0 #545c84 #9c8070 #6c9070 #2c5260 #143044 #f0c870 #c48c44 #905850 #8c8498 #60608c #2c3058',
  '#283660 #3e5078 #6c80a2 #243058 #344468 #5c7098 #8ca0c0 #405478 #6c6c68 #508068 #264e5c #183448 #d8b86c #b48848 #805450 #6c7c98 #4c5c84 #202c54',
  '#2c4c88 #748cb8 #ffb06c #2c4478 #48649c #a08cac #ffc48c #587098 #e8a860 #98b870 #40846c #205068 #fff098 #f8b444 #c46c40 #e0c0b0 #78789c #34406c',
  '#4c5c66 #6a7a7a #a6ac9c #404e58 #54646c #70807e #909c94 #54686e #887c70 #7c8c78 #58706c #405860 #d4b878 #b08c58 #805c50 #94a09c #68787f #343f50',
  '#3c58a4 #7e96ce #e0cce0 #44589c #6880bc #98a8d8 #d0cce8 #6c80b8 #a8a8d0 #a898a0 #807890 #5c5c80 #ecc890 #c89870 #906c74 #b8b4cc #8884a8 #40508c',
  '#34346a #7c5088 #fc946c #34285c #5c3c74 #a4587c #f89080 #5c4478 #e88c50 #a0a058 #4c7464 #284460 #ffe484 #f8a83c #bc5c3c #d49c90 #70507c #342858',
  '#30304c #64506c #d87c50 #1e2038 #2e304a #464860 #64607a #40405c #7c5850 #587858 #345858 #243c4c #d8a854 #ac7438 #784840 #7c6c80 #504c6c #1c1c38'].map(sp);
var PN = [
  '#121e60 #263f90 #5c7cbc #28387c #40589c #7c98d0 #c8d8fc #30488c #7c8898 #5ca088 #2c6878 #1c3c64 #fce89c #c8a468 #846880 #7c8cc0 #4c5c98 #18245c',
  '#142a50 #2c547c #80a4b4 #2c4870 #447090 #88b0bc #dcf0ec #305878 #7c9490 #64a88c #2c7074 #18405c #fce8a0 #c4a86c #7c6c78 #789cb4 #486c90 #142c50',
  '#1e1a5c #40409c #9090d4 #3c3888 #605cb0 #a09ce0 #e4dcff #444498 #8c88a0 #70a890 #346c80 #20386c #ffe8a4 #ccA470 #8c6484 #8c88c8 #5854a0 #1c1858',
  '#2a3242 #3e4a5a #68747f #28303e #38444f #505c68 #6c7880 #384854 #6c6c64 #5c8474 #345c60 #20404c #ecd08c #b4905c #785c58 #707880 #4c5868 #1c2434',
  '#5c7088 #7a92a2 #9cb0b4 #54687f #6c8496 #88a0ac #a8bcc0 #64808f #98a498 #6c9488 #48747c #345c6c #f0dc9c #c4a870 #887870 #8ca0a8 #647c8c #34485f',
  '#1e2e50 #324870 #587094 #1c2c4c #2c4064 #507094 #7898b8 #2c4868 #586870 #488078 #204c5c #143048 #ecd090 #ac8c60 #705c68 #5c7898 #3c5478 #142440',
  '#1a1e48 #2e3464 #545c92 #1c2048 #2c305c #444c7c #64689c #30386c #54587c #407478 #28506c #1c345c #e0c88c #a08464 #685470 #5c649c #3c447c #141838',
  '#0e2664 #2e64a4 #94c4e0 #284c8c #4878b0 #94bce0 #f0fcff #346ca0 #8ca0a4 #5cb09c #287880 #144468 #fff0ac #ccac78 #847484 #90b0d4 #5478ac #102860',
  '#2a363a #3e4e52 #708080 #263236 #36464a #4e6064 #6c7e7e #3c5054 #6c706c #6c8478 #48646a #30484f #dcc890 #a48c68 #685c60 #748888 #4c6068 #1c2a30',
  '#263e80 #4e6eb4 #a8bce4 #304884 #4c68a8 #7c98cc #c0d0f4 #5070ac #8c9cc8 #8c8ca4 #646c94 #44508c #e8d0a0 #b09480 #746c84 #8c9cc8 #5c70a4 #283c7c',
  '#161638 #342f60 #74588c #1c1840 #342c5c #645488 #b49cc0 #38305c #7c6464 #5c8478 #305464 #1c3050 #f4d484 #b88c58 #745468 #746c98 #4c4878 #14122c',
  '#161822 #282c3e #545260 #12141c #1e222e #323848 #505868 #2c303f #54504c #44685c #284850 #1a303c #dcb878 #987048 #5c4448 #545c6c #383f50 #0e1018'].map(sp);
var CN = W * H, HZ = 35;

/* ---------- clouds: twelve lobes a sky (x y rx ry), a different arrangement for every weather ---------- */
var LB0 = [
  [58, 33, 12, 1.6, 68, 33.4, 10, 1.8, 50, 33.6, 8, 1.2, 116, 32, 16, 2, 100, 33, 12, 1.2, 60, 90, 9, 3, 70, 90, 9, 3, 80, 90, 9, 3, 90, 90, 9, 3, 60, 90, 9, 3, 50, 90, 9, 3, 40, 90, 9, 3],
  [58, 15, 9, 4, 66, 11, 7, 9, 73, 13, 8, 6.4, 81, 16, 8, 3.6, 53, 16.6, 6, 2.4, 118, 11, 12, 4, 126, 9, 9, 6, 110, 12, 8, 2, 84, 24, 9, 1.4, 60, 90, 8, 1.4, 60, 90, 10, 3, 60, 90, 8, 2],
  [70, 14, 16, 2, 58, 18, 13, 1.7, 48, 22, 10, 1.3, 86, 7, 16, 1.8, 104, 14, 13, 1.7, 120, 20, 10, 1.6, 66, 28, 9, 1.1, 114, 28, 12, 1.3, 98, 3, 12, 1.2, 54, 30, 7, 1, 60, 90, 9, 3, 70, 90, 9, 3],
  [20, 5, 50, 6, 84, 3, 40, 7, 118, 12, 34, 4, 8, 16, 30, 3, 60, 13, 34, 2.2, 100, 21, 30, 2.4, 40, 22, 32, 1.8, 76, 26, 30, 1.6, 120, 28, 22, 1.4, 14, 27, 24, 1.4, 56, 31, 22, 1, 96, 32, 24, 1],
  [30, 8, 50, 1.4, 100, 14, 40, 1.6, 60, 22, 40, 1.2, 60, 90, 9, 3, 70, 90, 9, 3, 80, 90, 9, 3, 90, 90, 9, 3, 60, 90, 9, 3, 50, 90, 9, 3, 40, 90, 9, 3, 60, 90, 9, 3, 60, 90, 9, 3],
  [66, 2, 40, 10, 100, 6, 36, 10, 126, 12, 22, 8, 30, 3, 30, 7, 6, 8, 20, 5, 58, 14, 24, 4, 84, 18, 22, 4, 112, 23, 20, 3, 40, 20, 20, 2, 70, 26, 18, 1.8, 20, 25, 20, 1.6, 96, 29, 24, 1.4],
  [10, 6, 34, 16, 44, 5, 34, 18, 82, 4, 38, 17, 116, 6, 28, 18, 26, 20, 24, 6, 62, 21, 26, 6, 98, 22, 26, 5, 126, 24, 18, 5, 8, 26, 18, 3, 44, 28, 20, 2.4, 80, 28, 22, 2.4, 112, 30, 20, 2],
  [78, 3, 22, 9, 98, 4, 22, 11, 118, 5, 20, 13, 62, 2, 14, 5, 110, 17, 16, 5, 90, 14, 14, 5, 72, 11, 10, 3, 126, 20, 10, 5, 54, 33, 10, 1.3, 66, 33, 9, 1, 60, 90, 9, 3, 60, 90, 9, 3],
  [24, 2, 54, 6, 90, 4, 50, 8, 6, 12, 30, 4, 54, 13, 32, 3.4, 110, 16, 32, 4, 30, 20, 32, 2.6, 78, 22, 32, 2.4, 122, 26, 22, 2, 54, 28, 26, 1.8, 12, 28, 20, 1.6, 92, 30, 30, 1.4, 60, 32, 22, 1],
  [62, 27, 16, 5, 48, 30, 12, 3, 76, 24, 14, 6, 110, 26, 22, 6, 6, 24, 16, 4, 40, 3, 50, 3, 104, 2, 44, 4, 60, 11, 30, 1.6, 92, 14, 24, 1.8, 124, 14, 12, 3, 16, 14, 24, 1.6, 66, 33, 16, 2],
  [112, 32, 14, 1.6, 124, 31, 9, 2, 100, 33, 10, 1.2, 8, 31, 10, 1.4, 60, 90, 9, 3, 70, 90, 9, 3, 80, 90, 9, 3, 60, 90, 9, 3, 50, 90, 9, 3, 60, 90, 9, 3, 60, 90, 9, 3, 60, 90, 9, 3],
  [124, 4, 30, 25, 100, 4, 28, 22, 78, 3, 24, 18, 54, 0, 24, 16, 26, -2, 26, 14, 114, 21, 20, 8, 92, 18, 14, 6, 70, 14, 12, 5, 46, 9, 12, 3, 122, 26, 14, 4, 104, 26, 10, 3, 6, 2, 16, 6]];
/* billow, stretch, firmness, darkening to the base, flat bases, tilt */
var CP = [[0.6, 1.8, 0.9, 0.2, 0.7, 0], [0.8, 1.5, 1.1, 0.5, 0.85, 0], [0.65, 3.6, 0.75, 0.1, 0.2, -0.24], [0.25, 5.8, 0.4, 0.5, 0.2, 0.03], [0.1, 6, 0.3, 0.2, 0, 0], [0.5, 3.1, 0.5, 0.65, 0.3, 0.04], [0.45, 2.4, 0.4, 0.8, 0.2, 0], [0.75, 1.6, 0.9, 0.8, 0.5, -0.04], [0.35, 5, 0.4, 0.6, 0.2, -0.06], [0.6, 2, 0.5, 0.25, 0.3, 0], [0.6, 2.2, 0.8, 0.3, 0.7, 0], [0.8, 2.1, 0.85, 0.85, 0.3, -0.08]];
var NV = (function () { var a = new Float32Array(1024), i; for (i = 0; i < 1024; i++) a[i] = hsh(i * 2.71 + 17); return a; })();
function n2(x, y) { var i = Math.floor(x), j = Math.floor(y), f = x - i, g = y - j; f = f * f * (3 - 2 * f); g = g * g * (3 - 2 * g); var a = (j & 31) << 5, b = (j + 1 & 31) << 5, c = i & 31, d = i + 1 & 31, p = NV[a + c], q = NV[b + c]; p += (NV[a + d] - p) * f; q += (NV[b + d] - q) * f; return p + (q - p) * g; }
function crow(J, y) {
  var L = J.L, p = J.p, A = p[0], sx = 1 / p[1], x, i, o = y * W, up = J.up, H0 = J.h, D0 = J.d, fl = 1 + p[4] * 1.9;
  for (x = 0; x < W; x++) {
    var yy = y - (x - 62) * p[5], u = x * sx + up * 2, wa = n2(u * 0.16 + 5, yy * 0.18 + up * 0.5) - 0.5, wb = n2(u * 0.16 + 37, yy * 0.18 + 6 + up * 0.5) - 0.5, wc = n2(u * 0.45 + 15, yy * 0.48 + up) - 0.5;
    var X = x + (wa * 5.4 + wc * 2.2) * A * (p[1] > 2 ? 2.4 : 1), Y = yy + (wb * 4 + wc * 1.6) * (0.3 + 0.7 * A), d = -9, s = 0;
    for (i = 0; i < 48; i += 4) { var a = (X - L[i]) / L[i + 2], b = (Y - L[i + 1]) / L[i + 3], q; if (b > 0) b *= fl; q = a * a + b * b; if (q > 2.2) continue; q = (1 - Math.sqrt(q)) * Math.min(L[i + 2], L[i + 3] * 1.3); if (q > d) { s = d; d = q; } else if (q > s) s = q; }
    if (s > 0 && d > 0) d += Math.min(d, s) * 0.3;
    var b1 = n2(u * 0.18 + 23 + wc * 0.5, yy * 0.21 + up * 0.8) - 0.5, b2 = n2(u * 0.42 + 7, yy * 0.46 + up * 1.2) - 0.5; b1 = Math.sqrt(b1 * b1 * 4 + 0.02); b2 = Math.sqrt(b2 * b2 * 4 + 0.03);
    D0[o + x] = d + (b1 * 1.5 + b2 * 1.4 - 1) * A; H0[o + x] = Math.sqrt(Math.max(0, d) * 14) + b1 * 4.4 * A + b2 * 1.7 * A;
  }
}
function ctone(J, y) {
  var o = y * W, x, H0 = J.h, D0 = J.d, p = J.p, V = J.v, M = J.a, lx = J.lx, ly = J.ly, e = HZ - 1, u = y > 1 ? W * 2 : y * W, dn = e - y > 1 ? W * 2 : (e - y) * W;
  for (x = 0; x < W; x++) { var j = o + x, l = x > 1 ? 2 : x, r = x < W - 2 ? 2 : W - 1 - x, gx = (H0[j + r] - H0[j - l]) * 0.15, gy = (H0[j + dn] - H0[j - u]) * 0.15, t = gx * -lx + gy * -ly; t = t / Math.sqrt(1 + gx * gx + gy * gy);
    V[j] = clamp(0.58 + t * 0.64 + (0.5 - y / 30) * p[3] * 0.62 + (x - 60) * lx * 0.003, 0, 0.999); M[j] = clamp(D0[j] * p[2] + 0.35, 0, 1); }
}
function cinit() { return { h: new Float32Array(CN), d: new Float32Array(CN), v: new Float32Array(CN), a: new Float32Array(CN), L: null, p: null, up: 0.5, lx: 0.5, ly: 0.5 }; }
function cset(S, k, J) { var i, n, dx; J.L = new Float32Array(48); J.p = new Float32Array(6); for (n = 0; n < 12; n++) if (S.w[n] > 0.002) { for (i = 0; i < 48; i++) J.L[i] += LB0[n][i] * S.w[n]; for (i = 0; i < 6; i++) J.p[i] += CP[n][i] * S.w[n]; }
  dx = S.w[1] * Math.sin(k.t * 0.05) * 5 + S.w[2] * Math.sin(k.t * 0.08) * 11; for (i = 0; i < 48; i += 4) { J.L[i] += dx * (i < 20 ? 1 : 0.6) + Math.sin(k.t * 0.11 + i) * 0.7; J.L[i + 1] += Math.sin(k.t * 0.16 + i * 1.7) * 0.5; } dx = S.w[7] * k.nW; if (dx > 0.01) { J.L[1] -= 8 * dx; J.L[5] -= 9 * dx; J.L[21] -= 24 * dx; J.L[25] -= 24 * dx; J.L[17] -= 5 * dx; } J.up = S.up; J.lx = k.lx; J.ly = k.ly; }
/* worked out a few rows a frame and blended from one state to the next */
function cfield(S, k) {
  var y, a, m = S.ct < 22 ? 4 : 2.2; if (!S.fA) { S.fA = cinit(); S.fB = cinit(); S.fN = cinit(); [S.fA, S.fB].forEach(function (J, i) { if (i) S.up += 0.03; cset(S, k, J); for (y = 0; y < HZ; y++) crow(J, y); for (y = 0; y < HZ; y++) ctone(J, y); }); cset(S, k, S.fN); S.cy = 0; S.cy2 = 0.5; }
  S.cy2 += m; while (S.cy < S.cy2 && S.cy < HZ + 2) { if (S.cy < HZ) crow(S.fN, S.cy); if (S.cy > 1) ctone(S.fN, S.cy - 2); S.cy++; }
  if (S.cy2 >= HZ + 4) { a = S.fA; S.fA = S.fB; S.fB = S.fN; S.fN = a; S.cy = 0; S.cy2 = 0.01; cset(S, k, S.fN); }
}
function cshade(S, R, lf, g) {
  var f = Math.min(1, S.cy2 / (HZ + 4)), a = S.fA, b = S.fB, av = a.v, bv = b.v, aa = a.a, ba = b.a, i = 0, n = HZ * W, j = 0, v, z, q, h, x, y, dx, dy, a0, a1, a2, fl = lf > 0.01, lx = S.lx, ly = S.ly;
  for (; i < n; i++, j += 3) { v = aa[i] + (ba[i] - aa[i]) * f; if (v < 0.03) continue; z = av[i] + (bv[i] - av[i]) * f; q = R[z * 24 | 0]; a0 = q[0]; a1 = q[1]; a2 = q[2];
    if (fl) { x = i & 127; y = i >> 7; dx = x - lx; dy = y - ly; h = 1 - (dx * dx + dy * dy * 1.6) / 560; h = h > 0 ? h * h * lf * (0.3 + 0.95 * z) : 0; if (h > 0.94) h = 0.94; a0 += (g[0] - a0) * h; a1 += (g[1] - a1) * h; a2 += (g[2] - a2) * h; }
    fb[j] += (a0 - fb[j]) * v; fb[j + 1] += (a1 - fb[j + 1]) * v; fb[j + 2] += (a2 - fb[j + 2]) * v; }
}
function ramp24(st) { var o = [], i; for (i = 0; i < 24; i++) { var t = i / 23 * (st.length - 1), j = Math.min(st.length - 2, Math.floor(t)); o.push(mix(st[j], st[j + 1], t - j)); } return o; }
var HT = {};
function halo(cx, cy, r, q, a) {
  var n = r + 1, T = HT[r], i, j, v, p, x0, x1, y1; if (!T) { T = HT[r] = new Float32Array(n * n); for (j = 0; j < n; j++) for (i = 0; i < n; i++) { v = i * i + j * j; if (v >= r * r) continue; v = 1 - Math.sqrt(v) / r; T[j * n + i] = v * (0.5 + 0.5 * v) * 1.5 / 255; } }
  q = C(q); cx |= 0; cy |= 0; var q0 = q[0] * a, q1 = q[1] * a, q2 = q[2] * a; x0 = Math.max(-r, -cx); x1 = Math.min(r, W - 1 - cx); y1 = Math.min(r, H - 1 - cy);
  for (j = Math.max(-r, -cy); j <= y1; j++) { var o = (j < 0 ? -j : j) * n; p = ((cy + j) * W + cx + x0) * 3; for (i = x0; i <= x1; i++, p += 3) { v = T[o + (i < 0 ? -i : i)]; if (v === 0) continue; fb[p] += (255 - fb[p]) * q0 * v; fb[p + 1] += (255 - fb[p + 1]) * q1 * v; fb[p + 2] += (255 - fb[p + 2]) * q2 * v; } }
}
function gl9(k, x, y, r, q, a) { if (k.Q) k.Q.push([x, y, r, q, a]); else halo(x, y, r, q, a); }

/* ---------- the place ---------- */
/* 1 hills, 2 far gold band, 3 leaf light, 4 leaf, 5 furrow, 6 yard, 7 yard shade, 8 verge, 9 far rows left of the field */

/* ---------- the place: fixed. 1 far ridge, 2 near ridge, 3 the farm's rise, 4 far band of gold, 5 field, 6 lane, 7 verge ---------- */
var GT = null, GS = null, GW = null, GG = null, GF = null, GL = null, GH = null, GU = null, CH = null, VX = 51, VY = 33.6, SUNX = 29, GN = 330;
function lanec(y) { var t = (y - 37) / 26; return 51 - 13 * t * (1 - t) * 1.6 - 5 * t; }
function lanew(y) { var t = Math.max(0, (y - 36.5) / 26); return 0.8 + Math.pow(t, 1.15) * 13.5; }
/* no small head behind the faces or against the stems of the big four */
function close9(x, y, s) { var i, h, a, b; if (x > 80 && x < 97 && y > 37 && y < 52) return true; for (i = 0; i < 4; i++) { h = HB9[i]; a = x - h.x; b = y - h.y; if (a * a + b * b < (h.r + s * 0.5 + 1) * (h.r + s * 0.5 + 1)) return true; if (i !== 1 && y > h.y && Math.abs(x - h.bx) < s * 0.5 + 2) return true; } return false; }
function windex(x, y) { return clamp((x - (y - 34) * 1.3 + 50) | 0, 0, GN - 1); }
function place() {
  if (GT) return; GT = new Uint8Array(CN); GS = new Float32Array(CN); GW = new Float32Array(CN); GG = new Float32Array(CN); GF = new Float32Array(CN); GL = new Float32Array(CN); GH = new Float32Array(CN); GU = new Int16Array(CN); var x, y, i, j, r, f, d, h1, h2, h3, c, w, u, e;
  for (x = 0; x < W; x++) { h1 = Math.round(30.6 - 4.2 * Math.exp(-Math.pow((x - 12) / 15, 2)) - 5.4 * Math.exp(-Math.pow((x - 80) / 17, 2)) - 2.4 * Math.exp(-Math.pow((x - 122) / 12, 2)) - N1(x * 0.02 + 7) * 1.2); h2 = Math.round(33.6 - 3.4 * Math.exp(-Math.pow((x - 60) / 17, 2)) - 2.6 * Math.exp(-Math.pow((x - 106) / 18, 2)) - 1.6 * Math.exp(-Math.pow((x - 4) / 14, 2)) - N1(x * 0.03 + 21)); h3 = Math.round(36.4 - 1.6 * Math.exp(-Math.pow((x - 49) / 15, 2)));
    for (y = Math.min(h1, h2); y < H; y++) { i = y * W + x; GU[i] = windex(x, y); GS[i] = n2(x * 0.11, y * 0.27) * 0.6 + n2(x * 0.33 + 9, y * 0.6) * 0.3; GW[i] = n2(x * 0.09 + 4, y * 0.3 + 8);
      c = lanec(y + 0.5); w = lanew(y + 0.5); u = (x + 0.5 - c) / w;
      if (y < 37 && y < h3) { GT[i] = y >= h2 ? 2 : 1; continue; } if (y < 37) { GT[i] = 3; continue; }
      if (Math.abs(u) < 1) { GT[i] = 6; e = Math.abs(u); GH[i] = e < 0.22 ? 0.62 : e < 0.38 ? 0.42 : e < 0.7 ? 0.14 : e < 0.86 ? 0.5 : 0.8; if (y < 42) GH[i] = 0.55; GL[i] = u; continue; }
      if (Math.abs(x + 0.5 - c) < w + 0.8 + (y - 37) * 0.06) { GT[i] = 7; continue; }
      if (y < 38) { GT[i] = 4; continue; } GT[i] = 5;
      /* rows run to one point; four samples a dot keep the far ones calm */
      for (j = 0; j < 4; j++) { r = (x + 0.125 + j * 0.25 - VX) / ((y + 0.5 - VY) * 0.62); f = r - Math.floor(r); if (f < 0.34) GG[i] += 0.25; else if (f < 0.56) GL[i] += 0.25; else if (f > 0.8) GF[i] += 0.25; }
      d = clamp((44 - y) / 5, 0, 1); GG[i] = Math.max(GG[i] * (0.25 + 0.75 * d), 0.5 * clamp((40 - y) / 2, 0, 1)); u = clamp((49 - y) / 8, 0, 1); GF[i] *= 1 - 0.75 * u; GG[i] += (0.3 - GG[i]) * 0.6 * u; GL[i] *= 1 - 0.6 * u; GL[i] = GL[i] * 0.8 + (1 - d) * (n2(x * 0.2 + 3, y * 0.4) > 0.58 ? 0.4 : 0); } }
  /* the heads stand on the crests of their rows: x, y, size, own numbers */
  CH = []; var ys = [40.2, 42, 44.3, 47.2, 50.8, 55.4, 61], sz = [1, 2, 3, 3, 4, 5, 6], n; for (n = 0; n < 7; n++) for (r = -7; r < 9; r++) { d = (ys[n] - VY) * 0.62; x = VX + (r + 0.17) * d + (hsh(r * 7.1 + n * 13) - 0.5) * d * 0.12; y = ys[n] + (hsh(r * 3.3 + n * 5) - 0.5) * (n > 3 ? 1.6 : 0.6); if (x < -2 || x > 130 || Math.abs(x - lanec(y)) < lanew(y) + sz[n] * 0.5 + 0.8 || (n > 2 || x > 80 && x < 97) && close9(x, y, sz[n])) continue; CH.push({ x: x + 1e-6, y: y + 1e-6, s: sz[n], a: hsh(r * 11.3 + n * 3.7), b: hsh(r * 5.9 + n * 8.1), c: hsh(r * 2.3 + n * 6.7), n: n }); }
}
/* the wind crosses the field from left to right: one table of how far it bends things and one of how much they gleam */
var WL = new Float32Array(GN), WB = new Float32Array(GN);
function winds(k, S) {
  var i, a, s, u, g = 0.12 + S.wn * 0.5, A = S.gA; for (i = 0; i < GN; i++) { a = (i - S.gx) / (i > S.gx ? 9 : 30); a = Math.exp(-a * a) * A; s = Math.sin(S.wp * 1.9 - i * 0.085) * 0.6 + Math.sin(S.wp * 1.25 - i * 0.043 + 2) * 0.4; WL[i] = s * g + S.wn * 0.4 + a; u = clamp((s - 0.35) * 1.9, 0, 1) * (0.2 + 0.5 * Math.min(1, S.wn * 1.4)) + a * 0.7; WB[i] = Math.min(0.75, u) * (1 - 0.8 * S.cov); }
}
function paint(k, S, Q) {
  var L = [], i, j, m, q, x, y, a, r, g, b, z, sc = k.sc, cv = S.cov, fw = S.fw, st = k.straw, d1 = S.dry, hz = Q[2], hp = S.hp, sq = mix(sc, Q[17], 0.26), vi = T3(k, '#8c7ce0', '#70488c', '#3c3c98'), gd = mix(mix(Q[13], Q[12], 0.25), st[2], Math.min(1, d1 * 1.2)), lt = mix(Q[9], st[1], d1), md = mix(Q[10], st[1], d1), fu = mix(Q[11], st[2], d1), hi = mix(mix(Q[12], Q[9], 0.35), '#ffffff', 0.12 * k.dw), wq = mix(mix(Q[2], Q[1], 0.55), Q[5], 0.5), wd = mix(wq, Q[17], 0.42), t9 = k.t, dr = mix(Q[16], Q[17], 0.3), un = S.w[11];
  if (un > 0.02) hi = mix(hi, mix(Q[9], '#d4e4dc', 0.5), un);
  L[1] = mix(mix(Q[7], vi, 0.34), hz, 0.42); L[2] = mix(mix(Q[7], vi, 0.42), Q[17], 0.12); L[3] = mix(mix(Q[9], Q[8], 0.35), st[1], d1 * 0.7); L[4] = mix(Q[8], st[1], d1 * 0.8); L[7] = mix(mix(Q[9], Q[8], 0.25), st[1], d1 * 0.7);
  if (cv > 0.02) { L[1] = mix(L[1], mix(sc, L[1], 0.45), cv); L[2] = mix(L[2], mix(sc, L[2], 0.3), cv); }
  for (y = 22; y < H; y++) { a = y > 36 && y < 50 ? (50 - y) / 13 * 0.3 : 0; for (x = 0, i = y * W; x < W; x++, i++) { m = GT[i]; if (!m) continue; j = i * 3;
      if (m === 5) { r = md[0]; g = md[1]; b = md[2]; z = GL[i]; if (z > 0) { r += (lt[0] - r) * z; g += (lt[1] - g) * z; b += (lt[2] - b) * z; } z = GF[i]; if (z > 0) { r += (fu[0] - r) * z; g += (fu[1] - g) * z; b += (fu[2] - b) * z; } z = GG[i]; if (z > 0) { r += (gd[0] - r) * z; g += (gd[1] - g) * z; b += (gd[2] - b) * z; }
        z = WB[GU[i]] * (1 - GF[i]); if (z > 0.02) { r += (hi[0] - r) * z; g += (hi[1] - g) * z; b += (hi[2] - b) * z; }
        if (cv > 0.02 && cv * 1.3 > GS[i] + GF[i] * -0.1 + 0.12) { q = GF[i] > 0.4 || GG[i] > 0.4 && y > 43 ? sq : sc; r = q[0]; g = q[1]; b = q[2]; } else if (hp > 0.02 && hp * 0.62 > GS[i] + 0.08) { r = sc[0]; g = sc[1]; b = sc[2]; } }
      else if (m === 6) { z = GL[i]; q = z < 0 ? -z : z; q = q < 0.24 && y > 42 ? k.mid : q > 0.38 && q < 0.7 && y > 41 ? k.rut : z < -0.7 ? k.ln2 : k.ln1; r = q[0]; g = q[1]; b = q[2];
        if (fw > 0.02) { z = fw * 1.12 - GH[i] - GW[i] * 0.22 + 0.06; if (z > 0) { q = z < 0.05 ? wd : wq; r = q[0]; g = q[1]; b = q[2]; } else if (z > -0.12) { r += (dr[0] - r) * 0.6; g += (dr[1] - g) * 0.6; b += (dr[2] - b) * 0.6; } else { r += (dr[0] - r) * 0.3 * fw; g += (dr[1] - g) * 0.3 * fw; b += (dr[2] - b) * 0.3 * fw; } }
        if (cv > 0.02 && cv * 1.35 > GS[i] * 0.8 + (GH[i] < 0.2 ? 0.34 : 0.06)) { q = GH[i] < 0.2 ? sq : sc; r = q[0]; g = q[1]; b = q[2]; } else if (hp > 0.02 && hp * 0.95 > GS[i]) { r = sc[0]; g = sc[1]; b = sc[2]; } }
      else { q = L[m]; r = q[0]; g = q[1]; b = q[2]; if (m > 2) { if (m === 4) { z = WB[GU[i]] * 0.8; r += (hi[0] - r) * z; g += (hi[1] - g) * z; b += (hi[2] - b) * z; } if (cv > 0.02 && cv * 1.2 > GS[i] + 0.1) { r = sc[0]; g = sc[1]; b = sc[2]; } else if (hp > 0.02 && hp * 0.7 > GS[i]) { r = sc[0]; g = sc[1]; b = sc[2]; } } }
      if (a > 0) { r += (hz[0] - r) * a; g += (hz[1] - g) * a; b += (hz[2] - b) * a; }
      fb[j] = r; fb[j + 1] = g; fb[j + 2] = b; } }
}
/* the lane as a brook: bright runs hurry down the ruts towards us, wider as they come near */
function brook(k, S, Q) {
  var v = clamp(S.fw * 1.5 - 0.32, 0, 1), x, y, i, j, z, s, q = mix(Q[2], '#ffffff', 0.45 + 0.2 * k.dw), d = mix(Q[1], Q[17], 0.5), dp; if (v < 0.03) return;
  for (y = 40; y < H; y++) { dp = 60 / (y - 33); for (x = 14; x < 70; x++) { i = y * W + x; if (GT[i] !== 6) continue; if (S.fw * 1.12 - GH[i] - GW[i] * 0.22 + 0.02 < 0) continue; s = n2(GL[i] * 4.2 + 9 + Math.sin(dp * 2.2) * 0.4, dp * 3.2 + S.fl9); z = s > 0.6 ? (s - 0.6) * 5 * v : s < 0.32 ? (s - 0.32) * 4 * v : 0; if (z === 0) continue; z *= Math.min(1, (y - 38) / 14); j = i * 3; if (z > 0) { if (z > 0.72) z = 0.72; fb[j] += (q[0] - fb[j]) * z; fb[j + 1] += (q[1] - fb[j + 1]) * z; fb[j + 2] += (q[2] - fb[j + 2]) * z; } else { z = Math.min(0.6, -z); fb[j] += (d[0] - fb[j]) * z; fb[j + 1] += (d[1] - fb[j + 1]) * z; fb[j + 2] += (d[2] - fb[j + 2]) * z; } } }
}
/* small heads: P light petal, p petal, d deep, k dark seeds, c seeds, g green back, b dry head. SO looks at us, SW to the west, SH is closed or hangs, SD is dry */

var SO = { 1: ['Pp'], 2: ['Pp.', 'Pkd', '.d.'], 3: ['.Pp.', 'PPpp', 'Pkkd', '.pd.'], 4: ['.P.p..', 'PPPpp.', '.kkcPd', 'Pkccpd', '.Pppd.', '..p.d.'], 5: ['..P.p..', '.PPPpp.', 'PPkkkpd', '.kccckp', 'PPkcckd', '.Pkkpd.', 'P.ppd.d', '...d...'] };
var SH = { 1: ['pd'], 2: ['.g.', 'Ppd', '.k.'], 3: ['.gg.', 'Pppd', 'pkkd', '.kk.'], 4: ['..gg..', '.gggg.', 'PPpppd', 'Pkkkpd', '.kkkk.', '......'], 5: ['...gg..', '..gggg.', '.PgggPd', 'PPPppdd', 'P.kkkpd', '.kkckk.', '..kkk..', '.......'] };
var SD = { 1: ['bb'], 2: ['.b.', '.bk', '...'], 3: ['.bb.', '.bkb', '..k.', '....'], 4: ['..bb..', '.bbbb.', '.bkkb.', '..kk..', '......', '......'], 5: ['...bb..', '..bbbb.', '.bbkkb.', '.bkkkb.', '..kkk..', '.......', '.......', '.......'] };
var SW; [SO, SH].forEach(function (A) { A[2] = A[2].map(function (s) { return s.replace(/k/g, 'c'); }); }); SH[3] = SH[3].map(function (s) { return s.replace(/k/g, 'c'); });
SO[6] = ['...P.p..', '.P.PPp..', '..PPPPpp', 'PPPkkkp.', '.PkcckkP', 'PPkccckp', '.Pkkkkpd', 'PPPkkpd.', '..pppdd.', '..p.d...']; SH[6] = ['...gg...', '..gggg..', '.gggggg.', '.PPpppd.', 'PPpppdpd', '.kkkkkd.', '..kkkk..', '........']; SD[2] = ['bb.', 'kk.', '...']; SD[3] = ['.bb.', 'bkkb', '.kk.', '....']; SD[4] = ['.bb...', 'bbbb..', 'bkkb..', '.kk...']; SD[5] = ['..bb...', '.bbbb..', 'bbkkbb.', 'bkkkkb.', '.bkkb..', '..kk...']; SD[6] = ['..bbb...', '.bbbbb..', 'bbbkkbb.', 'bkkkkkb.', 'bbkkkkb.', '.bkkkb..', '..kkb...'];
SW = { 1: ['Pp'], 2: ['Pp.', 'kpg', 'P..'], 3: ['Pp..', 'kPpg', 'kPpg', 'Pp..'], 4: ['P.p...', 'PPpp..', 'kcPpg.', 'kcPpgg', 'PPpp..', 'P.d...'], 5: ['P.p....', '.PPp...', 'PkPppg.', 'kcPppgg', 'kcPppg.', 'PkPpd..', '.PPd...', 'P.d....'], 6: ['.P.p....', 'PPPpp...', '.kPPpp..', 'kccPppgg', 'kccPppgg', '.kPPppg.', 'PPPpd...', '.P.d....'] };
var SE = {}; [1, 2, 3, 4, 5, 6].forEach(function (n) { SE[n] = SW[n].map(function (s) { return s.split('').reverse().join(''); }); });
function heads(k, S, Q, y0, y1) {
  var i, n = CH.length, h, T, w, x, y, a, b, r, ch, q, st, yy, dr = S.dry, cl = Math.max(S.hang, S.shut), ws = S.west, cv = S.cov, G, P = k.PC, o, L0 = mix(k.LC[0], k.straw[1], dr), L1 = mix(k.LC[1], k.straw[2], dr);
  for (i = 0; i < n; i++) { h = CH[i]; if (h.y < y0 || h.y >= y1) continue; o = h.s; w = WL[windex(h.x, h.y)]; x = Math.round(h.x + w * o * 0.42 - o * 0.5); y = Math.round(h.y - o * 0.62 + (w > 0.55 ? (w - 0.5) * o * 0.35 : 0) + (cl > h.a ? o * 0.2 : 0) + S.beat * o * 0.12);
    st = dr > 0.12 + h.a * 0.56 ? 2 : cl > 0.14 + h.b * 0.72 ? 1 : S.lim > 0.1 + h.c * 0.6 ? (h.x < 56 ? 4 : h.x > 72 ? 3 : 0) : ws > 0.1 + h.c * 0.8 ? 3 : 0; T = st === 2 ? SD[o] : st === 1 ? SH[o] : st === 3 ? SW[o] : st === 4 ? SE[o] : SO[o]; if (dr < 0.02 && st === 1 && o > 3 && S.nk > 0.5) y++; G = P[st === 2 ? 2 : w > 0.6 ? 1 : 0];
    if (o > 2) { yy = o > 4 ? 5 : o > 3 ? 4 : 2; if (st === 2) { q = o > 3 ? L1 : mix(L0, k.sc, 0.45 * cv); for (b = o > 3 ? Math.round(o * 0.6) : 3; b < o + yy - (o > 3 ? 0 : 1); b++) px(h.x + (o > 3 ? 0.5 : 0), y + b, q); } else for (b = 0; b < yy; b++) px(h.x + (x + o * 0.5 - h.x) * (1 - b / yy), y + o - 1 + b, L1); if (st === 2) { if (o > 3) { px(h.x - 0.5, y + o + 1, L0); px(h.x - 0.5, y + o + 2, L0); } } else if (o > 3) { hl(h.x - 4, y + o + 1, 4, L0); hl(h.x - 3, y + o + 2, 3, L1); hl(h.x + 1, y + o + 2, 4, L0); hl(h.x + 1, y + o + 3, 3, L1); } else if (st !== 2) px(h.x - 1, y + o, L0); }
    for (b = 0; b < T.length; b++) { r = T[b]; for (a = 0; a < r.length; a++) { ch = r.charCodeAt(a); if (ch === 46) continue; px(x + a, y + b, G[ch]); } }
    if (cv > 0.1 && cv > h.b * 0.7) { q = k.sc; if (o < 3) px(x + (o > 1 ? 1 : 0), y - (o > 1 ? 1 : 0), q); else if (st === 2) hl(x + (o > 4 ? 2 : 1), y, o > 5 ? 3 : 2, q); else { hl(x + (o > 4 ? 2 : 1), y, o > 4 ? 4 : o > 3 ? 3 : 2, q); if (o > 3 && cv > 0.6) hl(x + 1, y + 1, o, q); } } }
}

/* ---------- the big four: the Dame, Old Bend, the Young One, the Late One ---------- */
/* x y r, foot x, petals front/back, seed, face at rest (x, y), how far it follows the light, sway, stem, size of the seed disc, tone, how far it has opened; leaves: place on the stem, side, length, width */
var HB9 = [
  { x: 98, y: 23, r: 13, bx: 96, bow: 2, n: 15, m: 17, sd: 3, fx: -0.12, fy: 0.02, fo: 0.4, sw: 1, ph: 0, th: 3, ds: 0.48, tn: 0, op: 1, miss: [], lv: [[0.42, 1, 12, 5.6], [0.52, -1, 13, 5.8], [0.86, 1, 13, 5.6]] },
  { x: 16, y: 38, r: 12, bx: 3, bow: 0, n: 13, m: 12, sd: 21, fx: 0.3, fy: 0.56, fo: 0.12, sw: 0.7, ph: 2.1, th: 3, ds: 0.6, tn: -1.7, op: 0.94, miss: [2, 7, 10], lv: [[0.93, 1, 14, 5.4], [0.72, -1, 6, 4]] },
  { x: 74, y: 47, r: 10, bx: 77, bow: -1, n: 12, m: 12, sd: 9, fx: -0.1, fy: -0.26, fo: 0.6, sw: 1.2, ph: 4.2, th: 3, ds: 0.44, tn: 1.2, op: 1, miss: [], lv: [[0.75, 1, 8, 4], [0.86, -1, 8, 4]] },
  { x: 119, y: 44, r: 9, bx: 121, bow: 1, n: 11, m: 9, sd: 33, fx: -0.34, fy: -0.42, fo: 0.4, sw: 0.9, ph: 1.2, th: 3, ds: 0.4, tn: 0.8, op: 0.7, miss: [], lv: [[0.66, -1, 9, 4]] }];

function bakehead(h) {
  var R = h.r, m = Math.ceil(R * 1.3) * 2, n = m * 2 + 1, i, j, x, y, d, an, l, p, a, q, w, L, W0, r0 = R * 0.3, T = h.T = { m: m, n: n, fp: new Int8Array(n * n), fn: new Float32Array(n * n), bp: new Int8Array(n * n), bn: new Float32Array(n * n), sh: new Float32Array(n * n), dx: new Float32Array(60), dy: new Float32Array(60) }; T.fp.fill(-1); T.bp.fill(-1);
  h.pt = []; for (l = 0; l < 2; l++) for (p = 0; p < (l ? h.m : h.n); p++) { a = (p + (l ? 0.5 : 0) + (hsh(p * 3.1 + h.sd + l * 50) - 0.5) * 0.5) / (l ? h.m : h.n) * TAU; h.pt.push({ a: a, L: (l ? 0.93 : 0.98) + (hsh(p * 7.7 + h.sd + l * 9) - 0.5) * 0.26, th: hsh(p * 2.9 + h.sd * 1.3 + l * 31), l: l, gone: !l && h.miss.indexOf(p) >= 0 || l && h.miss.indexOf(p) >= 0 && hsh(p + h.sd) > 0.4 }); }
  h.pt.forEach(function (P, z) { T.dx[z] = Math.cos(P.a); T.dy[z] = Math.sin(P.a); });
  for (j = -m; j <= m; j++) for (i = -m; i <= m; i++) { x = i / 2; y = j / 2; d = Math.sqrt(x * x + y * y); an = Math.atan2(y, x); if (d < r0) d = r0; h.pt.forEach(function (P, z) { a = an - P.a; a -= Math.round(a / TAU) * TAU; if (Math.abs(a) > 0.9) return; q = Math.abs(d * Math.sin(a)); W0 = Math.PI * R * 0.6 / (P.l ? h.m : h.n) * (P.l ? 1.1 : 0.98) + 0.25; for (L = 0.34; L < 1.32; L += 0.03) { p = (d - r0) / (R * L - r0); if (p > 1) continue; w = W0 * Math.pow(Math.sin(PI * (0.3 + 0.7 * p)), 0.75); if (q <= w) break; } if (L >= 1.32) return; var c = (j + m) * n + i + m, F = P.l ? T.bp : T.fp, N = P.l ? T.bn : T.fn, s; s = L + q * 0.09; if (F[c] < 0 || s < N[c]) { F[c] = z; N[c] = s; if (!P.l) T.sh[c] = (a > 0 ? -1 : 1) * Math.min(1, q / 1.2) + (p < 0.45 ? -0.8 : 0.2); } }); }
  h.br = Math.round(R * 0.7 + 1) / TAU;
}
function heroes0() { if (!HB9[0].T) HB9.forEach(bakehead); }
var TOPS = new Int16Array(64);
var PLN = new Float32Array(40);
/* where the hail has knocked petals out: three gaps round the rim, others bitten short */
function gap9(h, P, p) { var i, a; for (i = 0; i < 3; i++) { a = P.a - (h.sd * 0.7 + i * 2.1 + (i === 1 ? 0.35 : 0)); a -= Math.round(a / TAU) * TAU; if (Math.abs(a) < (i === 0 ? 0.42 : 0.27)) return 0.95; } return p % 4 === 1 ? 0.38 : 0; }
/* fog settles on the tips of the petals as beads that swell and glint */
function beads(k, S, h, st) { var p, B = st.bt, v = S.bed, u; for (p = 0; p < h.n; p++) { if (B[p * 3 + 2] < 0 || p % 3 === 2 || h.op < 0.8 && p % 4) continue; u = 0.5 + 0.5 * Math.sin(k.t * 0.9 + p * 2.3 + h.sd); px(B[p * 3], B[p * 3 + 1], k.wt, v * (0.6 + 0.4 * u)); if (p % 3 === 0) { px(B[p * 3], B[p * 3 + 1] + 1, k.wt, v * (0.3 + 0.6 * u)); } } }
function head9(k, S, Q, h, st, cx, cy, fx, fy) {
  var R = h.r, T = h.T, cl = st.cl, s = Math.sqrt(fx * fx + fy * fy), c, ux, uy, i, j, u, v, a, x, y, d, q, z, t, m = Math.ceil(R * 1.24) + 1 + (st.wx + st.wy > 1.5 ? 4 : 0), ln = PLN, wx = st.wx, wy = st.wy, R2 = 1 / (R * R), BT = st.bt || (st.bt = new Float32Array(120)), n = T.n, mm = T.m, RP = k.RP, lx = k.lx, ly = k.ly, dr = st.dry, dark = k.dk, sd = h.op < 0.8 && dr < 0.6 ? [mix(k.SDC[0], k.LC[2], 0.45), mix(k.SDC[1], k.LC[0], 0.5), mix(k.SDC[2], k.LC[3], 0.55)] : k.SDC, gb = st.K, rd, rq, tn, off, p, oy, ox, lf = S.lfl, cp = 1 - 0.36 * cl, back;
  if (s > 0.86) { fx *= 0.86 / s; fy *= 0.86 / s; s = 0.86; } if (s < 0.01) { ux = 1; uy = 0; } else { ux = fx / s; uy = fy / s; } c = Math.sqrt(1 - s * s); rd = R * (h.ds + 0.06 * dr) * (1 - (h.op < 0.8 ? 0.95 : 0.5) * cl * (1 - dr)); rq = Math.max(0.42, c) * rd; off = s * R * 0.24; cx = Math.round(cx); cy = Math.round(cy); for (i = 0; i <= m * 2; i++) TOPS[i] = 99;
  for (p = 0; p < h.pt.length; p++) { z = h.pt[p]; t = st.len[p]; if (S.clu > 0.01) t *= 1 - S.clu * (h.op < 0.8 ? 0.2 : 1) * (z.l ? 0.5 : p % 3 === 0 ? 0.42 : 0); if (S.hol > 0.01) t *= 1 - S.hol * gap9(h, z, p); PLN[p] = t; BT[p * 3 + 2] = -1; }
  for (j = -m; j <= m; j++) { oy = cy + j; if (oy < 0 || oy > 63) continue; for (i = -m; i <= m; i++) { ox = cx + i; if (ox < 0 || ox > 127) continue; u = i * ux + j * uy; v = -i * uy + j * ux; q = null;
      a = (u - off) / rq; t = v / rd; d = a * a + t * t;
      if (d < 1) { d = Math.sqrt(d); tn = d > 0.8 ? 0 : d > 0.5 ? 1 : 2; if (rd > 4.2 && tn && ((i + j * 2 + 40) % 3 === 0)) tn--; if (i * lx + j * ly > rd * 0.35 && d > 0.5 && tn < 2) tn++; q = sd[tn]; }
      else { t = Math.min(1.3, (i * i + j * j) * R2); if (t > 0.15) { t = t - 0.15; x = i - wx * t; y = j - wy * t; u = x * ux + y * uy; v = -x * uy + y * ux; } a = u / c * (u < 0 ? 0.92 : 1.06); x = a * ux - v * uy; y = a * uy + v * ux; x = Math.round(x * 2) + mm; y = Math.round(y * 2) + mm;
        if (x >= 0 && y >= 0 && x < n && y < n) { z = y * n + x; p = T.fp[z]; back = 0; if (p < 0 || T.fn[z] > ln[p] * cp) { p = T.bp[z]; back = 1; if (p >= 0 && T.bn[z] > ln[p] * cp) p = -1; }
          if (p >= 0) { t = 8.6 + (T.dx[p] * lx + T.dy[p] * ly) * 3.6 - back * 4 + (back ? 0 : T.sh[z] * 1.5) - cl * 1.4 + lf * (i < 0 ? 4 : 0.6) - st.wilt[p] * 3 + h.tn; t -= S.clu * (back ? 2.4 : p % 3 === 0 ? 1.6 : 0.6); q = RP[t < 0 ? 0 : t > 15 ? 15 : t | 0]; if (!back) { t = i * i + j * j; if (t > BT[p * 3 + 2]) { BT[p * 3] = ox; BT[p * 3 + 1] = oy; BT[p * 3 + 2] = t; } } } }
        if (!q) { u = R * lerp(0.3, 0.12, dr); a = i + fx * u; t = j + fy * u; d = Math.sqrt(a * a + t * t); if (d < R * 0.95) { v = Math.atan2(t, a) * h.br + h.sd; v = v - Math.floor(v); v = v < 0.5 ? v * 2 : 2 - v * 2; if (d < R * (0.44 + 0.3 * v + (h.op < 0.8 ? 0.16 : 0))) q = v > 0.7 || a * lx + t * ly > R * 0.16 ? gb[0] : v < 0.25 ? gb[2] : gb[1]; } } }
      if (!q) continue; z = (oy * W + ox) * 3; fb[z] = q[0]; fb[z + 1] = q[1]; fb[z + 2] = q[2]; if (TOPS[i + m] > 90) TOPS[i + m] = oy; } }
  if (!st.tp) st.tp = new Int16Array(64); st.tp.set(TOPS); st.tm = m; st.tx = cx;
  if (S.cov > 0.03) for (i = -m; i <= m; i++) { y = TOPS[i + m]; if (y > 90) continue; t = i / (R * 0.8); t = S.cov * st.cap * (R * 0.3 * (1 - t * t) + 0.9); if (dr < 0.6) t *= 0.6; t = Math.round(t + hsh(i + h.sd) * 0.5 - 0.2); for (j = 0; j < t; j++) px(cx + i, y - (t > 2 ? 1 : 0) + j, j === t - 1 && t > 1 ? k.sq : k.sc); }
}
/* a big heart-shaped leaf: from its stalk outward; a0 angle (down positive) */
function leaf9(k, S, x, y, l, len, wid, a0, dry) {
  var n = Math.ceil(len * 1.7), z, i, t, w, a = a0, X = x, Y = y, b, A = S.K9, c0 = A[0], c1 = A[1], c2 = A[2], c3 = A[3], sx, sy, q, cv = S.cov, wt = S.wet9, ho = S.hol * (1 - dry), sd = l * 5 + wid * 9, cu = 0.75 + S.lim * 1 + S.nk * 0.7; wid *= 1 - 0.5 * dry; len *= 1 - 0.25 * dry;
  for (i = 0; i <= n; i++) { t = i / n; a = a0 + (t - 0.2) * cu + dry * 0.6; sx = Math.cos(a) * l; sy = Math.sin(a); X += sx * len / n; Y += sy * len / n; if (t < 0.16) { px(X, Y, c1); continue; } b = (t - 0.16) / 0.84; w = wid * (b < 0.24 ? Math.sqrt(b / 0.24) : Math.pow(1 - (b - 0.24) / 0.76, 0.8)); if ((i & 3) === 0) w += 0.4;
    px(X, Y + Math.abs(sx) * (w * 0.62 + 1.1), k.shd); px(X, Y + Math.abs(sx) * (w * 0.62 + 0.3), k.shd); for (b = -w * 0.62; b <= w * 0.62 + 0.01; b += 0.66) { q = b < -w * 0.3 ? c0 : b < 0.1 ? c0 : b < w * 0.42 ? c1 : c2; if (Math.abs(b) < 0.34 && t < 0.9 && w > 1.4) q = c3; if (ho > 0.03 && t > 0.24 && (Math.abs(b) > w * 0.2 ? hsh((i / 3 | 0) * 3.1 + (b > 0 ? 7 : 0) + sd) < 0.5 * ho : ho > 0.5 && Math.abs(b) > 0.4 && i % 7 === 3)) continue; if (wt > 0.05 && b < -w * 0.16 && b > -w * 0.5) { z = t * 1.3 - k.t * 0.22 + sd; z -= Math.floor(z); if (z < 0.42) q = mix(q, k.wt, wt * 0.62); } px(X - sy * b * l, Y + Math.abs(sx) * b, q); }
    if (cv > 0.35 && (i & 1)) px(X, Y - Math.abs(sx) * w * 0.62, k.sc); }
  S.tips.push([X, Y + 1]);
}
function stem(k, S, h, x, y, lean) {
  /* the foot is below the frame; the bow leans the middle. Old Bend's neck comes up at the left edge and bows over */
  var n = 64 - Math.round(y), i, t, X, Y, b, z, A = S.K9; if (h.i === 1) {
    for (i = 0; i <= 84; i++) { t = i / 84; X = (1 - t) * (1 - t) * 3 + 2 * t * (1 - t) * (-1 + lean) + t * t * (x - 1); Y = (1 - t) * (1 - t) * 66 + 2 * t * (1 - t) * 6 + t * t * (y - 7); rect(X - 1, Y, 3, 2, A[2]); rect(X - 1, Y, 2, 1, A[0]); rect(X, Y, 1, 1, A[1]); } return; }
  if (S.nk > 0.04) { t = NKX[h.i] * S.nk; X = x; y = Math.round(y - h.r * 0.45 * S.nk); x -= t; n = 64 - y; Y = h.r * 0.62 * S.nk; for (i = 0; i <= 24; i++) { b = i / 24 * PI; z = X + (x - X) * (0.5 - 0.5 * Math.cos(b)); b = y - Math.sin(b) * Y; rect(z - 1, b, 3, 2, A[1]); px(z - 1, b, A[0]); px(z + 1, b + 1, A[2]); } }
  for (i = 0; i <= n; i++) { t = i / n; X = Math.round(lerp(x, h.bx, t * t * (3 - 2 * t)) + Math.sin(t * PI) * (h.bow + S.ln * 2.5)); if (h.th > 2) { hl(X - 1, y + i, 3, A[1]); px(X - 1, y + i, A[0]); px(X + 1, y + i, A[2]); } else { px(X, y + i, A[0]); px(X + 1, y + i, A[2]); } }
}
function hstem(h, x, y, t) { return [lerp(x, h.bx, t * t * (3 - 2 * t)) + Math.sin(t * PI) * h.bow, lerp(y, 64, t)]; }
function hero(k, S, Q, i) {
  var h = HB9[i], st = S.hd[i], x = st.x, y = st.y, p, n, z, l, dr = st.dry, dp = S.hang * 0.45 + S.shut * 0.35 + S.wet9 * 0.2 + S.lim * 0.95, un = clamp(S.w[11] * 0.35 + (S.w[11] + S.w[2] * 0.4) * st.g * 0.7, 0, 0.9), pa;
  st.K = S.K9 = dr < 0.003 ? k.LC : [mix(k.LC[0], k.straw[0], dr), mix(k.LC[1], k.straw[1], dr), mix(k.LC[2], k.straw[2], dr), mix(k.LC[3], k.straw[3], dr)];
  stem(k, S, h, x, y, st.g * 2);
  /* a gust turns the leaves over: their undersides are pale */
  if (un > 0.04) { pa = mix(S.K9[0], k.pale, un); S.K9 = [pa, mix(S.K9[1], k.pale, un * 0.6), mix(S.K9[2], S.K9[0], un * 0.6), mix(S.K9[1], S.K9[2], un * 0.3)]; }
  for (n = 0; n < h.lv.length; n++) { l = h.lv[n]; if (i === 1) p = [2.4, lerp(20, 64, l[0])]; else { p = hstem(h, x - S.nk * NKX[i], y, l[0]); p[0] += Math.sin(l[0] * PI) * S.ln * 2.5; } z = Math.sin(S.wp * 1.9 + n * 1.7 + h.ph) * (0.07 + S.am * 0.16) + Math.sin(k.t * 1.1 + n * 2.1 + h.ph) * 0.06; leaf9(k, S, p[0] + (l[1] > 0 ? 1 : 0), p[1], l[1], l[2], l[3], 0.02 - 0.32 * (1 - dp) + dp * 0.5 + z - (l[1] > 0 ? 1 : -0.7) * st.g * 0.5 + dr * 0.7 + S.cov * 0.1 + st.kick * 0.25, dr); }
  S.K9 = st.K; k.lx = k.nW > 0.3 ? (h.x < 86 ? 0.6 : -0.6) * k.nW - 0.88 * k.uW : S.lx9; k.ly = S.ly9; head9(k, S, Q, h, st, x, y, st.fx, st.fy); if (S.bed > 0.03) beads(k, S, h, st); k.lx = S.lx9;
}
var LKT = [[-0.7, -0.24], [0.6, -0.02], [-0.1, -0.74], [-0.7, -0.44]], NKX = [-6, 0, -4, -4], NKY = [4, 2.4, 1, 2.4];
/* how each of the four holds itself: follows the sun, looks west at dusk, hangs, closes, sheds, dries, grows again */
function posture(k, S, i, fresh) {
  var h = HB9[i], st = S.hd[i], w = S.w, d = S.dry, t, gx, gy, e = fresh ? 1 : 1 - Math.exp(-k.dt * 0.9), p, L, g, P, dd;
  gx = S.fo * (k.dw * (-0.5 + 0.5 * Math.sin(k.t * 0.1 + i * 0.2)) + k.uW * (i === 1 ? 0.6 : -1.7)) + k.nW * -0.1; gy = S.fo * (k.dw * (-0.5 + 0.2 * Math.cos(k.t * 0.1)) + k.uW * 0.12) + k.nW * 0.1; if (w[1] > 0.02) { t = Math.exp(-Math.pow((((h.x + (h.y - 36) * 0.9 - S.px + 520 + 52) % 104) - 52) / 26, 2)); gy += w[1] * k.dw * (0.5 - t * 0.6); }
  t = Math.max(S.hang, S.shut * 0.9, d * 1.05); p = (h.fx + gx * h.fo) * (1 - t * 0.6) - t * (i === 1 ? -0.1 : 0.16) + st.g * 0.2 + S.ln * 0.3; L = h.fy + gy * h.fo + t * (i === 1 ? 0.24 : 0.68) + S.nk * 0.15; g = S.lim; p += (LKT[i][0] + 0.05 * Math.sin(k.t * 0.4 + i) - p) * g; L += (LKT[i][1] - L) * g; st.fx += (p - st.fx) * e; st.fy += (L - st.fy) * e;
  st.wx = S.ln * 3.4 + st.g * 2.6; st.wy = (S.hang * 2 + S.nk * 2.6 + S.clu * 2.2 + S.lim * 0.8) * (1 - d) * h.r / 12;
  st.cl += ((i === 1 ? S.shut * 0.7 : S.shut) - st.cl) * e; dd = clamp((d - 0.1 - 0.16 * hsh(i + 5)) / 0.62, 0, 1); if (fresh) st.dry = dd; st.dry += clamp(dd - st.dry, -k.dt * 0.09, k.dt * 0.09);
  L = h.op + (h.op < 0.8 ? 0.16 * S.bo - 0.1 : 0); for (p = 0; p < h.pt.length; p++) { P = h.pt[p]; g = P.gone ? 0 : clamp((1 - d * 1.5 - P.th * 0.45) * 5 + 1.8, 0, 1); if (S.torn > 0.02 && !P.gone && P.th > 1.02 - S.torn * 0.42) g = 0; dd = P.L * g * L; if (fresh) st.len[p] = dd; if (dd < st.len[p]) { if (g < 0.3 && st.len[p] > 0.5 && S.pt.length < 60) { S.pt.push([st.x + Math.cos(P.a) * h.r * 0.8, st.y + Math.sin(P.a) * h.r * 0.8, k.t + p, hsh(p) * 3 | 0, 0.3 + hsh(p * 3) * 0.7]); st.len[p] = 0; } else st.len[p] = Math.max(dd, st.len[p] - k.dt * 0.12); } else st.len[p] = Math.min(dd, st.len[p] + k.dt * 0.16); st.wilt[p] = clamp(d * 1.6 - P.th * 0.3, 0, 1); }
  /* the wind bends it as the front gets there; weight pulls it back */
  g = clamp(WL[windex(h.x, 40)], -0.3, 1.3); if (fresh) st.g = g; st.gv += ((g - st.g) * 14 - st.gv * 3.4) * k.dt; st.g += st.gv * k.dt; st.kick *= Math.exp(-k.dt * 3.5);
  /* the cap of snow: grows, and now and then slides off */
  if (S.cov > 0.25) { st.cap = Math.min(1, st.cap + k.dt * 0.09); st.cw -= k.dt; if (st.cw < 0) { st.cw = 17 + i * 3.7; if (st.cap > 0.8 && st.tp) { S.ck.push([st.x + (i === 3 ? -h.r * 1.35 : h.r * 0.6), st.y - h.r * 0.75, 0.01, h.r * 0.75, 0.01, i === 3 ? -9.5 : 9.5]); st.cap = 0.12; st.kick = -1.6; } } } else st.cap = Math.min(1, st.cap + k.dt * 0.2);
  g = Math.sin(k.t * 0.75 + h.ph); st.x = h.x + 0.7 * g * h.sw + st.g * 4.8 * h.sw + S.ln * 3 + S.nk * NKX[i]; st.y = h.y + 0.7 * Math.sin(k.t * 1.03 + h.ph + 1.2) + Math.max(0, st.g) * 1.6 + (i === 1 ? 1.5 : i === 0 ? 3 : 2) * (1 + w[6] * 0.9) * Math.max(S.hang * 0.9, S.shut * 0.8, d * 1.2) + S.nk * NKY[i] + S.ln * 1.2 + st.kick;
}
function chunks(k, S) { var L = S.ck, i, q; for (i = L.length - 1; i >= 0; i--) { q = L[i]; q[2] += 42 * k.dt; q[1] += q[2] * k.dt; q[0] += q[5] * k.dt; q[4] += k.dt; if (q[1] > 66) { L.splice(i, 1); continue; } var w = Math.round(q[3] * (1 - q[4] * 0.35)); if (w < 2) w = 2; hl(q[0], q[1], w, k.sc); hl(q[0] + 1, q[1] + 1, w - 1, k.sc); hl(q[0] + 2, q[1] + 2, Math.max(1, w - 3), k.sq); px(q[0] - 2, q[1] - 3, k.sc); px(q[0] + w + 1, q[1] - 2, k.sc); if (q[4] > 0.4) px(q[0] + w * 0.4, q[1] - 5, k.sc); } }

/* ---------- the farm on its rise: round stone tower with a wind wheel, white house, two cypresses ---------- */
var WCX = 40, WCY = 22;
function snowed(k, S, x0, x1, y, n, sd) { var x, d; for (x = x0; x <= x1; x++) { d = S.cov * 1.25 - 0.25 * hsh(x * 1.3 + sd) - n * 0.13; if (d > 0) px(x, y, d < 0.16 ? k.sq : k.sc); } }
function farm(k, S, Q) {
  var vd = k.vd, sh = Q[17], i, x, y, n, q, lg = S.win, warm = C('#ffcc5c'), dk, e, r1, r; function F(c) { var z = nq(k, c); return vd > 0.01 ? mix(z, sh, vd) : z; }
  var s1 = F('#fff0d8'), s2 = F('#dcc8c4'), s3 = F('#a898b4'), w1 = F('#fffaf0'), w2 = F('#d0cce4'), t1 = F('#ff9468'), t2 = F('#e4684c'), t3 = F('#b44c50'), g1 = F('#4ca070'), g2 = F('#2c7468'), g3 = F('#1c5460'), nl = k.k1 > 0.03, gl9q = k.gold, a = k.k1 * 0.75, m = k.k2 * 0.45, mq = C('#d4e4ff');
  dk = mix(F('#6c7cac'), warm, lg);
  /* tower */
  for (y = 21; y < 37; y++) { x = y > 32 ? 37 : 37; n = y > 31 ? 7 : 6; e = y > 31 ? 0 : 0; hl(x, y, n, s2); hl(x, y, 2, s1); hl(x + n - 2, y, 2, s3); if (y % 4 === 1) px(x + 2, y, s3); if (y % 4 === 3) px(x + 3 + e, y, s1); if (a > 0.02) px(x, y, gl9q, a); if (m > 0.02) hl(x + n - 1, y, 1, mq, m); }
  rect(39, 33, 2, 4, mix(F('#7c5870'), warm, 0)); rect(39, 27, 2, 2, lg > 0.02 ? mix(F('#6c6c94'), warm, lg * S.attic) : F('#6c6c94')); hl(36, 20, 8, t1); hl(37, 19, 6, t1); hl(38, 18, 4, t2); hl(40, 20, 4, t3);
  if (S.cov > 0.05) { snowed(k, S, 36, 43, 20, 1, 5); snowed(k, S, 37, 42, 19, 0, 6); snowed(k, S, 38, 41, 18, 0, 2); }
  /* house: a long low roof, a chimney, the small wing to the right */
  rect(46, 31, 13, 6, w1); rect(56, 31, 3, 6, w2); hl(46, 31, 13, w2); rect(59, 33, 4, 4, w2); vl(59, 33, 4, F('#b4b0d0'));
  rect(55, 24, 2, 4, s2); px(55, 25, s1); px(55, 26, s1); hl(54, 24, 4, s1);
  for (i = 0; i < 4; i++) { hl(47 - i + (i > 2 ? 1 : 0), 27 + i, 11 + i * 2 - (i > 2 ? 1 : 0), i === 0 ? t1 : i === 3 ? t3 : t2); if (i === 1 || i === 2) for (x = 48 + i; x < 59; x += 4) px(x, 27 + i, t1); } hl(59, 32, 5, t2); hl(60, 31, 3, t1);
  if (a > 0.02) { vl(46, 32, 5, gl9q, a); px(47, 27, gl9q, a); px(46, 28, gl9q, a); px(45, 29, gl9q, a); }
  rect(48, 33, 2, 2, dk); rect(55, 33, 2, 2, dk); rect(51, 33, 2, 4, F('#3c8c94')); px(61, 34, mix(dk, w2, 0.2));
  if (S.cov > 0.05) { for (i = 0; i < 3; i++) snowed(k, S, 47 - i, 57 + i, 27 + i, i * 0.8, 7); snowed(k, S, 59, 63, 32, 0.5, 3); snowed(k, S, 60, 62, 31, 0, 3); snowed(k, S, 54, 57, 24, 0, 1); }
  if (lg > 0.05 && k.dw < 1) { gl9(k, 49, 35, 9, '#ffb050', 0.42 * lg * (1 - k.dw)); gl9(k, 56, 35, 9, '#ffb050', 0.42 * lg * (1 - k.dw)); }
  /* cypresses: they give in the wind */
  for (n = 0; n < 2; n++) { r1 = n ? 11 : 15; e = WL[windex(n ? 72 : 67, 30)]; for (y = 0; y < r1; y++) { i = y / r1; x = (n ? 72 : 67) + Math.round(e * i * i * 2.6 + 0.2); q = y === 0 || y > r1 - 4 ? 1 : n || y > r1 - 7 || y === 1 ? 2 : 3; if (y === r1 - 1) q = 0; if (q === 0) { px(x, 36 - y, g1); if (S.cov > 0.4) px(x, 35 - y, k.sc); continue; } r = q === 1 ? 2 : q === 2 ? 3 : 4; hl(x - 1, 36 - y, r, g2); px(x - 1, 36 - y, a > 0.02 ? mix(g1, gl9q, a) : g1); if (q === 3 && y % 4 !== 1) px(x, 36 - y, g1); if (r > 2) px(x + r - 2, 36 - y, m > 0.02 ? mix(g3, mq, m) : g3); if (S.cov > 0.3 && y % 4 > 1 && y > 1) hl(x - 1, 36 - y, r > 3 ? 2 : 1, k.sc, clamp(S.cov * 1.6 - 0.4, 0, 1)); } }
}
/* the wheel: six straight arms, a rim, a light field of vanes between them */
function wheel(k, S, Q) {
  var i, r, a, x, y, d, v = k.vd, w = mix(nq(k, '#fff8ec'), Q[17], v), s = mix(nq(k, '#a87884'), Q[17], v), h = mix(nq(k, '#d8584c'), Q[17], v); if (k.k1 > 0.03) w = mix(w, k.gold, 0.5 * k.k1);
  rect(WCX + 6, WCY - 1, 4, 3, h); hl(WCX + 5, WCY, 2, s); px(WCX + 9, WCY - 2, h); px(WCX + 9, WCY + 2, h);
  for (y = -5; y <= 5; y++) for (x = -5; x <= 5; x++) { d = Math.sqrt(x * x + y * y); if (d > 5.4) continue; if (d > 4.45) px(WCX + x, WCY + y, s); else { a = (Math.atan2(y, x) - S.wr) / TAU * 6; a -= Math.floor(a); if (d < 1.5) px(WCX + x, WCY + y, h); else if (a < 0.5) px(WCX + x, WCY + y, w); else px(WCX + x, WCY + y, s, 0.55); } }
}
function smoke(k, S, Q) { var i, p, x, y, h, q = mix(mix(Q[2], Q[4], 0.35), '#ffffff', 0.2 + 0.4 * k.dw), a, v = S.smk, wn = Math.min(1, S.wn); if (v < 0.05) return; for (i = 0; i < 18; i++) { p = (k.t * 0.05 + i / 18) % 1; y = 23 - p * 14 * (1 - wn * 0.7); x = 55 + Math.sin(p * 6 + i) * 1.2 + p * p * (4 + wn * 26) + p * wn * 8; a = v * 0.5 * (1 - p) * Math.min(1, p * 6); h = p < 0.3 ? 2 : p < 0.7 ? 3 : 4; hl(Math.round(x), Math.round(y), h, q, a); hl(Math.round(x) + 1, Math.round(y) - 1, h, q, a); } }

/* ---------- goldfinches ---------- */

function spr9(R, x, y, ox, l, M) { var j, i, r, c, n = R.length; x = Math.round(x); y = Math.round(y); for (j = 0; j < n; j++) { r = R[j]; for (i = 0; i < r.length; i++) { c = M[r.charAt(i)]; if (c) px(l < 0 ? x - i + ox : x + i - ox, y - n + j, c); } } }

/* ---------- goldfinches: a family that lives on Old Bend's seeds ---------- */
/* perches: which flower and how far from its middle; the height is the rim itself */
var PCH = [[0, -7], [0, 5], [2, -3]], PCR = [[1, -4], [0, 5]], FCO = [['#d8a878', '#f03c34', 0], ['#cc9870', '#e83440', 0.6], ['#e4bc90', '#f05848', 1.9]], FNO = [[1, 0, 0], [1, 0, 0], [0, 0, 0], [2, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0], [1, 0, 0], [3, 0, 0], [1, 0, 0], [0, 0, 0]];
var BSIT = [['....kkr.', '....kwrro', '..ttkwr.', '.kyyttww', 'tkkkywww', 'k..wwww.'], ['........', '....kkr.', '..ttkwrro', '.kyyttwr', 'tkkkywww', 'k..wwww.']],
  BFLY = [['.kk......', '.kyk.....', '..kyykkr.', '.ttkykwrro', 'kkttttwr.', '...wwww..'], ['......kkr.', 'kkyyytkwrro', '.kkkyyttwr.', 'kk.twwww..'], ['.....kkr..', '.tttttkwrro', 'kkttytwr..', '..wkyyw...', '..kyk.....', '..kk......']], BOX = [5, 5, 5], BOY = [2, 1, 4];
function rim(h, x) { var i = Math.round(x) - h.tx + h.tm, y = 99, j; if (h.tp) for (j = -1; j < 2; j++) if (i + j >= 0 && i + j < 64) y = Math.min(y, h.tp[i + j]); return y > 90 ? h.y : y; }
function bird(x, y, l, pose, fly, a, r, k) { var M = { k: nq(k, '#342c48'), w: nq(k, '#fff0dc'), r: nq(k, r), t: nq(k, a), y: nq(k, '#ffd41c'), o: nq(k, '#f0c8a0') }; if (fly) spr9(BFLY[pose], x, y + BOY[pose], BOX[pose], l, M); else spr9(BSIT[pose], x, y, 4, l, M); }
function finch(k, S, i, fresh) {
  var B = S.fb[i], n = FNO[S.on][S.td], on = i < n, tx, ty, p, h, q = FCO[i], u, a, r, w, y, sheltered = false; if (fresh) { B.at = on ? i : -1; B.p = 1.01; B.x = 140; B.y = 10; B.w = 3 + i * 2.7; B.l = -1; B.to = B.at; B.sh = sheltered; }
  if (B.p >= 1) { B.w -= k.dt; if (on && B.at < 0 && S.ca > 3 + i * 1.3) { B.p = 0; B.at = i; B.fx = 134; B.fy = 8 + i * 3; B.l = -1; B.sh = sheltered; } else if (!on && B.at >= 0 && S.ca > 0.6 + i * 0.5) { B.p = 0; B.at = -1; B.fx = B.x; B.fy = B.y; B.l = 1; } else if (on && B.at >= 0 && (B.w < 0 || B.sh !== sheltered) && !fresh) { B.w = 9 + i * 2.3; B.p = 0; B.fx = B.x; B.fy = B.y; B.sh = sheltered; } }
  p = B.sh ? PCR[i & 1] : PCH[i]; h = S.hd[p[0]]; tx = h.x + p[1]; ty = rim(h, tx); if (B.at < 0) { tx = 138; ty = 6 + i * 4; }
  if (B.p < 1) { r = Math.abs(tx - B.fx) + Math.abs(ty - B.fy); B.p = Math.min(1, B.p + k.dt * 24 / Math.max(22, r)); u = B.p; a = u * u * (3 - 2 * u); w = r < 14; B.x = lerp(B.fx, tx, a) + (w ? Math.sin(u * PI) * 9 : 0); B.y = lerp(B.fy, ty, a) - Math.sin(u * PI) * (w ? 7 : 5) + Math.sin(u * 15) * (w ? 0 : 1.6); if (!w) B.l = tx > B.fx ? 1 : -1; else B.l = u < 0.5 ? 1 : -1; bird(B.x, B.y - 2, B.l, [0, 1, 2, 1][(k.t * 11 + i * 1.3 | 0) % 4], true, q[0], q[1], k); return; }
  if (B.at < 0) return; B.x = tx; B.y = ty; B.l = (i & 1) ^ (Math.sin(k.t * 0.3 + q[2]) > 0.4 ? 1 : 0) ? 1 : -1; y = Math.sin(k.t * 3.6 + q[2] * 3) > 0.3 && Math.sin(k.t * 0.7 + q[2]) > -0.3 ? 1 : 0; bird(B.x, B.y, B.l, y, false, q[0], q[1], k);
}

/* a flock gets up out of the rows, swings over the field and is gone behind the Dame */
var FLK = [[0, 0, 0], [5, -2, 0.7], [9, 3, 1.9], [12, -5, 2.6], [16, 1, 0.4], [19, 6, 3.3], [22, -3, 1.2], [27, 2, 2.2], [31, -6, 0.2]];
function flock(k, S, on) {
  var i, b, p, u, x, y, f, q, d, want = (on === 0 || on === 3 || on === 1) && S.td < 2; S.ft += k.dt; if (S.ft > 25 && want && S.ct > 13) S.ft = 0; if (S.ft > 9.6) return; q = mix(mix(nq(k, '#ffd850'), k.Qq[17], 0.06), '#ffffff', 0); d = mix(nq(k, '#3c2c54'), k.Qq[17], 0.1);
  for (i = 0; i < 9; i++) { b = FLK[i]; p = (S.ft - i * 0.3) / 7; if (p < 0 || p > 1) continue; u = p * p * (1.6 - 0.6 * p); x = 26 + (i * 5) % 14 + u * 116 - (i * 5) % 14 * p - b[0] * p * 0.3; y = 51 - (i % 3) * 2 - Math.sin(Math.min(1, p * 1.5) * PI / 2) * 38 + b[1] * p * 1.5 + 5 * Math.sin(p * 9) * p + (p > 0.6 ? (p - 0.6) * 10 : 0); x = Math.round(x); y = Math.round(y); f = Math.sin(k.t * 15 + b[2] * 3); hl(x - 2, y, 4, q); px(x - 2, y, d); px(x + 2, y, '#e84c3c'); if (f > 0.25) { hl(x - 1, y - 1, 2, d); hl(x - 2, y - 2, 2, d); } else if (f < -0.25) { hl(x - 1, y + 1, 2, d); px(x - 1, y + 2, d); } else hl(x - 2, y - 1, 3, d); }
}
/* light through a gap in the cloud: a slanting shaft and the bright place where it stands on the field, walking slowly across */
function beam(k, S, Q, v) {
  var x, y, j, a, c, w, X = S.bmx, q = mix(Q[12], T3(k, '#fff8dc', '#ffc890', '#c8dcff'), 0.55), g; if (v < 0.02) return;
  for (y = 0; y < H; y++) { c = X + (y - 36) * 0.55; w = y < 38 ? 5 + y * 0.13 : 13 + (y - 38) * 0.5; g = y < 38 ? 0.32 : 0.5; j = y * W * 3; for (x = Math.max(0, Math.floor(c - w - 3)), j += x * 3; x < Math.min(W, c + w + 3); x++, j += 3) { a = (w + 2 - Math.abs(x - c)) / 4; if (a <= 0) continue; if (a > 1) a = 1; a *= v * g * (y < 38 ? clamp((y - 5 - 15 * S.w[11]) / 12, 0, 1) : 1); fb[j] += (q[0] - fb[j]) * a; fb[j + 1] += (q[1] - fb[j + 1]) * a; fb[j + 2] += (q[2] - fb[j + 2]) * a; } }
}
/* ---------- petals on the wind, rain, hail, sleet, snow ---------- */

function petals(k, S) {
  var L = S.pt, i, q, w = S.w, r = (5 * w[2] + 8 * w[11] + 0.25 * w[3] + 0.12 * w[0] + (S.on === 7 && S.hol > 0.05 && S.hol < 0.98 ? 2.6 : 0.3 * w[7])) * (1 - S.dry), wn = S.wn, h, y, CC = [k.RP[11], k.RP[7], k.RP[13]]; if (Math.random() < r * k.dt && L.length < 60) { h = Math.random(); if (h < 0.45) { q = S.hd[Math.random() * 4 | 0]; L.push([q.x + (Math.random() - 0.5) * 14, q.y + (Math.random() - 0.5) * 12, Math.random() * 6, Math.random() * 3 | 0, Math.random()]); } else L.push([-3, 6 + Math.random() * 44, Math.random() * 6, Math.random() * 3 | 0, Math.random()]); }
  for (i = L.length - 1; i >= 0; i--) { q = L[i]; q[0] += k.dt * (1 + wn * 44) * (0.7 + q[4] * 0.5); q[1] += k.dt * (7 - Math.min(5, wn * 6) + Math.sin(k.t * 2 + q[2]) * 3.4 + wn * 5 * Math.sin(k.t * 1.3 + q[2])); if (q[0] > 130 || q[1] > 65) { L.splice(i, 1); continue; } y = Math.sin(k.t * 5 + q[2]) > 0; rect(q[0] + Math.sin(k.t * 1.7 + q[2]) * 1.4, q[1], y ? 2 : 1, y ? 1 : 2, CC[q[3]]); }
}
function land(S, x) { var r = Math.random(), h, d, i; for (i = 0; i < 4; i++) { h = S.hd[i]; d = (x - h.x) / HB9[i].r; if (Math.abs(d) < 0.95 && r < 0.45) return [h.y - HB9[i].r * Math.sqrt(1 - d * d) * 0.9, 2 + i]; } if (x > 44 && x < 64 && r < 0.25) return [28 + Math.random() * 3, 1]; return [40 + Math.pow(Math.random(), 0.7) * 25, 0]; }
var RATE = [0.13, 0.03, 0.12, 0.22, 0.3, 0.62], VEL = [64, 108, 74, 50, 6.5, 96], LN = [4, 9, 0, 0, 0, 6];
function pick(S, q, warm) { var r = Math.random(), z = 0, m, L, X, I = S.I; q.k = -1; for (m = 0; m < 6; m++) { z += I[m]; if (r < z) { q.k = m; break; } } q.w = Math.random() * 0.9; if (q.k < 0) return; q.y = warm ? Math.random() * 60 : -2 - Math.random() * 26; q.s = RATE[q.k]; X = Math.random() * 128; L = land(S, X); q.l = L[0]; q.g = L[1]; q.x = X - q.s * (q.l - q.y); q.b = 0; q.h = Math.random() * 6; q.v = VEL[q.k] * (0.85 + Math.random() * 0.3) * (q.k === 4 ? 0.8 + q.f * 0.3 : 1); if (q.y > q.l) q.y = q.l - 1; }
/* what falls passes behind the seed discs: pale dots on them would look like eyes */
function ondisc(S, x, y) { var i, h, a, b, r; for (i = 0; i < 4; i++) { h = S.hd[i]; a = x + 0.5 - h.x - h.fx * HB9[i].r * 0.3; b = y + 0.5 - h.y - h.fy * HB9[i].r * 0.3; r = HB9[i].r * 0.62 + 1; if (a * a + b * b < r * r) return true; } return false; }
function fall(k, S) {
  var I = S.I, i, q, n = 190, x, y, j, A = S.dp, to = S.Io, sum = 0, f, L; for (i = 0; i < 6; i++) to[i] = 0; if (S.ct > 2.6) { if (S.on === 5) to[0] = 0.3; if (S.on === 6) to[1] = 0.72; if (S.on === 7) to[2] = 0.22; if (S.on === 8) to[3] = 0.32; if (S.on === 9) to[4] = 0.46; if (S.on === 11) to[5] = 0.5; }
  for (i = 0; i < 6; i++) { I[i] = to[i] > I[i] ? Math.min(to[i], I[i] + k.dt * (0.012 + I[i] * 0.45)) : Math.max(to[i], I[i] - k.dt * (0.02 + I[i] * 0.4)); sum += I[i]; }
  if (!A) { A = S.dp = []; for (i = 0; i < n; i++) A.push({ k: -1, w: 0.01, f: i % 3 ? 1 : 0.7, x: 0.5, y: 0.5, s: 0.5, l: 0.5, g: 0, b: 0, h: 0.5, v: 0.5, vy: 0.5 }); S.sp = []; if (S.ct > 90) { for (i = 0; i < 6; i++) I[i] = to[i]; for (i = 0; i < n; i++) pick(S, A[i], 1); } }
  if (sum < 0.002) { for (i = 0; i < n; i++) if (A[i].k >= 0) break; if (i === n && !S.sp.length) return; }
  var c1 = nq(k, '#f4faff'), c2 = nq(k, '#bcccf0'), cs = k.wt; if (k.dw < 1) c1 = mix(c1, '#c4d8f8', 0.5 * (1 - k.dw));
  for (i = 0; i < n; i++) { q = A[i]; if (q.k < 0) { q.w -= k.dt; if (q.w < 0 && sum > 0.004) pick(S, q, 0); continue; }
    if (q.b) { q.vy += 95 * k.dt; q.y += q.vy * k.dt; q.x += q.s * k.dt; if (q.y > q.l) { q.y = q.l; q.b++; q.vy = -14; if (q.b > 4) { q.k = -1; continue; } } if (q.y > 66) { q.k = -1; continue; } if (!ondisc(S, q.x, q.y - 1)) rect(q.x, q.y - 1, 2, 2, cs); continue; }
    q.y += q.v * k.dt; q.x += q.v * q.s * k.dt;
    if (q.y >= q.l) { if (q.k === 2) { q.b = 1; q.vy = -18 - Math.random() * 12; q.s = Math.random() * 18 - 9; if (q.g > 1) S.hd[q.g - 2].kick = 1; if (q.g) { q.l = 47 + Math.random() * 14; q.b = 2; } continue; } if (q.k !== 4 && S.sp.length < 46) S.sp.push([q.x, q.l, 0.001]); pick(S, q, 0); if (q.k >= 0) { L = -2 - Math.random() * 20; q.x += q.s * (L - q.y); q.y = L; } continue; }
    x = q.x; y = q.y; if (q.k > 1 && q.k < 5 && ondisc(S, x, y)) continue; if (q.k === 4) { x = Math.round(x + Math.sin(k.t * 0.9 + q.h) * 1.8); y = Math.round(y); if (q.f === 1) rect(x, y, 2, 2, cs); else px(x, y, cs); continue; } if (q.k === 2) { rect(x, y, 2, 2, cs); continue; }
    if (q.k === 3) { if (i & 1) { px(x, y, cs); px(x + 1, y, cs); px(x, y + 1, c2); } else for (j = 0; j < 3; j++) px(x - j * q.s, y - j, c2, 0.9 - j * 0.2); continue; }
    L = LN[q.k] - (q.f < 1 ? 2 : 0); for (j = 0; j < L; j++) px(x - j * q.s, y - j, j < 2 && q.f === 1 ? c1 : c2, (q.f < 1 ? 0.42 : 0.74) * (1 - j / L * 0.6)); }
  for (i = S.sp.length - 1; i >= 0; i--) { q = S.sp[i]; q[2] += k.dt * 3.6; if (q[2] > 1) { S.sp.splice(i, 1); continue; } f = q[2]; px(q[0] - 1 - f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); px(q[0] + 1 + f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); }
}
/* water runs together at the tips of petals and leaves and drops off */
function drip(k, x, y, u, v, f) { if (u < 0.4) { px(x, y, k.wt, v * u * 2.2); if (u > 0.2) px(x, y + 1, k.wt, v * (u - 0.2) * 4); } else { u = (u - 0.4) / 0.6; rect(x, y + 1 + u * u * f, 1, 2, k.wt, v); } }
function drips(k, S) {
  var v = Math.max(S.wet9, S.w[8] * 0.8, S.bed * 0.7), i, p, B, sp = 0.28 + 0.27 * S.wet9 + 0.25 * S.clu, L = S.tips; if (v >= 0.12) {
    for (i = 0; i < L.length; i++) drip(k, L[i][0], L[i][1], (S.dph * (1 + (i % 3) * 0.13) + i * 0.37) % 1, v, 20);
    for (i = 0; i < 4; i++) { B = S.hd[i].bt; for (p = 0; p < HB9[i].n; p++) if (B[p * 3 + 2] > 0 && B[p * 3 + 1] > S.hd[i].y + HB9[i].r * 0.35 && p % 2 === 0) drip(k, B[p * 3], B[p * 3 + 1] + 1, (S.dph * (1 + (p % 3) * 0.11) + p * 0.29 + i * 0.4) % 1, v, 26); } S.dph += k.dt * sp; }
  L.length = 0; }

/* ---------- light, clocks, the frame ---------- */
var SUN9 = [1, 0.9, 1, 0.15, 0.1, 0, 0, 1, 0.05, 0.4, 0.6, 0.3], MOO9 = [1, 0.9, 1, 0.1, 0.2, 0, 0, 0.9, 0, 0.4, 0.1, 0], SUNV = [1, 0.95, 1, 0, 0, 0, 0, 1, 0, 0, 0.5, 0], MOOV = [1, 0.95, 1, 0, 0, 0, 0, 0.9, 0, 0, 0, 0];
var FWS = [0, 0, 0, 0, 0, 0.42, 1, 0.06, 0.34, 0, 0, 0.7], WIN = [0.1, 0.14, 0.8, 0.12, 0.02, 0.12, 0.08, 0.26, 0.2, 0.05, 0.03, 1], GUS = [0.4, 0.3, 1.05, 0.25, 0, 0.12, 0, 0.35, 0.25, 0, 0.1, 1.25], GAP = [16, 18, 9, 22, 30, 20, 30, 14, 16, 30, 26, 7], COV = [0, 0, 0, 0, 0, 0, 0, 0, 0.44, 1, 0, 0], DRY = [0, 0, 0, 0, 0, 0, 0, 0, 0.72, 1, 0, 0], HNG = [0, 0, 0, 0.66, 0.2, 0.95, 1.2, 0.3, 0.6, 0.6, 0, 0.45], SHT = [0, 0, 0, 0.1, 0.66, 0.2, 0.42, 0.1, 0.4, 0.4, 0, 0.3], SMK = [0.35, 0.3, 0.6, 0.9, 0.8, 1, 0.8, 0.5, 1, 1, 0.3, 0.5];
/* what each weather does to the flowers themselves: how far they follow the sun, how far the neck gives, petals stuck together, gaps and torn leaves, limp leaves, heads to the glowing cloud, beads, lean of the stems, how far they close at night */
var HOW = { fo: [1, 0.9, 0.55, 0, 0, 0, 0, 0.6, 0, 0, 0, 0], nk: [0, 0, 0, 0.2, 0, 0.7, 1.15, 0, 0, 0, 0, 0.3], clu: [0, 0, 0, 0, 0, 0.25, 1, 0, 0, 0, 0, 0.45], hol: [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], lim: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0], bed: [0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0], ln: [0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0.7] }, HRT = { fo: 0.12, nk: 0.075, clu: 0.09, hol: 0.09, lim: 0.1, bed: 0.1, ln: 0.12 }, NSH = [0.8, 0.65, 0.4, 0.9, 0.9, 0.7, 0.9, 0.5, 0.5, 0.5, 0.1, 0.5];
function put(o, q) { for (var n in q) o[n] = q[n]; return o; }
function figures(k) { k.fl = 0.5; k.k1 = 0.5; k.k2 = 0.5; k.nW = 0.5; k.uW = 0.5; k.dw = 0.5; k.wl = 0; k.b1 = 0.5; k.b2 = 0.5; k.lx = 0.5; k.ly = 0.5; k.sunv = 0.5; k.moov = 0.5; k.vd = 0.5; k.A1 = null; k.A2 = null; k.Qq = null; k.gold = null; k.sc = null; k.sq = null; k.wt = null; k.tc = null; k.Q = null; k.PC = null; k.LC = null; k.RP = null; k.SDC = null; k.straw = null; k.pale = null; k.ln1 = null; k.mid = null; k.shd = null; k.ln2 = null; k.rut = null; }
function tints(k, w) { var i, j, n, q, Q = []; for (j = 0; j < 18; j++) { q = [0.5, 0.5, 0.5]; q[0] = q[1] = q[2] = 1e-7; for (i = 0; i < 12; i++) if (w[i] > 0.002) for (n = 0; n < 3; n++) q[n] += w[i] * (PD[i][j][n] * k.dw + PU[i][j][n] * k.uW + PN[i][j][n] * k.nW); Q[j] = q; } return Q; }
function go9(S, k, n, to, r, d) { if (S.ct > d) S[n] += clamp(to - S[n], -r * k.dt, r * k.dt); }
function clock(k, S, on, fresh) {
  var t = k.t, i, v, td, need, e = 1 - Math.exp(-k.dt * 0.5), w = S.w; for (i = 0; i < 12; i++) { S.v[i] += ((i === on ? 1 : 0) - S.v[i]) * e; w[i] += (S.v[i] - w[i]) * e; }
  S.el += (k.el - S.el) * (1 - Math.exp(-k.dt * 0.35)); k.el = S.el; td = k.el > (S.td === 0 ? 0.32 : 0.4) ? 0 : k.el > (S.td === 2 ? -0.08 : -0.16) ? 1 : 2; if (td !== S.td) { S.td = td; S.ca = 0; }
  k.dw = clamp((k.el - 0.12) / 0.5, 0, 1); if (k.dw > 0.996) k.dw = 1; if (k.dw < 0.004) k.dw = 0; k.nW = k.dw > 0 ? 0 : 1 - clamp((k.el + 0.4) / 0.5, 0, 1); if (k.nW > 0.996) k.nW = 1; k.uW = 1 - k.dw - k.nW;
  k.lx = -0.7 * k.dw - 0.88 * k.uW + 0.6 * k.nW; k.ly = -0.72 * k.dw + 0.3 * k.uW - 0.5 * k.nW; S.lx9 = k.lx; S.ly9 = k.ly; S.up += k.dt * (0.03 + w[2] * 0.05 + w[11] * 0.06);
  go9(S, k, 'cov', COV[on], 0.075, on > 7 && on < 10 ? 6 : 2.5); go9(S, k, 'fw', FWS[on], 0.09, FWS[on] > 0.2 ? 4.5 : 3); go9(S, k, 'wn', WIN[on], 0.16, 0); go9(S, k, 'hp', on === 7 ? 0.6 : 0, on === 7 ? 0.05 : 0.09, on === 7 ? 4 : 2); go9(S, k, 'dry', DRY[on], 0.072, on > 7 && on < 10 ? 0.6 : 3); go9(S, k, 'hang', HNG[on], 0.1, 1.5); go9(S, k, 'shut', Math.max(SHT[on], k.nW * NSH[on]), 0.12, 0); for (i in HOW) go9(S, k, i, HOW[i][on], HRT[i], i === 'hol' ? 3 : 1); go9(S, k, 'torn', on === 11 ? 1 : on === 7 ? 0.45 : 0, 0.06, 2); go9(S, k, 'smk', SMK[on], 0.1, 1); go9(S, k, 'wet9', on === 5 || on === 6 || on === 11 ? 1 : 0, 0.09, 3); go9(S, k, 'bo', (on === 0 || on === 1 || on === 10) && k.nW < 0.1 ? 1.9 : on === 2 || on === 3 ? 1 : 0, 0.16, 3); v = k.uW * HOW.fo[on]; if (fresh) S.west = v; go9(S, k, 'west', v, 0.12, 0);
  v = 0.72 + 0.4 * Math.sin(t * 0.55) + 0.16 * Math.sin(t * 1.27 + 1); S.wp += k.dt * (0.55 + S.wn * 1.6); S.am = 0.2 * Math.min(1, S.wn * 6) + S.wn * 1.5 * v;
  /* a front of wind crosses, then there is a pause */
  S.gx += k.dt * (34 + 30 * S.wn); if (S.gx > 420) { S.gw -= k.dt; if (S.gw < 0) { S.gx = -30; S.gw = GAP[on] - 5; } } go9(S, k, 'gA', GUS[on], 0.3, 0);
  S.beat = w[6] * (0.5 + 0.5 * Math.sin(t * 9)); S.wr += k.dt * Math.min(2, 0.35 + S.wn * 1.7 + S.gA * 0.4 * Math.exp(-Math.pow((S.gx - 90) / 60, 2))) * (1 - 0.7 * w[4]); if (S.wr > TAU) S.wr -= TAU; S.fl9 += k.dt * (1.6 + S.fw * 2.6);
  S.bp += k.dt * (0.07 + 0.05 * w[11]); S.bmx = 60 + 44 * Math.sin(S.bp); S.my += k.nW > 0.5 ? (17 - 2 * w[7] - S.my) * (1 - Math.exp(-k.dt * 0.075)) : (36 - S.my) * (1 - Math.exp(-k.dt * 0.4));
  go9(S, k, 'gr', on !== 10 && w[10] > 0.02 ? 1 : 0, on === 10 ? 0.3 : w[10] > 0.02 ? 0.13 : 9, 0);
  S.px += k.dt * 7; if (S.px > 118) S.px -= 104;
  need = S.td > 0 || on === 5 || on === 6 || on === 11 || on === 8 || on === 4; if (fresh) { S.win = need ? 1 : 0; S.attic = S.td === 2 ? 1 : 0; } if (S.ca > 3) go9(S, k, 'win', need ? 1 : 0, 0.45, 0); if (S.ca > 5) go9(S, k, 'attic', S.td === 2 ? 1 : 0, 0.4, 0);
}
function hues(k, S, w) {
  var i, v, Q = k.Qq = tints(k, w), a, b, m, n; k.k1 = k.k2 = k.sunv = k.moov = 1e-7; for (i = 0; i < 12; i++) { k.k1 += w[i] * SUN9[i] * k.uW; k.k2 += w[i] * MOO9[i] * k.nW; k.sunv += w[i] * SUNV[i]; k.moov += w[i] * MOOV[i]; }
  k.gold = mix('#ffd070', Q[6], 0.35); k.A1 = mix(Q[17], Q[4], 0.35); k.A2 = mix(mix(Q[17], Q[5], 0.42), '#4c64b0', 0.25); k.b1 = 1.0; k.b2 = 0.84 + 0.1 * w[9] + 0.12 * w[10] + 0.06 * w[11]; k.wl = 0; k.tc = {}; k.wt = T3(k, '#ffffff', '#fff0e4', '#d4e2ff'); k.sc = mix(T3(k, '#ffffff', '#ffece8', '#d4e2ff'), Q[5], 0.16); k.sq = mix(k.sc, Q[17], 0.24); k.Q = []; k.pale = mix(mix(Q[9], '#e4f0e8', 0.62), Q[17], 0.12 + 0.3 * k.nW);
  v = k.dw * (0.08 * w[3] + 0.12 * w[5] + 0.28 * w[6] + 0.12 * w[8] + 0.28 * w[11]); k.vd = v > 0.004 ? v : 0;
  a = mix(Q[14], Q[17], 0.45); k.RP = ramp([a, Q[14], mix(Q[14], Q[13], 0.6), Q[13], mix(Q[13], Q[12], 0.6), Q[12], mix(Q[12], '#ffffff', 0.35)]);
  k.LC = [Q[9], Q[10], Q[11], mix(Q[9], Q[12], 0.4)]; v = mix(Q[15], Q[13], 0.42); k.straw = [mix(v, Q[12], 0.25), mix(v, Q[14], 0.35), mix(Q[14], Q[17], 0.42), mix(v, Q[12], 0.5)]; k.SDC = [mix(nq(k, '#643040'), Q[17], 0.12), mix(nq(k, '#9c5440'), Q[17], 0.05), nq(k, '#d08c50')]; if (S.dry > 0.02) for (i = 0; i < 3; i++) k.SDC[i] = mix(k.SDC[i], nq(k, ['#5c4050', '#8c6460', '#b88c78'][i]), S.dry);
  k.PC = [[], [], []]; for (n = 0; n < 3; n++) { m = k.PC[n]; b = n === 1 ? 0.3 : 0; m[80] = mix(Q[12], '#ffffff', b); m[112] = mix(Q[13], Q[12], b * 2); m[100] = mix(Q[14], Q[13], 0.45 + b); m[107] = n === 2 ? k.straw[2] : mix(k.SDC[0], k.LC[1], 0.35 * k.nW); m[99] = k.SDC[1]; m[103] = Q[9]; m[98] = mix(k.straw[1], k.SDC[1], 0.45); }
  k.shd = mix(mix(Q[11], k.straw[2], S.dry * 0.8), Q[17], 0.4); k.mid = mix(mix(mix(Q[10], Q[9], 0.35), k.straw[1], S.dry * 0.7), Q[15], 0.3); k.ln1 = mix(Q[15], nq(k, '#ffd8a0'), 0.3); k.ln2 = mix(k.ln1, Q[16], 0.5); k.rut = mix(Q[16], nq(k, '#e0a47c'), 0.3);
  return Q;
}
var FP = [[60, 9, 4.6], [66, 14, 5.6], [56, 15, 4.8], [64, 6, 6.2], [59, 12, 4.4], [65, 11, 5.4]], FS = [[70, 12], [60, 6], [116, 18], [76, 8], [40, 4], [108, 6]];
function flash(k, S, on) {
  var w = S.w, p, lf; S.lnx -= k.dt; if (S.lnx < 0 && (on === 11 && w[11] > 0.8)) { S.li++; p = FP[S.li % 6]; S.lt = 1; S.lnx = p[2] + 1; if (on === 11) p = FS[S.li % 6]; S.lx = p[0]; S.ly = p[1]; } S.lt = Math.max(0, S.lt - k.dt * 0.62);
  lf = Math.pow(Math.sin(S.lt * PI), 2) * (0.78 + 0.22 * Math.sin(S.lt * 10 + S.li)) * (w[11] * 0.6);
  var sf = S.sfr || (S.sfr = STORMF.make({ id: 'sunflowerfield', x0: 0, x1: 128, y1: HZ + 1, top: 1, base: 26, ground: HZ, size: 'wide', free: [46, 86], light: -1, from: -1 })); STORMF.step(sf, w[10], k.t); if (sf.flash > lf) lf = sf.flash; S.lfl = lf * 0.95;
  if (on === 5 || on === 6) { S.wet = Math.min(10, S.wet + k.dt); S.bt = -1; } else if (on > 1 || k.nW > 0.05 || k.uW > 0.6) { S.wet = 0; S.bt = -1; } else { if (S.wet >= 9) { S.bt = 0; S.hold = 72; } S.wet = 0; } if (S.bt >= 0) { S.bt += k.dt; if (S.bt > S.hold + 9) S.bt = -1; } S.bw = clamp(S.bw + k.dt * (S.bt > 4 ? 0.17 : on < 2 ? -0.1 : -0.35), 0, 1);
  return lf;
}
var RBQ = ['#ff6464', '#ffac48', '#fff080', '#68e8a0', '#58b4ff', '#b088f4'].map(C);
function bow(S, k, v) { var x, y, r; for (y = 0; y < 34; y++) for (x = 30; x < W; x++) { r = Math.sqrt((x - 92) * (x - 92) + (y - 54) * (y - 54)); if (r < 50 && r >= 43) px(x, y, RBQ[Math.min(5, (50 - r) / 7 * 6 | 0)], 0.5 * v * Math.min(1, (50 - r) * 1.2, (r - 42.4) * 1.2)); } }
function heavens(k, S, Q, lf, gq) {
  var w = S.w, y, q, v, r, R = ramp24([Q[3], Q[4], Q[5], Q[6]]), s3 = [Q[0], Q[1], Q[2]], clr = w[0] + w[1] + w[2] + w[7] * 0.6 + w[10] * 0.5; for (y = 0; y < HZ + 1; y++) row(y, g3(s3, Math.pow(y / HZ, 1.15)));
  if (k.nW > 0.02) { k.storm = k.rain = k.snow = k.cloudy = false; wStars(k, 0, 26, 46, 57, clr * k.nW); }
  v = (k.k1 + w[4] * 0.4 * k.uW) * (1 - 0.75 * w[10]) * (1 - smooth01(S.w[10], 0, 0.5)); if (v > 0.02) { q = mix('#ffb060', Q[6], 0.3); halo(SUNX, 28, 44, q, 0.4 * v); halo(SUNX, 28, 17, q, 0.5 * v); v = k.uW * k.sunv * (1 - clamp(w[10] * 1.5, 0, 1)); if (v > 0.03) disc(SUNX, Math.round(27 + 14 * k.nW), 5, '#fff2c0', Math.min(1, v * 1.3)); }
  v = w[4] * k.dw; if (v > 0.02) halo(60, 14, 30, '#fff4c8', 0.45 * v); v = w[4] * k.nW; if (v > 0.02) { halo(80, 12, 58, '#d8e8f0', 0.64 * v); halo(80, 12, 26, '#e8f0ec', 0.33 * v); };
  /* the full moon comes up hugely behind the Dame */
  v = k.moov * k.nW * (1 - smooth01(S.w[10], 0, 0.5)); if (v > 0.02) { y = Math.round(S.my); r = 9; halo(83, y, 36, '#8ca4e8', 0.5 * v); disc(83, y, r, '#fbf0d0', v); q = '#dcd0b8'; hl(77, y - 3, 4, q, v); hl(76, y - 2, 5, q, v); hl(77, y - 1, 3, q, v); hl(81, y + 3, 5, q, v); hl(80, y + 4, 4, q, v); hl(82, y - 6, 3, q, v); rect(76, y + 3, 2, 2, q, v); }
  cshade(S, R, lf * w[11] * 0.7, gq); if (S.sfr.on) STORMF.draw(S.sfr, fb, W, H, [k.dw, k.uW, k.nW], [Q[0], Q[1], Q[2]], null, null); if (S.bw > 0.01) bow(S, k, smooth01(S.bw, 0, 1)); farmland(k, S, Q, lf, gq);
}
function farmland(k, S, Q, lf, gq) { paint(k, S, Q); evelight(k, S, Q, lf, gq); }
/* the low sun rakes over the rows from its gap beside the tower: gold near it, long shades away from it; the moon does it from the other side, softly; a flash lights the field from behind */
function evelight(k, S, Q, lf, gq) {
  var a = k.k1 * 0.55, b = k.k2 * 0.34, g = k.gold, m = C('#c8dcff'), d = Q[17], x, y, i, v, u, q, f = S.sfr.flash * 0.36, X = k.nW > 0.5 ? 83 : SUNX, al = Math.max(a, b); if (al + f < 0.02) return; q = a > b ? g : m; if (f > al) { q = gq; X = 60; al = f; }
  for (y = 34; y < H; y++) { i = (y * W) * 3; for (x = 0; x < W; x++, i += 3) { if (GT[y * W + x] < 3) continue; u = (x - X) / (y - 22); u = u < 0 ? -u : u; v = 1.15 - u * 0.55 - (y - 36) * 0.012; if (v > 0) { v = Math.min(1, v) * al; fb[i] += (q[0] - fb[i]) * v; fb[i + 1] += (q[1] - fb[i + 1]) * v; fb[i + 2] += (q[2] - fb[i + 2]) * v; } else { v = Math.min(1, -v) * al * 0.5; fb[i] += (d[0] - fb[i]) * v; fb[i + 1] += (d[1] - fb[i + 1]) * v; fb[i + 2] += (d[2] - fb[i + 2]) * v; } } }
  /* long shadows over the lane */
  if (a > 0.04) for (i = 0; i < 5; i++) { y = [38, 42, 47, 53, 60][i]; u = lanec(y) - lanew(y) - 1; v = lanew(y) * 1.5; for (x = 0; x < v; x++) { b = y + x * (y - 32) / (u - SUNX + 12) * 0.35; rect(u + x, b, 1, i > 2 ? 2 : 1, d, a * 0.85 * (1 - x / v * 0.6)); } }
}
/* fog in banks: they part, the farm stands there, they close again */
function fogs(k, S, q, wf, m) {
  var x, y, b, v, j, F; if (wf < 0.02) return; F = S['fg' + m]; if (!F) F = S['fg' + m] = new Float32Array(CN); if (S.fr % 4 === m || S.fgn !== 3) { S.fgn = S.fgn | m; for (y = m === 1 ? 0 : 25; y < H; y++) for (x = 0; x < W; x++) F[y * W + x] = n2(x * 0.032 - k.t * 0.11 + m * 5, y * 0.09 + k.t * 0.03 + m); }
  for (y = m === 1 ? 0 : 25; y < (m === 1 ? 50 : H); y++) for (x = 0, j = y * W * 3; x < W; x++, j += 3) { b = F[y * W + x]; if (m === 1) { v = clamp(0.46 + FY[y] * (0.26 + (b - 0.5) * 1.9), 0.25, 0.97); if (y > 37) v *= (50 - y) / 13; } else v = clamp((74 - y) / 34 + (b - 0.5) * 0.9, 0.1, 0.94) * clamp((y - 24) / 14, 0, 1); v *= wf; if (v < 0.02) continue; b = Math.min((b - 0.5) * 16, 254 - Math.max(q[0], q[1], q[2])); fb[j] += (q[0] + b - fb[j]) * v; fb[j + 1] += (q[1] + b - fb[j + 1]) * v; fb[j + 2] += (q[2] + b - fb[j + 2]) * v; }
}
var FY = (function () { var a = [], y; for (y = 0; y < H; y++) a.push(smooth01(y, 4, 26)); return a; })();
var PW = (function () { var a = new Float32Array(H), y; for (y = 0; y < H; y++) a[y] = (N1(y * 0.17 + 5) - 0.5) * 14 + (N1(y * 0.5 + 40) - 0.5) * 4; return a; })();
/* cloud shadow and light pass over the land, not over the sky */
function pools(k, S, Q, v) { var i = 24 * W, j = i * 3, sq = Q[17], h, y, lv = 0.26 * v * (k.dw + 0.4 * k.uW), gw = mix('#fff6c8', Q[2], 0.3); for (; i < CN; i++, j += 3) { if (!GT[i]) continue; y = i >> 7; h = (i & 127) + (y - 36) * 0.9 - S.px + PW[y]; h -= Math.round(h / 104) * 104; h = Math.abs(h) / 24; if (h < 0.95) { h = clamp((0.95 - h) * 5, 0, 1) * lv; fb[j] += (gw[0] - fb[j]) * h; fb[j + 1] += (gw[1] - fb[j + 1]) * h; fb[j + 2] += (gw[2] - fb[j + 2]) * h; continue; } h = smooth01(h, 0.95, 1.25) * 0.36 * v; fb[j] += (sq[0] - fb[j]) * h; fb[j + 1] += (sq[1] - fb[j + 1]) * h; fb[j + 2] += (sq[2] - fb[j + 2]) * h; } }
function begin(c, k, on) {
  var S = { gr: 1e-9, am: 1e-9, attic: 1e-9, beat: 1e-9, bmx: 48.5, bp: -0.6, bo: on < 2 || on === 10 ? 1.9 : on < 4 ? 1.01 : 1e-9, bt: -1.01, bw: 1e-9, ca: 99.5, ck: [], cov: COV[on] + 1e-9, ct: 99.5, cy: 0, cy2: 0.5, dp: null, dry: DRY[on] + 1e-9, el: k.el + 1e-9, fA: null, fB: null, fN: null, fb: [], fg1: null, fg2: null, fgn: 0, fl9: 1e-9, fr: 0, ft: 19.5, fw: FWS[on] + 1e-9, gA: GUS[on] + 1e-9, gw: 1.5, gx: 300.5, hang: HNG[on] + 1e-9, hd: [], hold: 72.5, hp: on === 7 ? 0.6 : 1e-9, I: new Float64Array(6), Io: new Float64Array(6), K9: null, kb: new Float32Array(CN * 3), lfl: 1e-9, li: 0, lnx: 2.6, lt: 1e-9, lx: 59.5, lx9: 1e-9, ly: 12.5, ly9: 1e-9, my: 27.5, on: on, pt: [], px: 52.5, shut: 1e-9, smk: SMK[on], sp: null, td: 0, torn: on === 11 ? 1 + 1e-9 : on === 7 ? 0.45 : 1e-9, up: 0.01, v: new Float64Array(12), w: new Float64Array(12), west: 1e-9, wet: 1e-9, wet9: on === 5 || on === 6 || on === 11 ? 1 : 1e-9, win: 1e-9, wn: WIN[on], wp: 0.01, wr: 0.2 }, i;
  c.st.sf9 = S; S.w[on] = S.v[on] = 1; S.td = k.el > 0.36 ? 0 : k.el > -0.12 ? 1 : 2; S.shut = Math.max(SHT[on], S.td === 2 ? NSH[on] : 0) + 1e-9; for (i in HOW) S[i] = HOW[i][on] + 1e-9; S.tips = []; S.dph = 0.01; if (S.td === 2) S.bo = 1e-9; else S.my = 44.5;
  for (i = 0; i < 4; i++) { HB9[i].i = i; S.hd.push({ x: HB9[i].x + 1e-6, y: HB9[i].y + 1e-6, fx: 0.01, fy: 0.01, cl: S.shut, dry: 1e-9, g: 1e-9, gv: 1e-9, kick: 1e-9, cap: 1 - 1e-9, cw: 3.5 + i * 5.3, K: null, tp: null, tm: 0, tx: 0, len: new Float32Array(40), wilt: new Float32Array(40) }); } for (i = 0; i < 3; i++) S.fb.push({ x: 140.5, y: 10.5, p: 1.01, at: -1, to: -1, w: 1.5, e: 0.1, l: -1, fx: 0.5, fy: 0.5, sh: false });
  return S;
}
W3.add({ id: 'sunflowerfield', name: 'Sunflower Field', how: 'We stand inside the field. Four huge sunflowers are close in front, each with its own way: one in full bloom, an old one bowed by its seeds, a young one that follows the sun, a late one still opening. Rows run back to a white farmhouse and a stone tower with a wind wheel. Wind crosses the field as one bright wave. By day the heads follow the sun, at dusk the whole field looks west, at night they close and hang and a huge moon comes up behind the tallest. Rain bows them and the lane turns into a brook; a storm turns up the pale undersides of the leaves and tears petals off; for sleet and snow the petals drop one by one and dry heads carry caps of snow that slide off',
  ev: [
    { id: 'finch', mean: 420, dur: 14, noNight: true, ok: function (q) { return !q.rain && !q.snow; }, start: function (e) { e.b = []; for (var i = 0; i < 7; i++) e.b.push([i * 5 + rR(-1, 1), rR(-3, 3), rR(0, 6)]); }, draw: function (e, q) { var M = q.dusk ? { k: '#4c3860', w: '#e8c8c0', r: '#e04840', t: '#a87c70', y: '#f8bc30', o: '#c89880' } : { k: '#342c48', w: '#fff0dc', r: '#f03c34', t: '#d8a878', y: '#ffd41c', o: '#f0c8a0' }; e.b.forEach(function (b) { var x = -6 + e.p * 172 - b[0] * 2, y = 13 + b[1] * 1.6 + Math.sin(e.p * 30 + b[2] * 0.3) * 2, s = [0, 1, 2, 1][(e.tt * 11 + b[2] | 0) % 4]; spr9(BFLY[s], x, y + BOY[s], 5, 1, M); }); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), S = c.st.sf9, i, q, v, w, Q, lf, gq, fq, fg, on = o.page && IX[o.page] !== undefined ? IX[o.page] : k.storm ? 11 : k.snow ? 9 : k.rain ? 5 : k.cloudy ? 3 : o.wind >= 20 ? 2 : 0, fresh = !S; figures(k); k.fl = 0; place(); heroes0(); if (fresh) S = begin(c, k, on);
    if (S.on !== on) { S.on = on; S.ct = 0; S.ca = 0; } S.ct += k.dt; S.ca += k.dt; S.fr++;
    clock(k, S, on, fresh); winds(k, S); w = S.w; Q = hues(k, S, w); for (i = 0; i < 4; i++) posture(k, S, i, fresh);
    if (fresh || S.fr & 1) cfield(S, k); lf = flash(k, S, on); gq = C(k.nW > 0.5 ? '#ffe8f0' : '#fff4cc');
    if (fresh || !(S.fr & 1)) { heavens(k, S, Q, lf, gq); S.kb.set(fb); } else fb.set(S.kb);
    fg = w[4]; fq = mix(mix(Q[2], '#ffffff', 0.06 * k.dw), Q[17], 0.34 * k.nW);
    farm(k, S, Q); wheel(k, S, Q); smoke(k, S, Q); brook(k, S, Q); heads(k, S, Q, 0, 46); if (fg > 0.02) fogs(k, S, fq, fg * (1 - 0.18 * k.nW), 1); heads(k, S, Q, 46, 99); if (fg > 0.02) fogs(k, S, fq, fg * (1 - 0.3 * k.nW), 2);
    v = w[1] * (1 - 0.4 * k.nW); if (v > 0.03) pools(k, S, Q, v); v = w[3] * (1 - 0.5 * k.nW) + w[11] * 0.7 * (1 - k.nW); if (v > 0.03) beam(k, S, Q, v);
    q = k.Q; k.Q = null; for (i = 0; i < q.length; i++) halo(q[i][0], q[i][1], q[i][2], q[i][3], q[i][4] * (1 - 0.5 * fg));
    flock(k, S, on); hero(k, S, Q, 1); hero(k, S, Q, 0); hero(k, S, Q, 3); hero(k, S, Q, 2);
    for (i = 0; i < 3; i++) finch(k, S, i, fresh); chunks(k, S);
    drips(k, S); petals(k, S); fall(k, S);
  }
});
