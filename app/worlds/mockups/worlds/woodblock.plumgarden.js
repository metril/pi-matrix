/* Plum Garden: one old plum tree very close to the eye, and through its branches a still garden: a pond that gathers petals, a plank bridge, stepping stones, a tea house with paper windows and a bamboo that fills, tips and knocks. */
(function (Math) {
var W = 128, H = 64, N = W * H, PI = Math.PI, TAU = PI * 2, fl = Math.floor, rn = Math.round, F;
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function sm(p, a, b) { var t = clamp((p - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }
function hs(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mx(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
function mod(a, b) { return ((a % b) + b) % b; }
function q(x, y, c, a) { x = fl(x); y = fl(y); if (x < 0 || y < 0 || x >= W || y >= H) return; var i = (y * W + x) * 3; if (a === undefined || a >= 1) { F[i] = c[0]; F[i + 1] = c[1]; F[i + 2] = c[2]; } else if (a > 0) { F[i] += (c[0] - F[i]) * a; F[i + 1] += (c[1] - F[i + 1]) * a; F[i + 2] += (c[2] - F[i + 2]) * a; } }
function bar(x, y, w, h, c, a) { x = rn(x); y = rn(y); for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) q(x + i, y + j, c, a); }
function ln(x0, y0, x1, y1, c, a) { x0 = rn(x0); y0 = rn(y0); x1 = rn(x1); y1 = rn(y1); var n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0)), i; for (i = 0; i <= n; i++) q(rn(lerp(x0, x1, n ? i / n : 0)), rn(lerp(y0, y1, n ? i / n : 0)), c, a); }
function dsc(cx, cy, r, c, a) { for (var y = Math.ceil(cy - r); y <= cy + r; y++) { var h = Math.sqrt(Math.max(0, r * r - (y - cy) * (y - cy))); for (var x = Math.ceil(cx - h); x <= cx + h; x++) q(x, y, c, a); } }
var GM = {};
function glo(cx, cy, r, c, a) {
  cx = rn(cx); cy = rn(cy); var g = GM[r], n = 2 * r + 1, x, y, d, i; if (a <= 0.01) return;
  if (!g) { g = GM[r] = new Float32Array(n * n); for (y = -r; y <= r; y++) for (x = -r; x <= r; x++) { d = Math.max(0, 1 - Math.sqrt(x * x + y * y) / r); g[(y + r) * n + x + r] = d * d * (1.6 - 0.6 * d); } }
  for (y = Math.max(0, cy - r); y <= Math.min(H - 1, cy + r); y++) for (x = Math.max(0, cx - r); x <= Math.min(W - 1, cx + r); x++) { d = g[(y - cy + r) * n + x - cx + r] * a; if (!d) continue; i = (y * W + x) * 3; F[i] += c[0] * d * (1 - F[i] / 255); F[i + 1] += c[1] * d * (1 - F[i + 1] / 255); F[i + 2] += c[2] * d * (1 - F[i + 2] / 255); }
}
function vn(x, y, s) { var a = fl(x), b = fl(y), u = x - a, v = y - b, k = s * 57.3; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); return lerp(lerp(hs(a + b * 71.7 + k), hs(a + 1 + b * 71.7 + k), u), lerp(hs(a + (b + 1) * 71.7 + k), hs(a + 1 + (b + 1) * 71.7 + k), u), v); }
function fbm(x, y, s) { return vn(x, y, s) * 0.5 + vn(x * 2.1, y * 2.1, s + 3) * 0.27 + vn(x * 4.3, y * 4.3, s + 7) * 0.15 + vn(x * 8.7, y * 8.7, s + 11) * 0.08 - 0.5; }
function rgb(o) { for (var z in o) o[z] = C(o[z]); return o; }

/* ---- the prints. One row per weather: clear partly windy cloudy fog rain downpour hail sleet snow lightning storm.
   sky at y 0 9 18 27 36 | hill, lawn, lawn shade, path | water far, near | bark lit, middle, dark | petal, petal shade | wall, roof | low light, snow ---- */
var PAL = [[
 '54b4d0 8cd0dc c4e6e0 f4eed8 fcdccc|8cbcbc 90cc74 5ca870 fce8bc|84ccd8 3c98b8|b8a4c4 806898 58446c|fff6f4 f296b0|fcf0d8 4c8c94|fff0b8 fcfcff',
 '2894dc 60b8ec a0d8f0 d4eef0 f4f4e4|68b0a8 a0d860 58b468 fff0b8|78d0e8 288ccc|bcaccc 7c6ca4 504878|ffffff f88cac|fff8e0 3c80a8|fff4b0 ffffff',
 '38a8b0 80c8b4 c0e0ac f4e898 fcd47c|a0b48c b4c864 7ca864 fce0a0|90ccbc 3c8c9c|c4a0ac 885c84 603c64|fff4e8 f48898|fcecc8 4c7c84|ffe890 fcfcf8',
 'a4a4bc b4b4c8 c8c8d4 d8d6d8 e0dad4|98a8ac 9cb890 78987c e0d4bc|acbcc8 7490a4|a098b4 746c90 54506c|f4ecf0 dc98ac|ece4d8 647c8c|f4e4c8 f8f8fc',
 'd0dcdc dae4e0 e6eae0 f0eee0 f0e8dc|ccd8d4 b8ccb0 a0b8a4 ece4cc|d4e0dc a8c0c4|b0a4b8 847894 645c78|fcf4f0 e4a4b4|f0e8dc 98acb0|fff0d0 fcfcfc',
 '2c5c74 50848c 84aca0 b4c8a8 d4d8a4|5c8c84 64a070 40786c c8c8a0|8cb8ac 34707c|8c84ac 5c5484 3c3860|f0ecec d47898|e0dcc0 345c70|ffe0a0 f4f8fc',
 '5c6080 727890 868ea0 9ca4ac acb4b0|808c9c 7c9c84 5c7c78 a4a8a4|9cacb0 5c7488|908cac 646488 444468|e4e4ec bc7c98|ccccc8 506078|f4dcb8 f0f4fc',
 '3468cc 68a0e4 a8d0f4 e0f0fc fcf8ec|7ca4b8 9cd09c 64a48c f8f0dc|a4d8f0 3c84c8|bcb4dc 7870b0 4c4884|ffffff f490b8|ffffff 4078b0|ffffd8 ffffff',
 '848090 989298 aca6a4 bcb4ac c8bca8|9c9ca0 94a490 74847c b4aca0|a4acb0 6c7c8c|9c94a4 706880 504c64|ece4e4 cc8c9c|d8d0c4 6c7484|f4d8b0 eceef0',
 '7c9ccc a4bce0 ccdaee eceaf4 fce8e4|b4c4dc b4ccd0 8cacbc e4e4ec|b4cce4 4c7cac|a89cc4 706498 483e70|ffeef2 f07c9c|f8f0f0 6880a8|ffe4c0 ffffff',
 '6c74cc 98a0e0 c8bce0 fcdcb4 fff4b4|8c98c0 a4c484 6c9c84 fcecbc|e4dcc8 7488bc|c0a8cc 7c6498 503c74|fff8f4 f490a8|fcf0d8 5870a4|fff4b0 fcfcff',
 '38445c 4c5c70 6c7c84 a0a884 f4e088|5c7480 608468 40645c a49c84|8c9c8c 385468|847c9c 545078 383658|e4e0e4 b86c88|c4c0ac 3c5068|ffe08c f0f4f8'
], [
 'b0305c e05c60 f4845c fca864 ffc474|a8647c 748c58 4c6458 f4b078|fcc07c a86478|ffb470 844068 4c2450|ffe8cc f47c84|f8c090 6c4868|ffd468 ffe4cc',
 '205c80 5090a0 a0bca4 f4d490 ffbc6c|6c8c8c 78a060 40705c f8c888|f0cc98 4c8894|f8cc88 6c5c80 3c3860|fff0d8 f0948c|fcd8a0 38647c|ffc868 ffecd8',
 '482878 98388c e4546c ff8c4c ffd05c|8c3868 946844 60404c f89858|ff9c5c 803c70|ffa454 7c2c5c 481c48|ffdcb8 f8646c|f49c64 602c5c|ffc848 ffd4b4',
 '484c6c 5c607c 747488 90848c fca468|686c80 647c64 485c5c b09c90|a89890 54647c|c89880 605470 403c58|ecd4d0 c0788c|c4aca0 485068|ffa860 dcd4dc',
 'b890a4 d0a8ac e8c4b0 f8dcb8 fce8c4|c8a4a4 a8a480 8c8c7c e8c8a4|f4d4b0 b89c9c|e8b494 806078 5c4464|fce4d4 dc8c98|ecccac 947c88|ffe8a4 f8e4d8',
 '143c58 34606c 688c7c acb47c ecc468|486c6c 487454 2c5450 a8986c|c0b478 305c68|cc9c70 4c4464 2c2c4c|f0d4bc c4707c|c8ac7c 284860|ffc460 dcdcd8',
 '403858 54486c 6c5c7c 887084 a88084|645c78 54685c 3c4c54 8c7c80|98848c 4c5070|a48490 544c6c 383454|d8c4cc a86480|a89498 404460|ffb870 d0ccd8',
 '2c3898 605cb8 b084c4 f8b0a8 ffe8a0|7c70a8 80a078 507468 f0c89c|f8c8b0 5c68b4|fcc09c 6c5098 402c6c|fff0e4 f47c9c|fcdcb8 4c5494|ffe080 fff0e0',
 '46424e 5c5460 786870 987c78 d09c80|746870 6c7868 505854 9c8880|a8948c 5c5c6c|b48c80 5c4c60 403648|dcccc8 ac7480|b8a090 504e60|ffb468 d4d0d4',
 '345498 6480bc a0a4d4 e4b8d0 ffd4a8|9498c4 a4acc4 7484ac ecc8c4|e8c0c8 5878b0|f8b494 645090 3c306c|ffe4e4 ec7090|f8d0c0 54609c|ffcc80 f0e8fc',
 '381c5c 743478 c45470 fc9058 ffdc78|74447c 747858 504c58 e8a470|f8a468 7c4878|f49c68 703864 401c50|ffe0cc ec6c80|f0b484 543868|ffd068 f4d4c8',
 '1c2840 303c50 505660 a86844 ffb45c|484c60 4c5c4c 344444 847060|a87c58 3c4c60|b87c58 483c58 2c2844|dcc4b8 a4586c|a88c70 2c3850|ffb050 d0ccd4'
], [
 '102464 20408c 3c6cb4 6c9cd0 a4c8e0|34608c 3c7474 285464 90a8c0|78a8d4 24508c|b0b8e4 504c8c 2c2c64|ecf0ff a480c0|c8c4d0 284878|fff0c4 d0dcfc',
 '083850 185870 388490 68b0ac a4d4bc|2c6c74 48885c 2c6454 9cb89c|80bcb0 246c80|acccc8 445878 283854|f0fcf0 a08cb0|ccd4b8 24586c|fcf4c8 cce8e0',
 '281c60 443488 6c58b0 987ccc c4acdc|5c5090 547080 3c5070 a898bc|ac98d8 483c8c|c8acdc 5c4088 38265c|f8e8ff b870b0|d0c0d4 3c3c78|fcf0cc dcd4fc',
 '1c2434 2a3444 3c4854 505c64 646e70|3c4c54 445848 30443c 88806c|606c70 2c3c4c|988c98 504860 302c44|dcccd0 9c6880|a08c70 303c50|ffb860 9ca4b4',
 '3c4c58 50646c 667c80 7e9294 909e9c|647478 586c60 48605c 98988c|8c9c9c 506470|9c98a4 565870 384058|d8d4d8 947088|a09c90 485c68|ffd490 a8b4c0',
 '0c2034 18384c 305c64 508078 70988c|2c5458 346050 204844 7c8470|6c9484 1c4454|8c98a8 40446c 24284c|d4d4dc 906080|a49878 1c3c50|ffb85c a4b4c4',
 '20242e 303642 444c56 586068 686e74|485058 3c5048 2c3c3c 70706c|646c70 303c4c|8c8898 484860 2c2c44|c8c4d0 845c7c|948870 2c3848|ffb058 a4acb8',
 '182474 304ca4 587ccc 90b4e8 c8e0fc|5478b0 5c94a0 3c6c8c b8c4dc|a8c8f0 3054a4|c0ccf8 5054a4 2c2c70|f8f8ff b080c8|d8dcec 2c5090|fcf8e0 ecf4ff',
 '28242e 3a3640 504a54 686068 7e746e|524e58 505850 3c4444 847a74|746c6c 3c404c|988c94 504658 302a3c|ccc0c8 90647c|a08c78 383a4c|ffb460 b0b0b8',
 '2c3c6c 445c90 7088b8 a0b4d8 ccd8ec|7488b0 8094b8 586c98 b0b8d0|a0b4d8 34508c|b4b0d4 544c80 302c58|f0e8fc bc6c98|b8b0c0 3c5080|ffc880 d4e0fc',
 '201444 40286c 744888 bc6c94 f8a898|4c3870 4c6068 344458 a890a8|c08ca8 443470|c89cc4 583c78 301c50|f4dcf0 b8649c|b89ca4 302c60|ffc480 ccb8e4',
 '141f2a 21323e 304850 4c7070 a4bc98|2c4048 34503c 24383a 6c6c5c|5c7c74 1e3444|847c90 403c58 24243c|ccc4cc 8c5470|94846c 1c2c3c|ffb454 98a8b0'
]].map(function (h) { return h.map(function (l) { return l.replace(/\|/g, ' ').split(' ').map(function (c) { return C('#' + c); }); }); });
var PN = 's0 s1 s2 s3 s4 hill lawn law2 path wat wa2 bl bm bd pe pe2 wall roof low sn'.split(' ');

/* ---- the fixed place ---- */
var HOR = 37, SX = 54, SY = 31, MX = 67, MY = 7, i9, x9, y9;
var GF = new Float32Array(N), SF = new Float32Array(N), GK = new Uint8Array(N), ORC = [], HIL = [], ECX = 33, ECY = 50.5;
function farShore(x) { return 41 + 0.7 * Math.sin(x * 0.13) + 9 * sm(x, 54, 68); }
function nearShore(x) { return 58.6 + 0.7 * Math.sin(x * 0.09 + 1) - 7 * sm(x, 76, 96); }
(function () {
  var x, y, d, n, i, u, PU = [[16, 62, 8, 1.1, 1], [44, 61.5, 9, 1, 1.5], [70, 62.5, 6, 1, 1.2]];
  for (x = 0; x < W; x++) HIL.push(rn(34.5 - 13.5 * sm(x, -26, 12) * (1 - 0.72 * sm(x, 14, 40)) * (1 - sm(x, 36, 66)) - 3 * sm(x, 96, 126) + 1.6 * fbm(x * 0.12, 1, 5)));
  for (y = HOR; y < H; y++) for (x = 0; x < W; x++) {
    i = y * W + x; n = fbm(x * 0.09, y * 0.26, 2); SF[i] = clamp(0.5 + n * 1.3 + (hs(i) - 0.5) * 0.14, 0.02, 0.98);
    /* below nought: pond, and how far from the shore. Above: how high the water must rise to cover this spot */
    d = Math.max(farShore(x) - y, y - nearShore(x)); u = (Math.sqrt((x - 8) * (x - 8) / 64 + (y - 50) * (y - 50) / 5) - 1) * -3; d = Math.max(d, u);
    d = d < 0 ? d - 0.2 : 2.4 + d * 1.1 + n * 2 + (x > 80 && y > 50 ? 5 : 0);
    PU.forEach(function (p) { var e = Math.sqrt((x - p[0]) * (x - p[0]) / (p[2] * p[2]) + (y - p[1]) * (y - p[1]) / (p[3] * p[3])); e = e < 1.6 ? p[4] + (e - 0.55) * 2.4 + n : 99; if (d > 0.4 && e < d) d = Math.max(0.5, e); });
    GF[i] = d;
    /* 0 moss, 1 moss in shade, 2 raked gravel, 3 the rake's furrows */
    GK[i] = y > 58 && x < 86 - (y - 58) * 1.4 && y - nearShore(x) > 0.9 ? ((y + (x > 58 ? 1 : 0)) % 2 ? 2 : 3) : (n > 0.13 || y < 38.5 ? 1 : 0);
  }
  for (x = 0; x < W; x++) { var tp = 35.2 - 6 * Math.pow(vn(x * 0.13, 3, 4), 1.4) + 2.4 * fbm(x * 0.6, 9, 6), bt = 37.6 + 1.4 * fbm(x * 0.4, 2, 9); if (vn(x * 0.13, 3, 4) < 0.2 || x > 40 && x < 64 + 2 * vn(x, 1, 2)) continue; for (y = rn(tp); y < bt; y++) { d = fbm(x * 0.22, y * 0.5, 8) + (y - tp) * 0.05; if (d > 0.34) continue; ORC.push([x, y, d > 0.1 ? 1 : 0]); } if (x % 9 === 4) for (y = rn(bt); y < 40; y++) ORC.push([x, y, 2]); }
})();

/* the old tree: every bark point knows where it lies along and across its limb, so it can be lit from any side */
var CAPA = [], CAPB = [], RFN = []; (function () { for (var x = 0; x < W; x++) { CAPA.push(vn(x * 0.16, 4, 90)); CAPB.push(vn(x * 0.2, 7, 91)); for (var i = 0; i < 9; i++) RFN.push(vn(x * 0.5, (i - 1) * 0.7, 81)); } })();
var BK = [], TOP = [], BOT = [], RTOP = [], LEAD = [];
function dyw(x) { var v = clamp((101 - x) / 101, 0, 1.05); return Math.pow(v, 1.25); }
var LIMBS = [
  { p: [[124, 76], [117, 60], [112, 47], [106, 36], [103, 27]], r: [13, 11, 9.5, 8.5, 7], id: 2 },
  { p: [[106, 34], [100, 24], [91, 18.5], [80, 16], [68, 17.5], [56, 22], [44, 27.5], [30, 30.5], [16, 29], [4, 24.5], [-8, 23]], r: [7.5, 6.6, 5.6, 5, 5.2, 4.3, 4.6, 3.7, 3.4, 2.6, 2.4], id: 1 },
  { p: [[104, 30], [103, 19], [97, 10], [94, 3], [90, -8]], r: [7, 4.6, 4.2, 3.4, 3.2], id: 4 },
  { p: [[106, 33], [113, 25], [121, 22.5], [134, 23.5]], r: [6, 4.2, 3.6, 3], id: 3 },
  { p: [[36, 30], [27, 34], [18, 34.8], [9, 38], [4, 37.5]], r: [2.4, 1.7, 1.5, 1.1, 0.8], id: 1 }
];
(function () {
  var best = new Float32Array(N).fill(-9), rec = [], n, L, i, k, x, y;
  function cr(a, b, c, d, t) { return 0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t * t * t); }
  LIMBS.forEach(function (L, li) {
    var P = L.p, m = P.length, s = 0, px = 0, py = 0;
    for (i = 0; i < m - 1; i++) for (k = 0; k < 40; k++) {
      var t = k / 40, a = P[Math.max(0, i - 1)], b = P[i], c = P[i + 1], d = P[Math.min(m - 1, i + 2)], X = cr(a[0], b[0], c[0], d[0], t), Y = cr(a[1], b[1], c[1], d[1], t), X2 = cr(a[0], b[0], c[0], d[0], t + 0.02), Y2 = cr(a[1], b[1], c[1], d[1], t + 0.02), tl = Math.sqrt((X2 - X) * (X2 - X) + (Y2 - Y) * (Y2 - Y)) || 1, tx = (X2 - X) / tl, ty = (Y2 - Y) / tl;
      if (i || k) s += Math.sqrt((X - px) * (X - px) + (Y - py) * (Y - py)); px = X; py = Y;
      var r0 = lerp(L.r[i], L.r[i + 1], t);
      for (y = fl(Y - r0 - 3); y <= Y + r0 + 3; y++) for (x = fl(X - r0 - 3); x <= X + r0 + 3; x++) {
        if (x < 0 || y < 0 || x >= W || y >= H) continue; var dx = x + 0.5 - X, dy = y + 0.5 - Y, al = dx * tx + dy * ty; if (Math.abs(al) > 1.2) continue; var ac = dx * -ty + dy * tx, sd = ac > 0 ? 1 : -1, r = r0 * (1 + (r0 > 2 ? 0.52 : 0.2) * (vn(s * 0.13, sd, li + 20) - 0.42) + (r0 > 2 ? 0.2 : 0) * (vn(s * 0.5, sd, li + 30) - 0.5)), v = ac / r; if (Math.abs(v) > 1) continue;
        n = y * W + x; var dep = (1 - Math.abs(v)) * r - Math.abs(al) * 0.4; if (dep > best[n]) { best[n] = dep; rec[n] = { x: x, y: y, id: L.id, nx: -ty * v, ny: tx * v, s: s + al, v: v, r: r, li: li }; }
      }
    }
  });
  for (x = 0; x < W; x++) { TOP.push(99); BOT.push(-1); RTOP.push(99); }
  for (i = 0; i < N; i++) if (rec[i]) {
    var b = rec[i], g = fbm(b.s * 0.16, b.v * b.r * 0.62, b.li + 40), cr2 = vn(b.s * 0.24, b.v * b.r * 0.8, b.li + 50), li2 = fbm(b.s * 0.12, b.v * 1.2, b.li + 60), o = [b.x, b.y, b.nx, b.ny, g * 1.5, cr2 > 0.76 && b.r > 2.2 && Math.abs(b.v) < 0.85 ? 1 : (li2 > 0.17 && b.r > 3 && b.v * (b.ny * b.v > 0 ? 1 : -1) < 0.5 ? 2 : 0), b.id, dyw(b.x) * (b.id === 1 ? 1 : 0), vn(b.x * 0.4, b.y * 0.4, 92)];
    BK.push(o); if (b.id === 1 && b.li === 1) { TOP[b.x] = Math.min(TOP[b.x], b.y); BOT[b.x] = Math.max(BOT[b.x], b.y); } if (b.id === 3) RTOP[b.x] = Math.min(RTOP[b.x], b.y);
  }
  /* knots: a dark eye with a pale lip */
  [[70, 18, 2.2], [109, 43, 2.8], [42, 28, 1.6]].forEach(function (k) { BK.forEach(function (o) { var d = Math.sqrt((o[0] - k[0]) * (o[0] - k[0]) * 0.6 + (o[1] - k[1]) * (o[1] - k[1])); d += 0.5 * hs(o[0] * 3 + o[1]); if (d < k[2] * 0.62) o[5] = 1; else if (d < k[2]) { o[5] = 0; o[4] = 0.16; } }); });
})();

/* ---- blossom: five petals round a red heart, seen from many sides ---- */
var FLW = [], CUP, CUD, BUD, BAR;
function asc(a, ox, oy, key) { var o = []; a.forEach(function (l, j) { for (var i = 0; i < l.length; i++) if (l.charAt(i) !== '.') o.push([i - ox, j - oy, key.indexOf(l.charAt(i))]); }); return o; }
[[['...ppp...', 'pp.ppp.pp', 'pppspsppp', '.ppycypp.', '..scccs..', '.ppycypp.', 'pppsssppp', 'ppp...ppp', '.s.....s.'], 4, 4],
  [['..pp....', '.pppsppp', '.ppscppp', 'ppycccps', 'pppscysp', '.pspppps', '...ppps.', '...sps..'], 4, 3],
  [['..ppp..', 'ppspspp', 'ppycypp', '.scccs.', '.ppypp.', 'pps.spp', '.s...s.'], 3, 3],
  [['.pp.pp.', '.ppspp.', 'pscycsp', 'ppscspp', 'pppppps', '..ppp..', '..sps..'], 3, 3],
  [['...ppp..', '.psppspp', 'pppyccpp', 'ppscypps', '.sppspp.', '..ss.ss.'], 4, 3],
  [['..pp..', 'ppsspp', 'ppcypp', '.pccp.', 'pps.pp', '.s..s.'], 3, 3],
  [['.pp...', '.pspp.', 'pycspp', 'ppcpps', '.pspp.', '...ss.'], 2, 3],
  [['.pp...pp.', 'ppps.sppp', '.ppycypp.', 'pp.ccc.pp', 'pppycyppp', '.pspppsp.', '...ppp...', '...psp...'], 4, 3]].forEach(function (f) { FLW.push(asc(f[0], f[1], f[2], 'pscy')); });
CUP = asc(['.p.p.', 'ppspp', 'psssp', '.scs.', '..c..'], 2, 3, 'pscy'); CUD = asc(['..c..', '.scs.', 'pspsp', 'pp.pp', '.p...'], 2, 1, 'pscy'); BUD = asc(['.s', 'ps', 'cc'], 1, 1, 'pscy'); BAR = asc(['c.c', '.c.', 'c.y'], 1, 1, 'pscy');
/* twigs: root on the bough, tip, a kink; then the flowers along them [twig, place, sprite] ; negative place: straight on the bark */
var TW = [[90, 13, 85, 1, 1], [86, 12, 90, 5, -1], [71, 14, 73, 9, -1], [121, 30, 125, 36, 0], [60, 23, 58, 31, 1], [98, 13, 103, 10, 1], [99, 9, 102, 5, -1], [123, 21, 126, 11, 1], [57, 21, 60, 15, -1], [48, 24, 50, 20, 1], [33, 28, 31, 25, -1], [20, 27, 15, 20, 1], [9, 25, 3, 20, 1],
  [88, 23, 92, 29, 1], [66, 22, 70, 30, -1], [41, 32, 43, 36, 1], [32, 34, 29, 37, -1], [18, 35, 15, 37, 1], [120, 26, 124, 34, 1], [116, 50, 124, 43, 1], [122, 58, 126, 52, -1]];
var FL = [[0, 1, 0], [0, 0.55, 5], [1, 1, 3], [2, 1, 9], [3, 1, 9], [4, 1, 5], [5, 1, 5], [6, 1, 9], [7, 1, 0], [7, 0.4, 9], [8, 1, 2], [8, 0.4, 9], [9, 1, 3], [10, 1, 5], [10, 0.5, 9], [11, 1, 4], [12, 1, 6], [12, 0.5, 9], [13, 1, 1], [14, 1, 0], [14, 0.4, 9], [15, 1, 4], [16, 1, 3], [16, 0.4, 9], [17, 1, 6], [18, 1, 2], [18, 0.5, 9], [19, 1, 1], [19, 0.5, 5], [20, 1, 6], [20, 0.5, 9],
  [-1, 92, 19, 7], [-1, 66, 21, 4], [-1, 56, 21, 2], [-1, 38, 29, 5], [-1, 29, 33, 5], [-1, 25, 27, 6], [-1, 4, 26, 2], [-1, 84, 20, 6], [-1, 121, 27, 6],
  [-1, 113, 55, 20], [-1, 47, 25, 20], [-1, 12, 28, 21], [-1, 101, 27, 21], [-1, 120, 16, 21]];

/* the same bark points in flat tables, with the way to the sun and to the moon worked out once */
var NB = BK.length, BKX = new Int16Array(NB), BKY = new Int16Array(NB), BKK = new Uint8Array(NB), BKF = new Float32Array(NB * 9);
BK.forEach(function (b, i) { var ax = SX - b[0], ay = SY - b[1], al = Math.sqrt(ax * ax + ay * ay) || 1, cx = MX - b[0], cy = MY - b[1], cl = Math.sqrt(cx * cx + cy * cy) || 1; BKX[i] = b[0]; BKY[i] = b[1]; BKK[i] = b[5]; BKF.set([b[2], b[3], b[4], b[7], ax / al, ay / al, cx / cl, cy / cl, Math.max(0, 1.05 - (Math.abs(ax) + Math.abs(ay)) / 75)], i * 9); });
var PH = new Float32Array(N); for (i9 = 0; i9 < N; i9++) { x9 = i9 % W; y9 = fl(i9 / W); PH[i9] = hs((x9 >> 1) * 3.1 + y9 * 57.7) / (y9 > 48 && y9 < 57 ? 0.6 : 0.34); }
/* the nearest blossoms, close enough to count petals and stamens: open, half open, bud */
var BIG = [];
[[6.6, 0.3, 1], [5.6, 1.1, 0.93], [4.6, 0.3, 0.8], [3.1, 0.3, 0.7]].forEach(function (z, n) {
  var R = z[0], o = [], x, y, r, a, u, e, m, k;
  for (y = -8; y <= 8; y++) for (x = -8; x <= 8; x++) {
    r = Math.sqrt(x * x + y * y * 1.12 / z[2]); a = Math.atan2(y, x) - z[1] + 9 * TAU; u = mod(a, TAU / 5) / (TAU / 5) - 0.5; m = Math.abs(u) * 2;
    e = R * (0.62 + 0.4 * Math.pow(Math.cos(m * PI / 2), 0.55) - (n < 2 && m < 0.14 ? 0.13 : 0)); if (r > e) continue;
    k = r < (n > 1 ? 1.1 : 1.45) ? 2 : (r > 1.8 && m > 0.84) || r < 2.1 || (r > e - 1 && y > 2.5) ? 1 : (n > 2 && y > 0 ? 1 : 0); o.push([x, y, k]);
  }
  if (n < 3) for (k = 0; k < 5; k++) { a = z[1] + TAU / 10 + k * TAU / 5; r = R * 0.42; x = rn(Math.cos(a) * r); y = rn(Math.sin(a) * r); o.push([x, y, 3]);  }
  BIG.push(o);
});
/* ---- cloud masses, cut once: torn edges, flat feet, five tones; one light from above (day, night), one from below (dusk) ---- */
function mass(w, h, env, seed, fx, fy, amp, th) {
  var d = new Float32Array(w * h), o = { w: w, h: h, a: new Uint8Array(w * h), b: new Uint8Array(w * h) }, x, y, i, v;
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) d[y * w + x] = env(x, y) + amp * fbm(x * fx, y * fy, seed);
  function at(x, y) { return d[clamp(y, 0, h - 1) * w + clamp(x, 0, w - 1)]; }
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { i = y * w + x; v = d[i]; if (v <= 0) continue; var r = (at(x + 2, y + 2) - at(x - 2, y - 2)) * 0.9 + (at(x, y + 3) - at(x, y - 3)) * 0.5, e = Math.max(0, 0.34 - v) * 1.5; o.a[i] = 1 + clamp(fl(2.6 + r * 2.4 / amp + e - (y / h - 0.45) * 1.8), 0, 4); if (th) { r = (at(x - 2, y + 2) - at(x + 2, y - 1)) * 1.5; var r2 = (at(x + 2, y + 2) - at(x - 2, y - 1)) * 1.5; o.a[i] = 1 + clamp(fl(1.75 + r2 * 3 / amp + e * 1.1 - (y / h - 0.4) * 1.2), 0, 4); o.b[i] = 1 + clamp(fl(1.5 + r * 2.8 / amp + e * 1.3 + (y / h - 0.45) * 1.2), 0, 4); continue; } o.b[i] = 1 + clamp(fl(1.7 - r * 2.4 / amp + e * 0.7 + (y / h - 0.45) * 2.2), 0, 4); }
  return o;
}
function hump(x, c, r, h) { var u = (x - c) / r; return h * Math.exp(-u * u); }
var CM = {
  par: mass(88, 27, function (x, y) { var t = 21 - hump(x, 30, 14, 14) - hump(x, 53, 17, 9) - hump(x, 74, 9, 3); return Math.min((y - t) / 6, (23.5 - y) / 3, x / 14 - 0.55, (87 - x) / 16 - 0.55) - 0.02; }, 3, 0.085, 0.17, 1.25),
  par2: mass(46, 13, function (x, y) { var t = 9 - hump(x, 30, 9, 6) - hump(x, 14, 8, 2); return Math.min((y - t) / 4, (10.5 - y) / 2.4, x / 10 - 0.5, (45 - x) / 7 - 0.5); }, 9, 0.12, 0.24, 1.1),
  win: mass(120, 11, function (x, y) { return Math.min((3 - Math.abs(y - 5.5 + 2 * Math.sin(x * 0.05))) / 5, x / 24 - 0.7, (119 - x) / 14 - 0.7) - 0.12; }, 12, 0.05, 0.36, 1.3),
  clo: mass(220, 34, function (x, y) { return 0.02 + 0.1 * Math.sin(y * 0.42 + x * 0.012); }, 15, 0.022, 0.2, 1.5),
  rai: mass(220, 24, function (x, y) { return (13 + 4 * Math.sin(x * 0.035 + 1) - y) / 9; }, 18, 0.04, 0.12, 1.3),
  pou: mass(220, 38, function (x, y) { return 0.3 + (18 - y) / 40; }, 21, 0.03, 0.05, 1.1),
  hai: mass(150, 27, function (x, y) { return (2 + 17 * sm(x, 52, 128) + 3 * Math.sin(x * 0.07) - y) / 8; }, 24, 0.07, 0.14, 1.15),
  sle: mass(220, 34, function (x, y) { return 0.12 + 0.16 * Math.sin(x * 0.045 + y * 0.2); }, 27, 0.045, 0.1, 1.3),
  sno: mass(220, 28, function (x, y) { return (15 + 5 * Math.sin(x * 0.028) - y) / 20; }, 30, 0.028, 0.13, 1.1),
  thu: null,
  sto: mass(200, 38, function (x, y) { return (17 + 13 * sm(x, 40, 170) + 3.5 * Math.sin(x * 0.06) - y) / 9; }, 36, 0.05, 0.11, 1.35)
};
/* the light inside runs unevenly from billow to billow */
function cld(M, X, Y, A, B, ub, a) {
  X = rn(X); Y = rn(Y); var w = M.w, y, x, i, j, c = [0], t, x0 = Math.max(0, -X), x1 = Math.min(w, W - X), y1 = Math.min(M.h, HOR - Y); if (a <= 0.01) return;
  for (t = 0; t < 5; t++) c.push(A[t]); var m = ub > 0.5 ? M.b : M.a; if (ub > 0.02 && ub < 0.98) { soft(M, X, Y, A, B, ub, a); return; } if (ub > 0.5) for (t = 0; t < 5; t++) c[t + 1] = B[t];
  for (y = Math.max(0, -Y); y < y1; y++) for (x = x0; x < x1; x++) { t = m[y * w + x]; if (!t) continue; t = c[t]; j = ((y + Y) * W + x + X) * 3; if (a > 0.99) { F[j] = t[0]; F[j + 1] = t[1]; F[j + 2] = t[2]; } else { F[j] += (t[0] - F[j]) * a; F[j + 1] += (t[1] - F[j + 1]) * a; F[j + 2] += (t[2] - F[j + 2]) * a; } }
}
function soft(M, X, Y, A, B, ub, a) { var w = M.w, y, x, i, u, v; for (y = 0; y < M.h; y++) if (y + Y >= 0 && y + Y < HOR) for (x = Math.max(0, -X); x < Math.min(w, W - X); x++) { i = y * w + x; if (M.a[i]) { u = A[M.a[i] - 1]; v = B[M.b[i] - 1]; q(x + X, y + Y, [lerp(u[0], v[0], ub), lerp(u[1], v[1], ub), lerp(u[2], v[2], ub)], a); } } }

/* ---- two small neighbours of the tree: a white-eye by day, an owl by night ---- */
var FIRE = [255, 160, 74], INKC = C('#30203c'), RED = C('#e04c3c'), WHT = C('#fcf8f0');
var BIRDS = ['sip sing sit sit puff puff - sit puff sip sit -'.split(' '), 'sing sip sit puff sing puff - sit puff puff sit -'.split(' '), 'owl owl owl owl owl - - owl - owl owl -'.split(' ')];
var BIRDC = rgb({ g: '#8cb848', d: '#5c8838', y: '#fcdc58', w: '#fcf8ec', k: '#302840', b: '#605868', l: '#706080' });
var BIRD = {
  sit: ['..ggg.....', '.wkwgg....', 'bwwwggg...', '.yyggggg..', '.wyyggggd.', '..wwwggddd', '...ww...dd', '...l.l....'],
  dip: ['..........', '.....ggg..', '..gggggggd', '.wkwggggdd', 'bwwwgggg.d', '.yyyywww..', '...www....', '...l.l....'],
  sing: ['..ggg.....', 'bwkwgg....', '.wwwggg...', 'byyggggg..', '.wyyggggd.', '..wwwggddd', '...ww...dd', '...l.l....'],
  puff: ['..........', '...gggg...', '..wkwggg..', '.bwwwgggg.', '.yyyyggggd', '.wwyygggdd', '.wwwwwgg..', '...l.l....'],
  up: ['.....dd...', '.....ddd..', '..gg.ddd..', '.wkwggdd..', 'bwwggggg..', '.yyyggggdd', '..wwww..dd', '..........'],
  dn: ['..........', '..ggg.....', '.wkwggg...', 'bwwggggg..', '.yyydddgdd', '..wwddd.dd', '....ddd...', '....dd....']
};
var OWLC = rgb({ b: '#a08098', d: '#6c5478', w: '#e8d8d4', y: '#fcd850', k: '#20182c', o: '#f0a850' });
var OWL = { a: ['b.......b', 'bbb...bbb', 'bbwwbwwbb', 'bwykwykwb', 'bwyywyywb', '.bwwowwb.', 'dbwdwdwbd', 'ddwwdwwdd', 'ddwdwdwdd', '.ddwwwdd.', '..o.d.o..'], b: ['b.......b', 'bbb...bbb', 'bbwwbwwbb', 'bwwwwwwwb', 'bwkkwkkwb', '.bwwowwb.', 'dbwdwdwbd', 'ddwwdwwdd', 'ddwdwdwdd', '.ddwwwdd.', '..o.d.o..'], l: ['b......b.', 'bbb...bb.', 'bwwbwwbbb', 'wykwykwbb', 'wyywyywbb', '.wwowwbb.', 'dbwdwdwbd', 'ddwwdwwdd', 'ddwdwdwdd', '.ddwwwdd.', '..o.d.o..'] };

/* ---- everything below draws one frame; these names are set afresh from c.st at the top of each frame ---- */
var S, P, w, g, r, t, dt, pg, T3, wd, wu, wn, SC, sunV, moonV, dark, GL = [], ik, foam, snow, low, WF, LFX, mem = {};
function by(A) { for (var z = 0, i = 0; i < 12; i++) z += A[i] * w[i]; return z; }
function to(key, v, sp) { S[key] += clamp(v - S[key], -sp * dt, sp * dt); return S[key]; }
function tone(c, L) { var A = clamp(dark - (L || 0), 0, 0.8), id = c[0] * 65536 + c[1] * 256 + c[2] + '|' + rn(A * 20), m = mem[id]; return m || (mem[id] = mx(c, mx(ik, P.bd, 0.35), A)); }
function amb(x) { var a = 0, d; d = Math.abs(x - 8); if (d < 16) a += 0.35 * S.lamp[0] * (1 - d / 16); d = Math.abs(x - 84); if (d < 26) a += 0.4 * S.lamp[2] * (1 - d / 26); return a; }
function shade(x, y) { return w[1] < 0.02 ? 0 : w[1] * sm(Math.sin((x + (y - 34) * 0.8 - S.cs) * TAU / 124) + 0.16 * Math.sin((x - S.cs) * 0.31 + y * 0.5) + 0.14 * Math.sin((x - S.cs) * 0.17 - y * 0.37), -0.1, 0.16); }

function sky() {
  var bg = S.bg, i, x, y, u, i3, a, ST = [[0, P.s0], [9, P.s1], [18, P.s2], [27, P.s3], [HOR, P.s4]];
  for (y = 0, i = 0; y <= HOR; y++) { while (i < 3 && y >= ST[i + 1][0]) i++; bg[y] = mx(ST[i][1], ST[i + 1][1], (y - ST[i][0]) / (ST[i + 1][0] - ST[i][0])); }
  for (y = 0; y <= HOR; y++) for (u = bg[y], i3 = y * W * 3, x = i3 + W * 3; i3 < x; i3 += 3) { F[i3] = u[0]; F[i3 + 1] = u[1]; F[i3 + 2] = u[2]; }
  a = wn * by([1, 0.7, 0.9, 0, 0, 0, 0, 0.7, 0, 0, 0.25, 0]); if (a > 0.03) for (i = 0; i < 30; i++) { x = fl(hs(i * 3.1) * 128); y = fl(hs(i * 7.7) * 27); if ((x - MX) * (x - MX) + (y - MY) * (y - MY) > 90) q(x, y, snow, a * (0.3 + 0.4 * hs(i)) * (0.85 + 0.15 * Math.sin(t * 0.7 + i * 2))); }
  if (T3 !== 0 || wd < 0.5) S.sun += clamp((([-20, SY, 46][T3]) - S.sun) * 0.5, -5, 5) * dt; else S.sun = -20; S.moon += clamp(([-14, -14, MY][T3] - S.moon) * 0.5, -4, 4) * dt;
  if ((sunV * (1 - sm(w[10], 0, 0.5))) > 0.02 && S.sun < 42) { a = Math.min(1, (sunV * (1 - sm(w[10], 0, 0.5))) * 1.3); glo(SX, S.sun, 34, low, 0.42 * a); dsc(SX + 0.5, S.sun, 6.6, mx(low, [255, 120, 60], 0.3), 0.55 * a); dsc(SX + 0.5, S.sun, 5, mx(low, [255, 252, 232], 0.65), a); }
  if ((moonV * (1 - sm(w[10], 0, 0.5))) > 0.02 && S.moon > -8) { y = S.moon; glo(MX, y, 24, P.s4, 0.45 * (moonV * (1 - sm(w[10], 0, 0.5)))); dsc(MX, y, 5.6, [252, 246, 224], Math.min(1, (moonV * (1 - sm(w[10], 0, 0.5))) * 1.6)); bar(MX - 3, y - 2, 3, 1, [226, 220, 206], (moonV * (1 - sm(w[10], 0, 0.5)))); bar(MX, y + 1, 3, 2, [228, 222, 208], (moonV * (1 - sm(w[10], 0, 0.5)))); }
  clouds(bg);
}
function clouds(bg) {
  var k0, X, i, a, D = 36 + 36 * Math.sin(S.cx * 0.012), wt = mx(snow, [255, 255, 255], 0.5), sd = mx(P.s0, P.hill, 0.3), warm = mx(low, [255, 120, 80], 0.35), A, B;
  A = [mx(P.s1, P.s0, 0.35), mx(wt, P.s1, 0.62), mx(wt, P.s1, 0.36), mx(wt, P.s2, 0.14), wt]; B = [mx(P.s0, P.s1, 0.5), mx(P.s0, warm, 0.3), mx(P.s1, warm, 0.55), mx(warm, low, 0.5), mx(low, wt, 0.4)];
  if (wn > 0.5) A = [mx(P.s0, P.s1, 0.6), P.s1, mx(P.s1, P.s2, 0.6), mx(P.s2, P.s4, 0.4), mx(P.s3, P.s4, 0.7)];
  k0 = sm(w[1], 0.02, 0.85); if (k0 > 0.01) { var B2 = [mx(P.s1, warm, 0.3), mx(P.s2, warm, 0.4), mx(warm, low, 0.25), mx(low, wt, 0.2), mx(low, wt, 0.6)]; X = mod(S.cx * 0.8 + 96, 216) - 88; cld(CM.par, X + (1 - k0) * 150, 0, A, B2, wu, 1); X = mod(S.cx * 0.8 + 210, 216) - 60; cld(CM.par2, X - (1 - k0) * 170, 13, A, B2, wu, 1); }
  k0 = sm(w[2], 0.02, 0.8); if (k0 > 0.01) for (i = 0; i < 3; i++) { X = 128 - mod(S.cx * (1.7 + i * 0.22) + i * 95 + 30, 260); cld(CM.win, X + (1 - k0) * 190, [2, 11, 20][i], A, B, wu, 0.8); }
  k0 = Math.max(w[3], 0); if (k0 > 0.02) { A = [P.s0, mx(P.s0, P.s1, 0.5), mx(P.s1, P.s2, 0.6), mx(P.s2, P.s3, 0.5), P.s3]; B = [P.s0, mx(P.s0, P.s1, 0.7), P.s1, mx(P.s2, warm, 0.15), mx(P.s3, warm, 0.35)]; cld(CM.clo, -D, 0, A, B, wu, 0.75 * k0); if (wu > 0.02) for (i = 28; i < 34; i++) bar(24 + Math.abs(i - 30) * 6, i, 66 - Math.abs(i - 31) * 13, 1, warm, [0.3, 0.7, 0.9, 0.9, 0.6, 0.3][i - 28] * k0 * wu); }
  k0 = sm(w[5], 0.02, 0.85); if (k0 > 0.01) { A = [mx(P.s0, P.bd, 0.35), mx(P.s0, P.bd, 0.15), P.s0, mx(P.s0, P.s1, 0.45), mx(P.s0, P.s1, 0.9)]; cld(CM.rai, -D, -26 * (1 - k0), A, A, wu, 1); }
  k0 = w[6]; if (k0 > 0.02) { A = [mx(P.s0, P.bd, 0.25), P.s0, mx(P.s0, P.s1, 0.5), P.s1, mx(P.s1, P.s2, 0.6)]; cld(CM.pou, -D, 0, A, A, wu, 0.8 * k0); }
  k0 = sm(w[7], 0.02, 0.85); if (k0 > 0.01) { a = mx(P.s0, P.s2, 0.15); A = [mx(P.s0, P.wa2, 0.5), mx(a, P.wa2, 0.2), mx(P.s1, P.s0, 0.4), mx(P.s2, wt, 0.3), wt]; B = [mx(P.s0, P.wa2, 0.5), P.s0, mx(P.s1, P.s0, 0.3), mx(P.s2, warm, 0.4), mx(low, wt, 0.3)]; cld(CM.hai, -22 + 5 * Math.sin(S.cx * 0.02), -30 * (1 - k0), A, B, wu, 1); }
  k0 = w[8]; if (k0 > 0.02) { A = [mx(P.s0, P.bd, 0.18), P.s0, mx(P.s0, P.s1, 0.6), mx(P.s1, P.s2, 0.5), P.s2]; cld(CM.sle, -D, 0, A, A, wu, 0.7 * k0); }
  k0 = w[9]; if (k0 > 0.02) { A = [P.s0, mx(P.s0, P.s1, 0.4), mx(P.s0, P.s1, 0.8), mx(P.s1, P.s2, 0.6), P.s2]; B = [P.s0, mx(P.s0, P.s1, 0.5), P.s1, mx(P.s2, P.s3, 0.5), mx(P.s3, P.s4, 0.4)]; cld(CM.sno, -D, 0, A, B, wu, 0.85 * k0); }
  /* lightning: the shared storm */
  var sf = S.sfr || (S.sfr = STORMF.make({ id: 'plumgarden', x0: 0, x1: 128, y1: HOR + 1, top: 2, base: 18, ground: HOR - 2, size: 'small', designs: 'A', free: [6, 46], light: 1, from: -1, levels: 5, haze: 0, tint: 0.4 })); STORMF.step(sf, w[10], t); S.fa = sf.flash;
  if (sf.on) {
    a = mx(P.s0, P.bd, 0.35); A = [mx(a, P.hill, 0.15), mx(a, P.s1, 0.3), mx(P.s1, wt, 0.2), mx(P.s2, wt, 0.42), mx(wt, low, 0.3)]; B = [mx(P.s0, P.bd, 0.3), mx(P.s0, P.s1, 0.7), mx(P.s1, P.s2, 0.75), mx(P.s3, P.s2, 0.25), mx(P.s4, low, 0.4)]; if (wn > 0.5) A = [mx(P.s0, P.bd, 0.45), mx(P.s0, P.s1, 0.75), mx(P.s1, P.s2, 0.45), mx(P.s2, snow, 0.32), mx(P.s2, snow, 0.68)];
    STORMF.draw(S.sfr, F, W, H, [wd, wu, wn], [P.s0, P.s2], A.map(function (c, i) { return mx(c, B[i], wu); }), null);
  }
  k0 = sm(w[11], 0.02, 0.9); if (k0 > 0.01) { A = [mx(P.s0, ik, 0.35), mx(P.s0, ik, 0.12), P.s0, mx(P.s0, P.s1, 0.6), mx(P.s1, P.s2, 0.3)]; B = [mx(P.s0, ik, 0.3), P.s0, mx(P.s0, P.s1, 0.6), mx(P.s1, P.s3, 0.25), mx(P.s2, P.s3, 0.45)]; cld(CM.sto, -34 + 30 * Math.sin(S.cx * 0.01), -40 * (1 - k0), A, B, wu, 1); }
  a = S.wr && T3 === 0 && pg < 4 && S.bt > 14 && S.bt < 95 ? 1 : 0; S.bow = clamp(S.bow + (a ? dt / 6 : -dt / 10), 0, 1);
  if (S.bow > 0) { var RB = [[240, 90, 80], [250, 180, 80], [250, 236, 120], [110, 200, 130], [90, 150, 230], [150, 110, 210]], x, y, u; for (y = 6; y < HOR; y++) for (x = 0; x < 80; x++) { u = 38.5 - Math.sqrt((x - 36) * (x - 36) + (y - 50) * (y - 50)); if (u >= 0 && u < 7.2) q(x, y, RB[Math.min(5, fl(u / 1.2))], (y < 18 && x < 62 ? 0.36 : 0.5) * sm(S.bow, 0, 1)); } }
}
function veil(y0, y1, a, c) { if (a < 0.02) return; for (var y = y0; y < y1; y++) for (var x = 0, i = y * W * 3; x < W; x++, i += 3) { var v = Math.min(0.97, a * (1 - 0.3 * S.fgx[x])); F[i] += (c[0] - F[i]) * v; F[i + 1] += (c[1] - F[i + 1]) * v; F[i + 2] += (c[2] - F[i + 2]) * v; } }
function wisps(ys, a, c, sp) { if (a < 0.02) return; for (var i = 0; i < ys.length; i++) { var X = mod(hs(i * 3 + ys[0]) * 230 + t * (sp + i * 0.5), 236) - 90; for (var j = 0; j < 4; j++) for (var x = Math.max(0, fl(X)); x < Math.min(W, X + 90); x++) q(x, ys[i] + j, c, Math.sin((x - X) / 90 * PI) * [0.35, 0.8, 0.8, 0.35][j] * a); } }


function garden() {
  var i, m, x, y, n, c, bg = S.bg, hz = by([0.1, 0.05, 0.02, 0.14, 0.86, 0.35, 0.62, 0.05, 0.36, 0.12, 0.12, 0.25]), hc = mx(P.hill, bg[31], hz), o1 = mx(mx(P.pe, P.s4, 0.25), P.pe2, 0.22), o2 = mx(P.pe2, P.hill, 0.35), o3 = mx(P.hill, P.bd, 0.5);
  o1 = mx(o1, bg[33], hz * 0.8); o2 = mx(o2, bg[33], hz * 0.8); o3 = mx(o3, bg[34], hz * 0.8); if (wn > 0) { o1 = mx(o1, P.hill, 0.35 * wn); o2 = mx(o2, P.hill, 0.3 * wn); } if (S.sn > 0.02) { hc = mx(hc, snow, 0.5 * S.sn); o1 = mx(o1, snow, 0.55 * S.sn); }
  for (x = 0; x < W; x++) for (y = HIL[x]; y < HOR; y++) q(x, y, hc);
  ground();
  for (i = 0; i < ORC.length; i++) { m = ORC[i]; q(m[0], m[1], m[2] === 0 ? o1 : m[2] === 1 ? o2 : o3); }
}
function ground() {
  var x, y, i, i3, k, c, d, lv = S.lvl, sn = S.sn * 1.03, ice = S.ice * 0.62, pile = S.pile * 0.2, n = 0, R0 = P.lawn, R1 = P.law2, R2 = P.path, R3 = mx(P.path, P.law2, 0.34), sn2 = mx(snow, P.s1, 0.2), sl = mx(snow, P.path, 0.32), sl2 = mx(snow, P.wa2, 0.42), bank = mx(P.law2, P.bd, 0.35), cols = [R0, R1, R2, R3], wt = S.wet * 0.22, ro, gr, fz = -S.frz * 10, ic = mx(snow, P.wat, 0.6), ic2 = mx(snow, P.wat, 0.8), fd = mx(P.wat, P.s2, 0.35), z;
  if (wt > 0.01) cols = cols.map(function (c) { return mx(c, P.wa2, wt); });
  for (y = HOR; y < H; y++) {
    ro = mx(mx(P.wat, P.s3, 0.25), P.wa2, sm(y, 41, 60)); gr = y < 42 ? 0.35 * (1 - (y - HOR) / 5) : 0;
    for (x = 0, i = y * W, i3 = i * 3; x < W; x++, i++, i3 += 3) {
      d = GF[i];
      if (d < 0) { c = ro; if (d > fz) { z = SF[i] + (d - fz) * 0.03; c = S.sn > 0.3 ? (z > 0.56 ? ic2 : z > 0.36 ? ic : sn2) : (z > 0.5 ? ic2 : ic); if (d < fz + 0.9) c = ic2; } }
      else if (d < lv) c = fd;
      else { k = GK[i]; c = cols[k]; if (k < 2 && d < 3.7 && lv < 2.2) c = bank; if (SF[i] < sn) c = SF[i] > sn - 0.1 || SF[i] > 0.7 || (k === 3 && S.sn > 0.9) ? sn2 : snow; else if (SF[i] < ice) c = SF[i] > ice - 0.07 ? sl2 : sl; if (pile > 0 && (PH[i] < pile || SF[i] < pile * 1.1)) c = snow; }
      if (gr > 0) { F[i3] = c[0] + (P.hill[0] - c[0]) * gr; F[i3 + 1] = c[1] + (P.hill[1] - c[1]) * gr; F[i3 + 2] = c[2] + (P.hill[2] - c[2]) * gr; } else { F[i3] = c[0]; F[i3 + 1] = c[1]; F[i3 + 2] = c[2]; }
    }
  }
  mirror(); water(); floats();
  c = mx(P.pe2, P.pe, 0.45); d = mx(P.pe, P.pe2, 0.12); for (i = 0; i < S.ly.length; i++) { k = S.ly[i]; if (k[2] && GF[k[1] * W + k[0]] > Math.max(lv, 0)) { q(k[0], k[1], i % 3 ? c : d); if (i % 2) q(k[0] + 1, k[1], i % 3 ? c : d); } }
}
/* open water only: neither land nor ice */
function inw(x, y) { x = rn(x); y = rn(y); if (x < 0 || x >= W || y < HOR || y >= H) return false; var d = GF[y * W + x]; return d < 0 ? d <= -S.frz * 10 : d < S.lvl; }
function wq(x, y, c, a) { if (inw(x, y)) q(x, y, c, a); }
function wbar(x, y, l, c, a) { x = rn(x); for (var i = 0; i < l; i++) wq(x + i, y, c, a); }
/* the pond gives back the hill, the bough with its flowers, and the lit windows, broken into moving strips */
function mirror() {
  var a = by([1, 0.9, 0.35, 0.8, 0.3, 0.45, 0.12, 0.55, 0.45, 0.8, 1, 0.12]), x, y, i, f, y0, h, s, c = mx(P.bm, P.wa2, 0.35), hc = mx(P.hill, P.wat, 0.25), pk = mx(P.pe2, P.pe, 0.5), am = 0.6 + 1.2 * WF, sh = [], bw = rn(S.bo * 0.5);
  if (a < 0.05) return; for (y = 0; y < H; y++) sh.push(rn(am * Math.sin(y * 1.7 + t * (1.1 + 2 * WF))));
  for (x = 0; x < 60; x++) { h = (37 - HIL[x]) * 0.5; for (y = 42; y < 42 + h; y++) wq(x + sh[y], y, hc, 0.42 * a); }
  for (x = 0; x < 92; x++) { if (BOT[x] < 0) continue; y0 = 49 + rn((34 - BOT[x]) * 0.42) - bw; h = 2 + rn((BOT[x] - TOP[x]) * 0.42); for (y = y0; y < y0 + h; y++) wq(x + sh[y], y, c, 0.5 * a); }
  for (i = 0; i < FL.length; i++) { f = FL[i]; s = f[0] < 0 ? f : TW[f[0]]; x = f[0] < 0 ? f[1] : s[2]; if (x > 92 || S.fo[i] < 1.5 || f[1] === 0.4 || f[1] === 0.25) continue; y = 48 + rn((36 - (f[0] < 0 ? f[2] : s[3])) * 0.42) - bw; wbar(x - 1 + sh[y], y, 4, pk, 0.3 * a); }
  h = S.lamp[2] * (1 - 0.8 * wd); if (h > 0.05) for (y = 51; y < 58; y++) { wbar(69 + sh[y], y, 3, [255, 176, 92], 0.6 * h * (1 - (y - 51) / 9)); if (y % 2) wbar(75 + sh[y] * 2, y, 9 - (y - 51), [255, 206, 124], 0.5 * h); }
}
function water() {
  var i, x, y, u, l, v, a, chop = Math.max(g[2] * 0.7, g[11], g[6] * 0.3), j;
  if (sunV > 0.04) for (y = 42; y < 59; y++) { l = 5 + (y - 41) * 0.5 + 2.2 * Math.sin(y * 2.1 + t * 1.5); wbar(SX - 1 + rn(1.2 * Math.sin(y * 0.9 + t)) - l / 2, y, l, mx(low, [255, 250, 226], 0.4), (0.95 - 0.02 * (y - 39)) * Math.min(1, sunV * 1.1)); }
  if (moonV > 0.04) for (y = 47; y < 59; y++) { l = 7 + 2.4 * Math.sin(y * 2.1 + t * 1.4) - Math.abs(y - 53) * 0.5; wbar(MX + rn(1.4 * Math.sin(y * 0.9 + t)) - l / 2, y, l, [248, 242, 218], 0.8 * moonV); }
  if (S.lamp[0] > 0.05) for (y = 52; y < 58; y++) if (Math.sin(y * 1.7 - t * 1.1) > -0.3) wbar(7 + rn(Math.sin(y * 1.2 + t)), y, 3, [255, 184, 92], 0.5 * S.lamp[0] * (1 - wd));
  if (S.fa > 0.03) for (y = 43; y < 57; y += 2) wbar(22 + rn(2 * Math.sin(y + t)), y, 18 - Math.abs(y - 49), [255, 240, 206], 0.4 * S.fa);
  for (i = 0; i < 7; i++) { x = mod(hs(i) * 100 - t * (0.8 + 3 * chop) * (1 + hs(i * 3)), 100) - 6; y = 43 + (i * 5) % 14; wbar(x, y, 4 + hs(i * 5) * 9, mx(foam, P.wat, 0.4), 0.5 * (1 - 0.7 * w[4])); }
  /* gust waves: a pale lip over a dark face */
  if (chop > 0.1) for (i = 0; i < 14; i++) { u = (t * 0.42 + hs(i) * 9) % 1; l = fl(t * 0.42 + hs(i) * 9); y = 43 + rn(hs(i * 5.3 + l * 3.1) * 13); x = 6 + hs(i * 7.3 + l * 2.1) * 78 - u * 9; v = Math.sin(u * PI) * chop * (3 + (y - 42) * 0.22); wbar(x - v, y, v * 2, foam, 0.95); wbar(x - v + 1, y + 1, v * 2, P.wa2, 0.8); if (v > 2.4) wbar(x - v, y - 1, v, foam, 0.95); }
  a = Math.max(r[5], r[11] * 0.7, r[8] * 0.4); for (i = 0; i < a * 17; i++) { u = (t * 0.9 + i * 0.618) % 1; l = fl(t * 0.9 + i * 0.618); x = hs(i * 7.31 + l * 2.17) * 92; y = 43 + hs(i * 3.77 + l * 5.13) * 18; v = 1 + u * 3.4; for (j = 0; j < 14; j++) wq(x + Math.cos(j * 0.449) * v, y + Math.sin(j * 0.449) * v * 0.36, foam, 0.85 * (1 - u)); }
  a = Math.max(r[6], r[7] * 0.45); for (i = 0; i < a * 40; i++) { u = (t * 1.7 + i * 0.618) % 1; l = fl(t * 1.7 + i * 0.618); if (u > 0.7) continue; x = rn(hs(i * 7.31 + l * 2.17) * 126); y = rn(42 + hs(i * 3.77 + l * 5.13) * 20); if (!inw(x, y)) continue; v = u < 0.35 ? 1 : 2; q(x - v, y - v, foam, 0.8); q(x + v, y - v, foam, 0.8); bar(x - 1, y, 3, 1, foam, 0.6); }
  /* rings: where the bamboo's water runs in, and where a load of petals comes down */
  for (i = 0; i < S.rg.length; i++) { u = S.rg[i]; u[2] += dt; if (u[2] > 3.4) { S.rg.splice(i, 1); i--; continue; } for (l = 0; l < 2; l++) { v = (u[2] - l * 0.5) * 4; if (v > 0.5) for (j = 0; j < 26; j++) wq(u[0] + Math.cos(j * 0.242) * v, u[1] + Math.sin(j * 0.242) * v * 0.34, foam, 0.9 * (1 - u[2] / 3.4)); } }
}
/* petals that came down on the pond ride a slow eddy, close up into a pink raft, open again */
function floats() {
  var A = S.fp, i, p, x, y, R, a, cap = rn(by([56, 48, 34, 60, 44, 30, 12, 34, 16, 5, 54, 14])), br = 1 + 0.12 * Math.sin(t * 0.21), c1 = mx(P.pe, P.pe2, 0.12), c2 = mx(P.pe2, P.pe, 0.45), ru = Math.max(w[11], w[6] * 0.8, w[2] * 0.35);
  S.ea += dt * (0.13 + 0.3 * S.gu * w[2] + 0.5 * w[11] + 0.3 * w[6]); S.fe += dt; if (S.fe > 0.45) { S.fe = 0; if (A.length > cap) A.shift(); }
  for (i = 0; i < A.length; i++) {
    p = A[i]; a = p[1] * 0.16 + (p[2] < 0.5 ? 0 : PI); p[0] += clamp(mod(a - p[0] + PI, TAU) - PI, -0.12, 0.12) * dt; a = p[0] - S.ea + (p[3] - 0.5) * (0.35 + 2.4 * ru); R = p[1] * br;
    x = rn(ECX + Math.cos(a) * R - 5 * g[2] * S.gu); y = rn(ECY + Math.sin(a) * R * 0.23 + (p[3] - 0.5) * 1.2); wbar(x, y, p[3] > 0.5 ? 3 : 2, c1); if (p[3] > 0.3) wbar(x + 1, y + 1, p[3] > 0.7 ? 2 : 1, c2);
  }
}
function toPond(x, y) { var u = x - ECX, v = (y - ECY) / 0.23, R = clamp(Math.sqrt(u * u + v * v), 2, 32), a = Math.atan2(v, u) + S.ea, b = mod(a - R * 0.16 + PI / 2, TAU) < PI ? 0 : 1; S.fp.push([mod(a + PI, TAU) - PI, R, b, hs(S.pn * 3.3)]); if (S.fp.length > 62) S.fp.shift(); }
/* ---- plank bridge in four turns, stepping stones, stone lantern, the bamboo that knocks ---- */
var BR = [[39, 57, 42, 2, 39], [25, 44, 46, 2, 25], [11, 31, 50, 2, 11], [-3, 17, 54, 3, 0]], ST = [[58, 57.6, 5, 1.7], [64, 55, 4.2, 1.4], [68, 52.8, 3.4, 1.2]];
function bridge() {
  var n, b, x, y, h, U = Math.max(sunV * 0.45, moonV * 0.2), wd1 = mx(tone([226, 200, 178], 0.12), sunV > 0.05 ? low : snow, U), lt = tone([246, 226, 200], 0.2), dk = tone([112, 88, 116], 0), md = mx(wd1, dk, 0.35), sn2 = mx(snow, P.s1, 0.25), sl = mx(snow, P.path, 0.3), up = rn(clamp((S.lvl - 2) * 0.3, 0, 2)), i, x1, L = Math.max(sunV * 0.7, moonV * 0.5), e, w1;
  for (n = 0; n < 4; n++) {
    b = BR[n]; x1 = b[1]; h = b[3]; y = b[2]; w1 = n ? 2 : 1; e = mx(lt, sunV > 0.05 ? low : snow, L);
    for (i = 1; i < 3; i++) { x = rn(lerp(b[0] + 1, x1 - 1 - w1, i / 2)); bar(x, y + h + 1, w1, 1 + n - up, dk); for (var j = 0; j < 3; j++) wbar(x + rn(Math.sin(t * 1.3 + j * 2 + n)), y + h + 2 + n - up + j, w1, dk, 0.4 - j * 0.1); }
    wbar(b[0], y + h + 1, x1 - b[0], P.wa2, 0.6);
    /* the turn: short planks laid towards the eye */
    if (n < 3) { bar(b[4], y, 5, BR[n + 1][2] - y, wd1); bar(b[4] + 5, y + h, 1, BR[n + 1][2] - y - h, dk); bar(b[4], y + 2, 5, 1, md); if (S.sn > 0.02) for (x = b[4]; x < b[4] + 5; x++) if (RFN[x * 9 + n] < S.sn * 1.35 - 0.1) bar(x, y, 1, BR[n + 1][2] - y, snow); }
    bar(b[0], y, x1 - b[0], h, wd1); bar(b[0], y, x1 - b[0], 1, e); bar(n < 3 ? b[4] + 5 : b[0], y + h, x1 - (n < 3 ? b[4] + 5 : b[0]), 1, dk); if (h > 1) for (x = b[0] + 4; x < x1; x += 5) bar(x, y + 1, 1, h - 1, md);
    if (S.sn > 0.02 || S.ice > 0.05 || S.pile > 0.05 || S.pet > 0.05) for (x = Math.max(0, b[0]); x < x1; x++) {
      i = RFN[x * 9 + n]; if (i < S.sn * 1.35 - 0.1) { bar(x, y, 1, h, i > S.sn * 1.35 - 0.24 ? sn2 : snow); if (S.sn > 0.7 && x > b[0] && x < x1 - 1) q(x, y - 1, snow); }
      else if (i < S.ice * 0.62) bar(x, y, 1, h > 1 && i > 0.4 ? 1 : h, sl); else if (hs(x * 3.7 + n) < S.pile * 0.5) q(x, y - (x % 3 ? 0 : 1), snow); else if (hs(x * 5.9 + n * 3) < S.pet * 0.2) q(x, y + (x % h), x % 2 ? P.pe : P.pe2);
    }
    if (up > 1) for (x = Math.max(0, b[0]); x < x1; x++) if (Math.sin(x * 0.5 + t * 3 + n * 2) > 0.1) q(x, y + h - (Math.sin(x * 0.23 - t * 2) > 0.5 ? 1 : 0), foam, 0.85);
  }
}
function stones() {
  var n, s, y, x, h, l, c = tone([188, 184, 200], amb(66)), d = tone([128, 124, 152], amb(66)), z = clamp(1.7 - S.lvl * 0.2, 0, 2), sh = mx(snow, P.s1, 0.25);
  for (n = 0; n < 3; n++) { s = ST[n]; wbar(s[0] - s[2], s[1] + 1.8, 2 * s[2] + 1, P.wa2, 0.55); if (z > 0.35) { for (y = -2; y <= 1; y++) { h = s[2] * Math.sqrt(Math.max(0, 1 - y * y / (s[3] * s[3] + 1.2))); bar(s[0] - h, s[1] + y - z + 1, 2 * h, 1, y > 0 ? d : S.sn > 0.45 && y < 1 ? snow : S.ice > 0.4 && y < 0 ? mx(snow, P.path, 0.3) : y < -1 ? mx(c, snow, 0.25) : c); } if (S.wet > 0.3) bar(s[0] - 1, s[1] - z, 3, 1, foam, 0.5 * S.wet); if (S.sn > 0.7) bar(s[0] - s[2] * 0.7, s[1] - z - 2, s[2] * 1.4, 1, snow); if (S.pile > 0.3) for (x = 0; x < 4; x++) q(s[0] - 3 + x * 2, s[1] - z - x % 2, snow); }
    l = z < 1.3 ? 1 : 0; if (l) for (x = -s[2]; x <= s[2]; x++) if (Math.sin(x * 1.3 + t * 4 + n) > -0.2) wq(s[0] + x, s[1] + 1, foam, 0.8); }
}
function lantern() {
  var a = S.lamp[0], c = tone(mx([196, 194, 206], P.hill, 0.2), amb(8)), d = tone(mx([134, 132, 158], P.hill, 0.2), amb(8)), pt;
  bar(4, 49, 9, 1, tone([120, 152, 104], 0.1)); bar(5, 48, 7, 2, d); bar(5, 48, 4, 1, c); bar(7, 43, 3, 5, c); bar(9, 43, 1, 5, d); bar(5, 42, 7, 1, c); bar(5, 43, 7, 1, d); bar(6, 39, 5, 3, d); pt = mx(mx(ik, P.hill, 0.3), [255, 220, 130], a * (0.92 + 0.08 * Math.sin(t * 2.1))); bar(7, 39, 3, 3, pt); bar(3, 38, 11, 1, d); bar(4, 37, 9, 1, c); bar(6, 36, 5, 1, c); bar(8, 34, 1, 2, c);
  if (S.sn > 0.3) { bar(4, 36, 9, 1, snow); if (S.sn > 0.7) bar(5, 35, 7, 1, snow); bar(3, 37, 11, 1, mx(snow, P.s1, 0.2)); bar(4, 48, 9, 1, snow); } if (S.ice > 0.4) { bar(5, 36, 6, 1, mx(snow, P.path, 0.3)); bar(4, 39, 1, 2, foam); bar(12, 39, 1, 3, foam); } if (S.pile > 0.4) { q(5, 36, snow); q(11, 36, snow); q(7, 35, snow); q(6, 47, snow); }
  if (a > 0.02) GL.push([8, 40, 13, FIRE, 0.55 * a * (1 - 0.6 * wd)]);
}
/* water fills the bamboo, it tips, pours into the basin, swings back and knocks on its stone */
var SHX = 90, SHY = 55;
function knocker() {
  var s = S.kn, rate = by([0.12, 0.12, 0.13, 0.11, 0.12, 0.2, 0.5, 0.13, 0.07, 0.1, 0.1, 0.36]) * clamp(1 - S.sn * 1.4, 0, 1), gn = tone([176, 204, 104], 0.12), gl = tone([228, 240, 160], 0.12), gd = tone([88, 128, 84], 0.12), st = tone([184, 180, 196], 0.1), sd = tone([126, 122, 150], 0.1), wo = tone([112, 88, 116], 0.05), i, x, y, u, v, ca, sa, tg, mxp, myp, sh = mx(snow, P.s1, 0.25);
  if (s.f < 1 && s.p === 0) s.f += rate * dt; else if (s.p === 0) { s.p = 1; s.t = 0; }
  s.t += dt; if (s.p === 1 && s.t > 0.3) s.f = Math.max(0, s.f - dt * 0.8); if (s.p === 1 && s.f <= 0) { s.p = 0; s.f = 1e-6; s.b = 1; }
  tg = s.p === 1 ? 0.5 : -0.42; s.v += ((tg - s.a) * 60 - s.v * 5) * dt; s.a += s.v * dt; if (s.a < -0.42) { s.a = -0.42; if (s.b) { s.b = 0; s.k = 0; if (w[11] < 0.2 && w[2] < 0.2) S.rg.push([79, 55, 0]); } s.v = -s.v * 0.3; } if (s.a > 0.52) { s.a = 0.52; s.v = -s.v * 0.25; } s.k += dt;
  /* the stone it knocks on, the basin */
  bar(79, 60, 8, 2, st); bar(80, 59, 6, 1, st); bar(79, 62, 9, 1, sd); bar(85, 60, 2, 2, sd); if (S.sn > 0.4) bar(80, 59, 6, 1, snow);
  bar(93, 58, 12, 1, st); bar(92, 59, 14, 2, st); bar(93, 61, 12, 2, sd); bar(94, 63, 10, 1, sd); bar(94, 58, 10, 1, mx(P.wa2, P.wat, 0.4)); bar(94, 59, 10, 1, S.sn > 0.5 ? mx(snow, P.wat, 0.35) : P.wat); u = mod(t * 1.3, 4); if (S.sn < 0.5) bar(95 + u * 2, 59, 2, 1, foam, 0.8); bar(94, 60, 8, 1, mx(st, [255, 255, 255], 0.25)); q(93, 61, tone([128, 164, 108], 0.1)); bar(96, 62, 3, 1, tone([128, 164, 108], 0.1));
  if (S.sn > 0.4) { bar(92, 58, 2, 1, snow); bar(103, 58, 3, 1, snow); bar(93, 57, 1, 1, snow); }
  bar(SHX + 1, 52, 2, 9, wo);
  /* the feeding pipe comes from behind the trunk */
  bar(97, 48, 9, 1, gl); bar(97, 49, 9, 1, gd); bar(101, 47, 1, 3, gn); if (S.sn > 0.4) bar(97, 47, 8, 1, snow);
  ca = Math.cos(s.a); sa = Math.sin(s.a); mxp = SHX + 8 * ca; myp = SHY + 8 * sa;
  if (S.sn < 0.6) { v = by([0.6, 0.6, 0.6, 0.6, 0.6, 0.8, 1, 0.6, 0.4, 0.4, 0.6, 1]); y = s.p === 1 ? 58 : myp - 1; for (i = 50; i < y; i++) if (Math.sin(i * 1.4 - t * 11) > -0.9 + (1 - v)) { q(97, i, foam, 0.95); if (v > 0.9) q(98, i, foam, 0.7); } } else { bar(97, 50, 1, 2 + rn(2 * S.sn), mx(foam, P.wat, 0.25)); q(98, 50, foam); }
  for (y = fl(SHY - 7); y <= SHY + 7; y++) for (x = SHX - 10; x <= SHX + 9; x++) { u = (x - SHX) * ca + (y - SHY) * sa; v = -(x - SHX) * sa + (y - SHY) * ca; if (u < -9 || u > 8.4 || v < -1.5 || v > 1.5) continue; if (u > 6.3 && v < (u - 6.3) * 1.2 - 1.2) continue; q(x, y, S.sn > 0.5 && v < -0.5 ? snow : (u > -5.4 && u < -4.3) || (u > 2.6 && u < 3.7) ? mx(gn, gd, 0.5) : v < -0.45 ? gl : v > 0.55 ? gd : gn); }
  bar(SHX - 1, 52, 2, 9, tone([148, 118, 138], 0.05)); q(SHX, SHY, wo); if (S.sn > 0.4) bar(SHX - 1, 51, 4, 1, snow);
  if (s.p === 1 && s.t > 0.22) for (i = 0; i < 6; i++) { y = rn(myp + i); if (y < 60 && Math.sin(i * 1.7 - t * 14) > -0.8) bar(mxp + (i > 2 ? 1 : 0), y, 2, 1, foam); } if (s.p === 1 && s.t > 0.35) for (i = 0; i < 5; i++) { u = mod(t * 2 + i * 0.31, 1); q(98 + (i - 2) * (1 + 1.6 * u), 58 - 9 * u * (1 - u), foam); }
  /* the knock */
  if (s.k < 0.5) { u = s.k * 14; for (i = 0; i < 3; i++) { q(81 - u * [0.9, 0.5, 0.1][i], 58 - u * [0.3, 0.8, 1][i], foam, 1 - s.k * 1.6); } }
}

/* ---- the tea house: a curtained door, paper windows that hold the light, a veranda over the water ---- */
var VAS = [[92, 43, 3, 2], [93, 40, 1, 3], [92, 39, 1, 1], [94, 39, 1, 1], [94, 37, 1, 1]];
function house() {
  var wl = P.wall, wo = mx(P.bm, P.path, 0.35), wo2 = mx(P.bd, P.path, 0.12), x, y, i, a = S.lamp[2], fire = [255, 214, 128], inn = mx(mx(P.bd, ik, 0.3), [255, 176, 96], 0.12 + a * (0.45 + 0.25 * (1 - wd))), pap = mx(mx(P.wall, foam, 0.5), fire, a * (0.55 + 0.4 * (1 - wd) * (1 - wd))), lt = mx(wl, fire, 0.35 * a * (1 - wd)), c, sx, gu, fk = 0.94 + 0.06 * Math.sin(t * 1.7) * Math.sin(t * 0.63);
  bar(72, 34, 32, 11, lt); bar(74, 35, 8, 10, inn); bar(75, 42, 6, 1, mx(inn, fire, 0.25)); bar(76, 40, 3, 2, mx(inn, ik, 0.5)); bar(76, 43, 3, 1, mx([255, 140, 60], [255, 210, 110], 0.5 + 0.5 * Math.sin(t * 2.3)), 0.9);
  if (a > 0.05) pap = mx(mx(pap, P.wall, 0.2 * a), pap, fk);
  bar(84, 35, 18, 10, pap); if (a > 0.05) bar(86, 38, 12, 5, mx(pap, [255, 246, 200], 0.45 * a));
  /* a plum twig in a vase stands behind the paper when it is lit */
  if (a > 0.45) { c = mx(pap, ik, 0.5 * (a - 0.45) / 0.55 * (1 - 0.6 * wd)); for (i = 0; i < VAS.length; i++) bar(VAS[i][0], VAS[i][1], VAS[i][2], VAS[i][3], c); }
  /* shadows of the near blossoms wander over the paper */
  gu = by([0.5, 0.55, 0.45, 0.12, 0, 0, 0, 0.4, 0, 0.12, 0.25, 0]) * Math.max(wd, wu * 0.8) * (1 - wn); if (gu > 0.03) { c = mx(pap, P.bm, 0.75); sx = 2.2 * Math.sin(S.bp) + (w[1] + w[0]) * 2 * Math.sin(t * 0.23); for (y = 35; y < 45; y++) for (x = 84; x < 102; x++) { i = SHA[(y - 35) * 30 + clamp(rn(x - 84 + 6 + sx + (y - 35) * 0.12 * sx), 0, 29)]; if (i) q(x, y, c, gu); } }
  for (x = 84; x < 103; x += 6) bar(x, 35, 1, 10, wo2); for (x = 87; x < 102; x += 6) bar(x, 35, 1, 10, wo2, 0.35); bar(84, 38, 18, 1, wo2, 0.5); bar(84, 41, 18, 1, wo2, 0.5); bar(84, 44, 18, 1, wo2);
  /* a hinged shutter the storm throws to and fro */
  if (S.shut > 0.02) { x = rn(9 * S.shut * (0.62 + 0.38 * Math.sin(S.bp * 1.3))); if (x > 0) { bar(84, 35, x, 10, wo); for (i = 2; i < x; i += 3) bar(84 + i, 35, 1, 10, wo2); bar(84, 37, x, 1, wo2); bar(84, 42, x, 1, wo2); } }
  bar(72, 34, 2, 11, wo2); bar(82, 34, 2, 11, wo2); bar(102, 34, 2, 11, wo2);
  bar(68, 45, 38, 1, mx(wo, P.pe, 0.25)); bar(68, 46, 38, 1, wo); bar(69, 47, 36, 2, mx(wo2, ik, 0.35)); for (x = 70; x < 104; x += 12) bar(x, 47, 2, 4, wo2); if (S.sn > 0.4) for (x = 68; x < 76; x++) if (hs(x) < S.sn) q(x, 45, snow);
  bar(66, 48, 6, 1, mx([206, 204, 212], P.path, 0.4)); bar(66, 49, 7, 2, mx([150, 148, 166], P.path, 0.35)); if (S.sn > 0.4) bar(66, 48, 6, 1, snow, S.sn);
  GL.push([78, 40, 13, FIRE, 0.3 * a * (1 - 0.7 * wd)]); if (a > 0.05) GL.push([92, 40, 17, FIRE, 0.34 * a * fk * (1 - 0.7 * wd)]);
}
/* the shadow of a flowering twig, wider than the windows so that it can wander */
var SHA = (function () { var o = new Uint8Array(300), R = ['...................##.........', '.......##.........####......##', '..##..####........###......###', '.####..##.##....####........##', '..##.....##.####..............', '...#####..##....##...##.......', '.........#......####.###..##..', '........###......##...#..####.', '.......#####..............##..', '........##....................'], x, y; for (y = 0; y < 10; y++) for (x = 0; x < 30; x++) o[y * 30 + x] = R[y].charAt(x) === '#' ? 1 : 0; return o; })();
function roof() {
  var i, x, x0, rf = P.roof, r1 = mx(rf, P.s3, 0.22), r2 = mx(rf, ik, 0.3), a, u, h, y, c, m;
  for (i = 0; i < 8; i++) { x0 = rn(81 - i * 1.75 - (i > 5 ? i - 5 : 0)); bar(x0, 26 + i, 110 - x0, 1, i === 0 ? r2 : i % 3 === 1 ? r1 : i % 3 === 0 ? r2 : rf); }
  bar(80, 25, 28, 1, r2); bar(67, 34, 43, 1, mx(r2, P.bd, 0.5));
  if (S.sn > 0.02 || S.ice > 0.05 || S.pile > 0.05) for (i = -1; i < 8; i++) { x0 = rn(81 - i * 1.75 - (i > 5 ? i - 5 : 0)); for (x = x0; x < 108; x++) { h = RFN[x * 9 + i + 1]; if (h < S.sn * 1.3 - 0.05 - (i > 5 ? 0.12 : 0)) q(x, 25 + i, i > 4 || h > S.sn * 1.3 - 0.16 ? mx(snow, P.s1, 0.22) : snow); else if (h < S.ice * 0.52) q(x, 25 + i, mx(snow, P.path, 0.3)); else if (hs(x * 3.3 + i * 7) < S.pile * 0.22) q(x, 25 + i, snow); } }
  if (S.ice > 0.1) for (x = 70; x < 102; x += 3) bar(x, 35, 1, 1 + fl(hs(x) * 2.6 * S.ice), mx(snow, P.wat, 0.3));
  /* persimmon door curtain; the wind lifts it */
  c = tone([236, 120, 60], 0.3 + A9()); a = Math.max(0, WF - 0.2) * 1.5; for (i = 0; i < 8; i++) { h = 4 + (Math.sin(t * (1.3 + 3.5 * WF) + i * 0.7) > 0.25 - a * 0.4 ? 0 : -rn(a * 2)); if (i !== 2 && i !== 5) bar(74 + i, 35, 1, Math.max(1, h), c); } m = tone(WHT, 0.3); q(74, 36, m); bar(77, 36, 2, 1, m); q(81, 36, m);
  /* red paper lantern under the corner of the eave; it swings */
  a = S.lamp[2]; u = Math.sin(S.bp * 1.15) * (0.4 + 3.2 * WF * WF); x = 69 + rn(u); y = 36 + (Math.abs(u) > 1.6 ? -1 : 0); q(69, 35, tone(INKC)); bar(x - 1, y, 4, 5, mx(tone([232, 84, 60]), [255, 138, 72], 0.75 * a)); bar(x - 1, y + 1, 3, 3, mx(tone([244, 128, 92]), [255, 214, 128], a)); bar(x, y + 5, 2, 1, tone(INKC)); bar(x, y - 1, 2, 1, tone(INKC)); if (a > 0.02) GL.push([x, y + 2, 14, FIRE, 0.55 * a * (1 - 0.65 * wd)]);
  if (S.cook > 0.02 && pg !== 4) for (i = 0; i < 5; i++) { u = (t * 0.16 + i / 5) % 1; x = 96 + u * 3 - u * u * 26 * (0.3 + WF); y = 25 - u * 11; h = rn(1 + u * 4); bar(x - h / 2, y, h, 1, mx(foam, P.s2, 0.45), 0.6 * (1 - u)); bar(x - h / 2 + 1, y - 1, h - 1, 1, mx(foam, P.s2, 0.3), 0.6 * (1 - u)); }
}
function A9() { return 0.3 * S.lamp[2]; }

/* ---- the bough ---- */
function sway() { var A = by([0.7, 0.9, 2.4, 0.6, 0.3, 0.7, 1, 0.8, 0.6, 0.5, 0.4, 4.4]), fq = by([0.75, 0.8, 1.9, 0.6, 0.45, 0.7, 1.1, 1, 0.7, 0.55, 0.5, 3.1]), u; S.bp += dt * fq; S.am = A; u = Math.sin(S.bp); S.gu = 0.5 + 0.5 * u; S.bo = (u + 0.3 * Math.sin(S.bp * 1.7 + 1) * sm(A, 1, 3)) * A + 1.2 * S.sn + 0.8 * r[6] + 0.7 * S.ice; }
function dy(x) { return x >= 101 ? 0 : rn(S.bo * Math.pow((101 - x) / 101, 1.25)); }
function bough() {
  var i, v, k, c, x, y, bl = P.bl, bm = P.bm, bd = P.bd, wt = S.wet, bo = S.bo, md = mx(bm, bd, 0.55), lm = mx(bl, bm, 0.45), li = mx(mx([164, 204, 148], P.bl, 0.35), P.lawn, 0.25), hot = mx(low, [255, 248, 220], 0.15), sv = Math.max(sunV, 0), dl = 1 - 0.75 * by([0, 0.1, 0, 0.5, 0.6, 0.6, 0.8, 0, 0.7, 0.2, 0.1, 0.7]), gl = mx(bl, foam, 0.6), fa = S.fa, n;
  if (wt > 0) { bm = mx(bm, bd, 0.3 * wt); md = mx(md, bd, 0.35 * wt); }
  var s1 = wu * sv * 1.15, s2 = wn * Math.max(moonV, 0.25), bx = -0.42 * wd - 0.1 * wu, by0 = -0.86 * wd - 0.5 * wu * (1 - sv), kd = 0.62 + 0.38 * dl, li2 = mx(li, bm, 0.4), fl2 = [255, 240, 214], tw = t * (r[6] > 0.3 ? 5 : 1.6), o, a, h, nx, ny, G = BKF;
  for (i = 0, o = 0; i < NB; i++, o += 9) {
    x = BKX[i]; y = BKY[i] + Math.round(G[o + 3] * bo); if (y < 0 || y >= H) continue; nx = G[o]; ny = G[o + 1]; k = BKK[i];
    v = (nx * (bx + G[o + 4] * s1 + G[o + 6] * s2) + ny * (by0 + G[o + 5] * s1 + G[o + 7] * s2)) * kd + G[o + 2] + 0.06;
    c = k === 1 ? bd : v > 0.5 ? bl : v > 0.27 ? lm : v > -0.12 ? bm : v > -0.42 ? md : bd; if (k === 2 && v > -0.3) c = v > 0.3 ? li : li2;
    a = 0; h = hot; if (sv > 0.1 && v > 0.76) a = Math.min(0.8, sv * G[o + 8]);
    if (fa > 0.03 && nx < -0.3 && k !== 1) { h = fl2; a = Math.max(a, fa * 0.72); }
    if (wt > 0.2 && ny < -0.15 && ny > -0.62 && Math.sin(x * 0.55 + BKY[i] * 0.4 + tw) > 0.72) { h = gl; a = 0.75 * wt; }
    n = (y * W + x) * 3; F[n] = c[0] + (h[0] - c[0]) * a; F[n + 1] = c[1] + (h[1] - c[1]) * a; F[n + 2] = c[2] + (h[2] - c[2]) * a;
  }
}
/* what lies along the bough: clean snow, slush, hailstones */
function cap() {
  var x, y, h, a = S.sn, i, c2 = mx(snow, P.s0, 0.28), sl = mx(snow, P.path, 0.25), sl2 = mx(snow, P.bm, 0.42), tp, X;
  for (x = 0; x < W; x++) {
    tp = x > 112 ? RTOP[x] : TOP[x]; if (tp > 60 || x > 98 && x < 108) continue; y = tp + (x > 112 ? 0 : dy(x));
    if (a > 0.05) { h = a * (2.5 + 1.7 * CAPA[x]) - 0.4; if (S.sl[3] < 9 && Math.abs(x - S.sl[0]) < 6) h *= sm(S.sl[3], 3.4, 8.4); h = rn(h); if (h > 0) { bar(x, y - h + 1, 1, h, snow); q(x, y + 1, c2); } }
    if (S.ice > 0.08) { h = CAPB[x]; if (h < S.ice * 0.62) { bar(x, y - (h < S.ice * 0.4 ? 1 : 0), 1, h < S.ice * 0.4 ? 2 : 1, h < S.ice * 0.32 ? sl : sl2); q(x, y + 1, sl2); } }
    if (S.pile > 0.05 && hs(x * 2.7) < S.pile * 0.55) { q(x, y - 1, snow); if (hs(x * 5.1) < 0.4) q(x, y - 2, snow); }
  }
  /* snow in the crook of the trunk and on its shoulders */
  if (a > 0.05) for (i = 0; i < BK.length; i++) { X = BK[i]; if (X[6] === 1 || X[3] > -0.5 || X[8] > a * 0.95) continue; q(X[0], X[1], snow); }
  /* icicles */
  if (S.ice > 0.1) for (x = 5; x < 98; x += 5) { X = x + fl(hs(x) * 3); if (BOT[X] < 0) continue; h = 1 + fl(hs(x * 3) * 4.4 * S.ice); bar(X, BOT[X] + 1 + dy(X), 1, h, mx(foam, P.wat, 0.2)); if (h > 3) bar(X + 1, BOT[X] + 1 + dy(X), 1, 2, mx(foam, P.wat, 0.35)); }
}
function twigs() {
  var i, q1, x0, y0, x1, y1, D, lean = by([0, -0.3, -3, 0, 0, 0, 0, 0, 0, 0, 0, -5]), sw = Math.sin(S.bp - 0.7) * (0.5 + S.am * 0.75), c1 = P.bm, c2 = P.bd, len, up, c3 = mx(P.bm, P.bl, 0.5); S.tw.length = 0;
  for (i = 0; i < TW.length; i++) { q1 = TW[i]; D = q1[0] < 101 && q1[1] < 38 ? dy(q1[0]) : 0; len = Math.abs(q1[3] - q1[1]) / 13; up = q1[3] < q1[1] ? 1 : 0.6; x0 = q1[0]; y0 = q1[1] + D; x1 = q1[2] + (sw + lean + 0.4 * Math.sin(S.bp * 2 + i) * Math.min(1, S.am * 0.4)) * len * up; y1 = q1[3] + D + (S.sn > 0.3 && q1[3] < q1[1] ? 1 : 0); var mx1 = (x0 + x1) / 2 + q1[4] * 1.2 - (sw + lean) * 0.14 * len, my = (y0 + y1) / 2;
    ln(x0, y0, mx1, my, c2); ln(x0 + 1, y0, mx1 + 1, my, c1); ln(mx1, my, x1, y1, q1[3] < q1[1] ? c1 : c2); if (S.sn > 0.3 && Math.abs(x1 - x0) > 4) { q(mx1, my - 1, snow); q(mx1 + 1, my - 1, snow); } S.tw.push([x0, y0, mx1, my, x1, y1]); }
}
function flowers() {
  var i, f, o, x, y, z, s, k, c, a, d, L, tg, hc = tone([214, 56, 100], 0.25), yc = tone([255, 212, 96], 0.3), ca = tone([176, 52, 88], 0.2), cs = [0, 0, hc, yc], hot = mx(low, [255, 250, 230], 0.3), droop = S.wet > 0.4 || S.ice > 0.5;
  var base = by([3.35, 3.1, 2.5, 2.35, 2.9, 2.3, 1.7, 2, 2, 3.05, 3.3, 1.35]); S.op.length = 0;
  for (i = 0; i < FL.length; i++) {
    f = FL[i]; if (f[0] < 0) { x = f[1]; y = f[2] + (x < 101 ? dy(x) : 0); z = f[3]; } else { L = S.tw[f[0]]; a = f[1]; if (a < 0.5) { x = lerp(L[0], L[2], a * 2); y = lerp(L[1], L[3], a * 2); } else { x = lerp(L[2], L[4], a * 2 - 1); y = lerp(L[3], L[5], a * 2 - 1); } z = f[2]; }
    tg = clamp(base + (hs(i * 3.3) - 0.5) * 1.9, 0.2, 3.4); if (z === 9) tg = Math.min(tg, 1.4); if (z > 19) tg = Math.max(tg, base > 2.8 ? 2.4 : 0.9); if (S.fresh) S.fo[i] = tg; S.fo[i] += clamp(tg - S.fo[i], -(0.12 + 0.2 * hs(i)) * dt * (S.tk > 3 ? 1 : 0), (0.12 + 0.2 * hs(i * 7)) * dt * (S.tk > 2 ? 1 : 0)); o = S.fo[i]; x = rn(x); y = rn(y);
    s = o < 0.6 ? BAR : o < 1.5 ? BUD : o < 2.25 ? (droop ? CUD : CUP) : FLW[z === 9 ? 5 : z]; if (z > 19) s = BIG[o < 0.8 ? 3 : o < 1.6 ? 2 : z - 20];
    cs[0] = P.pe; cs[1] = P.pe2; if (sunV > 0.05) { d = 1 - (Math.abs(x - SX) + Math.abs(y - SY)) / 62; if (d > 0) { cs[0] = mx(P.pe, hot, 0.75 * d * sunV); cs[1] = mx(P.pe2, low, 0.5 * d * sunV); } } if (moonV > 0.05) { d = 1 - (Math.abs(x - MX) + Math.abs(y - MY)) / 52; if (d < 0) d = 0; cs[1] = mx(P.pe2, P.pe, 0.35 * d * moonV); cs[0] = mx(P.pe, mx(P.s1, P.pe, 0.55), 0.55 * (1 - d) * moonV); } if (S.fa > 0.03) cs[0] = mx(cs[0], [255, 252, 236], S.fa * 0.6);
    if (s === BAR || s === BUD) { cs[2] = ca; } else cs[2] = hc; if (s === BUD) cs[1] = mx(P.pe2, ca, 0.4);
    for (k = 0; k < s.length; k++) q(x + s[k][0], y + s[k][1], cs[s[k][2]]);
    if (s !== BAR && s !== BUD) { S.op.push([x, y]); if (S.sn > 0.45 && hs(i * 9) < S.sn) { a = z > 19 ? 6 : s === CUP ? 2 : z === 0 || z === 7 || z === 1 ? 4 : 3; bar(x - 2, y - a, 4, 1, snow); bar(x - 1, y - a - 1, 3, 1, snow); } }
    if (S.wet > 0.5 && i % 3 === 0 && s !== BAR) { d = (t * (0.45 + 0.2 * hs(i)) + hs(i * 5)) % 1; if (d < 0.55) bar(x, y + 3, 1, d > 0.3 ? 2 : 1, foam, 0.95); else q(x, y + 4 + (d - 0.55) * (d - 0.55) * 150, foam, 0.9); }
  }
}
/* loose petals: they leave an open flower (or blow in), tumble, and stay where they land */
function petals() {
  var rate = by([4.5, 4, 26, 3, 1.6, 2, 5, 9, 1.2, 1, 1.6, 22]) * (T3 === 2 ? 0.8 : 1), i, p, wx, o, c1 = P.pe, c2 = mx(P.pe2, P.pe, 0.3), c3 = P.pe2, sp = by([4, 5, 30, 3.5, 1.5, 6, 6, 6, 6, 4, 2.5, 44]), fv = by([5, 5, 4.5, 5, 3.5, 11, 20, 14, 12, 6, 4.5, 9]), n, a;
  /* now and then a breath of air shakes the whole bough and a shower of petals comes down */
  S.gz -= dt; S.gt += dt; if (S.gz < 0) { S.gz = 15 + 7 * hs(S.pn); S.gt = 0; } n = S.gt < 4 ? sm(S.gt, 0, 0.8) * (1 - sm(S.gt, 2.4, 4)) : 0; rate += n * by([26, 22, 20, 18, 9, 6, 0, 10, 4, 3, 16, 10]); sp += n * by([7, 8, 8, 5, 2, 2, 0, 5, 0, 2, 4, 6]);
  S.pe += rate * dt; while (S.pe > 1) { S.pe -= 1; if (S.pt.length > 90) break; o = S.op.length ? S.op[fl(hs(S.pn * 3.7 + 1) * S.op.length)] : [90, 20]; S.pn++; if (hs(S.pn * 1.3) < 0.55 * sm(sp, 12, 28)) S.pt.push({ x: 130, y: 6 + hs(S.pn * 5.1) * 44, vy: 0, a: hs(S.pn) * 9, z: 50 + hs(S.pn * 7.7) * 12, n: S.pn % 6 }); else S.pt.push({ x: o[0], y: o[1] + 1, vy: 0, a: hs(S.pn) * 9, z: 43 + hs(S.pn * 7.7) * 19, n: S.pn % 6 }); }
  for (i = S.pt.length - 1; i >= 0; i--) {
    p = S.pt[i]; p.a += dt; p.vy += (fv * (1.15 - 0.5 * Math.sin(p.a * 2.3)) - p.vy) * Math.min(1, dt * 3); wx = -sp * (0.6 + 0.75 * S.gu) * (0.85 + 0.05 * p.n) + Math.sin(p.a * 1.9 + p.n) * 4; p.x += wx * dt; p.y += (p.vy + (sp > 14 ? Math.sin(p.a * 2.7 + p.n * 2) * 9 * Math.min(1, (sp - 14) / 14) : 0)) * dt;
    if (p.x < -4) { S.pt.splice(i, 1); continue; }
    if (p.y > p.z) { S.pt.splice(i, 1); n = rn(p.x); if (inw(n, p.z) && n < 92) { if (GF[rn(p.z) * W + n] < 0) toPond(n, p.z); } else if (n >= 0 && n < 126 && p.z > 49 && S.sn < 0.5) { S.ly[S.li % S.ly.length] = [n, rn(p.z), 1]; S.li++; } continue; }
    n = fl(p.a * 2.6 + p.n) % 4; a = p.n % 3 === 0 ? c3 : p.n % 3 === 1 ? c1 : c2; if (n === 0) { bar(p.x, p.y, 2, 2, a); q(p.x + 2, p.y, a); } else if (n === 1) bar(p.x, p.y, 3, 1, a); else if (n === 2) { bar(p.x, p.y, 2, 2, a); q(p.x - 1, p.y + 1, a); } else bar(p.x, p.y, 1, 2, a);
  }
}

function spr(A, C0, x, y, f, L, wd0) { var i, j, ch, n = A.length, m = A[0].length; for (j = 0; j < n; j++) for (i = 0; i < m; i++) { ch = A[j].charAt(f > 0 ? i : m - 1 - i); if (ch !== '.') q(x + i, y - n + 1 + j, tone(C0[ch], L)); } }
function bird() {
  var b = S.bird, want = BIRDS[T3][pg], kind = want === 'owl' ? 'owl' : want === '-' ? '' : 'eye', home = kind === 'owl' ? 79 : want === 'puff' ? 61 : 65, y, s, u, X, Y, hop; b.tm += dt;
  if (b.k && b.k !== kind && b.st !== 'off') { if (b.st !== 'out') { b.st = 'out'; b.u = 0; b.x0 = b.x; } }
  if (!b.k && kind && S.tk > 4 && S.ck > 3) { b.k = kind; b.st = 'in'; b.u = 0; b.x = home; b.x0 = home; b.tm = 0; }
  if (!b.k) return; b.u += dt / 1.6; u = Math.min(1, b.u); y = TOP[clamp(rn(b.x), 0, 100)] + dy(b.x);
  if (b.st === 'in' || b.st === 'out') { hop = b.st === 'in' ? 1 - u : u; X = b.x + (b.st === 'in' ? hop * 62 : -hop * 80); Y = y - Math.sin(hop * PI * 0.55) * 26; if (b.st === 'in' && u >= 1) { b.st = 'on'; b.tm = 0; } if (b.st === 'out' && (u >= 1 || X < -9)) { b.k = ''; return; } }
  else { X = b.x; Y = y; if (kind === 'eye' && want === 'sip') { hop = mod(b.tm, 3.1); if (hop < 0.32 && b.tm > 3) { if (!b.hp) { b.hp = 1; b.g = [67, 61, 66, 59, 63][fl(b.tm / 3.1) % 5]; } b.x += clamp(b.g - b.x, -28 * dt, 28 * dt); X = b.x; Y = TOP[clamp(rn(b.x), 0, 100)] + dy(b.x) - Math.sin(hop / 0.32 * PI) * 3; } else b.hp = 0; } else if (Math.abs(home - b.x) > 1 && S.tk > 2) { hop = mod(b.tm, 0.8); if (hop < 0.3) { b.x += clamp(home - b.x, -20 * dt, 20 * dt); Y -= Math.sin(hop / 0.3 * PI) * 2; } } }
  X = rn(X); Y = rn(Y);
  if (b.k === 'owl') { if (b.st !== 'on') { s = OWL.a; spr(s, OWLC, X - 4, Y, 1, 0.3); u = fl(t * 5) % 2; for (var i = 0; i < 5; i++) { bar(X - 6 - i, Y - 6 + (u ? -i : i) * 0.8, 2, 2, tone(OWLC.b, 0.3)); bar(X + 5 + i, Y - 6 + (u ? -i : i) * 0.8, 2, 2, tone(OWLC.b, 0.3)); } } else { u = mod(b.tm, 9); spr(mod(b.tm, 4.7) < 0.2 ? OWL.b : u > 5.5 && u < 7.5 ? OWL.l : OWL.a, OWLC, X - 4, Y, 1, 0.3); } return; }
  s = b.st !== 'on' ? (fl(t * 5.6) % 2 ? BIRD.up : BIRD.dn) : want === 'sip' ? (mod(b.tm, 3.1) > 1.2 && mod(b.tm, 3.1) < 2.2 ? BIRD.dip : BIRD.sit) : want === 'sing' ? (mod(t, 3) < 1.5 && Math.sin(t * 9) > -0.3 ? BIRD.sing : BIRD.sit) : want === 'puff' ? BIRD.puff : BIRD.sit;
  spr(s, BIRDC, X - 4, Y, b.st === 'in' ? 1 : b.st === 'out' ? 1 : mod(t, 13) > 9 ? -1 : 1, 0.2);
}

/* ---- what comes off the bough, and what falls ---- */
var DRP = [6, 13, 21, 29, 36, 44, 52, 61, 69, 77, 86, 94];
function runoff() {
  var a = Math.max(r[5], r[8] * 0.8, r[11] * 0.6, S.wet * 0.5), i, x, y, u, l, n, y2, j;
  if (a > 0.05) for (i = 0; i < DRP.length; i++) { x = DRP[i]; if (hs(i * 3.1) > a * 1.1) continue; u = (t * (0.5 + 0.25 * hs(i)) + hs(i * 7)) % 1; y = BOT[x] + 1 + dy(x); y2 = 44 + hs(i * 5) * 13; if (u < 0.45) bar(x, y, 1, u > 0.2 ? 2 : 1, foam); else { n = (u - 0.45) / 0.55; l = y + n * n * 46; if (l < y2) bar(x, l, 1, 3, foam, 0.95); else { l = (l - y2) / 9; if (l < 1) { q(x - 1 - l * 2, y2 - 1 - l, foam, 1 - l); q(x + 1 + l * 2, y2 - 1 - l, foam, 1 - l); } } } }
  /* downpour: the bough sheds broken ropes of water at its lowest bends */
  a = r[6]; if (a > 0.05) [[30, 3, 55], [12, 2, 53], [64, 2, 54]].forEach(function (s, n) { x = s[0]; y = BOT[x] + 1 + dy(x); for (j = y; j < s[2]; j++) { u = (j - y) / (s[2] - y); l = Math.sin(j * 0.9 - t * 13 + n * 2) + 0.6 * Math.sin(j * 0.37 - t * 7); if (l < -0.75 + u * 0.6) continue; bar(x - u * 2 + 0.5 * Math.sin(j * 0.5 - t * 6), j, l > 0.7 ? s[1] : s[1] - 1, 1, l > 0.2 ? foam : mx(foam, P.wat, 0.45), 0.92 * a); } for (i = 0; i < 7; i++) { u = (t * 1.9 + i * 0.37) % 1; j = (hs(i * 3 + n) - 0.5) * 2; q(x - 2 + j * (2 + 6 * u), s[2] - 9 * u * (1 - u) * (1.4 - Math.abs(j)), foam, a); } bar(x - 5, s[2], 7, 1, foam, 0.8 * a); });
  if (a > 0.05) for (x = 70; x < 102; x += 4) for (y = 35; y < 45; y++) if (Math.sin(y * 1.1 - t * 14 + x) > -0.1) q(x, y, foam, 0.55 * a);
  /* a load of snow lets go of the bough now and then */
  l = S.sl; l[3] += dt; if (S.sn > 0.6 && l[3] > 9.5 + 3 * hs(l[2])) { l[2]++; l[0] = [44, 80, 24, 62][l[2] % 4]; l[3] = 0; } if (l[3] < 3 && S.sn > 0.2) for (i = 0; i < 22; i++) { u = l[3] - hs(i * 3 + l[2]) * 0.5; if (u < 0) continue; y = TOP[l[0]] + dy(l[0]) - 2 + 26 * u * u + 3 * u; y2 = 46 + hs(i * 7) * 11; if (y < y2) bar(l[0] - 6 + hs(i * 5 + l[2]) * 12, y, 1 + i % 3, 1 + i % 2, snow); else if (u < 1.9) q(l[0] - 9 + hs(i * 5 + l[2]) * 18, y2 - 3 * Math.sin((u - 1) * 3), snow); }
  /* slush slides off in lumps */
  if (S.ice > 0.4) for (i = 0; i < 3; i++) { u = (t * 0.21 + i / 3) % 1; n = fl(t * 0.21 + i / 3); x = [18, 40, 57, 73, 88][(n * 2 + i) % 5]; y = BOT[x] + dy(x) + 1; if (u < 0.3) bar(x - 1, y, 3, 1 + rn(u * 8), mx(snow, P.path, 0.25)); else { u = (u - 0.3) * 4.7; y += 2 + 40 * u * u; if (y < 57) { bar(x - 1, y, 3, 3, mx(snow, P.path, 0.25)); q(x, y + 3, mx(snow, P.path, 0.25)); } else if (y < 80) { bar(x - 3, 57, 7, 1, mx(snow, P.path, 0.25)); q(x - 4, 55, snow); q(x + 4, 55, snow); } } }
}
function drops(id, i, lap, qn) { var a = S.DF[id] || (S.DF[id] = []), e = a[i]; if (!e) e = a[i] = [lap, S.tk > 50 && hs(i * 5.3 + 2) < qn]; else if (e[0] !== lap) { e[0] = lap; e[1] = hs(i * 5.3 + 2 + lap * 0.7) < qn; } if (e[1]) S.LV[id] = S.now; return e[1]; }
function live(id, qn) { return qn > 0.01 || S.LV[id] >= S.now - 1; }
function surf(x, n) { var X = clamp(fl(x), 0, 127), y; if (n < 0.45 && TOP[X] < 60) y = TOP[X] + dy(X) - 1; else if (n < 0.6 && X > 68 && X < 100) y = 26; else y = 43 + (n - 0.45) * 33; return y; }
function fall() {
  var pale = mx(foam, [255, 255, 255], 0.4 * wd), dk = mx(P.bd, P.wa2, 0.45), i, j, u, l, x, y, v, a;
  if (live('rain', r[5])) for (i = 0; i < 74; i++) { v = i % 2 ? 72 : 60; u = t * v / 86 + (i * 0.618034) % 1; l = fl(u); if (!drops('rain', i, l, r[5])) continue; y = fl((u - l) * 86) - 14; a = i % 2 ? 0.3 : 0.2; x = fl(hs(i * 1.9 + l * 3.7) * 156 - (y + 14) * a); if (y > 63 - (i * 7) % 11) continue; for (j = 0; j < 9; j++) q(x - fl(j * a), y + j, i % 2 ? pale : dk, i % 2 ? 0.62 : 0.5); }
  if (live('pour', r[6])) for (i = 0; i < 116; i++) { v = i % 3 ? 104 : 84; u = t * v / 90 + (i * 0.618034) % 1; l = fl(u); if (!drops('pour', i, l, r[6])) continue; y = fl((u - l) * 90) - 14; x = fl(hs(i * 1.9 + l * 3.7) * W); for (j = 0; j < (i % 3 ? 13 : 9); j++) if (y + j < 63 - (i * 5) % 12) q(x, y + j, i % 3 ? pale : dk, i % 3 ? 0.5 : 0.32); }
  if (live('gale', r[11])) for (i = 0; i < 100; i++) { v = i % 3 ? 92 : 76; u = t * v / 88 + (i * 0.618034) % 1; l = fl(u); if (!drops('gale', i, l, r[11])) continue; y = fl((u - l) * 88) - 14; x = fl(hs(i * 1.9 + l * 3.7) * 212 - (y + 14) * 0.95); if (y > 63 - (i * 7) % 11) continue; for (j = 0; j < 8; j++) q(x - fl(j * 0.95), y + j, i % 3 ? pale : dk, i % 3 ? 0.58 : 0.45); }
  if (live('hail', r[7])) for (i = 0; i < 52; i++) { u = t * (0.95 + (i % 5) * 0.06) + (i * 0.618034) % 1; l = fl(u); if (!drops('hail', i, l, r[7])) continue; u -= l; x = hs(i * 1.9 + l * 3.7) * 134; y = surf(x - 5, hs(i * 2.3 + l)); v = 0.62; if (u < v) { a = -4 + (y + 4) * u / v; j = x - 5 * u / v; } else { if (y < 34 && S.ht !== i + l * 97 && u < v + 0.1 && S.pt.length < 72) { S.ht = i + l * 97; S.pt.push({ x: x - 5, y: y + 2, vy: 4, a: hs(i) * 9, z: 50 + hs(l + i) * 12, n: i % 6 }); S.pt.push({ x: x - 3, y: y, vy: -6, a: hs(l) * 9, z: 50 + hs(l * 3 + i) * 12, n: l % 6 }); } u = (u - v) / (1 - v); a = y - (y < 34 ? 5 : 7) * 4 * u * (1 - u) * (0.6 + 0.6 * hs(i)); j = x - 5 + (hs(i * 3 + l) - 0.6) * 9 * u; } if (y > 41 && u > 0 && a !== y && inw(x - 5, y) && u < 1 && a > 34 && j !== x) { if (a < y - 0.01 && S.ht >= 0 && (t * (0.95 + (i % 5) * 0.06) + (i * 0.618034) % 1) % 1 > 0.62) continue; } bar(j, a, 2, 2, pale); }
  if (live('sleet', r[8])) for (i = 0; i < 70; i++) { v = i % 2 ? 40 : 54; u = t * v / 84 + (i * 0.618034) % 1; l = fl(u); if (!drops('sleet', i, l, r[8])) continue; y = fl((u - l) * 84) - 10; x = fl(hs(i * 1.9 + l * 3.7) * 160 - (y + 10) * 0.4); if (y > 62 - (i * 7) % 11) continue; if (i % 2) { q(x, y, pale, 0.9); q(x + 1, y, pale, 0.9); q(x, y + 1, pale, 0.7); } else for (j = 0; j < 4; j++) q(x - fl(j * 0.5), y + j, pale, 0.55); }
  if (live('snow', r[9])) for (i = 0; i < 76; i++) { v = 7 + i % 6; u = t * v / 74 + (i * 0.7549) % 1; l = fl(u); if (!drops('snow', i, l, r[9])) continue; y = (u - l) * 74 - 4; x = hs(i * 1.9 + l * 3.7) * 134 - 2 + Math.sin(t * 0.7 + i) * 2.4 - y * 0.08; if (y > 63 - (i * 7) % 12) continue; if (i % 5 < 2) bar(x, y, 2, 2, pale); else q(x, y, pale, 0.95); }
}
function cloudShade() { var a = w[1] * (0.34 * wd + 0.3 * wn + 0.26 * wu), x, y, v, n; if (a < 0.02) return; for (y = HOR - 3; y < H; y++) for (x = 0; x < W; x += 2) { v = shade(x, y) * a / Math.max(0.01, w[1]); if (v < 0.01) continue; n = (y * W + x) * 3; F[n] *= 1 - v * 1.05; F[n + 1] *= 1 - v * 0.95; F[n + 2] *= 1 - v * 0.7; F[n + 3] *= 1 - v * 1.05; F[n + 4] *= 1 - v * 0.95; F[n + 5] *= 1 - v * 0.7; } }

function share(v) { var z = 0, o = v.map(function (q) { q = q < 0.005 ? 0 : q * q * (3 - 2 * q); z += q; return q; }); return o.map(function (q) { return q / z; }); }
function one(n) { var o = [], i; for (i = 0; i < 12; i++) o.push(i === n ? 1 : 0); return o; }
var LVL = [0, 0, 0, 0, 0, 2.6, 8.4, 0.4, 2.7, 0, 0, 4.6], WET = [0, 0, 0, 0, 0.1, 1, 1, 0.1, 0.8, 0, 0, 1];
var FRZ = [0, 0, 0, 0, 0, 0, 0, 0, 0.2, 0.55, 0, 0], PET = [0.6, 0.5, 0.8, 1, 0.6, 0.5, 0, 0.4, 0.2, 0, 0.6, 0.3];
function begin(c, o) {
  var k = wk(c, o), i, a, n, j, h, u, e; S = c.st.plg; F = fb; dt = k.dt; GL.length = 0; mem = {};
  pg = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 }[o.page];
  if (pg === undefined) pg = o.wx === 'storm' ? 11 : o.wx === 'rain' ? 5 : o.wx === 'snow' ? 9 : o.wind >= (S && S.kd === 2 ? 16 : 20) ? 2 : o.wx === 'cloudy' ? 3 : 0;
  T3 = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0;
  if (!S) {
    S = c.st.plg = { v: one(pg), g: one(pg), r: one(pg), hv: [0, 0, 0], kd: pg, th: T3, tk: 99, ck: 99, t: 0, now: 1, bg: [], fgx: [], sun: [-20, SY, 46][T3], moon: [-14, -14, MY][T3], lamp: [0, 0, 0], lvl: LVL[pg], sn: pg === 9 ? 1 : 0, ice: pg === 8 ? 1 : 0, pile: pg === 7 ? 0.8 : 0, wet: WET[pg], frz: FRZ[pg], pet: PET[pg], rg: [], fe: 0, ea: 1e-9, gz: 6, gt: 9, kn: { f: 0.55, p: 0, t: 1e-9, a: -0.42, v: 1e-9, b: 0, k: 9 + 1e-9 }, shut: pg === 11 ? 1 : 0, cook: 1, bow: 0, bt: 0, wr: 0, DF: {}, LV: {}, cx: 30, cs: 40, fz: 1.6, f0: 9, fs: 6, fn: 0, fa: 0, bp: 0.6, bo: 0, am: 1, gu: 0.5, tw: [], fo: [], op: [], fresh: 1, pt: [], pe: 0, pn: 1, ly: [], li: 0, fp: [], sl: [44, 0, 0, 20], ht: 0, bird: { k: BIRDS[T3][pg] === 'owl' ? 'owl' : BIRDS[T3][pg] === '-' ? '' : 'eye', st: 'on', x: BIRDS[T3][pg] === 'owl' ? 79 : BIRDS[T3][pg] === 'puff' ? 61 : 65, x0: 0, u: 1, tm: 0 } };
    S.hv[T3] = 1; for (i = 0; i < W; i++) S.fgx.push(sm(i, 24, 104)); a = LAMPS(); S.lamp = [a[0], a[1], a[2]]; for (i = 0; i < 64; i++) S.ly.push([fl(hs(i * 3.1) * 126), fl(49 + hs(i * 7.3) * 14), hs(i * 2.2) < [0.75, 0.7, 0.5, 0.9, 0.8, 0.8, 0.5, 1, 0.5, 0, 0.8, 0.8][pg] ? 1 : 0]);
    for (i = 0; i < [44, 38, 26, 48, 32, 24, 8, 26, 12, 4, 42, 10][pg]; i++) { a = 2 + 29 * Math.pow(hs(i * 5.1), 0.9); S.fp.push([a * 0.16 + (i % 2) * PI, a, i % 2, hs(i * 9.1)]); }
    for (i = 0; i < 14; i++) S.pt.push({ x: hs(i * 3.3) * 128, y: 10 + hs(i * 5.7) * 40, vy: 4, a: hs(i) * 9, z: 50 + hs(i * 7.7) * 12, n: i % 6 });
  }
  S.t += dt; S.now++; t = S.t; if (S.kd !== pg) { S.wr = S.kd >= 5 && S.kd <= 8 && pg < 4 ? 1 : 0; S.tk = 0; S.bt = 0; } if (S.kd !== pg || S.th !== T3) S.ck = 0; S.tk += dt; S.ck += dt; S.bt += dt; S.kd = pg; S.th = T3;
  for (i = 0; i < 12; i++) { S.v[i] += ((i === pg ? 1 : 0) - S.v[i]) * (1 - Math.exp(-dt * 0.27)); S.g[i] += (S.v[i] - S.g[i]) * (1 - Math.exp(-dt * 0.4)); S.r[i] = clamp(S.r[i] + (i === pg ? (S.tk > 3 ? dt / 8 : 0) : -dt / 8), 0, 1); }
  w = share(S.v); g = share(S.g); r = S.r; for (i = 0; i < 3; i++) S.hv[i] = clamp(S.hv[i] + (i === T3 ? dt : -dt) / 10, 0, 1); a = share(S.hv); wd = a[0]; wu = a[1]; wn = a[2];
  P = {}; for (j = 0; j < PN.length; j++) { var c0 = 0, c1 = 0, c2 = 0; for (h = 0; h < 3; h++) if (a[h] > 0) for (i = 0; i < 12; i++) if (w[i] > 0) { n = a[h] * w[i]; u = PAL[h][i][j]; c0 += u[0] * n; c1 += u[1] * n; c2 += u[2] * n; } P[PN[j]] = [c0, c1, c2]; }
  snow = P.sn; low = P.low; ik = mx(P.bd, [16, 12, 40], 0.45); foam = mx(mx(P.sn, [255, 255, 255], 0.5 * wd), P.wat, 0.1); WF = by([0.12, 0.15, 0.7, 0.12, 0.04, 0.15, 0.2, 0.2, 0.2, 0.1, 0.06, 0.9]);
  sunV = wu * by([1, 0.95, 1, 0, 0.5, 0, 0, 1, 0, 0.45, 0.6, 0.3]); moonV = wn * by([1, 0.95, 0.95, 0, 0.1, 0, 0, 1, 0, 0.3, 0, 0]);
  dark = wu * by([0.36, 0.3, 0.38, 0.28, 0.3, 0.24, 0.3, 0.32, 0.26, 0.2, 0.34, 0.38]) + wn * by([0.36, 0.34, 0.36, 0.42, 0.38, 0.36, 0.38, 0.28, 0.38, 0.28, 0.36, 0.42]) + wd * by([0, 0, 0, 0.05, 0.12, 0.06, 0.12, 0, 0.1, 0, 0.03, 0.14]);
  u = S.tk > 5 ? 1 : 0; to('lvl', LVL[pg], 0.55 * u); to('sn', pg === 9 ? 1 : 0, 0.09 * u); to('ice', pg === 8 ? 1 : 0, 0.09 * u); to('pile', pg === 7 ? 1 : 0, (pg === 7 ? 0.07 : 0.1) * u); to('wet', WET[pg], 0.1 * u); to('shut', pg === 11 ? 1 : 0, S.tk > 3 ? 0.4 : 0); to('frz', FRZ[pg], (FRZ[pg] > S.frz ? 0.045 : 0.07) * u); to('pet', PET[pg], 0.06 * u);
  n = LAMPS(); for (i = 0; i < 3; i++) S.lamp[i] += clamp(n[i] - S.lamp[i], -0.35 * dt, (S.ck > 2 + (2 - i) * 2 ? 0.5 : 0) * dt);
  S.cx += dt * (0.8 + 3 * w[2] + 1.6 * w[11]); S.cs += dt * 7;
  if (pg === 9 && S.sn > 0.5) for (i = 0; i < S.ly.length; i++) if (S.sn > 0.5 + hs(i) * 0.4) S.ly[i][2] = 0;
}
function LAMPS() { return T3 > 0 ? [1, 0, 1] : pg === 4 ? [1, 0, 0.75] : pg === 11 || pg === 6 ? [0, 0, 1] : pg === 5 || pg === 8 ? [0, 0, 0.7] : [0, 0, 0]; }

W3.add({ id: 'plumgarden', name: 'Plum Garden', how: 'One old plum tree crosses the picture very close to the eye and shows every weather: open blossom, petals torn away, drips, slush, a load of snow. Through its branches a garden with nobody in it: petals turn on a pond, a plank bridge and stepping stones lead to a tea house, and a bamboo spout fills, tips and knocks',
  ev: [{ id: 'swallows', mean: 900, dur: 11, ok: function (z) { return z.day && !z.storm && !z.rain; }, draw: function (e) { for (var i = 0; i < 3; i++) ebird(Math.round(134 - e.p * 142 + i * 7), Math.round(20 - e.p * 6 + Math.sin(e.p * 9) * 2 - (i % 2) * 4), Math.floor(e.tt * 2 + i * 0.6) % 2, '#58548c', 1); } }],
  draw: function (c, o) {
    begin(c, o); sway(); var i, ff = w[4], fc = mx(P.s3, P.s2, 0.35), hz;
    sky(); garden(); hz = r[6] * 0.3; veil(20, 50, 0.7 * ff + hz, fc); wisps([33, 41, 46], 0.55 * ff, fc, 1.6); house(); roof(); veil(22, 52, (0.5 + 0.22 * Math.sin(t * 0.24)) * ff, fc); bridge(); lantern(); stones(); cloudShade(); veil(37, 62, 0.34 * ff, fc); wisps([37, 48, 55], 0.65 * ff, fc, 2.6); knocker();
    for (i = 0; i < GL.length; i++) glo(GL[i][0], GL[i][1], GL[i][2], GL[i][3], GL[i][4]);
    twigs(); bough(); cap(); flowers(); bird(); runoff(); petals(); fall(); S.fresh = 0;
  } });
})(Math);
