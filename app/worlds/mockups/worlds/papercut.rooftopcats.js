/* Rooftop Cats: three cats on the crooked roofs of a harbour town, before a big sun or moon.
   Fixed: on the left the dormer (x 1-42) with its warm, empty room behind one pane, a cat hole in its cheek (x 42-46) and a small porch roof (to x 55);
   the long slate ridge (x 0-88, y 51), the street gap (x 88-98), the right-hand roof (x 98-127, y 47) and on it a chimney stack that carries a wide stone slab
   (x 105-127, y 31): warm on top, sheltered underneath. Behind: a gable with a fish weather vane (x 62), lower roofs, the harbour with a lighthouse, a cathedral (x 89-103).
   Cast, always in this order from left to right, so nobody has to pass another: F, long-haired and pale with grey points; M, a big orange tabby; K, a slim black shorthair, who leaps the gap. */
var E7 = 1e-7, SX0 = 74, SY0 = 24, DY0 = 34;
var SC = {
  clear: [{ s: '#7cc8f4', g: '#fff4cc', b: '#a4b4ec', k: '#3c2c6c', r: '#54ace4' }, { s: '#5868c4', g: '#ffb068', b: '#8c68b0', k: '#201444', r: '#e08890' }, { s: '#24429c', g: '#fff0c0', b: '#344e9c', k: '#080c34', r: '#3c60b0' }],
  partly: [{ s: '#54acf0', g: '#ffffff', b: '#90b8ec', k: '#2c3c80', r: '#3c9ce0', c1: '#ffffff', c2: '#b0c8f4', c3: '#e4f0ff' }, { s: '#e484b0', g: '#ffe4a4', b: '#a0689c', k: '#2c1444', r: '#e89ca0', c1: '#ffd4a8', c2: '#b86c9c', c3: '#fff0c8' }, { s: '#1c7890', g: '#e0fce8', b: '#24648c', k: '#04182c', r: '#208094', c1: '#6cc0c4', c2: '#3c8ca0', c3: '#a0e4dc' }],
  windy: [{ s: '#8cdccc', g: '#fffcdc', b: '#7cb8c0', k: '#1c4c64', r: '#40a8b4', c1: '#ffffff', c2: '#a8d8d4', c3: '#ecfcf0' }, { s: '#e44c4c', g: '#ffcc58', b: '#983c60', k: '#300c34', r: '#e86c54', c1: '#ffa060', c2: '#b03c5c', c3: '#ffd888' }, { s: '#5c44b0', g: '#ffe4f8', b: '#50389c', k: '#140834', r: '#6448ac', c1: '#a080e0', c2: '#7454bc', c3: '#ccacf8' }],
  cloudy: [{ s: '#fcf0dc', g: '#ffffff', b: '#b8c4d4', k: '#4c5878', r: '#a4bcd0', o: ['#a8b8cc', '#c8d2dc'] }, { s: '#ffb080', g: '#ffe8b8', b: '#9c7494', k: '#282448', r: '#e0a08c', o: ['#586494', '#8c80a8'] }, { s: '#90b4dc', g: '#e4f4ff', b: '#4c6c9c', k: '#0c1834', r: '#6088b4', o: ['#2c4070', '#486494'] }],
  fog: [{ s: '#f0f0f0', g: '#fff4d4', b: '#ccd8e8', k: '#6c7898', r: '#d8e4ec' }, { s: '#f0b49c', g: '#ffecb8', b: '#cc9098', k: '#583450', r: '#f0b8a0' }, { s: '#6888ac', g: '#fff0c8', b: '#587ca4', k: '#142440', r: '#6484ac' }],
  rain: [{ s: '#d0f0ec', g: '#f4ffff', b: '#80b0c0', k: '#24506c', r: '#6cacb8', o: ['#6498b4', '#90bcc8'] }, { s: '#ffd4a0', g: '#fff0cc', b: '#5c8094', k: '#0c2840', r: '#98a49c', o: ['#285470', '#48788c'] }, { s: '#58b0c4', g: '#d0f8ff', b: '#28647c', k: '#041824', r: '#388098', o: ['#10384c', '#205468'] }],
  downpour: [{ s: '#bcccfc', g: '#eef4ff', b: '#6c80c8', k: '#1c2468', r: '#5c78c4', o: ['#4c60ac', '#7088c8'] }, { s: '#e8a4dc', g: '#ffe4f8', b: '#74549c', k: '#180c38', r: '#8c60ac', o: ['#3c2c78', '#644c9c'] }, { s: '#6c80ec', g: '#d0dcff', b: '#34429c', k: '#040824', r: '#4454b4', o: ['#1c2058', '#30388c'] }],
  hail: [{ s: '#fff8c8', g: '#ffffff', b: '#a4b4f0', k: '#403c90', r: '#90bcf0', o: ['#7888dc', '#a4b4f0'] }, { s: '#ffe48c', g: '#fff8dc', b: '#6c80b8', k: '#14204c', r: '#b8bca8', o: ['#385498', '#6084c0'] }, { s: '#a8d0f8', g: '#f0f8ff', b: '#4870b4', k: '#080c38', r: '#5084c4', o: ['#1c3478', '#34549c'] }],
  sleet: [{ s: '#f0e8ec', g: '#fff8fc', b: '#a8a8bc', k: '#4c4460', r: '#a8b0c0', o: ['#8c90a8', '#b4b4c4'] }, { s: '#fcbc90', g: '#ffe8cc', b: '#94788c', k: '#2c1c34', r: '#c0988c', o: ['#64506c', '#8c7490'] }, { s: '#b0a4cc', g: '#f4e8fc', b: '#605880', k: '#140c1c', r: '#7c78a0', o: ['#343054', '#54507c'] }],
  snow: [{ s: '#d0ecfc', g: '#ffffff', b: '#b4ccf4', k: '#3c5090', r: '#94c4f0', o: ['#a8c8f0', '#d4e8fa'] }, { s: '#ffb4a8', g: '#ffecc8', b: '#ac8ccc', k: '#28245c', r: '#e0a8c0', o: ['#8478c4', '#bc98d0'] }, { s: '#7c98f0', g: '#ecf0ff', b: '#5470c8', k: '#0c1448', r: '#5878c8', o: ['#2c449c', '#4864c4'] }],
  lightning: [{ s: '#ffe4c0', g: '#fffff0', b: '#c0a8c8', k: '#3c2c70', r: '#a4c0e0', c1: '#6c7cc8', c2: '#4c549c', c3: '#98a8e8', c4: '#d0dcff', c5: '#343c7c' }, { s: '#f4bc5c', g: '#fff4b0', b: '#b07480', k: '#241838', r: '#e0a870', c1: '#a4588c', c2: '#743c74', c3: '#e08894', c4: '#ffd0bc', c5: '#502860' }, { s: '#3c78b8', g: '#dcf0ff', b: '#345490', k: '#081030', r: '#3c6ca8', c1: '#584894', c2: '#38306c', c3: '#8068b8', c4: '#b498dc', c5: '#241c48' }],
  storm: [{ s: '#f4f08c', g: '#ffffd8', b: '#6c8c90', k: '#1c3444', r: '#648c90', o: ['#345460', '#5c7c88'] }, { s: '#ff7850', g: '#ffd488', b: '#684c64', k: '#100818', r: '#a05c5c', o: ['#2c1c40', '#543c5c'] }, { s: '#9ce4d4', g: '#e8fffc', b: '#3c5c68', k: '#02080c', r: '#447878', o: ['#0c2030', '#20404c'] }] };
/* tables run clear, cloudy, rain, snow, storm, windy, partly, fog, downpour, hail, sleet, lightning */
var GS = [[0.55, 0.95, 0.55], [0.3, 0.9, 0.6], [0.4, 0.9, 0.7], [0.4, 0.9, 0.6], [0.6, 0.95, 0.75], [0.5, 0.95, 0.6], [0.4, 0.95, 0.6], [0.35, 0.8, 0.45], [0.4, 0.85, 0.75], [0.5, 0.95, 0.7], [0.4, 0.85, 0.7], [0.5, 0.95, 0.75]];
var WET = { rain: 1, downpour: 1, hail: 1, sleet: 1 }, RB = ['#a48cf0', '#64b0f0', '#6cd0a0', '#fce470', '#ffa858', '#f8687c'];
/* ---- papers: depth, colour, flags (n: thin things without rim and shadow, r: no rim) ---- */
var PAP = {
  nul: [0, '', 'r'], sk0: [0, '', 'n'], sk1: [0.02, '', 'n'], sk2: [0.04, '', 'n'], sk3: [0.06, '', 'n'], cl3: [0.46, '', 'n'], cl1: [0.55, '', 'n'], cl2: [0.62, '', 'n'], th1: [0.6, '', 'n'], th2: [0.6, '', 'n'], th3: [0.6, '', 'n'], th4: [0.6, '', 'n'], th5: [0.6, '', 'n'], ov2: [0.7, '', 'r'], ov1: [0.8, '', 'r'],
  b1: [1, '', ''], sea: [1.05, '', 'n'], lh: [1.2, '#fff8f4', 'n'], lhr: [1.2, '#d83c54', 'n'], bts: [1.22, '#fffaf0', 'n'], bth: [1.22, '#a05878', 'n'], cat: [1.3, '#d8c4e4', ''], cad: [1.3, '#b49ccc', 'r'], cwn: [1.31, '#8c74ac', 'n'],
  h1: [1.7, '#f8c8b0', ''], h1r: [1.72, '#dc7c80', 'r'], h2: [1.7, '#f8e4c4', ''], h2r: [1.72, '#7c9cc4', 'r'], h3: [2.4, '#f0b49c', ''], h3r: [2.44, '#b4607c', ''], h3d: [2.44, '#984c70', 'n'], h4: [2.2, '#bcd8dc', ''], h4r: [2.24, '#5c8cb0', ''], hw: [2.5, '#7c6090', 'n'], van: [2.9, '#4c3c68', 'n'], vag: [2.9, '#ffc850', 'n'],
  rw: [3.1, '#ecc0a8', ''], rf2: [3.3, '#c46480', ''], rf2d: [3.3, '#a44c70', 'r'], rf2l: [3.3, '#dc8494', 'r'], stk: [3.35, '#d8907c', ''], std: [3.35, '#b8706c', 'r'], slb: [3.45, '#e8d8d4', ''], sld: [3.45, '#bca4b4', 'r'], pot: [3.42, '#e88c5c', ''], ptd: [3.42, '#bc6450', 'r'],
  rm: [3.2, '#ffdc98', 'r'], rmd: [3.2, '#e8a870', 'n'], rmf: [3.2, '#c07c60', 'n'], pl: [3.3, '#4c9c74', 'n'], pll: [3.3, '#80c480', 'n'], ptp: [3.3, '#d86c60', 'n'], cus: [3.3, '#6880c8', 'n'], cul: [3.3, '#90a8e4', 'n'], lmp: [3.31, '#fff0b4', 'n'], lmk: [3.31, '#8c5468', 'n'], pic: [3.25, '#7cb4c8', 'n'], pif: [3.25, '#a86458', 'n'],
  chk: [3.4, '#e0b4a8', 'r'], hol: [3.4, '#6c4468', 'n'],
  cF1: [3.7, '#f4ece6', ''], cF2: [3.7, '#ccbed0', ''], cF3: [3.7, '#ffffff', ''], cF4: [3.7, '#887890', ''], cF5: [3.7, '#3c94f0', 'n'], cF6: [3.7, '#182450', 'n'], cF7: [3.7, '#d87c90', 'n'], cF8: [3.7, '#e0a0b0', 'n'], cF9: [3.7, '#54445f', 'n'],
  cM1: [3.7, '#f89838', ''], cM2: [3.7, '#d87424', ''], cM3: [3.7, '#fff0d8', ''], cM4: [3.7, '#c8581c', ''], cM5: [3.7, '#6cc044', 'n'], cM6: [3.7, '#1c2418', 'n'], cM7: [3.7, '#e87078', 'n'], cM8: [3.7, '#f8b0a0', 'n'], cM9: [3.7, '#8c3c14', 'n'],
  cK1: [3.7, '#403860', ''], cK2: [3.7, '#2c2448', ''], cK3: [3.7, '#685c90', ''], cK5: [3.7, '#ffd83c', 'n'], cK6: [3.7, '#181020', 'n'], cK7: [3.7, '#c87c94', 'n'], cK8: [3.7, '#8c6484', 'n'], cK9: [3.7, '#9488b8', 'n'],
  rf: [4, '#5c94b0', ''], rfd: [4, '#4c80a0', 'r'], rfl: [4, '#74a8bc', 'r'], rfg: [4.02, '#8cb8c4', 'n'], gut: [4.1, '#d0b8a8', ''],
  prr: [4.4, '#ec7468', ''], prd: [4.4, '#c85460', 'r'], prb: [3.42, '#8c5468', 'n'], wal: [4.5, '#fff0d8', ''], wad: [4.5, '#ecd0c0', 'r'], sil: [4.62, '#fffaf0', ''], shu: [4.7, '#58a8a0', ''], shd: [4.7, '#40888c', 'r'], vnt: [4.55, '#8c6478', 'n'], drr: [4.8, '#f07868', ''], drd: [4.8, '#cc5860', 'r'], drl: [4.8, '#ff9c84', 'r'] };
var mats = {}, pal = {}, gl = {}, DEP = {};
(function () {
  var nm, h, q, f; for (nm in PAP) { q = PAP[nm]; f = { g: q[0] < 0.1 ? 1 : q[0] < 0.9 ? 0.12 : 0 }; DEP[nm] = q[0]; if (q[2]) f.nc = f.nr = 1; if (q[2] === 'n') f.ns = 1; mats[nm] = [q[0], '#ffffff', '#ffffff', '#ffffff', f]; }
  mats.b1[4].g = 0.3; mats.sea[4].g = 0.35; mats.cat[4].g = 0.16;
  WXN.forEach(function (wx, n) {
    var P = pal[wx] = {}, dull = [0, 0.1, 0.12, 0.03, 0.26, 0, 0, 0.06, 0.2, 0.04, 0.16, 0.05][n], o, e, ov, c, d, ct;
    function put(nm, h, c) { (P[nm] || (P[nm] = ['#ffffff', '#ffffff', '#ffffff']))[h] = hx(c); }
    for (h = 0; h < 3; h++) {
      e = SC[wx][h]; ov = e.o || [mix(e.s, e.b, 0.5), mix(e.s, e.b, 0.3)]; o = e.o || n === 7 ? 0 : 1;
      put('nul', h, e.s); put('sk0', h, mix(e.s, e.g, [0.6, 0.62, 0.4][h] * o)); put('sk1', h, mix(e.s, e.g, [0.34, 0.34, 0.22][h] * o)); put('sk2', h, mix(e.s, e.g, [0.14, 0.13, 0.08][h] * o)); put('sk3', h, e.o ? e.s : mix(e.s, e.b, [0.06, 0.14, 0.16][h] * o));
      put('cl1', h, e.c1 || (e.o ? ov[0] : mix(e.s, e.g, 0.5))); put('cl3', h, e.c3 || (e.o ? ov[1] : mix(e.s, e.g, 0.3))); put('cl2', h, e.c2 || (e.o ? mix(ov[0], e.k, 0.15) : mix(e.s, e.b, 0.5)));
      put('ov1', h, ov[0]); put('ov2', h, ov[1]); for (var ti = 1; ti < 6; ti++) put('th' + ti, h, SC.lightning[h]['c' + ti]);
      put('b1', h, mix(e.b, e.s, 0.3)); put('sea', h, e.r);
      for (nm in PAP) { c = PAP[nm][1]; if (!c) continue; d = DEP[nm]; ct = d === 3.7; o = d > 1.1 && d < 1.5 ? mix(c, e.b, n === 7 ? 0.8 : 0.62) : d < 2.3 && d > 1.5 ? mix(c, e.b, n === 7 ? 0.5 : 0.36) : d < 3 ? mix(c, e.b, n === 7 ? 0.3 : 0.18) : mix(c, e.b, ct ? 0.03 : n === 7 ? 0.14 : h ? 0.08 : 0.03 + dull * 0.4);
        o = mix(o, e.k, ct ? (/^cK/.test(nm) && nm !== 'cK5' ? 0.03 : /5$/.test(nm) ? 0.04 : [dull * 0.35, 0.14, 0.2][h]) : d < 1.5 ? [dull * 0.4, 0.14, 0.12][h] : d > 3.15 && d < 3.32 && d !== 3.3 || d === 3.3 && !/^rf2/.test(nm) ? [0.05 + dull * 0.3, 0.3, 0.36][h] : [dull * 0.7, 0.3, 0.36][h]);
        if (ct && /^cK[123]/.test(nm) && h) o = mix(o, e.b, h === 1 ? 0.12 : 0.08); put(nm, h, o); }
    }
    gl[wx] = { x: [SX0 + 0.01, SX0 + 0.01, SX0 + 0.01], y: [SY0 + 0.01, DY0 + 0.01, SY0 + 0.01], r: 92.01, c: [SC[wx][0].g, SC[wx][1].g, SC[wx][2].g], s: GS[n] };
  });
  for (nm in mats) for (h = 0; h < 3; h++) { if (!pal.clear[nm]) throw new Error('no colour ' + nm); mats[nm][h + 1] = pal.clear[nm][h]; }
})();
var RBC = RB.map(function (c) { return C(c); }), OV0 = [-14, -14, -14, -14, -14, 0.6], OVP = [new Float64Array(6), new Float64Array(6)];
world({
  id: 'rooftopcats', noBank: true, ownWx: true, ud: 5, name: 'Rooftop Cats', how: 'Three very different cats on the crooked roofs of a harbour town before a big sun or moon: they bask, wash and leap the street gap, follow a patch of sun, leave paw prints in the snow, sit in the lamplit dormer when it pours, and bristle at a far thunderstorm; an owl calls on clear nights',
  mats: mats, pal: pal, gl: gl, sh: [1, 1, 0.7], rc: '#fff4f8',
  build: BUILD,
  init: function (S, M) {
    var k = S.k0, h = k.el < -0.08 ? 2 : k.el < 0.42 ? 1 : 0, w = S.wi, i, r; S.H = h; S.bg = 1e9;
    ['rn', 'fk2', 'hs', 'sp2', 'Ld', 'Gd', 'P', 'G', 'rg', 'hp', 'lf2', 'wl', 'prt', 'pg'].forEach(function (q) { S[q] = []; });
    for (i = 0; i < 12; i++) { r = i === w ? 1 - E7 : E7; S.Ld.push(r); S.Gd.push(r); S.P.push(r); S.G.push(r); }
    S.wd = E7; S.fsh = E7; S.sno = E7; S.rbt = -1 - E7; S.rbv = E7; S.wet = false; S.dsc = [SX0 + E7, SY0 + E7, 1 - E7, 70 + E7, 1 - E7]; S.rnf = S.snf = S.hlf = E7; S.gst = E7; S.sht = (w === 4 ? 1 : 0) + E7; S.va = E7; S.lamp = LAMPT(w, h) + E7;
    for (i = 0; i < NW; i++) S.wl.push((h ? 1 : LAMPT(w, 0) > 0.6 && i % 3 ? 1 : 0) + E7);
    for (i = 0; i < 3; i++) S.pg.push({ st: w === 1 && h < 2 ? 2 : 0, t: E7 + i * 0.7, u: E7, n: i, w: 6 + i * 0.6, s: 15 + i * 0.35, fx: [132, 60, 134][i], fy: [6, -9, 20][i], ox: [52, 66, 138][i], oy: [-9, -12, -6][i] }); S.owl = { st: 0, t: 9 + E7, u: E7, n: 0, w: 12, s: 16, fx: 88, fy: -14, ox: 140, oy: 2 };
    for (i = 0; i < 110; i++) S.rn.push({ x: rR(-20, 130), y: rR(-6, 64), on: false, d: i % 3, s: rR(0.85, 1.15) }); for (i = 0; i < 64; i++) S.fk2.push({ x: rR(-6, 130), y: rR(-4, 56), on: w === 3 || w === 10 && i % 3 === 0, d: rU(), ph: rR(0, 6) }); for (i = 0; i < 26; i++) S.hs.push({ x: rR(2, 126), y: rR(-60, 30), v: 74.001, vx: 1.001, b: 0, on: w === 9, w: E7 });
    r = rng(23); for (i = 0; i < 110; i++) S.hp.push([m_floor(r() * 126), r(), r()]);
    if (w === 3) for (i = 0; i < 8; i++) S.prt.push([57 + i * 3.2, 51, 0.3 + i * 0.06]); CASTIN(S);
  },
  dyn: function (k, S, M) { TOWN(k, S, M); },
  post: function (k, S, M) { POST(k, S, M); },
  ev: [{ id: 'shootingstar', mean: 500, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var p = e.p, a = env(p, 0.2, 0.6), i; for (i = 0; i < 12; i++) pd(98 - p * 34 + i, 5 + p * 9 - i * 0.35, 0.3, '#ffffff', a * (1 - i / 12)); } }]
});
function ap(v, t, d) { return v < t ? m_min(t, v + d) : m_max(t, v - d); }
function hour(S, w3) { var h = S.H; return S.H = w3[2] > (h === 2 ? 0.35 : 0.45) ? 2 : w3[0] > (h === 0 ? 0.4 : 0.6) ? 0 : 1; }
function blend(o, c, a) { fb[o] += (c[0] - fb[o]) * a; fb[o + 1] += (c[1] - fb[o + 1]) * a; fb[o + 2] += (c[2] - fb[o + 2]) * a; }
function MIX3(f, S, w3) { var i, h, r = [0.1, 0.1, 0.1], c, s = 1e-7, w; for (i = 0; i < 12; i++) if (S.W[i] > 0.02) for (h = 0; h < 3; h++) { w = S.W[i] * w3[h]; if (w < 0.01) continue; c = f(i, h); r[0] += c[0] * w; r[1] += c[1] * w; r[2] += c[2] * w; s += w; } return [r[0] / s, r[1] / s, r[2] / s]; }
function SCOL(k, S, w3) { return MIX3(function (i, h) { return C(SC[WXN[i]][h][k]); }, S, w3); }
function PCOL(nm, S, w3) { return MIX3(function (i, h) { return C(pal[WXN[i]][nm][h]); }, S, w3); }
function TEAR(x0, by, L, sd, m, g) { /* one torn sheet of paper: steps of [width, height] over an uneven base */ var i, j, x = 0, h = 0, t, b; for (i = 0; i < L.length; i++) for (j = 0; j < L[i][0]; j++, x++) { t = L[i][1]; h = x ? h + clamp(t - h, -g, g) : t; b = by - m_floor(hsh(m_floor(x / 4) * 5.1 + sd) * 1.8); t = m_round(h + (hsh(m_floor(x / 2) * 3.7 + sd) > 0.6 ? 1 : 0)); if (t > 0) zr(x0 + x, by - t, 1, m_max(1, b - by + t), m); } }
function OVER(S, T, M) { var l, i, j, w, a, x, y, b, v, m, d, u, hi; for (l = 0; l < 2; l++) { a = OVP[l]; for (j = 0; j < 6; j++) a[j] = 0; for (i = 0; i < 12; i++) { w = OVC[i] ? OVC[i][l] : OV0; for (j = 0; j < 6; j++) a[j] += S.W[i] * w[j]; } hi = m_max(a[0], a[1], a[2], a[3], a[4]); if (hi < -6) continue; m = l ? M.ov1 : M.ov2; d = DD[m]; for (x = 0; x < W; x++) { v = x + T * (l ? 1.6 : 1) + l * 70; j = x >> 5; u = (x - j * 32) / 32; u = u * u * (3 - 2 * u); b = m_round(a[j] + (a[j + 1] - a[j]) * u + a[5] * (torn(v * 0.42) + 0.5 * torn(v * 0.17 + 40))); if (b > 45) b = 45; for (y = 0; y < b; y++) { i = pI(x, y); if (DD[B[i]] <= d) B[i] = m; } } } }
function L_LOW(c, a, x0, y0, rx, ry) { var x, y, u, o; for (y = 4; y < 47; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { if (DD[B[pI(x, y)]] > 0.3) continue; u = 1 - m_sqrt((x - x0) * (x - x0) / (rx * rx) + (y - y0) * (y - y0) / (ry * ry)); if (u > 0) blend(o, c, a * m_min(1, u * 1.4)); } }
function L_PATCH(cx, cy, c, a) { var x, y, u; for (y = 0; y < 46; y++) for (x = m_ceil(cx - 26); x < cx + 26; x++) { u = 1 - ((x - cx) * (x - cx) + (y - cy) * (y - cy) * 1.6) / 640; if (u > 0 && SKYM[B[pI(x, y)]]) blend((y * W + x) * 3, c, a * u * u); } }
function L_BOW(v) { var x, y, u; for (y = 3; y < 47; y++) for (x = 44; x < 128; x++) { u = m_sqrt((x - 96) * (x - 96) + (y - 58) * (y - 58)) - 40; if (u >= 0 && u < 7.5) pd2(x, y, 1.35, RBC[m_floor(u / 1.25)], v * 0.6); } }
function RAINBOW(S, w3, dt) { var P = S.P, q, wi = S.wi, ok = wi === 0 || wi === 6; if (WET[WXN[wi]]) { if (P[wi] > 0.5) S.wet = true; } else if (S.wet && P[2] + P[8] + P[9] + P[10] < 0.15) { S.wet = false; if (w3[0] > 0.8 && ok && S.rbt < 0) S.rbt = 0; } if (S.rbt >= 0) { S.rbt += dt; q = !ok || w3[0] < 0.7; if (q) S.rbv = m_max(0, S.rbv - dt * 0.2); else S.rbv = m_min(S.rbv + dt * 0.18, smooth01(S.rbt, 0, 6) * (1 - smooth01(S.rbt, 80, 90))); if (S.rbt > 91 || q && S.rbv <= 0) { S.rbt = -1; S.rbv = 0; } else L_BOW(S.rbv); } }
function F_RING(S, dt, hi) { var i, a, u, q; for (i = S.rg.length - 1; i >= 0; i--) { q = S.rg[i]; q[2] += dt; if (q[2] > 0.45) { S.rg.splice(i, 1); continue; } a = 1 - q[2] / 0.45; u = 1 + m_round(q[2] * 5); y = q[1] - 1 - (q[2] < 0.25 && q[1] < 58 ? 1 : 0); pd2(q[0] - u, y, 99, hi, a * 0.7); pd2(q[0] + u, y, 99, hi, a * 0.7); } var y; }
function F_SPL(S, dt, hi) { var i, q; for (i = S.sp2.length - 1; i >= 0; i--) { q = S.sp2[i]; q.t += dt; q.vy += 70 * dt; q.x += q.vx * dt; q.y += q.vy * dt; if (q.t > 1.3 || q.y > (q.g || 57)) { S.sp2.splice(i, 1); continue; } pd2(q.x, q.y, 99, q.c || hi, 1 - q.t * 0.6); if (q.c) pd2(q.x + 1, q.y, 99, q.c, 0.9 - q.t * 0.6); } }
function PLUME(x0, y, L, e, a, lean) { var i, j, h; if (e < 0.03) return; for (i = 0; i < L.length; i++) { h = L[i] * e; for (j = 0; j < h; j++) pd2(x0 + i + (i - L.length / 2) * j * 0.07 + lean * j, y - j, 99, WHT, a * (j > h - 2 ? 0.55 : 0.92) * (hsh(i * 3.1 + j * 1.7 + m_floor(e * 6)) > 0.2 ? 1 : 0.4)); } }
/* ---- the cats: a skeleton of a few points, drawn with each cat's own build, coat and hand-drawn head ----
   pose: 0 hip x y r, 3 chest x y r, 6 arch, 7 middle r, 8 head x y, 10 near fore paw, 12 far fore paw, 14 near hind paw, 16 far hind paw, 18 three tail points, 24 haunch r, 25 legs hidden, 26 tail in front, 27 belly shown */
var PZ = {
  stand: [-5.6, 7.4, 3, 4.6, 7.6, 3, 0, 2.9, 9.4, 11.6, 5, 0, 7, 0, -6, 0, -4, 0, -13, 8, -15, 12, -13, 17, 3.2, 0, 0, 0],
  sit: [-2.6, 3.9, 3.7, 1.7, 8.4, 2.9, 0.7, 3.4, 3.4, 13.8, 3.6, 0, 5.4, 0, 2, 0, 3.2, 0, -9, 0, -12, 2, -13.5, 5, 4, 0, 0, 0],
  loaf: [-4.6, 3.6, 3.7, 3.4, 3.8, 3.7, 0.5, 3.9, 6.8, 8.2, 7, 0.6, 8, 0.6, 0, 0.3, 1, 0.3, -11, 0, -8, -0.3, -1, 0.8, 4, 1, 1, 0],
  bask: [-6, 2.7, 3.1, 4.2, 2.9, 3, 0, 3.1, 9.6, 5, 8, -2.4, 10.5, -1.4, -1.5, -2.6, -4, -2.8, -12, 2, -13, -3, -10.5, -7, 3.2, 0, 0, 1],
  curl: [-3.6, 3.7, 4, 2.8, 3.5, 3.9, 0.8, 4, 5, 3.7, 4, 0.4, 5, 0.4, 0, 0.3, 1, 0.3, -10, 0, -4, -0.6, 3.6, 0.2, 4.4, 1, 1, 0],
  crouch: [-5.8, 5.2, 3.3, 4.8, 4.5, 3, -0.4, 3, 10, 7.4, 6.4, 0, 8.6, 0, -4.4, 0, -2.4, 0, -12, 4, -16, 2, -20, 3, 3.7, 0, 0, 0],
  stretch: [-5, 8.6, 3, 4.6, 4.2, 2.8, -0.8, 2.7, 9, 6.6, 10.4, 0, 12, 0, -6, 0, -4.2, 0, -9.5, 13, -13, 16, -11, 20, 3.1, 0, 0, 0],
  wash: [-2.6, 3.9, 3.7, 1.7, 8.2, 2.9, 0.9, 3.4, 4.6, 12.4, 7, 7.6, 4.4, 0, 2, 0, 3.2, 0, -9, 0, -12, 1, -14, 3, 4, 0, 0, 0],
  arch: [-4.6, 7.4, 2.9, 3.8, 7.2, 2.9, 3.4, 2.9, 8.4, 9.2, 4.6, 0, 6.4, 0, -4.4, 0, -2.6, 0, -8.5, 12, -11, 15, -9, 20, 3.1, 0, 0, 0],
  paw: [-5.6, 7.2, 3, 4.6, 7.8, 3, 0, 2.9, 9, 11.8, 9.4, 4.6, 5.4, 0, -6, 0, -4, 0, -13, 9, -16, 12, -15, 16, 3.2, 0, 0, 0],
  bat: [-2.8, 3.9, 3.7, 1.4, 8.6, 2.9, 0.5, 3.4, 3, 14, 7.4, 11.4, 4.6, 0, 2, 0, 3.2, 0, -9, 0, -12, 2, -13.5, 5, 4, 0, 0, 0],
  gather: [-4.6, 4.2, 3.4, 4.6, 5.6, 3, 0.4, 3.2, 9.6, 9.6, 5.4, 0, 7, 0, -2.6, 0, -1, 0, -11, 5, -15, 5, -18, 8, 3.8, 0, 0, 0],
  fly: [-6.4, 6.6, 2.8, 5, 8.4, 2.8, -0.3, 2.6, 10.4, 11.6, 12.4, 7.6, 11, 5, -13, 3.6, -11.4, 2.4, -14, 9, -18, 10.5, -21, 9.6, 2.9, 0, 0, 0],
  land: [-5, 9, 2.9, 4.6, 6, 2.9, 0.4, 2.8, 9.2, 8.6, 8, 0, 9.6, 0, -4.6, 3, -2.8, 4, -11, 13, -14, 16, -13, 20, 3.1, 0, 0, 0]
};
var NPZ = 28;
/* heads look to the right, three-quarter; f: to the front, b: from behind. 1 coat 2 shade 3 light 4 mark 5 eye 6 pupil 7 nose 8 inner ear */
var CATS = {
  F: { z: 0.84, fat: 1.12, leg: 2, tw: 2.1, shag: 1.1, hy: 0, /* long-haired, pale with grey points */
    s: ['.4.....4.', '.44...44.', '.484.484.', '.1144411.', '111444441', '111444444', '111564456', '311444474', '33331433.', '.33333...'],
    f: ['.4.....4.', '.44...44.', '.484.484.', '.1144411.', '114444411', '114444411', '115644651', '311474113', '333343333', '.3333333.'],
    b: ['.4.....4.', '.44...44.', '.444.444.', '.1144411.', '111444111', '111141111', '111111111', '311111113', '333313333', '.3333333.'] },
  M: { z: 0.96, fat: 1.26, leg: 2, tw: 1.5, shag: 0, hy: 0, /* big orange tabby with broad cheeks */
    s: ['.1......1..', '.181..181..', '.1114141111', '111141411111'.slice(0, 11), '11156111561', '41155111551', '11111133733', '41111333333', '.1111133331', '..1111111..'],
    f: ['.1.......1.', '.181...181.', '.111414111.', '11114141111', '11561116511', '41551115514', '11113731111', '41133333114', '.113333311.', '...11111...'],
    b: ['.1.......1.', '.111...111.', '.111414111.', '11114141111', '11114141111', '41111411114', '11111411111', '41111111114', '.111111111.', '...11111...'] },
  K: { z: 0.88, fat: 0.84, leg: 1, tw: 1, shag: 0, hy: 0.6, /* slim black shorthair with tall ears */
    s: ['.1....1..', '.11...11.', '.181.181.', '.1111111.', '111111111', '111561156', '111551155', '.11111171', '..111111.', '...1111..'],
    f: ['.1.....1.', '.11...11.', '.181.181.', '.1111111.', '111111111', '155111551', '156111651', '.1111711.'.replace('1111711', '1117111'), '..11111..', '...111...'],
    b: ['.1.....1.', '.11...11.', '.111.111.', '.1111111.', '111111111', '111111111', '111111111', '.1111111.', '..11111..', '...111...'] }
};
var CLIM = 9, DCAT = 3.7;
function zk(x, y, m) { if (x < 0 || y < 0 || x >= W || y >= H) return; var i = y * ST + x + PO; if (DD[B[i]] <= CLIM) B[i] = m; }
function zkl(x0, y0, x1, y1, m, th) { var n = m_max(1, m_ceil(m_max(m_abs(x1 - x0), m_abs(y1 - y0)))), i, x, y; for (i = 0; i <= n; i++) { x = m_round(x0 + (x1 - x0) * i / n - (th - 1) / 2); y = m_round(y0 + (y1 - y0) * i / n - (th - 1) / 2); zk(x, y, m); if (th > 1) { zk(x + 1, y, m); zk(x, y + 1, m); zk(x + 1, y + 1, m); } } }
/* a leg: hip or shoulder, a bent joint, the paw. bend < 0: elbow back, > 0: knee forward */
function LEG(x0, y0, x1, y1, L, bend, m, mp, th) { var dx = x1 - x0, dy = y1 - y0, d = m_sqrt(dx * dx + dy * dy) + 0.001, h = d < L ? m_sqrt(L * L - d * d) * 0.5 : 0, kx = (x0 + x1) / 2 - dy / d * h * bend, ky = m_min((y0 + y1) / 2 + dx / d * h * bend, m_max(y0, y1) - 1); zkl(x0, y0, kx, ky, m, 2); zkl(kx, ky, x1, y1 - 0.5, m, th); x1 = m_round(x1 - 0.5); y1 = m_round(y1 - 0.5); zk(x1, y1, mp); zk(x1 + (bend < 0 || 1 ? FDIR : 0), y1, mp); }
var FDIR = 1, TFT = new Float32Array(64); (function () { for (var i = 0; i < 64; i++) TFT[i] = hsh(i * 3.7 + 1.3); })();
/* one tapering part of the body between two points; coat by the place along it (u) and across it (v, 1 = back) */
function PART(kd, m1, m2, m3, m4, ax, ay, ra, bx, by, rb, u0, u1, sh, wd, side, neck) {
  var x0 = m_floor(m_min(ax - ra, bx - rb) - sh - 1), x1 = m_ceil(m_max(ax + ra, bx + rb) + sh + 1), y0 = m_floor(m_min(ay - ra, by - rb) - sh - 1), y1 = m_ceil(m_max(ay + ra, by + rb) + sh + 1), dx = bx - ax, dy = by - ay, l2 = dx * dx + dy * dy + 0.001, x, y, t, px_, py_, r, d, u, v, m, e, sg = dx < 0 ? -1 : 1, ln = m_sqrt(l2);
  for (y = y0; y <= y1; y++) for (x = x0; x <= x1; x++) {
    px_ = x + 0.5 - ax; py_ = y + 0.5 - ay; t = (px_ * dx + py_ * dy) / l2; t = t < 0 ? 0 : t > 1 ? 1 : t; r = ra + (rb - ra) * t; px_ -= dx * t; py_ -= dy * t; d = m_sqrt(px_ * px_ + py_ * py_); e = r;
    if (sh > 0.05 && d > r - 0.6) { m = m_floor((u0 + (u1 - u0) * t) * 13 + (px_ * dy - py_ * dx > 0 ? 20 : 0) + m_floor(px_ * 0.5 * (t === 0 || t === 1 ? 1 : 0)) + 40) & 63; e = r + sh * (TFT[m] * 1.7 - 0.45) * (wd > 0.05 && px_ * wd < 0 ? 0.5 : 1); }
    if (d > e) continue; u = u0 + (u1 - u0) * t; v = (sg * (px_ * -dy + py_ * dx) / ln) / -r; if (ln < 0.5) v = -py_ / r;
    if (kd === 1) { m = v < -0.62 && !neck || side > 0.5 && v < 0.05 ? m3 : v > (side > 0.5 ? 0.15 : -0.35) && (u * 7.4 + v * 0.35 + 20) % 1 < 0.36 && u > 0.04 ? m4 : v < -0.3 ? m2 : m1; if (neck && v < 0.05) m = m3; }
    else if (kd === 0) m = v > 0.42 ? m3 : v < -0.4 && side < 0.5 ? m2 : neck && v < 0.2 ? m3 : m1;
    else m = v > 0.5 ? m3 : v < -0.45 ? m2 : m1;
    zk(x, y, m);
  }
}
function HAUNCH(kd, m1, m2, m3, m4, cx, cy, r, f) { var x, y, d, u; for (y = m_floor(cy - r); y <= cy + r; y++) for (x = m_floor(cx - r); x <= cx + r; x++) { u = (x + 0.5 - cx) * f; d = u * u + (y + 0.5 - cy) * (y + 0.5 - cy); if (d > r * r) continue; zk(x, y, d > (r - 1.05) * (r - 1.05) && u > 0.2 && y < cy + r * 0.6 ? m2 : kd === 1 && y < cy + 1 && (m_floor(u * 0.5 + (y - cy) * 0.5 + 9) & 1) && d < r * r * 0.7 ? m4 : m1); } }
function TAIL(c, kd, p, m1, m2, m4, bx, by, x0, z, f, y0, pf, T, wd) {
  var i, n = 15, t, q, x, y, r, w = c.tw * (1 + 0.8 * pf), j, k, a = bx, b = by, t1x = x0 + p[18] * z * f, t1y = y0 - p[19] * z, t2x = x0 + p[20] * z * f, t2y = y0 - p[21] * z, t3x = x0 + p[22] * z * f, t3y = y0 - p[23] * z;
  for (i = 0; i <= n; i++) { t = i / n; q = 1 - t; x = q * q * q * bx + 3 * q * q * t * t1x + 3 * q * t * t * t2x + t * t * t * t3x; y = q * q * q * by + 3 * q * q * t * t1y + 3 * q * t * t * t2y + t * t * t * t3y;
    r = kd === 0 ? w * (0.55 + 0.75 * m_sin(PI * m_min(1, t * 0.86 + 0.08))) : kd === 1 ? w * (1.05 - 0.25 * t) : w * (0.95 - 0.2 * t); if (pf > 0.1) r += pf * 0.5 * TFT[i * 5 & 63];
    var ms = kd === 1 ? (i % 4 < 2 ? m4 : m1) : kd === 0 ? (t > 0.25 ? m4 : m1) : m1;
    if (r < 1.2) { zk(m_round(x - 0.5), m_round(y - 0.5), ms); if (kd !== 2 || pf > 0.2) zk(m_round(x - 0.5), m_round(y - 0.5) + 1, ms); else if (i < 6) zk(m_round(x - 0.5), m_round(y - 0.5) + 1, m2); }
    else for (j = m_floor(y - r); j <= y + r; j++) for (k = m_floor(x - r); k <= x + r; k++) if ((k + 0.5 - x) * (k + 0.5 - x) + (j + 0.5 - y) * (j + 0.5 - y) <= r * r) zk(k, j, ms); }
}
function HEAD(c, L, x, y, f, view, lid, ear) {
  var R = view === 1 ? c.f : view === 2 ? c.b : c.s, h = R.length, w = R[0].length, i, j, ch, xx, yy, er = h === 10 && w === 11 ? 2 : 3; x = m_round(x - w / 2); y = m_round(y - h / 2 - 1);
  for (j = 0; j < h; j++) { for (i = 0; i < w; i++) { ch = R[j].charCodeAt(i) - 48; if (ch < 1) continue; xx = f < 0 ? w - 1 - i : i; yy = j;
      if (j < er && ear > 0.35) { if (j < 1 || j === 1 && er > 2 && ear > 0.7) continue; if (ear > 0.7) { xx += (f < 0 ? 1 : -1) * (i < w / 2 ? 1 : 0); } }
      if ((ch === 5 || ch === 6) && lid > 0.3) ch = lid > 0.7 ? (R[j + 1] && (R[j + 1].charCodeAt(i) - 48 === 5 || R[j + 1].charCodeAt(i) - 48 === 6) ? 1 : 9) : R[j + 1] && R[j + 1].charCodeAt(i) - 48 === 5 ? 9 : ch;
      zk(x + xx, y + yy, L[ch]); } }
}
/* a: x y (feet), fs facing -1..1, P pose, lid, ear, hv head view, pf fur on end, wd wind; L colours */
function DRAWCAT(id, L, x, y, fs, P, lid, ear, hv, hf, pf, wd, T) {
  var c = CATS[id], kd = id === 'F' ? 0 : id === 'M' ? 1 : 2, z = c.z, f = fs, r = z * c.fat, m1 = L[1], m2 = L[2], m3 = L[3], m4 = L[4], sh = c.shag * z + pf * 0.9 + (wd > 0.05 ? 0.35 * wd : 0), lg = 9.6 * z, lf = 8 * z, th = c.leg,
    hx = x + P[0] * z * f, hy = y - P[1] * z, cx = x + P[3] * z * f, cy = y - P[4] * z, mx = (hx + cx) / 2, my = (hy + cy) / 2 - P[6] * z, hdx = x + P[8] * z * f, hdy = y - (P[9] + c.hy) * z, rh = P[2] * r, rc = P[5] * r, rm = P[7] * r, bx = hx - rh * 0.8 * f, by = hy + rh * 0.1, leg = P[25] < 0.6, mp = kd === 2 ? m1 : m3, ml = kd === 0 ? m4 : m1;
  FDIR = f < 0 ? -1 : 1; if (kd === 0) mp = m4;
  if (P[26] < 0.5) TAIL(c, kd, P, m1, m2, m4, bx, by, x, z, f, y, pf, T, wd);
  if (leg) { LEG(hx + 1 * f, hy + 1, x + P[16] * z * f, y - P[17] * z, lg, 1 * FDIR, m2, m2, th); LEG(cx + 0.8 * f, cy + 1, x + P[12] * z * f, y - P[13] * z, lf, -0.7 * FDIR, m2, m2, th); }
  PART(kd, m1, m2, m3, m4, hx, hy, rh, mx, my, rm, 0, 0.5, sh, wd, P[27], false); PART(kd, m1, m2, m3, m4, mx, my, rm, cx, cy, rc, 0.5, 1, sh, wd, P[27], false);
  PART(kd, m1, m2, m3, m4, cx, cy, rc * 0.92, hdx - 0.8 * f, hdy + 1, 2.5 * r, 1, 1.2, sh * 0.8, wd, 0, true);
  if (leg) LEG(cx, cy + 1, x + P[10] * z * f, y - P[11] * z, lf, -0.7 * FDIR, kd === 0 ? m1 : m1, mp, 2);
  if (P[27] < 0.5) HAUNCH(kd, m1, m2, m3, m4, hx + 0.4 * f, hy + 0.7, P[24] * r, f); 
  if (leg) LEG(hx + (P[27] > 0.5 ? 1 : -0.4) * f, hy + 1.6, x + P[14] * z * f, y - P[15] * z, lg * 0.92, 0.9 * FDIR, m1, mp, 2);
  if (P[26] >= 0.5) TAIL(c, kd, P, m1, m2, m4, bx, by + 1, x, z, f, y, pf, T, wd);
  HEAD(c, L, hdx, hdy, hf, hv, lid, ear);
}
/* ---- the fixed town ---- */
var G0Y = new Int8Array(128); (function () { for (var x = 0; x < 128; x++) G0Y[x] = x < 42 ? 51 : x < 50 ? 51 : x < 60 ? 52 : x < 74 ? 52 : x < 80 ? 51 : 50; })(); /* the ridge sags a little */
var G1 = 47, G2 = 31;
function GROUND(sf, x) { return sf === 0 ? G0Y[clamp(m_round(x), 0, 127)] : sf === 1 ? G1 : G2; }
function GABLE(x0, x1, yw, px_, py_, m, r) { var y, x, a, b, t; zr(x0 + 1, yw, x1 - x0 - 1, 64 - yw, m); for (y = py_; y <= yw; y++) { t = (y - py_ + 0.4) / (yw - py_ + 0.4); a = m_round(px_ + (x0 - 1 - px_) * t); b = m_round(px_ + (x1 + 1 - px_) * t); for (x = a; x <= b; x++) zs(x, y, x < a + 2 || x > b - 2 ? r : m); } }
function LEANR(x0, x1, y0, y1, yb, r, d) { /* a roof seen from its side, a little crooked: ridge from y0 (left) to y1 (right) */ var x, y, t; for (x = x0; x <= x1; x++) { t = m_round(y0 + (y1 - y0) * (x - x0) / (x1 - x0)); for (y = t; y < yb; y++) zs(x, y, (y - t) % 3 === 2 ? d : r); } }
var WINS = [[90, 50, 2, 3], [94, 50, 2, 3], [90, 56, 2, 3], [94, 57, 2, 3], [60, 46, 2, 2], [65, 46, 2, 2], [72, 49, 2, 2], [83, 48, 2, 2], [101, 58, 2, 3], [109, 59, 2, 3], [117, 58, 2, 3]], NW = WINS.length;
var DRY = null, TOPY = new Float32Array(128);
function BUILD(M) {
  var x, y, i, q, a, b, t; zr(0, 0, W, H, M.sk3);
  /* far shore and harbour */
  zh(function (x) { return x < 96 ? 41.5 - 2.6 * gs(x, 60, 9) - 1.2 * gs(x, 50, 6) + (x > 66 ? 9 : 0) : 39 - 3 * gs(x, 112, 14); }, M.b1); zr(40, 43, 60, 12, M.sea);
  zr(80, 43, 9, 1, M.cad); zr(83, 35, 2, 8, M.lh); zr(83, 38, 2, 1, M.lhr); zr(83, 41, 2, 1, M.lhr); zr(83, 33, 2, 2, M.bts); zr(82, 32, 4, 1, M.lhr);
  /* cathedral: two uneven towers, a nave, a dome */
  zr(89, 27, 4, 20, M.cat); zr(92, 27, 1, 20, M.cad); for (i = 0; i < 8; i++) zr(91 - m_round(i * 0.3), 19 + i, m_round(i * 0.6) + 1, 1, i < 1 ? M.cad : M.cat); zr(99, 29, 4, 18, M.cat); zr(102, 29, 1, 18, M.cad); for (i = 0; i < 7; i++) zr(101 - m_round(i * 0.32), 22 + i, m_round(i * 0.6) + 1, 1, M.cat); zr(93, 34, 6, 13, M.cat); for (i = 0; i < 4; i++) zr(96 - [1, 2, 3, 3][i], 30 + i, [2, 4, 6, 6][i], 1, M.cad); zr(95, 28, 2, 2, M.cat); zr(90, 30, 1, 3, M.cwn); zr(100, 32, 1, 3, M.cwn); zr(95, 37, 2, 2, M.cwn);
  /* roofs between: far ones low, so that sea and sun stay open */
  GABLE(48, 56, 45, 52, 40, M.h2, M.h2r); LEANR(66, 82, 47, 46, 50, M.h1r, M.h1r); zr(67, 50, 15, 5, M.h1); LEANR(76, 90, 48, 47, 51, M.h4r, M.h4r); zr(77, 51, 14, 5, M.h4); zr(80, 45, 2, 3, M.h4); 
  GABLE(57, 69, 46, 62, 39, M.h3, M.h3r); zr(67, 41, 2, 5, M.h3d); 
  /* the vane's post on that gable */
  zr(62, 28, 1, 12, M.van); zr(61, 37, 3, 1, M.van); zr(61, 32, 3, 1, M.vag);
  /* the house across the street, seen down the gap */
  LEANR(86, 100, 45, 44, 49, M.h3r, M.h3d); zr(87, 49, 12, 15, M.h3); zr(87, 54, 12, 1, M.h3r);
  /* right-hand house */
  zr(98, 47, 30, 17, M.rw); for (y = 47; y < 57; y++) for (x = 98 - m_floor((y - 47) / 4); x < 128; x++) { q = (y - 47) % 3; zs(x, y, y > 55 ? M.rf2l : q === 2 ? M.rf2d : (x * 7 + y * 5) % 23 < 3 ? M.rf2l : M.rf2); }
  for (y = 34; y < 50; y++) for (x = 112; x < 126; x++) zs(x, y, (y % 4 === 1 || (x + (y >> 2) * 3) % 6 === 0) ? M.std : M.stk); for (i = 0; i < 4; i++) zr(112 - i, 34 + 3 - i, 1, 1, M.std);
  zr(105, 32, 23, 2, M.slb); zr(105, 31, 23, 1, M.slb); zr(106, 33, 22, 1, M.sld); zr(121, 23, 4, 8, M.pot); zr(124, 23, 1, 8, M.ptd); zr(120, 23, 6, 2, M.pot); zr(125, 23, 1, 2, M.ptd);
  /* the room: pendant lamp, plant, picture, cushion */
  zr(6, 27, 32, 26, M.rm); zr(6, 27, 32, 2, M.rmd); zr(6, 49, 32, 4, M.rmf); zr(6, 27, 1, 24, M.rmd); zr(28, 34, 7, 6, M.pif); zr(29, 35, 5, 4, M.pic); zr(29, 38, 5, 1, M.pll);
  zr(21, 27, 1, 3, M.lmk); zr(20, 30, 3, 1, M.ptp); zr(19, 31, 5, 1, M.ptp); zr(20, 32, 3, 1, M.lmp);
  zr(8, 45, 5, 1, M.ptp); zr(9, 46, 3, 4, M.ptp); [[10, 36, 9], [8, 39, 5], [12, 38, 6], [7, 41, 2], [13, 41, 2]].forEach(function (l, i) { zr(l[0], l[1], 1, l[2], i % 2 ? M.pll : M.pl); }); zr(9, 38, 1, 3, M.pll); zr(11, 40, 1, 3, M.pl);
  zr(17, 48, 13, 2, M.cus); zr(18, 47, 11, 1, M.cul); zr(18, 50, 11, 1, M.cus);
  /* cheek with the cat hole, porch on a bracket */
  zr(42, 28, 4, 25, M.chk); for (y = 38; y < 53; y++) zr(43 - (y < 40 ? 0 : 1), y, y < 39 ? 2 : 4, 1, M.hol);
  for (i = 0; i < 6; i++) zs(46 + i, 38 - i, M.prb);
  for (x = 41; x < 57; x++) { t = m_round(28 + (x - 41) * 0.27); zs(x, t, M.prr); zs(x, t + 1, x % 4 === 1 ? M.prd : M.prr); zs(x, t + 2, M.prd); }
  /* the slate roof with its ridge */
  for (x = 0; x < 90; x++) for (y = G0Y[x]; y < 64; y++) { if (x > 87 + m_floor((y - 50) / 6)) continue; q = (y - G0Y[x]); zs(x, y, q === 0 ? M.rfg : q % 4 === 3 || (x + (m_floor(q / 4) & 1) * 4) % 8 === 0 ? M.rfd : hsh(m_floor((x + (m_floor(q / 4) & 1) * 4) / 8) * 3.1 + m_floor(q / 4) * 7.7) > 0.8 ? M.rfl : M.rf); }
  zr(0, 62, 89, 1, M.gut);
  /* front of the dormer round the pane, gable with a round vent, sill */
  for (y = 13; y < 54; y++) for (x = 1; x < 43; x++) { if (x > 5 && x < 38 && y > 27 && y < 50) continue; if (y < 27 && m_abs(x - 21) > (y - 11) * 1.36) continue; zs(x, y, x > 41 || y === 27 ? M.wad : M.wal); }
  zr(5, 27, 34, 1, M.sil); zr(4, 50, 36, 2, M.sil); zr(5, 28, 1, 22, M.sil); zr(38, 28, 1, 22, M.sil); zr(20, 18, 3, 1, M.vnt); zr(19, 19, 5, 3, M.vnt); zr(20, 22, 3, 1, M.vnt);
  for (i = 0; i < 27; i++) { a = 21 - i; b = 21 + i; t = m_round(10 + i * 0.7); q = m_round(10 + i * 0.66); for (y = 0; y < 4; y++) { zs(a, t + y, y === 0 ? M.drl : y === 3 ? M.drd : M.drr); if (i < 25) zs(b, q + y, y === 3 ? M.drd : (i % 5 === 4 && y > 0) ? M.drd : M.drr); } }
  if (!DRY) { DRY = new Uint8Array(W * H); for (x = 0; x < 128; x++) { for (y = 0; y < 63; y++) if (DD[B[pI(x, y)]] > 2.95) break; TOPY[x] = y > 61 ? 60 : y; for (y = 0; y < 64; y++) { q = DD[B[pI(x, y)]]; if (q >= 3.15 && q < 3.32 && x < 40 || x > 41 && x < 55 && y > 32 && y < 52 && q < 4 || x > 107 && y > 33 && y < 47) DRY[y * W + x] = 1; } } }
}

/* ---- what the cats do: surfaces 0 (room, porch, ridge), 1 (right-hand roof), 2 (slab on the chimney); s:x go there, then poses with seconds; < looks left ----
   poses with an extra: sitb looks away into the distance, situ looks up, fol follows the patch of sun */
var DO = {
  clear: { F: ['0:21 loaf10 sit6 wash6 curl9', '0:49 sitb10 wash6 loaf8', '0:21 loaf10 sit7 curl9'], M: ['0:57 bask13 loaf8 stretch2.4 sit5', '0:71 sitb10 loaf8 wash5', '0:57 curl15 stretch2.4 sitb8'], K: ['2:113 loaf9< sit4< 0:85 sit5< wash5<', '2:113 sit9< loaf4< 1:101 sitb8<', '2:113 sit7< loaf6< 0:85 situ7'] },
  partly: { F: ['0:49 sit5 wash5 loaf6', '0:49 loaf8 sit5', '0:49 sit6 loaf7'], M: ['fol loaf6 sit3', 'fol loaf7', 'fol loaf7'], K: ['2:113 sit7< stretch2.4< loaf8<', '2:113 wash6< sit8<', '2:113 loaf8< situ7<'] },
  windy: { F: ['0:48 loaf9', '0:48 loaf9', '0:48 loaf9'], M: ['0:80 crouch5< bat3< 0:75 crouch5<', '0:75 crouch6< 0:80 bat3< crouch3<', '0:80 crouch7< 0:75 bat3< crouch4<'], K: ['1:114 crouch8< loaf6<', '1:114 loaf8< crouch6<', '1:114 crouch9< loaf6<'] },
  cloudy: { F: ['0:49 wash7 loaf8 sit5', '0:49 sit7 wash6', '0:49 curl12 sit5'], M: ['0:71 loaf9 stretch2.4 0:79 sit6<', '0:71 sitb8 loaf8', '0:71 sit7 loaf9'], K: ['1:102 situ8 crouch5', '1:102 situ7 crouch5', '2:112 loaf8< sit6<'] },
  fog: { F: ['0:21 sit9 wash5', '0:21 sit8 loaf6', '0:21 sit9'], M: ['0:80 sit3 0:57 sit3', '0:80 sitb3 0:57 sit3', '0:80 sit4 0:58 sit4'], K: ['2:113 loaf9< sit6<', '2:113 sit8< loaf5<', '2:113 curl9< sit6<'] },
  rain: { F: ['0:21 sit8 loaf8 wash5', '0:21 loaf8 sit6', '0:21 curl14 sit5'], M: ['0:50 loaf9 sit6', '0:50 sit8 wash5', '0:50 loaf12 sit5'], K: ['1:112 loaf8< wash5<', '1:112 sit7< loaf6<', '1:112 loaf9< sit5<'] },
  downpour: { F: ['0:11 sit9 wash4', '0:11 sit9 wash3', '0:11 sit9 wash4'], M: ['0:21 sit12', '0:21 sit15', '0:21 sit14'], K: ['0:31 sit8 wash4', '0:31 sit9 wash3', '0:31 sit12 wash4'] },
  hail: { F: ['0:21 sit6 bat3', '0:21 bat3 sit7', '0:21 sit6 loaf6'], M: ['0:50 crouch5 sit5', '0:50 sit6 crouch5', '0:50 crouch7 sit4'], K: ['1:112 crouch5< 1:101 paw1.2<', '1:112 sit5< 1:101 paw1.2<', '1:112 crouch6< 1:101 paw1.2<'] },
  sleet: { F: ['0:49 paw3 wash5 sit4', '0:49 wash6 paw3', '0:49 sit6 paw3'], M: ['0:75 paw3 0:83 paw2.6< 0:78 paw2.6', '0:75 paw3 0:83 paw2.6<', '0:75 paw3 sit3 0:83 paw3<'], K: ['1:112 loaf7< paw3< wash4<', '1:112 paw3< sit6<', '1:112 loaf8< paw3<'] },
  snow: { F: ['0:49 bat3 sit4 bat3 loaf5', '0:49 sit5 bat3', '0:49 loaf8 situ5'], M: ['0:74 sit2 0:83 paw2<', '0:74 paw2 0:83 sit3<', '0:74 sit3 0:83 sit3<'], K: ['2:114 curl30<', '2:114 curl30<', '2:114 curl30<'] },
  lightning: { F: ['0:21 sit9 loaf5', '0:21 loaf6 sit8', '0:21 sit9'], M: ['0:50 crouch7 arch5', '0:50 arch6 crouch6', '0:50 crouch8 arch5'], K: ['1:111 arch6< crouch7<', '1:111 crouch7< arch6<', '1:111 arch7< crouch6<'] },
  storm: { F: ['0:10 loaf20', '0:10 loaf20', '0:10 loaf20'], M: ['0:22 sit12', '0:22 sit15', '0:22 sit14'], K: ['0:33 curl20<', '0:33 curl20<', '0:33 curl20<'] } };
var DRO = ['M', 'F', 'K'], IDS = ['F', 'M', 'K'], SPD = { F: 11, M: 12, K: 14 };
(function () { var w, i, h; for (w in DO) for (i in DO[w]) for (h = 0; h < 3; h++) DO[w][i][h] = DO[w][i][h].split(' ').map(function (s) { var m = /^(\d):(\d+)$/.exec(s); if (m) return { k: 1, sf: +m[1], x: +m[2], f: 0, t: 0, p: '', h: 0 }; m = /^fol$/.exec(s); if (m) return { k: 2, sf: 0, x: 0, f: 0, t: 0, p: '', h: 0 }; m = /^([a-z]+)([\d.]+)(<?)$/.exec(s); if (!m) throw new Error('step ' + s); var p = m[1], hv = 0; if (p === 'sitb') { p = 'sit'; hv = 2; } if (p === 'situ') { p = 'sit'; hv = 3; } return { k: 0, sf: 0, x: 0, f: m[3] ? -1 : 1, t: +m[2], p: p, h: hv }; }); })();
var TG = new Float64Array(NPZ);
function POOL(S) { return 76.5 + 6.5 * m_sin(S.T * TAU / 30 + 0.6); }
function SCRIPT(S, id) { return DO[WXN[S.wi]][id][S.H]; }
function CASTIN(S) { /* a world just opened: everybody is in place and settled */
  S.A = {}; IDS.forEach(function (id, n) { var L = SCRIPT(S, id), g = L[0], q = L[1], x = g.k === 2 ? clamp(POOL(S) + g.x, 70, 83) : g.x, i, a = { x: x + E7, y: GROUND(g.sf, x) + E7, sf: g.sf, fs: q.f * (1 - E7), hf: q.f, st: 1, t: n * 1.7 + E7, md: 0, ph: n * 0.3 + E7, u: E7, x0: x + E7, y0: E7, x1: x + E7, y1: E7, ls: g.sf, L: L, P: new Float64Array(NPZ), lid: E7, bl: 2.3 + n * 1.9 + E7, ear: E7, hv: 0, tw: E7, tk: 3 + n * 2.1 + E7, v: E7, pose: q.p, tx: x + E7, wh: g.sf, pr: x + E7, pf: E7, dv: 0, df: 1, dw: E7 }; for (i = 0; i < NPZ; i++) a.P[i] = PZ[q.p][i] + E7; S.A[id] = a; }); }
/* may this cat be at x on surface sf? the order F, M, K never changes; they keep their distance */
function FREE(S, n, sf, x, d) { var a, lo = n ? S.A[IDS[n - 1]] : null, hi = n < 2 ? S.A[IDS[n + 1]] : null, g; if (lo && lo.sf === sf && (a = lo.md === 2 ? m_max(lo.x0, lo.x1) : lo.x, g = x < 43 ? 9.6 : x < 54 ? 13 : 19, x - a < g && d < 0)) return false; if (hi && hi.sf === sf && (a = hi.md === 2 ? m_min(hi.x0, hi.x1) : hi.x, g = a < 43 ? 9.6 : a < 54 ? 13 : 19, a - x < g && d > 0)) return false; return true; }
function THINK(S, a, n, id, dt) { /* sets mode (0 pose, 1 walk, 2 jump), pose and place */
  var L = SCRIPT(S, id), q, dir, d, sp = SPD[id], hurry = S.P[S.wi] < 0.9 && (WET[WXN[S.wi]] || S.wi === 4), owl = S.owl && S.owl.st > 0, tgt, p2;
  if (a.L !== L) { if (a.md < 2) { a.L = L; a.st = 0; a.t = 0; } }
  if (a.md === 2) { JUMP(S, a, dt); return; }
  q = a.L[a.st]; if (q.k) {
    a.wh = q.sf; a.tx = q.k === 2 ? clamp(POOL(S) + q.x, 70, 83) : q.x; if (owl && id === 'K' && a.wh === 2 && a.sf !== 2) { a.md = 0; a.pose = 'sit'; a.hv = 3; FACE(a, a.sf === 1 ? 1 : 1, dt); return; }
    if (a.sf !== a.wh) tgt = a.sf === 0 ? 84 : a.sf === 1 ? (a.wh === 0 ? 103 : 100) : 112; else tgt = a.tx;
    d = tgt - a.x; dir = d > 0 ? 1 : -1; a.hv = 0;
    if (m_abs(d) < (a.sf === a.wh ? 0.7 : 1.5)) { if (a.sf === a.wh) { a.md = 0; a.st = (a.st + 1) % a.L.length; a.t = 0; return; }
      dir = a.sf === 0 ? 1 : a.sf === 1 ? (a.wh === 0 ? -1 : 1) : -1; a.pose = 'gather'; a.md = 0; if (!FACE(a, dir, dt)) { a.pose = 'stand'; a.t = 0; return; }
      if (a.sf === 1 && a.wh === 0) { p2 = S.A.M; if (p2.sf === 0 && p2.x > 65) { a.pose = 'sit'; a.t = 0; return; } }
      a.t += dt; if (a.t > 0.55) { a.md = 2; a.u = E7; a.x0 = a.x; a.y0 = GROUND(a.sf, a.x); a.ls = a.sf + dir; a.x1 = a.sf === 0 ? 103 : a.sf === 1 ? (dir < 0 ? 85 : 112.6) : 101; a.y1 = GROUND(a.ls, a.x1); } return; }
    if (!FACE(a, dir, dt)) { a.md = 0; a.pose = 'stand'; return; }
    if (!FREE(S, n, a.sf, a.x + dir * 0.3, dir)) { a.md = 0; a.pose = 'stand'; a.v = E7; return; }
    if (a.P[1] < 6 && a.md === 0 && !(S.wi === 5 || id === 'K' && S.wi === 1)) { a.pose = 'stand'; return; } /* first get up */
    a.md = 1; sp *= hurry || S.wi === 9 ? 1.6 : S.wi === 10 ? 0.55 : S.wi === 5 || S.wi === 3 ? 0.7 : S.wi === 7 ? 0.62 : 0.9; a.v = ap(a.v, sp, dt * 26); d = m_min(m_abs(d), a.v * dt); a.x += dir * d; a.ph = (a.ph + d / (9.4 * CATS[id].z)) % 1; a.y = GROUND(a.sf, a.x); return; }
  a.md = 0; a.v = E7; if (!FACE(a, q.f, dt)) { a.pose = PZ[a.pose][1] < 6 ? 'stand' : a.pose; return; } a.pose = q.p; a.hv = q.h; a.t += dt;
  if (id === 'K' && owl && a.sf < 2) a.hv = 3; if (a.t > q.t) { a.st = (a.st + 1) % a.L.length; a.t = 0; }
}
function FACE(a, f, dt) { if (a.fs * f >= 0.999) { a.fs = f; a.hf = f; return true; } if (a.P[1] < 5.4 && a.fs * f < 0.2 && a.P[25] > 0.5) { a.hf = f; return false; } a.hf = f; a.fs = clamp(a.fs + f * dt * 3.6, -1, 1); return m_abs(a.fs) > 0.9 && a.fs * f > 0; }
function JUMP(S, a, dt) { var up = a.y0 - a.y1, h = up > 8 ? 7 : up < -8 ? 4 : 9, D = 0.62; a.u += dt; var u = m_min(1, a.u / D); a.x = a.x0 + (a.x1 - a.x0) * u; a.y = a.y0 + (a.y1 - a.y0) * u - 4 * h * u * (1 - u); a.pose = u < 0.72 ? 'fly' : 'land'; a.hv = 0; if (a.u > D + 0.3) { a.md = 0; a.sf = a.ls; a.x = a.x1; a.y = a.y1; a.t = 0; } else if (u >= 1) { a.y = a.y1; if (S.sno > 0.3 && a.u < D + 0.06) PUFF(S, a.x, a.y); } }
function PUFF(S, x, y) { for (var i = 0; i < 4; i++) S.sp2.push({ x: x + rR(-7, 7), y: y - 1, vx: rR(-14, 14), vy: rR(-22, -8), t: E7, c: WHT, g: y + 1 }); }
var LEGO = [0, 0.5, 0.25, 0.75]; /* near hind, far hind, near fore, far fore */
function CATS_(S, M, dt) {
  var n, id, a, i, r, z, q, u, s, T = S.T, W_ = S.P, wd, hi, out, f; if (!S.cl_) S.cl_ = { F: [0, M.cF1, M.cF2, M.cF3, M.cF4, M.cF5, M.cF6, M.cF7, M.cF8, M.cF9], M: [0, M.cM1, M.cM2, M.cM3, M.cM4, M.cM5, M.cM6, M.cM7, M.cM8, M.cM9], K: [0, M.cK1, M.cK2, M.cK3, M.cK1, M.cK5, M.cK6, M.cK7, M.cK8, M.cK9] };
  CLIM = 4.3;
  for (n = 0; n < 3; n++) { id = IDS[n]; a = S.A[id]; THINK(S, a, n, id, dt); z = CATS[id].z; q = PZ[a.pose]; for (i = 0; i < NPZ; i++) TG[i] = q[i]; out = a.x > 44 || a.sf > 0; wd = out ? S.gst : 0;
    if (a.md === 1) { /* paws stay where they are put down */ q = S.wi === 5 || id === 'K' && S.wi === 1 ? PZ.crouch : PZ.stand; for (i = 0; i < NPZ; i++) TG[i] = q[i]; for (i = 0; i < 4; i++) { u = (a.ph + LEGO[i]) % 1; s = u < 0.65 ? 3.05 - 6.1 * u / 0.65 : -3.05 + 6.1 * smooth01((u - 0.65) / 0.35, 0, 1); hi = u < 0.65 ? 0 : (S.wi === 10 || S.wi === 3 ? 3 : 1.8) * m_sin(PI * (u - 0.65) / 0.35); r = i < 2 ? 14 + i * 2 : 6 + i * 2; TG[r] = (i < 2 ? -5.4 : 5.2) + s; TG[r + 1] = hi; } TG[1] += 0.25 * m_sin(a.ph * TAU * 2); TG[4] -= 0.25 * m_sin(a.ph * TAU * 2); }
    /* small movements: breathing, washing, batting, a shaken paw, the tail */
    s = m_sin(T * 1.5 + n * 2); TG[7] += 0.12 * s; f = a.pose;
    if (f === 'wash') { u = m_sin(T * 4.2 + n); TG[9] += 0.7 * u; TG[8] += 0.3 * u; TG[11] += 0.9 * u; } else if (f === 'bat') { u = m_sin(T * 5); TG[10] += 1.5 * u; TG[11] += 2 * u; } else if (f === 'paw') { u = m_sin(T * 13); TG[10] += 1.1 * u; TG[11] += 0.5 * u; } else if (f === 'stretch') { u = m_sin(PI * m_min(1, a.t / 2.4)); TG[4] -= 0.7 * u; TG[10] += u; TG[0] -= u; }
    if (a.hv === 3) { TG[9] += 0.8; TG[8] -= 0.5; }
    a.tk -= dt; if (a.tk < 0) { a.tk = 3.5 + 5 * hsh(m_floor(T) + n * 7); a.tw = 1.4; } a.tw = m_max(0, a.tw - dt); u = a.tw > 0 ? m_sin(a.tw / 1.4 * PI) : 0; s = 0.8 * m_sin(T * 1.2 + n * 2.1) + u * 3 * m_sin(a.tw * 9);
    if (TG[26] < 0.5) { TG[20] += s * 0.4; TG[22] += s; TG[21] += m_abs(s) * 0.3; TG[23] += f === 'bask' ? 0 : s * 0.5; } else TG[22] += u * 1.2 * m_sin(a.tw * 9);
    if (wd > 0.15 && TG[26] < 0.5) { /* the wind comes from the left and takes the tail with it */ u = wd * (0.6 + 0.8 * GU(S, a.x)); TG[22] += 5 * u * a.fs * (f === 'sit' || f === 'stand' || a.md === 1 ? 1 : 0.4); TG[23] -= 3 * u; if (TG[23] < 1) TG[23] = 1; TG[20] += 2 * u * a.fs; }
    if (a.sf === 0 && a.x > 44 && a.x < 64 && a.md === 0 && a.fs > 0) { u = (41.5 - a.x) / z; for (i = 18; i < 23; i += 2) if (TG[i] < u) { TG[i] = u; TG[i + 1] += 0.8; } } /* the tail stays outside the wall */
    r = 1 - m_exp(-dt * (a.md === 2 ? 13 : 5.5)); u = 1 - m_exp(-dt * 24); hi = 1 - m_exp(-dt * 15); for (i = 0; i < NPZ; i++) a.P[i] += (TG[i] - a.P[i]) * (i > 9 && i < 18 && a.md === 1 ? u : i > 19 && i < 24 || i === 10 || i === 11 ? (a.md === 2 ? r : hi) : r); 
    /* slow blinks; asleep when curled, half asleep in the sun */
    a.bl -= dt; if (a.bl < 0) a.bl = 4.5 + 4 * hsh(m_floor(T * 3) + n); u = f === 'curl' ? (S.wi === 4 ? (a.bl < 0.9 ? 1 : 0) : 1) : f === 'bask' && a.t > 2.5 || f === 'wash' ? 1 : f === 'loaf' && a.t % 9 > 5 && S.wi !== 4 && S.wi !== 11 ? 1 : a.bl < 0.9 && a.md < 2 ? 1 : 0; a.lid = ap(a.lid, u, dt * 4);
    u = out && (S.wi === 5 || S.wi === 9 || S.wi === 10 || S.wi === 4 || S.wi === 11) ? 1 : S.wi === 4 ? 0.5 : 0; a.ear = ap(a.ear, u, dt * 2.5); a.pf = ap(a.pf, out ? W_[11] * (id === 'F' ? 0.8 : 1) : 0, dt * 0.7);
    u = m_abs(a.fs) < 0.5 || a.hf * a.fs < 0 ? 1 : a.hv === 2 ? 2 : 0; s = a.fs * a.hf < 0 && m_abs(a.fs) > 0.5 ? (a.fs > 0 ? 1 : -1) : a.hf; if (a.hv === 2 && a.t < 0.3) u = 1; if (a.hv === 0 && a.pose === 'sit' && a.t % 7 > 5 && a.md === 0) u = 1; /* now and then a look at the viewer */
    if (S.sno > 0.4 && a.md === 1 && m_abs(a.x - a.pr) > 3.4 && (a.x > 56 && a.sf === 0 || a.sf === 1 && a.x < 106)) { S.prt.push([a.x, GROUND(a.sf, a.x), 1 + E7]); a.pr = a.x; if (S.prt.length > 26) S.prt.shift(); }
    a.dv = u; a.df = s; a.dw = wd; }
  for (n = 0; n < 3; n++) { id = DRO[n]; a = S.A[id]; DRAWCAT(id, S.cl_[id], a.x, a.y, m_abs(a.fs) < 0.24 ? (a.fs < 0 ? -0.24 : 0.24) : a.fs, a.P, a.lid, a.ear, a.dv, a.df, a.pf, a.dw, T); }
}
function GU(S, x) { var u = m_sin(x * 0.045 - S.T * 1.05) + 0.5 * m_sin(x * 0.02 - S.T * 0.47); return clamp(u * 0.75, 0, 1); }
/* ---- sky ---- */
var OVC = { 3: [[34, 28, 21, 16, 20, 0.8], [12, 8, 9, 7, 5, 0.5]], 1: [[30, 27, 29, 25, 19, 0.5], [16, 11, 13, 17, 9, 0.5]], 2: [[37, 35, 31, 33, 36, 0.6], [18, 24, 20, 13, 17, 0.6]], 8: [[38, 37, 35, 32, 34, 0.7], [27, 22, 17, 23, 26, 0.8]], 9: [[37, 34, 27, 17, 9, 0.9], [28, 24, 15, 7, -6, 0.7]], 10: [[34, 33, 35, 31, 27, 1.5], [15, 20, 23, 16, 13, 1.2]], 4: [[41, 40, 37, 30, 24, 2], [32, 30, 25, 17, 9, 1.6]] };
/* fair-weather clouds: [weather, x, base, drift, comes from, back, front, belly]; a sheet is [dx, dy, steps] */
var CLOUDS = [
  [6, 86, 36, 5, 1, [3, -1, [[3, 2], [5, 5], [4, 8], [6, 10], [5, 7], [4, 3]]], [0, 0, [[5, 2], [5, 5], [6, 6], [4, 4], [6, 3], [5, 1]]], [3, 0, [[8, 1], [9, 2], [9, 1]]]],
  [6, 50, 25, 6, -1, [2, -1, [[4, 2], [5, 5], [4, 7], [4, 4], [3, 2]]], [0, 0, [[4, 1], [6, 3], [5, 4], [4, 2], [4, 1]]], [3, 0, [[6, 1], [7, 1], [6, 1]]]],
  [6, 104, 15, 4, 1, [2, -1, [[4, 2], [5, 4], [4, 5], [3, 2]]], [0, 0, [[4, 1], [5, 2], [6, 3], [4, 1]]], [2, 0, [[6, 1], [7, 1]]]],
  [5, 84, 14, 8, -1, [12, -2, [[7, 1], [6, 2], [3, 3], [2, 1]]], [0, 0, [[12, 1], [8, 2], [8, 3], [5, 1]]], [10, 0, [[9, 1], [8, 1], [3, 1]]]],
  [5, 47, 27, 9, -1, [7, -1, [[6, 1], [5, 3], [3, 2]]], [0, 0, [[9, 1], [7, 2], [5, 2], [4, 1]]], [6, 0, [[8, 1], [7, 1]]]]];
function SKYB(S, M) { if (S.W[0] + S.W[5] + S.W[6] + S.W[7] + S.W[11] < 0.01) return; var x, y, T = S.T, i, a, b, c, s3 = M.sk3, m0 = M.sk0, m1 = M.sk1, m2 = M.sk2;
  for (x = 0; x < W; x++) { a = m_round(9 + 2.6 * m_sin(x * 0.034 + T * 0.05) + 0.8 * torn(x * 0.16 + T * 0.25)); b = m_round(20 + x * 0.02 + 2.4 * m_sin(x * 0.041 - T * 0.04 + 2) + 0.8 * torn(x * 0.19 + 60 - T * 0.2)); c = m_round(31 + 1.8 * m_sin(x * 0.05 + T * 0.03 + 4) + 0.7 * torn(x * 0.22 + 120)); for (y = a; y < 47; y++) { i = pI(x, y); if (B[i] === s3) B[i] = y < b ? m2 : y < c ? m1 : m0; } } }
function SKY(S, M, Q, T) { var n, d, u, x, q = 2; for (n = 0; n < 5; n++) { d = CLOUDS[n]; u = S.P[d[0]]; if (u < 0.005) continue; x = m_round(d[1] + d[3] * m_sin(T * 0.12 + n * 2) + (1 - u) * 90 * d[4]); TEAR(x + d[5][0], d[2] + d[5][1], d[5][2], n * 7 + 1, M.cl3, q); TEAR(x + d[6][0], d[2] + d[6][1], d[6][2], n * 7 + 3, M.cl1, q); TEAR(x + d[7][0], d[2] + d[7][1], d[7][2], n * 7 + 5, M.cl2, q); } OVER(S, T, M); }

/* ---- vane, boats, shutters ---- */
function VANE(S, M, dt) { /* a flat fish on a pivot: it turns, so it is seen longer or shorter; wind from the left makes it point left and tremble, a storm spins it */
  var st = S.P[4], w = S.P[5], tg = 0.5 * m_sin(S.T * 0.23) + 0.35 * m_sin(S.T * 0.61); S.va += dt * (5.2 * st + 2.2 * w * smooth01(GU(S, 62), 0.35, 0.9)); if (st < 0.3) { var r = S.va % TAU; S.va -= m_sin(S.va) * dt * 0.7; } var c = m_cos(S.va + tg * (1 - st) + 0.25 * w * m_sin(S.T * 6)), n = m_round(5 * m_abs(c)), f = c < 0 ? 1 : -1, i, y = 26;
  if (n < 1) { zr(62, y - 1, 1, 3, M.vag); return; } for (i = -n; i <= n; i++) { var u = i / n, h = u > 0.9 ? 0 : u > -0.45 ? 1 : u > -0.7 ? 0 : 1; if (h === 1 && u > -0.45) zr(62 + i * f, y - 1, 1, 3, M.vag); else if (h) { zs(62 + i * f, y - 1, M.vag); zs(62 + i * f, y + 1, M.vag); zs(62 + i * f, y, M.vag); } else zs(62 + i * f, y, M.vag); } if (n > 3) zs(62 + m_round(n * 0.6) * f, y, M.van); }
function BOATS(S, M) { var x, y, u = (S.T * 0.55 + 14) % 44, st = S.P[4] + S.P[8] * 0.5, i, h; x = m_round(64 + u); y = 45 + (m_sin(S.T * 1.3) > 0.4 ? 0 : 1); if (st < 0.5) { zr(x - 2, y, 5, 1, M.bth); for (i = 0; i < 5; i++) zr(x - (i > 3 ? 2 : i > 1 ? 1 : 0), y - 6 + i, i > 3 ? 2 : i > 1 ? 1 : 1, 1, M.bts); for (i = 0; i < 4; i++) zr(x + 1, y - 5 + i, 1 + (i >> 1), 1, M.bts); } }
function SHUT(S, M) { /* the shutters stand folded back on the wall; only a storm rattles them half shut */
  var u = S.sht * (0.34 + 0.3 * m_sin(S.T * 3.3) * m_sin(S.T * 0.9) + 0.16 * m_sin(S.T * 7.4)), n, i, y, a = S.sht > 0.03 ? clamp(u, 0, 0.55) : 0; for (n = 0; n < 2; n++) { var w = a > 0.12 ? m_round(7 * a) : 0, dir = n ? -1 : 1, hx_ = n ? 38 : 5; if (S.sht < 0.03 || w === 0) { for (i = 1; i < 4; i++) for (y = 27; y < 51; y++) zs(hx_ - dir * i, y, y % 3 === 0 && i === 2 ? M.shd : M.shu); } else for (i = 0; i <= w; i++) for (y = 27 + (i >> 2); y < 51 - (i >> 2); y++) zs(hx_ + dir * i, y, y % 3 === 0 && i > 0 && i < w ? M.shd : M.shu); } }

/* ---- birds: three pigeons on the slab (cloudy days), an owl on the chimney pot (clear nights). they fly in, sit, and leave on beating wings ---- */
var PIG = { a: '#8c94b4', b: '#6870a0', c: '#c4c8dc', d: '#58b094', e: '#f0a060' }, PIH = { a: '#e8e0ec', b: '#bca8c0', c: '#ffffff', d: '#d8b8c8', e: '#f0a060' }, PII = { a: '#a8788c', b: '#845870', c: '#d4acb4', d: '#6890a4', e: '#f0a060' };
var PGS = ['.aa....', 'ead....', '.adaa..', '.caaaab', '.caabbb', '..aab..', '..e.e..'], PGP = ['.......', '.......', '.aaaaa.', 'adcaaab', 'e.aabbb', '..aab..', '..e.e..'], PGF = [['...bb...', '...abb..', '.aaaab..', 'eadaaabb', '...aa...'], ['........', '..bbbb..', '.aaaab..', 'eadaaabb', '...aa...'], ['........', '........', '.aaaaa..', 'eadabbbb', '...bbb..', '...bb...']];
var OWP = { a: '#a88468', b: '#7c5c54', c: '#f4e0c0', d: '#ffd040', e: '#201828', f: '#d8b890' }, OWS = ['.b...b.', '.aabaa.', 'accbcca', 'aecdeca'.replace('d', 'b'), 'accdcca', '.aaaaa.', 'bafafab', 'bafffab', 'bbafabb', '.bfffb.', '..e.e..'], OWF = [['bb...........bb', '.aab.......baa.', '.aaabaaaaabaaa.', '..aaaeccceaaa..', '....accdcca....', '....aafffaa....', '.....fffff.....', '......aaa......'], ['...............', '....aaaaaaa....', '..aaaeccceaaa..', '.aaaaccdccaaaa.', 'aabb.afffa.bbaa', 'b....fffff....b', '......aaa......', '...............'], ['...............', '.....aaaaa.....', '...aaeccceaa...', '..aaaccdccaaa..', '.aaabafffabaaa.', '.aab.fffff.baa.', 'bb....aaa....bb', '...............']];
OWS[3] = 'aecbcea';
(function () { [PIG, PIH, PII, OWP].forEach(function (p) { for (var k in p) p[k] = C(p[k]); }); })();
function BDR(R, pal, x, y, f, sc) { var i, j, r, n, c; x = m_round(x); y = m_round(y); for (j = 0; j < R.length; j++) for (r = R[j], n = r.length, i = 0; i < n; i++) { c = pal[r.charAt(f < 0 ? i : n - 1 - i)]; if (c) pd2(x + i, y + j, 99, [c[0] * sc[0], c[1] * sc[1], c[2] * sc[2]], 1); } }
function BIRD(S, b, want, dt, sc, pals, px_, py_, owl) { /* st 0 away, 1 coming, 2 perched, 3 leaving */
  var u, x, y, fr; if (b.st === 0) { b.t += dt; if (want && b.t > b.w) { b.st = 1; b.u = 0; } return; }
  if (b.st === 1) { b.u += dt / 2.6; u = m_min(1, b.u); x = px_ + (b.fx - px_) * (1 - u) * (1 - u * 0.2); y = py_ + (b.fy - py_) * (1 - u) * (1 - u) - 5 * m_sin(PI * u) * u; if (u >= 1) { b.st = 2; b.t = 0; } }
  else if (b.st === 2) { b.t += dt; x = px_; y = py_; if (!want || b.t > b.s) { b.st = 3; b.u = 0; } }
  else { b.u += dt / 2.8; u = b.u; x = px_ + (b.ox - px_) * u * (0.4 + 0.6 * u); y = py_ + (b.oy - py_) * m_pow(u, 0.8); if (u >= 1) { b.st = 0; b.t = 0; return; } }
  if (b.st === 2) { if (owl) BDR(OWS, pals, x, y, 1, sc); else BDR(!owl && b.t % (3.1 + b.n) < 0.9 ? PGP : PGS, pals, x, y, b.n === 1 ? 1 : -1, sc); return; }
  fr = [0, 1, 2, 1][m_floor((S.T * 2.9 + b.n * 0.3) * 4) & 3]; if (owl) fr = b.st === 1 && b.u > 0.35 && b.u < 0.85 ? 1 : [0, 1, 2, 1][m_floor(S.T * 1.8 * 4) & 3]; BDR(owl ? OWF[fr] : PGF[fr], pals, x - (owl ? 4 : 0), y + (owl ? 1 : 0), (b.st === 1 ? b.fx > px_ : b.ox < px_) ? 1 : -1, sc); }
function BIRDS(S, dt, sc, w3) { var i, b, kx = S.A.K, w = S.wi === 1 && S.P[1] > 0.5 && S.H < 2 && !(kx.sf === 2), P_ = [PIG, PIH, PII]; for (i = 0; i < 3; i++) BIRD(S, S.pg[i], w, dt, sc, P_[i], [105, 113, 119][i], [24, 24, 16][i], false);
  w = S.H === 2 && (S.wi === 0 || S.wi === 6) && S.P[S.wi] > 0.5 && kx.sf !== 2 && !(kx.md === 2 && kx.ls === 2); b = S.owl; BIRD(S, b, w, dt, [1, 1, 1.02], OWP, 110, 20, true); }

/* ---- everything that moves, stamped in paper ---- */
var EDGE_ = null, LGE = [[0.7, 0.55], [0.3, 0.25], [0.3, 0.25], [0.5, 0.5], [0.45, 0.4], [0.65, 0.5], [0.65, 0.45], [0.3, 0.2], [0.3, 0.25], [0.6, 0.4], [0.3, 0.25], [0.7, 0.55]];
function TOWN(k, S, M) {
  var Q = S.W, w3 = k.w3, dt = k.dt, pg = S.wi, i, q, c, u, h; EDGE_ = EDGE; EDGE = LGE; hour(S, w3);
  for (i = 0; i < 12; i++) { q = i === pg ? 1 : 0; S.Ld[i] += clamp(q - S.Ld[i], -dt / 12, dt / 12); S.P[i] = smooth01(S.Ld[i], 0.28, 1); S.Gd[i] += clamp(q - S.Gd[i], -dt / 18, dt / 18); S.G[i] = smooth01(S.Gd[i], 0.3, 1); }
  S.sno = S.G[3] + 0.5 * S.G[10]; k.sa = 0.001; S.wd = clamp((k.wf - 0.32) * 2.6, 0, 1); S.gst = S.P[5] + 1.2 * S.P[4] + 0.05; S.sht = ap(S.sht, S.wi === 4 ? 1 : 0, dt / 3);
  c = S.P; u = c[1] + c[2] + c[8] + c[9] + c[10] + c[4] + c[3]; h = smooth01(u, 0.2, 0.9); q = smooth01(u + c[7] + c[11] * 0.6, 0.05, 0.8); S.dsc[4] = 1 - q;
  S.dsc[0] = SX0; S.dsc[1] = SY0 * w3[0] + DY0 * w3[1] + 84 * w3[2] + (h * 24 + c[11] * 5) * w3[1]; S.dsc[2] = (1 - smooth01(c[7], 0.05, 0.8)) * (1 - smooth01(u, 0.7, 1)); S.dsc[3] = SY0 - 1 + 56 * (1 - smooth01(w3[2], 0.45, 1));
  SKYB(S, M); if (!W3.strip) SKY(S, M, Q, S.T); VANE(S, M, dt); BOATS(S, M); SHUT(S, M); CATS_(S, M, dt);
}
/* ---- light and weather ---- */
var SKYM = null, FGA = new Float32Array(256), FGF = new Uint8Array(256), RMM = null, RFM = null, SNM = null, CATM = null, FGS = new Float32Array(128), LMX = null, PER = null, LITC = null, WTM = null;
var ICE = [240, 246, 255], TW1 = [255, 226, 130], WHT = [255, 255, 255], STC = [236, 240, 255], NSL = [24, 28, 76], S_DAY = 1;
function TABLES(M) {
  var q, x, y, d, c, i; SKYM = new Uint8Array(256); RMM = new Uint8Array(256); RFM = new Uint8Array(256); CATM = new Uint8Array(256); PER = new Uint8Array(256); WTM = new Uint8Array(256); LITC = new Float32Array(768); ['nul', 'sk0', 'sk1', 'sk2', 'sk3'].forEach(function (n) { SKYM[M[n]] = 1; });
  for (q in M) if (PAP[q]) { i = M[q]; d = DEP[q]; FGA[i] = d < 0.4 ? 0 : d < 2.3 ? 0.82 : d < 2.95 ? 0.6 : 0; FGF[i] = d > 2.95 ? 1 : 0; if (d === 3.7) CATM[i] = 1; if (/^(rm|rmd|rmf|pl|pll|ptp|cus|cul|lmp|lmk|pic|pif)$/.test(q)) RMM[i] = 1;
    RFM[i] = /^(rf|rfd|rfl|rfg)$/.test(q) ? 1 : /^rf2/.test(q) ? 2 : /^(dr[rdl]|pr[rd])$/.test(q) ? 3 : /^(slb)$/.test(q) ? 4 : /^h\dr|^h3d$/.test(q) ? 5 : 0; WTM[i] = RFM[i] === 1 || RFM[i] === 2 ? 1 : 0; PER[i] = d === 3.7 ? 2 : d > 2.95 ? 1 : d > 2.3 ? 3 : 0; c = C(PAP[q][1] || '#808080'); LITC[i * 3] = m_min(255, c[0] * 1.02 + 8); LITC[i * 3 + 1] = c[1] * 0.88; LITC[i * 3 + 2] = c[2] * 0.7; }
  SNM = new Float32Array(W * H); for (y = 0; y < H; y++) for (x = 0; x < W; x++) SNM[y * W + x] = clamp(0.5 + 0.26 * m_sin(x * 0.29 + 2.1 * m_sin(y * 0.8)) + 0.2 * m_sin(y * 1.1 + 1.3 * m_sin(x * 0.17 + 2)) + 0.3 * (hsh((x >> 1) * 1.7 + (y >> 1) * 9.1) - 0.5), 0, 1);
  LMX = new Float32Array(W * H); for (y = 0; y < H; y++) for (x = 0; x < W; x++) { d = clamp(1.05 - m_sqrt((x - 24) * (x - 24) * 0.55 + (y - 46) * (y - 46) * 1.5) / 25, 0, 1); d = m_max(d, 0.9 * clamp(1.05 - m_sqrt((x - 48) * (x - 48) + (y - 44) * (y - 44) * 1.3) / 15, 0, 1)); d = m_max(d, 0.9 * clamp(1.1 - m_sqrt((x - 93) * (x - 93) * 1.4 + (y - 63) * (y - 63) * 0.7) / 17, 0, 1)); LMX[y * W + x] = d; }
}
function L_IN(w, r) { /* lamplight: r inside the room, w spilling on roof, cats and gap */ var x, y, o, i, z, q, a; if (w < 0.02 && r < 0.02) return; for (y = 14; y < 64; y++) for (x = 0, o = y * W * 3, i = pI(0, y); x < 112; x++, o += 3, i++) { q = B[i]; z = PER[q]; if (!z) continue; if (RMM[q] || z === 2 && x < 40) a = r * (z === 2 ? 0.8 : 1) * (1 - 0.012 * m_abs(x - 21) - 0.008 * (y - 30)); else { a = LMX[y * W + x] * w * (y > 53 && x < 52 ? 0.7 : 1); } if (a < 0.02) continue; if (a > 0.95) a = 0.95; q *= 3; fb[o] += (LITC[q] - fb[o]) * a; fb[o + 1] += (LITC[q + 1] - fb[o + 1]) * a; fb[o + 2] += (LITC[q + 2] - fb[o + 2]) * a; } }
function L_SNOW(c, c2, u, sl) { /* snow gathers in patches that grow together; it melts round the warm pot and stays off steep far walls */
  var x, y, i, z, a, o, m, uu = u * 1.45; for (y = 9; y < 64; y++) for (x = 0, i = pI(0, y), o = y * W * 3; x < W; x++, i++, o += 3) { z = RFM[B[i]]; if (!z) continue; m = SNM[y * W + x]; if (z === 4) m = m * 0.5 + smooth01(x, 104, 122) * 1.2 * (y < 32 ? 1 : 1.2); if (z === 3) m = m * 0.6 + (y > 31 && x > 40 ? 0.3 : 0); a = (uu - m) * 4; if (a <= 0) continue; if (a > 1) a = 1; a *= sl ? 0.82 : z === 1 || z === 2 ? 0.93 : 0.9;
    m = z === 1 && ((y - G0Y[x]) % 4 === 3 || y > 60) || z === 2 && y % 3 === 1 || z === 3 && RIMQ(i) ? c2 : c; fb[o] += (m[0] - fb[o]) * a; fb[o + 1] += (m[1] - fb[o + 1]) * a; fb[o + 2] += (m[2] - fb[o + 2]) * a; } }
function RIMQ(i) { return DD[B[i + ST]] < 4.6 && DD[B[i + ST]] !== 4.4; }
/* a soft bank of snow along ridge and slab: it covers the paws, never the faces */
function DRIFT(S, u, c, c2) { var x, y, h, i, g; for (x = 43; x < 128; x++) { if (x > 87 && x < 98) continue; g = x < 88 ? G0Y[x] : G1; h = u * (1.3 + 0.9 * m_sin(x * 0.21 + 1) + 0.7 * m_sin(x * 0.47)) * (x < 55 ? 0.35 : x > 107 ? 0.3 : 1); h = m_round(h); for (y = g - h; y <= g + 2; y++) { i = B[pI(x, y)]; if (CATM[i] ? y < g - 1 || y > g && S.wi !== 3 : y > g || h < 1) continue; blend((y * W + x) * 3, y === g - h ? c : c, 0.96 * m_min(1, u * 2)); } } }
function PRINTS(S, dt, c) { var i, p, a; for (i = S.prt.length - 1; i >= 0; i--) { p = S.prt[i]; p[2] -= dt / 34; if (p[2] <= 0) { S.prt.splice(i, 1); continue; } a = m_min(0.85, p[2] * 1.6) * clamp(S.sno, 0, 1); pd2(p[0], p[1] + 2 + (i & 1), 99, c, a); pd2(p[0] + 1, p[1] + 2 + (i & 1), 99, c, a); } }
function L_DISC(cx, cy, R, c, h, a, moon) { var x, y, d, o, q, y1 = m_min(47, m_ceil(cy + R + 3)); cx = m_round(cx); cy = m_round(cy); if (a < 0.02) return; for (y = m_max(0, m_floor(cy - R - 3)); y <= y1; y++) for (x = m_max(0, m_floor(cx - R - 3)); x <= m_min(127, cx + R + 3); x++) { d = m_sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)); if (d > R + 3 || !SKYM[B[pI(x, y)]]) continue; o = (y * W + x) * 3; if (d <= R + 0.3) { blend(o, c, a); if (moon) { q = (x - cx + 4) * (x - cx + 4) * 0.7 + (y - cy + 3) * (y - cy + 3) < 11 || (x - cx + 6) * (x - cx + 6) + (y - cy - 1) * (y - cy - 1) < 5 || (x - cx - 5) * (x - cx - 5) + (y - cy + 6) * (y - cy + 6) < 4 || (x - cx - 1) * (x - cx - 1) * 0.5 + (y - cy - 7) * (y - cy - 7) < 3 ? 1 : 0; if (q) blend(o, h, 0.16 * a * moon); } else if (d < R - 3.5) blend(o, WHT, 0.35 * a); } else if (d <= R + 1.8) blend(o, h, a * 0.62); else { q = 1 - 0.08 * a * S_DAY; fb[o] *= q; fb[o + 1] *= q; } } }
function STARS(S, a) { var i, r = rng(61), x, y, b; for (i = 0; i < 90; i++) { x = m_floor(r() * W); y = m_floor(r() * 40); b = r(); if (inZone(x, y) && b < 0.55 || m_abs(x - SX0) < 16 && m_abs(y - SY0) < 16 || !SKYM[B[pI(x, y)]]) continue; blend((y * W + x) * 3, STC, a * (0.4 + 0.5 * b) * (0.8 + 0.2 * m_sin(S.T * 0.7 + b * 40))); if (b > 0.93 && !inZone(x, y) && x < 126 && SKYM[B[pI(x + 1, y)]]) blend((y * W + x + 1) * 3, STC, a * 0.5); } }
function L_FOG(c, v, T) { /* a sea of fog lies between the roofs; it rises and sinks, and what stands in it loses its feet */
  var x, y, i, o, a, q, up, lv = 45.5 + 2.6 * m_sin(T * 0.23 + 0.6); for (x = 0; x < W; x++) FGS[x] = 1.8 * m_sin(x * 0.07 + T * 0.3) + 1.1 * m_sin(x * 0.15 - T * 0.23) + 0.6 * torn(x * 0.2 + T * 0.6);
  for (y = 0, o = 0; y < 64; y++) for (x = 0, i = pI(0, y); x < W; x++, i++, o += 3) { q = B[i]; if (FGF[q]) { up = (y - lv + FGS[x] + (x > 98 ? 3 : 0)) / 6; a = up < 0 ? 0 : up > 1 ? 1 : up * up * (3 - 2 * up); a = 0.1 + 0.84 * a; if (RMM[q] || x < 38 && x > 5 && CATM[q]) a *= 0.45; } else { a = FGA[q]; if (a === 0) continue; if (y > lv - 5) a = m_min(0.96, a + (y - lv + 5) * 0.04); } a *= v; fb[o] += (c[0] - fb[o]) * a; fb[o + 1] += (c[1] - fb[o + 1]) * a; fb[o + 2] += (c[2] - fb[o + 2]) * a; } }
var SKYMASK = new Uint8Array(128 * 64);
function FRONT(S, M, w3, T, dt) { var f = S.sfr || (S.sfr = STORMF.make({ id: 'rooftopcats', x0: 0, x1: 128, y0: 0, y1: 44, top: 3, base: 30, ground: 41, size: 'wide', free: [57, 103], light: -1, from: 1, levels: 6, haze: 0 })), x, y, i, j, c; STORMF.step(f, smooth01(S.Ld[11], 0, 0.45), T); S.dfa = S.dfa === undefined ? (f.on ? 0 : 1) : clamp(S.dfa + (f.on ? -dt : dt) / 1.5, 0, 1); if (!f.on) return; for (y = 0, j = 0; y < 44; y++) for (x = 0, i = pI(0, y); x < 128; x++, i++, j++) SKYMASK[j] = SKYM[B[i]];
  c = [5, 2, 1, 3, 4].map(function (n) { return PCOL('th' + n, S, w3); }); c.push(mix(c[4], '#ffffff', 0.45)); STORMF.draw(f, fb, 128, 64, w3, [SCOL('s', S, w3), SCOL('g', S, w3)], c, SKYMASK); }
function L_RIM(c, u, x0) { /* a flash finds every edge that faces it */ var x, y, i, d, e; for (y = 6; y < 60; y++) for (x = 1, i = pI(1, y); x < 127; x++, i++) { d = DD[B[i]]; if (d < 1.25 || RMM[B[i]]) continue; e = x < x0 ? 1 : -1; if (DD[B[i + e]] < d - 0.25 || DD[B[i - ST]] < d - 0.4) blend((y * W + x) * 3, c, u * (CATM[B[i]] ? 1 : 0.7)); } }
function FLASH(S, w1) { var q = S.sfr && S.sfr.on ? S.sfr.flash * 0.9 : 0, c; q = S.fsh += (q - S.fsh) * m_min(1, S.k.dt * 8); if (q < 0.02) return; c = C(w1 > 0.5 ? '#fff0c8' : '#f8f4ff'); L_LOW(c, q * 0.3, 78, 38, 44, 22); L_RIM(c, q * 0.62, 78); }
function RECT(m, x0, y0, w, h, c, a) { for (var y = y0; y < y0 + h; y++) for (var x = x0; x < x0 + w; x++) if (B[pI(x, y)] === m || m < 0 && DD[B[pI(x, y)]] < 3.2 && DD[B[pI(x, y)]] > 1.6) blend((y * W + x) * 3, c, a); }
var W1C = [255, 226, 132], CWN = [[90, 30, 1, 3], [100, 32, 1, 3], [95, 37, 2, 2]];
function LAMPT(w, h) { return h ? 1 : [0.12, 0.45, 0.85, 0.55, 1, 0.1, 0.12, 0.7, 1, 0.35, 0.75, 0.3][w]; }
function LAMPS(k, S, M, dk, fog) { var i, w, u, g; S.lamp = ap(S.lamp, LAMPT(S.wi, S.H), k.dt / 5); u = S.lamp; g = S.P[4] > 0.1 ? 1 - 0.1 * S.P[4] * m_max(0, m_sin(S.T * 2.1) * m_sin(S.T * 0.7)) : 1; L_IN(u * (0.06 + 0.62 * dk), u * (0.55 + 0.4 * dk) * g);
  if (u > 0.2) { RECT(M.lmp, 20, 32, 3, 1, WHT, u); if (dk > 0.05) warm(21, 33, 15, 0.16 * u * dk, '#ffb050'); }
  for (i = 0; i < NW; i++) { g = S.H === 0 ? (LAMPT(S.wi, 0) > 0.6 && i % 3 ? 1 : 0) : (i * 5 + m_floor(S.T / 9)) % 11 === 0 ? 0 : 1; if (S.lamp < 0.5 * i / NW) g = 0; S.wl[i] = ap(S.wl[i], g, k.dt / 1.4); g = S.wl[i]; w = WINS[i]; RECT(-1, w[0], w[1], w[2], w[3], g > 0.02 ? mix(PCOLH, W1C, g) : PCOLH, i < 4 ? 0.9 : 0.8); if (dk > 0.05 && g > 0.05) warm(w[0] + 1, w[1] + 1, 6, 0.12 * g * dk, '#ffa848'); }
  if (dk > 0.05) for (i = 0; i < 3; i++) { w = CWN[i]; RECT(M.cwn, w[0], w[1], w[2], w[3], W1C, 0.75 * dk * (1 - 0.6 * fog)); }
  if (dk > 0.05) warm(93, 63, 13, 0.3 * u * dk, '#ff9838'); }
var PCOLH = [120, 100, 150];
function BEACON(S, dk) { /* the lighthouse turns: its lamp swells and a soft beam sweeps over the water */
  var a, x, y, q, p = S.T * 0.75, c = m_cos(p), i, s; if (dk < 0.1) return; a = dk * (0.35 + 0.65 * m_max(0, m_sin(p))); pd2(83, 33, 1.23, W1C, a); pd2(84, 33, 1.23, W1C, a); pd2(83, 34, 1.23, W1C, a); pd2(84, 34, 1.23, W1C, a); if (m_sin(p) > 0) warm(84, 34, 8, 0.22 * dk * m_sin(p), '#ffe098');
  s = c > 0 ? 1 : -1; q = m_abs(c); for (i = 3; i < 34 * q; i++) { x = m_round(83.5 + s * i); if (x < 0 || x > 127) break; for (y = m_round(33.5 - i * 0.07); y <= 34 + i * 0.07; y++) if (DD[B[pI(x, y)]] < 0.95) blend((y * W + x) * 3, [255, 240, 190], 0.34 * dk * q * (1 - i / (34 * q))); } }
function SEA(S, M, T, hi, dc, w1, w2) { var i, x, y, a = S.dsc[4] * (0.5 + 0.35 * w1 + 0.2 * w2), w; for (i = 0; i < 9; i++) { x = 58 + (i * 11 + T * (0.7 + i % 3 * 0.4)) % 40; y = 43 + i % 5; pm(x, y, M.sea, hi, 0.4); pm(x + 1, y, M.sea, hi, 0.4); if (S.P[4] + S.P[5] > 0.2) pm(x + 2, y, M.sea, WHT, 0.6); } if (a > 0.03) for (y = 43; y < 49; y++) { w = 4 + (y - 43) * 0.8 + 1.5 * m_sin(y * 2.3 + T * 1.5); for (x = -w; x <= w; x++) pm(SX0 + x + m_sin(y * 1.9 - T), y, M.sea, dc, a); } }
function L_POOLS(S, a) { /* a cloud shadow leaves one patch of sun on the roofs, and the cats go after it */ var x, y, o, q, d, p = POOL(S) - 4; for (y = 26; y < 64; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { if (DD[B[pI(x, y)]] < 1.6 || RMM[B[pI(x, y)]]) continue; d = m_abs(x - p + (y - 50) * 0.5); q = 1 - a * smooth01(d, 19, 26); fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= q * 0.6 + 0.4; } }
function L_GLOSS(S, u, sky, T) { /* wet slates mirror the sky in broken upright strokes */ var x, y, i, g, h; for (x = 0; x < 128; x++) { h = hsh(x * 2.3); if (h < 0.45) continue; for (y = 52; y < 62; y++) { i = B[pI(x, y)]; if (!WTM[i] || y < 54 && x > 71 && x < 81) continue; g = m_sin(y * 0.9 + h * 30 + T * 0.7); if (g > 0.2) blend((y * W + x) * 3, sky, u * (g - 0.2) * (x < 52 && y > 53 ? 0.3 : 0.6)); } } }
function SMOKE(S, c, a, x0, y0, n, wn, d) { var j, y, x, w, T = S.T, cx, h; for (j = 0; j < n; j++) { y = y0 - j * (1 - 0.5 * m_min(1, S.gst * S.gst)); cx = x0 + wn * m_pow(j, 1.12) + (0.2 + 0.07 * j) * m_sin(T * 1.1 - j * 0.42); w = 0.8 + j * 0.16; h = m_floor(j - T * 5); for (x = m_round(cx - w - hsh(h * 1.7) * 1.2); x <= cx + w + hsh(h * 2.9) * 1.2; x++) pd2(x, y, d, c, a * (1 - j / n) * (0.75 + 0.25 * hsh(h * 3.1 + x))); } }
function wetp(x, y) { x = m_floor(x); y = m_floor(y); return x < 0 || y < 0 || x > 127 || y > 63 || !DRY[y * W + x]; }
function floorAt(x, d) { x = clamp(m_floor(x), 0, 127); d = m_floor(d); return d < 1 ? TOPY[x] : x < 88 ? (d > 1.5 ? 59 : 54) : x > 97 ? (d > 1.5 ? 55 : 50) : 66; }
function F_RAIN(k, S, sl, am, len, hi, shc) { var P = S.P, dt = k.dt, i, j, r, x, y, D, g;
  for (i = 0; i < 110; i++) { r = S.rn[i]; if (!r.on && r.y > 0 && am < 0.01) continue; r.y += dt * (62 + 34 * P[8] + 24 * P[4]) * r.s; r.x += dt * sl * 70; g = r.d ? floorAt(r.x, r.d - 1) : 62; if (r.y > g) { if (r.on && r.d && r.y > 4 && g < 62 && rU() < 0.8) S.rg.push([r.x + E7, m_min(62, g), 0]); r.y = -6 - rU() * 10; r.x = rR(-30 * sl - 6, 130); r.on = rU() < am; } if (!r.on) continue; D = r.d ? 99 : 2.6; for (j = 0; j < len; j++) { x = r.x - sl * j; y = r.y - j; if (!wetp(x, y) || y < 18 && x < 62 && i % 2) continue; pd2(x + 1, y, D, shc, 0.16); pd2(x, y, D, hi, (r.d ? 0.72 : 0.4) * (j > len - 3 ? 0.55 : 1)); } } }
function F_SNOW(k, S, am) { var P = S.P, dt = k.dt, i, r, x, q, T = S.T; for (i = 0; i < 60; i++) { r = S.fk2[i]; if (!r.on && r.y > 0 && am < 0.01) continue; r.y += dt * (4 + r.d * 5) * (1 + P[10] * 1.6); r.x += dt * (k.wf * 9 + P[10] * 4); if (r.y > m_min(62, floorAt(r.x, r.d * 2))) { r.y = -3 - rU() * 6; r.x = rR(-10, 128); r.on = rU() < am; } if (!r.on) continue; x = r.x + m_sin(T * 0.8 + r.ph) * 2.2; if (!wetp(x, r.y) || !wetp(x + 1, r.y + 1)) continue; q = r.d > 0.5; pd2(x, r.y, q ? 99 : 2.99, WHT, 0.95); if (q) { pd2(x + 1, r.y, 99, WHT, 0.95); pd2(x, r.y + 1, 99, WHT, 0.9); pd2(x + 1, r.y + 1, 99, ICE, 0.85); } } }
/* where water leaves the roofs: x, y, way out, landing row */
var SPT = [[57, 34, 1, 51], [104, 34, -1, 47], [97, 57, -1, 64], [46, 30, 1, 51], [88, 62, 1, 66], [127, 34, 0, 47]];
function F_GUT(S, dt, a, hi) { var s, n, y, x, u, T = S.T, y1, N = a > 0.6 ? 6 : 3; for (n = 0; n < N; n++) { if (n === 3 || n === 5) continue; s = SPT[n]; y1 = s[3]; for (y = s[1]; y < y1; y++) { u = ((y - T * 52 + n * 7) % 11 + 11) % 11; if (u > 9 * a + 1) continue; x = s[0] + s[2] * m_round(m_sqrt((y - s[1]) / 5)); pd2(x, y, 99, hi, 0.9); if (u < 6 * a) pd2(x + (s[2] || 1), y, 99, hi, 0.55); } if (y1 < 60 && rU() < dt * 9 * a) S.sp2.push({ x: s[0] + s[2] * m_sqrt((y1 - s[1]) / 5), y: y1 - 1, vx: rR(-12, 12), vy: rR(-22, -8), t: E7, g: y1 }); }
  /* threads run down between the slates and along the gutter */
  for (n = 0; n < 16; n++) { x = 3 + n * 8 + (n & 1) * 3; if (x > 126 || x > 87 && x < 99) continue; for (y = 53; y < 62; y++) { u = ((y - T * (13 + n % 3 * 4) + n * 5) % 9 + 9) % 9; if (u < 1.2 + 4.5 * a) pd2(x + ((y >> 2) & 1), y, 4.05, hi, (x < 52 ? 0.3 : 0.62) * m_min(1, a * 1.4)); } } for (x = 0; x < 89; x++) if (hsh(m_floor((x - T * 16) / 3) * 1.3) < 0.25 + 0.6 * a) pd2(x, 62, 4.15, hi, 0.5 * m_min(1, a * 1.5)); }
function F_OVER(S, a, hi, T) { /* a downpour is too much for the gutters: water breaks over the edge of porch and slab */ var x, y, u, h; for (x = 47; x < 57; x += 3) { h = hsh(x * 1.7); for (y = 33 + m_round((x - 47) * 0.2); y < 38; y++) { u = ((y - T * 40 + h * 30) % 7 + 7) % 7; if (u < 3 * a) pd2(x, y, 3.6, hi, 0.7); } } for (x = 104; x < 128; x += 1) if (hsh(x * 2.9 + m_floor(T * 5)) > 0.62) pd2(x, 30, 99, hi, 0.6 * a); for (x = 43; x < 57; x++) if (hsh(x * 1.9 + m_floor(T * 5)) > 0.6) pd2(x, 27 + (x - 41) * 0.27, 99, hi, 0.6 * a); }
var ICX = [[43, 32], [47, 33], [50, 34], [54, 34], [106, 34], [109, 34], [113, 34], [118, 34], [123, 34], [100, 57], [106, 57], [112, 57], [119, 57], [125, 57], [3, 27], [38, 27]];
function F_ICE(S, a, hi) { var i, j, q, u, p; for (i = 0; i < ICX.length; i++) { p = ICX[i]; q = m_round(a * (1.4 + 2.4 * hsh(i * 3.3))); for (j = 0; j < q; j++) pd2(p[0], p[1] + j, 99, j < q - 1 ? ICE : [200, 224, 255], 0.92); if (S.P[10] < 0.3) continue; u = (S.T * 0.7 + i * 0.37) % 1; if (u < 0.5) pd2(p[0], p[1] + q + u * u * 40, 99, hi, 0.8); } }
function F_LEAF(S, dt) { var a = m_max(S.P[5], S.P[4] * 0.6), i, q, y; if (a > 0.1 && rU() < dt * (1.4 + 3 * GU(S, 40)) * a && S.lf2.length < 13) S.lf2.push({ x: -3, y: rR(24, 48), t: rR(0, 5), s: rR(0.85, 1.35), c: rU() });
  for (i = S.lf2.length - 1; i >= 0; i--) { q = S.lf2[i]; q.t += dt; q.x += dt * 27 * q.s * (0.75 + 0.35 * m_sin(q.t * 1.3)); y = q.y + 4 * m_sin(q.t * 1.5 * q.s); if (q.x > 130) { S.lf2.splice(i, 1); continue; } if (q.x < 42) continue; a = m_sin(q.t * 4) > 0; pd2(q.x, y, 99, q.c > 0.5 ? LF1 : LF3, 1); pd2(q.x + 1, y - (a ? 1 : 0), 99, q.c > 0.5 ? LF2 : LF4, 1); } }
var LF1 = C('#ffb03c'), LF2 = C('#e07830'), LF3 = C('#e85c68'), LF4 = C('#b43c5c');
function H_LIE(S) { var i, r, x, y, u = S.G[9], c1 = WHT, c2 = [176, 192, 234]; for (i = 0; i < 90; i++) { r = S.hp[i]; if (r[2] > u) continue; x = r[0]; if (x < 88) y = i % 3 ? 61 - (i % 2) : x > 56 ? G0Y[x] - 1 : 61; else if (x > 97) y = i % 2 && x > 105 ? 30 : x > 107 ? 56 : 46; else continue; if (CATM[B[pI(x, y)]]) continue; pd2(x, y, 99, c1, x < 52 ? 0.7 : 1); pd2(x + 1, y, 99, c2, x < 52 ? 0.7 : 1); } }
function HAIL(S, dt, dk, hi) { var i, r, x, y, c2 = dk > 0.5 ? [168, 188, 232] : [180, 196, 236], am = S.P[9], g; for (i = 0; i < 26; i++) { r = S.hs[i]; if (!r.on) { r.w -= dt; if (r.w <= 0) { r.w = rR(0.1, 0.9); if (rU() < am) { r.on = true; r.b = 0; r.x = i % 3 ? rR(2, 126) : rR(56, 108); r.y = -4; r.v = 78; r.vx = rR(-2, 5); } } continue; }
    r.y += r.v * dt; r.x += r.vx * dt; if (r.b) r.v += 150 * dt; if (r.x < 0 || r.x > 127) { r.on = false; continue; } g = floorAt(r.x, i % 2 ? 1 : 0) - 1;
    if (r.y >= g && r.v > 0) { if (r.b > 2 || g > 60 || r.y > g + 6 && r.b) { r.on = false; continue; } r.b++; r.v = r.b === 1 ? -44 : -26; r.vx = rR(-16, 16); r.y = g; }
    x = r.x; y = r.y; if (!wetp(x, y) || !wetp(x + 1, y + 1)) continue; if (r.v > 60) pd2(x, y - 2, 99, hi, 0.4); pd2(x, y, 99, WHT, 1); pd2(x + 1, y, 99, WHT, 1); pd2(x, y + 1, 99, WHT, 1); pd2(x + 1, y + 1, 99, c2, 1); } }
function SHADOWS(S, w3) { /* cats throw a shadow down the slates, away from sun or moon */ var i, a, x, y, j, w, al = S.dsc[2] * S.dsc[4] * (0.26 + 0.12 * w3[1]); if (al < 0.03) return; for (i = 0; i < 3; i++) { a = S.A[IDS[i]]; if (a.sf === 2 || a.md === 2 || a.x < 44) continue; w = PZ[a.pose][8] > 6 ? 8 : 5; for (j = 1; j < 6; j++) { y = GROUND(a.sf, a.x) + j; for (x = -w; x <= w - (j >> 1); x++) { var xx = m_round(a.x + x + j * (a.x - SX0) * 0.05); if (xx >= 0 && xx < 128 && y < 62 && WTM[B[pI(xx, y)]]) blend((y * W + xx) * 3, NSL, al * (1 - j / 8)); } } } }
function GLARE(S, a) { /* the pane catches the light: two slanting strokes that wander */ var y, x, q = 10 + ((S.T * 2.2) % 40), i; for (y = 28; y < 50; y++) for (i = 0; i < 5; i++) { if (i === 2) continue; x = m_round(q + i - (y - 28) * 0.45); if (x > 5 && x < 38 && DD[B[pI(x, y)]] < 4) blend((y * W + x) * 3, WHT, a); } }
function POST(k, S, M) {
  var Q = S.W, P = S.P, G = S.G, w3 = k.w3, T = S.T, dt = k.dt, a, u, c, q, dk = 1 - w3[0], wn = w3[2], w1 = w3[1], dc, hc, sky, x, hi = C(dk > 0.5 ? '#c4dcf4' : '#ffffff'), day = w3[0]; EDGE = EDGE_; if (!SKYM) TABLES(M); S_DAY = day;
  dc = MIX3(function (i, h) { return h === 1 ? mix(SC[WXN[i]][1].g, '#ffffff', 0.35) : h === 2 ? mix(SC[WXN[i]][2].g, '#fffbe8', 0.8) : C('#fff6d0'); }, S, w3); hc = SCOL('g', S, w3); sky = SCOL('s', S, w3);
  a = (Q[0] + Q[6] * 0.75 + Q[5] * 0.8 + Q[11] * 0.4) * smooth01(wn, 0.5, 1); if (a > 0.03) STARS(S, a);
  if (w1 > 0.02) L_LOW(hc, w1 * (0.4 + 0.3 * S.dsc[4]), SX0, 42, 58, 22); if (wn > 0.02) L_LOW(mix(hc, '#90b0ff', 0.72), wn * (0.4 * (1 - S.dsc[4]) + 0.2), SX0, 42, 58, 16);
  FRONT(S, M, w3, T, dt); if (S.dsc[1] < 58) L_DISC(S.dsc[0], S.dsc[1], 13, dc, hc, S.dsc[2] * S.dfa * m_min(1, 3 * (1 - wn)), 0); if (S.dsc[3] < 50) L_DISC(SX0, S.dsc[3], 11.4, dc, hc, S.dsc[2] * S.dfa, 1 + E7);
  SEA(S, M, T, hc, dc, w1, wn);
  u = smooth01(S.sno, 0.05, 0.95); c = MIX3(function (i, h) { return h === 0 ? [250, 252, 255] : mix('#ffffff', SC[WXN[i]][h].s, h === 1 ? 0.3 : 0.38); }, S, w3); q = [c[0] * 0.86, c[1] * 0.89, c[2] * 0.98]; if (u > 0.01) { L_SNOW(c, q, u, G[10] > G[3]); if (G[3] > 0.05) DRIFT(S, G[3], c, q); if (S.prt.length) PRINTS(S, dt, [c[0] * 0.52, c[1] * 0.6, c[2] * 0.84]); }
  SHADOWS(S, w3); if (P[6] > 0.02) L_POOLS(S, P[6] * (0.36 * day + 0.3 * w1 + 0.36 * wn)); a = G[2] + G[8] + 0.8 * G[10] + 0.4 * G[9] + 0.8 * G[4]; if (a > 0.05) L_GLOSS(S, m_min(1, a), [m_min(255, sky[0] * 1.05), m_min(255, sky[1] * 1.05), sky[2]], T);
  a = (Q[0] + Q[5] + Q[6] * 0.7 + Q[9] * 0.5) * day; if (a > 0.05) GLARE(S, 0.3 * a);
  FLASH(S, w1); RAINBOW(S, w3, dt); BEACON(S, dk * (1 - 0.5 * P[7]) * (1 - 0.4 * P[8]));
  c = MIX3(function (i, h) { return h ? mix(SC[WXN[i]][h].g, SC[WXN[i]][h].b, 0.4) : i === 0 || i === 1 || i === 3 || i === 5 || i === 7 || i === 11 ? mix(SC[WXN[i]][0].b, '#ffffff', 0.35) : mix(SC[WXN[i]][0].g, SC[WXN[i]][0].b, 0.35); }, S, w3); u = 0.12 + S.wd * 1.2 + P[4] * 1.2 + 0.12 * m_sin(T * 0.3); SMOKE(S, c, 0.8, 122.6, 22, 18, u, 3.4); SMOKE(S, c, 0.55, 80.6, 44, 10, u * 0.8 + 0.1, 2.2);
  PCOLH = PCOL('hw', S, w3); LAMPS(k, S, M, dk, P[7]);
  if (Q[7] > 0.02) { x = PCOL('sk1', S, w3); L_PATCH(SX0, 24, dc, Q[7] * (day * 0.8 + w1 * 0.8 + wn * 0.55)); L_FOG([m_min(255, x[0] * 1.02), m_min(255, x[1] * 1.02), m_min(255, x[2] * 1.02)], Q[7], T); }
  u = 0.55 * day + 0.72 * w1 + 0.62 * wn; BIRDS(S, dt, day > 0.5 ? [1, 1, 1] : [u + 0.15 * w1, u, u + 0.1 * wn], w3);
  FALL(k, S, M, dk, hi);
}
function FALL(k, S, M, dk, hi) {
  var P = S.P, G = S.G, dt = k.dt, am, sl = P[4] * 0.8 + P[10] * 0.25 + 0.06, shc = C(dk > 0.5 ? '#0c1c34' : '#3c5c84'), len = m_round(3 + 4 * P[8] + P[4]), u;
  F_SPL(S, dt, hi); if (W3.strip) return; u = m_max(P[2] * 0.5, P[8], P[4] * 0.8); if (u > 0.03) F_GUT(S, dt, u, hi); if (P[8] > 0.05) F_OVER(S, P[8], hi, S.T);
  am = P[2] * 0.5 + P[8] + P[4] * 0.85 + P[10] * 0.24; S.rnf = am >= 0.01 ? 3 : m_max(0, S.rnf - dt); if (S.rnf > 0) F_RAIN(k, S, sl, am, len, hi, shc); F_RING(S, dt, hi);
  am = P[3] + P[10] * 0.3; S.snf = am >= 0.01 ? 18 : m_max(0, S.snf - dt); if (S.snf > 0) F_SNOW(k, S, am);
  S.hlf = P[9] > 0.001 ? 4 : m_max(0, S.hlf - dt); if (S.hlf > 0) HAIL(S, dt, dk, hi); if (G[9] > 0.01) H_LIE(S);
  F_LEAF(S, dt); u = m_max(G[10], G[3]); if (u > 0.1) F_ICE(S, u, hi);
}
