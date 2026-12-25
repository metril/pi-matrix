/* Koi Pond: we lean over a clear garden pond. Four great koi and a young one glide over pebbles, under lily pads and through the mirrored sky; every drop, leap and willow tip sends real rings across the mirror. Behind: a pavilion with paper windows, a willow, a small fall, stepping stones. Nobody is here. */
(function (Math) {
var W = 128, H = 64, PI = Math.PI, TAU = PI * 2, fl = Math.floor, rn = Math.round, F;
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function sm(p, a, b) { var t = clamp((p - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }
function hs(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mx(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
function mod(a, b) { return ((a % b) + b) % b; }
function q(x, y, c, a) { x = fl(x); y = fl(y); if (x < 0 || y < 0 || x >= W || y >= H) return; var i = (y * W + x) * 3; if (a === undefined || a >= 1) { F[i] = c[0]; F[i + 1] = c[1]; F[i + 2] = c[2]; } else if (a > 0) { F[i] += (c[0] - F[i]) * a; F[i + 1] += (c[1] - F[i + 1]) * a; F[i + 2] += (c[2] - F[i + 2]) * a; } }
function bar(x, y, w, h, c, a) { x = rn(x); y = rn(y); for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) q(x + i, y + j, c, a); }
function ln(x0, y0, x1, y1, c, a) { x0 = rn(x0); y0 = rn(y0); x1 = rn(x1); y1 = rn(y1); var n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0)), i; for (i = 0; i <= n; i++) q(rn(lerp(x0, x1, n ? i / n : 0)), rn(lerp(y0, y1, n ? i / n : 0)), c, a); }
function spans(p, fn) {
  var y, i, j, n = p.length, xs, a, b, x, y0 = 99, y1 = -99;
  for (i = 0; i < n; i++) { y0 = Math.min(y0, p[i][1]); y1 = Math.max(y1, p[i][1]); }
  for (y = Math.max(0, fl(y0)); y < Math.min(H, Math.ceil(y1)); y++) { xs = []; for (i = 0, j = n - 1; i < n; j = i++) { a = p[i]; b = p[j]; if ((a[1] > y + 0.5) !== (b[1] > y + 0.5)) xs.push(a[0] + (y + 0.5 - a[1]) * (b[0] - a[0]) / (b[1] - a[1])); } xs.sort(function (m, k) { return m - k; }); for (i = 0; i + 1 < xs.length; i += 2) for (x = rn(xs[i]), b = rn(xs[i + 1]); x < b; x++) if (x >= 0 && x < W) fn(x, y); }
}
function poly(p, c, a) { spans(p, function (x, y) { q(x, y, c, a); }); }
var GM = {};
function glo(cx, cy, r, c, a) {
  cx = rn(cx); cy = rn(cy); var g = GM[r], n = 2 * r + 1, x, y, d, i; if (a <= 0.01) return;
  if (!g) { g = GM[r] = new Float32Array(n * n); for (y = -r; y <= r; y++) for (x = -r; x <= r; x++) { d = Math.max(0, 1 - Math.sqrt(x * x + y * y) / r); g[(y + r) * n + x + r] = d * d * (1.6 - 0.6 * d); } }
  for (y = Math.max(0, cy - r); y <= Math.min(H - 1, cy + r); y++) for (x = Math.max(0, cx - r); x <= Math.min(W - 1, cx + r); x++) { d = g[(y - cy + r) * n + x - cx + r] * a; if (!d) continue; i = (y * W + x) * 3; F[i] += c[0] * d * (1 - F[i] / 255); F[i + 1] += c[1] * d * (1 - F[i + 1] / 255); F[i + 2] += c[2] * d * (1 - F[i + 2] / 255); }
}
function disc(cx, cy, r, c, a) { for (var y = Math.ceil(cy - r); y <= cy + r; y++) { var h = Math.sqrt(Math.max(0, r * r - (y - cy) * (y - cy))), x = Math.ceil(cx - h); for (; x <= cx + h; x++) q(x, y, c, a); } }
function vn(x, y, s) { var a = fl(x), b = fl(y), u = x - a, v = y - b, k = s * 57.3; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); return lerp(lerp(hs(a + b * 71.7 + k), hs(a + 1 + b * 71.7 + k), u), lerp(hs(a + (b + 1) * 71.7 + k), hs(a + 1 + (b + 1) * 71.7 + k), u), v); }
function fbm(x, y, s) { return vn(x, y, s) * 0.5 + vn(x * 2.1, y * 2.1, s + 3) * 0.27 + vn(x * 4.3, y * 4.3, s + 7) * 0.15 + vn(x * 8.7, y * 8.7, s + 11) * 0.08 - 0.5; }
function rgb(o) { for (var z in o) if (typeof o[z] === 'string') o[z] = C('#' + o[z]); return o; }

/* ---- the prints. One row per weather: clear partly windy cloudy fog rain downpour hail sleet snow lightning storm.
   sky at y 0 9 18 29 | far hill, trees | water far, near | moss lit, dark | willow lit, dark | low light, white ---- */
var PAL = [[
 '6cc0d4 a4dcdc ecf0d8 fcdcbc|b0d4cc 74b4a4|84d8c8 14848c|b4e074 5cac68|d0ec78 58b06c|fff0c0 ffffff',
 '1c6cd8 4c9cec 90ccf4 d8f0f4|7cacdc 4c9898|74cce8 1070b0|a8e85c 48ac58|d4f464 50b45c|fff8d0 ffffff',
 '5c88e8 9cbcf4 e0e0f0 fce0b0|a4b4dc 749cb4|98d0dc 3484b0|dce470 88b464|f0f07c 94bc5c|fff0c0 fffcf8',
 'a8acb2 bcc0c0 d0d2cc e0dcd0|a8b4b4 84a09c|b8cac4 5c8c88|b0c494 7ca07c|c0d098 7ca47c|f4e8cc f8f8f4',
 'd8e0e0 e2e8e4 ecece2 f2ece0|d6dedc c0ccca|dee8e0 88b4b4|c4d2bc a4baa8|ccdabc a0bca8|fff8e0 fcfcf8',
 '486898 5c80a8 80a0bc acc4c8|7498ac 4c7c8c|8cb8c4 286880|7cbc84 48887c|a4d088 509080|e8e4b8 e8f4f4',
 '5c7c78 6c8c84 84a094 9cb8a8|84a098 5c8480|a0c0b4 447878|80a888 547c74|9cbc8c 5c887c|d8d8c4 e8f8ec',
 '2040b0 5080e0 98c4f8 ecf4fc|88a8e0 5880c0|b8e0f8 2064b4|a0e0ac 4ca08c|c0f0a0 4ca48c|fffce0 ffffff',
 '908c98 a29ca6 b4aeb4 c8c0bc|a09cac 84889c|b4b4c0 606888|a4aca4 788890|b4bca4 7c9090|dcd4c8 f4f4f6',
 '88acdc a8c8ec ccdff4 ecf2f8|c4d2ec 98b0d4|a0c8e4 3870a4|a4c8b8 78a09c|b8d4b0 7ca8a0|fff4e0 fcfcff',
 '2088ac 5cb4c4 b4dcd4 fcccb8|8cb8c0 54909c|a4d8d0 1c7888|bcd878 5ca474|dce87c 60ac74|fff4bc fffcf0',
 '3c4c64 54687c a4b0a0 f4e098|64788c 486478|88a4a8 305468|709c7c 44706c|90b07c 4c7c70|fcecac e8f0f0'],[
 'a83c54 d8604c f89c5c ffe08c|a05c68 643c5c|e8b488 185864|94a060 486858|ccb85c 506c58|ffd470 fff0d4',
 '14588c 4090a8 a8c8a8 ffd898|7094a4 40607c|c8d4ac 145878|90b06c 407464|ccd064 487c64|ffc06c fff4e0',
 '583880 a05880 f48858 ffcc60|84547c 583c6c|f0ac7c 34447c|b4a45c 64685c|ecc050 706c58|ffc04c ffecc8',
 '545a70 6a6c7c 8c8484 c0a088|70707c 525870|b0a098 3c5468|7c8c70 485c5c|9c9c6c 50685c|f0b870 ece0d8',
 'b49490 ccaa98 dcbca0 f0d4ac|ccaca0 b09894|e8ccac 807c84|b4ac90 8c908c|bcb490 909890|ffe4a8 fff0e0',
 '1c3c60 305c74 548488 94b89c|4c7480 2c5864|90b0a0 144858|64947000 305c5c|90ac68 38685c|f0c880 dce8e0',
 '34444c 485a5c 607470 849484|586c6c 3c5860|84988c 284c54|607c68 385854|7c8c68 3c5c54|e8c488 d4dcd8',
 '20347c 4860a8 a0a4c4 ffd890|7480b4 485090|e8cca8 244088|84a484 3c6878|b8c07c 44707c|ffdc88 fff8ec',
 '4c485c 60586a 80747c b09c90|6c6474 484860|a09490 383c58|707870 484f5c|888874 485860|f0b878 e8e4e4',
 '445ca4 8088bc ccb0c0 fcd8b4|a09cc4 7078ac|dcbcb8 305080|7c9498 506c84|a0a494 58748c|ffd8a8 f8f0f4',
 '1c3468 346888 88a890 ffd47c|48708c 2c486c|d4bc88 144060|7c9860 385c5c|b8b85c 406c5c|ffd870 fcf0d8',
 '282840 40405a 8c6860 e89c58|444458 2c3044|847868 1c3444|58745c 284850|747c58 305050|ffb054 d8dce0'],[
 '0c1858 1c3888 3868b4 80acdc|40649c 28487c|6ca4d0 103464|4c8484 285068|7cac8c 305c70|fff0c8 e8f0ff',
 '241858 40388c 6c64b4 b0acdc|605c9c 403c78|9094d0 242c68|5c8088 384470|88a0a0 40547c|fff0d8 f0ecff',
 '083850 187074 409c98 98d0bc|408888 245c68|7cc4b0 0c4c58|609c74 2c5c5c|a8c47c 346c60|fff4cc e8fcf4',
 '303444 424856 5c6470 808890|4c5666 343f50|7c8a94 284050|54745f 304c50|6c8468 345450|ffc878 d8dce0',
 '4c6078 5c748c 7c94a4 a0b8bc|7890a0 5c7488|98b4bc 446078|6c9090 4c6c7c|80a490 547880|ffecc0 e8f0f8',
 '0c1c40 183458 34607c 60909c|34587c 1c3858|609ca4 0c304c|3c7864 1c4850|608c60 245450|ffc878 c4dcec',
 '183034 2c4848 446460 6c8c80|3c5c5c 24444c|70908c 183c48|44705c 244c4c|5c885c 2c5850|ffc070 c8dcd8',
 '102068 2850b0 5c94e0 b0dcf8|5078c0 2c4894|90c8f0 144088|5ca09c 2c6080|94c494 307088|fffcdc f4faff',
 '343444 464858 5e6070 80808c|585a6c 404258|7c8090 303450|606c6c 444c5c|74806c 485864|ffbc70 dcdce8',
 '283c7c 4868a8 7c9ccc b8d0ec|88a4d4 5c7cb4|88b0dc 244c80|7090a4 4c6c90|8ca8a8 54789c|ffe4c0 f0f4ff',
 '14184c 303c84 6870b8 c8acd0|585c98 343870|a49ccc 182460|4c7874 2c4868|78a080 345870|fff4b4 ecf0ff',
 '141830 243048 4c6470 94a898|2c384c 1c283c|607c78 102838|3c6050 1c4044|587458 244844|ffb860 c0d0d8']
].map(function (h) { return h.map(function (l) { return l.replace('64947000', '649470').replace(/\|/g, ' ').split(' ').map(function (c) { return C('#' + c); }); }); });
var PN = 's0 s1 s2 s3 h1 h2 wa wb g1 g2 v1 v2 lo sn'.split(' ');
var STARS = []; (function () { for (var i = 0; i < 38; i++) STARS.push([fl(hs(i * 3.1) * 128), fl(hs(i * 7.7) * 20), hs(i * 5.5)]); })();
function mass(w, h, env, seed, fx, fy, amp) {
  var d = new Float32Array(w * h), o = { w: w, h: h, a: new Uint8Array(w * h), b: new Uint8Array(w * h) }, x, y, i, v, r;
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) d[y * w + x] = env(x, y) + amp * fbm(x * fx, y * fy, seed);
  function at(x, y) { return d[clamp(y, 0, h - 1) * w + clamp(x, 0, w - 1)]; }
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { i = y * w + x; v = d[i]; if (v <= 0) continue; r = (at(x + 1, y + 3) - at(x - 1, y - 2)) / amp; o.a[i] = 1 + clamp(fl(2.4 + r * 3.2 + Math.max(0, 0.3 - v) * 1.6 - (y / h - 0.5) * 2), 0, 4); r = (at(x, y - 2) - at(x - 1, y + 3)) / amp * (v < 0.28 ? 1 : 0.3); o.b[i] = 1 + clamp(fl(1.1 + r * 2.8 + (y / h - 0.4) * 1.8), 0, 4); }
  return o;
}
function steps(L, x) { for (var i = 0, z = 0; i < L.length; i++) z += L[i][1] * sm(x, L[i][0] - 1.6, L[i][0] + 1.6); return z; }
/* ---- fixed place: every pixel above the water gets a number once ----
   0 sky 1 far hill 2 trees 3 moss lit 4 moss dark 6 stone lit 7 stone 8 stone dark 9 recess behind the fall 10 moss on rock 11 tree shade */
var N = W * H, RG = new Uint8Array(N), SNW = new Float32Array(N), TX = new Float32Array(N), SC = new Float32Array(N), IC = new Float32Array(N), SHO = new Float32Array(W), PEB = new Uint8Array(N), SOL = new Uint8Array(N), EDG = new Float32Array(N), CRK = new Uint8Array(N), CXX = new Float32Array(H), CYY = new Float32Array(H);
/* stepping stones: middle x, y, half width, half height */
var STN = [[86, 27.5, 4, 1.3], [89, 32, 4.6, 1.6], [94, 37.4, 5.4, 2], [101, 43.8, 6.4, 2.4], [110, 51.4, 7.6, 2.9], [121, 60, 9, 3.4]];
(function () {
  var x, y, i, h1 = [], h2 = [], h3 = [], j, k, u, v, a, b, d, d2, id, z, gx, gy;
  function ip(p, x) { for (var i = 1; i < p.length; i++) if (x <= p[i][0]) return lerp(p[i - 1][1], p[i][1], sm(x, p[i - 1][0], p[i][0])); return p[p.length - 1][1]; }
  for (i = 0; i < N; i++) { x = i % W; y = fl(i / W); TX[i] = fbm(x * 0.09, y * 0.34, 21) + 0.5; SC[i] = clamp(0.5 + 1.15 * fbm(x * 0.08, y * 0.3, 31), 0.03, 0.98); SNW[i] = 2; }
  for (x = 0; x < W; x++) {
    h1.push(rn(ip([[0, 17], [24, 17], [38, 15.6], [50, 17.4], [64, 18.6], [84, 15.6], [106, 13], [128, 15]], x)));
    h2.push(rn(ip([[0, 19], [36, 19.4], [52, 18.8], [66, 20], [80, 19.6], [104, 18], [128, 18]], x) + 2.2 * (vn(x * 0.42, 1, 4) - 0.5) + 1.2 * (vn(x * 0.9, 2, 9) - 0.5)));
    h3.push(ip([[0, 21], [98, 21], [106, 23], [116, 25], [128, 25.6]], x) + 0.8 * vn(x * 0.3, 3, 8));
    SHO[x] = rn(ip([[0, 30], [24, 30], [30, 27.6], [38, 24], [48, 23], [98, 23], [106, 26], [115, 30], [128, 32]], x) + 0.9 * (vn(x * 0.35, 3, 5) - 0.5));
  }
  for (x = 0; x < W; x++) for (y = 0; y < SHO[x]; y++) {
    i = y * W + x; id = 0;
    if (y >= h1[x]) id = 1; if (y >= h2[x]) { id = 2; if (y > h2[x] + 1 + 1.6 * vn(x * 0.5, y * 0.5, 12)) id = 11; SNW[i] = y === h2[x] ? 0.4 : 0.55 + 0.4 * SC[i]; }
    if (y >= h3[x]) { id = TX[i] > 0.5 || y < h3[x] + 1 ? 3 : 4; SNW[i] = SC[i] * 0.9; if (y >= SHO[x] - (x > 104 ? 2 : 1)) { id = x < 70 ? (vn(x * 0.45, 2, 77) > 0.5 ? 7 : 4) : y === SHO[x] - 1 ? 8 : (x + 3) % 8 < 1 ? 8 : 6; SNW[i] = id === 6 ? 0.3 : 2; } }
    RG[i] = id;
  }
  /* the crag at the left with its fall: a recess between upright blocks, lit from the upper left */
  for (x = 10; x < 24; x++) for (y = 12 + rn(1.6 * vn(x * 0.6, 2, 6)); y < 31; y++) { i = y * W + x; k = y - 12; RG[i] = k < 2 ? 10 : k < 4 + 1.5 * vn(x * 0.7, 5, 7) && (x < 14 || x > 19) ? 6 : 9; if (k < 4) SNW[i] = 0.2 + 0.05 * k; }
  function block(x0, x1, y0, y1, sl) { for (var x = Math.max(0, x0); x < x1; x++) for (var y = y0 + fl((x - x0) * sl + 0.9 * vn(x * 0.5, 1, 3)); y < Math.min(y1, SHO[x]); y++) { var i = y * W + x, u = (x - x0) + (y - y0) * 0.06, top = y - y0 - (x - x0) * sl; RG[i] = top < 2 + 1.6 * vn(x * 0.6, 4, 8) ? 10 : u < 2.4 ? 6 : x > x1 - 2 ? 8 : (fl(x * 0.5 + y * 0.12) % 5 === 0 && y % 9 < 6) || (y - y0) % 11 === 9 ? 8 : 7; SNW[i] = top < 2 ? 0.2 : RG[i] === 6 ? 0.75 + 0.3 * SC[i] : 2; } }
  block(-3, 6, 8, 32, 0.08); block(5, 12, 11, 32, 0.1); block(9, 14, 22, 32, 0.1); block(22, 29, 13, 32, 0.12); block(20, 25, 23, 32, 0); block(28, 34, 19, 32, 0.18); block(33, 38, 22, 30, 0.1);
  /* wave speed grows towards the eye; walls and stones throw the rings back; the open edges swallow them */
  for (y = 0; y < H; y++) { u = 0.24 + 0.3 * clamp((y - 22) / 40, 0, 1); CXX[y] = u * u; CYY[y] = u * u * 0.24; }
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) {
    i = y * W + x; SOL[i] = y < SHO[x] - 2 || y < 21 || y > 62 || x < 1 || x > 126 ? 1 : 0; EDG[i] = Math.min(1, 0.72 + 0.07 * Math.min(x, W - 1 - x, H - 1 - y)) * 0.968;
    for (j = 0; j < STN.length; j++) { z = STN[j]; u = (x + 0.5 - z[0]) / (z[2] + 0.4); v = (y + 0.5 - z[1] - 0.6) / (z[3] + 0.6); if (u * u + v * v < 1) SOL[i] = 1; }
    /* the bottom: rounded pebbles, small far off, broad near by */
    if (y > 20) {
      u = 1.4 + (y - 21) * 0.06; a = (x - 64) / u + 60; b = 9.5 * Math.log(1 + (y - 18) * 0.42); d = d2 = 9; id = 0;
      for (gy = fl(b) - 1; gy <= fl(b) + 1; gy++) for (gx = fl(a / 1.7) - 1; gx <= fl(a / 1.7) + 1; gx++) { v = gx * 31.7 + gy * 7.3; k = (gx + 0.15 + 0.7 * hs(v)) * 1.7 - a; z = gy + 0.15 + 0.7 * hs(v + 5) - b; k = Math.sqrt(k * k * 0.5 + z * z); if (k < d) { d2 = d; d = k; id = v; } else if (k < d2) d2 = k; }
      PEB[i] = d2 - d < 0.17 ? 0 : 1 + fl(hs(id * 1.3 + 2) * 3.99);
      d = Math.max(0, y - SHO[x]) / 34; IC[i] = clamp(0.06 + d * 0.72 + 0.5 * fbm(x * 0.06, y * 0.15, 12), 0.03, 1.1); if (IC[i] > 0.86) IC[i] = 0.86 + 0.14 * hs(fl(x / 3) * 3.7 + fl(y / 2) * 9.1);
      u = (x - 18) / 15; v = (y - 32) / 6; if (u * u + v * v < 1 + 0.6 * fbm(x * 0.2, y * 0.3, 14)) IC[i] = 9;
    }
  }
  /* long cracks in the ice */
  [[40, 63, 52, 47, 47, 36, 58, 27], [52, 47, 74, 43, 88, 50, 96, 60], [0, 50, 14, 45, 30, 48, 52, 47], [74, 43, 82, 34, 78, 26, 78, 25]].forEach(function (c) { for (i = 0; i < 6; i += 2) for (j = 0; j <= 40; j++) { x = rn(lerp(c[i], c[i + 2], j / 40)); y = rn(lerp(c[i + 1], c[i + 3], j / 40) + 0.8 * Math.sin(j * 0.8)); if (y < H) CRK[y * W + x] = 1; } });
})();
/* ---- cloud masses, cut once ---- */
var CM = {
  par: mass(66, 19, function (x, y) { var t = 15 - steps([[6, 3], [15, 4], [23, 6], [38, -3], [44, 2], [52, -5], [60, -4]], x); return Math.min((y - t) / 3.6, (16.4 - y) / 1.8, x / 6, (65 - x) / 6); }, 3, 0.15, 0.22, 0.9),
  par2: mass(44, 13, function (x, y) { var t = 10 - steps([[5, 2], [12, 4], [20, -2], [27, 3], [34, -4]], x); return Math.min((y - t) / 3, (11 - y) / 1.6, x / 6, (43 - x) / 6); }, 9, 0.17, 0.26, 0.8),
  win: mass(84, 17, function (x, y) { var m = 10 - x * 0.07 + 2 * Math.sin(x * 0.11), r = 4.6 * Math.sin(PI * clamp(x / 84, 0, 1)) * (0.7 + 0.5 * vn(x * 0.13, 2, 41)); return (r - Math.abs(y - m) * (y > m ? 1.5 : 1)) / 4 - 0.1; }, 14, 0.1, 0.34, 1.2),
  clo: mass(220, 24, function (x, y) { return -0.03 + 0.17 * Math.sin(y * 0.55 + x * 0.013); }, 86, 0.018, 0.25, 1.4),
  rai: mass(220, 20, function (x, y) { return (11.5 + 2.4 * Math.sin(x * 0.043 + 2) - y) / 4.5; }, 59, 0.08, 0.19, 1.5),
  pou: mass(220, 24, function () { return 0.25; }, 63, 0.11, 0.016, 1.2),
  hai: mass(118, 21, function (x, y) { return Math.min((16 - 11 * sm(x, 40, 84) + 1.6 * Math.sin(x * 0.27) - y) / 5, (112 - x) / 14); }, 66, 0.11, 0.22, 1.3),
  sle: mass(220, 24, function (x, y) { return 0.1 + 0.2 * Math.sin(x * 0.05 + y * 0.3); }, 69, 0.05, 0.15, 1.3),
  sno: mass(220, 21, function (x, y) { return (13 + 5 * Math.sin(x * 0.03 + 3) - y) / 15; }, 73, 0.03, 0.17, 1.1),
  sto: mass(210, 24, function (x, y) { return (19 - 8 * sm(x, 58, 78) + 9 * sm(x, 104, 124) + 1.4 * Math.sin(x * 0.31) - y) / 3.6; }, 78, 0.09, 0.22, 1.5)
};
/* ---- everything below draws one frame; these names are set afresh from c.st at the top of each frame ---- */
var S, P, w, r, t, dt, pg, T3, wd, wu, wn, sunV, moonV, dark, ik, foam, GL = [], mem = {}, WIND, FL, LIT = [];
function cld(M, X, Y, A, B, ub, a, y1) {
  X = rn(X); Y = rn(Y); if (a <= 0.01) return; var w = M.w, y, x, i, j, t, u, v, k, lo = ub < 0.02, hi = ub > 0.98;
  y1 = Math.min(M.h, (y1 || 30) - Y);
  for (y = Math.max(0, -Y); y < y1; y++) for (x = Math.max(0, -X); x < w && x + X < W; x++) { i = y * w + x; if (!M.a[i]) continue; j = ((y + Y) * W + x + X) * 3; if (lo) t = A[M.a[i] - 1]; else if (hi) t = B[M.b[i] - 1]; else { u = A[M.a[i] - 1]; v = B[M.b[i] - 1]; for (k = 0; k < 3; k++) F[j + k] += (u[k] + (v[k] - u[k]) * ub - F[j + k]) * a; continue; } if (a > 0.99) { F[j] = t[0]; F[j + 1] = t[1]; F[j + 2] = t[2]; } else { F[j] += (t[0] - F[j]) * a; F[j + 1] += (t[1] - F[j + 1]) * a; F[j + 2] += (t[2] - F[j + 2]) * a; } }
}

function by(A) { for (var z = 1e-9, i = 0; i < 12; i++) z += A[i] * w[i]; return z; }
function to(key, v, sp) { S[key] += clamp(v - S[key], -sp * dt, sp * dt); return S[key]; }
function amb(x) { var a = 0, i, d; for (i = 0; i < LIT.length; i++) { d = Math.abs(x - LIT[i][0]); if (d < 18) a += LIT[i][1] * (1 - d / 18); } return Math.min(0.5, a); }
function tone(c, L) { var A = clamp(dark - (L || 0), 0, 0.8), id = c[0] * 65536 + c[1] * 256 + c[2] + '|' + rn(A * 24), m = mem[id]; return m || (mem[id] = mx(c, ik, rn(A * 24) / 24)); }
function tones(N, D) { return N.map(function (c, i) { return mx(D[i], c, wn); }); }
/* ---- sky: low sun and moon stand in the open gap between crag and pavilion ---- */
var SX = 55, SY = 15, MX = 56, MY = 8, MR = 5;
function sky() {
  var bg = S.bg, i = 0, x, y, u, i3, a, s, ST = [[0, P.s0], [8, P.s1], [15, P.s2], [22, P.s3]];
  for (y = 0; y < 34; y++) { while (i < 2 && y >= ST[i + 1][0]) i++; bg[y] = mx(ST[i][1], ST[i + 1][1], Math.min(1, (y - ST[i][0]) / (ST[i + 1][0] - ST[i][0]))); }
  for (y = 0; y < 34; y++) for (u = bg[y], i3 = y * W * 3, x = i3 + W * 3; i3 < x; i3 += 3) { F[i3] = u[0]; F[i3 + 1] = u[1]; F[i3 + 2] = u[2]; }
  a = wn * by([1, 0.8, 0.9, 0, 0, 0, 0, 0.7, 0, 0, 0.6, 0]); if (a > 0.03) for (i = 0; i < STARS.length; i++) { s = STARS[i]; if ((s[0] - MX) * (s[0] - MX) + (s[1] - MY) * (s[1] - MY) > 90) q(s[0], s[1], P.sn, a * (0.3 + 0.5 * s[2]) * (0.85 + 0.15 * Math.sin(t * 0.7 + i * 2))); }
  S.sun += clamp(([-14, SY, 34][T3] - S.sun) * 0.5, -3, 3) * dt; if (T3 === 0 && wu < 0.05) S.sun = -14; S.moon += clamp(([36, 36, MY][T3] - S.moon) * 0.5, -4, 4) * dt;
  if ((sunV * (1 - sm(w[10], 0, 0.5))) > 0.02 && S.sun < 28 && S.sun > -12) { a = Math.min(1, (sunV * (1 - sm(w[10], 0, 0.5))) * 1.3); glo(SX, S.sun, 34, P.lo, 0.42 * a); disc(SX, S.sun, 5.2, mx(P.lo, [255, 252, 232], 0.6), a); }
  if ((moonV * (1 - sm(w[10], 0, 0.5))) > 0.02 && S.moon < 30) moon(S.moon, Math.min(1, (moonV * (1 - sm(w[10], 0, 0.5))) * 1.5));
  clouds();
}
function moonC() { return mx(P.lo, [255, 254, 244], 0.6); }
function moon(cy, a) { var x, y, c = moonC(), d = mx(c, P.s2, 0.13); cy = rn(cy); glo(MX, cy, 26, mx(P.lo, P.s3, 0.5), 0.4 * a); for (y = -6; y <= 6; y++) for (x = -6; x <= 6; x++) if (x * x + y * y <= MR * MR + 1) q(MX + x, cy + y, (x + 2) * (x + 2) * 0.6 + (y + 1) * (y + 1) < 3 || (x > 0 && x < 4 && y > 0 && y < 3) ? d : c, a); }
function clouds() {
  var k0, X, i, a, D = 40 + 40 * Math.sin(S.cx * 0.011), wt = mx(P.sn, [255, 255, 255], 0.6 * wd), warm = mx(P.lo, [255, 124, 84], 0.38), A, B;
  k0 = sm(w[1], 0.02, 0.85); if (k0 > 0.01) { A = tones([mx(P.s0, P.s1, 0.7), P.s1, mx(P.s1, P.s2, 0.6), mx(P.s2, P.s3, 0.5), mx(P.s3, P.sn, 0.4)], [mx(P.s1, P.h1, 0.55), mx(P.s1, wt, 0.38), mx(P.s2, wt, 0.6), mx(wt, P.s3, 0.2), wt]); B = [mx(P.s0, P.s1, 0.35), mx(P.s1, warm, 0.35), mx(P.s2, warm, 0.6), mx(warm, P.lo, 0.5), mx(P.lo, wt, 0.45)]; X = mod(S.cx * 0.4 + 84, 204) - 72; cld(CM.par, X + (1 - k0) * 150, 0, A, B, wu, 1); X = mod(S.cx * 0.32 + 172, 204) - 60; cld(CM.par2, X - (1 - k0) * 190, 6, A, B, wu, 1); }
  k0 = sm(w[2], 0.02, 0.8); if (k0 > 0.01) { A = [mx(P.s1, wt, 0.2), mx(P.s1, wt, 0.4), mx(P.s2, wt, 0.5), mx(P.s2, wt, 0.75), mx(P.s3, wt, 0.8)]; B = [mx(P.s0, P.s1, 0.35), mx(P.s0, P.s1, 0.75), mx(P.s1, warm, 0.3), mx(P.s1, warm, 0.6), mx(P.s2, warm, 0.7)]; for (i = 0; i < 3; i++) { X = 150 - mod(S.cx * (2.6 + i * 0.4) + i * 83 + 60, 250); cld(CM.win, X + (1 - k0) * 190, [0, 6, -5][i], A, B, wu, 0.9 - 0.3 * wn); } }
  k0 = w[3]; if (k0 > 0.02) { A = [mx(P.s0, P.s1, 0.2), mx(P.s0, P.s1, 0.8), P.s1, mx(P.s1, P.s2, 0.8), mx(P.s2, P.s3, 0.8)]; B = [P.s0, mx(P.s0, P.s1, 0.7), P.s1, mx(P.s2, P.lo, 0.12), mx(P.s3, P.lo, 0.3)]; cld(CM.clo, -D, 0, A, B, wu, 0.85 * k0); if (wu > 0.02) for (i = 13; i < 19; i++) for (X = 34; X < 74; X++) q(X, i, P.lo, k0 * wu * 0.95 * sm(vn(X * 0.08, i * 0.6, 71) + 0.35 - Math.abs(i - 16) * 0.12, 0.42, 0.62) * sm(X, 34, 46)); }
  k0 = sm(w[5], 0.02, 0.85); if (k0 > 0.01) { A = [mx(P.s0, ik, 0.22), mx(P.s0, ik, 0.08), P.s0, mx(P.s0, P.s1, 0.5), P.s1]; cld(CM.rai, -D, -20 * (1 - k0), A, A, wu, 1); }
  k0 = w[6]; if (k0 > 0.02) { A = [mx(P.s0, ik, 0.16), P.s0, mx(P.s0, P.s1, 0.7), mx(P.s1, P.s2, 0.6), P.s3]; cld(CM.pou, -D, 0, A, A, wu, 0.75 * k0); }
  k0 = sm(w[7], 0.02, 0.85); if (k0 > 0.01) { a = mx(P.s0, P.h2, 0.3); A = [mx(a, ik, 0.12), a, mx(a, P.s1, 0.4), mx(P.s1, wt, 0.4), wt]; B = [mx(P.s0, ik, 0.3), P.s0, mx(P.s1, P.s0, 0.4), mx(P.s1, warm, 0.22), mx(P.s2, warm, 0.3)]; cld(CM.hai, -40 + 6 * Math.sin(S.cx * 0.02), -23 * (1 - k0), A, B, wu, 1); }
  k0 = w[8]; if (k0 > 0.02) { A = [mx(P.s0, ik, 0.12), P.s0, mx(P.s0, P.s1, 0.7), mx(P.s1, P.s2, 0.6), mx(P.s2, P.s3, 0.5)]; cld(CM.sle, -D, 0, A, A, wu, 0.75 * k0); }
  k0 = w[9]; if (k0 > 0.02) { A = [P.s0, mx(P.s0, P.s1, 0.5), P.s1, mx(P.s1, P.s2, 0.7), mx(P.s2, P.s3, 0.5)]; B = [P.s0, mx(P.s0, P.s1, 0.6), mx(P.s1, P.s2, 0.4), mx(P.s2, P.s3, 0.5), mx(P.s2, P.s3, 0.8)]; cld(CM.sno, -D, 0, A, B, wu, 0.85 * k0); }
  thunder();
  k0 = sm(w[11], 0.02, 0.9); if (k0 > 0.01) { A = [mx(P.s0, ik, 0.3), mx(P.s0, ik, 0.12), P.s0, mx(P.s0, P.s1, 0.8), mx(P.s1, P.s2, 0.8)]; B = [mx(P.s0, ik, 0.3), P.s0, mx(P.s0, P.s1, 0.5), mx(P.s0, P.s1, 0.9), mx(P.s2, P.lo, 0.3)]; cld(CM.sto, -44 + 8 * Math.sin(S.cx * 0.012), -26 * (1 - k0), A, B, wu, 1); }
  bow();
}
/* glows from inside every six seconds or so; a slanting veil of rain under its flat foot */
var THY = ['#5c70a4', '#8494c0', '#b2bedc', '#e2e8ee', '#fffaea'].map(C);
var TWX = 29, THD = ['#3a3066', '#544484', '#8a5c98', '#d0849c', '#ffc8a0'].map(C), THF = [[18, 4], [21, 11], [10, 3], [15, 9], [22, 6]];
function thunder() {
  var sf = S.sfr || (S.sfr = STORMF.make({ id: 'koipond', x0: 18, x1: 68, y1: 24, top: 1, base: 15, ground: 21, size: 'small', designs: 'AB', free: [24, 60], light: -1, from: -1, levels: 5, haze: 0, tint: 0.4 })); STORMF.step(sf, w[10], t); FL = sf.flash; if (!sf.on) return;
  var A = tones([mx(P.s0, ik, 0.4), mx(P.s0, P.s1, 0.55), mx(P.s0, P.s1, 1), mx(mx(P.s1, P.s2, 0.6), [226, 140, 190], 0.22), mx(mx(P.s2, P.sn, 0.3), [250, 170, 206], 0.3)], THY.map(function (c) { return mx(c, P.s1, 0.14); }));
  STORMF.draw(S.sfr, F, W, H, [wd, wu, wn], [P.s0, P.s2], A.map(function (c, i) { return mx(c, THD[i], wu); }), null);
}
var RB = [[240, 90, 80], [250, 180, 80], [250, 236, 120], [110, 200, 130], [90, 150, 230], [150, 110, 210]];
function bow() {
  var a = S.wr && T3 === 0 && pg < 2 && S.tk > 14 && S.tk < 95 ? 1 : 0, x, y, u; S.bow = clamp(S.bow + (a ? dt / 6 : -dt / 10), 0, 1); if (S.bow <= 0) return;
  for (y = 1; y < 23; y++) for (x = 14; x < 92; x++) { u = 34 - Math.sqrt((x - 52) * (x - 52) + (y - 36) * (y - 36)); if (u > 0 && u < 6) q(x, y, RB[fl(u)], 0.5 * sm(S.bow, 0, 1)); }
}

/* ---- land ---- */
var STL = C('#d8ccc8'), STM = C('#a89cac'), STD = C('#74708c'), COL = [];
function land() {
  var hz = by([0.1, 0.03, 0.05, 0.12, 0.72, 0.3, 0.5, 0.03, 0.35, 0.12, 0.42, 0.2]), i, id, c, i3, n = 34 * W, sn = S.sn, sl = S.slush * 0.62, pl = S.pile * 0.16, wet = S.wet, sh = mx(P.sn, P.s1, 0.24), slu = mx(P.sn, P.wb, 0.34), rl = mx(P.lo, [255, 255, 255], 0.2 * wd), rk = Math.max(0.5 * sunV, 0.35 * moonV, 0.6 * FL);
  COL[1] = mx(P.h1, S.bg[18], hz); COL[2] = mx(P.h2, S.bg[20], hz * 0.8); COL[11] = mx(mx(P.h2, P.g2, 0.5), S.bg[21], hz * 0.7); COL[3] = mx(P.g1, P.lo, 0.12 * sunV + 0.2 * FL); COL[4] = P.g2;
  c = 0.16 * wet; COL[6] = mx(mx(mx(tone(STL), P.g1, 0.12), P.wb, c), rl, rk * 0.6); COL[7] = mx(mx(tone(STM), P.g2, 0.14), P.wb, c); COL[8] = mx(mx(tone(STD), P.wb, 0.12), P.wb, c); COL[9] = mx(tone([72, 80, 116]), P.wb, 0.3); COL[10] = mx(mx(P.g1, P.g2, 0.25), rl, rk * 0.4);
  if (sn > 0.02) { COL[1] = mx(COL[1], P.sn, sn * 0.75); COL[2] = mx(COL[2], P.sn, sn * 0.25); }
  for (i = 0, i3 = 0; i < n; i++, i3 += 3) {
    id = RG[i]; if (!id) continue; c = COL[id];
    if (sn > 0.01 && SNW[i] < sn) c = SNW[i] > sn - 0.07 || (id > 2 && id < 6 && TX[i] > 0.66) ? sh : P.sn; else if (sl > 0.01 && SNW[i] < sl) c = SNW[i] > sl - 0.12 ? sh : slu; else if (pl > 0.002 && SNW[i] < 1 && id !== 2 && hs(i * 1.37) < pl) c = P.sn;
    F[i3] = c[0]; F[i3 + 1] = c[1]; F[i3 + 2] = c[2];
  }
}
function gust(x) { return clamp(Math.sin(x * 0.06 + S.gp) * 0.7 + 0.3 * Math.sin(x * 0.13 + S.gp * 1.6), 0, 1); }

/* the fall: torn strands sliding down two steps; it thins in the cold and roars in a downpour */
function fall0() {
  var fw = S.fw, x, y, u, c1 = mx(foam, [255, 255, 255], 0.4 * wd), c2 = mx(P.wa, foam, 0.35), c3 = mx(P.wa, P.wb, 0.5), hw, cx, ice = S.sn, v, k = S.fp;
  for (y = 13; y < 32; y++) {
    cx = y < 21 ? 16.6 : 17; hw = (y < 21 ? 2.4 : 3.4 + (y - 21) * 0.08) * (0.55 + 0.45 * fw); if (y === 21) hw += 0.8;
    for (x = fl(cx - hw); x <= cx + hw; x++) { if (Math.abs(x + 0.5 - cx) > hw) continue; u = vn(x * 1.3 + 3, (y - k) * 0.2 + (x % 2) * 3, 17); v = Math.abs(x + 0.5 - cx) > hw - 1 ? 0.12 : 0; q(x, y, u - v > 0.52 + 0.04 * fw ? c1 : u - v > 0.26 + 0.04 * fw ? c2 : c3); }
    if (ice > 0.1) for (x = 11; x < 23; x++) if (y < 13 + ice * (6 + 10 * hs(x * 3.3)) && (x < 15 || x > 18)) q(x, y, (x + y) % 5 ? mx(P.sn, P.wa, 0.4) : P.sn);
  }
}
function fallFoot() { var x, y, u, fw = S.fw, c1 = mx(foam, [255, 255, 255], 0.4 * wd), c2 = mx(P.wa, foam, 0.45), b = 31 - rn(S.lvl * 0.4); for (x = 7; x < 28; x++) { u = 3.4 * (0.5 + 0.5 * fw) * (1 - Math.abs(x - 17) / 10.5) * (0.5 + vn(x * 0.8, t * 3, 23)); for (y = 0; y < u; y++) q(x, b - y, y > u - 1 ? c2 : c1); if (u > 0.5 + vn(x * 0.7, t * 2, 29)) q(x, b + 1, c2); } }

/* willow on the right bank: strands hung along an arching crown, each a curve that streams with the wind; the long ones reach the water and draw rings */
var WLW = []; (function () { var i, u, x, y; var T = [[101, 3, 13, 9], [106.5, 3, 24, 6], [112, 3.4, 29, 3.5], [116.6, 2.4, 13, 2.5], [122, 3.4, 31, 3.5], [127.4, 2.6, 25, 5]]; T.forEach(function (z, m) { for (i = 0; i < 8; i++) { u = (i + 0.5) / 4 - 1; x = z[0] + u * z[1]; y = z[3] + 1.6 * u * u + (hs(i + m * 9) - 0.5) * 1.4; WLW.push([x, y, z[2] * (1 - 0.34 * u * u) * (0.84 + 0.26 * hs(i * 5.1 + m)), hs(i * 1.7 + m * 3) * 1.2 + m * 1.7, i > 5 ? 1 : i % 3 === 1 ? 0 : i % 3 === 0 ? 2 : i % 2 ? 0 : 2]); } }); for (i = 0; i < 26; i++) WLW.push([99 + i * 1.2, 8.6 - 6 * Math.sin(PI * clamp((i + 1) / 29, 0, 1)) + hs(i) * 1.5, 4 + 5 * hs(i * 3.3), hs(i) * 6, i % 2 ? 0 : 2]); WLW.sort(function (a, b) { return hs(a[0]) - hs(b[0]); }); })();
var TIP = [[104, 33.5], [109, 36], [114, 35], [120, 38], [125, 37]];
function trunk() {
  var c = mx(tone([156, 124, 140]), P.v2, 0.15), d = mx(tone([100, 84, 120]), P.v2, 0.12), l = mx(c, P.lo, 0.3 + 0.3 * FL), y, x, k;
  for (y = 5; y < 29; y++) { k = (y - 5) / 24; x = 118 - 3 * Math.sin(k * 2.4) + 2.5 * k; bar(x, y, y > 23 ? 5 : 4, 1, c); bar(x + (y > 23 ? 3 : 2), y, 2, 1, d); if (y % 5) q(x, y, l); }
  ln(117, 9, 110, 5, c); ln(117, 10, 110, 6, d); ln(110, 5, 104, 9, c); ln(121, 8, 127, 5, d);
  if (S.sn > 0.4) ln(117, 8, 110, 4, P.sn);
}
/* part 0: above the shore, so that the pond can mirror it; part 1: what hangs over the water */
function willow(part) {
  var i, j, e, n, g, x, y, c1 = P.v1, c2 = P.v2, c3 = mx(P.v1, P.v2, 0.5), sn = S.sn, ic = S.slush, c, L, l0, big = mx(P.v1, P.lo, 0.4 * (sunV + moonV * 0.6 + FL)), tip = mx(P.sn, P.wa, 0.25), cut;
  for (i = 0; i < WLW.length; i++) {
    e = WLW[i]; g = gust(e[0] * 1.2 + 40); L = (S.ln + S.ga * g + 0.05 * Math.sin(t * (0.9 + e[3] * 0.1) + e[3]) * (1 - w[10] * 0.85)); n = e[2] * (1 - 0.2 * L * L + 0.08 * (sn + ic)); c = e[4] === 0 ? c1 : e[4] === 1 ? c2 : c3;
    for (j = 0; j < n; j++) { l0 = j / n; x = e[0] - 17 * L * Math.pow(l0, 1.5) * (e[2] / 22) + 0.8 * Math.sin(j * 0.4 + S.gp * 1.7 + e[3]) * L; y = e[1] + j * (1 - 0.5 * L * l0); cut = SHO[clamp(rn(x), 0, 127)] - 2; if (part) { if (y < cut) continue; } else if (y >= cut) break; q(x, y, sn > 0.3 && (j + i) % 6 < sn * 3 - 0.4 ? P.sn : ic > 0.4 && (j + i) % 4 === 1 ? tip : e[4] === 0 && j < n * 0.5 ? big : c); if ((j + i) % 3 === 0 && j > 6) q(x + (i % 2 ? 1 : -1), y, e[4] === 1 ? c3 : c); }
  }
}

/* ---- the pavilion: plum tiles, paper windows, standing on piles in the water ---- */
var ROOF = [[80, 92], [78, 94], [76, 96], [74, 98], [71, 101], [67, 105], [64, 108]], RY = 2;
function paper(lk) { return mx(mx(tone([250, 240, 214], 0.05), P.s3, 0.12), [255, 214, 124], lk); }
function pavilion() {
  var y, x, e, c, i, t1 = tone([136, 104, 172], 0.04), t2 = tone([104, 80, 148], 0.04), t3 = tone([76, 60, 116]), hl = mx(tone([176, 148, 204], 0.05), P.lo, 0.35 * (wd * 0.5 + sunV + moonV * 0.6 + FL)), wdc = tone([184, 116, 112], 0.1), wd2 = tone([120, 76, 100], 0.06), sn = S.sn, th, sl = S.slush, lk = S.lamp * (0.97 + 0.03 * Math.sin(t * 1.3)), pa = paper(lk), pb = mx(pa, [255, 164, 84], 0.12 + 0.2 * lk), wal = mx(wd2, [255, 180, 96], 0.12 * lk), b, bare;
  bar(70, 9, 32, 9, wal);
  for (i = 0; i < 3; i++) { b = 72 + i * 10; bar(b, 10, 8, 7, pa); bar(b, 15, 8, 2, pb); bar(b, 12, 8, 1, mx(wdc, pa, 0.35)); bar(b + 2, 10, 1, 7, mx(wdc, pa, 0.35)); bar(b + 5, 10, 1, 7, mx(wdc, pa, 0.35)); }
  for (i = 0; i < 4; i++) { bar(70 + i * 10, 9, 2, 9, wdc); q(71 + i * 10, 17, wd2); } bar(70, 9, 32, 1, wd2);
  bar(66, 18, 40, 2, tone([228, 184, 152], 0.12)); bar(66, 18, 40, 1, tone([248, 212, 176], 0.12)); bar(66, 20, 40, 1, wd2); if (sn > 0.5) { bar(66, 17, 4, 1, P.sn); bar(102, 17, 4, 1, P.sn); }
  bar(67, 21, 38, 4, mx(tone([60, 52, 96]), P.wb, 0.35)); for (i = 0; i < 4; i++) bar(68 + i * 11.6, 21, 2, 4, wd2);
  for (y = 0; y < 7; y++) { e = ROOF[y]; for (x = e[0]; x <= e[1]; x++) { c = y === 6 ? t3 : (x + y * (x < 86 ? 1 : -1) + 40) % 4 === 0 ? t2 : t1; if (y === 0 || (x > e[1] - 2 && y < 6) || (y === 5 && x % 4 === 1)) c = hl; th = 0.12 + 0.11 * y + 0.35 * vn(x * 0.35, y, 33); bare = S.sa < 40 && (S.sd > 0 ? x > 84 + 5 * hs(y * 3.7) + y * 0.6 : x < 87 - 5 * hs(y * 2.9) - y * 0.6) && y > 1 && hs(x * 3.1 + y * 7) > (S.sa - 14) / 26 && y * 0.16 > 0.9 - S.sa * 1.6; if ((sn > th || sl * 0.62 > th + 0.08 * (y % 2)) && !bare) c = y > 4 && sn < 0.9 && sl < 0.5 ? c : P.sn; else if (S.pile > 0.05 && hs(x * 3.7 + y * 11) < S.pile * 0.2) c = P.sn; q(x, RY + y, c); } }
  q(63, RY + 5, t3); q(109, RY + 5, t3); bar(80, RY - 1, 2, 1, t2); bar(91, RY - 1, 2, 1, t2); if (sn > 0.5) bar(80, RY - 1, 13, 1, P.sn);
  if (sn > 0.6) for (x = 65; x < 108; x++) if (!(S.sa < 14 && (S.sd > 0 ? x > 86 : x < 86))) q(x, RY + 6, mx(P.sn, P.s1, 0.3)); if (sl > 0.3 || sn > 0.7) for (x = 65; x < 108; x += 4) bar(x, RY + 7, 1, Math.max(sl, sn * 0.6) * (1 + 3 * hs(x * 1.9)), mx(P.sn, P.wa, 0.35));
  lamp();
}
/* a paper lantern under the left-hand corner of the eaves */
function lamp() {
  var x = 67 + rn(1.6 * WIND * Math.sin(t * 2.1)), l = S.lamp, c = mx(tone([240, 232, 216], 0.1), [255, 214, 120], l), k = tone([92, 64, 92]); bar(67, 9, 1, 2, k); bar(x - 1, 11, 3, 1, k); bar(x - 1, 12, 3, 4, c); bar(x + 1, 12, 1, 4, mx(c, [255, 150, 70], 0.3)); bar(x - 1, 16, 3, 1, k);
  if (l > 0.02) { GL.push([x, 14, 15, [255, 170, 80], 0.36 * l * (1 - 0.5 * wd)]); GL.push([86, 14, 22, [255, 160, 80], 0.26 * l * (1 - 0.6 * wd)]); GL.push([82, 32, 16, [255, 160, 80], 0.2 * l * (1 - 0.7 * wd)]); }
}
/* water off the eaves in heavy rain: thin broken streams that ring the pond */
var SPX = [64, 65, 74, 85, 96, 107, 108];
function spouts() { var a = Math.max(r[6], 0.45 * r[5], 0.7 * r[11]), i, x, y, l; if (a < 0.02) return; for (i = 0; i < 7; i++) { x = SPX[i]; for (y = 9; y < 22; y++) { l = mod(y - t * 40 + i * 5, 9); if (l < 5.5 * a) q(x - (r[11] > 0.3 ? fl((y - 9) * 0.3) : 0), y, foam, i < 2 || i > 4 ? 0.85 : 0.6); } } }
/* snow lets go of the roof: a torn sheet, a splash */
function slide() {
  S.sz -= dt; S.sa += dt; if (S.sz <= 0) { S.sz = 21; S.sd = -S.sd; if (S.sn > 0.85) S.sa = 1e-9; } var a = S.sa - 0.35, i, u, x, y; if (a < 0 || a > 1.9) return;
  for (i = 0; i < 34; i++) { u = a - hs(i * 2.7) * 0.6; if (u < 0) continue; x = (S.sd > 0 ? 87 : 64) + hs(i * 1.9) * 21; y = 9 + 22 * u * u; if (y < 24) bar(x, y, 2 + i % 2, 1 + i % 2, i % 4 ? P.sn : mx(P.sn, P.s1, 0.3)); }
}
/* ================= water: a real little pond. h is the height of the surface, u its speed; everything that touches it makes rings, and the rings bend both the mirror and the bottom ================= */
var LV = new Float32Array(W), SHM = new Uint8Array(N), FSH = new Uint8Array(N), BUF = new Float32Array(N * 3), ROWC = [];
function wet1(x, y) { x = fl(x); y = fl(y); return x >= 0 && x < W && y < H && y >= LV[x] && S.ice <= IC[y * W + x]; }
function wq(x, y, c, a) { if (wet1(x, y)) q(x, y, c, a); }
function wbar(x, y, l, c, a) { x = rn(x); y = rn(y); for (var i = 0; i < l; i++) wq(x + i, y, c, a); }
function drop(x, y, A, R) { var i, j, n, d, h = S.h; if (!wet1(clamp(x, 0, 127), clamp(y, 21, 63))) return; for (j = -Math.ceil(R); j <= R; j++) for (i = -Math.ceil(R * 1.8); i <= R * 1.8; i++) { n = (fl(y) + j) * W + fl(x) + i; if (fl(x) + i < 1 || fl(x) + i > 126 || n < 21 * W || n >= 63 * W || SOL[n]) continue; d = (i * i * 0.36 + j * j * 1.3) / (R * R); if (d < 3) h[n] -= A * Math.exp(-d * 1.6); } }
function ripple() {
  var i, x, y, h = S.h, u = S.u, a, hx, hy, v, big = r[5];
  S.da += r[5] * 0.27 + r[6] * 1.3 + r[7] * 0.7 + r[8] * 0.3 + r[11] * 0.6 - r[11] * 1.3;
  while (S.da > 1) { S.da--; S.dn++; a = hs(S.dn * 5.3); y = 23 + 40 * Math.pow(hs(S.dn * 3.1), 0.8); a = big > 0.3 ? 1.1 + 3.6 * a * a * a : 0.5 + 0.6 * a; drop(hs(S.dn * 1.7) * 128, y, a, (big > 0.3 ? 1.1 + a * 0.35 : 1) * (0.7 + (y - 22) * 0.016)); }
  S.tp -= 0.05 * (1 + 2 * WIND) * (1 - 0.8 * w[10]); if (S.tp < 0) { S.tn++; S.tp = 0.8 + 0.8 * hs(S.tn * 1.9); a = TIP[S.tn % 5]; drop(a[0] - 10 * S.ln, a[1], 0.9, 1); }
  a = 0.15 * S.fw; S.dn++; drop(11 + 12 * hs(S.dn * 2.3), 32 + hs(S.dn * 7.1) * 2, a, 1);
  if (r[6] > 0.2) drop(SPX[S.dn % 7], 24, 0.5 * r[6], 1);
  for (y = 21; y < 63; y++) { hx = CXX[y]; hy = CYY[y]; for (x = 1, i = y * W + 1; x < 127; x++, i++) { if (SOL[i]) continue; a = h[i]; v = u[i] + hx * (h[i - 1] + h[i + 1] - a - a) + hy * (h[i - W] + h[i + W] - a - a); v *= EDG[i]; u[i] = v < 1e-5 && v > -1e-5 ? 0 : v; } }
  for (i = 21 * W; i < 63 * W; i++) if (!SOL[i]) { a = (h[i] + u[i]) * 0.995; h[i] = a < 1e-5 && a > -1e-5 ? 0 : a; }
}
function simulate() { S.acc += dt; var n = 0; while (S.acc > 0.0499 && n < 3) { S.acc -= 0.05; ripple(); n++; } if (S.acc > 0.1) S.acc = 0; }

var CLR = [1, 1, 0.7, 0.8, 0.45, 0.6, 0.3, 0.9, 0.5, 0.7, 0.9, 0.25];
/* the bottom, seen through the water: pebbles, nets of light on sunny days */
function bottom() {
  var x, y, i, i3, d, c, k = by(CLR), cs = by([1, 0.8, 0.5, 0, 0, 0, 0, 0.5, 0, 0, 0.25, 0]) * (wd + 0.35 * wu), st = mx(tone([214, 178, 150], 0.1), P.wa, 0.45 * wu), m, z, v, sx, lt = mx(P.wa, [255, 255, 236], 0.4), row, T = t * 0.5, da = 1 - 0.55 * wu;
  for (x = 0; x < W; x++) LV[x] = SHO[x] - S.lvl;
  for (y = 21; y < H; y++) {
    d = (y - 22) / 41; c = mx(P.wa, P.wb, Math.min(0.94, 0.3 + 0.22 * wu + 0.52 * sm(d, 0, 0.75))); m = k * (0.35 + 0.65 * d);
    row = [mx(c, ik, 0.3 * m), mx(c, P.wb, 0.12 * m), mx(c, P.wa, 0.16 * m * da), mx(c, st, 0.2 * m * da), mx(c, P.wa, 0.3 * m * da)];
    z = 0.23 - d * 0.1; sx = 1.5 * Math.sin(y * 0.33 * (1.3 - d * 0.5) + T);
    for (x = 0, i = y * W, i3 = i * 3; x < W; x++, i++, i3 += 3) {
      if (y < LV[x]) continue; c = row[PEB[i]]; F[i3] = c[0]; F[i3 + 1] = c[1]; F[i3 + 2] = c[2];
      if (cs > 0.03) { v = Math.abs(Math.sin(x * z + sx + T * 0.6) + Math.sin(x * z * 0.63 - sx * 0.8 - T + y * 0.21)); if (v < 0.2) { v = cs * (v < 0.1 ? 0.34 : 0.18); F[i3] += (lt[0] - F[i3]) * v; F[i3 + 1] += (lt[1] - F[i3 + 1]) * v; F[i3 + 2] += (lt[2] - F[i3 + 2]) * v; } }
    }
  }
}
var BSS = [0.85, 0.9, 0.5, 0.85, 0.7, 0.72, 0.4, 0.85, 0.7, 0.8, 1.05, 0.4];
/* the surface: mirror over bottom, both bent by the rings; crests light, troughs dark */
function surface() {
  var fz, k, y, x, i, i3, j, a, s0, s1, bs = by(BSS) * (1 + 0.1 * wn), h = S.h, chop = S.chop, hi = mx(mx(P.wa, foam, 0.72), P.lo, 0.45 * (sunV + moonV * 0.5)), lo = mx(P.wb, ik, 0.35), z0 = S.bg[0], dx, sy, sx, g, d, y2, gu, r0, r1, r2, wr, lim, A = by([1, 1, 0.8, 1, 0.8, 1, 0.8, 0.9, 1, 1, 0.7, 0.7]);
  BUF.set(F.subarray(20 * W * 3, H * W * 3), 20 * W * 3);
  for (y = 21; y < H; y++) {
    d = (y - 22) / 41; a = bs * (0.78 - 0.63 * sm(d, 0, 0.72)); wr = Math.sin(y * (0.95 - 0.4 * d) - t * 1.4) * (0.3 + chop * 2.6) + Math.sin(y * 1.7 + t * 2.1) * chop * 1.4; gu = chop * Math.sin(y * 0.9 + t * 2.3) * 1.6; lim = 0.1 + 0.05 * d;
    for (x = 0, i = y * W, i3 = i * 3; x < W; x++, i++, i3 += 3) {
      if (y < LV[x]) continue; fz = S.ice > IC[i]; s0 = !fz && x > 0 && x < 127 ? h[i + 1] - h[i - 1] : 0; s1 = !fz && y < 63 ? h[i + W] - h[i - W] : 0; g = s1 + s0 * 0.45;
      if (s0 > 0.09 || s0 < -0.09 || s1 > 0.09 || s1 < -0.09) { sx = clamp(rn(s0 * 5), -3, 3); sy = clamp(rn(s1 * 4), -2, 2); j = i + sx + (y + sy < H ? sy * W : 0); if (x + sx >= 0 && x + sx < W && y + sy >= LV[x + sx]) { j *= 3; F[i3] = BUF[j]; F[i3 + 1] = BUF[j + 1]; F[i3 + 2] = BUF[j + 2]; } } else sx = sy = 0;
      y2 = rn(2 * SHO[x] - S.lvl * 2 - 1 - y + gu + sy * 1.5); dx = x + rn(wr) + sx * 2; if (dx < 0) dx = 0; else if (dx > 127) dx = 127;
      if (y2 > 0) { if (y2 > 31) y2 = 31; j = (y2 * W + dx) * 3; r0 = F[j]; r1 = F[j + 1]; r2 = F[j + 2]; } else { r0 = z0[0]; r1 = z0[1]; r2 = z0[2]; }
      k = FSH[i] ? a * 0.3 : fz ? a * 0.75 : a; F[i3] += (r0 - F[i3]) * k; F[i3 + 1] += (r1 - F[i3 + 1]) * k; F[i3 + 2] += (r2 - F[i3 + 2]) * k;
      if (g > lim) { g = A * (g > lim * 2.6 ? 0.8 : 0.42); F[i3] += (hi[0] - F[i3]) * g; F[i3 + 1] += (hi[1] - F[i3 + 1]) * g; F[i3 + 2] += (hi[2] - F[i3 + 2]) * g; } else if (g < -lim) { g = A * (g < -lim * 2.6 ? 0.42 : 0.2); F[i3] += (lo[0] - F[i3]) * g; F[i3 + 1] += (lo[1] - F[i3 + 1]) * g; F[i3 + 2] += (lo[2] - F[i3 + 2]) * g; }
    }
  }
}
/* the low sun draws a broken path; the moon lies in the pond as a whole disc that the rings pull apart */
function lightOn() {
  var x, y, i, l, c, u, v, a, h = S.h, cy = 45 - S.moon - 2 * S.lvl;
  if (sunV > 0.03) { c = mx(P.lo, [255, 250, 226], 0.4); for (y = 24; y < 63; y++) { l = 3 + (y - 24) * 0.17 + 1.6 * Math.sin(y * 2.3 + t * 1.1); a = 0.8 * sunV * (1 - 0.5 * (y - 24) / 40); if (Math.sin(y * 1.9 - t * 0.9) < -0.55) continue; for (x = -12; x <= 12; x++) { i = y * W + SX + x; u = x + 8 * (h[i + 1] - h[i - 1]) + (1 + 2 * S.chop) * Math.sin(y * 1.27 + t * 1.6); if (Math.abs(u) < l) wq(SX + x, y, c, Math.abs(u) > l - 1.4 ? a * 0.5 : a); } } }
  if (moonV > 0.03 && cy < 60) { c = moonC(); for (y = -8; y <= 8; y++) for (x = -10; x <= 10; x++) { i = (rn(cy) + y) * W + MX + x; if (i > 62 * W || i < 28 * W) continue; u = x + 9 * (h[i + 1] - h[i - 1]) + (0.4 + 2.4 * S.chop) * Math.sin((y + cy) * 1.27 + t * 1.6); v = y + 5 * (h[i + W] - h[i - W]); if (u * u + v * v <= MR * MR + 2) wq(MX + x, rn(cy) + y, c, 0.74 * Math.min(1, moonV * 1.4)); } }
}
/* wind on the water: short wavelets run to the left in gusts, each a light lip over a dark face; in a storm they carry foam */
function chopLines() {
  var a = Math.max(w[2], w[11]), i, x, y, l, k, st = w[11], c = mx(P.wa, foam, 0.6), d = mx(P.wb, ik, 0.3), u; if (a < 0.03) return;
  for (i = 0; i < 46; i++) { if (hs(i * 7.1) > a) continue; u = hs(i * 1.7); y = 25 + 37 * u; l = 4 + u * 7 + st * 4 * hs(i * 3); x = 140 - mod(hs(i * 5.3) * 160 + S.wx * (1 + u * 1.5), 160); k = sm(gust(x), 0.2, 0.6); k = Math.max(k, st * 0.7) * (x < 52 && y > 53 ? 0.5 : 1); if (k < 0.05) continue; y += Math.sin(S.wx * 0.3 + i) * (0.6 + st); wbar(x, y, l, c, 0.75 * k); wbar(x + 1, y + 1, l, d, 0.35 * k); if (st > 0.2 && i % 2) { wbar(x + 1, y - 1, l * 0.6, foam, 0.9 * st); wbar(x + 2, y - 2, 2, foam, 0.8 * st); wbar(x + 3, y + 1, l * 0.8, d, 0.4 * st); } }
}
/* the ice grows from the banks; dark clear plates, white drifts, long cracks; the fall keeps a hole open */
function iceLayer() {
  if (S.ice < 0.04) return; var x, y, i, i3, c = mx(mx(P.sn, P.wa, 0.45), P.s1, 0.2), e = mx(P.sn, P.wa, 0.12), sn = S.sn, a, k, d, cr = mx(P.sn, P.wa, 0.05), s = mx(P.sn, P.s1, 0.1);
  for (y = 21; y < H; y++) for (x = 0, i = y * W, i3 = i * 3; x < W; x++, i++, i3 += 3) {
    if (y < LV[x] || IC[i] >= S.ice) continue; d = S.ice - IC[i]; k = c; a = S.slush > 0.3 ? 0.55 : 0.4 - 0.1 * (y - 22) / 41; if (d < 0.045 && IC[i] < 0.86) { k = e; a = 0.95; } else if (CRK[i] && sn > 0.4) { k = cr; a = 0.75; } else if (sn > 0.3 && SC[i] + (y - 22) * 0.004 + (x > 30 && x < 90 && y > 33 ? 0.14 : 0) < sn * 0.44) { k = s; a = 0.92; }
    F[i3] += (k[0] - F[i3]) * a; F[i3 + 1] += (k[1] - F[i3 + 1]) * a; F[i3 + 2] += (k[2] - F[i3 + 2]) * a;
  }
}

/* ---- stepping stones, lily pads, lotus ---- */
function stones() {
  var i, z, x, y, u, v, c, cl = mx(mx(tone(STL, 0.05), P.g1, 0.08), P.lo, 0.3 * (sunV + FL) + 0.15 * moonV), cm = mx(tone(STM, 0.05), P.g2, 0.12), cd = mx(tone(STD), P.wb, 0.3), sn = S.sn, sl = S.slush, cov = sm(S.lvl, 1, 2.3), ov = mx(P.wa, P.wb, 0.35), n, s2 = mx(P.sn, P.s1, 0.3), wt = 0.14 * S.wet;
  cl = mx(cl, P.wb, wt); cm = mx(cm, P.wb, wt);
  for (i = 0; i < STN.length; i++) {
    z = STN[i]; n = 1 + (i > 2 ? 1 : 0);
    for (y = fl(z[1] - z[3]); y <= z[1] + z[3] + n; y++) for (x = fl(z[0] - z[2]); x <= z[0] + z[2]; x++) {
      u = (x + 0.5 - z[0]) / z[2]; v = (y + 0.5 - z[1]) / z[3]; u = u * (1 + 0.1 * Math.sin(v * 3 + i * 2)) + 0.06 * Math.sin(i * 3 + v * 4); c = null;
      if (u * u + v * v < 1) { c = v < -0.45 && u < 0.55 || u < -0.62 ? cl : vn(x * 0.4, y * 0.7, 40 + i) > 0.62 ? mx(cm, P.g1, 0.35) : mx(cl, cm, 0.6); if (sn > 0.05 && u * u + v * v + 0.4 * SC[y * W + Math.min(127, x)] < sn * 1.25) c = v > 0.55 ? s2 : P.sn; else if (sl > 0.05 && SC[y * W + Math.min(127, x)] < sl * 0.62) c = s2; else if (S.pile > 0.05 && hs(x * 3.1 + y * 7.7) < S.pile * 0.28) c = P.sn; }
      else { v = (y + 0.5 - z[1] - n) / z[3]; if (u * u + v * v < 1) c = cd; }
      if (c) { if (cov > 0.02) c = mx(c, ov, cov * 0.62); q(x, y, c); }
    }
    /* the flood runs over it */
    if (cov > 0.05) for (y = 0; y < 3; y++) for (x = -z[2] - 2; x < z[2] + 2; x++) if (mod(x * 0.7 + y * 5 + t * (6 + y) + i * 3, 9) < 3.4 * cov) q(z[0] + x, z[1] - z[3] * 0.6 + y * z[3] * 0.8, foam, 0.75);
  }
}
/* pads: x, y, half width, half height, phase, notch side */
var PADS = [[8, 38.4, 6.4, 2.4, 0.5, 1], [59, 44.6, 5.4, 2.1, 2.6, -1], [18, 43.6, 5.6, 2.1, 4, -1], [70, 61, 7.5, 2.9, 2.4, 1], [83, 59.4, 5.6, 2.3, 5.4, -1], [113, 42.6, 6, 2.1, 3.6, 1], [122, 47, 7, 2.5, 1.2, -1], [5, 48.6, 6.4, 2.5, 1.9, 1]];
/* lotus: which pad, offset, big or small, opens a little earlier or later */
var LOT = [[0, 2, 0, 0.1], [3, -2, 0, 0], [5, 2, 0, 0.3], [6, -1, 1, 0.45]];
var LSP = [[['.d.', 'dab', 'dab', 'bab', '.b.'], ['..d..', '.dad.', 'dbabd', 'bbabb', '.bdb.'], ['...d...', '.d.a.d.', '.badab.', 'dbaaabd', 'bbyyybb', '.bdddb.']],
  [['..d..', '.dad.', '.dab.', 'dbabd', 'dbabd', '.bbb.'], ['....d....', '...dad...', '.d.aab.d.', '.dbaabbd.', '.bbaabbb.', '..bbabb..', '...ddd...'], ['.....d.....', '..d.dad.d..', '..bdaaadb..', 'd.baaaaab.d', 'dbbaabaabbd', '.bbayyyabb.', '..bbbbbbb..', '...ddddd...']]];
function lotus() { var i, z, p, k, R, y, x, ch, K = { a: tone([255, 232, 236], 0.22), b: tone([250, 168, 192], 0.18), d: tone([232, 100, 144], 0.14), y: tone([255, 208, 96], 0.2) }, X, Y, sn = S.sn, stm = mx(P.g2, P.g1, 0.4); if (sunV + FL > 0.02) K.a = mx(K.a, P.lo, 0.4 * (sunV + FL)); for (i = 0; i < 4; i++) { z = LOT[i]; p = S.pd[z[0]]; k = S.fl - z[3] > 1.4 ? 2 : S.fl - z[3] > 0.45 ? 1 : 0; R = LSP[z[2]][k]; X = rn(p[0]) + z[1] - (R[0].length >> 1); Y = rn(p[1]) - R.length - (z[2] ? 1 : 0); if (WIND > 0.5) X -= rn(0.6 + 0.6 * Math.sin(t * 2 + i)); bar(rn(p[0]) + z[1], rn(p[1]) - 2, 1, 2, stm); for (y = 0; y < R.length; y++) for (x = 0; x < R[y].length; x++) { ch = R[y].charAt(x); if (ch !== '.') q(X + x, Y + y, sn > 0.4 && y < 2 ? P.sn : K[ch]); } } }
function pads() {
  var i, p, x, y, a, b, u, v, g1 = mx(P.g1, [110, 214, 150], 0.3), g2, g3, c, sn = S.sn, k = 1 - Math.min(1, S.ice * 1.4), n, d; g1 = mx(tone(g1, 0.3), P.lo, 0.16 * sunV); g2 = mx(P.g2, P.wb, 0.25); g3 = mx(g1, g2, 0.45); d = mx(g2, ik, 0.35);
  for (i = 0; i < PADS.length; i++) {
    p = PADS[i]; n = rn(p[1]) * W + p[0]; u = SOL[n] ? 0 : S.h[n]; x = p[0] + (Math.sin(t * 0.35 + p[4]) * (0.6 + 2 * S.chop) - 1.5 * S.ln) * k; y = p[1] - S.lvl * 0.5 + (clamp(u * 1.6, -1, 1) + Math.sin(t * 0.8 + p[4]) * S.chop * 0.9) * k; S.pd[i][0] = x; S.pd[i][1] = y; x = rn(x); y = rn(y);
    for (b = -3; b <= 4; b++) for (a = -9; a <= 9; a++) { u = (a + 0.01) / p[2]; v = b / p[3]; if (u * u + v * v > 1) { v = (b - 1) / p[3]; if (b > 0 && u * u + v * v <= 1) wq(x + a, y + b, d, 0.6 * k); continue; } u *= p[5]; if (u > 0.05 && Math.abs(v - 0.1) < u * 0.55) continue; c = v > 0.6 ? g2 : Math.abs(Math.abs(u) - Math.abs(v) * 1.1) < 0.12 && b ? g3 : g1; if (sn > 0.05 && SC[(y + b) * W + clamp(x + a, 0, 127)] < sn * 0.95) c = P.sn; else if (S.slush > 0.05 && hs(a * 3.1 + b * 7 + i) < S.slush * 0.5) c = mx(P.sn, P.wa, 0.25); else if (S.pile > 0.05 && hs(a * 5.1 + b * 3 + i) < S.pile * 0.3) c = P.sn; if (S.slush > 0.5 && u * u + v * v > 0.66 && v < 0.3) c = P.sn; if (y + b < H) q(x + a, y + b, c); }
  }
  lotus();
}
/* ================= the five koi =================
   0 broad, white with red saddles; 1 the old one, slate net scales and orange cheeks, longest; 2 gold with a pale slash and a torn tail; 3 black with white and red blazes; 4 the young one, white with one red cap */
var KOI = [
  { L: 33, w: 5.3, tr: 1.7, v: 8, d: 0.08, sp: 0.21, c: ['fffaf0', 'd8d4e4', 'f04828', 'b83038', 'ffd8c0', '30305c'] },
  { L: 36, w: 4.8, tr: 1.1, v: 5, d: 0.4, sp: 0.13, c: ['6c90c4', '4868a4', 'f8904c', 'c4603c', 'b0c8e8', '242850'] },
  { L: 30, w: 4.6, tr: 1.6, v: 7, d: 0.12, sp: 0.19, c: ['ffc438', 'e08c28', 'fff8e4', 'b85030', 'ffe494', '58305c'] },
  { L: 28, w: 4.2, tr: 2.2, v: 10, d: 0.16, sp: 0.27, c: ['34345c', '20203c', 'fcf4ec', 'f04c30', '8c94bc', '101028'] },
  { L: 16, w: 2.8, tr: 3.2, v: 13, d: 0.04, sp: 0.42, c: ['fffcf4', 'd4dcec', 'f83c2c', 'c02c3c', 'ffe8d8', '30305c'] }
].map(function (k) { k.c = k.c.map(function (c) { return C('#' + c); }); return k; });
var BW = [0.16, 0.54, 0.78, 0.92, 0.99, 1, 1, 0.98, 0.94, 0.88, 0.8, 0.71, 0.62, 0.52, 0.43, 0.35, 0.29, 0.25, 0.24, 0.24, 0.24];
/* which colour lies at s (0 nose .. 1 tail) and v (-1 .. 1 across): 0 body, 2 patch, 3 dark patch */
function pat(k, s, v, L) {
  var e = 0.03 * Math.sin(v * 5 + k * 2);
  switch (k) {
    case 0: return (s > 0.07 + e && s < 0.19 - e && v > -0.8 && v < 0.8) || (s > 0.29 + e && s < 0.5 + 2 * e && v > -0.75) || (s > 0.6 - e && s < 0.73 + e && v < 0.7) ? 2 : 0;
    case 1: return (v > 0.52 || v < -0.52) && s < 0.6 ? 2 : s < 0.15 ? 4 : s > 0.2 && s < 0.78 && (fl(s * L * 0.8) + fl(v * 2.2 + 9)) % 2 ? 4 : 0;
    case 2: e = s - 0.4 - v * 0.09; return e > -0.035 && e < 0.045 ? 2 : (e >= 0.045 && e < 0.075) ? 3 : 0;
    case 3: return (s > 0.05 && s < 0.17 && v > -0.4 && v < 0.5) || (s > 0.33 + e && s < 0.44 - e && v < 0.6) || (s > 0.66 && s < 0.76 + e && v > -0.5) ? 2 : (s > 0.19 + e && s < 0.29 && v > -0.3) || (s > 0.5 + e && s < 0.61 && v < 0.5) ? 3 : 0;
  }
  return s > 0.09 && s < 0.33 && v > -0.75 && v < 0.75 ? 2 : 0;
}
function chain(f, K) {
  var n = f.n, j, dx, dy, d, sp = K.L * sizeAt(f.y) / 10, my = f.my; n[0] = f.x; n[1] = f.y;
  for (j = 1; j < 11; j++) { dx = n[j * 2] - n[j * 2 - 2]; dy = (n[j * 2 + 1] - n[j * 2 - 1]) / my; d = Math.sqrt(dx * dx + dy * dy) || 1; n[j * 2] = n[j * 2 - 2] + dx / d * sp; n[j * 2 + 1] = n[j * 2 - 1] + dy / d * sp * my; }
}
/* hanging in one place: the whole fish drifts, and its body comes to lie straight */
function hold(f, K, vx, vy) { var j, n = f.n, sp = K.L * sizeAt(f.y) / 10, k = 1 - Math.exp(-dt * 0.8), cx = Math.cos(f.th) * sp, cy = Math.sin(f.th) * sp * 0.62; f.x += vx; f.y += vy; for (j = 0; j < 11; j++) { n[j * 2] += vx; n[j * 2 + 1] += vy; n[j * 2] += (f.x - cx * j - n[j * 2]) * k; n[j * 2 + 1] += (f.y - cy * j - n[j * 2 + 1]) * k; } }
/* c the great round: along the back towards the fall, back to us in front; the others are places to rest: nose x, y, heading */
var MODE = ['ccccccJDDLXH', 'ccccccJDDLXH', 'ccccccJDDLXH'], SPD = [6.5, 7.5, 8.5, 5.5, 4.5, 5.5, 11, 5, 5, 5, 5, 5], DEP = [0.05, 0.05, 0.24, 0.1, 0.14, 0.02, 0.05, 0.36, 0.34, 0.3, 0.06, 0.26];
var SLOT = {
  D: [[29, 39, PI], [45, 52.5, 0], [85, 52, 0], [60, 36, PI], [64, 44.5, 0]],
  L: [[33, 37.5, PI], [52, 53, 0], [87, 50.5, 0], [62, 43.5, PI], [48, 45.5, 0]],
  X: [[48, 40.5, -3], [31, 50, -0.3], [73, 56, -3], [60, 35.5, 3.1], [44, 54, -1.2]],
  H: [[82, 38, 0], [55, 52, 0], [89, 49, 0], [53, 37, 0], [62, 45, 0]]
};
function sizeAt(y) { return clamp(0.62 + (y - 26) * 0.0155, 0.6, 1.16); }
var G = { x: 1e-9, y: 1e-9, a: -99.01, v: 1e-9, d: 1e-9 }, RCX = 47, RCY = 44.5, RA = 40, RR = 14, RQ = 2 * RA + 2 * PI * RR;
function newKoi(i) { var K = KOI[i], f = { i: i, x: 60.01, y: 48.01, th: 1e-9, v: 3.01, d: DEP[pg] + 1e-9, n: new Float64Array(22), ph: i * 2.1 + 0.1, p: i * 1.31 + 0.2, am: 0.6, mo: 1e-9, lp: -1.01, jx: 1e-9, jy: 1e-9, hu: 1e-9, bk: 1e-9, my: 0.62, lt: 1e-9, sd: 0, q: 1e-9, wk: 1e-9 }, j; goal(f, i, MODE[T3].charAt(pg)); f.x = G.x; f.y = G.y; f.th = G.a > -9 ? G.a : f.y < RCY ? PI - 0.1 : 0.1; for (j = 0; j < 11; j++) { f.n[j * 2] = f.x - Math.cos(f.th) * j * K.L / 10; f.n[j * 2 + 1] = f.y - Math.sin(f.th) * j * K.L / 10 * 0.62; } return f; }
function goal(f, i, m) {
  var K = KOI[i], s = SLOT[m], u; G.a = -99; G.v = K.v; G.d = DEP[pg] + (i === 1 ? 0.07 : 0) + (T3 === 2 ? 0.05 : 0) + 0.05 * Math.sin(t * 0.21 + i * 2);
  if (s) { u = m === 'H' ? 1.6 : 0.5; G.x = s[i][0] + u * Math.sin(t * 0.9 + i * 2); G.y = s[i][1] + u * 0.4 * Math.sin(t * 1.3 + i); G.a = s[i][2]; G.v = K.v * 1.5; if (m !== 'X' && m !== 'H' && !S.fresh && (u = Math.cos(f.th), (Math.abs(u) > 0.4 || !f.sd) && (f.sd = u > 0 ? 1 : -1), f.sd * Math.cos(G.a) < 0)) { G.x -= Math.cos(G.a) * K.L * 0.85; G.a = PI - G.a; } return; }
  if (i === 4) { u = t * (pg === 6 ? 0.42 : 0.27); G.x = RCX + 17 * Math.sin(u); G.y = RCY + 2.6 * Math.sin(2 * u + 0.6); G.v = 12; return; }
  ringAt(S.rs - S.os[i]); G.v = m === 'J' ? 24 : 16;
}
function ringAt(s) { var B = PI * RR, u; s = mod(s, RQ); if (s < RA) { G.x = RCX - RA / 2 + s; G.y = RCY - RR * 0.62; } else if (s < RA + B) { u = (s - RA) / RR; G.x = RCX + RA / 2 + RR * Math.sin(u); G.y = RCY - RR * 0.62 * Math.cos(u); } else if (s < 2 * RA + B) { G.x = RCX + RA / 2 - (s - RA - B); G.y = RCY + RR * 0.62; } else { u = (s - 2 * RA - B) / RR; G.x = RCX - RA / 2 - RR * Math.sin(u); G.y = RCY + RR * 0.62 * Math.cos(u); } }
/* a new round: whoever is nearest to a place in the row takes it, so that nobody has to swim through the others */
function ringAssign() {
  var n = 4, i, k, f, a, b, best = 1e9, s = [], use = [], cur = [], top = [0, 1, 2, 3], tr = 0, rr; if (S.fresh) return;
  for (i = 0; i < n; i++) { f = S.K[i]; a = 1e9; for (k = 0; k < RQ; k += 3) { ringAt(k); b = Math.abs(G.x - f.x) + 1.6 * Math.abs(G.y - f.y); if (b < a) { a = b; s[i] = k; } } }
  function go(j, sum, sh) { if (sum >= best) return; if (j === n) { best = sum; tr = sh; top = cur.slice(); return; } for (var e = 0; e < n; e++) if (!use[e]) { var d = mod(s[j] - (sh - e * RQ / 4) + RQ / 2, RQ) - RQ / 2; use[e] = 1; cur[j] = e; go(j + 1, sum + d * d, sh); use[e] = 0; } }
  for (rr = 0; rr < RQ; rr += 6) go(0, 0, rr);
  S.rs = tr + 0.01; for (i = 0; i < n; i++) S.os[i] = top[i] * RQ / 4;
}
function ringTick() { var m = MODE[T3].charAt(pg), g = m === 'c' || m === 'J' ? 1 : 0; if (g && !S.fm) ringAssign(); S.fm = g; if (g) { S.sp0 += clamp(SPD[pg] * (T3 === 2 ? 0.85 : 1) - S.sp0, -3 * dt, 3 * dt); S.rs -= dt * S.sp0; } }
var LEAP = [15, 17, 24, 19, 0, 16, 5, 0, 0, 0, 0, 0];
function swim(f, i) {
  var K = KOI[i], m = MODE[T3].charAt(pg), gx, gy, dx, dy, d, a, e, v, u, tr = K.tr, o, b, j, z, hx, hy, ox, oy, bk;
  f.ph += dt * (2.2 + 0.55 * f.v + (m === 'H' ? 5 : 0)); if (f.lp >= 0) return leap(f, K);
  goal(f, i, m); gx = G.x; gy = G.y; dx = gx - f.x; dy = (gy - f.y) / 0.62; d = Math.sqrt(dx * dx + dy * dy);
  if (G.a > -9 && d > 2.5) { u = Math.min(d * 0.55, 15); dx -= Math.cos(G.a) * u; dy -= Math.sin(G.a) * u; }
  f.lt = clamp(f.lt + (d > 17 ? dt : -dt * 2), 0, 9);
  if (d > 17) { hx = f.x + Math.cos(f.th) * 5; hy = f.y + Math.sin(f.th) * 3.1; ox = oy = bk = 1e-9; for (j = 0; j < 5; j++) { if (j === i || S.K[j].lp >= 0) continue; o = S.K[j].n; for (b = 0; b < 10; b += 2) { a = hx - o[b * 2]; e = (hy - o[b * 2 + 1]) / 0.62; z = a * a + e * e; if (z < 230) { z = (230 - z) / 230 / (Math.sqrt(z) + 1); ox += a * z; oy += e * z; if (z > bk && j !== 4) bk = z; } } } f.bk = i === 4 ? 0 : Math.min(0.6, bk * 4.5) * (1 - 0.8 * sm(f.lt, 3, 6)); z = 1 - sm(f.lt, 3, 6); ox *= z; oy *= z; u = Math.sqrt(ox * ox + oy * oy); if (u > 1.3) { ox *= 1.3 / u; oy *= 1.3 / u; } dx = dx / (d + 1) * Math.min(d, 9) + ox * 9; dy = dy / (d + 1) * Math.min(d, 9) + oy * 9;
    if (f.y < 35) dy += (35 - f.y) * 3; if (f.y > 56) dy -= (f.y - 56) * 3; if (f.x < 14) dx += (14 - f.x) * 1.4; u = 82 + (f.y - 40) * 0.9; if (f.x > u) dx -= (f.x - u) * 1.8; }
  if (!(G.a > -9 && d > 2.5)) f.bk = 1e-9;
  a = G.a > -9 && d < 2.5 ? G.a : Math.atan2(dy, dx); e = mod(a - f.th + PI, TAU) - PI; u = Math.min(tr * (0.35 + Math.min(1, f.v / 6)), Math.max(i === 1 ? 0.6 : 0.95, f.v / (0.4 * K.L))); if (f.hu > 0) { f.hu -= dt; a = PI; e = mod(a - f.th + PI, TAU) - PI; } if (S.fresh) f.th = a; else f.th += clamp(e * 2.2, -u, u) * dt;
  v = Math.min(G.v, 0.4 + d * 0.9) * (1 - (d > 17 || G.a > -9 ? 0.78 : 0.55) * Math.min(1, Math.abs(e) / 1.7)) * (1 - f.bk * 0.8); if (G.a > -9 && d < 2.5) v = m === 'H' ? 0.6 : Math.abs(e) > 0.2 ? 1.6 : 0.25;
  if (G.a > -9 && d < 7) { e = mod(G.a - f.th + PI, TAU) - PI; if (Math.abs(e) < 0.7) { v = 1e-9; hold(f, K, clamp((gx - f.x) * 1.1, -4.5, 4.5) * dt, clamp((gy - f.y) * 1.1, -3, 3) * dt); f.th += clamp(e, -0.5, 0.5) * dt - (S.fresh ? 0 : clamp((mod(a - f.th + PI, TAU) - PI) * 2.2, -u, u) * dt); } }
  if (f.hu > 0) v = 3;
  f.v += clamp(v - f.v, -9 * dt, 12 * dt); f.x += Math.cos(f.th) * f.v * dt; f.y += Math.sin(f.th) * f.v * dt * 0.62; if (f.y < 33) f.y += (33 - f.y) * Math.min(1, dt * 3); if (f.y > 60) f.y += (60 - f.y) * Math.min(1, dt * 3);
  f.d += clamp(G.d - f.d, -0.12 * dt, 0.12 * dt); f.my += clamp(0.62 - f.my, -0.8 * dt, 0.8 * dt);
  u = m === 'H' ? 1.2 : 0.4 + Math.min(1, f.v / 12) * 0.8; f.am += (u - f.am) * Math.min(1, dt * 2);
  chain(f, K);
  /* rising to nose at the drops; every kiss leaves a ring, and whoever swims high draws a quiet wake */
  u = pg === 5 && Math.sin(t * 0.8 + i * 1.7) > 0.5 || (pg === 3 || pg === 0) && Math.sin(t * 0.37 + i * 1.6) > 0.93 ? 1 : 0; f.mo += clamp(u - f.mo, -5 * dt, 5 * dt); f.q -= dt; if (f.q < 0 && f.d < 0.2 && f.mo > 0.5) { f.q = 1.5; drop(f.x + Math.cos(f.th) * 2, f.y, 1.5, 1.3); }
  f.wk -= dt; if (f.wk < 0 && f.d < 0.16 && f.v > 4) { f.wk = 0.25; drop(f.x + Math.cos(f.th), f.y, 0.03 * f.v, 1.1); }
  if (LEAP[pg] && S.lt < 0 && S.ice < 0.02 && S.slush < 0.1 && i < 4 && i !== 1 && f.x > 38 && f.x < 50 && f.y < 41 && clear4(i, f.x - 8) && Math.cos(f.th) < -0.8 && f.v > 3) { S.lt = LEAP[pg] * (0.8 + 0.4 * hs(S.fn + fl(t))); f.lp = 1e-9; f.jx = f.x; f.jy = f.y; splash(f.x - 3, f.y - 1, 0.7); }
}
/* nobody lies where the leap comes down */
function clear4(i, x) { for (var j = 0, k, n; j < 5; j++) if (j !== i) for (n = S.K[j].n, k = 0; k < 22; k += 2) if (Math.abs(n[k] - x) < (pg === 6 ? 1.5 : 4) && Math.abs(n[k + 1] - 37) < 5) return 0; return 1; }
/* out of the pond towards the fall, and back with a splash whose rings cross the whole mirror */
function leap(f, K) {
  var u, x, y, v0 = f.lp; f.lp += dt / 1.35; u = f.lp; x = f.jx - 15 * u; y = f.jy + (36.5 - f.jy) * u - 56 * u * (1 - u); f.th = Math.atan2(y - f.y, x - f.x); f.x = x; f.y = y; f.my += clamp(1 - f.my, -3 * dt, 3 * dt); f.v = 14; f.d = 0; f.am = 0.9; f.mo = 0;
  chain(f, K); if (u >= 1) { f.lp = -1; splash(f.x, 37, 1.25); f.th = 2.7; f.v = 9; f.hu = 1; }
}
function koiAll() { var i; S.lt -= dt; ringTick(); for (i = 0; i < 5; i++) swim(S.K[i], i); }
function shadows() {
  var i, i3, c = mx(P.wb, ik, 0.5), a = 0.5 * by([1, 0.95, 0.8, 0.6, 0.4, 0.55, 0.4, 0.8, 0.5, 0.6, 0.8, 0.4]) + 0.1, x, y, u, v, p, k; SHM.fill(0); FSH.fill(0);
  for (i = 0; i < 5; i++) shadowOf(S.K[i], KOI[i]);
  for (k = 0; k < PADS.length; k++) { p = PADS[k]; for (y = -3; y <= 3; y++) for (x = -8; x <= 8; x++) { u = x / p[2]; v = y / p[3]; if (u * u + v * v < 1 && rn(S.pd[k][1]) + y + 4 < H && S.pd[k][0] + x + 3 >= 0 && S.pd[k][0] + x + 3 < W) SHM[(rn(S.pd[k][1]) + y + 4) * W + rn(S.pd[k][0]) + x + 3] = 1; } }
  for (i = 24 * W, i3 = i * 3; i < N; i++, i3 += 3) if (SHM[i] && i / W >= LV[i % W]) { F[i3] += (c[0] - F[i3]) * a; F[i3 + 1] += (c[1] - F[i3 + 1]) * a; F[i3 + 2] += (c[2] - F[i3 + 2]) * a; }
}
function shadowOf(f, K) { if (f.lp >= 0) return; var j, x, y, b, a, w0, z = sizeAt(f.y), off = (6 - f.d * 7) * z, n = f.n, m; for (j = 0; j < 10; j++) for (m = 0; m < 2; m++) { x = n[j * 2] + (n[j * 2 + 2] - n[j * 2]) * m * 0.5 + off * 0.55; y = n[j * 2 + 1] + (n[j * 2 + 3] - n[j * 2 + 1]) * m * 0.5 + off; w0 = K.w * z * BW[j * 2 + m] * 0.95; for (b = fl(y - w0 * 0.7); b <= y + w0 * 0.7; b++) for (a = fl(x - w0); a <= x + w0; a++) if (b > 24 && b < H && a >= 0 && a < W) SHM[b * W + a] = 1; } }
/* a fan of uneven torn plumes */
function splash(x, y, k) { S.sp.push([x, y, 1e-9, k]); drop(x, y + 1, 5 * k, 2.4); }
function splashes() { var i, p, j, u, h, x, k; for (i = 0; i < S.sp.length; i++) { p = S.sp[i]; p[2] += dt; if (p[2] > 0.95) { S.sp.splice(i--, 1); continue; } u = p[2]; for (j = -4; j <= 4; j++) { k = p[3]; h = k * (9 - Math.abs(j) * 1.3 + 5 * (hs(j * 3.1 + fl(p[0])) - 0.5)) * 3.4 * u * (1.02 - u); x = p[0] + j * k * (0.8 + u * 1.9); if (h > 1.5) { ln(x - j * 0.3, p[1] - h * 0.35, x, p[1] - h, foam); if (j % 2 === 0) q(x + (j > 0 ? 1 : -1), p[1] - h - 2, foam, 0.8); } } if (u < 0.5) wbar(p[0] - 5 * p[3], p[1], rn(10 * p[3]), foam, 0.9); } }
/* storm: waves break on the stones, one after another */
function breakers() { S.bz -= dt; if (S.bz < 0) { S.bn++; S.bz = 1.7 + 1.6 * hs(S.bn * 2.7); if (w[11] > 0.6) { var z = STN[2 + S.bn % 4]; splash(z[0] + z[2] * 0.7, z[1] + 1, 0.55 + 0.12 * (S.bn % 4)); } } }

/* ---- leaves: willow leaves and petals drift, in wind they fly ---- */
function leaf(x, y, i, a) { var c = tone(i % 4 === 1 ? [250, 176, 196] : i % 3 ? [250, 206, 92] : [240, 148, 76], 0.12), f = fl(a) & 3; if (f === 0) bar(x, y, 3, 1, c); else if (f === 1) { q(x, y, c); q(x + 1, y + 1, c); q(x + 1, y, c); } else if (f === 2) bar(x, y, 1, 2, c); else { q(x + 1, y, c); q(x, y + 1, c); q(x, y, c); } }
function leaves() {
  var a = S.lf, i, x, y, u, l, qn; if (a > 0.05) for (i = 0; i < 11; i++) { if (hs(i * 4.7) > a) continue; x = 134 - mod(hs(i * 2.9) * 144 + S.lx * (0.8 + 0.5 * hs(i)), 144); y = 33 + (i * 5.7) % 26; if (!wet1(x, y)) continue; bar(x, y, 3, 1, tone(i % 3 ? [250, 206, 92] : [240, 148, 76], 0.12)); q(x + 1, y - 1, tone(i % 3 ? [220, 164, 80] : [212, 112, 72], 0.1)); }
  qn = pg === 2 ? 1 : pg === 11 ? 0.7 : pg === 3 ? 0.25 : 0; if (S.tk < 1.5) qn = 0; if (!live('lv', qn)) return;
  for (i = 0; i < 26; i++) { u = S.ly * (0.3 + 0.03 * (i % 5)) + i * 0.618; l = fl(u); if (!drops('lv', i, l, qn)) continue; u -= l; x = 134 - u * 150; y = 6 + hs(i * 3 + l * 1.7) * 30 + 16 * u * u + 3 * Math.sin(u * 14 + i); if (y < 60) leaf(x, y, i, u * 22 + i); }
}
/* fog: something very large and very old passes deep under the others */
function great() {
  var a = S.gt, u, y, i, h, c = mx(P.wb, ik, 0.5), dx, wv, v, k; if (a < 0.02) return; u = mod(S.gx, 1); dx = 140 - u * 230;
  for (y = 34; y < 62; y++) { wv = 1.2 * Math.sin(y * 1.27 + t * 1.6); for (i = 0; i < 66; i++) { h = i < 46 ? 7.5 * Math.sqrt(Math.sin(PI * clamp((i + 2) / 62, 0, 1))) * (i < 8 ? 0.6 + i * 0.05 : 1) : 1.4 + (i - 46) * 0.42; v = Math.abs(y - 48 - 3 * Math.sin(u * 7 + i * 0.05) - i * 0.06 * Math.sin(t * 0.9 - i * 0.07)); if (v > h + 0.6 || (i > 50 && v < (i - 50) * 0.55)) continue; k = a * (v > h - 0.8 ? 0.5 : 1) * (1 - 0.85 * sm(i + 3 * hs(y * 3.7), 50, 66)) * (0.35 + 0.65 * sm(i, 0, 6)); wq(rn(dx + i + wv), y, c, k); } }
}
/* mist lies on the water in banks, one behind the other, each with a torn upper edge */
var MB = [[-20, 21, 120, 7, 2.2, 0.8], [70, 27, 96, 7, -1.7, 0.72], [10, 35, 84, 6, 2.9, 0.55], [100, 43, 90, 6, -2.4, 0.42]];
function mist(k0, k1) { var a = w[4], c = mx(P.s3, P.s2, 0.15), hi = mx(c, [255, 255, 255], 0.24 * wd + 0.08), i, b, X, x, y, h, e, u; if (a < 0.02) return; for (i = k0; i < k1; i++) { b = MB[i]; X = mod(b[0] + t * b[4] + 130, 262) - 130; for (x = Math.max(0, fl(X)); x < Math.min(W, X + b[2]); x++) { u = (x - X) / b[2]; e = Math.min(1, Math.min(u, 1 - u) * 5); h = b[3] * e + 1.6 * Math.sin(x * 0.11 + i * 2 + t * 0.12) + 1.6 * (vn(x * 0.3, i, 50) - 0.5); for (y = 0; y < h; y++) q(x, b[1] + y - h * 0.5, y < 2 ? hi : c, b[5] * a * e * (y > h - 3 ? 0.55 : 1)); } } }
var QX = new Float64Array(56), QY = new Float64Array(56), QA = new Float64Array(56), QB = new Float64Array(56), CP = [0, 0, 0, 0, 0, 0, 0, 0, 0];
function drawKoi(f, i) {
  var K = KOI[i], z = sizeAt(f.y), L = K.L * z, wd0 = K.w * z, m = Math.min(54, rn(L * 1.35)), n = f.n, j, s, u, a, x, y, dx, dy, d, best, bi, x0 = 999, x1 = -999, y0 = 999, y1 = -999, wv, dp = f.lp >= 0 ? 0 : clamp(f.d, 0, 0.9), wc = mx(P.wb, P.wa, 0.35), v, hw, c, air = f.lp >= 0, tl, A = 0.24 + amb(f.x) * 0.8, lit, i3, up, sv, rim = mx(P.lo, [255, 255, 255], 0.3), ra = Math.min(0.75, 0.6 * sunV + 0.45 * moonV + 0.7 * FL) * (1 - dp), old = i === 1, L0 = L;
  for (j = 0; j < 6; j++) CP[j] = mx(tone(K.c[j], A), wc, dp * 0.9); if (i === 3) CP[0] = mx(CP[0], CP[4], 0.3 - 0.2 * wd); CP[6] = mx(CP[5], wc, 0.25); CP[7] = mx(CP[4], wc, 0.22);
  for (j = 0; j < m; j++) {
    s = j / (m - 1) * 10; a = Math.min(9, fl(s)); u = s - a; dx = n[a * 2] - n[a * 2 + 2]; dy = n[a * 2 + 1] - n[a * 2 + 3]; d = Math.sqrt(dx * dx + dy * dy) || 1; dx /= d; dy /= d; s /= 10;
    wv = (0.08 + s * s * 2.1) * f.am * z * Math.sin(f.ph - s * 4.6) * (K.L > 20 ? 1 : 0.7); x = n[a * 2] - (n[a * 2] - n[a * 2 + 2]) * u; y = n[a * 2 + 1] - (n[a * 2 + 1] - n[a * 2 + 3]) * u; x += -dy * wv; y += dx * wv; QX[j] = x; QY[j] = y; QA[j] = dx; QB[j] = dy; if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
  }
  /* side fins, paddling */
  for (j = 0; j < 2; j++) { bi = rn(m * 0.25); u = j ? 1 : -1; s = 1 + 0.35 * Math.sin(f.ph * 0.6 + j * 2); fin(QX[bi], QY[bi], -QA[bi] * s - QB[bi] * u, -QB[bi] * s + QA[bi] * u, wd0 * 0.8, wd0 * (old ? 1.35 : 1.15) + 0.4, QA[bi], QB[bi], CP[7]); bi = rn(m * 0.55); fin(QX[bi], QY[bi], -QA[bi] * 1.7 - QB[bi] * u, -QB[bi] * 1.7 + QA[bi] * u, wd0 * 0.5, wd0 * 0.6, QA[bi], QB[bi], CP[7]); }
  x0 = Math.max(0, fl(x0 - wd0 - 2)); x1 = Math.min(W - 1, Math.ceil(x1 + wd0 + 2)); y0 = Math.max(0, fl(y0 - wd0 - 2)); y1 = Math.min(H - 1, Math.ceil(y1 + wd0 + 2)); lit = (wd0 + 1.2) * (wd0 + 1.2);
  body(f, i, K, x0, x1, y0, y1, m, wd0, lit, ra, rim, L0, air, wc);
  /* open mouth, eyes */
  dx = QA[0]; dy = QB[0]; if (f.mo > 0.4 && wd0 > 2.8) { x = QX[0] + dx * 0.4; y = QY[0] + dy * 0.4; bar(x - 1, y - 1, 3, 2, CP[4]); bar(x, y - 1, 1, 1, CP[5]); bar(x - 0, y, 1, 1, CP[5]); }
  j = rn(m * 0.12); u = wd0 * 0.72; if (wd0 > 2) { q(QX[j] - QB[j] * u, QY[j] + QA[j] * u, CP[5]); q(QX[j] + QB[j] * u, QY[j] - QA[j] * u, CP[5]); }
}
function fin(x, y, ux, uy, r0, len, ax, ay, c) { var i, d = Math.sqrt(ux * ux + uy * uy) || 1, k; ux /= d; uy /= d; for (i = 0; i <= len; i += 0.6) { k = i / len; q(x + ux * (r0 + i), y + uy * (r0 + i), c, 0.9); if (k < 0.95) q(x + ux * (r0 + i) - ax * (0.8 + k), y + uy * (r0 + i) - ay * (0.8 + k), c, 0.8); if (len > 3 && k > 0.2 && k < 0.8) q(x + ux * (r0 + i) - ax * (1.6 + k), y + uy * (r0 + i) - ay * (1.6 + k), c, 0.65); } }
function body(f, i, K, x0, x1, y0, y1, m, wd0, lit, ra, rim, L, air, wc) {
  var x, y, j, dx, dy, d, best, bi, s, v, hw, c, k, i3, e, a, up, far = (wd0 + 4) * (wd0 + 4);
  for (y = y0; y <= y1; y++) for (x = x0; x <= x1; x++) {
    best = far; bi = -1; for (j = 2; j < m + 2; j += 4) { k = j < m ? j : m - 1; dx = x + 0.5 - QX[k]; dy = y + 0.5 - QY[k]; d = dx * dx + dy * dy; if (d < best) { best = d; bi = k; } } if (bi < 0) continue; j = bi > 2 ? bi - 3 : 0; e = bi + 3 < m ? bi + 3 : m - 1; best = lit; bi = -1; for (; j <= e; j++) { dx = x + 0.5 - QX[j]; dy = y + 0.5 - QY[j]; d = dx * dx + dy * dy; if (d < best) { best = d; bi = j; } } if (bi < 0) continue;
    dx = x + 0.5 - QX[bi]; dy = y + 0.5 - QY[bi]; v = -dx * QB[bi] + dy * QA[bi]; e = dx * QA[bi] + dy * QB[bi]; if ((bi === 0 && e > 0.6) || (bi === m - 1 && e < -0.6)) continue; s = bi / (m - 1); up = -QA[bi] * (v < 0 ? -1 : 1); /* >0 : this flank faces up the picture */
    k = s * 20; hw = (BW[fl(k)] + (BW[Math.min(20, fl(k) + 1)] - BW[fl(k)]) * (k - fl(k))) * wd0; a = 1; d = v < 0 ? -v : v;
    if (s > 0.83) { hw = wd0 * (0.26 + (s - 0.83) * 5.2 * (i === 4 ? 0.8 : 1)); if (hw > wd0 * 0.98) hw = wd0 * 0.98; if (d > hw || (s > 0.93 && d < (s - 0.93) * wd0 * 7)) continue; if (i === 2 && v > 0 && s > 0.9 && d > wd0 * 0.35) continue; c = d < 0.7 && s < 0.9 ? CP[0] : CP[7]; }
    else if (d <= hw) { k = pat(i, s, v / hw, L); c = CP[k]; if (d > hw - 1.05 && up <= 0) c = k === 2 ? (i === 3 ? CP[4] : CP[3]) : k === 3 ? CP[3] : CP[1]; if (i === 1 && k === 4) c = CP[4]; if (d < 0.55 && s > 0.34 && s < 0.66 && i !== 1) c = mx(c, CP[6], 0.3); if (ra > 0.02 && up > 0 && d > hw - 1.1) c = mx(c, rim, ra); }
    else if (d <= hw + 0.75) { c = CP[6]; a = air ? 0.9 : 0.62; } else continue;
    if (air && y > f.jy) { c = mx(c, wc, 0.5); }
    i3 = y * W + x; FSH[i3] = 1; i3 *= 3; F[i3] += (c[0] - F[i3]) * a; F[i3 + 1] += (c[1] - F[i3 + 1]) * a; F[i3 + 2] += (c[2] - F[i3 + 2]) * a;
  }
}
function veil(y0, y1, a, c) { if (a < 0.02) return; for (var y = y0; y < y1; y++) for (var x = 0, i = y * W * 3, v = a * Math.min(1, (y - y0 + 1) / 5) * Math.min(1, (y1 - y) / 5); x < W; x++, i += 3) { F[i] += (c[0] - F[i]) * v; F[i + 1] += (c[1] - F[i + 1]) * v; F[i + 2] += (c[2] - F[i + 2]) * v; } }
function shade(x, y) { return sm(Math.abs(mod(x + (y - 32) * 0.7 - S.pool + 70, 140) - 70) + 5 * Math.sin(y * 0.3 + x * 0.05) - 30, 0, 7); }
function cloudShade() { var a = w[1] * (0.27 * wd + 0.3 * wn + 0.26 * wu), x, y, v, n; if (a < 0.02) return; for (y = 21; y < H; y++) for (x = 0; x < W; x += 2) { v = shade(x, y) * a; if (v < 0.01) continue; n = (y * W + x) * 3; F[n] *= 1 - v * 1.1; F[n + 1] *= 1 - v; F[n + 2] *= 1 - v * 0.66; F[n + 3] *= 1 - v * 1.1; F[n + 4] *= 1 - v; F[n + 5] *= 1 - v * 0.66; } }
function drops(id, i, lap, qn) { var a = S.DF[id] || (S.DF[id] = []), e = a[i]; if (!e) e = a[i] = [lap, S.settled && hs(i * 5.3 + 2) < qn]; else if (e[0] !== lap) { e[0] = lap; e[1] = hs(i * 5.3 + 2 + lap * 0.7) < qn; } if (e[1]) S.LV[id] = S.now; return e[1]; }
function live(id, qn) { return qn > 0.01 || S.LV[id] >= S.now - 1; }
function streaks(id, n, qn, v0, v1, sl, len, pale, dk, a0, a1) { if (!live(id, qn)) return; var i, v, u, l, y, x, j; for (i = 0; i < n; i++) { v = i % 3 ? v0 : v1; u = t * v / 90 + (i * 0.618034) % 1; l = fl(u); if (!drops(id, i, l, qn)) continue; y = fl((u - l) * 90) - 15; x = fl(hs(i * 1.9 + l * 3.7) * (W + sl * 78) - (y + 15) * sl); if (y > 60 - (i * 7) % 18) continue; for (j = 0; j < len - (i % 3 ? 0 : 3); j++) q(x - fl(j * sl), y + j, i % 3 ? pale : dk, i % 3 ? a0 : a1); } }
function weather() {
  var pale = mx(foam, [255, 255, 255], 0.4 * wd), dk = mx(P.h2, ik, 0.35);
  streaks('rain', 66, r[5], 66, 56, 0.28, 8, pale, dk, 0.6, 0.45); streaks('pour', 124, r[6], 108, 88, 0.0, 14, pale, dk, 0.5, 0.3); streaks('gale', 104, r[11], 96, 80, 0.92, 9, pale, dk, 0.56, 0.42);
  if (live('hail', r[7])) hail(pale); if (live('sleet', r[8])) sleet(pale); if (live('snow', r[9])) flakes(pale);
}
function roofY(x) { return x > 63 && x < 109 ? (x < 71 || x > 101 ? 7 : 4) : 0; }
function hail(pale) { var i, u, l, x, y, v, a, j, gy; for (i = 0; i < 50; i++) { u = t * (0.95 + (i % 5) * 0.06) + (i * 0.618034) % 1; l = fl(u); if (!drops('hail', i, l, r[7])) continue; u -= l; x = hs(i * 1.9 + l * 3.7) * 134; gy = i % 2 && roofY(x - 5) || 27 + hs(i * 2.3 + l) * 34; if (i % 5 === 0) { j = STN[2 + (i + l) % 4]; x = j[0] + 5; gy = j[1]; } v = 0.62; if (u < v) { a = -4 + (gy + 4) * u / v; j = x - 5 * u / v; } else { if (gy > 26 && i % 5 && wet1(x - 5, gy)) { if (u < 0.76) { wbar(x - 6, gy, 3, foam, 0.8); q(x - 5, gy - 2, foam); q(x - 7, gy - 1, foam); q(x - 3, gy - 1, foam); } continue; } u = (u - v) / (1 - v); a = gy - 24 * u * (1 - u) * (0.6 + 0.6 * hs(i)); j = x - 5 + (hs(i * 3 + l) - 0.6) * 9 * u; } bar(j, a, 2, 2, pale); } }
function sleet(pale) { var i, u, l, x, y, v, j; for (i = 0; i < 72; i++) { v = i % 2 ? 40 : 54; u = t * v / 84 + (i * 0.618034) % 1; l = fl(u); if (!drops('sleet', i, l, r[8])) continue; y = fl((u - l) * 84) - 10; x = fl(hs(i * 1.9 + l * 3.7) * 160 - (y + 10) * 0.42); if (y > 60 - (i * 7) % 18) continue; if (i % 2) { q(x, y, pale, 0.9); q(x + 1, y, pale, 0.9); q(x, y + 1, pale, 0.7); } else for (j = 0; j < 4; j++) q(x - fl(j * 0.5), y + j, pale, 0.55); } }
function flakes(pale) { var i, u, l, x, y, v; for (i = 0; i < 74; i++) { v = 6.5 + i % 6; u = t * v / 74 + (i * 0.7549) % 1; l = fl(u); if (!drops('snow', i, l, r[9])) continue; y = (u - l) * 74 - 4; x = hs(i * 1.9 + l * 3.7) * 134 - 2 + Math.sin(t * 0.7 + i) * 2.4 - y * 0.08; if (y > 60 - (i * 7) % 18) continue; if (i % 5 < 2) bar(x, y, 2, 2, pale); else q(x, y, pale, 0.95); } }

function share(v) { var z = 1e-9, i, o = SHR; for (i = 0; i < v.length; i++) { var a = v[i]; a = a < 0.005 ? 0 : a * a * (3 - 2 * a); z += a; o[i] = a; } for (i = 0; i < v.length; i++) o[i] /= z; return o; }
var SHR = new Float64Array(12);
function one(n) { var o = new Float64Array(12); o[n] = 1; return o; }
var LVL = [0, 0, 0, 0, 0, 0.5, 2.6, 0, 0.3, 0, 0, 1], WET = [0, 0, 0, 0, 0.2, 1, 1, 0.1, 0.8, 0, 0, 1], CHO = [0.08, 0.12, 0.6, 0.08, 0.02, 0.12, 0.25, 0.2, 0.16, 0.05, 0.0, 0.9];
var LEA = [0.1, 0.12, 0.62, 0.08, 0.02, 0.12, 0.16, 0.14, 0.14, 0.04, 0.0, 0.92], GAM = [0.08, 0.14, 0.55, 0.06, 0.02, 0.07, 0.06, 0.12, 0.08, 0.04, 0.0, 0.4], WI = [0.12, 0.16, 0.85, 0.12, 0.03, 0.18, 0.2, 0.25, 0.25, 0.08, 0.02, 1], FW = [1, 1, 0.95, 0.95, 0.9, 1.3, 2.3, 1, 0.9, 0.55, 0.9, 1.7], BLO = [[2, 2, 2, 2, 1, 1, 0, 0, 0, 0, 2, 0], [1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 0], [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]];
var LMP = [[0, 0, 0, 0, 0.7, 0.85, 1, 0, 0.9, 0.4, 0, 1], [1, 1, 0.9, 1, 1, 1, 1, 1, 1, 1, 0.8, 1], [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0.8, 1]];
var PG = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
function palette() { var j, h, i, n, u, a = S.ha; for (j = 0; j < 14; j++) { var c0 = 1e-7, c1 = 1e-7, c2 = 1e-7; for (h = 0; h < 3; h++) if (a[h] > 0) for (i = 0; i < 12; i++) if (w[i] > 0) { n = a[h] * w[i]; u = PAL[h][i][j]; c0 += u[0] * n; c1 += u[1] * n; c2 += u[2] * n; } P[PN[j]] = [c0, c1, c2]; } }
function setup() {
  var i, k, a, E = 1e-9;
  S = { v: one(pg), r: one(pg), hv: one(T3), wv: new Float64Array(12), ha: new Float64Array(3), kd: pg, th: T3, tk: 99.01, t: 20.01, now: 1, bg: [], h: new Float32Array(N), u: new Float32Array(N), acc: E, da: E, dn: 0, tp: 0.3, tn: 0, sun: [-14.01, SY + E, 34.01][T3], moon: [36.01, 36.01, MY + E][T3], lvl: LVL[pg] + E, sn: (pg === 9 ? 1 : 0) + E, slush: (pg === 8 ? 1 : 0) + E, ice: (pg === 9 ? 1.07 : pg === 8 ? 0.26 : 0) + E, pile: (pg === 7 ? 1 : 0) + E, wet: WET[pg] + E, lf: (pg === 3 || pg === 2 ? 1 : 0) + E, gt: (pg === 4 ? 0.55 : 0) + E, gx: 0.3, chop: CHO[pg] + E, ln: LEA[pg] + E, ga: GAM[pg] + E, fw: FW[pg], fp: E, lamp: LMP[T3][pg] + E, fl: BLO[T3][pg] + E, bow: E, wr: 0, DF: {}, LV: {}, cx: 24.01, gp: 2.01, wx: E, lx: E, ly: 3.01, fz: 1.6, f0: 9.01, fn: 0, K: [], sp: [], pd: [], sz: 4.5, sa: 99.01, sd: 1, bz: 1.01, bn: 0, rs: 100.01, os: [0, RQ / 4, RQ / 2, RQ * 0.75], fm: 1, sp0: SPD[pg] + E, lt: 3.01, fresh: 1, settled: 1, pool: 52.01 };
  for (i = 0; i < PADS.length; i++) S.pd.push([PADS[i][0] + E, PADS[i][1] + E]); return S;
}
/* fish and water have been here for a while when the picture opens */
function warmUp() { var a = dt, i, k, l = S.lt; dt = 0.05; WIND = WI[pg]; for (i = 0; i < W; i++) LV[i] = SHO[i] - S.lvl; for (i = 0; i < 5; i++) S.K.push(newKoi(i)); S.fresh = 0; for (i = 0; i < 700; i++) { t = S.t - 35 + i * 0.05; S.lt = 9; ringTick(); for (k = 0; k < 5; k++) swim(S.K[k], k); } S.lt = l; for (i = 0; i < 60; i++) ripple(); t = S.t; dt = a; }
function begin(c, o) {
  var k = wk(c, o), i, a, u, born = 0; S = c.st.kpd; F = fb; dt = k.dt; GL.length = 0; mem = {};
  pg = PG[o.page]; if (pg === undefined) pg = o.wx === 'storm' ? 11 : o.wx === 'rain' ? 5 : o.wx === 'snow' ? 9 : o.wind >= (S && S.kd === 2 ? 16 : 20) ? 2 : o.wx === 'cloudy' ? 3 : 0;
  T3 = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0;
  if (!S) { c.st.kpd = setup(); born = 1; }
  S.t += dt; S.now++; t = S.t; if (S.kd !== pg) { S.wr = S.kd >= 5 && S.kd <= 8 && pg < 2 || S.wr && pg < 2 ? 1 : 0; if (!(S.kd < 2 && pg < 2)) S.tk = 0; S.settled = 0; } S.th = T3; S.tk += dt; S.kd = pg;
  for (i = 0; i < 12; i++) { S.v[i] += ((i === pg ? 1 : 0) - S.v[i]) * (1 - Math.exp(-dt * 0.21)); S.r[i] = clamp(S.r[i] + (i === pg ? (S.tk > 3 ? dt / 8 : 0) : -dt / 8), 0, 1); }
  r = S.r; a = share(S.v); for (i = 0; i < 12; i++) S.wv[i] = a[i]; w = S.wv; for (i = 0; i < 3; i++) S.hv[i] = clamp(S.hv[i] + (i === T3 ? dt : -dt) / 10, 0, 1); a = share(S.hv); for (i = 0; i < 3; i++) S.ha[i] = a[i]; wd = S.ha[0]; wu = S.ha[1]; wn = S.ha[2];
  P = {}; palette(); if (born) warmUp();
  ik = mx(mx(P.h2, P.wb, 0.5), [18, 14, 58], 0.62); foam = mx(mx(P.sn, [255, 255, 255], 0.5 * wd), P.wa, 0.12);
  sunV = wu * by([1, 0.95, 1, 0, 0.45, 0, 0, 1, 0, 0, 0.5, 0]); moonV = wn * by([1, 0.95, 0.95, 0, 0.3, 0, 0, 0.9, 0, 0, 0, 0]);
  dark = wu * by([0.22, 0.22, 0.24, 0.24, 0.16, 0.24, 0.26, 0.22, 0.24, 0.16, 0.24, 0.3]) + wn * by([0.3, 0.28, 0.3, 0.32, 0.26, 0.32, 0.32, 0.22, 0.32, 0.22, 0.28, 0.36]) + wd * by([0, 0, 0, 0.05, 0.05, 0.07, 0.13, 0, 0.11, 0, 0, 0.13]);
  WIND = by(WI); S.ln = by(LEA); S.ga = by(GAM); S.chop = by(CHO); S.fw = by(FW); S.gp += dt * (0.5 + 1.9 * WIND); S.wx += dt * (1.6 + 9 * WIND); S.fp += dt * (15 + 6 * S.fw); S.lx += dt * (1 + 6 * WIND * WIND); S.ly += dt * (0.4 + 0.8 * WIND);
  u = S.tk > 5 ? 1 : 0; to('lvl', LVL[pg], 0.35 * u); to('sn', pg === 9 ? 1 : 0, 0.085 * u); to('slush', pg === 8 ? 1 : 0, 0.09 * u); to('ice', pg === 9 ? 1.07 : pg === 8 ? 0.26 : 0, 0.085 * u); to('pile', pg === 7 ? 1 : 0, 0.08 * u); to('wet', WET[pg], 0.1 * u); to('lf', pg === 3 || pg === 2 ? 1 : 0, 0.1); to('gt', pg === 4 ? 0.55 : 0, 0.06); to('lamp', LMP[T3][pg], 0.3); to('fl', BLO[T3][pg], 0.2);
  S.cx += dt * (0.8 + 1.5 * w[2] + 1.4 * w[11]); S.gx += dt / 34; S.pool += dt * 4;
}

W3.add({ id: 'koipond', name: 'Koi Pond', how: 'We lean over a clear garden pond: five koi, each with its own pattern, glide over pebbles, under lily pads and through the mirrored sky. Every raindrop, leap and willow tip sends rings across the reflections of a pavilion with paper windows. Lotus open by day and close at dusk; the pond floods over the stepping stones, freezes, wrinkles and lies under mist',
  ev: [{ id: 'kiss', mean: 600, dur: 6, night: true, ok: function (z) { return !z.snow; }, draw: function (e) { for (var i = 0; i < 3; i++) { var g = clamp(e.p * 1.4 - i * 0.18, 0, 1); if (g > 0 && g < 1) ering(48, 45, 2 + g * 11, 1 + g * 3, '#e8f0ff', 0.55 * (1 - g)); } } }],
  draw: function (c, o) {
    begin(c, o); var ff = w[4], fc = mx(P.s2, P.s3, 0.5), hz = r[6] * 0.24 + r[5] * 0.05, i, k;
    sky(); land(); fall0(); trunk(); willow(0); veil(6, 34, 0.42 * ff + hz, fc); mist(0, 1); pavilion(); veil(10, 34, 0.16 * ff, fc); spouts(); slide();
    simulate(); koiAll(); breakers(); bottom(); great(); shadows();
    for (k = 0; k < 5; k++) { i = [1, 4, 3, 2, 0][k]; if (S.K[i].lp < 0) drawKoi(S.K[i], i); }
    surface(); lightOn(); chopLines(); iceLayer(); fallFoot(); stones(); pads(); leaves(); for (i = 0; i < 4; i++) if (S.K[i].lp >= 0) drawKoi(S.K[i], i); splashes(); willow(1);
    mist(1, 4); cloudShade();
    for (i = 0; i < GL.length; i++) glo(GL[i][0], GL[i][1], GL[i][2], GL[i][3], GL[i][4]);
    weather();
  } });
})(Math);
