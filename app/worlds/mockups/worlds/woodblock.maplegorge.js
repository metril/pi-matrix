/* Maple Gorge: a tall white fall between burning maples, an empty rope bridge high across it, a tea house on posts. Nobody is here; leaves do the acting: they fall, settle, gather in the pool and race away. The height of the water tells the weather. */
(function (Math) {
var W = 128, H = 64, N = W * H, PI = Math.PI, TAU = PI * 2, fl = Math.floor, rn = Math.round;
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function sm(p, a, b) { var t = clamp((p - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }
function hs(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mx(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
function mod(a, b) { return ((a % b) + b) % b; }
function noise(x, y) { var i = fl(x), j = fl(y), u = x - i, v = y - j; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); return lerp(lerp(hs(i + j * 57), hs(i + 1 + j * 57), u), lerp(hs(i + j * 57 + 57), hs(i + 58 + j * 57), u), v); }
/* a line through points [y, x, y, x ...] read at y */
function along(A, y) { for (var i = 0; i < A.length - 2; i += 2) if (y < A[i + 2]) return lerp(A[i + 1], A[i + 3], clamp((y - A[i]) / (A[i + 2] - A[i]), 0, 1)); return A[A.length - 1]; }

/* the bird and the near leaves are cut on a block of their own first, so each gets one clean contour */
var TB = new Float32Array(N * 3), TM = new Uint8Array(N), ton = 0, bx0, bx1, by0, by1;
function q(x, y, c, a) {
  x = fl(x); y = fl(y); if (x < 0 || y < 0 || x >= W || y >= H) return; var n = y * W + x, i = n * 3, d = fb;
  if (ton) { d = TB; if (!TM[n]) { if (a < 1) return; TM[n] = 1; if (x < bx0) bx0 = x; if (x > bx1) bx1 = x; if (y < by0) by0 = y; if (y > by1) by1 = y; } }
  if (a === undefined || a >= 1) { d[i] = c[0]; d[i + 1] = c[1]; d[i + 2] = c[2]; } else if (a > 0) { d[i] += (c[0] - d[i]) * a; d[i + 1] += (c[1] - d[i + 1]) * a; d[i + 2] += (c[2] - d[i + 2]) * a; }
}
function bar(x, y, w, h, c, a) { x = rn(x); y = rn(y); w = rn(w); for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) q(x + i, y + j, c, a); }
function ln(x0, y0, x1, y1, c, a) { x0 = rn(x0); y0 = rn(y0); x1 = rn(x1); y1 = rn(y1); var n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0)), i; for (i = 0; i <= n; i++) q(rn(lerp(x0, x1, n ? i / n : 0)), rn(lerp(y0, y1, n ? i / n : 0)), c, a); }
function dsc(cx, cy, r, c, a, ymax) { for (var y = Math.ceil(cy - r); y <= cy + r; y++) { if (y > ymax) return; var h = Math.sqrt(Math.max(0, r * r - (y - cy) * (y - cy))); for (var x = Math.ceil(cx - h); x <= cx + h; x++) q(x, y, c, a); } }
function cutOn() { ton = 1; bx0 = 999; by0 = 999; bx1 = -1; by1 = -1; }
function cutOff(ink, ia, rim, ra, side) {
  ton = 0; if (bx1 < 0) return; var x, y, n, i, x0 = Math.max(0, bx0 - 1), x1 = Math.min(W - 1, bx1 + 1), y0 = Math.max(0, by0 - 1), y1 = Math.min(H - 1, by1 + 1);
  for (y = y0; y <= y1; y++) for (x = x0; x <= x1; x++) {
    n = y * W + x; i = n * 3;
    if (TM[n]) { fb[i] = TB[i]; fb[i + 1] = TB[i + 1]; fb[i + 2] = TB[i + 2]; if (ra > 0.03 && (x + side < 0 || x + side >= W || !TM[n + side])) { fb[i] += (rim[0] - fb[i]) * ra; fb[i + 1] += (rim[1] - fb[i + 1]) * ra; fb[i + 2] += (rim[2] - fb[i + 2]) * ra; } }
    else if (x > 0 && TM[n - 1] || x < W - 1 && TM[n + 1] || y > 0 && TM[n - W] || y < H - 1 && TM[n + W]) { fb[i] += (ink[0] - fb[i]) * ia; fb[i + 1] += (ink[1] - fb[i + 1]) * ia; fb[i + 2] += (ink[2] - fb[i + 2]) * ia; }
  }
  for (y = by0; y <= by1; y++) for (x = bx0; x <= bx1; x++) TM[y * W + x] = 0;
}
var GM = {};
function glo(cx, cy, r, c, a) {
  cx = rn(cx); cy = rn(cy); var g = GM[r], n = 2 * r + 1, x, y, d, i; if (a <= 0.01) return;
  if (!g) { g = GM[r] = new Float32Array(n * n); for (y = -r; y <= r; y++) for (x = -r; x <= r; x++) { d = Math.max(0, 1 - Math.sqrt(x * x + y * y) / r); g[(y + r) * n + x + r] = d * d * (1.6 - 0.6 * d); } }
  for (y = Math.max(0, cy - r); y <= Math.min(H - 1, cy + r); y++) for (x = Math.max(0, cx - r); x <= Math.min(W - 1, cx + r); x++) { d = g[(y - cy + r) * n + x - cx + r] * a; if (!d) continue; i = (y * W + x) * 3; fb[i] += c[0] * d * (1 - fb[i] / 255); fb[i + 1] += c[1] * d * (1 - fb[i + 1] / 255); fb[i + 2] += c[2] * d * (1 - fb[i + 2] / 255); }
}
function rows(st) { var o = [], i = 0, y; for (y = 0; y < H; y++) { while (i < st.length - 2 && y >= st[i + 1][0]) i++; o.push(mx(st[i][1], st[i + 1][1], clamp((y - st[i][0]) / (st[i + 1][0] - st[i][0]), 0, 1))); } return o; }
function h3(c) { return [parseInt(c.charAt(0), 16) * 17, parseInt(c.charAt(1), 16) * 17, parseInt(c.charAt(2), 16) * 17]; }
function cols(o) { for (var z in o) o[z] = C(o[z]); return o; }

/* ---- the prints. One row per weather: clear partly windy cloudy fog rain downpour hail sleet snow lightning storm.
   sky at y 0 11 20 29 | rock lit, body, dark | red leaves light to dark | gold leaves light to dark | water light, body, deep, foam | path, path shade | wood, dark | shingles light to dark | ink, low light, snow, snow shade ---- */
var PN = 's0 s1 s2 s3 r0 r1 r2 a0 a1 a2 g0 g1 g2 w0 w1 w2 fo l0 l1 b0 b1 t0 t1 t2 ik lo sn ss'.split(' ');
var PAL = [[
 '4ad 8ce cee fed|ccd 99b 669|f86 e43 a24|fd6 fa3 d63|ade 5bc 38a fff|fdb c99|d96 844|7ad 48a 367|235 ffc fff bcf',
 '16c 4af 9df eff|cce 88b 558|f75 d23 924|fe6 f93 c52|9df 3ae 16a fff|fec b8a|e96 833|6bd 379 256|125 ffc fff bcf',
 '59e 9cf dee ffd|ddd aab 77a|f96 f53 b33|fe7 fc3 e73|cef 7cd 4ac fff|fdb caa|ea7 954|8be 59b 478|246 ffd fff bdf',
 '9ab bbc ccc ddc|bbb 99a 778|e76 c43 834|fc7 d94 b64|bcd 8ac 58a eee|dcb a99|b87 755|89a 678 556|345 fed eee bbc',
 'cdd dde eee fee|ddd bbc 99a|eaa d77 a67|fda eb7 c96|dee bcd 9ab fff|edd bbb|cb9 987|abc 89a 789|567 fed fff cdd',
 '346 468 68a 9bc|89a 668 446|d55 a34 624|da6 b74 853|8bb 488 266 def|a99 767|a65 634|58a 368 246|123 fd9 def 9ab',
 '668 88a aab bbb|9ab 778 667|d65 b34 734|db6 b75 965|dcb a98 778 fed|b99 888|a76 655|789 567 446|334 fda eee aab',
 '029 26c 6ae dff|ace 78b 45a|f76 e34 a25|fe7 f93 c53|aef 4ad 27a fff|dde 99c|d97 745|6bf 38b 257|024 ffd fff bdf',
 '889 99a aaa cbb|aab 889 667|b78 956 646|cb9 a87 876|abb 789 567 dde|ccc 99a|a87 755|889 667 556|334 fec eee bbc',
 '8ae ace cde eef|bce 99c 77a|f76 d34 a35|fc7 e94 c64|bde 69c 47a fff|eef bce|c87 756|7ad 58a 468|246 fee fff bcf',
 '088 3bb 9dc fea|bcd 88a 558|f75 e33 a24|fd5 f92 c52|bee 5bb 288 fff|fda b88|e95 843|6bc 389 266|134 ffb fff bce',
 '446 668 88a fe9|89b 678 557|e64 b33 734|da5 b74 854|9bc 588 367 eff|aa9 878|a75 644|69a 478 357|123 fd8 dde aac'
], [
 '637 c56 f95 fe8|a7b 639 426|f95 d34 725|fd7 e74 934|fb8 859 437 fec|e98 956|c64 523|77b 548 336|214 fe8 fdb c9b',
 '23a 66d c9e fcb|b9d 75a 437|f97 c45 726|fc9 e85 955|fba 77c 448 fdd|daa 868|b67 435|78d 55a 337|125 fda fdd b9c',
 '057 2a9 ae9 ffa|bb9 768 446|fa6 e53 834|fe8 fa3 a53|ffb 5a9 367 ffd|dc8 875|d84 644|6ba 478 256|023 ffa ffd bb9',
 '447 66a a9b fa7|b9b 669 447|e76 b45 735|fb7 c75 856|ea9 78a 558 fdc|ca9 978|b76 635|88b 569 347|124 fa7 dcd a9b',
 'a89 c9a ebb fdb|dbb b9a 978|e98 c77 956|fc9 da7 b87|fdc cab a9a fee|ecb baa|b98 877|aab 889 779|546 fd9 fed dbb',
 '136 357 589 b98|889 657 435|c65 934 523|c96 964 643|b98 468 246 dcc|a88 766|a64 523|579 357 235|013 fb6 ddd 88a',
 '435 647 868 a88|967 756 545|b66 845 535|b87 976 755|c98 976 755 dcb|a88 877|a65 634|768 557 446|213 fa7 ddd 99b',
 '02a 26d 9ae fe9|cad 77a 447|f95 d35 727|fe7 e84 955|fea 58c 249 ffe|ecb 978|d75 636|69e 47b 338|014 fe9 fee a9d',
 '535 757 978 caa|a99 878 656|b77 856 645|cb8 987 766|cab 878 657 ecc|baa 988|a76 645|878 667 546|324 fcb dcc a9a',
 '47b 8ad ecd fdc|cbd 99b 669|f87 c45 836|fc9 d85 965|fcc 89c 57a fee|fdd bac|b76 646|89c 68a 569|235 fdb fee b9d',
 '316 737 d66 fb6|a8a 748 437|fa6 e44 735|fd7 e74 845|fb8 a58 536 fdb|e98 956|d64 523|97a 658 436|214 fd8 fdb c9a',
 '325 547 867 fa5|96a 548 336|d54 a34 624|d85 a54 744|c9b 76a 447 ecc|a79 758|a54 523|77a 448 336|113 fa6 dcc a8b'
], [
 '027 13a 35c 69e|8ae 459 236|e79 a36 526|da9 a67 646|bdf 37a 146 def|9ac 568|a68 434|59c 368 145|013 eef def 79c',
 '036 068 299 7cc|7cc 477 255|d78 936 425|cb8 875 555|bee 288 156 dff|9bb 577|976 434|4aa 277 155|012 eff dff 7ab',
 '216 43a 76c baf|aae 669 447|f8a c47 737|eba b78 757|ccf 65b 338 eef|aac 779|a78 545|88d 55a 337|103 fef eef 98c',
 '335 447 569 78b|78a 458 336|b67 845 634|b97 876 665|8ac 469 347 bcd|89b 568|976 644|68a 457 346|012 fd8 bcd 78a',
 '589 7ab 9bb bcc|abb 899 688|c89 a67 868|cba a98 887|bdd 8ab 79a dee|abb 899|987 666|79a 689 578|234 fea eff 9bb',
 '024 146 368 58a|577 456 245|b56 734 423|a86 764 543|8bb 256 134 9cc|678 456|864 423|367 245 134|012 fc7 bcd 79a',
 '347 458 568 679|779 567 456|a67 756 545|a88 877 666|aa9 777 566 ccc|789 567|875 544|668 556 445|123 fc8 cde 89b',
 '02a 04d 28e 9ef|adf 47b 249|f79 b38 627|fc8 b77 747|cff 29c 058 eff|bdf 68a|b79 546|5bf 27b 149|014 fff fff 8be',
 '435 546 767 988|988 767 656|a78 757 656|baa 988 877|a9a 767 656 cbc|aaa 878|976 655|878 667 556|213 fc9 ddd 99a',
 '247 469 79c bcf|ace 78a 569|e79 a47 747|ebb b88 868|cef 58a 369 fff|cdf 9ad|987 656|7ad 58a 468|124 ffd eff 9be',
 '114 228 34a 77c|68b 447 236|b48 846 535|a88 766 646|9ae 55a 338 bbe|88a 558|866 534|66a 447 336|013 fdc cce 88b',
 '114 225 358 7ab|579 357 236|b46 823 524|a85 855 644|8bc 368 246 bdd|678 456|965 523|569 347 236|012 fb7 abc 679'
]].map(function (h) { return h.map(function (l) { return l.replace(/\|/g, ' ').split(' ').map(h3); }); });

/* ---- the fixed place: a tall fall drops from the far right wall, runs under a rope bridge and races towards us; a still pool lies on the left, a tea house stands on posts high on the right rock ---- */
var GY = 29, BX0 = 40, BX1 = 91, SX = 66, MX = 84, MY = 9;
var EL = [0, 17, 8, 20, 14, 24, 20, 30, 27, 35, 28, 42, 33, 42, 34, 39, 40, 36, 46, 34, 49, 30, 52, 20, 56, 12, 60, 8, 64, 6], ER = [0, 110, 8, 107, 15, 103, 22, 99, 27, 95, 28, 89, 33, 89, 34, 92, 42, 94, 48, 97, 52, 104, 57, 113, 64, 120];
var ML = [0, 0, 11, 22, 14, 32, 18, 40, 21, 45, 25, 48, 30, 51, 36, 55, 42, 60, 48, 65], MR = [0, 128, 7, 108, 11, 100, 14, 92, 17, 88, 20, 86, 21, 79, 22, 76, 23, 71, 28, 69, 36, 68, 48, 67];
var CX = [45, 81, 48, 78, 51, 73, 55, 70, 60, 71, 64, 75], HWD = [45, 8, 48, 11, 51, 17, 55, 26, 60, 34, 64, 41];
var REG = new Uint8Array(N), TD = new Uint8Array(N), TG = new Uint8Array(N), RIM = new Float32Array(N), SNW = new Float32Array(N), NZ = new Float32Array(N), LAND = [], LCUT = [], RUN = [], LIT = new Uint8Array(N), GR = new Float32Array(N);
/* water: where, which streamline, how long from the fall, standing froth, distance to the bank, how high the flood must be, light path, stillness, maple mirrored */
var WN = [], WU = [], WV = [], WB = [], WE = [], WK = [], WP = [], WS = [], WM = [], NT = new Float32Array(64 * 256);
var ROCKS = [[60, 51.6, 5.4, 4.6], [91.5, 55, 6, 5], [76, 57, 5, 2.8], [49, 62, 6.5, 3.6]], RK = [];
var BN = new Float32Array(256 * 96), PADS = [], HB = [], HR = [], CLOUD = [], TRUNK = [], SPRAY = [], LEAF = ['.......l.......', '......lla......', '..l...lla...a..', '..lll.laa.aaa..', '...lllalaaaa...', 'l..llaabaaaa..a', 'lllllaabaaaaaaa', '.laaaabbbaaaaa.', '..laaaabaaaaa..', '...laaabaaaa...', '..laa..b..aaa..', '.......b.......', '.......b.......'];
function flowT(y) { return Math.log(y - 35) / 1.05; }
/* speed of the water at x, y: down the middle line, spreading as it comes nearer */
function vel(x, y) { var v = (y - 35) * 1.05, a = along(CX, y), b = along(HWD, y), k = (x - a) / b; return [v * (along(CX, y + 1) - a + k * (along(HWD, y + 1) - b)), v]; }
(function () {
  var x, y, i, j, n, u, v, e1, S, d, k, r, id, wallL, wallR, farL, farR;
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) { n = y * W + x; NZ[n] = clamp(0.5 + (noise(x / 8, y / 1.6) - 0.5) * 1.2, 0.02, 0.98); GR[n] = 0.012 * Math.sin((y + 4 * noise(x / 40, y / 13)) * 2.1); }
  /* the storm cloud's marbling, tiled so it can drift for ever */
  for (y = 0; y < 96; y++) for (x = 0; x < 256; x++) { var c0 = x >> 3, e0 = (x & 7) / 8, r0 = fl(y / 8), g0 = (y & 7) / 8, H4 = function (a, b) { return hs((a & 31) + b * 57); }; e0 = e0 * e0 * (3 - 2 * e0); g0 = g0 * g0 * (3 - 2 * g0); BN[y * 256 + x] = lerp(lerp(H4(c0, r0), H4(c0 + 1, r0), e0), lerp(H4(c0, r0 + 1), H4(c0 + 1, r0 + 1), e0), g0); }
  /* cliffs are tall pillars, each broken at heights of its own: a lit face, a body, a dark side, a ledge on every break */
  function pillars(sd, w0, w1, h0) { var o = [], b = -6, m = 0; while (b < 134) { var z = w0 + hs(sd + m * 1.7) * w1; o.push([b, b + z, hs(sd + m * 3.3) * 30, h0 * (0.7 + 0.8 * hs(sd + m * 5.1)), hs(sd + m * 7.9)]); b += z; m++; } return o; }
  function face(P, x, y, sl, n) {
    var X = x + (y - 32) * sl, p, i, f, g, tone, dt0, b;
    for (i = 0; X >= P[i][1]; i++); p = P[i]; f = (X - p[0]) / (p[1] - p[0]); g = mod(y + p[2], p[3]); b = hs(p[4] * 91 + fl((y + p[2]) / p[3]) * 3.7);
    tone = f < 0.36 ? 0 : f < 0.8 ? 1 : 2; if (b < 0.38 && tone < 2) tone++; dt0 = f > 0.64 ? 0 : f > 0.24 ? 1 : 2; if (b > 0.7 && dt0 < 2) dt0++;
    if (g < 1) tone = dt0 = 0; else if (g > p[3] - 1.3) tone = dt0 = 2;
    TD[n] = tone; TG[n] = X < 64 ? dt0 : 2 - dt0; if (X >= 64) TG[n] = g < 1 ? 0 : g > p[3] - 1.3 ? 2 : f < 0.36 ? (b > 0.7 ? 1 : 0) : f < 0.76 ? (b > 0.7 ? 2 : 1) : 2;
    SNW[n] = g < 1 ? 0.12 + 0.25 * b : g < 2.2 + b * 1.5 ? 0.35 + 0.4 * hs(x * 1.9 + b) : f < 0.3 && b > 0.5 ? 0.9 : 9;
  }
  var TUFT = [[46, 23, 6, 2.2], [51, 33, 7, 2.6], [58, 41, 6, 2.2], [71, 26, 4, 2], [70, 37, 5, 2.2]];
  var near = pillars(3, 5, 6, 12), far = pillars(41, 4, 4, 10);
  for (y = 0; y < H; y++) {
    r = y > 26 && y < 34 ? 0 : 1; wallL = along(EL, y) + (hs(fl(y / 3) * 3.1) - 0.5) * 2 * r; wallR = along(ER, y) + (hs(fl(y / 3) * 5.3) - 0.5) * 2 * r; farL = along(ML, y) + (hs(fl(y / 2) * 2.3) - 0.5) * 1.4; farR = along(MR, y) + (hs(fl(y / 3) * 6.1) - 0.5) * 1.2;
    for (x = 0; x < W; x++) {
      n = y * W + x; TD[n] = TG[n] = 1; SNW[n] = 9;
      if (x < wallL || x >= wallR) {
        d = x < 64 ? wallL - x : x - wallR; REG[n] = 1; face(near, x, y, x < 64 ? 0.1 : -0.08, n); RIM[n] = d < 1.5 ? 1 : 0;
        if (y > 27 && y < 31 && (x < 43 || x > 88)) { REG[n] = 2; SNW[n] = 0.1 + 0.3 * NZ[n]; TD[n] = y === 30 ? 1 : 0; } else if (y > 30 && y < 32.4 + noise(x / 4, 9) * 3 - 1.4 && (x < 43 || x > 88)) { TD[n] = TG[n] = 2; SNW[n] = 9; }
        if (x < 64 && y > 49) { TD[n] = TG[n] = noise(x / 9, y / 3) > 0.5 ? 1 : 2; SNW[n] = 0.12 + 0.6 * noise(x / 8 + 3, y / 2); }
      } else if (x < farL || x >= farR) {
        d = x < 64 ? farL - x : x - farR; REG[n] = 3; face(far, x, y, x < 64 ? 0.14 : -0.05, n); RIM[n] = d < 1.2 ? 1 : 0;
        /* maples cling to the farther walls in a few broad tufts */
        v = 0; TUFT.forEach(function (z) { u = (x - z[0]) / z[2]; j = (y - z[1]) / z[3]; v = Math.max(v, 1.3 - u * u - j * j * (j > 0 ? 1.6 : 1) + (noise(x / 2.2 + z[0], y / 1.4) - 0.5) * 0.9); }); v = 0.45 + v * 0.36; if (v > 0.6) { REG[n] = x < 64 ? 6 : 7; TD[n] = v > 0.78 ? 0 : v > 0.67 ? 1 : 2; SNW[n] = v > 0.7 ? 0.4 : 9; }
      } else {
        /* three ridges, each paler than the one before it */
        i = 27.5 - 6 * Math.max(0, 1 - Math.abs(x - 50) / 9) - 2.6 * Math.max(0, 1 - Math.abs(x - 72) / 8); j = 29.5 - 2.4 * Math.max(0, 1 - Math.abs(x - 61) / 9) + 0.5 * Math.sin(x * 0.7); k = 33 - 1.6 * Math.sin((x - 48) * 0.16);
        if (y >= k) REG[n] = 9; else if (y >= j) REG[n] = 5; else if (y >= i) REG[n] = 4;
      }
    }
  }
  /* the river bed: the fast stream, the pool to the left of it, and the banks a flood climbs */
  for (y = 41; y < H; y++) for (x = 0; x < W; x++) {
    n = y * W + x; var top = 46 + 3.6 * sm(70 - x, 4, 34) + 0.8 * noise(x / 5, 3), lo = along(EL, y) + 1.5 * noise(y / 3, 7), hi = along(ER, y), out = Math.max((top - y) * 2, lo - x, x - hi, 0); if (out > 7 || y < 44 || x > 70 && x < 95 && y < 46) continue;
    u = (x - along(CX, y)) / along(HWD, y); WN.push(n); WU.push(mod(u * 21 + 32, 63.99)); WV.push(flowT(y) * 16); WK.push(out / 7); WE.push(Math.min(y - top + 1, x - lo + 1, hi - x)); if (!out) REG[n] = 0;
    k = 0; for (j = 0; j < ROCKS.length; j++) { r = ROCKS[j]; v = (r[0] - along(CX, r[1])) / along(HWD, r[1]); d = flowT(y) - flowT(r[1]); if (d > -0.02 && Math.abs(u - v) < (r[2] + 1) / along(HWD, r[1])) k = Math.max(k, Math.exp(-d / 0.3)); }
    d = 0; [[48.6, 0.9, 0], [53.2, 1.2, 5], [58.8, 1.5, 9]].forEach(function (z) { var q0 = y + 2.6 * u * u + 2 * (noise(u * 3 + z[2], z[2]) - 0.5) - z[0], m = sm(noise(u * 4 + z[2] * 2, 2), 0.25, 0.6); d += m * (0.34 * Math.exp(-q0 * q0 / z[1]) - 0.3 * Math.exp(-Math.pow(q0 - 1.9 * z[1], 2) / z[1])); });
    WB.push(0.42 * k + d + 0.12 * sm(50 - y, 0, 4)); WS.push(clamp(Math.max(-1.02 - u, u - 1.08) * 5 + (noise(x / 4, y / 1.5) - 0.5) * 0.8, 0, 1)); d = Math.abs(x - (along(CX, y) - 3)) / (3 + (y - 45) * 0.5); WP.push(clamp(1.3 - d, 0, 1));
    WM.push(u < -0.9 ? clamp(1 - Math.abs(x - 27 - 3 * Math.sin(y * 1.9)) / 13, 0, 1) * clamp(1 - (y - 49) / 9, 0, 1) : 0);
  }
  for (n = 0; n < N; n++) if (REG[n]) LAND.push(n);
  var L4 = [[], [], [], []]; LAND.forEach(function (n) { L4[(n >> 7) & 3].push(n); }); LAND = Int32Array.from(L4[0].concat(L4[1], L4[2], L4[3])); LCUT = [0, L4[0].length, L4[0].length + L4[1].length, L4[0].length + L4[1].length + L4[2].length, LAND.length];
  /* leaf litter lies in drifts, not in dots */
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) LIT[y * W + x] = noise(x / 3.2, 5) > 0.55 && y < 30 ? 1 : 0;
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) if (REG[y * W + x]) { i = x; while (x < W && REG[y * W + x]) x++; RUN.push((y * W + i) * 3, (y * W + x) * 3); }
  for (i = 0; i < 64; i++) for (j = 0; j < 256; j++) { var g = function (a, b, m) { return hs(mod(a, 16) + mod(b, m) * 31.7 + m); }, f = function (a, b, m) { var p = fl(a), o = fl(b), c = a - p, e = b - o; c = c * c * (3 - 2 * c); e = e * e * (3 - 2 * e); return lerp(lerp(g(p, o, m), g(p + 1, o, m), c), lerp(g(p, o + 1, m), g(p + 1, o + 1, m), c), e); }; NT[j * 64 + i] = 0.8 * f(i / 4, j / 9.143, 28) + 0.2 * f(i / 4 + 5, j / 4, 64); }
  ROCKS.forEach(function (r, m) { for (y = fl(r[1] - r[3]); y <= r[1] + 1; y++) for (x = fl(r[0] - r[2]); x <= r[0] + r[2]; x++) { u = (x + 0.5 - r[0]) / r[2]; v = (y - r[1] + r[3]) / (r[3] + 1); if (Math.abs(u + 0.2 * (1 - v)) > 0.45 + 0.6 * v + (hs(m * 7 + y) - 0.5) * 0.24) continue; RK.push([x, y, v < 0.3 ? 0 : u < 0.2 - v * 0.3 ? 1 : 2, m]); } });
  /* leaf pads: flat tiers with pointed, broken edges */
  function pad(cx, cy, w, h, fam, sd, fx, back) {
    var P = [], tp, bt, u, x, y, t, v, near = cx < 64 ? 1 : -1;
    for (x = -w; x <= w; x++) { u = x / w; v = 1 - Math.pow(Math.abs(u), 2.6); tp = -h * v * (0.45 + 0.75 * noise(x / 3.3 + sd * 7, sd)) - (hs(x * 1.7 + sd) > 0.62 ? 1 : 0); bt = h * 0.62 * v * (0.4 + 0.9 * noise(x / 2.7 + sd * 3, sd + 5)) + (hs(x * 2.9 + sd) > 0.6 ? 1 : 0) + (Math.abs(u) > 0.7 ? 1.2 * Math.abs(u) : 0); tp = rn(tp + (Math.abs(u) > 0.7 ? 1 : 0)); bt = rn(bt);
      for (y = tp; y <= bt; y++) { v = (y - tp) / (bt - tp + 1.5) + 0.75 * (noise((x + sd * 13) / 2.6, (y + sd * 5) / 1.5) - 0.5); t = y === bt ? 2 : v < 0.3 ? 0 : v < 0.7 ? 1 : 2; P.push([x, y, t + 3 * (y - tp < 2 && (near > 0 ? u > 0.1 : u < -0.1) || near * u > 0.8 ? 2 : near * u > 0.3 ? 1 : 0), y - tp < 1.5 + 1.5 * noise(x / 2 + sd, 3) ? 0.1 + 0.55 * noise(x / 3 + sd, y / 2) : y - tp < 3 ? 0.75 + 0.2 * hs(x * 3 + y) : 9]); } }
    PADS.push({ x: cx, y: cy, w: w, fam: fam, ph: hs(sd * 2.7) * TAU, fx: fx, a: Float64Array.from([].concat.apply([], P)), bk: back || 0 });
  }
  /* the great maple on the left, reaching out over the gorge */
  pad(3, 2, 15, 5, 1, 1, 0.5, 1); pad(18, 3, 11, 4.5, 0, 2, 0.8, 1); pad(4, 8, 14, 5, 0, 3, 0.7, 1); pad(20, 8, 13, 5, 1, 4, 1, 1); pad(32, 11, 10, 4, 0, 5, 1.4, 1); pad(8, 14, 13, 4.6, 1, 6, 0.8, 1); pad(23, 15, 12, 4, 0, 7, 1.2, 1); pad(1, 19, 8, 3.2, 0, 8, 0.8, 1); pad(39, 15, 7, 3, 1, 9, 1.7, 1);
  /* what hangs from the left cliff: one broad fall of leaves */
  pad(5, 35, 9, 3.4, 1, 12, 0.6); pad(17, 37, 8, 3.2, 0, 13, 0.8); pad(28, 40, 8, 3.2, 3, 10, 1.1); pad(8, 45, 8, 2.8, 2, 11, 0.8);
  /* gold behind and under the tea house */
  pad(124, 2, 14, 5, 3, 14, 0.5, 1); pad(111, 3, 11, 4.6, 2, 15, 0.8, 1); pad(101, 7, 9, 3.8, 3, 17, 1.2, 1); pad(97, 11, 5, 2.4, 2, 18, 1.2, 1); pad(100, 37, 8, 3.2, 2, 19, 1.1); pad(113, 40, 10, 3.6, 3, 20, 0.9); pad(124, 46, 9, 3.6, 1, 21, 0.7);
  pad(120, 62, 10, 4, 1, 24, 1);
  [[14, 28, 16, 21, 5], [16, 21, 24, 15, 3], [15, 22, 8, 15, 3], [22, 16, 35, 12, 2], [12, 28, 13, 27, 8]].forEach(function (z) { n = Math.max(Math.abs(z[2] - z[0]), Math.abs(z[3] - z[1])) * 2; for (i = 0; i <= n; i++) for (j = 0; j < z[4]; j++) TRUNK.push([rn(lerp(z[0], z[2], i / n)) + j, rn(lerp(z[1], z[3], i / n)), j === 0 ? 1 : j === z[4] - 1 ? 2 : 0]); });
  /* one bough close to the eye, bottom right */
  SPRAY = [[118, 46, 0, 3], [99, 56, 1, 2], [111, 51, 0, 0]];
  /* the tea house: paper windows, a railed deck on posts */
  function R(l, x, y, w, h, k) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) if (x + i >= 0 && x + i < W && y + j < H) l.push([(y + j) * W + x + i, k, x + i, y + j]); }
  R(HB, 101, 12, 27, 9, 'wd'); R(HB, 103, 14, 10, 6, 'pa'); R(HB, 117, 14, 10, 6, 'pa'); [106, 109, 120, 123].forEach(function (x) { R(HB, x, 14, 1, 6, 'fr'); }); R(HB, 103, 17, 10, 1, 'fr'); R(HB, 117, 17, 10, 1, 'fr');
  R(HB, 99, 23, 29, 2, 'un'); [99, 107, 115, 123].forEach(function (x) { R(HB, x, 23, 2, 6, 'po'); }); R(HB, 101, 26, 27, 1, 'bn'); R(HB, 97, 21, 31, 1, 'fl'); R(HB, 97, 22, 31, 1, 'po'); R(HB, 97, 18, 1, 3, 'po'); R(HB, 101, 12, 1, 9, 'po');
  for (i = 0; i < 3; i++) R(HB, 91 + i * 2, 26 - i * 2, 7 - i * 2, 2, i % 2 ? 'st' : 'su');
  for (y = 4; y < 13; y++) { u = (y - 4) / 8; e1 = rn(106 - 11 * Math.pow(u, 1.5)); for (x = e1; x < W; x++) { id = y === 4 ? 'rd' : y > 10 ? (y === 11 ? 't0' : (x % 2 ? 't2' : '')) : (y - 4) % 3 === 0 ? 't2' : noise(x / 5, y / 3) > 0.6 || x < e1 + 2 ? 't0' : 't1'; if (id) HR.push([y * W + x, id, x, y]); } }
  R(HR, 105, 3, 23, 1, 'rd');
})();
/* ---- everything below draws one frame of the picture whose memory is s ---- */
var s, P, t, dt, w, r, wd, wu, wn, T3, pg, ik, low, snow, GL, bg, stp = 0, toneInk, toneA = 0, sunV, moonV, dark, WHITE = [255, 255, 255], FIRE = [255, 150, 60], LAMP = [255, 226, 140], MOON = [252, 246, 224];
var WIND = [0.06, 0.12, 0.85, 0.05, 0.02, 0.08, 0.1, 0.2, 0.12, 0.03, 0.01, 1.6], LEVEL = [0.2, 0.2, 0.2, 0.1, 0.1, 0.5, 1, 0.3, 0.3, 0, 0, 0.8], RUSH = [1, 1, 1.05, 0.85, 0.7, 1.15, 1.5, 1, 0.85, 0.65, 0.7, 1.35], FROTH = [0, 0, 0.03, -0.03, -0.04, 0.02, 0.1, 0.02, -0.02, -0.05, -0.04, 0.09];
function tn(c) { if (c._s !== stp) { c._s = stp; c._v = mx(c, toneInk, toneA); } return c._v; }
function by(A) { for (var z = 0, i = 0; i < 12; i++) z += A[i] * w[i]; return z; }
function go(key, to, sp) { s[key] += clamp(to - s[key], -sp * dt, sp * dt); return s[key]; }
function share(v) { var z = 0, i, o = new Float64Array(v.length); for (i = 0; i < v.length; i++) { o[i] = v[i] < 0.005 ? 0 : v[i] * v[i] * (3 - 2 * v[i]); z += o[i]; } for (i = 0; i < v.length; i++) o[i] /= z; return o; }
function sl(i) { return 1 - sm(s.mv[i], 0, 1); }
function lampAt(x, y) { return y < 34 ? 0.6 * s.lamp * Math.max(0, 1 - Math.abs(x - 108) / 26) : 0; }
function set(x, y, L) { stp++; toneInk = mx(ik, P.r2, 0.5); toneA = clamp(dark - lampAt(x, y) * (wn + 0.7 * wu + 0.3 * wd) - (L || 0), 0, 0.8); if (w[4] > 0) { toneInk = mx(toneInk, P.s3, w[4]); toneA += 0.32 * w[4]; } }
/* the light always comes out of the gap: low sun, moon or the flashes */
function done(ia, x) { var L = Math.max(sunV * 0.75, s.fa * 0.75), sd = x < SX ? 1 : -1; if (L > moonV * 0.5) cutOff(ik, ia, low, L, sd); else cutOff(ik, ia, snow, moonV * 0.55, sd); }

function skyFill() { var y, x, u, i, e, g; for (y = 0; y < 44; y++) for (u = bg[y], i = (y * W + 14) * 3, e = i + 98 * 3, x = y * W + 14; i < e; i += 3, x++) { g = 1 + GR[x]; fb[i] = Math.min(255, u[0] * g); fb[i + 1] = Math.min(255, u[1] * g); fb[i + 2] = Math.min(255, u[2] * g); } }
function streak(X, y, L, c, a, h) { var x, u, th, j; for (x = Math.max(14, fl(X)); x < Math.min(112, X + L); x++) { u = (x - X) / L; th = (h || 2) * Math.pow(Math.sin(u * PI), 0.5) + 0.5 * Math.sin(u * 9 + y); for (j = 0; j < th; j++) q(x, y + j, c, a); } }
/* a cloud from its own outline: top and foot every few pixels */
function mass(M, X, Y, K, a) { var i, x, p, z, u, tp, bt, y, v; for (i = 0; i < M.length - 1; i++) { p = M[i]; z = M[i + 1]; for (x = p[0]; x < z[0]; x++) { if (X + x < 14 || X + x >= 112) continue; u = (x - p[0]) / (z[0] - p[0]); u = u < 0.34 ? 0 : u < 0.67 ? 0.5 : 1; tp = rn(lerp(p[1], z[1], u)); bt = rn(lerp(p[2], z[2], u)); for (y = tp; y < bt; y++) { if (Y + y > 40) break; v = (y - tp) / (bt - tp + 2) + 0.75 * (NZ[mod(y + 20, 44) * W + mod(x + 9, 128)] - 0.5) + x * 0.003; q(X + x, Y + y, y >= bt - 1 ? K[3] : v < 0.34 ? K[0] : v < 0.58 ? K[1] : v < 0.82 ? K[2] : K[3], a); } } } }
var CP1 = [[0, 11, 13], [3, 9, 13], [7, 8, 13], [9, 4, 13], [13, 2, 13], [16, 3, 13], [19, -1, 13], [23, -3, 13], [27, -2, 13], [30, 1, 13], [33, 2, 13], [35, 6, 13], [40, 7, 13], [43, 9, 13], [49, 11, 13], [53, 12, 13]], CP2 = [[0, 5, 6], [4, 4, 6], [8, 1, 6], [12, 0, 6], [15, 3, 6], [21, 4, 6], [27, 5, 6]];
var CH1 = [[0, 0, 1], [5, 0, 4], [10, 0, 5], [15, 0, 10], [21, 0, 9], [27, 0, 15], [33, 0, 14], [39, 0, 19], [46, 0, 18], [54, 0, 22], [66, 0, 20]];
function skStars(a) { for (var i = 0, x, y; i < 30; i++) { x = 24 + fl(hs(i * 3.1) * 76); y = fl(hs(i * 7.7) * 23); if ((x - MX) * (x - MX) + (y - MY) * (y - MY) > 80) q(x, y, snow, a * (0.4 + 0.45 * hs(i)) * (0.85 + 0.15 * Math.sin(t * 0.7 + i * 2))); } }
/* wind: a few long strands lying close together, each torn off at its own length, all rising to the right */
function skGale(a, c1, c2, c3) { var i, j, x, u, L, X, y, o; for (i = 0; i < 3; i++) { u = mod(i * 62 + 34 + s.cx * (1.5 + i * 0.3), 200) - 72; for (j = 0; j < 5; j++) { L = (62 - i * 14) * (0.42 + 0.58 * hs(i * 5 + j * 2.3)); o = hs(i * 3 + j * 1.9) * 22; for (x = 0; x < L; x++) { X = (x + o) / 60; y = [21, 12, 26][i] + j - 9 * X + 2.4 * X * X; q(u + o + x, y, j < 2 ? c1 : j < 4 ? c2 : c3, 0.85 * a * Math.min(1, (L - x) / 9)); if (x > 5 && x < L * 0.6) q(u + o + x, y + 1, j < 1 ? c1 : j < 3 ? c2 : c3, 0.85 * a); } } } }
function skDull(a) { var x, y, h, u = mx(P.s0, P.s1, 0.4); for (x = 14; x < 112; x++) { h = 6 + 2.4 * Math.sin(x * 0.045 + s.cx * 0.06) + 1.2 * Math.sin(x * 0.11 + 2); for (y = 0; y < h; y++) q(x, y, P.s0, 0.6 * a); } streak(mod(100 + s.cx * 0.5, 200) - 80, 11, 66, u, 0.6 * a, 4); streak(mod(10 + s.cx * 0.4, 200) - 80, 19, 78, u, 0.45 * a, 2); if (wu > 0.02) for (y = 0; y < 3; y++) bar(56 - y * 3, 22 + y, 24 + y * 6, 1, mx(low, [255, 120, 60], 0.25), 0.8 * a * wu); }
function skPour(a) { var x, y, u, h, X, c5 = mx(P.s2, P.s1, 0.5); for (x = 14; x < 112; x++) { u = hs(fl((x + fl(s.cx * 0.7)) / 6) * 1.7); h = 16 + 16 * u; X = u > 0.5 ? P.s0 : c5; for (y = 0; y < h; y++) q(x, y, X, 0.36 * a * (1 - y / h * 0.6)); } }
function skHail(a) { var u = mx(P.s0, P.s1, 0.5); mass(CH1, rn(50 + a * 70), 0, [mx(u, P.s2, 0.4), mx(u, P.s2, 0.26), mx(u, P.s2, 0.12), mx(u, ik, 0.14)], 1); }
function skSnow(a) { var u = mx(P.s2, WHITE, 0.35 * wd); streak(mod(90 + s.cx * 0.3, 220) - 90, 7, 78, u, 0.5 * a, 4); streak(mod(10 + s.cx * 0.3, 220) - 90, 17, 90, u, 0.45 * a, 4); }
function skClear(a) { var u = mx(P.s3, snow, 0.55); streak(mod(56 + s.cx * 0.5, 170) - 50, 17, 44, u, 0.6 * a, 2); streak(mod(92 + s.cx * 0.6, 170) - 50, 12, 26, u, 0.5 * a, 1); }
function skPartly(a, c1, c2, c3) { var X = s.cx * 0.35; mass(CP1, rn(mod(X + 104, 190) - 62 - a * 100), 8, [c1, c1, c2, c3], 1); mass(CP2, rn(mod(X * 0.7 + 146, 180) - 40 + a * 120), 16, [c1, c2, c2, c3], 1); }
function rainbow() { var x, y, u, RB = [[150, 110, 210], [90, 150, 230], [110, 200, 130], [250, 236, 120], [250, 180, 80], [240, 90, 80]], a = 0.62 * sm(s.bow, 0, 1); for (y = 0; y < 40; y++) for (x = 22; x < 104; x++) { u = Math.sqrt((x - 62) * (x - 62) + (y - 42) * (y - 42)) - 29; if (u >= 0 && u < 6) q(x, y, RB[fl(u)], a); } }
function heavens() {
  var a, x, y, X, c1, c2, c3;
  a = wn * by([1, 0.8, 0.9, 0, 0.1, 0, 0, 0.9, 0, 0, 0.5, 0]); if (a > 0.03) skStars(a);
  if ((sunV * (1 - sm(w[10], 0, 0.5))) > 0.02 && s.sun < 40) { glo(SX, s.sun, 34, low, 0.6 * (sunV * (1 - sm(w[10], 0, 0.5)))); a = Math.min(1, 1.6 * (wu * (1 - sm(w[10], 0, 0.5))) * by([1, 1, 1, 0, 0.7, 0, 0, 1, 0, 0.9, 0, 0])); dsc(SX, rn(s.sun), 7.6, mx(low, [255, 150, 60], 0.35), a, 36); dsc(SX, rn(s.sun), 5.6, mx(low, [255, 246, 200], 0.5), a, 36); }
  /* a moon three days short of full */
  if ((moonV * (1 - sm(w[10], 0, 0.5))) > 0.02 && s.moon > -8) { X = rn(s.moon); glo(MX, X, 22, P.s3, 0.5 * (moonV * (1 - sm(w[10], 0, 0.5)))); for (y = -5; y <= 5; y++) for (x = -5; x <= 5; x++) if (x * x + y * y < 30) q(MX + x, X + y, x < -2 && y > -1 && y < 3 || x > -1 && x < 2 && y > 1 && y < 4 ? [226, 218, 200] : MOON, Math.min(1, (moonV * (1 - sm(w[10], 0, 0.5))) * 1.7)); }
  a = s.wr && T3 === 0 && pg < 2 && s.bt > 14 && s.bt < 95 ? 1 : 0; s.bow = clamp(s.bow + (a ? dt / 6 : -dt / 10), 0, 1); if (s.bow > 0) rainbow();
  c1 = mx(mx(snow, P.s3, 0.12), low, 0.45 * wu); c2 = mx(mx(snow, P.s1, 0.34), low, 0.25 * wu); c3 = mx(mx(snow, P.s1, 0.62), low, 0.15 * wu);
  a = w[0]; if (a > 0.02) skClear(a);
  a = sl(1); if (a < 0.99) skPartly(a, c1, c2, c3);
  a = w[2]; if (a > 0.02) skGale(a, c1, c2, c3);
  a = w[3]; if (a > 0.02) skDull(a);
  a = sl(5); if (a < 0.99) hem(a, 0, 11, 3, 5); a = sl(8); if (a < 0.99) hem(a, 1, 14, 1.6, 7);
  a = w[6]; if (a > 0.02) skPour(a);
  a = sl(7); if (a < 0.99) skHail(a);
  a = w[9]; if (a > 0.02) skSnow(a);
  if (s.sfr.on) thunder();
  a = sl(11); if (a < 0.99) blackMass(a);
}
/* rain: one low lid with a ragged hem, light under it */
function hem(a, k, d, am, n) { var x, y, h, u = mx(P.s0, ik, 0.12), u2 = mx(P.s0, P.s1, 0.6), X = s.cx * 0.5, v; for (x = 14; x < 112; x++) { v = (x + X) / n; h = d + (k ? -1 : 1) * 5 * Math.sin((x - 50) * 0.036) + am * (hs(fl(v) * 2.3 + k) - 0.5) * 2 + 2 * Math.sin((x + X) * 0.06) - a * (d + 14); for (y = 0; y < h; y++) q(x, y, y > h - 2 - 3 * hs(fl(v / 2) * 5) ? u2 : u, 0.9); } }
var TC = [['#ffffff', '#ffd2ba', '#a8a0e4'], ['#dfe7f7', '#f69ea4', '#8074c8'], ['#b6c5e6', '#cc709c', '#5e54a4'], ['#889cd0', '#8c4a8c', '#423a80'], ['#566cae', '#4e2e70', '#221e54']].map(function (z) { return z.map(function (v) { return C(v); }); });
function thunder() {
  var K = [], i, m; for (i = 0; i < 5; i++) { m = TC[i]; K.push([m[0][0] * wd + m[1][0] * wu + m[2][0] * wn, m[0][1] * wd + m[1][1] * wu + m[2][1] * wn, m[0][2] * wd + m[1][2] * wu + m[2][2] * wn]); }
  STORMF.draw(s.sfr, fb, W, H, [wd, wu, wn], [P.s0, P.s2], K.reverse(), null);
}
/* storm: one black mass lying from the right wall down into the gap, a low torn strip of light left under it */
var GRD = new Float32Array(120);
function blackMass(a) {
  var x, y, b, n, k, c, e, up = a * 40, c1 = mx(P.s0, ik, 0.3), c2 = mx(P.s0, P.s1, 0.7), c3 = P.s2, v, X = s.cx * 0.6, X2 = X * 1.6, m = (1 - a) * 0.95;
  for (k = 0; k < 40; k++) { c = mx(P.s3, P.s2, clamp(k / 32, 0, 0.7)); GRD[k * 3] = c[0]; GRD[k * 3 + 1] = c[1]; GRD[k * 3 + 2] = c[2]; }
  for (x = 14; x < 112; x++) {
    v = (x + X) / 5; b = 22.4 + 1.6 * sm(x, 60, 88) + 1.2 * Math.sin(x * 0.19 + 1) + (hs(fl(v) * 1.9) - 0.5) * 3.4 + (mod(v, 1) < 0.5 ? 1 : 0) - up; e = Math.max(0, Math.min(40, Math.ceil(b)));
    for (y = 0, n = x * 3; y < e; y++, n += W * 3) { c = c1; if (b - y >= 2.4) { v = BN[fl((y + x * 0.25) * 1.6) * 256 + (fl((x - y * 1.9 + X2) / 3) & 255)]; if (v >= 0.64) c = c3; else if (v >= 0.44) c = c2; } fb[n] = c[0]; fb[n + 1] = c[1]; fb[n + 2] = c[2]; }
    if (a < 0.98) for (; y < 34; y++, n += W * 3) { k = Math.min(39, fl((y - b) * 2)) * 3; fb[n] += (GRD[k] - fb[n]) * m; fb[n + 1] += (GRD[k + 1] - fb[n + 1]) * m; fb[n + 2] += (GRD[k + 2] - fb[n + 2]) * m; }
  }
}

/* everything of rock is painted once and kept until light or snow changes */
function plate(half) {
  var i, n, m, c, d, g, z, T = s.plate, RD = [P.r0, P.r1, P.r2], air = by([0.4, 0.34, 0.36, 0.46, 0.8, 0.5, 0.58, 0.4, 0.52, 0.42, 0.36, 0.46]), fog = by([0, 0, 0, 0.04, 0.3, 0.03, 0.08, 0, 0.05, 0.03, 0, 0.03]), far = mx(P.s3, P.s2, 0.4), gl = wu + wn, sn = s.sn, ice = s.ice, top = mx(snow, P.ss, 0.15), rl = mx(low, snow, moonV > sunV ? 1 : 0), ra = Math.max(sunV * 0.85, moonV * 0.45, s.fk * 0.6), LV = [0, 1, 2].map(function (k) { return mx(P['a' + k], P['g' + k], 0.35); }), RV = [0, 1, 2].map(function (k) { return mx(P['g' + k], P['a' + k], 0.3); }), DD = [], GG = [], M3 = [], M6 = [], M7 = [], N3 = [], L2 = [mx(P.l0, P.r0, 0.25), P.l1, P.r2], f4 = mx(mx(P.r0, P.s1, 0.35), P.s3, 0.45 + 0.42 * w[4]), f5 = mx(mx(P.r1, P.s1, 0.3), P.s3, 0.32 + 0.45 * w[4]), f9 = mx(mx(P.r1, P.a2, 0.25), P.s3, 0.12 + 0.55 * w[4]), lit = [P.a1, P.g1], F9 = []; for (i = 0; i < 16; i++) F9.push(mx(f9, mx(P.s3, P.fo, 0.3), 0.1 + 0.045 * i));
  for (i = 0; i < 3; i++) { DD.push(mx(RD[i], far, fog)); GG.push(mx(mx(RD[i], P.r1, i === 0 ? 0 : 0.15), far, fog)); M3.push(mx(RD[i], far, air)); N3.push(mx(RD[i], far, air * 0.9)); M6.push(mx(LV[i], far, air * 0.7)); M7.push(mx(RV[i], far, air * 0.7)); }
  var from = half < 4 ? LCUT[half] : 0, to = half < 4 ? LCUT[half + 1] : LAND.length;
  for (i = from; i < to; i++) {
    n = LAND[i]; m = REG[n]; z = n * 3;
    if (m === 1) { c = DD[TD[n]]; if (gl > 0.004) { d = GG[TG[n]]; c = [c[0] + (d[0] - c[0]) * gl, c[1] + (d[1] - c[1]) * gl, c[2] + (d[2] - c[2]) * gl]; g = RIM[n] * ra; if (g > 0.02) c = mx(c, rl, g); } else if (ra > 0.02 && RIM[n]) c = mx(c, rl, RIM[n] * ra); }
    else if (m === 2) { c = L2[TD[n]]; if (LIT[n] && sn < 0.4) c = lit[(n % W >> 2) % 2]; }
    else if (m === 3) { c = gl > 0.5 ? N3[TG[n]] : M3[TD[n]]; if (ra > 0.02 && RIM[n]) c = mx(c, rl, RIM[n] * ra * 0.7); }
    else if (m === 4) c = f4; else if (m === 5) c = f5; else if (m === 6) c = M6[TD[n]]; else if (m === 7) c = M7[TD[n]]; else { c = F9[clamp((n >> 7) - 31, 0, 15)]; }
    if (sn > 0.01 && SNW[n] < sn) c = m === 1 || m === 2 ? top : mx(top, far, air * 0.6); else if (ice > 0.01 && SNW[n] < ice * 0.4) c = mx(c, P.ss, 0.75);
    T[z] = c[0]; T[z + 1] = c[1]; T[z + 2] = c[2];
  }
}
function land() { var i, T = s.plate; for (i = 0; i < RUN.length; i += 2) fb.set(T.subarray(RUN[i], RUN[i + 1]), RUN[i]); }

/* the river: broad bands carried along its own streamlines, torn white where it breaks; the pool beside it only breathes */
var RC = new Float32Array(16 * 3);
function river() {
  var i, n, z, v, T, o = s.ft, lv = s.lvl, ice = Math.max(s.ice * 0.7, s.sn), fr = s.froth, a, L = Math.max(sunV * 1.1, moonV * 0.8, s.fa * 0.7), c, k, e, far = P.s3, K = [P.fo, P.w0, P.w1, P.w2], pl = sunV + s.fa > moonV ? mx(low, [255, 255, 230], 0.2) : MOON, j, oi = fl(o), of = o - oi, f = w[4] * 0.5, still = 1 - 0.9 * sm(lv, 0.5, 1), y, x, mr = mx(P.a1, P.a2, 0.3), ed = s.ed;
  for (k = 0; k < 4; k++) for (j = 0; j < 4; j++) { c = mx(K[k], far, (0.24 - j * 0.08) * (k ? 1 : 0.4) + f * (1 - j * 0.15)); RC[(k * 4 + j) * 3] = c[0]; RC[(k * 4 + j) * 3 + 1] = c[1]; RC[(k * 4 + j) * 3 + 2] = c[2]; }
  for (i = 0; i < WN.length; i++) {
    if (WK[i] > lv) continue; n = WN[i]; z = n * 3; T = WV[i] - o; j = fl(T); a = T - j; c = WU[i]; k = fl(c); c -= k; j &= 255; e = ((j + 1) & 255) * 64; j *= 64; T = k > 62 ? 63 : k + 1;
    y = n >> 7; v = lerp(lerp(NT[j + k], NT[j + T], c), lerp(NT[e + k], NT[e + T], c), a); if (y < 54) v = 0.52 + (v - 0.52) * (y < 48 ? 0.25 : y < 50 ? 0.6 : 0.85); v += WB[i] * (y < 48 ? 0.5 : 1) + fr * (y < 48 ? 0.4 : 1); x = n & 127; a = WS[i] * still;
    if (a > 0) { e = Math.sin(y * 2.3 + x * 0.06 + ed * 1.7 + 1.3 * Math.sin(x * 0.09 - ed)); v += ((e > 0.86 ? 0.66 : 0.5) - v) * a; }
    j = y < 47 ? 0 : y < 50 ? 1 : y < 54 ? 2 : 3; k = v > 0.76 ? 0 : v > 0.62 ? 1 : v > 0.4 ? 2 : 3; if (WE[i] < 1.2 && WK[i] === 0 && k > 1 && a < 0.5) k = 1; c = (k * 4 + j) * 3; fb[z] = RC[c]; fb[z + 1] = RC[c + 1]; fb[z + 2] = RC[c + 2];
    if (a > 0.3 && WM[i] > 0.3) { a = WM[i] > 0.6 ? 0.5 : 0.28; fb[z] += (mr[0] - fb[z]) * a; fb[z + 1] += (mr[1] - fb[z + 1]) * a; fb[z + 2] += (mr[2] - fb[z + 2]) * a; }
    if (L > 0.02 && WP[i] > 0 && k < 3) { a = Math.min(1, L * WP[i] * (k === 0 ? 1 : k === 1 ? 0.9 : 0.42)); fb[z] += (pl[0] - fb[z]) * a; fb[z + 1] += (pl[1] - fb[z + 1]) * a; fb[z + 2] += (pl[2] - fb[z + 2]) * a; }
    if (ice > 0.02 && WK[i] === 0 && WE[i] < ice * (1.4 + 5 * NZ[n])) { a = WE[i] > ice * (1.4 + 5 * NZ[n]) - 1.2; c = a ? P.ss : s.sn > 0.3 ? snow : P.ss; fb[z] = c[0]; fb[z + 1] = c[1]; fb[z + 2] = c[2]; }
  }
}
/* the tall fall: one long drop, a shelf, a wider drop into the churn; its foot throws torn plumes */
function falls() {
  var x, y, l, rr, k, v, c, wide = 2.4 * s.lvl - 0.4, T = s.ft * 1.5, sn = Math.max(s.sn, s.ice * 0.6), far = P.s3, A = [mx(P.fo, far, 0.04 + 0.22 * w[4]), mx(P.w0, far, 0.1 + 0.3 * w[4]), mx(P.w1, far, 0.12 + 0.36 * w[4]), mx(P.r2, far, 0.12 + 0.4 * w[4])], L = Math.max(sunV * 0.8, moonV * 0.5, s.fa * 0.6), hi = sunV + s.fa > moonV ? low : MOON, i, h, u, id;
  if (L > 0.02) { A[0] = mx(A[0], hi, L * 0.6); A[1] = mx(A[1], hi, L * 0.42); }
  for (y = 22; y < 47; y++) {
    if (y < 34) { l = 78.2 - (y - 22) * 0.06 - wide * 0.6; rr = 87 + (y - 22) * 0.08 + wide * 0.4; } else if (y < 36) { l = 76 - wide; rr = 89; } else { l = 76.6 - (y - 36) * 0.2 - wide; rr = 89 + (y - 36) * 0.1; }
    l = rn(l); rr = Math.min(90, rn(rr)); q(l - 1, y, A[3]); q(rr, y, A[3]); if (y > 35) q(l - 2, y, A[3]);
    for (x = l; x < rr; x++) {
      id = y < 36 ? x : x + 40; u = hs(id * 2.3); v = y === 22 || y === 34 || y === 35 ? 0.3 + 0.5 * hs(x + fl(T * 0.2 + x * 0.5)) : hs(id * 1.3 + fl((y - T + u * 17) / (5 + 3 * u)) * 1.9) * 0.75 + u * 0.25;
      k = v < 0.46 + s.froth * 0.4 ? 0 : v < 0.76 ? 1 : 2; if (sn > 0.25 + 0.5 * hs(fl(y / 3) * 2.3 + x) && (x < l + 2 || x > rr - 3)) { q(x, y, y % 4 === 3 ? P.ss : snow); continue; } q(x, y, A[k]);
    }
  }
  /* plumes: narrow, pointed, each leaning its own way */
  for (i = 0; i < 9; i++) { u = mod(t * (0.7 + 0.1 * (i % 3)) + i * 0.37, 1); h = (3 + 4.5 * hs(i * 3.7)) * Math.sin(u * PI) * (0.8 + s.lvl * 0.7); x = 73 - wide + i * 2.1; for (k = 0; k < h; k++) { bar(x + (i - 4) * 0.12 * k, 47 - k, k < h * 0.45 ? 2 : 1, 1, k > h - 2 ? A[1] : A[0], 0.95); } }
}
function rocks() {
  var i, m, cut = Math.max(0, s.lvl - 0.2) * 4.2, c, K = [mx(P.r0, P.l0, 0.3), P.r1, P.r2], y, x, k, rl = sunV + s.fa > moonV ? low : snow, ra = Math.max(sunV * 0.7, moonV * 0.45, s.fa * 0.6), T = fl(t * 5);
  for (i = 0; i < RK.length; i++) { m = RK[i]; y = m[1] + rn(cut); if (y > ROCKS[m[3]][1] + 1) continue; c = K[m[2]]; if (m[2] === 0) { if (ra > 0.02) c = mx(c, rl, ra); if (s.sn > 0.25 + 0.4 * hs(m[0]) || s.ice > 0.3 + 0.6 * hs(m[0] * 3)) c = s.sn > 0.3 ? snow : P.ss; } else if (m[2] === 1 && s.sn > 0.7 && y < ROCKS[m[3]][1] - 1) c = P.ss; q(m[0], y, c); }
  /* white collar, broken and running */
  for (i = 0; i < ROCKS.length; i++) { m = ROCKS[i]; for (x = fl(m[0] - m[2] - 1); x <= m[0] + m[2] + 1; x++) { k = hs(x * 1.3 + (T + i * 3) % 7 * 5.1); y = rn(m[1] + 1 + (Math.abs(x - m[0]) > m[2] - 1 ? -1 : 0)); if (k > 0.3) q(x, y, P.fo, 0.9); if (k > 0.72 + 0.3 * (1 - Math.max(0, s.froth) * 5)) q(x, y - 1 - (k > 0.9 ? 1 : 0), P.fo, 0.9); } }
}

/* ---- leaves on the trees ---- */
var FK = [];
function inks() {
  var F, i, j, A = [[P.a0, P.a1, P.a2], [mx(P.a0, P.a1, 0.75), mx(P.a1, P.a2, 0.6), mx(P.a2, ik, 0.25)], [P.g0, P.g1, P.g2], [mx(P.g0, P.a0, 0.5), mx(P.g1, P.a1, 0.4), mx(P.g2, P.a2, 0.4)]], far = mx(P.s3, P.s2, 0.4), fog = 0.3 * w[4] + 0.05 * w[6], rl = sunV + s.fa > moonV ? low : snow, ra = Math.max(sunV * 0.75, moonV * 0.5, s.fa * 0.8);
  for (F = 0; F < 4; F++) { FK[F] = FK[F] || []; for (i = 0; i < 3; i++) for (j = 0; j < 3; j++) FK[F][i + j * 3] = mx(mx(A[F][i], far, fog), rl, ra * [0, 0.4, 0.85][j] * (i === 0 ? 1 : i === 1 ? 0.6 : 0.2)); FK[F][9] = mx(A[F][2], ik, 0.5); }
}
function dab(p, X, Y, K, a, b, top, ss) { var A = p.a, n = A.length, j, x, y, z, c, h; for (j = 0; j < n; j += 4) { x = X + A[j]; y = Y + A[j + 1]; if (x < 0 || x >= W || y < 0 || y >= H) continue; h = A[j + 3]; c = h < a ? top : h < b ? ss : K[A[j + 2]]; z = (y * W + x) * 3; fb[z] = c[0]; fb[z + 1] = c[1]; fb[z + 2] = c[2]; } }
/* a gust runs through the gorge from left to right every so often: how hard it blows at x now */
function gust(x) { var u = (s.ga * 34 - x - 6) / 20; return s.gp * Math.exp(-u * u); }
function crowns(bk) {
  var i, p, K, dx, dy, W0 = s.W, sn, ice = s.ice, top = mx(snow, P.ss, 0.1), lean = sm(W0, 0.15, 1.5) * 3.4, sg, L = PADS.length, g, wd0 = Math.min(1, W0);
  for (i = 0; i < L; i++) { p = PADS[i]; if (p.bk !== bk) continue; K = FK[p.fam]; g = gust(p.x); sn = s.sn * (1 - s.ps[i]); sg = 1.4 * sn + 0.8 * ice + 0.7 * r[6]; dx = rn(p.fx * (lean + 2.4 * g + (0.35 + 0.9 * wd0 + 0.5 * g) * Math.sin(s.wt * (1.1 + 0.2 * p.fx) + p.ph))); dy = p.fx * 0.7 * (sg - 0.9 * g + (0.25 + wd0 * 0.5) * Math.sin(s.wt * 0.9 + p.ph * 2)); if (i === s.sp && s.sa < 2) dy -= 1.8 * Math.exp(-s.sa * 2) * Math.cos(s.sa * 9); dy = rn(dy);
    if (p.x > 120 && p.y < 12) dx = Math.max(0, dx); dab(p, p.x + dx, p.y + dy, K, sn * 0.8, ice * 0.36, top, P.ss); }
}
/* a branch lets go of its snow: a torn sheet drops, breaks and is gone in the stream */
function slides() { var p, i, u, x, y, a = s.sa; if (s.sp < 0 || a > 2.2) return; p = PADS[s.sp]; for (i = 0; i < 26; i++) { u = a - hs(i * 1.7) * 0.5; if (u < 0) continue; x = p.x - p.w * 0.8 + hs(i * 3.1) * p.w * 1.6 + u * 2 * (hs(i) - 0.5) * 4; y = p.y + 2 + 26 * u * u + 3 * u; if (y > 62 || y > p.y + 34) continue; if (i % 3 === 0) bar(x, y, 3, 1, snow); bar(x, y - 1, i % 3 === 1 ? 1 : 2, 1 + (i % 2), i % 4 ? snow : P.ss, 1 - 0.35 * u); } }
function trunk() { var i, m, K = [mx(P.b1, P.r2, 0.3), mx(P.b0, P.r1, 0.3), mx(P.b1, ik, 0.4)]; for (i = 0; i < TRUNK.length; i++) { m = TRUNK[i]; q(m[0], m[1], K[m[2]]); } }
/* the near bough: single maple leaves, each trembling on its stem */
function spray() {
  var i, j, k, z, row, x, y, K, W0 = s.W, c, e, g = gust(112); for (i = 0; i < SPRAY.length; i++) { z = SPRAY[i]; K = [mx(FK[z[3]][0], snow, 0.08), FK[z[3]][1], mx(FK[z[3]][2], ik, 0.2)]; x = z[0] + rn(0.4 + W0 * 0.8 + g + (0.4 + W0 * 0.6) * Math.sin(s.wt * 1.7 + i * 2)); y = z[1] + rn((0.4 + W0 * 0.4) * Math.sin(s.wt * 1.2 + i * 1.3) + s.sn);
    cutOn(); for (j = 0; j < 13; j++) { row = LEAF[j]; for (k = 0; k < 15; k++) { e = row.charAt(z[2] ? 14 - k : k); if (e === '.') continue; c = e === 'b' ? K[2] : e === 'l' ? K[0] : K[1]; if (s.sn > 0.3 && j < 8 && e !== 'b' && j < s.sn * (2.5 + 5 * noise(k / 3.5 + i, 4))) c = snow; else if (s.ice > 0.4 && e === 'l') c = P.ss; q(x + k, y + j, c); } } done(0.45 * (1 - 0.6 * Math.max(s.sn, s.ice)), x); }
}

/* ---- the bridge: planks on two ropes, empty; every breath of wind walks along it ---- */
function sag(x) { var u = (x - BX0) / (BX1 - BX0), e, a; if (u <= 0 || u >= 1) return 0; e = Math.sin(u * PI); a = s.sway + 0.9 * s.gp * Math.exp(-Math.pow((s.ga - 2.6) / 1.5, 2)); return 3.2 * e + a * (e * Math.sin(s.bt2 * 1.7) * 0.9 + Math.sin(u * TAU) * Math.sin(s.bt2 * 2.3 + 1) * 0.9); }
function floorY(x) { return rn(GY + sag(x)); }
function bridge() {
  var x, y, i, j, u, h, c = mx(P.b1, P.t2, 0.2), ro = mx(P.b0, P.l0, 0.3), c0 = P.b0, c1 = mx(P.b0, P.l0, 0.4), c2 = P.b1, e, k, rl = Math.max(sunV * 0.5, moonV * 0.4, s.fa * 0.5), hi = sunV + s.fa > moonV ? low : snow; if (rl > 0.02) { c1 = mx(c1, hi, rl); ro = mx(ro, hi, rl * 0.7); }
  for (x = BX0; x <= BX1; x++) { u = (x - BX0) / (BX1 - BX0); h = 8 - 3.4 * Math.sin(u * PI); y = floorY(x); if ((x - BX0) % 6 === 3) for (j = 1; j < h; j++) q(x, y - j, c); k = rn(y - h); q(x, k, ro); if (s.sn > 0.25 + 0.65 * hs(x * 1.7)) q(x, k - 1, snow);
    e = x % 4 === 0; k = hs(x * 1.9); q(x, y + 1, e ? c2 : c1); q(x, y + 2, e ? c2 : c0); q(x, y + 3, c2); if (s.sn > 0.15 + k * 0.6) { q(x, y, snow); if (k > 0.5) q(x, y + 1, snow); } else if (s.ice > 0.2 + k * 0.7) q(x, y, P.ss); else if (s.pile > 0.3 + k) q(x, y, snow); else if (noise(x / 3, 2) > 0.7 && s.lvl < 0.7 && s.W < 0.7) q(x, y, x & 2 ? P.a1 : P.g1);
    if (x % 5 === 1 && (s.ice > 0.3 || s.sn > 0.6)) for (i = 0; i < 1 + 3 * k * Math.max(s.ice, s.sn * 0.5); i++) q(x, y + 4 + i, mx(snow, P.s2, 0.2)); }
  for (i = 0; i < 2; i++) { x = i ? BX1 : BX0 - 2; bar(x, GY - 9, 3, 12, P.b0); bar(x + (i ? 2 : 0), GY - 9, 1, 12, P.b1); bar(x - 1, GY - 10, 5, 1, P.b1); if (s.sn > 0.3) bar(x - 1, GY - 11, 5, 1, snow); if (rl > 0.05) bar(x + (i ? 0 : 2), GY - 9, 1, 11, hi, Math.min(1, rl * 1.4)); }
}
function cells(l, K) { for (var n = 0, m, c, i; n < l.length; n++) { m = l[n]; c = K[m[1]]; i = m[0] * 3; fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; } }
/* the tea house; its paper glows, a little by day, strongly after dark, and breathes with the hearth */
function hut() {
  var lk = s.lamp * (0.5 + 0.45 * wn + 0.35 * wu) * (0.96 + 0.04 * Math.sin(t * 1.3)), wa = [255, 206, 120], pa = mx(mx(P.l0, WHITE, 0.4 * wd), [255, 218, 120], Math.max(0.22 * wd, lk)), K = { wd: mx(mx(P.b1, P.l1, 0.2), wa, lk * 0.22), pa: pa, fr: mx(P.b1, wa, lk * 0.25), bn: P.b1, un: mx(P.b1, ik, 0.4), fl: mx(P.b0, P.l0, 0.4), po: P.b0, st: mx(P.r0, P.l0, 0.4), su: P.r0 };
  cells(HB, K); if (s.lamp > 0.02) { GL.push([108, 17, 20, FIRE, s.lamp * (0.1 + 0.32 * wn + 0.24 * wu)]); GL.push([122, 17, 16, FIRE, s.lamp * (0.08 + 0.26 * wn + 0.2 * wu)]); }
  if (s.sn > 0.3) { bar(97, 20, 4, 1, snow); bar(91, 25, 2, 1, snow); bar(93, 23, 2, 1, snow); }
}
/* a stone lantern where the path reaches the bridge */
function stoneLamp() { var o = s.lamp, c = P.r0, d = P.r2, x = 31; bar(x + 1, 27, 5, 1, d); bar(x + 2, 24, 3, 3, P.r1); bar(x + 2, 24, 1, 3, c); bar(x + 1, 21, 5, 3, P.r1); bar(x + 1, 21, 1, 3, c); bar(x + 2, 21, 3, 2, mx(P.r2, LAMP, o)); bar(x, 20, 7, 1, d); bar(x + 1, 19, 5, 1, c); bar(x + 3, 18, 1, 1, c); if (s.sn > 0.4) { bar(x, 19, 7, 1, snow); bar(x + 2, 18, 3, 1, snow); } if (o > 0.02) GL.push([x + 3, 22, 15, FIRE, o * (0.14 + 0.42 * wn + 0.3 * wu)]); }
function roof() {
  var K = { t0: mx(P.t0, low, 0.2 * sunV), t1: P.t1, t2: P.t2, rd: mx(P.t2, ik, 0.3) }, i, m, x, y, n, a, bare; if (moonV > 0.02) K.t0 = mx(K.t0, snow, 0.3 * moonV); if (s.fa > 0.02) K.t0 = mx(K.t0, low, 0.5 * s.fa);
  cells(HR, K); if (s.sn > 0.02 || s.ice > 0.02 || s.pile > 0.02) for (i = 0; i < HR.length; i++) { m = HR[i]; if (m[3] > 11) continue; n = NZ[(m[3] + 9) * W + m[2] - 20] * 0.7 + (m[3] - 3) * 0.02; bare = s.ra < 1 ? m[3] < 3 + s.ra * 10 : hs(m[0] * 1.7) > (s.ra - 1) / 9; if (bare && m[3] > 4 && s.sn > 0.02) continue; if (n < s.sn * 1.15) q(m[2], m[3], m[3] > 9 ? P.ss : snow); else if (n < 0.36 * s.ice) q(m[2], m[3], P.ss); else if (hs(m[0] * 1.3) < 0.22 * s.pile) q(m[2], m[3], snow); }
  if (s.sn > 0.3) for (x = 106; x < 128; x++) if (s.sn > 0.3 + 0.6 * hs(x * 1.3)) q(x, 2, snow); if (s.ice > 0.05 || s.sn > 0.05) for (x = 96; x < 127; x += 3) bar(x, 12, 1, fl((1 + 3 * hs(x)) * Math.max(s.ice, s.sn * 0.7) + 0.3), mx(snow, P.s2, 0.2));
  if (s.ra < 1.9 && s.sn > 0.3) for (i = 0; i < 26; i++) { a = s.ra - 0.35 - hs(i * 2.7) * 0.5; if (a < 0) continue; x = 95 + hs(i * 1.9) * 31; y = 12 + 24 * a * a; if (y < 30) bar(x, y, 2 + i % 2, 1 + i % 2, i % 4 ? snow : P.ss); }
  /* the eave pours at its open corner */
  a = Math.max(r[5] * 0.5, r[6], 0.7 * r[11]); if (a > 0.05) for (i = 0; i < 2; i++) for (y = 13; y < 28; y++) if (mod(y - fl(t * 24) + i * 5, 9) > 3 + 3 * (1 - a)) q(94 + i, y, mx(P.s3, snow, 0.6), 0.85);
}
/* cloudburst: brown threads leap from cracks in the cliffs and break on the way down */
var SPT = [[42, 33, 45, 49, 4], [22, 41, 25, 52, 3], [90, 33, 89, 47, 3], [98, 40, 97, 53, 4], [53, 36, 55, 48, 3]];
function spouts() { var a = s.fl, i, j, y, z, u, x, h, c1 = mx(P.fo, P.w0, 0.35), c2 = P.w0, wdt; if (a < 0.03) return; for (i = 0; i < SPT.length; i++) { z = SPT[i]; h = (z[3] - z[1]) * sm(a, 0, 0.7); for (y = 0; y < h; y++) { u = y / (z[3] - z[1]); x = lerp(z[0], z[2], Math.sqrt(u)); wdt = z[4] * (0.6 + 0.7 * u) * Math.min(1, a * 1.2); for (j = 0; j < wdt; j++) if (hs(j * 3.1 + fl((y - t * 22) / 3.5) * 1.7 + i) > 0.2) q(x + j - wdt / 2, z[1] + y, (j + i) % 3 ? c1 : c2); } if (h > z[3] - z[1] - 2) for (j = 0; j < 6; j++) { u = mod(t * 1.7 + hs(j * 2 + i), 1); q(z[2] + (hs(j * 5 + i) - 0.5) * 10 * u, z[3] - 5 * u * (1.4 - u) * hs(j + 3), P.fo, 1 - u * 0.5); } } }

/* ---- the kingfisher and its branch over the pool ---- */
var ZM = cols({ n: '#3c3048', u: '#1c8ce0', U: '#1458a8', o: '#ff9438', W: '#ffffff', k: '#2c1c30', h: '#383450', e: '#c8c0cc' });
function stamp(S, x, y, f) { for (var j = 0, i, n, ch; j < S.length; j++) { n = S[j].length; for (i = 0; i < n; i++) { ch = S[j].charAt(f > 0 ? i : n - 1 - i); if (ch !== '.') q(x + i, y + j, tn(ZM[ch])); } } }
var KF = [['.uuu..', '.uukhh', 'UuWo..', 'Uuoo..', 'U.n...'], ['......', '.uuuu.', 'UuuWo.', 'Uuooo.', 'UUn...']], KW = [['..U...', '.UUu..', 'uuukhh', '.uoo..'], ['uuukhh', '.uoo..', '.Uu...', '..U...']], NOFISH = [0, 0, 1, 0, 1, 0, 1, 1, 1, 0, 1, 1];
function branch() { var c = mx(P.b1, P.r2, 0.35), d = mx(P.b0, P.r1, 0.35); ln(32, 50, 40, 47, c); ln(32, 49, 40, 46, d); ln(40, 46, 48, 45, d); if (s.sn > 0.4) ln(37, 46, 48, 44, snow); [[49, 44], [50, 45], [49, 46]].forEach(function (z, i) { if (s.sn < 0.4 || i > 1) q(z[0], z[1], FK[i % 2 ? 1 : 0][i % 2]); }); }
function fisher() {
  var b = s.K, away = pg === 6 || pg === 11 || pg === 2, idle = NOFISH[pg] || T3 === 2, x = 44, y = 45, f = 1, S = KF[0], u, X, Y, i, DX = 52, DY = 55;
  b.c += dt; if (b.c >= 13.4) b.c = 0; if (idle && b.c < 6) b.c = 1; if (away && b.c < 6) { b.u = Math.min(1, b.u + dt / 2.2); } else if (!away) b.u = Math.max(0, b.u - dt / 2.2); if (b.u >= 1) return;
  if (b.u > 0) { u = b.u; u = u * u * (1.6 - 0.6 * u); x = 44 + u * 92; y = 44 + 6 * Math.sin(u * PI); f = away ? 1 : -1; S = KW[fl(t * 7) % 2]; if (!away && u < 0.06) S = KF[0]; if (S === KF[0]) { x = 44; y = 45; } }
  else if (T3 === 2 || pg === 4 || pg > 6 && pg < 10) S = KF[pg === 7 ? 0 : 1];
  else if (b.c < 6 || b.c > 8) f = fl(b.c / 1.7) % 3 === 1 ? -1 : 1;
  else if (b.c < 6.5) { u = (b.c - 6) / 0.5; x = lerp(44, DX, u); y = lerp(43, DY, u * u); S = KW[0]; if (u > 0.4) S = KW[1]; }
  else if (b.c < 7) { u = (b.c - 6.5) / 0.5; for (i = 0; i < 7; i++) { X = (i - 3) * (1 + 1.6 * u); Y = (3 + 5 * hs(i * 3)) * Math.sin(Math.min(1, u * 1.2) * PI); bar(DX + X, DY + 1 - Y, 1, 2, P.fo); } bar(DX - 3 - u * 2, DY + 1, 7 + u * 4, 1, P.fo); return; }
  else if (b.c < 8) { u = b.c - 7; x = lerp(DX, 44, sm(u, 0, 1)); y = lerp(DY - 1, 44, sm(u, 0, 0.9)) - 3 * Math.sin(u * PI); f = -1; S = KW[fl(t * 8) % 2]; }
  set(x, 46); X = rn(x) - (f > 0 ? 2 : 3); Y = rn(y) - S.length; cutOn(); stamp(S, X, Y, f); if (b.c > 7 && b.c < 9.6 && b.u === 0) { i = X + (f > 0 ? 5 : 0); bar(i - (f < 0 ? 1 : 0), Y + (S === KF[0] ? 1 : S === KW[0] ? 2 : 0) - (fl(b.c * 5) % 2 && S === KF[0] ? 1 : 0), 3, 2, tn(ZM.e)); } done(0.8, x);
}

/* ---- leaves: down through the air, onto the water, away with the stream or round and round in the pool ---- */
var L5 = [['..a.', '.aaa', 'aaa.', 'b...'], ['.a..', 'aaa.', '.aaa', '...b'], ['....', 'aaa.', '.aab', '....']], EDDY = [36, 55.5], RAFT = 11, E0 = [0];
function floatLeaf(x, y, i, big) { var c = FK[i % 4]; x = rn(x); y = rn(y); if (x < 0 || y > 63) return; if (y < 49) q(x, y, c[1]); else if (y < 54 && !big) bar(x, y, 2, 1, c[i % 2]); else { bar(x, y, 3, 1, c[0]); q(x + (i % 2 ? 0 : 2), y - 1, c[1]); } }
/* each: x, y, colour, times round, 1 when the pool holds it, its angle, its orbit */
function rideLeaves() {
  var i, e, v, k, c, rush = s.rush, h, hold = 0, u, X, Y, cap = s.lvl < 0.6 ? RAFT : 0, rel = s.rf > 17 || s.lvl > 0.6;
  for (i = 0; i < s.rl.length; i++) hold += s.rl[i][4];
  for (i = 0; i < s.rl.length; i++) {
    e = s.rl[i]; h = dt * rush;
    if (e[4]) {
      e[5] += dt * (0.42 + 0.5 / (0.4 + e[6])) * rush; k = 2.4 + e[6] * 7; X = EDDY[0] + k * Math.cos(e[5]); Y = EDDY[1] + k * 0.36 * Math.sin(e[5]); u = 1 - Math.exp(-dt * 1.4); e[0] += (X - e[0]) * u; e[1] += (Y - e[1]) * u; e[7] = E0[0];
      /* the raft has grown: the stream takes it, one leaf after another */
      if (rel && s.rf > 17 + i * 0.11 || s.lvl > 0.6) { e[4] = 0; e[7] = 1; }
    } else if (e[7] > 0) { X = along(CX, e[1]) - along(HWD, e[1]) * 0.74; e[7] += dt; v = vel(X, e[1]); k = sm(e[7], 1, 2.6); e[0] += (v[0] * k + clamp(X - e[0], -14, 14) * 0.9) * h; e[1] += (v[1] * k + (e[1] > 52 && k < 1 ? -1.5 : 0)) * h; if (Math.abs(X - e[0]) < 2 && k >= 1) e[7] = E0[0]; }
    else { v = vel(e[0], e[1]); e[0] += v[0] * h; e[1] += v[1] * h; k = (e[0] - along(CX, e[1])) / along(HWD, e[1]); if (!rel && s.rf > 1 && s.rf < 15 && hold < cap && k < -0.45 && e[1] > 51 && e[1] < 54.5) { e[4] = 1; hold++; e[5] = -0.6; e[6] = hs(i * 5.7 + e[3]); } }
    if (e[1] > 64) { e[3]++; k = hs(i * 3.1 + e[3] * 1.7); e[1] = 46.6 + E0[0]; e[0] = 81 + (k - 0.5) * 14; e[4] = 0; e[7] = E0[0]; }
    if (s.sn > 0.2 + 0.03 * i && i % 2) continue; for (k = 0; k < ROCKS.length; k++) { c = ROCKS[k]; if (!e[4] && Math.abs(e[0] - c[0]) < c[2] + 1 && e[1] > c[1] - 2 && e[1] < c[1] + 1.6) { e[0] += (e[0] < c[0] ? -1 : 1) * 16 * h; e[1] += 4 * h; } }
    floatLeaf(e[0], e[1] + (e[4] ? 0 : 0.5 * Math.sin(t * 5 + i)), e[2], 0);
  }
}
/* now and then the fall brings down a whole torn bough, in high water a log: over the lip, under, up again and away */
function drift() {
  var a = s.da, x, y, u, d, i, big = s.dk, L = big ? 6 : 4.5, c = mx(P.b1, ik, 0.15), c1 = P.b0, X, Y; if (a > 9) return;
  if (a < 1) { y = 22 + 25 * a * a; x = 82; d = 0.9 + a; if (y > 45) return; L *= 0.7; }
  else if (a < 1.7) return;
  else { if (s.dy < 46) { s.dy = 48; s.dx = 80; } u = vel(s.dx, s.dy); s.dx += (u[0] + 1.2 * Math.sin(a * 1.7)) * dt * s.rush * 0.8; s.dy += u[1] * dt * s.rush * 0.8; for (i = 0; i < ROCKS.length; i++) { X = ROCKS[i]; if (Math.abs(s.dx - X[0]) < X[2] + 5 && s.dy > X[1] - 3 && s.dy < X[1] + 2) s.dx += (s.dx < X[0] ? -1 : 1) * 14 * dt; } x = s.dx; y = s.dy + 0.8 * Math.sin(a * 6); d = 0.5 * Math.sin(a * 1.3) - 0.2; L *= clamp((y - 40) / 13, 0.5, 1.5); if (y > 70) { s.da = 99; return; } }
  X = Math.cos(d) * L; Y = Math.sin(d) * L * 0.8; ln(x - X, y - Y + 1, x + X, y + Y + 1, c); ln(x - X, y - Y, x + X, y + Y, c1); if (big) { bar(x - X - 1, y - Y, 2, 2, mx(P.l0, P.b0, 0.3)); ln(x, y, x + 1, y - 3, c); }
  for (i = 0; i < (big ? 2 : 5); i++) { u = (i / (big ? 1 : 4)) * 1.6 - 0.6; bar(x + X * u - 1, y + Y * u - 1 - (i % 2) * 2, 3, 2, FK[i % 2 ? 1 : 0][i % 2 ? 1 : 0]); q(x + X * u + (i % 2 ? -2 : 2), y + Y * u - 2, FK[0][0]); }
  if (a > 1.7) for (i = -5; i < 6; i++) if (hs(i * 1.7 + fl(a * 7)) > 0.45) q(x + i * L / 5, y + 2 + Math.abs(i) * 0.1, P.fo, 0.9);
}
function drops(id, i, lap, qn) { var a = s.DF[id] || (s.DF[id] = []), e = a[i]; if (!e) e = a[i] = [lap, s.tk > 50 && hs(i * 5.3 + 2) < qn]; else if (e[0] !== lap) { e[0] = lap; e[1] = hs(i * 5.3 + 2 + lap * 0.7) < qn; } if (e[1]) s.LV[id] = s.now; return e[1]; }
function live(id, qn) { return qn > 0.01 || s.LV[id] >= s.now - 1; }
function leafAt(x, y, i, fr) { var S, j, k, ch, c = FK[i % 4]; x = rn(x); y = rn(y); if (i % 4 === 0) { S = L5[fr % 3]; for (j = 0; j < 4; j++) for (k = 0; k < 4; k++) { ch = S[j].charAt(k); if (ch !== '.') q(x + k - 2, y + j - 2, ch === 'b' ? c[2] : j === 1 ? c[0] : c[1]); } } else if (fr % 3 === 0) { bar(x - 1, y, 3, 1, c[0]); bar(x, y - 1, 2, 1, c[1]); } else if (fr % 3 === 1) { bar(x, y, 2, 1, c[0]); bar(x - 1, y + 1, 2, 1, c[1]); } else bar(x - 1, y, 2, 1, c[1]); }
/* a still day: one after another, rocking as they come; over the river they settle and race off */
function calmLeaves(qn) { var i, u, l, x, y, a, T, yl, k, u1; for (i = 0; i < 15; i++) { u = s.lt * (0.085 + 0.014 * (i % 5)) + i * 0.618; l = fl(u); if (!drops('cl', i, l, qn)) continue; u -= l; yl = 49 + hs(i * 7 + l) * 9; u1 = (yl + 3) / 68; T = Math.min(u, u1); a = Math.sin(T * 17 + i * 2); x = 16 + mod(hs(i * 5 + l) * 40 + (i % 2 ? 58 : 0), 98) + 5 * a + T * s.W * 24; y = T * 68 - 3; if (u > u1) { k = (x - along(CX, yl)) / along(HWD, yl); if (k < -1 || k > 1) continue; y = 35 + (yl - 35) * Math.exp((u - u1) * 11); if (y > 63) continue; x = along(CX, y) + k * along(HWD, y); floatLeaf(x, y, i, 1); } else leafAt(x, y, i, a > 0.4 ? 0 : a > -0.4 ? 2 : 1); } }
/* wind: they come across in waves, each wave rolling over once in the gap */
function galeLeaves(qn) { var i, u, l, x, y, v, k; for (i = 0; i < 52; i++) { u = s.lt * 0.42 + (i % 4) * 0.25 + hs(i * 3.7) * 0.13; l = fl(u); if (!drops('gl', i, l, qn * (0.45 + 0.55 * ((l + i) % 3 ? 1 : 0.2)))) continue; u -= l; v = hs(i * 3 + l * 1.7); k = 7 * sm(u, 0.3, 0.45) * (1 - sm(u, 0.55, 0.7)); x = u * 148 - 10 + k * Math.cos(u * 26 + i); y = 8 + v * 44 - 7 * Math.sin(u * PI) + k * 0.8 * Math.sin(u * 26 + i) + u * 6; leafAt(x, y, i, fl(u * 26 + i)); } }
function pourLeaves(qn) { var i, u, l; for (i = 0; i < 12; i++) { u = t * (0.6 + 0.05 * (i % 4)) + i * 0.618; l = fl(u); if (!drops('pl', i, l, qn)) continue; u -= l; leafAt(12 + hs(i * 5 + l) * 104 + u * 3, u * 66 - 2, i * 2 + 1, i); } }
/* the gust tears a handful out of the crown and carries it down the gorge */
function gustLeaves() { var i, a, x0, x, y, n = rn(22 * s.gq); if (s.ga > 9) return; for (i = 0; i < n; i++) { x0 = 4 + hs(i * 3.3 + s.gn) * 40; a = s.ga - (x0 + 6) / 34 - hs(i * 1.3) * 0.7; if (a < 0) continue; x = x0 + (11 + 10 * hs(i * 2.9)) * a + 3 * Math.sin(a * 2.4 + i); y = 6 + hs(i * 5.1 + s.gn) * 13 + 2 * a + 1.5 * a * a + 1.6 * Math.sin(a * 3 + i * 2); if (y > 48 + (i * 5) % 13) continue; leafAt(x, y, i, fl(a * 4 + i)); } }
function flying() { var a = [0.8, 0.75, 0.55, 0.7, 0.45, 0.4, 0.1, 0.5, 0.35, 0.18, 0.4, 0][pg], g = pg === 2 ? 1 : pg === 11 ? 0.8 : 0; if (s.tk < 1.5) g = a = 0; if (live('cl', a)) calmLeaves(a); if (live('gl', g)) galeLeaves(g); g = pg === 6 && s.tk > 5 ? 0.9 : 0; if (live('pl', g)) pourLeaves(g); gustLeaves(); }

/* ---- what falls ---- */
function fRain(p, d) { var i, j, u, l, x, y, v; for (i = 0; i < 64; i++) { v = i % 2 ? 70 : 58; u = t * v / 86 + (i * 0.618034) % 1; l = fl(u); if (!drops('rain', i, l, r[5])) continue; y = fl((u - l) * 86) - 14; x = fl(hs(i * 1.9 + l * 3.7) * 150 - (y + 14) * 0.22); if (y > 60 - (i * 7) % 14) continue; for (j = 0; j < 8; j++) q(x - fl(j * 0.22), y + j, i % 2 ? p : d, i % 2 ? 0.6 : 0.4); } if (r[5] > 0.4) for (i = 0; i < 18; i++) { u = t * 1.1 + i * 0.37; l = fl(u); u -= l; x = 14 + hs(i * 3 + l * 1.3) * 94; y = 49 + hs(i * 5 + l) * 13; if (u < 0.5 && REG[fl(y) * W + fl(x)] === 0) { l = 1 + u * 5; bar(x - l, y, 2, 1, p, 0.7); bar(x + l, y, 2, 1, p, 0.7); } } }
function fPour(p, d) { var i, j, u, l, x, y, v; for (i = 0; i < 100; i++) { v = i % 3 ? 104 : 84; u = t * v / 90 + (i * 0.618034) % 1; l = fl(u); if (!drops('pour', i, l, r[6])) continue; y = fl((u - l) * 90) - 14; x = fl(hs(i * 1.9 + l * 3.7) * W); for (j = 0; j < (i % 3 ? 13 : 8); j++) if (y + j < 62 - (i * 5) % 14) q(x, y + j, i % 3 ? p : d, i % 3 ? 0.5 : 0.3); if (y > 20 && y < 34 && x > BX0 && x < BX1) { j = floorY(x); q(x - 1, j - 1, p, 0.9); q(x + 1, j - 1, p, 0.9); } } }
function fGale(p, d) { var i, j, u, l, x, y, v; for (i = 0; i < 66; i++) { v = i % 3 ? 92 : 76; u = t * v / 88 + (i * 0.618034) % 1; l = fl(u); if (!drops('gale', i, l, r[11])) continue; y = fl((u - l) * 88) - 14; x = fl(hs(i * 1.9 + l * 3.7) * 220 - 96 + (y + 14) * 1.2); if (y > 62 - (i * 7) % 14) continue; for (j = 0; j < 8; j++) q(x + fl(j * 1.2), y + j, i % 3 ? p : d, i % 3 ? 0.5 : 0.35); } }
function fHail(p) { var i, u, l, x, y, v, a, j, z; for (i = 0; i < 56; i++) { u = t * (0.95 + (i % 5) * 0.06) + (i * 0.618034) % 1; l = fl(u); if (!drops('hail', i, l, r[7])) continue; u -= l; x = hs(i * 1.9 + l * 3.7) * 132 - 4; z = i % 4 === 3; y = z ? 47 + hs(i * 2.3 + l) * 14 : x > BX0 && x < BX1 ? floorY(x) : x > 95 ? 5 + hs(i * 2.3 + l) * 6 : x < 40 ? (i % 2 ? GY : 50) : 46; v = 0.62; if (u < v) { a = -4 + (y + 3) * u / v; j = x + 5 * u / v; } else { u = (u - v) / (1 - v); if (z && x > 40) { bar(x + 4 - u * 2, y - 3 * Math.sin(u * PI), 1, 2, p); bar(x + 7 + u * 2, y - 3 * Math.sin(u * PI), 1, 2, p); continue; } a = y - 1 - 7 * 4 * u * (1 - u) * (0.6 + 0.6 * hs(i)); j = x + 5 + (hs(i * 3 + l) - 0.4) * 9 * u; } bar(j, a, 2, 2, p); } }
function fSleet(p) { var i, j, u, l, x, y, v; for (i = 0; i < 70; i++) { v = i % 2 ? 40 : 54; u = t * v / 84 + (i * 0.618034) % 1; l = fl(u); if (!drops('sleet', i, l, r[8])) continue; y = fl((u - l) * 84) - 10; x = fl(hs(i * 1.9 + l * 3.7) * 160 - 32 + (y + 10) * 0.4); if (y > 61 - (i * 7) % 14) continue; if (i % 2) { q(x, y, p, 0.9); q(x + 1, y, p, 0.9); q(x + 1, y + 1, p, 0.7); } else for (j = 0; j < 4; j++) q(x + fl(j * 0.5), y + j, p, 0.55); } }
function fSnow(p) { var i, u, l, x, y, v; for (i = 0; i < 74; i++) { v = 7 + i % 6; u = t * v / 74 + (i * 0.7549) % 1; l = fl(u); if (!drops('snow', i, l, r[9])) continue; y = (u - l) * 74 - 4; x = hs(i * 1.9 + l * 3.7) * 134 - 6 + Math.sin(t * 0.7 + i) * 2.4 + y * 0.06; if (y > 62 - (i * 7) % 14) continue; if (i % 5 < 2) bar(x, y, 2, 2, p); else q(x, y, p, 0.95); } }
function fall() { var p = mx(snow, WHITE, 0.4 * wd), d = mx(ik, P.s0, 0.4); if (live('rain', r[5])) fRain(p, d); if (live('pour', r[6])) fPour(p, d); if (live('gale', r[11])) fGale(p, d); if (live('hail', r[7])) fHail(p); if (live('sleet', r[8])) fSleet(p); if (live('snow', r[9])) fSnow(p); }
/* fog: banks lie one behind the other; a big one drifts through the gorge and takes the fall, the ridges and the bridge with it */
var MB = [[[-60, 25, 78, 17, 5.2], [30, 41, 120, 10, 1.4]], [[70, 48, 100, 8, -1.6], [-20, 60, 120, 7, 2.4], [90, 33, 60, 7, -3.1]]];
function mist(k) { var a = w[4], c = mx(P.s3, P.s2, 0.1 + 0.14 * k), hi = mx(c, WHITE, 0.24 * wd + 0.07), B = MB[k], i, b, X, x, y, h, e, u; if (a < 0.02) return; for (i = 0; i < B.length; i++) { b = B[i]; X = mod(b[0] + t * b[4] + 130, 270) - 130; for (x = Math.max(0, fl(X)); x < Math.min(W, X + b[2]); x++) { u = (x - X) / b[2]; e = Math.min(1, Math.min(u, 1 - u) * 6); h = b[3] * e + 1.6 * Math.sin(x * 0.11 + i * 2 + t * 0.12) + 1.2 * (noise(x / 4, i) - 0.5); for (y = 0; y < h; y++) q(x, b[1] + y - h * 0.5, y < 3 ? hi : c, (k ? 0.5 : 0.84) * a * e * (y > h - 3 ? 0.6 : y < 4 ? 0.3 + 0.18 * y : 1)); } } }
/* shadows of the clouds cross both walls, the bridge and the water */
var SV = new Float32Array(1700);
function shade(a) { var x, y, v, n, k; for (k = 0; k < 1700; k++) SV[k] = sm(Math.sin((k / 10 - s.cs) * TAU / 104), -0.05, 0.2) * a; for (y = 0; y < H; y++) for (x = 0; x < W; x++) { n = y * W + x; if (y < 24 && !REG[n]) continue; v = SV[10 * x + 7 * Math.max(0, y - 24)]; if (v < 0.01) continue; n *= 3; fb[n] *= 1 - v * 1.05; fb[n + 1] *= 1 - v * 0.9; fb[n + 2] *= 1 - v * 0.62; } }

var E = 1e-9;
function one(n) { var o = new Float64Array(12); o[n] = 1; return o; }
/* the first frame: the place already settled */
function setup(c, lampOn) {
  var i, j, z, m;
  s = c.st.mgv = { v: one(pg), g: one(pg), r: one(pg), mv: one(pg), hv: new Float64Array(3), kd: pg, th: T3, tk: 99, ck: 99, t: E, bt: E, wr: 0, bow: E, sun: (T3 === 1 ? SUNY : 46) + E, moon: (T3 === 2 ? MY : -14) + E, lamp: lampOn + E, sn: (pg === 9 ? 1 : 0) + E, ice: (pg === 8 ? 1 : 0) + E, pile: (pg === 7 ? 1 : 0) + E, W: WIND[pg] + E, fl: (pg === 6 ? 1 : pg === 11 ? 0.45 : 0) + E, lvl: LEVEL[pg] + E, rush: RUSH[pg] + E, froth: FROTH[pg] + E, sway: SWAY[pg] + E, cx: 8 + E, cs: 40 + E, lt: 3.3, wt: 2.1, bt2: 0.4, ft: 40.5, ed: E, fz: 1.5, f0: 9 + E, fn: 0, fa: E, fk: E, nb: 0, pk: '', pp: null, plk: ['', '', '', ''], plate: new Uint8Array(N * 3), K: { c: 2.5, u: pg === 6 || pg === 11 || pg === 2 ? 1 : E }, rl: [], DF: {}, LV: {}, now: 0,
    ga: 8 + E, gz: 5.5, gp: E, gq: E, gn: 1, rf: 6 + E, da: 99 + E, dz: 9.5, dx: 80 + E, dy: 40 + E, dk: 0, sa: 9 + E, sp: -1, sz: 5.5, ra: 99 + E, sk: 0, ps: new Float64Array(PADS.length) };
  s.hv[T3] = 1;
  for (i = 0; i < 28; i++) { z = [81 + (hs(i * 3.1) - 0.5) * 14, 46.6 + E, i % 4, 0, 0, E, E, E]; if (i % 5 === 0 && s.lvl < 0.6) { z[4] = 1; z[5] = i * 1.3; z[6] = hs(i * 5.7); z[0] = EDDY[0] + (2.4 + z[6] * 7) * Math.cos(z[5]); z[1] = EDDY[1] + (2.4 + z[6] * 7) * 0.36 * Math.sin(z[5]); } else for (j = 0; j < i * 1.5; j++) { if (z[1] > 64) break; m = vel(z[0], z[1]); z[0] += m[0] * 0.03; z[1] += m[1] * 0.03; } s.rl.push(z); }
}
var SUNY = 20, SLIDE = [4, 6, 8, 11, 15, 20], SWAY = [0.55, 0.6, 1.7, 0.45, 0.3, 0.45, 0.6, 0.55, 0.45, 0.35, 0.25, 2.5], GUSTY = [0.8, 0.9, 1.2, 0.6, 0.35, 0.5, 0.3, 0.7, 0.4, 0.2, 0.7, 1.3];
function clocks(lampOn) {
  var i, j; if (s.kd !== pg) { s.wr = pg < 2 && (s.kd >= 5 && s.kd <= 8 || s.wr) ? 1 : 0; s.tk = 0; if (s.kd > 1 || pg > 1) s.bt = 0; } if (s.kd !== pg || s.th !== T3) s.ck = 0; s.tk += dt; s.ck += dt; s.bt += dt; s.kd = pg; s.th = T3;
  for (i = 0; i < 12; i++) { s.v[i] += ((i === pg ? 1 : 0) - s.v[i]) * (1 - Math.exp(-dt * 0.27)); s.g[i] += (s.v[i] - s.g[i]) * (1 - Math.exp(-dt * 0.4)); s.mv[i] = clamp(s.mv[i] + (i === pg ? dt : -dt) / 9, 0, 1); s.r[i] = clamp(s.r[i] + (i === pg ? (s.tk > 3 ? dt / 8 : 0) : -dt / 8), 0, 1); }
  j = s.tk > 5 ? 0.09 : 0; go('sn', pg === 9 ? 1 : 0, j); go('ice', pg === 8 ? 1 : 0, j); go('pile', pg === 7 ? 1 : 0, j); go('fl', pg === 6 ? 1 : pg === 11 ? 0.45 : 0, j); go('lvl', LEVEL[pg], s.tk > 4 ? 0.07 : 0); go('W', WIND[pg], 0.12); go('sway', SWAY[pg], 0.22); go('rush', RUSH[pg], 0.08); go('froth', FROTH[pg], 0.02); go('lamp', lampOn, 0.5);
  s.cx += dt * (0.7 + 5 * s.W * s.W); s.cs += dt * 6; s.lt += dt * (0.9 + 0.4 * s.W); s.wt += dt * (0.8 + 1.2 * Math.min(1, s.W)); s.bt2 += dt * (0.6 + 0.7 * Math.min(1.4, s.W)); s.ft += dt * 16 * s.rush; s.ed += dt * 0.55 * s.rush;
  s.sun += clamp(((T3 === 1 ? SUNY : 46) - s.sun) * 0.5, -2.6, 2.6) * dt; s.moon += clamp(((T3 === 2 ? MY : -14) - s.moon) * 0.5, -5, 5) * dt;
  var sf = s.sfr || (s.sfr = STORMF.make({ id: 'maplegorge', x0: 14, x1: 112, y1: 40, top: 1, base: 20, ground: 30, size: 'medium', designs: 'ABC', free: [34, 88], light: -1, from: -1, levels: 5, haze: 0, tint: 0.4 })); STORMF.step(sf, w[10], t); s.fa = sf.flash; s.fk = rn(s.fa * 8) / 8;
  /* the larger things, each on a clock of its own: gust, raft, torn bough, snow letting go */
  s.ga += dt; s.gz -= dt; if (s.gz <= 0) { s.gn++; s.gz = 12 + 5 * hs(s.gn * 1.7); s.ga = E; s.gp = GUSTY[pg]; s.gq = pg === 9 ? 0.15 : pg === 8 ? 0.3 : pg === 2 || pg === 11 ? 1 : 0.8 * Math.min(1, s.gp + 0.3); }
  s.rf += dt; if (s.rf > 21) s.rf = E; s.da += dt; s.dz -= dt; if (s.dz <= 0) { s.dz = 19 + 6 * hs(s.gn * 2.3); if (s.da > 9) { s.da = E; s.dy = 40 + E; s.dk = s.lvl > 0.5 ? 1 : 0; } }
  s.sa += dt; s.ra += dt; for (i = 0; i < s.ps.length; i++) if (s.ps[i] > 0) s.ps[i] = Math.max(0, s.ps[i] - dt / 14);
  s.sz -= dt; if (s.sz <= 0) { s.sz = 9; s.sk++; if (s.sn > 0.7) { if (s.sk % 3 === 0) s.ra = E; else { s.sp = SLIDE[s.sk % 6]; s.sa = E; s.ps[s.sp] = 0.92; } } }
}
function palette(h) {
  var u = [], id = '', z, i, j, a, e, c0, c1, c2; for (z = 0; z < 3; z++) if (h[z] > 0) for (i = 0; i < 12; i++) if (w[i] > 0) { a = h[z] * w[i]; u.push(a, PAL[z][i]); id += z + ',' + i + ',' + a + ';'; }
  if (s.pk === id) { P = s.pp; return; } P = {}; for (j = 0; j < PN.length; j++) { c0 = c1 = c2 = 1e-7; for (i = 0; i < u.length; i += 2) { a = u[i]; e = u[i + 1][j]; c0 += e[0] * a; c1 += e[1] * a; c2 += e[2] * a; } P[PN[j]] = [c0, c1, c2]; } s.pk = id; s.pp = P;
}
W3.add({ id: 'maplegorge', name: 'Maple Gorge', how: 'White falls pour through a gorge of red maples and leaves ride the current; rain swells the water, wind strips more leaves, snow caps the ledges, a tea hut lights up',
  ev: [{ id: 'egrets', mean: 900, dur: 12, ok: function (z) { return z.day && !z.storm && !z.rain; }, draw: function (e) { for (var i = 0; i < 3; i++) ebird(Math.round(100 - e.p * 60 - i * 7), Math.round(26 - e.p * 40 + (i % 2) * 3), Math.floor(e.tt * 2 + i * 0.6) % 2, '#ffffff', 1); } }],
  draw: function (c, o) {
    var k = wk(c, o), i, a, h, lampOn;
    pg = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 }[o.page]; s = c.st.mgv; dt = k.dt;
    if (pg === undefined) pg = o.wx === 'storm' ? 11 : o.wx === 'rain' ? 5 : o.wx === 'snow' ? 9 : o.wind >= (s && s.kd === 2 ? 16 : 20) ? 2 : o.wx === 'cloudy' ? 3 : 0;
    T3 = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0; lampOn = T3 || pg > 2 && pg !== 7 && pg !== 10 ? 1 : 0;
    if (!s) setup(c, lampOn);
    s.t += dt; s.now++; t = s.t; w = share(s.v); clocks(lampOn); w = share(s.v); r = s.r; for (i = 0; i < 3; i++) s.hv[i] = clamp(s.hv[i] + (i === T3 ? dt : -dt) / 10, 0, 1); h = share(s.hv); wd = h[0]; wu = h[1]; wn = h[2];
    palette(h); ik = P.ik; low = P.lo; snow = P.sn; GL = [];
    sunV = wu * by([1, 0.85, 1, 0.12, 0.35, 0, 0, 1, 0, 0.7, 0.55, 0.08]); moonV = wn * by([1, 0.9, 0.95, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
    dark = wu * 0.2 + wn * 0.24;
    bg = rows([[0, P.s0], [11, P.s1], [20, P.s2], [29, P.s3]]);
    i = s.pk + rn(s.sn * 60) + '/' + rn(s.ice * 60) + '/' + s.fk; if (s.plk[0] === '') { plate(4); s.plk = [i, i, i, i]; } else if (s.plk[s.now & 3] !== i) { s.plk[s.now & 3] = i; plate(s.now & 3); } inks();
    skyFill(); heavens(); land(); falls(); river(); rocks(); spouts(); rideLeaves(); drift(); mist(0);
    trunk(); crowns(1); hut(); roof(); stoneLamp(); bridge(); crowns(0); branch(); fisher(); slides(); flying(); spray(); mist(1);
    a = w[1] * (0.25 * wd + 0.2 * wn + 0.18 * wu); if (a > 0.02) shade(a);
    for (i = 0; i < GL.length; i++) glo(GL[i][0], GL[i][1], GL[i][2], GL[i][3], GL[i][4]);
    fall();
  } });
})(Math);
