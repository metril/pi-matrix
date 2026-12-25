/* Great Swell: one bay and one wave that rears, crests, falls and drains away beside a sea rock with a wind-laid pine and a stone lantern. Nobody is there. */
(function (Math) {
var W = 128, H = 64, N = W * H, PI = Math.PI, TAU = PI * 2, fl = Math.floor, rn = Math.round;
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function sm(p, a, b) { var t = clamp((p - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }
function hs(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mx(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
/* ---- drawing straight into the frame; colours are rgb arrays ---- */
function q(x, y, c, a) { x = fl(x); y = fl(y); if (x < 0 || y < 0 || x >= W || y >= H) return; var i = (y * W + x) * 3; if (a === undefined || a >= 1) { fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; } else if (a > 0) { fb[i] += (c[0] - fb[i]) * a; fb[i + 1] += (c[1] - fb[i + 1]) * a; fb[i + 2] += (c[2] - fb[i + 2]) * a; } }
function bar(x, y, w, h, c, a) { x = rn(x); y = rn(y); for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) q(x + i, y + j, c, a); }
function ln(x0, y0, x1, y1, c, a) { x0 = rn(x0); y0 = rn(y0); x1 = rn(x1); y1 = rn(y1); var n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0)), i; for (i = 0; i <= n; i++) q(rn(lerp(x0, x1, n ? i / n : 0)), rn(lerp(y0, y1, n ? i / n : 0)), c, a); }
function dsc(cx, cy, r, c, a) { if (r < 1.5) { bar(cx, cy, 2, 2, c, a); return; } for (var y = Math.ceil(cy - r); y <= cy + r; y++) { var h = Math.sqrt(Math.max(0, r * r - (y - cy) * (y - cy))); for (var x = Math.ceil(cx - h); x <= cx + h; x++) q(x, y, c, a); } }
function art(f, x, y, m, a) { x = rn(x); y = rn(y); for (var j = 0; j < f.length; j++) for (var i = 0; i < f[j].length; i++) { var c = m[f[j].charAt(i)]; if (c) q(x + i, y + j, c, a); } }
var GM = {};
function glo(cx, cy, r, c, a) {
  cx = rn(cx); cy = rn(cy); var g = GM[r], n = 2 * r + 1, x, y, d, i; if (a <= 0.01) return;
  if (!g) { g = GM[r] = new Float32Array(n * n); for (y = -r; y <= r; y++) for (x = -r; x <= r; x++) { d = Math.max(0, 1 - Math.sqrt(x * x + y * y) / r); g[(y + r) * n + x + r] = d * d * (1.6 - 0.6 * d); } }
  for (y = Math.max(0, cy - r); y <= Math.min(H - 1, cy + r); y++) for (x = Math.max(0, cx - r); x <= Math.min(W - 1, cx + r); x++) { d = g[(y - cy + r) * n + x - cx + r] * a; if (!d) continue; i = (y * W + x) * 3; fb[i] = Math.min(255, fb[i] + c[0] * d); fb[i + 1] = Math.min(255, fb[i + 1] + c[1] * d); fb[i + 2] = Math.min(255, fb[i + 2] + c[2] * d); }
}
/* ---- region map ---- */
function fp(R, p, id, only) {
  var y, i, j, n = p.length, xs, a, b, x, y0 = 1e9, y1 = -1e9;
  for (i = 0; i < n; i++) { y0 = Math.min(y0, p[i][1]); y1 = Math.max(y1, p[i][1]); }
  for (y = Math.max(0, fl(y0)); y < Math.min(H, Math.ceil(y1)); y++) {
    xs = []; for (i = 0, j = n - 1; i < n; j = i++) { a = p[i]; b = p[j]; if ((a[1] > y + 0.5) !== (b[1] > y + 0.5)) xs.push(a[0] + (y + 0.5 - a[1]) * (b[0] - a[0]) / (b[1] - a[1])); }
    if (xs.length > 2) xs.sort(function (m, q) { return m - q; }); else if (xs[0] > xs[1]) xs.reverse();
    for (i = 0; i + 1 < xs.length; i += 2) for (x = Math.max(0, rn(xs[i])), b = Math.min(W, rn(xs[i + 1])); x < b; x++) if (only === undefined || R[y * W + x] === only) R[y * W + x] = id;
  }
}
function rd(R, cx, cy, r, id, only, ry) {
  ry = ry || r; var x, y, dy, h, x1, y1 = Math.min(H - 1, Math.ceil(cy + ry)), p;
  for (y = Math.max(0, fl(cy - ry)); y <= y1; y++) { dy = (y + 0.5 - cy) / ry; dy = 1 - dy * dy; if (dy < 0) continue; h = r * Math.sqrt(dy); x = Math.max(0, Math.ceil(cx - h - 0.5)); x1 = Math.min(W - 1, fl(cx + h - 0.5)); for (p = y * W + x; x <= x1; x++, p++) if (only === undefined || R[p] === only) R[p] = id; }
}
function stk(R, p, w0, w1, id) {
  var i, j, n, m = p.length - 1; for (i = 0; i < m; i++) { n = Math.max(1, Math.ceil(Math.max(Math.abs(p[i + 1][0] - p[i][0]), Math.abs(p[i + 1][1] - p[i][1])))); for (j = 0; j <= n; j++) { var f = j / n, w = lerp(w0, w1, (i + f) / m) / 2; rd(R, lerp(p[i][0], p[i + 1][0], f), lerp(p[i][1], p[i + 1][1], f), Math.max(0.6, w), id); } }
}
function crv(p, n) {
  var o = [], i, j, m, L = p.length; for (i = 0; i < L - 1; i++) { var a = p[Math.max(0, i - 1)], b = p[i], c = p[i + 1], d = p[Math.min(L - 1, i + 2)]; for (j = 0; j < n; j++) { var t = j / n, t2 = t * t, t3 = t2 * t, r = [0, 0]; for (m = 0; m < 2; m++) r[m] = 0.5 * (2 * b[m] + (c[m] - a[m]) * t + (2 * a[m] - 5 * b[m] + 4 * c[m] - d[m]) * t2 + (3 * b[m] - a[m] - 3 * c[m] + d[m]) * t3); o.push(r); } }
  o.push(p[L - 1]); return o;
}
function rows(st) { var o = [], i = 0, y; for (y = 0; y < H; y++) { while (i < st.length - 2 && y >= st[i + 1][0]) i++; o.push(mx(st[i][1], st[i + 1][1], clamp((y - st[i][0]) / (st[i + 1][0] - st[i][0]), 0, 1))); } return o; }

/* ---- the prints. One row per weather, in the order clear partly windy cloudy fog rain downpour hail sleet snow lightning storm.
   sky at y 0 12 26 38 48 | far sea, near water top and foot | wave dark mid light | foam and its shade | Fuji and its snow | ink, the low light ---- */
var PAL = [[
 'e8c88c f2d8a4 f8e8c8 d8dcd0 b0c8d0|80b4c8 3c78b8 3a6cac|2c62ae 5592d0 94c8e0|fcf8ec c8e0e6|5f80b0 fcf8ec|2a4886 ffe8a0',
 '3a8cd8 6cb4e8 a8dcf0 d8f0ec f8f0d0|58c4cc 2898b8 2080a8|1c84a8 3cb4bc 98ecd8|ffffff c0f0ec|5088b8 ffffff|1c4c88 fff0b0',
 '48a8c8 88ccd0 c8e8c8 f0f0b0 f8e090|60b0b8 2c84a4 287498|24689c 4c9cbc a4e0d8|ffffff d0ece8|5c88a8 ffffff|1c4478 ffe890',
 '98a8b4 acb8c0 c4ccc8 d4d4cc c8ccc8|90aab4 6488a0 587c98|4c7090 7498ac a8c4c8|f0f0e8 c4d2d4|64809c f0f0ea|2c486c f0e8d0',
 'ccd4cc d8dcd0 e4e2d2 ece6d4 e8e4d4|d0d8d0 b8c8c4 a8bcbc|a4b8bc b8c8c8 d0dcd8|f4f2e6 dce4de|b4c2c4 e8e8dc|48606c fff0d0',
 '4c6c88 5c8098 7c9ca8 9cb8b8 b0c8c0|7ca4a8 44809c 3c7494|2e6488 4c8ca4 88bcc0|e4f0e8 a4c8cc|4c7090 d0dce0|1c3c60 ffd890',
 '78888f 8c9ca0 a4b0ae b4beb8 b8c4bc|98aca8 7498a0 688c98|54808c 78a0a4 a4c4c0|f0f8f0 c4d8d4|8498a0 b8c4c4|2c4c60 f0e8c0',
 '4478b8 78a8d8 b0d4ec dceef0 ecf4ec|90c0d4 4c8cbc 4480b0|3470b0 64a4d4 a8dcec|ffffff d4ecf4|6c94c4 ffffff|244884 ffffe0',
 '80848c 949698 aaa8a4 bcb4aa c0b8ac|98a09c 78888c 6c7c84|5c7080 80929a acb8b4|e4e8e4 bcc6c4|7c8898 d8dcdc|383f54 f0d8b0',
 '8498bc a0b0cc bcc8dc d4dce8 e0e6ee|98b0cc 4c70a0 446898|345c98 5c88bc a8c4e0|ffffff d8e4f2|a8b8d4 ffffff|2c4474 ffe8c8',
 '6470d0 8c94e0 bcb8ec ecd4e0 ffe8cc|b4b0dc 747cc4 646cb4|5458ac 7c84cc c4c8f4|fcf4f8 d0ccec|7c78b8 f8ecf4|34347c ffe8c8',
 '5c6888 6c7894 8490a0 d8c488 f0d890|7c9098 40688c 385c80|345880 5888a4 98c0c4|eef4ec b0ccd0|54688c d8dce0|1c2c50 ffe090'
], [
 '1c4464 447480 a8a888 f4b858 ffdc80|f0b060 8c7468 40506c|1c3c64 38647c d0a060|ffe8b8 c89c78|5c5468 f0b890|142440 ffe078',
 '2c6c8c 64a0a0 b8c8a0 f8c080 f89468|f0a880 5c8c94 2c6078|1c5870 3c8c8c f0c090|fff0d0 a0b8a8|4c6480 ffc8a8|10304c ffb868',
 '581c3c a03440 e06038 ff9c38 ffd060|f89048 904048 582c48|4c2448 8c3c50 f08c50|ffe4b0 d08468|6c2c4c ffb080|280f2c ffd868',
 '36424f 48586a 60727c 84908c e89860|b49470 526874 384c5c|2a4252 4c6c7a 9caca0|dcd8c4 949c98|445464 a8a49c|1c283c ffa050',
 '98786c b89078 dcac80 f4c888 f8d094|e0b080 b08c74 947868|8c7870 a88c7c d0ac88|fce0b0 c8a488|a8847c dcb490|3c3038 ffe8a8',
 '18383c 285450 4c7c6c 84a888 acc498|74a088 3c7068 285454|1c484c 3c746c 80b094|c0dcc0 78a494|2c5050 7c9c90|0c2028 ffb860',
 '44485c 545a6c 686c7c 7c7c84 8c8480|787880 545c70 444c60|3c4860 5c6478 8c909c|c8c8cc 8c909c|505468 80808c|1c2034 ffb868',
 '2c2c64 40407c 746890 ecb050 fff078|e8c068 605c84 40406c|2c3468 505490 e0c080|fff4c8 a898a4|504c7c f8d898|181840 fff088',
 '54545c 686468 807874 a08c7c b89880|98887c 605c64 4c4c58|44485c 646470 98908c|d0ccc0 98948f|5c5c68 a8a09c|24202c ffa858',
 '1c3c8c 3460a8 6c8cc4 b8a8c8 f8b8a0|b0a0c0 3c5ca0 2c4888|244488 4470b0 a0b0dc|e8ecff a0b4e0|8098d0 fcdcd8|12204c ffc890',
 '3c1c58 6c2c6c a84478 e06c74 ffa878|e08880 784478 503468|3c2458 683c74 c07488|f0b8b0 a06c88|543064 c08090|1c0c34 ffa878',
 '20283c 2c344c 3c4458 c86840 ffa050|b07850 3c5468 2c4058|24384c 40606c 94988c|d8dcd0 7c9098|343c54 a49c98|0c1424 ffb060'
], [
 '081c54 123070 244c94 4070b4 6898cc|5080bc 20488c 183a78|143474 2c5ca4 84b0e4|d8e8ff 88acdc|2c4c90 b8d0f8|06123c f8f0d0',
 '0c2c40 184854 307074 549894 80b8a8|64a098 285c68 1c4c5c|144454 2c7074 84c4b4|d4f4e4 80b4ac|285c6c b0d8d0|06202c f8f4d8',
 '1c1050 30206c 50388c 7458a8 9c80c0|8068b0 443884 342c70|2c246c 50449c a898e0|e4dcff 9c90cc|44347c c4b8ec|0e0830 fcf0d8',
 '141c28 1e2c3a 2e4452 466470 5c7e88|467078 1c4c58 143c48|0a3444 128090 40dcd8|a0fff0 40b8bc|243844 6c8488|040f18 80fff0',
 '34444c 445860 587074 6c8484 7c9088|6c8480 4c686c 3c585e|3c585e 547074 7c9490|acc0b4 748c88|4c646c 88988f|101c24 ffd890',
 '0c1c30 142c44 20445c 345f74 487c88|3c6c7c 1c4860 143c54|10344c 286078 6ca0ac|a8ccd0 5c8c9c|1c3c58 6c8ca0|040e1c ffb060',
 '24282c 30363a 40484a 505a58 5c6862|505f5c 384a4c 2c3c40|24383e 40585c 78908c|b8c8c0 708480|343e44 68726e|0c1216 ffb458',
 '14185c 242c80 4450a4 7888cc a8bce8|8090d0 3848a0 2c3888|202c7c 4458b4 a0b8f0|ecf2ff a0b0e8|404c98 d0d8fc|0a0c3c f8f4e0',
 '201f28 2e2c36 423f48 565258 686264|5c585c 403f4a 32323e|2c2e3c 4a4a58 84848c|bcb8b8 7c7a80|383844 78767a|100e16 ffa050',
 '282c58 3c4474 5c6898 8490b8 a8b0d0|8490bc 3c4c88 2c3c74|24346c 445898 94a8dc|f0f4ff a8b4e0|7c88b8 e0e6ff|0e1234 ffc880',
 '241440 40205c 6c3480 a4549c d87ca8|a068a4 543878 3c2860|2c1c50 604088 b888cc|d8b8e8 886ca0|402460 a47cb0|0a0418 ffb070',
 '0c141c 14202c 1e303c 5c8084 98b8b0|50747c 204454 183644|12303e 2c5868 7ca4a8|c8dcd8 5c848c|1c2c3c 708488|040a10 ffb858'
]].map(function (h) { return h.map(function (l) { return l.replace(/\|/g, ' ').split(' ').map(function (c) { return C('#' + c); }); }); });
var PN = 's0 s1 s2 s3 s4 far near foot dk md lt foam fsh fuji snow ink low'.split(' ');
/* gear: size of the wave, how it is shaped (print claw, roller, giant), claws, foam, seconds a cycle, spindrift, calm, ragged ridges behind */
var SEA = [
 { a: 1, r: 0, g: 0, k: 1, f: 1, t: 13.5, s: 0.05, m: 0, b: 0.12 }, { a: 0.9, r: 0, g: 0, k: 0.6, f: 0.9, t: 13.5, s: 0, m: 0, b: 0.2 }, { a: 0.8, r: 0, g: 0, k: 0.6, f: 1, t: 10, s: 1, m: 0, b: 0.8 },
 { a: 0.95, r: 1, g: 0, k: 0, f: 0.85, t: 15, s: 0, m: 0.12, b: 0.25 }, { a: 1.2, r: 1, g: 0, k: 0, f: 1.1, t: 15, s: 0, m: 0.5, b: 0 }, { a: 0.78, r: 0.7, g: 0, k: 0.1, f: 0.85, t: 14, s: 0, m: 0.1, b: 0.3 },
 { a: 0.56, r: 1, g: 0, k: 0, f: 1.1, t: 11, s: 0, m: 0.3, b: 0.1 }, { a: 0.92, r: 0, g: 0, k: 0.8, f: 1, t: 13, s: 0, m: 0, b: 0.3 }, { a: 0.74, r: 0.7, g: 0, k: 0.3, f: 1.2, t: 17, s: 0, m: 0.3, b: 0.1 },
 { a: 0.98, r: 0, g: 0, k: 0.9, f: 1.1, t: 16, s: 0, m: 0.15, b: 0.1 }, { a: 0.84, r: 1, g: 0, k: 0, f: 0.3, t: 15, s: 0, m: 0.6, b: 0 }, { a: 1, r: 0, g: 1, k: 1.15, f: 1.25, t: 11, s: 0.7, m: 0, b: 1 }];

/* ---- the wave as key shapes: [phase, foam, claw, 8 points over the back to the lip, 8 down the face to the trough] ---- */
var K0 = [0, 0, 0, [134, 37, 126, 36, 118, 37, 110, 40.5, 103, 44, 97, 47, 91, 49.5, 86, 51, 82, 52, 77, 53, 72, 54, 66, 55, 58, 56.5, 48, 58, 32, 60, 10, 66]],
  K8 = [0.82, 0.5, 0, [134, 44, 122, 43.5, 109, 44.5, 95, 46.5, 80, 49, 66, 51.5, 54, 53, 44, 54.5, 46, 55, 48, 55.3, 50, 55.6, 50, 56, 47, 57, 40, 58, 24, 60, 6, 66]];
function keys(S) {
  S = S.map(function (r) { return [r[0], [r[1], r[2]].concat(r[3])]; }); var n = S.length, m = S[0][1].length, M = [], i, j;
  for (i = 0; i < n; i++) { var a = S[(i + n - 1) % n], b = S[i], d = S[(i + 1) % n], h0 = (b[0] - a[0] + 1) % 1, h1 = (d[0] - b[0] + 1) % 1; M.push([]); for (j = 0; j < m; j++) { var s0 = (b[1][j] - a[1][j]) / h0, s1 = (d[1][j] - b[1][j]) / h1; M[i].push(s0 * s1 <= 0 ? 0 : 3 * (h0 + h1) / ((2 * h1 + h0) / s0 + (h1 + 2 * h0) / s1)); } }
  return { S: S, M: M };
}
function pose(Q, p) {
  var S = Q.S, n = S.length, i = n - 1, j, o = []; while (i > 0 && p < S[i][0]) i--; var a = S[i], b = S[(i + 1) % n], h = (b[0] - a[0] + 1) % 1, t = (p - a[0]) / h, t2 = t * t, t3 = t2 * t, M = Q.M;
  for (j = 0; j < a[1].length; j++) o.push((2 * t3 - 3 * t2 + 1) * a[1][j] + (t3 - 2 * t2 + t) * h * M[i][j] + (3 * t2 - 2 * t3) * b[1][j] + (t3 - t2) * h * M[(i + 1) % n][j]); return o;
}
var KC = keys([K0,
    [0.13, 0.05, 0, [134, 32, 127, 28, 119, 26, 111, 27.5, 104, 31, 98, 35.5, 93, 40, 89, 43.5, 86, 46, 82, 48.5, 78, 50.5, 73, 52.5, 66, 54.5, 56, 57, 36, 60, 10, 66]],
    [0.27, 0.6, 0.25, [134, 30, 124, 22, 114, 15.5, 105, 12, 97, 11, 90, 13, 84, 18, 80, 24, 82, 27, 83.5, 31, 84, 36, 82, 42, 76, 48, 64, 54, 40, 59, 10, 66]],
    [0.37, 0.95, 0.8, [134, 30, 123, 21, 111, 12.5, 100, 7, 88, 5.5, 78, 9, 70, 15.5, 65, 23, 72, 22, 78, 25, 82, 31, 82, 39, 76, 48, 62, 55, 38, 59.5, 10, 66]],
    [0.47, 1, 1, [134, 32, 122, 21, 109, 11.5, 97, 5.5, 84, 3.5, 72, 7, 61, 15.5, 54, 27, 63, 23, 72, 24, 79, 31, 80, 41, 73, 50, 60, 56, 38, 60, 10, 66]],
    [0.55, 1, 1, [134, 34, 122, 24, 109, 14.5, 96, 8, 83, 6.5, 70, 10.5, 59, 20, 52, 33, 61, 27, 71, 26.5, 78, 32, 79, 41, 73, 50, 59, 56, 37, 60, 10, 66]],
    [0.63, 1, 0.8, [134, 38, 122, 30, 109, 22, 96, 16, 82, 15.5, 69, 21, 57, 32, 50, 46, 57, 39, 65, 35, 72, 36, 76, 42, 71, 49, 58, 55, 36, 59, 10, 66]],
    [0.695, 1.25, 0, [134, 42, 122, 38, 109, 34, 95, 31.5, 81, 33, 67, 39, 55, 46.5, 46, 54, 50, 53, 55, 52, 60, 51.5, 64, 52, 60, 53, 50, 55.5, 32, 58, 10, 66]], K8]),
  KR = keys([K0,
    [0.15, 0, 0, [134, 38, 127, 35, 119, 33, 111, 32.5, 104, 33.5, 98, 36, 93, 39, 89, 42.5, 86, 45, 82, 47.5, 78, 49.5, 73, 52, 66, 54, 56, 57, 36, 60, 10, 66]],
    [0.29, 0.35, 0, [134, 36, 125, 30, 116, 26, 107, 23.5, 99, 23, 92, 24, 86, 27, 81, 31, 79, 34, 77, 37.5, 74, 41.5, 70, 45.5, 64, 50, 56, 54.5, 38, 59.5, 10, 66]],
    [0.385, 0.7, 0, [134, 36, 124, 29, 113, 24, 102, 20.5, 91, 19.5, 82, 21, 74, 25, 68, 31, 69, 34, 69, 38, 67, 42, 64, 46, 59, 50.5, 52, 55, 36, 59.5, 10, 66]],
    [0.47, 0.9, 0, [134, 37, 123, 29.5, 111, 24, 99, 20, 87, 19, 77, 21, 68, 26, 61, 33, 62, 36.5, 62, 40, 61, 44, 58, 48, 54, 52, 48, 55.5, 34, 59.5, 10, 66]],
    [0.56, 1, 0, [134, 39, 123, 32, 110, 26.5, 97, 23, 84, 22.5, 73, 25, 63, 30.5, 55, 38, 56, 41, 56, 44, 55, 47, 53, 50, 50, 53, 45, 56, 32, 59.5, 10, 66]],
    [0.65, 1.15, 0, [134, 42, 122, 37, 109, 32.5, 95, 30, 81, 30, 69, 34, 58, 39.5, 51, 46, 51, 47.5, 51, 49, 49, 50.5, 48, 52, 46, 54, 42, 56.5, 30, 59.5, 10, 66]],
    [0.71, 1.2, 0, [134, 46, 122, 42.5, 109, 39.5, 95, 38, 79, 38, 66, 42, 54, 47.5, 46, 53, 47, 53, 48, 53, 50, 53.2, 50, 53, 48, 54, 44, 56, 30, 58.5, 10, 66]], K8]),
  KG = keys([K0,
    [0.15, 0.1, 0, [134, 30, 127, 25, 119, 22, 111, 22, 104, 25, 98, 30, 93, 36, 89, 41, 86, 45, 82, 48, 78, 50.5, 73, 52.5, 66, 54.5, 56, 57, 36, 60, 10, 66]],
    [0.29, 0.7, 0.4, [134, 23, 124, 17, 114, 12.5, 104, 9.5, 95, 8, 87, 10, 81, 15, 77, 21, 79, 25, 81, 30, 82, 36, 80, 42, 74, 48, 62, 54, 40, 59, 10, 66]],
    [0.385, 0.95, 0.85, [134, 21, 123, 14.5, 111, 10, 98, 6.5, 85, 5, 73, 8, 64, 15, 58, 23, 66, 22, 73, 25, 78, 31, 78, 39, 73, 48, 60, 55, 38, 59.5, 10, 66]],
    [0.47, 1, 1, [134, 21, 122, 14, 109, 9.5, 95, 5.5, 80, 4.5, 67, 8.5, 55, 17, 47, 29, 57, 24, 67, 25, 75, 31, 77, 41, 71, 50, 58, 56, 38, 60, 10, 66]],
    [0.56, 1, 1, [134, 23, 122, 16, 109, 11, 94, 7.5, 79, 7, 65, 11.5, 53, 20.5, 45, 33, 55, 28, 66, 27, 74, 33, 76, 42, 70, 50, 57, 56, 37, 60, 10, 66]],
    [0.65, 1, 0.8, [134, 29, 122, 22, 109, 17, 94, 14, 78, 14.5, 64, 21, 54, 32.5, 48, 46, 54, 39, 60, 35, 69, 36, 74, 42, 69, 49.5, 56, 55, 36, 59, 10, 66]],
    [0.71, 1.25, 0, [134, 38, 122, 33, 109, 28, 94, 26, 78, 27.5, 64, 35, 52, 44, 45, 54, 48, 53, 51, 50.5, 59, 50.5, 64, 51.5, 60, 53, 50, 55.5, 32, 58, 10, 66]], K8]);

/* ---- what never changes ---- */
var SX = 73, SY = 42, MXX = 63, MYY = 21; /* the setting sun and the moon */
var SUN = new Float32Array(N), MOON = new Float32Array(N), SHORE = [], LACE = new Float32Array(128 * 16), RK = new Uint8Array(N), TOP = [], EAVE = [], RUN = [[37, 46, 58], [33, 44, 57], [30, 42, 56], [26, 39, 50], [23, 37, 47], [35, 45, 58], [18, 45, 56], [11, 43, 55]];
function n1(x, s) { var i = fl(x), f = x - i; f = f * f * (3 - 2 * f); return lerp(hs(i + s * 131), hs(i + 1 + s * 131), f); }
function n2(x, y, p, s) { var i = fl(x), j = fl(y), f = x - i, g = y - j; f = f * f * (3 - 2 * f); g = g * g * (3 - 2 * g); function h(a, b) { return hs(((a % p) + p) % p * 7.13 + b * 57.7 + s); } return lerp(lerp(h(i, j), h(i + 1, j), f), lerp(h(i, j + 1), h(i + 1, j + 1), f), g); }
(function () {
  var x, y, d, j, a;
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) { d = Math.sqrt((x - SX) * (x - SX) + (y - SY) * (y - SY) * 1.3); SUN[y * W + x] = Math.pow(Math.max(0, 1 - d / 46), 1.4); d = Math.sqrt((x - MXX) * (x - MXX) * 0.6 + (y - MYY) * (y - MYY)); MOON[y * W + x] = Math.pow(Math.max(0, 1 - d / 66), 1.2); }
  for (x = 0; x < W; x++) SHORE.push(x < 22 || x > 78 ? 0 : 1 + (hs(fl(x / 3) * 3.7) > 0.45 ? 1 : 0) + (x % 13 > 3 && x % 13 < 8 && x < 68 ? 1 : 0));
  /* lace: the net of foam that a spent wave leaves on the water; 1 on the strands */
  for (y = 0; y < 16; y++) for (x = 0; x < 128; x++) { d = 0.62 * n2(x / 8, y / 2.6, 16, 3) + 0.38 * n2(x / 4, y / 1.6, 32, 9); LACE[y * 128 + x] = 1 - Math.min(1, Math.abs(d - 0.5) * 4.6); }
  /* the sea rock: flat top, a step down towards the sea, cut in upright facets lit from the right */
  fp(RK, [[-2, 37], [2, 37], [2, 36], [14, 36], [15, 35], [24, 35], [25, 38], [29, 38.6], [30, 42], [35, 43], [35.6, 47], [37, 49], [41, 50], [42, 54], [40, 58], [42, 66], [-2, 66]], 14);
  [[[-2, 40], [3, 38], [5, 42], [3, 48], [5, 55], [4, 66], [-2, 66]], [[8, 41], [12, 39], [13, 45], [11, 50], [14, 56], [13, 66], [7, 66], [9, 50]], [[18, 39], [22, 37.6], [24, 41], [22, 47], [24, 54], [22, 66], [16, 66], [19, 52]], [[25, 41], [29, 41], [29.4, 46], [28, 52], [30, 58], [29, 66], [25, 66], [26, 52]], [[31, 45], [35, 45], [35, 50], [36, 53], [35, 66], [32, 66]], [[38, 54], [42, 53.6], [40, 58], [41, 66], [37, 66]]].forEach(function (o) { fp(RK, o, 13, 14); });
  [[[3, 37], [14, 37], [14, 38.4], [10, 39.4], [4, 38.6]], [[15, 35], [24, 35], [24.6, 37.6], [19, 37.6], [15, 38.6]], [[5.6, 42], [8, 41], [8.4, 48], [6, 49]], [[15, 41], [17, 40], [18, 49], [15.6, 52]], [[24, 38], [29.6, 38.4], [30, 41], [25, 40.6]], [[23, 47], [25.4, 45], [25.6, 54], [24, 55]], [[30, 42], [35.4, 43], [35.4, 45], [30.4, 45]], [[29.6, 48], [31.6, 47], [32, 58], [30, 58]], [[36, 49], [41, 50.4], [41.6, 53.6], [37, 53.4]]].forEach(function (o) { fp(RK, o, 15, 14); });
  for (x = 0; x < 44; x++) for (y = 1; y < H; y++) if (RK[y * W + x] && !RK[(y - 1) * W + x]) { TOP[x] = y; break; }
  for (j = 0; j < RUN.length; j++) RUN[j][1] = Math.max(RUN[j][1] - 3, TOP[RUN[j][0]] || 0);
})();
/* the stone lantern on the lee side, light from the right: 1 dark 2 mid 3 lit 4 the paper window */
var LAN = ['....3....', '...233...', '.1222333.', '112222333', '..12223..', '..14441..', '..14441..', '..12223..', '.1222333.', '...123...', '...123...', '...123...', '..12233..'], LX = 3, LY = 23;
/* the pine: trunk, then flat pads of needles [x, y, width, height, seed, how much the wind moves it]; torn outlines are worked out once */
var PADS = [[30, 28, 13, 3, 5, 0.75], [21, 24, 16, 4, 1, 0.7], [35, 25, 13, 4, 8, 1], [27, 20.5, 19, 5, 3, 0.9], [39, 21.5, 11, 3, 6, 1.15]].map(function (d) {
  var o = [], x, e, h, b; for (x = 0; x < d[2]; x++) { e = (x + 0.5) / d[2] * 2 - 1; h = d[3] * Math.pow(1 - Math.pow(Math.abs(e), 2.2), 0.6) * (0.55 + 0.65 * n1(x / 2.1, d[4])); b = (x * 7 + d[4]) % 5 < 2 ? 1 : 0; o.push([rn(h), x < 1 || x > d[2] - 2 ? 0 : b]); } return { x: d[0], y: d[1], w: d[2], k: d[5], o: o }; });
/* the far thundercloud, set down by hand: [first x, tone, length, tone, length ..], 5 lit .. 1 the flat foot. Two storeys pushed sideways over each other, light from the right, the anvil sheared to the right */
var TCO = [['5458a4', '8088cc', 'b0b8ec', 'dce0fc', 'ffffff'], ['4c2050', '7c3464', 'b0507c', 'e08488', 'ffc4a0'], ['281c58', '40307c', '6450a4', '9078cc', 'c4b0f0']].map(function (h) { return h.map(function (c) { return C('#' + c); }); });
/* fair-weather clouds: knobbly tops, flat feet */
var FAIR = [{ t: [[0, 10], [4, 8], [8, 7], [11, 5], [16, 4], [19, 2], [25, 1], [30, 3], [35, 4], [39, 2], [46, 3], [50, 6], [57, 7], [61, 9], [68, 11]], b: 13 }, { t: [[0, 5], [6, 4], [9, 2], [17, 1], [22, 3], [30, 2], [36, 4], [44, 5]], b: 7 }];
var RKC = ['7c80a8', 'a8a8c4', 'dcd4d4'].map(function (c) { return C('#' + c); }), PNC = ['2c7470', '409480', '84c494'].map(function (c) { return C('#' + c); }), TRC = ['785c78', 'b08c90'].map(function (c) { return C('#' + c); }), STC = ['8488a4', 'b4b4c0', 'e8e4dc'].map(function (c) { return C('#' + c); });
var BOWC = [[150, 110, 210], [90, 150, 230], [110, 200, 130], [250, 236, 120], [250, 180, 80], [240, 90, 80]];
/* amplitude of successive waves: a set, like the sea has */
var SET = [1, 0.88, 1.02, 0.94];
var KEYS = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];

/* ---- fetched anew for every frame ---- */
var s, P, R, E = {}, t, dt, w, g, r, pg, T3, wd, wu, wn, sunV, moonV, dark, foam, ik, low, sky, p, hx, wet, FOG;
var WS = new Float64Array(12), GS = new Float64Array(12), HWS = new Float64Array(3), COL = [];
function share(v, o) { var z = 1e-9, i, a, n = o.length; for (i = 0; i < n; i++) { a = v[i] < 0.005 ? 0 : v[i] * v[i] * (3 - 2 * v[i]); o[i] = a; z += a; } for (i = 0; i < n; i++) o[i] /= z; return o; }
function by(A) { for (var z = 1e-9, i = 0; i < 12; i++) z += A[i] * w[i]; return z; }
function go(key, to, sp) { s[key] += clamp(to - s[key], -sp * dt, sp * dt); return s[key]; }
function sea(x) { return s.ns[clamp(rn(x) + 6, 0, W + 11)]; }
function one(n) { var o = new Float64Array(12); o[n] = 1; return o; }
function wrap(v, n) { return ((v % n) + n) % n; }
function poly(L, x) { for (var i = 1; i < L.length; i++) if (x <= L[i][0]) return lerp(L[i - 1][1], L[i][1], (x - L[i - 1][0]) / (L[i][0] - L[i - 1][0])); return L[L.length - 1][1]; }

function begin(c, o) {
  var k = wk(c, o), i, h, j, a, u, c0, c1, c2; s = c.st.gsw; dt = k.dt;
  pg = KEYS.indexOf(o.page); if (pg < 0) pg = o.wx === 'storm' ? 11 : o.wx === 'rain' ? 5 : o.wx === 'snow' ? 9 : o.wind >= (s && s.kd === 2 ? 16 : 20) ? 2 : o.wx === 'cloudy' ? 3 : 0;
  T3 = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0;
  if (!s) {
    s = c.st.gsw = { R: new Uint8Array(N), v: one(pg), g: one(pg), r: one(pg), hv: new Float64Array(3), p: 0.24 + 1e-9, fl: 1e-9, D: 4 + 1e-9, dv: 4 + 1e-9, amp: 1 + 1e-9, nw: 0, kd: pg, th: T3, tk: 99.5, t: 1e-9, n: 0, ns: new Float64Array(W + 12), sun: [[104, -16], [SX, SY], [SX, 60]][T3].slice(), moon: [56, 58, MYY][T3] + 1e-9, lp: 1e-9, sn: pg === 9 ? 1 : 1e-9, ice: pg === 8 ? 1 : 1e-9, pile: pg === 7 ? 0.8 : 1e-9, DF: {}, LV: {}, fz: 2.4 + 1e-9, fa: 1e-9, fx: 0, f0: 9.5, junk: 84 + 1e-9, cx: 20 + 1e-9, cs: 1e-9, bow: 1e-9, bt: 99.5, burst: 7.5, ba: 0.7, bx: 49 + 1e-9, hit: 9.5, ha: 1e-9, wet: 0.3, wr: 0, bend: [0, 0.1, 0.8, 0.05, 0, 0.1, 0.05, 0.2, 0.15, 0, 0, 1.1][pg] + 1e-9, padsn: [1, 1, 1, 1, 1], clump: [], bk: 1e-9, out: null, inn: null, cr: [100.5, 20.5], m: 0, F: 1e-9, K: 1e-9 };
    s.hv[T3] = 1; s.lp = T3 || pg === 4 || pg === 5 || pg === 6 || pg === 11 || pg === 8 ? 1 : 1e-9;
  }
  s.t += dt; s.n++; t = s.t; R = s.R;
  if (s.kd !== pg) { s.tk = 0; s.wr = s.kd >= 5 && s.kd <= 8 && pg < 4 ? 1 : 0; s.bt = 0; s.kd = pg; } s.tk += dt; s.bt += dt;
  /* three clocks: sky first, what falls next, sea and rock last */
  for (i = 0; i < 12; i++) { s.v[i] += ((i === pg ? 1 : 0) - s.v[i]) * (1 - Math.exp(-dt * 0.27)); s.g[i] += (s.v[i] - s.g[i]) * (1 - Math.exp(-dt * 0.4)); s.r[i] = clamp(s.r[i] + (i === pg ? (s.tk > 3 ? dt / 8 : 0) : -dt / 8), 0, 1); }
  w = share(s.v, WS); g = share(s.g, GS); r = s.r; for (i = 0; i < 3; i++) s.hv[i] = clamp(s.hv[i] + (i === T3 ? dt : -dt) / 10, 0, 1);
  share(s.hv, HWS); wd = HWS[0]; wu = HWS[1]; wn = HWS[2];
  P = {}; for (j = 0; j < PN.length; j++) { c0 = 1e-7; c1 = 1e-7; c2 = 1e-7; for (h = 0; h < 3; h++) if (HWS[h] > 0) for (i = 0; i < 12; i++) if (w[i] > 0) { a = HWS[h] * w[i]; u = PAL[h][i][j]; c0 += u[0] * a; c1 += u[1] * a; c2 += u[2] * a; } P[PN[j]] = [c0, c1, c2]; }
  ik = P.ink; low = P.low; foam = P.foam; FOG = w[4];
  sunV = wu * by([1, 0.95, 1, 0, 0.45, 0, 0, 1, 0, 0.35, 0.25, 0.3]); moonV = wn * by([1, 0.95, 0.95, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
  dark = wu * by([0.5, 0.36, 0.5, 0.4, 0.4, 0.35, 0.35, 0.44, 0.34, 0.25, 0.46, 0.42]) + wn * by([0.46, 0.44, 0.46, 0.56, 0.4, 0.5, 0.52, 0.4, 0.5, 0.4, 0.54, 0.52]) + wd * by([0, 0, 0, 0.1, 0, 0.18, 0.14, 0, 0.16, 0, 0.04, 0.22]);
}

/* ---- the sea ---- */
function swell() {
  var i, x, u, v, y, e, q0, hang, p0 = s.p, w1, w2, nk, nc, m, G, bd;
  for (q0 in SEA[0]) { for (e = 1e-9, i = 0; i < 12; i++) e += SEA[i][q0] * g[i]; E[q0] = e; }
  hang = sm(p0, 0.3, 0.38) * (1 - sm(p0, 0.5, 0.58));
  s.p += dt / E.t * (1.12 - 0.42 * hang + 0.25 * sm(p0, 0.56, 0.62) * (1 - sm(p0, 0.7, 0.76))); if (s.p >= 1) s.p -= 1;
  if (p0 < 0.84 && s.p >= 0.84) { s.dv = 4 + rR(-2, 2.5); s.nw++; }
  if (p0 < 0.655 && s.p >= 0.655) { s.burst = 0; s.ba = E.a * s.amp * (1 - E.m * 0.7) * (0.35 + 0.65 * Math.min(1, E.f)); s.bx = 46 + s.D * 0.7; }
  if (s.burst < 0.7 && s.burst + dt >= 0.7) { s.hit = 0; s.ha = s.ba; } s.burst += dt; s.hit += dt;
  s.amp += (SET[s.nw % 4] - s.amp) * (1 - Math.exp(-dt * 0.8)); s.D += (s.dv - s.D) * (1 - Math.exp(-dt * 0.45)); s.fl += dt * (0.12 + 0.07 * w[11] + 0.05 * w[2] - 0.05 * w[8]); p = s.p;
  s.wet = Math.max(s.wet - dt * 0.13, s.hit < 1 ? Math.min(1, s.hit * 2) * clamp(s.ha * 1.3, 0, 1) : 0, r[5] * 0.4, r[6], r[11] * 0.5);
  /* the near water sinks from the foot of the rock as the wave draws it in, and heaves up it when the wash comes through */
  w1 = 3 * Math.sin((p - 0.62) * TAU) * E.a; w2 = 2.6 * Math.sin((p - 0.7) * TAU) * E.a; hx = s.bx;
  nk = [[-8, 55 - w2], [8, 54.6 - w2], [20, 54.6 - w1], [34, 55.4 - w1], [50, 57.6 - w1 * 0.7], [68, 59.4 - w1 * 0.3], [94, 58.6], [112, 58], [138, 58.6]]; nc = crv(nk, 5); m = clamp(E.m * 1.1 - 0.15, 0, 1) * 0.7;
  for (x = -6, i = 0; x < W + 6; x++) { while (i < nc.length - 2 && nc[i + 1][0] < x) i++; u = (x - nc[i][0]) / (nc[i + 1][0] - nc[i][0]); y = lerp(nc[i][1], nc[i + 1][1], u); y = lerp(y, 55 + x * 0.024, m); s.ns[x + 6] = y + Math.sin(x * 0.16 + t * 1.3) * 0.45 * (1 + g[11] + g[2]) * (1 - g[4]) * (1 - g[10]); }
  /* the pine answers the gusts, and shudders when the spray goes over it */
  G = 0.5 + 0.5 * Math.sin(t * 0.9) * Math.sin(t * 0.37 + 1); bd = [0.02, 0.12, 0.85, 0.06, 0, 0.12, 0.02, 0.25, 0.18, 0.02, 0, 1.15][pg] * (0.45 + 0.75 * G) + (s.hit > 0.1 && s.hit < 1.6 ? -0.25 * s.ha * Math.sin((s.hit - 0.1) / 1.5 * PI) : 0); s.bend += (bd - s.bend) * (1 - Math.exp(-dt * 1.6));
}
function wave() {
  var rr, P0 = [], z, i, j, x, y, o, Ks = [[KC, 1 - E.r - E.g], [KR, E.r], [KG, E.g]], h, F, K, pt = [], sc = s.sn * 4, A = E.a * s.amp, out, inn, m, cr, u, u2, B, C2, f, a0, a1, gg, gap, ph, b0, bx, bb, fx, Q, tp, tb, an, o7, aa, l7, n7, y7, xh, ff;
  R.fill(0);
  for (h = 0; h < 3; h++) { if (Ks[h][1] < 0.004) continue; o = pose(Ks[h][0], p); for (j = 0; j < o.length; j++) P0[j] = (P0[j] || 0) + o[j] * Ks[h][1]; }
  F = P0[0] * E.f; K = P0[1] * E.k;
  for (i = 2; i < P0.length; i += 2) pt.push([P0[i] + s.D * clamp((134 - P0[i]) / 60, 0, 1) * clamp((60 - P0[i + 1]) / 20, 0, 1), 57 + (P0[i + 1] - 57) * (P0[i + 1] < 57 ? A : 1)]);
  /* the old mountain, small and far */
  fp(R, [[49, 32], [52, 32], [56.5, 37], [64, 43.6], [75, 49], [27, 49], [36, 44], [44, 37.4]], 1);
  fp(R, [[49, 32], [52, 32], [56.5, 37], [59 + sc, 40 + sc * 0.8], [55, 38.6 + sc * 0.7], [53, 41 + sc], [50.5, 38.4 + sc * 0.6], [48, 41 + sc], [46, 38 + sc * 0.7], [41.5 - sc, 39.8 + sc * 0.8], [44, 37.4]], 2, 1);
  for (i = 47 * W; i < N; i++) R[i] = 3;
  ridges();
  out = crv(pt.slice(0, 8), 5); inn = crv(pt.slice(7), 5); m = out.length; cr = out[17]; fp(R, out.concat(inn, [[134, 66]]), 4);
  for (j = -1; j < 5; j++) {
    u = Math.max(0.05, (j + s.fl % 1) / 5); u2 = (j + s.fl % 1) / 5 + 0.085; B = []; C2 = []; if (u2 < 0.07) continue;
    for (i = 0; i <= 14; i++) { f = i / 14; a0 = inn[Math.min(inn.length - 1, rn(8 + f * (inn.length - 9)))]; a1 = [lerp(cr[0], 150, Math.pow(f, 0.8)), lerp(cr[1] + 3, 70, f)]; B.push([lerp(a0[0], a1[0], u), lerp(a0[1], a1[1], u)]); C2.push([lerp(a0[0], a1[0], u2), lerp(a0[1], a1[1], u2)]); }
    fp(R, B.concat(C2.reverse()), ((j + fl(s.fl)) % 2) ? 5 : 6, 4);
  }
  /* foam along the crest, breaking into patches as it drains; hooked fingers under the lip and a splayed claw at its end */
  if (F > 0.06) for (i = 11; i < m; i++) {
    gg = (i - 8) / (m - 8); gap = p > 0.7 ? sm(p, 0.7, 0.92) * (2 + hs(i * 3.1) * 5) : 0; rr = (2 + 1.5 * Math.sin(gg * PI) + (i % 6 === 3 ? 1.5 : 0)) * F - gap;
    if (rr > 1.25) { if (i % 2 || p > 0.6) rd(R, out[i][0] + 0.5, out[i][1] + Math.min(rr, 2.2), rr, 7, undefined, Math.max(0.8, rr * (p > 0.7 ? 0.8 : 1))); }
    if (rr > 0.15 && i < m - 1 && gg > 1 - F * 3.6) { f = Math.max(Math.abs(out[i + 1][0] - out[i][0]), Math.abs(out[i + 1][1] - out[i][1]), 1); for (j = 0; j <= f; j++) { x = rn(lerp(out[i][0], out[i + 1][0], j / f)); y = rn(lerp(out[i][1], out[i + 1][1], j / f)); if (x >= 0 && x < W && y >= 0 && y < 62) { R[y * W + x] = 7; if (rr > 0.6) R[(y + 1) * W + x] = 7; } } }
  }
  if (K > 0.12) claws(out, m, F, K);
  s.out = out; s.inn = inn; s.cr = cr; s.m = m; s.F = F; s.K = K;
}
/* the crest's fingers: hooks of uneven length that curl back under the lip */
function claws(out, m, F, K) {
  var ph = p * TAU, i, b0, bx, bb, fx, Q, tp, tb, an, o7, aa, l7, n7, y7, xh;
  for (i = 0; i < 5; i++) { b0 = out[13 + i * 3]; bx = b0[0]; bb = b0[1] + 4.5 * F; fx = Math.sin(ph * 3 - i * 0.55); Q = [6.5, 10, 6, 11, 7.5][i] * K; stk(R, [[bx + 1.5, bb - 2], [bx + 1.6, bb + Q * 0.45], [bx - 0.5 - fx * 0.6, bb + Q * 0.8], [bx - 3 - fx, bb + Q]], 1.8 + 3 * K, 0.9 + 0.8 * K, 7); }
  tp = out[m - 1]; tb = out[m - 5]; an = Math.atan2(tp[1] - tb[1], tp[0] - tb[0]);
  for (i = 0; i < 4; i++) { o7 = out[m - 1 - i * 4]; aa = an - 0.5 - i * 0.22 + Math.sin(ph * 3 + i) * 0.08; l7 = (i ? 8 : 5.5) * K + 1; stk(R, [[o7[0] + 1, o7[1] + 1.5], [o7[0] + Math.cos(aa) * l7 * 0.6 + 0.6, o7[1] + 2 + Math.sin(aa) * l7 * 0.6], [o7[0] + Math.cos(aa + 0.55) * l7, o7[1] + 2.5 + Math.sin(aa + 0.55) * l7]], 1.6 + 2.4 * K, 1 + 0.5 * K, 7); }
}
/* what stands behind the great wave: far ridges, sharp and white-tipped in wind, long and smooth in calm */
function ridges() {
  var a = E.b, x, y, h, u, i; s.bk += dt * (3 + 5 * g[2] + 6 * g[11]);
  for (x = 20; x < W; x++) { u = Math.abs(Math.sin((x + s.bk) * 0.085 + 0.6 * Math.sin(x * 0.03))); h = (1 - u) * (1 - u) * 4.6 * a + (1 - Math.abs(Math.sin((x + s.bk * 0.7) * 0.047 + 2))) * 3 * a; h = rn(h - 0.6); for (y = 47 - h; y < 47; y++) if (h > 0) R[y * W + x] = y === 47 - h && h > 3 ? 7 : 27; }
}
/* the fall: a wall of torn tongues thrown up where the lip strikes, running back along the whole length of the broken wave */
function crash() {
  var T = s.burst, A = s.ba, i, u, x, y, h, wd2, lean, xx, x0, x1, H0, e; if (T > 3.6 || A < 0.12) return;
  for (i = 0; i < 17; i++) {
    u = (T - Math.max(0, i - 3) * 0.085 - hs(i * 2.7) * 0.3) / (1.4 + 0.9 * hs(i * 5.1)); if (u <= 0 || u >= 1) continue;
    H0 = A * (19 + 16 * hs(i * 3.3)) * (i < 10 ? 1 : 1 - (i - 9) * 0.08); h = H0 * 4 * u * (1 - u); wd2 = (4.6 + 4.2 * hs(i * 3.3 + 0.2 * (i % 3))) * (0.7 + 0.5 * u); lean = -0.3 + i * 0.022 + (hs(i * 7) - 0.5) * 0.24 + 0.3 * E.s; x = hx - 5 + i * 4.3 - T * 2.4;
    for (y = 0; y < h; y++) { e = 0.5 + wd2 * Math.pow(1 - y / h, 0.7) * (0.72 + 0.56 * hs(fl(y / 2) * 3.1 + i)); xx = x + lean * y + (hs(fl(y / 3) + i * 9) - 0.5) * 1.6; x0 = rn(xx - e); x1 = rn(xx + e); H0 = rn(57 - y); if (H0 < 0 || H0 > 63) continue; for (var X = Math.max(0, x0); X <= x1 && X < W; X++) R[H0 * W + X] = y < h * 0.7 && X > x0 && LACE[((y >> 2) & 15) * 128 + ((X * 2 + i * 5) & 127)] > 0.55 ? 12 : 7; }
  }
  /* the boil at its foot */
  e = Math.min(1, T * 3) * (1 - sm(T, 1.8, 3.6)); for (x = Math.max(0, rn(hx - 8 - T * 3)); x < hx + 62 - T * 5 && x < W; x++) { h = (2 + 5.5 * n1(x / 3.4 + T * 1.6, 5) + 3 * n1(x / 1.7, 8)) * A * e; for (y = -3; y < h; y++) R[rn(57 - y) * W + x] = y < h * 0.5 && LACE[(y & 15) * 128 + ((x + fl(T * 9)) & 127)] > 0.45 ? 12 : 7; }
}
function rock() {
  var x, y, i, j, m, b = s.bend, d, o, k, X, Y, top, v, sn;
  for (y = 33; y < H; y++) for (x = 0, i = y * W; x < 44; x++, i++) if (RK[i]) R[i] = RK[i];
  for (j = 0; j < LAN.length; j++) for (x = 0; x < 9; x++) if ((m = +LAN[j].charAt(x))) R[(LY + j) * W + LX + x] = 20 + m;
  /* trunk: grows left, then is laid over to the right by the sea wind */
  d = function (y0, k0) { return b * k0 * Math.pow((36 - y0) / 14, 1.4) * 2.6; };
  o = [[19, 36], [17.4, 33], [18 + d(31, 1), 30.6], [21 + d(29, 1), 28.2], [26 + d(27, 1), 26.6], [32 + d(25, 1), 25.4], [38 + d(24, 1), 23.6]]; stk(R, crv(o, 3), 3.6, 1.4, 16); stk(R, crv(o.slice(0, 5).map(function (q0) { return [q0[0] + 0.7, q0[1] - 0.5]; }), 3), 1.4, 0.8, 17);
  stk(R, [[20.5 + d(29, 1), 28.4], [24 + d(25, 1), 25]], 1.6, 1.2, 16); stk(R, [[28 + d(26, 1), 26.4], [33 + d(28, 1), 27.6]], 1.4, 1.2, 16); stk(R, [[27 + d(26, 1), 26], [33 + d(21, 1), 21]], 1.6, 1.2, 16);
  for (i = 0; i < PADS.length; i++) { k = PADS[i]; X = rn(k.x + d(k.y, k.k) + (s.bend > 0.3 ? 0.5 * Math.sin(t * 3 + i * 1.7) * s.bend : 0)); Y = rn(k.y + Math.max(0, b) * 0.9 * (k.k - 0.6) * 2);
    for (x = 0; x < k.w; x++) { o = k.o[x]; if (X + x >= W) break; for (y = -o[1]; y < o[0]; y++) R[(Y - y) * W + X + x] = y < 1 ? 18 : y >= o[0] - 2 && (x + y + i) % 4 !== 0 ? 20 : 19;
      sn = s.sn * s.padsn[i]; if (sn > 0.05) { v = rn(sn * (1 + 1.4 * n1(x / 2.4, i + 40)) + 0.2); if (x < 1 || x > k.w - 2) v = Math.min(v, 1); for (y = 0; y < v; y++) R[(Y - o[0] + 1 - y) * W + X + x] = 25; }
      else if (s.ice > 0.1) { if (hs(x * 3.3 + i) < s.ice * 0.75) R[(Y - o[0] + 1) * W + X + x] = 26; if (x % 4 === 1 && s.ice > 0.4) for (y = 1; y < 1 + rn(s.ice * (1 + 2 * hs(x + i * 3))); y++) R[(Y + o[1] + y) * W + X + x] = 28; }
      else if (s.pile > 0.05 && hs(x * 5.7 + i * 3) < s.pile * 0.45) R[(Y - o[0] + 1) * W + X + x] = 25; } s.pX = s.pX || []; s.pX[i] = [X, Y]; }
  /* snow, slush, hail or ice on the stone */
  for (x = 0; x < 41; x++) { top = TOP[x]; if (!top || x > LX + 1 && x < LX + 7) continue; if (s.sn > 0.05) { v = rn(s.sn * (1.2 + 1.8 * n1(x / 3.6, 60)) * (x > 32 ? 0.6 : 1)); for (y = 0; y < v; y++) R[(top - 1 + y) * W + x] = 25; } else if (s.ice > 0.1 && hs(x * 1.9) < s.ice * 0.9) { R[top * W + x] = 26; if (x % 3 === 0 && x > 20) for (y = 1; y < s.ice * (2 + 4 * hs(x)); y++) R[(top + y) * W + x] = 28; } else if (s.pile > 0.05 && hs(x * 4.1) < s.pile * 0.7) { R[(top - 1) * W + x] = 25; if (hs(x) < 0.5) R[top * W + x] = 25; } }
  if (s.sn > 0.3 || s.ice > 0.3) for (x = 0; x < 9; x++) { m = s.sn > 0.3 ? 25 : 26; if (x > 0 && x < 8) R[(LY + 2 - (x > 2 && x < 6 ? 1 : 0)) * W + LX + x] = m; if (m === 25) { if (x < 1 || x > 7) R[(LY + 3) * W + LX + x] = m; if (s.sn > 0.6 && x > 2 && x < 6) R[LY * W + LX + x] = m; if (s.sn > 0.8 && x > 0 && x < 8) R[(LY + 1) * W + LX + x] = m; } if (m === 26 && (x === 0 || x === 8 || x === 6)) { R[(LY + 4) * W + LX + x] = 28; if (x) R[(LY + 5) * W + LX + x] = 28; } }
}
/* the near water in front of everything, with the foam that spreads over it and is drawn back */
function front() {
  var x, y, z, T = s.burst, A = clamp(s.ba * 1.15, 0, 1.2) * (1 - 0.5 * E.m), i, thr, sx, e, l, b, h, lo, hi, base = 0.18 * (1 - E.m) + 0.3 * g[11] + 0.18 * g[2] + 0.2 * g[6];
  for (x = 0; x < W; x++) for (z = Math.max(0, rn(s.ns[x + 6])), y = z; y < H; y++) R[y * W + x] = 8;
  if (T < 3.4 && s.ba > 0.2) for (x = Math.max(36, rn(hx - 8 - T * 3)); x < hx + 60 - T * 5 && x < W; x++) { z = rn(s.ns[x + 6] + 1.4 * n1(x / 2.3 + T, 9) * Math.min(1, T * 3) * (1 - sm(T, 2, 3.4)) + 0.2); for (y = rn(s.ns[x + 6]); y < z; y++) R[y * W + x] = 9; }
  e = sm(T, 0.35, 1.3) * (1 - sm(T, 3.2, 8.5)); sx = 26 * sm(T, 0.2, 2.6) - 34 * sm(T, 2.9, 8.5); lo = hx - 6 - 44 * sm(T, 0.3, 2.2) + 26 * sm(T, 3.4, 8); hi = hx + 58 + 8 * sm(T, 1, 3);
  for (x = 0; x < W; x++) {
    z = Math.max(0, rn(s.ns[x + 6])); i = 0.62 + 0.38 * sm(x, 34, 74); h = clamp((x - lo) / 8, 0, 1) * clamp((hi - x) / 14, 0, 1);
    for (y = z; y < H; y++) { l = LACE[((y - z) & 15) * 128 + ((fl(x + sx + (y - z) * 0.7 + 1280)) & 127)]; thr = 1.04 - Math.max(e * h * A * 0.95, base * 0.55) * i; if (y - z < 2 && x < 46) thr -= 0.25 * (1 - E.m); if (l > thr) R[y * W + x] = l > thr + 0.24 + 0.5 * (1 - sm(x + (y - 54) * -1.5, 26, 62)) ? 9 : 10; }
  }
}
/* the wash meets the rock: tongues leap up its sea face, lean over it with the last of the wave's way and fall back */
function leap() {
  var T = s.hit, A = s.ha, i, u, h, x, y, e, xx, x0, x1, X, Y, lean, w2; if (T > 2.6 || A < 0.15) return;
  for (i = 0; i < 9; i++) { u = (T - hs(i * 4.7) * 0.3) / (1.1 + 0.7 * hs(i * 2.9)); if (u <= 0 || u >= 1) continue; h = A * (14 + 21 * hs(i * 6.1)) * 4 * u * (1 - u); w2 = (2.6 + 3 * hs(i * 8.3)) * (0.75 + 0.5 * u); lean = -0.2 + (i - 4) * 0.085 + 0.45 * E.s; x = 34 + i * 2.1 - 2 * u;
    for (y = 0; y < h; y++) { e = w2 * Math.pow(1 - y / h, 0.7) * (0.7 + 0.6 * hs(fl(y / 2) * 2.3 + i * 5)); xx = x + lean * y + (hs(fl(y / 3) + i * 4) - 0.5) * 1.5; x0 = rn(xx - e); x1 = rn(xx + e); Y = rn(56 - y); if (Y < 0 || Y > 63) continue; for (X = Math.max(0, x0); X <= x1; X++) R[Y * W + X] = y < h * 0.7 && X > x0 && LACE[((y >> 2) & 15) * 128 + ((X * 2 + i * 7) & 127)] > 0.55 ? 12 : 7; } }
}

/* ---- sky ---- */
function mass(x0, y0, m, sd, hi, md, lo, a) { var x, top, b, h, y, n = m.t[m.t.length - 1][0], c; for (x = 0; x <= n; x++) { if (x0 + x < 0 || x0 + x >= W) continue; top = rn(poly(m.t, x) + 2.6 * (n1(x / 2.7, sd) - 0.5) + 1.6 * (n1(x / 7, sd + 2) - 0.5)); b = rn(m.b + 1.2 * n1(x / 6, sd + 4)); if ((x < 2 || x > n - 2) && n1(x / 1.6, sd + 6) < 0.4) continue; h = b - top; for (y = 0; y < h; y++) { c = y < (h > 6 ? 3 : h > 3 ? 2 : 1) ? hi : y >= h - Math.max(1, rn(h * 0.28)) && h > 3 ? lo : md; q(x0 + x, y0 + top + y, c, a); } } }
function streaks(n, a, c, y0, y1, th, sd) { var i, L, x, y, b, h; for (i = 0; i < n; i++) { L = 46 + hs(i * 3 + sd) * 48; x = wrap(i * 57 + hs(i + sd) * 40 + s.cx * (0.5 + hs(i * 7) * 0.6), 226) - 96; y = y0 + (y1 - y0) * hs(i * 5.3 + sd); for (b = 0; b < L; b++) { h = th * Math.pow(Math.sin(b / L * PI), 0.8) * (0.5 + n1(b / 9, i + sd)); if (h > 0.4) bar(x + b, y, 1, rn(h), c, a); } } }
function ceiling(a, y0, c, c2, amp, sd) { var x, y, u, v; for (x = 0; x < W; x++) { u = rn(y0 + amp * (n1((x - s.cx) / 21, sd) - 0.5) * 2 + amp * 0.6 * (n1((x - s.cx) / 6, sd + 1) - 0.5) - (1 - sm(a, 0, 1)) * (y0 + amp * 2)); v = 2 + rn(2.4 * n1((x - s.cx) / 13, sd + 2)); for (y = 0; y < u; y++) q(x, y, y >= u - v ? c2 : c, 1); } }
function heavens() {
  var x, y, i, i3, u, a, st, c, k0, lit, mid, sh, hi, X, v;
  sky = rows([[0, P.s0], [12, P.s1], [26, P.s2], [38, P.s3], [47, P.s4]]);
  for (y = 0; y < 48; y++) for (u = sky[y], i3 = y * W * 3, x = i3 + W * 3; i3 < x; i3 += 3) { fb[i3] = u[0]; fb[i3 + 1] = u[1]; fb[i3 + 2] = u[2]; }
  a = wn * by([1, 0.6, 0.9, 0, 0, 0, 0, 0.6, 0, 0, 0.3, 0]); if (a > 0.03) for (i = 0; i < 36; i++) { x = fl(hs(i * 3.1) * 128); y = fl(hs(i * 7.7) * 34); if ((x - MXX) * (x - MXX) + (y - MYY) * (y - MYY) > 90) q(x, y, foam, a * (0.35 + 0.4 * hs(i)) * (0.85 + 0.15 * Math.sin(t * 0.7 + i * 2))); }
  /* the sun comes down from the upper right and sinks inside the hollow of the wave; the moon climbs from behind the mountain */
  st = [[104, -16], [SX, SY], [SX, 60]][T3]; if (!(T3 === 0 && wd < 0.5)) { if (T3 === 0 && s.sun[1] > 52) { s.sun[0] = 104; s.sun[1] = -16; } for (i = 0; i < 2; i++) s.sun[i] += clamp((st[i] - s.sun[i]) * 0.5, -8, 8) * dt; } s.moon += clamp(([56, 58, MYY][T3] - s.moon) * 0.5, -5, 5) * dt;
  if ((sunV * (1 - sm(w[10], 0, 0.5))) > 0.02 && s.sun[1] < 56) { a = Math.min(1, (sunV * (1 - sm(w[10], 0, 0.5))) * 1.3); glo(s.sun[0], s.sun[1], 34, low, 0.42 * a); dsc(rn(s.sun[0]), rn(s.sun[1]), 8.3, mx(low, [255, 130, 50], 0.35), 0.6 * a); dsc(rn(s.sun[0]), rn(s.sun[1]), 6.6, mx(low, [255, 252, 230], 0.6), a); }
  if ((moonV * (1 - sm(w[10], 0, 0.5))) > 0.02 && s.moon < 53) { y = rn(s.moon); glo(MXX, y, 22, P.s4, 0.42 * (moonV * (1 - sm(w[10], 0, 0.5)))); dsc(MXX, y, 5.4, [250, 244, 222], Math.min(1, (moonV * (1 - sm(w[10], 0, 0.5))) * 1.6)); bar(MXX - 2, y - 2, 2, 1, [218, 212, 200], (moonV * (1 - sm(w[10], 0, 0.5)))); bar(MXX + 1, y + 1, 2, 2, [222, 216, 204], (moonV * (1 - sm(w[10], 0, 0.5)))); }
  s.cx += dt * (0.7 + 3.4 * w[2] + 2.6 * w[11]);
  lit = mx(mx(P.foam, P.s4, 0.12), low, 0.35 * wu); mid = mx(lit, P.s1, 0.24); sh = mx(lit, P.s0, 0.45);
  k0 = sm(w[1], 0.02, 0.9); if (k0 > 0.01) { X = wrap(116 + s.cx * 0.55, 200) - 66; mass(rn(X + (1 - k0) * 140), 7, FAIR[0], 11, lit, mid, sh, 1); X = wrap(8 + s.cx * 0.42, 200) - 60; mass(rn(X + (1 - k0) * 140), 25, FAIR[1], 31, lit, mid, sh, 1); }
  a = w[0]; if (a > 0.02) streaks(3, 0.5 * a, mx(P.s2, lit, 0.6), 19, 33, 1.5, 3);
  k0 = sm(w[2], 0.02, 0.8); if (k0 > 0.01) { c = wu > 0.3 ? mx(P.lt, low, 0.5) : lit; for (i = 0; i < 5; i++) { X = wrap(s.cx * (1.5 + i * 0.13) + i * 47, 190) - 50 - (1 - k0) * 170; y = [5, 12, 20, 27, 34][i]; u = 34 + i * 6; for (x = 0; x < u; x++) { v = Math.sqrt(x / u) * (1 - x / u) * 2.6 * (1.4 + 2.6 * n1(x / 7, i + 70)); if (v > 0.6) { st = y - fl(v * 0.6) - fl(x / 15) + rn(1.4 * n1(x / 4, i + 80)); bar(X + x, st, 1, rn(v), c, 0.85); if (v > 2.4) bar(X + x, st + rn(v) - 1, 1, 1, mx(c, P.s1, 0.3), 1); } } } }
  a = Math.max(w[3], w[9] * 0.55); if (a > 0.02) { streaks(4, 0.5 * a, P.s0, 3, 30, 3, 5); streaks(4, 0.45 * a, P.s3, 8, 36, 2.4, 25); }
  if (w[3] > 0.02 && wu > 0.02) for (y = 38; y < 44; y++) bar(46 + Math.abs(y - 41) * 4, y, 66 - Math.abs(y - 41) * 9, 1, mx(low, [255, 110, 60], 0.3), [0.3, 0.7, 1, 1, 0.7, 0.3][y - 38] * w[3] * wu);
  if (w[5] > 0.02) ceiling(w[5], 15, mx(P.s0, P.s1, 0.15), mx(P.s0, P.s2, 0.3), 3, 11);
  if (w[6] > 0.02) ceiling(w[6], 8, mx(P.s0, P.s1, 0.1), mx(P.s0, P.s1, 0.5), 1.6, 21);
  if (w[8] > 0.02) { ceiling(w[8], 12, mx(P.s0, P.s1, 0.1), mx(P.s0, P.s2, 0.4), 2, 31); streaks(3, 0.4 * w[8], P.s0, 16, 30, 3, 45); }
  /* hail: a hard slab of cold cloud drawn half across a bright sky, trailing its shaft */
  k0 = sm(w[7], 0.02, 0.9); if (k0 > 0.01) { c = mx(P.s0, P.dk, 0.35); hi = mx(P.s0, P.s1, 0.4); for (x = 0; x < W; x++) { u = rn(6 + 10 * sm(x, 20, 110) + 3 * n1((x - s.cx) / 9, 51) + 1.6 * n1((x - s.cx) / 3, 52) - (1 - k0) * 28); for (y = 0; y < u; y++) q(x, y, y > u - 4 ? hi : c, 1); if (x > 76) for (y = Math.max(0, u); y < 47; y++) q(x, y, hi, 0.3 * k0 * sm(x - 84 + (y - 20) * 0.4, 0, 38)); } }
  var sf = s.sfr || (s.sfr = STORMF.make({ id: 'greatswell', x0: 0, x1: 128, y1: 46, top: 1, base: 27, ground: 41, size: 'wide', free: [30, 92], light: 1, from: -1, levels: 5, haze: 0, tint: 0.4 })); STORMF.step(sf, w[10], t); s.fa = sf.flash; if (sf.on) thunder();
  /* storm: one black mass leaning in from the right, torn along its foot; a low ragged strip of light stays open behind the mountain */
  k0 = sm(w[11], 0.02, 0.95); if (k0 > 0.01) { c = mx(P.s0, P.dk, 0.12 * wd); sh = mx(P.s0, P.ink, 0.3); hi = mx(P.s1, P.s2, 0.35); for (x = 0; x < W; x++) { u = rn(22 + 15 * Math.pow(x / 127, 0.8) + 7 * (n1((x - s.cx * 1.4) / 15, 61) - 0.5) + 3 * (n1((x - s.cx * 1.4) / 4, 62) - 0.5) - (1 - k0) * 52); v = rn(u - 7 - 5 * n1((x - s.cx) / 17, 63)); i = rn(v - 7 - 6 * n1((x - s.cx * 0.7) / 23, 64)); for (y = 0; y < u; y++) q(x, y, y < i ? hi : y < v ? c : sh, 1); } }
  /* rainbow, only by day when the rain has gone: the sun is behind us and out of the picture */
  a = s.wr && T3 === 0 && pg < 4 && s.bt > 14 && s.bt < 95 ? 1 : 0; s.bow = clamp(s.bow + (a ? dt / 6 : -dt / 10), 0, 1);
  if (s.bow > 0) for (y = 14; y < 48; y++) for (x = 20; x < 108; x++) { u = Math.sqrt((x - 64) * (x - 64) + (y - 54) * (y - 54)) - 31; if (u >= 0 && u < 7.2) q(x, y, BOWC[fl(u / 1.2)], 0.45 * sm(s.bow, 0, 1)); }
}
function thunder() {
  var T = [0, 1, 2, 3, 4].map(function (n) { var z = [0, 0, 0], h, j; for (h = 0; h < 3; h++) for (j = 0; j < 3; j++) z[j] += TCO[h][n][j] * HWS[h]; return z; });
  STORMF.draw(s.sfr, fb, W, H, HWS, [P.s0, P.s2], T, null);
}

/* ---- putting the map on the paper ---- */
function inks() {
  var y, f, fh, u, far = by([0, 0, 0, 0.1, 0.9, 0.25, 0.5, 0.08, 0.35, 0.12, 0.1, 0.25]), fg = mx(P.s3, P.s4, 0.5), i, amb, shc = wn > 0.3 ? mx(ik, P.dk, 0.35) : ik, k, cc, lit = mx(foam, low, sunV), fuj = mx(P.fuji, P.s3, far), snw = mx(P.snow, P.s3, far * 0.85), LL = Math.max(sunV * 0.75, moonV * 0.5), sno = mx(mx([252, 252, 255], P.lt, 0.12), P.fsh, clamp(dark * 0.7, 0, 1)), ic = mx(P.fsh, [216, 240, 248], 0.4 * wd + 0.2 * wu);
  function tone(c, l) { c = mx(c, shc, dark); if (l) c = mx(c, lit, LL * l); return FOG > 0.01 ? mx(c, fg, FOG * 0.34) : c; }
  for (i = 0; i < 29; i++) if (!COL[i]) COL[i] = [];
  var S3 = rows([[47, P.far], [58, mx(P.far, P.near, 0.7)]]), W4 = rows([[6, mx(P.dk, P.md, 0.35)], [30, P.dk], [60, mx(P.dk, P.foot, 0.4)]]), W5 = rows([[8, P.lt], [60, mx(P.lt, P.md, 0.5)]]), W6 = rows([[8, P.md], [60, mx(P.md, P.dk, 0.3)]]), N8 = rows([[50, P.near], [63, P.foot]]), rk = [tone(RKC[0], 0), tone(RKC[1], 0.12), tone(RKC[2], 0.5)], tr = [tone(TRC[0]), tone(TRC[1], 0.6)], pn = [tone(PNC[0]), tone(PNC[1], 0.08), tone(PNC[2], 0.42)], st = [tone(STC[0]), tone(STC[1], 0.1), tone(STC[2], 0.45)], win = mx(tone([200, 190, 190]), [255, 224, 130], s.lp), wt = mx(rk[1], rk[0], 0.45), dsh = mx(P.fsh, P.md, 0.22), ridge = mx(P.far, P.dk, 0.4), nh;
  for (y = 0; y < H; y++) {
    fh = FOG * (0.95 - 0.8 * sm(41 - y, 0, 20)) * (y > 52 ? 1 - 0.55 * sm(y, 52, 62) : 1); f = FOG * 0.55; nh = s.wet * 0.5 * sm(y, 38, 52);
    COL[1][y] = fuj; COL[2][y] = snw; COL[3][y] = S3[y]; u = mx(W4[y], ik, FOG * 0.42); COL[4][y] = mx(u, fg, fh); COL[5][y] = mx(mx(W5[y], P.dk, FOG * 0.5), fg, fh); COL[6][y] = mx(mx(W6[y], ik, FOG * 0.3), fg, fh); COL[7][y] = mx(foam, fg, fh * 0.75); COL[8][y] = mx(N8[y], fg, FOG * 0.3); COL[9][y] = foam; COL[10][y] = mx(N8[y], P.fsh, y > 56 ? 0.42 : 0.62); COL[12][y] = mx(dsh, fg, fh * 0.75);
    COL[13][y] = mx(rk[0], wt, nh); COL[14][y] = mx(rk[1], wt, nh); COL[15][y] = mx(rk[2], wt, nh * 0.7); COL[16][y] = tr[0]; COL[17][y] = tr[1]; COL[18][y] = pn[0]; COL[19][y] = pn[1]; COL[20][y] = pn[2]; COL[21][y] = st[0]; COL[22][y] = st[1]; COL[23][y] = st[2]; COL[24][y] = win; COL[25][y] = sno; COL[26][y] = mx(sno, P.md, 0.22); COL[27][y] = ridge; COL[28][y] = ic;
  }
  return fg;
}
function paint() {
  var i = 0, n = 0, x, y, id, c, v, ed, kc, fg = inks(), gl = Math.min(1, sunV * 1.15), ml = moonV, wm = mx(low, [255, 150, 60], 0.3), gw = wn * w[3] * 0.9, key = mx(ik, P.dk, 0.25), rkey = mx(mx(ik, P.fuji, 0.25), fg, FOG * 0.4), day = wd > 0.99, su, mo, fa = s.fa, fi = mx(ik, fg, FOG * 0.6), q0;
  for (y = 0; y < H; y++) for (x = 0; x < W; x++, i++, n += 3) {
    id = R[i]; if (!id) continue; c = COL[id][y]; ed = false;
    if (id === 4 && y < 48 || id === 7 || id === 13 || id === 14 || id === 15) { q0 = id > 12 ? 13 : id; ed = x > 0 && R[i - 1] < q0 || x < W - 1 && R[i + 1] < q0 || y > 0 && R[i - W] < q0 || y < H - 1 && R[i + W] < q0; if (id > 12 && y > 50 && ed) ed = x > 30; }
    if (ed && id === 7 && x > 1 && x < W - 2 && (R[i - 1] < 7 ? R[i + 1] < 7 || R[i + 2] < 7 : R[i + 1] < 7 && R[i - 2] < 7)) ed = false;
    if (ed && id === 7 && y > 1 && y < H - 2 && R[i - W] < 7 && (R[i + W] < 7 || R[i + 2 * W] < 7)) ed = false;
    if (ed) { kc = id > 12 ? rkey : id === 7 ? key : ik; if (FOG > 0.02 && id < 12) kc = mx(kc, c, Math.min(1, FOG * (0.5 + 0.5 * sm(y, 12, 30)))); }
    if (day) { if (ed) c = fa > 0.02 && id < 12 ? mx(kc, foam, fa * 0.8 * SUN[i]) : kc; else if (fa > 0.02 && id > 3 && id < 7) c = mx(c, foam, fa * 0.45 * SUN[i] * (id === 5 ? 1 : 0.4)); }
    else {
      su = SUN[i]; mo = MOON[i];
      if (id === 7 || id === 9 || id === 10 || id === 12) { if (id !== 10) { v = Math.max(gl * (0.25 + su * 1.1), wu * (1 - gl) * 1.05, ml * (0.42 + mo * 0.8), wn * (1 - ml) * 0.8, wd); if (id === 12) v *= 0.9; if (v < 1) c = mx(P.fsh, c, v); } if (gl * su > 0.1) c = mx(c, wm, gl * su * 0.35); if (ed) c = mx(gl > 0.3 && su > 0.3 ? mx(kc, low, su) : mx(kc, c, ml * mo * 0.4), P.md, 0.35 * wu); }
      else if (id > 3 && id < 7 || id === 27) { v = gl * su * (id === 5 ? 1.15 : id === 6 ? 0.8 : 0.5); if (v > 0.01) c = mx(c, wm, Math.min(0.92, v)); v = ml * mo * (id === 5 ? 0.6 : id === 6 ? 0.35 : 0.12) + fa * su * (id === 5 ? 0.6 : 0.25); if (v > 0.01) c = mx(c, foam, v); if (ed) c = mx(kc, gl > 0.1 ? low : foam, Math.min(0.9, gl * su * 1.2 + ml * mo * 0.5 + fa * su)); if (gw > 0.02 && id === 5) c = mx(c, low, gw * 0.35 * sm(y, 50, 20)); }
      else if (ed) c = kc;
      else if (id < 3 && ml > 0.02 && x > 50) c = mx(c, foam, ml * 0.2);
    }
    fb[n] = c[0]; fb[n + 1] = c[1]; fb[n + 2] = c[2];
  }
  roads(gl, ml); if (w[10] > 0.03) mirror(w[10]);
}
function roads(gl, ml) {
  var y, x, u, id, i, v;
  /* roads of light on the water under the sun and the moon; quiet glints by day */
  if (gl > 0.05 && s.sun[1] < 56) for (y = 47; y < 63; y++) { u = 7 - (y - 47) * 0.05 + 2.4 * Math.sin(y * 2.1 + t * 1.1); if (y % 2) u *= 0.5; for (x = rn(SX - u + Math.sin(y * 1.7 + t * 0.8)); x < SX + u; x++) { id = R[y * W + x]; if (id === 3 || id === 8) q(x, y, low, gl * (0.85 - (y - 47) * 0.035)); } }
  if (ml > 0.05) for (y = 48; y < 63; y += 2) { u = 5 + 2 * Math.sin(y * 1.9 + t); for (x = rn(MXX - u + Math.sin(y + t * 0.7) * 1.4); x < MXX + u; x++) { id = R[y * W + x]; if (id === 3 || id === 8) q(x, y, foam, ml * 0.6); } }
  v = 0.5 - 0.2 * g[4]; for (i = 0; i < 22; i++) { y = i < 9 ? 48 + i % 5 : 55 + i % 9; x = wrap(hs(i * 3.7) * 140 - t * (i < 9 ? 1.2 : 2.6), 140) - 8; u = (2 + 5 * hs(i * 1.9)) * (0.6 + 0.4 * Math.sin(t * 0.8 + i * 2)) * (i < 9 ? 0.7 : 1) * (1 + g[10]); if (u < 1) continue; for (id = 0; id < u; id++) if (x + id >= 0 && x + id < W && y < H) { var k = R[y * W + fl(x + id)]; if (k === 3) q(x + id, y, P.near, v * 0.7); else if (k === 8) q(x + id, y, P.md, v * (x < 51 ? 0.5 : 0.9)); } }
}
function mirror(a) { var y, x, u, c = mx(mx(foam, P.s2, 0.25), [255, 246, 214], s.fa * 0.7), id; for (y = 48; y < 63; y++) { u = 17 - Math.abs(y - 54) * 0.7 + 3 * Math.sin(y * 1.9 + t * 0.7); if (y % 3 === 2) continue; for (x = rn(76 - u + 2 * Math.sin(y * 2.7 + t * 0.5)); x < 76 + u * 0.8; x++) { id = R[y * W + x]; if (id === 3 || id === 8) q(x, y, c, a * (0.22 + 0.5 * s.fa) * (y % 3 ? 1 : 0.6)); } } }
function land(x, y, c, a) { x = fl(x); y = fl(y); if (x >= 0 && x < W && y >= 0 && y < H && (R[y * W + x] < 4 || R[y * W + x] === 27)) q(x, y, c, a); }
function shore() {
  var c = mx(mx(P.fuji, P.ink, 0.4), P.s3, by([0.05, 0, 0.05, 0.1, 0.9, 0.3, 0.55, 0.05, 0.25, 0.1, 0, 0.15])), sc = mx(c, P.snow, 0.85), x, y, i, a, j, jc, js, h;
  for (x = 22; x < 79; x++) { for (y = 48 - SHORE[x]; y < 49; y++) land(x, y, c); if (s.sn > 0.05 && hs(x * 1.7) < s.sn * 1.2) land(x, 48 - SHORE[x], sc); }
  s.lp = clamp(s.lp + dt * (T3 || g[4] + g[5] + g[6] + g[11] + g[8] > 0.5 ? 0.14 : -0.2), 0, 1); a = s.lp * (wu + wn) * (1 - 0.75 * w[4]);
  if (a > 0.02) for (i = 0; i < 6; i++) { x = [45, 49, 53, 61, 66, 75][i]; y = i % 2 ? 46 : 47; land(x, y, [255, 208, 110], a); land(x + 1, y, [255, 208, 110], a); land(x, 49, [255, 170, 90], a * 0.5); }
  /* a far junk under a square sail; in a blow it runs with only a rag of it up */
  s.junk += dt * 0.16; if (s.junk > 134) s.junk = 60; if (s.jsl === undefined) s.jsl = pg === 11 || pg === 2 ? 0.45 : 1; go('jsl', pg === 11 || pg === 2 ? 0.45 : 1, 0.12); x = rn(s.junk); a = by([0, 0, 0, 0.1, 0.8, 0.35, 0.6, 0.05, 0.35, 0.15, 0.05, 0.3]); jc = mx(mx(ik, P.fuji, 0.3), P.s4, a); js = mx(mx([250, 244, 228], ik, dark * 0.7), P.s4, a); h = 47 - (g[11] + g[2] > 0.5 && Math.sin(t * 1.1) > 0 ? 1 : 0);
  for (y = h - 9; y < h; y++) land(x + 4, y, jc); for (i = 0; i < rn(7 * s.jsl); i++) for (j = 0; j < (i > 4 ? 6 : 7); j++) land(x + 1 + j, h - 2 - i, j > 4 ? mx(js, jc, 0.3) : js); for (j = 0; j < 9; j++) { land(x + j, h, jc); if (j && j < 8) land(x + j, h + 1, jc); if (j < 2 || j > 7) land(x + j, h - 1, jc); }
}
/* the lantern's light: on its own stone, the needles above it and the wet rock below */
function lamp() {
  var a = s.lp * (0.94 + 0.06 * Math.sin(t * 2.3)), n = wn + wu * 0.7 + wd * 0.25, x, y; if (a < 0.03) return;
  glo(LX + 4, LY + 5, 19, [255, 150, 60], a * n * (0.36 + 0.3 * FOG - 0.12 * g[11])); glo(LX + 4, LY + 5, 8, [255, 190, 90], a * n * 0.16); bar(LX + 3, LY + 5, 3, 2, mx([255, 226, 140], [255, 255, 220], 0.4 * n), a);
  if (n > 0.3) for (x = 20; x < 46; x++) for (y = 20; y < 30; y++) if (R[y * W + x] === 18) q(x, y, [255, 170, 90], a * n * 0.3 * (1 - (x - 18) / 30));
}
/* water streaming off the ledges in thin broken runs */
function runs() {
  var i, j, L, a, y, x, n = s.wet, ic = s.ice; if (n < 0.04) return;
  for (i = 0; i < RUN.length; i++) { L = RUN[i]; a = clamp(n * 1.6 - i * 0.09, 0, 1) * (1 - 0.6 * ic); if (a < 0.05) continue; for (y = L[1]; y < L[2] && y < sea(L[0]); y++) { x = L[0] + (y - L[1] > 5 ? 1 : 0); if (R[y * W + x] < 13 || R[y * W + x] > 15) continue; j = fl(y - t * (15 + i * 2) + i * 5); if (wrap(j, 7) < 4 + 2 * r[6]) q(x, y, foam, a * 0.9); if (r[6] > 0.3 && wrap(j + 2, 6) < 4) q(x - 1, y, mx(foam, P.fsh, 0.5), a * r[6]); } if (a > 0.5) { y = sea(L[0]); q(L[0] - 1, y, foam, 0.7 * a); q(L[0] + 2, y, foam, 0.7 * a); } }
}
function face(u, f) { var a0 = s.inn[Math.min(s.inn.length - 1, rn(8 + f * (s.inn.length - 9)))]; return [lerp(a0[0], lerp(s.cr[0], 150, Math.pow(f, 0.8)), u), lerp(a0[1], lerp(s.cr[1] + 3, 70, f), u)]; }
function onwave(x, y) { x = rn(x); y = rn(y); if (x < 0 || x >= W || y < 0 || y >= H) return false; x = R[y * W + x]; return x > 3 && x < 7; }
function onsea(x, y) { x = rn(x); y = rn(y); return x >= 0 && x < W && y >= 0 && y < H && R[y * W + x] > 7 && R[y * W + x] < 13; }
/* what floats: grey pans of slush and white hail ride the drawn water up the face of the wave */
function afloat() {
  var a = s.ice, c1, c2, i, j, X, y, x, m, rr;
  if (a > 0.1) { c1 = mx(foam, P.md, 0.16); c2 = mx(foam, P.md, 0.48); for (i = 0; i < 26; i++) { rr = (1.8 + hs(i * 3) * 2.4) * sm(a, hs(i) * 0.5, hs(i) * 0.5 + 0.4); if (rr < 0.7) continue; X = wrap(hs(i * 7) * 150 - t * 1.6, 146) - 6; y = sea(X) + 2 + hs(i * 5) * 7; for (j = -1; j <= 1; j++) for (m = -rr + Math.abs(j); m <= rr - Math.abs(j); m++) if (onsea(X + m, y + j)) q(rn(X + m), rn(y + j), j > 0 ? c2 : c1, X < 51 && y > 56 ? 0.6 : 0.95); }
    for (i = 0; i < 20; i++) { X = face((i * 0.618 + s.fl * 0.2) % 1, hs(i * 9) * 0.9); rr = (1.4 + hs(i * 3) * 2) * sm(a, 0.1, 0.8); for (j = 0; j < 2; j++) for (m = -rn(rr) + j; m <= rr - j; m++) if (onwave(X[0] + m, X[1] + j)) q(rn(X[0] + m), rn(X[1] + j), j ? c2 : c1, 0.95); } }
  if (s.pile > 0.05) for (i = 0; i < 60; i++) { if (hs(i * 2.2) > s.pile) continue; if (i % 2) { x = hs(i * 7) * 128; y = sea(x) + 1.5 + hs(i * 5) * 8; if (onsea(x, y)) bar(x, y, 2, 1, foam, x < 51 && y > 56 ? 0.5 : 0.95); } else { X = face((i * 0.618 + s.fl * 0.2) % 1, hs(i * 9)); if (onwave(X[0], X[1])) bar(X[0], X[1], 2, 1, foam); } }
}
/* wind on the water: whitecaps, and the crest torn off in long plumes */
function chop() {
  var a = Math.max(g[2], g[11]), i, x, y, u, f, m;
  if (a > 0.05) for (i = 0; i < 18; i++) { u = (t * 0.45 + hs(i) * 9) % 1; f = fl(t * 0.45 + hs(i) * 9); x = 40 + hs(i * 3.3 + f) * 84 + u * 7; y = i % 3 ? sea(x) + 1 + hs(i + f * 2) * 6 : 49 + hs(i + f) * 3; f = Math.sin(u * PI) * a * (i % 3 ? 5 : 2.5); if (f < 0.6 || !onsea(x, y) && i % 3) continue; if (i % 3 === 0 && R[rn(y) * W + clamp(rn(x), 0, 127)] !== 3) continue; bar(x - f, y, f * 2, 1, foam, 0.95); if (f > 2.5) bar(x - f * 0.7, y - 1, f, 1, foam, 0.95); }
  a = E.s * sm(s.F, 0.3, 0.9) * (1 - sm(p, 0.64, 0.7)); if (a > 0.03 && s.out) for (i = 0; i < 52; i++) { u = (t * (0.5 + hs(i) * 0.25) + hs(i * 5)) % 1; m = s.out[clamp(9 + fl(hs(i * 3.7) * 23), 0, s.m - 1)]; x = m[0] + u * 34; y = m[1] - 1 - u * (5 + hs(i * 7) * 9) + u * u * 6; f = Math.min(1, (1 - u) * 1.5) * a; bar(x, y, 3 + fl(u * 7), u < 0.45 ? 2 : 1, mx(foam, low, 0.35 * sunV), f * 0.9); }
  /* the lip sheds drops while it hangs */
  a = clamp((s.K - 0.2) * 2, 0, 1); if (a > 0.05 && s.out) { m = s.out[s.m - 1]; for (i = 0; i < 9; i++) { u = (s.fl * 1.9 + i / 9 + hs(i) * 0.1) % 1; bar(m[0] + 8 - hs(i * 3) * 8 - u * (4 + hs(i * 5) * 7), m[1] - 4 + hs(i * 9) * 6 + u * u * 24, i % 3 ? 1 : 2, i % 3 ? 1 : 2, foam, a * (1 - u * 0.6)); } }
}
/* torn drops flung clear of the fall and of the rock */
function drift() {
  var T = s.burst, A = s.ba, i, u, x, y, wx = 14 * E.s + 3 * g[11]; if (T < 2.6 && A > 0.32) for (i = 0; i < 34; i++) { u = T - hs(i * 1.7) * 0.6; if (u <= 0) continue; y = 50 - (18 + hs(i * 6.3) * 24) * Math.sqrt(A) * u + 17 * u * u; x = hx + hs(i) * 46 - 6 + ((hs(i * 4.1) - 0.62) * 22 + wx) * u; if (y > sea(x)) continue; bar(x, y, 1 + i % 2, 1 + (i % 3 ? 1 : 0), foam); }
  T = s.hit; A = s.ha; if (T < 2.6 && A > 0.25) for (i = 0; i < 26; i++) { u = T - hs(i * 2.3) * 0.5; if (u <= 0) continue; y = 46 - (20 + hs(i * 5.3) * 24) * Math.sqrt(A) * u + 18 * u * u; x = 36 + hs(i * 3) * 12 + ((hs(i * 7.1) - 0.6) * 24 + wx) * u; if (y > (TOP[clamp(rn(x), 0, 43)] || sea(x))) continue; bar(x, y, 1 + (i % 4 === 0 ? 1 : 0), 1 + i % 2, foam); }
}
/* snow the spray has shaken from the needles drops in lumps and gathers anew */
function shake() {
  var i, e, k; if (s.sn > 0.4 && s.hit > 0.5 && s.hit - dt <= 0.5 && s.pX) for (i = 0; i < 5; i++) if (i !== 1 && s.padsn[i] > 0.7) { s.padsn[i] = 0.15; for (k = 0; k < 4; k++) s.clump.push([s.pX[i][0] + 1 + k * 3 + hs(i + k), s.pX[i][1] - 2, hs(k * 3 + i) * 4, 2 + (k + i) % 2]); }
  for (i = 0; i < 5; i++) s.padsn[i] = Math.min(1, s.padsn[i] + dt * 0.1);
  for (i = s.clump.length - 1; i >= 0; i--) { e = s.clump[i]; e[2] += 34 * dt; e[1] += e[2] * dt; if (e[1] > (TOP[clamp(rn(e[0]), 0, 43)] || 99) && e[0] < 41 || e[1] > sea(e[0])) { s.clump.splice(i, 1); continue; } bar(e[0], e[1], e[3], 2, COL[25][20]); }
}
/* blue-green light in the grey night's water */
function glows() { var a = wn * w[3], i, u, x, y; if (a < 0.03) return; for (i = 0; i < 10; i++) { u = (t * 0.22 + hs(i)) % 1; x = 40 + hs(i * 3 + fl(t * 0.22 + hs(i))) * 84; y = sea(x) + 2 + hs(i * 5) * 5; if (onsea(x, y)) { bar(x - 2, y, 5, 1, low, a * Math.sin(u * PI)); glo(x, y, 6, low, 0.25 * a * Math.sin(u * PI)); } } if (s.burst < 3) glo(hx + 14, 50, 30, low, 0.3 * a * (1 - s.burst / 3)); }
/* cloud shadows and pools of sun or moonlight cross the bay and climb the wave */
function shadow() { var a = w[1] * (0.36 * wd + 0.3 * wn + 0.26 * wu), n, y, x, v; s.cs += dt * 7; if (a < 0.02) return; for (y = 26; y < H; y++) for (x = 0; x < W; x++) { n = y * W + x; if (R[n] < 3) continue; v = sm(Math.sin((x * 0.9 + (y - 46) * 1.6 - s.cs + 40) * 0.0561), -0.1, 0.28) * a; if (v < 0.01) continue; n *= 3; fb[n] *= 1 - v * 1.05; fb[n + 1] *= 1 - v * 0.95; fb[n + 2] *= 1 - v * 0.7; } }
/* fog lies in long sheets that slide past each other; heavy rain smokes off the water */
function mist() {
  var a = FOG, i, j, x, y, X, v, c; if (a > 0.02) { c = mx(P.s3, P.s4, 0.6); for (i = 0; i < 7; i++) { X = wrap(hs(i * 3) * 230 + t * (1.4 + i * 0.5), 230) - 90; y = [31, 35, 38, 41, 45, 49, 53][i]; for (j = 0; j < 6; j++) for (x = Math.max(0, fl(X)); x < Math.min(W, X + 90); x++) { v = Math.sin((x - X) / 90 * PI) * [0.3, 0.7, 1, 1, 0.7, 0.3][j] * a * 0.6; if (x < 46) v *= 0.4; q(x, y + j, c, v); } } }
  a = r[6]; if (a > 0.02) for (x = 0; x < W; x++) { y = 60; for (j = 12; j < 60; j++) if (R[j * W + x] > 3 && R[j * W + x] < 16) { y = j; break; } v = 1.4 + 1.2 * Math.sin(x * 0.5 + t * 2.1) * Math.sin(x * 0.23 - t); for (j = 0; j < v + 1; j++) q(x, y - j, foam, 0.42 * a * (1 - j / 4)); }
}
/* one drop at a time: whether it falls is settled when it leaves the cloud, so none stops in mid-air */
function drops(id, i, lap, qn) { var a = s.DF[id] || (s.DF[id] = []), e = a[i]; if (!e) e = a[i] = [lap, s.tk > 50 && hs(i * 5.3 + 2) < qn]; else if (e[0] !== lap) { e[0] = lap; e[1] = hs(i * 5.3 + 2 + lap * 0.7) < qn; } if (e[1]) s.LV[id] = s.n; return e[1]; }
function live(id, qn) { return qn > 0.01 || s.LV[id] >= s.n - 1; }
function surf(x) { x = rn(x); if (x > -1 && x < 41 && TOP[x]) return TOP[x]; if (x > 60 && x < W) for (var y = 8; y < 56; y++) if (R[y * W + x] > 3 && R[y * W + x] < 8) return y + 1; return sea(x) + 2 + hs(x * 1.3) * 6; }
function streak(id, i, n, v, span, len, sl, wide, off, col, al) { var u = t * v / span + (i * 0.618034) % 1, l = fl(u), y, x, j, e; if (!drops(id, i, l, n)) return; y = fl((u - l) * span) - len; x = fl(hs(i * 1.9 + l * 3.7) * wide - off + (y + len) * sl); e = 63 - (i * 7) % 12; if (y > e) return; for (j = 0; j < len; j++) q(x + fl(j * sl), y + j, col, al); }
function fall() {
  var pale = mx(foam, [255, 255, 255], 0.4 * wd), dk = mx(P.ink, P.dk, 0.4), i, j, u, l, x, y, n, v, a, X;
  if (live('rain', r[5])) for (i = 0; i < 84; i++) streak('rain', i, r[5], i % 3 ? 70 : 56, 84, 7, 0.3, 148, 20, i % 3 ? pale : dk, i % 3 ? 0.7 : 0.45);
  if (live('pour', r[6])) for (i = 0; i < 120; i++) streak('pour', i, r[6], i % 3 ? 104 : 84, 90, i % 3 ? 12 : 9, 0, W, 0, i % 3 ? pale : dk, i % 3 ? 0.6 : 0.38);
  if (live('gale', r[11])) for (i = 0; i < 100; i++) streak('gale', i, r[11], i % 3 ? 92 : 76, 88, 9, 0.95, 210, 82, i % 3 ? pale : dk, i % 3 ? 0.62 : 0.45);
  /* rings on the flat water, white pocks on the slope of the wave */
  n = r[5] * 12; if (n > 0.5) for (i = 0; i < n; i++) { u = (t * 0.9 + i * 0.618) % 1; l = fl(t * 0.9 + i * 0.618); x = hs(i * 3 + l) * 124; y = sea(x) + 2 + hs(i + l * 1.7) * 7; v = 1 + u * 4; for (j = 0; j < 14; j++) if (onsea(x + Math.cos(j * 0.449) * v, y + Math.sin(j * 0.449) * v * 0.36)) q(x + Math.cos(j * 0.449) * v, y + Math.sin(j * 0.449) * v * 0.36, foam, (x < 51 ? 0.45 : 0.75) * (1 - u)); }
  n = Math.max(r[5] * 34, r[6] * 46, r[11] * 14); if (n > 0.5) for (i = 0; i < n; i++) { u = (t * 1.5 + i * 0.618) % 1; l = fl(t * 1.5 + i * 0.618); X = face(hs(i * 3.1 + l), hs(i * 1.3 + l * 1.7)); if (u > 0.6 || !onwave(X[0], X[1])) continue; v = u < 0.3 ? 1 : 2; q(rn(X[0]) - v, rn(X[1]) - (v > 1 ? 1 : 0), foam, 0.85); q(rn(X[0]) + v, rn(X[1]) - (v > 1 ? 1 : 0), foam, 0.85); q(rn(X[0]), rn(X[1]) + 1, foam, 0.6); }
  n = Math.max(r[6] * 40, r[11] * 12); if (n > 0.5) for (i = 0; i < n; i++) { u = (t * 1.7 + i * 0.618) % 1; l = fl(t * 1.7 + i * 0.618); x = rn(hs(i * 3 + l) * 126); y = i % 5 === 0 && x < 40 ? TOP[x] : rn(sea(x) + 1 + hs(i + l * 1.7) * 8); if (u > 0.7) continue; v = u < 0.35 ? 1 : 2; a = x < 51 && y > 54 ? 0.45 : 0.9; q(x - v, y - v, foam, a); q(x + v, y - v, foam, a); q(x, y - (u < 0.35 ? 2 : 3), foam, a); if (i % 5) bar(x - 1, y, 3, 1, foam, a * 0.7); }
  /* hail: hard white balls that bounce where they strike */
  if (live('hail', r[7])) for (i = 0; i < 58; i++) { u = t * (0.95 + (i % 5) * 0.06) + (i * 0.618034) % 1; l = fl(u); if (!drops('hail', i, l, r[7])) continue; u -= l; x = hs(i * 12.9 + l * 78.2) * 134 - 6; y = surf(x + 5); v = 0.62; if (u < v) { a = -4 + (y + 4) * u / v; j = x + 5 * u / v; } else { u = (u - v) / (1 - v); a = y - 7 * 4 * u * (1 - u) * (0.6 + 0.6 * hs(i)); j = x + 5 + (hs(i * 3 + l) - 0.3) * 9 * u; } bar(j, a, 2, 2, pale); if (i % 4 === 0) q(j + 1, a + 1, P.fsh); }
  /* sleet: wet clots and short streaks together, driven a little aslant */
  if (live('sleet', r[8])) for (i = 0; i < 74; i++) { if (i % 2) { streak('sleet', i, r[8], 40, 84, 2, 0.5, 160, 32, pale, 0.9); } else streak('sleet', i, r[8], 54, 84, 4, 0.5, 160, 32, pale, 0.55); }
  if (live('snow', r[9])) for (i = 0; i < 84; i++) { v = 7 + i % 6; u = t * v / 74 + (i * 0.7549) % 1; l = fl(u); if (!drops('snow', i, l, r[9])) continue; y = (u - l) * 74 - 4; x = hs(i * 1.9 + l * 3.7) * 134 - 6 + Math.sin(t * 0.7 + i) * 2.4 + y * 0.06; if (y > 63 - (i * 7) % 12) continue; if (i % 5 < 2) bar(x, y, 2, 2, pale); else q(x, y, pale, 0.95); }
}
W3.add({ id: 'greatswell', name: 'Great Swell', how: 'One wave gathers, rears up over the picture, claws at the sky, falls with a wall of torn foam, runs in against a sea rock with a wind-laid pine and a stone lantern, and slides back while the next one rises. Every weather has a sea of its own: glassy swell, ragged wind sea, a crest alone in the fog, pocked slopes, slush and ice, storm giants. At dusk the sun sets inside the hollow of the wave; at night the moon silvers it or it glows by itself',
  ev: [{ id: 'gulls', mean: 900, dur: 14, ok: function (e) { return e.day && !e.storm && !e.rain; }, draw: function (e) { for (var i = 0; i < 4; i++) ebird(Math.round(-8 + e.p * 84 - i * 6), Math.round(30 - e.p * 24 + (i % 2) * 4), Math.floor(e.tt * 2 + i * 0.6) % 2, '#ffffff', 1); } }],
  draw: function (c, o) {
    begin(c, o); swell(); heavens();
    go('sn', pg === 9 ? 1 : 0, s.tk > 5 ? 0.09 : 0); go('ice', pg === 8 ? 1 : 0, s.tk > 5 ? 0.09 : 0); go('pile', pg === 7 ? 1 : 0, s.tk > 5 ? (pg === 7 ? 0.07 : 0.1) : 0);
    wave(); crash(); rock(); front(); leap(); paint(); shore(); runs(); afloat(); glows(); shadow(); chop(); drift(); shake(); lamp(); mist(); fall();
  } });
})(Math);
