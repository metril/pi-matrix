/* Pine Cliff: a huge old pine leaning out over the sea from a tall red-gold cliff. Nobody is here; the sea has the clock: each swell runs along the foot, climbs the rock and drains back in white threads. */
(function (Math) {
var W = 128, H = 64, N = W * H, PI = Math.PI, TAU = PI * 2, fl = Math.floor, rn = Math.round;
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function sm(p, a, b) { var t = clamp((p - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }
function hs(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mx(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
function mod(a, b) { return ((a % b) + b) % b; }
function bell(u, c, r) { u = (u - c) / r; return Math.exp(-u * u); }
var HL = {}; function hl(n) { var v = HL[n]; return v === undefined ? (HL[n] = hs(n)) : v; }
function noise(x, y) { var i = fl(x), j = fl(y), u = x - i, v = y - j; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); return lerp(lerp(hl(i + j * 57), hl(i + 1 + j * 57), u), lerp(hl(i + j * 57 + 57), hl(i + 58 + j * 57), u), v); }

/* figures are cut on a small block of their own first, so each gets one clean contour */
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
   sky at y 0 14 28 42 | sea far, middle, near, light, dark face | rock lit, middle, dark | needles light to dark | turf, turf shade, path | bark lit, dark | roof, roof shade | foam, foam shade | ink, low light | snow, snow shade ---- */
var PN = 's0 s1 s2 s3 w0 w1 w2 wl wk r0 r1 r2 n0 n1 n2 n3 g0 g1 pa b0 b1 t0 t1 fo fs ik lo sn ss'.split(' ');
var PAL = [[
 '6bb 9cc edb fda|7cb 4a9 287 bed 165|fc8 e95 a46|9c6 5a6 386 265|8c7 5a6 fdb|d96 845|899 567|fff bed|236 fc7|fff bcf',
 '37c 5be aef eff|6dd 2ac 17a aff 058|fc9 e96 a47|9d6 5b6 296 164|9d5 5b5 fec|d96 955|7ab 468|fff bdf|236 ffb|fff bcf',
 '46c 7ae bdf fee|7bc 38a 157 aee 035|fca e87 958|ad7 6a7 387 255|ad7 7a7 fdc|d97 846|88b 558|fff bcf|236 feb|fff bcf',
 '9aa abb ccc ddc|9ba 798 576 acb 354|dba c97 977|8a7 687 465 354|9a8 687 dcb|a76 645|889 556|eee bcc|346 fec|eee bbc',
 'bcc cdd dee eee|cdd bcc abb eff 899|ccc bab 989|9b9 8a9 798 687|aba 9a9 ddc|a98 877|aab 889|fff cdd|457 fed|fff cde',
 '355 577 799 9bb|799 577 355 9cb 244|c97 a75 756|6a7 486 365 244|687 465 a98|965 534|688 455|dee 9bb|134 fc8|dde aab',
 '567 678 89a 9ab|89a 679 457 abc 346|99a 778 557|798 577 456 345|788 566 99a|866 545|789 456|eff abc|235 fda|dee abb',
 '23a 47c 8cf dff|6bd 37b 149 aef 037|fd9 e97 958|8d8 4a7 277 155|8c7 5a7 fed|d86 846|79c 458|fff bdf|126 ffc|fff bcf',
 '667 889 a9a bbb|99a 778 556 bbc 445|a9a 878 656|798 677 556 445|898 777 a9a|976 655|889 556|eee bbc|235 fdb|ddd aab',
 '69c 8be bde eef|9bd 58a 368 ade 247|bac 98a 768|7a9 588 367 256|bcd 9ac def|a77 746|89b 568|fff bce|236 fed|fff bce',
 '3ab 7cc dda fe9|9cb 4a9 277 cec 155|fc8 e86 957|9c6 5a6 376 255|9c6 6a5 fda|d86 845|89a 557|fff bde|236 ffb|ffe bbe',
 '457 679 89a 9ab|9ba 487 254 dfe 022|a89 868 546|586 375 254 143|575 354 877|754 433|566 344|eff 9bb|012 fc7|ccd 99b'
], [
 '256 798 ea7 f85|e86 976 446 fb8 334|f96 a56 535|9a5 576 355 244|a85 655 e97|e74 734|a77 545|fed c9a|213 fc6|fdb 879',
 '35a 77b d9b fba|c9b 76a 447 ebc 335|f9a a68 537|8a7 577 357 246|987 667 e9a|d76 735|98b 557|fee c9b|224 fca|fed 8ab',
 '257 4a9 bc8 fe7|bb7 687 356 dc8 245|fb7 b75 645|bb5 786 465 254|bb5 785 eb8|e84 744|997 555|ffd bb9|123 fe7|fcb 957',
 '556 667 878 c97|988 667 445 a98 334|a88 767 545|687 566 455 344|787 566 a98|965 544|778 445|ddd 99a|223 fa6|bbc 88a',
 'b9a cba ecb fdb|eca cba a9a feb 989|dba b9a 988|aa8 998 887 777|ba9 a98 ecb|b98 987|bab 989|fed dcb|435 fea|fed dab',
 '245 367 598 9b9|698 466 245 8a8 134|986 756 435|697 475 354 243|686 465 a97|955 533|577 344|dee 89a|123 fb6|ccc 89a',
 '436 547 769 98a|879 657 446 a9b 335|978 757 546|788 567 456 345|767 556 98a|956 535|768 445|dde 99b|213 fb7|bbd 88a',
 '24a 57b aba fd8|9a9 57a 248 cdb 137|fc8 b79 648|9b6 587 366 245|a96 677 eca|e75 745|88a 446|ffe cbb|113 fd8|fed 99d',
 '545 656 867 a98|987 756 545 baa 434|a87 867 545|787 666 555 444|878 666 a98|a65 644|877 545|ddd aab|223 fb7|cbb 889',
 '56a 88c cad fcc|bac 77a 447 dce 336|caa a8a 759|89a 679 457 346|bac 99b dcd|b67 746|99b 668|fef bbe|224 fcb|fde 99c',
 '436 857 d76 fa6|c86 856 435 e98 324|e86 a56 535|9a5 675 455 344|986 655 d86|d64 734|977 545|fed c9a|213 fc7|dbc 879',
 '223 334 545 b64|754 445 334 887 223|866 645 434|676 465 354 243|665 444 966|854 433|666 434|dde 99a|112 fa5|aab 779'
], [
 '025 138 25a 5ad|48b 259 137 8be 025|79c 468 235|5a9 388 267 145|488 266 89b|86a 435|579 346|def 79c|013 ffd|def 78b',
 '035 157 389 7bb|5aa 278 156 8cb 034|7aa 487 245|6b8 398 276 145|497 276 8ba|87a 445|588 355|dfe 7ba|013 ffd|dfe 7aa',
 '216 43a 66c bae|76b 448 236 aad 225|98c 669 347|6a9 488 367 246|588 367 99b|97b 546|669 446|eef 99c|103 fef|eef 98c',
 '333 444 565 887|465 355 244 3bc 133|887 665 443|585 475 354 243|565 454 887|865 544|666 444|8ff 3bc|012 fb6|aab 778',
 '456 578 8aa acc|9bb 799 578 bdd 467|8aa 688 566|698 587 577 466|698 587 9aa|877 566|799 577|dee 9bb|123 fed|dee 8ab',
 '134 255 487 7a9|577 355 244 698 133|787 566 344|485 375 254 143|475 354 887|865 433|577 344|cdd 79a|012 fb6|abc 78a',
 '234 356 578 79a|678 457 346 89a 235|789 567 345|587 476 355 244|577 456 789|867 445|678 345|dee 89a|012 fb6|9ab 778',
 '128 24b 47d 9cf|59c 26a 148 9ce 036|8ad 579 347|6ba 499 277 156|599 377 9bd|97b 546|68b 447|eff 8ad|013 ffe|fff 89d',
 '434 545 667 888|778 556 445 a9a 334|988 767 545|686 575 454 343|676 555 989|966 544|777 445|ddd 99a|112 fb6|aab 778',
 '248 46a 79c bce|79c 469 247 9be 136|99c 77a 458|7ab 589 367 256|89b 679 bbd|97a 546|88b 557|eef 9ae|013 fda|def 89c',
 '216 538 a5a e9a|a7a 648 437 c9b 326|b8b 858 536|7a8 587 466 345|687 566 a8a|a68 546|878 546|fde b9c|103 fdb|dce 87b',
 '012 123 244 688|466 244 133 698 022|677 455 233|475 364 253 142|454 343 676|754 333|455 233|cdd 799|001 fb6|99b 668'
]].map(function (h) { return h.map(function (l) { return l.replace(/\|/g, ' ').split(' ').map(h3); }); });

/* ---- the fixed place: a headland as tall as the picture allows. Its left leg stands in the sea with an arch behind it; a stream drops from a notch; a cave opens low on the right; a flat shelf with a blowhole lies at the foot. The horizon is high, the sea far below ---- */
var HZ = 36, GY = 26, x9, y9;
function along(A, y) { for (var i = 0; i < A.length - 2; i += 2) if (y < A[i + 2]) return lerp(A[i + 1], A[i + 3], clamp((y - A[i]) / (A[i + 2] - A[i]), 0, 1)); return A[A.length - 1]; }
var EDGE = [26, 64, 28, 66, 31, 70, 35, 71, 39, 69, 44, 66, 49, 63, 55, 61, 63, 58], AL = [43, 83, 45, 80, 49, 78, 55, 77, 63, 76], AR = [43, 85, 45, 88, 50, 90, 56, 91, 63, 92], KL = [49, 113, 50, 110, 52, 109, 56, 108, 63, 107], KR = [49, 116, 50, 119, 53, 121, 56, 122, 63, 123];
var SHELF = [[55, 53, 64], [56, 51, 66], [57, 49, 67], [58, 47, 68], [59, 46, 68], [60, 45, 68], [61, 45, 68], [62, 44, 68], [63, 44, 68]];
var FX0 = 99, CL = [], RK = new Uint8Array(N), NZ = new Float32Array(N), GR = new Float32Array(N), ST = [], HB = [], HR = [], PH = new Uint8Array(N), AM = new Float32Array(N), WOB = new Float32Array(N), FT = new Float32Array(128), LV = new Float32Array(64), ISL = [];
(function () {
  var x, y, i, u, v, id, g, f, b, p, X, n, e0;
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) { n = y * W + x; NZ[n] = clamp(0.5 + (noise(x / 7, y / 1.7) - 0.5) * 1.15, 0.02, 0.98); GR[n] = 0.014 * Math.sin((y + 4 * noise(x / 40, y / 13)) * 2.1); WOB[n] = 260 * (noise(x / 15 + 4, y / 7) - 0.5); }
  /* the swell seen from above: crests bend and break off, and lie closer together far out */
  for (y = HZ; y < H; y++) for (x = 0; x < W; x++) { n = y * W + x; v = Math.log((y - HZ + 3) / 3); PH[n] = fl(mod(v * 118 + x * 0.3 + (noise(x / 17, v * 2.6) - 0.5) * 46, 64)); AM[n] = (0.3 + 0.95 * noise(x / 10 + 9, v * 7 + 5)) * sm(y, HZ, HZ + 8); }
  for (i = 0; i < 64; i++) { u = i / 64; LV[i] = u < 0.08 ? 1 : u < 0.3 ? -1 + (u - 0.08) * 1.6 : u < 0.55 ? -0.1 : -0.1 + (u - 0.55) * 1.9; }
  for (x = 0; x < 128; x++) FT[x] = 60 + (hs(fl(x / 5) * 1.3 + 2) - 0.5) * 1.6;
  /* rock: tall buttresses, each broken at heights of its own; a lit seaward face, a body, a dark landward side */
  var P = []; b = 58; i = 0; while (b < 140) { v = 7 + hs(3 + i * 1.7) * 6; P.push([b, b + v, hs(i * 3.3 + 1) * 20, 9 + 7 * hs(i * 5.1), hs(i * 7.9)]); b += v; i++; }
  for (y = GY; y < H; y++) for (x = 42; x < W; x++) {
    n = y * W + x; e0 = rn(along(EDGE, y) + (y > 28 ? (hs(fl(y / 3) * 3.1) - 0.5) * 1.8 : 0)); var sh = null; if (y >= 55) sh = SHELF[y - 55];
    if (x < e0 && !(sh && x >= sh[1])) continue;
    if (y > 42 && x > along(AL, y) + (hs(fl(y / 2) * 4.3) - 0.5) * 1.2 && x < along(AR, y) + (hs(fl(y / 3) * 6.1) - 0.5) * 1.6) continue;
    X = x + (y - 40) * 0.1 + 3 * (noise(y / 5, 3) - 0.5); for (i = 0; X >= P[i][1]; i++); p = P[i]; f = (X - p[0]) / (p[1] - p[0]); g = mod(y + p[2], p[3]); b = hs(p[4] * 91 + fl((y + p[2]) / p[3]) * 3.7);
    id = f < 0.4 ? 1 : f < 0.76 ? 2 : 3; if (b < 0.34 && id < 3) id++; if (b > 0.8 && id > 1) id--;
    if (g < 1 && f < 0.86) id = 8; else if (g < 2 && f < 0.6) id = 1; else if (g > p[3] - 1.3) id = 3; if (f > 0.93) id = 4;
    v = y + 4 * noise(x / 22, 2) + 1.5 * noise(x / 5, 8); if (id < 3 && (v > 35 && v < 38 || v > 45.5 && v < 47.5 || v > 53 && v < 54.4)) id += 8;
    u = x - e0; if (u >= 0 && u < 2 && y > 27) id = y > 31 && y < 38 ? 2 : 1;
    if (y > 42) { u = along(AL, y) - x; if (u < 3 && u > -2) id = 3; u = x - along(AR, y); if (u > -2 && u < 1.6) id = 1; else if (u >= 1.6 && u < 4) id = 2; if (y < 46 && x > 79 && x < 89) id = 3; }
    /* the cleft the stream has cut */
    u = x - FX0; if (u > -4 && u < 6 && y > 27) id = u < -2 ? 3 : u < 4 ? (hs(fl(y / 3) * 5 + fl(u / 2)) < 0.3 ? 2 : 3) : 1;
    if (y > 49 && x > along(KL, y) && x < along(KR, y)) id = 12;
    if (sh && x >= sh[1] && x <= sh[2]) id = y === 55 || x < sh[1] + 2 ? 8 : y === 56 || y === 59 && x > 49 && x < 62 ? 1 : y === 57 || y === 60 ? 2 : 3; if (y > 54 && y < 57 && x > 54 && x < 58) id = 12;
    if (y === GY) id = 5; else if (y === GY + 1) id = hs(x * 1.7) < 0.75 ? 6 : 5; else if (y < GY + 3 + fl(hs(fl(x / 2) * 3.3) * 2.8) && (x < FX0 - 3 || x > FX0 + 5)) id = 6;
    if (y <= GY + 1 && x > 94 && id !== 6 && y === GY) id = x > 102 ? 7 : 5; if (y < GY + 3 && x > FX0 - 2 && x < FX0 + 3) id = 3;
    CL.push([n, id, x, y]); RK[n] = id;
  }
  /* two stacks under the bough, the nearer one with a cap of turf */
  [[37, 47, 49], [38, 46, 50], [39, 46, 51], [40, 45, 51], [41, 45, 51], [42, 45, 52], [43, 44, 52], [44, 44, 52], [45, 44, 53], [46, 43, 53], [47, 43, 54], [48, 42, 54]].forEach(function (r) { for (x = r[1]; x <= r[2]; x++) ST.push([r[0] * W + x, r[0] < 39 ? 3 : x < r[1] + 3 ? 0 : x < r[2] - 2 - (r[0] % 4 === 1 ? 1 : 0) ? 1 : 2, r[0]]); });
  [[41, 34, 34], [42, 33, 35], [43, 33, 35], [44, 32, 36], [45, 32, 36]].forEach(function (r) { for (x = r[1]; x <= r[2]; x++) ST.push([r[0] * W + x, x < r[1] + 2 ? 0 : x < r[2] ? 1 : 2, r[0]]); });
  /* islands on the edge of the sea: near ones, then a longer paler one */
  '0111223344554333322222111'.split('').forEach(function (h, k) { ISL.push([k, +h, 0]); }); '11122222111'.split('').forEach(function (h, k) { ISL.push([39 + k, +h, 0]); }); '1112222333344444333322211111'.split('').forEach(function (h, k) { ISL.push([52 + k, +h, 1]); }); '1111122222211111'.split('').forEach(function (h, k) { ISL.push([18 + k, +h, 1]); });
  /* the tea house: a small hipped roof with lifted corners, two paper windows, a bench-wide porch */
  function R(l, x, y, w, h, k) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) if (x + i >= 0 && x + i < W && y + j < H) l.push([(y + j) * W + x + i, k, x + i, y + j]); }
  R(HB, 107, 19, 19, 7, 'wd'); R(HB, 109, 20, 6, 4, 'pa'); R(HB, 118, 20, 6, 4, 'pa'); [111, 120].forEach(function (x) { R(HB, x, 20, 1, 4, 'fr'); }); R(HB, 109, 22, 6, 1, 'fr'); R(HB, 118, 22, 6, 1, 'fr'); [107, 116, 125].forEach(function (x) { R(HB, x, 19, 1, 7, 'po'); }); R(HB, 103, 25, 25, 1, 'fl'); R(HB, 104, 19, 1, 6, 'po');
  [[12, 112, 123], [13, 111, 124], [14, 110, 125], [15, 108, 126], [16, 106, 127], [17, 103, 127], [18, 103, 127]].forEach(function (r) { for (x = r[1]; x <= r[2]; x++) { y = r[0]; id = y === 12 ? 'rd' : y === 18 ? 'po' : y === 17 ? 't0' : (x + (y > 14 ? 1 : 0)) % 4 === 0 ? 't1' : x < r[1] + 3 || noise(x / 4, y / 2) > 0.6 ? 't0' : 't2'; HR.push([y * W + x, id, x, y]); } });
  R(HR, 113, 11, 10, 1, 'rd'); R(HR, 102, 16, 2, 1, 't0');
})();

/* ---- the pine: limbs as bent rods, needle pads as cut flat shelves ---- */
var LIMB = [
  [[87, 28, 10], [88.5, 23.5, 8], [87, 19, 7], [81.5, 16, 6.2], [75, 16.4, 5.2], [68.5, 19, 4.4], [62, 20.4, 3.6], [55, 21.4, 2.8], [47, 25, 1.6]],
  [[87, 19, 4.6], [90, 14.5, 3.8], [87, 10.5, 3], [81, 8.5, 2]],
  [[90, 15, 3], [93.5, 14.4, 2.2], [98, 13.4, 1.6]], [[77, 16, 2.8], [73, 13.6, 2.2], [69, 12.6, 1.4]], [[76, 17, 3], [73, 22, 2.6], [68, 27, 2.2], [63, 30, 1.6]],
  [[83, 27, 3.6], [79, 28, 3], [77.4, 31, 2.2], [78.4, 35, 1.4]], [[91, 27, 3.4], [93.4, 30, 2.2], [92.4, 34, 1.2]], [[119, 45, 3], [116, 43, 2.6], [113, 41, 1.8]]];
var PAD = [[82, 8, 16, 5.4, 1], [97, 13, 8, 4.4, 2], [68, 12, 10, 4.6, 3], [57, 19, 10, 5, 4], [46, 25, 9, 4, 5], [62, 31, 8, 4, 6], [112, 40, 6, 3.4, 8]];
PAD.forEach(function (p, pi) {
  var hw = p[2], th = p[3], sd = p[4] * 13.7, X, y, L = [], tp, t2, bt, d, v, id, a = hs(sd) * 0.3 - 0.15, tops = {}; p.w = [];
  for (X = -hw - 2; X <= hw + 2; X++) {
    v = X / hw; tp = Math.abs(v) > 1 ? 1 : 2; if (v > -0.86 + a && v < 0.74 + a) tp = Math.max(2, th * 0.55); if (v > -0.5 + a && v < 0.3 + a * 2) tp = th * 0.8; if (v > -0.3 + a * 2 && v < 0.08 + a) tp = th;
    t2 = rn(tp - (mod(X + fl(sd), 5) === 2 ? 1 : 0) + (mod(X * 3 + fl(sd), 7) === 1 ? 1 : 0)); bt = Math.abs(v) > 0.93 ? 0 : hs(X * 2.3 + sd) > 0.62 ? 2 : hs(X * 1.3 + sd) > 0.4 ? 1 : 0; if (t2 < 1) t2 = 1; tops[X] = t2;
    for (y = -t2; y <= bt; y++) { d = y + t2; id = y >= 1 ? 3 : d === 0 ? (hs(X * 1.9 + sd) < 0.7 ? 0 : 1) : (mod(X * 2 + y * 3 + fl(sd), 5) + d * 1.5 < 3.4 ? 0 : d < t2 * 0.62 ? (mod(X + y * 2, 4) === 0 ? 2 : 1) : mod(X - y, 5) === 0 ? 1 : 2); if (y === 0 && id < 2) id = 2; L.push([X, y, id, d, d === 0 && hs(X * 3.3 + sd) < 0.5 ? 1 : 0]); }
    if (bt > 0) p.w.push([X, bt]);
  }
  L.forEach(function (m) { m.push((hs(m[0] * 1.9 + pi) - 0.5) * 1.6); });
  p.L = L; p.tops = tops;
});
function limbs(o, f) { var i, j, n, a, b, c, d, u, v, A, out = []; for (i = 0; i < LIMB.length; i++) { A = LIMB[i]; var Q = []; for (j = 0; j < A.length; j++) { a = f(A[j][0], A[j][1]); Q.push([A[j][0] + a[0], A[j][1] + a[1], A[j][2]]); } for (j = 0; j < Q.length - 1; j++) { a = Q[Math.max(0, j - 1)]; b = Q[j]; c = Q[j + 1]; d = Q[Math.min(Q.length - 1, j + 2)]; n = Math.ceil(Math.max(Math.abs(c[0] - b[0]), Math.abs(c[1] - b[1])) * 1.5); for (u = 0; u < n; u++) { v = u / n; out.push([cr(a[0], b[0], c[0], d[0], v), cr(a[1], b[1], c[1], d[1], v), lerp(b[2], c[2], v), cr(a[0], b[0], c[0], d[0], v + 0.1), cr(a[1], b[1], c[1], d[1], v + 0.1), i]); } } } return out; }
function cr(a, b, c, d, t) { return 0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t * t * t); }

/* ---- everything below draws one frame of the picture whose memory is s ---- */
var MAT = cols({ w: '#fcf8f0', k: '#2c1c3c', t: '#e0a868', T: '#a86c50', p: '#fff4dc', o: '#fcecd0', r: '#d8583c', R: '#a03c3c', b: '#4c64b4', G: '#8890ac' }), FIRE = [255, 160, 70], LAMP = [255, 226, 140], WHITE = [255, 255, 255];
var s, P, t, dt, w, r, wd, wu, wn, T3, pg, ik, low, snow, GL, bg, sea, stp = 0, toneInk, toneA = 0, sunV, moonV, dark, SX = 33, MX = 21, MY = 21, Q0 = 7, fo, fs;
/* per weather: swell, its period, wind, wetness, width of the stream, tide, wait and height of the blowhole */
var AMP = [4.6, 5.4, 9.5, 3, 2.4, 6, 6.4, 7.4, 5.4, 4, 3, 19], PER = [7.6, 7.2, 5.8, 8.4, 9, 7.2, 7, 6.6, 7.2, 8.4, 9, 5.4], WIND = [0.2, 0.34, 1, 0.16, 0.05, 0.24, 0.16, 0.42, 0.32, 0.1, 0.05, 1.2], WETS = [0, 0, 0, 0, 0.1, 0.6, 1, 0, 0.3, 0, 0, 0.9];
var FALL = [2.4, 2.6, 2.4, 1.8, 2, 3.6, 7, 3, 2.2, 1, 1.8, 5], TIDE = [0, 0, 0.6, -2.4, -0.6, 0.6, 1.4, 0.4, 0, -0.4, -1.4, 2], BW = [9, 9, 6.6, 13, 12, 9, 8, 8, 10, 12, 13, 5], BH = [13, 14, 17, 6, 7, 12, 13, 15, 9, 10, 9, 29];
/* what passes at sea: J a junk, F the ferry. day, dusk, night */
var SHIP = ['JJJFFF.J.F..', 'JJJJFF.J.F..', 'FJFFFF.F.F..'];
function tn(c) { if (c._s !== stp) { c._s = stp; c._v = mx(c, toneInk, toneA); } return c._v; }
function by(A) { for (var z = 0, i = 0; i < 12; i++) z += A[i] * w[i]; return z; }
function go(key, to, sp) { s[key] += clamp(to - s[key], -sp * dt, sp * dt); return s[key]; }
function share(v) { var z = 0, w = v.map(function (q) { q = q < 0.005 ? 0 : q * q * (3 - 2 * q); z += q; return q; }); return w.map(function (q) { return q / z; }); }
/* a cloud mass comes in from the open side and leaves the same way it was going */
function sl(i) { return 1 - sm(s.mv[i], 0, 1); }
function set(x, L) { stp++; toneInk = mx(ik, P.r2, 0.35); toneA = clamp(dark - 0.55 * s.lamp * Math.max(0, 1 - Math.abs(x - 114) / 26) - (L || 0), 0, 0.8); }
function done(ia) { var L = Math.max(sunV * 0.6, s.fa * 0.5); if (L > moonV * 0.5) cutOff(ik, ia, low, L, -1); else cutOff(ik, ia, snow, moonV * 0.5, -1); }

function skyFill() { var y, x, u, i, e, g; for (y = 0; y < HZ; y++) for (u = bg[y], i = y * W * 3, e = i + W * 3, x = y * W; i < e; i += 3, x++) { g = 1 + GR[x]; fb[i] = Math.min(255, u[0] * g); fb[i + 1] = Math.min(255, u[1] * g); fb[i + 2] = Math.min(255, u[2] * g); } }
function streak(X, y, L, c, a, h) { var x, u, th, j; for (x = Math.max(0, fl(X)); x < Math.min(W, X + L); x++) { u = (x - X) / L; th = (h || 2) * Math.pow(Math.sin(u * PI), 0.5) + 0.5 * Math.sin(u * 9 + y); for (j = 0; j < th; j++) q(x, y + j, c, a); } }
/* fair-weather heaps: flat foot, stepped top, three tones */
function heap(H0, X, yb, c1, c2, c3) { var i, x, h, y, n = 0; X = rn(X); for (i = 0; i < H0.length; i += 2) for (var k = 0; k < H0[i]; k++, n++) { x = X + n; h = H0[i + 1] - (k === 0 && i && H0[i - 1] < H0[i + 1] || k === H0[i] - 1 && i < H0.length - 2 && H0[i + 3] < H0[i + 1] ? 1 : 0); for (y = 0; y < h; y++) q(x, yb - y, y < 2 + fl(hs(fl(n / 6) * 2.3) * 2.2) ? c3 : y > h * 0.62 - (hs(fl(n / 4)) * 2) || h < 3 ? c1 : (n + y) % 13 < 5 && y > h * 0.4 ? c1 : c2); } }
var HP1 = [4, 1, 3, 3, 3, 6, 4, 9, 3, 8, 3, 12, 5, 16, 3, 15, 4, 18, 3, 14, 4, 11, 3, 12, 5, 8, 3, 5, 4, 4, 5, 2, 5, 1], HP2 = [5, 1, 3, 3, 4, 6, 3, 5, 2, 9, 5, 11, 3, 8, 4, 5, 4, 3, 3, 1], HP3 = [4, 1, 6, 3, 3, 5, 5, 6, 2, 9, 5, 11, 3, 10, 4, 14, 6, 16, 3, 13, 4, 9, 3, 10, 5, 6, 4, 4, 6, 2, 5, 1];
HP1 = (function (a) { var o = [], i; for (i = a.length - 2; i >= 0; i -= 2) o.push(a[i], a[i + 1]); return o; })(HP1);
function lights() {
  var a, i, x, y, u, X, c1;
  a = wn * by([1, 0.7, 0.9, 0, 0.3, 0, 0, 0.7, 0, 0, 0.3, 0]); if (a > 0.03) for (i = 0; i < 34; i++) { x = fl(hs(i * 3.1) * 128); y = fl(hs(i * 7.7) * 29); if ((x - MX) * (x - MX) + (y - MY) * (y - MY) > 110) q(x, y, snow, a * (0.35 + 0.4 * hs(i)) * (0.85 + 0.15 * Math.sin(t * 0.7 + i * 2))); }
  /* the red morning disc behind the tip of the bough, the half-sunk one at dusk: the same sun going down */
  a = wd * w[0] * (1 - s.nos); u = Math.min(1, sunV * 1.4); if (a + u > 0.02 && s.sun < 46) { glo(SX, s.sun, 30, low, 0.45 * u); c1 = mx([240, 84, 60], [255, 236, 160], wu * wu); dsc(SX, rn(s.sun), 7.4, mx([240, 84, 60], [255, 166, 74], wu), Math.min(1, a + u), HZ - 1); dsc(SX, rn(s.sun), 6, c1, Math.min(1, a + u), HZ - 1); }
  /* an old moon on its back */
  if (moonV > 0.02 && s.moon > -8) { glo(MX, s.moon, 24, P.s3, 0.5 * moonV); X = rn(s.moon); for (y = -7; y <= 7; y++) for (x = -7; x <= 7; x++) if (x * x + y * y <= 50) { if ((x - 3.4) * (x - 3.4) + (y + 2.6) * (y + 2.6) > 27) q(MX + x, X + y, [252, 246, 222], Math.min(1, moonV * 1.7)); } }
  a = s.wr && T3 === 0 && pg < 2 && s.bt > 14 && s.bt < 95 ? 1 : 0; s.bow = clamp(s.bow + (a ? dt / 6 : -dt / 10), 0, 1); s.nos = clamp(s.nos + (s.wr && T3 === 0 && s.bt < 105 ? dt / 3 : -dt / 8), 0, 1);
  if (s.bow > 0) bow();
}
var RB = [[150, 110, 210], [90, 150, 230], [110, 200, 130], [250, 236, 120], [250, 180, 80], [240, 90, 80]];
function bow() { var x, y, u; for (y = 2; y < HZ; y++) for (x = 4; x < 100; x++) { u = Math.sqrt((x - 54) * (x - 54) + (y - 46) * (y - 46)) - 35; if (u >= 0 && u < 6) q(x, y, RB[fl(u)], 0.6 * sm(s.bow, 0, 1)); } }
var SHW = [1e-7, 1e-7, 1e-7];
function heavens() {
  var a, i, x, y, u, X, c1, c2, c3, h, j; lights();
  c1 = mx(mx(snow, P.s3, 0.12), low, 0.4 * wu); c2 = mx(mx(snow, P.s1, 0.38), low, 0.25 * wu); c3 = mx(mx(snow, P.s1, 0.7), low, 0.22 * wu);
  a = w[0]; if (a > 0.02) { u = mx(P.s3, snow, 0.5); streak(mod(40 + s.cx * 0.7, 190) - 50, 29, 40, u, 0.6 * a, 2); streak(mod(130 + s.cx * 0.6, 190) - 50, 25, 30, u, 0.5 * a, 1); streak(mod(100 + s.cx * 0.5, 190) - 50, 20, 44, u, 0.4 * a, 2); }
  a = sl(1); if (a < 0.99) { X = s.cx * 0.35; heap(HP1, mod(X + 52, 240) - 72 - a * 90, 31, c1, c2, c3); heap(HP2, mod(X * 0.7 + 118, 200) - 40 + a * 140, 33, c2, c2, c3); }
  a = w[2]; if (a > 0.02) for (i = 0; i < 4; i++) { u = mod(i * 61 + s.cx * (1.5 + i * 0.2), 210) - 60; for (x = 0; x < 34 + i * 5; x++) { y = [27, 21, 32, 17][i] - x * 0.07; h = 3.4 * Math.pow(x / (34 + i * 5), 0.7) - (hs(fl(x / 3) + i * 9) < 0.35 ? 1.4 : 0); if (x > 30 + i * 5) h -= x - 30 - i * 5; for (j = 0; j < h; j++) q(u + x, y - j, j > 1 ? c1 : c2, 0.9 * a); } }
  a = w[3]; if (a > 0.02) { u = mx(P.s0, P.s1, 0.4); for (x = 0; x < W; x++) { h = 5 + 1.6 * Math.sin(x * 0.031 + s.cx * 0.06) + 0.8 * Math.sin(x * 0.083); for (y = 0; y < h; y++) q(x, y, P.s0, 0.7 * a); } streak(mod(150 + s.cx * 0.5, 230) - 90, 12, 80, u, 0.6 * a, 2); streak(mod(60 + s.cx * 0.6, 230) - 90, 23, 66, u, 0.5 * a, 3); streak(mod(190 + s.cx * 0.4, 230) - 90, 29, 84, u, 0.4 * a, 2); if (wu > 0.02) for (y = 0; y < 3; y++) bar(6 + y * 5, 32 + y, 46 - y * 6, 1, mx(low, [255, 110, 60], 0.3), 0.85 * a * wu); }
  a = w[9]; if (a > 0.02) { u = mx(P.s1, WHITE, 0.3 * wd); streak(mod(20 + s.cx * 0.4, 250) - 100, 19, 90, u, 0.5 * a, 3); streak(mod(150 + s.cx * 0.4, 250) - 100, 28, 74, u, 0.4 * a, 2); streak(mod(90 + s.cx * 0.3, 250) - 100, 5, 96, P.s0, 0.35 * a, 3); }
  a = Math.max(w[5], 0.5 * w[6], 0.6 * w[8]); u = mx(P.s0, ik, 0.22); if (a > 0.02) for (x = 0; x < W; x++) { h = (6 + 2 * Math.sin(x * 0.041 + s.cx * 0.05) + (w[8] > 0.3 ? 2 * Math.sin(x * 0.09) : 0)) * a; for (y = 0; y < h + 7; y++) q(x, y, u, (y < h ? 0.66 : y < h + 3 ? 0.36 : 0.16) * a); }
  /* hail: the shower cloud moving off over the sea with its white shaft */
  a = sl(7); if (a < 0.99) { X = -30 - a * 60; shaft(-a * 60, c1, c3); heap(HP3, X, 26, c1, mx(c2, P.s1, 0.35), mx(c3, P.s0, 0.6)); }
  if (s.sfr.on) { SHW[0] = wd; SHW[1] = wu; SHW[2] = wn; a = mx(P.s0, [70 + 22 * wd, 50 + 56 * wd, 116 + 68 * wd], 0.82); if (wn > 0.3) a = mx(a, ik, 0.3 * wn); c1 = mx(mx(snow, P.s2, 0.04 + 0.26 * wn), low, 0.42 * wu); STORMF.draw(s.sfr, fb, W, H, SHW, [P.s0, P.s2], [mx(a, ik, 0.16), a, mx(a, c1, 0.4), mx(a, c1, 0.72), c1], null); }
  a = sl(11); if (a < 0.99) blackMass(a);
}
/* hail far out: a thin veil and slanting broken streaks that run down it and give out one after another */
function shaft(X, c1, c3) { var i, y, x, h, n; for (y = 26; y < HZ; y++) for (x = 0; x < 25; x++) q(x + X + (y - 26) * 0.5, y, c3, 0.26 * (1 - (y - 26) / 12)); for (i = 0; i < 9; i++) { h = hs(i * 5.7 + 1); n = 4 + 6 * hs(i * 2.9); x = i * 2.8 - 2 + h * 1.6; for (y = 26; y < 26 + n; y++) if (mod(y - t * 9 + h * 31, 7 + i % 3) < 4.4 + h) q(rn(x + X + (y - 26) * 0.5), y, c1, 0.8 * (1 - 0.6 * (y - 26) / n)); } }
function blackMass(a) {
  var VN = [], x, y, b, up = a * 46, c1 = mx(P.s0, ik, 0.25), c2 = mx(P.s0, P.s1, 0.8), c3 = P.s2, gap = mx(P.s3, wd > 0.5 ? [240, 206, 120] : low, wd * 0.8 + wu * 0.4 + wn * 0.05), d, v;
  for (x = 0; x < 72; x++) { b = 32 + (hs(fl(x / 5) * 3.1) - 0.5) * 2.4; for (y = 28; y < HZ; y++) q(x, y, gap, (1 - a) * (y < b - 1 ? 0.55 : 1) * sm(72 - x, 0, 26)); }
  for (x = 0; x < W; x++) { v = (x + s.cx * 0.5) / 5; d = fl(v); b = 30 + (hs(d * 1.9) - 0.5) * 3.4 + (mod(v, 1) < 0.4 ? 0.8 : 0) - 1.6 * sm(x, 6, 26) + 5 * sm(x, 48, 74) - up; for (y = 0; y < b && y < HZ; y++) { d = b - y; if (x % 2 === 0 || VN[y] === undefined) VN[y] = noise((x + y * 2.6 - s.cx * 0.9) / 36, (y - x * 0.13) / 5.2 + 7) + 0.1 * (1 - x / 128); v = VN[y]; q(x, y, d < 2.6 ? c1 : v < 0.45 ? c1 : v < 0.62 ? c2 : c3); } }
}

/* ---- islands, stacks, ships ---- */
function islands() {
  var az = by([0.5, 0.42, 0.36, 0.5, 0.97, 0.75, 0.85, 0.4, 0.7, 0.5, 0.42, 0.55]), i, m, c = [mx(mx(P.w2, P.wk, 0.3), bg[34], az * 0.8), mx(P.w1, bg[32], Math.min(1, az * 0.6 + 0.4))], sc = mx(snow, bg[34], az * 0.5), y, u;
  for (i = ISL.length - 1; i >= 0; i--) { m = ISL[i]; for (y = 0; y < m[1]; y++) q(m[0], HZ - 1 - y, s.sn > 0.4 && y === m[1] - 1 && m[1] > 2 && !m[2] ? sc : c[m[2]]); }
  /* a lighthouse on the far point wakes at dusk; its lamp swells and sinks, slowly */
  bar(4, HZ - 6, 1, 4, mx(snow, bg[34], 0.3 + 0.6 * w[4])); u = s.lit * (1 - 0.6 * w[4]); if (u > 0.02) { m = 0.25 + 0.75 * Math.pow(0.5 + 0.5 * Math.sin(t * 0.8), 2); q(4, HZ - 6, LAMP, u); GL.push([4, HZ - 6, 7, LAMP, 0.75 * u * m]); for (i = 0; i < 4; i++) bar(3 + (i % 2), HZ + 2 + i * 2, 2, 1, LAMP, 0.45 * u * m * (1 - i * 0.2)); }
}
function stacks() {
  var az = by([0.1, 0.1, 0.1, 0.2, 0.6, 0.34, 0.42, 0.06, 0.3, 0.14, 0.1, 0.28]), h = bg[34], C0 = [mx(mx(P.r0, low, 0.4 * sunV), h, az), mx(P.r1, h, az), mx(P.r2, h, az * 0.9), mx(P.g0, h, az)], i, m, c, n, u, f = mx(fo, h, az * 0.6); if (s.sn > 0.02) m = mx(snow, h, az * 0.5);
  for (i = 0; i < ST.length; i++) { n = ST[i][0]; c = C0[ST[i][1]]; if (s.sn > 0.1 && (ST[i][2] < 39 && NZ[n] < s.sn * 1.1 || NZ[n] < s.sn * 0.36)) c = m; n *= 3; fb[n] = c[0]; fb[n + 1] = c[1]; fb[n + 2] = c[2]; }
  u = 0.5 - 0.5 * Math.cos((s.q + 0.35) * TAU); i = rn(u * (1.6 + s.A * 0.12)); bar(41 - i, 48, 15 + i, 1, f); bar(43 - i, 49, 11 + i * 2, 1, fs, 0.6); bar(31, 46, 6 + i, 1, f, 0.9);
  /* spray jumps at the seaward foot of the nearer stack */
  c = s.q + 0.35; plume(mod(c, 1) * Q0, 1.6 + s.A * 0.8, fl(c + s.wn) + 0.4, 43, 48, 3.4 + s.A * 0.2, 0.7);
}
function ship() {
  var b = s.B, k = SHIP[T3].charAt(pg), x, y, j, X, az, lk, c, sa, on = k !== '.'; if (!b.on) { b.w -= dt; if (!on || b.w > 0) return; b.on = 1; b.k = k; b.x = -12 + 1e-9; }
  b.x += dt * (on && k === b.k ? (pg === 2 ? 4.4 : 2.5) : 7); if (b.x > 101) { b.on = 0; b.w = on && k === b.k ? 5 : 1; return; } lk = s.lit; x = rn(b.x); y = 42 + (Math.sin(t * 0.9) > 0.2 ? 1 : 0);
  az = by([0.1, 0.08, 0.08, 0.2, 0.5, 0.36, 0.5, 0.08, 0.4, 0.15, 0.08, 0.4]); stp++; toneInk = mx(bg[34], ik, 0.12); toneA = clamp(az + dark * 0.6, 0, 0.8); cutOn();
  if (b.k === 'J') { sa = tn(MAT.r); c = tn(MAT.R); for (j = 0; j < 11; j++) { bar(x + Math.max(-2, 1 - j), y - 13 + j, 4 + Math.min(4, fl(j * 0.7)), 1, j % 3 === 2 ? c : sa); if (j > 3 && j < 10) bar(x - 4 - Math.min(4, j - 2), y - 13 + j, Math.min(4, j - 2), 1, j % 3 === 2 ? c : sa); } bar(x - 8, y - 2, 16, 1, tn(MAT.T)); bar(x - 9, y - 3, 3, 1, tn(MAT.T)); bar(x + 7, y - 3, 2, 1, tn(MAT.T)); bar(x - 7, y - 1, 14, 1, tn(MAT.k)); bar(x - 6, y, 12, 1, tn(MAT.k)); }
  else { c = mx(tn(MAT.w), LAMP, 0); bar(x - 11, y - 3, 22, 1, tn(MAT.w)); bar(x + 8, y - 4, 4, 1, tn(MAT.w)); bar(x - 10, y - 2, 20, 1, tn(MAT.b)); bar(x - 9, y - 1, 18, 2, tn(MAT.k)); bar(x - 8, y - 6, 14, 3, c); bar(x + 2, y - 8, 4, 2, c); bar(x - 4, y - 10, 3, 4, tn(MAT.r)); bar(x - 4, y - 10, 3, 1, tn(MAT.k)); bar(x - 9, y - 9, 1, 6, tn(MAT.k)); sa = mx(tn(MAT.G), LAMP, lk); for (j = 0; j < 4; j++) bar(x - 7 + j * 3, y - 5, 2, 1, sa); bar(x + 4, y - 8, 2, 1, sa); }
  cutOff(mx(ik, bg[34], az), 0.6, low, sunV * 0.4, -1);
  bar(x - 11, y + 1, 19, 1, fo, 0.7 * (1 - az)); bar(x - 20, y + 2, 12, 1, fo, 0.35 * (1 - az));
  if (b.k === 'F') { c = mx(P.s2, ik, 0.3); for (j = 0; j < 9; j++) { X = mod(t * 0.5 + j, 9); bar(x - 4 - X * (2.2 - 1.4 * s.W), y - 12 - X * 0.7 - Math.sin(X + t) * 0.4, 2 + X * 0.4, X > 3 ? 2 : 1, c, 0.6 * (1 - X / 9) * (1 - az * 0.5)); } }
  if (lk > 0.05) { if (b.k === 'J') bar(x + 6, y - 4, 2, 2, LAMP, lk); glo(b.k === 'J' ? x + 6 : x, y - 4, b.k === 'J' ? 9 : 14, FIRE, 0.55 * lk); for (j = 0; j < 5; j++) bar((b.k === 'J' ? x + 5 : x - 4 + (j * 5) % 8) + Math.sin(j * 2 + t), y + 3 + j * 2, 3, 1, LAMP, 0.42 * lk * (1 - j * 0.15)); }
}

/* ---- the sea, seen from high above ---- */
var RW = []; (function () { for (var y = 0; y < H; y++) RW.push([0, 0, 0, 0]); })();
function tones() { var y, a, d = by([0.5, 0.55, 0.6, 0.4, 0.3, 0.45, 0.4, 0.55, 0.45, 0.5, 0.45, 0.6]); for (y = HZ; y < H; y++) { a = d * (0.5 + 0.5 * sm(y, HZ, 50)); RW[y] = [sea[y], mx(sea[y], P.wl, a), mx(sea[y], P.wk, a * 0.9), y < 44 ? mx(sea[y], fo, 0.7) : fo]; } }
function px(n, T) { var y = n >> 7, v = LV[(PH[n] - T) & 63] * AM[n], c = RW[y]; c = v > s.tf ? c[3] : v > s.tl ? c[1] : v < -0.42 ? c[2] : c[0]; n *= 3; fb[n] = c[0]; fb[n + 1] = c[1]; fb[n + 2] = c[2]; }
function water() { var n, T = fl(s.sx) & 63; for (n = HZ * W; n < N; n++) px(n, T); bar(0, HZ, W, 1, mx(P.w0, P.wk, 0.3)); road(); }
function road() {
  var a, c, X, y, u, L;
  /* the light's own road over the water, and what of it shows through the arch */
  a = Math.max(sunV * 0.95, moonV * 0.8, 0.5 * w[0] * wd * (1 - s.nos)); if (a > 0.03) { c = moonV > sunV ? mx(snow, P.s3, 0.15) : mx(low, [250, 130, 80], wd * 0.7); X = moonV > sunV ? MX : SX; for (y = HZ + 1; y < 61; y++) { u = (y - HZ) / 25; L = 4 + 7 * u + 3 * Math.sin(y * 2.3 + t * 1.3) + 2 * Math.sin(y * 1.1 - t * 0.8); if (y % 2 && y > 42) L *= 0.45; bar(X - L / 2 + Math.sin(y * 1.7 + t * 0.6), y, Math.max(1, L), 1, c, a * (0.85 - 0.5 * u)); if (y > 45 && y % 3) bar(80 + Math.sin(y * 1.7 + t * 0.6) * 1.5, y, 5 + 2 * Math.sin(y * 2.3 + t), 1, c, a * 0.5); } }
}
/* a burst: uneven pointed plumes, torn at the tips, thrown up and falling apart. sp: how wide, ln: how far they lean out */
function plume(tb, hg, sd, X, Y, sp, le0) {
  var Tr = 0.46 + 0.034 * hg, tt = tb / Tr, n = 3 + fl(sp / 2.6), i, l, u, a, b, bx, Hh, le, wd0, r0, k, hw, cx, v, pk = 0.3 + 0.4 * hs(sd * 2.3), wi = s.W * 0.4; if (tt > 2.2 || tb < 0 || hg < 1) return;
  for (l = 0; l < 2; l++) for (i = 0; i < n; i++) {
    a = hs(sd * 7.1 + i * 3.3 + l * 50); b = hs(sd * 3.7 + i * 9.1 + l * 31); v = (i + 0.3 + 0.4 * b) / n; u = tt - b * 0.3 - (l ? 0 : 0.06); if (u <= 0 || u >= 2) continue;
    bx = X + (v - 0.5) * sp; Hh = hg * (l ? 0.86 : 1.06) * (0.2 + 0.95 * a) * (0.28 + 0.9 * bell(v, pk, 0.28)) * (2 * u - u * u) + 1; le = ((v - 0.55) * 0.9 + (b - 0.5) * 0.25) * le0 + wi * 0.5 * u; wd0 = 0.8 + sp * 0.085 + hg * 0.035; r0 = u > 1 ? Hh * (u - 1) * 0.65 : 0;
    for (k = fl(r0); k <= Hh; k++) { v = k / (Hh + 1); if (u > 0.9 && v > 0.45 && hs(fl(k / 2) * 1.31 + i * 7 + l) < (u - 0.9) * 0.6) continue; hw = wd0 * (1 - 0.5 * clamp(u - 1, 0, 1)) * Math.pow(1 - v, 0.7) * (1 + 0.22 * Math.sin(k * 1.1 + i)); cx = bx + le * k * (0.6 + 0.8 * v); bar(cx - hw + (k % 2 && u > 1.1 ? 0.6 : 0), Y - k, Math.max(1, hw * 2), 1, l ? fo : fs); if (l && hw > 1.6) q(cx + hw - 1, Y - k, fs); }
  }
  for (i = 0; i < 2 + hg * 0.26; i++) { a = hs(sd * 5 + i * 2.9); b = hs(sd + i * 7.3); u = (tb - 0.12) / Tr; Hh = Y - 1 - hg * 1.12 * (0.55 + 0.55 * a) * (2 * u - u * u); if (u > 0.35 && Hh < Y - 1) bar(X + (b - 0.5) * (sp + hg * 0.8 * u * le0) + wi * hg * 0.4 * u, Hh, 1 + i % 2, 1, fo); }
}
function clock() { s.q += dt / Q0; s.sx += dt * 64 / Q0; if (s.sx > 6400) s.sx -= 6400; if (s.q >= 1) { s.q -= 1; s.wn++; } }
function high(x) { return FT[clamp(rn(x), 0, 127)] - s.td - 0.8 * Math.sin(t * 0.1); }
/* every swell runs along the foot from left to right, climbs the rock, and drains off it in white threads */
function wash() {
  var x, y, n, tb, k, u, h, hh, L, e, T = fl(s.sx) & 63, v, y0, y1, nz, Tr;
  for (x = 44; x < W; x++) {
    L = rn(high(x)); for (y = Math.max(55, L); y < H; y++) px(y * W + x, T); if (x < 50 && !RK[59 * W + x]) continue;
    tb = s.q * Q0 - Math.max(0, x - 49) * 0.026; k = s.wn; if (tb < 0) { tb += Q0; k--; } nz = noise(x / 5 + k * 7.3, k * 1.9); h = (1.4 + s.A * 0.95) * (0.3 + 0.95 * nz) * (x < 74 ? 0.8 : 1); Tr = 0.5 + 0.03 * h; u = tb / Tr;
    hh = u < 1 ? h * (2 * u - u * u) : h * Math.max(0, 1 - (u - 1) * 0.42); y0 = L - hh;
    for (y = Math.max(GY + 2, fl(y0)); y < L; y++) { n = y * W + x; if (RK[n] && RK[n] !== 12) q(x, y, y < y0 + 2 || (x * 3 + y) % 5 > (u < 1.2 ? 0 : 2) ? fo : fs); }
    if (u > 1 && h > 2 && hs(x * 3.1 + k) < 0.42) { v = tb - Tr; y1 = L - h + v * v * 5 + v * 3 + 3 + h * 0.3; y0 = L - h + Math.max(0, v - 0.7) * (5 + 3 * hs(x)) ; for (y = Math.max(GY + 2, fl(y0)); y < Math.min(L, y1); y++) { n = y * W + x; if (RK[n] && RK[n] !== 12) q(x, y, (y + x) % 4 ? fo : fs); } }
    /* the white apron at the waterline breathes with it */
    e = 0.3 + 0.7 * (u < 1 ? sm(u, 0, 1) : 1 - sm(tb, 1, 5)); e = 1 + rn(e * (1.6 + s.A * 0.16) * (noise((x + 40 - t * 2.2) / 7, 3.3) + 0.15)); if (RK[(L - 1) * W + x] || x > 74 && x < 93) { bar(x, L, 1, e, fo); q(x, L + e, fs, 0.8); }
  }
  tb = s.q * Q0; bursts(tb, 0, s.wn); bursts(tb + Q0, 0, s.wn - 1);
}
function bursts(tb, z, k) { var A = s.A, g = 0.8 + 0.4 * hs(k * 1.7); plume(tb, (2 + A * 1.1) * g, k, 49, rn(high(49)), 5 + A * 0.4, 1.1); plume(tb - 0.55, (1 + A * 1.35) * (0.8 + 0.4 * hs(k * 2.9)), k + 0.3, 64, rn(high(64)) - 1, 4 + A * 0.5, 1); plume(tb - 1.25, (A * 1.2) * (0.8 + 0.4 * hs(k * 4.1)), k + 0.6, 103, rn(high(103)), 5 + A * 0.5, 0.8); plume(tb - 1.8, (A * 1.05) * (0.7 + 0.5 * hs(k * 5.3)), k + 0.8, 124, rn(high(124)), 5 + A * 0.4, 0.8); }
/* the blowhole in the shelf: a breath of mist first, then the shot */
function spout() {
  s.bq += dt; var W0 = by(BW), h = by(BH), i, u, y; if (s.bq > W0) { s.bq = 0; s.bn++; } h *= 0.85 + 0.3 * hs(s.bn * 1.3); u = s.bq;
  plume(u, h, s.bn + 0.2, 56, 55, 2.6 + h * 0.13, 0.5); plume(u - 0.3, h * 0.6, s.bn + 0.7, 56, 55, 3 + h * 0.16, 0.8);
  if (u > 0.8 && u < 4) for (i = 0; i < 5; i++) { y = 55 + (u - 0.8) * 3 - i * 0.6; if (y < high(56) && y > 54) bar(51 + i * 3, y, 2, 2, i % 2 ? fo : fs); }
  if (u > W0 - 1.6) { i = (u - W0 + 1.6) / 1.6; bar(55 - i, 54, 3 + 2 * i, 1, fs, 0.7); bar(56, 53, 2, 1, fs, 0.7 * i); }
}

/* ---- the stream that falls into the sea. Wind frays it and carries it back up; frost builds a column of ice beside it ---- */
function stream() {
  var y, x, i, u, v, wv = s.fw, g = s.W, L = rn(high(FX0)), f0 = mx(fo, P.ss, s.glw), f1 = mx(fs, P.r1, s.glw), tear = lerp(70, 37, sm(g, 0.36, 0.95)), o, h, c, c2 = mx(f1, P.r2, 0.4);
  if (s.fz1 > 0.02) { h = 33 * s.fz1; for (y = GY; y < GY + h && y < L; y++) { u = 2.6 + 1.2 * Math.sin(y * 0.7) * hs(fl(y / 4)) + (y - GY) * 0.05; u *= clamp((GY + h - y) / 6, 0.25, 1); for (x = rn(FX0 - u); x <= FX0 + u; x++) q(x, y, hs(x * 3.3 + fl(y / 5)) < 0.3 ? mx(P.ss, P.s1, 0.5) : x < FX0 + u * 0.3 ? snow : P.ss); } }
  for (y = GY; y < L; y++) {
    v = y - GY; o = g > 0.3 ? (g - 0.3) * Math.pow(v / 33, 1.6) * 13 * (0.75 + 0.25 * Math.sin(t * 1.7 - v * 0.12)) : 0; h = wv * (0.8 + v * 0.014); u = y > tear ? clamp(1 - (y - tear) / 16, 0, 1) : 1; if (y > tear) h += (y - tear) * 0.34;
    for (i = 0; i < h; i++) { x = FX0 - h / 2 + i + o; c = mod(y - t * 15 + (i * 5 % 3) * 4, 13); if (u < 1 && hs(fl((y - t * 11) / 2) * 1.3 + i * 5.1) > u * 0.9) continue; q(x, y, c < 7 ? f0 : c < 11 ? f1 : c2, 0.95); }
  }
  /* torn off and blown up the cliff again */
  if (g > 0.6) for (i = 0; i < 12; i++) { u = mod(t * 0.42 + i * 0.381, 1); v = hs(i * 3.7); y = 42 + v * 8 - u * (12 + 16 * v) * Math.min(1.3, g); x = FX0 + 4 + u * (13 + 14 * v); if (u > 0.92 || y < GY - 1) continue; h = (g - 0.6) * 9 * Math.sin(u * PI); bar(x, y, h, 1, i % 3 ? fo : fs, 0.9); bar(x - h * 0.6, y + 1, h * 0.7, 1, fs, 0.8); }
  h = (1.2 + wv * 0.55) * (tear > 60 ? 1 : 0.3) * (1 - 0.6 * s.fz1); for (i = 0; i < 5; i++) { v = mod(t * 1.3 + i * 0.37, 1); bar(FX0 + (i - 2) * (0.8 + v * h * 0.55), L - 1 - h * Math.sin(v * PI) * (0.5 + 0.7 * hs(i * 3)), 2, 1 + i % 2, i % 2 ? fs : fo); } bar(FX0 - 2 - h, L, 4 + h * 2, 1, fo);
}
/* a downpour comes off the whole edge in torn, stepping streams */
function pours() {
  var a = Math.max(r[6], 0.5 * r[11]); if (a < 0.02) return; [[69, 2], [90, 3], [107, 3], [122, 4]].forEach(function (z, i) { var y, j, x, v, fe = rn(high(z[0])), n = Math.min(1, a * 1.8) * 36, g = r[6] > 0.02 || i % 2 ? 1 : 0; if (!g) return; for (y = GY + 1; y < fe && y - GY < n; y++) for (j = 0; j < z[1] + (y > 46 ? 1 : 0); j++) { v = mod(y - t * 17 + (j * 5 % 3) * 3 + i * 5, 14); x = z[0] + j + (y > 38 ? fl(hs(fl(y / 7) + i) * 2) : 0); if (v < 12) q(x, y, v < 6 ? fo : fs, 0.92); } if (n > 30) for (j = 0; j < 4; j++) { v = mod(t * 1.7 + j * 0.27 + i * 0.4, 1); bar(z[0] + z[1] / 2 + (j - 1.5) * (1 + v * 2.4), fe - 3 * Math.sin(v * PI), 2, 1 + (j % 2), fo); } });
}

/* ---- rock and turf ---- */
function cliff() {
  var i, m, n, c, k, a, Sg = mx(snow, P.ss, 0.5), rd = [220, 84, 60], f = 0.3 * (1 - 0.6 * wn), L0 = mx(P.r0, low, 0.45 * sunV), wt = mx(P.r2, P.wk, 0.4), sl2 = mx(snow, P.pa, 0.35), shi = mx(P.s2, P.pa, 0.35), wl = 57 - s.A * 0.8;
  if (moonV > 0.02) L0 = mx(L0, snow, 0.18 * moonV); if (s.fa > 0.02) L0 = mx(L0, low, 0.45 * s.fa);
  var L = [ik, L0, P.r1, P.r2, mx(P.r2, ik, 0.35), mx(P.g0, low, 0.3 * sunV), P.g1, P.pa, mx(L0, snow, 0.2), mx(L0, rd, f), mx(P.r1, rd, f), P.r2, mx(P.r2, ik, 0.62)], LW = L.map(function (c) { return mx(c, wt, 0.42); });
  for (i = 0; i < CL.length; i++) { m = CL[i]; n = m[0]; k = m[1]; a = NZ[n]; c = (m[3] > wl + 4 * a || s.wet > 0.02 && k < 5 && a < s.wet * 0.5) && (k < 5 || k > 7) ? LW[k] : L[k];
    if (k > 4 && k < 9) { if (s.sn > 0.01 && a < s.sn * 1.15 && (k !== 8 || m[3] < 58)) c = k === 6 ? Sg : snow; else if (s.ice > 0.01 && a < s.ice * 0.5) c = sl2; else if (s.wet > 0.01 && k === 7 && a < s.wet * 0.7) c = shi; } else if (k < 3 && s.sn > 0.3 && a < 0.3 * s.sn) c = Sg;
    n *= 3; fb[n] = c[0]; fb[n + 1] = c[1]; fb[n + 2] = c[2]; }
  if (s.pile > 0.02) for (i = 0; i < 40; i++) if (hs(i * 2.7) < s.pile) bar(65 + hs(i * 7.1) * 63, i % 4 ? GY - 1 : GY, 1 + i % 2, 1, snow);
  /* icicles under the lip */
  if (s.ice > 0.05 || s.sn > 0.5) for (i = 66; i < W; i += 3) { a = Math.max(s.ice, 0.6 * s.sn) * (1 + 4 * hs(i * 1.7)); if (Math.abs(i - FX0) > 3) bar(i, GY + 2, 1, a, mx(snow, P.s2, 0.2)); }
  /* the bough's shade lies on the turf, away from the light */
  a = Math.max(0.4 * sunV, 0.3 * moonV, wd * by([0.26, 0.22, 0.26, 0.05, 0, 0, 0, 0.24, 0, 0.16, 0.12, 0])); if (a > 0.03) for (i = 0; i < 18; i++) q(91 + i + rn(Math.sin(t * (0.8 + s.W) + i) * 0.4), GY + (i % 5 === 3 ? 1 : 0), ik, a * (1 - i / 20));
}

/* ---- the pine ---- */
function bend(x, y) { if (x > 105 && y > 30) return [0.35 * s.W * Math.sin(t * 1.9) * (119 - x) * 0.15 + s.W * (119 - x) * 0.1, 0.12 * s.W * Math.sin(t * 2.3)]; var d = Math.sqrt((x - 87) * (x - 87) + (y - 27) * (y - 27)) / 46, g = s.W, o, l = clamp((86 - x) / 40, -0.4, 1), ph = t * (0.8 + 1.9 * g) - x * 0.045; if (y > 26 && x > 75) return [0, 0]; o = (g * g * 4.6 + g * 1.6) * (0.72 + 0.28 * Math.sin(ph * 0.7)) + 0.45 * Math.sin(ph); return [o * Math.pow(d, 1.5), l > 0 ? l * (s.load * 3 + (0.5 + 1.5 * g) * Math.sin(ph) - 2 * g) : d * 0.5 * Math.sin(ph + 1)]; }
function tree() {
  var S = limbs(0, bend), i, k, m, h, x, y, nx, ny, L, a, c, p, o, u, v, C0 = mx(P.b0, low, 0.35 * sunV), C1 = mx(P.b0, P.b1, 0.5), C2 = P.b1, C3 = mx(P.b1, ik, 0.3), N0, K, sc, wet = 0.12 * s.wet;
  if (moonV > 0.02) C0 = mx(C0, snow, 0.25 * moonV); if (s.fa > 0.02) C0 = mx(C0, low, 0.4 * s.fa);
  cutOn();
  for (i = 0; i < S.length; i++) { m = S[i]; nx = m[3] - m[0]; ny = m[4] - m[1]; L = Math.sqrt(nx * nx + ny * ny) || 1; h = m[2] / 2; a = -ny / L; k = nx / L; for (u = -h; u <= h; u += 0.8) { v = u / h; /* v < 0 is the seaward or upper side */ x = m[0] - a * u; y = m[1] - k * u; if (m[5] === 0 && y > GY + 1.4) continue; var side = m[5] < 1 && i < 26 ? v : v; c = side > 0.5 ? C0 : side > -0.1 ? C1 : C2; if ((i + rn(u) * 4) % 9 === 0 && h > 1.4) c = c === C0 ? C1 : C3; if (v < -0.8 && h > 1.6) c = C3; q(rn(x), rn(y), c); } }
  done(0.75);
  /* snow, slush and hail settle along the upper side of the level limbs */
  a = Math.max(s.sn, 0.55 * s.ice, 0.4 * s.pile); if (a > 0.05) for (i = 0; i < S.length; i++) { m = S[i]; if (Math.abs(m[4] - m[1]) < Math.abs(m[3] - m[0]) * 0.9 && hs(fl(m[0]) * 1.7 + m[5]) < a) q(rn(m[0]), rn(m[1] - m[2] / 2), snow); }
  N0 = mx(mx(P.n0, low, 0.32 * sunV), snow, 0.16 * moonV); K = [N0, P.n1, P.n2, P.n3]; if (s.fa > 0.02) K[0] = mx(N0, low, 0.5 * s.fa); var Sg = mx(snow, P.ss, 0.6), G = s.W, wv = t * (2 + 3.4 * G);
  for (i = 0; i < PAD.length; i++) { p = PAD[i]; o = bend(p[0], p[1]); x = rn(p[0] + o[0]); y = rn(p[1] + o[1] + (s.pd[i] || 0)); a = s.ps[i]; sc = p[3] * 0.62; L = p.L; cutOn(); h = NaN; u = 0; for (k = 0; k < L.length; k++) { m = L[k]; if (G > 0.3 && m[0] !== h) { h = m[0]; u = rn((0.4 + 0.5 * G) * Math.sin(wv - h * 0.33 - i)); } v = G > 0.5 ? rn(-m[1] * 0.35 * (G - 0.4)) : 0; c = K[m[2]]; if (a > 0.02 && m[3] < a * sc + m[5] && m[1] < 1) c = m[3] < a * sc - 1.6 || m[2] === 0 ? snow : Sg; else if (s.ice > 0.02 && NZ[(m[1] + 20) * W + m[0] + 60 + i * 5] < s.ice * 0.36) c = Sg; if (m[4] && G > 0.4) q(x + m[0] + v + 1, y + m[1] + u - 1, K[0]); q(x + m[0] + v, y + m[1] + u, c); } cutOff(mx(P.n3, ik, 0.45), 0.8, sunV > moonV ? low : snow, Math.max(sunV * 0.45, moonV * 0.3, s.fa * 0.4), -1);
    if (s.ice > 0.05) for (k = 0; k < p.w.length; k += 2) { m = p.w[k]; bar(x + m[0], y + m[1] + 1, 1, 1 + rn(2 * hs(k * 3 + i) * s.ice), mx(snow, P.s2, 0.25)); }
    /* drips from the tips */
    u = Math.max(r[5], r[6], 0.8 * r[8], 0.6 * r[11]); if (u > 0.05 && G < 0.8) for (k = 1; k < p.w.length; k += 3) { m = p.w[k]; v = mod(t * (0.8 + hs(k + i * 5) * 0.5) + hs(k * 3 + i), 1); if (hs(k * 7 + i) > u) continue; q(x + m[0], y + m[1] + 1 + (v < 0.4 ? 0 : (v - 0.4) * (v - 0.4) * 46), mx(snow, P.s2, 0.2), 0.95); }
  }
}
function shed() {
  var i, p, o, tg = s.sn, z; s.shw -= dt; for (i = 0; i < PAD.length; i++) { s.ps[i] += clamp(tg - s.ps[i], -0.16 * dt, 0.11 * dt); z = s.pv[i] || 0; z += (-s.pd[i] * 60 - z * 5) * dt; s.pv[i] = z; s.pd[i] += z * dt; }
  if (s.sn > 0.8 && s.shw <= 0) { i = [2, 0, 4, 1, 3][s.shn % 5]; s.shn++; s.shw = 7; p = PAD[i]; o = bend(p[0], p[1]); s.fallS = { x: p[0] + o[0] - 2, y: p[1] + 1, v: 4, w: p[2] * 0.8, a: 0 }; s.ps[i] = 0.35; s.pd[i] = 1.4; s.pv[i] = -26; }
  p = s.fallS; if (p) { p.v += 46 * dt; p.y += p.v * dt; p.a += dt; z = p.x > 71 ? GY - 1 : 59; for (i = 0; i < 20; i++) { o = p.y + (hs(i * 3.1) - 0.5) * (3 + p.a * 14); if (o < z + 1 && o > 4) bar(p.x + (hs(i * 7.7) - 0.5) * p.w * (1 + p.a * 0.7), o, hs(i) < 0.5 ? 3 : 2, hs(i * 2) < 0.4 ? 2 : 1, i % 4 === 3 ? P.ss : snow); } if (p.y > z + 12) s.fallS = null; }
}
function needles() { var i, a = Math.max(0, s.W - 0.55) * 1.6, u, l, x, y, c = mx(P.n1, P.n0, 0.5), n = s.W > 0.55 ? 20 : 5; for (i = 0; i < n; i++) { u = t * (i < 5 ? 0.1 + 0.3 * s.W : 0.56) + i * 0.618; l = fl(u); u -= l; if (hs(i * 3 + l * 1.7) > (i < 5 ? 0.75 : a) || s.sn > 0.5) continue; x = 40 + hs(i * 5 + l) * 50 + u * (6 + 84 * a); y = 12 + hs(i + l * 3) * 16 + (a > 0.1 ? 8 * Math.sin(u * 5 + i) * u : 0) + u * (a > 0.1 ? 2 : 36); if (y > (x > 71 ? 24 : 61) || y < 12) continue; if (Math.sin(t * (2 + 3 * a) + i * 2) > 0) { q(x, y, c); q(x + 1, y, c); } else { q(x, y, c); q(x + 1, y + 1, c); } } }

/* ---- the tea house ---- */
function cells(l, K) { for (var n = 0, m, c, i; n < l.length; n++) { m = l[n]; c = K[m[1]]; i = m[0] * 3; fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; } }
function house() {
  var g = s.lamp, li = [255, 190, 104], wt = 0.2 * s.wet, wa = mx(P.b0, P.t1, 0.35), K = { wd: mx(wa, li, 0.18 * g * (1 - wd)), pa: mx(mx(mx(MAT.p, ik, clamp(dark * 1.3, 0, 0.5)), P.s1, 0.18), [255, 214, 128], (0.55 + 0.4 * (1 - wd)) * g), fr: mx(P.b1, li, 0.25 * g), po: mx(P.b1, ik, 0.35), fl: mx(P.b0, P.b1, 0.3), t0: mx(P.t0, P.s1, wt), t1: P.t1, t2: mx(P.t0, P.t1, 0.5), rd: mx(P.t1, ik, 0.3) }, i, m, x, n, u, y, Sg = mx(snow, P.ss, 0.5), sb = mx(P.b1, P.t1, 0.4);
  if (sunV > 0.05) K.t2 = mx(K.t2, low, 0.3 * sunV);
  cells(HB, K);
  /* rain shutters stand half across the paper when it blows */
  u = rn(6 * s.sh); if (u > 0) { bar(109, 20, Math.min(u, 5), 4, sb); bar(124 - Math.min(u, 5), 20, Math.min(u, 5), 4, sb); for (i = 1; i < u; i += 2) { bar(109 + i, 20, 1, 4, K.po); bar(123 - i, 20, 1, 4, K.po); } }
  if (g > 0.02) { GL.push([112, 22, 11, FIRE, 0.42 * g * (1 - 0.7 * wd) * (1 - 0.6 * s.sh)]); GL.push([121, 22, 11, FIRE, 0.42 * g * (1 - 0.7 * wd) * (1 - 0.6 * s.sh)]); for (i = 0; i < 12; i++) q(108 + i * 1.5, GY + (i % 3 === 1 ? 1 : 0), LAMP, 0.3 * g * (1 - wd)); }
  cells(HR, K); for (i = 0; i < 7; i++) { x = [111, 110, 109, 107, 105, 102, 102][i]; q(x, 12 + i - (i > 4 ? 1 : 0), ik, 0.6); if (sunV > 0.05) q(x + 1, 12 + i, low, 0.75 * sunV); else if (moonV > 0.05) q(x + 1, 12 + i, snow, 0.5 * moonV); }
  if (s.sn > 0.02 || s.ice > 0.02) for (i = 0; i < HR.length; i++) { m = HR[i]; if (m[3] > 17) continue; n = NZ[m[3] * W + m[2] - 40] * 0.75 + (m[3] - 11) * 0.03; if (n < s.sn * 1.05) q(m[2], m[3], m[3] === 17 ? Sg : snow); else if (n < 0.4 * s.ice) q(m[2], m[3], Sg); }
  if (s.pile > 0.02) for (i = 0; i < 22; i++) if (hs(i * 3.3) < s.pile) bar(107 + hs(i * 5) * 19, 13 + fl(hs(i * 9) * 5), 1 + i % 2, 1, snow);
  u = Math.max(r[5], r[6], s.ice, 0.7 * r[11]); if (u > 0.05) for (x = 104; x < W; x += r[6] > 0.3 ? 3 : 5) { m = mod(t * (r[6] > 0.3 ? 1.9 : 0.8) + hs(x), 1); bar(x, 19 + (m < 0.2 ? 0 : (m - 0.2) * 8), 1, r[6] > 0.3 ? 3 : 1, fs, 0.9 * u); }
  /* the beacon under the seaward eave swings with the wind */
  u = s.W * 0.8 + Math.sin(t * (1.1 + 1.6 * s.W)) * (0.2 + s.W * 0.9); set(104, 0); x = 102 + rn(u * 0.7); q(103, 19, tn(MAT.k)); bar(x, 20, 3, 1, tn(MAT.k)); bar(x, 21, 3, 3, mx(tn(MAT.p), LAMP, g)); bar(x, 24, 3, 1, tn(MAT.k)); if (g > 0.02) GL.push([x + 1, 22, 17, FIRE, (0.42 + 0.3 * wn) * g * (1 - wd * 0.6)]);
  smoke();
}
function smoke() { var a = s.smk * (1 - 0.5 * s.W), i, u, x, y, c = mx(P.s0, snow, 0.34), g = s.W; if (a < 0.03) return; for (i = 0; i < 12; i++) { u = mod(t * 0.09 + i / 12, 1); y = 10 - u * 16 * (1 - 0.6 * g); x = 119 + Math.sin(u * 7 - t * 0.5) * (0.6 + 2.4 * u) + g * u * 26; bar(x, y, 1 + 2.6 * u, u > 0.3 ? 2 : 1, c, a * 0.62 * (1 - u)); if (i % 2) q(x - 1, y + 1, c, a * 0.4 * (1 - u)); } }

/* ---- what falls and what drifts across ---- */
function drops(id, i, lap, qn) { var a = s.DF[id] || (s.DF[id] = []), e = a[i]; if (!e) e = a[i] = [lap, s.tk > 50 && hs(i * 5.3 + 2) < qn]; else if (e[0] !== lap) { e[0] = lap; e[1] = hs(i * 5.3 + 2 + lap * 0.7) < qn; } if (e[1]) s.LV[id] = s.now; return e[1]; }
function live(id, qn) { return qn > 0.01 || s.LV[id] >= s.now - 1; }
function fall() {
  var pale = mx(snow, WHITE, 0.4 * wd), dk = mx(ik, P.s0, 0.4), i, j, u, l, x, y, v, a;
  if (live('rain', r[5])) for (i = 0; i < 80; i++) { v = i % 2 ? 70 : 58; u = t * v / 86 + (i * 0.618034) % 1; l = fl(u); if (!drops('rain', i, l, r[5])) continue; y = fl((u - l) * 86) - 14; x = fl(hs(i * 1.9 + l * 3.7) * 150 - 22 + (y + 14) * 0.26); if (y > 62 - (i * 7) % 16) continue; for (j = 0; j < 9; j++) q(x + fl(j * 0.26), y + j, i % 2 ? pale : dk, i % 2 ? 0.6 : 0.45); }
  if (live('pour', r[6])) for (i = 0; i < 118; i++) { v = i % 3 ? 104 : 84; u = t * v / 90 + (i * 0.618034) % 1; l = fl(u); if (!drops('pour', i, l, r[6])) continue; y = fl((u - l) * 90) - 14; x = fl(hs(i * 1.9 + l * 3.7) * W); for (j = 0; j < (i % 3 ? 12 : 8); j++) if (y + j < 63 - (i * 5) % 17) q(x, y + j, i % 3 ? pale : dk, i % 3 ? 0.5 : 0.3); }
  if (live('gale', r[11])) for (i = 0; i < 100; i++) { v = i % 3 ? 92 : 76; u = t * v / 88 + (i * 0.618034) % 1; l = fl(u); if (!drops('gale', i, l, r[11])) continue; y = fl((u - l) * 88) - 14; x = fl(hs(i * 1.9 + l * 3.7) * 210 - 82 + (y + 14)); if (y > 62 - (i * 7) % 16) continue; for (j = 0; j < 8; j++) q(x + j, y + j, i % 3 ? pale : dk, i % 3 ? 0.55 : 0.4); }
  if (live('hail', r[7])) for (i = 0; i < 54; i++) { u = t * (0.95 + (i % 5) * 0.06) + (i * 0.618034) % 1; l = fl(u); if (!drops('hail', i, l, r[7])) continue; u -= l; x = hs(i * 1.9 + l * 3.7) * 134 - 6; y = x + 5 > 106 ? 13 + hs(i * 2.3 + l) * 5 : x + 5 > 71 ? GY - 1 : 40 + hs(i * 2.3 + l) * 20; v = 0.62; if (u < v) { a = -4 + (y + 3) * u / v; j = x + 5 * u / v; } else if (x + 5 < 71) { bar(x + 4, y, 3, 1, P.fo, 1 - (u - v) / 0.38); continue; } else { u = (u - v) / (1 - v); a = y - 1 - 7 * 4 * u * (1 - u) * (0.6 + 0.6 * hs(i)); j = x + 5 + (hs(i * 3 + l) - 0.4) * 9 * u; } bar(j, a, 2, 2, pale); }
  if (live('sleet', r[8])) for (i = 0; i < 74; i++) { v = i % 2 ? 40 : 54; u = t * v / 84 + (i * 0.618034) % 1; l = fl(u); if (!drops('sleet', i, l, r[8])) continue; y = fl((u - l) * 84) - 10; x = fl(hs(i * 1.9 + l * 3.7) * 160 - 32 + (y + 10) * 0.4); if (y > 61 - (i * 7) % 16) continue; if (i % 2) { q(x, y, pale, 0.9); q(x + 1, y, pale, 0.9); q(x + 1, y + 1, pale, 0.7); } else for (j = 0; j < 4; j++) q(x + fl(j * 0.5), y + j, pale, 0.55); }
  if (live('snow', r[9])) for (i = 0; i < 80; i++) { v = 7 + i % 6; u = t * v / 74 + (i * 0.7549) % 1; l = fl(u); if (!drops('snow', i, l, r[9])) continue; y = (u - l) * 74 - 4; x = hs(i * 1.9 + l * 3.7) * 134 - 6 + Math.sin(t * 0.7 + i) * 2.4 + y * 0.06; if (y > 62 - (i * 7) % 16) continue; if (i % 5 < 2) bar(x, y, 2, 2, pale); else q(x, y, pale, 0.95); }
}
function banks(near) { var a = w[4], c = mx(P.s3, P.s2, near ? 0.25 : 0.1), hi = mx(c, WHITE, 0.25 * wd + 0.08), B = near ? [[20, 45, 84, 4, 2.4], [120, 53, 104, 5, 1.7], [70, 38, 46, 3, 2.9]] : [[10, 27, 80, 4, 0.9], [96, 31, 90, 5, 0.7], [150, 20, 60, 3, 1.1]], i, b, X, x, y, u, h; if (a < 0.02) return; for (i = 0; i < 3; i++) { b = B[i]; X = mod(b[0] + t * b[4] + 110, 250) - 110; for (x = Math.max(0, fl(X)); x < Math.min(W, X + b[2]); x++) { u = (x - X) / b[2]; h = b[3] * Math.min(1, Math.min(u, 1 - u) * 5) + 0.8 * Math.sin(x * 0.11 + i * 2); for (y = 0; y < h; y++) q(x, b[1] + y - h * 0.4, y < 1 ? hi : c, (near && x > 74 ? 0.5 : 0.74) * a); } } }
/* the fog lies on the sea and breathes: its top rises and sinks against the cliff */
function fogsea() {
  var a = w[4], x, y, v, n, yl, c = mx(P.s3, P.s2, 0.2), d = mx(c, WHITE, 0.22 * wd + 0.06), e; if (a < 0.02) return;
  for (x = 0; x < W; x++) { yl = 45 + 9 * (noise((x - t * 1.6) / 24, t * 0.03) - 0.5) + 5 * (noise((x - t * 2.6) / 9, 4) - 0.5) + 2.4 * Math.sin(t * 0.23); for (y = HZ; y < H; y++) { v = y < yl - 3 ? 0.28 : y < yl ? 0.55 : y < yl + 2 ? 0.8 : 0.9; v *= a; e = y >= yl && y < yl + 1.6 ? d : c; n = (y * W + x) * 3; fb[n] += (e[0] - fb[n]) * v; fb[n + 1] += (e[1] - fb[n + 1]) * v; fb[n + 2] += (e[2] - fb[n + 2]) * v; } }
}
/* shadows of the clouds slide over water, rock and turf */
var SV = new Float32Array(2048);
function shade(a) { var x, y, v, n, k; for (k = 0; k < 2048; k++) SV[k] = sm(Math.sin((k / 10 - 20 - s.cs) * TAU / 112), -0.05, 0.25) * a; for (y = GY; y < H; y++) for (x = 0; x < W; x++) { if (y < HZ && x < 72) continue; n = y * W + x; v = SV[fl(200 + 10 * x + 14 * (y - 30) + WOB[n])]; if (v < 0.01) continue; n *= 3; fb[n] *= 1 - v * 1.05; fb[n + 1] *= 1 - v * 0.95; fb[n + 2] *= 1 - v * 0.7; } }

function one(n) { var r = new Float64Array(12); r[n] = 1; return r; }
var E = 1e-9; /* fractions from the start, so the state keeps one shape */
/* a world just opened is already settled */
function setup(c, lampOn) {
  var i, k = SHIP[T3].charAt(pg), n = PAD.length;
  s = c.st.pnc = { v: one(pg), g: one(pg), r: one(pg), mv: one(pg), hv: new Float64Array(3), kd: pg, th: T3, tk: 99 + E, ck: 99 + E, t: E, bt: E, wr: 0, bow: E, nos: E, sun: (T3 === 0 ? 24 : T3 === 1 ? 35 : 54) + E, moon: (T3 === 2 ? MY : -14) + E, lamp: lampOn + E, lit: (T3 || pg > 3 && pg < 7 ? 1 : 0) + E, smk: (SMK[pg] || T3 ? 1 : 0) + E, sh: (pg === 11 ? 1 : 0) + E, wet: WETS[pg] + E, sn: (pg === 9 ? 1 : 0) + E, ice: (pg === 8 ? 1 : 0) + E, pile: (pg === 7 ? 0.9 : 0) + E, load: (pg === 9 ? 1 : pg === 8 ? 0.7 : 0) + E, A: AMP[pg] + E, W: WIND[pg] + E, fw: FALL[pg] + E, fz1: (pg === 9 ? 1 : pg === 8 ? 0.4 : 0) + E, td: TIDE[pg] + E, q: 0.2 + E, wn: 3, sx: 12.8 + E, bq: 3 + E, bn: 0, cx: 8 + E, cs: 60 + E, fa: E, tl: 0.6 + E, tf: 0.9 + E, glw: E, B: { on: k === '.' ? 0 : 1, k: k, w: E, x: 14 + E }, ps: new Float64Array(n), pd: new Float64Array(n), pv: new Float64Array(n), shw: 5 + E, shn: 0, fallS: null, DF: {}, LV: {}, now: 0, pk: '', pp: null };
  s.hv[T3] = 1; for (i = 0; i < n; i++) s.ps[i] = pg === 9 ? 1 : E;
}
var SMK = [0, 0, 0, 1, 1, 1, 0, 0, 1, 1, 0, 0], PGS = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
/* weights of weather and hour, colours of this frame, slow states of the place */
function mixing(h) {
  var u = [], id = '', z, i, j, a, e, c0, c1, c2; for (z = 0; z < 3; z++) if (h[z] > 0) for (i = 0; i < 12; i++) if (w[i] > 0) { a = h[z] * w[i]; u.push(a, PAL[z][i]); id += z + ',' + i + ',' + a + ';'; }
  if (s.pk === id) { P = s.pp; return; } P = {}; for (j = 0; j < PN.length; j++) { c0 = c1 = c2 = 1e-7; for (i = 0; i < u.length; i += 2) { a = u[i]; e = u[i + 1][j]; c0 += e[0] * a; c1 += e[1] * a; c2 += e[2] * a; } P[PN[j]] = [c0, c1, c2]; } s.pk = id; s.pp = P;
}
function ease(lampOn) {
  var late = s.tk > 5 ? 0.09 : 0; go('wet', WETS[pg], late); go('sn', pg === 9 ? 1 : 0, late); go('ice', pg === 8 ? 1 : 0, late); go('pile', pg === 7 ? 1 : 0, late); go('fz1', pg === 9 ? 1 : pg === 8 ? 0.4 : 0, late * 0.8); go('load', pg === 9 ? 1 : pg === 8 ? 0.7 : pg === 6 ? 0.4 : pg === 5 ? 0.2 : 0, 0.08);
  go('W', WIND[pg], 0.1); go('A', AMP[pg], 1.2); go('fw', FALL[pg], s.tk > 4 ? 0.45 : 0); go('td', TIDE[pg], 0.25); go('lamp', lampOn, 0.4); go('lit', T3 || pg > 3 && pg < 7 ? 1 : 0, 0.25); go('smk', SMK[pg] || T3 && pg !== 11 ? 1 : 0, 0.12); go('sh', pg === 11 ? 1 : 0, 0.3);
  s.cx += dt * (0.7 + 5 * s.W * s.W); s.cs += dt * 6.5; Q0 = by(PER); s.tl = 0.66 - 0.012 * s.A; s.tf = 1.12 - 0.034 * s.A - 0.12 * w[2];
  s.sun += clamp(((T3 === 0 ? 24 : T3 === 1 ? 35 : 54) - s.sun) * 0.5, -3, 3) * dt; s.moon += clamp(((T3 === 2 ? MY : -14) - s.moon) * 0.5, -5, 5) * dt;
  if (!s.sfr) s.sfr = STORMF.make({ id: 'pinecliff', x0: 0, x1: 128, y1: HZ, top: 2, base: 27, ground: HZ, size: 'wide', free: [6, 44], light: -1, from: -1, levels: 5, haze: 0, tint: 0.4 }); STORMF.step(s.sfr, 1 - sl(10), t); s.fa = s.sfr.on ? s.sfr.flash : 1e-9;
}
W3.add({ id: 'pinecliff', name: 'Pine Cliff', how: 'A huge gnarled pine leans out over the sea from red-gold cliffs with an arch, a cave and a thin waterfall; far below, each swell runs along the foot, climbs the rock and drains off it in white threads, and a blowhole spouts from the shelf. Wind frays the fall and carries it back up the cliff, frost turns it to ice, fog fills the sea to the foot of the arch, storm waves burst up to the roots. A junk or the ferry passes behind the stacks; at dusk the tea house and a far lighthouse light their lamps',
  ev: [{ id: 'geese', mean: 900, dur: 12, ok: function (z) { return z.day && !z.storm && !z.rain; }, draw: function (e) { for (var i = 0; i < 5; i++) ebird(Math.round(-6 + e.p * 150 - Math.abs(i - 2) * 6), Math.round(24 - e.p * 6 + (i - 2) * 3), Math.floor(e.tt * 2 + i * 0.6) % 2, '#38508c', 1); } }],
  draw: function (c, o) {
    var k = wk(c, o), i, a, h, lampOn;
    pg = PGS[o.page]; s = c.st.pnc; dt = k.dt;
    if (pg === undefined) pg = o.wx === 'storm' ? 11 : o.wx === 'rain' ? 5 : o.wx === 'snow' ? 9 : o.wind >= (s && s.kd === 2 ? 16 : 20) ? 2 : o.wx === 'cloudy' ? 3 : 0;
    T3 = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0; lampOn = T3 || pg > 3 && pg !== 7 && pg !== 9 && pg !== 10 ? 1 : 0;
    if (!s) setup(c, lampOn);
    s.t += dt; s.now++; t = s.t;
    if (s.kd !== pg) { s.wr = pg < 2 && (s.kd >= 5 && s.kd <= 8 || s.wr) ? 1 : 0; s.tk = E; if (s.kd > 1 || pg > 1) s.bt = E; } if (s.kd !== pg || s.th !== T3) s.ck = E; s.tk += dt; s.ck += dt; s.bt += dt; s.kd = pg; s.th = T3;
    for (i = 0; i < 12; i++) { s.v[i] += ((i === pg ? 1 : 0) - s.v[i]) * (1 - Math.exp(-dt * 0.27)); s.g[i] += (s.v[i] - s.g[i]) * (1 - Math.exp(-dt * 0.4)); s.mv[i] = clamp(s.mv[i] + (i === pg ? dt : -dt) / 9, 0, 1); s.r[i] = clamp(s.r[i] + (i === pg ? (s.tk > 3 ? dt / 8 : 0) : -dt / 8), 0, 1); }
    w = share(s.v); r = s.r; for (i = 0; i < 3; i++) s.hv[i] = clamp(s.hv[i] + (i === T3 ? dt : -dt) / 10, 0, 1); h = share(s.hv); wd = h[0]; wu = h[1]; wn = h[2];
    mixing(h); ik = P.ik; low = P.lo; snow = P.sn; fo = P.fo; fs = P.fs; GL = [];
    sunV = wu * by([1, 0.8, 1, 0.12, 0.5, 0.03, 0, 1, 0, 0.55, 0.5, 0.2]); moonV = wn * by([1, 0.9, 0.95, 0, 0.35, 0, 0, 1, 0, 0.4, 0.15, 0]);
    dark = wu * by([0.3, 0.28, 0.3, 0.28, 0.2, 0.26, 0.26, 0.26, 0.24, 0.16, 0.26, 0.34]) + wn * by([0.3, 0.3, 0.3, 0.32, 0.28, 0.3, 0.3, 0.24, 0.3, 0.22, 0.17, 0.34]) + wd * by([0, 0, 0, 0.04, 0.12, 0.05, 0.06, 0, 0.06, 0, 0, 0.1]);
    s.glw = wn * w[3]; ease(lampOn); clock();
    bg = rows([[0, P.s0], [12, P.s1], [24, P.s2], [36, P.s3]]); sea = rows([[36, P.w0], [47, P.w1], [62, P.w2]]); tones();
    skyFill(); heavens(); banks(0); islands(); water(); ship(); stacks();
    cliff(); pours(); stream(); wash(); spout(); fogsea(); banks(1); shed(); tree(); house(); needles();
    a = w[1] * (0.4 * wd + 0.36 * wn + 0.3 * wu); if (a > 0.02) shade(a);
    for (i = 0; i < GL.length; i++) glo(GL[i][0], GL[i][1], GL[i][2], GL[i][3], GL[i][4]);
    fall();
  } });
})(Math);
