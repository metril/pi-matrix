/* Seaside Steps: a white island town climbs the left side; its steps wind down from the bell arch, past the blue dome and the flowers, to a tiny harbour on a wide bay. */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
/* sky top, middle, horizon | cloud deep, shade, light, crest | sea far, middle, near, glint | wall front, sunlit, shaded | island | paving */
var PD = [
  '#2f86ea #62aef6 #c4ecfa #7ca2e0 #aecbf4 #f4f8ff #fff4d6 #7cd8ec #38b0e0 #1c84cc #f4ffff #dce8fa #ffffff #a4bcec #8ca8dc #f4e0d4',
  '#4a9ae6 #8cc6f2 #eef2e6 #8292d2 #b0bce8 #f8f6fa #fff0cc #98dcdc #54b4d0 #3488b8 #fffce8 #e4e6f2 #fffdf4 #acb8e0 #94a8cc #f6e4cc',
  '#1498d8 #54c4e8 #d4f6ea #5c98c8 #9cd0e8 #f0fcff #ffffff #68d4d4 #24a4b8 #127c9c #ffffff #dcf0f4 #ffffff #9cc4dc #74a8c0 #f0e8d8',
  '#b0bacc #c6ccd6 #ece4da #8c94ac #a4acbe #c0c5d2 #d8d8de #b4ccd0 #88acbc #6c94ac #e4ecee #d8dce6 #ecebee #a8b2ca #94a6bc #d8d0d0',
  '#ccd8e4 #e0e6e8 #f6ecdc #c6ced8 #d2d8e0 #e2e6ea #f2f0ec #dce4e4 #ccd8dc #bccad2 #f4f2ea #dce2e8 #f2f0ec #b8c4d6 #ccd4dc #dcd8d4',
  '#6c86aa #8ea8c0 #ccdade #50688c #667ea2 #8298b8 #a8bacc #98b8c4 #6090a8 #44748f #d4ecf4 #b8c8de #d8e4f0 #8298c0 #7490ac #a8b0c4',
  '#4c7480 #67919a #98bab4 #40626c #52747e #668890 #82a4a8 #84aeac #54888e #3a6c78 #d8f4f0 #a4c0c8 #cce4e4 #6e94a4 #688e96 #94aeb0',
  '#2c80d0 #74b8ea #dcf4fa #5670b4 #88a2d6 #d8e6fc #ffffff #9ce0ec #54a8d8 #3078b4 #ffffff #dce8f8 #ffffff #9cb0e0 #84a4d0 #dcdce8',
  '#8a90a0 #a4a7b0 #ccc6be #6e7688 #848a9c #9ca0ae #b6b8c2 #a4acb4 #7c8a98 #647484 #dce0e4 #bcc2ce #d6d8de #8c94ac #848c9c #b0acb4',
  '#aabce4 #ccd8f0 #fcecec #9caad8 #bac6e8 #dee4f6 #fdf8fa #b8cce4 #84a4d0 #6488bc #ffffff #ccd6ee #f4f6ff #a0b0dc #a8b4d8 #ccd0e4',
  '#5a68b8 #a08cc8 #ffc8a4 #54509a #7a68ae #b08cc0 #f8ccc0 #dca8b8 #8c88c0 #5c68a8 #ffe8d0 #c0b8e0 #f8dcd8 #8480c0 #7c74b0 #d0b8cc',
  '#5c6c84 #7a9096 #f4e09c #4a5674 #5e6a86 #747f9a #9aa4b0 #a4b098 #4c8088 #2c6070 #f4faf0 #a8b8c4 #d4dcd8 #6c809c #5c7480 #98a4a8'].map(sp),
PU = [
  '#3c62ac #b89cae #ffcf80 #5c64a4 #a878a0 #ff9c78 #ffe0a0 #f8bc88 #8c88b4 #44629c #ffedb0 #8088bc #ffd094 #50588e #77709e #a890a8',
  '#4c84a8 #a4c0b4 #fff0b0 #647aa4 #a49ca4 #f0c08c #fff4c8 #e8dca0 #78a4a8 #3c7490 #fff8d0 #829cae #ffe4a4 #50708c #788c98 #a8a898',
  '#0c6880 #58a898 #fff08c #2c6078 #609484 #f0b858 #fff8b0 #c4d88c #3c8c8c #145c70 #fffcc0 #6494a0 #ffe07c #346474 #44747c #90a490',
  '#58627a #78808e #f8c49c #444c64 #586078 #7c7f92 #c4a49c #b8a09c #6c7c8c #485c74 #ffd8b0 #7c84a0 #d8b8ac #4c5474 #5c6478 #8c8894',
  '#a498a4 #d8b8a0 #ffe0ac #a8a0a4 #bcaca8 #d8c0ac #f8dcb4 #f4d4ac #d4b8a4 #b4a4a4 #fff0c8 #b0a8b4 #f8d8b0 #8890a8 #bca8a4 #b8aca8',
  '#2c446c #4c6888 #b0b0a4 #243858 #344c6c #4c6484 #8c949c #88989c #3c6480 #28486c #ffd898 #54709c #90a4b4 #344c78 #405c78 #586c88',
  '#1c4c50 #347070 #8cb498 #18403f #265658 #3c6c6c #6c9c8c #74a490 #347474 #1c5058 #d8f0c8 #4c8088 #84b4a4 #2c585f #306064 #508080',
  '#2050a4 #6c98c4 #ffe49c #3c4c8c #7c80b8 #ffb898 #fff6dc #f0dcb0 #6c9cc0 #30649c #fffad8 #7c94c4 #ffe0ac #4c649c #6c84ac #98a0b8',
  '#485466 #686f7c #c8ac9c #3c4456 #4e5868 #686e7c #a0948f #98949a #586878 #40505f #e8d4c0 #6c7888 #b4a8a4 #444e64 #545f70 #78788a',
  '#4860b0 #98a4d4 #ffd4bc #5c6cb0 #8c90c8 #dcb8d0 #ffe8d4 #e4bcc4 #7c94cc #4c6cb0 #fff0dc #8c9cd4 #ffe0d0 #5c70b4 #7480b4 #a4a8d0',
  '#3c2c68 #9c4c68 #ff9c54 #302858 #583c70 #b05c70 #ffb080 #e88464 #84507c #4c3c74 #ffd090 #74609c #ffac7c #463c70 #503c6c #886880',
  '#2c3a48 #4e6060 #f0b850 #242e3c #344250 #4a5862 #948870 #a89858 #34645f #1c4450 #f8e8b0 #587484 #d0b87c #34485a #344c54 #586870'].map(sp),
PN = [
  '#0c1a50 #1c3a84 #4870b8 #28408c #4464b0 #90b0e4 #f0f6ff #4c74bc #28509c #183878 #e0ecff #5470b4 #b4c8f8 #2c4080 #28407c #5c6ca4',
  '#0f2a48 #245078 #689cb8 #2c4e78 #4c78a0 #9cc0d8 #f4fcfc #5c94b0 #30688c #1c4868 #e0f8fc #4c7c9c #b0d8e4 #24486c #28506c #58788c',
  '#1c1854 #38389c #7880cc #30348c #5054b4 #a4acf0 #f4f4ff #6c78c8 #3c48a0 #242c78 #f0f0ff #6468b8 #c0c4fc #343480 #30347c #6464a0',
  '#26334a #3c4e64 #6c7c8c #222e42 #324458 #4c5e74 #748698 #587080 #344e64 #24394f #a8c0cc #54687c #8498a8 #2c3c54 #2c3f52 #586474',
  '#48608f #6c88b0 #a0b8d0 #58709c #7088b0 #94acca #bcd0e4 #90a8c8 #7890b8 #6480ac #d0e0f0 #7088b0 #a8c0dc #4c6490 #6880a8 #7488a8',
  '#13243e #243f60 #4c7494 #12223a #1c3250 #30486e #587a9a #3c6484 #20466a #14304f #a4ccec #3c5c84 #7098bc #1c3458 #1c3654 #40587c',
  '#0a2e34 #165050 #409084 #0b2a30 #134448 #225c60 #4c8c90 #388480 #185c60 #0c3c44 #b0f0e0 #2c7078 #68b0a8 #144448 #144a4e #387074',
  '#0f1c54 #26448c #6c98c8 #20306c #4058a4 #90ace4 #f0f8ff #5c90c4 #3060a0 #1c4078 #ecf8ff #5078b4 #b8d4fc #284884 #264678 #5870a4',
  '#1e2938 #344352 #70808a #1c2734 #2b3947 #435362 #6f828e #5c6c7a #34485a #223444 #acbcc8 #4c5f70 #84949f #283848 #2b3b4a #505f6c',
  '#1c3678 #4064a8 #90acdc #28488c #4468b0 #7c9cd4 #b8d0f4 #6c90cc #3c64ac #28488c #e4f0ff #6484c4 #c0d4fc #345094 #3a5898 #6480bc',
  '#180e38 #441f64 #b0507c #2a1a52 #482a76 #8854a4 #f0a8c4 #9c5080 #542c6c #301c54 #ffc4d4 #54408c #b088c8 #2e2058 #301c50 #60487c',
  '#141d2a #2d3f48 #84a07c #131b28 #1f2b39 #34444f #687e80 #587868 #244a50 #14343e #c0dcc8 #3c5a68 #7c9c98 #1c3440 #1c3038 #405860'].map(sp);
function sp(s) { return s.split(' ').map(C); }
/* a dozen lobes a sky: x y rx ry */
var LB0 = [
  [93, 7, 9, 6, 101, 12, 10, 8, 85, 14, 10, 7, 109, 18, 11, 8, 94, 19, 15, 8, 74, 20, 8, 6, 82, 24, 14, 5, 104, 23, 14, 5, 70, 23, 8, 3.4, 50, 24, 8, 1.8, 116, 20, 10, 6, 41, 25, 6, 1.4],
  [82, 9, 10, 4, 92, 11, 13, 5, 74, 13, 10, 3, 98, 14, 12, 3, 44, 22, 8, 3, 53, 21, 9, 4, 61, 24, 9, 2.4, 47, 25, 12, 2, 88, 26, 10, 2, 100, 25, 9, 2.6, 80, 27, 8, 1.4, 118, 13, 9, 3],
  [70, 11, 24, 2.4, 92, 8, 20, 3.2, 112, 6, 16, 2.4, 84, 13, 18, 2, 60, 21, 18, 1.8, 82, 19, 20, 2.6, 104, 17, 16, 2, 46, 27, 14, 1.4, 70, 26, 18, 1.7, 96, 25, 16, 1.6, 30, 23, 12, 1.2, 120, 14, 12, 2],
  [16, 1, 44, 9, 62, 2, 42, 10, 108, 0, 44, 11, 90, 11, 34, 4, 34, 11, 32, 3, 66, 14, 30, 3, 116, 14, 24, 4, 48, 20, 26, 1.8, 86, 20, 24, 2, 20, 18, 20, 1.6, 100, 25, 22, 1.3, 62, 26, 20, 1.1],
  [40, 9, 40, 1.6, 92, 5, 34, 1.8, 70, 15, 30, 1.2, 110, 60, 12, 4, 60, 60, 12, 4, 80, 60, 12, 4, 90, 60, 12, 4, 50, 60, 12, 4, 30, 60, 12, 4, 20, 60, 12, 4, 100, 60, 12, 4, 116, 60, 12, 4],
  [18, 2, 34, 13, 48, 1, 30, 11, 82, 0, 34, 8, 116, -1, 30, 9, 8, 14, 24, 7, 36, 13, 22, 6, 60, 12, 20, 4, 88, 9, 20, 3, 20, 21, 20, 3.4, 48, 19, 16, 2, 104, 10, 18, 3, 76, 14, 16, 1.6],
  [18, 3, 40, 17, 62, 5, 44, 18, 108, 4, 40, 17, 118, 14, 26, 9, 6, 14, 26, 9, 48, 17, 28, 6, 86, 18, 28, 6, 26, 22, 22, 3, 68, 23, 24, 2.6, 104, 22, 20, 3, 0, 4, 20, 18, 126, 6, 20, 16],
  [58, 3, 15, 8, 72, 4, 17, 10, 88, 2, 16, 9, 48, 9, 12, 6, 64, 12, 17, 7, 82, 12, 17, 7, 98, 9, 14, 6, 42, 14, 10, 3, 58, 16, 16, 3, 78, 17, 18, 3, 94, 15, 12, 3, 108, 4, 10, 4],
  [12, 3, 36, 9, 54, 5, 34, 8, 98, 2, 40, 10, 80, 11, 26, 3, 24, 13, 28, 3, 60, 16, 26, 2.4, 110, 13, 26, 4, 40, 21, 28, 1.7, 88, 20, 26, 2, 16, 25, 22, 1.4, 70, 25, 24, 1.3, 108, 24, 20, 1.6],
  [56, 17, 20, 5, 76, 13, 20, 6, 98, 15, 20, 7, 40, 21, 18, 4, 66, 21, 26, 5, 90, 22, 26, 6, 114, 18, 16, 7, 26, 25, 18, 3, 54, 26, 26, 3.4, 84, 28, 30, 3, 110, 26, 20, 4, 30, 3, 34, 1.6],
  [20, 60, 6, 2, 30, 60, 6, 2, 40, 60, 6, 2, 50, 60, 6, 2, 60, 60, 6, 2, 70, 60, 6, 2, 80, 60, 6, 2, 90, 60, 6, 2, 100, 60, 6, 2, 110, 60, 6, 2, 120, 60, 6, 2, 10, 60, 6, 2], /* lightning: the shared storm has this sky */
  [14, 0, 34, 16, 44, 0, 30, 15, 72, -2, 26, 12, 10, 15, 26, 10, 36, 15, 20, 7, 56, 11, 18, 6, 80, 5, 18, 5, 24, 23, 20, 4, 46, 20, 14, 3, 96, 0, 20, 5, 66, 14, 12, 2.4, 118, -2, 20, 5]];
/* billow, stretch, firmness, darkening to the base, flat base */
var CP = [[1, 1, 1, 0.42, 25], [0.8, 1.3, 0.9, 0.3, 30], [0.5, 3.4, 0.7, 0.1, 40], [0.25, 5, 0.4, 0.55, 60], [0.1, 6, 0.3, 0.2, 60], [0.45, 2.8, 0.45, 0.75, 60], [0.35, 3.4, 0.4, 0.8, 60], [0.7, 1.7, 0.8, 0.85, 18], [0.4, 4, 0.4, 0.6, 60], [0.45, 2.2, 0.5, 0.25, 60], [0.9, 1.1, 1, 0.5, 25], [0.75, 1.8, 0.6, 0.85, 60]];
var NV = (function () { var a = new Float32Array(1024), i; for (i = 0; i < 1024; i++) a[i] = hsh(i * 2.13 + 41); return a; })();
function n2(x, y) { var i = Math.floor(x), j = Math.floor(y), f = x - i, g = y - j; f = f * f * (3 - 2 * f); g = g * g * (3 - 2 * g); var a = (j & 31) << 5, b = (j + 1 & 31) << 5, c = i & 31, d = i + 1 & 31, p = NV[a + c], q = NV[b + c]; p += (NV[a + d] - p) * f; q += (NV[b + d] - q) * f; return p + (q - p) * g; }
var CH = 31, CW = 128, CN = CW * CH;
function crow(J, y) {
  var L = J.L, p = J.p, A = p[0], sx = 1 / p[1], x, i, o = y * CW, up = J.up, H0 = J.h, D0 = J.d;
  for (x = 0; x < CW; x++) {
    var u = x * sx, wa = n2(u * 0.13 + 7, y * 0.15 + up * 0.5) - 0.5, wb = n2(u * 0.13 + 50, y * 0.15 + 4 + up * 0.5) - 0.5, wc = n2(u * 0.38 + 19, y * 0.42 + up) - 0.5;
    var X = x + (wa * 5.4 + wc * 1.8) * A * (p[1] > 2 ? 2.4 : 1), Y = y + (wb * 3.6 + wc * 1.2) * (0.3 + 0.7 * A), d = -9, s = 0;
    for (i = 0; i < 48; i += 4) { var a = (X - L[i]) / L[i + 2], b = (Y - L[i + 1]) / L[i + 3], q = a * a + b * b; if (q > 2.2) continue; q = (1 - Math.sqrt(q)) * Math.min(L[i + 2], L[i + 3] * 1.3); if (q > d) { s = d; d = q; } else if (q > s) s = q; }
    if (s > 0 && d > 0) d += Math.min(d, s) * 0.25; if (y > p[4]) d -= (y - p[4]) * 2;
    var b1 = n2(u * 0.15 + 33 + wc * 0.5, y * 0.18 + up * 0.8) - 0.5, b2 = n2(u * 0.34 + 2, y * 0.38 + up * 1.2) - 0.5; b1 = Math.sqrt(b1 * b1 * 4 + 0.02); b2 = Math.sqrt(b2 * b2 * 4 + 0.03);
    D0[o + x] = d + (b1 * 1.4 + b2 * 1.1 - 0.9) * A; H0[o + x] = Math.sqrt(Math.max(0, d) * 14) + b1 * 4.2 * A + b2 * 1.4 * A;
  }
}
function ctone(J, y) {
  var o = y * CW, x, H0 = J.h, D0 = J.d, p = J.p, V = J.v, M = J.a, lx = J.lx, ly = J.ly, u = y > 1 ? CW * 2 : y * CW, dn = y < CH - 2 ? CW * 2 : (CH - 1 - y) * CW, bs = Math.min(30, p[4]);
  for (x = 0; x < CW; x++) { var j = o + x, l = x > 1 ? 2 : x, r = x < CW - 2 ? 2 : CW - 1 - x, gx = (H0[j + r] - H0[j - l]) * 0.14, gy = (H0[j + dn] - H0[j - u]) * 0.14, t = gx * -lx + gy * -ly; t = t / Math.sqrt(1 + gx * gx + gy * gy);
    V[j] = clamp(0.56 + t * 0.62 + (0.5 - y / bs) * p[3] * 0.62 + (x - 76) * lx * 0.004, 0, 0.999); M[j] = clamp(D0[j] * p[2] + 0.35, 0, 1); }
}
function cinit() { return { h: new Float32Array(CN), d: new Float32Array(CN), v: new Float32Array(CN), a: new Float32Array(CN) }; }
function cset(S, k, J) { var i, n, dx; J.L = new Float32Array(48); J.p = [0, 0, 0, 0, 0]; for (n = 0; n < 12; n++) if (S.w[n] > 0.002) { for (i = 0; i < 48; i++) J.L[i] += (LB0[n][i] + (i & 3 || n > 1 && n !== 10 ? 0 : 9)) * S.w[n]; for (i = 0; i < 5; i++) J.p[i] += CP[n][i] * S.w[n]; }
  dx = S.w[1] * Math.sin(k.t * 0.06) * 12 + S.w[2] * Math.sin(k.t * 0.09) * 14; for (i = 0; i < 48; i += 4) { J.L[i] += dx * (i < 16 ? 1 : 0.6) + Math.sin(k.t * 0.11 + i) * 0.7; J.L[i + 1] += Math.sin(k.t * 0.16 + i * 1.7) * 0.6; } J.up = S.up; J.lx = k.lx; J.ly = k.ly; }
/* worked out a few rows a frame and blended from one state to the next */
function cfield(S, k) {
  var y, m = S.ct < 4.5 ? 4 : S.ct < 9 ? 3 : S.ct < 22 ? 2 : 1.2; if (!S.A) { S.A = cinit(); S.B = cinit(); S.N = cinit(); S.V = new Float32Array(CN); S.M = new Float32Array(CN); [S.A, S.B].forEach(function (J, i) { if (i) S.up += 0.04; cset(S, k, J); for (y = 0; y < CH; y++) crow(J, y); for (y = 0; y < CH; y++) ctone(J, y); }); cset(S, k, S.N); S.cy = 0; S.cy2 = 0; }
  S.cy2 += m; while (S.cy < S.cy2 && S.cy < CH + 1) { if (S.cy < CH) crow(S.N, S.cy); if (S.cy > 1) ctone(S.N, S.cy - 2); if (S.cy === CH) ctone(S.N, CH - 1); S.cy++; }
  if (S.cy2 >= CH + 3) { var a = S.A; S.A = S.B; S.B = S.N; S.N = a; S.cy = 0; S.cy2 = 0; cset(S, k, S.N); }
}

function cshade(S, R, lf, am, g) {
  var f = Math.min(1, S.cy2 / (CH + 3)), a = S.A, b = S.B, av = a.v, bv = b.v, aa = a.a, ba = b.a, i, j = 0, v, z, q, h, x, y, dx, dy, a0, a1, a2, fl = lf + am > 0.01, lx = S.lx, ly = S.ly;
  for (i = 0; i < CN; i++, j += 3) {
    v = aa[i] + (ba[i] - aa[i]) * f; if (v < 0.03) continue; z = av[i] + (bv[i] - av[i]) * f; q = R[z * 16 | 0]; a0 = q[0]; a1 = q[1]; a2 = q[2];
    if (fl) { x = i & 127; y = i >> 7; dx = x - lx; dy = y - ly; h = 1 - (dx * dx + dy * dy * 1.6) / 620; h = h > 0 ? h * h * lf * (0.4 + 0.95 * z) : 0; dx = (x - 86) / 15; dy = (y - 22) / 9; dx = 1 - dx * dx - dy * dy; if (dx > 0) h += am * dx; if (h > 0.94) h = 0.94; a0 += (g[0] - a0) * h; a1 += (g[1] - a1) * h; a2 += (g[2] - a2) * h; }
    fb[j] += (a0 - fb[j]) * v; fb[j + 1] += (a1 - fb[j + 1]) * v; fb[j + 2] += (a2 - fb[j + 2]) * v; }
}
/* a soft light; the fall-off is worked out once for each radius */
var HT = {};
function halo(cx, cy, r, q, a) {
  var n = r + 1, T = HT[r], i, j, v, p, x0, x1, y1; if (!T) { T = HT[r] = new Float32Array(n * n); for (j = 0; j < n; j++) for (i = 0; i < n; i++) { v = i * i + j * j; if (v >= r * r) continue; v = 1 - Math.sqrt(v) / r; T[j * n + i] = v * (0.5 + 0.5 * v) * 1.5 / 255; } }
  q = C(q); if (a > 0.6) a = 0.6; cx |= 0; cy |= 0; var q0 = q[0] * a, q1 = q[1] * a, q2 = q[2] * a; x0 = Math.max(-r, -cx); x1 = Math.min(r, W - 1 - cx); y1 = Math.min(r, H - 1 - cy);
  for (j = Math.max(-r, -cy); j <= y1; j++) { var o = (j < 0 ? -j : j) * n; p = ((cy + j) * W + cx + x0) * 3; for (i = x0; i <= x1; i++, p += 3) { v = T[o + (i < 0 ? -i : i)]; if (v === 0) continue; fb[p] += (255 - fb[p]) * q0 * v; fb[p + 1] += (255 - fb[p + 1]) * q1 * v; fb[p + 2] += (255 - fb[p + 2]) * q2 * v; } }
}
/* sky and sea are painted in turn, one a frame, and kept */
function keep(B, x0, y0, w, h, back) { var y, n = w * 3, o; for (y = 0; y < h; y++) { o = ((y0 + y) * W + x0) * 3; if (back) fb.set(B.subarray(y * n, y * n + n), o); else B.set(fb.subarray(o, o + n), y * n); } }
/* 1 over the bay, 2 up the steps, 3 along the street */
function fog(k, q, wf, m, x0, x1, y0, y1, sd) {
  var x, y, t = k.t, b, c, v, z, e, j; for (x = x0; x < x1; x++) { b = (N1(x * 0.022 - t * 0.02 + sd) - 0.5) * 7; c = (0.72 + 0.4 * N1(x * 0.04 + sd * 3 + t * 0.03)) * wf; e = m === 2 ? clamp((x - 34) / 24, 0, 1) * c : c; if (e < 0.02) continue; j = (y0 * W + x) * 3;
    for (y = y0; y < y1; y++, j += W * 3) { z = y + b; if (m === 1) { v = (z - 22) / 10; v = v < 0 ? 0 : v > 1 ? 1 : v; z = 1.5 - (z > 42 ? z - 42 : 42 - z) / 30; v *= z > 0.8 ? 0.8 : z < 0 ? 0 : z; } else if (m === 2) { v = (z - 43 + (x > 62 ? 4 : (x - 46) * 0.25)) / 12; v = v < 0 ? 0 : v > 0.9 ? 0.9 : v; } else { v = (z - 52) / 12; v = (v < 0 ? 0 : v > 1 ? 1 : v) * 0.42; }
      v *= e; if (v < 0.02) continue; if (v > 0.97) v = 0.97; fb[j] += (q[0] - fb[j]) * v; fb[j + 1] += (q[1] - fb[j + 1]) * v; fb[j + 2] += (q[2] - fb[j + 2]) * v; } }
}

/* ---------- the town: fixed ---------- */
/* the steps, from the bell arch down to the quay: first row, rows of tread, rows of riser, left end, right end */
var ST = [[39, 1, 1, 41, 48], [41, 1, 1, 41, 49], [43, 1, 1, 42, 51], [45, 1, 1, 43, 53], [47, 2, 1, 44, 56], [50, 2, 1, 46, 60], [53, 2, 2, 49, 65], [57, 2, 2, 53, 72], [61, 1, 2, 57, 78]];
var XA = 50, SR = null;
/* materials: 1 front wall 2 lit top 3 shaded line 4 paving 5 joints 6 inside 7 inside, deep 8 riser 9 face to the right 10 parapet 11 quay edge 12 wall near the water */
var TM = null, SM = null, TT = null, WT = null;
function town() {
  if (TM) return; TM = new Uint8Array(W * H); SM = new Float32Array(W * H); var x, y, a, i, q, r;
  function R(x0, y0, w, h, m) { for (var j = Math.max(0, y0); j < Math.min(H, y0 + h); j++) for (var i = Math.max(0, x0); i < Math.min(W, x0 + w); i++) TM[j * W + i] = m; }
  /* church under the dome */
  R(0, 33, 34, 14, 1); R(34, 33, 3, 13, 9); R(0, 31, 37, 2, 2); R(0, 33, 34, 1, 3);
  /* bell arch over the head of the steps: one opening for the bell, one to walk through */
  R(37, 20, 12, 27, 1); R(49, 20, 3, 27, 9); R(37, 18, 15, 2, 2); R(39, 16, 11, 2, 2); R(42, 14, 5, 2, 2); R(38, 30, 14, 1, 2); R(37, 31, 12, 1, 3);
  R(40, 21, 8, 9, 0); [[40, 21], [40, 22], [41, 21], [47, 21], [47, 22], [46, 21]].forEach(function (p) { TM[p[1] * W + p[0]] = 1; });
  R(41, 33, 7, 6, 6); R(41, 33, 1, 6, 7); R(42, 32, 5, 1, 7);
  /* the house at the bend, close by the water */
  R(54, 38, 15, 20, 12); R(69, 38, 4, 20, 9); R(53, 36, 21, 2, 2); R(54, 38, 15, 1, 3); R(64, 32, 4, 4, 1); R(67, 32, 1, 4, 9); R(63, 31, 6, 1, 2);
  /* quay */
  R(73, 57, W - 73, 7, 4); R(73, 56, W - 73, 1, 2); R(73, 58, W - 73, 1, 5); [[82, 61, 9], [97, 62, 7], [108, 60, 6], [120, 62, 8]].forEach(function (q) { R(q[0], q[1], q[2], 1, 5); });
  /* front terrace wall under the flowers */
  R(0, 47, 44, 17, 1); R(0, 45, 42, 2, 2); R(0, 47, 41, 1, 3);
  SR = new Int8Array(H); for (y = 0; y < H; y++) SR[y] = -1;
  for (i = 0; i < 9; i++) { q = ST[i]; for (y = q[0]; y < Math.min(H, q[0] + q[1] + q[2]); y++) { SR[y] = i; r = y < q[0] + q[1]; a = i > 3 ? 1 : 0; R(38, y, q[3] - 38, 1, 1); R(q[3], y, q[4] - q[3] + 1, 1, r ? 2 : 8); R(q[3] - 2 - a, y, 2 + a, 1, 10); R(q[4] + 1, y, 2 + a, 1, 10); } }
  /* where snow lies, and in what order it comes */
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; a = TM[i]; r = N1(x * 0.17 + y * 0.3) * 0.5; if (a === 2) SM[i] = 0.16 + r; else if (a === 10) SM[i] = 0.3 + r; else if (a === 4 || a === 5) SM[i] = 0.3 + N1(x * 0.07 + y * 2.7) * 0.75; else if (a === 8 && SR[y] > 0) { q = ST[SR[y]]; if (x < q[3] + 2 + hsh(y) * 3 || x > q[4] - 2 - hsh(y * 3) * 3) SM[i] = 0.5 + r * 0.6; } if (!a && y > 14 && TM[i + W] === 2 && x < 74 && y !== 29) SM[i] = 0.4 + r; }
  TT = []; WT = []; for (i = 0; i < W * H; i++) { a = TM[i]; if (a || SM[i] > 0) TT.push(i); x = i % W; y = i / W | 0; if ((a === 9 || a === 12 || a === 1 && x > 36 && y < 45) && y > 18) WT.push(i); }
  TT = new Int32Array(TT); WT = new Int32Array(WT);
}
function shades(k, S, Q, lf, gq) {
  var i, L = k.L = [], u = k.uW, n = k.nW;
  L[1] = Q[11]; L[2] = mix(Q[12], Q[11], 0.4 * u); L[3] = Q[13]; L[4] = Q[15]; L[5] = mix(Q[15], Q[13], 0.4); L[6] = mix(Q[13], '#4c5890', 0.4 * k.dw + 0.15); L[7] = mix(L[6], '#2c3468', 0.35); L[8] = mix(Q[13], Q[11], 0.42 + 0.1 * u); L[9] = mix(mix(Q[13], Q[11], 0.3), Q[12], Math.min(1, 1.3 * k.k1) + 0.5 * k.k2); L[10] = mix(Q[12], Q[11], 0.22 + 0.2 * n); L[11] = Q[13]; L[12] = mix(Q[11], Q[13], 0.16);
  if (lf > 0.02) { L[2] = mix(L[2], gq, lf * 0.6); L[9] = mix(L[9], gq, lf * 0.75); L[1] = mix(L[1], gq, lf * 0.2); L[12] = mix(L[12], gq, lf * 0.25); L[10] = mix(L[10], gq, lf * 0.45); L[4] = mix(L[4], gq, lf * 0.25); }
}
function lay(A, L, cv, sc) {
  var n, i, j, m, q, a, z, N = A.length, s0 = sc[0], s1 = sc[1], s2 = sc[2]; for (n = 0; n < N; n++) { i = A[n]; m = TM[i]; j = i * 3; if (m) { q = L[m]; fb[j] = q[0]; fb[j + 1] = q[1]; fb[j + 2] = q[2]; } z = SM[i]; if (cv > z && z > 0) { a = (cv - z) * 6; if (a > 1) a = 1; fb[j] += (s0 - fb[j]) * a; fb[j + 1] += (s1 - fb[j + 1]) * a; fb[j + 2] += (s2 - fb[j + 2]) * a; } }
}
/* light thrown up from the water: slow bright nets on the walls that face the harbour */
function nets(k, q, am, sp) {
  var n, i, j, x, y, v, N = WT.length, t = k.t * sp, q0 = q[0], q1 = q[1], q2 = q[2], A = NETY, B = NETX;
  for (y = 18; y < 58; y++) A[y] = y * 0.62 + t * 0.9 + Math.sin(y * 0.21 - t * 0.3) * 0.8; for (x = 34; x < 74; x++) B[x] = Math.sin(x * 0.34 + t * 0.55) * 1.5 + Math.sin(x * 0.17 - t * 0.4) * 1.1;
  for (n = 0; n < N; n++) { i = WT[n]; x = i & 127; y = i >> 7; v = Math.sin(A[y] + B[x]) * 1.7 - 0.75; if (v <= 0) continue; if (v > 0.8) v = 0.8; v *= am * (x > 52 ? 1.1 : 0.7); j = i * 3; fb[j] += (q0 - fb[j]) * v; fb[j + 1] += (q1 - fb[j + 1]) * v; fb[j + 2] += (q2 - fb[j + 2]) * v; }
}
var NETY = new Float64Array(64), NETX = new Float64Array(128);
/* the dome; its snow comes off in a slab now and then */
var DX = 19, DR = 15, DY = 17;
function dw9(y) { return Math.round(Math.sqrt(DR * DR + 6 - (14.3 - y) * (14.3 - y))); }
function dome(k, S, lf, gq) {
  var x, y, a, v, hw, q, D = [nq(k, '#1c56b4'), nq(k, '#2a70d8'), nq(k, '#4490ec'), nq(k, '#84c0ff')], u = k.uW, n = k.nW, hi = mix(D[3], k.gold, 0.8 * u * clamp(k.k1 * 1.4, 0, 1)), sc = k.sc, sd = mix(k.sc, nq(k, '#8ca4e0'), 0.4), sl = S.slab, dep; hi = mix(hi, '#c8dcff', 0.4 * n * clamp(k.k2 * 1.4, 0, 1)); if (lf > 0.02) hi = mix(hi, gq, lf * 0.8);
  for (y = 0; y < 14; y++) { hw = dw9(y); for (x = -hw; x <= hw; x++) { a = x / DR; v = (a * (-0.75 * k.dw + 0.72 * u + 0.6 * n) + (13 - y) / 14 * (0.55 * k.dw + 0.35 * n + 0.45 * u)); q = v > 0.62 ? hi : v > 0.25 ? D[2] : v > -0.3 ? D[1] : D[0];
    if (S.cov > 0.05) { dep = S.cov * 9.5 - 1.6 + (N1(x * 0.12 + 3) - 0.5) * 2.4 - Math.abs(x) * 0.1; if (sl > 0 && x > 3 + y * 0.35 + (hsh(y * 1.7) - 0.5) * 3 && x < 14) dep = Math.min(dep, (y < sl * 16 - 3 ? 0 : 99) + (sl > 1 ? (sl - 1) * 12 : 0)); if (y < dep) q = v < 0 ? sd : sc; }
    px(DX + x, DY + y, q); } }
  /* ribs of light on a round thing */ rect(DX - 1, 14, 3, 3, k.L[2]); vl(DX, 9, 5, k.L[2]); hl(DX - 1, 11, 3, k.L[2]);
}
/* the slab of snow slides down, drops off the eave and bursts on the terrace */
function slab(k, S) {
  var s = S.slab, y, i, x; S.slt -= k.dt; if (s <= 0) { if (S.cov > 0.36 && (S.on === 9 || S.on === 8) && S.slt < 0) S.slab = 0.001; return; }
  if (s < 1.25) S.slab += k.dt * (s < 0.12 ? 0.1 : 0.62); else S.slab += k.dt * 0.12; if (S.slab > 2.1) { S.slab = 0; S.slt = 9 + hsh(k.t) * 5; return; }
  if (s < 0.95) { y = Math.round(DY - 1 + s * 15); for (i = 0; i < 3; i++) { x = 3 + Math.round(s * 5); hl(DX + x - 1 + (i & 1), y + i, 9 - i, k.sc); } }
  else if (s < 1.25) { i = (s - 0.95) / 0.3; y = Math.round(31 + i * i * 14); rect(DX + 9, y, 6, 2, k.sc); rect(DX + 11, y - 2, 3, 2, k.sc); }
  else if (s < 1.42) { i = (s - 1.25) / 0.17; for (x = -5; x < 6; x++) px(DX + 12 + x * (0.8 + i), 45 - (1 - Math.abs(x) / 6) * 5 * Math.sin(i * PI) * hsh(x * 2.3 + 1), k.sc, 1 - i * 0.6); }
}
/* the bell hangs from a beam and swings only when the wind takes it */
function bell(k, S) {
  var v = Math.max(S.w[2] * 0.34, S.w[11] * 0.62), a, c, s, q = nq(k, '#e0a848'), d = nq(k, '#a87848'); S.ba += (v - S.ba) * Math.min(1, k.dt * 0.6); a = Math.sin(k.t * 2.7) * S.ba; c = Math.cos(a); s = Math.sin(a);
  function g(A, z) { var P = [], i; for (i = 0; i < A.length; i += 2) P.push(44 + A[i] * c - A[i + 1] * s, 22.5 + A[i] * s + A[i + 1] * c); poly(P, z); }
  hl(41, 22, 6, nq(k, '#6c6078')); g([-0.6, 4.4, 0.6, 4.4, 0.6, 6.6, -0.6, 6.6], d); g([-1.3, 0.4, 1.3, 0.4, 1.8, 3.4, 2.9, 5, -2.9, 5, -1.8, 3.4], q); g([-1.1, 0.8, -0.1, 0.8, -0.5, 3.6, -1.5, 3.6], nq(k, '#ffdc90')); g([0.6, 1, 1.3, 0.8, 2.6, 5, 1.2, 5], d);
}
function windows(k, S) {
  var f, b = nq(k, '#2f7ce0'), d = nq(k, '#1c56b4'), x, y, n, s = S.shut, g;
  /* two small round-headed ones in the drum of the church */
  f = S.win[0]; [23, 29].forEach(function (x) { rect(x, 36, 3, 5, mix(d, '#ffd070', f)); px(x + 1, 35, mix(d, '#ffd070', f)); if (f > 0.3) vl(x + 1, 36, 4, '#ffe8a0', f - 0.3); if (f > 0.02) glo(k, x + 1, 38, 8, '#ff9c48', 0.35 * f * (1 - 0.7 * k.dw)); });
  f = S.win[1]; x = 59; y = 42; g = f * (1 - s * 0.62); rect(x, y, 5, 7, mix(d, '#ffd070', f)); if (f > 0.5) rect(x + 1, y + 1, 3, 3, '#ffe8a0', (f - 0.5) * 2); vl(x + 2, y, 7, mix(d, '#c07840', f)); hl(x, y + 3, 5, mix(d, '#c07840', f));
  /* shutters: open against the wall, they swing over and close */
  n = s < 0.35 ? 2 : s < 0.5 ? 1 : 0; if (n) { rect(x - n, y, n, 7, b); rect(x + 5, y, n, 7, b); } else { n = s < 0.65 ? 1 : 2; rect(x - 1, y, n + 1, 7, b); rect(x + 5 - n, y, n + 1, 7, b); if (s > 0.8) { rect(x + 1, y, 3, 7, b); vl(x + 2, y, 7, mix(d, '#ffc868', f)); for (n = 1; n < 7; n += 2) { hl(x, y + n, 2, mix(d, '#ffb858', f * 0.6)); hl(x + 3, y + n, 2, mix(d, '#ffb858', f * 0.6)); } } }
  hl(x - 1, y + 7, 7, k.L[2]); if (S.cov > 0.5) hl(x - 1, y + 6, 7, k.sc, S.cov); if (f > 0.02) glo(k, x + 2, y + 3, 12, '#ff9c48', 0.45 * g * (1 - 0.7 * k.dw));
}
/* bougainvillea along the terrace wall: a ragged leafy mass, clusters of blossom of every size, trailing ends that swing.
   1 to 3 leaves from dark to light, 4 to 6 blossom from dark to light */
var BG = null, BX = 0, BW = 44, BY = 32, BH = 24;
function grow() {
  BG = new Uint8Array(BW * BH); var x, y, i, n, X, Y, tp = [[0, 35], [4, 33.4], [8, 36], [12, 34.6], [16, 38], [20, 37], [24, 41], [28, 40.4], [32, 43.6], [36, 43], [40, 46], [44, 48]], bt = [[0, 51], [4, 53], [8, 50], [12, 53], [16, 50.5], [21, 53], [25, 49.5], [30, 51.5], [34, 49], [38, 51.5], [41, 49], [44, 48]];
  function at(A, x) { for (var i = 1; i < A.length - 1 && A[i][0] < x; i++); return lerp(A[i - 1][1], A[i][1], (x - A[i - 1][0]) / (A[i][0] - A[i - 1][0])); }
  function in9(x, y) { return x >= BX && x < BX + BW && y >= BY && y < BY + BH; }
  for (x = BX; x < BX + BW; x++) { var a = Math.round(at(tp, x) + (hsh(x * 1.9) > 0.62 ? -1.4 : hsh(x * 1.9) < 0.3 ? 1 : 0)), b = Math.round(at(bt, x) + (hsh(x * 2.7 + 4) - 0.5) * 2.6); for (y = a; y <= b; y++) { if (!in9(x, y)) continue; n = hsh(x * 1.31 + y * 7.7); BG[(y - BY) * BW + x - BX] = y > b - 2 ? 1 : y < a + 2 && n > 0.35 ? 3 : n > 0.72 ? 3 : n > 0.3 ? 2 : 1; } }
  /* clusters: x y size */
  [[2, 37, 14], [6, 41, 24], [1, 45, 10], [10, 37, 12], [12, 43, 20], [7, 48, 12], [15, 41, 8], [18, 46, 22], [14, 50, 6], [22, 41, 9], [24, 46, 15], [20, 51, 4], [29, 44, 16], [27, 49, 5], [33, 47, 14], [38, 47, 9], [36, 50, 4], [3, 51, 5], [4, 34, 3], [30, 41, 3], [41, 48, 3], [10, 51, 3]].forEach(function (c, m) {
    var P = [[c[0], c[1]]]; for (i = 0; i < c[2] * 3 && P.length < c[2]; i++) { var q = P[Math.floor(hsh(i * 3.3 + m * 7.1) * P.length)], d = Math.floor(hsh(i * 5.9 + m * 2.7) * 4); X = q[0] + [1, -1, 0, 0][d]; Y = q[1] + [0, 0, 1, -1][d]; if (!in9(X, Y) || P.some(function (z) { return z[0] === X && z[1] === Y; })) continue; P.push([X, Y]); }
    P.forEach(function (z) { if (in9(z[0], z[1])) BG[(z[1] - BY) * BW + z[0] - BX] = 7; }); });
  function pk(x, y) { return in9(x, y) && BG[(y - BY) * BW + x - BX] > 3; }
  for (y = BY + BH - 1; y >= BY; y--) for (x = BX + BW - 1; x >= BX; x--) if (pk(x, y)) { n = hsh(x * 4.7 + y * 1.9); BG[(y - BY) * BW + x - BX] = !pk(x, y + 1) || !pk(x - 1, y) && n > 0.4 ? 4 : (!pk(x, y - 1) || !pk(x + 1, y)) && n > 0.35 ? 6 : 5; }
}
/* trailing ends: x y length phase */
var TE = [[4, 50, 7, 0.4], [13, 51, 5, 2.2], [21, 50, 8, 1.9], [30, 49, 5, 3], [38, 49, 6, 4.4]];
function bloom(k, S) {
  if (!BG) grow(); var L = [0, nq(k, '#2c7058'), nq(k, '#3c9468'), nq(k, '#68b478'), nq(k, '#c02878'), nq(k, '#f0509c'), nq(k, '#ff98c8')], w = S.wd, aw = Math.abs(w), t = S.sway, x, y, i, j, n, d, q, f, X, sn = S.cov * 2.6, v;
  if (k.k1 > 0.1) { L[6] = mix(L[6], k.gold, 0.5 * k.k1); L[3] = mix(L[3], k.gold, 0.35 * k.k1); }
  /* its shadow moves on the wall below */
  v = k.dw * clamp(S.w[0] + S.w[1] + S.w[2] + S.w[7] * 0.7 + S.w[9] * 0.4, 0, 1); if (v > 0.05) for (y = 50; y < 60; y++) { d = Math.round(Math.sin(t * 0.9 + y * 0.25) * (0.7 + aw * 1.6)); for (x = 0; x < 44; x++) { X = x - 3 - d; if (X < 0 || y - 6 - BY >= BH) continue; q = BG[(y - 6 - BY) * BW + X]; if (q && q !== 6 && q !== 3 && TM[y * W + x] === 1) px(x, y, k.L[3], 0.42 * v * (1 - (y - 50) / 13)); } }
  for (i = 0; i < 5; i++) { var e = TE[i]; for (j = 0; j < e[2]; j++) { f = j / e[2]; X = Math.round(e[0] + Math.sin(t * 0.9 + e[3] - f * 1.5) * f * (0.6 + aw * 2.6) + w * 3.6 * f * f); y = e[1] + j - Math.round(aw * f * 1.5); n = hsh(j * 2.3 + i * 5.7); px(X, y, L[n > 0.5 ? 2 : 1]); if (n > 0.55) { px(X + 1, y, L[5]); px(X, y, L[n > 0.8 ? 6 : 5]); if (n > 0.72) px(X - 1, y, L[4]); } else if (n < 0.22) px(X - 1, y, L[3]); else if (n > 0.4) px(X + 1, y, L[2]); } }
  for (y = 0; y < BH; y++) { d = aw > 0.2 ? Math.round(Math.sin(t * 1.1 + y * 0.32) * (aw - 0.1) * 1.4) : Math.round(Math.sin(t * 0.5 + y * 0.2) * 0.6 * (1 - y / BH)); for (x = 0; x < BW; x++) if ((q = BG[y * BW + x])) { px(BX + x + d, BY + y, L[q]); if (d > 0 && x === 0) for (n = 0; n < d; n++) px(n, BY + y, L[q]); } }
  if (sn > 0.1) for (x = 0; x < BW; x++) { for (y = 0; y < BH && !BG[y * BW + x]; y++); n = Math.round(sn * (0.55 + 0.6 * hsh(x * 0.83 + 2)) - 0.35); for (j = 0; j < n; j++) px(BX + x, BY + y + j, k.sc); if (sn > 1.4 && hsh(x * 1.7) > 0.45) { y += 5 + Math.floor(hsh(x * 0.61) * 5); if (y < BH && BG[y * BW + x]) { px(BX + x, BY + y, k.sc); if (hsh(x * 3.1) > 0.5) px(BX + x + 1, BY + y, k.sc); } } }
}
/* blue pots with a little of the same bush on both sides of the steps */
function pots(k, S) {
  var a = nq(k, '#3c8ce4'), b = nq(k, '#2460b4'), g = nq(k, '#3c9468'), p = nq(k, '#f0509c'), l = nq(k, '#ff98c8'), d = nq(k, '#c02878'), s = Math.round(Math.sin(S.sway * 1.2) * Math.min(1, Math.abs(S.wd) * 1.6) + S.wd * 0.4);
  [[67, 57, 0], [79, 61, 1]].forEach(function (q) { var x = q[0], y = q[1]; hl(x - 2, y - 3, 5, a); rect(x - 2, y - 2, 4, 2, a); vl(x + 1, y - 2, 2, b); hl(x - 1, y, 3, b);
    if (q[2]) { hl(x - 3, y - 4, 7, g); hl(x - 2 + s, y - 5, 6, p); hl(x - 3 + s, y - 6, 4, p); px(x + 2 + s, y - 6, g); hl(x - 1 + s, y - 7, 3, l); px(x - 3 + s, y - 5, g); px(x + s, y - 5, d); px(x + 3 + s, y - 4, d); px(x + 1 + s * 2, y - 8, p); if (S.cov > 0.4) { hl(x - 1 + s, y - 8, 3, k.sc); px(x - 3 + s, y - 7, k.sc); px(x + 2 + s, y - 7, k.sc); } }
    else { hl(x - 2, y - 4, 5, g); hl(x - 1 + s, y - 5, 4, p); hl(x + s, y - 6, 2, l); px(x - 2 + s, y - 5, d); px(x + 2 + s, y - 6, g); if (S.cov > 0.4) hl(x - 1 + s, y - 6, 3, k.sc); } });
}
/* lanterns, in the order in which they are lit: by the steps, at the house, in the arch, on the mole */
var LP = [[43, 51], [56, 42], [44, 34], [111, 32]];
function lamps(k, S) {
  var ir = nq(k, '#4c5078'), n, q, f, x, y; for (n = 0; n < 3; n++) { q = LP[n]; f = S.lp[n]; x = q[0]; y = q[1]; if (n === 2) px(x, y - 1, ir); else { hl(x - 2, y - 2, 3, ir); px(x, y - 1, ir); }
    rect(x - 1, y, 3, 3, mix(nq(k, '#8c94b4'), '#ffcc60', f)); if (f > 0.03) { px(x, y + 1, '#fff8dc', f); glo(k, x, y + 2, n === 2 ? 14 : 20, '#ffa648', f * (0.24 + 0.26 * (1 - k.dw))); glo(k, x + 3, y + 9, 14, '#ff9c40', f * 0.26 * (1 - k.dw)); } }
}

function poly(P, q) { var y0 = 99, y1 = -9, i, j, y, n = P.length, a, b, x0, x1; for (i = 1; i < n; i += 2) { if (P[i] < y0) y0 = P[i]; if (P[i] > y1) y1 = P[i]; }
  for (y = Math.ceil(y0 - 0.5); y + 0.5 <= y1 + 0.01; y++) { x0 = 999; x1 = -999; for (i = 0; i < n; i += 2) { j = (i + 2) % n; a = P[i + 1]; b = P[j + 1]; if (a === b || (y + 0.5 < Math.min(a, b)) || (y + 0.5 > Math.max(a, b))) continue; var x = P[i] + (P[j] - P[i]) * (y + 0.5 - a) / (b - a); if (x < x0) x0 = x; if (x > x1) x1 = x; } if (x1 >= x0) { x0 = Math.round(x0); rect(x0, y, Math.max(1, Math.round(x1) - x0), 1, q); } } }
/* mast, length | colours of hull, mainsail, foresail | line of the water */
var BT = [[6, 5, '#e8584c', '#fffdf4', '#ffb070', 34], [9, 9, '#3c7c9c', '#ffd858', '#fff6e0', 38], [13, 12, '#e84c3c', '#ffffff', '#ff8458', 45.5]];
/* per scene and hour: where each boat goes: [from, to, speed, sail] ; one number: at anchor there; null: out of sight behind the town */
var BA = [
  [[[74, 120, 1.6, 1], [62, 118, 3.2, 1], [80, 97, 2.6, 1]], [[92, 110, 0.8, 1], [76, 116, 2.4, 1], null], [116, 92, 88]],
  [[[70, 120, 1.6, 1], [62, 116, 3.4, 1], [80, 97, 2.6, 1]], [100, [78, 114, 2.4, 1], [80, 97, 2.1, 1]], [118, 94, 88]],
  [[[60, 122, 6, 1], [60, 118, 9, 1], [81, 97, 7, 0.8]], [[64, 122, 5, 1], [60, 118, 8, 0.8], [81, 97, 7, 0.7]], [116, 94, 90]],
  [[108, [64, 116, 1.8, 1], 90], [108, 94, 90], [[92, 104, 1, 0], 82, 94]],
  [[null, null, null], [null, null, null], [null, null, null]],
  [[null, 98, 88], [null, 98, 88], [null, 98, 88]],
  [[null, null, 90], [null, null, 90], [null, null, 90]],
  [[106, 88, [80, 97, 3, 0.6]], [108, 88, 90], [108, 88, 90]],
  [[null, 98, null], [null, 98, 88], [null, 98, 88]],
  [[110, 92, [80, 97, 2.2, 1]], [110, 92, 88], [110, 92, 88]],
  [[104, [80, 88, 0.5, 1], null], [112, 80, null], [112, 80, null]],
  [[null, [74, 112, 6, 0.45], null], [null, [74, 112, 6, 0.45], null], [null, [74, 112, 5, 0.45], null]]];
var HB = 44;
function boats(k, S, i) {
  var B = S.b[i], T = BT[i], g = BA[S.on][S.td][i], dt = k.dt, a, b, sp, sl, moor = false, tx;
  if (g === null) { a = b = HB; sp = [7, 10, 13][i]; sl = B.x < 62 ? B.s : 0.6; } else if (typeof g === 'number') { a = b = g; sp = [4, 6, 8][i]; sl = Math.abs(B.x - g) < 3 ? 0 : 0.8; moor = true; } else { a = g[0]; b = g[1]; sp = g[2]; sl = g[3]; }
  if (B.x < a) B.g = 1; else if (B.x > b) B.g = -1; tx = B.g > 0 ? b : a; if (a !== b && Math.abs(B.x - tx) < 1) B.g = -B.g; var go = a === b && Math.abs(B.x - a) < 0.6 ? 0 : B.g;
  B.s += clamp(sl - B.s, -dt * 0.3, dt * 0.3); if (go) { B.f = clamp(B.f + go * dt * 0.9, -1, 1); } var v = go * sp * clamp(B.f * go, 0, 1) * (B.s > 0.1 ? 1 : 0.25); if (moor) v *= clamp(Math.abs(B.x - a) / 6, 0.25, 1); B.v += (v - B.v) * Math.min(1, dt * 1.5); B.x += B.v * dt; if (S.fresh) { B.f = B.g || 1; }
  if (B.x < 48) return; var bb = B.f; if (Math.abs(bb) < 0.16) B.f = bb < 0 ? -0.16 : 0.16; hull(k, S, i, B, T); B.f = bb;
}
function hull(k, S, i, B, T) {
  var a, n = T[0], L = T[1], am = S.sea * (0.4 + i * 0.75), y = T[5] + Math.sin(k.t * (1.1 - i * 0.15) + i * 2) * am * 0.55 + (i ? 0.3 * Math.sin(k.t * 0.8 + i) : 0) - S.wake * (i > 1 ? 1 : 0) * Math.sin(k.t * 2.2), he = clamp(k.wf - 0.22, 0, 1) * 0.75 * B.s + Math.sin(k.t * 1.3 + i) * S.sea * 0.05, c = Math.cos(he), s = Math.sin(he), X = B.x, f = B.f;
  function R(u, v) { return [X + u * c - v * s, y + u * s * 0.5 + v * c]; } function pg(A, q) { var P = [], j, r; for (j = 0; j < A.length; j += 2) { r = R(A[j] * f, A[j + 1]); P.push(r[0], r[1]); } poly(P, q); }
  var hu = nq(k, T[2]), w1 = nq(k, T[3]), w2 = nq(k, T[4]), wd = nq(k, '#a87868'), h = B.s, rx = R(0, -n);
  a = i > 1 ? 0.06 : i ? 0.16 : 0.3; hu = mix(hu, k.sq, a); w1 = mix(w1, k.sq, a); w2 = mix(w2, k.sq, a); wd = mix(wd, k.sq, a + 0.1);
  if (k.k1 > 0.1) { w1 = mix(w1, k.gold, 0.5 * k.k1); w2 = mix(w2, '#ff9c60', 0.3 * k.k1); }
  /* standing in the water upside down */ if (S.sea < 0.8) { rect(X - L * 0.4, y + (i ? 2 : 1), Math.round(L * 0.8), i, hu, 0.35); if (h > 0.5 && i) rect(X - L * 0.25, y + 2 + i, Math.round(L * 0.5), i + 1, w1, 0.3); }
  var j, m = R(0, -1); for (j = 0; j <= n; j++) px(m[0] + (rx[0] - m[0]) * j / n, m[1] + (rx[1] - m[1]) * j / n, wd);
  if (h > 0.08) { pg([-0.6, -n * h - 1, -0.6, -2, -L * 0.5, -2], w1); pg([0.8, -n * h * 0.86 - 1, 0.8, -2, L * 0.55, -1.4], w2); } if (h < 0.5 && i) { m = R(-L * 0.42 * f, -2); hl(Math.min(m[0], X), Math.round(m[1]) - 1, Math.max(2, Math.round(L * 0.42 * Math.abs(f))), w1); }
  f = f < 0 ? Math.min(f, -0.5) : Math.max(f, 0.5); pg([-L * 0.5, -1, L * 0.56, -1.4, L * 0.4, i ? 1.6 : 0.6, -L * 0.42, i ? 1.6 : 0.6], hu); if (i) hl(X - L * 0.42, Math.round(y) - 1, Math.round(L * 0.86), mix(hu, w1, 0.5));
  if (S.sea > 0.8 || k.wf > 0.4) hl(X - L * 0.5, Math.round(y) + (i ? 2 : 1), L, k.foam, 0.8);
  a = S.bl; if (a > 0.05) { m = R(0, -n - 1); rect(m[0], m[1], i > 1 ? 2 : 1, i > 1 ? 2 : 1, '#ffe8a0', a); glo(k, m[0], m[1], 5 + i * 3, '#ffb050', 0.5 * a * clamp((X - (i ? 74 : 53)) / 6, 0, 1)); for (j = 0; j < 4; j++) hl(X - 1 + Math.round(Math.sin(k.t * 1.3 + j * 2)), y + 3 + j * 2, 2, '#ffc468', 0.5 * a * (1 - j / 5) * (1 - k.dw)); }
}
/* a white ferry crosses, far out; when it has passed its wake reaches the harbour and the boats rock */
var FE = [1, 1, 0.6, 1, 0, 1, 0, 0, 1, 1, 0.8, 0];
function ferry(k, S) {
  var on = FE[S.on], x, a, i, y = 33, w, b, d, r, l = 1 - k.dw; S.wt -= k.dt; S.wake += ((S.wt > 0 && S.wt < 11 ? 1.1 : 0) - S.wake) * Math.min(1, k.dt * 0.5);
  if (S.fx > 146) { S.fd -= k.dt; if (on && S.fd < 0) { S.fx = 145.9; S.fd = 9; } return; } if (S.fx < 36) { S.fx = 999; return; }
  a = S.fx; S.fx -= k.dt * (on ? 3.1 : 7); if (a > 84 && S.fx <= 84) S.wt = 15; x = Math.round(S.fx); w = mix(nq(k, '#ffffff'), k.sq, 0.16); b = mix(nq(k, '#2c68c0'), k.sq, 0.2); d = mix(nq(k, '#4c70a8'), k.sq, 0.2); r = mix(nq(k, '#f07858'), k.sq, 0.15); if (k.k1 > 0.1) w = mix(w, k.gold, 0.35 * k.k1);
  hl(x - 11, y - 1, 21, w); hl(x - 10, y, 20, b); hl(x - 9, y + 1, 18, b); hl(x - 6, y - 3, 14, w); hl(x - 6, y - 2, 14, mix(d, '#ffd880', l)); hl(x - 4, y - 5, 10, w); hl(x - 4, y - 4, 10, w); for (i = 0; i < 4; i++) px(x - 3 + i * 2, y - 4, mix(d, '#ffd880', l)); rect(x + 2, y - 8, 3, 3, r); hl(x + 2, y - 8, 3, b);
  for (i = 0; i < 6; i++) { a = (k.t * 0.28 + i / 6) % 1; hl(x + 4 + a * 13, y - 9 - a * 3, 2 + (a * 3 | 0), mix(k.hz, '#8c98b4', 0.45), 0.55 * (1 - a)); }
  hl(x + 10, y + 1, 9, k.foam, 0.8); hl(x + 14, y + 2, 14, k.foam, 0.4); hl(x - 13, y + 1, 3, k.foam, 0.8); if (l > 0.1) { glo(k, x, y - 3, 11, '#ffc060', 0.34 * l * clamp((x - 58) / 8, 0, 1)); for (i = 0; i < 3; i++) hl(x - 5 + i * 5 + Math.round(Math.sin(k.t * 1.4 + i)), y + 3 + (i & 1), 3, '#ffcc78', 0.45 * l); }
}
/* the two boats that live here, moored to the quay */
function moored(k, S) {
  var r = S.sea, wk9 = S.wake, y = 53 - Math.round((S.lift || 0) * 0.4) + Math.round(Math.sin(k.t * 0.95) * (0.45 + r * 0.8) + Math.sin(k.t * 2.1) * wk9 - r * 0.3), x = 108, w = nq(k, '#fffaf0'), h = nq(k, '#ec6048'), d = nq(k, '#2c5c94'), o = nq(k, '#ffb858'), i, m = Math.sin(k.t * 0.95 + 1) * (0.4 + r * 0.7) + Math.sin(k.t * 2.1 + 0.8) * wk9, tl = Math.round(m * 0.55), ro = nq(k, '#e8d8b8'), s, a;
  /* caique: high pointed ends, white cabin */
  for (i = 0; i < 14; i++) px(x - 4 - m * 0.12 * i, y - 4 - i, nq(k, '#a87868')); for (i = 0; i < 11; i++) px(x - 4 - i * 0.9, y - 14 + i * 0.95, ro, 0.55); for (i = 0; i < 12; i++) px(x - 4 + i * 1.15, y - 15 + i * 0.95, ro, 0.55);
  vl(x - 12, y - 4 - tl, 3, w); vl(x - 11, y - 3 - tl, 2, w); vl(x + 12, y - 5 + tl, 4, w); vl(x + 11, y - 3 + tl, 2, w); hl(x - 11, y - 2, 23, w); hl(x - 11, y - 1, 22, h); hl(x - 10, y, 20, h); hl(x - 8, y + 1, 17, d); hl(x - 6, y + 2, 13, d);
  rect(x + 1, y - 7, 7, 5, w); hl(x, y - 8, 9, o); rect(x + 2, y - 6, 2, 2, mix(d, '#ffd070', S.bl)); rect(x + 5, y - 6, 2, 2, mix(d, '#ffd070', S.bl)); if (S.cov > 0.3) { hl(x, y - 9, 9, k.sc, Math.min(1, S.cov * 1.6)); hl(x - 9, y - 3, 6, k.sc, S.cov); }
  if (S.bl > 0.05) { a = x - 4 - m * 0.12 * 14; rect(a, y - 19, 2, 2, '#ffe8a0', S.bl); glo(k, a, y - 18, 11, '#ffb050', 0.42 * S.bl); }
  for (i = 0; i <= 8; i++) px(lerp(x - 12, 92, i / 8), lerp(y - 3 - tl, 57, i / 8) + Math.sin(i / 8 * PI) * 1.6, ro);
  /* dory, its own time */
  y = 53 - Math.round((S.lift || 0) * 0.62) + Math.round(Math.sin(k.t * 1.15 + 2) * (0.4 + r * 0.9) + Math.sin(k.t * 2.4 + 1) * wk9 - r * 0.4); s = Math.sin(k.t * 1.15 + 3) * (0.5 + r) > 1.1 ? 1 : 0; a = nq(k, '#4c9cd8'); hl(76, y - 2 - s, 3, w); hl(86, y - 2 + s, 4, w); hl(77, y - 1, 12, w); hl(77, y, 12, a); hl(78, y + 1, 10, a); hl(79, y + 2, 8, d); hl(80, y - 1, 6, nq(k, '#f0c078')); if (S.cov > 0.3) hl(78, y - 2, 8, k.sc, S.cov); }
/* the mole: a low arm of stone with a little light at its end */
function mole(k, S) {
  var L = k.L, i, v, f = S.lp[3], a, w = mix(L[2], k.sq, 0.08), s = mix(L[9], L[2], 0.3); rect(104, 42, 24, 1, w); rect(103, 43, 25, 2, L[3]); hl(105, 43, 23, L[8]); for (i = 0; i < 5; i++) hl(103 + i * 5 + (k.t * 0.7 + i * 2.3) % 3, 45, 3, k.foam, 0.5);
  rect(109, 34, 5, 8, w); vl(113, 34, 8, L[8]); vl(109, 34, 8, mix(w, k.k1 > 0.1 ? k.gold : w, 0.7)); hl(108, 41, 7, L[8]); hl(108, 33, 7, w); rect(110, 30, 3, 3, mix(nq(k, '#7c94c0'), '#ffe090', f)); hl(109, 29, 5, nq(k, '#e8584c')); hl(110, 28, 3, nq(k, '#e8584c')); hl(109, 37, 5, nq(k, '#e8584c'));
  if (S.cov > 0.2) { hl(104, 41, 4, k.sc, S.cov); hl(115, 41, 13, k.sc, S.cov); hl(110, 27, 3, k.sc, S.cov); hl(109, 28, 1, k.sc, S.cov); hl(113, 28, 1, k.sc, S.cov); }
  if (f > 0.03) { a = 0.6 + 0.4 * Math.sin(k.t * 0.8); px(111, 31, '#fffbe4', f); v = f * (1 - 0.5 * k.dw - 0.35 * k.uW); glo(k, 111, 31, 10, '#ffc868', v * (0.3 + 0.25 * a)); glo(k, 111, 31, 26, '#ffc868', v * (0.08 + 0.16 * a)); for (i = 0; i < 4; i++) hl(110 + Math.round(Math.sin(k.t * 1.2 + i * 1.9)), 46 + i * 2, 3, '#ffd080', 0.55 * f * (1 - k.dw) * (1 - i / 5)); }
}
/* on the quay: a boat turned over for the winter paint, two bollards */
function quay(k, S) {
  var a = nq(k, '#3c9cd0'), b = nq(k, '#2870ac'), w = nq(k, '#fff6e4'), g = nq(k, '#5c648c'), i; [93, 126].forEach(function (x) { rect(x - 1, 56, 3, 3, g); hl(x - 1, 55, 3, k.L[2]); });
  hl(98, 62, 26, k.L[3]); hl(105, 57, 12, a); hl(102, 58, 18, a); hl(100, 59, 22, b); hl(99, 60, 24, a); hl(98, 61, 26, w); hl(107, 56, 8, w); hl(103, 58, 15, mix(a, w, 0.35)); if (S.cov > 0.15) { hl(105, 56, 12, k.sc, S.cov * 1.4 > 1 ? 1 : S.cov * 1.4); if (S.cov > 0.5) { hl(104, 57, 14, k.sc); hl(102, 58, 7, k.sc); hl(112, 58, 8, k.sc); } }
}
/* a great ship that only the fog brings */
function ship(k, S, a) { var on = S.on === 4; if (S.sx === undefined) S.sx = on ? 64 : 999; if (S.sx > 147) { if (!on || a < 0.8) return; S.sx = 37; } S.sx += k.dt * (on ? 1.5 : 13);
  var x = Math.round(S.sx), y = 42, q = mix(k.shq, k.hz, 0.25 * a), p = mix(mix(k.shq, k.wt, 0.5), k.hz, 0.4 * a), i; rect(x - 17, y - 3, 34, 4, q); hl(x - 15, y + 1, 30, q); rect(x - 17, y - 5, 6, 2, q); for (i = 0; i < 8; i++) px(x + 17 + i, y - 4 - (i >> 1), q); [-10, 0, 10].forEach(function (d, n) { var h = [20, 24, 19][n]; vl(x + d, y - h, h, q); rect(x + d - 4, y - 8, 9, 4, p); rect(x + d - 4, y - 13, 8, 4, p); rect(x + d - 3, y - 17, 7, 3, p); }); if (k.dw < 0.9) [-14, 0, 18].forEach(function (d, n) { px(x + d, y - 5 - (n === 1 ? 20 : 1), '#ffd890'); glo(k, x + d, y - 6 - (n === 1 ? 19 : 0), 7, '#ffb860', 0.4 * (1 - k.dw) * clamp((x + d - 74) / 4, 0, 1)); }); }

/* storm: long slanting swells run across the bay, a gentle back, a steep dark front, a torn crest.
   foot, height, length of the back, speed, start, slope */
var RI = [[33.6, 2, 26, 3.8, 0, 0.02], [34.4, 2.4, 19, 4.6, 66, 0.03], [37, 3.8, 34, 5, 30, 0.04], [38, 3.2, 25, 5.8, 98, 0.05], [41, 5.4, 32, 6.6, 8, 0.07], [42.4, 6.2, 44, 6, 74, 0.07], [45.6, 7, 40, 7.2, 46, 0.09], [47, 6, 29, 8, 118, 0.09], [50, 8.4, 48, 7, 14, 0.1], [51.6, 7.4, 34, 8.4, 84, 0.1], [55, 8, 40, 8, 52, 0.08], [56, 7, 52, 9.2, 132, 0.08]];
function ridges(k, S, Q, st, lt, F) {
  var n, i, y, R, X, h, H1, B, f, top, ft, z, q, C1 = mix(Q[7], Q[8], 0.3), C2 = mix(Q[8], Q[9], 0.25), C3 = mix(Q[9], '#0a2a40', 0.2), C4 = mix(Q[9], '#062438', 0.28), G = mix(F, Q[8], 0.45), fw;
  for (n = 0; n < 12; n++) { R = RI[n]; H1 = R[1] * st * (0.88 + 0.12 * Math.sin(k.t * 0.7 + n * 2)); B = R[2]; X = Math.round(22 + (R[4] + k.t * R[3]) % (96 + B)); fw = Math.max(2, Math.round(H1 * 0.95)); f = n / 11;
    for (i = -B; i <= fw; i++) { if (X + i < 28 || X + i > 109) continue; ft = R[0] + i * R[5];
      if (i <= 0) { z = 1 + i / B; h = H1 * Math.pow(z, 1.35) * 0.9 + (z > 0.3 ? ((i * 0.13 + n * 0.37 + 40) % 1) * 0.15 * H1 * z : 0); } else h = H1 * Math.pow(1 - i / (fw + 1), 1.6);
      top = Math.round(ft - h); z = Math.round(ft + 1 + f * 2); for (y = Math.max(31, top); y < z && y < 56; y++) { q = (y - top) / (z - top); if (i > 0) rp(X + i, y, y === z - 1 || n < 2 ? C3 : C4, (n < 2 ? 0.5 : 0.95) * st); else rp(X + i, y, q < 0.3 ? C1 : q < 0.65 ? C2 : C3, st * Math.min(1, (i + B) / 9) * (q > 0.8 ? 0.6 : 0.95)); }
      if (i <= 0 && top > 30) { q = hsh((i + n * 31) * 0.77); if (i > -3 - R[1] * 1.1) { rp(X + i, top, n < 2 ? lt : F, st); if (n > 3 && i > -4 && q > 0.3) rp(X + i, top + 1, G, st); } else if (i > -B * 0.8) rp(X + i, top, q > 0.72 && i > -B * 0.5 ? G : lt, (q < 0.2 ? 0.45 : 0.85) * st); } }
    /* the point of the crest and what the wind tears off it */
    top = Math.round(R[0] - H1 * 1.05); if (n > 1 && X < 108 && X > 28) { rp(X + 1, top, F, st); if (n > 3) { rp(X + 2, top + 1, F, st); rp(X + 1, top - 1, F, st); } if (n > 3) for (i = 0; i < 4; i++) { z = (k.t * 1.5 + i * 0.27 + n * 0.41) % 1; if (z < 0.85) rp(X + 2 + z * 9, top - 1 - i * 0.6 * z - z * 1.5 + z * z * 3, i & 1 ? G : F, st * (z > 0.6 ? 0.6 : 0.9)); } } }
}
function sea(k, S, Q) {
  var y, x, i, f, n, a, am = S.sea, Fo = k.foam, gl = Q[10], x1 = W, w = S.w;
  for (y = 30; y < 56; y++) { f = (y - 30) / 23; var q = f < 0.35 ? mix(Q[7], Q[8], f / 0.35) : mix(Q[8], Q[9], Math.min(1, (f - 0.35) / 0.65)); for (x = XA, i = (y * W + XA) * 3; x < x1; x++, i += 3) { fb[i] = q[0]; fb[i + 1] = q[1]; fb[i + 2] = q[2]; } }
  /* swell: seven fronts roll in; each has a lit crest, a dark face, and foam as the wind asks */
  var N = 7, b = Math.floor(S.q * N), r = S.q * N - b, ff = S.ff, dk = mix(Q[9], '#0c3060', 0.22), lt = mix(Q[8], Q[7], 0.65), st = clamp(am - 1.1, 0, 1), FC = []; for (i = 0; i < 8; i++) FC[i] = i < 2 ? mix(Fo, lt, 0.62 + i * 0.3) : mix(mix(lt, Q[8], 0.5), dk, (i - 2) / 5); if (st < 1) for (i = 0; i < N; i++) { var u = (i + r) / N, id = i - b, cy = 30.5 + Math.pow(u, 1.45) * 25, A = am * (0.3 + u * 2.6), fx = (0.17 - u * 0.09) * (1 - 0.34 * clamp(am - 1.2, 0, 1)); for (x = XA; x < x1; x++) { var h = N1(x * fx + id * 13.7 + S.q * 1.5), yy = Math.round(cy - (h - 0.35) * A * 2.2), a = clamp((h - 0.3) * 4, 0, 1) * Math.min(1, u * 4) * (1 - st); if (a < 0.05 || yy < 31) continue; var th = Math.max(1, Math.round(A * h * 1.9)); px(x, yy, lt, a * (0.4 + 0.3 * Math.min(1, am)) * (1 - 0.5 * st)); if (st < 1) for (y = 1; y <= th && yy + y < 56; y++) px(x, yy + y, dk, a * 0.62 * (1 - y / (th + 2))); n = (h - (0.9 - ff * (0.32 - 0.2 * st))) * 9 * Math.min(1, ff * 1.5); if (n > 0 && u > 0.1 && st < 0.5) { n = Math.min(u < 0.35 ? 1 : 2, Math.ceil(n * (0.3 + u))); for (y = 0; y < n; y++) px(x, yy + y, y && y === n - 1 ? FC[0] : Fo, (u < 0.35 ? 0.7 : 0.95) * (1 - 0.35 * st));} } }
  if (st > 0.1) ridges(k, S, Q, st, lt, Fo);
  /* long still glints on calm water */
  a = clamp(1 - am, 0, 1) * (1 - w[4]) * 0.5; if (a > 0.03) for (i = 0; i < 9; i++) { y = 33 + i * 2 + (i >> 2); x = 52 + (hsh(i * 3.7) * 90 + k.t * (0.5 + i * 0.12)) % 78; hl(Math.round(x), y, 5 + i, lt, a); }
  /* the path of the sun or moon */
  function path(X, v, q) { if (v < 0.03) return; for (y = 31; y < 55; y++) { var z = (y - 30) / 24, n, g, m, ph = k.t * (0.5 + hsh(y) * 0.35) + hsh(y * 1.7) * 9; for (i = 0; i < 3; i++) { g = Math.sin(ph + i * 2.3); m = (3 + 5 * hsh(y * 3.1 + i)) * (0.6 + z * 0.5); if (g < -0.35) continue; n = X + (hsh(y * 5.3 + i * 7) - 0.5) * (7 + z * 5) + Math.sin(ph * 0.7 + i) * 1.2; hl(Math.round(n - m / 2), y, Math.max(2, Math.round(m)), q, v * Math.min(0.95, (0.45 + g * 0.6) * (i ? 0.75 : 1))); } } }
  path(82, k.k1 * 0.95, mix(k.gold, gl, 0.35)); path(77, k.k2 * 0.8, gl);
}

/* ---------- the company ----------
   R flower seller under a wide hat, K stout captain with a white beard, B boy in stripes, A tall aunt with a shawl, D donkey, C ginger cat, N thin black cat, P pelican.
/* ---------- water on the steps: it spreads over each tread and drops to the next ---------- */
var MX = 138, MY = 0;
function mp(x, y, q, a) { px(MX - Math.floor(x), y + MY, q, a); }
function ml(x, y, w, q, a) { hl(MX - Math.floor(x) - w + 1, y, w, q, a); }
function rp(x, y, q, a) { px(156 - x, y, q, a); }
function cascade(k, S, Q) {
  var v = S.fw, i, q, x, y, e, p, w1, w2, w3, l, r, c, hw, hv = clamp((v - 0.45) * 2, 0, 1), t = k.t, n, ts; if (v < 0.03) return;
  w1 = mix(Q[8], Q[10], 0.42); w2 = mix(Q[10], '#ffffff', 0.3 * k.dw); w3 = mix(Q[8], Q[10], 0.12);
  for (i = 0; i < 9; i++) {
    q = ST[i]; c = (q[3] + q[4]) / 2 + (i < 5 ? 0.6 : 0); hw = (q[4] - q[3] + 1) / 2 * Math.min(1, 0.22 + v * 1.0); l = Math.round(c - hw); r = Math.round(c + hw); ts = q[1] + q[2];
    for (e = 0; e < ts && q[0] + e < H; e++) { y = q[0] + e; for (x = l; x <= r; x++) {
      if (v < 0.75) { n = N1(x * 0.09 + i * 1.3); if (n > 0.3 + v * 0.9) continue; }
      if (e < q[1]) { p = N1(x * 0.06 + i * 2.7 + t * 0.35) + (e === 0 ? 0.28 * hv : -0.12); px(x, y, p > 0.62 ? w2 : p > 0.36 ? w1 : w3, Math.min(1, 0.4 + v * 0.7)); }
      else { p = N1(x * 0.11 + i * 5.1) + 0.3 * Math.sin(t * 5 - y * 1.1 + (x >> 1) * 1.7); px(x, y, p > 0.6 ? w2 : p > 0.3 ? w1 : w3, Math.min(1, 0.35 + v * 0.75)); } } }
    /* where it lands it jumps */
    if (hv > 0.1 && i) for (x = l; x <= r; x += 2) { p = Math.sin(t * 9 + x * 2.7 + i * 1.9); if (p > 0.15) px(x + (p > 0.7 ? 1 : 0), q[0] - (p > 0.75 && i > 3 ? 1 : 0), w2, hv); }
  }
  /* over the quay and back into the harbour */
  if (S.sea > 1.4 || v < 0.2) return; e = Math.round(26 * Math.min(1, v * 1.4)); for (y = 58; y < 63; y++) { l = 74 + (y - 58) * 1.4 | 0; for (x = l; x < l + e - Math.abs(y - 60) * 3; x++) { p = (x - t * 9 + y * 5) % 11; if (p < 0) p += 11; px(x, y, p < 2.4 ? w2 : w1, (0.25 + 0.5 * v) * (p < 2.4 ? 0.8 : 1)); } } if (v > 0.5) for (x = 91; x < 98; x++) vl(x, 56, 2, (x + Math.floor(t * 8)) % 3 ? w1 : w2, v);
}
/* spouts of a real downpour: from the roof of the house into the harbour, from the church onto the terrace */
function spouts(k, S, Q) {
  var v = clamp((S.fw - 0.5) * 2.5, 0, 1), y, q = Q[10], b = mix(Q[8], q, 0.5), g = nq(k, '#6c84a8'), o, n; if (v < 0.05) return; hl(73, 38, 3, g); hl(36, 34, 2, g);
  n = Math.round(16 * v); for (y = 0; y < n; y++) { o = Math.round(Math.sqrt(y) * 1.1); rect(76 + o, 38 + y, 2, 1, (y - Math.floor(k.t * 22) & 3) ? q : b); if (y > 5 && (y - Math.floor(k.t * 17) & 3) === 0) px(78 + o, 38 + y, b, 0.8); } if (v > 0.9) { hl(77, 54, 8, q, 0.85); px(78 + (k.t * 7 & 3), 52, q); px(83 - (k.t * 6 & 1), 51, q); hl(75, 55, 12, b, 0.7); }
}
/* icicles and drips along the eaves */
function eaves(k, S, Q) {
  var v = Math.max(S.fw * 1.2, S.w[8]), ic = S.ice, i, h, x, y, l, a = mix(k.sc, Q[8], 0.25); if (ic > 0.05) for (i = 0; i < 12; i++) { x = [4, 8, 11, 16, 20, 26, 31, 34, 55, 58, 65, 68][i]; y = i < 8 ? 33 : 38; l = Math.round(ic * (1.4 + 2.8 * hsh(i * 3.7))); for (h = 0; h < l; h++) px(x, y + h, h === l - 1 ? k.sc : a); }
  if (v > 0.15) for (i = 0; i < 6; i++) { h = ((k.t * 0.5 + i * 0.37) % 1) * 1.5; x = [26, 34, 55, 58, 65, 68][i]; y = i < 2 ? 35 : 40; if (h < 1) { px(x, y + h * h * 9, Q[10], 0.9); if (h > 0.5) px(x, y - 1 + h * h * 9, Q[10], 0.5); } }
}
/* smoke of the hearth in the house at the bend: torn, leaning with the wind */
function smoke(k, S) {
  var v = S.smk, i, a, x, y, q, w; if (v < 0.03) return; q = mix(k.hz, k.dw > 0.4 ? '#ffffff' : '#a8b0c8', 0.4); for (i = 0; i < 9; i++) { a = (k.t * 0.13 + i / 9) % 1; x = 65 + a * a * 15 + Math.sin(a * 5 + k.t * 0.5) * 1.6 * a; y = 30 - a * 17; w = 2 + a * 5; hl(x - w * 0.4, y, w | 0, q, v * 0.75 * (1 - a)); hl(x - w * 0.2 + 1, y - 1, w * 0.7 | 0, q, v * 0.6 * (1 - a)); if (a > 0.25) hl(x - w * 0.5 + hsh(i) * 3, y + 1, w * 0.45 | 0, q, v * 0.45 * (1 - a)); }
}

/* the sea breaks on the quay: it climbs, hangs, falls and runs up the lowest steps */
function breaker(k, S, Q) {
  var v = clamp((S.sea - 1.3) * 1.6, 0, 1); S.br = (S.br === undefined ? 0.1 : S.br) + k.dt / 5.8; S.lift = 0; if (v < 0.03) { S.run = 0; return; }
  var b = Math.floor(S.br), u = S.br - b, F = mix(k.foam, '#ffffff', 0.4), sw = mix(mix(Q[8], Q[7], 0.3), '#38b4b0', 0.3 + 0.22 * k.dw), sm = mix(sw, Q[9], 0.55), sd = mix(Q[9], '#062438', 0.6); S.bv = v; MX = 138; MY = 0;
  if (u < 0.5) swell(u, v, b, F, sw, sm, sd, S); if (u > 0.36 && u < 0.76) burst((u - 0.36) * 5.8, v, b, F, mix(F, Q[8], 0.36), mix(F, Q[8], 0.68));
}
/* one long back that steepens, a scooped dark face, a lip that leans out to a point */
function swell(u, v, b, F, sw, sm, sd, S) {
  var p = clamp(u / 0.4, 0, 1), X = Math.round(6 + 42 * p), z = u < 0.4 ? smooth01(p, 0, 0.4) : 1 - smooth01(u, 0.4, 0.5), HH = (10 + 9 * p + (b & 1) * 1.5) * z * v, B = 34 - 6 * p, rc = 2 + 8 * p * p, y, x, s, l, r, c, n = Math.round(HH), q; if (HH < 1) return;
  for (y = 0; y < n; y++) { s = (y + 0.5) / n; l = Math.round(X - B * Math.pow(1 - s, 0.62) * (1 - 0.35 * s) + rc * Math.pow(s, 5) * 0.75 + (s > 0.4 && hsh(y * 2.7 + b) > 0.6 ? 1 : 0)); r = Math.round(X + 4 - 5.5 * Math.sin(Math.min(1, s * 1.25) * PI) + rc * Math.pow(s, 2.6)); c = Math.round(3 + 3.5 * p * (1 - s * 0.6));
    for (x = Math.max(4, l); x <= r && x < 68; x++) { q = x - l; mp(x, 55 - y, s > 0.86 && (r - x < 5 || q < 3) || q < (s > 0.6 ? 2 : s > 0.2 ? 1 : 0) ? F : r - x < c ? (r - x === 0 && s < 0.6 ? sm : sd) : s > 0.62 ? sw : s > 0.3 ? sm : (x + y & 3) || s > 0.2 ? sm : sd); } }
  /* the point drops forward, the wind blows its edge off */
  if (p > 0.5 && n > 6) { x = Math.round(X + rc); y = 55 - n; mp(x + 1, y + 2, F); mp(x + 2, y + 3, F); if (p > 0.8) { mp(x + 1, y + 3, F); mp(x + 2, y + 4, F); mp(x + 3, y + 5, F); } for (q = 0; q < 6; q++) { s = (u * 14 + q * 0.19) % 1; mp(x - 3 + q * 0.6 + s * 9, y - s * 3 - (q & 1), F, 0.95 - s * 0.5); } }
  for (x = -3; x < 9; x++) mp(X + x, 54, F); S.lift = clamp(1 - Math.abs(X - 42) / 20, 0, 1) * HH * 0.62;
}
/* it strikes: a dense foot along the edge and a fan of torn plumes that lean with the wind; three kinds of burst.
   plume: foot, height, half width, lean, delay */
var PL = [
  [[-12, 9, 2.4, 3, 0.12], [-7, 15, 2.6, 4, 0.06], [-2, 19, 2.6, 5, 0.02], [4, 27, 3, 8, 0], [9, 16, 2.3, 7, 0.07], [13, 9, 2, 6, 0.14]],
  [[-13, 13, 2.4, 2, 0.05], [-8, 25, 3, 6, 0], [-3, 16, 2.2, 6, 0.08], [2, 20, 2.6, 8, 0.05], [7, 11, 2, 7, 0.12], [11, 15, 2.3, 7, 0.1], [15, 7, 1.8, 5, 0.18]],
  [[-10, 8, 2.2, 3, 0.1], [-6, 13, 2.2, 3, 0.07], [0, 23, 2.8, 9, 0], [5, 29, 2.6, 6, 0.08], [10, 12, 2.4, 8, 0.05]]];
function burst(tt, v, b, F, G, E) {
  var A = PL[(b % 3 + 3) % 3], i, j, y, x, p, T, h, s, c, w0, a, z, H0, th, n, e;
  for (i = 0; i < A.length; i++) {
    p = A[i]; T = tt - p[4]; if (T <= 0 || T > 1.5) continue; H0 = p[1] * v * (0.92 + 0.16 * hsh(b * 3.7 + i)); a = Math.min(1, T / 0.42); h = H0 * (1 - (1 - a) * (1 - a)); if (T > 0.6) h *= 1 - Math.pow((T - 0.6) / 0.9, 2) * 0.8; th = clamp((T - 0.42) / 0.85, 0, 1);
    for (y = 0; y < h; y++) {
      s = y / h; c = 53 + p[0] * 1.16 + p[3] * Math.pow(y / H0, 1.5) * (0.8 + 0.5 * th); w0 = p[2] * 0.86 * Math.pow(1 - s, 0.7) * (1 - 0.3 * th) + 0.35; n = hsh(y * 1.7 + i * 9.1 + b * 5.3); e = hsh(y * 2.9 + i * 4.3 + b); 
      var l = Math.round(c - w0 - (n > 0.6 ? 1 : 0) - (s < 0.4 ? Math.round((0.4 - s) * 9 * n) : 0)), r = Math.round(c + w0 * 0.8 + (e > 0.76 && s > 0.4 ? 1 : 0));
      for (x = l; x <= r; x++) { z = N1((x + y * 0.5) * 0.41 + i * 3.3 + b); if (s > 0.62 && n > 0.8 && x > l) continue; if (th > 0 && z < th * (0.35 + 0.85 * s) + (hsh(x * 3.1 + Math.floor((y + tt * 26) / 3) * 1.9) - 0.5) * 0.3 * th) continue; a = (x - l + 0.5) / (r - l + 1); mp(x, 55 - y, a > 0.78 && r - l > 1 ? E : a > 0.56 && r - l > 2 ? G : F); }
    }
    /* the tip tears into single drops */
    for (j = 0; j < 4; j++) { z = T - 0.16 - j * 0.07; if (z < 0 || z > 1.1) continue; x = 53 + p[0] * 1.16 + p[3] * 0.7 + (hsh(i * 5 + j * 2.3 + b) - 0.35) * 5 + z * (7 + 7 * hsh(i + j * 7.7 + b)); y = 55 - H0 * (0.72 + 0.12 * j) - z * 24 + z * z * 48; if (y > 55) continue; mp(x, y, F); if (j & 1) mp(x - 1, y - (z > 0.4 ? 1 : 0), G); }
  }
  /* what went up comes down in slanting streaks */
  for (i = 0; i < 24; i++) { T = tt - 0.55 - 0.65 * hsh(i * 3.9 + b); if (T < 0 || T > 0.85) continue; p = A[i % A.length]; s = 0.35 + 0.6 * hsh(i * 6.1 + b); x = 53 + p[0] * 1.16 + p[3] * s + (hsh(i * 2.7) - 0.4) * 6 + T * 11; y = 55 - p[1] * v * s + T * 5 + T * T * 34; for (j = 0; j < 4; j++) if (y - j < 56) mp(x - j * 0.45, y - j, j < 2 ? F : G, 1 - j * 0.16); }
  /* the foot */
  h = smooth01(tt, 0, 0.18) * (1 - smooth01(tt, 0.75, 1.7)) * v; if (h > 0.03) for (x = 37; x < 71; x++) { z = 1 - Math.pow((x - 54) / 17.5, 2); n = Math.round(h * (1.3 + 3.4 * Math.max(0, z) * (0.45 + 0.75 * hsh((x >> 1) * 1.37 + b)) + (hsh(x * 2.3 + b * 7) > 0.7 ? 1.4 : 0))); for (y = 0; y < n; y++) mp(x + (y >> 2), 55 - y, y > 0 || n < 3 ? F : G); }
}
/* and runs off the stones as one sheet */
function sheet(k, S, Q) {
  var v = S.bv || 0, b, u, F, G, y, z, a, x1; if (S.sea < 1.32 || S.br === undefined) return; b = Math.floor(S.br); u = S.br - b; u = u < 0.3 ? u + 1 : u; if (u < 0.44) return; z = u < 0.62 ? smooth01(u, 0.44, 0.62) : 1 - smooth01(u, 0.72, 1.28); if (z < 0.03) return; z *= v; F = mix(k.foam, '#ffffff', 0.3); G = mix(F, Q[8], 0.42); var W0 = mix(Q[15], Q[8], 0.55);
  for (y = 0; y < 8; y++) { a = z * (1 - y * y / 90) * 8.6 - y; if (a <= 0) continue; x1 = 34 + (26 + 7 * (1 - y / 8)) * Math.min(1, z * 1.15) + (N1(y * 0.83 + b) - 0.5) * 13; b = 31 + y * 0.6 + (1 - z) * 7 + N1(y * 0.71 + 3) * 7; ml(b, 55 + y, Math.max(0, Math.round(x1 - b)), u < 0.78 ? (a < 1.6 ? F : y < 3 ? F : G) : a < 1.4 ? F : W0); b = Math.floor(S.br); }
}
/* ---------- rain, hail, sleet, snow: one pool ---------- */
/* ---------- rain, hail, sleet, snow: one pool ---------- */
var LN = -1;
function wet(x, y) { return x > 73 && y < 56; }
/* what a drop meets on its way down: a roof, a step, the water, the stones */
function land(x) {
  var r = Math.random(), i; LN = -1; if (x > 73) return r < 0.72 ? 33 + Math.random() * 22 : 57 + Math.random() * 6;
  if (x > 40 && r < 0.62) for (i = Math.floor(Math.random() * 9), r = 0; r < 9; r++, i = (i + 1) % 9) if (x >= ST[i][3] && x <= ST[i][4]) { LN = i; return ST[i][0]; }
  if (x > 52) return 35; if (x > 36) return x > 41 && x < 47 ? 13 : 17; if (r < 0.62 && Math.abs(x - DX) < 15) return DY + 14.3 - Math.sqrt(Math.max(0, DR * DR - (x - DX) * (x - DX))) - 1; return 36 + x * 0.24 + Math.random() * 6;
}
function fall(k, S) {
  var I = S.I, i, q, n = 170, sl, x, y, j, A = S.dp, to = [0, 0, 0, 0, 0, 0], g; if (S.ct > 2.6) { if (S.on === 5) to[0] = 0.4; if (S.on === 6) to[1] = 0.95; if (S.on === 7) to[2] = 0.36; if (S.on === 8) to[3] = 0.42; if (S.on === 9) to[4] = 0.4; if (S.on === 11) to[5] = 0.7; }
  for (i = 0; i < 6; i++) I[i] = to[i] > I[i] ? Math.min(to[i], I[i] + k.dt * (0.012 + I[i] * 0.45)) : Math.max(to[i], I[i] - k.dt * (0.02 + I[i] * 0.4)); var sum = Math.min(1, I[0] + I[1] + I[2] + I[3] + I[4] + I[5]);
  if (!A) { A = S.dp = []; for (i = 0; i < n; i++) A.push({ k: -1, w: 0, f: i % 3 ? 1 : 0.7 }); S.sp = []; if (S.ct > 90) { for (i = 0; i < 6; i++) I[i] = to[i]; for (i = 0; i < n; i++) pick(A[i], 1); } }
  function pick(q, warm) { var r = Math.random(), z = 0, m; q.k = -1; for (m = 0; m < 6; m++) { z += I[m]; if (r < z) { q.k = m; break; } } q.w = Math.random() * 0.9; if (q.k < 0) return; q.y = warm ? Math.random() * 60 : -2 - Math.random() * 26; q.s = [0.16, 0.02, 0.1, 0.24, 0.3, -0.62][q.k]; var X = Math.random() * 128; q.l = land(X); q.n = LN; q.x = X - q.s * (q.l - q.y); q.b = 0; q.h = Math.random() * 6; q.v = [66, 104, 74, 52, 6.5, 92][q.k] * (0.85 + Math.random() * 0.3) * (q.k === 4 ? 0.8 + q.f * 0.3 : 1); }
  var c1 = nq(k, '#f4faff'), c2 = nq(k, '#b4ccec'), cs = k.wt, hs = mix(k.wt, nq(k, '#5c84cc'), 0.55); if (k.dw < 1) c1 = mix(c1, '#c4d8f8', 0.5 * (1 - k.dw));
  for (i = 0; i < n; i++) { q = A[i]; if (q.k < 0) { q.w -= k.dt; if (q.w < 0 && sum > 0.004) pick(q); continue; }
    if (q.b) { q.vy += 95 * k.dt; q.y += q.vy * k.dt; q.x += q.s * k.dt; g = q.st ? ST[Math.min(8, q.n)][0] : q.l; if (q.y > g) { q.y = g; q.b++; if (q.st && ++q.n > 8) q.st = false; q.vy = q.st ? -19 : -14 / Math.min(3, q.b); if (q.b > (q.n > 0 ? 9 : 3)) { q.k = -1; continue; } } rect(q.x, q.y - 1, 2, 2, cs); hl(q.x, q.y, 2, hs); continue; }
    q.y += q.v * k.dt; sl = q.s; q.x += q.v * sl * k.dt;
    if (q.y >= q.l) { if (q.k === 2) { if (wet(q.x, q.l)) { S.sp.push([q.x, q.l, 0, 0]); pick(q); if (q.k >= 0) q.y = -2 - Math.random() * 20; continue; } q.st = q.n >= 0; q.b = 1; q.y = q.l; q.vy = -20 - Math.random() * 12; q.s = q.st ? 1.5 + Math.random() * 3 : Math.random() * 24 - 12; continue; } if (q.k !== 4 && S.sp.length < 46 && !(q.k === 5 && wet(q.x, q.l))) S.sp.push([q.x, q.l, 0, q.k]); pick(q); if (q.k >= 0) { var ny = -2 - Math.random() * 20; q.x -= q.s * (q.y - ny) * 0; q.x = q.x + q.s * (ny - q.y); q.y = ny; } continue; }
    x = q.x; y = q.y; if (q.k === 4) { x = Math.round(x + Math.sin(k.t * 0.9 + q.h) * 1.8); y = Math.round(y); if (q.f === 1) rect(x, y, 2, 2, cs); else px(x, y, cs); continue; } if (q.k === 2) { rect(x, y, 2, 2, cs); continue; }
    if (q.k === 3) { if (i & 1) { px(x, y, cs); px(x + 1, y, cs); px(x, y + 1, c2); } else for (j = 0; j < 3; j++) px(x - j * sl, y - j, c2, 0.9 - j * 0.2); continue; }
    var L = [4, 9, 0, 0, 0, 6][q.k] - (q.f < 1 ? 2 : 0); for (j = 0; j < L; j++) px(x - j * sl, y - j, j < 2 && q.f === 1 ? c1 : c2, (q.f < 1 ? 0.55 : 0.9) * (1 - j / L * 0.6)); }
  for (i = S.sp.length - 1; i >= 0; i--) { q = S.sp[i]; q[2] += k.dt * 3.6; if (q[2] > 1) { S.sp.splice(i, 1); continue; } var f = q[2]; if (wet(q[0], q[1])) { hl(q[0] - 1 - f * 2, q[1], 2, c1, 0.7 * (1 - f)); hl(q[0] + f * 2, q[1], 2, c1, 0.7 * (1 - f)); } else { px(q[0] - 1 - f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); px(q[0] + 1 + f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); } }
}
function heavens(k, S, Q, lf, gq, am) {
  var w = S.w, t = k.t, x, y, i, h, q, v;
  var hz = Q[2], bow = smooth01(S.bw, 0, 1) * clamp(k.dw * 2 - 0.8, 0, 1); for (y = 0; y < 31; y++) row(y, g3([Q[0], Q[1], Q[2]], y / 30));
  var clr = w[0] + w[1] + w[2] + w[7] * 0.7 + w[10] * 0.5; if (k.nW > 0.02) { k.storm = k.rain = k.snow = k.cloudy = false; wStars(k, 0, 28, 40, 23, clr * k.nW); }
  v = (k.k1 + w[4] * 0.7 * k.uW) * (1 - smooth01(S.w[10], 0, 0.5)); if (v > 0.02) { q = mix('#ffb060', Q[6], 0.3); halo(82, 28, 46, q, 0.4 * v); halo(82, 28, 16, q, 0.6 * v); disc(82, Math.round(27 + 12 * k.nW), 5, '#fff2c0', clamp((v - 0.52) * 3, 0, 1)); }
  v = w[4] * k.dw; if (v > 0.02) { halo(88, 14, 26, '#fff4d0', 0.5 * v); disc(88, 14, 5, '#fffcee', 0.75 * v); }
  v = (w[0] + w[1] + w[2] + w[4] * 0.7 + w[7] * 0.8 + w[10] + w[9] * 0.25) * k.nW * (1 - smooth01(S.w[10], 0, 0.5)); if (v > 0.02) { x = 77; y = Math.round(9 + 26 * (1 - k.nW)); halo(x, y, 26, '#8ca4e8', 0.5 * v); if (w[4] > 0.05) halo(x, y, 40, '#a8bce8', 0.4 * w[4] * k.nW); disc(x, y, 4, '#fbf4dc', v); rect(x - 2, y - 1, 2, 2, '#d8d4cc', v); px(x + 1, y + 2, '#d8d4cc', v); }
  /* the clouds */
  cshade(S, ramp([Q[3], Q[4], Q[5], Q[6]]), lf, am, C(gq));
  /* the shower trails its curtain over the sea */
  v = w[7]; if (v > 0.03) for (x = 44; x < 104; x++) { h = clamp((N1(x * 0.09 + t * 0.03) - 0.25) * 1.6, 0, 1) * clamp((x - 44) / 8, 0, 1) * clamp((104 - x) / 8, 0, 1); for (y = 17; y < 31; y++) px(x - (y - 17 >> 2), y, k.wt, v * h * 0.5); }
  /* a bow stands over the bay, only after a wet spell */
  if (bow > 0.02) { var RQ = ['#ff6464', '#ffac48', '#fff080', '#68e8a0', '#58b4ff', '#b088f4'].map(C); for (y = 3; y < 30; y++) for (x = 50; x < 112; x++) { var rd = Math.sqrt((x - 100) * (x - 100) + (y - 44) * (y - 44)); if (rd < 40 && rd >= 32) px(x, y, RQ[Math.min(5, (40 - rd) / 8 * 6 | 0)], 0.62 * bow * clamp((112 - x) / 12, 0, 1) * Math.min(1, (40 - rd) * 1.2, (rd - 31.4) * 1.2)); } }
  if (S.sfr.on) STORMF.draw(S.sfr, fb, W, H, [k.dw, k.uW, k.nW], [Q[0], Q[1], Q[2]], null, null);
  /* the island across the water, a white village at its foot */
  q = mix(Q[14], hz, 0.25 + 0.6 * w[4]); for (x = 88; x < W; x++) { v = (x - 88) / 56; h = Math.round(Math.sin(v * PI) * 3 + N1(x * 0.13 + 4) * 3.4 * Math.sin(v * PI) + 0.4); if (h > 0) { vl(x, 30 - h, h, q); if (S.cov > 0.6 && h > 3) px(x, 30 - h, mix(q, k.sc, 0.7)); } } [[113, 28], [117, 28], [119, 29], [123, 29], [100, 29]].forEach(function (p, n) { hl(p[0], p[1], 2, mix(mix(q, nq(k, '#ffffff'), 0.7 * (1 - w[4])), '#ffd070', S.win[1] * (1 - k.dw) * (1 - w[4] * 0.8))); });
}
var SUN9 = [1, 0.9, 1, 0.12, 0, 0, 0, 1, 0.05, 0.6, 0.75, 0.3], MOO9 = [1, 0.9, 1, 0.1, 0, 0, 0, 0.9, 0, 0.4, 0.8, 0], SEA = [0.35, 0.45, 1.15, 0.3, 0.1, 0.5, 0.8, 0.6, 0.55, 0.3, 0.12, 2.1], FF = [0.12, 0.15, 0.75, 0.05, 0, 0.12, 0.3, 0.3, 0.15, 0.05, 0, 1], FWS = [0, 0, 0, 0, 0, 0.36, 1, 0.05, 0.14, 0, 0, 0.55];
/* petals: 0 out to sea on a land wind or past us in a storm; 1 from the wall down the steps, step by step */
var PC = ['#ff70b0', '#ff94c4', '#f0509c'];
function petals(k, S) {
  var P = S.leaf, w = S.w, i, q, v = Math.max(w[2], w[11]), g, x, y, s = S.wd; S.pt -= k.dt; S.puff += ((S.pt < 0 && S.pt > -4 && S.on < 4 ? 1 : 0) - S.puff) * Math.min(1, k.dt * 1.5); if (S.pt < -4) S.pt = 9 + hsh(k.t * 1.3) * 5;
  if (v > 0.4 && P.length < 15 && Math.random() < k.dt * 4) P.push({ x: Math.random() * 40 + 1e-9, y: 38 + Math.random() * 10, h: Math.random() * 6, c: Math.random() * 3 | 0, m: 0, n: -1, v: 0.8 + Math.random() * 0.5 });
  if (v < 0.4 && w[4] < 0.5 && S.fw < 0.3 && P.length < 13 && Math.random() < k.dt * (0.55 + 3.4 * S.puff) * (S.on < 4 || S.on === 10 ? 1 : 0)) P.push({ x: 26 + Math.random() * 14 + 1e-9, y: 40 + Math.random() * 4, h: Math.random() * 6, c: Math.random() * 3 | 0, m: 1, n: -1, v: 0.8 + Math.random() * 0.5 });
  for (i = P.length - 1; i >= 0; i--) { q = P[i]; q.h += k.dt;
    if (q.m === 0) { q.x += k.dt * 36 * s * q.v; q.y += k.dt * (Math.sin(q.h * 2.1) * 7 - 3.4 * Math.abs(s)); if (q.x > 131 || q.x < -3 || Math.abs(s) < 0.12) { if (Math.abs(s) < 0.12) q.m = 2; else { P.splice(i, 1); continue; } } }
    else if (q.m === 2) { q.x += k.dt * 3; q.y += k.dt * 9; if (q.y > 63) { P.splice(i, 1); continue; } }
    else { g = clamp((q.y - 40) / 22, 0, 1); q.x += k.dt * q.v * (g < 0.08 ? 9 : 5 + 7 * g) * (0.75 + 0.5 * Math.sin(q.h * 1.7)); q.y += k.dt * q.v * (3.2 + Math.sin(q.h * 3.1) * 2.6 + g * 2); if (q.y > 63.5) { P.splice(i, 1); continue; } }
    x = Math.round(q.x); y = Math.round(q.y + (q.m ? 0 : Math.sin(q.x * 0.09 + q.h) * 2)); rect(x, y, 2, Math.sin(k.t * 4 + q.h * 2) > 0 ? 1 : 2, nq(k, PC[q.c])); }
}
function gulls(k, S) {
  var i, v, n, on = S.on, h, x, y, q, w = S.w, t = k.t; for (i = 0; i < 2; i++) { v = S.gu[i]; n = S.td < 2 && (on < 4 || on === 9 || on === 7) ? 1 : 0; if (v === undefined) v = n; S.gu[i] = v = clamp(v + k.dt * (n ? (S.ca > 4 || v > 0.5 ? 0.12 : 0) : -0.16), 0, 1); if (v <= 0) continue; h = t * (0.3 + i * 0.07) + i * 2.6; x = Math.round(90 + Math.cos(h) * (24 - i * 6) + (1 - smooth01(v, 0, 1)) * (i ? 70 : 90)); y = Math.round(24 + Math.sin(h * 2) * 3 - i * 4); n = Math.sin(t * 5 + i * 2) > 0 || Math.sin(h * 2) > 0.4 ? -1 : 1; q = nq(k, k.dw > 0.5 ? '#54689c' : '#50588c'); hl(x - 1, y, 3, q); hl(x - 3, y + n, 2, q); hl(x + 2, y + n, 2, q); }
}
function puddles(k, S, Q) {
  var v, q, h; S.pu += (S.fw - S.pu) * Math.min(1, k.dt * 0.2); v = clamp(S.pu * 3, 0, 1); if (v < 0.05) return; q = mix(Q[2], Q[8], 0.6); PUD.forEach(function (p, n) { h = Math.round(p[2] * clamp(v * 1.5 - n * 0.1, 0, 1)); if (h > 1) { hl(p[0] - h, p[1], h * 2, q, 0.85); hl(p[0] - h + 2, p[1] + 1, h * 2 - 4, q, 0.7); if (S.w[8] > 0.3) { hl(p[0] - h - 1, p[1], 3, k.sc, S.w[8]); hl(p[0] + h - 2, p[1] + 1, 3, k.sc, S.w[8]); } } });
}
var PUD = [[90, 60, 6], [98, 58, 4], [124, 61, 5]];
/* the shadow of a cloud goes over town and water */
function passing(k, S, q, v) {
  var x, y, h, i, j, q0 = q[0], q1 = q[1], q2 = q[2]; for (y = 17; y < H; y++) for (x = 0; x < W; x++) { h = Math.abs(x + (y - 48) * 0.5 - S.shx) / 30; if (h > 1.12) { if (x + (y - 48) * 0.5 > S.shx) break; continue; } i = y * W + x; if (y < 31 && !TM[i] && Math.abs(x - DX) > dw9(Math.min(13, y - 17))) continue; j = i * 3; h = (1 - smooth01(h, 0.84, 1.12)) * 0.5 * v; fb[j] += (q0 - fb[j]) * h; fb[j + 1] += (q1 - fb[j + 1]) * h; fb[j + 2] += (q2 - fb[j + 2]) * h; }
}
/* colours of the hour */
function colours(k, w) { var Q = [], i, j, n, q0, q1, q2, a, d = k.dw, u = k.uW, m = k.nW; for (j = 0; j < 16; j++) { q0 = q1 = q2 = 1e-7; for (i = 0; i < 12; i++) if ((a = w[i]) > 0.002) { var A = PD[i][j], B = PU[i][j], D = PN[i][j]; q0 += a * (A[0] * d + B[0] * u + D[0] * m); q1 += a * (A[1] * d + B[1] * u + D[1] * m); q2 += a * (A[2] * d + B[2] * u + D[2] * m); } Q[j] = [q0, q1, q2]; } return Q; }
var CV = [0, 0, 0, 0, 0, 0, 0, 0.2, 0.42, 1, 0, 0], SMK = [0, 0, 0, 0.8, 0.4, 0.7, 0, 0, 0.8, 1, 0, 0], SHU = [0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 1];
function start(k, c, on) {
  var S = c.st.ss10 = { on: on, w: new Float64Array(12), v: new Float64Array(12), ct: 99, ca: 99, up: 1e-9, el: k.el, cov: CV[on] + 1e-9, fw: FWS[on] + 1e-9, I: [0, 0, 0, 0, 0, 0], b: [], sea: SEA[on], ff: FF[on], q: 3 + 1e-9, wd: 1e-9, shx: 60.5, bt: -1, bw: 1e-9, hold: 75, wet: 1e-9, leaf: [], ln: 3, lt: 1e-9, lx: 86, ly: 20, win: [0, 0], lp: [0, 0, 0, 0], bl: 1e-9, gu: [], fx: 104.5, fd: 1e-9, wt: 1e-9, wake: 1e-9, shut: SHU[on] + 1e-9, smk: SMK[on] + 1e-9, ice: on === 8 ? 1 : 1e-9, slab: 1e-9, slt: 5, ba: 1e-9, sway: 1e-9, pt: 2, puff: 1e-9, pu: FWS[on] + 1e-9, lift: 1e-9, fr: 0 }, i, v;
  S.slab = 0; for (i = 0; i < 12; i++) S.w[i] = S.v[i] = i === on ? 1 : 0; S.wd = S.w[2] - S.w[11] * 1.1; S.ba = Math.max(S.w[2] * 0.34, S.w[11] * 0.62); if (!FE[on]) S.fx = 999; S.td = k.el > 0.36 ? 0 : k.el > -0.12 ? 1 : 2;
  S.need = S.td > 0 || on === 5 || on === 6 || on === 11 || on === 8; if (S.need) { S.win = [1, 1]; S.lp = [1, 1, 1, 1]; } S.bl = S.td ? 1 : 0;
  for (i = 0; i < 3; i++) { v = BA[on][S.td][i]; S.b[i] = { x: (v === null ? HB : typeof v === 'number' ? v : (v[0] + v[1]) / 2 + [6, -6, 0][i]) + 1e-9, g: i === 1 ? -1 : 1, f: i === 1 ? -1 : 1, v: 1e-9, s: v === null || typeof v === 'number' ? 1e-9 : v[3] }; }
  S.kb = new Uint8Array(W * 31 * 3); S.sb = new Uint8Array((W - XA) * 26 * 3); return S;
}
function advance(k, S, on) {
  var i, v, w = S.w, e = 1 - Math.exp(-k.dt * 0.5), td, dt = k.dt; if (S.on !== on) { S.on = on; S.ct = 0; S.ca = 0; } S.ct += dt; S.ca += dt;
  for (i = 0; i < 12; i++) { S.v[i] += ((i === on ? 1 : 0) - S.v[i]) * e; w[i] += (S.v[i] - w[i]) * e; }
  S.el += (k.el - S.el) * (1 - Math.exp(-dt * 0.35)); k.el = S.el; td = k.el > (S.td === 0 ? 0.32 : 0.4) ? 0 : k.el > (S.td === 2 ? -0.08 : -0.16) ? 1 : 2; if (td !== S.td) { S.td = td; S.ca = 0; }
  k.dw = clamp((k.el - 0.12) / 0.5, 0, 1); if (k.dw > 0.996) k.dw = 1; if (k.dw < 0.004) k.dw = 0; k.nW = k.dw > 0 ? 0 : 1 - clamp((k.el + 0.4) / 0.5, 0, 1); if (k.nW > 0.996) k.nW = 1; k.uW = 1 - k.dw - k.nW;
  k.lx = -0.72 * k.dw + 0.6 * k.uW - 0.7 * k.nW; k.ly = -0.7 * k.dw + 0.2 * k.uW - 0.35 * k.nW; S.up += dt * (0.035 + w[2] * 0.05 + w[11] * 0.05);
  function go(n, to, r, d) { if (S.ct > (d || 0)) S[n] += clamp(to - S[n], -r * dt, r * dt); }
  go('cov', CV[on], 0.075, on > 6 && on < 10 ? 5 : 2.5); go('fw', FWS[on], 0.09, on === 5 || on === 6 || on === 11 || on === 8 ? 4.5 : 3); go('sea', SEA[on], 0.16); go('ff', FF[on], 0.1); go('smk', SMK[on], 0.12, 3); go('shut', SHU[on], 0.45, 3.5); go('ice', on === 8 ? 1 : 0, 0.07, 5); S.wd += (w[2] - w[11] * 1.1 - S.wd) * Math.min(1, dt); S.sway += dt * (1.2 + 2.4 * Math.abs(S.wd) + S.puff * 1.4);
  S.need = td > 0 || on === 5 || on === 6 || on === 11 || on === 8;
  /* one lamp after the other */
  for (i = 0; i < 4; i++) { v = S.need && S.ca > 3 + i * 2.2; S.lp[i] = clamp(S.lp[i] + dt * (v ? 0.8 : S.need ? 0 : -0.5), 0, 1); } for (i = 0; i < 2; i++) S.win[i] = clamp(S.win[i] + dt * (S.need && S.ca > 5 + i * 3 ? 0.5 : S.need ? 0 : -0.4), 0, 1); S.bl = clamp(S.bl + dt * (td || w[11] > 0.5 ? S.ca > 8 ? 0.4 : 0 : -0.3), 0, 1);
  S.shx += dt * 5.4; if (S.shx > 176) S.shx = -40; if (w[1] < 0.02 && !S.fresh) S.shx = -40;
}
W3.add({ id: 'seasidesteps', name: 'Seaside Steps', how: 'A white island town on a brilliant bay: a blue dome, a bell arch and a wall of bougainvillea, and white steps that wind down to a tiny harbour. Clear: light from the water plays on the walls, petals drift down the steps, a ferry crosses and its wake rocks the moored boats. Partly: cloud shadows travel over town and sea. Windy: the bell swings and petals stream out to sea. Fog: the foot of the steps is gone and a great ship glides by. Rain trickles down the steps, a downpour makes a cascade of them, hailstones hop down them. Sleet hangs icicles on the eaves; snow lies on the dome and slides off in slabs. Lightning is far out over the sea. Storm: waves break over mole and quay. At dusk the sun goes into the bay and the lanterns are lit one by one; at night the moon, the lamps and the boats',
  ev: [
    { id: 'dolphins', mean: 700, dur: 9, night: true, ok: function (q) { return !q.storm; }, draw: function (e, q) { for (var n = 0; n < 2; n++) { var p = (e.p * 1.25 - n * 0.14) * 2, h = p - Math.floor(p); if (p < 0 || p > 2) continue; var x = 79 + (p + n * 0.1) * 8, y = 41 + n * 2 - Math.sin(h * PI) * 6, i, sl = Math.cos(h * PI), w = q.night ? '#9aa8ec' : q.dusk ? '#54488c' : '#2a5a9c'; if (h < 0.1 || h > 0.9) { er(Math.round(x) - 2, 41 + n * 2, 5, 1, '#ffffff', 0.7); continue; } for (i = -4; i <= 4; i++) er(Math.round(x + i), Math.round(y - i * sl * 0.8 + i * i * 0.12), 1, Math.abs(i) > 2 ? 1 : 2, w); ep(Math.round(x) - 1, Math.round(y) - 1, w); } } },
    { id: 'geese', mean: 600, dur: 16, noNight: true, ok: function (q) { return !q.storm; }, draw: function (e, q) { for (var i = -3; i <= 3; i++) { var X = Math.round(136 - e.p * 72 + Math.abs(i) * 4), Y = Math.round(21 + i * 1.6 - e.p * 3), d = Math.sin(e.tt * 5 + i) > 0 ? -1 : 1, sc = sil(q); er(X - 1, Y, 2, 1, sc, 0.8); ep(X - 2, Y + d, sc, 0.8); ep(X + 1, Y + d, sc, 0.8); } } }
  ],
  draw: function (c, o) {
  var k = wk(c, o), t = k.t, S = c.st.ss10, y, i, q, v, on = o.page && IX[o.page] !== undefined ? IX[o.page] : k.storm ? 11 : k.snow ? 9 : k.rain ? 5 : k.cloudy ? 3 : o.wind >= 20 ? 2 : 0, fresh = !S, w; k.fl = 0; town();
  if (!S) S = start(k, c, on); S.fresh = fresh; advance(k, S, on); w = S.w;
  var Q = colours(k, w);
  k.k1 = k.k2 = 1e-9; for (i = 0; i < 12; i++) { k.k1 += w[i] * SUN9[i] * k.uW; k.k2 += w[i] * MOO9[i] * k.nW; } k.gold = mix('#ffd488', Q[6], 0.4); k.A1 = mix(mix(Q[13], Q[3], 0.4), '#1c2038', 0.15); k.A2 = mix(mix(Q[11], Q[5], 0.4), '#4c64b0', 0.4); k.b1 = 1.04; k.b2 = 0.76 + 0.1 * w[9]; k.wl = 0; k.tc = {}; k.wt = T3(k, '#ffffff', '#fff0e4', '#d4e2ff'); k.sc = T3(k, '#ffffff', '#ffe8e0', '#d4e4ff'); k.sc = mix(k.sc, Q[12], 0.25); k.hz = Q[2]; k.sq = Q[7]; k.foam = mix(Q[10], '#ffffff', 0.35 * k.dw); k.shq = mix(Q[13], '#404c74', 0.5 * k.dw + 0.3); k.Q = [];
  cfield(S, k);
  S.ln -= k.dt; if (S.ln < 0 && (on === 11 && w[11] > 0.8)) { S.lt = 1; S.ln = 5.6 + Math.random() * 3; S.lx = on === 10 ? 74 + Math.random() * 24 : 70 + Math.random() * 40; S.ly = on === 10 ? 14 + Math.random() * 11 : 6 + Math.random() * 12; } S.lt = Math.max(0, S.lt - k.dt * 0.62); var lf = Math.pow(Math.sin(S.lt * PI), 2) * (w[11] * 0.7), gq = mix('#fff0c8', '#f4dcff', k.nW), am = 0;
  var sf = S.sfr || (S.sfr = STORMF.make({ id: 'seasidesteps', x0: 0, x1: 128, y1: 31, top: 1, base: 23, ground: 30, size: 'wide', free: [62, 122], light: -1, from: 1 })); STORMF.step(sf, w[10], k.t); if (sf.flash > lf) { lf = sf.flash; S.lx = sf.fx; }
  if (on === 5 || on === 6) { S.wet = Math.min(10, S.wet + k.dt); S.bt = -1; } else if (on > 1 || k.nW > 0.05) { S.wet = 0; S.bt = -1; } else { if (S.wet >= 9) { S.bt = 0; S.hold = 65 + Math.random() * 20; } S.wet = 0; } if (S.bt >= 0) { S.bt += k.dt; if (S.bt > S.hold + 9) S.bt = -1; } S.bw = clamp(S.bw + k.dt * (S.bt > 4 ? 0.17 : on < 2 ? -0.1 : -0.35), 0, 1);
  S.fr++;
  if (fresh || S.fr & 1) { heavens(k, S, Q, lf, gq, am); keep(S.kb, 0, 0, W, 31); } else keep(S.kb, 0, 0, W, 31, 1);
  /* the bay */
  S.q += k.dt * (0.05 + 0.07 * k.wf + 0.02 * S.sea); if (fresh || !(S.fr & 1)) { sea(k, S, Q); keep(S.sb, XA, 30, W - XA, 26); } else keep(S.sb, XA, 30, W - XA, 26, 1);
  if (w[10] > 0.05 && lf > 0.02) for (y = 31; y < 44; y++) hl(S.lx - 5 + Math.round(Math.sin(y * 2.1) * 2), y, 10, gq, lf * 0.4 * (1 - (y - 31) / 14));
  boats(k, S, 0); ferry(k, S); boats(k, S, 1);
  shades(k, S, Q, lf, gq);
  var fq = mix(Q[2], '#ffffff', 0.1 * k.dw); smoke(k, S);
  if (w[4] > 0.02) fog(k, fq, w[4], 1, 50, W, 24, 56, 3); ship(k, S, w[4]); mole(k, S); if (w[4] > 0.02) fog(k, fq, w[4] * 0.5, 1, 74, W, 24, 56, 5);
  boats(k, S, 2); if (S.sea > 1.31) molewave(k, S, Q); breaker(k, S, Q); moored(k, S);
  lay(TT, k.L, S.cov * 1.35, k.sc);
  v = (w[0] + w[1] * 0.8 + w[2] * 0.7 + w[7] * 0.6 + w[9] * 0.35 + w[10] * 0.3); if (v > 0.03) nets(k, C(k.dw > 0 ? mix('#ffffff', k.gold, k.uW * 0.8) : mix(k.gold, '#e0ecff', k.nW)), v * (0.75 * k.dw + 0.6 * k.uW + 0.34 * k.nW) * (1 + S.wake * 0.2), 1 + w[2] * 0.6);
  dome(k, S, lf, gq); slab(k, S); bell(k, S); windows(k, S);
  sheet(k, S, Q); puddles(k, S, Q); quay(k, S); cascade(k, S, Q); pots(k, S); bloom(k, S); spouts(k, S, Q); eaves(k, S, Q); lamps(k, S);
  v = w[1] * (1 - 0.5 * k.nW); if (v > 0.03) passing(k, S, mix(Q[3], Q[13], 0.5), v);
  if (w[4] > 0.02) { fog(k, fq, w[4], 2, 34, W, 38, 64, 11); fog(k, fq, w[4], 3, 0, 128, 50, 64, 23); }
  q = k.Q; k.Q = null; for (i = 0; i < q.length; i++) halo(q[i][0], q[i][1], q[i][2], q[i][3], q[i][4]);
  petals(k, S); gulls(k, S); fall(k, S);
} });
/* the open sea strikes the mole: half a beat after the quay */
function molewave(k, S, Q) {
  var v = clamp((S.sea - 1.3) * 1.6, 0, 1), z = (S.br || 0) + 0.5, b = Math.floor(z), u = z - b, F = mix(k.foam, '#ffffff', 0.4); if (v < 0.05 || u < 0.36 || u > 0.7) return; MX = 164; MY = -11; burst((u - 0.36) * 5.8, v * 0.72, b, F, mix(F, Q[8], 0.36), mix(F, Q[8], 0.68)); MX = 138; MY = 0;
}
