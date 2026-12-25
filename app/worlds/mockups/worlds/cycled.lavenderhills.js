/* Lavender Hills, twelve weathers, nobody about. The land is a real relief seen from a rise: ribbons of lavender as thick as rolled cloth start at our
   feet, curl over the brow and climb the next two hills. Behind them a honey stone farmhouse with blue shutters, a round dovecote, a still house with a
   copper at work, a well under a great umbrella pine, a village with a bell tower on its hill and a pale limestone mountain. Wind, light, water and snow
   run along the ribbons by a colour table. Weather and hour are eased numbers: s.wt weather weights, s.hw hour weights, s.g slow ground.
   The wind blows from right to left. */
var WX = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
/* materials, five shades dark to light; l = rain-wet, y = dry and electric */
var MT = [null,
  { d: ['#a0aad4', '#b4bcde', '#cacee4', '#dedee8', '#f4eee6'], l: ['#8494bc', '#94a4c8', '#a8b6d2', '#bcc8dc', '#d0dae6'] }, /* 1 limestone mountain */
  { d: ['#5a9c8c', '#6cb08c', '#82c48c', '#9cd48c', '#c0e49c'], l: ['#3c8c84', '#4ca484', '#60bc84', '#7cd088', '#a4e49c'], y: ['#7c9c90', '#94b094', '#aec498', '#c8d8a0', '#e4ecb4'] }, /* 2 green hill */
  { d: ['#b48c88', '#cca48c', '#e8c494', '#f8dca8', '#fff0cc'], l: ['#94809c', '#a894a8', '#bcacb4', '#d0c4c4', '#e4dcd8'] }, /* 3 stone wall */
  { d: ['#b0564c', '#c86850', '#e07c58', '#f09468', '#ffb488'], l: ['#94485c', '#a85460', '#c06464', '#d47c70', '#ec9c88'] }, /* 4 roof */
  { d: ['#5c5480', '#6c6490', '#8078a0', '#9890b4', '#b0a8c4'] },                                              /* 5 dark openings */
  { d: ['#64a470', '#78b878', '#92cc80', '#acdc8c', '#cceca4'], l: ['#449474', '#54a878', '#6cc080', '#8cd48c', '#b4e8a4'], y: ['#9ca484', '#b0b88c', '#c8cc98', '#dcdcac', '#f0ecc4'] }, /* 6 lane grass */
  { d: ['#d89c90', '#e4ac9c', '#eebca8', '#f4ccb4', '#fce0c8'], l: ['#8c84a4', '#9c94b0', '#aca4bc', '#c0b8c8', '#d8d0d8'] }, /* 7 path earth */
  { d: ['#5c84c4', '#7ca4d8', '#98c0e8', '#bcdcf4', '#f0fcff'] },                                              /* 8 puddle */
  { d: ['#a8b8e4', '#c0cef0', '#d6e2f8', '#ecf3ff', '#ffffff'] },                                              /* 9 snow, hail */
  { d: ['#8c98b4', '#a0acc4', '#b4c0d2', '#c8d4e0', '#e2ecf2'] },                                              /* 10 slush */
  { d: ['#4c5c94', '#6474a8', '#7c8cbc'] }];                                                            /* 11 window, by day */
MT[11].d.push('#98a8d0', '#b8c8e4');
MT.push({ d: ['#3c68b4', '#4c80cc', '#649ce4', '#80b4f4', '#acd4ff'] }, /* 12 blue shutters */ { d: ['#a05848', '#c47050', '#e89058', '#ffb474', '#ffe0a8'] }, /* 13 copper */ { d: ['#3c7c7c', '#4c9880', '#68b484', '#94d08c', '#c8eca0'] }, /* 14 pine needles */ { d: ['#8c88cc', '#9c94d8', '#aca0e0', '#c0b4ea', '#d8ccf4'] }, /* 15 lavender far off */ { d: ['#8c6074', '#a87480', '#c48c88', '#dca898', '#f4ccb4'] }); /* 16 bark */
MT.forEach(function (m) { if (m) for (var q in m) if (m[q].map) m[q] = m[q].map(C).map(dbl); });
/* the hero: blue violet to orchid pink; leaves in the furrow; by state */
var LV = { d: ['#5a4cbc', '#7258d0', '#966ce0', '#c08cf0', '#ecb8f8'], l: ['#363690', '#4a48b0', '#6860cc', '#9088e4', '#c0bcfc'], y: ['#7044bc', '#9054cc', '#b466d8', '#dc88e8', '#ffb8f0'], b: ['#585490', '#68649e', '#7c78b0', '#9490c0', '#b4b0d4'] },
  LF = { d: ['#48887c', '#60a480', '#88c48c'], l: ['#34707c', '#448c80', '#64ac8c'], y: ['#6c8c84', '#8cac8c', '#b4c89c'], b: ['#4c7484', '#5c8c8c', '#7ca89c'] };
[LV, LF].forEach(function (m) { for (var q in m) m[q] = m[q].map(C).map(dbl); });
function dbl(c) { return [c[0] + 1e-7, c[1] + 1e-7, c[2] + 1e-7]; }

/* bl wind, wa height of the waves, fg fog, hz haze, oc overcast, ms storm mass, th far thundercloud, lu rain-wet, dr dry, bt beaten flat, fl water,
   su sun or moon showing, sn snow, ha hail, sl slush, sh cloud shade, rn rain, hl hail, st sleet, fk flakes, ld dimmer land, lc hanging cloud */
var NUM = {
  clear: { bl: 0.12, wa: 0.75, su: 1 },
  partly: { bl: 0.16, wa: 0.35, su: 0.9, sh: 1 },
  windy: { bl: 1, wa: 1.5, su: 1 },
  cloudy: { bl: 0.1, wa: 0.5, oc: 0.85, ld: 0.04 },
  fog: { wa: 0.15, fg: 1, oc: 0.2, su: 0.35 },
  rain: { bl: 0.08, wa: 0.4, oc: 1, lu: 1, hz: 0.14, rn: 0.5, fl: 0.5, bt: 0.25 },
  downpour: { wa: 0.3, oc: 0.9, lu: 1, hz: 0.5, rn: 1, fl: 1.1, bt: 1, lc: 1, ld: 0.05 },
  hail: { bl: 0.12, wa: 0.4, oc: 0.35, su: 0.6, hl: 1, ha: 0.85, bt: 0.35, lu: 0.2 },
  sleet: { bl: 0.14, wa: 0.25, oc: 1.05, lu: 0.7, hz: 0.28, st: 1, sl: 1, fl: 0.62, bt: 0.7 },
  snow: { wa: 0.1, oc: 0.35, fk: 1, sn: 1, hz: 0.1, su: 0.3 },
  lightning: { bl: 0.02, wa: 0.3, dr: 1, th: 1 },
  storm: { bl: 0.9, wa: 1.4, oc: 0.5, ms: 1, lu: 0.85, rn: 0.8, fl: 0.75, hz: 0.12, bt: 0.75, ld: 0.3 }
};
var KEYS = ['bl', 'wa', 'fg', 'hz', 'oc', 'ms', 'th', 'lu', 'dr', 'bt', 'fl', 'su', 'sn', 'ha', 'sl', 'sh', 'rn', 'hl', 'st', 'fk', 'ld', 'lc'];
/* light of each weather by day, dusk, night: sky top, middle, foot | shade | light | air | cloud dark, cloud lit */
var LT = {
  clear: ['4a9cf0 90c8f8 fbeedc bcb8f0 fffcf0 dce4f4 b4c4ec ffffff', '34508c 9c94a8 ffd07c 645498 ffc488 d8a8a0 4c5488 ffd0a0', '0c1448 1c2c78 3c54ac 5454ac bcd0ff 4c5ca8 20306c 6074c0'],
  partly: ['3c88e4 7cb8f4 d4ecfa a8a0e4 fffae8 d4e0f4 9cb0e0 ffffff', '1c6480 7cb4a8 ffc8a0 565898 ffbc94 a8b0b4 386c88 ffa890', '162460 304494 6c88d0 545cac d0e0ff 6c80c0 34489c 94a8e8'],
  windy: ['2c80e0 64b4f4 c4ecfc b4b4f4 ffffee d0e8f8 a8c8f0 ffffff', '5c1c50 c83c50 ffb048 743c78 ffa878 e07c60 702c5c ff8c58', '0a2438 145060 40948c 3c688c b4f4e8 48888c 144450 64b4ac'],
  cloudy: ['a8b0cc bcc4d8 dcdce8 c4c4e0 ececf4 ccd0e4 949cc0 dcdfec', '4c5474 747c98 e8b4a0 7474a0 f0c8b8 98a0b8 485070 9098b4', '1e243c 343c58 646c90 5c6090 b8c4e4 606888 282c48 5c6484'],
  fog: ['d0d0e4 dcdae8 eae4ec ccc8e0 f6f0f4 e2deec c8c8dc f0ecf4', '5c4c70 a87c84 f8cc94 6c5884 ffd0a0 c09490 78607c f0c0a0', '20244a 4c5480 98a0b8 3c4074 e0e8ff 626a90 40486c 8c94b4'],
  rain: ['88a8c4 a8c4d4 dce8ec b4c8e4 e4f0f8 bccfdc 7c98b4 c0d4e0', '24405c 54708c ecb8a0 5c7ca4 e0ccc8 7c94a8 203850 607c98', '0c1c38 1a3c60 386c94 386094 98c0e8 40688c 0e2444 305478'],
  downpour: ['46686c 5c8484 88b0a8 7c9ca0 accac0 78a09c 34545c 5c807e', '1e2c4c 344c70 6c8cb0 546ca0 a4c0e8 6480a8 1a2644 4c6890', '0a1030 1c2858 40509c 4450a0 9cacf4 505c9c 101638 3c4884'],
  hail: ['4c98bc 94ccd8 f0f8e8 acc4e0 fcfff0 d4ecec 5c8cb4 e8f8f4', '283c5c 64747c f8e084 6068a0 ffe8a0 b8b8a0 2c3c5c b0a878', '102848 245c80 68acd0 4074a4 c8f0ff 609cbc 16385c 5ca0c4'],
  sleet: ['8890a4 a0a8b8 bcc0c8 a4a8c0 ccd0dc b0b4c4 747c94 b0b4c0', '40485c 686c80 b0a8b0 6c7090 ccc4cc 9094a4 383e50 848898', '181e2c 2c3444 5c6478 586088 b0bcd0 5c6478 1c2230 4c5468'],
  snow: ['a0bce8 c4d8f4 f0f0fa c0ccf0 ffffff dce4f6 b0c0e4 f8faff', '3c54b0 8c90dc ffc8d0 6c80d0 ffd0d8 b8b4e4 5468b8 f4c0d8', '1a2864 3454a4 7898dc 4c68bc d8e8ff 6888cc 34509c 8cace8'],
  lightning: ['6c80e4 b4b0f8 ffe8c8 b0acf0 fff4e4 dcccf4 6464b0 f0d0f4', '34186c a04498 ffb478 604898 ffc0a4 b86c98 2c1c54 d0708c', '1c1040 4c2870 a868b4 5c4898 d8b0f8 6c4890 241648 78509c'],
  storm: ['38445c 64748c f4e0a0 7c88ac ccd4e0 8490a8 34405c 7c8ca4', '141a34 443c54 f08848 545890 ffa494 685c74 1a1e38 74607c', '080e1e 1a2236 64686c 48528c b8ccf0 4c5468 0e1428 48546c']
};
for (var q0 in LT) LT[q0] = LT[q0].map(function (l) { return l.split(' ').map(function (h) { return C('#' + h); }); });

/* ---- the place ---- */
var G = null, VX = 84, FD = 99, YH = 20, FO = 110, CAM = 4.6;
function gs(a, b) { return Math.exp(-(a / b) * (a / b)); }
/* the relief: our own swell, a dip, then the left hill and the knoll of the house */
function relief(X, Z) { return 0.7 * gs(Z - 15, 6) * (1 - 0.7 * smooth01(X, -5, 7) + 0.8 * gs(X + 6.5, 3.5) - 0.5 * gs(X - 1, 2.5)) - 3.4 * smooth01(Z, 17, 29) + (3.7 * gs(X + 13, 13) + 2.35 * gs(X - 14, 14)) * smooth01(Z, 29, 50) - Math.max(0, Z - 53) * 0.12; }
/* which ribbon lies here: [number and place across it, field]; field 0 is grass, -1 the white track */
function ribbon(X, Z) {
  var e = 1.2 - (Z - 40) * 0.12, w;
  if (Z < 22.5) return [(X / (1 + Math.max(0, X + 1) * (Z - 9) * 0.011) + 0.2 * (Z - 9) - 4.6 * Math.sin((Z - 9) * 0.17 + 0.9)) / 1.8, 1];
  if (Z < 24.5) return [0, 0];
  w = X - e; if (w > -0.3 && w < 1.9) return [0, w > 0.1 && w < 1.5 ? -1 : 0];
  if (w < 0) return [(X * 0.8 + Z * 0.55 - 4.5 * Math.sin((Z - 30) * 0.09)) / 2.7, 2];
  if (Z > 44.5 || X > 8.2 && Z < 37.5) return [0, 0];
  return [(X - 0.12 * Z - 2.6 * Math.sin((Z - 26) * 0.11)) / 2.5, 3];
}
function crest(x) { return x < 57 ? 23.6 - 11.4 * Math.pow(x / 57, 1.9) + 0.9 * Math.sin(x * 0.42) * smooth01(x, 4, 12) * (1 - smooth01(x, 46, 56)) : x < 70 ? 12.2 + 7.2 * Math.pow((x - 57) / 13, 0.75) + 0.5 * Math.sin(x * 1.3) : 19.4 + 2.6 * smooth01(x, 70, 100) + 0.6 * Math.sin(x * 0.3); }
function farhill(x) { return 27.6 - 5.6 * Math.exp(-Math.pow((x - 17) / 11, 2)) - 2.2 * smooth01(x, 26, 48) + 0.5 * Math.sin(x * 0.17) - 1.2 * smooth01(x, 96, 124); }
var CHIM = [98, 18];
function build() {
  G = { m: new Uint8Array(NP), sh: new Uint8Array(NP), z: new Float32Array(NP), az: new Float32Array(NP), sn: new Float32Array(NP), ha: new Float32Array(NP), sl: new Float32Array(NP), fl: new Float32Array(NP), ph: new Uint8Array(NP), q: new Uint8Array(NP), tx: new Float32Array(NP), wp: new Float32Array(NP), sx: new Float32Array(NP), sy: new Uint8Array(NP), tl: new Float32Array(NP), fz: new Float32Array(NP),
    L: [new Float32Array(NP), new Float32Array(NP), new Float32Array(NP)], st: new Float32Array(256 * 64), nb: new Float32Array(256 * 64) };
  var x, y, i, a, b, d, m, v, z, sn, l0, l1, l2, r, q, X, Z, u, top, y1, h, hx, gx = new Float32Array(NP), gz = new Float32Array(NP);
  for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { a = x / 256; b = smooth01(a, 0.75, 1); u = smooth01(y / 64, 0.75, 1); function n2(fx, fy, o) { function n1(yy) { return wfbm(x * fx, yy * fy + o) * (1 - b) + wfbm((x - 256) * fx, yy * fy + o) * b; } return n1(y) * (1 - u) + n1(y - 64) * u; } G.st[y * 256 + x] = n2(0.022, 0.17, 3); G.nb[y * 256 + x] = n2(0.05, 0.06, 9); }
  for (i = 0; i < NP; i++) { G.sn[i] = G.sl[i] = G.fl[i] = G.ha[i] = 9; G.z[i] = G.fz[i] = 1; }
  /* mountain, village hill */
  for (y = 9; y < 40; y++) for (x = 0; x < W; x++) {
    i = y * W + x; a = crest(x); b = farhill(x);
    if (y >= a && y < b) { m = 1; d = y - a; v = wnoise(x * 0.2 + d * 0.16, d * 0.13 + 4); u = wnoise(x * 0.5 + d * 0.4 + 20, d * 0.2); v = x > 57 && x < 72 ? 0.18 + 0.3 * v : 0.5 + (v - 0.5) * 0.9 + (u - 0.5) * 0.35 - d * 0.022; if (d < 1.1 && x < 58) v = 0.95; G.z[i] = 0.93; sn = 0.1 + d * 0.035 + 0.3 * u; l0 = 0.7 + 0.28 * smooth01(v, 0.4, 0.6); l1 = d < 1.2 ? 0.85 : 0.14 + 0.35 * smooth01(v, 0.5, 0.75); l2 = d < 1.2 ? 0.9 : 0.25 + 0.4 * smooth01(v, 0.4, 0.7); }
    else if (y >= b) { d = y - b; u = Math.floor(x * 0.09 + d * 0.35 + 3); a = hsh(u * 5.3 + Math.floor(d * 0.35) * 2.1); m = d > 1.5 && a > 0.55 ? 15 : 2; v = d < 1 ? 0.85 : 0.3 + 0.45 * a; G.z[i] = 0.72 - d * 0.02; sn = 0.15 + 0.03 * d + 0.4 * wnoise(x * 0.2, y * 0.4); l0 = 0.7 + 0.25 * a; l1 = d < 1.2 ? 0.95 : 0.15 + 0.3 * a; l2 = d < 1.2 ? 0.8 : 0.2 + 0.3 * a; }
    else continue;
    G.fz[i] = G.z[i] * 1.25; G.m[i] = m; G.sh[i] = clamp(Math.floor((v + (bayer(x, y) - 0.5) * 0.06) * 5), 0, 4); G.sn[i] = G.sl[i] = sn; G.ha[i] = m === 1 ? 9 : 0.35 + 0.7 * hsh(x * 7.1 + y * 13.3); G.L[0][i] = l0; G.L[1][i] = l1; G.L[2][i] = l2; G.wp[i] = m1((x / 60 + y / 30) * 256, 256); G.sx[i] = x * 1.3 + 400; G.sy[i] = 60;
  }
  /* the near land, marched column by column, the ribbons standing up out of the ground */
  for (x = 0; x < W; x++) for (top = H, Z = 8; Z < 72 && top > 0; Z += 0.03) {
    X = (x + 0.5 - 64) / FO * Z; h = relief(X, Z); r = ribbon(X, Z); q = r[0] - Math.floor(r[0]); a = r[1] > 0 && q < 0.72 ? Math.sqrt(Math.max(0, Math.sin(q / 0.72 * PI))) : 0; y1 = Math.ceil(YH + FO * (CAM - h - 0.42 * a) / Z - 0.5); if (y1 >= top) continue;
    for (y = top - 1; y >= Math.max(0, y1); y--) { i = y * W + x; hx = (relief(X + 0.3, Z) - relief(X - 0.3, Z)) / 0.6; near_(i, x, y, X, Z, h, hx, r, q, a); } top = Math.max(0, y1);
  }
  function near_(i, x, y, X, Z, h, hx, r, q, a) {
    var n, lg = Math.log(Z), id = Math.floor(r[0]), v, w, st; G.z[i] = clamp(0.06 + (Z - 10) * 0.0125, 0.06, 0.62); G.az[i] = clamp((Z - 30) * 0.007, 0, 0.18); G.wp[i] = m1((X / 27 + Z / 33 + (wnoise(X * 0.35 + 20, Z * 0.3) - 0.5) * 0.4) * 256, 256); G.tl[i] = clamp(hx * 5, -1.5, 1.5);
    G.sx[i] = X * 2.1 + 400; G.sy[i] = clamp(Math.floor(Z * 1.2), 0, 63); G.sn[i] = G.sl[i] = 0.2 + 0.5 * wnoise(X * 0.8, Z * 0.7); G.ha[i] = 0.05 + 1.05 * wfbm(X * 1.1 + 40, Z * 0.9) + 0.06 * hsh(x * 3.1 + y * 7.7);
    /* fog lies by height: the crowns come out of it first */
    G.fz[i] = clamp(G.z[i] * 1.1 + 0.3 - 0.42 * a + (Z > 24 ? clamp(0.25 - (h + 3) * 0.12, -0.25, 0.3) : 0.2 + 0.3 * smooth01(Z, 12, 19) - 0.12 * smooth01(X, 2, 9)), 0, 1.3);
    if (r[1] > 0) {
      G.m[i] = FD; q = m1(q + (wnoise(id * 9.1 + 40, lg * 11) - 0.5) * (Z < 24 ? 0.07 : 0.04), 1); G.q[i] = Math.floor(q * 32); w = q < 0.72 ? Math.abs(q / 0.72 - 0.45) : 0;
      st = Math.floor(lg * (Z < 24 ? 26 : 22) + w * 8 + id * 0.37); G.tx[i] = clamp(0.5 + (hsh(st * 3.1 + id * 7.7 + Math.floor(q * (Z < 24 ? 7 : 3)) * 1.3) - 0.5) * (Z < 24 ? x < 52 && y > 53 ? 0.45 : 0.62 : 0.5) + (wnoise(id * 5 + 9, lg * 9) - 0.5) * 0.4, 0, 1); G.ph[i] = Math.floor(m1(-lg * 40 + (id & 7) * 5 + w * 4, 32)); return;
    }
    n = r[1] < 0; v = wnoise(X * 1.3 + 5, Z * 1.1); G.m[i] = n ? 7 : 6; G.sh[i] = clamp(Math.floor((0.55 + (v - 0.5) * 0.7 + (bayer(x, y) - 0.5) * 0.08) * 5), 0, 4); G.L[0][i] = 0.8 + 0.14 * v; G.L[1][i] = 0.4 + 0.35 * smooth01(v, 0.35, 0.65); G.L[2][i] = 0.42 + 0.25 * v; G.fl[i] = n ? 0.35 + 0.6 * wnoise(X * 1.7, Z * 0.8) : 0.55 + 0.9 * wnoise(X * 0.6 + 8, Z * 0.7); G.ph[i] = (x + y * 5) & 31;
  }
  /* houses: put(x, y, material, shade, light by hour, snow from) */
  var ZH = 0.5; function put(x, y, m, v, l0, l1, l2, sn) { if (x < 0 || x >= W || y < 0 || y >= H) return; var i = y * W + x; G.m[i] = m; G.sh[i] = v; G.L[0][i] = l0; G.L[1][i] = l1; G.L[2][i] = l2; G.sn[i] = G.sl[i] = sn === undefined ? 9 : sn; G.ha[i] = sn === undefined ? 9 : 0.25 + 0.6 * hsh(x * 3.3 + y * 7.7); G.fl[i] = 9; G.z[i] = ZH; G.fz[i] = ZH * 1.1; G.az[i] = 0; G.tl[i] = 0; }
  function box(x0, x1, y0, y1, side) { for (var y = y0; y <= y1; y++) for (var x = x0; x <= x1; x++) { var a = x > side; put(x, y, 3, a ? 1 : hsh(x * 3 + y * 11) > 0.84 ? 2 : 3, a ? 0.5 : 0.96, a ? 0.12 : 0.92, a ? 0.3 : 0.62); } }
  function rf(x, y, lt, v) { put(x, y, 4, v, lt ? 0.95 : 0.6, lt ? 0.95 : 0.2, 0.7, v === 1 ? undefined : 0.12 + hsh(x + y * 3) * 0.3); }
  /* village on its hill: a few plain gables and one bell tower */
  ZH = 0.72; [[7, 24, 4, 2], [11, 22, 3, 3], [19, 21, 4, 3], [23, 23, 4, 2], [27, 25, 3, 2], [14, 24, 5, 2]].forEach(function (q) { for (x = q[0]; x < q[0] + q[2]; x++) { put(x, q[1] - 1, 4, 2, 0.8, 0.5, 0.6, 0.45 + 0.9 * hsh(x * 2.3)); for (y = q[1]; y < q[1] + q[3]; y++) put(x, y, 3, x === q[0] + q[2] - 1 ? 1 : 2, 0.85, x === q[0] ? 0.8 : 0.3, 0.5); } });
  for (y = 16; y < 24; y++) for (x = 15; x < 18; x++) put(x, y, 3, x === 17 ? 1 : 3, x === 17 ? 0.5 : 0.95, x === 15 ? 0.9 : 0.25, x === 17 ? 0.35 : 0.65); put(16, 17, 5, 0, 0.5, 0.2, 0.2); put(16, 18, 5, 0, 0.5, 0.2, 0.2); put(16, 15, 4, 2, 0.9, 0.7, 0.7, 0.1); put(16, 14, 4, 2, 0.9, 0.7, 0.7, 0.1);
  /* farmhouse */
  ZH = 0.46; box(74, 90, 20, 34, 87); for (y = 14; y < 20; y++) for (x = 73; x < 92; x++) if (x >= 91 - y - (y > 17 ? 1 : 0) && x <= 72 + y) rf(x, y, x < 86 + (y - 14) * 0.5, y === 19 ? 1 : x % 3 === 0 ? 2 : 3);
  for (y = 10; y < 15; y++) { put(83, y, 3, y === 10 ? 4 : 3, 0.95, 0.9, 0.6, y === 10 ? 0.2 : undefined); put(84, y, 3, 1, 0.5, 0.15, 0.4, y === 10 ? 0.2 : undefined); }
  WIN.forEach(function (q) { for (y = 0; y < 3; y++) { put(q[0] - 1, q[1] + y, 12, 3, 0.98, 0.8, 0.7); put(q[0] + 2, q[1] + y, 12, 2, 0.95, 0.55, 0.6); put(q[0], q[1] + y, 11, y ? 0 : 1, 0.7, 0.35, 0.35); put(q[0] + 1, q[1] + y, 11, y ? 0 : 1, 0.7, 0.3, 0.3); } });
  for (y = 28; y < 35; y++) for (x = 82; x < 85; x++) put(x, y, y === 28 ? 3 : 12, y === 28 ? 4 : x === 82 ? 2 : 1, 0.85, 0.6, 0.5);
  /* the still house: open arch, copper inside, a pipe through the roof */
  box(91, 103, 26, 35, 101); for (y = 22; y < 26; y++) for (x = 91; x < 102 + (y - 22); x++) rf(x, y, true, y === 25 ? 1 : (x + 1) % 3 === 0 ? 2 : 3);
  for (y = 28; y < 36; y++) for (x = 93; x < 100; x++) if (y > 28 || x > 93 && x < 99) put(x, y, 5, 0, 0.5, 0.3, 0.3);
  ['..C....', '.CCC...', '..CHH..', '.CCH.H.', 'CCCC.H.', 'CCCCBBB', '.CC.BBB'].forEach(function (r, j) { for (x = 0; x < 7; x++) { a = r.charAt(x); if (a !== '.') put(93 + x, 29 + j, 13, a === 'H' ? 4 : a === 'B' ? 1 : x < 2 ? 3 : 2, 0.95, 0.9, 0.8); } });
  for (y = 18; y < 23; y++) { put(98, y, 3, y === 18 ? 4 : 3, 0.95, 0.9, 0.6, y === 18 ? 0.2 : undefined); put(99, y, 3, 1, 0.5, 0.15, 0.4, y === 18 ? 0.2 : undefined); }
  /* round dovecote with its pointed cap and rows of holes */
  for (y = 21; y < 36; y++) for (x = 61; x < 68; x++) { a = (x - 61) / 6; put(x, y, 3, a < 0.2 ? 4 : a < 0.6 ? 3 : a < 0.8 ? 2 : 1, 1 - a * 0.5, 1 - a * 0.95, 0.75 - a * 0.45); }
  for (y = 15; y < 21; y++) for (x = 64 - (y - 14) + (y > 18 ? 0 : 1); x <= 64 + (y - 14) - (y > 18 ? 0 : 1); x++) if (Math.abs(x - 64) < 5) rf(x, y, x < 65, y === 20 ? 1 : 3 - (x > 64 ? 1 : 0)); put(64, 14, 4, 3, 0.95, 0.9, 0.7, 0.1);
  [[62, 23], [64, 23], [66, 23], [63, 25], [65, 25]].forEach(function (q) { put(q[0], q[1], 5, 0, 0.45, 0.25, 0.25); }); for (x = 61; x < 68; x++) put(x, 27, 3, 4, 0.95, 1 - (x - 61) * 0.14, 0.75, 0.3); for (y = 31; y < 36; y++) for (x = 63; x < 65; x++) put(x, y, 12, 1, 0.8, 0.5, 0.5);
  /* the well: stone drum, two posts, a little tiled roof */
  ZH = 0.24; for (y = 40; y < 45; y++) for (x = 119; x < 127; x++) if (y > 40 || x > 119 && x < 126) put(x, y, 3, y === 40 ? 4 : (x + (y & 1) * 2) % 4 === 0 ? 1 : x > 124 ? 1 : 3, y === 40 ? 1 : 0.9 - (x - 119) * 0.05, y === 40 ? 0.8 : 0.9 - (x - 119) * 0.12, 0.6, y === 40 ? 0.2 : undefined);
  for (y = 35; y < 40; y++) { put(120, y, 16, 1, 0.8, 0.6, 0.5); put(125, y, 16, 0, 0.7, 0.3, 0.4); } for (y = 32; y < 35; y++) for (x = 121 - (y - 32); x < 125 + (y - 32); x++) rf(x, y, x < 123, y === 34 ? 1 : 3); for (y = 35; y < 38; y++) put(123, y, 16, 2, 0.7, 0.4, 0.5); put(122, 38, 13, 2, 0.9, 0.7, 0.6); put(123, 38, 13, 1, 0.8, 0.4, 0.5);
  pine_();
}
var WIN = [[76, 22], [82, 22], [76, 29]];
/* the umbrella pine: flat ragged plates of needles on forking boughs; list of [x, y, shade, snow from, bark] */
var PN = [], PY = 45, SHD = [];
function pine_() {
  var T = {}, x, y, u, v, n, w; PN = [];
  function set(x, y, s, b) { if (x < 86 || x > 131 || y < 8) return; T[y * 200 + x] = [x, y, s, 9, b]; }
  function bough(x0, y0, x1, y1, w0, w1, c) { var n = Math.ceil(Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0)) * 1.4), i, j, u, w; for (i = 0; i <= n; i++) { u = i / n; w = Math.max(1, Math.round(w0 + (w1 - w0) * u)); for (j = 0; j < w; j++) set(Math.round(x0 + (x1 - x0) * u + c * Math.sin(u * PI) - w / 2 + j), Math.round(y0 + (y1 - y0) * u), j === 0 ? 3 : j === w - 1 && w > 1 ? 1 : 2, 1); } }
  bough(113, 45, 111, 28, 5, 3, 1.2); set(110, 45, 3, 1); set(109, 45, 2, 1); set(116, 45, 0, 1); set(116, 44, 1, 1); bough(111, 30, 101, 20, 3, 2, -1); bough(111, 29, 111, 17, 3, 2, 0.5); bough(112, 32, 124, 20, 3, 2, 1.5);
  /* plates: left end, right end, underside, height, lean of the crown */
  [[93, 111, 22, 5.5, 0.35], [112, 133, 21, 5.5, 0.55], [96, 128, 18, 6.5, 0.42], [101, 122, 13, 3.4, 0.6]].forEach(function (q, k) {
    for (x = q[0]; x <= q[1]; x++) { u = (x - q[0]) / (q[1] - q[0]); v = u < q[4] ? u / q[4] : (1 - u) / (1 - q[4]); v = Math.pow(clamp(v, 0, 1), 0.55); n = q[3] * v * (0.62 + 0.6 * hsh((x >> 1) * 3.7 + k * 11)) + 0.8; w = q[2] + Math.round((hsh(x * 2.3 + k * 5) - 0.6) * 1.6);
      for (y = Math.ceil(w - n); y <= w; y++) { v = (w - y) / Math.max(2, n); set(x, y, clamp(Math.floor(0.3 + v * 3.6 + (hsh((x >> 1) * 2.9 + y * 5.3 + k) - 0.5) * 1.5 - (u - 0.4) * 0.9), 0, 4), 0); T[y * 200 + x] && (T[y * 200 + x][3] = 1.42 - v * 1.1 + hsh((x >> 1) * 1.7 + y * 3.1) * 0.25); } }
  });
  for (var z in T) PN.push(T[z]); PN.sort(function (a, b) { return a[1] - b[1] || a[0] - b[0]; });
  SHD = []; for (y = 38; y < 58; y++) for (x = 84; x < W; x++) if (G.m[y * W + x] && G.m[y * W + x] !== 3 && G.m[y * W + x] !== 4) SHD.push(y * W + x);
}

/* ---- what the weather is just now ---- */
var P = {}, SK = null, CUR = null, HWT = null, BR = 1;
function ease_(w, n, dt, T) { var z; if (w[n] >= 1) return; var t = Math.min(1, w[n] + dt / T), i = (1 - t) / (1 - w[n]); for (z in w) w[z] *= i; w[n] = t; }
/* one gust front, 0..1, where x is a screen column on the lane; it runs from right to left */
function gust(k, x) { return WV[(Math.floor((x - VX) / 30 / 1.5 * 256 + 14 / 30 * 256 + k.s.gt * 256)) & 255]; }
var WV = new Float32Array(256); (function () { for (var i = 0; i < 256; i++) { var p = i / 256; WV[i] = smooth01(p, 0, 0.12) * (1 - smooth01(p, 0.2, 0.62)); } })();
var UP = { sn: 13, ha: 12, sl: 12, fl: 13, lu: 8, bt: 9, dr: 11 };
function state(k, s, o) {
  var sc = o.page && NUM[o.page] ? o.page : o.wx === 'cloudy' ? 'cloudy' : o.wx === 'rain' ? 'rain' : o.wx === 'snow' ? 'snow' : o.wx === 'storm' ? 'storm' : o.wind > 22 ? 'windy' : 'clear', n = { day: 0, dusk: 1, night: 2 }[o.tod] || 0, i, j, w, q, dt = k.dt, a, b, t, v;
  if (!s.wt) { s.first = true; s.wt = {}; WX.forEach(function (w) { s.wt[w] = 0; }); s.wt[sc] = 1; s.hw = [0, 0, 0]; s.hw[n] = 1; s.g = {}; s.sc = sc; s.hr = n; s.ka = 99; s.kh = 99; s.gt = 0.37; s.wp = 0; s.dd = 0; s.sd = 0; s.ac = {}; s.lm = null; }
  if (s.sc !== sc) { if ((sc === 'clear' || sc === 'partly') && { rain: 1, downpour: 1 }[s.sc] && s.ka > 6) s.bow = 0; else if (sc !== 'clear' && sc !== 'partly') s.bow = undefined; s.sc = sc; s.ka = 0; } if (s.hr !== n) { s.hr = n; s.kh = 0; }
  s.ka += dt; s.kh += dt; ease_(s.wt, sc, dt, 10); ease_(s.hw, n, dt, 12); HWT = s.hw;
  KEYS.forEach(function (q) { var v = 0; for (w in s.wt) v += (NUM[w][q] || 0) * s.wt[w]; P[q] = v; });
  for (q in UP) { v = s.g[q]; t = NUM[sc][q] || 0; if (v === undefined) v = t; else if (s.ka > (q === 'lu' ? 2 : 4) || v > t && s.ka > 2) v = v < t ? Math.min(t, v + dt / UP[q]) : Math.max(t, v - dt / UP[q]); s.g[q] = P[q] = v; }
  s.gt += dt * (0.17 + 0.2 * P.bl); s.wp += dt * (5 + 8 * P.rn + 4 * P.bl); s.dd += dt * (1 + 8 * P.bl + 1.4 * P.ms); s.sd += dt * 5.2;
  CUR = []; for (j = 0; j < 8; j++) CUR.push([1e-7, 1e-7, 1e-7]); SK = [null, null, null];
  for (i = 0; i < 3; i++) { if (s.hw[i] < 0.001) continue; q = SK[i] = []; for (j = 0; j < 8; j++) { a = q[j] = [1e-7, 1e-7, 1e-7]; for (w in s.wt) if (s.wt[w] > 0.001) { b = LT[w][i][j]; t = s.wt[w]; a[0] += b[0] * t; a[1] += b[1] * t; a[2] += b[2] * t; } for (t = 0; t < 3; t++) CUR[j][t] += a[t] * s.hw[i]; } }
  P.dk = 1 - s.hw[0]; BR = 0.95 + 0.05 * Math.sin(k.t * 0.9); return sc;
}
/* a colour standing in light L (one value per hour, or a number) */
function lit(c, L, bo) { var r = [1e-7, 1e-7, 1e-7], i, j, m = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15, w, l, u, q; for (i = 0; i < 3; i++) { w = HWT[i]; if (w < 0.001) continue; l = typeof L === 'number' ? L : L[i]; q = i ? 0.76 : 0.97; for (j = 0; j < 3; j++) { u = c[j] * q + m * (1 - q); r[j] += w * u * (SK[i][3][j] * (1 - l) * (i ? bo || 1 : 1) + SK[i][4][j] * l) / 255; } } for (j = 0; j < 3; j++) r[j] = Math.min(255, r[j]); return r; }
function mx3(j, p, q, u, a) { fb[j] += (p[0] + (q[0] - p[0]) * u - fb[j]) * a; fb[j + 1] += (p[1] + (q[1] - p[1]) * u - fb[j + 1]) * a; fb[j + 2] += (p[2] + (q[2] - p[2]) * u - fb[j + 2]) * a; }
/* smooth sample of a wrapping noise map */
function sm_(N, x, y) { var xi = Math.floor(x), yi = Math.floor(y), u = x - xi, v = y - yi, a = (yi & 63) << 8, b = (yi + 1 & 63) << 8, z = xi + 1 & 255; xi &= 255; return (N[a + xi] * (1 - u) + N[a + z] * u) * (1 - v) + (N[b + xi] * (1 - u) + N[b + z] * u) * v; }
/* smoke: a ragged tongue with torn tips, never a ball */
function torn(cx, cy, r, c, a, sd) {
  if (a < 0.05) return; var x, y, d, ox = cx * 3 - sd * 37, oy = cy * 3 - sd * 61, R = r * 1.3, x0 = Math.max(0, Math.floor(cx - R)), x1 = Math.min(W - 1, cx + R), y1 = Math.min(H - 1, cy + R);
  for (y = Math.max(0, Math.floor(cy - R)); y <= y1; y++) for (x = x0; x <= x1; x++) { d = ((x - cx) * (x - cx) + (y - cy) * (y - cy) * 1.3) / r / r + (sm_(G.nb, x * 5 - ox, y * 5 - oy) - 0.5) * 3; if (d < 0.9) bl3((y * W + x) * 3, c, a * Math.min(1, (0.9 - d) * 1.6)); }
}

/* ---- sky ---- */
var MX = 72;
/* the far thundercloud is the shared storm front; s.dfa fades sun and moon while it is up */
function storm_(k, s) { var f = s.sfr || (s.sfr = STORMF.make({ id: 'lavenderhills', x0: 0, x1: 128, y1: 30, top: 0, base: 13, ground: 21, size: 'wide', free: [20, 70], light: -1, from: -1 })); STORMF.step(f, smooth01(s.wt.lightning, 0, 0.45), k.t); s.dfa = s.dfa === undefined ? (f.on ? 0 : 1) : clamp(s.dfa + (f.on ? -k.dt : k.dt) / 1.5, 0, 1); }
function heaven(k, s) {
  var x, y, i, f, c, a, w = s.hw, N = 9, top = 30, j;
  for (y = 0, i = 0; y < top; y++) { f = Math.min(2, Math.floor(Math.min(y, 25) / 26 * N) / (N - 1) * 2); j = f < 1 ? 0 : 1; f -= j; c = [0, 1, 2].map(function (n) { return CUR[j][n] + (CUR[j + 1][n] - CUR[j][n]) * f; }); for (x = 0; x < W; x++, i += 3) { fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; } }
  var open = clamp(1 - P.oc * 1.3 - P.ms * 0.8 - P.fg - P.th * 0.5, 0, 1), sa = open * smooth01(w[2], 0.5, 1);
  if (sa > 0.02) for (i = 0; i < 46; i++) { x = Math.floor(hsh(i * 3.7 + 12) * 128); y = Math.floor(hsh(i * 9.1 + 14) * 20); px(x, y, i % 5 ? '#d0d8ff' : '#ffe8d0', sa * (0.4 + 0.5 * hsh(i * 1.9)) * (x < 62 && y < 18 ? 0.6 : 1)); }
  /* the sun goes down behind the left hill, the moon comes up behind the farmhouse */
  var sy = -14 * w[0] + 18 * w[1] + 40 * w[2], my = 6 + 26 * (1 - smooth01(w[2], 0, 0.9)), su = P.su;
  if (w[1] > 0.02) { puff(31, 20, 40, SK[1][4], 0.62 * w[1] * (0.2 + 0.8 * su) * (1 - 0.6 * P.ms)); if (su > 0.05) { a = Math.min(1, w[1] * 12); puff(31, sy, 12, '#fff0b8', 0.7 * su * a * s.dfa); disc(31, Math.round(sy), 4, '#fff4c8', smooth01(su, 0.3, 0.8) * a * s.dfa); } }
  if (w[2] > 0.02 && su > 0.05) { puff(MX, my, 14, SK[2][4], 0.45 * su * w[2] * s.dfa); a = smooth01(su, 0.25, 0.8) * smooth01(w[2], 0.1, 0.5) * s.dfa; disc(MX, Math.round(my), 3, '#f6f4e6', a); px(MX + 1, Math.round(my) - 1, '#d4d6dc', a); px(MX - 1, Math.round(my) + 1, '#dcdee4', a); }
}
/* a drifting cloud: flat torn base, ragged crown that leans one way. [x, base, half width, height, seed, where the crown peaks -1..1] */
function mass(cx, q, a0) {
  var x, y, u, e, t, v, g, c0 = CUR[6], c1 = CUR[7], cs = [mix(c0, c1, 0.15), mix(c0, c1, 0.45), mix(c0, c1, 0.75), c1], bs, a, x0 = Math.max(0, Math.floor(cx - q[2])), x1 = Math.min(W - 1, cx + q[2]); if (a0 < 0.01) return;
  for (x = x0; x <= x1; x++) { u = (x - cx) / q[2]; e = u < q[5] ? (u + 1) / (q[5] + 1) : (1 - u) / (1 - q[5]); e = Math.pow(clamp(e, 0, 1), 0.75); t = q[3] * e * (0.35 + 1.25 * sm_(G.nb, (x - cx) * 3.1 + q[4], q[4])) * a0; bs = q[1] + (sm_(G.nb, (x - cx) * 5 + q[4] * 3, 7) - 0.5) * 3 * e;
    for (y = Math.max(0, Math.floor(bs - t)); y <= bs; y++) { v = (bs - y) / Math.max(2, q[3]); g = sm_(G.nb, (x - cx) * 3.6 + y * 2 + q[4] * 2, y * 3.6 - (x - cx) * 1.5 + q[4]) - 0.5; a = clamp((Math.min(y - bs + t, bs - y) + 0.8), 0, 1); bl3((y * W + x) * 3, cs[clamp(Math.floor((v * 1.1 + 0.3 + g * 1.6 - u * 0.12) * 4), 0, 3)], 0.95 * a); } }
}
function clouds(k, s) {
  var x, y, i, v, a, f, cov, d = s.dd, c0 = CUR[6], c1 = CUR[7], q, pw = s.wt.partly, ww = s.wt.windy, w = s.wt, o1;
  if (P.oc > 0.02) { q = 6 * w.rain + 21 * w.sleet + 33 * w.snow + 44 * w.downpour + 14 * w.hail; o1 = d * 0.5; for (y = 0, i = 0; y < 26; y++) for (x = 0; x < W; x++, i += 3) { v = sm_(G.st, x + o1, y + 8 + q); a = clamp((v - 0.8 + P.oc * 0.56) * 4, 0, 1) * (1 - y / 34); if (a > 0) { f = clamp((sm_(G.st, x + o1 + 30, y + 10 + q) - 0.34) * 3 + y * 0.02, 0, 1); f = Math.floor(f * 5) / 5; cov = a * 0.85; fb[i] += (c0[0] + (c1[0] - c0[0]) * f - fb[i]) * cov; fb[i + 1] += (c0[1] + (c1[1] - c0[1]) * f - fb[i + 1]) * cov; fb[i + 2] += (c0[2] + (c1[2] - c0[2]) * f - fb[i + 2]) * cov; } } }
  if (pw > 0.01) [[30, 15, 34, 13, 40, 0.35], [112, 11, 19, 8, 130, -0.4]].forEach(function (q) { mass(m1(q[0] + 40 - d * 0.8, 210) - 40, q, smooth01(pw, 0, 1)); });
  if (ww > 0.01) [[96, 6, 40, 4.5, 77, -0.75], [22, 12, 27, 3.6, 201, -0.7], [170, 9, 22, 3.4, 13, -0.6]].forEach(function (q, n) { mass(m1(q[0] + 45 - d * (0.8 + n * 0.12), 240) - 45, q, smooth01(ww, 0, 1)); });
  /* storm: one heavy mass from the right; under it, at the left, a low ragged slit of light */
  if (P.ms > 0.02) for (x = 0; x < W; x++) { f = 11 + 3 * smooth01(x, 0, 20) - 3 * smooth01(x, 20, 40) + 14 * smooth01(x, 46, 74) + (sm_(G.nb, x * 2 + d * 0.7, 20) - 0.5) * 11 - (1 - P.ms) * 28; for (y = 0; y < Math.min(27, f); y++) { v = clamp((f - y) / 2.5, 0, 1); a = clamp(0.6 - (f - y) * 0.015 + (sm_(G.nb, x * 1.5 + y * 1.6 + d * 0.8, y * 3.2 + 5 - x * 0.75) - 0.5) * 2.9, 0, 1); a = Math.floor(a * 5) / 5; mx3((y * W + x) * 3, c0, c1, a, v * 0.96); } }
}
var FP = [[38, 8], [30, 12], [41, 5], [28, 7], [40, 13]];
function flash(k, w) { var T = 6.4, n = Math.floor(k.t / T), u = k.t - n * T - 1.3, a = u < 0 ? 0 : u < 0.22 ? u / 0.22 : Math.exp(-(u - 0.22) * 1.5), q = FP[n % 5]; return { a: a < 0.02 ? 0 : a * w, n: n, x: q[0], y: q[1] }; }
/* the flash finds the edges: crests of the rows, corners and ridges of house, shed and trees */
function edges(f) { var i, m, n; for (i = 9 * W; i < NP; i++) { m = G.m[i]; if (m === FD) { n = WL[G.q[i]]; if (n > 2) bl3(i * 3, [255, 246, 255], f * (n > 3 ? 0.55 : 0.2)); } else if ((m === 3 || m === 4) && (G.m[i - W] !== m && G.m[i - W] !== 11 || G.m[i - 1] !== m && G.m[i - 1] !== 11 && G.L[1][i] > 0.6)) bl3(i * 3, [255, 246, 236], f * 0.7); else if (m > 1 && G.L[1][i] > 0.6) bl3(i * 3, [240, 230, 255], f * 0.18); } }
function bolt(F, x, y, n) { if (F.a < 0.02) return; var i, r = F.n * 7, a = Math.min(1, F.a * 1.3), d = F.n & 1 ? 1 : -1; for (i = 0; i < n; i++) { px(x, y, '#ffffff', a); px(x + 1, y, '#f4e8ff', a * 0.5); if (i > 3 && i < n - 2) px(x + d * (i - 3), y - ((i - 3) >> 1), '#f8f0ff', a * 0.7); y++; if (hsh(r + i) > 0.4) x += hsh(r + i * 3) > 0.45 ? -d : d; } }
/* downpour: torn cloud hangs so low that the ridge is gone */
function lowcloud(k, s) {
  var a = P.lc, x, y, e, g, g2, dn, l, d = s.dd * 1.5, cs = [mix(CUR[6], CUR[7], 0.25), mix(CUR[6], CUR[7], 0.6), CUR[7], mix(CUR[7], CUR[2], 0.5)]; if (a < 0.02) return;
  for (y = 0; y < 28; y++) for (x = 0; x < W; x++) { e = 19 - 9 * smooth01(x, 60, 80) + 7 * smooth01(x, 96, 118) - (1 - a) * 32; if (e - y + 9 <= 0) continue; g = sm_(G.nb, x * 1.8 + y * 1.5 + d, y * 2.3 - x * 0.75 + 11) - 0.5; g2 = sm_(G.st, x * 3 + d * 2, y * 2 + 30) - 0.5; dn = e - y + g * 14 + g2 * 6; if (dn <= 0) continue; l = 0.36 + g * 1.7 + g2 * 1.1 + (dn < 4 ? 0.28 : 0); bl3((y * W + x) * 3, cs[clamp(Math.floor(l * 4), 0, 3)], Math.min(0.95, dn * 0.3)); }
}
function bow_(cx, cy, R, w, a) { var x, y, d, cl = [[255, 96, 96], [255, 176, 80], [255, 238, 112], [112, 224, 128], [96, 184, 255], [160, 128, 240]]; if (a < 0.01) return; for (y = 0; y < 30; y++) for (x = 40; x < W; x++) { d = R - Math.sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)); if (d < 0 || d >= w || G.m[y * W + x] > 1) continue; bl3((y * W + x) * 3, cl[Math.floor(d / w * 6)], a); } }

/* ---- the land ---- */
var MN = 17, PA = [0, 0, 0].map(function () { return new Float32Array(MN * 15); }), PB = [0, 0, 0].map(function () { return new Float32Array(MN * 15); }), NN = new Uint8Array(NP), WL = new Uint8Array(32);
(function () { for (var i = 0; i < 32; i++) { var v = 0.5 + 0.32 * Math.sin(i / 32 * TAU) + 0.2 * Math.sin(i / 32 * TAU * 2 + 1); WL[i] = v > 0.88 ? 4 : v > 0.66 ? 3 : v > 0.36 ? 2 : 1; } })();
function pals() {
  var m, j, c, a, l, n, h, t, q, v, z; for (m = 1; m < MN; m++) for (j = 0; j < 5; j++) {
    a = MT[m]; c = a.d[j].slice(); if (a.l) for (z = 0; z < 3; z++) c[z] += (a.l[j][z] - c[z]) * P.lu; if (a.y) for (z = 0; z < 3; z++) c[z] += (a.y[j][z] - c[z]) * P.dr;
    l = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15; n = (m * 5 + j) * 3; for (h = 0; h < 3; h++) if (SK[h]) { q = h ? 0.78 : 0.97; for (t = 0; t < 3; t++) { v = c[t] * q + l * (1 - q); PA[h][n + t] = v * SK[h][3][t] / 255; PB[h][n + t] = v * SK[h][4][t] / 255; } }
  }
}
/* the field has its own little table: 32 steps across one ribbon and furrow, 8 levels of light running over it; water, snow, slush and hail lie where the table says */
var FC = new Float32Array(32 * 8 * 3), FW = new Float32Array(8 * 3), FS = new Float32Array(32 * 3), FU = new Float32Array(32 * 3), TW = new Float32Array(32), TS = new Float32Array(32), TL = new Float32Array(32), TH = new Float32Array(32);
function blend4(M, j) { var c = M.d[j].slice(), z; for (z = 0; z < 3; z++) { c[z] += (M.l[j][z] - c[z]) * P.lu; c[z] += (M.y[j][z] - c[z]) * P.dr; c[z] += (M.b[j][z] - c[z]) * P.bt * 0.25; } return c; }
/* a shade from a ramp: clear steps, but it slides from one to the next when the weather moves it */
function step_(L, v) { v = clamp(v, 0, L.length - 1); var i = Math.floor(v), f = smooth01(v - i, 0.25, 0.75), a = L[i], b = L[Math.min(L.length - 1, i + 1)]; return f < 0.01 ? a : [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, a[2] + (b[2] - a[2]) * f]; }
function fieldTable(s) {
  var q, w, u, v, c, row, L, i, lv = [], lf = [], wid = 0.72 - 0.08 * clamp(P.fl - 0.4, 0, 1), sn, z, day, dusk, night, b, up = P.bt * 0.22, dv = 0.42 + 0.3 * clamp(P.lu + P.oc * 0.3, 0, 1); for (i = 0; i < 5; i++) lv.push(blend4(LV, i)); for (i = 0; i < 3; i++) lf.push(blend4(LF, i));
  for (q = 0; q < 32; q++) {
    u = (q + 0.5) / 32; row = u < wid; v = row ? u / wid : (u - wid) / (1 - wid);
    /* day: a full round of light from the upper left. Dusk: one gold flank, the rest deep violet. Night: the moon finds the crown and the far flank */
    day = row ? 0.99 - dv * smooth01(v, 0.45, 0.95) : 0.55; dusk = row ? 1 - smooth01(v, 0.22, 0.62) * 0.95 : 0.1; night = row ? 0.14 + 0.86 * smooth01(v, 0.2, 0.42) * (1 - smooth01(v, 0.7, 0.95)) : 0.12;
    b = row ? 2.9 - 2.3 * smooth01(v, 0.42, 0.98) - 0.9 * (1 - smooth01(v, 0, 0.16)) : 0; if (row) b = b * (1 - up) + 1.5 * up;
    for (w = 0; w < 8; w++) { i = (q * 8 + w) * 3; z = w - 3; c = row ? step_(lv, b + z * 0.6) : step_(lf, (v > 0.2 && v < 0.8 ? 1.2 : 0.4) + z * 0.35); L = [clamp(day + z * 0.07, 0, 1), clamp(dusk + z * 0.13, 0, 1), clamp(night + z * 0.13, 0, 1)]; if (s.hw[0] > 0) L[0] *= 1 - P.ld; c = lit(c, L); FC[i] = c[0]; FC[i + 1] = c[1]; FC[i + 2] = c[2]; }
    TW[q] = row ? -1 : clamp((P.fl - 0.3) * 1.5, 0, 1.2) * (1 - Math.abs(v - 0.5) * 1.1) * 1.5; if (P.fl > 0.9 && row && (v < 0.08 || v > 0.92)) TW[q] = (P.fl - 0.8) * 1.5;
    sn = row ? (v > 0.08 && v < 0.6 ? 1.6 : v < 0.08 ? 0.8 : 0.16) : v < 0.35 ? 0.35 : 1.1; TS[q] = P.sn * sn - 0.02; c = lit(MT[9].d[row ? (v < 0.42 ? 4 : v < 0.52 ? 3 : 2) : 1], [row ? 0.98 : 0.6, row ? dusk * 0.85 + 0.15 : 0.15, row ? night * 0.9 + 0.1 : 0.22]); FS[q * 3] = c[0]; FS[q * 3 + 1] = c[1]; FS[q * 3 + 2] = c[2];
    TL[q] = P.sl * (row ? v > 0.1 && v < 0.5 ? 0.62 : 0.3 : 0.98); c = lit(MT[10].d[row ? 3 : 2], [row ? 0.9 : 0.55, row ? dusk * 0.7 + 0.15 : 0.25, row ? night * 0.7 + 0.15 : 0.3]); FU[q * 3] = c[0]; FU[q * 3 + 1] = c[1]; FU[q * 3 + 2] = c[2];
    TH[q] = P.ha * (row ? v > 0.15 && v < 0.5 ? 0.42 : 0.3 : 1.3);
  }
  for (w = 0; w < 5; w++) { c = lit(MT[8].d[w], [0.9, 0.5 + w * 0.1, 0.5 + w * 0.12]); FW[w * 3] = c[0]; FW[w * 3 + 1] = c[1]; FW[w * 3 + 2] = c[2]; }
}
/* one patch of light that wanders over the hills on a dull day, and at night between the clouds */
var LPX = 0, LPY = 0;
function land(k, s) {
  var y, hs = [], h; pals(); fieldTable(s); for (h = 0; h < 3; h++) if (s.hw[h] > 0.001) hs.push(h);
  P.wo = Math.floor(s.gt * 256); P.po = Math.floor(s.wp); P.so = Math.floor(s.sd * 0.9); LPX = m1(s.sd * 1.5 + 30, 178) - 30; LPY = 40 + 9 * Math.sin(s.sd * 0.031);
  for (y = 11; y < H; y++) { rowF(y); rowM(y, hs, s.hw); }
  if (P.lp > 0.02) pool();
}
function pool() { var x, y, i, a, b, l = P.lp * 0.2, y0 = Math.max(24, LPY - 11 | 0); for (y = y0; y < Math.min(H, LPY + 11); y++) for (x = Math.max(0, LPX - 40 | 0); x < Math.min(W, LPX + 40); x++) { i = y * W + x; if (G.m[i] < 2 || G.m[i] === FD) continue; a = (y - LPY) / 11; b = (x - LPX - (y - 40) * 0.6) / 24; a = 1 - a * a - b * b; if (a <= 0) continue; a = 1 + l * Math.min(1, a * 3.3); i *= 3; fb[i] = Math.min(255, fb[i] * a); fb[i + 1] = Math.min(255, fb[i + 1] * a); fb[i + 2] = Math.min(255, fb[i + 2] * a); } }
function shadeAt(i) { return clamp((G.nb[(G.sy[i] << 8) + (G.sx[i] + P.so & 255)] - 0.47) * 9, 0, 1); }
/* the lavender, one screen row at a time */
function rowF(y) {
  var i = y * W, x = 0, j, q, n, t, w, az, wo = P.wo, po = P.po, wa = P.wa * 3.3, cy = P.cy, sh = P.sh * 3.6, lean = P.bl > 0.3 ? (P.bl - 0.3) * 5 : 0, wet = P.fl > 0.3, sno = P.sn > 0.02, slu = P.sl > 0.02, hai = P.ha > 0.02, tx, A, a0 = CUR[5][0], a1 = CUR[5][1], a2 = CUR[5][2], tv = 2.4 + P.bt * 0.6, wg = P.bl * 3, tl = 1 - 1.6 * HWT[2], lp = P.lp * 3, ly = (y - LPY) / 11, lr; ly = 1 - ly * ly;
  if (ly <= 0) lp = 0;
  for (; x < W; x++, i++) {
    if (G.m[i] !== FD) continue; j = i * 3; tx = G.tx[i]; w = WV[(G.wp[i] + wo) & 255]; q = G.q[i]; if (lean) q = (q + 32 - Math.floor(w * lean)) & 31; t = tx;
    if (wet && t * 0.6 + 0.2 < TW[q]) { A = FW; n = WL[(G.ph[i] - po) & 31] * 3; }
    else if (sno && G.ha[i] < TS[q]) { A = FS; n = q * 3; }
    else if (slu && G.ha[i] < TL[q]) { A = FU; n = q * 3; }
    else if (hai && G.ha[i] < TH[q]) { A = FS; n = 15; }
    else { A = FC; n = 2.1 + w * wa + (tx - 0.5) * (tv + w * wg) + G.tl[i] * tl + (WL[(G.ph[i] - po) & 31] - 2.3) * cy; if (sh > 0.01) n -= sh * shadeAt(i) - 0.6 * P.sh; if (lp > 0.02) { lr = (x - LPX - (y - 40) * 0.6) / 24; lr = ly - lr * lr; if (lr > 0) n += lp * (lr > 0.3 ? 1 : lr * 3.3); } n = (q * 8 + (n < 0 ? 0 : n > 7 ? 7 : n | 0)) * 3; }
    NN[i] = A === FW ? 40 : 99; az = G.az[i]; if (az > 0) { fb[j] = A[n] + (a0 - A[n]) * az; fb[j + 1] = A[n + 1] + (a1 - A[n + 1]) * az; fb[j + 2] = A[n + 2] + (a2 - A[n + 2]) * az; } else { fb[j] = A[n]; fb[j + 1] = A[n + 1]; fb[j + 2] = A[n + 2]; }
  }
}

/* everything else that stands still */
function rowM(y, hs, hw) {
  var i = y * W, e = i + W, m, n, r, g, b, j, h, q, L, cs, ld = 1 - P.ld, sh = P.sh * 0.6, fl = P.fl, sn = P.sn, sl = P.sl * 0.62, ha = P.ha, wv = P.wa * 0.5, v;
  for (; i < e; i++) {
    m = G.m[i]; if (m === FD) continue; if (!m) { NN[i] = 0; continue; }
    if (G.fl[i] < fl) n = 40 + (G.fl[i] > fl - 0.08 && sl > 0.1 ? 4 : WL[(G.ph[i] - P.po) & 31]); else if (G.sn[i] < sn) n = 45 + Math.min(4, 2 + (G.sh[i] + 1 >> 1)); else if (G.sl[i] < sl) n = 50 + Math.min(4, 1 + G.sh[i]); else if (G.ha[i] < ha) n = 47 + (G.sh[i] >> 1); else { n = m * 5 + G.sh[i]; if (m === 2 || m === 6) { v = WV[(G.wp[i] + P.wo) & 255] * wv; if (v > 0.32) n = Math.min(m * 5 + 4, n + 1); } }
    NN[i] = n; n *= 3; cs = sh > 0.01 && (m === 2 || m > 5 || m === 1) ? 1 - sh * shadeAt(i) : 1; r = g = b = 0;
    for (j = 0; j < hs.length; j++) { h = hs[j]; L = G.L[h][i] * cs * (h ? 1 : ld); q = hw[h]; r += q * (PA[h][n] * (1 - L) + PB[h][n] * L); g += q * (PA[h][n + 1] * (1 - L) + PB[h][n + 1] * L); b += q * (PA[h][n + 2] * (1 - L) + PB[h][n + 2] * L); }
    n = i * 3; fb[n] = r > 255 ? 255 : r; fb[n + 1] = g > 255 ? 255 : g; fb[n + 2] = b > 255 ? 255 : b;
  }
}
/* cypresses: slim flames with uneven flanks, bent in one curve by the wind */
var CY = [[56, 34, 14, 3], [70, 35, 19, 11]];
function trees(k, s) {
  var cs = ['#2f7470', '#3f9070', '#5cb078', '#88cc88'].map(function (h, n) { var c = C(h); if (P.lu) c = mix(c, '#2c6c7c', 0.35 * P.lu); return [lit(c, [0.6 + n * 0.12, 0.05 + n * 0.3, 0.1]), lit(c, [0.6 + n * 0.12, 0.08, 0.05 + n * 0.3])]; }), sn = lit(MT[9].d[4], [0.95, 0.6, 0.6]), nt = HWT[2];
  CY.forEach(function (q, n) {
    var h = q[2], j, i, w, bd = P.bl * (1.6 + 3.4 * gust(k, q[0] + 8)) + 0.35 * Math.sin(k.t * 0.9 + n), l, r, x, u, c, a, b;
    for (j = 0; j < h; j++) { u = j / h; w = 2.5 * Math.pow(Math.min(1, u * 1.9), 0.8) * (u > 0.88 ? 0.75 : 1); x = q[0] - bd * Math.pow(1 - u, 1.6); l = Math.round(x - w - (hsh(j * 3.1 + q[3]) - 0.5) * 1.3); r = Math.round(x + w + (hsh(j * 5.3 + q[3]) - 0.5) * 1.3); if (r < l) r = l;
      for (i = l; i <= r; i++) { a = r === l ? 0.5 : (i - l) / (r - l); a += (hsh(i * 2.7 + (j >> 1) * 4.1 + q[3]) - 0.5) * 0.45; b = nt > 0.5 ? clamp(Math.floor(a * 3.4), 0, 3) : clamp(Math.floor((1 - a) * 3.4), 0, 3); c = cs[b][nt > 0.5 ? 1 : 0]; if (HWT[0] < 1 && nt > 0 && nt < 1) c = mix(cs[clamp(Math.floor((1 - a) * 3.4), 0, 3)][0], cs[clamp(Math.floor(a * 3.4), 0, 3)][1], nt);
        if (Math.max(P.sn, P.sl * 0.45) * 0.62 > hsh(i * 1.3 + (j >> 1) * 7.7 + n) && a < 0.8) c = sn; px(i, q[1] - h + j, c); } }
  });
}
function shade_(c, l) { return lit(C(c), l || [0.9, 0.5, 0.55]); }
/* ---- the pine: bends as one, its needles shimmer, snow lies on the plates until a load slides off ---- */
var PC = [new Float32Array(15), new Float32Array(15)], PSN = [0, 0, 0];
function pine(k, s) {
  var i, n, q, c, x, j, w, bd = P.bl * (1.2 + 3.2 * gust(k, 112)) + 0.3 * Math.sin(k.t * 0.7), row = -1, dx = 0, A, sn = Math.max(P.sn * 1.02, P.sl * 0.5, P.ha * 0.42), snq, o = Math.floor(k.t * (5 + 10 * P.bl)), zf = Math.min(0.5, P.fg * (0.3 + 0.08 * Math.sin(k.t * 0.4)) + P.hz * 0.12), fl = Math.min(1, P.fa), sd = s.ld_;
  for (i = 0; i < 5; i++) { n = i / 4; c = lit(MT[14].d[i], [0.62 + n * 0.36, 0.06 + n * 0.86, 0.12 + n * 0.8]); if (P.lu) c = mix(c, lit(C('#2c6c7c'), 0.6), 0.25 * P.lu); if (fl > 0.03 && i > 3) c = mix(c, '#fff4ff', fl * 0.5); if (zf > 0.02) c = mix(c, CUR[5], zf); PC[0][i * 3] = c[0]; PC[0][i * 3 + 1] = c[1]; PC[0][i * 3 + 2] = c[2]; c = lit(MT[16].d[i], [0.62 + n * 0.88 - n * 0.5, 0.05 + n, 0.1 + n * 0.8]); if (zf > 0.02) c = mix(c, CUR[5], zf); PC[1][i * 3] = c[0]; PC[1][i * 3 + 1] = c[1]; PC[1][i * 3 + 2] = c[2]; }
  c = lit(MT[P.sl > P.sn ? 10 : 9].d[4], [0.96, 0.62, 0.72]); PSN[0] = c[0]; PSN[1] = c[1]; PSN[2] = c[2];
  for (i = 0; i < PN.length; i++) {
    q = PN[i]; if (q[1] !== row) { row = q[1]; w = clamp((PY - row) / 32, 0, 1.2); dx = -Math.round(bd * Math.pow(w, 1.6) + (row < 22 ? P.bl * 0.7 * Math.sin(k.t * 5 + row * 0.9) : 0)); } x = q[0] + dx; if (x < 0 || x >= W) continue; j = (row * W + x) * 3;
    if (q[4]) { A = PC[1]; n = q[2] * 3; } else { snq = sn; if (sd > 0 && q[0] > 99 && q[0] < 113 && row > 15) snq -= sd * 0.8; if (q[3] < snq) { fb[j] = PSN[0]; fb[j + 1] = PSN[1]; fb[j + 2] = PSN[2]; continue; } A = PC[0]; n = q[2] + (G.nb[(row * 3 & 63) * 256 + (q[0] * 6 + o & 255)] > 0.58 ? 1 : 0); n = (n > 4 ? 4 : n) * 3; }
    fb[j] = A[n]; fb[j + 1] = A[n + 1]; fb[j + 2] = A[n + 2];
  }
}
/* its shade on the grass and the ribbons, broken by the light that comes through; low sun and moon push it aside */
function pineShade(k) {
  var a = clamp(1 - P.oc * 1.2 - P.ms - P.fg, 0, 1) * (0.42 * HWT[0] + 0.45 * HWT[1] + 0.4 * HWT[2]), i, z, x, y, u, v, cx = 109 * HWT[0] + 124 * HWT[1] + 112 * HWT[2] - P.bl * 2 * gust(k, 112), o = Math.floor(k.t * (4 + 9 * P.bl)); if (a < 0.03) return;
  for (i = 0; i < SHD.length; i++) { z = SHD[i]; x = z & 127; y = z >> 7; u = (x - cx) / 21; v = (y - 47) / 4.6; u = u * u + v * v + (G.nb[(y * 4 & 63) * 256 + (x * 7 + o & 255)] - 0.5) * 2.6; if (u < 0.9) bl3(z * 3, [52, 40, 110], a * (u > 0.7 ? 0.5 : 1)); }
}
/* scented steam from the still: a steady thread, and every quarter minute a big white breath. The house chimney smokes thinly */
function smoke(k, s) {
  var i, p, b = P.bl, c = mix(CUR[7], '#fffaff', 0.45 * (1 - P.dk) + 0.12), u = m1(k.t, 14), big = smooth01(u, 0.5, 1.6) * (1 - smooth01(u, 6, 9)), n, l, w;
  for (i = 0; i < 5; i++) { p = m1(k.t * 0.075 * (1 + b) + i / 5, 1); torn(83.5 + Math.sin(i * 2 + p * 4) * (0.4 + p) - Math.pow(p, 1.1) * (3 + b * 40), 9 - p * 9 * (1 - b * 0.6), 1.2 + p * 1.8, c, 0.5 * (1 - p) * Math.min(1, p * 9) * (1 - 0.5 * P.lc), i); }
  for (i = 0; i < 7; i++) { p = m1(k.t * 0.1 * (1 + b * 0.8) + i / 7, 1); n = big * smooth01(u - p * 5, 0, 1.2); torn(98.5 + Math.sin(i * 1.7 + p * 4) * (0.5 + p * 1.6) - Math.pow(p, 1.2) * (9 + b * 52), 16.5 - p * (11 + 3 * n) * (1 - b * 0.55), 1.5 + p * (2.6 + 2.4 * n), c, (0.6 + 0.35 * n) * (1 - 0.5 * b) * (1 - p * p) * Math.min(1, p * 9) * (1 - 0.4 * P.lc), i + 9); }
}
/* windows light up one after the other; in a storm the wind has shut the blue shutters and only slits are left */
function windows(k, s) {
  var want = s.hr > 0 || s.sc === 'storm' || s.sc === 'downpour' ? 1 : 0, sh = s.sc === 'storm' ? 1 : 0, i, v, z, c, a, e, y; if (s.wn === undefined) { s.wn = want; s.su = sh; }
  s.wn = clamp(s.wn + (want ? 0.11 : -0.2) * k.dt, 0, 1); s.su = clamp(s.su + (sh ? 0.16 : -0.16) * k.dt, 0, 1); a = (0.4 + 0.6 * P.dk) * BR;
  for (i = 0; i < 3; i++) {
    v = clamp(s.wn * 5 - i * 1.6, 0, 1); if (i === 1) v *= 1 - HWT[2] * smooth01(m1(k.t, 34), 15, 16.5) * (1 - smooth01(m1(k.t, 34), 30, 31.5)); if (i === 0) v *= 1 - HWT[2] * (smooth01(m1(k.t, 34), 32, 33.5) + 1 - smooth01(m1(k.t, 34), 13, 14.5)) * 0.999 * (m1(k.t, 34) > 14.5 && m1(k.t, 34) < 32 ? 0 : 1);
    z = clamp(s.su * 4 - i, 0, 1); if (v > 0.02) { puff(WIN[i][0] + 1, WIN[i][1] + 1, 6, '#ffa850', 0.45 * a * v * (1 - z * 0.7)); for (y = 0; y < 3; y++) { px(WIN[i][0], WIN[i][1] + y, y < 1 ? '#fff0b0' : '#ffd070', v); px(WIN[i][0] + 1, WIN[i][1] + y, y < 1 ? '#ffe49c' : '#ffc460', v); } }
    if (z > 0.3) { c = shade_('#5c94dc', [0.9, 0.6, 0.6]); e = shade_('#4478c4', [0.85, 0.5, 0.55]); for (y = 0; y < 3; y++) { px(WIN[i][0], WIN[i][1] + y, y & 1 ? mix(c, '#ffc460', 0.35 * v) : c); if (z > 0.65) px(WIN[i][0] + 1, WIN[i][1] + y, y & 1 ? mix(e, '#ffc460', 0.35 * v) : e); } }
  }
  /* fire under the copper */
  v = 0.8 + 0.12 * Math.sin(k.t * 3.1) + 0.08 * Math.sin(k.t * 5.3); px(94, 35, '#ffb040', 0.95); px(95, 35, '#ffe080', v); px(93, 35, '#ff7c3c', 0.6 * v); puff(95, 33, 5 + 4 * P.dk, '#ff9440', (0.14 + 0.42 * P.dk) * v); if (P.dk > 0.02) puff(96, 38, 9, '#ffa850', 0.3 * P.dk * v);
  if (P.fg > 0.05 && P.dk > 0.05) { puff(79, 24, 15, '#ffb870', 0.4 * a * P.fg * P.dk); puff(96, 32, 13, '#ffb870', 0.45 * a * P.fg * P.dk); }
  /* the village far off */
  v = clamp(s.wn * 3 - 1.6, 0, 1) * P.dk * (1 - 0.8 * P.fg) * (1 - 0.5 * P.hz); if (v > 0.02) [[8, 25], [12, 23], [20, 22], [24, 24], [17, 25], [28, 26]].forEach(function (q, n) { px(q[0], q[1], '#ffcc78', v * (0.75 + 0.15 * Math.sin(n * 2 + k.t * 0.5))); });
}
function mist(k) {
  var F = P.fg, Z = P.hz * 0.7; if (F + P.hz < 0.01) return; var i = 0, j = 0, x, y, a, c0 = CUR[5][0], c1 = CUR[5][1], c2 = CUR[5][2], o = Math.floor(k.t * 2.2), r1, gz = G.z, fz = G.fz, nb = G.nb, lv = 0.1 * Math.sin(k.t * 0.42);
  for (y = 0; y < H; y++) { r1 = ((y >> 1) + 20 & 63) << 8; for (x = 0; x < W; x++, i++, j += 3) { a = gz[i] * Z + F * (fz[i] * 1.22 - 0.38 + lv + 1.15 * (nb[r1 + (x + o & 255)] - 0.2)); if (fz[i] === 1 && a < F * 0.93) a = F * 0.93; if (a < 0.06) continue; if (a > 0.93) a = 0.93; a = Math.floor(a * 16) / 16; fb[j] += (c0 - fb[j]) * a; fb[j + 1] += (c1 - fb[j + 1]) * a; fb[j + 2] += (c2 - fb[j + 2]) * a; } }
}
/* ---- single flowers on the ribbon in front, in loose sprays: [x at the foot, height, seed, lean] ---- */
var SPK = [[59, 9, 4, -2], [65, 13, 3, -5], [67, 18, 8, -1], [71, 12, 2, 4], [86, 12, 6, -5], [88, 17, 12, 0], [92, 13, 1, 4], [108, 13, 17, -5], [111, 19, 9, 0], [115, 14, 14, 4], [126, 13, 21, -2]];
function spikes(k, s) {
  var i, j, q, h, x, y, u, w, b, c = [], g, l, n, sn = Math.max(P.sn, P.sl * 0.6, P.ha * 0.5), sc, fl = Math.min(1, P.fa), gg, dk, a, f;
  for (i = 0; i < 4; i++) { l = i / 3; a = lit(blend4(LV, i + 1), [0.75 + l * 0.25, 0.05 + l * 0.95, 0.15 + l * 0.85], 1.2); c.push(fl > 0.03 && i > 1 ? mix(a, '#fff4ff', fl * 0.6) : a); } dk = lit(blend4(LV, 0), [0.35, 0.02, 0.02]); g = lit(blend4(LF, 2), [0.95, 0.55, 0.55]); sc = lit(MT[9].d[4], [0.97, 0.7, 0.75]);
  for (n = 0; n < 2; n++) for (i = 0; i < SPK.length; i++) { /* first the shade behind them all, then the flowers */
    q = SPK[i]; h = q[1]; gg = gust(k, q[0] + 6); b = P.bl * (2 + 4.2 * gg) + 1.6 * gg * P.wa + Math.sin(k.t * (0.9 + 0.13 * (q[2] % 5)) + q[2]) * (0.8 + P.rn * 0.5) - q[3] * (1 + P.bt * 0.7); f = 1 - 0.25 * P.bl * gg - 0.12 * P.bt;
    for (j = 0; j <= h; j++) {
      u = j / h; y = Math.round(64 - j * f); x = Math.round(q[0] - b * u * u); l = h - j; if (u < 0.36) { if (n) px(x, y, g); else px(x + 1, y, dk); continue; }
      a = l % 3 === 2 && l < h * 0.6; if (!n) { px(x - 2, y, dk); px(x + 2, y, dk); if (l === 0) px(x, y - 1, dk); continue; }
      if (sn > 0.1 && (l < 2 && sn > 0.3 || l % 3 === 0 && u > 0.55 && hsh(j * 3 + q[2]) < sn)) { px(x, y, sc); if (l) px(x - 1, y, sc); if (l > 1) px(x + 1, y, c[1]); continue; }
      if (l < 1) px(x, y, c[3]); else if (l < 2) { px(x, y, c[3]); px(x + 1, y, c[1]); } else { px(x - 1, y, a ? c[2] : c[3]); px(x, y, a ? c[1] : c[2]); px(x + 1, y, a ? dk : c[1]); }
    }
  }
}
/* ---- larger events ---- */
/* swallows low over the ribbons: they come in past the edge, sweep, and are gone; each has its own height and time */
var SWP = [{ y: 34, v: 31, a: 11, f: 1.05, z: 1, d: 0 }, { y: 44, v: 27, a: 6, f: 0.9, z: 1, d: 1.3 }, { y: 28, v: 23, a: 7, f: 1.3, z: 0, d: 0.7 }, { y: 31, v: 19, a: 4, f: 1.1, z: 0, d: 2.6 }];
var SWF = [['w.....w', '.ww.ww.', '..bbb..', '...l...'], ['.......', 'wwwbwww', '.wbbbw.', '...l...'], ['...b...', '.wbbbw.', 'ww.l.ww', 'w.....w']], SWS = [['b.b', '.b.'], ['...', 'bbb'], ['.b.', 'b.b']];
/* they pass behind the buildings, never across the windows */
function walled(x, y) { var m = x < 0 || x >= W || y < 0 || y >= H ? 0 : G.m[y * W + x]; return m > 2 && m < 6 || m > 10 && m < 14; }
function swallows(k, s) {
  var S_ = s.sw_ || (s.sw_ = { w: 0.001, on: 0, dir: 1, u: 0.001, n: 0 }), ok = s.hr < 2 && { clear: 1, partly: 1, windy: 1, cloudy: 1, lightning: 1 }[s.sc], i, q, x, y, R, c, d, l, f, j, z, g = 0, p;
  if (!S_.on) { S_.w -= k.dt; if (ok && S_.w <= 0 && s.ka > 6 || s.first && ok) { S_.on = 1; S_.u = s.first ? 1.2 : 0; S_.dir = S_.n++ & 1 ? -1 : 1; } if (!S_.on) return; } S_.u += k.dt;
  c = C('#0c1030'); d = C('#1c2454'); l = shade_('#fffaf4', [1, 0.9, 0.7]);
  for (i = 0; i < 4; i++) { q = SWP[i]; p = (S_.u - q.d) * q.v - 8; if (p < 140) g = 1; if (p < -6 || p > 138) continue; x = Math.round(S_.dir > 0 ? p : 127 - p); y = Math.round(q.y + q.a * Math.sin(p * 0.05 * q.f + i * 2)); f = m1(S_.u * 1.1 + i * 0.4, 1); f = f > 0.55 ? 1 : [0, 1, 2, 1][Math.floor(S_.u * 7 + i) & 3]; R = q.z ? SWF[f] : SWS[f];
    for (j = 0; j < R.length; j++) for (z = 0; z < R[j].length; z++) if (R[j].charAt(z) !== '.' && !walled(x + z, y + j)) px(x + z, y + j, R[j].charAt(z) === 'l' ? l : R[j].charAt(z) === 'w' ? d : c); if (q.z && !walled(x + (S_.dir > 0 ? 0 : 6), y + 2)) { px(x + (S_.dir > 0 ? 0 : 6), y + 2, c); } }
  if (!g) { S_.on = 0; S_.w = 5.5; }
}
/* a little whirl of petals wanders along the brow, leaning, frayed, never a solid thing */
function whirl(k, s) {
  var w = s.wh || (s.wh = { on: 0, w: 4.001, x: 0.001, a: 0.001 }), ok = s.hr < 2 && { clear: 1, partly: 1, windy: 1, lightning: 1 }[s.sc], i, p, h, r, x, y, c, bx, a, n, f; if (!w.on) { w.w -= k.dt; if (s.first && ok) w.w = 7; if (!ok || w.w > 0 || s.ka < 7) return; w.on = 1; w.x = 136; w.a = 0; }
  w.x -= k.dt * (9 + 6 * P.bl); w.a = clamp(w.a + (ok ? 0.5 : -0.5) * k.dt, 0, 1); if (w.x < -14 || !ok && w.a <= 0) { w.on = 0; w.w = 9; return; }
  c = ['#e0a8fc', '#f0b8fc', '#e8b0ff', '#a070e8'].map(function (h) { return shade_(h, [1, 1, 0.9]); }); c.push(shade_('#4030a0', [0.5, 0.1, 0.1])); bx = w.x; y = 50 + 2.5 * Math.sin(w.x * 0.045);
  /* one thin thread of petals winds up out of the ribbon: close together at the foot, looser and frayed at the tip */
  for (n = 0; n < 2; n++) for (i = 0; i < 32; i++) { /* the shade it throws on the rows, then the petals */
    if (hsh(i * 7.7) > w.a) continue; p = m1(i / 32 + k.t * 0.05, 1); if (p > 0.86 && i & 1) continue; h = Math.pow(p, 0.9) * 22; r = 1 + p * 5; a = p * 13 - k.t * 3; x = Math.round(bx + Math.cos(a) * r + h * 0.4 + Math.sin(k.t * 0.8 - p * 2.5) * 1.5 * p); r = Math.round(y - h + Math.sin(a) * r * 0.32 + (hsh(i * 4.3) - 0.5) * 1.5 * p); f = Math.sin(a) > -0.35;
    if (!n) { px(x + 1, r + 1, c[4], f ? 0.7 : 0.35); } else { px(x, r, c[f ? i % 3 : 3]); if (p < 0.8 && hsh(i * 2.9) > 0.2) px(x + 1, r, c[f ? (i + 1) % 3 : 3]); } }
  for (i = 0; i < 4; i++) { p = m1(k.t * 0.5 + i / 4, 1); px(Math.round(bx + (i & 1 ? 1 : -1) * (6 - p * 5)), Math.round(y + 1 - p * p * 2), c[i % 3], w.a); }
}
/* petals torn off by the mistral stream away low over the rows */
function petals(k, s) {
  var L = s.pt_ || (s.pt_ = []), i, q, v = clamp((P.bl - 0.4) * 1.8, 0, 1), c, x, y, rd = Math.random; if (!L.length) for (i = 0; i < 40; i++) L.push({ x: hsh(i * 3.7) * 140, y: 22 + hsh(i * 5.3) * 42, v: 34 + hsh(i) * 30, on: hsh(i * 2.9) < v }); if (v < 0.01 && !s.pa) return; s.pa = 0;
  c = ['#c89cff', '#f0c8ff', '#fff0fc'].map(function (h) { return shade_(h, [1, 0.9, 0.8]); });
  for (i = 0; i < 40; i++) { q = L[i]; q.x -= q.v * k.dt * (0.6 + 0.8 * P.bl); if (q.x < -4) { q.x = 130 + rd() * 24; q.y = 20 + Math.pow(rd(), 0.7) * 42; q.on = rd() < v; } if (!q.on) continue; s.pa = 1; x = Math.floor(q.x); y = Math.floor(q.y + 2.4 * Math.sin(q.x * 0.09 + i)); px(x, y, c[i % 3], 0.95); px(x + 1, y, c[i % 3], 0.6); if (i % 4 === 0) px(x, y + 1, c[i % 3], 0.8); }
}
/* water from the eaves: a broken stream at the corner of the still house, thin drips elsewhere */
function gutters(k, s) {
  var v = clamp((P.rn - 0.2) * 1.6, 0, 1), i, y, c, t = k.t, big = P.wm; if (v > 0.05) { c = shade_('#e4f4ff', [0.95, 0.75, 0.8]); for (y = 26; y < 37; y++) if (wnoise(3, (y - t * 19) * 0.4) < 0.4 + 0.35 * v) { px(104, y, c, 0.9); if (big > 0.4 && y > 27) px(105, y, c, 0.7); } if (wnoise(7, t * 5) > 0.35) { px(102, 36, c, 0.7); px(106, 36, c, 0.7); }
    for (i = 0; i < 5; i++) { y = 20 + m1(t * (0.9 + i * 0.13) + i * 0.37, 1) * 14; if (hsh(i * 3.1) < v) { px(73 + i * 4 - (i > 2 ? 1 : 0), y, c, 0.75); if (big > 0.4) px(73 + i * 4 - (i > 2 ? 1 : 0), y - 1, c, 0.6); } } for (i = 0; i < 2; i++) { y = 34 + m1(t * 1.3 + i * 0.5, 1) * 7; px(100 + i * 9, y, c, 0.8); } }
  if (P.sl > 0.4) { c = shade_('#eaf6ff', [0.95, 0.75, 0.8]); for (i = 0; i < 6; i++) { px(74 + i * 3, 20, c); if (i & 1) px(74 + i * 3, 21, c, 0.8); y = 21 + m1(t * (0.6 + i * 0.11) + i * 0.3, 1) * 12; px(74 + i * 3, y, c, 0.85); } }
}
/* a load of snow slides off the pine, or slush off the house roof: a torn slab breaks up as it drops, then powder */
function slide(k, s) {
  var T = 12, u = m1(k.t, T) - 5, p = P.sn > 0.75, r = P.sl > 0.6, i, x, y, c, x0, y0, y1, h; s.ld_ = p ? u > 0 && u < 6.9 ? smooth01(u, 0, 0.35) * (1 - smooth01(u, 3, 6.9)) : 0 : 0; if (!p && !r || u < 0 || u > 2.6) return;
  c = shade_(p ? '#ffffff' : '#d4e0ec', [0.98, 0.65, 0.75]); x0 = p ? 107 : 81; y0 = p ? 20 : 19; y1 = p ? 44 : 35; for (i = 0; i < 34; i++) { h = u - hsh(i * 2.1) * 0.35; if (h < 0) continue; x = x0 + (hsh(i * 3.3) - 0.5) * (p ? 5 : 11); y = y0 + 30 * h * h; if (y < y1 - hsh(i) * 2) { px(x, y, c); px(x + 1, y, c, 0.9); if (i & 1) px(x, y + 1, c, 0.9); } else { h = u - Math.sqrt((y1 - y0) / 30); if (h > 0 && h < 1.5) px(x + (x - x0) * h * 0.9, y1 - Math.sin(Math.min(1, h) * PI) * (1.5 + 4 * hsh(i * 5)) , c, 0.85 * (1 - h / 1.5)); } }
}
/* a falling star now and then on a clear night */
function star(k, s) { var u = m1(k.t, 19) - 7, a, i, n = Math.floor(k.t / 19), x, y; if (HWT[2] < 0.9 || u < 0 || u > 1.1 || P.oc + P.ms + P.fg + P.th > 0.3) return; x = 12 + 22 * hsh(n * 3.1) + u * 26; y = 3 + 3 * hsh(n) + u * 7; for (i = 0; i < 7; i++) { a = (1 - i / 7) * Math.sin(u / 1.1 * PI); if (y - i * 0.27 < 13) px(x - i, y - i * 0.27, '#e8ecff', a * 0.9); } }

function even() { for (var i = 0, n = NP * 3; i < n; i++) fb[i] = (fb[i] & 252) | 2; }
/* ---- falling things ---- */
function dry(x, y) { return false; }
function falling(k, s) {
  var i, q, j, a, dt = k.dt, t = k.t, R = s.rn || (s.rn = []), c, n, sl, Lh, x, y, rn = clamp((P.rn - 0.12) * 1.15, 0, 1), st = clamp((P.st - 0.25) * 1.35, 0, 1), hl = clamp((P.hl - 0.25) * 1.35, 0, 1), fk = clamp((P.fk - 0.25) * 1.35, 0, 1), big = s.wt.downpour, g = s.rg || (s.rg = []), rd = Math.random;
  c = mix(lit([236, 246, 255], 0.95), '#ecf6ff', 0.35);
  if (!R.length) for (i = 0; i < 130; i++) R.push({ x: hsh(i * 3.3) * 170, y: hsh(i * 5.1) * 70, g: 30 + hsh(i * 9.7) * 34, r: hsh(i * 1.9), on: hsh(i * 1.9) < rn, d: i % 3 });
  sl = -P.bl * 0.62; for (i = 0; i < 130; i++) { q = R[i]; a = (q.d ? 58 : 44) * (0.9 + q.r * 0.2); q.y += a * dt; q.x += a * sl * dt; if (q.y > q.g) { x = Math.floor(q.x); y = Math.floor(q.g); if (q.on && x > 0 && x < W && y < H && !dry(x, y)) g.push([x, y, 0]); q.y = -4 - rd() * 14; q.x = rd() * (W - 64 * sl) ; q.g = 30 + rd() * 34; q.on = rd() < rn; } if (!q.on) continue; Lh = Math.round((q.d ? 4 : 2) + big * 5); for (j = 0; j < Lh; j++) { x = Math.floor(q.x - j * sl); y = Math.floor(q.y - j); if (x >= 0 && x < W && y >= 0 && y < H && !dry(x, y)) bl3((y * W + x) * 3, c, (q.d ? 0.6 : 0.34) * (1 - j / Lh * 0.6)); } }
  if (g.length > 26) g.splice(0, g.length - 26); for (i = g.length - 1; i >= 0; i--) { q = g[i]; q[2] += dt * 1.8; if (q[2] >= 1) { g.splice(i, 1); continue; } if (NN[q[1] * W + q[0]] >= 40 && NN[q[1] * W + q[0]] < 45) { a = 1 + Math.floor(q[2] * 3); px(q[0] - a, q[1], c, 0.6 * (1 - q[2])); px(q[0] + a, q[1], c, 0.6 * (1 - q[2])); } else if (q[2] < 0.5 && q[1] > 42) { px(q[0] - 1, q[1] - 1, c, 0.5); px(q[0] + 1, q[1] - 1, c, 0.5); } }
  var F = s.fk || (s.fk = []); if (!F.length) for (i = 0; i < 90; i++) F.push({ x: hsh(i * 4.1) * W, y: hsh(i * 6.3) * 64, on: hsh(i * 2.3) < fk ? 1 : i < 60 && hsh(i * 2.3) < st ? 2 : 0, v: 5.5 + hsh(i) * 5, b: i % 3 === 0 }); var wc = mix(lit([255, 255, 255], 0.95), '#ffffff', 0.4), sc_ = mix(wc, CUR[5], 0.15);
  for (i = 0; i < 90; i++) { q = F[i]; q.y += dt * (q.on === 2 ? 30 : q.v); q.x -= dt * (1 + P.bl * 26) * (q.on === 2 ? 3 : 1); if (q.y > (q.b ? 63 : 36 + 27 * hsh(i * 8))) { q.y = -2 - rd() * 8; q.x = rd() * 140 - 4; n = rd(); q.on = n < fk ? 1 : i < 60 && rd() < st ? 2 : 0; } if (!q.on) continue; x = Math.floor(q.x + (q.on === 1 ? Math.sin(t * 0.8 + i) * 2 : 0)); y = Math.floor(q.y); if (x < 0 || x >= W || dry(x, y)) continue; if (q.on === 2) { px(x, y, sc_, 0.9); px(x, y - 1, sc_, 0.6); if (q.b) { px(x + 1, y, sc_, 0.8); px(x, y - 2, sc_, 0.35); } } else { px(x, y, wc, 0.95); if (q.b) { px(x + 1, y, wc, 0.8); px(x, y + 1, wc, 0.8); px(x + 1, y + 1, wc, 0.6); } } }
  var Q = s.hb || (s.hb = []); if (!Q.length) for (i = 0; i < 46; i++) Q.push({ x: hsh(i * 4.7) * W, y: hsh(i * 5.9) * 60 - 4, g: 33 + hsh(i * 8.1) * 30, v: 58, b: 0, on: hsh(i * 3.9) < hl });
  for (i = 0; i < 46; i++) { q = Q[i]; var gg = q.x > 73 && q.x < 91 && q.g < 36 ? 17 : q.g; q.v += 130 * dt * (q.b ? 1 : 0); q.y += q.v * dt; q.x += dt * (q.b ? q.k : -6); if (q.y >= gg && q.v > 0) { if (q.b < 2) { q.y = gg; q.b++; q.v = q.b === 1 ? -38 : -20; q.k = (rd() - 0.5) * 26; } else { q.y = -3 - rd() * 30; q.x = rd() * W; q.g = 33 + rd() * 30; q.v = 58; q.b = 0; q.on = rd() < hl; } } if (!q.on || dry(q.x, q.y)) continue; px(q.x, q.y, '#ffffff', 1); if (q.g > 44) { px(q.x + 1, q.y, wc, 1); px(q.x, q.y + 1, wc, 1); px(q.x + 1, q.y + 1, mix(wc, '#90b0d0', 0.4), 1); } }
}
W3.add({ id: 'lavenderhills', name: 'Lavender Hills', how: 'Wind and light run in violet, blue and pink along thick ribbons of lavender that curl over the hills to a stone farmhouse; water, hail, slush, snow and fog lie between and on the ribbons', ev: [], draw: function (c, o) {
  var k = wk(c, o), s = c.st.lvn || (c.st.lvn = {}), F; if (!G) build(); k.s = s; state(k, s, o); P.wm = s.wt.downpour + s.wt.storm * 0.6; P.lp = s.wt.cloudy + 0.5 * s.wt.fog * 0; P.cy = 0.32 * (1 - P.sn) * (1 - 0.6 * P.bt); s.ld_ = s.ld_ || 0;
  WFLOOR = 0.5 - 0.2 * Math.max(P.lu, P.fg * 0.3); storm_(k, s); heaven(k, s); star(k, s); clouds(k, s); F = flash(k, P.th + P.ms * 0.7); if (s.sfr.on && s.wt.storm < 0.5) F = { a: s.sfr.flash, n: s.sfr.nb | 0, x: s.sfr.fx || 40, y: s.sfr.fy || 8 }; P.fa = F.a; if (s.sfr.on) STORMF.draw(s.sfr, fb, W, H, s.hw, [CUR[0], CUR[1], CUR[2]], null, null); if (P.ms > 0.5 && F.a > 0.02 && !s.sfr.on) { puff(62, 6, 26, '#e8e4ff', F.a * 0.5); bolt(F, 53, 8, 9); }
  land(k, s); if (P.fa > 0.02) edges(P.fa);
  if (s.bow !== undefined) { s.bow += k.dt; if (s.bow > 80) s.bow = undefined; } s.bi = clamp((s.bi || 0) + (s.bow > 5 && s.hr === 0 ? k.dt / 7 : -k.dt / 12), 0, 1); bow_(100, 44, 41, 6, smooth01(s.bi, 0, 1) * s.hw[0] * 0.45);
  lowcloud(k, s); trees(k, s); smoke(k, s); pineShade(k); mist(k); windows(k, s); gutters(k, s);
  whirl(k, s); swallows(k, s); slide(k, s); pine(k, s); petals(k, s); spikes(k, s); falling(k, s); even(); s.first = false;
} });
