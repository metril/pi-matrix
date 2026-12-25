/* snow globe: a huge glass globe, cropped by the top edge, on a carved cherrywood base with a winding key, on the sill of a window above a mountain lake.
   Fixed place: left the lake with a massif, a far village, a jetty and a moored boat; the globe over the middle and right; a real fir at the far right.
   In the globe: a toy alpine town, church in the middle, gabled houses, a cable gondola to the peak, a train through two tunnels, a frozen pond.
   The globe is a lens: the window behind stands upside down and bent in it. All weather is outside or on the glass; the snow inside answers to the key, to thunder and to knocks.
   Day light falls from the upper right, the evening sun sets over the lake at x 33, the moon stands at x 34. Nobody is here. */
var PG = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
function tab(s) { return s.trim().split(/\s*\|\s*/).map(function (r) { return r.split(/\s+/).map(function (h) { return C('#' + h).slice(); }); }); }
/* one entry per scene: day dusk night. 0-2 sky top, middle, low; 3 cloud light, 4 cloud dark; 5 far lake, 6 near lake; 7 light all round, 8 light of sun or moon; 9 sill */
var TB = [
  tab('2c8cec 1c3c70 0c1c5c|3c9cf4 3c4c8c 142c64|1c80e0 701c44 082c4c|98a8c0 484c70 2c3258|d0dee0 a87468 485674|5890b4 24445c 10304c|3c7470 14403c 08343c|4c9ce8 2c3c6c 1c2e6c|8490a0 3c4460 2a3048|7c98d4 4448a0 182868|6c70d0 38205c 1c124c|3c4c74 2c2048 121c2a'),
  tab('6cc0fa a86c80 2044 90|80c8fa c4809c 305c9c|54b4f4 dc4c3c 14607c|b8c4d4 84748c 485280|dce8e6 d09c80 6a7c94|8cb8d0 446c80 1e4c6c|68a094 2c6458 12565c|84c0f4 7c8c7c 4068b0|a0aab4 6c7888 44526e|a8bce8 8884d0 344894|a494e0 9c4c7c 402c80|6c809c 6c4058 283a4a'.replace('2044 90', '204490')),
  tab('c8f0f4 ffb450 5080cc|d8f4f4 ffcc94 70a4d0|c0ecf4 ffa43c 58acbc|dce2e6 dca898 707ca0|ecf2ee f4cca4 90a4b4|c4e0e4 88acac 4078 94|a8c8b8 68987c 307c80|d8f0fc f4dc70 94c4f0|c0c6ca acacac 7080 98|d4e0f8 e4c4ec 7488cc|ffdcc8 ff9078 8454ac|ece4b0 ff9c4c 587888'.replace('4078 94', '407894').replace('7080 98', '708098')),
  tab('ffffff ffc890 9cb4e8|ffffff ffd0b0 a8c8e8|f4fcff ffa858 7cc4d0|e8ecf0 e8b8a8 7884a8|f8faf6 ffdcb8 a0b0bc|b4c4cc 6c94a0 38648c|90a4a4 44806c 246468|ffffff f0e08c a8ccf4|b4bcc4 9498a0 5c6c88|f4f6fc d4bcf0 8c9ce0|fff4ec ffb098 b088d8|a0acb0 c87860 445c6c'),
  tab('a4c8ec 6c6890 283c80|8cacd8 886c98 2c4884|94c8ec 8c3444 1c4c68|a4b0c4 685c80 38406c|c8d6d8 c08c78 5c6c88|748c9c 2c4c60 163654|4c686c 184840 0c3c44|7098cc 505c70 28407c|78848f 485068 343c58|a8b8dc 6060b0 3a50a4|7878c4 603468 2c1c64|344064 40264c 16222e'),
  tab('58b8dc c08070 2c589c|64b8d8 c48c94 3c74a4|3490c8 b83c40 186c88|90a4b4 746880 404c78|ccdad8 cca084 687c90|64a4bc 3c6474 1c4c68|64888c 285c54 14545c|68b0dc 748478 3c68b0|88949c 586474 3c4a64|a4bcdc 7474c0 4860b4|8488d0 944870 3c2c80|5c7480 6c3c50 20343e'),
  tab('1c7cbc 344870 102458|2c80bc 4c5888 183c70|1464a4 5c2044 0c3854|6c8098 44486c 283258|acc0c4 94706c 485a74|3c7898 1c3c50 0c2c48|406464 103c3c 083438|3c84bc 344c64 1c3870|60707c 343e54 283248|7898c0 444890 283c84|545cac 3c1c54 1c1450|34505c 281c3c 0c1c28'),
  tab('c0d0f4 7c6c94 4c60ac|c0d4f4 8874a0 5070ac|bcd4f0 84506c 3c7090|c4cad8 847c98 586490|d8dede a88c88 6c7c94|a4b8c8 54748c 3c6488|8ca8ac 406c68 34686c|c8dcf8 74808c 5474b4|b0b8c4 687080 50607c|d0d8f0 7474bc 5870bc|b4acdc 744c80 54449c|8c9ca8 705878 3c5468'),
  tab('ffecb8 ffb060 b0c8ff|ffecc0 ffbc88 a8d0f4|fff0c0 ff8440 88dce4|f0f0f0 f0b8a0 8c98c4|fcf8ec ffd4a8 a4b8d0|dce8ec 9cc0c4 70a4c4|c0d4d0 78b498 58a8a8|ffffff fce878 b8dcff|dce0e4 b4b8bc 8c9cb8|fcfcff e4ccff b4c4ff|ffe8c8 ff9c80 b890f0|d4dcd4 f49c50 7c9cac'),
  tab('f0b89c a85c5c 58407c|f0b8a0 ac6878 58508c|f0b090 a83c44 40547c|d4ac a4 805c74 544c78'.replace('d4ac a4', 'd4aca4') + '|e0c4b4 b48478 686c88|b49c9c 505c74 3c4c78|98989c 406058 305460|e0b8b0 848068 50609c|b4a4a4 6c6470 504e6c|e0c4c8 786cac 5c60ac|c89cb0 844868 503880|948c90 6c4458 343a50')];
var NC = TB.length;
/* sun or moon: 1 = out; strength of its light */
var ORB = [[1, 1, 1], [1, 1, 1], [1, 1, 1], [0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0], [1, 1, 1], [0, 0, 0], [0, 0, 0], [0.6, 1, 0], [0, 0, 0]];
var KST = [[1, 1, 0.8], [0.95, 0.95, 0.75], [1, 1, 0.8], [0.35, 0.45, 0.35], [0.4, 0.55, 0.4], [0.25, 0.3, 0.35], [0.2, 0.3, 0.35], [0.85, 0.9, 0.85], [0.25, 0.3, 0.35], [0.5, 0.55, 0.6], [0.7, 0.9, 0.5], [0.3, 0.75, 0.35]];
/* levels: ov long cloud, cu fair cloud, ci wisps, th thundercloud, ms storm mass, fg fog, dr drops on the pane, sh sheets of water, ha hail, sl sleet, sf flakes, sn snow lying outside,
   wv waves, wn wind, lp town lamps by day, cd breath on the glass, fr frost, pu puddle on the sill, ai snow in the air inside, hi lake level, le leaves, op window open */
var LV = {
  ov: [0, 0, 0, 1, 0.5, 0.9, 0.8, 0.6, 1, 0.8, 0, 0.3], cu: [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], ci: [0.8, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], th: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0], ms: [0, 0, 0, 0, 0, 0, 0.2, 0.7, 0, 0, 0, 1],
  fg: [0, 0, 0, 0.05, 1, 0.25, 0.5, 0, 0.25, 0.3, 0, 0.1], dr: [0, 0, 0, 0, 0.12, 1, 0.7, 0, 0.3, 0, 0, 0.8], sh: [0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0], ha: [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], sl: [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0],
  sf: [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0], sn: [0, 0, 0, 0, 0, 0, 0, 0.3, 0.45, 1, 0, 0], wv: [0.2, 0.3, 1, 0.12, 0, 0.1, 0.25, 0.3, 0.25, 0.08, 0.05, 1], wn: [0.06, 0.12, 0.85, 0.05, 0, 0.06, 0.05, 0.15, 0.15, 0.05, 0.03, 0.7],
  lp: [0, 0, 0, 0.25, 0.8, 0.7, 1, 0.1, 0.7, 0.35, 0.35, 1], cd: [0, 0, 0, 0, 0.86, 0.12, 0.3, 0, 0.12, 0, 0, 0], fr: [0, 0, 0, 0, 0, 0, 0, 0.12, 0.42, 0.78, 0, 0], pu: [0, 0, 0, 0, 0, 0.12, 1, 0, 0.35, 0, 0, 0.6],
  ai: [0, 0.03, 0.3, 0.3, 0, 0, 0.12, 0.2, 0.06, 0.45, 0, 0.7], hi: [0, 0, 0, 0, 0, 0.2, 1, 0, 0.2, 0, 0, 0.5], bz: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1], le: [0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0.6], op: [0.5, 0.5, 1, 0.4, 0.3, 0.1, 0.05, 0.6, 0.15, 0.1, 0.5, 0.3] };
var LT = { ov: [0.3, 10, 9], cu: [0.4, 11, 10], ci: [0.4, 10, 9], th: [0.4, 12, 10], ms: [0.4, 11, 10], fg: [0.5, 11, 10], dr: [3.4, 9, 9], sh: [5, 9, 7], ha: [3.4, 8, 5], sl: [3.4, 8, 6], sf: [3.4, 9, 6], sn: [5, 14, 14], wv: [1, 9, 9], wn: [0.5, 7, 7], lp: [2, 7, 7], cd: [2, 12, 12], fr: [5, 14, 12], pu: [7, 12, 13], ai: [1.5, 6, 9], hi: [6, 12, 12], bz: [2, 9, 8], le: [1, 5, 4], op: [0.5, 6, 6] };
var LK = Object.keys(LV);

/* ---- fixed geometry ---- */
var NP = W * H, CX = 82, CY = 22, R = 35, YB = 51, HZ = 41, SILL = 53;
var NZ = (function () { var n = new Float32Array(256 * 64), x, y, i, o = [], q; for (i = 0; i < 16; i++) o.push([1 + Math.floor(hsh(i * 3.7) * 9), 1 + Math.floor(hsh(i * 5.9) * 5), hsh(i * 7.1) * 6.283, 0.6 + 0.5 * hsh(i * 9.7)]);
  for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { q = 0; for (i = 0; i < 16; i++) q += Math.sin((x * o[i][0] / 256 + y * (i & 1 ? 1 : -1) * o[i][1] / 64) * 6.283185 + o[i][2]) * o[i][3]; n[y * 256 + x] = clamp(0.5 + q / 9, 0, 1); } return n; })();
function nz(x, y) { return NZ[((y + 6400 | 0) & 63) * 256 + ((x + 8192 | 0) & 255)]; }
/* a raster of things: colour, light all round, day light (upper right), low light (left), lamplight, snow threshold (2 = never), haze */
function Layer() { this.on = new Uint8Array(NP); this.r = new Float32Array(NP); this.g = new Float32Array(NP); this.b = new Float32Array(NP); this.a = new Float32Array(NP); this.d = new Float32Array(NP); this.l = new Float32Array(NP); this.w = new Float32Array(NP); this.s = new Float32Array(NP).fill(2); this.h = new Float32Array(NP); this.list = null; }
Layer.prototype.put = function (x, y, c, a, d, l, s, h) { x = Math.floor(x); y = Math.floor(y); if (x < 0 || x >= W || y < 0 || y >= H) return; c = C(c); var p = y * W + x; this.on[p] = 1; this.r[p] = c[0]; this.g[p] = c[1]; this.b[p] = c[2]; this.a[p] = a; this.d[p] = d; this.l[p] = l; this.s[p] = s === undefined ? 2 : s; this.h[p] = h || 0; };
Layer.prototype.done = function (f) { var o = []; for (var p = 0; p < NP; p++) if (this.on[p] && (!f || f(p % W, p / W | 0))) o.push(p); this.list = new Int32Array(o); };
var GA = new Float32Array(NP), RR = new Float32Array(NP), AN = new Float32Array(NP), LENS = new Int32Array(NP), GP = [];
(function () { for (var y = 0; y < YB; y++) for (var x = 0; x < W; x++) { var u = (x + 0.5 - CX) / R, v = (y + 0.5 - CY) / R, r = Math.sqrt(u * u + v * v), p = y * W + x; RR[p] = r; AN[p] = Math.atan2(v, u); GA[p] = clamp((1 - r) * R + 0.5, 0, 1); if (GA[p] <= 0) continue; GP.push(p);
  var m = 0.86 + 0.5 * Math.pow(r, 5), sx = 58 - u * 58 * m, sy = 27 - v * 29 * m; LENS[p] = clamp(Math.round(sy), 1, 50) * W + clamp(Math.round(sx), 1, W - 5); } GP = new Int32Array(GP); })();

/* ---- outside: massif left, far hills, village, jetty ---- */
var OUT = new Layer();
function massif(x) { return Math.min(20 + Math.abs(x - 9) * (x < 9 ? 1 : 1.05) + (x > 9 ? 1.2 * Math.sin(x * 1.1) : 0), 28 + Math.abs(x - 21) * 1.1, 41); }
function hills(x) { return 37.4 - 2.2 * Math.exp(-Math.pow((x - 60) / 16, 2)) - 5 * Math.exp(-Math.pow((x - 100) / 22, 2)) - 1.2 * Math.sin(x * 0.13 + 1) + (x > 26 && x < 42 ? 1.2 : 0); }
(function () { var x, y, t, r, e, s;
  for (x = 0; x < W; x++) { t = Math.round(hills(x)); for (y = t; y < HZ; y++) OUT.put(x, y, y > 38 ? '#7cb48c' : '#6c9cb0', y === t ? 0.86 : 0.74, 0.2, 0.12 + (y === t ? 0.2 : 0), 0.45 + 0.4 * nz(x * 5, y * 9), 0.55); }
  for (x = 0; x < 34; x++) { t = Math.round(massif(x)); for (y = t; y < HZ; y++) { r = 9 + (y - 20) * 0.22 + 1.4 * Math.sin(y * 0.9); if (x > 16) r = 21.5 + (y - 28) * 0.2; e = x < r; s = nz(x * 7 + y * 3, y * 6);
      OUT.put(x, y, y > 37 ? '#5c9c78' : y > 33 ? '#5888a0' : '#8494c4', e ? 0.72 : 0.84, e ? 0.02 : 0.42, e ? 0.5 : 0.03, y < 24 + 7 * s ? 0 : y < 33 ? 0.2 + 0.6 * s : 0.5 + 0.5 * s, 0.26); } }
  /* the far village on the shore */
  [[25, 39, '#e07860'], [27, 39, '#f0e8d8'], [30, 39, '#e8b060'], [33, 39, '#e88078'], [38, 39, '#f0e8d8']].forEach(function (q) { OUT.put(q[0], q[1], q[2], 0.95, 0.2, 0.2, 2, 0.3); OUT.put(q[0] + 1, q[1], q[2], 0.8, 0.3, 0.1, 2, 0.3); OUT.put(q[0], q[1] - 1, '#a85c68', 0.8, 0.2, 0.2, 0.3, 0.3); OUT.put(q[0] + 1, q[1] - 1, '#a85c68', 0.8, 0.2, 0.1, 0.3, 0.3); }); OUT.put(28, 37, '#c06868', 0.9, 0.2, 0.2, 2, 0.3); OUT.put(28, 36, '#c06868', 0.9, 0.2, 0.2, 2, 0.3); OUT.put(28, 38, '#f0e8d8', 0.9, 0.2, 0.2, 2, 0.3);
  OUT.done(); })();
var VIL = [[25, 39, 0.3], [27, 39, 0.1], [31, 39, 0.5], [33, 39, 0.7], [38, 39, 0.2], [7, 40, 0.8], [14, 39, 0.6], [118, 38, 0.4], [121, 39, 0.6]];
/* the fir by the window: half widths of each row, drawn swaying */
var FIR = (function () { var o = [], y; for (y = 0; y < 40; y++) { var g = y % 7; o.push([0.6 + y * 0.1 + g * (0.75 + y * 0.03), g]); } return o; })();

/* ---- the town in the globe ---- */
var TN = new Layer(), EM = [], CHIM = [], LAMP = [[77, 38], [87, 38], [97, 38]], PK = [97, 14];
function inG(x, y) { return x >= 0 && x < W && y >= 0 && y < YB && RR[y * W + x] < 0.955; }
function tp(x, y, c, a, d, l, s) { x = Math.floor(x); y = Math.floor(y); if (inG(x, y)) TN.put(x, y, c, a, d, l, s); }
function toyPeak(x) { return Math.min(14 + Math.abs(x - 97) * (x < 97 ? 1.02 : 1.1) + 0.9 * Math.sin(x * 1.3), 23.5 + Math.abs(x - 64) * 0.85 + 0.7 * Math.sin(x * 1.1), 27.5 + Math.abs(x - 80) * 0.9); }
function tGround(x) { return 35.5 + 1.2 * Math.sin(x * 0.17 + 1) - (x > 98 ? (x - 98) * 0.12 : 0) - (x < 62 ? (62 - x) * 0.18 : 0); }
function firT(cx, yb, h, c1, c2) { for (var j = 0; j < h; j++) { var g = j % 3, w = 0.5 + (j / h) * (h * 0.24) + g * 0.55, y = yb - h + j, x; for (x = Math.ceil(cx - w); x <= cx + w; x++) { var e = x < cx; tp(x, y, e ? c1 : c2, e ? 0.66 : 0.72, e ? 0.02 : 0.3, e ? 0.45 : 0.02, g === 0 ? 0.25 + 0.4 * hsh(x * 3 + y) : g === 1 && hsh(x * 7 + y * 3) > 0.5 ? 0.75 : 2); } } tp(cx, yb, '#785068', 0.7, 0, 0.1); }
/* gable towards us: walls, roof with an edge of 1 px, windows */
function house(x0, w, yb, hw, hr, col, roof, wins) { var x, y, c = x0 + (w - 1) / 2, j, i;
  for (y = yb - hw; y <= yb; y++) for (x = x0; x < x0 + w; x++) tp(x, y, col, x < c ? 0.78 : 0.82, x >= x0 + w - 2 ? 0.34 : 0.14, x < x0 + 2 ? 0.55 : 0.12);
  for (j = 0; j <= hr; j++) { y = yb - hw - 1 - hr + j + 1; var hf = (w / 2 + 1) * (j + 0.6) / (hr + 0.6); for (x = Math.round(c + 0.5 - hf); x < Math.round(c + 0.5 + hf); x++) { var ed = Math.min(x - Math.round(c + 0.5 - hf), Math.round(c + 0.5 + hf) - 1 - x); if (ed < 3 || j < 3) tp(x, y, roof, 0.8, x > c ? 0.45 : 0.05, x < c ? 0.6 : 0.04, ed < 1 ? 0.1 : 0.45 + 0.35 * hsh(x + y * 3)); else tp(x, y, col, 0.72, 0.1, 0.1); } }
  for (x = x0; x < x0 + w; x++) { i = yb * W + x; if (TN.on[i]) { TN.a[i] *= 0.86; } }
  wins.forEach(function (q) { for (var a = 0; a < q[2]; a++) for (var b = 0; b < q[3]; b++) { tp(q[0] + a, q[1] + b, '#4c5888', 0.8, 0.25, 0.2); EM.push([(q[1] + b) * W + q[0] + a, q[4], 1 - 0.12 * b]); } }); }
function chimney(x, y, h) { for (var j = 0; j < h; j++) { tp(x, y - j, '#c87070', 0.8, 0.1, 0.4, j === h - 1 ? 0.2 : 2); tp(x + 1, y - j, '#c87070', 0.75, 0.4, 0.05, j === h - 1 ? 0.2 : 2); } CHIM.push([x + 0.5, y - h]); }
(function () { var x, y, t, r, e, s, j;
  /* mountains */
  for (x = 46; x < 118; x++) { t = Math.round(toyPeak(x)); for (y = t; y < 40; y++) { var pk = x > 86 ? [97, 14] : x < 73 ? [64, 23] : [80, 27]; r = pk[0] + (y - pk[1]) * (pk[0] > 90 ? -0.12 : 0.15) + 1.5 * Math.sin(y * 0.8 + pk[0]); e = x < r; s = nz(x * 6 + (e ? y * 5 : -y * 5), y * 1.1 + 9);
      tp(x, y, '#8c94cc', e ? 0.74 : 0.82, e ? 0.02 : 0.42, e ? 0.5 : 0.02, s > 0.62 && y > t + 2 && y < 34 ? 0.92 : 0.02 + 0.3 * s); } }
  /* the wood at the foot of the mountains */
  for (j = 0; j < 17; j++) { x = 50 + j * 3.9 + 1.5 * hsh(j * 3); if (Math.abs(x - 82) < 4) continue; firT(Math.round(x), Math.round(tGround(x)) + 2, 5 + Math.round(2 * hsh(j * 5)), '#3c8c94', '#4c9c9c'); }
  /* snow field */
  for (x = 46; x < 118; x++) for (y = Math.round(tGround(x)); y < YB; y++) { s = 0.82 + 0.05 * Math.sin(x * 0.21 + y * 0.5) - (y > 47 ? 0.05 : 0); tp(x, y, '#a8b0d8', s, 0.1, 0.1 + (y - tGround(x) < 1 ? 0.3 : 0), 0.01 + 0.3 * nz(x * 5, y * 8)); }
  /* cable: mast below, hut on the peak */
  for (y = 13; y < 17; y++) for (x = 95; x < 100; x++) if (y > 13 || (x > 95 && x < 99)) tp(x, y, y < 15 ? '#c05868' : '#f0d8b0', 0.85, 0.3, 0.3, y === 13 ? 0.1 : 2); EM.push([15 * W + 97, 0.75, 1]);
  /* houses behind */
  house(69, 8, 43, 8, 4, '#f0b444', '#b05070', [[71, 34, 1, 2, 0.35], [74, 34, 1, 2, 0.5], [71, 38, 1, 2, 0.15], [74, 38, 1, 2, 0.6]]); chimney(75, 31, 3);
  house(105, 7, 42, 6, 4, '#ec80a4', '#8c4c80', [[107, 36, 2, 2, 0.45]]);
  /* church: nave, then tower with spire, bell and clock */
  for (y = 30; y < 44; y++) for (x = 86; x < 98; x++) { if (y < 36) { if (x > 86 + 9 + (y - 30) * 0.4) continue; tp(x, y, '#5c78b8', 0.82, 0.4, 0.06, 0.08 + 0.4 * nz(x * 9, y * 9)); } else if (x < 97) tp(x, y, '#ffd8b0', y === 36 ? 0.62 : 0.78, 0.2, 0.06); }
  [89, 91, 93].forEach(function (x, i) { for (y = 38; y < 42; y++) { tp(x, y, '#5c5c94', 0.8, 0.2, 0.1); EM.push([y * W + x, 0.25 + i * 0.1, 1]); } }); 
  for (y = 20; y < 44; y++) for (x = 79; x < 86; x++) { e = x < 82; tp(x, y, '#ffdcb8', e ? 0.68 : x > 84 ? 0.86 : 0.8, e ? 0.02 : 0.24, x < 80 ? 0.7 : e ? 0.4 : 0.04); } for (x = 78; x < 87; x++) { tp(x, 20, '#ffe0b0', 0.8, 0.3, 0.3, 0.3); tp(x, 25, '#d8a890', 0.8, 0.3, 0.3, 0.35); }
  for (j = 0; j < 14; j++) { y = 6 + j; var hw = 0.4 + j * j * 0.013 + j * 0.13; for (x = Math.round(82 - hw); x <= Math.round(82 + hw); x++) tp(x, y, x < 82 ? '#289890' : '#38b0a0', x < 82 ? 0.72 : 0.9, x > 82 ? 0.35 : 0.1, x < 82 ? 0.6 : 0.03, x === Math.round(82 - hw) || j > 11 ? 0.3 + 0.3 * hsh(x + y) : 0.95); }
  tp(82, 5, '#ffd860', 1, 0.4, 0.4); for (y = 21; y < 25; y++) for (x = 81; x < 84; x++) if (y > 21 || x === 82) tp(x, y, '#54508c', 0.75, 0, 0);
  for (y = 40; y < 44; y++) for (x = 81; x < 84; x++) if (y > 40 || x === 82) tp(x, y, '#a84c58', 0.8, 0.2, 0.2);
  /* houses in front */
  house(59, 10, 44, 6, 5, '#e8503c', '#9c4470', [[61, 40, 2, 2, 0.2], [65, 40, 2, 2, 0.55], [63, 36, 2, 2, 0.4]]); chimney(66, 35, 4);
  house(97, 9, 44, 6, 5, '#4090d8', '#7c4c90', [[99, 40, 2, 2, 0.3], [103, 40, 1, 2, 0.65], [101, 36, 1, 2, 0.5]]); chimney(103, 35, 4);
  /* tunnel mouths in the rock at both ends of the line */
  for (y = 38; y < 47; y++) for (x = 50; x < 115; x++) { var L9 = x < 60, q = L9 ? (59.5 - x) / 9 : (x - 104.5) / 9; if (q < 0) continue; if (y < 44.5 - 5.5 * Math.sqrt(Math.min(1, q * 2.2))) continue; e = L9 ? x > 54 && x < 58 : x > 106 && x < 110; if (e && y > 41) tp(x, y, '#343864', 0.6, 0, 0); else tp(x, y, '#9098c4', 0.76, L9 ? 0.05 : 0.2, L9 ? 0.3 : 0.05, y < 42 ? 0.1 + 0.4 * hsh(x + y * 5) : 0.95); }
  /* rails */
  for (x = 54; x < 111; x++) tp(x, 46, x % 3 ? '#9c90b4' : '#7c6c94', 0.8, 0.2, 0.2, 0.97);
  /* pond */
  for (y = 47; y < YB; y++) for (x = 62; x < 102; x++) { t = Math.pow((x - 81) / 17, 2) + Math.pow((y - 49.4) / 2.3, 2); if (t < 1) { tp(x, y, '#58b0e8', 0.86, 0.15, 0.15, 2); if (inG(x, y)) TN.on[y * W + x] = 2; } }
  /* street lamps on posts */
  LAMP.forEach(function (q) { x = Math.floor(q[0]); for (y = q[1] + 1; y < 45; y++) tp(x, y, '#50588c', 0.8, 0.2, 0.3); });
  firT(56, 47, 14, '#207c78', '#2c9484'); firT(109, 47, 13, '#207c78', '#2c9484');
  /* lamplight on things */
  for (y = 24; y < YB; y++) for (x = 46; x < 118; x++) { s = 0; LAMP.forEach(function (q) { var d = 1 - Math.sqrt(Math.pow(x - q[0], 2) + Math.pow((y - q[1] - 2) * 1.1, 2)) / 12; if (d > 0) s += d * d; }); TN.w[y * W + x] = Math.min(1, s * 0.85 + 0.1 * smooth01(y, 30, 46)); }
  TN.done(); })();
/* gentle light that rises from the lamp in the base */
var UPL = new Float32Array(NP); (function () { for (var y = 0; y < YB; y++) for (var x = 40; x < 122; x++) { var d = Math.sqrt(Math.pow((x - CX) / 1.15, 2) + Math.pow(y - 52, 2)); UPL[y * W + x] = Math.pow(clamp(1 - d / 48, 0, 1), 1.35); } })();

/* ---- frost and breath on the glass ---- */
var FRO = new Float32Array(NP).fill(9), BRE = new Float32Array(NP);
(function () { var i, x, y, a, p; /* frost: a plain white ring on the outer 5 px of the glass, nothing further in */
  for (i = 0; i < GP.length; i++) { p = GP[i]; x = p % W; y = p / W | 0; a = (1 - RR[p]) * R; if (a < 5) FRO[p] = a / 6.4 + 0.16 * (nz(x * 3, y * 3) - 0.5); BRE[p] = clamp(0.5 + 0.5 * smooth01(RR[p], 0.2, 0.9) + 0.35 * (nz(x * 3, y * 4) - 0.5) - 0.42 * Math.exp(-Math.pow((x - 80) / 15, 2) - Math.pow((y - 34) / 12, 2)), 0, 1); } })();

/* ---- the base: turned and carved cherrywood ---- */
var BS = new Layer(), BHW = [19.6, 21, 22.6, 22.6, 23.4, 24, 24.4, 25, 26.4, 28.4, 29.4, 29];
(function () { for (var j = 0; j < BHW.length; j++) { var y = YB + j, hw = BHW[j]; for (var x = Math.round(CX - hw); x < Math.round(CX + hw); x++) { var u = (x + 0.5 - CX) / hw, g = j === 1 || j === 9, a = 0.62 + 0.3 * Math.sqrt(1 - u * u) - (j === 2 || j === 11 ? 0.2 : 0) + (j === 10 ? 0.06 : 0), c = g ? '#ffd070' : j === 0 ? '#c07858' : j === 2 ? '#a83848' : '#d8543c';
    if (j > 2 && j < 9) { var m = ((x - 82) % 8 + 8) % 8, h = Math.abs(m - 4); if (j - 3 >= h * 1.5 && h < 3.4 && j < 8) { c = h === 0 && j > 6 ? '#ffd890' : '#f88c58'; a += 0.05; } else if (j === 8) c = '#b84040'; }
    BS.put(x, y, c, a, 0.36 * smooth01(u, -0.2, 0.9), 0.62 * smooth01(-u, 0.1, 0.95), 2); } } BS.done(); })();

/* ---- clouds as masses: overlapping bodies melted into one height field, lit from the right (day) or left (evening), in four flat tones ---- */
function mkCloud(w, h, bl, base, sd, kn) { var A = new Uint8Array(w * h), B = new Uint8Array(w * h), F = new Float32Array(w * h), x, y, i, q, v, u;
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { v = 0; var wx = x + (nz(x * 9 + sd, y * 7) - 0.5) * kn * 2.2 + (hsh(Math.floor(x / 2) * 3 + Math.floor(y / 2) * 7 + sd) - 0.5) * kn * 0.5, wy = y + (nz(x * 8 + 50, y * 9 + sd) - 0.5) * kn * 2.2; for (i = 0; i < bl.length; i++) { q = bl[i]; u = 1 - Math.pow((wx - q[0]) / q[2], 2) - Math.pow((wy - q[1]) / q[3], 2); if (u > 0) v = Math.max(v, Math.sqrt(u) * Math.min(q[2], q[3]) * (q[4] || 1)); } if (y >= base) v = 0; F[y * w + x] = v; }
  function f(x, y) { return x < 0 || y < 0 || x >= w || y >= h ? 0 : F[y * w + x]; }
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { if (!F[y * w + x]) continue; var gx = 0, gy = 0; for (i = 1; i < 4; i++) { gx += f(x + i, y) - f(x - i, y); gy += f(x, y + i) - f(x, y - i); } gx /= 12; gy /= 12; var up = 0.5 + 0.42 * gy, hi = 1 - y / base; [A, B].forEach(function (T, k) { var s = k ? gx : -gx, t = up * 0.55 + 0.4 * s + hi * 0.5 + 0.08; T[y * w + x] = t > 0.78 ? 4 : t > 0.56 ? 3 : t > 0.36 ? 2 : 1; }); }
  /* clean single stray pixels */
  [A, B].forEach(function (T) { for (var n = 0; n < 2; n++) for (y = 1; y < h - 1; y++) for (x = 1; x < w - 1; x++) { var p = y * w + x, a = T[p - 1], b = T[p + 1], c = T[p - w], d = T[p + w]; if (T[p] !== a && T[p] !== b && (a === b || c === d) && T[p] !== c) { a = a === b ? a : c; if (T[p] && a) T[p] = a; } } });
  return { w: w, h: h, A: A, B: B }; }
var CUM3 = mkCloud(44, 17, [[30, 9, 11, 8], [18, 11, 10, 6], [38, 12.5, 6, 4], [8, 13, 7, 3]], 15, 31, 1.6), CUM = mkCloud(50, 20, [[13, 14, 12, 7], [24, 9, 11, 9], [35, 13, 11, 7], [43, 15.5, 7, 4], [6, 16, 6, 3]], 18, 5, 1.6), CUM2 = mkCloud(26, 10, [[8, 7, 7, 4], [15, 5, 7, 5], [21, 7, 5, 3]], 9, 17, 1.2);
function drawCloud(M, x0, y0, k, pal, y1) { x0 = Math.round(x0); y0 = Math.round(y0); var A = M.A, B = M.B, w = M.w, x, y, a, b, i, F = fb; for (y = 0; y < M.h; y++) { if (y + y0 < 0 || y + y0 >= y1) continue; for (x = 0; x < w; x++) { a = A[y * w + x]; if (!a || x + x0 < 0 || x + x0 >= W) continue; b = B[y * w + x]; i = ((y + y0) * W + x + x0) * 3; a = a * 3 - 3; b = b * 3 - 3; F[i] = pal[a] + (pal[b] - pal[a]) * k; F[i + 1] = pal[a + 1] + (pal[b + 1] - pal[a + 1]) * k; F[i + 2] = pal[a + 2] + (pal[b + 2] - pal[a + 2]) * k; } } }

/* ---- fast painters ---- */
var SNAP = new Uint8Array(NP * 3), SW = new Float32Array(3);
/* a layer in its light: am light all round, ke key light, kd its share from the right, kl from the left, wa lamplight, up light from below, sc snow, hz haze */
function lay(L, am, ke, kd, kl, wa, up, sc, hc9, hk) {
  var F = fb, G = L.list, n, p, i, a, k, s, r, g, b, w, A0 = +am[0] / 255, A1 = +am[1] / 255, A2 = +am[2] / 255, K0 = +ke[0] / 255, K1 = +ke[1] / 255, K2 = +ke[2] / 255, H0 = +hc9[0], H1 = +hc9[1], H2 = +hc9[2];
  for (n = 0; n < G.length; n++) { p = G[n]; i = p * 3; a = L.a[p] * 1.08; k = L.d[p] * kd + L.l[p] * kl; r = L.r[p]; g = L.g[p]; b = L.b[p]; s = (sc - L.s[p]) * 5; if (s > 0) { if (s > 1) s = 1; r += (250 - r) * s; g += (252 - g) * s; b += (255 - b) * s; a += 0.08 * s; } w = L.w[p] * wa + UPL[p] * up;
    r *= A0 * a + K0 * k + w; g *= A1 * a + K1 * k + w * 0.72; b *= A2 * a + K2 * k + w * 0.4; s = L.h[p] * hk; if (s > 0) { if (s > 1) s = 1; r += (H0 - r) * s; g += (H1 - g) * s; b += (H2 - b) * s; }
    F[i] = r > 255 ? 255 : r; F[i + 1] = g > 255 ? 255 : g; F[i + 2] = b > 255 ? 255 : b; } }
function lens(tr, tg, tb, k) { var F = fb, S = SNAP, n, p, i, j, a, r, g, b, m; for (n = 0; n < GP.length; n++) { p = GP[n]; i = p * 3; j = LENS[p] * 3; a = GA[p]; r = RR[p]; m = r > 0.7 ? k + (r - 0.7) * 1.1 : k; if (j > 14592) m += 0.12; r = (S[j] * 2 + S[j + 3] + S[j - 384]) / 4; g = (S[j + 1] * 2 + S[j + 4] + S[j - 383]) / 4; b = (S[j + 2] * 2 + S[j + 5] + S[j - 382]) / 4; F[i] += (r + (tr - r) * m - F[i]) * a; F[i + 1] += (g + (tg - g) * m - F[i + 1]) * a; F[i + 2] += (b + (tb - b) * m - F[i + 2]) * a; } }
/* streaked cloud cover in three flat tones */
function deck(L9, t, c0, c1, th, wk9) { var F = fb, x, y, v, i, q; if (L9 < 0.01) return; for (y = 0; y < HZ; y++) { q = (th + 0.24 * (y / HZ) + (1 - L9) * 0.32); for (x = 0; x < W; x++) { v = nz(x * 0.8 + t * wk9 + y * 0.5, y * 1.25 + 3); if (v < q) continue; i = (y * W + x) * 3; v = v - q; var c = v > 0.14 ? c1 : c0, a = v > 0.14 ? 0.85 : 0.55; F[i] += (c[0] - F[i]) * a; F[i + 1] += (c[1] - F[i + 1]) * a; F[i + 2] += (c[2] - F[i + 2]) * a; } } }
function deck2(L9, t, c0, c1, c2) { var F = fb, x, y, v, i, e, c, a; if (L9 < 0.01) return; for (x = 0; x < W; x++) { e = (32 - 6 * smooth01(x, 6, 30) + 4 * smooth01(x, 90, 128) + 4 * (nz(x * 2.4 + t * 1.5, 11) - 0.5) + 5 * (nz(x * 7 + t * 2, 30) - 0.5)) * L9 - 6 * (1 - L9); for (y = 0; y < e && y < HZ; y++) { v = nz(x * 0.6 + t * 1.5 - y * 1.1, y * 0.8 + 20) * 0.7 + 0.3 * (y / e) + 0.02; c = v > 0.62 ? c2 : v > 0.47 ? c1 : c0; i = (y * W + x) * 3; F[i] = c[0]; F[i + 1] = c[1]; F[i + 2] = c[2]; } } }
function fogBand(k, t, c) { var F = fb, x, y, i, a; for (y = 0; y < 52; y++) { a = k * (y < HZ ? 0.35 + 0.6 * smooth01(y, 4, 38) : 0.95 - 0.45 * smooth01(y, 41, 52)); for (x = 0; x < W; x++) { i = (y * W + x) * 3; var q = a * (0.82 + 0.36 * nz(x * 1.3 - t * 1.6, y * 2.4)); if (q > 1) q = 1; F[i] += (c[0] - F[i]) * q; F[i + 1] += (c[1] - F[i + 1]) * q; F[i + 2] += (c[2] - F[i + 2]) * q; } } }
/* water running down the pane: what is behind wavers */
function sheets(k, t, c) { var F = fb, S = SNAP, x, y, i, j, v; S.set(F); for (y = 0; y < 52; y++) for (x = 0; x < W; x++) { v = nz(x * 5.2, y * 0.5 - t * 13); var o = Math.round((v - 0.5) * 11 * k), xx = x + o; if (xx < 0) xx = 0; if (xx > 127) xx = 127; i = (y * W + x) * 3; j = (y * W + xx) * 3; v = v > 0.63 ? 0.55 * k : v > 0.55 ? 0.24 * k : v < 0.34 ? -0.12 * k : 0; F[i] = S[j] + (c[0] - S[j]) * v; F[i + 1] = S[j + 1] + (c[1] - S[j + 1]) * v; F[i + 2] = S[j + 2] + (c[2] - S[j + 2]) * v; } }
function lake(L9, t, c0, c1, gl, hk, wv, hi) { var F = fb, x, y, i, u, v, a, m; for (y = HZ; y < 52; y++) { u = (y - HZ) / 11; for (x = 0; x < W; x++) { i = (y * W + x) * 3; v = nz(x * (3.4 - 1.8 * u) + t * (3 + 5 * wv), y * 11 + t * 0.5); a = v > 0.68 ? 0.5 : v < 0.33 ? -0.3 : 0; m = x < 26 && y < 46 ? 0.2 * (1 - (y - HZ) / 5) : 0;
  var r = c0[0] + (c1[0] - c0[0]) * u, g = c0[1] + (c1[1] - c0[1]) * u, b = c0[2] + (c1[2] - c0[2]) * u; if (a > 0) { a *= gl; r += (L9[0] - r) * a; g += (L9[1] - g) * a; b += (L9[2] - b) * a; } else { a = 1 + a * 0.3 - m; r *= a; g *= a; b *= a; } F[i] = r; F[i + 1] = g; F[i + 2] = b; } } }
/* breath, frost and the bent rim of the glass */
function glassOn(cd, cc, fr, fc, rc, rk, ra, hl, t, clr) { var F = fb, n, p, i, a, r, q, d; for (n = 0; n < GP.length; n++) { p = GP[n]; i = p * 3; r = RR[p]; a = 0; if (cd > 0.01) { a = BRE[p] * cd * 1.05 + (cd - 1) * 0.35 - clr[p % W * 64 + (p / W | 0)]; if (a > 0.86) a = 0.86; if (a > 0) { F[i] += (cc[0] - F[i]) * a; F[i + 1] += (cc[1] - F[i + 1]) * a; F[i + 2] += (cc[2] - F[i + 2]) * a; } }
  if (fr > 0.01) { a = (fr * 1.02 - FRO[p]) * 6; if (a > 0) { if (a > 0.86) a = 0.86; F[i] += (fc[0] - F[i]) * a; F[i + 1] += (fc[1] - F[i + 1]) * a; F[i + 2] += (fc[2] - F[i + 2]) * a; } }
  if (r > 0.84) { d = Math.cos(AN[p] - ra); a = r > 0.95 ? 0.34 + 0.5 * (d > 0 ? d : 0) * rk : r > 0.91 ? -0.16 : (r - 0.84) * 1.6 * (0.4 + (d > 0 ? d : 0) * rk); if (a > 0) { a *= GA[p]; F[i] += (rc[0] - F[i]) * a; F[i + 1] += (rc[1] - F[i + 1]) * a; F[i + 2] += (rc[2] - F[i + 2]) * a; } else { F[i] *= 1 + a; F[i + 1] *= 1 + a; F[i + 2] *= 1 + a; } }
  /* the window again, small and bent, as a shine that slides along the glass */
  if (r > 0.7 && r < 0.88) { d = AN[p] - hl; a = Math.abs(d) < 0.34 && Math.abs(d) > 0.045 ? 1 : 0; if (a && Math.abs(r - 0.79) > 0.012) { a = 0.3; F[i] += (255 - F[i]) * a; F[i + 1] += (255 - F[i + 1]) * a; F[i + 2] += (255 - F[i + 2]) * a; } } } }
/* light added to a flat ellipse on the sill */
function spill(cx, cy, rx, ry, c, a, y0) { if (a < 0.01) return; c = C(c); var F = fb, x, y, d, i, v; for (y = Math.max(y0, Math.floor(cy - ry)); y < 63 && y <= cy + ry; y++) for (x = Math.max(0, Math.floor(cx - rx)); x < W && x <= cx + rx; x++) { d = 1 - Math.pow((x - cx) / rx, 2) - Math.pow((y - cy) / ry, 2); if (d <= 0) continue; d = Math.min(1, d * 1.6) * a; i = (y * W + x) * 3; v = F[i] + c[0] * d; F[i] = v > 255 ? 255 : v; v = F[i + 1] + c[1] * d; F[i + 1] = v > 255 ? 255 : v; v = F[i + 2] + c[2] * d; F[i + 2] = v > 255 ? 255 : v; } }
function shade(cx, cy, rx, ry, a) { if (a < 0.01) return; var F = fb, x, y, d, i; for (y = Math.max(SILL, Math.floor(cy - ry)); y < 63 && y <= cy + ry; y++) for (x = Math.max(0, Math.floor(cx - rx)); x < W && x <= cx + rx; x++) { d = 1 - Math.pow((x - cx) / rx, 2) - Math.pow((y - cy) / ry, 2); if (d <= 0) continue; d = 1 - Math.min(1, d * 2.2) * a; i = (y * W + x) * 3; F[i] *= d; F[i + 1] *= d; F[i + 2] *= d * 0.98 + 0.02; } }
var LOCO = ['ggg..k.', 'rwr..k.', 'rrrtttt', 'rrrttty', 'k.kk.kk'], WAG = ['ggggggg', 'cwcwcwc', 'ccccccc', '.k...k.'];
var CLR = new Float32Array(W * 64);

W3.add({ id: 'snowglobe', name: 'Snow Globe', how: 'A huge snow globe on a window sill above a mountain lake. Inside, a toy alpine town is alive: a train runs through its tunnels, a gondola climbs to the peak, the church clock is lit. The real weather stands in the window and upside down in the glass, and the snow inside answers to it.',
  ev: [ { id: 'star', mean: 420, dur: 3, night: true, ok: function (q) { return q.night && !q.rain && !q.snow; } } ],
  draw: function (c, o) {
    var k = wk(c, o), t = k.t, dt = k.dt, S = c.st.sglobe, i, j, x, y, q, p, a, e, n;
    var now = PG.indexOf(o.page); if (now < 0) now = o.wx === 'storm' ? 11 : o.wx === 'snow' ? 9 : o.wx === 'rain' ? 5 : o.wind >= 20 ? 2 : o.wx === 'cloudy' ? 3 : 0;
    var ph = o.tod === 'dusk' ? 1 : o.tod === 'night' ? 2 : 0;
    if (!S) { S = c.st.sglobe = { w0: new Float64Array(12), w: new Float64Array(12), ev: ph, nw: now, ch: 99, L: {}, g: 1e-9, wet: 1e-9, rb: -1, sd: 1, fz: 3 + 1e-9, key: 1e-9, kt: 9 + 1e-9, sw: LV.ai[now] + 1e-9, cov: 1 - LV.ai[now] * 0.7, tx: 60 + 1e-9, gd: 0.3 + 1e-9, gv: 1, gw: 1e-9, bell: 1e-9, bt: 5 + 1e-9, fk: [], lp: (ph ? 1 : LV.lp[now]) + 1e-9, pan: 1e-9, rn: 1e-9, bz: 1e-9, th: 99 };
      S.w0[now] = S.w[now] = 1; LK.forEach(function (q) { S.L[q] = LV[q][now] + 1e-9; }); for (i = 0; i < 130; i++) S.fk.push({ a: hsh(i * 3.7) * 6.283, r: 0.15 + 0.8 * Math.sqrt(hsh(i * 5.3 + 1)), y: hsh(i * 7.9) * 44, v: 3 + 2.6 * hsh(i * 2.1), on: i < LV.ai[now] * 130 ? 1 : 0, b: i % 3 === 0 ? 1 : 0 }); }
    if (now !== S.nw) { if (S.wet > 6 && now < 2) S.rb = 0; S.nw = now; S.ch = 0; }
    S.ch += dt; S.wet = now > 4 && now < 9 ? Math.min(20, S.wet + dt) : S.ch < 1 ? S.wet : 0;
    q = 1 - Math.exp(-dt * 0.45); var act = [], sum = 0; for (i = 0; i < 12; i++) { S.w0[i] += ((i === now ? 1 : 0) - S.w0[i]) * q; S.w[i] += (S.w0[i] - S.w[i]) * q; if (S.w[i] > 0.004) { act.push(i); sum += S.w[i]; } }
    S.ev = S.ev < ph ? Math.min(ph, S.ev + dt / 10) : Math.max(ph, S.ev - dt / (S.ev > 1 ? 7 : 8));
    var nd = smooth01(S.ev, 0, 1), nF = smooth01(S.ev, 1, 2), T0 = 1 - nd, T1 = nd * (1 - nF), T2 = nF, L = S.L, w = S.w;
    for (i = 0; i < LK.length; i++) { q = LK[i]; var tg = LV[q][now], ti = LT[q]; if (S.ch > (tg > L[q] ? ti[0] : 0.4)) L[q] = tg > L[q] ? Math.min(tg, L[q] + dt / ti[1]) : Math.max(tg, L[q] - dt / ti[2]); }
    var pal = []; for (n = 0; n < NC; n++) { var r9 = 1e-7, g9 = 1e-7, b9 = 1e-7; for (j = 0; j < act.length; j++) { a = w[act[j]] / sum; e = TB[n][act[j]]; r9 += a * (e[0][0] * T0 + e[1][0] * T1 + e[2][0] * T2); g9 += a * (e[0][1] * T0 + e[1][1] * T1 + e[2][1] * T2); b9 += a * (e[0][2] * T0 + e[1][2] * T1 + e[2][2] * T2); } pal.push([r9, g9, b9]); }
    function Q1(tb) { var r = 1e-9, m; for (m = 0; m < act.length; m++) { var f = tb[act[m]]; r += w[act[m]] / sum * (f[0] * T0 + f[1] * T1 + f[2] * T2); } return r; }
    function T3(d, u, n) { d = C(d); u = C(u); n = C(n); return [d[0] * T0 + u[0] * T1 + n[0] * T2, d[1] * T0 + u[1] * T1 + n[1] * T2, d[2] * T0 + u[2] * T1 + n[2] * T2]; }
    function lit(col, a, kk) { col = C(col); return [Math.min(255, col[0] * (pal[7][0] * a + pal[8][0] * kk) / 255), Math.min(255, col[1] * (pal[7][1] * a + pal[8][1] * kk) / 255), Math.min(255, col[2] * (pal[7][2] * a + pal[8][2] * kk) / 255)]; }
    var amb = pal[7], key = pal[8], ks = Q1(KST), orb = Q1(ORB);
    /* rainbow after rain; while it stands no sunbeam enters from this side */
    var rbA = 0; if (S.rb >= 0) { S.rb += dt; if (now > 1 || ph) S.rb = Math.max(S.rb, S.rb < 14 ? 92 + 10 * (1 - smooth01(S.rb, 8, 14)) : 92); rbA = smooth01(S.rb, 8, 14) * (1 - smooth01(S.rb, 92, 102)); if (S.rb > 102) S.rb = -1; } S.sd = clamp(S.sd + (S.rb >= 0 ? -dt / 4 : dt / 8), 0, 1);
    /* fair-weather clouds pass before the sun: the room dims, the town's lamps answer */
    S.g += dt * (0.7 + 1.6 * L.wn); var csh = L.cu * smooth01(Math.sin(t * 0.33 + 0.6), -0.1, 0.55); ks *= 1 - 0.72 * csh * (1 - 0.5 * nd); if (csh > 0.01) { a = 1 - 0.2 * csh; amb = pal[7] = [amb[0] * a, amb[1] * a, amb[2] * (a + 0.05 * csh)]; }
    function gst(o9) { var v = Math.sin(S.g * 0.9 - o9) * 0.6 + Math.sin(S.g * 0.57 - o9 * 0.7 + 1) * 0.4; return 0.45 + 0.55 * v; }
    /* far lightning: a soft swell every 7 s, thunder follows 2.4 s later and shakes the globe */
    var fl = 0; S.fz += dt; if (now > 10 && S.ch > 6 && S.fz > 13) S.fz = 0; var sf = S.sfr || (S.sfr = STORMF.make({ id: 'snowglobe', x0: 0, x1: 64, y1: 39, top: 2, base: 22, ground: 34, free: [2, 44], light: -1, from: -1, size: 'small', designs: 'A' })); STORMF.step(sf, w[10], t); if (sf.flash > 0.3 && !S.sfh && S.fz > 5) S.fz = 0; S.sfh = sf.flash > 0.3; fl = S.fz < 0.35 ? smooth01(S.fz, 0, 0.35) : Math.exp(-(S.fz - 0.35) * 1.3); if (fl < 0.01) fl = 0; fl *= clamp(w[11] * 0.7, 0, 1); fl = Math.max(fl, sf.flash); var thu = clamp(w[10] * 1.2, 0, 1) * smooth01(S.fz, 2.2, 2.9) * (1 - smooth01(S.fz, 4, 6));
    /* the key: the spring unwinds in turns; each time the snow whirls up */
    S.kt -= dt; if (S.kt < 0) S.kt = [30, 28, 26, 24, 30, 28, 26, 26, 28, 17, 30, 20][now]; var KL = [30, 28, 26, 24, 30, 28, 26, 26, 28, 17, 30, 20][now], ku = KL - S.kt, kp = smooth01(ku, 0, 1.2) * (1 - smooth01(ku, 5, 7)); S.key += dt * (0.25 * L.ai + 1.7 * kp);
    var pulse = smooth01(ku, 1, 3) * (1 - smooth01(ku, 7, 13)) * [0.75, 0.7, 0.6, 0.45, 0.5, 0.5, 0.4, 0.5, 0.5, 1, 0.3, 1][now], ai = Math.max(L.ai, pulse, thu * 0.75); S.sw += (Math.max(L.ai * 0.7, pulse, thu * 0.6) - S.sw) * (1 - Math.exp(-dt * 0.8)); S.cov += ((1.04 - (0.72 - 0.6 * w[9]) * ai) - S.cov) * (1 - Math.exp(-dt * 0.22));
    var lpT = ph ? 1 : Math.max(LV.lp[now], csh > 0.5 ? 0.85 : 0); if (ph || S.ch > 2) S.lp += clamp(lpT - S.lp, -dt / 4, dt / 3); var lamp = S.lp, dkl = 0.42 * T0 + 0.8 * T1 + T2;

    /* ==== outside ==== */
    for (y = 0; y < HZ; y++) { a = (Math.floor(y / 2) * 2 + 1) / HZ; span(0, W, y, a < 0.5 ? mix(pal[0], pal[1], a * 2) : mix(pal[1], pal[2], a * 2 - 1), 1); }
    a = nF * clamp(w[0] + w[1] * 0.6 + w[2] + w[7] * 0.4, 0, 1); if (a > 0.02) for (i = 0; i < 26; i++) px(hsh(i * 7.3) * 126, hsh(i * 3.1 + 1) * 28, '#e0e8ff', a * (0.45 + 0.4 * hsh(i) + 0.12 * Math.sin(t * 0.8 + i * 2)));
    deck(L.ov, t, mix(pal[1], pal[3], 0.55), mix(pal[1], pal[4], 0.7), 0.5, 1.2); if (L.ci > 0.02) deck(L.ci * 0.9, t, mix(pal[2], pal[3], 0.6), pal[3], 0.62, 5);
    /* sun and moon over the lake */
    var suy = lerp(-14, 36.5, nd) + 12 * nF, mny = 25 + 26 * (1 - nF);
    if (nd > 0.02 && nF < 0.98) { pool(33, 36, 26, pal[8], 0.4 * ks * T1); if (orb > 0.02) ell(33, suy, 4.6, 4.6, '#fff4c0', orb); }
    if (nF > 0.02 && orb > 0.02) { pool(34, mny, 15, '#7098f0', 0.4 * orb * nF); ell(34, mny, 4.4, 4.4, '#fffae8', orb); ell(32.8, mny - 1, 1.3, 1, '#dcdce0', orb); ell(35.6, mny + 1.4, 1, 0.8, '#dcdce0', orb); }
    e = evOf(c, 'star'); if (e) for (i = 0; i < 12; i++) { q = e.p * 1.3 - i * 0.025; if (q > 0 && q < 1) px(8 + q * 34, 19 + q * 9, '#ffffff', (1 - i / 12) * env(q, 0.1, 0.8)); }
    if (rbA > 0.01) ['#ff7080', '#ffb858', '#fff088', '#70dc90', '#60b4ff', '#a888f0'].forEach(function (q, i) { arc(56, 46, 40 - i, -PI, 0, q, rbA * 0.62, 1); });
    var ct = pal[3], cd = pal[4], CP; function cpal(f) { var a0 = mix(cd, ct, 0), a1 = mix(cd, ct, 0.36), a2 = mix(cd, ct, 0.7), a3 = ct; if (f > 0) { a0 = mix(a0, '#d8c0ff', f * 0.4); a1 = mix(a1, '#f0dcff', f * 0.7); a2 = mix(a2, '#fff0ff', f * 0.8); } return [].concat(a0, a1, a2, a3).map(Number); }
    if (L.cu > 0.01) { CP = cpal(0); a = (1 - smooth01(L.cu, 0, 1)); for (i = 0; i < 3; i++) { q = (t * 1.1 + 55 + i * 64) % 192 - 58; drawCloud(i === 1 ? CUM3 : CUM, q - a * (q + 56), [13, 17, 19][i] - a * 4, nd, CP, HZ); q = (t * 1.1 + 99 + i * 64) % 192 - 58; drawCloud(CUM2, q - a * (q + 56), [21, 12, 16][i] - a * 4, nd, CP, HZ); } }
    if (sf.on) STORMF.draw(sf, fb, 128, 64, [T0, T1, T2], [pal[0], pal[1], pal[2]], null, null);
    if (L.ms > 0.01) { deck2(L.ms, t, mix(pal[0], cd, 0.5), cd, mix(cd, ct, 0.3)); if (fl > 0.02) pool(16, 20, 24, '#c0c8f0', 0.4 * fl); }
    q = mix(pal[2], pal[1], 0.35); lay(OUT, amb, key, ks * T0, ks * (T1 + T2), 0, 0, L.sn * 1.05 + 0.08, q, 1 + L.fg * 0.4);
    lake(mix(pal[2], key, 0.4), t, pal[5], pal[6], 0.4 + 0.5 * ks * (1 - L.fg), 0, L.wv, L.hi);
    /* path of light on the water */
    a = orb * ks * (T1 + T2); if (a > 0.03) for (y = HZ; y < 52; y++) { q = 1.6 + (y - HZ) * 0.42; for (i = 0; i < 3; i++) { x = 33 + (nz(y * 41 + i * 77, t * 5 + y * 3) - 0.5) * q * 4; hl(Math.round(x - q * 0.6), y, Math.max(2, q), mix(key, '#fff8e0', 0.5), 0.55 * a); } }
    if (L.wv > 0.35) waves9(t, (L.wv - 0.35) / 0.65, mix(pal[3], '#ffffff', 0.35), mix(pal[6], pal[0], 0.4));
    if (L.dr > 0.2) for (i = 0; i < 14; i++) { a = (t * 0.9 + hsh(i * 3.3)) % 1; q = Math.floor(t * 0.9 + hsh(i * 3.3)); x = hsh(i * 7 + q * 3) * 46; y = 43 + hsh(i * 5 + q) * 8; hl(x - 1 - a * 1.5, y, 2 + a * 3, pal[3], 0.5 * (1 - a) * L.dr); }
    /* village windows across the lake */
    a = clamp((S.ev - 0.4) * 2, 0, 1); a = Math.max(a, (w[5] + w[6] + w[11]) * 0.6) * (1 - L.fg * 0.55); if (a > 0.02) for (i = 0; i < VIL.length; i++) { q = VIL[i]; e = clamp(a * 1.8 - q[2], 0, 1); if (e > 0) { px(q[0], q[1], '#ffd070', e); px(q[0], q[1] + 2 + (Math.sin(t + i) > 0.3 ? 1 : 0), '#ffc060', e * 0.4); } }
    /* a last train on the far shore, small and slow */
    if (T1 + T2 > 0.1) { x = (t * 2.6) % 150 - 10; for (i = 0; i < 4; i++) px(x - i * 2, 40, '#ffe098', 0.9 * (T1 + T2) * (1 - L.fg)); }
    /* jetty and boat */
    y = 48 - Math.round(0.4 * L.hi); q = lit('#c89880', 0.8, 0.2 * ks); hl(4, y, 15, q); hl(4, y + 1, 15, mix(q, pal[6], 0.6)); vl(7, y, 4, mix(q, pal[6], 0.5)); vl(17, y - 2, 3, q); vl(15, y + 1, 3, mix(q, pal[6], 0.5)); if (L.sn > 0.4) hl(4, y - 1, 13, lit('#ffffff', 0.95, 0.2), (L.sn - 0.4) * 1.6); if (L.hi > 0.5) hl(3, y, 16, pal[6], (L.hi - 0.5) * 1.4);
    a = Math.sin(S.g * 1.3) * (0.4 + L.wv * 1.3); x = 21 + Math.round(Math.sin(S.g * 0.4) * 0.8); y = 47 - Math.round(L.hi * 1.2 + (L.wv > 0.5 ? a * 0.6 : 0)); q = lit('#e85848', 0.85, 0.35 * ks); hl(x, y, 9, lit('#fff0dc', 0.9, 0.3 * ks)); hl(x, y + 1, 9, q); hl(x + 1, y + 2, 7, mix(q, '#401c40', 0.3)); hl(x + 1, y + 3, 7, pal[6], 0.6); if (L.sn > 0.5) hl(x, y - 1, 9, lit('#ffffff', 0.95, 0.2), (L.sn - 0.5) * 2);
    /* the fir */
    fir9(L.wn * gst(1.5) * 4 + 0.5 * Math.sin(t * 0.6), lit('#2c8478', 0.78, 0), lit('#3c9c84', 0.85, 0.2 * ks), L.sn, lit('#fcfcff', 0.92, 0.2 * ks), T1 + T2 > 0.5 ? 1 : 0, lit('#58a884', 0.8, 0.7 * ks));
    if (L.fg > 0.01) { fogBand(L.fg, t, mix(pal[2], pal[1], 0.2)); if (w[4] > 0.02) { q = 26 + 16 * Math.sin(t * 0.15 - 0.4) - 62 * (1 - smooth01(w[4], 0.1, 0.93)); a = 0.9; var fc = mix(pal[5], '#30406c', 0.42); rect(q - 9, 43, 17, 2, fc, 0.62 * a); rect(q - 8, 45, 15, 1, fc, 0.5 * a); rect(q - 6, 41, 11, 2, fc, 0.5 * a); rect(q - 1, 38, 3, 3, fc, 0.5 * a); for (i = 0; i < 4; i++) rect(q - 5 + i * 3, 41, 1, 1, '#ffe0a0', a); pool(q, 42, 11, '#ffb860', 0.2 * a); } }
    /* what falls outside */
    if (L.dr > 0.01 || L.sl > 0.01) rainOut(t, L.dr * 0.7 + L.sl * 0.5, L.wn, pal[3], w[6]);
    if (L.sf > 0.01) flakes(t, L.sf, L.wn, lit('#ffffff', 0.98, 0.25)); if (L.sl > 0.01) flakes(t * 2.4, L.sl * 0.5, 0.3, pal[3]);
    if (L.ha > 0.01) hailOut(t, L.ha); if (L.le > 0.01) leaves(t, L.le, S.g, lit);
    if (L.sh > 0.01) sheets(L.sh, t, pal[3]);

    /* ==== window frame, drops on the pane, snow in its corners ==== */
    paneWater(S, t, dt, L, pal, now, ks);
    var fr1 = lit('#fffaf4', 0.86, 0.22 * ks * T0), fr2 = lit('#e8e4f0', 0.68, 0.04), frE = lit('#fff4e8', 0.8, 0.7 * ks * (T1 + T2) + 0.2 * T0); if (fl > 0.02) frE = mix(frE, '#ffffff', fl * 0.6);
    x = 45 - Math.round(4 * L.op + (L.wn > 0.4 ? 1.4 * gst(0.5) : 0)); rect(44, 0, 5, 52, fr2); rect(45, 0, 3, 52, fr1); vl(44, 0, 52, frE); rect(x - 2, 0, 3, 52, fr1); vl(x - 2, 0, 52, frE); vl(x, 0, 52, fr2); px(x - 1, 34, '#e8b850'); vl(x - 1, 35, 3, lit('#f0c060', 0.9, 0.3));
    rect(125, 0, 3, 52, fr1); vl(125, 0, 52, fr2);
    /* outer ledge */
    if (L.sn > 0.3 || L.sl > 0.2) ledge(L.sn, L.sl, lit('#fcfcff', 0.96, 0.24 * ks), lit('#d0dcf8', 0.8, 0.05), t);
    rect(0, 51, W, 2, fr1); hl(0, 52, W, fr2); hl(0, 51, W, mix(fr1, frE, 0.5));

    /* ==== sill ==== */
    var si = pal[9]; if (csh > 0.01) si = scl9(si, 1 - 0.14 * csh); rect(0, SILL, W, 10, si); hl(0, SILL, W, mix(si, '#402848', 0.22)); hl(0, 57, 62, mix(si, '#ffffff', 0.06)); hl(30, 60, W, mix(si, '#402040', 0.05)); hl(0, 63, W, mix(si, '#401c40', 0.32));
    a = ks * T0 * S.sd * (1 - 0.0 * csh) * clamp(w[0] + w[1] + w[2] + w[7] * 0.8 + w[10] * 0.3, 0, 1); shade(76, 61, 44, 3.6, 0.22 + 0.1 * nd); if (a > 0.01) { shade(30, 59, 28, 4.6, 0.22 * a); }
    if (ks * T1 > 0.05) { a = ks * T1; shade(112, 58.5, 26, 4.6, 0.34 * a); spill(24, 56, 34, 4, key, 0.24 * a * (0.3 + 0.7 * orb), SILL); }
    if (ks * T2 > 0.05) spill(22, 56, 30, 4, '#5070c0', 0.3 * ks * T2 * (0.3 + 0.7 * orb), SILL);
    caustic(t, ks * T0 * S.sd * clamp(w[0] + w[1] + w[2] * 0.9 + w[7] * 0.8, 0, 1), 1);
    if (lamp * dkl > 0.05) { a = lamp * dkl; spill(CX, 58, 60, 7, '#ff9c48', 0.32 * a, SILL); }
    sillThings(S, t, L, lit, pal, now, gst, ks, orb, T1 + T2);

    /* ==== in the globe ==== */
    SNAP.set(fb); if (L.hi + L.pu > 0) { } q = mix(pal[2], '#ffffff', 0.3 * T0); lens(q[0], q[1], q[2], 0.16);
    if (lamp * dkl > 0.02) upGlow(lamp * dkl * (0.16 + 0.22 * T2 + 0.12 * T1));
    snowStep(S, dt, ai); a = Math.max(0.25, 1 - 0.4 * T2); var fkc = lit('#ffffff', 1, 0.3); fkc = mix(fkc, T3('#ffffff', '#ffe8d0', '#fff0dc'), 0.55); snowDraw(S, 0, fkc, 0.75); if (L.bz > 0.01) { S.bz += dt * 1.5; blizzard(S.bz, L.bz, 0, fkc); }
    if (rbA > 0) { } cable9(S, dt, t, L, lit, ks, T0, T1, T2, 0, lamp, now);
    var ta = mix(amb, '#ffffff', 0.18 * T0); lay(TN, ta, key, ks * 0.9 * T0, ks * 1.05 * (T1 + T2), lamp * dkl * 0.66, lamp * dkl * 0.42, S.cov, pal[2], 0);
    if (fl > 0.02) globeFlash(fl);
    cable9(S, dt, t, L, lit, ks, T0, T1, T2, 1, lamp, now);
    /* windows and street lamps come on one by one */
    for (i = 0; i < EM.length; i++) { q = EM[i]; e = clamp(lamp * 1.7 - q[1], 0, 1); if (e > 0) emit(q[0], 255, 214, 110, e * q[2]); }
    for (i = 0; i < LAMP.length; i++) { q = LAMP[i]; e = clamp(lamp * 1.6 - 0.2 * i, 0, 1); x = Math.floor(q[0]); rect(x - 1, 37, 3, 2, mix(lit('#e0e4f4', 0.9, 0.2), '#fff0b0', e)); hl(x - 1, 36, 3, lit(S.cov > 0.5 ? '#ffffff' : '#505890', 0.9, 0.2)); if (e > 0.02) pool(x + 0.5, 38.5, 5 + 2 * T2, '#ffa040', 0.24 * e * dkl); }
    /* church clock and bell */
    e = clamp(lamp * 1.5, 0, 1); q = mix(lit('#fffcf0', 1, 0.3), '#ffe89c', e); ell(82.5, 28.5, 2.6, 2.6, lit('#c08850', 0.9, 0.3)); ell(82.5, 28.5, 2.1, 2.1, q); a = t * 0.01; line(82, 28, 82 + 1.6 * Math.sin(a * 12 % TAU), 28 - 1.6 * Math.cos(a * 12 % TAU), '#48386c', 0.9); px(82 + Math.round(Math.sin(a)), 28 - Math.round(Math.cos(a)), '#48386c'); if (e > 0.1) pool(82.5, 28.5, 7, '#ffb850', 0.3 * e * dkl);
    S.bt -= dt; if (S.bt < 0) S.bt = 24; if (S.bt < 6) S.bell += (1 - S.bell) * dt * 1.4; else S.bell += ((now === 11 ? 0.7 : thu * 0.8) - S.bell) * dt; q = Math.sin(t * 4.4) * S.bell; x = 82 + Math.round(q * 1.1); px(82, 22, '#e0a840'); px(x, 23, mix(lit('#ffd050', 1, 0.3), '#ffe080', e * 0.5)); px(x + (q > 0.3 ? 1 : q < -0.3 ? -1 : 0), 24, '#ffe890', 0.6 * Math.abs(q));
    train9(S, dt, t, now, lit, ks, T0, T1, T2, lamp);
    smoke9(t, L, lit, S, ks, T2, lamp);
    pond9(0.55 * (1 - 0.8 * L.sf));
    if (L.bz > 0.01) { veil(S.bz, L.bz, mix(fkc, pal[2], 0.3)); blizzard(S.bz, L.bz, 1, fkc); } snowDraw(S, 1, fkc, 1);

    /* ==== the glass itself ==== */
    if (L.dr > 0.05) { a = L.dr * 0.5; rainShade(t, a * (1 - 0.35 * T2)); }
    if (L.cd > 0.01) breath9(t, L.cd);
    q = mix(mix(pal[2], '#ffffff', 0.5), key, 0.35 * nd); if (fl > 0.02) q = mix(q, '#ffffff', fl * 0.6);
    glassOn(L.cd, mix(mix(pal[2], pal[3], 0.5), T3('#e8f4f4', '#ffd8b0', '#c8ccd8'), 0.3), L.fr, lit('#f8fcff', 1, 0.2), q, 0.4 + 0.6 * ks + fl * 0.5, lerp(-0.85, -2.9, nd), -2.42 + 0.16 * Math.sin(t * 0.21) + 0.1 * csh, t, CLR);
    if (orb * ks * T1 > 0.05) { a = orb * ks * T1; pool(50, 34, 9, key, 0.5 * a); }
    /* base and key */
    lay(BS, amb, key, ks * T0, ks * (T1 + T2), 0, lamp * dkl * 0.35, 0, pal[2], 0);
    key9(S.key, lit, ks);
    if (w[6] > 0.02 || L.pu > 0.02) puddle(t, L.pu, mix(pal[2], pal[3], 0.4), pal, S);
  } });
function scl9(c, k) { return [c[0] * k, c[1] * k, c[2] * k]; }
function emit(p, r, g, b, a) { var i = p * 3, F = fb; F[i] += (r - F[i]) * a; F[i + 1] += (g - F[i + 1]) * a; F[i + 2] += (b - F[i + 2]) * a; }
function add9(p, r, g, b) { var i = p * 3, F = fb, v = F[i] + r; F[i] = v > 255 ? 255 : v; v = F[i + 1] + g; F[i + 1] = v > 255 ? 255 : v; v = F[i + 2] + b; F[i + 2] = v > 255 ? 255 : v; }
function upGlow(a) { for (var n = 0; n < GP.length; n++) { var p = GP[n], q = UPL[p] * a * 255; if (q > 1) add9(p, q, q * 0.66, q * 0.36); } }
function globeFlash(f) { for (var n = 0; n < TN.list.length; n++) { var p = TN.list[n], q = (TN.l[p] * 0.7 + 0.1) * f; add9(p, 150 * q, 130 * q, 190 * q); } }
function waves9(t, a, c, d) { for (var i = 0; i < 9; i++) { var y = 42 + i, sp = 5 + i * 0.7, w = 4 + i * 0.8, x = (i * 37 + t * sp) % 62 - 12, x2 = (i * 53 + 90 + t * sp) % 40 + 100; hl(x, y, w, c, 0.85 * a); hl(x + 1, y + 1, w + 2, d, 0.4 * a); px(x + w, y, c, 0.5 * a); if (i > 3) hl(x + 2, y - 1, w * 0.4, c, 0.7 * a); hl(x2, y, w * 0.8, c, 0.7 * a); } }
function fir9(sw, c1, c2, sn, sc, low, lc) { for (var y = 0; y < 40; y++) { var q = FIR[y], f = 1 - y / 40, cx = 121 + sw * f * f, x0 = Math.round(cx - q[0]), x1 = Math.round(cx + q[0]), yy = y + 12, x; if (x0 > 124) continue; rect(x0, yy, Math.min(125, x1 + 1) - x0, 1, c1); if (q[1] > 2) { x = Math.round(q[0] * (0.25 + 0.07 * q[1])); rect(x1 - x, yy, Math.max(0, Math.min(125, x1 + 1) - x1 + x), 1, c2); } if (q[1] < 2 && y > 2) rect(x0, yy, Math.min(125, x1 + 1) - x0, 1, '#102848', 0.2); if (low) rect(x0, yy, 1 + (q[1] > 3 ? 1 : 0), 1, lc); if (sn > 0.05 && q[1] > 6 - sn * 3.2) { var g = q[1] - (6 - sn * 3.2); x = Math.round(q[0] * (0.5 + sn * 0.75) * (0.8 + 0.3 * hsh(y))); rect(x0 + (q[1] === 6 ? 1 : 0), yy - 1, Math.max(1, Math.min(x, 124 - x0)), 1, sc, Math.min(1, g * sn * 1.4)); } } }
function rainOut(t, a, wn, c, dn) { for (var i = 0; i < 46; i++) { if (i > a * 60) break; var sp = 58 + 14 * hsh(i * 3.1), y = (hsh(i * 5.7) * 64 + t * sp) % 64 - 8, x = (hsh(i * 9.1) * 150 - y * wn * 0.7 + 60) % 150 - 12, l = 4 + 3 * hsh(i) + dn * 3; line(x, y, x - l * wn * 0.7, y + l, c, 0.42); } }
function flakes(t, a, wn, c) { for (var i = 0; i < 70 * a; i++) { var b = i % 3 === 0, y = (hsh(i * 2.7) * 58 + t * (b ? 7 : 4.5)) % 58 - 4, x = (hsh(i * 5.1) * 132 + 2.4 * Math.sin(t * 0.7 + i) + t * wn * 20) % 132 - 2; if (b) rect(x, y, 2, 2, c, 0.95); else px(x, y, c, 0.8); } }
function hailOut(t, a) { for (var i = 0; i < 26 * a; i++) { var y = (hsh(i * 2.7) * 62 + t * 46) % 62 - 6, x = hsh(i * 5.1) * 124 - y * 0.12; rect(x, y, 2, 2, '#ffffff', 0.85); px(x + 0.3, y - 2, '#ffffff', 0.3); } }
var LFC = ['#f8a030', '#e85038', '#f8d048', '#d86848'];
function leaves(t, a, g, lit) { for (var i = 0; i < 7; i++) { if (i > a * 7) break; var x = (hsh(i * 3) * 160 + g * (17 + 7 * hsh(i * 5))) % 160 - 16, y = 20 + hsh(i * 7) * 24 + 4 * Math.sin(g * 1.3 + i * 2), c = lit(LFC[i % 4], 0.95, 0.35), f = Math.sin(g * 3 + i) > 0; rect(x, y, f ? 3 : 2, f ? 1 : 2, c); px(x + (f ? 1 : 2), y + (f ? 1 : 0), c); } }
/* beads and runs on the pane; slush slides down slowly; frost in the corners */
function paneWater(S, t, dt, L, pal, now, ks) {
  var i, u, x, y, l, a = L.dr, lt = mix(pal[2], '#ffffff', 0.5), dk = pal[4];
  if (a > 0.02) { for (i = 0; i < 34 * Math.min(1, a * 1.1); i++) { x = i % 4 ? hsh(i * 4.1) * 43 : 114 + hsh(i * 4.1) * 10; y = hsh(i * 6.7) * 50; px(x, y, lt, 0.6); px(x, y + 1, dk, 0.35); }
    for (i = 0; i < 11 * a; i++) { u = (t * (0.1 + 0.09 * hsh(i * 2.3)) + hsh(i * 7.7)) % 1.25; x = (i % 5 ? hsh(i * 4.7 + 2) * 42 : 115 + hsh(i * 3) * 8) + Math.round(Math.sin(u * 9 + i) * 0.8); y = u * 56 - 4; l = 7 + 8 * hsh(i); if (L.wn > 0.3) line(x - l * L.wn * 0.7, y - l * 0.8, x, y - 1, lt, 0.24); else rect(x, y - l, 1, Math.max(0, Math.min(l, Math.ceil(46 - y + l))), lt, 0.24); rect(x, y, 2, 2, lt, 0.85); px(x, y + 1, dk, 0.4); } }
  if (L.sl > 0.02) for (i = 0; i < 9 * L.sl; i++) { u = (t * (0.035 + 0.03 * hsh(i * 2.3)) + hsh(i * 7.7)) % 1.2; x = (i % 4 ? hsh(i * 4.7 + 2) * 39 : 115 + hsh(i * 3) * 6); y = u * 56 - 5; rect(x, y - 1, 3, 1, lt, 0.75); rect(x, y, 4, 2, '#ffffff', 0.82 * (0.55 + 0.45 * ks) + 0.1); rect(x + 1, y + 2, 2, 1, lt, 0.8); rect(x + 1, y - 6, 1, 5, lt, 0.22); }
  if (L.fr > 0.3) paneFrost((L.fr - 0.3) / 0.7, mix(pal[3], '#ffffff', 0.4)); }
function paneFrost(k, c) { for (var y = 20; y < 51; y++) for (var x = 0; x < 44; x++) { var d = Math.min(x + 2, 45 - x) * 0.9, e = Math.sqrt(Math.pow(51 - y, 2) + d * d * 1.5) / 11 + 0.7 * (nz(x * 9 + y * 5, y * 9) - 0.5); if (e < k) px(x, y, c, Math.min(0.75, (k - e) * 2.4)); } }
function ledge(sn, sl, c, d, t) { for (var x = 0; x < 125; x++) { var h = sn * 5 * (0.75 + 0.5 * nz(x * 3, 40)) + (x < 6 ? (6 - x) * 0.6 * sn : 0) + (x > 34 && x < 46 ? 1.6 * sn * smooth01(x, 34, 42) : 0); h = Math.round(h); if (h > 0) { vl(x, 51 - h, h, c); px(x, 50, d); } } }
/* sunlight or lamplight gathered by the globe: a bright bent patch with a wandering core */
function caustic(t, a, sun) { if (a < 0.02) return; var cx = sun ? 26 + 8 * Math.sin(t * 0.16) : 110 + 5 * Math.sin(t * 0.13), cy = 58.8, x, y, u, v, r, q, rx = sun ? 16 : 12, i; for (y = SILL + 1; y < 63; y++) for (x = Math.max(0, Math.round(cx - rx)); x < Math.min(W, cx + rx); x++) { u = (x + 0.5 - cx) / rx; v = (y + 0.5 - cy) / 3.9; r = u * u + v * v; if (r >= 1) continue; i = 0.62 * Math.pow(clamp((0.78 - u) / 1.5, 0, 1), 1.25 + 0.3 * Math.sin(t * 0.37)); q = Math.abs(v) - i; q = 0.42 * smooth01(1 - r, 0, 0.7) + (u < 0.86 ? 1.0 * Math.exp(-q * q * 22) * smooth01(1 - r, 0, 0.45) * (0.55 + 0.45 * u) : 0) + 0.7 * Math.exp(-Math.pow((u - 0.6) / 0.2, 2) - v * v * 6); q *= a; if (sun) add9(y * W + x, 100 * q, 92 * q, 58 * q); else add9(y * W + x, 74 * q, 50 * q, 26 * q); } }
/* cable car: behind the church, before the mountain */
function cable9(S, dt, t, L, lit, ks, T0, T1, T2, front, lamp, now) {
  var x0 = 58, y0 = 33, x1 = 96, y1 = 15; if (!front) return;
  var stop = now === 11 || (now === 2 && Math.sin(S.g * 0.5) > 0.6), i, x, y, u, c = lit('#606c9c', 0.8, 0.1), p;
  if (S.gw > 0) S.gw -= dt; else if (!(stop && (S.gd < 0.03 || S.gd > 0.97))) { S.gd += S.gv * dt * 0.085; if (S.gd > 1) { S.gd = 1; S.gv = -1; S.gw = 3; } if (S.gd < 0) { S.gd = 0; S.gv = 1; S.gw = 3; } }
  for (x = x0; x <= x1; x++) { u = (x - x0) / (x1 - x0); y = Math.round(y0 + (y1 - y0) * u + 3 * u * (1 - u) * 1.6); if (x > 76 && x < 88 && TOWER(x, y)) continue; px(x, y, c, 0.75); }
  u = S.gd * 0.94 + 0.03; x = Math.round(x0 + (x1 - x0) * u); y = Math.round(y0 + (y1 - y0) * u + 4.8 * u * (1 - u)); var sw = Math.round(L.wn * 1.2 * Math.sin(t * 1.8)); 
  for (i = 0; i < 20; i++) { var xx = x - 2 + i % 5 + (i > 4 ? sw : 0), yy = y + 1 + (i / 5 | 0); if (TOWER(xx, yy)) continue; if (i < 5) { if (i === 2) px(xx, yy, c); } else px(xx, yy, i < 10 ? lit('#ffffff', 0.95, 0.2) : i < 15 ? (i % 5 === 0 || i % 5 === 4 ? lit('#f04848', 0.95, 0.3) : mix(lit('#a8d8f8', 0.9, 0.2), '#ffe08c', lamp)) : lit('#d83848', 0.9, 0.3)); }
  if (lamp > 0.5 && !TOWER(x, y + 3)) pool(x + sw, y + 3.5, 4, '#ffb050', 0.25 * (T1 + T2)); }
function TOWER(x, y) { return (x > 77 && x < 87 && y > 19) || (y <= 19 && Math.abs(x - 82) <= 0.4 + (y - 6) * (y - 6) * 0.013 + (y - 6) * 0.13); }
function train9(S, dt, t, now, lit, ks, T0, T1, T2, lamp) {
  var hid = S.tx > 134 || S.tx < 56; if (!(now === 11 && hid && S.tx > 134)) S.tx += dt * (now === 9 ? 6 : 7.5); if (S.tx > 142) S.tx = 50; if (hid && S.tx > 134) return;
  var X = Math.round(S.tx), n, i, j, row, x, y, ch, col, P9 = { g: lit(S.cov > 0.6 ? '#fcfcff' : '#ffe8c0', 0.95, 0.3), r: lit('#f03c40', 0.95, 0.35), w: mix(lit('#6c88c0', 0.9, 0.2), '#ffe48c', lamp), k: lit('#484878', 0.85, 0.2), t: lit('#20a088', 0.95, 0.4), y: mix('#ffe8a0', '#fff8d0', lamp), c: lit('#f8c040', 0.95, 0.35) }, B9 = lit('#48a0e8', 0.95, 0.35);
  for (n = 0; n < 3; n++) { row = n ? WAG : LOCO; for (j = 0; j < row.length; j++) for (i = 0; i < 7; i++) { ch = row[j].charAt(i); if (ch === '.') continue; x = X - 7 - n * 8 + i; y = 46 - row.length + j; if (x < 58 || x > 105) continue; px(x, y, n === 2 && ch === 'c' ? B9 : P9[ch]); } if (n) { x = X - 8 * n; if (x >= 58 && x <= 105) px(x, 44, P9.k); } }
  if (lamp > 0.2 && X < 106) { pool(X + 2, 44, 7, '#ffd080', 0.4 * lamp * (0.4 * T0 + T1 + T2)); }
  /* steam trails back from the funnel */
  for (i = 0; i < 7; i++) { var u = ((t * 0.9 + i / 7) % 1), sx = X - 2 - u * 13, sy = 40 - u * 7 - (i % 2); if (sx < 58 || sx > 105 || X - 2 > 107) continue; rect(sx, sy, u > 0.5 ? 3 : 2, u > 0.25 ? 2 : 1, lit('#ffffff', 0.98, 0.3), 0.75 * (1 - u)); } }
function smoke9(t, L, lit, S, ks, T2, lamp) { var c = lit('#f4f0fc', 0.96, 0.3), n, i; for (n = 0; n < CHIM.length; n++) for (i = 0; i < 9; i++) { var u = (t * 0.13 + i / 9 + n * 0.31) % 1, x = CHIM[n][0] - u * u * (3 + 5 * S.sw) - Math.sin(u * 7 - t * 0.7 + n) * (0.5 + u), y = CHIM[n][1] - u * 14; if (y < 2 || TOWER(x + 1, y)) continue; rect(x, y, u > 0.35 ? 2 + (i % 2) : 1 + (i % 2), u > 0.5 ? 2 : 1, c, 0.62 * (1 - u) * (n % 2 && S.sw > 0.6 ? 0.6 : 1)); } }
/* the ice mirrors what stands above it */
function pond9(a) { var F = fb, x, y; for (y = 47; y < YB; y++) for (x = 62; x < 102; x++) { var p = y * W + x; if (TN.on[p] !== 2) continue; var i = p * 3, j = ((93 - y - (y - 47)) * W + x) * 3; F[i] += (F[j] - F[i]) * a; F[i + 1] += (F[j + 1] - F[i + 1]) * a; F[i + 2] += (F[j + 2] - F[i + 2]) * a; } }
/* snow in the globe: whirls about the upright axis, sinks, comes back over the crown that the picture's edge hides */
function snowStep(S, dt, ai) { var sw = S.sw, i, f, n = ai * 130; for (i = 0; i < S.fk.length; i++) { f = S.fk[i]; if (!f.on) { if (i < n) { f.on = 1; f.y = 46 + 1e-9; f.a += 1.3; } continue; } f.a += dt * (0.12 + 1.7 * sw) * (0.7 + 0.6 * f.r); f.y += dt * (f.v - sw * (4.4 + 11 * Math.sin(f.a * 1.7 + i))); if (f.y < -9) f.y = -9; if (f.y > 47) { if (i < n) f.y = -4 - 4 * hsh(i * 1.3); else f.on = 0; } } }
function snowDraw(S, fr, c, a) { for (var i = 0; i < S.fk.length; i++) { var f = S.fk[i], z = Math.sin(f.a); if (!f.on || (z > 0) !== (fr === 1) || f.y < 0) continue; var hw = Math.sqrt(Math.max(0, 1050 - (f.y - CY) * (f.y - CY))) * f.r, x = CX + Math.cos(f.a) * hw, y = f.y; if (fr && f.b && z > 0.25) rect(x, y, 2, 2, c, 0.92 * a); else px(x, y, c, (fr ? 0.95 : 0.7) * a); } }
/* the blizzard: driven snow races round the tower in slanting trains, in front of the houses and behind them */
var HWY = new Float32Array(H); (function () { for (var y = 0; y < H; y++) HWY[y] = Math.sqrt(Math.max(0, 1060 - (y - CY) * (y - CY))); })();
function blizzard(ph, k, fr, c) { for (var i = 0; i < 240; i++) { if (i > k * 240) break; var a = ph * (0.85 + 0.3 * hsh(i * 1.9)) + hsh(i * 3.3) * 6.283, z = Math.sin(a); if ((z > 0) !== (fr === 1)) continue; var y = (hsh(i * 7.1) * 58 + ph * (3 + 3 * hsh(i * 4.7)) + 3.5 * Math.cos(a) + 58) % 58 - 5; if (y < 0 || y >= YB) continue; var r = 0.4 + 0.58 * hsh(i * 5.9), x = CX + Math.cos(a) * HWY[y | 0] * r; if (fr) { var w = z > 0.75 ? 3 : z > 0.35 ? 2 : 1; rect(x - w / 2, y, w, i % 4 === 0 && w > 1 ? 2 : 1, c, 0.92); } else px(x, y, c, 0.7); } }
function veil(ph, k, c) { var F = fb, n, p, x, y, u, v, a, i; for (n = 0; n < GP.length; n++) { p = GP[n]; if (RR[p] > 0.94) continue; y = p / W | 0; if (y < 10) continue; x = p % W; u = (x - CX) / (HWY[y] + 1); u = u + u * u * u * 0.4; v = nz(u * 34 + ph * 21 + y * 1.3, y * 1.6 + 5); a = (v - 0.34) * 2; if (a <= 0) continue; if (a > 1) a = 1; a = Math.floor(a * 4 + 0.5) / 4 * k * (0.18 + 0.56 * smooth01(y, 18, 40)); i = p * 3; F[i] += (c[0] - F[i]) * a; F[i + 1] += (c[1] - F[i + 1]) * a; F[i + 2] += (c[2] - F[i + 2]) * a; } }
function rainShade(t, a) { var F = fb, i, j, x, y, p; for (i = 0; i < 7; i++) { y = (t * (5 + 3 * hsh(i * 3)) + hsh(i * 7) * 70) % 70 - 10; x = 58 + i * 7.6 + 2 * Math.sin(y * 0.14 + i); for (j = 0; j < 9; j++) { var yy = Math.round(y - j), xx = Math.round(x + 2 * Math.sin((y - j) * 0.14 + i) - 2 * Math.sin(y * 0.14 + i)); if (yy < 0 || yy >= YB) continue; for (var k = 0; k < 2; k++) { p = yy * W + xx + k; if (RR[p] > 0.92) continue; var m = 1 - a * 0.4 * (1 - j / 9); F[p * 3] *= m; F[p * 3 + 1] *= m; F[p * 3 + 2] *= m * 0.98 + 0.02; } } } }
/* drops run down through the breath and leave clear tracks that slowly mist over again */
function breath9(t, k) { CLR.fill(0); for (var i = 0; i < 7; i++) { var T = 15 + 5 * hsh(i * 3), u = ((t + hsh(i * 7) * T) % T) / T, x0 = 56 + i * 8.2 + 2 * hsh(i), y1 = 4 + 60 * smooth01(u, 0, 0.55), f = 1 - smooth01(u, 0.6, 1), y, x, j; for (y = 3; y < y1 && y < YB; y++) { x = Math.round(x0 + 1.4 * Math.sin(y * 0.2 + i)); for (j = 0; j < 3; j++) CLR[(x + j) * 64 + y] = Math.max(CLR[(x + j) * 64 + y], f * (j === 1 ? 0.9 : 0.6)); } } }
/* the winding key turns on a shaft in the side of the base */
function key9(a, lit, ks) { var f = Math.cos(a), h = 4.6 * Math.abs(f), g = mix(lit('#ffd060', 0.95, 0.4), '#e0a850', 0.35), d = mix(lit('#c88840', 0.85, 0.2), '#8c6048', 0.3), y, s; rect(50, 57, 6, 2, d); hl(50, 57, 6, g); rect(48, 57, 3, 2, g); if (h < 1.7) { rect(46, 57, 5, 2, d); hl(46, 57, 5, g); } else for (s = -1; s < 2; s += 2) { var c = 58 + s * h * 0.62, r = Math.max(1, h * 0.52); ell(48.5, c, 2.6, r, f * s > 0 ? g : d); if (r > 1.7) ell(48.5, c, 1.1, r - 1.1, '#583458', 0.85); } }
/* things on the sill: leaves blown in, hailstones, slush, curtain */
function sillThings(S, t, L, lit, pal, now, gst, ks, orb, low) {
  var i, u, x, y, q, a;
  if (L.le > 0.05 && L.wn > 0.3) for (i = 0; i < 4; i++) { a = clamp(L.le * 4 - i, 0, 1); if (a <= 0) continue; x = (i * 29 + S.g * (4 + i)) % 150 - 10; y = 55 + (i * 2.3) % 7 - Math.max(0, Math.sin(S.g * 1.1 + i * 2)) * 2; q = lit(LFC[(i + 1) % 4], 0.95, 0.3); rect(x, y, 3, 1, q); rect(x + 1, y - 1, 2, 1, q); }
  if (L.ha > 0.02) { for (i = 0; i < 16 * L.ha; i++) { x = hsh(i * 3.7) * 52; y = 55 + hsh(i * 5.9) * 7; if (i % 4 === 0) x = 113 + hsh(i) * 13; rect(x, y, 2, 1, '#ffffff', 0.95); hl(x, y + 1, 2, mix(pal[9], '#50406c', 0.4), 0.7); } for (i = 0; i < 5 * L.ha; i++) { u = (t * 0.62 + i * 0.21) % 1; a = Math.floor(t * 0.62 + i * 0.21); x = 42 - u * (14 + 20 * hsh(a * 3 + i)); y = 58 + 3 * hsh(a + i * 3) - Math.abs(Math.sin(u * PI * 2.5)) * 13 * (1 - u); rect(x, y, 2, 2, '#ffffff'); } }
  if (L.sl > 0.1) for (i = 0; i < 6; i++) { a = L.sl; x = [3, 16, 30, 38, 116, 121][i]; ell(x + 2, 54.5, 3.4 * a, 1.4, lit('#e8f0fc', 0.95, 0.2), 0.9); }
  /* sheer curtain at the left */
  var g = L.wn * (0.55 + 0.6 * gst(0)), F = fb, c1 = lit('#ffffff', 0.94, 0.24 * ks), c2 = lit('#d8dcf4', 0.8, 0.08 * ks); for (y = 0; y < 58; y++) { var v = y / 58, e = 5 + 1.2 * Math.sin(t * 0.5 + y * 0.05) + g * 25 * Math.pow(v, 1.25) * (1 - 0.35 * v) + g * 2.4 * Math.sin(y * 0.16 - S.g * 2.6), yy = y; for (x = 0; x < e; x++) { u = Math.sin(x / e * 13 + v * 1.5 + Math.sin(t * 0.4) * 0.4); var c = u > 0.1 ? c1 : c2, i2 = (yy * W + x) * 3; a = y > 48 ? 0.95 : x > e - 1.6 ? 0.9 : 0.66; F[i2] += (c[0] - F[i2]) * a; F[i2 + 1] += (c[1] - F[i2 + 1]) * a; F[i2 + 2] += (c[2] - F[i2 + 2]) * a; } } }
/* rain driven under the sash lies on the sill, mirrors the base and drips over the edge */
function puddle(t, k, c, pal, S) { if (k < 0.02) return; var F = fb, x, y, i, j, v, a; for (y = 59; y < 63; y++) for (x = 0; x < W; x++) { v = k * 1.5 - Math.abs(y - 60.6) * 0.3 - nz(x * 2.2, y * 3 + 9) * 0.9; if (v < 0) continue; if (x > 52 && x < 112 && y < 62) continue; i = (y * W + x) * 3; a = Math.min(0.62, 0.4 + v) * (0.45 + 0.55 * k * k); F[i] += (c[0] - F[i]) * a; F[i + 1] += (c[1] - F[i + 1]) * a; F[i + 2] += (c[2] - F[i + 2]) * a; }
  for (i = 0; i < 5 * k; i++) { a = (t * 0.8 + i * 0.37) % 1; j = Math.floor(t * 0.8 + i * 0.37); x = hsh(j * 3 + i * 7) * 44; hl(x - a * 2, 60, 1 + a * 4, '#ffffff', 0.5 * (1 - a) * k); } }
