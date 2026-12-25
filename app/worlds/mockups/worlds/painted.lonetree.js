/* Lone Tree: one monumental old tree on a rise, a rolling plain with a brook behind it. Nobody about. Wind and rain come from the right. */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
function sp(s) { return s.split(' ').map(C); }
/* sky top, middle, horizon | cloud deep, shade, light, crest | field one, field two, far woods | hill light, middle, shade | leaves dark to light */
var PD = [
  '#3f8edc #8cc8f0 #fdf2d4 #a8c8ec #d0e4f6 #f2f8fc #ffffff #fadc84 #a8d8a0 #6ca4b8 #c8e878 #94d468 #58b07c #1c6c68 #2c9060 #58b850 #a0dc54 #ecf48c',
  '#5a9ce0 #a4d0ee #fdeccc #8494cc #b0bce4 #f4f0f4 #fff6dc #f8d47c #b0b8e4 #7494bc #dcec7c #a4d06c #64a888 #20646c #348868 #64b058 #b0d85c #f8f090',
  '#2c98d4 #70cce8 #e4f8ec #78b8d8 #b4e0f0 #f4fdff #ffffff #fce488 #94dcc0 #5ca4b0 #d4f488 #90dc84 #4cb490 #147068 #249868 #58c45c #b0ec6c #f4fcb0',
  '#a8b2c4 #c4cad2 #f0e6d8 #929cb0 #acb4c2 #c8ccd4 #dedee0 #e0cc94 #a4b8a8 #7c94a4 #b0c488 #90b084 #6c9484 #2c5c64 #44786c #6c9870 #98b47c #c8d098',
  '#ccd6e0 #dfe5e6 #f8eedc #c6d0da #d6dce2 #e8eaea #f6f2ea #ece4cc #d4dcd4 #c0ccd4 #c4d4b0 #a8c0a8 #90b0a8 #688c94 #7ca09c #98b4a4 #b4c8ac #d4dcbc',
  '#647ca4 #8ca4c0 #d4dcd4 #566c90 #6c84a4 #8ca0ba #b0c0cc #d0bc84 #84b0a0 #547c94 #94c07c #68a478 #44847c #1c4c5c #2c6c64 #4c9068 #7cb070 #b4cc8c',
  '#48746c #648e84 #9cbcac #3c645c #50786c #688c80 #8cac9c #a0b080 #6c9c8c #40706c #78ac7c #549078 #347470 #143f48 #215c58 #387c60 #609c68 #98bc84',
  '#2874cc #70b4e8 #e4f6f8 #5c78bc #90acdc #e0ecfc #ffffff #f8e094 #9cd4bc #5890b4 #c4ec98 #84cc88 #4ca08c #18606c #288468 #50ac60 #98d470 #e8f8b0',
  '#848c9c #a0a4ac #d0c8bc #6c7686 #848c9a #a0a6b0 #bcbec4 #b8b094 #90a49c #64788a #a4b494 #849c8c #647e84 #2c4c58 #446860 #66846c #90a484 #b8c4a4',
  '#8ca4d4 #b0c4e8 #f4e0e4 #8c9ccc #a8b8e0 #ccd6f0 #eceefa #e8e4ec #c8d8ec #8ca4c8 #ffffff #e0e8f8 #b4c4e8 #34546c #4c7478 #6c9080 #98ac8c #c8ccA4',
  '#6070b8 #b498c4 #ffdca0 #5c5898 #8474ac #c498bc #ffd8b8 #f4c888 #a8a4c4 #6c74a8 #c0cc88 #88ac90 #587c98 #203c68 #38606c #5c8c68 #98b464 #f4d884',
  '#54687c #789094 #f8dc88 #40506c #56667c #6c7c8c #98a4a4 #c8b470 #74a094 #44707c #a4bc6c #64946c #3c7070 #143c4c #205c58 #3c805c #70a05c #bcc474'].map(sp),
PU = [
  '#34589c #b0a4a0 #ffc860 #6c74a4 #b88c8c #f8b070 #ffe4a0 #f4b058 #a08c94 #5c6890 #f0c058 #9c9464 #4c6474 #1c3458 #34505c #5c7850 #b89c48 #ffd868',
  '#546cac #c498b4 #ffb89c #7c6ca4 #b8849c #f49c90 #ffd4b0 #f0a880 #a888ac #706494 #e8a480 #987c80 #545c80 #2c2c5c #4c4868 #806c64 #c88c64 #ffc48c',
  '#107080 #6cac94 #f4ec80 #3c7c88 #70a48c #d8c468 #fff4a0 #e4d060 #68a484 #2c7078 #d8dc64 #74a868 #2c7470 #0c4454 #1c6858 #4c8c4c #a4b848 #fcec70',
  '#646a80 #8c8a94 #f8bc8c #525a72 #6a6e84 #8e8890 #d0a49c #c09c88 #7c8490 #545e7a #a89c84 #788480 #505e70 #243850 #3c5058 #60705c #94885c #dcac74',
  '#b49ca8 #e0b8a8 #ffdcb4 #b8a4ac #ccb0ac #e8c8b4 #ffe4c4 #ecc4a4 #ccb0a8 #b49cac #d8bc98 #b8a49c #9c909c #686c8c #807c90 #a08c8c #c8a48c #f4cc9c',
  '#2c4870 #54708c #ccbc94 #243c60 #385474 #547088 #94989c #a49470 #5c7c84 #345878 #80a070 #4c7c70 #2c586c #102c4c #1c4854 #306454 #608054 #c4b878',
  '#184c50 #387464 #a0bc88 #164440 #245c54 #40746a #78a088 #80986c #44786c #205454 #6c9c68 #38785c #1c5458 #0c303c #164c4c #286850 #508858 #a8c078',
  '#1c4ca0 #6898c0 #fff098 #40508c #8080ac #f8c090 #fffae0 #f0cc7c #7ca4a4 #385c94 #dce07c #78a87c #346c80 #10345c #205c60 #447c50 #98a450 #fff090',
  '#4c5464 #706e78 #d8ac8c #3c4454 #525866 #74727c #a89890 #988878 #707880 #485464 #90907c #6c7874 #4c5c6c #202f44 #344850 #54645c #887c60 #ccac80',
  '#4c5ca8 #a898cc #ffc8b4 #6468ac #9c90c4 #e4b4c8 #ffe4d0 #e4bcc4 #a4a0d0 #6870b0 #ffe0d0 #b8b4e0 #7c84c4 #2c3868 #4c5470 #7c7470 #b89484 #ffd4a8',
  '#402c60 #a44c54 #ffa848 #34285c #643c64 #b85c5c #ffb878 #e08850 #80547c #4c3c70 #d49458 #7c6468 #443e6c #1c1c4c #383858 #645050 #a8704c #ffb45c',
  '#2c3c44 #5c6858 #f8c448 #26303c #38464e #505e5c #988c60 #b09850 #4c6c60 #2c4c54 #a4a454 #4c7454 #24505a #0c2838 #184040 #30604c #687c44 #dcb850'].map(sp),
PN = [
  '#101c54 #20408c #5c84c0 #30488c #4c6cb0 #88a8dc #dce8ff #6480b0 #4c78b0 #284c88 #7cb0c8 #4880ac #28508c #0c1c48 #183864 #285c84 #5494a8 #b0e0e0',
  '#142c50 #2c5480 #74a0bc #305078 #5078a0 #98bcd4 #ecf8fc #7490a8 #5088a8 #2c5878 #8cc0bc #4c8c9c #285c7c #0c2440 #184458 #2c6c74 #5ca098 #b8e8d0',
  '#201c5c #40449c #888cd0 #383c8c #5c60b4 #a0a8ec #ececff #7c7cbc #5c78bc #34448c #8ca4dc #5478b8 #344c94 #141848 #283468 #405c90 #6c90bc #c4d4fc',
  '#28364c #40526a #788490 #222f44 #344660 #50627a #7c8c9c #6c7480 #4c6474 #2c4458 #6c8c8c #48686c #2c4a5c #0e1e34 #1c3644 #305458 #5c7c74 #b4b48c',
  '#4c6490 #7490b4 #a8bcd0 #5c74a0 #7490b4 #98b0cc #c0d4e4 #8ca4bc #7c98b8 #607ca8 #94b0c0 #7090ac #58789c #30487c #446088 #5c7c98 #8098a8 #b4ccd0',
  '#142644 #284464 #54789c #14253e #20385a #34506c #5c7e9c #5c7490 #38648c #1c4064 #5c8ca0 #345f80 #1c4064 #081a34 #12304c #204c60 #447878 #b0b88c',
  '#0c3034 #1c5650 #4c9484 #0c2c30 #164a48 #286860 #549488 #5c8c80 #2c7068 #12484c #5ca088 #2c7068 #14484e #06222a #0e3c40 #1c5a50 #3c8468 #a0c08c',
  '#10205c #284890 #74a0cc #243470 #445ca8 #94b0e4 #f0f8ff #7c98bc #4c80b0 #244c84 #90c8d4 #4c8cb0 #285890 #0c1e4c #183e68 #2c647c #60a09c #c4f0dc',
  '#202b3a #384656 #747e8a #1e2836 #2e3b4a #465464 #727f8c #707880 #50626c #2c404e #70868c #4c646c #30485a #0e1c2c #1e323e #344e54 #607470 #b4b090',
  '#1c3880 #446cac #98b4dc #2c4c90 #4c70b4 #84a4d8 #c4d8f8 #90a8dc #6c90d0 #345498 #d0e0ff #90acec #5478c4 #102450 #244470 #40688c #7098a8 #bcd8dc',
  '#1c1040 #4c2868 #bc6480 #2c1c54 #502e7c #9058a4 #ffb8bc #8c5484 #60407c #381f5c #9c74a4 #5c4480 #38285c #120c34 #241f4c #443460 #805474 #f0a49c',
  '#16202c #304448 #8ca880 #141d2a #212e3c #364852 #68827e #6c8470 #345c5c #1a3c46 #789c74 #346058 #1a424c #081822 #123236 #204e44 #48704c #b0b070'].map(sp);
/* a dozen lobes a sky: x y rx ry. Seen mostly left of the tree and to the right of it */
var LB0 = [
  [20, 6, 30, 1.6, 46, 14, 34, 2, 14, 21, 24, 1.8, 66, 22, 34, 1.6, 100, 30, 24, 1.5, 36, 27, 20, 1.2, 4, 12, 16, 1.4, 84, 9, 30, 1.8, 120, 16, 18, 1.6, 30, 33, 22, 1, 60, 5, 20, 1, 112, 38, 16, 1],
  [11, 23, 13, 5, 23, 19, 10, 6, 4, 27, 15, 3.4, 33, 26, 12, 3.4, 18, 27, 21, 3, 122, 32, 14, 4, 112, 35, 12, 2, 54, 33, 9, 1.6, 34, 21, 6, 3, 92, 34, 16, 2, 127, 27, 8, 3, 76, 36, 8, 1],
  [8, 22, 18, 2.6, 26, 26, 13, 2, 42, 21, 12, 2.2, 2, 30, 12, 1.4, 56, 30, 12, 1.5, 34, 33, 13, 1.2, 116, 24, 14, 2.4, 124, 34, 13, 1.8, 100, 33, 12, 1.4, 18, 13, 16, 1.5, 76, 27, 14, 1.4, 60, 15, 11, 1.4],
  [10, 0, 60, 11, 74, -1, 60, 10, 124, 2, 40, 12, 20, 13, 46, 3, 62, 17, 44, 2.4, 110, 16, 30, 3, 8, 21, 28, 2, 46, 24, 36, 1.7, 104, 25, 30, 1.7, 22, 30, 32, 1.3, 80, 31, 36, 1.2, 122, 33, 20, 1.2],
  [30, 8, 46, 1.6, 100, 6, 34, 1.8, 70, 17, 34, 1.3, 16, 25, 26, 1.2, 60, 90, 12, 4, 80, 90, 12, 4, 90, 90, 12, 4, 50, 90, 12, 4, 30, 90, 12, 4, 20, 90, 12, 4, 100, 90, 12, 4, 116, 90, 12, 4],
  [106, 2, 36, 18, 74, 1, 36, 15, 44, 0, 32, 12, 12, -1, 30, 8, 122, 17, 24, 9, 92, 17, 22, 7, 62, 14, 22, 5, 34, 12, 20, 3.4, 108, 26, 22, 4, 78, 24, 18, 2.6, 12, 10, 18, 2, 48, 21, 16, 1.6],
  [16, 4, 40, 20, 60, 5, 44, 20, 106, 3, 40, 20, 4, 18, 22, 10, 34, 21, 22, 7, 62, 20, 22, 9, 94, 21, 24, 8, 122, 19, 20, 10, 20, 28, 18, 3, 50, 28, 16, 3, 82, 29, 20, 3, 114, 29, 18, 3],
  [2, 6, 24, 13, 20, 4, 20, 13, 36, 2, 16, 10, 10, 18, 20, 7, 28, 15, 15, 6, 46, 6, 12, 6, 0, 24, 16, 4, 20, 22, 12, 3, 52, 1, 14, 4, 122, 4, 10, 5, 114, 8, 8, 3, 40, 12, 8, 3],
  [16, 3, 42, 11, 60, 2, 40, 9, 108, 5, 42, 12, 6, 15, 26, 4, 40, 17, 28, 2.6, 78, 15, 26, 3, 116, 19, 26, 4, 22, 25, 30, 2, 62, 27, 28, 1.7, 104, 29, 26, 1.8, 14, 33, 22, 1.3, 90, 36, 24, 1.1],
  [24, 1, 50, 6, 86, 3, 50, 8, 124, 8, 30, 9, 8, 26, 26, 3.4, 32, 30, 24, 2.6, 60, 27, 20, 2, 110, 28, 26, 3, 126, 35, 20, 2.4, 14, 35, 24, 1.6, 90, 19, 28, 2, 46, 11, 26, 1.8, 70, 35, 18, 1.4],
[60, 34, 26, 1.1, 118, 37, 16, 1.3, 6, 2, 22, 1, 100, 33, 18, 1, 60, 90, 12, 4, 80, 90, 12, 4, 90, 90, 12, 4, 50, 90, 12, 4, 30, 90, 12, 4, 20, 90, 12, 4, 100, 90, 12, 4, 116, 90, 12, 4],
  [110, 0, 34, 20, 84, -1, 32, 18, 56, -2, 30, 16, 30, -3, 24, 12, 118, 16, 26, 12, 92, 16, 22, 10, 66, 12, 20, 7, 42, 8, 18, 5, 104, 29, 24, 5, 76, 25, 18, 3.4, 8, -4, 20, 8, 122, 34, 16, 4]];
/* billow, stretch, firmness, darkening to the base, flat base, tilt */
var CP = [[0.3, 5.5, 0.62, 0, 90, -0.24], [0.75, 1.7, 0.95, 0.35, 30, 0], [0.75, 3, 0.75, 0.1, 90, 0.1], [0.25, 5.5, 0.4, 0.5, 90, -0.04], [0.1, 6, 0.3, 0.2, 90, 0], [0.5, 2.6, 0.45, 0.7, 90, -0.06], [0.45, 3, 0.4, 0.75, 90, 0], [0.8, 1.4, 0.85, 0.7, 27, 0.08], [0.45, 4.2, 0.4, 0.6, 90, 0.05], [0.4, 3.4, 0.4, 0.15, 90, -0.05], [0.4, 5, 0.5, 0.1, 90, -0.03], [0.8, 2, 0.6, 0.8, 90, -0.12]];
var NV = (function () { var a = new Float32Array(1024), i; for (i = 0; i < 1024; i++) a[i] = hsh(i * 2.71 + 87); return a; })();
function n2(x, y) { var i = Math.floor(x), j = Math.floor(y), f = x - i, g = y - j; f = f * f * (3 - 2 * f); g = g * g * (3 - 2 * g); var a = (j & 31) << 5, b = (j + 1 & 31) << 5, c = i & 31, d = i + 1 & 31, p = NV[a + c], q = NV[b + c]; p += (NV[a + d] - p) * f; q += (NV[b + d] - q) * f; return p + (q - p) * g; }
var CH = 43, CW = 128, CN = CW * CH;
function crow(J, y) {
  var L = J.L, p = J.p, A = p[0], sx = 1 / p[1], x, i, o = y * CW, up = J.up, H0 = J.h, D0 = J.d;
  for (x = 0; x < CW; x++) {
    var yy = y - (x - 40) * p[5], u = x * sx + up * 2, wa = n2(u * 0.13 + 7, yy * 0.15 + up * 0.5) - 0.5, wb = n2(u * 0.13 + 50, yy * 0.15 + 4 + up * 0.5) - 0.5, wc = n2(u * 0.38 + 19, yy * 0.42 + up) - 0.5;
    var X = x + (wa * 5.4 + wc * 1.8) * A * (p[1] > 2 ? 2.4 : 1), Y = yy + (wb * 3.6 + wc * 1.2) * (0.3 + 0.7 * A), d = -9, s = 0;
    for (i = 0; i < 48; i += 4) { var a = (X - L[i]) / L[i + 2], b = (Y - L[i + 1]) / L[i + 3], q = a * a + b * b; if (q > 2.2) continue; q = (1 - Math.sqrt(q)) * Math.min(L[i + 2], L[i + 3] * 1.3); if (q > d) { s = d; d = q; } else if (q > s) s = q; }
    if (s > 0 && d > 0) d += Math.min(d, s) * 0.25; if (y > p[4]) d -= (y - p[4]) * 2;
    var b1 = n2(u * 0.15 + 33 + wc * 0.5, yy * 0.18 + up * 0.8) - 0.5, b2 = n2(u * 0.34 + 2, yy * 0.38 + up * 1.2) - 0.5; b1 = Math.sqrt(b1 * b1 * 4 + 0.02); b2 = Math.sqrt(b2 * b2 * 4 + 0.03);
    D0[o + x] = d + (b1 * 1.4 + b2 * 1.1 - 0.9) * A; H0[o + x] = Math.sqrt(Math.max(0, d) * 14) + b1 * 4.2 * A + b2 * 1.4 * A;
  }
}
function ctone(J, y) {
  var o = y * CW, x, H0 = J.h, D0 = J.d, p = J.p, V = J.v, M = J.a, lx = J.lx, ly = J.ly, u = y > 1 ? CW * 2 : y * CW, dn = y < CH - 2 ? CW * 2 : (CH - 1 - y) * CW, bs = Math.min(38, p[4]);
  for (x = 0; x < CW; x++) { var j = o + x, l = x > 1 ? 2 : x, r = x < CW - 2 ? 2 : CW - 1 - x, gx = (H0[j + r] - H0[j - l]) * 0.14, gy = (H0[j + dn] - H0[j - u]) * 0.14, t = gx * -lx + gy * -ly; t = t / Math.sqrt(1 + gx * gx + gy * gy);
    V[j] = clamp(0.58 + t * 0.62 + (0.5 - y / bs) * p[3] * 0.62 + (x - 50) * lx * 0.004, 0, 0.999); M[j] = clamp(D0[j] * p[2] + 0.35, 0, 1); }
}
function cinit() { return { h: new Float32Array(CN), d: new Float32Array(CN), v: new Float32Array(CN), a: new Float32Array(CN) }; }
function cset(S, k, J) { var i, n, dx; J.L = new Float32Array(48); J.p = [0, 0, 0, 0, 0, 0]; for (n = 0; n < 12; n++) if (S.w[n] > 0.002) { for (i = 0; i < 48; i++) J.L[i] += LB0[n][i] * S.w[n]; for (i = 0; i < 6; i++) J.p[i] += CP[n][i] * S.w[n]; }
  dx = S.w[1] * Math.sin(k.t * 0.05) * 9 - S.w[2] * Math.sin(k.t * 0.09) * 12; for (i = 0; i < 48; i += 4) { J.L[i] += dx * (i < 16 ? 1 : 0.6) + Math.sin(k.t * 0.11 + i) * 0.7; J.L[i + 1] += Math.sin(k.t * 0.16 + i * 1.7) * 0.6; } J.up = S.up; J.lx = k.lx; J.ly = k.ly; }
/* worked out a few rows a frame and blended from one state to the next */
function cfield(S, k) {
  var y, m = S.ct < 9 ? 4.4 : S.ct < 22 ? 3.6 : 2.4; if (!S.A) { S.A = cinit(); S.B = cinit(); S.N = cinit(); [S.A, S.B].forEach(function (J, i) { if (i) S.up += 0.04; cset(S, k, J); for (y = 0; y < CH; y++) crow(J, y); for (y = 0; y < CH; y++) ctone(J, y); }); cset(S, k, S.N); S.cy = 0; S.cy2 = 0; }
  S.cy2 += m; while (S.cy < S.cy2 && S.cy < CH + 1) { if (S.cy < CH) crow(S.N, S.cy); if (S.cy > 1) ctone(S.N, S.cy - 2); if (S.cy === CH) ctone(S.N, CH - 1); S.cy++; }
  if (S.cy2 >= CH + 3) { var a = S.A; S.A = S.B; S.B = S.N; S.N = a; S.cy = 0; S.cy2 = 0; cset(S, k, S.N); }
}
function cshade(S, R, lf, am, g) {
  var f = Math.min(1, S.cy2 / (CH + 3)), a = S.A, b = S.B, av = a.v, bv = b.v, aa = a.a, ba = b.a, i, j = 0, v, z, q, h, x, y, dx, dy, a0, a1, a2, fl = lf + am > 0.01, lx = S.lx, ly = S.ly;
  for (i = 0; i < CN; i++, j += 3) {
    v = aa[i] + (ba[i] - aa[i]) * f; if (v < 0.03) continue; z = av[i] + (bv[i] - av[i]) * f; q = R[z * 16 | 0]; a0 = q[0]; a1 = q[1]; a2 = q[2];
    if (fl) { x = i & 127; y = i >> 7; dx = x - lx; dy = y - ly; h = 1 - (dx * dx + dy * dy * 1.6) / 520; h = h > 0 ? h * h * lf * (0.4 + 0.95 * z) : 0; dx = (x - 19) / 14; dy = (y - 22) / 11; dx = 1 - dx * dx - dy * dy; if (dx > 0) h += am * dx; if (h > 0.94) h = 0.94; a0 += (g[0] - a0) * h; a1 += (g[1] - a1) * h; a2 += (g[2] - a2) * h; }
    fb[j] += (a0 - fb[j]) * v; fb[j + 1] += (a1 - fb[j + 1]) * v; fb[j + 2] += (a2 - fb[j + 2]) * v; }
}
var HT = {};
function halo(cx, cy, r, q, a) {
  var n = r + 1, T = HT[r], i, j, v, p, x0, x1, y1; if (!T) { T = HT[r] = new Float32Array(n * n); for (j = 0; j < n; j++) for (i = 0; i < n; i++) { v = i * i + j * j; if (v >= r * r) continue; v = 1 - Math.sqrt(v) / r; T[j * n + i] = v * (0.5 + 0.5 * v) * 1.5 / 255; } }
  q = C(q); cx |= 0; cy |= 0; var q0 = q[0] * a, q1 = q[1] * a, q2 = q[2] * a; x0 = Math.max(-r, -cx); x1 = Math.min(r, W - 1 - cx); y1 = Math.min(r, H - 1 - cy);
  for (j = Math.max(-r, -cy); j <= y1; j++) { var o = (j < 0 ? -j : j) * n; p = ((cy + j) * W + cx + x0) * 3; for (i = x0; i <= x1; i++, p += 3) { v = T[o + (i < 0 ? -i : i)]; if (v === 0) continue; fb[p] += (255 - fb[p]) * q0 * v; fb[p + 1] += (255 - fb[p + 1]) * q1 * v; fb[p + 2] += (255 - fb[p + 2]) * q2 * v; } }
}
function gl9(k, x, y, r, q, a) { if (k.Q) k.Q.push([x, y, r, q, a]); else halo(x, y, r, q, a); }
function keep(B, h, back) { if (back) fb.set(B, 0); else B.set(fb.subarray(0, W * h * 3)); }
/* ---------- the plain, the brook and the rise: fixed ---------- */
function HY(x) { var d = (x - 90) / 40; return 63 - 12 * Math.exp(-d * d); }
var TX = 88; /* the trunk */
/* land = material * 8 + shade step. 1 far ridge 2 nearer ridge 3 far plain 4 middle plain 5 near plain 6 woods 7 the rise */
var TM = null, SM = null, HX = null, BD = null, BP = null, BI = null;
function curve(P, n) { var o = [], i, s, m = P[0].length, k; for (i = 0; i < P.length - 1; i++) { var a = P[Math.max(0, i - 1)], b = P[i], c = P[i + 1], d = P[Math.min(P.length - 1, i + 2)]; for (s = 0; s < n; s++) { var t = s / n, q = []; for (k = 0; k < m; k++) q.push(0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t * t * t)); o.push(q); } } o.push(P[P.length - 1]); return o; }
function country() {
  if (TM) return; TM = new Uint8Array(W * H); SM = new Float32Array(W * H); HX = new Float32Array(W); BD = new Float32Array(W * H).fill(99); BP = new Float32Array(W * H); var x, y, i, m, s, h, F, v, n;
  for (x = 0; x < W; x++) {
    var r1 = Math.round(36.5 - 4.6 * Math.exp(-Math.pow((x - 14) / 22, 2)) - 4 * Math.exp(-Math.pow((x - 116) / 18, 2)) - N1(x * 0.03 + 5) * 1.6), r2 = Math.round(38.8 - 2.6 * Math.exp(-Math.pow((x - 52) / 18, 2)) - 1.4 * Math.exp(-Math.pow((x - 128) / 14, 2)) - N1(x * 0.05 + 31) * 1.2);
    /* four long folds of grass, each lit on its crest and falling into shade at its foot */
    F = [40, 42.6 + Math.sin(x * 0.055 + 1) * 1.1, 46.4 + Math.sin(x * 0.047 + 3.6) * 1.7, 51.6 + Math.sin(x * 0.04 + 0.4) * 2, 57 + Math.sin(x * 0.05 + 2.4) * 1.6, 68]; h = HX[x] = Math.round(HY(x));
    for (y = r1; y < H; y++) { i = y * W + x; s = 0;
      if (y >= h) { v = (y - h) / 11 + (N1(x * 0.02 + y * 0.03 + 3) - 0.5) * 0.7; m = 7; s = clamp(v * 7, 0, 7); }
      else if (y < r2) { m = 1; s = (y - r1) * 0.7; } else if (y < 40) { m = 2; s = (y - r2) * 1.2; }
      else { for (n = 0; n < 4 && y >= Math.round(F[n + 1]); ) n++; v = (y - F[n]) / (F[n + 1] - F[n]); m = n === 0 ? 3 : n === 1 ? 4 : n === 2 ? 4 : 5; s = v * 6 + (N1(x * 0.045 + n * 9) - 0.5) * 2.6 + (n === 1 ? 1 : 0); }
      TM[i] = m * 8 + clamp(Math.round(s), 0, 7); SM[i] = (y < 40 ? 0.55 : 0.18) + hsh((x >> 1) * 1.7 + y * 5.3) * 0.12 + N1(x * 0.05 + y * 0.13) * 0.42; }
  }
  /* small far woods on the folds */
  [[2, 40, 9, 2], [60, 40, 12, 2], [112, 41, 8, 2], [30, 42, 5, 2], [4, 46, 5, 3], [66, 46, 7, 3], [120, 47, 6, 3]].forEach(function (w, j) { for (x = 0; x < w[2]; x++) { h = Math.round(w[3] * (0.55 + 0.45 * Math.sin((x + 0.5) / w[2] * PI)) + (hsh(x * 2.3 + j * 7) > 0.6 ? 0.6 : 0)); for (y = 0; y < h; y++) { i = (w[1] - y) * W + w[0] + x; if (w[0] + x < W && w[1] - y < HX[w[0] + x]) TM[i] = 48 + (y === h - 1 && x < w[2] * 0.6 ? 2 : 5); } } });
  /* the brook winds down from the far woods and leaves at the left */
  var C9 = curve([[66, 40.2], [57, 41.2], [49, 42.2], [49, 43.6], [55, 45], [56, 46.8], [48, 48.8], [38, 50.6], [35, 52.8], [40, 55], [39, 57.4], [26, 59.8], [8, 62], [-8, 63.6]], 14), len = 0;
  C9.forEach(function (p, j) { if (j) len += Math.abs(p[0] - C9[j - 1][0]) + 2 * Math.abs(p[1] - C9[j - 1][1]); var d = (p[1] - 40) / 22, rx = 1.5 + d * 6.6, ry = 0.55 + d * 1.5; for (y = Math.max(40, Math.floor(p[1] - ry * 4)); y <= Math.min(H - 1, p[1] + ry * 4); y++) for (x = Math.max(0, Math.floor(p[0] - rx * 4)); x <= Math.min(W - 1, p[0] + rx * 4); x++) { var a = (x - p[0]) / rx, b = (y - p[1]) / ry, q = Math.sqrt(a * a + b * b); i = y * W + x; if (q < BD[i] && y < HX[x] + 1) { BD[i] = q; BP[i] = len; } } });
  BI = []; for (i = 0; i < W * H; i++) if (BD[i] < 3.4) BI.push(i);
}
var LR = []; for (var li = 0; li < 64; li++) LR.push([0, 0, 0]);
function two(m, a, b, c) { var i, t, q; for (i = 0; i < 8; i++) { t = i / 7 * 2; q = t < 1 ? mix(a, b, t) : mix(b, c, t - 1); LR[m * 8 + i] = q; } }
function lands(Q) {
  var bl = mix(Q[2], Q[1], 0.45), a = mix(bl, Q[9], 0.3), b = mix(bl, Q[9], 0.62); two(1, mix(a, Q[2], 0.16), a, mix(a, Q[2], 0.3)); two(2, mix(b, Q[8], 0.3), b, mix(b, Q[2], 0.2));
  two(3, mix(Q[7], Q[8], 0.35), Q[8], mix(Q[8], Q[9], 0.5)); two(4, mix(Q[7], Q[10], 0.45), mix(Q[8], Q[11], 0.55), mix(Q[12], Q[9], 0.45)); two(5, Q[10], Q[11], mix(Q[12], Q[11], 0.35)); two(6, mix(Q[9], Q[15], 0.4), mix(Q[9], Q[14], 0.45), mix(Q[9], Q[13], 0.45)); two(7, Q[10], Q[11], Q[12]);
}
function paint(k, S, y0, y1, hill) {
  var i, j, m, q, a, x, y, sc = k.sc, cv = S.cov * 1.3, z;
  for (y = y0; y < y1; y++) for (x = 0, i = y * W; x < W; x++, i++) { m = TM[i]; if (m === 0 || hill !== (m > 55)) continue; q = LR[m]; j = i * 3; var r = q[0], g = q[1], b = q[2]; z = SM[i];
    if (cv > z) { a = (cv - z) * 6; if (a > 1) a = 1; if (m >= 48 && m < 56) a *= 0.55; var f = 1 - (m & 7) * 0.032 - (m < 24 ? 0.16 : 0); r += (sc[0] * f - r) * a; g += (sc[1] * (f * 0.9 + 0.1) - g) * a; b += (sc[2] * (f * 0.5 + 0.5) - b) * a; }
    fb[j] = r; fb[j + 1] = g; fb[j + 2] = b; }
}
/* shadows of clouds run over the plain in long waves */
var SHW = [0.62, 0.9, 0.8, 0.3, 0, 0.35, 0.3, 0.7, 0.3, 0.4, 0.25, 0.75];
function shadows(k, S, Q) {
  var i, v = 0, x, y, j, a, d, q = mix(Q[12], Q[3], 0.4), g = mix(Q[7], Q[10], 0.4), u; for (i = 0; i < 12; i++) v += S.w[i] * SHW[i]; if (v < 0.03) return; v *= 1 - 0.3 * k.nW; if (S.cov > 0.4) { q = mix(q, Q[12], 0.5); g = mix(k.sc, Q[2], 0.2); }
  for (y = 40; y < 61; y++) { d = 1 / (0.5 + (y - 38) * 0.085); u = y * 0.13; for (x = 0; x < W; x++) { if (y >= HX[x]) continue; a = n2(x * 0.052 * d + S.cx * d * 0.6 + 9, u + 3) * 1.25 + 0.25 * Math.sin(x * 0.07 * d + S.cx * d * 0.8 + u) - 0.56; j = (y * W + x) * 3; if (a > 0) { a = Math.min(1, a * 5) * 0.56 * v; fb[j] += (q[0] - fb[j]) * a; fb[j + 1] += (q[1] - fb[j + 1]) * a; fb[j + 2] += (q[2] - fb[j + 2]) * a; } else if (a < -0.16) { a = Math.min(1, (-0.16 - a) * 5) * 0.42 * v; fb[j] += (g[0] - fb[j]) * a; fb[j + 1] += (g[1] - fb[j + 1]) * a; fb[j + 2] += (g[2] - fb[j + 2]) * a; } } }
}
/* the brook: sky in it, glints that run downstream; it swells in rain, freezes from its banks */
function brook(k, S, Q) {
  var n = BI.length, i, p, j, d, fl = 1 + S.fw * 1.9, ice = clamp(S.cov * 1.5 - 0.2, 0, 1), t = k.t, q0 = mix(mix(Q[1], Q[0], 0.55), Q[9], 0.12 + 0.3 * S.cov), q1 = mix(mix(Q[1], Q[2], 0.12 + 0.3 * (1 - k.dw)), '#ffffff', 0.1 * k.dw), q2 = mix(Q[2], '#ffffff', 0.4), bk = mix(Q[12], Q[13], 0.3 * k.dw), gl = mix(k.k1 >= k.k2 ? '#fff0b0' : '#e4eeff', Q[2], 0.2), lo = Math.max(k.k1, k.k2 * 0.85), sx = k.k1 >= k.k2 ? 44 : 20, q, a, x, y, z, sp = 1.6 + S.fw * 3; S.bs = (S.bs || 0) + k.dt * sp;
  q0 = mix(q0, q1, 0.55 * (1 - k.dw)); if (S.cov > 0.3) q1 = mix(q1, q0, 0.75 * S.cov); if (S.fw > 0.05) q0 = mix(q0, Q[4], 0.4 * S.fw);
  for (i = 0; i < n; i++) { p = BI[i]; d = BD[p]; if (d > fl) continue; j = p * 3; x = p & 127; y = p >> 7; z = Math.sin(BP[p] * 0.34 - S.bs * 1.5 + d * 1.2) + 0.5 * Math.sin(BP[p] * 0.13 - S.bs * 0.7 + y);
    q = z > 1.12 ? q2 : d > 0.72 * fl && z < 0.6 ? q0 : q1; if (lo > 0.05) { a = 1.25 - Math.abs(x - sx) / 34; if (a > 0) q = mix(q, gl, Math.min(0.9, a * 1.3) * lo * (z > -0.6 ? 1 : 0.7)); }
    if (ice > 0.02 && d > (1.1 - ice * 0.5) * (0.85 + 0.3 * hsh((x >> 1) * 3 + y))) q = d > 0.9 ? k.sc : mix(k.sc, q1, 0.35); else if (p > 127 && BD[p - 128] > fl && y > 47) q = bk;
    fb[j] = q[0]; fb[j + 1] = q[1]; fb[j + 2] = q[2]; }
}
/* where a breath of wind is just now: a front from right to left every quarter minute */
function front(k, S) { var p = (S.wf0 % 15) / 15; return 150 - p * 230; }
function waves(k, S, Q) {
  var v = clamp((k.gu - 0.3) * 0.62, 0, 0.55), x, y, z, q = mix(Q[10], Q[17], 0.5), j, fx = S.fx, fa = S.fa * 0.5, a; if (v < 0.03 && fa < 0.03) return; v *= 1 - S.cov; fa *= 1 - S.cov * 0.8;
  for (y = 41; y < 62; y++) for (x = 0; x < W; x++) { if (y >= HX[x]) continue; a = 0; if (v > 0.03) { z = Math.sin(x * 0.085 + y * 0.19 + S.wp * 1.5 + Math.sin(y * 0.4 + x * 0.03) * 0.8); if (z > 0.45) a = (z - 0.45) * 1.8 * v; } z = x - fx - (y - 40) * 0.8; if (z > -4 && z < 16) a += fa * (z < 0 ? 1 + z / 4 : 1 - z / 16) * (0.75 + 0.25 * Math.sin(y * 0.8 + x * 0.2)); if (a < 0.02 || BD[y * W + x] < 1 + S.fw * 1.9) continue; if (a > 0.7) a = 0.7; j = (y * W + x) * 3; fb[j] += (q[0] - fb[j]) * a; fb[j + 1] += (q[1] - fb[j + 1]) * a; fb[j + 2] += (q[2] - fb[j + 2]) * a; }
}
function wavesHill(k, S, Q) {
  var v = clamp((k.gu - 0.3) * 0.62, 0, 0.55), x, y, z, q = mix(Q[10], Q[17], 0.5), j, fx = S.fx, fa = S.fa * 0.5, a; if (v < 0.03 && fa < 0.03) return; v *= 1 - S.cov; fa *= 1 - S.cov * 0.8;
  for (y = 50; y < H; y++) for (x = 0; x < W; x++) { if (y < HX[x]) continue; a = 0; if (v > 0.03) { z = Math.sin(x * 0.085 + y * 0.19 + S.wp * 1.5 + Math.sin(y * 0.4 + x * 0.03) * 0.8); if (z > 0.45) a = (z - 0.45) * 1.8 * v; } z = x - fx - (y - 40) * 0.8; if (z > -4 && z < 16) a += fa * (z < 0 ? 1 + z / 4 : 1 - z / 16) * (0.75 + 0.25 * Math.sin(y * 0.8 + x * 0.2)); if (a < 0.02) continue; if (a > 0.7) a = 0.7; j = (y * W + x) * 3; fb[j] += (q[0] - fb[j]) * a; fb[j + 1] += (q[1] - fb[j + 1]) * a; fb[j + 2] += (q[2] - fb[j + 2]) * a; }
}
/* a shower far off: a slanting veil from the cloud to the land */
function veil(k, q, xc, wd, y0, v, sl) { var x, y, a, b, j; if (v < 0.02) return; for (y = y0; y < 46; y++) for (x = Math.max(0, Math.floor(xc - wd - 12)); x < Math.min(W, xc + wd + 12); x++) { a = (x - xc + (y - 40) * sl) / wd; a = 1 - a * a; if (a <= 0 || y >= HX[x]) continue; b = 0.45 + 0.75 * n2((x + y * sl) * 0.42 + k.t * 0.25 + 60, y * 0.05 + 2); b *= Math.min(1, a * 2) * Math.min(1, (y - y0 + 1) / 7) * Math.min(1, (46 - y) / 4) * v; j = (y * W + x) * 3; fb[j] += (q[0] - fb[j]) * b; fb[j + 1] += (q[1] - fb[j + 1]) * b; fb[j + 2] += (q[2] - fb[j + 2]) * b; } }

/* ---------- the tree: baked once as leaf clusters, boughs and roots, bent and lit every frame ---------- */
var BX = 24, BW = 124, BH = 64, BM = null, BL = null, BS = null, BU = null, BZ = null, CE = null, TOP = null, BOT = null, IC = null;
/* leafy layers from back to front: x y rx ry */
var MS = [[88, 15, 40, 13], [54, 18, 20, 7], [118, 20, 16, 11],
  [86, 4, 20, 6.6], [108, 7, 17, 7], [64, 8.6, 15, 6], [124, 15, 12, 7], [47, 14.6, 12.6, 5], [80, 13, 15, 6], [100, 16.4, 15, 6.2], [60, 18.4, 13, 4.8], [37, 20.4, 9, 3.8], [86, 21.6, 12, 4.4], [114, 23.6, 12, 5.2], [70, 23.6, 9, 3.4], [50, 24.6, 9, 3], [101, 27, 8, 3.6], [122, 30.4, 8, 3.4], [33, 25.4, 5, 2.2], [138, 9, 14, 8], [136, 20, 12, 6], [140, 29, 10, 4]];
/* wood: each a line of x y thickness; the first two are the great boughs, the last ones the roots */
var WO = [
  [[88.6, 66, 22], [88.4, 58, 19], [88, 51, 16], [87.8, 44, 15], [88, 38, 16], [88.4, 34, 13], [89, 31, 7]],
  [[84.6, 38.6, 8], [78, 34, 7.2], [69, 30.6, 5.6], [57, 28.8, 4], [46, 26, 2.6], [34, 23.6, 1.2]],
  [[92, 38.6, 8], [98, 34.2, 6], [106, 31, 4.4], [116, 28.6, 2.8], [127, 25, 1.6], [138, 22, 1]],
  [[86, 34.6, 7], [83, 27.6, 5.2], [78, 18, 3], [70, 9, 1.4]], [[91.4, 35, 7], [95.4, 26.6, 4.8], [101, 16, 2.6], [108, 7, 1.2]], [[85, 28, 3], [89, 17, 2.2], [88, 5, 1]], [[70, 30, 2.6], [62, 22, 1.8], [55, 14, 1]], [[104, 31, 2.4], [112, 21, 1.6], [120, 14, 1]], [[60, 29, 2], [52, 32, 1.4], [45, 31.4, 0.9]], [[108, 30, 1.8], [114, 33, 1.2], [121, 33, 0.8]],
  [[104, 55, 3.6], [109, 60, 2.8], [118, 61.6, 1.4]], [[82.6, 51, 6], [77, 54.4, 6.6], [67, 56.4, 5.6], [58, 57, 4], [49, 60, 1.8]], [[94, 51, 6], [100, 54.8, 6.4], [108, 55.8, 5], [117, 58.8, 3.4], [126, 59.4, 1.6]], [[84, 56, 6], [80, 60, 6.6], [73, 62, 5], [64, 65, 3]], [[92.6, 56, 6], [96.6, 61, 5.6], [99, 66, 5]]];
function wood(P, n) {
  var C9 = curve(P, 9), j, x, y, s = 0; for (j = 0; j < C9.length - 1; j++) { var a = C9[j], b = C9[j + 1], dx = b[0] - a[0], dy = b[1] - a[1], L2 = dx * dx + dy * dy, L = Math.sqrt(L2), R = Math.max(a[2], b[2]) / 2 + 1;
    for (y = Math.max(0, Math.floor(Math.min(a[1], b[1]) - R)); y <= Math.min(BH - 1, Math.max(a[1], b[1]) + R); y++) for (x = Math.max(BX, Math.floor(Math.min(a[0], b[0]) - R)); x <= Math.min(BX + BW - 1, Math.max(a[0], b[0]) + R); x++) {
      var t = clamp(((x - a[0]) * dx + (y - a[1]) * dy) / L2, 0, 1), ex = x - a[0] - dx * t, ey = y - a[1] - dy * t, w = Math.max(0.55, lerp(a[2], b[2], t) / 2), d = Math.sqrt(ex * ex + ey * ey); if (d > w) continue; var i = y * BW + x - BX; if (WK[i] === n + 1 && WD[i] <= d) continue; WK[i] = n + 1; WD[i] = d;
      var u = (ex * -dy + ey * dx) / L / w, nx = -dy / L * u, ny = dx / L * u, v = 0.5 + 0.5 * (nx * -0.78 + ny * -0.6); /* 1 = lit */
      if (w > 1.4) { var g = n2(u * w * 0.62 + n * 5 + 3, (s + L * t) * 0.075 + n * 3 + Math.abs(u) * 0.8); g = Math.abs(g - 0.5) * 2; if (g < 0.16) v -= 0.3; else v += (g - 0.4) * 0.24; } if (n > 9 && u * -dy > 0) v += 0.06;
      BL[i] = 1 + clamp(Math.round((1 - v) * 7), 0, 7); } s += L; }
}
var WK = null, WD = null;
function plant() {
  if (BM) return; var n = BW * BH, x, y, i, j, m, a, b, q, d, G = {}, NI = Math.ceil(BW / 3.1) + 1; BM = new Int16Array(n).fill(-1); BL = new Uint8Array(n); BS = new Float32Array(n); BU = new Int8Array(n); BZ = new Float32Array(n); CE = []; TOP = new Float32Array(W); BOT = new Float32Array(W); WK = new Uint8Array(n); WD = new Float32Array(n);
  for (j = -1; j < 20; j++) for (i = -1; i <= NI; i++) { x = BX + i * 3.1 + (j & 1) * 1.5 + (hsh(i * 3.7 + j * 11.3) - 0.5) * 2; y = j * 2.5 + (hsh(i * 7.1 + j * 5.9) - 0.5) * 1.6; q = null;
    for (m = 0; m < MS.length; m++) { d = MS[m]; a = (x - d[0]) / d[2]; b = (y - d[1]) / d[3]; if (a * a + b * b + (hsh(i * 1.9 + j * 4.3 + m * 2.2) - 0.5) * 0.5 + (b > 0.3 ? 0.1 : 0) < 1) q = [a, b, m]; }
    if (q && q[2] < 3 && hsh(i * 5.3 + j * 2.1) > 0.7) q = null; if (q) { G[i + '_' + j] = CE.length; CE.push({ x: x, y: y, nx: q[0], ny: q[1], m: q[2], bk: q[2] < 3, r: hsh(i * 2.3 + j * 8.7) - 0.5, th: hsh(i * 9.1 + j * 3.3), e: 0, s: 0 }); } else G[i + '_' + j] = -1; G['p' + i + '_' + j] = [x, y]; }
  for (y = 0; y < BH; y++) for (x = 0; x < BW; x++) { var X = BX + x, bi = Math.floor(x / 3.1), bj = Math.floor(y / 2.5), bd = 99, bc = -1; for (j = bj - 1; j <= bj + 2; j++) for (i = bi - 2; i <= bi + 2; i++) { q = G['p' + i + '_' + j]; if (!q) continue; a = X - q[0]; b = (y - q[1]) * 1.3; d = a * a + b * b + Math.abs(a - b * 0.6) * 0.5; if (d < bd) { bd = d; bc = G[i + '_' + j]; } } BM[y * BW + x] = bd > 7 ? -1 : bc; }
  function cell(x, y) { return x < 0 || y < 0 || x >= BW || y >= BH ? -1 : BM[y * BW + x]; }
  for (y = 0; y < BH; y++) for (x = 0; x < BW; x++) { m = cell(x, y); i = y * BW + x; if (m < 0) continue; if (x > 0 && x < BW - 1 && (cell(x - 1, y) < 0 || cell(x + 1, y) < 0) || cell(x, y + 1) < 0 || y > 0 && cell(x, y - 1) < 0) CE[m].e = 1; BU[i] = cell(x, y + 1) !== m ? -2 : cell(x, y - 1) !== m && cell(x - 1, y) !== m ? 2 : cell(x - 1, y) !== m ? 1 : 0; }
  /* snow lies on top of each leafy layer */
  for (x = 0; x < BW; x++) { var lm = -1, dp = 99; for (y = 0; y < BH; y++) { m = cell(x, y); i = y * BW + x; if (m < 0) { lm = -1; dp = 99; continue; } q = CE[m]; if (q.m !== lm && !q.bk && (lm < 0 || q.ny < 0.1)) { dp = 0; lm = q.m; } else dp++; BS[i] = dp < 3 && !q.bk ? 0.08 + dp * 0.22 + hsh((x >> 1) * 3.1 + q.m) * 0.3 : 0; } }
  WO.forEach(wood);
  /* the two great boughs show through between the leaves */
  for (i = 0; i < n; i++) { x = i % BW + BX; y = (i / BW) | 0; if ((WK[i] === 2 || WK[i] === 3) && n2(x * 0.16 + 5, y * 0.12 + 1) > 0.36 || WK[i] && y > 24 + n2(x * 0.24 + 2, 3) * 8 || WK[i] && WK[i] < 6 && y > 22 && n2(x * 0.2 + 1, y * 0.2 + 8) > 0.45) BM[i] = -1; }
  /* no pinholes in the leaves */
  for (y = 1; y < 28; y++) for (x = 1; x < BW - 1; x++) { i = y * BW + x; if (BM[i] < 0 && (BM[i - 1] >= 0) + (BM[i + 1] >= 0) + (BM[i - BW] >= 0) + (BM[i + BW] >= 0) > 2) BM[i] = BM[i - 1] >= 0 ? BM[i - 1] : BM[i + 1]; }
  for (y = 1; y < BH; y++) for (x = 0; x < BW; x++) { i = y * BW + x; if (!BL[i]) continue; if (!BL[i - BW] && WK[i] !== 1) BZ[i] = 0.1 + hsh(x * 0.9 + y) * 0.4; else if (BZ[i - BW] > 0 && BZ[i - BW] < 0.55 && BL[i + BW]) BZ[i] = 0.62; }
  IC = []; for (x = 0; x < W; x++) { TOP[x] = 99; BOT[x] = -1; if (x >= BX) for (y = 0; y < 40; y++) if (cell(x - BX, y) >= 0 || BL[y * BW + x - BX] && Math.abs(x - TX) > 12) { if (TOP[x] > 90) TOP[x] = y; BOT[x] = y; } if (BOT[x] > 20 && hsh(x * 7.7 + 2) > 0.55 && Math.abs(x - TX) > 9) IC.push([x, 1 + Math.round(hsh(x * 3.1) * 3)]); }
}
/* how far a point of the tree is moved by the wind */
function bend(k, S, x, y) { var h = y > 40 ? 0 : (40 - y) / 36, s = Math.abs(x - TX) / 48; return [-S.ln * h * (0.5 + h) - S.am * (h * 0.7 + s * h * 1.3) * (0.55 + Math.sin(S.wp * 1.9 + x * 0.05 - y * 0.05)), S.am * s * h * 0.8 * Math.sin(S.wp * 1.5 + x * 0.07) + SG[clamp(x | 0, 0, 127)] * h]; }
var CT = new Int16Array(1024), TX9 = 1; /* the leaf pattern softens while the storm shakes it */
function pool(S, x) { var h = x - S.px; h -= Math.round(h / 104) * 104; return 1 - smooth01(Math.abs(h) / 26, 0.7, 1.2); }
function crown(k, S, Q) {
  var i, n = CE.length, c, t, w = S.w, lx = k.lx, ly = k.ly, R = ramp([Q[13], Q[14], Q[15], Q[16], Q[17]]), den = S.den, up = k.k1, mo = k.k2, lf = S.lfl, rp = clamp(k.gu, 0, 1.4), amb = w[3] + w[4] + w[5] + w[6] + w[8] + w[11] * 0.7, tw = 0.05 + 0.12 * rp, fx = S.fx, fa = S.fa, po = w[1] * (0.7 + 0.3 * k.dw), dx, dy, g;
  for (i = 0; i < n; i++) { c = CE[i]; if (c.th > den) { CT[i] = -1; continue; }
    t = 0.49 + 0.38 * (c.nx * lx + c.ny * ly) * (1 - 0.45 * amb) - 0.16 * amb * c.ny + 0.13 * ((c.x - TX) / 50 * lx + (c.y - 16) / 16 * ly) + c.r * 0.17 * (1 - 0.7 * w[11]); if (c.bk) t = t * 0.4 - 0.02;
    t += Math.sin(c.x * 0.13 + c.y * 0.1 + S.wp * 2.1 + c.r) * tw * (c.bk ? 0.3 : 1);
    if (fa > 0.02) { dx = c.x - fx + (c.y - 20) * 0.5; if (dx > -6 && dx < 20) t += fa * 0.3 * (dx < 0 ? 1 + dx / 6 : 1 - dx / 20) * (c.bk ? 0.3 : 1); }
    if (po > 0.02) t += po * (pool(S, c.x + 8) * 0.24 - 0.14);
    if (up > 0.02) { dx = c.x - 44; dy = c.y - 38; g = 1 / (1 + (dx * dx + dy * dy) / 420); t += up * (g * 0.62 * (c.e ? 1.15 : 0.55) - 0.2 + (c.e && c.nx < 0 ? 0.16 : 0)); }
    if (mo > 0.02) t += mo * (c.e && c.nx < 0.1 && c.ny < 0.5 ? 0.17 : -0.06);
    if (lf > 0.01) t += lf * (c.e ? 0.62 : c.nx < 0 ? 0.24 : 0.02);
    CT[i] = clamp(t * 16, 1, 14) | 0; }
  TX9 = 1 - 0.55 * w[11]; tdraw(k, S, Q, R);
}
var snx = new Float32Array(200), sny = new Float32Array(W), SG = new Float32Array(W), CV = new Float32Array(W), sx2 = new Float32Array(W);
function tdraw(k, S, Q, R) {
  var x, y, sc = k.sc, w = S.w, lo = k.k1, mo = k.k2, we = clamp(S.wt * 0.7 * (w[5] + w[6] + w[11] + w[8] * 0.5 + 0.25), 0, 0.6), T = ['#3a3054', '#584668', '#8a6c82', '#b8949a', '#dcc0b0'].map(function (q) { return nq(k, q); }), am = S.am, ln = S.ln, fk = S.lfl, B, wp = S.wp, r = S.rel, d;
  if (lo > 0.02) { T[4] = mix(T[4], k.gold, 0.85 * lo); T[3] = mix(T[3], k.gold, 0.5 * lo); T[1] = mix(T[1], Q[13], 0.3 * lo); } if (mo > 0.02) { T[4] = mix(T[4], '#c8dcff', 0.75 * mo); T[3] = mix(T[3], '#94acec', 0.45 * mo); }
  if (we > 0.02) for (x = 0; x < 5; x++) T[x] = mix(T[x], Q[13], we * (x < 4 ? 0.42 : 0.1)); if (w[4] > 0.02) for (x = 0; x < 5; x++) T[x] = mix(T[x], Q[14], 0.4 * w[4]); if (fk > 0.02) { T[4] = mix(T[4], '#fff0dc', 0.8 * fk); T[3] = mix(T[3], '#fff0dc', 0.35 * fk); }
  B = ramp([T[4], T[3], T[2], T[1], T[0]]); B = [0, 0, 2, 4, 6, 8, 11, 13, 15].map(function (i) { return B[i]; });
  for (x = 0; x < W; x++) { sny[x] = Math.sin(wp * 1.5 + Math.max(x, BX) * 0.07) * 0.8; sx2[x] = Math.abs(x - TX) / 48; d = (x - r.x) / 11; d = r.a > 0 ? r.a * Math.exp(-d * d) : 0; CV[x] = S.cov * 1.15 * (1 - 0.95 * d); SG[x] = (3 * S.cov * S.cov + 0.9 * S.fw) * Math.min(1.5, sx2[x] * sx2[x] * 1.6) * (1 - 0.7 * d) + r.o * Math.exp(-Math.pow((x - r.x) / 14, 2)); }
  for (x = 0; x < 200; x++) snx[x] = 0.55 + (am > 0.05 ? Math.sin(wp * 1.9 + (x - 60) * 0.05) : 0);
  var s2 = mix(sc, Q[1], 0.22); for (y = 0; y < BH; y++) { var h = y > 40 ? 0 : (40 - y) / 36; trow(y, h, -ln * h * (0.5 + h), am * h, B, R, sc, s2); }
}
function trow(y, h, l0, a0, B, R, s1, s2) {
  var x, s, m, z, i, a, q, cv, j = (y * W + BX - 8) * 3;
  for (x = BX - 8; x < W; x++, j += 3) { s = sx2[x]; m = (x - l0 + a0 * (0.7 + s * 1.3) * snx[x - y + 60] + 0.5 | 0) - BX; z = (y - a0 * s * sny[x] - SG[x] * h + 64.5 | 0) - 64; if (m >= BW) m = BW - 1; if (z < 0) z = 0; if (m < 0 || z >= BH) continue; i = z * BW + m; a = BM[i]; cv = CV[x];
    if (a >= 0 && CT[a] >= 0) { q = BS[i]; if (q > 0 && cv > q) q = cv > q + 0.12 ? s1 : s2; else { q = CT[a] + BU[i] * TX9 + 0.5 | 0; q = R[q < 0 ? 0 : q > 15 ? 15 : q]; } }
    else if (BL[i] > 0) { q = BZ[i] > 0 && cv > BZ[i] ? s1 : B[BL[i]]; } else continue;
    fb[j] = q[0]; fb[j + 1] = q[1]; fb[j + 2] = q[2]; }
}
/* what the weather does to the wood: moving flecks of sun, water running down the bark, ice on the twigs */
function onbark(k, S, Q) {
  var w = S.w, v = (w[0] + w[1] * 0.8 + w[2] + w[7] * 0.8 + w[9] * 0.35) * (k.dw + 0.45 * k.k2), x, y, i, a, j, q = k.dw > 0.3 ? C('#ffdc98') : C('#dce8ff'), sx = S.wp * 0.55;
  if (v > 0.03) for (y = 29; y < H; y++) for (x = 56; x < 122; x++) { i = y * BW + x - BX; if (!BL[i] || BM[i] >= 0) continue; a = n2(x * 0.3 + sx * 0.5 + 11 + y * 0.12, y * 0.21 - sx * 0.22 + 4); if (a < 0.6) continue; a = Math.min(1, (a - 0.6) * 9) * 0.58 * v * (1 - BL[i] * 0.05); j = (y * W + x) * 3; fb[j] += (q[0] - fb[j]) * a; fb[j + 1] += (q[1] - fb[j + 1]) * a; fb[j + 2] += (q[2] - fb[j + 2]) * a; }
  v = S.wt * clamp(S.fw * 1.6, 0, 1); if (v > 0.1) { q = mix(Q[2], '#ffffff', 0.3); [[83, 38, 0], [86, 34, 1.3], [90, 40, 2.1], [93, 36, 4], [79, 35, 3.1]].forEach(function (p, n) { if (n > v * 6) return; for (y = p[1]; y < 60; y++) { a = Math.sin(y * 0.55 - k.t * 8 + p[2] * 2); if (a < 0.1) continue; x = Math.round(p[0] + Math.sin(y * 0.2 + p[2]) * 1.2 + (y > 50 ? (p[0] - 88) * (y - 50) * 0.09 : 0)); if (BL[y * BW + x - BX]) px(x, y, q, (0.35 + 0.45 * a) * v); } }); }
  if (S.ice > 0.03) { q = mix(k.wt, Q[1], 0.12); var q2 = mix(k.wt, Q[0], 0.4); IC.forEach(function (p, n) { var b = bend(k, S, p[0], BOT[p[0]]), l = Math.round(p[1] * S.ice); x = Math.round(p[0] + b[0]); y = Math.round(BOT[p[0]] + b[1]) + 1; if (l > 0) { vl(x, y - 1, l + 1, q2); px(x, y - 1, q); } if (Math.sin(k.t * 0.9 + p[0] * 0.4) > 0.9) px(x, y - 1, k.wt); }); }
}
/* light that falls through the leaves, and the shade under them */
function shade(k, S, Q) {
  var w = S.w, v = (w[0] * 0.9 + w[1] * 0.8 + w[2] * 0.85 + w[7] * 0.7 + w[9] * 0.4 + w[10] * 0.3 + (w[3] + w[8] + w[5] + w[6] + w[11]) * 0.45 + w[4] * 0.15) * k.dw, mn = k.k2 * (w[0] + w[1] + w[2] + w[7] + w[9] * 0.6) * 0.8, q = mix(Q[12], Q[13], 0.28), g = k.dw > 0.2 ? mix(Q[10], '#fff8c0', 0.45) : mix(Q[10], '#e8f4ff', 0.4), x, y, a, b, j, fl, sx = Math.sin(S.wp * 1.1) * (1 + S.am) + S.wp * 0.25, h, al;
  if (S.cov > 0.5) q = mix(q, k.sc, 0.5); fl = v * clamp((w[0] + w[1] + w[2] + w[7]) * 1.2, 0, 1) + mn; v += mn; var q0 = q[0] + 1e-7, q1 = q[1] + 1e-7, q2 = q[2] + 1e-7, g0 = g[0] + 1e-7, g1 = g[1] + 1e-7, g2 = g[2] + 1e-7, b0 = q0, b1 = q1, b2 = q2;
  if (v > 0.02) for (y = 50; y < H; y++) for (x = 40; x < W; x++) { if (y < HX[x]) continue; a = (x - 96 - (y - 56) * 1.4) / 46; b = (y - 58) / 6.6; a = 1 - a * a - b * b + (N1(x * 0.06 + y * 0.21) - 0.5) * 0.5; if (a <= 0) continue; a = Math.min(1, a * 5) * 0.64 * Math.min(1, v); j = (y * W + x) * 3; b0 = q0; b1 = q1; b2 = q2; if (fl > 0.05 && n2(x * 0.3 + sx * 0.5 + 3, y * 0.62 + sx * 0.14) > 0.63 - 0.05 * k.gu) { b0 = g0; b1 = g1; b2 = g2; a = Math.min(0.72, 0.72 * fl); } fb[j] += (b0 - fb[j]) * a; fb[j + 1] += (b1 - fb[j + 1]) * a; fb[j + 2] += (b2 - fb[j + 2]) * a; }
  /* low light: the trunk and its boughs throw long shadows away from sun or moon */
  v = k.k1 * 0.62 + k.k2 * 0.4; if (v > 0.02) { q = mix(Q[13], Q[12], 0.35); for (y = 54; y < H; y++) { a = y - 54; for (x = Math.round(88 + a * 3.2); x < 99 + a * 5; x++) px(x, y, q, v * (1 - a * 0.03)); } for (y = 52; y < H; y++) for (x = 102; x < W; x++) if (y >= HX[x] && (x - 102) * 0.3 + 52 > y) px(x, y, q, v * 0.5); }
}
/* shafts of sun or moon come down through the gaps */
var SHF = [[58, 30, 5, 0], [71, 32, 7, 1.7], [103, 33, 5, 3.4], [114, 34, 7, 5]];
function shafts(k, S) {
  var w = S.w, v = (w[0] + w[1] * 0.9 + w[2] * 0.7) * (k.dw + 0.62 * k.k2), q = C(k.dw > 0.2 ? '#fffbd0' : '#c4d8ff'), n, p, al, y, a, h, x; if (v < 0.03) return;
  for (n = 0; n < 4; n++) { p = SHF[n]; al = v * (0.17 + 0.1 * Math.sin(S.wp * 0.8 + p[3])) * (1 - w[1] + w[1] * pool(S, p[0] + 8) * 1.4); if (al < 0.02) continue; for (y = p[1]; y < 60; y++) { a = p[0] + (y - p[1]) * 0.5; h = p[2] * (0.6 + (y - p[1]) * 0.024); for (x = Math.round(a); x < a + h; x++) px(x, y, q, al * Math.min(1, (y - p[1]) / 5) * Math.min(1, (60 - y) / 6)); } }
}
/* grass on the rise bows with the wind */
var TU = null;
function tufts(k, S, Q) {
  var i, q, l, x, y, n, a = mix(Q[10], Q[17], 0.35), b = mix(Q[12], Q[13], 0.2), j; if (!TU) { TU = []; for (i = 0; i < 44; i++) { x = 2 + i * 2.9 + hsh(i * 3.3) * 2; y = HY(x) + 1 + hsh(i * 5.1) * (62 - HY(x)); if (x > 52 && y > 53 && x < 124 && Math.abs(x - 88) < 26 && i % 3) continue; if (x < 50) continue; TU.push([x | 0, y | 0, 2 + (hsh(i * 1.7) * 2 | 0), hsh(i * 9) * 6]); } }
  for (i = 0; i < TU.length; i++) { q = TU[i]; n = q[2] - Math.round(S.cov * 2.4); if (n < 1) continue; l = -S.gust * 2.2 - 0.35 - 0.5 * Math.sin(S.wp * 2 + q[0] * 0.12 + q[3] * 0.1); for (j = 0; j < n; j++) { px(Math.round(q[0] + l * j * j * 0.28), q[1] - j, j === n - 1 ? a : b); px(Math.round(q[0] + 2 + l * j * j * 0.24), q[1] - j + 1, j === n - 1 ? a : b); } }
}

/* ---------- far on the plain: the hut and three sheep; near the tree a stag in the mist, an owl by night ---------- */
function hut(k, S) {
  var L = S.win, w = nq(k, '#8cc4c4'), wd = nq(k, '#5c94a0'), rf = nq(k, '#e07868'), rd = nq(k, '#b4586c'), rl = nq(k, '#ffa488'), ir = nq(k, '#54506c'), cv = S.cov, X = 13, Y = 50;
  if (k.k1 > 0.05) wd = mix(wd, k.gold, 0.5 * k.k1);
  rect(X + 8, Y - 11, 2, 3, ir); hl(X + 2, Y - 9, 8, cv > 0.25 ? k.sc : rl); hl(X + 1, Y - 8, 10, cv > 0.45 ? k.sc : rf); hl(X, Y - 7, 12, cv > 0.8 ? k.sc : rd); if (cv > 0.7) hl(X + 3, Y - 10, 5, k.sc);
  rect(X + 1, Y - 6, 10, 6, w); vl(X + 10, Y - 6, 6, wd); hl(X + 1, Y - 6, 10, wd); rect(X + 7, Y - 5, 2, 5, nq(k, '#e8b45c')); rect(X + 2, Y - 5, 3, 3, mix(nq(k, '#4c6c90'), '#ffcc58', L)); hl(X, Y, 12, mix(k.Qq[12], k.Qq[13], 0.3), 0.8 * (1 - cv));
  if (L > 0.03) { gl9(k, X + 4, Y - 4, 13, '#ffa040', L * (0.08 + 0.16 * k.uW + 0.4 * k.nW)); gl9(k, X + 5, Y + 3, 9, '#ff9838', L * (0.12 * k.uW + 0.3 * k.nW)); }
}
function smoke(k, S) { var i, v = S.sm, p, x, y, n = 11, h; if (v < 0.05) return; var q = mix(k.Qq[2], '#ffffff', 0.25 + 0.4 * k.dw); for (i = 0; i < n; i++) { p = (k.t * 0.05 + i / n) % 1; y = 38 - p * 11 * (1 - 0.75 * Math.min(1, S.wn)); x = 21 - p * (6 + 18 * S.wn) + Math.sin(p * 6 + k.t * 0.3) * 1.2; h = 1 + Math.round(p * 1.4); rect(x, y - (h >> 1), 2, h, q, v * 0.7 * (1 - p)); rect(x - 1, y + 1 - (h >> 1), 2, 1, q, v * 0.4 * (1 - p)); } }
/* they graze apart in good weather and draw together in bad */
var FLK = [[109, 118, 49, 3, '#fff4e4', '#6c5470', 0.31], [118, 121.5, 50, 3, '#b8acc0', '#443c5c', 0.23], [104.6, 115, 50, 2, '#ffffff', '#5c4868', 0.43]];
function flock(k, S) {
  var i, f, c, to, bad = S.on > 4 && S.on !== 10 || S.td === 2, d, x, y, dn; if (!S.fl) S.fl = FLK.map(function (f) { return { x: f[bad ? 1 : 0] + 1e-9, l: -1, w: 0 }; });
  for (i = 0; i < 3; i++) { f = FLK[i]; c = S.fl[i]; to = bad ? f[1] : f[0] + Math.round(Math.sin(k.t * f[6] * 0.35 + i * 2) * 1.6); d = to - c.x; if (Math.abs(d) > 0.6) c.w = 1; if (Math.abs(d) < 0.08) c.w = 0; if (c.w) { c.l = d > 0 ? 1 : -1; c.x += clamp(d, -k.dt * 1.1, k.dt * 1.1); }
    x = Math.round(c.x); y = f[2]; dn = !bad && !c.w && Math.sin(k.t * f[6] + i) > -0.3 ? 1 : 0; rect(x - 1, y - 3, f[3], 2, nq(k, f[4])); px(x - 1, y - 1, nq(k, f[5])); px(x + f[3] - 2, y - 1, nq(k, f[5])); px(c.l > 0 ? x + f[3] - 1 : x - 2, y - 3 + dn, nq(k, f[5])); }
}

var OWN = [1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 0, 0];
function owl(k, S) {
  var on = S.td === 2 && OWN[S.on] && (S.td !== 2 || k.t % 52 < 44), T = S.owl, b = bend(k, S, 66, 29), x0 = 66 + b[0], y0 = 27 + b[1], a, d, w, e, x, y, u; if (S.ca > (on ? 4 : 0.6) || T.p > 0 && T.p < 1) T.p = clamp(T.p + k.dt * (on ? 0.4 : -0.45), 0, 1); if (T.p <= 0) return; T.t += k.dt;
  a = nq(k, '#d08c58'); d = nq(k, '#74465c'); w = nq(k, '#fff0d4'); e = '#30243c'; a = mix(a, '#b8c4f0', 0.14 * k.nW);
  if (T.p < 1) { u = 1 - smooth01(T.p, 0, 1); x = Math.round(x0 - u * 90); y = Math.round(y0 - 4 - Math.sin(u * PI) * 5 + u * 6); var f = Math.sin(T.t * 11) > 0, dr = on ? 1 : -1; rect(x - 2, y, 5, 3, a); rect(dr > 0 ? x + 2 : x - 3, y - 1, 2, 3, w); px(dr > 0 ? x + 3 : x - 3, y, e); if (f) { rect(x - 2, y - 4, 2, 4, d); rect(x + 1, y - 3, 2, 3, a); hl(x - 3, y - 4, 3, w); } else { rect(x - 2, y + 3, 2, 3, d); rect(x + 1, y + 3, 2, 2, a); } rect(dr > 0 ? x - 4 : x + 3, y + 1, 2, 2, d); return; }
  x = Math.round(x0); y = Math.round(y0); var tn = Math.sin(k.t * 0.5), hx = tn > 0.5 ? 1 : tn < -0.5 ? -1 : 0, bl = k.t * 0.23 % 1 > 0.95, pu = S.on === 5 || S.on === 7 || S.on === 8 ? 1 : 0;
  rect(x - 2, y - 4, 5, 3, a); rect(x - 1, y - 1, 3, 1, a); vl(x - 2, y - 4, 3, d); vl(x + 2, y - 4, 3, d); rect(x - 1, y - 4, 3, 3, w); px(x, y - 3, a); px(x - 1, y - 2, a); px(x + 1, y - 2, a); px(x - 1, y, '#f0b850'); px(x + 1, y, '#f0b850'); y += pu;
  rect(x - 2, y - 7, 5, 3, a); px(x - 2, y - 8, d); px(x + 2, y - 8, d); rect(x - 1 + (hx > 0 ? 1 : hx < 0 ? -1 : 0), y - 6, 3, 2, w); if (!bl) { px(x - 1 + hx, y - 6, '#ffc828'); px(x + 1 + hx, y - 6, '#ffc828'); } else { px(x - 1 + hx, y - 6, d); px(x + 1 + hx, y - 6, d); } px(x + hx, y - 5, '#e88030');
}
/* a stag stands far off in the mist */
function fogs(k, q, wf, m) {
  var x, y, t = k.t, b, c, v, j, z; if (wf < 0.02) return; for (x = 0; x < W; x++) { b = (N1(x * 0.02 - t * 0.02 + m * 5) - 0.5) * 9; c = (0.74 + 0.5 * N1(x * 0.03 + m * 3 + t * 0.03)) * wf; for (y = m === 1 ? 26 : m === 2 ? 20 : 44; y < H; y++) { z = y + b; if (m === 1) v = clamp((z - 28) / 12, 0, 1) * 0.9 * (1 - 0.4 * clamp((y - 45) / 13, 0, 1)); else if (m === 2) v = 0.2 + 0.34 * clamp((z - 22) / 18, 0, 1) * (x < 40 ? 1.4 : 1) * clamp((62 - z) / 10, 0, 1); else v = clamp((z - 48) / 10, 0, 1) * 0.42; v *= c; if (v > 0.95) v = 0.95; if (v < 0.02) continue; j = (y * W + x) * 3; fb[j] += (q[0] - fb[j]) * v; fb[j + 1] += (q[1] - fb[j + 1]) * v; fb[j + 2] += (q[2] - fb[j + 2]) * v; } }
}
/* light on the actors: an edge on the side of the sun, moon or flash, a long shadow away from it */
/* ---------- rain, hail, sleet, snow: one pool; everything falls to the left ---------- */
function land(x) { var r = Math.random(); if (x > BX + 6 && x < W && TOP[x | 0] < 40 && r < 0.66) return TOP[x | 0] + 1 + Math.random() * 12; x = clamp(x | 0, 0, W - 1); if (r > 0.86) return 42 + Math.random() * (HX[x] - 42); return HX[x] + 1 + Math.random() * (62 - HX[x]); }
function fall(k, S) {
  var I = S.I, i, q, n = 180, x, y, j, A = S.dp, to = [0, 0, 0, 0, 0, 0], g; if (S.ct > 2.6) { if (S.on === 5) to[0] = 0.42; if (S.on === 6) to[1] = 0.95; if (S.on === 7) to[2] = 0.34; if (S.on === 8) to[3] = 0.42; if (S.on === 9) to[4] = 0.42; if (S.on === 11) to[5] = 0.7; }
  for (i = 0; i < 6; i++) I[i] = to[i] > I[i] ? Math.min(to[i], I[i] + k.dt * (0.012 + I[i] * 0.45)) : Math.max(to[i], I[i] - k.dt * (0.02 + I[i] * 0.4)); var sum = Math.min(1, I[0] + I[1] + I[2] + I[3] + I[4] + I[5]);
  if (!A) { A = S.dp = []; for (i = 0; i < n; i++) A.push({ k: -1, w: 0, f: i % 3 ? 1 : 0.7 }); S.sp = []; if (S.ct > 90) { for (i = 0; i < 6; i++) I[i] = to[i]; for (i = 0; i < n; i++) pick(A[i], 1); } }
  function pick(q, warm) { var r = Math.random(), z = 0, m; q.k = -1; for (m = 0; m < 6; m++) { z += I[m]; if (r < z) { q.k = m; break; } } q.w = Math.random() * 0.9; if (q.k < 0) return; q.y = warm ? Math.random() * 60 : -2 - Math.random() * 26; q.s = -[0.16, 0.02, 0.1, 0.26, 0.3, 0.68][q.k]; var X = Math.random() * 128; q.l = land(X); q.x = X - q.s * (q.l - q.y); q.b = 0; q.h = Math.random() * 6; q.v = [66, 104, 74, 52, 6.5, 92][q.k] * (0.85 + Math.random() * 0.3) * (q.k === 4 ? 0.8 + q.f * 0.3 : 1); if (q.y > q.l) q.y = q.l - 1; }
  var c1 = nq(k, '#f4faff'), c2 = nq(k, '#b4ccec'), cs = k.wt; if (k.dw < 1) c1 = mix(c1, '#c4d8f8', 0.5 * (1 - k.dw));
  for (i = 0; i < n; i++) { q = A[i]; if (q.k < 0) { q.w -= k.dt; if (q.w < 0 && sum > 0.004) pick(q); continue; }
    if (q.b) { q.vy += 95 * k.dt; q.y += q.vy * k.dt; q.x += q.s * k.dt; g = q.st ? HX[clamp(q.x | 0, 0, 127)] + q.of : q.l; if (q.y > g) { q.y = g; q.b++; q.vy = q.st ? -13 : -9; if (q.st) q.s *= 1.12; if (q.b > (q.st ? 7 : 2)) { q.k = -1; continue; } } rect(q.x, q.y - 1, 2, 2, cs); continue; }
    q.y += q.v * k.dt; q.x += q.v * q.s * k.dt;
    if (q.y >= q.l) { x = clamp(q.x | 0, 0, 127); if (q.k === 2) { q.st = q.l > HX[x]; q.of = q.l - HX[x]; q.b = 1; q.y = q.l; q.vy = -18 - Math.random() * 12; q.s = q.st ? (x < TX ? -1 : 1) * (6 + Math.random() * 8) : Math.random() * 16 - 8; continue; } if (q.k !== 4 && S.sp.length < 46) S.sp.push([q.x, q.l, 0, q.k]); pick(q); if (q.k >= 0) { var ny = -2 - Math.random() * 20; q.x += q.s * (ny - q.y); q.y = ny; } continue; }
    x = q.x; y = q.y; if (q.k === 4) { x = Math.round(x + Math.sin(k.t * 0.9 + q.h) * 1.8); y = Math.round(y); if (q.f === 1) rect(x, y, 2, 2, cs); else px(x, y, cs); continue; } if (q.k === 2) { rect(x, y, 2, 2, cs); continue; }
    if (q.k === 3) { if (i & 1) { px(x, y, cs); px(x + 1, y, cs); px(x, y + 1, c2); } else for (j = 0; j < 3; j++) px(x - j * q.s, y - j, c2, 0.9 - j * 0.2); continue; }
    var L = [4, 9, 0, 0, 0, 6][q.k] - (q.f < 1 ? 2 : 0); for (j = 0; j < L; j++) px(x - j * q.s, y - j, j < 2 && q.f === 1 ? c1 : c2, (q.f < 1 ? 0.55 : 0.9) * (1 - j / L * 0.6)); }
  for (i = S.sp.length - 1; i >= 0; i--) { q = S.sp[i]; q[2] += k.dt * 3.6; if (q[2] > 1) { S.sp.splice(i, 1); continue; } var f = q[2]; px(q[0] - 1 - f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); px(q[0] + 1 + f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); }
}
/* what comes off the tree: leaves 0, drops 1, slush 2, powder snow 3 */
function heavens(k, S, Q, lf, gq, am) {
  var w = S.w, x, y, h, q, v, bow = smooth01(S.bw, 0, 1) * clamp(1 - k.nW * 4, 0, 1); for (y = 0; y < CH + 1; y++) row(y, g3([Q[0], Q[1], Q[2]], Math.pow(y / CH, 1.1)));
  var clr = w[0] + w[1] + w[2] + w[7] * 0.7 + w[10] * 0.5; if (k.nW > 0.02) { k.storm = k.rain = k.snow = k.cloudy = false; wStars(k, 0, 34, 44, 61, clr * k.nW); }
  v = (k.k1 + w[4] * 0.7 * k.uW) * (1 - smooth01(S.w[10], 0, 0.5)); if (v > 0.02) { q = mix('#ffb060', Q[6], 0.3); halo(44, 37, 50, q, 0.42 * v); halo(44, 37, 20, q, 0.55 * v); v = k.uW * (w[0] + w[1] + w[2] + w[7] + w[10] + (w[9] + w[4]) * 0.7); if (v > 0.03) disc(44, Math.round(36 + 14 * k.nW), 6, '#fff2c0', Math.min(1, v * 1.3)); }
  v = w[4] * k.dw; if (v > 0.02) { halo(17, 24, 24, '#fff4d0', 0.5 * v); disc(17, 24, 4, '#fffcee', 0.7 * v); }
  v = (w[0] + w[1] + w[2] + w[4] * 0.7 + w[7] * 0.8 + w[10] * 0.0 + w[9] * 0.3) * k.nW * (1 - smooth01(S.w[10], 0, 0.5)); if (v > 0.02) { x = 20; y = Math.round(24 + 20 * (1 - k.nW)); halo(x, y, 30, '#8ca4e8', 0.55 * v); if (w[4] > 0.05) halo(x, y, 44, '#a8bce8', 0.4 * w[4] * k.nW); disc(x, y, 5, '#fbf4dc', v); rect(x - 3, y - 2, 2, 3, '#d8d4cc', v); rect(x + 1, y + 1, 2, 2, '#d8d4cc', v); px(x, y - 3, '#e4e0d4', v); }
  cshade(S, ramp([Q[3], Q[4], Q[5], Q[6]]), lf, am, C(gq));
  if (S.sfr.on) STORMF.draw(S.sfr, fb, W, H, [k.dw, k.uW, k.nW], [Q[0], Q[1], Q[2]], null, null);
  if (bow > 0.02) { var RQ = ['#ff6464', '#ffac48', '#fff080', '#68e8a0', '#58b4ff', '#b088f4'].map(C); for (y = 0; y < CH; y++) for (x = 0; x < W; x++) { var rd = Math.sqrt((x - 70) * (x - 70) + (y - 60) * (y - 60)); if (rd < 72 && rd >= 64) px(x, y, RQ[Math.min(5, (72 - rd) / 8 * 6 | 0)], 0.56 * bow * Math.min(1, (72 - rd) * 1.2, (rd - 63.4) * 1.2)); } }
}
var SUN9 = [1, 0.9, 1, 0.22, 0, 0, 0, 1, 0.08, 0.7, 0.85, 0.35], MOO9 = [1, 0.9, 1, 0.1, 0.15, 0, 0, 0.9, 0, 0.5, 0.1, 0], FWS = [0, 0, 0, 0, 0, 0.38, 1, 0.05, 0.3, 0, 0, 0.6], WIN = [0.1, 0.16, 0.9, 0.1, 0, 0.14, 0.1, 0.22, 0.2, 0.05, 0, 1.4], DEN = [1, 1, 1, 0.97, 1, 1, 1, 1, 0.88, 0.8, 1, 0.92], COV = [0, 0, 0, 0, 0, 0, 0, 0.2, 0.42, 1, 0, 0];
/* a stag stands at the edge of the rise; only thick mist brings and hides it */
function stag(k, S) {
  var v = smooth01(S.w[4], 0.74, 0.96), a = v * clamp(0.62 + 0.36 * Math.sin(k.t * 0.3 + 0.6), 0, 1), x = 52, y = Math.round(HY(52)) + 1, q, hd = Math.sin(k.t * 0.21); if (a < 0.03) return; q = mix(k.Qq[13], k.Qq[9], 0.1);
  function R(b, c, w, h) { rect(x - b - w + 1, y + c, w, h, q, a); } R(-4, -8, 8, 3); R(-4, -5, 7, 1); R(-4, -5, 1, 5); R(-2, -4, 1, 4); R(2, -4, 1, 4); R(3, -5, 1, 5); R(-5, -8, 1, 2);
  var n = hd > -0.3 ? 0 : 1; R(3, -11 + n, 2, 4 - n); R(3, -13 + n, 3, 2); R(6, -12 + n, 1, 1); R(3, -15 + n, 1, 2); R(2, -17 + n, 1, 2); R(1, -16 + n, 1, 1); R(5, -15 + n, 1, 2); R(6, -17 + n, 1, 2); R(7, -16 + n, 1, 1);
}
/* now and then a bough lets go: snow or slush slides off and it springs up, or a breath of wind shakes the drops down */
var RLX = [50, 112, 66, 40, 120, 76];
function release(k, S) {
  var r = S.rel, on = S.on, kd = S.cov > 0.35 ? (on === 8 ? 2 : 3) : on === 5 || on === 6 || S.wt > 0.3 && on !== 11 ? 1 : 0, i, x; r.t -= k.dt;
  if (r.t < 0 && r.a <= 0.12) { r.n = (r.n + 1) % RLX.length; r.x = RLX[r.n]; r.t = 9 + r.n % 3 * 1.5; r.g = 0; r.k = kd; r.on = kd > 0; if (!kd) r.t = 2; }
  if (r.on) { r.g += k.dt; if (r.g < 0.7) { if (r.k > 1) r.a = Math.max(r.a, smooth01(r.g / 0.7, 0, 1)); for (i = 0; i < (r.k === 1 ? 2 : 3); i++) if (S.lv.length < 90) { x = clamp(r.x + (Math.random() + Math.random() - 1) * 13, 28, 126); S.lv.push([x, BOT[x | 0] - (r.k > 1 ? Math.random() * 7 : 0), r.k, 0, 0, 0]); } } r.o = r.k === 1 ? 0 : -1.6 * Math.exp(-r.g * 0.9) * Math.sin(r.g * 4.2); if (r.g > 5) { r.on = false; r.o = 0; } }
  if (!r.on || r.g > 0.7) r.a = Math.max(0, r.a - k.dt / 8);
}
/* what comes off the tree: leaves 0, drops 1, slush 2, powder snow 3 */
function shed(k, S) {
  var L = S.lv, i, q, w = S.w, r, x, wn = S.wn, LC = [k.Qq[16], k.Qq[17], nq(k, '#ffbc50'), k.Qq[15]], v, a, b;
  r = 0.5 * (1 - S.cov) + 0.9 * w[0] + 0.8 * w[1] + 8 * w[2] + 16 * w[11] + 2 * w[3] + 2.4 * w[7] + (S.den > S.dto + 0.01 ? 7 : 0) + 3.4 * (1 - S.cov) * S.fa * (S.fx > 20 && S.fx < 130 ? 1 : 0);
  if (Math.random() < r * k.dt && L.length < 60) { x = 32 + Math.random() * 92; L.push([x, Math.min(32, BOT[x | 0]) * (0.4 + Math.random() * 0.6), 0, Math.random() * 6, Math.random() * 4 | 0, 0]); }
  for (i = 0; i < 2; i++) if (Math.random() < (w[5] * 5 + w[6] * 14 + w[8] * 3 + w[11] * 3 + S.wt * 1.5) * k.dt && L.length < 80) { x = i ? IC[Math.random() * IC.length | 0][0] : 30 + Math.random() * 96; L.push([x, BOT[x | 0], 1, 0, 0, 0]); }
  if (Math.random() < (w[8] * 0.9 + (S.cov > 0.15 && S.on < 7 ? 3.4 : 0) + w[9] * 0.2) * k.dt && L.length < 80) { x = 32 + Math.random() * 92; L.push([x, BOT[x | 0] - 2, S.on === 9 ? 3 : 2, 0, 0, 0]); }
  a = k.wt; b = mix(k.wt, k.Qq[1], 0.2);
  for (i = L.length - 1; i >= 0; i--) { q = L[i]; x = clamp(q[0] | 0, 0, 127); if (q[2] === 0) { if (q[1] >= HX[x] + 2 + q[3] * 0.9) { if (wn > 0.3) q[0] -= k.dt * 26 * wn; q[5] += k.dt; if (q[5] > 3.4) { L.splice(i, 1); continue; } } else { q[0] -= k.dt * (3 + wn * 40) * (0.7 + q[4] * 0.14); q[1] += k.dt * (4.6 + Math.sin(k.t * 2 + q[3]) * 3 - wn * 2); } if (q[0] < -2) { L.splice(i, 1); continue; } rect(q[0] + Math.sin(k.t * 1.7 + q[3]) * 1.4, q[1], 2, q[5] || Math.sin(k.t * 5 + q[3]) > 0 ? 1 : 2, LC[q[4]]); continue; }
    q[3] += k.dt * (q[2] === 3 ? 30 : 80); q[1] += q[3] * k.dt; v = Math.min(62, HX[x] + 1 + (x * 7 % 6)); if (q[1] > v) { if (q[4] > 0.5) { L.splice(i, 1); continue; } q[4] += k.dt * 2; q[1] = v; q[3] = 0; if (q[2] === 1) { px(q[0] - 1, v - 1, a, 0.7); px(q[0] + 1, v - 1, a, 0.7); } else hl(q[0] - 1, v, 4, k.sc); continue; }
    if (q[2] === 1) rect(q[0], q[1], 1, 2, b); else if (q[2] === 2) { rect(q[0], q[1], 2, 2, k.sc); px(q[0] + 1, q[1] - 1, k.sc); } else { rect(q[0], q[1], 2, 2, k.sc); px(q[0] - 1, q[1] - 2, k.sc, 0.7); px(q[0] + 2, q[1] - 3, k.sc, 0.6); } }
}
/* rain water: puddles between the roots, runnels down both sides of the rise */
var PUD = [[70, 63, 8], [112, 62, 8], [56, 60, 5], [121, 59, 5]], RUN = [[78, -1, 5], [72, -1, 9], [98, 1, 5], [104, 1, 9]];
function water(k, S, Q) {
  var v = clamp(S.fw * 1.5, 0, 1), q = mix(Q[2], Q[1], 0.4), ice = S.w[8], i, h, x, y, a, n, p, d = mix(q, Q[0], 0.4); if (v > 0.04) for (n = 0; n < 4; n++) { p = PUD[n]; h = Math.round(p[2] * clamp(v * 1.4 - n * 0.12, 0, 1)); if (h > 1) { hl(p[0] - h, p[1], h * 2, q); hl(p[0] - h + 2, p[1] - 1, h * 2 - 5, q); hl(p[0] - h + 3, p[1] + 1, h * 2 - 5, d); if (ice > 0.3) { hl(p[0] - h - 1, p[1], 3, k.sc, ice); hl(p[0] + h - 3, p[1] - 1, 4, k.sc, ice); hl(p[0] - h + 2, p[1] + 1, 4, k.sc, ice); } } }
  v = clamp((S.fw - 0.6) * 2.6, 0, 1); if (v > 0.05) { a = mix(q, '#ffffff', 0.35); for (n = 0; n < 4; n++) { p = RUN[n]; h = 46 * v; for (i = 0; i < h; i++) { x = p[0] + p[1] * i; if (x < 0 || x > 127) break; y = Math.round(HY(x) + p[2] * (0.5 + 0.5 * Math.min(1, i / 20)) + Math.sin(i * 0.22 + n) * 0.9); d = Math.sin(i * 0.5 - k.t * 9 + n * 2); px(x, y, d > 0.35 ? a : q, 0.9); if (n & 1) px(x, y + 1, q, 0.6); } } }
}
/* evening mist along the brook */
function mist(k, S, q, v) { var x, y, a, j; if (v < 0.03) return; for (y = 42; y < 56; y++) for (x = 0; x < W; x++) { if (y >= HX[x]) continue; a = n2(x * 0.05 - k.t * 0.05 + y * 0.03, y * 0.3 + 14) * 1.5 - 0.42; if (a <= 0) continue; a = Math.min(1, a) * v * Math.min(1, (y - 41) / 3) * Math.min(1, (56 - y) / 4); j = (y * W + x) * 3; fb[j] += (q[0] - fb[j]) * a; fb[j + 1] += (q[1] - fb[j + 1]) * a; fb[j + 2] += (q[2] - fb[j + 2]) * a; } }
function changing(k, S, Q) { var v = S.w[1] * (1 - 0.45 * k.nW), q, x, y, h, j; if (v < 0.03) return; q = mix(Q[12], Q[3], 0.45); for (y = 50; y < H; y++) for (x = 0; x < W; x++) { if (y < HX[x]) continue; h = x + (y - 54) * 0.7 - S.px; h -= Math.round(h / 104) * 104; h = smooth01(Math.abs(h) / 26, 0.75, 1.15) * 0.52 * v; j = (y * W + x) * 3; fb[j] += (q[0] - fb[j]) * h; fb[j + 1] += (q[1] - fb[j + 1]) * h; fb[j + 2] += (q[2] - fb[j + 2]) * h; } }
var FRO = [1, 0.7, 0.6, 0.5, 0, 0.35, 0.2, 0.5, 0.3, 0.3, 0, 0.7], VLB = [[31, 39], [36, 39], [40, 40], [63, 41], [68, 41], [121, 41], [115, 41]];
W3.add({ id: 'lonetree', name: 'Lone Tree', how: 'One monumental old tree on a rise: its crown reaches over most of the picture, its roots over the ground. Behind it a rolling plain with a winding brook, a far hut and three far sheep. Clear: light plays over bark and roots, breaths of wind cross crown and grass. Partly: tree and plain are lit and shaded in turn. Windy: leaves stream, the grass runs in waves. Cloudy: leaves drift down. Fog: the plain is gone, a stag stands at the edge. Rain drips from the crown, a downpour runs down the bark and floods the brook, hail hops, sleet hangs ice on the twigs, snow bends the boughs until one lets go. Lightning glows in a far cloud. Storm throws the crown about. At dusk the sun shines in under the boughs, by night the moon and an owl',
  ev: [
    { id: 'birds', mean: 500, dur: 12, noNight: true, ok: function (q) { return !q.storm; }, start: function (e) { e.b = []; for (var i = 0; i < 9; i++) e.b.push([rR(-9, 9), rR(-8, 6), rR(0.8, 1.3), rR(0, 6)]); }, draw: function (e, q) { e.b.forEach(function (b) { var p = clamp(e.p * 1.2 - 0.05 * Math.abs(b[0]) / 9, 0, 1), x = 60 + b[0] - p * 80 * b[2], y = 33 + b[1] * 0.4 + Math.sin(p * 2.2) * -9 * b[2]; ebird(Math.round(x), Math.round(y), Math.sin(e.tt * 7 + b[3]) > 0, sil(q), env(p, 0.04, 0.8)); }); } },
    { id: 'geese', mean: 700, dur: 16, noNight: true, ok: function (q) { return !q.storm; }, draw: function (e, q) { for (var i = -3; i <= 3; i++) { var X = Math.round(-14 + e.p * 74 - Math.abs(i) * 4), Y = Math.round(28 + i * 1.6 - e.p * 3), d = Math.sin(e.tt * 5 + i) > 0 ? -1 : 1, sc = sil(q); if (X > 40) continue; er(X - 1, Y, 2, 1, sc, 0.8); ep(X - 2, Y + d, sc, 0.8); ep(X + 1, Y + d, sc, 0.8); } } }
  ],
  draw: function (c, o) {
  var k = wk(c, o), t = k.t, S = c.st.lt10, x, y, i, j, n, q, v, on = o.page && IX[o.page] !== undefined ? IX[o.page] : k.storm ? 11 : k.snow ? 9 : k.rain ? 5 : k.cloudy ? 3 : o.wind >= 20 ? 2 : 0, td, fresh = !S; k.fl = 0; country(); plant();
  if (!S) { S = c.st.lt10 = { on: on, w: new Float64Array(12), v: new Float64Array(12), ct: 99, ca: 99, up: 1e-9, el: k.el, cov: COV[on] + 1e-9, fw: FWS[on] + 1e-9, den: DEN[on] - 1e-9, wn: WIN[on] + 1e-9, gu: WIN[on] + 1e-9, I: [0, 0, 0, 0, 0, 0], wp: 1e-9, wf0: 2 + 1e-9, fx: 99.5, fa: 1e-9, gust: 1e-9, cx: 1e-9, sag: 0, wet: 1e-9, bt: -1, bw: 1e-9, hold: 75, lv: [], lt: 1e-9, lnx: 3 + 1e-9, ln9: 0, lx: 14, ly: 20, win: 1e-9, sm: 1 - 1e-9, wt: 1e-9, kb: new Float32Array(W * 44 * 3), fl: null, A: null, B: null, N: null, dp: null, sp: null, ct0: 0, px: 84.5, ice: on === 8 ? 1 : 1e-9, owl: { p: 0, t: 0 }, am: 1e-9, ln: 1e-9, lfl: 1e-9, rel: { x: 50, a: 1e-9, o: 1e-9, g: 9, t: 4, n: 0, k: 0, on: false }, dto: 1, need: false, bs: 1e-9, fr: 0, cy: 0, cy2: 1e-9, td: 0, fresh: true }; for (i = 0; i < 12; i++) S.w[i] = S.v[i] = i === on ? 1 : 0; S.td = k.el > 0.36 ? 0 : k.el > -0.12 ? 1 : 2; }
  S.fresh = fresh; if (S.on !== on) { S.on = on; S.ct = 0; S.ca = 0; } S.ct += k.dt; S.ca += k.dt;
  var e = 1 - Math.exp(-k.dt * 0.5), w = S.w; for (i = 0; i < 12; i++) { S.v[i] += ((i === on ? 1 : 0) - S.v[i]) * e; w[i] += (S.v[i] - w[i]) * e; }
  S.el += (k.el - S.el) * (1 - Math.exp(-k.dt * 0.35)); k.el = S.el; td = k.el > (S.td === 0 ? 0.32 : 0.4) ? 0 : k.el > (S.td === 2 ? -0.08 : -0.16) ? 1 : 2; if (td !== S.td) { S.td = td; S.ca = 0; }
  k.dw = clamp((k.el - 0.12) / 0.5, 0, 1); if (k.dw > 0.996) k.dw = 1; if (k.dw < 0.004) k.dw = 0; k.nW = k.dw > 0 ? 0 : 1 - clamp((k.el + 0.4) / 0.5, 0, 1); if (k.nW > 0.996) k.nW = 1; k.uW = 1 - k.dw - k.nW;
  k.lx = -0.72 * k.dw - 0.8 * k.uW - 0.9 * k.nW; k.ly = -0.72 * k.dw + 0.42 * k.uW - 0.3 * k.nW; S.up += k.dt * (0.03 + w[2] * 0.05 + w[11] * 0.05);
  function go(n, to, r, d) { if (S.ct > (d || 0)) S[n] += clamp(to - S[n], -r * k.dt, r * k.dt); }
  S.dto = DEN[on]; go('cov', COV[on], 0.075, on > 6 && on < 10 ? 5 : 2.5); go('fw', FWS[on], 0.09, on === 5 || on === 6 || on === 11 || on === 8 ? 4.5 : 3); go('den', DEN[on], 0.03, 3); go('wn', WIN[on], 0.16); go('ice', on === 8 ? 1 : 0, on === 8 ? 0.12 : 0.2, on === 8 ? 5 : 1);
  /* gusts: the wind swells and drops; in light air a single breath goes over crown and grass */
  v = 0.72 + 0.4 * Math.sin(t * 0.55) + 0.16 * Math.sin(t * 1.27 + 1); k.gu = S.wn * v; S.gust = Math.min(1.5, k.gu); S.wp += k.dt * (0.55 + S.wn * 1.5); S.am = 0.18 * Math.min(1, S.wn * 6) + S.wn * 1.5 * v; S.ln = S.wn * S.wn * 2.6 * (0.7 + 0.4 * v);
  S.wf0 += k.dt * (1 + 0.5 * w[2] + 0.7 * w[11]); S.fx = front(k, S); S.fa = 0; for (i = 0; i < 12; i++) S.fa += w[i] * FRO[i]; S.cx += k.dt * (0.11 + 0.3 * w[2] + 0.22 * w[11] + 0.06 * w[1]);
  if (on === 5 || on === 6 || on === 11) S.wt = fresh ? 1 : Math.min(1, S.wt + k.dt * (S.ct > 3 ? 0.14 : 0)); else S.wt = Math.max(0, S.wt - k.dt / 30);
  /* the hut's window */
  S.need = td > 0 || on === 5 || on === 6 || on === 11 || on === 8; if (fresh) S.win = S.need ? 1 : 0; S.win = clamp(S.win + k.dt * (S.need && S.ca > 2 ? 0.5 : S.need ? 0 : -0.4), 0, 1);
  S.px -= k.dt * 7; if (S.px < 14) S.px += 104;
  if (fresh && td === 2 && OWN[on]) S.owl.p = 1; release(k, S);
  /* colours of the hour */
  var Q = []; for (j = 0; j < 18; j++) { q = [1e-7, 1e-7, 1e-7]; for (i = 0; i < 12; i++) if (w[i] > 0.002) for (n = 0; n < 3; n++) q[n] += w[i] * (PD[i][j][n] * k.dw + PU[i][j][n] * k.uW + PN[i][j][n] * k.nW); Q[j] = q; } k.Qq = Q;
  k.k1 = k.k2 = 0; for (i = 0; i < 12; i++) { k.k1 += w[i] * SUN9[i] * k.uW; k.k2 += w[i] * MOO9[i] * k.nW; } k.gold = mix('#ffd070', Q[6], 0.35); k.A1 = mix(mix(Q[12], Q[3], 0.4), '#1c2038', 0.15); k.A2 = mix(mix(Q[11], Q[5], 0.4), '#4c64b0', 0.4); k.b1 = 1.02; k.b2 = 0.78 + 0.1 * w[9] + 0.2 * w[10] + 0.1 * w[11]; k.wl = 0; k.tc = {}; k.wt = T3(k, '#ffffff', '#fff0e4', '#d4e2ff'); k.sc = mix(T3(k, '#ffffff', '#ffe8e0', '#d4e4ff'), w[9] > 0.01 ? Q[10] : Q[5], 0.2); k.Q = [];
  if (fresh || S.fr & 1) cfield(S, k); /* on the frames that do not paint the sky */
  S.lnx -= k.dt; if (S.lnx < 0 && (on === 11 && w[11] > 0.8)) { S.lt = 1; S.lnx = 5.6 + Math.random() * 3; S.ln9 = (S.ln9 + 1) % 4; S.lx = on === 10 ? [14, 22, 10, 20][S.ln9] : [22, 60, 12, 40][S.ln9]; S.ly = on === 10 ? [20, 13, 24, 22][S.ln9] : [8, 12, 16, 7][S.ln9]; } S.lt = Math.max(0, S.lt - k.dt * 0.62); var lf = Math.pow(Math.sin(S.lt * PI), 2) * (w[11] * 0.6), gq = mix('#ffe0d4', '#ffe0f0', k.nW), am = 0;
  var sf = S.sfr || (S.sfr = STORMF.make({ id: 'lonetree', x0: 0, x1: 128, y1: 36, top: 1, base: 24, ground: 33, size: 'medium', free: [0, 42], light: 1, from: -1 })); STORMF.step(sf, w[10], k.t); S.lfl = Math.max(lf, sf.flash) * 0.9;
  if (on === 5 || on === 6) { S.wet = Math.min(10, S.wet + k.dt); S.bt = -1; } else if (on > 1 || k.nW > 0.05) { S.wet = 0; S.bt = -1; } else { if (S.wet >= 9) { S.bt = 0; S.hold = 65 + Math.random() * 20; } S.wet = 0; } if (S.bt >= 0) { S.bt += k.dt; if (S.bt > S.hold + 9) S.bt = -1; } S.bw = clamp(S.bw + k.dt * (S.bt > 4 ? 0.17 : on < 2 ? -0.1 : -0.35), 0, 1);
  S.fr++; 
  if (fresh || S.fr & 1) { heavens(k, S, Q, lf, gq, am); keep(S.kb, 44); } else keep(S.kb, 44, 1);
  lands(Q); paint(k, S, 28, 62, false); shadows(k, S, Q);
  /* showers far off over the plain */
  q = mix(Q[4], Q[5], 0.4); v = w[5] * 0.75 + w[6] * 0.55 + w[7] * 0.6 + w[8] * 0.5 + w[11] * 0.8 + w[3] * 0.45; veil(k, q, 150 - (t * 2.6 + 95) % 190, 17, 20, v, 0.45); veil(k, q, 150 - (t * 2.6) % 190, 12, 20, v * 0.8, 0.45); veil(k, mix(Q[3], Q[4], 0.6), 14, 12, 31, w[1] * 0.4, 0.4);
  brook(k, S, Q);
  if (k.dw < 0.9) for (n = 0; n < 7; n++) if (S.win * 7 > n + 0.5) hl(VLB[n][0], VLB[n][1], 2, '#ffd070', (1 - k.dw) * (1 - w[4] * 0.85));
  waves(k, S, Q);
  S.sm = clamp(1 - w[10] * 1.4 - w[11] * 1.2, 0, 1); smoke(k, S); hut(k, S); flock(k, S); mist(k, S, mix(Q[2], '#ffffff', 0.12), (w[0] * 0.6 + w[1] * 0.3 + w[10] * 0.2 + w[9] * 0.3) * (k.uW * 0.7 + k.nW));
  var fq = mix(Q[2], '#ffffff', 0.08 * k.dw); fogs(k, fq, w[4], 1);
  paint(k, S, 50, 64, true); wavesHill(k, S, Q); changing(k, S, Q); shade(k, S, Q); water(k, S, Q); tufts(k, S, Q); if (w[4] > 0.02) { fogs(k, fq, w[4] * 0.8, 2); stag(k, S); }
  crown(k, S, Q); onbark(k, S, Q); shafts(k, S); owl(k, S);
  if (w[4] > 0.02) fogs(k, fq, w[4], 3);
  q = k.Q; k.Q = null; for (i = 0; i < q.length; i++) halo(q[i][0], q[i][1], q[i][2], q[i][3], q[i][4]);
  shed(k, S); fall(k, S);
} });
