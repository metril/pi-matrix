/* Mars: the great canyon. A banded red and violet wall steps away from the right into the distance, an old dry river bed winds over the floor, dark-rippled dunes lie in front.
   Two machines live here: a six-wheeled rover on its lane and a little helicopter that hops between rock ledges. Nobody else, no buildings.
   Fixed: far mesas, three wall spurs, landslide lobe, river bed, rock ledges on the right, flat rock on the left, dunes, a stone on the lane.
   Dusk: a small white sun with its blue glow sets in the canyon mouth (30, 33). Night: Phobos and Deimos, light from the upper right. */
var IX = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
/* sky top, middle, low | rock light, dark | violet rock | ground light, dark | cloud, dust or ice light, dark | glow round the sun ; day / dusk / night */
var PAL = [
  ['dca47c f2c89c fdeacc f4946c 944060 9c5894 f6a672 b45c5c fff8f0 e8c8b8 fffbe8', '54385c 94647c d4a898 e08068 402850 64407c c8746c 4c3054 a0c4e8 5c5078 84d0ff', '0c1038 262a64 6460a0 8874b8 28204c 5c4c98 8070ac 302854 7078b0 2c2858 a8b0e0'],
  ['c4a4c0 e8c8c8 fdf0e0 f8987c 8c4468 9868a8 fbae88 b0606c ffffff b4c0e0 fffbf0', '2c5078 7498a4 f0d4a8 ec9470 44305c 6c5088 d89070 503860 fff0d0 7c88a8 b0ecff', '101c50 304480 7c8cb4 8c8cbc 2c2c5c 5c60a4 848cbc 303464 b8c8ec 48548c b0c0e8'],
  ['e4b058 f5d284 fff2bc fb9c58 a84c40 b8687c fdbc68 c87048 ffe8b0 dca05c fffbe0', '883c38 d07848 fac87c f49450 642c3c 904860 e8984c 74383c ffd098 a05044 64c4fc', '2c1c40 684260 b47c74 ac7078 3c2040 74487c b47c78 482a48 cc9884 5c3450 c89890'],
  ['aca0b8 c4b8c8 e6dade cc8084 744470 806098 d69690 8c5c78 e0d8e4 a498b4 f4ecf4', '303a58 68708c e4ccb4 b07888 38284c 5c4c78 a87e84 40345a a0a0b8 444864 90b8d8', '181c36 444a70 a8a8c0 9480a4 281f42 544c7c 9084a8 2a2648 8c88ac 2a2a48 8890b0'],
  ['c8bccc e0d4dc f8f0f0 dc9898 986c88 9c7cac e0aca4 a87c8c ffffff dcd0dc ffffff', '646084 a098b4 dce0ec a87c8c 544868 7868a0 b08c94 645878 ecf4fc 9c98b8 c0e8ff', '2c3860 5c6c9c a8b8d8 8c84ac 40406c 6468a4 9090b8 444874 b4c4e4 6070a0 b0c4e8'],
  ['94a4cc b0bcdc dcdeec bc6c7c 583870 685498 c07c80 704870 dce4f8 8494c4 f8f8ff', '2c3c70 5c70a4 acc0dc 985c7c 302854 4c4888 8c647c 383460 a8bce0 485490 90d4ff', '0c1a48 2c4688 88a8d4 7c78b8 1c1e48 4450a0 7c84c0 202858 88a8dc 203068 88a4d8'],
  ['d8904c eeb464 fad88c ec8c54 984444 a85c70 f4ac5c b06840 ffe4a4 d08c50 fff0c0', '6c3038 ac5c3c e8a85c d0743c 582838 7c3c58 d48848 643440 f4b464 7c3c40 88ccd8', '301828 683844 b46c54 ac6454 3c1c34 6c3c60 b47454 44243c d49460 4c2830 b08870'],
  ['a4c4ec cce0f6 fdfaf2 fba08c 9c5478 a070b4 f6baa8 b87084 ffffff aac4ea ffffff', '285490 78a8d0 f2f2e2 d89494 483c70 6c60a4 d0a4a8 54487c f8ffff 7898c8 d0f8ff', '103468 3c70a4 98ccdc 8488b4 28346c 5468b0 90a8c8 304078 bce4f8 406898 b0d8f0'],
  ['9488a4 aea2b4 d0c4ca ac707c 604468 705c90 ac8c94 74587c dcdce8 9894b4 e8e4ec', '34344c 64607c ac9ca4 886074 382c48 544870 887484 443850 a4a4b8 444460 90b0cc', '202034 484866 80849c 6c6484 282440 505080 747490 30304c 8c90ac 34344c 8090b0'],
  ['d4accc ecccde fdeeee ec9ca4 905c88 a478b8 f4b8b8 a870a0 ffffff dcc4e2 fffbf8', '6c4c90 c08cb4 fad4d2 d0849c 543c70 785ca4 d49cac 6c5090 ffe4ec a880b4 a0dcff', '283064 6864a4 c0b0d0 8880b8 383468 6464b0 8c84c0 484888 c8c4f0 6464a4 c0b8e8'],
  ['8c8ccc dcacc0 ffe8a4 f48464 7c3c70 9054a0 f89c6c 945080 f8c0a0 80507c fff8d8', '301c58 98407c ffa47c d0606c 381c54 603480 c06474 44245c e88c84 4c2460 78b8ff', '200c48 5c3090 b864a0 94549c 2c1450 583494 9058a0 34185c b868a8 401c60 a878d0'],
  ['8c4844 b45f4a e4945c b85c4a 6c3440 7c405c c87450 783c40 e0905c 8c4440 ffc890', '341620 7c302c dc7844 a04a3c 2c141e 482440 b85e42 381a28 d07848 4c2028 f0ac80', '1c0a1c 5c2634 b8604a 985250 28101f 442444 a86454 301628 b0604c 381428 d08c74']
].map(function (r) { return r.map(function (s) { return s.split(' ').map(function (h) { return C('#' + h).slice(); }); }); });
/* per weather: light contrast, haze, overcast, sun seen, stars, sand streamers, cover of ice on the ground */
var CTR = [1, 1, 0.95, 0.66, 0.6, 0.62, 0.8, 1.05, 0.5, 0.75, 1.05, 0.45], HAZ = [1, 0.95, 1.15, 0.85, 1.3, 1, 1.5, 0.7, 1.2, 1.15, 0.75, 1.9],
  OVC = [0, 0, 0, 1, 0.6, 1, 0.5, 0, 1, 0.8, 0, 0], SUN = [1, 1, 0.9, 0, 0, 0, 0, 1, 0, 0, 1, 0], STA = [1, 0.7, 0.45, 0, 0, 0, 0, 0.75, 0, 0.1, 0.6, 0],
  STR = [0.35, 0.3, 1, 0.12, 0, 0.05, 0.5, 0.15, 0.1, 0.1, 0.12, 1], COV = [0, 0, 0, 0, 0, 0, 0, 0.34, 0.47, 0.88, 0, 0];
var N2 = 256, LAY = new Uint8Array(8192), TYP = new Uint8Array(8192), SHD = new Float32Array(8192), SHU = new Float32Array(8192), SHN = new Float32Array(8192), HOLD = new Float32Array(8192), RIP = new Float32Array(8192), STO = new Float32Array(8192), STI = new Uint8Array(8192);
var NA, NB, NC, ND, RIMS = [null, null, new Float32Array(128), new Float32Array(128), new Float32Array(128)], MADE = 0;
function kn(x, s) { var i = MT.floor(x), f = x - i; f = f * f * (3 - 2 * f); return hsh(i + s * 131) * (1 - f) + hsh(i + 1 + s * 131) * f; }
function pw(a, x) { for (var i = 1; i < a.length; i++) if (x <= a[i][0]) { var t = (x - a[i - 1][0]) / (a[i][0] - a[i - 1][0]); return a[i - 1][1] + (a[i][1] - a[i - 1][1]) * (t < 0 ? 0 : t); } return a[a.length - 1][1]; }
function put(x, y, l, t, d, u, n, h) { if (x < 0 || x > 127 || y < 0 || y > 63) return; var p = y * 128 + x; LAY[p] = l; TYP[p] = t; SHD[p] = d; SHU[p] = u; SHN[p] = n; HOLD[p] = h; RIP[p] = -1; }
/* one spur of the wall: rim height, foot, where its nose stands, how far its foot reaches out, ribs [x of crest, x of the gully after it] */
var PRF = [[0, 0], [0.09, 0.02], [0.24, 0.1], [0.26, 0.2], [0.42, 0.27], [0.45, 0.38], [0.57, 0.45], [0.7, 0.62], [0.85, 0.82], [1, 1]];
/* how wide the shaded side of a buttress is on its way down */
var FLU = [[0, 0.3], [0.2, 0.75], [0.3, 1], [0.55, 0.9], [0.75, 0.55], [1, 0.12]], FL2 = [[0, 0], [0.23, 0], [0.27, 0.7], [0.45, 1.1], [0.7, 0.8], [1, 0.3]];
function spur(l, rim, foot, x0, wd, ribs, amp) {
  for (var x = 0; x < 128; x++) {
    var rx = rim(x), fx = foot(x), first = 1;
    for (var y = MT.max(0, MT.floor(rx)); y <= fx; y++) {
      var d = (y - rx) / (fx - rx); if (d < 0) d = 0;
      var e = x0 - wd * pw(PRF, d) + (kn(y * 0.45, l) - 0.5) * 2; if (x < e) continue;
      if (first && RIMS[l]) { if (!RIMS[l][x]) RIMS[l][x] = y; } first = 0;
      var tal = d > 0.57, wob = d + 0.018 * MT.sin(x / 9 + l * 2) + 0.012 * MT.sin(x / 3.7 + l), ty = tal ? 3 : wob < 0.09 ? 1 : wob < 0.2 ? 0 : wob < 0.28 ? 2 : wob < 0.4 ? 0 : wob < 0.46 ? 1 : 2;
      var i, lit = 1, edge = 9, sx = x + (d - 0.4) * 3 * (l === 4 ? 1.6 : 1) + (kn(y * 0.7, l + 7) - 0.5) * 1.3;
      for (i = 0; i < ribs.length; i++) { var g0 = ribs[i][0] - (i % 2 ? 1.6 : 0.4) * d, wg = (ribs[i][1] - ribs[i][0]) * pw(i % 3 === 1 ? FL2 : FLU, d) * 1.25; if (sx >= g0 && sx < g0 + wg) lit = 0; edge = MT.min(edge, MT.abs(sx - g0), MT.abs(sx - g0 - wg)); }
      var nose = x - e < wd * 0.28 + 2, k = tal ? 0.62 : 1, dd, uu, nn, hh;
      if (nose) lit = 1;
      dd = lit ? 4.35 : 4.35 - 2.5 * k * amp; uu = lit ? (nose ? 5.2 : 4.1) - (tal ? 0.5 : 0) : 1.15; nn = lit ? 1.3 : 3.5 - (tal ? 0.6 : 0);
      if (tal) { var g = NB[(y * 1 | 0) * 256 + ((x * 3 - y * 2 + 512) & 255)]; dd += (g - 0.5) * 1.2; uu += (g - 0.5) * 1.1; nn += (g - 0.5); dd -= (d - 0.57) * 0.8; }
      if (d < 0.09) { dd += 0.9; uu += 0.5; nn += 1.4; }
      var led = MT.abs(wob - 0.25) < 0.028 || MT.abs(wob - 0.435) < 0.028, und = !led && (MT.abs(wob - 0.31) < 0.025 || MT.abs(wob - 0.495) < 0.025 || MT.abs(wob - 0.115) < 0.02);
      if (led) { dd += 0.8; nn += 1; uu += 0.3; } if (und) { dd -= 0.9; nn -= 0.7; uu -= 0.6; }
      hh = d < 0.09 ? 0.05 + 0.2 * kn(x / 3.1, 81 + l) + 0.05 * (d < 0.05 ? 0 : 1) : led ? 0.12 + 0.18 * kn(x / 2.7, 84 + l) : tal ? 0.36 + (lit ? 0.18 : 0) + NB[y * 256 + x * 2] * 0.25 - (d - 0.57) * 0.3 : 1.2;
      put(x, y, l, ty, dd, uu, nn, hh);
    }
  }
}
function ground() {
  var x, y, p, i, t, q;
  for (y = 36; y < 64; y++) for (x = 0; x < 128; x++) {
    var n = NA[((y * 2 - 60) & 63) * 256 + ((x * 0.9 + 40) | 0)], l = y < 41 ? 6 : y < 46 ? 7 : 8, s = 3.55 + (n - 0.5) * 2.4;
    put(x, y, l, 4, s, s - 0.95 + (n > 0.62 ? 1 : 0), s - 1.2, 0.3 + NB[y * 256 + x] * 0.34 + (n - 0.5) * 0.3);
  }
  /* the old river: a pale bed between cut banks, winding towards the viewer */
  for (y = 38; y < 53; y++) {
    q = (y - 38) / 15; var cx = pw([[38, 33], [39, 40], [40, 53], [41, 60], [42, 57], [43, 46], [44, 33], [45, 25], [46, 24], [47, 30], [48, 41], [49, 52], [50, 60], [51, 66], [52, 70]], y + 1e-6), w = 2 + q * 7 + (y === 40 || y === 43 || y === 44 || y === 48 ? 3 + q * 3 : 0);
    for (x = MT.round(cx - w); x <= cx + w; x++) { if (x < 0) continue; p = y * 128 + x; TYP[p] = 5; t = (x - cx) / w; SHD[p] = 4.3 + (t < -0.72 ? -1.7 : t > 0.8 ? 0.7 : 0); SHU[p] = 4 + (t < -0.72 ? -2.4 : t > 0.8 ? 1 : 0); SHN[p] = 3 + (t > 0.8 ? -1.3 : t < -0.72 ? 0.8 : 0); HOLD[p] = 0.22 + NB[y * 256 + x] * 0.24; }
  }
  /* an old impact bowl on the left */
  for (y = 40; y < 46; y++) for (x = 1; x < 16; x++) { var a = (x - 8) / 7, b = (y - 42.5) / 2.3, r = a * a + b * b; if (r < 1.1) { p = y * 128 + x; q = r > 0.62 ? (b < 0 || a > 0.5 ? 4.9 : 3.9) : (a < 0 ? 1.9 : 3.2); SHD[p] = q; SHU[p] = r > 0.62 ? 3.6 : a < 0 ? 1 : 3.8; SHN[p] = r > 0.62 ? 3.4 : a > 0 ? 0.9 : 2.8; TYP[p] = 4; HOLD[p] = r > 0.62 ? 0.5 : 0.2; } }
}
/* sand dune: top line, crest that snakes down from its peak, smooth dark lee side, rippled windward side */
function dune(xa, xp, xb, yp, yb, lee) {
  for (var x = MT.max(0, xa); x < MT.min(128, xb); x++) {
    var t = x < xp ? (x - xa) / (xp - xa) : (xb - x) / (xb - xp), top = MT.round(yb - (yb - yp) * (t * t * (3 - 2 * t)));
    for (var y = top; y < 64; y++) {
      var d = y - top, c = xp + (y - yp) * 1.5 + 2.6 * MT.sin((y - yp) * 0.62 + xp), le = x > c && x < c + lee + (y - yp) * 1.2, near = MT.abs(x - c) < 1.1;
      put(x, y, 8, le ? 6 : 7, le ? 2.1 + (x - c) / (lee + 6) * 1.3 : near ? 4.9 : d < 1 ? 4.6 : 3.95, le ? 0.9 : near ? 5 : d < 1 ? 4.5 : 3.2, le ? 3 : near ? 4 : d < 1 ? 3.6 : 1.9, (le ? 0.62 : 0.3) + NB[y * 256 + x] * 0.24);
      if (!le && !near && d > 0) RIP[y * 128 + x] = ((x - c) * 0.16 + (y - yp) * 0.36 + 0.35 * MT.sin(x * 0.21 + xp) + 40) % 1;
    }
  }
}
/* rock steps on the right where the helicopter lands: [left edge, top, bottom] */
var STEP = [[118, 33, 41], [109, 40, 48], [100, 46, 56]];
function outcrop() {
  STEP.forEach(function (s, n) {
    for (var y = s[1]; y < s[2]; y++) for (var x = s[0] + MT.round((kn(y * 0.8, 20 + n) - 0.5) * 2 - (y - s[1]) * 0.25); x < 128; x++) {
      var d = y - s[1], crack = MT.abs(x - (s[0] + 5 + 3 * hsh(n)) - d * 0.3) < 0.6 || MT.abs(x - (s[0] + 14 + n) + d * 0.2) < 0.6, side = x - s[0] < 3;
      put(x, y, 5, d < 1 ? 1 : (d + n) % 5 === 3 ? 2 : d % 5 === 4 ? 1 : 0, d < 1 ? 5.2 : side ? 4.3 : crack ? 1.4 : d < 2 ? 2.3 : 3.1, d < 1 ? 3.6 : side ? 5.2 : crack ? 0.4 : 1.7, d < 1 ? 4.6 : side ? 1 : crack ? 0.6 : 2.2, d < 1 ? 0.05 + 0.22 * kn(x / 2.6, 88 + n) : d < 2 && s[0] < 118 ? 0.55 + 0.25 * kn(x / 3, 89 + n) : 1.2);
    }
  });
  for (var y = 46; y < 51; y++) for (var x = 10 - (y - 46) * 0.7 | 0; x < 24 + (y - 46) * 0.6; x++) put(x, y, 5, y < 47 ? 1 : y === 49 ? 2 : 0, y < 47 ? 5 : x < 12 ? 4 : x > 21 ? 1.8 : 3, y < 47 ? 3.8 : x < 12 ? 5 : 1.4, y < 47 ? 4.2 : x > 20 ? 3.2 : 1.6, y < 47 ? 0.06 + 0.2 * kn(x / 2.6, 93) : 1.2);
}
function stone(x, y, w, h) { for (var j = 0; j < h; j++) for (var i = 0; i < w - (j ? 0 : 1); i++) put(x + i, y - h + 1 + j, 5, 0, i === 0 || j === 0 ? 4.6 : 1.8, i === 0 ? 5 : 1, j === 0 ? 3.8 : 1.2, j === 0 ? 0.15 : 0.9); }
/* damp fingers down the slopes: [layer, x, top, length, lean] */
var DAMP = [[3, 67, 29, 10, -0.2], [3, 72, 28, 14, -0.1], [3, 78, 29, 12, 0.1], [3, 84, 29, 13, -0.15], [2, 50, 31, 6, -0.2], [2, 57, 30, 8, 0], [2, 61, 31, 7, 0.1], [4, 92, 32, 13, -0.4], [4, 97, 28, 17, -0.2], [4, 103, 29, 16, 0.05], [4, 108, 27, 13, 0.1], [4, 115, 27, 9, 0], [4, 121, 24, 8, 0.1], [5, 112, 41, 6, 0], [5, 105, 47, 7, 0], [5, 121, 34, 6, 0], [3, 88, 30, 11, 0]];
function make() {
  MADE = 1; NA = tile(41, 7, 5); NB = tile(77, 16, 14); NC = tile(5, 3, 9); ND = tile(23, 10, 4);
  ground();
  spur(1, function (x) { return pw([[0, 31], [3, 30], [15, 30.4], [18, 33], [21, 35], [38, 35.6], [41, 34], [43, 31.6], [52, 31.2], [128, 31]], x) + (kn(x * 0.3, 3) - 0.5) * 0.8; }, function () { return 37; }, -9, 5, [[7, 11], [16, 21], [48, 60]], 0.7);
  spur(2, function (x) { return 24.5 - (x - 44) * 0.03 + (kn(x * 0.16, 9) - 0.5) * 1.4; }, function (x) { return 39 + (kn(x * 0.2, 4) - 0.5) * 1.5; }, 52, 13, [[56, 58], [61, 65], [70, 75]], 0.85);
  spur(3, function (x) { return 18.2 - (x - 66) * 0.05 + (kn(x * 0.13, 12) - 0.5) * 1.8; }, function (x) { return 42.4 + (kn(x * 0.17, 5) - 0.5) * 2; }, 70, 15, [[74, 77], [81, 86], [89, 93], [98, 104]], 1);
  spur(4, function (x) { return 10.6 - (x - 96) * 0.07 + (kn(x * 0.1, 15) - 0.5) * 1.6; }, function (x) { return 47.5 + (kn(x * 0.15, 6) - 0.5) * 2; }, 99, 13, [[102, 105], [110, 116], [120, 123]], 1.05);
  /* an old landslide: a pale lobe under a bite in the middle spur */
  for (var y = 33; y < 46; y++) { var w = 1.5 + (y - 33) * 0.62 + (kn(y, 30) - 0.5) * 1.4, cx = 79.5 - (y - 33) * 0.18; for (var x = MT.round(cx - w); x <= cx + w; x++) { var p = y * 128 + x; if (LAY[p] === 4) continue; var t = (x - cx) / w; TYP[p] = 3; SHD[p] = t < 0.25 ? 4.7 : t < 0.7 ? 3.6 : 2.4; SHU[p] = t < 0 ? 4.6 : 1.8; SHN[p] = t > 0.2 ? 3.2 : 1.6; } }
  outcrop(); stone(57, 50, 4, 1); stone(35, 47, 3, 2); stone(91, 48, 3, 2); stone(63, 45, 2, 1); stone(97, 52, 4, 2); stone(76, 46, 3, 1);
  dune(-22, 31, 70, 53, 60, 9); dune(60, 86, 112, 55, 62, 7); dune(98, 121, 150, 56, 61, 8);
  STO.fill(9);
  DAMP.forEach(function (q, n) { for (var j = 0; j <= q[3]; j++) { var x = q[1] + q[4] * j + (kn(j * 0.22, 50 + n) - 0.5) * 2.4, wd = j < 2 ? 1 : j < q[3] - 2 ? (n % 3 ? 2 : 3) : n % 3 ? 1 : 2; for (var i = 0; i < wd; i++) { var p = (q[2] + j) * 128 + MT.round(x) + i; if (LAY[p] === q[0]) { STO[p] = j / q[3]; STI[p] = n; } } } });
  mkCirrus(); mkPel(); mkWall(); mkSky();
}
/* ---------- sky ---------- */
var GD = new Float32Array(8192), GU = new Float32Array(8192), CIR = new Uint8Array(256 * 26), PEL = new Uint8Array(128 * 18);
function mkSky() { for (var y = 0; y < 48; y++) for (var x = 0; x < 128; x++) { var a = MT.sqrt((x - 74) * (x - 74) + (y - 8) * (y - 8) * 1.2), b = MT.sqrt((x - 30) * (x - 30) * 0.75 + (y - 33) * (y - 33) * 1.5); GD[y * 128 + x] = MT.max(0, 1 - a / 30); GU[y * 128 + x] = MT.max(0, 1 - b / 46); } }
/* ice clouds: long bodies with a flat base, a stepped top and frayed ends; 1 lit, 2 half, 3 base; bits above: how soon the cloud grows */
function mkCirrus() {
  [[46, 15, 40, 9], [128, 11, 27, 6], [205, 17, 36, 8]].forEach(function (c, n) {
    for (var i = -c[2]; i <= c[2]; i++) {
      var u = i / c[2], h = c[3] * MT.pow(1 - MT.abs(u), 0.7) * (0.55 + 0.6 * kn((i + n * 60) / 6.5, 60 + n)) * (u < 0 ? 0.8 + 0.5 * MT.max(0, 1 - MT.abs(u + 0.25) * 3) : 0.75), x = (c[0] + i + 256) & 255, top = MT.round(c[1] - h), bs = c[1] + MT.round(kn(i / 9, 70 + n) * 1.4 - (1 - MT.abs(u)) * 0.4);
      if (h < 0.7) continue;
      for (var y = top; y <= bs; y++) { var d = y - top, r = MT.min(d, 9) / (h + 1), tone = d < 1 + h * 0.34 + kn(i / 5, 90 + n) * 1.6 ? 1 : y < bs ? 2 : 3; if (h < 2.4 && tone > 1) tone = 2; CIR[y * 256 + x] = tone + 4 * MT.min(60, MT.floor(MT.abs(u) * 40 + r * 14)); }
    }
  });
}
/* the one tall cold cloud the pellets come from: flat base, stepped tower leaning to the left, frayed right end */
function mkPel() {
  var T = [[54, 12], [58, 10], [62, 9], [65, 5.5], [71, 4.5], [74, 1.5], [83, 0.5], [88, 2.5], [92, 5], [99, 5.5], [104, 8.5], [112, 10], [119, 12]], x, y;
  for (x = 54; x < 119; x++) { var t = pw(T, x) + (kn(x / 2.6, 44) - 0.5) * 1.6, b = 13 + (kn(x / 6, 45) - 0.5) * 1.6; for (y = MT.max(0, MT.round(t)); y <= b; y++) { var d = (y - t) / (b - t + 0.01), s = d + (kn(x / 4 + y * 0.5, 46) - 0.5) * 0.5 + (x > 84 && x < 90 || x > 62 && x < 66 ? 0.18 : 0); PEL[y * 128 + x] = 1 + (s < 0.38 ? 0 : s < 0.72 ? 1 : 2) + (y > b - 1 ? 0 : 0); } }
}
function pelPx(S, w) { var cl = S.pc[8], cd = S.pc[9], x, y, v, a, p, o = MT.round((1 - w) * 80); for (y = 0; y < 17; y++) for (x = 54; x < 119; x++) { v = PEL[y * 128 + x]; if (!v || x + o > 127 || LAY[y * 128 + x + o]) continue; a = v === 1 ? 0 : v === 2 ? 0.4 : 0.85; p = (y * 128 + x + o) * 3; fb[p] = cl[0] + (cd[0] - cl[0]) * a; fb[p + 1] = cl[1] + (cd[1] - cl[1]) * a; fb[p + 2] = cl[2] + (cd[2] - cl[2]) * a; } }
function skyPx(S, sun) {
  var r = S.pc, y, x, p, i, c, t, L = S.sl, f = 0, gl = r[10], gD = sun * S.dw[0] * 0.75, gU = sun * S.dw[1] * 0.98 * (0.5 + 0.5 * S.v.halo), ov = S.v.ovc, st = S.v.stm, n, off = S.clk * 1.6, o1 = off | 0, a, b;
  for (y = 0; y < 40; y++) {
    t = (MT.floor(y / 4) + 0.5) / 10; a = t < 0.5 ? r[0] : r[1]; b = t < 0.5 ? r[1] : r[2]; t = t < 0.5 ? t * 2 : t * 2 - 1;
    var R = a[0] + (b[0] - a[0]) * t, G = a[1] + (b[1] - a[1]) * t, B = a[2] + (b[2] - a[2]) * t;
    for (i = 0; i < 10; i++) { c = i / 9; c = c * c * (1.6 - 0.6 * c); L[f++] = R + (gl[0] - R) * c; L[f++] = G + (gl[1] - G) * c; L[f++] = B + (gl[2] - B) * c; }
  }
  for (y = 0; y < 40; y++) for (x = 0; x < 128; x++) {
    p = y * 128 + x; if (LAY[p]) continue;
    t = GD[p] * gD + GU[p] * gU; i = (y * 10 + (t > 0.98 ? 9 : t * 9.2 | 0)) * 3; p *= 3; fb[p] = L[i]; fb[p + 1] = L[i + 1]; fb[p + 2] = L[i + 2];
  }
}
/* the closed ice haze: long uneven streaks in three quiet tones, sliding on */
function overPx(S, a, low) {
  var cl = S.pc[8], cd = S.pc[9], x, y, p, n, q, off = 25600 - S.clk * 2.2, o1 = MT.floor(off), o2 = MT.floor(off * 0.5 + 90), e;
  for (y = 0; y < 34; y++) { e = a * (y < 24 ? 1 : (34 - y) / 10); for (x = 0; x < 128; x++) {
    if (LAY[y * 128 + x]) continue; n = NC[y * 256 + ((x + o1 + y * 2) & 255)] * 0.72 + NC[((y * 2 + 20) & 63) * 256 + ((x + o2 + y * 3) & 255)] * 0.28 + (y < 20 ? 0 : -(y - 20) * 0.006);
    q = n > 0.62 ? 0.5 : n > 0.52 ? 0.24 : n > 0.41 ? 0 : n > 0.31 ? -0.34 : -0.62; if (q === 0) continue; if (low && q < 0) q *= 1.25; p = (y * 128 + x) * 3; var c = q > 0 ? cl : cd, m = MT.min(1, (q > 0 ? q : -q) * e);
    fb[p] += (c[0] - fb[p]) * m; fb[p + 1] += (c[1] - fb[p + 1]) * m; fb[p + 2] += (c[2] - fb[p + 2]) * m;
  } }
}
function cirrusPx(S, w) {
  var cl = S.pc[8], cd = S.pc[9], o = MT.floor(S.cx), x, y, v, t, p, a, k = MT.floor(w * 62), base = S.pc[2];
  for (y = 0; y < 26; y++) for (x = 0; x < 128; x++) {
    v = CIR[y * 256 + ((x + o) & 255)]; if (!v || (v >> 2) >= k || LAY[y * 128 + x]) continue; t = (v & 3); a = t === 1 ? 0 : t === 2 ? 0.45 : 0.85; p = (y * 128 + x) * 3; var m = 0.94 - 0.2 * clamp((74 - x) / 26, 0, 1);
    fb[p] += (cl[0] + (cd[0] - cl[0]) * a - fb[p]) * m; fb[p + 1] += (cl[1] + (cd[1] - cl[1]) * a - fb[p + 1]) * m; fb[p + 2] += (cl[2] + (cd[2] - cl[2]) * a - fb[p + 2]) * m;
  }
}
/* the dust front that rolls up the canyon: rolls of dust one before the other, each crest leaning forward to the right, torn on top, all of it dissolving into the dust on the floor. Charges light it from inside, one place at a time */
var ROL = [[10, 47, 4.6, 2.4, 3], [19, 58, 4.4, 3.4, 17], [28, 41, 3.6, 4.6, 8]], WC = new Float32Array(3 * 200), WG = [[17, 19, 15], [50, 16, 15], [33, 26, 14]], SPK = [[[19, 15], [16, 19], [18, 22], [13, 27], [14, 31]], [[51, 13], [48, 17], [51, 20], [46, 24], [47, 27]], [[36, 19], [33, 23], [36, 26], [31, 31], [32, 35]]];
function mkWall() {}
function crest(S) { /* long back, steep front, never the same twice */
  for (var k = 0; k < 3; k++) for (var i = 0; i < 200; i++) { var q = ROL[k], p = (i - S.clk * q[3] + 4000) / q[1] + q[4], n = MT.floor(p), f = p - n, h = 0.55 + 0.6 * hsh(n * 3 + k * 11), z = f < 0.66 ? 0.5 - 0.5 * MT.cos(f / 0.66 * PI) : 0.5 + 0.5 * MT.cos((f - 0.66) / 0.34 * PI); WC[k * 200 + i] = q[0] - q[2] * (h * z * 2 - 0.55) + (kn((i - S.clk * q[3] * 1.15 + 4000) / 3.1, 50 + k) - 0.5) * 2.4 + (kn((i - S.clk * q[3] * 0.85 + 4000) / 9, 54 + k) - 0.5) * 5 + MT.max(0, i - 96) * 0.22; }
}
function wallPx(S, w) {
  var sh = MT.round((1 - w) * -112), cl = S.pc[8], cd = S.pc[9], T = S.wt, i, x, y, X, p, v, u, d, r, a, b, m, g = S.gl, G = WG[S.gk], c, k, gb = S.dw[0] > 0.5 ? 226 : 246, o = MT.floor(S.clk * 4);
  crest(S); for (i = 0; i < 5; i++) { a = i / 4; for (c = 0; c < 3; c++) T[i * 3 + c] = cd[c] + (cl[c] - cd[c]) * a; }
  for (y = 1; y < 45; y++) for (x = 0; x < 104; x++) {
    X = x + sh; if (X < 0) continue; p = y * 128 + X; c = LAY[p]; if (c > 1 && c < 6) continue; u = MT.round(x + (y - 40) * 0.42) + 40; if (u > 199) continue;
    for (k = 2; k >= 0; k--) { d = y - WC[k * 200 + u]; if (d >= 0) break; } if (k < 0) continue;
    a = NA[((y * 2 + k * 9) & 63) * 256 + (((x + y * 0.9) * 2.6 - o + 512) & 255)]; b = NB[((y * 3 + k * 13) & 63) * 256 + (((x + y * 0.6) * 1.6 - o + k * 40 + 512) & 255)]; if (k === 0 && d < 4 && b < 0.56 - d * 0.13) continue; v = 1.75 + (k ? 1.05 : 1.7) * MT.max(0, 1 - d / 6.5) - (d > 7 ? MT.min(0.7, (d - 7) * 0.14) : 0) + (a - 0.5) * 2.4 + (b - 0.5) * 0.9; m = 1;
    if (y > 31) { v += (y - 31) * 0.14; m = 1 - (y - 31) / 15; b = NA[((y * 3) & 63) * 256 + ((x * 2.5 - o + 512) & 255)]; if (b < (y - 34) * 0.085) continue; }
    if (v < 0.55) v = 0.55; i = v > 4 ? 4 : v + 0.5 | 0; i *= 3; p *= 3; a = 0;
    if (g > 0.01) { a = (x - G[0]) / G[2]; b = (y - G[1]) / 12; r = 1.35 - MT.sqrt(a * a + b * b) + (3 - MT.min(6, d)) * 0.07; a = g * (r > 1.05 ? 0.92 : r > 0.75 ? 0.68 : r > 0.45 ? 0.42 : r > 0.2 ? 0.2 : 0); }
    for (c = 0; c < 3; c++) { b = T[i + c] + ((c === 0 ? 240 : c === 1 ? gb : 255) - T[i + c]) * a; fb[p + c] += (b - fb[p + c]) * m; }
  }
  if (g > 0.55 && w > 0.9) { v = SPK[S.gk]; for (i = 1; i < v.length; i++) line(v[i - 1][0], v[i - 1][1], v[i][0], v[i][1], '#ffffff', (g - 0.55) * 1.6); }
}
/* the planet-wide storm: sheets of dust tearing along, tones with crisp edges, a low ragged gap on the left */
function stormSky(S, a) {
  var cl = S.pc[8], cd = S.pc[9], x, y, p, n, q, c, m, o1 = MT.floor(S.sx * 0.5), o2 = MT.floor(S.sx * 0.9);
  for (y = 0; y < 40; y++) for (x = 0; x < 128; x++) {
    if (LAY[y * 128 + x]) continue; n = ND[((y + 9) & 63) * 256 + ((x + y * 2 - o1 + 256000) & 255)] * 0.62 + ND[((y * 2 + 30) & 63) * 256 + ((x + y * 3 - o2 + 256000) & 255)] * 0.38;
    q = n > 0.63 ? 0.62 : n > 0.53 ? 0.32 : n > 0.42 ? 0 : n > 0.33 ? -0.4 : -0.75; p = (y * 128 + x) * 3;
    if (y > 18 && x < 74) { var gp = MT.min(1, (y - 18) / 13) * MT.min(1, (74 - x) / 34), e2 = ND[(y & 62) * 256 + ((x * 0.7 - o1 + 256000) & 255)]; e2 = gp * (e2 > 0.6 ? 0.95 : e2 > 0.42 ? 0.68 : e2 > 0.3 ? 0.42 : 0.2); if (q < 0) q *= 1 - gp; c = S.pc[10]; m = e2 * a; fb[p] += (c[0] - fb[p]) * m; fb[p + 1] += (c[1] - fb[p + 1]) * m; fb[p + 2] += (c[2] - fb[p + 2]) * m; if (gp > 0.5) continue; }
    if (!q) continue; c = q > 0 ? cl : cd; m = MT.abs(q) * a * (1 - 0.3 * clamp((74 - x) / 26, 0, 1) * clamp((26 - y) / 10, 0, 1));
    fb[p] += (c[0] - fb[p]) * m; fb[p + 1] += (c[1] - fb[p + 1]) * m; fb[p + 2] += (c[2] - fb[p + 2]) * m;
  }
}
function starPx(S, a) { for (var i = 0; i < S.star.length; i++) { var s = S.star[i], b = a * s.b * (0.78 + 0.22 * MT.sin(S.clk * 0.8 + s.p)); if (LAY[s.y * 128 + s.x]) continue; px(s.x, s.y, s.c > 0.6 ? '#ffdcb4' : '#dce8ff', b); if (s.big && s.x > 62) { px(s.x + 1, s.y, '#a8b8f0', b * 0.3); px(s.x - 1, s.y, '#a8b8f0', b * 0.3); } } }
/* Phobos is a lumpy potato with one crater, Deimos hardly more than a bright star */
var PHO = ['.hhh.', 'hhhhm', 'hhmhm', 'mhhmd', '.mmd.'];
function moons(S, a) {
  var x = MT.round(((S.clk * 0.35 + 82) % 150) - 14), y = MT.round(6 + MT.pow((x - 74) / 74, 2) * 30), i, j, c, h = [236, 226, 226], m = [176, 164, 190], d = [112, 104, 146];
  if (a < 0.02) return;
  for (j = -4; j < 9; j++) for (i = -4; i < 9; i++) { var r = MT.sqrt((i - 2) * (i - 2) + (j - 2) * (j - 2)); if (r < 6.5 && skyAt2(x + i, y + j)) px(x + i, y + j, '#a8a4e0', a * (1 - r / 6.5) * 0.4); }
  for (j = 0; j < 5; j++) for (i = 0; i < 5; i++) { c = PHO[j][i]; if (c !== '.' && skyAt2(x + i, y + j)) px(x + i, y + j, c === 'h' ? h : c === 'm' ? m : d, a); }
  px(50, 21, '#f4ecff', a); px(51, 21, '#d8d0f0', a * 0.8); px(50, 22, '#c0b8e0', a * 0.6);
}
function skyAt2(x, y) { return x >= 0 && x < 128 && y >= 0 && y < 64 && !LAY[y * 128 + x]; }
/* small sun, white; it sinks from its noon place into the canyon mouth. Now and then little Phobos goes across it */
function sunPx(S, a) {
  var u = S.dw[1] + S.dw[2], x = 74 + (30 - 74) * MT.min(1, u), y = 8 + 25 * MT.min(1, u) * (0.4 + 0.6 * MT.min(1, u)) + S.dw[2] * 12, r = 2.6, i, j, X = MT.floor(x), Y = MT.floor(y), d, b, q = S.clk % 46 - 6;
  if (a < 0.02 || S.dw[2] > 0.97) return;
  for (j = -4; j < 5; j++) for (i = -4; i < 5; i++) { d = r + 0.5 - MT.sqrt((X + i - x) * (X + i - x) + (Y + j - y) * (Y + j - y)); if (d > 0 && skyAt2(X + i, Y + j)) px(X + i, Y + j, '#ffffff', a * MT.min(1, d)); }
  if (S.v.w0 > 0.9 && S.dw[0] > 0.95 && q > 0 && q < 9) { X = MT.round(66 + q * 1.8); Y = MT.round(11.6 - q * 0.42); for (j = 0; j < 2; j++) for (i = 0; i < 3; i++) if ((i + j) !== 3) { d = MT.sqrt((X + i - x) * (X + i - x) + (Y + j - y) * (Y + j - y)); if (d < 3.3) px(X + i, Y + j, '#8c5c64', a); } }
}
function streakPx(S) { /* a shooting star at night */
  var q = S.clk % 27 - 9; if (q < 0 || q > 1.5) return; var a = MT.sin(q / 1.5 * PI) * S.v.sta * S.dw[2], n = MT.floor(S.clk / 27) % 3, x = [70, 96, 22][n] + q * [-22, -26, 24][n], y = 4 + n * 2 + q * 7, i; for (i = 0; i < 10; i++) { var X = MT.round(x + i * (n < 2 ? 1 : -1)), Y = MT.round(y - i * 0.3); if (skyAt2(X, Y)) px(X, Y, i < 2 ? '#ffffff' : '#ffd8a0', a * (1 - i / 10)); }
}
/* ---------- land ---------- */
var LH = [0, 0.6, 0.4, 0.2, 0.04, 0, 0.3, 0.13, 0], TYN = 8, LUT = new Float32Array(9 * 8 * 6 * 3), ICE = new Float32Array(9 * 6 * 3), FZ = 0;
function mkLut(S) {
  var c = S.pc, rl = c[3], rd = c[4], vi = c[5], gl = c[6], gd = c[7], lo = c[2], il = S.ice[0], id = S.ice[1], l, t, s, j, f = 0, a, h, q, m, b, hz = S.v.haz, g = S.dw[1] * S.v.sun, blue = c[10];
  for (l = 0; l < 9; l++) { h = MT.min(0.93, LH[l] * hz);
    for (t = 0; t < 8; t++) for (s = 0; s < 6; s++) { a = (s - 0.4) / 4.4; if (a > 1.12) a = 1.12; if (a < 0) a = 0;
      for (j = 0; j < 3; j++) {
        if (t > 3) { q = gd[j] + (gl[j] - gd[j]) * a; if (t === 5) { q += (lo[j] - q) * 0.2; if (g > 0.01) q += (blue[j] - q) * 0.2 * g * a; } if (t === 6) q += (rd[j] - q) * 0.25; }
        else { q = rd[j] + (rl[j] - rd[j]) * a; m = 0.5 * (rl[j] + rd[j]); if (t === 1) q += (lo[j] - q) * 0.36; else if (t === 2) q += (vi[j] * (0.55 + 0.55 * a) - q) * 0.62; else if (t === 3) q += (gd[j] + (gl[j] - gd[j]) * a - q) * 0.5; }
        if (s === 5) q += (255 - q) * 0.1; q = q > 255 ? 255 : q; LUT[f++] = q + (lo[j] - q) * h;
      } } }
  for (l = 0, f = 0; l < 9; l++) { h = MT.min(0.93, LH[l] * hz); for (s = 0; s < 6; s++) for (j = 0; j < 3; j++) { a = MT.min(1, s / 4.2); q = id[j] + (il[j] - id[j]) * a; ICE[f++] = q + (lo[j] - q) * h; } }
}
function landPx(S) {
  var D = S.dw[0], U = S.dw[1], N = S.dw[2], v = S.v, ct = v.ctr, cv = S.cov, dm = S.damp, sh = S.wp * 1.5, x, y, p, l, t, s, i, f, r, a, off = MT.floor(S.cx * 1.6), rp = S.rip, amp = 0.75 + S.wW * 0.5, o = S.clk, fl = S.gl * S.w[10], lum = S.lum;
  for (y = 6; y < 64; y++) for (x = 0; x < 128; x++) {
    p = y * 128 + x; l = LAY[p]; if (!l) continue; t = TYP[p]; s = SHD[p] * D + SHU[p] * U + SHN[p] * N; s = 2.75 + (s - 2.75) * ct + lum;
    if (sh > 0.02) { a = NC[((y + 12) & 63) * 256 + ((x + y + off) & 255)]; s += a > 0.53 ? -sh : a > 0.49 ? -sh * 0.5 : 0.25 * sh; }
    if (fl > 0.02 && x < 100) s += fl * (l < 5 ? 1.3 : 0.7) * (1 - x / 120);
    r = RIP[p]; if (r >= 0) { a = (r + rp) % 1; if (a < 0.42) s -= x < 52 && y > 53 ? amp * 0.72 : amp * 1.25; else if (a > 0.86) s += 0.4; }
    i = s < 0.5 ? 0 : s > 5 ? 5 : s + 0.5 | 0; f = p * 3;
    if (cv > HOLD[p]) { a = (l * 6 + i) * 3; fb[f] = ICE[a]; fb[f + 1] = ICE[a + 1]; fb[f + 2] = ICE[a + 2]; }
    else {
      if (dm > 0.02 && STO[p] < 2) { r = S.dl[STI[p]]; if (STO[p] < r) { i = i > 2 ? 1 : 0; if (r - STO[p] < 0.13) i = 4; t = 2; } }
      a = ((l * TYN + t) * 6 + i) * 3; fb[f] = LUT[a]; fb[f + 1] = LUT[a + 1]; fb[f + 2] = LUT[a + 2];
    }
  }
}
/* fog fills the canyon in sheets, one behind the other; the spurs stand out of it like islands. Each hides what lies behind it */
var SHT = [[28, 0.92, 1.1, 0], [29.5, 0.88, 1.7, 1], [32.5, 0.84, 2.6, 2], [39, 0.66, 3.6, 3]], FT = new Float32Array(512);
function fogTops(S, w) { for (var i = 0; i < 4; i++) for (var x = 0; x < 128; x++) { var o = S.clk * SHT[i][2] * 0.6; FT[i * 128 + x] = SHT[i][0] + (1 - w) * 30 + (kn((x - o + 900) / 15, 60 + i) - 0.5) * 9 + (kn((x - o * 1.6 + 900) / 5, 64 + i) - 0.5) * 2.4 + S.heave * (0.5 + i * 0.12); } }
function fogPx(S, w) {
  var fc = S.pc[8], fd = S.pc[9], y, x, i, l, p, d, a, c = S.wt; fogTops(S, w); for (i = 0; i < 4; i++) for (l = 0; l < 3; l++) c[i * 3 + l] = fc[l] + (fd[l] - fc[l]) * i * 0.24;
  for (y = 18; y < 64; y++) for (x = 0; x < 128; x++) { l = LAY[y * 128 + x]; l = l < 2 ? 0 : l < 5 ? l - 1 : l === 5 ? 4 : y < 40 ? 1 : y < 44 ? 2 : 3; p = (y * 128 + x) * 3;
    for (i = l; i < 4; i++) { d = y - FT[i * 128 + x]; if (d < 0) continue; a = (d < 1.2 ? 0.35 : d < 3 ? 0.65 : 1) * SHT[i][1] * w; if (i === 3 && y > 48) a *= MT.max(0.3, 1 - (y - 48) / 9); fb[p] += (c[i * 3] - fb[p]) * a; fb[p + 1] += (c[i * 3 + 1] - fb[p + 1]) * a; fb[p + 2] += (c[i * 3 + 2] - fb[p + 2]) * a; } }
}
/* a loose bank in front: it hides the rover and gives it back */
function fogFront(S, w) {
  var fc = S.pc[8], fd = S.pc[9], x, y, p, a, d, t, j; for (x = 0; x < 128; x++) { t = 50 + (1 - w) * 16 - 32 * MT.max(0, kn((x - S.clk * 3.4 + 900) / 44, 71) - 0.4) - (kn((x - S.clk * 4.2 + 900) / 9, 72) - 0.5) * 5; for (y = MT.max(20, MT.ceil(t)); y < 64; y++) { d = y - t; a = (d < 1.5 ? 0.25 : d < 3.5 ? 0.42 : 0.6) * w * (y > 52 ? 0.8 : 1); p = (y * 128 + x) * 3; for (j = 0; j < 3; j++) fb[p + j] += (fc[j] * 0.75 + fd[j] * 0.25 - fb[p + j]) * a; } }
}
/* what pours over the rim: sand, or slow fog. Broken strands that hop outwards at each ledge, with a heap growing at the foot. [x, layer, width, foot, phase] */
var FALL = [[104, 4, 4, 47, 0], [97, 4, 2, 46, 0.4], [113, 4, 3, 39, 0.7], [122, 4, 2, 32, 0.2], [89, 3, 2, 42, 0.5], [76, 3, 3, 42, 0.1], [71, 3, 1, 42, 0.8], [58, 2, 2, 39, 0.3], [66, 2, 1, 38, 0.6]];
function falls(S, w, col, dk, sp, heap, al) {
  var i, j, y, x, q, y0, y1, n, wd, X, on, t = S.clk * sp, a, h = LH;
  for (i = al < 1 ? 1 : 0; i < FALL.length; i += al < 1 ? 2 : 1) {
    q = FALL[i]; if (w * 1.25 < 0.12 + (i * 0.37 % 1) * 0.8) continue; var pul = 0.62 + 0.38 * MT.sin(S.clk * 0.42 + q[4] * 9), g = clamp((w * 1.25 - 0.12 - (i * 0.37 % 1) * 0.8) * 4, 0, 1); y0 = RIMS[q[1]][q[0]]; if (!y0) continue; y1 = y0 + (q[3] - y0) * g; a = (1 - LH[q[1]] * S.v.haz * 0.55) * al;
    for (y = y0 - 1; y <= y1; y++) { n = (y - y0) / (q[3] - y0); wd = q[2] * (0.6 + 0.5 * pul) + n * q[2] * 0.7; X = q[0] - n * 3 - (n > 0.26 ? 1 : 0) - (n > 0.45 ? 1 : 0);
      for (j = 0; j < wd + 1; j++) { x = MT.round(X - wd / 2 + j); on = NB[(MT.floor(y * 0.55 - t * 0.55 + 6400) & 63) * 256 + ((x * 11 + i * 40) & 255)]; if (x < 0 || x > 127 || LAY[y * 128 + x] !== q[1] || on < 0.4 + (j === 0 || j >= wd ? 0.16 : 0) + n * 0.06) continue; px(x, y, on > 0.6 ? col : mix(dk, col, 0.55), a * (on > 0.52 ? 0.95 : 0.7)); } }
    if (heap > 0.05 && i !== 2 && i !== 3) { var hh = heap * (2.4 + q[2] * 1.1), fx = q[0] - 4; for (y = 0; y <= hh; y++) for (j = -MT.round((hh - y) * 1.7); j <= (hh - y) * 1.5; j++) { x = fx + j; if (x < 0 || x > 127 || (LAY[(q[3] + 1 - y) * 128 + x] === 5)) continue; px(x, q[3] + 1 - y, j < (hh - y) * 0.25 ? col : mix(dk, col, 0.4), a); } }
    if (g > 0.95) puff(S, q[0] - 4, q[3] + 1, 5 + q[2] * 1.6, 4 + q[2], i * 17, col, 0.62 * a * (0.5 + 0.5 * pul) * w);
  }
}
/* low dust with a torn edge */
function puff(S, cx, by, rx, ry, seed, col, a) {
  var i, j, n, d, t = S.clk; for (j = 0; j <= ry; j++) for (i = -MT.ceil(rx); i <= rx; i++) { d = i * i / (rx * rx) + j * j / (ry * ry); if (d > 1) continue; n = NB[((j * 3 - MT.floor(t * 5) + seed + 6400) & 63) * 256 + ((i * 5 + seed * 7 + MT.floor(t * 4) + 2560) & 255)]; if (n > 0.28 + d * 0.5) px(cx + i, by - j, col, a * (n > 0.6 ? 1 : 0.62)); }
}
/* a slide down the middle spur: starts at a bite in the rim, runs down the old lobe, dust fans out at the foot. u: seconds since it began */
function slide(S, u, col, dk) {
  if (u < 0 || u > 15) return; var i, y, x, n, y0 = 19, head = MT.min(45, y0 + u * u * 2.2), tail = u < 4.5 ? y0 : y0 + (u - 4.5) * 7, w, f, a;
  for (y = MT.floor(tail); y <= head && y < 46; y++) { n = (y - y0) / 26; w = 1.6 + n * 5.5; for (i = -w; i <= w; i++) { x = MT.round(81 - n * 4 + i); f = NB[(MT.floor(y * 1.2 - u * 11 + 6400) & 63) * 256 + ((x * 9) & 255)]; if (f > 0.2 + MT.abs(i) / w * 0.3 && LAY[y * 128 + x] !== 4) px(x, y, f > 0.62 ? col : f > 0.48 ? mix(col, dk, 0.45) : dk, 0.95); } }
  if (u > 2.4) { f = clamp((u - 2.4) / 4, 0, 1); a = clamp((15 - u) / 6, 0, 1); var rx = 6 + f * 24, ry = 5 + f * 13 + (u - 2.4) * 0.45; for (y = 0; y < ry; y++) for (i = -MT.ceil(rx); i <= rx; i++) { var d = i * i / (rx * rx) + y * y / (ry * ry); if (d > 1) continue; x = 76 + i; if (LAY[(45 - y) * 128 + x] >= 4 && LAY[(45 - y) * 128 + x] < 6) continue; n = NA[((y * 4 - MT.floor(u * 3) + 640) & 63) * 256 + ((i * 6 + MT.floor(u * 4) * (i > 0 ? -1 : 1) + 1024) & 255)] * 0.6 + NB[((y * 2 + 640) & 63) * 256 + ((i * 3 + 700) & 255)] * 0.4; if (n > 0.2 + d * 0.42 + (1 - a) * 0.6) px(x, 45 - y, n > 0.52 ? col : mix(dk, col, 0.55), 0.88 * MT.min(1, a * 1.5)); } }
}
/* a dust devil: a turning funnel, wider at the top, bent by the wind, with a skirt at its foot */
function devil(S, x, y, h, w, seed, lit, dk, a) {
  var j, i, X, wd, n, t = S.clk; if (a < 0.03 || h < 2) return;
  for (j = 0; j < h; j++) {
    var u = j / h; wd = (0.7 + w * (0.3 + 0.7 * u)) * (0.92 + 0.12 * MT.sin(j * 0.7 + seed)); X = x + MT.sin(t * 1.1 + u * 3.2 + seed) * w * 0.5 * u + u * u * w * 0.9;
    for (i = -MT.ceil(wd); i <= wd; i++) { if (MT.abs(i) > wd) continue; var e = i / wd; n = MT.sin(e * 1.5 - t * 5 + j * 0.42) * 0.55 - e * 0.55 + (NB[((j * 2) & 63) * 256 + ((i * 6 + MT.floor(t * 9) + 2560) & 255)] - 0.5) * 0.9; if (u > 0.78 && n < (u - 0.78) * 5 - 1.1) continue; px(X + i, y - j, n > 0.3 ? lit : n > -0.35 ? mix(lit, dk, 0.42) : n > -0.8 ? mix(lit, dk, 0.75) : dk, a * (w > 4 ? 0.86 : 0.8) * (1 - u * 0.3)); }
  }
  puff(S, MT.round(x), MT.round(y), 2 + w * 1.5, 1 + w * 0.6, seed, lit, a * 0.8);
}
/* ---------- the rover ---------- */
var LANE = 50;
/* what it does, over and over: [act, place or -, seconds]. go: drive to; look: turn the camera; up: camera to the sky; sun: watch the sunset; drill; touch: hold the arm to the damp rock; rest; slip: wheels spin; fold: mast laid down */
var JOB = [
  { d: [['go', 60], ['look', 0, 4], ['go', 80], ['drill', 0, 8], ['look', 0, 3], ['go', 46], ['look', 0, 4], ['drill', 0, 6]], u: [['go', 66], ['sun', 0, 14], ['look', 0, 3], ['go', 58], ['sun', 0, 12]], n: [['go', 72], ['up', 0, 9], ['look', 0, 4], ['go', 62], ['up', 0, 9]] },
  { d: [['go', 70], ['up', 0, 6], ['go', 54], ['up', 0, 5], ['go', 82], ['up', 0, 6]], u: [['go', 78], ['sun', 0, 8], ['go', 64], ['up', 0, 6]], n: [['go', 50], ['look', 0, 3], ['go', 84], ['look', 0, 3]] },
  { d: [['go', 66], ['rest', 0, 60]], u: [['go', 66], ['rest', 0, 60]], n: [['go', 66], ['rest', 0, 60]] },
  { d: [['go', 58], ['drill', 0, 11], ['look', 0, 2], ['go', 70], ['drill', 0, 11], ['look', 0, 2], ['go', 82], ['drill', 0, 11]], u: [['go', 76], ['drill', 0, 12], ['look', 0, 3], ['go', 64], ['drill', 0, 12]], n: [['go', 70], ['drill', 0, 12], ['look', 0, 3], ['go', 78], ['drill', 0, 12]] },
  { d: [['crawl', 78], ['look', 0, 4], ['crawl', 50], ['look', 0, 4]], u: [['crawl', 72], ['look', 0, 5], ['crawl', 56], ['look', 0, 5]], n: [['crawl', 80], ['look', 0, 4], ['crawl', 52], ['look', 0, 4]] },
  { d: [['go', 85], ['touch', 0, 16], ['look', 0, 3], ['go', 80], ['look', 0, 2]], u: [['go', 85], ['touch', 0, 20], ['look', 0, 3]], n: [['go', 85], ['touch', 0, 18], ['look', 0, 3], ['go', 81], ['look', 0, 2]] },
  { d: [['go', 52], ['look', 0, 7], ['go', 45], ['look', 0, 5]], u: [['go', 48], ['look', 0, 7], ['go', 55], ['look', 0, 4]], n: [['go', 50], ['look', 0, 8], ['go', 44], ['look', 0, 5]] },
  { d: [['go', 80], ['go', 50]], u: [['go', 78], ['look', 0, 3], ['go', 54], ['look', 0, 3]], n: [['go', 74], ['up', 0, 4], ['go', 52], ['up', 0, 4]] },
  { d: [['slip', 74], ['look', 0, 3], ['slip', 58], ['look', 0, 3]], u: [['slip', 70], ['look', 0, 4], ['slip', 54], ['look', 0, 4]], n: [['slip', 76], ['look', 0, 4], ['slip', 60], ['look', 0, 4]] },
  { d: [['crawl', 84], ['up', 0, 4], ['crawl', 48], ['look', 0, 3]], u: [['crawl', 80], ['sun', 0, 6], ['crawl', 52], ['up', 0, 3]], n: [['crawl', 82], ['up', 0, 6], ['crawl', 50], ['up', 0, 6]] },
  { d: [['go', 74], ['watch', 0, 60]], u: [['go', 78], ['watch', 0, 60]], n: [['go', 74], ['watch', 0, 60]] },
  { d: [['go', 84], ['fold', 0, 60]], u: [['go', 84], ['fold', 0, 60]], n: [['go', 84], ['fold', 0, 60]] }
];
var STOW = [12, 41], DRL = [17, 48], TCH = [19, 41];
function to(v, g, d) { return v < g ? MT.min(g, v + d) : MT.max(g, v - d); }
function rover(S, dt, sc, first) {
  var R = S.R, key = sc * 3 + (S.dw[0] > 0.5 ? 0 : S.dw[1] > 0.45 ? 1 : 2), L = JOB[sc]['dun'.charAt(key % 3)], j, hd = 0.6, hp = 0, hand = STOW, fold = 0, v = 0, slip = 0, i, x;
  if (R.key !== key) { R.key = key; R.n = 0; R.u = 1e-9; }
  if (first) { R.x = L[0][1] + 1e-7; R.n = 1 % L.length; }
  j = L[R.n]; R.u += dt; var act = j[0];
  if (act === 'go' || act === 'crawl' || act === 'slip') {
    if (R.fold < 0.02 && MT.abs(R.hx - STOW[0]) + MT.abs(R.hy - STOW[1]) < 0.6) {
      v = clamp((j[1] - R.x) * 1.4, -1, 1) * (act === 'go' ? 6 : act === 'crawl' ? 3.4 : 4); if (act === 'slip') { slip = MT.sin(R.u * 1.15) > 0.15 ? 1 : 0; if (slip) v *= 0.12; }
    }
    hd = j[1] > R.x ? 0.9 : -0.9; if (MT.abs(j[1] - R.x) < 0.5) { R.n = (R.n + 1) % L.length; R.u = 1e-9; }
  } else {
    if (act === 'look') { hd = MT.sin(R.u * 1.5) * 1.05; } else if (act === 'up') { hp = 1; hd = MT.sin(R.u * 0.5) * 1; } else if (act === 'sun') { hd = -1; hp = 0.1; } else if (act === 'watch') { hd = -1; hp = 0.45; }
    else if (act === 'drill') { hand = R.u < j[2] - 1.4 ? DRL : STOW; hd = 1; hp = -0.6; } else if (act === 'touch') { hand = R.u < j[2] - 1.5 ? TCH : STOW; hd = 1; } else if (act === 'rest') { hd = MT.sin(R.u * 0.32) > 0 ? -1 : 1; } else if (act === 'fold') { fold = 1; hd = 1; }
    if (R.u > j[2]) { R.n = (R.n + 1) % L.length; R.u = 1e-9; }
  }
  R.v = to(R.v, v, dt * 7); R.x += R.v * dt; R.w += (R.v + (slip ? (j[1] > R.x ? 7 : -7) : 0)) * dt; R.slip = to(R.slip, slip, dt * 4);
  R.hd = to(R.hd, hd, dt * 2.4); R.hp = to(R.hp, hp, dt * 1.8); R.fold = to(R.fold, fold, dt * 0.7); R.hx = to(R.hx, hand[0], dt * 5); R.hy = to(R.hy, hand[1], dt * 6);
  if (first) { R.fold = fold; R.hx = hand[0]; R.hy = hand[1]; R.hd = hd; R.hp = hp; }
  R.bite = act === 'drill' && MT.abs(R.hy - DRL[1]) < 0.5 ? to(R.bite, 1, dt * 2) : to(R.bite, 0, dt * 3); if (R.bite > 0.9) S.cut = MT.min(1, S.cut + dt * 0.12); else S.cut = MT.max(0, S.cut - dt * (0.03 + S.v.str * 0.05)); if (R.bite > 0.5) S.cutx = R.x + DRL[0];
  /* wheel marks: pressed by the outer wheels, taken away again by the wind, column by column */
  for (i = -1; i < 2; i++) { x = MT.round(R.x + i * 8); if (MT.abs(R.v) > 0.3 && x >= 0 && x < 128) { S.trk[x] = 1; if (x < 127) S.trk[x + 1] = 1; } }
  for (x = 0; x < 128; x++) S.trk[x] = MT.max(0, S.trk[x] - dt * (0.012 + S.v.str * 0.05 + S.w[5] * 0.01) * (0.4 + 1.2 * hsh(x * 0.31 | 0)));
  /* dust on the panels: settles slowly, fast in a storm; a whirl passing over takes it away */
  S.dust = clamp(S.dust + dt * (S.v.w2 * 0.07 + S.v.w11 * 0.1 + S.w[6] * 0.03 - S.w[0] * 0.012 + 0.002), 0, S.w[2] + S.w[11] > 0.4 ? 1 : 0.55); if (S.near > 0.5) S.dust = MT.max(0, S.dust - dt * 1.3);
}
function seg(x0, y0, x1, y1, c, th) { line(x0, y0, x1, y1, c); if (th) line(x0, y0 + 1, x1, y1 + 1, c); }
function rc(S, n) { return S.rcol[n]; }
var RBASE = [[250, 244, 236], [206, 196, 204], [132, 120, 146], [72, 62, 92], [56, 104, 196], [128, 178, 240], [40, 34, 62], [250, 190, 92], [206, 142, 104]];
function rcols(S) { /* white, half, shade, wheel, panel, panel line, lens, gold, dust */
  var D = S.dw[0], U = S.dw[1], N = S.dw[2], i, j, r = [1e-7, 1e-7, 1e-7], c = S.pc, h = S.v.hzr; r[0] = D + U * 0.86 + N * 0.62; r[1] = D + U * 0.74 + N * 0.64; r[2] = D + U * 0.84 + N * 0.86; var l = 1 - 0.12 * S.v.ovc + 0.05 * S.v.w11;
  for (i = 0; i < 9; i++) for (j = 0; j < 3; j++) { var q = RBASE[i][j] * r[j] * l; q += (c[6][j] - q) * 0.1; S.rcol[i][j] = MT.min(255, q + (c[2][j] - q) * h); }
}
function lift(x) { var d = MT.abs(x - 58.5); return d < 2.6 ? 1 : 0; }
var WHL = ['.ooo.', 'ooooo', 'ooooo', 'ooooo', '.ooo.'], NOT = [[1, 0], [2, 0], [3, 1], [3, 2], [2, 3], [1, 3], [0, 2], [0, 1]];
function wheel(S, x, y, far, a) {
  var c = rc(S, 3), i, j, b = far ? mix(c, S.pc[7], 0.45) : c; for (j = 0; j < 5; j++) for (i = 0; i < 5; i++) if (WHL[j].charAt(i) === 'o') px(x - 2 + i, y - 4 + j, b);
  if (!far) { px(x, y - 2, rc(S, 1)); i = ((MT.floor(a * 1.1) % 8) + 8) % 8; for (j = 0; j < 8; j += 4) { var n = NOT[(i + j) % 8]; px(x - 2 + n[0] + (n[0] > 1 ? 1 : 0), y - 4 + n[1] + (n[1] > 1 ? 1 : 0), rc(S, 2)); } }
}
function roverPx(S) {
  var R = S.R, x = MT.round(R.x), l0 = lift(x - 8), l1 = lift(x), l2 = lift(x + 8), b = MT.round((l0 + l1 + l2) / 3), y = LANE - b, i, j, w = rc(S, 0), h = rc(S, 1), s = rc(S, 2), k = rc(S, 3), pn = S.dust > 0.02 ? mix(rc(S, 4), rc(S, 8), S.dust * 0.72) : rc(S, 4), pl = S.dust > 0.02 ? mix(rc(S, 5), rc(S, 8), S.dust * 0.6) : rc(S, 5), U = S.dw[1], D = S.dw[0], ice = S.cov > 0.42 ? S.ice[0] : null;
  /* shadow: right under it by day, long and to the right at dusk */
  var sa = (0.3 * D * (S.v.ctr > 0.7 ? 1 : 0.6) + 0.42 * U * S.v.sun + 0.2 * S.dw[2]), sl = MT.round(12 + 22 * U * S.v.sun); for (i = -11; i < sl; i++) { px(x + i, LANE + 1, S.pc[7], sa); if (i > -9) px(x + i + 1, LANE, S.pc[7], sa * 0.8); if (U > 0.3 && i > 4) px(x + i, LANE - 1, S.pc[7], sa * 0.6); }
  wheel(S, x - 5, LANE - 1 - l0, 1, 0); wheel(S, x + 3, LANE - 1 - l1, 1, 0); wheel(S, x + 11, LANE - 1 - l2, 1, 0);
  /* rocker arms */
  wheel(S, x - 8, LANE - l0, 0, R.w); wheel(S, x, LANE - l1, 0, R.w + 1); wheel(S, x + 8, LANE - l2, 0, R.w + 2);
  /* a long rocker to the front wheel, a bogie to the other two, all hung on one pivot under the body */
  var dk = mix(k, rc(S, 6), 0.55), by = y - 5; seg(x + 2, y - 7, x + 8, LANE - 3 - l2, dk, 1); seg(x + 2, y - 7, x - 4, by - 1, dk, 1); seg(x - 4, by, x - 8, LANE - 3 - l0, dk, 1); seg(x - 4, by, x, LANE - 3 - l1, dk, 1);
  px(x + 2, y - 6, h); px(x - 4, by, h); px(x - 8, LANE - 2 - l0, h); px(x, LANE - 2 - l1, h); px(x + 8, LANE - 2 - l2, h);
  /* body */
  hl(x - 8, y - 9, 17, w); hl(x - 8, y - 8, 17, h); hl(x - 7, y - 7, 15, s); px(x - 5, y - 8, rc(S, 7)); px(x - 4, y - 8, rc(S, 7)); px(x + 8, y - 8, S.lamp > 0.2 ? mix(h, '#fff2b8', S.lamp) : k);
  /* the solar deck, wider than the body */
  for (i = -12; i < 8; i++) { px(x + i, y - 11, i === -12 || (i + 12) % 5 === 4 ? pl : pn); px(x + i, y - 10, (i + 12) % 5 === 4 ? pl : mix(pn, k, 0.25)); }
  if (ice) { for (i = -12; i < 8; i++) if (S.cov > 0.7 || hsh(i + 90) < S.cov * 1.3) px(x + i, y - 12, ice); }
  /* dish aerial */
  vl(x - 9, y - 14, 3, s); hl(x - 11, y - 16, 4, h); hl(x - 10, y - 15, 3, w); px(x - 11, y - 17, w);
  /* arm */
  var sx = x + 8, sy = y - 8, hx = x + R.hx, hy = LANE - 50 + R.hy, dx = hx - sx, dy = hy - sy, d = MT.sqrt(dx * dx + dy * dy), a = MT.min(6.9, d / 2), q = MT.sqrt(MT.max(0, 49 - a * a)), ex = (sx + hx) / 2 + dy / d * q * 0.8, ey = (sy + hy) / 2 - dx / d * q * 0.8; if (d > 0.1) { seg(sx, sy, ex, ey, h); seg(ex, ey, hx, hy, h); px(ex, ey, w); }
  hx = MT.round(hx); hy = MT.round(hy); rect(hx - 1, hy - 1, 3, 2, s); px(hx, hy - 1, rc(S, 7)); if (R.hy > 45) { px(hx, hy + 1, k); if (LANE > hy + 1) px(hx, hy + 2, h); }
  /* mast and camera head; the mast folds back on the deck for the storm */
  var f = R.fold, an = PI / 2 * (1 + f), mx = x + 6, my = y - 12, tx = mx + MT.cos(an) * 9, ty = my - MT.sin(an) * 8; if (f > 0.97) ty = my - 1; seg(mx, my, tx, ty, h); if (f < 0.03) vl(mx + 1, my - 8, 9, s);
  headPx(S, MT.round(tx), MT.round(ty), R.hd, R.hp, w, h, s, ice);
}
function headPx(S, x, y, hd, hp, w, h, s, ice) {
  var o = MT.round(hd * 1.4), l = rc(S, 6), g = rc(S, 5), up = hp > 0.6 ? 1 : 0; rect(x - 3 + (o > 0 ? 1 : 0), y - 3, 7, 3, w); hl(x - 3 + (o > 0 ? 1 : 0), y - 1, 7, h); if (up) hl(x - 2, y - 4, 5, w);
  var ly = y - 2 - up, fx = x + o * 2 + (o > 0 ? 1 : 0); if (o === 0) { px(fx - 1, ly, l); px(fx + 1, ly, l); px(fx + 1, ly - (up ? 0 : 0), l); } else { rect(fx + (o > 0 ? -1 : 0), ly, 2, 2 - up, l); px(fx + (o > 0 ? 0 : 1), ly, g); }
  if (ice && S.cov > 0.7) hl(x - 2 + (o > 0 ? 1 : 0), y - 4 - up, 5, ice);
}
/* its lamps and the warmth under its belly */
function lampPx(S) {
  var R = S.R, a = S.lamp, x = MT.round(R.x), i, j, y, d, w = S.dw[2] * (1 - 0.4 * S.v.w11); if (w > 0.03) for (j = -2; j < 4; j++) for (i = -9; i < 10; i++) { d = 1 - MT.sqrt(i * i / 90 + j * j / 9); if (d > 0) addpx(x + i, 45 + j, '#ff7a34', w * 0.34 * d * (0.85 + 0.15 * MT.sin(S.clk * 0.9))); }
  if (a < 0.03) return; a *= 0.9 + 0.1 * MT.sin(S.clk * (S.v.w11 > 0.5 ? 1.6 : 0.5));
  for (i = 0; i < 40; i++) { var h = 1 + i * 0.2; for (j = MT.ceil(-h * 0.7); j <= h; j++) { X = x + 11 + i; y = LANE - 7 + MT.round(i * 0.12) + j; if (X > 127 || y > 55 || y < 0) continue; var X, l = LAY[y * 128 + X]; d = (1 - i / 40) * (1 - MT.abs(j) / (h + 1)); d *= l === 5 ? 0.75 : l > 5 ? 1.1 : S.airy; addpx(X, y, '#ffd88c', a * 0.62 * d); } }
  px(x + 9, LANE - 8, '#fffbe0', a);
}
/* ---------- the helicopter ---------- */
/* places it can stand on: flat rock left, three rock steps right */
var PAD = [[17, 45], [105, 45], [113, 39], [122, 32]];
/* tours by scene (day | dusk | night) ; w: seconds on the ground */
var TOUR = [
  { d: [1, 0, 2, 3], u: [3, 2], n: [2], w: 6 }, { d: [3, 0, 1], u: [2, 3], n: [3], w: 7 }, { d: [1], u: [1], n: [1], w: 99 }, { d: [2, 1, 3, 1], u: [1, 2], n: [2], w: 8 }, { d: [2, 3, 2, 0], u: [3, 2], n: [2, 3], w: 7 }, { d: [3], u: [3], n: [3], w: 99 },
  { d: [0], u: [0], n: [0], w: 99 }, { d: [2], u: [2], n: [2], w: 99 }, { d: [0], u: [0], n: [0], w: 99 }, { d: [2, 0], u: [0, 2], n: [2], w: 12 }, { d: [2], u: [2], n: [2], w: 99 }, { d: [1], u: [1], n: [1], w: 99 }];
function copter(S, dt, sc, first) {
  S.H.ph = S.H.spin > 0.02 ? S.H.ph + dt * (3 + S.H.spin * 14) : 1e-9;
  var H = S.H, L = TOUR[sc]['dun'.charAt(S.dw[0] > 0.5 ? 0 : S.dw[1] > 0.45 ? 1 : 2)], a, b, u, T;
  if (first) { H.at = L[0]; H.x = PAD[H.at][0] + 1e-9; H.y = PAD[H.at][1] + 1e-9; }
  if (H.go < 0) { H.wait += dt; H.spin = MT.max(0, H.spin - dt * 0.8); var g = -1; if (L.indexOf(H.at) < 0) { if (H.wait > 1) g = L[0]; } else if (L.length > 1 && H.wait > TOUR[sc].w && !(sc === 0 && (S.clk % 64 > 18 && S.clk % 64 < 53))) g = L[(L.indexOf(H.at) + 1) % L.length]; if (g >= 0 && g !== H.at) { H.go = g; H.u = 1e-9; } H.air = 1e-9; return; }
  H.u += dt; H.spin = MT.min(1, H.spin + dt * 0.8); if (H.u < 1.4) return;
  a = PAD[H.at]; b = PAD[H.go]; T = 3.5 + MT.abs(a[0] - b[0]) / 16; u = clamp((H.u - 1.4) / T, 0, 1); var m = clamp((u - 0.18) / 0.64, 0, 1), e = m * m * (3 - 2 * m), top = MT.abs(a[0] - b[0]) > 40 ? 20 : MT.min(a[1], b[1]) - 9, r = u < 0.25 ? u / 0.25 : u > 0.75 ? (1 - u) / 0.25 : 1; r = r * r * (3 - 2 * r);
  H.x = a[0] + (b[0] - a[0]) * e; var bs = u < 0.5 ? a[1] : b[1]; H.y = bs + (top - bs) * r + (r > 0.9 ? MT.sin(S.clk * 1.7) * 0.8 : 0); H.air = r;
  if (u >= 1) { H.at = H.go; H.go = -1; H.wait = 1e-9; H.x = b[0]; H.y = b[1]; }
}
function copterPx(S) {
  var H = S.H, x = MT.round(H.x), y = MT.round(H.y), w = rc(S, 0), h = rc(S, 1), s = rc(S, 2), k = rc(S, 3), i, c, j, f = H.spin, ice = S.cov > 0.42 && f < 0.1;
  if (H.air > 0.15) { var sy = x < 27 && x > 9 ? 47 : x > 118 ? 33 : x > 109 ? 40 : x > 100 ? 46 : 48; for (i = -3; i < 4; i++) px(x + i, sy, S.pc[7], 0.42 * S.dw[0] + 0.25); }
  if (f > 0.4 && H.air < 0.5) puff(S, x, MT.round(PAD[H.air > 0.02 && H.u > 3 ? H.go : H.at][1]) + 1, 9, 3, 3, S.cov > 0.6 ? S.ice[0] : S.pc[6], (1 - H.air * 2) * 0.7 * f);
  /* dark box slung low between four short legs, thin mast with two long rotors, one over the other. At rest the blades lie still; they start to turn, then blur */
  var bd = mix(k, rc(S, 6), 0.45), up = 0.3 * S.dw[1] + 0.5 * S.dw[2], bt = mix(s, w, up), bl = mix(mix(k, rc(S, 6), 0.35), w, up), a, L2, yy;
  for (i = -1; i < 2; i += 2) { px(x + i * 5, y, bl); px(x + i * 4, y - 1, bl); px(x + i * 3, y - 2, bl); px(x + i * 2, y, s); px(x + i * 2, y - 1, s); }
  rect(x - 2, y - 4, 5, 3, bd); hl(x - 2, y - 4, 5, bt); vl(x, y - 8, 4, bl);
  for (j = 0; j < 2; j++) { yy = y - 8 + j * 2;
    if (f > 0.62) { a = MT.sin(S.clk * 8 + j * 2) * 5; for (i = -6; i < 7; i++) px(x + i, yy, MT.abs(i - a) < 1.6 ? w : mix(k, w, 0.4), MT.abs(i) > 4 ? 0.32 : 0.55); }
    else { L2 = f < 0.02 ? 6 : MT.max(3, MT.round(6 * MT.abs(MT.cos(H.ph + j * 1.3)))); for (i = -L2; i <= L2; i++) px(x + i, yy, ice && !j ? S.ice[0] : bl); } }
  if (S.dw[2] > 0.4) px(x + 1, y - 3, '#7cffb0', (0.5 + 0.5 * MT.sin(S.clk * 1.3)) * S.dw[2]);
}
/* ---------- air, grains, events ---------- */
function rnd(S) { S.sd = (S.sd * 16807) % 2147483647; return S.sd / 2147483647; }
/* sand running low over the ground in long thin veils, in gusts */
function sandPx(S, a) {
  if (a < 0.04) return; var x, y, n, c = S.pc[8], o = S.sx, g, l; for (y = 42; y < 64; y++) { var yy = y * 5 & 63, sp = MT.floor(o * (0.6 + (y - 42) * 0.03)) + y * 37; for (x = 0; x < 128; x++) { n = ND[yy * 256 + ((x * 0.8 - sp + 256000) & 255)]; g = 0.5 + 0.5 * MT.sin((x + y * 2 - o * 0.55) * 0.045); n += g * 0.16; l = LAY[y * 128 + x]; if (l === 5 || n < 0.86 - a * 0.13) continue; px(x, y, c, (x < 52 && y > 53 ? 0.4 : 0.62) * MT.min(1, a * 1.3)); } }
}
/* dust smoking off the rims and the dune crests */
function plume(S, a) {
  if (a < 0.05) return; var i, j, x, y, n, c = S.pc[8], P = [[75, 3, 30], [101, 4, 32], [53, 2, 20], [126, 4, 26]], q, k, h, m, o = MT.floor(S.sx * 0.9), g; for (i = 0; i < 4; i++) { q = P[i]; g = 0.72 + 0.28 * MT.sin(S.clk * 0.7 + i * 2); for (j = 0; j < q[2] * g; j++) { x = q[0] - j; y = RIMS[q[1]][q[0]] - 1 - j * 0.07; m = j / q[2] / g; h = 1.4 + 3.2 * MT.sin(MT.min(1, m * 1.6) * 1.5) * (1 - m * 0.75); for (k = 0; k < h; k++) { n = NA[((k * 3 + i * 17) & 63) * 256 + ((j * 4 - o * 4 + k * 5 + i * 60 + 512000) & 255)]; if (n > m * 0.95 - 0.2 + (k < 1 ? 0 : k / h * 0.3) && y - k > 0 && x < 128) px(x, y - k, c, a * (n > 0.55 ? 0.92 : 0.66) * (1 - m * 0.5)); } } }
}
/* thin veils of snow under the clouds that never reach the ground */
function virga(S, a) {
  if (a < 0.04) return; var x, y, n, c = S.pc[8], v = [[12, 24, 28], [47, 17, 24], [2, 9, 22]], i, q, u; for (i = 0; i < 3; i++) { q = v[i]; for (x = 0; x < q[1]; x++) for (y = 0; y < q[2]; y++) { u = MT.min(x, q[1] - x) / (q[1] * 0.35); if (u > 1) u = 1; n = NB[(MT.floor(y * 0.22 - S.clk * 1.1 + 6400 + i * 9) & 63) * 256 + ((x * 3.3 + i * 50) & 255)]; if ((n = (n - 0.22 - y / q[2] * 0.3 - (1 - u) * 0.3) * 2.6) < 0.08) continue; if (n > 1) n = 1; var X = MT.round(q[0] + x - y * 0.35 + MT.sin(S.clk * 0.05 + i) * 5), Y = 11 + y; if (X >= 0 && X < 128) px(X, Y, c, n * a * 0.6 * (1 - y / q[2]) * (X < 62 && Y < 18 ? 0.6 : 1)); } }
}
/* everything that falls. k 0 snow of dry ice, 1 hard pellet, 2 slush grain, 3 sand from the plateau, 4 storm grit */
var WANT = [[9, 46], [7, 34], [8, 40], [6, 60], [11, 46]];
function grains(S, dt, first) {
  var n = [0, 0, 0, 0, 0], i, q, k, P = S.P, g; for (i = P.length - 1; i >= 0; i--) n[P[i].k]++;
  for (k = 0; k < 5; k++) { var w = S.w[WANT[k][0]], a = w * WANT[k][1]; S.ac[k] = n[k] < a ? S.ac[k] + dt * WANT[k][1] * 0.28 : 0; while (first ? n[k] < a : S.ac[k] >= 1 && n[k] < a) { S.ac[k] -= 1; n[k]++; q = { k: k, x: 1e-9 + rnd(S) * 150 - 11, y: first ? rnd(S) * 60 + 1e-9 : -2 - rnd(S) * 4, v: 1e-9 + (k === 0 ? 6 + rnd(S) * 5 : k === 1 ? 26 : k === 2 ? 15 + rnd(S) * 7 : k === 3 ? 34 + rnd(S) * 14 : 8 + rnd(S) * 8), p: rnd(S) * 6.28, b: 0, g: 45 + rnd(S) * 18, u: 1e-9 + (rnd(S) - 0.5) * 5, l: 1e-9 }; if (k === 4) { q.x = first ? q.x : -6; q.y = 4 + rnd(S) * 56; } P.push(q); } if (S.ac[k] > 2) S.ac[k] = 2; }
  for (i = P.length - 1; i >= 0; i--) {
    q = P[i]; k = q.k; g = q.g;
    if (k === 1) { /* low gravity: pellets leap high and slowly */
      if (q.b >= 3) { q.l += dt; if (q.l > 5 + q.p) P.splice(i, 1); continue; } q.v += 19 * dt; q.y += q.v * dt; q.x += q.u * dt * (q.b ? 1.6 : 0.4); var dx = q.x - S.R.x; if (q.b < 3 && q.v > 0 && dx > -12 && dx < 8 && q.y > LANE - 13 && q.y < LANE - 7) { q.y = LANE - 13; q.v = -13 - q.p; q.u = dx * 0.7; q.b++; } else if (q.y >= g) { q.y = g; q.v *= -0.52; q.b++; if (q.b >= 3 || MT.abs(q.v) < 3) { q.b = 3; q.v = 0; } } continue; }
    if (k === 4) { q.x += (S.v.wind * 1.7 + q.v) * dt; q.y += MT.sin(S.clk + q.p) * dt * 4 + 1.5 * dt; if (q.x > 134) P.splice(i, 1); continue; }
    q.y += q.v * dt; q.x += (k === 0 ? MT.sin(S.clk * 0.8 + q.p) * 2.4 + 1 : k === 2 ? 4 : -1) * dt; if (q.y > g) P.splice(i, 1);
  }
}
function grainPx(S) {
  var P = S.P, i, q, x, y, a, wi = S.ice[0], dk = S.ice[1], sd = S.pc[8]; for (i = 0; i < P.length; i++) { q = P[i]; x = MT.round(q.x); y = MT.round(q.y); a = x < 62 && y < 18 ? 0.6 : 1; if (q.k === 0) { px(x, y, wi, a); if (q.v > 8.5) { px(x + 1, y, wi, a); px(x, y + 1, wi, a * 0.9); px(x + 1, y + 1, dk, a * 0.9); } } else if (q.k === 1) { rect(x, y - 1, 2, 2, wi, a); if (q.y > 40) px(x + 1, y, dk); } else if (q.k === 2) { px(x, y, wi, a * 0.9); px(x, y - 1, dk, a * 0.7); } else if (q.k === 3) vl(x, y, 3, sd, a * 0.62); else hl(x - 3, y, 4, sd, a * 0.6); }
}
/* slabs of dry ice that come loose under the wall and glide down on their own gas, leaving a groove: [from x, y, to x, y, size, start] */
var SLAB = [[86, 37, 70, 45, 6, 0], [66, 35, 38, 45, 5, 7], [88, 56, 62, 62, 7, 14]];
function slabs(S, w) {
  if (w < 0.03) return; var T = 21, i, q, u, x, y, s, j, e; for (i = 0; i < 3; i++) { q = SLAB[i]; u = ((S.clk + q[5]) % T) / T; var g = clamp(w * 3 - 0.3 - i * 0.5, 0, 1); if (g <= 0.02) continue; e = u < 0.55 ? MT.pow(u / 0.55, 1.5) : 1; if (u > 0.9) continue; s = q[4] * (0.55 + 0.45 * e) * (u > 0.6 ? 1 - (u - 0.6) / 0.3 : 1) * g; x = q[0] + (q[2] - q[0]) * e; y = q[1] + (q[3] - q[1]) * e; 
    for (j = 0; j <= e * 24; j++) { var f = j / 24; px(q[0] + (q[2] - q[0]) * f, q[1] + (q[3] - q[1]) * f + 1, S.pc[7], 0.55 * g * MT.min(1, (0.9 - u) * 6)); }
    if (s < 1) continue; if (u < 0.6 && u > 0.05) for (j = 1; j < 9; j++) px(x + j * (q[0] - q[2]) / 34 * 1.6 + s * 0.5, y - j * 0.55 - (hsh(j + MT.floor(S.clk * 6)) * 2), S.ice[0], 0.65 * (1 - j / 9));
    var X = MT.round(x - s / 2), Y = MT.round(y), sw = MT.round(s), sh = MT.max(1, MT.round(s * 0.5)); rect(X, Y - sh, sw, sh, S.ice[0]); hl(X, Y, sw, S.ice[1]); if (sw > 3) { hl(X + 1, Y - sh - 1, sw - 2, '#ffffff', 0.9 * (0.5 + 0.5 * S.dw[0])); vl(X + sw - 1, Y - sh, sh, S.ice[1]); } }
}
/* sand blown up against the wheels while it waits out the storm */
function drift(S) { var h = S.bank, x = MT.round(S.R.x), i, y; if (h < 0.1) return; for (i = -19; i < 13; i++) { y = h * 2.7 * MT.max(0, 1 - MT.abs(i + 6) / (i < -6 ? 13 : 18)); for (var j = 0; j < y; j++) px(x + i, LANE - j, j > y - 1.2 ? S.pc[6] : mix(S.pc[6], S.pc[7], 0.35)); } }
function tracks(S) { var x, a, c = S.pc[7], d = S.cov > 0.6 ? 0.8 : 0.5; for (x = 0; x < 128; x++) { a = S.trk[x]; if (a < 0.12 || LAY[LANE * 128 + x] === 5) continue; a = MT.min(1, a * 1.6) * d; if (x % 3) { px(x, LANE, c, a); } px(x, LANE + 1, c, a * (x % 3 ? 0.55 : 0.9)); if (x % 3 !== 1) px(x, LANE - 3, c, a * 0.5); } if (S.cut > 0.05) { x = MT.round(S.cutx); hl(x - 2, LANE, 5, S.pc[3], S.cut); if (S.cut > 0.5) hl(x - 1, LANE - 1, 3, S.pc[2], (S.cut - 0.5) * 2); } }
function weigh(S, sc, dt) { var i, a = 0, b = 0, q; for (i = 0; i < 12; i++) { q = i === sc ? 1 : -1; S.r[i] = clamp(S.r[i] + q * dt / 10, 0, 1); S.w[i] = S.r[i] * S.r[i] * (3 - 2 * S.r[i]); a += S.w[i]; } for (i = 0; i < 12; i++) S.w[i] /= a || 1; }
function val(L, w) { var s = 1e-9, i; for (i = 0; i < 12; i++) s += L[i] * w[i]; return s; }
function tone(S, n, o) { var r = 1e-7, g = 1e-7, b = 1e-7, i, j, c, m, w = S.w; for (i = 0; i < 12; i++) if (w[i] > 0.001) for (j = 0; j < 3; j++) if (S.dw[j] > 0.001) { c = PAL[i][j][n]; m = w[i] * S.dw[j]; r += c[0] * m; g += c[1] * m; b += c[2] * m; } o[0] = r; o[1] = g; o[2] = b; }
function begin(S, sc, k) {
  var i, r = rng(12); S.sc = sc; S.r = new Float64Array(12); S.r[sc] = 1; S.w = new Float64Array(12); S.dw = new Float64Array(3); S.pc = []; for (i = 0; i < 11; i++) S.pc.push([1e-7, 1e-7, 1e-7]); S.ice = [[1e-7, 1e-7, 1e-7], [1e-7, 1e-7, 1e-7]]; S.rcol = []; for (i = 0; i < 9; i++) S.rcol.push([1e-7, 1e-7, 1e-7]);
  S.sl = new Float32Array(40 * 10 * 3); S.wt = new Float32Array(15); S.dl = new Float32Array(24); S.trk = new Float32Array(128); S.ac = new Float64Array(5); S.P = []; S.sd = 4711 + sc * 97; S.el = k.el + 1e-9; S.clk = 6 + 1e-9; S.cx = 20 + 1e-9; S.sx = 1e-9; S.rip = 1e-9; S.gl = 1e-9; S.gk = 0; S.lamp = 1e-9; S.cov = COV[sc] + 1e-9; S.damp = sc === 5 ? 0.8 : 1e-9; S.heap = sc === 6 ? 0.8 : 1e-9; S.bank = sc === 11 ? 0.9 : 1e-9; S.dust = sc === 11 ? 0.9 : sc === 2 ? 0.7 : 0.25; S.near = 1e-9; S.cut = 1e-9; S.cutx = 70 + 1e-9; S.airy = 0.1; S.heave = 1e-9; S.lum = 1e-9; S.wp = S.wf = S.wW = 1e-9;
  S.v = { ctr: 1.0001, haz: 1.0001, ovc: 1e-9, sun: 1e-9, sta: 1e-9, str: 1e-9, stm: 1e-9, halo: 1e-9, wind: 7.0001, w0: 1e-9, w2: 1e-9, w11: 1e-9, hzr: 1e-9 };
  S.R = { x: 60 + 1e-9, v: 1e-9, w: 1e-9, n: 0, u: 1e-9, key: -1, hd: 1e-9, hp: 1e-9, fold: 1e-9, hx: 12 + 1e-9, hy: 41 + 1e-9, bite: 1e-9, slip: 1e-9 }; S.H = { x: 1e-9, y: 1e-9, at: 1, go: -1, u: 1e-9, wait: 1e-9, spin: 1e-9, air: 1e-9, ph: 1e-9 };
  S.star = []; for (i = 0; i < 74; i++) S.star.push({ x: MT.floor(r() * 128), y: MT.floor(r() * 35), b: 0.4 + r() * 0.6, p: r() * 6.28, big: r() > 0.86, c: r() });
  for (i = 38; i < 90; i++) if (sc !== 2 && sc !== 11) S.trk[i] = 0.3 + 0.7 * hsh(i * 0.31 | 0);
}
var DEV = [[14, 40, 12, 2.6, 0.9, 0, 1], [52, 43, 17, 3.4, 1.7, 45, 0], [96, 40.5, 11, 2.2, 1.1, 80, 0]];
function step(S, sc, dt, k, first) {
  var i, w, v = S.v, u, q; S.clk += dt; S.el += clamp(k.el - S.el, -0.06 * dt, 0.06 * dt); if (first) S.el = k.el; var e = S.el, D = clamp((e - 0.12) / 0.6, 0, 1), N = clamp((0.12 - e) / 0.5, 0, 1); S.dw[0] = D; S.dw[1] = 1 - D - N; S.dw[2] = N;
  weigh(S, sc, dt); w = S.w; for (i = 0; i < 11; i++) tone(S, i, S.pc[i]);
  v.ctr = val(CTR, w); v.haz = val(HAZ, w); v.ovc = val(OVC, w); v.sun = val(SUN, w); v.sta = val(STA, w); v.str = val(STR, w); v.stm = w[11]; v.halo = v.sun; v.w0 = w[0]; v.w2 = w[2]; v.w11 = w[11]; v.hzr = w[4] * 0.3 + w[11] * 0.05 + w[6] * 0.08; v.wind += (k.wind - v.wind) * dt * 0.5;
  S.wp = w[1] * (1 - 0.45 * N); S.wf = w[4]; S.wW = w[2] + w[11] * 0.5; S.cx += dt * (1.3 + v.wind * 0.03); S.sx += dt * (7 + v.wind * 1.1); S.rip = (S.rip - dt * (0.015 + v.wind * 0.0042) + 1) % 1; S.heave = MT.sin(S.clk * 0.21) * 3.4;
  q = [252, 252, 255]; for (i = 0; i < 3; i++) { u = D * q[i] + (1 - D - N) * [250, 226, 236][i] + N * [178, 184, 236][i]; S.ice[0][i] = u + (S.pc[2][i] - u) * 0.16; u = D * [206, 184, 220][i] + (1 - D - N) * [136, 104, 160][i] + N * [86, 86, 150][i]; S.ice[1][i] = u + (S.pc[7][i] - u) * 0.22; }
  S.cov = to(S.cov, COV[sc] * (first ? 1 : w[sc] > 0.35 ? 1 : 0.2), dt * 0.075); if (COV[sc] === 0 && N > 0.5 && (sc < 2 || sc === 10)) S.cov = to(S.cov, 0.27, dt * 0.09);
  S.damp = to(S.damp, sc === 5 ? 1 : 0, dt * (sc === 5 ? 0.09 : 0.07)); for (i = 0; i < DAMP.length; i++) { u = ((S.clk + i * 7.3) % 34) / 34; q = MT.min(1.05, 0.25 + u * 1.2); S.dl[i] = S.damp * (u > 0.93 ? q * (1 - (u - 0.93) * 10) : q); }
  S.heap = to(S.heap, sc === 6 && w[6] > 0.4 ? 1 : 0, dt * 0.07); S.bank = to(S.bank, sc === 11 && MT.abs(S.R.v) < 0.2 && w[11] > 0.5 ? 1 : 0, dt * (MT.abs(S.R.v) > 0.2 ? 0.6 : 0.09));
  u = S.clk % 6.6; if (u < dt && !first) S.gk = (S.gk + 1) % 3; S.gl = u < 1.8 ? MT.pow(MT.sin(u / 1.8 * PI), 1.4) * (0.75 + 0.25 * MT.sin(u * 7)) : 0;
  q = MT.max(1 - D, w[4] * (0.9 - 0.42 * D), w[11], w[8] * 0.5); if (w[0] + w[10] > 0.5 && N < 0.5 && D < 0.9) q *= 0.75; S.lamp = to(S.lamp, q > 0.35 ? q : 0, dt * 0.8); if (first) S.lamp = q > 0.35 ? q : 0; S.airy = 0.06 + w[4] * 0.5 + w[11] * 0.4 + w[6] * 0.15;
}
function paint(S) {
  var w = S.w, v = S.v, D = S.dw[0], U = S.dw[1], N = S.dw[2], i, u, q, lit = S.pc[8], dk = S.pc[9], a;
  skyPx(S, v.sun); if (N * v.sta > 0.03) { starPx(S, N * v.sta); streakPx(S); } if (N * v.sta > 0.03 || N > 0.03) moons(S, clamp(N * 1.6 - 0.5, 0, 1) * clamp(v.sta * 1.5, 0, 1));
  sunPx(S, clamp(v.sun * 1.2, 0, 1)); if (v.ovc > 0.03) overPx(S, v.ovc * 0.92, w[5] + w[8] > 0.5); if (w[1] > 0.02) cirrusPx(S, w[1]); if (w[7] > 0.02) pelPx(S, S.r[7]); if (w[11] > 0.02) stormSky(S, w[11]);
  if (w[5] > 0.05) virga(S, w[5]);
  mkLut(S); landPx(S); if (w[10] > 0.001) wallPx(S, S.r[10]);
  if (w[6] > 0.03) falls(S, w[6], S.pc[8], S.pc[9], 26, S.heap, 1); if (w[4] > 0.02) fogPx(S, S.r[4]); if (w[4] > 0.05) falls(S, w[4], S.pc[8], S.pc[2], 6, 0, 0.55);
  /* slides: rock in fair weather, powder in the snow */
  q = w[0] + w[3] + w[1] * 0.8 + w[7]; if (q > 0.6) slide(S, (S.clk + 20) % 52 - 14, mix(S.pc[6], S.pc[8], 0.6), S.pc[3]); if (w[9] > 0.6) slide(S, S.clk % 30 - 8, S.ice[0], mix(S.ice[1], S.pc[5], 0.35));
  if (w[2] > 0.05) plume(S, w[2]);
  whirls(S); tracks(S); sandPx(S, v.str); slabs(S, w[8]); rcols(S); if (w[11] > 0.05) gust(S, w[11] * 0.7);
  var H = S.H; if (H.x < 30 || H.y > 30) copterPx(S); roverPx(S); if (!(H.x < 30 || H.y > 30)) copterPx(S); drift(S);
  if (S.R.bite > 0.2) { u = MT.round(S.R.x + DRL[0]); puff(S, u, LANE + 1, 5, 4, 9, S.pc[2], 0.75 * S.R.bite); }
  if (S.R.slip > 0.2) puff(S, MT.round(S.R.x) - 10, LANE + 1, 5, 4, 5, S.ice[0], 0.8 * S.R.slip);
  lampPx(S); if (w[4] > 0.02) fogFront(S, S.r[4]); bigDevil(S); grainPx(S);
  if (w[11] > 0.05) gust(S, w[11] * 0.4);
}
function whirls(S) { var a = S.w[0] * (S.dw[0] + S.dw[1] * 0.7) + S.w[1] * 0.8 * S.dw[0] + S.w[2], i, q, x, n = S.w[2]; if (a < 0.05) return; for (i = 0; i < 3; i++) { q = DEV[i]; if (!q[6] && n < 0.05) continue; var g = q[6] ? a : n; x = ((q[0] + S.clk * q[4] * (1 + n) + q[5]) % 150) - 12; devil(S, x, q[1], q[2] * MT.min(1, g * 1.3), q[3], i * 2, mix(S.pc[8], S.pc[6], 0.2 + 0.35 * S.dw[1]), mix(S.pc[9], S.pc[4], 0.3), MT.min(1, g) * 0.9); } }
/* the big whirl of a windy day: walks over the rover every 22 s and leaves its panels blue */
function bigDevil(S) { var n = S.w[2], u, x; S.near = 0; if (n < 0.1 && S.w[0] < 0.9) return; if (n >= 0.1) { u = S.clk % 22; x = -14 + u * 8.6; } else { u = S.clk % 64 - 30; if (u < 0 || u > 22 || S.dw[2] > 0.3) return; x = -14 + u * 7; n = 0.85; } if (x > 150) return; if (MT.abs(x - S.R.x) < 11) S.near = 1; devil(S, x, 52, 37 * MT.min(1, n * 1.2), 7, 1.7, mix(S.pc[8], S.pc[6], 0.3 + 0.25 * S.dw[1]), mix(S.pc[9], S.pc[4], 0.4), MT.min(1, n)); }
/* waves of dust that hide and give back the canyon */
function gust(S, a) { var x, y, n, c = S.pc[8], o = MT.floor(S.sx * 1.15), g, p, m; for (y = 14; y < 62; y++) for (x = 0; x < 128; x++) { g = MT.sin((x + y * 0.8 - S.sx * 0.9) * 0.05); n = ND[((y * 2) & 63) * 256 + ((x + y - o + 256000) & 255)] + g * 0.17; if (n < 0.6) continue; m = (n > 0.72 ? 0.34 : 0.18) * a * (x < 52 && y > 53 ? 0.6 : 1); p = (y * 128 + x) * 3; fb[p] += (c[0] - fb[p]) * m; fb[p + 1] += (c[1] - fb[p + 1]) * m; fb[p + 2] += (c[2] - fb[p + 2]) * m; } }
W3.add({
  id: 'marsoutpost', name: 'Mars Outpost',
  how: 'The great canyon of Mars, nobody there but two small machines. A wall banded in red and violet steps away into the distance over an old dry river bed, dunes with creeping dark ripples lie in front. A six-wheeled rover drives its lane, looks, drills and leaves tracks that the wind wipes out; a little helicopter hops from rock ledge to rock ledge. Ice clouds drag their shadows over the wall, whirls of dust cross the floor and sweep the rover clean, morning fog fills the canyon, damp streaks creep down warm slopes, sand pours over the rim, ice pellets leap in the low gravity, slabs of dry ice glide down the slope, dry snow whitens every ledge, a wall of dust glows from inside, a planet-wide storm makes the rover lay its mast down. The sun sets in a blue glow; at night two small moons stand over the frost.',
  ev: [{ id: 'supply', mean: 1200, dur: 9, ok: function (q) { return q.clear; }, night: true, draw: function (e) { meteor(e, 66, 4, -30, 14, '#ffe0b8'); } }],
  draw: function (c, o) {
    var k = wk(c, o), S = c.st.sp_marso, first = !S, sc = o.page && IX[o.page] !== undefined ? IX[o.page] : k.wx === 'clear' ? (k.wind > 20 ? 2 : 0) : k.wx === 'cloudy' ? 3 : k.wx === 'rain' ? 5 : k.wx === 'snow' ? 9 : 11;
    if (!MADE) make(); if (first) { S = c.st.sp_marso = {}; begin(S, sc, k); } S.sc = sc;
    step(S, sc, k.dt, k, first); rover(S, k.dt, sc, first); copter(S, k.dt, sc, first); grains(S, k.dt, first); paint(S);
  }
});
