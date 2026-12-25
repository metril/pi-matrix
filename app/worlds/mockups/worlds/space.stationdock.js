/* Station Dock: a space harbour seen from inside its open bay. Nobody is in sight: everything runs by itself.
   Fixed, near to far: the lift tower with the big yellow arm and three stacked boxes on the bay floor (right), the ribbed bay round the frame, the pier with its belt and two clamps,
   the ships, the great banded planet (left) with the sun going down behind its edge.
   One light: the sun stands above the planet's right shoulder by day, on the planet's edge at dusk, behind the planet at night. */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
/* sky far from the sun, middle, near the sun | planet band light, middle, dark, its cloud | light and shade on built things | rim of light ; day / dusk / night */
var PAL = [
  ['2468cc 4c9ce8 a4e0f8 d4f4dc 68ccc4 3894bc ffffff fff6e8 a4acd4 ffffff', '241c5c 6c3478 ff9c68 ffb478 a85480 4c3070 ffd8b0 e8b4a0 54407c ffd07c', '0c1448 1c3078 3868b8 4878b8 28509c 1c3478 7ca4d8 a4b4e8 3c4888 ffd498'],
  ['3c80e4 7cb8f8 d4f0fc 8cd8f0 48a4e0 3478c8 ffffff fffaf0 a0b0dc ffffff', '3c3470 a8648c ffc0a0 f0989c 9c5c94 543c7c ffe0c8 f0c0b8 5c4c84 ffdca0', '141c50 304484 6c84c8 5c80c4 385898 243c7c b4c8f4 acb8e4 404c88 ffdca8'],
  ['1c94b0 6cc8b8 ffe8a0 f4e8a4 a4c490 5c9c98 fffce0 fff4d8 b8a8b8 fff4b8', '602c4c c8503c ffc048 ffa850 b05448 602c50 ffd880 f0ac80 703c60 ffe078', '0c3450 1c6470 64ac98 5c9c8c 306c74 1c4860 a8d8bc b4bccc 3c5478 ffe0a0'],
  ['8c9cc4 a8b8d8 d4dcec e8ecf4 ccd4e4 a8b4d0 f4f6fa f0f0f4 9ca4c4 f8f8ff', '4c5078 84809c e0b49c ccaca4 9c8498 6c6484 e4c8b8 ccb0ac 5c5880 f8d0a8', '20284c 3c4c78 7484ac 7c8cb0 5c6c94 44547c 98a8c8 a0a8cc 404870 ffd8a4'],
  ['a4b8d4 c0d0e0 e4ecf0 d8e8ec b8d0dc 9cb8cc f4fafc f0f4f8 a0b0cc ffffff', '745c7c b08894 f4c094 e0ac90 b08494 846484 fcd8b4 e0bcac 74608c ffd89c', '284858 4c7484 84acac 7ca4a8 548090 3c6478 a4c8c8 a4bccc 446080 ffe0a0'],
  ['4870b4 6c98cc a8cce4 94bcdc 6c94c4 4c74ac c4dcf0 d8e0f0 7c8cc0 e8f4ff', '342c64 644c8c c884a0 a87098 6c4c84 483870 d8a8b8 b898b8 50447c ffbc98', '141c50 24387c 4c6cac 4c6ca8 34508c 243c74 7c98cc 8c98cc 343c7c ffd090'],
  ['2c7484 4c9c9c 8cc8bc 84bcb4 549490 3c7480 b4dcd4 c4dcd8 6c8ca4 d4fff0', '1c4458 40707c e8b890 a09890 547478 2c5064 d0c8b8 b0a8a8 445870 ffd490', '08343c 14545c 389088 3c847c 246064 184850 74b4a8 7ca4ac 2c5068 ffd894'],
  ['3c94dc 84ccf4 e4f8ff f0fcff a8dcf4 70b4e4 ffffff ffffff 9cb8e4 ffffff', '204878 5894b0 ffd4a0 e8c0a0 7c98ac 446890 fff0dc e0d0c8 506494 ffe4b0', '0c2c68 2464a8 70c0e8 78b8e0 4484bc 285c98 c8ecff b4d0f4 3c5c9c ffe4b8'],
  ['747490 9490ac c4bcc8 b8b4c4 9890a8 787890 d8d4dc d0ccd8 8480a0 f0e8f0', '403c58 746878 c89c8c a4888c 746880 504c68 c8b4b4 b0a0a8 545070 f0b890', '242840 444860 7c7c94 747890 545c78 3c4460 9ca0b4 9498b0 3c4060 ffc890'],
  ['7cace4 acd0f4 ecf6ff f0f6ff c4dcf4 98bce4 ffffff f8fbff a4b8e0 ffffff', '5c4c84 a884a8 ffc8bc f0b8b8 a484ac 70588c ffe4e0 ecccd0 645c94 ffe0b8', '243c78 4c70ac 98bce4 90b0dc 6484bc 44649c d0e4fc b4c8ec 445490 ffe4bc'],
  ['5c58c8 9484e4 f4c8ec d8b0e8 a084d4 7060b8 f4dcfc f0e0fc 9484cc fff0ff', '4c1c50 a03458 ff8458 e46c5c 903c5c 542450 ffb08c dc98a0 5c3470 ffc070', '1c1450 402c84 8458c0 6c4ca8 48348c 302468 a07cd8 a498e0 3c3480 ffd4a0'],
  ['543c84 84488c c4687c a86090 784c84 543c74 d08ca4 c8a0b4 685484 ffb0a0', '34204c 742c50 e05c44 b44c50 703450 442444 dc8068 c0888c 4c3460 ffa060', '180c38 3c1850 742c68 5c3070 40245c 2c1c4c 8c4c8c 8878ac 342c60 ffa878']
].map(function (r) { return r.map(function (s) { return s.split(' ').map(function (h) { return C('#' + h); }); }); });
/* paints: 1 white 2 cream rib 3 blue panel 4 deep panel 5 orange 6 navy 7 yellow 8 red 9 green 10 blue 11 teal 12 steel 13 window 14 pink 15 joint 16 rock 17 warm lamp 18 cool lamp 19 plum */
var MAT = ['#000000', '#fbfaff', '#f8f2ff', '#a8bcf0', '#7c90d8', '#ff8238', '#5464b0', '#ffca40', '#ff5860', '#4cd07c', '#44a4ff', '#2cc4bc', '#b8c0e0', '#68b8e8', '#f060b0', '#5c6aa8', '#b49cc0', '#ffb860', '#7cf0ff', '#8c5cc0'];
var NL = 20, V0X = 50, V0Y = 29, PX = 35, PY = 35, PR = 24, BAX = 78, BEL = 44, SHX = 113, SHY = 21, A1 = 26, A2 = 24;
var COVER = [0.34, 0.56, 0.3, 0.96, 0.6, 0.72, 0.88, 0.3, 0.8, 0.6, 0.36, 0.5], SV = [1, 1, 0.9, 0, 0, 0, 0, 1, 0, 0.55, 0.85, 0], VEIL = [0, 0, 0, 0.8, 0.5, 0.6, 0.8, 0, 0.85, 0.4, 0, 0], CYC = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1], AUR = [0.85, 0.6, 0.9, 0.25, 0.1, 0.3, 0.35, 0.8, 0.15, 0.4, 0.45, 1], TOOL = [0, 0, 0, 1, 2, 3, 0, 4, 5, 0, 0, 0], /* what the arm holds: 1 work lamp 2 fog lamp 3 wiper 4 roof plate 5 heater */ SHW = [0.7, 1, 0.5, 0, 0, 0, 0, 0.4, 0, 0.12, 0.3, 0], RAY = [1, 0.85, 1.05, 0.12, 0.55, 0.12, 0.12, 0.8, 0.05, 0.5, 0.7, 0], BEAM = [0.55, 0.55, 0.5, 0.75, 1.3, 0.8, 0.9, 0.5, 0.85, 0.7, 0.35, 0.3];
/* which ships call, scene by scene: 0 freighter, 1 liner, 2 tanker, 3 ore carrier */
var CALL = [[0, 1, 2], [1, 0, 3], [3, 0, 1], [2, 3, 0], [0, 1, 2], [1, 2, 0], [0, 3, 2], [2, 1, 0], [3, 2, 0], [1, 0, 2], [0, 2, 1], [0, 2, 3]];
var BOX = [[8, 7, 10], [9, 14], [11, 8, 7], [10, 5]];
function rgb3() { return [1e-7, 1e-7, 1e-7]; }
function val(L, w) { var s = 1e-9, i; for (i = 0; i < 12; i++) s += L[i] * w[i]; return s; }
function weigh(S, sc, dt) {
  var i, q, a = 0, b = 0, v = S.v, g = S.vg; for (i = 0; i < 12; i++) { q = i === sc ? 1 : -1; v[i] = clamp(v[i] + q * dt / 10, 0, 1); if (S.since > 4) g[i] = clamp(g[i] + q * dt / 12, 0, 1); S.w[i] = v[i] * v[i] * (3 - 2 * v[i]); S.wg[i] = g[i] * g[i] * (3 - 2 * g[i]); a += S.w[i]; b += S.wg[i]; }
  for (i = 0; i < 12; i++) { S.w[i] /= a || 1; S.wg[i] /= b || 1; }
}
function tone(S, n, w, o) { var r = 1e-7, g = 1e-7, b = 1e-7, i, j, c, m; for (i = 0; i < 12; i++) if (w[i] > 0.001) for (j = 0; j < 3; j++) if (S.dw[j] > 0.001) { c = PAL[i][j][n]; m = w[i] * S.dw[j]; r += c[0] * m; g += c[1] * m; b += c[2] * m; } o[0] = r; o[1] = g; o[2] = b; }

/* ---------- drawn things: paint number and how much light falls on each pixel by day (a), at dusk (b), at night (n) ---------- */
function spr(w, h) { return { w: w, h: h, m: new Uint8Array(w * h), a: new Float32Array(w * h), b: new Float32Array(w * h), n: new Float32Array(w * h) }; }
function put(s, x, y, m, a, b, n) { if (x < 0 || y < 0 || x >= s.w || y >= s.h) return; var i = y * s.w + x; s.m[i] = m; s.a[i] = a; s.b[i] = b === undefined ? a * 0.6 : b; s.n[i] = n === undefined ? 0.4 : n; }
function box(s, x, y, w, h, m, a, b, n) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) put(s, x + i, y + j, m, a, b, n); }
/* a rounded hull between two outlines: bright back, shaded belly */
function hull(s, x0, x1, ft, fb2, m) {
  var x, y, t, b, v; for (x = x0; x <= x1; x++) { t = MT.round(ft(x)); b = MT.round(fb2(x)); for (y = t; y <= b; y++) { v = (y - t + 0.5) / (b - t + 1); put(s, x, y, m, v < 0.2 ? 1.05 : v < 0.45 ? 0.86 : v < 0.7 ? 0.55 : v < 0.88 ? 0.24 : 0.05, v < 0.2 ? 0.95 : v < 0.5 ? 0.42 : v < 0.75 ? 0.2 : 0.05, v < 0.2 ? 0.45 : v < 0.6 ? 0.3 : v < 0.85 ? 0.62 : 0.85); } }
}
/* repaint a stripe, keep its light */
function dye(s, x, y, w, h, m, k) { for (var j = y; j < y + h; j++) for (var i = x; i < x + w; i++) { var q = j * s.w + i; if (i >= 0 && i < s.w && j >= 0 && j < s.h && s.m[q]) { s.m[q] = m; if (k) { s.a[q] = clamp(s.a[q] + k, 0, 1.2); s.n[q] = clamp(s.n[q] + k * 0.5, 0, 1.2); } } } }
function rims(s) { var x, y, i; for (y = 0; y < s.h; y++) for (x = 0; x < s.w; x++) { i = y * s.w + x; if (!s.m[i] || s.m[i] === 13 || s.m[i] > 16 && s.m[i] < 19) continue; if (!y || !s.m[i - s.w]) { s.b[i] = 1.55; s.a[i] = MT.max(s.a[i], 1.15); } else if (!x || !s.m[i - 1]) s.b[i] = 1.4; if (y === s.h - 1 || !s.m[i + s.w]) s.n[i] = MT.max(s.n[i], 0.9); } return s; }
function mkBox(m) { var s = spr(9, 7), x; box(s, 0, 0, 9, 7, m, 0.72, 0.4, 0.5); box(s, 0, 0, 9, 1, m, 1.25, 1.4, 0.7); for (x = 1; x < 9; x += 2) box(s, x, 2, 1, 4, m, 0.38, 0.18, 0.3); box(s, 0, 6, 9, 1, m, 0.15, 0.08, 0.5); box(s, 0, 1, 1, 5, m, 1, 1.35, 0.6); box(s, 3, 2, 3, 2, 1, 0.9, 0.6, 0.7); return s; }
/* a softer map: no crumbs when it is cut into flat tones */
function calm(m, n) { var i, x, y, o; for (i = 0; i < n; i++) { o = new Float32Array(m.length); for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) o[y * 256 + x] = (m[y * 256 + x] * 2 + m[y * 256 + (x + 1 & 255)] + m[y * 256 + (x + 255 & 255)] + m[(y + 1 & 63) * 256 + x] + m[(y + 63 & 63) * 256 + x]) / 6; m = o; } return m; }
function ships() {
  var L = [], s, i, x;
  /* the fat orange freighter: engine house, open deck with three boxes, a bulging bow */
  s = spr(52, 20); hull(s, 4, 50, function (x) { return x < 13 ? 5 : x < 42 ? 10 : 10 - 5 * MT.sin(MT.min(1, (x - 41) / 4) * 1.57) + (x > 46 ? (x - 46) * (x - 46) * 0.32 : 0); }, function (x) { return x < 8 ? 16 + (x - 4) * 0.5 : x < 44 ? 18 : 18 - (x - 43) * (x - 43) * 0.1; }, 5);
  dye(s, 4, 15, 47, 1, 1, 0.2); dye(s, 4, 16, 47, 4, 6); box(s, 4, 9, 8, 2, 1, 0.9, 0.5, 0.5); box(s, 6, 2, 5, 3, 1, 0.95, 0.5, 0.4); box(s, 7, 3, 4, 1, 13, 1); box(s, 9, 0, 1, 2, 12, 0.8); box(s, 13, 10, 29, 1, 12, 1, 1, 0.6); box(s, 0, 7, 4, 4, 15, 0.5, 0.9, 0.4); box(s, 0, 12, 4, 4, 15, 0.3, 0.7, 0.5); box(s, 0, 7, 4, 1, 12, 1, 1.3); box(s, 0, 12, 4, 1, 12, 0.8, 1.2);
  for (i = 0; i < 3; i++) box(s, 43 + i * 2, 9, 1, 2, 13, 1); box(s, 47, 13, 2, 1, 17, 1); for (x = 15; x < 41; x += 6) box(s, x, 13, 2, 1, 17, 1);
  L.push({ s: rims(s), sl: [[14, 3], [23, 3], [32, 3]], hx: 17, ey: 11 });
  /* the slim white liner: two rows of windows, a red fin, a pointed nose, an open hold at the tail */
  s = spr(60, 16); hull(s, 3, 59, function (x) { return x < 24 ? 9 : x < 30 ? 9 - (x - 23) * 0.8 : x < 46 ? 4 : 4 + (x - 45) * (x - 45) * 0.038; }, function (x) { return x < 10 ? 11 + (x - 3) * 0.4 : x < 40 ? 14 : 14 - (x - 39) * (x - 39) * 0.0085; }, 1);
  dye(s, 3, 12, 57, 1, 8); dye(s, 3, 13, 54, 3, 4); for (x = 27; x < 53; x += 3) { box(s, x, 7, 2, 1, 13, 1); if (x < 50) box(s, x - 1, 10, 2, 1, 13, 1); } box(s, 53, 7, 4, 1, 13, 1); box(s, 4, 1, 3, 1, 8, 1); box(s, 4, 2, 4, 2, 8, 0.8); box(s, 4, 4, 5, 2, 8, 0.7); box(s, 4, 6, 6, 3, 8, 0.6); box(s, 0, 9, 3, 3, 15, 0.5, 0.8, 0.5); box(s, 0, 9, 3, 1, 12, 1, 1.3);
  L.push({ s: rims(s), sl: [[11, 2], [21, 2]], hx: 16, ey: 10 });
  /* the teal tanker: a low hull, two long white tanks lying on it, the bridge at the bow */
  s = spr(56, 20); hull(s, 4, 54, function (x) { return x < 46 ? 12 : x < 52 ? 6 : 7 + (x - 51) * 1.4; }, function (x) { return x < 9 ? 15 + (x - 4) * 0.6 : x < 46 ? 18 : 18 - (x - 45) * (x - 45) * 0.06; }, 11);
  hull(s, 25, 45, function (x) { return x < 27 ? 7 - (x - 25) : x > 43 ? 5 + (x - 43) : 5; }, function (x) { return 12; }, 1); dye(s, 34, 4, 2, 9, 11); dye(s, 28, 4, 1, 9, 12); dye(s, 41, 4, 1, 9, 12); dye(s, 4, 17, 50, 3, 6); box(s, 48, 8, 5, 2, 13, 1); box(s, 4, 14, 40, 1, 7, 0.9); box(s, 5, 5, 3, 7, 11, 0.7); box(s, 5, 5, 3, 1, 1, 1.1); box(s, 0, 11, 4, 5, 15, 0.45, 0.8, 0.5); box(s, 0, 11, 4, 1, 12, 1, 1.3);
  L.push({ s: rims(s), sl: [[9, 5]], hx: 17, ey: 13 });
  /* the plum ore carrier: a blunt box of a ship, an open tub heaped with glittering ore */
  s = spr(54, 20); hull(s, 4, 52, function (x) { return x < 15 ? 4 : x < 45 ? 11 : 7 + (x > 48 ? (x - 48) * 0.8 : 0); }, function (x) { return x < 48 ? 18 : 18 - (x - 47) * 0.9; }, 19);
  for (x = 28; x < 45; x++) { i = 8 + MT.round(MT.abs(x - 35) * 0.28 + 1.4 * hsh(x * 2.3)); box(s, x, i, 1, 11 - i, 18, 0.5 + 0.5 * hsh(x), 0.4, 0.2); } for (x = 27; x < 46; x += 6) box(s, x, 11, 1, 6, 7, 0.7); box(s, 4, 8, 11, 1, 7, 1); box(s, 7, 5, 7, 2, 13, 1); box(s, 0, 7, 4, 3, 15, 0.5, 0.9); box(s, 0, 12, 4, 4, 15, 0.3, 0.7); box(s, 0, 7, 4, 1, 12, 1, 1.3); box(s, 48, 10, 3, 1, 17, 1); dye(s, 4, 16, 48, 3, 6);
  for (i = 0; i < s.m.length; i++) if (s.m[i] === 18) s.m[i] = 14;
  L.push({ s: rims(s), sl: [[17, 4]], hx: 17, ey: 11 });
  return L;
}
/* small craft, all heading left: a yellow tug, a teal tug, and the long far cruiser that crosses the sun */
function smalls() {
  var o = {}, s = spr(11, 8); hull(s, 1, 8, function (x) { return x < 3 ? 4 - x * 0.7 : 1.6; }, function (x) { return x < 3 ? 5 + x * 0.4 : 6; }, 7); box(s, 1, 3, 3, 2, 13, 1); dye(s, 1, 5, 8, 1, 6); box(s, 9, 3, 2, 3, 15, 0.6); box(s, 5, 0, 2, 1, 5, 1); o.y = rims(s);
  s = spr(11, 7); hull(s, 1, 8, function (x) { return x < 2 ? 2 : 1; }, function (x) { return 5; }, 11); box(s, 1, 2, 2, 2, 13, 1); dye(s, 1, 4, 8, 1, 1); box(s, 9, 2, 2, 3, 15, 0.6); o.t = rims(s);
  s = spr(64, 12); hull(s, 0, 60, function (x) { return x < 24 ? 7.4 - x * 0.12 : x < 42 ? 4.4 : x < 46 ? 4.4 - (x - 41) * 0.7 : 1.5 + (x > 56 ? (x - 56) * 1.2 : 0); }, function (x) { return x < 24 ? 8 + x * 0.09 : x < 50 ? 10 : 10 - (x - 49) * 0.25; }, 4); for (var x = 8; x < 58; x += 4) box(s, x, 7, 2, 1, 13, 1); o.c = rims(s); return o;
}

/* ---------- the fixed place, once ---------- */
function build(S) {
  var x, y, i, j, d, s, lo, hi, q, c, sn, F = S.st = spr(W, H), n = W * H;
  S.pl = calm(tile(77, 5, 5), 2); S.cn = calm(tile(58, 6, 8), 3); S.oc = tile(23, 2, 7); S.fi = tile(91, 12, 13); S.star = mkStars(70, 62, 33); S.sh = ships(); S.sm = smalls(); S.rk = mkRock(12, 0.9); S.bs = {}; [5, 7, 8, 9, 10, 11, 14].forEach(function (m) { S.bs[m] = mkBox(m); });
  /* the bay: a long rounded tunnel, every pixel knows how near it is and where on the round it lies */
  function out(x, y, s) { var X = (x - V0X) / s + V0X - 57, Y = (y - V0Y) / s + V0Y - 31; return MT.pow(MT.abs(X) / 51, 2.7) + MT.pow(MT.abs(Y) / 28.5, 2.7); }
  S.open = new Uint8Array(n);
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) {
    if (out(x, y, 1) < 1) { S.open[y * W + x] = 1; continue; } lo = 1; hi = 3; for (j = 0; j < 14; j++) { s = (lo + hi) / 2; if (out(x, y, s) > 1) lo = s; else hi = s; }
    d = MT.log(lo) * 4.6; c = MT.atan2((y - 31) / 28, (x - 57) / 50); sn = MT.sin(c); q = (d - 0.42) / 0.95; i = q - MT.floor(q);
    var up = 0.58 + 0.34 * sn, du = 0.16 + 0.62 * clamp(MT.cos(c) * 1.2 + 0.2 * sn, 0, 1), ni = 0.34 + 0.16 * sn;
    if (d < 0.42) put(F, x, y, d < 0.14 ? 1 : 5, up + 0.3, du + 0.6, 0.75); else if (i < 0.46) put(F, x, y, 2, up + (i < 0.14 ? 0.35 : 0.1), du + (i < 0.14 ? 0.5 : 0.1), ni + (i < 0.14 ? 0.35 : 0.15)); else put(F, x, y, i < 0.56 ? 6 : 3, up - (i < 0.56 ? 0.1 : 0.22), du - 0.08, ni - 0.08);
    j = c * 9 / PI; if (d > 0.42 && i >= 0.56 && MT.abs(j - MT.round(j)) < 0.09) put(F, x, y, 4, up - 0.2, du - 0.1, ni - 0.1);
  }
  function R(x, y, w, h, m, a, b, n) { box(F, x, y, w, h, m, a, b, n); }
  /* the pier: a long plate held by a truss, with a belt on it and lamps under it */
  R(52, 46, 58, 1, 1, 1.2, 1.4, 0.8); R(52, 47, 58, 2, 12, 0.7, 0.5, 0.5); R(52, 49, 58, 1, 5, 0.8, 0.6, 0.6); R(53, 50, 57, 1, 6, 0.4, 0.2, 0.3); for (x = 60; x < 108; x += 12) { R(x, 51, 3, 1, 4, 0.6, 0.4, 0.5); R(x + 1, 52, 1, 1, 4, 0.5, 0.4, 0.4); } R(50, 45, 3, 6, 7, 0.9, 1.35, 0.7); R(50, 45, 3, 1, 7, 1.3, 1.6, 0.9);
  for (x = 60; x < 108; x += 12) R(x, 53, 3, 1, 17, 1);
  /* a lamp mast at the pier's end */
  R(53, 39, 1, 7, 12, 0.8, 1.3, 0.5); R(52, 37, 3, 2, 17, 1);
  /* the tower: rounded shaft, glass lift, hatch for the boxes, the arm's shoulder */
  for (x = 107; x < W; x++) { d = (x - 107) / 21; q = d < 0.12 ? 1.05 : d < 0.4 ? 0.9 : d < 0.7 ? 0.66 : 0.4; for (y = 10; y < H; y++) put(F, x, y, 1, q, d < 0.08 ? 1.6 : d < 0.25 ? 1.1 : d < 0.5 ? 0.55 : 0.18, d < 0.3 ? 0.62 : 0.4); }
  R(105, 9, 23, 1, 1, 1.3, 1.5, 0.8); R(105, 10, 23, 2, 5, 0.9, 0.7, 0.6); R(107, 12, 21, 1, 4, 0.4, 0.2, 0.3); R(107, 32, 21, 1, 4, 0.5, 0.3, 0.3); R(107, 33, 21, 1, 5, 0.9, 0.8, 0.6); R(107, 55, 21, 1, 4, 0.5, 0.3, 0.3);
  R(118, 14, 8, 41, 3, 0.3, 0.2, 0.2); for (y = 17; y < 55; y += 5) R(118, y, 8, 1, 4, 0.4, 0.2, 0.25); R(117, 13, 1, 43, 12, 0.9, 0.7, 0.6); R(126, 13, 1, 43, 12, 0.5, 0.3, 0.4);
  R(106, 37, 9, 10, 5, 0.95, 1, 0.7); R(107, 38, 8, 8, 6, 0.1, 0.05, 0.15); R(106, 36, 10, 1, 1, 1.2, 1.4, 0.7); R(109, 50, 5, 3, 13, 1); R(109, 58, 5, 2, 13, 1); R(109, 28, 5, 2, 13, 1);
  for (y = 14; y < 29; y++) for (x = 106; x < 118; x++) if ((x - 112) * (x - 112) + (y - 21) * (y - 21) < 34) put(F, x, y, 4, 0.5, 0.4, 0.4);
  /* three boxes stored on the bay floor */
  [[86, 56, 10], [96, 56, 7], [91, 49, 8]].forEach(function (p, k) { if (k > 1) return; var b = S.bs[p[2]], x, y; for (y = 0; y < 7; y++) for (x = 0; x < 9; x++) put(F, p[0] + x, p[1] + y, p[2] === 7 ? b.m[y * 9 + x] : b.m[y * 9 + x], b.a[y * 9 + x], b.b[y * 9 + x] * 0.8, b.n[y * 9 + x]); });
  /* one list for the painter; what catches snow, what drips */
  S.si = []; S.sd = []; S.top = []; S.und = []; for (i = 0; i < n; i++) if (F.m[i]) { x = i % W; y = i / W | 0; S.si.push(i); d = MT.sqrt((x - 46) * (x - 46) + (y - 37) * (y - 37) * 1.5); S.sd.push(MT.max(0, 1 - d / 78) * (S.open[i] ? 1 : 0.8)); if (y > 8 && x < 126 && F.m[i] !== 6 && F.m[i] !== 13 && (!F.m[i - W] || y === 46 && x < 106 && x > 53 || y === 36 && x > 105 && x < 116 || y === 9 && x > 104 || y === 56 && x > 85 && x < 105)) S.top.push(i); if (y < H - 1 && !F.m[i + W] && x > 6 && x < 107 && F.m[i] !== 17 && (y < 16 || y === 50)) S.und.push(i); }
  S.si = Int32Array.from(S.si); S.sd = Float32Array.from(S.sd);
  /* lamps along the ribs, in the order in which they light up one after the other */
  S.la = []; for (i = 0; i < 26; i++) { c = PI * (0.62 + i * 0.0705); lo = 0; hi = 90; for (j = 0; j < 16; j++) { s = (lo + hi) / 2; x = 57 + MT.cos(c) * s; y = 31 + MT.sin(c) * s; if (out(x, y, 1) < 1.04) lo = s; else hi = s; } x = MT.round(57 + MT.cos(c) * lo); y = MT.round(31 + MT.sin(c) * lo); if (x >= 0 && y >= 0 && x < 105 && y < H) S.la.push([x, y, i]); }
  /* the planet: the ball's normals, map place, cover of the edge pixels; the thin air round it */
  S.pi = []; S.pn = []; S.pu = []; S.pv = []; S.rm = []; S.pc = []; S.pq = []; S.at = []; S.pa = []; S.cy = []; S.sp = []; var ct = MT.cos(0.24), st = MT.sin(0.24), cT = MT.cos(0.34), sT = MT.sin(0.34), X, Y, Z, e, a;
  for (y = 0; y < H; y++) for (x = 0; x < 86; x++) { X = (x - PX) / PR; Y = (y - PY) / PR; d = MT.sqrt(X * X + Y * Y); if (d < 1 + 0.5 / PR) { e = MT.min(0.999, d); Z = MT.sqrt(1 - e * e); var xx = X * ct + Y * st, yy = -(X * st * cT - Y * ct * cT - Z * sT), zz = X * st * sT - Y * ct * sT + Z * cT; /* the pole leans away: every band is an arc that follows the ball */ S.pi.push(y * W + x); S.pn.push(X, Y, Z); S.pu.push(MT.atan2(xx, zz) / TAU * 256 + 256); S.pv.push(MT.asin(clamp(yy, -1, 1)) / PI * 60 + 32); S.pc.push(clamp((1 - d) * PR + 0.5, 0, 1)); S.pq.push(clamp((1 - yy * yy) * 2.2 - 0.25, 0, 1));
      a = MT.asin(clamp(-yy, -1, 1)) - 0.74; q = MT.atan2(xx, zz); S.pa.push((a < 0 ? MT.exp(-a * a / 0.005) : MT.max(MT.exp(-a * a / 0.007), 0.55 * MT.exp(-a / 0.13))) * smooth01(q, -1.5, -0.7) * (1 - smooth01(q, 0.7, 1.4)));
      X = (x - 35.5) / 9.5; Y = (y - 35.5) / 8.2; q = MT.sqrt(X * X + Y * Y); a = MT.atan2(Y, X); S.cy.push(q, a); }
    else if (d < 1.28) S.at.push([y * W + x, (d - 1) * PR, X / d, Y / d]); a = 1 - MT.abs((d - 1) * PR + 0.1) / 1.05; if (a > 0) S.rm.push([y * W + x, MT.min(1, a * 1.5), (x - PX) / PR / d, (y - PY) / PR / d]); }
  ['pn', 'pu', 'pv', 'pc', 'pq', 'pa', 'cy'].forEach(function (k) { S[k] = Float32Array.from(S[k]); }); S.pi = Int32Array.from(S.pi);
  /* long light through the bay at dusk: fans of light from the sun on the planet's edge */
  S.ry = new Float32Array(n); for (y = 0; y < H; y++) for (x = 0; x < W; x++) { X = x - 54; Y = y - 20; d = MT.sqrt(X * X + Y * Y); a = MT.atan2(Y, X); q = 0.5 + 0.5 * MT.sin(a * 9 + 1.1 * MT.sin(a * 4 + 1)); S.ry[y * W + x] = (X > 0 ? 1 : MT.max(0, 1 + X / 9)) * smooth01(q, 0.35, 0.8) * smooth01(d, 5, 16) * MT.max(0, 1 - d / 95) * (a > -0.9 ? 1 : 0.35) * (x > 98 && y < 10 ? 0.5 : 1); }
}
/* ---------- painters: small, one job each ---------- */
function lutFill(S, hl, hd, ed, lamp, fro, snow) {
  var m, l, k, r, g, b, L = S.lut, i = 0, c, a = S.warm; for (m = 0; m < MAT.length; m++) { c = C(MAT[m]); for (l = 0; l < NL; l++, i += 3) { k = l / 10; S.lift0 = S.lf0 * (l < 9 ? 1 - l / 9 : 0) + S.lf0 * 0.12; if (k <= 1) { r = hd[0] + (hl[0] - hd[0]) * k; g = hd[1] + (hl[1] - hd[1]) * k; b = hd[2] + (hl[2] - hd[2]) * k; } else { k = (k - 1) / 0.6; if (k > 1) k = 1; r = hl[0] + (ed[0] - hl[0]) * k; g = hl[1] + (ed[1] - hl[1]) * k; b = hl[2] + (ed[2] - hl[2]) * k; }
    k = l > 10 ? (l - 10) * 0.075 : 0; r = r * (c[0] + (255 - c[0]) * k) / 255; g = g * (c[1] + (255 - c[1]) * k) / 255; b = b * (c[2] + (255 - c[2]) * k) / 255;
    if (S.lift0 > 0.01 && m < 17 && m !== 13) { k = S.lift0; r += (S.lsh[0] - r) * k; g += (S.lsh[1] - g) * k; b += (S.lsh[2] - b) * k; }
    if (m === 2 && snow > 0.01) { k = snow * 0.75; r += (hl[0] - r) * k; g += (hl[1] - g) * k; b += (hl[2] - b) * k; }
    if (fro > 0.01 && m !== 13 && m < 17) { k = fro * 0.3; r += (hl[0] * 0.86 - r) * k; g += (hl[1] * 0.95 - g) * k; b += (hl[2] - b) * k; }
    if (m === 13) { r += (255 - r) * lamp; g += (214 - g) * lamp; b += (128 - b) * lamp; } else if (m === 17) { r += (255 - r) * lamp; g += (226 - g) * lamp; b += (156 - b) * lamp; } else if (m === 18) { r += (150 - r) * lamp; g += (246 - g) * lamp; b += (255 - b) * lamp; }
    L[i] = r; L[i + 1] = g; L[i + 2] = b; } }
}
/* the sky: rings of colour round the sun, crisp and wide */
function skyPx(S, c0, c1, c2, sx, sy) {
  var x, y, i = 0, d, F = fb, T = S.skl, k, a, p, q, sd = S.dr0 > 0.98; for (k = 0; k < 24; k++) { a = k / 12; if (a < 1) { p = c2; q = c1; } else { p = c1; q = c0; a -= 1; } T[k * 3] = p[0] + (q[0] - p[0]) * a; T[k * 3 + 1] = p[1] + (q[1] - p[1]) * a; T[k * 3 + 2] = p[2] + (q[2] - p[2]) * a; }
  for (y = 0; y < H; y++) for (x = 0; x < W; x++, i += 3) { if (!S.open[y * W + x] || sd && (x < 17 || x > 84)) continue; d = MT.sqrt((x - sx) * (x - sx) * 0.62 + (y - sy) * (y - sy) * 1.35); k = d * 0.3 | 0; if (k > 23) k = 23; k *= 3; F[i] = T[k]; F[i + 1] = T[k + 1]; F[i + 2] = T[k + 2]; }
}
/* dust banks before the sky: long flat tongues in three tones */
function veilPx(S, a, c1, c2, c3, off) {
  var x, y, i, u, m, T = S.oc, F = fb, c, k; for (y = 0; y < H; y++) for (x = 0; x < W; x++) { if (!S.open[y * W + x]) continue; u = (x + off + (y >> 1)) & 255; m = T[(((y * 1.3 + x * 0.12) & 63) << 8) + u]; c = m > 0.62 ? c1 : m > 0.42 ? c2 : c3; k = a * (m > 0.62 ? 1 : m > 0.42 ? 0.9 : 0.72); i = (y * W + x) * 3; F[i] += (c[0] - F[i]) * k; F[i + 1] += (c[1] - F[i + 1]) * k; F[i + 2] += (c[2] - F[i + 2]) * k; }
}
/* the great planet: bands wave and turn, clouds run ahead of them, light falls from where the sun is */
function planetPx(S, A, B, D2, cl, sh, lx, ly, lz, rot, rot2, thr, soft, cyc, amb, rim) {
  var i, j, n = S.pi.length, F = fb, T = S.pl, V = S.cn, u, v, m, w, q, r, g, b, c, s, d, a, x, R1 = rot | 0, f = rot - R1, R2 = rot2 | 0, f2 = rot2 - R2, N = S.pn, k, t = S.clk * 0.16, sd = S.dr0 > 0.98; /* nothing is painted behind closed doors */
  for (i = 0; i < n; i++) {
    j = i * 3; if (sd && (S.pi[i] & 127) < 17) continue; u = S.pu[i]; v = S.pv[i]; x = ((v * 2 + 9 & 63) << 8); k = u + R1 | 0; m = T[x + (k & 255)] * (1 - f) + T[x + (k + 1 & 255)] * f; w = v + (m - 0.5) * 5 * S.pq[i]; q = (w + 1) / 5 % 6; if (q < 0) q += 6; if (v < 14) q = 0;
    c = q < 1.6 ? A : q < 2.7 ? B : q < 3.7 ? D2 : q < 4.6 ? B : q < 5.3 ? A : D2; r = c[0]; g = c[1]; b = c[2]; if (S.cap > 2 && v < S.cap + (m - 0.5) * 9) { r = r * 0.12 + cl[0] * 0.88; g = g * 0.12 + cl[1] * 0.88; b = b * 0.12 + cl[2] * 0.88; }
    x = ((v * 2.3 + 5 & 63) << 8); k = u * 0.8 + R2 | 0; s = V[x + (k & 255)] * (1 - f2) + V[x + (k + 1 & 255)] * f2;
    if (cyc > 0.01) { d = S.cy[i * 2]; a = S.cy[i * 2 + 1]; if (d < 1.7) { q = 0.5 + 0.5 * MT.sin(a * 2 - 3.6 * MT.log(d + 0.05) + t * 2); q = d < 0.1 ? 0.1 : d < 0.42 ? 1 : d > 1.1 ? q * (1.7 - d) / 0.6 : q; q = q > 0.62 ? 1.05 : q > 0.36 ? 0.75 : 0.1; a = d < 1.25 ? cyc : cyc * (1.7 - d) / 0.45; s += (q - s) * a; } }
    a = s * S.pq[i] + 0.35 * (1 - S.pq[i]) - thr; if (a > 0) { a = a > 0.16 ? 1 : a > 0.05 ? 0.78 : 0.5; a = a * (1 - soft) + soft * (0.5 + a * 0.45); r += (cl[0] - r) * a; g += (cl[1] - g) * a; b += (cl[2] - b) * a; } 
    d = N[j] * lx + N[j + 1] * ly + N[j + 2] * lz; s = d * 1.15 + 0.4; if (s > 1) s = 1; if (s < 0) s = 0; s = MT.floor(s * 6 + 0.4) / 6; if (S.ngt > 0) s *= 1 - 0.3 * S.ngt; if (s < amb) s = amb; if (s > 1) s = 1;
    r = sh[0] + (r - sh[0]) * s; g = sh[1] + (g - sh[1]) * s; b = sh[2] + (b - sh[2]) * s;
    if (rim > 0.02 && N[j + 2] < 0.36) { a = (N[j] * lx + N[j + 1] * ly) * 1.25 - 0.28; if (a > 0) { a = MT.min(1, a * 1.6) * rim * (N[j + 1] > 0.15 ? MT.max(0.25, 1 - (N[j + 1] - 0.15) * 2) : 1) * (N[j + 2] < 0.2 ? 1 : 0.5); c = S.edg; r += (c[0] - r) * a; g += (c[1] - g) * a; b += (c[2] - b) * a; } }
    a = S.pc[i]; k = S.pi[i] * 3; F[k] += (r - F[k]) * a; F[k + 1] += (g - F[k + 1]) * a; F[k + 2] += (b - F[k + 2]) * a;
  }
}
/* one thin bright line of air all the way round the ball */
function rimPx(S, c, a, lx, ly) { var i, q, k, p, F = fb, L = S.rm; for (i = 0; i < L.length; i++) { q = L[i]; k = MT.min(1, a) * q[1] * (0.68 + 0.3 * (q[2] * lx + q[3] * ly)); p = q[0] * 3; F[p] += (c[0] - F[p]) * k; F[p + 1] += (c[1] - F[p + 1]) * k; F[p + 2] += (c[2] - F[p + 2]) * k; } }
function airPx(S, c, a, lx, ly, base) { var i, q, k, p, F = fb, L = S.at; for (i = 0; i < L.length; i++) { q = L[i]; if (q[1] > 6) continue; k = q[2] * lx + q[3] * ly; k = base + (1 - base) * clamp(k * 1.3 - 0.1, 0, 1); k *= a * (q[1] < 1.6 ? 0.85 : q[1] < 3.2 ? 0.5 : 0.24); if (k < 0.02) continue; p = q[0] * 3; F[p] += (c[0] - F[p]) * k; F[p + 1] += (c[1] - F[p + 1]) * k; F[p + 2] += (c[2] - F[p + 2]) * k; } }
/* aurora: a wavering crown of light round the planet's pole */
function auroraPx(S, a, c1, c2) { var i, k, q, p, F = fb, n = S.pi.length, T = S.fi, t = S.clk * 5, u, f; f = t - (t | 0); for (i = 0; i < n; i++) { q = S.pa[i]; if (q < 0.05) continue; u = S.pu[i] * 1.5 + t | 0; k = T[(11 << 8) + (u & 255)] * (1 - f) + T[(11 << 8) + (u + 1 & 255)] * f; k = a * q * (0.8 + 0.7 * smooth01(k, 0.25, 0.7)); if (k > 1) k = 1; p = S.pi[i] * 3; u = q > 0.7 ? c1 : c2; F[p] += (u[0] - F[p]) * k; F[p + 1] += (u[1] - F[p + 1]) * k; F[p + 2] += (u[2] - F[p + 2]) * k; } }
/* storm lightning seen from orbit: a patch of cloud lights up from inside */
var FLP = [[27, 43], [40, 49], [22, 32], [44, 44], [32, 47]];
function flashPx(S, a, q) { var x, y, d, p, F = fb, k; for (y = q[1] - 11; y < q[1] + 12; y++) for (x = q[0] - 15; x < q[0] + 16; x++) { d = 1 - MT.sqrt((x - q[0]) * (x - q[0]) * 0.5 + (y - q[1]) * (y - q[1])) / 11 + (S.fi[((y * 3 & 63) << 8) + (x * 5 & 255)] - 0.5) * 0.5; if (d <= 0 || y > 63 || x < 0 || (x - PX) * (x - PX) + (y - PY) * (y - PY) > PR * PR) continue; p = (y * W + x) * 3; k = a * (d > 0.5 ? 1 : d > 0.22 ? 0.72 : 0.38); F[p] += (250 - F[p]) * k; F[p + 1] += (240 - F[p + 1]) * k; F[p + 2] += (255 - F[p + 2]) * k; } }
/* solar wind: broad glowing ribbons that stream past the bay from the sun */
function plasmaPx(S, a, c1, c2, off) { var x, y, i, m, k, c, F = fb, o = off | 0, f = off - o, u, T = S.oc, r; for (y = 0; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; if (!S.open[i]) continue; if (S.dr0 > 0.98 && (x < 30 - y * 0.2 || x > 68 + y * 0.24)) continue; r = ((y * 1.25 - x * 0.55 + 90 + S.wav[x]) & 63) << 8; u = x + o; m = T[r + (u & 255)] * (1 - f) + T[r + (u + 1 & 255)] * f; if (m < 0.56) continue; k = a * (m > 0.78 ? 0.72 : m > 0.67 ? 0.46 : 0.22); if (x < 62 && y < 18) k *= 0.6; c = m > 0.72 ? c1 : c2; i *= 3; F[i] += (c[0] - F[i]) * k; F[i + 1] += (c[1] - F[i + 1]) * k; F[i + 2] += (c[2] - F[i + 2]) * k; } }
/* a drifting dust bank: depth in layers */
function fogPx(S, a, c, off, row, y0) { var x, y, i, m, k, F = fb, T = S.oc; for (y = y0; y < H; y++) for (x = 0; x < W; x++) { m = T[((y * 1.1 + row & 63) << 8) + (x + off & 255)]; k = a * (m > 0.66 ? 1 : m > 0.48 ? 0.78 : m > 0.3 ? 0.55 : 0.36); if (y - y0 < 8) k *= (y - y0) / 8; i = (y * W + x) * 3; F[i] += (c[0] - F[i]) * k; F[i + 1] += (c[1] - F[i + 1]) * k; F[i + 2] += (c[2] - F[i + 2]) * k; } }
/* the fixed place */
function placePx(S, D, U, N, dim, fc, fa, xc, xa) {
  var i, j, k, o, l, s, n = S.si.length, F = fb, T = S.lut, P = S.st, SH = S.shd, x; for (i = 0; i < n; i++) { j = S.si[i]; x = j & 127; s = SH[x + (j >> 8)]; l = (P.a[j] * D + P.b[j] * U + P.n[j] * N - s - dim) * 10 + 0.5 | 0; if (l < 0) l = 0; if (l > 19) l = 19; o = (P.m[j] * NL + l) * 3; k = j * 3; F[k] = T[o]; F[k + 1] = T[o + 1]; F[k + 2] = T[o + 2]; if (fa > 0.02) { s = S.sd[i] * fa; F[k] += (fc[0] - F[k]) * s; F[k + 1] += (fc[1] - F[k + 1]) * s; F[k + 2] += (fc[2] - F[k + 2]) * s; } if (xa > 0.02) { s = S.sd[i] * xa; F[k] += (xc[0] - F[k]) * s; F[k + 1] += (xc[1] - F[k + 1]) * s; F[k + 2] += (xc[2] - F[k + 2]) * s; } }
}
/* a drawn thing at any size (middle X, Y): averaged samples, so that it grows and glides without jumping; flip mirrors it */
function sprPx(S, s, X, Y, z, D, U, N, dim, hc, ha, flip) {
  var w = s.w * z, h = s.h * z, x0 = MT.max(0, MT.floor(X - w / 2)), x1 = MT.min(W - 1, MT.ceil(X + w / 2)), y0 = MT.max(0, MT.floor(Y - h / 2)), y1 = MT.min(H - 1, MT.ceil(Y + h / 2)), q = z < 0.5 ? 3 : 2, x, y, i, j, u, v, k, l, o, n, r, g, b, F = fb, T = S.lut, SH = S.shd, L = X - w / 2, M = Y - h / 2, iz = 1 / z, st = 1 / q, f0 = st / 2;
  if (z > 0.999 && L === MT.floor(L) && M === MT.floor(M)) { q = 1; st = 1; f0 = 0.5; }
  for (y = y0; y <= y1; y++) for (x = x0; x <= x1; x++) { n = 0; r = g = b = 1e-7; for (j = 0; j < q; j++) { v = MT.floor((y + f0 + j * st - M) * iz); if (v < 0 || v >= s.h) continue; for (i = 0; i < q; i++) { u = MT.floor((x + f0 + i * st - L) * iz); if (u < 0 || u >= s.w) continue; if (flip) u = s.w - 1 - u; k = v * s.w + u; if (!s.m[k]) continue; l = (s.a[k] * D + (s.b[k] + 0.12) * U + (s.n[k] + 0.32) * N - dim - SH[x + (y >> 1)]) * 10 + 0.5 | 0; if (l < 0) l = 0; if (l > 19) l = 19; o = (s.m[k] * NL + l) * 3; r += T[o]; g += T[o + 1]; b += T[o + 2]; n++; } }
    if (!n) continue; r /= n; g /= n; b /= n; if (ha > 0.01) { r += (hc[0] - r) * ha; g += (hc[1] - g) * ha; b += (hc[2] - b) * ha; } n /= q * q; k = (y * W + x) * 3; F[k] += (r - F[k]) * n; F[k + 1] += (g - F[k + 1]) * n; F[k + 2] += (b - F[k + 2]) * n; }
}
/* one limb of the arm: a round bar, lit across its width */
function limb(S, x0, y0, x1, y1, r, m, D, U, N, dim) {
  var dx = x1 - x0, dy = y1 - y0, L = MT.sqrt(dx * dx + dy * dy) || 1, ux = dx / L, uy = dy / L, nx = -uy, ny = ux, xa = MT.max(0, MT.floor(MT.min(x0, x1) - r)), xb = MT.min(W - 1, MT.ceil(MT.max(x0, x1) + r)), ya = MT.max(0, MT.floor(MT.min(y0, y1) - r)), yb = MT.min(H - 1, MT.ceil(MT.max(y0, y1) + r)), x, y, u, v, l, o, k, F = fb, T = S.lut, a, e; if (ny > 0) { nx = -nx; ny = -ny; }
  for (y = ya; y <= yb; y++) for (x = xa; x <= xb; x++) { u = (x - x0) * ux + (y - y0) * uy; v = (x - x0) * nx + (y - y0) * ny; e = u < 0 ? -u : u > L ? u - L : 0; a = r + 0.5 - MT.sqrt(v * v + e * e); if (a <= 0) continue; if (a > 1) a = 1; v /= r; l = D * (v > 0.45 ? 1.2 : v > -0.3 ? 0.85 : 0.3) + U * (v > 0.45 ? 1.5 : v > -0.2 ? 0.6 : 0.12) + N * (v > 0.4 ? 0.85 : v > -0.4 ? 0.9 : 1.2) - dim; l = l * 10 + 0.5 | 0; if (l < 0) l = 0; if (l > 19) l = 19; o = (m * NL + l) * 3; k = (y * W + x) * 3; F[k] += (T[o] - F[k]) * a; F[k + 1] += (T[o + 1] - F[k + 1]) * a; F[k + 2] += (T[o + 2] - F[k + 2]) * a; }
}
function lt(S, m, l) { var o = (m * NL + clamp(l * 10 | 0, 0, 19)) * 3, T = S.lut; return [T[o], T[o + 1], T[o + 2]]; }
/* a cone of lamplight */
function beamPx(x0, y0, an, wd, len, c, a) { var x, y, dx, dy, u, v, k, i, F = fb, ux = MT.cos(an), uy = MT.sin(an), xa = MT.max(0, MT.floor(MT.min(x0, x0 + (ux - wd) * len))), xb = MT.min(W - 1, MT.ceil(MT.max(x0, x0 + (ux + wd) * len))), ya = MT.max(0, MT.floor(MT.min(y0, y0 + (uy - wd) * len))), yb = MT.min(H - 1, MT.ceil(MT.max(y0, y0 + (uy + wd) * len))); for (y = ya; y <= yb; y++) for (x = xa; x <= xb; x++) { dx = x - x0; dy = y - y0; u = dx * ux + dy * uy; if (u < 0.5 || u > len) continue; v = (dx * uy - dy * ux) / (0.8 + u * wd); v = 1 - v * v; if (v <= 0) continue; k = a * MT.min(1, v * 1.8) * (1 - u / len); if (x < 62 && y < 18) k *= 0.5; if (k > 0.62) k = 0.62; i = (y * W + x) * 3; F[i] += (c[0] - F[i]) * k; F[i + 1] += (c[1] - F[i + 1]) * k; F[i + 2] += (c[2] - F[i + 2]) * k; } }
function rayPx(S, c, a) { var i, k, p, F = fb, n = W * H; for (i = 0; i < n; i++) { k = S.ry[i] * a; if (k < 0.02) continue; p = i * 3; F[p] += (c[0] - F[p]) * k; F[p + 1] += (c[1] - F[p + 1]) * k; F[p + 2] += (c[2] - F[p + 2]) * k; } }
/* the blast doors: two great plates that close over the bay's mouth and leave a slanting gap */
function doorPx(S, p, gl, D) {
  var x, y, a, b, c, s, k, i, F = fb, l, T = S.lut; for (y = 0; y < H; y++) { a = -8 + p * (38 - y * 0.2); b = 130 - p * (62 - y * 0.24); for (x = 0; x < W; x++) { if (x > a && x < b || !S.open[y * W + x]) continue; s = x <= a ? a - x : x - b; i = (y * W + x) * 3; l = s < 1 ? 1.5 : s < 3 ? 1 : 0.8 - (y % 13) * 0.03; if (y % 13 === 0) l = 0.15; else if (y % 13 === 1) l += 0.25; if (s >= 3 && s < 4) l = 0.1; c = ((s < 1 ? 1 : s < 3 ? 7 : x <= a ? 3 : 12) * NL + (l * 10 | 0)) * 3; k = 0.6 - s * 0.035; k = k > 0 ? k * p : 0; F[i] = T[c] + (gl[0] - T[c]) * k; F[i + 1] = T[c + 1] + (gl[1] - T[c + 1]) * k; F[i + 2] = T[c + 2] + (gl[2] - T[c + 2]) * k; } }
}
/* ---------- the harbour at work ---------- */
function newShip(S, k, ph) {
  var q = S.sh[k], s = q.s, c = spr(s.w, s.h), i, o = { k: k, ph: ph, t: 1e-9, s: c, full: [], x: -14.5, y: 20.5, z: 0.26 + 1e-9, sn: 1e-9, v: 1e-9 }; c.m.set(s.m); c.a.set(s.a); c.b.set(s.b); c.n.set(s.n);
  for (i = 0; i < q.sl.length; i++) { o.full.push(1); stamp(S, o, i); } return o;
}
/* load a box into its place on the ship, or take it out: the hull behind it comes back */
function stamp(S, o, i) { var q = S.sh[o.k], e = q.sl[i], b = S.bs[BOX[o.k][i]], s = o.s, x, y, p, r; for (y = 0; y < 7; y++) for (x = 0; x < 9; x++) { p = (e[1] + y) * s.w + e[0] + x; r = y * 9 + x; if (o.full[i]) { s.m[p] = b.m[r]; s.a[p] = b.a[r]; s.b[p] = b.b[r]; s.n[p] = b.n[r]; } else { s.m[p] = q.s.m[p]; s.a[p] = q.s.a[p]; s.b[p] = q.s.b[p]; s.n[p] = q.s.n[p]; } } }
function dockY(S, o) { return BEL - S.sh[o.k].s.h / 2; }
function shipTick(S, dt, sc) {
  var i, o, n = 0, q, z, L = S.fleet, hold = sc === 11 || sc === 6, slow = sc === 10; S.burn = 0; S.brk = 0; S.inb = 0; S.dk = null;
  for (i = 0; i < L.length; i++) { o = L[i];
    if (o.ph === 0) { if (!(hold && o.t < 1.2)) o.t += dt; q = clamp(o.t / 11, 0, 1); z = 1 - MT.pow(1 - q, 1.9); q = MT.pow(q, 1.25); q = q * q * (3 - 2 * q); o.z = 1 / (1 + 2.9 * (1 - q)); o.x = lerp(-10, BAX, z * z * (3 - 2 * z) * 0.5 + q * 0.5); o.y = lerp(19, dockY(S, o), q); S.inb = 1; if (o.t > 6.5) S.brk = 1; if (o.t >= 11) { o.ph = 1; o.t = 0; o.z = 1; o.x = BAX; o.y = dockY(S, o); S.spk = 1.6; } }
    else if (o.ph === 1) { o.t += dt; if (o.t > 1.6) { o.ph = 2; o.t = 0; } }
    else if (o.ph === 2) { o.t += dt; q = 0; for (z = 0; z < o.full.length; z++) q += o.full[z]; if (!q && S.arm.hold < 0 && o.t > 16 && !hold && !slow && S.since > 1) { o.ph = 3; o.t = 0; } }
    else if (o.ph === 3) { o.t += dt; if (o.t > 1.5) { o.ph = 4; o.t = 0; o.v = 0; } }
    else { o.t += dt; if (o.t < 1.4) S.burn = o.t / 1.4; else { S.burn = 1; o.v += (3 + o.v * 0.9) * dt; o.x += o.v * dt; } S.burn *= clamp((150 - o.x) / 45, 0, 1); if (o.x > 165) continue; }
    if (o.ph > 0 && o.ph < 4) S.dk = o; L[n++] = o; }
  L.length = n; if (!n || n === 1 && L[0].ph === 4 && L[0].x > 96) { if (!hold) { q = CALL[sc]; S.nc = (S.nc + 1) % q.length; L.push(newShip(S, q[S.nc], 0)); } }
  o = S.dk; q = o && (o.ph === 1 || o.ph === 2) ? 1 : 0; S.cl = clamp(S.cl + (q ? dt : -dt) / 1.1, 0, 1); S.spk = MT.max(0, S.spk - dt);
}
/* the arm: one box after the other from ship to belt; its hand always travels, never jumps */
function armTick(S, dt, sc) {
  var A = S.arm, o = S.dk, i, e, tx, ty, d, sp, rest = sc === 11 || sc === 10 || sc === 6, bx, by, tool = TOOL[sc], busy; A.w += dt; e = A.st === 0 && tool === A.tool && A.tool > 0 ? 1 : A.tool === tool && tool < 3 && tool ? 1 : 0; A.p = clamp(A.p + (e ? dt : -dt) / 1.6, 0, 1); if (A.p === 0) A.tool = tool; busy = tool > 2 || A.tool > 2;
  if (A.st === 0) { tx = rest ? 97 : 90 + 9 * MT.sin(S.clk * 0.3); ty = rest ? 19 : 20 + 2 * MT.sin(S.clk * 0.5); if (busy && A.st === 0) { if (tool === 3) { tx = 82 - 15 * MT.cos(S.clk * 0.7); ty = 16 + 0.012 * (tx - 82) * (tx - 82); } else if (tool === 4) { tx = 76; ty = 15 + 0.6 * MT.sin(S.clk); } else if (tool === 5) { tx = 79 + 15 * MT.sin(S.clk * 0.33); ty = 17; } else { tx = 90; ty = 18; } } if (o && o.ph === 2 && !rest && !busy) for (i = 0; i < o.full.length; i++) if (o.full[i]) { A.i = i; A.st = 1; A.w = 0; break; } }
  if (A.st > 0 && A.st < 4) { if (!o) { A.st = 0; } else { e = S.sh[o.k].sl[A.i]; bx = o.x - S.sh[o.k].s.w / 2 + e[0] + 4.5; by = o.y - S.sh[o.k].s.h / 2 + e[1]; } }
  if (A.st === 1) { tx = bx; ty = by - 7; } else if (A.st === 2) { tx = bx; ty = by - 1; } else if (A.st === 3) { tx = bx; ty = by - 9; } else if (A.st === 4) { tx = 97.5; ty = 24; } else if (A.st === 5) { tx = 97.5; ty = 38; } else if (A.st === 6) { tx = 97.5; ty = 30; }
  d = MT.sqrt((tx - A.x) * (tx - A.x) + (ty - A.y) * (ty - A.y)); sp = MT.min(A.st === 2 || A.st === 5 ? 10 : 17, d * 2.6 + 0.6) * (sc === 4 ? 0.65 : 1); A.v += clamp(sp - A.v, -30 * dt, 14 * dt); e = MT.min(d, A.v * dt); if (d > 0.001) { A.x += (tx - A.x) / d * e; A.y += (ty - A.y) / d * e; }
  if (d < 0.35 && A.st) { if (A.st === 1) { A.st = 2; A.w = 0; } else if (A.st === 2) { if (A.w > 0.9 && A.g < 0.05) { A.hold = BOX[o.k][A.i]; o.full[A.i] = 0; stamp(S, o, A.i); A.st = 3; } } else if (A.st === 3) { A.st = 4; A.w = 0; } else if (A.st === 4) { for (i = 0, e = 1; i < S.belt.length; i++) if (S.belt[i].x < 107) e = 0; if (e) { A.st = 5; A.w = 0; } } else if (A.st === 5) { S.belt.push({ x: 97.5, c: A.hold }); A.hold = -1; A.st = 6; } else { A.st = 0; } }
  else if (A.st !== 2) A.w = 0;
  e = A.st === 2 && d < 1.2 || A.hold >= 0 ? 0 : 1; A.g = clamp(A.g + (e ? dt : -dt) * 2.4, 0, 1); A.o = clamp(A.o + (A.st ? dt : -dt) * 2, 0, 1);
  for (i = 0, e = 0; i < S.belt.length; i++) { d = S.belt[i]; d.x += 4.5 * dt; if (d.x < 122) S.belt[e++] = d; else S.lift.c = d.c; } S.belt.length = e; if (S.belt.length) S.bm += 4.5 * dt;
  S.lift.p += dt * 0.055; if (S.lift.p > 1) { S.lift.p -= 1; S.lift.k = (S.lift.k + 1) % 5; }
}
function armPx(S, D, U, N, dim, snow) {
  var h, A = S.arm, dx = A.x - SHX, dy = A.y - SHY, d = MT.sqrt(dx * dx + dy * dy), a, q, ex, ey, g, x, y, b; if (d > A1 + A2 - 0.5) { q = (A1 + A2 - 0.5) / d; dx *= q; dy *= q; d = A1 + A2 - 0.5; }
  x = SHX + dx; y = SHY + dy; a = (A1 * A1 - A2 * A2 + d * d) / (2 * d); q = MT.sqrt(MT.max(0, A1 * A1 - a * a)); ex = SHX + dx * a / d - dy * q / d; ey = SHY + dy * a / d + dx * q / d; if (ey < 3) ey = 3;
  if (A.hold >= 0) sprPx(S, S.bs[A.hold], x, y + 4.5, 0.9999, D, U, N, dim, S.hc, 0, 0);
  limb(S, SHX, SHY, ex, ey, 2.3, 7, D, U, N, dim); limb(S, SHX + (ex - SHX) * 0.3, SHY + (ey - SHY) * 0.3, SHX + (ex - SHX) * 0.62, SHY + (ey - SHY) * 0.62, 1, 15, D, U, N, dim); limb(S, ex, ey, x, y - 5, 1.7, 7, D, U, N, dim);
  limb(S, SHX, SHY, SHX + 0.01, SHY, 4, 12, D, U, N, dim); limb(S, SHX, SHY, SHX + 0.01, SHY, 1.6, 6, D, U, N, dim); limb(S, ex, ey, ex + 0.01, ey, 2.9, 12, D, U, N, dim); limb(S, ex, ey, ex + 0.01, ey, 1, 5, D, U, N, dim);
  /* the claw: a dark wrist and crossbar with two stout yellow fingers that hook inwards; it closes round a box and folds small at rest */
  var X = MT.round(x), Y = MT.round(y), f = lt(S, 7, 1.05 * D + 0.95 * U + 1.05 * N - dim), f2 = lt(S, 5, 0.8 * D + 0.6 * U + 0.9 * N - dim), l = lt(S, 6, 0.55 * D + 0.4 * U + 0.8 * N - dim), l2 = lt(S, 12, 1.1 * D + 1.3 * U + N - dim); g = MT.round(3 + A.o * (2 + A.g)); b = A.g < 0.5 || A.o < 0.5 ? 1 : 0;
  rect(X - 1, Y - 5, 3, 2, l, 1); rect(X - g, Y - 3, g * 2 + 1, 2, l, 1); rect(X - g, Y - 3, g * 2 + 1, 1, l2, 1); for (q = -1; q < 2; q += 2) { a = X + q * g; rect(q < 0 ? a : a - 1, Y - 1, 2, 2, f, 1); rect(a, Y + 1, 1, 2, f, 1); rect(a, Y + 3, 1, 1, f2, 1); if (b) px(a - q, Y + 3, f2, 1); }
  if (A.tool > 2 && A.p > 0.02) { b = A.p; if (A.tool === 3) { h = MT.round(9 * b); rect(X - 1, Y + 1, 2, h, lt(S, 6, 0.5 * D + 0.4 * U + 0.9 * N), 1); rect(X + (MT.sin(S.clk * 0.7) > 0 ? 1 : -2), Y + 1, 1, h, S.wht, 0.9); for (q = 0; q < 3; q++) { a = (S.clk * 0.9 + q / 3) % 1; px(X - 1 + q % 2, Y + 1 + h + a * a * 14, S.wht, (1 - a) * b); } }
    else { h = MT.round(A.tool === 4 ? 4 + 18 * b : 3 + 5 * b); a = lt(S, A.tool === 4 ? 12 : 15, 0.95 * D + 0.9 * U + 0.95 * N); rect(X - h, Y + 3, h * 2 + 1, 2, a, 1); if (A.tool === 4) { rect(X - h, Y + 3, h * 2 + 1, 1, l2, 1); for (q = -h; q <= h; q++) { if (((q + 40) >> 1) % 4 === 0) px(X + q, Y + 4, f, 1); if (S.hail > 0.1 && hsh(q * 1.9) < S.hail) px(X + q, Y + 2, S.wht, 1); } } else { rect(X - h, Y + 5, h * 2 + 1, 1, '#ffb040', b); rect(X - h + 2, Y + 5, h * 2 - 3, 1, '#fff0a0', b); beamPx(X, Y + 1, PI / 2, 0.42, 24, C('#ff9030'), 0.62 * b); } } }
  else if (A.tool && A.p > 0.02) { a = A.tool === 1 ? '#fff6d0' : '#ffc860'; rect(X - 1, Y - 1, 3, 1, a, A.p); beamPx(X, Y - 1, PI / 2, 0.34, 30, C(a), (A.tool === 1 ? 0.5 : 0.6) * A.p); if (A.tool === 2) { q = 0.55 + 0.45 * MT.sin(S.clk * 2.6); rect(ex - 0.5, ey - 4, 2, 2, '#ffb040', A.p); glow(ex, ey - 3, 7, '#ffb040', q * A.p); } }
  if (S.ice > 0.05) for (q = 1; q < 9; q++) { a = q / 9; h = S.ice * (1.5 + 4 * hsh(q * 4.7)); for (b = 0; b < h; b++) { px(SHX + (ex - SHX) * a, SHY + (ey - SHY) * a + 2.6 + b, '#f0f8ff', 0.95); if (q < 6 && MT.abs(ex - x) > 5) px(ex + (x - ex) * a, ey + (y - 5 - ey) * a + 2 + b, '#e4f0ff', 0.95); } }
  if (snow > 0.05) for (q = 0; q < 26; q++) { a = q / 25; if (hsh(q * 3.3) > snow * 1.1 || a > 0.12 && MT.abs(ex - SHX) < 9) continue; px(SHX + (ex - SHX) * a, SHY + (ey - SHY) * a - 2.4, S.wht, 1); px(SHX + (ex - SHX) * a, SHY + (ey - SHY) * a - 3.2, S.wht, 1); }
}
function clampPx(S, c, D, U, N, dim) { var i, x, h = MT.round(7 * smooth01(c, 0, 0.75)), g = c > 0.8 ? 1 : 0, l = D * 0.9 + U * 0.9 + N * 0.75 - dim, o; if (h < 1) return; for (i = 0; i < 2; i++) { x = i ? 90 : 63; o = lt(S, 12, l); rect(x, 46 - h, 3, h, lt(S, 15, l), 1); rect(x, 46 - h, 1, h, o, 1); rect(x - 1 + (i ? -g : g) * 0, 45 - h, 5, 2, lt(S, 7, l + 0.2), 1); px(x + 1, 47 - h, lt(S, 8, l), 1); } }
function flame(x, y, p, t) { var i, n = 7 + 12 * p, w, k; for (i = 0; i < n; i++) { k = i / n; w = (1 - k) * (1.5 + p * 1.6) + 0.35 * MT.sin(t * 9 - i); if (w < 0.4) break; for (var j = -MT.ceil(w); j <= w; j++) px(x - i, y + j, k < 0.25 ? '#ffffff' : k < 0.6 ? '#c8f0ff' : '#58b0ff', (1 - k * 0.75) * p * (MT.abs(j) > w - 1 ? 0.6 : 1)); } }
/* short puffs of white gas from the steering jets */
function puffs(S, dt, c) { var i, n = 0, q, L = S.pf; for (i = 0; i < L.length; i++) { q = L[i]; q[4] += dt; if (q[4] > q[5]) continue; q[0] += q[2] * dt; q[1] += q[3] * dt; q[2] *= 1 - 1.2 * dt; q[3] *= 1 - 1.2 * dt; var a = 1 - q[4] / q[5], w = 1 + q[4] * 1.6; if (q[6]) px(q[0], q[1], a > 0.5 ? '#fff4c0' : '#ffa040', MT.min(1, a * 1.6)); else { px(q[0], q[1], c, a * 0.85); px(q[0] + w * 0.6, q[1], c, a * 0.6); px(q[0], q[1] + w * 0.6, c, a * 0.5); } L[n++] = q; } L.length = n; }
function puff(S, x, y, vx, vy, life, hot) { if (S.pf.length < 70) S.pf.push([x, y, vx, vy, 1e-9, life, hot]); }

/* ---------- weather that moves ---------- */
/* kinds: 0 grains that ring on the shield, 1 roof water, 2 ice pellets, 3 slush, 4 flakes */
function fallTick(S, n, kind, dt, first, wnd) {
  var i, p, P = S.pt, o = S.dk; while (P.length < 170) { i = P.length; P.push({ x: hsh(i * 3.1) * 150 + 1e-9, y: hsh(i * 7.7) * 66 + 1e-9, z: hsh(i * 5.3), k: kind, on: 0, c: 0, vx: 1e-9, vy: 1e-9, b: 0, g: 60.5 }); }
  for (i = 0; i < 170; i++) { p = P[i];
    if (!p.on) { if (i >= n || !first && hsh(i * 1.7 + MT.floor(S.clk * 20)) > 0.035) continue; p.on = 1; p.k = kind; p.b = 0; p.x = even(p, i); p.y = first ? hsh(i * 7.7) * 60 : -2 - p.z * 14; p.g = land(S, p, i); }
    if (p.k === 0) { p.y += (64 + 20 * p.z) * dt;  } else if (p.k === 1) p.y += (84 + 22 * p.z) * dt; else if (p.k === 3) { p.y += (36 + 12 * p.z) * dt; p.x -= 6 * dt; }
    else if (p.k === 4) { p.y += (6 + 5 * p.z) * dt; p.x += (MT.sin(S.clk * 0.8 + i) * 2.2 - 3) * dt; }
    else if (!p.b) { p.y += 62 * dt; p.x -= 14 * dt; if (p.y >= p.g) { p.y = p.g; p.b = 1; p.vy = -17 - 15 * p.z; p.vx = -10 + 22 * hsh(i * 2.9); } } else { p.vy += 74 * dt; p.y += p.vy * dt; p.x += p.vx * dt; if (p.y > p.g + 1 && p.vy > 0) { if (p.b === 1 && p.x > 52 && p.x < 108 && p.g > 30) { p.b = 2; p.vy = -9; p.y = p.g; } else if (p.y > 66 || p.b === 2) p.y = 99; } }
    if (p.y >= p.g && p.k !== 2 || p.y > 66 || p.x < -6) { p.on = i < n ? 1 : 0; p.k = kind; p.b = 0; p.y = -2 - hsh(i + S.clk) * 10; p.x = even(p, i); p.g = land(S, p, i); }
  }
}
/* spreads the falling things evenly: no clumps, no empty lanes */
function even(p, i) { p.c += 1; return (i * 0.618034 + p.c * 0.754878 + 0.05 * hsh(i * 3.3 + p.c)) % 1 * 156; }
function land(S, p, i) { var o = S.dk, x, y, s; if (p.k === 2 && S.arm.tool === 4 && S.arm.p > 0.3 && MT.abs(p.x - 4 - S.arm.x) < 20 * S.arm.p) return S.arm.y + 1.5; if (p.k < 2) return 70; x = p.x - (p.k === 2 ? 9 : 0); if (x > 104) return x < 117 && i % 2 ? 36 : 70; if (o && i % 5 < 3) { s = o.s; y = MT.floor(x - o.x + s.w / 2); if (y >= 0 && y < s.w) for (var j = 0; j < s.h; j++) if (s.m[j * s.w + y]) return o.y - s.h / 2 + j - 0.5; } if (x > 52 && i % 5 < 4) return 45.5; return 70; }
/* a grain strikes the shield every so often: a short streak falls on one of these clear spots and a round ripple widens there and fades */
var SPOT = [[20, 30], [42, 34], [33, 21], [16, 43], [46, 18], [41, 47], [29, 41], [66, 15], [30, 52], [22, 18]];
function ripples(S, a, c) {
  S.rip = MT.floor(S.clk / 0.62); var n = S.rip, i, e, p, r, x, y, d, k, j; for (i = 0; i < 4; i++) { e = S.clk - (n - i) * 0.62; p = SPOT[(n - i) * 7 % 10]; if (n - i < 0) continue;
    if (e < 0.3) { for (j = 0; j < 4; j++) px(p[0], p[1] - (0.3 - e) * 46 - j, c, a * (1 - j * 0.2)); continue; } e = (e - 0.3) / 1.75; if (e > 1) continue; r = 0.4 + 4.8 * (1 - (1 - e) * (1 - e)); k = a * (1 - e) * (p[1] < 20 && p[0] < 62 ? 0.65 : 0.95);
    if (e < 0.12) px(p[0], p[1], '#ffffff', a); for (y = -6; y < 7; y++) for (x = -6; x < 7; x++) { d = 1.05 - MT.abs(MT.sqrt(x * x + y * y) - r); if (d > 0) px(p[0] + x, p[1] + y, c, k * MT.min(1, d)); } }
}
/* the comet ice melts on the closed shield and runs down it in winding runnels */
function runnels(S, a, c, c2) {
  var i, x, y, h, t, q, j, r; for (i = 0; i < 17; i++) { if (i / 17 > a * 1.05) break; r = hsh(i * 2.7); x = 9 + i * 5.7 + 2 * r; h = (S.clk * (13 + 9 * r) + r * 70) % 82; j = 0;
    for (y = 3; y < 61; y++) { if (y % 9 === (i * 4) % 9) j += hsh(y * 1.7 + i) < 0.5 ? -1 : 1; if (j > 2) j = 1; if (j < -2) j = -1; q = MT.round(x + j); if (q < 0 || q > 105 || !S.open[y * W + q]) continue; t = h - y; q = t >= 0 && t < 3 ? 0.95 : t >= 3 && t < 26 ? 0.62 * (1 - t / 34) : 0.16; q *= a * (x < 62 && y < 18 ? 0.6 : 1); px(x + j, y, t >= 0 && t < 3 ? c2 : c, q); if (t >= 0 && t < 2) px(x + j + 1, y, c2, q * 0.8); } }
}
/* three ships that wait outside with their lamps on until the shower is over */
var WAIT = [[0, 24, 28, 0.4, 0], [1, 43, 20, 0.34, 1.6], [2, 32, 44, 0.44, 3.1]];
function waiters(S, dt, on, first, D, U, N, hz) {
  var i, q, p, d, s, y; for (i = 0; i < 3; i++) { q = WAIT[i]; p = S.wt[i]; if (first && on) p.x = q[1]; if (on && p.x <= q[1]) { d = q[1] - p.x; p.v = MT.min(9, d * 0.9 + (d > 0.05 ? 0.25 : 0)); if (S.since < q[4]) p.v = 0; } else if (p.x > -13) p.v += 5 * dt; if (p.x <= -13 && !on) p.v = 0; p.x += p.v * dt; if (p.x > 125) { p.x = -13.5; p.v = 0; } if (p.x < -12 || p.x > 116) continue;
    s = S.sh[q[0]].s; y = q[2] + 0.7 * MT.sin(S.clk * 0.5 + q[4]); if (p.v > 3) flameS(p.x - s.w / 2 * q[3], y, 0.45, S.clk); sprPx(S, s, p.x, y, q[3], D, U, N, 0, S.hc, hz, 0); px(p.x + s.w * q[3] / 2, y, '#fff4c8', 1); glow(p.x + s.w * q[3] / 2 + 1, y, 5, '#ffe8a0', 0.75); px(p.x - s.w * q[3] / 2, y - 1, '#ff7060', 0.9); }
}
function fallPx(S, back, c, w2) {
  var i, p, x, y, j, L, P = S.pt, q; for (i = 0; i < P.length; i++) { p = P[i]; if (!p.on || (p.k < 2) !== back) continue; x = p.x; y = p.y; if (y < -4) continue; q = x < 62 && y < 18 ? 0.5 : 1;
    if (p.k === 0) { for (j = 0; j < 4; j++) { L = SPOT[(S.rip - j + 10) * 7 % 10]; if (MT.abs(x - L[0]) < 8 && y > L[1] - 8 && y < L[1] + 13) break; } if (j < 4) continue; L = p.z > 0.4 ? 5 : 3; for (j = 0; j < L; j++) px(x, y - j, c, q * (0.8 - j * 0.13)); }
    else if (p.k === 1) { L = p.z > 0.5 ? 8 : 5; for (j = 0; j < L; j++) px(x, y - j, c, q * 0.72); if (p.z > 0.8) for (j = 0; j < 6; j++) px(x + 1, y - j - 1, c, q * 0.45); }
    else if (p.k === 2) { px(x, y, w2, q); if (p.z > 0.3) { px(x + 1, y, w2, q); px(x, y + 1, c, q); px(x + 1, y + 1, c, q); } }
    else if (p.k === 3) { if (i % 3) { px(x, y, c, 0.8 * q); px(x, y - 1, c, 0.6 * q); px(x, y - 2, c, 0.35 * q); } else { px(x, y, w2, q); px(x + 1, y, w2, 0.8 * q); px(x, y + 1, c, 0.8 * q); } }
    else { px(x, y, w2, q); if (p.z > 0.5) { px(x + 1, y, w2, q); px(x, y + 1, w2, q * 0.9); px(x + 1, y + 1, w2, q * 0.8); } } }
}
/* what lies on the pier, the tower and the boxes: snow, pellets or slush; snow lies on the waiting ship too */
function capsPx(S, snow, hail, slu, c1, c2, c3) {
  var i, x, y, L = S.top, r, o = S.dk; for (i = 0; i < L.length; i++) { x = L[i] & 127; y = L[i] >> 7; r = hsh(x * 1.7 + y); if (snow > r * 0.9 + 0.05) { px(x, y, c1, 1); if (snow > 0.45 + r * 0.4) px(x, y - 1, c1, 1); if (snow > 0.75 && (x * 0.31 + y) % 2.7 > 0.9) px(x, y - 2, c1, 1); if (y < 60) px(x, y + 1, c2, 0.45 * snow); } else if (hail > r) { px(x, y, c2, 1); px(x, y - 1, r < 0.7 ? c1 : c2, 1); if (hail > 0.5 && MT.sin(x * 0.45) + MT.sin(x * 0.27 + 1) > 1.1 - hail * 0.7) px(x, y - 2, r < 0.5 ? c1 : c2, 1); } else if (slu > r * 0.8 + 0.1) { px(x, y, c3, 0.95); if (r < 0.55 * slu) px(x, y - 1, r < 0.2 ? c1 : c3, 1); } }
}
function shipSnow(S, o, c, a, n) { var s = o.s, x, y, X = o.x - s.w / 2, Y = o.y - s.h / 2; for (x = 0; x < s.w; x++) { if (hsh(x * 2.1) > a * 1.1) continue; for (y = 0; y < s.h; y++) if (s.m[y * s.w + x]) { px(X + x, Y + y, c, 1); if (n && a > 0.6 && x % 7 > 1) px(X + x, Y + y - 1, c, 1); break; } } }
function iciclePx(S, ice, c, t) { var i, x, y, j, h, L = S.und, r; for (i = 0; i < L.length; i++) { x = L[i] & 127; y = L[i] >> 7; r = hsh(x * 3.7 + y * 0.3); if (r < 0.5) continue; h = ice * (r - 0.4) * (y < 30 ? 12 : 13) * (x < 62 && y < 18 ? 0.55 : 1); for (j = 1; j <= h; j++) px(x, y + j, c, j > h - 1 ? 0.7 : 0.95); if (r > 0.9 && ice > 0.5) { j = (t * 0.5 + r * 37) % 1; if (j < 0.6) px(x, y + h + 2 + j * j * 60, c, 0.9); } } }
/* gold dust that rides on the solar wind */
function motes(S, t, a, c, sp) { var i, x, y, p; for (i = 0; i < 34; i++) { if (i / 34 > a) return; p = (t * sp * (0.7 + 0.6 * hsh(i * 1.9)) + hsh(i * 4.1)) % 1; x = 132 - p * 145; y = hsh(i * 8.3) * 44 - 6 + p * 22 + 1.5 * MT.sin(p * 9 + i); px(x, y, c, x < 62 && y < 18 ? 0.45 : 0.95); px(x + 1, y, c, 0.6); if (i % 3 === 0) { px(x + 2, y - 1, c, 0.4); px(x + 3, y - 1, c, 0.25); } } }
/* a comet far off, its double tail blown away from the sun */
function comet(a, x, y, c) { var i, j, k; for (i = 0; i < 40; i++) { k = 1 - i / 40; for (j = 0; j < 1 + i * 0.16; j++) px(x - i, y + i * 0.34 + j - i * 0.05, c, a * k * 0.5 * (x - i < 62 && y + i * 0.34 < 18 ? 0.7 : 1)); } aaDisc(x, y, 1.6, '#ffffff', a); }

W3.add({
  id: 'stationdock', name: 'Station Dock',
  how: 'A space harbour seen from inside its open, ribbed bay. A great banded planet turns in the mouth of the bay, clouds run over it, and the sun stands over its shoulder, sinks on its edge at dusk and hides behind it at night, when an aurora crowns the pole. Ships of four kinds arrive small and far away, grow, settle at the pier in a spray of sparks and are held by two clamps; a big yellow arm lifts their coloured boxes on to a belt that carries them into the tower; then the engines light the whole bay and the ship leaves. A long cruiser covers the sun and draws its shadow over the pier, a tug pushes a rock away. The arm changes its work with the weather: it unloads, works by lamp under grey skies and in dust, wipes the shield, holds a roof over the ship in the ice, warms frozen hulls and folds up in storms. Every weather has its own cause: cloud bands on the planet, the solar wind, dust banks, comet grains that ripple on the bay\'s shield, a dense shower of comet ice that melts and runs down it while ships wait outside, a broken ice boulder, comet frost and comet snow, a storm on the planet seen from above, and a solar storm behind closing blast doors. Nobody is in sight.',
  ev: [],
  draw: function (c, o) {
    var k = wk(c, o), S = c.st.sp_dock, first = !S, dt = k.dt, i, j, q, a, b, x, y, r; if (!S) { S = c.st.sp_dock = {}; build(S); }
    var sc = o.page && IX[o.page] !== undefined ? IX[o.page] : k.wx === 'clear' ? (k.wind > (S.sc === 2 ? 16 : 20) ? 2 : 0) : k.wx === 'cloudy' ? 3 : k.wx === 'rain' ? 5 : k.wx === 'snow' ? 9 : 11;
    if (first) init(S, sc, k);
    if (S.sc !== sc) { S.sc = sc; S.since = 0; } S.since += dt; S.clk += dt; S.el += clamp(k.el - S.el, -0.06 * dt, 0.06 * dt); k.el = S.el; weigh(S, sc, dt);
    var w = S.w, v = S.v, t = S.clk, D = num3(k, 1, 0, 0), U = num3(k, 0, 1, 0), N = num3(k, 0, 0, 1), dark = MT.min(1, U + N), late = S.since > 4 || first; S.dw[0] = D; S.dw[1] = U; S.dw[2] = N; for (i = 0; i < 10; i++) tone(S, i, i > 2 && i < 7 ? S.wg : w, S.pcl[i]);
    function eas(key, to, up, dn) { S[key] = first ? to : S[key] + clamp(to - S[key], -dt / dn, dt / up); return S[key]; }
    var c0 = S.pcl[0], c1 = S.pcl[1], c2 = S.pcl[2], hl = S.pcl[7], hd = S.pcl[8], sunv = val(SV, w), veil = val(VEIL, w), sto = smooth01(v[11], 0, 1), fog = smooth01(v[4], 0, 1);
    var snow = eas('snow', sc === 9 && late ? 1 : 0, 13, 10), hail = eas('hail', sc === 7 && late ? 1 : 0, 11, 9), slu = eas('slu', sc === 8 && late ? 1 : 0, 10, 9), ice = eas('ice', sc === 8 && late ? 1 : 0, 12, 7), cap = eas('cap', late ? [0, 0, 0, 0, 0, 0, 0, 20, 15, 28, 0, 0][sc] : S.cap || 0, 0.5, 0.5), fro = eas('fro', sc === 8 && late ? 1 : sc === 9 && late || sc === 7 && late ? 0.5 : 0, 10, 8), melt = eas('melt', sc === 6 && (first || S.since > 5) ? 1 : 0, 9, 7), lamp = eas('lamp', dark > 0.4 || sc > 2 && sc < 7 || sc === 8 || sc > 9 ? 1 : 0.15, 4, 4), wind = eas('wind', sc === 2 && late ? 1 : 0, 9, 7);
    shipTick(S, dt, sc); armTick(S, dt, sc); q = 0; for (i = 0; i < S.fleet.length; i++) if (S.fleet[i].ph === 0 || S.fleet[i].ph === 4 && S.fleet[i].x < 100) q = 1; var door = eas('door', sc === 11 && (first || S.since > 4 && !q) ? 1 : 0, 9, 8), dr = smooth01(door, 0, 1); S.burnE += (S.burn - S.burnE) * MT.min(1, dt * 4);
    S.dr0 = dr;
    /* the far cruiser covers the sun for a while: the bay grows dim */
    S.cx -= 6.5 * dt; if (S.cx < (sc === 1 ? -40 : -190)) S.cx = 168; var sx = num3(k, 71, 54, 45), sy = num3(k, 9, 20, 27), ec = clamp((36 - MT.abs(S.cx - 71)) / 6, 0, 1) * D * MT.min(1, sunv * 1.2);
    var dim = 0.08 * ec + 0.06 * veil * D + 0.12 * sto; a = clamp((S.fl || 0), 0, 1);
    /* storms on the planet flash every five seconds or so, from a fixed row of places */
    S.ft += dt; if (S.ft > 5.6) { S.ft = 0; S.fn = (S.fn + 1) % 5; } q = S.ft; var fla = (smooth01(q, 0.1, 0.9) * (1 - smooth01(q, 1.1, 2.3)) + 0.5 * smooth01(q, 1.9, 2.5) * (1 - smooth01(q, 2.7, 4))) * smooth01(v[10], 0.3, 1), fst = (smooth01(q, 0.1, 0.8) * (1 - smooth01(q, 1, 2.6))) * smooth01(v[11], 0.5, 1);
    /* the cruiser's shadow follows it over the pier and the ships */
    b = val(SHW, w) * sunv * (D * 0.55 + U * 0.35); for (i = 0; i < 160; i++) { q = MT.abs(i - 26 - S.cx * 1.2 + 14); S.shd[i] = b < 0.01 ? 0 : b * (1 - smooth01(q, 24, 32)); }
    S.warm = lamp; S.dkn = dark; q = S.lhd; for (i = 0; i < 3; i++) { a = 0.62 * D + 0.66 * U + 0.72 * N; q[i] = hd[i] * a; S.lhl[i] = hl[i] + ([255, 244, 232][i] - hl[i]) * 0.6 * N; } S.lf0 = 0.12 * D + 0.42 * U + 0.36 * N; S.lsh = hd; lutFill(S, S.lhl, q, S.pcl[9], lamp * (0.35 + 0.65 * MT.max(dark, sto)), fro, MT.max(snow, 0)); S.wht = mix(hl, '#ffffff', 0.5 * D + 0.15); S.edg = mix(S.pcl[9], c2, 0.25); S.hc = mix(c1, c2, 0.5);
    /* ---- far to near ---- */
    skyPx(S, c0, c1, c2, sx, sy); a = N * 0.95 + U * 0.3 * (1 - veil) + 0.0; a *= 1 - veil * 0.8; if (a > 0.03) for (i = 0; i < S.star.length; i++) { q = S.star[i]; if (S.open[q.y * W + q.x]) { px(q.x, q.y, q.c > 0.7 ? '#ffe0b0' : '#e8f4ff', a * (q.x < 62 && q.y < 18 ? 0.5 : 1) * q.b * (0.85 + 0.15 * MT.sin(t * 0.7 + q.p))); if (q.big && q.x > 62) px(q.x + 1, q.y, '#e8f4ff', a * 0.5); } }
    if (sunv > 0.02 && N < 0.9) { a = sunv * (1 - N) * (1 - 0.55 * ec); glow(sx, sy, 20, mix('#fffbe0', '#ffd070', U), 0.8 * a); aaDisc(sx, sy, 5, mix('#fff2a0', '#ffd468', U), a); aaDisc(sx, sy, 3.4, '#fffdf0', a); }
    if (N > 0.05 && veil < 0.9) { a = smooth01(N, 0.2, 1) * (1 - veil); aaDisc(71, 8, 3.6, '#f4ecd8', a); aaDisc(72.6, 6.9, 2.7, mix(c0, c1, 0.6), a * 0.8); }
    if (v[9] > 0.01) comet(smooth01(v[9], 0.2, 1) * (0.9 - 0.2 * D), 88 - (t * 0.25 % 6), 6, mix(S.wht, c2, 0.3 * D));
    if (veil > 0.02) { S.vo += dt * (2 + 6 * sto); veilPx(S, veil * 0.92, mix(S.pcl[6], c2, 0.55), mix(c1, c2, 0.4), mix(c1, c0, 0.3), S.vo | 0); }
    if (S.cx < 170 && S.cx > -40) sprPx(S, S.sm.c, S.cx, 9, 0.9999, D * 0.4, U, N, 0, S.hc, 0.42, 0);
    S.rimC = mix(c2, '#ffffff', 0.7 * D + 0.25 * U + 0.35 * N); S.rimA = (0.95 * D + 0.75 * U + 0.8 * N); S.ngt = N; lightDir(S, num3(k, 0.32, -0.3, 0.05), sx, sy); S.r1 += dt * (1.5 + 2.2 * wind + sto); S.r2 += dt * (2.3 + 5 * wind + 2.5 * sto); q = mix(S.pcl[5], '#30448c', 0.5); a = val(COVER, w); planetPx(S, S.pcl[3], S.pcl[4], mix(S.pcl[5], S.pcl[4], 0.3), v[10] > 0.01 ? mix(S.pcl[6], '#ffffff', 0.5 * v[10] * (D + 0.4 * N)) : S.pcl[6], mix(q, c0, 0.55 * dark), S.L[0], S.L[1], S.L[2], S.r1, S.r2, 1.02 - a * 0.92, MT.max(wind * 0.6, 0.4 * v[3]), val(CYC, w), 0.3 * N + (0.14 + 0.24 * v[3]) * D + 0.12 * U + 0.2 * U * veil + 0.34 * U * v[10], (U * 0.95 + N * 0.75) * (1 - 0.5 * veil)); airPx(S, mix(c2, U > 0.3 ? S.pcl[9] : '#ffffff', 0.4), 0.95 - 0.3 * veil, S.L[3], S.L[4], 0.6 * D + 0.35 * U + 0.4 * N);
    rimPx(S, S.rimC, S.rimA, S.L[3], S.L[4]);
    a = val(AUR, w) * (N + 0.35 * U + D * MT.max(0.75 * sto, 0.3 * wind)); if (a > 0.03) auroraPx(S, a, C(sto > 0.5 ? '#7cffc0' : '#84ffd0'), C(sto > 0.5 ? '#ff70c8' : '#6cc4ff'));
    if (fla > 0.02) flashPx(S, fla, FLP[S.fn]); if (fst > 0.02) flashPx(S, fst * 0.8, FLP[(S.fn + 2) % 5]);
    /* a tug pushes a rock out of the harbour's way */
    S.rx -= 5.2 * dt; if (S.rx < -110) { if (sc < 10) { S.rx = 132; S.rice = sc === 7 ? 1 : 0; } else S.rx = -110; } if (S.rx > -20 && S.rx < 131) { y = 25 - 3 * MT.sin((S.rx + 10) / 45); q = S.rl; drawRock(S.rk, S.rx, y, 6.2, 0.4 + t * 0.12, 0.7 + t * 0.05, S.LR, S.rice ? rockLut(mix(S.wht, '#ffffff', 0.4), mix('#a8dcff', hl, 0.3), mix('#5c9ce0', hd, 0.4)) : rockLut(mix('#d8b4c8', hl, 0.4), mix('#a07ca8', hd, 0.4), mix('#5c4880', hd, 0.3))); sprPx(S, S.sm.y, S.rx + 11.5, y + 0.5, 0.9999, D, U, N, 0, S.hc, 0.12 + 0.4 * fog, 0); flameL(S.rx + 17, y + 1, 5 + 1.2 * MT.sin(t * 7)); }
    S.tx -= (S.tx > 60 ? 5.5 : 5.5) * dt; if (S.tx < -70) S.tx = 118; if (S.tx < 116 && S.tx > -8) { sprPx(S, S.sm.t, S.tx, 53 + 1.2 * MT.sin(t * 0.6), 0.9999, D, U, N, 0, S.hc, 0.08 + 0.4 * fog, 0); if (t * 0.7 % 1 < 0.5) flameL(S.tx + 5.5, 53.5 + 1.2 * MT.sin(t * 0.6), 3); }
    if (wind > 0.02 || sto > 0.02) { S.po += dt * (26 + 16 * sto); if (wind > 0.02) plasmaPx(S, wind * (0.95 - 0.1 * D), mix('#fffbd0', '#b0ffe0', N), mix(U > 0.4 ? '#ff9c50' : '#ffe070', '#40d8a8', N), S.po); if (sto > 0.02) plasmaPx(S, sto, C('#ffd8a0'), C('#ff5c80'), S.po); motes(S, t, MT.max(wind, sto * 0.8), mix('#fff4b0', '#ffd0b0', sto), 0.2); }
    a = sc > 4 && sc < 10 ? 1 : 0; if (a && S.lp !== sc && (first || S.np < 0.06)) { S.lp = sc; S.lk = sc - 5; } if (a && S.lp !== sc) a = 0; S.np = first ? a : clamp(S.np + (a ? S.since > 3 ? dt / 8 : 0 : -dt / 3.5), 0, 1); fallTick(S, MT.round(S.np * S.np * [46, 170, 62, 90, 92][S.lk]), S.lk, dt, first);
    q = mix(c2, '#ffffff', 0.72 - 0.2 * N); if (v[6] > 0 || S.wt[0].x > -13 || S.wt[1].x > -13 || S.wt[2].x > -13) b = 1; else b = 0; if (S.lk === 0 && S.np > 0.05) ripples(S, S.np, q); fallPx(S, true, q, S.wht); if (b) waiters(S, dt, sc === 6, first, D, U, N, 0.4 * fog); if (melt > 0.02) runnels(S, melt, q, S.wht);
    if (fog > 0.02) { S.fo += dt * 2.6; fogPx(S, fog * 0.86, mix(c2, S.pcl[6], 0.3), S.fo | 0, 0, 0); }
    for (i = 0; i < S.fleet.length; i++) if (S.fleet[i].ph === 0) shipDraw(S, S.fleet[i], D, U, N, dim, fog, snow, dt);
    if (dr > 0.005) doorPx(S, dr, mix(mix('#ff7868', '#ffb090', 0.4 * fst), c2, 0.3), D);
    for (i = 0; i < S.fleet.length; i++) if (S.fleet[i].ph > 0) shipDraw(S, S.fleet[i], D, U, N, dim, fog, snow, dt);
    clampPx(S, S.cl, D, U, N, dim); for (i = 0; i < S.belt.length; i++) sprPx(S, S.bs[S.belt[i].c], S.belt[i].x, 42.5, 0.9999, D, U, N, dim, S.hc, 0, 0);
    placePx(S, D, U, N, dim, S.fbl, S.burnE * 0.75, C(sto > 0.5 ? '#ff9ca8' : '#f0e0ff'), 0.42 * MT.max(fla, fst)); beltPx(S, D, U, N, dim); liftPx(S, D, U, N, dim);
    if (ice > 0.02) iciclePx(S, ice, mix(S.wht, '#b8dcff', 0.3), t); if (snow > 0.02 || hail > 0.02 || slu > 0.02) capsPx(S, snow, hail, slu, S.wht, mix(S.wht, hd, 0.4), mix(hl, hd, 0.35));
    lampsPx(S, lamp, t, sto, dark, S.inb); armPx(S, D, U, N, dim, snow);
    /* light in the air */
    a = val(RAY, w) * U; if (a > 0.02) rayPx(S, S.ryc, a * 0.55);
    a = val(BEAM, w) * (0.28 * N + 0.2 * U + 0.24 * fog); if (a > 0.02) { beamPx(53.5, 38, -0.12 + 0.3 * MT.sin(t * 0.35), 0.17, 58, C('#fff0c0'), a * 1.6); beamPx(SHX - 5, 11, 2.55 + 0.28 * MT.sin(t * 0.27 + 2), 0.16, 62, C('#d0f0ff'), a * 1.25); if (N > 0.05) { for (i = 0; i < 4; i++) beamPx(61 + i * 12, 53, PI / 2, 0.7, 11, C('#ffd890'), N * 0.4); } }
    fallPx(S, false, mix(S.wht, hd, 0.3), S.wht); puffs(S, dt, S.wht);
    if (S.spk > 0) for (i = 0; i < 2; i++) { a = hsh(t * 31 + i * 7); if (hsh(t * 17 + i) < 0.5) puff(S, i ? 91 : 65, 40, (a - 0.5) * 34, -6 - 20 * hsh(t * 13 + i), 0.55 + a * 0.5, 1); }
    if (fog > 0.02) fogPx(S, fog * 0.34, mix(c2, S.pcl[6], 0.4), S.fo * 1.9 | 0, 29, 22);
  }
});
function init(S, sc, k) {
  var i; S.v = new Float64Array(12); S.vg = new Float64Array(12); S.w = new Float64Array(12); S.wg = new Float64Array(12); S.dw = new Float64Array(3); S.v[sc] = S.vg[sc] = 1; S.sc = sc; S.since = 99 + 1e-9; S.el = k.el; S.clk = 0.5 + 1e-9; S.pcl = []; for (i = 0; i < 10; i++) S.pcl.push(rgb3());
  S.lut = new Float32Array(MAT.length * NL * 3); S.skl = new Float32Array(72); S.shd = new Float32Array(260); S.lhl = rgb3(); S.lhd = rgb3(); S.L = new Float64Array(5); S.LR = [0.5, -0.6, 0.6]; S.wht = rgb3(); S.edg = rgb3(); S.hc = rgb3(); S.fbl = C('#c0ecff'); S.ryc = C('#ffc468'); S.warm = 1e-9;
  S.fleet = []; S.nc = 0; S.belt = []; S.bm = 1e-9; S.arm = { x: 90 + 1e-9, y: 20 + 1e-9, v: 1e-9, st: 0, w: 1e-9, i: 0, hold: -1, g: 1 - 1e-9, o: 1e-9, p: TOOL[sc] ? 1 - 1e-9 : 1e-9, tool: TOOL[sc] }; if (TOOL[sc] > 2) { S.arm.x = 78.5; S.arm.y = 15.5; }; S.wt = [{ x: -13.5, v: 1e-9 }, { x: -13.5, v: 1e-9 }, { x: -13.5, v: 1e-9 }]; S.lift = { p: 0.3 + 1e-9, c: 8, k: 1 }; S.cl = 1 - 1e-9; S.spk = 1e-9; S.burn = 1e-9; S.burnE = 1e-9; S.brk = 0; S.inb = 0; S.dk = null;
  S.fleet.push(newShip(S, CALL[sc][0], 2)); i = S.fleet[0]; i.x = BAX; i.y = dockY(S, i); i.z = 1; i.sn = sc === 9 || sc === 7 ? 1 : 0; S.dk = i;
  S.dr0 = 1e-9; S.wind = 1e-9; S.ice = 1e-9; S.hail = 1e-9; S.wav = new Float64Array(W); for (i = 0; i < W; i++) S.wav[i] = 3 * MT.sin(i * 0.06); S.pf = []; S.pt = [];  S.np = 1e-9; S.lk = 0; S.lp = 5; S.cx = [40.5, 150.5, -60.5, -120.5, -30.5, -150.5, -90.5, -130.5, -40.5, -100.5, -170.5, -190.5][sc]; S.rice = sc === 7 ? 1 : 0; S.rx = [60.5, -40.5, 128.5, 100.5, 90.5, 20.5, -20.5, 104.5, 30.5, -70.5, -110.5, -110.5][sc]; S.tx = 70.5 - sc * 9; S.vo = 1e-9; S.fo = 1e-9; S.po = 1e-9; S.r1 = 1e-9; S.r2 = 1e-9; S.ft = 5 + 1e-9; S.fn = 0; S.fl = 1e-9;
}
function lightDir(S, z, sx, sy) { var x = sx - PX, y = sy - PY, d = MT.sqrt(x * x + y * y) || 1, r = MT.sqrt(1 - z * z), L = S.L; if (d < 6) { x = 0.8; y = -0.6; d = 1; } x /= d; y /= d; L[0] = x * r; L[1] = y * r; L[2] = z; L[3] = x; L[4] = y; S.LR = [x, y, MT.max(0.15, z)]; }
function shipDraw(S, o, D, U, N, dim, fog, snow, dt) {
  var s = o.s, h = (1 - o.z) * (0.25 + 0.55 * fog) + 0.1 * fog, t = S.clk, i, j, n, x, y, X = o.x, Y = o.y, q = S.sh[o.k], k = o.z; if (o.ph === 2 || o.ph === 1) { X = BAX; if (S.wind > 0.3 && o.ph === 2) Y += MT.round(0.9 * MT.sin(t * 1.5) * S.wind); } if (o.ph === 4 && o.t < 0.02) S.spk = 0;
  if (o.ph === 0) { flameS(X - s.w / 2 * k, Y + (q.ey - s.h / 2) * k, (o.t < 7 ? 1 : MT.max(0, 1 - (o.t - 7) / 1.5)) * k, t); if (o.t > 7 && o.t < 10.6 && hsh(MT.floor(t * 12)) < 0.6) puff(S, X + (s.w / 2 - 3) * k, Y + 1, 9 + 6 * hsh(t), 5 * (hsh(t * 3) - 0.5), 0.8, 0); }
  if (o.ph === 3 && hsh(MT.floor(t * 12)) < 0.6) puff(S, X + (hsh(t * 5) - 0.5) * 36, 44, 8 * (hsh(t * 7) - 0.5), 4, 0.7, 0);
  if (o.ph === 4) { flame(X - s.w / 2, Y + q.ey - s.h / 2, S.burn > 0.01 ? MT.min(1, o.t / 1.4) : 0, t); }
  sprPx(S, s, X, Y, k > 0.999 ? 0.9999 : k, D, U, N, dim * k, S.hc, h, 0);
  if (S.ice > 0.05 && k > 0.999 && o.ph < 4) for (i = 5; i < s.w - 6; i++) { n = hsh(i * 2.9); if (n < 0.45) continue; for (j = s.h - 1; j > 0 && !s.m[j * s.w + i]; j--); for (y = 1; y < S.ice * (n - 0.3) * 8; y++) px(X - s.w / 2 + i, Y - s.h / 2 + j + y, '#f0f8ff', 0.95); }
  if (fog > 0.05) { q = X + s.w / 2 * k - 2; beamPx(q, Y - 1, 0.1, 0.2, 14 + 24 * k, C('#fff2c0'), 0.7 * fog); glow(q, Y - 1, 5, '#fff2c0', fog * 0.9); }
  if (S.wind > 0.05 && k > 0.6) for (i = 0; i < 64; i++) { n = -1.75 + i * 0.029; j = MT.min(1, S.wind * (1.1 + 0.6 * MT.sin(t * 2.2 - i * 0.16)) * MT.sin(i / 63 * PI)); x = X + (s.w / 2 + 5) * k * MT.cos(n); y = Y + 15 * k * MT.sin(n); px(x, y, '#fffbd8', j); px(x, y - 1, '#ffe890', j * 0.8); px(x + 1, y - 2, '#ff9a48', j * 0.55); px(x - 1, y + 1, '#ffffff', j * 0.35); }
  o.sn = clamp(o.sn + ((snow > 0.3 || S.hail > 0.3) && o.ph === 2 ? dt / 12 : o.ph === 4 || snow < 0.3 && S.hail < 0.3 ? -dt / 4 : 0), 0, 1); if (o.sn > 0.03 && k > 0.999) { shipSnow(S, o, S.wht, o.sn, 1); if (o.ph === 4 && hsh(t * 9) < 0.6) puff(S, X - 10 + 30 * (hsh(t * 3) - 0.5), Y - 6, -14, 6, 1, 0); }
}
function flameS(x, y, p, t) { var i, n = 4 + 8 * p; if (p < 0.03) return; for (i = 0; i < n; i++) { px(x - i, y, i < n * 0.4 ? '#ffffff' : '#7cc8ff', (1 - i / n) * MT.min(1, p * 1.6)); if (p > 0.5 && i < n * 0.6) { px(x - i, y - 1, '#a8e0ff', (1 - i / n) * 0.6); px(x - i, y + 1, '#a8e0ff', (1 - i / n) * 0.6); } } }
function flameL(x, y, n) { for (var i = 0; i < n; i++) { px(x + i, y, i < 2 ? '#ffffff' : '#88d4ff', 1 - i / n); if (i < n * 0.5) px(x + i, y + 1, '#88d4ff', 0.6); } }
function beltPx(S, D, U, N, dim) { var x, l = lt(S, 15, D * 0.6 + U * 0.5 + N * 0.5), h = S.bm | 0; for (x = 54; x < 107; x++) if (((x - h) % 5 + 5) % 5 < 1) px(x, 47, l, 1); }
/* boxes ride up and down in the glass shaft */
function liftPx(S, D, U, N, dim) { var L = S.lift, y = L.p < 0.5 ? L.p * 2 : 2 - L.p * 2, m = [8, 10, 7, 9, 14][L.k], a, i, j, l, c; y = MT.round(5 + 42 * smooth01(y, 0.04, 0.92)); a = D * 0.85 + U * 0.55 + N * 0.75 - dim; if (y > 8) rect(118, y + 6, 8, 1, lt(S, 12, a), 1); for (j = MT.max(0, 14 - y); j < 6; j++) for (i = 0; i < 6; i++) { l = j === 0 ? a + 0.3 : i % 2 && j > 1 && j < 5 ? a - 0.35 : a; px(119 + i, y + j, lt(S, m, l), 1); } if (y > 14) for (j = 14; j < y; j++) px(121, j, lt(S, 12, a - 0.3), 1); }
/* rib lamps: they run towards the pier while a ship comes in, and turn red in the solar storm */
function lampsPx(S, lamp, t, sto, dark, inb) { var i, q, a, r = S.run = (S.run === undefined ? 0 : S.run) + (inb - (S.run || 0)) * 0.03, c = mix(mix('#ffd890', '#7cf0ff', r), '#ff4c58', sto), e; for (i = 0; i < S.la.length; i++) { q = S.la[i]; e = (t * 0.8 - q[2] * 0.09) % 1; if (e < 0) e += 1; a = 0.45 + 0.35 * lamp + r * (1 - e) * 0.35; if (sto > 0.3) a = 0.5 + 0.5 * MT.sin(t * 3 + q[2]) * sto; if (q[0] < 62 && q[1] < 18) a *= 0.7; px(q[0], q[1], c, a); px(q[0] + (q[0] < 57 ? -1 : 1), q[1], c, a * 0.8); if (dark > 0.3 || lamp > 0.6) glow(q[0], q[1], 4, c, a * 0.4 * lamp); } if (lamp > 0.3) { glow(53, 37, 5, '#ffe0a0', 0.6 * lamp); for (i = 0; i < 4; i++) glow(61 + i * 12, 53, 4, '#ffd080', 0.45 * lamp * (0.4 + 0.6 * dark)); } }
