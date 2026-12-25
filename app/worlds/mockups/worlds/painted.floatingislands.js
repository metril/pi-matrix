/* Floating Islands: rock islands hang at many depths in an ocean of air. In front the meadow island with its cottage, the golden tree and a pond that pours over the rim; a rope bridge to a ruined arch, small stones circling the great root, crystals in the rock, a sailing boat tugging at its rope; far islands slide by behind the cloud. Coast and sea far below. Nobody is there. Wind and rain come from the right. */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
function sp(s) { return s.split(' ').map(C); }
/* sky top, middle, horizon | cloud deep, shade, light, crest | sea, fields, woods | rock light, middle, dark | turf light, middle, shade | leaves dark, middle, light */
var PD = [
  '#2f7fe0 #7cc4f4 #e4f6f4 #8cb4e4 #c4dcf4 #f4faff #ffffff #4c9cd8 #a4dcb0 #64b4a4 #f8ccb4 #d094ac #8c68ac #b4f0a0 #5cd0a0 #2c9c94 #c06c3c #f0a83c #ffe468',
  '#4c90dc #98c8ec #fbeadc #8c90c8 #b8b8e4 #fbeee8 #fffaf0 #6c9ccc #b4d0b4 #7ca4a8 #f4c8bc #c490b0 #7c68b0 #ccec98 #74c49c #3c8c98 #b8644c #e89c48 #fcdc74',
  '#149cc8 #64d4e0 #e8fbe8 #74c4d8 #b0e4ec #f0fffc #ffffff #2ca4c0 #90e0b4 #4cb8a4 #fcd0b0 #d898a0 #9468a0 #c0f890 #64dc98 #20a08c #cc6438 #fca034 #fff068',
  '#a4b0c4 #c0c8d4 #e8e4e0 #8c98b0 #a8b2c4 #c8ced8 #e0e2e6 #8ca4b8 #a8bcb0 #84a0a4 #dcc0bc #b090ac #7c709c #b0d0a0 #7cb09c #508890 #b07470 #e0a860 #f4dc90',
  '#c8d8dc #dce8e4 #f6f2e4 #c0d0d4 #d0dedf #e6eeea #f8f8f0 #c0d4d8 #c8dcd0 #b4ccc8 #dcccc8 #bcb0c4 #9498b8 #c4dcc0 #a0c8b8 #84acb0 #b49c8c #d8bc8c #f0dcac',
  '#5c74a8 #8498bc #c8d4dc #4c6090 #6478a0 #8898b8 #acb8cc #5c80a8 #84aca4 #5c8c98 #c8a8b4 #9478a4 #5c5890 #90cc9c #54a494 #30747c #a05c60 #dc9850 #f4d47c',
  '#646498 #8080ac #b4b0c8 #54548c #66669a #8080ac #a0a0c0 #686ca0 #7480a4 #545c8c #b898b0 #80689c #4c4880 #7cb8a0 #4c8c90 #30607c #8c5470 #cc8c60 #ecc880',
  '#1c6cd0 #6cb4ec #e8f8fc #5c80c4 #94b4e4 #e4f0ff #ffffff #3c8ccc #94d4b8 #5ca4b0 #f0d0c4 #b898bc #7470b8 #b8ecb8 #68c8ac #3494a0 #b06850 #e4a450 #fbe488',
  '#88909c #a4a8b0 #c8c4c0 #6c7484 #848c9a #a0a6b0 #c0c2c8 #78889c #98a4a4 #788890 #bcacb0 #8c809c #5c5c84 #a4b8a4 #78988f #546f80 #8c6870 #c49870 #e4cc98',
  '#94a8dc #b8c8ec #f4e8ec #94a4d4 #b0bfe4 #d4dff6 #f4f6ff #8cacd4 #d4e0f0 #a8bcdc #e8ccd4 #b09cc8 #7474b4 #fbfcff #dce8f8 #b0c4e4 #a87478 #d8a080 #f4d4a0',
  '#3c88b8 #8cc8cc #fff0b0 #4c508c #7474a8 #aca8cc #fff0d8 #5c98b0 #a8c8a0 #6ca09c #fcd0a8 #c08ca4 #74609c #d0e890 #70bc98 #348490 #ac5c48 #f0a040 #ffec80',
  '#3c4c64 #64788c #f4c890 #343c54 #485068 #626a80 #8c90a0 #44607c #6c8c88 #486878 #c09898 #806884 #484868 #84b084 #4c8480 #2c5868 #7c4c60 #cc8450 #f0c464'].map(sp),
PU = [
  '#2c6ca0 #8cb8b0 #ffd080 #6c80a8 #b898a4 #ffb47c #ffe8b0 #5c90a8 #d0a878 #6c7c8c #ffb070 #c07888 #584c88 #ecd474 #74a480 #2c6878 #8c4448 #e88838 #ffe070',
  '#5468b4 #d09cac #ffb494 #7468a8 #b880a8 #fc9c94 #ffdcb8 #7c84b4 #d49c94 #74709c #ffa488 #b86c90 #54488c #e8bc88 #80988c #3c6084 #80405c #dc7848 #ffc470',
  '#1c4894 #7c80b4 #ff9464 #485c9c #a86c8c #ff8c5c #ffd088 #3c6c9c #c88468 #505c84 #ff9c60 #b85c74 #48407c #dcc060 #5c9478 #205870 #8c3840 #f07830 #ffd458',
  '#5c6490 #a098a8 #ffd0a4 #4c5478 #70708f #a494a4 #f0c0a8 #586488 #a89c98 #687084 #d8a898 #98748c #585880 #b4b890 #748c88 #44607c #885068 #cc8c60 #f0c080',
  '#98a8b8 #d8c4b8 #ffdcac #a8a8b8 #ccb8b4 #f0d0b4 #ffe8c8 #b4b4b8 #d4bcac #a8a4ac #e8bca8 #b498a8 #8480a0 #d8cca4 #a8b4a4 #7c949c #98747c #d0a07c #f4d0a0',
  '#2c4878 #546c94 #b4a8a0 #243c68 #3c5480 #5c6c90 #908ca0 #405c88 #70808c #445c7c #b08890 #74587f #3c3c6c #88a880 #447c7c #204c68 #704060 #c47c50 #ecb870',
  '#383868 #585484 #a08ca0 #2c2c58 #3f3e6c #58547f #847898 #444474 #686890 #444870 #a07c94 #685080 #38346c #6c9c88 #407478 #204864 #643860 #b07054 #dca878',
  '#1c50a8 #78a8d0 #fff0a0 #405498 #8c8cb8 #fcc89c #fff4d4 #4078b0 #c4b48c #5c7894 #ffc088 #b47c98 #504c90 #e8e098 #70b098 #2c7084 #84444c #e08c40 #ffe47c',
  '#4c5468 #747480 #c8a890 #3c4458 #545a6c #74747f #a89894 #54647c #888484 #58647c #b09490 #746878 #404468 #98a090 #607878 #38506c #644860 #a87c68 #d4b08c',
  '#5870b8 #b4b0d8 #ffd4a8 #7078b4 #a094c4 #ecb8b8 #ffe8cc #7c90c8 #ecccc8 #9090c0 #ffb898 #a880a8 #5458a0 #ffe8d0 #c0bce4 #8090cc #74506c #b88070 #f0c090',
  '#18506c #4c8c8c #f4d87c #2c2c5c #58508c #b07c90 #ffd0a0 #38708c #a4a478 #486c7c #f8b080 #a06c84 #443c74 #ccc870 #549080 #20586c #783c44 #dc8038 #ffdc68',
  '#28303f #4c5460 #ff9858 #20283c #343c50 #505468 #98746c #30465c #7c6c64 #384c60 #c88068 #70506c #302f54 #a09860 #486c64 #1c4450 #643040 #c06838 #f4a858'].map(sp),
PN = [
  '#0c1c60 #1c4498 #6c9cd4 #2c4890 #5078b8 #98bce8 #e4f0ff #2c5ca8 #3c70a0 #244c88 #9cb0e4 #5c68b4 #2c3078 #84d0d0 #3c8cac #1c5088 #3c3c80 #a88c98 #fce8b8',
  '#0c2c58 #1c5c84 #74b4c0 #28507c #4c80a4 #94c4d4 #e8fcfc #286c94 #3c7c94 #205878 #9cbcd8 #5874a8 #283870 #8cdcc4 #3c949c #184f78 #3c4878 #a49c8c #f4ecb8',
  '#1c1868 #3c40ac #8c98e0 #383894 #5c60bc #a0a8f0 #eef0ff #3448a4 #4c5ca8 #303c8c #acacec #6860bc #302c80 #8cc8e0 #4880b8 #244494 #503880 #b084a8 #fcd8c4',
  '#2c3850 #445468 #7c8c98 #24304a #384860 #566880 #8494a4 #3c5068 #4c6470 #344a60 #8c90a8 #5c607f #30385c #7ca498 #4c7480 #2c4c64 #44405c #a08070 #d8b890',
  '#5070a0 #7898bc #b4ccdc #6484b0 #80a0c4 #a4c0d8 #d0e4ee #7898b8 #80a4b8 #6888ac #9cb0d0 #7488b4 #4c6498 #9cc4cc #74a0b8 #507ca4 #5c6490 #9498a8 #d4d0c0',
  '#14284c #284870 #587ca0 #102040 #203860 #385478 #6c88a8 #20406c #34587c #1c3c64 #7c88b8 #485088 #20285c #649ca0 #346c88 #184464 #383060 #94706c #d4b490',
  '#242050 #3c3c78 #7474ac #1c1844 #302c64 #4c4884 #8080b0 #30306c #44487f #2c2c64 #8c80b8 #544888 #282058 #609ca8 #386890 #1c3c70 #402858 #946478 #d8a898',
  '#0c2468 #2858a4 #84b8e0 #24408c #4870b8 #a0c0f0 #f4faff #2c64b0 #4884b0 #28588c #b0c4f0 #6878c0 #30388c #a0e4e0 #4ca0b8 #205c94 #4c4480 #b494a0 #fce8c8',
  '#202834 #3c4654 #7c8890 #1c2430 #303a48 #4c5866 #7c8894 #344454 #4c5c68 #303f50 #8088a0 #505870 #282f4c #7c989c #4c6878 #2c4458 #3c3c50 #84786c #c8b098',
  '#1c3484 #4c74bc #a8c4e8 #304c94 #5478bc #8cb0e0 #d0e4ff #3c68b4 #8cacdc #4c70b4 #b0bcec #6c78c0 #343c90 #dcebff #98b8ec #5c80cc #44407c #8c7ca0 #d8c8c8',
  '#0c2840 #1c5c6c #88b08c #1c1c4c #3c3c80 #7c74b8 #fff0d0 #1c5068 #3c6c70 #20485c #b0a4c0 #645c98 #2c2860 #88c0a4 #3c8084 #184c60 #482c60 #b08068 #fce09c',
  '#181c2c #303848 #8c8078 #141824 #242c3c #3c4454 #6c7078 #20303f #3c4c54 #203040 #807c94 #484868 #202444 #688c7c #345c60 #183848 #3c2848 #94684c #dcac74'].map(sp);

/* ---------- one field for the clouds above and the sea of cloud below ---------- */
var HZ = 33, CN = W * H;
/* a dozen lobes a sky: x y rx ry */
var LB0 = [
  [116, 29, 13, 4, 126, 24, 9, 6, 104, 31, 12, 2, 24, 31, 20, 1.6, 46, 32, 16, 1.4, 8, 30, 12, 1.4, 120, 27, 9, 5, 68, 32, 12, 1.4, 90, 32, 12, 1.4, 110, 31, 8, 3, 127, 29, 8, 5, 34, 31.6, 14, 1.4],
  [32, 25, 16, 3, 44, 22, 10, 3.4, 22, 27, 14, 2, 52, 26, 9, 2, 114, 6, 14, 3.4, 104, 8, 12, 2.4, 124, 9, 9, 2.4, 37, 21, 7, 3, 106, 29, 9, 2, 120, 28, 10, 2.6, 6, 30, 10, 1.6, 92, 7, 9, 1.6],
  [116, 20, 16, 2.6, 104, 15, 14, 2, 124, 25, 10, 2, 92, 10, 12, 1.6, 48, 25, 9, 2.2, 38, 22, 10, 1.7, 28, 19, 9, 1.2, 56, 28, 7, 1.6, 12, 27, 9, 1.6, 4, 25, 7, 1.2, 78, 5, 10, 1.2, 112, 28, 10, 1.4],
  [30, 3, 50, 7, 90, 1, 50, 7, 122, 9, 30, 4, 10, 13, 34, 3, 52, 15, 40, 2, 108, 18, 26, 2.4, 20, 21, 34, 1.7, 60, 24, 36, 1.5, 114, 25, 24, 1.6, 34, 28, 34, 1.2, 100, 30, 36, 1.2, 4, 30, 20, 1.2],
  [40, 6, 50, 1.4, 104, 10, 34, 1.6, 20, 16, 30, 1.2, 116, 20, 24, 1.2, 60, 90, 12, 4, 80, 90, 12, 4, 90, 90, 12, 4, 50, 90, 12, 4, 30, 90, 12, 4, 20, 90, 12, 4, 100, 90, 12, 4, 116, 90, 12, 4],
  [18, 3, 34, 12, 46, 4, 26, 12, 4, 14, 20, 8, 30, 15, 18, 6, 76, 2, 34, 9, 110, 2, 30, 7, 14, 22, 18, 4, 42, 21, 12, 3.4, 120, 11, 18, 3, 98, 10, 20, 3, 56, 26, 14, 1.8, 28, 27, 16, 2],
  [12, 4, 40, 18, 56, 3, 40, 17, 100, 5, 40, 19, 124, 14, 24, 11, 20, 19, 24, 7, 48, 18, 22, 8, 84, 19, 26, 7, 112, 22, 20, 5, 8, 26, 20, 3, 36, 26, 14, 3, 66, 26, 20, 2.6, 100, 28, 22, 2],
  [104, 5, 20, 9, 120, 7, 16, 11, 88, 3, 18, 7, 74, 2, 14, 5, 112, 15, 16, 5, 98, 14, 14, 4, 126, 17, 10, 5, 62, 1, 12, 3.4, 116, 20, 10, 3, 84, 11, 12, 3, 104, 19, 9, 2.4, 6, 31, 10, 1.4],
  [40, 1, 60, 8, 100, 3, 50, 9, 10, 11, 30, 5, 66, 13, 36, 3, 118, 15, 26, 4, 30, 18, 30, 2.4, 90, 20, 34, 2, 8, 24, 24, 2, 50, 25, 30, 1.6, 112, 25, 26, 1.8, 26, 30, 30, 1.3, 84, 30, 34, 1.3],
  [10, 24, 24, 5, 34, 27, 20, 4, 54, 30, 14, 2, 112, 22, 20, 4, 126, 18, 16, 5, 98, 27, 16, 2.6, 40, 2, 50, 3.4, 100, 4, 40, 4, 4, 18, 16, 4, 24, 20, 14, 3, 120, 28, 18, 3, 70, 9, 34, 1.8],
  [112, 28, 12, 1.5, 125, 26, 9, 1.3, 97, 30.4, 10, 1.1, 104, 25, 6, 0.9, 60, 90, 12, 4, 50, 90, 12, 4, 30, 90, 12, 4, 20, 90, 12, 4, 100, 90, 12, 4, 116, 90, 12, 4, 80, 90, 12, 4, 90, 90, 12, 4],
  [8, 2, 36, 17, 34, 1, 32, 17, 60, 0, 30, 14, 86, -2, 26, 12, 4, 17, 20, 9, 28, 18, 18, 7, 50, 15, 16, 6, 74, 11, 18, 4.6, 108, -4, 24, 9, 16, 26, 16, 3, 96, 8, 16, 2.6, 122, -3, 16, 7]];
/* billow, stretch, firmness, darkening to the base, flat base, tilt */
var CP = [[0.7, 1.5, 0.85, 0.2, 90, 0], [0.75, 1.8, 0.95, 0.45, 90, 0.02], [0.6, 3.4, 0.7, 0.1, 90, -0.16], [0.25, 5.5, 0.4, 0.5, 90, 0.05], [0.1, 6, 0.3, 0.2, 90, 0], [0.55, 2.8, 0.45, 0.7, 90, 0.05], [0.5, 2.6, 0.45, 0.7, 90, 0.03], [0.8, 1.4, 0.85, 0.75, 90, 0.05], [0.4, 4.6, 0.4, 0.6, 90, -0.05], [0.55, 2.2, 0.5, 0.25, 90, 0], [0.6, 2.4, 0.8, 0.3, 90, 0], [0.85, 1.9, 0.6, 0.8, 90, 0.1]];
/* how much of the land the lower cloud hides, and how rough it is */
var DCV = [0.2, 0.36, 0.26, 0.6, 1.1, 0.62, 0.9, 0.36, 0.78, 0.66, 0.34, 0.8], DRG = [0.8, 0.9, 0.9, 0.55, 0.3, 0.6, 0.6, 1, 0.5, 0.7, 0.9, 1];
var NV = (function () { var a = new Float32Array(1024), i; for (i = 0; i < 1024; i++) a[i] = hsh(i * 3.17 + 41); return a; })();
function n2(x, y) { var i = Math.floor(x), j = Math.floor(y), f = x - i, g = y - j; f = f * f * (3 - 2 * f); g = g * g * (3 - 2 * g); var a = (j & 31) << 5, b = (j + 1 & 31) << 5, c = i & 31, d = i + 1 & 31, p = NV[a + c], q = NV[b + c]; p += (NV[a + d] - p) * f; q += (NV[b + d] - q) * f; return p + (q - p) * g; }
function crow(J, y) {
  var L = J.L, p = J.p, A = p[0], sx = 1 / p[1], x, i, o = y * W, up = J.up, H0 = J.h, D0 = J.d;
  for (x = 0; x < W; x++) {
    var yy = y - (x - 50) * p[5], u = x * sx + up * 2, wa = n2(u * 0.15 + 3, yy * 0.17 + up * 0.5) - 0.5, wb = n2(u * 0.15 + 44, yy * 0.17 + 9 + up * 0.5) - 0.5, wc = n2(u * 0.42 + 11, yy * 0.46 + up) - 0.5;
    var X = x + (wa * 5.8 + wc * 2.2) * A * (p[1] > 2 ? 2.4 : 1), Y = yy + (wb * 4 + wc * 1.6) * (0.3 + 0.7 * A), d = -9, s = 0;
    for (i = 0; i < 48; i += 4) { var a = (X - L[i]) / L[i + 2], b = (Y - L[i + 1]) / L[i + 3], q = a * a + b * b; if (q > 2.2) continue; q = (1 - Math.sqrt(q)) * Math.min(L[i + 2], L[i + 3] * 1.3); if (q > d) { s = d; d = q; } else if (q > s) s = q; }
    if (s > 0 && d > 0) d += Math.min(d, s) * 0.3; if (y > p[4]) d -= (y - p[4]) * 1.4;
    var b1 = n2(u * 0.17 + 21 + wc * 0.5, yy * 0.2 + up * 0.8) - 0.5, b2 = n2(u * 0.4 + 2, yy * 0.44 + up * 1.2) - 0.5; b1 = Math.sqrt(b1 * b1 * 4 + 0.02); b2 = Math.sqrt(b2 * b2 * 4 + 0.03);
    D0[o + x] = d + (b1 * 1.5 + b2 * 1.4 - 1) * A; H0[o + x] = Math.sqrt(Math.max(0, d) * 14) + b1 * 4.4 * A + b2 * 1.7 * A;
  }
}
/* the lower cloud: long torn rafts, smaller toward the horizon */
var DL = (function () { var a = [], y; for (y = 0; y < H; y++) { var v = Math.max(0, y - HZ) / 30; a.push([1 / (0.24 + v * 1.05), 4.6 * Math.log(1 + v * 7), v]); } return a; })();
function drow(J, y) {
  var q = DL[y], s = q[0] * 0.062, z = q[1], v = q[2], o = y * W, x, H0 = J.h, D0 = J.d, up = J.up * 1.4, dx = J.dx, th = 0.8 - J.cv * 0.66, rg = J.rg;
  for (x = 0; x < W; x++) { var u = (x - 60) * s + dx, a = n2(u * 0.7 + 9, z * 0.6 + up) - 0.5, h = n2(u + a * 1.6, z * 1.2 + a * 1.2 + up) * 0.62 + n2(u * 2.3 + 4 + a, z * 2.5 + up * 1.3) * 0.26 + n2(u * 5.2 + 13, z * 4.4 - up) * 0.12;
    D0[o + x] = (h - th) * 9; H0[o + x] = h * 26 * (0.35 + v) * rg; }
}
function ctone(J, y) {
  var o = y * W, x, H0 = J.h, D0 = J.d, p = J.p, V = J.v, M = J.a, lx = J.lx, ly = J.ly, dk = y >= HZ, e = dk ? H - 1 : HZ - 1, b = dk ? HZ : 0, u = y - b > 1 ? W * 2 : (y - b) * W, dn = e - y > 1 ? W * 2 : (e - y) * W, bs = Math.min(30, p[4]), v = DL[y][2], h0 = 26 * (0.35 + v) * J.rg, fe = dk ? clamp((y - HZ + 1) / 3, 0, 1) : 1;
  for (x = 0; x < W; x++) { var j = o + x, l = x > 1 ? 2 : x, r = x < W - 2 ? 2 : W - 1 - x, gx = (H0[j + r] - H0[j - l]) * 0.15, gy = (H0[j + dn] - H0[j - u]) * 0.15, t = gx * -lx + gy * -ly; t = t / Math.sqrt(1 + gx * gx + gy * gy);
    if (dk) { V[j] = clamp(0.5 + t * 0.5 + (H0[j] / h0 - 0.5) * (0.45 + 0.4 * J.rg) + (0.4 - v) * 0.14, 0, 0.999); M[j] = clamp(D0[j] * 0.6 + 0.2, 0, 0.97) * fe; }
    else { V[j] = clamp(0.58 + t * 0.64 + (0.5 - y / bs) * p[3] * 0.62 + (x - 60) * lx * 0.004, 0, 0.999); M[j] = clamp(D0[j] * p[2] + 0.35, 0, 1); } }
}
function cinit() { return { h: new Float32Array(CN), d: new Float32Array(CN), v: new Float32Array(CN), a: new Float32Array(CN) }; }
function cset(S, k, J) { var i, n, dx; J.L = new Float32Array(48); J.p = [0, 0, 0, 0, 0, 0]; J.cv = J.rg = 0; for (n = 0; n < 12; n++) if (S.w[n] > 0.002) { J.cv += DCV[n] * S.w[n]; J.rg += DRG[n] * S.w[n]; for (i = 0; i < 48; i++) J.L[i] += LB0[n][i] * S.w[n]; for (i = 0; i < 6; i++) J.p[i] += CP[n][i] * S.w[n]; }
  dx = S.w[1] * Math.sin(k.t * 0.05) * 7 - S.w[2] * Math.sin(k.t * 0.08) * 11; for (i = 0; i < 48; i += 4) { J.L[i] += dx * (i < 16 ? 1 : 0.6) + Math.sin(k.t * 0.11 + i) * 0.7; J.L[i + 1] += Math.sin(k.t * 0.16 + i * 1.7) * 0.6; } J.up = S.up; J.dx = S.dx; J.lx = k.lx; J.ly = k.ly; }
/* worked out a few rows a frame and blended from one state to the next */
function frow(J, y) { if (y < HZ) crow(J, y); else drow(J, y); }
function cfield(S, k) {
  var y, m = S.ct < 9 ? 7 : S.ct < 22 ? 5.6 : 3.6; if (!S.fA) { S.fA = cinit(); S.fB = cinit(); S.fN = cinit(); [S.fA, S.fB].forEach(function (J, i) { if (i) S.up += 0.03; cset(S, k, J); for (y = 0; y < H; y++) frow(J, y); for (y = 0; y < H; y++) ctone(J, y); }); cset(S, k, S.fN); S.cy = 0; S.cy2 = 0; }
  S.cy2 += m; while (S.cy < S.cy2 && S.cy < H + 2) { if (S.cy < H) frow(S.fN, S.cy); if (S.cy > 1) ctone(S.fN, S.cy - 2); S.cy++; }
  if (S.cy2 >= H + 4) { var a = S.fA; S.fA = S.fB; S.fB = S.fN; S.fN = a; S.cy = 0; S.cy2 = 0; cset(S, k, S.fN); }
}
function cshade(S, R, y0, y1, lf, g) {
  var f = Math.min(1, S.cy2 / (H + 4)), a = S.fA, b = S.fB, av = a.v, bv = b.v, aa = a.a, ba = b.a, i = y0 * W, n = y1 * W, j = i * 3, v, z, q, h, x, y, dx, dy, a0, a1, a2, fl = lf > 0.01, lx = S.lx, ly = S.ly;
  for (; i < n; i++, j += 3) {
    if (HID[i]) continue; v = aa[i] + (ba[i] - aa[i]) * f; if (v < 0.03) continue; z = av[i] + (bv[i] - av[i]) * f; q = R[z * 24 | 0]; a0 = q[0]; a1 = q[1]; a2 = q[2];
    if (fl) { x = i & 127; y = i >> 7; dx = x - lx; dy = y - ly; h = 1 - (dx * dx + dy * dy * 1.6) / 480; h = h > 0 ? h * h * lf * (0.35 + 0.95 * z) : 0; if (h > 0.94) h = 0.94; a0 += (g[0] - a0) * h; a1 += (g[1] - a1) * h; a2 += (g[2] - a2) * h; }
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

/* ---------- fixed things ---------- */
/* land below: 1 far ridge, 2 sea, 3 fields, 4 woods, 5 river, 6 beach */
var TM = null, SM = null, HW = null;
function country() {
  if (TM) return; TM = new Uint8Array(CN); SM = new Float32Array(CN); HW = new Float32Array(H); var x, y, v, r, c, i;
  for (y = 0; y < H; y++) HW[y] = y < HZ ? 0.5 : 0.74 * Math.pow(1 - (y - HZ) / 31, 1.7);
  for (x = 0; x < W; x++) { r = Math.round(33 - clamp((x - 50) / 30, 0, 1) * (1 + 3.4 * Math.exp(-Math.pow((x - 108) / 11, 2)) + N1(x * 0.07 + 4) * 1.6));
    for (y = r; y < H; y++) { i = y * W + x; v = y - HZ; c = 40 + v * 1.55 + (N1(y * 0.19 + 7) - 0.5) * (5 + v * 0.5); if (y < HZ + 1) { TM[i] = x > 48 ? 1 : y < HZ ? 0 : 2; } else if (x < c) TM[i] = 2; else if (x < c + 1 + v * 0.06) TM[i] = 6; else { var s = DL[y][0]; TM[i] = n2((x - 70) * s * 0.075 + 5, DL[y][1] * 1.1 + 3) > 0.52 ? 4 : 3; var rv = 113 - v * 0.05 + Math.sin(v * 0.21 + 1) * (1.6 + v * 0.16); if (Math.abs(x - rv) < 0.5 + v * 0.05) TM[i] = 5; } SM[i] = n2(x * 0.09, y * 0.22) * 0.5 + hsh(i * 1.3) * 0.12; } }
}
function paint(k, S, Q) {
  var L = [], i, j, m, q, a, x, y, sc = k.sc, cv = S.cov * 0.75, hz = Q[2], lo, sh = k.sh, sq = mix(Q[9], Q[12], 0.55), pw = S.w[1] * (1 - 0.4 * k.nW), px0 = S.px;
  L[1] = mix(Q[9], hz, 0.45); L[2] = Q[7]; L[3] = Q[8]; L[4] = Q[9]; L[5] = mix(Q[7], Q[2], 0.42 - 0.2 * k.uW); L[6] = mix(Q[8], Q[2], 0.55); lo = mix(Q[7], Q[0], 0.35);
  for (y = 28; y < H; y++) { var hw = HW[y], ff = (y - HZ) / 30; for (x = 0, i = y * W; x < W; x++, i++) { m = TM[i]; if (!m) continue; q = L[m]; j = i * 3; var r = q[0], g = q[1], b = q[2];
    if (m === 2) { a = ff * 0.5; r += (lo[0] - r) * a; g += (lo[1] - g) * a; b += (lo[2] - b) * a; } else if (cv > SM[i] && m !== 5) { a = 0.75; r += (sc[0] - r) * a; g += (sc[1] - g) * a; b += (sc[2] - b) * a; }
    if (sh > 0.02) { var u = (x - 108) / 21, v = (y - 57 - (x - 108) * 0.04) / 4.6, z = 1 - u * u - v * v; if (z > 0) { z = Math.min(1, z * 4) * sh; r += (sq[0] - r) * z; g += (sq[1] - g) * z; b += (sq[2] - b) * z; } }
    if (pw > 0.02) { z = x + (y - 36) * 0.9 - px0; z -= Math.round(z / 104) * 104; z = smooth01(Math.abs(z) / 24, 0.7, 1.2) * 0.36 * pw; r += (sq[0] - r) * z; g += (sq[1] - g) * z; b += (sq[2] - b) * z; }
    if (m > 1) { r += (hz[0] - r) * hw; g += (hz[1] - g) * hw; b += (hz[2] - b) * hw; } fb[j] = r; fb[j + 1] = g; fb[j + 2] = b; } }
}
/* an island: turf plate, torn turf lip, layered hanging rock. 1 turf light 2 turf 3 turf shade 4 rock; F facet -1..1, D depth, T own tone */
function isle(cx, hw, y0, bk, fr, tips, sd, x0, x1) {
  var w = x1 - x0 + 1, h = 64, M = new Uint8Array(w * h), F = new Float32Array(w * h), T = new Float32Array(w * h), Z = new Float32Array(w * h), B = [], x, y, n, i, u, e;
  for (x = x0; x <= x1; x++) { u = (x - cx) / hw; if (Math.abs(u) > 1) { B.push(-1); continue; } e = Math.pow(1 - Math.pow(Math.abs(u), 2.6), 0.6); var top = y0 - Math.round(bk * e + (N1(x * 0.21 + sd) - 0.5) * 1.2 * e), rim = y0 + Math.round(fr * e), lip = rim + 1 + Math.round(N1(x * 0.55 + sd * 3) * 2.2 + (hsh(x * 1.7 + sd) > 0.72 ? 1 : 0)), bt = 0, bf = 0, bd = 1, tp;
    for (n = 0; n < tips.length; n++) { tp = tips[n]; var a = (x - tp[0]) / tp[1]; if (Math.abs(a) >= 1) continue; var dp = tp[2] * Math.pow(1 - Math.abs(a), 0.74) + (hsh(x * 0.9 + n * 7 + sd) - 0.5) * 2.4; if (dp > bt) bt = dp; }
    var bot = Math.max(lip, Math.round(y0 + bt)); B.push(bot);
    for (y = top; y <= bot; y++) { if (y < 0 || y >= h) continue; i = y * w + x - x0; if (y <= rim) { M[i] = y === top ? 1 : (y - top) / Math.max(1, rim - top) + (N1(x * 0.1 + y * 0.6 + sd) - 0.5) * 0.7 < 0.5 ? 1 : 2; Z[i] = 0.08 + n2(x * 0.22, y * 0.5 + sd) * 0.55; } else if (y <= lip) { M[i] = 3; Z[i] = 0.75; } else {
      M[i] = 4; var bestf = 0, bestd = -1; for (n = 0; n < tips.length; n++) { tp = tips[n]; var lv = Math.floor((y - y0) / 4.6 + n * 0.37 + N1(x * 0.12 + n * 5 + sd) * 0.8), fx = (hsh(lv * 3.1 + n * 9 + sd) - 0.5) * 0.36, ww = tp[1] * Math.pow(Math.max(0, 1 - (y - y0) / tp[2]), 0.92); a = (x - tp[0]) / Math.max(1, ww); if (Math.abs(a) > 1.12) continue; if (tp[3] >= bestd) { bestd = tp[3]; bestf = a + fx; bd = lv; } }
      if (bestd < 0) { bestf = 0.8; bd = 0; }
      F[i] = bestf < -0.42 ? -1 : bestf < 0.02 ? -0.4 : bestf < 0.46 ? 0.35 : 1; T[i] = (hsh(bd * 5.3 + (F[i] > 0 ? 2 : 1) + sd) - 0.5) * 0.24; Z[i] = clamp((y - y0) / 22, 0, 1);
      var fr2 = (y - y0) / 4.6 + bestd * 0.37 + N1(x * 0.12 + bestd * 5 + sd) * 0.8; fr2 -= Math.floor(fr2); if (fr2 < 0.22) T[i] += 0.13; else if (fr2 > 0.8) T[i] -= 0.17; if (y === lip + 1) T[i] -= 0.22; } } }
  return { x0: x0, w: w, M: M, F: F, T: T, Z: Z, B: B };
}
var IM = null, IL = null, IT = null, FI = null, HID = new Uint8Array(CN);
/* sky and cloud that the two big islands cover at every height of their ride */
function hide(I) { var x, y, i, d, ok; for (y = 26; y < 51; y++) for (x = 0; x < I.w && x + I.x0 < W; x++) { ok = 1; for (d = -4; d <= 4; d++) { i = (y + d) * I.w + x; if (!I.M[i]) ok = 0; } if (ok) HID[y * W + x + I.x0] = 1; } }
function isles() { if (IM) return;
  IM = isle(77, 31, 39, 4, 4, [[51, 6, 8, 1], [101, 8, 12, 1], [90, 14, 19, 2], [65, 12, 17, 2], [79, 18, 26, 3]], 3, 45, 109);
  IL = isle(5, 21, 42, 2, 1.6, [[-6, 11, 15, 1], [21, 6, 7, 1], [14, 9, 13, 2], [5, 12, 20, 3]], 8, 0, 27);
  IT = isle(36, 9, 27, 1.4, 1, [[31, 5, 7, 1], [41, 5, 6, 1], [36, 8, 13, 3]], 5, 26, 46);
  hide(IM); hide(IL);
  /* islands far off (0-3), and the small stones that circle the great root (4-9) */
  FI = [isle(13, 12, 6, 1.4, 1, [[7, 6, 8, 1], [19, 5, 7, 1], [13, 8, 15, 3]], 21, 0, 26), isle(8, 7, 5, 1, 0.8, [[5, 4, 6, 1], [9, 5, 10, 2]], 33, 0, 16), isle(17, 16, 5, 1.6, 1, [[8, 8, 8, 1], [27, 7, 9, 1], [18, 10, 15, 3]], 47, 0, 34), isle(5, 4.6, 4, 0.8, 0.6, [[5, 4, 7, 1]], 52, 0, 10),
    isle(6, 5.6, 3, 0.8, 0.3, [[4, 4, 7, 1], [8, 4, 10, 2]], 61, 0, 12), isle(4, 3.4, 3, 0.6, 0.4, [[4, 3.4, 5, 1]], 72, 0, 8), isle(5, 5, 2, 0.6, 0.2, [[3, 3, 5, 1], [6, 4, 9, 2]], 83, 0, 10), isle(3, 2.6, 2, 0.4, 0.3, [[3, 2.6, 4, 1]], 94, 0, 6), isle(5, 4.4, 2, 0.5, 0.2, [[4, 4.4, 9, 1]], 15, 0, 10), isle(4, 3.6, 2, 0.4, 0.2, [[4, 3.6, 7, 1]], 5, 0, 8)]; }
/* a small island at any place between pixels: every pixel is the mean of the four it lies on, so it glides. L: turf light, turf, turf shade, rock light, rock dark, cap */
function sail9(I, X, Y, h, L, sd, cv, al) {
  var x0 = Math.floor(X), y0 = Math.floor(Y), fx = X - x0, fy = Y - y0, w = I.w, x, y, j, a, r, g, b, n, q, m, i, u, v, f, A = [(1 - fx) * (1 - fy), fx * (1 - fy), (1 - fx) * fy, fx * fy];
  for (y = 0; y <= h; y++) { if (y + y0 < 0 || y + y0 >= H) continue; for (x = 0; x <= w; x++) { if (x + x0 < 0 || x + x0 >= W) continue; a = 1e-7; r = g = b = 1e-7;
    for (n = 0; n < 4; n++) { u = x - (n & 1); v = y - (n >> 1); if (u < 0 || v < 0 || u >= w || v >= h) continue; i = v * w + u; m = I.M[i]; if (!m) continue; q = m < 4 ? (m < 3 && cv > I.Z[i] ? L[5] : L[m - 1]) : I.F[i] * sd > 0.1 ? L[3] : L[4]; f = A[n]; a += f; r += q[0] * f; g += q[1] * f; b += q[2] * f; }
    if (a < 0.02) continue; f = 1 / a; a *= al; j = ((y + y0) * W + x + x0) * 3; fb[j] += (r * f - fb[j]) * a; fb[j + 1] += (g * f - fb[j + 1]) * a; fb[j + 2] += (b * f - fb[j + 2]) * a; } }
}
function tone6(k, S, Q, q, a, wh) { return [mix(Q[13], q, a), mix(Q[14], q, a), mix(Q[15], q, a), mix(Q[10], q, a), mix(Q[12], q, a), mix(k.sc, q, a * wh)]; }
/* far islands slide along behind the cloud banks: which, height, speed, start, haze */
var FAR = [[0, 20, 0.5, 30, 0.42], [2, 15, 0.32, 136, 0.5], [1, 22, 0.8, 84, 0.36], [3, 25, 0.62, 110, 0.45]];
function afar(k, S, Q, al) {
  var n, p, I, x, y, L, i, q, wt, sd = k.uW > 0.5 ? 1 : -1; for (n = 0; n < 4; n++) { p = FAR[n]; I = FI[p[0]]; x = 1 + ((p[3] - S.far * p[2]) % 168 + 168) % 168 - 36; y = p[1] + Math.sin(k.t * (0.21 + n * 0.05) + n * 2) * 1.2; if (x > 127) continue; L = tone6(k, S, Q, Q[2], p[4], 0.6); q = mix(k.wt, Q[2], 0.25);
    /* a thread of water, a clump of firs */
    if (n < 3) for (i = 0; i < 9 + n * 2; i++) spot(x + [7, 24, 4][n] - S.wn * i * i * 0.04, y + [7, 6, 5][n] + i, q, 0.85 * (1 - i / (11 + n * 2)) * (0.75 + 0.25 * Math.sin(i * 1.4 - k.t * 5)) * al);
    wt = L[2]; if (n < 3) for (i = 0; i < 3; i++) { var fx = x + [[13, 16, 18], [6, 8, 9], [11, 14, 22]][n][i], fh = [5, 4, 3][i], z; for (z = 0; z < fh; z++) { spot(fx, y + [4.4, 3.8, 3.2][n] - z, S.cov > 0.5 && z > 1 ? L[5] : wt, al); if (z < fh - 2) spot(fx + 1, y + [4.4, 3.8, 3.2][n] - z, wt, 0.9 * al); } }
    sail9(I, x, y, 22, L, sd, S.cov, al); if (n === 2 && k.dw < 0.9) spot(x + 18, y + 3, '#ffd070', (1 - k.dw) * al); }
}
/* one soft-edged pixel between pixels */
function spot(x, y, q, a) { var i = Math.floor(x), j = Math.floor(y), u = x - i, v = y - j; px(i, j, q, a * (1 - u) * (1 - v)); px(i + 1, j, q, a * u * (1 - v)); px(i, j + 1, q, a * (1 - u) * v); px(i + 1, j + 1, q, a * u * v); }
/* the ring of stones: which, place on the ring, radius, height */
var RING = [[4, 0.2, 1, 0], [6, 1.75, 1.02, 0.5], [8, 3.3, 0.98, -0.5], [9, 4.75, 1, 1]];
function ring(k, S, Q, front) {
  var n, p, a, x, y, L, s, I, sd = k.uW > 0.5 ? 1 : -1; for (n = 0; n < 4; n++) { p = RING[n]; a = S.orb + p[1]; s = Math.sin(a); if (s > 0 !== front) continue; I = FI[p[0]]; x = 77 + Math.cos(a) * 32 * p[2]; y = 47 + p[3] + s * 4.4 + S.bMp * 0.7 + Math.sin(k.t * 0.8 + n * 2.1) * (0.7 + S.wn * 0.8);
    L = tone6(k, S, Q, Q[2], 0.16 - 0.14 * s, 0.6); x -= I.w / 2; sail9(I, x, y, 16, L, sd, S.cov * 1.1, 1);
    if (n === 0) { spot(x + 4, y + 1, L[2], 1); spot(x + 4, y, L[2], 1); spot(x + 5, y + 1, L[2], 1); spot(x + 4, y - 1, S.cov > 0.4 ? L[5] : L[2], 1); }
    if (n === 1) { s = 0.5 + 0.5 * Math.sin(k.t * 0.9); spot(x + 6, y + 7, mix('#58d8e0', '#e0fff8', s), 1); spot(x + 6, y + 8, '#58d8e0', 1); gl9(k, x + 6, y + 8, 7, '#48d0e8', (0.12 + 0.14 * s) * (1 - k.dw)); }
    if (S.fw > 0.1) for (s = 0; s < 6; s++) spot(x + 2, y + 5 + s, k.wt, S.fw * 0.8 * (1 - s / 7)); }
}
/* crystals grow out of the rock: island, x, y, length, lean, colour */
var GEM = [[0, 61, 48, 0, 9, 0], [0, 88, 48, 1, 7, 1], [1, 2, 51, 1, 7, 0], [0, 74, 57, 1, 6, 1]];
/* a cluster, seen twice each way: 1 light, 2 middle, 3 dark face; every prism runs out in a point */
var GP = ['12..1223.12.', '123.1223.123', '123.12233123', '.12.12233.12', '.12..1223.13', '..2..1223..3', '.....123....', '......23....', '......2.....'];
function gems(k, S, Q, isl) {
  var n, p, m, j, l, by, s, a, b, d, x, y; for (n = 0; n < 4; n++) { p = GEM[n]; if (p[0] !== isl) continue; by = isl ? S.bL : S.bM; s = Math.pow(0.5 + 0.5 * Math.sin(k.t * 0.8 - n * 1.1), 2); a = p[5] ? '#f8b8f4' : '#b8fff0'; b = p[5] ? '#c868dc' : '#3cc4d4'; d = p[5] ? '#7c3cac' : '#1c78a8'; a = T3(k, mix(b, a, 0.45 + 0.55 * s), mix(b, a, 0.4 + 0.6 * s), mix(b, a, 0.5 + 0.5 * s)); b = C(b); if (S.ic > 0.3) a = mix(a, k.wt, 0.3);
    y = 0.36 * k.dw + 0.26 * k.uW + 0.14 * k.nW; d = mix(d, Q[12], y); a = mix(a, Q[10], y); b = mix(b, Q[11], y); for (j = 0; j < p[4]; j++) for (m = 0; m < 12; m++) { l = +GP[j + 9 - p[4]][p[3] ? 11 - m : m]; if (!l) continue; if (p[3]) l = 4 - l; px(p[1] + m, p[2] + j + by, l < 2 ? a : l < 3 ? b : d); }
    gl9(k, p[1] + 6, p[2] + 3 + by, 12, p[5] ? '#d058f0' : '#38c8f0', (0.16 + 0.2 * s) * (k.nW + 0.7 * k.uW)); }
}
/* roots and ivy hang from the rims and swing: island, x, length, 1 = ivy */
var HANG = [[0, 61, 7, 0], [0, 72, 5, 1], [0, 83, 9, 0], [0, 98, 7, 1], [0, 104, 6, 0], [1, 2, 5, 1], [1, 24, 5, 0]];
function hang(k, S, Q, isl) {
  var n, p, y, y0, j, o, I = isl ? IL : IM, r = mix(nq(k, '#c49088'), Q[11], 0.3), g = Q[13], g2 = Q[14], am = 0.5 + S.am * 0.9; for (n = 0; n < 7; n++) { p = HANG[n]; if (p[0] !== isl) continue; y0 = (isl ? 44 : 43 - Math.round(Math.pow(Math.abs(p[1] - 77) / 27, 4) * 2)) + (isl ? S.bL : S.bM);
    for (j = 0; j < p[2]; j++) { o = Math.round((Math.sin(S.wp * 1.6 - j * 0.32 + p[1]) * am * 0.8 - S.ln * 1.1) * j / 7); y = y0 + j; if (p[3]) { px(p[1] + o, y, S.cov > 0.5 && j < 2 ? k.sc : j % 2 ? g2 : g); if (j % 3 === 1) px(p[1] + o + (j % 2 ? 1 : -1), y, S.cov > 0.5 ? k.sc : g2); } else px(p[1] + o, y, r, j > p[2] - 3 ? 0.7 : 1); } }
}
/* a ruined arch, its crown fallen in, at the head of the bridge; baked: 1 light, 2 middle, 3 dark stone, 4 joint */
var AR = null, AW = 21, AH = 21, AX = 1, AY = 21;
function arch0() {
  var x, y, i, r, a, v, s; AR = new Uint8Array(AW * AH); for (y = 0; y < AH; y++) for (x = 0; x < AW; x++) { i = y * AW + x; v = 0; r = Math.sqrt((x - 10) * (x - 10) + (y - 10) * (y - 10)); a = Math.atan2(10 - y, x - 10);
    if (y > 11) { if (x > 0 && x < 6) v = x < 3 ? 1 : x < 5 ? 2 : 3; else if (x > 14 && x < 20) v = x < 17 ? 1 : x < 19 ? 2 : 3; if (v && v < 3 && (y === 14 || y === 17)) v++; }
    else if (y < 10 && r < 9.6 && r > 4.6 && !(a > 0.72 + (r - 5) * 0.03 && a < 1.32 - (r - 5) * 0.05)) { s = Math.floor(a / 0.4); v = r < 5.9 ? 3 : a > 1.4 ? 1 : 2; if (r > 5.9 && Math.abs(a / 0.42 - s - 0.5) > 0.38 && v < 2) v++; }
    else if (y > 9 && (x < 7 || x > 13)) v = y === 10 ? 1 : x === 6 || x === 20 ? 0 : 3; AR[i] = v; }
}
function arch(k, S, Q) {
  if (!AR) arch0(); var C4 = [0, nq(k, '#fbe0d0'), nq(k, '#c8a0b4'), nq(k, '#80689c')], x, y, v, i, b = AY + S.bL, sn = S.cov, g = Q[14], g2 = Q[15], g1 = Q[13], j, o; if (k.uW > 0.5) { C4[3] = mix(C4[1], k.gold, 0.4 * k.k1); C4[1] = nq(k, '#a48cb0'); }
  for (y = 0; y < AH; y++) for (x = 0; x < AW; x++) { i = y * AW + x; v = AR[i]; if (!v) continue; px(AX + x, b + y, sn > 0.1 + hsh(x * 1.7) * 0.4 && (y === 0 || !AR[i - AW]) ? k.sc : C4[v]); if (sn > 0.7 && y && AR[i - AW] && (y < 2 || !AR[i - AW * 2])) px(AX + x, b + y, k.sc, 0.8); }
  if (S.ic > 0.1) for (x = 7; x < 15; x += 2) { for (y = 10; y > 0 && !AR[y * AW + x]; y--); if (y) vl(AX + x, b + y + 1, Math.round((1 + 4 * hsh(x * 3.3)) * S.ic), k.wt, 0.95); }
  /* ivy lies over the left shoulder, its long ends swing in the opening */
  for (y = 3; y < 17; y++) { o = [0, 0, 0, 0, 2, 3, 3, 3, 2, 2, 3, 3, 2, 3, 2, 1, 1][y]; j = y < 7 ? 6 - y : 0; for (x = j; x < j + o; x++) if (AR[y * AW + x] || x < 7 && y > 9 && x > 0) px(AX + x, b + y, sn > 0.25 + hsh(x * 3 + y) * 0.9 ? k.sc : x === j + o - 1 ? g2 : g); }
  [[8, 6, 6], [12, 6, 4], [10, 6, 3]].forEach(function (p, n) { for (j = 0; j < p[2]; j++) { o = Math.round((Math.sin(S.wp * 1.7 + n - j * 0.3) * (0.4 + S.am * 0.7) - S.ln * 0.9) * j / 6); px(AX + p[0] + o, b + p[1] + j, sn > 0.5 && j < 2 ? k.sc : j & 1 ? g2 : g); } });
}
/* a bank of cloud wanders by below, takes the islands' roots in and lets them go */
var BNK = [0.62, 1, 0.75, 0, 0, 0, 0, 0.72, 0, 0.7, 0.66, 0];
function bank(k, S, Q) {
  var a = 0, i, x, y, j, u, z, v, q, R, xs, w, f = Math.min(1, S.cy2 / (H + 4)), A = S.fA.v, B = S.fB.v; for (i = 0; i < 12; i++) a += S.w[i] * BNK[i]; if (a < 0.03) return; R = ramp24([Q[3], Q[4], Q[5], Q[5], Q[6]]); xs = 176 - S.bnk % 230;
  for (x = Math.max(0, Math.floor(xs - 48)); x < Math.min(W, xs + 48); x++) { u = (x - xs) / 48; w = (1 - u * u) * a; for (y = 44; y < H; y++) { i = y * W + x; z = A[i] + (B[i] - A[i]) * f; v = (z * 0.75 + w * (0.35 + (y - 44) * 0.055) - 0.98) * 3.4; if (v <= 0) continue; if (v > 0.93) v = 0.93; q = R[(0.2 + z * 0.8) * 23.9 | 0]; j = i * 3; fb[j] += (q[0] - fb[j]) * v; fb[j + 1] += (q[1] - fb[j + 1]) * v; fb[j + 2] += (q[2] - fb[j + 2]) * v; } }
}
function isled(k, S, Q, I, by, far) {
  var w = I.w, h = 64, x, y, i, j, m, q, t, cv = S.cov, sc = k.sc, s2 = mix(sc, Q[12], 0.25), G1 = Q[13], G2 = Q[14], G3 = Q[15], R = k.RK, lf = S.lfl, kf = k.kf, kd = k.kd, kb = k.kbs, hz = Q[2], x0 = I.x0;
  for (y = 24; y < h; y++) { if (y + by >= H) break; for (x = 0; x < w; x++) { i = y * w + x; m = I.M[i]; if (!m) continue; j = ((y + by) * W + x + x0) * 3; if (x + x0 > 127) continue;
    if (m < 4) { q = cv > I.Z[i] ? m === 3 || cv < I.Z[i] + 0.1 ? s2 : sc : m === 1 ? G1 : m === 2 ? G2 : G3; }
    else { t = kb + kf * I.F[i] + kd * I.Z[i] + I.T[i]; if (lf > 0.02 && I.F[i] < 0) t += lf * 0.15; q = R[t <= 0 ? 0 : t >= 0.999 ? 23 : t * 24 | 0]; }
    if (far > 0) { fb[j] = q[0] + (hz[0] - q[0]) * far; fb[j + 1] = q[1] + (hz[1] - q[1]) * far; fb[j + 2] = q[2] + (hz[2] - q[2]) * far; } else { fb[j] = q[0]; fb[j + 1] = q[1]; fb[j + 2] = q[2]; } } }
}
/* ice hangs under the rock */
function icicles(k, S, Q, I, by, sd, y9) { var v = S.ic, n, x, b, l, i, q = mix(k.wt, Q[1], 0.12), q2 = mix(k.wt, Q[1], 0.5); if (v < 0.04) return; for (n = 1; n < I.w - 1; n++) { if (hsh(n * 2.3 + sd) < 0.42) continue; b = I.B[n]; if (b < 0) continue; x = I.x0 + n; l = Math.round((2 + hsh(n * 5.1 + sd) * 6.4) * v); if (b > y9) { b = 44 + Math.round(hsh(n * 3 + sd) * 8); l = Math.round(l * 0.7); } for (i = 0; i < l; i++) px(x, b + by + i, i < l * 0.6 ? q : q2, 0.95); if (l > 4 && x < 127) for (i = 0; i < l >> 1; i++) px(x + 1, b + by + i, q2, 0.9); if (S.drip > 0.1) { i = (k.t * 0.7 + hsh(n)) % 1; if (hsh(n * 7) > 0.6) px(x, b + by + l + i * i * 16, k.wt, 0.9 * (1 - i)); } } }
function pine(k, S, Q, x, y, h, w, sd) { var j, c = mix(Q[15], '#103c60', 0.25), l = mix(Q[14], Q[15], 0.35), d = mix(c, Q[12], 0.3), cv = S.cov, sun = k.uW > 0.5 ? 1 : 0, i, hw, o, tr; rect(x, y - 2, 1, 3, Q[12]); for (j = 0; j < h - 1; j++) { tr = (j + sd) % 4; hw = Math.round(w * (j / h) * (0.62 + 0.13 * tr) + (hsh(j * 3 + sd) > 0.7 ? 0.6 : 0)); o = Math.round(S.am * 0.6 * Math.sin(S.wp * 1.7 + sd) * (1 - j / h) - S.ln * 0.7 * (1 - j / h)); for (i = -hw; i <= hw; i++) { var q = i * (sun ? -1 : 1) < -hw * 0.25 ? l : i * (sun ? -1 : 1) > hw * 0.45 ? d : c; if (cv > 0.15 && (tr < cv * 1.7 || j < 2 && cv > 0.3) && hsh(i * 2 + j * 5 + sd) < cv * 1.2) q = tr < 1 ? k.sc : mix(k.sc, Q[12], 0.18); px(x + o + i, y - h + j, q); } } }

/* ---------- the golden tree: baked once as leaf clusters and boughs, bent and lit every frame ---------- */
var TX = 72, BX = 51, BW = 34, BH = 40, BM = null, BL = null, BS = null, BU = null, BZ = null, CE = null, TOP = null, BOT = null;
var MS = [[67, 14, 8, 5, 0], [66, 8.6, 6.4, 3.6, 1], [73.6, 11, 5.6, 4, 1], [60.4, 12, 5, 2.7, 1], [69, 15, 6.4, 3.4, 1], [57.6, 18, 5, 2.2, 1], [77, 17, 4.4, 2.6, 1], [64, 19, 5, 2.6, 1], [72, 21, 3.8, 1.9, 1]];
var BO = [[73, 38, 71, 30, 3.2, 2.5], [71.4, 31, 68, 24, 2.4, 2], [68, 25, 61, 18, 1.7, 0.9], [68, 25, 69, 12, 1.8, 0.8], [71, 29, 76, 18, 1.7, 0.8], [61, 18, 56, 17, 0.9, 0.6]];
function plant() {
  if (BM) return; var n = BW * BH, x, y, i, j, m, a, b, q, d, G = {}; BM = new Int16Array(n).fill(-1); BL = new Uint8Array(n); BS = new Float32Array(n); BU = new Int8Array(n); BZ = new Float32Array(n); CE = []; TOP = new Float32Array(W); BOT = new Float32Array(W);
  for (j = -1; j < 16; j++) for (i = -1; i < 16; i++) { x = BX + i * 2.5 + (j & 1) * 1.2 + (hsh(i * 3.7 + j * 11.3) - 0.5) * 1.6; y = j * 2.1 + (hsh(i * 7.1 + j * 5.9) - 0.5) * 1.3; q = null;
    for (m = 0; m < MS.length; m++) { d = MS[m]; a = (x - d[0]) / d[2]; b = (y - d[1]) / d[3]; if (a * a + b * b + (hsh(i * 1.9 + j * 4.3 + m * 2.2) - 0.5) * 0.7 + (b > 0.3 ? 0.1 : 0) < 1) q = [a, b, m]; }
    if (q && y > 3) { G[i + '_' + j] = CE.length; CE.push({ x: x, y: y, nx: q[0], ny: q[1], m: q[2], bk: q[2] < 1, r: hsh(i * 2.3 + j * 8.7) - 0.5, th: hsh(i * 9.1 + j * 3.3), e: 0 }); } else G[i + '_' + j] = -1; G['p' + i + '_' + j] = [x, y]; }
  for (y = 0; y < BH; y++) for (x = 0; x < BW; x++) { var X = BX + x, bi = Math.floor(x / 2.5), bj = Math.floor(y / 2.1), bd = 99, bc = -1; for (j = bj - 1; j <= bj + 2; j++) for (i = bi - 2; i <= bi + 2; i++) { q = G['p' + i + '_' + j]; if (!q) continue; a = X - q[0]; b = (y - q[1]) * 1.25; d = a * a + b * b + Math.abs(a + b * 0.6) * 0.5; if (d < bd) { bd = d; bc = G[i + '_' + j]; } } BM[y * BW + x] = bd > 6 ? -1 : bc; }
  function cell(x, y) { return x < 0 || y < 0 || x >= BW || y >= BH ? -1 : BM[y * BW + x]; }
  for (y = 0; y < BH; y++) for (x = 0; x < BW; x++) { m = cell(x, y); i = y * BW + x; if (m < 0) continue; if (cell(x - 1, y) < 0 || cell(x, y + 1) < 0 || cell(x + 1, y) < 0 || cell(x, y - 1) < 0) CE[m].e = 1; BU[i] = cell(x, y + 1) !== m ? -2 : cell(x, y - 1) !== m && cell(x - 1, y) !== m ? 2 : cell(x - 1, y) !== m ? 1 : 0; }
  for (x = 0; x < BW; x++) { var lm = -1, dp = 99; for (y = 0; y < BH; y++) { m = cell(x, y); i = y * BW + x; if (m < 0) { lm = -1; dp = 99; continue; } q = CE[m]; if (q.m !== lm && !q.bk && (lm < 0 || q.ny < 0.1)) { dp = 0; lm = q.m; } else dp++; BS[i] = dp < 2 && !q.bk ? 0.08 + dp * 0.3 + hsh((x >> 1) * 3.1 + q.m) * 0.3 : 0; } }
  function bark(x, y, v) { x -= BX; if (x < 0 || x >= BW || y < 0 || y >= BH) return; BL[y * BW + x] = v; }
  BO.forEach(function (o, n) { var st = Math.ceil(Math.max(Math.abs(o[2] - o[0]), Math.abs(o[3] - o[1])) * 2), s; for (s = 0; s <= st; s++) { var f = s / st, cx = lerp(o[0], o[2], f) + Math.sin(f * 3.1 + n * 2) * 0.7, cy = lerp(o[1], o[3], f), w = lerp(o[4], o[5], f), k0; if (n === 0 && cy > 35) w += (cy - 35) * 0.9; for (x = Math.round(cx - w * 0.6); x <= Math.round(cx + w * 0.6 - 0.2); x++) { q = (x - cx) / w; k0 = q < -0.2 ? 1 : q > 0.25 ? 3 : 2; bark(x, Math.round(cy), k0); } } });
  for (y = 1; y < BH; y++) for (x = 0; x < BW; x++) { i = y * BW + x; if (BL[i] && !BL[i - BW] && y < 34) BZ[i] = 0.1 + hsh(x * 0.9 + y) * 0.4; }
  for (x = 0; x < W; x++) { TOP[x] = 99; BOT[x] = -1; if (x >= BX) for (y = 0; y < BH; y++) if (cell(x - BX, y) >= 0) { if (TOP[x] > 90) TOP[x] = y; BOT[x] = y; } }
}
var CT = new Int16Array(400), snx = new Float32Array(200);
function crown(k, S, Q, by) {
  var i, n = CE.length, c, t, w = S.w, lx = k.lx, ly = k.ly, R = ramp([mix(Q[16], Q[12], 0.35), Q[16], mix(Q[16], Q[17], 0.6), Q[17], Q[18]]), den = S.den, amb = w[3] + w[4] + w[5] + w[6] + w[8] + w[11] * 0.7, tw = 0.03 + 0.1 * clamp(k.gu, 0, 1.4);
  for (i = 0; i < n; i++) { c = CE[i]; if (c.th > den) { CT[i] = -1; continue; }
    t = 0.56 + 0.4 * (c.nx * lx + c.ny * ly) * (1 - 0.4 * amb) - 0.14 * amb * c.ny + 0.14 * ((c.x - 67) / 14 * lx + (c.y - 14) / 9 * ly) + c.r * 0.16; if (c.bk) t = t * 0.42 - 0.02; t += Math.sin(c.x * 0.2 + c.y * 0.14 + S.wp * 2.1 + c.r) * tw * (c.bk ? 0.3 : 1);
    if (S.lfl > 0.01) t += S.lfl * (c.e && c.nx < 0.2 ? 0.5 : 0.04); if (k.nW > 0 && S.win > 0) t += k.nW * S.win * clamp((c.x - 66) / 12, 0, 1) * (c.ny > 0 ? 0.3 : 0.1); CT[i] = clamp(t * 16, 1, 14) | 0; }
  var x, y, a, m, z, q, j, s, s1 = k.sc, s2 = mix(k.sc, Q[12], 0.2), b1 = nq(k, '#d8b0a8'), b2 = nq(k, '#a07c94'), b3 = nq(k, '#6c5480'), B = k.uW > 0.5 ? [0, b3, b2, mix(b1, k.gold, 0.6 * k.k1)] : [0, mix(b1, '#b8ccff', 0.4 * k.k2), b2, b3], cv = S.cov * 1.1, ln = S.ln * 0.8, am = S.am * 0.7;
  for (x = 0; x < 120; x++) snx[x] = 0.5 + Math.sin(S.wp * 1.9 + (x - 45) * 0.08) * (am > 0.04 ? 1 : 0);
  for (y = 0; y < BH; y++) { var h = y > 34 ? 0 : (34 - y) / 28, l0 = -ln * h * (0.5 + h), a0 = am * h; if (y + by < 0) continue; j = ((y + by) * W + BX - 8) * 3; for (x = BX - 8; x < BX + BW; x++, j += 3) { s = (x > TX ? x - TX : TX - x) / 16; m = (x - l0 + a0 * (0.7 + s) * snx[x - y] + 0.5 | 0) - BX; z = (y - S.sag * s * s * h + 64.5 | 0) - 64; if (m < 0 || m >= BW || z < 0 || z >= BH) continue; i = z * BW + m; a = BM[i];
    if (a >= 0 && CT[a] >= 0) { q = BS[i]; if (q > 0 && cv > q) q = cv > q + 0.15 ? s1 : s2; else { q = CT[a] + BU[i]; q = R[q < 0 ? 0 : q > 15 ? 15 : q]; } } else if (BL[i] > 0) q = BZ[i] > 0 && cv > BZ[i] ? s1 : B[BL[i]]; else continue; fb[j] = q[0]; fb[j + 1] = q[1]; fb[j + 2] = q[2]; } }
}

/* ---------- water ---------- */
/* x, top, end, width, needs this much rain, island */
var FL = [[55, 43, 72, 6.4, 0, 0], [48.5, 42, 66, 2, 0.25, 0], [76.5, 44, 72, 3, 0.4, 0], [84.5, 44, 68, 2.4, 0.3, 0], [101, 43, 66, 2.4, 0.5, 0], [20.4, 45, 72, 3, -1, 1], [2, 45, 66, 2, 0.6, 1]];
/* the fall stands still as a curtain of ice */
function frozen(k, S, Q, p, y0, n) { var i, w = Math.round(p[3] + 2), L, y, x, a = k.wt, b = mix(k.wt, Q[1], 0.5), d = mix(k.wt, Q[0], 0.62), v = clamp(S.ic * 1.15 - 0.1, 0, 1), q; for (i = 0; i < w; i++) { L = Math.round((p[2] - p[1]) * (0.5 + 0.42 * hsh(i * 2.7 + n) - 0.3 * Math.abs(i / (w - 1) - 0.45)) * v); x = Math.round(p[0] - w / 2 + i); for (y = 0; y < L; y++) { q = [a, b, a, d, a, b, d, a, b][(i + n) % 9]; if (hsh(i * 5 + (y >> 2)) > 0.72) q = b; px(x, y0 + y, q, y > L - 3 ? 0.8 : 1); } } if (v > 0.9) { y = (k.t * 5) % 34; if (y < 18) for (i = 0; i < 3; i++) px(p[0] - 2 + i, y0 + y - i, '#ffffff'); } }
function falls(k, S, Q) {
  var a = mix(k.wt, Q[2], 0.1), b = mix(Q[7], k.wt, 0.45), n, f, y, i, s, w, xx, al, q, t = k.t, fw = S.flw, wn, p, y0, ow, br, xe, X0, X1;
  for (n = 0; n < FL.length; n++) { p = FL[n]; ow = n === 5 ? 0.3 + fw * 0.45 : n ? clamp((fw - 0.62 - p[4] * 0.4) * 2.4, 0, 1.2) : 0.55 + fw * 0.5; if (ow < 0.04) continue; y0 = p[1] + (p[5] ? S.bL : S.bM); br = n && n !== 5 ? 0.95 : 0.4; wn = S.wn * (0.75 + 0.35 * Math.sin(S.wp * 1.4 - n * 0.7));
    for (y = y0; y < 64; y++) { f = (y - y0) / (p[2] - p[1]); if (f > 1.05 || f > ow * 3) break; w = p[3] * (0.6 + 0.4 * ow) * (1 + f * 0.6); xx = p[0] - wn * 11 * f * f - w / 2 + (n ? Math.sin(n * 2.3 + y * 0.2) * 0.4 : 0); for (i = 0; i <= w; i++) { s = n2(i * 1.3 + n * 7.3, (y - y0) * 0.3 / (0.75 + f * 0.5) - t * (4.6 + (n & 1) * 0.6) + i * 1.7); al = clamp((s - f * br + (n ? 0.02 : 0.24) + 0.16 * ow - wn * f * 0.16) * 3.6, 0, 1) * clamp((1.05 - f) * 5, 0, 1) * Math.min(1, ow * 1.6); if (al < 0.06) continue; q = s > 0.46 ? a : b; px(xx + i, y, q, al * 0.97); } }
    if (S.ic > 0.05 && (n < 1 || n === 5)) frozen(k, S, Q, p, y0, n);
    /* torn spray where it thins out into air */
    al = (0.6 - 0.3 * Math.min(1, S.wn)) * Math.min(1, ow); xe = p[0] - wn * 11; X0 = Math.max(0, Math.round(xe - 8 - wn * 6)); X1 = Math.min(127, Math.round(xe + 8)); for (y = p[2] - 8; y < 64; y++) for (i = X0; i <= X1; i++) { s = n2(i * (0.27 + 0.13 * Math.min(1, S.wn)) + n * 5 + t * 0.4 + wn * t * 0.9, y * 0.36 + t * 0.7) * 1.1 - Math.abs(i - xe) * 0.05 / (1 + wn * 0.6) - Math.abs(y - p[2] + 1) * 0.05 - 0.2; if (s > 0) px(i, y + (p[5] ? S.bL : S.bM), a, Math.min(1, s * 3.4) * al); } }
}
/* pond with a plank path over it */
function pond(k, S, Q, by) {
  var y, x, c = 58.5, a = mix(Q[7], Q[1], 0.45), b = mix(Q[1], k.wt, 0.45), d = mix(Q[7], Q[12], 0.3), ic = S.icp, h; for (y = 37; y < 44; y++) { h = [3, 5, 6, 6, 6, 5, 3][y - 37]; if (y > 41) { h = y === 43 ? 3 : 4; c = 56; } else c = 58.5; for (x = Math.round(c - h); x <= c + h - 0.4; x++) { var s = n2(x * 0.32, y * 0.9 - k.t * 0.8); px(x, y + by, y === 37 ? d : s > 0.62 ? b : a); if (ic > 0 && y < 43 && Math.abs(x - c) > h - 1 - ic * 5 * n2(x * 0.5, y)) px(x, y + by, k.sc, 0.8); } }
  var p1 = nq(k, '#e8c4a0'), p2 = nq(k, '#a47c90'); for (x = 51; x < 67; x++) { px(x, 38 + by, S.cov > 0.4 ? k.sc : x % 4 === 3 ? p2 : p1); px(x, 39 + by, p2); } [52, 58, 64].forEach(function (z) { px(z, 40 + by, p2); });
}
function puddles(k, S, Q, by) { var v = clamp(S.fw * 1.4, 0, 1), q = mix(Q[2], Q[1], 0.35), i, u, h; if (v < 0.05) return; [[79, 41, 6], [96, 40, 4], [68, 41, 3]].forEach(function (p, n) { h = Math.round(p[2] * clamp(v * 1.3 - n * 0.15, 0, 1)); if (h < 1) return; hl(p[0] - h, p[1] + by, h * 2, q); hl(p[0] - h + 2, p[1] + 1 + by, Math.max(0, h * 2 - 3), mix(q, Q[7], 0.5)); if (S.w[8] > 0.3) { hl(p[0] - h - 1, p[1] + by, 2, k.sc); hl(p[0] + h - 1, p[1] + by, 3, k.sc); } }); }

/* ---------- bridge, house, garden, jetty, boat ---------- */
function by9(S, x) { var u = clamp((x - 24) / 22, 0, 1), a = 4 * u * (1 - u); return lerp(41 + S.bL, 38 + S.bM, u) + a * (2.6 + S.fw * 0.5 + S.cov * 0.6) + a * S.sw9 * Math.sin(S.wp * 1.45 + u * 2.6); }
function bridge(k, S, Q) {
  var x, y, p = nq(k, '#f0cca4'), p2 = nq(k, '#a87c8c'), r = nq(k, '#fff0d8'), o = S.sw9 * 0.9 * Math.sin(S.wp * 1.45 + 0.6);
  for (x = 25; x <= 45; x++) { y = Math.round(by9(S, x)); var u = (x - 24) / 22, a = 4 * u * (1 - u), xo = Math.round(o * a); px(x + xo, y - 6 + Math.round(a * 0.8), r); if (x % 4 === 1) { vl(x + xo, y - 5, 5, r, 0.55); } px(x, y, S.cov > 0.3 && hsh(x) < S.cov * 1.6 ? k.sc : x % 3 === 2 ? p2 : p); px(x, y + 1, p2); if (S.ic > 0.2 && x % 3 === 0) vl(x, y + 2, Math.round(1 + 1.3 * S.ic * hsh(x * 3)), k.wt, 0.9); }
  [[24, 41 + S.bL], [46, 38 + S.bM]].forEach(function (e) { rect(e[0], e[1] - 8, 2, 9, nq(k, '#a47890')); rect(e[0], e[1] - 9, 2, 1, S.cov > 0.3 ? k.sc : nq(k, '#ff8c60')); });
}
var DX = 86, DY = 37;
function house(k, S, Q) {
  var b = S.bM, L = S.win, w = nq(k, '#fff2dc'), wd = nq(k, '#d8bcc8'), tm = nq(k, '#58809c'), rf = nq(k, '#f0644c'), rl = nq(k, '#ff9c78'), rd = nq(k, '#b44060'), ins = mix(nq(k, '#4c4870'), '#ffb860', 0.85 * L), i, x, y, lt = k.uW > 0.5, sn = S.cov, op = 0, s;
  rect(80, 24 + b, 4, 13, lt ? wd : w); rect(90, 24 + b, 9, 13, w); rect(97, 24 + b, 2, 13, lt ? mix(w, k.gold, 0.6 * k.k1) : wd); rect(84, 24 + b, 6, 2, w); vl(80, 24 + b, 13, tm); vl(98, 24 + b, 13, tm); hl(80, 36 + b, 4, tm); hl(90, 36 + b, 9, tm); vl(83, 25 + b, 12, tm); vl(90, 25 + b, 12, tm); hl(83, 25 + b, 8, tm);
  x = Math.round(6 * (1 - op)); if (x > 0) { rect(84, 26 + b, x, 11, nq(k, '#48b0a8')); if (x > 4) { vl(86, 27 + b, 9, nq(k, '#308494')); px(88, 31 + b, nq(k, '#ffe088')); } }
  rect(92, 27 + b, 5, 6, tm); rect(93, 28 + b, 3, 4, mix(nq(k, '#5480b0'), '#ffcc68', L)); hl(91, 33 + b, 7, tm); if (sn > 0.4) hl(91, 26 + b, 7, k.sc); if (sn > 0.4) hl(91, 32 + b, 7, k.sc); else [92, 94, 96].forEach(function (z, n) { px(z, 32 + b, nq(k, ['#ff6c84', '#ffd050', '#ff6c84'][n])); });
  /* roof: a steep trapezium with a long eave */
  rect(93, 11 + b, 3, 7, nq(k, '#c8a0b0')); hl(92, 11 + b, 5, sn > 0.3 ? k.sc : nq(k, '#8c6c94'));
  for (i = 0; i < 9; i++) { y = 15 + i + b; x = 85 - Math.round(i * 0.8); var x2 = 94 + Math.round(i * 0.8); hl(x, y, x2 - x + 1, i > 7 ? rd : i % 3 === 2 ? mix(rf, rd, 0.4) : rf); if (lt) { hl(x2 - 2, y, 3, mix(rl, k.gold, 0.5 * k.k1)); } else { hl(x, y, 3, rl); } if (sn > 0.06) { s = clamp(sn * 1.5 - i * 0.07, 0, 1); if (s > 0.4) for (var z = x; z <= x2; z++) if (hsh(z * 1.3 + (i >> 1) * 7) < (i > 6 ? s * 0.8 - 0.1 : s * 1.3 - 0.1)) px(z, y, i > 6 ? mix(k.sc, Q[12], 0.14) : k.sc); } }
  hl(85, 15 + b, 10, sn > 0.3 ? k.sc : rl); rect(89, 18 + b, 3, 3, tm); px(90, 19 + b, mix(nq(k, '#5480b0'), '#ffcc68', L));
  if (S.ic > 0.1) for (x = 79; x < 101; x += 2) if (hsh(x * 2.7) > 0.3) vl(x, 24 + b, Math.round((1 + 3 * hsh(x * 1.9)) * S.ic), k.wt, 0.95);
  if (L > 0.03) { gl9(k, 94, 30 + b, 12, '#ff9c48', L * (0.12 + 0.12 * k.uW + 0.36 * k.nW)); gl9(k, 94, 40 + b, 11, '#ff9838', L * 0.26 * k.nW); }
}
function smoke(k, S, Q) { var i, v = S.smk, p, x, y, n = 12, h, q = mix(Q[2], '#ffffff', 0.2 + 0.4 * k.dw), a; if (v < 0.05) return; for (i = 0; i < n; i++) { p = (k.t * 0.045 + i / n) % 1; y = 10 + S.bM - p * 9 * (1 - 0.8 * Math.min(1, S.wn)); x = 94 + p * -(5 + 22 * S.wn) + Math.sin(p * 7 + k.t * 0.3) * 1.2; a = v * 0.6 * (1 - p) * (1 - p); hl(x - 1, y, 2 + (p > 0.4 ? 1 : 0), q, a); hl(x, y - 1, 2, q, a * 0.8); if (p > 0.3) px(x + 2, y - 1, q, a * 0.6); } }
/* garden: a row of pointed cabbages, bean poles */
function garden(k, S, Q, by) { var g = nq(k, '#a4e484'), g2 = nq(k, '#3ca488'), p = nq(k, '#d8a890'), v = S.cov, i, x; hl(98, 42 + by, 9, nq(k, '#9c7090')); [[99, 0], [102, 1], [105, 0]].forEach(function (q, n) { x = q[0]; px(x - 1, 41 + by, g2); px(x, 41 + by, g); px(x + 1, 41 + by, g2); px(x, 40 + by, v > 0.35 ? k.sc : g); px(x + (n & 1 ? 1 : -1), 40 + by, v > 0.5 ? k.sc : g2); }); }
function jetty(k, S, Q) { var b = S.bM, a = nq(k, '#e8c4a0'), d = nq(k, '#a47890'), i, f = S.lp, sg; for (i = 103; i < 112; i++) { px(i, 38 + b, S.cov > 0.4 ? k.sc : i % 3 === 0 ? d : a); px(i, 39 + b, d); } for (i = 0; i < 5; i++) { px(109 - i, 40 + i + b, d); px(108 - i, 40 + i + b, d); }
  /* post, arm, lantern */ rect(110, 25 + b, 1, 13, d); hl(106, 25 + b, 5, d); if (S.cov > 0.4) hl(106, 24 + b, 5, k.sc); sg = Math.round(Math.sin(S.wp * 2.2) * Math.min(1, S.wn) * 1.2 - S.wn * 0.7); px(106 + (sg > 0 ? 1 : sg < 0 ? -1 : 0), 26 + b, d); rect(105 + sg, 27 + b, 3, 3, mix(nq(k, '#9c9cb8'), '#ffcc60', f)); if (f > 0.03) { px(106 + sg, 28 + b, '#fff8dc', f); gl9(k, 106 + sg, 28 + b, 13, '#ffa648', f * (0.16 + 0.2 * k.nW)); gl9(k, 105, 40 + b, 13, '#ff9838', f * (0.08 + 0.26 * k.nW)); } }
function rope(k, x0, y0, x1, y1, sg) { var n = Math.ceil(Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0))) || 1, i, q = nq(k, '#fff0d8'); for (i = 0; i <= n; i++) px(Math.round(lerp(x0, x1, i / n)), Math.round(lerp(y0, y1, i / n) + sg * 4 * i / n * (1 - i / n)), q, 0.9); }
/* the boat: teal hull with small wing sails below, a gaff-less mainsail behind the mast and a jib before it */
function boat(k, S, Q) {
  var B = S.B, x = Math.round(B.x), y = 37 + Math.round(B.y), a = nq(k, '#2c9cb0'), d = nq(k, '#1c6484'), l = nq(k, '#fff0d4'), m = nq(k, '#a47890'), c = nq(k, '#fff4e0'), c2 = nq(k, '#ff8c54'), r, i, lt = k.uW * S.sunv, hv = clamp(S.wn, 0, 1.2), q, lit = S.B.l, sh = nq(k, '#d4bcd4'), yy, bl, xl, xr, sn = S.cov > 0.4;
  if (lt > 0.05) { c = mix(c, '#ffd070', 0.5 * lt); c2 = mix(c2, '#ff6c30', 0.5 * lt); sh = mix(sh, '#e89c70', 0.5 * lt); } rect(x, y - 27, 1, 27, m);
  /* both sails come down the mast from the head and are rolled on the boom and the foredeck */
  var u = S.sail, n = Math.round(20 * u), z; for (r = 0; r < n; r++) { yy = y - 5 - n + r; z = n > 1 ? r / (n - 1) * 19 : 19; bl = Math.sin(z / 19 * PI) * (0.6 + hv * 2.4 + 0.5 * Math.sin(S.wp * 2.3)) * u; i = z > 11.5 && z < 13.5; q = i ? c2 : c; xl = Math.round(x + 1 - bl * 0.3); xr = Math.round(x + 1 + z * 0.36 - bl * 0.6); hl(xl, yy, xr - xl + 1, q); if (z > 5) px(xr, yy, i ? mix(c2, sh, 0.5) : sh);
    if (z > 3) { xl = Math.round(x - 1 - (z - 3) * 0.4 - bl); xr = Math.round(x - 2 - (z - 3) * 0.1 - bl * 0.5); if (xr >= xl) { hl(xl, yy, xr - xl + 1, k.dw > 0.5 ? c : sh); if (S.lfl > 0.05) px(xl, yy, '#fff4d8', S.lfl); } } }
  if (u < 0.75) { z = Math.round(7 * Math.min(1, (1 - u) * 1.5)); hl(x + 1, y - 6, z, c); if (u < 0.35) hl(x + 1, y - 7, z - 2, c); px(x + 3, y - 6, c2); if (z > 5) px(x + 6, y - 6, c2); hl(x - 7, y - 3, Math.round(z * 0.7), k.dw > 0.5 ? c : sh); }
  hl(x, y - 5, 9, m); if (sn) { hl(x + 1, y - (u < 0.35 ? 8 : 6), u < 0.35 ? 5 : 8, k.sc); px(x, y - 28, k.sc); }
  hl(x - 9, y - 3, 2, l); hl(x + 7, y - 3, 2, l); hl(x - 8, y - 2, 17, l); hl(x - 8, y - 1, 16, a); hl(x - 7, y, 15, mix(a, l, 0.2)); hl(x - 6, y + 1, 13, a); hl(x - 4, y + 2, 9, d); hl(x - 2, y + 3, 5, d); if (k.uW > 0.5) vl(x + 7, y - 2, 3, mix(l, k.gold, 0.6)); if (sn) hl(x - 7, y - 3, 13, k.sc);
  /* stern lantern */
  if (lit > 0.03) { vl(x + 7, y - 9, 6, m); rect(x + 6, y - 11, 3, 3, mix(nq(k, '#9c9cb8'), '#ffcc60', lit)); px(x + 7, y - 10, '#fff8dc', lit); gl9(k, x + 7, y - 10, 11, '#ffa648', lit * (0.16 + 0.22 * k.nW)); }
  /* wing sails, slowly paddling */
  var f = Math.round(Math.sin(k.t * 1.5 + 1) * 1.1); for (i = 0; i < 2 + Math.round(2 * u); i++) { hl(x - 6 - i, y + 3 + i + (i > 1 ? f : 0), 4, i & 1 ? mix(c, c2, 0.4) : c); hl(x + 3 + i, y + 3 + i + (i > 1 ? f : 0), 4, i & 1 ? mix(c, c2, 0.4) : mix(c, Q[12], 0.16)); }
  rope(k, 110, 36 + S.bM, x - 8, y - 2, 1.6 * (1 - Math.min(1, S.wn * 1.6))); rope(k, 105, 38 + S.bM, x - 6, y + 1, 1.2 * (1 - Math.min(1, S.wn)));
}
/* a great island nobody knows slides through the fog: turf, firs and a broken tower, one window lit in the dark */
var GI = null;
function stranger(k, S, Q) {
  var v = clamp((S.w[4] - 0.25) * 1.5, 0, 1), q, q2, x, y, i, j, h, X; if (v < 0.05) return; if (!GI) { GI = []; for (i = -17; i < 18; i++) GI.push([Math.round(-1.4 * Math.pow(1 - Math.pow(Math.abs(i) / 17.5, 2.4), 0.6)), Math.round(2 + 12 * Math.pow(1 - Math.abs(i + 2) / 20, 1.4) + hsh(i * 1.3) * 3 * (1 - Math.abs(i) / 18))]); }
  q = mix(Q[1], T3(k, '#6c88b0', '#80607c', '#1c3468'), 0.62); q2 = mix(q, Q[2], 0.3); X = 35 + Math.sin(k.t * 0.12 + 0.6) * 11; y = 21 + Math.sin(k.t * 0.3) * 1.1; v *= 0.8 + 0.14 * Math.sin(k.t * 0.31 + 0.5);
  function col(i, a, b, c, m) { var f, u = X + i; for (f = a; f < b; f++) spot(u, y + f, c, v * m); }
  for (i = 0; i < 35; i++) { j = i - 17; for (h = GI[i][0]; h < GI[i][1]; h++) spotx(X + j, Math.round(y) + h, h < 1 ? q : q2, v * clamp((GI[i][1] - h) / 6 + 0.25, 0, 1)); }
  y = Math.round(y); for (i = 0; i < 5; i++) spotx(X + 3 + i, 0, q, 0); for (i = 0; i < 5; i++) for (h = -12 + [0, 1, 3, 2, 4][i]; h < 0; h++) spotx(X + 2 + i, y + h, q, v); [[-9, 8], [-6, 6], [-12, 5], [11, 6]].forEach(function (p) { for (h = 0; h < p[1]; h++) for (j = -(h >> 2); j <= h >> 2; j++) spotx(X + p[0] + j, y - 1 - p[1] + h, q, v); });
  if (k.dw < 0.9) { j = (1 - k.dw) * v; spotx(X + 4, y - 7, '#ffd070', j); spotx(X + 4, y - 6, '#ffd070', j); gl9(k, X + 4, y - 6, 9, '#ffa850', 0.3 * j); }
}
function spotx(x, y, q, a) { var i = Math.floor(x), u = x - i; px(i, y, q, a * (1 - u)); px(i + 1, y, q, a * u); }
/* snow slabs let go of rims, roof and boughs; icicles snap; hail rolls over the edge. x, y of the edge, width, 0 main island 1 left 2 roof */
var SLB = [[70, 43, 8, 0], [80, 23, 7, 2], [93, 43, 7, 0], [13, 44, 7, 1], [62, 42, 6, 0], [99, 23, 6, 2], [84, 44, 8, 0], [20, 43, 5, 1]];
function slides(k, S, fresh) {
  var on = S.on, p, t, x, y, i, y0, f, T, w; S.slt += k.dt; if (S.slk === 0) { if ((on === 9 || on === 8 || on === 7) && S.slt > 2.4 && (S.ct > 13)) { S.sln++; S.slk = on === 9 ? 1 : on === 8 ? 2 : 3; S.slt = 0; } return; }
  p = SLB[S.sln % 8]; t = S.slt; y0 = p[1] + (p[3] === 1 ? S.bL : S.bM); w = p[2]; if (t > 3.2) { S.slk = 0; S.slt = 0; return; }
  if (S.slk === 1) {
    if (p[3] === 2) { f = p[0] < 90 ? -1 : 1; T = Math.min(1, t / 0.9); for (i = 0; i < w; i++) { x = p[0] + (i - (1 - T * T) * 7) * -f * 0.62 - f * 2; y = y0 + 1 - (i + (1 - T * T) * 7) * 1; if (t < 0.9) rect(x, Math.max(15 + S.bM, y), 2, 2, k.wt); } if (t >= 0.9) { T = t - 0.9; y = y0 + 14 * T * T; if (y < 36 + S.bM) for (i = 0; i < 3; i++) rect(p[0] + (i * 2 - 2), y - (i & 1) * 2 - 1, 3, 3 - (i & 1), k.wt); else { T = clamp((3.2 - t) * 1.2, 0, 1); hl(p[0] - 3, 37 + S.bM, 6, k.wt, T); hl(p[0] - 2, 36 + S.bM, 3, k.wt, T); } } return; }
    for (i = 0; i < 4; i++) { T = t - 0.5 - i * 0.13; x = p[0] - w / 2 + i * w / 4; y = T < 0 ? y0 + Math.min(1.6, t * 3) : y0 + 1.6 + 13 * T * T; if (y < 66) { rect(x, y - 1, 3, 3 + (i & 1), k.wt); hl(x, y + 2 + (i & 1), 2, mix(k.wt, k.Qq[0], 0.5)); px(x + 2, y + 1, mix(k.wt, k.Qq[0], 0.35)); }
      if (T > 0) for (f = 0; f < 7; f++) { y = y0 + 2 + 13 * T * T * (0.15 + 0.12 * f) * 0.8; if (y < 64) rect(x + (hsh(f * 3 + i) - 0.5) * (3 + T * 5), y, 1 + (f & 1), 1, k.wt, clamp(1.1 - T * 0.45, 0, 0.8)); } } return; }
  if (S.slk === 2) { if (p[3] === 2) p = SLB[(S.sln + 1) % 8]; for (i = 0; i < 3; i++) { T = t - i * 0.35; if (T < 0) continue; y = y0 + 4 + 26 * T * T; x = p[0] + [0, 4, -3][i]; if (y > 66) continue; vl(x, y, 5 - i, k.wt); vl(x + 1, y, 3 - (i >> 1), mix(k.wt, k.Qq[1], 0.45)); } return; }
  if (p[3] === 2) y0 = 42 + S.bM; for (i = 0; i < 16; i++) { T = t - i * 0.11; if (T < 0) continue; x = p[0] + (hsh(i * 3.1) - 0.5) * 4; if (T < 0.4) { rect(x + (0.4 - T) * (i & 1 ? 14 : -14), y0 - 1 - (0.4 - T) * 4, 2, 2, k.wt); continue; } T -= 0.4; y = y0 + 24 * T * T; if (y < 66) rect(x + (hsh(i * 1.7) - 0.5) * T * 9, y, 2, 2, k.wt); }
}

/* ---------- rain, hail, sleet, snow ---------- */
function land(S, x) { var r = Math.random(), i = clamp(x | 0, 0, 127); if (i > 54 && i < 80 && TOP[i] < 40 && r < 0.6) return [TOP[i] + 1 + Math.random() * 6, 1]; if (i > 78 && i < 101 && r < 0.6) return [16 + Math.abs(i - 89.5) * 0.7 + Math.random() * 2, 1]; if (i > 47 && i < 109 && r < 0.86) return [37 + S.bM + Math.random() * 5, 1]; if (i < 26 && r < 0.7) return [41 + S.bL + Math.random() * 2, 1]; if (i > 24 && i < 48 && r < 0.3) return [by9(S, i), 1]; if (i > 111 && r < 0.4) return [36, 1]; return [48 + Math.random() * 18, 0]; }
function fall(k, S) {
  var I = S.I, i, q, n = 190, x, y, j, A = S.dp, to = [0, 0, 0, 0, 0, 0]; if (S.ct > 2.6) { if (S.on === 5) to[0] = 0.42; if (S.on === 6) to[1] = 0.95; if (S.on === 7) to[2] = 0.32; if (S.on === 8) to[3] = 0.42; if (S.on === 9) to[4] = 0.44; if (S.on === 11) to[5] = 0.7; }
  for (i = 0; i < 6; i++) I[i] = to[i] > I[i] ? Math.min(to[i], I[i] + k.dt * (0.012 + I[i] * 0.45)) : Math.max(to[i], I[i] - k.dt * (0.02 + I[i] * 0.4)); var sum = Math.min(1, I[0] + I[1] + I[2] + I[3] + I[4] + I[5]);
  function pick(q, warm) { var r = Math.random(), z = 0, m, L; q.k = -1; for (m = 0; m < 6; m++) { z += I[m]; if (r < z) { q.k = m; break; } } q.w = Math.random() * 0.9; if (q.k < 0) return; q.y = warm ? Math.random() * 60 : -2 - Math.random() * 26; q.s = -[0.12, 0.02, 0.12, 0.24, 0.3, 0.8][q.k]; var X = Math.random() * 128; L = land(S, X); q.l = L[0]; q.g = L[1]; q.x = X - q.s * (q.l - q.y); q.b = 0; q.h = Math.random() * 6; q.v = [66, 104, 74, 52, 6.5, 92][q.k] * (0.85 + Math.random() * 0.3) * (q.k === 4 ? 0.8 + q.f * 0.3 : 1); if (q.y > q.l) q.y = q.l - 1; }
  if (!A) { A = S.dp = []; for (i = 0; i < n; i++) A.push({ k: -1, w: 0, f: i % 3 ? 1 : 0.7 }); S.sp = []; if (S.ct > 90) { for (i = 0; i < 6; i++) I[i] = to[i]; for (i = 0; i < n; i++) pick(A[i], 1); } }
  var c1 = nq(k, '#f4faff'), c2 = nq(k, '#bcccf0'), cs = k.wt; if (k.dw < 1) c1 = mix(c1, '#c4d8f8', 0.5 * (1 - k.dw));
  for (i = 0; i < n; i++) { q = A[i]; if (q.k < 0) { q.w -= k.dt; if (q.w < 0 && sum > 0.004) pick(q); continue; }
    if (q.b) { q.vy += 95 * k.dt; q.y += q.vy * k.dt; q.x += q.s * k.dt; if (q.y > q.l && q.x > 47 && q.x < 109) { q.y = q.l; q.b++; q.vy = -15; if (q.b > 5) { q.k = -1; continue; } } if (q.y > 66) { q.k = -1; continue; } rect(q.x, q.y - 1, 2, 2, cs); continue; }
    q.y += q.v * k.dt; q.x += q.v * q.s * k.dt;
    if (q.y >= q.l) { if (q.k === 2 && q.g) { q.b = 1; q.vy = -18 - Math.random() * 12; q.s = Math.random() * 18 - 9; if (q.l < 34) q.l = 40; continue; } if (q.k !== 4 && q.g && S.sp.length < 46) S.sp.push([q.x, q.l, 0]); pick(q); if (q.k >= 0) { var ny = -2 - Math.random() * 20; q.x += q.s * (ny - q.y); q.y = ny; } continue; }
    x = q.x; y = q.y; if (q.k === 4) { x = Math.round(x + Math.sin(k.t * 0.9 + q.h) * 1.8); y = Math.round(y); if (q.f === 1) rect(x, y, 2, 2, cs); else px(x, y, cs); continue; } if (q.k === 2) { rect(x, y, 2, 2, cs); continue; }
    if (q.k === 3) { if (i & 1) { px(x, y, cs); px(x + 1, y, cs); px(x, y + 1, c2); } else for (j = 0; j < 3; j++) px(x - j * q.s, y - j, c2, 0.9 - j * 0.2); continue; }
    var L = [4, 9, 0, 0, 0, 6][q.k] - (q.f < 1 ? 2 : 0); for (j = 0; j < L; j++) px(x - j * q.s, y - j, j < 2 && q.f === 1 ? c1 : c2, (q.f < 1 ? 0.5 : 0.85) * (1 - j / L * 0.6)); }
  for (i = S.sp.length - 1; i >= 0; i--) { q = S.sp[i]; q[2] += k.dt * 3.6; if (q[2] > 1) { S.sp.splice(i, 1); continue; } var f = q[2]; px(q[0] - 1 - f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); px(q[0] + 1 + f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); }
}
/* golden leaves come off the tree and sail away under the islands */
function leaves(k, S) {
  var L = S.lv, i, q, w = S.w, r = (k.t % 17 < 2.4 ? 5.5 * (1 - S.cov) * clamp(1 - S.fw, 0, 1) : 0) + 0.7 * (1 - S.cov) + 8 * w[2] + 14 * w[11] + 0.8 * w[3] + (S.den > S.dto + 0.01 ? 5 : 0), LC = [k.Qq[17], k.Qq[18], nq(k, '#ff9454')], wn = S.wn, x; if (Math.random() < r * k.dt && L.length < 44) { x = 56 + Math.random() * 22; L.push([x, S.bM + 6 + Math.random() * (BOT[x | 0] - 6), Math.random() * 6, Math.random() * 3 | 0, Math.random()]); }
  for (i = L.length - 1; i >= 0; i--) { q = L[i]; q[0] -= k.dt * (3 + wn * 38) * (0.7 + q[4] * 0.5); q[1] += k.dt * (4.4 + Math.sin(k.t * 2 + q[2]) * 3.4 + wn * 2 * Math.sin(k.t * 1.3 + q[2])); if (q[0] < -2 || q[1] > 65) { L.splice(i, 1); continue; } rect(q[0] + Math.sin(k.t * 1.7 + q[2]) * 1.4, q[1], 2, Math.sin(k.t * 5 + q[2]) > 0 ? 1 : 2, LC[q[3]]); }
}
/* a thing that rides up or down takes its next pixel in a smooth glide: whole pixels in S[n], the rest in S[n + 'f'] */
function ride(S, n, y, dt, fresh) { var p = n + 'p', g = n + 'g'; if (fresh) S[p] = S[g] = Math.round(y); if (Math.abs(y - S[g]) > 0.62) S[g] += y > S[g] ? 1 : -1; S[p] += clamp(S[g] - S[p], -dt * 1.5, dt * 1.5); S[n] = Math.round(S[p]); S[n + 'f'] = S[p] - S[n]; }
var GC = new Float32Array(H * 3 + 6);
function pools(k, S, Q, v) { var i, j; var kb = S.kb, sq = mix(Q[12], Q[3], 0.5), h, gw = mix('#fff6c8', Q[2], 0.3), lv = 0.2 * v * (k.dw + 0.4 * k.uW); for (i = 0, j = 0; i < CN; i++, j += 3) { if (i < W * 8 || Math.abs(fb[j] - kb[j]) + Math.abs(fb[j + 1] - kb[j + 1]) + Math.abs(fb[j + 2] - kb[j + 2]) < 4) continue; h = (i & 127) + ((i >> 7) - 36) * 0.9 - S.px; h -= Math.round(h / 104) * 104; h = Math.abs(h) / 24; if (h < 0.95) { h = clamp((0.95 - h) * 5, 0, 1) * lv; fb[j] += (gw[0] - fb[j]) * h; fb[j + 1] += (gw[1] - fb[j + 1]) * h; fb[j + 2] += (gw[2] - fb[j + 2]) * h; continue; } h = smooth01(h, 0.95, 1.2) * 0.32 * v; if (h > 0) { fb[j] += (sq[0] - fb[j]) * h; fb[j + 1] += (sq[1] - fb[j + 1]) * h; fb[j + 2] += (sq[2] - fb[j + 2]) * h; } } }
function tints(k, w) { var i, j, n, q, Q = []; for (j = 0; j < 19; j++) { q = [0.5, 0.5, 0.5]; q[0] = q[1] = q[2] = 0; for (i = 0; i < 12; i++) if (w[i] > 0.002) for (n = 0; n < 3; n++) q[n] += w[i] * (PD[i][j][n] * k.dw + PU[i][j][n] * k.uW + PN[i][j][n] * k.nW); Q[j] = q; } return Q; }
function glide(S) { var x, y, d, c, j, f, m = S.bMf, l = S.bLf, o = S.bTf, b = S.bBf, e, i; if (Math.abs(m) + Math.abs(l) + Math.abs(o) + Math.abs(b) < 0.01) return;
  for (x = 0; x < W; x++) { d = x < 25 ? l : x < 46 ? lerp(l, m, (x - 24) / 22) : x < 111 ? m : b; if (Math.abs(d) < 0.01 && (x < 28 || x > 45 || Math.abs(o) < 0.01)) continue; for (y = 0, j = x * 3, i = 0; y < H; y++, j += W * 3, i += 3) { GC[i] = fb[j]; GC[i + 1] = fb[j + 1]; GC[i + 2] = fb[j + 2]; }
    for (y = 3; y < H - 1; y++) { e = x > 27 && x < 46 && y > 42 ? o : d; if (e === 0) continue; f = e > 0 ? e : -e; i = y * 3; c = e > 0 ? i - 3 : i + 3; j = (y * W + x) * 3; fb[j] = GC[i] + (GC[c] - GC[i]) * f; fb[j + 1] = GC[i + 1] + (GC[c + 1] - GC[i + 1]) * f; fb[j + 2] = GC[i + 2] + (GC[c + 2] - GC[i + 2]) * f; } } }
/* the sea of cloud laps over the lowest rock */
var TDE = [0, 0, 0, 1, 0.6, 0.2, 0.3, 0, 0.5, 0.4, 0, 0.7];
function lap(k, S, B) { var x, y, z, j, c, cv = S.cvn, td = 0, i; if (cv < 0.2) return; for (i = 0; i < 12; i++) td += S.w[i] * TDE[i]; td *= 5.5 + 5.5 * Math.sin(k.t * 0.21 + 0.3); for (y = Math.max(42, 52 - Math.ceil(td)); y < H; y++) for (x = 0; x < W; x++) { z = (y - 60 + td + n2(x * 0.09 + S.dx * 9, y * 0.16 + k.t * 0.06) * 8) * 0.2 * cv + (cv - 0.75) * 0.5; if (z <= 0) continue; if (z > 0.9) z = 0.9; j = (y * W + x) * 3; fb[j] += (B[j] - fb[j]) * z; fb[j + 1] += (B[j + 1] - fb[j + 1]) * z; fb[j + 2] += (B[j + 2] - fb[j + 2]) * z; } }
var FNB = [];
function fnoise(k, m, y0) { var F = FNB[m], x, y, t = k.t, n = !F; if (n) F = FNB[m] = new Float32Array(CN); for (y = y0 + (n ? 0 : (k.fr9 + m & 1)); y < H; y += n ? 1 : 2) for (x = 0; x < W; x++) F[y * W + x] = n2(x * 0.045 - t * 0.09 + m * 5, y * 0.13 + t * 0.03 + m); return F; }
function fogs(k, q, wf, m) {
  var x, y, t = k.t, b, c, v, j, z, y0 = m === 1 ? 14 : m === 2 ? 20 : 30; if (wf < 0.02) return; var F = fnoise(k, m, y0); for (y = y0; y < H; y++) for (x = 0; x < W; x++) { b = F[y * W + x]; z = y + (b - 0.5) * 14; if (m === 1) v = 0.3 + clamp((z - 20) / 12, 0, 1) * 0.6; else if (m === 2) v = clamp((z - 36) / 13, 0, 1) * 0.8 + (0.08 + 0.36 * clamp(b * 2.2 - 0.3, 0, 1) * clamp((66 - x) / 34, 0, 1)); else v = clamp((z - 41) / 9, 0, 1) * 0.86; v *= wf; if (v > 0.95) v = 0.95; b = Math.min((b - 0.5) * 20, 254 - Math.max(q[0], q[1], q[2])); if (v < 0.02) continue; j = (y * W + x) * 3; fb[j] += (q[0] + b - fb[j]) * v; fb[j + 1] += (q[1] + b - fb[j + 1]) * v; fb[j + 2] += (q[2] + b - fb[j + 2]) * v; }
}
/* an edge of light on the side of the sun, moon or flash */
var LM = new Uint8Array(CN), LB = null, LE = 47;
function lit6(k, S, y0, fn) {
  var s = Math.max(k.k1, k.k2), f = S.lfl; if (s < 0.03 && f < 0.03) { fn(); return; } if (!LB) LB = new Float32Array(fb.length); LB.set(fb.subarray(y0 * W * 3, LE * W * 3), y0 * W * 3); fn(); lmask(y0);
  if (s > 0.03) ledge(y0, k.k1 >= k.k2 ? 121 : 38, C(k.k1 >= k.k2 ? k.gold : '#c8dcff'), (k.k1 >= k.k2 ? 0.66 : 0.36) * s * (1 - f)); if (f > 0.03) ledge(y0, 36, C('#fff0d8'), 0.85 * f);
}
function lmask(y0) { var i, j, n = LE * W; for (i = y0 * W, j = i * 3; i < n; i++, j += 3) LM[i] = Math.abs(fb[j] - LB[j]) + Math.abs(fb[j + 1] - LB[j + 1]) + Math.abs(fb[j + 2] - LB[j + 2]) > 36 ? 1 : 0; }
function ledge(y0, X0, q, r1) { var x, y, i, j, sg; for (y = y0; y < LE; y++) for (x = 1; x < W - 1; x++) { i = y * W + x; if (!LM[i]) continue; sg = x < X0 ? 1 : -1; if (LM[i + sg] || !LM[i - sg]) continue; j = i * 3; fb[j] += (q[0] - fb[j]) * r1; fb[j + 1] += (q[1] - fb[j + 1]) * r1; fb[j + 2] += (q[2] - fb[j + 2]) * r1; } }
function heavens(k, S, Q, lf, gq) {
  var w = S.w, x, y, q, v, i, bow = smooth01(S.bw, 0, 1) * clamp(1 - k.nW * 4, 0, 1), R = ramp24([Q[3], Q[4], Q[5], Q[6]]), D; for (y = 0; y < H; y++) row(y, y < HZ ? g3([Q[0], Q[1], Q[2]], Math.pow(y / HZ, 1.15)) : Q[2]);
  var clr = w[0] + w[1] + w[2] + w[7] * 0.7 + w[10] * 0.6; if (k.nW > 0.02) { k.storm = k.rain = k.snow = k.cloudy = false; wStars(k, 0, 28, 46, 23, clr * k.nW); }
  v = (k.k1 + w[4] * 0.5 * k.uW) * (1 - smooth01(S.w[10], 0, 0.5)); if (v > 0.02) { q = mix('#ffb060', Q[6], 0.3); halo(119, 31, 46, q, 0.42 * v); halo(119, 31, 18, q, 0.5 * v); v = k.uW * S.sunv; if (v > 0.03) disc(119, Math.round(30 + 12 * k.nW), 5, '#fff2c0', Math.min(1, v * 1.3)); }
  v = w[4] * k.dw; if (v > 0.02) { halo(40, 13, 24, '#fff4d0', 0.5 * v); disc(40, 13, 4, '#fffcee', 0.6 * v); }
  v = S.moov * k.nW * (1 - smooth01(S.w[10], 0, 0.5)); if (v > 0.02) { x = 39; y = Math.round(21 + 18 * (1 - k.nW)); halo(x, y, 32, '#8ca4e8', 0.5 * v); disc(x, y, 6, '#fbf4dc', v); rect(x - 3, y - 4, 3, 2, '#dcd8d0', v); rect(x - 4, y - 3, 2, 2, '#dcd8d0', v); rect(x + 2, y - 2, 2, 2, '#dcd8d0', v); }
  v = clamp(1.3 - w[4] * 1.9, 0, 1); if (v > 0.02 && !S.sfr.on) afar(k, S, Q, v); cshade(S, R, 0, HZ, lf * w[11] * 0.6, C(gq)); if (S.sfr.on) { STORMF.draw(S.sfr, fb, W, H, [k.dw, k.uW, k.nW], [Q[0], Q[1], Q[2]], null, null); if (v > 0.02) afar(k, S, Q, v); } paint(k, S, Q);
  /* light on the water: sparse bars by day, a path under the moon */
  v = k.k2; q = mix(Q[6], k.wt, 0.4); for (y = 34; y < 62; y += 2) for (i = 0; i < 4; i++) { x = Math.round((hsh(y * 3 + i) * 50 + k.t * (0.3 + y * 0.012)) % 54) - 2; if (x < 36 + (y - 33) * 1.4) hl(x, y, 2 + (y > 44 ? 2 : 0), q, (0.16 + 0.12 * Math.sin(k.t * 0.7 + i * 2 + y)) * (1 - w[4]) * (0.4 + clr * 0.6)); } if (v > 0.03) for (y = 34; y < H; y++) { i = 2 + (y - 33) * 0.34; for (x = Math.round(39 - i); x <= 39 + i; x++) if (Math.sin(x * 0.7 + y * 2.3 + k.t * 1.1) + Math.sin(y * 1.7 - k.t * 0.8) > -0.2) px(x, y, '#dce8ff', 0.62 * v * (1 - Math.abs(x - 39) / (i + 1) * 0.6)); }
  if (k.k1 > 0.03) for (y = 34; y < H; y++) for (x = 100; x < W; x++) if (TM[y * W + x] === 5) px(x, y, k.gold, 0.16 * k.k1);
  /* villages far below light up */
  if (k.dw < 0.9) [[96, 38], [99, 39], [121, 41], [124, 42], [117, 46], [122, 52], [114, 57]].forEach(function (p, n) { hl(p[0], p[1], n > 3 ? 2 : 1, '#ffd070', (1 - k.dw) * 0.9); });
  D = lf * w[11] * 0.6 + S.sfr.flash * 0.9; x = S.lx; y = S.ly; S.lx = S.sfr.flash > 0.01 ? S.sfr.fx : 24 + (S.li * 37) % 84; S.ly = 52; cshade(S, R, HZ, H, D, C(gq)); S.lx = x; S.ly = y;
  if (bow > 0.02) { var RQ = ['#ff6464', '#ffac48', '#fff080', '#68e8a0', '#58b4ff', '#b088f4'].map(C); for (y = 0; y < H; y++) for (x = 4; x < W; x++) { var rd = Math.sqrt((x - 74) * (x - 74) + (y - 56) * (y - 56)); if (rd < 52 && rd >= 45) px(x, y, RQ[Math.min(5, (52 - rd) / 7 * 6 | 0)], 0.5 * bow * Math.min(1, (52 - rd) * 1.2, (rd - 44.4) * 1.2) * (y > 44 ? clamp((60 - y) / 16, 0, 1) : 1)); } }
}
/* every state and every set of figures is built with the same fields, decimals from the start: the drawing loops then never have to be compiled again */
function state0() { return { B: null, I: null, am: 0.5, far: 0.5, bnk: 0.5, orb: 0.5, slt: 0.5, slk: 0, sln: 0, bB: 0.5, bBf: 0.5, bBg: 0.5, bBp: 0.5, bL: 0.5, bLf: 0.5, bLg: 0.5, bLp: 0.5, bM: 0.5, bMf: 0.5, bMg: 0.5, bMp: 0.5, bT: 0.5, bTf: 0.5, bTg: 0.5, bTp: 0.5, bt: 0.5, bw: 0.5, c: null, ca: 0.5, cov: 0.5, ct: 0.5, cvn: 0.5, cy: 0.5, cy2: 0.5, den: 0.5, dock: false, door: 0.5, dp: null, drip: 0.5, dto: 0.5, dw: '', dx: 0.5, el: 0.5, fA: null, fB: null, fN: null, flw: 0.5, fr: 0.5, fw: 0.5, hold: 0.5, ic: 0.5, icp: 0.5, kb: null, lfl: 0.5, li: 0, lit: false, ln: 0.5, lnx: 0.5, look: 0.5, lp: 0.5, lt: 0.5, lv: null, lx: 0.5, ly: 0.5, moov: 0.5, need: false, on: 0, px: 0.5, sag: 0.5, sfr: null, sail: 0.5, sb: null, shp: 0.5, smk: 0.5, sp: null, st2: 0.5, sunv: 0.5, sw9: 0.5, td: 0, tie: 0.5, up: 0.5, v: null, w: null, wet: 0.5, win: 0.5, wn: 0.5, wp: 0.5 }; }
function put(o, q) { for (var n in q) o[n] = q[n]; return o; }
function figures(k) { k.fl = 0.5; k.fr9 = 0.5; k.gu = 0.5; k.k1 = 0.5; k.k2 = 0.5; k.kbs = 0.5; k.kd = 0.5; k.kf = 0.5; k.nW = 0.5; k.uW = 0.5; k.sh = 0.5; k.wl = 0.5; k.b1 = 0.5; k.b2 = 0.5; k.lx = 0.5; k.ly = 0.5; k.A1 = null; k.A2 = null; k.RK = null; k.Qq = null; k.gold = null; k.sc = null; k.wt = null; k.tc = null; k.Q = null; }
var SUN9 = [1, 0.9, 1, 0.2, 0, 0, 0, 1, 0.05, 0.6, 0.85, 0.35], MOO9 = [1, 0.9, 1, 0.12, 0.15, 0, 0, 0.9, 0, 0.5, 0.15, 0], SUNV = [1, 0.95, 1, 0, 0.35, 0, 0, 1, 0, 0, 0.9, 0], MOOV = [1, 0.95, 1, 0, 0.6, 0, 0, 0.85, 0, 0, 0, 0], SHD = [1, 0.8, 1, 0, 0, 0, 0, 0.8, 0, 0, 0.5, 0];
var FWS = [0, 0, 0, 0, 0, 0.4, 1, 0.05, 0.3, 0, 0, 0.62], FLW = [0.5, 0.5, 0.5, 0.45, 0.4, 0.8, 1.5, 0.55, 0.42, 0.28, 0.42, 1.1], WIN = [0.1, 0.16, 0.9, 0.1, 0, 0.12, 0.06, 0.24, 0.16, 0.05, 0.05, 1.35], DEN = [1, 1, 1, 0.95, 1, 1, 1, 1, 0.86, 0.72, 1, 0.8], COV = [0, 0, 0, 0, 0, 0, 0, 0.2, 0.42, 1, 0, 0], ICE = [0, 0, 0, 0, 0, 0, 0, 0, 0.55, 1, 0, 0];
function clock(k, S, on, fresh) {
  var t = k.t, i, v, td;
  var e = 1 - Math.exp(-k.dt * 0.5), w = S.w; for (i = 0; i < 12; i++) { S.v[i] += ((i === on ? 1 : 0) - S.v[i]) * e; w[i] += (S.v[i] - w[i]) * e; }
  S.el += (k.el - S.el) * (1 - Math.exp(-k.dt * 0.35)); k.el = S.el; td = k.el > (S.td === 0 ? 0.32 : 0.4) ? 0 : k.el > (S.td === 2 ? -0.08 : -0.16) ? 1 : 2; if (td !== S.td) { S.td = td; S.ca = 0; }
  k.dw = clamp((k.el - 0.12) / 0.5, 0, 1); if (k.dw > 0.996) k.dw = 1; if (k.dw < 0.004) k.dw = 0; k.nW = k.dw > 0 ? 0 : 1 - clamp((k.el + 0.4) / 0.5, 0, 1); if (k.nW > 0.996) k.nW = 1; k.uW = 1 - k.dw - k.nW;
  k.lx = -0.7 * k.dw + 0.85 * k.uW - 0.85 * k.nW; k.ly = -0.72 * k.dw + 0.36 * k.uW - 0.35 * k.nW; S.up += k.dt * (0.03 + w[2] * 0.05 + w[11] * 0.06); S.dx += k.dt * (0.006 + S.wn * 0.03);
  function go(n, to, r, d) { if (S.ct > (d || 0)) S[n] += clamp(to - S[n], -r * k.dt, r * k.dt); }
  S.dto = DEN[on]; go('cov', COV[on], 0.075, on > 6 && on < 10 ? 5 : 2.5); go('fw', FWS[on], 0.09, FWS[on] > 0.2 ? 4.5 : 3); go('flw', FLW[on], 0.12, 3.5); go('den', DEN[on], 0.03, 3); go('wn', WIN[on], 0.16); go('sw9', WIN[on] * 1.7 + 0.12, 0.3); go('ic', ICE[on], 0.075, 5); S.icp = S.ic; S.drip = S.ic > ICE[on] + 0.05 || on === 8 ? 1 : 0;
  v = 0.72 + 0.4 * Math.sin(t * 0.55) + 0.16 * Math.sin(t * 1.27 + 1); k.gu = S.wn * v; S.wp += k.dt * (0.55 + S.wn * 1.5); S.am = 0.18 * Math.min(1, S.wn * 6) + S.wn * 1.6 * v; S.ln = S.wn * S.wn * 2.6 * (0.7 + 0.4 * v); S.sag = 1.6 * S.cov * S.cov;
  S.far += k.dt * (1 + S.wn * 1.6); S.bnk += k.dt * (3.4 + S.wn * 7); S.orb += k.dt * (0.1 + S.wn * 0.09);
  /* the islands ride slowly up and down */
  v = 1.15 + 0.45 * Math.min(1, S.wn); ride(S, 'bM', Math.sin(t * 0.4 + 0.7) * v, k.dt, fresh); ride(S, 'bL', Math.sin(t * 0.33 + 2.6) * v * 1.25, k.dt, fresh); ride(S, 'bT', Math.sin(t * 0.27 + 4) * 1.6, k.dt, fresh);
}
var FURL = [0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 1, 1];
function boatstep(k, S, on, fresh) {
  /* the boat rides at her rope: slack and easy, or tugging hard when it blows */
  var t = k.t, B = S.B, g = Math.max(0, Math.sin(t * 0.9)) * Math.max(0, Math.sin(t * 0.37 + 1)); B.x = 118.6 + 1.1 * Math.sin(t * 0.31) + S.wn * (Math.sin(S.wp * 1.3) * 1.5 - 0.8) + g * 1.2; ride(S, 'bB', Math.sin(t * 0.72) * (1.1 + S.wn * 0.9), k.dt, fresh); B.y = S.bB; S.tie = 1; g = FURL[on] ? 0 : 1; if (fresh) S.sail = g; else if (S.ct > (g ? 4 : 1.5)) S.sail = clamp(S.sail + clamp(g - S.sail, -k.dt * 0.13, k.dt * 0.11), 0, 1);
  var td = S.td, lit = td > 0 || on === 11, need = td > 0 || on === 5 || on === 6 || on === 11 || on === 8; if (fresh) { S.win = need ? 1 : 0; S.lp = lit ? 1 : 0; B.l = td > 0 ? 1 : 0; }
  S.lp = clamp(S.lp + k.dt * (lit ? (S.ca > 5 ? 0.6 : 0) : -0.4), 0, 1); S.win = clamp(S.win + k.dt * (need ? (S.ca > 2 ? 0.5 : 0) : -0.4), 0, 1); B.l = clamp(B.l + k.dt * (td > 0 ? (S.ca > 4 ? 0.5 : 0) : -0.5), 0, 1); S.px += k.dt * 5; if (S.px > 118) S.px -= 104;
}
function hues(k, S, w) {
  var i, v;
  /* colours of the hour */
  var Q = k.Qq = tints(k, w);
  k.k1 = k.k2 = S.sunv = S.moov = k.sh = S.cvn = 0; for (i = 0; i < 12; i++) { k.k1 += w[i] * SUN9[i] * k.uW; k.k2 += w[i] * MOO9[i] * k.nW; S.sunv += w[i] * SUNV[i]; S.moov += w[i] * MOOV[i]; k.sh += w[i] * SHD[i] * 0.5 * k.dw; S.cvn += w[i] * DCV[i]; }
  k.gold = mix('#ffd070', Q[6], 0.35); k.A1 = mix(mix(Q[12], Q[3], 0.4), '#1c2038', 0.12); k.A2 = mix(mix(Q[11], Q[5], 0.4), '#4c64b0', 0.35); k.b1 = 1.04; k.b2 = 0.84 + 0.1 * w[9] + 0.16 * w[10] + 0.1 * w[11]; k.wl = 0; k.tc = {}; k.wt = T3(k, '#ffffff', '#fff0e4', '#d4e2ff'); k.sc = mix(T3(k, '#ffffff', '#ffe8e0', '#d4e4ff'), w[9] > 0.01 ? Q[13] : Q[5], 0.2); k.Q = [];
  k.RK = ramp24([mix(Q[12], '#182048', 0.28), Q[12], mix(Q[12], Q[11], 0.6), Q[11], Q[10], mix(Q[10], k.wt, 0.3)]); v = 0.62 + 0.38 * clamp(w[0] + w[1] + w[2] + w[7] + w[10] + w[9] * 0.5, 0, 1); k.kf = v * (-0.3 * k.dw + (0.32 * Math.min(1, k.k1 * 1.3) - 0.1 * (k.uW - k.k1)) - 0.3 * k.nW); k.kd = -0.2 * k.dw + 0.14 * k.k1 - 0.14 * k.nW; k.kbs = 0.6 * k.dw + 0.5 * k.uW + 0.6 * k.nW;
  return Q;
}
/* where and when the cloud lights up: a fixed round of places */
var FP = [[37, 10, 5.4], [44, 17, 7], [31, 18, 6], [22, 5, 7.6], [40, 20, 5.2], [33, 11, 6.6], [45, 9, 5.8]], FS = [[14, 9], [46, 6], [30, 13], [88, 8], [22, 5], [60, 7], [108, 6]];
function flash(k, S, on) {
  var w = S.w, p; S.lnx -= k.dt; if (S.lnx < 0 && (on === 11 && w[11] > 0.8)) { S.li++; p = FP[S.li % 7]; S.lt = 1; S.lnx = p[2]; if (on === 11) p = FS[S.li % 7]; S.lx = p[0]; S.ly = p[1]; } S.lt = Math.max(0, S.lt - k.dt * 0.62);
  var lf = Math.pow(Math.sin(S.lt * PI), 2) * (0.74 + 0.26 * Math.sin(S.lt * 12 + S.li)) * (w[11] * 0.6);
  var sf = S.sfr || (S.sfr = STORMF.make({ id: 'floatingislands', x0: 0, x1: 128, y1: HZ, top: 1, base: 25, ground: HZ, size: 'wide', free: [4, 52], light: 1, from: -1 })); STORMF.step(sf, w[10], k.t); if (sf.flash > lf) lf = sf.flash; S.lfl = lf * 0.95;
  if (on === 5 || on === 6) { S.wet = Math.min(10, S.wet + k.dt); S.bt = -1; } else if (on > 1 || k.nW > 0.05) { S.wet = 0; S.bt = -1; } else { if (S.wet >= 9) { S.bt = 0; S.hold = 65 + Math.random() * 20; } S.wet = 0; } if (S.bt >= 0) { S.bt += k.dt; if (S.bt > S.hold + 9) S.bt = -1; } S.bw = clamp(S.bw + k.dt * (S.bt > 4 ? 0.17 : on < 2 ? -0.1 : -0.35), 0, 1);
  return lf;
}
function lowland(k, S, Q) {
  var i, q, v;
  isled(k, S, Q, IT, S.bT, 0.34); q = nq(k, '#fff0dc'); v = 0.24; var b = S.bT - 22, sn = S.cov > 0.4, rf = mix(nq(k, '#f0644c'), Q[2], v), wt = mix(k.wt, Q[2], 0.15);
  for (i = 0; i < 12 + 6 * S.fw; i++) spot(30 - S.wn * i * i * 0.05, 29 + S.bT + i, wt, (0.95 - i * 0.07 * (1 - 0.4 * S.fw)) * (0.8 + 0.2 * Math.sin(i * 1.3 - k.t * 6)) * (S.ic > 0.8 && i > 11 ? 0 : 1));
  rect(33, 45 + b, 5, 4, mix(q, Q[2], v)); hl(32, 45 + b, 7, sn ? k.sc : rf); hl(33, 44 + b, 5, sn ? k.sc : rf); hl(34, 43 + b, 3, sn ? k.sc : rf); rect(34, 46 + b, 2, 2, k.dw < 0.9 ? mix('#ffd070', Q[2], 0.1 + 0.8 * k.dw) : mix(Q[9], Q[12], 0.5)); if (k.dw < 0.9) gl9(k, 35, 47 + b, 6, '#ffa850', 0.25 * (1 - k.dw));
  for (i = 0; i < 8; i++) { v = i >> 1; hl(41 - (v >> 0) * 0.6, 40 + i + b, 1 + (v * 1.2 | 0), sn && i < 5 ? k.sc : mix(i & 1 ? Q[14] : Q[15], Q[2], 0.24));
  }
}
function near(k, S, Q) {
  lit6(k, S, 6, function () { arch(k, S, Q); house(k, S, Q); jetty(k, S, Q); garden(k, S, Q, S.bM); boat(k, S, Q); });
}
W3.add({ id: 'floatingislands', name: 'Floating Islands', how: 'Rock islands hang at many depths in an ocean of air, rising and sinking; stones circle the great root, far islands slide behind the cloud. Clear: the fall pours into the blue. Partly: a cloud bank swallows the roots and passes. Windy: the bridge swings, the fall blows sideways, the boat tugs. Cloudy: the sea of cloud rises and sinks. Fog: a great unknown island slides by. Rain swells the falls, a downpour pours off every rim, hail bounces and rolls over the edge, sleet hangs ice that snaps, frost turns the falls to icicle curtains and snow slides into the depth. Lightning lights a far cloud and the cloud sea below. By night crystals glow in the rock',
  ev: [
    { id: 'cranes', mean: 520, dur: 17, night: true, ok: function (q) { return !q.storm; }, start: function (e) { e.b = []; for (var i = 0; i < 6; i++) e.b.push([i * 5 + rR(-1, 1), (i % 2 ? 1 : -1) * Math.ceil(i / 2) * 1.6 + rR(-0.5, 0.5), rR(0, 6)]); }, draw: function (e, q) { e.b.forEach(function (b) { var x = Math.round(-6 + e.p * 170 - b[0]), y = Math.round(9 + b[1] - Math.sin(e.p * 3) * 3), s = Math.sin(e.tt * 5 + b[2]), c = q.night ? '#c4d0f8' : q.dusk ? '#5c4470' : '#4c5c90', d = s > 0.3 ? -1 : s < -0.3 ? 1 : 0; if (y < 0) return; er(x - 2, y, 6, 1, c); er(x - 1, y + (d < 0 ? -2 : d), 1, d < 0 ? 2 : 1, c); er(x, y + (d < 0 ? -1 : d), 1, 1, c); ep(x - 3, y, c, 0.6); }); } }
  ],
  draw: function (c, o) {
  var k = wk(c, o), t = k.t, S = c.st.fi9, x, i, j, n, q, v, on = o.page && IX[o.page] !== undefined ? IX[o.page] : k.storm ? 11 : k.snow ? 9 : k.rain ? 5 : k.cloudy ? 3 : o.wind >= 20 ? 2 : 0, td, fresh = !S; figures(k); k.fl = 0; country(); plant(); isles();
  if (!S) { S = c.st.fi9 = put(state0(), { on: on, w: new Float64Array(12), v: new Float64Array(12), ct: 99, ca: 99, up: 0, dx: 3, el: k.el, cov: COV[on], fw: FWS[on], flw: FLW[on], den: DEN[on], wn: WIN[on], ic: ICE[on], icp: ICE[on], I: new Float64Array(6), c: {}, wp: 0, sag: 0, wet: 0, bt: -1, bw: 0, hold: 75, lv: [], lt: 0, lnx: 3, li: 0, lx: 37, ly: 10, win: 0, lp: 0, smk: 1, px: 58, door: 0, look: 0, far: 0, bnk: 95, orb: 0.6, slt: 0, slk: 0, sln: 0, am: 0, ln: 0, lfl: 0, sw9: WIN[on], bM: 0, bL: 0, bT: 0, B: put({ a: 0.5, dx0: 0.5, l: 0.5, ph: 0.5, x: 0.5, y: 0.5 }, { x: 119, y: 0, ph: 1.2, a: 0, l: 0, dx0: 119 }), tie: 1, st2: 0, dock: true, sail: 0, fr: 0, dp: null, bBf: 0, cy: 0, cy2: 0, gu: 0, am: 0, bM: 0, bL: 0, bT: 0, bB: 0 }); for (i = 0; i < 12; i++) S.w[i] = S.v[i] = i === on ? 1 : 0; S.td = k.el > 0.36 ? 0 : k.el > -0.12 ? 1 : 2; }
  if (S.on !== on) { S.on = on; S.ct = 0; S.ca = 0; } S.ct += k.dt; S.ca += k.dt;
  clock(k, S, on, fresh); boatstep(k, S, on, fresh); var w = S.w, Q = hues(k, S, w);
  S.fr = (S.fr || 0) + 1; k.fr9 = S.fr; if (fresh || S.fr & 1) cfield(S, k);
  var lf = flash(k, S, on), gq = mix('#fff4cc', '#ffe8f0', k.nW);
  if (fresh) S.kb = new Float32Array(CN * 3); if (fresh || !(S.fr & 1)) { heavens(k, S, Q, lf, gq); S.kb.set(fb); } else fb.set(S.kb);
  var fq = mix(Q[2], '#ffffff', 0.08 * k.dw), fg = w[4];
  /* the small island far down, then the ship and the mist behind the islands */
  lowland(k, S, Q);
  if (fg > 0.02) { fogs(k, fq, fg, 1); stranger(k, S, Q); }
  ring(k, S, Q, false);
  isled(k, S, Q, IL, S.bL, 0); gems(k, S, Q, 1); hang(k, S, Q, 1); icicles(k, S, Q, IL, S.bL, 7, 62); 
  bridge(k, S, Q); isled(k, S, Q, IM, S.bM, 0); gems(k, S, Q, 0); hang(k, S, Q, 0); icicles(k, S, Q, IM, S.bM, 3, 60); pond(k, S, Q, S.bM); puddles(k, S, Q, S.bM); falls(k, S, Q); ring(k, S, Q, true);
  smoke(k, S, Q); if (k.dw > 0.1) for (i = 0; i < 16; i++) hl(74 + (i >> 1), 37 + S.bM + (i >> 2), 5 - (i >> 3), Q[15], 0.10 * k.sh * 2); crown(k, S, Q, S.bM);
  near(k, S, Q); slides(k, S, fresh);
  /* pools of light: everything on the islands takes the shade of the clouds */
  v = w[1] * (1 - 0.45 * k.nW); if (v > 0.03) pools(k, S, Q, v);
  glide(S); lap(k, S, S.kb); bank(k, S, Q); if (fg > 0.02) { fogs(k, fq, fg, 2); }
  q = k.Q; k.Q = null; q.forEach(function (z) { halo(z[0], z[1], z[2], z[3], z[4]); });
  leaves(k, S); fall(k, S);
} });