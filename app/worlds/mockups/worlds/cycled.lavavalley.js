/* Lava Valley, twelve weathers, nobody there. One fixed place painted once into maps: a cone with a glowing crater; two braided strands run down it, feed a thin
   arm that creeps left and passes under a stone arch, and a broad fall of four ropes over an uneven ledge; below, a wide slow bend of drifting crust plates pushes
   its tongue into a dark lake, where steam towers rise. On the right a green island the lava spared, with one flowering tree.
   Lava is colour cycling: one ramp of heat from crust through crimson and orange to white-gold runs through maps of "how far along the flow".
   Weather and hour are eased numbers; s.wt weather weights, s.hw hour weights, s.g slow ground, s.et the clock of the larger events. */
var WX = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
/* materials, five shades dark to light; l = rain-wet, y = dry */
var MT = [null,
  { d: ['#a8b4dc', '#b0bce0', '#b8c4e4', '#c4d0ea', '#d8e0f2'] },                                             /* 1 far ridge */
  { d: ['#7c6c98', '#9080a6', '#a894b4', '#c4acc0', '#e0c8cc'], l: ['#66628e', '#7874a0', '#8e88b0', '#a8a0c0', '#c4bcd0'] }, /* 2 cone */
  { d: ['#76688e', '#867a9e', '#988cae', '#aea0ba', '#c8bac8'], l: ['#5e5a84', '#6e6a94', '#807ea6', '#9896b8', '#b4b4cc'] }, /* 3 old lava */
  { d: ['#3f9a64', '#55b068', '#72c46c', '#96d874', '#c0ea88'], l: ['#2c9c64', '#3cb864', '#54d060', '#80e86c', '#b8f888'], y: ['#8a9484', '#a0a888', '#b8bc90', '#d0d09c', '#e6e4b4'] }, /* 4 grass */
  { d: ['#645a88', '#786e9a', '#9086ae', '#aca2c2', '#ccc4d6'], l: ['#525080', '#646292', '#7a78a6', '#9694bc', '#b8b6d2'] }, /* 5 basalt columns */
  { d: ['#b0a0b8', '#bcaec0', '#c8bcc8', '#d6ccd2', '#e8dede'], l: ['#8c88ac', '#9894b4', '#a6a2be', '#b8b4ca', '#ccc8d6'] }, /* 6 ash gravel */
  { d: ['#3c94cc', '#4ca4d8', '#64b8e4', '#8cd0f0', '#dcf4ff'] },                                             /* 7 water */
  { d: ['#5c4a78', '#685482', '#786090', '#8c7098', '#a486a4'] },                                             /* 8 baked rim beside the lava */
  { d: ['#b0c0e4', '#c4d2f2', '#d8e4fa', '#ecf3ff', '#ffffff'] },                                             /* 9 snow, hail */
  { d: ['#8c9cb4', '#a0b0c4', '#b4c2d2', '#c8d6e2', '#e2ecf2'] },                                             /* 10 slush */
  { d: ['#98d0ec', '#b0dcf4', '#c8e8fa', '#e0f4ff', '#ffffff'] },
  { d: ['#2c6c64', '#38846c', '#4ca074', '#70bc7c', '#a4d890'], l: ['#206860', '#2c8468', '#3ca46c', '#5cc474', '#94e488'], y: ['#5c7c78', '#6c9080', '#88a888', '#a8c094', '#ccd8a8'] }, /* 12 the wood */
  { d: ['#b84484', '#d85c94', '#f07ca8', '#ffa4c0', '#ffd4dc'] },                                            /* 13 blossom */
  { d: ['#5c4468', '#70547c', '#886890', '#a484a4', '#c4a4b8'] }];                                            /* 11 ice */
MT.forEach(function (m) { if (m) for (var q in m) m[q] = m[q].map(C); });
/* bl wind, cr crust on the river, v vigour of the lava fall, em embers, sm steam off the lava, pl plume, as ash in it, fg fog, hz haze, oc overcast, ms cloud mass,
   lu rain-wet, dr dry, su sun or moon showing, sn snow, ha hail, sl slush, fl puddles, ic ice, sh cloud shade, rn rain, hl hail, st sleet, fk flakes, ld dimmer land */
var NUM = {
  clear: { cl: -0.1, ct: 8, ht: 0.7, vp: 2.6, pz: 0.7, cr: 0.5, v: 0.6, em: 0.35, pl: 0.5, su: 1 },
  partly: { cl: 0.12, ct: 8, ht: -0.5, vp: 2.1, pz: 0.8, sk: 1, cr: 0.45, v: 0.65, em: 0.35, pl: 0.55, su: 0.9, sh: 1, bl: 0.1 },
  windy: { cl: -0.15, ct: 9, ht: 0.2, vp: 3.2, pz: 0.55, rp: 1, cr: 0.34, v: 0.75, em: 1, pl: 0.75, bl: 1, su: 1 },
  cloudy: { cl: 0.66, w1: 1, ct: 6.6, sk: 3.4, ht: -1.7, vp: 1.1, pz: 1, cr: 0.62, v: 0.5, em: 0.2, pl: 0.55, oc: 0.85 },
  fog: { cl: 0.9, w1: 1.9, w2: 0.1, ct: 9, sk: 3, ht: -0.2, vp: 1.4, pz: 0.45, cr: 0.5, v: 0.55, em: 0.1, pl: 0.4, fg: 1, oc: 0.2, su: 0.45, sm: 0.12 },
  rain: { cl: 0.6, w1: 1.7, w2: 0.5, ct: 8.6, sk: 1.2, ht: -1.3, vp: 1.5, pz: 0.8, sp: 1, cr: 0.66, v: 0.5, em: 0.1, pl: 0.55, sm: 0.5, oc: 1, lu: 1, hz: 0.2, rn: 0.5, fl: 0.45 },
  downpour: { cl: 1, w1: 1, w2: 0.45, ct: 5.2, sk: 0.4, ht: -1.5, vp: 0.5, pz: 1, wd: 1, cr: 0.98, v: 0.42, em: 0, pl: 0.5, sm: 1, oc: 0.8, lu: 1, hz: 0.75, rn: 1, fl: 1.1, ld: 0.1, lc: 1, dl: 1 },
  hail: { cl: 0.2, w1: 0.8, ct: 8, sk: 1, ht: -0.1, vp: 1.8, pz: 0.75, cr: 0.66, v: 0.55, em: 0.1, pl: 0.5, sm: 0.3, ms: 0.5, oc: 0.2, su: 0.6, hl: 1, ha: 0.8, bl: 0.12 },
  sleet: { cl: 0.78, w1: 1.3, w2: 0.2, ct: 7, sk: 1, ht: -0.9, vp: 0.9, pz: 0.9, gs: 1, cr: 0.8, v: 0.5, em: 0.1, pl: 0.5, sm: 0.45, oc: 1, lu: 0.7, hz: 0.3, st: 1, sl: 1, fl: 0.7, ic: 0.3, bl: 0.12 },
  snow: { cl: 0.12, w1: 0.8, ct: 8, sk: 0.5, ht: 0.7, vp: 1.2, pz: 1.05, nr: 1, cr: 0.6, v: 0.5, em: 0.15, pl: 0.6, sm: 0.25, oc: 0.4, fk: 1, sn: 1, ic: 0.8, hz: 0.12, su: 0.5 },
  lightning: { cl: -0.3, ct: 9, ht: 0.3, vp: 4, pz: 0.5, sg: 1, cr: 0.4, v: 0.8, em: 0.8, pl: 1, as: 1, dr: 0.9, ld: 0.2, su: 0.2 },
  storm: { cl: 0.28, w1: 1, ct: 8, sk: 0.6, ht: 0.2, vp: 2.6, pz: 0.75, qn: 1, rp: 0.4, cr: 0.42, v: 1, em: 0.9, pl: 1, as: 0.85, sm: 0.4, oc: 0.6, ms: 1, bl: 0.85, lu: 0.8, rn: 0.8, fl: 0.8, hz: 0.12, ld: 0.25 }
};
/* the lava itself: cl how far the crust has closed, w1 w2 width of wide and fine cracks, ct their heat, sk heat of the skin, ht hotter or cooler melt, vp speed,
   pz size of the plates, gs grey slush, nr black rim along the banks, sp spots of rain, wd breakouts through the crust, sg surges, qn quenched by waves, rp ripples */
var KEYS = ['cl', 'w1', 'w2', 'ct', 'sk', 'ht', 'vp', 'pz', 'gs', 'nr', 'sp', 'wd', 'sg', 'qn', 'rp', 'bl', 'cr', 'v', 'em', 'sm', 'pl', 'as', 'fg', 'hz', 'oc', 'ms', 'lu', 'dr', 'su', 'sn', 'ha', 'sl', 'fl', 'ic', 'sh', 'rn', 'hl', 'st', 'fk', 'ld', 'lc', 'dl'];
/* light of each weather by day, dusk, night: sky top, middle, foot | shade | light | air | cloud dark, cloud lit */
var LT = {
  clear: ['5c9cec a0c8f6 ffe4d0 c4b8e8 fffaee e8dcec bcc8e8 ffffff', '2a1c5c 7050a4 ffac7c 544484 ffb884 b088b0 4c3478 ffb494', '0a103c 1c2460 4c4490 40488c b8c8ff 504c90 20285c 5c64b0'],
  partly: ['4a90ea 8cbcf4 dce8f8 a4a4e0 fff8e4 dce0f4 a8b4e0 ffffff', '0c4a68 3c9c98 fce48c 565084 ffc88c b8bc98 b07c84 ffd8a4', '141a50 2c3c88 6478c4 48549c c8d4ff 6478b8 34448c 8c9ce0'],
  windy: ['2c74dc 68acf2 cce4fa b0b8f0 fffcec d4e4f8 b4ccf0 ffffff', '3c1850 b0304c ff9040 603464 ff9458 d86c54 702850 ff9458', '06242e 0e4854 388c8c 285c68 a8f0e0 408484 14444c 5cb0a4'],
  cloudy: ['a4aec8 bac0d2 d8dce4 c0c2dc e8e8f0 ccd0e0 98a2c0 dcdee8', '3a4864 5e6c8a f8bc94 666c94 f4c0a0 98a0b8 3e4a68 98a0b8', '1a2036 2e3650 5c6484 4c5480 a4b4d8 585f80 242a44 505a7c'],
  fog: ['c8ccda d8d8e0 eae4e2 c8c8dc f8f0ea e0dce4 c4c4d4 f0ecee', '54487c a07090 f4b494 5c4c78 ffc494 b88490 806484 f0b894', '1c1c34 3c3850 7c6478 40406a c4c4e0 443c58 342f48 948498'],
  rain: ['88acb8 a4c4cc cce4e0 b4d0d4 e4f4ec c0dad8 7c9cac c0d8dc', '143c50 2e6474 90c0b4 487088 b4d8cc 689ca0 184454 58909c', '0a1c36 163c58 34688c 285888 88b8dc 3c6888 0c2440 2c5478'],
  downpour: ['586c8c 7c90aa b0c0d0 8094b4 b4c4d4 a0b0c4 44587a 7488a4', '1c2248 383f72 8088c0 50588c a8b0e8 747cb0 1c2248 5c649c', '0a0e2c 1a2054 3c448c 38428c 8c9ce8 4c5494 0e1234 383f80'],
  hail: ['4c90b8 90c8d8 e4f6ee a8c4dc fcfff2 d4eaec 5c8cb0 e4f4f4', '202c4a 586070 fcd86c 505c88 ffe08c b8b098 242e4c a89c68', '0c2644 1e5078 60a8cc 386894 c0ecff 5c94b4 12304e 5498bc'],
  sleet: ['8c98aa a4aebe c0c8d2 a8b0c4 ccd2de b4bcca 78869a b0bac8', '3a4654 5e6a74 acb8b4 647484 c4ccc0 8c9ca0 34404c 808c94', '161e24 2a383e 586e74 465e68 a0c0c4 587478 1a262c 445c64'],
  snow: ['98b4e2 bcd0f0 e6eefa bccaec ffffff d8e4f6 a8bce2 f4f8ff', '2c4ca0 7488d4 f8bcdc 6480cc ffc8dc b0b0e4 5068b8 f0b8dc', '141e58 2a4494 6488d4 4060b4 d0e4ff 5c80c8 2c4490 7c9ce0'],
  lightning: ['6458dc c094f4 ffdcc4 9c90ec ffe4e8 e0bcec 7468c0 e0b8f0', '280e4c 90307c ffa080 483078 ffb8a0 b85c84 3c1c58 b04c84', '140a30 40205f a060a8 4c3480 d09cf0 643c84 20103c 6c4090'],
  storm: ['3c4660 747c94 f8dca4 7c88ac c8d0dc 949cb0 38405c 78809c', '0e1622 34343f f07038 40486c f08858 685864 141a28 5c4c58', '060a14 1a1826 743c40 303c60 a0b8dc 4c4458 0a0c18 3c344c']
};
for (var q0 in LT) LT[q0] = LT[q0].map(function (l) { return l.split(' ').map(function (h) { return C('#' + h); }); });

/* ---- the place ---- */
var G = null, VX = 82, VY = 15;
/* value noise that repeats every 256 x 64, so nothing that scrolls ever shows a cut edge */
function tn(x, y, cx, cy, sd) { var u = x / cx, v = y / cy, xi = Math.floor(u), yi = Math.floor(v), nx = 256 / cx, ny = 64 / cy, f = u - xi, g = v - yi; f = f * f * (3 - 2 * f); g = g * g * (3 - 2 * g); function h(a, b) { return hsh(m1(a, nx) * 1.31 + m1(b, ny) * 57.7 + sd); } var a = h(xi, yi), b = h(xi + 1, yi), c = h(xi, yi + 1), d = h(xi + 1, yi + 1); return a + (b - a) * f + (c - a) * g + (a - b - c + d) * f * g; }
function shore(x) { return 50.6 + 0.8 * Math.sin(x * 0.21 + 1) + 0.6 * Math.sin(x * 0.53) + 2 * smooth01(x, 40, 60); }
function edge(x) { return 36.4 + 4 * smooth01(x, 101, 108) + 1.8 * (wnoise(x * 0.33, 7) - 0.5); }
function foot(x) { return 47.5 - 11.5 * smooth01(x, 82, 67) + 5.5 * smooth01(x, 100, 112) + 1.1 * wnoise(x * 0.4, 3); }
function coneW(y) { y = Math.max(0, y - VY); return 5.6 + 0.85 * y + 0.055 * y * y; }
/* the lava, as lines with a half width; f = how much closer rows count (seen at a slant) */
var FLOWS = [
  { k: 0, f: 1, p: [[82, 14.5, 1.9], [80.2, 18, 1.1], [84.6, 21.2, 1.1], [82, 25, 1.3], [88, 28.4, 1.6], [87, 32, 2.6]] },
  { k: 5, f: 1, p: [[80.2, 19.4, 0.9], [75, 21.6, 0.9], [75.6, 24.4, 0.9], [69.5, 27, 0.8], [68.5, 30.4, 0.6]] },
  { k: 1, f: 1.8, p: [[84, 31.5, 3.6], [90, 33.8, 5], [97, 36, 6.2]] },
  { k: 4, f: 1.7, p: [[84, 33, 2.4], [78, 34.2, 1.9], [73.5, 37, 1.9], [67, 37.6, 1.9], [62.5, 40.8, 2], [55, 41.4, 2.1], [49.5, 44.4, 2.1], [40, 44.8, 2.2], [34, 46.6, 2.3], [27, 48.6, 2.6], [23, 52, 3]] },
  { k: 1, f: 2, p: [[94, 48.6, 10.5], [89, 50.6, 11.5], [79, 53.6, 13], [67, 57.2, 16], [52, 61.4, 18.5]] }];
function flowAt(F, x, y) { var P = F.p, i, a, b, dx, dy, L, u, px_, py_, d, best = 1e9, r = null, S = 0; for (i = 0; i < P.length - 1; i++) { a = P[i]; b = P[i + 1]; dx = b[0] - a[0]; dy = (b[1] - a[1]) * F.f; L = Math.sqrt(dx * dx + dy * dy); u = clamp(((x - a[0]) * dx + (y - a[1]) * F.f * dy) / L / L, 0, i === P.length - 2 ? 2 : 1); px_ = x - a[0] - dx * u; py_ = (y - a[1]) * F.f - dy * u; d = Math.sqrt(px_ * px_ + py_ * py_); if (d < best) { best = d; r = { s: S + u * L, v: (px_ * dy - py_ * dx) / L, d: d, w: a[2] + (b[2] - a[2]) * Math.min(1, u) }; } S += L; } r.S = S; return r; }
function lip(x) { return 33.6 + 4.6 * wnoise(x * 0.34, 11); }
var ROPES = [[86.6, 81.6, 1.5, 2.6, 33, 47.5], [91.4, 88.8, 2.5, 3.2, 34.5, 50], [96, 94, 1.9, 2.4, 35, 50], [100.4, 103, 2, 2.8, 35.5, 49.5]]; /* x at the ledge, x at the foot, half widths, top, foot */
/* basalt steps under the island: left edge, width, top; uneven, some broken off, in three groups */
var STEPS = [[103, 3, 47.4], [106, 4, 43.4], [110, 2, 45.6], [115, 3, 46.4], [118, 5, 42.8], [125, 3, 49]];
/* arch of old lava on the near shore: outer and inner outline */
function archIn(x, y) { var o, n, a, b; a = (x - 26) / 16.5; o = 26.4 + 9 * Math.pow(Math.abs(a), 3.2) + 0.7 * Math.sin(x * 0.4 + 2); if (Math.abs(a) > 1.06 + 0.05 * Math.sin(y * 0.8) + (y > 46 ? (y - 46) * 0.03 : 0)) return 0; if (y < o || y > shore(x) + 1.4) return 0; b = (x - 27) / 9.4; n = 32.8 + 7.5 * Math.pow(Math.abs(b), 2.6) + 0.7 * Math.sin(x * 0.9); if (Math.abs(b) < 1 + (y - 45) * 0.012 * (x < 27 ? -1 : 1) && y > n) return 0; return y - o < 2 ? 2 : y - n > -1.5 && Math.abs(b) < 1.12 || Math.abs(b) >= 1 && Math.abs(b) < 1.2 && y > 40 ? 3 : 1; }
function build() {
  G = { m: new Uint8Array(NP), sh: new Uint8Array(NP), z: new Float32Array(NP), sn: new Float32Array(NP), ha: new Float32Array(NP), sl: new Float32Array(NP), fl: new Float32Array(NP), ic: new Float32Array(NP), ph: new Uint8Array(NP), gl: new Float32Array(NP), lv: new Uint8Array(NP), ck: new Float32Array(NP), rf: new Float32Array(NP), vl: new Float32Array(NP),
    L: [new Float32Array(NP), new Float32Array(NP), new Float32Array(NP)], ft: new Float32Array(48 * 128), st: new Float32Array(256 * 64), nb: new Float32Array(256 * 64), la: [], pe: new Float32Array(256 * 64), ph_: new Float32Array(256 * 64), pc: new Float32Array(256 * 64), tr: [], bo: [] };
  var x, y, i, n, m, v, z, a, b, d, j, u, q, r;
  for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { i = y * 256 + x; G.st[i] = tn(x, y, 64, 8, 3) * 0.55 + tn(x, y, 32, 4, 11) * 0.3 + tn(x, y, 16, 2, 19) * 0.15; G.nb[i] = tn(x, y, 16, 16, 7) * 0.55 + tn(x, y, 8, 8, 23) * 0.3 + tn(x, y, 4, 4, 31) * 0.15; }
  for (y = 0; y < 128; y++) for (x = 0; x < 48; x++) { b = smooth01(y / 128, 0.75, 1); a = hsh((x >> 1) * 3.3) * 40; G.ft[y * 48 + x] = wnoise((x >> 1) * 1.7, y * 0.12 + a) * (1 - b) + wnoise((x >> 1) * 1.7, (y - 128) * 0.12 + a) * b; }
  /* crust plates: rounded cells, wrapping along the flow; pe distance to the seam, ph_ one number per plate */
  function cells(cw, ch, seed, out, id) { var nx = Math.round(256 / cw), X, Y, f1, f2, h, ax, ay, dx, dy, q, cx, cy; for (Y = 0; Y < 64; Y++) for (X = 0; X < 256; X++) { f1 = f2 = 99; h = 0; cx = Math.floor(X / cw); cy = Math.floor(Y / ch); for (ay = cy - 1; ay <= cy + 1; ay++) for (ax = cx - 1; ax <= cx + 1; ax++) { q = ((ax % nx) + nx) % nx + ay * 61 + seed; dx = (ax + 0.15 + 0.7 * hsh(q)) * cw - X; dy = (ay + 0.15 + 0.7 * hsh(q + 0.37)) * ch - Y; d = Math.sqrt(dx * dx + dy * dy); if (d < f1) { f2 = f1; f1 = d; h = hsh(q * 1.7 + 5); } else if (d < f2) f2 = d; } out[Y * 256 + X] = f2 - f1; if (id) id[Y * 256 + X] = h; } }
  cells(14.2222, 11, 3, G.pe, G.ph_); cells(7.1111, 6, 90, G.pc);
  /* which pixel belongs to which stretch of lava */
  FLOWS.forEach(function (F, n) { for (y = 13; y < 64; y++) for (x = 10; x < 112; x++) { i = y * W + x; if (G.lv[i] && n !== 4) continue; q = flowAt(F, x + 0.5, y + 0.5); a = q.w * (0.86 + 0.28 * wnoise(q.s * 0.35 + n * 9, q.v > 0 ? 3 : 8)); if (n === 0 && y < 15 || q.d > a) continue; if (n === 4) { if (y < 46 + 4.2 * wnoise(x * 0.3, 5) - (x < 80 ? 1.2 : 0) + 2.6 * Math.max(0, 1 - Math.abs(x - 98) / 3)) continue; if (q.s > q.S - 1.5 + 5.5 * (wnoise(q.v * 0.24 + 4, 2) - 0.5) + 1.2 * Math.cos(q.v * 0.9)) continue; } if (n === 3 && x > 74 + 1.5 * Math.sin(y * 2.1)) continue; /* it comes out of a tube in the rock */ if (n === 3 && (archIn(x, y) || y > shore(x) + 0.8)) continue; if (n === 2 && (y > lip(x) || x > 103)) continue;
    G.lv[i] = 1; G.la.push({ i: i, x: x, y: y, s: n === 4 ? q.s : q.s + n * 31, w: a, v: clamp(Math.round(32 + q.v), 0, 63), e: 1 - q.d / a, k: F.k, u: q.s / q.S }); } });
  /* the fall: round heavy ropes that part over the uneven ledge and spread at the foot, dark rock between them */
  ROPES.forEach(function (R, n) { for (y = 33; y < 50; y++) for (x = 80; x < 108; x++) { i = y * W + x; u = (y - R[4]) / (R[5] - R[4]); if (u < 0 || u > 1.05) continue; a = R[0] + (R[1] - R[0]) * Math.pow(u, 1.5) + Math.sin(u * 5.5 + n * 2.3) * (n === 1 || n === 2 ? 0.5 : 1); b = (R[2] + (R[3] - R[2]) * u * u) * (1 + 0.28 * Math.sin(u * 8 + n * 1.9)) + (u > 0.8 ? (u - 0.8) * 6 : 0); d = x + 0.5 - a; if (Math.abs(d) > b || y < lip(x) - 0.5) continue; q = G.lv[i] ? G.la.filter(function (q) { return q.i === i; })[0] : null; if (q) { if (q.k !== 2 && y < 48 && y > lip(x)) { q.k = 2; q.e = 1 - Math.abs(d) / b; q.u = d / b; q.n = n; } else if (q.k === 2 && 1 - Math.abs(d) / b > q.e) { q.e = 1 - Math.abs(d) / b; q.u = d / b; q.n = n; } continue; }
    G.lv[i] = 1; G.la.push({ i: i, x: x, y: y, s: y, v: 32, w: b, e: 1 - Math.abs(d) / b, k: 2, u: d / b, n: n }); } });
  G.la.forEach(function (q) { if (q.n === undefined) q.n = 0; if (q.w === undefined) q.w = 1; q.p = q.k === 0 ? q.s : q.k === 5 ? q.s - 26 : q.k === 2 ? q.y - 6 : q.k === 4 ? q.s - 67 : q.s >= 60 ? q.s - 42 : q.s + 44; q.z = q.k === 2 ? 32 + q.n * 9 + Math.round(q.u * 3) : q.v; q.b = q.k === 1 && q.y < 40 ? 0 : q.k === 1 ? 1 : 0; q.r3 = G.nb[(q.y * 3 & 63) * 256 + (q.x * 3 & 255)] - 0.5; q.r2 = G.nb[(q.y * 2 & 63) * 256 + (q.x * 2 & 255)]; q.r1 = q.x * 0.95 + q.y * 0.6 + G.nb[(q.y * 2 & 63) * 256 + (q.x >> 1)] * 2; q.hs = hsh((q.x >> 1) * 5.3 + (q.y + (q.x >> 1) % 2 >> 1) * 11.9); });
  var LP = G.la, D = G.D = new Float32Array(NP), DF = new Float32Array(NP), LK = LP.filter(function (q) { return q.k === 1 && q.y > 50; });
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; a = 1e9; for (n = 0; n < LP.length; n++) { u = LP[n]; b = (u.y - y) * 1.5; d = u.x - x; z = d * d + b * b; if (u.k === 0) z = z * 4 + 5; else if (u.k === 4) z = z * 1.7 + 1; else if (u.k === 5) z = z * 5 + 6 + u.u * 60; if (z < a) a = z; } D[i] = Math.sqrt(a) / (0.42 + Math.max(0, y - 22) / 42); a = 1e9; if (y > 49) for (n = 0; n < LK.length; n++) { d = LK[n].x - x; b = LK[n].y - y; z = d * d + b * b * 3; if (z < a) a = z; } DF[i] = Math.sqrt(a); }
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) {
    i = y * W + x; m = 0; v = 0.5; z = 1; var sn = 9, L0 = 0.8, L1 = 0.1, L2 = 0.12, ed = edge(x), ft = foot(x), cw = coneW(y), so = shore(x);
    d = x + 0.5 - VX; G.fl[i] = G.ic[i] = G.sl[i] = 9;
    /* far ridges */
    a = x < 84 ? 25 + 2 * Math.sin(x * 0.06 + 0.4) + 1.1 * Math.sin(x * 0.17) : 26 - 2 * Math.exp(-Math.pow((x - 126) / 10, 2)); if (y >= a) { m = 1; v = y - a < 1 ? 0.8 : 0.55 - (y - a) * 0.05; z = 0.95; sn = 0.3 + (y - a) * 0.12 + 0.2 * wnoise(x * 0.3, y); L1 = y - a < 1 ? 0.75 : 0.18; L2 = y - a < 1 ? 0.7 : 0.25; }
    /* the cone: ribs from the crater down, one lit side and one shaded, a notched rim */
    b = VY - 0.6 + (d > -3.4 && d < 3.8 ? 1.4 : 0) + (d > 3.8 ? 1.3 : 0) + (d < -5 ? 0.8 : 0); if (y >= b && y < 36 && Math.abs(d) < cw + 0.8 * wnoise(y * 0.6, d > 0 ? 1 : 6)) { m = 2; a = d / cw; u = wnoise(a * 7 + 20, y * 0.05 + 2) - 0.5; v = 0.62 - a * 0.42 + u * 0.75 - (y < VY + 1.6 && Math.abs(d) < 5 ? -0.15 : 0); z = 0.8 - (y - 14) * 0.014; sn = 0.1 + (y - 14) * 0.03 + 0.35 * wnoise(a * 9 + 3, y * 0.18); L1 = clamp(0.55 - a * 1.5 + u * 1.2, 0.05, 1); L2 = clamp(0.1 + a * 1.5 + u * 1.2, 0.05, 1); if (a > 0.02) L1 *= 0.3; L0 = clamp(0.92 - smooth01(a, -0.15, 0.2) * 0.42 + u * 0.3, 0.3, 1); }
    /* the plain of old lava, sloping down to the shore on the left */
    if (y >= 32.4 + 1.2 * wnoise(x * 0.2, 5) + 2.2 * smooth01(x, 60, 20) && y < (x < 58 ? so : ed)) { m = 3; a = wnoise(x * 0.09, y * 0.42 + 3); v = 0.5 + (a - 0.5) * 0.75; z = 0.62 - (y - 32) * 0.016; sn = 0.28 + 0.6 * wnoise(x * 0.2, y * 0.5 + 9); L1 = 0.18 + 0.7 * smooth01(a, 0.5, 0.75); L2 = 0.2 + 0.5 * smooth01(a, 0.45, 0.75); if (x > 57 && ed - y < 1.2) { v = 0.95; sn = 0.15; L1 = 0.75; L2 = 0.7; } if (x < 48) { v = v * 0.7 + 0.32; L0 = 0.95; } if (so - y < 2.4 && x < 60) { m = 6; v = 0.55; } }
    /* the scarp: dark rough rock in broken facets */
    if (x > 57 && y >= ed && y < ft) { n = wnoise(x * 0.36 + y * 0.2, y * 0.55 - x * 0.1 + 6); u = wnoise(x * 0.36 + y * 0.2 - 0.5, y * 0.55 - x * 0.1 + 5.4); a = clamp((u - n) * 1.6, -0.3, 0.45) * (x > 101 ? 0.25 : x > 82 ? 0 : 1); m = 5; v = 0.27 + a * 0.75 + (y - ed < 1.2 ? 0.25 : 0); z = 0.42; sn = y - ed < 1.6 ? 0.3 : a > 0.16 ? 0.62 : 1.5; L0 = 0.5 + a; L1 = a > 0.08 ? 0.4 : 0.08; L2 = a > 0.1 ? 0.35 : 0.08; }
    if (y >= ed + 1 && y < ft + 1) STEPS.forEach(function (c, n) { if (x < c[0] || x >= c[0] + c[1] || y < c[2] + (c[1] > 3 && x > c[0] + c[1] - 2 ? 1 : 0)) return; j = x - c[0]; b = y - c[2]; m = 5; v = b < 1.2 ? 0.95 : j === c[1] - 1 ? 0.22 : n & 1 ? 0.7 : 0.58; z = 0.38; sn = b < 1.4 ? 0.2 : 1.6; L0 = b < 1.2 ? 1 : 0.72; L1 = b < 1.2 ? 0.7 : j === 0 ? 0.45 : 0.12; L2 = b < 1.2 ? 0.7 : j === c[1] - 1 ? 0.35 : 0.14; });
    /* the green island the lava went round, on top of its columns */
    a = 104 + 1.6 * Math.sin(y * 0.9); if (x > a && y > 34.6 + 0.8 * Math.sin(x * 0.4) + 4 * smooth01(x, 110, 103) && y < ed + 0.6 + 2.4 * wnoise(x * 0.55, 21)) { m = 4; u = wnoise(x * 0.16, y * 0.4 + 2); v = 0.35 + u * 0.55; z = 0.4; sn = 0.24 + 0.5 * wnoise(x * 0.18, y * 0.4); L0 = 0.55 + 0.4 * u; L1 = 0.2 + 0.5 * u; L2 = 0.2 + 0.6 * u; if (y >= ed) { v = 0.3; sn = 2; } }
    /* lower floor, right bank */
    if (y >= ft && x > 57) { a = wnoise(x * 0.1 + 7, y * 0.3); m = 3; v = 0.5 + (a - 0.5) * 0.62; if (y - ft < 1.2) v -= 0.2; L0 = 0.62 + 0.3 * smooth01(a, 0.35, 0.65); z = 0.3 - (y - 50) * 0.014; sn = 0.3 + 0.5 * wnoise(x * 0.14, y * 0.33 + 2); L1 = 0.2 + 0.55 * smooth01(a, 0.42, 0.62); L2 = 0.2 + 0.5 * smooth01(a, 0.4, 0.62); if (x > 98 && y > 58.8 + 1.6 * Math.sin(x * 0.35) - (x - 100) * 0.09) { m = 4; v = 0.36 + 0.5 * wnoise(x * 0.35, y * 0.5); L0 = 0.8; } }
    /* the lake */
    if (y >= so && x < 74 && (x < 58 || y > ft + 1.5 && !G.lv[i] && x < 62)) { m = 7; v = 0.5; z = 0.42 - (y - 50) * 0.02; sn = 9; u = DF[i]; G.ic[i] = clamp(1.2 - u / 40 + 0.9 * (wnoise(x * 0.09 + y * 0.12, y * 0.42) - 0.5) + 0.12 * Math.sin(y * 1.9) + 0.4 * smooth01(Math.abs(x - 24), 10, 3), 0.1, 3); G.ph[i] = Math.floor((x * 0.5 + y * 5) + wnoise(x * 0.2, y) * 6) & 31; L0 = 0.62 + (y - so < 1.2 ? 0.3 : 0); L1 = clamp(1 - Math.abs(x - 46) / 12, 0.25, 1); L2 = 0.35; G.rf[i] = clamp(Math.exp(-u / 9) * 1.15 + 0.8 * Math.exp(-Math.abs(x - 26) / 4.5) * Math.exp(-(y - so) / 7), 0, 1); }
    /* the arch */
    a = archIn(x, y); if (a) { m = 5; u = wnoise(x * 0.3, y * 0.22 + 5); v = a === 2 ? 0.98 : a === 3 ? 0.18 : 0.46 + (u - 0.5) * 0.8 - (x > 32 ? 0.1 : 0); z = 0.2; sn = a === 2 ? 0.2 + 0.15 * u : 1.4; L0 = a === 2 ? 1 : a === 3 ? 0.35 : 0.75 - (x > 32 ? 0.2 : 0); L1 = a === 2 ? 0.9 : x > 34 ? 0.55 : 0.12; L2 = a === 2 ? 0.8 : x > 34 ? 0.5 : 0.1; G.rf[i] = a === 3 ? 1 : 0; }
    /* boulders along the banks */
    [[109, 56.6, 4.6, 3.4], [121, 58.8, 5.4, 4.4], [61, 50.4, 3, 2.2], [48, 48.8, 2.6, 1.7], [6, 49.8, 3.8, 2.4], [103, 52.4, 2.6, 1.7]].forEach(function (q) { var a = (x - q[0]) / q[2], b = (y - q[1]) / q[3]; b += 0.22 * Math.abs(a) * (hsh(q[0]) - 0.2); if (Math.abs(a) * 0.45 + Math.max(Math.abs(a) * 0.55, Math.abs(b)) < 0.98 && b < 0.6) { m = 5; v = b < -0.35 ? 0.94 : 0.62 - b * 0.35 - a * 0.26; sn = b < -0.15 ? 0.25 : 1.2; z = 0.22; L0 = b < -0.35 ? 1 : 0.7; L1 = a < -0.15 || b < -0.5 ? 0.8 : 0.08; L2 = a > 0.2 || b < -0.5 ? 0.75 : 0.1; G.fl[i] = G.ic[i] = 9; G.rf[i] = 0; } });
    /* puddles in the hollows of the old lava */
    if (m === 3 || m === 6) [[52, 46, 5, 0.9, 0.5], [68, 46.5, 5, 1, 0.6], [112, 61, 6, 1.4, 0.5], [118, 53, 6, 1.1, 0.35], [8, 45.5, 5, 0.9, 0.6]].forEach(function (q) { var a = (x - q[0]) / q[2], b = (y - q[1]) / q[3]; a = a * a + b * b + (wnoise(x * 0.4, y) - 0.5) * 0.3; if (a < 1.5) { G.fl[i] = Math.min(G.fl[i], q[4] + a * 0.4); G.ph[i] = (x + y * 5) & 31; } });
    /* baked rim: no snow, no puddle, no grass */
    a = D[i] + (wnoise(x * 0.35, y * 0.5) - 0.5) * 3.4; if (y > 31 && a < 5.5 && m && m !== 5 && m !== 7) { G.sl[i] = 8; sn = 9; G.fl[i] = 9; if (a < 3) { m = 8; v = 0.55 - a * 0.1 + (wnoise(x * 0.4, y * 0.6) - 0.5) * 0.5; L1 = L2 = 0.15; } } else if (y > 31 && a < 8.5) sn += 0.35; if (m === 2 && D[i] < 7) sn = 9; if (m === 5 && D[i] < 7) sn = 9;
    v += (bayer(x, y) - 0.5) * (m === 1 || m === 5 || m === 3 ? 0.02 : 0.08);
    G.m[i] = m; G.sh[i] = clamp(Math.floor(v * 5), 0, 4); G.z[i] = m ? z : 1; G.sn[i] = sn; G.L[0][i] = L0; G.L[1][i] = clamp(L1, 0, 1.1); G.L[2][i] = clamp(L2, 0, 1.1);
    if (G.sl[i] > 8.5 && m && m !== 7) G.sl[i] = sn < 2 ? sn : 9;
    a = hsh((x >> 1) * 7.1 + (y >> 1) * 13.3); G.ha[i] = m > 1 && m !== 7 && sn < 2 ? (m === 5 ? 0.3 + sn * 0.6 : 0.12 + 0.8 * wfbm(x * 0.17, y * 0.5) + 0.42 * a) + (m === 2 ? 0.2 : 0) : 9;
    d = D[i]; G.gl[i] = y < 13 || m === 7 ? 0 : clamp(0.85 * Math.exp(-d / 3.6) + 0.42 * Math.exp(-d / 12), 0, 1) * (m === 1 ? 0.25 : 1); if (G.rf[i] && m === 5) G.gl[i] = Math.max(G.gl[i], 0.75 * smooth01(y, 30, 44));
    /* cracks in the young crust, seen only when it gets dark */
    if ((m === 3 || m === 8) && y > 33) { a = G.pc[((y * 2) & 63) * 256 + x]; G.ck[i] = a < 0.9 && D[i] < 9 && x > 40 ? 1 : 0; }
    G.vl[i] = clamp(1.05 * Math.exp(-D[i] / 13) + (m === 7 ? 0.5 : 0.25) * smooth01(y, 30, 50), 0, 1) * smooth01(y, 20, 34);
  }
  /* the fall throws more light on its own wall and the ground before it */
  for (y = 34; y < 62; y++) for (x = 64; x < 124; x++) { i = y * W + x; if (G.m[i] === 7) continue; d = Math.sqrt((x - 94) * (x - 94) + (y - 46) * (y - 46) * 2.2); G.gl[i] = clamp(G.gl[i] + 0.4 * Math.exp(-d / 13), 0, 1); }
  trees();
  /* the way of the channel that breaks out now and then, left of the fall */
  var way = [[84, 34], [79.5, 36.5], [77.5, 38.5], [79.5, 41], [76.5, 45], [79, 50]], s = 0; way.forEach(function (a, n) { if (!n) return; var b = way[n - 1], L = Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1]), t; for (t = 0; t < L * 2; t++) { u = t / L / 2; x = b[0] + (a[0] - b[0]) * u; y = b[1] + (a[1] - b[1]) * u; for (j = 0; j < 3 + (n > 1 ? 1 : 0); j++) { z = Math.floor(y) * W + Math.floor(x) - 1 + j; if (!G.lv[z] && !G.bo.some(function (q) { return q.i === z; })) G.bo.push({ i: z, s: s + u * L + (j === 1 ? 0 : 1.2), e: j === 0 || j === 2 + (n > 1 ? 1 : 0) ? 0 : 1 }); } } s += L; });
}
/* the wood on the island: five firs of different height and one old flowering tree in front of them; kept apart from the ground because they bend */
function trees() {
  var T = G.tr, x, y, i, u, w, a, seen = {}; function add(x, y, m, v, b, top) { x = Math.round(x); var k = x + y * 200; if (x < 0 || x >= W) return; if (seen[k] !== undefined) T[seen[k]] = null; seen[k] = T.length; T.push({ x: x, y: y, n: m * 5 + clamp(Math.floor(v * 5), 0, 4), b: b, s: (top ? 0.1 : 0.55) + 0.75 * wnoise(x * 0.45, y * 0.6 + 40), l: v, m: m }); }
  [[126, 22, 37, 4.6], [120.5, 25.5, 38, 4], [106.5, 30, 40, 2.8], [123, 30, 40, 3.6], [116.5, 29.5, 39, 3.2]].forEach(function (q, n) { for (y = Math.round(q[1]); y < q[2]; y++) { u = (y - q[1]) / (q[2] - q[1]); w = 0.5 + q[3] * u * (0.72 + 0.28 * (((y + n) % 3) / 2)); for (x = Math.ceil(q[0] - w); x <= q[0] + w; x++) { a = (x - q[0]) / (w + 0.5); add(x, y, 12, 0.5 - a * 0.36 - ((y + n) % 3 === 2 ? 0.02 + 0.2 * hsh(x * 7.7 + y * 1.3) : 0) + 0.12 * hsh(x + y * 3), Math.pow(1 - u, 1.5) * 1.5, (y + n) % 3 === 0 || y - q[1] < 2); } } });
  /* trunk, forked */
  for (y = 41; y > 29; y--) { u = (41 - y) / 11; x = 111 + Math.sin(u * 3) * 1.4; add(x, y, 14, 0.75, u * 0.9); add(x + 1, y, 14, 0.35, u * 0.9); if (y > 39) add(x + 2, y, 14, 0.25, 0); if (y < 36) add(x - (36 - y) * 0.8, y, 14, 0.6, u); if (y < 35) add(x + 1 + (35 - y), y, 14, 0.4, u); }
  /* crown: one leafy mass with a torn edge, blossom thickest on the side of the light */
  for (y = 20; y < 36; y++) for (x = 101; x < 124; x++) { u = (x - 111.5) / 9.8; w = (y - 27.2) / 6; a = Math.sqrt(u * u + w * w * (w > 0 ? 1.7 : 1)); a += (wnoise(x * 0.42, y * 0.5 + 8) - 0.5) * (a < 0.72 ? 0.3 : 0.85) + (hsh(x * 5.1 + y * 9.7) - 0.5) * 0.12; if (a > 0.99) continue; i = wnoise(x * 0.55 + 4, y * 0.7) - 0.5; u = 0.56 - w * 0.34 - u * 0.2 + i * 0.7; add(x, y, i > -0.16 - (w < 0 ? 0.1 : 0) ? 13 : 12, i > -0.16 - (w < 0 ? 0.1 : 0) ? u : u - 0.1, 0.8 + (36 - y) * 0.1, w < -0.3); }
  G.tr = T.filter(Boolean); G.tr.sort(function (a, b) { return a.y - b.y; });
}
var P = {}, SK = null, CUR = null, HWT = null, BR = 1;
function ease_(w, n, dt, T) { var z; if (w[n] >= 1) return; var t = Math.min(1, w[n] + dt / T), i = (1 - t) / (1 - w[n]); for (z in w) w[z] *= i; w[n] = t; }
function gust(k, x) { var p = m1(k.s.gt - x / 260, 1); return smooth01(p, 0, 0.2) * (1 - smooth01(p, 0.42, 0.8)); }
var UP = { sn: 13, ha: 12, sl: 12, fl: 13, ic: 14, cr: 9, dl: 9, lu: 8, v: 9, dr: 12 };
function state(k, s, o) {
  var sc = o.page && NUM[o.page] ? o.page : o.wx === 'cloudy' ? 'cloudy' : o.wx === 'rain' ? 'rain' : o.wx === 'snow' ? 'snow' : o.wx === 'storm' ? 'storm' : o.wind > 22 ? 'windy' : 'clear', n = { day: 0, dusk: 1, night: 2 }[o.tod] || 0, i, j, w, q, dt = k.dt, a, b, t;
  if (!s.wt) { s.first = true; s.wt = {}; WX.forEach(function (w) { s.wt[w] = 0; }); s.wt[sc] = 1; s.hw = [0, 0, 0]; s.hw[n] = 1; s.g = {}; s.sc = sc; s.hr = n; s.ka = 99; s.kh = 99; s.gt = 0.3; s.lf = 0; s.ft = 0; s.wp = 0; s.dd = 0; s.sd = 0; s.pp = 0; s.et = 0; }
  if (s.sc !== sc) { if ((sc === 'clear' || sc === 'partly') && { rain: 1, downpour: 1 }[s.sc] && s.ka > 6) s.bow = 0; else if (sc !== 'clear' && sc !== 'partly') s.bow = undefined; s.sc = sc; s.ka = 0; } if (s.hr !== n) { s.hr = n; s.kh = 0; }
  s.ka += dt; s.kh += dt; ease_(s.wt, sc, dt, 10); ease_(s.hw, n, dt, 12); HWT = s.hw;
  KEYS.forEach(function (q) { var v = 0; for (w in s.wt) v += (NUM[w][q] || 0) * s.wt[w]; P[q] = v; });
  for (q in UP) { var v = s.g[q]; t = NUM[sc][q] || 0; if (v === undefined) v = t; else if (s.ka > (q === 'cr' || q === 'dl' || q === 'v' || q === 'lu' ? 2 : 4) || v > t && s.ka > 2) v = v < t ? Math.min(t, v + dt / UP[q]) : Math.max(t, v - dt / UP[q]); s.g[q] = P[q] = v; }
  s.gt += dt / (6.5 - 2 * P.bl); s.lf += dt * P.vp; s.ft += dt * (2 + 3.6 * P.vp); s.sf = (s.sf || 0) + dt * 11; s.wp += dt * (3 + 9 * P.bl + 3 * P.rn); s.dd += dt * (1 + 9 * P.bl + 1.6 * P.ms); s.sd += dt * 6.5; s.et += dt; s.pp += dt * (0.05 + 0.05 * P.bl + 0.03 * P.as);
  CUR = []; for (j = 0; j < 8; j++) CUR.push([0, 0, 0]); SK = [null, null, null];
  for (i = 0; i < 3; i++) { if (s.hw[i] < 0.001) continue; q = SK[i] = []; for (j = 0; j < 8; j++) { a = q[j] = [0, 0, 0]; for (w in s.wt) if (s.wt[w] > 0.001) { b = LT[w][i][j]; t = s.wt[w]; a[0] += b[0] * t; a[1] += b[1] * t; a[2] += b[2] * t; } for (t = 0; t < 3; t++) CUR[j][t] += a[t] * s.hw[i]; } }
  P.dk = 1 - s.hw[0]; P.ed = s.hw[0] * s.wt.lightning; BR = 0.94 + 0.06 * Math.sin(k.t * 0.9); return sc;
}
/* a colour standing in light L (one value per hour, or a number) */
function lit(c, L, bo) { var r = [0, 0, 0], i, j, m = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15, w, l, u, q; for (i = 0; i < 3; i++) { w = HWT[i]; if (w < 0.001) continue; l = typeof L === 'number' ? L : L[i]; q = i ? 0.72 : 0.95; for (j = 0; j < 3; j++) { u = c[j] * q + m * (1 - q); r[j] += w * u * (SK[i][3][j] * (1 - l) * (i ? bo || 1 : 1) + SK[i][4][j] * l) / 255; } } for (j = 0; j < 3; j++) r[j] = Math.min(255, r[j]); return r; }
function bow_(cx, cy, R, w, a, y1) { var x, y, d, i, cl = [[255, 96, 96], [255, 176, 80], [255, 238, 112], [112, 224, 128], [96, 184, 255], [160, 128, 240]]; if (a < 0.01) return; for (y = Math.max(0, Math.floor(cy - R - 1)); y < y1; y++) for (x = Math.max(0, Math.floor(cx - R - 1)); x < Math.min(W, cx + R + 1); x++) { d = R - Math.sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)); if (d < 0 || d >= w || G.m[y * W + x] > 1) continue; bl3((y * W + x) * 3, cl[Math.floor(d / w * 6)], a); } }

function mx3(j, p, q, u, a) { fb[j] += (p[0] + (q[0] - p[0]) * u - fb[j]) * a; fb[j + 1] += (p[1] + (q[1] - p[1]) * u - fb[j + 1]) * a; fb[j + 2] += (p[2] + (q[2] - p[2]) * u - fb[j + 2]) * a; }
/* one standing column of steam, vapour or ash: q = [foot x, foot y, height, width at the foot, width at the top, bend, noise offset]; cs four flat tones,
   the side towards the light (sd -1 left, 1 right) in one connected band. It boils upward, its edge is torn, its top thins out. */
function column(q, cs, al, sd, rise, hot, ha, f) {
  if (al < 0.03) return; var x, y, h = q[2], y0 = Math.floor(q[1]), y1 = Math.max(0, Math.ceil(q[1] - h)), u, cx, w, e, n, d, a, l, c, i, ro, ox = q[6] * 41, r = Math.floor(rise * 3), g, x0, x1, nb = G.nb, k, hx, fa, fi, ff = q[4] > 13 ? 2 : 4, fy = q[4] > 13 ? 2 : 3; r = Math.floor(rise * fy);
  for (y = Math.min(H - 1, y0); y >= y1; y--) {
    u = (q[1] - y) / h; cx = q[0] + q[5] * Math.pow(u, 1.35) + Math.sin(u * 5 + q[6] - rise * 0.09) * u * q[4] * 0.22; w = q[3] + (q[4] - q[3]) * Math.pow(u, 0.75); ro = ((y * fy + r) & 63) << 8; g = Math.floor(cx) * (ff - 1); x0 = Math.max(0, Math.floor(cx - w * 1.8)); x1 = Math.min(W - 1, cx + w * 1.8); fa = al * (q[4] > 13 ? 1 : (u > 0.5 ? 1 - (u - 0.5) * 1.7 : 1) * (u < 0.14 && q[1] > 48 ? 0.15 + u * 6 : 1)); hx = clamp(1 - u * 2.6, 0, 1) * ha;
    for (x = x0; x <= x1; x++) {
      e = (x + 0.5 - cx) / w; n = nb[ro + ((x * ff - g + ox) & 255)] - 0.5; d = 1 - Math.abs(e) + n * 1.5 - u * 0.25; if (d <= 0) continue;
      a = d > 0.3 ? fa : fa * 0.55; l = 0.5 + e * sd * 0.5 + n * 0.75; k = l > 0.78 ? 3 : l > 0.5 ? 2 : l > 0.24 ? 1 : 0; c = cs[k]; i = (y * W + x) * 3; a = Math.round(a * 16) / 16; if (a <= 0) continue;
      fi = 0; if (f && f.a > 0.01) { fi = ((x - f.x) * (x - f.x) + (y - f.y) * (y - f.y) * 1.6) / 420; fi = fi < 1 ? f.a * (1 - fi) * (0.45 + 0.17 * k) : 0; }
      e = 1 - fi; fb[i] += ((c[0] + (hot[0] - c[0]) * hx) * e + 246 * fi - fb[i]) * a; fb[i + 1] += ((c[1] + (hot[1] - c[1]) * hx) * e + 232 * fi - fb[i + 1]) * a; fb[i + 2] += ((c[2] + (hot[2] - c[2]) * hx) * e + 255 * fi - fb[i + 2]) * a;
    }
  }
}
/* ---- sky ---- */
function heaven(k, s) {
  var x, y, i, f, c, a, v, w = s.hw, N = 9, top = 32, j;
  for (y = 0, i = 0; y < top; y++) { f = Math.floor(y / 28 * N) / (N - 1) * 2; f = Math.min(2, f); j = f < 1 ? 0 : 1; f -= j; c = [0, 1, 2].map(function (n) { return CUR[j][n] + (CUR[j + 1][n] - CUR[j][n]) * f; }); for (x = 0; x < W; x++, i += 3) { fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; } }
  var open = clamp(1 - P.oc * 1.2 - P.ms * 0.8 - P.fg, 0, 1), sa = open * smooth01(w[2], 0.5, 1);
  if (sa > 0.02) for (i = 0; i < 44; i++) { x = Math.floor(hsh(i * 3.7 + 2) * 128); y = Math.floor(hsh(i * 9.1 + 4) * 20); px(x, y, i % 5 ? '#d0d8ff' : '#ffe8d0', sa * (0.4 + 0.5 * hsh(i * 1.9)) * (x < 62 && y < 18 ? 0.6 : 1)); }
  /* sunset behind the left ridge, moonrise right of the cone */
  var sy = -14 * w[0] + 21 * w[1] + 36 * w[2], my = 14 + 22 * (1 - smooth01(w[2], 0, 0.9));
  if (w[1] > 0.02) { puff(46, 22, 40, SK[1][4], 0.7 * w[1] * (0.3 + 0.7 * P.su)); if (P.su > 0.05) { a = Math.min(1, w[1] * 12); puff(46, sy, 12, '#fff0b8', 0.75 * P.su * a); disc(46, Math.round(sy), 4, '#fff4c8', smooth01(P.su, 0.3, 0.8) * a); } }
  if (w[2] > 0.02 && P.su > 0.05) { puff(113, my, 14, SK[2][4], 0.45 * P.su * w[2]); a = smooth01(P.su, 0.2, 0.8) * smooth01(w[2], 0.1, 0.5); disc(113, Math.round(my), 3, '#f6f4e6', a); px(114, Math.round(my) - 1, '#d4d6dc', a); px(112, Math.round(my) + 1, '#dcdee4', a); }
  clouds(s);
}
function clouds(s) {
  var x, y, i, v, a, f, cov, d = Math.floor(s.dd), c0 = CUR[6], c1 = CUR[7], q, pw = s.wt.partly, ww = s.wt.windy;
  if (P.oc > 0.02) { q = Math.round(6 * s.wt.rain + 21 * s.wt.sleet + 33 * s.wt.snow + 44 * s.wt.downpour); for (y = 0, i = 0; y < 22; y++) for (x = 0; x < W; x++, i += 3) { v = G.st[((y + 8 + q) & 63) * 256 + ((x - (d >> 1)) & 255)]; a = clamp((v - 0.8 + P.oc * 0.56) * 4, 0, 1) * (1 - y / 30); if (a > 0) { f = clamp((G.st[((y + 10 + q) & 63) * 256 + ((x - (d >> 1) + 30) & 255)] - 0.34) * 3 + y * 0.02, 0, 1); f = Math.floor(f * 4) / 4; cov = a * 0.85; fb[i] += (c0[0] + (c1[0] - c0[0]) * f - fb[i]) * cov; fb[i + 1] += (c0[1] + (c1[1] - c0[1]) * f - fb[i + 1]) * cov; fb[i + 2] += (c0[2] + (c1[2] - c0[2]) * f - fb[i + 2]) * cov; } } }
  /* partly: one broad flat-bottomed bank and a small one */
  if (pw > 0.01) [[8, 11, 23, 9, 96], [98, 7, 15, 5, 130]].forEach(function (q) { var cx = m1(q[0] + 34 + s.dd * 0.9, 200) - 34, u, e, cm = mix(c0, c1, 0.65); for (y = 0; y < q[1] + 2; y++) for (x = Math.max(0, Math.floor(cx - q[2])); x < Math.min(W, cx + q[2]); x++) { u = (x - cx) / q[2]; e = Math.pow(1 - Math.abs(u), 0.8) * (0.1 + 1.2 * G.nb[30 * 256 + (((x - Math.floor(cx)) * 2 + q[4]) & 255)] + 0.7 * G.nb[50 * 256 + (((x - Math.floor(cx)) * 5 + q[4]) & 255)]); v = y > q[1] ? (y - q[1]) / 2 : (q[1] - y) / q[3]; a = clamp((e - v - (1 - pw) * 1.4) * 5, 0, 1); if (a > 0) bl3((y * W + x) * 3, y > q[1] - 1 ? c0 : v > e - 0.4 ? c1 : cm, a * 0.95); } });
  /* windy: long torn banners, all blown one way */
  if (ww > 0.01) [[20, 6, 34, 2.4], [92, 15, 22, 1.7], [150, 3, 28, 1.8]].forEach(function (q, n) { var cx = m1(q[0] + 45 + s.dd * (0.8 + n * 0.12), 230) - 45, u, h; for (x = Math.max(0, Math.floor(cx - q[2])); x < Math.min(W, cx + q[2]); x++) { u = (x - cx) / q[2]; h = q[3] * (1 - Math.abs(u) * Math.abs(u)) * (0.4 + 1.2 * G.nb[(12 + n * 9) * 256 + (((x - Math.floor(cx)) * 3 + 200) & 255)]) * (u < 0 ? 1 + u * 0.5 : 1); for (y = Math.round(q[1] - h - u * 1.5); y <= q[1] + h * 0.5 - u * 1.5; y++) if (y >= 0) bl3((y * W + x) * 3, y > q[1] - u * 1.5 ? c0 : c1, 0.8 * ww); } });
  /* one heavy mass that hangs from the right and leaves a low ragged slit over the left ridge */
  if (P.ms > 0.02) for (x = 0; x < W; x++) { f = 11 + 4 * smooth01(x, 0, 30) + 9 * smooth01(x, 52, 80) + (G.nb[10 * 256 + ((x - (d >> 1)) & 255)] - 0.5) * 8 - (1 - P.ms) * 22; for (y = 0; y < Math.min(24, f); y++) { v = clamp((f - y) / 3, 0, 1); a = clamp(0.2 + (f - y) * 0.07 + (G.st[y * 256 + ((x - (d >> 1)) & 255)] - 0.5) * 1.3, 0, 1); a = Math.floor(a * 6) / 6; mx3((y * W + x) * 3, c1, c0, a, v * 0.95); } }
}

/* the plume: pale vapour as a rule, a broad ash column in lightning and storm */
var AT = [['#62548a', '#7e6c9e', '#a48eb4', '#dcc4d4'], ['#4c2c5c', '#6c3c6c', '#a05878', '#e88c80'], ['#2c2450', '#443468', '#645088', '#9478b0']].map(function (l) { return l.map(C); }), HOTC = [255, 128, 64];
function tones(lo, hi, w) { return [mix(lo, hi, 0.05), mix(lo, hi, 0.4), mix(lo, hi, 0.75), mix(hi, w, 0.25)]; }
function side() { return HWT[2] > 0.5 ? 1 : -1; }
function plume(k, s, f) {
  var as = P.as, b = P.bl, i, h, x, c, cs = [], hi = mix(CUR[7], '#fff4f0', 0.4 * (1 - P.dk));
  if (as < 0.97) column([VX + 0.5, VY + 1, 17 - 7 * b, 2.6, 6.5 + 2 * b, 5 + 40 * b, 1], tones(mix(CUR[6], hi, 0.45), hi, '#ffffff'), (0.45 + 0.5 * P.pl) * (1 - as), side(), s.pp * 90, HOTC, 0.5 + 0.35 * P.dk);
  if (as > 0.03) { for (i = 0; i < 4; i++) { c = [0, 0, 0]; for (h = 0; h < 3; h++) for (x = 0; x < 3; x++) c[x] += AT[h][i][x] * HWT[h]; cs.push(mix(c, mix(CUR[6], CUR[7], i / 3), 0.45 * s.wt.storm)); } column([VX + 0.5, VY + 1, 10 + 17 * as, 4.5, 10.5 + 11 * as, 18 + 12 * b, 2], cs, Math.min(1, as * 1.6), side(), s.pp * 60, HOTC, 0.9, f); }
  puff(VX, VY, 8, '#ff7a34', (0.2 + 0.42 * P.dk) * BR);
}
/* lightning lives inside the ash: a crooked fork from the crater up into the column, from a fixed list, every six seconds */
var FORK = [[[82, 14], [84, 11], [82, 8], [87, 5], [86, 1], 2, [92, 2], 1, [77, 6]], [[83, 14], [86, 11], [85, 8], [91, 6], [95, 2], 1, [79, 8], 3, [97, 6]], [[82, 14], [81, 10], [85, 7], [83, 4], [88, 0], 2, [91, 5], 3, [78, 2]]];
function flash(k, w) { var T = 6, n = Math.floor(k.t / T), u = k.t - n * T - 1.5, a = u < 0 ? 0 : u < 0.2 ? u / 0.2 : Math.exp(-(u - 0.2) * 1.7), i = m1(n, 3); return { a: a < 0.02 ? 0 : a * w, n: i, x: [86, 90, 84][i], y: [6, 6, 5][i] }; }
function streak(a, b, c, al, w) { var n = Math.max(Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1])), i, x, y; for (i = 0; i <= n; i++) { x = Math.round(a[0] + (b[0] - a[0]) * i / n); y = Math.round(a[1] + (b[1] - a[1]) * i / n); px(x, y, c, al); if (w) px(x + 1, y, '#e8d4ff', al * 0.5); } }
function bolt(f) { if (f.a < 0.05) return; var F = FORK[f.n], a = clamp((f.a - 0.35) * 2.2, 0, 1), i; if (a < 0.05) return; for (i = 0; i < 4; i++) streak(F[i], F[i + 1], '#ffffff', a, 1); streak(F[F[5]], F[6], '#f4e8ff', a * 0.85); streak(F[F[7]], F[8], '#f4e8ff', a * 0.85); }

/* ---- the land, all of it in one pass ---- */
var MN = MT.length, PA = [], PB = [], PG = new Float32Array(MN * 15), WL = new Uint8Array(32), NN = new Uint8Array(NP); for (var q1 = 0; q1 < 3; q1++) { PA.push(new Float32Array(MN * 15)); PB.push(new Float32Array(MN * 15)); }
(function () { for (var i = 0; i < 32; i++) { var v = 0.5 + 0.32 * Math.sin(i / 32 * TAU) + 0.2 * Math.sin(i / 32 * TAU * 2 + 1); WL[i] = v > 0.86 ? 3 : v > 0.6 ? 2 : v > 0.28 ? 1 : 0; } })();
function pals() {
  var m, j, c, a, l, n, h, t, q, v, z; for (m = 1; m < MN; m++) for (j = 0; j < 5; j++) {
    a = MT[m]; c = a.d[j].slice(); if (a.l) for (z = 0; z < 3; z++) c[z] += (a.l[j][z] - c[z]) * P.lu; if (a.y) for (z = 0; z < 3; z++) c[z] += (a.y[j][z] - c[z]) * P.dr;
    l = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15; n = (m * 5 + j) * 3; PG[n] = c[0] * 0.98; PG[n + 1] = c[1] * 0.44; PG[n + 2] = c[2] * 0.2; if (m === 8 && P.sn > 0) for (z = 0; z < 3; z++) c[z] *= 1 - 0.42 * P.sn; if (m === 7) { PG[n] *= 0.15; PG[n + 1] *= 0.2; PG[n + 2] = 0; }
    for (h = 0; h < 3; h++) if (SK[h]) { q = h ? 0.68 : 0.97; for (t = 0; t < 3; t++) { v = c[t] * q + l * (1 - q); PA[h][n + t] = v * SK[h][3][t] / 255; PB[h][n + t] = v * SK[h][4][t] / 255; } }
  }
}
function shade_(s, x, y) { var u = m1((x + y * 0.7 - s.sd) / 118, 1), v = smooth01(u, 0.02, 0.14) * (1 - smooth01(u, 0.5, 0.62)); return v; }
function land(k, s) {
  var h, hs = [], ph = Math.floor(s.wp), hw = s.hw, gA = (0.2 * hw[0] + 0.85 * hw[1] + 1.15 * hw[2]) * BR * (1.12 - P.cr * 0.3) * (1 + 0.2 * P.v), y, rA = (0.42 * hw[0] + 0.95 * hw[1] + 1.05 * hw[2]) * BR * (1 - 0.35 * P.dl) * (1 - 0.3 * P.bl), cA = Math.max(0, hw[1] * 0.3 + hw[2] * 0.6 + 0.25 * P.dr * hw[0] - 0.55 * P.lu - 0.3 * P.sl) * (0.8 + 0.2 * Math.sin(k.t * 0.8));
  pals(); for (h = 0; h < 3; h++) if (hw[h] > 0.001) hs.push(h);
  for (y = 13; y < H; y++) row_(s, y, hs, hs.length === 1, hs[0], ph, hw, gA, rA, cA, Math.floor(s.gt * 260));
}
/* one row at a time keeps it quick for the browser */
function row_(s, y, hs, one, h0, ph, hw, gA, rA, cA, off) {
  var i = y * W, n, m, x, h, j, v, r, g, b, L, q, cs, GL = G.L[h0], A0 = PA[h0], B0 = PB[h0], sn = P.sn, ha = P.ha, sl = P.sl * 0.62, fl = P.fl, ic = P.ic, sh = P.sh, bl = P.bl, ld = 1 - P.ld, ed = P.ed;
  for (x = 0; x < W; x++, i++) {
    m = G.m[i]; if (!m || G.lv[i]) { NN[i] = 0; continue; }
    if (m === 7 || G.fl[i] < fl) { if (m === 7 && G.ic[i] < ic * 0.8) n = 57 + (G.ic[i] > ic * 0.8 - 0.07 ? 1 : 0); else { v = WL[(G.ph[i] - ph) & 31]; n = 35 + v; if (m !== 7) n = G.fl[i] > fl - 0.1 && sl > 0.1 ? 58 : 36 + (v >> 1); } }
    else if (G.sn[i] < sn) n = 45 + Math.min(4, 2 + (G.sh[i] + 1 >> 1));
    else if (G.sl[i] < sl) n = 50 + Math.min(4, 1 + G.sh[i]);
    else if (G.ha[i] < ha) n = 47 + (G.sh[i] >> 1);
    else { n = m * 5 + G.sh[i]; if (m === 4 && bl > 0.15) { v = G.nb[(y * 2 & 63) * 256 + ((x * 2 - off - y * 3) & 255)]; if (v > 0.66 - bl * 0.08) n = Math.min(24, n + 2); else if (v < 0.3 + bl * 0.06) n = Math.max(20, n - 1); } }
    NN[i] = n; j = n; n *= 3; r = g = b = 0; cs = sh > 0.01 ? 1 - sh * 0.85 * shade_(s, x, y) : 1;
    if (one) { L = GL[i] * cs * (h0 ? 1 : ld); q = 1 - L; r = A0[n] * q + B0[n] * L; g = A0[n + 1] * q + B0[n + 1] * L; b = A0[n + 2] * q + B0[n + 2] * L; } else for (h = 0; h < hs.length; h++) { v = hs[h]; L = G.L[v][i] * cs * (v ? 1 : ld); q = hw[v]; r += q * (PA[v][n] * (1 - L) + PB[v][n] * L); g += q * (PA[v][n + 1] * (1 - L) + PB[v][n + 1] * L); b += q * (PA[v][n + 2] * (1 - L) + PB[v][n + 2] * L); }
    v = G.gl[i]; if (v > 0.02) { v = Math.floor(v * 14 + 0.5) / 14 * gA * (cs < 1 ? 2 - cs : 1); r += PG[n] * v; g += PG[n + 1] * v; b += PG[n + 2] * v; }
    /* the fire mirrored in the lake: broken by the ripples */
    if (m === 7) { v = G.rf[i]; if (v > 0.04) { v *= rA * (j === 37 || j === 38 ? 1 : j === 36 ? 0.72 : j > 50 ? 0.35 : 0.4); v = Math.floor(v * 10 + 0.5) / 10; r += (255 - r) * v; g += ((v > 0.6 ? 140 : 96) - g) * v; b += (60 - b) * v; } }
    else if (cA > 0.02 && G.ck[i] && j < 45) { v = cA * (0.45 + 0.55 * G.nb[((y * 2 + (ph >> 2)) & 63) * 256 + (x * 2 & 255)]); r += (255 - r) * v; g += (104 - g) * v; b += (44 - b) * v; }
    if (ed > 0.01 && (m === 5 || m === 2) && G.m[i - W] !== m) { r += (255 - r) * ed * 0.5; g += (226 - g) * ed * 0.5; b += (216 - b) * ed * 0.5; }
    n = i * 3; fb[n] = r > 255 ? 255 : r; fb[n + 1] = g > 255 ? 255 : g; fb[n + 2] = b > 255 ? 255 : b;
  }
}
/* the wood bends as one, the tops most */
function wood(k, s, f) {
  var T = G.tr, i, q, x, n, L, h, v, r, g, b, w = P.bl, sn = Math.max(P.sn, P.sl * 0.42, P.ha * 0.6), sw = w * (0.8 + 1.1 * gust(k, 112)) + Math.sin(k.t * 0.9) * (0.12 + 0.2 * w), hw = s.hw, ld = 1 - P.ld, j, gA = (0.14 * hw[0] + 0.6 * hw[1] + 0.75 * hw[2]) * BR, cs = P.sh > 0.01 ? 1 - P.sh * 0.8 * shade_(s, 112, 30) : 1, sd = P.sn < 0.3 && P.ha > 0.3 ? 47 : P.sl > P.sn ? 53 : 48;
  for (i = 0; i < T.length; i++) { q = T[i]; x = q.x + Math.round(sw * q.b); if (x >= W || x < 0) continue; n = q.n; if (q.s < sn) n = sd + (q.l > 0.6 ? 1 : 0); else if (w > 0.2 && q.m !== 14 && G.nb[(q.y * 3 & 63) * 256 + ((x * 3 - Math.floor(s.gt * 200)) & 255)] > 0.6) n = Math.min(q.m * 5 + 4, n + 1); n *= 3; r = g = b = 0;
    for (h = 0; h < 3; h++) { v = hw[h]; if (v < 0.001) continue; L = clamp(h === 0 ? 0.45 + q.l * 0.6 : h === 1 ? 0.2 + q.l * 0.75 : 0.35 + q.l * 0.6, 0, 1) * cs * (h ? 1 : ld); r += v * (PA[h][n] * (1 - L) + PB[h][n] * L); g += v * (PA[h][n + 1] * (1 - L) + PB[h][n + 1] * L); b += v * (PA[h][n + 2] * (1 - L) + PB[h][n + 2] * L); }
    v = gA * clamp((112 - x) / 14 + 0.45, 0.1, 1); r += PG[n] * v; g += PG[n + 1] * v; b += PG[n + 2] * v; j = (q.y * W + x) * 3; fb[j] = Math.min(255, r); fb[j + 1] = Math.min(255, g); fb[j + 2] = Math.min(255, b); }
}
/* ---- the lava: one ramp of heat, crust .. white-gold ---- */
var RAMP = ['#5a4064', '#6c4a6c', '#80567a', '#8c2c44', '#c4383a', '#ec5a2a', '#ff8428', '#ffa634', '#ffc848', '#ffe67c', '#fff6c4'].map(C), HR = [];
function heat() { var i, c, a, u = P.dl; HR = RAMP.map(function (c, n) { if (n < 3) { a = lit(c, [0.6 - 0.35 * P.dr * 0, 0.25, 0.25]); return [a[0] * 0.75 + 46 * P.dk + 16, a[1] * 0.75 + 10, a[2] * 0.75 + 14]; } a = u * 0.5; return [c[0] * (1 - 0.1 * a), c[1] * (1 - 0.55 * a), c[2] * (1 - 0.4 * a)]; }); a = lit(MT[10].d[1], [0.6, 0.3, 0.3]); c = lit(MT[10].d[3], [0.8, 0.5, 0.45]); for (i = 0; i < 3; i++) HR[i] = mix(HR[i], i === 2 ? c : a, P.gs * (i ? 0.85 : 0.6)); HR[11] = [14 + 12 * P.dk, 8 + 6 * P.dk, 24 + 6 * P.dk]; HR[12] = lit(MT[9].d[3], [0.95, 0.75, 0.7]); HR[13] = lit(MT[9].d[1], [0.7, 0.5, 0.45]); HR[14] = lit(C('#8c94b8'), [0.9, 0.7, 0.8]); }
/* plates: place along the flow, place across, half length, half width, angle, spin, corners; all go at the speed of the melt, so they never meet */
var PLT = [[3, -0.3, 9.6, 5.4, 0.3, 0.012, 7], [13, 0.62, 3.6, 2.6, 1.1, -0.05, 5], [21, 0.02, 5.6, 3.2, -0.5, 0.03, 6], [25, -0.72, 6.6, 2.6, 0.15, -0.012, 5], [33, 0.5, 9, 6.2, -0.35, 0.014, 7], [39, -0.32, 3.2, 3.6, 0.8, 0.045, 5], [47, 0.62, 4.6, 2.8, 0.5, -0.03, 6], [53, -0.42, 8.2, 4.4, -0.2, 0.016, 6]], PN = [];
function plates(t) { PN = []; PLT.forEach(function (p, n) { var s = m1(p[0] + t, 64) - 8, i, a, k = smooth01(s, -8, 5) * P.pz, E = p.E, ro = p[4] + p[5] * t, w = 10.5 + 7.5 * clamp(s / 48, 0, 1); if (k < 0.12) return; if (!E) for (E = p.E = [], i = 0; i < p[6]; i++) { a = (i + 0.5 * hsh(n * 7 + i * 3.1)) / p[6] * TAU; E.push(Math.cos(a), Math.sin(a), 0.62 + 0.56 * hsh(n * 5 + i * 1.7)); } PN.push({ s: s, v: p[1] * w, a: 1 / (p[2] * k), b: 1 / (p[3] * k), c: Math.cos(ro), d: Math.sin(ro), E: E, r: Math.min(p[2], p[3]) * k, R: p[2] * k * 1.35 + 2, n: n, f: hsh(n * 3.3) }); }); }
function plate(s, v) { var i, j, p, x, y, X, Y, d, m, E, best = -99; for (i = 0; i < PN.length; i++) { p = PN[i]; x = s - p.s; y = v - p.v; if (x > p.R || x < -p.R || y > p.R || y < -p.R) continue; X = (x * p.c + y * p.d) * p.a; Y = (y * p.c - x * p.d) * p.b; E = p.E; m = -9; for (j = 0; j < E.length; j += 3) { d = X * E[j] + Y * E[j + 1] - E[j + 2]; if (d > m) m = d; } m *= p.r; if (m > 1.5) continue; if (m > 0) best = Math.max(best, m < 0.8 ? 5.4 : 8.4); else if (m > -0.9) return Y < 0.1 ? 3.25 : 3; else { if (p.r > 3.1) { d = (X + 0.35 - 0.5 * p.f + 0.55 * Y + 0.12 * Math.sin(Y * 7 + p.n)) / p.a; if (d < 0) d = -d; if (d < 1.1) return 5; if (p.r > 4.4 && X > 0.2 - 0.5 * p.f) { d = (Y - 0.15 + 0.5 * X) / p.b; if (d < 0) d = -d; if (d < 1.1) return 4; } } return (Y < 0.25 ? 0.5 : 0) + (Y < -0.25 ? 2 : (p.n & 1) ? 1 : 0); } } return best; }
/* where the red heart bursts through the closed crust of a cloudburst: x, y, reach, phase */
var WOUND = [[90, 39, 5, 0], [72, 56, 9, 0.2], [101, 43, 5, 0.42], [86, 52, 9, 0.6], [60, 60, 8, 0.8]];
function lava(k, s) {
  var LP = G.la, n = LP.length, i, q, t = s.lf, h, u, z, j, ft = s.ft, g, c, a, b, nb = G.nb, pe = G.pe, pc = G.pc, cl = P.cl, w1 = P.w1, w2 = P.w2, ct = P.ct, sk = P.sk, ht = P.ht, dk, sh = P.sh, WD = [], QN = [], rp = P.rp, sg = P.sg, nr = P.nr * 0.44, sp = P.sp, tm = k.t, snw = P.sn, f; plates(t);
  if (P.wd > 0.02) WOUND.forEach(function (w) { var u = m1(tm / 11 + w[3], 1), r = w[2] * P.wd * smooth01(u, 0, 0.16) * (1 - 0.5 * smooth01(u, 0.3, 0.75)), h = 10 - 9 * smooth01(u, 0.12, 0.75); if (u < 0.75) WD.push([w[0], w[1] + u * 4, r, h]); });
  if (P.qn > 0.02) for (i = 0; i < 3; i++) { u = m1(tm / WT + WV[i][1] - 0.79, 1) * WT; QN.push([55 - (WV[i][0] - 56) * 0.6, WV[i][0], P.qn * 1.35 * smooth01(u, 0, 0.35) * (1 - smooth01(u, 1.2, 4.6))]); }
  for (i = 0; i < n; i++) {
    q = LP[i]; h = -99; dk = 0;
    /* the open melt: bands of heat that travel with it */
    if (q.k === 0 || q.k > 3) { u = m1(q.s * (q.k ? 0.62 : 0.9) - t * (q.k ? 1.1 : 1.6) + q.e * 1.5, 7); g = 6 + (u < 3.5 ? u : 7 - u) * 1.05 + (q.e > 0.5 ? 0.6 : -0.5); if (q.k !== 4 && q.e < 0.25) g -= 1.4; if (q.k === 5) g -= q.u * (3.6 - 1.6 * sg); z = (Math.floor(q.s * 2 - t * 2) & 255) + (q.v * 2 & 63) * 256; }
    else if (q.k === 2) { z = G.ft[(Math.floor((q.y - 34) * (1.1 - (q.y - 34) * 0.02) - ft * (0.85 + 0.1 * q.n)) & 127) * 48 + q.n * 9 + (Math.round(q.u * 1.4) + 2)]; g = 4.9 + Math.sqrt(Math.max(0, q.e)) * 3.6 + (z - 0.5) * 5 - (q.y - 34) * 0.08; if (q.e < 0.25 && q.y < 47) g = Math.min(g, 5.4); if (q.y > 46) g = Math.max(g, 6 + z * 3.2); z = (Math.floor(q.y * 1.2 - ft * 0.4 + q.n * 40) & 255) + q.z * 256; }
    else { u = m1(q.s * 0.3 - t * 0.9 + nb[(q.v * 2 & 63) * 256 + (Math.floor(q.s * 1.5 - t * 1.5) & 255)] * 6, 6); g = 6 + (u < 3 ? u : 6 - u) * 1.05 + (q.e > 0.45 ? 0.5 : 0) - (q.e < 0.12 ? 1.4 : 0) - (q.b ? q.u * 0.6 : 0); z = (Math.floor(q.s - t) & 255) + q.v * 256; if (q.b) h = plate(q.s, q.v - 32); }
    g += ht;
    if (sh > 0.01) g += sh * 2.4 * shade_(s, q.x, q.y);                          /* in the shade of a cloud its glow comes up */
    if (rp > 0.02) { a = q.k === 2 ? 0 : Math.sin(q.r1 - tm * 5.5); if (a > 0.62) g += 1.8 * rp; else g -= 0.4 * rp; if (q.e < 0.24) g = Math.max(g, g + (9 - g) * rp); } /* wind: ripples, and the edges fanned to yellow */
    if (sg > 0.02) { a = m1(s.sf - q.p, 58); if (a < 17) g += sg * 3 * (1 - a / 17); }  /* surges that run from the crater to the lake */
    if (g < 4) g = 4; else if (g > 10) g = 10;
    /* the crust: closes from its coldest patches, cracked along the seams */
    f = (nb[z] - 0.25) * 2;
    if (h > -9 && (h < 3.5 || f > cl)) { g = h; if (h < 3 && h > 1.99 && h % 1 === 0 && P.gs < 0.5) g = 2; }
    else if (f < (q.b ? cl : cl * 2 - 1)) { a = Math.min(pe[z] - w1, (pc[z] - w2) * 1.3); if (a < 0) g = ct + (a < -0.7 ? 0.8 : 0) - (q.k === 2 ? 0.4 : 0); else if (cl < 0.97 && f > cl - 0.1) g = Math.min(g, 4.6); else g = sk + (nb[(z + 77) & 16383] > 0.52 ? 1 : 0) + (a < 0.6 && ct > 6 ? 0.7 : 0); }
    if (sp > 0.02 && g >= 3) { a = tm * 0.42 + q.hs; a -= Math.floor(a); if (a < 0.34 * sp) g = a < 0.2 * sp ? 1 : 3.4; } /* spots where drops cooled it */
    if (nr > 0.01 && q.k !== 0 && q.k !== 5 && (q.k !== 2 || q.n === 0 && q.u < 0 || q.n === 3 && q.u > 0)) { a = nr * (q.k === 2 ? 0.75 : q.k === 4 ? 0.8 : 1) * (0.7 + 0.7 * q.r2); if (q.e < a) dk = q.e < a - 0.09 ? 1 : 2; } /* snow water chills the banks */
    for (j = 0; j < WD.length; j++) { c = WD[j]; a = q.x - c[0]; b = q.y - c[1]; if (a > 16 || a < -16) continue; if (q.k === 2) a *= 1.9; else { b = (b + a * 0.28) * 2.3; } a = Math.sqrt(a * a + b * b) + (nb[(q.y * 4 & 63) * 256 + (q.x * 3 + j * 50 & 255)] - 0.5) * 11; if (a < c[2]) g = Math.max(g, c[3] - Math.max(0, a) * 0.6); }
    if (q.b && QN.length) for (j = 0; j < 3; j++) { c = QN[j]; if (c[2] < 0.03) continue; a = q.x - c[0]; b = (q.y - c[1]) * 1.4; a = c[2] * (1.25 - Math.sqrt(a * a + b * b) / 17) + q.r3 * 0.5 * c[2]; if (a > 0.04) { g -= a * 11; if (g < -0.5) dk = 1; } } /* a wave broke here: black, crimson, bright again */
    j = q.i * 3;
    if (dk === 1) c = snw > 0.3 && nb[(q.y * 7 & 63) * 256 + (q.x * 5 + Math.floor(tm * 2) & 255)] > 0.66 ? HR[14] : HR[11];
    else if (dk === 2) c = HR[4];
    else { if (snw > 0.02 && g < 3.5 && h > -9 && h < 3.5 && h % 1 && (h > 3 ? 0.55 : 0.2) + nb[z] * 0.6 < snw * 0.8) c = HR[h > 1.9 ? 12 : 13]; else c = HR[g < 0 ? 0 : g > 10 ? 10 : g | 0]; }
    fb[j] = c[0]; fb[j + 1] = c[1]; fb[j + 2] = c[2];
  }
}
/* stones of hail knock dark pits into the skin, which melt shut again */
function pits(k, s) { var Q = s.pt || (s.pt = []), i, q, u, r, x, y, d, g; for (i = Q.length - 1; i >= 0; i--) { q = Q[i]; q[2] += k.dt / 4.6; if (q[2] >= 1) { Q.splice(i, 1); continue; } u = q[2]; r = (1.7 + q[1] / 40) * (1 - u * u); for (y = -2; y <= 2; y++) for (x = -3; x <= 3; x++) { d = Math.sqrt(x * x + y * y * 2.2); if (d > r || !onLava(q[0] + x, q[1] + y)) continue; g = d > r - 0.8 && y > 0 ? 5 + u * 3 : u < 0.6 ? (y < 0 ? 0 : 1) : 3.5; px(q[0] + x, q[1] + y, HR[g | 0]); } } }
/* wind tears flames off the upper edges of the melt, all to the right */
function flames(k, s) { var w = clamp(P.rp, 0, 1), F = G.fe, i, j, q, u, L, h, x, y, g; if (w < 0.05) return; if (!F) { F = G.fe = []; G.la.forEach(function (q) { if (q.k !== 0 && q.k !== 5 && !G.lv[q.i - W] && hsh(q.x * 3.1 + q.y) < 0.2) F.push([q.x, q.y, hsh(q.x * 7.7)]); }); }
  for (i = 0; i < F.length; i++) { q = F[i]; u = m1(k.t * 0.8 + q[2] * 5, 1); g = 0.55 + 0.45 * gust(k, q[0]); L = (6 + 6 * q[2]) * Math.sin(u * PI) * g * w; for (j = 0; j < L; j++) { h = j / L; x = q[0] + j; y = q[1] - 1 - j * 0.34; px(x, y, HR[h < 0.2 ? 9 : h < 0.45 ? 7 : h < 0.75 ? 5 : 4], h > 0.8 ? 0.7 : 1); px(x, y + 1, HR[h < 0.3 ? 9 : h < 0.6 ? 6 : 4], h < 0.6 ? 1 : 0.6); } } }
/* ---- larger events, on a fixed clock of 100 s; [start, length] ---- */
var EV = { fount: [6, 9], tip: [18, 6], rocks: [27, 7], ring: [37, 13], burst: [52, 30], tip2: [70, 6], fount2: [86, 8] };
function at(s, n) { var u = (m1(s.et, 100) - EV[n][0]) / EV[n][1]; return u >= 0 && u < 1 ? u : -1; }
function onLava(x, y) { x = Math.round(x); y = Math.round(y); return x >= 0 && x < W && y >= 0 && y < H && G.lv[y * W + x]; }
/* a fountain at the summit: a leaping jet and clots that arc out and land on the slope */
function fountain(k, s) { var u = at(s, 'fount'), T = 9, w = s.wt.lightning; if (u < 0) { u = at(s, 'fount2'); T = 8; } if (u >= 0) jet(k, u * T, T, 1); else if (w > 0.15) jet(k, m1(k.t, 8), 8, w); }
function jet(k, t, T, am) {
  var i, p, a, x, y, g, c, hgt = 0.75 * am * smooth01(t, 0, 1.6) * (1 - smooth01(t, T - 3, T - 0.8)) * (8.5 + 1.5 * Math.sin(t * 2.1));
  if (hgt > 0.5) for (y = 0; y < hgt; y++) { a = 0.75 + 0.75 * smooth01(y / hgt, 0.2, 0.7) * (1 - smooth01(y / hgt, 0.8, 1.05)) + 0.3 * G.nb[(Math.floor(y * 3 + t * 40) & 63) * 256 + 9]; for (x = -Math.round(a); x <= Math.round(a); x++) { c = HR[clamp(Math.round(10 - Math.abs(x) * 1.6 - y * 0.25), 5, 10)]; px(VX + x + P.bl * y * 0.7, VY - y, c); } }
  for (i = 0; i < 46; i++) { p = (i / 46) * (T - 2.6) + 0.3; a = t - p; if (a < 0.3 || a > 1.7 || hsh(i * 2.3) > am) continue; g = hsh(i * 3.1) - 0.5; x = VX + (g * 17 + P.bl * 9) * a; y = VY - (13 + 5 * hsh(i * 7.7)) * a + 9.5 * a * a; if (y > VY + 3 + Math.abs(x - VX) * 0.55) continue; c = HR[a < 0.6 ? 9 : a < 1.2 ? 7 : a < 1.7 ? 5 : 4]; px(x, y, c);}
  puff(VX, VY - 3, 13, '#ff8a3c', 0.5 * hgt / 9);
}
/* three rocks break from the rim, bounce down the left flank striking sparks and drop into the thin arm */
function rocks(k, s) {
  var u = at(s, 'rocks'), i, a, x, y, b, n, c = lit(MT[5].d[1], 0.5), d = lit(MT[5].d[4], 0.8), j; if (u < 0) return; u *= 7;
  for (i = 0; i < 3; i++) { a = (u - i * 0.75) / (3.6 + i * 0.35); if (a < 0) continue; if (a < 1) { b = Math.pow(a, 1.5); x = 76.5 - b * (6 + i * 3) + Math.sin(b * 9 + i); y = 17 + b * (20 - i * 0.2); n = a * (6 + i); j = n - Math.floor(n); b = Math.sin(j * PI) * 2.6 * (0.4 + a); px(x, y - b, d); px(x + 1, y - b, c); px(x, y + 1 - b, c); px(x + 1, y + 1 - b, c); if (j < 0.4 && a > 0.1) for (n = 0; n < 3; n++) px(x + 2 + n * 1.5 * (1 + j * 2), y - n * j * 4, HR[9 - n * 2], 1 - j * 2); }
    else if (a < 1.3) { b = (a - 1) / 0.3; x = 70.5 - i * 3; for (n = -2; n < 3; n++) px(x + n * (1 + b * 2), 37.5 - Math.sin(b * PI) * (5 - Math.abs(n)), HR[n & 1 ? 8 : 6]); } }
}
/* the crater blows a ring of vapour that widens as it climbs */
function ring(k, s) {
  var u = at(s, 'ring'), i, n, a, rx, ry, cx, cy, al, x, y, hi, lo; if (u < 0) return; al = (1 - P.as) * (1 - P.fg) * (1 - P.dl) * (1 - P.bl) * (1 - P.rn); if (al < 0.3) return; al *= smooth01(u, 0, 0.12) * (1 - smooth01(u, 0.62, 1)); rx = 3 + 8 * Math.sqrt(u); ry = 1.3 + 3 * Math.sqrt(u); cx = VX - 3 - u * 7; cy = VY - 2 - u * 15; hi = mix(CUR[7], '#ffffff', 0.4 * (1 - P.dk)); lo = mix(CUR[6], CUR[7], 0.35); n = 64;
  for (i = 0; i < n; i++) { a = i / n * TAU; x = cx + Math.cos(a) * rx; y = cy + Math.sin(a) * ry; px(x, y, Math.sin(a) < 0 ? hi : lo, al * 0.5); if (G.nb[(i * 4 & 63) * 256 + 7] > 0.42) px(x, y + 1, lo, al * 0.4); if (Math.abs(Math.cos(a)) > 0.45) px(x + (Math.cos(a) > 0 ? -1 : 1), y, hi, al * 0.35); }
}
/* a plate of crust is caught by the current, stands up on edge, shows its glowing underside and slides under with a flare */
function tipping(k, s) {
  var u = at(s, 'tip'), z = 0, a, t, x, y, h, i, j, w, c, n, q; if (u < 0) { u = at(s, 'tip2'); z = 1; } if (u < 0) return; t = u * 6; x = (z ? 78 : 86) - t * 1.9; y = (z ? 58 : 54.5) + t * 0.5; h = t < 1.8 ? 5.5 * smooth01(t, 0, 1.8) : t < 2.6 ? 5.5 : 5.5 * (1 - smooth01(t, 2.6, 4)); w = 5;
  if (t < 4) for (i = -w - 1; i <= w + 1; i++) { /* a raft of crust: the upstream end lifts, the other digs in */
    a = (i + w + 1) / (2 * w + 2); j = h * 1.8 * (0.12 + 0.88 * Math.pow(a, 1.3)) * (a > 0.86 ? 0.72 : 1) * (0.86 + 0.28 * hsh(i * 3.7 + z)); n = Math.round(j); for (q = 0; q < n; q++) { c = q > n - 1.5 ? HR[a > 0.5 ? 2 : 3] : q < 1 ? HR[8] : q < 1 + n * 0.3 ? HR[6] : q < 1 + n * 0.5 ? HR[4] : HR[(i + q) % 5 === 1 ? 3 : i & 2 ? 1 : 0]; px(x + i, y - q, c); }
    if (n && hsh(i * 1.9) > 0.3 && onLava(x + i, y + 1)) px(x + i, y + 1, HR[9]); }
  if (t > 3) { a_flare(x + 1, y, (t - 3) / 3); }
}
function a_flare(x, y, u) { var i, j, r = 2 + u * 8, a = 1 - u, d; for (j = -3; j <= 3; j++) for (i = -Math.ceil(r); i <= r; i++) { d = Math.sqrt(i * i + j * j * 7) / r + (hsh(i * 3.3 + j * 7.1) - 0.5) * 0.5; if (d < 1 && onLava(x + i, y + j)) px(x + i, y + j, HR[d < 0.45 ? 10 : 9], a); } for (i = 0; i < 9; i++) { r = u * 2.2; px(x + (hsh(i * 3) - 0.5) * 16 * r, y - (6 + 7 * hsh(i * 5)) * r + 6 * r * r, HR[r < 0.8 ? 9 : 6], a); } }
/* a new channel breaks through beside the fall, runs, then dulls to crimson and black and is wall again */
function breakout(k, s) {
  var u = at(s, 'burst'), B = G.bo, i, q, t, g, n, j, a, c; if (u < 0) return; t = u * 30; for (i = 0; i < B.length; i++) { q = B[i]; g = t * 3.2 - q.s; if (g < 0) continue; n = m1(q.s * 0.8 - k.t * 6, 6); n = 6 + (n < 3 ? n : 6 - n) * 1.1 + (q.e ? 0.6 : -1); if (g < 1.4) n = 9; a = t - 13 - (18 - q.s) * 0.1; if (a > 0) n = Math.min(n, 9 - a * 0.95 - 2.6 * G.nb[(q.i >> 7) * 4 % 64 * 256 + (q.i & 127) * 5 % 256]); a = clamp((n - 0.4) / 3.6, 0, 1); if (a <= 0) continue; c = HR[clamp(Math.floor(n), n < 3 ? 1 : 3, 10)]; j = q.i * 3; bl3(j, c, a); if (n > 4 && G.gl[q.i] >= 0) { px(q.i % W - 2, (q.i / W) | 0, '#ff7a34', 0.1); px(q.i % W + 2, (q.i / W) | 0, '#ff7a34', 0.1); } }
}
/* sparks from the fall and the vent; the wind takes them */
function embers(k, s) {
  var E = s.em || (s.em = []), i, q, dt = k.dt, n = 30, a, v, X, Y, c; if (!E.length) for (i = 0; i < n; i++) E.push({ u: hsh(i * 3.3), on: hsh(i * 5.1) < P.em, x: hsh(i) - 0.5, r: hsh(i * 7) });
  for (i = 0; i < n; i++) { q = E[i]; q.u += dt / (2.4 + q.r * 1.8); if (q.u > 1) { q.u = 0; q.on = hsh(i * 5.1) < P.em; q.x = Math.random() - 0.5; } if (!q.on) continue; v = i % 4 === 0; X = (v ? VX : i % 4 === 1 ? 74 + q.x * 24 : 94 + q.x * 13) + q.x * 8 * q.u + Math.sin(q.u * 5 + i) * 1.6 + P.bl * (v ? 26 : 40) * Math.pow(q.u, 1.3); Y = v ? VY - Math.sin(q.u * 2.4) * (7 + 5 * q.r) + q.u * 5 : (i % 4 === 1 ? 55 : 46) - q.u * (12 + 12 * q.r) * (1 - 0.35 * P.bl); a = 1 - q.u * q.u; c = q.u < 0.35 ? '#fff0a0' : q.u < 0.7 ? '#ffb040' : '#f0602c'; px(X, Y, c, a); if (P.bl > 0.4 && !v) { px(X - 1, Y + (q.u < 0.4 ? 1 : 0), c, a * 0.55 * P.bl); if (i % 3 === 0) px(X - 2, Y + 1, c, a * 0.4 * P.bl); } }
}
/* steam towers where the tongue meets the lake, and a thin one below the arch; more of them wherever rain or snow lands on the melt */
var ST = [[47, 61.5, 40, 2.4, 8, 1], [57, 57, 20, 1.6, 5, 0.75], [22, 52.5, 14, 0.8, 3.6, 0.6]], SX = [[103, 51, 20, 3, 7, 0.1], [70, 57, 22, 3, 7, 0.45], [82, 53, 20, 2.6, 6, 0.65], [85, 32, 13, 1.6, 4, 0.3], [58, 38, 12, 1.4, 4, 0.55]];
function steam_(k, s) {
  var hi = mix(lit([255, 255, 255], [1, 0.75, 0.75]), '#ffffff', 0.2 + 0.3 * P.dl * (1 - P.dk)), lo = mix(lit([214, 220, 240], [0.8, 0.4, 0.4]), CUR[5], 0.35), cs = tones(lo, hi, '#ffffff'), i, q, a, m = P.sm, g, sd = side(), ha = 0.3 + 0.5 * P.dk;
  for (i = 0; i < 3; i++) { q = ST[i]; g = P.bl * (0.5 + 0.5 * gust(k, q[0])); a = q[2] * (1 - 0.42 * g) * (0.92 + 0.08 * Math.sin(k.t * 0.5 + i * 2)) * (1 + 0.15 * m); column([q[0], q[1], a, q[3] * (1 + 0.5 * P.dl), q[4] * (1 + 0.3 * m + 0.12 * P.dl + 0.5 * P.fk * 0.3), 4 + 28 * g, i * 3 + 1], cs, 0.92, sd, k.t * (3.6 - i * 0.4), HOTC, ha); }
  if (P.dl > 0.05) [[36, 58, 27, 2.6, 6.5], [53, 60, 41, 3.6, 10], [64, 60, 29, 3, 8]].forEach(function (q, i) { column([q[0], q[1], q[2] * (0.4 + 0.6 * P.dl), q[3], q[4], 5, i * 4 + 3], cs, P.dl * 0.9, sd, k.t * (3 + i * 0.5), HOTC, ha); });
  if (m > 0.06) for (i = 0; i < 5; i++) { q = SX[i]; a = clamp((m * 1.15 - q[5]) * 2.2, 0, 1) * (i === 1 ? 1 - P.dl : 1); if (a > 0) { g = P.bl * (0.5 + 0.5 * gust(k, q[0])); column([q[0], q[1], q[2] * (0.6 + 0.5 * a), q[3], q[4] * (0.7 + 0.4 * a), 2 + 24 * g, i * 5 + 2], cs, a * 0.72, sd, k.t * (4 + i * 0.3), HOTC, ha); } }
}
function hiss(k, s) { var Q = s.hs || (s.hs = []), i, q, u, hi, cs; if (!Q.length) return; hi = mix(lit([255, 255, 255], [1, 0.8, 0.8]), '#ffffff', 0.35); cs = tones(mix(hi, HOTC, 0.25), hi, '#ffffff'); for (i = Q.length - 1; i >= 0; i--) { q = Q[i]; q[2] += k.dt * 1.3; if (q[2] > 1) { Q.splice(i, 1); continue; } u = q[2]; column([q[0], q[1] - u * 3, (3 + 8 * Math.sqrt(u)) * q[3], 0.7 * q[3], (1 + 1.6 * u) * q[3], 1 + P.bl * 9, q[0]], cs, 0.9 * (1 - u * u), -1, k.t * 4, HOTC, 0.3); } }
/* fog, haze, and the white steam that fills the valley in a downpour; all of it takes the colour of the fire below */
function mist(k) {
  var gn = 16 + 32 * HWT[2], F = P.fg, Z = P.hz * 0.7, V = P.dl; if (F + P.hz + V < 0.01) return;
  var j = 0, i = 0, x, y, a, g, c = CUR[5], c0 = c[0], c1 = c[1], c2 = c[2], w = (0.85 + 0.75 * P.dk) * F * BR, f, gz = G.z, gg = G.gl, lv = G.lv, nb = G.nb, sb = G.st, o1 = Math.floor(k.t * 1.3), o2 = Math.floor(k.t * 2), r1, r2, r3, r, o3 = Math.floor(k.t * 6), wh = mix(lit([255, 255, 255], [1, 0.8, 0.8]), '#ffffff', 0.5 * (1 - P.dk)), b, n;
  for (y = 0; y < H; y++) { r1 = ((y >> 1) + 20 & 63) << 8; r2 = (y & 63) << 8; r3 = ((y * 2 + o3 & 63)) << 8; for (x = 0; x < W; x++, i++, j += 3) {
    a = gz[i] * Z; if (F > 0.004) a += F * (gz[i] * 1.35 - 0.53 + 0.6 * nb[r1 + (x - o1 & 255)] + 0.4 * sb[r2 + (x - o2 & 255)]); if (a < 0) a = 0; else if (a > 0.92) a = 0.92;
    g = y < 13 ? 0 : gg[i] * w; if (lv[i]) { a *= 0.6; if (F) a = Math.max(a, 0.22 * F); } else { a += g * 0.25; if (a > 0.92) a = 0.92; }
    if (a >= 0.0625) { a = Math.floor(a * 16) / 16; f = Math.min(1.4, Math.floor(g * 12) / 12); r = c0 + 140 * f; if (r > 255) r = 255; fb[j] += (r - fb[j]) * a; fb[j + 1] += (c1 + gn * f - fb[j + 1]) * a; fb[j + 2] += (Math.max(0, c2 - 84 * f) - fb[j + 2]) * a; }
    if (V > 0.02 && G.vl[i] > 0.05) { n = nb[r3 + ((x * 2) & 255)] - 0.5; b = G.vl[i] * 1.25 * V + n * 1.3 - 0.3; if (b <= 0) continue; b = b > 0.8 ? 0.8 : b; if (lv[i]) b *= 0.3; b = Math.floor(b * 5 + 0.5) / 5; f = clamp(gg[i] * 1.1 - n * 1.2 - 0.1, 0, 0.9); f = Math.floor(f * 6) / 6 * (0.55 + 0.35 * P.dk); fb[j] += (wh[0] + (255 - wh[0]) * f - fb[j]) * b; fb[j + 1] += (wh[1] + (120 - wh[1]) * f - fb[j + 1]) * b; fb[j + 2] += (wh[2] + (60 - wh[2]) * f - fb[j + 2]) * b; }
  } }
}
/* wind on the lake: slanting swells with a steep dark front run at the lava; in a storm they burst on it, half spray, half steam */
var WV = [[56, 0], [61, 0.36], [58, 0.68]], WT = 7.5;
function swells(k, s) {
  var q, g, a = clamp(P.bl * 1.1 - 0.15, 0, 1), st = s.wt.storm, i, u, x, y, X, Y, h, w, j, e, p, tp, cr, c, d, bt; if (a < 0.03) return; cr = lit([240, 248, 255], [0.95, 0.75, 0.8]); c = lit(MT[7].d[3], [0.8, 0.5, 0.5]); d = mix(lit(MT[7].d[0], [0.35, 0.12, 0.15]), '#14305c', 0.45); g = mix(c, d, 0.55);
  for (i = 0; i < 3; i++) { y = WV[i][0]; e = 53 - (y - 54) * 1.2; u = m1(k.t / WT + WV[i][1], 1) / 0.78; if (u > 1) continue; x = -10 + u * (e + 10); h = (0.8 + 5.6 * st) * smooth01(u, 0, 0.55) * a; w = 8 + 9 * st;
    for (j = -Math.round(w * 1.3); j <= 4; j++) { X = Math.round(x + j); if (X < 0 || X >= W || X > e + 2) continue; p = j <= 0 ? Math.pow(Math.max(0, 1 + j / (w * 1.3)), 1.8) : Math.pow(1 - j / 4.6, 0.7); tp = Math.round(y - h * p); bt = Math.round(y + (j > 0 ? 0 : 1)); for (Y = tp; Y <= bt; Y++) { if (Y >= H || Y < shore(X) - 5 || G.lv[Y * W + X]) continue;
      q = Y - tp; if (h < 1.6) { if (!q && j > -w * 0.7) px(X, Y, cr, 0.8 * a); continue; } if (j > 0) px(X, Y, q ? d : j < 3 ? cr : g, a); else if (j > -7 && q < (j > -4 ? 2 : 1)) px(X, Y, cr, a); else px(X, Y, q < 1 || q === 3 && j > -w * 0.8 && G.nb[(i * 9 + 5) * 256 + ((j * 9 + 256) & 255)] > 0.45 ? c : q < 3 ? g : d, a); } } }
}
function bursts(k, s) { var st = s.wt.storm, i, u, y, x, c; if (st < 0.25) return; c = mix(lit([244, 250, 255], [1, 0.85, 0.85]), '#ffffff', 0.3); for (i = 0; i < 3; i++) { u = (m1(k.t / WT + WV[i][1], 1) - 0.77) / 0.23; if (u < 0) continue; y = WV[i][0]; x = 54 - (y - 54) * 1.2; burst(k, x, y, u, c, st, i); } }
function burst(k, x, y, u, c, a, sd) {
  var i, j, vx, vy, t, n = 11, X, Y, f = a * clamp((1 - u) * 2.2, 0, 1), cs = tones(mix(c, HOTC, 0.45), c, '#ffffff'); column([x + 2 + u * 5, y + 1 - u * 5, 10 + 22 * Math.sqrt(u), 1.5 + 4 * u, 4 + 8 * u, 5 + 10 * u, sd * 3], cs, f, -1, k.t * 9, HOTC, 0.75 * (1 - u));
  for (i = 0; i < n; i++) { vx = (i - 5) * 3.4 + hsh(i * 3 + sd) * 5; vy = 15 + 15 * hsh(i * 7.1 + sd) - Math.abs(i - 5) * 1.3; for (j = 0; j < 6; j++) { t = u * 1.7 - j * 0.07; if (t < 0) continue; X = x + vx * t; Y = y - vy * t + 11 * t * t; if (Y > y + 1) continue; px(X, Y, c, f * (1 - j * 0.14)); if (j < 3) px(X + 1, Y, c, f * 0.85); } }
}
/* petals: a few let go in quiet air, a whole stream in the wind */
function petals(k, s) { var i, u, x, y, n = Math.round(3 + 11 * P.bl), c = lit(MT[13].d[3], [1, 0.8, 0.8]), g; if (P.sn > 0.5 || P.sl > 0.5 || P.dl > 0.5) return; for (i = 0; i < n; i++) { u = m1(k.t * (0.11 + 0.12 * P.bl) + hsh(i * 3.7), 1); g = 0.5 + 0.5 * gust(k, 110); x = 104 + hsh(i * 9.1) * 15 + Math.sin(u * 9 + i) * 1.5 + P.bl * g * u * 34 - (1 - P.bl) * u * 5; y = 27 + hsh(i * 5.3) * 5 + u * (14 - 6 * P.bl); if (y > 41) continue; px(x, y, c, (u > 0.9 ? (1 - u) * 10 : 1) * (x > 116 ? 0.6 : 1)); } }
function runoff(k, s) { var a = clamp((P.fl - 0.62) * 2.4, 0, 1), i, y, x, v, c; if (a <= 0) return; c = [lit([232, 246, 255], [0.9, 0.7, 0.9]), lit([168, 210, 240], [0.9, 0.6, 0.8])]; [105, 113, 121].forEach(function (x, n) { var y0 = Math.ceil(edge(x)), y1 = Math.floor(foot(x)); for (y = y0; y < y0 + (y1 - y0) * a; y++) { v = wnoise(n * 7.3, (y - k.t * 17) * 0.42); if (v > 0.34) { px(x, y, c[0], 0.9); if (v > 0.6) px(x + 1, y, c[1], 0.8); } } if (a === 1) for (i = -2; i < 4; i++) if (wnoise(i * 1.7 + n * 5, k.t * 4) > 0.5) px(x + i, y1, c[0], 0.85); }); }
/* a flash in the ash lights the edges that face it */
function glint(a) { for (var i = 14 * W; i < NP; i++) if (NN[i] && G.L[2][i] > 0.42) bl3(i * 3, [232, 216, 255], a * (G.m[i] === 2 ? 0.55 : 0.4) * Math.min(1, G.L[2][i] * 1.3)); }
function falling(k, s) {
  var i, q, j, a, dt = k.dt, t = k.t, R = s.rn || (s.rn = []), c, n, sl, Lh, x, y, HS = s.hs || (s.hs = []);
  c = mix(lit([236, 246, 255], 0.95), '#ecf6ff', 0.4 + 0.3 * HWT[1]); var rn = clamp((P.rn - 0.12) * 1.15, 0, 1), st = clamp((P.st - 0.25) * 1.35, 0, 1), hl = clamp((P.hl - 0.25) * 1.35, 0, 1), fk = clamp((P.fk - 0.25) * 1.35, 0, 1), big = s.wt.downpour;
  function puffAt(x, y, r) { if (HS.length < 16) HS.push([x, y, 0, r]); }
  if (!R.length) for (i = 0; i < 130; i++) R.push({ x: hsh(i * 3.3) * 150 - 20, y: hsh(i * 5.1) * 70, g: 30 + hsh(i * 9.7) * 34, on: hsh(i * 1.9) < rn, r: hsh(i * 1.9), d: i % 3 });
  sl = P.bl * 0.62 + 0.03; for (i = 0; i < 130; i++) { q = R[i]; a = (q.d ? 58 : 44) * (0.9 + q.r * 0.2); q.y += a * dt; q.x += a * sl * dt; if (q.y > q.g) { x = Math.floor(q.x); y = Math.floor(q.g); if (q.on && x > 0 && x < W && y < H) { if (G.lv[y * W + x]) puffAt(x, y, 0.8 + y / 90); else (s.rg = s.rg || []).push([x, y, 0]); } q.y = -4 - Math.random() * 14; q.x = Math.random() * (W + 34 * sl * 2) - 60 * sl; q.g = 30 + Math.random() * 34; q.on = Math.random() < rn; } if (!q.on) continue; Lh = Math.round((q.d ? 4 : 2) + big * 4); for (j = 0; j < Lh; j++) { x = Math.floor(q.x - j * sl); y = Math.floor(q.y - j); if (x >= 0 && x < W && y >= 0 && y < H) bl3((y * W + x) * 3, c, (q.d ? 0.62 : 0.34) * (1 - j / Lh * 0.6)); } }
  var g = s.rg || []; if (g.length > 26) g.splice(0, g.length - 26); for (i = g.length - 1; i >= 0; i--) { q = g[i]; q[2] += dt * 1.6; if (q[2] >= 1) { g.splice(i, 1); continue; } n = NN[q[1] * W + q[0]]; if (n >= 35 && n < 40) { a = 1 + Math.floor(q[2] * 3); px(q[0] - a, q[1], c, 0.6 * (1 - q[2])); px(q[0] + a, q[1], c, 0.6 * (1 - q[2])); } else if (q[2] < 0.5 && q[1] > 44) { px(q[0] - 1, q[1] - 1, c, 0.5); px(q[0] + 1, q[1] - 1, c, 0.5); } }
  /* flakes and sleet share a pool */
  var F = s.fk || (s.fk = []); if (!F.length) for (i = 0; i < 90; i++) F.push({ x: hsh(i * 4.1) * W, y: hsh(i * 6.3) * 64, on: hsh(i * 2.3) < fk ? 1 : i < 60 && hsh(i * 2.3) < st ? 2 : 0, v: 5.5 + hsh(i) * 5, b: i % 3 === 0 }); var wc = mix(lit([255, 255, 255], 0.95), '#ffffff', 0.4), sc_ = mix(wc, CUR[5], 0.15);
  for (i = 0; i < 90; i++) { q = F[i]; q.y += dt * (q.on === 2 ? 30 : q.v); q.x += dt * (1 + P.bl * 26) * (q.on === 2 ? 3 : 1); if (q.y > (q.b ? 63 : 36 + 27 * hsh(i * 8))) { q.y = -2 - Math.random() * 8; q.x = Math.random() * 132 - 4; n = Math.random(); q.on = n < fk ? 1 : i < 60 && Math.random() < st ? 2 : 0; } if (!q.on) continue; x = Math.floor(q.x + (q.on === 1 ? Math.sin(t * 0.8 + i) * 2 : 0)); y = Math.floor(q.y); if (x < 0 || x >= W) continue; if (y > 26 && y < 62 && G.lv[(y + 1) * W + x]) continue; if (q.on === 2) { px(x, y, sc_, 0.9); px(x, y - 1, sc_, 0.6); if (q.b) { px(x + 1, y, sc_, 0.8); px(x, y - 2, sc_, 0.35); } } else { px(x, y, wc, 0.95); if (q.b) { px(x + 1, y, wc, 0.8); px(x, y + 1, wc, 0.8); px(x + 1, y + 1, wc, 0.6); } } }
  /* hail: white balls, two bounces; on the lava they burst into steam */
  var Q = s.hb || (s.hb = []); if (!Q.length) for (i = 0; i < 44; i++) Q.push({ x: hsh(i * 4.7) * W, y: hsh(i * 5.9) * 60 - 4, g: 33 + hsh(i * 8.1) * 30, v: 58, b: 0, on: hsh(i * 3.9) < hl });
  for (i = 0; i < 44; i++) { q = Q[i]; var gg = q.g; q.v += 130 * dt * (q.b ? 1 : 0); q.y += q.v * dt; q.x += dt * (q.b ? q.k : 7); if (q.y >= gg && q.v > 0) { j = clamp(Math.floor(gg), 0, 63) * W + clamp(Math.floor(q.x), 0, 127); n = NN[j]; if (q.on && G.lv[j]) { puffAt(q.x, gg, 1.1); (s.pt = s.pt || []).push([Math.floor(q.x), Math.floor(gg), 0]); if (s.pt.length > 24) s.pt.shift(); } if (q.b < 2 && !G.lv[j] && !(n >= 35 && n < 40)) { q.y = gg; q.b++; q.v = q.b === 1 ? -36 : -19; q.k = (Math.random() - 0.5) * 26; } else { q.y = -3 - Math.random() * 30; q.x = i % 5 < 2 ? 60 + Math.random() * 46 : Math.random() * W; q.g = 33 + Math.random() * 30; q.v = 58; q.b = 0; q.on = Math.random() < hl; } } if (!q.on) continue; px(q.x, q.y, '#ffffff', 1); if (q.g > 44) { px(q.x + 1, q.y, wc, 1); px(q.x, q.y + 1, wc, 1); px(q.x + 1, q.y + 1, mix(wc, '#90b0d0', 0.4), 1); } }
}
/* fewer in-between colours: invisible to the eye, and the later brightness pass has far less to work out */
function even() { for (var i = 0, n = NP * 3; i < n; i++) fb[i] = (fb[i] & 252) | 2; }

W3.add({ id: 'lavavalley', name: 'Lava Valley', how: 'Lava runs from a glowing crater, falls over a rough ledge and pushes into a dark lake, and every weather works on it: wind fans it into flames, cloud lets a red skin form, rain spots it black, a cloudburst shuts it under a cracked crust, hail knocks pits, sleet lays a grey skin, snow water chills its banks, waves quench its front, and in lightning the mountain sends surges down', ev: [], draw: function (c, o) {
  var k = wk(c, o), s = c.st.lvv || (c.st.lvv = {}), sc, f, i; if (!G) build(); k.s = s; sc = state(k, s, o);
  heaven(k, s); f = flash(k, clamp(s.wt.lightning + s.wt.storm * 0.8, 0, 1)); P.fa = f.a; heat(); if (typeof WFLOOR !== 'undefined') WFLOOR = 0.5 - 0.17 * Math.min(1, P.nr + 0.75 * P.qn + 0.7 * P.wd); /* lets the chilled lava be black by day too */ plume(k, s, f); bolt(f); ring(k, s);
  if (s.bow !== undefined) { s.bow += k.dt; if (s.bow > 80) s.bow = undefined; } s.bi = clamp((s.bi || 0) + (s.bow > 5 && s.hr === 0 ? k.dt / 7 : -k.dt / 12), 0, 1); 
  land(k, s); lava(k, s); pits(k, s); breakout(k, s); bow_(100, 48, 42, 6, smooth01(s.bi, 0, 1) * s.hw[0] * 0.45, 34); fountain(k, s); rocks(k, s); tipping(k, s); runoff(k, s);
  if (f.a > 0.01) glint(f.a);
  flames(k, s); wood(k, s, f); petals(k, s); swells(k, s); steam_(k, s); bursts(k, s); mist(k);
  hiss(k, s); embers(k, s); falling(k, s); even(); s.first = false;
} });
