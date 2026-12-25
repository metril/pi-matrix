/* River Delta, twelve weathers, nobody about. One fixed place painted once into maps: from a high bluff under a great leaning fig the channels part and meet again
   between reed beds and sandbars, all the way to the surf. Every point of the plain knows the height at which it drowns, so the tide truly fills and empties the
   channels and a flood climbs the reeds; every wet point knows its way to the sea, so the water, the bore and the evening mist run along the channels.
   s.wt weather weights, s.hw hour weights, s.g slow ground, s.tp tide, s.bore, s.br the breach, s.fl the flamingos, s.ba the boat. */
var WX = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
/* materials, five shades dark to light; l wet, y dry, m silt, c cold, g storm */
var MT = [null,
  { d: ['#90b0b8', '#a0c0bc', '#b0ccc0', '#c4d8c8', '#d8e4d4'] },                                              /* 1 far dunes */
  { d: ['#f0f0ec', '#ffffff', '#ffffff', '#ffffff', '#ffffff'] },                                              /* 2 lighthouse */
  { d: ['#dcae94', '#ecc4a0', '#f6d6b0', '#fce6c6', '#fff2dc'], l: ['#c0988c', '#d0ac9c', '#dcbca8', '#e8ccb8', '#f0dac8'] },  /* 3 dry sand */
  { d: ['#ccaca0', '#dcbca4', '#e8ccb0', '#f0dcc4', '#f8ecdc'], l: ['#b09c9c', '#c0aca8', '#d0bcb0', '#dcccc0', '#e8dcd4'] },  /* 4 wet sand */
  { d: ['#3ca468', '#54b870', '#74cc74', '#9ce080', '#c8f09c'], l: ['#34946c', '#48a870', '#64bc78', '#88d088', '#b4e4a4'], y: ['#a0b46c', '#b4c478', '#ccd488', '#e4e29c', '#f6f0bc'], c: ['#7ca89c', '#90b8a4', '#a8c8ac', '#c4d8b8', '#e0e8cc'] },  /* 5 the tops of the reed beds */
  { d: ['#58ac58', '#70c05c', '#8ccc64', '#b0dc78', '#d0ec98'], l: ['#409c60', '#54b068', '#6cc070', '#8cd080', '#b0e09c'], y: ['#a8b868', '#bcc878', '#d0d488', '#e4e29c', '#f2eebc'] },  /* 6 near bank */
  { d: ['#2c7c70', '#3c9474', '#54ac74', '#74c478', '#a4dc88'], l: ['#286c6c', '#348070', '#489874', '#64b07c', '#90cc90'], y: ['#8c9868', '#a4ac70', '#bcc07c', '#d4d48c', '#ece8ac'], c: ['#648c90', '#789c98', '#90b0a0', '#acc4ac', '#d0dcc0'] },  /* 7 their standing face */
  { d: ['#306470', '#3c7874', '#4c9074', '#68ac78', '#a4d490'], l: ['#38686c', '#447c70', '#589478', '#74ac80', '#a0c890'], c: ['#64848c', '#789898', '#90aca4', '#a8c0ac', '#ccd8bc'] },  /* 8 trees on the islands */
  { d: ['#3c4478', '#444c80', '#505c8c', '#5c6c98', '#6c7ca4'] },                                              /* 9 inside */
  { d: ['#a4bce4', '#bcd0f0', '#d4e2f8', '#e8f2ff', '#ffffff'] },                                              /* 10 snow */
  { d: ['#8ca4bc', '#a0b6ca', '#b4c8d8', '#c8dae6', '#e2eef4'] },                                              /* 11 slush */
  { d: ['#8cbcd8', '#a4d0e4', '#bce2f0', '#d8f2fa', '#ffffff'] },                                              /* 12 ice, puddles */
  { d: ['#745878', '#8c6c84', '#a88494', '#c4a0a4', '#dcbcb8'] },                                              /* 13 stilts, deck */
  { d: ['#0c94a4', '#1cacb0', '#38c4b8', '#74dcc4', '#b8f0d8'], m: ['#ac8888', '#c09c98', '#d4b0a8', '#e4c6bc', '#f4dfd6'], c: ['#1c6494', '#2c7ca8', '#4898bc', '#78b8d0', '#b0dce8'], g: ['#407480', '#548c90', '#70a4a0', '#94bcb4', '#c4dcd0'] },  /* 14 turquoise channel */
  { d: ['#3ca490', '#54b498', '#74c8a4', '#a0dcb8', '#d8f4d4'], m: ['#bc8c84', '#cc9c90', '#dcb0a0', '#e8c8b8', '#f6e4da'], c: ['#4884a8', '#5c98b4', '#7cb0c4', '#a4ccd8', '#d4e8f0'], g: ['#58847c', '#6c988c', '#84ac9c', '#a4c4b0', '#d0e0d0'] },  /* 15 jade, the broad water at our feet */
  { d: ['#78ccb4', '#98dcc0', '#b4e8cc', '#d0f2da', '#ecfcec'], m: ['#c8a494', '#d4b4a0', '#e0c4b0', '#ecd6c4', '#f6e8dc'], c: ['#5c9cbc', '#7cb4cc', '#9cccdc', '#bce0ea', '#dcf2f6'], g: ['#7ca0a0', '#90b0ac', '#a4c0b8', '#bccec4', '#d4e0d4'] },  /* 16 shallows */
  { d: ['#1c7cb8', '#2c94c4', '#48accc', '#74c8d4', '#b4e8e4'], m: ['#8c9498', '#a0a4a0', '#b4b4a8', '#c8c4b4', '#dcd8cc'], c: ['#20588c', '#306c9c', '#4884b0', '#74a8c8', '#b0d4e4'], g: ['#3c6474', '#4c7884', '#649094', '#8cb0ac', '#c4dcd4'] },  /* 17 open sea */
  { d: ['#a0dce8', '#c0ecf0', '#dcf8f8', '#f2fffc', '#ffffff'], m: ['#dcd4cc', '#e8e0d8', '#f4f0ec', '#ffffff', '#ffffff'] },    /* 18 foam */
  { d: ['#2c94cc', '#44acd8', '#68c4e0', '#94dce8', '#d0f4f4'], m: ['#a89498', '#b8a4a0', '#c8b4ac', '#d8c8bc', '#ece0d4'], c: ['#2c6ca4', '#3c80b4', '#5c9cc4', '#8cbcd8', '#c0dcec'], g: ['#446c84', '#587f90', '#7494a0', '#98b4b4', '#c8dcd8'] },  /* 19 azure, the lower channels */
  { d: ['#7c987c', '#98ac84', '#b4c094', '#d0d4ac', '#f0eed4'], m: ['#b48478', '#c49488', '#d4a898', '#e4c0b0', '#f4dcd0'], c: ['#7c8ca4', '#90a0b0', '#a8b4bc', '#c0ccd0', '#e0e8ec'], g: ['#78848c', '#8c969a', '#a0aaa8', '#bcc4bc', '#d8e0d4'] }];  /* 20 tea from the side creek */
MT.forEach(function (m) { if (m) for (var q in m) m[q] = m[q].map(function (h) { return C(h).map(function (v) { return v + 1e-7; }); }); });
var NM = MT.length;
/* lv height of the water, fo foam, mu silt, co cold water, gr grey water, bl wind, su sun or moon showing, lu wet, dr dry, oc streaked overcast, ms storm mass, lc low torn
   cloud, fg fog, hz haze, sh moving shade, th far thundercloud, rn rain, hl hail, st sleet, fk flakes, sn snow, ha lying hail, sl slush, pd puddles, ld dim, ic ice, sg surge */
var NUM = {
  clear: { lv: 0.52, fo: 0.3, su: 1 },
  partly: { lv: 0.56, fo: 0.3, su: 0.85, sh: 1, bl: 0.1, lu: 0.2 },
  windy: { lv: 0.36, fo: 0.8, su: 1, bl: 1, dr: 0.45 },
  cloudy: { lv: 0.3, fo: 0.2, oc: 0.85, co: 0.2, lu: 0.2 },
  fog: { lv: 0.48, fo: 0.12, fg: 1, lu: 0.3, co: 0.15 },
  rain: { lv: 0.68, fo: 0.35, oc: 1, hz: 0.16, rn: 0.5, lu: 0.8, mu: 0.42, pd: 0.55, wt: 0.7 },
  downpour: { lv: 1.13, fo: 0.7, oc: 0.4, lc: 1, hz: 0.34, rn: 1, lu: 1, mu: 1, pd: 1, wt: 1 },
  hail: { lv: 0.5, fo: 0.35, oc: 0.4, su: 0.3, hl: 1, ha: 1, bl: 0.12, co: 0.3 },
  sleet: { lv: 0.58, fo: 0.3, oc: 1, st: 1, sl: 0.62, hz: 0.25, bl: 0.16, co: 0.6, gr: 0.7, pd: 0.8, wt: 0.6, ic: 0.35, lu: 0.6 },
  snow: { lv: 0.44, fo: 0.15, oc: 0.3, fk: 1, sn: 0.52, hz: 0.1, su: 0.3, co: 0.8, ic: 0.2, lu: 0.4 },
  lightning: { lv: 0.34, fo: 0.08, th: 1, dr: 0.9, su: 0.25 },
  storm: { lv: 0.9, fo: 0.9, bl: 1.25, ms: 1, rn: 0.75, lu: 0.9, gr: 1, pd: 0.8, hz: 0.12, ld: 0.2, wt: 1, sg: 1 }
};
var KEYS = ['lv', 'fo', 'mu', 'co', 'gr', 'bl', 'su', 'lu', 'dr', 'oc', 'ms', 'lc', 'fg', 'hz', 'sh', 'th', 'rn', 'hl', 'st', 'fk', 'sn', 'ha', 'sl', 'pd', 'ld', 'wt', 'ic', 'sg'];
/* light by day, dusk, night: sky top, middle, foot | shade | light | air | cloud dark, cloud lit. The sun goes down into the sea; every channel mirrors the sky. */
var LT = {
  clear: ['2c90e0 78c8f4 e0f6ea a8c0e4 fffae4 dcf0f0 a8c4e8 ffffff', '14587c 5cb0a0 ffe07c 4c7c98 ffd890 d8d0a0 40708c ffd08c', '0a1a48 184484 4090c0 34609c d4eeff 5084b4 1c3c70 6898cc'],
  partly: ['2080d4 5cb4f0 c4e8f4 98b4e4 fff8dc d0e8f0 98b0dc ffffff', '3c4c98 9c88bc ffb890 6470ac ffc4a0 d0a8b0 5c5c9c ffb098', '181c58 343c94 6c84cc 4c5cac dce0ff 6c7cbc 303880 9ca8e4'],
  windy: ['1070c8 40a4ec b0e4f4 9cc0ec fffee8 d0ecf4 a4c8f0 ffffff', '6c3060 dc7070 ffd078 805c88 ffd490 dca088 6c3454 ffa468', '04283c 0c5468 40a098 2c6878 b8f4e8 409088 14485c 78bcb8'],
  cloudy: ['a8b4c0 bcc8cc dce4dc bcc8d4 f2f4ea d4dcd8 98a8b8 e8ece8', '5c6874 90989c e4cca0 74808c ecd8b4 b4b0a4 545c6c bcb8a8', '1c2840 3c4c64 88a0ac 4c6088 dceefc 7088a0 24304c 7088a0'],
  fog: ['d4dad4 e0e4dc eeece0 ccd6d4 fffaec e6e8e0 ccd4d0 f6f4ec', 'a090a8 d4acac ffd8ac 9088a8 ffdcb0 e8c0ac a8a0b0 fcdcbc', '30486c 5c7c9c a4c4d8 28486c e8f8ff 7c9cbc 40587c 98b4d0'],
  rain: ['7088ac 8ca4bc b0c8cc a4b8cc d8e4e8 b4c8cc 607898 a8bccc', '2c4468 507ca0 a4ccd0 5074a0 c8e4e8 80a8b8 2c4468 7898b4', '0a1838 1c4074 60a0c4 284c80 c4f0ff 5488b0 0c2048 4878a8'],
  downpour: ['646880 80849c a8a8a8 a4a4b8 dcd0c8 b0aaa8 545870 9898a4', '382848 7c5064 f0ac84 6c5468 ffd0ac b08080 342440 94706c', '181430 302c50 5c5480 4c4870 b0a8d4 60588c 1c1838 4c486c'],
  hail: ['3084c4 80c8e4 e4f8e8 a4c8e4 fbfff4 d8f0ec 5094c0 f0fcf8', '185060 50988c f4e4a0 4c8c90 fcecb0 bcccac 205460 c4d4a8', '0c3450 1c607c 68b8c4 34809c d0f8ff 64a4b8 145064 70b0c0'],
  sleet: ['8890a4 9ca8b4 b8c4c4 a8b0c0 d0d8dc b4bec4 747c90 b4bcc4', '48506c 747c94 c4b8b8 6c7494 d0c4c8 9898a8 3c4460 9094a8', '18203c 304060 7c90a4 44547c d4e4f4 6c84a0 1a2238 586c88'],
  snow: ['98b8e4 bcd4f0 e8f0f8 bccef0 ffffff e0eaf8 acc4e4 fcfcff', '5070b0 a4b0dc ffd4c0 8498d4 ffdccc d0c4dc 7088c4 fcccc4', '182c6c 2c5498 6094d0 4870bc e0f0ff 709ccc 305098 90b4e8'],
  lightning: ['4890e4 98c8f8 fff2cc a8bcec fff6dc dce4f0 7c94d4 fff4ec', '2c3870 80689c ffb488 5c5490 ffcca0 c49098 34306c e498a0', '10143c 28306c 6474b0 404c8c c4c0fc 60609c 18184c 5058a4'],
  storm: ['3c5464 6c8890 f0eab4 7090a0 ccdcd0 8ca8ac 304854 6c888c', '1c2834 4c5058 e0944c 486c8c f8c490 747c8c 1c2430 5c6070', '081420 183444 50847c 305064 a8dce0 486c74 0c1824 30505c']
};
for (var q0 in LT) LT[q0] = LT[q0].map(function (l) { return l.split(' ').map(function (h) { return C('#' + h); }); });

/* ---- the place ---- */
var G = null, HY = 22, Y0 = 13, SUNX = 44, MOONX = 72;
function lat(x, y, a, b, sd) { var xi = Math.floor(x), yi = Math.floor(y), u = x - xi, v = y - yi, x1 = (xi + 1) % a, y1 = (yi + 1) % b; xi %= a; yi %= b; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); var p = hsh(xi + yi * 57 + sd), q = hsh(x1 + yi * 57 + sd), r = hsh(xi + y1 * 57 + sd), s = hsh(x1 + y1 * 57 + sd); return p + (q - p) * u + (r - p) * v + (p - q - r + s) * u * v; }
function tile(a, b, sd, w) { var N = new Float32Array(256 * 64), x, y; for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) N[y * 256 + x] = lat(x / 256 * a, y / 64 * b, a, b, sd) * w[0] + lat(x / 128 * a, y / 32 * b, a * 2, b * 2, sd + 9) * w[1] + lat(x / 64 * a, y / 16 * b, a * 4, b * 4, sd + 23) * w[2]; return N; }
function sm_(N, x, y) { var xi = Math.floor(x), yi = Math.floor(y), u = x - xi, v = y - yi, a = (yi & 63) << 8, b = (yi + 1 & 63) << 8, z = xi + 1 & 255; xi &= 255; return (N[a + xi] * (1 - u) + N[a + z] * u) * (1 - v) + (N[b + xi] * (1 - u) + N[b + z] * u) * v; }
/* channels from here to the sea: x, y, half width; j the channel each one leaves */
var CHN = [
  { p: [[24, 86, 44], [28, 73, 28], [40, 61, 14], [58, 53, 9], [77, 47.6, 7], [83, 43, 5], [68, 39.4, 4.4], [48, 36.6, 4], [43, 33.8, 3.8], [55, 31.4, 5], [64, 28, 15]] },
  { j: 0, p: [[34, 68, 14], [15, 56.6, 8], [5, 49.8, 5], [2, 43.6, 4], [17, 39.8, 3.4], [25, 36.6, 3], [12, 33.6, 3], [9, 31, 5], [18, 28, 14]] },
  { j: 0, p: [[82, 44, 5], [100, 42, 3.8], [117, 39.2, 3.6], [109, 35.8, 3.2], [94, 33.2, 3.2], [100, 30.8, 5.4], [106, 28, 14]] },
  { j: 1, p: [[23, 38, 2.4], [34, 37.4, 2.2], [47, 36.2, 2.8]] },
  { j: 0, p: [[76, 40.6, 3], [89, 37.6, 2.4], [101, 34.6, 2.8]] },
  { j: 0, p: [[50, 54, 3.4], [43, 49.4, 2.6], [47, 45, 2.2], [42, 41, 2.2], [45, 37, 3]] },
  { e: 0, p: [[96, 76, 17], [84, 63, 14], [74, 56.6, 10], [64, 52, 6]] }];
/* sandbars: middle, half width, half depth, height; the first is the spit the river breaks through */
var BARS = [[60, 53.6, 15, 1.9, 0.64], [22, 47.6, 6, 1, 0.6], [58, 37.4, 8, 0.7, 0.6], [72, 29.6, 10, 0.6, 0.55], [28, 29.8, 9, 0.6, 0.55], [100, 42.6, 5, 0.6, 0.58], [48, 32.8, 5, 0.5, 0.56]];
/* the bluff we stand on: its brink, falling to the left */
function brink(x) { return x < 91 ? 99 : 64.6 - 14.5 * Math.pow((x - 91) / 37, 0.62) + 0.7 * Math.sin(x * 0.42) + 0.5 * Math.sin(x * 0.9 + 1); }
/* clumps of trees on the high ground of the islands, drawn by hand: 0 dark .. 4 lit, t trunk */
var TRE = [['...344....', '.2344433..', '2233433332', '.11222211.', '...tt.t...'], ['....44.....', '..34443.44.', '.2334333443', '12222322332', '.1112211121', '...t.t..t..'], ['..44...', '234433.', '1223221', '..t.t..'], ['.344', '2332', '.t..'], ['.34.43', '233322', '.1t.1t'], ['....33444....', '.2334444433..', '1223334433322', '..1122.2211..', '....t..t.....', '.....tt......', '.....t.......', '.....t.......'], ['..344....', '.2344432.', '122332221', '..11.t1..', '...t.t...', '....t....', '....t....'], ['...344..', '.2333432', '1122.221', '...t.t..', '....t...', '....t...']];
var TRP = [[5, 15, 41], [7, 32, 40], [6, 51, 40.6], [3, 32, 34], [4, 78, 35], [3, 5, 37], [2, 102, 38.6], [4, 118, 34], [3, 86, 31.6], [2, 98, 47]];
function build() {
  var f = function (v) { var a = new Float32Array(NP); if (v !== undefined) a.fill(v); return a; }, x, y, i, n, m, v, z, a, b, d, j, q, c, w, p, best, bw, sc, asp, nz, n2, SMP = [], HX = 78, gfl, gvh, gsf, gst, L0, L1, L2, sn, fl, hi;
  G = { m: new Uint8Array(NP), sh: new Uint8Array(NP), z: f(1), sn: f(9), ha: f(9), sl: f(9), fl: f(9), fb: null, pd: f(9), hi: f(), L: [f(), f(), f()], nb: tile(16, 8, 3, [0.55, 0.29, 0.16]), st: tile(5, 12, 71, [0.55, 0.29, 0.16]), wn: tile(32, 16, 31, [0.7, 0.3, 0]), tx: f(), ty: f(), lr: f(), da: f(1), zo: f(), sea: f(), rv: [], bed: [], wm: new Uint8Array(NP), p1: f(), p2: f(), p3: f(), tips: [], blades: [], brk: [] };
  CHN.forEach(function (c) { var s = [], L = 0, x0, y0, u, i, a, b, o, d, off = 0; for (i = 0; i < c.p.length - 1; i++) { var A = c.p[Math.max(0, i - 1)], B = c.p[i], D = c.p[i + 1], E = c.p[Math.min(c.p.length - 1, i + 2)]; for (u = 0; u < 1; u += 0.04) { o = [0, 1, 2].map(function (h) { return 0.5 * (2 * B[h] + (D[h] - A[h]) * u + (2 * A[h] - 5 * B[h] + 4 * D[h] - E[h]) * u * u + (3 * B[h] - A[h] - 3 * D[h] + E[h]) * u * u * u); }); if (s.length) { d = Math.max(0, (o[1] - 20) / 38); L += Math.sqrt((o[0] - x0) * (o[0] - x0) + (o[1] - y0) * (o[1] - y0) * 4) / (0.35 + 0.65 * d); } x0 = o[0]; y0 = o[1]; s.push([x0, y0, Math.max(1, o[2]), L]); } }
    if (c.j !== undefined) { d = 1e9; SMP[c.j].forEach(function (q) { a = (q[0] - s[0][0]); b = (q[1] - s[0][1]) * 2; if (a * a + b * b < d) { d = a * a + b * b; off = q[3]; } }); s.forEach(function (q) { q[3] += off; }); } if (c.e !== undefined) { d = 1e9; o = s[s.length - 1]; SMP[c.e].forEach(function (q) { a = (q[0] - o[0]); b = (q[1] - o[1]) * 2; if (a * a + b * b < d) { d = a * a + b * b; off = q[3]; } }); L = o[3]; s.forEach(function (q) { q[3] += off - L; }); } SMP.push(s); });
  /* first the bare ground, some way below the picture's edge too, so that reeds standing there show their tops */
  gfl = new Float32Array(W * HX); gvh = new Float32Array(W * HX); gsf = new Float32Array(W * HX); gst = new Float32Array(W * HX);
  for (y = HY; y < HX; y++) for (x = 0; x < W; x++) {
    i = y * W + x; sc = Math.max(0.1, (y - 20) / 38); asp = 1 / (0.36 + 0.64 * sc); var sm = 1e-9, sf = 0, st = 0; best = 99; bw = 1;
    for (n = 0; n < SMP.length; n++) { var bd = 1e9, bi = null, bt = 0; p = SMP[n]; for (j = 0; j < p.length; j++) { q = p[j]; a = x - q[0]; b = (y - q[1]) * asp; d = (a * a + b * b) / (q[2] * q[2]); if (d < bd) { bd = d; bi = q; bt = j; } } d = Math.sqrt(bd); q = p[Math.min(p.length - 1, bt + 1)]; b = p[Math.max(0, bt - 1)]; c = ((q[0] - b[0]) * (y - bi[1]) * asp - (q[1] - b[1]) * asp * (x - bi[0])) > 0 ? 1 : -1; w = Math.exp(-d * 5); sm += w; sf += w * bi[3]; st += w * c * d * bi[2] / Math.pow(sc, 0.35); if (d < best) { best = d; bw = bi[2]; } }
    sf /= sm; st /= sm; nz = wnoise(x * 0.13 / (0.4 + 0.6 * sc) + 3, y * 0.42) - 0.5; n2 = wnoise(x * 0.4, y * 0.8 + 7) - 0.5; best += nz * 0.13;
    fl = best < 1 ? 0.06 + 0.44 * Math.pow(Math.max(0, best), 2.2) : 0.5 + (best - 1) * bw * 0.085 / (0.25 + 0.75 * sc) + nz * 0.12;
    for (n = 0; n < BARS.length; n++) { q = BARS[n]; a = (x - q[0]) / q[2]; b = (y - q[1] + (n ? 0 : (x - 60) * 0.06)) / q[3]; d = 1 - (a * a + b * b) + nz * 0.5; if (d > 0) fl = Math.max(fl, Math.min(q[4], 0.24 + d * 1.0)); }
    a = y < 28 ? 1 : clamp((29.6 + nz * 2 - y) / 1.6, 0, 1); if (y < HY + 6) fl = 0.1; else fl = fl * (1 - a) + 0.1 * a;
    fl -= 0.7 * smooth01(y, 54.5, 59) * (1 - smooth01(x, 78, 90)); if (fl < 0.12 && best < 9) fl = Math.max(fl, 0.1);
    gfl[i] = Math.min(1.5, fl); gsf[i] = sf; gst[i] = st; if (fl > 0.72 && a < 0.3) gvh[i] = (0.7 + 6.6 * Math.pow(clamp(sc - 0.1, 0, 1), 1.25)) * clamp(0.22 + (fl - 0.72) * 1.7, 0, 1.12) * (0.72 + 0.5 * wnoise(x * 0.16 + 2, y * 0.2)) * (0.92 + 0.16 * hsh(x * 3.7 + (y >> 2)));
  }
  for (y = Y0; y < H; y++) for (x = 0; x < W; x++) {
    i = y * W + x; m = 0; v = 0.5; z = 1; L0 = 0.92; L1 = 0.2; L2 = 0.4; sn = 9; fl = 9; hi = 0; sc = Math.max(0.05, (y - 20) / 38); var beam = Math.exp(-Math.abs(x - SUNX) / 26), mb = Math.exp(-Math.abs(x - MOONX) / 30);
    /* the coast runs on to the left: low dunes */
    a = 21.1 - 1.5 * Math.exp(-Math.pow((x - 14) / 12, 2)) - 0.8 * wnoise(x * 0.2, 3) + (x > 26 ? (x - 26) * 0.2 : 0); if (y >= a && y < HY) { m = 1; v = y < a + 1 ? 0.75 : 0.4; z = 0.9; L1 = 0.3; L2 = 0.3; sn = 0.5; }
    if (y >= HY) {
      fl = gfl[i]; z = 0.74 - (y - HY) * 0.021; nz = wnoise(x * 0.09 + 5, y * 0.24) - 0.5; n2 = wnoise(x * 0.4, y * 0.8 + 7) - 0.5; G.ty[i] = gsf[i] * 0.3; G.tx[i] = gst[i] * 2.2 + 512; a = gst[i] * 0.05; G.lr[i] = gsf[i] + Math.min(9, a * a * 5) + 2.4 * nz;
      G.sea[i] = y < 28 ? 1 : clamp((29.6 - y) / 1.6, 0, 1); a = Math.exp(-Math.pow((x - 92 + (62 - y) * 1.9) / 15, 2)) * smooth01(y, 47, 57); G.zo[i] = clamp((58 - y) / 27 * 2.5, 0, 2.5) + 1.5 - 0.95 * clamp((fl - 0.16) / 0.3, 0, 1) * smooth01(x + (y - 50) * 0.5, 66, 88) * smooth01(y, 45, 54) + (wnoise(x * 0.09 + 4, y * 0.2) - 0.5) * 0.5;
      m = fl < 0.6 ? 4 : 3; v = 0.5 + n2 * 0.7 + (fl - 0.6) * 0.9; L1 = 0.05 + 0.34 * beam; L2 = 0.2 + 0.3 * mb; sn = 0.62 - (fl - 0.5) * 0.7 + n2 * 0.2;
      /* the reeds that stand in front of this point: the nearest one hides the rest */
      for (n = Math.min(HX - 1, y + 9); n >= y; n--) { a = gvh[n * W + x]; if (a > 0.4 && n - a < y - 0.35) { d = n - y; b = a <= 1 ? 1 : d / a; c = n + 1 < HX && gvh[(n + 1) * W + x] > 0.4 && !(n - 1 >= y && false); q = gfl[n * W + x]; fl = Math.max(gfl[i], q + 0.05 + 0.2 * b); hi = 0.25 + 0.5 * b; if (c && d < 1.2 || a <= 1.2) { m = 5; v = 0.58 + nz * 0.55 + (hsh(x * 2.9 + (y >> 2) * 5) - 0.5) * 0.3 + 0.12 * (1 - clamp(d, 0, 1)); L1 = 0.24 + 0.34 * beam; L2 = 0.46 + 0.3 * mb; sn = 0.27 + 0.52 * wnoise(x * 0.3, y * 0.9); } else { m = 7; v = 0.06 + b * 0.7 + (hsh(x * 5.1) - 0.5) * 0.36; L1 = 0.03 + 0.22 * b * b + (b > 0.8 ? 0.4 * beam : 0); L2 = 0.1 + 0.4 * b; sn = 1.4 - 0.62 * b + n2 * 0.2; } break; } }
      /* our own bluff: grass to the brink, a little bare earth under it */
      a = y - brink(x); if (a >= 0) { fl = 9; hi = 0.9; z = 0.04; m = 6; v = 0.5 + nz * 0.8 + n2 * 0.4 + (a < 1 ? 0.35 : a < 2 ? 0.12 : 0) - (x > 104 ? 0.16 : 0); L1 = a < 1 ? 0.85 : 0.14 + 0.24 * smooth01(112 - x, 0, 22); L2 = a < 1 ? 0.85 : 0.36; sn = 0.24 + 0.4 * wnoise(x * 0.25, y * 0.4); b = (x - 107) / 6; d = (y - 61.6) / 1.4; d = b * b + d * d; if (d < 1.2) G.pd[i] = 0.45 + 0.4 * d; b = (x - 122) / 5; d = (y - 57) / 1; d = b * b + d * d; if (d < 1) G.pd[i] = 0.62 + 0.3 * d; }
    }
    v += (bayer(x, y) - 0.5) * 0.02; G.m[i] = m; G.sh[i] = clamp(Math.floor(v * 5), 0, 4); G.z[i] = m ? z : 1; G.sn[i] = sn; G.fl[i] = fl; G.hi[i] = hi; G.L[0][i] = clamp(L0, 0, 1); G.L[1][i] = clamp(L1, 0, 1); G.L[2][i] = clamp(L2, 0, 1);
    if (y >= HY) { a = Math.abs(x - SUNX + (y - HY) * 0.1) / (5 + (y - HY) * 0.36); G.p1[i] = 0.7 * Math.exp(-a * a) + 0.5 * Math.exp(-Math.abs(x - SUNX) / 60); a = Math.abs(x - MOONX + (y - HY) * 0.2) / (4 + (y - HY) * 0.34); G.p2[i] = 0.8 * Math.exp(-a * a) + 0.34 * Math.exp(-Math.abs(x - MOONX) / 46); a = Math.abs(x - 72) / 30; G.p3[i] = 0.25 + 0.75 * Math.exp(-a * a); }
  }
  /* the tree clumps */
  TRP.forEach(function (q, k) { var R = TRE[q[0]], h = R.length, r, c, ch, X, Y, i; for (r = 0; r < h; r++) for (c = 0; c < R[r].length; c++) { ch = R[r].charAt(c); if (ch === '.') continue; X = q[1] + c; Y = Math.round(q[2]) - h + 1 + r; if (X < 0 || X >= W || Y < Y0) continue; i = Y * W + X; if (G.m[i] === 6) continue; G.m[i] = 8; G.fl[i] = 9; G.sh[i] = ch === 't' ? 0 : +ch; G.hi[i] = 0.62 + 0.5 * (h - r) / h; G.z[i] = 0.7 - (q[2] - HY) * 0.021; G.sn[i] = ch === 't' ? 9 : 1.12 - 0.16 * +ch; G.L[0][i] = 0.9; G.L[1][i] = ch === '4' ? 0.8 : ch === '3' ? 0.35 : 0.04; G.L[2][i] = ch === '4' ? 0.9 : ch === '3' ? 0.5 : 0.1; } });
  G.fb = Float32Array.from(G.fl);
  for (y = Y0; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; m = G.m[i]; if (m === 0) continue; if (y >= HY && G.fl[i] < 1.2) G.rv.push(i); if (m === 5 || m === 6 || m === 7) G.bed.push(i); if (G.sn[i] < 1.2 && m > 2) { G.sl[i] = 0.1 + G.sn[i] * 0.8; G.ha[i] = 0.14 + 0.9 * wfbm(x * 0.17, y * 0.5) + 0.3 * hsh((x >> 1) * 7.1 + (y >> 1) * 13.3) + (m === 7 ? 0.3 : 0); }
    /* single stalks along the brow of the nearer beds */
    if ((m === 5 || m === 7) && y > 38 && G.m[i - W] !== 5 && G.m[i - W] !== 7 && G.m[i - W] !== 8) { a = hsh(x * 3.3 + y); if (a > 0.45) G.tips.push({ x: x, y: y, h: (1.6 + 2.6 * a) * (y - 26) / 30, b: hsh(x * 7.7 + y), f: G.fl[i] }); }
    else if (m === 5 && y > 37 && y % 3 === 0 && (x + (y / 3 & 1) * 2) % 4 === 0 && G.m[i - W] === 5) { a = hsh(x * 4.1 + y * 3); if (a > 0.5) G.tips.push({ x: x, y: y + 1, h: (1.4 + 2 * a) * (y - 22) / 30, b: hsh(x * 7.7 + y) * 0.9, f: G.fl[i] }); }
    /* where the spit gives way: a slanting cut */
    if (G.fl[i] < 0.7 && y > 49 && y < 58) { a = Math.abs(x - 61 + (y - 53.6) * 1.6) / 6 + 0.25 * wnoise(x * 0.5, y * 0.7); if (a < 1.1) G.brk.push([i, a]); } }
  for (x = 92; x < 128; x++) for (n = 0; n < 2; n++) { b = hsh(x * 5.3 + n * 9); if (b < 0.3) continue; G.blades.push({ x: x, y: n ? 65 : Math.round(brink(x)) + 1, h: n ? 3 + 4 * b : 1.4 + 2.4 * b, b: hsh(x * 2.9 + n * 3), n: n }); }
  /* where the threads of the stream crowd too closely for the picture's points they run calm */
  for (y = HY + 6; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; j = x < 127 ? 1 : -1; n = y < 63 ? W : -W; a = Math.max(Math.abs(G.tx[i + j] - G.tx[i]), Math.abs(G.tx[i + n] - G.tx[i])); b = Math.max(Math.abs(G.ty[i + j] - G.ty[i]), Math.abs(G.ty[i + n] - G.ty[i])); G.da[i] = clamp(1.25 - Math.max(a / 9, b / 4.5), 0.12, 1); }
  tree_();
}
/* the great fig: one map of wood and leaves, light coming from the open left */
var TW = 60, TH = 62, TOX = 68;
function tree_() {
  var x, y, i, L, a, b, d, q, n, v, t, M = G.tm = new Int8Array(TW * TH).fill(-1), F = G.fx = new Float32Array(TW * TH), C_ = G.cp = new Float32Array(TW * TH), T = G.ts = new Float32Array(TW * TH).fill(9);
  function limb(P) { var i, u, A, B, X, Y, r, x, y, d; for (i = 0; i < P.length - 1; i++) { A = P[i]; B = P[i + 1]; for (u = 0; u <= 1; u += 0.04) { X = A[0] + (B[0] - A[0]) * u; Y = A[1] + (B[1] - A[1]) * u; r = A[2] + (B[2] - A[2]) * u; for (y = Math.floor(Y - r); y <= Y + r; y++) for (x = Math.floor(X - r - 1); x <= X + r + 1; x++) { if (y < 0 || y >= TH || x < TOX || x >= W) continue; d = (x - X) / Math.max(0.5, r); if (Math.abs(d) > 1 || Math.abs(y - Y) > Math.max(0.5, r * 0.6)) continue; M[y * TW + x - TOX] = 8 + clamp(Math.floor(2.5 - d * 1.9 + (wnoise(x * 0.55 + 3, y * 0.16) - 0.5) * 2.4), 0, 4); } } } }
  limb([[122, 58, 9], [119, 53, 6.5], [116, 45, 5.2], [112, 36, 5], [107, 28, 4.6], [103, 22, 3.6]]); limb([[104, 24, 3.4], [97, 17, 2.6], [90, 13, 1.7], [81, 11, 1]]); limb([[106, 26, 3.2], [108, 16, 2.4], [112, 8, 1.6]]); limb([[113, 38, 3], [120, 28, 2.4], [127, 22, 2]]); limb([[98, 18, 1.6], [92, 21, 1.1], [86, 21, 0.7]]);
  limb([[114, 57, 2.4], [108, 59.4, 1.4], [103, 60, 0.8]]);
  /* leaf masses: middle, half width, half height; ragged, never round */
  L = [[90, 6, 13, 5], [81, 12, 7.5, 3], [106, 5, 14, 7], [121, 9, 12, 8], [86, 20, 6, 2.4], [122, 21, 9, 4.5], [100, 13, 7, 3]];
  for (y = 0; y < TH; y++) for (x = TOX; x < W; x++) { i = y * TW + x - TOX; v = -9; t = 0; n = (wnoise(x * 0.34, y * 0.5 + 40) - 0.5) * 1.1 + (wnoise(x * 0.8 + 9, y * 1.1) - 0.5) * 0.5; for (q = 0; q < L.length; q++) { a = (x - L[q][0]) / L[q][2]; b = (y - L[q][1]) / L[q][3]; d = 1 - (a * a + b * b) + n; if (d > v) { v = d; t = -b * 0.34 - a * 0.22; } } if (v > 0.12) M[i] = clamp(Math.floor((0.44 + t + n * 0.42 + (v < 0.4 ? 0.06 : 0)) * 5), 0, 4); F[i] = clamp((y < 34 ? 1 : 0) * (Math.abs(x - 106) + Math.max(0, 24 - y) * 0.7 - 6) / 24, 0, 1.15); C_[i] = wnoise(x * 0.22, y * 0.3 + 11) * 6.28; }
  for (y = 0; y < TH; y++) for (x = 0; x < TW; x++) { i = y * TW + x; if (M[i] < 0) continue; n = 0; for (a = 1; a < 5; a++) if (y - a < 0 && x + TOX > 96 || y - a >= 0 && M[i - a * TW] >= 0) n++; else break; b = x ? M[i - 1] < 0 : false; if (M[i] < 5) { T[i] = 0.2 + n * 0.24 + 0.5 * wnoise(x * 0.3, y * 0.4 + 60); if (b || x && M[i + TW] < 0 && x + TOX < 100) M[i] += 16; } else { T[i] = n < 1 ? 0.35 : b ? 0.6 : 9; if (b) M[i] += 16; } }
  /* hanging air roots: x, from, length */
  G.roots = [[101, 24, 17], [97, 20, 13], [93, 17, 9], [104, 28, 9], [121, 30, 12]];
}

/* ---- what the weather is just now ---- */
var P = {}, SK = null, CUR = null, HWT = null, UP = { lv: 12, fo: 11, mu: 11, sn: 13, ha: 12, sl: 12, pd: 11, lu: 8, dr: 10, ic: 12, sg: 7 };
var HRS = [0, 1, 2], UPS = Object.keys(UP), NV = WX.map(function (w) { return Float64Array.from(KEYS, function (q) { return NUM[w][q] || 0; }); }); KEYS.forEach(function (q) { P[q] = 1e-9; }); P.dk = P.cold = P.ed = 1e-9;
function ease_(w, L, n, dt, T) { var z; if (w[n] >= 1) return; var t = Math.min(1, w[n] + dt / T), i = (1 - t) / (1 - w[n]); for (z = 0; z < L.length; z++) w[L[z]] *= i; w[n] = t; }
/* the sea wind comes from the left in broad waves */
function gust(s, x) { var p = m1(s.gt - x / 210, 1); return smooth01(p, 0, 0.24) * (1 - smooth01(p, 0.45, 0.9)); }
function setup(s, sc, n) { s.first = true; s.wt = {}; WX.forEach(function (w) { s.wt[w] = 1e-12; }); s.wt[sc] = 1; s.hw = new Float64Array(3); s.hw[n] = 1; s.bow = undefined; s.bi = 1e-9; s.g = {}; UPS.forEach(function (q) { s.g[q] = (NUM[sc][q] || 0) + 1e-9; }); s.sc = sc; s.hr = n; s.ka = 99.001; s.kh = 99.001; s.gt = 0.3; s.wv = 1e-9; s.tp = 0.5; s.bore = 1.001; s.br = 1e-9; s.bs = 1e-9; s.turn = (sc === 'storm' ? 1 : 0) + 1e-9; s.fld = 1e-9; s.ba = 0.5 + 1e-9; s.bob = 1e-9; s.wp = 1e-9; s.dd = 1e-9; s.sunx = 38.001; s.lm = (lampOn(sc, n) ? 1 : 0) + 1e-9; s.sgp = 1e-9; }
function lampOn(sc, n) { return n || sc === 'storm' || sc === 'downpour' || sc === 'fog'; }
function turned(s, sc) { if ((sc === 'clear' || sc === 'partly') && (s.sc === 'rain' || s.sc === 'downpour' || s.sc === 'hail' || s.sc === 'sleet') && s.ka > 6) s.bow = 0; else if (sc !== 'clear' && sc !== 'partly') s.bow = undefined; s.sc = sc; s.ka = 1e-9; }
function sums(s) { var i, j, v; for (i = 0; i < KEYS.length; i++) { v = 1e-12; for (j = 0; j < 12; j++) v += NV[j][i] * s.wt[WX[j]]; P[KEYS[i]] = v; } }
function ground(s, sc, dt) { var i, q, v, t; for (i = 0; i < UPS.length; i++) { q = UPS[i]; v = s.g[q]; t = NUM[sc][q] || 0; if (s.ka > (q === 'lu' ? 2 : 4) || v > t && s.ka > 2) v = v < t ? Math.min(t, v + dt / UP[q]) : Math.max(t, v - dt / UP[q]); s.g[q] = P[q] = v; } }
function hues(s) {
  var i, j, q, a, b, t, z, m; CUR = []; for (j = 0; j < 8; j++) CUR.push([1e-7, 1e-7, 1e-7]); SK = [null, null, null];
  for (i = 0; i < 3; i++) { if (s.hw[i] < 0.001) continue; q = SK[i] = []; for (j = 0; j < 8; j++) { a = [1e-7, 1e-7, 1e-7]; q.push(a); for (z = 0; z < 12; z++) { t = s.wt[WX[z]]; if (t > 0.001) { b = LT[WX[z]][i][j]; a[0] += b[0] * t; a[1] += b[1] * t; a[2] += b[2] * t; } } m = CUR[j]; for (t = 0; t < 3; t++) m[t] += a[t] * s.hw[i]; } }
}
/* the tide: a whole ebb and flood in 104 s. The bore opens the flood, the spit breaks near the end of the ebb and is built anew under high water */
function tides(k, s) {
  var dt = k.dt, p = s.tp, q; s.tp = q = m1(p + dt / 104, 1); P.lv += 0.15 * clamp((P.lv - 0.12) / 0.38, 0, 1) * Math.sin(q * TAU) * (1 - 0.7 * P.mu - 0.5 * P.sg - 0.6 * P.ic); if (p > 0.9 && q < 0.1) s.bore = 1e-9; if (s.bore < 1) s.bore = Math.min(1.001, s.bore + dt / 24);
  q = s.tp > 0.6 && s.tp < 0.985 && P.ic < 0.6 ? 1 : 0; s.br = q ? Math.min(1, s.br + dt / 15) : s.tp > 0.22 && s.tp < 0.6 ? Math.max(0, s.br - dt / 12) : s.br; s.bs = clamp(s.bs + (q && s.tp < 0.86 ? dt / 3 : -dt / 6), 0, 1); s.wv += dt * (1 + 1.1 * P.sg + 0.5 * Math.min(1, P.bl));
}
function state(k, s, o) {
  var sc = o.page && NUM[o.page] ? o.page : o.wx === 'cloudy' ? 'cloudy' : o.wx === 'rain' ? 'rain' : o.wx === 'snow' ? 'snow' : o.wx === 'storm' ? 'storm' : o.wind > 22 ? 'windy' : 'clear', n = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0, dt = k.dt, v;
  if (!s.wt) setup(s, sc, n); if (s.sc !== sc) turned(s, sc); if (s.hr !== n) { s.hr = n; s.kh = 1e-9; }
  s.ka += dt; s.kh += dt; ease_(s.wt, WX, sc, dt, 10); ease_(s.hw, HRS, n, dt, 12); HWT = s.hw; sums(s); ground(s, sc, dt);
  s.gt += dt / (5.6 - 1.4 * Math.min(1, P.bl)); s.wp += dt * (2.6 + 4.6 * P.mu + 1.4 * P.wt - 2.2 * P.ic - 1.2 * P.fg - 5.5 * P.sg - 3.6 * Math.min(1, P.bl) * (1 - P.sg)); s.dd += dt * (1.2 + 7 * P.bl); s.sgp += dt * 0.15; s.sunx = 40 + 20 * Math.sin(k.t * 0.17 + 1.2); hues(s);
  P.dk = 1 - s.hw[0]; P.cold = Math.max(clamp((P.sn - 0.4) * 1.7, 0, 1), P.sl * 0.7); v = lampOn(sc, s.hr); if ((s.kh > 3 || s.ka < s.kh) && (!v || s.ka > 1.5)) s.lm = clamp(s.lm + (v ? dt : -dt) / 1.6, 0, 1); return sc;
}
/* a colour standing in light L (one value per hour, or a number) */
function lit(c, L, bo) { var r = [1e-7, 1e-7, 1e-7], i, j, m = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15, w, l, u, q; for (i = 0; i < 3; i++) { w = HWT[i]; if (w < 0.001) continue; l = typeof L === 'number' ? L : L[i]; q = i ? 0.74 : 0.97; for (j = 0; j < 3; j++) { u = c[j] * q + m * (1 - q); r[j] += w * u * (SK[i][3][j] * (1 - l) * (i ? bo || 1 : 1) + SK[i][4][j] * l) / 255; } } for (j = 0; j < 3; j++) r[j] = Math.min(255, r[j]); return r; }
function white(L, lean) { var c = lit([255, 255, 255], L), m = Math.max(c[0], c[1], c[2]), l = lean === undefined ? 0.6 : lean; return [m + (c[0] - m) * l, m + (c[1] - m) * l, m + (c[2] - m) * l]; }
function tint(c, l) { return lit(C(c), l || [0.9, 0.35, 0.55], 1.4); }

/* ---- sky ---- */
var SR = new Float32Array(28 * 3);
function skyRows() {
  var y, x, i = 0, f, A, B, r, g, b; for (y = 0; y < 28; y++) { f = Math.min(2, Math.floor(Math.min(y, 21) / 22 * 12) / 11 * 2) + 1e-9; if (f < 1) { A = CUR[0]; B = CUR[1]; } else { A = CUR[1]; B = CUR[2]; f -= 1; }
    r = SR[y * 3] = A[0] + (B[0] - A[0]) * f; g = SR[y * 3 + 1] = A[1] + (B[1] - A[1]) * f; b = SR[y * 3 + 2] = A[2] + (B[2] - A[2]) * f; for (x = 0; x < W; x++, i += 3) { fb[i] = r; fb[i + 1] = g; fb[i + 2] = b; } }
}
function starry(sa) { var i, x, y; for (i = 0; i < 46; i++) { x = Math.floor(hsh(i * 4.7 + 1) * 128); y = Math.floor(hsh(i * 6.9 + 3) * 18); if (Math.abs(x - MOONX) < 6 && y < 14 || x > 84) continue; px(x, y, i % 5 ? '#d0e0ff' : '#ffe8d0', sa * (0.4 + 0.5 * hsh(i * 1.9)) * (x < 62 ? 0.6 : 1)); } }
/* the far thundercloud is the shared storm front; s.dfa fades sun and moon while it is up */
function storm_(k, s) { var f = s.sfr || (s.sfr = STORMF.make({ id: 'riverdelta', x0: 0, x1: 128, y1: 28, top: 0, base: 15, ground: 21, size: 'wide', free: [16, 80], light: -1, from: -1 })); STORMF.step(f, smooth01(s.wt.lightning, 0, 0.45), k.t); s.dfa = s.dfa === undefined ? (f.on ? 0 : 1) : clamp(s.dfa + (f.on ? -k.dt : k.dt) / 1.5, 0, 1); }
function heaven(k, s) {
  var a, w = s.hw; skyRows();
  var open = clamp(1 - P.oc * 1.3 - P.ms - P.fg - P.lc - P.th * 0.4, 0, 1), sa = open * smooth01(w[2], 0.5, 1); if (sa > 0.02) starry(sa);
  var sy = -14 * w[0] + 18.6 * w[1] + 40 * w[2], my = 8 + 24 * (1 - smooth01(w[2], 0, 0.9)), su = P.su;
  if (w[1] > 0.02) { puff(SUNX, 20, 40, SK[1][4], 0.6 * w[1] * (0.15 + 0.85 * su)); if (su > 0.4) { a = Math.min(1, w[1] * 12) * smooth01(su, 0.4, 0.8) * s.dfa; puff(SUNX, sy, 13, '#fff4c8', 0.6 * a); disc(SUNX, Math.round(sy), 4, '#fff8dc', a); } }
  if (w[2] > 0.02 && su > 0.4) { a = smooth01(su, 0.4, 0.8) * smooth01(w[2], 0.1, 0.5) * s.dfa; puff(MOONX, my, 15, SK[2][4], 0.45 * a); disc(MOONX, Math.round(my), 3, '#f4f6ea', a); px(MOONX - 1, Math.round(my) - 1, '#d0d6dc', a); px(MOONX + 1, Math.round(my) + 1, '#d8dce4', a); }
}
/* clouds laid out by hand, point by point: 0 dark foot .. 4 lit */
function sprite(R) {
  var w = 0, h = R.length, o, x, y, g; R.forEach(function (r) { w = Math.max(w, r.length); }); o = { w: w, h: h, a: new Int8Array(w * h).fill(-1), e: new Float32Array(w * h) };
  R.forEach(function (r, y) { for (var x = 0; x < r.length; x++) if (r.charAt(x) !== '.') o.a[y * w + x] = +r.charAt(x); });
  function at(x, y) { return x >= 0 && x < w && y >= 0 && y < h && o.a[y * w + x] >= 0; }
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { for (g = 1; g < 7; g++) if (!at(x - g, y) || !at(x + g, y) || !at(x, y + g) || y - g >= 0 && !at(x, y - g)) break; o.e[y * w + x] = g + wnoise(x * 0.4, y * 0.4) * 3; } return o;
}
/* fair weather: a long bank with its tower on the left, and a small low one */
var CU1 = sprite(['..........4444', '........44444443', '.......4444344444........444', '.....4444433444443344..4444433', '...4444433333344433344444433333', '..4444333223333333223334333223333', '.344333222222333222222233322222332', '..11111111111111111111111111111111', '.....1111111.....1111111111']);
var CU2 = sprite(['......444', '....4444433....44', '..444433344433444433', '.44333223333322333322', '...1111111111111111']);
/* torn scud for the windy day */
var SCU = [sprite(['...........344444', '.....34444444444443', '.344444443333444433332', '....222333332222333322222', '.........2222....222']), sprite(['.......3444', '..34444444443344443', '......22333332222333332', '..........222']), sprite(['....344444443', '.34444333444444333', '....2223332222333332222', '...............2222'])];
function show(S, X, Y, cs, w) {
  var x, y, q, i, a, c, th = (1 - w) * 11; if (w < 0.01) return; X = Math.round(X); Y = Math.round(Y);
  for (y = 0; y < S.h; y++) for (x = 0; x < S.w; x++) { q = y * S.w + x; if (S.a[q] < 0 || X + x < 0 || X + x >= W || Y + y < 0) continue; a = clamp(S.e[q] - th, 0, 1); if (a <= 0) continue; c = cs[S.a[q]]; i = ((Y + y) * W + X + x) * 3;
    fb[i] += (c[0] - fb[i]) * a; fb[i + 1] += (c[1] - fb[i + 1]) * a; fb[i + 2] += (c[2] - fb[i + 2]) * a; }
}
function tones(n, a, b) { var o = []; for (var i = 0; i < n; i++) o.push(mix(CUR[6], CUR[7], a + (b - a) * i / (n - 1))); return o; }
function flash(k, s) { var f = s.sfr; return { a: f.on ? f.flash : 0, n: f.nb | 0, x: f.fx || 64, y: f.fy || 10 }; }
function overcast_(k, s) {
  var w = s.wt, x, y, i, v = 1e-9, a, f, cov, d = s.dd, c0 = CUR[6], c1 = CUR[7], q, o1, g = 0.5;
  q = 11 * w.cloudy + 23 * w.rain + 47 * w.sleet + 5 * w.snow + 58 * w.downpour + 34 * w.hail; o1 = 90 - d * 0.5; for (y = 0, i = 0; y < 23; y++) for (x = 0; x < W; x++, i += 3) { if (!(x & 1)) { v = sm_(G.st, x + o1, y * 0.8 + 30 + q); g = v > 0.5 - P.oc * 0.1 || P.oc > 0.5 ? sm_(G.st, x + o1 + 30, y * 0.8 + 32 + q) : 0.5; } a = clamp((v - 0.78 + P.oc * 0.55) * 4, 0, 1) * (1 - y / 30); if (a > 0) { f = clamp((g - 0.3) * 2.6 + y * 0.012, 0, 1); f = Math.floor(f * 5) / 5; cov = a * 0.88; fb[i] += (c0[0] + (c1[0] - c0[0]) * f - fb[i]) * cov; fb[i + 1] += (c0[1] + (c1[1] - c0[1]) * f - fb[i + 1]) * cov; fb[i + 2] += (c0[2] + (c1[2] - c0[2]) * f - fb[i + 2]) * cov; } }
}
/* storm: one heavy mass leaning in from the right, a low ragged slit of light over the sea on the left */
function stormMass(k, s) {
  var x, y, v, a, f, d = s.dd, q = tones(6, 0, 1); for (x = 0; x < W; x++) { f = 20.5 - 5.5 * smooth01(x, 14, 34) + 7 * smooth01(x, 58, 92) + (sm_(G.nb, x * 2.3 - d * 0.6, 20) - 0.5) * 7 + (sm_(G.nb, x * 6 - d * 0.8, 40) - 0.5) * 3 - (1 - P.ms) * 34; for (y = 0; y < Math.min(24, f); y++) { v = clamp((f - y) / 1.8, 0, 1); a = clamp(0.6 + (sm_(G.nb, x * 1.5 + y * 1.7 - d * 0.7, y * 3.1 + 5 - x * 0.4 + 64) - 0.5) * 2.8 - (f - y) * 0.012 + (f - y < 2 ? 0.2 : 0), 0, 1); bl3((y * W + x) * 3, q[Math.floor(a * 5)], v * 0.97); } }
}
function lowCloud(k, s) {
  var x, y, v, f, d = s.dd, q = tones(4, 0.1, 1.05), g; for (y = 0; y < 23; y++) for (x = 0; x < W; x++) { f = 19 + 4 * smooth01(x, 50, 100) - (1 - P.lc) * 34; if (f - y + 8 <= 0) continue; g = sm_(G.nb, x * 1.1 - y * 1.4 - d * 1.2, y * 2 + 27) - 0.5; v = f - y + g * 12; if (v <= 0) continue; bl3((y * W + x) * 3, q[clamp(Math.floor((0.42 + g * 2.1 + (v < 3 ? 0.25 : 0)) * 4), 0, 3)], Math.min(0.94, v * 0.3)); }
}
function clouds(k, s, F) {
  var w = s.wt, d = s.dd, q, i; if (w.partly > 0.01) { q = tones(5, 0.1, 1); show(CU1, m1(68 + d * 0.8, 200) - 50, 2, q, smooth01(w.partly, 0, 1)); show(CU2, m1(8 + d * 0.8, 200) - 50, 8, q, smooth01(w.partly, 0, 1)); show(CU2, m1(136 + d * 0.8, 200) - 50, 10, q, smooth01(w.partly, 0, 1)); }
  if (w.windy > 0.01) { q = tones(5, 0.2, 1); for (i = 0; i < 3; i++) show(SCU[i], m1([88, 146, 30][i] + d * 0.9, 190) - 40, [12, 4, 1][i], q, smooth01(w.windy, 0, 1)); }
  if (s.sfr.on) STORMF.draw(s.sfr, fb, W, H, s.hw, [CUR[0], CUR[1], CUR[2]], null, null); if (P.oc > 0.02) overcast_(k, s); if (P.ms > 0.02) stormMass(k, s); if (P.lc > 0.02) lowCloud(k, s);
}
/* opposite the sun, over the right half of the delta */
function bow_(cx, cy, R, w, a) { var x, y, d, m, cl = [[255, 96, 96], [255, 176, 80], [255, 238, 112], [112, 224, 128], [96, 184, 255], [160, 128, 240]]; if (a < 0.01) return; for (y = 2; y < 34; y++) for (x = 16; x < 110; x++) { d = R - Math.sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)); m = G.m[y * W + x]; if (d < 0 || d >= w || m > 6 && m < 14) continue; bl3((y * W + x) * 3, cl[Math.floor(d / w * 6)], a * (y < HY ? 1 : 1 - smooth01(y, 22, 31))); } }

/* ---- land and water ---- */
var PA = [0, 1, 2].map(function () { return new Float32Array(NM * 15); }), PB = [0, 1, 2].map(function () { return new Float32Array(NM * 15); }), BW = new Float32Array(NM * 15), NN = new Uint8Array(NP), MJ = new Float32Array(NM * 5), PJ = new Float32Array(NM * 5);
var WL0 = [0.92, 0.3, 0.42];
/* grass and reeds keep a blue-green after sunset, where violet light on green would only give grey */
function verd(c, n, h, w) { var l = c[n] * 0.3 + c[n + 1] * 0.55 + c[n + 2] * 0.15, a = (h > 1 ? 0.62 : h ? 0.12 + 0.4 * P.oc + 0.42 * P.th : 0) * w; c[n] += (l * 0.58 - c[n]) * a; c[n + 1] += (l * 1.16 - c[n + 1]) * a; c[n + 2] += (l * (h > 1 ? 1.12 : 0.92) - c[n + 2]) * a; }
function pals() {
  var m, j, h, t, n, c, l, q, u, a; function to(b, u) { for (var z = 0; z < 3; z++) c[z] += (b[z] - c[z]) * u; } BW.fill(0);
  for (m = 1; m < NM; m++) for (j = 0; j < 5; j++) { a = MT[m]; c = a.d[j].slice(); if (a.l) to(a.l[j], P.lu); if (a.y) to(a.y[j], P.dr); if (a.c) to(a.c[j], P.co); if (a.g) to(a.g[j], P.gr); if (a.m) to(a.m[j], P.mu * (m === 17 ? 0.7 : 1)); l = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15; n = (m * 5 + j) * 3;
    for (h = 0; h < 3; h++) if (SK[h]) { q = h ? 0.72 : 0.97; for (t = 0; t < 3; t++) { u = c[t] * q + l * (1 - q); PA[h][n + t] = u * SK[h][3][t] / 255; PB[h][n + t] = u * SK[h][4][t] / 255; if (m > 13) { a = PA[h][n + t] * (1 - WL0[h]) + PB[h][n + t] * WL0[h]; if (!h) a += (u * 0.96 - a) * 0.6 * P.mu; BW[n + t] += HWT[h] * a * (h ? 1 : 1 - P.ld); } } }
    if (m > 4 && m < 9) for (h = 1; h < 3; h++) if (SK[h]) { verd(PA[h], n, h, 1); verd(PB[h], n, h, 0.85); }
    /* how much sky each tone gives back */
    if (m > 13) { t = m === 18 ? 0.12 : m === 16 ? 0.6 : m === 15 ? 0.85 : m === 20 ? 0.6 : 1; MJ[m * 5 + j] = t * (HWT[0] * (0.16 + 0.05 * j) + HWT[1] * (0.7 + 0.04 * j) + HWT[2] * (0.5 + 0.03 * j)) * (1 - 0.35 * P.mu); PJ[m * 5 + j] = (0.32 + 0.17 * j) * (m === 18 ? 0.6 : 1); } }
}
function shadeAt(x, y, off) { return clamp((sm_(G.nb, x * 0.45 - y * 0.35 - off, y * 0.5 + 9) - 0.46) * 9, 0, 1); }
/* which paint every point of the land wears just now */
function wear() {
  var M = G.m, SH = G.sh, PD = G.pd, SN = G.sn, SL = G.sl, HA = G.ha, pd = P.pd, sn = P.sn, sl = P.sl * 0.62, ha = P.ha * 0.92, icy = P.sl > 0.3, x, y, i = Y0 * W, m, n;
  for (y = Y0; y < H; y++) for (x = 0; x < W; x++, i++) { m = M[i]; if (m === 0) { NN[i] = 0; continue; }
    if (PD[i] < pd) n = 60 + (icy && PD[i] > pd - 0.14 ? 4 : 1);
    else if (SN[i] < sn) n = 50 + (m === 7 ? 1 + (SH[i] >> 1) : SH[i] > 2 ? 4 : 2 + (SH[i] + 1 >> 1));
    else if (SL[i] < sl) n = 55 + (SH[i] > 3 ? 4 : 1 + SH[i]);
    else if (HA[i] < ha) n = 53 + (SH[i] > 2 ? 1 : 0);
    else n = m * 5 + SH[i];
    NN[i] = n; }
}
/* wind runs over the beds as broad bands of light; there is always a breath of it by the sea */
function combed(s, t) {
  var B = G.bed, L = B.length, q, i, x, y, n, m, a = P.bl * (1 - 0.6 * P.cold) * 0.8, g, base = 0.62 * (1 - 0.7 * P.fg) * (1 - P.cold), v, hx = new Float32Array(150), j, u; for (j = 0; j < 150; j++) hx[j] = gust(s, j);
  for (q = 0; q < L; q++) { i = B[q]; n = NN[i]; m = G.m[i]; if (n < m * 5 || n > m * 5 + 4) continue; y = i >> 7; x = i & 127; u = sm_(G.nb, x, y * 2); j = Math.floor(x + (y - 20) * 0.5 + 14 * u); g = hx[j < 0 ? 0 : j > 149 ? 149 : j]; v = Math.sin(t * 0.8 - x * 0.085 / (0.35 + (y - 20) * 0.02) + y * 0.33) * base; v = v > 0.3 ? 1 : 0; g = v + Math.floor(g * (Math.min(1.2, a) * 2.5 + (u - 0.5) * 1.6)); if (m === 7 && G.sh[i] < 2) g = g > 1 ? 1 : 0; g = n + g; j = m * 5 + (G.sh[i] > 2 ? 4 : G.sh[i] > 1 ? 3 : 2); NN[i] = g > j ? Math.max(n, j) : g; }
}
/* the tidal bore: one long wave across all channels, from the surf to our feet; it comes on evenly over the ground, so it grows as it nears. In a storm one follows the other.
   YF row of its lip above every column, SZ its size, BA its strength */
var LSEA = 250, BA = [0, 0, 0, 0], SZ = [1, 1, 1, 1], YF = new Float32Array(512), ZN = [100, 75, 70, 95];
function front(h, u, a, sd) { var x, y = 20 + 44 / (5.4 - 4.6 * u), sc = (y - 20) / 38; BA[h] = a; SZ[h] = Math.max(0.85, 0.35 + 1.25 * sc * (0.6 + 0.4 * a)); for (x = 0; x < W; x++) YF[h * W + x] = y + sc * ((x - 58) * 0.06 + 2.6 * Math.sin(x * 0.043 + sd) + 0.9 * Math.sin(x * 0.13 + sd * 3)); }
function fronts(k, s) {
  var i, u; BA[0] = BA[1] = BA[2] = BA[3] = 0;
  if (P.sg > 0.01) for (i = 0; i < 3; i++) { u = m1(s.sgp * 0.5 + i / 3, 1); front(i, u, P.sg * smooth01(u, 0, 0.1) * 1.2, i * 1.9 + Math.floor(s.sgp * 0.5 + i / 3) * 2.3); }
  if (s.bore < 1) front(3, s.bore, (1 - P.sg) * (1 - 0.6 * P.ic) * (1 - 0.4 * P.mu) * smooth01(s.bore, 0, 0.06), 0.6);
}
/* the water: every wet point looks up a pattern that slides along its own channel toward the sea; tea, jade, turquoise and azure run into each other in torn tongues */
function river(ph, t) {
  var R = G.rv, FL = G.fl, TX_ = G.tx, TY_ = G.ty, SEA = G.sea, Z = G.zo, DA = G.da, N = G.wn, WM = G.wm, M = G.m, lv = P.lv, ice = P.ic * 0.1, slu = 1.1 - P.sl * 0.36, chop = P.bl * 0.2, rough = 1.35 + P.fo * 0.4, mud = P.mu, foam = 1.17 - P.fo * 0.2, sp = t * (2 + 5 * P.bl), still = 1 - 0.5 * P.fg - 0.3 * P.th, q, i, d, n, e, f, g, a, b, v, u, L = R.length, x, y, m, z, h, W1 = 0, roll = P.sg * 0.8 + P.bl * 0.3;
  for (q = 0; q < L; q++) { i = R[q]; d = lv - FL[i]; if (d <= 0) { WM[i] = 0; if (d > -0.07 && M[i] < 5 && NN[i] >= 15 && NN[i] < 25 && NN[i] % 5 > 0) NN[i] -= 1; continue; } WM[i] = 1; y = i >> 7; x = i & 127;
    if (SEA[i] > 0.5) { /* open sea: long level swells */
      n = sm_(N, x * 0.62 + (y & 1 ? sp : -sp * 0.6) + y * 37, y * 9 + t * 0.5); v = 0.44 + (n - 0.5) * 1.2 * still - (y - 23) * 0.02; if (n > 0.9 - P.fo * 0.2 - (y > 25 ? 0.04 : 0) + (still < 0.6 ? 1 : 0)) { NN[i] = 93; continue; } NN[i] = 85 + (v < 0 ? 0 : v > 0.79 ? 3 : Math.floor(v * 5)); continue; }
    u = TY_[i] - ph; e = TX_[i]; a = Math.floor(u); u -= a; a = (a & 63) << 8; b = a + 256 & 16128; g = Math.floor(e); f = e - g; g &= 255; e = g + 1 & 255; n = (N[a + g] * (1 - f) + N[a + e] * f) * (1 - u) + (N[b + g] * (1 - f) + N[b + e] * f) * u; g = g * 3 + 71 & 255; v = N[(a + 5632 & 16128) + g] * (1 - u) + N[(b + 5632 & 16128) + g] * u;
    a = DA[i]; if (a < 1) { n = 0.5 + (n - 0.5) * a; v = 0.5 + (v - 0.5) * a; }
    if (d < ice + (v - 0.5) * ice * 1.6) { NN[i] = d < ice * 0.45 ? 64 : 63; continue; }
    if (v > slu) { NN[i] = 57; continue; }
    z = Z[i] + (n - 0.5) * 0.9; z = z < 0 ? 0 : z > 3.9 ? 3 : Math.floor(z); m = d < 0.07 && mud < 0.5 ? 80 : ZN[z];
    for (h = 0; h < 4; h++) { a = BA[h]; if (a < 0.02) continue; u = (YF[h * W + x] - y) / SZ[h]; if (u < -1.7 || u > 9) continue; W1 = u < 0 ? (v > 0.7 && y > 38 ? 3 : 1) : u < 1.2 ? 2 : u < 2.6 ? 3 : u < 4.8 ? 0 : u < 5.8 ? 4 : u < 8 ? 0 : 4; if (y < 38 && W1 > 2) W1 = 0; if (W1 === 2 && v < 0.32 - a * 0.14) W1 = 3; if (a < 0.6 && v > 0.14 + a * 1.25) W1 = 0; if (W1) break; }
    if (h < 4 && W1) { NN[i] = W1 === 1 ? m + (v > 0.52 ? 1 : 0) : W1 === 2 ? 93 + (n > 0.45 ? 1 : 0) : W1 === 3 ? (v > 0.56 ? 92 : m + 4) : m + 3; W1 = 0; continue; }
    if (v * 0.6 + n * 0.5 + (d < 0.025 ? 0.1 : 0) + chop * (n > 0.62 ? 0.9 : -0.3) > foam) { NN[i] = 90 + (v > 0.6 ? 4 : 2); continue; }
    v = 0.44 + ((n - 0.5) * rough + (v - 0.5) * 0.3) * still + chop * (v - 0.5) - d * 0.12; NN[i] = m + (v < 0 ? 0 : v > 0.99 ? 4 : Math.floor(v * 5)); }
}
/* the spit gives way: a notch, then a slanting channel that widens while silt pours through; high tide builds the bar anew */
function breach(k, s) {
  var B = G.brk, i, q, w = s.br, a, b, F = G.fl, O = G.fb, n; for (i = 0; i < B.length; i++) { q = B[i]; F[q[0]] = O[q[0]] - 0.5 * clamp((w * 1.25 - q[1]) * 4, 0, 1); }
}
function plume(k, s) {
  var i, q, u, x, y, a = Math.min(1, s.br * 3) * s.bs, c, j, n; if (a < 0.03) return; c = wcol(4, 62, 52); q = mix(c, lit(MT[3].d[2], [0.95, 0.5, 0.6], 1.2), 0.55); for (i = 0; i < 26; i++) { u = m1(k.t * 0.11 + hsh(i * 3.1), 1); x = Math.round(60 + 25 * u + (hsh(i * 5.7) - 0.5) * 13 * u); y = Math.round(53 - 5.4 * u * (0.7 + 0.6 * hsh(i * 2.3)) + (hsh(i * 9.1) - 0.5) * 3); n = 2 + Math.floor(3 * (1 - u) * (0.5 + hsh(i))); for (j = 0; j < n; j++) if (x + j < W && G.wm[y * W + x + j]) px(x + j, y, i % 4 ? q : c, a * 0.85 * (1 - u)); }
}
function relight(A, B, L_, q, dim, CS, first) {
  var i, n, j = Y0 * W * 3, L, K; for (i = Y0 * W; i < NP; i++, j += 3) { n = NN[i]; if (n === 0 || n > 69) continue; L = L_[i] * dim; n *= 3; if (CS) L *= CS[i]; K = (1 - L) * q; L *= q; if (first) { fb[j] = A[n] * K + B[n] * L; fb[j + 1] = A[n + 1] * K + B[n + 1] * L; fb[j + 2] = A[n + 2] * K + B[n + 2] * L; } else { fb[j] += A[n] * K + B[n] * L; fb[j + 1] += A[n + 1] * K + B[n + 1] * L; fb[j + 2] += A[n + 2] * K + B[n + 2] * L; } }
}

/* water gives back the sky: far off the glow over the horizon, close by the height above us; the sun, the moon or the cloud lays its road on it */
function mirror(s, F, CS) {
  var R = G.rv, q, i, j, n, m, h, y, L = R.length, su = smooth01(P.su, 0.3, 0.85), w1 = s.hw[1] * (0.12 + 0.75 * su), w2 = s.hw[2] * (0.14 + 0.62 * su), w3 = P.th * (0.12 + 0.12 * P.dk) + F.a * 0.5, A = SK[1] ? SK[1][4] : [0, 0, 0], B = SK[2] ? SK[2][4] : [0, 0, 0], D = [250, 222, 236], p, r = new Float32Array(64 * 3), a, c0 = 1e-7, c1 = 1e-7, c2 = 1e-7, z; w1 = Math.min(0.9, w1);
  for (y = HY; y < H; y++) { a = HY - 2.5 - (y - HY) * 0.44; j = Math.floor(a); a -= j; for (z = 0; z < 3; z++) r[y * 3 + z] = SR[j * 3 + z] * (1 - a) + SR[j * 3 + 3 + z] * a; }
  for (q = 0; q < L; q++) { i = R[q]; n = NN[i]; if (n < 70) continue; y = i >> 7; m = MJ[n]; h = 1 - m; p = PJ[n]; j = n * 3; y *= 3; a = 0.9 + p * 0.22; if (CS) h *= 1 - (1 - CS[i]) * 0.55; c0 = BW[j] * h + r[y] * m * a; c1 = BW[j + 1] * h + r[y + 1] * m * a; c2 = BW[j + 2] * h + r[y + 2] * m * a;
    if (w1 > 0.003) { a = Math.min(0.92, w1 * G.p1[i] * p * 1.5); c0 += (A[0] - c0) * a; c1 += (A[1] - c1) * a; c2 += (A[2] - c2) * a; } if (w2 > 0.003) { a = Math.min(0.92, w2 * G.p2[i] * p * 1.6); c0 += (B[0] - c0) * a; c1 += (B[1] - c1) * a; c2 += (B[2] - c2) * a; } if (w3 > 0.003) { a = Math.min(0.8, w3 * G.p3[i] * p * 1.5); c0 += (D[0] - c0) * a; c1 += (D[1] - c1) * a; c2 += (D[2] - c2) * a; }
    j = i * 3; fb[j] = c0; fb[j + 1] = c1; fb[j + 2] = c2; }
}
var CSH = new Float32Array(NP);
function cloudShade(s) { var x, y, i = Y0 * W, q = 0, L, g, off = s.dd * 0.5, sh = P.sh; for (y = Y0; y < H; y++) for (x = 0; x < W; x++, i++) { if (!(x & 1)) q = shadeAt(x, y, off); L = (x - s.sunx - (y - 42) * 0.2) / 19; g = (y - 42) / 9; g = L * L + g * g; CSH[i] = 1 - sh * Math.min(0.95, q) * (g > 1.2 ? 1 : smooth01(g, 0.7, 1.2)) * 0.66; } }
function land(k, s, F) {
  var h, one = true, cs = P.sh > 0.01 ? CSH : null; pals(); wear(); fronts(k, s); breach(k, s); river(s.wp, k.t); combed(s, k.t); if (cs) cloudShade(s);
  for (h = 0; h < 3; h++) if (s.hw[h] > 0.001) { relight(PA[h], PB[h], G.L[h], s.hw[h], h ? 1 : 1 - P.ld, cs, one); one = false; } mirror(s, F, cs);
}
/* colours of moving water: tone 0..4 of the channel, 5 foam */
function wcol(j, x, y) { var i = clamp(Math.round(y), HY, 63) * W + clamp(Math.round(x), 0, 127), n = j === 5 ? 94 : 70 + j, r = [1e-7, 1e-7, 1e-7], t, m = MJ[n], a = Math.min(0.9, (s1 * G.p1[i]) * PJ[n]), b = Math.min(0.9, s2 * G.p2[i] * PJ[n]), sr = clamp(Math.floor(HY - 2.5 - (y - HY) * 0.44), 0, 21) * 3; for (t = 0; t < 3; t++) { r[t] = BW[n * 3 + t] * (1 - m) + SR[sr + t] * m; if (a > 0.01) r[t] += (SK[1][4][t] - r[t]) * a; if (b > 0.01) r[t] += (SK[2][4][t] - r[t]) * b; } return r; }
var s1 = 1e-9, s2 = 1e-9;
/* the sea breaks at the mouth: long level lines that rise, whiten and spread toward the land, one after the other; higher and more of them in a storm */
function surf(k, s) {
  var x, n, u, y, v, a, c = wcol(5, 60, 28), g = mix(c, '#c8fff4', 0.35 * HWT[2]), d = wcol(0, 50, 25), t = k.t, N = 3, amp = clamp(P.fo * 0.9 + 0.35 - P.fg * 0.35, 0.15, 1.3), Y, j, big = P.sg * 1.3 + P.bl * 0.4;
  for (n = 0; n < N; n++) { u = m1(s.wv / 9 + n / N, 1); for (x = 0; x < 128; x++) { v = sm_(G.nb, x * 0.8 + n * 71 + Math.floor(s.wv / 9 + n / N) * 37, 7 + n * 9 + u * 3); a = clamp((v - 0.56 + 0.22 * amp + 0.16 * Math.sin(u * PI)) * 6, 0, 1) * Math.min(1, u * 5, (1 - u) * 6); if (a < 0.12) continue; Y = 23.6 + 5.6 * u * (0.9 + 0.1 * u) + 0.7 * Math.sin(x * 0.07 + n) * u; y = Math.round(Y); if (y > 31 || !G.wm[y * W + x]) continue; px(x, y, g, a * (0.55 + 0.4 * u)); if (big > 0.2 && v > 0.52 && y > 23) { px(x, y - 1, g, a * big * 0.8); if (G.wm[y * W + W + x]) px(x, y + 1, d, a * Math.min(0.8, big)); } } }
}
function puffs_(j, a, c) { fb[j] += (c[0] - fb[j]) * a; fb[j + 1] += (c[1] - fb[j + 1]) * a; fb[j + 2] += (c[2] - fb[j + 2]) * a; }
function haze(c) { var i, j, a, h = P.hz * 0.75; for (i = 0, j = 0; i < NP; i++, j += 3) { a = Math.floor(h * G.z[i] * 16) / 16; if (a > 0.02) puffs_(j, a, c); } }
/* fog lies on the water, thick in the channels; reeds stand in it to the hips and the trees rise clear of it. Thin evening mist creeps in the same way, from the sea up the channels */
function fogs(c, t, mi, fr) {
  var i = Y0 * W, j = i * 3, x, y, a, nz = 1e-9, f = P.fg, hz = P.hz * 0.75, zz = f * 0.95, z = G.z, nb = G.nb, st = G.st, hi = G.hi, LR = G.lr, b, n2 = 1e-9, low;
  for (y = Y0; y < H; y++) for (x = 0; x < W; x++, i++, j += 3) { if (!z[i]) continue; if (!(x & 1)) { nz = sm_(nb, x - t * 1.3, y * 0.6 + 20) - 0.5; n2 = sm_(st, x - t * 2, y * 1.3) - 0.5; } low = 1 - hi[i]; if (low < 0) low = 0; a = z[i] * hz; if (f > 0.01 && hi[i] !== 0.9) a += zz * (0.04 + 0.5 * z[i]) + f * (0.7 * nz + 0.34 * n2 + 0.52 * low - 0.05) * (y < 48 ? 1 : 1 - (y - 48) * 0.034);
    if (y < 22) a *= (y - 12) * 0.1;
    if (mi > 0.01 && y > 24) { b = (LR[i] - fr) / 26; b = b < 0 ? 0 : b > 1 ? 1 : b; a += mi * b * (low - 0.25) * clamp(0.62 + nz * 2.2 + n2, 0, 1); } if (a > 0.93) a = 0.93; a = Math.floor(a * 16) / 16; if (a > 0.02) puffs_(j, a, c); }
}
function mist(k, s) { var u = m1(k.t / 74 + 0.3, 1), mi = (s.hw[1] * 0.75 + s.hw[2] * 0.5) * (s.wt.clear + s.wt.cloudy * 0.8 + s.wt.lightning * 0.6 + s.wt.partly * 0.7), fr; mi *= smooth01(u, 0, 0.2) * (1 - smooth01(u, 0.7, 0.97)); fr = LSEA - 200 * smooth01(u, 0, 0.55); if (P.fg > 0.01 || mi > 0.01) fogs(CUR[5], k.t, mi, fr); else if (P.hz > 0.01) haze(CUR[5]); }

/* ---- single stalks on the brows of the beds, and the grass at our feet ---- */
var RB = [0, 1, 2, 3].map(function (i) { return { d: C(['#3c8c6c', '#5cac68', '#8cc868', '#c4dc80'][i]), y: C(['#a08c5c', '#c0a860', '#d8c470', '#f0e098'][i]), l: C(['#347c6c', '#4c9c6c', '#74b870', '#a8d088'][i]) }; }), PLU = C('#f4dcd0');
function reedcols(z, near) { var o = [], i, f = clamp(P.fg * (z * 0.6 - 0.04) + P.hz * z * 0.7, 0, 0.9), b, c, L = near ? [[0.75, 0.12, 0.2], [0.9, 0.2, 0.35], [0.96, 0.5, 0.6], [1, 0.85, 0.9]] : [[0.72, 0.05, 0.14], [0.85, 0.14, 0.26], [0.95, 0.34, 0.5], [1, 0.8, 0.85]]; for (i = 0; i < 4; i++) { b = RB[i]; c = mix(mix(b.d, b.l, P.lu * 0.8), b.y, P.dr * 0.75); if (P.cold > 0.02) c = mix(c, ['#5c7c84', '#84a098', '#b0bca0', '#dcd8b8'][i], P.cold * 0.55); c = lit(c, L[i], 1.35); if (P.dk > 0.02) { verd(c, 0, 1, HWT[1] * (1 - P.cold)); verd(c, 0, 2, HWT[2] * (1 - P.cold)); } o.push(mix(c, CUR[5], clamp(f * (1.25 - i * 0.22), 0, 0.93))); } o.push(mix(lit(PLU, L[3], 1.3), CUR[5], f * 0.6)); o.push(mix(white([1, 0.75, 0.85]), CUR[5], f * 0.6)); return o; }
function stalk(r, cs, b, sn) { var h = Math.max(1, Math.round(r.h)), j, u, x, c, y = Math.round(r.y) - 1; for (j = 0; j < h; j++) { u = (j + 1) / h; x = Math.round(r.x + b * u * u); if (x < 0 || x >= W || y - j >= H) continue; c = j >= h - 1 ? (sn > r.b ? cs[5] : r.b > 0.8 ? cs[4] : cs[3]) : u > 0.5 ? cs[2] : cs[1]; u = ((y - j) * W + x) * 3; fb[u] = c[0]; fb[u + 1] = c[1]; fb[u + 2] = c[2]; } }
function bend(s, k, x, y) { return P.bl * (0.18 + 0.95 * gust(s, x + (y - 40) * 0.8)) + 0.12 * Math.sin(k.t * 1.1 + x * 0.21 + y); }
function stalks(k, s, R, near) { var i, r, cs = null, last = -99, sn = clamp((P.sn - 0.3) * 1.3, 0, 1) * 0.85 + P.sl * 0.3 + P.ha * 0.25, z; for (i = 0; i < R.length; i++) { r = R[i]; if (!near && P.lv > r.f + 0.02) continue; z = near ? 0.03 : 0.72 - (r.y - HY) * 0.021; if (Math.abs(r.y - last) > 3) { last = r.y; cs = reedcols(z, near); } stalk(r, cs, bend(s, k, r.x, r.y) * r.h * 0.9, sn); } }

/* ---- the great fig over the brink: wood stands, leaves toss ---- */
var FIG = [['#2f7466', '#418a68', '#5aa56c', '#84c476', '#c0e494'], ['#7a6078', '#947484', '#b0908e', '#cfb0a4', '#ecd8c4']].map(function (l) { return l.map(C); }), FIY = ['#7c8c58', '#98a060', '#b4b46c', '#d0cc80', '#ece4a8'].map(C);
function fig(k, s, F) {
  var M = G.tm, FX = G.fx, CP = G.cp, TS = G.ts, x, y, i, j, m, c, f, g, dx, dy, a, t = k.t, cs = [], n, w, l, bl = P.bl, SN = P.sn > 0.02 ? P.sn * 1.15 : 0, SL = P.sl * 0.75, HA = P.ha * 0.6, wh = white([0.95, 0.4, 0.6]), wd = mix(wh, '#7898c8', 0.3), fg = P.fg * 0.1 + P.hz * 0.05, su = 0.4 + 0.6 * P.su, q;
  for (n = 0; n < 2; n++) for (i = 0; i < 10; i++) { l = i % 5; c = FIG[n][l]; if (!n) c = mix(mix(c, FIY[l], P.dr * 0.3), scl(c, 0.86), P.lu * 0.7); else c = scl(c, 1 - 0.16 * P.lu); w = i > 4; c = lit(c, w ? [1, 0.95 * su, 0.95 * su] : [0.6 + 0.1 * l, 0.03 + 0.05 * l * l * 0.5, 0.1 + 0.07 * l], 1.2); if (P.dk > 0.02 && !n) { verd(c, 0, 1, HWT[1] * (w ? 0.2 : 1)); verd(c, 0, 2, HWT[2] * (w ? 0.5 : 1)); } if (w && F.a > 0.01) c = mix(c, [246, 232, 255], F.a * 0.5); cs.push(mix(c, CUR[5], fg)); }
  for (x = TOX - 3; x < W; x++) { g = bl * (0.7 + 2.3 * gust(s, x)); for (y = 0; y < TH; y++) { i = y * TW + Math.max(0, x - TOX); f = FX[i]; if (f > 0) { q = CP[i]; dx = Math.round(f * (g + (0.55 + bl * 0.5) * Math.sin(t * (0.9 + bl * 1.6) + q))); dy = Math.round(f * ((0.5 + 0.5 * bl) * Math.sin(t * (0.7 + bl * 1.3) + q * 1.7 + 1) - g * 0.2 + (P.sn + P.sl * 0.6 + P.lc * 0.6) * 0.9)); } else dx = dy = 0;
    m = x - dx - TOX; if (m < 0 || m >= TW) continue; n = y - dy; if (n < 0) n = 0; if (n >= TH) continue; j = n * TW + m; m = M[j]; if (m < 0) continue; w = m > 15; if (w) m -= 16; if (y > brink(x) + 1 && x > 100) continue;
    a = TS[j]; if (a < SN) c = m < 5 && (j & 3) === 0 ? wd : wh; else if (a < SL && (j * 7 & 3)) c = wd; else if (a < HA && (j * 5 & 3) === 1) c = wh; else c = cs[m < 5 ? (w ? 5 + m : m) : (w ? 15 : 10) + m - 8]; i = (y * W + x) * 3; fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; } }
  c = cs[11]; w = cs[17]; for (i = 0; i < G.roots.length; i++) { q = G.roots[i]; for (j = 0; j < q[2]; j++) { a = j / q[2]; px(q[0] + a * a * (bl * (1 + 4 * gust(s, q[0])) + Math.sin(t * 1.1 + i * 2) * 1.1), q[1] + j, j > q[2] - 3 ? w : c, 0.95); } }
}
/* ---- the empty boat on its post: it lies down the stream, and swings round when the bore runs in ---- */
function boatmove(k, s) { var want = 0.52 + 0.1 * Math.sin(k.t * 0.5) + 0.05 * Math.sin(k.t * 1.3), f = 0, u = s.bore, d; if (P.sg < 0.4 && u > 0.93 && u < 1) f = 1; if (s.fld > 0) { s.fld -= k.dt; f = 1; } if (f && u < 1) s.fld = 16; if (P.sg > 0.4) f = 1; s.turn = clamp(s.turn + (f ? k.dt / 7 : -k.dt / 9), 0, 1); d = smooth01(s.turn, 0, 1) * 3.0; s.ba = want - d + (P.sg + P.mu * 0.4 + P.bl * 0.3) * 0.14 * Math.sin(k.t * 1.7); s.bob = Math.sin(k.t * (1.1 + P.bl * 0.9 + P.sg * 0.8)) * (0.25 + 0.4 * P.bl + 0.9 * P.sg + 0.3 * P.mu); if (u > 0.92 && u < 0.98) s.bob -= Math.sin((u - 0.92) / 0.06 * PI) * 2 * (1 - P.ic); }
var BP = [72, 57];
function boat(k, s) {
  var a = s.ba, ca = Math.cos(a), sa = Math.sin(a), R = 8.4, cx = BP[0] + ca * R, cy = BP[1] - sa * R * 0.42 + s.bob * 0.5 + (0.55 - P.lv) * 2.5, x, y, u, v, w, j, c, hull = tint('#fcc840', [0.95, 0.5, 0.65]), hul2 = tint('#3858b0', [0.7, 0.2, 0.4]), rim = tint('#fff4d8', [1, 0.95, 0.95]), ins = tint('#b08474', [0.7, 0.16, 0.3]), th = tint('#e8c49c', [0.95, 0.6, 0.7]), sh = wcol(0, cx, cy), sn = P.sn > 0.3 ? white([0.95, 0.5, 0.7]) : null, post = tint('#a88880', [0.8, 0.2, 0.35]), rp = tint('#f4e4c4', [0.9, 0.6, 0.7]);
  function hw(u) { return u < -1 || u > 1 ? -1 : 2.7 * Math.pow(1 - Math.pow(Math.abs(u), u < 0 ? 2.1 : 3.4), 0.7); }
  for (j = 3; j >= 0; j--) for (y = Math.floor(cy - 6); y < cy + 7; y++) for (x = Math.floor(cx - 9); x < cx + 10; x++) { u = (x - cx); v = (y + j * 0 - (j === 3 ? 2 : j === 2 ? 1 : 0) - cy + 0) / 0.46; w = u * ca - v * sa; v = u * sa + v * ca; w = w / 7.2; u = hw(w); if (u < 0 || Math.abs(v) > u) continue; if (j === 0) continue; if (j === 3) px(x, y, sh, 0.6); else if (j === 2) px(x, y, hul2); else px(x, y, hull); }
  for (y = Math.floor(cy - 7); y < cy + 6; y++) for (x = Math.floor(cx - 9); x < cx + 10; x++) { u = x - cx; v = (y + 1.2 - cy) / 0.46; w = (u * ca - v * sa) / 7.2; v = u * sa + v * ca; u = hw(w); if (u < 0 || Math.abs(v) > u) continue; c = Math.abs(v) > u - 0.95 || Math.abs(w) > 0.86 ? rim : Math.abs(w + 0.34) < 0.1 || Math.abs(w - 0.36) < 0.1 ? th : ins; if (sn && c !== ins) c = sn; else if (sn && (x + y & 1)) c = sn; px(x, y, c); }
  /* post and line */
  x = BP[0]; y = Math.round(BP[1] - (P.lv - 0.55) * 1.5); for (j = 0; j < 7; j++) { px(x, BP[1] + 1 - j, j === 6 ? (sn || rp) : post); px(x + 1, BP[1] + 1 - j, scl(post, 0.78)); } px(x - 1, BP[1] + 2, sh, 0.7); px(x + 2, BP[1] + 2, sh, 0.7);
  u = BP[0] + ca * 1.6; v = cy + sa * 6.6 * 0.46 - 1.6; line_(x, BP[1] - 3, u, v, rp, 0.9);
}
function line_(x0, y0, x1, y1, c, a) { var n = Math.max(1, Math.round(Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0)))), i; for (i = 0; i <= n; i++) px(x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n, c, a); }
/* the lip of the nearing wave, torn by the wind, over its steep dark face */
function crests(k, s) {
  var h, x, y, v, a, c, d, S_, e, nb = G.nb, wm = G.wm, t = k.t; for (h = 0; h < 4; h++) { a = Math.min(1, BA[h]); S_ = SZ[h]; if (a < 0.05 || S_ < 0.9) continue; y = clamp(YF[h * W + 50], HY, 63); c = mix(wcol(5, 50, y), white([1, 0.7, 0.85]), 0.6); d = scl(wcol(0, 50, y), 0.8);
    for (x = 0; x < W; x++) { y = Math.round(YF[h * W + x]); if (y < 36 || y > 64 || y < 64 && !wm[y * W + x]) continue; v = sm_(nb, x * 5 + h * 50, t * 4 + h * 9); e = Math.round(S_ * 1.5); if (y + 1 < H && wm[(y + 1) * W + x]) { px(x, y + 1, d, 0.75 * a); if (e > 1 && y + 2 < H) px(x, y + 2, d, 0.45 * a); } px(x, y, c, 0.9 * a); if (v > 0.42 && wm[(y - 1) * W + x]) px(x, y - 1, c, 0.85 * a); if (v > 0.66 && S_ > 1.1) { px(x, y - 2, c, 0.8 * a); if (v > 0.76) px(x + 1, y - 3, c, 0.7 * a); } if (v < 0.34 && y + 1 < H) px(x, y + 1, c, 0.8 * a); } }
}
/* ---- four flamingos on their way along the delta: neck and legs stretched out, wings beating, each in its own time ---- */
var FLB = [['.....k.........', '.....kw........', '.....www.......', '....pwwwp......', 'lllpppppppnnnh.', '......pp.....hk'], ['...kww.........', '....kwww.......', 'lllppwwpppnnnh.', '.....ppp.....hk'], ['lllpppppppnnnh.', '....pwwwp....hk', '.....www.......', '.....kw........', '.....k.........'], ['...kww.........', '....kwww.......', 'lllppwwpppnnnh.', '.....ppp.....hk']], FLT = [4, 2, 0, 2], FOF = [[0, 0], [-19, -4], [-39, 2], [-57, -3]];
function flies(s) { var q = s.sc; return q === 'clear' || q === 'partly' || q === 'windy' || q === 'cloudy' || q === 'fog' || q === 'rain'; }
function flockmove(k, s) {
  var f = s.fl, dt = k.dt; if (!f) f = s.fl = { x: 1e-9, on: false, w: 1.501, n: 0, d: 1, v: 13.001 };
  if (f.on) { f.v += ((flies(s) ? 13 : 24) - f.v) * Math.min(1, dt); f.x += f.v * dt; if (f.x > (f.d > 0 ? 162 : 206)) { f.on = false; f.w = 9 + 8 * hsh(++f.n * 3.7); } return; }
  if (!flies(s) || s.ka < 5) return; f.w -= dt; if (f.w < 0) { f.on = true; f.d = f.n % 2 ? -1 : 1; f.x = f.d > 0 ? -16 : 10; }
}
function flock(k, s) {
  var f = s.fl, i, r, c, R, x, y, q, z, C5, pal, X, h, t = k.t; if (!f.on) return; z = clamp(P.fg * 0.34 + P.hz * 0.3, 0, 0.8); C5 = CUR[5];
  pal = { p: tint('#ffb4c0', [1, 0.75, 0.95]), n: tint('#ff90a8', [1, 0.7, 0.9]), h: tint('#ffb4c0', [1, 0.8, 1]), w: tint('#f0587c', [1, 0.6, 0.75]), k: tint('#503850', [0.8, 0.2, 0.3]), l: tint('#e87c90', [1, 0.5, 0.7]) }; if (z > 0.02) for (c in pal) pal[c] = mix(pal[c], C5, z);
  for (i = 0; i < 4; i++) { x = Math.round(f.x + FOF[i][0]); if (x < -16 || x > 140) continue; h = Math.floor(m1(t * (1.75 + 0.13 * i) + i * 0.37, 1) * 4); R = FLB[h]; y = Math.round(20 + FOF[i][1] - 5 * Math.sin((f.x + FOF[i][0]) / 128 * 2.4 + 0.3) + 0.8 * Math.sin(t * 0.9 + i * 2)) - FLT[h];
    for (r = 0; r < R.length; r++) for (c = 0; c < 15; c++) { q = R[r].charAt(c); if (q === '.') continue; X = f.d > 0 ? x + c : 127 - x - c; if (X < 102) px(X, y + r, pal[q]); /* beyond, the great limb hides them */ } }
}
/* the light on the far point turns slowly: it swells and sinks, and lies on the water */
function beacon(k, s) {
  var c = lit(MT[2].d[1], [1, 0.5, 0.65], 1.3), r = tint('#e85c5c', [0.95, 0.4, 0.5]), z = clamp(P.fg * 0.75 + P.hz * 0.55, 0, 0.85), a = s.lm * Math.pow(0.5 + 0.5 * Math.sin(k.t * 0.8), 2), j; c = mix(c, CUR[5], z); r = mix(r, CUR[5], z); for (j = 0; j < 6; j++) { px(13, 14 + j, j === 2 || j === 3 ? r : c); px(14, 14 + j, scl(j === 2 || j === 3 ? r : c, 0.86)); } px(13, 13, r); px(14, 13, r); if (s.lm > 0.02) { px(13, 14, '#ffe8a0', s.lm); px(14, 14, '#ffe8a0', s.lm); puff(13.5, 14, 7 + 3 * P.fg, '#ffd890', a * 0.6); for (j = 23; j < 29; j++) px(13 + (j % 2), j, '#ffe0a0', a * 0.55 * (1 - (j - 23) / 7)); }
}
/* ---- falling things ---- */
function inn(x, y) { return false; }
function falling(k, s) { if (P.rn > 0.02 || s.rn) rain_(k, s); if (P.st > 0.02 || P.fk > 0.02 || s.fk) flakes(k, s); if (P.hl > 0.02 || s.hb) hail_(k, s); if (P.bl > 0.2 || s.lf) seeds(k, s); }
function rain_(k, s) {
  var i, q, j, a, dt = k.dt, R = s.rn || (s.rn = []), c = mix(white(0.95), '#dce8ff', 0.35), n, sl, Lh, x, y, g, X, Y, rn = clamp((P.rn - 0.1) * 1.12, 0, 1);
  if (!R.length) for (i = 0; i < 130; i++) R.push({ x: hsh(i * 3.3) * 150 - 20, y: hsh(i * 5.1) * 70, g: 30 + hsh(i * 9.7) * 34, on: s.first && hsh(i * 1.9) < rn, r: hsh(i * 1.9), d: i % 3 });
  g = s.rg || (s.rg = []); sl = Math.min(0.85, P.bl * 0.62) + 0.04; for (i = 0; i < 130; i++) { q = R[i]; a = (q.d ? 58 : 44) * (0.9 + q.r * 0.2); q.y += a * dt; q.x += a * sl * dt; if (q.y > q.g) { if (q.on && q.x > 0 && q.x < W) g.push([Math.floor(q.x), Math.floor(q.g), 0]); q.y = -4 - Math.random() * 14; q.x = Math.random() * (W + 34 * sl * 2) - 60 * sl; q.g = 29 + Math.random() * 35; q.on = Math.random() < rn; } if (!q.on) continue; Lh = Math.round((q.d ? 4 : 2) + P.lc * 4); for (j = 0; j < Lh; j++) { x = Math.floor(q.x - j * sl); y = Math.floor(q.y - j); if (x >= 0 && x < W && y >= 0 && y < H && true) bl3((y * W + x) * 3, c, (q.d ? 0.6 : 0.34) * (1 - j / Lh * 0.6) * (y > 21 && y < 31 ? 0.5 : 1)); } }
  if (g.length > 40) g.splice(0, g.length - 40); for (i = g.length - 1; i >= 0; i--) { q = g[i]; q[2] += dt * 1.6; if (q[2] >= 1) { g.splice(i, 1); continue; } n = q[1] * W + q[0];  if (G.wm[n]) { a = 1 + Math.floor(q[2] * 2.4); Y = 0.75 * (1 - q[2]); if (q[2] < 0.25) { px(q[0], q[1], c, 0.95); px(q[0], q[1] - 1, c, 0.7); } for (j = -1; j < 2; j += 2) { X = q[0] + j * a; if (X >= 0 && X < W && G.wm[q[1] * W + X]) px(X, q[1], c, Y); } } else if (q[2] < 0.45 && q[1] > 40) { px(q[0] - 1, q[1] - 1, c, 0.6); px(q[0] + 1, q[1] - 1, c, 0.6); } }
}
function flakes(k, s) {
  var i, q, dt = k.dt, t = k.t, n, x, y, st = clamp((P.st - 0.25) * 1.35, 0, 1), fk = clamp((P.fk - 0.25) * 1.35, 0, 1), F = s.fk || (s.fk = []), wc = mix(white(0.95), '#ffffff', 0.4), sc_ = mix(wc, CUR[5], 0.15); if (!F.length) for (i = 0; i < 90; i++) F.push({ x: hsh(i * 4.1) * W, y: hsh(i * 6.3) * 64, on: !s.first ? 0 : hsh(i * 2.3) < fk ? 1 : i < 64 && hsh(i * 2.3) < st ? 2 : 0, v: 6 + hsh(i) * 5, b: i % 3 === 0 });
  for (i = 0; i < 90; i++) { q = F[i]; q.y += dt * (q.on === 2 ? 30 : q.v); q.x += dt * (1 + P.bl * 26) * (q.on === 2 ? 3 : 1); x = Math.floor(clamp(q.x, 0, 127)); y = Math.floor(clamp(q.y, 0, 63)); if (q.y > (q.b ? 63 : 50 + 13 * hsh(i * 8)) || q.y > 0 && G.wm[y * W + x] && q.on === 1 && hsh(i * 3 + Math.floor(q.y)) > 0.8) { q.y = -2 - Math.random() * 8; q.x = Math.random() * 134 - 5; n = Math.random(); q.on = n < fk ? 1 : i < 64 && Math.random() < st ? 2 : 0; } if (!q.on) continue; x = q.x + (q.on === 1 ? Math.sin(t * 0.8 + i) * 2 : 0); y = q.y; if (inn(Math.floor(x), Math.floor(y))) continue; if (q.on === 2) { px(x, y, sc_, 0.9); px(x, y - 1, sc_, 0.6); if (q.b) { px(x + 1, y, sc_, 0.8); px(x, y - 2, sc_, 0.35); } } else { px(x, y, wc, 0.95); if (q.b) { px(x + 1, y, wc, 0.8); px(x, y + 1, wc, 0.8); px(x + 1, y + 1, wc, 0.6); } } }
}
function hail_(k, s) {
  var i, q, dt = k.dt, n, x, g = s.rg || (s.rg = []), wc = mix(white(0.95), '#ffffff', 0.4), wd = mix(wc, '#90b0d0', 0.4), hl = clamp((P.hl - 0.25) * 1.35, 0, 1), Q = s.hb || (s.hb = []); if (!Q.length) for (i = 0; i < 42; i++) Q.push({ x: hsh(i * 4.7) * W, y: hsh(i * 5.9) * 60 - 4, g: 0, v: 58, b: 0, k: 1e-9, on: s.first && hsh(i * 3.9) < hl });
  for (i = 0; i < 42; i++) { q = Q[i]; if (!q.g) { q.g = q.x > 100 ? Math.max(brink(q.x) + 1, 63 - hsh(i * 8.1 + q.x) * 12) : 32 + hsh(i * 8.1 + q.x) * 30; } q.v += 130 * dt * (q.b ? 1 : 0); q.y += q.v * dt; q.x += dt * (q.b ? q.k : 7); if (q.y >= q.g && q.v > 0) { x = clamp(Math.floor(q.x), 0, 127); n = Math.floor(clamp(q.g, 0, 63)) * W + x; if (q.b < 2 && !G.wm[n]) { q.y = q.g; q.b++; q.v = q.b === 1 ? -34 : -18; q.k = (Math.random() - 0.5) * 26 + (q.g < 34 ? -14 : 0); } else { if (q.on && G.wm[n]) g.push([x, Math.floor(q.g), 0]); q.y = -3 - Math.random() * 30; q.x = Math.random() * W; q.g = 0; q.v = 58; q.b = 0; q.on = Math.random() < hl; } } x = Math.floor(q.x); n = Math.floor(q.y); if (!q.on || inn(x, n) || inn(x + 1, n) || inn(x, n + 1) || inn(x + 1, n + 1)) continue; px(q.x, q.y, '#ffffff', 1); px(q.x + 1, q.y, wc, 1); px(q.x, q.y + 1, wc, 1); px(q.x + 1, q.y + 1, wd, 1); }
  if (P.rn < 0.02) rings(k, g, wc);
}
function rings(k, g, c) { var i, q, a, j, X, Y; if (g.length > 40) g.splice(0, g.length - 40); for (i = g.length - 1; i >= 0; i--) { q = g[i]; q[2] += k.dt * 1.6; if (q[2] >= 1) { g.splice(i, 1); continue; } a = 1 + Math.floor(q[2] * 2.4); Y = 0.8 * (1 - q[2]); if (q[2] < 0.3) { px(q[0], q[1] - 1, c, 0.95); px(q[0], q[1] - 2, c, 0.7); } for (j = -1; j < 2; j += 2) { X = q[0] + j * a; if (X >= 0 && X < W && G.wm[q[1] * W + X]) px(X, q[1], c, Y); } } }
/* plumes of the reeds and dry leaves on the wind */
function seeds(k, s) {
  var i, q, dt = k.dt, t = k.t, a, c, j, Z = s.lf || (s.lf = []); if (!Z.length) for (i = 0; i < 12; i++) Z.push({ x: hsh(i * 3.1) * 150, y: 24 + hsh(i * 7.9) * 30, on: s.first && hsh(i * 5.5) < P.bl }); var lc = [lit(C('#fff0d8'), 0.8), lit(C('#f4d890'), 0.8), lit(C('#ffe4e0'), 0.8)];
  for (i = 0; i < 12; i++) { q = Z[i]; a = 16 + 34 * gust(s, q.x); q.x += a * dt * (0.8 + 0.4 * hsh(i)); q.y += (Math.sin(t * 1.6 + i * 2) * 7 + 1) * dt; if (q.x > 132) { q.x = -4 - Math.random() * 30; q.y = 22 + Math.random() * 32; q.on = Math.random() < (P.bl - 0.3) * 1.5; } if (!q.on || inn(Math.floor(q.x), Math.floor(q.y))) continue; c = lc[i % 3]; j = Math.floor(t * 4 + i) % 3; px(q.x, q.y, c); px(q.x + 1, q.y + (j === 1 ? 1 : 0), c); if (j === 2) px(q.x, q.y + 1, c); }
}
/* rain runs through the crown and off the brink in broken threads; ice hangs there in the cold */
var DRP = [[84, 23], [90, 23], [96, 19], [116, 26], [122, 27]];
function drips(k, s) {
  var i, q, y, v, w = clamp(P.wt * 1.5 - 0.6, 0, 1), c, e, n; if (w > 0.03) { c = mix(white(0.9), '#c8e0ff', 0.4); for (i = 0; i < DRP.length; i++) { q = DRP[i]; e = Math.min(63, q[0] > 100 ? brink(q[0]) : 46 + i * 5); for (y = q[1]; y < e; y++) { v = sm_(G.nb, 9 + i * 40, y * 3.2 - k.t * (40 + i * 3)); if (v > 0.74 - w * 0.12 - P.lc * 0.06) px(q[0] + Math.round(P.bl * (y - q[1]) * 0.12), y, c, 0.75); } } }
  if (P.sl > 0.05) { c = mix(white(0.95), '#c8e8ff', 0.35); for (i = 0; i < 9; i++) { n = hsh(i * 3.7); y = Math.floor(n * 4 * P.sl); for (e = 0; e < y; e++) px(85 + i * 4.6, 23 - (i > 2 && i < 6 ? 2 : 0) + e, c, 0.9); } }
}
W3.add({ id: 'riverdelta', name: 'River Delta', how: 'From a high bluff under a great fig the silver channels part and meet through emerald reeds and sandbars, down to a bright surf line; the tide comes and goes, a bore runs up the channels, a bank gives way, a pink ribbon of flamingos crosses', ev: [], draw: function (c, o) {
  var k = wk(c, o), s = c.st.rdl || (c.st.rdl = {}), f, i; if (!G) build(); k.s = s; state(k, s, o); tides(k, s); boatmove(k, s); flockmove(k, s);
  s1 = s.hw[1] * smooth01(P.su, 0.3, 0.85) * 0.9; s2 = s.hw[2] * smooth01(P.su, 0.3, 0.85) * 0.8;
  storm_(k, s); f = flash(k, s); P.ed = f.a * 0.9; heaven(k, s); clouds(k, s, f); land(k, s, f); beacon(k, s);
  if (s.bow !== undefined) { s.bow += k.dt; if (s.bow > 80) s.bow = undefined; } s.bi = clamp(s.bi + (s.bow > 5 && s.hr === 0 ? k.dt / 7 : -k.dt / 11), 0, 1); bow_(62, 46, 42, 6, smooth01(s.bi, 0, 1) * 0.6 * s.hw[0]);
  surf(k, s); plume(k, s); crests(k, s); mist(k, s); flock(k, s); stalks(k, s, G.tips, false);
  if (f.a > 0.01) for (i = Y0 * W; i < NP; i++) if (NN[i] && NN[i] < 70 && G.sh[i] > 3) bl3(i * 3, [240, 226, 255], f.a * 0.42);
  boat(k, s); stalks(k, s, G.blades, true); fig(k, s, f); drips(k, s); falling(k, s); s.first = false;
} });
