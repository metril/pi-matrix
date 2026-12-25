/* Castle Hill: a fairy-tale castle of layered paper, high on its rock above moat and river. Nobody is about: the place itself acts.
   Fixed: green hills with a far village and a winding road (x 0-48), the near bank x 0-33 with two poplars and a lamp post, the drawbridge lying on its chains x 34-50,
   the gate tower x 50-61 in the water, the rock x 46-112 in three sheets with firs on its ledges, on it the wall, two rose towers, the keep and the slender high tower with a
   hanging turret, a stone arch over the gorge, the spring that falls from the gorge (x 92-98) into the river, and the mill x 106-127, whose wheel is fed by a trough from the fall.
   Sun and moon stand on the left, so every wall is lit from there. Every 17 s the spring surges: the fall swells, the wheel runs faster, a wave crosses the moat and rocks the boat. */
var E7 = 1e-7, SX0 = 34, SY0 = 23, DX0 = 21, DY0 = 40, HX = 116, HY = 53, HR = 8;
/* s sky, g light, b far paper, k darkest, m green, r water, o overcast [near, far], c1-c5 cloud */
var SC = {
  clear: [{ s: '#b8c8ff', g: '#fff0e8', b: '#b0a8f0', k: '#44307c', m: '#8cd4a0', r: '#6cb4f4' }, { s: '#4ca4b0', g: '#ffe48c', b: '#50749c', k: '#142450', m: '#4c8480', r: '#68b0b4' }, { s: '#2c50b0', g: '#fff0c8', b: '#30489c', k: '#080c38', m: '#2c5880', r: '#2c509c' }],
  partly: [{ s: '#7cd0f4', g: '#ffffff', b: '#8cb4ec', k: '#2c4080', m: '#a4dc7c', r: '#54b8e8', c1: '#ffffff', c2: '#b4c8f4', c3: '#e8f0ff' }, { s: '#d088b8', g: '#ffe0b0', b: '#8c64a4', k: '#2c1848', m: '#6c8088', r: '#c088b4', c1: '#ffc4a0', c2: '#b0709c', c3: '#ffe0b8' }, { s: '#1c7088', g: '#dcfce8', b: '#205c80', k: '#04182c', m: '#246c6c', r: '#1c6880', c1: '#64b4bc', c2: '#38889c', c3: '#94dcd4' }],
  windy: [{ s: '#ffe0a8', g: '#fffff0', b: '#ecb090', k: '#643458', m: '#c4dc74', r: '#74c4c8', c1: '#ffffff', c2: '#fcc8a8', c3: '#fff4dc' }, { s: '#f0605c', g: '#ffd870', b: '#9c3c64', k: '#340c34', m: '#74686c', r: '#dc6864', c1: '#ffa464', c2: '#b83c5c', c3: '#ffd48c' }, { s: '#6444ac', g: '#ffe0f4', b: '#503890', k: '#140834', m: '#3c5084', r: '#583c98', c1: '#a07cdc', c2: '#7854bc', c3: '#c8a8f4' }],
  cloudy: [{ s: '#f0f0e8', g: '#ffffff', b: '#bcc4d0', k: '#505878', m: '#9cbc98', r: '#acc0d0', o: ['#bcc4cc', '#d6dcdc'] }, { s: '#ffb090', g: '#ffe0b8', b: '#8c7494', k: '#242444', m: '#64787c', r: '#b88c90', o: ['#586880', '#7c8498'] }, { s: '#8ca4c4', g: '#e0f0ff', b: '#4c6490', k: '#0c1830', m: '#385c70', r: '#546c94', o: ['#28385c', '#405478'] }],
  fog: [{ s: '#eef0f8', g: '#fffcf0', b: '#d8dcec', k: '#747898', m: '#b0d0bc', r: '#d8e0ec' }, { s: '#e8a0a4', g: '#ffe0b8', b: '#cc8c9c', k: '#583454', m: '#a08c8c', r: '#e0a4a8' }, { s: '#5c80a4', g: '#ffe8b8', b: '#547498', k: '#142038', m: '#486c78', r: '#58789c' }],
  rain: [{ s: '#d8f0e0', g: '#f4fff4', b: '#90bcb4', k: '#2c5464', m: '#64b48c', r: '#74b0b0', o: ['#7ca8a8', '#a4c8c0'] }, { s: '#b8ecd4', g: '#ecfff0', b: '#4c8088', k: '#08283c', m: '#387468', r: '#4c8c90', o: ['#1c4c5c', '#386c78'] }, { s: '#54a49c', g: '#ccfff0', b: '#28646c', k: '#041820', m: '#206058', r: '#2c7074', o: ['#103840', '#205058'] }],
  downpour: [{ s: '#c4d8fc', g: '#eef4ff', b: '#6c88c8', k: '#1c2c68', m: '#4c9c8c', r: '#5c80c4', o: ['#4c68ac', '#7490cc'] }, { s: '#c4a8ec', g: '#f4e4ff', b: '#5c549c', k: '#100c38', m: '#3c6080', r: '#6c60ac', o: ['#302c70', '#504c94'] }, { s: '#6880dc', g: '#d0dcff', b: '#344494', k: '#040824', m: '#285078', r: '#3c50a4', o: ['#182050', '#2c3878'] }],
  hail: [{ s: '#fffce0', g: '#ffffff', b: '#acc0f0', k: '#403c90', m: '#90d49c', r: '#98c4f0', o: ['#8488d8', '#b0b4ec'] }, { s: '#ffe098', g: '#fff8dc', b: '#7c80b0', k: '#1c1c4c', m: '#5c7c8c', r: '#c0b0a8', o: ['#44508c', '#6c7cb0'] }, { s: '#a4c4f4', g: '#f0f8ff', b: '#506cb4', k: '#080c38', m: '#346494', r: '#5078bc', o: ['#202c70', '#3c4c94'] }],
  sleet: [{ s: '#ece0ec', g: '#fff8fc', b: '#b8a8bc', k: '#54445c', m: '#94ac9c', r: '#b4a8bc', o: ['#9c90a8', '#c0b4c4'] }, { s: '#f8bc94', g: '#ffe8cc', b: '#94788c', k: '#2c1c34', m: '#70747c', r: '#b8908c', o: ['#604c64', '#847084'] }, { s: '#ac98b8', g: '#f4e8fc', b: '#5c5070', k: '#140c1c', m: '#44566c', r: '#74688c', o: ['#342c44', '#504460'] }],
  snow: [{ s: '#d0ecfc', g: '#ffffff', b: '#b8d0f4', k: '#3c5090', m: '#b4dcdc', r: '#a4ccf0', o: ['#b4d0f0', '#dceefa'] }, { s: '#f4a8bc', g: '#ffecc8', b: '#a48cc4', k: '#28245c', m: '#7c8cb4', r: '#d4a0c0', o: ['#7c80bc', '#b498c8'] }, { s: '#7490e8', g: '#ecf0ff', b: '#5470c8', k: '#0c1448', m: '#4c74b8', r: '#4c68b8', o: ['#2c4090', '#4860b8'] }],
  lightning: [{ s: '#ffe4cc', g: '#fffff0', b: '#c0a8c4', k: '#3c2c70', m: '#94cc98', r: '#b4c4e0', c1: '#6c7cc8', c2: '#4c549c', c3: '#98a8e8', c4: '#d0dcff', c5: '#343c7c' }, { s: '#f0c464', g: '#fff4b0', b: '#a8747c', k: '#241838', m: '#607c80', r: '#d8a874', c1: '#a4588c', c2: '#743c74', c3: '#e08894', c4: '#ffd0bc', c5: '#502860' }, { s: '#3c74b4', g: '#dcf0ff', b: '#30508c', k: '#081030', m: '#2c5878', r: '#3464a0', c1: '#584894', c2: '#38306c', c3: '#8068b8', c4: '#b498dc', c5: '#241c48' }],
  storm: [{ s: '#fff090', g: '#ffffd8', b: '#748c8c', k: '#1c3444', m: '#5c9480', r: '#648488', o: ['#385460', '#5c7880'] }, { s: '#ff7c5c', g: '#ffd488', b: '#5c485c', k: '#0c0818', m: '#4c5860', r: '#785464', o: ['#241c38', '#483850'] }, { s: '#a4d8d8', g: '#e8fffc', b: '#3c5464', k: '#02080c', m: '#2c4c54', r: '#3c6070', o: ['#101c28', '#243844'] }] };
/* tables run clear, cloudy, rain, snow, storm, windy, partly, fog, downpour, hail, sleet, lightning */
var GS = [[0.6, 0.95, 0.5], [0.3, 0.9, 0.6], [0.4, 0.9, 0.7], [0.4, 0.9, 0.6], [0.6, 0.95, 0.75], [0.5, 0.95, 0.6], [0.4, 0.95, 0.6], [0.35, 0.8, 0.45], [0.4, 0.85, 0.75], [0.5, 0.95, 0.7], [0.4, 0.85, 0.7], [0.5, 0.95, 0.75]];
var WHL = [0.55, 0.5, 0.9, 0, 1.5, 0.8, 0.55, 0.45, 1.6, 0.8, 0.28, 0.35], MOAT = [0, 0, 1, 0, 3, 0, 0, 0, 4, 1, 0, 0],
  FLOW = [0.5, 0.45, 0.8, 0.3, 1, 0.5, 0.5, 0.4, 1.35, 0.6, 0.4, 0.4],
  WET = { rain: 1, downpour: 1, hail: 1, sleet: 1 }, RB = ['#a48cf0', '#64b0f0', '#6cd0a0', '#fce470', '#ffa858', '#f8687c'];

/* ---- papers: depth, colour, flags (n: thin things without rim and shadow, r: no rim). a sheet and its tones share one depth ---- */
var PAP = {
  nul: [0, '', 'r'], sk0: [0, '', 'n'], sk1: [0.02, '', 'n'], sk2: [0.04, '', 'n'], sk3: [0.06, '', 'n'], cl3: [0.46, '', 'n'], cl1: [0.55, '', 'n'], cl2: [0.62, '', 'n'], th1: [0.6, '', 'n'], th2: [0.6, '', 'n'], th3: [0.6, '', 'n'], th4: [0.6, '', 'n'], th5: [0.6, '', 'n'], ov2: [0.7, '', 'r'], ov1: [0.8, '', 'r'],
  b1: [1, '', ''], b2: [1.3, '', ''], vil: [1.4, '#fff0e4', 'r'], vir: [1.42, '#e07ca0', 'n'], b3: [1.7, '#a8dcb4', 'r'], b3l: [1.7, '#c8ecbc', 'r'], rd1: [1.7, '#f8ecd4', 'n'], rd2: [1.3, '#f0e8dc', 'n'],
  rk: [2.35, '#b0b0d8', ''], rks: [2.35, '#9490c8', 'r'], rkl: [2.35, '#ccc8e8', 'r'], cav: [2.36, '#4c3c84', 'n'],
  cp: [2.6, '#f0dcec', ''], cps: [2.6, '#d0b4dc', 'r'], tw: [2.7, '#fae8f0', ''], tws: [2.7, '#d8bce0', 'r'], twt: [2.75, '#c49cd4', ''], kp: [3, '#fff4e8', ''], kps: [3, '#e8cce0', 'r'], kpt: [3.05, '#d0a4d0', ''],
  rf: [2.85, '#ec5c98', ''], rfd: [2.85, '#bc3c80', 'r'], rfl: [2.85, '#ff98bc', 'r'], rv: [3.1, '#9068dc', ''], rvd: [3.1, '#6c48b4', 'r'], rvl: [3.1, '#b898f8', 'r'], gold: [3.2, '#ffd45c', 'n'],
  win: [3.12, '#7c68b8', 'n'], shu: [3.14, '#8c5890', 'n'], arc: [2.9, '#ecd8ec', ''], ars: [2.9, '#c8a8d4', 'r'], bw: [3.35, '#e4d0ec', ''], bws: [3.35, '#c8b0dc', 'r'],
  r1: [3.65, '#9c9ccc', ''], r1s: [3.65, '#7c7cb8', 'r'], r1l: [3.65, '#c0c0e4', 'r'], g1: [3.65, '#7cc890', 'r'], g1l: [3.65, '#a4e0a4', 'r'], r2: [3.95, '#888cc4', ''], r2s: [3.95, '#686cac', 'r'], r2l: [3.95, '#b0b4dc', 'r'], g2: [3.95, '#6cbc88', 'r'], g2l: [3.95, '#9cdc9c', 'r'],
  f1: [3.7, '#3c9478', 'n'], f1l: [3.7, '#64b88c', 'n'], f1d: [3.7, '#2c7470', 'n'], f2: [4, '#34886c', 'n'], f2l: [4, '#5cb080', 'n'], f2d: [4, '#286868', 'n'],
  bnk: [4, '#84d090', 'r'], bnl: [4, '#ace4a0', 'n'], rod: [4, '#f8e8cc', 'n'], stn: [4, '#d0c0d0', 'n'], rdh: [4.32, '#a87078', 'n'], fw1: [4.31, '#ff88ac', 'n'], fw2: [4.31, '#ffe07c', 'n'], quy: [4.03, '#c8b0d4', ''], brg: [4.15, '#e0985c', ''], brd: [4.15, '#b46c50', 'r'], chn: [5.12, '#6c5c98', 'n'], pst: [4.3, '#584878', 'n'],
  t1: [4.3, '#48ac74', 'n'], t1l: [4.3, '#84d480', 'n'], t1d: [4.3, '#308870', 'n'], trk: [4.28, '#a06c70', 'n'], snb: [4.36, '#ffffff', 'n'], sns: [4.36, '#c4d4f4', 'n'],
  wf1: [4.2, '', 'n'], wf2: [4.2, '', 'n'], wf3: [4.2, '', 'n'], ice1: [4.21, '#f4faff', 'n'], ice2: [4.21, '#c8dcfc', 'n'],
  gh: [5, '#ffe8dc', ''], ghs: [5, '#e4bcd0', 'r'], ght: [5.02, '#cc94bc', ''], grf: [5.05, '#9068dc', ''], grd: [5.05, '#6c48b4', 'r'], grl: [5.05, '#b898f8', 'r'], pas: [3.97, '#6c4c98', 'r'], pl2: [3.97, '#8c68b0', 'n'], por: [4.6, '#54407c', 'n'], bel: [4.6, '#ffc84c', 'n'],
  kw: [5, '#ffe4bc', ''], kws: [5, '#ecbca8', 'r'], kwt: [5.02, '#cc8c94', ''], kr: [5.05, '#a064d0', ''], krs: [5.05, '#7c48ac', 'n'], krt: [5.05, '#cc9cf0', 'n'], chm: [5.04, '#e09090', ''], cht: [5.07, '#b86478', ''], wn2: [5.03, '#7c68b8', 'n'], lmp: [5.08, '#483468', 'n'], lmg: [5.08, '#d8c8e8', 'n'],
  wat: [5.1, '', 'n'], wtf: [5.36, '', 'n'], flm: [5.2, '#c07858', ''], fll: [5.2, '#e8a878', 'n'], whr: [5.3, '#c0644c', ''], whs: [5.29, '#e89c64', 'n'], whp: [5.31, '#8c405c', 'n'], whh: [5.32, '#ffd45c', 'n'],
  bot: [5.6, '#d84868', ''], bob: [5.61, '#fff0dc', 'n'], boi: [5.55, '#8c3058', 'n'], rop: [5.5, '#f0dcc0', 'n'] };
var mats = {}, pal = {}, gl = {}, DEP = {}, GRE = /^(b3l?|g[12]l?|bnk|bnl)$/, TRE = /^(f[12][ld]?|t1[ld]?)$/;
(function () {
  var nm, h, q, f;
  for (nm in PAP) { q = PAP[nm]; f = { g: q[0] < 0.1 ? 1 : q[0] < 0.9 ? 0.12 : 0 }; DEP[nm] = q[0]; if (q[2]) f.nc = f.nr = 1; if (q[2] === 'n') f.ns = 1; mats[nm] = [q[0], '#ffffff', '#ffffff', '#ffffff', f]; }
  mats.b1[4].g = 0.3; mats.b2[4].g = 0.16; mats.wat[4].g = 0.05;
  WXN.forEach(function (wx, n) {
    var P = pal[wx] = {}, dull = [0, 0.1, 0.12, 0.03, 0.26, 0, 0, 0.06, 0.2, 0.04, 0.16, 0.05][n], o, e, ov, c;
    function put(nm, h, c) { (P[nm] || (P[nm] = ['#ffffff', '#ffffff', '#ffffff']))[h] = hx(c); }
    for (h = 0; h < 3; h++) {
      e = SC[wx][h]; ov = e.o || [mix(e.s, e.b, 0.5), mix(e.s, e.b, 0.3)]; o = e.o || n === 7 ? 0 : 1;
      put('nul', h, e.s); put('sk0', h, mix(e.s, e.g, [0.6, 0.62, 0.4][h] * o)); put('sk1', h, mix(e.s, e.g, [0.34, 0.34, 0.22][h] * o)); put('sk2', h, mix(e.s, e.g, [0.14, 0.13, 0.08][h] * o)); put('sk3', h, e.o ? e.s : mix(e.s, e.b, [0.06, 0.14, 0.16][h] * o));
      put('cl1', h, e.c1 || (e.o ? ov[0] : mix(e.s, e.g, 0.5))); put('cl3', h, e.c3 || (e.o ? ov[1] : mix(e.s, e.g, 0.3))); put('cl2', h, e.c2 || (e.o ? mix(ov[0], e.k, 0.15) : mix(e.s, e.b, 0.5)));
      put('ov1', h, ov[0]); put('ov2', h, ov[1]); for (var ti = 1; ti < 6; ti++) put('th' + ti, h, SC.lightning[h]['c' + ti]);
      put('b1', h, mix(e.b, e.s, 0.45)); put('b2', h, mix(e.b, e.m, 0.3));
      put('wat', h, e.r); put('wtf', h, e.r); c = mix(e.r, '#a4d0f4', [0.1, 0.45, 0.15][h]); put('wf1', h, mix(mix(c, e.g, 0.6), '#ffffff', [0.7, 0.35, 0.4][h])); put('wf2', h, mix(mix(c, e.g, [0.45, 0.3, 0.35][h]), '#ffffff', [0.3, 0.06, 0.1][h])); put('wf3', h, mix(mix(c, e.g, [0.12, 0.1, 0.12][h]), e.k, [0, 0.16, 0.1][h]));
      for (nm in PAP) { c = PAP[nm][1]; if (!c) continue; o = mix(c, e.b, n === 7 ? 0.16 : h ? 0.1 : 0.03 + dull * 0.4); if (GRE.test(nm)) o = mix(o, e.m, 0.62); if (TRE.test(nm)) o = mix(o, e.m, 0.3);
        put(nm, h, mix(o, e.k, [dull * 0.7, 0.3, GRE.test(nm) || nm === 'vil' ? 0.36 : TRE.test(nm) ? 0.34 : 0.36][h])); }
    }
    gl[wx] = { x: [SX0 + 0.01, DX0 + 0.01, SX0 + 0.01], y: [SY0 + 0.01, DY0 + 0.01, SY0 + 0.01], r: 92.01, c: [SC[wx][0].g, SC[wx][1].g, SC[wx][2].g], s: GS[n] };
  });
  for (nm in mats) for (h = 0; h < 3; h++) { if (!pal.clear[nm]) throw new Error('no colour ' + nm); mats[nm][h + 1] = pal.clear[nm][h]; }
})();

/* ---- helpers ---- */
function ap(v, t, d) { return v < t ? m_min(t, v + d) : m_max(t, v - d); }
function hour(S, w3) { var h = S.H; return S.H = w3[2] > (h === 2 ? 0.35 : 0.45) ? 2 : w3[0] > (h === 0 ? 0.4 : 0.6) ? 0 : 1; }
function blend(o, c, a) { fb[o] += (c[0] - fb[o]) * a; fb[o + 1] += (c[1] - fb[o + 1]) * a; fb[o + 2] += (c[2] - fb[o + 2]) * a; }
function MIX3(f, S, w3) { var i, h, r = [0.1, 0.1, 0.1], c, s = 1e-7, w; for (i = 0; i < 12; i++) if (S.W[i] > 0.02) for (h = 0; h < 3; h++) { w = S.W[i] * w3[h]; if (w < 0.01) continue; c = f(i, h); r[0] += c[0] * w; r[1] += c[1] * w; r[2] += c[2] * w; s += w; } return [r[0] / s, r[1] / s, r[2] / s]; }
function SCOL(k, S, w3) { return MIX3(function (i, h) { return C(SC[WXN[i]][h][k]); }, S, w3); }
function PCOL(nm, S, w3) { return MIX3(function (i, h) { return C(pal[WXN[i]][nm][h]); }, S, w3); }
/* what rain, hail and snow land on, and what stays dry */
var TOPY = new Float32Array(128), DRY = null;
function TOPS(M) { var x, y, i, d; DRY = new Uint8Array(W * H); for (x = 0; x < 128; x++) { for (y = 0; y < 63; y++) { d = DD[B[pI(x, y)]]; if (d >= 2.3) break; } TOPY[x] = x < 34 ? 50 : x < 50 ? 50 : m_min(y, 58); for (y = 0; y < 64; y++) { i = B[pI(x, y)]; if (i === M.pas || i === M.pl2 || i === M.cav) DRY[y * W + x] = 1; } } }
function PW(p, x) { var i; if (x < p[0][0] || x > p[p.length - 1][0]) return 99; for (i = 1; i < p.length; i++) if (x <= p[i][0]) return p[i - 1][1] + (p[i][1] - p[i - 1][1]) * (x - p[i - 1][0]) / m_max(0.001, p[i][0] - p[i - 1][0]); return 99; }

/* ---- the fixed castle ---- */
var ROOFS = [];
function TOWER(x, w, y0, y1, m, r, rh, ov, slot) { /* round tower lit from the left, with a steep cap whose eaves span the wall; m wall, shade, rim; r roof, dark, light */
  var j, a, b, q = w / 2 + ov, cx = x + (w - 1) / 2, s = m_ceil(w * 0.62), R = [], c; zr(x, y0, w, y1 - y0, m[0]); zr(x + s, y0, w - s, y1 - y0, m[1]); zr(x - 1, y0, w + 2, 2, m[2]);
  for (j = 0; j < rh; j++) { a = m_round(cx - q * m_pow((j + 0.7) / rh, 1.15)); b = m_round(cx + q * m_pow((j + 0.7) / rh, 1.15)); zr(a, y0 - rh + j, b - a + 1, 1, r[0]); if (b - a > 1) { c = m_round(cx + (b - cx) * 0.3); zr(c, y0 - rh + j, m_max(1, b - c + 1), 1, r[1]); if (j % 4 > 1) zr(a + 1, y0 - rh + j, 1, 1, r[2]); } R.push([y0 - rh + j, a, b]); }
  if (slot >= 0) ROOFS[slot] = { r: R, y: y0, cx: cx, h: rh };
}
function CREN(x, w, y, m, st) { for (var i = 0; i < w; i += st) zr(x + i, y, m_min(2, w - i), 2, m); }
/* windows in the order in which they light up: from the mill and the gate up to the highest room */
var WINS = [[111, 38, 3, 3], [118, 38, 3, 3], [70, 34, 2, 3], [102, 35, 2, 3], [76, 30, 2, 3], [67, 32, 2, 3], [81, 30, 2, 3], [102, 28, 2, 3], [76, 23, 2, 4], [67, 25, 2, 3], [81, 23, 2, 4], [89, 24, 2, 3], [94, 21, 1, 2], [89, 17, 2, 3]], NW = WINS.length;
/* the sheets of rock: back crag, upper ledge, lower ledge */
var RK0 = [[62, 64], [63, 51], [65, 44], [69, 39], [75, 36], [92, 36], [97, 35], [100, 37], [106, 41], [111, 47], [115, 64]],
  RK1 = [[60, 64], [61, 53], [63, 47], [67, 45], [73, 42], [80, 41], [90, 42], [91.4, 44], [91.5, 64]], RK1B = [[98, 64], [98.1, 44], [101, 43], [106, 45], [110, 51], [113, 64]],
  RK2 = [[45, 64], [47, 57], [55, 55], [62, 54], [66, 51], [72, 50], [79, 51], [85, 54], [88, 58], [89, 64]], RK2B = [[100, 64], [101, 55], [104, 53], [108, 55], [111, 64]];
function ROCK(p, m, s, l, g, gl_, th, sd) { var x, y, t, u, f; for (x = 0; x < 128; x++) { t = PW(p, x); if (t > 90) continue; t = m_round(t + (hsh(m_floor(x / 2) * 1.3 + sd) > 0.6 ? 1 : 0)); for (y = t; y < 64; y++) { f = (x + (y - 40) * 0.45 + sd * 3 + 1.5 * hsh(m_floor(y / 4) + sd)) / 8.5; u = f - m_floor(f); zs(x, y, g !== undefined && y < t + th ? (hsh(m_floor(x / 3) * 2.1 + sd) > 0.62 ? gl_ : g) : u < 0.18 ? l : u > 0.6 ? s : m); } } }
function BUILD(M) {
  var x, y, i, q; zr(0, 0, W, H, M.sk3);
  zh(function (x) { return 40.6 - 5 * gs(x, 8, 15) - 3 * gs(x, 44, 11) - 3 * gs(x, 122, 22) + 0.5 * m_sin(x * 0.21); }, M.b1);
  zh(function (x) { return 45 - 4 * gs(x, 34, 11) - 2.4 * gs(x, 2, 9) - (hsh(m_floor(x / 3) * 1.7) > 0.55 ? 1 : 0); }, M.b2);
  /* village on the far slope, the road winding down from it */
  [[16, 43, 3, 3], [21, 42, 3, 4], [25, 44, 3, 2]].forEach(function (h) { zr(h[0], h[1], h[2], h[3] + 1, M.vil); zr(h[0] - 1, h[1] - 1, h[2] + 2, 1, M.vir); zr(h[0], h[1] - 2, h[2], 1, M.vir); });
  zh(function (x) { return x < 64 ? 47.6 - 1.6 * gs(x, 20, 12) + 0.6 * m_sin(x * 0.17) : 60; }, M.b3); [[1, 48, 7], [36, 48, 6], [41, 49, 7]].forEach(function (r) { zr(r[0], r[1], r[2], 1, M.b3l); });
  [[27, 46, 3], [29, 47, 5], [24, 48, 8], [18, 49, 8]].forEach(function (r) { zr(r[0], r[1], r[2], 1, M.rd1); });
  /* rock, then the castle from the back to the front */
  ROCK(RK0, M.rk, M.rks, M.rkl, undefined, 0, 0, 1);
  zr(92, 38, 6, 6, M.cav); zr(93, 37, 4, 1, M.cav);
  TOWER(65, 6, 22, 46, [M.tw, M.tws, M.twt], [M.rf, M.rfd, M.rfl], 13, 2, 0);
  TOWER(88, 6, 14, 42, [M.tw, M.tws, M.twt], [M.rf, M.rfd, M.rfl], 13, 1.6, 1);
  TOWER(100, 6, 25, 46, [M.tw, M.tws, M.twt], [M.rf, M.rfd, M.rfl], 13, 1.8, 2);
  /* the turret hangs from the high tower on a stepped corbel */
  zr(93, 20, 3, 6, M.cp); zr(95, 20, 1, 6, M.cps); zr(93, 26, 2, 1, M.cps); zs(93, 27, M.cps); for (i = 0; i < 6; i++) { q = m_round(i * 0.42); zr(94 - q, 14 + i, q * 2 + 1, 1, M.rv); zr(94 + (q ? 1 : 0), 14 + i, m_max(1, q), 1, M.rvd); }
  /* the arch over the gorge */
  zr(93, 30, 8, 2, M.arc); CREN(94, 6, 28, M.arc, 4); zr(94, 32, 1, 2, M.arc); zr(99, 32, 1, 2, M.ars); zs(95, 32, M.arc); zs(98, 32, M.ars); zr(94, 31, 6, 1, M.ars);
  /* keep with its violet roof and a small gable beside it */
  TOWER(74, 11, 20, 44, [M.kp, M.kps, M.kpt], [M.rv, M.rvd, M.rvl], 15, 1.4, 3); for (i = 75; i < 84; i += 3) zr(i, 22, 1, 1, M.kpt); zr(80, 14, 2, 2, M.kp); zr(80, 13, 2, 1, M.rvl);
  zr(69, 33, 5, 9, M.kp); for (i = 0; i < 5; i++) zr(71 - (i >> 1), 28 + i, 1 + 2 * (i >> 1), 1, i < 1 ? M.gold : M.rv); zr(72, 31, 1, 2, M.rvd);
  ROOFS.slice(0, 4).forEach(function (r) { zr(m_floor(r.cx + 0.4), r.r[0][0] - (r.r[0][0] > 2 ? 2 : 1), 1, 2, M.gold); });
  /* the wall steps down to the gate */
  for (x = 62; x < 92; x++) { y = x < 66 ? 41 : x < 73 ? 39 : 37; for (i = y; i < 46; i++) zs(x, i, i === y + 2 ? M.bws : M.bw); if (x % 4 < 2) zr(x, y - 2, 1, 2, M.bw); } for (i = 0; i < 5; i++) zr(74 + i * 4 - (i % 2), 40 + (i % 2) * 2, 2, 1, M.bws);
  WINS.forEach(function (w, i) { zr(w[0], w[1], w[2], w[3], i < 2 ? M.wn2 : M.win); });
  ROCK(RK1, M.r1, M.r1s, M.r1l, M.g1, M.g1l, 2, 2); ROCK(RK1B, M.r1, M.r1s, M.r1l, M.g1, M.g1l, 2, 4); ROCK(RK2, M.r2, M.r2s, M.r2l, M.g2, M.g2l, 2, 3); ROCK(RK2B, M.r2, M.r2s, M.r2l, M.g2, M.g2l, 2, 5);
  /* a stair from the gate up to the wall, a landing for the boat */
  for (i = 0; i < 4; i++) zr(62 + i, 52 - i * 2, 3, 1, M.r1l); zr(68, 57, 6, 1, M.r2l); zr(69, 58, 6, 6, M.r2s);
  /* near bank, its road and quay, the planks of the bridge */
  for (y = 50; y < 64; y++) zr(0, y, m_round(34 - m_pow((y - 50) / 13, 1.4) * 14), 1, M.bnk); zr(0, 50, 34, 2, M.rod); zr(30, 52, 4, 4, M.quy); [[5, 55, 8], [15, 58, 7], [2, 60, 9], [22, 54, 5]].forEach(function (g) { zr(g[0], g[1], g[2], 1, M.bnl); });
  /* flat stones in the road and down to the water */
  [[2, 50, 3], [8, 51, 3], [14, 50, 3], [20, 51, 3], [25, 50, 3], [20, 54, 3], [17, 56, 4], [20, 59, 3]].forEach(function (q) { zr(q[0], q[1], q[2], 1, M.stn); });
  for (x = 33; x < 51; x++) { zs(x, 50, x % 4 === 2 ? M.brd : M.brg); zs(x, 51, M.brd); }
  /* gate tower: passage under a portcullis, bell chamber, violet roof */
  zr(53, 27, 6, 6, M.pl2); zr(53, 38, 6, 13, M.pas); zr(57, 38, 2, 13, M.pl2); for (i = 0; i < 3; i++) zr(53 + i * 2 + (i > 1 ? 1 : 0), 38, 1, 4, M.por); zr(53, 39, 6, 1, M.por);
  for (y = 24; y < 64; y++) for (x = 50; x < 62; x++) { if (x > 52 && x < 59 && (y > 26 && y < 33 && !(y === 27 && (x === 53 || x === 58)) || y > 37 && y < 51 && !(y === 38 && (x === 53 || x === 58)))) continue; zs(x, y, x > 58 ? M.ghs : M.gh); }
  zr(49, 24, 14, 2, M.ght); for (i = 0; i < 6; i++) { q = m_round(1.2 + i * 1.3); zr(56 - q, 18 + i, q * 2, 1, M.grf); zr(57, 18 + i, m_max(1, q - 1), 1, M.grd); if (i % 3 === 1) zs(57 - q, 18 + i, M.grl); } zr(49, 23, 14, 1, M.grd); ROOFS[4] = { r: [[18, 55, 56], [19, 54, 58], [20, 52, 59], [21, 51, 60], [22, 50, 61], [23, 49, 62]], y: 24, cx: 56, h: 6 };
  zr(51, 43, 1, 1, M.ghs); zr(50, 47, 2, 1, M.ghs); zr(50, 53, 3, 1, M.ghs); zr(54, 54, 3, 1, M.ghs); zr(54, 34, 3, 1, M.lmp); zr(54, 35, 3, 2, M.lmg); zr(54, 37, 3, 1, M.lmp);
  /* mill with the kitchen chimney; the trough that feeds the wheel */
  for (y = 35; y < 64; y++) for (x = 107; x < 128; x++) zs(x, y, x === 107 || y === 35 ? M.kwt : y > 50 ? M.kws : M.kw);
  for (i = 0; i < 8; i++) { zr(112 - i, 28 + i, 128 - 112 + i, 1, M.kr); if (i % 3 === 2) for (x = 113 - i; x < 128; x += 4) zr(x, 28 + i, 2, 1, M.krs); } zr(112, 28, 16, 1, M.krt); zr(105, 35, 23, 1, M.krs); ROOFS[5] = { r: [], y: 36, cx: 118, h: 8 }; for (i = 0; i < 8; i++) ROOFS[5].r.push([28 + i, 112 - i, 127]);
  zr(121, 20, 4, 9, M.chm); zr(120, 20, 6, 2, M.cht); WINS.forEach(function (w, i) { if (i < 2) { zr(w[0], w[1], 3, 3, M.wn2); zr(w[0] - 1, w[1] + 3, 5, 1, M.kwt); } });
  zr(97, 43, 14, 1, M.fll); zr(97, 44, 14, 1, M.flm); zr(103, 45, 1, 9, M.flm);
  /* lamp post at the head of the bridge, mooring post */
  zr(29, 42, 1, 8, M.pst); zr(28, 49, 3, 1, M.pst); zr(28, 37, 3, 1, M.lmp); zr(28, 38, 3, 3, M.lmg); zr(28, 41, 3, 1, M.lmp); zr(72, 54, 1, 4, M.pst);
  if (!DRY) TOPS(M);
}

world({
  id: 'castlehill', noBank: true, ownWx: true, ud: 5, name: 'Castle Hill', how: 'A fairy-tale castle of layered paper high on its rock: a waterfall leaps from the gorge under a stone arch, turns the mill wheel and fills the moat below the drawbridge; the windows light up one by one at dusk, snow slides off the rose and violet roofs, and a storm throws waves against the gate',
  mats: mats, pal: pal, gl: gl, sh: [1, 1, 0.7], rc: '#fff4f8',
  build: BUILD,
  init: function (S) {
    var k = S.k0, h = k.el < -0.08 ? 2 : k.el < 0.42 ? 1 : 0, w = S.wi, i, r; S.H = h; S.bg = 1e9;
    ['rn', 'fk2', 'hs', 'sp2', 'Ld', 'Gd', 'P', 'G', 'rg', 'hp', 'lf2', 'wl', 'rs'].forEach(function (q) { S[q] = []; });
    for (i = 0; i < 12; i++) { r = i === w ? 1 - E7 : E7; S.Ld.push(r); S.Gd.push(r); S.P.push(r); S.G.push(r); }
    S.wd = E7; S.sno = E7; S.lf = E7 - E7; S.lfi = 0; S.lft = 2.2; S.fsh = E7; S.rbt = -1 - E7; S.rbv = E7; S.wet = false; S.dsc = [SX0 + E7, SY0 + E7, 1 - E7, 70 + E7, 1 - E7]; S.rnf = S.snf = S.hlf = E7; S.sn_ = (w === 3 ? 1 : 0) + E7;
    S.wa = E7; S.wv_ = WHL[w] + E7; S.mo = MOAT[w] + E7; S.fl = FLOW[w] + E7; S.bl_ = E7; S.sht = (w === 4 ? 1 : 0) + E7; S.sg = E7; S.wx_ = 200 + E7; S.wam = E7; S.lamp = LAMPT(w, h) + E7; S.tl = (h ? 1 : 0) + E7; S.gst = E7;
    for (i = 0; i < NW; i++) S.wl.push(WINT(i, w, h, 0) + E7); for (i = 0; i < 6; i++) S.rs.push({ t: 5.2 * [0, 2, 4, 1, 3, 5][i] + 5 + E7, s: -1 - E7, c: 1 - E7 });
    for (i = 0; i < 110; i++) S.rn.push({ x: rR(-20, 130), y: rR(-6, 64), on: false, d: i % 3, s: rR(0.85, 1.15) }); for (i = 0; i < 64; i++) S.fk2.push({ x: rR(-6, 130), y: rR(-4, 56), on: w === 3 || w === 10 && i % 3 === 0, d: rU(), ph: rR(0, 6) }); for (i = 0; i < 24; i++) S.hs.push({ x: rR(2, 126), y: rR(-60, 30), v: 74.001, vx: 1.001, b: 0, on: w === 9, w: E7 });
    r = rng(23); for (i = 0; i < 110; i++) S.hp.push([m_floor(r() * 126), r(), r()]);
  },
  dyn: function (k, S, M) { CASTLE(k, S, M); },
  post: function (k, S, M) { POST(k, S, M); },
  ev: [{ id: 'shootingstar', mean: 500, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var p = e.p, a = env(p, 0.2, 0.6), i; for (i = 0; i < 12; i++) pd(52 - p * 34 + i, 10 + p * 9 - i * 0.35, 0.3, '#ffffff', a * (1 - i / 12)); } }]
});

/* ---- water, fall, wheel ---- */
function GU(S, x) { var u = m_sin(x * 0.045 - S.T * 1.05) + 0.5 * m_sin(x * 0.02 - S.T * 0.47); return clamp(u * 0.75, 0, 1); } /* gusts run from left to right */
/* on still days a single breath of wind crosses from the left every 18 s: grass, reeds, poplars and river answer in turn */
function BRZ(S, x) { var u = (x - S.bx) / 9; return S.bz * m_exp(-u * u); }
function WORKS(S, dt) {
  S.bz = S.P[0] + 0.7 * S.P[1] + 0.6 * S.P[6]; S.bx = ((S.T * 14 + 215) % 252) - 24;
  var w = WHL[S.wi], m = MOAT[S.wi], u = (S.T + 12.5) % 17, a; S.wv_ += clamp(w - S.wv_, -dt * 0.12, dt * 0.12); if (S.wv_ < 0.004 && w === 0) S.wv_ = 0; S.mo += clamp(m - S.mo, -dt * 0.22, dt * 0.3); S.fl += clamp(FLOW[S.wi] - S.fl, -dt * 0.07, dt * 0.07);
  a = (1 - S.G[3]) * (1 - 0.5 * S.P[10]); S.sg = smooth01(u, 0, 1.4) * (1 - smooth01(u, 2.8, 5.5)) * a; S.wx_ = 88 - (u - 1.6) * 10; S.wam = smooth01(u, 1.4, 2.2) * (1 - smooth01(u, 6, 7.4)) * a;
  S.wa = (S.wa + S.wv_ * (1 + 0.8 * S.sg) * dt) % TAU; S.sht = ap(S.sht, S.wi === 4 ? 1 : 0, dt / 3); S.bl_ += dt; S.gst = S.P[5] + 1.25 * S.P[4] + 0.22 * S.P[6] + 0.1;
}
function lvl(S) { return m_round(58 - S.mo); }
var WVY = new Float32Array(128);
function SAW(u) { u = u - m_floor(u); return u < 0.72 ? m_pow(u / 0.72, 1.7) : 1 - (u - 0.72) / 0.28; }
function WATER(S, M) { /* the moat: a far edge in the gap under the bridge, the near sheet along the rock */
  var x, y, y0 = 58 - S.mo, am = 2.2 * S.P[4] + 1.1 * S.P[5] + 0.7 * S.P[8], b, d = DD[M.wat], i, T = S.T, u;
  for (x = 0; x < 128; x++) { b = y0 + 0.35 * m_sin(x * 0.33 + T * 0.9) - (am > 0.05 ? am * SAW((x - T * 7.5) / 19 + 0.18 * m_sin(x * 0.05)) - am * 0.35 : 0); if (S.wam > 0.01) { u = (x - S.wx_) / 3.6; b -= 1.7 * S.wam * m_exp(-u * u); } if (x < 50) b -= 3.4 - 0.5 * S.P[4]; WVY[x] = b; y = m_round(b); if (x < 34) y = m_max(y, m_ceil(51 + 13 * m_pow(clamp((34 - x) / 14, 0, 1), 0.72) - S.mo * 0.35)); if (x < 21 - S.mo) y = 64; for (; y < 64; y++) { i = pI(x, y); if (DD[B[i]] <= d) B[i] = M.wat; } }
}
function WHEEL(S, M) {
  var i, a, s, c, x, y, d, j; if (!RING.length) for (y = -9; y <= 9; y++) for (x = -9; x <= 9; x++) { d = m_sqrt(x * x + y * y); if (d < HR + 0.2 && d > HR - 1.7) RING.push(x, y); }
  for (i = 0; i < 4; i++) { a = S.wa + i * PI / 4; s = m_sin(a); c = m_cos(a); zl(HX - s * 6, HY - c * 6, HX + s * 6, HY + c * 6, M.whs, 1); }
  for (i = 0; i < RING.length; i += 2) zs(HX + RING[i], HY + RING[i + 1], M.whr);
  for (i = 0; i < 12; i++) { a = S.wa + i * PI / 6; s = m_sin(a); c = m_cos(a); x = m_round(HX + s * 8.6 - 0.5); y = m_round(HY + c * 8.6 - 0.5); zr(x, y, 2, 2, M.whp); zs(m_round(HX + s * 7), m_round(HY + c * 7), M.whs); }
  zr(HX - 1, HY - 1, 3, 3, M.whh); zs(HX, HY, M.whp); for (x = HX - 10; x < HX + 11; x++) for (j = m_round(WVY[x]) + 1; j < 64; j++) zs(x, j, M.wtf);
}
var RING = [];
/* the fall: a narrow leap to a ledge, then a wider one into the river; torn on both sides, blown over by the wind, frozen from the sides inwards */
var FC = 95, FL1 = 47;
function FCOL(S, y) { return FC + (y > FL1 ? (y - FL1) * 0.12 : 0) + S.bw_ * m_pow((y - 39) / 18, 1.6); }
function FALLS(S, M) {
  var y, x, w, c, v, t, h, T = S.T, y1 = lvl(S) + 1, fl = S.fl + 0.8 * S.sg, ic = S.G[3], low, l, u; S.bw_ = S.gst * (0.5 + 2.6 * GU(S, 95)) * (1 - ic);
  for (y = 40; y < y1; y++) { low = y >= FL1; w = 1.9 + fl * 1.2 + m_max(0, y - 43) * (0.1 + 0.05 * fl); c = FCOL(S, y);
    for (x = m_floor(c - w - 1); x <= c + w + 1; x++) { u = m_abs(x - c); if (x < 91 || x > 100) continue; v = y - T * (low ? 24 : 19) + hsh(x * 7.3) * 23; t = m_floor(v / 4); h = hsh(t * 3.17 + x * 1.9); if (u > w - 0.9 && h < 0.45 || u > w) continue;
      if (ic > 0.02 && u > w * (1 - 0.72 * ic)) { h = hsh(x * 2.7 + m_floor(y / 5)); if (u > w - 0.8 && y > 44 && h > 0.5) continue; zs(x, y, h > 0.45 ? M.ice1 : M.ice2); } else zs(x, y, h > 0.6 ? M.wf1 : h > 0.24 ? M.wf2 : M.wf3); } }
}
function CHAINS(S, M) { /* two chains carry the bridge; they sag and swing in the wind */
  var i, u, s, n, a; for (n = 0; n < 2; n++) { a = 1 + 0.5 * m_sin(S.T * 1.1 + n) * (0.3 + S.gst) + 1.3 * S.gst * GU(S, 44); for (i = 0; i <= 18; i++) { u = i / 18; s = 4 * u * (1 - u) * a; zs(m_round(49 - (n ? 7.5 : 13) * u), m_round((n ? 33 : 32) + (49 - (n ? 33 : 32)) * u + s), M.chn); } } zr(49, 32, 1, 2, M.chn); }
function BELL(S, M) { /* hangs still; the wind of a storm swings it, in three drawn positions */
  var r = 0.9 * S.P[5] + S.P[4], u = m_sin(S.bl_ * 2.5) * r, q = u > 0.45 ? 1 : u < -0.45 ? -1 : 0; zr(55, 27, 2, 1, M.chn);
  if (!q) { zr(55, 28, 2, 1, M.bel); zr(54, 29, 4, 2, M.bel); zr(53, 31, 6, 1, M.bel); zr(55, 32, 2, 1, M.chn); }
  else { zs(q > 0 ? 55 : 56, 28, M.bel); zr(q > 0 ? 55 : 54, 28, 3, 1, M.bel); zr(q > 0 ? 55 : 53, 29, 4, 1, M.bel); zr(q > 0 ? 56 : 53, 30, 3, 1, M.bel); zr(q > 0 ? 54 : 57, 30, 2, 1, M.bel); zr(q > 0 ? 54 : 56, 31, 3, 1, M.bel); zs(q > 0 ? 54 : 57, 32, M.chn); } }
function BOAT(S, M) { /* moored under the rock: rocks on every swell, its rope slack and taut */
  var x, y, r = m_sin(S.T * 0.8), t; x = m_round(80 + 0.8 * m_sin(S.T * 0.37)); y = m_round(WVY[x] + 1.2 - 0.3 * S.P[4] + 0.3 * r); t = WVY[x - 6] - WVY[x + 6] > 1.1 ? 1 : WVY[x - 6] - WVY[x + 6] < -1.1 ? -1 : 0;
  zr(x - 7, y - 1 - t, 7, 1, M.bob); zr(x, y - 1 + t, 8, 1, M.bob); zs(x + 7, y - 2 + t, M.bob); zs(x - 7, y - 2 - t, M.bob); zr(x - 6, y, 13, 1, M.bot); zr(x - 5, y + 1, 11, 1, M.bot); zr(x - 3, y + 2, 7, 1, M.boi); zl(72, 55, x - 7, y - 2 - t, M.rop); }

/* ---- trees: cut leaf shapes that bend with the gusts and carry the snow. x, foot, height, half width, papers, kind (0 poplar, 1 fir) ---- */
var TREES = [[5, 50, 16, 3.1, 't1', 0], [12, 50, 11, 2.5, 't1', 0], [70, 43, 8, 2.6, 'f1', 1], [64.5, 53, 8, 2.8, 'f2', 1], [77, 51, 7, 2.6, 'f2', 1], [105, 45, 9, 2.6, 'f1', 1]];
function TREE(S, M, p, n) {
  var h = p[2], j, y, u, w, x, a, b, c, m = M[p[4]], l = M[p[4] + 'l'], d = M[p[4] + 'd'], bd = S.gst * (0.4 + 2.7 * GU(S, p[0])) * h / 13 + 2.6 * BRZ(S, p[0]) * h / 13 + 0.35 * m_sin(S.T * 1.1 + n * 1.7) * h / 13, f = p[5], e, sn = S.sn_ * 1.2 + 0.3 * S.G[10];
  if (!f) zr(m_round(p[0]), p[1] - 2, 1, 2, M.trk);
  for (j = f ? 0 : 1; j < h; j++) { y = p[1] - 1 - j; u = j / (h - 1); x = p[0] + bd * u * u; w = f ? p[3] * (1 - u) * (0.72 + 0.5 * (1 - (j % 3) / 2)) + 0.3 : p[3] * m_pow(m_sin(PI * m_min(1, (1 - u) * 0.86 + 0.1)), 0.7) * (0.86 + 0.3 * hsh(j * 2.3 + n)); a = m_round(x - w); b = m_round(x + w); c = m_round(x + w * 0.35);
    for (e = a; e <= b; e++) zs(e, y, sn > 0.15 && (f ? j % 3 < 2 && hsh(j * 1.7 + n) < sn : hsh(m_floor((j + 1) / 3) * 3.1 + n * 1.7) < sn * 0.42) && e <= c && e > a - (f ? 1 : 0) && e < a + 1 + 2.4 * sn ? (f || e > a + 1 ? M.snb : M.sns) : e < x - w * 0.25 ? l : e > c ? d : m); }
}

/* the near bank: long grass and flowers beside the road, reeds at the water. reeds: x, foot, height */
var REED = [[23, 62, 8], [25, 61, 10], [27, 60, 8], [28, 58, 7], [24, 62, 6]], FLW = [[2, 52], [7, 53], [10, 52], [15, 53], [18, 52], [26, 53]];
function BANK(S, M) {
  var x, i, h, w, p, j, n, u, sn = S.sn_; for (x = 0; x < 29; x++) { if (hsh(x * 1.9) < 0.2 || sn > 0.35 + 0.55 * hsh(x * 2.9) || x > 18 && x < 23) continue; h = 1 + m_floor(hsh(x * 4.7) * 3 * (1 - 0.6 * sn)); w = S.gst * (0.3 + 1.6 * GU(S, x)) + 1.9 * BRZ(S, x) + 0.4 * m_sin(S.T * 1.3 + x * 0.5); for (j = 0; j < h; j++) zs(m_round(x + w * j / 3), 54 - j, j === h - 1 ? M.t1l : M.t1); }
  for (i = 0; i < 6; i++) { p = FLW[i]; if (sn > 0.25 + 0.1 * i) continue; w = m_round(0.6 * S.gst * GU(S, p[0]) + 1.2 * BRZ(S, p[0])); zr(p[0] + w, p[1], 2, 1, i % 2 ? M.fw2 : M.fw1); zs(p[0], p[1] + 1, M.t1d); }
  for (i = 0; i < 5; i++) { p = REED[i]; n = p[2]; w = S.gst * (0.4 + 2.2 * GU(S, p[0])) + 2.6 * BRZ(S, p[0]) + 0.5 * m_sin(S.T * 0.9 + i * 1.3); for (j = 0; j < n; j++) { u = j / n; zs(m_round(p[0] + w * u * u), p[1] - j, i > 3 ? M.t1l : j > n - 4 ? M.rdh : i % 2 ? M.t1 : M.t1d); } if (sn > 0.5 && i < 4) zs(m_round(p[0] + w), p[1] - n, M.snb); }
}

/* ---- sky: four wide sheets of paper, palest over the hills ---- */
var OVC = { 3: [[31, 30, 24, 17, 12, 0.8], [13, 9, 7, 8, 12, 0.5]], 1: [[33, 32, 25, 22, 24, 0.5], [12, 15, 18, 13, 9, 0.5]], 2: [[34, 36, 31, 27, 29, 0.6], [25, 17, 12, 16, 22, 0.6]], 8: [[37, 34, 36, 35, 32, 0.7], [18, 24, 28, 23, 16, 0.8]], 9: [[17, 31, 37, 36, 33, 0.9], [2, 14, 24, 28, 23, 0.7]], 10: [[36, 33, 28, 31, 34, 1.5], [22, 24, 17, 12, 18, 1.2]], 4: [[30, 35, 39, 40, 37, 2], [14, 27, 35, 33, 25, 1.6]] };
function SKYB(S, M) { if (S.W[0] + S.W[5] + S.W[6] + S.W[7] + S.W[11] < 0.01) return; var x, y, T = S.T, i, a, b, c, s3 = M.sk3, m0 = M.sk0, m1 = M.sk1, m2 = M.sk2;
  for (x = 0; x < W; x++) { a = m_round(12 + x * 0.05 + 2.6 * m_sin(x * 0.034 + T * 0.05) + 0.8 * torn(x * 0.16 + T * 0.25)); b = m_round(23 - x * 0.035 + 2.4 * m_sin(x * 0.041 - T * 0.04 + 2) + 0.8 * torn(x * 0.19 + 60 - T * 0.2)); c = m_round(33 + 1.8 * m_sin(x * 0.05 + T * 0.03 + 4) + 0.7 * torn(x * 0.22 + 120)); for (y = a; y < 47; y++) { i = pI(x, y); if (B[i] === s3) B[i] = y < b ? m2 : y < c ? m1 : m0; } } }
/* fair-weather clouds: [weather, x, base, drift, comes from, back, front, belly]; a sheet is [dx, dy, steps] */
var CLOUDS = [
  [6, 3, 32, 4, -1, [3, -1, [[4, 2], [5, 6], [3, 9], [6, 11], [4, 8], [5, 5], [4, 2]]], [0, 0, [[5, 2], [4, 4], [6, 7], [5, 5], [7, 6], [6, 3], [5, 1]]], [4, 0, [[7, 1], [9, 2], [12, 1]]]],
  [6, 36, 17, 5, -1, [2, -1, [[3, 2], [4, 4], [5, 6], [3, 4], [4, 2]]], [0, 0, [[4, 1], [5, 3], [4, 4], [5, 2], [5, 1]]], [3, 0, [[5, 1], [7, 1], [6, 1]]]],
  [6, 104, 27, 3, 1, [2, -1, [[4, 3], [4, 7], [6, 9], [4, 6], [5, 3]]], [0, 0, [[5, 2], [6, 4], [5, 6], [6, 4], [4, 2]]], [3, 0, [[6, 1], [8, 2], [7, 1]]]],
  [5, 2, 13, 7, -1, [16, -2, [[8, 1], [5, 2], [4, 4], [2, 2]]], [0, 0, [[14, 1], [9, 2], [7, 3], [4, 2]]], [14, 0, [[8, 1], [8, 1], [3, 1]]]],
  [5, 14, 35, 6, 1, [10, -1, [[6, 2], [4, 4], [5, 3], [2, 1]]], [0, 0, [[10, 1], [6, 3], [5, 2], [6, 1]]], [7, 0, [[7, 1], [9, 1]]]]];
function SKY(S, M, Q, T) { var n, d, u, x, q = 2;
  for (n = 0; n < 5; n++) { d = CLOUDS[n]; u = S.P[d[0]]; if (u < 0.005) continue; x = m_round(d[1] + d[3] * m_sin(T * 0.12 + n * 2) + (1 - u) * 80 * d[4]); TEAR(x + d[5][0], d[2] + d[5][1], d[5][2], n * 7 + 1, M.cl3, q); TEAR(x + d[6][0], d[2] + d[6][1], d[6][2], n * 7 + 3, M.cl1, q); TEAR(x + d[7][0], d[2] + d[7][1], d[7][2], n * 7 + 5, M.cl2, q); }
  OVER(S, T, M); }

/* ---- everything that moves, stamped in paper ---- */
var EDGE_ = null, LGE = [[0.7, 0.5], [0.3, 0.25], [0.3, 0.25], [0.5, 0.5], [0.45, 0.4], [0.65, 0.5], [0.65, 0.45], [0.3, 0.2], [0.3, 0.25], [0.6, 0.4], [0.3, 0.25], [0.7, 0.55]];
function CASTLE(k, S, M) {
  var Q = S.W, w3 = k.w3, dt = k.dt, pg = S.wi, i, q, c, u, h, y; EDGE_ = EDGE; EDGE = LGE; hour(S, w3);
  for (i = 0; i < 12; i++) { q = i === pg ? 1 : 0; S.Ld[i] += clamp(q - S.Ld[i], -dt / 12, dt / 12); S.P[i] = smooth01(S.Ld[i], 0.28, 1); S.Gd[i] += clamp(q - S.Gd[i], -dt / 18, dt / 18); S.G[i] = smooth01(S.Gd[i], 0.3, 1); }
  S.sno = S.G[3] + 0.5 * S.G[10]; S.sn_ = ap(S.sn_, S.G[3], dt); k.sa = 0.001; S.wd = clamp((k.wf - 0.32) * 2.6, 0, 1); WORKS(S, dt);
  /* the sun slips behind the hills under cloud, the moon behind the deck */
  c = S.P; u = c[1] + c[2] + c[8] + c[9] + c[10] + c[4] + c[3]; h = smooth01(u, 0.2, 0.9); q = smooth01(u + c[7] + c[11] * 0.6, 0.05, 0.8); S.dsc[4] = 1 - q;
  S.dsc[0] = SX0 + (DX0 - SX0) * w3[1] - 7 * c[11] * (1 - w3[1]); S.mx_ = SX0 - 7 * c[11]; y = SY0 * w3[0] + DY0 * w3[1] + 70 * w3[2]; S.dsc[1] = y + (h * 24 + c[11] * 9) * w3[1] - h * 6 * w3[0]; S.dsc[2] = (1 - smooth01(c[7], 0.05, 0.8)) * (1 - smooth01(u, 0.9, 1)); S.dsc[3] = SY0 + 46 * (1 - smooth01(w3[2], 0.45, 1)) - h * 6 * w3[2];
  SKYB(S, M); if (!W3.strip) SKY(S, M, Q, S.T);
  WATER(S, M); FALLS(S, M); CHAINS(S, M); BELL(S, M); for (i = 0; i < TREES.length; i++) TREE(S, M, TREES[i], i); BANK(S, M); WHEEL(S, M); BOAT(S, M); if (S.sht > 0.02) SHUTTERS(S, M);
}
function SHUTTERS(S, M) { for (var i = 2; i < NW; i++) if (i % 3) { var w = WINS[i], h = m_round(w[3] * clamp(S.sht * 2 - i / NW, 0, 1)); if (h) zr(w[0], w[1], w[2], h, M.shu); } }

/* ---- light and weather ---- */
var SKYM = null, CAP = null, LITC = null, PER = null, GND = null, LMX = null, FGA = new Float32Array(256), FGS = new Float32Array(128);
var ICE = [240, 246, 255], TW1 = [255, 226, 130], WHT = [255, 255, 255], STC = [236, 240, 255], NSL = [24, 28, 76];
/* how each paper takes fog (1: a wall, thinning with height), lamp light and snow */
var FOGA = { b1: 0.95, b2: 0.95, vil: 0.9, vir: 0.9, b3: 0.8, b3l: 0.8, rd1: 0.8, rd2: 0.9, bnk: 0.55, bnl: 0.55, rod: 0.5, stn: 0.5, rdh: 0.3, fw1: 0.4, fw2: 0.4, quy: 0.5, brg: 0.35, brd: 0.35, chn: 0.3, pst: 0.25, t1: 0.42, t1l: 0.42, t1d: 0.42, trk: 0.42, wat: 0.4, wtf: 0.4, flm: 0.6, fll: 0.6, whr: 0.5, whs: 0.55, whp: 0.5, whh: 0.5, bot: 0.12, bob: 0.12, boi: 0.12, rop: 0.2, lmp: 0.3, lmg: 0.3, wf1: 0.4, wf2: 0.5, wf3: 0.6 }, WALL = null;
function TABLES(M) {
  var q, x, y, c, i, d; SKYM = new Uint8Array(256); CAP = new Uint8Array(256); GND = new Uint8Array(256); PER = new Uint8Array(256); WALL = new Uint8Array(256); LITC = new Float32Array(768); ['nul', 'sk0', 'sk1', 'sk2', 'sk3'].forEach(function (n) { SKYM[M[n]] = 1; });
  ['bnk', 'bnl', 'rod', 'stn'].forEach(function (n) { GND[M[n]] = 1; }); ['b3', 'b3l', 'rd1', 'g1', 'g1l', 'g2', 'g2l'].forEach(function (n) { GND[M[n]] = 2; }); GND[M.vir] = 3; GND[M.b2] = GND[M.b1] = GND[M.rd2] = 4;
  for (q in M) if (PAP[q]) { d = DEP[q]; FGA[M[q]] = d < 0.4 ? 0 : FOGA[q] || 1; WALL[M[q]] = d > 2.3 && !FOGA[q] ? 1 : 0; CAP[M[q]] = /^(twt|gh|ght|bw|kpt|arc|brg|cht|flm|fll|lmp|bob|whr|r[12k][sl]?|quy)$/.test(q) ? 1 : 0; c = C(PAP[q][1] || '#808080'); LITC[M[q] * 3] = m_min(255, c[0] * 1.02 + 8); LITC[M[q] * 3 + 1] = c[1] * 0.88; LITC[M[q] * 3 + 2] = c[2] * 0.7;
    PER[M[q]] = GRE.test(q) || /^(r[12k][sl]?|f[12].?|t1.?|cav)$/.test(q) ? 3 : d >= 4.2 && !/^(wat|wtf|wf.|ice.)$/.test(q) ? 1 : d >= 2.3 && !/^(wat|wtf|wf.|ice.)$/.test(q) ? 2 : 0; }
  LMX = new Float32Array(W * 64); for (y = 0; y < 64; y++) for (x = 0; x < W; x++) { i = y * W + x; d = clamp(1.1 - m_sqrt((x - 55.5) * (x - 55.5) + (y - 38) * (y - 38)) / 22, 0, 1); d = m_max(d, clamp(1.05 - m_sqrt((x - 116) * (x - 116) * 0.8 + (y - 41) * (y - 41)) / 26, 0, 1)); d = m_max(d, 0.7 * clamp(1.5 - m_sqrt((x - 82) * (x - 82) * 0.6 + (y - 29) * (y - 29)) / 24, 0, 1)); LMX[i] = d; }
}
function L_IN(w, l0) { if (w < 0.02) return; for (var y = 2; y < 60; y++) L_INR(y, w, l0); }
function L_INR(y, w, l0) { var x, o, q, a, i, z; for (x = 46, i = y * W + 46, o = i * 3, q = pI(0, y); x < W; x++, i++, o += 3) { z = PER[B[q + x]]; if (!z) continue; a = l0[i] * w; if (a < 0.02) continue; L_PX(o, B[q + x] * 3, z === 1 ? m_min(0.9, a * 1.1) : z === 3 ? a * 0.5 : a); } }
function L_PX(o, q, a) { fb[o] += (LITC[q] - fb[o]) * a; fb[o + 1] += (LITC[q + 1] - fb[o + 1]) * a; fb[o + 2] += (LITC[q + 2] - fb[o + 2]) * a; }
function L_CAP(c, u) { var x, y, i, q, d, a; for (y = 1, i = pI(0, 1); y < 63; y++, i += ST - W) for (x = 0; x < W; x++, i++) { q = B[i]; if (!CAP[q] || DRY[y * W + x]) continue; d = DD[q]; a = DD[B[i - ST]] < d - 0.02 ? 0.96 : DD[B[i - 2 * ST]] < d - 0.02 ? 0.7 : 0; if (a) blend((y * W + x) * 3, c, a * u); } }
function L_SNOWG(c, c2, u) { var x, y, i, g; for (y = 34, i = pI(0, 34); y < 64; y++, i += ST - W) for (x = 0; x < W; x++, i++) { g = GND[B[i]]; if (!g) continue; blend((y * W + x) * 3, g === 2 && (x + y * 2) % 19 < 5 || g === 1 && y > 56 ? c2 : c, (g === 4 ? 0.5 : 0.93) * u); } }
function L_RIM(c, u) { /* light from the left finds every edge that faces it */ var x, y, i, d; for (y = 1; y < 60; y++) for (x = 1, i = pI(1, y); x < 127; x++, i++) { d = DD[B[i]]; if (d < 2.3 || d > 5.09 && d < 5.2) continue; if (DD[B[i - 1]] < d - 0.25 || DD[B[i - ST]] < d - 0.4) blend((y * W + x) * 3, c, u * (d > 4.26 && d < 4.9 ? 0.45 : 0.8)); } }
var SHT = new Float32Array(760);
function TEAR(x0, by, L, sd, m, g) { /* one torn sheet of paper: steps of [width, height] over an uneven base */ var i, j, x = 0, h = 0, t, b; for (i = 0; i < L.length; i++) for (j = 0; j < L[i][0]; j++, x++) { t = L[i][1]; h = x ? h + clamp(t - h, -g, g) : t; b = by - m_floor(hsh(m_floor(x / 4) * 5.1 + sd) * 1.8); t = m_round(h + (hsh(m_floor(x / 2) * 3.7 + sd) > 0.6 ? 1 : 0)); if (t > 0) zr(x0 + x, by - t, 1, m_max(1, b - by + t), m); } }
function OVER(S, T, M) { var l, i, j, w, a, x, y, b, v, m, d, u, hi; for (l = 0; l < 2; l++) { a = OVP[l]; for (j = 0; j < 6; j++) a[j] = 0; for (i = 0; i < 12; i++) { w = OVC[i] ? OVC[i][l] : OV0; for (j = 0; j < 6; j++) a[j] += S.W[i] * w[j]; } hi = m_max(a[0], a[1], a[2], a[3], a[4]); if (hi < -6) continue; m = l ? M.ov1 : M.ov2; d = DD[m]; for (x = 0; x < W; x++) { v = x + T * (l ? 1.6 : 1) + l * 70; j = x >> 5; u = (x - j * 32) / 32; u = u * u * (3 - 2 * u); b = m_round(a[j] + (a[j + 1] - a[j]) * u + a[5] * (torn(v * 0.42) + 0.5 * torn(v * 0.17 + 40))); if (b > 45) b = 45; for (y = 0; y < b; y++) { i = pI(x, y); if (DD[B[i]] <= d) B[i] = m; } } } }
function L_SHADE(S, a) { /* cloud shadows sail over river, green and rides */ var x, y, o, q; for (x = 0; x < 760; x++) SHT[x] = 1 - a * (1 - smooth01(m_sin((x / 5 - 10 - S.T * 9) * TAU / 104), -0.25, 0.3)); for (y = 10; y < 64; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { if (DD[B[pI(x, y)]] < 0.95) continue; q = SHT[5 * x + 60 - 2 * (y - 40)]; fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= q * 0.7 + 0.3; } }
function L_LOW(c, a, x0, y0, rx, ry) { var x, y, u, o; for (y = 4; y < 47; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { if (DD[B[pI(x, y)]] > 0.3) continue; u = 1 - m_sqrt((x - x0) * (x - x0) / (rx * rx) + (y - y0) * (y - y0) / (ry * ry)); if (u > 0) blend(o, c, a * m_min(1, u * 1.4)); } }
function L_DISC(cx, cy, R, c, h, a) { var x, y, d, o, q; cx = m_round(cx); cy = m_round(cy); if (a < 0.02) return; for (y = m_max(0, cy - 10); y <= cy + 10 && y < 48; y++) for (x = m_max(0, cx - 10); x <= m_min(127, cx + 10); x++) { d = m_sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)); if (d > R + 3 || !SKYM[B[pI(x, y)]]) continue; o = (y * W + x) * 3; if (d <= R + 0.3) blend(o, c, a); else if (d <= R + 1.8) blend(o, h, a * 0.7); else { q = 1 - 0.1 * a * S_DAY; fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= q * 0.6 + 0.4; } } }
function L_PATCH(cx, cy, c, a) { var x, y, u; for (y = 0; y < 46; y++) for (x = m_ceil(cx - 26); x < cx + 26; x++) { u = 1 - ((x - cx) * (x - cx) + (y - cy) * (y - cy) * 1.6) / 640; if (u > 0 && SKYM[B[pI(x, y)]]) blend((y * W + x) * 3, c, a * u * u); } }
function L_BOW(v) { var x, y, u; for (y = 3; y < 47; y++) for (x = 44; x < 128; x++) { u = m_sqrt((x - 98) * (x - 98) + (y - 60) * (y - 60)) - 45; if (u >= 0 && u < 7.5) pd2(x, y, 1.35, RBC[m_floor(u / 1.25)], v * 0.6); } }
function RAINBOW(S, w3, dt) { var P = S.P, q, wi = S.wi, ok = wi === 0 || wi === 6; if (WET[WXN[wi]]) { if (P[wi] > 0.5) S.wet = true; } else if (S.wet && P[2] + P[8] + P[9] + P[10] < 0.15) { S.wet = false; if (w3[0] > 0.8 && ok && S.rbt < 0) S.rbt = 0; } if (S.rbt >= 0) { S.rbt += dt; q = !ok || w3[0] < 0.7; if (q) S.rbv = m_max(0, S.rbv - dt * 0.2); else S.rbv = m_min(S.rbv + dt * 0.18, smooth01(S.rbt, 0, 6) * (1 - smooth01(S.rbt, 80, 90))); if (S.rbt > 91 || q && S.rbv <= 0) { S.rbt = -1; S.rbv = 0; } else L_BOW(S.rbv); } }
function gpx(x, y, c, a) { x = m_floor(x); y = m_floor(y); if (x < 0 || y < 0 || x > 127 || y > 63) return; if (GND[B[pI(x, y)]] === 1) blend((y * W + x) * 3, c, a); }
function RIVA(yy, u) { var o, p = m_max(1, yy - 3) * W * 3, q = m_max(1, yy) * W * 3, r = m_max(1, yy + 3) * W * 3, e, f, g; for (o = 0; o < W * 3; o++) { e = fb[p + o]; f = fb[q + o]; g = fb[r + o]; RRW[o] = (e + f + g) / 3 * (1 - u) + m_max(e, f, g) * u; } }
function RIVB(j) { var x, c = 1e-7, n; for (x = 0; x < 3; x++) c += RRW[x * 3 + j]; for (x = 0; x < W; x++) { if (x + 3 < W) c += RRW[(x + 3) * 3 + j]; if (x > 3) c -= RRW[(x - 4) * 3 + j]; n = m_min(W - 1, x + 3) - m_max(0, x - 3) + 1; RSM[x * 3 + j] = c / n; } }
function rpx(S, x, y, c, a) { x = m_floor(x); y = m_floor(y); if (x < 0 || y < 0 || x > 127 || y > 63) return; var b = B[pI(x, y)]; if (b !== S.M.wat && b !== S.M.wtf) y = -1; if (y >= 0) blend((y * W + x) * 3, c, a); }
function F_RING(S, dt, hi) { var i, a, u, q; for (i = S.rg.length - 1; i >= 0; i--) { q = S.rg[i]; q[2] += dt; if (q[2] > 0.45) { S.rg.splice(i, 1); continue; } a = 1 - q[2] / 0.45; u = 1 + m_round(q[2] * 5); y = q[1] - 1 - (q[2] < 0.25 && q[1] < 58 ? 1 : 0); pd2(q[0] - u, y, 99, hi, a * 0.7); pd2(q[0] + u, y, 99, hi, a * 0.7); } var y; }
function F_SNOW(k, S, am) { var P = S.P, dt = k.dt, i, r, x, q, T = S.T; for (i = 0; i < 60; i++) { r = S.fk2[i]; if (!r.on && r.y > 0 && am < 0.01) continue; r.y += dt * (4 + r.d * 5) * (1 + P[10] * 1.6); r.x += dt * (k.wf * 9 + P[10] * 4); if (r.y > floorAt(r.x, r.d * 2)) { r.y = -3 - rU() * 6; r.x = rR(-10, 128); r.on = rU() < am; } if (!r.on) continue; x = r.x + m_sin(T * 0.8 + r.ph) * 2.2; if (!wetp(x, r.y) || !wetp(x + 1, r.y + 1)) continue; q = r.d > 0.5; pd2(x, r.y, q ? 99 : 2.99, '#ffffff', 0.95); if (q) { pd2(x + 1, r.y, 99, '#ffffff', 0.95); pd2(x, r.y + 1, 99, '#f0f4ff', 0.9); pd2(x + 1, r.y + 1, 99, '#d8e2f8', 0.9); } } }
function F_SPL(S, dt, hi) { var i, q; for (i = S.sp2.length - 1; i >= 0; i--) { q = S.sp2[i]; q.t += dt; q.vy += 70 * dt; q.x += q.vx * dt; q.y += q.vy * dt; if (q.t > 1.3 || q.y > (q.g || 57)) { S.sp2.splice(i, 1); continue; } pd2(q.x, q.y, 99, q.c || hi, 1 - q.t * 0.6); if (q.c) pd2(q.x + 1, q.y, 99, q.c, 0.9 - q.t * 0.6); } }
var S_DAY = 1;
var OV0 = [-14, -14, -14, -14, -14, 0.6], OVP = [new Float64Array(6), new Float64Array(6)], RBC = RB.map(function (c) { return C(c); }), RRW = new Float32Array(384), RSM = new Float32Array(384);
function STARS(S, a) { var i, r = rng(47), x, y, b; for (i = 0; i < 84; i++) { x = m_floor(r() * W); y = m_floor(r() * 38); b = r(); if (inZone(x, y) && b < 0.55) continue; if (m_abs(x - SX0) < 8 && m_abs(y - SY0) < 8) continue; if (!SKYM[B[pI(x, y)]]) continue; blend((y * W + x) * 3, STC, a * (0.4 + 0.5 * b) * (0.8 + 0.2 * m_sin(S.T * 0.7 + b * 40))); if (b > 0.93 && !inZone(x, y) && x < 126 && SKYM[B[pI(x + 1, y)]]) blend((y * W + x + 1) * 3, STC, a * 0.5); } }
function L_FOG(c, v, T, S, M) { /* the fog breathes: it climbs the rock, then sinks and lets the towers float above it */
  var x, y, i, o, a, q, h, up, lv = 26 + 7 * m_sin(T * 0.21 + 0.6); for (x = 0; x < W; x++) FGS[x] = 3.4 * m_sin(x * 0.055 + T * 0.24) + 1.8 * m_sin(x * 0.12 - T * 0.19) + torn(x * 0.2 + T * 0.6);
  for (y = 0, o = 0; y < 64; y++) for (x = 0, i = pI(0, y); x < W; x++, i++, o += 3) { q = B[i]; a = FGA[q]; if (a === 0) continue; if (WALL[q]) { up = (y - lv + FGS[x]) / 13; h = up < 0 ? 0 : up > 1 ? 1 : up * up * (3 - 2 * up); a = 0.08 + 0.8 * h - (y > 45 ? (y - 45) * 0.04 : 0); } a *= v; if (a <= 0) continue; if (a > 0.94) a = 0.94; fb[o] += (c[0] - fb[o]) * a; fb[o + 1] += (c[1] - fb[o + 1]) * a; fb[o + 2] += (c[2] - fb[o + 2]) * a; } }
/* flashes come from fixed places inside the cloud at uneven times: [x, y, pause before, bolt] */
var FLA = [[22, 9, 1.4, 0], [20, 24, 2.4, 1], [12, 10, 0.8, 0], [39, 16, 2.2, 0], [22, 12, 1.1, 1], [34, 7, 1.7, 0], [15, 23, 2.5, 0]];
/* the far thundercloud: the shared storm front in flat paper tones, only where sky shows; S.dfa fades sun and moon out behind it */
var SKYMASK = new Uint8Array(128 * 64);
function FRONT(S, M, w3, T, dt) { var f = S.sfr || (S.sfr = STORMF.make({ id: 'castlehill', x0: 0, x1: 128, y1: 40, top: 1, base: 25, ground: 37, size: 'wide', free: [2, 58], light: 1, from: -1, levels: 6, haze: 0 })), x, y, i, j, c; STORMF.step(f, smooth01(S.Ld[11], 0, 0.45), T); S.dfa = S.dfa === undefined ? (f.on ? 0 : 1) : clamp(S.dfa + (f.on ? -dt : dt) / 1.5, 0, 1); if (!f.on) return; for (y = 0, j = 0; y < 40; y++) for (x = 0, i = pI(0, y); x < 128; x++, i++, j++) SKYMASK[j] = SKYM[B[i]];
  c = [5, 2, 1, 3, 4].map(function (n) { return PCOL('th' + n, S, w3); }); c.push(mix(c[4], '#ffffff', 0.45)); STORMF.draw(f, fb, 128, 64, w3, [SCOL('s', S, w3), SCOL('g', S, w3)], c, SKYMASK); }
function FLASH(S, M, dt, Q, w1) { var a = Q[11] + 0.35 * Q[4], q = 0, c; S.fsh = 0; if (a > 0.05) { if (S.lf > 0) { S.lf += dt; q = m_max(smooth01(S.lf, 0, 0.3) * (1 - smooth01(S.lf, 0.4, 0.8)) * 0.6, smooth01(S.lf, 0.7, 1.1) * (1 - smooth01(S.lf, 1.2, 2.4))) * a; if (S.lf > 2.4) { S.lf = 0; S.lfi = (S.lfi + 1) % 7; S.lft = FLA[S.lfi][2] + 1; } } else { S.lft -= dt; if (S.lft < 0) S.lf = 0.001; } if (S.sfr.on) q = S.sfr.flash * 0.9; S.fsh = q; if (q > 0.02) { c = C(w1 > 0.5 ? '#fff0c8' : '#f8f4ff'); L_LOW(c, q * 0.36, 28, 34, 46, 26); L_RIM(c, q * 0.75); } } else { S.lf = 0; S.lfi = 0; S.lft = 2.2; } }
var TWN = [[17, 44], [22, 43], [26, 45], [22, 45], [18, 45]];
function L_TOWN(S, a, fog) { for (var i = 0; i < TWN.length; i++) { var p = TWN[i], u = smooth01(a, i / 8, i / 8 + 0.3) * (1 - 0.8 * fog), o = pI(p[0], p[1]); if (u > 0.02 && B[o] === S.M.vil) blend((p[1] * W + p[0]) * 3, TW1, u); } }
var W1C = [255, 226, 132], W2C = [255, 172, 84], W3C = [255, 200, 110];
function RECT(M, m, x0, y0, w, h, c, a) { for (var y = y0; y < y0 + h; y++) for (var x = x0; x < x0 + w; x++) if (B[pI(x, y)] === m) blend((y * W + x) * 3, c, a); }
/* the windows. by day only dark weather lights some; at dusk they come on one by one from the mill to the highest room, then go out again as slowly; at night most burn and one or two rest */
function LAMPT(w, h) { return h ? 1 : [0, 0, 0.75, 0.35, 0.85, 0, 0, 0.8, 0.8, 0, 0.6, 0][w]; }
function WINT(i, w, h, T) { var u, n; if (h === 0) return i < LAMPT(w, 0) * NW - 2 ? 0.9 : 0; if (h === 1) { u = (T + 9) % 52; n = 4 + (NW - 3) * (u < 30 ? u / 24 : (52 - u) / 18); return i < n ? 1 : 0; } n = m_floor(T / 7); return i > 1 && ((i * 5 + n) % 13 === 0 || (i * 3 + n * 2) % 17 === 0) ? 0 : 1; }
function LAMPS(k, S, M, dk) {
  var i, w, u, y, g, s = 1e-7, m; S.lamp = ap(S.lamp, LAMPT(S.wi, S.H), k.dt / 7); for (i = 0; i < NW; i++) { u = WINT(i, S.wi, S.H, S.T); if (u > 0.4 && S.lamp < i / NW) u = 0; S.wl[i] = ap(S.wl[i], u, k.dt / 1.3); s += S.wl[i]; }
  u = smooth01(S.lamp, 0, 0.3); s /= NW; L_IN((0.35 * u + 0.65 * s) * (0.1 + 0.6 * dk), LMX); if (u > 0.01) { RECT(M, M.lmg, 54, 35, 3, 2, W1C, u); RECT(M, M.lmg, 28, 38, 3, 3, W1C, u); for (y = 38; y < 51; y++) RECT(M, M.pas, 53, y, 6, 1, W2C, u * (0.5 - (y - 38) * 0.02)); }
  for (i = 0; i < NW; i++) { g = S.wl[i]; if (g < 0.01) continue; w = WINS[i]; m = i < 2 ? M.wn2 : M.win; RECT(M, m, w[0], w[1], w[2], w[3] - 1, W1C, g); RECT(M, m, w[0], w[1] + w[3] - 1, w[2], 1, W3C, g); if (dk > 0.05) warm(w[0] + 1, w[1] + 1, 7, 0.13 * g * dk, '#ffa848'); }
  if (dk > 0.05 && u > 0.01) { warm(55, 37, 14, 0.24 * u * dk, '#ff9838'); warm(29, 39, 9, 0.2 * u * dk, '#ff9838'); } }
function GLINT(S, M, a) { /* the sun flashes from pane to pane */ var i, w, g, x = 60 + ((S.T * 9 + 20) % 150); for (i = 0; i < NW; i++) { w = WINS[i]; g = 1 - m_abs(w[0] - x + (w[1] - 28) * 0.5) / 7; if (g > 0) RECT(M, i < 2 ? M.wn2 : M.win, w[0], w[1], w[2], w[3], WHT, g * a); } }
function gsh(x, y, a) { x = m_floor(x); y = m_floor(y); if (x < 0 || y < 0 || x > 127 || y > 63) return; var g = GND[B[pI(x, y)]]; if (g === 1 || g === 2) blend((y * W + x) * 3, NSL, a); }
function SHADOWS(S, w3) { /* the light comes from the left, so shadows run to the right */
  var n, i, len, L = [[5, 9], [12, 7], [29, 6]], a = S.dsc[2] * (0.22 + 0.14 * w3[1] + 0.05 * w3[2]) * (0.3 + 0.7 * S.dsc[4]); if (a < 0.03) return; for (n = 0; n < 3; n++) { len = m_round(L[n][1] * (0.6 + w3[1])); for (i = 0; i < len; i++) { gsh(L[n][0] + 1 + i, 50, a * (1 - i / (len + 3))); if (n < 2) gsh(L[n][0] + 2 + i, 51, a * 0.8 * (1 - i / (len + 3))); if (n < 2 && i < len - 2) gsh(L[n][0] + 4 + i, 52, a * 0.6 * (1 - i / len)); } } }
/* a wide patch of light wanders over castle and river under a grey sky */
function L_SWEEP(S, c, a) { var x, y, o, u, cx = ((S.T * 7 + 62) % 190) - 32; for (y = 6; y < 64; y++) for (x = m_max(0, m_ceil(cx - 25)), o = (y * W + x) * 3; x < m_min(W, cx + 25); x++, o += 3) { u = (x - cx + (y - 36) * 0.35) / 24; u = 1 - u * u; if (u <= 0 || DD[B[pI(x, y)]] < 0.95) continue; blend(o, c, a * u); } }
function L_GUST(S, c, a) { /* gusts comb the grass: light bands run over bank, hill and ledges */ var x, y, i, u; for (y = 43; y < 64; y++) for (x = 0, i = pI(0, y); x < W; x++, i++) { u = GND[B[i]]; if (u !== 1 && u !== 2) continue; u = m_sin(x * 0.3 - S.T * 3.1 + y * 0.8) * GU(S, x); if (u > 0.25) blend((y * W + x) * 3, c, a * (u - 0.25)); } }
function L_BREEZE(S, c, a) { /* the breath of wind shows as a silver band in the grass and as cat's paws on the river */ var x, y, u, g; for (y = 43; y < 64; y++) for (x = m_max(0, m_floor(S.bx - 22)); x < m_min(62, S.bx + 16); x++) { u = (x - S.bx + (y - 50) * 0.6) / 5; u = m_exp(-u * u); if (u < 0.05) continue; g = GND[B[pI(x, y)]]; if (g === 1 || g === 2) blend((y * W + x) * 3, c, a * u); else if (B[pI(x, y)] === S.M.wat && hsh(m_floor(x / 3) * 1.7 + y * 3.1) > 0.5) blend((y * W + x) * 3, c, a * u); } }
/* before the thunder the sun slides under the cloud: a pool of light crosses hills, village and meadow every 17 s */
function L_BEAM(S, c, a) { var x, y, u, o, d, cx = ((S.T * 6 + 14) % 102) - 24; a *= 1 - smooth01(cx, 46, 72); if (a < 0.02) return; for (y = 32; y < 64; y++) for (x = m_max(0, m_ceil(cx - 24)), o = (y * W + x) * 3; x < m_min(50, cx + 24); x++, o += 3) { d = DD[B[pI(x, y)]]; if (d < 0.95 || d === 5.02 || d > 5.11) continue; u = (x - cx + (y - 46) * 0.5) / 14; u = 1 - u * u; if (u > 0) blend(o, c, a * m_min(1, u * 1.5)); } }
/* on a grey day mist lifts off the river, drifts over the meadow and thins out, every 20 s */
function L_MIST(S, c, a) { var x, y, h, m, d, p = ((S.T + 6) % 20) / 20, e = m_sin(PI * p) * a; if (e < 0.02) return; for (x = 0; x < 50; x++) { m = 57 - 17 * p + 1.6 * m_sin(x * 0.13 + S.T * 0.3) + torn(x * 0.24 - S.T * 0.7); d = (x - 40 + 22 * p) / 30; h = 5.5 * (1 - d * d) + torn(x * 0.31 + S.T * 0.5 + 30); if (h < 0.5) continue; for (y = m_ceil(m - h); y <= m + h * 0.7 && y < 64; y++) if (y > 0) blend((y * W + x) * 3, c, e * m_min(1, 1.6 * (1 - m_abs(y - m) / (h + 0.5)))); } }
/* roofs: rain runs down them in bright threads; snow lies on them until a slab lets go, slides over the eaves and falls */
function ROOF(S, M, dt, c, hi) {
  var n, r, q, j, x, w = S.P[2] * 0.55 + S.P[8] * 0.8 + S.P[4] * 0.5, sn = m_max(S.G[3], 0.62 * S.G[10]), sl = S.G[10] > S.G[3], sh, t, a, L, y;
  for (n = 0; n < 6; n++) { r = ROOFS[n]; q = S.rs[n]; L = r.r;
    if (w > 0.03) for (x = 0; x < (n === 5 ? 6 : 4); x++) for (j = 0; j < 3; j++) { /* threads run down fixed courses */ y = m_floor((S.T * (7 + hsh(x + n * 3) * 3) + hsh(x * 3.1 + n) * 20) % (r.h + 6)) - j; if (y < 1 || y >= r.h) continue; t = (x + 0.5 + 0.3 * hsh(x + n)) / (n === 5 ? 6 : 4); pd2(L[y][1] + 1 + t * (L[y][2] - L[y][1] - 1), L[y][0], n < 4 ? 3.15 : 5.055, hi, w * (0.95 - j * 0.22)); }
    if (sn < 0.02) { q.s = -1; q.c = 1; continue; }
    if (sn > 0.6 || S.G[10] > 0.8) q.t -= dt * (sl ? 1.5 : 1); if (q.t < 0 && q.s < 0) { q.s = 0; q.t = 31; } if (q.s >= 0) { q.s += dt / 1.5; if (q.s > 0.25 && q.s < 0.95 && rU() < dt * 46) for (j = 0; j < 2; j++) S.sp2.push({ x: rU() < 0.5 ? L[r.h - 1][1] - rU() * 1.5 : L[r.h - 1][2] + rU() * 1.5, y: r.y, vx: rR(-6, 6), vy: rR(0, 6), t: E7, c: sl ? '#d8dcec' : '#ffffff', g: rR(39, 46) }); if (q.s >= 1) { q.s = -1; q.c = 0; } } else q.c = m_min(1, q.c + dt / 11);
    sh = q.s >= 0 ? q.s * q.s * (r.h + 1) : 0; for (j = 0; j < r.h; j++) { if (j < sh) continue; y = L[j][0]; a = (q.s >= 0 ? 1 : q.c) * sn * 0.95; for (x = L[j][1]; x <= L[j][2]; x++) { t = (x - L[j][1]) / m_max(1, L[j][2] - L[j][1]); if (n < 5 && t > 0.72 + 0.2 * hsh(m_floor(j / 2) * 2.7 + n) || sl && hsh(m_floor((j + (x - r.cx) * 0.6 + 20) / 3) * 1.9 + m_floor((x - r.cx + 20) / 4) * 2.3 + n * 3) < 0.36) continue; d = DD[B[pI(x, y)]]; if (n < 4 ? d < 2.8 || d > 3.11 : d !== DD[M.grf]) continue; o = (y * W + x) * 3; blend(o, t > 0.5 ? c[1] : c[0], a); } } }
  var o, d; }
/* a fan of torn points of water: foot x, y, heights, how far up */
function PLUME(x0, y, L, e, a, lean) { var i, j, h; if (e < 0.03) return; for (i = 0; i < L.length; i++) { h = L[i] * e; for (j = 0; j < h; j++) pd2(x0 + i + (i - L.length / 2) * j * 0.07 + lean * j, y - j, 99, WHT, a * (j > h - 2 ? 0.55 : 0.92) * (hsh(i * 3.1 + j * 1.7 + m_floor(e * 6)) > 0.2 ? 1 : 0.4)); } }
function RIVC(y, w, a, wat, wa2) { var x, i = pI(20, y), o = (y * W + 20) * 3, sx; for (x = 20; x < W; x++, i++, o += 3) { if (B[i] !== wat && B[i] !== wa2) continue; sx = clamp(m_round(x + w), 0, 127) * 3; fb[o] += (RSM[sx] - fb[o]) * a; fb[o + 1] += (RSM[sx + 1] - fb[o + 1]) * a; fb[o + 2] += (RSM[sx + 2] - fb[o + 2]) * a; } }
function RIVER(S, T, v, ice, sky, mxw) { var y, i, j, n, y0 = lvl(S); for (y = m_max(52, y0 - 3); y < 64; y++) { RIVA(m_round(y0 - 2 - m_max(0, y - y0) * 7 - m_sin(T * 0.5 + y)), mxw); RIVB(0); RIVB(1); RIVB(2); RIVC(y, 1.6 * m_sin(y * 2.1 + T * 0.9) + 0.8 * m_sin(y * 4.7 - T * 1.3), v * (1 - ice), S.M.wat, S.M.wtf); }
  for (i = 0; i < 13; i++) { n = 4 + i % 4 * 2; for (j = 0; j < n; j++) rpx(S, 22 + (i * 37 + m_floor(T * (1.2 + i % 3 * 0.5))) % 106 + j, y0 + 1 + (i * 3) % 5, sky, 0.34); } }
function RIVX(S, M, T, dt, hi, w1, w2, dc) { var P = S.P, G = S.G, x, y, i, u, y0 = lvl(S), a, w;
  /* the surface line is lit, crests break in torn foam */
  for (x = 20; x < 128; x++) { y = m_round(WVY[x]); rpx(S, x, y, hi, 0.5); } if (S.wam > 0.03) for (x = m_round(S.wx_ - 5); x < S.wx_ + 4; x++) { a = 1 - m_abs(x - S.wx_) / 6; if (x > 20 && x < 128) { rpx(S, x, m_round(WVY[x]), WHT, S.wam * a * 0.9); rpx(S, x + 3, m_round(WVY[x]) + 2, hi, S.wam * a * 0.5); } }
  u = P[4] + 0.55 * P[5] + 0.3 * P[8]; if (u > 0.05) for (x = 22; x < 127; x++) { a = SAW((x - T * 7.5) / 19 + 0.18 * m_sin(x * 0.05)); if (a > 0.62) { y = m_round(WVY[x]); rpx(S, x, y, WHT, u * (a - 0.5) * 1.8); if (a > 0.86) { rpx(S, x, y + 1, WHT, u * 0.55); if (hsh(x * 1.7 + m_floor(T * 3)) > 0.6) pd2(x + 1, y - 1, 99, WHT, u * 0.7 * P[4]); } } if (a < 0.16) rpx(S, x, m_round(WVY[x]) + 1, NSL, u * 0.35); }
  /* sun and moon lay a path of light */
  a = S.dsc[4] * (w1 * 0.75 + w2 * 0.6 + 0.25 * (1 - w1 - w2)); if (a > 0.04) for (y = y0 - 3; y < 64; y++) { w = 2 + (y - y0 + 3) * 0.7 + 1.4 * m_sin(y * 2.3 + T * 1.6); for (x = -w; x <= w; x++) rpx(S, 37 + x + m_sin(y * 1.9 - T), y, dc, a * (m_abs(x) < w * 0.5 ? 1 : 0.5)); }
  if (G[3] > 0.05 || G[10] > 0.05) { u = G[3] * 0.9 + G[10] * 0.45; for (x = 18; x < 128; x++) for (y = 52; y < 64; y++) { w = m_abs(x - 74 - 6 * torn(y * 0.7)) / 46 + 0.32 * torn(x * 0.24 + y * 0.4) * 0.4; if (w > 1.02 - 0.6 * G[3] - 0.2 * G[10]) rpx(S, x, y, (x + y * 3) % 23 < 6 ? [206, 224, 250] : ICE, u); } } }
var PUD = [[17, 50.6, 5], [23.5, 51, 5]];
function PUDDLES(S, sky, u, T, ice, lit) { var i, p, x, y, w, c, dy, o, yy; for (i = 0; i < 2; i++) { p = PUD[i]; for (dy = 0; dy <= 1; dy++) { w = p[2] * m_min(1, u) * (dy ? 0.6 : 1) + 1.2 * hsh(i * 3 + dy + 5); for (x = -w; x <= w; x++) { y = 50 + dy; c = m_abs(x) > w - 1.2 && ice > 0.3 ? ICE : sky; gpx(p[0] + x, y, c, 0.75 * m_min(1, u * 1.5)); if (lit > 0.05 && c === sky) { yy = 42 - dy * 6; o = (yy * W + clamp(m_round(p[0] + x + m_sin(T * 1.4 + dy * 2)), 0, 127)) * 3; gpx(p[0] + x, y, [fb[o], fb[o + 1], fb[o + 2]], lit * 0.6 * m_min(1, u)); } } } } }
function CSMOKE(S, k, c, a) { /* chimney smoke: one plume with torn edges, laid over by the wind */
  var j, y, x, w, T = S.T, wn = 0.1 + S.wd * 1.2 + S.P[4] * 1.2 + 0.16 * m_sin(T * 0.3) - 0.35 * (1 - m_min(1, S.gst)), cx, h, n = 19; for (j = 0; j < n; j++) { y = 19 - j * (1 - 0.45 * m_min(1, S.gst * S.gst)); cx = 122.6 + wn * m_pow(j, 1.12) + (0.25 + 0.08 * j) * m_sin(T * 1.1 - j * 0.42); w = 1 + j * 0.2; h = m_floor(j - T * 5); for (x = m_round(cx - w - hsh(h * 1.7) * 1.2); x <= cx + w + hsh(h * 2.9) * 1.2; x++) pd2(x, y, 5, c, a * (1 - j / n) * (0.75 + 0.25 * hsh(h * 3.1 + x))); } }
function POST(k, S, M) {
  var Q = S.W, P = S.P, G = S.G, w3 = k.w3, T = S.T, dt = k.dt, a, u, c, q, dk = 1 - w3[0], wn = w3[2], w1 = w3[1], off = W3.strip, dc, hc, sky, x, hi = C(dk > 0.5 ? '#c4dcf4' : '#ffffff'), c0; EDGE = EDGE_; if (!SKYM) TABLES(M);
  dc = MIX3(function (i, h) { return h === 1 ? mix(SC[WXN[i]][1].g, '#ffffff', 0.3) : h === 2 ? mix(SC[WXN[i]][2].g, '#fffbe8', i === 7 ? 0.3 : 0.8) : C('#fffdee'); }, S, w3); hc = SCOL('g', S, w3); sky = SCOL('s', S, w3);
  a = (Q[0] + Q[6] * 0.75 + Q[5] * 0.8 + Q[11] * 0.4) * smooth01(wn, 0.5, 1); if (a > 0.03) STARS(S, a);
  if (w1 > 0.02) L_LOW(hc, w1 * (0.4 + 0.3 * S.dsc[4]), DX0, 43, 62, 22);
  if (wn > 0.02) L_LOW(hc, wn * (0.42 * (1 - S.dsc[4]) + 0.16), 40, 43, 66, 14);
  S_DAY = w3[0]; FRONT(S, M, w3, T, dt); if (S.dsc[1] < 50) L_DISC(S.dsc[0], S.dsc[1], 4.7 + 1.2 * w1, dc, hc, S.dsc[2] * S.dfa); if (S.dsc[3] < 50) L_DISC(S.mx_, S.dsc[3], 4.4, dc, hc, S.dsc[2] * S.dfa);
  c = MIX3(function (i, h) { return h === 0 ? [250, 252, 255] : mix('#ffffff', SC[WXN[i]][h].s, h === 1 ? 0.36 : 0.42); }, S, w3); q = [c[0] * 0.87, c[1] * 0.9, c[2] * 0.98]; u = smooth01(S.sno, 0.1, 0.95); if (u > 0.01) { L_SNOWG(c, q, u); L_CAP(c, u); } ROOF(S, M, dt, [c, q], hi);
  if (P[5] + P[4] > 0.05) L_GUST(S, hc, 0.55 * P[5] + 0.3 * P[4]);
  if (Q[6] > 0.02) L_SHADE(S, Q[6] * (0.3 * w3[0] + 0.14 * w1 + 0.2 * wn)); if (P[1] > 0.02) L_SWEEP(S, hc, P[1] * (0.34 * w3[0] + 0.26 * w1 + 0.2 * wn));
  if (S.bz > 0.03) L_BREEZE(S, hc, S.bz * (0.6 * w3[0] + 0.42 * w1 + 0.36 * wn)); if (P[11] > 0.02) L_BEAM(S, hc, P[11] * (0.52 * w3[0] + 0.42 * w1 + 0.34 * wn));
  a = Q[0] + Q[5] + Q[6] * 0.9 + Q[3] * 0.4 + Q[9] * 0.4 + Q[1] * 0.2; u = a * (w1 * 0.7 + wn * 0.36 + w3[0] * 0.1) + Q[11] * (0.26 + 0.26 * w1); if (u > 0.02) L_RIM(dc, m_min(0.8, u));
  if (!off) FLASH(S, M, dt, Q, w1);
  RAINBOW(S, w3, dt); S.tl = ap(S.tl, S.H || S.wi === 4 ? 1 : 0, dt / 9); SHADOWS(S, w3); a = (Q[0] + Q[5] + Q[6] * 0.7 + Q[9] * 0.5) * (1 - wn) * (1 - 0.6 * w1); if (a > 0.05) GLINT(S, M, a);
  c = MIX3(function (i, h) { return h ? mix(SC[WXN[i]][h].g, SC[WXN[i]][h].b, 0.4) : i === 0 || i === 1 || i === 3 || i === 5 || i === 7 || i === 11 ? mix(SC[WXN[i]][0].b, SC[WXN[i]][0].k, 0.14) : mix(SC[WXN[i]][0].g, SC[WXN[i]][0].b, 0.35); }, S, w3); CSMOKE(S, k, c, 0.85);
  c = [m_min(255, sky[0] * 0.7 + 76), m_min(255, sky[1] * 0.7 + 76), m_min(255, sky[2] * 0.7 + 76)];
  if (Q[7] > 0.02) { L_FOG(PCOL('sk1', S, w3), Q[7], T, S, M); x = S.dsc[1] < 50 ? S.dsc[1] : S.dsc[3]; L_PATCH(w1 > 0.5 ? DX0 : SX0, x, dc, Q[7] * (w3[0] * 0.75 + w1 * 0.55 + wn * 0.3)); }
  if (P[1] > 0.02) L_MIST(S, PCOL('ov2', S, w3).map(function (v) { return m_min(255, v * 0.75 + 64 * (1 - 0.5 * wn)); }), 0.72 * P[1]);
  if (S.tl > 0.02) L_TOWN(S, S.tl, Q[7]); LAMPS(k, S, M, dk);
  u = G[2] + G[8] + 0.7 * G[10] + 0.4 * G[9] + 0.6 * G[4]; if (u > 0.05) PUDDLES(S, [sky[0] * 0.92, sky[1] * 0.94, sky[2]], u, T, G[10], dk);
  RIVER(S, T, (0.3 + 0.2 * w1 + 0.3 * wn) * (1 - 0.6 * Q[7]), 0.5 * G[3], c, 0.8 * dk); RIVX(S, M, T, dt, c, w1, wn, dc);
  FALL(k, S, M, dk, hi);
}
function wetp(x, y) { x = m_floor(x); y = m_floor(y); return x < 0 || y < 0 || x > 127 || y > 63 || !DRY[y * W + x]; }
function floorAt(x, d) { x = clamp(m_floor(x), 0, 127); d = m_floor(d); return d < 1 ? TOPY[x] : x < 50 ? 50 + (d > 1.5 && x < 34 ? 1 : 0) : 60; }
function F_RAIN(k, S, sl, am, len, hi, shc) { var P = S.P, dt = k.dt, i, j, r, x, y, D, g;
  for (i = 0; i < 110; i++) { r = S.rn[i]; if (!r.on && r.y > 0 && am < 0.01) continue; r.y += dt * (62 + 34 * P[8] + 24 * P[4]) * r.s; r.x += dt * sl * 70; g = r.d ? floorAt(r.x, r.d - 1) : 62; if (r.y > g) { if (r.on && r.d && r.y > 4 && rU() < 0.8) S.rg.push([r.x + E7, m_min(62, g), 0]); r.y = -6 - rU() * 10; r.x = rR(-30 * sl - 6, 130); r.on = rU() < am; } if (!r.on) continue; D = r.d ? 99 : 2.6; for (j = 0; j < len; j++) { x = r.x - sl * j; y = r.y - j; if (!wetp(x, y) || y < 18 && x < 62 && i % 2) continue; pd2(x + 1, y, D, shc, 0.16); pd2(x, y, D, hi, (r.d ? 0.72 : 0.4) * (j > len - 3 ? 0.55 : 1)); } } }
/* where the downpour leaves the roofs and the rock in thin broken streams: x, y, way out, where it lands (0 the moat) */
var SPT = [[49, 26, -1, 0], [62, 26, 1, 52], [73, 21, -1, 41], [98, 26, -1, 40], [106, 36, -1, 53], [77, 52, 1, 0], [84, 54, 1, 0]];
function F_GUT(S, dt, a, hi) { var s, n, y, x, u, T = S.T, y1; for (n = 0; n < 7; n++) { s = SPT[n]; y1 = s[3] || lvl(S); if (a > 0.4 && n < 4) pd2(s[0], s[1], 99, S.M ? '#8c6ca8' : hi, 0.8); for (y = s[1] + 1; y < y1; y++) { u = ((y - T * 52 + n * 7) % 11 + 11) % 11; if (u > 7 * a + 1) continue; x = s[0] + s[2] * m_round(m_sqrt((y - s[1]) / 5)); pd2(x, y, 99, hi, 0.9); if (u < 4) pd2(x + 1, y, 99, hi, 0.5); } if (rU() < dt * 9 * a) S.sp2.push({ x: s[0] + s[2] * m_sqrt((y1 - s[1]) / 5), y: y1 - 1, vx: rR(-12, 12), vy: rR(-22, -8), t: E7 }); } }
function F_FLUME(S, M, dt, hi) { /* the trough pours on the wheel; in frost it stands still as ice */ var y, u, T = S.T, a = clamp(S.wv_ / 0.5, 0, 1), x; if (S.G[3] > 0.5) { for (y = 44; y < 48; y++) pd2(111, y, 99, '#f0f8ff', 0.9); return; } if (a < 0.05) return; for (x = 98; x < 111; x++) if (((x - T * 14) % 6 + 6) % 6 < 2.4) pd2(x, 42, 99, hi, 0.7 * a); for (y = 43; y < 48; y++) { u = ((y - T * 26) % 5 + 5) % 5; x = 111 + (y > 44 ? 1 : 0); if (u < 4) pd2(x, y, 99, hi, 0.9); if (u < 2.5 && a > 0.4) pd2(x + 1, y, 99, hi, 0.55); } if (rU() < dt * 7 * a) S.sp2.push({ x: 107 + rR(-2, 3), y: lvl(S) - 1, vx: rR(-16, 0), vy: rR(-16, -5), t: E7 }); }
function F_FOAM(S, dt, hi) { /* where the fall strikes ledge and river */
  var x, u, y = lvl(S), T = S.T, c = FCOL(S, y), w = 3.4 + 2 * S.fl + 2 * S.sg, fr = 1 - 0.8 * S.G[3], L = [1, 3, 2, 4, 5, 3, 5, 2, 4, 1, 2]; for (x = m_floor(c - w); x <= c + w; x++) { u = hsh(x * 1.9 + m_floor(T * 2.6 + hsh(x) * 3)); if (u > 0.3) rpx(S, x, y + 1, WHT, 0.8 * fr); if (u > 0.55) rpx(S, x, y + 2 + (x & 1), hi, 0.55 * fr); }
  PLUME(m_round(c) - 5, y, L, fr * (0.4 + 0.3 * S.fl + 0.75 * S.sg) * (0.85 + 0.15 * m_sin(T * 3)), 0.62, S.bw_ * 0.05); if (rU() < dt * 14 * fr * (S.fl + 2 * S.sg)) S.sp2.push({ x: c + rR(-4, 4), y: y - 1, vx: rR(-14, 14) + S.bw_ * 3, vy: rR(-22, -8), t: E7 });
  /* a storm throws its waves at the gate and the quay */
  if (S.P[4] > 0.1) { u = S.T % 5.1; c = smooth01(u, 0, 0.45) * (1 - smooth01(u, 0.7, 1.7)); PLUME(42, y + 1, [2, 5, 4, 9, 13, 8, 15, 10, 6], c * S.P[4], 0.9, 0.12); u = (S.T + 2.4) % 6.7; c = smooth01(u, 0, 0.45) * (1 - smooth01(u, 0.7, 1.6)); PLUME(62, y + 1, [3, 7, 5, 10, 8, 4, 2], c * S.P[4], 0.85, 0.1); } }
function F_LEAF(S, dt) { /* leaves torn from the poplars sail over the castle */
  var a = m_max(S.P[5], S.P[4]), i, q, y; if (a > 0.1 && rU() < dt * (1.2 + 3.4 * GU(S, 8)) * a && S.lf2.length < 14) S.lf2.push({ x: rR(4, 14), y: rR(35, 45), t: rR(0, 5), s: rR(0.85, 1.35), c: rU() });
  for (i = S.lf2.length - 1; i >= 0; i--) { q = S.lf2[i]; q.t += dt; q.x += dt * 25 * q.s * (0.75 + 0.35 * m_sin(q.t * 1.3)); y = q.y + 5 * m_sin(q.t * 1.5 * q.s) - m_max(0, q.x - 20) * 0.1; if (q.x > 130) { S.lf2.splice(i, 1); continue; } a = m_sin(q.t * 4) > 0; pd2(q.x, y, 99, q.c > 0.35 ? '#7cc46c' : '#ff9cb4', 1); pd2(q.x + 1, y - (a ? 1 : 0), 99, q.c > 0.35 ? '#50a064' : '#e86c94', 1); } }
var ICX = [[50, 26], [54, 26], [58, 26], [61, 26], [64, 24], [69, 24], [73, 22], [79, 22], [85, 22], [99, 27], [105, 27], [107, 36], [113, 36], [118, 36], [124, 36], [37, 52], [41, 52], [45, 52], [100, 45], [106, 45], [94, 34]];
function F_ICE(S, a, hi) { var i, j, q, u, p; for (i = 0; i < ICX.length; i++) { p = ICX[i]; if (i > 14 && S.ba > 0.01) continue; q = m_round(a * (2 + 2.6 * hsh(i * 3.3))); for (j = 0; j < q; j++) pd2(p[0], p[1] + j, 99, j < q - 1 ? '#f4faff' : '#c8e0ff', 0.92); if (S.P[10] < 0.3) continue; u = (S.T * 0.7 + i * 0.37) % 1; if (u < 0.5) pd2(p[0], p[1] + q + u * u * 40, 99, hi, 0.8); } }
function FALL(k, S, M, dk, hi) {
  var P = S.P, G = S.G, dt = k.dt, am, sl = P[4] * 0.8 + P[10] * 0.25 + 0.06, shc = C(dk > 0.5 ? '#0c1c34' : '#3c5c84'), len = m_round(3 + 4 * P[8] + P[4]), u;
  F_FOAM(S, dt, hi); F_FLUME(S, M, dt, hi); F_SPL(S, dt, hi); if (W3.strip) return; am = P[2] * 0.5 + P[8] + P[4] * 0.85 + P[10] * 0.24; S.rnf = am >= 0.01 ? 3 : m_max(0, S.rnf - dt); if (S.rnf > 0) F_RAIN(k, S, sl, am, len, hi, shc); F_RING(S, dt, hi);
  am = P[3] + P[10] * 0.3; S.snf = am >= 0.01 ? 18 : m_max(0, S.snf - dt); if (S.snf > 0) F_SNOW(k, S, am);
  S.hlf = P[9] > 0.001 ? 4 : m_max(0, S.hlf - dt); if (S.hlf > 0) HAIL(S, dt, dk, hi); if (G[9] > 0.01) H_LIE(S);
  if (P[8] > 0.05) F_GUT(S, dt, P[8], hi); F_LEAF(S, dt); u = m_max(G[10], G[3]); if (u > 0.1) F_ICE(S, u, hi);
}
function H_LIE(S) { /* hail gathers on bank, bridge, walls and ledges, not on steep roofs */ var i, r, x, y, u = S.G[9], c1 = C('#ffffff'), c2 = C('#b0c0ea'); for (i = 0; i < 110; i++) { r = S.hp[i]; if (r[2] > u) continue; x = r[0]; y = TOPY[x]; if (y < 28 || m_abs(y - TOPY[x + 1]) > 1) { y = x > 62 && x < 90 ? m_round(PW(RK2, x)) : 0; if (y < 40 || y > 57) continue; } y -= 1 - (x < 34 && i % 3 === 2 ? 1 : 0); pd2(x, y, 99, c1, 1); pd2(x + 1, y, 99, c2, 1); } }
function HAIL(S, dt, dk, hi) {
  var i, r, x, y, c1 = '#ffffff', c2 = dk > 0.5 ? '#a8bce8' : '#b4c4ec', am = S.P[9], g; for (i = 0; i < 24; i++) { r = S.hs[i]; if (!r.on) { r.w -= dt; if (r.w <= 0) { r.w = rR(0.1, 0.9); if (rU() < am) { r.on = true; r.b = 0; r.x = i % 3 ? rR(2, 126) : rR(62, 108); r.y = -4; r.v = 78; r.vx = rR(-2, 5); } } continue; }
    r.y += r.v * dt; r.x += r.vx * dt; if (r.b) r.v += 150 * dt; if (r.x < 0 || r.x > 127) { r.on = false; continue; } g = floorAt(r.x, i % 2 ? 1 : 0) - 1;
    if (r.y >= g && r.v > 0) { if (r.b > 2 || g > 55 || r.y > g + 6 && r.b) { r.on = false; continue; } r.b++; r.v = r.b === 1 ? -44 : -26; r.vx = rR(-16, 16); r.y = g; }
    x = r.x; y = r.y; if (!wetp(x, y) || !wetp(x + 1, y + 1)) continue; if (r.v > 60) pd2(x, y - 2, 99, hi, 0.4); pd2(x, y, 99, c1, 1); pd2(x + 1, y, 99, c1, 1); pd2(x, y + 1, 99, c1, 1); pd2(x + 1, y + 1, 99, c2, 1); }
}
