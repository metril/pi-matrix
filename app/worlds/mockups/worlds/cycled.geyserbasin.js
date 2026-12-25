/* Geyser Basin, twelve weathers, nobody there. One fixed place painted once into maps: a huge rainbow spring close in front, sinter
   terraces that spill its hot water towards us, a geyser on a low mound behind, a mud pot, two fumaroles, bleached dead trees, pines, a
   snow-streaked range and two bison far off. Weather and hour are eased numbers that relight it, bend the geyser, thicken the steam, stir
   the rings and grow snow, slush, hail and flood by threshold.
   s.wt weather weights, s.hw hour weights, s.g slow ground, s.ey seconds into the geyser's round, s.bt seconds into the terrace's. */
var WX = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
var MT = [null,
  { d: ['#8cacd4', '#9cb8dc', '#aec6e4', '#c2d6ec', '#dce8f6'] },                                              /* 1 far range */
  { d: ['#3c8c74', '#4c9c7c', '#60ac84', '#78bc8c', '#98cc9c'], l: ['#30846c', '#3c9474', '#4ca47c', '#64b888', '#84cc98'], y: ['#548c80', '#649c88', '#78ac90', '#90bc98', '#accca8'] }, /* 2 far pines */
  { d: ['#c8b8c8', '#d8c8cc', '#e6d8d2', '#f2e8dc', '#fffaf0'], l: ['#a8a8c4', '#b8b8cc', '#c8c8d4', '#d8d8dc', '#ececec'] },  /* 3 sinter plain */
  { d: ['#b4a4c0', '#cab8c8', '#e0d0d0', '#f4e8dc', '#ffffff'], l: ['#a09cbc', '#b4b0c8', '#c8c4d0', '#dcdadc', '#f0f0f0'] },  /* 4 sinter mound and terrace rims */
  { d: ['#74b468', '#8cc46c', '#a8d074', '#c4dc80', '#dce894'], l: ['#48a464', '#5cb464', '#78c868', '#98d870', '#bce884'], y: ['#d0b078', '#dcc080', '#e8d08c', '#f4dc9c', '#fce8b0'] }, /* 5 meadow */
  { d: ['#8880a0', '#9c94b0', '#aca4bc', '#c0b8cc', '#d8d0dc'] },  /* 6 grey mud */
  { d: ['#74c4cc', '#8cd4d4', '#a8e2dc', '#c8f0e6', '#f0fff8'] },  /* 7 shallow terrace pools */
  { d: ['#cc6c48', '#dc7c48', '#e8904c', '#f0a45c', '#f8bc78'] },  /* 8 orange mats creeping over the sinter */
  { d: ['#74c0cc', '#9cd8dc', '#c0eae8', '#e4f8f4', '#ffffff'], m: ['#5cb4c4', '#78c6d0', '#98d6da', '#c4ecea', '#ffffff'] },  /* 9 hot water hanging over the lips; m in spate */
  { d: ['#a8bce0', '#c0d2f0', '#d6e4fa', '#eaf3ff', '#ffffff'] },                                              /* 10 snow */
  { d: ['#88a0b8', '#9cb4c8', '#b0c6d6', '#c6dae6', '#e0eef4'] },                                              /* 11 slush */
  { d: ['#88b8d8', '#a0cce4', '#bce0f0', '#d8f0fa', '#ffffff'] },                                              /* 12 ice, puddles */
  { d: ['#a498b0', '#b8acbc', '#ccc0c8', '#dcd4d8', '#ece6e4'] },  /* 13 the mud pot's cracked ring */
  { d: ['#1448a8', '#1c58bc', '#2468cc', '#307cdc', '#4c98ec'] },                                              /* 14.. the rings */
  { d: ['#1c80cc', '#2890d8', '#38a4e4', '#54b8ec', '#80d0f4'] },
  { d: ['#28b0c4', '#38c0cc', '#50ced4', '#78dede', '#a8f0ea'] },
  { d: ['#48bc84', '#5cca88', '#74d690', '#98e4a0', '#bcf0b4'] },
  { d: ['#e4c43c', '#f0d044', '#fadc50', '#ffe874', '#fff4a4'] },
  { d: ['#f08c30', '#f69c38', '#fcac48', '#ffc064', '#ffd68c'] },
  { d: ['#d05c40', '#dc6844', '#e8784c', '#f28c5c', '#fca878'] }];
MT.forEach(function (m) { if (m) for (var q in m) m[q] = m[q].map(function (h) { return C(h).map(function (v) { return v + 1e-7; }); }); });
var NM = MT.length;
/* ge height of the geyser, sm steam, bl wind, sp spate, su sun or moon showing, lu lush or wet, dr dry, oc streaked overcast, ms storm mass, lc low torn cloud,
   fg fog, hz haze, sh moving shade, th far thundercloud, rn rain, hl hail, st sleet, fk flakes, sn snow, ha lying hail, sl slush, fl runoff, pd puddles, ld dim,
   mx how far the rings are stirred */
var NUM = {
  clear: { ge: 1, sm: 0.2, su: 1, fl: 0.36 },
  partly: { ge: 0.94, sm: 0.24, bl: 0.12, su: 0.85, sh: 1, lu: 0.35, fl: 0.38 },
  windy: { ge: 0.95, sm: 0.4, bl: 1, su: 1, fl: 0.34, dr: 0.25, mx: 0.3 },
  cloudy: { ge: 0.94, sm: 0.5, oc: 0.85, fl: 0.38, lu: 0.2 },
  fog: { ge: 1, sm: 0.8, fg: 1, fl: 0.38, lu: 0.2 },
  rain: { ge: 0.8, sm: 0.75, oc: 1, hz: 0.18, rn: 0.5, lu: 1, fl: 0.6, pd: 0.55, wt: 0.7, mx: 0.15 },
  downpour: { ge: 0.6, sm: 0.7, oc: 0.4, lc: 1, hz: 0.36, rn: 1, lu: 0.8, fl: 1, sp: 1, pd: 1, wt: 1, mx: 1 },
  hail: { ge: 0.85, sm: 0.5, oc: 0.4, su: 0.3, hl: 1, ha: 1, bl: 0.15, fl: 0.4, mx: 0.2 },
  sleet: { ge: 0.7, sm: 0.8, oc: 1, st: 1, sl: 1, hz: 0.25, bl: 0.18, fl: 0.42, pd: 0.8, wt: 0.6, mx: 0.1 },
  snow: { ge: 1, sm: 1.05, oc: 0.3, fk: 1, sn: 1, hz: 0.1, fl: 0.38, su: 0.3 },
  lightning: { ge: 0.9, sm: 0.3, th: 1, dr: 1, fl: 0.2, ld: 0.05, su: 0.25 },
  storm: { ge: 0.8, sm: 0.6, bl: 1.25, ms: 1, rn: 0.8, lu: 0.4, fl: 0.8, sp: 1, pd: 0.8, hz: 0.14, ld: 0.3, wt: 1, mx: 0.7 }
};
var KEYS = ['ge', 'sm', 'bl', 'sp', 'su', 'lu', 'dr', 'oc', 'ms', 'lc', 'fg', 'hz', 'sh', 'th', 'rn', 'hl', 'st', 'fk', 'sn', 'ha', 'sl', 'fl', 'pd', 'ld', 'wt', 'mx'];
/* light by day, dusk, night: sky top, middle, foot | shade | light | air | cloud dark, cloud lit. The evening sky repeats the rings of the spring. */
var LT = {
  clear: ['3c98ec 78c0f8 d0effc b8c8f0 fffbee dcecfa b4c8ec ffffff', '1c5c8c 58b4a4 ffe268 4c7490 ffdc64 b8d498 3c6c88 ffe88c', '081848 143878 3478b0 30589c c8e8ff 4878b0 1c3c78 6090cc'],
  partly: ['3088e4 6cb4f4 c4e4fc a0b4e4 fff8e0 d4e6f8 9cb0e0 ffffff', '3464b0 88a0cc ffb464 5c74b0 ffb868 e8b490 5c64a0 ffb070', '181848 343484 6c70bc 4c50a0 d4d4ff 6c70b8 30347c 9ca0e4'],
  windy: ['1c70dc 4ca4f4 a8dcfc a8c0f0 fffce8 d0e8fc a8c8f0 ffffff', '64204c dc4848 ffa03c 7c4070 ffa050 f08058 98305c ff9048', '04282c 0c5450 389484 285c64 b4f8dc 40887c 145048 70bca4'],
  cloudy: ['a4b0c8 b8c4d8 d4dce8 bcc4dc eceef4 ccd4e4 94a4c0 e0e6f0', '505870 7c8098 f4c098 747c98 f0c8a4 a8a4b0 4c5470 b0a4b0', '182030 2c384c 54647c 505e78 a8bcd8 5c6c80 242e40 505e74'],
  fog: ['c8d4d8 d4dee0 e4eae8 c8d4dc f8f4ec dce6e8 c4d0d4 f0f4f0', 'a09490 dca880 fcd094 94848c ffd49c e8b894 b09090 fcd8a4', '304450 547484 90b4c0 405c70 d0f0fc 688c9c 40586c 98b8c4'],
  rain: ['7490b8 90aaca b0c6da a8bcdc d0dff0 b0c6da 6480ac acc0d8', '24446c 4c7898 98c8c8 507898 bce0dc 78a4b0 24446c 6c9cb0', '0c2438 1c4454 3c7478 285c70 94d4cc 44787c 102c40 34646c'],
  downpour: ['5c7478 748c8c 94aca8 94acb4 bcd0cc a0b8b4 4c6468 90a8a4', '202c50 3c4c80 7c90c8 505c98 a8b8ec 7084b4 1c2648 5c70ac', '0a1024 182448 384c84 34427c 90a8e4 485c94 0c1430 3c4c88'],
  hail: ['3c84b0 7cbcd0 d8f2e8 a4c4dc fcfff4 d0eaec 5488ac ecf8f4', '24344c 5c746c e4ec7c 547080 f0f090 b8c898 283c50 b0b868', '0c2848 1c5480 5cacc8 34688c c4f0ff 6098b8 143858 5ca0c0'],
  sleet: ['8894a4 9ca8b4 b4c0c8 a4b0c0 c8d2da b0bcc6 748494 b0bcc6', '48505c 6c7474 c8bc9c 707c84 d0ccb0 a0a49c 3c444c 949488', '141c22 28363c 54686e 485c64 a8c0c4 607478 1a2428 48585e'],
  snow: ['90b4e0 b4d0f0 e0ecf8 b8ccee ffffff dae8f8 a4c0e4 f8fbff', '3c5cb0 88a0dc fccccc 7490d4 ffd8d0 b8c0e8 5c7cc0 f8ccd0', '10205c 203e90 5080cc 4064b4 d8ecff 6490cc 2c4c94 88ace8'],
  lightning: ['6480ec b4b4fc ffe0b8 a8a4ec fff0dc dccdf0 7c80cc ffecf0', '3c2058 a84c68 ffbc6c 5c3c7c ffc890 c07c80 3c2450 e08870', '100c30 302058 7858a8 4c3c84 c0a4fc 644894 1c1438 5c4494'],
  storm: ['44545c 7c8c80 f4ecb0 7c909c c4d0c8 98a8a4 34444c 74888c', '141c2c 34404c e8a05c 445c70 f0b890 707c84 121a28 566878', '060c14 142028 4c7470 2c4c54 a0dccc 40605c 080e14 304c50']
};
for (var q0 in LT) LT[q0] = LT[q0].map(function (l) { return l.split(' ').map(function (h) { return C('#' + h); }); });
/* ---- the place ---- */
var G = null, VX = 90, VY = 27, PX = 54, PY = 41.5, RAD = 50, SUNX = 62, MOONX = 66, MUD = [112, 39.6, 7.6, 2.5];
/* noise that repeats exactly, so nothing scrolling ever shows a seam */
function lat(x, y, a, b, sd) { var xi = Math.floor(x), yi = Math.floor(y), u = x - xi, v = y - yi, x1 = (xi + 1) % a, y1 = (yi + 1) % b; xi %= a; yi %= b; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); var p = hsh(xi + yi * 57 + sd), q = hsh(x1 + yi * 57 + sd), r = hsh(xi + y1 * 57 + sd), s = hsh(x1 + y1 * 57 + sd); return p + (q - p) * u + (r - p) * v + (p - q - r + s) * u * v; }
function tile(a, b, sd) { var N = new Float32Array(256 * 64), x, y; for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) N[y * 256 + x] = lat(x / 256 * a, y / 64 * b, a, b, sd) * 0.55 + lat(x / 128 * a, y / 32 * b, a * 2, b * 2, sd + 9) * 0.29 + lat(x / 64 * a, y / 16 * b, a * 4, b * 4, sd + 23) * 0.16; return N; }
function sm_(N, x, y) { var xi = Math.floor(x), yi = Math.floor(y), u = x - xi, v = y - yi, a = (yi & 63) << 8, b = (yi + 1 & 63) << 8, z = xi + 1 & 255; xi &= 255; return (N[a + xi] * (1 - u) + N[a + z] * u) * (1 - v) + (N[b + xi] * (1 - u) + N[b + z] * u) * v; }
function pl(P_, x) { for (var i = 1; i < P_.length; i++) if (x <= P_[i][0]) { var a = P_[i - 1], b = P_[i]; return a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]); } return P_[P_.length - 1][1]; }
var RIDGE = [[0, 14.5], [6, 13], [11, 10], [15, 8.6], [19, 11.4], [24, 10.6], [29, 13.8], [34, 14.4], [40, 17], [47, 18.4], [54, 19.6], [64, 20.4], [74, 19.2], [82, 17.2], [90, 17.6], [99, 14.4], [106, 13], [113, 15], [120, 13.8], [128, 16]];
function poolE(x, y) { var dx = (x - PX) * (x < PX ? 0.99 : 1.02), dy = (y - PY) * (y < PY ? 4.25 : 4), an = Math.atan2(dy, dx), n = wnoise(Math.cos(an) * 1.7 + 5, Math.sin(an) * 1.7 + 5), n2 = wnoise(Math.cos(an) * 5 + 15, Math.sin(an) * 5 + 15), r = Math.sqrt(dx * dx + dy * dy); return r + ((n - 0.5) * 8 + (n2 - 0.5) * 5) * Math.min(1, r / 24); }
/* where the rings change, and which ring every half step belongs to */
var RW = [13, 20.5, 26.5, 32, 38, 44.5], RLUT = new Uint8Array(160);
(function () { for (var i = 0, n; i < 160; i++) { for (n = 0; n < 6 && i / 2 > RW[n]; n++); RLUT[i] = 14 + n; } })();
/* the terraces: how far down each lip lies below the spring's edge */
var LIP = [0.7, 5.6, 11.4, 17.8, 40];
function edgeY(x) { var u = (x - 54) / 55, e = u * u < 1 ? 41.5 + 12.2 * Math.sqrt(1 - u * u) : 0; return Math.max(e, 45.4 + 0.8 * Math.sin(x * 0.2)); }
var BRX = 80, BRN = 0; /* the lip that breaks and grows again */
function build() {
  var f = function () { return new Float32Array(NP); }, x, y, i, n, m, v, z, a, b, d, e, L0, L1, L2, sn, fl, j, r;
  G = { m: new Uint8Array(NP), sh: new Uint8Array(NP), z: f(), sn: f(), ha: f(), sl: f(), fl: f(), pd: f(), e: f(), br: f().fill(9), ic: new Uint8Array(NP), ph: new Uint8Array(NP), L: [f(), f(), f()], nb: tile(16, 8, 3), st: tile(5, 12, 71), pool: new Uint8Array(NP) };
  var tops = []; for (x = 0; x < W; x++) tops.push(23.4 - wnoise(x * 0.12, 4) * 1.6); /* a far wood of single uneven spires */
  for (x = 0, n = 0; x < 130; n++) { var h = (2.2 + hsh(n * 3.7) * 3.6) * (x > 80 && x < 100 ? 0.6 : 1) * (x > 46 && x < 76 ? 0.7 : 1); for (j = -2; j < 3; j++) if (x + j >= 0 && x + j < W) tops[x + j] = Math.min(tops[x + j], 23.6 - h + Math.abs(j) * (1.5 + hsh(n + 4))); x += 2 + Math.floor(hsh(n * 7.1) * 2.6); }
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) {
    i = y * W + x; m = 0; v = 0.5; z = 1; L0 = 0.85; L1 = 0.1; L2 = 0.2; sn = 9; fl = 9; G.sl[i] = 9; G.pd[i] = 9; e = 99;
    var beam = Math.exp(-Math.abs(x - SUNX - (y - 26) * 0.1) / 36), mbeam = Math.exp(-Math.abs(x - MOONX) / 44), ter = -1, rim = false, face = false;
    r = pl(RIDGE, x);
    if (y >= r) { b = y - r; d = x - b * 0.62; a = pl(RIDGE, d + 1.2) - pl(RIDGE, d - 1.2); m = 1; v = a < -0.15 ? 0.66 : a > 0.9 ? 0.22 : 0.44; if (b < 1) v = 0.75; z = 0.92; L1 = x < SUNX ? (a > 0.1 ? 0.6 : 0.12) : (a < -0.1 ? 0.6 : 0.15); L2 = b < 1.2 ? 0.6 : 0.3; sn = 0.2 + b * 0.06;
      /* old snow lies in gullies that run down from the crest */
      if (r < 17.5 && b < 9 && wnoise(d * 0.62 + 3, 6 + b * 0.09) > 0.42 + b * 0.045) v = a > 0.3 ? 0.75 : 1; }
    if (y >= tops[x]) { m = 2; v = 0.42 + (y - tops[x] < 1 ? 0.3 : 0) - (y - 20) * 0.05; z = 0.78; L1 = y - tops[x] < 1 ? 0.65 * beam + 0.1 : 0.06; L2 = y - tops[x] < 1 ? 0.65 : 0.2; sn = 0.32 + (y - tops[x]) * 0.42 + hsh(x * 3) * 0.24; }
    if (y >= 24) {
      m = 3; z = 0.66 - (y - 24) * 0.018; v = 0.62 + (wnoise(x * 0.05, y * 0.3) - 0.5) * 0.6; if (wnoise(x * 0.07 + 9, y * 0.42 + 2) > 0.6 - (y < 27 ? 0.2 : 0) && y < 33 && Math.abs(x - VX) > 12) { m = 5; v = 0.45 + (y < 26 ? 0 : 0.2); }
      L1 = 0.2 + 0.62 * beam; L2 = 0.4 + 0.42 * mbeam; sn = 0.3 + 0.35 * wnoise(x * 0.12, y * 0.35);
      if (y < 30 && hsh(Math.floor((x - SUNX) / (1 + (y - 25) * 0.05) * 0.36) + 5) > 0.5 && Math.abs(x - SUNX) > 5) L1 *= 0.35;
      /* the mound */
      d = Math.abs(x - VX - (y - VY) * 0.25) - 2.1 - (y - VY) * 1.45 - 1.4 * (wnoise(x * 0.5, y * 0.9) - 0.5); if (y >= VY && y < 34 && d < 0) { m = 4; a = (x - VX) / (3 + (y - VY) * 1.6); v = 0.68 - a * 0.42 + (y === VY + 3 || y === VY + 5 ? -0.12 : 0.05); L1 = a < 0.15 ? 0.95 : 0.12; L2 = a < 0.3 ? 0.9 : 0.35; sn = y < 32 ? 9 : 0.75; fl = 0.2 + Math.abs(a + 0.25) * 0.9; if (y === VY && Math.abs(x - VX) < 2) { v = 0.2; fl = 9; } }
      e = poolE(x, y); d = e - RAD; a = y - edgeY(x) + 2.6 * (wnoise(x * 0.1, 7) - 0.5) + 0.5 * Math.sin(x * 0.31 + 1.3 * Math.sin(x * 0.11));
      var calm = x < 54 && y > 52 ? 0.45 : 1;
      if (y > 44 && a >= LIP[0] && d > 0) { /* terraces: a bright lip, a shaded face, a shallow pool behind the next lip */
        for (n = 0; a >= LIP[n + 1]; n++); b = a - LIP[n]; ter = n; z = 0.2; m = 4; var fh = n === 0 ? 2 : 3;
        if (b < 1) { rim = true; v = 0.92; L1 = 0.95 * beam + 0.1; L2 = 0.9; sn = 0.62; }
        else if (b < 1 + fh) { face = true; v = b < 2 ? 0.6 : b < 3 ? 0.44 : 0.3; L1 = 0.12; L2 = 0.3; sn = 0.95 + 0.4 * hsh(x * 2.3); }
        else { m = 7; v = b < 2 + fh ? 0.42 : 0.7; L1 = 0.35 + 0.5 * beam; L2 = 0.65; sn = 1.02 + 0.4 * wnoise(x * 0.3, y); }
        v = 0.6 + (v - 0.6) * (calm < 1 ? 0.7 : 1);
        /* thin sheets hang over the lips wherever the water finds a low place; in spate over all of them */
        r = wnoise(x * 0.15 + n * 7.3, n * 3.1); fl = m === 7 ? 9 : 0.1 + Math.max(0, r - 0.16) * 1.15; if (rim) fl += 0.05;
        /* rust from the spring runs over the first face */
        if (face && n === 0) { m = 8; v = 0.95 - b * 0.16 + (wnoise(x * 0.2, 5) - 0.5) * 0.4; L1 = 0.45; L2 = 0.55; fl = Math.min(fl, 0.72); }
        if (calm < 1 && rim) { L2 = 0.6; L1 *= 0.75; }
        /* the breaking lip: a gap, and the fan of water it lets out */
        if (n >= BRN) { r = Math.abs(x - BRX - (y - 53) * 0.35) / (n === BRN ? 5.5 : 6.5 + (n - BRN) * 2 + (b > 2 ? 1.5 : 0)); G.br[i] = r + (n - BRN) * 0.05 + (hsh(x * 5.1) - 0.5) * 0.12; }
      } else if (d >= 0 && y > 33) { m = 4; v = d < 2.4 ? 0.9 : 0.66; if (d < 2.4) { L1 = Math.max(L1, 0.6 * beam + 0.2); L2 = 0.8; } if (y > 43) sn = 0.8; }
      /* orange mats finger out over the pale sinter from the spring's edge */
      if (d >= 0 && d < 9 && ter < 0) { r = Math.atan2((y - PY) * 4.1, x - PX); if (wnoise(r * 9 + 20, 3) * 9.5 > d + 2.2) { m = 8; v = 0.55 - d * 0.03; L1 = 0.3 + 0.55 * beam; L2 = 0.6; } }
      /* the mud pot in its cracked ring */
      a = (x - MUD[0]) / MUD[2]; b = (y - MUD[1]) / MUD[3]; r = Math.sqrt(a * a + b * b) + (wnoise(x * 0.5, y * 0.8) - 0.5) * 0.24; if (r < 1.45 && ter < 0) { fl = 9; if (r < 1) { m = 6; v = 0.5 - b * 0.12; L1 = 0.3 + 0.3 * beam; L2 = 0.5; sn = 9; G.pd[i] = 9; } else { m = 13; v = b < 0 ? 0.1 : 0.85; sn = 1.3; L2 = 0.6; } }
      sn += 1.1 * Math.exp(-Math.max(0, d) / 4.5) * (ter < 0 ? 1 : 0.12); sn += ter < 0 ? Math.max(0, 0.9 - Math.abs(x - MUD[0]) / 12 - Math.abs(y - MUD[1]) / 5) : 0;
      if (d < 0) { for (n = 0; n < 6 && e > RW[n]; n++); m = 14 + n; v = 0.5; z = 0.42 - (y - 27) * 0.01; sn = 9; fl = 9; G.pool[i] = 1; L1 = 0.35 + 0.5 * Math.exp(-Math.abs(x - SUNX) / 16); L2 = 0.4 + 0.4 * Math.exp(-Math.abs(x - MOONX) / 18); }
      G.e[i] = e + 1e-3;
      G.ph[i] = d < 0 ? Math.floor(e * 1.7 + wnoise(x * 0.1, y * 0.35) * 9) & 31 : Math.floor((face || rim ? y * 5 : y * 2.6 + x * 0.5) + wnoise(x * 0.4, y * 0.12) * 12 + (m === 4 && y < 36 ? y * 2 : 0)) & 31;
      if (ter < 0 && d > 3 && y > 26 && y < 44 && m === 3) { a = wnoise(x * 0.13 + 30, y * 0.6); if (a > 0.62) G.pd[i] = 0.3 + (0.95 - a) * 2; }
    }
    v += (bayer(x, y) - 0.5) * (m === 3 || m === 5 ? 0.1 : 0);
    G.m[i] = m; G.sh[i] = clamp(Math.floor(v * 5), 0, 4); G.z[i] = m ? z : 1; G.sn[i] = sn; G.fl[i] = fl; G.L[0][i] = clamp(L0, 0, 1); G.L[1][i] = clamp(L1, 0, 1); G.L[2][i] = clamp(L2, 0, 1);
    if (G.sl[i] === 9 && sn < 1.2 && m !== 7) G.sl[i] = 0.12 + sn * 0.62;
    if (face) { a = hsh(x * 3.7 + ter * 11); if (ter && a > (b < 2 ? 0.12 : b < 3 ? 0.45 : 0.75)) G.ic[i] = 1; }
    G.ha[i] = m > 1 && m < 14 && sn < 1.45 ? 0.12 + (sn < 0.5 ? 0 : (sn - 0.5) * 0.42) + (m === 2 ? sn * 0.6 + 0.6 * hsh((x >> 1) * 7.1 + (y >> 1) * 13.3) : 0.95 * wfbm(x * 0.17, y * 0.5) + 0.35 * hsh((x >> 1) * 7.1 + (y >> 1) * 13.3)) : 9;
  }
}
/* ---- what the weather is just now ---- */
var P = {}, SK = null, CUR = null, HWT = null, UP = { sn: 13, ha: 12, sl: 12, fl: 12, pd: 11, lu: 8, dr: 10, sp: 10 };
var HRS = [0, 1, 2], UPS = Object.keys(UP), NV = WX.map(function (w) { return Float64Array.from(KEYS, function (q) { return NUM[w][q] || 0; }); }); KEYS.forEach(function (q) { P[q] = 1e-9; }); P.dk = P.cold = P.ed = 1e-9;
function ease_(w, L, n, dt, T) { var z; if (w[n] >= 1) return; var t = Math.min(1, w[n] + dt / T), i = (1 - t) / (1 - w[n]); for (z = 0; z < L.length; z++) w[L[z]] *= i; w[n] = t; }
function gust(k, x) { var p = m1(k.s.gt - x / 260, 1); return smooth01(p, 0, 0.22) * (1 - smooth01(p, 0.45, 0.85)); }
var RND = 32, START = { clear: 1, partly: 4, windy: 2, cloudy: 6, fog: 3, rain: 5, downpour: 1, hail: 7, sleet: 2, snow: 4, lightning: 5, storm: 3 };
/* the geyser's round: seethes, three false starts, each higher, a breath, then it roars up, stands, sinks, drains */
function bump(p, a, b) { return p > a && p < b ? Math.sin(Math.pow((p - a) / (b - a), 0.7) * PI) : 0; }
function round_(p) { var e = 0, sp = 0.16 * bump(p, 3, 4.6) + 0.27 * bump(p, 5.6, 7.6) + 0.44 * bump(p, 8.8, 11.4); if (p >= 13 && p < 14.8) e = 1 - Math.pow(1 - (p - 13) / 1.8, 2.4); else if (p >= 14.8 && p < 24) e = 1; else if (p >= 24 && p < 28.5) e = 1 - smooth01(p, 24, 28.5); return Math.max(e, sp); }
function setup(s, sc, n) { s.first = true; s.wt = {}; WX.forEach(function (w) { s.wt[w] = 1e-12; }); s.wt[sc] = 1; s.hw = new Float64Array(3); s.hw[n] = 1; s.bow = undefined; s.bi = 1e-9; s.g = {}; UPS.forEach(function (q) { s.g[q] = (NUM[sc][q] || 0) + 1e-9; }); s.sc = sc; s.hr = n; s.ka = 99.001; s.kh = 99.001; s.gt = 0.3; s.wp = 1e-9; s.dd = 1e-9; s.vr = 1e-9; s.vd = 1e-9; s.ey = START[sc] + 1e-9; s.er = 1e-9; s.pu = 0.3 + 1e-9; s.sw = 1e-9; s.br = -1e-9; s.bt = 6 + 1.5 * START[sc] + 1e-9; s.wq = 1e-9; s.by = 0.001; for (var y_ = 44; y_ < 63; y_++) if (G.br[y_ * W + BRX] < 9) { s.by = y_ + 0.001; break; } s.sunx = 19.001; s.ac = {}; s.lm = (n || sc === 'storm' || sc === 'downpour' ? 1 : 0) + 1e-9; }
function turned(s, sc) { if ((sc === 'clear' || sc === 'partly') && (s.sc === 'rain' || s.sc === 'downpour') && s.ka > 6) s.bow = 0; else if (sc !== 'clear' && sc !== 'partly') s.bow = undefined; s.sc = sc; s.ka = 1e-9; }
function sums(s) { var i, j, v; for (i = 0; i < KEYS.length; i++) { v = 1e-12; for (j = 0; j < 12; j++) v += NV[j][i] * s.wt[WX[j]]; P[KEYS[i]] = v; } }
/* what lies on the ground comes and goes at its own pace */
function ground(s, sc, dt) { var i, q, v, t; for (i = 0; i < UPS.length; i++) { q = UPS[i]; v = s.g[q]; t = NUM[sc][q] || 0; if (s.ka > (q === 'lu' ? 2 : 4) || v > t && s.ka > 2) v = v < t ? Math.min(t, v + dt / UP[q]) : Math.max(t, v - dt / UP[q]); s.g[q] = P[q] = v; } }
function hues(s) {
  var i, j, w, q, a, b, t, z, m; CUR = []; for (j = 0; j < 8; j++) CUR.push([1e-7, 1e-7, 1e-7]); SK = [null, null, null];
  for (i = 0; i < 3; i++) { if (s.hw[i] < 0.001) continue; q = SK[i] = []; for (j = 0; j < 8; j++) { a = [1e-7, 1e-7, 1e-7]; q.push(a); for (z = 0; z < 12; z++) { t = s.wt[WX[z]]; if (t > 0.001) { b = LT[WX[z]][i][j]; a[0] += b[0] * t; a[1] += b[1] * t; a[2] += b[2] * t; } } m = CUR[j]; for (t = 0; t < 3; t++) m[t] += a[t] * s.hw[i]; } }
}
function state(k, s, o) {
  var sc = o.page && NUM[o.page] ? o.page : o.wx === 'cloudy' ? 'cloudy' : o.wx === 'rain' ? 'rain' : o.wx === 'snow' ? 'snow' : o.wx === 'storm' ? 'storm' : o.wind > 22 ? 'windy' : 'clear', n = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0, dt = k.dt, v;
  if (!s.wt) setup(s, sc, n); if (s.sc !== sc) turned(s, sc); if (s.hr !== n) { s.hr = n; s.kh = 1e-9; }
  s.ka += dt; s.kh += dt; ease_(s.wt, WX, sc, dt, 10); ease_(s.hw, HRS, n, dt, 12); HWT = s.hw; sums(s); ground(s, sc, dt);
  s.ey = m1(s.ey + dt, RND); s.er = round_(s.ey) * P.ge; s.pu += (Math.min(1, s.er * 1.1) - s.pu) * (1 - Math.exp(-dt * (s.er > s.pu ? 1.6 : 0.3))); s.sw = smooth01(s.ey, 15, 21) * (1 - smooth01(s.ey, 25, 32)); s.wq += dt * (2.2 + 7 * P.bl + 5 * P.mx); s.bt = m1(s.bt + dt, BRT); s.br = smooth01(s.bt, 25.9, 27) * (1.05 - 1.1 * smooth01(s.bt, 31, 42.5)); s.gt += dt / (6.5 - 2 * Math.min(1, P.bl)); s.wp += dt * (7 + 7 * P.fl + 3 * P.bl); s.dd += dt * (1.2 + 8 * P.bl); s.vr += dt * (5 + 2 * P.sm); s.vd += dt * (1.2 + 15 * P.bl);
  s.sunx = 60 + 34 * Math.sin(k.t * 0.17 + 0.4); hues(s);
  P.dk = 1 - s.hw[0]; P.cold = Math.max(P.sn, P.sl * 0.7); v = s.hr || sc === 'storm' || sc === 'downpour' ? 1 : 0; if (!v || s.kh > 3 && s.ka > 1.5) s.lm = clamp(s.lm + (v ? dt : -dt) / 1.6, 0, 1); return sc;
}
/* a colour standing in light L (one value per hour, or a number) */
function lit(c, L, bo) { var r = [1e-7, 1e-7, 1e-7], i, j, m = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15, w, l, u, q; for (i = 0; i < 3; i++) { w = HWT[i]; if (w < 0.001) continue; l = typeof L === 'number' ? L : L[i]; q = i ? 0.74 : 0.97; for (j = 0; j < 3; j++) { u = c[j] * q + m * (1 - q); r[j] += w * u * (SK[i][3][j] * (1 - l) * (i ? bo || 1 : 1) + SK[i][4][j] * l) / 255; } } for (j = 0; j < 3; j++) r[j] = Math.min(255, r[j]); return r; }
/* water and steam stay whitish: light only leans them */
function white(L, lean) { var c = lit([255, 255, 255], L), m = Math.max(c[0], c[1], c[2]), l = lean === undefined ? 0.6 : lean; return [m + (c[0] - m) * l, m + (c[1] - m) * l, m + (c[2] - m) * l]; }

/* the far thundercloud is the shared storm front; s.dfa fades sun and moon while it is up */
function storm_(k, s) { var f = s.sfr || (s.sfr = STORMF.make({ id: 'geyserbasin', x0: 0, x1: 128, y1: 26, top: 0, base: 13, ground: 20, size: 'wide', free: [6, 80], light: -1, from: -1 })); STORMF.step(f, smooth01(s.wt.lightning, 0, 0.45), k.t); s.dfa = s.dfa === undefined ? (f.on ? 0 : 1) : clamp(s.dfa + (f.on ? -k.dt : k.dt) / 1.5, 0, 1); }
/* ---- sky ---- */
function skyRows() {
  var y, x, i = 0, f, A, B, r, g, b; for (y = 0; y < 27; y++) { f = Math.min(2, Math.floor(Math.min(y, 23) / 24 * 10) / 9 * 2) + 1e-9; if (f < 1) { A = CUR[0]; B = CUR[1]; } else { A = CUR[1]; B = CUR[2]; f -= 1; }
    r = A[0] + (B[0] - A[0]) * f; g = A[1] + (B[1] - A[1]) * f; b = A[2] + (B[2] - A[2]) * f; for (x = 0; x < W; x++, i += 3) { fb[i] = r; fb[i + 1] = g; fb[i + 2] = b; } }
}
function starry(sa) { var i, x, y; for (i = 0; i < 44; i++) { x = Math.floor(hsh(i * 3.3 + 2) * 128); y = Math.floor(hsh(i * 8.1 + 4) * 17); px(x, y, i % 5 ? '#d0e0ff' : '#ffe8d0', sa * (0.4 + 0.5 * hsh(i * 1.9)) * (x < 62 ? 0.6 : 1)); } }
function heaven(k, s) {
  var a, w = s.hw; skyRows();
  var open = clamp(1 - P.oc * 1.3 - P.ms - P.fg - P.lc - P.th * 0.4, 0, 1), sa = open * smooth01(w[2], 0.5, 1);
  if (sa > 0.02) starry(sa);
  var sy = -14 * w[0] + 17 * w[1] + 40 * w[2], my = 8 + 24 * (1 - smooth01(w[2], 0, 0.9)), su = P.su;
  if (w[1] > 0.02) { puff(SUNX, 20, 40, SK[1][4], 0.6 * w[1] * (0.15 + 0.85 * su)); if (su > 0.4) { a = Math.min(1, w[1] * 12) * smooth01(su, 0.4, 0.8) * s.dfa; puff(SUNX, sy, 12, '#fffac8', 0.75 * a); disc(SUNX, Math.round(sy), 4, '#fffbd8', a); } }
  if (w[2] > 0.02 && su > 0.4) { a = smooth01(su, 0.4, 0.8) * smooth01(w[2], 0.1, 0.5) * s.dfa; puff(MOONX, my, 14, SK[2][4], 0.45 * a); disc(MOONX, Math.round(my), 3, '#f4f6ea', a); px(MOONX + 1, Math.round(my) - 1, '#d0d6dc', a); px(MOONX - 1, Math.round(my) + 1, '#d8dce4', a); }
}
/* clouds drawn by hand: each letter is one billow and is shaded on its own; u = flat foot */
function sprite(R) {
  var h = R.length, w = 0, x, y, B = {}, q, e, u, v, g, o; R.forEach(function (r) { w = Math.max(w, r.length); }); o = { w: w, h: h, a: new Int8Array(w * h).fill(-1), b: new Int8Array(w * h).fill(-1), e: new Float32Array(w * h) };
  function at(x, y) { return y < 0 || y >= h || x < 0 || x >= R[y].length ? '.' : R[y].charAt(x); }
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { q = at(x, y); if (q === '.') continue; e = B[q] || (B[q] = [99, 0, 99, 0]); e[0] = Math.min(e[0], x); e[1] = Math.max(e[1], x); e[2] = Math.min(e[2], y); e[3] = Math.max(e[3], y); }
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { q = at(x, y); if (q === '.') continue; e = B[q]; u = 2 * (x - e[0]) / (e[1] - e[0] || 1) - 1; v = 2 * (y - e[2]) / (e[3] - e[2] || 1) - 1; g = (wnoise(x * 0.5, y * 0.7 + 3) - 0.5) * 1.7; var ya = y / h;
    o.a[y * w + x] = q === 'u' ? 0 : clamp(Math.floor(3.4 - v * 1.1 - u * 0.9 + g - ya * 0.9), 0, 4); o.b[y * w + x] = q === 'u' ? (ya > 0.9 ? 3 : 2) : clamp(Math.floor(2.4 - v * 0.8 + u * 1.3 + g * 0.6), 0, 4);
    for (g = 1; g < 7; g++) if (at(x - g, y) === '.' || at(x + g, y) === '.' || at(x, y - g) === '.' || at(x, y + g) === '.') break; o.e[y * w + x] = g + wnoise(x * 0.4, y * 0.4) * 3; }
  return o;
}
var CU1 = sprite(['...............aaaa', '.............aaaaaaa', '.........bb.aaaaaaaaa.ccc', '.......bbbbbaaaaaaaaaccccc', '...dd.bbbbbbbaaaaaaaccccccc', '..ddddbbbbbbbbaaaaacccccccc.ee', '.ddddddbbbbbbbbaaaacccccccceeee', 'dddddddddbbbbbbaaaccccccceeeeeeee', '.dddddddddbbbbbbaaccccccceeeeeeeeee', '...uuuuuuuuuuuuuuuuuuuuuuuuuuuuuu', '........uuuuuuuuuuuuuuu.uuu']);
var CU2 = sprite(['......aaa', '....aaaaaa', '....aaaaaaabbb', '.ccaaaaaaabbbbbb', 'cccccaaaaabbbbbbbb', '.cccccaaaabbbbbbbbb', '..uuuuuuuuuuuuuuu', '......uuuuuu']);
function show(S, X, Y, cs, w, F) {
  var x, y, q, i, a, c, d, dk = HWT[1], th = (1 - w) * 11; if (w < 0.01) return; X = Math.round(X); Y = Math.round(Y);
  for (y = 0; y < S.h; y++) for (x = 0; x < S.w; x++) { q = y * S.w + x; if (S.a[q] < 0 || X + x < 0 || X + x >= W || Y + y < 0) continue; a = clamp(S.e[q] - th, 0, 1); if (a <= 0) continue; c = cs[Math.round(S.a[q] * (1 - dk) + S.b[q] * dk)]; i = ((Y + y) * W + X + x) * 3; d = 0;
    if (F && F.a > 0.01) d = Math.floor(F.a * Math.exp(-((x - F.x) * (x - F.x) + (y - F.y) * (y - F.y) * 1.8) / 170) * (0.25 + 0.16 * S.a[q] + 0.7 * sm_(G.nb, x * 5, y * 5)) * 5) / 5;
    fb[i] += (c[0] + (255 - c[0]) * d - fb[i]) * a; fb[i + 1] += (c[1] + (246 - c[1]) * d - fb[i + 1]) * a; fb[i + 2] += (c[2] + (255 - c[2]) * d - fb[i + 2]) * a; }
}
function tones(n, a, b) { var o = []; for (var i = 0; i < n; i++) o.push(mix(CUR[6], CUR[7], a + (b - a) * i / (n - 1))); return o; }
function flash(k, s) { var f = s.sfr; return { a: f.on ? f.flash : 0, n: f.nb | 0, x: f.fx || 64, y: f.fy || 10 }; }
function overcast_(k, s, F) {
  var w = s.wt, x, y, i, v, a, f, cov, d = s.dd, c0 = CUR[6], c1 = CUR[7], q, o1, g;
  if (P.oc > 0.02) { q = 5 * w.rain + 19 * w.sleet + 34 * w.snow + 47 * w.downpour + 12 * w.hail; o1 = -d * 0.5; for (y = 0, i = 0; y < 24; y++) for (x = 0; x < W; x++, i += 3) { if (!(x & 1)) { v = sm_(G.st, x + o1, y * 0.8 + 8 + q); g = v > 0.5 - P.oc * 0.1 || P.oc > 0.5 ? sm_(G.st, x + o1 + 30, y * 0.8 + 10 + q) : 0.5; } a = clamp((v - 0.78 + P.oc * 0.55) * 4, 0, 1) * (1 - y / 32); if (a > 0) { f = clamp((g - 0.3) * 2.6 + y * 0.012, 0, 1); f = Math.floor(f * 5) / 5; cov = a * 0.88; fb[i] += (c0[0] + (c1[0] - c0[0]) * f - fb[i]) * cov; fb[i + 1] += (c0[1] + (c1[1] - c0[1]) * f - fb[i + 1]) * cov; fb[i + 2] += (c0[2] + (c1[2] - c0[2]) * f - fb[i + 2]) * cov; } } }
}
function streamers(k, s, F) {
  var w = s.wt, x, y, i, v, a, f, cov, d = s.dd, c0 = CUR[6], c1 = CUR[7], q, o1, g;
  /* wind: long torn sheets, high up */
  if (w.windy > 0.01) for (y = 0, i = 0; y < 13; y++) for (x = 0; x < W; x++, i += 3) { v = sm_(G.nb, x * 0.9 - d * 0.55 - y * 2.2, y * 3 + 40) - 0.53 - (1 - w.windy) * 0.3 - Math.abs(y - 5) * 0.012 - HWT[2] * 0.3 * Math.exp(-((x - MOONX) * (x - MOONX) + (y - 8) * (y - 8) * 2) / 50); if (v > 0) bl3(i, v > 0.07 ? c1 : mix(c0, c1, 0.6), Math.min(0.85, v * 14)); }
}
function stormMass(k, s, F) {
  var w = s.wt, x, y, i, v, a, f, cov, d = s.dd, c0 = CUR[6], c1 = CUR[7], q, o1, g;
  /* storm: one heavy mass leaning in from the right, a low ragged slit of light left under it */
  if (P.ms > 0.02) q = tones(6, 0, 1); if (P.ms > 0.02) for (x = 0; x < W; x++) { f = 13.5 + 2.6 * smooth01(x, 22, 6) + 13 * smooth01(x, 62, 96) + (sm_(G.nb, x * 2.3 - d * 0.6, 20) - 0.5) * 9 + (sm_(G.nb, x * 6 - d * 0.8, 40) - 0.5) * 3.4 - (1 - P.ms) * 30; for (y = 0; y < Math.min(26, f); y++) { v = clamp((f - y) / 1.8, 0, 1); a = clamp(0.62 + (sm_(G.nb, x * 1.5 + y * 1.7 - d * 0.7, y * 3.1 + 5 - x * 0.6) - 0.5) * 2.8 - (f - y) * 0.012 + (f - y < 2 ? 0.2 : 0), 0, 1); bl3((y * W + x) * 3, q[Math.floor(a * 5)], v * 0.97); } }
}
function lowCloud(k, s, F) {
  var w = s.wt, x, y, i, v, a, f, cov, d = s.dd, c0 = CUR[6], c1 = CUR[7], q, o1, g;
  /* downpour: torn cloud hangs so low that the range is gone */
  if (P.lc > 0.02) { q = tones(4, 0.15, 1.05); for (y = 0; y < 25; y++) for (x = 0; x < W; x++) { f = 21 - 4 * smooth01(x, 66, 84) + 3 * smooth01(x, 98, 120) - (1 - P.lc) * 32; if (f - y + 8 <= 0) continue; g = sm_(G.nb, x * 1.5 - y * 1.2 - d * 1.2, y * 2.4 + x * 0.5 + 11) - 0.5; v = f - y + g * 13; if (v <= 0) continue; bl3((y * W + x) * 3, q[clamp(Math.floor((0.42 + g * 2.1 + (v < 3 ? 0.25 : 0)) * 4), 0, 3)], Math.min(0.94, v * 0.3)); } }
}
/* each kind of sky is a small function of its own: one big one keeps being recompiled */
function clouds(k, s, F) {
  var w = s.wt, d = s.dd, q;
  if (w.partly > 0.01) { q = tones(5, 0.1, 1); show(CU1, m1(20 + d * 0.8, 200) - 40, 4, q, smooth01(w.partly, 0, 1)); show(CU2, m1(116 + d * 0.8, 200) - 40, 10, q, smooth01(w.partly, 0, 1)); }
  if (P.oc > 0.02) overcast_(k, s); if (w.windy > 0.01) streamers(k, s); if (P.ms > 0.02) stormMass(k, s); if (P.lc > 0.02) lowCloud(k, s); if (s.sfr.on) STORMF.draw(s.sfr, fb, W, H, s.hw, [CUR[0], CUR[1], CUR[2]], null, null);
}
function bow_(cx, cy, R, w, a) { var x, y, d, cl = [[255, 96, 96], [255, 176, 80], [255, 238, 112], [112, 224, 128], [96, 184, 255], [160, 128, 240]]; if (a < 0.01) return; for (y = 2; y < 40; y++) for (x = 40; x < W; x++) { d = R - Math.sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)); if (d < 0 || d >= w || G.m[y * W + x] > 5) continue; bl3((y * W + x) * 3, cl[Math.floor(d / w * 6)], a * (G.m[y * W + x] ? 1 - smooth01(y, 26, 38) : 1)); } }

/* ---- the land ---- */
var PA = [0, 1, 2].map(function () { return new Float32Array(NM * 15); }), PB = [0, 1, 2].map(function () { return new Float32Array(NM * 15); }), NN = new Uint8Array(NP), WL = new Uint8Array(32);
(function () { for (var i = 0; i < 32; i++) { var v = 0.5 + 0.34 * Math.sin(i / 32 * TAU) + 0.2 * Math.sin(i / 32 * TAU * 2 + 1); WL[i] = v > 0.9 ? 4 : v > 0.68 ? 3 : v > 0.42 ? 2 : v > 0.16 ? 1 : 0; } })();
var RG = [1, 0.8, 0.66], NG = [0.7, 0.62, 0.72], NA = [8, 6, 44];
function pals() {
  var m, j, h, t, n, c, l, q, u, a; function to(b, u) { for (var z = 0; z < 3; z++) c[z] += (b[z] - c[z]) * u; }
  for (m = 1; m < NM; m++) for (j = 0; j < 5; j++) { a = MT[m]; c = a.d[j].slice(); if (a.l) to(a.l[j], P.lu); if (a.y) to(a.y[j], P.dr); if (a.m) { to(a.m[j], P.sp); to([232, 236, 224], 1.6 * P.sp * (1 - P.sp)); } l = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15; n = (m * 5 + j) * 3;
    var ring = m > 13 || m === 9 || m === 7 || m === 8; if (m > 13) { t = 0.3 * P.oc + 0.45 * P.fg + 0.3 * P.ms + 0.35 * P.lc + 0.14 * P.cold; to([l * 0.92, l * 0.98, l * 1.08], Math.min(0.42, t * 0.55)); }
    for (h = 0; h < 3; h++) if (SK[h]) { q = h ? 0.7 : 0.97; for (t = 0; t < 3; t++) { u = c[t] * q + l * (1 - q); PA[h][n + t] = u * SK[h][3][t] / 255; PB[h][n + t] = u * SK[h][4][t] / 255; if (m === 10 && h) PA[h][n + t] += (PB[h][n + t] * 0.92 - PA[h][n + t]) * 0.45; if (ring && !h) { u = 0.3 * P.oc + 0.5 * P.lc + 0.55 * P.ms; PA[0][n + t] += (c[t] * 0.72 - PA[0][n + t]) * u; PB[0][n + t] += (c[t] * 0.9 - PB[0][n + t]) * u; } if (ring && h) { u = h === 2 ? c[t] * NG[t] + NA[t] : c[t] * RG[h]; PA[h][n + t] += (u * 0.72 - PA[h][n + t]) * 0.72; PB[h][n + t] += (u * 1.1 - PB[h][n + t]) * 0.6; } } } }
}
function shadeAt(x, y, off) { return clamp((sm_(G.nb, x * 0.45 - y * 0.35 - off, y * 0.4 + 9) - 0.46) * 9, 0, 1); }
/* the spring: its rings breathe, swell after every eruption, and are stirred by rain and wind */
function spring_(s, t, bl) {
  var M = G.m, E = G.e, PL = G.pool, PH = G.ph, N = G.nb, ST = G.st, x, y, i = 28 * W, m, w, rp = Math.floor(s.vr * 0.9), ph = Math.floor(s.wp), blow = bl > 0.1, bt = 0.66 - bl * 0.1, a = Math.floor(s.wq), b = Math.floor(s.wq * 0.6), am = 5 + 40 * P.mx, off = 1.3 * Math.sin(t * 0.62) - 2.4 * s.sw - am * 0.5, q;
  for (y = 28; y < 57; y++) for (x = 0; x < W; x++, i++) { if (!PL[i]) continue;
    w = N[((y * 3 - b & 63) << 8) + ((x * 2 - a) & 255)] * am; q = (E[i] + off + w) * 2 | 0; m = RLUT[q < 0 ? 0 : q]; if (q < 26 && E[i] < 9) m = 14;
    NN[i] = m * 5 + (blow && ST[((y * 2 & 63) << 8) + ((x * 3 - ph * 2) & 255)] > bt ? 4 : WL[(PH[i] - rp) & 31]); }
}
/* which paint every point wears just now */
function wear(s, ph, bl) {
  var M = G.m, SH = G.sh, FL = G.fl, PD = G.pd, SN = G.sn, SL = G.sl, HA = G.ha, PH = G.ph, BR = G.br, IC = G.ic, fl = P.fl, pd = P.pd, sn = P.sn * 1.02, sl = P.sl * 0.72, ha = P.ha * 0.92, icy = P.sl > 0.3, ice = Math.max(P.sl, P.sn) > 0.55, br = s.br, x, y, i = 8 * W, m, n;
  for (y = 8; y < H; y++) for (x = 0; x < W; x++, i++) { m = M[i]; if (m === 0) { NN[i] = 0; continue; } if (m > 13) continue;
    if (BR[i] < br) n = 45 + Math.min(4, WL[(PH[i] - ph * 2) & 31] + 1);
    else if (FL[i] < fl) n = 45 + (FL[i] > fl - 0.03 ? 1 : 1 + (WL[(PH[i] - ph) & 31] * 3 >> 2));
    else if (ice && IC[i]) n = 63 + (y & 1);
    else if (PD[i] < pd) n = 60 + (icy && PD[i] > pd - 0.14 ? 4 : (x + (ph >> 3) & 8 ? 1 : 2));
    else if (SN[i] < sn) n = 50 + (SH[i] > 2 ? 4 : 2 + (SH[i] + 1 >> 1));
    else if (SL[i] < sl) n = 55 + (SH[i] > 3 ? 4 : 1 + SH[i]);
    else if (HA[i] < ha) n = 53 + (SH[i] > 2 ? 1 : 0);
    else if (m === 7) n = 35 + Math.min(4, SH[i] + (WL[(PH[i] - (ph >> 1)) & 31] > 2 ? 1 : 0));
    else n = m * 5 + SH[i];
    NN[i] = n; }
}
/* one hour's light over the whole land, added with weight q */
function relight(A, B, L_, q, dim, CS, first) {
  var i, n, j = 10 * W * 3, L, K; for (i = 10 * W; i < NP; i++, j += 3) { n = NN[i]; if (n === 0) continue; n *= 3; L = L_[i] * dim; if (CS) L *= CS[i]; K = (1 - L) * q; L *= q; if (first) { fb[j] = A[n] * K + B[n] * L; fb[j + 1] = A[n + 1] * K + B[n + 1] * L; fb[j + 2] = A[n + 2] * K + B[n + 2] * L; } else { fb[j] += A[n] * K + B[n] * L; fb[j + 1] += A[n + 1] * K + B[n + 1] * L; fb[j + 2] += A[n + 2] * K + B[n + 2] * L; } }
}
var CSH = new Float32Array(NP);
function cloudShade(s) { var x, y, i = 10 * W, q = 0, L, g, off = s.dd * 0.5, sh = P.sh; for (y = 10; y < H; y++) for (x = 0; x < W; x++, i++) { if (!(x & 1)) q = shadeAt(x, y, off); L = (x - s.sunx - (y - 42) * 0.3) / 24; g = (y - 42) / 11; g = L * L + g * g; CSH[i] = 1 - sh * Math.min(0.95, q) * (g > 1.2 ? 1 : smooth01(g, 0.7, 1.2)) * 0.85; } }
function grass_(k, a) { var x, y, i, n, q; for (y = 25; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; n = NN[i]; if (n < 25 || n > 29) continue; q = gust(k, x * 1.6 + y); NN[i] = 25 + clamp(n - 25 + Math.floor(q * a * 2.4 - 0.2), 0, 4); } }
function land(k, s) {
  var h, one = true, a = P.bl * (1 - P.sn), cs = P.sh > 0.01 ? CSH : null; pals(); wear(s, Math.floor(s.wp), P.bl); spring_(s, k.t, P.bl); if (a > 0.1) grass_(k, a); if (cs) cloudShade(s);
  for (h = 0; h < 3; h++) if (s.hw[h] > 0.001) { relight(PA[h], PB[h], G.L[h], s.hw[h], h ? 1 : 1 - P.ld, cs, one); one = false; }
}
/* low sun or moon on the spring: short level glints with dark water between them, few and small far off, wider towards us; each takes on the ring below and none lies on the outer mats */
function glitter(k, s) {
  var h, y, x, n, c, a, X, u, hw, w, x0, v, q, b, N = G.nb;
  for (h = 1; h < 3; h++) { a = s.hw[h] * smooth01(P.su, 0.4, 0.8); if (a < 0.02) continue; c = mix(SK[h][4], '#ffffff', 0.3); X = h === 1 ? SUNX - 1 : MOONX - 2;
    for (y = 33; y < 51; y += 2) { u = (y - 33) / 17; hw = 1.5 + 9 * u;
      for (n = 0; n < 2; n++) { /* every second row stays dark water, so glints never join into a shape */
        v = sm_(N, y * 23 + n * 97 + 11, k.t * 1.5 + y * 7); b = clamp((v - 0.38) * 5, 0, 1); if (b <= 0) continue;
        w = (0.8 + 3.4 * u) * (0.5 + v); x0 = X + (n ? 0.45 : -0.45) * hw * (y % 4 === 1 ? 1 : -1) + (sm_(N, y * 31 + n * 61 + 40, k.t * 0.8 + 9) - 0.5) * hw * 1.1;
        for (x = Math.round(x0 - w); x <= x0 + w; x++) { if (x < 0 || x >= W) continue; q = y * W + x; if (!G.pool[q] || NN[q] >= 90) continue; bl3(q * 3, c, a * b * (Math.abs(x - x0) < w * 0.5 ? 0.78 : 0.42)); } } } }
}
function fogc(x, y, z, t) { return clamp(P.fg * (z * 1.42 - 0.07 + 0.62 * (sm_(G.nb, x - t * 1.3, y * 0.6 + 20) - 0.5) + 0.3 * (sm_(G.st, x - t * 2, y) - 0.5)) + P.hz * z * 0.75, 0, 0.93); }
function haze(c) { var i, j, a, h = P.hz * 0.75; for (i = 0, j = 0; i < NP; i++, j += 3) { a = Math.floor(h * G.z[i] * 16) / 16; if (a > 0.02) { fb[j] += (c[0] - fb[j]) * a; fb[j + 1] += (c[1] - fb[j + 1]) * a; fb[j + 2] += (c[2] - fb[j + 2]) * a; } } }
function fogs(c, t) { var i = 0, j = 0, x, y, a, nz = 1e-9, zz = P.fg * 1.42 + P.hz * 0.75, f = P.fg, z = G.z, nb = G.nb, st = G.st; for (y = 0; y < H; y++) for (x = 0; x < W; x++, i++, j += 3) { if (!z[i]) continue; if (!(x & 1)) nz = f * (-0.07 + 0.62 * (sm_(nb, x - t * 1.3, y * 0.6 + 20) - 0.5) + 0.3 * (sm_(st, x - t * 2, y) - 0.5)); a = Math.floor(Math.min(0.93, z[i] * zz + nz) * 16) / 16; if (a > 0.02) { fb[j] += (c[0] - fb[j]) * a; fb[j + 1] += (c[1] - fb[j + 1]) * a; fb[j + 2] += (c[2] - fb[j + 2]) * a; } } }
function mist(k) { if (P.fg > 0.01) fogs(CUR[5], k.t); else if (P.hz > 0.01) haze(CUR[5]); }

/* ---- pines: slender, every whorl of its own length, a few gaps ---- */
var PINES = [[104, 33, 15, 3.4, 5], [110.5, 34, 20, 4.4, 7], [117, 34, 17, 4, 9], [125, 36, 24, 5, 11]].map(function (q) { var r = [], j, u, a, b; for (j = 0; j < q[2]; j++) { u = j / q[2]; a = (1 - u) * q[3] * (0.45 + 0.75 * hsh(q[4] * 13 + (j >> 1) * 3.3)); b = (1 - u) * q[3] * (0.45 + 0.75 * hsh(q[4] * 29 + (j + 1 >> 1) * 5.1)); if (j < 3) a = b = 0; else if (hsh(q[4] * 7 + j) > 0.84) { a *= 0.3; b *= 0.5; } r.push([Math.round(a), Math.round(b)]); } return { x: q[0], y: q[1], h: q[2], n: q[4], r: r, z: 0.5 }; });
/* bleached dead trees: limbs as bent rods [x, y, thickness], first one the trunk. Hot water killed them; their feet are white with sinter */
var DEAD = [
  { z: 0.42, y: 32, l: [[[7, 32, 2.4], [7.4, 24, 2], [6.6, 17, 1.2], [7, 14, 1]], [[7.2, 25, 1], [10, 22, 1], [10.6, 19, 1]], [[7, 22, 1], [4, 20, 1], [3.4, 17.4, 1]], [[6.8, 19, 1], [8.6, 17, 1]]] },
  { z: 0.44, y: 31, l: [[[15, 31, 2], [14.6, 25, 1.4], [15.2, 19.6, 1]], [[14.8, 26, 1], [17.4, 24, 1], [18, 22, 1]], [[14.8, 24, 1], [12.6, 22.4, 1]]] },
  { z: 0.04, y: 60, l: [[[121.4, 61, 4.4], [121, 52, 3.4], [122.4, 43, 3], [121.6, 34, 2.4], [122.4, 26, 1.6], [122, 21, 1]], [[122, 37, 1.8], [117.6, 32.6, 1.4], [115, 27.6, 1], [115.4, 24, 1]], [[122, 42, 1.8], [126, 38, 1.4], [127.4, 33, 1]], [[121.6, 31, 1.4], [125, 28, 1], [125.6, 24, 1]], [[121.4, 50, 1.6], [117, 47.4, 1.2], [114.6, 47.6, 1]], [[117.6, 32.6, 1], [113.6, 32, 1]]] },
  { z: 0.03, y: 62, l: [[[127, 61.6, 2.6], [112, 60.6, 2.4], [101, 59, 1.6], [95, 58.4, 1]], [[107, 59.6, 1], [104.6, 56.6, 1], [102.6, 56, 1]]] }
].map(function (T) {
  var M = {}, o = []; T.l.forEach(function (L, li) { for (var i = 1; i < L.length; i++) { var a = L[i - 1], b = L[i], n = Math.ceil(Math.max(Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1])) * 2), j, k, u, x, y, w, flat; flat = Math.abs(b[0] - a[0]) > Math.abs(b[1] - a[1]) * 1.6; for (j = 0; j <= n; j++) { u = j / n; x = a[0] + (b[0] - a[0]) * u; y = a[1] + (b[1] - a[1]) * u; w = Math.max(1, Math.round(a[2] + (b[2] - a[2]) * u)); for (k = 0; k < w; k++) { var X = Math.round(flat ? x : x - w / 2 + k), Y = Math.round(flat ? y - w / 2 + k : y), t = w === 1 ? 2 : k / (w - 1) < 0.4 ? 3 : k / (w - 1) < 0.75 ? 1 : 0; if (w > 2 && !flat && hsh(Y * 1.7 + li) > 0.8 && k === 1) t = 0; if (X >= 0 && X < W && Y >= 0 && Y < H) { if (M[Y * W + X] === undefined || li === 0) M[Y * W + X] = t; } } } } });
  Object.keys(M).forEach(function (i) { i = +i; o.push([i % W, (i / W) | 0, M[i], M[i - W] === undefined ? 1 : 0]); }); return { y: T.y, z: T.z, p: o };
});
var WOOD = ['#8c80a4', '#b4a8bc', '#dcd2d4', '#fff6e8'];
function snag(k, n) {
  var T = DEAD[n], f = P.fg * (T.z * 1.35 - 0.03) + P.hz * 0.4 * T.z, L = [[0.7, 0.1, 0.15], [0.85, 0.2, 0.35], [0.95, 0.55, 0.6], [1, 1, 0.95]], c, i, q, w = clamp(Math.max(P.sn, P.sl * 0.5, P.ha * 0.4), 0, 1), wc, wd, fr = P.sn > 0.4;
  c = WOOD.map(function (h, i) { return mix(lit(C(h), L[i], 1.25), CUR[5], Math.max(0, f)); }); wc = mix(lit(MT[10].d[4], [1, 0.8, 0.9]), CUR[5], Math.max(0, f)); wd = mix(lit(MT[10].d[2], [0.9, 0.4, 0.6]), CUR[5], Math.max(0, f));
  if (P.ed > 0.01) c[3] = mix(c[3], '#fff4ff', P.ed * 0.8);
  for (i = 0; i < T.p.length; i++) { q = T.p[i]; if (w > 0.04 && hsh(q[0] * 3.1 + q[1] * 1.7) < w * (q[3] ? 1.5 : q[2] === 3 ? 1.3 : 0.22) - 0.12) { px(q[0], q[1], q[2] > 1 || q[3] ? wc : wd); if (q[3] && w > 0.55 && hsh(q[0] * 5.3) < w) px(q[0], q[1] - 1, wc); } else px(q[0], q[1], c[q[2]]); }
}
/* rime needles hang from the big snag in the cold, and drip when it thaws */
function rime(k) {
  var T = DEAD[2], i, q, h, n, a = Math.max(P.sl, P.sn * 0.8), c, y; if (a < 0.3) return; c = lit(MT[12].d[4], [0.95, 0.8, 0.9]);
  for (i = 0; i < T.p.length; i++) { q = T.p[i]; if (q[2] !== 2 || q[1] > 50 || q[1] < 33) continue; h = hsh(q[0] * 7.7 + 2); if (h < 0.6 || G.un && G.un[q[1] * W + q[0]]) continue; n = Math.floor((h - 0.5) * 7 * a); for (y = 1; y <= n; y++) px(q[0], q[1] + y, c, 0.9); if (P.sl > 0.3) { h = m1(k.t * 0.55 + h * 9, 1); if (h > 0.4) px(q[0], q[1] + n + 1 + Math.pow((h - 0.4) / 0.6, 2) * (58 - q[1] - n), c, 0.9); } }
}
function pines(k) {
  var c = [], f, i, j, b, u, dx, e, L, x, cc, base = [0, 1, 2, 3].map(function (i) { return mix(['#2c7c6c', '#3c9074', '#54a47c', '#74b88c'][i], ['#508478', '#649480', '#7ca48c', '#98b498'][i], P.dr * 0.6); });
  PINES.forEach(function (T, n) {
    f = P.fg * (T.z * 1.35 - 0.05) + P.hz * 0.4; c = [mix(lit(base[0], [0.7, 0.05, 0.12]), CUR[5], f), mix(lit(base[1], [0.85, 0.1, 0.2]), CUR[5], f), mix(lit(base[2], [0.9, 0.2, 0.45]), CUR[5], f), mix(lit(base[3], [1, T.x < SUNX ? 0.7 : 0.85, 0.85]), CUR[5], f), mix(lit(MT[10].d[4], [0.9, 0.5, 0.75]), CUR[5], f), mix(lit(C('#8c6c80'), [0.7, 0.2, 0.3]), CUR[5], f)];
    b = P.bl * (0.25 + 0.75 * gust(k, T.x)) * 5 + Math.sin(k.t * (1 + P.bl * 1.4) + T.n) * (0.22 + P.bl * 0.6); var snowy = Math.max(P.sn, P.sl * 0.45, P.ha * 0.3);
    for (j = 0; j < T.h; j++) { u = j / T.h; dx = Math.round(b * Math.pow(u, 1.7)); e = T.r[j]; if (j < 4) { px(T.x + dx, T.y - j, c[5]); continue; } for (i = -e[0]; i <= e[1]; i++) { x = T.x + i + dx; L = i === (T.x < SUNX ? e[1] : -e[0]) && e[0] ? 3 : i < 0 ? 2 : i > e[1] * 0.4 ? 0 : 1; if ((j & 1) === 0 && L > 0) L--; if (snowy > 0.05 && snowy > 0.15 + 0.7 * hsh(T.n * 31 + j * 2.7) && ((j & 1) === 0 && i < e[1] || i === -e[0] || j > T.h - 3)) L = 4; px(x, T.y - j, c[L]); } }
  });
}

/* ---- two bison far off, drawn once; head up or down, nothing more ---- */
var BIS = [
  { x: 21, y: 25, pal: { b: '#8c6458', B: '#ac8068', d: '#58404c', h: '#dcd0c8', l: '#4c3844' }, up: ['.....BB..', '.bbBBddd.', 'bbbbbdddd', 'bbbbbdddh', '.l.l.ldd.', '.l.l.l...'], dn: ['.....BB..', '.bbBBdd..', 'bbbbbddd.', 'bbbbbddd.', '.l.l.lddd', '.l.l.l.dd'] },
  { x: 32, y: 24, pal: { b: '#7c5c60', B: '#9c7870', d: '#503c50', h: '#ccc0c4', l: '#483848' }, up: ['..BB....', '.dddBBb.', 'ddddbbbb', 'hdddbbbb', '.d.ll.ll', '...l...l'], dn: ['...BB...', '..ddBBb.', '.dddbbbb', 'ddddbbbb', 'hd.ll.ll', 'd..l...l'] }];
function bisons(k) {
  var n, D, R, i, j, c, ch, f = P.fg * 0.82 + P.hz * 0.4, t = k.t, u, sn = Math.max(P.sn, P.sl * 0.4), wc, q;
  for (n = 0; n < 2; n++) { D = BIS[n]; R = m1(t + n * 7, 17 + n * 4) < 10 && P.sn < 0.8 && P.bl < 0.8 && P.rn < 0.8 ? D.dn : D.up; q = {}; for (ch in D.pal) q[ch] = mix(lit(C(D.pal[ch]), ch === 'B' ? [1, 0.9, 0.9] : [0.95, 0.3, 0.5], 1.35), CUR[5], f); wc = mix(lit(MT[10].d[4], [0.95, 0.7, 0.8]), CUR[5], f);
    for (j = 0; j < R.length; j++) for (i = 0; i < R[j].length; i++) { ch = R[j].charAt(i); if (ch !== '.') px(D.x + i, D.y + j, ch === 'B' && sn > 0.3 || j < 2 && sn > 0.7 && hsh(i * 3 + n) > 0.4 ? wc : q[ch]); }
    /* warm backs steam in the cold and the wet */
    c = white([0.95, 0.9, 0.8]); u = Math.max(P.sn, P.sl * 0.8, P.rn * 0.6, P.dk * 0.5); if (u > 0.1) for (i = 0; i < 3; i++) { ch = m1(t * 0.32 + i / 3 + n * 0.2, 1); j = Math.sin(ch * 5 + i * 2 + n) * 1.2 + P.bl * ch * 9; px(D.x + 2 + i * 2 + j, D.y - 1 - ch * 7, c, u * 0.75 * (1 - ch)); px(D.x + 3 + i * 2 + j, D.y - 1 - ch * 7, c, u * 0.6 * (1 - ch)); } }
}
/* ---- the mud pot: slow bubbles swell, burst and throw a clot ---- */
var BUB = [[108, 40, 3.7, 0], [112, 41, 4.9, 0.4], [116, 39, 4.3, 0.75]];
function mudpot(k) {
  var i, q, u, c = [mix(lit(C('#75709a'), [0.8, 0.2, 0.3]), CUR[5], P.fg * 0.5), mix(lit(C('#aaa0ba'), [0.9, 0.4, 0.5]), CUR[5], P.fg * 0.5), mix(lit(C('#e4dce4'), [1, 0.9, 0.9]), CUR[5], P.fg * 0.5)], x, y, w, v;
  for (i = 0; i < 3; i++) { q = BUB[i]; u = m1(k.t / q[2] + q[3], 1); x = q[0]; y = q[1];
    if (u < 0.45) { w = Math.floor(u / 0.45 * 2.99); for (v = -w; v <= w; v++) px(x + v, y, c[1]); if (w) for (v = 1 - w; v < w; v++) px(x + v, y - 1, c[2]); if (w === 2) px(x + 1, y, c[0]); }
    else if (u < 0.75) { v = (u - 0.45) / 0.3; w = 2 + v * 3; px(x - w, y, c[2], 1 - v); px(x + w, y, c[2], 1 - v); for (w = -1; w < 2; w++) px(x + w, y, c[0], 1 - v); if (v < 0.9) { px(x - 1 - v * 3, y - 1 - Math.sin(v * PI) * 5, c[1]); px(x + 1 + v * 2, y - 1 - Math.sin(v * PI) * 7, c[2]); px(x + v, y - 1 - Math.sin(v * PI) * 4, c[1]); } } }
}
/* ---- the terrace lip that gives way ---- */
var BRT = 44;
function lipfall(k, s, T) {
  var p = s.bt, c, y0, i, u, x, y, d, v; if (p < 24 || p > 40) return;
  c = [lit(MT[4].d[4], [1, 0.8, 0.9]), lit(MT[4].d[1], [0.9, 0.3, 0.4]), white([1, 1, 0.95])]; y0 = Math.round(s.by);
  if (p < 26) { for (i = 0; i < Math.floor((p - 24) * 4); i++) { x = BRX - 5 + (i * 3 % 11); px(x, y0, c[1]); if (i & 1) px(x, y0 + 1, c[1]); } return; }
  d = p - 26; for (i = 0; i < 4; i++) { u = d - i * 0.12; if (u < 0 || u > 1.3) continue; x = BRX - 5 + i * 3 + (i - 1.5) * u * 2; y = y0 + 22 * u * u; if (y > 63) continue; px(x, y, c[0]); px(x + 1, y, c[0]); px(x, y + 1, c[1]); px(x + 1, y + 1, c[1]); }
  /* torn white water at the foot of the breach */
  v = Math.min(1, d) * (1 - smooth01(p, 31, 36)); for (i = -7; i < 8; i++) { u = sm_(G.nb, i * 23 + 60, k.t * 9) - 0.36 - Math.abs(i) * 0.018; for (y = 0; y < u * 11 * v; y++) px(BRX + 1 + i, y0 + 5 - y, c[2], 0.8); u = sm_(G.nb, i * 19 + 130, k.t * 7) - 0.4 - Math.abs(i) * 0.012; for (y = 0; y < u * 11 * v; y++) px(BRX + 3 + i * 1.3, y0 + 10 - y, c[2], 0.75); }
  if (v > 0.02) steam_(k, s, BRX - 12, Math.ceil(BRX + 16 + P.bl * 12), y0 - 16, y0 + 5, function (x, y) { var q = y0 + 5 - y, u = (x - BRX - 1 - q * 0.2 - P.bl * q * 0.9) / (5 + q * 0.35); u = 1 - u * u; return u <= 0 ? 0 : v * (0.82 - 0.4 * q / 20) * (0.5 + 0.5 * u); }, T, 0.8, 1, 30)
}
/* ---- the geyser ---- */
/* axis of the column: how far it leans at height q */
function lean(k, q) { var g = P.bl * (0.5 + 0.5 * gust(k, 60)); return g * (0.052 + 0.04 * P.ms) * q * q + q * 0.04 + Math.sin(k.t * 0.5) * q * q * 0.004; }
/* jets, outer ones first: place across, height, thickness, shade */
var JET = [[-1, 0.52, 0.8, 2], [1, 0.58, 0.8, 1], [-0.62, 0.74, 1, 3], [0.66, 0.8, 1, 1], [0.3, 0.93, 1.1, 2], [-0.24, 1.04, 1.2, 3]];
function geyser(k, s) {
  var A = 28 * s.er, pale = 0.5 * Math.min(1, P.fg + P.sn) * (1 - P.dk), t = k.t, c;
  c = [mix(lit(C('#a4c8f0'), [0.85, 0.1, 0.35]), C('#5c98d4'), pale), mix(white([0.88, 0.4, 0.55]), C('#8cbcec'), 0.4 * (1 - P.dk) + pale * 0.4), mix(white([0.96, 0.75, 0.78], 0.8), C('#c4e0f8'), 0.25 * (1 - P.dk) + pale * 0.6), white([1, 1.05, 1.05], 0.6)];
  if (P.ed > 0.01) c = c.map(function (q) { return mix(q, [255, 240, 255], P.ed * 0.6); });
  if (s.er > 0.3 || s.ey > 24 && s.ey < 30) shed(s, t, c); if (A > 6) spray(A, t, c); column(k, s, A, t, c);
}
/* water shed by the last burst runs down the mound */
function shed(s, t, c) { var i, y, v; for (i = -7; i < 8; i++) for (y = VY + 1; y < 34; y++) { v = sm_(G.nb, i * 17 + 40, y * 6 - t * 13); if (v > 0.5 && G.m[y * W + VX + i] === 4) px(VX + i, y, c[v > 0.6 ? 3 : 1], 0.75 * smooth01(s.ey, 13.5, 16)); } }
function column(k, s, A, t, c) {
  var q, j, J, h, cx, w, hw, x0, x1, x, y, v, T = t * 26, lo = Math.max(A, 1.4 + 0.9 * Math.sin(t * 5)), big = A > 9 ? Math.min(1, (A - 9) / 10) : 0, sl;
  for (j = 0; j < 6; j++) { J = JET[j]; h = lo * J[1] * (0.86 + 0.3 * sm_(G.nb, j * 41 + 5, t * 7)); if (lo < 4 && j < 4) continue;
    for (q = 0; q < h; q++) { y = VY - q; if (y < 0) break; sl = lean(k, q + 1) - lean(k, q); w = 0.8 + big * 5.2 * Math.pow(q / 27, 0.62) + sl * 0.5; cx = VX + lean(k, q) + J[0] * w; hw = Math.pow(1 - q / h, 0.5) * (0.7 + (0.35 + big * 0.65) * J[2] * (0.6 + 1.5 * q / 27)) + sl * 0.45; if (q > h - 1.6) hw = 0.5 + sl * 0.4;
      x0 = Math.round(cx - hw); x1 = Math.round(cx + hw); for (x = x0; x <= x1; x++) { if (x < 0 || x >= W) continue; v = sm_(G.nb, j * 37 + (x - cx) * 3 + 90 - (sl > 0.7 ? T * 1.2 : 0), q * 3 - T * 1.5); if (sl > 0.7 && v < 0.26 + 0.24 * q / h) continue; bl3((y * W + x) * 3, c[clamp(J[3] + (v > 0.6 ? 1 : v < 0.36 ? -1 : 0) - (x === x1 && x1 > x0 + 1 ? 1 : 0), 0, 3)], 0.97); } } }
}
/* what goes up comes down: broken threads round the foot, and downwind where it blows */
function spray(A, t, c) {
  var i, x, y, q, v, m_, hi, R = 9 + P.bl * 24, L = P.bl > 0.3 ? -2 : -8; for (i = L; i < R; i++) { x = VX + i; if (x < 0 || x >= W) continue; m_ = i < 0 ? -i / 8 : i / R; hi = A * (0.8 - 0.6 * m_); for (q = 0; q < hi; q++) { y = VY + 4 + (i > 9 ? 3 : 0) - q; v = sm_(G.nb, i * 19 + 11, q * 1.9 + t * 24 + i * 5); if (v > 0.55 + 0.12 * m_ && y > 0 && G.m[y * W + x] < 6) bl3((y * W + x) * 3, c[v > 0.66 ? 3 : 2], 0.75 * (1 - m_ * 0.5)); } }
}
/* steam: one torn sheet shaped by a drifting field, thick at the foot and shredding as it rises; four clean steps of thickness */
function steam_(k, s, x0, x1, y0, y1, den, tone, amax, sc, sd) {
  var x, y, i, d, v, a, bl = P.bl, ox = s.vd, oy = s.vr * sc, c, N = G.nb;
  if (y0 < 0) y0 = 0; if (x0 < 0) x0 = 0; if (x1 > W) x1 = W;
  for (y = y0; y < y1; y++) for (x = x0; x < x1; x++) { d = den(x, y); if (d <= 0.02) continue; v = sm_(N, x * 2.7 * sc - ox * 2.2 + y * (1 + bl * 2) + sd, y * 2 + oy * 1.8 + x * 0.5); a = v * 1.15 + d - 1; if (a <= 0) continue; i = (y * W + x) * 3; c = tone[v > 0.58 ? 2 : v > 0.45 ? 1 : 0]; a = amax * (a > 0.3 ? 1 : a > 0.19 ? 0.78 : a > 0.09 ? 0.5 : 0.24); if (y < 18 && x < 62) a *= 0.7; fb[i] += (c[0] - fb[i]) * a; fb[i + 1] += (c[1] - fb[i + 1]) * a; fb[i + 2] += (c[2] - fb[i + 2]) * a; }
}
function tones_(lo) { var t = [mix(white([0.72, 0.25, 0.38], 0.8), CUR[5], 0.3), white([0.88, 0.62, 0.66], 0.8), white([1, 1.05, 1], 0.8)]; if (P.dk < 0.98) t[0] = mix(t[0], C('#a8c0e4'), 0.4 * (1 - P.dk)); if (P.ed > 0.01) t = t.map(function (q, i) { return mix(q, [255, 236, 255], P.ed * (0.75 - i * 0.1)); }); return t; }
function gsteam(k, s, T) {
  var er = s.er, A = 26 * er, st = clamp(0.36 + P.sm * 0.3 + s.pu * 0.52, 0, 1.08), bl = P.bl, wd = 1.4 + s.pu * 4.4 + P.sm * 2.4, ly = -1, q = 0, cx = 0, w = 1, dq = 1;
  steam_(k, s, 60, W, 0, VY + 1, function (x, y) { if (y !== ly) { ly = y; q = VY - y; cx = VX + lean(k, Math.min(q, A * 0.9)) + (q > A * 0.9 ? (q - A * 0.9) * (0.3 + bl * 2.6) : 0) + s.pu * 3; w = wd + q * (0.16 + 0.24 * s.pu + 0.07 * P.sm) + bl * q * 0.3; w *= 0.35 + 0.65 * Math.min(1, q / 9); dq = st * Math.min(1, 0.74 + q * 0.05) * (1 - q * 0.006 * (1.6 - s.pu)); } var u = (x - cx) / w; if (u < 0) u *= 1.6; else u *= 1 - 0.4 * s.pu - bl * 0.12; u = 1 - u * u; return u <= 0 ? 0 : dq * (0.6 + 0.4 * u) * Math.min(1, u * 2.4); }, T, 0.86, 1, 0);
}
function psteam(k, s, T) {
  var S = P.sm, bl = Math.min(1.1, P.bl), reach = 8 + 17 * S, cold = P.sn;
  steam_(k, s, 2, Math.round(104 + bl * 14), Math.round(43 - reach), 50, function (x, y) { var X = x - bl * Math.max(0, 42 - y) * 1.5, u = (X - PX) / (40 + 6 * cold), e = 1 - u * u, b, q; if (e <= 0) return 0; b = 47 - 5 * u * u; if (y > b) return 0; q = (b - y) / reach; if (q > 1) return 0; return (0.36 + 0.34 * S) * Math.sqrt(Math.sqrt(e)) * Math.min(1, (b - y) * 0.14 + 0.2) * (1 - q * q * 0.7); }, T, 0.3 + 0.4 * Math.min(1, S), 0.9, 60);
}
/* fumaroles: each breathes in its own time */
var FUM = [[72, 26, 11, 0.55, 0], [103, 38, 13, 0.41, 2.4], [45, 25, 8, 0.7, 4]];
function fumaroles(k, s, T, near_) {
  for (var i = 0; i < 3; i++) if ((i === 1) === near_) (function (F) { var g = 0.5 + 0.5 * Math.sin(k.t * F[3] + F[4]), h = F[2] * (0.7 + 0.4 * g + 0.4 * P.cold), d0 = 0.42 + 0.3 * g + 0.22 * P.sm, bl = Math.min(1.2, P.bl); steam_(k, s, Math.floor(F[0] - 6), Math.ceil(F[0] + 9 + bl * 18), Math.floor(F[1] - h), F[1] + 1, function (x, y) { var q = F[1] - y, u = (x - F[0] - q * 0.16 - bl * q * 1.5) / (1 + q * 0.3 + bl * q * 0.2); u = 1 - u * u; return u <= 0 ? 0 : d0 * (0.6 + 0.4 * u) * Math.max(0, 1.2 - 0.95 * Math.pow(q / h, 1.4)); }, T, 0.85, 1.2, 90 * i); })(FUM[i]);
}
/* clear nights: the sky's stars lie in the still spring */
function starpool(k, s) { var a = clamp(1 - P.oc * 1.3 - P.ms - P.fg - P.lc - P.th * 0.4, 0, 1) * smooth01(s.hw[2], 0.5, 1) * (1 - P.bl * 0.8), i, x, y; if (a < 0.03) return; for (i = 0; i < 26; i++) { x = Math.floor(16 + hsh(i * 4.7) * 78); y = Math.floor(34 + hsh(i * 9.3) * 16); if (!G.pool[y * W + x] || G.e[y * W + x] > 34) continue; x += Math.round(Math.sin(k.t * 0.7 + i * 2) * 0.55); px(x, y, i % 4 ? '#e0f0ff' : '#fff0d0', a * (0.6 + 0.35 * Math.sin(k.t * 0.9 + i * 1.7))); if (i % 5 === 0) px(x + 1, y, '#a8d0ff', a * 0.5); } }
/* ---- falling things ---- */
function falling(k, s) { rain_(k, s); flakes(k, s); hail_(k, s); seeds(k, s); }
function rain_(k, s) {
  var i, q, j, a, dt = k.dt, R = s.rn || (s.rn = []), c, n, sl, Lh, x, y, g, X, Y;
  c = mix(white(0.95), '#dce8ff', 0.35); var rn = clamp((P.rn - 0.1) * 1.12, 0, 1);
  if (!R.length) for (i = 0; i < 130; i++) R.push({ x: hsh(i * 3.3) * 150 - 20, y: hsh(i * 5.1) * 70, g: 30 + hsh(i * 9.7) * 34, on: hsh(i * 1.9) < rn, r: hsh(i * 1.9), d: i % 3 });
  g = s.rg || (s.rg = []); sl = Math.min(0.85, P.bl * 0.62) + 0.04; for (i = 0; i < 130; i++) { q = R[i]; a = (q.d ? 58 : 44) * (0.9 + q.r * 0.2); q.y += a * dt; q.x += a * sl * dt; if (q.y > q.g) { if (q.on && q.x > 0 && q.x < W) g.push([Math.floor(q.x), Math.floor(q.g), 0]); q.y = -4 - Math.random() * 14; q.x = Math.random() * (W + 34 * sl * 2) - 60 * sl; q.g = 29 + Math.random() * 35; q.on = Math.random() < rn; } if (!q.on) continue; Lh = Math.round((q.d ? 4 : 2) + P.lc * 4); for (j = 0; j < Lh; j++) { x = Math.floor(q.x - j * sl); y = Math.floor(q.y - j); if (x >= 0 && x < W && y >= 0 && y < H ) bl3((y * W + x) * 3, c, (q.d ? 0.6 : 0.34) * (1 - j / Lh * 0.6)); } }
  if (g.length > 40) g.splice(0, g.length - 40); for (i = g.length - 1; i >= 0; i--) { q = g[i]; q[2] += dt * 1.5; if (q[2] >= 1) { g.splice(i, 1); continue; } n = q[1] * W + q[0]; if (G.pool[n]) { a = 1 + Math.floor(q[2] * 3); Y = 0.8 * (1 - q[2]); if (q[2] < 0.25) { px(q[0], q[1], c, 0.95); px(q[0], q[1] - 1, c, 0.7); } [-1, 1].forEach(function (d) { X = q[0] + d * a; if (X >= 0 && X < W && G.pool[q[1] * W + X]) px(X, q[1], c, Y); }); if (a > 1) for (j = 1 - a; j < a; j++) if (G.pool[(q[1] - 1) * W + q[0] + j]) px(q[0] + j, q[1] - 1, c, Y * 0.55); } else if (q[2] < 0.45 && q[1] > 40 && (q[0] > 52 || q[0] & 1)) { px(q[0] - 1, q[1] - 1, c, 0.6); px(q[0] + 1, q[1] - 1, c, 0.6); } }
}
function flakes(k, s) {
  var i, q, dt = k.dt, t = k.t, n, x, y, st = clamp((P.st - 0.25) * 1.35, 0, 1), fk = clamp((P.fk - 0.25) * 1.35, 0, 1);
  /* flakes and sleet share a pool; none survives over the spring */
  var F = s.fk || (s.fk = []), wc = mix(white(0.95), '#ffffff', 0.4), sc_ = mix(wc, CUR[5], 0.15); if (!F.length) for (i = 0; i < 90; i++) F.push({ x: hsh(i * 4.1) * W, y: hsh(i * 6.3) * 64, on: hsh(i * 2.3) < fk ? 1 : i < 64 && hsh(i * 2.3) < st ? 2 : 0, v: 6 + hsh(i) * 5, b: i % 3 === 0 });
  for (i = 0; i < 90; i++) { q = F[i]; q.y += dt * (q.on === 2 ? 30 : q.v); q.x += dt * (1 + P.bl * 26) * (q.on === 2 ? 3 : 1); x = Math.floor(clamp(q.x, 0, 127)); y = Math.floor(clamp(q.y, 0, 63)); if (q.y > (q.b ? 63 : 50 + 13 * hsh(i * 8)) || q.y > 0 && G.pool[y * W + x] && q.on === 1 && hsh(i * 3 + Math.floor(q.y)) > 0.8) { q.y = -2 - Math.random() * 8; q.x = Math.random() * 134 - 5; n = Math.random(); q.on = n < fk ? 1 : i < 64 && Math.random() < st ? 2 : 0; } if (!q.on) continue; x = q.x + (q.on === 1 ? Math.sin(t * 0.8 + i) * 2 : 0); y = q.y; if (q.on === 2) { px(x, y, sc_, 0.9); px(x, y - 1, sc_, 0.6); if (q.b) { px(x + 1, y, sc_, 0.8); px(x, y - 2, sc_, 0.35); } } else { px(x, y, wc, 0.95); if (q.b) { px(x + 1, y, wc, 0.8); px(x, y + 1, wc, 0.8); px(x + 1, y + 1, wc, 0.6); } } }
}
function hail_(k, s) {
  var i, q, dt = k.dt, n, x, g = s.rg || (s.rg = []), wc = mix(white(0.95), '#ffffff', 0.4), hl = clamp((P.hl - 0.25) * 1.35, 0, 1);
  /* hail: fast white balls; two bounces on land, a splash in the spring */
  var Q = s.hb || (s.hb = []); if (!Q.length) for (i = 0; i < 42; i++) Q.push({ x: hsh(i * 4.7) * W, y: hsh(i * 5.9) * 60 - 4, g: 0, v: 58, b: 0, on: hsh(i * 3.9) < hl });
  for (i = 0; i < 42; i++) { q = Q[i]; if (!q.g) { q.g = 27 + hsh(i * 8.1 + q.x) * 35; } q.v += 130 * dt * (q.b ? 1 : 0); q.y += q.v * dt; q.x += dt * (q.b ? q.k : 7); if (q.y >= q.g && q.v > 0) { x = clamp(Math.floor(q.x), 0, 127); n = Math.floor(clamp(q.g, 0, 63)) * W + x; if (q.b < 2 && !G.pool[n]) { q.y = q.g; q.b++; q.v = q.b === 1 ? -34 : -18; q.k = (Math.random() - 0.5) * 26; } else { if (q.on && G.pool[n]) g.push([x, Math.floor(q.g), 0]); q.y = -3 - Math.random() * 30; q.x = Math.random() * W; q.g = 0; q.v = 58; q.b = 0; q.on = Math.random() < hl; } } if (!q.on) continue; px(q.x, q.y, '#ffffff', 1); px(q.x + 1, q.y, wc, 1); px(q.x, q.y + 1, wc, 1); px(q.x + 1, q.y + 1, mix(wc, '#90b0d0', 0.4), 1); }
}
function seeds(k, s) {
  var i, q, dt = k.dt, t = k.t, a, c, j;
  /* seed heads and pine needles on the wind */
  var Z = s.lf || (s.lf = []); if (!Z.length) for (i = 0; i < 12; i++) Z.push({ x: hsh(i * 3.1) * 150, y: 22 + hsh(i * 7.9) * 32, on: hsh(i * 5.5) < P.bl }); var lc = [lit(C('#f4d060'), 0.8), lit(C('#e88850'), 0.8), lit(C('#8cc868'), 0.8)];
  if (P.bl < 0.2 && !Z.some(function (q) { return q.on; })) return;
  for (i = 0; i < 12; i++) { q = Z[i]; a = 16 + 34 * gust(k, q.x); q.x += a * dt * (0.8 + 0.4 * hsh(i)); q.y += (Math.sin(t * 1.6 + i * 2) * 7 + 1) * dt; if (q.x > 132) { q.x = -4 - Math.random() * 30; q.y = 20 + Math.random() * 34; q.on = Math.random() < (P.bl - 0.3) * 1.5; } if (!q.on) continue; c = lc[i % 3]; j = Math.floor(t * 4 + i) % 3; px(q.x, q.y, c); px(q.x + 1, q.y + (j === 1 ? 1 : 0), c); if (j === 2) px(q.x, q.y + 1, c); }
}
/* drops on hot ground hiss up as little wisps */
function hiss(k, g) { var i, q, c; if (P.rn < 0.05) return; c = white([1, 0.95, 0.9]); for (i = 0; i < g.length; i++) { q = g[i]; if (G.pool[q[1] * W + q[0]] || q[1] < 26) continue; px(q[0] + Math.sin(q[2] * 5 + q[0]) * 1.2 + P.bl * q[2] * 5, q[1] - 1 - q[2] * 6, c, 0.7 * (1 - q[2])); px(q[0] + 1 + Math.sin(q[2] * 5 + q[0]) * 1.2 + P.bl * q[2] * 5, q[1] - 1 - q[2] * 5, c, 0.5 * (1 - q[2])); } }
W3.add({ id: 'geyserbasin', name: 'Geyser Basin', how: 'A huge rainbow spring breathes and creeps outward ring by ring, its hot water spills down white terraces, and behind it a geyser splutters, false-starts and roars to the top of the frame every half minute; wind bends it, rain hisses, cold turns the basin into steam', ev: [], draw: function (c, o) {
  var k = wk(c, o), s = c.st.gsb || (c.st.gsb = {}), f, i, T; if (!G) build(); k.s = s; state(k, s, o);
  storm_(k, s); f = flash(k, s); P.ed = f.a * 0.9; heaven(k, s); clouds(k, s, f); land(k, s); glitter(k, s); starpool(k, s);
  if (s.bow !== undefined) { s.bow += k.dt; if (s.bow > 80) s.bow = undefined; } s.bi = clamp((s.bi || 0) + (s.bow > 5 && s.hr === 0 ? k.dt / 7 : -k.dt / 11), 0, 1); bow_(80.5, 46, 41.7, 6, smooth01(s.bi, 0, 1) * 0.6 * s.hw[0]);
  mist(k); T = tones_(); bisons(k); snag(k, 0); snag(k, 1); fumaroles(k, s, T, false); gsteam(k, s, T); geyser(k, s); pines(k); mudpot(k); fumaroles(k, s, T, true); psteam(k, s, T); lipfall(k, s, T);
  if (f.a > 0.01) for (i = 14 * W; i < NP; i++) if (NN[i] && G.sh[i] > 3) bl3(i * 3, [240, 226, 255], f.a * 0.42);
  snag(k, 3); snag(k, 2); rime(k); falling(k, s); if (s.rg) hiss(k, s.rg); s.first = false;
} });
