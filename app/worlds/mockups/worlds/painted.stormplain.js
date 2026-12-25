/* Storm Plain: an immense sky over the prairie, seen from a slight rise. Nobody about. A straight dirt road and a line of telegraph poles run to the edge of the world; a grain
   elevator and a freight train far off, a red barn with a silver silo and a many-bladed wind pump on the right, a leaning fence and tall grass in front.
   Weather always comes from the left (west). The sun sets, and the moon stands, on the left. Every weather is a different great sky. */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
function sp(s) { return s.split(' ').map(C); }
/* sky top, middle, low | cloud deep, shade, light, crest | far land | grass light, middle, dark | water */
var PAL = [[
  '#1c6ce0 #58b0f4 #d4f0f8 #8cb8ec #b8d8f6 #e4f2fc #ffffff #88b8d8 #ffe486 #b4d864 #54b07c #6cc4f4',
  '#3080d8 #78bcf0 #f4f4e4 #7088cc #a4b8e8 #e6ecfa #fffbf0 #8cacd4 #fce07c #a0d068 #409c80 #8cccf0',
  '#0c9cc0 #58d0d8 #e8fce0 #6cb8cc #a4dce0 #e4f8f4 #ffffff #74c0c4 #fff090 #c4e064 #48b07c #98f0ec',
  '#98a8c4 #b4c0d0 #f6ead4 #7c8cb0 #a0aec8 #c4cede #e4e8ee #98a8c0 #e4d898 #acc48c #70a090 #c8d8e4',
  '#6cb0e4 #a8d4ee #fff0d4 #bcd0dc #d4e2ea #eef4f2 #fffdf4 #b4d0dc #ecdc98 #b4d08c #7cb098 #dceaec',
  '#5c80a0 #7c9cb4 #e4e0c8 #48688c #6484a2 #88a4b8 #b0c4cc #6c90a8 #ccd47c #78b880 #348478 #a8c8dc',
  '#50508c #6c6ca0 #a4a4c4 #44447c #5c5c94 #7c7cac #a0a0c4 #6c70a0 #a0b48c #5c908c #386478 #b4b8d8',
  '#1c7c74 #54b48c #e4f4ac #285c68 #4c8c8c #9cd0b8 #f0fce4 #64a898 #d8e480 #74c070 #30846c #a8ecd4',
  '#848c98 #a0a8ac #dcd8cc #5c6878 #7c8894 #a0aab0 #ccd0cc #8c9aa4 #c8c4a0 #94ac98 #64848c #a8b8c0',
  '#94acdc #b4c8ea #e8ecf8 #98aedc #b4c6e8 #d0dcf4 #ecf2fc #b0c0e0 #dcd4b4 #a0bcac #7098a4 #90b4e0',
  '#4484b8 #98c8d0 #fff0b4 #6c78b0 #a0a4d0 #dcd4e4 #fff6e4 #88a4bc #fce078 #b0cc68 #50947c #e0ecd4',
  '#50687c #a0ac8c #fce488 #2c3c5c #445878 #64809a #94acb0 #648490 #ccc870 #6ca474 #30706c #c4d4b0'
], [
  '#2c5890 #dc9c88 #ffe08c #a85c80 #e07c74 #ffb464 #fff0a8 #7c6890 #fcc45c #c08c60 #4c6480 #ffd488',
  '#186c8c #78b8a8 #ffe8a0 #5c4880 #b8586c #ff8c54 #ffd884 #4c7c8c #f4c864 #a49458 #34686c #fce0a0',
  '#50409c #d4609c #ffb074 #8c3c8c #e05c8c #ff9c84 #ffe0a8 #80487c #fca86c #b06880 #503c7c #ffb494',
  '#506480 #6c84a0 #ffb870 #485c7c #64789c #a08ca0 #ffa870 #506888 #c4a87c #788c84 #40607c #b8b4b0',
  '#4c6ca0 #c89ca8 #ffd890 #947c94 #c094a0 #e8b49c #ffdca8 #a888a0 #e4b484 #b08c88 #746c88 #f0c4a0',
  '#30506c #4c7084 #f0a464 #284460 #3c5c74 #6c8088 #d89c74 #3c6078 #a4a470 #547c70 #245060 #a8a8a0',
  '#3c3468 #504880 #ac84a0 #302858 #443c70 #5c5488 #8478a0 #484478 #7c8480 #4c6078 #28405c #8c88b4',
  '#145464 #4c9c84 #f8e478 #3c4c74 #7c6890 #d88c88 #ffd89c #447c78 #e0cc64 #70a070 #205c5c #f0e098',
  '#4c5464 #687078 #d0a890 #3c4454 #545c68 #787c84 #b89c90 #545f6c #a49888 #6c7874 #40505f #9c9898',
  '#30488c #6c7cbc #f4b4b4 #3c5090 #5c6ca8 #9490c4 #e8b4c0 #6070a8 #a490a4 #6c7898 #445888 #e0b0bc',
  '#28345c #6c5878 #f0a060 #403868 #7c4c74 #c86c68 #ffb47c #504868 #dca45c #7c7c68 #2c4c60 #e8ac78',
  '#304858 #8c7460 #ff9448 #182838 #2c4454 #54606c #c88060 #345058 #a08c5c #486c5c #1c4450 #c09068'
], [
  '#081448 #143078 #4478b8 #244480 #4068a4 #7ca4d4 #c0dcf8 #284c84 #7cb4b4 #346c8c #143c64 #a8d0f4',
  '#142850 #2c5480 #80a8b8 #1c3864 #3c6494 #84acd0 #d4ecfc #305880 #88bcac #387084 #143858 #b0d8ec',
  '#083c5c #147488 #70c4b4 #185c74 #3c98a0 #8cd8cc #d4fcec #1c6078 #8cd0a0 #348478 #0c4454 #a0ecdc',
  '#2c3854 #445470 #8898a8 #28344e #3c4a64 #586a84 #8c9cb0 #38485f #7c9890 #486470 #28405c #8ca0b4',
  '#183468 #3c64a0 #90b0cc #40547a #6c88b0 #90acc8 #bcd4e4 #486898 #90aca4 #5c7c8c #3c5878 #a0b4c4',
  '#183450 #2c5068 #789c98 #14304c #244660 #3c6078 #648490 #24485f #60948c #2c6070 #143c54 #7ca4b4',
  '#242050 #383470 #6c6c9c #201c48 #302c60 #48447c #6c6898 #302f68 #507880 #30506c #1c3050 #7480ac',
  '#08343c #1c7068 #8cc89c #14404c #30706c #7cb8a0 #d4f4d8 #205c5c #84c090 #30786c #0c4448 #a4dcc4',
  '#303844 #4c5660 #909894 #28303c #3c464f #586268 #808888 #3c4650 #788884 #4c6068 #303f4c #808c94',
  '#1c2c70 #3c549c #90a4d4 #20306c #344c8c #5474b0 #8ca8d8 #3c5498 #8098bc #547498 #345080 #8cb0e8',
  '#141840 #302c60 #785c8c #242048 #403870 #74609c #b094b8 #302f5c #78988c #3c586c #182848 #8c84b0',
  '#183038 #38645c #88a878 #0a1826 #183040 #30505c #5c7c6c #1c3c48 #5c8070 #24544f #0c3038 #6c9488'
]].map(function (L) { return L.map(sp); });
var CN = W * H, HZ = 45, CW = 256, CH = 45;
var NV = (function () { var a = new Float32Array(4096), i; for (i = 0; i < 4096; i++) a[i] = hsh(i * 2.17 + 41); return a; })();
/* smooth noise that repeats every p cells across */
function pn(x, y, p) { var i = Math.floor(x), j = Math.floor(y), f = x - i, g = y - j, a, b, u, v; f = f * f * (3 - 2 * f); g = g * g * (3 - 2 * g); i = ((i % p) + p) % p; a = (i + 1) % p; b = ((j + 1) & 63) << 6; j = (j & 63) << 6; u = NV[j + i]; v = NV[b + i]; u += (NV[j + a] - u) * f; v += (NV[b + a] - v) * f; return u + (v - u) * g; }
function n2(x, y) { return pn(x, y, 64); }

/* ---------- cloud maps: thickness (below 0 is open sky) and one tone for each hour's light ---------- */
var CA = [], CB = [];
function cmap() { return { d: new Float32Array(CW * CH).fill(-1), v: [new Float32Array(CW * CH).fill(0.5), new Float32Array(CW * CH).fill(0.5), new Float32Array(CW * CH).fill(0.5)] }; }
function put(m, x, y, d, a, b, c) { if (y < 0 || y >= CH) return; var i = y * CW + (((x % CW) + CW) % CW); if (d <= m.d[i]) return; m.d[i] = Math.min(1, d); m.v[0][i] = clamp(a, 0.02, 0.99); m.v[1][i] = clamp(b, 0.02, 0.99); m.v[2][i] = clamp(c === undefined ? a : c, 0.02, 0.99); }
/* one standing cloud from a few masses [x, y, half width, half height] over a level base. The whole body has one lit side; the swellings only push the border of each tone in and out */
var LIT = [[-0.62, -0.72], [-0.7, 0.5], [-0.72, -0.5]];
function mass(m, L, base, sd, A, dk) {
  var x0 = 999, x1 = -999, y0 = 99, i, j, w, h, x, y, X, Y, a, b, d, s, q, D, Z, n, g = 3;
  L.forEach(function (p) { x0 = Math.min(x0, p[0] - p[2]); x1 = Math.max(x1, p[0] + p[2]); y0 = Math.min(y0, p[1] - p[3]); }); var cx = (x0 + x1) / 2, hw = (x1 - x0) / 2, top = Math.max(y0, -4); x0 = Math.floor(x0 - 5); x1 = Math.ceil(x1 + 5); y0 = Math.floor(y0 - 4); w = x1 - x0 + 1; h = base + 3 - y0; D = new Float32Array(w * h); Z = new Float32Array(w * h);
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) {
    var u = x + x0, v = y + y0, wa = n2(u * 0.12 + 3 + sd, v * 0.13 + 9) - 0.5, wb = n2(u * 0.12 + 40 + sd, v * 0.13 + 19) - 0.5, wc = n2(u * 0.34 + 11 + sd, v * 0.36 + 5) - 0.5, wd = n2(u * 0.62 + sd, v * 0.62 + 31) - 0.5; X = u + (wa * 6 + wc * 2.6 + wd) * A; Y = v + (wb * 4.4 + wc * 2 + wd) * A; d = -9; s = 0;
    for (i = 0; i < L.length; i++) { a = (X - L[i][0]) / L[i][2]; b = (Y - L[i][1]) / L[i][3]; q = (1 - Math.sqrt(a * a + b * b)) * Math.min(L[i][2], L[i][3] * 1.3); if (q > d) { s = d; d = q; } else if (q > s) s = q; }
    if (s > 0 && d > 0) d += Math.min(d, s) * 0.25; var b1 = n2(u * 0.2 + 21 + sd, v * 0.21 + 3) - 0.5; b1 = Math.sqrt(b1 * b1 * 4 + 0.02); d += (b1 * 2.6 - 1) * A * 0.8; Z[y * w + x] = Math.sqrt(Math.max(0, d) * 16); D[y * w + x] = Math.min(d, (base - v + (n2(u * 0.11 + sd, 3) - 0.5) * 0.9) * 1.2); }
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { n = y * w + x; d = D[n]; if (d < -2.4) continue; var gx = (Z[y * w + Math.min(w - 1, x + g)] - Z[y * w + Math.max(0, x - g)]) * 0.1, gy = (Z[Math.min(h - 1, y + g) * w + x] - Z[Math.max(0, y - g) * w + x]) * 0.1, r = Math.sqrt(1 + gx * gx + gy * gy), o = []; u = x + x0; v = y + y0; q = clamp((v - top) / Math.max(3, base - top), 0, 1); a = (u - cx) / hw; b = (n2(u * 0.15 + 50 + sd, v * 0.18) - 0.5) * 0.2;
    for (j = 0; j < 3; j++) { s = (gx * -LIT[j][0] + gy * -LIT[j][1]) / r; o[j] = j === 1 ? 0.42 + s * 0.3 - a * 0.26 + b + (q - 0.5) * 0.2 : 0.72 + s * 0.32 - a * 0.17 + b - (q - 0.3) * dk; }
    if (base - v < Math.max(1.2, (base - top) * 0.13)) { o[0] = Math.min(o[0], 0.1); o[2] = Math.min(o[2], 0.1); o[1] = Math.max(o[1], 0.7 - a * 0.25); } put(m, u, v, Math.max(-0.94, d), o[0], o[1], o[2]); }
  return m;
}
/* a closed sky: f gives thickness, day tone, evening tone, night tone */
function sheet(f) { var m = cmap(), x, y, q; for (y = 0; y < CH; y++) for (x = 0; x < CW; x++) { q = f(x, y); put(m, x, y, q[0], q[1], q[2] === undefined ? q[1] : q[2], q[3]); } return m; }
/* a mare's tail: a bright curved head, combed out by the high wind into long strands that lift away behind it (head at x0, y0; strands run left) */
function tail(m, x0, y0, len, rise, wid, sd, hk) {
  var x, y, s, ax, w, n, d, a, t; for (x = Math.floor(x0 - len); x <= x0 + 4; x++) for (y = 0; y < CH; y++) { s = (x0 - x) / len; if (s < -0.04) continue; s = Math.max(0, s); ax = y0 - rise * Math.pow(s, 1.5) + (hk === undefined ? 5 : hk) * Math.pow(Math.max(0, 0.1 - s) * 10, 2); w = wid * (0.3 + 0.9 * Math.pow(s, 0.6)) * (1 - 0.35 * s); n = (y - ax) / w; if (Math.abs(n) > 1.4) continue;
    a = n2(n * 2.6 + sd, s * 2.2 + sd) * 0.6 + n2(n * 5.2 + sd * 3, s * 3 + 7) * 0.4; d = (1 - Math.abs(n)) * 1.5 + (a - 0.42 - s * 0.36) * 3.6 - Math.max(0, s - 0.72) * 5 - (hk === 0 ? Math.max(0, 0.2 - s) * 9 : 0); t = 0.98 - s * 0.55 - Math.max(0, n) * 0.3 + (a - 0.5) * 0.5; put(m, x, y, d * 1.4, t, t * 0.9 + Math.max(0, n) * 0.4, t); }
}
/* a long cloud drawn out by the wind: blunt lit front on the left, flat below, frayed far down the wind */
function drawn(m, x0, y0, len, h, sd) {
  var x, y, s, t, u, d, a, b, q; for (x = x0 - 3; x <= x0 + len; x++) for (y = Math.max(0, y0 - h - 3); y <= y0 + 3; y++) { s = clamp((x - x0) / len, 0, 1); a = n2(x * 0.07 + sd, y * 0.42 + sd) * 0.6 + n2(x * 0.16 + sd, y * 0.8) * 0.4 - 0.5; b = n2(x * 0.14 + sd * 2, 7) - 0.5; t = h * Math.pow(Math.min(1, s * 4.5 + 0.1), 0.75) * Math.pow(1 - s, 1.15) * (1.1 + b * 0.35 + (n2(x * 0.3 + sd, 17) - 0.5) * 0.3); u = y0 - y - s * h * 0.25; d = Math.min(t - u, u * 1.2 + 1) + a * (1.2 + s * 9) - Math.max(0, s - 0.75) * 6; q = clamp(u / Math.max(1, t), 0, 1);
    put(m, x, y, d, 0.3 + q * 0.62 - s * 0.34 + a * 0.35 + (s < 0.12 ? 0.12 : 0), 0.86 - q * 0.4 - s * 0.5 + a * 0.4); }
}
function sky0() {
  if (CA.length) return; var m, P = 256, i;
  /* clear: high mares' tails */
  m = cmap(); tail(m, 124, 21, 96, 17, 6.5, 3); tail(m, 74, 31, 62, 10, 4.2, 9); tail(m, 126, 37, 50, 6, 3, 15); tail(m, 214, 26, 74, 16, 6, 21); tail(m, 236, 38, 46, 7, 3, 27); CA[0] = m;
  /* partly: fair-weather heaps with level bases, rank behind rank to the edge of the world, each smaller than the last */
  m = cmap(); mass(m, [[84, 11, 13, 9], [97, 14, 14, 8], [72, 16, 12, 6], [112, 18, 12, 5], [90, 19, 26, 6]], 22, 4, 1, 0.34); mass(m, [[186, 11, 11, 6], [198, 14, 14, 6], [176, 16, 12, 4.4]], 19, 21, 1, 0.34); mass(m, [[238, 13, 8, 4], [246, 15, 8, 3]], 18, 33, 0.7, 0.34); mass(m, [[24, 12, 10, 6], [35, 15, 10, 5], [15, 16, 9, 3.6]], 20, 47, 0.9, 0.34); CA[1] = m;
  m = cmap(); [[22, 27.5, 9, 4.4, 1], [88, 28.4, 10, 3.6, 2], [132, 27.4, 11, 5, 3], [188, 28.5, 9, 3.4, 4], [226, 27.6, 11, 4.4, 5]].forEach(function (q) { mass(m, [[q[0], q[1], q[2] * 0.6, q[3]], [q[0] + q[2] * 0.5, q[1] + 1.6, q[2] * 0.6, q[3] * 0.66], [q[0] - q[2] * 0.5, q[1] + 2, q[2] * 0.6, q[3] * 0.5]], 31, q[4] * 7, 0.6, 0.34); });
  [[8, 6], [40, 8], [66, 5], [101, 7], [120, 5], [150, 8], [176, 6], [205, 8], [240, 6]].forEach(function (q, j) { mass(m, [[q[0], 35, q[1] * 0.7, 2.2], [q[0] + q[1] * 0.5, 35.6, q[1] * 0.6, 1.5]], 37, j * 5 + 50, 0.3, 0.3); });
  for (i = 0; i < 17; i++) for (var j = 0, w = 2 + hsh(i * 3) * 2.6, X = Math.round(i * 15 + hsh(i) * 7); j < w * 2; j++) { put(m, X + j, 41, 1, 0.3, 0.7, 0.3); if (j > 0 && j < w * 1.6) put(m, X + j, 40, 1, 0.85 - j / w * 0.2, 0.5, 0.8); } CB[1] = m;
  /* windy: a few long clouds drawn out by the gale */
  m = cmap(); [[34, 17, 92, 11, 1], [4, 29, 58, 7, 2], [78, 35, 66, 6, 3], [146, 18, 96, 12, 4], [170, 33, 70, 7, 5], [40, 40, 40, 3, 6], [250, 40, 34, 3, 7]].forEach(function (q) { drawn(m, q[0], q[1], q[2], q[3], q[4] * 11); }); CA[2] = m;
  /* cloudy: a low deck in long rolls that draw together toward the bright edge of the world */
  CA[3] = sheet(function (x, y) { var u = 46 / (56 - y), w = (pn(x * 4 / P, 2, 4) - 0.5) * 1.5 + (pn(x * 14 / P, y * 0.1 + 4, 14) - 0.5) * 0.7 + (pn(x * 44 / P, y * 0.4, 44) - 0.5) * 0.36, s = u * 2.1 + w * 0.6 + 0.3, f = s - Math.floor(s), t = f < 0.42 ? smooth01(f, 0, 0.42) : 1 - Math.pow((f - 0.42) / 0.58, 1.3), l = y / CH; return [clamp((41 - y + (pn(x * 12 / P, 3, 12) - 0.5) * 5) * 0.5, -0.9, 1), Math.min(0.04 + t * 0.72 + l * 0.2, y < 16 ? 0.79 : 0.99), 0.04 + t * (0.4 + 0.7 * l * l), 0.06 + t * 0.7]; });
  /* fog: open sky above, only a breath of high cloud */
  m = cmap(); tail(m, 104, 19, 84, 8, 5.4, 43, 0); tail(m, 226, 16, 84, 9, 5.4, 51, 0); CA[4] = m;
  /* rain: a low ceiling with a torn hem */
  CA[5] = sheet(function (x, y) { var hem = 16 + (pn(x * 7 / P, 2, 7) - 0.5) * 10 + (pn(x * 23 / P, 5, 23) - 0.5) * 5 + (pn(x * 64 / P, 9, 64) - 0.5) * 2, a = pn((x + y) * 5 / P + 3, y * 0.11, 5) * 0.66 + pn((x + y * 2) * 15 / P, y * 0.24, 15) * 0.34, q = hem - y, t = 0.42 + (a - 0.5) * 1.1 - 0.34 * (1 - smooth01(q, 0, 6)); return [q, t, t + 0.55 * (1 - smooth01(q, -1, 2.4))]; });
  /* downpour: one black-violet lid that comes down as water */
  CA[6] = sheet(function (x, y) { var hem = 12 + (pn(x * 4 / P, 2, 4) - 0.5) * 9 + (pn(x * 19 / P, 5, 19) - 0.5) * 4, a = pn(x * 6 / P, y * 0.16 + 3, 6), b = pn((x + y * 0.1) * 15 / P + 2, y * 0.02 + 8, 15), c = pn((x + y * 0.1) * 40 / P + 2, y * 0.02 + 3, 40), q = smooth01(y, hem - 1, hem + 2); return [1, (0.14 + (a - 0.5) * 0.5) * (1 - q) + q * (0.44 + (b - 0.5) * 0.4 + (c - 0.5) * 0.5 + 0.04 * smooth01(y, 26, 44))]; });
  /* hail: one great cloud climbing out of the picture; under its slate base the sky is green */
  m = cmap(); mass(m, [[70, 2, 30, 15], [98, 4, 26, 14], [46, 9, 20, 9], [116, 12, 17, 8], [80, 15, 42, 8]], 22, 61, 1, 0.5); mass(m, [[196, 2, 26, 13], [222, 8, 18, 9], [176, 12, 17, 6]], 19, 77, 1, 0.5); CA[7] = m;
  /* sleet: steel lid, and torn scud racing under it */
  CA[8] = sheet(function (x, y) { var a = pn(x * 3 / P + 1, y * 0.12, 3) * 0.7 + pn(x * 9 / P, y * 0.3, 9) * 0.3, t = 0.56 + (a - 0.5) * 0.7 + y / CH * 0.14; if (y > 20) t = Math.min(t, 0.79); return [clamp((43 - y) * 0.3, -0.9, 1), t, t * 0.8 + 0.4 * smooth01(y, 28, 42)]; });
  m = cmap(); [[10, 13, 50, 8, 1], [84, 20, 62, 9, 2], [150, 12, 56, 7, 3], [206, 24, 48, 7, 4], [36, 33, 44, 5, 5], [168, 35, 40, 4, 6]].forEach(function (q) { drawn(m, q[0], q[1], q[2], q[3], q[4] * 17 + 5); }); for (i = 0; i < CW * CH; i++) for (j = 0; j < 3; j++) m.v[j][i] = clamp(m.v[j][i] * 0.55 - 0.08, 0.02, 0.5); CB[8] = m;
  /* snow: a pale wall of cloud with broad soft falling veils */
  CA[9] = sheet(function (x, y) { var hem = 14 + (pn(x * 5 / P, 2, 5) - 0.5) * 12 + (pn(x * 18 / P, 2, 18) - 0.5) * 4, sx = x - y * 0.95 + (pn(x * 36 / P, y * 0.45 + 6, 36) - 0.5) * 7 + (pn(x * 64 / P, y * 0.9, 64) - 0.5) * 3, b = pn(sx * 11 / P, 0.5, 11), c = pn(sx * 30 / P + 4, 7.5, 30), t = pn(x * 5 / P, y * 0.16 + 12, 5) * 0.7 + pn(x * 14 / P, y * 0.3, 14) * 0.3, q = smooth01(y, hem - 1, hem + 2); return [1, (0.3 + (t - 0.5) * 0.9) * (1 - q) + q * Math.min(0.78, 0.64 + (b - 0.5) * 0.42 + (c - 0.5) * 0.36 + 0.03 * smooth01(y, 24, 43))]; });
  /* lightning: open sky, the tower stands alone */
  m = cmap(); CA[10] = m; CA[11] = null;
}
var SPA = [1.1, 2.4, 5.5, 1.1, 0.5, 1.6, 0.6, 0.3, 1.4, 0.7, 0.3, 0], SPB = [0, 1.5, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0];

/* the storm scene flashes from a fixed list: second, column and row, strength */
var FLT = [[2.4, 72, 11, 1], [8.1, 58, 22, 0.9], [13.7, 80, 9, 0.9], [19.6, 52, 27, 0.95], [25.2, 66, 16, 1], [31.4, 60, 10, 0.85]], FPR = 36.6;
/* the far thundercloud is the shared storm front; while it is out of sight the storm scene flashes on its own */
function flash(k, S) {
  var f = S.sfr || (S.sfr = STORMF.make({ id: 'stormplain', x0: 0, x1: 128, y1: HZ, top: 1, base: 30, ground: HZ, size: 'wide', free: [22, 84], light: -1, from: -1 }));
  STORMF.step(f, smooth01(S.w[10], 0.03, 0.9), k.t); if (f.on) { S.lf = f.flash; S.lx = f.fx; S.ly = f.fy; } else stormFlash(k, S);
}
function stormFlash(k, S) {
  var t = k.t % FPR, i, u, a = 0, q = FLT[0], w = S.w[10]; if (S.w[11] > w) { w = S.w[11] * 0.7; } S.lf = 0; if (w < 0.3) return; for (i = 0; i < 6; i++) if (t >= FLT[i][0]) { q = FLT[i]; u = t - q[0]; a = u < 0.3 ? u / 0.3 : Math.exp(-(u - 0.3) * 1.3); a *= q[3]; }
  S.lf = a < 0.02 ? 0 : a * w; S.lx = q[1]; S.ly = q[2];
}
var SHW = [1e-7, 1e-7, 1e-7];
function tower(k, S, Q) { SHW[0] = k.dw; SHW[1] = k.uW; SHW[2] = k.nW; STORMF.draw(S.sfr, fb, W, H, SHW, [Q[0], Q[1], Q[2]], null, null); }

/* ---------- colours of the moment ---------- */
function tints(k, w) { var i, j, n, q, Q = [], a, b, c; for (j = 0; j < 12; j++) { q = [1e-7, 1e-7, 1e-7]; for (i = 0; i < 12; i++) if (w[i] > 0.002) { a = PAL[0][i][j]; b = PAL[1][i][j]; c = PAL[2][i][j]; for (n = 0; n < 3; n++) q[n] += w[i] * (a[n] * k.dw + b[n] * k.uW + c[n] * k.nW); } Q[j] = q; } return Q; }
/* flat tones: n of them, set side by side in a table of 60 */
function steps(L) { var o = new Float32Array(180), i, q; for (i = 0; i < 60; i++) { q = L[Math.floor(i * L.length / 60)]; o[i * 3] = q[0]; o[i * 3 + 1] = q[1]; o[i * 3 + 2] = q[2]; } return o; }
/* a thing's own colour under this light */
function nq(k, h) { var q = k.tc[h], c, v; if (q) return q; c = C(h); q = [0, 0, 0]; for (v = 0; v < 3; v++) { q[v] = c[v] * k.M[v] + k.A[v]; q[v] = q[v] > 255 ? 255 : q[v] | 0; } k.tc[h] = q; return q; }
function R9(x, y, w, h, q) { var a = Math.max(0, x), b = Math.min(W, x + w), c = Math.max(0, y), d = Math.min(H, y + h), i, j, n; for (j = c; j < d; j++) for (i = a; i < b; i++) { n = (j * W + i) * 3; fb[n] = q[0]; fb[n + 1] = q[1]; fb[n + 2] = q[2]; } }
function dot9(x, y, q, a) { x = Math.round(x); y = Math.round(y); if (x < 0 || x >= W || y < 0 || y >= H) return; var n = (y * W + x) * 3; if (a === undefined) a = 1; fb[n] += (q[0] - fb[n]) * a; fb[n + 1] += (q[1] - fb[n + 1]) * a; fb[n + 2] += (q[2] - fb[n + 2]) * a; }
function ln9(a, b, c, d, q, al) { var n = Math.max(Math.abs(c - a), Math.abs(d - b)), i; n = Math.max(1, Math.round(n)); for (i = 0; i <= n; i++) dot9(a + (c - a) * i / n, b + (d - b) * i / n, q, al); }

/* ---------- the sky ---------- */
var SUNX = 23, SUNY = 40, MOX = 29, MOY = 24;
function skyfill(k, S, Q) { var y, x, j, t, a, b, q0, q1, q2; for (y = 0; y < HZ; y++) { t = Math.pow(clamp(y / 44, 0, 1), 1.15); if (t < 0.55) { a = Q[0]; b = Q[1]; t /= 0.55; } else { a = Q[1]; b = Q[2]; t = (t - 0.55) / 0.45; } q0 = a[0] + (b[0] - a[0]) * t; q1 = a[1] + (b[1] - a[1]) * t; q2 = a[2] + (b[2] - a[2]) * t; for (x = 0, j = y * W * 3; x < W; x++, j += 3) { fb[j] = q0; fb[j + 1] = q1; fb[j + 2] = q2; } } }
function lights(k, S, Q) {
  var v = k.sun, x, y, d, j; if (v > 0.03) { for (y = 12; y < HZ; y++) for (x = 0; x < 100; x++) { d = 1 - Math.sqrt((x - SUNX) * (x - SUNX) * 0.34 + (y - SUNY) * (y - SUNY) * 1.7) / 34; if (d > 0) { j = (y * W + x) * 3; d = d * d * 0.62 * v; fb[j] += (255 - fb[j]) * d; fb[j + 1] += (232 - fb[j + 1]) * d; fb[j + 2] += (150 - fb[j + 2]) * d * 0.7; } } for (y = -8; y <= 4; y++) for (x = -8; x <= 8; x++) { d = 7.7 - Math.sqrt(x * x + y * y); if (d > 0) dot9(SUNX + x, SUNY + y, k.sunq, Math.min(1, d) * v); } }
  v = k.moon * (1 - smooth01(S.w[10], 0, 0.5)); if (v > 0.03) { halo(MOX, MOY, 17, '#7c9ce0', 0.32 * v); for (y = -5; y <= 5; y++) for (x = -5; x <= 5; x++) { d = 4.5 - Math.sqrt(x * x + y * y); if (d > 0) dot9(MOX + x, MOY + y, k.moq, Math.min(1, d) * v); } dot9(MOX - 1, MOY - 1, k.mo2, v); dot9(MOX - 2, MOY - 1, k.mo2, v); dot9(MOX + 1, MOY + 2, k.mo2, v); dot9(MOX + 2, MOY + 1, k.mo2, v * 0.7); }
}
/* the Milky Way stands over the road on a clear night: one broad river of light in flat tones with a dark rift; stars thick along it */
var MW = null;
function milky(k, S) {
  var v = k.nW * S.w[0], i, x, y, u, d, a, r, s, q; if (!MW) { MW = new Uint8Array(W * HZ); for (y = 0; y < HZ; y++) for (x = 0; x < W; x++) { u = x - (60 + (44 - y) * 1.02) + (n2(x * 0.1, y * 0.1 + 3) - 0.5) * 7; a = 0.5 + 0.5 * y / 44; d = 1 - Math.abs(u) / (17 - y * 0.12); r = Math.abs(u - 1.5 + (n2(y * 0.16, 8) - 0.5) * 9) / (2.6 + 1.6 * n2(y * 0.2, 14)); s = d + (n2(x * 0.17 + 7, y * 0.17) - 0.5) * 0.7; MW[y * W + x] = s < 0.08 ? 0 : r < 1 && d > 0.3 ? 1 : s < 0.34 ? 1 : s < 0.66 ? 2 : s < 0.98 ? 3 : 4; } }
  if (v > 0.03) { q = [0, 0.2, 0.42, 0.6, 0.8]; r = [C('#5c84d8'), C('#5c84d8'), C('#8c9cf0'), C('#c0b8fc'), C('#fcdcf4')]; for (i = 0; i < W * HZ; i++) { a = MW[i]; if (!a) continue; s = r[a]; d = q[a] * v; if (i < 2304 && (i & 127) < 62) d *= 0.6; fb[i * 3] += (s[0] - fb[i * 3]) * d; fb[i * 3 + 1] += (s[1] - fb[i * 3 + 1]) * d; fb[i * 3 + 2] += (s[2] - fb[i * 3 + 2]) * d; } }
  v = k.nW * k.clr; if (v < 0.05) return; for (i = 0; i < 74; i++) { x = hsh(i * 7 + 3) * W; y = hsh(i * 5 + 2) * 38; if (i > 34) { if (S.w[0] < 0.1) continue; y = hsh(i * 7 + 3) * 42; x = 60 + (44 - y) * 1.02 + (hsh(i * 11) + hsh(i * 13) - 1) * 13; } if (k.moon > 0.05 && Math.abs(x - MOX) < 9 && Math.abs(y - MOY) < 9) continue; dot9(x, y, i % 5 ? k.sta : k.stb, v * (0.4 + 0.5 * hsh(i * 3)) * (0.86 + 0.14 * Math.sin(k.t * 0.7 + i)) * (y < 18 && x < 62 ? 0.6 : 1)); }
  /* now and then a falling star */
  s = k.t % 23 - 9; if (s > 0 && s < 1.1 && S.w[0] > 0.6) for (i = 0; i < 9; i++) dot9(118 - s * 34 + i, 12 + s * 12 - i * 0.36, k.stb, k.nW * (1 - i / 9) * Math.min(1, s * 6, (1.1 - s) * 4)); 
}
var OA = new Float64Array(12), OB = new Float64Array(12), ACT9 = new Int32Array(12);
function clouds(k, S, R) {
  var w = S.w, na = 0, i, x, y, n, m, d, v, a, j, p, q, f, ox, e, u, dv = k.dw, uv = k.uW, nv = k.nW, p2, wi, V0, V1, V2, cl9 = 3 * w[0] * nv;
  for (i = 0; i < 12; i++) { if (w[i] < 0.01) continue; OA[i] = S.cx[i] * SPA[i]; OB[i] = S.cx[i] * SPB[i]; if (CA[i]) ACT9[na++] = i; } if (!na) return;
  for (y = 0; y < CH; y++) { q = y * CW; for (x = 0, j = y * W * 3; x < W; x++, j += 3) {
    d = 1e-7; v = 1e-7; a = 1e-7; for (n = 0; n < na; n++) { i = ACT9[n]; m = CA[i]; ox = x - OA[i] + 1024 * CW; p = Math.floor(ox); f = ox - p; p = q + (p & 255); p2 = q + ((p + 1) & 255); e = m.d[p] + (m.d[p2] - m.d[p]) * f; wi = w[i]; d += wi * e; if (e > -0.95) { u = wi * (e + 1); V0 = m.v[0]; V1 = m.v[1]; V2 = m.v[2]; v += u * ((V0[p] + (V0[p2] - V0[p]) * f) * dv + (V1[p] + (V1[p2] - V1[p]) * f) * uv + (V2[p] + (V2[p2] - V2[p]) * f) * nv); a += u; } }
    d = d * 1.6 - cl9; if (d <= 0.02) continue; if (d > 1) d = 1; n = v / a * 60 | 0; n = n < 0 ? 0 : n > 59 ? 59 : n; n *= 3; fb[j] += (R[n] - fb[j]) * d; fb[j + 1] += (R[n + 1] - fb[j + 1]) * d; fb[j + 2] += (R[n + 2] - fb[j + 2]) * d; } }
}
function lower(k, S, R, i) {
  var w = S.w[i], m = CB[i], x, y, j, p, p2, q, f, ox, e, v, n, dv = k.dw, uv = k.uW, nv = k.nW, th = (1 - w) * 1.6, V0, V1, V2; if (w < 0.02 || !m) return; V0 = m.v[0]; V1 = m.v[1]; V2 = m.v[2];
  for (y = 3; y < CH; y++) { q = y * CW; ox = OB[i] * (i === 1 ? (y > 38 ? 0.3 : y > 31 ? 0.55 : 1) : 1); for (x = 0, j = y * W * 3; x < W; x++, j += 3) { e = x - ox + 1024 * CW; p = Math.floor(e); f = e - p; p = q + (p & 255); p2 = q + ((p + 1) & 255); e = (m.d[p] + (m.d[p2] - m.d[p]) * f - th) * 1.6; if (e <= 0.02) continue; if (e > 1) e = 1; v = (V0[p] + (V0[p2] - V0[p]) * f) * dv + (V1[p] + (V1[p2] - V1[p]) * f) * uv + (V2[p] + (V2[p2] - V2[p]) * f) * nv; n = v * 60 | 0; n = n > 59 ? 59 : n; n *= 3; fb[j] += (R[n] - fb[j]) * e; fb[j + 1] += (R[n + 1] - fb[j + 1]) * e; fb[j + 2] += (R[n + 2] - fb[j + 2]) * e; } }
}
/* storm: a turning mass of cloud, shelf under shelf, each smaller and lower than the last. It fills the west with rain; in the east a ragged strip of light is left. [middle, reach left, reach right, lowest y at the middle, y where it starts at the ends] */
var TIER = [[70, 150, 80, 10, -3, 3.1], [66, 122, 52, 19, 9, 3.6], [64, 62, 34, 27, 17, 4.4], [63, 22, 16, 33, 25, 5.4]];
function shelf(k, S, R) {
  var w = S.w[11], n, x, y, j, T, u, b, b0, v, a, off, t = k.t, q, l, r, RQ = k.rq, e, s, B = S.sb; if (w < 0.01) return; off = Math.round(Math.pow(1 - smooth01(w, 0, 0.92), 1.3) * 175);
  for (x = 0; x < W; x++) { s = x + off; e = clamp((50 - s) / 26, 0, 1); if (e > 0) { v = n2(x * 0.17 - t * 0.35, 41) > 0.5 ? 0.92 : 0.74; for (y = 8; y < HZ; y++) { a = clamp((50 - s - (y - 20) * 0.45) / 12, 0, 1) * v; if (a <= 0) continue; j = (y * W + x) * 3; fb[j] += (RQ[0] - fb[j]) * a; fb[j + 1] += (RQ[1] - fb[j + 1]) * a; fb[j + 2] += (RQ[2] - fb[j + 2]) * a; } } B[x] = 0; }
  for (n = 0; n < 4; n++) { T = TIER[n]; for (x = 0; x < W; x++) { s = x + off; u = (s - T[0]) / (s < T[0] ? T[1] : T[2]); if (u <= -1 || u >= 1) continue; q = Math.sqrt(1 - u * u); a = Math.asin(u); r = (n2(a * T[5] * 2.2 - t * 0.16 + 20, n * 7 + 3) - 0.5) * 2.4 + (n2(a * T[5] * 7 - t * 0.5 + 20, n * 5 + 9) - 0.5) * 1.6; b = T[4] + (T[3] - T[4]) * Math.pow(q, 0.5) + r * Math.min(0.8, q); b0 = n ? B[x] : -2; if (b <= b0) continue;
      for (y = Math.max(0, Math.ceil(b0)); y < b; y++) { l = (y - b0) / (b - b0); v = (y - b0 < 2.2 && n ? 0.02 : 0.1 + 0.62 * l) + (u > 0 ? u * 0.42 : u * 0.24) + (n2(a * T[5] * 4.5 - t * 0.42 + y * 0.12 + 20, y * 0.2 + n * 9) - 0.5) * 0.34; j = v * 60 | 0; j = (j < 0 ? 0 : j > 59 ? 59 : j) * 3; e = (y * W + x) * 3; a = Math.min(1, (b - y) * 1.6); fb[e] += (R[j] - fb[e]) * a; fb[e + 1] += (R[j + 1] - fb[e + 1]) * a; fb[e + 2] += (R[j + 2] - fb[e + 2]) * a; }
      B[x] = b; } }
  twister(k, S, off);
}
/* far away, a slim twister. It comes down from the lowest shelf, wanders a little and keeps its distance */
function twister(k, S, off) {
  var g = S.tw, y, x, w, f, i, t = k.t, c = k.tq, c2 = k.tq2, X = 67 + Math.sin(t * 0.07) * 5 - off, e = 29 + g * 17; if (g < 0.02) return;
  for (y = 31; y < e && y < HZ; y++) { f = (y - 29) / 16; x = X + Math.sin(f * 3.1 + t * 0.5) * 2 * f + f * f * 7 - 1.5; w = 7 * Math.pow(1 - f, 2) + 1.6; if (g < 1) w *= clamp((e - y) / 5, 0.3, 1); for (i = Math.round(x - w / 2); i < x + w / 2 - 0.2; i++) dot9(i, y, i < x - w * 0.18 + Math.sin(t * 4 - y * 0.8) * 0.4 ? c2 : c); S.tx = x; }
  if (g > 0.95) for (i = -5; i <= 5; i++) { f = n2(i * 0.8 + t * 1.3, t * 0.7 + 5) * 3.6 - Math.abs(i) * 0.36; for (y = 0; y < f; y++) dot9(S.tx + i, 44 - y, c2, 0.8); }
}
/* falling curtains far off: [place, half width, speed, strength]. They come in from the left, slanting with the wind, each a body with a firm front */
var VEIL = [[30, 15, 3.1, 0.86], [96, 11, 3.1, 0.74], [150, 19, 3.1, 0.92], [206, 9, 3.1, 0.6]];
function curtains(k, S, q) {
  var w = S.w[5], n, V, x, y, c, s, a, j, u, e, y0 = 13; if (w < 0.02) return; for (n = 0; n < 4; n++) { V = VEIL[n]; c = ((V[0] + k.t * V[2] + 30) % 230) - 60; for (y = y0; y < HZ; y++) { a = w * V[3] * Math.min(1, (y - y0) / 4); for (x = Math.max(0, Math.floor(c - V[1] - 2)); x < Math.min(W, c + V[1] + 22); x++) { s = x - (y - y0) * 0.62 - c; u = 1 - Math.abs(s) / V[1]; if (u <= 0) continue; e = n2(s * 0.3 + n * 17, 12); e = a * (u < 0.2 ? 0.45 : e > 0.56 ? 1 : e > 0.4 ? 0.8 : 0.64); j = (y * W + x) * 3; fb[j] += (q[0] - fb[j]) * e; fb[j + 1] += (q[1] - fb[j + 1]) * e; fb[j + 2] += (q[2] - fb[j + 2]) * e; } } }
}
/* the white shaft under the hail cloud */
function shaft(k, S) { var w = S.w[7], x, y, a, u; if (w < 0.02) return; for (y = 21; y < HZ; y++) for (x = 44; x < 106; x++) { u = x - (y - 21) * 0.35; a = n2(u * 0.3, 22) * Math.min(1, (u - 48) / 6, (92 - u) / 6); a = a > 0.5 ? 0.62 : a > 0.3 ? 0.42 : a > 0.12 ? 0.2 : 0; if (a) dot9(x, y, k.wt, a * w * 0.85); } }
/* a shaft of light wanders over the plain where the deck has a gap */
function beam(k, S, Q, y0, y1) { var v = S.sf, x, y, c, h, q = k.bmq, f; if (v < 0.03) return; for (y = y0; y < y1; y++) { f = (y - 14) / 31; c = S.bx - 7 + f * 9; h = 6 + f * 4; if (y >= HZ) { f = (y - 50) / 5.4; if (f * f >= 1) continue; h = 12 * Math.sqrt(1 - f * f) + n2(y * 0.7, 5) * 4; c = S.bx + 3; } for (x = Math.ceil(c - h); x < c + h; x++) dot9(x, y, q, v * (y >= HZ ? 0.42 : (Math.abs(x - c + h * 0.3) < h * 0.4 ? 0.42 : Math.abs(x - c - h * 0.72) < h * 0.2 ? 0.36 : 0.18) * Math.min(1, (y - 13) / 16))); } }
var RBQ = ['#ff6c6c', '#ffb050', '#fff088', '#70e8a4', '#60b8ff', '#b490f4'].map(C);
function rainbow(k, S) { var a = S.bw, x, y, d; if (a < 0.02) return; for (y = 3; y < HZ; y++) for (x = 56; x < W; x++) { d = Math.sqrt((x - 116) * (x - 116) + (y - 60) * (y - 60)); if (d < 54 && d >= 47) dot9(x, y, RBQ[Math.min(5, (54 - d) / 7 * 6 | 0)], 0.56 * a * Math.min(1, (54 - d) * 1.2, (d - 46.4) * 1.2)); } }

/* ---------- the plain, worked out once. The road runs dead straight to its vanishing point ---------- */
var VPX = 58, GR = null, GA, GB, GN, GF, GU, GZ, GC, SHT;
function rl(y) { return VPX - 38 * (y - 44.6) / 18.4; } function rr(y) { return VPX - 9 * (y - 44.6) / 18.4; }
function place() {
  if (GR) return; var x, y, i, v, a; GR = new Float32Array(CN).fill(9); GA = new Float32Array(CN); GB = new Float32Array(CN); GN = new Float32Array(CN); GF = new Float32Array(CN); GU = new Float32Array(CN); GZ = new Float32Array(CN); GC = new Float32Array(CN);
  /* smooth noise, 256 by 64, for everything that wanders over the grass */
  SHT = new Float32Array(16384); for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) SHT[y * 256 + x] = pn(x / 16, y / 8, 16) * 0.72 + pn(x / 6.4 + 3, y / 4 + 5, 40) * 0.28;
  for (y = HZ; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; v = (y - HZ) / 19; GR[i] = (x + 0.5 - rl(y)) / (rr(y) - rl(y)); GU[i] = (x - 64) * (0.42 + 2.6 / (y - 42)) + 600; GZ[i] = 40 * Math.log(y - 42); GF[i] = clamp(1 - (y - HZ) / 5, 0, 1);
    a = (n2(GU[i] * 0.045, GZ[i] * 0.07) - 0.5) * 0.6 * (1 - GF[i] * 0.7); GA[i] = 0.7 - v * 0.36 + a; GB[i] = 0.86 - Math.sqrt((x - SUNX) * (x - SUNX) * 0.4 + (y - 45) * (y - 45) * 3) / 82 + a * 0.8 - v * 0.16; GN[i] = 0.78 - Math.abs(x - 40 - v * 10) / 140 - v * 0.26 + a * 0.8; GC[i] = clamp(0.5 + (n2(GU[i] * 0.085, GZ[i] * 0.15 + 3) * 0.75 + n2(GU[i] * 0.2, GZ[i] * 0.3) * 0.25 - 0.5) * 1.5, 0, 1); }
}
function sht(u, z) { z &= 127; if (z > 63) z = 127 - z; return SHT[(z << 8) + (Math.floor(u) & 255)]; }
function plain(k, S, Q) {
  var a, R = steps([Q[10], mix(Q[10], Q[9], 0.5), Q[9], mix(Q[9], Q[8], 0.5), Q[8], mix(Q[8], k.wt, 0.4)]), y, x, i, j, v, n, q0, q1, q2, f, c, t = k.t, dw = k.dw, uw = k.uW, nw = k.nW, FA = Q[7], WA = Q[11], sc = k.sc, s2 = k.sc2, cov = S.cov, am = 0.12 + S.wn * 0.42, g1 = S.gp * 5 * 3.2, sh = k.shade, D = k.shq, so = S.so * 3, rd = k.rd, r2 = k.rd2, gm = Q[9], fw = S.fw * 0.3, sn = S.stn, WT = k.wt, h, wl = k.wl, kr = 1 - cov * 0.94;
  for (y = HZ; y < H; y++) for (x = 0, i = y * W, j = i * 3; x < W; x++, i++, j += 3) {
    f = GR[i]; 
    if (f > 0 && f < 1) { h = f < 0.5 ? f - 0.26 : f - 0.74; if (h < 0) h = -h; c = h < 0.09 ? r2 : rd; q0 = c[0]; q1 = c[1]; q2 = c[2]; if (y > 48 && f > 0.42 && f < 0.58) { q0 += (gm[0] - q0) * 0.5; q1 += (gm[1] - q1) * 0.5; q2 += (gm[2] - q2) * 0.5; }
      if (cov > 0.02) { a = cov * (h < 0.09 ? 0.8 : 1); c = h < 0.09 ? s2 : sc; q0 += (c[0] - q0) * a; q1 += (c[1] - q1) * a; q2 += (c[2] - q2) * a; }
      if (fw > h + 0.02 && y > 45) { q0 = WA[0]; q1 = WA[1]; q2 = WA[2]; a = n2(x * 0.3, y * 1.1 - t * 1.4) - 0.56; if (a > 0) { a = 0.45; q0 += (wl[0] - q0) * a; q1 += (wl[1] - q1) * a; q2 += (wl[2] - q2) * a; } } }
    else { v = GA[i] * dw + GB[i] * uw + GN[i] * nw;
      /* gusts: long bright waves that run down the wind over the whole plain */
      a = sht(GU[i] - g1 + 4096, GZ[i] + GU[i] * 0.05) - 0.5; v += (a > 0.03 ? (a - 0.03) * 2.3 : a * 0.8) * am * kr * (1 - GF[i] * 0.8) * 2; n = v * 60 | 0; if (n < 0) n = 0; if (n > 59) n = 59; n *= 3; q0 = R[n]; q1 = R[n + 1]; q2 = R[n + 2];
      a = GF[i]; if (a > 0) { a *= 0.7; q0 += (FA[0] - q0) * a; q1 += (FA[1] - q1) * a; q2 += (FA[2] - q2) * a; }
      if (cov > 0.02) { a = clamp((cov * 1.4 - GC[i]) * 5, 0, 1); c = v > 0.48 ? sc : s2; q0 += (c[0] - q0) * a; q1 += (c[1] - q1) * a; q2 += (c[2] - q2) * a; } }
    if (sn > 0.03) { a = Math.abs(y - 50.3 + (n2(x * 0.07, 3) - 0.5) * 2.4) + n2(x * 0.45, y * 0.9) * 1.3; if (a < 3.1 * sn) { a = 0.92; q0 += (WT[0] - q0) * a; q1 += (WT[1] - q1) * a; q2 += (WT[2] - q2) * a; } }
    if (sh > 0.02) { a = sht(GU[i] * 0.42 - so + 8192, GZ[i] * 0.32 + 21) - 0.48; if (a > 0) { a = Math.min(0.56, a * 14) * sh; q0 += (D[0] - q0) * a; q1 += (D[1] - q1) * a; q2 += (D[2] - q2) * a; } }
    fb[j] = q0; fb[j + 1] = q1; fb[j + 2] = q2; }
}
/* ---------- far off: a grain elevator and the freight train on the edge of the world ---------- */
var CAR = ['#e07048', '#e8c060', '#58a4a8', '#e8e0d0', '#c05868', '#7488c0', '#e8c060', '#e07048', '#8cb088', '#e8e0d0', '#58a4a8', '#c05868'];
function far(k, S, Q) {
  var hz = Q[2], a = nq(k, '#f4e8dc'), b = nq(k, '#a8a4c4'), r = nq(k, '#d87868'), i, x, q, f = 0.86 - S.w[6] * 0.4 - S.w[4] * 0.3 - S.w[9] * 0.2, X = S.tr, d = mix(nq(k, '#54507c'), hz, 0.15); if (k.sun > 0.05) { a = mix(a, Q[10], 0.62 * k.sun); b = mix(b, Q[10], 0.8 * k.sun); r = mix(r, Q[10], 0.5 * k.sun); }
  function P(x, y, w, h, q) { q = mix(hz, q, f); R9(x, y, w, h, q); }
  P(18, 36, 5, 9, a); P(21, 36, 2, 9, b); P(19, 34, 3, 2, a); P(21, 34, 1, 2, b); P(18, 35, 1, 1, r); P(22, 35, 1, 1, r); P(23, 40, 5, 5, a); P(26, 40, 2, 5, b); P(23, 39, 5, 1, r); if (S.cov > 0.5) { P(18, 35, 5, 1, k.sc); P(23, 39, 5, 1, k.sc); }
  if (S.lamp > 0.05) dot9(20, 38, C('#ffd070'), S.lamp * f);
  /* the train: engine in front, then twelve waggons, each its own load */
  if (S.w[4] < 0.9) for (i = 12; i >= 0; i--) { x = Math.round(X) - i * 6; if (x < -7 || x > W) continue; if (!i) { P(x, 43, 6, 2, nq(k, '#e85048')); P(x, 42, 3, 1, nq(k, '#e85048')); P(x + 4, 43, 1, 1, a); } else { P(x, i % 4 === 2 ? 43 : 42, 5, i % 4 === 2 ? 2 : 3, nq(k, CAR[i - 1])); if (i % 3 === 1) P(x + 1, 42, 3, 1, mix(nq(k, CAR[i - 1]), k.wt, 0.35)); if (S.cov > 0.4) P(x, i % 4 === 2 ? 42 : 41, 5, 1, k.sc); P(x + 5, 44, 1, 1, mix(d, hz, 0.4)); } }
}
/* its lamp, and in the fog nothing else */
function trainlamp(k, S) { var v = Math.max(S.lamp, S.w[11], S.w[6]), x = Math.round(S.tr) + 6, y = 43; if (v < 0.05 || x < -8 || x > W + 8) return; dot9(x, y, C('#fff4c0'), v); dot9(x + 1, y, C('#ffe49c'), v * 0.8); for (var i = 2; i < 10; i++) dot9(x + i, y + (i > 5 ? 1 : 0), C('#ffe49c'), v * 0.34 * (1 - i / 10)); v *= clamp((98 - x) / 8, 0, 1); if (v > 0.02) k.G.push([x, y, 7, '#ffd890', 0.5 * v]); }
/* ---------- telegraph poles: distance below the edge of the world fixes place and height ---------- */
var POL = [14, 7, 4.67, 3.5, 2.8, 2.33].map(function (d) { return [Math.round(VPX - 49 * d / 14), 45 + d, 38 * d / 14]; });
function poles(k, S, near) {
  var i, p, q, x, y, h, w, c = nq(k, '#8c6c80'), l = mix(nq(k, '#d8b4a0'), c, 0.7 * k.nW), wi = mix(nq(k, '#54587c'), k.wt, 0.55 * S.ice + 0.3 * S.cov), a, s, n, u, r, sw = Math.sin(k.t * (1 + S.wn * 1.6)) * 0.4 * S.wn;
  for (i = near ? 0 : 1; i < (near ? 1 : 6); i++) { p = POL[i]; x = p[0]; h = p[2]; y = Math.round(p[1]); w = i ? 1 : 3; a = i < 3 ? 1 : 0.8; r = Math.round(y - h); for (n = r; n <= y; n++) { dot9(x, n, i ? c : l, i && n > y - 3 ? 0.4 : i && n > 40 ? a * 0.62 : a); if (w > 1) { dot9(x + 1, n, c); dot9(x + 2, n, c); } }
    u = Math.max(1, Math.round(h * 0.13)); if (i < 4) { for (n = -u; n <= u + w - 1; n++) { dot9(x + n, r + Math.max(1, u / 2 | 0), c, a); if (i < 2) dot9(x + n, r + Math.round(u * 1.4) + 1, c, a); if (S.cov > 0.3 && i < 2) { dot9(x + n, r + (u / 2 | 0) - (i ? 0 : 1) + (i ? 0 : 0), k.sc, S.cov); } } if (i < 2) for (n = -u; n <= u + w - 1; n += u > 3 ? 2 : u) if (n) { dot9(x + n, r + Math.max(1, u / 2 | 0) - 1, S.cov > 0.4 ? k.sc : nq(k, '#a8ece0'), a); } } }
  /* the wires sag between them, more when ice hangs on them; the nearest leave the picture on the left */
  if (near) for (s = 0; s < 2; s++) { q = POL[0]; h = s ? 4 : -4; p = [-38, 44 + 27 + s * 0, 74]; wire(q[0] + h, q[1] - q[2] + 2 - s, p[0], -9, 4 + S.ice * 3, wi, 0.62, sw); wire(q[0] + h, q[1] - q[2] + 2 - s, POL[1][0] + h * 0.5, POL[1][1] - POL[1][2] + 1, 4.5 + S.ice * 4, wi, 0.62, sw); }
  else for (i = 1; i < 5; i++) { p = POL[i]; q = POL[i + 1]; wire(p[0] - 1, p[1] - p[2] + 1, q[0], q[1] - q[2] + 1, (4.5 + S.ice * 4) / (i * 1.6 + 0.6), wi, 0.55, sw / i); }
}
function wire(a, b, c, d, sg, q, al, sw) { var n = Math.max(2, Math.ceil(Math.abs(c - a))), i, f; for (i = 0; i <= n; i++) { f = i / n; dot9(a + (c - a) * f, b + (d - b) * f + 4 * f * (1 - f) * (sg + sw), q, al); } }
/* ---------- the farm ---------- */
var HBX = 91, HBY = 29;
function windpump(k, S) {
  var m = nq(k, '#e8ecf8'), d = nq(k, '#7c84ac'), r = nq(k, '#e85048'), y, x, a, q, i, f, L, l = S.wp, e;
  for (y = 34; y <= 52; y++) { f = (y - 34) / 18; a = Math.round(HBX - 1 - f * 3); e = Math.round(HBX + 1 + f * 3); dot9(a, y, m); dot9(e, y, d); if (y === 39 || y === 45) for (x = a + 1; x < e; x++) dot9(x, y, d); } ln9(HBX - 1, 40, HBX + 2, 44, d, 0.7); ln9(HBX + 2, 46, HBX - 3, 51, d, 0.7); dot9(HBX, 35, d); dot9(HBX, 34, d);
  /* tail vane, always down the wind */
  L = HBX + 6; ln9(HBX + 1, HBY, L + 1, HBY, d); R9(L + 1, HBY - 2, 4, 1, r); R9(L, HBY - 1, 5, 3, r); R9(L + 1, HBY + 2, 4, 1, nq(k, '#a83c50'));
  /* the wheel: a ring of eighteen narrow blades. Light and gaps wander round it as it turns */
  for (y = -6; y <= 6; y++) for (x = -5; x <= 5; x++) { a = Math.sqrt(x * x * 1.3 + y * y); if (a > 6.1) continue; f = Math.atan2(y, x * 1.14); if (a < 1) { dot9(HBX + x, HBY + y, d); continue; } i = 0.5 + 0.5 * Math.cos(6 * (f - l)); e = 0.5 - 0.5 * Math.cos(f + 0.8); if (a < 2.6) { dot9(HBX + x, HBY + y, d, 0.35 + 0.4 * i); continue; } q = mix(d, m, clamp(0.75 * i + e * 0.4, 0, 1)); dot9(HBX + x, HBY + y, q, (a > 5.6 ? 0.8 : 0.96) * (0.42 + 0.58 * Math.min(1, i * 1.6))); }
  dot9(HBX, HBY, r); if (S.cov > 0.4) { R9(L + 1, HBY - 3, 4, 1, k.sc); }
}
function barn(k, S) {
  var r = nq(k, '#e4503c'), rl = nq(k, '#f47858'), rd = nq(k, '#b03c4c'), rk = nq(k, '#8c3050'), w = nq(k, '#fff4e8'), t = nq(k, '#b8c4e4'), t2 = nq(k, '#8490bc'), dk = nq(k, '#5c3050'), y, g, X = 99, sc = S.cov, i;
  /* gable end in the light: gambrel outline row by row */
  g = [[4, 2], [3, 4], [2, 6], [1, 8], [1, 8], [0, 10], [0, 10], [0, 10]]; for (y = 0; y < 8; y++) R9(X + g[y][0], 36 + y, g[y][1], 1, r); R9(X, 44, 10, 8, r); R9(X, 43, 2, 9, rl);
  /* long side and roof */
  R9(X + 10, 44, 12, 8, rd); R9(X + 5, 35, 12, 1, t); R9(X + 6, 36, 12, 1, t); R9(X + 7, 37, 12, 1, t); R9(X + 8, 38, 12, 1, t); R9(X + 9, 39, 12, 2, t2); R9(X + 10, 41, 12, 3, t2); R9(X + 10, 44, 12, 1, rk); for (i = 13; i < 22; i += 3) R9(X + i, 45, 1, 7, rk);
  ln9(X, 41, X + 1, 39, w); R9(X + 1, 38, 1, 2, w); ln9(X + 2, 37, X + 4, 35, w); ln9(X + 5, 35, X + 8, 38, w); R9(X + 9, 39, 1, 2, w); R9(X + 9, 41, 1, 1, w);
  R9(X + 4, 39, 2, 2, S.lamp > 0.4 ? mix(dk, '#ffd070', S.lamp) : dk); R9(X + 2, 45, 6, 7, w); R9(X + 3, 46, 4, 6, r); ln9(X + 6, 46, X + 3, 51, w);
  /* silo */
  R9(122, 34, 6, 18, t); R9(122, 34, 2, 18, nq(k, '#f0f4ff')); R9(126, 34, 2, 18, t2); for (y = 37; y < 52; y += 4) R9(122, y, 6, 1, t2); R9(123, 32, 5, 2, nq(k, '#f0f4ff')); R9(124, 31, 3, 1, t); R9(126, 32, 2, 2, t2);
  if (sc > 0.03) { for (i = 0; i < 14; i++) { y = 35 + (i > 11 ? i - 11 : 0); if (i / 14 < sc * 1.3) { R9(X + 5 + i * 0.86 | 0, 35, 1, 1, k.sc); } } g = clamp(sc * 1.25, 0, 1); for (y = 0; y < 9; y++) for (i = 0; i < 12; i++) if (hsh(i * 3.1 + y * 7) * 0.5 + (y / 9) * 0.5 < g) dot9(X + (y < 5 ? 5 + y : y < 6 ? 9 : 10) + i, 35 + y, y > 4 ? k.sc2 : k.sc); ln9(X, 41, X + 1, 39, k.sc, g); ln9(X + 2, 36, X + 4, 34, k.sc, g); R9(123, 31, 4, 1, k.sc); R9(122, 32, 4, 1, k.sc); }
  if (S.ice > 0.2) for (i = 0; i < 6; i++) { R9(X + 10 + i * 2, 45, 1, i % 3 + 1, k.wt); }
  if (S.lamp > 0.05) { dot9(X + 4, 43, C('#fff0b0'), S.lamp); dot9(X + 5, 43, C('#fff0b0'), S.lamp); if (k.dw < 0.9) { k.G.push([X + 5, 46, 12, '#ffb050', 0.55 * S.lamp * (1 - k.dw)]); k.G.push([X + 3, 54, 13, '#ffa848', 0.34 * S.lamp * (1 - k.dw)]); } }
}
/* the leaning fence: [x, foot, height, thickness, lean] */
var FEN = [[60, 54, 4, 1, 0], [66, 55, 5, 1, 1], [74, 56, 6, 1, -1], [84, 58, 8, 1, 1], [98, 60, 10, 2, -2], [114, 62, 11, 2, 2], [131, 64, 13, 2, 1]];
function fence(k, S) {
  var i, p, q, y, x, a = nq(k, '#e4d0d4'), b = nq(k, '#a08ca4'), c = nq(k, '#6c6088'), h, n, f, v, u, dr = S.cv, m;
  for (i = 0; i < 6; i++) { p = FEN[i]; q = FEN[i + 1]; for (n = 0; n < 2; n++) { h = n ? 0.42 : 0.84; x = p[0] + p[4] * h; y = p[1] - p[2] * h; u = q[0] + q[4] * h; v = q[1] - q[2] * h; if (n && i === 3) { v = q[1] - 1; } ln9(x, y, u, v, i > 3 ? a : b); if (i > 2) ln9(x, y + 1, u, v + 1, i > 3 ? b : c, i > 3 ? 1 : 0.6); if (S.cov > 0.5) ln9(x, y - 1, u, v - 1, k.sc, S.cov); if (S.ice > 0.3 && i > 1) for (m = x + 3; m < u - 1; m += 4) { f = (m - x) / (u - x); R9(m | 0, Math.round(y + (v - y) * f) + 2, 1, 1 + (m & 1), k.wt); } } }
  for (i = 0; i < 7; i++) { p = FEN[i]; for (y = 0; y < p[2]; y++) { x = Math.round(p[0] + p[4] * y / p[2]); R9(x, p[1] - y, p[3], 1, a); if (p[3] > 1) R9(x + 1, p[1] - y, 1, 1, b); } x = Math.round(p[0] + p[4]); if (S.cov > 0.4) R9(x, p[1] - p[2], p[3], 1, k.sc); }
  /* the drift: snow piles up against the weather side, over the lower rail */
  if (dr > 0.05) for (x = 58; x < W; x++) { f = (x - 58) / 70; y = 55 + f * 9; h = (3 + f * 7) * dr * (0.35 + 1 * n2(x * 0.1 + 2, 4)) * Math.min(1, (x - 57) / 8); for (n = 0; n < h; n++) dot9(x, y - n, n > h - 1.5 ? k.wt : n > h * 0.45 ? k.dr9 : n > 1 ? k.sc2 : k.sc); }
}
/* tall grass in front: long stems with heavy heads that bow to the wind */
var STM = (function () { var a = [], i, x, h; for (i = 0; i < 76; i++) { x = i < 34 ? 97 + hsh(i * 5 + 1) * 31 : 56 + ((i * 7) % 5) * 9.5 + hsh(i * 5 + 1) * 6; h = i < 34 ? 6 + (x - 97) * 0.2 + hsh(i * 3) * 6 : 3 + hsh(i * 3) * 5.5; a.push([x, h, hsh(i * 13), 64.4, i < 34 || i % 9 === 0]); } return a.sort(function (p, q) { return q[1] - p[1]; }); })();
function p9(i) { return ((i * 7) % 38) / 42; }
function stems(k, S, Q) {
  var i, p, j, h, b, x, y, g = S.cov, q = mix(Q[10], Q[9], 0.35), q2 = mix(Q[9], Q[8], 0.5), hd = mix(Q[8], nq(k, '#ffd870'), 0.5), hl = mix(hd, k.wt, 0.45), w, f, wn = S.wn; if (g > 0.4) hl = k.sc;
  for (i = 0; i < 76; i++) { if (i & 1 && g > 0.1 + p9(i)) continue; p = STM[i]; h = p[1] * (1 - g * 0.3); w = sht(p[0] * 0.6 + 600 - S.gp * 16 + 4096, 60) - 0.4; b = h * (0.1 + wn * 0.5 + wn * w * 1.1) + Math.sin(k.t * (1.1 + wn * 1.2) + p[2] * 7) * (0.5 + wn * 0.8); b = clamp(b, -2, h * 0.95); for (j = 0; j < h; j++) { f = j / h; x = p[0] + b * f * f; y = p[3] - j + Math.max(0, b - h * 0.4) * f * f * 0.5; dot9(x, y, f > 0.45 ? q2 : q); } x = p[0] + b; y = p[3] - h + Math.max(0, b - h * 0.4) * 0.5; if (p[4]) { f = b > h * 0.4 ? 1 : 0; dot9(x, y, hd); dot9(x + f, y - 1 + f, hl); dot9(x + 1, y, hd); dot9(x - (f ? 1 : 0), y + 1 - f, hd); } }
}

/* ---------- ground fog: a white sea with a slow swell. The far bank lies behind the farm, the near one in front of it ---------- */
function sea(k, S, Q, near) {
  var v = S.fg, x, y, i, j, a, tp, l, t = k.t, c = k.fq, q, b; if (v < 0.02) return; for (x = 0; x < W; x++) { tp = near ? 48.4 + (n2(x * 0.05 - t * 0.07, 3) - 0.5) * 5.4 + (n2(x * 0.16 - t * 0.12, 9) - 0.5) * 1.6 : 41.6 + (n2(x * 0.035 - t * 0.04 + 20, 5) - 0.5) * 3.6 + (n2(x * 0.13 - t * 0.07, 12) - 0.5) * 1.2; tp += (1 - v) * 14; b = near ? 60 - 3 * n2(x * 0.05 + t * 0.03, 30) - (1 - v) * 6 : 54;
    for (y = Math.max(30, Math.floor(tp)); y < b; y++) { l = y - tp; a = Math.min(1, l + 1) * Math.min(1, (b - y) / 4) * (near ? 0.93 : 0.96) * Math.min(1, v * 1.5); j = l < 1.4 ? 0 : l * (near ? 0.2 : 0.3) + (n2(x * 0.06 - t * (near ? 0.09 : 0.05), y * 0.3 + (near ? 40 : 20)) - 0.42) * 3.4; q = c[j < 0.8 ? 0 : j < 1.7 ? 1 : j < 2.6 ? 2 : 3]; i = (y * W + x) * 3; fb[i] += (q[0] - fb[i]) * a; fb[i + 1] += (q[1] - fb[i + 1]) * a; fb[i + 2] += (q[2] - fb[i + 2]) * a; } }
}
/* ---------- things that pass ---------- */
/* a tumbleweed: an open tangle, never a ball. It leaps, comes down, leaps again */
var TWD = [['..a.a..', '.a.baa.', 'ab.a.b.', '.aab.aa', 'a.b.ab.', '.ab.a..', '...a.a.'], ['.a..a..', '..aba.a', 'a.b.ab.', '.ba.ba.', 'ab.a..a', '.a.bab.', '..a.a..'], ['...a.a.', 'a.ab.a.', '.b.aab.', 'aa.b.ba', '.ab.ab.', '.a.ba.a', '..a..a.']];
function weed(k, S) { var T = S.tb, h, f, m, x, y, L, a, b; if (!T.on) return; f = (T.x / 27) % 1; if (f < 0) f += 1; h = 4 * f * (1 - f) * (4 + S.wn * 8) * (0.7 + 0.5 * hsh(Math.floor(T.x / 27) + 9)); m = Math.floor((T.x + 500) / 5) % 3; L = TWD[m]; a = nq(k, '#e8bc7c'); b = nq(k, '#b07c78'); for (x = -3; x <= 3; x++) dot9(T.x + x, 61, k.shq, 0.4); for (y = 0; y < 7; y++) for (x = 0; x < 7; x++) { m = L[y][x]; if (m !== '.') dot9(T.x - 3 + x, 54 + y - h, m === 'a' ? a : b); else if ((x - 3) * (x - 3) + (y - 3) * (y - 3) < 8) dot9(T.x - 3 + x, 54 + y - h, b, 0.5); } }
/* far bison running down the wind before the weather */
var BI9 = [[['...hhh.', 'bbbhhhh', 'bbbbhhd', 'l.l.ll.'], ['...hhh.', 'bbbhhhh', 'bbbbhhd', '.ll..l.']], [['..hhh..', '.bbhhhh', 'bbbbhhd', 'b.l..l.'], ['..hhh..', '.bbhhhh', 'bbbbhhd', '..ll.l.']], [['..hh.', 'bbhhh', 'bbbhd', 'l..l.'], ['..hh.', 'bbhhh', 'bbbhd', '.ll..']]], HDP = [[0, 0, 0], [-10, 1, 1], [-19, 0, 0], [-26, 1, 2], [-35, 1, 1], [-45, 0, 0]];
function herd(k, S) { var G = S.hd, i, p, L, x, y, X, Y, c, q, P; if (!G.on) return; P = { h: nq(k, '#7c4850'), b: nq(k, '#b87858'), d: nq(k, '#4c3450'), l: nq(k, '#5c3c50') }; for (i = 0; i < 6; i++) { p = HDP[i]; X = Math.round(G.x + p[0]); if (X < -8 || X > W) continue; q = (G.x * 0.16 + i * 0.37) % 1; if (q < 0) q += 1; L = BI9[p[2]][q < 0.5 ? 0 : 1]; Y = 52 + p[1] - (q > 0.25 && q < 0.5 ? 1 : 0); for (x = 0; x < 6; x++) dot9(X + x, 56 + p[1], k.shq, 0.35); for (y = 0; y < 4; y++) for (x = 0; x < L[y].length; x++) { c = L[y][x]; if (c !== '.') dot9(X + x, Y + y, P[c]); } if (S.pud < 0.2 && S.cov < 0.3) { dot9(X - 2, 55 + p[1], k.rd, 0.6); dot9(X - 3 - (i & 1), 54 + p[1], k.rd, 0.4); } } }
/* dust off the dry road in the gale */
function dust(k, S) { var v = smooth01(S.w[2], 0.3, 1), x, y, a, q = mix(k.rd, k.wt, 0.3), s = S.gp * 13; if (v < 0.03) return; for (y = 48; y < 62; y++) for (x = Math.round(rl(y)); x < rr(y) + 26 && x < W; x++) { a = n2((x - s) * 0.06 + 900, y * 0.34 + 50) - 0.56 - Math.max(0, x - rr(y)) * 0.006; if (a > 0) dot9(x, y, q, v * (a > 0.1 ? 0.6 : 0.34)); } }
function events(k, S, on) {
  var T = S.tb, G = S.hd, dt = k.dt, E = TUM[on], F = HER[on]; 
  if (T.on) { T.x += dt * (16 + S.wn * 26); if (T.x > 134) { T.on = false; T.t = 0; } } else { T.t += dt; if (E && T.t > E) { T.on = true; T.x = -6; } }
  if (G.on) { G.x += dt * 21; if (G.x > 180) { G.on = false; G.t = 0; } } else { G.t += dt; if (F && G.t > F) { G.on = true; G.x = -8; } }
  S.tr += dt * 3.6; if (S.tr > 214) S.tr -= 226;
}
/*          clear partly windy cloudy fog rain downp hail sleet snow light storm */
var TUM = [16, 22, 5, 0, 0, 0, 0, 0, 0, 0, 17, 9], HER = [30, 21, 15, 24, 0, 0, 0, 0, 0, 26, 20, 12];

/* ---------- what falls ---------- */
var RATE = [0, 0, 0, 0, 0, 0.32, 0.95, 0.26, 0.4, 0.5, 0, 0.6], KIND = [-1, -1, -1, -1, -1, 0, 1, 2, 3, 4, -1, 5], SLN = [0.34, 0.05, 0.14, 0.24, 0.3, 0.8], VEL = [64, 104, 74, 50, 6.6, 92];
function rnd(S) { S.rs = (S.rs * 16807) % 2147483647; return S.rs / 2147483647; }
function pick9(S, q, warm) {
  var r = rnd(S), z = 0, m, a = rnd(S), b = rnd(S), l = 46 + b * b * 4 + b * 13, X; q.k = -1; for (m = 0; m < 6; m++) { z += S.I[m]; if (r < z) { q.k = m; break; } } q.w = rnd(S) * 0.8; if (q.k < 0) return; X = a * 128; q.g = 1; if (X > 100 && b < 0.66) { l = X > 121 ? 32 : 36 + b * 10; q.g = 2; }
  q.y = warm ? rnd(S) * 60 : -2 - rnd(S) * 26; q.s = SLN[q.k]; q.l = l; q.x = X - q.s * (l - q.y); q.b = 0; q.h = rnd(S) * 6; q.v = VEL[q.k] * (0.85 + rnd(S) * 0.3); if (q.y > l) q.y = l - 1;
}
function fall(k, S, fresh) {
  var i, j, q, n = 170, A = S.dp, I = S.I, to, L, x, y, c1 = k.r1, c2 = k.r2, cs = k.wt, f, sum = 0;
  for (i = 0; i < 6; i++) { to = KIND[S.on] === i && S.ct > 3 ? RATE[S.on] : 0; I[i] = to > I[i] ? Math.min(to, I[i] + k.dt * (0.012 + I[i] * 0.45)) : Math.max(to, I[i] - k.dt * (0.02 + I[i] * 0.4)); sum += I[i]; }
  if (fresh) { S.rs = 4711; for (i = 0; i < 6; i++) I[i] = KIND[S.on] === i ? RATE[S.on] : 0; for (i = 0; i < n; i++) { A.push({ k: -1, w: 0.01, f: i % 3 ? 1 : 0.7, x: 0.5, y: 0.5, s: 0.1, l: 0.5, g: 0, b: 0, h: 0.5, v: 0.5, vy: 0.5 }); pick9(S, A[i], 1); } }
  if (sum < 0.003 && !S.live) return; S.live = false;
  for (i = 0; i < n; i++) { q = A[i]; if (q.k < 0) { q.w -= k.dt; if (q.w < 0 && sum > 0.004) pick9(S, q, 0); continue; } S.live = true;
    if (q.b) { q.vy += 95 * k.dt; q.y += q.vy * k.dt; q.x += q.s * k.dt; if (q.y > q.l) { q.y = q.l; q.b++; q.vy = -14; if (q.b > 4) { q.k = -1; continue; } } dot9(q.x, q.y - 1, cs); dot9(q.x + 1, q.y - 1, cs); dot9(q.x, q.y, cs); dot9(q.x + 1, q.y, c2); continue; }
    if (q.k === 4 && KIND[S.on] !== 4 && rnd(S) < k.dt * 0.22) { q.k = -1; continue; }
    q.y += q.v * k.dt; q.x += q.v * q.s * k.dt;
    if (q.y >= q.l) { if (q.k === 2) { q.b = 1; q.vy = -14 - rnd(S) * 13; q.s = rnd(S) * 14 - 5; if (q.g === 2) { q.l = 52 + rnd(S) * 9; q.s = 3 + rnd(S) * 8; q.g = 1; } continue; } if (q.k !== 4 && S.spl.length < 40) S.spl.push([q.x, q.l, 0.01]); pick9(S, q, 0); continue; }
    x = q.x; y = q.y; if (q.k === 4) { x = Math.round(x + Math.sin(k.t * 0.9 + q.h) * 1.8); y = Math.round(y); dot9(x, y, cs); if (q.f === 1) { dot9(x + 1, y, cs); dot9(x, y + 1, cs); dot9(x + 1, y + 1, c2); } continue; } if (q.k === 2) { dot9(x, y, cs); dot9(x + 1, y, cs); dot9(x, y + 1, cs); dot9(x + 1, y + 1, c2); continue; }
    if (q.k === 3) { if (i & 1) { dot9(x, y, cs); dot9(x + 1, y, cs); dot9(x, y + 1, c2); } else for (j = 0; j < 3; j++) dot9(x - j * q.s, y - j, c2, 0.9 - j * 0.2); continue; }
    L = (q.k === 1 ? 9 : q.k === 5 ? 6 : 4) - (q.f < 1 ? 2 : 0); for (j = 0; j < L; j++) dot9(x - j * q.s, y - j, j < 2 && q.f === 1 ? c1 : c2, (q.f < 1 ? 0.5 : 0.85) * (1 - j / L * 0.6)); }
  for (i = S.spl.length - 1; i >= 0; i--) { q = S.spl[i]; q[2] += k.dt * 3.6; f = q[2]; if (f > 1) { S.spl.splice(i, 1); continue; } dot9(q[0] - 1 - f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); dot9(q[0] + 1 + f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); }
}
/* hailstones lying, pools in the grass */
function stones(k, S) { var i, v = S.stn, x, y; if (v < 0.03) return; for (i = 0; i < 70; i++) { if (hsh(i * 3 + 9) > v) continue; y = 47 + Math.pow(hsh(i * 11), 0.8) * 16; x = hsh(i * 7 + 2) * 128; R9(x | 0, y | 0, y > 54 ? 2 : 1, 1, k.wt); if (i & 1 && y > 53) R9((x | 0) - 1, (y | 0) + 1, 4, 1, k.sc2); } }
var PUD = [[72, 60, 8], [86, 55, 9], [10, 53, 9], [100, 58, 7], [6, 61, 7], [66, 52, 6], [118, 56, 8]];
function pools(k, S, Q) { var v = S.pud, i, p, r, w = Q[11], e = k.sc, l = k.wl, t; if (v < 0.05) return; for (i = 0; i < 7; i++) { p = PUD[i]; r = Math.round(p[2] * clamp(v * 1.6 - i * 0.09, 0, 1)); if (r < 2) continue; R9(p[0] - r, p[1], r * 2 + 1, 1, w); R9(p[0] - r + 2, p[1] - 1, r * 2 - 3, 1, w); R9(p[0] - r + 3, p[1] + 1, r * 2 - 4, 1, w); t = Math.round((k.t * 2 + i * 5) % (r * 2)); R9(p[0] - r + Math.max(1, t - 1), p[1], 3, 1, l); if (S.ice > 0.2) { R9(p[0] - r - 1, p[1], 3, 1, e); R9(p[0] - r + 1, p[1] - 1, 3, 1, e); R9(p[0] + r - 2, p[1] + 1, 4, 1, e); R9(p[0] + r - 1, p[1], 3, 1, e); } } }
/* long shadows away from the low sun or the moon */
function shades(k, S) { var v = Math.max(k.sun, k.moon * 0.6), i, n, q = k.shq, a, y; v = Math.max(v, S.w[10] * k.dw * 0.6); if (k.dw > 0.5) { for (i = 0; i < 30; i++) dot9(100 + i, 52, q, 0.4); return; } if (v < 0.04) return; for (n = 0; n < 34; n++) { a = 0.5 * v * (1 - n / 44); dot9(94 + n, 53 + (n > 12 ? 1 : 0), q, a); if (n > 5) { dot9(94 + n, 52, q, a * 1.3); dot9(94 + n, 54, q, a); } dot9(11 + n, 59 + n * 0.08, q, a * 1.2); dot9(11 + n, 60 + n * 0.08, q, a); if (n < 18) dot9(35 + n, 52, q, a); } for (i = 0; i < 6; i++) for (n = 0; n < FEN[i][2] * 2; n++) dot9(FEN[i][0] + 1 + n, FEN[i][1] + 1, q, 0.45 * v); }

/* ---------- the clockwork ---------- */
/*         clear partly windy cloudy fog rain downp hail sleet snow light storm */
var COV = [0, 0, 0, 0, 0, 0, 0, 0, 0.46, 1, 0, 0], FWS = [0, 0, 0, 0, 0, 0.42, 1.25, 0.1, 0.4, 0, 0, 0.5], WIN = [0.24, 0.36, 1, 0.2, 0.04, 0.22, 0.14, 0.36, 0.34, 0.1, 0.1, 1.15],
  LMP = [0, 0, 0, 0, 0.7, 0.6, 0.9, 0.3, 0.6, 0.4, 0.5, 1], CLR = [1, 0.85, 1, 0, 0.8, 0, 0, 0.5, 0, 0, 0.8, 0], MOO = [0, 1, 1, 0, 0.9, 0, 0, 0.55, 0, 0, 0.8, 0], SUV = [1, 1, 1, 0, 0.8, 0, 0, 0.5, 0, 0, 0.8, 0], SFT = [0, 0, 0, 1, 0, 0.8, 0, 0, 0.6, 0, 0, 0];
function near(a, b, r) { return a + clamp(b - a, -r, r); }
function clock(k, S, on, fresh) {
  var i, e = 1 - Math.exp(-k.dt * 0.5), w = S.w, dt = k.dt, td, z = 0, wet; for (i = 0; i < 12; i++) { S.v[i] += ((i === on ? 1 : 0) - S.v[i]) * e; w[i] += (S.v[i] - w[i]) * e; if (w[i] < 0.0015 && i !== on) w[i] = 0; z += w[i]; } for (i = 0; i < 12; i++) w[i] /= z;
  S.el += (k.el - S.el) * (1 - Math.exp(-dt * 0.35)); k.el = S.el; td = k.el > (S.td === 0 ? 0.32 : 0.4) ? 0 : k.el > (S.td === 2 ? -0.08 : -0.16) ? 1 : 2; S.td = td;
  k.dw = clamp((k.el - 0.12) / 0.5, 0, 1); if (k.dw > 0.996) k.dw = 1; if (k.dw < 0.004) k.dw = 0; k.nW = k.dw > 0 ? 0 : 1 - clamp((k.el + 0.4) / 0.5, 0, 1); if (k.nW > 0.996) k.nW = 1; k.uW = 1 - k.dw - k.nW;
  function go(n, to, r, d) { if (fresh) S[n] = to; else if (S.ct > d) S[n] = near(S[n], to, r * dt); }
  go('cov', COV[on], 0.085, on > 6 && on < 10 ? 5 : 2.5); go('fw', FWS[on], 0.09, 4); go('wn', WIN[on], 0.15, 0); go('stn', on === 7 ? 1 : 0, 0.11, on === 7 ? 5 : 1.5); go('fg', on === 4 ? 1 : 0, 0.12, 0.5); go('pud', on === 6 ? 1 : on === 8 ? 0.62 : on === 11 ? 0.3 : on === 5 ? 0.24 : 0, 0.1, 5);
  go('lamp', td > 0 ? 1 : LMP[on], 0.4, 1.5); go('cv', on === 9 ? 1 : on === 8 ? 0.22 : 0, 0.08, 5); go('ice', on === 8 ? 1 : on === 9 ? 0.4 : 0, 0.08, 5); go('sf', SFT[on], 0.12, 2); go('tw', on === 11 ? 1 : 0, 0.11, on === 11 ? 7 : 0);
  /* a rainbow only when rain, downpour, hail or sleet has given way to a brighter sky by day */
  if (S.on !== S.pon) { if ((S.on === 0 || S.on === 1) && S.pon > 4 && S.pon < 9) S.bt = 0; else S.bt = -1; S.pon = S.on; } if (S.bt >= 0) S.bt += dt; S.bw = near(S.bw, S.bt > 5 && S.bt < 82 && k.dw > 0.6 ? 1 : 0, dt * (S.bt > 0 && S.bt < 82 ? 0.18 : 0.1));
  S.gp += dt * (0.12 + S.wn * 1.35); S.wp += dt * (0.35 + Math.min(1.1, S.wn) * 2); S.so += dt * (2.2 + S.wn * 2); S.bx = 66 + 34 * Math.sin(k.t * 0.13 + 1); for (i = 0; i < 12; i++) if (w[i] > 0) S.cx[i] += dt;
  k.clr = 0; k.sun = 0; k.moon = 0; for (i = 0; i < 12; i++) { k.clr += w[i] * CLR[i]; k.sun += w[i] * SUV[i]; k.moon += w[i] * MOO[i]; } k.sun *= k.uW; k.moon *= k.nW; k.shade = w[1] * (1 - 0.35 * k.nW) + w[7] * 0.3 + w[2] * 0.6 + w[3] * 0.25;
}
var DL = [0, 0, 0, 0.12, 0.1, 0.2, 0.2, 0.04, 0.24, 0.06, 0.04, 0.24];
function palette9(k, S, Q) {
  var i, w = S.w, dull = 0, d = k.dw, u = k.uW, n = k.nW, g = w[6] * 0.5 + w[11] * 0.5 + w[5] * 0.25 + w[8] * 0.2; for (i = 3; i < 12; i++) dull += w[i] * DL[i]; k.tc = {}; k.G = []; k.M = [0.5, 0.5, 0.5]; k.A = [0.5, 0.5, 0.5];
  var MU = [0.94, 0.76, 0.76], MN = [0.52, 0.62, 0.84], AU = [8, 6, 16], AN = [16, 22, 38];
  for (i = 0; i < 3; i++) { k.M[i] = (d + MU[i] * u + MN[i] * n) * (1 - dull) * (1 - 0.12 * g); k.A[i] = AU[i] * u + AN[i] * n + (Q[4][i] * 0.5 + Q[2][i] * 0.42) * dull; }
  k.wt = T3(k, '#ffffff', '#fff0e0', '#d4e2ff'); k.sc = mix(T3(k, '#ffffff', '#ffe4dc', '#c8d8f8'), Q[2], w[8] * 0.5); k.sc2 = mix(T3(k, '#ccdaf4', '#c4a8cc', '#90a8dc'), Q[4], w[8] * 0.35); k.shq = mix(T3(k, '#3c5c9c', '#4c3c7c', '#122458'), Q[10], 0.35); k.gq = mix(mix('#fff0c8', '#ffe4d4', u), '#e8e4ff', n); k.sunq = C('#fff4c0'); k.moq = C('#fff8e4'); k.mo2 = C('#d4d8e4'); k.sta = C('#c4d4fc'); k.stb = C('#fff4d8'); k.rq = mix(mix(Q[3], Q[4], 0.45), Q[2], 0.1); k.r1 = mix(nq(k, '#f4faff'), k.wt, 0.4); k.r2 = mix(nq(k, '#c4d4f0'), Q[5], 0.35);
  k.rd = mix(nq(k, '#f6d8a8'), Q[8], 0.12); k.rd2 = mix(nq(k, '#d8a488'), Q[9], 0.12); k.wl = mix(Q[11], k.wt, 0.5); k.tq = mix(Q[3], Q[4], 0.6); k.tq2 = mix(Q[5], Q[4], 0.3); k.bmq = T3(k, '#fff4c0', '#ffd898', '#c4dcff'); k.dr9 = mix(k.sc2, k.shq, 0.24); k.fq = [Q[6], mix(Q[6], Q[5], 0.7), mix(Q[5], Q[4], 0.55), mix(Q[4], Q[3], 0.3)];
}
function newstate(k, on) {
  var S = { on: on, pon: on, td: k.el > 0.36 ? 0 : k.el > -0.12 ? 1 : 2, w: new Float64Array(12), v: new Float64Array(12), ct: 99, el: k.el, cx: new Float64Array(12), cov: 1e-9, fw: 1e-9, wn: 1e-9, stn: 1e-9, fg: 1e-9, pud: 1e-9, cv: 1e-9, ice: 1e-9, sf: 1e-9, tw: 1e-9, lamp: 1e-9, gp: 0.5, wp: 0.5, so: 0.5, lf: 1e-9, lx: 70, ly: 10, bw: 1e-9, bt: -1 - 1e-9, bx: 60.5, tx: 70.5, tr: 66.5, fr: 0, kb: new Float32Array(CN * 3), sb: new Float64Array(W),
    tb: { on: false, x: -6.5, t: on === 2 ? 3.5 : 8.5 }, hd: { on: false, x: -8.5, t: on === 2 || on === 11 ? 9.5 : 14.5 }, I: new Float64Array(6), dp: [], spl: [], live: true }; S.w[on] = S.v[on] = 1; return S;
}
function stage(k, S, Q, fresh) {
  var i, v, f = S.lf; S.sf *= 1 - 0.45 * k.nW; beam(k, S, Q, 14, 57); S.sf /= 1 - 0.45 * k.nW; pools(k, S, Q); stones(k, S); shades(k, S); dust(k, S);
  sea(k, S, Q, 0); trainlamp(k, S); poles(k, S, 0); windpump(k, S); barn(k, S); herd(k, S); sea(k, S, Q, 1); poles(k, S, 1); weed(k, S); fence(k, S); stems(k, S, Q);
  if (f > 0.05) { v = 0.34 * f * S.w[10] + 0.2 * f * S.w[11]; for (i = 45 * W * 3; i < CN * 3; i += 3) { fb[i] += (k.gq[0] - fb[i]) * v * 0.4; fb[i + 1] += (k.gq[1] - fb[i + 1]) * v * 0.4; fb[i + 2] += (k.gq[2] - fb[i + 2]) * v * 0.4; } }
  for (i = 0; i < k.G.length; i++) { v = k.G[i]; if (v[4] > 0.02) halo(v[0], v[1], v[2], v[3], v[4]); }
  fall(k, S, fresh);
}
W3.add({ id: 'stormplain', name: 'Storm Plain', how: 'An immense prairie under a mighty sky, nobody about: a straight dirt road and telegraph poles run to the edge of the world, a freight train crawls past a far grain elevator, a wind pump turns beside a red barn with a silver silo, tall grass and a leaning fence stand in front. Weather always comes from the left and each one is another great sky. Clear: high mares\' tails, at night the Milky Way. Partly: ranks of flat-based clouds, their shadows race over the grass. Windy: long drawn-out clouds, bowed grass, tumbleweed. Cloudy: a low deck in rolls, a shaft of light wanders. Fog: a white sea with barn and wind pump standing out of it, the train is only a lamp. Rain: slanting curtains arrive one after another. Downpour: road and hollows fill. Hail: a green sky and a white strip across the plain. Sleet: torn scud, ice weighs down the wires. Snow: drifts against the fence. Lightning: a far thunderstorm glows from within. Storm: a turning shelf cloud and a slim far twister. Now and then bison run',
  ev: [],
  draw: function (c, o) {
    var k = wk(c, o), S = c.st.sp9, on = o.page && IX[o.page] !== undefined ? IX[o.page] : k.storm ? 11 : k.snow ? 9 : k.rain ? 5 : k.cloudy ? 3 : o.wind >= 20 ? 2 : 0, fresh = !S, w, Q, R; place(); sky0();
    if (fresh) S = c.st.sp9 = newstate(k, on);
    if (S.on !== on) { S.on = on; S.ct = 0; } S.ct += k.dt; S.fr++;
    clock(k, S, on, fresh); w = S.w; Q = tints(k, w); palette9(k, S, Q); flash(k, S); events(k, S, on);
    /* sky one frame, land the next */
    if (fresh || S.fr & 1) { if (!fresh) fb.set(S.kb); R = steps([Q[3], Q[4], mix(Q[4], Q[5], 0.55), Q[5], Q[6]]); skyfill(k, S, Q); milky(k, S); lights(k, S, Q); rainbow(k, S); clouds(k, S, R); lower(k, S, R, 1); lower(k, S, R, 8); curtains(k, S, k.rq); shaft(k, S); tower(k, S, Q); shelf(k, S, R); if (fresh) plain(k, S, Q); far(k, S, Q); S.kb.set(fb); } else { fb.set(S.kb); plain(k, S, Q); S.kb.set(fb); }
    stage(k, S, Q, fresh);
  } });
