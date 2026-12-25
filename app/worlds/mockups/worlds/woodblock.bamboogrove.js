/* Bamboo Grove: a nave of giant bamboo. Thick stems stand cut by the frame, rank behind rank pales into green light, and a stone path with lanterns bends over a small stream to a thatched gate. Nobody is here: wind goes through in waves, leaves rain down, beams swing, and every stem has a spring in it. */
(function (Math) {
var W = 128, H = 64, N = W * H, PI = Math.PI, TAU = PI * 2, fl = Math.floor, rn = Math.round;
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function sm(p, a, b) { var t = clamp((p - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }
function hs(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mx(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
function mod(a, b) { return ((a % b) + b) % b; }
var HL = {}; function hl(n) { var v = HL[n]; return v === undefined ? (HL[n] = hs(n)) : v; }
function noise(x, y) { var i = fl(x), j = fl(y), u = x - i, v = y - j; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); return lerp(lerp(hl(i + j * 57), hl(i + 1 + j * 57), u), lerp(hl(i + j * 57 + 57), hl(i + 58 + j * 57), u), v); }

/* figures are cut on a block of their own first, so each gets one clean contour */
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
/* a line through points [x, y, x, y ...] read at x */
function along(A, v) { for (var i = 0; i < A.length - 2; i += 2) if (v < A[i + 2]) return lerp(A[i + 1], A[i + 3], clamp((v - A[i]) / (A[i + 2] - A[i]), 0, 1)); return A[A.length - 1]; }

/* ---- the prints. One row per weather: clear partly windy cloudy fog rain downpour hail sleet snow lightning storm.
   sky at y 0 14 28 42 | far hill, near hill, field | stem lit, body, dark, joint | leaves light to dark | moss lit, moss, shade | stone, shade | thatch light to dark | wood, dark | ink, low light | snow, snow shade ---- */
var PN = 's0 s1 s2 s3 h0 h1 h2 c0 c1 c2 cn l0 l1 l2 g0 g1 g2 st sd t0 t1 t2 b0 b1 ik lo sn ss'.split(' ');
var PAL = [[
 '8cb ade dfd ffd|9cb 6b9 ae9|ae7 5b7 287 efb|be6 6b5 386|bd6 8c6 5a6|eed a9b|fd8 da5 a75|c85 844|245 ffb|fff bdf',
 '28d 5be aef dff|6ad 3a8 8e6|9e6 3b6 176 dfa|ae4 5b4 276|9e4 5c4 396|eef 99c|fd7 db5 a76|c85 744|136 ffc|fff bcf',
 '4ac 7cd bed efc|7bc 5a9 ce7|ce6 7b5 386 ffb|de6 9c4 587|de7 ac5 7a5|fed a9b|fda eb6 b76|d95 854|246 ffd|fff bdf',
 '9ab abb bcc ddd|9ab 798 9b9|ab9 798 566 cdb|9b7 697 465|9b8 798 576|ccc 889|dca ba7 876|a76 655|345 fed|eee bbc',
 'bcc cdd dee eee|cdd bcc ccc|bcb 9ba 798 ded|bca 9ba 798|bcb acb 9ba|ddd aab|ddc cba a99|a98 877|456 fed|fff cdd',
 '246 468 799 9bb|689 476 597|8c8 386 255 bea|6b6 386 265|596 485 365|9ab 568|ba7 986 654|854 533|123 fd9|dee aab',
 '668 779 88a 9ab|89a 679 688|9ba 588 466 bcc|8a9 688 466|799 688 577|aab 668|a99 877 656|866 545|234 fda|dee aab',
 '13a 36c 7be dff|69d 48a 7cb|af9 4c9 187 efd|9e8 4b7 186|8da 5b8 398|eef 88c|feb da8 97a|c87 746|125 ffd|fff bdf',
 '778 889 a9a bab|99a 878 998|aba 798 666 ccb|9a8 787 566|a9a 898 777|bbb 778|cba a98 767|976 655|334 fec|eee bbc',
 '7ad 9ce cdf eef|bce 9bd def|9c9 5a8 376 def|8b8 598 376|cdf bce 9be|cce 88b|cba a98 778|a87 756|247 fee|fff bdf',
 '2a9 6cb ce9 fe8|6a9 487 9c6|be6 5a6 276 efa|ae5 5a5 276|ac5 7b5 496|eec 99a|fd8 d96 a66|c85 744|135 ffb|fff bce',
 '345 456 678 9a8|577 465 576|8b7 475 354 ac9|7a6 475 354|686 575 465|899 556|a97 875 644|754 433|112 fd8|ccd 99b'
], [
 '267 698 dc7 f95|c76 875 a85|fc6 7a5 365 fd9|bb5 685 354|b95 775 465|da9 747|fa5 c74 745|d74 634|213 fb4|fda a89',
 '15a 59c dbb fc8|a8b 689 8a8|fd9 5a8 267 fea|cc7 5a7 266|9a7 6a7 477|dcc 669|fc8 c96 857|d85 645|124 fd8|fdc 9ac',
 '414 846 d66 fb5|a56 746 965|fb5 986 455 fd7|db5 985 545|c85 966 645|eb9 746|fa6 c65 745|e74 735|203 fd6|fca a68',
 '455 566 787 ca7|877 566 776|ca7 675 454 ba8|897 675 454|886 675 555|a99 667|b97 965 644|965 544|123 fa6|ccc 99a',
 'a9b cab ebb fcb|dbb bab cba|cba a99 877 ecb|bb9 a99 887|cb9 ba9 a98|dcb a99|ecb ca9 a88|b98 987|435 fd9|fed dbb',
 '134 356 677 a97|576 365 475|9b7 475 254 ca9|796 475 254|676 475 365|a99 557|a86 864 543|854 533|012 fb6|ddd 88a',
 '325 436 658 979|657 546 556|a87 675 446 ba9|987 666 445|767 656 546|a88 657|a87 865 644|855 534|113 fa7|ddd 99b',
 '027 24a 87b fb9|76b 459 57a|fda 4a9 166 fec|cc8 4a8 156|9aa 689 478|edd 77b|fca c87 85a|d76 645|013 fda|fed 99d',
 '434 545 867 b88|766 655 766|b99 776 555 caa|998 776 555|877 766 655|a99 667|b98 976 655|965 544|213 fb8|dcc 99a',
 '358 67b b9c fcb|a9c 88b bac|eca 687 456 fdc|9a8 687 456|dbd bad 99c|cbc 779|cba a89 768|a77 646|224 fca|fde a9d',
 '046 267 8a7 fc6|476 365 684|fc7 585 254 fe9|bb6 585 254|885 675 465|cb9 657|fb6 c75 745|c74 634|013 fe9|edc 89a',
 '223 334 546 c65|644 434 545|b87 565 344 a98|886 565 344|665 554 444|988 556|975 754 533|744 433|112 f96|bbb 88a'
], [
 '027 14a 38b 6bc|258 146 268|9dc 387 155 bec|6b8 286 145|398 276 155|9bc 457|a98 767 446|865 423|013 fd7|def 78c',
 '036 167 3a9 8cb|388 155 287|ade 398 154 cfd|8c9 386 144|5b9 387 165|ace 467|ba9 877 546|866 433|013 fe9|def 79b',
 '318 54b 87c bbe|66a 448 569|bbe 679 346 dde|99b 578 345|78b 568 447|bbd 558|bab 878 547|867 534|103 fda|eef 88c',
 '344 455 566 778|566 455 566|8a9 576 344 9ba|797 565 344|686 565 454|899 556|987 765 544|755 433|012 fb6|bbc 778',
 '467 689 8aa abb|8aa 799 8a9|acb 799 577 bdc|9b9 799 588|9ba 8a9 788|bcc 789|ba9 988 777|977 666|123 fea|eff 9bb',
 '023 145 367 589|356 244 354|7b9 365 144 9cb|596 365 144|476 365 254|8aa 456|886 664 443|744 422|001 fb6|bcd 79a',
 '235 346 568 78a|568 457 467|8ac 568 345 abd|79a 568 345|679 568 457|89b 557|989 767 546|856 534|012 fb7|cde 89b',
 '019 14b 48d 9df|48b 269 47a|bff 4a9 157 dff|9db 399 156|7cc 4aa 278|cdf 57a|cbb 98a 669|876 545|013 ffd|fff 8ad',
 '434 545 667 888|667 556 656|a9a 767 545 bab|898 767 545|888 777 666|aab 667|a99 877 656|866 544|112 fb7|ddd 99a',
 '136 358 69b bce|68b 479 8ac|ace 487 256 cee|7a9 487 256|bcf 9be 79c|abe 569|99b 779 558|867 545|013 fda|eff 9be',
 '306 529 84a d8b|649 436 648|ebe 677 345 fcf|a98 677 345|88a 679 557|bad 668|b9a 968 647|857 534|103 fcf|ecf 96b',
 '112 233 345 677|344 233 344|798 465 244 9a9|686 465 244|576 465 354|789 446|876 654 433|744 422|001 fb6|9ab 668'
]].map(function (h) { return h.map(function (l) { return l.replace(/\|/g, ' ').split(' ').map(h3); }); });
/* how much air lies in front of each rank, farthest first */
var AIR = [
  [0.5, 0.46, 0.44, 0.58, 0.93, 0.62, 0.74, 0.4, 0.66, 0.5, 0.44, 0.56],
  [0.3, 0.26, 0.26, 0.38, 0.84, 0.4, 0.52, 0.24, 0.44, 0.34, 0.26, 0.34],
  [0.16, 0.12, 0.12, 0.22, 0.62, 0.24, 0.34, 0.1, 0.24, 0.18, 0.1, 0.2],
  [0.02, 0, 0, 0.05, 0.16, 0.06, 0.12, 0, 0.06, 0.04, 0, 0.04],
  [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]];

/* ---- the fixed place: the light stands between x 38 and x 88; everything else is grove ---- */
var GY = 46, SX = 62, MX = 66, MY = 14, G0 = 38, G1 = 88;
var R1 = [], R2 = [], GC = new Uint8Array(N), NZ = new Float32Array(N), GR = new Float32Array(N), FAN = new Float32Array(N), HZN = [], HZL = [], CLOUD = [], EDGE = [], PTH = [], PM = new Uint8Array(N), STM = [], SMK = new Float32Array(N), HR = [], HB = [];
var PCX = [44, 84, 45, 82, 46, 78, 47, 74.5, 48, 72, 50, 68.5, 52, 66.6, 54, 66, 56, 66.6, 58, 68, 60, 70, 63, 74], PHW = [44, 2.2, 46, 3, 48, 4.4, 50, 6, 54, 9.4, 58, 13.4, 63, 19];
var SYC = [0, 62, 40, 58, 66, 55, 88, 54, 98, 53, 104, 50, 112, 47.6, 127, 46.6], SHW = [0, 2.6, 66, 2, 92, 1.8, 99, 2.4, 106, 1.4, 127, 0.9];
(function () {
  var x, y, i, k, u, v, n, r, l, rr, jag, a, b, c, d, e, o, g, z, T, CM0;
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) { n = y * W + x; NZ[n] = clamp(0.5 + (noise(x / 8, y / 1.6) - 0.5) * 1.2, 0.02, 0.98); GR[n] = 0.012 * Math.sin((y + 4 * noise(x / 40, y / 13)) * 2.1); }
  for (x = 0; x < W; x++) {
    R1.push(39 - 6.4 * Math.exp(-Math.pow((x - 47) / 8, 2)) - 5 * Math.exp(-Math.pow((x - 78) / 8, 2)) + 0.6 * Math.sin(x * 0.42) + 0.5 * Math.sin(x * 0.9 + 1));
    R2.push(42 - 2.4 * Math.exp(-Math.pow((x - 40) / 9, 2)) - 1.4 * Math.exp(-Math.pow((x - 90) / 9, 2)) + 0.8 * Math.sin(x * 0.2 + 1));
    EDGE.push(GY + (hs(fl(x / 3) * 1.7) > 0.5 ? 1 : 0) - (x < 34 ? 1 : 0));
  }
  /* the grove's own depth either side: bands that darken away from the light, their edges cut in leaf points */
  for (y = 0; y < 47; y++) {
    jag = [0, 1.5, 3, 4, 2.4, 1, 0.4][y % 7]; a = [0.6, 0, 1.4, 3.2, 4.4, 2.6, 1.4][y % 7]; v = y < 12 ? (12 - y) * 0.12 : 0;
    l = G0 - 4 + 5 * noise(y / 6.5, 3.3) * (y < 34 ? 1 : 0.4) + jag + v; rr = G1 + 5 - 7 * noise(y / 7.5, 8.1) * (y < 26 ? 1 : 0.3) - a - v;
    for (x = 0; x < W; x++) { u = x < l ? (l - x) / 38 : x > rr ? (x - rr) / 38 : -1; if (u < 0) continue; k = fl((u + 0.05 * Math.sin(y * 0.5 + x * 0.1)) * 6.4); HZN.push((y * W + x) * 3); HZL.push((y * 6 + clamp(k, 0, 5)) * 3); }
  }
  for (y = 44; y < H; y++) for (x = 0; x < W; x++) { v = noise(x / 12 + 4, (y - GY) / 2.7 + 9); GC[y * W + x] = v > 0.6 ? 1 : v < 0.36 ? 3 : 2; }
  /* the path: big worn slabs near, narrowing as they go; [x, y, tone, lane, distance] */
  var RW = [44, 45, 46, 47, 48, 50, 52, 57, 60, 64];
  for (y = 44; y < H; y++) { k = 0; while (y >= RW[k + 1]) k++; for (x = 0; x < W; x++) {
    a = along(PCX, y); b = along(PHW, y) + 0.7 * (hs(k * 3 + (x > a ? 1 : 0)) - 0.5) * (y > 50 ? 2 : 0.6); u = (x - a) / b; if (u < -1 || u > 1) continue;
    n = y * W + x; PM[n] = 1; o = 1; g = 0;
    if (y >= 52 && y < 57) { /* two long slabs over the stream */ g = Math.abs(u) > 0.93 ? 2 : y === 56 ? 2 : y === 52 ? 3 : Math.abs(u - 0.06) < 0.07 ? 4 : 1; }
    else { c = y > 50 ? 3 : y > 47 ? 2 : 1; v = (u + 1) / 2 * c + (hs(k * 5.1) - 0.5) * 0.5; d = v - fl(v); e = c > 1 && v > 0.12 && v < c - 0.12 && Math.min(d, 1 - d) * 2 * b / c < 0.55 ? 1 : 0; z = y === RW[k + 1] - 1; g = e || z && y > 57 ? 4 : y === RW[k] && y > 48 ? 3 : z && y > 48 ? 2 : 1; if (hs(k * 7 + fl(v) * 3) > 0.62 && g === 1) g = 5; }
    PTH.push([x, y, g, fl((u + 1) * 3.6) + 40, 15 * Math.log(y - 38)]);
  } }
  for (x = 0; x < W; x++) { a = along(SYC, x) + 0.4 * Math.sin(x * 0.3); b = along(SHW, x); for (y = 45; y < H; y++) { u = Math.abs(y - a) / b; if (u < 2.6) { n = y * W + x; SMK[n] = u; STM.push([x, y, u, y - rn(a)]); } } }
  /* the gate: a thatch on two posts, open, the way going on beneath it */
  for (y = 25; y < 35; y++) { u = (y - 25) / 9; l = rn(79 - 7.4 * Math.pow(u, 1.25)); r = rn(89 + 7 * Math.pow(u, 1.25)); for (x = l; x <= r; x++) { v = noise(x / 2.7, y / 3); k = y === 25 ? 3 : y === 34 ? (hs(x * 1.9) > 0.4 ? 2 : -1) : y === 33 || y === 29 && v > 0.4 ? 2 : x < l + 3 + u * 2 ? 0 : x > r - 4 ? 2 : v > 0.58 ? 0 : 1; if (k >= 0) HR.push([x, y, k, x === l ? 1 : 0]); } }
})();

/* ---- the stems: foot x, foot y, width, length, kind (0 far, 1 middle, 2 giant), leaning side, joint spacing, natural bow, how it bends, how it takes a load ---- */
var CU = [], RK = [0];
(function () {
  [1, 4, 8, 13, 20, 23, 28, 32, 36, 91, 95, 100, 103, 106, 111, 115, 118, 126].forEach(function (x, i) { CU.push([x, 44, 1, 52, 0, x < 30 || x === 91 ? 1 : -1, 6 + i % 3, 0.05 + 0.06 * (i % 3), 0.6, 0.35 + 0.2 * (i % 3)]); }); RK.push(CU.length);
  [[10, 46], [18.6, 45], [29.5, 46], [37.6, 45], [91.6, 45], [102, 46], [109, 45], [116, 46]].forEach(function (p, i) { CU.push([p[0], p[1], 2, 56, 0, p[0] < 36 || i === 4 ? 1 : -1, 7 + i % 3, 0.1 + 0.05 * (i % 3), 0.75, 0.5 + 0.3 * (i % 2)]); }); RK.push(CU.length);
  [[15.6, 49, 4, 64, 0.1, 0.8, 0.8, 10], [104.6, 46, 3, 60, 0.12, 0.8, 1.2, 9], [113, 46, 4, 62, 0.08, 0.7, 0.7, 11], [34.4, 49, 4, 65, 0.09, 1, 2.35, 10], [97.6, 48, 4, 64, 0.1, 1, 2.3, 10]].forEach(function (p) { CU.push([p[0], p[1], p[2], p[3], 1, p[0] < 60 ? 1 : -1, p[7], p[4], p[5], p[6]]); }); RK.push(CU.length);
  CU.push([25, 55, 7, 72, 2, 1, 14, 0.07, 0.34, 0.2]); RK.push(CU.length);
  CU.push([5, 66, 11, 80, 2, 1, 19, 0.05, 0.22, 0.12]); CU.push([121.9, 66, 10, 80, 2, -1, 17, 0.06, 0.24, 0.12]); RK.push(CU.length);
  CU = CU.map(function (z) { return Float64Array.from(z); });
  /* shadows run away from the light in the gap toward the viewer */
  CU.forEach(function (z) { if (!z[4]) return; var k = (z[0] - SX) / (z[1] - 36), y, x, w, i; for (y = fl(z[1]); y < H; y++) { x = z[0] + k * (y - z[1]); w = z[2] * (0.5 + 0.03 * (y - z[1])) + Math.abs(k) * 0.4; for (i = fl(x - w); i <= x + w; i++) if (i >= 0 && i < W) FAN[y * W + i] = Math.max(FAN[y * W + i], 1 - (y - z[1]) / 32); } });
})();
var NC = CU.length, PH = CU.map(function (z, i) { return hs(i * 3.7) * TAU; }), ARC = [31, 32, 29, 31, 32];
/* lanterns: x of the middle, y of the foot, y of the flame, reach of the light */
var LAN = [[43, 53, 41, 22], [58, 49, 43, 13], [72, 46, 42, 8]];

/* ---- everything below draws one frame of the picture whose memory is s ---- */
var x9, s, P, t, dt, w, r, wd, wu, wn, T3, pg, ik, low, snow, GL, bg, stp = 0, toneInk, toneA = 0, sunV, moonV, dark, WHITE = [255, 255, 255], FIRE = [255, 160, 70], LAMP = [255, 226, 140];
var WIND = [0.05, 0.08, 0.6, 0.05, 0.01, 0.06, 0.03, 0.12, 0.08, 0.02, 0.005, 1.6], GUST = [0.3, 0.34, 0.9, 0.2, 0.05, 0.14, 0.06, 0.22, 0.12, 0.04, 0.015, 0.7], LOADS = [0, 0, 0, 0, 0.06, 0.18, 0.5, 0.05, 0.42, 1, 0, 0.1], WETS = [0, 0, 0, 0, 0.35, 0.8, 1, 0, 0.6, 0, 0, 1];
function tn(c) { return mx(c, toneInk, toneA); }
function by(A) { for (var z = 0, i = 0; i < 12; i++) z += A[i] * w[i]; return z; }
function go(key, to, sp) { s[key] += clamp(to - s[key], -sp * dt, sp * dt); return s[key]; }
function share(v) { var z = 0, w = v.map(function (q) { q = q < 0.005 ? 0 : q * q * (3 - 2 * q); z += q; return q; }); return w.map(function (q) { return q / z; }); }
function sl(i) { return 1 - sm(s.mv[i], 0, 1); }
function lampAt(x) { var a = 0, i, d; for (i = 0; i < 3; i++) { d = 1 - Math.abs(x - LAN[i][0]) / LAN[i][3]; if (d > 0) a = Math.max(a, 0.5 * d); } d = 1 - Math.abs(x - 84) / 16; return s.lamp * Math.max(a, d > 0 ? 0.5 * d : 0); }
function set(x, L) { stp++; toneInk = mx(ik, P.h1, 0.4); toneA = clamp(dark - lampAt(x) * (wn + 0.7 * wu + 0.3 * wd) - (L || 0), 0, 0.8); }
function done(ia, x) { var L = Math.max(sunV * 0.6, s.fa * 0.75), sd = x === undefined ? -1 : x < (moonV > sunV ? MX : SX) ? 1 : -1; if (L > moonV * 0.5) cutOff(ik, ia, low, L, sd); else cutOff(ik, ia, snow, moonV * 0.5, sd); }
function skyFill() { var y, x, u, i, e, g; for (y = 0; y < GY; y++) for (u = bg[y], i = y * W * 3, e = i + W * 3, x = y * W; i < e; i += 3, x++) { g = 1 + GR[x]; fb[i] = Math.min(255, u[0] * g); fb[i + 1] = Math.min(255, u[1] * g); fb[i + 2] = Math.min(255, u[2] * g); } }
function streak(X, y, L, c, a, h) { var x, u, th, j; for (x = Math.max(0, fl(X)); x < Math.min(W, X + L); x++) { u = (x - X) / L; th = (h || 2) * Math.pow(Math.sin(u * PI), 0.5) + 0.5 * Math.sin(u * 9 + y); for (j = 0; j < th; j++) q(x, y + j, c, a); } }
function mass(M, X, Y, K, a) { var i, x, p, z, u, tp, bt, y, v, n; for (i = 0; i < M.length - 1; i++) { p = M[i]; z = M[i + 1]; for (x = p[0]; x < z[0]; x++) { if (X + x < 0 || X + x >= W) continue; u = (x - p[0]) / (z[0] - p[0]); u = u < 0.34 ? 0 : u < 0.67 ? 0.5 : 1; tp = rn(lerp(p[1], z[1], u)); bt = rn(lerp(p[2], z[2], u)); for (y = tp; y < bt; y++) { if (Y + y >= GY) break; v = (y - tp) / (bt - tp + 2) + 0.75 * (NZ[(mod(y + 20, 44)) * W + mod(x + 9, 128)] - 0.5) + x * 0.002; q(X + x, Y + y, y >= bt - 1 ? K[3] : v < 0.3 ? K[0] : v < 0.52 ? K[1] : v < 0.78 ? K[2] : K[3], a); } } } }
var CP1 = [[0, 13, 14], [5, 11, 14], [9, 10, 15], [12, 6, 15], [16, 5, 15], [19, 7, 15], [23, 2, 15], [28, -2, 15], [31, -3, 15], [35, 0, 15], [39, 1, 15], [42, 6, 15], [47, 7, 15], [50, 10, 15], [56, 11, 15], [61, 13, 14], [67, 13, 14]], CP2 = [[0, 6, 7], [6, 4, 7], [10, 1, 7], [15, 0, 7], [18, 3, 7], [24, 4, 7], [31, 6, 7]], CH1 = [[0, 0, 23], [14, 0, 22], [22, 0, 24], [28, 0, 19], [34, 0, 20], [40, 0, 15], [45, 0, 16], [51, 0, 11], [56, 0, 9], [60, 0, 5], [65, 0, 3], [70, 0, 1]];
/* gale: long combed sheets with a flat foot, thick a third of the way back, drawn out to a thread at both ends */
function skGale(a, c1, c2, c3) { var i, x, u, h, X, j, n, y; for (i = 0; i < 3; i++) { n = [74, 58, 90][i]; X = mod(i * 71 + s.cx * (1.6 + i * 0.2), 230) - 92; for (x = Math.max(0, fl(X)); x < Math.min(W, X + n); x++) { u = (x - X) / n; h = [5, 4, 4][i] * Math.pow(Math.sin(PI * Math.pow(u, 1.6)), 0.8) + 0.8 * noise(x / 6 - X / 6 + i * 9, 2.5); y = [20, 29, 9][i] - fl(3 * u); for (j = 0; j < h; j++) q(x, y - j, j > h * 0.6 ? c1 : j > h * 0.25 ? c2 : c3, 0.85 * a); } } }
function skStars(a) { var i, j, x, y, u, X, h; for (i = 0; i < 26; i++) { x = 38 + fl(hs(i * 3.1) * 52); y = fl(hs(i * 7.7) * 34); if ((x - MX) * (x - MX) + (y - MY) * (y - MY) > 90) q(x, y, snow, a * (0.35 + 0.4 * hs(i)) * (0.85 + 0.15 * Math.sin(t * 0.7 + i * 2))); } }
function skDull(a) { var i, j, x, y, u, X, h; { u = mx(P.s0, P.s1, 0.4); for (x = 0; x < W; x++) { h = 9 + 2.6 * Math.sin(x * 0.035 + s.cx * 0.06) + 1.2 * Math.sin(x * 0.09 + 2); for (y = 0; y < h; y++) q(x, y, P.s0, 0.6 * a); } streak(mod(120 + s.cx * 0.5, 210) - 90, 17, 72, u, 0.6 * a, 4); streak(mod(20 + s.cx * 0.4, 210) - 90, 26, 86, u, 0.45 * a, 3); if (wu > 0.02) for (y = 0; y < 3; y++) bar(28 + y * 3, 33 + y, 40 - y * 7, 1, mx(low, [255, 120, 60], 0.25), 0.8 * a * wu); } }
function skPour(a) { var i, j, x, y, u, X, h; var c5; { c5 = mx(P.s2, P.s1, 0.5); for (x = 0; x < W; x++) { u = hs(fl((x + fl(s.cx * 0.7)) / 5) * 1.7); h = 24 + 16 * u; X = u > 0.5 ? P.s0 : c5; for (y = 0; y < h; y++) q(x, y, X, 0.34 * a * (1 - y / h * 0.6)); } } }
function skHail(a) { var i, j, x, y, u, X, h; { u = mx(P.s0, P.s1, 0.55); mass(CH1, rn(-6 - a * 90), 0, [mx(u, P.s2, 0.42), mx(u, P.s2, 0.3), mx(u, P.s2, 0.16), mx(u, ik, 0.12)], 1); } }
function skSnow(a) { var i, j, x, y, u, X, h; { u = mx(P.s2, WHITE, 0.35 * wd); streak(mod(90 + s.cx * 0.3, 220) - 90, 12, 78, u, 0.5 * a, 5); streak(mod(10 + s.cx * 0.3, 220) - 90, 25, 90, u, 0.45 * a, 4); } }
function skClear(a) { var i, j, x, y, u, X, h; { u = mx(P.s3, snow, 0.5); streak(mod(70 + s.cx * 0.5, 170) - 50, 22, 38, u, 0.55 * a, 2); streak(mod(20 + s.cx * 0.6, 170) - 50, 28, 46, u, 0.5 * a, 1); } }
function skPartly(a, c1, c2, c3) { var i, j, x, y, u, X, h; { X = s.cx * 0.35; u = [c1, c1, c2, c3]; mass(CP1, rn(mod(X + 84, 200) - 68 - a * 100), 17, u, 1); mass(CP2, rn(mod(X * 0.7 + 110, 170) - 40 + a * 120), 12, [c1, c2, c2, c3], 1); } }
function heavens() {
  var a, i, j, x, y, u, X, h, c1, c2, c3, c4, c5;
  a = wn * by([1, 0.7, 0.9, 0, 0.15, 0, 0, 0.9, 0, 0, 0.5, 0]); if (a > 0.03) skStars(a);
  if ((sunV * (1 - sm(w[10], 0, 0.5))) > 0.02 && s.sun < 54) { glo(SX, s.sun, 36, low, 0.66 * (sunV * (1 - sm(w[10], 0, 0.5)))); a = (wu * (1 - sm(w[10], 0, 0.5))) * by([1, 0.9, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0]); dsc(SX, rn(s.sun), 7.4, mx(low, [255, 150, 60], 0.35), Math.min(1, a * 1.6), 45); dsc(SX, rn(s.sun), 6, mx(low, [255, 246, 200], 0.45), Math.min(1, a * 1.6), 45); }
  /* a clear crescent, the same every night */
  if ((moonV * (1 - sm(w[10], 0, 0.5))) > 0.02 && s.moon > -8) { X = rn(s.moon); glo(MX, X, 22, P.s3, 0.5 * (moonV * (1 - sm(w[10], 0, 0.5)))); for (y = -6; y <= 6; y++) for (x = -6; x <= 6; x++) if (x * x + y * y < 41 && (x - 3.4) * (x - 3.4) + (y + 1.8) * (y + 1.8) > 27) q(MX + x, X + y, [252, 248, 228], Math.min(1, (moonV * (1 - sm(w[10], 0, 0.5))) * 1.7)); }
  a = s.wr && T3 === 0 && pg < 2 && s.bt > 14 && s.bt < 95 ? 1 : 0; s.bow = clamp(s.bow + (a ? dt / 6 : -dt / 10), 0, 1);
  if (s.bow > 0) { var RB = [[150, 110, 210], [90, 150, 230], [110, 200, 130], [250, 236, 120], [250, 180, 80], [240, 90, 80]]; for (y = 2; y < GY; y++) for (x = 30; x < 100; x++) { u = Math.sqrt((x - 80) * (x - 80) + (y - 60) * (y - 60)) - 45; if (u >= 0 && u < 6) q(x, y, RB[fl(u)], 0.6 * sm(s.bow, 0, 1)); } }
  c1 = mx(mx(snow, P.s3, 0.12), low, 0.4 * wu); c2 = mx(mx(snow, P.s1, 0.34), low, 0.25 * wu); c3 = mx(mx(snow, P.s1, 0.62), low, 0.2 * wu); c4 = mx(P.s1, P.s0, 0.35);
  a = w[0]; if (a > 0.02) skClear(a);
  a = sl(1); if (a < 0.99) skPartly(a, c1, c2, c3);
  /* gale: long combed sheets, thick at the head, torn to threads behind */
  a = w[2]; if (a > 0.02) skGale(a, c1, c2, c3);
  a = w[3]; if (a > 0.02) skDull(a);
  /* rain: one low ceiling with a ragged hem, light under it */
  a = sl(5); if (a < 0.99) hem(a, 0, 16, 3.4, 0.26, 3); a = sl(8); if (a < 0.99) hem(a, 1, 22, 2, 0.12, 6);
  a = w[6]; if (a > 0.02) skPour(a);
  a = sl(7); if (a < 0.99) skHail(a);
  a = w[9]; if (a > 0.02) skSnow(a);
  if (s.sfr.on) thunder();
  a = sl(11); if (a < 0.99) blackMass(a);
}
function hem(a, k, d, am, sl0, n) { var x, y, h, u = mx(P.s0, ik, 0.12), u2 = mx(P.s0, P.s1, 0.6), X = s.cx * 0.5, v; for (x = 0; x < W; x++) { v = (x + X) / 4.3; h = d + sl0 * (k ? 60 - x : x - 50) * 0.6 + am * (hs(fl(v) * 2.3 + k) - 0.5) * 2 + 2.5 * Math.sin((x + X) * 0.05) - a * (d + 20); for (y = 0; y < h; y++) q(x, y, y > h - 2 - n * hs(fl(v / 2) * 5) ? u2 : u, 0.9); } }
function thunder() {
  var hi = mx(mx(mx([255, 252, 232], [255, 206, 158], wu), [214, 176, 238], wn), P.s2, 0.04), dk = mx(mx([84, 116, 192], [126, 76, 150], wu), [66, 44, 128], wn), ft = mx(mx([70, 102, 174], [86, 56, 128], wu), [44, 28, 96], wn), md = mx(mx([176, 192, 222], [226, 136, 146], wu), [140, 100, 192], wn);
  STORMF.draw(s.sfr, fb, W, H, [wd, wu, wn], [P.s0, P.s2], [ft, mx(md, dk, 0.6), md, mx(hi, md, 0.5), hi], null);
}
function blackMass(a) {
  var x, y, b, up = a * 52, c1 = mx(P.s0, ik, 0.3), c2 = mx(P.s0, P.s1, 0.7), c3 = P.s2, gap = mx(P.s3, wd > 0.5 ? [250, 214, 120] : low, wd * 0.8 + wu * 0.4 + wn * 0.1), v, d, X = s.cx * 0.6;
  for (x = 16; x < 90; x++) { b = 27 + 5 * hs(fl(x / 6) * 3.1); for (y = fl(b); y < GY; y++) q(x, y, gap, (1 - a) * sm(x, 16, 24) * (y < b + 2 ? 0.5 : 1)); }
  for (x = 0; x < W; x++) { v = (x + X) / 4; b = 37 - 0.22 * Math.abs(x - 78) + 4 * sm(x, 48, 72) - 5 * sm(x, 18, 40) + (hs(fl(v) * 1.9) - 0.5) * 5 + (mod(v, 1) < 0.5 ? 1 : 0) - up; for (y = 0; y < b && y < GY; y++) { d = b - y; v = noise((x * 1 + y * 1.9 - X * 1.6) / 27, (y - x * 0.2) / 5.4 + 7); q(x, y, d < 2.4 ? c1 : v < 0.44 ? c1 : v < 0.64 ? c2 : c3); } }
}
function hills() {
  var x, y, a = by([0.2, 0.1, 0.12, 0.3, 0.9, 0.4, 0.6, 0.06, 0.42, 0.18, 0.1, 0.25]), c0, c1 = mx(P.h1, P.s3, a * 0.6), c2 = mx(P.h2, P.s3, a * 0.5), l1, l0, b; c0 = mx(P.h0, P.s3, a); l0 = mx(c0, low, 0.5 * sunV + 0.3 * moonV + 0.5 * s.fa); l1 = mx(c1, P.h0, 0.35);
  for (x = 32; x < 96; x++) { b = rn(R1[x]); for (y = b; y < 44; y++) q(x, y, y < b + 1 ? l0 : c0); b = rn(R2[x]); for (y = b; y < 44; y++) q(x, y, y < b + 1 ? l1 : c1); bar(x, 43, 1, 5, c2); }
}
var HU = new Float64Array(47 * 18), HNA = Int32Array.from(HZN), HLA = Int32Array.from(HZL);
function haze() {
  var i, n, m, y, k, u, d = fb, g = by(AIR[0]), g2 = by([0.12, 0.05, 0.08, 0.22, 0.72, 0.26, 0.36, 0.04, 0.26, 0.2, 0.1, 0.2]), a = mx(P.c1, P.c0, 0.45), b = mx(mx(P.c2, P.c1, 0.1), ik, 0.1 * wd * (1 - w[4])), c;
  for (y = 0; y < 47; y++) { u = bg[Math.min(45, y + 8)]; for (k = 0; k < 6; k++) { c = mx(mx(a, b, Math.min(1, k * 0.3)), u, lerp(g, g2, Math.min(1, k / 4))); i = (y * 6 + k) * 3; HU[i] = c[0]; HU[i + 1] = c[1]; HU[i + 2] = c[2]; } }
  for (i = 0; i < HNA.length; i++) { n = HNA[i]; m = HLA[i]; d[n] = HU[m]; d[n + 1] = HU[m + 1]; d[n + 2] = HU[m + 2]; }
}

/* ---- wind: it breathes, and every ten seconds or so a wave of it crosses the grove from the left ---- */
function gust(x) { var u = (x - s.gx) / (x > s.gx ? 14 : 34); return u * u > 6 ? 0 : s.ga * Math.exp(-u * u); }
function sway() {
  var i, z, W0 = s.W, g, tg, a, ld, G;
  for (i = 0; i < NC; i++) {
    z = CU[i]; G = gust(z[0]); g = 0.72 + 0.3 * Math.sin(t * (0.7 + 0.8 * Math.min(1, W0)) - z[0] * 0.045 - z[4] * 0.4) + 0.12 * Math.sin(t * (1.5 + 1.6 * Math.min(1, W0)) + PH[i]);
    ld = s.load * (s.rel[i] > 0 ? 0.12 : 1); s.ld[i] += clamp(ld - s.ld[i], -2.2 * dt, 0.13 * dt); if (s.rel[i] > 0) s.rel[i] -= dt;
    tg = z[5] * z[7] + z[8] * (W0 * g + G) + z[5] * z[9] * s.ld[i] * (1 - 0.4 * clamp(W0, 0, 1)) + 0.02 * Math.sin(t * 0.8 + PH[i]);
    a = (tg - s.b[i]) * (z[4] === 2 ? 26 : 15) - s.bv[i] * 1.5; s.bv[i] += a * dt; s.b[i] += s.bv[i] * dt;
  }
}
/* a bowed stem lets go of its snow and springs up */
function fling() {
  var i, k, p, z; s.shw -= dt; if (s.load > 0.85 && s.shw <= 0) { i = ARC[s.shn % 5]; s.shn++; if (s.ld[i] > 0.7) { s.rel[i] = 3.4; s.shw = 6.5; p = s.pts[i]; if (p) for (k = 3; k < s.pn[i]; k += 3) for (z = 0; z < 5; z++) s.fx.push([p[k] + hs(k + s.shn) * 3, p[k + 1], (hs(k * 3 + z) - 0.5) * 16 + CU[i][5] * -5, -10 - 22 * hs(k * 7 + z + s.shn), 1 + (k + z) % 2]); } else s.shw = 1; }
  for (i = s.fx.length - 1; i >= 0; i--) { p = s.fx[i]; p[3] += 60 * dt; p[0] += p[2] * dt; p[1] += p[3] * dt; if (p[1] > 48 + (i % 6) * 2.4) s.fx.splice(i, 1); }
}
/* the leaves a gust shakes loose: they flutter down, lie a while, or ride off on the stream */
function litter() {
  var i, p, y, k, G; s.gx += dt * (34 + 34 * Math.min(1.2, s.W)); if (s.gx > 250) { s.gx = -40; s.gn++; }
  if (s.sn < 0.4 && s.gx > -10 && s.gx < 135 && s.ga > 0.1) { s.gs += dt * 26 * Math.min(1, s.ga * 3); while (s.gs > 1) { s.gs -= 1; k = ++s.gk; if (s.lf.length < 64) s.lf.push([s.gx - 24 + 34 * hs(k * 1.3), -3 - 5 * hs(k * 2.1), 1e-9, 11 + 7 * hs(k * 3.7), hs(k * 4.9) * 6, k % 5, 48 + 15 * hs(k * 6.3), -1e-9]); } }
  for (i = s.lf.length - 1; i >= 0; i--) { p = s.lf[i];
    if (p[7] <= 0) { G = s.W * 40 + 50 * gust(p[0]); p[2] += (G - p[2]) * dt * 2; p[0] += (p[2] + 9 * Math.cos(p[4] + p[1] * 0.17)) * dt; p[1] += p[3] * (1 + 0.5 * Math.sin(p[4] * 2 + p[1] * 0.34)) * dt; if (p[1] >= p[6]) p[7] = 1e-6 + dt; if (p[0] > 134) s.lf.splice(i, 1); }
    else { p[7] += dt; k = clamp(fl(p[0]), 0, 127); y = clamp(fl(p[1]), 0, 63); if (SMK[y * W + k] > 0 && SMK[y * W + k] < 1.2) { p[0] -= dt * (6 + 5 * s.wet); p[1] = along(SYC, p[0]); if (p[0] < -3) s.lf.splice(i, 1); } else if (p[7] > 7 + p[4]) s.lf.splice(i, 1); }
  }
}
function litterDraw(up) { var i, p, x, y, c, k, A = [mx(P.l0, P.t0, 0.5), mx(P.l0, WHITE, 0.25 * wd), P.l1, mx(P.t0, P.l0, 0.2), P.l0]; for (i = 0; i < s.lf.length; i++) { p = s.lf[i]; if ((p[7] <= 0) !== up) continue; x = rn(p[0]); y = rn(p[1]); c = A[p[5]]; if (!up) { k = y * W + x; if (x >= 0 && x < W && y < H && PM[k] && SMK[k] > 0 && SMK[k] < 1.2) continue; k = 7 + p[4] - p[7]; bar(x, y, k > 1 ? 2 : 1, 1, c); continue; } k = Math.sin(p[4] * 2 + p[1] * 0.34); q(x, y, c); q(x + 1, y + (k > 0.5 ? 1 : k < -0.5 ? -1 : 0), c); if (k <= 0.5 && k >= -0.5) q(x + 2, y, c); } }

/* ---- the stems, drawn from the foot up: round, lit from the gap ---- */
function side(K, X, Y, h, w1, f, sd, shine) { var j, tw, c, u; for (j = 0; j < w1; j++) { u = sd < 0 ? j : w1 - 1 - j; if (w1 > 5) { u = (u + 0.5) / w1; tw = u < 0.1 ? 1 : u < 0.36 ? 0 : u < 0.66 ? 1 : u < 0.9 ? 2 : 5; } else tw = u === 0 ? 0 : u === w1 - 1 && w1 > 2 ? 2 : 1; c = f === 3 ? (tw === 2 || tw === 5 ? K[1] : K[3]) : f === 2 ? (tw === 0 ? K[1] : tw === 5 ? K[5] : K[2]) : K[tw]; if (shine && f === 0 && w1 > 2 && j === (sd < 0 ? fl(w1 * 0.2) : w1 - 1 - fl(w1 * 0.2))) c = K[4]; q(X - h + j, Y, c); } }
function knot(K, X, Y, h, w1, kk, f, sd, ca, sa, i, k, d, sn, shine) {
  var j, c, v;
  if (Math.abs(ca) > 0.62) side(K, X, Y, h, w1, f, sd, shine);
  else for (j = 0; j < w1; j++) { c = f === 3 ? K[3] : f === 2 ? K[2] : K[j === 0 ? 0 : j === w1 - 1 && w1 > 2 ? 2 : 1]; q(X, Y - h + j, c); }
  if (sn > 0.1 && d) { v = hs(k * 1.3 + i * 7.1) * 0.4 - 0.1; if (sn < 0.2 + v) return; if (Math.abs(sa) > 0.42) { q(X, Y - h - 1, snow); if (sn > 0.45 + v) { q(X, Y - h, snow); if (sn > 0.65 + v && hs(fl(k / 3) + i) < 0.7) q(X, Y - h - 2, snow); } } else if (kk === 0) bar(X - h, Y - 1, w1, 1, snow); }
}
function culm(i, K) {
  var z = CU[i], b = s.b[i], L = z[3], x = z[0], y = z[1], wi = z[2], nd = z[6], k, u, a, sa, ca, X, Y, h, w1, n0 = fl(PH[i] * 3) % nd, sd = x < SX ? 1 : -1, sn = Math.max(s.sn, s.ice * 0.55) * clamp(s.ld[i] * 1.2, 0, 1), d = z[4], pt = d ? s.pts[i] || (s.pts[i] = new Float64Array(240)) : null, np = 0, wt = d ? s.wet : 0, kk, f, d1 = L - mod(t * 13 + PH[i] * 20, L * 1.3), d2 = L - mod(t * 8 + PH[i] * 31, L * 1.5);
  if (d === 1 || d === 2 && y < H) { X = rn(x); bar(X - fl(wi / 2) - 1, y, wi + 2, 1, K[2]); if (d === 2) { bar(X - fl(wi / 2) - 2, y + 1, wi + 4, 1, K[5]); bar(X - fl(wi / 2) - 3, y + 2, 3, 1, K[5]); bar(X + fl(wi / 2) + 1, y + 2, 3, 1, K[5]); } }
  for (k = 0; k <= L; k++) {
    u = k / L; a = b * (0.07 + 0.93 * Math.pow(u, 1.7)); sa = Math.sin(a); ca = Math.cos(a); x += sa; y -= ca; if (y < -14 && a < 1) break; if (y > 64) continue; w1 = Math.max(d ? 2 : wi, rn(wi * (1 - (d === 2 ? 0.14 : 0.5) * u * u))); kk = (k + n0) % nd; X = rn(x); Y = rn(y);
    if (kk === 1 && d) w1 += d; h = fl(w1 / 2); f = kk === 0 ? 3 : kk === nd - 1 ? 2 : 0;
    knot(K, X, Y, h, w1, kk, f, sd, ca, sa, i, k, d, sn, wt > 0.2 && kk > 2 && kk < nd - 2 ? 1 : 0);
    /* a drop slides down the skin, waits at no joint, draws its wet line behind it */
    if (wt > 0.5 && d === 2) { if (k >= d1 && k < d1 + 3) { q(X + (wi > 6 ? -1 : 0), Y, snow); if (wi > 6 && k < d1 + 1) q(X, Y, snow); } else if (k > d1 && k < d1 + 11 && wi > 6) q(X - 1, Y, K[4], 0.8); if (wi > 6 && k >= d2 && k < d2 + 2) bar(X + 2, Y, 2, 1, snow); }
    if (d && kk === 0 && u > (wi > 9 ? 0.62 : d === 2 ? 0.55 : 0.36)) { pt[np++] = x; pt[np++] = y; pt[np++] = a; }
  }
  s.pn[i] = np;
}
function leaf(x, y, a, L, c, fat) { var dx = Math.sin(a), dy = Math.cos(a), k, X, Y, v = Math.abs(dy) > Math.abs(dx); for (k = 0; k < L; k++) { X = rn(x + dx * k); Y = rn(y + dy * k); q(X, Y, c); if (fat && k > 0 && k < L * 0.62) { if (v) q(X + 1, Y, c); else q(X, Y + 1, c); } } }
function spray(x, y, sd, seed, L, K, W0, ld) {
  var n = 3 + (seed % 2), j, a, l, u = hs(seed * 2.3) * 0.3, X = x + sd * 3, Y = y + 1 - (ld > 0.1 + u ? 0 : 1), g = 0.16 * Math.sin(t * (1.3 + 2.2 * W0) + seed * 1.3) * (0.5 + W0); q(x + sd, y, K[2]); q(x + sd * 2, rn(Y), K[2]);
  for (j = 0; j < n; j++) { a = sd * (1.42 - j * 0.62 - hs(seed + j) * 0.2) * (1 - 0.5 * ld); a = a + clamp(W0 * 1.25, 0, 1.4) * (1.55 - a) * 0.85 + g; l = L - (j % 2) * 1.4 - hs(seed * 3 + j) * 1.2; leaf(X, Y, a, l, K[(j + seed) % 3 === 0 ? 0 : j % 2 ? 2 : 1], 1); if (ld > 0.35 + u && s.sn > 0.2 + u * 2 || s.ice > 0.1 + u * 2.6 && j === 0) { leaf(X, Y - 1, a, l * 0.7, snow, 0); } }
  if ((r[5] > 0.05 || r[6] > 0.05 || r[8] > 0.05) && W0 < 0.62) { l = mod(t * (0.7 + 0.4 * hs(seed)) + hs(seed * 5), 1); q(X + sd * 2, Y + L - 1 + (l < 0.4 ? 0 : (l - 0.4) * (l - 0.4) * 60), mx(snow, P.s2, 0.2), Math.max(r[5], r[6], r[8]) * clamp((0.62 - W0) * 5, 0, 1)); }
}
function calm(K1) { var g = mx(P.c1, bg[12], 0.3); return [mx(K1[0], g, 0.45), mx(K1[1], g, 0.36), mx(K1[2], g, 0.42)]; }
function leaves(i0, i1, K1, L) { var i, k, p, z, e, K, KP = calm(K1), W1, off; for (i = i0; i < i1; i++) { p = s.pts[i]; if (!p) continue; z = CU[i]; for (k = 0; k < s.pn[i]; k += 3) { e = fl(k / 3); if (p[k + 1] > 44 || p[k + 1] < -8) continue; K = p[k + 1] < 18 && p[k] < 62 || p[k + 1] < 9 && p[k] > 96 ? KP : K1; W1 = s.W + gust(p[k]); off = z[2] > 6 ? fl(z[2] * 0.4) * (e % 2 ? 1 : -1) : 0; spray(p[k] + off, p[k + 1], e % 2 ? 1 : -1, i * 7 + e, L, K, W1, s.ld[i]); if (e > 2) spray(p[k] + 1 - off, p[k + 1] + 1, e % 2 ? -1 : 1, i * 11 + e, L - 1, K, W1, s.ld[i]); } } }
function stemInks(az, bk) { var g = bk ? mx(bg[24], mx(P.c1, P.c2, 0.35), 0.62 * (1 - w[4])) : bg[24], hi = mx(P.c0, low, 0.45 * sunV), dk, K; if (moonV > 0.02) hi = mx(hi, snow, 0.32 * moonV); if (s.fa > 0.02) hi = mx(hi, [255, 246, 206], 0.6 * s.fa); if (bk) hi = mx(hi, P.c1, 0.3); dk = mx(P.c2, ik, 0.12 + 0.1 * (1 - wd)); K = [mx(hi, g, az), mx(P.c1, g, az), mx(P.c2, g, az), mx(bk ? mx(P.cn, P.c1, 0.55) : P.cn, g, az * 0.8), mx(mx(P.c0, snow, 0.5), g, az), mx(dk, g, az)]; return K; }
function leafInks(az) { var g = bg[20]; return [mx(mx(P.l0, low, 0.3 * sunV + 0.4 * s.fa), g, az), mx(P.l1, g, az), mx(P.l2, g, az)]; }
/* the vault of leaves above, out of which everything hangs */
var CAN = [[84, -3, 1, 6], [90, -1, -1, 7], [96, -2, 1, 7], [101, -1, -1, 6], [108, -2, 1, 7], [114, -1, -1, 6], [120, -2, 1, 7], [2, -2, 1, 6], [11, -1, -1, 7], [19, -2, 1, 6], [28, -1, -1, 7], [36, -2, 1, 7], [42, -3, -1, 6]];
function canopy(K1) { var i, z, g, K, KP = calm(K1), W1; for (i = 0; i < CAN.length; i++) { z = CAN[i]; K = z[0] < 62 || z[0] > 97 ? KP : K1; W1 = s.W + gust(z[0]); g = Math.min(12, W1 * (6 + 3 * Math.sin(t * (1 + Math.min(1, s.W)) - z[0] * 0.05))); spray(z[0] + g, z[1], z[2], 60 + i * 3, z[3], K, W1, s.load * 0.6); spray(z[0] + 3 + g, z[1] - 1, -z[2], 61 + i * 5, z[3] - 1, K, W1, s.load * 0.6); } }

/* ---- light: beams fan out from above the gap and swing as the crowns move; each ends in a pool on the ground ---- */
var BE = [[17, 7, 0.95], [32, 4, 1], [50, 5, 0.8], [92, 5, 1], [106, 8, 0.95], [125, 5, 0.8]];
function beamX(i) { return BE[i][0] + 6 * Math.sin(t * 0.17 + i * 2.1) + 3 * Math.sin(t * 0.41 + i) + 16 * clamp(s.b[31], -0.2, 1) * 0.5; }
function beamA(i) { return BE[i][2] * (0.66 + 0.34 * Math.sin(t * 0.37 + i * 2.4)); }
function ray(y, x, x1, e0, r0, g0, b0) { var n, d = fb, e; if (x < 0) x = 0; if (x1 > W) x1 = W; for (; x < x1; x++) { n = (y * W + x) * 3; e = y > 43 ? e0 : e0 * OPEN[x]; d[n] += (r0 - d[n]) * e; d[n + 1] += (g0 - d[n + 1]) * e; d[n + 2] += (b0 - d[n + 2]) * e; } }
var OPEN = []; for (x9 = 0; x9 < W; x9++) OPEN.push(1 - 0.88 * sm(x9, 34, 48) * (1 - sm(x9, 78, 92)));
function beamPow() { return wd * by([0.95, 0.85, 0.7, 0, 0.1, 0, 0, 0.5, 0, 0.42, 0.2, 0]) * (1 - 0.6 * w[1] * (0.5 + 0.5 * Math.sin(t * 0.35))) + moonV * 0.6; }
function shafts(a, c) {
  var i, y, X, X1, wi, e, f, v; if (a < 0.01) return;
  for (i = 0; i < 6; i++) { X1 = beamX(i); f = a * beamA(i); for (y = 0; y < 57; y++) { v = y / 58; wi = BE[i][1] * (0.55 + 0.45 * v) * 0.62; e = f * (1 - y / 130); X = lerp(BE[i][0] - 34, X1, v); ray(y, rn(X - wi), rn(X + wi), Math.min(0.66, e * 0.7), c[0], c[1], c[2]); ray(y, rn(X - wi * 0.45), rn(X + wi * 0.5), Math.min(0.62, e * 0.72), c[0], c[1], c[2]); } }
}
/* light patches on moss and stone, their edges broken by leaves */
function pools(a, c) { var i, j, x, y, X, Y, rx, u, h; if (a < 0.01) return; for (i = 0; i < 9; i++) { if (i < 6) { X = beamX(i); Y = 56 + (i % 3) * 2 - 1; rx = BE[i][1] * 1.35; u = beamA(i); } else { X = [60, 78, 98][i - 6] + 8 * Math.sin(t * 0.21 + i * 2); Y = [50, 60, 60][i - 6]; rx = [5, 8, 7][i - 6]; u = 0.7 + 0.3 * Math.sin(t * 0.5 + i); } for (j = -3; j <= 3; j++) { y = Y + j; if (y < 47 || y > 63) continue; h = rx * Math.sqrt(1 - j * j / 11) + 2.4 * (hs(j * 3.1 + i) - 0.5); X += 0.5; for (x = Math.max(0, rn(X - h)); x < Math.min(W, X + h); x++) if (NZ[(y - 20) * W + x] > 0.3) q(x, y, c, a * u * (Math.abs(x - X) < h * 0.6 && j > -2 && j < 2 ? 1 : 0.55)); } } }

/* ---- moss, stones, water ---- */
var CT = new Float64Array(27), GPX = null;
function ink3(o, c) { CT[o] = c[0]; CT[o + 1] = c[1]; CT[o + 2] = c[2]; }
function paint(sn, ice, wet, fa) {
  var i, n, z, a, f, x, y, l, T = CT, A = NZ, F = FAN, G, d = fb;
  if (!GPX) { l = []; for (y = 44; y < H; y++) for (x = 0; x < W; x++) if (y >= EDGE[x]) l.push(y * W + x); GPX = Int32Array.from(l); }
  G = GPX;
  for (i = 0; i < G.length; i++) {
    n = G[i]; a = A[n]; z = GC[n] * 3 - 3;
    if (sn > 0.01 && a < sn * 1.12) z = a > sn * 0.86 ? 9 : 12; else if (ice > 0.01 && a < ice * 0.62) z = a < 0.3 * ice ? 15 : 18; else if (wet > 0.01 && a < wet) z = 21;
    f = fa * F[n]; if (f <= 0.01) f = 0; n *= 3;
    d[n] = T[z] + (T[24] - T[z]) * f; d[n + 1] = T[z + 1] + (T[25] - T[z + 1]) * f; d[n + 2] = T[z + 2] + (T[26] - T[z + 2]) * f;
  }
}
function ground() {
  var K0 = mx(P.g0, low, 0.4 * sunV), sh = mx(mx(P.g2, ik, 0.22), P.ss, 0.6 * s.sn), Sg = mx(snow, P.ss, 0.4), fa = sunV * 0.62 + wd * by([0.5, 0.42, 0.45, 0.12, 0, 0, 0, 0.4, 0, 0.45, 0.4, 0]) + moonV * 0.5, y, b;
  if (moonV > 0.02) K0 = mx(K0, snow, 0.12 * moonV); if (s.fa > 0.02) K0 = mx(K0, low, 0.3 * s.fa);
  ink3(0, K0); ink3(3, P.g1); ink3(6, P.g2); ink3(9, Sg); ink3(12, snow); ink3(15, P.ss); ink3(18, mx(P.ss, P.g1, 0.25)); ink3(21, mx(P.g1, P.s1, 0.42)); ink3(24, sh);
  paint(s.sn, s.ice, s.wet * 0.42, fa);
  if (sunV > 0.03) for (y = GY; y < 62; y++) { b = 6 + (y - GY) * 1.1; bar(SX - b / 2 + 0.8 * Math.sin(y * 1.7), y, b, 1, low, 0.36 * sunV * (1 - (y - GY) / 24)); }
  stream(); path(); if (s.wet > 0.6 || s.ice > 0.05) puddles();
  if (s.pile > 0.02) for (y = 0; y < 110; y++) if (hs(y * 2.7) < s.pile) { b = hs(y * 7.1) * 128; bar(b, 47 + fl(hs(y * 3.9) * 16), 1 + (y % 3 ? 1 : 0), y % 5 ? 1 : 2, snow); }
}
/* the stream comes from the right, round the spout, under the slabs and out at the lower left */
function stream() {
  var i, m, n, lv = 1 + 0.35 * s.wet + 1.1 * s.fl, c = mx(mx(P.s0, P.s1, 0.3), P.c2, 0.2 - 0.14 * s.fl), c2 = mx(c, P.g2, 0.45), hi = mx(P.s3, snow, 0.55), sp = 9 + 6 * s.wet + 14 * s.fl, rim = mx(P.g2, ik, 0.18), fz = Math.max(s.sn, 0.6 * s.ice), u;
  if (sunV > 0.05) hi = mx(hi, low, 0.6 * sunV);
  if (s.fl > 0.01) { u = mx(mx(P.s2, P.g1, 0.12), [150, 200, 230], 0.3 * (1 - 0.6 * wn)); c = mx(c, u, 0.75 * s.fl); c2 = mx(c2, mx(u, P.g2, 0.4), s.fl); }
  for (i = 0; i < STM.length; i++) { m = STM[i]; u = m[2]; if (u > lv + 0.45) continue; if (u > lv) { if (s.sn < 0.5 && m[3] < 0) q(m[0], m[1], rim, 0.7); continue; }
    if (fz > 0.1 && u > 1.12 - 0.62 * fz) { q(m[0], m[1], u > 1.3 - 0.62 * fz ? snow : P.ss); continue; }
    n = mod(m[0] + t * sp * (m[3] % 2 ? 0.8 : 1) + (m[3] + 9) * 11 + 7 * Math.sin(m[0] * 0.13), 27); q(m[0], m[1], n < 5 + (u < 1.2 ? 2 : -2) * s.fl && (u < 0.7 || s.fl > 0.3) ? hi : n > 12 && n < 20 ? c2 : c); }
}
function path() {
  var i, m, a, c, st = mx(P.st, low, 0.35 * sunV), k1 = mx(st, P.sd, 0.3), top = mx(st, WHITE, 0.35 * wd), jo = mx(P.sd, P.g2, 0.6), wa = mx(st, P.s2, 0.35 * s.wet), wb = mx(st, snow, 0.7 * s.wet), f = s.fl, cw = mx(mx(P.s2, P.g1, 0.12), [150, 200, 230], 0.3 * (1 - 0.6 * wn)), hi = mx(P.s3, snow, 0.8), dk = mx(cw, P.g2, 0.45), ph;
  if (moonV > 0.02) { top = mx(top, snow, 0.5 * moonV); wb = mx(wb, snow, 0.4 * moonV); }
  for (i = 0; i < PTH.length; i++) { m = PTH[i]; a = NZ[(m[1] - 12) * W + m[0]];
    /* in a downpour the whole way runs: tongues of water slide toward the viewer */
    if (f > 0.02 && a < f * 1.25 - 0.12) { ph = mod(m[4] - t * 11 + hs(m[3] * 3.3) * 13, 9); q(m[0], m[1], ph < 1.7 ? hi : ph > 6.6 ? dk : cw); continue; }
    c = m[2] === 4 ? jo : m[2] === 2 ? P.sd : m[2] === 3 ? top : m[2] === 5 ? (s.wet > 0.2 ? wb : k1) : a < 0.36 && s.wet > 0.2 ? wb : wa; if (s.sn > 0.05 && m[2] !== 2 && a < s.sn * 1.3) c = m[2] === 4 ? P.ss : snow; else if (s.ice > 0.05 && m[2] !== 2 && a < s.ice * 0.42) c = P.ss; q(m[0], m[1], c); }
}
var PUD = [[68, 60, 8], [31, 60.5, 8], [106, 61, 7], [79, 62, 6]];
function puddles() {
  var i, z, y, b, u, x, c = mx(mx(P.s2, P.g1, 0.32 - 0.2 * s.fl), ik, 0.06), hi = mx(P.s3, snow, 0.5), a = Math.max(s.wet > 0.6 ? (s.wet - 0.6) * 2.5 : 0, s.ice) * (1 - s.fl), F = Math.max(r[5], r[6], r[11]);
  for (i = 0; i < 4; i++) { z = PUD[i]; if (a > 0.05) for (y = -1; y <= 1; y++) { b = z[2] * a * (y ? 0.72 : 1); bar(z[0] - b + y, z[1] + y, b * 2, 1, s.ice > 0.4 && y < 0 ? snow : c); }
    if (s.ice > 0.4) { bar(z[0] - z[2] * a, z[1], 2, 1, snow); bar(z[0] + z[2] * a - 2, z[1], 2, 1, snow); }
    if (F > 0.2) for (b = 0; b < 2; b++) { u = mod(t * 0.9 + i * 0.37 + b * 0.5, 1); x = z[0] + (hs(fl(t * 0.9 + i * 0.37 + b * 0.5) * 3.1 + i + b) - 0.5) * z[2]; q(x - 1 - u * 2, z[1], hi, 1 - u); q(x + 1 + u * 2, z[1], hi, 1 - u); bar(x - u, z[1] - 1, 1 + u * 2, 1, hi, 0.8 * (1 - u)); } }
}
/* mossy boulders, young shoots, dwarf bamboo at the foot of the giants */
function rock(x, y, w1, h, sd) { var j, i, l, rr, c, st = mx(P.st, low, 0.35 * sunV); for (j = 0; j < h; j++) { l = rn(w1 * [0.24, 0.1, 0, 0, 0.04][Math.min(4, fl(j * 5 / h))]); rr = w1 - rn(w1 * [0.36, 0.14, 0.04, 0, 0][Math.min(4, fl(j * 5 / h))]); for (i = l; i < rr; i++) { c = j === 0 || j === 1 && i % 5 < 3 ? (s.sn > 0.3 ? snow : i % 4 === 3 ? st : P.g0) : (sd > 0 ? i > w1 * 0.62 : i < w1 * 0.4) && j < h - 1 ? st : j > h - 2 || (sd > 0 ? i < w1 * 0.25 : i > w1 * 0.75) ? mx(P.sd, ik, 0.15) : mx(st, P.sd, 0.6); q(x + i, y + j, c); } } }
function floorBits() {
  rock(36, 50, 7, 4, 1); rock(86, 48, 8, 4, -1); rock(107, 54, 8, 5, -1); rock(48, 60, 6, 3, 1); if (s.wet > 0.7 && s.sn < 0.2) { q(87, 48, snow); q(109, 54, snow); }
}
function dwarf(x, y, n, sd, L, K) { var j, a, b = Math.min(1, s.W + gust(x)); for (j = 0; j < n; j++) { a = lerp(-2.5, 2.3, n > 1 ? j / (n - 1) : 0) + 0.3 * hs(x + j) + 0.12 * Math.sin(t * (1.1 + b * 2) + j); a = (a < 0 ? -1 : 1) * (Math.PI - Math.abs(a) * 0.72) * 1; a = a * 0.95; a += (a < 0 ? 0.5 : -0.2) * b; leaf(x + j * 1.5 * sd, y - (j % 2), a, L - (j % 3), K[j % 3], 1); if (s.sn > 0.5 && j % 2) leaf(x + j * 1.5 * sd, y - 1 - (j % 2), a, L * 0.6, snow, 0); } }

/* a pipe fills a pivoted length of bamboo until it tips, empties into the stream and falls back on its stone with a knock */
function tipper() {
  var ox = 28, oy = 2, fz = Math.max(s.sn, 0.8 * s.ice), sp = by([0.13, 0.15, 0.16, 0.14, 0.13, 0.24, 0.5, 0.18, 0.1, 0.05, 0.13, 0.42]), u, an, x, y, i, c = mx(P.s3, WHITE, 0.45), st = mx(P.st, low, 0.35 * sunV), o = r[6] + 0.7 * r[11], wa = mx(P.s2, P.h0, 0.25), T0 = mx(P.t0, P.cn, 0.35), T1 = mx(P.t1, P.c1, 0.15), T2 = mx(P.t2, P.c2, 0.3), ts;
  if (s.sn > 0.7) sp = 0; s.tp += dt * sp; if (s.tp >= 1) s.tp -= 1; u = s.tp; ts = (1 - u) / Math.max(sp, 0.05);
  an = ts > 1.7 ? 0.5 - 0.1 * u : ts > 1.3 ? lerp(-0.62, 0.4, (ts - 1.3) / 0.4) : ts > 0.45 ? -0.62 : ts > 0.2 ? lerp(0.62, -0.62, (ts - 0.2) / 0.25) : 0.5 + 0.12 * Math.sin(ts * 15);
  set(74 + ox);
  cutOn(); bar(84 + ox, 36 + oy, 2, 17, T1); bar(85 + ox, 36 + oy, 1, 17, T2); bar(72 + ox, 38 + oy, 14, 1, T0); bar(72 + ox, 39 + oy, 14, 1, T1); bar(77 + ox, 38 + oy, 1, 2, T2); bar(82 + ox, 38 + oy, 1, 2, T2); done(0.6, 80 + ox); if (s.sn > 0.3) bar(72 + ox, 37 + oy, 14, 1, snow);
  if (fz < 0.7) { for (y = 40; y < (an > 0 ? 44 : 52); y++) q(72 + ox, y + oy, mod(y - t * 16, 4) < 3 ? c : wa); if (o > 0.2) for (y = 40; y < 51; y++) q(71 + ox, y + oy, c, 0.8); } else { bar(72 + ox, 40 + oy, 1, 3, mx(snow, P.s1, 0.2)); q(73 + ox, 40 + oy, snow); }
  bar(81 + ox, 51 + oy, 5, 2, P.sd); bar(81 + ox, 51 + oy, 3, 1, st); bar(79 + ox, 47 + oy, 1, 6, T2);
  cutOn(); for (i = -8; i <= 5; i++) { x = 79 + ox + i; y = rn(46 + oy + i * an * 0.86); q(x, y - 1, i === -1 || i === 4 ? T2 : T0); q(x, y, i === -8 ? T2 : i === -1 ? T2 : T0); q(x, y + 1, T1); } done(0.7, 79 + ox); if (s.sn > 0.4) for (i = -8; i <= 5; i++) q(79 + ox + i, rn(46 + oy + i * an * 0.86) - 2, snow);
  bar(78 + ox, 46 + oy, 3, 1, P.b1);
  if (ts < 1.4 && ts > 0.45 && sp > 0.02) { x = 70 + ox; bar(x - 2, 52, 6, 1, WHITE, 0.9); bar(x, 51, 2, 1, WHITE); q(x - 2 - (1.4 - ts) * 3, 51 - (ts > 0.9 ? 1 : 0), c); q(x + 4 + (1.4 - ts) * 2, 51, c); }
  if ((ts > 0.45 || ts < 0.45) && ts < 1.4 || u / Math.max(sp, 0.05) < 1.6) { x = ts < 1.4 ? 1.4 - ts : 1.4 + u / Math.max(sp, 0.05); y = 1 - x / 3; if (y > 0) { bar(98 - x * 5, 53, 2, 1, c, y); bar(98 + x * 2.4, 53, 2, 1, c, y); } }
}

/* ---- the gate and the stone lanterns ---- */
function gate() {
  var g = s.lamp * (wn + 0.8 * wu + 0.4 * wd), li = [255, 186, 96], x, y, i, m, a = by([0.06, 0.02, 0.02, 0.1, 0.52, 0.14, 0.26, 0, 0.14, 0.08, 0, 0.1]) + w[4] * 0.16 * Math.sin(t * 0.4), sk = bg[34], w0 = mx(mx(mx(P.b0, low, 0.3 * sunV), li, 0.25 * g), sk, a), w1 = mx(mx(P.b1, li, 0.2 * g), sk, a), wt = 0.22 * s.wet, K = [mx(mx(mx(P.t0, P.s1, wt), low, 0.25 * sunV), sk, a), mx(mx(P.t1, P.s0, wt), sk, a), mx(mx(P.t2, P.s0, wt * 0.6), sk, a), mx(P.c1, sk, a)], fc = mx(mx(P.c0, P.t0, 0.4), sk, a), fd = mx(P.c2, sk, a), sn = mx(snow, sk, a * 0.4), sw;
  /* the fence of split bamboo that runs off into the grove on both sides */
  for (x = 66; x < 104; x++) { if (x > 78 && x < 90) continue; q(x, 40, x % 3 ? fd : fc); q(x, 41, fc); q(x, 44, fc); if (x % 3 === 0) bar(x, 40, 1, 6, fd); if (s.sn > 0.3 + 0.4 * hs(x)) q(x, 39, sn); }
  if (g > 0.02) for (y = 35; y < 46; y++) for (x = 80; x < 89; x++) q(x, y, li, 0.3 * g);
  bar(78, 34, 2, 12, w0); bar(79, 34, 1, 12, w1); bar(89, 34, 2, 12, w0); bar(90, 34, 1, 12, w1); bar(76, 36, 17, 1, w1); bar(77, 46, 4, 1, mx(P.sd, sk, a)); bar(88, 46, 4, 1, mx(P.sd, sk, a));
  for (i = 0; i < HR.length; i++) { m = HR[i]; x = NZ[(m[1] + 8) * W + m[0] - 40] * 0.7 + (m[1] - 25) * 0.02; q(m[0], m[1], m[1] < 34 && x < s.sn * 1.1 ? (m[1] > 31 ? mx(sn, P.ss, 0.5) : sn) : m[1] < 34 && x < 0.4 * s.ice ? P.ss : m[3] && sunV > 0.05 ? mx(K[0], low, 0.7 * sunV) : m[3] && moonV > 0.05 ? mx(K[0], snow, 0.45 * moonV) : K[m[2]]); }
  bar(78, 24, 12, 1, s.sn > 0.5 ? sn : mx(P.c2, sk, a)); for (x = 80; x < 90; x += 4) q(x, 23, s.sn > 0.5 ? sn : w1);
  if (s.pile > 0.02) for (i = 0; i < 20; i++) if (hs(i * 3.3) < s.pile) { y = 26 + fl(hs(i * 9) * 7); q(84 + (hs(i * 5) - 0.5) * (12 + (y - 26) * 1.4), y, snow); }
  if (s.ice > 0.05 || s.sn > 0.5) for (x = 73; x < 96; x += 3) bar(x, 35, 1, 1 + fl(2.4 * hs(x) * Math.max(s.ice, s.sn * 0.7)), mx(snow, P.s2, 0.2));
  x = Math.max(r[6], 0.5 * r[11], 0.35 * r[5]); if (x > 0.05) for (i = 72; i < 97; i += 3) if (hs(i) < x * 1.2) for (y = 35; y < 46; y++) if (mod(y - fl(t * 24) + i * 5, 9) > 4) q(i, y, mx(P.s3, snow, 0.6), 0.75);
  /* a paper lantern hangs in the gate and swings with the wind */
  sw = (s.W * 1.4 + 2 * gust(84) + Math.sin(t * (1.1 + 1.6 * Math.min(1, s.W))) * (0.25 + Math.min(1, s.W))); x = 84 + rn(clamp(sw, -2, 2)); q(84, 37, w1); m = mx(mx(mx(P.st, [255, 120, 80], 0.5), sk, a * 0.6), LAMP, s.lamp); bar(x - 1, 38, 3, 3, m); q(x + 1, 39, mx(m, [240, 130, 60], 0.5)); q(x, 41, w1);
  if (s.lamp > 0.02) { x = s.lamp * (1 - wd * 0.55) * (1 + 0.05 * Math.sin(t * 4)); GL.push([84, 40, 17, FIRE, (0.5 + 0.2 * wn) * x]); GL.push([80, 48, 12, FIRE, 0.3 * x]); }
}
/* rows of a lantern from the top: half width, tone */
var LS = [[[0, 1], [1, 0], [3, 0], [4, 0], [4, 2], [2, 3], [2, 4], [2, 4], [2, 3], [3, 0], [2, 2], [1, 1], [1, 1], [1, 1], [1, 1], [2, 0], [3, 1], [3, 2]], [[0, 1], [1, 0], [3, 0], [2, 4], [2, 4], [1, 2], [0, 1], [0, 1], [1, 1], [1, 2]], [[0, 0], [1, 0], [1, 4], [0, 1], [0, 1], [1, 2]]];
function lantern(n) {
  var z = LAN[n], S = LS[n], i, x, y = z[1] - S.length + 1, m, c, st = mx(P.st, low, 0.4 * sunV), sk = bg[36], a = by([0, 0, 0, 0.05, 0.4, 0.05, 0.1, 0, 0.05, 0, 0, 0.05]) * n * 0.6, K = [mx(st, WHITE, 0.2 * wd), mx(st, P.sd, 0.35), mx(P.sd, ik, 0.08), mx(st, P.sd, 0.6)], fl0 = s.lamp * (1 + (0.05 + 0.12 * w[11]) * Math.sin(t * 6 + n * 2) * 0.6), mo = mx(P.g0, st, 0.25); set(z[0]);
  cutOn(); for (i = 0; i < S.length; i++) { m = S[i]; for (x = -m[0]; x <= m[0]; x++) { c = m[1] === 4 ? (Math.abs(x) < m[0] ? mx(mx(P.sd, ik, 0.45), LAMP, clamp(fl0, 0, 1)) : K[3]) : m[1] === 0 && n < 1 && i > 0 && i < 4 && x < -i + 3 ? mo : m[0] > 0 && x === m[0] ? K[0] : x < 0 && m[1] < 2 ? mx(K[m[1]], P.sd, 0.35) : K[m[1]]; q(z[0] + x, y + i, m[1] === 4 ? mx(c, sk, a * (1 - s.lamp)) : mx(tn(c), sk, a)); } } done([0.6, 0.3, 0.12][n] * (1 - a), z[0]);
  if (s.sn > 0.25) { m = S[n > 1 ? 0 : n ? 1 : 3][0]; if (n < 1) { bar(z[0] - 4, y + 2, 9, 1, snow); bar(z[0] - 2, y + 1, 5, 1, snow); bar(z[0] - 1, y, 3, 1, snow); bar(z[0] - 3, y + 8, 1, 1, snow); bar(z[0] + 3, y + 8, 1, 1, snow); } else bar(z[0] - m, y + (n > 1 ? -1 : 0), m * 2 + 1, 1, snow); }
  if (s.lamp > 0.02) { x = fl0 * (1 - wd * 0.6); GL.push([z[0], z[2], [20, 12, 7][n], FIRE, (0.44 + 0.2 * wn) * x]); if (n < 2) GL.push([z[0] + 5 - n, z[1] + 2, [15, 10][n], FIRE, 0.4 * x]); }
}

/* ---- what falls and drifts ---- */
function drops(id, i, lap, qn) { var a = s.DF[id] || (s.DF[id] = []), e = a[i]; if (!e) e = a[i] = [lap, s.tk > 50 && hs(i * 5.3 + 2) < qn]; else if (e[0] !== lap) { e[0] = lap; e[1] = hs(i * 5.3 + 2 + lap * 0.7) < qn; } if (e[1]) s.LV[id] = s.now; return e[1]; }
function live(id, qn) { return qn > 0.01 || s.LV[id] >= s.now - 1; }
function fRain(pale, dk) { var i, j, u, l, x, y, v, a; for (i = 0; i < 70; i++) { v = i % 2 ? 70 : 58; u = t * v / 86 + (i * 0.618034) % 1; l = fl(u); if (!drops('rain', i, l, r[5])) continue; y = fl((u - l) * 86) - 14; x = fl(hs(i * 1.9 + l * 3.7) * 150 - 22 + (y + 14) * 0.26); if (y > 62 - (i * 7) % 14) continue; for (j = 0; j < 8; j++) q(x + fl(j * 0.26), y + j, i % 2 ? pale : dk, i % 2 ? 0.6 : 0.4); } }
function fPour(pale, dk) { var i, j, u, l, x, y, v, a; for (i = 0; i < 120; i++) { v = i % 3 ? 104 : 84; u = t * v / 90 + (i * 0.618034) % 1; l = fl(u); if (!drops('pour', i, l, r[6])) continue; y = fl((u - l) * 90) - 14; x = fl(hs(i * 1.9 + l * 3.7) * W); for (j = 0; j < (i % 3 ? 13 : 8); j++) if (y + j < 63 - (i * 5) % 14) q(x, y + j, i % 3 ? pale : dk, i % 3 ? 0.5 : 0.3); if (y > 44 && i % 3) { q(x - 1, 60 - (i * 5) % 12, pale, 0.8); q(x + 1, 60 - (i * 5) % 12, pale, 0.8); } } }
function fGale(pale, dk) { var i, j, u, l, x, y, v, a; for (i = 0; i < 90; i++) { v = i % 3 ? 92 : 76; u = t * v / 88 + (i * 0.618034) % 1; l = fl(u); if (!drops('gale', i, l, r[11])) continue; y = fl((u - l) * 88) - 14; x = fl(hs(i * 1.9 + l * 3.7) * 220 - 96 + (y + 14) * 1.2); if (y > 62 - (i * 7) % 14) continue; for (j = 0; j < 8; j++) q(x + fl(j * 1.2), y + j, i % 3 ? pale : dk, i % 3 ? 0.5 : 0.4); } }
/* hail rattles down the stems, bounces on the slabs and rolls */
function fHail(pale, dk) { var i, j, u, l, x, y, v, a; for (i = 0; i < 50; i++) { u = t * (0.95 + (i % 5) * 0.06) + (i * 0.618034) % 1; l = fl(u); if (!drops('hail', i, l, r[7])) continue; u -= l; x = hs(i * 1.9 + l * 3.7) * 134 - 6; y = x > 88 && x < 120 ? 20 + hs(i * 2.3 + l) * 11 : 50 + hs(i * 2.3 + l) * 12; v = 0.62; if (u < v) { a = -4 + (y + 3) * u / v; j = x + 5 * u / v; } else { u = (u - v) / (1 - v); a = y - 1 - 7 * 4 * u * (1 - u) * (0.6 + 0.6 * hs(i)); j = x + 5 + (hs(i * 3 + l) - 0.4) * 9 * u; } bar(j, a, 2, 2, pale); } }
function fSleet(pale, dk) { var i, j, u, l, x, y, v, a; for (i = 0; i < 70; i++) { v = i % 2 ? 40 : 54; u = t * v / 84 + (i * 0.618034) % 1; l = fl(u); if (!drops('sleet', i, l, r[8])) continue; y = fl((u - l) * 84) - 10; x = fl(hs(i * 1.9 + l * 3.7) * 160 - 32 + (y + 10) * 0.4); if (y > 61 - (i * 7) % 14) continue; if (i % 2) { q(x, y, pale, 0.9); q(x + 1, y, pale, 0.9); q(x + 1, y + 1, pale, 0.7); } else for (j = 0; j < 4; j++) q(x + fl(j * 0.5), y + j, pale, 0.55); } }
function fSnow(pale, dk) { var i, j, u, l, x, y, v, a; for (i = 0; i < 74; i++) { v = 7 + i % 6; u = t * v / 74 + (i * 0.7549) % 1; l = fl(u); if (!drops('snow', i, l, r[9])) continue; y = (u - l) * 74 - 4; x = hs(i * 1.9 + l * 3.7) * 134 - 6 + Math.sin(t * 0.7 + i) * 2.4 + y * 0.06; if (y > 62 - (i * 7) % 14) continue; if (i % 5 < 2) bar(x, y, 2, 2, pale); else q(x, y, pale, 0.95); } }
function fall() {
  var pale = mx(snow, WHITE, 0.4 * wd), dk = mx(ik, P.s0, 0.4), i, u;
  if (live('rain', r[5])) fRain(pale, dk);
  if (live('pour', r[6])) fPour(pale, dk);
  if (live('gale', r[11])) fGale(pale, dk);
  if (live('hail', r[7])) fHail(pale, dk);
  if (live('sleet', r[8])) fSleet(pale, dk);
  if (live('snow', r[9])) fSnow(pale, dk);
  for (i = 0; i < s.fx.length; i++) { u = s.fx[i]; bar(u[0], u[1], 1 + u[4], u[4], i % 4 === 3 ? P.ss : snow); }
}
function flying() { var a = 0.16 + 1.1 * sm(s.W, 0.2, 0.8), i, u, l, x, y, c, W0 = s.W, sp, k, n = 34; if (s.sn > 0.5) a = 0.05; for (i = 0; i < n; i++) { sp = i < 9 ? 0.07 + 0.012 * (i % 4) : 0.5 + (i % 5) * 0.05; if (i > 8 && W0 < 0.2 && !live('lf', 0)) break; u = s.lt * sp + i * 0.618; l = fl(u); if (!drops('lf', i, l, i < 9 ? 0.5 + a : a - 0.25)) continue; u -= l; if (i < 9) { x = hs(i * 5 + l) * 120 + 5 * Math.sin(u * 14 + i) + u * W0 * 50; y = u * 66 - 3; k = Math.cos(u * 14 + i) > 0 ? 1 : -1; } else { x = u * 150 - 12; y = 6 + hs(i * 3 + l * 1.7) * 46 + 5 * Math.sin(u * 9 + i) + u * 8; k = Math.sin(u * 40 + i * 2) > 0 ? 1 : -1; } c = i % 3 ? mx(P.l0, P.t0, 0.35) : P.l1; x = rn(x); y = rn(y); q(x, y, c); if (k > 0) { q(x + 1, y, c); q(x + 2, y, c); } else q(x + 1, y + 1, c); } }
function mist(k) { var a = w[4], c = mx(P.s3, P.s2, 0.1 + 0.12 * k), hi = mx(c, WHITE, 0.2 * wd + 0.06), B = [[[10, 34, 96, 11, 1.6], [100, 26, 80, 8, 1.1], [160, 40, 90, 9, 2]], [[30, 44, 90, 8, 3], [130, 36, 74, 7, 2.2]], [[0, 54, 80, 7, 3.8], [120, 60, 96, 6, 3]]][k], i, b, X, x, y, u, h; if (a < 0.02) return; for (i = 0; i < B.length; i++) { b = B[i]; X = mod(b[0] + t * b[4] + 110, 250) - 110; for (x = Math.max(0, fl(X)); x < Math.min(W, X + b[2]); x++) { u = (x - X) / b[2]; h = b[3] * Math.min(1, Math.min(u, 1 - u) * 5) + 0.9 * Math.sin(x * 0.11 + i * 2) + (hs(fl(x / 3) + i) - 0.5); for (y = 0; y < h; y++) q(x, b[1] + y - h * 0.4, y < 1 ? hi : c, (k === 2 ? 0.45 : 0.66) * a * Math.min(1, Math.min(u, 1 - u) * 8)); } } }
var SV = [], SKY = new Uint8Array(N); for (x9 = 0; x9 < 44 * W; x9++) SKY[x9] = 1; HZN.forEach(function (n) { SKY[n / 3] = 0; }); HR.forEach(function (m) { SKY[m[1] * W + m[0]] = 0; });
/* shadows of the clouds slide over stems, thatch and moss */
function shade(a) { var x, y, v, n, k; for (k = 0; k <= 1580; k++) SV[k] = sm(Math.sin((k / 10 - s.cs) * TAU / 116), -0.05, 0.2) * a; for (y = 0; y < H; y++) for (x = 0; x < W; x++) { if (SKY[y * W + x]) continue; v = SV[10 * x + 9 * Math.max(0, y - 34)]; if (v < 0.01) continue; n = (y * W + x) * 3; fb[n] *= 1 - v * 1.05; fb[n + 1] *= 1 - v * 0.9; fb[n + 2] *= 1 - v * 0.66; } }

function one(n) { var r = new Float64Array(12); r[n] = 1; return r; }
var E = 1e-9; /* fractions from the start, so the state keeps one shape */
function setup(c, lampOn) {
  var i, T0;
  s = c.st.bgv = { v: one(pg), g: one(pg), r: one(pg), mv: one(pg), hv: new Float64Array(3), kd: pg, th: T3, tk: 99, t: E, bt: E, wr: 0, bow: E, sun: (T3 === 1 ? 37 : 60) + E, moon: (T3 === 2 ? MY : -14) + E, lamp: lampOn + E, wet: WETS[pg] + E, sn: (pg === 9 ? 1 : 0) + E, ice: (pg === 8 ? 1 : 0) + E, pile: (pg === 7 ? 0.9 : 0) + E, load: LOADS[pg] + E, W: WIND[pg] + E, ga: GUST[pg] + E, gx: -50 + E, gn: 0, gs: E, gk: 0, lf: [], fl: (pg === 6 ? 1 : 0) + E, cx: 8 + E, cs: 60 + E, lt: 3.3, tp: 0.35, fz: 1.5, f0: 9 + E, fn: 0, fa: E, nb: 0, b: new Float64Array(NC), bv: new Float64Array(NC), ld: new Float64Array(NC), rel: new Float64Array(NC), pts: [], pn: new Int32Array(NC), fx: [], shw: 2.5, shn: 0, DF: {}, LV: {}, now: 0, pk: '', pp: null };
  s.hv[T3] = 1; T0 = dt; dt = 0.05; for (i = 0; i < NC; i++) s.ld[i] = s.load; for (i = 0; i < 300; i++) { t = i * dt - 300 * dt; sway(); if (i > 60) litter(); } if (s.gx > 60) s.gx = -45; dt = T0;
}
function weathers(o) {
  var i, j, u, a, z, e, id, h, c0, c1, c2;
  if (s.kd !== pg) { s.wr = pg < 2 && (s.kd >= 5 && s.kd <= 8 || s.wr) ? 1 : 0; s.tk = 0; if (s.kd > 1 || pg > 1) s.bt = 0; } s.tk += dt; s.bt += dt; s.kd = pg; s.th = T3;
  for (i = 0; i < 12; i++) { s.v[i] += ((i === pg ? 1 : 0) - s.v[i]) * (1 - Math.exp(-dt * 0.27)); s.g[i] += (s.v[i] - s.g[i]) * (1 - Math.exp(-dt * 0.4)); s.mv[i] = clamp(s.mv[i] + (i === pg ? dt : -dt) / 9, 0, 1); s.r[i] = clamp(s.r[i] + (i === pg ? (s.tk > 3 ? dt / 8 : 0) : -dt / 8), 0, 1); }
  w = share(s.v); r = s.r; for (i = 0; i < 3; i++) s.hv[i] = clamp(s.hv[i] + (i === T3 ? dt : -dt) / 10, 0, 1); h = share(s.hv); wd = h[0]; wu = h[1]; wn = h[2];
  u = []; id = ''; for (z = 0; z < 3; z++) if (h[z] > 0) for (i = 0; i < 12; i++) if (w[i] > 0) { a = h[z] * w[i]; u.push(a, PAL[z][i]); id += z + ',' + i + ',' + a + ';'; }
  if (s.pk === id) P = s.pp; else { P = {}; for (j = 0; j < PN.length; j++) { c0 = c1 = c2 = 1e-7; for (i = 0; i < u.length; i += 2) { a = u[i]; e = u[i + 1][j]; c0 += e[0] * a; c1 += e[1] * a; c2 += e[2] * a; } P[PN[j]] = [c0, c1, c2]; } s.pk = id; s.pp = P; }
}
W3.add({ id: 'bamboogrove', name: 'Bamboo Grove', how: 'A nave of giant bamboo: thick stems stand cut by the frame, rank behind rank pales into green light, and a stone path with lanterns bends over a small stream to a thatched gate. Every stem has a spring in it. Wind crosses in waves and shakes the leaves down, beams of light swing over the moss, and a spout fills a length of bamboo until it tips and knocks on its stone. In a downpour the path runs as a brook, under snow the tops bow into arches until they fling it off, fog leaves only the nearest stems, and at night the lanterns glow and moonbeams stand between the stems',
  ev: [{ id: 'egrets', mean: 900, dur: 12, ok: function (z) { return z.day && !z.storm && !z.rain; }, draw: function (e) { /* far off, behind the stems */ var i, x, y, n, B = fb.slice(20 * W * 3, 34 * W * 3); for (i = 0; i < 4; i++) ebird(Math.round(20 + e.p * 100 - i * 7), Math.round(27 - e.p * 5 + (i % 2) * 3), Math.floor(e.tt * 2 + i * 0.6) % 2, '#ffffff', 1); for (y = 20; y < 34; y++) for (x = 0; x < W; x++) if (x < 43 || x > 82 || x > 72 && y > 22) for (n = 0; n < 3; n++) fb[(y * W + x) * 3 + n] = B[((y - 20) * W + x) * 3 + n]; } }],
  draw: function (c, o) {
    var k = wk(c, o), i, j, a, lampOn, K, L, bc, bp;
    pg = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 }[o.page]; s = c.st.bgv; dt = k.dt;
    if (pg === undefined) pg = o.wx === 'storm' ? 11 : o.wx === 'rain' ? 5 : o.wx === 'snow' ? 9 : o.wind >= (s && s.kd === 2 ? 16 : 20) ? 2 : o.wx === 'cloudy' ? 3 : 0;
    T3 = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0; lampOn = T3 || pg > 3 && pg !== 7 && pg !== 9 && pg !== 10 ? 1 : 0;
    if (!s) setup(c, lampOn);
    s.t += dt; s.now++; t = s.t; weathers(o);
    ik = P.ik; low = P.lo; snow = P.sn; GL = [];
    sunV = wu * by([1, 0.8, 1, 0, 0.3, 0, 0, 1, 0, 0.45, 0.6, 0]); moonV = wn * by([1, 0.9, 0.95, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
    dark = wu * by([0.26, 0.26, 0.28, 0.24, 0.16, 0.24, 0.24, 0.24, 0.22, 0.14, 0.15, 0.3]) + wn * by([0.3, 0.3, 0.28, 0.3, 0.24, 0.3, 0.26, 0.2, 0.26, 0.18, 0.08, 0.3]) + wd * by([0, 0, 0, 0.03, 0.1, 0.05, 0.05, 0, 0.05, 0, 0, 0.1]);
    j = s.tk > 5 ? 0.09 : 0; go('wet', WETS[pg], j); go('sn', pg === 9 ? 1 : 0, j); go('ice', pg === 8 ? 1 : 0, j); go('pile', pg === 7 ? 1 : 0, j); go('fl', pg === 6 ? 1 : 0, j); go('load', LOADS[pg], s.tk > 4 ? 0.08 : 0); go('W', WIND[pg], 0.12); go('ga', GUST[pg], 0.08); go('lamp', lampOn, 0.3);
    s.cx += dt * (0.7 + 5 * s.W * s.W); s.cs += dt * 6.5; s.lt += dt * (0.9 + 0.5 * s.W);
    s.sun += clamp(((T3 === 1 ? 37 : 60) - s.sun) * 0.5, -3, 3) * dt; s.moon += clamp(((T3 === 2 ? MY : -14) - s.moon) * 0.5, -5, 5) * dt;
    var sf = s.sfr || (s.sfr = STORMF.make({ id: 'bamboogrove', x0: 22, x1: 106, y1: 40, top: 1, base: 22, ground: 34, size: 'medium', designs: 'ABC', free: [36, 92], light: -1, from: -1, levels: 5, haze: 0, tint: 0.4 })); STORMF.step(sf, w[10], t); s.fa = sf.flash;
    bg = rows([[0, P.s0], [14, P.s1], [28, P.s2], [43, P.s3]]);
    sway(); fling(); litter();
    skyFill(); heavens(); hills(); haze();
    a = 0.05 * Math.sin(t * 0.3) * w[4]; K = stemInks(by(AIR[0]) + a, 1); for (i = 0; i < RK[1]; i++) culm(i, K); mist(0); K = stemInks(by(AIR[1]) + a, 1); for (; i < RK[2]; i++) culm(i, K);
    ground(); gate(); lantern(2); lantern(1); mist(1);
    a = by(AIR[2]) + 2 * a; L = leafInks(a + 0.06); K = stemInks(a, 1); for (; i < RK[3]; i++) culm(i, K); leaves(RK[2], RK[3], L, 7); canopy(L);
    bp = beamPow(); bc = mx([255, 252, 196], [170, 214, 250], wn); pools(bp * 0.9, bc); shafts(bp, bc);
    floorBits(); lantern(0); tipper(); litterDraw(false);
    a = by(AIR[3]); K = stemInks(a, 0); L = leafInks(a); culm(i, K); leaves(i, i + 1, L, 8); i++;
    dwarf(17, 60, 4, 1, 7, L); dwarf(107, 61, 4, 1, 7, L);
    a = by(AIR[4]); K = stemInks(a, 0); L = leafInks(a); for (; i < NC; i++) culm(i, K); leaves(RK[4], NC, L, 8); mist(2); flying(); litterDraw(true);
    a = w[1] * (0.3 * wd + 0.2 * wn + 0.18 * wu); if (a > 0.02) shade(a);
    for (i = 0; i < GL.length; i++) glo(GL[i][0], GL[i][1], GL[i][2], GL[i][3], GL[i][4]);
    fall();
  } });
})(Math);
