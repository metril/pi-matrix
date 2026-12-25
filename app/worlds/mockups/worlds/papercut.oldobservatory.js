/* Old Observatory: a great copper-domed observatory on a hilltop, cut open like a paper model. Nobody is about: the house is one self-winding clockwork.
   Fixed: dome x 59-105, spring line y 26, with the brass telescope on its pier, chart shelves on the left and a dial on the right, floor y 36; below it the hall x 50-113 with pendulum, star globe,
   gear train (14, 6, 10 and 6 teeth, truly meshed), shaft to the dome ring and two weights on one chain, floor y 57. Weathercock on the left wing, wind cups on the right one, a rain butt under the right gutter.
   Outside: a path with cypress pairs winds down to the town in the valley, x 0-46. The sun stands on the left and sets behind the town; at night the stars, the milky way and the paper rings turn round the pole
   at the same place and the moon stands on the right. The dome closes for rain, hail, sleet, snow and storm: first the telescope rises, then the shutter shuts. */
var E7 = 1e-7, CX = 82, DY = 26, RD = 23, PVY = 26, FL = 36, HF = 57, SX0 = 38, SY0 = 19, DX0 = 12, DY0 = 41, MX = 117, MY = 19, PX0 = 38, PY0 = 17;
/* s sky, g light, b far paper, k darkest, m meadow, o overcast [near, far], c1-c3 cloud (lit, belly, back) */
var SC = {
  clear: [{ s: '#8ce4d0', g: '#fffce4', b: '#90ccd0', k: '#24546c', m: '#6cc48c' }, { s: '#3c98a0', g: '#ffe488', b: '#4c8890', k: '#142c4c', m: '#4c8c74' }, { s: '#1c489c', g: '#b0d4ff', b: '#2c549c', k: '#0a1438', m: '#24587c' }],
  partly: [{ s: '#70bcf4', g: '#fffff0', b: '#94bce4', k: '#2c4c80', m: '#80cc74', c1: '#ffffff', c2: '#b8d0f0', c3: '#dcecfc' }, { s: '#c47ca4', g: '#ffd8a8', b: '#94648c', k: '#281c48', m: '#6c7c80', c1: '#ffbc98', c2: '#fff0c0', c3: '#a46490' }, { s: '#3478a8', g: '#ccecff', b: '#3c70a0', k: '#0a1c3c', m: '#2c6c80', c1: '#74acd0', c2: '#4880ac', c3: '#a8d4ec' }],
  windy: [{ s: '#68d4ec', g: '#fff8b4', b: '#94d4c8', k: '#1c5470', m: '#a4d060', c1: '#fcffff', c2: '#a8e0ec', c3: '#d4f4f8' }, { s: '#e8743c', g: '#fff08c', b: '#b05450', k: '#341434', m: '#94744c', c1: '#c04c40', c2: '#ffd070', c3: '#8c3444' }, { s: '#107884', g: '#94f0dc', b: '#1c7c80', k: '#042430', m: '#24806c', c1: '#349c9c', c2: '#1c6874', c3: '#74ccc0' }],
  cloudy: [{ s: '#e8ecec', g: '#ffffff', b: '#b4c4cc', k: '#4c607c', m: '#8cb498', o: ['#b8c4cc', '#d0dadf'] }, { s: '#ffd898', g: '#fff4cc', b: '#7c84a0', k: '#20284c', m: '#5c7888', o: ['#58648c', '#7c88a8'] }, { s: '#7078b0', g: '#ccd0f8', b: '#505890', k: '#101430', m: '#3c5880', o: ['#2c3460', '#404a7c'] }],
  fog: [{ s: '#ecf0ea', g: '#ffffff', b: '#d0dcd8', k: '#5c7c8c', m: '#a8c8b4' }, { s: '#d4b0bc', g: '#ffecd0', b: '#b8949c', k: '#443454', m: '#a08c94' }, { s: '#587c88', g: '#ffe0a8', b: '#58788c', k: '#142838', m: '#446c78' }],
  rain: [{ s: '#cce0f0', g: '#f0f8ff', b: '#9cb8d4', k: '#345484', m: '#6ca4a0', o: ['#8ca8cc', '#a8c0dc'] }, { s: '#a4c0ec', g: '#e4f0ff', b: '#5474a8', k: '#101c44', m: '#406c84', o: ['#304878', '#48649c'] }, { s: '#4c80c4', g: '#b4d4fc', b: '#305490', k: '#080e2c', m: '#285478', o: ['#182c5c', '#264478'] }],
  downpour: [{ s: '#b8dcd4', g: '#e0f8ec', b: '#80b0ac', k: '#20505c', m: '#589c84', o: ['#5c8c8c', '#7ca8a4'] }, { s: '#a8cca8', g: '#e8fcc8', b: '#4c7c74', k: '#081c24', m: '#386c5c', o: ['#204444', '#386464'] }, { s: '#40a498', g: '#b0f4dc', b: '#246864', k: '#041618', m: '#1c5c54', o: ['#10383a', '#1c5450'] }],
  hail: [{ s: '#e4ecff', g: '#ffffff', b: '#a4b4e4', k: '#3c4c94', m: '#78b4b0', o: ['#808cc8', '#a8b4e4'] }, { s: '#ffb478', g: '#fff0b0', b: '#7468a0', k: '#181844', m: '#586c94', o: ['#383c80', '#58589c'] }, { s: '#7c94dc', g: '#dce8ff', b: '#4c60a8', k: '#0c1238', m: '#3c5c94', o: ['#242c60', '#38468c'] }],
  sleet: [{ s: '#dcd4d4', g: '#f8f0e8', b: '#b0a8b8', k: '#50486c', m: '#8c9ca0', o: ['#9c94a4', '#b8b0bc'] }, { s: '#dcc4a4', g: '#fcecc8', b: '#888084', k: '#201c30', m: '#6c7478', o: ['#5c5660', '#807880'] }, { s: '#8c84a0', g: '#e8d8d0', b: '#585470', k: '#12101e', m: '#4c5468', o: ['#363248', '#4e4a62'] }],
  snow: [{ s: '#c0dcfc', g: '#ffffff', b: '#bcd4f4', k: '#44689c', m: '#a8d0d8' }, { s: '#7c94dc', g: '#ffd4e0', b: '#7484c0', k: '#1c2454', m: '#6c88b8' }, { s: '#3c68bc', g: '#c4dcff', b: '#5074c4', k: '#0c1844', m: '#4c74b0' }],
  lightning: [{ s: '#bccaff', g: '#fffcf0', b: '#98a4e0', k: '#343884', m: '#7cb8a4', c1: '#7c70cc', c2: '#5848a4', c3: '#a89cf0', c4: '#d4ccfc', c5: '#40347c' }, { s: '#f08c68', g: '#ffecac', b: '#a0586c', k: '#1c0c2c', m: '#6c8480', c1: '#84487c', c2: '#5c3064', c3: '#b8647c', c4: '#ffb890', c5: '#401c48' }, { s: '#7850c0', g: '#ecd4ff', b: '#50409c', k: '#0c0824', m: '#3c4c88', c1: '#4c3888', c2: '#342464', c3: '#6850a8', c4: '#a88ce0', c5: '#201440' }],
  storm: [{ s: '#fcec9c', g: '#fffcd8', b: '#8498a0', k: '#28405c', m: '#54887c', o: ['#4c6070', '#748890'] }, { s: '#ffb038', g: '#fff0a0', b: '#6c6470', k: '#0c1018', m: '#445c64', o: ['#242c40', '#484c60'] }, { s: '#64c4bc', g: '#d0fcec', b: '#2c5c70', k: '#040c14', m: '#20505c', o: ['#0c2430', '#1a3c4c'] }] };
/* tables run clear, cloudy, rain, snow, storm, windy, partly, fog, downpour, hail, sleet, lightning */
/* tables run clear, cloudy, rain, snow, storm, windy, partly, fog, downpour, hail, sleet, lightning */
var GS = [[0.5, 0.95, 0.5], [0.3, 0.9, 0.6], [0.4, 0.9, 0.7], [0.4, 0.9, 0.5], [0.6, 0.95, 0.8], [0.45, 0.95, 0.6], [0.4, 0.95, 0.6], [0.35, 0.8, 0.45], [0.4, 0.85, 0.75], [0.5, 0.95, 0.7], [0.4, 0.85, 0.7], [0.5, 0.95, 0.8]],
  OPEN = [1, 0.7, 0, 0, 0, 1, 1, 0.8, 0, 0, 0, 1], /* the shutter of the dome */
  LGR = [[0.15, 0.9, 1], [0.4, 1, 1], [0.85, 1, 1], [0.5, 1, 1], [1, 1, 1], [0.15, 0.9, 1], [0.15, 0.9, 1], [0.7, 1, 1], [0.95, 1, 1], [0.6, 1, 1], [0.8, 1, 1], [0.2, 0.8, 0.85]], /* lamps in the hall */
  LDO = [[0, 0.4, 0.45], [0, 0.6, 0.55], [0.6, 0.9, 0.95], [0.3, 0.85, 0.9], [0.85, 0.95, 0.95], [0, 0.35, 0.45], [0, 0.4, 0.45], [0.7, 0.95, 1], [0.8, 0.95, 0.95], [0.4, 0.8, 0.9], [0.5, 0.8, 0.9], [0, 0.4, 0.45]], /* and under the dome */
  LOUT = [[0, 1, 1], [0, 1, 1], [0.8, 1, 1], [0, 1, 1], [1, 1, 1], [0, 1, 1], [0, 1, 1], [1, 1, 1], [1, 1, 1], [0, 1, 1], [0, 1, 1], [0, 0.8, 0.8]],
  WET = { rain: 1, downpour: 1, hail: 1, sleet: 1 }, RB = ['#a48cf0', '#64b0f0', '#6cd0a0', '#fce470', '#ffa858', '#f8687c'];

/* ---- papers: depth, colour, flags (n: flat, no rim, no shadow; r: no rim; i: inside the house) ---- */
var PAP = {
  nul: [0, '', 'r'], sk0: [0, '', 'n'], sk1: [0.02, '', 'n'], sk2: [0.04, '', 'n'], sk3: [0.06, '', 'n'], cl3: [0.46, '', 'n'], cl1: [0.55, '', 'n'], cl2: [0.62, '', 'n'], th1: [0.6, '', 'n'], th2: [0.6, '', 'n'], th3: [0.6, '', 'n'], th4: [0.6, '', 'n'], th5: [0.6, '', 'n'], ov2: [0.7, '', 'r'], ov1: [0.8, '', 'r'],
  b1: [1, '', ''], b2: [1.3, '', ''], twb: [1.4, '#f0dce0', 'n'], tw: [1.5, '#fff0dc', 'n'], tws: [1.5, '#ecc8b8', 'n'], twr: [1.55, '#ec7c68', 'n'], twd: [1.55, '#c85c60', 'n'], fld: [1.7, '#b4dc94', 'r'], fll: [1.7, '#cce8a4', 'n'], rd1: [1.72, '#fcecc8', 'n'],
  c4: [1.8, '#44a48c', 'n'], c4l: [1.8, '#6cc49c', 'n'], c4d: [1.8, '#34887c', 'n'], mid: [2, '#88cc94', ''], rd2: [2.02, '#fce8bc', 'n'], c3: [2.2, '#349880', 'n'], c3l: [2.2, '#64c09c', 'n'], c3d: [2.2, '#287c70', 'n'],
  din: [3, '#8cccc0', 'i'], din2: [3, '#74bab4', 'i'], dri: [3.02, '#b8e8d4', 'i'], shu: [3.05, '#e89870', 'i'], shd: [3.06, '#c87454', 'i'], dwl: [3, '#c4e4dc', 'i'], wa1: [3, '#ffccA4', 'i'], wa2: [3, '#b8d4f0', 'i'], wa3: [3, '#dcc8f4', 'i'],
  she: [3.1, '#b0746c', 'i'], bk1: [3.12, '#e4586c', 'i'], bk2: [3.12, '#3c94b8', 'i'], bk3: [3.12, '#f4c04c', 'i'], scr: [3.12, '#fff8e4', 'i'], scd: [3.13, '#c8a890', 'i'], dia: [3.115, '#fff4dc', 'i'], dim: [3.12, '#a87060', 'i'], dir: [3.11, '#e8a840', 'i'],
  sha: [3.15, '#7090c0', 'i'], ge0: [3.2, '#74488c', 'i'], ge1: [3.24, '#e4a43c', 'i'], ge2: [3.28, '#cc7048', 'i'], ge3: [3.24, '#e8b858', 'i'], hub: [3.3, '#985868', 'i'], pen: [3.2, '#985868', 'i'], bob: [3.3, '#f4b83c', 'i'], bol: [3.31, '#fff0b0', 'i'], ch: [3.18, '#8c7898', 'i'], wgt: [3.25, '#e09c3c', 'i'], wgl: [3.26, '#ffe08c', 'i'],
  glo: [3.2, '#3c64b4', 'i'], glb: [3.2, '#5484d0', 'i'], glg: [3.24, '#ffd05c', 'i'], pie: [3.35, '#6880b8', 'i'], pil: [3.36, '#90a8d8', 'i'], tub: [3.5, '#f8bc48', 'i'], tu2: [3.51, '#fff0b4', 'i'], tu3: [3.505, '#cc7c3c', 'i'], piv: [3.61, '#90a8d8', 'i'], lens: [3.52, '#d8f4ff', 'i'], lmp: [3.6, '#584c78', 'i'], lmg: [3.61, '#e8f0f4', 'i'],
  flo: [3.9, '#c88870', 'r'], wal: [3.9, '#fff4e0', 'r'], cop: [3.92, '#f0986c', ''], coh: [3.93, '#ffbc8c', ''], cod: [3.91, '#cc7454', ''], ver: [3.94, '#74ccac', ''], roo: [3.94, '#e4685c', 'r'], rod: [3.94, '#c04c54', 'n'], rot: [3.95, '#ffa07c', ''], pip: [3.97, '#c87850', 'n'], pst: [3.5, '#584c78', 'n'], coc: [3.96, '#f4b838', 'n'], cor: [3.97, '#e84c5c', 'n'], cob: [3.96, '#c07c30', 'n'],
  olm: [3.96, '#584c78', 'n'], olg: [3.97, '#d8e4f0', 'n'], but: [4.1, '#c47c5c', ''], bud: [4.11, '#8c5058', 'n'], wtr: [4.12, '#a4d8f0', 'n'],
  gr: [4.2, '#6cc088', 'r'], grl: [4.2, '#94d898', 'n'], pth: [4.21, '#fce8bc', 'n'], pts: [4.21, '#e0c4a8', 'n'], c1: [4.4, '#2c8c78', 'n'], c1l: [4.4, '#5cb890', 'n'], c1d: [4.4, '#22706c', 'n'], gr2: [5, '#48a484', 'r'], snb: [4.5, '#ffffff', 'n'], sns: [4.5, '#c4d8f4', 'n'] };
var mats = {}, pal = {}, gl = {}, DEP = {}, INM = {}, GRE = /^(fld|fll|mid|gr|grl|gr2)$/, TRE = /^c[134][ld]?$/;
(function () {
  var nm, h, q, f;
  for (nm in PAP) { q = PAP[nm]; f = { g: q[0] < 0.1 ? 1 : q[0] < 0.9 ? 0.12 : 0 }; DEP[nm] = q[0]; if (q[2]) f.nc = f.nr = 1; if (q[2] === 'n') f.ns = 1; if (q[2] === 'i') INM[nm] = 1; mats[nm] = [q[0], '#ffffff', '#ffffff', '#ffffff', f]; }
  ['ge0', 'ge1', 'ge2', 'ge3', 'pen', 'ch', 'dri', 'scd', 'dim', 'glb', 'glo', 'lens', 'tu3', 'hub', 'pil', 'wgl', 'bol'].forEach(function (n) { mats[n][4].ns = 1; });
  mats.b1[4].g = 0.3; mats.b2[4].g = 0.16;
  WXN.forEach(function (wx, n) {
    var P = pal[wx] = {}, dull = [0, 0.1, 0.13, 0.03, 0.27, 0, 0, 0.07, 0.2, 0.04, 0.17, 0.05][n], o, e, ov, ti;
    function put(nm, h, c) { (P[nm] || (P[nm] = ['#ffffff', '#ffffff', '#ffffff']))[h] = hx(c); }
    for (h = 0; h < 3; h++) {
      e = SC[wx][h]; ov = e.o || [mix(e.s, e.b, 0.5), mix(e.s, e.b, 0.3)]; o = e.o || n === 11 || n === 3 || n === 7 ? 0 : 1;
      put('nul', h, e.s); put('sk0', h, mix(e.s, e.g, [0.4, 0.5, 0.16][h] * o)); put('sk1', h, mix(e.s, e.g, [0.2, 0.2, 0.08][h] * o)); put('sk2', h, mix(e.s, e.g, [0.08, 0.06, 0.02][h] * o)); put('sk3', h, mix(e.s, e.b, [0.3, 0.4, 0.3][h] * (o ? 1 : 0.15)));
      put('cl1', h, e.c1 || (e.o ? ov[0] : mix(e.s, e.g, 0.5))); put('cl3', h, e.c3 || (e.o ? ov[1] : mix(e.s, e.g, 0.3))); put('cl2', h, e.c2 || (e.o ? mix(ov[0], e.k, 0.15) : mix(e.s, e.b, 0.5)));
      put('ov1', h, ov[0]); put('ov2', h, ov[1]); for (ti = 1; ti < 6; ti++) put('th' + ti, h, SC.lightning[h]['c' + ti]);
      put('b1', h, mix(e.b, e.s, 0.3)); put('b2', h, mix(e.b, e.m, 0.35));
      for (nm in PAP) { if (!PAP[nm][1]) continue; o = mix(PAP[nm][1], e.b, n === 7 ? 0.2 : h ? 0.12 : 0.04 + dull * 0.4); if (GRE.test(nm)) o = mix(o, e.m, 0.6); if (TRE.test(nm)) o = mix(o, e.m, 0.25);
        put(nm, h, mix(o, e.k, [dull * 0.75, GRE.test(nm) ? 0.34 : TRE.test(nm) ? 0.36 : INM[nm] ? 0.44 : 0.34, GRE.test(nm) || TRE.test(nm) ? 0.38 : INM[nm] ? 0.52 : 0.42][h])); }
      ['tub', 'tu2'].forEach(function (t) { if (h) put(t, h, mix(PAP[t][1], e.k, h === 1 ? 0.2 : 0.3)); });
    }
    gl[wx] = { x: [SX0 + 0.01, DX0 + 0.01, MX + 0.01], y: [SY0 + 0.01, DY0 + 0.01, MY + 0.01], r: 88.01, c: [SC[wx][0].g, SC[wx][1].g, SC[wx][2].g], s: GS[n] };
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
function hw(y) { var d = DY - y; return d < 0 ? RD : m_sqrt(m_max(0, RD * RD + 8 - d * d)); }
function roofY(x) { return x < CX ? 38 - (x - 46) * 0.54 : 38 - (118 - x) * 0.54; }
function gy(x) { return x < 48 ? 58 + (48 - x) * 0.05 : 58; } /* the hilltop */
/* the outer skin at column x, where rain, hail and snow land, and what stays dry (1 hall, 2 dome) */
var TOPY = new Float32Array(128), DRY = null;
function TOPS() {
  var x, y, d; DRY = new Uint8Array(W * H); for (x = 0; x < 128; x++) { d = x - CX; y = gy(x); if (x > 45 && x < 119) y = m_abs(d) <= RD + 1.4 ? DY - m_sqrt(m_max(0, 596 - d * d)) : m_round(roofY(x)); TOPY[x] = y;
    for (y = 0; y < HF; y++) if (x > 49 && x < 114 && y > 37) DRY[y * W + x] = 1; else if (y < 38 && (y >= DY ? m_abs(d) < 22 : d * d + (y - DY) * (y - DY) < 484)) DRY[y * W + x] = 2; else if (x > 48 && x < 115 && y > roofY(x) + 1.5 && y < 40) DRY[y * W + x] = 1; }
}
/* a toothed wheel of n teeth, pitch 3.6 px, so that any two of them mesh: ns straight spokes, rim w */
var PIT = 4 / 7;
function gear(cx, cy, n, ph, ns, w, m) { var r = n * PIT, x, y, d, a, R = m_ceil(r + 1.2), dx, dy, X0 = m_floor(cx - R), Y0 = m_floor(cy - R); for (y = Y0; y <= Y0 + 2 * R + 1; y++) for (x = X0; x <= X0 + 2 * R + 1; x++) { dx = x + 0.5 - cx; dy = y + 0.5 - cy; d = m_sqrt(dx * dx + dy * dy); if (d > r + 1.05) continue; if (d > r - 0.75) { if (m_cos(n * (Math.atan2(dy, dx) - ph)) < 0) continue; } else if (d < r - 0.75 - w && d > 1.5) { a = (Math.atan2(dy, dx) - ph) * ns / TAU; a = (a - m_round(a)) * TAU / ns; if (m_abs(m_sin(a) * d) > 0.62) continue; } zs(x, y, m); } }
function mesh(th, na, pa, nb) { return th + PI - (PI - na * (th - pa)) / nb; } /* phase of the wheel b that stands at angle th from wheel a */

/* ---- the fixed parts ---- */
var CYP = [[16, 52, 6.5, 1.1, 'c4'], [20.6, 53, 9.5, 1.5, 'c4'], [26.4, 55, 15, 2.1, 'c3'], [32.6, 61, 19, 2.6, 'c1'], [39.4, 57.4, 25, 2.9, 'c1'], [125.4, 60, 32, 3.4, 'c1']];
var HSE = [[0, 45, 4, 6], [4, 46, 5, 5], [9, 44, 3, 7], [14, 45, 4, 6], [17, 46, 5, 5], [22, 46, 4, 5], [27, 47, 4, 4]], HSF = [[2, 48, 5, 4], [12, 48, 5, 4], [20, 48, 4, 3]];
function HOUSES(L, M, a, b) { L.forEach(function (h, n) { var i; zr(h[0], h[1], h[2], h[3], n % 2 ? b : a); for (i = 0; i < 2; i++) zr(h[0] - 1 + i, h[1] - 1 - i, m_max(1, h[2] + 2 - 2 * i), 1, i ? M.twr : M.twd); }); }
function BUILD(M) {
  var x, y, i, u; if (!DRY) TOPS(); zr(0, 0, W, H, M.sk3);
  zh(function (x) { return 40 - 4.5 * gs(x, 30, 17) - 3 * gs(x, 122, 14) - 2 * gs(x, 2, 8) + 0.6 * m_sin(x * 0.21); }, M.b1);
  zh(function (x) { return 44.5 - 4 * gs(x, 47, 13) - 1.5 * gs(x, 8, 9) - 3 * gs(x, 118, 10) + (hsh(m_floor(x / 3) * 1.7) > 0.55 ? 1 : 0); }, M.b2);
  HOUSES(HSE, M, M.twb, M.tws); zr(10, 38, 3, 12, M.tw); zr(12, 38, 1, 12, M.tws); for (i = 0; i < 6; i++) zr(11 - (i >> 2), 32 + i, 1 + 2 * (i >> 2), 1, M.twr); zr(9, 37, 5, 1, M.twd); zs(11, 40, M.twd);
  HOUSES(HSF, M, M.tw, M.tws);
  zh(function (x) { return x < 62 ? 51 - 0.6 * gs(x, 30, 12) + 0.4 * m_sin(x * 0.3) : 60; }, M.fld); [[0, 53, 6], [3, 55, 9], [15, 53, 5]].forEach(function (r) { zr(r[0], r[1], r[2], 1, M.fll); });
  /* the path winds down from the door in three bends */
  [[4, 51, 10], [12, 52, 9], [19, 53, 6]].forEach(function (r) { zr(r[0], r[1], r[2], 1, M.rd1); });
  zh(function (x) { return x < 62 ? 56.4 - 2.6 * smooth01(x, 14, 46) + 0.5 * m_sin(x * 0.22) : 60; }, M.mid); [[22, 54, 4], [23, 55, 5], [26, 56, 6], [29, 57, 7]].forEach(function (r) { zr(r[0], r[1], r[2], 1, M.rd2); });
  for (x = 0; x < 128; x++) { y = m_round(gy(x)); zr(x, y, 1, 64 - y, M.gr); } for (x = 34; x < 50; x++) { y = m_round(gy(x)); zr(x, y, 1, 1, M.pth); if (x < 46) zs(x, y + 1, M.pth); if (x % 5 === 2) zs(x, y, M.pts); } [[4, 62, 8], [17, 61, 6], [52, 60, 9], [70, 61, 7], [92, 60, 10], [108, 61, 6]].forEach(function (r) { zr(r[0], r[1], r[2], 1, M.grl); });
  zh(function (x) { return 63.4 - 1.6 * gs(x, 76, 22) - 1.4 * gs(x, 122, 12) - 0.7 * gs(x, 12, 14) + torn(x * 0.7 + 9) * 0.3; }, M.gr2);
  /* the rooms */
  zr(50, 37, 12, 20, M.wa1); zr(62, 37, 44, 20, M.wa2); zr(106, 37, 8, 20, M.wa3); zr(60, 26, 45, 11, M.dwl);
  /* wings: tiled roofs, white cut walls, floors */
  for (x = 46; x < 60; x++) { y = m_round(roofY(x)); zr(x, y, 1, 39 - y, (x + 1) % 4 === 0 ? M.rod : M.roo); zs(x, y, M.rot); } for (x = 105; x < 119; x++) { y = m_round(roofY(x)); zr(x, y, 1, 39 - y, (x + 1) % 4 === 0 ? M.rod : M.roo); zs(x, y, M.rot); }
  zr(48, 39, 2, 18, M.wal); zr(114, 39, 2, 18, M.wal); zr(48, HF, 68, 1, M.wal); zr(50, HF - 1, 64, 1, M.flo); zr(58, 27, 2, 9, M.wal); zr(104, 27, 2, 9, M.wal); zr(58, FL, 48, 1, M.flo); zr(58, FL + 1, 48, 1, M.wal);
  /* chart shelves: rolls seen from their ends, books, a globe-blue atlas */
  zr(61, 31, 13, 1, M.she); zr(61, 35, 13, 1, M.she); zr(73, 28, 1, 8, M.she); [[61, 29, 'bk1'], [62, 28, 'bk2'], [63, 29, 'bk3'], [70, 29, 'bk2'], [71, 28, 'bk1'], [61, 33, 'bk3'], [62, 32, 'bk1']].forEach(function (b) { zr(b[0], b[1], 1, (b[1] < 31 ? 31 : 35) - b[1], M[b[2]]); }); [[65, 29], [67, 29], [66, 27], [64, 33], [66, 33], [68, 33], [70, 33], [67, 31.6]].forEach(function (s, i) { if (i === 7) return; zr(s[0], s[1], 2, 2, M.scr); zs(s[0] + 1, s[1] + 1, M.scd); });
  /* the dial on which the sunbeam falls */
  ze(98, 30.5, 4.6, 4.6, M.dir); ze(98, 30.5, 3.6, 3.6, M.dia); zs(98, 27, M.dim); zs(98, 34, M.dim); zr(94, 30, 1, 1, M.dim); zr(102, 30, 1, 1, M.dim);
  /* pier of the telescope, stand of the globe */
  zp([[79, 29], [85, 29], [87, 36], [77, 36]], M.pie); zr(79, 31, 1, 5, M.pil); zr(76, 35, 12, 1, M.pie);
  zr(65, 51, 1, 5, M.hub); zr(62, 55, 7, 1, M.hub); zr(63, 54, 5, 1, M.hub);
  /* wall chart with a constellation; pulleys of the weights */
  zr(107, 38, 6, 1, M.lmp);
  /* lamps: two in the hall, one over the shelves, brackets outside */
  zr(61, 38, 1, 2, M.lmp); zr(60, 40, 3, 1, M.lmp); zr(60, 41, 3, 2, M.lmg); zr(102, 38, 1, 2, M.lmp); zr(101, 40, 3, 1, M.lmp); zr(101, 41, 3, 2, M.lmg); zr(74, 28, 3, 1, M.lmp); zr(74, 29, 3, 2, M.lmg);
  zr(45, 45, 3, 1, M.olm); zr(44, 46, 3, 1, M.olm); zr(44, 47, 3, 3, M.olg); zr(44, 50, 3, 1, M.olm);
  /* rain butt under the right gutter, with its pipe */
  zr(45, 38, 2, 1, M.pip); zr(117, 38, 2, 1, M.pip); zr(118, 38, 1, 13, M.pip); zr(116, 53, 5, 5, M.but); zr(116, 54, 5, 1, M.bud); zr(116, 57, 5, 1, M.bud);
  /* masts of weathercock and wind cups */
  zr(52, 29, 1, 7, M.pst); zr(111, 27, 1, 8, M.pst);
}

world({
  id: 'oldobservatory', noBank: true, ownWx: true, ud: 5, name: 'Old Observatory', how: 'A great observatory on a hilltop, cut open like a paper model: clockwork turns the copper dome and the brass telescope after the sky, wheels mesh, weights sink, a sunbeam wanders over the dial, stars circle the pole at night, and the dome shuts by itself when rain or snow comes',
  mats: mats, pal: pal, gl: gl, sh: [1, 0.9, 0.7], rc: '#effffc',
  build: BUILD,
  init: function (S) {
    var k = S.k0, h = k.el < -0.08 ? 2 : k.el < 0.42 ? 1 : 0, w = S.wi, i, r; S.H = h; S.bg = 1e9;
    ['rn', 'fk2', 'hs', 'sp2', 'Ld', 'Gd', 'P', 'G', 'rg', 'hp', 'lf2', 'sl'].forEach(function (q) { S[q] = []; });
    for (i = 0; i < 12; i++) { r = i === w ? 1 - E7 : E7; S.Ld.push(r); S.Gd.push(r); S.P.push(r); S.G.push(r); }
    S.op = OPEN[w] + E7; S.az = AZT(w, h, 0) + E7; S.el = OPEN[w] ? ELT(S.az, h) : PI / 2 - E7; S.gp = 0.3 + E7; S.gv = 0.9 + E7; S.lg = LGR[w][h] + E7; S.ld = LDO[w][h] + E7; S.lo = LOUT[w][h] + E7; S.lf = E7 - E7; S.lfi = 0; S.lft = 2.2; S.fsh = E7; S.tl = (h || w === 4 ? 1 : 0) + E7; S.snf = S.rnf = S.hlf = E7; S.rbt = -1 - E7; S.rbv = E7; S.wet = false; S.wd = E7; S.sno = E7; S.dsc = [SX0 + E7, SY0 + E7, 1 - E7, 70 + E7, 1 - E7]; S.ane = E7; S.wc = E7; S.bul = (WET[WXN[w]] || w === 4 ? 1 : 0.4) + E7; S.gst = E7; S.sn_ = (w === 3 ? 1 : 0) + E7; S.bx = E7; S.bz = E7; S.jog = E7;
    for (i = 0; i < 2; i++) S.sl.push({ t: 7.5 + i * 11 + E7, s: -1 - E7, c: 1 - E7 });
    for (i = 0; i < 110; i++) S.rn.push({ x: rR(-20, 130), y: rR(-6, 64), on: false, d: i % 3, s: rR(0.85, 1.15) }); for (i = 0; i < 64; i++) S.fk2.push({ x: rR(-6, 130), y: rR(-4, 56), on: w === 3 || w === 10 && i % 3 === 0, d: rU(), ph: rR(0, 6) }); for (i = 0; i < 24; i++) S.hs.push({ x: rR(2, 126), y: rR(-60, 30), v: 74.001, vx: 1.001, b: 0, on: w === 9, w: E7 });
    r = rng(23); for (i = 0; i < 120; i++) S.hp.push([m_floor(r() * 126), r(), r()]);
  },
  dyn: function (k, S, M) { HOUSE_(k, S, M); },
  post: function (k, S, M) { POST(k, S, M); },
  ev: [{ id: 'balloon', mean: 1300, dur: 40, noNight: true, ok: function (q) { return !q.night && !q.rain && !q.snow && q.wind < 22 && (!q.o.page || /clear|partly/.test(q.o.page)); }, draw: function (e) { var a = env(e.p, 0.08, 0.9), x = -8 + e.p * 58, y = 30 - e.p * 6; pdsp(['.rwr.', 'rrwrr', 'rrwrr', '.rwr.', '.....', '..b..'], { r: '#f08060', w: '#fff2d0', b: '#a05a70' }, x, y, false, a, 0.95); } },
    { id: 'shootingstar', mean: 500, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var p = e.p, a = env(p, 0.2, 0.6), i; for (i = 0; i < 12; i++) pd(46 - p * 34 + i, 20 + p * 9 - i * 0.35, 0.3, '#ffffff', a * (1 - i / 12)); } }]
});

/* ---- wind: gusts run from left to right; on still days a breath of wind crosses every 18 s ---- */
function GU(S, x) { var u = m_sin(x * 0.045 - S.T * 1.05) + 0.5 * m_sin(x * 0.02 - S.T * 0.47); return clamp(u * 0.75, 0, 1); }
function BRZ(S, x) { var u = (x - S.bx) / 9; return S.bz * m_exp(-u * u); }
function CYPR(S, M, p, n) { /* a cypress: a slim flame with torn sides, lit from the left; bends with the gusts, carries snow */
  var h = p[2], j, y, u, w, x, a, b, c, e, m = M[p[4]], l = M[p[4] + 'l'], d = M[p[4] + 'd'], z = h / 24, bd = S.gst * (0.5 + 2.6 * GU(S, p[0])) * z + 3 * BRZ(S, p[0]) * z + 0.4 * m_sin(S.T * 1.1 + n * 1.7) * z, sn = m_max(S.sn_, 0.4 * S.G[10]), k = n * 3 + 2, nt = S.nt;
  zr(m_round(p[0]), p[1] - 1, 1, 1, d);
  for (j = 1; j < h; j++) { y = m_round(p[1] - 1 - j); u = j / h; x = p[0] + bd * u * u; w = p[3] * m_pow(m_sin(PI * (0.76 * (1 - u) + 0.02)), 0.95) * (0.86 + 0.28 * hsh(m_floor(j / 2) * 2.3 + k)); a = m_round(x - w); b = m_round(x + w); c = x + w * (nt ? -0.1 : 0.3);
    for (e = a; e <= b; e++) zs(e, y, sn > 0.1 && p[3] > 0.5 && hsh(m_floor(j / 2) * 3.1 + k + (e > x ? 7 : 0)) < sn * 0.62 && (e === a || e === a + 1 && w > 1.2 || e === b && j % 4 < 2) ? (e < x ? M.snb : M.sns) : nt ? (e > c + w * 0.45 ? l : e < c - w * 0.3 ? d : m) : e < x - w * 0.3 ? l : e > c ? d : m); }
}

/* ---- the clockwork ---- */
/* where the dome looks: by day it follows the sun, under cloud it searches the whole sky, at night it goes from the stars round the pole on the left to the moon on the right and back every 40 s */
function AZT(w, h, T) { var u; if (w === 1) return 0.95 * m_sin(T * 0.21 - 1.2); if (w === 7) return -0.85 + 0.22 * m_sin(T * 0.24); if (w === 11) return -0.95 + 0.1 * m_sin(T * 0.3); if (w === 3 || w === 10) return 0.5 * m_floor(((T + 4) / 11) % 2); if (w === 4) return -0.35; if (!OPEN[w]) return -0.2 + 0.4 * m_sin(T * 0.14); if (h === 2) { u = (T + 3) % 40; return -0.98 + 0.06 * m_sin(T * 0.5) + 1.96 * smooth01(u, 18, 25) * (1 - smooth01(u, 33, 40)); } if (h === 1) return -1 + 0.24 * m_sin(T * 0.23 + 1); return -0.85 + 0.3 * m_sin(T * 0.22 + 0.6); }
function ELT(az, h) { return (h === 1 ? 0.36 : 0.52) + 0.75 * (1 - smooth01(m_abs(az), 0.1, 0.85)); }
function MACHINE(S, k) {
  var pg = S.wi, dt = k.dt, a = AZT(pg, S.H, S.T), op = OPEN[pg], q, v = S.az, e = S.el;
  if (op > 0.1) { S.op = ap(S.op, op, dt / 4.5); S.az += clamp(a - S.az, -dt * 0.36, dt * 0.36); if (S.op > 0.3) S.el += clamp(ELT(S.az, S.H) - S.el, -dt * 0.3, dt * 0.3); }
  else { S.el += clamp(PI / 2 - S.el, -dt * 0.42, dt * 0.42); if (S.el > 1.15) S.op = ap(S.op, 0, dt / 4); if (S.op < 0.05) S.az += clamp(a - S.az, -dt * 0.3, dt * 0.3); }
  q = m_abs(S.az - v) / m_max(dt, 0.001) * 6 + m_abs(S.el - e) / m_max(dt, 0.001) * 3; S.gv += (clamp(0.85 + q, 0.85, 2.3) - S.gv) * (1 - m_exp(-dt * 2)); S.gp += dt * S.gv;
  S.gst = S.P[5] + 1.6 * S.P[4] + 0.22 * S.P[6] + 0.1; S.bz = S.P[0] + 0.7 * S.P[1] + 0.6 * S.P[6] + 0.3 * S.P[11]; S.bx = ((S.T * 14 + 215) % 252) - 24; S.nt = S.H === 2;
  S.ane += dt * (1.2 + 7 * S.wd + 1.5 * S.P[4] + 3 * k.wf); S.bul = ap(S.bul, WET[WXN[pg]] || pg === 4 ? 1 : 0.4, dt / 12);
}
function DOME(S, M) { /* inside of the shell: panels and ribs that wander as it turns, the copper shutter; through the open slit one sees the real sky */
  var y, x, h, i, a = S.az, w = 0.34, u = w * S.op, x0, x1, xa, xb, m, d, cb = m_cos(a) > 0, q, hh;
  for (y = DY - RD + 1; y < DY; y++) { h = hw(y) - 1; hh = m_sqrt(m_max(0, 484 - (DY - y) * (DY - y))); xa = m_round(CX + m_sin(a - w) * h); xb = m_round(CX + m_sin(a + w) * h); x0 = m_round(CX + m_sin(a - u) * h); x1 = m_round(CX + m_sin(a + u) * h); if (S.op < 0.02 || !cb) x1 = x0 - 1;
    for (x = m_ceil(CX - h); x <= CX + h; x++) { if (x >= x0 && x <= x1) continue; if (cb && x >= xa && x <= xb) m = M.shu; else { d = Math.asin(clamp((x - CX) / h, -1, 1)) - a - w; d = (d / TAU + 2) % 1 * 14; m = d - m_floor(d) < 0.16 && h > 9 ? M.dri : m_floor(d) & 1 ? M.din2 : M.din; } i = pI(x, y); if (DD[m] >= DD[B[i]]) B[i] = m; }
    if (cb) { zs(xa, y, M.shd); zs(xb, y, M.shd); if (S.op > 0.04) { zs(x0 - 1, y, M.shd); zs(x1 + 1, y, M.shd); } else zs(m_round(CX + m_sin(a) * h), y, M.shd); } }
  /* the shell in section: copper inside, green with age outside */
  for (y = 0; y < DY; y++) for (x = 56; x < 109; x++) { d = (x - CX) * (x - CX) + (y - DY) * (y - DY); if (d < 484 || d > 625) continue; zs(x, y, d > 578 ? M.ver : d > 529 ? M.cop : M.cod); }
  zr(56, 25, 5, 1, M.ver); zr(104, 25, 5, 1, M.ver); zr(56, 26, 5, 1, M.cop); zr(104, 26, 5, 1, M.cop); zr(CX - 1, 0, 3, 1, M.coh); zr(CX, 0, 1, 2, M.coh);
  /* toothed ring under the shell */
  zr(61, 26, 43, 1, M.ge2); q = m_floor(S.az * 22 + 440); for (x = 61; x < 104; x++) if (((x - q) % 3 + 3) % 3) zs(x, 27, M.ge2);
}
function TUBE(c, s, t0, t1, h0, h1, m) { /* one length of the tube: t along it, h across */ var x, y, u, v, dx, dy, R = m_ceil(m_max(m_abs(t0), m_abs(t1)) + 3), X = m_ceil(m_abs(c) * R + 3), Y = m_ceil(m_abs(s) * R + 3); for (y = PVY - Y; y <= PVY + Y; y++) for (x = CX - X; x <= CX + X; x++) { dx = x - CX; dy = y + 0.5 - PVY; u = c * dx + s * dy; if (u < t0 || u > t1) continue; v = c * dy - s * dx; if (v >= h0 && v <= h1) zs(x, y, m); } }
function SCOPE(S, M) { var c = m_cos(S.el) * m_sin(S.az) * 1.08, s = -m_sin(S.el), p = m_sqrt(c * c + s * s), q, sd; if (p > 1) p = 1; q = m_sqrt(c * c + s * s); c /= q; s /= q; if (S.el > 1.565) { c = 0; s = -1; } sd = 2 * clamp(c * 3, -1, 1);
  TUBE(c, s, -10.4 * p, -6 * p, -1.5, 1.5, M.tu3); TUBE(c, s, -6.6 * p, 18 * p, -2.7, 2.7, M.tub); TUBE(c, s, -6.6 * p, 18 * p, sd - 0.8, sd + 0.8, M.tu3); TUBE(c, s, 4.5 * p, 6 * p, -3.1, 3.1, M.tu2); TUBE(c, s, 16.6 * p, 19 * p, -3.6, 3.6, M.tu2); TUBE(c, s, 19 * p, 20 * p, -2.6, 2.6, M.lens); TUBE(c, s, -11.4 * p, -9.4 * p, -1.7, 1.7, M.tu2);
  ze(CX, PVY + 1, 2.2, 2.2, M.lmp); zr(CX - 1, PVY, 3, 3, M.piv); zs(CX, PVY + 1, M.tu2); }
var GX = [82.5, 48], TH1 = -0.42, TH2 = 0.76, TH3 = 2.72;
function WORKS(S, M) { var x, y, q, p0 = -S.gp * 6 / 14, x1 = GX[0] + 20 * PIT * m_cos(TH1), y1 = GX[1] + 20 * PIT * m_sin(TH1), p1 = mesh(TH1, 14, p0, 6), x2 = x1 + 16 * PIT * m_cos(TH2), y2 = y1 + 16 * PIT * m_sin(TH2), p2 = mesh(TH2, 6, p1, 10), x3 = GX[0] + 20 * PIT * m_cos(TH3), y3 = GX[1] + 20 * PIT * m_sin(TH3), p3 = mesh(TH3, 14, p0, 6), u, T = S.T, a;
  /* the shaft carries the drive up to the ring of the dome */
  x = m_floor(x1); zr(x, 28, 1, 12, M.sha); for (y = 29; y < 40; y++) if (((y + m_floor(S.gp * 1.4)) % 4 + 4) % 4 === 0) zs(x, y, M.tu2); zr(x - 1, 28, 3, 1, m_floor(S.gp * 1.4) & 1 ? M.ge1 : M.tu2);
  gear(GX[0], GX[1], 14, p0, 5, 1.5, M.ge1); gear(x2, y2, 10, p2, 3, 1.2, M.ge2); gear(x1, y1, 6, p1, 3, 3, M.ge0); gear(x3, y3, 6, p3, 3, 3, M.ge0); zr(m_floor(GX[0]) - 1, 47, 3, 3, M.hub); zs(m_floor(GX[0]), 48, M.tu2); zs(m_floor(x1), m_floor(y1), M.tu2); zs(m_floor(x2), m_floor(y2), M.tu2); zs(m_floor(x3), m_floor(y3), M.tu2);
  /* two weights on one chain: one sinks while it lifts the other */
  u = 0.5 - 0.5 * m_cos(T * TAU / 30 + 0.9); q = m_round(9 * u); a = m_floor(T * 1.2); for (y = 39; y < 41 + 9; y++) { if (y < 42 + q && (y + q) % 2) zs(108, y, M.ch); if (y < 51 - q && (y + q) % 2 === 0) zs(112, y, M.ch); } zr(107, 42 + q, 3, 5, M.wgt); zr(107, 42 + q, 1, 4, M.wgl); zr(111, 51 - q, 2, 5, M.wgt); zr(111, 51 - q, 1, 4, M.wgl); zr(107, 39, 6, 1, M.pen);
}
function PEND(S, M) { /* the pendulum swings under its scape wheel */ var a = 0.33 * m_sin(S.T * 2.6), s = m_sin(a), c = m_cos(a), x = m_round(55 + 12 * s), y = m_round(40 + 12 * c), q; ze(55, 40, 2, 2, M.ge2); q = m_floor(S.T * 2.6 / PI) % 4; zs(55 + [0, 1, 0, -1][q], 40 + [-1, 0, 1, 0][q], M.tu2); zl(55, 40, x, y, M.pen); zr(x - 1, y - 1, 3, 4, M.bob); zr(x - 2, y, 5, 2, M.bob); zs(x - 1, y, M.bol); zs(x - 1, y - 1, M.bol); }
var GST = [[0.2, -2], [0.9, 1], [1.5, -3], [2.1, 2], [2.6, -1], [3.3, 3], [3.8, -2], [4.4, 0], [4.9, 2], [5.5, -3], [5.9, 1]];
function GLOBE(S, M) { /* a celestial globe turned by the train: gold stars wander over the blue ball inside a brass ring */
  var x, y, h, i, a, r = S.gp * 0.3; for (y = -4; y <= 4; y++) { h = m_sqrt(21 - y * y); for (x = -m_floor(h); x <= h; x++) zs(65 + x, 46 + y, x + y < -1 ? M.glb : M.glo); }
  for (i = 0; i < GST.length; i++) { a = GST[i][0] + r; if (m_cos(a) < 0.1) continue; h = m_sqrt(20 - GST[i][1] * GST[i][1]); zs(65 + m_round(m_sin(a) * h * 0.9), 46 + GST[i][1], M.tu2); }
  for (i = -30; i < 31; i++) { a = i * 0.062 + 0.35; zs(65 + m_round(5.7 * m_sin(a - PI / 2 + 1.2)), 46 + m_round(5.7 * m_cos(a - PI / 2 + 1.2)), M.glg); } zr(59, 46, 1, 1, M.glg); zr(71, 46, 1, 1, M.glg); }
var COCK = [['.r.......t', 'rrg.....tt', 'ggg....ttt', 'ygg...gttt', '.ggggggtt.', '..gggggg..', '...gggg...', '....gg....'], ['..r....', '.rrg..t', '.ggg.tt', '.yggttt', '..gggt.', '..ggg..', '...gg..', '...g...'], ['..r..', '..r..', '.ggg.', '.ggg.', '.ggg.', '.ggg.', '..g..', '..g..']];
function VANE(S, M) { /* the weathercock looks into the wind, which comes from the left; gusts make it swing, a storm turns it right round */
  var T = S.T, a = 0.28 * m_sin(T * 0.31) + S.P[5] * 0.75 * m_sin(T * 1.25 + m_sin(T * 0.6)) + S.P[4] * (2.4 * m_sin(T * 0.8) + 1.1 * m_sin(T * 1.7)), c = m_cos(a), i = m_abs(c) > 0.78 ? 0 : m_abs(c) > 0.3 ? 1 : 2, s = COCK[i], w = s[0].length, x = 52 - (w >> 1) + (i === 0 && c < 0 ? 1 : 0); zsp(s, { r: M.cor, g: M.coc, t: M.cob, y: M.coh }, x, 21, c < 0); zr(50, 31, 5, 1, M.pst);
  for (i = 0; i < 3; i++) { a = m_cos(S.ane + i * TAU / 3); x = m_round(111 + 3.4 * a); zl(111, 26, x, 26, M.pst); zr(x, 26, 1, 2, M.cor); } }

/* ---- sky ---- */
function TEAR(x0, by, L, sd, m, g) { /* one torn sheet of paper: steps of [width, height] over an uneven base */ var i, j, x = 0, h = 0, t, b; for (i = 0; i < L.length; i++) for (j = 0; j < L[i][0]; j++, x++) { t = L[i][1]; h = x ? h + clamp(t - h, -g, g) : t; b = by - m_floor(hsh(m_floor(x / 4) * 5.1 + sd) * 1.8); t = m_round(h + (hsh(m_floor(x / 2) * 3.7 + sd) > 0.6 ? 1 : 0)); if (t > 0) zr(x0 + x, by - t, 1, m_max(1, b - by + t), m); } }
var OVC = { 3: [[22, 0.03, 1.5, 1], [10, -0.03, 1.1, 0.7]], 1: [[20, -0.03, 1.2, 0.7], [9, 0.02, 1, 0.5]], 2: [[25, 0.05, 1.4, 0.8], [13, -0.04, 1.2, 0.6]], 4: [[31, 0.04, 1, 1.6], [24, 0.2, 1.6, 1.5]], 8: [[33, 0, 0.8, 0.7], [20, 0, 1, 0.7]], 9: [[17, -0.14, 1.2, 0.9], [8, -0.12, 0.8, 0.6]], 10: [[29, -0.02, 0.8, 1.5], [17, 0.03, 0.7, 1.2]] }, OV0 = [-14, 0, 1, 0.6], OVP = [[0, 0, 0, 0], [0, 0, 0, 0]];
function OVER(S, T, M) { var l, i, j, w, a, x, y, b, v, m, d; for (l = 0; l < 2; l++) { a = OVP[l]; for (j = 0; j < 4; j++) a[j] = 0; for (i = 0; i < 12; i++) { w = OVC[i] ? OVC[i][l] : OV0; for (j = 0; j < 4; j++) a[j] += S.W[i] * w[j]; } if (a[0] < -8) continue; m = l ? M.ov1 : M.ov2; d = DD[m]; for (x = 0; x < W; x++) { v = x + T * (l ? 1.5 : 0.9) + l * 90; b = m_round(a[0] + a[1] * (x - 64) + a[2] * (m_sin(v * 0.05 + l) * 1.2 + 0.7 * m_sin(v * 0.13 + 2)) + a[3] * (torn(v * 0.4) - 1)); if (b > 44) b = 44; for (y = 0; y < b; y++) { i = pI(x, y); if (DD[B[i]] <= d) B[i] = m; } } } }
/* [weather, x, base, drift, comes from, back sheet, front sheet, belly]; a sheet is [dx, dy, steps] */
var CLOUDS = [
  [6, 1, 33, 4, -1, [3, -2, [[4, 2], [5, 5], [3, 9], [6, 12], [2, 10], [5, 13], [4, 9], [3, 7], [6, 5], [4, 2]]], [0, 0, [[6, 2], [4, 5], [3, 8], [5, 7], [2, 10], [6, 8], [4, 6], [7, 4], [5, 2], [4, 1]]], [4, 0, [[8, 1], [5, 3], [7, 2], [4, 3], [9, 1]]]],
  [6, 103, 30, 4, 1, [2, -2, [[3, 2], [4, 4], [3, 7], [5, 9], [2, 7], [6, 5], [5, 3]]], [0, 0, [[5, 1], [4, 4], [3, 6], [6, 5], [4, 3], [6, 2]]], [3, 0, [[7, 1], [5, 2], [9, 1]]]],
  [5, 14, 27, 9, -1, [8, -2, [[8, 1], [5, 3], [3, 5], [7, 4], [4, 2], [5, 1]]], [0, 0, [[10, 1], [6, 2], [5, 4], [8, 3], [4, 2], [7, 1]]], [9, 0, [[7, 1], [8, 2], [5, 1]]]],
  [5, 100, 27, 9, 1, [5, -3, [[6, 1], [4, 3], [5, 4], [6, 2], [4, 1]]], [-2, 0, [[7, 1], [6, 2], [3, 4], [6, 3], [8, 1]]], [3, 1, [[8, 1], [6, 2], [7, 1]]]]];
var RR0 = [13, 26, 41], SKR = null, SKA = null, SKK = -1;
function RINGS(S, M, w3) { /* the sky is clockwork: discs of paper with toothed edges, turning slowly about the sun and at night about the pole */
  var x, y, i, j = 0, d, q, e, mm = [M.sk0, M.sk1, M.sk2], N = [12, 20, 30], r = S.T * 1.6, cx = m_round(SX0 * w3[0] + DX0 * w3[1] + PX0 * w3[2]), cy = m_round(SY0 * w3[0] + DY0 * w3[1] + PY0 * w3[2]), key = cx * 100 + cy; if (!SKR) { SKR = new Float32Array(W * 46); SKA = new Float32Array(W * 46); } if (key !== SKK) { SKK = key; for (y = 0; y < 46; y++) for (x = 0; x < W; x++, j++) { d = (x - cx) * (x - cx) + (y - cy) * (y - cy); SKR[j] = d > 2025 ? 99 : m_sqrt(d); SKA[j] = d > 2025 ? 0 : Math.atan2(y - cy, x - cx) / TAU * 256 + 256; } j = 0; }
  for (y = 0; y < 46; y++) for (x = 0; x < W; x++, j++) { d = SKR[j]; if (d > 44) continue; i = pI(x, y); if (B[i] !== M.sk3) continue; for (q = 0; q < 3; q++) { e = d - RR0[q]; if (e < -1.6 || e < 1.6 && e < SIN8[((SKA[j] + (q % 2 ? -1 : 1) * r * (1.4 - q * 0.35)) * N[q]) & 255] / 127 * 1.5) { B[i] = mm[q]; break; } } } }
function SKY(S, M, T) { var n, d, u, x; for (n = 0; n < 4; n++) { d = CLOUDS[n]; u = S.P[d[0]]; if (u < 0.005) continue; x = m_round(d[1] + d[3] * m_sin(T * 0.12 + n * 2) + (1 - u) * 80 * d[4]); TEAR(x + d[5][0], d[2] + d[5][1], d[5][2], n * 7 + 1, M.cl3, 2); TEAR(x + d[6][0], d[2] + d[6][1], d[6][2], n * 7 + 3, M.cl1, 2); TEAR(x + d[7][0], d[2] + d[7][1], d[7][2], n * 7 + 5, M.cl2, 2); }
  OVER(S, T, M); }

/* ---- everything that moves, stamped in paper ---- */
var EDGE_ = null, LGE = [[0.7, 0.55], [0.35, 0.3], [0.35, 0.3], [0.6, 0.5], [0.5, 0.4], [0.7, 0.5], [0.65, 0.5], [0.35, 0.2], [0.35, 0.3], [0.7, 0.45], [0.35, 0.25], [0.8, 0.6]];
function HOUSE_(k, S, M) {
  var w3 = k.w3, dt = k.dt, pg = S.wi, i, q, c, u, h; EDGE_ = EDGE; EDGE = LGE; hour(S, w3);
  for (i = 0; i < 12; i++) { q = i === pg ? 1 : 0; S.Ld[i] += clamp(q - S.Ld[i], -dt / 12, dt / 12); S.P[i] = smooth01(S.Ld[i], 0.28, 1); S.Gd[i] += clamp(q - S.Gd[i], -dt / 18, dt / 18); S.G[i] = smooth01(S.Gd[i], 0.3, 1); }
  S.sno = S.G[3] + 0.5 * S.G[10]; S.sn_ = ap(S.sn_, S.G[3], dt); k.sa = 0.001; S.wd = clamp((k.wf - 0.32) * 2.6, 0, 1); MACHINE(S, k);
  /* the sun slips behind the hills under cloud, the moon behind the deck */
  c = S.P; u = c[1] + c[2] + c[8] + c[9] + c[10] + c[4] + c[3]; h = smooth01(u, 0.2, 0.9); q = smooth01(u + c[7] + c[11] * 0.6, 0.05, 0.8); S.dsc[4] = 1 - q;
  S.dsc[0] = SX0 + (DX0 - SX0) * w3[1]; S.dsc[1] = SY0 * w3[0] + DY0 * w3[1] + 70 * w3[2] + h * 24 * w3[1] - h * 6 * w3[0]; S.dsc[2] = (1 - smooth01(c[7], 0.05, 0.8)) * (1 - smooth01(u, 0.7, 1)) * (1 - smooth01(c[11], 0.1, 0.7) * (1 - w3[1])) * (1 - smooth01(S.rbv, 0, 0.5)); S.dsc[3] = MY + 46 * (1 - smooth01(w3[2], 0.45, 1)) - h * 6 * w3[2];
  RINGS(S, M, w3); if (!W3.strip) SKY(S, M, S.T);
  for (i = 0; i < CYP.length; i++) CYPR(S, M, CYP[i], i);
  DOME(S, M); SCOPE(S, M); WORKS(S, M); PEND(S, M); GLOBE(S, M); VANE(S, M);
  zr(117, m_round(57 - 3.6 * S.bul), 3, 1, M.wtr); zr(117, m_round(57 - 3.6 * S.bul) + 1, 3, 5, M.bud); zr(117, 54, 3, 4, M.but); zr(116, 55, 5, 1, M.bud); if (S.bul > 0.8) zr(116, 53, 5, 1, M.wtr);
}

/* ---- light and weather ---- */
var SKYM = null, CAP = null, LITC = null, GND = null, LMG = null, LMD = null, FGA = new Float32Array(256), FGS = new Float32Array(128), S_DAY = 1;
var ICE = [240, 246, 255], TW1 = [255, 226, 130], TW2 = [255, 190, 90], WHT = [255, 255, 255], STC = [236, 244, 255], NSL = [16, 32, 76], WLL = [255, 244, 200], GOLD = [255, 200, 110], RBC = RB.map(function (c) { return C(c); });
var FOGA = { b1: 0.95, b2: 0.93, twb: 0.84, tw: 0.8, tws: 0.84, twr: 0.78, twd: 0.8, fld: 0.84, fll: 0.84, rd1: 0.84, c4: 0.76, c4l: 0.76, c4d: 0.76, mid: 0.72, rd2: 0.7, c3: 0.52, c3l: 0.52, c3d: 0.52, gr: 0.4, grl: 0.4, pth: 0.34, pts: 0.34, c1: 0.24, c1l: 0.24, c1d: 0.24, gr2: 0.2, but: 0.16, bud: 0.2, wtr: 0.2, olm: 0.1, olg: 0.01 };
function TABLES(M) {
  var q, x, y, c, d; SKYM = new Uint8Array(256); CAP = new Uint8Array(256); GND = new Uint8Array(256); LITC = new Float32Array(768); ['nul', 'sk0', 'sk1', 'sk2', 'sk3'].forEach(function (n) { SKYM[M[n]] = 1; });
  ['gr', 'grl', 'gr2', 'pth', 'pts'].forEach(function (n) { GND[M[n]] = 1; }); ['fld', 'fll', 'mid', 'rd1', 'rd2'].forEach(function (n) { GND[M[n]] = 2; }); GND[M.twr] = GND[M.twd] = 3; GND[M.b2] = GND[M.b1] = 4;
  for (q in M) if (PAP[q]) { d = DEP[q]; FGA[M[q]] = d < 0.4 ? 0 : d < 0.95 ? 0.5 : FOGA[q] || 0.08; CAP[M[q]] = /^(roo|rot|rod|but|olm|pst)$/.test(q) ? 1 : 0; c = C(PAP[q][1] || '#808080'); LITC[M[q] * 3] = m_min(255, c[0] * 1.02 + 6); LITC[M[q] * 3 + 1] = c[1] * 0.89; LITC[M[q] * 3 + 2] = c[2] * 0.68; }
  LMG = new Float32Array(W * 64); LMD = new Float32Array(W * 64); for (y = 0; y < 64; y++) for (x = 0; x < W; x++) { c = m_min(m_sqrt((x - 61) * (x - 61) + (y - 43) * (y - 43)), 2 + m_sqrt((x - 102) * (x - 102) + (y - 43) * (y - 43))); LMG[y * W + x] = clamp(1.14 - c / 42, 0.3, 1); c = m_sqrt((x - 75) * (x - 75) + (y - 31) * (y - 31) * 1.3); LMD[y * W + x] = clamp(1.12 - c / 46, 0.15, 1); }
}
function L_IN(g, d) { /* lamplight gives the rooms their own warm colours back */ var x, y, o, q, a, z, p; for (y = 4; y < HF; y++) for (x = 50, o = (y * W + 50) * 3, p = pI(50, y); x < 114; x++, o += 3, p++) { z = DRY[y * W + x]; if (!z) continue; q = B[p]; if (DD[q] < 2.9 || DD[q] > 3.905) continue; a = z === 1 ? LMG[y * W + x] * g : LMD[y * W + x] * d; if (a < 0.02) continue; q *= 3; fb[o] += (LITC[q] - fb[o]) * a; fb[o + 1] += (LITC[q + 1] - fb[o + 1]) * a; fb[o + 2] += (LITC[q + 2] - fb[o + 2]) * a; } }
function L_RAY(S, M, c, a, sl, sd) { /* the beam through the open slit crosses the dome room and wanders over the dial; sd -1 from the left, 1 from the right */
  var x, y, o, d, q, w = 3.6 * S.op, xs = CX + m_sin(S.az) * 20, y0 = 13, e, L = m_min(1, a); if (a < 0.02 || w < 0.5) return;
  for (y = 6; y < 36; y++) for (x = 60, o = (y * W + 60) * 3; x < 104; x++, o += 3) { if (DRY[y * W + x] !== 2) continue; q = B[pI(x, y)]; if (DD[q] < 2.9 || DD[q] > 3.6) continue; e = (x - xs) * -sd; if (e < -1) continue; d = m_abs(y - y0 - e * sl); if (d > w) continue; blend(o, c, q === M.dia || q === M.dir ? m_min(0.95, L * 1.7) : L * (d > w - 1.2 ? 0.45 : 0.8) * (DD[q] > 3.3 ? 0.6 : 1)); } }
function L_BEAM(S, c, a) { /* in fog the lamplight of the dome stands as a broad beam before the slit and sweeps slowly over the valley */
  var x, y, o, u, v, w, q, s = -0.3 - 0.16 * m_sin(S.T * 0.24), cc = -m_sqrt(1 - s * s), X = CX - 20, Y = 16; if (a < 0.02) return; for (y = 0; y < 52; y++) for (x = 0, o = y * W * 3; x < 66; x++, o += 3) { if (DRY[y * W + x]) continue; u = (x - X) * cc + (y - Y) * s; if (u < 0) continue; v = m_abs((x - X) * -s + (y - Y) * cc); w = 3.5 + u * 0.2; if (v > w) continue; q = DD[B[pI(x, y)]]; if (q > 3.9) continue; blend(o, c, a * (1 - u / 84) * m_min(1, (1 - v / w) * 2.2)); } }
function L_CAP(c, u) { var x, y, i, q, d, a; for (y = 1, i = pI(0, 1); y < 63; y++, i += ST - W) for (x = 0; x < W; x++, i++) { q = B[i]; if (!CAP[q] || DRY[y * W + x]) continue; d = DD[q]; a = DD[B[i - ST]] < d - 0.02 && B[i - ST] !== q ? 0.96 : DD[B[i - 2 * ST]] < d - 0.1 ? 0.92 : DD[B[i - 3 * ST]] < d - 0.1 ? 0.7 * u : 0; if (a) blend((y * W + x) * 3, c, a * u); } }
function L_RIM(c, u, sd) { /* light from one side finds every outer edge that faces it */ var x, y, i, d; for (y = 1; y < 60; y++) for (x = 1, i = pI(1, y); x < 127; x++, i++) { d = DD[B[i]]; if (d < 1.38 || DRY[y * W + x]) continue; if (DD[B[i + sd]] < d - 0.12 || d > 3 && DD[B[i - ST]] < d - 0.4) blend((y * W + x) * 3, c, u * (d < 2.3 ? 0.5 : 0.85)); } }
var SHT = new Float32Array(760);
function L_SHADE(S, a) { /* cloud shadows sail over town, hill and house */ var x, y, o, q; for (x = 0; x < 760; x++) SHT[x] = 1 - a * (1 - smooth01(m_sin((x / 5 - 10 - S.T * 9) * TAU / 104), -0.25, 0.3)); for (y = 0; y < 64; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { if (DD[B[pI(x, y)]] < 0.95 || DRY[y * W + x]) continue; q = SHT[5 * x + 100 - (y - 40)]; fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= q * 0.7 + 0.3; } }
function L_DISC(cx, cy, R, c, h, a) { var x, y, d, o, q; cx = m_round(cx); cy = m_round(cy); if (a < 0.02) return; for (y = m_max(0, cy - 10); y <= cy + 10 && y < 48; y++) for (x = m_max(0, cx - 10); x <= m_min(127, cx + 10); x++) { d = m_sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)); if (d > R + 4 || !SKYM[B[pI(x, y)]]) continue; o = (y * W + x) * 3; if (d <= R + 0.3) blend(o, c, a); else if (d <= R + 2.4) blend(o, h, a * 0.6); else { q = 1 - 0.1 * a * S_DAY * clamp(1 - (d - R - 2.4) / 1.6, 0, 1); fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= q * 0.6 + 0.4; } } }
/* the night sky turns round the pole: stars, two planets and the milky way, cut from three ragged layers of paper */
var STL = null;
function STARS(S, a, a2) { var i, r, s, x, y, c, q, z, rot = S.T * 0.026, cs = m_cos(rot), sn = m_sin(rot), dx, dy, u, v, o, t; if (!STL) { r = rng(41); STL = []; for (i = 0; i < 330; i++) { s = 4 + 92 * m_pow(r(), 0.75); STL.push([s, r() * TAU, r(), 0]); } STL.push([27, 0.05, 0.99, 1], [80, -0.12, 0.99, 0], [15, 2.4, 0.97, 0], [33, 3.6, 0.97, 0]); }
  if (a2 > 0.02) for (y = 0; y < 47; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { if (!SKYM[B[pI(x, y)]]) continue; dx = x - PX0; dy = y - PY0; u = dx * cs + dy * sn; v = dy * cs - dx * sn - 9 + 5 * m_sin(u * 0.045 + 1); t = m_abs(v + 1.3 * torn(u * 0.4 + 90)); if (t > 10) continue; z = t < 3 + torn(u * 0.33 + 40) * 0.8 && m_abs(v - 0.8 - 0.8 * torn(u * 0.21)) > 0.8 ? 0.62 : t < 6.2 ? 0.38 : 0.18; if (inZone(x, y)) z *= 0.62; blend(o, MWC, z * a2); }
  for (i = 0; i < STL.length; i++) { s = STL[i]; x = m_round(PX0 + s[0] * m_cos(s[1] + rot)); y = m_round(PY0 + s[0] * m_sin(s[1] + rot)); if (x < 0 || y < 0 || x > 127 || y > 46 || !SKYM[B[pI(x, y)]]) continue; if (m_abs(x - MX) < 8 && m_abs(y - MY) < 8) continue; z = inZone(x, y); if (z && s[2] < 0.4) continue; c = s[3] === 1 ? [255, 214, 130] : s[3] === 2 ? [255, 176, 140] : STC; q = a * m_min(1, 0.45 + 0.6 * s[2]) * (z ? 0.6 : 1); blend((y * W + x) * 3, c, q); if (s[2] > 0.9 && !z && x < 126 && SKYM[B[pI(x + 1, y)]]) { blend((y * W + x + 1) * 3, c, q * (s[3] ? 1 : 0.5)); if (s[3] && y < 46) { if (SKYM[B[pI(x, y + 1)]]) blend(((y + 1) * W + x) * 3, c, q); if (SKYM[B[pI(x + 1, y + 1)]]) blend(((y + 1) * W + x + 1) * 3, c, q * 0.8); } } } }
var MWC = [150, 176, 248];
function COMET(S, a) { /* a comet draws slowly over the town, its tail away from the sun below the horizon */ var X = ((S.T * 0.8 + 24) % 104) - 14, Y = 34 - X * 0.16, i, j, x, y, w; if (a < 0.02) return; for (i = 15; i >= 0; i--) { w = i * 0.17; for (j = -w; j <= w; j++) { x = m_round(X + i * 0.86 - j * 0.5); y = m_round(Y - i * 0.5 - j * 0.86); if (x < 0 || y < 0 || x > 60 || !SKYM[B[pI(x, y)]]) continue; blend((y * W + x) * 3, i < 2 ? WHT : [190, 232, 255], a * (i < 2 ? 1 : 0.75 * (1 - i / 17))); } } for (i = 0; i < 4; i++) { x = m_round(X) + (i & 1); y = m_round(Y) + (i >> 1); if (x >= 0 && x < 61 && SKYM[B[pI(x, y)]]) blend((y * W + x) * 3, WHT, a); } }
function L_FOG(c, v, T, S, M) { /* the valley is a sea of fog whose level rises and sinks; tower, roofs and cypress tops come and go */
  var x, y, i, o, a, q, u, lv = 46 + 5 * m_sin(T * 0.23 + 0.4); for (x = 0; x < W; x++) FGS[x] = 2.6 * m_sin(x * 0.07 + T * 0.26) + 1.5 * m_sin(x * 0.15 - T * 0.2) + torn(x * 0.25 + T * 0.7);
  for (y = 0, o = 0; y < 64; y++) for (x = 0, i = pI(0, y); x < W; x++, i++, o += 3) { q = B[i]; a = FGA[q]; if (a === 0 || DRY[y * W + x]) continue; if (DD[q] > 0.95) { u = clamp((y - lv + FGS[x]) / 8, 0, 1); a = a * (0.72 + 0.45 * u) + (DD[q] > 3.3 && DD[q] < 4 ? 0.3 * u : 0); } a *= v; if (a <= 0) continue; if (a > 0.94) a = 0.94; fb[o] += (c[0] - fb[o]) * a; fb[o + 1] += (c[1] - fb[o + 1]) * a; fb[o + 2] += (c[2] - fb[o + 2]) * a; } }
/* flashes come from fixed places inside the cloud at uneven times: [x, y, pause before, bolt] */
var FLA = [[24, 10, 1.4, 0], [16, 24, 2.4, 1], [36, 12, 0.8, 0], [30, 24, 2.2, 0], [22, 21, 1.1, 1], [18, 8, 1.7, 0], [34, 23, 2.5, 1]];
/* the far thundercloud: the shared storm front in flat paper tones, only where sky shows; S.dfa fades sun and moon out behind it */
var SKYMASK = new Uint8Array(128 * 64);
function FRONT(S, M, w3, T, dt) { var f = S.sfr || (S.sfr = STORMF.make({ id: 'oldobservatory', x0: 0, x1: 128, y1: 40, top: 0, base: 25, ground: 36, size: 'wide', free: [2, 54], light: 1, from: -1, levels: 6, haze: 0 })), x, y, i, j, c; STORMF.step(f, smooth01(S.Ld[11], 0, 0.45), T); S.dfa = S.dfa === undefined ? (f.on ? 0 : 1) : clamp(S.dfa + (f.on ? -dt : dt) / 1.5, 0, 1); if (!f.on) return; for (y = 0, j = 0; y < 40; y++) for (x = 0, i = pI(0, y); x < 128; x++, i++, j++) SKYMASK[j] = SKYM[B[i]];
  c = [5, 2, 1, 3, 4].map(function (n) { return PCOL('th' + n, S, w3); }); c.push(mix(c[4], '#ffffff', 0.45)); STORMF.draw(f, fb, 128, 64, w3, [SCOL('s', S, w3), SCOL('g', S, w3)], c, SKYMASK); }
function FLASH(S, M, dt, Q, w1) { var a = Q[11] + 0.35 * Q[4], q = 0, c; S.fsh = 0; if (a > 0.05) { if (S.lf > 0) { S.lf += dt; q = m_max(smooth01(S.lf, 0, 0.3) * (1 - smooth01(S.lf, 0.4, 0.8)) * 0.6, smooth01(S.lf, 0.7, 1.1) * (1 - smooth01(S.lf, 1.2, 2.4))) * a; if (S.lf > 2.4) { S.lf = 0; S.lfi = (S.lfi + 1) % 7; S.lft = FLA[S.lfi][2] + 1; } } else { S.lft -= dt; if (S.lft < 0) S.lf = 0.001; } if (S.sfr.on) q = S.sfr.flash * 0.9; S.fsh = q; if (q > 0.02) { c = C(w1 > 0.5 ? '#fff0c8' : '#f8f4ff'); L_LOW(c, q * 0.36, 26, 34, 46, 26); L_RIM(c, q * 0.75, -1); } } else { S.lf = 0; S.lfi = 0; S.lft = 2.2; } }
var TWN = [[1, 47], [5, 47], [11, 43], [16, 47], [3, 50], [7, 48], [14, 50], [21, 49], [18, 48], [23, 48], [5, 50], [28, 49], [15, 47]];
function L_TOWN(S, a, fog, M) { /* lights of the town; in a storm some go out and come back */ var i, p, u, o, b; for (i = 0; i < TWN.length; i++) { p = TWN[i]; u = smooth01(a, i / 18, i / 18 + 0.25) * (1 - 0.45 * fog); if (S.P[4] > 0.5) u *= smooth01(m_sin(S.T * 0.5 + i * 0.55), -0.75, -0.45); o = pI(p[0], p[1]); b = B[o]; if (u > 0.02 && (b === M.tw || b === M.tws || b === M.twb)) { blend((p[1] * W + p[0]) * 3, TW1, u); if (p[1] < 50 && DD[B[o + ST]] === DD[b]) blend(((p[1] + 1) * W + p[0]) * 3, TW2, u * 0.8); } } }
function L_BOW(v) { var x, y, u; for (y = 18; y < 47; y++) for (x = 0; x < 62; x++) { u = m_sqrt((x - 24) * (x - 24) + (y - 58) * (y - 58)) - 31; if (u >= 0 && u < 7.5) pd2(x, y, 1.35, RBC[m_floor(u / 1.25)], v * 0.62); } }
function L_GUST(S, c, a) { /* gusts comb the grass */ var x, y, i, u; for (y = 50; y < 64; y++) for (x = 0, i = pI(0, y); x < W; x++, i++) { u = GND[B[i]]; if (u !== 1 && u !== 2) continue; u = m_sin(x * 0.3 - S.T * 3.1 + y * 0.8) * GU(S, x); if (u > 0.25) blend((y * W + x) * 3, c, a * (u - 0.25)); } }
function L_BREEZE(S, c, a) { /* the breath of wind runs through the grass as a silver band */ var x, y, u, g; for (y = 50; y < 64; y++) for (x = m_max(0, m_floor(S.bx - 22)); x < m_min(128, S.bx + 16); x++) { u = (x - S.bx + (y - 54) * 0.6) / 5; u = m_exp(-u * u); if (u < 0.05) continue; g = GND[B[pI(x, y)]]; if (g === 1 || g === 2) blend((y * W + x) * 3, c, a * u); } }
function L_SWEEP(S, c, a) { /* a wide patch of light wanders over valley and house under a grey sky */ var x, y, o, u, cx = ((S.T * 7 + 62) % 190) - 32; for (y = 0; y < 64; y++) for (x = m_max(0, m_ceil(cx - 34)), o = (y * W + x) * 3; x < m_min(W, cx + 34); x++, o += 3) { u = (x - cx + (y - 36) * 0.35) / 24; u = 1 - u * u; if (u <= 0 || DD[B[pI(x, y)]] < 0.95 || DRY[y * W + x]) continue; blend(o, c, a * u); } }
function gsh(x, y, a) { x = m_floor(x); y = m_floor(y); if (x < 0 || y < 0 || x > 127 || y > 63) return; var g = GND[B[pI(x, y)]]; if (g === 1 || g === 2) blend((y * W + x) * 3, NSL, a); }
function SHADOWS(S, w3) { /* cypresses and house throw their shadows away from sun or moon */ var i, j, n, p, len, sd, a = S.dsc[2] * (0.24 * w3[0] + 0.34 * w3[1] + 0.26 * w3[2]) * (0.3 + 0.7 * S.dsc[4]); if (a < 0.03) return; sd = w3[2] > 0.5 ? -1 : 1; for (n = 4; n < CYP.length; n++) { p = CYP[n]; len = m_round(p[2] * (0.34 + 0.5 * w3[1])); for (i = 1; i < len; i++) for (j = 0; j < (p[3] > 2.5 ? 2 : 1); j++) gsh(p[0] + sd * i, p[1] + j + i * 0.06, a * (1 - i / (len + 3))); } for (i = 0; i < 22; i++) for (j = 58; j < 62; j++) gsh(sd > 0 ? 116 + i : 47 - i, j, a * (1 - i / 24) * (j < 60 ? 1 : 0.5)); }
var PUD = [[40, 61.4, 5], [58, 60.4, 7], [84, 59.4, 8], [103, 61.2, 7]];
function PUDDLES(S, sky, u, lit, T, ice) { var i, p, x, y, w, c, dy; for (i = 0; i < 4; i++) { p = PUD[i]; for (dy = -1; dy <= 1; dy++) { w = p[2] * m_min(1, u) * (dy ? 0.6 : 1) + 1.2 * hsh(i * 3 + dy + 5); for (x = -w; x <= w; x++) { y = p[1] + dy; c = m_abs(x) > w - 1.2 && ice > 0.3 ? ICE : sky; gpx(p[0] + x, y, c, 0.85 * m_min(1, u * 1.5)); if (lit > 0.1 && i && m_abs(x + 1.5 * m_sin(T * 1.6 + dy * 2)) < 2.8) gpx(p[0] + x, y, GOLD, 0.7 * lit * m_min(1, u)); } } } }
function STREAM(S, M, a, sky, T) { /* the path becomes a brook and runs down to the town */ var x, y, b, i, v; for (y = 50; y < 61; y++) for (x = 0, i = pI(0, y); x < 50; x++, i++) { b = B[i]; if (b !== M.rd1 && b !== M.rd2 && b !== M.pth && b !== M.pts) continue; blend((y * W + x) * 3, sky, a * 0.85); v = ((x + T * 17 + y * 5) % 9 + 9) % 9; if (v < 3.4) blend((y * W + x) * 3, WHT, a * 0.75); } }
/* snow on the dome lies thick; when the dome jogs, a slab breaks off, slides down the copper and falls on the wing */
function DSNOW(S, dt, c, c2) { var sn = m_max(S.G[3], 0.7 * S.G[10]), sl = S.G[10] > S.G[3], i, q, x, y, d, f, r, t, sh, j, sd; if (sn < 0.02) { for (i = 0; i < 2; i++) { S.sl[i].s = -1; S.sl[i].c = 1; } return; }
  for (i = 0; i < 2; i++) { q = S.sl[i]; if (sn > 0.6) q.t -= dt; if (q.t < 0 && q.s < 0) { q.s = 0; q.t = 22; } if (q.s >= 0) { q.s += dt / 1.7; sd = i ? 1 : -1; if (q.s > 0.35 && q.s < 1 && rU() < dt * 44) for (j = 0; j < 2; j++) S.sp2.push({ x: CX + sd * (25 + rR(-1, 2)), y: 25, vx: sd * rR(0, 6), vy: rR(0, 7), t: E7, c: sl ? '#d8dcec' : '#ffffff', g: rR(33, 37) }); if (q.s >= 1) { q.s = -1; q.c = 0; } } else q.c = m_min(1, q.c + dt / 9); }
  for (y = 0; y < 26; y++) for (x = 55; x < 110; x++) { d = (x - CX) * (x - CX) + (y - DY) * (y - DY); if (d < 520 || d > 820) continue; r = m_sqrt(d); f = m_abs(x - CX) / m_max(0.5, DY - y); q = S.sl[x < CX ? 0 : 1]; sh = q.s >= 0 ? q.s * q.s * 5 : 0; if (q.s >= 0 && f < 0.14 + sh && f > 0.14 || f > 5) continue; t = sn * (f < 0.14 ? 1 : q.s >= 0 ? 1 : q.c) * (sl ? 1.4 : 2.6) * (f < 1.2 ? 1 : 1.2 / f + 0.15) + 0.5 * hsh(m_floor(f * 5) + 3) * sn; if (r < 25.4 - (t > 0.8 ? 1.6 : 0.4) || r > 25 + t - 0.4) continue; if (y < 1 && t < 1) continue; blend((y * W + x) * 3, r < 24.6 ? c2 : c, m_min(1, t)); } }
function TSMOKE(S, c, a) { /* thin smoke from two chimneys of the town */ var n, j, y, x, w, wn = 0.12 + S.gst * 0.5; for (n = 0; n < 2; n++) for (j = 0; j < 11; j++) { y = (n ? 43 : 42) - j * (1 - 0.35 * m_min(1, S.gst)); x = (n ? 24.4 : 6) + wn * m_pow(j, 1.2) + (0.2 + 0.07 * j) * m_sin(S.T * 1.1 - j * 0.42 + n * 2); w = 0.4 + j * 0.13; for (var i = m_round(x - w); i <= x + w; i++) pd2(i, y, 1.45, c, a * (1 - j / 12) * (0.75 + 0.25 * hsh(m_floor(j - S.T * 5) + i))); } }
function lampOn(M, m, x, y, w, h, a) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) if (B[pI(x + i, y + j)] === m) blend(((y + j) * W + x + i) * 3, i === (w >> 1) || w > 3 ? WLL : TW1, a); }
function LIGHTS(k, S, M, dk) {
  var dt = k.dt, pg = S.wi, h = S.H, i, t, a; S.lg = ap(S.lg, LGR[pg][h], dt / 5); S.ld = ap(S.ld, LDO[pg][h], dt / 6); S.lo = ap(S.lo, LOUT[pg][h], dt / 3); L_IN(S.lg * (0.5 + 0.42 * dk), S.ld * (0.5 + 0.42 * dk));
  lampOn(M, M.lmg, 60, 41, 3, 2, S.lg); lampOn(M, M.lmg, 101, 41, 3, 2, S.lg); lampOn(M, M.lmg, 74, 29, 3, 2, S.ld); if (S.lg > 0.03) { a = (0.08 + 0.14 * dk) * S.lg; warm(61, 42, 13, a, '#ffa040'); warm(102, 42, 12, a * 0.8, '#ffa040'); } if (S.ld > 0.03) warm(75, 30, 12, (0.1 + 0.14 * dk) * S.ld, '#ffa040');
  a = S.lo; if (a > 0.02) { lampOn(M, M.olg, 44, 47, 3, 3, a); warm(45, 48, 15, (0.1 + 0.2 * dk) * a * (1 + 0.04 * m_sin(S.T * 3)), '#ff9c48'); if (dk > 0.05) for (t = -15; t < 6; t++) for (i = 0; i < 4; i++) gpx(45 + t, 58 + i, GOLD, a * dk * 0.45 * (1 - m_abs(t) / 16) * (1 - i * 0.22)); }
  /* light falls out of the open hall over the grass */ a = S.lg * dk * 0.3; if (a > 0.02) for (t = 50; t < 114; t++) for (i = 0; i < 3; i++) gpx(t, 58 + i, GOLD, a * (1 - i * 0.3) * (0.6 + 0.4 * hsh(m_floor(t / 5)))); }
function POST(k, S, M) {
  var Q = S.W, P = S.P, G = S.G, w3 = k.w3, T = S.T, dt = k.dt, a, u, c, q, dk = 1 - w3[0], wn = w3[2], w1 = w3[1], off = W3.strip, dc, hc, sky, hi = C(dk > 0.5 ? '#c4dcf4' : '#ffffff'), sd = wn > 0.5 ? 1 : -1; EDGE = EDGE_; if (!SKYM) TABLES(M);
  dc = MIX3(function (i, h) { return h === 1 ? mix(SC[WXN[i]][1].g, '#ffffff', 0.35) : h === 2 ? mix(SC[WXN[i]][2].g, '#fffbe8', i === 7 ? 0.3 : 0.8) : C('#fffdee'); }, S, w3); hc = SCOL('g', S, w3); sky = SCOL('s', S, w3);
  u = smooth01(wn, 0.5, 1); a = (Q[0] + Q[6] * 0.8 + Q[5] * 0.85 + Q[11] * 0.4) * u; if (a > 0.03) { STARS(S, a, (Q[0] + 0.45 * Q[5] + 0.35 * Q[6]) * u); COMET(S, smooth01(P[0], 0.4, 1) * u); }
  if (w1 > 0.02) L_LOW(hc, w1 * (0.45 + 0.35 * S.dsc[4]), DX0 + 6, 42, 60, 22);
  if (wn > 0.02) L_LOW(hc, wn * (0.42 * (1 - S.dsc[4]) + 0.2), 34, 43, 62, 15);
  S_DAY = w3[0]; FRONT(S, M, w3, T, dt); if (S.dsc[1] < 50) L_DISC(S.dsc[0], S.dsc[1], 4.8 + 1.2 * w1, dc, hc, S.dsc[2] * S.dfa); if (S.dsc[3] < 50) { L_DISC(MX, S.dsc[3], 4.4, dc, hc, S.dsc[2] * S.dfa); if (S.dsc[2] * S.dfa > 0.5 && S.dsc[3] < MY + 6) { gx3(MX - 2, S.dsc[3] - 1, 0.12); gx3(MX + 1, S.dsc[3] + 1, 0.1); } }
  c = MIX3(function (i, h) { return h === 0 ? [250, 253, 255] : mix('#ffffff', SC[WXN[i]][h].s, h === 1 ? 0.36 : 0.44); }, S, w3); q = [c[0] * 0.86, c[1] * 0.91, c[2] * 0.98]; u = smooth01(S.sno, 0.1, 0.95); if (u > 0.01) { L_SNOWG(c, q, u); L_CAP(c, u); } if (!off) DSNOW(S, dt, c, q);
  if (P[5] + P[4] > 0.05) L_GUST(S, hc, 0.36 * P[5] + 0.3 * P[4]); S.shd = 1;
  if (Q[6] > 0.02) { L_SHADE(S, Q[6] * (0.32 * w3[0] + 0.14 * w1 + 0.22 * wn)); S.shd = 1 - Q[6] * 0.75 * (1 - smooth01(m_sin((60 - T * 9) * TAU / 104), -0.25, 0.3)); } if (P[1] > 0.02) L_SWEEP(S, hc, P[1] * (0.34 * w3[0] + 0.26 * w1 + 0.2 * wn));
  if (S.bz > 0.03) L_BREEZE(S, hc, S.bz * (0.5 * w3[0] + 0.4 * w1 + 0.34 * wn));
  a = Q[0] + Q[5] + Q[6] * 0.9 + Q[3] * 0.6 + Q[9] * 0.4 + Q[1] * 0.2; u = a * (w1 * 0.7 + wn * 0.4 + w3[0] * 0.12) + Q[11] * (0.26 + 0.26 * w1); if (u > 0.02) L_RIM(dc, m_min(0.8, u), sd);
  if (!off) FLASH(S, M, dt, Q, w1);
  RAINBOW(S, w3, dt); S.tl = ap(S.tl, S.H || S.wi === 4 ? 1 : 0, dt / 9); SHADOWS(S, w3);
  c = [m_min(255, sky[0] * 0.8 + 50), m_min(255, sky[1] * 0.8 + 50), m_min(255, sky[2] * 0.8 + 50)]; TSMOKE(S, c, 0.8);
  u = G[2] + G[8] + 0.7 * G[10] + 0.4 * G[9] + 0.5 * G[4]; if (u > 0.05) PUDDLES(S, [sky[0] * 0.92, sky[1] * 0.94, sky[2]], u, S.lg * dk, T, G[10]); if (G[8] > 0.03) STREAM(S, M, G[8], [sky[0] * 0.8, sky[1] * 0.88, sky[2] * 0.92], T);
  if (Q[7] > 0.02) { L_FOG(PCOL('sk1', S, w3), Q[7], T, S, M); L_PATCH(wn > 0.5 ? MX : S.dsc[0], wn > 0.5 ? S.dsc[3] : S.dsc[1], dc, Q[7] * (w3[0] * 0.75 + w1 * 0.55 + wn * 0.3)); L_BEAM(S, [255, 226 - 20 * dk, 160 - 20 * dk], Q[7] * S.op * S.ld * (0.5 + 0.12 * dk)); }
  if (S.tl > 0.02) L_TOWN(S, S.tl, Q[7], M); LIGHTS(k, S, M, dk);
  /* the beam: sun by day and dusk from the left, moon from the right */
  a = S.dsc[4] * S.shd * smooth01(wn > 0.5 ? S.az : -S.az, 0.3, 0.7); L_RAY(S, M, wn > 0.5 ? hc : w1 > 0.4 ? [255, 206, 120] : [255, 250, 206], a * (0.62 * w3[0] + 0.5 * w1 + 0.36 * wn), w1 > 0.4 && wn < 0.5 ? 0.34 : 0.5, sd);
  FALL(k, S, M, dk, hi);
}
function gx3(x, y, a) { x = m_round(x); y = m_round(y); for (var j = 0; j < 2; j++) for (var i = 0; i < 2; i++) if (SKYM[B[pI(x + i, y + j)]]) { var o = ((y + j) * W + x + i) * 3; fb[o] *= 1 - a; fb[o + 1] *= 1 - a; fb[o + 2] *= 1 - a * 0.6; } }
function wetp(x, y) { x = m_floor(x); y = m_floor(y); return x < 0 || y < 0 || x > 127 || y > 63 || !DRY[y * W + x]; }
function floorAt(x, d) { x = clamp(m_floor(x), 0, 127); return TOPY[x] + (x < 46 || x > 118 ? d * 1.6 : 0); }
function F_RAIN(k, S, sl, am, len, hi, shc) { var P = S.P, dt = k.dt, i, j, r, x, y, D, g;
  for (i = 0; i < 110; i++) { r = S.rn[i]; if (!r.on && r.y > 0 && am < 0.01) continue; r.y += dt * (62 + 34 * P[8] + 24 * P[4]) * r.s; r.x += dt * sl * 70; g = r.d ? floorAt(r.x, r.d) : 56; if (r.y > g) { if (r.on && r.d && r.y > 4 && rU() < 0.8) S.rg.push([r.x + E7, m_min(62, g), 0]); r.y = -6 - rU() * 10; r.x = rR(-30 * sl - 6, 130); r.on = rU() < am; } if (!r.on) continue; D = r.d ? 99 : 1.7; for (j = 0; j < len; j++) { x = r.x - sl * j; y = r.y - j; if (!wetp(x, y) || y < 18 && x < 62 && i % 2) continue; pd2(x + 1, y, D, shc, 0.16); pd2(x, y, D, hi, (r.d ? 0.72 : 0.4) * (j > len - 3 ? 0.55 : 1)); } } }
function F_RUN(S, a, hi) { /* rain runs in beads down the copper and drips from the gutters */ var i, u, f, sd, T = S.T, n = 14, y; for (i = 0; i < n; i++) { sd = i & 1 ? 1 : -1; u = (T * (0.32 + 0.1 * hsh(i)) + hsh(i * 3.3)) % 1; f = 0.12 + u * 1.4; for (y = 0; y < 3; y++) pd2(CX + 0.5 + sd * 24.4 * m_sin(f - y * 0.045), DY - 24.4 * m_cos(f - y * 0.045), 99, hi, a * (0.95 - y * 0.25)); }
  for (i = 0; i < 6; i++) { sd = i & 1; u = (T * 0.6 + hsh(i * 2.1)) % 1; y = i < 4 ? 30 + u * 8 : 0; if (y) { f = sd ? 105 + (y - 30.4) * 1.75 : 59 - (y - 30.4) * 1.75; pd2(f, y, 99, hi, a * 0.8); pd2(f - (sd ? 1.5 : -1.5), y - 1, 99, hi, a * 0.4); } }
  /* the pipe fills the butt */ for (y = 51; y < 53; y++) if (((y - T * 20) % 4 + 4) % 4 < 2.6) pd2(118, y, 99, hi, a); u = (T * 0.9) % 1; pd2(45, 39 + u * u * 19, 99, hi, a * 0.9); }
/* where the downpour leaves the gutters in thin broken streams: x, y, way out, foot */
var SPT = [[56, 27, -1, 33], [108, 27, 1, 33], [45, 39, -1, 58], [115, 53, -1, 58], [121, 53, 1, 58]];
function F_GUT(S, dt, a, hi) { var s, n, y, x, u, T = S.T; for (n = 0; n < 5; n++) { s = SPT[n]; for (y = s[1] + 1; y < s[3]; y++) { u = ((y - T * 52 + n * 7) % 11 + 11) % 11; if (u > 7 * a + 1) continue; x = s[0] + s[2] * m_round(m_sqrt((y - s[1]) / 6)); pd2(x, y, 99, hi, 0.9); if (u < 4) pd2(x + 1, y, 99, hi, 0.5); } if (rU() < dt * 9 * a) S.sp2.push({ x: s[0] + s[2] * m_sqrt((s[3] - s[1]) / 6), y: s[3] - 1, vx: rR(-12, 12), vy: rR(-22, -8), t: E7, g: s[3] + 1 }); } }
function F_SNOW(k, S, am) { var P = S.P, dt = k.dt, i, r, x, q, T = S.T; for (i = 0; i < 60; i++) { r = S.fk2[i]; if (!r.on && r.y > 0 && am < 0.01) continue; r.y += dt * (4 + r.d * 5) * (1 + P[10] * 1.6); r.x += dt * (k.wf * 9 + P[10] * 4); if (r.y > floorAt(r.x, r.d * 2)) { r.y = -3 - rU() * 6; r.x = rR(-10, 128); r.on = rU() < am; } if (!r.on) continue; x = r.x + m_sin(T * 0.8 + r.ph) * 2.2; if (!wetp(x, r.y) || !wetp(x + 1, r.y + 1)) continue; q = r.d > 0.5; pd2(x, r.y, q ? 99 : 2.99, '#ffffff', 0.95); if (q) { pd2(x + 1, r.y, 99, '#ffffff', 0.95); pd2(x, r.y + 1, 99, '#f0f4ff', 0.9); pd2(x + 1, r.y + 1, 99, '#d8e2f8', 0.9); } } }
function F_SPL(S, dt, hi) { var i, q; for (i = S.sp2.length - 1; i >= 0; i--) { q = S.sp2[i]; q.t += dt; q.vy += 70 * dt; q.x += q.vx * dt; q.y += q.vy * dt; if (q.t > 1.3 || q.y > (q.g || 60)) { S.sp2.splice(i, 1); continue; } if (!wetp(q.x, q.y)) continue; pd2(q.x, q.y, 99, q.c || hi, 1 - q.t * 0.6); if (q.c) { pd2(q.x + 1, q.y, 99, q.c, 0.9 - q.t * 0.6); pd2(q.x, q.y + 1, 99, q.c, 0.9 - q.t * 0.6); } } }
function F_LEAF(S, dt) { /* leaves blow up from the valley and over the house */ var a = m_max(S.P[5], S.P[4]), i, q, y; if (a > 0.1 && rU() < dt * 4 * a && S.lf2.length < 15) S.lf2.push({ x: -3, y: rR(24, 52), t: rR(0, 5), s: rR(0.8, 1.25), c: ['#ffd450', '#ff8c5c', '#fff0a0'][m_floor(rU() * 2.99)] }); for (i = S.lf2.length - 1; i >= 0; i--) { q = S.lf2[i]; q.t += dt; q.x += dt * 32 * q.s; y = q.y - 5 * m_sin(q.t * 1.4 * q.s) - m_max(0, q.x - 20) * 0.12; if (q.x > 130) { S.lf2.splice(i, 1); continue; } if (!wetp(q.x, y)) continue; pd2(q.x, y, 3.9, q.c, 1); pd2(q.x + 1, y, 3.9, q.c, 1); if (m_sin(q.t * 7) > 0) pd2(q.x, y + 1, 3.9, q.c, 1); } }
var ICX = [[56, 27], [58, 27], [106, 27], [108, 27], [45, 39], [47, 39], [115, 39], [117, 39], [117, 58], [119, 58], [45, 51], [57, 33]];
function F_ICE(S, a, hi) { var i, j, q, u, p; for (i = 0; i < 10; i++) { p = ICX[i]; if (i > 7) continue; q = m_round(a * (2 + 2.8 * hsh(i * 3.3))); for (j = 0; j < q; j++) pd2(p[0], p[1] + j, 99, j < q - 1 ? '#f4faff' : '#c8e0ff', 0.92); if (S.P[10] < 0.3) continue; u = (S.T * 0.7 + i * 0.37) % 1; if (u < 0.5) pd2(p[0], p[1] + q + u * u * 40, 99, hi, 0.8); } }
function FALL(k, S, M, dk, hi) {
  var P = S.P, G = S.G, dt = k.dt, am, sl = P[4] * 0.8 + P[10] * 0.25 + 0.06, shc = C(dk > 0.5 ? '#0c1c34' : '#3c5c84'), len = m_round(3 + 4 * P[8] + P[4]), u; if (W3.strip) return;
  F_SPL(S, dt, hi); am = P[2] * 0.5 + P[8] + P[4] * 0.85 + P[10] * 0.24; S.rnf = am >= 0.01 ? 3 : m_max(0, S.rnf - dt); if (S.rnf > 0) F_RAIN(k, S, sl, am, len, hi, shc); F_RING(S, dt, hi); u = P[2] + P[8] + 0.8 * P[4] + 0.4 * P[10]; if (u > 0.05) F_RUN(S, m_min(1, u), hi);
  am = P[3] + P[10] * 0.3; S.snf = am >= 0.01 ? 18 : m_max(0, S.snf - dt); if (S.snf > 0) F_SNOW(k, S, am);
  S.hlf = P[9] > 0.001 ? 4 : m_max(0, S.hlf - dt); if (S.hlf > 0) HAIL(S, dt, dk, hi); if (G[9] > 0.01) H_LIE(S);
  if (P[8] > 0.05) F_GUT(S, dt, P[8], hi); F_LEAF(S, dt); u = m_max(G[10], G[3]); if (u > 0.1) F_ICE(S, u, hi);
}
function H_LIE(S) { /* hail gathers on the hilltop, on the path and in the gutters */ var i, r, x, y, u = S.G[9], c1 = C('#ffffff'), c2 = C('#b0c0ea'); for (i = 0; i < 120; i++) { r = S.hp[i]; if (r[2] > u) continue; x = r[0]; if (x > 48 && x < 116) { if (i % 3) y = 58 + i % 4; else if (x < 57 || x > 107) y = TOPY[x] - 1; else continue; } else y = m_round(gy(x)) + i % 5 - (i % 5 > 3 ? 7 : 0); if (x > 44 && x < 48 && y < 58) continue; pd2(x, y, 4.3, c1, 1); pd2(x + 1, y, 4.3, c2, 1); } }
function HAIL(S, dt, dk, hi) { /* the balls ring on the copper dome and leap off to both sides */
  var i, r, x, y, c1 = '#ffffff', c2 = dk > 0.5 ? '#a8bce8' : '#b4c4ec', am = S.P[9], g, u; for (i = 0; i < 24; i++) { r = S.hs[i]; if (!r.on) { r.w -= dt; if (r.w <= 0) { r.w = rR(0.1, 0.9); if (rU() < am) { r.on = true; r.b = 0; r.x = i % 2 ? rR(2, 126) : rR(62, 102); r.y = -4; r.v = 78; r.vx = rR(-2, 5); } } continue; }
    r.y += r.v * dt; r.x += r.vx * dt; if (r.b) r.v += 150 * dt; if (r.x < 0 || r.x > 127) { r.on = false; continue; } g = floorAt(r.x, i % 3) - 1;
    if (r.y >= g && r.v > 0) { if (r.b > 2 || r.y > g + 7 && r.b) { r.on = false; continue; } r.b++; u = r.x > 57 && r.x < 107; r.v = r.b === 1 ? -46 : -28; r.vx = u ? (r.x < CX ? -1 : 1) * rR(10, 26) : rR(-14, 14); r.y = g; }
    x = r.x; y = r.y; if (!wetp(x, y) || !wetp(x + 1, y + 1)) continue; if (r.v > 60) pd2(x, y - 2, 99, hi, 0.4); pd2(x, y, 99, c1, 1); pd2(x + 1, y, 99, c1, 1); pd2(x, y + 1, 99, c1, 1); pd2(x + 1, y + 1, 99, c2, 1); } }
function L_SNOWG(c, c2, u) { var x, y, i, g; for (y = 34, i = pI(0, 34); y < 64; y++, i += ST - W) for (x = 0; x < W; x++, i++) { g = GND[B[i]]; if (!g) continue; blend((y * W + x) * 3, g === 2 && (x + y * 2) % 19 < 5 || g === 1 && y > 56 ? c2 : c, (g === 4 ? 0.5 : 0.93) * u); } }
function L_LOW(c, a, x0, y0, rx, ry) { var x, y, u, o; for (y = 8; y < 46; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { if (DD[B[pI(x, y)]] > 0.3) continue; u = 1 - m_sqrt((x - x0) * (x - x0) / (rx * rx) + (y - y0) * (y - y0) / (ry * ry)); if (u > 0) blend(o, c, a * m_min(1, u * 1.4)); } }
function L_PATCH(cx, cy, c, a) { var x, y, u; for (y = 0; y < 46; y++) for (x = m_max(0, m_ceil(cx - 26)); x < m_min(W, cx + 26); x++) { u = 1 - ((x - cx) * (x - cx) + (y - cy) * (y - cy) * 1.6) / 640; if (u > 0 && SKYM[B[pI(x, y)]]) blend((y * W + x) * 3, c, a * u * u); } }
function RAINBOW(S, w3, dt) { var P = S.P, q, wi = S.wi, ok = wi === 0 || wi === 6; if (WET[WXN[wi]]) { if (P[wi] > 0.5) S.wet = true; } else if (S.wet && P[2] + P[8] + P[9] + P[10] < 0.15) { S.wet = false; if (w3[0] > 0.8 && ok && S.rbt < 0) S.rbt = 0; } if (S.rbt >= 0) { S.rbt += dt; q = !ok || w3[0] < 0.7; if (q) S.rbv = m_max(0, S.rbv - dt * 0.2); else S.rbv = m_min(S.rbv + dt * 0.18, smooth01(S.rbt, 0, 6) * (1 - smooth01(S.rbt, 80, 90))); if (S.rbt > 91 || q && S.rbv <= 0) { S.rbt = -1; S.rbv = 0; } else L_BOW(S.rbv); } }
function gpx(x, y, c, a) { x = m_floor(x); y = m_floor(y); if (x < 0 || y < 0 || x > 127 || y > 63) return; if (GND[B[pI(x, y)]] === 1) blend((y * W + x) * 3, c, a); }
function F_RING(S, dt, hi) { var i, a, u, q;
for (i = S.rg.length - 1; i >= 0; i--) { q = S.rg[i]; q[2] += dt; if (q[2] > 0.45) { S.rg.splice(i, 1); continue; } a = 1 - q[2] / 0.45; u = 1 + m_round(q[2] * 5); pd2(q[0] - u, q[1] - 1 - (q[2] < 0.25 ? 1 : 0), 99, hi, a * 0.7); pd2(q[0] + u, q[1] - 1 - (q[2] < 0.25 ? 1 : 0), 99, hi, a * 0.7); }
}
