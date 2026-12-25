/* Balloon Valley, nobody about. Vineyard terraces on both sides of a river: a white village with red roofs on the left slope, a six-armed windmill on the right hill, an open barn at its foot. The hero is the great red and white balloon. It lives on a cart on a short track beside the barn: it flies, leans on its ropes, drips, hangs heavy, is let down, folds onto the cart, goes under a tarp or rolls into the barn, always one step after the other. Wind blows to the right. The sun sets, and the moon stands, over the valley's far end. */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
function sp(s) { return s.split(' ').map(C); }
/* sky top, middle, horizon | cloud deep, shade, light, crest | far ridge, near ridge | vine light, middle, dark | terrace wall light, shade | meadow light, middle | water | shade tint */
var PD = [
  '#2478dc #6cb8f4 #e4f2e8 #90b0e0 #c4d8f4 #f4faff #ffffff #a4b8e8 #7c94d0 #a4d858 #54b058 #28806c #fcd0a0 #dc9880 #b0e064 #78c464 #58b8ec #6878b8',
  '#3c84d4 #88c0ec #fcf0dc #7c98d0 #b0c4e8 #f8f4f0 #fffdf4 #a8b4dc #8090c8 #a8d45c #58ac60 #2c7870 #f8cca4 #d49488 #b4dc68 #7cbc68 #64b0e4 #6470ac',
  '#1c60d0 #5ca4f4 #f4f8d8 #7ca4e8 #b4d0f8 #f4f8ff #ffffff #90b0e8 #6c90d4 #c4e860 #60bc54 #208468 #ffd498 #e49c74 #c0ec64 #84cc5c #3ca0e8 #5c78bc',
  '#b0b6c4 #cccdd0 #ece4d8 #989eb2 #b4b6c2 #d2d0d2 #e6e2dc #a4acc4 #8890b0 #94bc74 #5c9870 #3c7470 #dcc0a8 #b4948c #a4c47c #7cac78 #94b0c4 #70749c',
  '#c4d0e8 #e4e0ec #fff0dc #d8d4e4 #e8e0ec #f8f0ec #fffaf0 #c4c8e0 #a8b0d4 #a0c484 #6ca07c #508480 #f0cfb4 #cca49c #acc88c #88b484 #a8c4dc #9098bc',
  '#7c8cac #9cabc0 #d0d4d0 #64749c #7c8cac #9cacc0 #bcc4cc #8494b4 #6c80a4 #78b46c #44886c #286870 #d0a898 #a07c84 #88b870 #609c70 #7ca0bc #505c8c',
  '#405c70 #587c8c #94b0ac #3c5468 #4c687c #68889a #88a4ac #648494 #507084 #64a478 #38786c #245864 #a89890 #7c7480 #6ca47c #4c8870 #86a4a0 #344c6c',
  '#2090d8 #80ccf0 #f0fcf4 #5080c0 #84b0e0 #dcecfc #ffffff #90b8e0 #6c9ccc #98dc70 #44ac78 #1c7c78 #f4d0b4 #cc9c94 #a8e078 #70c478 #50b8e0 #5878b0',
  '#84909c #a0aab0 #ccccc4 #707c8c #8894a0 #a4acb4 #bcc0c4 #8c98a8 #748498 #a0a484 #74847c #586c74 #c0aca0 #948890 #9ca88c #80947c #849cac #5c6880',
  '#7c98d8 #a8bcec #e4e4f4 #7c94cc #a0b4e0 #ccd8f4 #f8f8ff #98acdc #8098d0 #a4a898 #7c8890 #606c88 #dcc4c4 #b4a0b4 #b0b8a8 #98a4a8 #88b0e0 #7c88c0',
  '#3c70c8 #94aee8 #ffe8b0 #6468a8 #9490c8 #e4ccdc #fff4e0 #a098d0 #7c7cbc #b0d458 #50a460 #287068 #ffc894 #dc9078 #bcdc60 #80b860 #78a8e4 #5c5c98',
  '#3c4468 #74708c #f0b078 #2c345c #40486e #5c6088 #7c80a4 #6c7098 #545c88 #80a468 #487c6c #2c5868 #b8907c #7c6878 #84a868 #5c8c6c #7088a8 #2c345c'].map(sp);
var PU = [
  '#44509c #e88478 #ffdc78 #844c84 #d47068 #ffa860 #ffe89c #9c6090 #6c4c84 #c4b84c #6c8450 #2c5058 #ffa868 #a05c70 #d0bc50 #7c9458 #f4a468 #4c3c70',
  '#2c78a8 #a4c0b8 #ffe4b0 #5c6ca0 #a87ca4 #f49c94 #ffd8b0 #7c84a8 #54689c #a8b868 #54846c #284c64 #f8b080 #94687c #b4c470 #6c9870 #b4bcb0 #3c4474',
  '#7c2c64 #e85c48 #ffc050 #7c3464 #c45058 #ff9050 #ffd880 #a04864 #6c3860 #d49c44 #80704c #3c4458 #ff9450 #9c4c5c #dca848 #907c50 #f47c50 #4c2c5c',
  '#5c6480 #7c8094 #f0b48c #4c5474 #646c88 #888c9c #d4a494 #6c7490 #54607c #7c9468 #4c7068 #30505c #bc9080 #80687c #889c70 #60846c #9c98a0 #3c4468',
  '#9c84a8 #dc9c9c #ffd49c #a88ca4 #c49ca0 #e8b4a0 #ffd4a8 #b48ca0 #947898 #a49c74 #6c7c74 #4c6470 #e4a888 #a87c88 #b0a47c #84947c #d4a8a0 #6c5c84',
  '#38446c #5c6c90 #c8b4a4 #30385c #485478 #707ca0 #a09cb4 #505c84 #3c4c74 #64906c #30645c #18404c #ac7c74 #6c5470 #70986c #4c7c68 #7890a8 #2c305c',
  '#24404c #3c6068 #7c9890 #203844 #304c58 #4c6c78 #789498 #3c5c68 #2c4c58 #4c8068 #28605c #184450 #84706c #54545c #548468 #386c5c #7c9c94 #1c3444',
  '#2c4c8c #7c90b8 #ffc070 #2c4478 #4c649c #b094a8 #ffcc90 #64749c #48608c #a0b464 #4c8068 #205064 #ecac7c #907080 #acbc6c #649068 #c4a894 #34406c',
  '#48545c #646e74 #a8a098 #404a54 #545f68 #707a80 #949894 #56626c #444f5c #7c8470 #545f64 #3c4c58 #948480 #645c68 #80886f #64746a #7c8a90 #343c50',
  '#4858a4 #a088c0 #ffc8c0 #50589c #7c78b4 #b8a0cc #fcd0d4 #8080bc #6468ac #9c9088 #706c80 #505478 #d4a4a4 #9c7c9c #a89c94 #847f90 #c0a0c8 #483c88',
  '#2c2c60 #844c80 #ff9c64 #34285c #5c3c74 #a4587c #f89080 #6c4878 #4c3868 #b0a450 #64744c #2c4854 #f09464 #8c5068 #bcac54 #788450 #dc8478 #342858',
  '#28304c #54506c #d88054 #1c2038 #2c304a #464860 #64607a #404464 #303854 #648860 #385c58 #203c4c #946c64 #584858 #6c8c60 #446c5c #706c84 #1c2040'].map(sp);
var PN = [
  '#101c5c #24408c #5c80bc #28387c #40589c #7c98d0 #c8d8fc #3c5494 #2c4080 #5ca080 #2c6c70 #183c5c #8c8cb8 #545890 #68a884 #408074 #4c78c0 #141c50',
  '#10284c #28547c #80a8b4 #2c4870 #447090 #88b0bc #dcf0ec #446c8c #2c5474 #68a884 #30746c #184454 #8498ac #506888 #74b088 #48887c #5890b0 #102840',
  '#1c1654 #443c94 #9c90d0 #3c3888 #605cb0 #a09ce0 #e4dcff #5450a0 #3c3c84 #74ac80 #38746c #203c5c #9c8cbc #605494 #80b484 #4c8878 #6c70c0 #181448',
  '#283040 #3c4858 #687480 #262e3c #364250 #4c5866 #687480 #40505f #303e4e #54806c #305c58 #1c404a #787c88 #4c5868 #5c8870 #3c6c60 #5c7080 #182030',
  '#40588c #6880ac #a4b8cc #4c6490 #647cac #8ca4c4 #b4c8dc #647ca8 #4c6494 #6c9884 #447474 #305c6c #94a4bc #647498 #749c88 #508078 #7894b8 #283c68',
  '#182848 #2c4468 #587490 #182844 #283c5c #4c688c #7490b0 #345070 #243c5c #488070 #205454 #143844 #646c88 #3c4c70 #508874 #306458 #5078a0 #101c38',
  '#102c34 #1c484c #4c7c78 #102a34 #1c3c48 #345c68 #5c8488 #2c5458 #1c4048 #3c7864 #1c544c #0c3840 #4c6468 #304c54 #44806c #245c50 #68a49c #0c2430',
  '#0c2060 #2c60a0 #94c4e0 #284c8c #4878b0 #94bce0 #f0fcff #4074ac #2c5890 #5cac84 #28746c #144460 #90a8cc #546ca4 #68b48c #408c78 #5494cc #102458',
  '#282e34 #3c464c #6c747c #242a30 #343c44 #4c545c #6c747c #424e58 #323e48 #64746c #445458 #2c3c48 #707478 #4c505c #687868 #4c5f5c #64747c #1a222c',
  '#243478 #4c68b0 #a8b8e4 #304884 #4c68a8 #7c98cc #c0d0f4 #5c74b4 #485ca0 #7c88a8 #586898 #3c4c84 #9498c8 #6470ac #8490b0 #687ca8 #6c90d0 #243474',
  '#141434 #342c5c #7c5c90 #1c1840 #342c5c #645488 #b49cc0 #483c70 #342c58 #64945c #346458 #1c3c4c #947490 #5c4870 #709c60 #447864 #7464a4 #14122c',
  '#141822 #242c3c #545c60 #10141c #1c222e #303848 #4c5668 #30384a #222a3a #40685c #24484c #16303c #606070 #3c4050 #487060 #2c544c #586c80 #0c1018'].map(sp);
var CN = W * H, HZ = 37;

/* ---------- clouds: twelve lobes a sky (x y rx ry), a different arrangement for every weather ---------- */
var LB0 = [
  [34, 33, 14, 1.7, 48, 33.6, 9, 1.8, 20, 32, 9, 1.2, 104, 28, 14, 1.8, 118, 27, 10, 1.2, 60, 90, 9, 3, 70, 90, 9, 3, 80, 90, 9, 3, 90, 90, 9, 3, 60, 90, 9, 3, 50, 90, 9, 3, 40, 90, 9, 3],
  [44, 15, 9, 4, 51, 10.5, 7, 8, 58, 13, 8, 6, 66, 16, 9, 3.4, 38, 17, 7, 2.2, 114, 9, 13, 4.4, 124, 7, 9, 6, 104, 11, 9, 2, 22, 27, 10, 1.4, 60, 90, 8, 1.4, 60, 90, 10, 3, 60, 90, 8, 2],
  [30, 16, 18, 1.8, 48, 12, 14, 1.6, 16, 21, 11, 1.3, 86, 7, 16, 1.8, 104, 12, 14, 1.6, 120, 6, 11, 1.6, 40, 27, 10, 1.1, 106, 25, 13, 1.3, 70, 3, 13, 1.2, 60, 90, 7, 1, 60, 90, 9, 3, 70, 90, 9, 3],
  [20, 3, 50, 7, 80, 2, 44, 9, 118, 5, 34, 7, 8, 14, 30, 3, 60, 12, 34, 3, 100, 14, 30, 3, 40, 21, 32, 1.8, 84, 22, 30, 1.6, 120, 24, 22, 1.4, 14, 27, 24, 1.4, 56, 30, 22, 1, 96, 29, 24, 1],
  [24, 8, 46, 1.6, 104, 13, 36, 1.4, 60, 21, 40, 1.1, 60, 90, 9, 3, 70, 90, 9, 3, 80, 90, 9, 3, 90, 90, 9, 3, 60, 90, 9, 3, 50, 90, 9, 3, 40, 90, 9, 3, 60, 90, 9, 3, 60, 90, 9, 3],
  [30, 2, 40, 10, 70, 4, 36, 9, 118, 3, 26, 11, 100, 11, 26, 5, 8, 10, 24, 5, 50, 14, 26, 3.6, 84, 17, 24, 3, 16, 20, 24, 2.4, 116, 21, 20, 2, 46, 24, 20, 1.8, 90, 26, 20, 1.4, 24, 29, 22, 1.2],
  [10, 6, 34, 17, 44, 5, 34, 19, 82, 4, 38, 18, 116, 6, 28, 19, 26, 21, 24, 6, 62, 23, 26, 6, 98, 22, 26, 5, 126, 25, 18, 5, 8, 27, 18, 3, 44, 29, 20, 2.4, 80, 29, 22, 2.4, 112, 28, 20, 2],
  [12, 3, 24, 9, 34, 4, 22, 11, 54, 3, 18, 10, 70, 1, 14, 5, 26, 14, 18, 4, 46, 13, 15, 4, 6, 16, 14, 4, 60, 10, 10, 3, 108, 30, 12, 1.3, 96, 31, 9, 1, 60, 90, 9, 3, 60, 90, 9, 3],
  [24, 2, 54, 6, 90, 4, 50, 8, 6, 12, 30, 4, 54, 13, 32, 3.4, 110, 16, 32, 4, 30, 20, 32, 2.6, 78, 22, 32, 2.4, 122, 25, 22, 2, 54, 28, 26, 1.8, 12, 28, 20, 1.6, 92, 28, 30, 1.4, 60, 32, 22, 1],
  [56, 28, 18, 5, 42, 31, 14, 3, 72, 25, 14, 6, 108, 22, 22, 6, 6, 22, 16, 4, 34, 3, 50, 3, 100, 2, 44, 4, 60, 12, 30, 1.6, 100, 11, 24, 1.8, 124, 12, 12, 3, 16, 13, 24, 1.6, 66, 33, 16, 2],
  [116, 27, 14, 1.4, 124, 25, 9, 1.6, 8, 28, 12, 1.4, 60, 90, 9, 3, 60, 90, 9, 3, 70, 90, 9, 3, 80, 90, 9, 3, 60, 90, 9, 3, 50, 90, 9, 3, 60, 90, 9, 3, 60, 90, 9, 3, 60, 90, 9, 3],
  [4, 4, 30, 24, 28, 4, 28, 22, 50, 3, 24, 18, 74, 0, 24, 16, 102, -2, 26, 14, 14, 21, 20, 8, 36, 18, 14, 6, 58, 14, 12, 5, 82, 9, 12, 3, 6, 26, 14, 4, 24, 26, 10, 3, 122, 2, 16, 6]];
/* billow, stretch, firmness, darkening to the base, flat bases, tilt */
var CP = [[0.6, 1.8, 0.9, 0.2, 0.7, 0], [0.8, 1.5, 1.1, 0.5, 0.85, 0], [0.65, 3.6, 0.75, 0.1, 0.2, -0.24], [0.25, 5.8, 0.4, 0.5, 0.2, 0.03], [0.1, 6, 0.3, 0.2, 0, 0], [0.5, 3.1, 0.5, 0.65, 0.3, 0.04], [0.45, 2.4, 0.4, 0.8, 0.2, 0], [0.75, 1.6, 0.9, 0.8, 0.5, 0.04], [0.35, 5, 0.4, 0.6, 0.2, -0.06], [0.6, 2, 0.5, 0.25, 0.3, 0], [0.6, 2.2, 0.8, 0.3, 0.7, 0], [0.8, 2.1, 0.85, 0.85, 0.3, 0.08]];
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

/* ---------- the place: fixed. 1 far ridge, 2 near ridge, 3 village slope, 4 mill hill, 5 valley floor and meadow, 6 path ---------- */
/* parts of the terraces (GP): 0 vine light, 1 vine, 2 vine shade, 3 wall light, 4 wall shade */
var GT = null, GP = null, GR = null, GS = null, GW = null, GU = null, GX = null, GN = 330, SUNX = 49, PAD = 80, BARN = 109, GND = 60, SPILL = null;
var RCX = [[36, 61, 0.7], [39, 66, 1.1], [42, 68, 1.7], [45, 65, 2.5], [49, 57, 4], [54, 50, 6], [59, 48, 8], [66, 52, 10.5]];
function rv(y, n) { var i = 0, a, b, t; while (i < 6 && y > RCX[i + 1][0]) i++; a = RCX[i]; b = RCX[i + 1]; t = clamp((y - a[0]) / (b[0] - a[0]), 0, 1); if (n === 1) t = t * t * (3 - 2 * t) * 0.5 + t * 0.5; return a[n] + (b[n] - a[n]) * t; }
function lslope(x) { return 28.5 + 1.2 * Math.sin(x * 0.16 + 1) + 17 * Math.pow(Math.max(0, x - 6) / 52, 1.7); }
function rslope(x) { return x > 108 ? 32.5 + (x - 108) * 0.02 : 32.5 + 15 * Math.pow((108 - x) / 28, 1.25); }
function windex(x, y) { return clamp((x - (y - 34) * 1.1 + 50) | 0, 0, GN - 1); }
function terrace(i, x, y, b) { var z = y - 0.5 * (b - 28), n = Math.log((z + 13) / 40) / 0.079, m = Math.floor(n), f = n - m, u = Math.sin(x * (2.3 - Math.min(1.2, (y - 28) * 0.036)) + m * 2.1); GP[i] = f < 0.26 ? (u > 0.1 ? 0 : 1) : f < 0.5 ? (u < -0.55 && y < 48 ? 2 : 1) : f < 0.68 ? 2 : f < 0.86 ? 3 : 4; }
function place() {
  if (GT) return; GT = new Uint8Array(CN); GP = new Uint8Array(CN); GR = new Float32Array(CN); GS = new Float32Array(CN); GW = new Float32Array(CN); GX = new Float32Array(CN); GU = new Int16Array(CN); SPILL = []; var x, y, i, h1, h2, l, r, c, w, t, d;
  for (x = 0; x < W; x++) { h1 = Math.round(31.5 - 5.4 * Math.exp(-Math.pow((x - 74) / 15, 2)) - 3 * Math.exp(-Math.pow((x - 98) / 10, 2)) - 6 * Math.exp(-Math.pow((x - 26) / 14, 2)) - N1(x * 0.02 + 7) * 1.6); h2 = Math.round(35.6 - 3.6 * Math.exp(-Math.pow((x - 88) / 13, 2)) - 2.6 * Math.exp(-Math.pow((x - 38) / 11, 2)) - N1(x * 0.03 + 21) * 1.2); l = lslope(x); r = rslope(x);
    for (y = Math.min(h1, h2, Math.round(l), Math.round(r)); y < H; y++) { i = y * W + x; GU[i] = windex(x, y); GS[i] = n2(x * 0.11, y * 0.27) * 0.6 + n2(x * 0.33 + 9, y * 0.6) * 0.3; GW[i] = n2(x * 0.09 + 4, y * 0.3 + 8); c = rv(y + 0.5, 1); w = rv(y + 0.5, 2); GR[i] = y > 36 ? Math.abs(x + 0.5 - c) - w : 99;
      if (y >= l && x < c - w - 1.5) { GT[i] = 3; terrace(i, x, y, l); continue; }
      if (y >= r && y < 52 + (x - 90) * 0.05 && (y < 47.5 || x > 86)) { GT[i] = 4; terrace(i, x, y, r); continue; }
      if (y < 37) { if (y >= h2) GT[i] = 2; else if (y >= h1) GT[i] = 1; continue; } GT[i] = 5; GX[i] = n2(x * 0.06 + y * 0.09, y * 0.55 + 3); if (y < 46 && x < 100) { t = Math.floor((x - 60) / (y - 24) * 1.5 + 40); d = y > 41 ? 1 : 0; t = hsh(t * 3.1 + d * 7); GT[i] = t < 0.34 ? 7 : t < 0.55 ? 8 : 5; if (y === 41 && x % 7 !== 3 || y === 37 && x % 5 !== 2) GT[i] = 9; } } }
  /* a pale path from the barn to the bridge */
  for (t = 0; t <= 1; t += 0.004) { x = lerp(lerp(98, 84, t), lerp(84, 71, t), t); y = lerp(lerp(57, 52, t), lerp(52, 43.6, t), t); d = t < 0.5 ? 2 : 1; for (c = 0; c < d; c++) { i = Math.round(y + c) * W + Math.round(x); GT[i] = 6; } }
  [22, 37, 90, 101, 122].forEach(function (X, n) { for (y = 32; y < 56; y++) { i = y * W + X; if ((GT[i] === 3 || GT[i] === 4) && GP[i] > 2) SPILL.push([X, y, n]); } });
}
/* the wind crosses the valley from left to right: one table of how far it bends things and one of how much they gleam */
var WL = new Float32Array(GN), WB = new Float32Array(GN);
function winds(k, S) { var i, a, s, u, g = 0.12 + S.wn * 0.5, A = S.gA; for (i = 0; i < GN; i++) { a = (i - S.gx) / (i > S.gx ? 9 : 30); a = Math.exp(-a * a) * A; s = Math.sin(S.wp * 1.9 - i * 0.085) * 0.6 + Math.sin(S.wp * 1.25 - i * 0.043 + 2) * 0.4; WL[i] = s * g + S.wn * 0.4 + a; u = clamp((s - 0.35) * 1.9, 0, 1) * (0.1 + 0.6 * Math.min(1, S.wn * 1.2)) + a * 0.7; WB[i] = Math.min(0.75, u) * (1 - 0.8 * S.cov); } }
function paint(k, S, Q) {
  var i, j, m, q, x, y, a, r, g, b, z, sc = k.sc, sq = k.sq, cv = S.cov, hp = S.hp, hz = Q[2], T3L, T4L, w11 = S.w[11], hi = mix(mix(Q[9], '#fffcd0', 0.35 * k.dw + 0.12), '#d8ecd8', 0.5 * Math.min(1, w11 + S.w[2] * 0.4)), fg1 = mix(Q[14], Q[12], 0.42), fg2 = mix(Q[15], Q[10], 0.6), fg3 = mix(Q[11], Q[10], 0.4), pal = [], L1 = mix(Q[7], hz, 0.3), L2 = mix(Q[8], hz, 0.08), s2 = mix(sc, sq, 0.6), pth = mix(Q[12], Q[14], 0.25), pud = mix(mix(Q[2], Q[1], 0.5), Q[16], 0.4);
  /* the village slope turns away from the day's sun, the mill hill towards it */
  T3L = [mix(Q[9], Q[10], 0.4), mix(Q[10], Q[11], 0.15), Q[11], mix(Q[12], Q[13], 0.3), Q[13]]; T4L = [Q[9], mix(Q[10], Q[9], 0.2), mix(Q[11], Q[10], 0.25), Q[12], mix(Q[13], Q[12], 0.25)];
  if (cv > 0.02) { L1 = mix(L1, mix(sc, L1, 0.45), cv); L2 = mix(L2, mix(sc, L2, 0.35), cv); }
  for (y = 24; y < H; y++) { a = y > 34 && y < 48 ? (48 - y) / 14 * 0.2 : 0; for (x = 0, i = y * W; x < W; x++, i++) { m = GT[i]; if (!m) continue; j = i * 3;
      if (m === 1 || m === 2) { q = m === 1 ? L1 : L2; fb[j] = q[0]; fb[j + 1] = q[1]; fb[j + 2] = q[2]; continue; }
      if (m < 5) { pal = m === 3 ? T3L : T4L; q = pal[GP[i]]; r = q[0]; g = q[1]; b = q[2]; if (GP[i] < 2) { z = WB[GU[i]]; if (z > 0.02) { r += (hi[0] - r) * z; g += (hi[1] - g) * z; b += (hi[2] - b) * z; } }
        z = GP[i]; if (cv > 0.02 && cv * 1.25 > GS[i] * 0.9 + (z === 2 ? 0.86 : z === 4 ? 0.4 : 0.02)) { q = z > 2 ? (z === 3 ? sc : sq) : m === 4 ? sc : s2; r = q[0]; g = q[1]; b = q[2]; } else if (hp > 0.02 && z !== 2 && hp * 0.62 > GS[i]) { r = sc[0]; g = sc[1]; b = sc[2]; } }
      else if (m > 6) { q = m === 7 ? fg1 : m === 8 ? fg2 : fg3; r = q[0]; g = q[1]; b = q[2]; if (cv > 0.02 && cv > GS[i] + (m === 9 ? 0.6 : 0.1)) { q = m === 8 ? sq : sc; r = q[0]; g = q[1]; b = q[2]; } else if (hp > 0.02 && hp * 0.7 > GS[i]) { r = sc[0]; g = sc[1]; b = sc[2]; } }
      else if (m === 6) { r = pth[0]; g = pth[1]; b = pth[2]; if (cv > 0.02 && cv > GS[i] * 0.7 + 0.2) { r = sq[0]; g = sq[1]; b = sq[2]; } }
      else { z = GX[i]; q = z > 0.56 ? Q[14] : z > 0.36 ? k.md : Q[15]; r = q[0]; g = q[1]; b = q[2]; z = WB[GU[i]] * 0.8; if (z > 0.02) { r += (hi[0] - r) * z; g += (hi[1] - g) * z; b += (hi[2] - b) * z; }
        if (S.wet9 > 0.1 && y > 46 && GW[i] < 0.12 + 0.2 * S.wet9) { r += (pud[0] - r) * 0.8; g += (pud[1] - g) * 0.8; b += (pud[2] - b) * 0.8; }
        if (cv > 0.02 && cv * 1.25 > GS[i] + 0.08) { q = GX[i] < 0.3 ? sq : sc; r = q[0]; g = q[1]; b = q[2]; } else if (hp > 0.02 && hp * 0.85 > GS[i]) { r = sc[0]; g = sc[1]; b = sc[2]; } }
      if (a > 0) { r += (hz[0] - r) * a; g += (hz[1] - g) * a; b += (hz[2] - b) * a; }
      fb[j] = r; fb[j + 1] = g; fb[j + 2] = b; } }
}
/* the river: calm bands that travel down to us; it rises over its banks, rims itself with ice, carries the light of the sun or moon */
function river(k, S, Q) {
  var x, y, i, j, z, s, q, r, g, b, lv, dp, c, w, u, lt = mix(Q[16], Q[2], 0.55), dk = mix(Q[16], Q[17], 0.42), bk0 = mix(Q[15], Q[17], 0.45), pth = Math.max(k.k1, k.k2 * 0.9), pc = k.k1 > k.k2 ? k.gold : C('#dce8ff'), ice = S.cov, fw = S.fw, t = S.fl9, fm = mix(Q[2], '#ffffff', 0.35 + 0.2 * k.dw);
  for (y = 37; y < H; y++) { lv = fw * (0.6 + (y - 37) * 0.8); c = rv(y + 0.5, 1); w = rv(y + 0.5, 2) + lv; dp = 60 / (y - 30); for (x = Math.max(0, Math.floor(c - w - 2)); x < Math.min(W, c + w + 2); x++) { i = y * W + x; if (GT[i] === 4) continue; z = GR[i] + (GW[i] - 0.5) * 2 * fw; j = i * 3; if (z >= lv) { if (z < lv + 1 && y > 44) { fb[j] += (bk0[0] - fb[j]) * 0.6; fb[j + 1] += (bk0[1] - fb[j + 1]) * 0.6; fb[j + 2] += (bk0[2] - fb[j + 2]) * 0.6; } continue; }
      u = (x + 0.5 - c) / w; s = n2(u * 2.2 + 9, dp * 3.4 + t) + 0.12 * Math.sin(dp * 9 + t * 3 + u * 3); r = Q[16][0]; g = Q[16][1]; b = Q[16][2]; q = s > 0.62 ? lt : s < 0.34 ? dk : null; if (q) { s = s > 0.62 ? Math.min(0.8, (s - 0.62) * 6) : Math.min(0.7, (0.34 - s) * 5); r += (q[0] - r) * s; g += (q[1] - g) * s; b += (q[2] - b) * s; }
      if (fw > 0.4) { s = n2(u * 5 + 3, dp * 4.6 + t * 1.5); if (s > 0.72) { s = (fw - 0.4) * 1.3; r += (fm[0] - r) * s; g += (fm[1] - g) * s; b += (fm[2] - b) * s; } }
      if (pth > 0.03) { s = Math.abs(x - SUNX - (y - 48) * 0.1); if (s < 9 + (y - 44) * 0.2) { s = n2(x * 0.12, y * 0.9 - t * 0.8) > 0.4 + s * 0.022 ? pth * 0.75 : 0; r += (pc[0] - r) * s; g += (pc[1] - g) * s; b += (pc[2] - b) * s; } }
      if (ice > 0.1 && z > lv - ice * (0.8 + (y - 37) * 0.1) - GW[i] * ice * 2) { q = z > lv - 1.2 ? k.sc : k.sq; r = q[0]; g = q[1]; b = q[2]; }
      fb[j] = r; fb[j + 1] = g; fb[j + 2] = b; } }
}
/* the light of the low sun or of the moon comes up the valley: the mill hill catches it, the village slope lies in shade, the meadow has a long bright lane */
function evelight(k, S, Q) {
  var a = k.k1 * 0.62, b = k.k2 * 0.36, g = a > b ? k.gold : C('#b8d0ff'), d = Q[17], x, y, i, j, m, v, al = Math.max(a, b), f = S.sfr.flash * 0.4 + S.lfl * 0.3; if (f > al) { al = f; g = k.gq; } if (al < 0.02) return;
  for (y = 28; y < H; y++) for (x = 0, i = y * W; x < W; x++, i++) { m = GT[i]; if (m < 2) continue; if (m === 2) { v = 0.5 * Math.exp(-Math.pow((x - SUNX) / 12, 2)); } else if (m === 4) v = (GP[i] === 0 || GP[i] === 3 ? 0.85 : 0.35) * (1.15 - (y - 30) * 0.02); else if (m === 3) v = (GP[i] === 3 ? 0.3 : -0.5) + (x > 34 ? (x - 34) * 0.02 : 0); else v = 0.7 - Math.abs(x - SUNX - (y - 37) * 0.6) * 0.02;
    j = i * 3; if (v > 0) { v = Math.min(0.9, v) * al; fb[j] += (g[0] - fb[j]) * v; fb[j + 1] += (g[1] - fb[j + 1]) * v; fb[j + 2] += (g[2] - fb[j + 2]) * v; } else { v = -v * al; fb[j] += (d[0] - fb[j]) * v; fb[j + 1] += (d[1] - fb[j + 1]) * v; fb[j + 2] += (d[2] - fb[j + 2]) * v; } }
}
/* rain that the terraces cannot hold falls from wall to wall in thin broken runs */
function spills(k, S, Q) { var v = clamp(S.fw * 1.6 - 0.55, 0, 1), i, q, c = mix(Q[2], '#ffffff', 0.45 + 0.2 * k.dw); if (v < 0.03) return; for (i = 0; i < SPILL.length; i++) { q = SPILL[i]; if ((k.t * 2.2 - q[1] * 0.23 + q[2] * 0.37 + 90) % 1 < 0.72) { px(q[0], q[1], c, v * 0.9); px(q[0] + 1, q[1], c, v * 0.5); px(q[0], q[1] + 1, c, v * 0.45); } } }

/* ---------- village, bridge, mill, barn, trees ---------- */
function snowed(k, S, x0, x1, y, n, sd) { var x, d; for (x = x0; x <= x1; x++) { d = S.cov * 1.25 - 0.25 * hsh(x * 1.3 + sd) - n * 0.13; if (S.hp > 0.05 && d <= 0) d = S.hp * 0.8 - hsh((x + y >> 1) * 2.1 + sd + (y >> 1) * 5); if (d > 0) px(x, y, d < 0.16 || x1 - x0 < 14 && x > x0 + (x1 - x0) * 0.66 ? k.sq : k.sc); } }
/* x, foot, width, wall height, roof height, windows, number: back to front */
var HS = [[27, 30, 9, 5, 3, 2, 1], [1, 35, 9, 7, 3, 2, 2], [20, 37, 9, 6, 4, 2, 4], [34, 40, 9, 6, 3, 2, 5], [6, 44, 11, 7, 4, 3, 6], [44, 46, 7, 5, 3, 1, 7]];
function hue(k, Q, c) { var z = nq(k, c); return k.vd > 0.01 ? mix(z, Q[17], k.vd) : z; }
function lit(S, n) { return clamp((S.win * 1.6 - hsh(n * 3.7) * 0.6) * 3, 0, 1); }
function house(k, S, Q, h, K) {
  var x = h[0], y = h[1], w = h[2], a = h[3], r = h[4], i, n = h[5], sd = h[6], q, sh = Math.max(2, w * 0.3 | 0), t, W0 = K.w1, W1 = K.w2;
  rect(x, y - a, w, a, W0); rect(x + w - sh, y - a, sh, a, W1); hl(x, y - a, w, W1); hl(x, y, w, K.ft);
  for (i = 0; i < r; i++) { t = r - 1 - i; hl(x - 1 + t, y - a - 1 - t, w + 2 - t * 2, i === 0 ? K.t1 : i === r - 1 ? K.t3 : K.t2); px(x - 1 + t, y - a - 1 - t, K.t1); snowed(k, S, x - 1 + t, x + w - t, y - a - 1 - t, t < r - 1 ? 0.7 : 0, sd + i); }
  if (k.k1 > 0.04 || k.k2 > 0.04) { q = k.k1 > k.k2 ? k.gold : C('#c4d8ff'); vl(x + w - 1, y - a + 1, a - 1, q, Math.max(k.k1 * 0.75, k.k2 * 0.4)); }
  for (i = 0; i < n; i++) { q = lit(S, sd + i * 5); q = q > 0 ? mix(K.gl, K.wm, q) : K.gl; rect(x + 1 + i * 3 + (n < 2 ? 1 : 0), y - a + 2, w > 8 && n < 3 ? 2 : 2, 2, q); if (q !== K.gl && k.dw < 1) gl9(k, x + 2 + i * 3, y - a + 3, 7, '#ffac4c', 0.3 * lit(S, sd + i * 5) * (1 - k.dw)); }
  if (sd === 1 || sd === 6 || sd === 5) { i = sd === 6 ? x + 8 : x + 6; rect(i, y - a - r - 1, 2, 3, W1); px(i, y - a - r - 1, W0); snowed(k, S, i, i + 1, y - a - r - 2, 0, 3); }
}
function village(k, S, Q) {
  var K = { w1: mix(hue(k, Q, '#fffaf0'), hue(k, Q, '#f4d8b8'), S.cov * 0.85), w2: mix(hue(k, Q, '#ccd0e8'), hue(k, Q, '#b8a0b4'), S.cov * 0.85), t1: hue(k, Q, '#ff8c64'), t2: hue(k, Q, '#e85c48'), t3: hue(k, Q, '#b44450'), gl: hue(k, Q, '#6478ac'), wm: C('#ffd868'), ft: mix(Q[11], Q[17], 0.4) }, y, i, q, l;
  cypress(k, S, 41, 39, 8); house(k, S, Q, HS[0], K); house(k, S, Q, HS[1], K);
  /* the bell tower */
  rect(13, 21, 6, 17, K.w1); rect(17, 21, 2, 17, K.w2); hl(12, 26, 8, K.w2); hl(12, 21, 8, K.w2); if (k.k1 > 0.03) vl(18, 22, 16, k.gold, k.k1 * 0.75); if (k.k2 > 0.03) vl(18, 22, 16, '#c4d8ff', k.k2 * 0.4); l = lit(S, 9); rect(15, 23, 2, 3, mix(K.gl, K.wm, l)); if (l > 0.02 && k.dw < 1) gl9(k, 16, 24, 9, '#ffac4c', 0.4 * l * (1 - k.dw)); rect(15, 30, 2, 2, mix(K.gl, K.wm, lit(S, 14)));
  for (i = 0; i < 6; i++) { hl(12 + (i * 0.7 | 0), 20 - i, 8 - 2 * (i * 0.7 | 0), i === 0 ? K.t3 : K.t2); px(12 + (i * 0.7 | 0), 20 - i, K.t1); px(13 + (i * 0.7 | 0), 20 - i, K.t1); snowed(k, S, 12 + (i * 0.7 | 0), 19 - (i * 0.7 | 0), 20 - i, i < 2 ? 2 : 0, i); }
  for (i = 2; i < 6; i++) house(k, S, Q, HS[i], K);
  cypress(k, S, 32, 46, 9); cypress(k, S, 2, 46, 8);
  /* stone bridge of two arches */
  q = hue(k, Q, '#f0dcc8'); l = hue(k, Q, '#b8a4b0'); for (i = 0; i < 15; i++) { y = 42 - Math.round(Math.sin((i + 0.5) / 15 * PI) * 1.6); vl(61 + i, y, 4, l); px(61 + i, y, q); px(61 + i, y + 1, q); if (S.cov > 0.4) px(61 + i, y, k.sc); } i = S.fw > 0.5 ? 1 : 0; q = mix(Q[16], Q[17], 0.35); rect(64, 43, 3, 3 - i, q); rect(69, 43, 3, 3 - i, q); px(64, 43, l); px(71, 43, l);
}
function cypress(k, S, x, y, n) { var j, u, e = WL[windex(x, y - n)] * 1.6, g1 = k.g1, g2 = k.g2, g3 = k.g3, X, w; for (j = 0; j < n; j++) { u = j / n; X = x + Math.round(e * u * u + 0.1); w = j === n - 1 ? 1 : j > n * 0.7 || j === 0 ? 2 : 3; hl(X - (w > 2 ? 1 : 0), y - j, w, g2); px(X - (w > 2 ? 1 : 0), y - j, g1); if (w > 2) px(X + 1, y - j, g3); if (S.cov > 0.35 && (j % 3 === 1 || j === n - 1)) hl(X - (w > 2 ? 1 : 0), y - j, w > 2 ? 2 : 1, k.sc); } }
/* six straight arms: a dark spar with a strip of light sail along it */
var MX = 115, MY = 18;
function mill(k, S, Q) {
  var y, i, w, x, d, a, r = 8.4, p, c = hue(k, Q, '#fffaf0'), s = hue(k, Q, '#c8cce4'), s2 = hue(k, Q, '#a0a4cc'), t1 = hue(k, Q, '#f07858'), t2 = hue(k, Q, '#c04c50'), sp0 = mix(hue(k, Q, '#84586c'), Q[17], 0.1), sl = mix(hue(k, Q, '#fff0d4'), '#ffffff', 0.1), l = lit(S, 21), wm = C('#ffd868'), gl = hue(k, Q, '#6478ac');
  for (y = 18; y < 34; y++) { w = 6 + ((y - 18) * 0.26 | 0); x = MX - (w >> 1); hl(x, y, w, c); hl(x + w - 2, y, 2, s); px(x + w - 1, y, s2); if (k.k1 > 0.03) px(x, y, k.gold, k.k1); if (k.k2 > 0.03) px(x, y, '#d4e4ff', k.k2 * 0.5); } for (i = 0; i < 4; i++) { hl(MX - 4 + i, 17 - i, 8 - i * 2, i ? t1 : t2); snowed(k, S, MX - 4 + i, MX + 3 - i, 17 - i, i ? 0 : 1, i + 40); }
  rect(114, 30, 3, 4, hue(k, Q, '#8c5c5c')); rect(114, 26, 2, 2, l > 0 ? mix(gl, wm, l) : gl); if (l > 0.02 && k.dw < 1) gl9(k, 115, 27, 9, '#ffac4c', 0.4 * l * (1 - k.dw)); if (S.cov > 0.3) hl(110, 34, 11, k.sc);
  for (y = -9; y <= 9; y++) for (x = -9; x <= 9; x++) { d = Math.sqrt(x * x + y * y); if (d > r) continue; if (d < 1.3) { px(MX + x, MY + y, t2); continue; } a = (Math.atan2(y, x) - S.wr) / TAU * 6; a -= Math.round(a); p = Math.sin(a * TAU / 6) * d; if (p > -0.62 && p < 0.62) px(MX + x, MY + y, sp0); else if (d > 2.6 && p >= 0.62 && p < 2.1) px(MX + x, MY + y, S.cov > 0.6 && d > 5 ? k.sc : sl); }
}
/* the barn: an open front between posts, the track runs into it. back = inside, front = roof and posts */
/* oak, dark: a cask that stands and a cask that lies in its cradle; a = row or column widths */
var CSK = [6, 7, 8, 8, 8, 8, 8, 8, 7, 6];
function casks(k, S, Q) {
  var l = S.blamp, m = function (a) { return mix(hue(k, Q, a), '#ffa050', 0.16 * l); }, o1 = m('#b47850'), o2 = m('#8c5440'), o3 = m('#643c3c'), ir = m('#30283c'), i, w, x, n;
  for (i = 0; i < 10; i++) { w = CSK[i]; x = 104 - (w >> 1); hl(x, 49 + i, w, o2); hl(x + 1, 49 + i, 2, o1); px(x + 4, 49 + i, o3); px(x + w - 1, 49 + i, o3); if (i === 2 || i === 7) hl(x, 49 + i, w, ir); } hl(102, 49, 4, o3);
  for (i = 0; i < 11; i++) { n = i === 0 || i === 10 ? 5 : i < 3 || i > 7 ? 7 : 9; x = 109 + i; w = 54 - (n >> 1); vl(x, w, n, o2); vl(x, w + 1, 2, o1); px(x, 54, o3); vl(x, w + n - 2, 2, o3); if (i === 2 || i === 8) vl(x, w, n, ir); } rect(114, 51, 1, 1, ir); hl(108, 58, 3, o3); hl(118, 58, 3, o3);
}
/* the barn: a deep dark room behind a wide door that is slid to the right; a beam, and hay in the loft above it. back = inside, front = roof, posts, door */
function barnback(k, S, Q) {
  var i, a = mix(hue(k, Q, '#140c24'), Q[17], 0.06), b = mix(hue(k, Q, '#281c38'), Q[17], 0.06), be = hue(k, Q, '#8c5c54'), h1 = hue(k, Q, '#c8a458'), h2 = hue(k, Q, '#94744c'), l = S.blamp; rect(96, 42, 26, 18, a); for (i = 0; i < 5; i++) vl(99 + i * 5, 48, 11, b);
  for (i = 97; i < 121; i++) { var n = Math.round(1.6 + 1.5 * Math.sin(i * 0.33 + 1) + hsh(i * 1.7)); if (n > 3) n = 3; for (var y = 0; y < n; y++) px(i, 46 - y, (i * 3 + y * 5) % 7 < 3 ? h2 : h1); } hl(97, 47, 24, be); px(103, 48, be); px(115, 48, be); hl(96, 59, 26, hue(k, Q, '#8c6c70'));
  casks(k, S, Q); if (l > 0.02) for (i = 0; i < 12; i++) hl(97, 48 + i, 16 - (i >> 1), '#ffa860', 0.12 * l);
}
function barnfront(k, S, Q) {
  var i, w1 = hue(k, Q, '#f0a878'), w2 = hue(k, Q, '#b87468'), r1 = hue(k, Q, '#8cb0d0'), r2 = hue(k, Q, '#6484b4'), r3 = hue(k, Q, '#4c6498'), l = S.blamp;
  rect(94, 42, 3, 18, w1); vl(96, 42, 18, w2); 
  /* the door leaf, planks and a slanting brace */
  rect(121, 43, 7, 17, w1); for (i = 0; i < 17; i++) { px(123, 43 + i, w2); px(126, 43 + i, w2); px(121 + Math.round(i * 0.38), 43 + i, w2); } hl(121, 44, 7, w2); hl(121, 58, 7, w2); vl(121, 43, 17, w2); hl(94, 42, 34, w2);
  for (i = 0; i < 6; i++) { hl(96 - (i * 0.6 | 0), 36 + i, 28 + 2 * (i * 0.6 | 0), i === 0 ? r1 : i === 5 ? r3 : i % 2 ? r2 : mix(r2, r1, 0.45)); snowed(k, S, 96 - (i * 0.6 | 0), 123 + (i * 0.6 | 0), 36 + i, i * 0.35, i + 60); }
  if (k.k1 > 0.03) { hl(96, 36, 28, k.gold, k.k1); vl(94, 43, 17, k.gold, k.k1 * 0.7); } if (k.k2 > 0.03) hl(96, 36, 28, '#c4d8ff', k.k2 * 0.5);
  /* a lantern hangs from the lintel beside the post */
  px(98, 43, w2); rect(98, 44, 2, 2, l > 0.02 ? mix(hue(k, Q, '#7c84a0'), '#ffe08c', l) : hue(k, Q, '#7c84a0')); if (l > 0.02) gl9(k, 99, 47, 11, '#ffac4c', 0.5 * l);
  /* icicles, drips from the eave */
  if (S.ice > 0.1) for (i = 0; i < 9; i++) vl(95 + i * 3.3, 42, Math.round((1 + 3 * hsh(i + 4)) * S.ice), k.sc); i = Math.max(S.wet9, S.w[8] * 0.6); if (i > 0.1) for (var n = 0; n < 7; n++) { var u = (k.t * 1.3 + hsh(n * 3)) % 1; rect(95 + n * 4.5, 44 + u * u * 16, 1, S.w[6] > 0.4 ? 3 : 2, k.wt, i * 0.8); }
}
function track(k, S, Q) { var x, a = hue(k, Q, '#8c7484'), b = hue(k, Q, '#dcd8e4'); for (x = 69; x < 123; x++) { if (x % 4 < 2) px(x, 61, a); px(x, 60, b, S.cov > 0.6 ? 0.35 : 0.9); } }
function smoke(k, S, Q) { var i, p, x, y, h, n, q = mix(mix(Q[2], Q[5], 0.35), '#ffffff', 0.2 + 0.4 * k.dw), a, v = S.smk, wn = Math.min(1, S.wn); if (v < 0.05) return; for (n = 0; n < 2; n++) for (i = 0; i < 11; i++) { p = (k.t * 0.05 + i / 11 + n * 0.4) % 1; y = (n ? 32 : 21) - p * 12 * (1 - wn * 0.7); x = (n ? 15 : 34) + Math.sin(p * 6 + i) * 1.2 + p * p * (4 + wn * 26) + p * wn * 8; a = v * 0.42 * (1 - p) * Math.min(1, p * 6); h = p < 0.3 ? 2 : 3; hl(Math.round(x), Math.round(y), h, q, a); hl(Math.round(x) + 1, Math.round(y) - 1, h, q, a); } }

/* ---------- balloons ---------- */
var ASN = (function () { var a = new Float32Array(257), i; for (i = 0; i <= 256; i++) a[i] = Math.asin(i / 128 - 1); return a; })();
var WARM = [C('#ff8040'), C('#ffeaa0'), C('#ffc040'), C('#ff9038'), C('#7ce0c0'), C('#fff0c0'), C('#78a0ff'), C('#ffe8d0'), C('#e080d0'), C('#ffd0a0'), C('#90d860'), C('#ffe060')];
/* two colours of each: red white, gold orange, teal white, blue cream, plum rose, green yellow */
var BCO = ['#f03c38', '#fff6e4', '#ffc028', '#f07c1c', '#20a8a0', '#fff4e0', '#4860d8', '#ffeccc', '#a848a8', '#ffb4a0', '#4cb050', '#ffdc48'].map(C);
function tones(k, S, Q, n) { var c = nq(k, BCO[n]), d = Q[17], g = k.k1 > 0.05 ? k.gold : C('#ffffff'), a = k.vd * 0.6 + S.wet9 * 0.12, w = n & 1; if (a > 0.01) c = mix(c, d, a); return [mix(c, d, w ? 0.6 : 0.62), mix(c, d, w ? 0.42 : 0.42), mix(c, d, w ? 0.24 : 0.2), mix(c, d, 0.07), mix(c, g, 0.12 + 0.12 * k.k1), mix(c, g, w ? 0.6 : 0.3)]; }
/* one envelope: x, y of its mouth, radius, how full, lean of the crown, pattern, turn, glow. X: mask (only over open sky), snow on the crown, shade, whether the low cloud hides its crown */
function envelope(k, S, cx, my, R, inf, lean, pat, rot, glow, X) {
  var ful = inf > 0.999, i1 = 1 - inf, hh = R * 2.5 * lerp(0.23, 1, Math.pow(inf, 0.9)), b = ful ? 1 : smooth01(inf, 0.08, 0.6), wm = R * (ful ? 1 : lerp(0.72, 1, smooth01(inf, 0, 0.3)) + 0.17 * Math.sin(PI * inf)), y0 = Math.max(0, Math.round(my - hh)), y1 = Math.min(63, Math.round(my)), y, x, s, w, c, u, th, t, q, z, j, A = k.BT[pat * 2], B = k.BT[pat * 2 + 1], WA = WARM[pat * 2], WBB = WARM[pat * 2 + 1], ny, g, f, lx = k.lx, ly = k.ly, T, big = R > 9, N = big ? 2.25 : 1.6, sh = X.sh || 0, d = k.shq, kb = S.kb, cap = X.snow || 0, wt = S.wet9, cl = X.cloud || 0, a, wob = k.t * 1.7, sel;
  for (y = y0; y <= y1; y++) { s = clamp((my - y) / hh, 0, 1); if (s > 0.6) { t = (s - 0.6) / 0.4; w = Math.sqrt(Math.max(0, 1 - t * t * 0.97)); ny = t; } else { t = s / 0.6; w = 0.2 + 0.8 * Math.sin(PI / 2 * Math.pow(t, 0.85)); ny = -0.45 * (1 - t); }
    if (b < 1) w = lerp(Math.sqrt(Math.max(0.04, 1 - s * s * 0.97)), w, b); w *= wm; c = cx + lean * Math.pow(s, 1.5); if (!ful) c += i1 * inf * (12 * s * s + 1.6 * Math.sin(wob * 0.7 + s * 5)) ; if (X.flut) c += X.flut * Math.sin(wob * 3.2 - s * 5) * s;
    for (x = Math.ceil(c - w - 0.5); x < c + w - 0.5; x++) { if (x < 0 || x > 127) continue; j = y * W + x; if (X.mask && GT[j] > 1) continue; u = (x + 0.5 - c) / w; if (u < -1 || u > 1) continue; th = ASN[(u + 1) * 128 | 0]; if (!ful) th += i1 * 0.32 * Math.sin(s * 6 + 1);
      if (pat === 0) sel = Math.floor((th + rot) * N + 40) & 1; else if (pat === 1) { z = (th + rot) * 1.6; z -= Math.floor(z); sel = Math.floor(s * 5 + (z < 0.5 ? z : 1 - z) * 1.6) & 1; } else if (pat === 2) sel = Math.floor((th + rot) * 0.7 + s * 2.4 + 20) & 1; else if (pat === 3) sel = s > 0.5 && s < 0.74 ? 1 : 0; else if (pat === 4) sel = s > 0.68 || Math.floor((th + rot) * 1.4 + 40) & 1; else { z = (th + rot) * 1.5; z -= Math.floor(z); z = s + (z < 0.5 ? z : 1 - z) * 0.16; sel = z > 0.52 && z < 0.72 || z > 0.95 ? 1 : 0; }
      t = 0.5 + 0.44 * (u * lx - ny * ly) + (big ? 0 : 0.06); if (!ful) t += i1 * 0.34 * Math.sin(th * 6 + s * 7 + 1.3) ; if (wt > 0.1 && big) { z = Math.sin(th * 9 + 2); if (z > 0.86) t += 0.24 * wt; } if (sh > 0) t -= sh * 0.3; T = t < 0.12 ? 0 : t < 0.3 ? 1 : t < 0.5 ? 2 : t < 0.7 ? 3 : t < 0.88 ? 4 : 5; q = (sel ? B : A)[T]; f = q[0]; g = q[1]; a = q[2];
      if (cap > 0.02 && big) { z = 1 - cap * (0.6 + 0.1 * Math.sin(th * 5 + 1) + 0.07 * Math.sin(th * 11)); if (b > 0.5 ? ny > z : s > 1 - cap * 0.4) { q = t < 0.42 || b > 0.5 && ny < z + 0.09 ? k.sq : k.sc; f = q[0]; g = q[1]; a = q[2]; } } else if (cap > 0.3 && ny > 0.55) { f = k.sc[0]; g = k.sc[1]; a = k.sc[2]; }
      if (glow > 0.01) { z = glow * (1.1 - s * 0.6) * (1 - Math.abs(u) * 0.35); if (z > 0.92) z = 0.92; q = sel ? WBB : WA; f += (q[0] - f) * z; g += (q[1] - g) * z; a += (q[2] - a) * z; }
      if (cl > 0.02) { z = cl * clamp((12 + 1.6 * Math.sin(x * 0.11 + k.t * 0.16) + 0.8 * Math.sin(x * 0.37 - k.t * 0.2) - y) / 6, 0, 0.97); if (z > 0) { z = Math.floor(z * 4 + 0.5) / 4; q = j * 3; f += (kb[q] - f) * z; g += (kb[q + 1] - g) * z; a += (kb[q + 2] - a) * z; } }
      q = j * 3; fb[q] = f; fb[q + 1] = g; fb[q + 2] = a; } }
  return my - hh;
}
/* the small ones drift with the wind over the far valley; they come up from behind the near ridge and go down behind it */
/* three drift one behind the other over the village side and go down behind the ridge before they come near the great one; the blue one drifts beyond the mill. start, height, radius, bob, pattern */
var SB = [[43, 15.5, 5.4, 0, 1], [21, 11, 4.3, 2.1, 2], [20, 12, 4.6, 4, 3], [65, 17, 3.3, 5.2, 4]];
var FLY = [[1, 1, 1, 1], [1, 1, 1, 0], [0, 0, 0, 0], [1, 0, 1, 0], [1, 1, 0, 1], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 1, 0, 1], [0, 0, 0, 0], [0, 0, 0, 0]];
var EX = { mask: true, snow: 0.01, sh: 0.01, cloud: 0.01, flut: 0 };
function small(k, S, x, y, R, pat, rot, n, mask) { var g = S.nite * (0.55 + 0.6 * S.gb[n]), m = y + R * 1.5, bx = Math.round(x), by = Math.round(m) + 1, q = k.bsk, i; if (k.dw >= 1) g = 0; EX.mask = mask; EX.snow = S.cov; EX.sh = 0.01; EX.cloud = S.w[3]; if (R > 7) envelope(k, S, x, m, R, 1, 0, pat, rot, g, EX); else envelope(k, S, x, m, R, 1, 0, pat, rot, g, EX); for (i = 0; i < (R > 4 ? 2 : 1); i++) if (by + 1 + i < 64 && (!mask || GT[(by + 1 + i) * W + bx] < 2)) hl(bx - 1, by + 1 + i, R > 5 ? 3 : 2, q); if (g > 0.05) gl9(k, bx, Math.round(y), Math.round(R * 2.6), '#ffb050', 0.3 * g * clamp((36 - y) / 6, 0, 1)); }
function smalls(k, S) {
  var i, b, u, x, y; for (i = 0; i < 4; i++) { b = S.sb[i]; if (b < 0.01) continue; u = b * b * (3 - 2 * b); x = (SB[i][0] + S.dr) % (i === 2 ? 75 : 66); if (i === 2) { if (x > 36) continue; u *= smooth01(x, 0, 7); x += 104; } else { if (x > 60.5) continue; u *= 1 - smooth01(x, 53, 60.5); x -= 8; } y = lerp(47, SB[i][1] + 1.6 * Math.sin(k.t * 0.21 + SB[i][3]) + S.w[3] * 2, u); small(k, S, x, y, SB[i][2], SB[i][4], k.t * 0.05 + i, i + 1, true); }
  /* the green one now and then climbs from behind the mill hill and is carried off to the right */
  if (S.rz < 30) { u = S.rz / 30; small(k, S, 108 + u * u * 18, 46 - 68 * u * (0.6 + 0.4 * u), 7.4, 5, k.t * 0.06, 5, true); }
}
function lineto(x0, y0, x1, y1, q, a) { var n = Math.max(1, Math.ceil(Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0)))), i; for (i = 0; i <= n; i++) px(Math.round(lerp(x0, x1, i / n)), Math.round(lerp(y0, y1, i / n)), q, a); }
function cart(k, S, Q, x) { var a = hue(k, Q, '#c88458'), b = hue(k, Q, '#8c5458'), c = hue(k, Q, '#543c58'), i, X; x = Math.round(x); hl(x - 10, 56, 21, a); hl(x - 10, 57, 21, b); for (i = -1; i < 2; i += 2) { X = x + i * 6; hl(X - 1, 57, 3, c); hl(X - 2, 58, 5, c); hl(X - 1, 59, 3, c); px(X, 58, a); } }
function basket(k, S, Q, x, y) { var a = hue(k, Q, '#e0a060'), b = hue(k, Q, '#a86850'), c = hue(k, Q, '#7c4c50'); x = Math.round(x); y = Math.round(y); rect(x - 3, y - 4, 7, 4, a); rect(x + 1, y - 4, 3, 4, b); hl(x - 3, y - 4, 7, c); hl(x - 3, y - 2, 7, b); }
var RI = { mask: false, snow: 0.01, sh: 0.01, cloud: 0.01, flut: 0.01 };
function hero(k, S, Q) {
  var x = S.hx, al = S.alt, inf = S.inf, w = S.w, by = 56 - al, my = by - 8 + 7.5 * (1 - smooth01(inf, 0.25, 0.86)), g, q, i, u, v, y, lean, top, on = inf > 0.5 ? smooth01(inf, 0.5, 0.75) : 0, cx = PAD + (BARN - PAD) * S.roll, hz, sway;
  if (S.roll < 0.001) { track(k, S, Q); } cart(k, S, Q, cx); if (S.roll > 0) x = cx;
  basket(k, S, Q, x, by); lean = S.lean + Math.sin(k.t * 0.5) * 0.7 * inf; g = inf > 0.3 ? S.burn * on : 0;
  /* ropes to the ground: they are paid out as it lands and drawn in before it climbs */
  u = clamp(1 - al * 0.7, 0, 1); v = clamp((inf - 0.3) * 5, 0, 1); if (u > 0.02 && v > 0.02) { q = mix(hue(k, Q, '#fff0dc'), Q[17], 0.25); sway = lean * 0.5; for (i = -1; i < 2; i += 2) { top = PAD + (i < 0 ? -16 : 14); y = lerp(60, my - 7, v); lineto(lerp(top, x + i * 7 + sway, v), y, lerp(x + i * 7 + sway, top, u), lerp(y, 60, u), q, 0.85); } }
  if (inf > 0.45) { q = hue(k, Q, '#745068'); lineto(x - 3, by - 5, x - 3 + lean * 0.05, my, q, on); lineto(x + 3, by - 5, x + 3 + lean * 0.05, my, q, on); }
  RI.snow = S.cap; RI.sh = S.hsh; RI.cloud = w[3] * clamp(al / 8, 0, 1); RI.flut = (S.wn > 0.4 ? S.wn - 0.4 : 0) * 2 * on; q = S.nite * (0.64 + 0.36 * Math.max(S.burn, S.gb[0])) * on + k.dw * 0.2 * S.burn * on; if (inf < 0.02) q = S.blamp * S.roll * 0.35;
  top = envelope(k, S, x, my, 12.5, inf, lean, 0, 0.35 * Math.sin(k.t * 0.06) + 0.2, q, RI); S.top = top; S.hmy = my;
  if (g > 0.03) { q = '#ffe070'; rect(x, my + 1 - Math.round(g * 2), 1, Math.round(2 + g * 2), '#fff8d0', Math.min(1, g * 1.4)); px(x - 1, my + 1, q, g); px(x + 1, my + 1, q, g); px(x - 1, my, '#ffa040', g); px(x + 1, my, '#ffa040', g); gl9(k, x, my - 2, 11, '#ffb050', (0.3 + 0.35 * S.nite) * g); }
  if (S.nite > 0.05 && inf > 0.3) gl9(k, x + lean * 0.5, my - 17 * inf, 25, '#ff9c50', 0.28 * S.nite * (0.5 + 0.5 * Math.max(S.burn, S.gb[0])) * on * (1 - 0.6 * w[3]));
  /* icicles on the fold where it is widest, drops from the skirt */
  if (S.ice > 0.1 && inf > 0.3 && w[8] > 0.1) for (i = -4; i < 5; i++) { hz = Math.round((1.4 + 3 * hsh(i + 9)) * S.ice * w[8]); y = my - 30 * inf * 0.4 + Math.abs(i) * -0.4 + 3; vl(x + i * 2.7 + lean * 0.3 + 1.5, y, hz, k.sc); }
  i = Math.max(S.wet9, w[8] * 0.7); if (i > 0.12 && inf > 0.3) for (var n = 0; n < 8; n++) { u = (k.t * 0.8 + hsh(n * 5 + 1)) % 1; hz = (n - 3.5) * 3.3; y = my - 11 + Math.abs(hz) * -0.7 * inf; if (Math.abs(hz) < 4) y = my; if (y + u * u * 30 < 61) rect(x + hz + lean * 0.3, y + u * u * 30, 1, 2, k.wt, i); }
  tarp(k, S, Q, cx);
}
/* the cover runs out from its roller at the left end of the cart: slate blue canvas in three flat planes over the packed cloth; one corner is too short, red and white shows. Ropes across it, more of them for a storm */
var TH = [3, 5, 7, 9, 9, 10, 10, 10, 10, 10, 10, 10, 9, 9, 9, 9, 9, 8, 8, 7, 6, 5, 3];
function tarp(k, S, Q, cx) {
  var v = S.tarp, i, j, h, x, y, n = 23, a, b, c, d, q, fl = S.lash * S.wn, on, e, r1, w1, u; if (v < 0.01) return; a = mix(hue(k, Q, '#7ca4ec'), C('#8cb0e8'), 0.35 * k.dw); b = hue(k, Q, '#4868b8'); c = hue(k, Q, '#30407c'); d = mix(a, '#ffffff', 0.4); r1 = hue(k, Q, '#ff3c38'); w1 = hue(k, Q, '#fff8ec'); cx = Math.round(cx); on = Math.round(n * v);
  for (i = 0; i < on; i++) { h = TH[i] + (fl > 0.05 && i > 12 ? Math.round(Math.sin(k.t * 5 - i * 0.5) * 0.7 * fl) : 0); x = cx - 11 + i; y = 56 - h; e = i > 13 ? Math.max(1, h - Math.round((i - 12) * 0.8)) : h;
    for (j = 0; j <= h; j++) { if (j > e) q = (i + (j >> 1)) % 5 < 3 ? r1 : w1; else if (j === e && i > 13) q = c; else if (j === 0) q = d; else if (i < 6 && j > i - 2) q = a; else if (j < 4 - (i > 12 ? (i - 12) * 0.4 : 0)) q = a; else q = i > 13 || i - j > 9 ? c : b; px(x, y + j, q); } if (S.cov > 0.2 || S.hp > 0.2) px(x, y, k.sc); }
  if (v < 0.999) { x = cx - 11 + on; vl(x, 47, 9, d); vl(x + 1, 47, 9, c); return; }
  q = hue(k, Q, '#fff0c4'); for (i = 0; i < 3; i++) { if (i === 1 && S.lash < 0.02) continue; n = i === 0 ? 4 : i === 1 ? 10 : 15; h = TH[n]; for (j = 0; j <= (i === 1 ? h * S.lash : h); j++) px(cx - 11 + n + (j > 4 ? 1 : 0), 56 - h + j, q); }
  /* rain runs off its hem */
  if (S.wet9 > 0.1 && S.lash < 0.5) for (i = 0; i < 4; i++) { u = (k.t * 2 + i * 0.31) % 1; rect(cx - 10 + i * 5, 57 + u * 3, 1, 2, k.wt, S.wet9 * 0.7); }
  if (S.lash > 0.02) { u = S.lash; lineto(cx - 10, 51, cx - 10 - 9 * u, 51 + 9 * u, q); lineto(cx + 6, 50, cx + 6 + 8 * u, 50 + 10 * u, q); lineto(cx - 6, 47, cx - 6 + 9 * u, 47 + 9 * u, q, 0.8); }
}

/* ---------- birds, barrel, leaves, rain, hail, sleet, snow ---------- */
/* geese in an uneven line, far off, right to left */
var GE = [[0, 0], [6, -3], [7, 4], [13, -5], [14, 7], [20, -8], [27, -10]];
function geese(k, S) { var i, x, y, f, q, p = S.gt / 15; if (p > 1) return; q = mix(nq(k, '#4c4c78'), k.Qq[17], 0.2); for (i = 0; i < 7; i++) { x = Math.round(134 - p * 176 + GE[i][0]); y = Math.round(19 + GE[i][1] - p * 5 + Math.sin(p * 9) * 1.5); if (x < -3 || x > 130) continue; f = Math.sin(k.t * 9 + i * 1.7); hl(x - 1, y, 3, q); if (f > 0.3) px(x, y - 1, q); else if (f < -0.3) px(x, y + 1, q); } }
/* a wine barrel the flood has taken */
function barrel(k, S, Q) { var v = S.w[6]; if (v < 0.3 && S.br > 16) return; if (S.br > 16) return; var p = S.br / 16, y = 41 + p * p * 28, x = rv(y, 1) + 2 * Math.sin(p * 11), r = 1.4 + p * 3.4, a = hue(k, Q, '#d89058'), b = hue(k, Q, '#8c5450'), c = hue(k, Q, '#e8dcd0'), i, h = Math.round(r); y += Math.sin(k.t * 3) * 0.5; if (p < 0.12) return; var n = Math.max(2, Math.round(r * 2.4)); x = Math.round(x - n / 2); y = Math.round(y); for (i = 0; i < n; i++) { p = h > 2 && (i === 0 || i === n - 1) ? 1 : 0; vl(x + i, y - h + 1 + p, h - p, n > 5 && (i === 2 || i === n - 3) ? hue(k, Q, '#3c3044') : b); if (n < 6 || i !== 2 && i !== n - 3) px(x + i, y - h + 1 + p, a); } x += n / 2; hl(x - r * 1.5, y + 1, r * 3, c, 0.6); }
function leaves(k, S, Q) {
  var L = S.pt, i, q, w = S.w, r = 9 * w[2] + 10 * w[11] + 0.3 * w[3], wn = S.wn, y, CC = [k.lf1, k.lf2, Q[9]]; if (Math.random() < r * k.dt && L.length < 60) L.push(Math.random() < 0.5 ? [-3, 14 + Math.random() * 44, Math.random() * 6, Math.random() * 3 | 0, Math.random()] : [Math.random() * 90, 36 + Math.random() * 20, Math.random() * 6, Math.random() * 3 | 0, Math.random()]);
  for (i = L.length - 1; i >= 0; i--) { q = L[i]; q[0] += k.dt * (3 + wn * 40) * (0.7 + q[4] * 0.5); q[1] += k.dt * (6 - Math.min(7, wn * 9) + Math.sin(k.t * 2 + q[2]) * 4 + wn * 6 * Math.sin(k.t * 1.3 + q[2])); if (q[0] > 130 || q[1] > 65) { L.splice(i, 1); continue; } y = Math.sin(k.t * 5 + q[2]) > 0; rect(q[0], q[1], y ? 2 : 1, y ? 1 : 2, CC[q[3]]); }
}
function land(S, x) { var r = Math.random(), d = (x - S.hx) / 12.5; if (Math.abs(d) < 0.9 && r < 0.6 && S.inf > 0.3 && S.alt < 1) return [S.top + 12 * (1 - Math.sqrt(1 - d * d)), 1]; if (x > 95 && x < 123 && r < 0.6) return [36.5 + Math.random(), 1]; if (x < 40 && r < 0.3) return [30 + Math.random() * 6, 1]; return [38 + Math.pow(Math.random(), 0.7) * 27, 0]; }
var RATE = [0.13, 0.03, 0.12, 0.22, 0.3, 0.62], VEL = [64, 108, 74, 50, 6.5, 96], LN = [4, 9, 0, 0, 0, 6];
function pick(S, q, warm) { var r = Math.random(), z = 0, m, L, X, I = S.I; q.k = -1; for (m = 0; m < 6; m++) { z += I[m]; if (r < z) { q.k = m; break; } } q.w = Math.random() * 0.9; if (q.k < 0) return; q.y = warm ? Math.random() * 60 : -2 - Math.random() * 26; q.s = RATE[q.k]; X = Math.random() * 128; L = land(S, X); q.l = L[0]; q.g = L[1]; q.x = X - q.s * (q.l - q.y); q.b = 0; q.h = Math.random() * 6; q.v = VEL[q.k] * (0.85 + Math.random() * 0.3) * (q.k === 4 ? 0.8 + q.f * 0.3 : 1); if (q.y > q.l) q.y = q.l - 1; }
function fall(k, S) {
  var I = S.I, i, q, n = 190, x, y, j, A = S.dp, to = S.Io, sum = 0, f, L; for (i = 0; i < 6; i++) to[i] = 0; if (S.ct > 2.6) { if (S.on === 5) to[0] = 0.3; if (S.on === 6) to[1] = 0.72; if (S.on === 7) to[2] = 0.22; if (S.on === 8) to[3] = 0.32; if (S.on === 9) to[4] = 0.46; if (S.on === 11) to[5] = 0.5; }
  for (i = 0; i < 6; i++) { I[i] = to[i] > I[i] ? Math.min(to[i], I[i] + k.dt * (0.012 + I[i] * 0.45)) : Math.max(to[i], I[i] - k.dt * (0.02 + I[i] * 0.4)); sum += I[i]; }
  if (!A) { A = S.dp = []; for (i = 0; i < n; i++) A.push({ k: -1, w: 0.01, f: i % 3 ? 1 : 0.7, x: 0.5, y: 0.5, s: 0.5, l: 0.5, g: 0, b: 0, h: 0.5, v: 0.5, vy: 0.5 }); S.sp = []; if (S.ct > 90) { for (i = 0; i < 6; i++) I[i] = to[i]; for (i = 0; i < n; i++) pick(S, A[i], 1); } }
  if (sum < 0.002) { for (i = 0; i < n; i++) if (A[i].k >= 0) break; if (i === n && !S.sp.length) return; }
  var c1 = nq(k, '#f4faff'), c2 = nq(k, '#bcccf0'), cs = k.wt; if (k.dw < 1) c1 = mix(c1, '#c4d8f8', 0.5 * (1 - k.dw));
  for (i = 0; i < n; i++) { q = A[i]; if (q.k < 0) { q.w -= k.dt; if (q.w < 0 && sum > 0.004) pick(S, q, 0); continue; }
    if (q.b) { q.vy += 95 * k.dt; q.y += q.vy * k.dt; q.x += q.s * k.dt; if (q.y > q.l) { q.y = q.l; q.b++; q.vy = -14; if (q.b > 4) { q.k = -1; continue; } } if (q.y > 66) { q.k = -1; continue; } rect(q.x, q.y - 1, 2, 2, cs); continue; }
    q.y += q.v * k.dt; q.x += q.v * q.s * k.dt;
    if (q.y >= q.l) { if (q.k === 2) { q.b = 1; q.vy = -18 - Math.random() * 12; q.s = Math.random() * 18 - 9; if (q.g) { q.l = 50 + Math.random() * 13; q.b = 2; } continue; } if (q.k !== 4 && S.sp.length < 46) S.sp.push([q.x, q.l, 0.001]); pick(S, q, 0); if (q.k >= 0) { L = -2 - Math.random() * 20; q.x += q.s * (L - q.y); q.y = L; } continue; }
    x = q.x; y = q.y; if (x > 94 && x < 124 && y > 37 && y < 60) continue; if (q.k === 4) { x = Math.round(x + Math.sin(k.t * 0.9 + q.h) * 1.8); y = Math.round(y); if (q.f === 1) rect(x, y, 2, 2, cs); else px(x, y, cs); continue; } if (q.k === 2) { rect(x, y, 2, 2, cs); continue; }
    if (q.k === 3) { if (i & 1) { px(x, y, cs); px(x + 1, y, cs); px(x, y + 1, c2); } else for (j = 0; j < 3; j++) px(x - j * q.s, y - j, c2, 0.9 - j * 0.2); continue; }
    L = LN[q.k] - (q.f < 1 ? 2 : 0); for (j = 0; j < L; j++) px(x - j * q.s, y - j, j < 2 && q.f === 1 ? c1 : c2, (q.f < 1 ? 0.42 : 0.74) * (1 - j / L * 0.6)); }
  for (i = S.sp.length - 1; i >= 0; i--) { q = S.sp[i]; q[2] += k.dt * 3.6; if (q[2] > 1) { S.sp.splice(i, 1); continue; } f = q[2]; px(q[0] - 1 - f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); px(q[0] + 1 + f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); }
}
function chunks(k, S) { var L = S.ck, i, q, w; for (i = L.length - 1; i >= 0; i--) { q = L[i]; q[2] += 34 * k.dt; q[1] += q[2] * k.dt; q[0] += q[5] * k.dt; q[4] += k.dt; if (q[1] > 60) { L.splice(i, 1); continue; } w = Math.max(2, Math.round(q[3] * (1 - q[4] * 0.3))); hl(q[0], q[1], w, k.sc); hl(q[0] + 1, q[1] + 1, w - 1, k.sc); hl(q[0] + 2, q[1] + 2, Math.max(1, w - 3), k.sq); if (q[4] > 0.3) { px(q[0] - 2, q[1] - 3, k.sc); px(q[0] + w + 1, q[1] - 2, k.sc); } } }

/* ---------- light, clocks, the frame ---------- */
var SUN9 = [1, 0.8, 1, 0.12, 0.15, 0, 0, 0.9, 0.04, 0.45, 0.5, 0.25], MOO9 = [1, 0.9, 1, 0.1, 0.4, 0, 0, 0.9, 0, 0.5, 0.1, 0], SUNV = [1, 0.95, 1, 0, 0.35, 0, 0, 1, 0, 0, 0.5, 0], MOOV = [1, 0.95, 1, 0, 0.8, 0, 0, 0.9, 0, 0, 0, 0];
var FWS = [0, 0, 0, 0, 0, 0.16, 0.92, 0.03, 0.08, 0, 0, 0.5], WIN = [0.1, 0.14, 0.9, 0.12, 0, 0.12, 0.1, 0.3, 0.2, 0.05, 0.03, 1], GUS = [0.4, 0.3, 1, 0.2, 0, 0.12, 0, 0.35, 0.25, 0, 0.1, 1.2], GAP = [16, 18, 9, 22, 30, 20, 30, 14, 16, 30, 26, 7], COV = [0, 0, 0, 0, 0, 0, 0, 0, 0.42, 1, 0, 0], ICE = [0, 0, 0, 0, 0, 0, 0, 0, 1, 0.5, 0, 0], SMK = [0.35, 0.3, 0.6, 0.9, 0.7, 1, 0.8, 0.5, 1, 1, 0.3, 0.5], CAP = [0, 0, 0, 0, 0, 0, 0, 0, 0.42, 1, 0, 0];
var INF = [1, 1, 1, 1, 1, 1, 0, 0, 0.56, 1, 0.76, 0], ALT = [11, 13, 0, 16, 7, 0, 0, 0, 0, 0, 0, 0], ALB = [4, 3.5, 0, 2.6, 5.5, 0, 0, 0, 0, 0, 0, 0], ROL = [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], TRP = [0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1], MIL = [0.6, 0.7, 2.5, 0.45, 0, 0.6, 0.45, 1.1, 0.8, 0.35, 0.25, 2.7];
function figures(k) { k.fl = 0.5; k.k1 = 0.5; k.k2 = 0.5; k.nW = 0.5; k.uW = 0.5; k.dw = 0.5; k.wl = 0; k.b1 = 0.5; k.b2 = 0.5; k.A1 = null; k.A2 = null; k.tc = null; k.lx = 0.5; k.ly = 0.5; k.sunv = 0.5; k.moov = 0.5; k.vd = 0.5; k.Qq = null; k.gold = null; k.sc = null; k.sq = null; k.wt = null; k.Q = null; k.md = null; k.BT = null; k.shq = null; k.g1 = null; k.g2 = null; k.g3 = null; k.lf1 = null; k.lf2 = null; k.bsk = null; k.gq = null; }
function tints(k, w) { var i, j, n, q, Q = []; for (j = 0; j < 18; j++) { q = [0.5, 0.5, 0.5]; q[0] = q[1] = q[2] = 1e-7; for (i = 0; i < 12; i++) if (w[i] > 0.002) for (n = 0; n < 3; n++) q[n] += w[i] * (PD[i][j][n] * k.dw + PU[i][j][n] * k.uW + PN[i][j][n] * k.nW); Q[j] = q; } return Q; }
function go9(S, k, n, to, r, d) { if (S.ct > d) S[n] += clamp(to - S[n], -r * k.dt, r * k.dt); }
/* the great balloon does one thing after another: it lands before it empties, it is packed before it is covered or rolled away, and the other way round */
function pilot(k, S, on, fresh) {
  var d = k.dt, t = k.t, w = S.w, ti = INF[on], ta = ALT[on] + ALB[on] * Math.sin(S.fp), tt = TRP[on], tr = ROL[on], v, r, off;
  if (on === 10) { S.let9 += d; ti = Math.max(0.36, 0.76 - S.let9 * 0.0055) + 0.012 * Math.sin(t * 0.8); } else S.let9 = Math.max(0, S.let9 - d * 9); if (on === 8) ti += 0.015 * Math.sin(t * 0.7);
  if (ALT[on]) S.fp += d * 0.17; if (fresh) { S.inf = ti; S.alt = ta; S.tarp = tt; S.roll = tr; S.lash = on === 11 ? 1 : 0; S.lift = ta > 0.1 ? 1 : 0; }
  /* under cover, on the track, filling */
  v = on === 11 && S.tarp > 0.999 ? 1 : 0; S.lash += clamp(v - S.lash, -d * 0.6, d * 0.4); v = tt && S.inf < 0.005 && S.roll < 0.001 ? 1 : 0; if (S.lash < 0.01 || v) S.tarp += clamp(v - S.tarp, -d * 0.4, d * 0.4);
  v = tr && S.inf < 0.005 && S.tarp < 0.005 ? 1 : 0; r = clamp((v - S.roll) * 9 + (v > S.roll ? 0.4 : -0.4), -1, 1); if (v === S.roll) r = 0; S.rs += clamp(r - S.rs, -d * 1.4, d * 1.4); S.roll = clamp(S.roll + S.rs * d * 0.21, 0, 1); if (v === 0 && S.roll < 0.0015) { S.roll = 0; S.rs = 0; } if (v === 1 && S.roll > 0.9985) { S.roll = 1; S.rs = 0; }
  v = ti; if (v > S.inf && (S.roll > 0 || S.tarp > 0.005)) v = S.inf; if (v < S.inf && S.alt > 0.05) v = S.inf; S.inf += clamp(v - S.inf, -d * 0.125, d * 0.125);
  /* it climbs only when quite full; speed changes gently */
  v = ta > 0.1 && S.inf > 0.995 ? ta : 0; r = clamp((v - S.alt) * 0.6, -3.4, 3); S.av += clamp(r - S.av, -d * 2.2, d * 2.2); S.alt += S.av * d; if (S.alt < 0.02) { S.alt = 0; if (S.av < 0) S.av = 0; } if (fresh) { S.av = 0; S.alt = ta; }
  off = 6 * Math.sin(S.fp * 0.53 + 0.4); S.hx = PAD + off * smooth01(S.alt, 0, 9);
  v = (0.8 + S.wn * 7 + 4.6 * clamp(WL[windex(PAD, 34)] - 0.3, 0, 1)) * Math.min(1, S.wn * 1.6) * (S.alt > 1 ? 0.3 : 1); if (S.inf < 0.7) v *= S.inf; S.lean += (v - S.lean) * (1 - Math.exp(-d * 1.6));
  S.inf = clamp(S.inf, 0, 1); if (ti === 1 && S.inf > 0.9995) S.inf = 1;
  /* burner: longer when it is filling or climbing, short breaths while it rides or stands */
  S.bt9 += d; r = S.inf < 0.97 && ti > S.inf + 0.05 && S.roll === 0 && S.tarp < 0.01 ? 1 : ALT[on] ? (S.av > 0.35 || S.bt9 % 7 < 1.7 ? 1 : 0) : ti === 1 ? (S.bt9 % 9 < 1.6 ? 1 : 0) : 0; if (S.inf < 0.3) r = 0; S.burn += clamp(r - S.burn, -d * 1.6, d * 2.6);
  /* the snow on its crown slides off now and then */
  go9(S, k, 'cap', CAP[on], S.cap < CAP[on] ? 0.07 : 0.13, on > 7 && on < 10 ? 4 : 1); if (on === 9 && S.cap > 0.97) { S.cw -= d; if (S.cw < 0) { S.cw = 26; S.cap = 0.45; S.ck.push([S.hx + 5, S.top + 3, 2.01, 8.01, 0.01, 5.01]); } }
  /* night: all the balloons light up one after another */
  S.gs += d; if (S.gs > 34) S.gs = 0; for (r = 0; r < 6; r++) { v = S.gs - r * 1.3; v = v > 0 && v < 2.6 ? Math.sin(v / 2.6 * PI) : 0; S.gb[r] = v; }
}
function clock(k, S, on, fresh) {
  var t = k.t, i, v, td, need, e = 1 - Math.exp(-k.dt * 0.5), w = S.w; for (i = 0; i < 12; i++) { S.v[i] += ((i === on ? 1 : 0) - S.v[i]) * e; w[i] += (S.v[i] - w[i]) * e; }
  S.el += (k.el - S.el) * (1 - Math.exp(-k.dt * 0.35)); k.el = S.el; td = k.el > (S.td === 0 ? 0.32 : 0.4) ? 0 : k.el > (S.td === 2 ? -0.08 : -0.16) ? 1 : 2; if (td !== S.td) { S.td = td; S.ca = 0; }
  k.dw = clamp((k.el - 0.12) / 0.5, 0, 1); if (k.dw > 0.996) k.dw = 1; if (k.dw < 0.004) k.dw = 0; k.nW = k.dw > 0 ? 0 : 1 - clamp((k.el + 0.4) / 0.5, 0, 1); if (k.nW > 0.996) k.nW = 1; k.uW = 1 - k.dw - k.nW; S.nite = k.nW + k.uW * 0.55;
  k.lx = -0.72 * k.dw - 0.9 * k.uW - 0.7 * k.nW; k.ly = -0.7 * k.dw + 0.25 * k.uW - 0.3 * k.nW; S.up += k.dt * (0.03 + w[2] * 0.05 + w[11] * 0.06);
  go9(S, k, 'cov', COV[on], 0.075, on > 7 && on < 10 ? 6 : 2.5); go9(S, k, 'fw', FWS[on], 0.075, FWS[on] > 0.2 ? 4.5 : 3); go9(S, k, 'wn', WIN[on], 0.16, 0); go9(S, k, 'hp', on === 7 ? 0.6 : 0, on === 7 ? 0.05 : 0.09, on === 7 ? 4 : 2); go9(S, k, 'ice', ICE[on], 0.09, 5); go9(S, k, 'smk', SMK[on], 0.1, 1); go9(S, k, 'wet9', on === 5 || on === 6 || on === 11 ? 1 : 0, 0.09, 3);
  v = 0.72 + 0.4 * Math.sin(t * 0.55); S.wp += k.dt * (0.55 + S.wn * 1.6); S.gx += k.dt * (34 + 30 * S.wn); if (S.gx > 420) { S.gw -= k.dt; if (S.gw < 0) { S.gx = -30; S.gw = GAP[on] - 5; } } go9(S, k, 'gA', GUS[on], 0.3, 0);
  /* the sails gather way and run out slowly; at most a seventh of the gap between two arms in one step */
  S.ws += clamp(MIL[on] * (1 + 0.12 * Math.sin(t * 0.4)) - S.ws, -k.dt * 0.3, k.dt * 0.35); if (S.ws < 0.004) S.ws = 0; S.wr += Math.min(0.15, k.dt * Math.min(2.85, S.ws)); if (S.wr > TAU) S.wr -= TAU; S.fl9 += k.dt * (0.9 + S.fw * 2.6);
  S.px += k.dt * 7; if (S.px > 118) S.px -= 104; S.dr += k.dt * 0.3; if (S.dr > 1650) S.dr -= 1650;
  for (i = 0; i < 4; i++) { v = FLY[on][i]; if (fresh) S.sb[i] = v; else if (S.ct > i * 1.1) S.sb[i] = clamp(S.sb[i] + (v ? k.dt : -k.dt) / 11, 0, 1); }
  S.rz += k.dt * (on < 2 || on === 3 || S.rz > 30 ? 1 : 1.8); if (S.rz > 78) { v = (SB[2][0] + S.dr) % 75 < 37; S.rz = v ? 74 : on < 2 || on === 3 ? 0 : 60; } S.gt += k.dt; if (S.gt > 47) S.gt = S.td < 2 && (on < 2 || on === 3 || on === 9) ? 0 : 38; S.br += k.dt; if (S.br > 21) S.br = on === 6 && S.fw > 0.7 ? 0 : 19;
  need = S.td > 0 || on === 5 || on === 6 || on === 11 || on === 8; if (fresh) S.win = need ? 1 : 0; if (S.ca > 2) go9(S, k, 'win', need ? 1 : 0, 0.22, 0); v = S.td > 0 || on === 6 || on === 11 || on === 7 ? (S.td > 0 ? 1 : 0.6) : 0; if (fresh) S.blamp = v; go9(S, k, 'blamp', v, 0.5, 2);
}
function hues(k, S, w) {
  var i, v, Q = k.Qq = tints(k, w); k.k1 = k.k2 = k.sunv = k.moov = 1e-7; for (i = 0; i < 12; i++) { k.k1 += w[i] * SUN9[i] * k.uW; k.k2 += w[i] * MOO9[i] * k.nW; k.sunv += w[i] * SUNV[i]; k.moov += w[i] * MOOV[i]; }
  k.gold = mix(mix('#ffcc70', Q[2], 0.4), Q[6], 0.2); k.A1 = mix(Q[17], Q[4], 0.35); k.A2 = mix(mix(Q[17], Q[5], 0.42), '#4c64b0', 0.25); k.b1 = 1.0; k.b2 = 0.84 + 0.1 * w[9] + 0.12 * w[10] + 0.06 * w[11]; k.tc = {}; k.wl = 0; k.wt = T3(k, '#ffffff', '#fff0e4', '#d4e2ff'); k.sc = mix(T3(k, '#ffffff', '#ffe4e4', '#ccdcff'), Q[5], 0.16); k.sq = mix(k.sc, Q[17], 0.33); k.Q = []; k.md = mix(Q[14], Q[15], 0.5);
  v = k.dw * (0.06 * w[3] + 0.12 * w[5] + 0.26 * w[6] + 0.12 * w[8] + 0.28 * w[11]) + k.uW * (0.14 * w[6] + 0.1 * w[11]); k.vd = v > 0.004 ? v : 0; k.shq = Q[17]; k.gq = C(k.nW > 0.5 ? '#ffe8f0' : '#fff4cc');
  k.g1 = mix(Q[10], Q[9], 0.25); k.g2 = mix(Q[11], Q[10], 0.3); k.g3 = mix(Q[11], Q[17], 0.35); k.lf1 = hue(k, Q, '#ffc83c'); k.lf2 = hue(k, Q, '#f0703c'); k.bsk = hue(k, Q, '#a86450'); k.BT = []; for (i = 0; i < 12; i++) k.BT.push(tones(k, S, Q, i));
  return Q;
}
var FS = [[24, 12], [40, 7], [14, 18], [52, 9], [70, 5], [30, 5]];
function flash(k, S, on) {
  var w = S.w, p, lf; S.lnx -= k.dt; if (S.lnx < 0 && on === 11 && w[11] > 0.8) { S.li++; p = FS[S.li % 6]; S.lt = 1; S.lnx = 6 + S.li % 3; S.lx = p[0]; S.ly = p[1]; } S.lt = Math.max(0, S.lt - k.dt * 0.62);
  lf = Math.pow(Math.sin(S.lt * PI), 2) * (0.78 + 0.22 * Math.sin(S.lt * 10 + S.li)) * (w[11] * 0.6);
  STORMF.step(S.sfr, w[10], k.t); S.lfl = lf * 0.95; if (on === 5 || on === 6) { S.wet = Math.min(10, S.wet + k.dt); S.bt = -1; } else if (on > 1 || k.nW > 0.05 || k.uW > 0.6) { S.wet = 0; S.bt = -1; } else { if (S.wet >= 9) S.bt = 0; S.wet = 0; } if (S.bt >= 0) { S.bt += k.dt; if (S.bt > 81) S.bt = -1; } S.bw = clamp(S.bw + k.dt * (S.bt > 4 ? 0.17 : on < 2 ? -0.1 : -0.35), 0, 1);
  return lf;
}
var RBQ = ['#ff6464', '#ffac48', '#fff080', '#68e8a0', '#58b4ff', '#b088f4'].map(C);
function bow(S, k, v) { var x, y, r; for (y = 0; y < 38; y++) for (x = 30; x < W; x++) { r = Math.sqrt((x - 92) * (x - 92) + (y - 56) * (y - 56)); if (r < 52 && r >= 45) px(x, y, RBQ[Math.min(5, (52 - r) / 7 * 6 | 0)], 0.5 * v * Math.min(1, (52 - r) * 1.2, (r - 44.4) * 1.2)); } }
function heavens(k, S, Q, lf) {
  var w = S.w, y, q, v, R = ramp24([Q[3], Q[4], Q[5], Q[6]]), s3 = [Q[0], Q[1], Q[2]], st = 1 - smooth01(w[10], 0, 0.5); for (y = 0; y < HZ + 1; y++) row(y, g3(s3, Math.pow(y / HZ, 1.15)));
  if (k.nW > 0.02) { k.storm = k.rain = k.snow = k.cloudy = false; wStars(k, 0, 28, 50, 31, (w[0] + w[1] + w[2] + w[7] * 0.6 + w[10] * 0.5) * k.nW); }
  v = (k.k1 + w[4] * 0.4 * k.uW) * (1 - 0.5 * w[10]); if (v > 0.02) { q = mix('#ffb060', Q[6], 0.35); halo(SUNX, 31, 46, q, 0.42 * v); halo(SUNX, 31, 18, q, 0.5 * v); v = k.uW * k.sunv * st; if (v > 0.03) disc(SUNX, Math.round(31 + 14 * k.nW), 5, '#fff2c0', Math.min(1, v * 1.3)); }
  v = k.moov * k.nW * st; if (v > 0.02) { y = Math.round(S.my); halo(SUNX + 3, y, 34, '#8ca4e8', 0.55 * v); disc(SUNX + 3, y, 5, '#fbf0d0', v); q = '#dcd0b8'; hl(SUNX, y - 2, 3, q, v); hl(SUNX, y - 1, 2, q, v); hl(SUNX + 3, y + 2, 3, q, v); px(SUNX + 5, y - 3, q, v); }
  cshade(S, R, lf * w[11] * 0.7, k.gq); if (S.sfr.on) STORMF.draw(S.sfr, fb, W, H, [k.dw, k.uW, k.nW], [Q[0], Q[1], Q[2]], null, null); if (S.bw > 0.01) bow(S, k, smooth01(S.bw, 0, 1));
}
/* a sea of fog fills the valley: a bright uneven surface, the village tower, the mill and the balloons stand out of it. 1 = behind the great balloon, 2 = in front */
function fogsea(k, S, q, wf, m) {
  var x, y, v, j, L, n, e, c, a, b, d = mix(q, k.Qq[17], 0.16), top = mix(q, '#ffffff', 0.16 + 0.3 * k.dw), h; if (wf < 0.02) return; if (m === 1) for (y = 20; y < 38; y++) { a = 0.42 * wf * clamp((y - 18) / 14, 0, 1); for (x = 0, j = y * W * 3; x < W; x++, j += 3) { fb[j] += (q[0] - fb[j]) * a; fb[j + 1] += (q[1] - fb[j + 1]) * a; fb[j + 2] += (q[2] - fb[j + 2]) * a; } }
  for (x = 0; x < W; x++) { n = n2(x * 0.045 - k.t * (m === 1 ? 0.09 : 0.14) + m * 7, k.t * 0.05 + m) + 0.35 * n2(x * 0.13 - k.t * 0.16, 9 + m); L = (m === 1 ? 33 : 46) + n * 7 + 16 * (1 - wf); if (m === 1 && x > 96) L = Math.max(L, 35.5 + n * 2);
    for (y = Math.floor(L); y < H; y++) { e = y - L; v = wf * clamp((e + 0.5) / 3, 0, 1) * (m === 1 ? 0.93 : 0.96); if (v <= 0) continue; h = n2(x * 0.03 - k.t * 0.07 + m * 3, y * 0.16 + m); c = e < 3 ? top : h > 0.56 ? top : h < 0.36 ? d : q; j = (y * W + x) * 3; fb[j] += (c[0] - fb[j]) * v; fb[j + 1] += (c[1] - fb[j + 1]) * v; fb[j + 2] += (c[2] - fb[j + 2]) * v; } }
}
var PW = (function () { var a = new Float32Array(H), y; for (y = 0; y < H; y++) a[y] = (N1(y * 0.17 + 5) - 0.5) * 14 + (N1(y * 0.5 + 40) - 0.5) * 4; return a; })();
/* cloud shadow and light pass over the land, and over the balloon */
function pools(k, S, Q, v) { var i = 24 * W, j = i * 3, sq = Q[17], h, y, lv = 0.26 * v * (k.dw + 0.4 * k.uW), gw = mix('#fff6c8', Q[2], 0.3); for (; i < CN; i++, j += 3) { if (!GT[i]) continue; y = i >> 7; h = (i & 127) + (y - 36) * 0.9 - S.px + PW[y]; h -= Math.round(h / 104) * 104; h = Math.abs(h) / 24; if (h < 0.95) { h = clamp((0.95 - h) * 5, 0, 1) * lv; fb[j] += (gw[0] - fb[j]) * h; fb[j + 1] += (gw[1] - fb[j + 1]) * h; fb[j + 2] += (gw[2] - fb[j + 2]) * h; continue; } h = smooth01(h, 0.95, 1.25) * 0.4 * v; fb[j] += (sq[0] - fb[j]) * h; fb[j + 1] += (sq[1] - fb[j + 1]) * h; fb[j + 2] += (sq[2] - fb[j + 2]) * h; } }
/* the balloon's own shadow lies on the meadow, right of it by day */
function shadow(k, S, Q) { var v = k.dw * (S.w[0] + S.w[1] * 0.6 + S.w[2] + S.w[10] + S.w[9] * 0.4) * S.inf * 0.42, x, y, d; if (v < 0.03) return; for (y = 54; y < 62; y++) for (x = 60; x < 128; x++) { d = (x - S.hx - 7 - S.alt * 0.5) / 13; d = d * d + (y - 58) * (y - 58) / 7; if (d < 1 && GT[y * W + x] > 4) px(x, y, Q[17], v); } }
function begin(c, k, on) {
  var S = { alt: 1e-9, av: 1e-9, bt: -1.01, bt9: 0.3, burn: 1e-9, br: on === 6 ? 4.01 : 19.01, bw: 1e-9, blamp: 1e-9, ca: 99.5, cap: CAP[on] + 1e-9, ck: [], cov: COV[on] + 1e-9, ct: 99.5, cw: 8.5, cy: 0, cy2: 0.5, dp: null, dr: 1e-9, el: k.el + 1e-9, fA: null, fB: null, fN: null, fl9: 1e-9, fp: 0.21, fr: 0, fw: FWS[on] + 1e-9, gA: GUS[on] + 1e-9, gb: new Float64Array(6), gs: 28.01, gt: 32.01 + (on * 7) % 15, gw: 1.5, gx: 300.5, hmy: 48.5, hp: on === 7 ? 0.6 : 1e-9, hsh: 1e-9, hx: 80.01, I: new Float64Array(6), Io: new Float64Array(6), ice: ICE[on] + 1e-9, inf: 0.5, kb: new Float32Array(CN * 3), lash: 1e-9, lean: 1e-9, let9: 1e-9, lfl: 1e-9, li: 0, lift: 0, lnx: 2.6, lt: 1e-9, lx: 59.5, ly: 12.5, my: 8.01, nite: 1e-9, on: on, pt: [], px: 52.5, roll: 1e-9, rs: 1e-9, rz: 52.01, sb: new Float64Array(4), sfr: null, smk: SMK[on], sp: null, tarp: 1e-9, td: 0, top: 20.5, up: 0.01, v: new Float64Array(12), w: new Float64Array(12), wet: 1e-9, wet9: on === 5 || on === 6 || on === 11 ? 1 : 1e-9, win: 1e-9, wn: WIN[on] + 1e-9, wp: 0.01, wr: 0.2, ws: MIL[on] + 1e-9 };
  c.st.bv9 = S; S.w[on] = S.v[on] = 1; S.td = k.el > 0.36 ? 0 : k.el > -0.12 ? 1 : 2; if (S.td === 2) S.gt = 40.01; S.sfr = STORMF.make({ id: 'balloonvalley', x0: 0, x1: 128, y0: 0, y1: HZ + 1, top: 1, base: 24, ground: 33, free: [34, 92], light: -1, from: -1, size: 'wide' }); return S;
}
W3.add({ id: 'balloonvalley', name: 'Balloon Valley', how: 'Vineyard terraces, a white village with red roofs, a river and a windmill. Striped balloons drift over the valley; the great red and white one is the hero and lives on a cart beside an open barn. It rides the air with short breaths of flame, sails through cloud shadows, puts its crown into low cloud and climbs out of a sea of fog. Wind keeps it on its ropes, rain makes it drip, sleet makes it hang heavy, snow gives it a white crown. For hail it is folded and rolled into the barn, for a downpour it lies under a cover beside the flooded river, for a storm it is lashed down, and while a far thunderstorm glows it is slowly let down. At night all the balloons light up one after another',
  ev: [
    { id: 'goose', mean: 420, dur: 16, noNight: true, ok: function (q) { return !q.rain && !q.snow; }, start: function (e) { e.b = [0, 1, 2, 3, 4]; }, draw: function (e, q) { var c = q.dusk ? '#543c68' : '#ffffff', d = q.dusk ? '#3c2c54' : '#5c6890'; e.b.forEach(function (n) { var x = Math.round(-20 + e.p * 170 - n * 6), y = Math.round(17 + (n & 1 ? n * 1.8 : -n * 1.4) + Math.sin(e.p * 14) * 1.5), f = Math.sin(e.tt * 8 + n * 1.9); hl(x - 1, y, 4, c); px(x + 3, y, d); if (f > 0.2) { px(x, y - 1, d); px(x + 1, y - 2, d); } else if (f < -0.2) { px(x, y + 1, d); } else hl(x, y - 1, 2, d); }); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), S = c.st.bv9, i, q, v, w, Q, lf, fq, fg, h, on = o.page && IX[o.page] !== undefined ? IX[o.page] : k.storm ? 11 : k.snow ? 9 : k.rain ? 5 : k.cloudy ? 3 : o.wind >= 20 ? 2 : 0, fresh = !S; figures(k); k.fl = 0; WFLOOR = 0.36; place(); if (fresh) S = begin(c, k, on);
    if (S.on !== on) { S.on = on; S.ct = 0; S.ca = 0; } S.ct += k.dt; S.ca += k.dt; S.fr++;
    clock(k, S, on, fresh); winds(k, S); w = S.w; pilot(k, S, on, fresh); Q = hues(k, S, w); lf = flash(k, S, on);
    if (fresh || S.fr & 1) cfield(S, k);
    if (fresh || !(S.fr & 1)) { heavens(k, S, Q, lf); paint(k, S, Q); river(k, S, Q); evelight(k, S, Q); S.kb.set(fb); } else fb.set(S.kb);
    fg = w[4]; fq = mix(mix(Q[2], Q[5], 0.4), '#ffffff', 0.1 * k.dw); h = 85 + (24 - 36) * 0.9 - S.px; h -= Math.round(h / 104) * 104; S.hsh = w[1] * smooth01(Math.abs(h) / 24, 0.95, 1.25);
    if (S.gt < 15) geese(k, S); smalls(k, S); mill(k, S, Q); village(k, S, Q); smoke(k, S, Q); spills(k, S, Q); if (S.br < 16) barrel(k, S, Q); cypress(k, S, 92, 45, 9); cypress(k, S, 125, 41, 9);
    v = w[1] * (1 - 0.4 * k.nW); if (v > 0.03) pools(k, S, Q, v); shadow(k, S, Q); if (fg > 0.02) fogsea(k, S, fq, fg, 1);
    barnback(k, S, Q); if (S.roll > 0) { track(k, S, Q); hero(k, S, Q); barnfront(k, S, Q); } else { barnfront(k, S, Q); hero(k, S, Q); }
    if (fg > 0.02) fogsea(k, S, fq, fg, 2);
    q = k.Q; k.Q = null; for (i = 0; i < q.length; i++) halo(q[i][0], q[i][1], q[i][2], q[i][3], q[i][4] * (1 - 0.5 * fg));
    chunks(k, S); leaves(k, S, Q); fall(k, S);
  }
});
