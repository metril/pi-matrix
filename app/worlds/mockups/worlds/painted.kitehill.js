/* Kite Hill: a festival ground on a grassy hill above a wide bay, before anyone has come. Big kites of cloth fly by themselves, each held by a stake,
   the middle one by an old wooden winch; an open shed keeps them when the weather turns.
   The wind always comes from the right and blows out over the water: kites, grass, waves and rain all go left. */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
function sp(s) { return s.split(' ').map(C); }
/* sky top, middle, horizon | cloud deep, shade, light, crest | far hills, fields, woods, river | grass light, middle, shade */
var PD = [
  '#2468d8 #5cacf4 #d8f2fc #7ca0dc #b4ccf0 #f0f6ff #ffffff #8cb8e0 #b0e094 #58ac8c #94dcfc #ccf46c #74d060 #2ca07c',
  '#4078c8 #8cbce8 #fcf0dc #7c88c4 #aeb8e0 #f6eef0 #fffcf4 #9cb0d4 #ccdc98 #70a894 #b4d8f0 #e0ee7c #8cc868 #409488',
  '#0c8cc8 #4cc8dc #e0fcec #80c8dc #b8e8ec #f0fffc #ffffff #80c0cc #b8ec90 #50b89c #a0f0f4 #ecfc74 #88e05c #20ac84',
  '#9cacc4 #bccad6 #ece8e0 #8898b4 #a4b4c8 #c8d4de #e6eaec #a4b4c6 #bccaa4 #88a8a0 #d0dee6 #bcd488 #84b278 #508e84',
  '#c8d6e0 #dee8ea #f8f4ec #c0ced8 #d2dee2 #e8eeea #faf8f0 #c4d0d8 #c8d8c0 #a8c0bc #dce6e8 #c4d6a4 #9cc09c #7aa89c',
  '#5c7ca4 #88a0bc #c0d2da #58749a #6c88a8 #88a0ba #a8bccc #7c9cb2 #90b898 #5c948c #b0ccdc #a0d078 #5caa76 #34827a',
  '#64649a #8484ae #b4b2c8 #5c5a90 #7070a2 #8a8ab4 #a8a8c6 #787ca4 #84a29c #5c7490 #c0c2da #88b488 #528e84 #40687e',
  '#1c60c8 #68acec #ecf8ff #6884c4 #9cb8e4 #e8f2ff #ffffff #90b4d8 #a4d8a4 #64a8a0 #a8dcf8 #bcea8c #74c684 #3c988c',
  '#8c9098 #a8acb0 #d8d2c4 #787f8c #8e969e #aab2b6 #cccec8 #98a0a6 #b0b8a4 #889690 #bcc8cc #b4c49c #8aa690 #648684',
  '#7c98d4 #a4b8e4 #ccd6ee #8496c8 #a4b2dc #c0cdec #dce6f8 #b0c0e4 #b0ccb4 #90a8c4 #a8c8ec #b0d0a0 #80b098 #64949c',
  '#3c78ac #8cc0d0 #fcecb8 #6c6c9c #9a94bc #d8c8d4 #fff4e0 #8ca6ba #ccd488 #7ca08c #d4e8e4 #e0e46c #94c064 #489084',
  '#58648a #788698 #ecd08c #525a80 #667090 #7e8aa6 #a6aebc #6c8090 #a0ac7c #5c7e80 #c8ccb0 #98b870 #5a906e #3a6c76'
].map(sp);
var PU = [
  '#28509c #8c98b8 #ffd888 #8c6c94 #d08c88 #ffc07c #ffeca8 #a48ca0 #dcb470 #7c8878 #ffe8a0 #fcdc60 #a4b454 #487c7c',
  '#5c58a8 #c084b4 #ffb498 #74609c #b87ca8 #f8a49c #ffd8b0 #9880b0 #d09c94 #806c90 #ffc8b0 #ecbc74 #9c986c #586090',
  '#14607c #50a4a0 #fcd46c #50808c #a49c8c #fcb464 #ffe890 #749c98 #c8bc60 #5c8874 #fcec94 #f8e458 #8cbc58 #288074',
  '#646c8c #98949c #f4c890 #585c7c #787488 #ac989c #e4c0a4 #8c8494 #b09c78 #686f7c #f0cca0 #ccbc6c #7c9468 #44647c',
  '#a894a8 #d0b0a8 #fcdcb0 #b09ca8 #c8aca8 #e4c4ac #f8dcb8 #bca4ac #d4b89c #ac9c9c #ecccac #d0bc80 #a0a888 #7c8c90',
  '#2c4874 #587090 #d8b49c #2c446a #466084 #6e8098 #b4a4a4 #5c7088 #849070 #44646f #e0c4a8 #98b06c #488068 #245468',
  '#483c6c #685888 #a88494 #403864 #544c7c #70608c #907494 #645c80 #787080 #484c6c #b898a4 #748878 #446870 #304868',
  '#1c44a0 #6c90c8 #fce8b0 #6470a8 #a498b8 #fcc8a0 #fff0cc #8c94b4 #c8bc8c #6c888c #fce8c0 #f0dc84 #90b074 #407888',
  '#686870 #8c8484 #d0b090 #585c68 #70707c #8c8488 #b8a494 #80787c #a89c84 #6c7074 #ccb4a0 #b0a880 #7c8c78 #546874',
  '#5468b4 #a090c4 #fcc4b8 #6c70b0 #9c88b8 #dca8b8 #fcd4c4 #a098c4 #c0a8a4 #7c88b0 #e8b8c4 #c8b890 #889488 #60789c',
  '#1c5068 #50848c #f8bc7c #2c4060 #545878 #a07488 #fcb484 #547078 #b49868 #4c6c6c #f8cc94 #d8bc60 #749860 #2c686c',
  '#343850 #585468 #e8905c #30344c #42465e #5e5e74 #a07878 #505464 #90745c #445058 #dc9868 #948c58 #4c6454 #2c4454'
].map(sp);
var PN = [
  '#101c50 #24407c #6484b4 #2c3c70 #445c94 #7490c4 #b4ccf0 #3c5888 #50809c #2c5070 #b0d0f4 #88bcc0 #408498 #205074',
  '#1c1c58 #3c3c84 #8080b8 #34346c #54549c #8c8ccc #ccccf8 #4c5090 #6080a4 #3c4c7c #bcc4f4 #8cb0c4 #50749c #2c4878',
  '#083448 #146074 #5cacb0 #1c4c60 #347484 #6cacb8 #b4e4e8 #2c6c80 #4c9494 #285c6c #a4e4e4 #90d4b8 #409490 #185c70',
  '#2c3856 #4c5c78 #94a4b8 #28344e #3e4e6c #607090 #90a0b8 #485c78 #688898 #384c66 #a4b8cc #84aca4 #487484 #244862',
  '#2c3c58 #44587a #a4b8c8 #34445e #48607c #7088a0 #b4c8d8 #4c6480 #5c7c90 #3c5470 #a4b8c8 #7ca4a0 #487888 #2c5470',
  '#1c2c4c #304868 #6c88a4 #1c2c48 #2c405c #445c7c #6c84a0 #344c68 #487088 #284460 #80a0b8 #649898 #386c7c #1c4860',
  '#24204c #3c386c #7470a0 #201c44 #302c5c #484478 #706ca0 #38386c #50648c #2c3864 #888cbc #5c849c #385878 #20345c',
  '#0c2064 #2c549c #84b0dc #2c4480 #4c6cac #94b4e4 #e0f0ff #3c609c #548cac #305c88 #b4dcfc #90c4d0 #488cac #245884',
  '#343840 #50545c #8c9094 #2c3038 #40444c #5c6068 #888c90 #4c5058 #6c7c80 #444c54 #949ca4 #809c98 #546c74 #345058',
  '#283468 #4c5c98 #9cacd8 #343f74 #5060a0 #8090c8 #b8c8f0 #5c70ac #6c8cb0 #4c6494 #7c98cc #78a0b0 #507898 #34547c',
  '#101840 #20446c #6498a0 #14203c #28385c #486088 #90a8cc #28485c #407478 #204854 #7cb4b8 #74b0a0 #347874 #184c58',
  '#181c2a #303844 #707c74 #181c2a #262e3e #3c4654 #646f78 #303c40 #405854 #243438 #7c9084 #587c70 #305450 #1c3840'
].map(sp);
var CN = W * H, HZ = 36, CW = 192, CH = 38;
var NV = (function () { var a = new Float32Array(4096), i; for (i = 0; i < 4096; i++) a[i] = hsh(i * 3.91 + 77); return a; })();
/* smooth noise that repeats every p cells across */
function pn(x, y, p) { var i = Math.floor(x), j = Math.floor(y), f = x - i, g = y - j, a, b; f = f * f * (3 - 2 * f); g = g * g * (3 - 2 * g); i = ((i % p) + p) % p; a = (i + 1) % p; b = ((j + 1) & 63) << 6; j = (j & 63) << 6; var u = NV[j + i], v = NV[b + i]; u += (NV[j + a] - u) * f; v += (NV[b + a] - v) * f; return u + (v - u) * g; }
function n2(x, y) { return pn(x, y, 64); }
function fbm(x, y, p) { return pn(x, y, p) * 0.56 + pn(x * 2 + 7, y * 2 + 3, p * 2) * 0.29 + pn(x * 4 + 3, y * 4 + 9, p * 4 > 64 ? 64 : p * 4) * 0.15; }

/* ---------- the place, worked out once ---------- */
/* what the ground is: 0 sky, 1 far land, 3 water, 5 sand, 4 grass */
var HX = new Float32Array(W + 2), GT = null, GA, GB, GD, GN, GC9, GP, GS, GU, SH9 = 39;
function hill(x) { var u; if (x >= 94) return 45.6 - 0.5 * Math.sin((x - 94) * 0.11); u = (94 - x) / 60; return 45.6 + Math.pow(u, 1.42) * 13; }
function pathx(d) { return 101 - d * 1.25 + Math.sin(d * 0.34) * 3; }
function streak(x, r) { var q = Math.floor(r); return clamp(0.4 + (r - q) * 0.5 + (pn(x * 0.075 + q * 5.3, q * 3.7 + 0.5, 64) - 0.5) * 1.5, 0, 1); }
function cape(x) { /* a long green headland on the left, a low far one on the right */
  if (x < 37) return SH9 - 0.4 - 4.6 * Math.pow(clamp((37 - x) / 30, 0, 1), 0.7) - (x > 8 && x < 24 ? 0.8 * Math.sin((x - 8) / 16 * PI) : 0); if (x > 84) return SH9 - 0.3 - 2.2 * Math.sin(clamp((x - 84) / 60, 0, 1) * PI); return 99; }
function place() {
  if (GT) return; var x, y, i, u, v, d, c; GT = new Uint8Array(CN); GA = new Float32Array(CN); GB = new Float32Array(CN); GD = new Float32Array(CN); GN = new Float32Array(CN); GC9 = new Float32Array(CN); GP = new Float32Array(CN); GS = new Float32Array(CN); GU = new Float32Array(CN);
  for (x = 0; x < W + 2; x++) HX[x] = hill(x);
  for (y = 30; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; d = y - Math.round(HX[x]); c = cape(x); GC9[i] = clamp(0.5 + (pn(x * 0.075, y * 0.17 + 3, 64) * 0.75 + pn(x * 0.19 + 5, y * 0.36, 64) * 0.25 - 0.5) * 1.35, 0, 1);
    if (d >= 0) { GT[i] = 4; u = clamp(d / 18, 0, 1); v = n2(x * 0.055 + y * 0.03, y * 0.09 + 4) - 0.5; var fold = Math.sin((x - 60) * 0.052 + d * 0.12 + v * 2);
      GA[i] = 0.98 - u * 0.5 + v * 0.24 + fold * 0.12; GB[i] = clamp(1.12 - clamp((x - 48) / 74, 0, 1) * 0.5 - u * 0.5, 0, 1.1) + v * 0.2 + fold * 0.14; GN[i] = 0.92 - u * 0.56 + v * 0.26 + fold * 0.1;
      GP[i] = d > 2 ? clamp(1.35 - Math.abs(x - pathx(d)) / (1.1 + d * 0.07), 0, 1) : 0; GD[i] = d; GS[i] = streak(x, (d + (x - 60) * 0.03) / 3.1 + 40); }
    else if (d >= -3 && x < 58 && y > SH9 + 6) { GT[i] = 5; GD[i] = d; }
    else if (y >= SH9) { GT[i] = 3; GA[i] = Math.pow((y - SH9) / 22, 0.75); GD[i] = -d; }
    else if (y >= c) { GT[i] = 1; GA[i] = clamp((y - c) / 4, 0, 1); } }
}
/* ---------- clouds: one map per weather, thick and thin as signed numbers, with its own light for each hour ---------- */
var CM = [];
function cmap() { return { d: new Float32Array(CW * CH).fill(-1), v: [new Float32Array(CW * CH), new Float32Array(CW * CH), new Float32Array(CW * CH)] }; }
var LD = [[-0.52, -0.66, 0.54], [-0.86, 0.22, 0.46], [-0.6, -0.6, 0.53]];
/* a standing cloud: overlapping swellings of uneven size, edges torn by noise, flat underneath */
function heap9(m, E, base, sd, wr, soft9, wv) {
  var w = CW, n = CW * CH, z = new Float32Array(n), e = new Float32Array(n), x, y, i, j, k9, p, u, v, r, a, b, q;
  for (y = 0; y < CH; y++) for (x = 0; x < w; x++) { a = x + (fbm(x * 0.17 + sd, y * 0.19 + sd, 64) - 0.5) * wr + (n2(x * 0.42 + sd, y * 0.46) - 0.5) * wr * 0.42; b = y + (fbm(x * 0.15 + 9 + sd, y * 0.2 + 5, 64) - 0.5) * wr * 0.8; i = y * w + x; e[i] = -1;
    for (j = 0; j < E.length; j++) { p = E[j]; u = a - p[0]; if (u > w / 2) u -= w; if (u < -w / 2) u += w; u /= p[2]; v = (b - p[1]) / p[3]; r = u * u + v * v; if (r < 1) { q = Math.sqrt(1 - r) * Math.min(p[2], p[3]); if (q + (p[4] || 0) > z[i]) z[i] = q + (p[4] || 0); } r = (1 - Math.sqrt(r)) * Math.min(p[2], p[3]) * soft9; if (r > e[i]) e[i] = r; }
    q = (base - y + (n2(x * 0.12 + sd, 3) - 0.5) * 1.6) * 0.9; if (q < e[i]) e[i] = q; }
  for (k9 = 0; k9 < 2; k9++) { var z2 = new Float32Array(n); for (y = 0; y < CH; y++) for (x = 0; x < w; x++) { i = y * w + x; z2[i] = (z[i] * 2 + z[y * w + (x + 1) % w] + z[y * w + (x + w - 1) % w] + z[Math.min(CH - 1, y + 1) * w + x] + z[Math.max(0, y - 1) * w + x]) / 6; } z = z2; }
  for (y = 0; y < CH; y++) for (x = 0; x < w; x++) { i = y * w + x; if (e[i] <= m.d[i]) continue; m.d[i] = Math.min(1, e[i]); u = z[y * w + (x + w - 1) % w] - z[y * w + (x + 1) % w]; v = z[Math.max(0, y - 1) * w + x] - z[Math.min(CH - 1, y + 1) * w + x]; q = Math.sqrt(u * u + v * v + 1.7); u /= q; v /= q; a = 1.3 / q;
    for (j = 0; j < 3; j++) { r = LD[j]; b = 0.36 + 0.62 * (u * r[0] + v * r[1] + a * r[2] * 0.7) + (fbm(x * 0.09 + sd, y * 0.12, 64) - 0.5) * 0.16; if (j !== 1) b -= 0.42 * smooth01(y, base - (wv || 7), base); else b -= 0.1 * smooth01(y, base - 5, base); m.v[j][i] = clamp(b, 0.02, 0.99); } }
  return m;
}
/* a closed sky or long streaks: f gives thickness and tone */
function sheet9(f) { var m = cmap(), x, y, i, q, j; for (y = 0; y < CH; y++) for (x = 0; x < CW; x++) { i = y * CW + x; q = f(x, y); m.d[i] = clamp(q[0], -1, 1); for (j = 0; j < 3; j++) m.v[j][i] = clamp(q[1] + (j === 1 ? (y / CH - 0.45) * 0.34 : 0), 0.02, 0.99); } return m; }
function skies9() {
  if (CM.length) return; var S6 = CW / 64;
  /* clear: a few high thin feathers and one far white bank low over the valley */
  CM[0] = sheet9(function (x, y) { var a = fbm((x + y * 1.7) * 8 / CW, y * 0.34 + 2, 8), e = Math.min(1, y / 4, (24 - y) / 7); return [(a - 0.58) * 3.2 * e - (1 - e), 0.86]; });
  /* partly: two unlike cumulus with level bases */
  CM[1] = heap9(heap9(cmap(), [[34, 24, 17, 6], [44, 19, 10, 8.4], [27, 22, 8, 6], [54, 23, 9, 5], [20, 26, 8, 3.4], [63, 26, 7, 2.6]], 27.4, 11, 5, 0.8), [[118, 15, 22, 5], [128, 10.5, 12, 7], [108, 13, 9, 4.4], [140, 15, 12, 3.4], [100, 17, 8, 2.4]], 18, 23, 5, 0.8);
  /* windy: torn sweeps, combed downwind */
  CM[2] = sheet9(function (x, y) { var q = x + y * 2.6, a = pn(q * 5 / CW, y * 0.26 + 7, 5) * 0.62 + pn(q * 15 / CW + 3, y * 0.62, 15) * 0.38, e = Math.min(1, (27 - y) / 8); return [(a - 0.56) * 4 * e - (1 - e), 0.55 + (a - 0.5) * 1.3]; });
  function deck(sx, sy, sl, lo, k9, sd) { return function (x, y) { var a = pn((x + y * sl) * sx / CW + sd, y * sy + sd, sx) * 0.62 + pn((x + y * sl) * sx * 3 / CW + 5, y * sy * 2.1 + sd, sx * 3) * 0.38; return [1, lo + (a - 0.5) * k9 + y / CH * 0.16]; }; }
  CM[3] = sheet9(deck(4, 0.2, 1.4, 0.56, 0.95, 5));
  CM[4] = sheet9(function (x, y) { return [0.5, 0.7]; });
  CM[5] = sheet9(deck(5, 0.16, -1.2, 0.42, 1.05, 21));
  CM[6] = sheet9(function (x, y) { var a = pn(x * 6 / CW, y * 0.07 + 3, 6), b = pn(x * 17 / CW + 2, y * 0.05 + 8, 17); return [1, 0.36 + (a - 0.5) * 0.8 + (b - 0.5) * 0.24 * smooth01(y, 8, 26) + 0.2 * smooth01(y, 20, 36)]; });
  /* hail: one bright shower cloud, cold blue round it */
  CM[7] = heap9(cmap(), [[96, 12, 30, 9], [84, 7, 14, 9], [108, 5, 17, 9], [124, 11, 15, 7], [68, 15, 12, 4.4], [140, 15, 12, 3]], 20, 31, 6, 0.7, 9);
  CM[8] = sheet9(deck(3, 0.24, 1.8, 0.44, 0.8, 33));
  CM[9] = sheet9(deck(3, 0.13, 2, 0.6, 0.72, 47));
  /* lightning: open sky, a few low bars far off; the storm is a thing of its own */
  CM[10] = sheet9(function (x, y) { var a = pn(x * 4 / CW + 1, y * 0.5 + 3, 4) * 0.7 + pn(x * 12 / CW, y * 0.9, 12) * 0.3, e = 1 - Math.abs(y - 29) / 5; return [(a - 0.56) * 4 * e - Math.max(0, 1 - e * 2), 0.5]; });
  /* storm: one heavy mass leaning in from the right, its torn hem low on the right and lifting toward a pale gap on the left */
  CM[11] = sheet9(function (x, y) { var q = Math.abs(((x + 150) % CW) - 96) / 96, hem = 30.4 + (pn(x * 32 / CW, 2, 32) - 0.5) * 1.6 + (pn(x * 64 / CW, 5, 64) - 0.5) * 2.6, u = y + x * 0.22 + (pn(x * 4 / CW, y * 0.1, 4) - 0.5) * 12, u2 = y - 14 * Math.sin(x * TAU / CW + 1) + (pn(x * 4 / CW, y * 0.1, 4) - 0.5) * 12, a = pn(x * 4 / CW + 3, u2 * 0.13, 4) * 0.7 + pn(x * 12 / CW + 3, u2 * 0.27 + 5, 12) * 0.3; return [(hem - y) * 0.6, 0.44 + (a - 0.5) * 1.25 - 0.2 * smooth01(y, hem - 8, hem - 1)]; });
}
/* ---------- colours of the moment ---------- */
function tints(k, w) { var i, j, n, q, Q = [], a, b, c; for (j = 0; j < 14; j++) { q = [0.5, 0.5, 0.5]; q[0] = q[1] = q[2] = 1e-7; for (i = 0; i < 12; i++) if (w[i] > 0.002) { a = PD[i][j]; b = PU[i][j]; c = PN[i][j]; for (n = 0; n < 3; n++) q[n] += w[i] * (a[n] * k.dw + b[n] * k.uW + c[n] * k.nW); } Q[j] = q; } return Q; }
function rampF(st, n) { var o = new Float32Array(n * 3), i, j, t, c; for (i = 0; i < n; i++) { t = i / (n - 1) * (st.length - 1); j = Math.min(st.length - 2, Math.floor(t)); t -= j; for (c = 0; c < 3; c++) o[i * 3 + c] = st[j][c] + (st[j + 1][c] - st[j][c]) * t; } return o; }
/* a thing's own colour under this light */
function nq(k, h) { var q = k.tc[h], c, v, l = k.wl; if (q && l === 0) return q; c = C(h); q = [0, 0, 0]; for (v = 0; v < 3; v++) { q[v] = c[v] * k.M[v] + k.A[v]; if (l > 0) q[v] += (c[v] * WARM[v] + 8 - q[v]) * l; q[v] = q[v] > 255 ? 255 : q[v] | 0; } if (l === 0) k.tc[h] = q; return q; }
var WARM = [1, 0.86, 0.62];
/* drawing with a window: everything of the cast goes through these */
var X0 = 0, X1 = W, Y0 = 0, Y1 = H;
function R9(x, y, w, h, q) { var a = Math.max(X0, x), b = Math.min(X1, x + w), c = Math.max(Y0, y), d = Math.min(Y1, y + h), i, j; for (j = c; j < d; j++) for (i = a; i < b; i++) { var n = (j * W + i) * 3; fb[n] = q[0]; fb[n + 1] = q[1]; fb[n + 2] = q[2]; } }
function dot9(x, y, q, a) { x = Math.round(x); y = Math.round(y); if (x < X0 || x >= X1 || y < Y0 || y >= Y1) return; var n = (y * W + x) * 3; if (a === undefined) a = 1; fb[n] += (q[0] - fb[n]) * a; fb[n + 1] += (q[1] - fb[n + 1]) * a; fb[n + 2] += (q[2] - fb[n + 2]) * a; }
function P9(x, y, l) { x = Math.round(x); y = Math.round(y); return function (a, b, w, h, q) { R9(l > 0 ? x + a : x - a - w + 1, y + b, w, h, q); }; }
function ln9(P, a, b, c, d, q) { var n = Math.max(Math.abs(c - a), Math.abs(d - b)), i; for (i = 0; i <= n; i++) P(Math.round(a + (c - a) * i / Math.max(1, n)), Math.round(b + (d - b) * i / Math.max(1, n)), 1, 1, q); }
/* a filled convex shape with soft edges, for things that turn in the air */
function poly(p, q) { var n = p.length / 2, i, j, x, y, a = 99, b = -99, c = 99, d = -99, s, e, f, o; for (i = 0; i < n; i++) { a = Math.min(a, p[i * 2]); b = Math.max(b, p[i * 2]); c = Math.min(c, p[i * 2 + 1]); d = Math.max(d, p[i * 2 + 1]); } a = Math.floor(a); b = Math.ceil(b); c = Math.floor(c); d = Math.ceil(d); s = 0; for (i = 0; i < n; i++) { j = (i + 1) % n; s += p[i * 2] * p[j * 2 + 1] - p[j * 2] * p[i * 2 + 1]; } s = s < 0 ? -1 : 1;
  for (y = c; y <= d; y++) for (x = a; x <= b; x++) { o = 1; for (i = 0; i < n && o > 0; i++) { j = (i + 1) % n; e = p[j * 2] - p[i * 2]; f = p[j * 2 + 1] - p[i * 2 + 1]; var h = ((x - p[i * 2]) * -f + (y - p[i * 2 + 1]) * e) * s / Math.sqrt(e * e + f * f + 1e-6) + 0.5; if (h < o) o = h; } if (o > 0.12) dot9(x, y, q, o > 0.7 ? 1 : o); } }

/* ---------- sky and land ---------- */
var CDF = [0.5, 0.8, 1.5, 0.7, 0.3, 0.8, 0.9, 0.9, 0.8, 0.4, 0.4, 2.2];
function skyrow(Q, y, o) { var t = clamp(y / 35, 0, 1), a, b, c; t = Math.pow(t, 0.9); if (t < 0.55) { a = Q[0]; b = Q[1]; t /= 0.55; } else { a = Q[1]; b = Q[2]; t = (t - 0.55) / 0.45; } for (c = 0; c < 3; c++) o[c] = a[c] + (b[c] - a[c]) * t; }
var SO = [0.5, 0.5, 0.5];
function skyfill(k, S, Q) { var y, x, j; for (y = 0; y < 40; y++) { skyrow(Q, y, SO); for (x = 0, j = y * W * 3; x < W; x++, j += 3) { fb[j] = SO[0]; fb[j + 1] = SO[1]; fb[j + 2] = SO[2]; } } }
function clouds(k, S, Q, lf) {
  var w = S.w, act = [], i, x, y, n, m, R = rampF([Q[3], Q[4], Q[4], Q[5], Q[5], Q[6]], 24), d, v, a, j, p, q, f, ox, dv = k.dw, uv = k.uW, nv = k.nW, L = S.lx, M = S.ly;
  for (i = 0; i < 12; i++) if (w[i] > 0.01) act.push(i);
  for (y = 0; y < CH; y++) for (x = 0, j = y * W * 3; x < W; x++, j += 3) {
    d = 1e-7; v = 1e-7; a = 1e-7; for (n = 0; n < act.length; n++) { i = act[n]; m = CM[i]; ox = S.cx[i]; p = Math.floor(x + ox) % CW; if (p < 0) p += CW; f = x + ox - Math.floor(x + ox); q = y * CW; var p2 = p + 1 === CW ? 0 : p + 1, e = m.d[q + p] + (m.d[q + p2] - m.d[q + p]) * f, u; d += w[i] * e; if (e > -0.95) { q += f < 0.5 ? p : p2; u = w[i] * (e + 1); v += u * (m.v[0][q] * dv + m.v[1][q] * uv + m.v[2][q] * nv); a += u; } }
    d *= 1.5; if (d <= 0.02) continue; if (d > 1) d = 1; v /= a; if (lf > 0) { f = 1 - Math.sqrt((x - L) * (x - L) + (y - M) * (y - M) * 2.4) / 34; if (f > 0) v += f * lf * 0.8; } n = v * 24 | 0; n = n < 0 ? 0 : n > 23 ? 23 : n; n *= 3; fb[j] += (R[n] - fb[j]) * d; fb[j + 1] += (R[n + 1] - fb[j + 1]) * d; fb[j + 2] += (R[n + 2] - fb[j + 2]) * d; }
}
/* the far storm over the sea: the shared front, its own flashes, rain and rare bolt */
var HW9 = [1e-7, 1e-7, 1e-7];
function front9(k, S, Q) { if (!S.sf9.on) return; HW9[0] = k.dw; HW9[1] = k.uW; HW9[2] = k.nW; STORMF.draw(S.sf9, fb, W, H, HW9, [Q[0], Q[1], Q[2]], null, null); }
var SUNX = 22, SUNY = 33, MOX = 11, MOY = 24;
function lights9(k, S, Q) {
  var v = k.sun, x, y, d, q, j;
  if (v > 0.03) { q = Q[2]; for (y = 16; y < 40; y++) for (x = 0; x < 66; x++) { d = 1 - Math.sqrt((x - SUNX) * (x - SUNX) * 0.7 + (y - SUNY) * (y - SUNY) * 2) / 26; if (d > 0) { j = (y * W + x) * 3; d = d * d * 0.75 * v; fb[j] += (255 - fb[j]) * d; fb[j + 1] += (236 - fb[j + 1]) * d; fb[j + 2] += (170 - fb[j + 2]) * d * 0.7; } } for (y = -5; y <= 5; y++) for (x = -5; x <= 5; x++) { d = 4.6 - Math.sqrt(x * x + y * y); if (d > 0) dot9(SUNX + x, SUNY + y, C('#fff6cc'), Math.min(1, d) * v); } }
  v = k.moon; if (v > 0.03) { halo(MOX, MOY, 15, '#6c88d0', 0.34 * v); for (y = -5; y <= 5; y++) for (x = -5; x <= 5; x++) { d = 4.5 - Math.sqrt(x * x + y * y); if (d > 0) dot9(MOX + x, MOY + y, C('#fff8e0'), Math.min(1, d) * v); } q = C('#d8d8dc'); dot9(MOX - 1, MOY - 1, q, v); dot9(MOX - 2, MOY - 1, q, v); dot9(MOX + 1, MOY + 1, q, v); dot9(MOX + 1, MOY + 2, q, v * 0.8); }
}
function starry(k, S) { var i, v = k.nW * k.clr, x, y; if (v < 0.05) return; for (i = 0; i < 44; i++) { x = hsh(i * 7 + 1) * W | 0; y = hsh(i * 5 + 2) * 30 | 0; if (Math.abs(x - MOX) < 8 && Math.abs(y - MOY) < 8) continue; dot9(x, y, C(i % 5 ? '#c4d4fc' : '#fff4d8'), v * (0.4 + 0.35 * hsh(i)) * (0.85 + 0.15 * Math.sin(k.t * 0.7 + i))); } }
/* ---------- the bay ---------- */
function bay(k, S, Q) {
  var y, x, i, j, t = k.t, a, b, n, q0, q1, q2, f, FR = Q[7], GR9 = Q[9], WF = k.wf9, WN = k.wn9, WL = k.wl9, FM = k.wt, rg = S.rg, sun = k.sun, mo = k.moon, sx, G = sun > mo ? k.gl1 : k.gl2, gv = sun > mo ? sun - mo : (mo - sun) * 0.8, wd, cv = S.cov, sc = k.sc, sh = k.shade, D = k.shq, SD = k.sand, swash = Math.sin(t * 0.55) * 0.8 + rg * 0.9 - 0.1;
  sx = sun > mo ? SUNX : MOX;
  for (y = 33; y < H; y++) { f = Math.pow(clamp((y - SH9) / 22, 0, 1), 0.75); wd = 2.2 + (y - SH9) * 0.34; for (x = 0, i = y * W, j = i * 3; x < W; x++, i++, j += 3) { n = GT[i]; if (n === 1) { a = 1 - GA[i]; q0 = FR[0] + (GR9[0] - FR[0]) * 0.45 * a; q1 = FR[1] + (GR9[1] - FR[1]) * 0.45 * a; q2 = FR[2] + (GR9[2] - FR[2]) * 0.45 * a; if (cv > 0.02) { a = cv * 0.62 * a + cv * 0.2; q0 += (sc[0] - q0) * a; q1 += (sc[1] - q1) * a; q2 += (sc[2] - q2) * a; } }
    else if (n === 3) { a = GA[i]; q0 = WF[0] + (WN[0] - WF[0]) * a; q1 = WF[1] + (WN[1] - WF[1]) * a; q2 = WF[2] + (WN[2] - WF[2]) * a;
      /* the swell: long bands that travel out with the wind */
      b = n2(x * (0.11 - f * 0.045) + S.sw * (0.5 + f * 0.5), y * (1.25 - f * 0.4) + 3) - 0.5; b = b > 0.12 ? (b - 0.12) * (1.5 + rg * 2) : b < -0.14 ? (b + 0.14) * (0.45 + rg * 0.6) : 0; if (b > 0) { if (b > 0.7) b = 0.7; q0 += (WL[0] - q0) * b; q1 += (WL[1] - q1) * b; q2 += (WL[2] - q2) * b; } else { b = 1 + b * 0.7; q0 *= b; q1 *= b; q2 *= b; }
      if (gv > 0.03) { a = 1 - Math.abs(x - sx + (n2(x * 0.11, y * 0.9 + t * 0.7) - 0.5) * 7) / wd; if (a > 0) { a = Math.min(0.85, a * 1.5) * gv; q0 += (G[0] - q0) * a; q1 += (G[1] - q1) * a; q2 += (G[2] - q2) * a; } }
      if (sh > 0.02) { a = pool(S, x, y) * sh * 0.7; q0 += (D[0] - q0) * a; q1 += (D[1] - q1) * a; q2 += (D[2] - q2) * a; }
      if (x < 58 && y > 45) { a = GD[i] - 3; b = 1.6 + swash; if (a < b) { a = a < b - 1.3 ? 0.35 : 0.85; q0 += (FM[0] - q0) * a; q1 += (FM[1] - q1) * a; q2 += (FM[2] - q2) * a; } } }
    else if (n === 5) { q0 = SD[0]; q1 = SD[1]; q2 = SD[2]; a = -3 - GD[i] + swash; if (a > -1.4) { a = a > -0.4 ? 0.8 : 0.3; q0 += (FM[0] - q0) * a; q1 += (FM[1] - q1) * a; q2 += (FM[2] - q2) * a; } else if (cv > 0.3) { a = (cv - 0.3) * 1.2; q0 += (sc[0] - q0) * a; q1 += (sc[1] - q1) * a; q2 += (sc[2] - q2) * a; } }
    else continue; fb[j] = q0; fb[j + 1] = q1; fb[j + 2] = q2; } }
}
/* crests that break in a hard wind: a thin bright lip with a torn streak left behind it */
function crests(k, S) {
  var v = smooth01(S.rg, 0.25, 1), i, x, y, n, j, h, p, a, i2; if (v < 0.03) return;
  for (i = 0; i < 16; i++) { h = hsh(i * 13 + 5); if (h > v * 1.1) continue; y = 41 + (i * 7) % 20; p = 0.4 + (y - 40) * 0.05; x = 128 - ((S.sw * 11 * p + i * 37) % 150); n = 3 + (y - 40) * 0.28 + v * 3; a = Math.sin(clamp(((S.sw * 0.9 + h * 7) % 3) / 2, 0, 1) * PI) * 0.95; if (a < 0.08) continue; y += Math.round(Math.sin(S.sw * 2 + i) * 0.6);
    for (j = 0; j < n; j++) { i2 = Math.round(x + j); if (i2 < 0 || i2 > 127 || GT[(y + 1) * W + i2] !== 3) continue; dot9(i2, y - (j < n * 0.4 && y > 45 ? 0 : 0) + (j > n * 0.6 ? 1 : 0), k.wt, a * (1 - j / n * 0.5)); if (y > 47 && j < 3) dot9(i2 + 1, y - 1, k.wt, a * 0.7 * v); } }
}
/* cloud shadow lies on the land except where the sun breaks through; the pool of light wanders downwind */
function pool(S, x, y) { var a = (x + (y - 44) * 0.8 - S.px) / 21, b = (x + (y - 40) * 0.8 - S.px - 66) / 26, d; d = Math.min(Math.abs(a), Math.abs(b), Math.abs((x + (y - 40) * 0.8 - S.px + 66) / 21)); return 0.44 * smooth01(d, 0.72, 1.12); }
/* white houses on the far headland, windows lit in the evening */
function hamlet9(k, S, Q) {
  var a = mix(nq(k, '#fff0dc'), Q[7], 0.25), r = mix(nq(k, '#e8705c'), Q[7], 0.3), s = mix(nq(k, '#6c7cac'), Q[7], 0.3), v = Math.max(1 - k.dw, S.lamp * 0.7), sn = S.cov > 0.42; if (sn) r = s = mix(k.sc, Q[7], 0.2);
  [[5, 36, 3, r], [10, 35, 4, s], [16, 36, 3, r], [21, 37, 3, r]].forEach(function (h, n) { R9(h[0], h[1], h[2], 2, a); R9(h[0], h[1] - 1, h[2], 1, h[3]); if (v > 0.1) dot9(h[0] + 1, h[1] + 1, C('#ffd468'), v); });
}
/* small sails far out; in foul weather they run for harbour behind the headland */
function sails(k, S, on, fresh) {
  var i, b, foul = on > 4 && on !== 9 || on === 4, v, x, y, h, q = mix(nq(k, '#fffaf0'), k.wf9, 0.12), q2 = mix(nq(k, '#ffb080'), k.wf9, 0.2), d = mix(nq(k, '#5c4c80'), k.wf9, 0.2), n;
  for (i = 0; i < 4; i++) { b = S.bo[i]; if (fresh && foul) b[0] = -9; v = foul ? 6.5 : (0.7 + i * 0.22) * (1 + S.wn * 1.6); if (b[0] > -8) b[0] -= v * k.dt; else if (!foul) { b[2] -= k.dt; if (b[2] < 0) { b[0] = 131; b[2] = 3 + i * 5; } }
    x = Math.round(b[0]); y = b[1]; h = b[3]; if (x < -6 || x > 131) continue; for (n = 0; n < h; n++) { R9(x - (n * 0.6 | 0) - 1, y - h + n, 1 + (n * 0.6 | 0), 1, i & 1 ? q2 : q); if (n > 0 && h > 3) R9(x + 1, y - h + n, 1 + (n > 2 ? 1 : 0), 1, i & 1 ? q : q2); } R9(x - 2, y, h, 1, d); if (k.dw < 0.6) { v = 1 - k.dw * 1.6; dot9(x + 1, y - 1, C('#ffd87c'), v); dot9(x + 1, y + 1, C('#ffc060'), v * 0.5); dot9(x + 1, y + 2, C('#ffc060'), v * 0.3); } }
}
/* ---------- the hill ---------- */
function meadow(k, S, Q) {
  var R = rampF([mix(Q[13], Q[3], 0.18), Q[13], Q[12], Q[12], Q[11], mix(Q[11], k.wt, 0.22)], 24), i, j, x, y, n, a, v, d, g = S.gp, am = 0.09 + Math.min(0.34, S.wn * 0.4), dw = k.dw, uw = k.uW, nw = k.nW, sc = k.sc, s2 = k.sc2, s3 = k.sc3, cov = S.cov, sh = k.shade, D = k.shq, P = k.pth, wet = S.wet9, WA = Q[10], t = k.t, q0, q1, q2, c, sl = k.sl, fw = S.fw, gx = 150 - S.gq * 46, ga = S.gq < 4.5 ? (0.2 + Math.min(0.25, S.wn * 0.3)) * (1 - cov) : 0, u, w;
  for (y = 44; y < H; y++) for (x = 0, i = y * W, j = i * 3; x < W; x++, i++, j += 3) { if (GT[i] !== 4) continue; d = GD[i];
    v = GA[i] * dw + GB[i] * uw + GN[i] * nw;
    a = n2(x * 0.052 + g + d * 0.045, d * 0.11 + x * 0.018 + 3); a = a > 0.56 ? (a - 0.56) * 3.6 : (a - 0.56) * 1.1; v += a * am * (1 - cov) * 2;
    /* the big gust: one bright bowed wave that runs down the hill under the kites */
    if (ga > 0) { u = x - gx + d * 0.9 - d * d * 0.03; if (u > -4 && u < 16) v += ga * (u < 0 ? 1 + u / 4 : 1 - u / 16); }
    n = v * 21 | 0; n = n < 0 ? 0 : n > 23 ? 23 : n; n *= 3; q0 = R[n]; q1 = R[n + 1]; q2 = R[n + 2];
    a = GP[i]; if (a > 0) { a *= 0.5; q0 += (P[0] - q0) * a; q1 += (P[1] - q1) * a; q2 += (P[2] - q2) * a; }
    if (cov > 0.02) { a = clamp((cov * 1.5 - GC9[i] - (GS[i] - GC9[i]) * sl - (GP[i] > 0.4 && cov < 0.8 ? 0.3 : 0)) * (5 + sl * 9), 0, 1); if (sl > 0) { c = 1 - 0.14 * sl * (1 - a); q0 *= c; q1 *= c; q2 *= c; } if (a > 0) { v = GA[i] * dw + GB[i] * uw + GN[i] * nw; c = v > 0.72 ? sc : v > 0.44 ? s2 : s3; q0 += (c[0] - q0) * a; q1 += (c[1] - q1) * a; q2 += (c[2] - q2) * a; } }
    if (wet > 0.04 && GP[i] > 0.15) { a = GP[i] * wet * (0.55 + 0.45 * n2(x * 0.5, d * 0.5 - t * 3.4)); if (a > 0.9) a = 0.9; q0 += (WA[0] - q0) * a; q1 += (WA[1] - q1) * a; q2 += (WA[2] - q2) * a; }
    /* rain stands in the hollows */
    if (fw > 0.03 && y > 53) { u = (x - 104) / 17; w = (y - 59) / 2.8; a = u * u + w * w; u = (x - 72) / 13; w = (y - 61) / 2.2; a = Math.min(a, u * u + w * w); a = (fw * 1.15 - a - (GC9[i] - 0.5) * 0.5) * 5; if (a > 0) { a = Math.min(0.86, a); c = n2(x * 0.24 + t * 0.8, y * 1.3) > 0.6 ? 0.3 : 0; u = WA[0] * (0.9 - 0.1 * c); q0 += (WA[0] + (k.wt[0] - WA[0]) * c - q0) * a; q1 += (WA[1] + (k.wt[1] - WA[1]) * c - q1) * a; q2 += (WA[2] + (k.wt[2] - WA[2]) * c - q2) * a; } }
    if (sh > 0.02) { a = pool(S, x, y) * sh; q0 += (D[0] - q0) * a; q1 += (D[1] - q1) * a; q2 += (D[2] - q2) * a; }
    fb[j] = q0; fb[j + 1] = q1; fb[j + 2] = q2; }
}
/* grass along the brow and a tall tuft close to us, bent by the wind */
function gustat(S, x) { var q = S.gq - (127 - x) * 0.02; return q; }
function brow(k, S, Q) { var x, y, l, h, q = mix(Q[11], k.sc, clamp(S.cov * 1.4 - 0.3, 0, 1)), n, j; for (x = 22; x < 127; x += 3) { if (x > 39 && x < 74) continue; n = hsh(x * 3); h = 1 + (n * 2.4 | 0); if (S.cov > 0.7 && h > 1) h = 1; l = S.am * (0.7 + 0.5 * n) + Math.sin(S.wp * 2 + x * 0.16) * (0.25 + S.wn * 0.9); y = Math.round(HX[x]); for (j = 1; j <= h; j++) dot9(x - l * j * 0.5, y - j, q); } }
function tufts(k, S, Q) {
  var i, x, h, j, n, l, f, p, sn = clamp(S.cov * 1.3 - 0.25, 0, 1), a = mix(mix(Q[13], Q[12], 0.35), k.sc3, sn * 0.5), b = mix(mix(Q[11], Q[12], 0.3), k.sc, sn * 0.7);
  for (i = 0; i < 15; i++) { n = hsh(i * 7 + 3); x = i < 11 ? 101 + i * 2.6 + n : 84 + (i - 11) * 3.4 + n; h = (i < 11 ? 2.4 + n * 5 + i * 0.24 : 2 + n * 2) * (1 - 0.45 * sn) * (1 - 0.3 * S.w[7] - 0.3 * S.w[6]); p = gustat(S, x); p = p > 0 && p < 2.6 ? Math.sin(p / 2.6 * PI) : 0; l = 0.5 + S.am * (2 + n) + p * (1.4 + S.wn * 2) + Math.sin(S.wp * 2.2 + x * 0.14) * (0.5 + S.wn * 1.4); for (j = 0; j < h; j++) { f = j / h; dot9(x - l * f * f * (h / 5), 63 - j * (1 - Math.min(0.4, l * 0.05) * f), i & 1 ? a : f > 0.5 ? b : a); } }
}
/* ---------- the shed, the winch, the fence ---------- */
function fence(k, S) {
  var a = nq(k, '#d8a888'), b = nq(k, '#a07488'), s = S.cov, i, x, y; for (i = 0; i < 4; i++) { x = 107 + i * 6; y = Math.round(HX[x]); R9(x, y - 6, 2, 8, b); }
  for (x = 105; x < 128; x++) { i = Math.round(HX[x]); R9(x, i - 6, 1, 2, a); R9(x, i - 2, 1, 1, a); if (s > 0.35) R9(x, i - 7, 1, 1, k.sc); }
}
function shedback(k, S) {
  var a = nq(k, '#b888a0'), b = nq(k, '#94688c'), d = nq(k, '#7c5880'), i, l = S.lamp * (1 - 0.7 * k.dw), x, y, j; if (l > 0.02) { a = mix(a, '#ffc070', 0.42 * l); b = mix(b, '#f09858', 0.36 * l); d = mix(d, '#c07050', 0.3 * l); }
  R9(45, 48, 25, 7, a); for (i = 0; i < 3; i++) R9(45, 49 + i * 2, 25, 1, b); R9(45, 43, 1, 12, d); R9(70, 43, 1, 12, d); R9(59, 43, 1, 5, d); R9(45, 54, 25, 2, d);
  /* spare cloth, rolled, on a shelf under the roof */
  R9(46, 46, 14, 1, d); R9(49, 44, 4, 2, nq(k, '#3cb088')); R9(54, 44, 4, 2, nq(k, '#f07c58')); R9(49, 45, 4, 1, nq(k, '#2c8c80')); R9(54, 45, 4, 1, nq(k, '#c85868'));
}
function shedfront(k, S) {
  var a = nq(k, '#eca874'), b = nq(k, '#b4705c'), r1 = nq(k, '#6c90c0'), r2 = nq(k, '#5070a4'), r3 = nq(k, '#94bce0'), i, x, y, s = S.cov, bl = S.w[11], fl, x0, x1;
  R9(43, 43, 2, 14, a); R9(44, 43, 1, 14, b); R9(71, 43, 2, 14, a); R9(72, 43, 1, 14, b); R9(43, 53, 30, 1, a); R9(43, 54, 30, 1, b); dot9(45, 44, b); dot9(46, 43, b); dot9(70, 44, b); dot9(69, 43, b);
  for (i = 0; i < 7; i++) { y = 36 + i; x0 = Math.round(46 - i * 0.8); x1 = Math.round(70 + i * 0.8); for (x = x0; x < x1; x++) { var q = i === 0 ? r3 : i === 6 ? r2 : (x + (i >> 1) * 3) % 6 === 0 ? r2 : (i & 1) ? r1 : mix(r1, r2, 0.32); if (s > 0.03 && s * 1.35 > hsh(x * 3 + y * 17) * 0.45 + i * 0.1) q = i > 5 ? k.sc2 : k.sc; dot9(x, y, q); } }
  if (s > 0.5) R9(47, 35, 22, 1, k.sc);
  /* in a storm the wind lifts the slates along the eave, one after another */
  if (bl > 0.05) for (i = 0; i < 6; i++) { fl = Math.max(0, Math.sin(S.wp * 3 - i * 0.9)) * bl; x = 67 - i * 5; y = Math.round(41 - fl * 2.6); if (fl > 0.25) { R9(x, 41, 4, 2, r2); R9(x, y, 4, 1, r3); R9(x + 1, y + 1, 3, 1, r1); } }
}
function lantern(k, S) { var x = 66 + Math.round(Math.sin(k.t * 1.3) * Math.min(1.4, S.wn * 1.6)), l = S.lamp; R9(66, 43, 1, 1, nq(k, '#6c5878')); R9(x, 44, 1, 1, nq(k, '#6c5878')); R9(x - 1, 45, 3, 3, mix(nq(k, '#e0d0b8'), '#ffe088', l)); R9(x, 46, 1, 1, mix(nq(k, '#e0d0b8'), '#fffae0', l)); R9(x - 1, 48, 3, 1, nq(k, '#6c5878')); }
var WX9 = 98, WY9 = 43;
function winch(k, S) {
  var a = nq(k, '#e8a470'), b = nq(k, '#b46c58'), d = nq(k, '#80506c'), l = nq(k, '#ffd8a0'), i, x, y, r, an = S.wh, c, s, sn = S.cov, j;
  /* back legs, drum with its wound line, the wheel, front legs */
  for (i = 0; i < 9; i++) { R9(Math.round(WX9 + 2 - i * 0.45), WY9 + 1 + i, 1, 1, d); R9(Math.round(WX9 + 2 + i * 0.45), WY9 + 1 + i, 1, 1, d); }
  for (y = -6; y <= 6; y++) for (x = -6; x <= 6; x++) { r = Math.sqrt(x * x + y * y); if (r > 5.6 || r < 4.2) continue; dot9(WX9 + x, WY9 + y, y < -1 || x > 3 ? l : y > 2 ? b : a); }
  /* five spokes */
  for (i = 0; i < 5; i++) { c = Math.cos(an + i * TAU / 5); s = Math.sin(an + i * TAU / 5); for (j = 1; j <= 4.4; j += 0.5) dot9(WX9 + c * j, WY9 + s * j, i ? a : l); }
  R9(WX9 - 1, WY9 - 1, 3, 3, b); R9(WX9, WY9, 1, 1, l);
  for (i = 0; i < 9; i++) { x = Math.round(WX9 - 1 - i * 0.55); R9(x, WY9 + 1 + i, 2, 1, a); R9(x + 1, WY9 + 1 + i, 1, 1, b); x = Math.round(WX9 + i * 0.55); R9(x, WY9 + 1 + i, 2, 1, a); R9(x + 1, WY9 + 1 + i, 1, 1, b); }
  R9(WX9 - 7, WY9 + 9, 15, 2, a); R9(WX9 - 7, WY9 + 10, 15, 1, b); if (sn > 0.4) { R9(WX9 - 3, WY9 - 6, 7, 1, k.sc); R9(WX9 - 7, WY9 + 8, 4, 1, k.sc); R9(WX9 + 4, WY9 + 8, 4, 1, k.sc); }
}
/* ---------- the kites ---------- */
/* W a whale, D a dragon with a long tail, T a train of diamonds, X whatever flies from the winch: 0 box, 1 fish, 2 ray */
var KID = ['T', 'W', 'X', 'D'];
/* who flies: weather by weather, day | dusk | night */
var FLY = ['WDXT WDXT WDT', 'WDXT WDT DXT', 'WDXT DXT WXT', 'WDXT WX DX', 'WD W DX', 'X D W', '- - -', '- - -', 'T XT T', 'D W D', '- - -', '- - -'].map(function (s) { return s.split(' '); });
/* place in the air, place in the shed, where the line is made fast */
var AIR = { W: [82, 12.8, 1.8, 1.4], D: [56, 24.6, 1.6, 1.4], X: [78, 31.2, 1.4, 1.1], T: [107, 13.5, 1.8, 1.4] }, HOME = { W: [58, 49.5], D: [53, 51], X: [64, 47], T: [65, 50] }, TIE = { W: [109, 49, 70, 44], D: [84, 51, 42, 44], X: [98, 37, 0, 0], T: [123, 46, 48, 43] };
/* some weathers send them elsewhere: lower under the cloud, or alone in the middle */
var AT = [{}, {}, { W: [-1, 1], D: [-1, 0], X: [-1, 0], T: [-1, 1] }, { W: [1, 2], D: [1, 2], X: [0, 1.6], T: [2, 9] }, { W: [8, 6.5], D: [-3, -1.4], X: [7, -2] }, { X: [6, 0], D: [20, -4], W: [2, 7] }, {}, {}, { T: [-9, 8], X: [0, 0] }, { D: [30, -5], W: [0, 5], X: [0, -6] }, {}, {}];
var NO = [0, 0];
function flies(S, id) { return FLY[S.on][S.td].indexOf(id) >= 0; }
/* a kite's own colours, warmed when the low sun shines through the cloth */
function kq(k, h) { var q = k.kc[h]; if (q) return q; k.wl = k.kw; q = nq(k, h); k.wl = 0; if (k.kt > 0.01) q = mix(q, mix(C(h), '#ffe8a0', 0.3), k.kt); return (k.kc[h] = q); }
function bez(a, b, c, u) { return (1 - u) * (1 - u) * a + 2 * u * (1 - u) * b + u * u * c; }
function kitestep(k, S, id, n, fresh) {
  var K = S.k[id], dt = k.dt, A = AIR[id], Hm = HOME[id], w = S.w, x, y, i, o, q, g, u, up, t = S.kp + n * 7.3, to = flies(S, id) ? 1 : 0, a = 0, m, p, ox = 1e-9, oy = 1e-9;
  /* the one on the winch may tear loose over a windy bay; the next is taken by the wind out of the shed */
  if (id === 'X') { if (S.on < 3 && to && K.e > 0.99) K.fl += dt; else if (S.on > 2) K.fl = Math.min(K.fl, 8); if (K.fl > (S.on === 2 ? 24 : 34) && k.dw + k.uW > 0.4 && S.lo.p >= 1) { S.lo.p = 0; S.lo.k = K.kd; S.lo.x = K.x; S.lo.y = K.y; S.lo.a = K.a; K.kd = (K.kd + 1) % 3; K.e = 0; K.fl = 0; K.wt = 9; K.hid = 1; } if (K.wt > 0) { K.wt -= dt; to = 0; } if (K.hid > 0 && (K.wt <= 0 || !to && S.on > 2)) K.hid = Math.max(0, K.hid - dt * 0.7); if (K.hid > 0.05) to = 0; }
  if (fresh) K.e = to; else { if (to !== K.to) { K.to = to; K.dl = S.ca < 3 ? (to ? 5 + n * 1.5 : S.on === 7 ? [0.2, 3.2, 1.2, 2.2][n] : 0.6 + n * 1.7) : 0; } if (K.dl > 0) K.dl -= dt; else K.e = to ? Math.min(1, K.e + dt * 0.105) : Math.max(0, K.e - dt * (S.on === 7 ? 0.3 : 0.12)); } K.to = to;
  u = smooth01(K.e, 0, 1); K.u = u;
  /* a kite that is called down keeps its place in the sky until it has sunk */
  if (to && (fresh || S.ca > 7) || K.e < 0.02) { q = AT[S.on][id] || NO; i = fresh || K.e < 0.02 ? 1 : 1 - Math.exp(-dt * 0.4); K.ox += (q[0] - K.ox) * i; K.oy += (q[1] - K.oy) * i; } ox = K.ox; oy = K.oy;
  x = A[0] + ox + Math.sin(t * 0.46 + n * 2) * A[2]; y = A[1] + oy + Math.sin(t * 0.7 + n) * A[3];
  /* in fog the air hardly moves: they sink on a slack line and lift again */
  if (w[4] > 0.01) { y += Math.sin(t * 0.34 + n * 1.9) * 3.2 * w[4]; x -= Math.sin(t * 0.34 + n * 1.9 + 0.8) * 2.4 * w[4]; }
  /* the gust: pushed down and back, then up all together */
  g = gustat(S, x); q = 0; if (g > 0 && g < 6.5) { q = g < 1.5 ? Math.sin(g / 1.5 * PI) * 0.9 : -Math.sin((g - 1.5) / 5 * PI) * 0.8; } p = (1.6 + Math.min(1.6, S.wn * 2.2)) * (1 - w[4] * 0.85); y += q * p * (id === 'W' ? 1.5 : id === 'T' ? 1.3 : 1.9); x -= Math.max(0, q) * p * 1.2; K.pull = Math.max(0, q);
  /* figures: the dragon loops the loop, the kite on the winch swings through a wide eight */
  if (id === 'D') { p = S.kp % 19; if (S.w[0] + S.w[1] + S.w[2] > 0.6 && p > 9 && p < 9 + (m = 1.7 * (0.8 + Math.min(1, S.wn)))) { m = (0.5 * (p - 9) / m + 0.5 * smooth01(p, 9, 9 + m)) * TAU; x += Math.sin(m) * 8.5 - Math.sin(m / 2) * 6; y -= (1 - Math.cos(m)) * 4.6; } }
  if (id === 'X') { p = S.kp % 15; if (p > 3 && p < 9) { m = (p - 3) / 6 * TAU; q = Math.sin((p - 3) / 6 * PI); x += Math.sin(m) * 2.2 * q; y += Math.sin(m * 2) * 2 * q; a += Math.cos(m) * 0.3 * q; } }
  if (y < (id === 'W' ? 12.4 : 12)) y = (id === 'W' ? 12.4 : 12) - (1 - Math.exp(-((id === 'W' ? 12.4 : 12) - y) * 0.5)) * 1.2; a += -0.12 + Math.sin(t * 0.7 + n + 1) * 0.1 + K.pull * 0.25;
  if (u < 1) { K.x = bez(Hm[0], 99, x, u); K.y = bez(Hm[1] + K.hid * 9, 50, y, u) - Math.sin(u * PI) * 1; K.a = a * u + (1 - u) * (id === 'X' ? 0.04 : 0); } else { K.x = x; K.y = y; K.a = a; }
}
/* string: hangs in a curve, straightens when the kite pulls, never below the grass */
function string9(k, x0, y0, x1, y1, sg, a) { var n = Math.ceil(Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0))) || 1, i, f, x, y, q = k.str; for (i = 0; i <= n; i++) { f = i / n; x = x0 + (x1 - x0) * f; y = y0 + (y1 - y0) * f + 4 * f * (1 - f) * sg; if (x > 77 && y > hill(x) + 6) y = hill(x) + 6; dot9(x, y, q, a || 0.8); } }
function tf(x, y, a, s) { var c = Math.cos(a) * s, n = Math.sin(a) * s; return function (L) { var o = [], i; for (i = 0; i < L.length; i += 2) o.push(x + L[i] * c - L[i + 1] * n, y + L[i] * n + L[i + 1] * c); return o; }; }
function lamp9(k, x, y, a, r) { var l = k.klt * a; if (l < 0.03) return; dot9(x, y, k.LQ, l); k.G.push([Math.round(x), Math.round(y), r || 6, '#ffb458', 0.5 * l]); }
function lerpq(a, l, n, i) { var o = 0, j; for (j = 0; j < n.length - 1; j++) if (i <= n[j + 1]) { o = l[j] + (l[j + 1] - l[j]) * (i - n[j]) / (n[j + 1] - n[j]); return o; } return l[l.length - 1]; }
var WS = [0, 0.05, 0.14, 0.32, 0.52, 0.72, 0.88, 1], WTP = [1.6, 3.8, 5.6, 6.4, 5.2, 3, 1.5, 1], WBT = [1.2, 3.4, 5, 5.2, 3.8, 1.7, 0.9, 0.8];
var LX9 = new Float64Array(10);
function whale(k, S, K) {
  var N = 29, i, y, u, x, cy, inf = smooth01(K.u, 0.03, 0.42), h = 0.3 + 0.7 * inf, X = Math.round(K.x) + 14, tp, bt, c0, c1, f, q, a = kq(k, '#5a4cd0'), b = kq(k, '#8478f0'), d = kq(k, '#4038a4'), w = kq(k, '#fff4e0'), w2 = kq(k, '#d8c4dc'), e = kq(k, '#201c44'), y9 = kq(k, '#ffb838'), y8 = kq(k, '#f08038'), t = S.kp, tx, ty, wv, F;
  for (i = N; i >= 0; i--) { u = i / N; x = X - i; cy = K.y + (1 - inf) * 2 + inf * (-5.4 * u * u * u + Math.sin(t * 1.5 - u * 3) * u * u * 2.6 + (u - 0.35) * K.a * 6); tp = lerpq(0, WTP, WS, u) * h; bt = lerpq(0, WBT, WS, u) * h; c0 = Math.round(cy - tp); c1 = Math.round(cy + bt); if (i === N) { tx = x; ty = cy; } 
    for (y = c0; y <= c1; y++) { f = (y - cy) / (y > cy ? bt : tp); q = f < -0.55 ? b : f < 0.28 ? a : u < 0.66 ? ((c1 - y) & 1 ? w2 : w) : d; if (i % 8 === 7 && f < 0.28) q = f < -0.55 ? a : d; dot9(x, y, q); }
    if (i % 7 === 3) { LX9[i / 7 | 0] = x; LX9[5 + (i / 7 | 0)] = Math.round(cy - tp * 0.45); } }
  F = tf(tx + 1, ty, 0.1 - Math.sin(t * 1.5 - 3) * 0.18 * inf, 0.5 + 0.5 * inf); poly(F([1, -1, -3, -2, -8, -7, -6.4, -1, -2, 1]), b); poly(F([1, 0, -3, 0, -8, 3.4, -4, 2.8, 0, 1]), d);
  /* eye, side fin that paddles slowly */
  cy = K.y + (1 - inf) * 2; if (inf > 0.4) { y = Math.round(cy + (6 / N - 0.35) * K.a * 6); dot9(X - 6, y, e); dot9(X - 6, y - 1, w); dot9(X - 7, y, e); }
  wv = Math.sin(t * 1.3) * 1.8 * inf; F = tf(X - 11, cy + 2 * h, 0, 0.4 + 0.6 * inf); poly(F([0, -1, -4, 0, -9.5, 3.4 + wv * 0.7, -3.6, 3.4 + wv * 0.3]), y9); poly(F([-3.6, 3.4 + wv * 0.3, -9.5, 3.4 + wv * 0.7, -5, 1.8 + wv * 0.3]), y8);
  if (inf > 0.6) { string9(k, X - 3, cy + 4, X - 1, cy + 11, 0, 0.7); string9(k, X - 8, cy + 5, X - 1, cy + 11, 0, 0.7); }
  for (i = 0; i < 4; i++) lamp9(k, LX9[i], LX9[5 + i], inf, 5); K.tx = X - 1; K.ty = cy + 11 * inf;
}
var HD = ['..Y..Y....', '.YY.YY....', 'GGYRRRR...', 'GRRWKRRRY.', 'GRRRRRRRRR', 'YDRRRWTWT.', '.GDDD.....', '..GDDRRR..'];
var HDC = { Y: '#ffd040', G: '#28b888', R: '#f03c3c', D: '#b42850', W: '#fffaf0', K: '#241c40', T: '#ffc0a8' };
function dragon(k, S, K) {
  var N = 44, i, j, x, y, m9, lx = 0.5, ly = 0.5, u = K.u, H = S.hs, f, p, x0, y0, wv, w, q, st = S.w[11], ax, ay, hx, hy, fe, r = kq(k, '#f03c3c'), d = kq(k, '#b42850'), g = kq(k, '#ffd040'), o = kq(k, '#ff8430'), gr = kq(k, '#28b888'), am = 1.5 + 0.9 * (1 - Math.min(1, S.wn)), fr = S.kp * 3.1, sl = 0.92 + S.wn * 0.1, dr = (S.w[5] * 0.34 + S.w[9] * 0.1 + S.w[3] * 0.12) * u;
  for (i = N; i >= 0; i--) { p = i * 0.9 + S.hf; j = p | 0; f = p - j; j = (S.hi - j + 256) & 127; x0 = H[j * 2]; y0 = H[j * 2 + 1]; j = (j + 127) & 127; x0 += (H[j * 2] - x0) * f; y0 += (H[j * 2 + 1] - y0) * f;
    wv = Math.sin(fr - i * 0.27) * am * Math.min(1, i / 9) + Math.sin(fr * 0.43 - i * 0.12) * 1.3 * (i / N); ax = x0 - i * sl; ay = y0 + 1 + wv + dr * i;
    /* put away: laid to and fro in flat folds, its end left free to the storm */
    hx = 53 + 7.4 * Math.sin(i * 0.42 + 1.1); hy = 52.4 - i * 0.075; if (i > 26 && st > 0.01) { f = (i - 26) / 20; hx += (46 - f * 21 - hx) * st; hy += (49.5 - f * 3 + Math.sin(S.kp * 4 - i * 0.5) * 1.7 * f - hy) * st; }
    fe = smooth01(K.u * 1.5 - i / N * 0.5, 0, 1); x = hx + (ax - hx) * fe; y = hy + (ay - hy) * fe; w = i < 40 ? 2.1 - i * 0.034 : 0.9 + (i - 40) * 0.24; q = i > 39 ? (i > 43 ? g : gr) : (i / 5 | 0) & 1 ? o : r;
    X9[i * 2] = x; X9[i * 2 + 1] = y; m9 = i === N ? 1 : Math.min(12, Math.ceil(Math.max(Math.abs(x - lx), Math.abs(y - ly)))) || 1; for (j = 0; j < m9; j++) { ax = x + (lx - x) * j / m9; ay = y + (ly - y) * j / m9; for (f = -w; f <= w; f += 0.5) dot9(ax, ay + f, f > w * 0.3 && i < 40 ? d : q); } lx = x; ly = y; if (i % 5 === 2 && i < 38 && fe > 0.5) { dot9(x, y - w - 0.6, g); } }
  x = Math.round(lerp(59, K.x, smooth01(u, 0, 0.6))); y = Math.round(lerp(47, K.y, u)) - 3; for (j = 0; j < 8; j++) for (i = 0; i < 10; i++) { q = HD[j].charAt(i); if (q !== '.') dot9(x - 1 + i, y + j, kq(k, HDC[q])); }
  K.tx = x + 4; K.ty = y + 8; for (i = 4; i < 44; i += 8) lamp9(k, X9[i * 2], X9[i * 2 + 1], u, 5); lamp9(k, x + 4, y + 2, u, 6);
  if (S.w[5] + S.w[8] > 0.3 && u > 0.5) for (i = 0; i < 5; i++) { p = (k.t * 0.9 + i * 0.37) % 1; j = 44 - i * 9; dot9(X9[j * 2] - p * 1.5, X9[j * 2 + 1] + 2 + p * p * 12, k.r1, 0.9 * (1 - p)); }
}
var X9 = new Float32Array(100);
function history(k, S, fresh) { var K = S.k.D, i; if (fresh) for (i = 0; i < 128; i++) { S.hs[i * 2] = K.x; S.hs[i * 2 + 1] = K.y; } S.ha += k.dt; while (S.ha >= 0.05) { S.ha -= 0.05; S.hi = (S.hi + 1) & 127; S.hs[S.hi * 2] = K.x; S.hs[S.hi * 2 + 1] = K.y; } S.hf = S.ha / 0.05; }
var DC = [['#ff5468', '#c83058'], ['#ffc030', '#ec8428'], ['#30c8a8', '#188c98'], ['#ff8cc0', '#b85cb4']], DP = [0.49, 0.66, 0.83, 1];
var TP = new Float64Array(8);
function train(k, S, K) {
  var j, f, x, y, F, u = K.u, T = TIE.T, px9 = T[0], py9 = T[1], bx, by, w = Math.max(0.04, 1 - S.wn), s = k.t, ice = S.w[8]; if (u > 0.05) dot9(px9, py9, k.str);
  for (j = 0; j < 4; j++) { f = DP[j]; bx = T[0] + (K.x - T[0]) * f - 0; by = T[1] + (K.y - T[1]) * f; bx -= 4 * f * (1 - f) * (3 - w * 5); by += 4 * f * (1 - f) * (1 + w * 2.4) + Math.sin(S.kp * 1.5 - f * 5) * 0.8;
    if (u < 1) { bx = lerp(61 + j * 1.6, bx, u); by = lerp(50.5 - j * 1.1, by, u) + (j === 0 ? 0 : 0); }
    if (u > 0.12) string9(k, px9, py9, bx, by, w * 1.2, 0.85); px9 = bx; py9 = by; TP[j * 2] = bx; TP[j * 2 + 1] = by; }
  for (j = 0; j < 4; j++) { bx = TP[j * 2]; by = TP[j * 2 + 1];
    F = tf(bx, by, 0.32 * u + Math.sin(S.kp * 1.1 - j) * 0.14 * u + (1 - u) * 1.5, 1); poly(F([0, -5, 0, 5.4, -3.8, -0.8]), kq(k, DC[j][0])); poly(F([0, -5, 3.8, -0.8, 0, 5.4]), kq(k, DC[j][1]));
    if (u > 0.3) { F = F([0, 5.4]); for (x = 1; x < 6; x++) dot9(F[0] - x * 0.9, F[1] + 0.5 + Math.sin(S.kp * 4 - x + j) * 0.9, kq(k, DC[(j + 1) & 3][0])); if (ice > 0.3) { dot9(bx - 3, by + 3, k.wt); dot9(bx - 3, by + 4, k.wt, ice); dot9(bx + 3, by + 2, k.wt, ice); } }
    lamp9(k, bx, by, u, 6); }
}
/* the three that take turns on the winch; s = size, small when far */
function box9(k, S, x, y, a, s, u) {
  var f = tf(x, y, a + 0.3 * u, s * (0.86 + 0.24 * u)), c = kq(k, '#ffd23c'), c2 = kq(k, '#e88c30'), w = kq(k, '#fff4dc'), p = kq(k, '#d83c80'), st = kq(k, '#a86c50');
  poly(f([-4.8, -6, -4, -6, -4, 6, -4.8, 6]), st); poly(f([0.4, -5, 1.2, -5, 1.2, 7, 0.4, 7]), st); poly(f([4, -7, 4.8, -7, 4.8, 5, 4, 5]), st);
  poly(f([-5, -6, 1, -5, 1, -1, -5, -2]), c); poly(f([1, -5, 5, -7, 5, -3, 1, -1]), c2); poly(f([-5, 2, 1, 3, 1, 7, -5, 6]), w); poly(f([1, 3, 5, 1, 5, 5, 1, 7]), p);
  if (s > 0.9) { f = f([-4, -4, 4, -5, -4, 4, 4, 3]); for (a = 0; a < 8; a += 2) lamp9(k, f[a], f[a + 1], u, 6); }
}
function fish9(k, S, x, y, a, s, u) {
  var i, j, n = 36, L = 18 * s, b = -0.1 + a * 0.6, o = kq(k, '#ff8c30'), t1 = kq(k, '#18a8b0'), c = kq(k, '#fff2d8'), y9 = kq(k, '#ffd048'), e = kq(k, '#20284c'), q, w, v, dx, dy, ex, ey; if (u < 1) b = lerp(0, b, u); x += 8 * s;
  for (i = 0; i < n; i++) { v = i / (n - 1); a = b + Math.sin(S.kp * 3.2 - v * 4.4) * (0.1 + v * 0.5) * (0.2 + 0.7 * u); dx = -Math.cos(a); dy = -Math.sin(a); w = (v < 0.12 ? 1.8 + v * 13 : v < 0.72 ? 3.4 - (v - 0.12) * 3.8 : 1.1 + (v - 0.72) * 11.5) * s; for (j = -w; j <= w; j += 0.5) { if (v > 0.86 && Math.abs(j) < (v - 0.86) * 14 * s) continue; q = v < 0.24 || v > 0.74 ? t1 : j > w * 0.35 ? c : i % 8 < 3 ? y9 : o; dot9(x - dy * j, y - dx * j, q); } if (i === 5) { ex = x; ey = y - s; } if (i % 9 === 6 && s > 0.9) lamp9(k, x, y, u, 5); x += dx * L / n; y += dy * L / n; }
  if (s > 0.7) dot9(ex, ey, e);
}
function ray9(k, S, x, y, a, s, u) {
  var F = tf(x, y, a * 0.8, s), v = Math.sin(S.kp * 1.7) * 1.5 * u, c = kq(k, '#2cb488'), c2 = kq(k, '#1c7c80'), l = kq(k, '#a8f0a0'), y9 = kq(k, '#ffd850'), i, p, h = 0.42 + 0.58 * u;
  poly(F([7, 0, 3, -3.4 * h, -3, (-8.6 + v) * h, -3.4, -3 * h, -6, 0]), c); poly(F([7, 0, 3, 3.4 * h, -3, (8.6 + v) * h, -3.4, 3 * h, -6, 0]), c2); poly(F([6, 0, 2, -1.6 * h, -5, 0, 2, 1.4 * h]), l); p = F([7.6, -1.6, 7.6, 1.6, 1, -4 * h, 1, 4 * h]); for (i = 0; i < 8; i += 2) dot9(p[i], p[i + 1], i < 4 ? c : y9);
  for (i = 0; i < 13 * s; i++) { p = F([-6 - i / s, Math.sin(S.kp * 3 - i * 0.5) * (0.3 + i * 0.12) * u]); dot9(p[0], p[1], i % 6 < 3 ? y9 : c2); } if (s > 0.9) { p = F([-2, -6 * h, -2, 6 * h, 5, 0, -4, 0]); for (i = 0; i < 8; i += 2) lamp9(k, p[i], p[i + 1], u, 6); }
}
var XK = [box9, fish9, ray9];
function loose(k, S) {
  var L = S.lo, p, x, y, s, f; if (L.p >= 1) return; L.p = Math.min(1, L.p + k.dt / 13); p = L.p; s = 1 - smooth01(p, 0.1, 0.95) * 0.72; f = p * p * 0.45 + p * 0.55; x = lerp(L.x, -12, f); y = L.y - Math.sin(Math.min(1, p * 1.7) * PI) * 7 + p * 5 + Math.sin(p * 21) * 1.4 * (1 - p); XK[L.k](k, S, x, y, L.a + Math.sin(p * 17) * 0.6 * (1 - p) - p * 1.1 * Math.min(1, p * 5) * 0.4, s, 1);
}
/* the line of the broken kite sinks on to the grass and lies there until the next one lifts it */
function slackline(k, S, K) { var p = S.lo.p, f = smooth01(p, 0, 0.16), T = TIE.X; if (p < 1 && f < 1) string9(k, T[0], T[1], lerp(S.lo.x + 3, 75, f), lerp(S.lo.y, 50, f), 4 + 5 * f, 0.8); else string9(k, T[0], T[1] + 1, 74, 52, 7, 0.6); }
/* a line brought in: gathered into a long loop and hung on a peg of the shed */
var ROPE = ['.ab.', '.bb.', 'abab', 'abab', 'abab', 'abab', 'abab', '.ba.'];
function coil(k, x, y, v) { var i, j, q, n = Math.round(v * 8), a = nq(k, '#ffe0a0'), b = nq(k, '#cc9058'); for (j = 0; j < n; j++) for (i = 0; i < 4; i++) { q = ROPE[j].charAt(i); if (q !== '.') R9(x + i, y + j, 1, 1, q === 'a' ? a : b); } }
function coils(k, S) { var i, id, T; for (i = 0; i < 3; i++) { id = 'WDT'.charAt(i); T = TIE[id]; coil(k, T[2], T[3], 1 - smooth01(S.k[id].e, 0.1, 0.5)); } }
function stakes(k, S) { var a = nq(k, '#f0b880'), b = nq(k, '#a86454'), i, T, id; for (i = 0; i < 3; i++) { id = 'WDT'.charAt(i); T = TIE[id]; R9(T[0], T[1] - 1, 1, 4, a); R9(T[0] + 1, T[1] - 1, 1, 4, b); if (S.cov > 0.4) R9(T[0], T[1] - 2, 2, 1, k.sc); } }
function kites(k, S) {
  var i, id, K, T, sg, L, e; loose(k, S);
  for (i = 0; i < 4; i++) { id = KID[i]; K = S.k[id]; T = TIE[id]; X0 = K.u < 0.3 && !(id === 'D' && S.w[11] > 0.01) ? 45 : 0; X1 = K.u < 0.03 ? 71 : W; if (id === 'X') { if (K.hid > 0) Y1 = 53; XK[K.kd](k, S, K.x, K.y, K.a, 1, K.u); Y1 = H; K.tx = K.x + 3; K.ty = K.y + (K.kd ? 1 : 5); } else (id === 'T' ? train : id === 'W' ? whale : dragon)(k, S, K); X0 = 0; X1 = W;
    if (id === 'T') continue; if (id === 'X' && K.u < 0.1 && flies(S, 'X') && S.on < 3) { if (S.lo.p < 1 || K.u > 0 || K.hid > 0) { slackline(k, S, K); continue; } }
    /* drawn home on the shortening line, then coiled at the stake */
    e = smooth01(K.e, 0.04, 0.3); if (e < 0.02) continue; if (e > 0.98) e = 1; L = Math.abs(K.tx - T[0]) + Math.abs(K.ty - T[1]); sg = L * (id === 'D' ? 0.6 : 1) * (0.13 + 0.12 * S.w[8] + 0.26 * S.w[4] - Math.min(0.12, S.wn * 0.16)) * (1 - 0.8 * K.pull) + (1 - K.u) * 6; if (id === 'X') string9(k, T[0], T[1], lerp(T[0], K.tx, e), lerp(T[1], K.ty, e), sg * e); else string9(k, lerp(74, T[0], e), lerp(48, T[1], e), K.tx, K.ty, sg * e); }
}
/* what the light does under the kites: a soft shadow by day, coloured light through the cloth at sundown */
var KG = { W: ['#d88cf0', 12, 92], D: ['#ff5030', 13, 84], X: ['#ffc030', 6, 98], T: ['#ff60a0', 7, 114] };
function underkites(k, S, Q) {
  var i, id, K, x, y, a, v = k.sun, d = k.dw * (S.w[0] + S.w[2] + S.w[1] * 0.5), q, r, cx, cy, j, sh = mix(Q[13], '#282850', 0.2), g; if (v < 0.04 && d < 0.04) return;
  for (i = 0; i < 4; i++) { id = KID[i]; K = S.k[id]; if (K.u < 0.5) continue; g = KG[id]; r = g[1]; cx = g[2] + (K.x - AIR[id][0]) * 1.4 + (v > 0.04 ? 6 : 2); cy = [58, 55, 58, 60][i] + (K.y - AIR[id][1]) * 0.25; q = v > 0.04 ? C(g[0]) : sh; for (y = -2; y <= 2; y++) for (x = -r; x <= r; x++) { a = 1 - Math.sqrt(x * x / (r * r) + y * y / 6.5); if (a <= 0) continue; j = Math.round(cy) + y; if (cx + x < 78 || j < hill(cx + x) + 1) continue; dot9(cx + x, j, q, Math.min(1, a * 2) * (v > 0.04 ? 0.4 * v : 0.26 * d) * smooth01(K.u, 0.5, 1)); } }
}
/* ---------- what falls ---------- */
var RATE = [0, 0, 0, 0, 0, 0.36, 0.95, 0.5, 0.42, 0.46, 0, 0.7], KIND = [-1, -1, -1, -1, -1, 0, 1, 2, 3, 4, -1, 5], SLN = [-0.16, -0.02, -0.14, -0.2, -0.3, -0.85], VEL = [64, 104, 74, 50, 6.4, 92];
function land9(X) { var r = Math.random(), h; if (X > 42 && X < 74 && r < 0.62) return [36 + Math.random() * 6, 1]; h = hill(X); if (X > 24) return [h + Math.random() * (H - h), 1]; return [44 + Math.random() * 19, 0]; }
function pick9(S, q, warm) {
  var r = Math.random(), z = 0, m, L, X; q.k = -1; for (m = 0; m < 6; m++) { z += S.I[m]; if (r < z) { q.k = m; break; } } q.w = Math.random() * 0.8; if (q.k < 0) return; q.y = warm ? Math.random() * 60 : -2 - Math.random() * 26; q.s = SLN[q.k]; X = Math.random() * 128; L = land9(X); q.l = L[0]; q.g = L[1]; q.x = X - q.s * (q.l - q.y); q.b = 0; q.h = Math.random() * 6; q.v = VEL[q.k] * (0.85 + Math.random() * 0.3); if (q.y > q.l) q.y = q.l - 1; }
function fall(k, S, fresh) {
  var i, j, q, n = 170, A = S.dp, I = S.I, to, L, x, y, c1 = k.r1, c2 = k.r2, cs = k.wt, f, sum = 0, idle = 1;
  for (i = 0; i < 6; i++) { to = KIND[S.on] === i && S.ct > 2.8 ? RATE[S.on] : 0; I[i] = to > I[i] ? Math.min(to, I[i] + k.dt * (0.012 + I[i] * 0.45)) : Math.max(to, I[i] - k.dt * (0.02 + I[i] * 0.4)); sum += I[i]; }
  if (fresh) { for (i = 0; i < 6; i++) I[i] = KIND[S.on] === i ? RATE[S.on] : 0; for (i = 0; i < n; i++) { A.push({ k: -1, w: 0.01, f: i % 3 ? 1 : 0.7, x: 0.5, y: 0.5, s: 0.1, l: 0.5, g: 0, b: 0, h: 0.5, v: 0.5, vy: 0.5 }); pick9(S, A[i], 1); } }
  if (sum < 0.003 && !S.live) return; S.live = false;
  for (i = 0; i < n; i++) { q = A[i]; if (q.k < 0) { q.w -= k.dt; if (q.w < 0 && sum > 0.004) pick9(S, q, 0); continue; } S.live = true;
    if (q.b) { q.vy += 95 * k.dt; q.y += q.vy * k.dt; q.x += q.s * k.dt; if (q.y > q.l) { q.y = q.l; q.b++; q.vy = -14; if (q.b > 5) { q.k = -1; continue; } } dot9(q.x, q.y - 1, cs); dot9(q.x + 1, q.y - 1, cs); dot9(q.x, q.y, cs); dot9(q.x + 1, q.y, c2); continue; }
    q.y += q.v * k.dt; q.x += q.v * q.s * k.dt;
    if (q.y >= q.l) { if (q.k === 2 && q.g) { q.b = 1; q.vy = -16 - Math.random() * 12; q.s = Math.random() * 14 - 10; if (q.l < 43 && q.x < 78) { q.x < 52 || Math.random() < 0.3 ? (q.l = 57 + Math.random() * 5) : (q.l = 41 + Math.random()); q.s = -9 - Math.random() * 9; } continue; } if (q.k !== 4 && q.g && S.sp.length < 40) S.sp.push([q.x, q.l, 0.01]); pick9(S, q, 0); continue; }
    x = q.x; y = q.y; if (q.k === 4) { x = Math.round(x + Math.sin(k.t * 0.9 + q.h) * 1.8); y = Math.round(y); dot9(x, y, cs); if (q.f === 1) { dot9(x + 1, y, cs); dot9(x, y + 1, cs); dot9(x + 1, y + 1, c2); } continue; } if (q.k === 2) { dot9(x, y, cs); dot9(x + 1, y, cs); dot9(x, y + 1, cs); dot9(x + 1, y + 1, c2); continue; }
    if (q.k === 3) { if (i & 1) { dot9(x, y, cs); dot9(x + 1, y, cs); dot9(x, y + 1, c2); } else for (j = 0; j < 3; j++) dot9(x - j * q.s, y - j, c2, 0.9 - j * 0.2); continue; }
    L = (q.k === 1 ? 9 : q.k === 5 ? 6 : 4) - (q.f < 1 ? 2 : 0); for (j = 0; j < L; j++) dot9(x - j * q.s, y - j, j < 2 && q.f === 1 ? c1 : c2, (q.f < 1 ? 0.5 : 0.85) * (1 - j / L * 0.6)); }
  for (i = S.sp.length - 1; i >= 0; i--) { q = S.sp[i]; q[2] += k.dt * 3.6; f = q[2]; if (f > 1) { S.sp.splice(i, 1); continue; } dot9(q[0] - 1 - f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); dot9(q[0] + 1 + f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); }
}
/* water off the shed roof in thin broken streams, icicles, white stones lying */
function eaves(k, S) { var v = S.drp, i, p, x, y; if (v < 0.04) return; for (i = 0; i < 9; i++) { x = [41, 47, 50, 54, 58, 60, 64, 75, 41][i]; if (hsh(i * 3 + 1) > v * 1.3) continue; for (y = 0; y < (i && i < 7 ? 9 : 14); y++) { p = pn(y * 0.42 - k.t * 5 + i * 9, i, 64); if (p > 0.46 - v * 0.12) dot9(x, 43 + y, p > 0.7 ? k.r1 : k.r2, 0.85); } } }
function icicles(k, S) { var i, v = S.ic, l, j; if (v < 0.05) return; for (i = 0; i < 10; i++) { l = Math.round(v * (1 + hsh(i * 5) * 2.4)); for (j = 0; j < l; j++) R9([42, 45, 48, 50, 54, 59, 61, 65, 70, 73][i], 43 + j, 1, 1, j ? k.sc2 : k.wt); } }
/* hailstones that have landed roll and hop down the slope, over the sand into the bay, and lie in drifts against the shed */
function rollers(k, S) {
  var v = S.stn, i, x, y, p, d, h, j, a = k.wt, b = mix(k.sc2, '#5868a0', 0.25); if (v < 0.03) return;
  for (i = 0; i < 20; i++) { if (hsh(i * 11 + 4) > v) continue; p = (S.ro * (0.75 + hsh(i * 3) * 0.6) + hsh(i * 7) * 9) % 9 / 9; d = [2.5, 12, 5, 15, 8][i % 5] + hsh(i * 5) * 2; x = 128 - Math.pow(p, 1.35) * 118; if (d < 11 && x > 40 && x < 78) continue; y = hill(x) + d; if (y > 61) continue; h = Math.abs(Math.sin(x * 0.42 + i * 2)) * (1 + 1.6 * hsh(i * 13)); y -= h; x = Math.round(x); y = Math.round(y); R9(x, y, 2, 2, a); R9(x + 1, y + 1, 1, 1, b); if (h < 0.4) dot9(x + 2, y + 1, b, 0.6); }
  for (i = 0; i < 9; i++) { h = Math.round(v * (3.4 - i * 0.36 + hsh(i * 9) * 0.8)); for (j = 0; j < h; j++) dot9(74 + i, 57 - j, j === h - 1 ? a : k.sc2); }
}
function stones(k, S) { var i, v = S.stn, x, y; if (v < 0.03) return; for (i = 0; i < 36; i++) { if (hsh(i * 3 + 9) > v) continue; x = 26 + hsh(i * 7 + 2) * 100; y = hill(x) + 2 + hsh(i * 11) * 17; if (x > 42 && x < 78) y = Math.max(y, 57); if (y > 62) continue; R9(x | 0, y | 0, 2, 1, k.wt); if (i & 1) R9((x | 0) - 1, (y | 0) + 1, 4, 1, k.sc2); } }
/* fog: the bay is gone under white, and the kites climb into it out of sight */
var FNB = new Float32Array(CN);
function fognoise(k, S) { var x, y, t = k.t, z = S.fr < 3 ? 1 : 2; for (y = z === 1 ? 0 : S.fr >> 1 & 1; y < H; y += z) for (x = 0; x < W; x++) FNB[y * W + x] = pn(x * 0.042 + t * 0.11, y * 0.1 + t * 0.02, 64) * 0.7 + pn(x * 0.11 + t * 0.17, y * 0.24, 64) * 0.3; }
function whitesea(k, S, Q) { var v = S.fg, x, y, z, b, a, j, i, q = mix(Q[2], Q[6], 0.5); if (v < 0.02) return; fognoise(k, S);
  for (y = 20; y < H; y++) for (x = 0, i = y * W, j = i * 3; x < W; x++, i++, j += 3) { b = FNB[i]; a = GT[i] === 4 ? clamp((60 - x) / 40, 0, 1) * 0.55 : GT[i] === 5 ? 0.7 : 0.95 - clamp((y - 44) / 40, 0, 0.35); if (GT[i] === 4) a *= 1 - 0.7 * k.uW; a *= v * smooth01(y + (b - 0.5) * 10, 20, 37); z = (b - 0.5) * 24; fb[j] += (Math.min(254, q[0] + z) - fb[j]) * a; fb[j + 1] += (Math.min(254, q[1] + z) - fb[j + 1]) * a; fb[j + 2] += (Math.min(254, q[2] + z) - fb[j + 2]) * a; } }
function duskfog(u) { var x, y, j, a; for (y = 0; y < 56; y++) for (x = 0, j = y * W * 3; x < W; x++, j += 3) { a = 1 - Math.sqrt((x - 22) * (x - 22) * 0.35 + (y - 33) * (y - 33)) / 34; if (a > 0) { a = a * 0.8 * u; fb[j] += (255 - fb[j]) * a; fb[j + 1] += (238 - fb[j + 1]) * a; fb[j + 2] += (190 - fb[j + 2]) * a; } a = smooth01(x - y * 0.8, 20, 110) * 0.42 * u; fb[j] += (150 - fb[j]) * a; fb[j + 1] += (112 - fb[j + 1]) * a; fb[j + 2] += (150 - fb[j + 2]) * a; } }
function veil(k, S, Q) { var v = S.fg, x, y, a, b, i, j, q = mix(Q[1], Q[2], 0.5), z, u = v * k.uW; if (v < 0.02) return;
  /* the low sun is a wide gold glow in the evening fog, the sky away from it turns mauve */
  if (u > 0.02) duskfog(u); for (y = 0; y < 56; y++) for (x = 0, i = y * W, j = i * 3; x < W; x++, i++, j += 3) { b = FNB[i]; a = (y < 9 ? 0.9 : Math.max(0, 0.9 - (y - 9) * (0.024 + 0.008 * k.nW))) - clamp((b - 0.52) * 3.6, -0.05, 0.5) * clamp((y + 6) / 26, 0.3, 1); if (a <= 0.02) continue; a *= v * (1 - 0.3 * k.uW); z = (b - 0.5) * 16; fb[j] += (Math.min(254, q[0] + z) - fb[j]) * a; fb[j + 1] += (Math.min(254, q[1] + z) - fb[j + 1]) * a; fb[j + 2] += (Math.min(254, q[2] + z) - fb[j + 2]) * a; } }
/* torn grass on a hard wind */
function bits(k, S) { var L = S.lv, i, q, r = 4 * S.w[2] + 13 * S.w[11], c = [k.lf1, k.lf2]; if (Math.random() < r * k.dt && L.length < 26) L.push([80 + Math.random() * 50, 46 + Math.random() * 12, Math.random() * 6, Math.random()]); for (i = L.length - 1; i >= 0; i--) { q = L[i]; q[0] -= k.dt * (10 + S.wn * 38) * (0.7 + q[3] * 0.5); q[1] += k.dt * (-5 + Math.sin(k.t * 2 + q[2]) * 7); if (q[0] < -2 || q[1] > 65) { L.splice(i, 1); continue; } dot9(q[0], q[1], c[i & 1]); dot9(q[0] + 1, q[1] - (Math.sin(k.t * 5 + q[2]) > 0 ? 1 : 0), c[i & 1]); } }
/* surf thrown up under the headland in a storm: torn, pointed plumes blown to the left */
function plumes(k, S) {
  var v = smooth01(S.rg, 0.6, 0.95), n, p, i, h, x, j, m, w, e, b; if (v < 0.03) return;
  for (n = 0; n < 2; n++) for (i = 0; i < 4; i++) { p = ((k.t + n * 2.9 - i * 0.13) % 5.8) / 2.4; if (p <= 0 || p >= 1) continue; h = [5, 9.5, 6.5, 3.5][i] * (n ? 0.75 : 1) * Math.sin(p * PI) * v; b = [34, 12][n] - 5 + i * 3.1;
    for (j = 0; j < h; j++) { w = (1 - j / h) * 2.2 + hsh(i * 5 + j * 3 + n) * 0.9 - 0.3; x = b - j * (0.45 + p * 0.5); for (m = -w; m <= w; m += 0.7) dot9(x + m, 40 - j, m > w * 0.3 ? k.r2 : k.wt, 0.92 - 0.35 * j / h); }
    for (j = 0; j < 2; j++) { e = h + 1 + hsh(i + j * 9) * 3; dot9(b - e * (0.5 + p * 0.6) - j * 2, 40 - e + p * p * 5 * (j + 1), k.wt, 0.8 * (1 - p)); } }
}
var RQ = null;
function rainbow(k, S) { var a = S.bw, x, y, d; if (a < 0.02) return; if (!RQ) RQ = ['#ff6464', '#ffac48', '#fff080', '#68e8a0', '#58b4ff', '#b088f4'].map(C); for (y = 6; y < 50; y++) for (x = 20; x < W; x++) { d = Math.sqrt((x - 86) * (x - 86) + (y - 54) * (y - 54)); if (d < 48 && d >= 41) dot9(x, y, RQ[Math.min(5, (48 - d) / 7 * 6 | 0)], 0.58 * a * Math.min(1, (48 - d) * 1.2, (d - 40.4) * 1.2)); } }

/* ---------- the clockwork ---------- */
var COV = [0, 0, 0, 0, 0, 0, 0, 0.12, 0.4, 1, 0, 0], FWS = [0, 0, 0, 0, 0, 0.3, 1, 0, 0.35, 0, 0, 0.6], WET = [0, 0, 0, 0, 0, 0.45, 1, 0, 0.3, 0, 0, 0.7], WIN = [0.18, 0.24, 0.85, 0.14, 0.05, 0.16, 0.08, 0.34, 0.22, 0.1, 0.06, 1.3], LMP = [0, 0, 0, 0, 0.5, 0.8, 0.9, 0.3, 0.7, 0.2, 0.75, 1], DRP = [0, 0, 0, 0, 0, 0.4, 1, 0, 0.35, 0, 0, 0.7], ICE = [0, 0, 0, 0, 0, 0, 0, 0, 0.8, 1, 0, 0], CLR = [1, 0.8, 1, 0, 0, 0, 0, 0.8, 0, 0, 0.8, 0], SHD = [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], RGH = [0.12, 0.2, 0.72, 0.15, 0, 0.3, 0.4, 0.35, 0.4, 0.2, 0.1, 1];
function near(a, b, r) { return a + clamp(b - a, -r, r); }
function clock(k, S, on, fresh) {
  var i, e = 1 - Math.exp(-k.dt * 0.5), w = S.w, dt = k.dt, td, z = 0; for (i = 0; i < 12; i++) { S.v[i] += ((i === on ? 1 : 0) - S.v[i]) * e; w[i] += (S.v[i] - w[i]) * e; if (w[i] < 0.0015 && i !== on) w[i] = 0; z += w[i]; } for (i = 0; i < 12; i++) w[i] /= z;
  S.el += (k.el - S.el) * (1 - Math.exp(-dt * 0.35)); k.el = S.el; td = k.el > (S.td === 0 ? 0.32 : 0.4) ? 0 : k.el > (S.td === 2 ? -0.08 : -0.16) ? 1 : 2; if (td !== S.td) { S.td = td; S.ca = 0; }
  k.dw = clamp((k.el - 0.12) / 0.5, 0, 1); if (k.dw > 0.996) k.dw = 1; if (k.dw < 0.004) k.dw = 0; k.nW = k.dw > 0 ? 0 : 1 - clamp((k.el + 0.4) / 0.5, 0, 1); if (k.nW > 0.996) k.nW = 1; k.uW = 1 - k.dw - k.nW;
  function go(n, to, r, d) { if (fresh) S[n] = to; else if (S.ct > d) S[n] = near(S[n], to, r * dt); }
  go('cov', COV[on], 0.085, on > 6 && on < 10 ? 5 : 2.5); go('fw', FWS[on], 0.09, 4); go('wet9', WET[on], 0.1, 4); go('wn', WIN[on], 0.15, 0); go('rg', RGH[on], 0.09, 0); go('ic', ICE[on], 0.09, 5); go('drp', DRP[on], 0.12, 4); go('stn', on === 7 ? 1 : 0, on === 7 ? 0.12 : 0.09, on === 7 ? 5 : 1.5); go('fg', on === 4 ? 1 : 0, 0.13, 0.5);
  go('lamp', td > 0 ? 1 : LMP[on], 0.4, 2); go('klt', td === 2 ? 1 : 0, 0.5, 0);
  S.gp += dt * (0.12 + S.wn * 0.9); S.wp += dt * (0.55 + S.wn * 1.5); S.kp += dt * (0.8 + Math.min(1, S.wn)); S.sw += dt * (0.22 + S.rg * 0.9); S.am = 0.2 * Math.min(1, S.wn * 5) + S.wn * 1.7 * (0.75 + 0.35 * Math.sin(k.t * 0.6) + 0.14 * Math.sin(k.t * 1.3)); S.px -= dt * 4.6; if (S.px < 34) S.px += 66;
  S.ro += dt; S.gq += dt; if (S.gq > (S.wn > 0.6 ? 9 : 16)) S.gq = -0.3;
  for (i = 0; i < 12; i++) S.cx[i] += dt * CDF[i];
  k.sl = smooth01(w[8], 0.02, 0.6); k.clr = 0; k.shade = 0; for (i = 0; i < 12; i++) { k.clr += w[i] * CLR[i]; k.shade += w[i] * SHD[i]; } k.shade *= 1 - 0.4 * k.nW; k.sun = k.uW * k.clr * (1 - w[1] * 0.1); k.moon = k.nW * k.clr;
  /* the storm hides sun and moon from the moment it slides in until it is gone */
  STORMF.step(S.sf9, smooth01(w[10], 0.03, 0.9), k.t); i = 1 - smooth01(Math.max(w[10], S.sf9.on ? 1 - S.sf9.u : 0), 0.04, 0.5); k.sun *= i; k.moon *= i;
}
function palette9(k, S, Q) {
  var i, w = S.w, dull = 0, d = k.dw, u = k.uW, n = k.nW, g = w[6] * 0.5 + w[11] * 0.7 + w[5] * 0.3 + w[8] * 0.2, dp; for (i = 3; i < 12; i++) dull += w[i] * [0.1, 0.3, 0.2, 0.28, 0, 0.24, 0.05, 0.04, 0.28][i - 3]; k.tc = {}; k.kc = {}; k.wl = 0; k.G = []; k.M = [0.5, 0.5, 0.5]; k.A = [0.5, 0.5, 0.5];
  var MD = [1, 1, 1], MU = [0.98, 0.78, 0.7], MN = [0.5, 0.58, 0.8], AD = [0, 0, 0], AU = [8, 6, 16], AN = [14, 20, 36], hz = Q[2];
  for (i = 0; i < 3; i++) { k.M[i] = (MD[i] * d + MU[i] * u + MN[i] * n) * (1 - dull) * (1 - 0.12 * g); k.A[i] = AD[i] * d + AU[i] * u + AN[i] * n + (Q[4][i] * 0.5 + hz[i] * 0.42) * dull; }
  k.wt = T3(k, '#ffffff', '#fff0e4', '#d4e2ff'); k.sc = mix(T3(k, '#ffffff', '#ffe6dc', '#ccdcfa'), Q[2], w[8] * (0.45 - 0.33 * u)); k.sc2 = mix(T3(k, '#dfe8fa', '#d4b4cc', '#94a8dc'), Q[4], w[8] * (0.35 - 0.2 * u)); k.sc3 = mix(T3(k, '#b8c8e8', '#9088c0', '#6478b4'), Q[4], w[8] * 0.35); k.shq = mix(T3(k, '#5468a8', '#4c4888', '#182458'), Q[9], 0.35); k.pth = nq(k, '#ecd0a0'); k.str = T3(k, '#fffaf0', '#fff0c8', '#c4d0f4'); k.gq = mix(mix('#fff0c4', '#ffe8d8', u), '#e8e4ff', n); k.r1 = mix(nq(k, '#f4faff'), k.wt, 0.4); k.r2 = mix(nq(k, '#c4d4f0'), Q[5], 0.35); k.lf1 = nq(k, '#84cc5c'); k.lf2 = nq(k, '#e0d058');
  /* the bay takes the sky's colour far out and its own close to us */
  dp = mix(nq(k, '#1c98cc'), Q[1], 0.16 + dull * 0.9 + w[9] * 0.3); k.wf9 = mix(mix(Q[10], Q[2], 0.35), dp, 0.3); k.wn9 = mix(dp, Q[9], 0.22); k.wl9 = mix(Q[10], k.wt, 0.35); k.sand = mix(nq(k, '#f4dca8'), Q[4], dull * 0.6); k.gl1 = C('#ffe49c'); k.gl2 = C('#d8e8ff'); k.LQ = C('#fff0b0');
  k.kt = 0.75 * u * k.clr; k.klt = S.klt; k.kw = 0.12 * n * S.klt;
}
var FG = [5.4, 7, 6, 7.6, 5.2, 6.6, 5.8], FS = [[104, 9], [66, 6], [92, 16], [30, 8], [118, 12], [80, 7], [48, 10]];
function flash(k, S, on, fresh) {
  var w = S.w, p, lf; S.lnx -= k.dt; if (S.lnx < 0 && on === 11 && w[11] > 0.8) { S.li++; p = FS[S.li % 7]; S.lt = 1; S.lnx = FG[S.li % 7]; S.lx = p[0]; S.ly = p[1]; } S.lt = Math.max(0, S.lt - k.dt * 0.6);
  lf = Math.pow(Math.sin(S.lt * PI), 2) * (0.76 + 0.24 * Math.sin(S.lt * 11 + S.li)) * w[11] * 0.6; if (lf < 0.004) lf = 0; if (S.sf9.on) lf = Math.max(lf, S.sf9.flash * 0.9);
  if (on === 5 || on === 6 || on === 7 || on === 8) { S.wet = Math.min(10, S.wet + k.dt); S.bt = -1; } else if (on > 1 || k.dw < 0.6) { S.wet = 0; S.bt = -1; } else { if (S.wet >= 6) { S.bt = 0; S.hold = 74; } S.wet = 0; } if (S.bt >= 0) { S.bt += k.dt; if (S.bt > S.hold) S.bt = -1; } S.bw = clamp(S.bw + k.dt * (S.bt > 5 ? 0.17 : on < 2 && k.dw > 0.6 ? -0.1 : -0.3), 0, 1); return lf;
}
/* an edge of light on the side of the sun, the moon or the flash */
var LM = new Uint8Array(CN), LB = new Float32Array(CN * 3);
function rimmask() { var i, j, n = 63 * W; for (i = 18 * W, j = i * 3; i < n; i++, j += 3) LM[i] = Math.abs(fb[j] - LB[j]) + Math.abs(fb[j + 1] - LB[j + 1]) + Math.abs(fb[j + 2] - LB[j + 2]) > 34 ? 1 : 0; }
function rimlight(q, r) { var x, y, i, j; for (y = 19; y < 63; y++) for (x = 50; x < W - 1; x++) { i = y * W + x; if (!LM[i] || LM[i - 1] || !LM[i + 1]) continue; j = i * 3; fb[j] += (q[0] - fb[j]) * r; fb[j + 1] += (q[1] - fb[j + 1]) * r; fb[j + 2] += (q[2] - fb[j + 2]) * r; } }
function objects(k, S, Q) {
  var i, id, K, v; fence(k, S); shedback(k, S); stones(k, S);
  kites(k, S); lantern(k, S); shedfront(k, S); coils(k, S); winch(k, S); stakes(k, S); rollers(k, S); icicles(k, S);
}
W3.add({ id: 'kitehill', name: 'Kite Hill', how: 'A kite festival ground on a green hill above the sea, before anyone has come. Big kites of cloth fly by themselves, each tied to a stake: a whale, a dragon with a long tail, a ladder of diamonds, and a box kite, a fish or a ray on an old wooden winch. The wind comes from the right and blows out over the bay; a gust runs down the grass and all kites dip and climb together. The dragon loops, the kite on the winch tears loose and sails out to sea, and the next one rises. Cloud presses them low; in fog one or two hang lazily on slack lines. Rain brings them down one by one into an open shed; hail has them all inside while stones hop on the roof and roll down the slope; snow leaves one bright kite. In thunder and storm none flies. At dusk the sun shines through the cloth, by night the kites carry small steady lights', ev: [],
  draw: function (c, o) {
    var k = wk(c, o), S = c.st.kh9, on = o.page && IX[o.page] !== undefined ? IX[o.page] : k.storm ? 11 : k.snow ? 9 : k.rain ? 5 : k.cloudy ? 3 : o.wind >= 20 ? 2 : 0, fresh = !S, i, w, Q, lf, v; place(); skies9();
    if (fresh) { S = c.st.kh9 = { on: on, td: k.el > 0.36 ? 0 : k.el > -0.12 ? 1 : 2, w: new Float64Array(12), v: new Float64Array(12), ct: 99, ca: 99, el: k.el, k: {}, I: new Float64Array(6), dp: [], sp: [], lv: [], cx: new Float64Array(12), cov: 1e-9, fw: 1e-9, wet9: 1e-9, wn: 1e-9, rg: 1e-9, ic: 1e-9, drp: 1e-9, stn: 1e-9, fg: 1e-9, lamp: 1e-9, klt: 1e-9, gp: 0.5, wp: 0.5, kp: 0.5, sw: 0.5, gq: -3.5, am: 0.1, px: 88.5, lt: 1e-9, lnx: 2.5, li: 0, lx: 63.5, ly: 13.5, wet: 1e-9, bt: -1 - 1e-9, bw: 1e-9, hold: 74, fr: 0, live: true, wh: 0.3, ro: 0.5, hs: new Float32Array(256), hi: 0, hf: 1e-9, ha: 1e-9, lo: { p: 1 + 1e-9, k: 0, x: 0.5, y: 0.5, a: 0.01 }, bo: [[18.5, 41, 1, 3], [36.5, 43, 4, 5], [88.5, 41, 2, 4], [112.5, 40, 6, 3]], kb: new Float32Array(CN * 3) }; S.sf9 = STORMF.make({ id: 'kitehill', storm: 0, x0: 0, x1: 128, y0: 0, y1: 39, top: 1, base: 27, ground: 39, size: 'wide', free: [58, 122], light: -1, from: 1 }); S.w[on] = S.v[on] = 1; for (i = 0; i < 4; i++) S.k[KID[i]] = { x: 60.5, y: 20.5, a: 0.01, e: 1e-9, u: 1e-9, to: 0, dl: 1e-9, kd: 0, fl: 1e-9, wt: 1e-9, hid: 1e-9, pull: 1e-9, ox: 1e-9, oy: 1e-9, tx: 60.5, ty: 20.5 }; }
    if (S.on !== on) { S.on = on; S.ct = 0; S.ca = 0; } S.ct += k.dt; S.ca += k.dt; S.fr++;
    clock(k, S, on, fresh); w = S.w; Q = tints(k, w); palette9(k, S, Q); lf = flash(k, S, on, fresh);
    v = S.k.X.y; for (i = 0; i < 4; i++) kitestep(k, S, KID[i], i, fresh); history(k, S, fresh); if (!fresh) { if (S.k.X.u > 0.02) S.wh += clamp((v - S.k.X.y) * 0.35, -0.25, 0.25); if (on === 7 && S.k.X.e > 0.02) S.wh -= k.dt * 5; }
    /* sky and bay one frame, the hill the next */
    if (fresh || S.fr & 1) { if (!fresh) fb.set(S.kb); skyfill(k, S, Q); starry(k, S); lights9(k, S, Q); clouds(k, S, Q, on === 11 || w[11] > 0.3 ? lf : 0); front9(k, S, Q); rainbow(k, S); bay(k, S, Q); hamlet9(k, S, Q); if (fresh) meadow(k, S, Q); S.kb.set(fb); } else { fb.set(S.kb); meadow(k, S, Q); S.kb.set(fb); }
    crests(k, S); sails(k, S, on, fresh); plumes(k, S); if (S.fg > 0.02) whitesea(k, S, Q); underkites(k, S, Q); brow(k, S, Q); LB.set(fb);
    objects(k, S, Q);
    v = Math.max(k.sun, k.moon * 0.6); if (v > 0.03 || lf > 0.03) { rimmask(); if (v > 0.03) rimlight(k.sun > 0.02 ? C('#ffd884') : C('#c8dcff'), (k.sun > 0.02 ? 0.5 : 0.3) * Math.min(1, v * 1.4)); if (lf > 0.03) rimlight(k.gq, 0.85 * lf); }
    eaves(k, S); if (S.fg > 0.02) veil(k, S, Q);
    v = S.lamp * (1 - k.dw * 0.75); if (v > 0.03) { k.G.push([66, 47, 15, '#ffb050', 0.5 * v]); k.G.push([62, 55, 13, '#ffa040', 0.22 * v]); }
    for (i = 0; i < k.G.length; i++) { v = k.G[i]; if (v[4] > 0.02) halo(v[0], v[1], v[2], v[3], v[4]); }
    bits(k, S); tufts(k, S, Q); fall(k, S, fresh);
  } });
