/* bonsai: an old pine grips a rock in a blue glazed tray on a balcony table, with a landscape at its foot: hut, stone steps, waterfall, pond, red bridge, a
   bamboo tipper and two stone lanterns; a tea bowl steams beside it. 1 px is about 1 cm, so raindrops, hail, leaves and the robin are true to size.
   Nobody is here. Behind the table: tiled roofs, a wooded hill with a pagoda, mountains. The sun sets at the left (x 27), the moon stands at the right (x 120). */
var PG = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
function tab(s) { return s.trim().split(/\s*\|\s*/).map(function (r) { return r.split(/\s+/).map(function (h) { return C('#' + h).slice(); }); }); }
var T1 = tab('50bcf0 2c6c7c 14285c|4c98ec 4c5c9c 1c3060|2cb4d0 7c3454 083858|b0b6d2 5c607c 343860|d4e2de a89cac 505c84|80a8c8 38507c 18305c|2c7468 124840 0a3c38|5c84c8 445078 20386c|8c98ac 48505c 303848|bccef0 4c5cb8 2c3c8c|7470cc 44286c 201848|465878 28283c 101c30');
var T2 = tab('a0e2f4 c8a478 2c50a0|98ccf8 c08ca8 3c5ca0|88e2d8 e8603c 1c6c8c|d2d0e0 8c8498 505478|e6ece4 d0b0a0 6c7c9c|acc8dc 6078a4 2c5088|58a890 2c7860 186450|a8ccf4 9c9088 5080bc|acb4bc 70787c 4c586c|dae4f6 8c94dc 5c70c8|c09cdc 944c88 483484|6c8494 504c58 283c4c');
var T3 = tab('fff0cc ffc850 6c94d8|f6f4e4 ffb48c 80a0d4|f6fcc4 ffc048 60b8b8|f6e6da e8b890 80789c|f2eee2 f0cca0 94a4b8|e0e6e0 b4a4b8 6088b4|b8dcc0 8cc09c 50a084|f8fcf0 ffe084 b0d0f4|ccccc6 a8a898 78889c|fcf0ee e4c4dc a4b0ec|ffe0b0 ff9878 a06cb4|d8dc9c f08c78 70907c');
var AMB = tab('bcc8dc 706c90 5068b0|b8c4e0 7470a0 5468b0|b4ccd0 74507c 4078a0|d4d4e4 9894ac 747aa8|e4eae4 c4a8a0 8494b4|b4c6d8 7486b4 4c70ac|84b4a4 488874 38806c|c0d0ec 787c94 5880c0|b0b8c4 80868c 647488|d0d8f0 7480cc 6078cc|a498d0 744c90 5c489c|8494a4 645c70 4c6474');
var SUN = tab('fff0b0 ffc048 a8c8ff|fff0b4 ff9c70 a8c4fc|fcffa8 ff7830 80e0e0|5c5850 987058 7c7078|403c34 806040 404c58|4c5458 605c78 4478a8|305c4c 407858 306858|fffce0 ffe070 b0d8ff|383838 585450 5c7080|686060 a878a0 687cc8|ffc888 ff8868 a070c0|686c40 c87460 48644c');
var LV = { ra: [0, 0, 0, 0, 0, .5, 1, 0, 0, 0, 0, .85], ha: [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], sl: [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], sn: [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0], fo: [0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0], sc: [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0], ss: [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], gr: [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], fl: [0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, .15], wt: [0, 0, 0, 0, .15, .8, 1, .1, .6, 0, 0, 1], ic: [0, 0, 0, 0, 0, 0, 0, 0, 1, .35, 0, 0], wi: [.12, .2, 1, .1, .02, .1, .12, .2, .15, .06, 0, 1], st: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1], c1: [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], c2: [0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], c10: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0], c7: [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], c11: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1], ov: [0, 0, 0, 1, .2, .8, .7, 0, 1, .5, 0, 0] };
var LT = { ra: [3.5, 8, 6], ha: [4, 6, 4], sl: [3.5, 8, 6], sn: [3.5, 8, 6], fo: [1, 11, 11], sc: [6, 13, 13], ss: [6, 11, 11], gr: [5, 11, 12], fl: [6, 12, 12], wt: [5, 9, 12], ic: [5, 9, 9], wi: [1, 7, 6], st: [1, 8, 7], c1: [.5, 10, 9], c2: [.5, 10, 9], c10: [.5, 11, 9], c7: [.5, 9, 8], c11: [.5, 10, 9], ov: [.5, 10, 9] };
var LK = Object.keys(LV);
var ORBV = [[0, 1, 1], [0, 1, 1], [0, 1, 1], [0, 0, 0], [0, .35, .3], [0, 0, 0], [0, 0, 0], [0, 1, 1], [0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0]];
/* light in the windows: day dusk night */
var LMP = [[0, .7, 1], [0, .7, 1], [0, .8, 1], [.1, .9, 1], [.45, .9, 1], [.8, 1, 1], [.8, 1, 1], [.3, .8, 1], [.6, .9, 1], [.35, 1, 1], [.3, .8, 1], [1, 1, 1]];

/* ---- the fixed place as one map: material, light by day/dusk/night, snow threshold ---- */
/* materials: name, colour, distance (0 near .. 1 far); the first nine lie far away */
var MT = [['sky', '#000000', 1], ['mtA', '#8cb0d8', .74], ['mtB', '#74a8b4', .55], ['wood', '#58a088', .36], ['pag', '#c86c60', .34], ['roof', '#6888b8', .16], ['roof2', '#7c98c0', .26], ['wall', '#f4e0c4', .15], ['win', '#5c6888', .12], ['stone', '#f0c4b0', 0], ['face', '#d49c98', 0], ['glz', '#4478e8', 0], ['lip', '#84e4ec', 0], ['foot', '#2c50b0', 0], ['moss', '#7cd068', 0], ['moss2', '#a8dc58', 0], ['bark', '#c47c74', 0], ['bark2', '#8c5070', 0], ['dead', '#fff0dc', 0], ['tile', '#e87858', 0], ['hwal', '#fff0d0', 0], ['beam', '#a05c68', 0], ['hwin', '#7480a0', 0], ['pond', '#58b8e0', 0], ['lacq', '#f05848', 0], ['snow', '#f8faff', 0], ['slush', '#b4bcc4', 0], ['cave', '#5c4c6c', 0], ['fsnow', '#f4f6ff', .3], ['rock', '#bcb4d4', 0], ['path', '#fff0cc', 0], ['run', '#1c348c', 0], ['shine', '#c0dcff', 0], ['lant', '#d4d4e8', 0], ['bowl', '#f08c6c', 0], ['drip', '#fff4e4', 0], ['tea', '#a4c850', 0], ['bam', '#b8d870', 0]];
var M = {}; MT.forEach(function (m, i) { M[m[0]] = i; m[1] = C(m[1]).slice(); });
var NM = MT.length, IDX = new Uint8Array(W * H), L0 = new Uint8Array(W * H), L1 = new Uint8Array(W * H), L2 = new Uint8Array(W * H), SNT = new Uint8Array(W * H).fill(255), SKF = new Float32Array(W * H), FOGF = new Float32Array(W * 2 * H);
function nz(x, y) { var X = Math.floor(x), Y = Math.floor(y), u = x - X, v = y - Y; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); var a = hsh(X + Y * 57), b = hsh(X + 1 + Y * 57), c = hsh(X + Y * 57 + 57), d = hsh(X + 58 + Y * 57); return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v; }
function fbm(x, y) { return nz(x, y) * .55 + nz(x * 2.1 + 5, y * 2.1 + 1) * .3 + nz(x * 4.3 + 9, y * 4.3 + 3) * .15; }
function set(x, y, m, d, u, n, s) { x = Math.round(x); y = Math.round(y); if (x < 0 || y < 0 || x >= W || y >= H) return; var i = y * W + x; IDX[i] = M[m]; L0[i] = clamp(d, 0, 1) * 15; L1[i] = clamp(u, 0, 1) * 15; L2[i] = clamp(n === undefined ? d * .6 : n, 0, 1) * 15; SNT[i] = s === undefined ? 255 : clamp(s, .02, .98) * 254; }
/* trunk: points with width; it winds up out of the rock */
var TRK = [[80, 39, 15], [78, 34, 12], [74.5, 29, 10.5], [76.5, 24, 9.5], [83, 20.5, 8.6], [87, 16.5, 7], [84.5, 11.5, 5.4], [80, 7, 3.4]], TPX = [];
function cat4(a, b, c, d, t) { return .5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t * t * t); }
function inPoly(P, x, y) { var i, n, r = false; for (i = 0; i < P.length; i += 2) { n = (i + 2) % P.length; if ((P[i + 1] > y) !== (P[n + 1] > y) && x < (P[n] - P[i]) * (y - P[i + 1]) / (P[n + 1] - P[i + 1]) + P[i]) r = !r; } return r; }
var ROCK = [54, 52, 55.6, 47, 57.6, 45.4, 58.4, 42.4, 61.4, 41, 62, 37.4, 67, 36, 70, 34.6, 90, 34.6, 92, 37, 93.4, 42.6, 105.6, 42.6, 107, 45, 106, 52];
var STEP = [[88, 43], [85, 45], [81, 47], [77, 49]];
var LAN = [[36, 46, 7], [90, 42, 5]];
var PDS = [[45, 28, 15, 7.6, .9], [109, 28, 13, 7, .7], [61, 16, 12, 6.4, 1], [101, 16, 11, 6.4, 1], [81, 8, 17, 7.4, 1.2]];
var BRN = [[[74, 27], [66, 25.5], [57, 27.5], [51, 28]], [[80, 24], [89, 26], [97, 28.6], [103, 28]], [[80, 21.5], [73, 19], [68, 18], [64, 16.4]], [[87, 17], [93, 17.6], [98, 16]], [[83, 11], [81, 9], [80, 7]]];
(function () {
  var x, y, i, j, v, b;
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) SKF[y * W + x] = fbm(x * .022 + 3 + y * .03, y * .19 + 1) + .25 * (nz(x * .05, y * .5 + 7) - .5);
  for (y = 0; y < H; y++) for (x = 0; x < W * 2; x++) { var q = x / (W * 2); FOGF[y * W * 2 + x] = lerp(fbm(x * .028, y * .12 + 20), fbm((x - W * 2) * .028, y * .12 + 20), smooth01(q, .7, 1)); }
  /* mountains, hills, the wooded hill */
  for (x = 0; x < W; x++) {
    var a = 24 + 9 * Math.exp(-Math.pow((x - 23) / 10, 2)) + 2.2 * Math.sin(x * .16 + 1) * .6 + Math.abs(((x + 9) % 23) - 11) * .32 + (x > 60 ? 1 : 0), b1 = 34.5 + 1.6 * Math.sin(x * .07 + 2) + .8 * Math.sin(x * .19), d = 38 + 1.2 * Math.sin(x * .11) + .8 * ((x * 7) % 5 > 2 ? 1 : 0) - 5.5 * Math.exp(-Math.pow((x - 13) / 11, 2));
    for (y = Math.round(a); y < 58; y++) { v = y - a; set(x, y, 'mtA', x < 23 ? .75 : x - 23 < v * .9 ? .7 : .4, x < 24 && x > 15 || x > 60 ? .25 : .5, x - 23 > v ? .65 : .35, v < 3.5 + 2 * Math.sin(x * .8) ? .15 : .75); }
    for (y = Math.round(b1); y < 58; y++) set(x, y, 'mtB', y - b1 < 1 ? .8 : .45, y - b1 < 1.2 ? .9 : .15, .4, .3 + .1 * (y - b1));
    for (y = Math.round(d); y < 58; y++) set(x, y, 'wood', y - d < 1.2 ? .85 : .4, y - d < 1.2 ? .8 : .1, .35, .35 + (y - d) * .08);
  }
  for (i = 0; i < 3; i++) { y = 32 - i * 4; for (x = -4 + i; x <= 4 - i; x++) { set(13 + x, y, 'pag', .7, x < 0 ? 1 : .3, .5, Math.abs(x) > 2 - i ? .3 : undefined); if (Math.abs(x) < 3 - i * .5) { set(13 + x, y + 1, 'pag', .35, x < 0 ? .7 : .1, .3); set(13 + x, y + 2, 'pag', .3, x < 0 ? .7 : .1, .3); } } } for (y = 20; y < 24; y++) set(13, y, 'pag', .6, 1, .5);
  /* neighbours' roofs */
  function roof(x0, x1, y0, y1, sl, m) { for (y = y0; y < y1; y++) { var e = (y - y0) * sl; for (x = Math.round(x0 - e); x <= x1 + e; x++) { v = (x & 3) === 0 ? .25 : .65; if (y === y0) v = 1; set(x, y, m, v, y === y0 ? 1 : (x & 3) === 0 ? .1 : .42, v * .7, y === y0 ? .06 : .18 + .2 * hsh(x * 3 + y)); } } for (y = y1; y < 58; y++) for (x = Math.round(x0 - (y1 - y0) * sl) + 3; x < x1 + (y1 - y0) * sl - 2; x++) set(x, y, 'wall', y === y1 ? .2 : .7, y === y1 ? .1 : .5, .4); }
  roof(-6, 12, 43, 51, .8, 'roof'); [[2, 53], [10, 53]].forEach(function (p) { for (y = 0; y < 2; y++) for (x = 0; x < 3; x++) set(p[0] + x, p[1] + y, 'win', .5, .5, .5); }); for (y = 40; y < 44; y++) for (x = 7; x < 9; x++) set(x, y, 'wall', .4, x < 8 ? .9 : .2, .4, y === 40 ? .1 : undefined);
  /* table */
  for (y = 57; y < 64; y++) for (x = 0; x < W; x++) { var t9 = y < 62, jn = !t9 && (x + 13) % 41 === 0; set(x, y, t9 ? 'stone' : 'face', t9 ? (y === 57 ? .75 : .92) : y === 62 ? .7 : jn ? .15 : .5, t9 ? .8 : y === 62 ? .9 : .3, t9 ? .75 : .35, t9 ? .1 + .3 * nz(x * .2, y) + .06 * Math.abs(y - 59) : y === 62 ? .3 : undefined); }
  for (y = 57; y < 62; y++) for (x = 0; x < W; x++) { i = y * W + x; if (x > 24 + (y - 57) && x < 109 + (y - 57) * 1.5 || x > 114 + (y - 57) * .5 && x < 125 + (y - 57)) L0[i] = 4; if (x > 24 + (y - 57) * 4) L1[i] = 2; if (x < 104 && x > 4 + (y - 57) * 4 || x > 105 && x < 121) L2[i] = 2; }
  /* tray: flat pale lip, dark glaze run down in uneven tongues, level foot */
  var RUN = [0, 0, 0, 0, 0, 0, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 3, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0];
  for (y = 51; y < 58; y++) { var hw = y < 53 ? 45 : 43.4 - (y - 53) * .5; for (x = Math.ceil(63 - hw); x < 63 + hw; x++) { var u = (x - 63) / hw, m0 = y < 53 ? 'lip' : y === 57 ? 'run' : y - 53 < 1.2 + RUN[(x + (x > 56 ? 11 : 0) + (x > 85 ? 6 : 0)) % 34] ? 'run' : 'glz', d0 = y === 51 ? 1 : y === 52 ? .6 : y === 53 ? .15 : .72 - .15 * (u + 1) - (y - 54) * .05;
    if (y > 54 && y < 57 && (x > 25 && x < 29 || x === 31 || x === 97 || x === 98)) { m0 = 'shine'; d0 = .7; }
    set(x, y, m0, d0, y === 53 ? .2 : u < -.93 ? 1 : u < -.6 ? .75 : y < 53 ? .5 : .22, u > .93 ? 1 : u > .55 ? .7 : y < 53 ? .6 : .28, y === 51 ? .3 : y === 52 ? .85 : undefined); } }
  [[28, 36], [90, 98]].forEach(function (p) { for (y = 58; y < 60; y++) for (x = p[0]; x < p[1]; x++) set(x, y, 'foot', y === 58 ? .5 : .3, x < p[0] + 2 ? .9 : .2, x > p[1] - 3 ? .8 : .25); });
  /* moss banks */
  for (x = 19; x < 108; x++) { var top = 46.6 + .6 * Math.sin(x * .3) + .5 * Math.sin(x * .77) - 1.6 * Math.exp(-Math.pow((x - 25) / 5, 2)) + Math.max(0, 23 - x) * .9 + Math.max(0, x - 104) * 1.2; for (y = Math.round(top); y < 51; y++) { v = y - top; set(x, y, v < 1.4 ? 'moss2' : 'moss', .78 - v * .05, v < 1.4 ? .8 : .42, .5, .08 + .35 * nz(x * .35, y * .5) + v * .02); } }
  /* the rock: broken faces, moss on the ledges */
  var FC = [59, 50, .8, 62, 45, .62, 66, 41, .95, 69, 47, .5, 71, 38, .7, 76, 43, .35, 80, 49, .55, 84, 41, .5, 88, 46, .3, 89, 38, .65, 95, 47, .7, 98, 44, .45, 101, 49, .35, 104, 45, .55, 93, 50, .5, 73, 50, .75];
  for (x = 56; x < 108; x++) { var f = -1; for (y = 33; y < 51; y++) { if (!inPoly(ROCK, x + .5, y + .5)) continue; if (f < 0) f = y; var bd = 99, bs = 0, b2 = 99; for (i = 0; i < FC.length; i += 3) { v = Math.abs(x - FC[i]) + Math.abs(y - FC[i + 1]) * 1.25; if (v < bd) { b2 = bd; bd = v; bs = FC[i + 2]; } else if (v < b2) b2 = v; } if (b2 - bd < 1.1) bs *= .55; var lg = y - f < (hsh(x * 3) > .45 ? 2 : 1), pat = nz(x * .3 + 2, y * .55 + 5) > .66; set(x, y, lg ? 'moss2' : pat ? 'moss' : 'rock', lg ? .85 : bs, lg ? (x < 78 ? 1 : .4) : x < 72 ? bs + .15 : bs * .35, lg ? (x > 82 ? .85 : .35) : x > 86 ? bs + .3 : bs * .5, lg ? .1 + .1 * hsh(x) : .45 + .4 * hsh(x + y * 5)); } }
  /* steps up to the hut */
  STEP.forEach(function (p, i) { for (x = 0; x < 5; x++) { set(p[0] + x, p[1], 'path', .95, .7, .75, .06); set(p[0] + x, p[1] + 1, 'path', x ? .2 : .45, .1, .2); } });
  /* pond */
  for (x = 31; x < 63; x++) for (y = 46; y < 51; y++) if (Math.pow((x + .5 - 46.6) / 14.6, 2) + Math.pow((y - 48.9) / 2.7, 2) < 1) set(x, y, 'pond', y < 48 ? .35 : .75, x < 44 ? .95 : .5, .7, .42 + .3 * nz(x * .4, y));
  /* red bridge: arched deck, low rail with posts */
  for (x = 41; x < 56; x++) { u = (x - 48) / 7.5; y = Math.round(47.6 - 4 * (1 - u * u)); set(x, y, 'lacq', .95, x < 48 ? 1 : .5, x > 48 ? 1 : .5, .1); set(x, y + 1, 'beam', .35, x < 48 ? .6 : .15, .35); if (x % 3 === 0) { set(x, y - 1, 'lacq', .6, .6, .6); } if (x > 41 && x < 55) set(x, y - 2, 'lacq', .8, x < 48 ? .9 : .4, x > 48 ? .9 : .4, .12); }
  [44, 52].forEach(function (x) { for (y = 47; y < 50; y++) set(x, y, 'beam', .5, .6, .4); });
  /* hut */
  for (y = 37; y < 43; y++) for (x = 93; x < 104; x++) set(x, y, x === 93 || x === 98 || x === 103 || y === 37 ? 'beam' : 'hwal', y < 39 ? .3 : .75, x < 95 ? 1 : .5, x > 101 ? .9 : .4);
  for (y = 38; y < 41; y++) for (x = 94; x < 98; x++) set(x, y, 'hwin', .5, .6, .4); for (y = 38; y < 43; y++) for (x = 99; x < 103; x++) set(x, y, 'cave', .5, .3, .4);
  for (y = 32; y < 37; y++) { b = [3, 4, 5.4, 6.8, 8][y - 32]; for (x = Math.round(98.5 - b); x < 98.5 + b; x++) { v = y === 32 ? 1 : (x & 1) ? .85 : .6; set(x, y, 'tile', v, x < 98 ? 1 : .35, x > 98 ? .9 : .4, y < 34 ? .08 : .12 + .3 * hsh(x * 5 + y)); } }
  /* stone lanterns */
  LAN.forEach(function (p) { var h = p[2], X = p[0]; for (y = 0; y < h; y++) set(X, p[1] - y, 'lant', .7, .8, .6); hr(X - 1, p[1], 3, .5); y = p[1] - h + 1; hr(X - 1, y, 3, .9); hr(X - (h > 5 ? 2 : 1), y - 1, h > 5 ? 5 : 3, 1); set(X, y - 2, 'lant', 1, .9, .9, .1); set(X, y, 'hwin', .4, .4, .4); if (h > 5) { set(X, y + 1, 'hwin', .4, .4, .4); set(X - 1, y + 1, 'lant', .8, 1, .5); set(X + 1, y + 1, 'lant', .4, .3, .9); hr(X - 1, y + 2, 3, .6); } });
  function hr(x0, y, n, v) { for (var i = 0; i < n; i++) set(x0 + i, y, 'lant', v - i * .06, i ? .5 : 1, i === n - 1 ? 1 : .5, .1); }
  /* bamboo spout: a pole with a side pipe, and a flat stone below */
  for (y = 37; y < 47; y++) { set(22, y, 'bam', y % 4 === 1 ? .3 : .85, 1, .4); set(23, y, 'bam', y % 4 === 1 ? .2 : .5, .3, .7); } for (x = 24; x < 33; x++) set(x, x < 28 ? 39 : 40, 'bam', .9, .8, .6, .1);
  /* the wet dark cleft of the fall */
  for (y = 38; y < 49; y++) for (x = y < 43 ? 63 : 60; x < (y < 43 ? 68 : 65); x++) if (IDX[y * W + x] !== M.pond) set(x, y, 'cave', .5, .4, .4);
  /* roots grip the rock */
  function root(P, w0, w1) { var n = P.length / 2 - 1, i, s, t, a, X, Y, w; for (i = 0; i < n; i++) for (s = 0; s < 14; s++) { t = s / 14; a = function (o) { var g = function (k) { return P[clamp(k, 0, n) * 2 + o]; }; return cat4(g(i - 1), g(i), g(i + 1), g(i + 2), t); }; X = a(0); Y = a(1); w = lerp(w0, w1, (i + t) / n); for (var dx = 0; dx < w; dx++) for (var dy = 0; dy < 1.6; dy++) set(X - w / 2 + dx, Y + dy, dx > w * .62 ? 'bark2' : 'bark', .9 - dx / w * .7, P[P.length - 2] < 80 ? .95 - dx / w * .6 : .4 - dx / w * .3, .2 + dx / w * .7, dy < 1 && dx < 1 ? .72 : undefined); } }
  root([80, 38, 77.6, 41, 78.6, 44, 76, 47.4], 2.6, 1); root([84, 36, 88, 38, 89, 41, 87, 42], 3.4, 1.2); root([82, 38, 82, 41, 84, 43, 83, 45], 2.4, 1);
  root([77, 36.4, 72, 36.6, 69.6, 39.4, 70.4, 43.6, 67.6, 46.4, 67, 50], 3.2, 1); root([78, 38, 74.4, 40.4, 73.6, 44, 74.4, 46.6, 71.6, 49.6], 2.8, 1); root([70.4, 42.6, 68.4, 43.2, 67.8, 44.4], 1.4, 1);
  /* trunk: winding bark ridges and a pale ribbon of dead wood that twists around it */
  var Q = [], n = TRK.length, sL = 0; for (i = 0; i < n - 1; i++) for (j = 0; j < 12; j++) { a = function (o) { return cat4(TRK[Math.max(0, i - 1)][o], TRK[i][o], TRK[i + 1][o], TRK[Math.min(n - 1, i + 2)][o], j / 12); }; Q.push([a(0), a(1), a(2)]); }
  for (y = 3; y < 42; y++) for (x = 62; x < 98; x++) { var best = 9, bi = 0, bk = 0; for (i = 0; i < Q.length - 1; i++) { var A = Q[i], B = Q[i + 1], tx = B[0] - A[0], ty = B[1] - A[1], tl = Math.hypot(tx, ty) || 1, ex = x + .5 - A[0], ey = y + .5 - A[1], r = Math.hypot(ex, ey) / (A[2] / 2); if (r < best) { best = r; bi = (ex * -ty + ey * tx) / tl / (A[2] / 2); bk = i; } }
    if (best >= 1.02 + .1 * Math.sin(bk * .9)) continue; var gr = .2 * Math.sin(bi * 5 + bk * .38) + .1 * Math.sin(bk * 1.1 + bi * 2), rd = Math.sin(bi * 6.5 + bk * .36) > .74, dw = Math.abs(bi - .75 * Math.sin(bk * .085 + .4)) < .2 + .1 * Math.sin(bk * .3) && bk > 14 && bk < 74;
    TPX.push(y * W + x); set(x, y, dw ? 'dead' : bi > .3 + gr ? 'bark2' : 'bark', dw ? .85 - bi * .3 : clamp(rd ? .2 : .78 - bi * .5 + gr, 0, 1), dw ? .8 - bi * .5 : rd ? .12 : bi < -.45 ? 1 : bi < 0 ? .5 + gr : .08, dw ? .6 + bi * .3 : rd ? .15 : bi > .5 ? 1 : bi > 0 ? .45 + gr : .14, bi < -.35 && y > 20 ? .72 + .27 * hsh(x + y * 3) : undefined); }
  /* two dead snags, bare and pale */
  [[72, 29, 66, 31.4, 62.6, 35.4], [89, 14, 93.4, 11, 96.6, 11.4]].forEach(function (p) { for (i = 0; i <= 24; i++) { u = i / 24; x = lerp(lerp(p[0], p[2], u), lerp(p[2], p[4], u), u); y = lerp(lerp(p[1], p[3], u), lerp(p[3], p[5], u), u); set(x, y, 'dead', .95, .9, .8, .3); if (u < .6) set(x, y + 1, 'dead', .35, .3, .4); } });
  /* tea bowl: footed, terracotta, thick pale glaze run over the lip */
  for (y = 48; y < 58; y++) { b = [6.6, 7, 7, 6.8, 6.6, 6.2, 5.6, 4.6, 3, 3][y - 48]; for (x = Math.round(118 - b); x < 118 + b; x++) { u = (x + .5 - 118) / b; v = [0, 1, 1, 3, 3, 2, 1, 1, 2, 4, 3, 1, 1, 0, 0][x - 111] || 0; set(x, y, y === 48 ? (Math.abs(u) < .84 ? 'tea' : 'drip') : y < 51 + v ? 'drip' : 'bowl', y === 48 ? .9 : .8 - (u + 1) * .28 - (y > 55 ? .2 : 0), u < -.5 ? 1 : u < 0 ? .5 : .15, u > .5 ? 1 : .35); } }
})();
var FARP = new Uint8Array(NM); MT.forEach(function (m, i) { FARP[i] = m[2] > .1 || m[0] === 'stone' || m[0] === 'sky' ? 1 : 0; });
/* water that can stand inside the tray, puddles on the table, the pond itself, and where falling things land */
var FLP = [], PUD = [], PND = [], SURF = [], TM = new Uint8Array(W * H); TPX.forEach(function (p) { TM[p] = 1; });
(function () {
  var x, y, m; for (y = 45; y < 51; y++) for (x = 19; x < 108; x++) { m = IDX[y * W + x]; if (m === M.pond) PND.push(y * W + x); if (m === M.moss || m === M.moss2 || m === M.path || m === M.rock && y > 47) FLP.push(y * W + x, (50 - y) / 5 + .1 + .16 * nz(x * .3, y)); }
  [[10, 59.4, 13, 1.8], [30, 60.8, 8, 1], [84, 60.6, 13, 1.2], [122, 60, 7, 1.4], [58, 61, 10, 1]].forEach(function (p) { for (y = 57; y < 62; y++) for (x = Math.floor(p[0] - p[2]); x < p[0] + p[2]; x++) { if (x < 0 || x > 127 || IDX[y * W + x] !== M.stone) continue; var r = Math.pow((x + .5 - p[0]) / p[2], 2) + Math.pow((y + .5 - p[1]) / p[3], 2); if (r < 1) PUD.push(y * W + x, .25 + r * .7); } });
  for (x = 0; x < W; x++) { SURF[x] = 58; for (y = 30; y < 58; y++) { m = IDX[y * W + x]; if (m > 8 && m !== M.bark && m !== M.bark2 && m !== M.dead && m !== M.lacq && m !== M.beam && m !== M.bam) { SURF[x] = y; break; } } }
})();
function landAt(S, x) { var r = rnd(S), i, p, t, X = Math.round(x); if (r < .55) for (i = 4; i >= 0; i--) { p = PDS[i]; t = PTOP[i][X - p[0]]; if (t !== undefined) return [p[1] + t + 1, i]; } t = SURF[clamp(X, 0, 127)]; if (X > 33 && X < 60 && r < .9) return [47.4 + rnd(S) * 3, 8]; return t > 56 || r > .95 ? [58 + rnd(S) * 3.6, 7] : [t + rnd(S) * (X > 65 && X < 90 ? 8 : 1.5), 7]; }

/* ---- foliage: flat clouds of pine needles ---- */
var PADP = PDS.map(function (p, pi) {
  var w = p[2] + 5, h = Math.ceil(p[3]) + 6, WW = w * 2 + 1, HH = h + 7, a = [], i, j, x, y, n; for (i = 0; i < WW * HH; i++) a.push(-1);
  function put(x, y, s) { x = Math.round(x) + w; y = Math.round(y) + h; if (x >= 0 && y >= 0 && x < WW && y < HH) a[y * WW + x] = s; }
  function topY(u) { var a = [-.15, .2, -.25, .15, -.12][pi], v = u < a ? (u - a) / (1 + a) : (u - a) / (1 - a); return -p[3] * Math.pow(Math.max(0, 1 - Math.pow(Math.abs(v), 1.7)), .8) * (.86 + .2 * Math.sin(u * 7 + pi * 2.3)); }
  for (x = -p[2]; x <= p[2]; x++) { var u = x / p[2], ty = topY(u) + 1, by = 1.6 * (1 - u * u) + 1.3 * hsh(x * 3 + pi * 17); for (y = Math.ceil(ty); y <= by; y++) put(x, y, .3 + .1 * hsh(x + y * 7)); }
  /* tufts from the back to the front: fans of needles, bright tips */
  var rows = [.96, .6, .24]; rows.forEach(function (lv, r) { n = Math.round(p[2] / 2.5); for (i = 0; i <= n; i++) { u = (i + (r & 1) * .5) / n * 2 - 1 + (hsh(i * 7 + r * 31 + pi) - .5) * .14; if (Math.abs(u) > .97) u *= .93; var cx = u * p[2] * (.98 - r * .03), cy = topY(u * .96) * lv + 1.2, L = 2.8 + 2.2 * hsh(i * 3 + r * 5 + pi * 11) - (r === 0 ? 0 : .6);
    for (j = -3; j <= 3; j++) { var an = j * .52 + u * .6, q; for (q = 0; q <= L; q += .5) put(cx + Math.sin(an) * q * 1.15, cy - Math.cos(an) * q * .85, clamp(.34 + .16 * (2 - r) * .5 + q / L * .42 - Math.abs(j) * .03 + (r === 0 ? .1 : 0), 0, 1)); } } });
  var o = []; for (x = 0; x < WW; x++) { var seen = 0; for (y = 0; y < HH; y++) { var s = a[y * WW + x]; if (s < 0) continue; var X = x - w, Y = y - h, uu = X / p[2]; if (seen >= 0) seen++; o.push(X, Y, clamp(s - Y * .015 - uu * .12 - (Y > 0 ? .2 : 0), 0, 1) * 15 | 0, clamp((s - .15) * (1.62 - 1.3 * smooth01(uu + (hsh(x * 5 + y * 3 + pi) - .5) * .5, -.75, .45)) + (seen === 1 ? .25 : 0), 0, 1) * 15 | 0, clamp((s - .15) * (.34 + 1.3 * smooth01(uu + (hsh(x * 5 + y * 3 + pi) - .5) * .5, -.45, .75)) + (seen === 1 ? .2 : 0), 0, 1) * 15 | 0, seen <= 4 + 1.5 * hsh(x * 3 + pi) ? clamp(seen * .15 + .15 * hsh(x * 7 + pi), .05, .95) * 254 : hsh(x * 13 + y * 7 + pi) > .8 ? 200 : 255, seen); } }
  return new Int16Array(o);
});
var PTOP = PADP.map(function (P) { var o = {}; for (var i = 0; i < P.length; i += 7) if (o[P[i]] === undefined || P[i + 1] < o[P[i]]) o[P[i]] = P[i + 1]; return o; }), PBOT = PADP.map(function (P) { var o = {}; for (var i = 0; i < P.length; i += 7) if (o[P[i]] === undefined || P[i + 1] > o[P[i]]) o[P[i]] = P[i + 1]; return o; });
function mass(w, h, fx, fy, sd, cut, env) { var o = [], x, y, D = []; for (y = 0; y < h + 2; y++) for (x = 0; x < w; x++) D.push(env(x / w * 2 - 1, y / h) + (fbm(x * fx + sd, y * fy + sd * 3) - .5) * 1.1); for (y = 0; y < h; y++) for (x = 0; x < w; x++) { var d = D[y * w + x]; if (d < cut) continue; var gx = (x > 2 ? D[y * w + x - 3] : 0), gy = y > 1 ? D[(y - 2) * w + x] : 0; o.push(x, y, clamp(.55 + (d - gx) * -.0 + clamp((d - gy) * .9, -.2, .3) - y / h * .45 + (nz(x * fx * 2 + sd, y * fy * 2) - .5) * .35, 0, 1) * 15 | 0, clamp((d - cut) * 6, .35, 1) * 255 | 0, clamp(.5 + clamp((d - gx) * 1.4, -.3, .45) + (y / h - .5) * .35, 0, 1) * 15 | 0); } return new Int16Array(o); }
function shelf() { var o = [], x, y, Wt = 150; for (y = 0; y < 36; y++) for (x = 0; x < Wt; x++) { var u = x / Wt, r1 = 1 - Math.abs(nz(x * .045 + y * .06, y * .17 - x * .012 + 5) * 2 - 1), r2 = 1 - Math.abs(nz(x * .12 + y * .1 + 7, y * .3 + 2) * 2 - 1), b = 30 - 19 * smooth01(u, .3, .82) + (r2 - .5) * 6 + (nz(x * .45, 3) - .5) * 3.4, e = 134 - y * 1.6 + (nz(y * .4, 11) - .5) * 16; if (y > b || x > e) continue; var q = .12 + r1 * .5 + r2 * .22 - (b - y < 4 ? .16 : 0) + (x > e - 7 ? .25 : 0) + u * .12, d = q * .7 + (b - y < 3 ? .5 : b - y < 6 ? .22 : 0); o.push(x, y, Math.round(clamp(q, 0, 1) * 4) * 15 / 4 | 0, 255, Math.round(clamp(d, 0, 1) * 4) * 15 / 4 | 0); } return new Int16Array(o); }
var CM = { c1: [mass(74, 19, .06, .13, 4, .32, function (u, v) { return 1.05 - Math.pow(Math.abs(u), 2.4) - (v > .86 ? 1 : 0) - Math.pow(1 - v, 2.2) * (.75 + .5 * u); }), mass(48, 11, .08, .17, 21, .36, function (u, v) { return 1 - Math.pow(Math.abs(u), 2) - (v > .85 ? 1 : 0) - Math.pow(1 - v, 2) * (.8 - .4 * u); })],
  c2: [mass(92, 7, .03, .4, 9, .42, function (u, v) { return .95 - u * u * .9 - Math.pow(Math.abs(v - .5) * 2, 2) * .7; }), mass(70, 5, .035, .5, 33, .45, function (u, v) { return .95 - u * u - Math.pow(Math.abs(v - .5) * 2, 2) * .6; })],
  c7: [mass(100, 17, .035, .14, 27, .3, function (u, v) { return 1.15 - Math.pow(v, 2.4) * 1.1 - Math.pow(Math.max(0, u), 3) * 1.1 - (u < -.9 ? .5 : 0); })],
  c11: [shelf()] };
function pal(o) { for (var q in o) o[q] = C(o[q]).slice(); return o; }
function rnd(S) { S.sd = (S.sd * 1103515245 + 12345) & 0x7fffffff; return S.sd / 0x7fffffff; }
function fallStep(S, V, dt) {
  var n = 240, i, P = S.P, tot = Math.min(1, V.ra + V.sl + V.sn + V.ha * .36);
  for (i = 0; i < n; i++) { var p = P[i]; if (!p) p = P[i] = { on: 0, w: rnd(S) * 1.2 };
    if (!p.on) { p.w -= dt; if (p.w > 0) continue; p.w = .05 + rnd(S) * .25 * (1 - .8 * V.fl); if (rnd(S) > tot || i / n > tot * (.8 + .25 * V.fl)) continue; var r = rnd(S) * (V.ra + V.sl + V.sn + V.ha), ty = r < V.ra ? 0 : r < V.ra + V.ha ? 1 : r < V.ra + V.ha + V.sn ? 2 : 3; p.on = 1; p.k = ty; p.x = rnd(S) * 170 - 38 * Math.max(.2, V.wi); p.y = -3 - rnd(S) * 6; p.big = rnd(S) < (ty === 0 ? .4 : .55) ? 1 : 0; if (ty === 0 && V.fl > .3 && rnd(S) < V.fl * .4) p.big = 2; p.vy = ty === 0 ? 72 + p.big * 14 : ty === 1 ? 66 : ty === 2 ? 7 + 5 * rnd(S) : 30 + 8 * rnd(S); p.s = rnd(S) * 6; p.b = 0; var sl0 = ty === 0 ? .06 + V.wi * .55 : ty === 1 ? .08 : ty === 2 ? .3 * V.wi + .05 : .14; if (ty === 0 && V.wi < .3) sl0 = 0; p.sl = sl0; var L = landAt(S, clamp(p.x + 40 * sl0, 0, 127)); p.l = L[0]; p.z = L[1]; }
    if (p.on === 1) { p.y += p.vy * dt; p.x += p.vy * p.sl * dt + (p.k === 2 ? Math.sin(S.t * 1.1 + p.s) * dt * 3 : 0); if (p.k === 1) { p.vy += 60 * dt; if (p.y >= p.l) { p.y = p.l; if (p.b < 2) { p.b++; p.vy = -(26 - p.b * 8) * (.7 + .5 * hsh(p.s + p.b)); p.sl = (hsh(p.s * 3 + p.b) - .5) * -1.1; if (p.z < 7 && p.b > 1) { p.l = p.x > 35 && p.x < 119 ? 45 : 58; p.z = 7; } } else p.on = 0; } } else if (p.y >= p.l) { p.y = p.l; p.on = p.k === 2 ? 0 : 2; p.e = 0; } if (p.x > 134 || p.x < -44 || p.y > 64) p.on = 0; }
    else if (p.on === 2) { p.e += dt * (p.k ? 3 : 4.2); if (p.e > 1) p.on = 0; } }
}
function drawFall(S, V, c1, c2) {
  for (var i = 0; i < S.P.length; i++) { var p = S.P[i], x = p.x, y = p.y; if (!p.on) continue;
    if (p.on === 1) { if (p.k === 0) { var j, l = p.big > 1 ? 10 : p.big ? 6 : 4, xb = Math.round(x), yb = Math.round(y), sq = p.sl < .25 ? 0 : p.sl < .75 ? .5 : 1; for (j = 0; j < l; j++) rect(xb - Math.floor(j * sq), yb - j, 1, 1, p.big && j < l - 2 ? c1 : c2, p.big > 1 ? 1 : p.big ? .9 : .7); } else if (p.k === 1) { rect(x, y - 1, 2, 2, c1, 1); if (p.big) { px(x + 2, y - 1, c1); px(x, y - 2, c1); px(x + 1, y - 2, c1); px(x + 2, y, c2); } } else if (p.k === 2) { if (p.big) rect(x, y - 1, 2, 2, c1, 1); else px(x, y, c1, .95); } else { rect(x, y - 1, 1, 2, c2, .9); if (p.big) rect(x, y - 1, 2, 2, c2, .9); } }
    else { var q = p.e; if (p.z === 8) { hl(x - 1 - q * 2.4, y, 3 + q * 4, c1, .7 * (1 - q)); } else { px(x - 1 - q * 2, y - 1 - q * 2 + q * q * 2, c1, .9 * (1 - q)); px(x + 1 + q * 2, y - 1 - q * 1.6 + q * q * 2, c1, .9 * (1 - q)); } } }
}
var FLA = 0, RMP = new Uint8Array(NM * 16 * 3), SKR = new Uint8Array(H * 16 * 3);
function paintMap(S, dk, nt, sc, ss) {
  var thF = S.V.sc * 254 | 0, F = fb, I = IDX, i, p, n = W * H, m, s, a = 256 - dk - nt, thS = sc * 254 | 0, thL = ss * 175 | 0, sn = M.snow, sl = M.slush, fs = M.fsnow;
  for (p = 0, i = 0; p < n; p++, i += 3) { m = I[p]; if (!m) continue; s = L0[p] * a + L1[p] * dk + L2[p] * nt >> 8; if (SNT[p] < 255) { if (SNT[p] < (m < 9 ? thF : thS)) { m = m < 9 ? fs : sn; s = 5 + (s * 10 >> 4); } else if (SNT[p] < thL) m = m < 9 ? m : sl; } m = (m * 16 + s) * 3; F[i] = RMP[m]; F[i + 1] = RMP[m + 1]; F[i + 2] = RMP[m + 2]; }
}
function paintSky(ov) { var F = fb, x, y, i, q; for (y = 0; y < 47; y++) for (x = 0; x < W; x++) { if (IDX[y * W + x]) continue; q = (y * 16 + (clamp(8 + (SKF[y * W + x] - .5) * 34 * ov, 0, 15) | 0)) * 3; i = (y * W + x) * 3; F[i] = SKR[q]; F[i + 1] = SKR[q + 1]; F[i + 2] = SKR[q + 2]; } }
function paintCloud(P, x0, y0, rp, dk, al) { var F = fb, i, x, y, q, k, a; x0 = Math.round(x0); y0 = Math.round(y0); for (i = 0; i < P.length; i += 5) { x = P[i] + x0; y = P[i + 1] + y0; if (x < 0 || x >= W || y < 0 || y >= 46 || IDX[y * W + x]) continue; k = (P[i + 2] * (256 - dk) + P[i + 4] * dk >> 8) * 3; a = P[i + 3] / 255 * al; q = (y * W + x) * 3; F[q] += (rp[k] - F[q]) * a; F[q + 1] += (rp[k + 1] - F[q + 1]) * a; F[q + 2] += (rp[k + 2] - F[q + 2]) * a; } }
function paintFog(S, a, col) { var F = fb, x, y, o1 = S.fx | 0, i, v, m, w2 = W * 2; for (y = 14; y < 60; y++) { var ya = smooth01(y, 12, 30) * a; for (x = 0; x < W; x++) { m = FARP[IDX[y * W + x]]; v = FOGF[y * w2 + ((x + o1) % w2)]; v = (v - .36) * 2.6; if (v <= 0) continue; if (v > 1) v = 1; v *= ya * (m ? .62 : y > 36 ? .3 : .16); i = (y * W + x) * 3; F[i] += (col[0] - F[i]) * v; F[i + 1] += (col[1] - F[i + 1]) * v; F[i + 2] += (col[2] - F[i + 2]) * v; } } }
function paintPad(P, x0, y0, tl, dk, nt, rp, sr, th, sl, gx, gw, phs) {
  var F = fb, i, x, y, s, q, k, a = 256 - dk - nt; for (i = 0; i < P.length; i += 7) { x = x0 + P[i]; y = y0 + P[i + 1] + Math.round(P[i] * tl); if (P[i + 6] <= 2 && gw > .25) x += Math.round(gw * .8 + .6 * Math.sin(phs + P[i] * .5)); if (x < 0 || x >= W || y < 0 || y >= H) continue; s = P[i + 2] * a + P[i + 3] * dk + P[i + 4] * nt >> 8; if (gw > .05) { q = 1 - Math.abs(x - gx) / 10; if (q > 0) s = Math.min(15, s + (q * 5 * Math.min(1, gw) | 0)); } k = rp; if (P[i + 5] < th) { k = sr; s = Math.min(15, 6 + (s * 10 >> 4)); } else if (P[i + 5] < sl) { k = sr; s = 1 + (s * 8 >> 4); } q = (y * W + x) * 3; s *= 3; F[q] = k[s]; F[q + 1] = k[s + 1]; F[q + 2] = k[s + 2]; if (FLA > .04 && P[i + 6] < 3) { k = FLA * (P[i] < 2 ? .75 : .4) * (P[i + 6] > 1 ? .5 : 1); F[q] += (255 - F[q]) * k; F[q + 1] += (246 - F[q + 1]) * k; F[q + 2] += (240 - F[q + 2]) * k; } }
}
function lampLight(S, cx, cy, r, a, col) { if (a < .02) return; var F = fb, x, y, i, d, r2 = r * r; for (y = Math.max(0, Math.floor(cy - r)); y <= Math.min(H - 1, cy + r); y++) for (x = Math.max(0, Math.floor(cx - r)); x <= Math.min(W - 1, cx + r); x++) { d = 1 - ((x - cx) * (x - cx) + (y - cy) * (y - cy) * 1.5) / r2; if (d <= 0) continue; i = (y * W + x) * 3; if (!IDX[y * W + x]) d *= .35; d *= d * a; F[i] = Math.min(255, F[i] + (F[i] * .7 + 34) * d * col[0]); F[i + 1] = Math.min(255, F[i + 1] + (F[i + 1] * .7 + 34) * d * col[1]); F[i + 2] = Math.min(255, F[i + 2] + (F[i + 2] * .7 + 34) * d * col[2]); } }
function bod(k, rows, pl, x, y, f) { x = Math.round(x); y = Math.round(y); var j, i, w, r, ch, c, X; for (j = 0; j < rows.length; j++) { r = rows[j]; w = r.length; for (i = 0; i < w; i++) { ch = r.charAt(f < 0 ? w - 1 - i : i); if (ch === '.' || !pl[ch]) continue; c = pl[ch]; X = i; if (k.rim > .05 && ch !== 'k') { var nb = i + (k.rimS < 0 ? -1 : 1), o = nb < 0 || nb >= w ? '.' : r.charAt(f < 0 ? w - 1 - nb : nb); if (o === '.') c = mix(c, k.sunC, k.rim); } px(x + X, y + j, c); } } }
function mulc(b, a, s, v) { return [Math.min(255, b[0] * (a[0] + s[0] * v) / 255), Math.min(255, b[1] * (a[1] + s[1] * v) / 255), Math.min(255, b[2] * (a[2] + s[2] * v) / 255)]; }
function icicle(x, y, l, c1, c2) { rect(x, y, 2, Math.max(1, l - 2), c2); vl(x, y, l, c1); }
function stars(k, S, a) { if (a < .02) return; for (var i = 0; i < 26; i++) { var x = hsh(i * 3.1) * 128 | 0, y = hsh(i * 5.7 + 2) * 26 | 0; if (!IDX[y * W + x]) px(x, y, '#e8f0ff', a * (.35 + .3 * hsh(i * 9) + .12 * Math.sin(k.t * .8 + i))); } }
function disc(cx, cy, r, col, a, gr, gc) { var x, y, d, i; for (y = Math.max(0, Math.floor(cy - gr)); y <= Math.min(46, cy + gr); y++) for (x = Math.max(0, Math.floor(cx - gr)); x <= Math.min(W - 1, cx + gr); x++) { if (IDX[y * W + x]) continue; d = Math.hypot(x + .5 - cx, y + .5 - cy); i = clamp(r - d + .5, 0, 1); if (i < 1 && d < gr) { var e = 1 - d / gr; px(x, y, gc, a * e * e * .8); } if (i > 0) px(x, y, col, a * i); } }
var S_SN = [255, 255, 255];
function dump(k, p, r) { for (var i = 0; i < 12; i++) { var x = p[0] + (hsh(i * 3) - .5) * p[2] * 1.5, y = p[1] - 1 + 4 * hsh(i * 5) + 26 * r * r; if (y < (p[0] > 98 ? 44 : 47)) rect(x, y, 2 + (i & 1), 1 + (i % 3 ? 1 : 0), k.w1); } }
function patchSun(S, a, cx) { S.px0 = cx; var F = fb, x, y, i, m; for (y = 24; y < 64; y++) { var xc = cx + (y - 44) * -.5; for (x = 0; x < W; x++) { i = y * W + x; if (!IDX[i]) continue; m = 1 - a * smooth01(Math.abs(x - xc), 11, 19); i *= 3; F[i] *= m; F[i + 1] *= m; F[i + 2] = F[i + 2] * (m + (1 - m) * .25); } } }
function gust(S, x) { var v = Math.sin(S.gt * TAU / 4.4 - x * .03); return v > 0 ? v * v : 0; }
var LEAF = [['...aa.', '.aaab.', 'aaba..', 'ba....'], ['..aaa.', 'babbba', '..aaa.'], ['ba....', '.aba..', '.aaaa.', '...aa.'], ['.a.', 'aba', 'aba', 'aba', '.b.']];
function leaves(k, S, V, L, now) { var i, p; for (i = 0; i < L.length; i++) { p = L[i]; if (!p.on) { p.w -= k.dt; if ((now === 2 || now === 11) && V.wi > .5 && p.w < 0) { p.on = 1; p.x = -8 - i * 5; p.b = 0; p.v = 20 + 9 * hsh(S.t + i); p.h = i === 1 ? 24 : i === 3 ? 29 : 45; } continue; } p.x += k.dt * p.v * (.35 + .9 * gust(S, p.x)) * Math.max(.6, V.wi); p.b += k.dt * 3; if (p.x > 134) { p.on = 0; p.w = .2 + 3.4 * hsh(i * 3 + S.t); continue; } var y = p.h - Math.abs(Math.sin(p.b)) * (i & 1 ? 4 : 3), c = S.lf[i % 3], rows = LEAF[(p.x / 5 | 0) & 3]; bod(k, rows, c, p.x, y - 3, 1); } }
function face(a, f, dt) { if (a.f === f) { a.tn = 0; return true; } a.tn += dt / .45; if (a.tn >= 1) { a.f = f; a.tn = 0; return true; } return false; }
var ROB = { s: ['.......dddd...', '......dddddd..', '......ddkooobb', '.....dddoooo..', '...dddddooooo.', '.ddcccccdoooo.', 'dddcccccwwoow.', 'dd..ccccwwwww.', '.....wwwwwww..'], h: ['..............', '..............', '.......dddd...', '.....dddddddd.', '....dddddkooob', '..ddcccdddoob.', '.ddcccccdoooo.', 'dddcccccwoooo.', '....wwwwwwww..'], f: ['...dddd...', '..dddddd..', '..koookd..', '.dooboood.', 'ddoooooodd', 'cdoooooodc', 'cwwooooowc', '.wwwwwwww.', '..wwwwww..'], p: pal({ d: '#5078a8', c: '#84a8cc', o: '#ff7838', w: '#fff4e4', k: '#201830', b: '#f8c850' }) };

function clouds(S, V, cr, s1, s2, s3, wh, am, su, dkc, dk, nt, fl) {
  var r, g; function off(v, w) { return -(1 - smooth01(v, 0, 1)) * w; }
  if (V.c1 > .01) { r = cr(mix(mix(s1, s2, .6), '#a0a0c8', .2), mix(s2, wh, .55), wh); paintCloud(CM.c1[0], -14 + off(V.c1, 90) + 10 * Math.sin(S.lo * .05), 5, r, dkc, 1); paintCloud(CM.c1[1], 88 + (1 - smooth01(V.c1, 0, 1)) * 60 - 6 * Math.sin(S.lo * .04), 23, r, dkc, 1); }
  if (V.c2 > .01) { r = cr(mix(s2, wh, .35), mix(s2, wh, .6), wh); paintCloud(CM.c2[0], ((S.lo * 5 + 20) % 226) - 96 + off(V.c2, 130), 5, r, dkc, .85); paintCloud(CM.c2[1], ((S.lo * 6.5 + 120) % 210) - 76 + off(V.c2, 130), 15, r, dkc, .8); }
  if (V.c7 > .01) { r = cr(mix(s1, '#5c6898', .35), mix(s1, s2, .7), mix(s2, wh, .6)); paintCloud(CM.c7[0], -15 + off(V.c7, 110) + 2 * Math.sin(S.lo * .06), 0, r, dkc, 1); }
  if (S.sfr.on) { var msk = []; for (var i = 0; i < 8192; i++) msk[i] = IDX[i] ? 0 : 1; if (S.sfr.on) STORMF.draw(S.sfr, fb, 128, 64, [1 - dk - nt, dk, nt], [s1, s2, s3], null, msk); }
  if (V.c11 > .01) { g = fl * .5; r = cr(mix(scl(s1, .7), [214, 224, 255], g * .5), mix(s1, [214, 224, 255], g * .8), mix(mix(mix(s1, s2, .95), su, dk * .5), [236, 240, 255], g)); paintCloud(CM.c11[0], -14 + off(V.c11, 152) + 3 * Math.sin(S.lo * .11), 0, r, Math.round(dk * 256), 1); }
}
function orbs(S, su) { var e = S.ev, a = S.orb; if (a < .02) return; if (e > .02 && e < 1.7) disc(23, e < 1 ? -8 + 38 * smooth01(e, 0, 1) : 30 + 14 * smooth01(e, 1, 1.6), 5, mix('#fff4c0', su, .35), a, 24, su); if (e > 1.1) { var my = 40 - 26 * smooth01(e, 1.15, 2); disc(121, my, 4.4, '#fff8e4', a, 15, '#a8c4ff'); if (a > .3 && my < 34) { px(120, my - 2, '#d8d4e4', a); px(122, my + 1, '#d8d4e4', a); px(119, my + 1, '#e0dce8', a); } } }
/* rainbow: rises behind the hills at the left and passes behind the crown; the sun is then behind the viewer */
var BOW = (function () { var o = [], x, y, d; for (y = 0; y < 42; y++) for (x = 0; x < 80; x++) { d = (Math.hypot(x + .5 - 104, y + .5 - 64) - 80) / 1.5; if (d >= 0 && d < 6) o.push(y * W + x, 5 - (d | 0)); } return o; })(), BWC = ['#b094f4', '#78c0ff', '#80e4a0', '#fff088', '#ffb868', '#ff7888'].reverse().map(C);
function bow(a) { for (var i = 0; i < BOW.length; i += 2) if (!IDX[BOW[i]]) px(BOW[i] % W, BOW[i] / W | 0, BWC[5 - BOW[i + 1]], a); }

function ramps(mt, am, su, hz, V, S) { var m, s, c, b, d, k2, f, i, hh; for (m = 1; m < NM; m++) { b = mt[m][1]; f = mt[m][2]; if (V.wt > .01 && (m === M.moss || m === M.moss2 || m === M.stone || m === M.face || m === M.bark || m === M.roof || m === M.tile || m === M.path || m === M.rock)) b = mix(b, scl(mix(b, '#3c78a8', .25), .82), V.wt); d = Math.min(1, f * (1 + V.fo) + V.fo * (f > .1 ? .2 : .05) + (m === M.pag ? V.fo * (.12 + .26 * Math.sin(S.t * .3)) : 0)); hh = f > .5 ? mix(hz, [hz[0] * .8, hz[1] * .86, hz[2] * .98], .5) : hz; for (s = 0; s < 16; s++) { k2 = s / 15; c = [b[0] * (am[0] * (.72 + .28 * k2) + su[0] * k2 * .62) / 255, b[1] * (am[1] * (.72 + .28 * k2) + su[1] * k2 * .62) / 255, b[2] * (am[2] * (.72 + .28 * k2) + su[2] * k2 * .62) / 255]; if (d > .01) { c[0] += (hh[0] - c[0]) * d * .8; c[1] += (hh[1] - c[1]) * d * .8; c[2] += (hh[2] - c[2]) * d * .8; } i = (m * 16 + s) * 3; RMP[i] = Math.min(255, c[0]); RMP[i + 1] = Math.min(255, c[1]); RMP[i + 2] = Math.min(255, c[2]); } } }

/* ---- light that creeps over the trunk ---- */
function dapple(S, a, su) { if (a < .02) return; var i, p, x, y, v, F = fb, o = S.t * 5; for (i = 0; i < TPX.length; i++) { p = TPX[i]; x = p % W; y = p / W | 0; v = FOGF[((y * 2 + 5) & 63) * 256 + ((x * 3 + y + o & 255))]; v = (v - .47) * 9; if (v <= 0) continue; v = (v > 1 ? .8 : v > .5 ? .55 : .25) * a; p *= 3; F[p] = Math.min(255, F[p] + su[0] * .34 * v); F[p + 1] = Math.min(255, F[p + 1] + su[1] * .3 * v); F[p + 2] = Math.min(255, F[p + 2] + su[2] * .22 * v); } }

/* ---- water: the pond mirrors what stands over it; the fall drops in two steps from a cleft in the rock ---- */
function pond(k, S, V, wt, wl, w1) {
  var i, p, x, y, v, q, m, c, F = fb, ic = clamp(V.sc * 1.3 - .15, 0, 1), ch = clamp(V.wi * .8 + V.ra * .4 + V.st, 0, 1), icc = mix(w1, wt, .3);
  for (i = 0; i < PND.length; i++) { p = PND[i]; x = p % W; y = p / W | 0; v = Math.sin(y * 2.1 + S.t * (1.3 + ch) + x * .22) * (.5 + ch * 1.4); q = ((45 - (y - 46) * 5) * W + clamp(Math.round(x + v), 30, 62)) * 3; c = y < 48 ? wl : wt; m = .5 - .25 * ch; p *= 3;
    F[p] = c[0] + (F[q] - c[0]) * m; F[p + 1] = c[1] + (F[q + 1] - c[1]) * m; F[p + 2] = c[2] + (F[q + 2] - c[2]) * m;
    v = Math.sin(x * .42 - S.t * (.9 + ch * 2) + y * 2.3) + Math.sin(x * .19 + S.t * .5 + y); if (v > 1.45 - ch * .5) { F[p] += (wl[0] - F[p]) * .6; F[p + 1] += (wl[1] - F[p + 1]) * .6; F[p + 2] += (wl[2] - F[p + 2]) * .6; }
    if (ic > .02 && Math.abs(x - 59) + Math.abs(y - 48) * 2 > 5 - ic * 2) { m = ic * (.82 + .14 * nz(x * .5, y * 1.5)); F[p] += (icc[0] - F[p]) * m; F[p + 1] += (icc[1] - F[p + 1]) * m; F[p + 2] += (icc[2] - F[p + 2]) * m; }
    else if (V.ic > .5 && V.sc < .3 && (x + y * 3) % 11 > 6 && y !== 49 && Math.abs(x - 59) > 6) { m = (V.ic - .5) * 1.5; F[p] += (icc[0] - F[p]) * m; F[p + 1] += (icc[1] - F[p + 1]) * m; F[p + 2] += (icc[2] - F[p + 2]) * m; } }
}
function stream(k, S, X0, X1, y0, ym, y1, w, ln, c0) { var y, j, x, u; for (y = y0; y <= y1; y++) for (j = 0; j < w; j++) { x = (y < ym ? X0 : X1) + j + (y > ym ? Math.round(ln * (y - ym)) : 0); if (y === ym && j === 0 && X1 !== X0) px(x - 1, y, k.w1); u = (y - S.t * 15 + hsh(j * 3.7 + X0) * 8) % 7; if (u < 0) u += 7; px(x, y, u < 2.4 ? k.w1 : u < 5 ? k.w2 : c0); } }
function falls(k, S, V, G) {
  var w = 3 + (V.fl > .35 ? 2 : V.ra > .5 ? 1 : 0), fr = clamp(V.sc * 1.2 - .2, 0, 1), i, x, y, ln = V.wi > .4 ? .55 * V.wi * (.3 + G) : 0, c = mix(k.wt, k.w2, .25), u;
  stream(k, S, 64, 61, 38, 43, 48, w, ln, c);
  if (fr > .02) for (i = 0; i < 6; i++) { x = [64, 66, 67, 60, 62, 64][i]; y = [38, 38, 38, 43, 43, 44][i]; u = Math.round([4, 6, 4, 4, 5, 3][i] * fr); if (u > 0) { vl(x, y, u, k.w1); vl(x + (i & 1 ? -1 : 1), y, Math.max(1, u - 2), k.w2); } }
  /* foam at the foot: torn drops that jump and fall */
  for (i = 0; i < 5; i++) { u = (S.t * 1.7 + i * .21) % 1; x = 62 + w / 2 + ln * 5 + (hsh(i * 7 + Math.floor(S.t * 1.7 + i * .21)) - .5) * (5 + V.fl * 5) * (.4 + u); y = 48 - (2 + V.fl * 1.6) * 4 * u * (1 - u) * .7; if (fr < .8) px(x, y, k.w1, .9); } hl(61 + ln * 5, 48, w + 2, k.w1); if (fr < .5) { u = (S.t * .8) % 1; hl(59 - u * 5, 49, 3, k.w1, .7 * (1 - u)); hl(58 - u * 8, 50, 2, k.w1, .5 * (1 - u)); }
  if (V.fl > .3) { u = smooth01(V.fl, .3, .8); stream(k, S, 74, 73, 40, 44, Math.round(40 + 9 * u), 2, 0, c); stream(k, S, 92, 92, 43, 60, Math.round(43 + 7 * u), 2, 0, c); }
}
function flood(k, S, V, wt, wl, w1) {
  var i, p, x, y, v, l = V.fl * 1.05, F = fb, c; if (l > .02) for (i = 0; i < FLP.length; i += 2) if (FLP[i + 1] < l) { p = FLP[i]; x = p % W; y = p / W | 0; v = Math.sin(x * .5 - S.t * 2.2 + y * 1.9) > .72; c = v ? wl : wt; p *= 3; F[p] = c[0]; F[p + 1] = c[1]; F[p + 2] = c[2]; }
  v = V.wt * .95; if (v > .15) for (i = 0; i < PUD.length; i += 2) if (PUD[i + 1] < v) { p = PUD[i]; x = p % W; c = PUD[i + 1] > .8 && V.ss > .3 ? w1 : Math.sin(x * .7 + S.t) > .8 ? wl : mix(wt, wl, .4); p *= 3; F[p] = c[0]; F[p + 1] = c[1]; F[p + 2] = c[2]; }
}
/* ---- the bamboo tipper: fills from the spout, tips, pours into the pond, swings back and knocks on its stone ---- */
function tipper(k, S, V) {
  var fz = V.sc > .5 || V.ic > .7, per = V.wt > .5 ? 6 : 9, u, a, i, x, y, B = k.bam, D = k.bamD; if (!fz || S.sh > .1) S.sh += k.dt; if (S.sh > per) S.sh = fz ? 0 : S.sh - per; u = S.sh;
  a = u < 5 && u > 1.9 || u < .001 ? -.42 + .06 * smooth01(u, 3, 5) : u >= per - 1.6 ? lerp(-.36, .5, smooth01(u, per - 1.6, per - 1.2)) : u >= 5 ? -.36 : u < .7 ? .5 : lerp(.5, -.42, smooth01(u, .7, 1.05)) + (u > 1.05 ? .12 * Math.exp(-(u - 1.05) * 6) * Math.cos((u - 1.05) * 22) : 0); if (fz && u < .2) a = -.42;
  if (!fz) for (y = 41; y < Math.round(44.4 + Math.sin(a) * 4.4); y++) if (((y - S.t * 14) % 5 + 5) % 5 < 3.4) px(32, y, k.w1); else px(32, y, k.w2);
  if (!fz && (u > per - 1.25 || u < .55)) for (y = 47; y < 49; y++) { px(33 + ((y + S.t * 12 | 0) & 1), y, k.w1); px(34, y, k.w2); }
  vl(28, 44, 3, k.wd); vl(29, 44, 3, k.wd); for (i = -5; i <= 5; i++) { x = 28 + i; y = Math.round(44 + Math.sin(a) * i); px(x, y - 1, i === 5 || i === 0 ? D : B); px(x, y, i === 5 ? D : k.bamM); }
  hl(22, 47, 3, k.stC); if (V.sc > .3) for (i = -4; i <= 4; i += 1) px(28 + i, Math.round(44 + Math.sin(a) * i) - 2, k.w1); if (fz) { vl(32, 41, 2, k.w1); }
}
/* smoke of a neighbour's stove, steam of the tea: soft uneven wisps */
function wisp(S, V, x0, y0, c, a, wd, hi, sp) {
  if (a < .04) return; var n = Math.round(hi * (1 - .5 * Math.min(1, V.wi))), wi = V.wi * (1 + .6 * gust(S, x0)), h, u, x, w, m, t = S.t;
  for (h = 0; h < n; h++) { u = h / n; m = a * (1 - u) * (.62 + .38 * Math.sin(h * .8 - t * sp * 24)); x = x0 + u * u * (1 + 30 * wi) + Math.sin(h * .42 - t * sp * 9) * (.4 + u * 1.8) + Math.sin(t * .5) * u * 1.5; w = wd * (.6 + .7 * Math.abs(Math.sin(h * .55 - t * sp * 12 + 1))) + u * 1.6; if (m > .03) hl(Math.round(x - w / 2), y0 - h, Math.max(1, Math.round(w)), c, m); }
}

/* ---- windows and lanterns; each wakes at its own moment ---- */
function lamps(k, S, V, am, su, nt) {
  var g = S.lm, pp = mulc([255, 240, 214], am, su, .3), dkw = mulc([116, 132, 172], am, su, .2), h = smooth01(g, .15, .6), a = smooth01(g, .3, .6), b = smooth01(g, .5, .75), i, sw = .92 + .08 * Math.sin(S.t * 1.7), f = Math.max(k.dark, V.fo * .55, V.c11 * .5, V.ra * .5), F = S.lights;
  rect(94, 38, 4, 3, mix(dkw, [255, 214, 128], h)); vl(96, 38, 3, mix(k.wd, [200, 120, 70], h * .5)); rect(99, 38, 4, 5, mix(pp, [255, 206, 120], h * .85)); vl(101, 38, 5, k.wd); hl(99, 40, 4, mix(k.wd, [220, 140, 80], h * .6));
  if (h > .1) F.push([97, 41, 15, h * f * .75]); i = [255, 220, 130]; if (a > .02) { px(36, 42, i, a); px(36, 41, i, a); F.push([36, 42, 13, a * f * .85 * sw]); } if (b > .02) { px(90, 38, i, b); F.push([90, 39, 7, b * f * .4]); }
  i = [255, 214, 128]; f = g * k.dark; if (f > .03) { rect(2, 53, 3, 2, i, f * .9); rect(10, 53, 3, 2, i, f * .75); } f = Math.max(f, V.fo * .7) * (1 - V.fo * (.3 + .3 * Math.sin(S.t * .3))); if (f > .03) { hl(12, 33, 3, i, f); hl(12, 29, 3, i, f * .9); px(13, 25, i, f * .8); }
}

/* ---- the pads on their boughs; boughs come from behind the trunk ---- */
function bough(p, dx, dy, c0, c1, c2, s) { var i, j, h, X, Y, w, u, A, B, N; for (i = 0; i < p.length - 1; i++) { A = p[i]; B = p[i + 1]; N = Math.ceil(Math.max(Math.abs(B[0] - A[0]), Math.abs(B[1] - A[1]))); for (j = 0; j <= N; j++) { u = (i + j / N) / (p.length - 1); w = Math.round(lerp(4.4, 1.6, u)); X = Math.round(lerp(A[0], B[0], j / N) + dx * u); Y = Math.round(lerp(A[1], B[1], j / N) + dy * u - w / 2); for (h = s > .5 ? -1 : 0; h < w; h++) if (!TM[clamp(Y + h, 0, 63) * W + X]) px(X, Y + h, h < 0 ? S_SN : h === 0 ? c1 : h === w - 1 && w > 2 ? c2 : c0); } } }
function tree(k, S, V, am, su, dk, nt) {
  var i, wv = V.wi, ld = V.sc, b1 = mulc([196, 124, 116], am, su, .3), b2 = mulc([196, 124, 116], am, su, .75), b3 = mulc([140, 80, 112], am, su, .05), hi = [], sn = [], Dk = Math.round(dk * 256), Nt = Math.round(nt * 256), ge = S.gu;
  var gl = mix([46, 128, 96], [44, 120, 112], V.wt), gh = mix([176, 232, 112], [120, 208, 136], V.wt), q, c, r; if (ld + V.ic > .05) { gl = mix(gl, [48, 124, 124], Math.min(1, ld + V.ic)); gh = mix(gh, [124, 196, 160], Math.min(1, ld + V.ic) * .7); }
  for (i = 0; i < 16; i++) { q = i / 15; c = mulc(mix(gl, gh, Math.pow(q, 1.15)), am, su, Math.max(0, q - .25) * .85); hi.push(c[0], c[1], c[2]); c = mulc(V.sc > .3 ? [246, 249, 255] : [206, 214, 222], am, su, q * .5); sn.push(c[0], c[1], c[2]); } S_SN = [sn[42], sn[43], sn[44]];
  var gx = ge > .02 ? S.ge / 3.6 * 170 - 20 : ((S.gt * 128 / 4.4 * 1.65) % 210) - 30, st = V.st, th = Math.max(V.sc * .96, V.gr * .22) * 254, sl = V.ss * .6 * 254;
  /* a laden pad lets its snow slide off now and then and springs up */
  S.dp = (S.dp + k.dt * (ld > .8 ? 1 : 0)) % 45; var dpI = Math.floor(S.dp / 9), dpT = S.dp % 9;
  for (i = 0; i < 5; i++) { var p = PDS[i], g = gust(S, p[0]) * wv + ge * 1.1 * Math.max(0, 1 - Math.abs(p[0] - gx) / 60), dx = Math.round(p[4] * ((wv > .4 ? (wv - .3) * 1.6 : 0) + g * 2.6 + st * 3.4 + Math.sin(S.sg * 1.1 - i * .9) * (.55 + .4 * wv))), sag = ld * 1.8 + V.wt * .5 + V.ss * .8, mth = th; if (ld > .8 && dpI === i) { if (dpT < 3) sag += dpT * .3; else { r = dpT - 3; sag -= 1.6 * Math.exp(-r * .9) * Math.cos(r * 5); mth = r < 1 ? th * (1 - smooth01(r, 0, .8)) : th * smooth01(r, 1, 5.8); if (r < 1.4) dump(k, p, r); } }
    dx = clamp(dx, -2, 9); var dy = Math.round(sag + Math.sin(S.sg * 1.1 - i * .9 - 1) * (.45 + .5 * wv) + st * g), tl = (i & 1 ? 1 : i === 4 ? 0 : -1) * (sag * .03 - g * .05) + st * .03; bough(BRN[i], dx, dy, b1, b2, b3, ld);
    paintPad(PADP[i], p[0] + dx, p[1] + dy, tl, Dk, Nt, hi, sn, mth, sl, gx, Math.max(wv * wv * 1.1 + st * .3, ge), S.sg * 3 + i); S.dro[i] = [p[0] + dx, p[1] + dy, tl]; }
}
/* needles: a few always, many in wind, a whole shower with a passing gust; those that reach the pond float to the fall and are gone under it */
function needles(k, S, V) {
  var i, j, p, q, x, L = S.nd, dt = k.dt, want = .5 + 9 * smooth01(V.wi, .35, 1) + S.gu * 16; if (V.sc > .5) want = 0; S.nw += dt * want;
  while (S.nw > 1) { S.nw -= 1; i = S.gu > .05 ? [0, 2, 4, 0][rnd(S) * 4 | 0] : rnd(S) * 5 | 0; for (j = 0; j < L.length; j++) if (!L[j].on) { p = L[j]; q = PDS[i]; p.on = 1; p.x = q[0] + (rnd(S) - .5) * q[2] * 1.7; p.y = q[1] + 1.5; p.s = rnd(S) * 6; p.v = 10 + rnd(S) * 7; p.e = 0; break; } }
  for (i = 0; i < L.length; i++) { p = L[i]; if (!p.on) continue; if (p.on === 1) { p.y += p.v * dt * (V.wi > .5 ? .7 : 1); p.x += dt * (Math.sin(S.t * 2 + p.s) * 4 + 46 * V.wi * V.wi + S.gu * 5); x = clamp(Math.round(p.x), 0, 127); q = IDX[clamp(Math.round(p.y), 0, 63) * W + x]; if (p.x > 130) p.on = 0; else if (q === M.pond && p.y > 47 + (p.s % 3)) { p.on = V.fl > .4 ? 0 : 2; p.y = Math.round(p.y); } else if (p.y > SURF[x] + (p.s % 2)) { p.on = 3; p.y = Math.round(p.y); } hl(Math.round(p.x), p.y, V.wi > .4 ? 3 : 2, k.nd); if (V.wi < .4 && Math.sin(S.t * 3 + p.s) > 0) px(Math.round(p.x) + 2, p.y - 1, k.nd); }
    else if (p.on === 2) { p.x += dt * 1.6; if (p.x > 58 || IDX[(p.y | 0) * W + (p.x + 2 | 0)] !== M.pond) p.on = 0; hl(Math.round(p.x), p.y + (Math.sin(S.t + p.s) > .6 ? 0 : 0), 2, k.nd); } else { p.e += dt; if (p.e > 1 + p.s * .7) p.on = 0; hl(Math.round(p.x), p.y, 2, k.nd); } }
}
function drips(k, S, V, w1) { var a = Math.max(V.ra, V.sl * .9, V.wt * .55 * (V.wt > .3 ? 1 : 0)), i; if (a < .08) return; for (i = 0; i < 18; i++) { if (hsh(i * 7.7) > a * 1.1) continue; var pi = i % 5, d = S.dro[pi], bx = Math.round((hsh(i * 3.3) - .5) * PDS[pi][2] * 1.7), b = PBOT[pi][bx]; if (b === undefined || !d) continue; var u = (S.t * (.35 + .25 * hsh(i)) + hsh(i * 5)) % 1, x = d[0] + bx, y0 = d[1] + b + Math.round(bx * d[2]) + 1; if (u < .5) rect(x, y0, 1, u < .25 ? 1 : 2, w1); else { var r = (u - .5) * 2.4, yy = y0 + 1 + 34 * r * r, g = SURF[clamp(Math.round(x), 0, 127)] + (x > 33 && x < 60 ? 2 : 0); if (yy < g) { vl(x, yy - 1, 3, w1); if (V.sl > .5) rect(x, yy - 1, 2, 3, w1); } else if (r < 1.1) { px(x - 1 - (r * 2 | 0), g - 1, w1, .7); px(x + 1 + (r * 2 | 0), g - 1, w1, .7); } } }
  /* eaves of the hut */
  for (i = 0; i < 3; i++) { u = (S.t * (.8 + a * .5) + i * .37) % 1; px([91, 98, 106][i], 37 + u * u * 6, w1, a); } }
/* the flooded tray runs over its lip in thin broken falls */
var SPX = [24, 41, 42, 83, 68, 69, 96, 33, 56, 57, 102, 50, 76, 90, 91, 38, 62, 21, 105];
function spill(k, S, V, w1, wt) { var a = smooth01(V.fl, .6, 1), i, x, y, u; if (a < .02) return; for (i = 18; i < 108; i++) { y = Math.sin(i * .5 - S.t * 2) + Math.sin(i * .23 + S.t * 1.3); if ((i - 18) / 90 < a * 1.2) px(i, 51, y > .7 ? w1 : wt, .9); } for (i = 0; i < SPX.length; i++) { if (i / SPX.length > a) continue; x = SPX[i]; var n = 5 + 3 * hsh(i); for (y = 51; y < 60; y++) { u = ((y - S.t * 20 - i * 5) % n + n) % n; if (y < 53) px(x, y, wt, .9); else if (u < n * .66) px(x + (y > 56 && i % 3 === 0 ? 1 : 0), y, u < 1.4 ? w1 : k.w2, .95); } y = (S.t * 2.6 + i * .37) % 1; px(x - 1 - y * 2.4, 59 - 2.4 * y * (1 - y) * 4, w1, 1 - y); px(x + 1 + y * 2.4, 59 - 2 * y * (1 - y) * 4, w1, 1 - y); } }
function ice(k, S, V, am) { if (V.ic < .05) return; var c1 = mix(am, '#ffffff', .75), c2 = mix(am, '#a8dcff', .55), i, l; for (i = 0; i < 9; i++) { l = Math.round((1.6 + 3 * hsh(i * 3.7)) * V.ic); if (l > 0) icicle(24 + Math.round(i * 9.4), 53, l, c1, c2); } for (i = 0; i < 5; i++) { l = Math.round((1.4 + 2.6 * hsh(i * 5.1)) * V.ic); if (l > 0) vl([91, 93, 98, 103, 105][i], 37, l, c1); } for (i = 0; i < 4; i++) { l = Math.round((1 + 2 * hsh(i * 6.3)) * V.ic); if (l > 0) vl([43, 46, 50, 53][i], [47, 45, 45, 47][i], l, c1); } for (i = 0; i < 14; i++) { var pi = i % 5, d = S.dro[pi], bx = Math.round(((i * .37) % 1 - .5) * PDS[pi][2] * 1.6), b = PBOT[pi][bx]; if (b === undefined) continue; l = Math.round((2 + 3 * hsh(i * 9.1)) * V.ic); if (l > 0) icicle(d[0] + bx, d[1] + b + Math.round(bx * d[2]), l, c1, c2); } }
/* hailstones that stay where they fell */
var PIL = []; for (var hq = 0; hq < 84; hq++) { var hx = Math.round(hsh(hq * 3.7) < .8 ? 20 + hsh(hq * 5.9) * 86 : hsh(hq * 8.3) * 126), hy = SURF[hx]; if (hx > 32 && hx < 62 && hy < 51) hy = 58; hy = hy > 56 ? 58 + Math.round(hsh(hq * 4.4) * 3.4) : hx > 110 ? 0 : hy + Math.round(hsh(hq * 2.1) * (hx > 66 && hx < 92 ? 7 : 2.4)); if (hy && !(hx > 90 && hx < 107 && hy < 46)) PIL.push([hx, hy, .1 + .88 * hq / 84]); }
function piles(k, S, V, w1, wt) { if (V.gr < .08) return; var c = mix(w1, wt, .4); for (var i = 0; i < PIL.length; i++) { var p = PIL[i], m = IDX[p[1] * W + p[0]]; if (p[2] > V.gr) break; if (m === M.pond || m === M.bark || m === M.glz || m === M.run) continue; rect(p[0], p[1] - 1, 2, 2, w1); px(p[0] + 1, p[1], c); } }
/* the tea bowl answers the weather: rings of rain, splashes of hail */
function bowl(k, S, V) { var a = V.ra + V.sl * .6 + V.ha, i, u; if (a < .1) { u = Math.round(2 * Math.sin(S.t * .6)); hl(116 + u, 48, 3, k.w2, .45); return; } for (i = 0; i < 3; i++) { u = (S.t * 1.6 + i * .37) % 1; px(114 + (i * 3 + Math.floor(S.t * 1.6 + i * .37) * 2) % 9, 47 - 5 * u * (1 - u), k.w1, a * (1 - u * .6)); } u = Math.round(S.t * 5) % 5; hl(115 + u, 48, 2, k.w1, a * .8); if (V.ra > .8 || V.fl > .5) for (i = 47; i < 57; i++) if (((i - S.t * 12) % 7 + 7) % 7 < 3) px(i < 54 ? 111 : 113, i + 1, k.w1, .8); }
/* mist that lies in the little landscape */
function lowMist(S, a, c) { if (a < .02) return; var F = fb, x, y, v, i, o = (S.t * 4.4) | 0; for (y = 41; y < 51; y++) for (x = 19; x < 108; x++) { v = FOGF[((y * 2) & 63) * 256 + ((x + 256000 - o) & 255)]; v = (v - .4) * 3.2; if (v <= 0) continue; v = Math.min(1, v) * a * .85 * smooth01(y, 40, 46); i = (y * W + x) * 3; F[i] += (c[0] - F[i]) * v; F[i + 1] += (c[1] - F[i + 1]) * v; F[i + 2] += (c[2] - F[i + 2]) * v; } }

/* ---- the robin: comes by, sits on the long bough, drinks at the pond; true to size ---- */
var PER = { out: [-14, 12], br: [66, 24], rim: [70, 51] }, BIRD = [['v', 'v', 'n'], ['v', 'v', 'n'], ['n', 'n', 'n'], ['v', 'b', 'n'], ['b', 'b', 'n'], ['f', 'f', 'n'], ['n', 'n', 'n'], ['n', 'n', 'n'], ['n', 'n', 'n'], ['f', 'f', 'n'], ['b', 'b', 'n'], ['n', 'n', 'n']];
function robinStep(S, dt, m) {
  var r = S.r, u = S.t % 34, want; r.tt += dt; want = m === 'n' ? 'out' : m === 'v' ? (u < 12 ? 'br' : u < 21 ? 'rim' : u < 28 ? 'br' : 'out') : m === 'b' ? (u < 26 ? 'br' : 'out') : 'br'; if (want === 'out' && r.at === 'rim') want = 'br';
  if (r.fly >= 0) { r.fly += dt / r.fd; if (r.fly >= 1) { r.fly = -1; r.at = r.to; r.tt = 0; r.x = PER[r.at][0]; } return; }
  if (r.at !== want && r.tt > .8) { if (want === 'out' && r.f > 0 || want === 'rim' && r.f < 0) { face(r, -r.f, dt); return; } r.pre += dt; if (r.pre < .45) return; var a = PER[r.at], b = PER[want]; r.pre = 0; r.to = want; r.fly = 0; r.fd = Math.max(1, Math.hypot(a[0] - b[0], a[1] - b[1]) / 30); r.tn = 0; r.f = b[0] > a[0] ? 1 : -1; return; }
  r.pre = 0; face(r, r.at === 'rim' || r.tt % 9 < 5 ? -1 : 1, dt);
}
function robin(k, S, mode) {
  var r = S.r, x, y, f = r.tn > .7 ? -r.f : r.f, i, c = k.rob, w; if (r.at === 'out' && r.fly < 0) return;
  if (r.fly >= 0) { var a = PER[r.at], b = PER[r.to], e = smooth01(r.fly, 0, 1), up = Math.sin(S.t * TAU * 2.6) > 0; x = lerp(a[0], b[0], e); y = lerp(a[1], b[1], e) - Math.sin(r.fly * PI) * (r.at === 'out' || r.to === 'out' ? -7 : 2); bod(k, ROB.s, c, x - 7, y - 9, f); x = Math.round(x) - (f > 0 ? 0 : 1); y = Math.round(y); for (i = 0; i < 5; i++) { w = 5 - i; if (up) hl(x - f * i - (f > 0 ? w - 1 : 0), y - 6 - i, w, i < 2 ? c.c : c.d); else hl(x - f * i * .6 - (f > 0 ? w - 1 : 0), y - 4 + i, w, i < 2 ? c.c : c.d); } return; }
  var dip = r.at === 'rim' && r.tt % 3 > 1.6 && r.tt % 3 < 2.3, rows = r.tn > .25 && r.tn <= .7 ? ROB.f : dip || mode === 'f' ? ROB.h : ROB.s, bb = r.at === 'br' ? S.dro[0] ? Math.round((S.dro[0][1] - PDS[0][1]) * .5) : 0 : 0; x = Math.round(r.x); y = PER[r.at][1] + bb + (r.pre > .15 ? 1 : 0); bod(k, rows, c, x - (rows === ROB.f ? 5 : 7), y - 9, f); if (r.at === 'br' && mode !== 'f' && r.tt % 5 < 1.6 && rows === ROB.s && r.tt * 3 % 1 > .5) px(x + 6 * f, y - 5, c.b); px(x - 1, y, c.b); px(x + 1, y, c.b);
}

T1[11][0] = C('#3c4c78').slice(); T2[11][0] = C('#98aeac').slice(); SUN[11][0] = C('#98a078').slice();
W3.add({ id: 'bonsai', name: 'Bonsai', how: 'An old pine grips a rock in a blue tray, with a hut, waterfall, pond, red bridge and bamboo tipper at its foot and a tea bowl beside it: gusts shower needles into the pond, rain floods the tray, hail heaps on the moss, snow slides off the pads, lanterns light at dusk',
  ev: [],
  draw: function (c, o) {
    var k = wk(c, o), S = c.st.bons, dt = k.dt, i, j, y, q, a, b, p, now = PG.indexOf(o.page), ph = o.tod === 'dusk' ? 1 : o.tod === 'night' ? 2 : 0, fresh = !S;
    if (now < 0) now = k.storm ? 11 : k.snow ? 9 : k.rain ? 5 : o.wind >= 18 ? 2 : k.cloudy ? 3 : 0;
    var bm = BIRD[now][ph];
    if (!S) { S = c.st.bons = { sd: 4711, t: 0, w: new Float64Array(12), w1: new Float64Array(12), ev: ph + 1e-9, r0: {}, V: {}, P: [], gt: 1, fx: 40, lights: [], now: now, sn: 30, wet: 0, rb: -1, fz: 3, bn: 0, dro: [], lv: [], nd: [], nw: 0, lo: 0, sg: 0, orb: ORBV[now][ph] + 1e-9, lm: LMP[now][ph] + 1e-9, dp: 0, sh: 3, ge: 99, gn: 7, gu: 0, lf: null, r: { at: bm === 'n' ? 'out' : 'br', to: 'br', x: bm === 'n' ? -14 : 66, f: -1, tn: 0, fly: -1, fd: 1, tt: 0, pre: 0 } }; S.w[now] = S.w1[now] = 1; LK.forEach(function (q) { S.r0[q] = { v: LV[q][now], h: 0, d: LV[q][now] + 1e-9, g: LV[q][now] }; });
      for (i = 0; i < 34; i++) S.nd.push({ on: 0, x: 1e-9, y: 1e-9, s: 1e-9, v: 1e-9, e: 1e-9 }); for (i = 0; i < 7; i++) S.lv.push({ on: now === 2 || now === 11 ? 1 : 0, x: 10 + i * 19, b: i, w: 0, v: 22 + i * 2, h: i === 1 ? 36 : i === 3 ? 33 : i & 1 ? 60 : 47 }); }
    /* ---- clocks and levels ---- */
    S.t += dt; S.lights = []; if (now !== S.now) { if (S.wet > 6 && (now === 0 || now === 1)) S.rb = 0; S.now = now; S.sn = 0; } S.sn += dt; S.wet = now >= 5 && now <= 8 ? S.wet + dt : now === 0 || now === 1 ? 0 : Math.max(0, S.wet - dt);
    var V = S.V, LVL = LK.length, n, r, tg, T0; for (i = 0; i < LVL; i++) { n = LK[i]; r = S.r0[n]; tg = LV[n][now]; T0 = LT[n]; if (Math.abs(tg - r.v) > .001) { r.h += dt; if (r.h > (tg > r.v ? T0[0] : T0[0] * .35)) r.v = tg > r.v ? Math.min(tg, r.v + dt / T0[1]) : Math.max(tg, r.v - dt / T0[2]); } else r.h = 0; if (r.g !== tg) { r.g = tg; r.h = 0; } r.d += (r.v - r.d) * (1 - Math.exp(-dt * 1.6)); V[n] = r.d; }
    var q1 = 1 - Math.exp(-dt * .45), w = S.w; for (i = 0; i < 12; i++) { S.w1[i] += ((i === now ? 1 : 0) - S.w1[i]) * q1; w[i] += (S.w1[i] - w[i]) * q1; }
    S.ev = S.ev < ph ? Math.min(ph, S.ev + dt / 9) : Math.max(ph, S.ev - dt / 9); var dk = smooth01(S.ev, 0, 1) - smooth01(S.ev, 1, 2), nt = smooth01(S.ev, 1, 2), dy = 1 - dk - nt; S.orb += (ORBV[now][ph] - S.orb) * (1 - Math.exp(-dt * .5)); S.lm += (LMP[now][ph] - S.lm) * (1 - Math.exp(-dt * .5));
    S.gt += dt; S.fx = (S.fx + dt * 3.2) % 256; S.sg += dt * (.8 + 1.5 * V.wi);
    /* now and then one gust runs through the calm: the pads bow in turn and let go a shower of needles */
    S.gn -= dt; if (S.gn < 0) { S.gn = 19; if (V.wi < .4 && V.sc < .2 && V.ic < .3) S.ge = 0; } S.ge += dt; S.gu = S.ge < 3.6 ? Math.pow(Math.sin(S.ge / 3.6 * PI), 2) : 0;
    function T(tb) { var r = 1e-7, g = 1e-7, b = 1e-7, i, v, z; for (i = 0; i < 12; i++) { v = w[i]; if (v < .002) continue; z = tb[i]; r += v * (z[0][0] * dy + z[1][0] * dk + z[2][0] * nt); g += v * (z[0][1] * dy + z[1][1] * dk + z[2][1] * nt); b += v * (z[0][2] * dy + z[1][2] * dk + z[2][2] * nt); } return [r, g, b]; }
    var s1 = T(T1), s2 = T(T2), s3 = T(T3), am = T(AMB), su = T(SUN);
    /* soft far lightning: a glow that swells in the cloud every 6 to 8 s */
    S.fz += dt; if ((now === 10 && V.c10 > .8 || now === 11 && V.c11 > .8) && S.fz > (now === 10 ? 6.5 : 8)) { S.fz = 0; S.bn++; } var fl = S.fz < 3 ? smooth01(S.fz, 0, .35) * (S.fz < .35 ? 1 : Math.exp(-(S.fz - .35) * 1.7)) : 0; var sf = S.sfr || (S.sfr = STORMF.make({ id: 'bonsai', x0: 0, x1: 128, y1: 38, top: 1, base: 27, ground: 36, free: [8, 58], light: 1, from: -1, size: 'medium', designs: 'A' })); STORMF.step(sf, V.c10, S.t); if (now === 10) fl = sf.flash; else fl = Math.max(fl, sf.flash); if (fl > .01) am = mix(am, [226, 214, 255], fl * .3);
    FLA = now === 10 ? fl : fl * .5; k.dark = nt + dk * .5; k.sunC = mix(su, '#ffffff', .15); k.rim = clamp((dk * 1.1 + nt * .85) * (su[0] + su[1] + su[2] > 330 ? .75 : .3), 0, .8); k.rimS = dk > nt || fl > .1 && now === 10 ? -1 : 1; if (fl > .05) { k.rim = Math.max(k.rim, fl * .8); k.sunC = mix(k.sunC, '#fff4ff', fl); }
    ramps(MT, am, su, s3, V, S);
    for (y = 0; y < 47; y++) { q = y / 38; a = q < .5 ? mix(s1, s2, q * 2) : mix(s2, s3, Math.min(1, q * 2 - 1)); for (i = 0; i < 16; i++) { b = (y * 16 + i) * 3; j = (i - 8) / 8; p = j > 0 ? mix(a, s3, j * .5) : mix(a, s1, -j * .45); SKR[b] = p[0]; SKR[b + 1] = p[1]; SKR[b + 2] = p[2]; } }
    k.t = S.t; paintSky(clamp(V.ov + .12, 0, 1)); stars(k, S, nt * (1 - clamp(V.ov + V.fo + V.c11 + V.c10 * .4 + V.c7 * .4, 0, 1))); orbs(S, su);
    var cr = function (lo, md, hi) { var r = [], i; for (i = 0; i < 16; i++) r.push.apply(r, i < 8 ? mix(lo, md, i / 7.5) : mix(md, hi, (i - 8) / 7)); return r; }, wh = mix(mix('#ffffff', su, .25 + .5 * dk), am, nt * .45), dkc = Math.round((dk * .9 + nt * .5) * 256);
    S.lo += dt; clouds(S, V, cr, s1, s2, s3, wh, am, su, dkc, dk, nt, fl);
    if (S.rb >= 0) { S.rb += dt; if (now > 1) S.rb = Math.max(S.rb, 86); q = smooth01(S.rb, 6, 13) * (1 - smooth01(S.rb, 84, 94)) * dy; if (S.rb > 95) S.rb = -1; else if (q > .01) bow(q * .6); }
    paintMap(S, Math.round(dk * 256), Math.round(nt * 256), Math.max(V.sc, V.gr * .27), V.ss);
    dapple(S, (w[0] + w[1] * .8 + w[2] + w[10] * .4 + w[7] * .5) * (dy + dk * .7 + nt * .5), su);
    var cw1 = mix(am, '#ffffff', .72), wt = mulc([120, 190, 232], am, su, .35), wl = mix(wt, s3, .55), MU = function (h) { return mulc(C(h), am, su, .42); }; k.w1 = cw1; k.w2 = mix(cw1, wt, .45); k.wt = wt; k.wd = MU('#a86858'); k.stC = MU('#c8d0e8'); k.nd = MU('#38a070'); k.bam = MU('#dcec90'); k.bamM = MU('#a4c468'); k.bamD = MU('#688c50'); k.rob = {}; for (q in ROB.p) k.rob[q] = mulc(ROB.p[q], am, su, .42); S.lf = [{ a: MU('#ff9038'), b: MU('#e05040') }, { a: MU('#ffd040'), b: MU('#f0a040') }, { a: MU('#f05848'), b: MU('#c03858') }];
    if (V.fo > .02) paintFog(S, V.fo * 1.4, mix(s3, s2, .3));
    if (V.c1 > .02) patchSun(S, V.c1 * (dy * .34 + dk * .3 + nt * .26), 66 + 46 * Math.sin(S.t * .3));
    wisp(S, V, 8, 39, mix(s3, '#ffffff', .4), clamp(S.lm * .7 + V.sc * .4 + .25, 0, .9), 2, 13, .12);
    lamps(k, S, V, am, su, nt); pond(k, S, V, wt, wl, cw1); flood(k, S, V, wt, wl, cw1); falls(k, S, V, gust(S, 62)); tipper(k, S, V); lowMist(S, V.fo + .3 * w[3] * nt, mix(s3, '#ffffff', .15));
    tree(k, S, V, am, su, dk, nt); robinStep(S, dt, bm); robin(k, S, bm);
    bowl(k, S, V); wisp(S, V, 118, 46, mix(s3, '#ffffff', .75), .8 * (1 - .5 * V.ra) * (1 - .6 * V.fl), 3, 17, .17);
    leaves(k, S, V, S.lv, now); needles(k, S, V); drips(k, S, V, cw1); spill(k, S, V, cw1, wt); ice(k, S, V, am);
    if (fresh) for (i = 0; i < 90; i++) fallStep(S, V, .05); fallStep(S, V, dt); piles(k, S, V, cw1, wt); drawFall(S, V, cw1, k.w2);
    for (i = 0; i < S.lights.length; i++) { p = S.lights[i]; lampLight(S, p[0], p[1], p[2], p[3], [1, .66, .26]); }
  } });
