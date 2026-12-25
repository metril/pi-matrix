/* Bridge Shower: a great arched timber bridge strides across a broad river; between its piers lie a pagoda, wooded hills and a far town. Nobody is here: the river, the willow, the boats at their ropes and the rain do the acting. */
(function (Math) {
var W = 128, H = 64, N = W * H, PI = Math.PI, TAU = PI * 2, fl = Math.floor, rn = Math.round;
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function sm(p, a, b) { var t = clamp((p - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }
function hs(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mx(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
function mod(a, b) { return ((a % b) + b) % b; }
function q(x, y, c, a) { x = fl(x); y = fl(y); if (x < 0 || y < 0 || x >= W || y >= H) return; var i = (y * W + x) * 3; if (a === undefined || a >= 1) { fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; } else if (a > 0) { fb[i] += (c[0] - fb[i]) * a; fb[i + 1] += (c[1] - fb[i + 1]) * a; fb[i + 2] += (c[2] - fb[i + 2]) * a; } }
function bar(x, y, w, h, c, a) { x = rn(x); y = rn(y); for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) q(x + i, y + j, c, a); }
function ln(x0, y0, x1, y1, c, a) { x0 = rn(x0); y0 = rn(y0); x1 = rn(x1); y1 = rn(y1); var n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0)), i; for (i = 0; i <= n; i++) q(rn(lerp(x0, x1, n ? i / n : 0)), rn(lerp(y0, y1, n ? i / n : 0)), c, a); }
function dsc(cx, cy, r, c, a) { if (r < 1.2) { bar(cx, cy, 2, 2, c, a); return; } for (var y = Math.ceil(cy - r); y <= cy + r; y++) { var h = Math.sqrt(Math.max(0, r * r - (y - cy) * (y - cy))); for (var x = Math.ceil(cx - h); x <= cx + h; x++) q(x, y, c, a); } }
var GM = {};
function glo(cx, cy, r, c, a) {
  cx = rn(cx); cy = rn(cy); var g = GM[r], n = 2 * r + 1, x, y, d, i; if (a <= 0.01) return;
  if (!g) { g = GM[r] = new Float32Array(n * n); for (y = -r; y <= r; y++) for (x = -r; x <= r; x++) { d = Math.max(0, 1 - Math.sqrt(x * x + y * y) / r); g[(y + r) * n + x + r] = d * d * (1.6 - 0.6 * d); } }
  for (y = Math.max(0, cy - r); y <= Math.min(H - 1, cy + r); y++) for (x = Math.max(0, cx - r); x <= Math.min(W - 1, cx + r); x++) { d = g[(y - cy + r) * n + x - cx + r] * a; if (!d) continue; i = (y * W + x) * 3; fb[i] += c[0] * d * (1 - fb[i] / 255); fb[i + 1] += c[1] * d * (1 - fb[i + 1] / 255); fb[i + 2] += c[2] * d * (1 - fb[i + 2] / 255); }
}
function rows(st) { var o = [], i = 0, y; for (y = 0; y < H; y++) { while (i < st.length - 2 && y >= st[i + 1][0]) i++; o.push(mx(st[i][1], st[i + 1][1], clamp((y - st[i][0]) / (st[i + 1][0] - st[i][0]), 0, 1))); } return o; }
function rgb(o) { for (var z in o) o[z] = C(o[z]); return o; }

/* ---- the prints. One row per weather: clear partly windy cloudy fog rain downpour hail sleet snow lightning storm.
   sky at y 0 10 20 30 41 | water far, middle, near, glint | hill, town, walls | wood lit, face, dark | stone, grass, roof | ink, low light, snow ---- */
var PAL = [[
 '2f7cc0 6cb0dc b0dcea f0ecd8 fad8ac|a4d8dc 4c9cd0 2c6cb4 d8f4f0|6cac94 4c789c fcf4dc|ffe09c eca860 a85c54|c0bcbc 84b868 4c7098|28386c fff0b8 fcfcff',
 '2890cc 58bce0 a4e0e4 e0f4e4 fcf4d0|98e4d8 3cb8c8 208cb0 e4fff0|58b48c 3c8494 fffae4|ffe8a0 f4b05c b46450|c8c8c0 7cc464 3c7ca0|20406c fff4b0 ffffff',
 '4490c4 88c0d4 ccdccc f8e8a4 ffd284|a0d0cc 4490b4 2c6498 f4fcf0|a4a86c 5c7090 fcf0d4|ffdc8c ec9c50 a85048|c4b8ac c0b45c 54648c|2c3868 ffe890 fcfcff',
 '98a4b8 acb6c4 c4c8d0 d6d6d4 d8d2c8|b4c4cc 7c9cb0 5c809c dce4e4|8ca49c 6c7c90 ece8dc|ecd4a4 cc9c74 8c6468|b0b0b4 94a884 6c7c94|34406c f4e8c8 f8f8fc',
 'c8d2de d4dce4 e0e4e6 e8e8e4 e6e6e2|dce2e4 c0ced8 a4b8c8 f0f4f2|c8d2d6 b8c4ce e8e8e4|f0e0c0 d4b89c a08890|c4c8cc b4c4b4 98a4b4|505c7c fff0d0 f8f8fc',
 '34445f 6c84a0 a4b6bc d8d4b4 ece0ac|9cbcc0 5088a8 30608c e0f0ec|5c8c8c 446480 e0e0cc|ffd88c dc9858 8c5058|98a4ac 74a070 3c587c|1c2c54 ffe0a0 f8f8fc',
 '64787c 82958f 9caca0 b0baa8 b8c0ac|a4b8a8 709c98 50808a ecf8ec|7c9c94 5c7c80 ccd4c4|e8cc94 bc8c68 7c585c|94a09c 78987c 507078|243c4c f4e8b8 f8f8fc',
 '3464b4 68a0d8 a8d0ee e0f0f8 f8faf0|b0e0ec 509cd4 3070b8 ffffff|68a0a0 48709c ffffff|ffeab0 f0b070 a86064|c8ccd8 88b890 5078a8|243870 ffffd8 ffffff',
 '747a90 9092a0 a8a8b0 bab8b8 c4beb6|a4b0b8 788c9c 5c7084 e8ecec|8c98a0 68748c d8d8d8|dcc8a8 b0907c 785c68|a0a4b0 8c9c90 64708c|303854 f4dcb0 f0f2f4',
 '8494b4 a4b4cc c8d2e0 e4e8ee f4f0ea|a8bcd4 4c74a8 30548c f0f8ff|c4d0e0 7084a8 f0f0f4|fcd898 d89860 8c5464|b0b8cc b4c4d4 6c80a4|243464 ffe8c0 ffffff',
 '6068b0 9494cc ccb8c0 f8e09c fff4ac|f0e4b0 a0a4c8 6c7cb8 fff8d4|7c88b4 5c669c f4e4cc|ffdc9c cc9080 7c5884|a8a4c0 8ca498 6068a0|242454 fff0a0 f8f8fc',
 '4c5c74 64748a 909c9c e4cc7c fce48c|b8b890 547c90 346078 f0fcf4|5c7878 445870 d4d0b8|ecbc78 b47c58 684858|848c98 6c8868 40506c|182440 ffe48c f8f8fc'
], [
 '28486c 607c94 d8b880 fca450 ffcc64|f8b464 90747c 3c5078 ffe49c|785c6c 4c4060 e8a878|ffc060 a8605c 5c3450|886c7c 64704c 3c3c60|1c1c40 ffc858 ffe0c0',
 '205c84 58a0ac b0d0ac f8d890 fcac78|fcc090 6098a0 2c6888 ffe8b8|5c7c80 3c5870 fccca0|ffd084 bc7458 603c54|98888c 6c8c64 34587c|182c4c ffc474 ffe8d8',
 '3c2054 8c2c54 dc4c44 ff9040 ffd068|ff9c58 984058 50305c ffd488|74304c 481c40 e88058|ffa84c a04440 542440|885060 706040 482450|200c30 ffc04c ffd0b0',
 '444e64 5c6274 787880 948880 f49c5c|b49488 5c6c80 40506c e0b898|5c6470 404858 b0a49c|d8a474 88605c 4c3c50|747480 5c6c5c 404c64|1c2038 ffa85c d8d4dc',
 '94747c b89088 dcb098 f4cca4 fcdcb0|f0c8a0 c09c90 947c88 ffe8c4|bc9890 a08084 ecc4a4|f0bc8c b0807c 745464|a88c90 948c78 846c80|3c2c48 ffe4a0 f4dcd0',
 '183444 345c64 648c80 b8b880 f0cc78|b8bc88 48787c 245060 f0e4b0|3c645c 284450 b0b088|f0b060 9c6c50 4c3848|647478 4c6c50 284458|0c2030 ffc468 d8dcd8',
 '383c54 504e68 706878 947c80 b89080|988888 5c6078 404860 d8c4b8|5c586c 403c54 a08c88|c89068 7c5458 443448|6c6878 546058 3c4058|181830 ffb46c d0ccd4',
 '28306c 5058a0 a08cb4 f8c088 ffe898|fcd898 7878ac 38488c fff4d0|605c8c 403c70 f8d0a0|ffd07c b06c64 583860|908ca8 68807c 3c4478|181840 ffe07c fff0dc',
 '484858 605c68 807278 a88c80 d0a888|a89488 646878 484c60 dcccc0|686470 484858 b8a090|c89c78 7c6060 483c50|7c7880 646c64 444860|1c1c30 ffb064 d0ced4',
 '305090 6084b4 a0b0d0 e4c8c8 ffc89c|dcc0c8 5474a8 304c88 ffe4d0|90a0c8 4c5c90 f0d0c8|f8b478 a06868 543858|8c90b4 98a4c8 506098|141c4c ffc880 e4e8fc',
 '301c48 603458 a85054 f09048 ffcc64|f8a860 8c5870 4c3860 ffd890|643c5c 38203c d88c60|e88c50 844850 40203c|745468 545048 38284c|140c28 ffc05c e8c4b8',
 '1c2438 303c50 54545c c06c40 ffb858|c88850 445c70 28405c f0dcb8|443c4c 28283c b87c58|d0844c 74484c 382838|5c5c6c 445048 2c344c|0c1024 ffb458 d0ccd4'
], [
 '0c2058 1a3c7c 3060a4 5890c4 8cbcdc|7cb0dc 3464ac 1c3c84 e0ecff|2c5888 183064 6c90b8|a8b4dc 5c6cac 2c3470|6878a4 40688c 243c78|081038 fcf0c8 c8d8fc',
 '0c2c48 184a68 347890 68a8a8 a4d0bc|84bcb0 34788c 18485c e4fce8|2c6470 183c50 74a49c|a4c4b8 507c88 24405c|64888c 408068 204c60|04182c fcf4cc c8e8dc',
 '201848 342c70 504c98 7c7cbc acb0dc|9c98d4 504c9c 302c70 f4ecff|443c80 281c58 8c84b8|c0b0e0 6c5ca4 342860|7870a4 5c6090 302868|0c0628 fcf0d4 dcd4fc',
 '1c2230 2a323e 3c4650 545e64 687070|5c6c74 34485c 20304a a0b4b4|36444c 222c3c 64686c|a88460 684c50 30283c|50545c 3c4c44 2c3444|080c1c ffb860 98a4b4',
 '3c485c 505e70 667684 7c8c94 8e9ca0|8494a0 607484 485c70 b4c4c8|5c6e7c 4c5c6c 7c8890|a49c94 746c78 484860|687480 586c68 4c5a70|141c30 ffdc98 a4b4c0',
 '0e1a34 1c3450 345870 5c8088 88a498|648c94 2c5474 183858 b0d4d8|244c58 142c44 5c787c|c89058 745048 30283c|4c5c70 345450 1c3450|040c20 ffb860 a4b4c8',
 '20282e 303a3e 445052 5c6864 707a70|647470 40585c 2c4048 b4ccc4|38484a 26323a 5c6864|b08858 685048 302c38|505c60 3c5048 2c3c44|080e18 ffb45c a4b0b4',
 '182064 2c4090 506cb8 8ca8dc c0d4f4|a4c0ec 4868b8 283c90 fcfcff|3c5498 243070 94a8d4|c0c8f0 6c74b4 343878|8088b8 5478a0 2c4084|080a3c fcf8e0 e8f0ff',
 '26242e 383644 504c5a 6a6268 7e7472|686870 464854 323642 b8b8bc|44424e 2c2c3a 686468|b0845c 684e54 322a3a|58565f 484c4c 34344a|0c0a18 ffb060 a4a4b0',
 '2c3460 465484 707cac a0acd0 c4cce0|98a8d0 44548c 2c3c74 e4ecff|7c8cb8 3c4878 9ca4c8|d0a884 7c607c 382c54|7078a0 8890bc 404c80|0c1038 ffc880 ccd8f8',
 '1c1440 402868 744088 bc6c94 f0a094|c08098 5c4880 342c64 f0c8d8|44306c 281848 94688c|c48494 704870 34204c|685078 484868 302058|0a0420 ffc080 c4b4e0',
 '28384a 2c3e4e 34484f 74948a b4c8a4|7c988c 2c4c58 182e3c c4d8d0|243840 142028 5c7470|a87c54 5c4448 28222e|444c54 2c4038 202c38|04080e ffb45c 98a8b0'
]].map(function (h) { return h.map(function (l) { return l.replace(/\|/g, ' ').split(' ').map(function (c) { return C('#' + c); }); }); });
var PN = 's0 s1 s2 s3 s4 far mid near gl hill town wall wl wf wd st gr rf ink low sn'.split(' ');

/* ---- the fixed place. The bridge comes from the far left bank and passes close by us on the right ---- */
var HOR = 42, SX = 12, SY = 28, MX = 79, MY = 7, PIER = [15, 32, 56, 94], LAMP = [11, 46, 98];
function deck(x) { return x < 80 ? 18 + 21 * Math.pow((80 - x) / 80, 2) : 18 + 8 * Math.pow((x - 80) / 48, 2); }
function siz(x) { return 0.3 + 0.7 * Math.pow(clamp(x, 0, 110) / 100, 1.15); }
function foot(x) { return 44 + 14.4 * Math.pow(clamp(x, 0, 128) / 96, 1.5); }
var DK = [], SZ = [], DB = [], x9; for (x9 = 0; x9 < W; x9++) { DK.push(rn(deck(x9))); SZ.push(siz(x9)); }
/* kinds of paint */
var KN = 'dk dk2 wl wf wd ud post pc hill hil2 far town tw pag pagw gr st st2 st3 cap'.split(' '), KI = {}; KN.forEach(function (k, i) { KI[k] = i; });
var LY = { far: [], rear: [], p0: [], p1: [], p2: [], p3: [], deck: [], rail: [], land: [] }, RFL = new Uint8Array(N), TOPS = { rail: [], tie: [], pag: [], town: [] }, BE = [], TOWNW = [];
(function () {
  var seen = {}, x, y, i, j, z, e, a, b, c, d, pl = 0, bm = 0, rp = 0;
  function P(L, x, y, k, F) { x = rn(x); y = rn(y); if (x < 0 || y < 0 || x >= W || y >= H) return; var id = L + (y * W + x), m = [y * W + x, KI[k], F || 99, x, y]; if (seen[id] === undefined) { seen[id] = LY[L].length; LY[L].push(m); } else LY[L][seen[id]] = m; }
  function R(L, x, y, w, h, k, F) { x = rn(x); y = rn(y); for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) P(L, x + i, y + j, k, F); }
  function mir(x, y, F, v) { y = rn(2 * F - y); if (x >= 0 && x < W && y > HOR && y < H) RFL[y * W + x] = v; }
  /* far shore */
  for (x = 0; x < W; x++) {
    a = 41 - 14 * Math.pow(Math.max(0, 1 - Math.abs(x - 36) / 40), 1.25) - 4 * Math.max(0, 1 - Math.abs(x - 56) / 16) + 0.8 * Math.sin(x * 0.5); for (y = rn(a); y < HOR; y++) P('far', x, y, 'far');
    b = 41 - 9 * sm(x, 48, 64) + 4.4 * sm(x, 78, 102) - 3 * sm(x, 106, 124) - 1.6 * hs(fl(x / 3) * 3.7) - 0.8 * hs(x * 1.9); if (x > 50) for (y = rn(b); y < HOR; y++) { P('far', x, y, y - b > 2.4 + 3 * hs(fl(x / 4) * 1.7) ? 'hil2' : 'hill'); }
    if (x > 50) for (y = rn(b); y < HOR; y++) mir(x, 41 - (41 - y) * 0.75, 42, 1); else for (y = rn(a); y < HOR; y++) if (x > 14) mir(x, 41 - (41 - y) * 0.7, 42, 5);
    P('far', x, 41, 'gr');
  }
  [[38, 6, 39], [45, 8, 38], [54, 5, 39], [79, 5, 39], [103, 7, 39], [112, 6, 38]].forEach(function (b) { R('far', b[0], b[2], b[1], 42 - b[2] - 1, 'tw'); R('far', b[0] - 1, b[2] - 1, b[1] + 2, 1, 'town'); R('far', b[0] + 1, b[2] - 2, b[1] - 2, 1, 'town'); TOPS.town.push([b[0] + 1, b[2] - 2, b[1] - 2], [b[0] - 1, b[2] - 1, b[1] + 2]); TOWNW.push([b[0] + 1, b[2]], [b[0] + b[1] - 2, b[2]]); for (x = b[0]; x < b[0] + b[1]; x++) mir(x, 40, 42, 2); });
  for (i = 0; i < 3; i++) { z = 2 + i; R('far', 70 - z, 32 + i * 3, 2 * z + 2, 1, 'pag'); R('far', 71 - z, 33 + i * 3, 2 * z, 2, 'pagw'); R('far', 70 - z - 1, 32 + i * 3, 1, 1, 'pag'); R('far', 72 + z, 32 + i * 3, 1, 1, 'pag'); TOPS.pag.push([69 - z, 31 + i * 3, 2 * z + 4]); }
  R('far', 70, 28, 2, 4, 'pag'); R('far', 66, 40, 10, 2, 'st2'); for (y = 30; y < 41; y++) for (x = 68; x < 74; x++) mir(x, 41 - (41 - y) * 0.75, 42, 2);
  /* the piers: a front post, a darker one behind it, beams through both */
  PIER.forEach(function (p, n) {
    var s = siz(p), L = 'p' + n, F = foot(p), wF = [2, 3, 4, 6][n], wB = [1, 2, 2, 4][n], gap = [2, 3, 3, 4][n], T = DK[p] + 3, x0 = p - (wF >> 1), xb = x0 - gap - wB, FB = F - 2.6 * s, h = F - T;
    for (y = T; y < H; y++) { for (i = 0; i < wB; i++) { P(L, xb + i, y, i === 0 && wB > 2 ? 'wf' : 'wd', FB); mir(xb + i, y, FB, 4); } for (i = 0; i < wF; i++) { P(L, x0 + i, y, i === 0 ? 'post' : i > wF - 1 - (wF > 3 ? 2 : 1) ? 'wd' : 'pc', F); mir(x0 + i, y, F, 4); } }
    [[0.5, 0.62, 0.46, 0.4][n], 0.74].forEach(function (v, m) { if (m && n < 2) return; y = rn(T + h * v); e = m ? 1 : rn(3 * s); R(L, xb - e, y, x0 + wF - xb + 2 * e, 1, 'wl', 99); R(L, xb - e, y + 1, x0 + wF - xb + 2 * e, n > 1 ? 2 : 1, n > 1 ? 'wf' : 'wd', 99); if (n > 2) R(L, xb - e, y + 3, x0 + wF - xb + 2 * e, 1, 'wd', 99); TOPS.tie.push([xb - e, y - 1, x0 + wF - xb + 2 * e, n]); });
  });
  /* the span: plank ends, the great side beam, its shadow, beam heads, the dark underside */
  for (x = 0; x < W; x++) {
    var s = SZ[x], T = DK[x], n1 = s > 0.55 ? 2 : 1, n2 = Math.max(1, rn(4.6 * s)), n3 = Math.max(1, rn(1.9 * s)), n4 = rn(3 * s); pl += 1 / (1.6 + 3.4 * s); bm += 1 / (3 + 8 * s); rp += 1 / (4.3 + 11 * s);
    R('deck', x, T, 1, n1, pl >= 1 ? 'dk2' : 'dk'); if (pl >= 1) pl -= 1;
    R('deck', x, T + n1, 1, n2, 'wf'); if (s > 0.5) P('deck', x, T + n1, 'wl'); if (n1 > 1) P('deck', x, T, 'dk'); R('deck', x, T + n1 + n2, 1, n3, 'wd'); R('deck', x, T + n1 + n2 + n3, 1, n4, 'ud'); DB[x] = T + n1 + n2 + n3 + n4;
    if (bm >= 1) { bm -= 1; BE.push([x, T + n1 + n2, Math.max(1, rn(2 * s)), Math.max(1, rn(2.4 * s))]); }
    for (y = T; y < DB[x]; y++) mir(x, y, foot(x), 3);
    /* railing: two rails and capped posts */
    var h = rn(1.6 + 5.6 * s), m = rn(h * 0.5); P('rail', x, T - h, 'wf'); if (s > 0.62) P('rail', x, T - h + 1, 'wd'); if (h > 3) P('rail', x, T - m, 'wd'); TOPS.rail.push([x, T - h - 1, 1]);
    if (rp >= 1) { rp -= 1; b = s > 0.75 ? 3 : s > 0.42 ? 2 : 1; for (i = 0; i < b; i++) R('rail', x + i, T - h - 1, 1, h + 1, i === 0 && b > 1 ? 'wf' : 'wd'); if (b > 1) R('rail', x, T - h - 2, b, 1, 'cap'); }
  }
  BE.forEach(function (b) { R('deck', b[0], b[1], b[2], b[3], 'wl'); });
  /* the landing under the willow: steps of stone going down into the river */
  [[121, 47], [116, 50], [111, 53], [106, 56], [101, 59]].forEach(function (b, i) { R('land', b[0], b[1], W - b[0], 1, 'st3'); R('land', b[0], b[1] + 1, W - b[0], H - b[1], 'st'); R('land', b[0], b[1] + 1, 1, 2, 'st2'); for (x = b[0] + 4 + i * 2; x < W; x += 9) R('land', x, b[1] + 1, 1, 2, 'st2'); });
  R('land', 125, 44, 3, 3, 'gr'); R('land', 123, 46, 5, 1, 'gr');
  for (z in LY) { var A = LY[z], O = { n: new Int32Array(A.length), k: new Uint8Array(A.length), f: new Float32Array(A.length), y: new Uint8Array(A.length), x: new Uint8Array(A.length) }; for (i = 0; i < A.length; i++) { O.n[i] = A[i][0] * 3; O.k[i] = A[i][1]; O.f[i] = A[i][2]; O.x[i] = A[i][3]; O.y[i] = A[i][4]; } LY[z] = O; }
})();
var LTOP = [130, 0, 0, 0]; /* the step a falling thing meets at x */
function stepY(x) { return x >= 121 ? 47 : x >= 116 ? 50 : x >= 111 ? 53 : x >= 106 ? 56 : x >= 101 ? 59 : 99; }

/* water: one row of slow noise for each line of the print */
var NT = new Float32Array(64 * 256), ISC = [], RSP = [];
(function () { var x, y, a, b, c; for (y = 0; y < 64; y++) { ISC.push(1 / (2.2 + Math.max(0, y - 42) * 0.24)); RSP.push(0.35 + Math.max(0, y - 42) * 0.075); for (x = 0; x < 256; x++) { a = x >> 2; b = (x & 3) / 4; b = b * b * (3 - 2 * b); c = lerp(hs(a * 1.37 + y * 71.3), hs(((a + 1) & 63) * 1.37 + y * 71.3), b); NT[y * 256 + x] = c * 0.8 + 0.2 * lerp(hs(a * 1.37 + (y & ~1) * 31.3 + 500), hs(((a + 1) & 63) * 1.37 + (y & ~1) * 31.3 + 500), b); } } })();

/* the far thundercloud: a lit, b half tone, c shade, d deep, e flat base */
var TC = [['#ffffff', '#ffd6b4', '#b0a8ec'], ['#dce4f8', '#f4a0a0', '#8a80d0'], ['#b0bce4', '#c47098', '#6458ac'], ['#8494cc', '#884c88', '#463e88'], ['#5c6cb0', '#54346c', '#28245c']].map(function (z) { return z.map(function (v) { return C(v); }); }), FLP = [[18, 9], [31, 7], [16, 17], [26, 12]];
/* fair-weather clouds, flat below, stepped above */
var CU = [[
  '..................aaaaaa....................', '..............aaaaaaaaaaa...................', '.............aaaaaaaaaaaaaaa................', '...........aaaaaaaaaaaaaaaaaaaaaa...........', '......aaaaaaaaaabbaaaaaaaaaaaaaaaa..........', '....aaaaaaaaaabbbbbbaaaabbaaaaaaaaaaaaa.....', '...aaaaaabbaabbbbbbbbbabbbbbbaaaabbaaaaaaa..', '.aaaaaabbbbbbbbbbbbbbbbbbbbbbbbabbbbbbaaaaa.', 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb', '....cccccccccccccccccccccccccccccccccccc....'], [
  '.........aaaa..............', '.....aaaaaaaaaa............', '...aaaaaaaabbaaaaaaaa......', '.aaaaabbaabbbbbaabaaaaaa...', 'bbbbbbbbbbbbbbbbbbbbbbbbbb.', '...ccccccccccccccccccc.....']];

/* willow: where each withe hangs from, how long, how light */
var WIL = [];
(function () { var i, x; for (i = 0; i < 11; i++) { x = 105 + i * 2.3; WIL.push([x, 1 + 3.2 * Math.pow((x - 102) / 26, 1.6), [12, 19, 27, 23, 34, 29, 39, 31, 42, 35, 38][i], 0, i * 0.35 + 0.5]); } for (i = 0; i < 7; i++) { x = [106, 109, 113, 116, 120, 123, 126][i]; WIL.push([x, 1 + 3.2 * Math.pow((x - 102) / 26, 1.6), [17, 30, 24, 41, 33, 45, 37][i], 1, i * 0.6]); } })();

/* ---- state shared by the painters, fetched anew every frame ---- */
var s, t, dt, w, g, r, P, wd, wu, wn, sunV, moonV, ik, low, foam, snow, lv, bg, hz, GL, pg, T3, chop, KC = new Float32Array(KN.length * 3), FIRE = [255, 160, 70], MOON = [246, 240, 216], WARM = [255, 214, 128];
function one(n) { var a = new Float64Array(12); a[n] = 1; return a; }
function share(v) { var z = 1e-9, o = new Float64Array(v.length), i, q; for (i = 0; i < v.length; i++) { q = v[i]; q = q < 0.005 ? 0 : q * q * (3 - 2 * q); o[i] = q; z += q; } for (i = 0; i < v.length; i++) o[i] /= z; return o; }
function by(A) { for (var z = 1e-9, i = 0; i < 12; i++) z += A[i] * w[i]; return z; }
function go(key, to, sp) { s[key] += clamp(to - s[key], -sp * dt, sp * dt); }
var ORDER = 'clear partly windy cloudy fog rain downpour hail sleet snow lightning storm'.split(' ');
var LVL = [0, 0, 0.4, 0, 0, 1.6, 6, 0.8, 1, 0, 0, 4.2];
function init() {
  var a = T3 || pg > 3 && pg !== 7 && pg !== 9 ? 1 : 0;
  return { v: one(pg), g: one(pg), r: one(pg), hv: new Float64Array([+(T3 === 0), +(T3 === 1), +(T3 === 2)]), kd: pg, th: T3, tk: 99.5, ck: 99.5, t: 1e-9, now: 1, sun: [-20, SY, 48][T3] + 1e-9, moon: [-14, -14, MY][T3] + 1e-9, lamp: [a, a, a], twn: a + 1e-9, lvl: LVL[pg] + 1e-9, sn: pg === 9 ? 1 : 1e-9, ice: pg === 8 ? 1 : 1e-9, pile: pg === 7 ? 0.8 : 1e-9, wet: pg === 5 || pg === 6 || pg === 11 || pg === 8 ? 1 : 1e-9, bow: 1e-9, bt: 0.5, wr: 0, DF: {}, LV: {}, cx: 30.5, cs: 60.5, fl: 0.5, wt: 0.5, W: 1e-9 + [0.1, 0.16, 1, 0.1, 0.03, 0.2, 0.12, 0.25, 0.25, 0.08, 0, 1.25][pg], gx: 150.5, gw: 1.5, fz: 2.2, f0: 9.5, fn: 0, fa: 1e-9, fw: 1.5, fk: 0, wk: 1e-9, wx: 76, wc: [255, 214, 120], leaf: [], lp: 0.5, log: { x: 20.5, on: 1 }, lw: 1e-9, sail: [[58.5, 44, 1], [112.5, 45, 0]], sv: pg < 5 ? 1 : 1e-9, lan: T3 === 2 && pg === 0 ? 1 : 1e-9, slx: 0, sla: 9.5, slw: 3.5, slb: 0, sp: 0.5 };
}
function step(o) {
  var i, a, u, c0, c1, c2, h, j, dy = T3 === 0;
  s.t += dt; s.now++; t = s.t;
  if (s.kd !== pg) { s.wr = s.kd >= 5 && s.kd <= 8 && pg < 2 ? 1 : 0; s.tk = 0; s.bt = 0; } if (s.kd !== pg || s.th !== T3) s.ck = 0; s.tk += dt; s.ck += dt; s.bt += dt; s.kd = pg; s.th = T3;
  for (i = 0; i < 12; i++) { s.v[i] += ((i === pg ? 1 : 0) - s.v[i]) * (1 - Math.exp(-dt * 0.27)); s.g[i] += (s.v[i] - s.g[i]) * (1 - Math.exp(-dt * 0.4)); s.r[i] = clamp(s.r[i] + (i === pg ? (s.tk > 3 ? dt / 8 : 0) : -dt / 8), 0, 1); }
  w = share(s.v); g = share(s.g); r = s.r; for (i = 0; i < 3; i++) s.hv[i] = clamp(s.hv[i] + (i === T3 ? dt : -dt) / 10, 0, 1);
  h = share(s.hv); wd = h[0]; wu = h[1]; wn = h[2];
  P = {}; for (j = 0; j < PN.length; j++) { c0 = c1 = c2 = 1e-7; for (i = 0; i < 12; i++) if (w[i] > 0) for (u = 0; u < 3; u++) if (h[u] > 0) { a = h[u] * w[i]; o = PAL[u][i][j]; c0 += o[0] * a; c1 += o[1] * a; c2 += o[2] * a; } P[PN[j]] = [c0, c1, c2]; }
  ik = P.ink; low = P.low; foam = P.gl; snow = P.sn;
  sunV = wu * by([1, 0.95, 1, 0, 0.42, 0, 0, 1, 0, 0.45, 0.6, 0.25]); moonV = wn * by([1, 0.95, 0.95, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
  a = s.tk > 5 ? 1 : 0; go('lvl', LVL[pg], a * 0.5); go('sn', pg === 9 ? 1 : 0, a * 0.09); go('ice', pg === 8 ? 1 : 0, a * 0.09); go('pile', pg === 7 ? 1 : 0, a * 0.08); go('wet', pg === 5 || pg === 6 || pg === 11 || pg === 8 ? 1 : 0, a * 0.1); lv = s.lvl;
  a = !dy || pg > 3 && pg !== 7 && pg !== 9 ? 1 : 0; for (i = 0; i < 3; i++) s.lamp[i] += clamp(a - s.lamp[i], -0.35 * dt, (s.ck > 2 + i * 2.4 ? 0.5 : 0) * dt); go('twn', a, 0.12);
  s.fl += dt * (3 + 3 * g[2] + 2 * g[5] + 9 * g[6] + 7 * g[11] - 1.8 * g[4] - 1.9 * g[10] - 1 * g[3]); s.cx += dt * (0.8 + 3 * w[2] + 1.6 * w[11]); s.cs += dt * 8;
  go('W', [0.1, 0.16, 1, 0.1, 0.03, 0.2, 0.12, 0.25, 0.25, 0.08, 0, 1.25][pg], 0.11); s.wt += dt * (0.8 + 1.7 * s.W);
  if (s.gx < -60) { s.gw -= dt; if (s.gw < 0) { s.gx = 168; s.gw = 2.2 + hs(t) * 1.6; } } else s.gx -= 44 * dt;
  var sf = s.sfr || (s.sfr = STORMF.make({ id: 'bridgeshower', x0: 0, x1: 128, y1: 42, top: 2, base: 23, ground: 40, size: 'medium', free: [10, 58], light: -1, from: -1, levels: 5, haze: 0, tint: 0.4 })); STORMF.step(sf, w[10], t); s.fa = sf.flash;
  chop = clamp(g[2] * 0.75 + g[11] + g[6] * 0.55 + g[7] * 0.25 + g[5] * 0.12, 0, 1);
}
function gust(x) { var u = (x - s.gx) / 22; return s.W > 0.35 ? Math.exp(-u * u) * Math.min(1, (s.W - 0.35) * 2.5) : 0; }

/* ---- sky ---- */
function sky() {
  var y, x, i, u, i3, a, y0; bg = rows([[0, P.s0], [11, P.s1], [21, P.s2], [31, P.s3], [41, P.s4]]); for (y = 0; y < 44; y++) for (u = bg[y], i3 = y * W * 3, x = i3 + W * 3; i3 < x; i3 += 3) { fb[i3] = u[0]; fb[i3 + 1] = u[1]; fb[i3 + 2] = u[2]; }
  a = wn * by([1, 0.6, 0.9, 0, 0, 0, 0, 0.6, 0, 0, 0.25, 0]); if (a > 0.03) for (i = 0; i < 34; i++) { x = fl(hs(i * 3.1) * 110); y = fl(hs(i * 7.7) * 27); if ((x - MX) * (x - MX) + (y - MY) * (y - MY) > 90) q(x, y, P.sn, a * (0.35 + 0.4 * hs(i)) * (0.85 + 0.15 * Math.sin(t * 0.7 + i * 2))); }
  s.sun += clamp(([-20, SY, 48][T3] - s.sun) * 0.5, -6, 6) * dt; s.moon += clamp(([-14, -14, MY][T3] - s.moon) * 0.5, -4, 4) * dt;
  if ((sunV * (1 - sm(w[10], 0, 0.5))) > 0.02 && s.sun < 46) { a = Math.min(1, (sunV * (1 - sm(w[10], 0, 0.5))) * 1.3); glo(SX, s.sun, 40, low, 0.42 * a); dsc(SX, rn(s.sun), 7.6, mx(low, [255, 120, 50], 0.35), 0.6 * a); dsc(SX, rn(s.sun), 5.7, mx(low, [255, 250, 226], 0.6), a); }
  if ((moonV * (1 - sm(w[10], 0, 0.5))) > 0.02 && s.moon > -8) { y = rn(s.moon); glo(MX, y, 26, P.s4, 0.4 * (moonV * (1 - sm(w[10], 0, 0.5)))); dsc(MX, y, 5.4, [250, 244, 222], Math.min(1, (moonV * (1 - sm(w[10], 0, 0.5))) * 1.6)); bar(MX - 2, y - 2, 2, 1, [220, 214, 202], (moonV * (1 - sm(w[10], 0, 0.5)))); bar(MX + 1, y + 1, 2, 2, [224, 218, 206], (moonV * (1 - sm(w[10], 0, 0.5)))); }
}
function stamp(A, X, Y, K) { var j, i, c, o; X = rn(X); Y = rn(Y); for (j = 0; j < A.length; j++) { o = A[j]; for (i = 0; i < o.length; i++) { c = o.charCodeAt(i); if (c !== 46) q(X + i, Y + j, K[c - 97], 1); } } }
function clouds() {
  var a, k0, i, x, y, X, u, v, c, d, K;
  a = w[0] * 0.75; if (a > 0.02) { c = mx(mx(P.sn, P.s2, 0.25), low, 0.5 * wu); X = s.cx * 0.6; bar(mod(X, 190) - 50, 22, 40, 1, c, 0.6 * a); bar(mod(X, 190) - 42, 23, 22, 1, c, 0.4 * a); bar(mod(X + 78, 190) - 40, 13, 30, 1, c, 0.45 * a); bar(mod(X + 84, 190) - 40, 12, 12, 1, c, 0.35 * a); }
  k0 = sm(w[1], 0.02, 0.9); if (k0 > 0.01) { K = [mx(mx(P.sn, low, 0.08), mx(P.s0, P.s2, 0.6), 0.7 * wu), mx(mx(P.sn, P.s0, 0.2), mx(low, P.sn, 0.35), wu), mx(mx(P.sn, P.s0, 0.42), mx(low, [255, 130, 80], 0.45), wu)]; if (wn > 0.01) { K[0] = mx(K[0], P.sn, wn * 0.6); K[1] = mx(K[1], mx(P.s1, P.sn, 0.35), wn); K[2] = mx(K[2], mx(P.s1, P.s0, 0.3), wn); }
    X = mod(s.cx * 0.9 + 24, 190) - 50; stamp(CU[0], X - (1 - k0) * 130, 5, K); X = mod(s.cx * 0.9 + 124, 190) - 50; stamp(CU[1], X + (1 - k0) * 140, 15, K); }
  k0 = sm(w[2], 0.02, 0.85); if (k0 > 0.01) { c = mx(mx(P.sn, P.s1, 0.12), mx(P.wf, low, 0.5), wu); d = mx(c, P.s1, 0.45); for (i = 0; i < 4; i++) { X = 150 - mod(s.cx * (1.5 + i * 0.16) + i * 53, 200) + (1 - k0) * 170; y = [5, 12, 19, 25][i]; u = 26 + i * 5; for (x = 0; x < u; x++) { v = x / u; a = rn(2.6 * Math.sin(v * PI) * (1 - v) * 1.7 + hs(fl(x / 3) + i * 9)); for (var j = 0; j <= a; j++) q(X + x, y - j - rn(v * 3), j === 0 ? d : c, 0.9); } } }
  /* a quiet lid of long uneven strips */
  a = Math.max(w[3], w[9] * 0.55, w[4] * 0.2); if (a > 0.02) for (i = 0; i < 6; i++) { X = mod(i * 53 + s.cx * 0.35 * (1 + (i % 3) * 0.3), 210) - 70; u = [3, 8, 13, 18, 23, 28][i]; c = i % 2 ? P.s0 : mx(P.s2, P.sn, 0.2); bar(X, u, 60 + (i % 3) * 16, 2, c, 0.4 * a); bar(X + 14, u + 2, 36 + (i % 2) * 20, 1, c, 0.3 * a); bar(X + 20, u - 1, 24, 1, c, 0.3 * a); }
  if (w[3] > 0.02 && wu > 0.02) for (y = 29; y < 35; y++) bar(-4, y, 66 - Math.abs(y - 32) * 11, 1, mx(low, [255, 110, 60], 0.3), [0.3, 0.6, 0.9, 1, 0.8, 0.5][y - 29] * w[3] * wu);
  /* shower: the dark hand-wiped band along the top edge of the print */
  a = Math.max(w[5], w[6] * 0.6, w[8] * 0.6); if (a > 0.02) { c = mx(P.s0, ik, 0.45 * w[5]); for (x = 0; x < W; x++) { u = (8 + 2.4 * Math.sin(x * 0.041 + s.cx * 0.05) + 1.2 * Math.sin(x * 0.11 - s.cx * 0.03)) * (0.3 + 0.7 * a); for (y = 0; y < u + 6; y++) q(x, y, c, (y < u ? 0.8 : y < u + 3 ? 0.45 : 0.2) * a); } }
  /* hail: a cold hard slab over the right half of a bright sky, torn below */
  k0 = sm(w[7], 0.02, 0.9); if (k0 > 0.01) { c = mx(P.s0, P.mid, 0.3); d = mx(P.s0, P.s1, 0.45); X = s.cx * 0.8; for (x = 0; x < W; x++) { u = 3 + 13 * sm(x, 34, 118) + 1.6 * Math.sin(x * 0.07 + 1 + s.cx * 0.04) + 2 * hs(fl((x + X) / 4)) - (1 - k0) * 26; for (y = 0; y < u; y++) q(x, y, y > u - 2 - 3 * hs(fl((x + X) / 7) * 3) ? d : c); } }
  if (s.sfr.on) thunder();
  k0 = sm(w[11], 0.02, 0.95); if (k0 > 0.01) black(k0);
}
function thunder() {
  var K = [], i, m; for (i = 0; i < 5; i++) { m = TC[i]; K.push([m[0][0] * wd + m[1][0] * wu + m[2][0] * wn, m[0][1] * wd + m[1][1] * wu + m[2][1] * wn, m[0][2] * wd + m[1][2] * wu + m[2][2] * wn]); }
  STORMF.draw(s.sfr, fb, W, H, [wd, wu, wn], [P.s0, P.s2], K.reverse(), null);
}
function black(k0) { var x, y, u, v, z, a1 = mx(P.s0, P.town, 0.15 * wd), a2 = mx(P.s0, ik, 0.35 - 0.2 * wn), a3 = mx(P.s1, P.s2, 0.3), X = s.cx * 0.9; for (x = 0; x < W; x++) { u = 19 + 17 * Math.pow(x / 127, 0.8) + 2 * Math.sin(x * 0.05 + 0.5) + 3.4 * (hs(fl((x - X) / 5) * 1.7) - 0.5) + 1.4 * hs(fl((x - X) / 2)) - (1 - k0) * 46; v = u - 5 - 4 * Math.sin((x - X) * 0.05 + 0.4) - 2 * hs(fl((x - X) / 6) * 2.9); z = v - 7 - 4 * Math.sin((x - X) * 0.035 + 2) - 2 * hs(fl((x - X) / 7) * 1.3); for (y = 0; y < u && y < HOR; y++) q(x, y, y < z ? a3 : y < v ? a1 : a2); } }
var RB = [[150, 110, 210], [90, 150, 230], [110, 200, 130], [250, 236, 120], [250, 180, 80], [240, 90, 80]];
function rainbow() { var x, y, u, a = s.wr && T3 === 0 && pg < 2 && s.bt > 14 && s.bt < 95 ? 1 : 0; s.bow = clamp(s.bow + (a ? dt / 6 : -dt / 10), 0, 1); if (s.bow < 0.01) return; for (y = 2; y < HOR; y++) for (x = 18; x < 122; x++) { u = Math.sqrt((x - 70) * (x - 70) + (y - 52) * (y - 52)) - 42; if (u >= 0 && u < 7.2) q(x, y, RB[Math.min(5, fl(u / 1.2))], 0.5 * sm(s.bow, 0, 1)); } }
/* fireworks from the far town on a dull night: a spark climbs, opens, and droops like a willow */
function works() {
  var i, n, x, y, e, col, R, tt, u, a, cx, cy; s.wk = 0; var vis = sm(wn * w[3], 0.02, 0.5); if (vis < 0.01) { s.fw = 1.5; return; } s.fw += dt; if (s.fw > 6.2) { if (T3 !== 2 || pg !== 3) { s.fw = 6.2; return; } s.fw = 0; s.fk++; } tt = s.fw; cx = [72, 34, 58][s.fk % 3]; cy = [8, 12, 9][s.fk % 3]; col = [[255, 206, 110], [255, 140, 110], [170, 214, 255]][s.fk % 3]; s.wx = cx; s.wc = col;
  if (tt < 1.2) { u = tt / 1.2; y = lerp(36, cy, 1 - (1 - u) * (1 - u)); bar(cx, y, 1, 3, [255, 220, 150]); bar(cx, y + 3, 1, 3, [255, 190, 120], 0.4); return; }
  tt -= 1.2; e = vis * (1 - sm(tt, 2.8, 4.9)); s.wk = e * sm(tt, 0, 0.6); glo(cx, cy, 32, col, 0.42 * s.wk); R = 13 * (1 - Math.exp(-tt * 1.9));
  for (i = 0; i < 18; i++) for (n = 0; n < 8; n++) { u = 1 - n * 0.09 * (1 + tt * 0.25); if (u < 0.2) continue; a = i / 18 * TAU + 0.2; x = cx + Math.cos(a) * R * u * 1.15; y = cy + Math.sin(a) * R * u * 0.8 + 0.9 * tt * tt * u * u; if (n < 2) bar(x, y, 2, 1, mx(col, [255, 255, 240], 0.5), e); else q(x, y, col, e * (1 - n * 0.08)); }
}

/* ---- paint ---- */
function kc(k, c) { var i = KI[k] * 3; KC[i] = c[0]; KC[i + 1] = c[1]; KC[i + 2] = c[2]; }
function inks() {
  var h2 = P.s3, f = w[4], dr = f * 0.07 * Math.sin(t * 0.3), wet = 0.32 * s.wet, wl, wf, wdk, L = Math.max(sunV * 0.8, s.fa * 0.7), rl = sunV + s.fa > moonV ? low : snow, ra = Math.max(L, moonV * 0.55), sh = clamp(hz, 0, 0.95);
  h2 = mx(bg[36], bg[30], 0.4); wl = P.wl; wf = P.wf; wdk = P.wd;
  kc('dk', mx(mx(wl, P.s4, wet), rl, ra * 0.7)); kc('dk2', mx(wf, wdk, 0.4)); kc('wl', mx(mx(wl, wf, 0.25), rl, ra * 0.6)); kc('wf', mx(wf, mx(wdk, ik, 0.2), 0.18 * s.wet)); kc('wd', wdk); kc('ud', mx(wdk, ik, 0.42)); kc('post', mx(wl, rl, ra)); kc('pc', mx(wf, wdk, 0.12)); kc('cap', mx(wl, low, 0.25));
  var hl = mx(P.hill, mx(P.s0, P.hill, 0.5), 0.6 * s.sn), fm = mx(mx(P.hill, P.s1, 0.55), snow, 0.4 * s.sn);
  kc('hill', mx(hl, h2, sh)); kc('hil2', mx(mx(hl, P.town, 0.32), h2, sh)); kc('far', mx(fm, h2, clamp(0.3 + sh * 0.75, 0, 0.97))); kc('town', mx(P.town, h2, sh)); kc('tw', mx(P.wall, h2, sh)); f = clamp(sh - 0.22 * w[4] + dr * 4, 0, 0.93); kc('pag', mx(mx(P.town, ik, 0.3), h2, f * 0.92)); kc('pagw', mx(mx(P.wall, P.wf, 0.3), h2, f)); kc('gr', mx(P.gr, h2, sh * 0.8));
  kc('st', mx(P.st, ik, 0.08 + 0.14 * s.wet)); kc('st2', mx(P.st, ik, 0.3)); kc('st3', mx(mx(P.st, P.sn, 0.35 - 0.1 * s.wet), rl, ra * 0.5));
}
function put(L, clip) { var l = LY[L], i, k, n, m = l.n.length; for (i = 0; i < m; i++) { if (clip && l.y[i] > l.f[i] - lv * (l.f[i] - 40) / 18 + 0.5 * Math.sin(l.x[i] * 0.6 + t * 1.4)) continue; k = l.k[i] * 3; n = l.n[i]; fb[n] = KC[k]; fb[n + 1] = KC[k + 1]; fb[n + 2] = KC[k + 2]; } }
function landing() { var l = LY.land, i, k, n, m = l.n.length, yl = 61.5 - lv * 1.35 + 0.5 * Math.sin(t * 1.3) * (0.6 + chop), a = P.near; for (i = 0; i < m; i++) { if (l.y[i] > yl) { if (l.y[i] < yl + 1.1) { n = l.n[i]; k = (l.x[i] + fl(t * 3)) % 7 > 1 ? 0.75 : 0.2; fb[n] += (foam[0] - fb[n]) * k; fb[n + 1] += (foam[1] - fb[n + 1]) * k; fb[n + 2] += (foam[2] - fb[n + 2]) * k; } else if (l.y[i] < yl + 4) { k = KI.st * 3; n = l.n[i]; fb[n] += (KC[k] - fb[n]) * 0.3; fb[n + 1] += (KC[k + 1] - fb[n + 1]) * 0.3; fb[n + 2] += (KC[k + 2] - fb[n + 2]) * 0.3; } continue; } k = l.k[i] * 3; if (k === KI.gr * 3) { n = l.n[i]; fb[n] = P.gr[0]; fb[n + 1] = P.gr[1]; fb[n + 2] = P.gr[2]; continue; } n = l.n[i]; fb[n] = KC[k]; fb[n + 1] = KC[k + 1]; fb[n + 2] = KC[k + 2]; }
  if (s.sn > 0.02 || s.ice > 0.02 || s.pile > 0.02) for (i = 101; i < W; i++) { n = stepY(i); if (n > yl) continue; if (hs(i * 1.9) < s.sn * 1.3) { bar(i, n - 1, 1, 2, snow); } else if (hs(i * 1.9) < s.ice || hs(i * 2.7) < s.pile * 0.7) q(i, n, mx(snow, P.st, s.ice * 0.25)); } }
function windows() { var i, m, a = s.twn * (wd * 0.8 + wu + wn) * (1 - hz * 0.7), u; if (a < 0.03) return; for (i = 0; i < TOWNW.length; i++) { u = sm(s.twn, i / 14, i / 14 + 0.12) * a; if (u < 0.02) continue; m = TOWNW[i]; bar(m[0], m[1], 1, 2, WARM, u); } bar(70, 36, 2, 1, WARM, a); bar(70, 39, 2, 2, WARM, a); bar(70, 33, 2, 1, WARM, a * 0.8); if (wn + wu > 0.1) { glo(71, 38, 9, FIRE, 0.25 * a * (1 - wd)); glo(48, 39, 11, FIRE, 0.2 * a * (1 - wd)); } }
function farsnow() { var i, m, h2, a = s.sn; if (a < 0.05) return; h2 = mx(snow, bg[34], hz * 0.8); for (i = 0; i < TOPS.town.length; i++) { m = TOPS.town[i]; bar(m[0], m[1], m[2], 1, h2, a); } for (i = 0; i < 3; i++) { m = TOPS.pag[i]; bar(m[0], m[1] + 1, m[2], 1, h2, a); } }

/* smoke from the far town's evening fires, or on a still grey day */
function smoke() { var a = Math.max(w[3], wu * 0.8 * (w[0] + w[1]), w[9] * 0.9) * (1 - 0.8 * s.W), i, j, u, x, y, c, X = [49, 105]; if (a < 0.05) return; c = mx(P.s2, P.sn, 0.45); for (i = 0; i < 2; i++) for (j = 0; j < 13; j++) { y = 36 - j; u = j / 13; x = X[i] - u * u * 9 + Math.sin(j * 0.6 - t * 0.9 + i) * (0.4 + u * 1.3); bar(x, y, 1 + (hs(j + fl(t * 0.8)) > 0.4 - u * 0.4 ? 1 : 0), 1, c, a * 0.8 * (1 - u)); } }
/* far sails glide home behind the piers */
function sails() {
  var i, z, a, c, d, x, y, ok = pg < 5 ? 1 : 0; go('sv', ok, ok ? 0.12 : 0.12); a = s.sv; for (i = 0; i < 2; i++) { z = s.sail[i]; z[0] -= dt * (1.5 + i * 0.5) * (0.5 + s.W * 1.6 + (ok ? 0.4 : 1)); if (z[0] < -10) z[0] = 134 + i * 30; if (a < 0.02 || z[0] > 130) continue; x = rn(z[0]); y = z[1]; u = clamp(hz * 0.9 + 0.1, 0, 0.92); c = mx(mx(P.wall, low, 0.3 * wu), bg[34], u); d = mx(mx(P.town, ik, 0.3), bg[34], u); var u, h = i ? 5 : 7; bar(x, y - h, 1, h + 1, d, a); bar(x - 3 + i, y - h, 6 - i, h - 1, c, a); bar(x - 3 + i, y - h + 2 + i, 6 - i, 1, mx(c, d, 0.25), a); bar(x - 4 + i, y, 9 - i * 2, 1, d, a); bar(x - 3 + i, y + 1, 7 - i * 2, 1, P.mid, 0.5 * a); a *= Math.max(1 - wd, g[4]); if (a > 0.05) { q(x + 3 - i, y - 1, WARM, a); GL.push([x + 3 - i, y - 1, 7, FIRE, 0.4 * a]); } }
}

/* ---- the river: every line of it slides at its own pace; the bridge, the hills and the pagoda lie in it upside down and break and mend with the ripples ---- */
var RC = new Float32Array(24 * 24 * 3);
function river() {
  var y, x, i, j, k, m, v, a, c, n, f, wr = rows([[HOR, P.far], [49, P.mid], [63, P.near]]), calm = Math.max(g[4], g[10], g[3] * 0.75, g[9] * 0.4), T = [mx(foam, P.far, 0.25), P.far, null, null], M = [null, mx(P.hill, P.mid, 0.25), mx(P.wall, P.mid, 0.35), mx(P.wf, P.wd, 0.55), mx(P.wd, P.near, 0.25), mx(P.hill, P.far, 0.5)], St = [0, 0.55, 0.5, 0.3, 0.66, 0.3], rs = (1 - 0.85 * chop) * (1 - 0.45 * Math.max(r[5], r[7])) * (1 - 0.4 * g[4]) + 1e-9, hi = 0.8 + 0.13 * calm - 0.2 * chop, mid = 0.63 + 0.17 * calm - 0.06 * chop, lo = 0.26 - 0.14 * calm + 0.06 * chop, wa = 0.5 + 1.8 * chop + 0.7 * g[0] + 0.5 * g[1], row, rx, fx, of, sp, sw = chop * 0.3, st;
  for (j = 0; j < 22; j++) { y = HOR + j; T[2] = wr[y]; T[3] = mx(wr[y], ik, 0.14); for (k = 0; k < 4; k++) for (m = 0; m < 6; m++) { c = k === 0 ? mx(T[0], wr[y], 0.1) : k === 1 ? mx(P.far, wr[y], 0.45) : T[k]; if (m) c = mx(c, M[m], St[m] * rs * (k === 0 ? 0.12 : k === 1 ? 0.6 : 1) * (m === 3 || m === 4 ? 1 - j * 0.014 : 1)); n = (j * 24 + k * 6 + m) * 3; RC[n] = c[0]; RC[n + 1] = c[1]; RC[n + 2] = c[2]; } }
  for (j = 0; j < 22; j++) {
    y = HOR + j; row = y * 256; f = ISC[y]; of = 4096 - s.fl * RSP[y]; of = of - fl(of / 256) * 256; n = y * W * 3; sp = Math.sin(y * 1.25 + t * 1.7) * wa + Math.sin(y * 0.6 - t * 0.9) * wa * 0.6;
    for (x = 0; x < W; x++, n += 3) {
      fx = x * f + of; i = fx | 0; fx -= i; i &= 255; v = NT[row + i]; v += (NT[row + ((i + 1) & 255)] - v) * fx; if (sw > 0.02) v += sw * Math.sin(y * 1.15 + x * 0.075 + t * 2.1);
      k = v > hi ? 0 : v > mid ? 1 : v > lo ? 2 : 3; rx = (x + sp + (v - 0.5) * 2.4 * wa) | 0; m = rx >= 0 && rx < W ? RFL[y * W + rx] : 0; i = (j * 24 + k * 6 + m) * 3; fb[n] = RC[i]; fb[n + 1] = RC[i + 1]; fb[n + 2] = RC[i + 2];
    }
  }
  glints(wr);
}
function path(X, y0, wA, wB, c, a, ph) { var y, v, l; for (y = y0; y < H; y++) { v = (y - y0) / (63 - y0); l = wA + v * wB + 2.4 * Math.sin(y * 2.1 + t * 1.5 + ph); if (Math.sin(y * 1.7 - t * 0.9 + ph) > -0.5 - v * 0.1) bar(X + rn((0.6 + chop * 2) * Math.sin(y * 0.9 + t + ph)) - l / 2, y, l, 1, c, a * (1 - 0.3 * v)); } }
function glints(wr) {
  var i, x, y, u, v, l, a, c;
  if (sunV > 0.04) path(SX + 3, 43, 5, 13, mx(low, [255, 250, 220], 0.35), 0.95 * Math.min(1, sunV * 1.1), 0);
  if (moonV > 0.04) path(MX, 43, 5, 8, MOON, 0.8 * moonV, 1);
  if (s.fa > 0.03) path(26, 43, 16, 14, mx(low, [255, 255, 236], 0.5), 0.6 * s.fa, 2);
  if (s.wk > 0.02) path(s.wx, 43, 6, 6, s.wc, 0.42 * s.wk, 3);
  /* the river answers every lamp */
  if (wd < 0.9) for (i = 0; i < 3; i++) { x = LAMP[i]; a = s.lamp[i] * (1 - wd) * 0.6; if (a > 0.03) for (y = rn(foot(x)) + (i > 1 ? -2 : 3); y < H; y++) if (Math.sin(y * 1.8 + i - t * 1.1) > -0.2) bar(x - (i > 1 ? 1 : 0) + rn((0.7 + chop) * Math.sin(y * 0.9 + t * 1.2 + i)), y, i > 1 ? 3 : 2, 1, [255, 176, 84], a); }
  /* summer glitter */
  a = wd * (w[0] + 0.7 * w[1] + 0.5 * w[7]); if (a > 0.05) for (i = 0; i < 16; i++) { u = mod(t * 0.45 + hs(i) * 7, 1); l = fl(t * 0.45 + hs(i) * 7); x = 40 + hs(i * 3.3 + l * 1.7) * 58; y = 44 + hs(i * 5.1 + l * 2.3) * 18; v = Math.sin(u * PI) * (1.4 + (y - 42) * 0.12); if (v > 0.8) bar(x - v, y, v * 2, 1, [255, 255, 250], a); }
  /* white crests run with the gusts */
  if (chop > 0.2) for (i = 0; i < 22; i++) { u = mod(t * 0.42 + hs(i) * 9, 1); l = fl(t * 0.42 + hs(i) * 9); y = 45 + hs(i * 5.37 + l * 3.1) * 17; x = hs(i * 7.31 + l * 2.17) * 132 - u * 9; v = Math.sin(u * PI) * chop * (1.6 + (y - 42) * 0.2) * (0.75 + 0.7 * gust(x)); if (v < 0.9) continue; bar(x - v, y, v * 2, 1, foam, 0.95); if (v > 2) { bar(x - v - 1, y - 1, v * 1.1, 1, foam, 0.95); bar(x - v * 0.4, y + 1, v * 1.7, 1, P.far, 0.7); } if (v > 3.6) bar(x - v - 1, y - 2, 2, 1, foam, 0.95); }
  a = r[5]; for (i = 0; i < a * 17; i++) { u = mod(t * 0.9 + i * 0.618, 1); l = fl(t * 0.9 + i * 0.618); x = hs(i * 7.31 + l * 2.17) * 124; y = 45 + hs(i * 3.77 + l * 5.13) * 17; v = 1 + u * (1.6 + (y - 42) * 0.17); for (var j = 0; j < 14; j++) q(x + Math.cos(j * 0.449) * v, y + Math.sin(j * 0.449) * v * 0.36, foam, 0.75 * (1 - u)); }
  a = Math.max(r[6], r[11] * 0.4, r[7] * 0.45); for (i = 0; i < a * 40; i++) { u = mod(t * 1.6 + i * 0.618, 1); l = fl(t * 1.6 + i * 0.618); if (u > 0.7) continue; x = rn(hs(i * 7.31 + l * 2.17) * 126); y = rn(45 + hs(i * 3.77 + l * 5.13) * 18); v = u < 0.35 ? 1 : 2; q(x - v, y - v, foam, 0.8); q(x + v, y - v, foam, 0.8); bar(x - 1, y, 3, 1, foam, 0.6); }
  /* slush: pans of ice come down with the current and jostle at the piers */
  if (s.ice > 0.05) for (i = 0; i < 26; i++) { v = (1.6 + hs(i * 3) * 3.4) * sm(s.ice, hs(i) * 0.5, hs(i) * 0.5 + 0.4); if (v < 0.7) continue; y = 45 + hs(i * 5) * 18; v *= 0.5 + (y - 42) * 0.045; x = mod(hs(i * 7) * 150 + s.fl * RSP[fl(y)] / ISC[fl(y)] * 0.8, 150) - 10; bar(x - v, y, v * 2 + 1, 1, mx(foam, snow, 0.5)); bar(x - v + 1, y + 1, v * 2 - 1, 1, mx(P.mid, foam, 0.45)); }
  if (s.sn > 0.4) for (i = 0; i < 5; i++) { v = 4 + i * 2; bar(100 - v * 0.6 + hs(i) * 3, 58 + i, v, 1, snow, sm(s.sn, 0.4, 1)); }
}
/* the current parts at each pier: a white collar, a curl trailing down to the right */
function curls(n) {
  var p = PIER[n], z = siz(p), wF = [2, 3, 4, 6][n], y = rn(foot(p) - lv * (foot(p) - 40) / 18), F = 0.45 + 0.35 * chop + 0.25 * r[5] + 0.3 * sm(lv, 2, 6) - 0.35 * Math.max(g[4], g[10]), i, l, x, u, a = clamp(F + 0.15, 0.25, 1), L = (6 + 16 * z) * (0.6 + F), T = s.fl * 1.6;
  bar(p - (wF >> 1) - 1, y, wF + 2, 1, foam, a); if (n > 1) bar(p - (wF >> 1) - 2, y - 1, 2, 1, foam, a * 0.8);
  for (i = 0; i < L; i++) { u = i / L; x = p + (wF >> 1) + i; if ((fl(i * 1.0 - T * z) % 7 + 7) % 7 < 5) { q(x, y + 1 + rn(u * 3.4 * z + 0.5 * Math.sin(i * 0.7 - t * 2)), foam, a * (1 - u * 0.8)); } if ((fl(i - T * z) % 9 + 9) % 9 < 4) q(x, y - 1 - rn(u * 1.6 * z), foam, a * 0.7 * (1 - u)); }
  if (n > 1 && F > 0.3) { u = mod(t * 0.35 + n * 0.4, 1); x = p + wF + 2 + u * 16 * z; l = (2.6 - u) * z * 1.5; bar(x - l, y + 2, l * 2, 1, foam, a * (1 - u) * 0.8); q(x - l, y + 1, foam, a * (1 - u)); q(x + l - 1, y + 3, foam, a * (1 - u)); }
}
/* storm: short steep seas run against the current: a long back, a pointed lip, a dark front, foam trailing off */
function swells(near) {
  var a = Math.max(g[11], g[2] * 0.5), i, j, u, l, X, y, L, H1, h, c1, c2; if (a < 0.15) return; c1 = mx(P.near, ik, 0.28); c2 = mx(P.mid, P.far, 0.35);
  for (i = near ? 3 : 0; i < (near ? 6 : 3); i++) { y = [47, 50, 53, 57, 60, 62][i] + 1; u = t * (6 + i * 1.7) / 178 + hs(i * 2.7 + 1); l = fl(u); X = 150 - (u - l) * 178; L = 15 + i * 4; H1 = (2 + i * 0.75) * a * (0.75 + 0.25 * Math.sin(t * 0.9 + i * 2)); if (H1 < 0.9) continue;
    for (j = 0; j < L; j++) { u = j / L; h = j < 3 ? H1 * (0.4 + 0.3 * j) : H1 * Math.pow(1 - (j - 3) / (L - 3), 1.35); h = rn(h); if (h < 1) { if (j % 5 < 3) q(X + j, y, foam, 0.8); continue; } bar(X + j, y - h, 1, h + 1, j < 3 ? c1 : u < 0.5 ? P.near : c2); if (j > 0 && u < 0.62) q(X + j, y - h, foam); if (j > 1 && j < 6 + i && H1 > 2) q(X + j, y - h + 1, foam, 0.85); if (u > 0.35 && (j + i) % 4 < 2) q(X + j, y - rn(h * 0.4), foam, 0.7); }
    if (H1 > 2.4) { q(X - 1, y - rn(H1 * 0.75), foam); q(X - 2, y - rn(H1 * 0.75) + 1, foam, 0.8); } bar(X - 1, y, 4, 1, foam, 0.7); }
}
/* storm: seas burst on the two near piers in torn plumes */
function burst() { var a = Math.max(g[11], g[2] * 0.3) * sm(chop, 0.4, 0.75), n, i, u, h, k, p, y, x; if (a < 0.2) return; for (n = 2; n < 4; n++) { u = mod(t * 0.36 + n * 0.47, 1) / 0.55; if (u > 1) continue; p = PIER[n]; y = foot(p) - lv * (foot(p) - 40) / 18 + 1; for (i = 0; i < 9; i++) { h = (4 + 11 * hs(i * 3.7 + n)) * a * (n > 2 ? 1 : 0.65) * 4 * u * (1 - u); x = p + (i - 5) * (0.8 + 1.5 * u) * (n > 2 ? 1.3 : 0.8) + 2.4 * (hs(i * 5.1) - 0.5) - u * 3; for (k = 0; k < h; k++) bar(x + (i - 5) * 0.15 * k, y - k, k < h * 0.55 ? 3 : k < h * 0.8 ? 2 : 1, 1, k > h - 2 ? P.far : foam, 0.95); } } }

/* ---- what floats ---- */
function hull(X, Y, L, c1, c2, c3, bow, pit) { var i, h, y; for (i = 0; i < L; i++) { h = bow * Math.pow(Math.max(0, (6 - i) / 6), 1.5) + bow * 0.7 * Math.pow(Math.max(0, (i - L + 6) / 6), 1.5); y = rn(Y - h + pit * (i / L - 0.5)); bar(X + i, y - 3, 1, 1, c1); bar(X + i, y - 2, 1, i < 2 || i > L - 3 ? 2 : 3 + (h > 1 ? 1 : 0), c2); q(X + i, Y + (h > 2 ? 0 : 1), c3, 0.8); } }
function rope(x0, y0, x1, y1, sag, c) { var i, n = Math.max(2, Math.abs(x1 - x0)); for (i = 0; i <= n; i++) q(x0 + (x1 - x0) * i / n, rn(lerp(y0, y1, i / n) + sag * 4 * i / n * (1 - i / n)), c); }
function boats() {
  var wv = 0.35 + 1.1 * chop + 0.5 * g[1] * 0.3 - 0.3 * Math.max(g[4], g[10]), tug = Math.sin(t * 0.8) * 0.6 + Math.sin(t * 0.33) * 0.8, l1 = lv * (52 - 40) / 18, X, Y, i, c, d, wood = mx(P.wl, P.wf, 0.2), red = mx([222, 78, 58], mx(ik, P.wd, 0.35), wu * 0.32 + wn * 0.4 + wd * by([0, 0, 0, 0.08, 0.25, 0.1, 0.12, 0, 0.14, 0.04, 0.12, 0.22])), blu = mx([64, 100, 168], ik, wu * 0.3 + wn * 0.35 + 0.1 * wd * w[4]), mat = mx([250, 220, 150], mx(ik, P.wd, 0.4), wu * 0.36 + wn * 0.5 + wd * by([0, 0, 0, 0.1, 0.16, 0.16, 0.2, 0, 0.18, 0.04, 0.14, 0.25])), pit; if (w[4] > 0.05) { red = mx(red, P.s3, 0.25 * w[4]); mat = mx(mat, P.s3, 0.3 * w[4]); }
  /* a small blue one at the second pier */
  X = rn(18 + tug * 0.5 * (0.4 + wv)); Y = rn(49 - lv * 0.45 + Math.sin(t * 1.4 + 2) * 0.55 * wv + 0.2); hull(X, Y, 11, wood, blu, mx(P.near, ik, 0.3), 1.6, 0); rope(16, Y - 4, X, Y - 4, 0.5 - tug * 0.4, P.wd); if (s.sn > 0.3 || s.pile > 0.5) bar(X + 2, Y - 3, 7, 1, snow);
  /* the red one with the mat roof under the great arch */
  X = rn(60.6 + tug * (0.4 + wv * 0.7) + g[6] * 1.5); Y = rn(52 - l1 + Math.sin(t * 1.15) * 0.7 * wv); pit = Math.sin(t * 1.15 + 1.1) * 2.6 * Math.max(0, chop - 0.3); hull(X, Y, 20, wood, red, mx(P.near, ik, 0.4), 2.2, pit);
  for (i = 0; i < 10; i++) { d = rn(pit * ((i + 5) / 20 - 0.5)); c = i % 3 === 2 ? mx(mat, P.wd, 0.3) : mat; bar(X + 5 + i, Y - 6 + d, 1, 3, c); if (i > 0 && i < 9) bar(X + 5 + i, Y - 7 + d, 1, 1, s.sn > 0.3 || s.pile > 0.35 && hs(i) < s.pile ? snow : mx(mat, P.wl, 0.4)); if (s.sn > 0.5) q(X + 5 + i, Y - 6 + d, snow); }
  rope(58, 47 - l1 * 0.6, X, Y - 5, 1.6 - tug * 1.3, mx(P.wd, ik, 0.3)); if (s.sn > 0.4) { bar(X + 1, Y - 4, 5, 1, snow); bar(X + 15, Y - 4, 4, 1, snow); }
  i = s.lamp[2] * (1 - wd * 0.4); if (i > 0.05) { bar(X + 16, Y - 7, 1, 4, P.wd); bar(X + 15, Y - 8, 3, 3, mx(mat, WARM, i)); GL.push([X + 16, Y - 7, 11, FIRE, 0.45 * i * (1 - wd * 0.7)]); if (wd < 0.8) for (d = 1; d < 7; d++) if (Math.sin(d * 1.7 - t * 1.3) > -0.3) bar(X + 15 + rn(Math.sin(d + t)), Y + 1 + d, 3, 1, [255, 184, 96], 0.5 * i * (1 - wd)); }
  if (chop > 0.5 || g[6] > 0.4) { bar(X - 2, Y + 1, 5, 1, foam, 0.9); bar(X + 18, Y + 1, 5, 1, foam, 0.7); }
}
/* a loose timber comes down the river, passes under the arch and is gone; in a flood they race */
function timber() {
  var z = s.log, v = 3.6 + 7 * g[6] + 5 * g[11] + 1.5 * g[2] - 2 * g[4] - 2.2 * g[10], X, Y, c1, c2, i, L = 21; if (!z.on) { s.lw -= dt; if (s.lw < 0) { z.on = 1; z.x = -27; } return; } z.x += v * dt; if (z.x > 132) { z.on = 0; s.lw = 7 - 5 * g[6]; return; }
  X = rn(z.x); Y = rn(57 - lv * 0.55 + 0.6 * Math.sin(t * 1.1 + z.x * 0.05) * (0.5 + chop)); c1 = mx(P.wf, P.wl, 0.35); c2 = mx(P.wd, P.wf, 0.2); bar(X, Y - 2, L, 1, s.sn > 0.4 || s.pile > 0.6 ? snow : c1); bar(X - 1, Y - 1, L + 1, 1, c1); bar(X, Y, L, 1, c2); bar(X + L - 1, Y - 2, 2, 3, mx(P.wl, P.sn, 0.2)); q(X + L, Y - 1, c2); bar(X + 5, Y - 1, 6, 1, c2); q(X + 5, Y - 3, c2); bar(X + 2, Y - 4, 3, 1, mx(P.gr, P.wl, 0.2)); bar(X - 4, Y + 1, L + 3, 1, foam, 0.55); bar(X + L + 1, Y + 1, 3, 1, foam, 0.8);
}
/* clear nights: paper lights let go upstream drift down and through the bridge */
function lanterns(near) {
  var i, x, y, h, z, u; if (!near) go('lan', T3 === 2 && pg === 0 ? 1 : 0, 0.14); if (s.lan < 0.02) return; for (i = 0; i < 11; i++) { y = [45, 47, 46, 49, 51, 48, 53, 60, 50, 61, 56][i]; if ((y > 54) !== !!near) continue; h = y - 42; x = mod(hs(i * 2.7) * 170 + t * (1.2 + h * 0.13), 170) - 18; u = sm(s.lan, hs(i) * 0.6, hs(i) * 0.6 + 0.35); if (u < 0.02) continue; z = y > 54 ? 4 : y > 48 ? 3 : 2; Y = rn(y + 0.5 * Math.sin(t * 1.3 + i)); var Y; bar(x, Y - z, z, z, i % 3 ? [255, 206, 118] : [255, 168, 110], u); bar(x + (z > 2 ? 1 : 0), Y - z + 1, z > 3 ? 2 : 1, z - 1, [255, 240, 190], u); bar(x, Y, z, 1, P.wd, u); for (var j = 1; j < 2 + z; j++) if (Math.sin(j * 1.9 - t * 1.5 + i) > -0.5) bar(x + rn(0.7 * Math.sin(j + t * 1.4)), Y + j, z, 1, [255, 176, 90], 0.6 * u); glo(x + z / 2, Y - 1, 4 + z * 2, FIRE, 0.4 * u); } }

/* ---- the bridge ---- */
function span() {
  put('deck'); var i, x, y, a, b, c, m, u, v;
  /* light thrown up from the river plays along the beams */
  a = (wd * (w[0] + 0.75 * w[1] + 0.35 * w[2] + 0.3 * w[7]) + sunV * 0.7 + moonV * 0.35) * (1 - chop * 0.4); if (a > 0.05) { c = sunV > 0.3 ? low : moonV > 0.3 ? snow : mx(P.wl, low, 0.3); for (x = 14; x < W; x++) { m = SZ[x]; b = DB[x] - rn(4.9 * m); for (y = b; y < DB[x]; y++) { u = Math.sin(x * 0.42 / m + t * 1.5 + y * 0.9) + Math.sin(x * 0.23 / m - t * 1.1 + y * 0.5); if (u > 1.05) q(x, y, c, a * 0.5); } } for (i = 2; i < 4; i++) { x = PIER[i] - [0, 0, 2, 3][i]; m = foot(PIER[i]); for (y = rn(m) - 16; y < m - 2; y++) if (Math.sin(y * 0.8 + t * 1.9 + Math.sin(y * 0.3 - t)) > 0.55) bar(x + 1, y, i > 2 ? 4 : 2, 1, c, a * 0.45); } }
  put('rail');
  /* what lies on it */
  a = s.sn; if (a > 0.02 || s.ice > 0.02 || s.pile > 0.02) for (x = 0; x < W; x++) {
    y = DK[x]; m = SZ[x]; u = hs(x * 1.7); v = Math.abs(x - s.slx) < 9 && s.slb > 0 ? s.slb : 0;
    if (u < a * 1.3 - v * 1.2) { b = m > 0.55 ? 3 : 2; bar(x, y - 1, 1, b, snow); if (m > 0.6 && hs(x * 3.1) < 0.5) q(x, y - 1 + b, mx(snow, P.s0, 0.12)); q(x, y - rn(1.6 + 5.6 * m) - 1, snow); q(x, y - rn(1.6 + 5.6 * m), snow); }
    if (hs(x * 2.9) < s.ice * 0.8) { q(x, y, mx(snow, P.st, 0.25)); if (m > 0.55 && u < 0.6) q(x, y + 1, mx(snow, P.st, 0.35)); q(x, y - rn(1.6 + 5.6 * m), mx(snow, P.st, 0.3)); }
    if (s.ice > 0.1 && x % (m > 0.7 ? 4 : 3) === 0) bar(x, DB[x] - rn(3 * m), 1, s.ice * (1 + 6 * m * hs(x * 5)), mx(snow, P.far, 0.25));
    if (u < s.pile * 0.75) { q(x, y - 1, snow); if (hs(x * 5.3) < s.pile * 0.5) q(x, y - 2, snow); if (u < 0.2) q(x, y - rn(1.6 + 5.6 * m) - 1, snow); }
  }
  if (a > 0.3) for (i = 0; i < TOPS.tie.length; i++) { m = TOPS.tie[i]; bar(m[0], m[1] + (m[3] > 1 ? 0 : 1), m[2], m[3] > 1 ? 2 : 1, snow, sm(a, 0.3, 0.8)); }
  lamps();
}
function lamps() { var i, x, y, h, z, a, c; for (i = 0; i < 3; i++) { x = LAMP[i]; h = [7, 9, 13][i]; y = DK[x] - h; a = s.lamp[i]; bar(x, y, i > 1 ? 2 : 1, h + 1, P.wd); z = [2, 3, 4][i]; if (i) x -= 1; c = mx(mx(P.wall, P.wf, 0.2), [255, 224, 136], a); bar(x, y - z, z, z, c); if (i > 1) { bar(x, y - z, 1, z, mx(c, P.wd, 0.3)); bar(x + z - 1, y - z, 1, z, mx(c, P.wd, 0.3)); } bar(x - 1, y - z - 1, z + 2, 1, s.sn > 0.5 ? snow : P.wd); if (i > 1) bar(x + 1, y - z - 2, z - 2, 1, s.sn > 0.5 ? snow : P.wd); if (a > 0.02) GL.push([x + z / 2, y - z / 2, [8, 13, 18][i], FIRE, a * (0.5 * (wn + wu) + 0.14 * wd + 0.2 * w[4])]); if (a > 0.1 && wn + wu > 0.1) GL.push([x + z / 2, DK[LAMP[i]] + 3, [7, 12, 18][i], FIRE, 0.3 * a * (wn + wu * 0.6)]); } }
/* rain leaves the bridge: drops from every beam head in a shower, a broken curtain all along the span in a downpour */
var SPT = [24, 30, 41, 46, 52, 57, 67, 72, 79, 84, 88, 103, 108, 113, 119, 124];
function water() {
  var a = r[5] * 0.9 + r[11] * 0.7 + r[8] * 0.5, i, m, u, y, y1, x, l, z, k; if (a > 0.05) for (i = 1; i < BE.length; i++) { m = BE[i]; if (m[0] < 14) continue; for (k = 0; k < 2; k++) { u = mod(t * (0.75 + hs(i) * 0.3) + hs(i * 3) * 5 + k * 0.5, 1) * 1.15 - 0.15; y1 = Math.min(foot(m[0]) - lv * 0.6, stepY(m[0])); if (hs(i * 7 + k) > a) continue; if (u < 0) { q(m[0], m[1] + m[3], foam, 0.9); continue; } y = m[1] + m[3] + (y1 - m[1] - m[3]) * u * u * 1.2; x = m[0] - u * u * (2 + 5 * r[11]); if (y < y1) bar(x, y, 1, 1 + rn(2.4 * SZ[m[0]]), foam, 0.95); else { bar(x - 1, y1, 3, 1, foam, 0.8); q(x - 2, y1 - 1, foam, 0.6); q(x + 2, y1 - 1, foam, 0.6); } } }
  a = r[6]; if (a > 0.03) for (i = 0; i < SPT.length; i++) { x = SPT[i]; z = SZ[x]; if (hs(i * 3.1) > a * 1.2) continue; y = DK[x] + 1; y1 = rn(Math.min(foot(x) - lv * (foot(x) - 40) / 18 + 1, stepY(x))); l = z > 0.6 && i % 3 !== 1 ? 2 : 1; for (; y < y1; y++) { u = (y - DK[x]) / 26; k = mod(y * 1.0 - t * 34 + i * 5.3 + 3 * hs(i), 13 + i % 4); if (k < 2.2 + 2.6 * u) continue; bar(x - rn(u * 2.4), y, k > 9 && l > 1 ? 1 : l, 1, k > 7 ? foam : mx(foam, P.far, 0.4), 0.95); } bar(x - 4, y1, 3 + rn(4 * z), 1, foam, 0.95); u = fl(t * 6 + i * 1.7) % 3; q(x - 4 - u, y1 - 1 - (u === 1 ? 1 : 0), foam, 0.9); q(x + 1 + u, y1 - 1 - (u === 2 ? 1 : 0), foam, 0.9); }
  /* spray dances on the planks */
  a = r[6] + 0.5 * r[11]; if (a > 0.05) for (x = 8; x < W; x++) { u = hs(x * 1.3 + fl(t * 7) * 3.7); if (u < 0.45 * a) q(x, DK[x] - 1 - (u < 0.14 * a ? 1 : 0), foam, 0.85); }
}
/* a slab of snow lets go of the bridge now and then and drops into the river */
function slab() { var i, u, x, y, y1, a = s.sla; s.sla += dt; if (s.sn > 0.85 && pg === 9) { s.slw -= dt; if (s.slw < 0) { s.slw = 11; s.sla = 0; s.slx = [76, 48, 106, 84][fl(t / 11) % 4]; s.slb = 1; } } s.slb = Math.max(0, s.slb - dt * 0.13); if (a > 2.4) return; y1 = foot(s.slx) + 1; for (i = 0; i < 30; i++) { u = a - hs(i * 1.7) * 0.45; if (u < 0) continue; x = s.slx - 8 + hs(i * 3.1) * 16; y = DK[s.slx] + 1 + 32 * u * u + 3 * u; if (y < y1) bar(x, y, 1 + (i % 3), 1 + (i % 2), snow); } if (a > 0.95) { u = a - 0.95; for (i = 0; i < 12; i++) { y = y1 - (12 + hs(i * 3) * 13) * u + 22 * u * u; if (y < y1 + 1) bar(s.slx + (i - 6) * (1 + 1.8 * u), y, 1 + i % 2, 1 + i % 2, foam); } if (u < 1.4) { x = 5 + u * 9; bar(s.slx - x, y1, x * 0.7, 1, foam, 1 - u / 1.4); bar(s.slx + x * 0.3, y1 + 1, x * 0.7, 1, foam, 1 - u / 1.4); } } }

/* ---- the willow leans in over the landing; every withe bends along its whole length ---- */
function willow() {
  var i, z, x, y, a, j, L, W0 = s.W, K, c, G, gg, fog = 0.2 * w[4], rl = sunV + s.fa > moonV ? low : snow, ra = Math.max(sunV * 0.5, moonV * 0.35, s.fa * 0.45), dn = wn * 0.12, sag = s.sn * 0.0 + s.ice * 0.1, k, cs, sn2, lf;
  var b = [mx(P.gr, P.wl, 0.36), mx(P.gr, P.hill, 0.12), mx(P.gr, ik, 0.25)]; K = b.map(function (c, i) { return mx(mx(c, P.s3, fog), rl, ra * [0.6, 0.25, 0.05][i]); });
  /* the bough, then a dark fall of withes behind and a few bright ones before it */
  for (x = 104; x < W; x++) { y = rn(3.4 * Math.pow((x - 102) / 26, 1.6)); bar(x, y, 1, x > 114 ? 2 : 1, mx(P.wd, ik, 0.25)); if (s.sn > 0.4 && y > 0) q(x, y - 1, snow); }
  for (i = 0; i < WIL.length; i++) withe(WIL[i], i, K);
}
function withe(z, i, K) {
  var x = z[0], y = z[1], L = z[2], bk = z[3], gg = gust(x), G = s.W * 0.62 + gg * 0.55, j, k, a, lf, c, c0 = K[bk ? 0 : 2], c1 = K[1], st = mx(P.gr, ik, 0.45), sh = hs(i * 7.7), wx = bk ? 2 : 3, ic = mx(snow, P.st, 0.3), ss = mx(snow, P.s0, 0.5);
  for (j = 0; j < L; j++) { k = j / L; a = -(G * (0.35 + 0.65 * k)) + (0.06 + 0.2 * s.W + 0.12 * gg) * Math.sin(s.wt * 1.5 - k * 2.6 + z[4]) * (0.4 + k); a *= Math.min(1, 40 / (L + 6)) * 1.15; if (a < -1.35) a = -1.35; x += Math.sin(a); y += Math.cos(a); if (y > 62) break;
    lf = fl(j + sh * 6 + 2 * hs(fl(j / 6) + i * 3.1)) % 9; c = lf < 7 || !bk ? c0 : c1; if (s.sn > 0.05 && hs(fl(j / 5) + i * 4.7) < s.sn * (bk ? 0.86 : 0.8)) c = bk ? snow : ss; else if (s.ice > 0.05 && bk && hs(fl(j / 4) + i * 4.7) < s.ice * 0.6) c = ic;
    if (k > 0.9) { q(x, y, c); continue; } if (lf === 8 && bk) q(x, y, c1); else bar(x - (lf < 4 ? 1 : 0), y, wx, 1, c); }
}
/* leaves: one or two in still air, a flight of them in wind; they settle and sail off with the current */
function leaves() {
  var A = s.leaf, i, p, c, want = pg === 2 ? 0.16 : pg === 11 ? 0.3 : pg < 2 ? 1.5 : pg === 3 ? 2.6 : 99; s.lp -= dt; if (s.lp < 0) { s.lp = want * (0.6 + 0.8 * hs(t)); if (want < 50 && A.length < 44) A.push({ x: 104 + hs(t * 3) * 26, y: 4 + hs(t * 7) * 34, v: -2.5, u: 3.5, a: hs(t * 9) * 6, on: 0, l: 45 + hs(t * 11) * 17.5, k: fl(hs(t * 5) * 3) }); }
  c = [mx(P.gr, P.wl, 0.6), mx(P.gr, P.wl, 0.25), mx(P.wl, [250, 226, 90], 0.4)]; for (i = A.length - 1; i >= 0; i--) { p = A[i]; p.a += dt * (2 + 2 * s.W); if (!p.on) { p.v += (-(3 + 52 * s.W * (0.7 + 0.5 * gust(p.x))) - p.v) * dt * 1.4; p.u += (5.5 + 7 * Math.sin(p.a * 1.3) * (0.5 + s.W) - 1.5 * Math.min(1, s.W) - p.u) * dt * 2; p.x += (p.v + 5 * Math.sin(p.a)) * dt; p.y += p.u * dt; if (p.y > p.l) p.on = 1; if (p.y < 0) p.u = 3; } else p.x += dt * (2 + (p.y - 42) * 0.16) * (0.6 + g[6] * 2 + g[11]); if (p.x < -4 || p.x > 131) { A.splice(i, 1); continue; } if (p.on) { bar(p.x, p.y, 2, 1, c[p.k]); continue; } if (fl(p.a * 1.6) % 2) bar(p.x, p.y, 3, 1, c[p.k]); else { bar(p.x, p.y, 1, 2, c[p.k]); q(p.x + 1, p.y, c[p.k]); } }
}

/* ---- fog, cloud shadow, and what falls ---- */
var FM = [];
(function () { for (var x = 0; x < W; x++) FM.push(lerp(0.8, 0.06, sm(x, 4, 96))); })();
function veil() {
  var a = w[4], x, y, i, v, c, X, n, m, L; if (a < 0.02) return; c = mx(P.s3, P.s2, 0.25); m = 0.09 * Math.sin(t * 0.22);
  for (x = 0; x < W; x++) { v = a * clamp(FM[x] + m * (1 - Math.abs(x - 50) / 60), 0.03, 0.9); for (y = 4, n = (4 * W + x) * 3; y < H; y++, n += W * 3) { var u = y > 50 ? v * (1 - (y - 50) * 0.035) : y < 28 ? v * (y - 4) / 24 : v; fb[n] += (c[0] - fb[n]) * u; fb[n + 1] += (c[1] - fb[n + 1]) * u; fb[n + 2] += (c[2] - fb[n + 2]) * u; } }
  for (i = 0; i < 5; i++) { L = 96; X = mod(hs(i * 3) * 230 + t * (2.2 + i * 0.7), 236) - 100; y = [27, 36, 42, 47, 54][i]; for (var j = 0; j < 5; j++) for (x = Math.max(0, fl(X + j % 3 * 7)); x < Math.min(W, X + L - (j * 5) % 11); x++) q(x, y + j, mx(c, P.sn, 0.25), Math.sin((x - X) / L * PI) * [0.3, 0.7, 0.85, 0.6, 0.3][j] * a * 0.62); }
}
var SHT = new Float32Array(260);
function shadow() { var a = w[1] * (0.36 * wd + 0.28 * wn + 0.26 * wu), x, y, v, n; if (a < 0.02) return; for (x = 0; x < 260; x++) SHT[x] = a * sm(Math.sin((x - s.cs) * TAU / 118), -0.12, 0.2); for (y = 2; y < H; y++) for (x = y < 17 ? 104 : 0, n = (y * W + x) * 3; x < W; x++, n += 3) { v = SHT[x + (y * 0.7 | 0)]; if (v < 0.01 || x < 104 && y < DK[x]) continue; fb[n] *= 1 - v * 1.05; fb[n + 1] *= 1 - v * 0.95; fb[n + 2] *= 1 - v * 0.7; } }
function drops(id, i, lap, qn) { var a = s.DF[id] || (s.DF[id] = []), e = a[i]; if (!e) e = a[i] = [lap, s.tk > 50 && hs(i * 5.3 + 2) < qn]; else if (e[0] !== lap) { e[0] = lap; e[1] = hs(i * 5.3 + 2 + lap * 0.7) < qn; } if (e[1]) s.LV[id] = s.now; return e[1]; }
function live(id, qn) { return qn > 0.01 || s.LV[id] >= s.now - 1; }
/* lines cut into the block: n of them, speed, length, slant to the left, colour, strength, lowest point */
function lines(id, qn, n, sp, len, sl, c, a, y1, sd) { if (!live(id, qn)) return; var i, j, u, l, x, y, m; for (i = 0; i < n; i++) { u = t * sp * (1 + (i % 3) * 0.06) / 92 + (i * 0.618034) % 1; l = fl(u); if (!drops(id, i, l, qn)) continue; y = fl((u - l) * 92) - len; x = hs(i * 1.9 + l * 3.7 + sd) * (W + 70 * sl) - 2 - y * sl; m = y1 - (i * 7) % 13; for (j = 0; j < len && y + j < m; j++) q(fl(x - j * sl), y + j, c, a); } }
function surf(x, n) { var k = clamp(fl(x), 0, 127); return n < 0.4 ? DK[k] - 1 : n < 0.5 && x > 73 && x < 86 ? 46 - lv * 0.6 : Math.min(stepY(k), 45 + n * 18 - lv * 0.6); }
function falling() {
  var pale = mx(P.gl, [255, 255, 255], 0.4 * wd), i, j, u, l, x, y, v, a;
  if (live('hail', r[7])) for (i = 0; i < 60; i++) { u = t * (0.95 + (i % 5) * 0.06) + (i * 0.618034) % 1; l = fl(u); if (!drops('hail', i, l, r[7])) continue; u -= l; a = hs(i * 2.3 + l); x = hs(i * 1.9 + l * 3.7) * 132; y = surf(x, a); v = 0.6; if (u < v) { j = x + 6 * (1 - u / v); a = -4 + (y + 4) * u / v; } else { u = (u - v) / (1 - v); if (a >= 0.5 && y > 43 && stepY(clamp(fl(x), 0, 127)) > y) { if (u < 0.6) { bar(x - 1 - u * 3, y, 3 + u * 6, 1, foam, 0.9 - u); bar(x, y - 4 * u, 1, 2, foam); } continue; } j = x - (hs(i * 3 + l) - 0.25) * 12 * u; a = y - (5 + 6 * hs(i)) * 4 * u * (1 - u); } bar(j, a, 2, 2, pale); }
  if (live('sleet', r[8])) for (i = 0; i < 78; i++) { v = i % 2 ? 40 : 54; u = t * v / 84 + (i * 0.618034) % 1; l = fl(u); if (!drops('sleet', i, l, r[8])) continue; y = fl((u - l) * 84) - 10; x = fl(hs(i * 1.9 + l * 3.7) * 160 - (y + 10) * 0.4); if (y > 62 - (i * 7) % 11) continue; if (i % 2) { bar(x, y, 2, 1, pale, 0.9); q(x, y + 1, pale, 0.7); } else for (j = 0; j < 4; j++) q(x - fl(j * 0.5), y + j, pale, 0.55); }
  if (live('snow', r[9])) for (i = 0; i < 84; i++) { v = 7 + i % 6; u = t * v / 74 + (i * 0.7549) % 1; l = fl(u); if (!drops('snow', i, l, r[9])) continue; y = (u - l) * 74 - 4; x = hs(i * 1.9 + l * 3.7) * 138 - 2 + Math.sin(t * 0.7 + i) * 2.4 - y * 0.08; if (y > 63 - (i * 7) % 12) continue; if (i % 5 < 2) bar(x, y, 2, 2, pale); else q(x, y, pale, 0.95); }
}
function rains(far) {
  var pale = mx(P.gl, [255, 255, 255], 0.4 * wd), dk = mx(ik, P.near, 0.3), fr = mx(P.s0, P.near, 0.4);
  if (far) { lines('r0', r[5], 46, 52, 7, 0.3, fr, 0.5, 46, 1); lines('d0', r[6], 60, 80, 9, 0.02, fr, 0.4, 48, 4); lines('g0', r[11], 44, 74, 7, 0.95, fr, 0.45, 48, 7); return; }
  lines('r1', r[5], 58, 66, 11, 0.32, dk, 0.62, 62, 2); lines('r2', r[5], 50, 84, 15, 0.34, pale, 0.72, 64, 3);
  lines('d1', r[6], 46, 94, 11, 0.03, dk, 0.34, 62, 5); lines('d2', r[6], 62, 112, 15, 0.03, pale, 0.55, 64, 6);
  lines('g1', r[11], 44, 84, 9, 1, dk, 0.5, 62, 8); lines('g2', r[11], 48, 104, 12, 1, pale, 0.62, 64, 9);
}

W3.add({ id: 'bridgeshower', name: 'Bridge Shower', how: 'A great arched timber bridge over a broad river, a pagoda between its piers; slanting cut lines of rain, water off the planks, boats tugging at their ropes, lamps along the rail at dusk',
  ev: [{ id: 'swallows', mean: 900, dur: 11, ok: function (z) { return z.day && !z.storm && !z.rain; }, draw: function (e) { for (var i = 0; i < 3; i++) ebird(Math.round(-6 + e.p * 142 - i * 7), Math.round(26 - e.p * 8 + Math.sin(e.p * 9) * 2 - (i % 2) * 4), Math.floor(e.tt * 2 + i * 0.6) % 2, '#38508c', 1); } }],
  draw: function (c, o) {
    var k = wk(c, o), i, wi = o.wind || 0; T3 = o.tod === 'dusk' ? 1 : o.tod === 'night' ? 2 : 0; pg = ORDER.indexOf(o.page); s = c.st.brs; if (pg < 0) pg = o.wx === 'rain' ? 5 : o.wx === 'snow' ? 9 : o.wx === 'storm' ? 11 : wi >= (s && s.kd === 2 ? 16 : 20) ? 2 : o.wx === 'cloudy' ? 3 : 0;
    dt = Math.min(0.1, c.dt || 0); s = c.st.brs || (c.st.brs = init()); step(o); GL = [];
    hz = Math.min(0.94, by([0.12, 0.06, 0.04, 0.16, 0.84, 0.42, 0.68, 0.08, 0.42, 0.16, 0.12, 0.3]));
    sky(); clouds(); rainbow(); works(); inks(); put('far'); farsnow(); windows(); smoke(); river(); sails(); rains(1);
    put('p0', 1); curls(0); put('p1', 1); curls(1); if (s.lan > 0.02 || T3 === 2) lanterns(0); put('p2', 1); swells(0); boats(); curls(2); timber(); put('p3', 1); curls(3); burst(); swells(1); span(); water(); landing(); slab(); lanterns(1); 
    for (i = 0; i < GL.length; i++) glo(GL[i][0], GL[i][1], GL[i][2], GL[i][3], GL[i][4]);
    willow(); leaves(); veil(); shadow(); rains(0); falling();
  } });
})(Math);
