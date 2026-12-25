/* Moonlit Geese: a wide reed marsh with tall plume grass close in front, a huge low moon, a crooked jetty with a moored boat, a far thatched farmhouse and six wild geese, each of its own kind. */
(function (Math) {
var W = 128, H = 64, PI = Math.PI, TAU = PI * 2, fl = Math.floor, rn = Math.round, F, HOR = 31, SX = 52, SY = 24, MX = 84, MY = 20, MR = 19, DX = 85, DY = 14;
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function sm(p, a, b) { var t = clamp((p - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }
function hs(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mx(a, b, t) { return [a[0] + (b[0] - a[0]) * t + 1e-9, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
function mod(a, b) { return ((a % b) + b) % b; }
function q(x, y, c, a) { x = fl(x); y = fl(y); if (x < 0 || y < 0 || x >= W || y >= H) return; var i = (y * W + x) * 3; if (a === undefined || a >= 1) { F[i] = c[0]; F[i + 1] = c[1]; F[i + 2] = c[2]; } else if (a > 0) { F[i] += (c[0] - F[i]) * a; F[i + 1] += (c[1] - F[i + 1]) * a; F[i + 2] += (c[2] - F[i + 2]) * a; } }
function bar(x, y, w, h, c, a) { x = rn(x); y = rn(y); for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) q(x + i, y + j, c, a); }
function ln(x0, y0, x1, y1, c, a) { x0 = rn(x0); y0 = rn(y0); x1 = rn(x1); y1 = rn(y1); var n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0)), i; for (i = 0; i <= n; i++) q(rn(lerp(x0, x1, n ? i / n : 0)), rn(lerp(y0, y1, n ? i / n : 0)), c, a); }
function poly(p, c, yMax) {
  var y, i, j, n = p.length, xs, a, b, x, y0 = 99, y1 = -99;
  for (i = 0; i < n; i++) { y0 = Math.min(y0, p[i][1]); y1 = Math.max(y1, p[i][1]); }
  for (y = Math.max(0, fl(y0)); y < Math.min(yMax || H, Math.ceil(y1)); y++) { xs = []; for (i = 0, j = n - 1; i < n; j = i++) { a = p[i]; b = p[j]; if ((a[1] > y + 0.5) !== (b[1] > y + 0.5)) xs.push(a[0] + (y + 0.5 - a[1]) * (b[0] - a[0]) / (b[1] - a[1])); } xs.sort(function (m, k) { return m - k; }); for (i = 0; i + 1 < xs.length; i += 2) for (x = rn(xs[i]), b = rn(xs[i + 1]); x < b; x++) q(x, y, c); }
}
var GM = {};
function glo(cx, cy, r, c, a) {
  cx = rn(cx); cy = rn(cy); var g = GM[r], n = 2 * r + 1, x, y, d, i; if (a <= 0.01) return;
  if (!g) { g = GM[r] = new Float32Array(n * n); for (y = -r; y <= r; y++) for (x = -r; x <= r; x++) { d = Math.max(0, 1 - Math.sqrt(x * x + y * y) / r); g[(y + r) * n + x + r] = d * d * (1.6 - 0.6 * d); } }
  for (y = Math.max(0, cy - r); y <= Math.min(H - 1, cy + r); y++) for (x = Math.max(0, cx - r); x <= Math.min(W - 1, cx + r); x++) { d = g[(y - cy + r) * n + x - cx + r] * a; if (!d) continue; i = (y * W + x) * 3; F[i] += c[0] * d * (1 - F[i] / 255); F[i + 1] += c[1] * d * (1 - F[i + 1] / 255); F[i + 2] += c[2] * d * (1 - F[i + 2] / 255); }
}
function disc(cx, cy, r, c, a, y1) { for (var y = Math.ceil(cy - r); y <= cy + r; y++) { if (y >= y1) break; var h = Math.sqrt(Math.max(0, r * r - (y - cy) * (y - cy))), x = Math.ceil(cx - h); for (; x <= cx + h; x++) q(x, y, c, a); } }
function vn(x, y, s) { var a = fl(x), b = fl(y), u = x - a, v = y - b, k = s * 57.3; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); return lerp(lerp(hs(a + b * 71.7 + k), hs(a + 1 + b * 71.7 + k), u), lerp(hs(a + (b + 1) * 71.7 + k), hs(a + 1 + (b + 1) * 71.7 + k), u), v); }
function fbm(x, y, s) { return vn(x, y, s) * 0.5 + vn(x * 2.1, y * 2.1, s + 3) * 0.27 + vn(x * 4.3, y * 4.3, s + 7) * 0.15 + vn(x * 8.7, y * 8.7, s + 11) * 0.08 - 0.5; }
function rgb(o) { for (var z in o) if (typeof o[z] === 'string') o[z] = C('#' + o[z]); return o; }

/* ---- the prints. One row per weather: clear partly windy cloudy fog rain downpour hail sleet snow lightning storm.
   sky at y 0 8 16 24 31 | far hill, near hill | water far, near | bank lit, dark | reed lit, dark | plume, shade | low light, white ---- */
var PAL = [[
 '3c9cc8 78c4d4 b4e0d4 ecf0d0 fce4c0|94bccc 60a0a8|a8dcd0 2c9ca4|a8d47c 5cb07c|e4c86c 5ca070|fcecc8 e8b890|fff4c8 fcfcfc',
 '2478d0 4ca4e4 8cccf0 c4e8f0 ecf4e4|80a8d4 5090ac|8cd0ec 2888c4|c4e06c 60b868|f0d464 50a464|fff8e0 f0c088|fff8d0 ffffff',
 '6c8ce0 94b4ec c0d8f0 f4e4d8 fcd4b0|b4acd0 8494bc|a8c8e4 4878b8|dcdc80 94bc74|fcdc7c b89c70|fff4dc f4b888|fff0c0 fffcf8',
 'a4acb4 b8bec2 cccecc dcdad0 e6decc|a4b0b4 809899|bccac6 7898a4|acc098 80a088|d0c094 889c84|ece4d0 ccb09c|f4e8cc f8f8f4',
 'd0dcde dae4e2 e4eae2 ecece0 f0ece0|ccdada b4caca|dce6e0 a4c0c4|bccfb0 94b4a4|d0ccac 90a89c|f0ead8 d4c4b4|fff8e0 fcfcf8',
 '3c7084 50888e 74a49a a0c0aa c8d4b6|709ca0 4c7e84|8cb4ac 38747f|8cbc7c 509074|c8b878 508069|dcccA4 b49888|e8e4b8 e8f4f0',
 '7c80a0 8a8eac 989cb6 a6aabe b2b6c4|9498b2 7c84a0|a8acc2 6c749a|84a49a 648690|b0a898 647c84|c4b8b0 9894a4|d8d8dc e8ecf8',
 '2c5cbc 5c90e0 98c4f4 d0e8fa f4f8f4|90acdc 6084c0|b8e0f4 3c7cbc|a4d8a4 5cac98|ecd47c 609c88|fcf0d8 dcac90|fffce0 ffffff',
 '86828e 9a949e aea8ae c0b8b8 cec6be|a8a4b0 88889a|b4b4bc 787c92|a0a898 7c888c|bcac94 787c84|d4c8bc aca0a4|dcd4c8 f0f0f2',
 '88acd8 a4c0e4 c0d4ee dae6f4 f0f0f4|bccce6 94b0d2|9cc2de 4c84b4|a8c8b8 7ca8a4|e4d094 809ea4|fcf4e4 dcc0b0|fff4e0 fcfcff',
 '2c84a0 58b0b0 98d4b4 d8eeb4 fcf2ac|78a8b4 50849c|bce4bc 3c889c|acd474 58a478|f4dc6c 58986c|fcf4cc e8b488|fffcc0 fcfcf0',
 '5a5e7c 666c8a 747e94 98a098 e4dc9c|6c768e 566480|8c9898 56687e|7c9c84 587c78|bcb084 587068|d0c4a0 948c8c|f8eca8 e8f0f0'],[
 '1c5a74 40887e 9cb47c ecc668 ffdc7c|588880 34606c|f0cc74 2c6874|7c9c64 34645c|f4bc54 40604c|ffe0a0 d88c58|ffe088 fff0d0',
 '2868b0 5c98c8 a4bccc f4bcA8 ffcc94|7484b0 505f94|f0bca4 385f9c|84a08c 446c8c|f8b484 506884|ffdcc0 dc8c84|ffd098 fff0e4',
 '305080 58708e a88880 f0964c ffc448|74708c 484c74|f4a458 344c78|a88c60 4c5868|ffb44c 5c5458|ffe0a4 e47c44|ffcc58 ffecc8',
 '4c5468 5c6474 706f7c 8c8280 b09888|646878 4a5266|a4948c 4c586c|707c70 4a5a62|b09874 4c545c|ccb4a0 907878|f0b468 ece4dc',
 'b08c84 c49c88 d8b090 ecc49c f8d8a8|cca898 b48c8c|e8bc98 a88488|bca488 948080|d8b080 947c78|fce0b8 d4a48c|ffe8a8 fff4dc',
 '1c4854 2c6064 4c8074 80a484 b8bc84|508078 305c60|90ac88 24545c|6c9c70 34685c|b8a868 345c54|d4c494 9c8470|ecd890 dcecd8',
 '404068 4c4e78 5e6288 767896 9090a4|686c90 505478|80849e 484c74|60787c 445868|90887c 445064|b0a4a0 7c7488|e8c890 d0d4ec',
 '34306c 50488c 8c6c98 eCAC80 ffe47c|7460a0 4c447c|f8cc80 443c7c|84986c 4c5478|fccc64 505074|ffecb4 e08c70|fff08c fff8e8',
 '544c5c 686070 807884 a09292 c4ac98|787080 5a5668|a4989a 504c62|747870 545864|a89078 545460|c8b4a4 8c7c84|f0b870 e8e4e4',
 '3c58a4 6c80c0 a8a4d4 ecc0cc fcd8c4|9c9ccc 7078b0|d8b4cc 3c5898|889cb0 5c749c|e8b498 64709c|fce8dc c898ac|ffd8b8 f4f0fc',
 '2c3478 4c5498 8078a8 d49890 ffcc80|64649c 444880|d8a490 34407c|788c70 445470|ecb064 484c68|fce0a8 cc8468|ffdc90 f8ecdc',
 '283048 34445c 445868 60706c b08860|44566a 303f54|707c78 2c4054|5c7c68 38545a|b09460 384c50|c8ac80 806c68|ffa850 d4dce0'],[
 '0c1c54 1c3c80 3460a8 5c8ccc 94bce0|4068a4 284680|7cacd4 20447f|5488a0 2c5278|a8b8b0 34547c|e0e4e4 909cbc|fff0c4 e8f2ff',
 '0c384c 1c5a6c 348090 64acac a4d0bc|3c7c88 24586c|84c0b4 1c5468|60a088 2c6868|b8c498 306464|e8ecd4 90acA4|fff4c8 e4fcf4',
 '281c58 483484 7054b0 a084d0 ccb8e4|6c58a4 483c7c|b4a0dc 3c3478|7c84a8 484878|c8b4b4 4c4478|f0e4ec a890bc|fff0d8 f4ecff',
 '283444 34444f 465862 5c7074 768c88|4c6068 384a56|748c8c 344a5a|5c7c70 3c565c|94987c 3c5056|b4b49c 74807c|ffc470 d8e4e0',
 '4c6074 5c7484 708c98 88a4a8 a0b8b4|7c989e 647f8a|94b0b0 506c80|7c9c90 5c7c80|a4ac98 5c767c|ccd0c0 8c9c9c|fff0c8 e8f4f0',
 '0c3040 184858 2c6468 488480 6ca098|34706f 205058|609890 184454|50887c 285c5c|909c78 285054|b8bc9c 6c8478|ffc878 c4e4dc',
 '2c3048 383d58 484f6c 5c6484 747c98|50587c 3c4464|6c7494 343c60|566c78 3c4e64|847f80 3c4860|a49ca0 6c6c84|ffc070 ccd4f0',
 '143078 2454a8 4484d0 7cb4e8 b4dcf4|5480c0 34589c|90c4ec 24509c|68a4b0 387494|c4c8a4 3c6c98|f0f0e8 98a4c0|fffcd8 f4faff',
 '403c4c 504c5c 646070 7c7888 989498|68647a 504e62|888494 444258|6c7278 50525f|948880 50505e|b4a8a4 78707c|ffbc6c e0e0e8',
 '304c84 5070ac 7898cc a4bce4 ccdcf4|8ca8d8 6484bc|90b4e0 305890|84a4c0 5c80a8|c8bcb0 6480a8|ececf0 a8a8c0|ffe8c0 f4f8ff',
 '102c50 1c4e74 347c94 70b0a4 bcd8a4|3c7c90 285874|98c8a4 1c4c6c|60987c 306468|c0b874 306064|e8e4b0 98947c|fffcb4 f0fce8',
 '1c2438 283448 384858 50686c 788c84|38505e 2a3c4c|64807c 24384c|4c6c64 30484f|888868 30444a|a4a484 5c686a|ffc068 c4d4d8']
].map(function (h) { return h.map(function (l) { return l.replace(/\|/g, ' ').split(' ').map(function (c) { return C('#' + c.toLowerCase()); }); }); });
var PN = 's0 s1 s2 s3 s4 h1 h2 wa wb g1 g2 r1 r2 p1 p2 lo sn'.split(' ');

/* ---- fixed place ---- */
var HL1 = [], HL2 = [], YB = [], GH = new Float32Array(W * H), IC = new Float32Array(W * H), TX = new Float32Array(W * H), SC = new Float32Array(W * H);
(function () {
  function ip(p, x) { for (var i = 1; i < p.length; i++) if (x <= p[i][0]) return lerp(p[i - 1][1], p[i][1], sm(x, p[i - 1][0], p[i][0])); return p[p.length - 1][1]; }
  for (var x = 0; x < W; x++) {
    HL1.push(rn(ip([[0, 27], [18, 25], [44, 28], [66, 28], [88, 26], [108, 24.6], [128, 27]], x)));
    HL2.push(rn(ip([[0, 29.6], [24, 30], [38, 31], [62, 31], [76, 29.4], [96, 28.6], [128, 28]], x) + 0.5 * Math.sin(x * 0.9) * (vn(x * 0.3, 1, 4) > 0.5 ? 1 : 0)));
    YB.push(ip([[0, 74], [27, 70], [36, 61.5], [47, 58], [62, 56], [76, 55], [92, 54], [110, 54.4], [128, 53]], x) + 0.9 * (vn(x * 0.35, 3, 6) - 0.5));
  }
  for (var y = 0; y < H; y++) for (x = 0; x < W; x++) {
    var i = y * W + x, b = (y - YB[x]) * 0.9 + (x - 64) * 0.045 * (y > YB[x] ? 1 : 0), it = lerp(43, 37, sm(x, 86, 97)) + (vn(x * 0.4, 9, 7) - 0.5), is = y < 47 ? Math.min((y - it) * 1.2, (41.8 + (x - 90) * 0.02 - y) * 1.6) + (x > 96 ? 1.4 : 0) * (y >= it && y < 42 ? 1 : 0) : -9;
    GH[i] = Math.max(b, is);
    var d = Math.min(Math.max(0, YB[x] - y), Math.max(0, Math.abs(y - 39.5) - 2) + Math.max(0, 92 - x), x < 14 ? Math.max(0, Math.abs(y - 49) - 1.5) + Math.max(0, x - 6) * 0.8 : 99);
    IC[i] = Math.max(0.02, d / 24 + 0.5 * (fbm(x * 0.07, y * 0.16, 12)) + 0.1); if (IC[i] > 0.6) IC[i] = 0.6 + 0.38 * (1 - Math.exp(-(IC[i] - 0.6) * 0.9));
    if (y < 38) IC[i] = 1.3 - (y > 35 ? (y - 35) * 0.12 : 0) + 0.25 * fbm(x * 0.06, y * 0.3, 5);
    var pd = Math.sqrt((x - 70) * (x - 70) / 260 + (y - 48.6) * (y - 48.6) / 9); if (pd < 1.25) IC[i] = Math.max(IC[i], 1.6 - pd * 0.55 + 0.5 * fbm(x * 0.12, y * 0.3, 8));
    TX[i] = fbm(x * 0.06, y * 0.32, 21) + 0.5; SC[i] = clamp(0.5 + 1.1 * fbm(x * 0.09, y * 0.34, 31), 0.03, 0.98);
  }
})();
function gh(x, y) { return GH[clamp(rn(y), 0, H - 1) * W + clamp(rn(x), 0, W - 1)]; }
/* a crooked jetty: three lengths of board, each a step off the last */
var SEG = [[73, 89, 40], [87, 109, 39], [107, 131, 41]], SAG = [0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 0];
var STARS = []; (function () { for (var i = 0; i < 34; i++) STARS.push([fl(hs(i * 3.1) * 128), fl(hs(i * 7.7) * 23), hs(i * 5.5)]); })();

/* ---- reeds: [x, foot, height, phase, tone, plume] in three stands, back to front ---- */
function stand(n, x0, x1, y, h0, h1, sd, pl) { var o = [], i, r; for (i = 0; i < n; i++) { r = hs(sd + i * 3.3); o.push([lerp(x0, x1, (i + 0.8 * hs(sd + i * 7.1)) / n), y + (hs(sd + i) > 0.5 ? 1 : 0), lerp(h0, h1, r), hs(sd + i * 1.7) * 6, i % 3, hs(sd + i * 9.1) < pl]); if (h1 > 30 && !o[i][5]) o[i][2] *= 0.72; } return o.sort(function (a, b) { return b[2] - a[2]; }); }
var RM = stand(19, 97, 129, 39, 6, 13, 5, 0.6), RL = stand(12, -7, 10, 66, 20, 38, 50, 0.45), RR = stand(18, 105, 131, 66, 27, 54, 81, 0.74);

/* ---- cloud masses, cut once ---- */
function mass(w, h, env, seed, fx, fy, amp, fill) {
  var d = new Float32Array(w * h), o = { w: w, h: h, a: new Uint8Array(w * h), b: new Uint8Array(w * h) }, x, y, i, v, r;
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) d[y * w + x] = env(x, y) + amp * fbm(x * fx, y * fy, seed);
  if (fill) for (x = 0; x < w; x++) { for (i = 0, y = -1; i < h; i++) if (d[i * w + x] > 0) { if (y >= 0) for (y++; y < i; y++) d[y * w + x] = 0.35; y = i; } }
  function at(x, y) { return d[clamp(y, 0, h - 1) * w + clamp(x, 0, w - 1)]; }
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { i = y * w + x; v = d[i]; if (v <= 0) continue; r = (at(x + 1, y + 3) - at(x - 1, y - 2)) / amp; o.a[i] = 1 + clamp(fl(2.4 + r * 3.2 + Math.max(0, 0.3 - v) * 1.6 - (y / h - 0.5) * 2), 0, 4); r = (at(x, y - 2) - at(x - 1, y + 3)) / amp * (v < 0.28 ? 1 : 0.3); o.b[i] = 1 + clamp(fl(1.1 + r * 2.8 + (y / h - 0.4) * 1.8), 0, 4); }
  return o;
}
function hump(x, c, r, h) { var u = Math.abs(x - c) / r; return h * Math.exp(-u * u * u); }
var CM = {
  /* a fair-weather cloud: flat foot, three uneven storeys */
  par: mass(76, 23, function (x, y) { var t = 18 - 5 * sm(x, 5, 10) - 6 * sm(x, 20, 24) - 5 * sm(x, 33, 36) + 4 * sm(x, 49, 53) + 5 * sm(x, 58, 61) + 4 * sm(x, 67, 72); return Math.min((y - t) / 4.5, (20.5 - y) / 2, x / 8, (75 - x) / 9); }, 3, 0.12, 0.2, 1.0, 1),
  /* the night one keeps to the right of the moon and has a torn, slanting front */
  parn: mass(84, 28, function (x, y) { var t = 17 - 5 * sm(x, 5, 9) - 5 * sm(x, 17, 21) - 5 * sm(x, 31, 35) + 5 * sm(x, 52, 57) + 4 * sm(x, 66, 71), b = 21.5 + 1.6 * Math.sin(x * 0.27 + 1); return Math.min((y - t) / 3.5, (b - y) / 2.4, x / 6, (83 - x) / 9); }, 5, 0.13, 0.22, 0.95, 1),
  par2: mass(38, 11, function (x, y) { var t = 8 - 4 * sm(x, 5, 9) - 2 * sm(x, 17, 19) + 4 * sm(x, 25, 29); return Math.min((y - t) / 3.4, (9 - y) / 1.6, x / 7, (37 - x) / 8); }, 9, 0.16, 0.26, 0.9, 1),
  win: mass(150, 15, function (x, y) { return Math.min((3.4 - Math.abs(y - 11 + x * 0.05 + 1.5 * Math.sin(x * 0.07))) / 4, x / 40, (149 - x) / 16) - 0.1; }, 14, 0.06, 0.4, 1.5),
  clo: mass(220, 30, function (x, y) { return -0.02 + 0.16 * Math.sin(y * 0.5 - x * 0.02); }, 16, 0.02, 0.24, 1.4),
  rai: mass(220, 25, function (x, y) { return Math.min(0.55, (17 + 1.6 * Math.sin(x * 0.05) - y) / 6); }, 19, 0.09, 0.16, 1.5),
  pou: mass(220, 32, function (x, y) { return 0.25; }, 23, 0.13, 0.014, 1.2),
  hai: mass(130, 26, function (x, y) { return Math.min((-7 + 27 * sm(x, 53, 90) - 5 * sm(x, 108, 126) + 1.6 * Math.sin(x * 0.31) - y) / 7, (x - 18) / 16); }, 26, 0.12, 0.2, 1.3),
  sle: mass(220, 32, function (x, y) { return 0.1 + 0.2 * Math.sin(x * 0.06 - y * 0.24); }, 29, 0.05, 0.12, 1.3),
  sno: mass(220, 26, function (x, y) { return (17 + 6 * Math.sin(x * 0.034 + 1) - y) / 18; }, 33, 0.03, 0.15, 1.1),
  sto: mass(210, 34, function (x, y) { return Math.min(0.62, (28 - 13 * sm(x, 84, 140) + 7 * sm(x, 170, 205) - y) / 5); }, 38, 0.05, 0.15, 1.5)
};
function cld(M, X, Y, A, B, ub, a, y1) {
  X = rn(X); Y = rn(Y); if (a <= 0.01) return; var w = M.w, y, x, i, j, t, u, v, k, lo = ub < 0.02, hi = ub > 0.98;
  y1 = Math.min(M.h, (y1 || HOR + 1) - Y);
  for (y = Math.max(0, -Y); y < y1; y++) for (x = Math.max(0, -X); x < w && x + X < W; x++) { i = y * w + x; if (!M.a[i]) continue; j = ((y + Y) * W + x + X) * 3; if (lo) t = A[M.a[i] - 1]; else if (hi) t = B[M.b[i] - 1]; else { u = A[M.a[i] - 1]; v = B[M.b[i] - 1]; for (k = 0; k < 3; k++) F[j + k] += (u[k] + (v[k] - u[k]) * ub - F[j + k]) * a; continue; } if (a > 0.99) { F[j] = t[0]; F[j + 1] = t[1]; F[j + 2] = t[2]; } else { F[j] += (t[0] - F[j]) * a; F[j + 1] += (t[1] - F[j + 1]) * a; F[j + 2] += (t[2] - F[j + 2]) * a; } }
}

/* ---- the six geese, six kinds ---- */
var GS = {
  G: rgb({ z: 1.1, nl: 1.0, pl: 1.04, bk: '7c7894', b2: 'b8b4c8', fk: 'a49eb0', br: 'bcb6c0', nk: '6c6480', hd: '544c6c', bl: 'f49034', bt: '2c2c40', lg: 'f49034', pr: '444058' }), /* bean goose, the old gander on watch */
  W: rgb({ z: 1.0, nl: 1.0, pl: 1.0, bk: 'fcfcff', b2: 'ccd6ec', fk: 'f0f4fc', br: 'ffffff', nk: 'fcfcff', hd: 'fff6ea', bl: 'f48c98', bt: 'd46880', lg: 'ec7c8c', pr: '30344c' }), /* snow goose */
  F: rgb({ z: 0.94, nl: 0.96, pl: 1.02, bk: '8c7c90', b2: 'ccbcc0', fk: 'b4a4a8', br: 'c4b4b4', nk: '9c8894', hd: '846e80', fc: 'ffffff', bl: 'ff9c7c', bt: 'fff0e0', lg: 'ff9838', pr: '4c4058', bb: '483c54' }), /* white-fronted, barred belly */
  B: rgb({ z: 0.84, nl: 0.82, pl: 1.05, bk: '7c90a4', b2: 'c4d0d8', fk: 'b8c4cc', br: 'd4dce0', nk: '282c48', hd: '282c48', ck: 'fcfcfc', bl: '30304a', bt: '30304a', lg: '3c3c54', pr: '343c54' }), /* cackling goose, black neck, white cheek */
  L: rgb({ z: 1.06, nl: 0.95, pl: 1.14, bk: '94a4b8', b2: 'e0e6ea', fk: 'c0cad4', br: 'd4dadf', nk: 'b4bfcc', hd: 'a4b0c2', bl: 'ffac7c', bt: 'fff4e8', lg: 'f4a0a0', pr: '58647c' }), /* greylag, plump */
  Y: rgb({ z: 0.88, nl: 0.96, pl: 0.98, bk: '50688c', b2: '90a8c8', fk: '6480a4', br: '7c94b4', nk: 'f0f2fa', hd: 'ffffff', bl: 'f4909c', bt: 'd46c80', lg: 'ec8c94', pr: '2c3854' }) /* blue goose, the young flier */
};
var GK = 'bk b2 fk br nk n2 hd fc ck bl bt lg pr bb'.split(' ');
/* silhouette of the body from tail (-10) to breast (8), in half units */
var TOPT = [], BOTT = []; (function () { var T = [[-10, 1.6], [-8, 2.5], [-5, 3.5], [-1, 4.1], [3, 3.8], [5.5, 2.8], [7, 1.2], [7.8, -0.6]], B = [[-10, 1.0], [-8, 0.6], [-6.5, -0.8], [-4.5, -2.8], [-1, -4], [3, -4.1], [5.8, -3], [7.2, -1.6], [7.8, -0.7]]; function ip(p, u) { for (var i = 1; i < p.length; i++) if (u <= p[i][0]) return lerp(p[i - 1][1], p[i][1], (u - p[i - 1][0]) / (p[i][0] - p[i - 1][0])); return -9; } for (var i = 0; i <= 36; i++) { TOPT.push(ip(T, -10 + i / 2)); BOTT.push(i > 35 ? 9 : ip(B, -10 + i / 2)); } })();
/* heads, facing right: h head, e eye, f face patch by the bill, k cheek, b bill, t tip. Anchor = where the neck ends */
var HEADS = [
  [['.hhh...', 'hhehb..', 'hkkfbbt', '.kk....'], 1, 2], [['.hhh..', 'hhhhe.', 'hkhhfb', '.kk.bb', '.....t'], 1, 2], [['.hhh.', 'hhhh.', 'hkhe.', '.khf.', '.bbb.', '..t..'], 1, 1],
  null, [['.hhh.', 'hehe.', 'hhfh.', '.bb..'], 1, 2], [['.hhh.', 'hhhhe', 'hkkhh', '.....'], 2, 2], [['....bb', '.hhhf.', 'hhehbt', 'hkk...', '.k....'], 1, 3]],
  HEADSM = [[['hh..', 'hebt', 'kk..'], 1, 1], [['hh.', 'heb', '.kb'], 1, 1], [['hh', 'ke', 'bb'], 0, 0], null, [['hh', 'ee', 'bb'], 0, 1], [['hhe', 'kkh'], 1, 1], [['..b', 'heb', 'kk.'], 1, 1]];

/* ---- everything below draws one frame; these names are set afresh from c.st at the top of each frame ---- */
var S, P, w, r, t, dt, pg, T3, wd, wu, wn, sunV, moonV, dark, ik, foam, GL = [], LEAN, GAMP, WIND, FL, FS = 0, sunD, lamp;
function by(A) { for (var z = 0, i = 0; i < 12; i++) z += A[i] * w[i]; return z; }
function to(key, v, sp) { S[key] += clamp(v - S[key], -sp * dt, sp * dt); return S[key]; }
var MEM = new Map();
function tone(c, L) { var n = Math.round(clamp(dark - (L || 0), 0, 0.8) * 24), id = (Math.round(c[0]) * 65536 + Math.round(c[1]) * 256 + Math.round(c[2])) * 32 + n, m = MEM.get(id); if (m === undefined) { m = mx(c, ik, n / 24); MEM.set(id, m); } return m; }

function skyRows() { var bg = S.bg, i, y, ST = [[0, P.s0], [8, P.s1], [16, P.s2], [24, P.s3], [HOR + 1, P.s4]]; for (y = 0, i = 0; y <= HOR; y++) { while (i < 3 && y >= ST[i + 1][0]) i++; bg[y] = mx(ST[i][1], ST[i + 1][1], (y - ST[i][0]) / (ST[i + 1][0] - ST[i][0])); } }
function fillRow(y, u) { for (var i3 = y * W * 3, x = i3 + W * 3; i3 < x; i3 += 3) { F[i3] = u[0]; F[i3 + 1] = u[1]; F[i3 + 2] = u[2]; } }
function skyFill() { for (var y = 0; y <= HOR; y++) fillRow(y, S.bg[y]); }
function sky() { skyRows(); skyFill(); stars(); lights(); clouds(S.bg); haze(S.moon, wn * w[9]); }
function stars() { var a, i, s;
  a = wn * by([1, 0.8, 0.9, 0, 0, 0, 0, 0.7, 0, 0, 0.5, 0]); if (a > 0.03) for (i = 0; i < STARS.length; i++) { s = STARS[i]; if ((s[0] - MX) * (s[0] - MX) + (s[1] - MY) * (s[1] - MY) > 540) q(s[0], s[1], P.sn, a * (0.25 + 0.4 * s[2]) * (0.85 + 0.15 * Math.sin(t * 0.7 + i * 2))); }
}
function lights() {
  var a, u;
  u = T3 === 0 && (S.wr && S.tk < 100 || pg === 5 || pg === 6 || pg === 8); S.sun += clamp(([S.sun > 40 && S.moon < 44 ? 44 : u ? -16 : DY, SY, 44][T3] - S.sun) * 0.5, -4, 4) * dt; S.sx += clamp(([DX, SX, SX][T3] - S.sx) * 0.5, -5, 5) * dt; S.moon += clamp(([56, 56, MY][T3] - S.moon) * 0.5, -5, 5) * dt;
  a = Math.min(1, Math.max((sunV * (1 - sm(w[10], 0, 0.5))) * 1.3, (sunD * (1 - sm(w[10], 0, 0.5))) * 1.2)); if (a > 0.02 && S.sun < 40 && S.sun > -14) { u = mx(P.lo, [255, 252, 232], 0.6); glo(S.sx, S.sun, 34, P.lo, (0.4 * (sunV * (1 - sm(w[10], 0, 0.5))) + 0.12 * (sunD * (1 - sm(w[10], 0, 0.5))))); disc(S.sx, S.sun, 10.4, mx(mx(P.lo, [255, 120, 60], 0.35), mx(P.s3, u, 0.5), wd), 0.6 * a, HOR); disc(S.sx, S.sun, 8.6, mx(u, [255, 250, 214], wd), a, HOR); }
  if ((moonV * (1 - sm(w[10], 0, 0.5))) > 0.02 && S.moon < 54) { a = Math.min(1, ((moonV * (1 - sm(w[10], 0, 0.5))) - 0.55 * wn * w[9]) * 1.5); if (a > 0.02) moon(S.moon, a); }
}
var MM = []; (function () { for (var y = -MR; y <= MR; y++) for (var x = -MR; x <= MR; x++) { if (x * x + y * y > (MR + 0.2) * (MR + 0.2)) continue; var n = fbm(x * 0.13 + 9, y * 0.13, 61); MM.push([x, y, n > 0.07 ? 2 : n > 0.0 ? 1 : 0]); } })();
function moon(cy, a) {
  var i, m, y, c = [mx(P.lo, [255, 253, 240], 0.55), 0, 0], lo; cy = rn(cy); c[1] = mx(c[0], P.s3, 0.12); c[2] = mx(c[0], P.s3, 0.24); lo = mx(P.lo, [250, 196, 120], 0.5);
  glo(MX, cy, 34, mx(P.lo, P.s4, 0.4), 0.42 * a);
  for (i = 0; i < MM.length; i++) { m = MM[i]; y = cy + m[1]; if (y > HOR) continue; q(MX + m[0], y, mx(c[m[2]], lo, 0.55 * sm(y, 12, 32)), a); }
}
/* behind falling snow the moon is only a soft bright patch */
function haze(cy, a) { if (a < 0.02 || cy > 53) return; var x, y, d, c = mx(P.lo, [255, 253, 240], 0.45); cy = rn(cy); for (y = cy - 24; y <= Math.min(HOR, cy + 24); y++) for (x = MX - 24; x <= MX + 24; x++) { d = Math.sqrt((x - MX) * (x - MX) + (y - cy) * (y - cy)) / 24; if (d < 1) q(x, y, c, a * 0.7 * (1 - sm(d, 0.3, 1))); } }
function tones(N, D) { return N.map(function (c, i) { return mx(D[i], c, wn); }); }
function clouds(bg) {
  var k0, X, i, a, D = 40 + 40 * Math.sin(S.cx * 0.011), wt = mx(P.sn, [255, 255, 255], 0.6 * wd), warm = mx(P.lo, [255, 124, 84], 0.38), A, B;
  k0 = sm(w[1], 0.02, 0.85); if (k0 > 0.01) { A = [mx(P.s0, P.s1, 0.7), P.s1, mx(P.s1, P.s2, 0.5), mx(P.s2, P.s3, 0.35), mx(P.s3, P.sn, 0.25)]; A = tones(A, [mx(P.s1, P.h1, 0.55), mx(P.s1, wt, 0.38), mx(P.s2, wt, 0.6), mx(wt, P.s3, 0.2), wt]); B = [mx(P.s0, P.s1, 0.4), mx(P.s1, warm, 0.35), mx(P.s2, warm, 0.6), mx(warm, P.lo, 0.5), mx(P.lo, wt, 0.45)]; X = mod(S.cx * 0.7 + 88, 214) - 80; a = sm(k0 * (1 - wn), 0, 0.9); if (a > 0.01) cld(CM.par, X + (1 - a) * 150, 1, A, B, wu, 1); a = sm(k0 * wn, 0, 0.9); if (a > 0.01) cld(CM.parn, 78 + 4 * Math.sin(S.cx * 0.05) + (1 - a) * 60, 0, A, B, wu, 1); X = mod(S.cx * 0.55 + 28, 214) - 60; cld(CM.par2, X - (1 - k0) * 190, 14, A, B, wu, 1); }
  k0 = sm(w[2], 0.02, 0.8); if (k0 > 0.01) { A = [mx(P.s1, wt, 0.2), mx(P.s1, wt, 0.35), mx(P.s2, wt, 0.45), mx(P.s2, wt, 0.65), mx(P.s3, wt, 0.7)]; B = [P.s0, mx(P.s0, P.s1, 0.6), mx(P.s1, warm, 0.45), warm, mx(warm, P.lo, 0.7)]; for (i = 0; i < 2; i++) { X = mod(S.cx * (2.6 + i * 0.5) + i * 150 + 40, 300) - 150; cld(CM.win, X - (1 - k0) * 190, [3, 13][i], A, B, wu, 0.85 - 0.35 * wn); } }
  k0 = w[3]; if (k0 > 0.02) { A = [mx(P.s0, P.s1, 0.2), mx(P.s0, P.s1, 0.8), P.s1, mx(P.s1, P.s2, 0.8), mx(P.s2, P.s3, 0.8)]; B = [P.s0, mx(P.s0, P.s1, 0.7), P.s1, mx(P.s2, P.lo, 0.12), mx(P.s3, P.lo, 0.3)]; cld(CM.clo, -D, 0, A, B, wu, 0.8 * k0); if (wu > 0.02) for (i = 25; i < 31; i++) for (X = 14; X < 92; X++) q(X, i, P.lo, k0 * wu * 0.95 * sm(vn(X * 0.07, i * 0.6, 71) + 0.35 - Math.abs(i - 28) * 0.13, 0.42, 0.62) * sm(X, 14, 34) * (1 - sm(X, 66, 92))); }
  k0 = sm(w[5], 0.02, 0.85); if (k0 > 0.01) { A = [mx(P.s0, ik, 0.22), mx(P.s0, ik, 0.08), P.s0, mx(P.s0, P.s1, 0.5), P.s1]; cld(CM.rai, -D, -28 * (1 - k0), A, A, wu, 1); }
  k0 = w[6]; if (k0 > 0.02) { A = [mx(P.s0, ik, 0.16), P.s0, mx(P.s0, P.s1, 0.7), mx(P.s1, P.s2, 0.6), P.s3]; cld(CM.pou, -D, 0, A, A, wu, 0.75 * k0); }
  k0 = sm(w[7], 0.02, 0.85); if (k0 > 0.01) { a = mx(P.s0, P.h2, 0.4); A = [mx(a, ik, 0.12), a, mx(a, P.s1, 0.55), mx(P.s1, wt, 0.5), wt]; B = [mx(P.s0, ik, 0.3), P.s0, mx(P.s1, P.s0, 0.4), mx(P.s2, warm, 0.5), mx(P.lo, wt, 0.3)]; cld(CM.hai, 14 + 6 * Math.sin(S.cx * 0.02), -30 * (1 - k0), A, B, wu, 1); }
  k0 = w[8]; if (k0 > 0.02) { A = [mx(P.s0, ik, 0.12), P.s0, mx(P.s0, P.s1, 0.7), mx(P.s1, P.s2, 0.6), mx(P.s2, P.s3, 0.5)]; cld(CM.sle, -D, 0, A, A, wu, 0.75 * k0); }
  k0 = w[9]; if (k0 > 0.02) { A = [P.s0, mx(P.s0, P.s1, 0.5), P.s1, mx(P.s1, P.s2, 0.7), mx(P.s2, P.s3, 0.5)]; B = [P.s0, mx(P.s0, P.s1, 0.6), mx(P.s1, P.s2, 0.4), mx(P.s2, P.s3, 0.5), mx(P.s3, P.s4, 0.5)]; cld(CM.sno, -D, 0, A, B, wu, 0.85 * k0); }
  thunder();
  k0 = sm(w[11], 0.02, 0.9); if (k0 > 0.01) { A = [mx(P.s0, ik, 0.36), mx(P.s0, ik, 0.14), mx(P.s0, P.s1, 0.5), mx(P.s1, P.s2, 0.7), mx(P.s2, P.s3, 0.8)]; B = [mx(P.s0, ik, 0.3), P.s0, mx(P.s0, P.s1, 0.7), mx(P.s1, P.s2, 0.6), mx(P.s2, P.lo, 0.35)]; cld(CM.sto, -30 + 26 * Math.sin(S.cx * 0.01), -36 * (1 - k0), A, B, wu, 1); if (wu > 0.02) for (i = 25; i < 32; i++) for (X = 66; X < 128; X++) q(X, i, P.lo, 0.8 * k0 * wu * sm(vn(X * 0.09, i * 0.5, 77) + 0.3 - Math.abs(i - 29) * 0.12, 0.42, 0.6) * sm(X, 66, 84)); }
  FS = 0; if (w[11] > 0.03) sheet();
  bow();
}
/* the storm lights up behind its own edge, softly, every eight seconds or so: the reeds stand out against it */
function sheet() {
  S.gz -= dt; if (S.gz <= 0) { S.gn++; S.gz = 7.5 + hs(S.gn * 4.3) * 3; S.g0 = 0; } S.g0 += dt; FS = w[11] * (S.g0 < 0.35 ? sm(S.g0, 0, 0.35) : 1 - sm(S.g0, 0.35, 1.9)); if (FS < 0.02) return;
  var x, y, i, d, u, cx = [102, 78, 112][S.gn % 3], k = S.gn * 37 % 60;
  for (y = 0; y < HOR; y++) for (x = 40; x < W; x++) { u = (x - cx) / 44; d = (y - 27) / 24; d = 1 - u * u - d * d; if (d < -0.3) continue; d += 1.6 * (TX[(y + 24) * W + (x + k) % W] - 0.5); u = d > 0.86 ? 0.72 : d > 0.6 ? 0.5 : d > 0.36 ? 0.3 : d > 0.14 ? 0.13 : 0; if (!u) continue; u *= FS; i = (y * W + x) * 3; F[i] += (214 - F[i]) * u; F[i + 1] += (224 - F[i + 1]) * u; F[i + 2] += (252 - F[i + 2]) * u; }
}
/* the far thundercloud: glows from inside every six seconds or so, rain hanging from its foot */
function thunder() {
  var sf = S.sfr || (S.sfr = STORMF.make({ id: 'moonlitgeese', x0: 0, x1: 128, y1: HOR + 1, top: 1, base: 24, ground: HOR, size: 'wide', free: [40, 118], light: -1, from: -1, levels: 5, haze: 0, tint: 0.4 })); STORMF.step(sf, w[10], t); FL = sf.flash; if (!sf.on) return;
  var wt = mx(P.sn, [255, 255, 255], 0.6 * wd), a = mx(P.s0, ik, 0.38), A = [mx(a, P.h2, 0.2), mx(P.s0, P.h1, 0.4), mx(P.s1, wt, 0.25), mx(P.s2, wt, 0.55), mx(wt, P.lo, 0.25)], B = [mx(P.s0, ik, 0.35), mx(P.s0, P.s1, 0.5), mx(P.s1, P.s2, 0.7), mx(P.s3, P.lo, 0.3), mx(P.lo, wt, 0.3)];
  A = tones([mx(P.s0, ik, 0.45), mx(P.s0, P.s1, 0.8), mx(P.s1, P.s2, 0.6), mx(P.s2, P.sn, 0.3), mx(P.s2, P.sn, 0.66)], A);
  STORMF.draw(S.sfr, F, W, H, [wd, wu, wn], [P.s0, P.s2], A.map(function (c, i) { return mx(c, B[i], wu); }), null);
}
function bow() {
  var a = S.wr && T3 === 0 && pg < 2 && S.tk > 14 && S.tk < 95 ? 1 : 0, x, y, u; S.bow = clamp(S.bow + (a ? dt / 6 : -dt / 10), 0, 1); if (S.bow <= 0) return;
  for (y = 5; y < HOR; y++) for (x = 56; x < W; x++) { u = 45 - Math.sqrt((x - 104) * (x - 104) + (y - 53) * (y - 53)); if (u >= 0 && u < 7.2) q(x, y, RB[Math.min(5, fl(u / 1.2))], (x > 98 && y < 11 ? 0.3 : 0.5) * sm(S.bow, 0, 1)); }
}
var RB = [[240, 90, 80], [250, 180, 80], [250, 236, 120], [110, 200, 130], [90, 150, 230], [150, 110, 210]];

/* ---- a skein of four: an uneven V, each bird riding its own bit of air ---- */
/* never in rain, hail, sleet, lightning or storm: a skein caught on the wing hurries out ahead of the weather */
var SKY = [[1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0], [1, 1, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0], [1, 1, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0]];
function newSkein(x) { var o = { x: x, n: 4, st: [], px: [], py: [], on: 1, v: 9.4 + 1e-9, ph: 1e-9 }, j, s; for (j = 0; j < 4; j++) { o.st.push(j); s = seat(j); o.px.push(s[0] + 1e-9); o.py.push(s[1] + 1e-9); } return o; }
function seat(j) { return [[0, 0], [15, -5.4], [18, 5.4], [35, 7.6]][j]; }
function skein() {
  var j, s = S.sk, e, x, y, z, ok = SKY[T3][pg] && S.tk > 2, c, c2, b, un, f, wob = by([0.5, 0.6, 2.4, 0.4, 0.4, 0.4, 0.4, 1.4, 0.4, 0.5, 0.4, 2]), far = 0.5 * w[4];
  e = SKY[T3][pg] ? 9.4 - 2.6 * w[2] : 31; s.v += clamp(e - s.v, -9 * dt, 15 * dt); s.ph += dt * (0.8 + s.v * 0.021); if (!SKY[T3][pg] && s.x > 137) s.on = 0; s.x -= dt * s.v; if (s.x < -48) { s.x += 218; s.on = ok ? 1 : 0; } if (!s.on && ok && s.x > 134) s.on = 1; if (!s.on) return;
  y = 11.4 + 1.2 * Math.sin(t * 0.13); c = mx(tone([72, 76, 116], 0.1), P.s1, 0.05);
  for (j = 0; j < 4; j++) { e = seat(s.st[j]); s.px[j] += (e[0] - s.px[j]) * (1 - Math.exp(-dt * 0.7)); s.py[j] += (e[1] - s.py[j]) * (1 - Math.exp(-dt * 0.7)); x = s.x + s.px[j] + wob * 0.5 * Math.sin(t * 0.7 + j * 1.9); z = y + s.py[j] + wob * 0.5 * Math.sin(t * 1.1 + j * 2.3); if (x < -12 || x > W + 12) continue;
    f = x < 62 && z < 19 ? 0.42 * sm(66 - x, 0, 14) : x > 98 && z < 11 ? 0.25 : 0; b = S.bg[clamp(rn(z), 0, 30)]; un = moonV * sm(MR + 3 - Math.sqrt((x - MX) * (x - MX) + (z - MY) * (z - MY)), 0, 5); c2 = mx(mx(c, b, 0.1 + f + far * 0.8), mx(mx([206, 218, 246], b, 0.3 + f + far), [40, 42, 88], un), sm(wn, 0.2, 0.8)); bird(x, z, s.ph * (9.4 + (j % 3) * 0.5) + j * 1.7, c2, mx(c2, P.s3, 0.34)); }
}
/* a far goose flying left, long neck out in front. Four stages of one wingbeat: high, half, level, low. w near wing, v far wing */
var WB = [['....v...w.....', '....vv..ww....', '....vv.www....', 'h....vwww.....', '.nnnnbbbbbbbt.', '......bbbb....'], ['..............', '..............', '....vvv.wwww..', 'h....vvwwww...', '.nnnnbbbbbbbt.', '......bbbb....'], ['..............', '..............', '..............', 'h....vvwwwww..', '.nnnnbbbwwwww.', '......bbbb....'], ['..............', '..............', '..............', 'h.............', '.nnnnbbbbbbbt.', '.....vwwww....', '.....v.www....', '........ww....', '.........w....']];
function bird(x, y, ph, c, c2) { var a = Math.sin(ph), M = WB[a > 0.55 ? 0 : a > 0.05 ? 1 : a > -0.45 ? 2 : 3], i, j, h; x = rn(x) - 7; y = rn(y) - 4; for (j = 0; j < M.length; j++) for (i = 0; i < 14; i++) { h = M[j].charAt(i); if (h !== '.') q(x + i, y + j, h === 'v' ? c2 : c); } }

/* ---- land and water ---- */
function hills() {
  var hz = by([0.12, 0.05, 0.05, 0.12, 0.8, 0.3, 0.55, 0.05, 0.35, 0.1, 0.1, 0.2]), c1 = mx(P.h1, S.bg[29], hz), c2 = mx(P.h2, S.bg[30], hz * 0.9), c3 = mx(mx(P.r1, P.h2, 0.5), S.bg[30], hz * 0.8), x, y, sn = S.sn * 0.75, rim = mx(c1, P.lo, 0.5 * (sunV + moonV * 0.5));
  if (sn > 0.02) { c1 = mx(c1, P.sn, sn * 0.8); c2 = mx(c2, P.sn, sn * 0.45); c3 = mx(c3, P.sn, sn * 0.6); }
  for (x = 0; x < W; x++) { for (y = HL1[x]; y <= HOR; y++) q(x, y, c1); if (sunV + moonV > 0.1 && Math.abs(x - (wu > wn ? SX : MX)) < 30) q(x, HL1[x], rim); for (y = HL2[x]; y <= HOR; y++) q(x, y, c2); }
  S.farR = c3;
}
/* the far farmhouse under its steep reed thatch, a windbreak beside it, one window lit, smoke from the ridge */
var ROOF = [[21, 28, 33], [22, 27, 34], [23, 26, 35], [24, 25, 36], [25, 24, 37], [26, 23, 38]], TREE = [[22, 41, 42], [23, 40, 43], [24, 39, 43], [25, 40, 45], [26, 38, 44], [27, 37, 46], [28, 38, 45], [29, 37, 46], [30, 38, 45]];
function house() {
  var hz = by([0.1, 0.06, 0.06, 0.14, 0.72, 0.28, 0.48, 0.06, 0.3, 0.12, 0.08, 0.2]), b = S.bg[28], sn = S.sn, i, x, y, r1 = mx(tone([226, 184, 124]), b, hz), r2 = mx(tone([172, 124, 108]), b, hz), wl = mx(tone([236, 220, 196]), b, hz), wo = mx(tone([112, 80, 96]), b, hz), tr = mx(mx(P.h2, P.r2, 0.5), b, hz), tr2 = mx(tr, P.h2, 0.6), u, v, L, c;
  tr = mx(tr, ik, 0.22 * (1 - hz)); for (i = 0; i < 9; i++) for (x = TREE[i][1]; x <= TREE[i][2]; x++) q(x, TREE[i][0], sn > 0.05 && (i % 3 === 0 && x < TREE[i][2] || i === 1) ? mx(tr, P.sn, 0.8 * sn) : (x * 2 + i * 3) % 7 < 2 ? tr2 : tr);
  bar(25, 27, 12, 4, wl); bar(25, 27, 12, 1, wo); bar(25, 27, 1, 4, wo); bar(36, 27, 1, 4, wo); bar(33, 28, 2, 3, wo);
  for (i = 0; i < 6; i++) for (x = ROOF[i][1]; x <= ROOF[i][2]; x++) { c = i === 0 ? r2 : i === 5 ? r2 : x > 32 + i * 0.4 && wu < 0.5 ? r2 : x < 28 && wu > 0.5 ? r2 : r1; if (sn > 0.05 && i < 5 && hs(x * 1.7 + i * 5) < sn * 1.1) c = mx(P.sn, b, hz * 0.5); else if (S.slush > 0.05 && hs(x * 1.7 + i * 5) < S.slush * 0.5) c = mx(P.sn, b, 0.25); else if (S.pile > 0.05 && hs(x * 2.7 + i * 5) < S.pile * 0.25) c = P.sn; q(x, ROOF[i][0], c); }
  c = mx(mx(wo, P.h1, 0.3), [255, 214, 116], lamp); bar(28, 28, 3, 2, c); if (lamp > 0.05) { q(29, 29, mx(c, wo, 0.3)); GL.push([29, 29, 9, [255, 176, 84], 0.5 * lamp]); }
  /* smoke: one torn strand, bent by the wind, thinning as it climbs */
  L = 17 - 8 * w[11] - 5 * w[6]; for (i = 0; i < L; i++) { u = i / L; v = i * i * (0.03 + 0.2 * WIND) + i * (0.1 + 1.6 * WIND) + (1 + 1.6 * u) * Math.sin(i * 0.5 - t * 1.5); y = 20 - i * (1 - 0.6 * Math.min(1, WIND)); x = 31 + v; c = mx(mx(P.sn, P.s2, 0.25 + 0.3 * wn), tone([150, 146, 170]), 0.35 * wd); bar(x, y, 2 + fl(2.4 * u), 1, c, (0.85 - 0.62 * u) * (y < 17 ? 0.75 : 1) * (1 - 0.5 * hz)); }
}
/* far reed beds: a low fringe that leans and lights up as gusts cross it */
function farReeds() {
  var x, h, g, c = S.farR, c2 = mx(c, P.p1, 0.45), c3 = mx(c, P.h2, 0.4);
  for (x = 0; x < W; x++) { if (x > 46 && x < 70) continue; g = gust(x, 0.2); h = 1.4 + 2 * vn(x * 0.5, 2, 44) + (x < 46 ? sm(46 - x, 0, 10) - (x > 22 && x < 39 ? 1.2 : 0) : sm(x, 70, 84)) - g * LEAN * 1.5; h = rn(h); if (h < 1) continue; bar(x, HOR + 2 - h, 1, h, x % 4 ? c : c3); if (g > 0.35 || x % 3 === 0) q(x + rn(LEAN), HOR + 2 - h, c2); }
}
function gust(x, d) { var u = Math.sin(x * 0.05 - S.gp + d * 2) * 0.7 + 0.3 * Math.sin(x * 0.11 - S.gp * 1.6 + d); return clamp(u, 0, 1); }
var HSH = new Float32Array(W * H); (function () { for (var i = 0; i < W * H; i++) HSH[i] = hs(i * 1.37); })();
function ground() {
  var x, y, i, i3, c, d, L = S.lvl, ice = S.ice, sn = S.sn, wet = S.wet, wf, n = 0, g1 = mx(P.g1, P.wb, wet * 0.14), g2 = mx(P.g2, P.wb, wet * 0.18), bank = mx(P.g2, ik, 0.28), silver = mx(P.g1, P.p1, 0.38), sn2 = mx(P.sn, P.s1, 0.24), slu = mx(P.sn, P.wb, 0.36), slg = mx(P.sn, P.g2, 0.4), ic1 = mx(P.sn, P.wa, 0.38), ic2 = mx(P.sn, P.wb, 0.34), icE = mx(P.sn, [255, 255, 255], 0.3 * wd), pile = S.pile, cs = Math.max(w[2], w[11] * 0.8), gs, sl = S.slush, bg = S.bg, wv;
  for (y = HOR + 1; y < H; y++) {
    d = (y - HOR) / 32; wf = mx(P.wa, P.wb, sm(d, 0, 0.62)); if (y > 52) wf = mx(wf, P.wa, 0.05); wv = mx(wf, P.wb, 0.45);
    for (x = 0, i = y * W, i3 = i * 3; x < W; x++, i++, i3 += 3) {
      if (GH[i] > L) {
        c = TX[i] > 0.52 ? g1 : g2; if (GH[i] < L + 0.9) c = bank;
        if (cs > 0.05 && GH[i] > L + 1) { gs = gust(x + (y - 50) * 1.6, 0.6); if (gs * cs > 0.42 + 0.3 * SC[i]) c = silver; }
        if (sn > 0.01 && SC[i] < sn * 1.03) c = SC[i] > sn * 1.03 - 0.08 || (SC[i] > 0.72 && TX[i] > 0.5) ? sn2 : P.sn; else if (sl > 0.01 && SC[i] < sl * 0.62) c = SC[i] > sl * 0.62 - 0.1 ? slg : slu; else if (pile > 0 && HSH[i] < pile * 0.2) c = P.sn;
      } else {
        c = wf; if (y > 38 && TX[i] > 0.66) c = wv;
        if (ice > IC[i]) { d = ice - IC[i]; c = d < 0.05 ? icE : sl > 0.4 && sn < 0.4 ? (SC[i] < 0.42 ? slu : ic2) : SC[i] < sn * 0.62 ? P.sn : TX[i] > 0.52 ? ic1 : ic2; }
      }
      F[i3] = c[0]; F[i3 + 1] = c[1]; F[i3 + 2] = c[2];
    }
  }
}
function wet1(x, y) { x = fl(x); y = fl(y); if (x < 0 || y <= HOR || x >= W || y >= H) return 0; var i = y * W + x; return GH[i] <= S.lvl && S.ice <= IC[i]; }
function wq(x, y, c, a) { if (wet1(x, y)) q(x, y, c, a); }
function wbar(x, y, l, c, a) { x = rn(x); for (var i = 0; i < l; i++) wq(x + i, y, c, a); }
function ring(x, y, v, c, a) { for (var j = 0; j < 18; j++) wq(x + Math.cos(j * 0.349) * v, y + Math.sin(j * 0.349) * v * 0.34, c, a); }
function water() {
  var i, x, y, u, l, v, a, chop = by([0.1, 0.15, 0.8, 0.12, 0, 0.2, 0.3, 0.35, 0.25, 0.1, 0.02, 1]), hl = mx(foam, P.wa, 0.45), p;
  for (x = 0; x < W; x++) { wbar(x, HOR + 2, 1, S.farR, 0.5); if (HL1[x] < 28) wbar(x, HOR + 3, 1, P.h1, 0.4); }
  if (sunV > 0.04) for (y = HOR + 2; y < 57; y++) { l = 5 + (y - 32) * 0.55 + 2.4 * Math.sin(y * 2.1 + t * 1.4); wbar(S.sx + rn(1.3 * Math.sin(y * 0.9 + t)) - l / 2, y, l, mx(P.lo, [255, 250, 226], 0.35), (0.95 - 0.022 * (y - 32)) * Math.min(1, sunV * 1.1)); }
  if (sunD > 0.05) for (y = HOR + 2; y < 54; y += 2) for (i = 0; i < 3; i++) { l = 3 + 3 * Math.sin(y * 1.7 + i * 2.4 + t * 1.3); if (l > 1.5) wbar(DX + (i - 1) * 9 + 4 * Math.sin(y * 3.1 + i) - l / 2, y, l, mx(P.lo, [255, 255, 240], 0.5), 0.6 * sunD * Math.min(1, l - 1.5)); }
  if (moonV > 0.04) for (y = HOR + 2; y < 57; y++) { l = 30 - (y - 32) * 0.5 + 6 * Math.sin(y * 2.1 + t * 1.2); if ((y % 3) === 2) { l *= 0.3; for (i = -1; i < 2; i += 2) if (Math.sin(y * 5.3 + i + t * 0.9) > 0) wbar(MX + i * (15 + 3 * Math.sin(y)), y, 3, P.lo, 0.6 * moonV); } wbar(MX + rn(1.6 * Math.sin(y * 0.9 + t)) - l / 2, y, l, mx(P.lo, P.wa, 0.12), 0.8 * Math.min(1, moonV * 1.2)); }
  for (i = 0; i < 12; i++) { v = 0.8 + 5 * chop; y = 34 + (i * 7) % 21; x = mod(hs(i) * 150 + S.wx * (0.6 + 0.5 * hs(i * 3)) * (0.4 + (y - 31) / 24), 150) - 14; wbar(x, y, 4 + hs(i * 5) * (y - 26) * 0.4, hl, y > 53 && x < 52 ? 0.35 : 0.65 * (1 - 0.7 * w[4])); }
  /* catspaws: dark ruffled patches running with the gusts */
  if (w[2] > 0.05) for (y = 35; y < 54; y += 2) for (x = 0; x < W; x += 1) if (gust(x + y * 1.5, 0.3) > 0.72 && (x + y * 3) % 7 < 5) wq(x, y, P.wb, 0.55 * w[2]);
  if (chop > 0.76) waves((chop - 0.7) / 0.3);
  a = Math.max(r[5], r[11] * 0.6, r[8] * 0.35); for (i = 0; i < a * 18; i++) { u = (t * 0.9 + i * 0.618) % 1; l = fl(t * 0.9 + i * 0.618); y = 34 + hs(i * 3.77 + l * 5.13) * 24; x = hs(i * 7.31 + l * 2.17) * 124; ring(x, y, 0.8 + u * (y - 28) * 0.2, foam, 0.85 * (1 - u) * (y > 53 && x < 52 ? 0.5 : 1)); }
  a = r[6]; for (i = 0; i < a * 40; i++) { u = (t * 1.7 + i * 0.618) % 1; l = fl(t * 1.7 + i * 0.618); if (u > 0.7) continue; x = rn(hs(i * 7.31 + l * 2.17) * 126); y = rn(35 + hs(i * 3.77 + l * 5.13) * 27); if (!wet1(x, y)) continue; v = u < 0.35 ? 1 : 2; p = y > 53 && x < 52 ? 0.45 : 0.85; q(x - v, y - v, foam, p); q(x + v, y - v, foam, p); if (y > 44) q(x, y - v - 1, foam, p * 0.8); bar(x - 1, y, 3, 1, foam, p * 0.7); }
  for (i = 0; i < S.rg.length; i++) { p = S.rg[i]; p[2] += dt; if (p[2] > p[3]) { S.rg.splice(i--, 1); continue; } u = p[2] / p[3]; ring(p[0], p[1], 1 + u * p[4], foam, 0.9 * (1 - u)); }
}
/* short steep marsh waves: a long lit back, a dark front, a torn pointed lip, foam running off behind */
function waves(a) {
  var i, u, l, x, y, h, j, k, m, dkc = mx(P.wb, ik, 0.3), md = mx(P.wb, P.wa, 0.3), li = mx(P.wa, foam, 0.3);
  for (i = 0; i < 7; i++) {
    u = (S.wx * 0.04 + i * 0.311) % 1; l = fl(S.wx * 0.04 + i * 0.311); y = 37 + (i * 5) % 17; x = rn(-16 + u * 156); h = a * (1.6 + (y - 33) * 0.3) * Math.min(1, 5 * Math.sin(u * PI)) * (0.75 + 0.25 * Math.sin(t * 0.9 + i * 2 + l)); if (h < 1.4) continue;
    for (j = -13; j <= 3; j++) { k = rn(j <= 0 ? h * Math.pow(1 + j / 14, 1.5) : h * (1 - j / 4)); for (m = 0; m < k; m++) wq(x + j, y - m, j > 0 ? (m === k - 1 ? foam : dkc) : m >= k - (j > -5 ? 2 : 1) ? (j > -6 ? foam : li) : j > -3 ? dkc : md); }
    wq(x + 2, y - h, foam); wq(x + 3, y - h + 1, foam); if ((l + i) % 2) wq(x - 1, y - h - 1, foam); wbar(x - 11, y + 1, 7, foam, 0.55); wbar(x - 2, y + 1, 5, dkc, 0.6);
  }
}

/* ---- the crooked jetty ---- */
function path() {
  var L = S.lvl, wd1 = tone([214, 182, 150]), wd2 = tone([140, 112, 120]), pst = tone([112, 92, 116]), s, i, x, y, n, cov = sm(L, 2, 4.4);
  for (i = 0; i < 3; i++) {
    s = SEG[i]; y = s[2];
    for (x = s[0] + 3, n = 0; x < s[1]; x += 8 + (n * 3 + i) % 4, n++) { bar(x, y - (n + i) % 2, 2, 5 + (n + i) % 2 * 2, pst); wbar(x, y + 6, 2, pst, 0.4); }
    if (L < 4.4) for (x = s[0]; x < s[1]; x++) { n = y + SAG[(x + i * 9) % 28]; if ((x * 7 + i * 3) % 23 === 0) { q(x, n + 1, wd2); continue; } q(x, n, S.sn > 0.05 && hs(x * 1.3) < S.sn * 1.1 ? P.sn : S.slush > 0.05 && vn(x * 0.4, i, 9) < S.slush * 0.55 ? mx(P.sn, wd2, 0.2) : S.pile > 0.05 && hs(x * 2.7) < S.pile * 0.35 ? P.sn : wd1); if (L < 3) q(x, n + 1, wd2); if (S.slush > 0.3 && x % 5 === 1 && hs(x) < S.slush) bar(x, n + 2, 1, 1 + x % 3, P.sn, 0.85); wq(x, y + 4, wd2, 0.25); }
    if (cov > 0.02) { for (x = s[0]; x < s[1]; x++) if (vn(x * 0.3 - t * 0.6, i * 3, 15) < cov * 1.25) { q(x, y + 1, mx(P.wa, P.wb, 0.55)); q(x, y + 2, mx(P.wa, P.wb, 0.55)); q(x, y, L > 3.6 ? mx(P.wa, P.wb, 0.5) : foam, L > 3.6 ? 1 : 0.6); } if (L > 3.6) for (x = s[0] + 1; x < s[1]; x += 5) wbar(x + rn(Math.sin(t + x)), y + (x % 2), 3, foam, 0.5); }
  }
  /* mooring posts at the joints, no two alike: they still show where the jetty runs when it is drowned */
  for (i = 0; i < 3; i++) { x = [73, 88, 107][i]; y = [34, 36, 33][i]; bar(x, y, 2, (L > 3 ? 40 : 45) - y, pst); q(x, y, wd1); if (S.sn > 0.4) bar(x - 1, y - 1, 4, 1, P.sn); }
}
/* the empty reed boat, tied to the end post: it swings, strains at its rope, rides up on the flood, fills with snow */
function boat() {
  var tug = w[2] + 1.6 * w[11] + 0.3, x = 55 + rn(-0.4 - tug * (0.5 + 0.5 * Math.sin(t * 0.8))) + (w[2] + w[11] > 0.5 ? 1 : 0), fr = S.ice > 0.8 ? 0 : 1, bob = fr * (0.35 + 1.1 * w[11] + 0.45 * w[2]) * Math.sin(t * 1.5), y = 44 - rn(Math.min(2, S.lvl * 0.35)) + rn(bob), i, k, hl = tone([204, 148, 124]), hd = tone([128, 84, 108]), hm = tone([156, 108, 116]), g1 = tone([244, 212, 128]), g2 = tone([212, 164, 108]), rp = tone([236, 216, 176]), sag = 2.6 - 2.2 * Math.min(1, w[2] + w[11]) * (0.5 + 0.5 * Math.sin(t * 0.8));
  for (i = -14; i <= 13; i++) q(x + i, y - 3 - (Math.abs(i) > 11 ? 1 : 0), hm); bar(x - 12, y - 2, 25, 1, tone([92, 64, 92]));
  /* two tied sheaves of cut reed and the pole */
  k = tone([252, 236, 184]); bar(x - 10, y - 4, 16, 1, g2); bar(x - 9, y - 5, 14, 1, g1); bar(x - 6, y - 6, 9, 1, g2); bar(x + 6, y - 4, 3, 1, k); bar(x + 5, y - 5, 2, 1, k); q(x + 8, y - 5, k); bar(x + 3, y - 6, 2, 1, k); q(x + 6, y - 6, k); q(x + 7, y - 7, k); bar(x - 6, y - 5, 1, 2, tone([132, 84, 100])); bar(x + 1, y - 5, 1, 2, tone([132, 84, 100]));
  if (S.sn > 0.3) { bar(x - 8, y - 5, 5, 1, P.sn); bar(x - 7, y - 6, 11, 1, P.sn); bar(x - 5, y - 7, 6, 1, mx(P.sn, P.s1, 0.2)); bar(x + 9, y - 3, 3, 1, P.sn); } else if (S.slush + S.pile > 0.4) { bar(x - 5, y - 6, 4, 1, P.sn); bar(x + 1, y - 6, 2, 1, P.sn); bar(x + 9, y - 3, 2, 1, P.sn); }
  bar(x - 13, y - 2, 27, 1, hl); bar(x - 13, y - 1, 26, 1, hd); bar(x - 11, y, 23, 1, hd); bar(x - 15, y - 3, 2, 1, hl); bar(x - 16, y - 4, 2, 1, hl); bar(x + 14, y - 3, 2, 1, hl); bar(x + 15, y - 4, 2, 1, hl); if (S.sn > 0.5) { bar(x - 13, y - 3, 4, 1, P.sn); }
  if (sunV > 0.2) { bar(x - 13, y - 2, 27, 1, mx(hl, P.lo, 0.45 * sunV)); } else if (moonV > 0.2) bar(x, y - 2, 14, 1, mx(hl, P.lo, 0.45 * moonV));
  for (i = 0; i <= 6; i++) q(lerp(x + 16, 74, i / 6), lerp(y - 4, 37, i / 6) + sag * Math.sin(i / 6 * PI), rp);
  if (fr) { wbar(x - 12, y + 1, 26, foam, 0.45); wbar(x - 9, y + 2, 20, hd, 0.35); wbar(x - 6 + Math.sin(t), y + 3, 12, hd, 0.25); }
}

/* ---- reeds: each stem bends as one curve, the plume streams from its tip. near: 0 far islet, 1 left front, 2 right front ---- */
var PW = [1, 2, 3, 4, 4, 4, 3, 3, 3, 2, 2, 1];
function reeds(R, near) {
  var i, j, e, x, y, n, f, L, g, h, c, ph = near === 2 ? 1.2 : near * 0.3, fr = FL * 0.6 + FS, lit = mx(P.r1, P.lo, Math.min(0.6, 0.35 * (sunV + moonV) + 0.5 * FL)), cs = [P.r1, mx(P.r1, P.r2, 0.5), P.r2], p1 = P.p1, p2 = P.p2, hd = S.sn;
  if (near === 0) { L = by([0.15, 0.05, 0.05, 0.15, 0.62, 0.3, 0.5, 0.05, 0.3, 0.15, 0.1, 0.2]); cs = cs.map(function (c) { return mx(c, P.s4, L); }); p1 = mx(p1, P.s4, L * 0.7); p2 = mx(p2, P.s4, L); lit = mx(lit, P.s4, L); }
  else if (fr > 0.02) { cs = cs.map(function (c) { return mx(c, ik, 0.55 * FS); }); p2 = mx(p2, ik, 0.4 * FS); p1 = mx(p1, [255, 252, 230], 0.4 * fr); }
  for (i = 0; i < R.length; i++) {
    e = R[i]; h = e[2]; g = gust(e[0], ph + e[3] * 0.06); f = clamp(LEAN + GAMP * g + 0.03 * Math.sin(t * (1.1 + e[3] * 0.1) + e[3]) * (1 - w[10] * 0.8), 0, 1.05); n = rn(h * (1 - 0.3 * f * f)); L = h * f * 0.95; c = cs[e[4]]; if (g > 0.4) c = mx(c, p1, 0.6 * (g - 0.4) * Math.min(1, GAMP * 6));
    stem(e, n, L, near, c, lit); x = rn(e[0] + L); y = e[1] - n; if (near) blades(e, i, n, L, f, c, g);
    if (e[5]) plume(x, y, f, near, i, p1, p2, hd); else if (hd > 0.5 && near) bar(x - 1, y - 1, 3, 1, P.sn);
  }
}
var PT = new Float64Array(257); (function () { for (var i = 0; i < 257; i++) PT[i] = Math.pow(i / 256, 1.9); })();
function put(x, y, c) { if (x < 0 || y < 0 || x >= W || y >= H) return; var i = (y * W + x) * 3; F[i] = c[0]; F[i + 1] = c[1]; F[i + 2] = c[2]; }
function stem(e, n, L, near, c, lit) {
  var j, x, y0 = e[1], st = 256 / n, X = e[0] + 0.5, d, lo, m = n * 0.42, m2 = n * 0.7, hi = e[4] === 0 ? lit : c;
  if (!near) { for (j = 0; j < n; j++) put(fl(X + L * PT[fl(j * st)]), y0 - j, c); return; }
  d = mx(c, P.r2, 0.55); lo = mx(d, ik, 0.3);
  for (j = 0; j < n; j++) { x = fl(X + L * PT[fl(j * st)]); put(x, y0 - j, j < m ? d : j > n * 0.5 ? hi : c); if (j < m2) put(x + 1, y0 - j, j < m ? lo : d); }
}
/* long blades that arch over and hang */
function blades(e, i, n, L, f, c, g) { var k, j, m, x0, y0, sd, len, u; for (k = 0; k < 2; k++) { if ((i + k) % 3 === 2) continue; m = 0.36 + 0.24 * k; x0 = e[0] + L * Math.pow(m, 1.9); y0 = e[1] - n * m; sd = e[0] < 60 && i % 3 && f < 0.4 ? -1 : 1; len = 9 + (i * 5 + k * 3) % 6; for (j = 1; j < len; j++) { u = j / len; q(rn(x0 + sd * j * (0.85 + 0.3 * f)), rn(y0 - (9 * u - 11 * u * u) * (1 - f * 0.7) + S.sn * u * 2), j < 3 ? mx(c, P.r2, 0.4) : c); } } }
function plume(x, y, f, near, i, p1, p2, hd) {
  var PL = near ? 11 + i % 2 : 3, sag = 0.3 + 0.35 * hd + 0.3 * S.wet + 0.2 * S.slush, a = -1.2 + f * 1.1 + sag * 0.3 * (1 - 0.8 * Math.min(1, f)), px = x + 1e-9, py = y - 1 + 1e-9, j, d, wd2, up, c;
  for (j = 0; j < PL; j++) { wd2 = near ? PW[j] : 1; up = a > -0.75; for (d = 0; d < wd2; d++) { c = d === 0 ? (near && hd > 0.35 ? P.sn : p1) : d >= wd2 - 1 && wd2 > 1 ? p2 : (hd > 0.7 && d === 1) ? P.sn : (i + j) % 4 === 0 && d === 2 ? p2 : p1; q(up ? px : px + d - 1, up ? py + d - 1 : py, c); } if (near && S.slush > 0.5 && j % 3 === 1) bar(px, py + wd2 - 1, 1, 2, P.sn, 0.9); px += Math.cos(a) * (near ? 1 : 0.8); py += Math.sin(a) * (near ? 1 : 0.8); a += (0.06 + 0.13 * sag) * (1.1 - Math.min(1, f)) * (a < 1.1 ? 1 : 0); }
  if (near && f > 0.35 && w[2] + w[11] > 0.4) q(px + 2 + rn(2 * Math.sin(t * 3 + i)), py, p1, 0.8);
}

/* ---- drawing one goose. Every pose is ten numbers, so each change passes through the poses between ---- */
var GID = ['G', 'W', 'F', 'B', 'L', 'Y'];
function gbody(G, cx, cy, s, f, sq, pi, y1, C, rim, ra, open, lx) {
  var cs = Math.cos(pi), sn = Math.sin(pi), R = 11 * s + 1, X, Y, dx, dy, u, v, n, tp, bt, c, k = 1 / (s * sq) * f, ks = 1 / s, pl = G.pl, sm1 = s < 0.72;
  for (Y = fl(cy - R); Y <= cy + R; Y++) { if (Y >= y1) break; for (X = fl(cx - 11 * s - 1); X <= cx + 11 * s + 1; X++) {
    dx = (X + 0.5 - cx) * k; dy = (cy - Y - 0.5) * ks; u = dx * cs + dy * sn; v = (-dx * sn + dy * cs) / pl; if (u < -10 || u > 8) continue; n = fl((u + 10) * 2); tp = TOPT[n]; bt = BOTT[n]; if (v > tp || v < bt) continue;
    /* folded wing on top, pale line under it, flank, white stern */
    if (u < -7.2) c = v > 1.7 ? C.pr : C.wh; else if (u < -3.6 && v < 0.1 - (u + 7) * 0.5) c = C.wh;
    else if (u > 4.6) c = C.br; else if (v > -0.9 + (u < -3 ? 0.9 : 0)) { c = u < -4 && v < 1.6 ? C.pr : C.bk; if (!sm1 && u > -4.4 && u < 4 && ((u * 0.9 + v * 1.1 + 40) % 3.1) < 0.95 && v < tp - 0.9) c = C.b2; if (sm1 && v < 0 && u > -3) c = C.b2; }
    else if (v > -1.8 && u > -4) c = C.ln; else c = C.fk;
    if (C.bb && v < -1.6 && v > -3.6 && u > -2.5 && u < 4 && (u + 20) % 2.4 < 1.1) c = C.bb;
    if (v < bt + 1.1 && u > -5) c = C.sh; if (ra > 0.02 && (v > tp - 1.15 / s || (dx * f * lx > 5.5))) c = mx(c, rim, ra);
    q(X, Y, c);
  } }
}
function wing(G, cx, cy, s, f, sq, ph, op, far, C, pi, y1) {
  var a = 0.12 + 0.95 * Math.sin(ph), b = 0.05 + 1.15 * Math.sin(ph - 0.95), cs = Math.cos(pi), sn = Math.sin(pi), o = far ? 1.6 : -1.2, ax = 4, ay = 2.4, bx = -4.2, by2 = 1.6, cxx = lerp(1, 3.2, op), cy2 = 2.2 + op * (8.2 * Math.sin(a) + o * Math.cos(a)), dx = cxx - lerp(4, 5.5, op), dy = cy2 + op * (9.4 * Math.sin(b) + o * Math.cos(b)), ex = cxx - 6.6, ey = cy2 - op * 0.8 * Math.sin(a) - 0.5;
  function T(u, v) { if (far) { u += 1.6; } return [cx + f * sq * s * (u * cs - v * sn), cy - s * (u * sn + v * cs)]; }
  var A = T(ax, ay), B = T(bx, by2), Cc = T(cxx, cy2), D = T(dx, dy), E = T(ex, ey), mid = far ? C.sh : C.bk;
  poly([Cc, D, T(dx - 2.4, dy - (dy > cy2 ? 1.2 : -1.2)), E], C.pr, y1); poly([A, Cc, E, B], mid, y1);
  ln(A[0], A[1], Cc[0], Cc[1], far ? mid : C.b2); ln(Cc[0], Cc[1], D[0], D[1], far ? C.pr : mid);
}
function head(G, x, y, f, k, big, C) {
  var H0 = (big ? HEADS : HEADSM)[k === 3 ? 0 : k], M = H0[0], j, i, ch, c; if (k === 3) f = -f;
  for (j = 0; j < M.length; j++) for (i = 0; i < M[j].length; i++) { ch = M[j].charAt(i); if (ch === '.') continue; c = ch === 'h' ? C.hd : ch === 'e' ? C.ey : ch === 'f' ? C.fc : ch === 'k' ? C.ck : ch === 'b' ? C.bl : C.bt; q(x + f * (i - H0[1]), y + j - H0[2], c); }
}
function drawGoose(id, g) {
  var G = GS[id], s = rn(g.s * 40) / 40, z = g.z, f = g.f, sq = g.tn > 0 ? 0.42 + 0.58 * Math.abs(g.tn / 0.25 - 1) : 1, A = 0.1, C = { bk: 0, b2: 0, fk: 0, br: 0, nk: 0, n2: 0, hd: 0, fc: 0, ck: 0, bl: 0, bt: 0, lg: 0, pr: 0, bb: 0, wh: 0, ln: 0, sh: 0, ey: 0 }, k, X = rn(g.x), fo = g.fo, gy = rn(g.y), i, u, v, a, b;
  for (i = 0; i < GK.length; i++) { k = GK[i]; if (G[k]) C[k] = tone(G[k], A); } if (id === 'W' && S.sn > 0.1) { k = 0.3 * S.sn; C.bk = mx(C.bk, tone([110, 140, 196], A), k); C.fk = mx(C.fk, tone([110, 140, 196], A), k); C.br = mx(C.br, tone([110, 140, 196], A), k * 0.6); C.nk = mx(C.nk, tone([110, 140, 196], A), k * 0.6); C.b2 = mx(C.b2, tone([100, 130, 190], A), k); } C.wh = tone([250, 250, 252], A); C.ln = mx(C.fk, C.wh, 0.6); C.sh = mx(C.fk, ik, 0.3); C.ey = id === 'B' ? [250, 250, 250] : id === 'W' || id === 'Y' ? [40, 40, 70] : [20, 20, 40]; if (id === 'B') C.ey = tone([20, 20, 36]); C.fc = C.fc || C.hd; C.ck = C.ck || C.hd;
  if (id === 'G') C.ey = tone([244, 236, 220], A);
  var lx = wu > wn ? (g.x > S.sx ? -1 : 1) : (g.x > MX ? -1 : 1), rim = mx(P.lo, [255, 255, 255], 0.2), ra = Math.min(0.85, 0.75 * sunV + 0.6 * moonV + 0.8 * FL + 0.5 * FS), fly = g.fly, cy = g.cy + (fly ? 0 : g.bob), y1 = fo > 0.35 && !fly ? gy + 1 : 99, pi = z[0], by1 = cy;
  cy = rn(cy * 2) / 2; if (z[7] > 0.05) wing(G, X + 0.5, cy, s, f, sq, g.wp, z[7], 1, C, pi, y1);
  /* legs */
  if (z[9] > 0.05) { a = X + f * sq * s * 1; for (i = 0; i < 2; i++) { u = a + f * s * (5.5 + i * 1.5) * z[9]; v = cy + s * (4 + 3.2 * z[9] - i); ln(a - f * i, cy + 3 * s, u, v, C.lg); bar(u, v - 1, 2, 2, C.lg); q(u + f, v - 2, C.lg); } }
  else if (fo < 0.6 && z[1] < 0.6 && !fly) for (i = 0; i < 2; i++) { if (i && g.one > 0.5) { q(X - f * s, cy + 4 * s, C.lg); continue; } a = X + f * sq * s * (i ? -1.2 : 0.8) + (i ? 0 : 0); v = Math.sin(g.ph * PI + (i ? PI : 0)); b = g.mv; u = a + f * s * 2.4 * v * b; k = gy - Math.max(0, Math.cos(g.ph * PI + (i ? PI : 0))) * b * 1.6 * s; k = rn(Math.min(k, y1)); ln(a, cy + 3 * s, u, k, C.lg); bar(f > 0 ? u : u - (s > 0.7 ? 2 : 1), k, s > 0.7 ? 3 : 2, 1, C.lg); }
  gbody(G, X + 0.5, cy, s, f, sq, pi, y1, C, rim, ra, z[7], lx);
  if (S.sb > 0.05 && !fly && z[7] < 0.1 && g.sb > 0.05 && Math.abs(pi) < 0.4) for (i = -6; i < 4; i++) if (hs(i * 3.7 + X) < g.sb) bar(X + f * i * s, cy - 4.2 * s * G.pl * (i < -3 ? 0.8 : 1), 1, s > 0.7 && i > -5 ? 2 : 1, P.sn);
  if (z[7] > 0.05) wing(G, X + 0.5, cy, s, f, sq, g.wp, z[7], 0, C, pi, y1);
  /* neck: one curve from breast to head */
  var x0 = 5.2, y0 = 0.6, cs = Math.cos(pi), sn = Math.sin(pi), hx = z[4], hy = z[5] * (z[5] > 3 ? G.nl : 1), px, py, wn2, m, n = 9, ct = z[2], cu = z[3], ox = 0; if (sq < 0.99) ox = 0;
  function TX1(u, v) { return X + 0.5 + f * sq * s * (u * cs - v * sn); } function TY1(u, v) { return cy - s * (u * sn + v * cs); }
  for (i = 0; i <= n; i++) { m = i / n; u = (1 - m) * (1 - m) * x0 + 2 * m * (1 - m) * ct + m * m * hx; v = (1 - m) * (1 - m) * y0 + 2 * m * (1 - m) * cu + m * m * hy; px = TX1(u, v); py = TY1(u, v); wn2 = Math.max(s > 0.62 ? 2 : 1, rn(lerp(4.4, 2.3, Math.min(1, m * 1.5)) * s)); px = rn(px - wn2 / 2); py = rn(py - wn2 / 2); k = m < 0.22 ? C.br : C.nk; for (a = 0; a < wn2; a++) for (b = 0; b < wn2; b++) if (py + b < y1) { var cc = k; if (C.n2 && m >= 0.22 && (f > 0 ? a === wn2 - 1 : a === 0)) cc = C.n2; if (ra > 0.02 && a === (lx > 0 ? wn2 - 1 : 0) && m > 0.2) cc = mx(cc, rim, ra * 0.8); q(px + a, py + b, cc); } }
  u = rn(TX1(hx, hy) - 0.5); v = rn(TY1(hx, hy)); k = z[8]; if (sq < 0.8) k = 4;
  if (v < y1) head(G, u, v, f, k, s > 0.66, C); g.hx = u; g.hy = v;
  /* the waterline: a pale lip and a broken reflection */
  if (fo > 0.35 && !fly) { k = 9 * s; wbar(X - k, gy + 1, rn(2 * k), foam, 0.5 * fo); for (i = 1; i < 4; i++) wbar(X - k * (0.8 - i * 0.14) + rn(Math.sin(t * 1.3 + i)), gy + 1 + i, rn(k * (1.5 - i * 0.25)), C.fk, (gy > 50 && X < 60 ? 0.22 : 0.4) * fo); }
}

/* ---- what each goose does. pose = [pitch, sit, neck bend x y, head x y, -, wings, head view, feet out] ---- */
function gpose(act, g, n) {
  var T = t + n * 3.7, u, v, afl = g.fo > 0.5, z = afl ? [0, 0, 9, 5, 8, 9, 0, 0, 0, 0] : [0.04, 0, 9, 5.5, 8.4, 10.4, 0, 0, 0, 0];
  if (!afl) { if (act === 's') act = 'n'; if (act === 'u') act = 'g'; if (act === 'b') act = 'f'; } else { if (act === 'g') act = 'e'; if (act === 'n' || act === 'k' || act === 'm') act = 's'; }
  switch (act) {
    case 'w': u = mod(T, 9); return [0.14, 0, 8.6, 6, 7.4, 12, 0, 0, u < 4.5 ? 0 : u < 4.8 ? 4 : u < 7.4 ? 3 : u < 7.7 ? 4 : 0, 0];
    case 'l': return [0.12, 0, 8.6, 6, 7.4, 12.6, 0, 0, 0, 0];
    case 'c': u = mod(T, 5); return [0.1, 0, 9, 6, 8, 11.6, 0, 0, u < 1.8 ? 6 : 0, 0];
    case 'g': u = mod(T, 8); if (u > 6.2) return [0.05, 0, 9, 5.5, 8.6, 10.2, 0, 0, 0, 0]; return [-0.12, 0, 13, 4, 11.6 + 0.8 * Math.sin(t * 3 + n), -5.2 + 0.7 * Math.sin(t * 5 + n), 0, 0, 2, 0];
    case 'e': u = mod(T, 6); if (u > 3.4) return z; return [-0.05, 0, 11, 3.5, 10.4, 0.4 + 0.8 * Math.sin(t * 5), 0, 0, 2, 0];
    case 'p': u = mod(T, 10); v = Math.sin(t * 5.5 + n); if (u < 6) return [0.05, 0, 9.4, 9, -0.5 + v * 0.8, 6 + v * 0.4, 0, u > 4.4 ? 0.14 : 0.03, 3, 0]; if (u < 6.9) return z; return [0.05, 0, 10, 6, 6.8, 2.4 + v * 0.7, 0, 0, 2, 0];
    case 'z': return [0, 0, 8, 7.4, 1.4, 5.6 + 0.2 * Math.sin(t), 0, 0, 5, 0];
    case 'Z': return [0, 1, 8, 7, 1.4, 5.4 + 0.2 * Math.sin(t), 0, 0, 5, 0];
    case 'r': return [0, 1, 8.6, 5, 7.6, 8.4, 0, 0, mod(T, 7) > 5 ? 4 : 0, 0];
    case 'f': u = mod(T, 7.5); if (u < 2.6) return [0.62, 0, 8, 4, 8.6, 10, 0, Math.min(1, 1.6 * Math.min(u, 2.6 - u) + 0.1), 0, 0]; if (u < 3.4) return [0, 0, 9, 5, 9, 9, 0, 0.12, 1, 0]; return z;
    case 'u': u = mod(T, 7); if (u < 4.6) return [-1.3 + 0.07 * Math.sin(t * 4), 0, 8, 0, 11, 0, 0, 0, 2, 0]; if (u < 5.1) return [-0.3, 0, 11, 3, 10.5, 0, 0, 0, 2, 0]; return z;
    case 'b': u = mod(T, 6); if (u < 1.8) return [-0.25 + 0.2 * Math.sin(t * 6), 0, 11, 2, 10, 0, 0, 0.3, 2, 0]; if (u < 4) return [0.3 + 0.08 * Math.sin(t * 8), 0, 8, 6, 5.5, 9.5, 0, 0.55, 6, 0]; return z;
    case 'h': return [-0.02, 1, 8, 1.6, 7.2, 3.2 + 0.3 * Math.sin(t * 2.2 + n), 0, 0.03, 0, 0];
    case 'i': u = mod(T, 4.2); if (u < 0.6) return [0.1, 0, 9, 6, 7.6, 11.4, 0, 0.35, 6, 0]; return [0, 0.5, 7.6, 5, 4.6, 5.2 + 0.4 * Math.sin(t * 7), 0, 0.16, 1, 0];
    case 'k': u = mod(T, 6); if (u < 1.5) { v = Math.sin(u / 1.5 * PI); return [0.5 * v * Math.sin(t * 7), 0, 9, 5, 9.4, 8.6, 0, 0.7 * v, 0, 0]; } return u < 3.4 ? [-0.05, 0, 11, 5, 10.6, 2, 0, 0, 1, 0] : z;
    case 'd': return [0.16, 0, 8.6, 5, 7.6, 11, 0, 0, mod(T, 6) > 3 ? 4 : 0, 0];
  }
  return z;
}
function bez(p, u) { var v = 1 - u, a = v * v * v, b = 3 * v * v * u, c = 3 * v * u * u, d = u * u * u; return [a * p[0][0] + b * p[1][0] + c * p[2][0] + d * p[3][0], a * p[0][1] + b * p[1][1] + c * p[2][1] + d * p[3][1]]; }
function gs(y, id) { return clamp((y - HOR) / 30, 0.42, 1.05) * GS[id].z; }
function newGoose(id, e) { var g = { x: e.x, y: e.y, f: e.f, tn: 0, tf: e.f, vx: 0, vy: 0, ph: 0, mv: 0, z: null, fo: 0, s: 0, wp: 0, cy: 0, bob: 0, e: e, fly: null, rest: 3 + (e.act === 'L' ? 1e-9 : 6 * hs(e.n)), one: 0, sb: 0, hx: 0, hy: 0, at: 1, pu: hs(e.n) * 3, stp: 0, hv: 0 }; g.fo = float(g); return g; }
function float(g) { var x = clamp(rn(g.x), 0, W - 1), y = clamp(rn(g.y), 0, H - 1), i = y * W + x; return S.ice > IC[i] ? 0 : sm(S.lvl - GH[i], 0.2, 2.6); }
function splash(x, y, k) { S.sp.push([x, y, 0, k]); S.rg.push([x, y + 1, 0, 2.6, 13 * k]); S.rg.push([x, y + 1, -0.4, 2.8, 9 * k]); }
function geese() {
  var id, g, e, L = [], i;
  for (i = 0; i < 6; i++) { id = GID[i]; e = SL[id]; g = S.G[id] || (S.G[id] = newGoose(id, e)); if (S.fresh || S.ck > 0.3 + e.n * 0.65) g.e = e; moveGoose(id, g, g.e); }
}
function ready(e) { return e.act !== 'L' && e.act !== 'H'; }
function moveGoose(id, g, e) {
  var act = e.act, dx, dy, d, v, vx, vy, f, fr, pz, i, k, ex, gx = e.x, gy = e.y, p, u, sp, base;
  if (!g.fly && g.at && S.tk > 1.5 + e.n * 0.6 && g.e === SL[id] && g.tn <= 0 && g.f === e.f) { g.rest -= dt; if (act === 'L' && g.rest < 0 && S.air < 1 && (!S.sk.on || S.sk.x < 12)) takeoff(g, 0); if (act === 'H') takeoff(g, 1); }
  if (g.fly) { flight(id, g, e); return; }
  if (act === 'L') act = 's'; if (act === 'H') act = 'f';
  /* small wanderings within the place */
  if (act === 'g') gx += 2 * Math.sin(fl((t + e.n * 3.7) / 8) * 1.7); if (act === 's' || act === 'e') gx += (gy < 48 ? 0.7 : gy < 50 ? 1.6 : 3) * Math.sin(t * 0.16 + e.n * 2.1); if (act === 'm') gx += e.r * Math.sin(t * 0.21);
  dx = gx - g.x; dy = gy - g.y; d = Math.sqrt(dx * dx + dy * dy * 4); sp = (g.fo > 0.5 ? 8 : 9) * (act === 'm' || g.at ? 0.62 : 1); v = Math.min(sp, d * 1.6); g.at = d < (g.at ? 9 : 1.6) ? 1 : 0;
  vx = d > 0.4 ? dx / d * v : 0; vy = d > 0.4 ? dy / d * v : 0; f = Math.abs(vx) > 1.2 && (Math.abs(dx) > 5 || vx * g.f > 0) ? (vx > 0 ? 1 : -1) : g.at ? (act === 'm' ? g.f : e.f) : g.f; if (g.fo < 0.5 && act === 'g' && Math.abs(vx) < 3) f = g.f;
  if (act === 'g' && Math.abs(dx) < 4) f = e.f; 
  turn(g, f); if (g.tn > 0) { vx *= 0.15; vy *= 0.4; } g.vx += clamp(vx - g.vx, -14 * dt, 14 * dt); g.vy += clamp(vy - g.vy, -10 * dt, 10 * dt); g.x += g.vx * dt; g.y += g.vy * dt;
  v = Math.sqrt(g.vx * g.vx + g.vy * g.vy * 2); g.ph += v * dt / (3.6 * g.s + 0.6); g.mv += clamp(sm(v, 0.6, 3) - g.mv, -5 * dt, 5 * dt); k = float(g); g.fo += clamp(k - g.fo, -1.3 * dt, 1.3 * dt);
  pz = gpose(v > 3 && act !== 'm' && act !== 's' ? 'd' : act, g, e.n); if (v > 1.5 && g.fo < 0.5) { pz[4] += 0.7 * Math.sin(g.ph * TAU); if (act === 'g') pz = gpose('d', g, e.n); }
  settle(g, pz, 5.5); g.s += clamp(gs(g.y, id) - g.s, -0.3 * dt, 0.3 * dt); if (S.fresh) g.s = gs(g.y, id);
  g.wp += dt * 13.5 * (g.z[7] > 0.3 ? 1 : 0); base = lerp(lerp(7.6, 3.9, g.z[1]), 2.1, g.fo); g.cy = g.y + 0.5 - base * g.s - (g.fo > 0.5 && g.z[0] < -0.8 ? 1.5 * g.s : 0); g.bob = g.fo > 0.5 ? (0.35 + 1.6 * w[11] + 0.6 * w[2]) * Math.sin(t * 1.7 + e.n * 2) : -g.mv * 0.6 * Math.abs(Math.sin(g.ph * PI));
  g.one += clamp((act === 'z' && g.fo < 0.3 ? 1 : 0) - g.one, -3 * dt, 3 * dt); g.sb = clamp(g.sb + (S.sn > 0.5 && r[9] > 0.4 && g.z[7] < 0.1 && (act === 'z' || act === 'Z' || act === 'r' || act === 'w') ? dt * 0.08 : -dt * 0.5), 0, 0.85); if (S.fresh && pg === 9 && (act === 'z' || act === 'Z')) g.sb = 0.7;
  if (g.fo > 0.5 && (act === 'b' && g.z[7] > 0.3 || act === 'u' && g.z[0] < -0.6) && Math.random() < dt * 5) { if (act === 'b') S.sp.push([g.x + (Math.random() - 0.5) * 8, g.y, 0, 0.35]); S.rg.push([g.x, g.y + 1, 0, 1.6, 7 * g.s + 2]); }
  if (g.fo > 0.5 && v > 2 && (g.stp -= dt) < 0) { g.stp = 0.9; S.rg.push([g.x - g.f * 4, g.y + 1, 0.3, 2, 6]); }
}
function turn(g, f) { if (f !== g.tf && g.tn <= 0 && S.tl <= 0) { g.tf = f; g.tn = 0.5; S.tl = 0.3; } if (g.tn > 0) { g.tn -= dt; if (g.tn <= 0.25) g.f = g.tf; if (g.tn < 0) g.tn = 0; } }
function settle(g, pz, sp) {
  var i, k; if (!g.z) { g.z = pz.slice(); g.hv = 0; return; } if (S.fresh) { g.z = pz; return; } k = 1 - Math.exp(-dt * sp); for (i = 0; i < 10; i++) if (i !== 8) g.z[i] += (pz[i] - g.z[i]) * k;
  /* the head comes round by way of a front view */
  if (pz[8] !== g.z[8]) { g.hv += dt; var bk = pz[8] === 3 || pz[8] === 5, was = g.z[8] === 3 || g.z[8] === 5; if (bk !== was && g.z[8] !== 4 && pz[8] !== 4) { if (g.hv > 0.12) { g.z[8] = 4; g.hv = 0; } } else if (g.hv > 0.14) { g.z[8] = pz[8]; g.hv = 0; } } else g.hv = 0;
}
/* once round: up over the moon, about behind the plume grass, back across the moon, down on the left and in, feet first */
var RND = [null, { d: 3.8, p: [[92, 12], [114, 10], [124, 26], [98, 22]] }, { d: 4.8, p: [[98, 22], [66, 18], [62, 9], [34, 14]] }, { d: 3.4, p: [[34, 14], [14, 18], [-8, 25], [0, 38]] }];
function takeoff(g, hang) {
  var f = g.f, x = g.x, y = g.y; g.fly = hang ? { m: 'to', k: 0, u: 1e-9, d: 3.4, to: null, p: [[x, y - 4], [x + f * 16, y - 7], [f > 0 ? 108 : 60, 26], [84, 18]] } : { m: 'up', k: 0, u: 1e-9, d: 4.4, to: null, p: [[x, y - 3], [x + 20, y - 6], [66, 14], [92, 12]] };
  g.at = 0; S.air++; g.cy0 = 0; splash(x, y, g.fo > 0.5 ? 0.5 : 0);
}
function come(g, gx, gy, x, y, f) { var a = gx - f * 28; return { m: 'in', k: 0, u: 1e-9, d: f > 0 ? 2.1 : 3.2, to: [a, gx, gy, f], p: [[x, y], f > 0 ? [x + 5, y + 7] : [x - 14, y - 1], [a - f * 12, gy - 6], [a, gy - 3]] }; }
function flight(id, g, e) {
  var F1 = g.fly, u, a, b, pz, k, vx, vy, gx = e.x, gy = e.y, foul = pg >= 5 && pg !== 9 && F1.m !== 'sk' && F1.m !== 'hov'; F1.u += dt / F1.d * (foul && F1.m !== 'in' ? 1.45 : 1); g.mv = 0; g.bob = 0; if (gx < 34 || gx > 50 || gy > 54) { gx = 40; gy = 52; }
  if (F1.m === 'sk') { skid(g, F1); return; }
  if (F1.m === 'hov') {
    a = 84 + 5 * Math.sin(t * 0.43) + 2 * Math.sin(t * 1.1); b = 18 + 2.4 * Math.sin(t * 0.7 + 1); g.x += clamp(a - g.x, -9 * dt, 9 * dt); g.cy += clamp(b - g.cy, -7 * dt, 7 * dt); turn(g, -1); k = 0.9 + 0.35 * Math.sin(t * 0.9); g.wp += dt * 12 * k; settle(g, [0.12 + 0.05 * Math.sin(t * 1.3), 0, 10, 1.6, 13.2, 2.4, 0, 1, 0, 0], 5);
    if (e.act !== 'H' && S.tk > 1) g.fly = come(g, gx, gy, g.x, g.cy, -1); return;
  }
  k = F1.m === 'up' || F1.m === 'to' ? Math.pow(Math.min(1, F1.u), 1.35) : Math.min(1, F1.u); a = bez(F1.p, k); vx = a[0] - g.x; vy = a[1] - g.cy; if (F1.u < dt / F1.d * 1.5 && (F1.m === 'up' || F1.m === 'to')) { vx = F1.p[1][0] - F1.p[0][0]; vy = 0; g.cy0 = g.cy - a[1]; }
  g.x = a[0]; g.cy = a[1] + g.cy0 * Math.max(0, 1 - F1.u * 6) * (F1.m === 'up' || F1.m === 'to' ? 1 : 0); if (Math.abs(vx) > 0.05) turn(g, vx > 0 ? 1 : -1); g.wp += dt * (F1.m === 'in' && F1.u > 0.7 ? 14.5 : 12);
  g.s += clamp((F1.m === 'in' ? gs(gy, id) : 0.62 * GS[id].z) - g.s, -0.12 * dt, 0.12 * dt);
  u = clamp(-vy / (Math.abs(vx) + 0.3), -0.4, 0.5); pz = [u * 0.8, 0, 10, 1.6, 13.4, 2.2, 0, 1, 0, 0]; if (F1.m === 'in' && F1.u > 0.55) pz = [0.55, 0, 9, 3, 10.6, 7, 0, 1, 0, 1]; settle(g, pz, F1.m === 'in' ? 9 : 7);
  if (F1.m === 'up' && F1.u < 0.22 && g.fo > 0.5 && Math.random() < dt * 5) S.sp.push([g.x - g.f * 5, g.y, 0, 0.36]);
  if (F1.u < 1) return;
  if (F1.m === 'to') { g.fly = { m: 'hov', k: 0, u: 1e-9, d: 1, to: null, p: null }; S.air--; return; }
  if (F1.m === 'in') { k = F1.to; g.y = k[2]; g.x = k[0]; g.fo = float(g); if (g.fo > 0.4) splash(g.x + g.f * 2, g.y, 0.55); S.tr.on = 1; S.tr.a = S.tr.b = g.x; S.tr.y = g.y; S.tr.q = 1e-9; S.tr.ice = g.fo < 0.3 ? 1 : 0; g.fly = { m: 'sk', k: 0, u: 1e-9, d: 2.9, to: k, p: null }; return; }
  k = F1.k + 1; g.cy0 = 0; if (k === 2 && foul) { S.air--; g.fly = come(g, gx, gy, g.x, g.cy, -1); } else if (k < 4) g.fly = { m: 'rd', k: k, u: 1e-9, d: RND[k].d, to: null, p: RND[k].p }; else { S.air--; g.fly = come(g, gx, gy, 0, 38, 1); }
}
/* down: the feet plough a long bright furrow (over ice: it slides along on its seat and leaves a scratch) */
function skid(g, F1) {
  var u = Math.min(1, F1.u), T = F1.to, ice = S.tr.ice, up = 1 - sm(u, 0.35, 0.75); g.x = lerp(T[0], T[1], 1 - (1 - u) * (1 - u)); g.cy = g.y + 0.5 - lerp(3.6, ice ? 3.9 : 2.1, u) * g.s; S.tr.b = g.x; g.wp += dt * (u < 0.35 ? 13 : 5); g.fo += clamp(float(g) - g.fo, -dt, dt);
  settle(g, [lerp(0.6, 0, sm(u, 0.3, 0.9)), ice ? 1 : 0, 9, 3.4, 10, 7.4, 0, up * (ice ? 0.6 + 0.4 * Math.sin(t * 7) : 1), 0, u < 0.8 ? 1 - sm(u, 0.4, 0.8) : 0], 8);
  if (u < 0.6 && !ice && Math.random() < dt * 7) S.sp.push([g.x - g.f * 3, g.y + 1, 0, 0.42 * (1 - 0.6 * u)]);
  if (u >= 1) { g.fly = null; g.vx = g.f * 1.5; g.vy = 0; g.rest = 5.5 + 3 * hs(fl(t)); g.at = 0; g.bob = 0; if (ice) g.fo = 0; }
}
function streak() {
  var T = S.tr, x, a, x0, x1, n, br, k, l; if (!T.on) return; T.q += dt; if (T.q > 9) { T.on = 0; return; } x0 = Math.min(T.a, T.b); x1 = Math.max(T.a, T.b); a = 1 - sm(T.q, 3.5, 9); br = sm(T.q, 2.5, 8) * 0.8; l = [255, 255, 246];
  if (T.ice) { for (x = x0; x < x1; x++) if (hs(rn(x)) > br * 0.7) { q(x, T.y, mx(P.wa, P.wb, 0.6), 0.75 * a); q(x, T.y + 1, l, 0.8 * a); } return; }
  for (x = x0; x <= x1; x++) { k = Math.abs(x - T.b); n = Math.min(3.4, T.q * 0.5 + k * 0.05); if (vn(x * 0.35, T.y, 5) + 0.12 * Math.sin(x * 0.7 + t * 2) > br) { wq(x, T.y + 1, l, 0.95 * a); if (k > 2 && T.q < 5) wq(x, T.y + 2, foam, 0.7 * a); } if (hs(rn(x) * 1.9) > 0.35 + br * 0.5) { wq(x, T.y + 1 - n, foam, 0.75 * a); wq(x, T.y + 2 + n, foam, 0.75 * a); } }
}
/* water thrown up: a fan of uneven torn plumes */
function splashes() {
  var i, p, j, u, h, x, k; for (i = 0; i < S.sp.length; i++) { p = S.sp[i]; p[2] += dt; if (p[2] > 0.95 || p[3] <= 0) { S.sp.splice(i--, 1); continue; } u = p[2]; for (j = -4; j <= 4; j++) { k = p[3]; if (k < 0.65 && (j + 8) % 3 === 1) continue; h = k * (10 - Math.abs(j) * 1.3 + 4 * (hs(j * 3.1 + p[0]) - 0.5)) * 4 * u * (1.02 - u); x = p[0] + j * k * (1 + u * 2.2); if (h > 1.5) { ln(x - j * 0.3, p[1] - h * 0.6, x, p[1] - h, foam); if (j % 2 === 0) q(x + (j > 0 ? 1 : -1), p[1] - h - 2, foam, 0.8); } } if (u < 0.5) wbar(p[0] - 6 * p[3], p[1], rn(12 * p[3]), foam, 0.9); }
}
/* breath in cold or misty air: a torn wisp that drifts and thins */
function breaths() {
  var id, g, i, p, on = w[4] + w[9] + 0.6 * w[8] > 0.5, u, c = mx(P.sn, [255, 255, 255], 0.4);
  if (on) for (i = 0; i < 6; i++) { g = S.G[GID[i]]; g.pu -= dt; if (g.pu < 0 && !g.fly && g.z[8] !== 5 && g.z[8] !== 2) { g.pu = 2.6 + 2.6 * hs(fl(t) + g.s * 9); S.pf.push([g.hx + g.f * 5, g.hy, 0, g.z[8] === 3 ? -g.f : g.f, g.s]); } }
  for (i = 0; i < S.pf.length; i++) { p = S.pf[i]; p[2] += dt; u = p[2] / 1.9; if (u > 1) { S.pf.splice(i--, 1); continue; } var X = p[0] + p[3] * u * 6 * p[4] + u * WIND * 5, Y = p[1] - u * 3, L = 1 + rn(3.5 * Math.min(1, u * 2) * p[4]); bar(X, Y, L, 1, c, 0.9 * (1 - u)); bar(X + p[3] + 1, Y - 1, Math.max(1, L - 2), 1, c, 0.8 * (1 - u)); if (u > 0.3) q(X + p[3] * 3, Y + 1, c, 0.6 * (1 - u)); }
}

/* ---- mist, cloud shadow, falling weather ---- */
function veil(y0, y1, a, c) { if (a < 0.02) return; for (var y = y0; y < y1; y++) for (var x = 0, i = y * W * 3, v = a * Math.min(1, (y - y0 + 1) / 5) * Math.min(1, (y1 - y) / 4); x < W; x++, i += 3) { F[i] += (c[0] - F[i]) * v; F[i + 1] += (c[1] - F[i + 1]) * v; F[i + 2] += (c[2] - F[i + 2]) * v; } }
/* a bank of mist lying on the marsh: bodies drown in it, necks stand out */
function lowFog(a, c) {
  if (a < 0.02) return; var x, y, i, tp, v, u = t * 1.5, e; for (x = 0; x < W; x++) { tp = 47.5 + 5 * (vn((x + u) * 0.07, 1, 51) - 0.5) + 3 * (vn((x + u * 1.6) * 0.19, 5, 52) - 0.5); e = 0.8 + 0.4 * (vn((x - u) * 0.05, 8, 53) - 0.5); for (y = fl(tp); y < H; y++) { v = a * e * (y < tp + 2 ? 0.45 : y < tp + 4 ? 0.75 : 1) * (y > 57 ? 1 - (y - 57) * 0.02 : 1); i = (y * W + x) * 3; F[i] += (c[0] - F[i]) * v; F[i + 1] += (c[1] - F[i + 1]) * v; F[i + 2] += (c[2] - F[i + 2]) * v; } }
}
function shade(x, y) { return sm(Math.sin((x + (y - 32) * 0.9 - S.cs) * TAU / 118) + 0.2 * Math.sin((x - S.cs) * 0.29 + y * 0.4) + 0.14 * Math.sin((x - S.cs) * 0.15 - y * 0.33), 0, 0.2); }
function cloudShade() { var a = w[1] * (0.3 * wd + 0.3 * wn + 0.24 * wu), x, y, v, n; if (a < 0.02) return; for (y = HOR - 5; y < H; y++) for (x = 0; x < W; x += 2) { v = shade(x, y) * a; if (v < 0.01) continue; n = (y * W + x) * 3; F[n] *= 1 - v * 1.1; F[n + 1] *= 1 - v; F[n + 2] *= 1 - v * 0.68; F[n + 3] *= 1 - v * 1.1; F[n + 4] *= 1 - v; F[n + 5] *= 1 - v * 0.68; } }
function drops(id, i, lap, qn) { var a = S.DF[id] || (S.DF[id] = []), e = a[i]; if (!e) e = a[i] = [lap, S.settled && hs(i * 5.3 + 2) < qn]; else if (e[0] !== lap) { e[0] = lap; e[1] = hs(i * 5.3 + 2 + lap * 0.7) < qn; } if (e[1]) S.LV[id] = S.now; return e[1]; }
function live(id, qn) { return qn > 0.01 || S.LV[id] >= S.now - 1; }
function streaks(id, n, qn, v0, v1, sl, len, pale, dk, a0, a1) { if (!live(id, qn)) return; var i, v, u, l, y, x, j; for (i = 0; i < n; i++) { v = i % 3 ? v0 : v1; u = t * v / 90 + (i * 0.618034) % 1; l = fl(u); if (!drops(id, i, l, qn)) continue; y = fl((u - l) * 90) - 15; x = fl(hs(i * 1.9 + l * 3.7) * (W + sl * 78) - (y + 15) * sl); if (y > 62 - (i * 7) % 14) continue; for (j = 0; j < len - (i % 3 ? 0 : 3); j++) q(x - fl(j * sl), y + j, i % 3 ? pale : dk, i % 3 ? a0 : a1); } }
function fall() {
  var pale = mx(foam, [255, 255, 255], 0.4 * wd), dk = mx(P.h2, ik, 0.35), i, u, l, x, y, v, a, j, gy;
  streaks('rain', 72, r[5], 66, 56, 0.3, 9, pale, dk, 0.62, 0.45); streaks('pour', 128, r[6], 108, 88, 0.0, 14, pale, dk, 0.5, 0.3); streaks('gale', 104, r[11], 96, 80, 0.92, 9, pale, dk, 0.56, 0.42);
  if (live('hail', r[7])) for (i = 0; i < 50; i++) { u = t * (0.95 + (i % 5) * 0.06) + (i * 0.618034) % 1; l = fl(u); if (!drops('hail', i, l, r[7])) continue; u -= l; x = hs(i * 1.9 + l * 3.7) * 134; gy = 38 + hs(i * 2.3 + l) * 23; for (j = 0; j < S.HB.length; j++) if (Math.abs(x - 5 - S.HB[j][0]) < S.HB[j][1] && gy > S.HB[j][2]) gy = Math.min(gy, S.HB[j][2]); v = 0.62; if (u < v) { a = -4 + (gy + 4) * u / v; j = x - 5 * u / v; } else { if (gy > 40 && wet1(x - 5, gy)) { if (u < 0.8) { bar(x - 7, gy, 5, 1, foam, 0.7); q(x - 5, gy - 2, foam); } continue; } u = (u - v) / (1 - v); a = gy - 26 * u * (1 - u) * (0.6 + 0.6 * hs(i)); j = x - 5 + (hs(i * 3 + l) - 0.6) * 9 * u; } bar(j, a, 2, 2, pale); }
  if (live('sleet', r[8])) for (i = 0; i < 72; i++) { v = i % 2 ? 40 : 54; u = t * v / 84 + (i * 0.618034) % 1; l = fl(u); if (!drops('sleet', i, l, r[8])) continue; y = fl((u - l) * 84) - 10; x = fl(hs(i * 1.9 + l * 3.7) * 160 - (y + 10) * 0.42); if (y > 62 - (i * 7) % 14) continue; if (i % 2) { q(x, y, pale, 0.9); q(x + 1, y, pale, 0.9); q(x, y + 1, pale, 0.7); } else for (j = 0; j < 4; j++) q(x - fl(j * 0.5), y + j, pale, 0.55); }
  if (live('snow', r[9])) for (i = 0; i < 80; i++) { v = 6.5 + i % 6; u = t * v / 74 + (i * 0.7549) % 1; l = fl(u); if (!drops('snow', i, l, r[9])) continue; y = (u - l) * 74 - 4; x = hs(i * 1.9 + l * 3.7) * 134 - 2 + Math.sin(t * 0.7 + i) * 2.4 - y * 0.08; if (y > 62 - (i * 7) % 14) continue; if (i % 5 < 2) bar(x, y, 2, 2, pale); else q(x, y, pale, 0.95); }
}
/* reed fluff and a loose feather or two on the gale */
function fluff() { var a = w[2], i, u, x, y; if (a < 0.05) return; for (i = 0; i < 16; i++) { if (hs(i * 3.3) > a) continue; u = mod(S.wx * 0.03 * (0.8 + 0.5 * hs(i)) + hs(i * 7.7), 1); x = -6 + u * 142; y = 26 + hs(i * 5.1 + fl(S.wx * 0.03)) * 0 + (i * 11) % 27 + 3 * Math.sin(u * 14 + i); if (y < 20) continue; if (i % 4 === 0) { bar(x, y, 3, 1, P.sn); q(x - 1, y - 1, P.sn, 0.8); } else { q(x, y, P.p1); q(x - 1, y, P.p1, 0.6); } } }

/* ---- the plan: letter, x, foot row, act, facing (+ right, - left), walk range ---- */
var GPLAN = [[
  'G97,60w- W79,62g- F57,61g- L23,45p- B80,47s- Y40,52L+', 'G97,60w- W79,62g- F57,61Z- L17,58s- B80,47s- Y44,52b+', 'G97,60w- W79,62d- F57,61h- L27,58s- B80,47s- Y44,52H-', 'G97,60w- W79,62Z- F57,61g- L17,58u- B80,47e- Y37,53u-', 'G97,60w- W79,62n- F57,61c- L23,45s- B80,47s- Y40,52L+',
  'G97,60w- W79,62g- F57,61p- L17,58b- B80,47s- Y37,53b-', 'G96,60s- W77,61s- F57,61s- L17,58b- B80,48s- Y37,53s-', 'G96,60i- W77,62i- F58,61i- L68,57i- B86,57i- Y40,62i+', 'G97,60w- W79,62k- F57,61g- L17,58s- B80,47k- Y37,53s-', 'G97,60w- W79,62Z- F58,61m-3 L23,45n- B72,48s- Y37,53L+', 'G96,60l- W78,61l- F52,62l+ L18,58l+ B80,47l- Y37,51l+', 'G96,60h- W78,61h- F60,61h- L42,62h- B87,56h- Y69,56h-'],[
  'G97,60w- W79,62Z- F57,61g- L23,45s- B80,47s- Y40,52L+', 'G97,60w- W79,62g- F57,61Z- L17,58p- B80,47e- Y37,53s+', 'G96,60d- W79,62h- F57,61d- L27,58s- B80,47s- Y44,52H-', 'G97,60w- W79,62Z- F57,61Z- L17,58e- B80,47u- Y37,53s-', 'G97,60w- W79,62c- F57,61n- L23,45s- B80,47s- Y40,52L+',
  'G97,60w- W79,62Z- F57,61g- L17,58b- B80,47s- Y37,53s-', 'G96,60s- W77,61s- F57,61s- L17,58s- B80,48s- Y37,53b-', 'G96,60i- W77,62i- F58,61i- L68,57i- B86,57i- Y40,62i+', 'G97,60w- W79,62Z- F57,61k- L17,58s- B80,47k- Y37,53s-', 'G97,60w- W79,62Z- F58,61m-3 L23,45Z- B72,48s- Y37,53L+', 'G96,60l- W78,61l- F52,62l+ L18,58l+ B80,47l- Y37,51l+', 'G96,60h- W78,61h- F60,61h- L42,62h- B87,56h- Y69,56h-'],[
  'G97,60w- W79,62z- F57,61Z- L23,45Z- B80,47Z- Y40,52L+', 'G97,60w- W79,62Z- F57,61g- L17,58s- B80,47Z- Y37,53e+', 'G97,60w- W79,62h- F57,61h- L27,58s- B80,47s- Y44,52H-', 'G97,60w- W79,62Z- F57,61z- L17,58Z- B80,47s- Y37,53e-', 'G97,60w- W79,62n- F57,61z- L23,45Z- B80,47Z- Y40,52L+',
  'G97,60w- W79,62Z- F57,61z- L17,58s- B80,47Z- Y37,53b-', 'G96,60s- W77,61Z- F57,61s- L17,58Z- B80,48s- Y37,53s-', 'G96,60i- W77,62i- F58,61i- L68,57i- B86,57i- Y40,62i+', 'G97,60w- W79,62Z- F57,61z- L17,58Z- B80,47k- Y37,53s-', 'G97,60w- W79,62Z- F58,61z- L23,45Z- B72,48s- Y37,53L+', 'G96,60l- W78,61l- F52,62l+ L18,58l+ B80,47l- Y37,51l+', 'G96,60h- W78,61h- F60,61h- L42,62h- B87,56h- Y69,56h-']];
GPLAN = GPLAN.map(function (h) { return h.map(function (l) { var o = {}; l.split(' ').forEach(function (e) { var m = /^(\w)(\d+),(\d+)(\w)([+-])(\d*)$/.exec(e); o[m[1]] = { x: +m[2], y: +m[3], act: m[4], f: m[5] === '+' ? 1 : -1, r: +m[6] || 0, n: 'GWFLBSY'.indexOf(m[1]) }; }); return o; }); });
var SL;

function share(v) { var z = 0, o = v.map(function (q) { q = q < 0.005 ? 0 : q * q * (3 - 2 * q); z += q; return q; }); return o.map(function (q) { return q / z; }); }
function one(n) { var o = [], i; for (i = 0; i < 12; i++) o.push(i === n ? 1 : 0); return o; }
var LVL = [0, 0, 0, 0, 0, 0.9, 9, 0.2, 0.6, 0, 0, 1.6], WET = [0, 0, 0, 0, 0.2, 1, 1, 0.1, 0.8, 0, 0, 1];
var LN = [0.1, 0.12, 0.44, 0.1, 0.04, 0.2, 0.34, 0.16, 0.26, 0.2, 0.03, 0.74], GA = [0.2, 0.22, 0.44, 0.12, 0.08, 0.12, 0.08, 0.2, 0.1, 0.09, 0.0, 0.3], LM = [0, 0, 0, 0.1, 0.7, 0.6, 0.8, 0, 0.7, 0, 0, 0.8], WI = [0.12, 0.16, 0.85, 0.12, 0.03, 0.18, 0.2, 0.25, 0.25, 0.08, 0.02, 1];
var PG = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
function begin(c, o) {
  var k = wk(c, o), i, j, h, n, u, a, e; S = c.st.mlg; F = fb; dt = k.dt; GL.length = 0; MEM.clear();
  pg = PG[o.page]; if (pg === undefined) pg = o.wx === 'storm' ? 11 : o.wx === 'rain' ? 5 : o.wx === 'snow' ? 9 : o.wind >= (S && S.kd === 2 ? 16 : 20) ? 2 : o.wx === 'cloudy' ? 3 : 0;
  T3 = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0; SL = GPLAN[T3][pg];
  if (!S) {
    S = c.st.mlg = { v: one(pg), r: one(pg), hv: [0, 0, 0], kd: pg, tk: 99, t: 20, now: 1, bg: [], sun: [pg === 5 || pg === 6 || pg === 8 ? -16 : DY, SY, 44][T3] + 1e-9, th: T3, sx: [DX, SX, SX][T3] + 1e-9, moon: [56, 56, MY][T3] + 1e-9, gz: 2.4, g0: 9, gn: 0, tr: { on: 0, a: 1e-9, b: 1e-9, y: 52, q: 9, ice: 0 }, lvl: LVL[pg], sn: pg === 9 ? 1 : 0, slush: pg === 8 ? 1 : 0, ice: pg === 9 ? 1 : pg === 8 ? 0.42 : 0, pile: pg === 7 ? 0.8 : 0, wet: WET[pg], bow: 0, wr: 0, DF: {}, LV: {}, cx: 24, cs: 30, gp: 2, wx: 0, fz: 1.6, f0: 9, fn: 0, G: {}, sk: newSkein(190), sp: [], rg: [], pf: [], air: 0, tl: 0, ck: 99, HB: [], fresh: 1, settled: 1, sb: 0 };
    S.hv[T3] = 1; if (!SKY[T3][pg]) S.sk.on = 0;
  }
  S.t += dt; S.now++; t = S.t; if (S.kd !== pg) { S.wr = S.kd >= 5 && S.kd <= 8 && pg < 2 ? 1 : 0; S.tk = 0; S.settled = 0; } if (S.th !== undefined && S.th !== T3) { S.tk = Math.min(S.tk, 1.4); S.ck = 0; } if (S.tk === 0) S.ck = 0; S.th = T3; S.tk += dt; S.ck += dt; S.tl -= dt; S.kd = pg;
  for (i = 0; i < 12; i++) { S.v[i] += ((i === pg ? 1 : 0) - S.v[i]) * (1 - Math.exp(-dt * 0.21)); S.r[i] = clamp(S.r[i] + (i === pg ? (S.tk > 3 ? dt / 8 : 0) : -dt / 8), 0, 1); }
  w = share(S.v); r = S.r; for (i = 0; i < 3; i++) S.hv[i] = clamp(S.hv[i] + (i === T3 ? dt : -dt) / 10, 0, 1); a = share(S.hv); wd = a[0]; wu = a[1]; wn = a[2];
  P = {}; for (j = 0; j < PN.length; j++) { var c0 = 0, c1 = 0, c2 = 0; for (h = 0; h < 3; h++) if (a[h] > 0) for (i = 0; i < 12; i++) if (w[i] > 0) { n = a[h] * w[i]; u = PAL[h][i][j]; c0 += u[0] * n; c1 += u[1] * n; c2 += u[2] * n; } P[PN[j]] = [c0, c1, c2]; }
  ik = mx(mx(P.h2, P.wb, 0.5), [18, 14, 52], 0.62); foam = mx(mx(P.sn, [255, 255, 255], 0.5 * wd), P.wa, 0.12);
  sunV = wu * by([1, 0.95, 1, 0, 0.5, 0, 0, 1, 0, 0.45, 0.7, 0]); sunD = wd * by([1, 0.9, 0.85, 0, 0.5, 0, 0, 0.9, 0, 0, 0, 0]); lamp = Math.max(0, wn + 0.95 * wu + wd * by(LM)); moonV = wn * by([1, 0.95, 0.95, 0, 0.55, 0, 0, 0.9, 0, 0.55, 0, 0]);
  dark = wu * by([0.32, 0.28, 0.34, 0.28, 0.2, 0.26, 0.3, 0.3, 0.26, 0.2, 0.32, 0.36]) + wn * by([0.34, 0.32, 0.34, 0.38, 0.3, 0.36, 0.36, 0.26, 0.36, 0.26, 0.32, 0.4]) + wd * by([0, 0, 0, 0.06, 0.06, 0.08, 0.14, 0, 0.12, 0, 0, 0.14]);
  LEAN = by(LN); GAMP = by(GA); WIND = by(WI); S.gp += dt * (0.85 + 1.6 * WIND); S.wx += dt * (1.6 + 9 * WIND);
  u = S.tk > 5 ? 1 : 0; to('lvl', LVL[pg], 0.8 * u); to('sn', pg === 9 ? 1 : 0, 0.085 * u); to('slush', pg === 8 ? 1 : 0, 0.09 * u); to('ice', pg === 9 ? 1 : pg === 8 ? 0.42 : 0, 0.085 * u); to('pile', pg === 7 ? 1 : 0, (pg === 7 ? 0.07 : 0.1) * u); to('wet', WET[pg], 0.1 * u); S.sb = S.sn;
  S.cx += dt * (0.8 + 1.5 * w[2] + 1.4 * w[11]); S.cs += dt * 7.5; if (S.HB.length) S.HB.length = 0;
}

function zy(g) { return g.fly && g.fly.m !== 'sk' ? 70 : g.y; }
W3.add({ id: 'moonlitgeese', name: 'Moonlit Geese', how: 'A wide reed marsh seen from the height of a goose, through tall plume grass that sways in waves. Six wild geese of six kinds live on it: an old bean goose keeps watch, others graze, preen, tip up, bathe, sleep and huddle; one goes up, rounds the moon and comes down feet first in a long bright furrow, while skeins pass over. An empty boat swings at the end of a crooked jetty and a far thatched farmhouse keeps one window lit. At night an enormous low moon stands behind it all',
  ev: [{ id: 'plop', mean: 600, dur: 6, night: true, ok: function (z) { return !z.snow; }, draw: function (e) { for (var i = 0; i < 3; i++) { var g = clamp(e.p * 1.4 - i * 0.18, 0, 1); if (g > 0 && g < 1) ering(66, 50, 2 + g * 11, 1 + g * 2.4, '#e8f0ff', 0.55 * (1 - g)); } } }],
  draw: function (c, o) {
    begin(c, o); var ff = w[4], fc = mx(P.s3, P.s4, 0.4), hz = r[6] * 0.28 + r[5] * 0.08, i, L, id, ids;
    sky(); skein(); hills(); house(); farReeds(); ground(); water(); veil(20, 46, 0.62 * ff + hz, fc);
    geese(); reeds(RM, 0); path(); boat(); veil(24, 47, 0.52 * ff, fc); streak();
    ids = ['G', 'W', 'F', 'L', 'B', 'Y']; ids.sort(function (a, b) { return zy(S.G[a]) - zy(S.G[b]); });
    for (i = 0; i < 6; i++) { L = S.G[ids[i]]; drawGoose(ids[i], L); S.HB.push([L.x, 7 * L.s, L.cy - 5 * L.s]); }
    splashes(); lowFog(ff, fc); breaths(); cloudShade(); fluff(); reeds(RL, 1); reeds(RR, 2); if (ff > 0.02) veil(48, 68, 0.6 * ff, fc);
    for (i = 0; i < GL.length; i++) glo(GL[i][0], GL[i][1], GL[i][2], GL[i][3], GL[i][4]);
    fall(); S.fresh = 0;
  } });
})(Math);
