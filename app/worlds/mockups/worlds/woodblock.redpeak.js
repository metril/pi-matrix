/* Red Peak: one colossal red volcano over a lake that holds it upside down. Nobody is here; cloud, light, snow and rain work on the mountain, and wind breaks its picture in the water. */
(function (Math) {
var W = 128, H = 64, N = W * H, PI = Math.PI, TAU = PI * 2, fl = Math.floor, rn = Math.round;
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function sm(p, a, b) { var t = clamp((p - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }
function hs(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mx(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
function mod(a, b) { return ((a % b) + b) % b; }
function bell(u, c, r) { u = (u - c) / r; return Math.exp(-u * u); }
var NH = new Float32Array(4096); (function () { for (var i = 0; i < 4096; i++) NH[i] = hs(i); })();
function noise(x, y) { var i = fl(x), j = fl(y), u = x - i, v = y - j, n = i + j * 57, a, b; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); a = NH[n & 4095]; b = NH[(n + 57) & 4095]; a += (NH[(n + 1) & 4095] - a) * u; b += (NH[(n + 58) & 4095] - b) * u; return a + (b - a) * v; }

/* figures are cut on a small block of their own first, so each gets one clean contour */
var TB = new Float32Array(N * 3), TM = new Uint8Array(N), ton = 0, bx0, bx1, by0, by1;
function q(x, y, c, a) {
  x = fl(x); y = fl(y); if (x < 0 || y < 0 || x >= W || y >= H) return; var n = y * W + x, i = n * 3, d = fb;
  if (ton) { d = TB; if (!TM[n]) { if (a < 1) return; TM[n] = 1; if (x < bx0) bx0 = x; if (x > bx1) bx1 = x; if (y < by0) by0 = y; if (y > by1) by1 = y; } }
  if (a === undefined || a >= 1) { d[i] = c[0]; d[i + 1] = c[1]; d[i + 2] = c[2]; } else if (a > 0) { d[i] += (c[0] - d[i]) * a; d[i + 1] += (c[1] - d[i + 1]) * a; d[i + 2] += (c[2] - d[i + 2]) * a; }
}
function bar(x, y, w, h, c, a) { x = rn(x); y = rn(y); w = rn(w); for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) q(x + i, y + j, c, a); }
function ln(x0, y0, x1, y1, c, a) { x0 = rn(x0); y0 = rn(y0); x1 = rn(x1); y1 = rn(y1); var n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0)), i; for (i = 0; i <= n; i++) q(rn(lerp(x0, x1, n ? i / n : 0)), rn(lerp(y0, y1, n ? i / n : 0)), c, a); }
function dsc(cx, cy, r, c, a) { for (var y = Math.ceil(cy - r); y <= cy + r; y++) { var h = Math.sqrt(Math.max(0, r * r - (y - cy) * (y - cy))); for (var x = Math.ceil(cx - h); x <= cx + h; x++) q(x, y, c, a); } }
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
var FLY = [['...w....', '...ww...', '...www..', 'kwwwwwww', '..ww....'], ['........', '........', '..kww...', 'kwwwwwww', '..www...'], ['........', '........', 'kwwwwwww', '..www...', '..kw....']];
var HL = {}; function hl(n) { var v = HL[n]; return v === undefined ? (HL[n] = hs(n)) : v; }
var MAT = cols({ w: '#fcf8f0', s: '#f8c49c', h: '#282440', y: '#f4d078', k: '#30203c', r: '#e04838', T: '#d08c58', D: '#8c4c48' }), FIRE = [255, 160, 70], LAMP = [255, 214, 120], WHITE = [255, 255, 255];
var WXN = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };

/* ---- the prints. One row per weather: clear partly windy cloudy fog rain downpour hail sleet snow lightning storm.
   sky at y 0 12 24 36 | rock at the top, middle, foot, in shade | snow lit, shaded | wood far, near | meadow | thatch, under | timber, inside | ink, low light | water deep, light ---- */
var PN = 's0 s1 s2 s3 m0 m1 m2 mk sn ss f0 f1 g t0 t1 w0 w1 ik lo wa wb'.split(' ');
var PAL = [[
 '37b 6ad bde fec|a34 e54 f96 826|fff aad|5a8 387|7b6|fc7 c85|d96 746|237 ffb|26a 8cd',
 '18c 4be 9de dfe|c43 e64 f95 547|fff bcf|4b7 296|8c5|fd8 c95|da6 657|236 ffb|17a 6ce',
 '37b 7bc dda fd8|b43 d64 e96 735|fff ccd|8a6 577|ac6|fc7 b74|c85 645|336 fe9|268 8cc',
 '99a aab ccc ddc|756 a77 b99 657|eee bbc|798 577|897|ca7 966|a87 656|346 fec|688 acc',
 'bcd cdd eee eed|a56 b78 ccc 868|fff dce|abb 9aa|aba|dc9 ba8|ba9 878|457 fed|bcd eee',
 '456 689 9ab bcb|656 867 a99 546|dde aab|587 466|687|c96 855|a76 545|235 fea|467 9bb',
 '566 677 899 9aa|655 755 977 444|dee abb|476 355|576|a85 745|865 434|234 fda|587 acb',
 '23a 47c 9cf eff|837 b57 d88 536|fff bcf|489 367|7a7|fd8 b76|d96 647|126 ffd|139 6bf',
 '778 889 aaa bba|667 878 a99 556|ddd aab|677 566|787|b97 865|976 545|335 fdb|667 aab',
 '79b 9bd bde eee|67a 89b abd 579|fff bce|8ab 579|8a9|da7 965|b87 656|236 fec|468 9bd',
 '57d 9ae edc fea|735 a45 c76 524|ffe cbe|467 346|687|da7 856|a76 535|125 ffb|44a aae',
 '345 456 678 dc8|535 745 966 424|ccd 99b|355 244|465|a85 635|854 424|123 fd7|245 799'
], [
 '346 769 fb6 fc7|914 d33 f64 437|fdb a8a|456 335|565|e95 844|b64 423|213 fc6|336 f96',
 '258 59a cca fca|735 b55 e85 347|fed 8ab|466 245|576|e96 855|b65 434|124 fc8|147 8bb',
 '526 a34 e64 fa5|613 923 c43 413|fcb 957|534 323|744|f84 833|b43 412|212 fb5|414 e75',
 '445 566 788 c97|535 745 967 424|bbc 88a|456 344|565|b86 745|865 434|223 fa6|345 a98',
 'a89 cab ecb fdb|935 c56 d99 757|fed dab|b99 a88|ba9|da8 a77|b87 756|435 feb|b9a fdc',
 '246 368 587 bc8|446 657 877 335|ccc 89a|355 244|465|b85 644|854 323|123 fc7|245 8a8',
 '336 447 669 98a|435 646 868 325|bbd 88a|345 234|455|a76 535|745 323|112 fb7|346 88a',
 '226 54a c9b fd9|836 b57 d88 426|fed 99d|447 336|666|ea6 745|b66 434|113 fe9|338 c9b',
 '445 556 877 b98|546 757 977 435|cbb 889|455 344|666|a86 645|865 434|223 fb7|445 a98',
 '359 78b dab fcb|858 c8a eaa 648|fde 99c|669 447|99a|d96 745|a66 434|124 fca|458 dac',
 '325 647 b66 fa6|524 835 b55 313|dbc 879|434 323|655|c75 534|844 312|112 fc8|425 c77',
 '224 335 557 d85|424 634 855 213|aab 779|234 123|344|965 424|743 312|012 fb6|234 778'
], [
 '025 148 36a 7ad|536 748 96a 225|def 78b|247 135|356|a86 546|865 435|013 ffd|026 48b',
 '034 157 479 8ba|446 658 87a 235|dee 7ab|256 134|365|986 446|765 334|012 ffd|035 589',
 '215 428 75a bad|537 749 95b 315|eef 98c|336 225|447|a86 546|755 424|103 fef|216 86b',
 '223 334 456 678|535 646 767 424|aab 778|344 233|454|976 645|a64 433|012 fb6|234 567',
 '345 467 799 9ab|547 769 99b 436|dee 8ab|578 467|577|a97 767|876 545|123 fed|468 9ab',
 '124 246 478 799|446 657 879 334|abc 78a|245 134|354|a74 534|953 323|012 fb6|134 578',
 '233 344 566 788|445 656 877 334|9ab 778|244 133|344|975 434|853 323|012 fb6|244 688',
 '126 249 58c ace|548 76a a8c 337|fff 89d|348 236|467|b96 546|865 435|013 ffe|138 6ae',
 '223 335 557 777|446 657 868 334|aab 778|345 234|455|975 434|854 323|012 fb6|334 778',
 '236 459 78b acd|458 56a 79c 347|def 89c|56a 348|67a|b86 546|965 435|013 fda|247 79c',
 '214 427 859 e99|425 636 959 315|dce 87b|336 224|446|a75 535|854 324|102 fca|315 96a',
 '123 234 356 8a8|424 535 757 313|99b 668|134 023|243|854 323|743 312|001 fb6|134 467'
]].map(function (h) { return h.map(function (l) { return l.replace(/\|/g, ' ').split(' ').map(h3); }); });
/* how much of the mountain the air takes away, at y 8 20 32 44 */
var AIR = [[0, 0, 0.04, 0.12], [0, 0, 0.04, 0.12], [0, 0, 0.06, 0.14], [0.03, 0.05, 0.08, 0.18], [0.02, 0.12, 0.8, 0.95], [0.4, 0.34, 0.3, 0.3], [0.45, 0.3, 0.2, 0.2], [0, 0, 0, 0.08], [0.4, 0.25, 0.2, 0.25], [0.08, 0.05, 0.08, 0.16], [0, 0, 0.04, 0.1], [0.12, 0.24, 0.26, 0.3]];
var WET = [0, 0, 0, 0, 0, 0.6, 1, 0, 0.3, 0, 0, 0.8], SNL = [0.24, 0.24, 0.3, 0.2, 0.26, 0.18, 0.1, 0.46, 0.66, 1.4, 0.2, 0.2], WND = [0.24, 0.34, 1, 0.16, 0.05, 0.26, 0.3, 0.42, 0.34, 0.12, 0.06, 1.2],
  MIR = [0.84, 0.74, 0.16, 0.8, 0.7, 0.5, 0.12, 0.5, 0.45, 0.72, 0.86, 0.1], ROU = [0.12, 0.2, 1, 0.08, 0.02, 0.24, 0.6, 0.45, 0.22, 0.08, 0.03, 1.15];

/* ---- the fixed place ---- */
var SH = 43, CX = 86, SX = 27, SY = 22, MOX = 111, MOY = 13;
function lft(y) { return 82 - 90 * Math.pow(Math.max(0, y - 7) / 31, 1.35); }
function rgt(y) { return 90 + 70 * Math.pow(Math.max(0, y - 7) / 31, 1.25) - 5 * bell(y, 17, 3) + 3 * bell(y, 23, 2.4); }
var SL = new Int16Array(W), MI = [], MY9 = [], MK = [], MT = [], EDGE = [], WOOD = [], GR = new Float32Array(N), NZ = new Float32Array(N), WN = new Float32Array(256 * 64), GUL = [], HS = [], CLOUD = [], x9;
(function () {
  var x, y, i, k, u, f, L, R, h, rt, a, b, G = [-1.02, -0.74, -0.5, -0.3, -0.1, 0.14, 0.38, 0.6, 0.82, 1.02], z;
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) { NZ[y * W + x] = clamp(0.5 + (noise(x / 9, y / 1.7) - 0.5) * 1.15, 0.02, 0.98); GR[y * W + x] = 0.014 * Math.sin((y + 5 * noise(x / 34, y / 13)) * 2.1); }
  for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { a = noise(x / 13, y * 0.9 + 3); b = noise((x - 256) / 13, y * 0.9 + 3); u = sm(x, 200, 255); WN[y * 256 + x] = a * (1 - u) + b * u; }
  for (x = 0; x < W; x++) SL[x] = 99;
  for (y = 6; y < SH; y++) {
    L = y < 7 ? 82 : rn(lft(y)); R = y < 7 ? 84 : rn(rgt(y)); h = (y - 7) / 31;
    for (x = Math.max(0, L); x <= Math.min(W - 1, R); x++) {
      if (y < 9 && x > 84 && x < 89 - (y - 6)) continue; if (y < SL[x]) SL[x] = y;
      u = x < CX ? (x - CX) / (CX - L + 1) : (x - CX) / (R - CX + 1); u += 0.05 * (noise(x / 9 + 3, y / 5) - 0.5) * sm(h, 0.05, 0.5);
      for (i = 0; i < 8 && u > G[i + 1]; i++); f = clamp((u - G[i]) / (G[i + 1] - G[i]), 0, 1); rt = f > 0.86 - 0.44 * Math.pow(clamp(h, 0, 1), 0.8) * (0.7 + 0.5 * hs(i * 5 + 2)) && (G[i + 1] - G[i]) * (x < CX ? CX - L : R - CX) > 6.5 ? 1 : 0;
      MI.push(y * W + x); MY9.push(y); MK.push((u > 0 ? 2 : 0) + rt);
      a = Math.pow(Math.abs(2 * f - 1), 2.4); MT.push(h - 0.34 * a * (0.25 + hs(i * 3 + (f > 0.5 ? 4 : 1))) - 0.06 * noise(x / 3, y / 6));
    }
  }
  for (x = 0; x < W; x++) { y = SL[x]; EDGE.push([x, y]); a = x > 0 ? SL[x - 1] : y; b = x < W - 1 ? SL[x + 1] : y; for (i = y + 1; i < Math.max(a, b) && i < SH; i++) EDGE.push([x, i]); }
  for (k = 1; k < 9; k++) { z = []; for (y = 11; y < 38; y++) { L = lft(y); R = rgt(y); u = G[k] - 0.02; x = rn(u < 0 ? CX + u * (CX - L + 1) : CX + u * (R - CX + 1)); if (x < 0 || x >= W) break; z.push([x, y]); } GUL.push(z); }
  /* the dark belt of cypress: pointed crowns of uneven height, higher towards the right */
  for (x = -4; x < W + 6; x++) WOOD[x + 4] = 41; for (x = -4, i = 0; x < W + 6; i++) { a = 4 + 4.5 * hs(i * 2.3) + 3 * sm(x, 70, 118) - 1.6 * bell(x, 82, 12); b = 1.7 + 1.4 * hs(i * 4.1); for (k = -4; k <= 4; k++) if (x + k > -5 && x + k < W + 6) WOOD[x + k + 4] = Math.min(WOOD[x + k + 4], rn(42 - a + Math.abs(k) * a / (b + 1.2))); x += 2 + fl(3 * hs(i * 7.7)); }
  /* the hamlet: two steep thatched houses and a white storehouse on a low bank */
  function P(x, y, w, h, k) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) if (x + i >= 0) HS.push([(y + j) * W + x + i, k, x + i, y + j]); }
  function house(x0, w, yt, rh, wh) { var y, u, v, i; for (y = 0; y < rh; y++) { u = y / (rh - 1); v = rn((w * 0.3) * (1 - u)); for (i = v; i < w - v; i++) P(x0 + i, yt + y, 1, 1, y === 0 ? 'rg' : y === rh - 1 ? 't1' : i < v + 2 ? 'tl' : i > w - v - 3 - y * 0.5 ? 't2' : (i * 3 + 1) % 7 === 0 && y > 2 && y < rh - 2 ? 't3' : 't0'); } P(x0 + rn(w * 0.3) - 1, yt, w - 2 * rn(w * 0.3) + 2, 1, 'rg'); P(x0 + rn(w * 0.3), yt - 1, 2, 1, 'rg'); P(x0 + w - rn(w * 0.3) - 2, yt - 1, 2, 1, 'rg'); P(x0 + 2, yt + rh, w - 4, wh, 'wl'); P(x0 + 2, yt + rh, w - 4, 1, 'po'); P(x0 + 2, yt + rh, 1, wh, 'po'); P(x0 + w - 3, yt + rh, 1, wh, 'po'); }
  house(5, 21, 26, 9, 6); P(10, 36, 3, 3, 'W0'); P(15, 36, 3, 3, 'W1'); P(20, 36, 2, 5, 'dk'); house(28, 14, 30, 6, 5); P(32, 37, 2, 2, 'W2'); P(36, 37, 2, 2, 'W3');
  P(44, 35, 7, 6, 'pl'); P(43, 34, 9, 1, 't1'); P(44, 33, 7, 1, 'rf'); P(45, 32, 5, 1, 'rf'); P(46, 38, 3, 3, 'dk'); P(50, 35, 1, 6, 'ps');
})();

/* ---- pieces with loops of their own ---- */
var stp = 0, toneInk, toneA = 0;
function tn(c) { if (c._s !== stp) { c._s = stp; c._v = mx(c, toneInk, toneA); } return c._v; }
function spr(S, x, y, f, M) { var j, i, r, ch, n; for (j = 0; j < S.length; j++) { r = S[j]; n = r.length; for (i = 0; i < n; i++) { ch = r.charAt(f > 0 ? i : n - 1 - i); if (ch !== '.') q(x + i, y + j, tn(M[ch])); } } }
function skyFill(bg, y1) { var y, x, u, i, e, g; for (y = 0; y < y1; y++) for (u = bg[y], i = y * W * 3, e = i + W * 3, x = y * W; i < e; i += 3, x++) { g = 1 + GR[x]; fb[i] = Math.min(255, u[0] * g); fb[i + 1] = Math.min(255, u[1] * g); fb[i + 2] = Math.min(255, u[2] * g); } }
var RA = [], SA = []; (function () { for (var j = 0; j < 4; j++) { RA.push([]); SA.push([]); for (var y = 0; y < 50; y++) { RA[j].push([1e-7, 1e-7, 1e-7]); SA[j].push([1e-7, 1e-7, 1e-7]); } } })();
function peak(R, S, lvl) { var n, k, c, i, g, L = MI.length; for (n = 0; n < L; n++) { k = MK[n]; c = (MT[n] < lvl ? S : R)[k][MY9[n]]; i = MI[n]; g = 1 + GR[i]; i *= 3; fb[i] = Math.min(255, c[0] * g); fb[i + 1] = Math.min(255, c[1] * g); fb[i + 2] = Math.min(255, c[2] * g); } }
/* cloud shadow sweeping the mountain and the shore; what lies between the shadows burns red */
function dim(a, sh, c) { var x, y, v, n; for (y = 6; y < SH; y++) for (x = 0; x < W; x++) { if (y < SL[x]) continue; v = sm(Math.sin((x + y * 0.9 + 3 * NZ[(y >> 2) * W + x] - sh) * TAU / 96), -0.25, 0.12) * a; if (v < 0.01) continue; n = (y * W + x) * 3; fb[n] += (c[0] * (0.35 + fb[n] / 260) - fb[n]) * v; fb[n + 1] += (c[1] * (0.35 + fb[n + 1] / 260) - fb[n + 1]) * v; fb[n + 2] += (c[2] * (0.35 + fb[n + 2] / 260) - fb[n + 2]) * v; } }
/* a band of cloud cut from blocks: long, flat footed, stepped on top, torn at both ends. sh: shadow it drags over the slope */
function band(X, y0, L, h, c1, c2, c3, a, sd, sh, ik) {
  var x, u, e, t, b, y, k; X = rn(X); for (x = Math.max(0, X); x < Math.min(W, X + L); x++) {
    u = x - X; k = fl(u / 5 + 0.4 * hl(sd)); e = Math.min(u, L - 1 - u); t = h * (0.55 + 0.45 * hl(k * 3.7 + sd)) * Math.min(1, 0.3 + e / (L * 0.2)); b = hl(fl(u / 7) * 5.1 + sd) < 0.4 ? 1 : 0; if (e < 4) b = 0; t = Math.max(1, rn(t));
    for (y = y0 - t; y <= y0 + b; y++) q(x, y, y < y0 - t * 0.45 ? c1 : y < y0 ? c2 : c3, a);
    if (sh > 0.02) for (y = y0 + b + 1; y < y0 + b + 3 + (e > 8 ? 1 : 0); y++) if (x + 2 < W && y >= SL[x + 2] && y < SH) q(x + 2, y, ik, sh);
  }
}
/* the lake: each row looks up into the picture above the shore, twice as fast, then ripples and wind take their part */
var DXR = new Int16Array(64);
function lake(t, sc, wa, wb, mir, rou, paw, px, py, tint) {
  var j, y, x, i, a, b, sx, p, m, n, n1, sh, q0, r, g, l, u, d, k, pw, base = [0, 0, 0]; 
  for (j = 0; j < 21; j++) {
    y = SH + j; if (y >= H) break; a = Math.max(0, SH - 1 - 2 * j) * W; b = Math.max(0, SH - 2 - 2 * j) * W; u = j / 20; for (k = 0; k < 3; k++) base[k] = wb[k] + (wa[k] - wb[k]) * (0.2 + 0.8 * u);
    d = Math.sin(j * 1.9 + t * 1.3) * (0.35 + rou * 2.4) + Math.sin(j * 0.8 - t * 0.7) * rou * 1.6; sh = fl(sc * (0.6 + u) + j * 37) & 255; n1 = y * 256; q0 = Math.exp(-(y - py) * (y - py) / 9) * paw;
    for (x = 0; x < W; x++) {
      n = WN[n1 + ((x + 256 - sh) & 255)]; pw = 0; if (q0 > 0.05) { pw = (x - px) / 24; pw = q0 * Math.exp(-pw * pw); }
      sx = x + rn(d + pw * (n - 0.5) * 16); sx = sx < 0 ? 0 : sx > 127 ? 127 : sx; p = mir * (1 - 0.75 * pw) * (1 - 0.12 * u); i = (a + sx) * 3; m = (b + sx) * 3;
      r = base[0] + ((fb[i] + fb[m]) * 0.5 * tint[0] - base[0]) * p; g = base[1] + ((fb[i + 1] + fb[m + 1]) * 0.5 * tint[1] - base[1]) * p; l = base[2] + ((fb[i + 2] + fb[m + 2]) * 0.5 * tint[2] - base[2]) * p;
      k = rou * 0.28 + pw * 0.3; if (n > 0.86 - k) { r += (wb[0] - r) * 0.55; g += (wb[1] - g) * 0.55; l += (wb[2] - l) * 0.55; } else if (n < 0.1 + k * 0.7) { r += (wa[0] - r) * 0.5; g += (wa[1] - g) * 0.5; l += (wa[2] - l) * 0.5; }
      i = (y * W + x) * 3; fb[i] = r; fb[i + 1] = g; fb[i + 2] = l;
    }
  }
}
/* skins of ice and wet snow on the water, a shelf growing from the shore */
function skins(sn, ice, t, snow, ss, sl) { var x, y, n, e, sh = fl(t * 0.8) & 255; for (y = SH; y < H; y++) for (x = 0; x < W; x++) { e = SH + sn * (2 + 4 * NZ[20 * W + x]) + ice * 1.6; if (x > 92) e = y > 63 - sn * (x - 92) * 0.3 * (0.6 + NZ[30 * W + x]) ? 99 : e; if (y < e) { q(x, y, y > e - 1.2 ? ss : snow); continue; } n = WN[(((y >> 1) + 9) * 256) + ((x + 256 - sh) & 255)]; if (n < ice * 0.36 + sn * 0.16) q(x, y, n > ice * 0.36 + sn * 0.16 - 0.03 || y % 2 && n > 0.2 ? ss : ice > sn ? sl : snow, 0.94); } }
/* a whitecap: one thin lit crest line, bowed by a pixel, and broken foam streaks blown off its lee end */
function wave(x, y, w, foam, a, sd) { var i, u, n; x = rn(x); y = rn(y); w = Math.max(4, rn(w)); for (i = 0; i < w; i++) { u = i / (w - 1); q(x + i, y - (u > 0.3 && u < 0.78 ? 1 : 0), foam, a * (u < 0.3 ? 0.35 + 2 * u : 1)); } n = rn(w * 0.9); for (i = 1; i < n; i++) if (hl(fl((i + sd * 3) / 3) * 1.9 + sd) < 0.62) q(x + rn(w * 0.7) + i, y + (i > n * 0.55 ? 1 : 0), foam, a * 0.6 * (1 - i / n)); }
/* the sea of fog: long low swells, each layer paler and slower than the one before it */
function swell(y0, amp, L, sh, c1, c2, a, y1, sd) { var x, y, t; for (x = 0; x < W; x++) { t = y0 - amp * (noise((x + sh) / L, sd) + 0.35 * noise((x + sh * 1.4) / (L * 0.3), sd + 5) - 0.6); for (y = fl(t); y < y1; y++) q(x, y, y < t + 1.6 ? c1 : c2, a * (y < t ? 1 - t + y : 1)); } }
/* curtains of rain, slanting, crossing the mountain and giving it back */
var CE = new Float32Array(W + H);
function curtain(t, v, c, a, L, sl, sky) { var x, y, e, k; for (k = 0; k < W + H; k++) CE[k] = sm(noise((k - t * v) / L + 400, 4.5), 0.36, 0.66) * a; for (y = 0; y < SH - 1; y++) for (k = fl(y * sl), x = 0; x < W; x++) { e = CE[x + k]; if (y < SL[x]) e *= sky; if (e > 0.01) q(x, y, c, e); } }
/* a cloud cut in three tones between a top and a foot line */
function mass(x0, x1, top, bot, c1, c2, c3, m1, m2) { var x, y, t, b, h, p, e; for (x = Math.max(0, fl(x0)); x < Math.min(W, x1); x++) { t = top(x); b = bot(x); h = b - t; if (h < 0.6) continue; p = t + h * m1(x); e = t + h * m2(x); for (y = Math.max(0, rn(t)); y < b && y < H; y++) q(x, y, y < p ? c1 : y < e ? c2 : c3); } }
/* anything loose that hangs in the air: one body, torn edge */
function puff(x, y, rx, ry, c, a, sd) { var i, j, e; for (j = -fl(ry); j <= ry; j++) for (i = -fl(rx); i <= rx; i++) { e = i * i / (rx * rx + 0.1) + j * j / (ry * ry + 0.1); if (e < 0.6 + 0.6 * hl(fl(sd) * 7 + i * 3.1 + j * 11.3)) q(rn(x) + i, rn(y) + j, c, a); } }

W3.add({ id: 'redpeak', name: 'Red Peak', how: 'One colossal red volcano over a still lake that holds it upside down until wind breaks the picture. Clouds stream past and drag their shadows over the slope, a cap of cloud builds on the summit, steam breathes from the crater, stones and snow run down the gullies. It floats over a sea of fog, comes and goes behind curtains of rain, runs with streams, turns white to the foot, wears a torn black cloud. At last light the shadow climbs it; at night the moon stands on its shoulder and a thatched hamlet lights its windows',
  ev: [{ id: 'geese', mean: 900, dur: 12, ok: function (z) { return z.day && !z.storm && !z.rain; }, draw: function (e) { for (var i = 0; i < 5; i++) ebird(Math.round(134 - e.p * 150 + Math.abs(i - 2) * 6), Math.round(17 - e.p * 6 + (i - 2) * 3), Math.floor(e.tt * 2 + i * 0.6) % 2, '#38508c', 1); } }],
  draw: function (c, o) {
    var k = wk(c, o), s = c.st.rpk, dt = k.dt, i, j, x, y, a, u, v, m, z, d, h;
    var pg = WXN[o.page]; if (pg === undefined) pg = o.wx === 'storm' ? 11 : o.wx === 'rain' ? 5 : o.wx === 'snow' ? 9 : o.wind >= (s && s.kd === 2 ? 16 : 20) ? 2 : o.wx === 'cloudy' ? 3 : 0;
    var T3 = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0;
    function one(n) { var r = new Float64Array(12); if (n >= 0) r[n] = 1; return r; }
    if (!s) {
      s = c.st.rpk = { v: one(pg), r: one(pg), sg: new Float64Array(12).fill(-1), mv: one(pg), hv: new Float64Array(3), w: new Float64Array(12), hw: new Float64Array(3), kd: pg, th: T3, tk: 99 + 1e-9, ck: 99 + 1e-9, t: 1e-9, bt: 1e-9, wr: 0, bow: 1e-9, sun: (T3 === 1 ? SY : 50) + 1e-9, moon: (T3 === 2 ? MOY : -14) + 1e-9, lamp: T3 || pg > 4 && pg !== 7 && pg !== 9 && pg !== 10 ? 1 : 1e-9, wet: WET[pg] + 1e-9, snl: SNL[pg] + 1e-9, sn: pg === 9 ? 1 : 1e-9, ice: pg === 8 ? 1 : 1e-9, pile: pg === 7 ? 0.9 : 1e-9, W: WND[pg] + 1e-9, rou: ROU[pg] + 1e-9, mir: MIR[pg] + 1e-9, rp: 1e-9, sc: 1e-9, rd: 1e-9, bp: 1e-9, wv: 1e-9, cx: 1e-9, cs: 40 + 1e-9, nb: 0, fz: 2 + 1e-9, f0: 9 + 1e-9, fn: 0, fa: 1e-9, now: 0, B: { on: 0, x: -20 + 1e-9, w: 7 + 1e-9 }, DF: {}, LV: {} };
      s.hv[T3] = 1;
    }
    s.t += dt; s.now++; var t = s.t;
    if (s.kd !== pg) { s.wr = s.kd >= 5 && s.kd <= 8 && pg < 2 ? 1 : s.wr && pg < 2 ? 1 : 0; s.tk = 0; s.bt = 0; } if (s.kd !== pg || s.th !== T3) s.ck = 0; s.tk += dt; s.ck += dt; s.bt += dt; s.kd = pg; s.th = T3;
    for (i = 0; i < 12; i++) { s.v[i] += ((i === pg ? 1 : 0) - s.v[i]) * (1 - Math.exp(-dt * 0.27)); s.mv[i] = clamp(s.mv[i] + (i === pg ? dt : -dt) / 9, 0, 1); s.r[i] = clamp(s.r[i] + (i === pg ? (s.tk > 3 ? dt / 8 : 0) : -dt / 8), 0, 1); }
    function share(v, w) { var z = 0, i, q; for (i = 0; i < v.length; i++) { q = v[i] < 0.005 ? 0 : v[i] * v[i] * (3 - 2 * v[i]); w[i] = q; z += q; } for (i = 0; i < v.length; i++) w[i] /= z; return w; }
    var w = share(s.v, s.w), r = s.r; for (i = 0; i < 3; i++) s.hv[i] = clamp(s.hv[i] + (i === T3 ? dt : -dt) / 10, 0, 1);
    var hw = share(s.hv, s.hw), wd = hw[0], wu = hw[1], wn = hw[2];
    function by(A) { for (var z = 0, i = 0; i < 12; i++) z += A[i] * w[i]; return z; }
    function go(key, to, sp) { s[key] += clamp(to - s[key], -sp * dt, sp * dt); return s[key]; }
    function sl(i) { var e = sm(s.mv[i], 0, 1); if (e < 0.01) s.sg[i] = -1; else if (e > 0.99) s.sg[i] = 1; return s.sg[i] * (1 - e); }
    var P = {}, c0, c1, c2; for (j = 0; j < PN.length; j++) { c0 = 1e-7; c1 = 1e-7; c2 = 1e-7; for (h = 0; h < 3; h++) if (hw[h] > 0) for (i = 0; i < 12; i++) if (w[i] > 0) { a = hw[h] * w[i]; u = PAL[h][i][j]; c0 += u[0] * a; c1 += u[1] * a; c2 += u[2] * a; } P[PN[j]] = [c0, c1, c2]; }
    var ik = P.ik, low = P.lo, snow = P.sn;
    var sunV = wu * by([1, 0.95, 1, 0.15, 0.6, 0, 0, 1, 0, 0.55, 0.6, 0.25]), moonV = wn * by([1, 0.95, 0.95, 0, 0.6, 0, 0, 1, 0, 0.4, 0.5, 0]);
    var sunD = wu * by([1, 0.95, 1, 0, 0.6, 0, 0, 1, 0, 0, 0.6, 0]), moonD = wn * by([1, 0.95, 0.95, 0, 0.6, 0, 0, 1, 0, 0, 0.5, 0]);
    var dark = wu * by([0.3, 0.26, 0.32, 0.26, 0.2, 0.26, 0.28, 0.28, 0.26, 0.2, 0.36, 0.34]) + wn * by([0.3, 0.3, 0.32, 0.34, 0.3, 0.3, 0.32, 0.24, 0.32, 0.24, 0.36, 0.36]);
    go('wet', WET[pg], s.tk > 5 ? 0.09 : 0); go('snl', SNL[pg], s.tk > 4 ? 0.085 : 0); go('sn', pg === 9 ? 1 : 0, s.tk > 5 ? 0.09 : 0); go('ice', pg === 8 ? 1 : 0, s.tk > 5 ? 0.09 : 0); go('pile', pg === 7 ? 1 : 0, s.tk > 5 ? 0.09 : 0);
    go('W', WND[pg], 0.09); go('rou', ROU[pg], 0.09); go('mir', MIR[pg], 0.08); go('lamp', T3 || pg > 4 && pg !== 7 && pg !== 9 && pg !== 10 ? 1 : 0, 0.1);
    s.cx += dt * (3.4 + 9 * s.W * s.W); s.cs += dt * 6.5; s.rp += dt * (0.8 + 3 * s.rou); s.sc += dt * (0.8 + 3 * s.rou) * (1.2 + 7 * s.rou); s.rd += dt * (1 + 2.5 * Math.min(1.1, s.W)); s.bp += dt * (1 + 1.4 * s.rou); s.wv += dt * (1 + 0.3 * w[11]);
    if (T3 === 1 || wu > 0.02) s.sun += clamp(((T3 === 1 ? SY : 50) - s.sun) * 0.5, -6, 6) * dt; s.moon += clamp(((T3 === 2 ? MOY : -14) - s.moon) * 0.5, -5, 5) * dt;
    var bg = rows([[0, P.s0], [12, P.s1], [24, P.s2], [36, P.s3]]), GL = [], AR = [], AK = [0, 0, 0, 0];
    for (i = 0; i < 4; i++) for (j = 0; j < 12; j++) AK[i] += AIR[j][i] * w[j]; for (y = 0; y < H; y++) AR[y] = AK[0] + (AK[1] - AK[0]) * clamp((y - 8) / 12, 0, 1) + (AK[2] - AK[1]) * clamp((y - 20) / 12, 0, 1) + (AK[3] - AK[2]) * clamp((y - 32) / 12, 0, 1);
    var sf = s.sfr || (s.sfr = STORMF.make({ id: 'redpeak', x0: 0, x1: 128, y1: SH, top: 1, base: 26, ground: SH - 4, size: 'wide', free: [2, 54], light: -1, from: -1, levels: 5, haze: 0, tint: 0.4 })); STORMF.step(sf, w[10], t); s.fa = sf.flash;
    /* the last light: its lower edge climbs the mountain and sinks again as far cloud passes the sun */
    var edge = 24 + 9 * Math.sin(t * 0.16 + 0.6);
    var wl = wd * 0.9 + wn * 0.55;

    skyFill(bg, SH); heavens(); behind(); mountain(); before(); lowland(); hamlet(); water(); boat(); cranes(); low2(); reeds(); front();

    function heavens() {
      a = wn * by([1, 0.7, 0.9, 0, 0.5, 0, 0, 0.7, 0, 0, 0.4, 0]); if (a > 0.03) for (i = 0; i < 40; i++) { x = fl(hl(i * 3.1) * 128); y = fl(hl(i * 7.7) * 30); if (y < SL[x] - 1 && (x - MOX) * (x - MOX) + (y - MOY) * (y - MOY) > 90) q(x, y, snow, a * (0.35 + 0.4 * hl(i)) * (0.85 + 0.15 * Math.sin(t * 0.7 + i * 2))); }
      if ((sunV * (1 - sm(w[10], 0, 0.5))) > 0.02 && s.sun < 48) { glo(SX, s.sun, 38, low, 0.5 * Math.min(1, (sunV * (1 - sm(w[10], 0, 0.5))) * 1.3)); a = Math.min(1, (sunD * (1 - sm(w[10], 0, 0.5))) * 1.3); dsc(SX, rn(s.sun), 7.4, mx(low, [255, 120, 50], 0.35), 0.55 * a); dsc(SX, rn(s.sun), 5.6, mx(low, [255, 250, 226], 0.6), a); }
      if ((moonV * (1 - sm(w[10], 0, 0.5))) > 0.02 && s.moon > -8) { y = rn(s.moon); glo(MOX, y, 26, P.s3, 0.5 * (moonV * (1 - sm(w[10], 0, 0.5)))); dsc(MOX, y, 5.8, [250, 244, 222], Math.min(1, (moonD * (1 - sm(w[10], 0, 0.5))) * 1.6)); bar(MOX - 3, y - 3, 3, 1, [220, 214, 202], (moonD * (1 - sm(w[10], 0, 0.5)))); bar(MOX - 4, y - 2, 2, 2, [224, 218, 206], (moonD * (1 - sm(w[10], 0, 0.5)))); bar(MOX + 2, y, 2, 2, [224, 218, 206], (moonD * (1 - sm(w[10], 0, 0.5)))); }
    }
    function streak(X, y, L, c, a, h) { var x, u, th; for (x = Math.max(0, fl(X)); x < Math.min(W, X + L); x++) { u = (x - X) / L; th = (h || 2) * Math.pow(Math.sin(u * PI), 0.5) + 0.5 * Math.sin(u * 9 + y); for (var j = 0; j < th; j++) q(x, y + j, c, a); } }
    function lid(a, d, c) { for (x = 0; x < W; x++) { u = d + 2 * Math.sin(x * 0.035 + s.cx * 0.03) + 0.9 * Math.sin(x * 0.09); for (y = 0; y < u + 6; y++) q(x, y, c, (y < u ? 0.7 : y < u + 3 ? 0.4 : 0.18) * a); } }
    function behind() {
      var lt = mx(mx(snow, P.s3, 0.15), low, 0.4 * wu), md = mx(mx(snow, P.s1, 0.3), low, 0.35 * wu), sh = mx(mx(snow, P.s1, 0.55), low, 0.3 * wu), X;
      a = w[0]; if (a > 0.02) { band(mod(s.cx * 0.5 + 20, 220) - 60, 21, 46, 3, lt, md, sh, a, 3, 0, ik); band(mod(s.cx * 0.4 + 128, 220) - 60, 13, 40, 3, lt, md, sh, a, 8, 0, ik); }
      a = w[2]; if (a > 0.02) for (i = 0; i < 3; i++) streak(mod(i * 74 + s.cx * (1.1 + i * 0.15), 210) - 60, [22, 13, 27][i], 44 + i * 6, lt, 0.85 * a, 1 + i % 2);
      a = w[3]; if (a > 0.02) { lid(a, 5, P.s0); if (wu > 0.02) for (y = 0; y < 4; y++) bar(0, 27 + y, 26 - y * 3, 1, mx(low, [255, 110, 60], 0.3), 0.85 * a * wu); }
      a = w[9]; if (a > 0.02) { streak(mod(90 + s.cx * 0.3, 230) - 90, 5, 86, P.s0, 0.4 * a, 3); streak(mod(200 + s.cx * 0.3, 230) - 90, 15, 70, P.s0, 0.3 * a, 2); }
      a = Math.max(w[5], 0.8 * w[6], 0.6 * w[8]); if (a > 0.02) lid(a, 6, mx(P.s0, ik, 0.25));
      a = sl(1); if (Math.abs(a) < 0.99) heap(a); a = sl(7); if (Math.abs(a) < 0.99) shower(Math.abs(a)); if (s.sfr.on) thunder();
      a = sl(11); if (Math.abs(a) < 0.99) { z = mx(P.s3, [255, 214, 120], 0.5 * wd); for (x = 0; x < 72; x++) for (y = 6; y < SH; y++) q(x, y, mx(P.s2, z, sm(y, 14, 26)), (1 - Math.abs(a)) * sm(72 - x, 0, 40) * sm(y, 7, 19)); }
    }
    /* partly: a fair cloud, flat footed, sailing slowly behind the left flank */
    function heap(a) { var X = mod(8 + s.cx * 0.12 + 60, 210) - 60 + a * 70, l = mx(snow, low, 0.3 * wu), m1 = mx(mx(snow, P.s1, 0.3), low, 0.25 * wu), d1 = mx(mx(snow, P.s1, 0.6), low, 0.3 * wu), T = [2, 3, 3, 5, 6, 6, 8, 9, 9, 8, 6, 7, 7, 5, 3, 3, 2, 1]; mass(X, X + 40, function (x) { return 27 - T[clamp(fl((x - X) / 2.3), 0, 17)]; }, function () { return 28; }, l, m1, d1, function (x) { return 0.5 + 0.2 * hl(fl((x - X) / 4) + 60); }, function () { return 0.84; }); }
    /* hail: a lone shower cloud beyond the right shoulder, its white shaft falling behind the slope */
    function shower(a) {
      var X = 94 + a * 46, l = mx(snow, low, 0.35 * wu), m1 = mx(l, P.s1, 0.4), d1 = mx(l, P.s0, 0.72), T = [2, 4, 5, 5, 8, 9, 11, 11, 10, 12, 13, 13, 11, 12, 9, 9, 8, 8];
      for (x = Math.max(0, rn(X + 3)); x < W; x++) for (y = 14; y < 30; y++) if (y <= SL[x]) { m = mod(fl(x - X + y * 0.4), 4); q(x, y, m === 0 ? l : d1, m === 0 ? 0.6 : 0.4); }
      mass(X, X + 40, function (x) { return 15 - T[clamp(fl((x - X) / 2.1), 0, 17)]; }, function (x) { return 16 - (x - X < 4 ? 1 : 0); }, l, m1, d1, function (x) { return 0.42 + 0.22 * hl(fl((x - X) / 4) + 80); }, function () { return 0.8; });
    }
    function thunder() {
      var n1 = mx(mx(snow, P.s2, 0.1 + 0.26 * wn), low, 0.42 * wu), dk = mx(P.s0, [70 + 22 * wd, 50 + 56 * wd, 116 + 68 * wd], 0.82), cool; if (wn > 0.3) dk = mx(dk, ik, 0.3 * wn); cool = mx(dk, n1, 0.55);
      STORMF.draw(s.sfr, fb, W, H, [wd, wu, wn], [P.s0, P.s2], [mx(dk, ik, 0.12), mx(cool, dk, 0.55), mx(cool, dk, 0.08), mx(n1, cool, 0.52), n1], null);
    }
    function mountain() {
      var n, q0, lit, sA = [[0, 0.5, 0.2, 0.72], [0.1, 0.5, 0.5, 0.85], [0.5, 0.85, 0, 0.55]], gl = [1, 0.4, 0.3, 0], base = rows([[8, P.m0], [22, P.m1], [40, P.m2]]), e;
      for (j = 0; j < 4; j++) { a = wd * sA[0][j] + wu * sA[1][j] + wn * sA[2][j]; m = j === 2 ? 0.16 * moonV : 0; for (y = 6; y < SH; y++) { e = 1 - sm(y, edge - 2, edge + 3); lit = gl[j] * sunV * e; q0 = AR[y]; h = Math.min(1, a + wu * 0.34 * (1 - e) * by([1, 0.7, 0.8, 0.2, 0, 0, 0, 0.7, 0, 0.6, 0.5, 0])); for (i = 0; i < 3; i++) { u = base[y][i]; u += (P.mk[i] - u) * h * 0.72; u += (low[i] - u) * lit * 0.36; u += (snow[i] - u) * m; v = snow[i]; v += (P.ss[i] - v) * h; v += (low[i] - v) * lit * 0.4; RA[j][y][i] = u + (bg[y][i] - u) * q0; SA[j][y][i] = v + (bg[y][i] - v) * q0; } } }
      peak(RA, SA, s.snl);
      var El = [], Er = []; for (y = 6; y < SH; y++) { u = mx(ik, bg[y], Math.min(1, AR[y] * 1.1)); El[y] = sunV > 0.05 ? mx(u, low, sunV * 0.8 * (1 - sm(y, edge, edge + 6) * 0.7)) : u; if (s.fa > 0.01) El[y] = mx(El[y], [255, 246, 214], s.fa); Er[y] = moonV > 0.05 ? mx(u, snow, moonV * 0.6) : u; }
      for (i = 0; i < EDGE.length; i++) { m = EDGE[i]; q(m[0], m[1], (m[0] < CX ? El : Er)[m[1]]); }
      if (r[6] > 0.02) streams(r[6]); slide(); steam();
      a = w[1] * (0.86 * wd + 0.55 * wu + 0.5 * wn); if (a > 0.02) dim(a, s.cs, mx(P.mk, ik, 0.12));
    }
    /* downpour: every gully runs white, wider towards the foot */
    function streams(a) { var i, j, m, y, u, v, cc; for (i = 0; i < 8; i++) { m = GUL[i]; v = m.length * sm(a, i * 0.05, 0.6 + i * 0.05); for (j = i % 3 * 2; j < v; j++) { y = m[j][1]; u = 0.72 + 0.28 * Math.sin(y * 1.1 - t * 9 + i * 2); cc = mx(snow, bg[y], AR[y] * 0.7); q(m[j][0], y, cc, u); if (y > 19) q(m[j][0] + 1, y, cc, u * 0.85); if (y > 29) q(m[j][0] - 1, y, cc, u * 0.7); } } }
    /* now and then something lets go high in a gully: stones and red dust, or in the cold a slab of snow */
    function slide() {
      var n = fl(t / 17), p = t - n * 17 - 4, g = GUL[[2, 6, 3, 5, 4, 7, 3][n % 7]], cold = Math.min(1, s.sn + s.ice + s.pile * 0.8), i, u, j, a, cc, big = 1 + cold * 0.7; if (p < 0 || p > 12 || !g.length) return; a = 1 - Math.max(w[6], 0.8 * w[4], 0.5 * w[5], w[11]); if (a < 0.05) return;
      cc = mx(mx(P.m2, snow, 0.58), snow, cold); if (wu > 0) cc = mx(cc, low, 0.3 * wu);
      for (i = 0; i < 22; i++) { u = p - i * 0.24; if (u < 0) break; j = fl(9 - 6 * cold + u * u * 1.6 + u * 1.4); v = clamp((g.length + 7 - j) / 8, 0, 1); j = Math.min(g.length - 1, j); h = clamp(1 - (p - 6.5 - i * 0.07) / 4.5, 0, 1) * Math.min(1, u * 2) * v; if (h < 0.02) continue; puff(g[j][0] + (hl(i * 3.3 + n) - 0.5) * (1 + j * 0.16), g[j][1] - 0.5 - Math.min(2, u * 0.3), (cold > 0.5 ? 0.9 + j * 0.09 : 0.5 + j * 0.06) * big, 0.6 + j * 0.03 * big, i % 3 || cold < 0.5 ? cc : mx(cc, P.mk, 0.22), a * h * (0.5 + 0.35 * cold), i); }
      if (cold < 0.5) for (i = 0; i < 3; i++) { u = p + 0.5 - i * 0.22; j = fl(10 + u * u * 1.7 + u * 1.6); if (u > 0 && j < g.length) q(g[j][0] + i % 3 - 1, g[j][1] + (fl(u * 5 + i) % 3 === 0 ? -1 : 0), mx(P.mk, ik, 0.3), a); }
    }
    /* the crater breathes: steam wells up, leans over and tears off downwind; a gale pulls it into a long banner of snow */
    function steam() {
      var L = 15 + 26 * Math.min(1, s.W), i, j, u, b, y, th, cc = mx(mx(snow, P.s2, 0.12), low, 0.4 * wu), a = (1 - Math.max(w[4] * 0.2, w[1] * 0.9, w[11] * 0.7, w[5] * 0.5, w[6] * 0.7)) * (1 - sm(w[2], 0, 0.7));
      if (w[2] > 0.02) plume(sm(w[2], 0, 0.9), cc); if (a < 0.03) return;
      for (i = 0; i < L; i++) { u = i / L; b = 0.5 + 0.5 * Math.sin((t - i / (3 + 9 * s.W)) * TAU / 11); b = 0.16 + 1.05 * b * b; y = 7 - 6 * (1 - Math.exp(-u * 2.6)); th = (2.2 + 4.4 * Math.pow(u, 0.7)) * b; if (th < 0.5) continue; for (j = 0; j < th; j++) { if (u > 0.45 && hl(fl((i - t * 6) / 2) * 3 + j * 7) < (u - 0.45) * 1.3) continue; q(84.5 + i, y - th * 0.5 + j, j > th * 0.62 && th > 2 ? mx(cc, P.s1, 0.3) : cc, a * (1 - 0.6 * u * u)); } }
    }
    /* the gale draws snow off the summit: a body that narrows to a thread, and thin slanting streaks combed out of it */
    function plume(a, cc) {
      var L = 40 * a, i, j, m, u, y, th, p, n, x, v; function mid(u) { return 7.4 + 3.4 * u + 1.1 * Math.sin(u * 8.8 - t * 3) * u; }
      for (i = 0; i < L * 0.62; i++) { u = i / L; th = 1.2 + 3 * Math.sin(Math.min(1, u / 0.62) * PI) * (0.8 + 0.25 * Math.sin(i * 0.2 - t * 2.4)); y = mid(u) - th * 0.5; for (j = 0; j < th; j++) q(84.5 + i, y + j, j > th * 0.62 && th > 2 ? mx(cc, P.s1, 0.26) : cc, a * (1 - 0.7 * u)); }
      for (i = 0; i < 9; i++) { p = mod(t * 0.42 + i * 0.382, 1); n = 6 + 5 * hl(i * 3.7); u = 0.28 + 0.5 * p; x = 84.5 + L * u; y = mid(u) + ((i * 5) % 9 - 4) * (0.3 + 0.75 * p); v = a * Math.sin(p * PI) * 0.8; for (m = 0; m < n; m++) q(x + m, y + m * 0.24, cc, v * (1 - 0.85 * m / n)); }
    }
    function before() {
      var lt = mx(mx(snow, P.s3, 0.1), low, 0.34 * wu), md = mx(mx(snow, P.s1, 0.24), low, 0.32 * wu), sh = mx(mx(snow, P.s1, 0.5), low, 0.36 * wu), X, L = 0.3 * (wd + 0.7 * wu + 0.6 * wn);
      /* clear: long bands stream across the face and drag their shadows over it */
      a = w[0]; if (a > 0.02) { band(mod(s.cx * 0.9 + 78, 250) - 76, 24, 66, 4, lt, md, sh, a, 11, L * a, ik); band(mod(s.cx * 0.9 + 206, 250) - 76, 21, 44, 3, lt, md, sh, a, 14, L * a, ik); band(mod(s.cx * 1.25 + 10, 236) - 82, 33, 74, 4, lt, md, sh, a, 21, L * a, ik); band(mod(s.cx * 1.25 + 142, 236) - 82, 32, 52, 3, lt, md, sh, a, 27, L * a, ik); }
      /* windy: torn rags racing over the shoulder */
      a = w[2]; if (a > 0.02) for (i = 0; i < 4; i++) band(mod(s.cx * (1.5 + i * 0.13) + i * 53, 210) - 50, [30, 21, 35, 26][i], [26, 18, 34, 15][i], 2, lt, md, md, a, 31 + i * 4, 0.6 * L * a, ik);
      /* cloudy: grey sheets lying round its shoulders, hardly moving */
      a = w[3]; if (a > 0.02) { u = mx(P.s3, snow, 0.25); v = mx(P.s2, P.s3, 0.5); band(mod(s.cx * 0.55 + 40, 270) - 110, 18, 108, 4, u, v, P.s2, a, 41, 0.12 * a, ik); band(mod(s.cx * 0.55 + 168, 270) - 110, 20, 90, 3, u, v, P.s2, a, 44, 0.12 * a, ik); band(mod(s.cx * 0.8 + 96, 260) - 100, 31, 96, 4, u, v, P.s2, a, 47, 0.12 * a, ik); band(mod(s.cx * 0.8 + 226, 260) - 100, 30, 70, 3, u, v, P.s2, a, 52, 0.12 * a, ik); }
      a = w[9]; if (a > 0.02) band(mod(s.cx * 0.7 + 30, 250) - 100, 30, 84, 3, mx(P.s3, snow, 0.5), P.s3, P.s2, a, 61, 0.14 * a, ik);
      a = w[10]; if (a > 0.02) band(mod(s.cx * 0.45 + 160, 220) - 60, 34, 50, 2, lt, md, sh, a, 66, 0.2 * a, ik);
      a = sl(1); if (Math.abs(a) < 0.99) cap(a, mx(snow, low, 0.24 * wu), mx(mx(snow, P.s1, 0.24), low, 0.3 * wu), mx(mx(snow, P.s1, 0.48), low, 0.42 * wu));
      a = w[5]; if (a > 0.02) curtain(t, 6, mx(P.s1, P.s2, 0.6), 0.94 * a, 24, 0.5, 0.3);
      a = w[6]; if (a > 0.02) curtain(t, 11, mx(P.s1, P.s2, 0.7), 0.62 * a, 15, 0.15, 0.4);
      a = w[8]; if (a > 0.02) curtain(t, 5, P.s1, 0.8 * a, 34, 0.7, 0.4);
      a = w[11]; if (a > 0.02) curtain(t, 24, mx(P.s1, P.s2, 0.4), 0.6 * a, 26, 0.9, 0);
      a = sl(11); if (Math.abs(a) < 0.99) black(Math.abs(a) * 48);
      a = w[4]; if (a > 0.02) { swell(22, 9, 26, t * 2.6, mx(P.s2, snow, 0.7), mx(P.s2, P.s3, 0.35), 0.93 * a, SH, 3); swell(28, 8, 34, t * 3.6 + 40, mx(P.s3, snow, 0.7), mx(P.s2, P.s3, 0.65), 0.92 * a, SH, 13); swell(34, 6, 42, t * 4.8 + 90, mx(P.s3, snow, 0.8), P.s3, 0.9 * a, SH, 23); }
      a = s.wr && T3 === 0 && pg < 2 && s.bt > 9 && s.bt < 90 ? 1 : 0; s.bow = clamp(s.bow + (a ? dt / 6 : -dt / 10), 0, 1);
      if (s.bow > 0.001) { var RB = [[150, 110, 210], [90, 150, 230], [110, 200, 130], [250, 236, 120], [250, 180, 80], [240, 90, 80]]; for (y = 4; y < SH; y++) for (x = 56; x < W; x++) { u = Math.sqrt((x - 104) * (x - 104) + (y - 46) * (y - 46)) - 29; if (u >= 0 && u < 7.2) q(x, y, RB[Math.min(5, fl(u / 1.2))], 0.5 * sm(s.bow, 0, 1)); } }
    }
    /* partly: moist air condenses over the summit; the cap swells, sags down the slope, tears off to the right and builds again */
    function cap(a, c1, c2, c3) {
      var g = 0.5 - 0.5 * Math.cos(t * TAU / 34 + 2.6), hf = 17 + 9 * g, X = 85 - hf + a * 110, L = hf * 2 + 10 + 10 * g, up = 3.4 + 2.4 * g, dn = 4 + 5 * g;
      mass(X, X + L, function (x) { u = (x - X) / L; v = fl((x - X) / 4); return rn(8.4 + 9 * Math.pow(Math.abs(u - 0.42) / 0.58, 1.5) - up * Math.pow(Math.max(0, 1 - Math.pow(Math.abs(u - 0.42) / 0.58, 2)), 0.9) - 1.6 * hl(v * 1.7 + 5)); },
        function (x) { u = (x - X) / L; v = hl(fl((x - X) / 3) * 2.3 + 9); return rn(9 + 8 * Math.pow(Math.abs(u - 0.42) / 0.58, 1.5) + (u < 0.72 ? dn * Math.pow(Math.max(0, Math.sin(Math.min(1, u / 0.72) * PI)), 0.85) * (0.6 + 0.5 * v) : 1.6 * (1 - u) / 0.28 + v)); }, c1, c2, c3, function (x) { return 0.46 + 0.14 * hl(fl((x - X) / 5) + 30); }, function (x) { return 0.78 + 0.1 * hl(fl((x - X) / 6) + 44); });
    }
    /* storm: one black mass driven against the peak and torn on it */
    function black(up) {
      var b, c1 = mx(P.s0, ik, 0.3), c2 = mx(P.s0, P.s1, 0.9), c3 = mx(P.s1, P.s2, 0.8), VN = [], d, k1;
      for (x = 0; x < W; x++) { k1 = (x - s.cx * 0.6) / 5; b = 16 + 2 * sm(x, 20, 60) + 5 * bell(x, 108, 26) + (hl(fl(k1) & 255) - 0.5) * 4 + 5.5 * (noise((x - s.cx * 0.8) / 17, 6.5) - 0.5) + (3.4 * Math.sin(t * 0.3) - 4.5) * bell(x, 84, 13) - up; for (y = 0; y < b && y < SH; y++) { d = b - y; if (x % 2 === 0 || VN[y] === undefined) VN[y] = noise((x + y * 1.6 - s.cx * 1.1) / 30 + 300, (y - x * 0.1) / 5 + 14); v = VN[y]; q(x, y, d < 1.6 ? c2 : v < 0.42 ? c1 : v < 0.6 ? c2 : c3); } }
      a = clamp(1 - up / 30, 0, 1); for (i = 0; i < 9; i++) { u = mod(i * 0.117 * 7 + t * (0.13 + 0.02 * (i % 3)), 1); x = 64 + 70 * u; y = 21 - 8 * bell(u, 0.35, 0.3) + i % 4 * 2.6; puff(x, y, 5 + 4 * u, 1.9, i % 2 ? c2 : c1, a * 0.9 * Math.sin(u * PI), i); }
    }
    function lowland() {
      var az = by([0.04, 0.04, 0.05, 0.1, 0.72, 0.3, 0.3, 0.03, 0.2, 0.1, 0.04, 0.2]), hz = bg[36], cv = sm(s.sn, 0.1, 0.9), f0 = mx(mx(P.f0, low, 0.2 * sunV), hz, az), f1 = mx(P.f1, hz, az), ft = mx(mx(P.f0, snow, Math.max(cv, 0.55 * s.ice, 0.14)), hz, az), tp, sw = Math.max(0, s.W - 0.5) * 2.2, g, k1;
      if (sunV > 0.1) ft = mx(ft, low, 0.35 * sunV);
      for (y = 28; y < SH; y++) { g = sw > 0.05 ? rn(sw * (42 - y) / 9 * (0.6 + 0.6 * Math.sin(t * 2.2 - y * 0.1))) : 0; for (x = 0; x < W; x++) { tp = WOOD[x + 4 - Math.min(4, g)]; if (y < tp) continue; k1 = y - tp; q(x, y, k1 === 0 ? ft : k1 < 1 + 2.4 * cv && (x + y) % 3 ? ft : k1 < 3 && (x + tp) % 2 ? f0 : f1); } }
      /* the low bank, and the pale shore under the wood */
      az *= 0.6; g = mx(mx(P.g, hz, az), snow, cv); k1 = mx(mx(mx(P.g, ik, 0.25), hz, az), P.ss, cv); d = mx(mx(P.s3, P.g, 0.5), snow, cv * 0.7);
      for (x = 0; x < W; x++) if (x > 52) q(x, 42, d, 0.7); else { for (y = x > 49 ? 42 : 41; y < SH; y++) { u = y < 42 ? g : (x * 3) % 7 < 3 ? k1 : g; if (s.pile * 1.2 > hl(x * 3.3 + y * 1.7)) u = mx(snow, P.ss, 0.2); else if (s.ice * 0.7 > hl(fl(x / 3) * 1.7 + y)) u = mx(snow, P.g, 0.35); q(x, y, u); } }
      if (r[6] > 0.02) for (i = 0; i < 8; i++) { m = GUL[i]; if (!m.length) continue; x = m[m.length - 1][0]; if (x < 54 || m[m.length - 1][1] < 36) continue; v = sm(r[6], 0.5, 0.9); for (y = 37; y < SH; y++) { q(x + 1, y, snow, v * (0.7 + 0.3 * Math.sin(y * 1.2 - t * 9 + i))); q(x + 2, y, snow, v * 0.8); } }
    }
    function lampAt(i) { var a = sm(s.lamp, 0.12 + i * 0.2, 0.3 + i * 0.2); return a * (1 - wn * sm(Math.sin(t * 0.055 + i * 1.9), 0.8, 0.92)); }
    function hamlet() {
      var az = by([0, 0, 0, 0.02, 0.42, 0.14, 0.14, 0, 0.08, 0.03, 0, 0.1]), hz = bg[36], n, m, u, C1, cv = sm(s.sn, 0.1, 0.9), pa = mx(P.w1, P.w0, 0.2), Lp = [], sd = mx(P.ss, snow, 0.4), kk;
      for (i = 0; i < 4; i++) Lp[i] = lampAt(i);
      C1 = { t0: P.t0, t1: mx(P.t1, ik, 0.2), t3: mx(P.t0, P.t1, 0.35), t2: mx(P.t0, P.t1, 0.55), rg: mx(P.t1, ik, 0.3), tl: mx(P.t0, snow, 0.3), wl: P.w0, po: mx(P.w1, ik, 0.3), dk: mx(P.w1, ik, 0.45), pl: mx(snow, P.w0, 0.16 + 0.2 * wn), ps: mx(P.ss, P.w1, 0.3), rf: mx(P.w1, P.s0, 0.35) };
      if (sunV > 0.05) { C1.tl = mx(C1.tl, low, 0.7 * sunV); C1.pl = mx(C1.pl, low, 0.4 * sunV); } if (s.wet > 0.05) { C1.t0 = mx(C1.t0, P.t1, 0.3 * s.wet); C1.tl = mx(C1.tl, P.s2, 0.3 * s.wet); }
      for (i = 0; i < 4; i++) C1['W' + i] = mx(mx(pa, snow, 0.2 * wd), LAMP, Lp[i] * (1 - 0.25 * wd)); for (kk in C1) C1[kk] = mx(C1[kk], hz, kk.charAt(0) === 'W' ? az * 0.4 : az);
      sd = mx(sd, hz, az); z = mx(snow, hz, az);
      for (n = 0; n < HS.length; n++) { m = HS[n]; u = C1[m[1]]; if (m[1].charAt(0) === 't' || m[1] === 'rg' || m[1] === 'rf') { h = (m[3] - 25) / 10; if (cv > 0.02 && hl(fl(m[2] / 2) * 1.3 + m[3] * 2.9) < cv * 1.5 && m[1] !== 't1') u = m[1] === 't2' && cv > 0.6 ? sd : z; else if (s.ice > 0.02 && NZ[m[0]] < s.ice * 0.5) u = sd; else if (s.pile > 0.02 && NZ[m[0]] < s.pile * (0.3 + 0.03 * (m[3] - 25))) u = z; } n = n; q(m[2], m[3], u); }
      for (i = 0; i < 4; i++) if (Lp[i] > 0.03) GL.push([[11, 16, 33, 37][i], 38, 8, FIRE, 0.4 * Lp[i] * (1 - 0.75 * wd)]);
      if (wu + wn > 0.02) { a = 0.55 * (wu + wn); for (i = 0; i < 4; i++) bar([10, 15, 32, 36][i], 41, i < 2 ? 3 : 2, 1, FIRE, a * Lp[i]); }
      smoke(17, 25, 0, 1); smoke(37, 29, 3.1, 0.8);
      /* what runs or drips from the eaves */
      a = Math.max(r[5] * 0.8, r[8], r[11] * 0.6); if (a > 0.04) for (i = 0; i < 9; i++) { x = i < 6 ? 6 + i * 4 : 29 + (i - 6) * 5; u = (t * 0.8 + hl(i)) % 1; q(x, (i < 6 ? 35 : 36) + u * u * 6, snow, 0.9 * a); } a = r[6]; if (a > 0.04) for (x = 6; x < 42; x += 3) if (x < 26 || x > 28) for (y = x < 27 ? 35 : 36; y < 42; y++) if (mod(y - fl(t * 20) + x * 5, 7) > 1) q(x, y, snow, 0.6 * a);
    }
    function smoke(x0, y0, ph, a0) {
      var h, i, w0, X, cc = mx(mx(snow, P.s2, 0.25), low, 0.35 * wu), n = 15, W0 = s.W, a, k1; for (h = 0; h < n; h++) { k1 = h / n; X = x0 + W0 * 14 * Math.pow(k1, 0.8) * (1 + 0.5 * W0) + (0.6 + 1.2 * k1) * Math.sin(h * 0.42 - t * 1.1 + ph) + 3 * k1; w0 = 1 + 2.6 * k1; a = 0.62 * a0 * (1 - k1) * (1 - 0.6 * w[11]) * (1 - 0.5 * w[4]); y = y0 - h * (1 - 0.45 * Math.min(1, W0)); for (i = 0; i < w0; i++) if (k1 < 0.4 || hl(h * 3 + i * 7 + fl(t * 1.6 + ph)) > k1 - 0.35) q(rn(X - w0 / 2) + i, y, cc, a); }
    }
    function water() {
      var u0 = fl(t / 19), p = (t - u0 * 19) / 12, paw = p < 1 ? Math.sin(p * PI) : 0, px = -24 + p * 176, py = 49 + 8 * hl(u0 * 1.3), tint = [0.88 + 0.06 * wd, 0.92, 0.98], hi = mx(P.wb, snow, 0.5), n, m; paw *= by([1, 1, 0, 1, 0.5, 0.4, 0, 0.6, 0.3, 0.9, 1, 0]);
      lake(s.rp, s.sc, P.wa, P.wb, s.mir, s.rou, paw, px, py, tint);
      if (s.sn > 0.02 || s.ice > 0.02) skins(s.sn, s.ice, t, mx(snow, P.ss, 0.12), mx(P.ss, P.wb, 0.3), mx(snow, P.wb, 0.45));
      /* the sun's and the moon's road, lying in loose bars */
      a = Math.max(sunV * (1 - 0.4 * s.rou), moonV); if (a > 0.05) for (y = SH + 1; y < H; y++) { m = 2 + (y - SH) * (0.22 + 0.12 * s.rou); x = (wu > wn ? SX + 1 : MOX - 2) + rn(Math.sin(y * 2.3 + t * 1.4) * (1 + 1.4 * s.rou)); u = 0.5 + 0.5 * Math.sin(y * 1.7 - t * 1.1); if (u > 0.22) bar(x - m * u, y, 2 * m * u + 1, 1, wu > wn ? mx(low, WHITE, 0.25) : [240, 236, 214], (wu > wn && y > 53 ? 0.4 : 0.62) * a * u); }
      /* lit windows let down long threads of light */
      a = (wu * 0.7 + wn) * s.lamp * (1 - 0.6 * s.sn); if (a > 0.03) for (i = 0; i < 4; i++) { u = lampAt(i); for (y = SH + 1; y < SH + 9; y++) bar([10, 15, 32, 36][i] + rn(Math.sin(y * 1.7 + t * 1.6 + i) * (0.5 + s.rou)), y, i < 2 ? 3 : 2, 1, LAMP, 0.55 * a * u * (1 - (y - SH) / 10)); }
      if (s.fa > 0.02) for (y = SH + 1; y < 58; y += 2) bar(18 + rn(3 * Math.sin(y * 2.1)), y, 12 - (y - SH) * 0.4, 1, [255, 244, 210], 0.45 * s.fa);
      a = Math.max(r[5], 0.5 * r[8]); if (a > 0.02) rings(a, hi);
      a = Math.max(r[6], 0.55 * r[11]); if (a > 0.02) splash(a, hi, r[6] > 0.02 ? 1 : 0); if (r[7] > 0.02) plop(r[7], mx(hi, WHITE, 0.5 * wd));
      a = sm(s.rou, 0.62, 1); if (a > 0.02) waves(a, hi); if (r[11] > 0.05) burst(r[11], mx(hi, snow, 0.5));
    }
    function rings(a, c) { var i, j, u, m, x, y, v; for (i = 0; i < a * 15; i++) { u = t * 0.8 + i * 0.618; m = fl(u); u -= m; x = hl(i * 7.31 + (m & 63) * 2.17) * 126; y = 45 + hl(i * 3.77 + (m & 63) * 5.13) * 17; v = 1 + u * (2 + (y - 43) * 0.16); for (j = 0; j < 12; j++) q(x + Math.cos(j * 0.524) * v, y + Math.sin(j * 0.524) * v * 0.32, c, 0.75 * (1 - u)); } }
    function splash(a, c, foam) { var i, u, m, x, y, v; for (i = 0; i < a * 46; i++) { u = t * 1.6 + i * 0.618; m = fl(u); u -= m; if (u > 0.6) continue; m &= 63; x = rn(hl(i * 7.31 + m * 2.17) * 126); y = rn(45 + hl(i * 3.77 + m * 5.13) * 17); v = u < 0.3 ? 1 : 2; q(x - v, y - v, c, 0.85); q(x + v, y - v, c, 0.85); bar(x - 1, y, 3, 1, c, 0.55); } if (foam) for (i = 0; i < 8; i++) { m = GUL[i]; if (!m.length) continue; x = m[m.length - 1][0] + 1; if (x < 54 || m[m.length - 1][1] < 36) continue; for (y = 0; y < 5; y++) { v = 2 + y * 1.4; bar(x - v + rn(Math.sin(t * 2 + y * 1.8 + i)), SH + y, v * 2 - (y > 2 ? 3 : 0), 1, c, r[6] * (0.9 - y * 0.15)); } } }
    function plop(a, c) { var i, u, m, x, y; for (i = 0; i < a * 26; i++) { u = t * 1.1 + i * 0.618; m = fl(u); u -= m; m &= 63; x = rn(hl(i * 5.31 + m * 2.17) * 126); y = rn(46 + hl(i * 3.77 + m * 5.13) * 16); if (u < 0.4) { j = u < 0.2 ? 3 : 2; bar(x, y - j, 1, j, c); q(x - 1, y - 1, c, 0.7); q(x + 1, y - 1, c, 0.7); } else { j = 1 + fl((u - 0.4) * 5); q(x - j, y, c, 1 - u); q(x + j, y, c, 1 - u); bar(x - j + 1, y + 1, j * 2 - 1, 1, c, 0.7 * (1 - u)); } } }
    function waves(a, foam) { var i, y, u, h, f = mx(foam, WHITE, 0.4 * wd); for (i = 0; i < 16; i++) { u = ((i * 7) % 16 + 0.5) / 16; y = 46 + u * 16; h = a * (0.5 + 0.5 * Math.sin(t * 0.7 + i * 2.4)) * (i < 10 ? 1 : w[11]); if (h < 0.12) continue; wave(mod(i * 57 + s.wv * 12, 176) - 36, y, (7 + (10 + 6 * w[11]) * u) * (0.5 + 0.5 * h), f, Math.min(1, h * 1.6), i); } }
    /* storm: a sea breaks on the bank and jumps up in torn points */
    function burst(a, c) { var n, k1, u, i, h, x, j; for (n = 0; n < 2; n++) { u = t * 0.24 + n * 0.5; k1 = fl(u); u = (u - k1) * 4.2; if (u > 1.6) continue; x = 6 + 38 * hl((k1 & 63) * 3.3 + n); for (i = -4; i < 5; i++) { h = a * (8 - Math.abs(i) * 1.2) * (0.5 + 0.6 * hl(i * 2.7 + k1 % 7)) * Math.sin(Math.min(1, u / 1.6) * PI); for (j = 0; j < h; j++) q(x + i * (0.7 + 0.35 * u) + (j / 4) * i * 0.35 + j * 0.25, 44 - j, c, j > h - 2 ? 0.7 : 0.95); } bar(x - 6, 44, 13, 1, c, a * Math.max(0, 1 - u * 0.5)); } }
    function boat() {
      var up = -rn(s.wet * 1.2), b = Math.sin(s.bp) * (0.5 + 0.8 * Math.min(1, s.rou)), y0 = 46 + up + rn(b), az = by([0, 0, 0, 0.02, 0.4, 0.12, 0.14, 0, 0.08, 0.03, 0, 0.1]), n, tl = s.rou > 0.6 ? Math.sin(t * 1.9) : 0, cv = s.sn; stp++; toneInk = mx(mx(ik, P.mk, 0.4), bg[36], az); toneA = clamp(dark + az * 0.8, 0, 0.8);
      /* the jetty stands; a high lake covers its posts */
      for (n = 0; n < 3; n++) bar(41 + n * 5, 44, 1, 3 - rn(s.wet * 1.5), tn(MAT.D)); bar(39, 43, 14, 1, cv > 0.4 || s.pile > 0.5 ? snow : tn(MAT.T)); bar(39, 44, 14, 1, tn(MAT.D));
      cutOn(); for (n = 0; n < 12; n++) { d = rn(tl * (n - 6) * 0.16); x = 55 + n; y = y0 + d; q(x, y - (n < 1 || n > 10 ? 2 : n < 3 || n > 9 ? 1 : 0), cv > 0.4 && n > 0 && n < 11 ? snow : tn(MAT.y)); if (n > 0 && n < 11) q(x, y + 1 - (n < 3 || n > 9 ? 1 : 0), tn(MAT.T)); if (n > 1 && n < 10) q(x, y + 1, tn(MAT.D)); } bar(59, y0 - 1 + rn(tl * -0.3), 1, 1, tn(MAT.T)); bar(62, y0 - 1, 1, 1, tn(MAT.T)); cutOff(toneInk, 0.55, low, sunV * 0.5, -1);
      ln(52, 43, 55, y0 - 2, tn(MAT.D)); bar(56, y0 + 2, 10, 1, mx(P.wa, ik, 0.3), 0.6);
    }
    /* two white cranes cross the red face now and then, one a little behind and above */
    function cranes() {
      var b = s.B, on = pg === 0 || pg === 1 || pg === 3 || pg === 9 || pg === 4 && T3 < 2, i, x, y, S; if (T3 === 2) on = pg === 0; if (!b.on) { b.w -= dt; if (!on || b.w > 0) return; b.on = 1; b.x = -18 + 1e-9; } b.x += dt * (on ? 7.5 : 14); if (b.x > 172) { b.on = 0; b.w = 24 + 9 * hs(fl(t)); return; }
      for (i = 0; i < 2; i++) { x = 132 - b.x + i * 15; y = 29 - b.x * 0.09 - i * 4 + 1.2 * Math.sin(t * 0.8 + i * 2); S = FLY[[0, 1, 2, 1][fl(t * (3.1 + i * 0.35) + i * 1.4) % 4]]; stp++; toneInk = mx(ik, P.mk, 0.35); toneA = clamp(dark * 0.8 + 0.5 * w[4], 0, 0.8); cutOn(); spr(S, rn(x), rn(y), -1, MAT); cutOff(ik, 0, low, sunV * 0.5, -1); }
    }
    /* nearest: a tuft of plume grass on the near bank */
    function reeds() {
      var L, k1, k2, RD = [[114, 21, 1], [118, 29, -1], [122, 24, 2], [110, 14, -2], [125, 33, -2], [105, 9, -1]], n, u, b, gr = mx(mx(P.g, P.f1, 0.45), P.s3, 0.25 * w[4]), c2 = mx(mx(P.t0, snow, 0.55), low, 0.35 * wu), c3 = mx(c2, P.t1, 0.4), W0 = Math.min(1.1, s.W), hv = s.sn * 0.7 + s.ice * 0.4 + 0.35 * r[6], cv = s.sn;
      for (x = 96; x < W; x++) { b = 63.4 - 4.6 * sm(x, 96, 124) - (hl(fl(x / 3) * 1.3) < 0.4 ? 1 : 0); for (y = rn(b); y < H; y++) q(x, y, y < b + 0.8 ? mx(gr, snow, Math.max(cv, 0.7 * s.ice, 0.12)) : mx(mx(gr, ik, 0.18), snow, cv * 0.8)); }
      k1 = mx(gr, ik, 0.28); k2 = mx(mx(gr, P.s3, 0.22), low, 0.3 * sunV);
      for (n = 0; n < 13; n++) { L = 9 + 9 * hl(n * 3.3); d = (n * 5 % 13) / 6 - 1.1; b = d * 5 + W0 * 7 + Math.sin(s.rd - n * 0.5) * (0.4 + 1.8 * W0); for (j = 0; j < L; j++) { u = j / L; x = 102 + n * 2.1 + b * u * u; y = 62 - j + (Math.abs(b) * 0.4 + hv * 4) * u * u; q(rn(x), rn(y), n % 3 === 1 ? k2 : n % 3 ? gr : k1); if (u < 0.45) q(rn(x) + 1, rn(y), n % 3 === 1 ? gr : k1); } if (cv > 0.5 && n % 2) bar(x - 1, y, 2, 1, snow); }
      for (n = 0; n < 5; n++) { b = 1.5 + RD[n][2] * 0.4 + W0 * 6 + Math.sin(s.rd - n * 0.6) * (0.5 + 2.2 * W0) + hv * 5; if (RD[n][0] > 120) b *= 0.4; for (j = 0; j <= RD[n][1]; j++) { u = j / RD[n][1]; x = RD[n][0] - 5 + b * u * u; y = 61 - j + hv * 4 * u * u; if (u < 0.66) q(rn(x), rn(y), n % 2 ? gr : k2); else { v = (u - 0.66) / 0.34; m = v < 0.5 ? 1 + v * 4 : 3.4 * (1 - v) + 0.8; x += v * v * (2 + 3 * W0); y += v * v * 3; for (i = 0; i < m; i++) q(rn(x) + i, rn(y), i > m * 0.55 ? c3 : cv > 0.5 || s.ice > 0.7 ? snow : c2); } } }
    }
    function front() {
      for (i = 0; i < GL.length; i++) glo(GL[i][0], GL[i][1], GL[i][2], GL[i][3], GL[i][4]);
      fall();
    }
    function low2() { a = w[4]; if (a < 0.02) return; v = mx(P.s3, snow, 0.4); u = 0.5 + 0.5 * Math.sin(t * 0.3); swell(41 + 3 * u, 6, 38, t * 6 + 20, v, P.s3, (0.5 + 0.14 * u) * a, 51, 33); swell(56, 5, 50, t * 7.5 + 70, v, P.s3, 0.5 * a, H, 43); }
    function drops(id, i, lap, qn) { var a = s.DF[id] || (s.DF[id] = []), e = a[i]; if (!e) e = a[i] = [lap, s.tk > 50 && hs(i * 5.3 + 2) < qn]; else if (e[0] !== lap) { e[0] = lap; e[1] = hs(i * 5.3 + 2 + lap * 0.7) < qn; } if (e[1]) s.LV[id] = s.now; return e[1]; }
    function live(id, qn) { return qn > 0.01 || s.LV[id] >= s.now - 1; }
    function fall() { var pale = mx(snow, WHITE, 0.4 * wd), dk = mx(ik, P.s0, 0.4); if (live('rain', r[5])) fRain(pale, dk); if (live('pour', r[6])) fPour(pale, dk); if (live('gale', r[11])) fGale(pale, dk); if (live('hail', r[7])) fHail(pale); if (live('sleet', r[8])) fSleet(pale); if (live('snow', r[9])) fSnow(pale); }
    function fRain(pale, dk) { var i, j, v, u, l, x, y; for (i = 0; i < 80; i++) { v = i % 2 ? 70 : 58; u = t * v / 86 + (i * 0.618034) % 1; l = fl(u); if (!drops('rain', i, l, r[5])) continue; y = fl((u - l) * 86) - 14; x = fl(hs(i * 1.9 + l * 3.7) * 150 - 22 + (y + 14) * 0.26); if (y > 60 - (i * 7) % 15) continue; for (j = 0; j < 8; j++) q(x + fl(j * 0.26), y + j, i % 2 ? pale : dk, i % 2 ? 0.55 : 0.42); } }
    function fPour(pale, dk) { var i, j, v, u, l, x, y; for (i = 0; i < 118; i++) { v = i % 3 ? 104 : 84; u = t * v / 90 + (i * 0.618034) % 1; l = fl(u); if (!drops('pour', i, l, r[6])) continue; y = fl((u - l) * 90) - 14; x = fl(hs(i * 1.9 + l * 3.7) * W); for (j = 0; j < (i % 3 ? 12 : 8); j++) if (y + j < 62 - (i * 5) % 16) q(x, y + j, i % 3 ? pale : dk, i % 3 ? 0.46 : 0.3); } }
    function fGale(pale, dk) { var i, j, v, u, l, x, y; for (i = 0; i < 100; i++) { v = i % 3 ? 92 : 76; u = t * v / 88 + (i * 0.618034) % 1; l = fl(u); if (!drops('gale', i, l, r[11])) continue; y = fl((u - l) * 88) - 14; x = fl(hs(i * 1.9 + l * 3.7) * 210 - 82 + (y + 14)); if (y > 60 - (i * 7) % 14) continue; for (j = 0; j < 8; j++) q(x + j, y + j, i % 3 ? pale : dk, i % 3 ? 0.5 : 0.4); } }
    function fHail(pale) { var i, u, l, x, y, v, a, j; for (i = 0; i < 48; i++) { u = t * (0.95 + (i % 5) * 0.06) + (i * 0.618034) % 1; l = fl(u); if (!drops('hail', i, l, r[7])) continue; u -= l; x = hs(i * 1.9 + l * 3.7) * 134 - 6; a = hs(i * 2.3 + l); v = 0.62; y = x > 3 && x < 21 ? 28 : x > 24 && x < 40 ? 32 : x < 48 ? 43 : 46 + a * 15; if (u < v) bar(x + 5 * u / v, -4 + (y + 3) * u / v, 2, 2, pale); else if (x < 48) { u = (u - v) / (1 - v); bar(x + 5 + (a - 0.4) * 9 * u, y - 1 - 20 * u * (1 - u) * (0.6 + 0.6 * a), 2, 2, pale); } } }
    function fSleet(pale) { var i, j, v, u, l, x, y; for (i = 0; i < 74; i++) { v = i % 2 ? 40 : 54; u = t * v / 84 + (i * 0.618034) % 1; l = fl(u); if (!drops('sleet', i, l, r[8])) continue; y = fl((u - l) * 84) - 10; x = fl(hs(i * 1.9 + l * 3.7) * 160 - 32 + (y + 10) * 0.4); if (y > 60 - (i * 7) % 15) continue; if (i % 2) { q(x, y, pale, 0.9); q(x + 1, y, pale, 0.9); q(x + 1, y + 1, pale, 0.7); } else for (j = 0; j < 4; j++) q(x + fl(j * 0.5), y + j, pale, 0.55); } }
    function fSnow(pale) { var i, v, u, l, x, y; for (i = 0; i < 76; i++) { v = 7 + i % 6; u = t * v / 74 + (i * 0.7549) % 1; l = fl(u); if (!drops('snow', i, l, r[9])) continue; y = (u - l) * 74 - 4; x = hs(i * 1.9 + l * 3.7) * 134 - 6 + Math.sin(t * 0.7 + i) * 2.4 + y * 0.06; if (y > 61 - (i * 7) % 15) continue; if (i % 5 < 2) bar(x, y, 2, 2, pale); else q(x, y, pale, 0.95); } }
  } });
})(Math);
