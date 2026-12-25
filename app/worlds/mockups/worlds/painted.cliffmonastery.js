/* Cliff Monastery without people: white, ochre and red halls under gold climb a sheer wall on timber props; a stair cut in the rock, a long thin fall that drives a mill wheel and its rope,
   a plank bridge to the bell on its needle of rock, a great snow range opposite and the valley clouds that rise and sink below. The wind comes over the wall from the right. */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
function sp(s) { return s.split(' ').map(C); }
/* sky top, middle, horizon | cloud deep, shade, light, crest | peak shade, peak lit | forest, valley, river | rock light, middle, shade | grass */
var PD = [
  '#1c7ccc #5cbcec #dcf4f0 #78a4d8 #b0ccec #eef6ff #ffffff #8cb4e0 #fcfeff #5c98b0 #9cd0a0 #c4f0fc #ffdca4 #f0ac84 #b07c98 #a4d860',
  '#3c78cc #88bcea #f8eedc #7c88c0 #b0bce0 #f6f0f0 #fffdf6 #94acd8 #fff8ec #6c94b0 #a8cc9c #c4e4f4 #ffd8a0 #e8a088 #a87898 #b0d468',
  '#0898c0 #50d0dc #e4fce4 #88ccdc #bce8ec #f0fffa #ffffff #84c4d4 #ffffff #4ca0a8 #98dc9c #b8f8f4 #ffe89c #f4b878 #b08490 #b8ec5c',
  '#a0aebe #bccad0 #ece8da #8c9cb4 #a8b8c6 #ccd6dc #e8ecea #a8b8cc #eef0ee #7c9cac #a8c0a4 #d0dee4 #e8c8a4 #c89c90 #947c98 #a0bc7c',
  '#ccdce4 #e0eaea #faf4e8 #c4d2dc #d6e2e4 #eaf0ec #fcfaf2 #b4c8d8 #faf8f4 #a0bac4 #c4d8c8 #dce8ea #f4dcbc #d8b8ac #b4a0b4 #b8cca0',
  '#587c98 #84a4b4 #bcd2d0 #547490 #6c8ca4 #8ca8b8 #acc2c8 #7c9cb4 #c8d8dc #4c7c8c #84ac94 #b0ccd4 #dcb498 #b48888 #80708c #8cb870',
  '#545c94 #7480ac #a8b0c8 #4c5488 #646e9c #8088b0 #a0a8c4 #6c7ca8 #b0bcd4 #4c6c90 #7c9ca0 #bcc8e0 #b49cac #8c7c9c #685c88 #7ca088',
  '#1868c4 #68b0ec #f0faff #6480c0 #98b4e0 #e6f0ff #ffffff #88acd8 #ffffff #5c90b4 #9cc8b0 #b0e0f8 #ffe0b4 #e8a894 #a87ca4 #a4d480',
  '#8a9498 #a6aeae #d6d4c6 #747e88 #8a969c #a8b2b4 #c8ccc6 #98a4ac #d8dcd8 #74888c #a0ac9c #b8c4c4 #ccb8a8 #a89490 #7c7488 #a0b090',
  '#8098d0 #a8bce4 #d4dcee #8498c8 #a4b4dc #c4d0ee #e0e8f8 #a8bce0 #f4f8ff #88a4c4 #b8cce0 #a4c4ec #ecccc0 #c49cb0 #8c7cac #b4c8b0',
  '#3480b0 #88c8d0 #fcf0bc #7474a4 #9c98c0 #dcccd4 #fff4e0 #90acc0 #fff4dc #6c9ca4 #b0cc90 #d4ece4 #ffd890 #eca074 #a4748c #c0d868',
  '#4c6074 #6c8490 #ecd490 #445468 #5a6c7c #74868e #98a6a4 #6c8490 #b4bcb0 #4c7078 #84987c #b8c4ac #c0a48c #947c84 #645c78 #84a068'
].map(sp);
var PU = [
  '#243c80 #7880b8 #f8c89c #6c6ca4 #a88cb0 #f8b898 #ffdcb0 #6470a8 #ffb46c #34508c #3c6088 #a8b4dc #ffac64 #d87c70 #604c8c #5c8878',
  '#4c3c88 #a86cac #ffb0a0 #6c5098 #b070a8 #f8a0a0 #ffd0b0 #7860a8 #ffa890 #4c4888 #585c94 #d0a8cc #ff9c80 #cc6c80 #5c4488 #747c80',
  '#10607c #4ca4a4 #f8e080 #4c8898 #90b09c #f4d488 #fff0b0 #4c8098 #ffd880 #20587c #34748c #a8d8cc #ffc860 #dc8c60 #584c80 #649c70',
  '#5c6480 #90909c #f0b890 #54587c #74708c #a48c98 #dcb0a0 #686c8c #d0a49c #445478 #5c6c84 #b0a8b8 #d0a08c #a07880 #5c5078 #707c74',
  '#9088a8 #c4a8b0 #fce0bc #a090b0 #c0a8b8 #e4c8b8 #fce4c8 #9c8cb0 #fcd4b4 #7c80a4 #a09cb0 #dcc8c8 #e4b49c #b890a0 #7c6c98 #98a090',
  '#284468 #54708c #c8b0a0 #28405c #40587a #647890 #a09ca4 #4c6484 #a8a0a8 #2c5068 #4c7078 #b4b4b8 #b08c88 #806878 #484468 #508068',
  '#3c3468 #5c5484 #987c94 #342e5c #4a4474 #645c88 #887898 #504c7c #8880a0 #343c68 #505878 #a090b0 #8c7090 #645478 #403864 #4c6870',
  '#1c48a0 #70a0d0 #fce4a8 #5c68a4 #9490b8 #f8c49c #ffecc8 #6480b4 #ffd08c #2c5890 #4c7c90 #c0d4dc #ffbc78 #d8887c #5c5090 #709c80',
  '#5c6470 #80808c #ccac94 #50586a #686c7a #888088 #b09c98 #646c80 #b0a4a4 #485868 #6c7478 #b0a8a8 #a89090 #807078 #504c68 #788478',
  '#4c60ac #9888c0 #fcbcb4 #5c64a8 #8c80b4 #c8a0b8 #f4c4c4 #7078b4 #ffc4b8 #4c609c #8090bc #c0b0dc #f0a89c #b47c98 #5c5090 #8898a0',
  '#145064 #488890 #fcc480 #344868 #5c6080 #a87c88 #fcb888 #4c7088 #fcb878 #205468 #3c6c74 #b8c4ac #fcac68 #c87868 #544470 #648460',
  '#303a54 #50586c #f09458 #2c3448 #3e485c #585e70 #987870 #484e68 #a87868 #303e54 #4c5858 #c89070 #a07868 #705460 #403850 #58684c'
].map(sp);
var PN = [
  '#101c54 #284888 #7098c8 #2c3c74 #4c64a0 #7c98cc #bcd0f4 #405c9c #c0d4f8 #203c70 #2c5478 #b0d0f8 #8498cc #5c689c #383c74 #3c7078',
  '#201c5c #443c8c #8c88c4 #3c3878 #5c58a0 #9490d0 #d0ccf8 #5454a0 #c8c4f4 #343878 #405488 #c0c4f8 #9890cc #6860a0 #403878 #54708c',
  '#08384c #14687c #68b8bc #1c5068 #3c7c8c #74b0bc #b8e8e8 #30708c #b8ece8 #145060 #207074 #a8e8e8 #80b0b8 #507c8c #2c4c68 #408874',
  '#303c5c #546480 #98a8b8 #2c3854 #445470 #647490 #94a4b8 #506080 #a0b0c4 #344864 #486474 #a4b4c4 #7c88a4 #586484 #384064 #54747c',
  '#344460 #4c6480 #a8bcc8 #3c4e68 #506a84 #7890a4 #bcd0dc #5c7490 #b0c4d4 #3c5874 #587890 #acc4d0 #8494ac #606c90 #40486c #5c8084',
  '#1c3050 #345070 #7494a8 #203450 #304862 #4c6884 #7490a8 #385474 #88a4b8 #204860 #34606c #84a4b8 #68809c #48587c #2c3858 #3c7070',
  '#282450 #403c70 #7874a4 #24204c #342f60 #4c4c7c #7470a4 #3c4074 #807cb0 #283464 #3c5070 #8c90c0 #68649c #484478 #2c2c58 #3c6068',
  '#0c2470 #3060a8 #8cb8e4 #304888 #5070b0 #98b8e8 #e4f0ff #4068a8 #d0e4fc #1c4478 #30648c #b0d8fc #90a8d8 #6070a8 #38407c #4c8088',
  '#383e4a #545c64 #909498 #30343e #444a54 #60686e #8c9296 #505a68 #98a0a8 #384650 #546064 #98a0a8 #7c8088 #5a5c6c #3c3c54 #5c706c',
  '#2c3c70 #5068a4 #a4b4e0 #384880 #5468a8 #8498cc #bccaf4 #6078b4 #ccd8f8 #405890 #7088bc #84a4d8 #a0a4d0 #7074a8 #44487c #7088a0',
  '#101c44 #205070 #6ca0a4 #182440 #2c3c60 #4c648c #94acd0 #30587c #94b8c8 #184c5c #286464 #88bcbc #7894b0 #506484 #303a60 #3c7868',
  '#1c2230 #343e4c #7c8478 #1c2230 #2a3442 #404c5a #68747c #344050 #707c80 #243a44 #3a5050 #808c84 #646c7c #464c60 #2a2e46 #40605c'
].map(sp);
var PAPER = C('#fff4dc'), CN = W * H, CW = 192, CH = 40;
var NV = (function () { var a = new Float32Array(4096), i; for (i = 0; i < 4096; i++) a[i] = hsh(i * 4.37 + 31); return a; })();
/* smooth noise that repeats every p cells across */
function pn(x, y, p) { var i = Math.floor(x), j = Math.floor(y), f = x - i, g = y - j, a, b; f = f * f * (3 - 2 * f); g = g * g * (3 - 2 * g); i = ((i % p) + p) % p; a = (i + 1) % p; b = ((j + 1) & 63) << 6; j = (j & 63) << 6; var u = NV[j + i], v = NV[b + i]; u += (NV[j + a] - u) * f; v += (NV[b + a] - v) * f; return u + (v - u) * g; }
function n2(x, y) { return pn(x, y, 64); }
function fbm(x, y, p) { return pn(x, y, p) * 0.56 + pn(x * 2 + 7, y * 2 + 3, p * 2) * 0.29 + pn(x * 4 + 3, y * 4 + 9, p * 4 > 64 ? 64 : p * 4) * 0.15; }
function near(a, b, r) { return a + clamp(b - a, -r, r); }

/* ---------- the place, worked out once ---------- */
/* GT: 0 sky, 1 snow peaks, 2 forest ridges, 3 valley floor, 4 rock face, 5 top of a ledge, 8 stair, 9 built. MT names the stuff of what is built, SN how soon snow covers it (9 never), RF and RV the roof and the row on it */
var GT = null, GA, GB, GN, GC, GD, GR, MT, SN, RF, RV, RIM, TOPS;
var EDG = [[0, 95], [6, 92], [10, 90], [14, 86], [17, 85], [19, 81], [24, 79], [32, 78], [40, 79], [46, 81], [54, 83], [58, 81], [64, 79]];
var SPL = [[40, 46], [44, 45], [49, 43], [55, 44], [60, 41], [64, 39]], SPR = [[40, 60], [44, 59], [50, 58], [56, 60], [64, 64]];
function along(E, y) { var i = 0, a, b; while (i < E.length - 2 && y > E[i + 1][0]) i++; a = E[i]; b = E[i + 1]; return a[1] + (b[1] - a[1]) * clamp((y - a[0]) / (b[0] - a[0]), 0, 1) + (hsh(y * 3.3 + E[0][1]) - 0.5) * 1.5; }
/* flights of the stair, foot to head */
var STR = [[93, 51, 99, 46], [99, 45, 94, 41], [100, 38, 108, 32], [108, 31, 101, 24], [101, 23, 108, 16], [108, 15, 115, 10]];
/* what is built: colours */
var MC = ['', '#fff4e4', '#e4d4e0', '#bca8c8', '#c83c50', '#8c2c54', '#e8685c', '#fcc878', '#e49c68', '#b87468', '#fff4ac', '#ffd050', '#f0a83c', '#b87048', '#74d8bc', '#34a89c', '#24888c', '#1c5c74', '#b07460', '#744860', '#dca478', '#ece0dc', '#a890b0', '#6c4058'];
var RFX = [[90, 106, 9], [77, 97, 24], [74, 101, 33], [69, 91, 46], [107, 119, 26], [98, 108, 45], [50, 60, 32]];
/* peaks: summit x, summit y, left slope, right slope, ridge lean */
var PKS = [[8, 18.5, 0.85, 0.72, 0.22], [23, 25.5, 0.8, 0.62, 0.3], [37, 29.5, 0.62, 0.7, 0.2], [51, 31, 0.6, 0.55, 0.25], [66, 21, 0.7, 0.62, 0.3], [81, 28, 0.6, 0.5, 0.2]];
function river9(y) { var u = (y - 47) / 17; return 26 + Math.sin(u * 5.2 + 0.4) * (3 + u * 8) - u * 4; }
function put(x, y, w, h, m, s) { var i, j; for (j = y; j < y + h; j++) for (i = x; i < x + w; i++) { if (i < 0 || i >= W || j < 0 || j >= H) continue; var n = j * W + i; GT[n] = 9; MT[n] = m; SN[n] = s === undefined ? 9 : s; RF[n] = 0; } }
/* a curved roof with lifted corners: rows from the ridge down; tile rows alternate, the eave is dark */
function roof(id, L, c) { var n = L.length, i, r, x, m; for (i = 0; i < n; i++) { r = L[i]; for (x = r[0]; x <= r[1]; x++) { m = i === 0 ? c : i === n - 1 ? c + 3 : (x - r[0] + i) % 3 === 1 ? c + 2 : c + 1; if (i > 0 && i < n - 1 && x < r[0] + 2) m = c; put(x, r[2], 1, 1, m, 0.12 + i / n * 0.3 + hsh(x * 5.4 + r[2] * 23) * 0.35); RF[r[2] * W + x] = id; RV[r[2] * W + x] = i / Math.max(1, n - 1); } if (r[3]) { put(r[0] - 1, r[2] - 1, 1, 1, c); put(r[1] + 1, r[2] - 1, 1, 1, c + 1); } } }
function prop(x0, y0, x1, y1) { var n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0)), i; for (i = 0; i <= n; i++) { put(Math.round(x0 + (x1 - x0) * i / n), Math.round(y0 + (y1 - y0) * i / n), 1, 1, 20); put(Math.round(x0 + (x1 - x0) * i / n) + 1, Math.round(y0 + (y1 - y0) * i / n), 1, 1, 19); } }
function build() {
  var x, i;
  /* upper temple: red, one roof, on its own shelf */
  put(93, 9, 11, 6, 4); put(93, 9, 2, 6, 6); put(102, 9, 2, 6, 5); put(93, 9, 11, 1, 5); put(93, 14, 11, 1, 21); roof(1, [[95, 101, 5], [93, 103, 6], [92, 104, 7], [90, 106, 8, 1]], 10); put(98, 2, 1, 3, 11); put(97, 4, 3, 1, 10);
  /* great hall: a white tower storey and a wide ground storey, each under gold */
  put(74, 39, 27, 1, 20, 0.5); put(72, 39, 2, 1, 20, 0.5); put(72, 40, 29, 1, 19);
  for (i = 0; i < 6; i++) { x = 77 - (i > 3 ? 1 : 0); put(x, 33 + i, 99 - x, 1, 1); put(95, 33 + i, 4, 1, 2); } put(77, 33, 22, 1, 4); for (x = 78; x < 98; x += 3) put(x, 33, 1, 1, 11); put(76, 38, 23, 1, 3);
  put(80, 24, 15, 5, 1); put(92, 24, 3, 5, 2); put(80, 24, 15, 1, 4); for (x = 81; x < 94; x += 3) put(x, 24, 1, 1, 11);
  roof(3, [[80, 95, 28], [78, 97, 29], [76, 99, 30], [75, 100, 31], [74, 101, 32, 1]], 10); roof(2, [[84, 91, 19], [82, 93, 20], [80, 95, 21], [79, 96, 22], [77, 97, 23, 1]], 10); put(87, 16, 2, 3, 11); put(87, 15, 1, 3, 10);
  /* props under the great hall */
  prop(74, 41, 79, 46); prop(78, 41, 80, 43);
  /* the ochre hall hangs out over the abyss on long timbers */
  prop(74, 54, 83, 63); prop(80, 54, 85, 59); prop(86, 54, 88, 56); put(74, 54, 1, 5, 18); 
  put(72, 47, 17, 6, 7); put(85, 47, 4, 6, 8); put(72, 46, 17, 1, 4); for (x = 73; x < 88; x += 3) put(x, 46, 1, 1, 11); put(72, 52, 17, 1, 9); put(70, 53, 21, 1, 20, 0.5); put(70, 54, 21, 1, 19); roof(4, [[76, 84, 41], [74, 86, 42], [72, 88, 43], [71, 89, 44], [69, 91, 45, 1]], 10);
  /* cells high on the right: white, teal tiles */
  put(109, 26, 9, 6, 1); put(115, 26, 3, 6, 2); put(109, 26, 9, 1, 4); put(109, 31, 9, 1, 3); roof(5, [[111, 115, 22], [109, 117, 23], [108, 118, 24], [107, 119, 25, 1]], 14); put(108, 32, 11, 1, 20, 0.5); prop(110, 33, 113, 36); prop(115, 33, 117, 35);
  /* the mill by its stream, the flume that feeds the wheel */
  put(100, 45, 7, 7, 1); put(104, 45, 3, 7, 2); put(100, 51, 7, 1, 22); roof(6, [[101, 105, 41], [100, 106, 42], [99, 107, 43], [98, 108, 44]], 14); put(101, 48, 2, 4, 23);
  put(113, 40, 8, 1, 19); put(117, 41, 1, 10, 18); put(118, 41, 1, 10, 19);
  /* beam that carries the rope */
  put(102, 16, 6, 1, 20, 0.6); put(102, 17, 6, 1, 19);
  /* bell house and incense stove on the needle of rock */
  put(51, 39, 9, 1, 21, 0.5); put(51, 40, 9, 1, 22); put(52, 32, 1, 7, 4); put(58, 32, 1, 7, 5); put(52, 32, 7, 1, 5); roof(7, [[54, 56, 27], [53, 57, 28], [52, 58, 29], [51, 59, 30], [50, 60, 31, 1]], 10); put(55, 25, 1, 2, 11);
  put(46, 36, 4, 4, 1); put(48, 36, 2, 4, 2); put(46, 39, 4, 1, 22); put(47, 34, 2, 2, 1, 0.4); put(47, 37, 1, 2, 23);
  /* a hermit's hole in the rock */
  put(115, 6, 3, 4, 23); put(116, 5, 1, 1, 23);
}
function place() {
  if (GT) return; var x, y, i, j, u, v, a, b, h, p, best, r1, r2, sx, ex, on, s; GT = new Uint8Array(CN); GA = new Float32Array(CN); GB = new Float32Array(CN); GN = new Float32Array(CN); GC = new Float32Array(CN); GD = new Float32Array(CN); GR = new Float32Array(CN); MT = new Uint8Array(CN); SN = new Float32Array(CN).fill(9); RF = new Uint8Array(CN); RV = new Float32Array(CN);
  /* facets for the rock: tall blocks, each with its own tilt */
  var FC = [], n = 0; for (y = -1; y < 6; y++) for (x = 5; x < 20; x++) { FC.push([x * 7 + (hsh(n * 3.1) - 0.5) * 6 + (y & 1) * 3.5, y * 14 + (hsh(n * 5.7) - 0.5) * 11, hsh(n * 7.9), hsh(n * 2.3)]); n++; }
  for (y = 0; y < H; y++) { ex = along(EDG, y); a = y >= 40 ? along(SPL, y) : 999; b = y >= 40 ? along(SPR, y) : 0; if (y === 15 || y === 16) ex = Math.min(ex, 88); if (y > 51 && y < 55) ex = Math.min(ex, 92);
    for (x = 0; x < W; x++) { i = y * W + x; GC[i] = clamp(0.5 + (pn(x * 0.085, y * 0.2 + 3, 64) * 0.7 + pn(x * 0.23 + 5, y * 0.4, 64) * 0.3 - 0.5) * 1.4, 0, 1); on = x >= a && x <= b;
      if (x >= ex || on) { var e = on ? a : ex, wd = on ? (b - a) * 0.62 : 40; GT[i] = 4; best = 1e9; p = null; for (j = 0; j < FC.length; j++) { u = x + y * 0.16 - FC[j][0]; v = (Math.min(y, 49) - FC[j][1]) * 0.42; h = Math.abs(u) * 1.1 + Math.sqrt(u * u + v * v * 0.5); if (h < best) { best = h; p = FC[j]; } }
        u = x + y * 0.16 - p[0]; h = Math.min(y, 52) - p[1]; u = 0.3 + p[2] * 0.46 - u * (0.03 + p[3] * 0.024) - h * 0.012 + (n2(x * 0.4, y * 0.2) - 0.5) * 0.14; v = clamp((x - e) / wd, 0, 1); s = x - e < 2 ? 0.22 : 0; if (on) u -= v * 0.26;
        /* under the shelf of the mill the rock leans back into its own shade */
        if (!on && y > 54 && x > 90) u -= 0.16 * clamp(1 - (y - 54) / 9, 0, 1) + 0.05;
        GA[i] = clamp(u + 0.24 - v * 0.14 + s, 0.06, 1); GB[i] = clamp(u + 0.3 - v * 0.3 + s, 0.05, 1); GN[i] = clamp(u + 0.16 - v * 0.3 + s * 1.4, 0.04, 1); u = Math.sqrt((x - 112) * (x - 112) + (y - 46) * (y - 46)); if (u < 9) { u = clamp((9 - u) * 0.5, 0, 1) * 0.4; GA[i] = Math.max(0.05, GA[i] - u); GB[i] = Math.max(0.05, GB[i] - u); GN[i] = Math.max(0.05, GN[i] - u); }
        GD[i] = clamp((y - 48) / 16, 0, 1) * (on ? 0.34 : 0.26); continue; }
      /* far land */
      h = 99; p = null; for (j = 0; j < PKS.length; j++) { a = a; var q = PKS[j], z = q[1] + (x < q[0] ? (q[0] - x) * q[2] : (x - q[0]) * q[3]) + (n2(x * 0.45 + j * 7, 3) - 0.5) * 2.6 * clamp(Math.abs(x - q[0]) / 5, 0.15, 1); if (z < h) { h = z; p = q; } }
      r1 = 40.5 + x * 0.15 + 2.4 * Math.sin(x * 0.2 + 1) + (hsh(x * 3) - 0.5) * 1.1; r2 = 53 - (x - 18) * 0.24 + 1.6 * Math.sin(x * 0.23) + (hsh(x * 5) - 0.5) * 1.1; if (x < 12) r2 = 70;
      if (y >= 47 && y > r1 + 7 + (x < 30 ? 0 : (x - 30) * 0.1) && y > r2 + 5) { GT[i] = 3; u = (y - 47) / 17; s = Math.floor(Math.log(1 + u * 5) * 5); z = Math.floor((x - 30) / (4 + u * 9) + s * 0.4); GA[i] = 0.15 + hsh(s * 13 + z * 7) * 0.5; GR[i] = Math.abs(x - river9(y)) / (0.7 + u * 1.6); }
      else if (y >= r2 && y >= r1 - 2) { GT[i] = 2; GA[i] = clamp(0.7 - (y - r2) * 0.05, 0.2, 0.8) + (hsh((x >> 1) * 5 + y * 11) - 0.5) * 0.16; GD[i] = 0.12; }
      else if (y >= r1) { GT[i] = 2; GA[i] = clamp(0.5 - (y - r1) * 0.045, 0.1, 0.6) + (hsh((x >> 1) * 7 + y * 3) - 0.5) * 0.14; GD[i] = 0.34; }
      else if (y >= h) { GT[i] = 1; z = y - p[1]; sx = p[0] + p[4] * z + (n2(y * 0.5 + p[0], 9) - 0.5) * (1.4 + z * 0.16); /* gullies and spurs fan out from the summit */ s = pn((x - p[0]) / (z * 1.25 + 4) * 5.5 + p[0], z * 0.07 + 5, 64); u = x < sx ? (s > 0.63 ? 0.42 : s > 0.56 ? 0.76 : 1) : (s > 0.6 ? 0.62 : s > 0.5 ? 0.3 : 0.08); u -= clamp((z - 9) / 22, 0, 1) * 0.3; GA[i] = clamp(u, 0, 1); GB[i] = clamp(u + (x < sx ? 0.14 : -0.14), 0, 1); GD[i] = clamp((y - 34) / 16, 0, 0.6); }
    } }
  /* the stair cut into the rock */
  STR.forEach(function (f) { var m = Math.abs(f[2] - f[0]), d = f[2] > f[0] ? 1 : -1, t, X, Y; for (t = 0; t <= m; t++) { X = f[0] + t * d; Y = Math.round(f[1] + (f[3] - f[1]) * t / m); for (j = 0; j < 4; j++) { i = (Y + j) * W + X; if (GT[i] < 4) continue; GT[i] = j < 2 ? 8 : 4; GA[i] = j === 0 ? 1 : j === 1 ? (t & 1 ? 0.62 : 0.78) : 0.14 + j * 0.03; GB[i] = GA[i]; GN[i] = GA[i]; if (j === 0) SN[i] = 0.55 + hsh(X * 3) * 0.4; } } });
  /* the shelves: a lit top, shade below */
  [[88, 110, 15], [92, 128, 52], [45, 61, 40]].forEach(function (l) { for (x = l[0]; x < l[1]; x++) { i = l[2] * W + x; if (GT[i] !== 4) continue; GT[i] = 5; GA[i] = 0.96; GB[i] = 0.9; GN[i] = 0.94 - (x - l[0]) * 0.004; SN[i] = 0.2 + hsh(x * 7.7) * 0.4; i += W; GT[i] = 5; GA[i] = 0.72; GB[i] = 0.7; GN[i] = 0.7; SN[i] = 0.7 + hsh(x * 3.7) * 0.6; i += W; GA[i] *= 0.6; GB[i] *= 0.6; GN[i] *= 0.6; } });
  build();
  RIM = new Uint8Array(CN); TOPS = []; for (x = 0; x < W; x++) { TOPS.push([]); for (y = 1; y < H; y++) { i = y * W + x; if (GT[i] < 4) continue; if (x && y > 3 && GT[i - 1] < 4) RIM[i] = 2; else if (MT[i] && (MT[i] === 10 || MT[i] === 14) && !MT[i - W]) RIM[i] = 1; if (SN[i] < 1.2 && SN[i - W] > 1.2) TOPS[x].push(y); } }
}

/* ---------- clouds: one map per weather, thick and thin as signed numbers, with its own light for each hour ---------- */
var CM = [];
function cmap() { return { d: new Float32Array(CW * CH).fill(-1), v: [new Float32Array(CW * CH), new Float32Array(CW * CH), new Float32Array(CW * CH)] }; }
var LD = [[-0.52, -0.66, 0.54], [-0.86, 0.22, 0.46], [-0.6, -0.6, 0.53]];
/* a standing cloud: overlapping swellings of uneven size, edges torn by noise, flat underneath */
function heap9(m, E, base, sd, wr, soft9, wv) {
  var w = CW, n = CW * CH, z = new Float32Array(n), e = new Float32Array(n), x, y, i, j, k9, p, u, v, r, a, b, q;
  for (y = 0; y < CH; y++) for (x = 0; x < w; x++) { a = x + (fbm(x * 0.17 + sd, y * 0.19 + sd, 64) - 0.5) * wr + (n2(x * 0.42 + sd, y * 0.46) - 0.5) * wr * 0.42; b = y + (fbm(x * 0.15 + 9 + sd, y * 0.2 + 5, 64) - 0.5) * wr * 0.8; i = y * w + x; e[i] = -1;
    for (j = 0; j < E.length; j++) { p = E[j]; u = a - p[0]; if (u > w / 2) u -= w; if (u < -w / 2) u += w; u /= p[2]; v = (b - p[1]) / p[3]; r = u * u + v * v; if (r < 1) { q = Math.sqrt(1 - r) * Math.min(p[2], p[3]); if (q > z[i]) z[i] = q; } r = (1 - Math.sqrt(r)) * Math.min(p[2], p[3]) * soft9; if (r > e[i]) e[i] = r; }
    q = (base - y + (n2(x * 0.12 + sd, 3) - 0.5) * 1.6) * 0.9; if (q < e[i]) e[i] = q; }
  for (k9 = 0; k9 < 2; k9++) { var z2 = new Float32Array(n); for (y = 0; y < CH; y++) for (x = 0; x < w; x++) { i = y * w + x; z2[i] = (z[i] * 2 + z[y * w + (x + 1) % w] + z[y * w + (x + w - 1) % w] + z[Math.min(CH - 1, y + 1) * w + x] + z[Math.max(0, y - 1) * w + x]) / 6; } z = z2; }
  for (y = 0; y < CH; y++) for (x = 0; x < w; x++) { i = y * w + x; if (e[i] <= m.d[i]) continue; m.d[i] = Math.min(1, e[i]); u = z[y * w + (x + w - 1) % w] - z[y * w + (x + 1) % w]; v = z[Math.max(0, y - 1) * w + x] - z[Math.min(CH - 1, y + 1) * w + x]; q = Math.sqrt(u * u + v * v + 1.7); u /= q; v /= q; a = 1.3 / q;
    for (j = 0; j < 3; j++) { r = LD[j]; b = 0.36 + 0.62 * (u * r[0] + v * r[1] + a * r[2] * 0.7) + (fbm(x * 0.09 + sd, y * 0.12, 64) - 0.5) * 0.16; if (j !== 1) b -= 0.42 * smooth01(y, base - (wv || 7), base); else b -= 0.1 * smooth01(y, base - 5, base); m.v[j][i] = clamp(b, 0.02, 0.99); } m.v[1][i] = m.v[1][i] * 0.2 + m.v[0][i] * 0.8; }
  return m;
}
/* a closed sky or long streaks: f gives thickness and tone */
function sheet9(f) { var m = cmap(), x, y, i, q, j; for (y = 0; y < CH; y++) for (x = 0; x < CW; x++) { i = y * CW + x; q = f(x, y); m.d[i] = clamp(q[0], -1, 1); for (j = 0; j < 3; j++) m.v[j][i] = clamp(q[1] + (j === 1 ? (y / CH - 0.45) * 0.34 : 0), 0.02, 0.99); } return m; }
function skies9() {
  if (CM.length) return;
  function deck(sx, sy, sl, lo, k9, sd) { return function (x, y) { var a = pn((x + y * sl) * sx / CW + sd, y * sy + sd, sx) * 0.62 + pn((x + y * sl) * sx * 3 / CW + 5, y * sy * 2.1 + sd, sx * 3) * 0.38; return [1, lo + (a - 0.5) * k9 + y / CH * 0.16]; }; }
  /* clear: next to nothing, a breath of high ice */
  CM[0] = sheet9(function (x, y) { var a = fbm((x + y * 2.2) * 6 / CW, y * 0.3 + 12, 6), e = Math.min(1, y / 3, (17 - y) / 6); return [(a - 0.62) * 3 * e - (1 - e), 0.8]; });
  /* partly: a wide stepped cumulus and a small ragged one */
  CM[1] = heap9(heap9(cmap(), [[30, 17, 19, 5], [22, 12, 9, 6.4], [36, 9.6, 8, 6], [44, 14.6, 9, 4], [12, 18, 7, 3]], 20.6, 41, 5, 0.8), [[104, 10, 13, 3.6], [98, 7.4, 6, 3.6], [112, 9, 6, 3]], 12.6, 57, 4.4, 0.8);
  CM[1] = heap9(CM[1], [[152, 21, 16, 4], [146, 17.4, 7, 5], [161, 18.6, 8, 3.8]], 24, 63, 5, 0.8);
  /* windy: torn sweeps pouring over the cliff toward the valley */
  CM[2] = sheet9(function (x, y) { var q = x - y * 1.9, a = pn(q * 4 / CW, y * 0.3 + 17, 4) * 0.62 + pn(q * 12 / CW + 3, y * 0.7, 12) * 0.38, e = Math.min(1, (22 - y) / 7); return [(a - 0.57) * 4.2 * e - (1 - e), 0.6 + (a - 0.5) * 1.2]; });
  CM[3] = sheet9(deck(3, 0.17, 1.2, 0.56, 0.9, 15));
  CM[4] = sheet9(function () { return [0.5, 0.7]; });
  CM[5] = sheet9(deck(4, 0.2, -1.6, 0.42, 1, 27));
  CM[6] = sheet9(function (x, y) { var a = pn(x * 5 / CW, y * 0.06 + 13, 5), b = pn(x * 19 / CW + 2, y * 0.05 + 8, 19); return [1, 0.34 + (a - 0.5) * 0.7 + (b - 0.5) * 0.26 * smooth01(y, 6, 24) + 0.24 * smooth01(y, 18, 36)]; });
  /* hail: one bright shower cloud standing over the cliff and far out into the blue */
  CM[7] = heap9(cmap(), [[88, 8, 34, 8], [72, 3, 14, 8], [104, 2, 20, 9], [58, 10, 12, 4], [128, 8, 16, 7]], 15.4, 71, 6, 0.7, 8);
  CM[8] = sheet9(deck(4, 0.28, 2.4, 0.44, 0.85, 39));
  CM[9] = sheet9(deck(3, 0.12, -1.4, 0.6, 0.7, 53));
  CM[10] = sheet9(function (x, y) { var a = pn(x * 4 / CW + 1, y * 0.5 + 23, 4) * 0.7 + pn(x * 12 / CW, y * 0.9, 12) * 0.3, e = 1 - Math.abs(y - 27) / 3.4; return [(a - 0.58) * 4 * e - Math.max(0, 1 - e * 2), 0.5]; });
  /* storm: heavy cloud rolls over the cliff; its torn hem hangs low right of the middle and lifts from a low bright strip on the left */
  CM[11] = sheet9(function (x, y) { var hem = 24.5 + 3.4 * Math.sin((x + 20) * TAU / CW) + (pn(x * 12 / CW, 12, 12) - 0.5) * 5 + (hsh(Math.floor(x / 3) * 3.7) - 0.5) * 3.4 + (hsh(x * 1.9) - 0.5) * 1.8, wv = (pn(x * 4 / CW, y * 0.1 + 7, 4) - 0.5) * 12, u2 = y + 10 * Math.sin(x * TAU / CW + 2) + wv, a = pn(x * 4 / CW + 13, u2 * 0.15, 4) * 0.7 + pn(x * 12 / CW + 3, u2 * 0.3 + 15, 12) * 0.3; return [(hem - y) * 0.9, 0.46 + (a - 0.5) * 1.3 - 0.18 * smooth01(y, hem - 7, hem - 1)]; });
}
/* ---------- colours of the moment ---------- */
var NCOL = 16;
function tints(k, w) { var i, j, n, q, Q = [], a, b, c; for (j = 0; j < NCOL; j++) { q = [0.5, 0.5, 0.5]; q[0] = q[1] = q[2] = 1e-7; for (i = 0; i < 12; i++) if (w[i] > 0.002) { a = PD[i][j]; b = PU[i][j]; c = PN[i][j]; for (n = 0; n < 3; n++) q[n] += w[i] * (a[n] * k.dw + b[n] * k.uW + c[n] * k.nW); } Q[j] = q; } return Q; }
function rampF(st, n) { var o = new Float32Array(n * 3), i, j, t, c; for (i = 0; i < n; i++) { t = i / (n - 1) * (st.length - 1); j = Math.min(st.length - 2, Math.floor(t)); t -= j; for (c = 0; c < 3; c++) o[i * 3 + c] = st[j][c] + (st[j + 1][c] - st[j][c]) * t; } return o; }
var WARM = [1, 0.86, 0.62];
/* a thing's own colour under this light */
function nq(k, h) { var q = k.tc[h], c, v, l = k.wl; if (q && l === 0) return q; c = C(h); q = [0, 0, 0]; for (v = 0; v < 3; v++) { q[v] = c[v] * k.M[v] + k.A[v]; if (l > 0) q[v] += (c[v] * WARM[v] + 8 - q[v]) * l; q[v] = q[v] > 255 ? 255 : q[v] | 0; } if (l === 0) k.tc[h] = q; return q; }
var X0 = 0, X1 = W, Y0 = 0, Y1 = H;
function R9(x, y, w, h, q) { var a = Math.max(X0, x), b = Math.min(X1, x + w), c = Math.max(Y0, y), d = Math.min(Y1, y + h), i, j; for (j = c; j < d; j++) for (i = a; i < b; i++) { var n = (j * W + i) * 3; fb[n] = q[0]; fb[n + 1] = q[1]; fb[n + 2] = q[2]; } }
function dot9(x, y, q, a) { x = Math.round(x); y = Math.round(y); if (x < X0 || x >= X1 || y < Y0 || y >= Y1) return; var n = (y * W + x) * 3; if (a === undefined) a = 1; fb[n] += (q[0] - fb[n]) * a; fb[n + 1] += (q[1] - fb[n + 1]) * a; fb[n + 2] += (q[2] - fb[n + 2]) * a; }
/* ---------- sky ---------- */
var CDF = [0.4, 0.9, 1.7, 0.6, 0.3, 0.7, 0.9, 0.8, 0.8, 0.4, 0.3, 2.4], SO = [0.5, 0.5, 0.5];
function skyrow(Q, y, o) { var t = clamp(y / 36, 0, 1), a, b, c; t = Math.pow(t, 0.92); if (t < 0.55) { a = Q[0]; b = Q[1]; t /= 0.55; } else { a = Q[1]; b = Q[2]; t = (t - 0.55) / 0.45; } for (c = 0; c < 3; c++) o[c] = a[c] + (b[c] - a[c]) * t; }
function skyfill(k, S, Q) { var y, x, j; for (y = 0; y < 47; y++) { skyrow(Q, y, SO); for (x = 0, j = y * W * 3; x < 100; x++, j += 3) { if (GT[y * W + x] > 3) continue; fb[j] = SO[0]; fb[j + 1] = SO[1]; fb[j + 2] = SO[2]; } } }
function clouds(k, S, Q, lf) {
  var w = S.w, act = [], i, x, y, n, m, R = rampF([Q[3], Q[4], Q[4], Q[5], Q[5], Q[6]], 24), d, v, a, j, p, q, f, ox, dv = k.dw, uv = k.uW, nv = k.nW, L = S.lx, M = S.ly;
  for (i = 0; i < 12; i++) if (w[i] > 0.01) act.push(i);
  for (y = 0; y < 34; y++) for (x = 0, j = y * W * 3; x < 97; x++, j += 3) { if (GT[y * W + x] > 3) continue;
    d = 1e-7; v = 1e-7; a = 1e-7; for (n = 0; n < act.length; n++) { i = act[n]; m = CM[i]; ox = S.cx[i]; p = Math.floor(x + ox) % CW; if (p < 0) p += CW; f = x + ox - Math.floor(x + ox); q = y * CW; var p2 = p + 1 === CW ? 0 : p + 1, e = m.d[q + p] + (m.d[q + p2] - m.d[q + p]) * f, u; d += w[i] * e; if (e > -0.95) { q += f < 0.5 ? p : p2; u = w[i] * (e + 1); v += u * (m.v[0][q] * dv + m.v[1][q] * uv + m.v[2][q] * nv); a += u; } }
    d *= 1.5; if (d <= 0.02) continue; if (d > 1) d = 1; if (y > 23) d *= 1 - smooth01(y, 23, 34); v /= a; if (lf > 0) { f = 1 - Math.sqrt((x - L) * (x - L) + (y - M) * (y - M) * 2.4) / 34; if (f > 0) v += f * lf * 0.8; } n = v * 24 | 0; n = n < 0 ? 0 : n > 23 ? 23 : n; n *= 3; fb[j] += (R[n] - fb[j]) * d; fb[j + 1] += (R[n + 1] - fb[j + 1]) * d; fb[j + 2] += (R[n + 2] - fb[j + 2]) * d; }
}
var MOX = 52, MOY = 11;
function moon9(k, S) { var v = k.moon * (1 - smooth01(S.w[10], 0, 0.5)), x, y, d, q; if (v < 0.03) return; halo(MOX, MOY, 17, '#6c88d0', 0.32 * v); for (y = -5; y <= 5; y++) for (x = -5; x <= 5; x++) { d = 4.3 - Math.sqrt(x * x + y * y); if (d > 0) dot9(MOX + x, MOY + y, C('#fff8e0'), Math.min(1, d) * v); } q = C('#d8d8dc'); dot9(MOX - 1, MOY - 1, q, v); dot9(MOX - 2, MOY, q, v); dot9(MOX + 1, MOY + 1, q, v); dot9(MOX + 2, MOY + 1, q, v * 0.8); }
/* the sun is already behind the left edge of the world; its light still fans over the horizon there */
function sunglow(k, Q, S) { var v = k.sun * (1 - smooth01(S.w[10], 0, 0.5)), x, y, d, j; if (v < 0.03) return; for (y = 8; y < 44; y++) for (x = 0; x < 60; x++) { d = 1 - Math.sqrt(x * x * 0.6 + (y - 31) * (y - 31) * 2.4) / 44; if (d > 0) { j = (y * W + x) * 3; d = d * d * 0.8 * v; fb[j] += (255 - fb[j]) * d; fb[j + 1] += (226 - fb[j + 1]) * d; fb[j + 2] += (150 - fb[j + 2]) * d * 0.7; } } }
function starry(k, S) { var i, v = k.nW * k.clr, x, y; if (v < 0.05) return; for (i = 0; i < 40; i++) { x = hsh(i * 7 + 3) * 92 | 0; y = hsh(i * 5 + 4) * 29 | 0; if (Math.abs(x - MOX) < 8 && Math.abs(y - MOY) < 8) continue; dot9(x, y, C(i % 5 ? '#c4d4fc' : '#fff4d8'), v * (0.4 + 0.35 * hsh(i)) * (0.85 + 0.15 * Math.sin(k.t * 0.7 + i))); } }
var RQ = null;
function rainbow(k, S) { var a = S.bw, x, y, d; if (a < 0.02) return; if (!RQ) RQ = ['#ff6464', '#ffac48', '#fff080', '#68e8a0', '#58b4ff', '#b088f4'].map(C); for (y = 4; y < 50; y++) for (x = 0; x < 78; x++) { d = Math.sqrt((x - 34) * (x - 34) + (y - 52) * (y - 52)); if (d < 43 && d >= 37) dot9(x, y, RQ[Math.min(5, (43 - d) | 0)], 0.5 * a * Math.min(1, (43 - d) * 1.2, (d - 36.4) * 1.2)); } }
/* ---------- the cliff and everything built on it: one pass over the map ---------- */
/* the sun, let through between clouds, walks over the wall as a slanting band */
function bandAt(S, x, y) { var a = x + y * 0.7 - S.px; a -= Math.floor(a / 80) * 80; return a; }
function solids(k, S, Q) {
  var R = rampF([Q[14], Q[14], Q[13], Q[13], Q[12], mix(Q[12], k.wt, 0.3)], 24), i, j, x, y, n, a, v, dw = k.dw, uw = k.uW, nw = k.nW, sc = k.sc, s2 = k.sc2, cov = S.cov, sh = k.shade * 0.6, D = k.shq, wet = S.wet9 * 0.16, q0, q1, q2, t, m, M = [], hz = mix(Q[2], Q[10], 0.5), ice = S.ice, IQ = k.icq, B = S.bare, c, sheen = k.sheen, SHN = k.gq;
  for (i = 1; i < MC.length; i++) { c = nq(k, MC[i]); M.push(i > 9 && i < 13 && wet > 0 ? mix(c, D, wet * 0.8) : wet > 0 ? mix(c, D, wet * 1.2) : c); } M.unshift(M[0]);
  for (y = 0; y < H; y++) for (x = 39, i = y * W + 39, j = i * 3; x < W; x++, i++, j += 3) { t = GT[i]; if (t < 4) continue; m = MT[i];
    if (m) { c = M[m]; q0 = c[0]; q1 = c[1]; q2 = c[2]; }
    else { v = GA[i] * dw + GB[i] * uw + GN[i] * nw - wet; n = v * 23 | 0; n = n < 0 ? 0 : n > 23 ? 23 : n; n *= 3; q0 = R[n]; q1 = R[n + 1]; q2 = R[n + 2]; }
    if (cov > 0.02) { a = SN[i]; if (a < 9) { a = (cov * 1.35 - a) * 5; if (RF[i]) a -= clamp((B[RF[i]] * 1.3 - RV[i] * 0.3) * 8, 0, 9); a = a > 1 ? 1 : a; } else if (t === 4) a = clamp((cov * 0.92 - 0.3 - GC[i] * 0.62 - (v < 0.55 ? 0.22 : 0)) * 7, 0, 0.9); else a = 0; if (a > 0) { c = t === 4 && v < 0.6 || m && RV[i] > 0.7 ? s2 : sc; q0 += (c[0] - q0) * a; q1 += (c[1] - q1) * a; q2 += (c[2] - q2) * a; } }
    if (t === 8 && ice > 0.02) { a = ice * 0.6; q0 += (IQ[0] - q0) * a; q1 += (IQ[1] - q1) * a; q2 += (IQ[2] - q2) * a; }
    if (!m && GD[i] > 0) { a = GD[i]; q0 += (hz[0] - q0) * a; q1 += (hz[1] - q1) * a; q2 += (hz[2] - q2) * a; }
    if (sh > 0.02) { a = bandAt(S, x, y); v = a < 40 ? Math.min(a, 40 - a) * 0.16 : 0; if (v > 1) v = 1; a = (1 - v) * sh; q0 *= 1 - 0.46 * a; q1 *= 1 - 0.46 * a; q2 = q2 * (1 - 0.3 * a) + 8 * a; }
    /* gold answers the light with a sheen that runs along the roofs */
    if (sheen > 0.02 && m > 9 && m < 13) { a = bandAt(S, x, y) - 8; if (a > 0 && a < 7) { a = (1 - Math.abs(a - 3.5) / 3.5) * sheen * (m === 10 ? 1 : 0.7); q0 += (SHN[0] - q0) * a; q1 += (SHN[1] - q1) * a; q2 += (SHN[2] - q2) * a; } }
    fb[j] = q0; fb[j + 1] = q1; fb[j + 2] = q2; }
}
/* windows [x, y, w, h]: rows of butter lamps, lit one after another; now and then one goes dark for a while */
var WNS = [[95, 11, 2, 2], [98, 11, 2, 2], [101, 11, 2, 2], [81, 26, 2, 2], [84, 26, 2, 2], [87, 26, 2, 2], [90, 26, 2, 2], [93, 26, 1, 2], [78, 35, 2, 3], [81, 35, 2, 3], [91, 35, 2, 3], [94, 35, 2, 3], [74, 48, 2, 3], [77, 48, 2, 3], [80, 48, 2, 3], [83, 48, 2, 3], [86, 48, 2, 3], [111, 28, 2, 2], [115, 28, 2, 2], [104, 47, 2, 2]];
function windows9(k, S) {
  var i, w, v, on, dk = nq(k, '#7c84a8'), fr = nq(k, '#6c4058'), rd = nq(k, '#b04058'), r2 = nq(k, '#e07870'), lt, q, s = S.shut; for (i = 0; i < WNS.length; i++) { w = WNS[i]; on = clamp(S.lamp * 2.6 - hsh(i * 7 + 2) * 1.5, 0, 1); lt = pn(k.t * 0.045 + i * 5.3, i * 1.7, 64); on *= i % 5 === 2 ? 0.25 + 0.75 * smooth01(lt, 0.34, 0.42) : 1; v = on * (0.9 + 0.1 * Math.sin(k.t * 1.7 + i * 2.3)); q = v > 0.02 ? mix(dk, '#ffd070', v) : dk; R9(w[0], w[1], w[2], w[3], q); if (v > 0.1) R9(w[0], w[1] + w[3] - 1, w[2], 1, mix(q, '#fff2b8', 0.7 * v)); if (i > 2 && i !== 7) R9(w[0], w[1] - 1, w[2], 1, fr);
    if (s > 0.05) { if (s > 0.6) { R9(w[0], w[1], w[2], w[3], rd); R9(w[0], w[1] + (w[3] >> 1), w[2], 1, on > 0.2 ? mix(rd, '#ffc060', 0.75 * on) : r2); } else R9(w[0], w[1], 1, w[3], rd); } }
  /* the great door, shut; a fan of light above it */
  R9(85, 34, 5, 5, rd); R9(87, 34, 1, 5, fr); R9(86, 36, 1, 1, nq(k, '#ffd868')); R9(88, 36, 1, 1, nq(k, '#ffd868')); R9(85, 34, 5, 1, S.lamp > 0.1 ? mix(rd, '#ffd880', S.lamp) : r2);
  /* the hermit's lamp */
  if (S.lamp > 0.3) { v = smooth01(S.lamp, 0.3, 1); R9(116, 8, 1, 2, mix(fr, '#ffc860', v)); }
}
/* the bell in its open house: only the wind moves it */
function bell(k, S) { var a = S.ba, c = Math.cos(a), s = Math.sin(a), x, y, u, v, w, q, b1 = nq(k, '#f0b450'), b2 = nq(k, '#c47848'), b3 = nq(k, '#fff0a8'); for (y = 33; y < 39; y++) for (x = 52; x < 59; x++) { u = x - 55; v = y - 32; w = u * c + v * s; q = -u * s + v * c; if (q < 0.2 || q > 6.2) continue; u = q < 1.6 ? 0.9 : q < 4.6 ? 1.6 : 2.4; if (Math.abs(w) > u) continue; dot9(x, y, q > 5.3 ? b2 : w < -0.4 ? b3 : w < 1.2 ? b1 : b2); } }
/* wind bells under the corners of the eaves */
var WBS = [[77, 25], [97, 25], [74, 34], [101, 34], [69, 47], [91, 47], [90, 10], [106, 10]];
function windbells(k, S) { var i, b, s, q = nq(k, '#ffe08c'), g = nq(k, '#a86858'); for (i = 0; i < 8; i++) { b = WBS[i]; s = -S.wn * (0.7 + 0.8 * Math.sin(S.wp * 3 + i * 1.7)); dot9(b[0], b[1] - 1, g); dot9(b[0] + (s < -0.55 ? -1 : s > 0.4 ? 1 : 0), b[1], q); } }
/* a bridge of rope and plank from the great hall to the needle */
function bridge(k, S) { var x, u, y, m = Math.min(1.3, S.wn), sc = k.sc, a = nq(k, '#dca478'), b = nq(k, '#8c5464'), r = nq(k, '#fff0d4'); for (x = 60; x < 73; x++) { u = (x - 59.5) / 13; y = 39.4 + Math.sin(u * PI) * (2.4 + m * 1.7 * Math.sin(S.wp * 2.6 + u * 4) + 0.3 * Math.sin(k.t * 0.8)); dot9(x, y, S.cov > 0.6 ? sc : x & 1 ? a : b); dot9(x, y + 1, b, 0.6); dot9(x, y - 3 + Math.sin(u * PI) * 0.6, r, 0.9); if (x % 4 === 2) { dot9(x, y - 1, r, 0.55); dot9(x, y - 2, r, 0.55); } } }
/* the mill wheel: six straight spokes, twelve paddles, turned by what the flume brings */
var MWX = 112, MWY = 46;
function wheel(k, S) {
  var x, y, r, a, q1 = nq(k, '#eab884'), q2 = nq(k, '#a86c5c'), q3 = nq(k, '#fff0c8'), dk = nq(k, '#54406c'), p, i, w1 = k.r1, w2 = k.r2, fl = S.flow, st = TAU / 6;
  for (y = -5; y <= 5; y++) for (x = -5; x <= 5; x++) { r = Math.sqrt(x * x + y * y); if (r > 5.5) continue; if (r > 4.4) { dot9(MWX + x, MWY + y, S.cov > 0.7 && y < -3 ? k.sc : x + y < -2 ? q3 : x + y < 4 ? q1 : q2); continue; } dot9(MWX + x, MWY + y, dk, 0.8); a = (Math.atan2(y, x) - S.wa) / st; a = (a - Math.round(a)) * st; if (r < 1.2) dot9(MWX + x, MWY + y, r < 0.5 ? q3 : q1); else { p = 1.05 - Math.abs(Math.sin(a) * r); if (p > 0.1) dot9(MWX + x, MWY + y, q1, Math.min(1, p * 1.2)); } }
  for (i = 0; i < 12; i++) { a = S.wa + i * TAU / 12; dot9(MWX + Math.cos(a) * 6.2, MWY + Math.sin(a) * 6.2, q2); }
  /* water on the wheel */
  if (fl > 0.05) { for (i = 0; i < 7; i++) { p = pn(i * 0.8 - S.fp * 0.9, 3, 64); dot9(114 + i, 39, p > 0.5 ? w1 : w2, Math.min(1, fl * 1.5)); } for (i = 0; i < 9; i++) { a = -1.4 - i * 0.24; p = pn(i * 0.9 - S.fp * 0.8, 9, 64); if (p > 0.34) dot9(MWX + Math.cos(a) * 6.6, MWY + Math.sin(a) * 6.4, p > 0.55 ? w1 : w2, Math.min(1, fl * 1.3) * 0.9); } for (i = 0; i < 8; i++) { p = (S.fp * 0.32 + i / 8) % 1; dot9(105.6 + (hsh(i * 3) - 0.7) * 2 - p * fl * 2, 45 + p * p * 6, w1, (1 - p * 0.4) * Math.min(1, fl)); } }
  if (S.ice > 0.1) for (i = 0; i < 6; i++) { r = Math.round(S.ice * (1 + hsh(i * 5) * 3)); R9(i < 3 ? 114 + i * 2 : 105 + i * 2, i < 3 ? 41 : 50, 1, i < 3 ? r : Math.min(2, r), i & 1 ? k.icq : k.wt); }
}
/* an endless rope, driven by the mill, lifts small baskets to the temple */
function hoist(k, S) { var y, q = nq(k, '#fff0d4'), b = nq(k, '#f0bc6c'), b2 = nq(k, '#a86c50'), i, p, x; for (y = 18; y < 41; y++) { dot9(103, y, q, 0.85); dot9(106, y, q, 0.6); } R9(103, 17, 4, 1, nq(k, '#fff0c8')); for (i = 0; i < 3; i++) { p = (S.rp + i * 16) % 48; if (p < 22) { x = 103; y = 40 - p; } else if (p < 24) continue; else if (p < 46) { x = 106; y = 18 + p - 24; } else continue; y = Math.round(y); R9(x - 1, y - 1, 3, 1, b); R9(x - 1, y, 3, 1, b2); if (S.cov > 0.6) R9(x - 1, y - 2, 3, 1, k.sc); else if (x === 103) R9(x - 1, y - 2, 3, 1, nq(k, i ? '#fff4e4' : '#80d078')); } }
/* lanterns beside the stair */
var SLP = [[92, 49], [100, 43], [93, 39], [108, 29], [100, 21], [109, 13], [61, 37]];
function stairlamps(k, S) { var i, p, a; for (i = 0; i < 7; i++) { p = SLP[i]; a = clamp(S.sl9 * 7 - i, 0, 1); R9(p[0], p[1], 1, 2, nq(k, '#6c5468')); dot9(p[0], p[1], a > 0.05 ? mix(nq(k, '#c8a8a0'), '#ffe08c', a) : nq(k, '#c8a8a0')); if (a > 0.05) k.G.push([p[0], p[1], 5, '#ffa040', 0.34 * a * (1 - 0.8 * k.dw)]); } }
/* incense: one torn trail that curls up from the stove and lies down on the wind */
function smoke(k, S, Q) { var i, v = S.smk, p, x, y, n = 30, q = mix(k.wt, Q[2], 0.2), a, h, m = Math.min(1, S.wn), q2 = mix(q, Q[4], 0.5), j; if (v < 0.04) return; for (i = 0; i < n; i++) { p = (k.t * (0.045 + m * 0.07) + i / n) % 1; x = 47.5 - p * m * 46 + Math.sin(p * 8.5 - k.t * 0.55) * (0.4 + p * 3.4) * (1 - m * 0.6); y = 33 - p * (18 - m * 12 - S.w[10] * 8) + Math.sin(p * 11 - k.t) * p * m * 2.6; a = v * 0.95 * Math.min(1, p * 9) * (1 - p) * (0.7 + 0.5 * hsh(i * 3)); h = p < 0.16 ? 1 : 2 + (i & 1); for (j = 0; j < h; j++) { dot9(x + j, y, q, a); if (hsh(i * 7 + j) > 0.35) dot9(x + j + (i & 1), y + 1, q2, a * 0.8); } } if (S.lamp > 0.2 || v > 0.3) dot9(47, 38, C('#ff9850'), (0.5 + 0.3 * Math.sin(k.t * 2.1)) * v); }

/* ---------- water ---------- */
/* the long fall: from over the edge of the picture to the shelf of the mill, thin, blown to a veil by wind, stopped by frost */
function longfall(k, S) {
  var y, x, w, p, a, o, ice = S.ice, c, c1 = k.r1, c2 = k.r2, i1 = mix(k.wt, k.icq, 0.35), i2 = k.icq, m = S.wn, fw = S.fw, T = S.fp, n, g = 0.72 + 0.28 * Math.sin(k.t * 0.7);
  for (y = 0; y < 52; y++) { o = m > 0.3 ? -(m - 0.2) * Math.pow(y / 50, 1.7) * (8.4 * g + 2.2 * Math.sin(k.t * 1.1 - y * 0.09)) : 0; w = 2 + (y > 14 ? 1 : 0) + fw * 1.6 * (0.6 + y / 100); n = Math.round(w + (m > 0.5 ? y * 0.05 * m : 0)); for (x = 0; x < n; x++) { p = pn(x * 2.1 + 7 + ice * 3, y * 0.17 - T, 64); a = p > 0.3 + (m > 0.4 ? y * 0.004 * m : 0) ? 0.95 : 0.55 - m * 0.3; c = ice > 0.7 ? (x === 0 || p > 0.6 ? i1 : i2) : p > 0.52 || x === 0 ? c1 : c2; dot9(120 + x - (n >> 1) + 1 + o, y, c, a); } if (fw > 0.05 || m < 0.4) dot9(119 + o - (n >> 1) + 1, y, c2, 0.22); }
  if (ice > 0.2) for (x = 117; x < 126; x++) { n = Math.round(ice * (3 + 7 * hsh(x * 3.1))); for (y = 0; y < n; y++) dot9(x, 51 - y, y > n - 2 ? i1 : i2, 0.9); }
  /* where it strikes: torn spray */
  if (ice < 0.7) for (n = 0; n < 9; n++) { p = (T * 0.16 + n / 9) % 1; dot9(121 + (n - 4) * (0.5 + p * 1.2) - m * 3, 51 - Math.sin(p * PI) * (2 + n % 3 + fw * 2), c1, (1 - p) * 0.85 * (1 - ice)); }
}
/* the stream over the shelf and the last leap from its lip into the deep */
function stream(k, S) {
  var x, y, p, ice = S.ice, c1 = ice > 0.6 ? k.wt : k.r1, c2 = ice > 0.6 ? k.icq : k.r2, T = S.fp, w = 2 + Math.round(S.fw * 2), m = Math.min(1, S.wn); for (x = 95; x < 127; x++) { p = pn(x * 0.4 + T * 0.55, 2, 64); dot9(x, 52, p > 0.56 ? c1 : c2, 0.92); if (S.fw > 0.3 && p > 0.45) dot9(x, 51, c1, S.fw); }
  for (y = 53; y < H; y++) for (x = 0; x < w; x++) { p = pn(x * 2.3 + 3, y * 0.2 - T * 1.1, 64); dot9(95 - x - (y - 53) * m * 0.25, y, p > 0.5 || !x ? c1 : c2, p > 0.26 ? 0.92 : 0.5); }
}
/* rain finds a dozen new ways down the wall: x, top, foot, widest */
var FLL = [[107, 0, 15, 1], [112, 0, 22, 2], [126, 4, 52, 2], [118, 33, 52, 1], [98, 54, 64, 2], [105, 54, 64, 3], [113, 54, 64, 2], [121, 54, 64, 3], [70, 54, 64, 2], [90, 55, 64, 2], [46, 41, 64, 2], [59, 41, 64, 2], [73, 41, 45, 1], [22, 44, 52, 1], [33, 46, 53, 1]];
function falls(k, S) { var v = S.fw, n, f, y, x, w, p, i, t = S.fp * 1.15, c1 = k.r1, c2 = k.r2, h; if (v < 0.03) return; for (n = 0; n < FLL.length; n++) { f = FLL[n]; h = Math.min(f[2], f[1] + (f[2] - f[1]) * clamp(v * 9 - n * 0.12, 0, 1)); w = v < 0.45 ? 1 : f[3]; for (y = f[1]; y < h; y++) for (x = 0; x < w; x++) { p = pn(x * 2.3 + n * 7, y * 0.21 - t, 64); if (v < 0.3 && p < 0.34) continue; dot9(f[0] - (w >> 1) + x, y, p > 0.52 ? c1 : c2, p > 0.36 ? 0.55 + Math.min(0.4, v * 0.6) : 0.4); } if (v > 0.5 && h < 60) for (i = 0; i < 5; i++) { p = (k.t * 1.7 + i / 5) % 1; dot9(f[0] + (i - 2) * (0.6 + p * 1.5), h - Math.sin(p * PI) * (2 + (i % 3)), c1, (1 - p) * 0.85); } } }
/* drips from the eaves, icicles, white stones lying */
var EAV = [[74, 33, 6], [79, 24, 5], [88, 24, 5], [96, 24, 5], [101, 33, 6], [69, 46, 8], [91, 46, 6], [84, 33, 6], [77, 46, 7], [107, 26, 6], [50, 32, 8], [60, 32, 7], [90, 9, 6]];
function eaves(k, S) { var v = S.drp, i, p, y, e; if (v < 0.04) return; for (i = 0; i < 13; i++) { e = EAV[i]; if (hsh(i * 3 + 1) > v * 1.3) continue; for (y = 0; y < e[2]; y++) { p = pn(y * 0.42 - k.t * 5 + i * 9, i, 64); if (p > 0.48 - v * 0.1) dot9(e[0], e[1] + y, p > 0.7 ? k.r1 : k.r2, 0.8); } } }
function icicles(k, S) { var i, r, x, l, j, v = S.ice; if (v < 0.05) return; for (i = 0; i < 7; i++) { r = RFX[i]; for (x = r[0]; x <= r[1]; x += 2 + (hsh(x * 3.3) * 2 | 0)) { l = Math.round(v * (0.6 + hsh(x * 5 + i) * 2.6)); for (j = 0; j < l; j++) dot9(x, r[2] + j, j ? k.icq : k.wt, 0.95); } } for (x = 70; x < 91; x += 3) { l = Math.round(v * (1 + hsh(x * 9) * 4)); for (j = 0; j < l; j++) dot9(x, 55 + j, j ? k.icq : k.wt); } }
function stones(k, S) { var i, v = S.stn, x, y, T; if (v < 0.03) return; for (i = 0; i < 90; i++) { if (hsh(i * 3 + 9) > v) continue; x = 45 + hsh(i * 7 + 2) * 82 | 0; T = TOPS[x]; if (!T.length) continue; y = T[hsh(i * 11) * T.length | 0]; R9(x, y, 1 + (i & 1), 1, k.wt); if (i % 3 === 0) R9(x + 1, y - 1, 1, 1, k.sc2); } }

/* ---------- the far face: an avalanche, and snow blown from the summits ---------- */
function avalanche(k, S) {
  var p = S.av, x, y, s, u, d, n, q = mix(k.wt, k.sc, 0.5), q2 = k.sc2, w, fr, i; if (p <= 0 || p >= 1) return; fr = Math.min(1.1, p * 2); for (y = 21; y < 47; y++) for (x = 6; x < 40; x++) { i = y * W + x; if (GT[i] !== 1 && GT[i] !== 2) continue; s = (y - 21) / 25; w = 1.2 + s * 8 * (0.6 + 0.4 * fr); u = (x - (11.5 + s * 14)) / w; if (u < -1.6 || u > 1.6) continue; n = pn(x * 0.42, y * 0.42 - p * 9, 64) * 0.6 + pn(x * 0.9 + 9, y * 0.9 - p * 14, 64) * 0.4; d = clamp((fr - s) * 9, 0, 1) * (1 - smooth01(p, 0.42 + s * 0.24, 0.66 + s * 0.34)) * clamp((1.25 - Math.abs(u) - (n - 0.4) * 1.5) * 2.4, 0, 1); if (d > 0.05) dot9(x, y, n + u * 0.24 < 0.52 ? q : q2, d * 0.95); }
}
function plumes(k, S) { var v = smooth01(S.wn, 0.35, 0.9) * S.plm, i, x, y, a, P = [[67, 21, 27], [24, 26, 22], [38, 30, 13]], n, q = k.wt; if (v < 0.03) return; P.forEach(function (p) { for (x = 0; x < p[2]; x++) for (y = -5; y < 6; y++) { if (p[0] - x < 0) continue; n = pn(x * 0.17 - k.t * 1.5 + p[0], y * 0.5 + x * 0.05, 64); a = v * (1 - x / p[2]) * Math.min(1, 0.35 + x * 0.12) * 0.8 * clamp((n - 0.24 - Math.abs(y - 0.5) * (0.2 - x * 0.0055)) * 2.4, 0, 1); if (a > 0.04) dot9(p[0] - x, p[1] + y - x * 0.14, q, a); } }); }

/* ---------- snow gives way on a roof and goes down into the deep ---------- */
function slide(k, S) {
  var i, q, B = S.bare, r, d = k.dt, L = S.lump; for (i = 1; i < 8; i++) if (i !== S.sr || S.sq <= 0) B[i] = Math.max(0, B[i] - d * 0.045);
  if (S.sq > 0.001) { B[S.sr] = Math.min(1, B[S.sr] + d * 0.95); S.sq -= d; r = RFX[S.sr - 1]; for (i = 0; i < 2; i++) if (L.length < 46) { q = Math.random(); L.push([r[0] + q * (r[1] - r[0]), r[2] - 1 - 1e-9, 4 + Math.random() * 6, Math.random() * 3 | 0, -2 - Math.random() * 2]); } if (S.sq <= 0.001) S.sw = 7 + Math.random() * 4; }
  else if (S.cov > 0.34 && S.ct > 4) { S.sw -= d; if (S.sw <= 0) { S.si = (S.si + 1) % 6; S.sr = [4, 2, 5, 3, 1, 7][S.si]; S.sq = 1.1; } }
  for (i = L.length - 1; i >= 0; i--) { q = L[i]; q[2] += 46 * d; q[1] += q[2] * d; q[0] += q[4] * d; if (q[1] > 68) { L.splice(i, 1); continue; } R9(Math.round(q[0]), Math.round(q[1]), 2 + (q[3] & 1), 2, k.sc); dot9(q[0] + (q[3] ? 1 : 0), q[1] + 2, k.sc2); dot9(q[0], q[1] - 2, k.wt, 0.6); dot9(q[0] + 1, q[1] - 4, k.wt, 0.35); }
}

/* ---------- land beyond ---------- */
function farland(k, S, Q) {
  var i, y, x, j, t, a, q0, q1, q2, PS = Q[7], PL = Q[8], FO = Q[9], VA = Q[10], RI = Q[11], HZQ = Q[2], sc = k.sc, s2 = k.sc2, cov = S.cov, sh = Math.max(0, k.shade - 0.36) * 1.5, D = k.shq, u = k.uW, wide = 1 + S.fw * 1.1, gl, v;
  for (y = 18; y < H; y++) for (x = 0, i = y * W, j = i * 3; x < 90; x++, i++, j += 3) { t = GT[i]; if (t === 0) continue; if (t > 3) continue;
    a = GA[i];
    if (t === 1) { a += (GB[i] - a) * u; q0 = PS[0] + (PL[0] - PS[0]) * a; q1 = PS[1] + (PL[1] - PS[1]) * a; q2 = PS[2] + (PL[2] - PS[2]) * a; a = GD[i]; q0 += (PS[0] - q0) * a; q1 += (PS[1] - q1) * a; q2 += (PS[2] - q2) * a; }
    else if (t === 2) { gl = a * 0.5; q0 = FO[0] + (VA[0] - FO[0]) * gl; q1 = FO[1] + (VA[1] - FO[1]) * gl; q2 = FO[2] + (VA[2] - FO[2]) * gl; if (cov > 0.02) { a = clamp((cov * 1.4 - GC[i]) * 4, 0, 1) * 0.55 * (0.5 + a); q0 += (sc[0] - q0) * a; q1 += (sc[1] - q1) * a; q2 += (sc[2] - q2) * a; } a = GD[i]; q0 += (PS[0] - q0) * a; q1 += (PS[1] - q1) * a; q2 += (PS[2] - q2) * a; }
    else if (GR[i] < wide) { q0 = RI[0]; q1 = RI[1]; q2 = RI[2]; }
    else { q0 = VA[0] + (FO[0] - VA[0]) * a; q1 = VA[1] + (FO[1] - VA[1]) * a; q2 = VA[2] + (FO[2] - VA[2]) * a; if (cov > 0.02) { a = clamp((cov * 1.4 - GC[i]) * 4, 0, 1) * 0.75; q0 += (s2[0] - q0) * a; q1 += (s2[1] - q1) * a; q2 += (s2[2] - q2) * a; } }
    if (sh > 0.02) { a = bandAt(S, x, y); v = a < 40 ? Math.min(a, 40 - a) * 0.1 : 0; if (v > 1) v = 1; a = (1 - v) * sh * 0.44; q0 += (D[0] - q0) * a; q1 += (D[1] - q1) * a; q2 += (D[2] - q2) * a; }
    fb[j] = q0; fb[j + 1] = q1; fb[j + 2] = q2; }
}
/* a handful of houses far below, and the thread of a waterfall on the other side of the valley */
function hamlet(k, S, Q) {
  var a = mix(nq(k, '#fff0dc'), Q[10], 0.35), r = mix(nq(k, '#e87c64'), Q[10], 0.35), a2 = mix(a, Q[9], 0.4), i, lit = 1 - k.dw, p, y, w, q = mix(k.wt, Q[9], 0.12); if (S.cov > 0.5) r = k.sc2;
  [[33, 51], [37, 53], [30, 54]].forEach(function (h, n) { R9(h[0], h[1], 3, 2, a); R9(h[0] + 2, h[1], 1, 2, a2); R9(h[0], h[1] - 1, 3, 1, r); R9(h[0] + 1, h[1] - 2, 1, 1, r); if (lit > 0.2) dot9(h[0] + (n & 1), h[1] + 1, C('#ffd070'), lit * 0.9); });
  var dk = mix(Q[9], Q[7], 0.25); for (y = 41; y < 55; y++) { i = 15 + (y > 45 ? 1 : 0) + (y > 50 ? 1 : 0); dot9(i - 2, y, dk, 0.5); dot9(i - 1, y, dk, 0.8); dot9(i + 2, y, dk, 0.8); dot9(i + 3, y, dk, 0.4); p = pn(y * 0.5 - S.fp * 0.62, 5, 64); dot9(i, y, q, 0.7 + 0.3 * p); dot9(i + 1, y, q, 0.42 + 0.4 * p); if (S.fw > 0.3) dot9(i + 2, y, q, S.fw * p); } for (i = 0; i < 6; i++) dot9(15 + i, 55 + (i & 1), q, 0.4 + 0.2 * Math.sin(k.t * 3 + i * 2));
}
/* ---------- what falls ---------- */
var RATE = [0, 0, 0, 0, 0, 0.34, 0.95, 0.36, 0.42, 0.5, 0, 0.7], KIND = [-1, -1, -1, -1, -1, 0, 1, 2, 3, 4, -1, 5], SLN = [-0.12, -0.02, -0.12, -0.2, -0.3, -0.9], VEL = [62, 106, 76, 50, 6.2, 94];
function under(X, y) { var T = TOPS[clamp(X | 0, 0, 127)], i; for (i = 0; i < T.length; i++) if (T[i] > y + 0.5) return T[i]; return 72; }
function land9(X) { var T = TOPS[X | 0]; if (T.length && Math.random() < 0.8) return [T[Math.random() * T.length | 0], 1]; return X < 45 ? [48 + Math.random() * 18, 0] : [72, 0]; }

function pick9(S, q, warm) { var r = Math.random(), z = 0, m, L, X; q.k = -1; for (m = 0; m < 6; m++) { z += S.I[m]; if (r < z) { q.k = m; break; } } q.w = Math.random() * 0.8; if (q.k < 0) return; q.y = warm ? Math.random() * 60 : -2 - Math.random() * 26; q.s = SLN[q.k]; X = q.k === 2 && Math.random() < 0.4 ? 46 + Math.random() * 80 : Math.random() * 128; L = land9(X); q.l = L[0]; q.g = L[1]; q.x = X - q.s * (q.l - q.y); q.b = 0; q.h = Math.random() * 6; q.v = VEL[q.k] * (0.85 + Math.random() * 0.3); if (q.y > q.l) q.y = q.l - 1; }
function fall(k, S, fresh) {
  var i, j, q, n = 170, A = S.dp, I = S.I, to, L, x, y, c1 = k.r1, c2 = k.r2, cs = k.wt, f, sum = 0;
  for (i = 0; i < 6; i++) { to = KIND[S.on] === i && S.ct > 2.8 ? RATE[S.on] : 0; I[i] = to > I[i] ? Math.min(to, I[i] + k.dt * (0.012 + I[i] * 0.45)) : Math.max(to, I[i] - k.dt * (0.02 + I[i] * 0.4)); sum += I[i]; }
  if (fresh) { for (i = 0; i < 6; i++) I[i] = KIND[S.on] === i ? RATE[S.on] : 0; for (i = 0; i < n; i++) { A.push({ k: -1, w: 0.01, f: i % 3 ? 1 : 0.7, x: 0.5, y: 0.5, s: 0.1, l: 0.5, g: 0, b: 0, h: 0.5, v: 0.5, vy: 0.5 }); pick9(S, A[i], 1); } }
  if (sum < 0.003 && !S.live) return; S.live = false;
  for (i = 0; i < n; i++) { q = A[i]; if (q.k < 0) { q.w -= k.dt; if (q.w < 0 && sum > 0.004) pick9(S, q, 0); continue; } S.live = true;
    if (q.b) { q.vy += 95 * k.dt; q.y += q.vy * k.dt; q.x += q.s * k.dt; if (q.x < 0 || q.y > 66) { q.k = -1; continue; } if (q.vy > 0 && q.y >= under(q.x, q.y - q.vy * k.dt - 1.2)) { q.y = under(q.x, q.y - q.vy * k.dt - 1.2); q.b++; q.vy = -13 - Math.random() * 7; q.s -= Math.random() * 3; if (q.b > 5) { q.k = -1; continue; } } dot9(q.x, q.y - 1, cs); dot9(q.x + 1, q.y - 1, cs); dot9(q.x, q.y, cs); dot9(q.x + 1, q.y, c2); continue; }
    q.y += q.v * k.dt; q.x += q.v * q.s * k.dt;
    if (q.y >= q.l) { if (q.k === 2 && q.g) { q.b = 1; q.vy = -14 - Math.random() * 10; q.s = Math.random() * 10 - 9; continue; } if (q.k !== 4 && q.g && S.sp.length < 40) S.sp.push([q.x, q.l, 0.01]); pick9(S, q, 0); continue; }
    x = q.x; y = q.y; if (q.k === 4) { x = Math.round(x + Math.sin(k.t * 0.9 + q.h) * 1.8); y = Math.round(y); dot9(x, y, cs); if (q.f === 1) { dot9(x + 1, y, cs); dot9(x, y + 1, cs); dot9(x + 1, y + 1, c2); } continue; } if (q.k === 2) { dot9(x, y, cs); dot9(x + 1, y, cs); dot9(x, y + 1, cs); dot9(x + 1, y + 1, c2); continue; }
    if (q.k === 3) { if (i & 1) { dot9(x, y, cs); dot9(x + 1, y, cs); dot9(x, y + 1, c2); } else for (j = 0; j < 3; j++) dot9(x - j * q.s, y - j, c2, 0.9 - j * 0.2); continue; }
    L = (q.k === 1 ? 9 : q.k === 5 ? 6 : 4) - (q.f < 1 ? 2 : 0); for (j = 0; j < L; j++) dot9(x - j * q.s, y - j, j < 2 && q.f === 1 ? c1 : c2, (q.f < 1 ? 0.5 : 0.85) * (1 - j / L * 0.6)); }
  for (i = S.sp.length - 1; i >= 0; i--) { q = S.sp[i]; q[2] += k.dt * 3.6; f = q[2]; if (f > 1) { S.sp.splice(i, 1); continue; } dot9(q[0] - 1 - f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); dot9(q[0] + 1 + f * 2, q[1] - 1 - f, c1, 0.75 * (1 - f)); }
}
/* the clouds of the valley: below us; their surface torn and streaming, rising and sinking */
function glowIn(k, S, x, y) { var a = 1 - Math.sqrt((x - S.lx) * (x - S.lx) + (y - S.ly) * (y - S.ly) * 2.2) / 27; a *= k.lfs * 1.5; return a > 0 ? a > 0.95 ? 0.95 : a : 0; }
function sea(k, S, Q, all) {
  var v = S.fd, x, y, z, b, a, j, q, q2, t = k.t, lv = S.fl9, i, ds = S.dsea, FNB = S.fnb, g = k.gq, fl = k.lfs > 0.02; if (v < 0.02) return; q = mix(Q[5], Q[6], 0.75); q2 = mix(Q[4], Q[5], 0.25);
  for (y = 28 + (all ? 0 : S.fr & 1); y < H; y += all ? 1 : 2) for (x = 0; x < 84; x++) FNB[y * W + x] = pn(x * 0.055 + ds, y * 0.15 - t * 0.05, 64) * 0.62 + pn(x * 0.15 + ds * 1.6, y * 0.36 - t * 0.09, 64) * 0.38;
  for (y = 28; y < H; y++) for (x = 0, i = y * W, j = i * 3; x < 84; x++, i++, j += 3) { if (GT[i] > 3) continue; b = FNB[i]; z = y - lv + (b - 0.5) * 15; a = clamp(z / 2.6, 0, 1) * 0.96 * v; if (S.fg > 0.02) a = Math.max(a, 0.34 * S.fg * clamp((y - 28) / 8, 0, 1)); if (a < 0.02) continue; z = clamp((b - 0.36) * 3.1 - z * 0.012, 0, 1); var r0 = q2[0] + (q[0] - q2[0]) * z, r1 = q2[1] + (q[1] - q2[1]) * z, r2 = q2[2] + (q[2] - q2[2]) * z; if (fl) { z = glowIn(k, S, x, y) * (0.45 + z * 0.55); r0 += (g[0] - r0) * z; r1 += (g[1] - r1) * z; r2 += (g[2] - r2) * z; } fb[j] += (r0 - fb[j]) * a; fb[j + 1] += (r1 - fb[j + 1]) * a; fb[j + 2] += (r2 - fb[j + 2]) * a; }
}
/* the same clouds in front of the wall, up to the doorstep */
function lap(k, S, Q, all) {
  var v = S.lpv, x, y, a, b, i, j, z, q, q2, lv = S.lpl, F = S.fnl, t = k.t, ds = S.dsea, y0, g = k.gq, fl = k.lfs > 0.02, r0, r1, r2; if (v < 0.02 || lv > 71) return; q = mix(Q[5], Q[6], 0.75); q2 = mix(Q[4], Q[5], 0.25); y0 = Math.max(30, Math.floor(lv - 17));
  for (y = 30 + (all ? 0 : S.fr & 1); y < H; y += all ? 1 : 2) if (y >= y0 - 2) for (x = 38; x < W; x++) F[y * W + x] = pn(x * 0.05 + ds * 1.3 + 9, y * 0.1 - t * 0.06, 64) * 0.66 + pn(x * 0.14 + ds * 2, y * 0.26 + 5, 64) * 0.34;
  for (y = y0; y < H; y++) for (x = 39, i = y * W + 39, j = i * 3; x < W; x++, i++, j += 3) { b = F[i]; z = y - lv + (b - 0.5) * 24 - clamp((x - 76) / 50, 0, 1) * 3; if (x < 62) z -= (62 - x) * 0.55; a = clamp(z / 4, 0, 1) * 0.94 * v; if (a < 0.02) continue; z = clamp((b - 0.36) * 3.1, 0, 1); r0 = q2[0] + (q[0] - q2[0]) * z; r1 = q2[1] + (q[1] - q2[1]) * z; r2 = q2[2] + (q[2] - q2[2]) * z; if (fl) { z = glowIn(k, S, x, y) * (0.45 + z * 0.55); r0 += (g[0] - r0) * z; r1 += (g[1] - r1) * z; r2 += (g[2] - r2) * z; } fb[j] += (r0 - fb[j]) * a; fb[j + 1] += (r1 - fb[j + 1]) * a; fb[j + 2] += (r2 - fb[j + 2]) * a; }
}
/* evening: the last sun still reaches the upper halls; the valley and the foot of the wall are already blue */
var LG = null;
function lastlight(k, S) { var v = k.sun, i, j, x, y, a; if (v < 0.03) return; if (!LG) { LG = new Float32Array(CN); for (y = 0; y < H; y++) for (x = 0; x < W; x++) LG[y * W + x] = clamp((37 - y - (x - 80) * 0.1 + (n2(x * 0.12, 5) - 0.5) * 5) / 7, -1, 1); }
  for (y = 0; y < H; y++) for (x = 39, i = y * W + 39, j = i * 3; x < W; x++, i++, j += 3) { if (GT[i] < 4) continue; a = LG[i] * v; if (a > 0) { fb[j] = Math.min(255, fb[j] * (1 + 0.24 * a) + 14 * a); fb[j + 1] *= 1 + 0.08 * a; fb[j + 2] *= 1 - 0.3 * a; } else { a = -a; fb[j] *= 1 - 0.34 * a; fb[j + 1] *= 1 - 0.22 * a; fb[j + 2] = fb[j + 2] * (1 - 0.02 * a) + 12 * a; } } }

/* ---------- the clockwork ---------- */
var COV = [0, 0, 0, 0, 0, 0, 0, 0.1, 0.42, 1, 0, 0], FWS = [0, 0, 0, 0, 0, 0.3, 1, 0, 0.1, 0, 0, 0.55], WET = [0, 0, 0, 0, 0.1, 0.5, 1, 0, 0.5, 0, 0, 0.8], WIN = [0.14, 0.2, 0.9, 0.12, 0.03, 0.1, 0.05, 0.28, 0.2, 0.05, 0.04, 1.3], LMP = [0, 0, 0, 0, 0.35, 0.75, 0.8, 0.2, 0.7, 0.3, 0.5, 1], SMK = [0.95, 0.9, 0.9, 1, 0.7, 0.5, 0.12, 0.7, 0.6, 0.9, 1, 0.1], DRP = [0, 0, 0, 0, 0, 0.45, 1, 0, 0.4, 0, 0, 0.7], ICE = [0, 0, 0, 0, 0, 0, 0, 0, 0.55, 1, 0, 0], CLR = [1, 0.85, 1, 0, 0, 0, 0, 0.7, 0, 0, 0.75, 0], SHD = [0.42, 1, 0.55, 0, 0, 0, 0, 0.45, 0, 0, 0.4, 0], FLV = [57, 55, 66, 52, 42, 53, 57, 59, 54, 55, 59, 47], FAM = [5, 5, 0, 4, 3, 3, 2, 3, 3, 3, 2, 3], FDN = [0.85, 0.85, 0, 0.85, 1, 0.8, 0.7, 0.75, 0.85, 0.8, 0.7, 1], LPL = [72, 72, 72, 66, 48, 65, 66, 72, 62, 66, 72, 57], LPV = [0, 0, 0, 0.8, 1, 0.8, 0.8, 0, 0.85, 0.8, 0, 1], LAM = [0, 0, 0, 3, 7, 3, 2, 0, 3, 3, 0, 4], SHV = [1, 1, 1, 0.12, 0.1, 0, 0, 0.9, 0, 0, 0.8, 0];
function clock(k, S, on, fresh) {
  var i, e = 1 - Math.exp(-k.dt * 0.5), w = S.w, dt = k.dt, v, td, z = 0; for (i = 0; i < 12; i++) { S.v[i] += ((i === on ? 1 : 0) - S.v[i]) * e; w[i] += (S.v[i] - w[i]) * e; if (w[i] < 0.0015 && i !== on) w[i] = 0; z += w[i]; } for (i = 0; i < 12; i++) w[i] /= z;
  S.el += (k.el - S.el) * (1 - Math.exp(-dt * 0.35)); k.el = S.el; td = k.el > (S.td === 0 ? 0.32 : 0.4) ? 0 : k.el > (S.td === 2 ? -0.08 : -0.16) ? 1 : 2; S.td = td;
  k.dw = clamp((k.el - 0.12) / 0.5, 0, 1); if (k.dw > 0.996) k.dw = 1; if (k.dw < 0.004) k.dw = 0; k.nW = k.dw > 0 ? 0 : 1 - clamp((k.el + 0.4) / 0.5, 0, 1); if (k.nW > 0.996) k.nW = 1; k.uW = 1 - k.dw - k.nW;
  function go(n, to, r, d) { if (fresh) S[n] = to; else if (S.ct > d) S[n] = near(S[n], to, r * dt); }
  go('cov', COV[on], 0.085, on > 6 && on < 10 ? 5 : 2.5); go('fw', FWS[on], 0.09, 4); go('wet9', WET[on], 0.1, 4); go('wn', WIN[on], 0.15, 0); go('ice', ICE[on], 0.08, 4); go('smk', SMK[on], 0.12, 0); go('drp', DRP[on], 0.12, 4); go('stn', on === 7 ? 1 : 0, on === 7 ? 0.12 : 0.09, on === 7 ? 5 : 1.5); go('fg', on === 4 ? 1 : 0, 0.13, 0.5); go('fd', FDN[on], 0.1, 0.5); go('shut', on === 11 ? 1 : 0, 0.7, 2.5); go('lpv', LPV[on], 0.12, 0.5); go('plm', on === 2 ? 1 : 0, 0.15, 0.5);
  v = FLV[on] + Math.sin(k.t * 0.26 + 1) * FAM[on]; if (fresh) S.fl9 = v; S.fl9 = near(S.fl9, v, dt * 2.4); v = LPL[on] + Math.sin(k.t * 0.3 + 2) * LAM[on]; if (fresh) S.lpl = v; S.lpl = near(S.lpl, v, dt * 3);
  go('lamp', td > 0 ? 1 : LMP[on], 0.13, 1.5); go('sl9', td === 2 ? 1 : td === 1 ? (on > 2 && on !== 7 && on !== 10 ? 1 : 0.6) : on === 11 || on === 6 ? 0.5 : 0, 0.16, 1);
  S.wp += dt * (0.55 + S.wn * 1.5); S.px -= dt * (4.6 + S.wn * 7); if (S.px < -400) S.px += 400; S.dsea += dt * (0.07 + S.wn * 0.2);
  for (i = 0; i < 12; i++) S.cx[i] += dt * CDF[i];
  /* water, wheel and rope: one speed for all */
  S.flow = (1 - smooth01(S.ice, 0.3, 0.95)) * (0.8 + S.fw * 1.5); S.fp += dt * 4.2 * (1 - smooth01(S.ice, 0.3, 0.95)) * (1 + S.fw * 0.5); S.wa -= dt * S.flow * 1.05; if (S.wa < -TAU) S.wa += TAU; S.rp += dt * S.flow * 2.6; if (S.rp > 48) S.rp -= 48;
  /* the wind in the bell */
  S.bp += dt * 2.5; S.ba = -Math.max(0, S.wn - 0.35) * 0.16 + Math.sin(S.bp) * Math.max(0, S.wn - 0.3) * 0.46;
  /* avalanche: every half minute or so while the far face can be seen */
  z = on === 0 || on === 1 || on === 3 || on === 7 || on === 10 || on === 9; if (S.av > 0) { S.av += dt / 9; if (S.av >= 1) { S.av = 0; S.aw = 15; } } else if (z) { S.aw -= dt; if (S.aw < 0) S.av = 0.001; }
  k.clr = 0; k.shade = 0; k.sheen = 0; for (i = 0; i < 12; i++) { k.clr += w[i] * CLR[i]; k.shade += w[i] * SHD[i]; k.sheen += w[i] * SHV[i]; } k.shade *= 1 - 0.4 * k.nW; k.sheen *= 0.95 - 0.45 * k.nW; k.sun = k.uW * k.clr; k.moon = k.nW * Math.max(0, k.clr - w[10] * 0.7);
}

function palette9(k, S, Q) {
  var i, w = S.w, dull = 0, d = k.dw, u = k.uW, n = k.nW, g = w[6] * 0.5 + w[11] * 0.6 + w[5] * 0.3 + w[8] * 0.2; for (i = 3; i < 12; i++) dull += w[i] * [0.1, 0.36, 0.2, 0.28, 0, 0.24, 0.06, 0.02, 0.26][i - 3]; k.tc = {}; k.wl = 0; k.G = []; k.M = [0.5, 0.5, 0.5]; k.A = [0.5, 0.5, 0.5];
  var MD = [1, 1, 1], MU = [0.96, 0.8, 0.76], MN = [0.52, 0.6, 0.84], AD = [0, 0, 0], AU = [8, 6, 18], AN = [14, 20, 38], hz = Q[2];
  for (i = 0; i < 3; i++) { k.M[i] = (MD[i] * d + MU[i] * u + MN[i] * n) * (1 - dull) * (1 - 0.12 * g); k.A[i] = AD[i] * d + AU[i] * u + AN[i] * n + (Q[4][i] * 0.5 + hz[i] * 0.42) * dull; }
  k.wt = T3(k, '#ffffff', '#fff0e4', '#d4e2ff'); k.sc = mix(T3(k, '#ffffff', '#ffe6e0', '#ccdcfa'), Q[2], w[8] * 0.4); k.sc2 = mix(T3(k, '#dce6fa', '#ccb0d0', '#94a8dc'), Q[4], w[8] * 0.35); k.shq = mix(T3(k, '#5468a8', '#443c80', '#182458'), Q[9], 0.35); k.gq = mix(mix('#fff4d0', '#ffe4d0', u), '#e8e4ff', n); k.glow = Math.max(0, 1 - d * 1.5); k.r1 = mix(nq(k, '#f4faff'), k.wt, 0.4); k.r2 = mix(nq(k, '#bcd0f0'), Q[5], 0.3); k.ashq = nq(k, '#a87858'); k.icq = T3(k, '#b8e4f8', '#b8b4e0', '#8cb0e8'); k.goose = mix(Q[9], T3(k, '#50608c', '#4c3c70', '#1c2850'), 0.6);
}
var FP = [[24, 6, 4.8], [38, 9, 6.4], [18, 14, 5.4], [33, 15, 7.2], [21, 4, 5], [41, 5, 6.2], [28, 11, 5.6]], FS = [[24, 52], [62, 56], [40, 47], [84, 58], [14, 56], [54, 50], [100, 60]];
function flash(k, S, on) {
  var w = S.w, p, lf; S.lnx -= k.dt; if (S.lnx < 0 && (on === 11 && w[11] > 0.8)) { S.li++; p = FP[S.li % 7]; S.lt = 1; S.lnx = p[2]; if (on === 11) p = FS[S.li % 7]; S.lx = p[0]; S.ly = p[1]; } S.lt = Math.max(0, S.lt - k.dt * 0.6);
  lf = Math.pow(Math.sin(S.lt * PI), 2) * (0.76 + 0.24 * Math.sin(S.lt * 11 + S.li)) * (w[11] * 0.6); if (lf < 0.004) lf = 0;
  var sf = S.sfr || (S.sfr = STORMF.make({ id: 'cliffmonastery', x0: 0, x1: 100, y1: 40, top: 1, base: 21, ground: 36, size: 'medium', free: [2, 50], designs: 'ABC', light: -1, from: -1 })); STORMF.step(sf, w[10], k.t); if (sf.flash > lf) lf = sf.flash;
  if (on === 5 || on === 6 || on === 7 || on === 8) { S.wet = Math.min(10, S.wet + k.dt); S.bt = -1; } else if (on > 1 || k.dw < 0.6) { S.wet = 0; S.bt = -1; } else { if (S.wet >= 6) { S.bt = 0; S.hold = 74; } S.wet = 0; } if (S.bt >= 0) { S.bt += k.dt; if (S.bt > S.hold) S.bt = -1; } S.bw = clamp(S.bw + k.dt * (S.bt > 5 ? 0.17 : on < 2 && k.dw > 0.6 ? -0.1 : -0.3), 0, 1); return lf;
}
/* an edge of light on the side of the moon, the evening or the flash */
function rimlight(q, r, all) { var x, y, i, j; for (y = 3; y < H; y++) for (x = 39; x < W; x++) { i = y * W + x; if (!RIM[i] || !all && RIM[i] < 2) continue; j = i * 3; fb[j] += (q[0] - fb[j]) * r; fb[j + 1] += (q[1] - fb[j + 1]) * r; fb[j + 2] += (q[2] - fb[j + 2]) * r; } }
var GLW = [[98, 12, 11, 0.3], [87, 27, 13, 0.32], [80, 37, 11, 0.28], [93, 37, 11, 0.28], [80, 50, 14, 0.36], [113, 29, 10, 0.28], [104, 49, 8, 0.26], [116, 8, 5, 0.3]];
function lamplight(k, S) { var i, g, v = S.lamp * (1 - k.dw * 0.85) * (1 - S.shut * 0.45); if (v > 0.03) for (i = 0; i < 8; i++) { g = GLW[i]; halo(g[0], g[1], g[2], '#ffa848', g[3] * v); } for (i = 0; i < k.G.length; i++) { g = k.G[i]; if (g[4] > 0.02) halo(g[0], g[1], g[2], g[3], g[4]); } }
var SKM = null;
function storm9(k, S, Q) { var i; if (!SKM) { SKM = new Uint8Array(W * H); for (i = 0; i < W * H; i++) SKM[i] = GT[i] > 3 ? 0 : 1; } STORMF.draw(S.sfr, fb, W, H, [k.dw, k.uW, k.nW], [Q[0], Q[1], Q[2]], null, SKM); }
function background(k, S, Q, lf, w, on, all) { skyfill(k, S, Q); starry(k, S); sunglow(k, Q, S); moon9(k, S); clouds(k, S, Q, 0); if (S.sfr.on) storm9(k, S, Q); rainbow(k, S); farland(k, S, Q); hamlet(k, S, Q); avalanche(k, S); plumes(k, S); sea(k, S, Q, all); }
W3.add({ id: 'cliffmonastery', name: 'Cliff Monastery', how: 'White, ochre and red halls with golden roofs climb a sheer rock wall on timber props, with a stair cut in the rock, a long thin waterfall that drives a mill wheel, and a rope bridge to a bell on a needle of rock. Opposite stands a great snow range, far below runs a river. Clear: the sun walks over the halls in a band, gold flashes, incense curls up and an avalanche powders down the far face. Windy: the fall is blown to a veil, bell and bridge swing and snow streams from the summits. Fog: the clouds of the valley rise to the doorstep. Rain: a dozen new falls run down the wall; downpour makes them roar and the wheel race. Hail bounces from roof to roof, sleet hangs ice on the wheel, snow stops the fall and slides from the golden roofs into the deep. Lightning glows in a far tower of cloud, in a storm inside the clouds below. At dusk the last sun stays on the upper halls and rows of butter lamps wake; by night lanterns climb the stair',
  ev: [
    { id: 'cranes', mean: 520, dur: 20, ok: function (q) { return !q.storm && !q.rain; }, start: function (e) { e.b = []; for (var i = 0; i < 6; i++) e.b.push([Math.abs(i - 2) * 6 + rR(-1, 1), (i - 2) * 2.2 + rR(-0.5, 0.5), rR(0, 6)]); }, draw: function (e, q) { e.b.forEach(function (b) { var x = Math.round(82 - e.p * 130 + b[0]), y = Math.round(20 + b[1] - e.p * 6), s = Math.sin(e.tt * 4 + b[2]), c = q.night ? '#c4d0f8' : q.dusk ? '#5c4470' : '#5c6c9c', d = s > 0.3 ? -1 : s < -0.3 ? 1 : 0; if (x > 78) return; er(x - 1, y, 4, 1, c); er(x + 1, y + d, 2, 1, c); er(x - 3, y, 2, 1, c); }); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), S = c.st.cm9, on = o.page && IX[o.page] !== undefined ? IX[o.page] : k.storm ? 11 : k.snow ? 9 : k.rain ? 5 : k.cloudy ? 3 : o.wind >= 20 ? 2 : 0, fresh = !S, w, Q, lf, v; place(); skies9();
    if (fresh) { S = c.st.cm9 = { on: on, td: k.el > 0.36 ? 0 : k.el > -0.12 ? 1 : 2, w: new Float64Array(12), v: new Float64Array(12), ct: 99, el: k.el, I: new Float64Array(6), dp: [], sp: [], cx: new Float64Array(12), cov: 1e-9, fw: 1e-9, wet9: 1e-9, wn: 1e-9, smk: 1e-9, drp: 1e-9, stn: 1e-9, fg: 1e-9, fd: 1e-9, fl9: 60.5, lpl: 60.5, lpv: 1e-9, plm: 1e-9, lamp: 1e-9, sl9: 1e-9, ice: 1e-9, shut: 1e-9, wp: 0.5, px: 40.5, dsea: 0.5, lt: 1e-9, lnx: 2.5, li: 0, lx: 24.5, ly: 6.5, wet: 1e-9, bt: -1 - 1e-9, bw: 1e-9, hold: 74, fr: 0, live: true, fnb: new Float32Array(CN), fnl: new Float32Array(CN), wa: 0.1, fp: 0.5, rp: 3.5, flow: 0.5, ba: 1e-9, bp: 1e-9, av: 1e-9, aw: 3.5, bare: new Float64Array(9), lump: [], sq: 1e-9, sr: 1, si: 5, sw: 3.5 }; S.av = 0; S.w[on] = S.v[on] = 1; }
    if (S.on !== on) { S.on = on; S.ct = 0; } S.ct += k.dt; S.fr++;
    clock(k, S, on, fresh); w = S.w; Q = tints(k, w); palette9(k, S, Q); lf = flash(k, S, on); k.lfs = lf * smooth01(w[11], 0.3, 0.9) * 1.5;
    background(k, S, Q, lf, w, on, fresh || S.fr < 3); solids(k, S, Q);
    windows9(k, S); if (S.stn > 0.02) stones(k, S); smoke(k, S, Q); bell(k, S); windbells(k, S); bridge(k, S); falls(k, S); longfall(k, S); wheel(k, S); stream(k, S); hoist(k, S); stairlamps(k, S); icicles(k, S); slide(k, S);
    if (k.sun > 0.03) lastlight(k, S);
    if (k.moon > 0.03) rimlight(C('#c8dcff'), 0.5 * k.moon, true); if (k.sun > 0.03) rimlight(C('#ffc078'), 0.45 * k.sun, true); if (lf > 0.03) rimlight(k.gq, Math.min(0.9, 0.85 * lf), true);
    eaves(k, S); lamplight(k, S); lap(k, S, Q, fresh || S.fr < 3);
    fall(k, S, fresh);
  } });
