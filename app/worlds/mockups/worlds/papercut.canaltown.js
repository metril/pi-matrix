/* Canal Town: a northern town seen along its canal. Nobody is about: water, bridge, mill, bells and boats are the actors.
   Fixed: vanishing point (44, 38). Left row of gabled houses x 0-37 with a paved quay, lamp, bicycle and tulip tubs; right row x 76-127 with a narrow quay;
   a white drawbridge x 36-74 whose leaf (hinge x 66) and balance beam rise together; behind the right row the windmill (hub 80, 14) and the church tower x 96-103 with clock and bell;
   in the water a houseboat (right), a rowing boat (left), two mooring posts, and a sailing barge that comes out of the depth, passes the raised bridge and leaves past the right edge,
   or lies at the posts when the weather is bad. Day light and moon stand over the canal, the dusk sun sinks behind the bridge. */
var E7 = 1e-7, VX = 44, VY = 38, SX0 = 62, SY0 = 10, DX0 = 57, DY0 = 30, MX = 80, MY = 14, HX = 66, BY = 38, PY = 21, LEAF = 18;
var SC = {
  clear: [{ s: '#8cd8f4', g: '#ffffff', b: '#a4d0e8', k: '#2c4c84', w: '#3ca4b8' }, { s: '#fca45c', g: '#fff4b0', b: '#c87c80', k: '#2c1c50', w: '#a45c78' }, { s: '#1c4c94', g: '#a8ccff', b: '#2c5498', k: '#0a1234', w: '#1c4080' }],
  partly: [{ s: '#64b8f0', g: '#fffce8', b: '#90bce0', k: '#28487c', w: '#3498b0', c1: '#f8fcff', c2: '#bcd4ec', c3: '#dceaf8' }, { s: '#74bcc0', g: '#fff2a8', b: '#7c8cac', k: '#1c2450', w: '#4c7c90', c1: '#f0a08c', c2: '#ffe0a0', c3: '#b87c94' }, { s: '#2c70a8', g: '#c0e4ff', b: '#3c70a4', k: '#0a1a38', w: '#28588c', c1: '#5c94bc', c2: '#3c709c', c3: '#8cbcdc' }],
  windy: [{ s: '#74dcd8', g: '#fffce0', b: '#94d0d0', k: '#245474', w: '#1c98a4', c1: '#f8ffff', c2: '#a8dcd8', c3: '#d4f4f0' }, { s: '#dc5870', g: '#ffdc84', b: '#a44c70', k: '#280c38', w: '#8c3c68', c1: '#a03c60', c2: '#ffb078', c3: '#742c58' }, { s: '#147480', g: '#8ce4d4', b: '#208088', k: '#04202c', w: '#14646c', c1: '#308c90', c2: '#1c6470', c3: '#64b8b4' }],
  cloudy: [{ s: '#e8ecf0', g: '#ffffff', b: '#b4c0d0', k: '#48587c', w: '#7898a8', o: ['#b0bccc', '#ccd4e0'] }, { s: '#fcd888', g: '#fff8c8', b: '#a08c9c', k: '#28243c', w: '#8c8088', o: ['#706c88', '#9c8c98'] }, { s: '#846ca0', g: '#e0b8d0', b: '#5c5084', k: '#141028', w: '#584c78', o: ['#3c3458', '#544870'] }],
  fog: [{ s: '#eceff0', g: '#ffffff', b: '#d4dce2', k: '#5c7090', w: '#b4c4cc' }, { s: '#f4b890', g: '#ffe8bc', b: '#e0a48c', k: '#4c3454', w: '#c89084' }, { s: '#546880', g: '#ffc888', b: '#607488', k: '#182034', w: '#4c6074' }],
  rain: [{ s: '#c8dce4', g: '#ecf8f8', b: '#94b4c0', k: '#30547c', w: '#508c9c', o: ['#88a4b4', '#a4bcc8'] }, { s: '#ffc49c', g: '#ffe0b8', b: '#6c7ca8', k: '#141c40', w: '#4c6494', o: ['#445484', '#6474a0'] }, { s: '#4470b4', g: '#a0c4f0', b: '#2c4c88', k: '#080e28', w: '#2c5088', o: ['#1c2c58', '#284070'] }],
  downpour: [{ s: '#b4d4c4', g: '#dcf4e4', b: '#7ca89c', k: '#24545c', w: '#508c80', o: ['#648c84', '#84a89c'] }, { s: '#c8cc7c', g: '#f0f0a4', b: '#4c7c68', k: '#081c20', w: '#3c6c5c', o: ['#24483c', '#447058'] }, { s: '#38988c', g: '#a0ecd0', b: '#246058', k: '#041414', w: '#28685c', o: ['#14342f', '#205048'] }],
  hail: [{ s: '#e0ecff', g: '#ffffff', b: '#9cb0e0', k: '#34448c', w: '#5c88bc', o: ['#7c8cc0', '#a4b4dc'] }, { s: '#ffa868', g: '#ffe8a4', b: '#7c6494', k: '#141440', w: '#645c98', o: ['#3c4080', '#605c94'] }, { s: '#7088cc', g: '#d0dcff', b: '#4c5c9c', k: '#0c1034', w: '#40549c', o: ['#28305c', '#3c4884'] }],
  sleet: [{ s: '#d4d0cc', g: '#f4f0e8', b: '#a8a8b4', k: '#484c68', w: '#7c8490', o: ['#94949c', '#b0acb0'] }, { s: '#d8b494', g: '#f8dcb4', b: '#847880', k: '#1c1a2c', w: '#706874', o: ['#58525c', '#7c7074'] }, { s: '#80788c', g: '#e0c8b4', b: '#544f64', k: '#100e1a', w: '#4c4a5c', o: ['#343040', '#4a4658'] }],
  snow: [{ s: '#bcd8fc', g: '#ffffff', b: '#bcd0f0', k: '#40609c', w: '#c0e0f4' }, { s: '#f8acac', g: '#fff0c4', b: '#b090c0', k: '#282050', w: '#c8a4c8' }, { s: '#3c60b8', g: '#b8d0fc', b: '#4c6cbc', k: '#0c1440', w: '#6c90d8' }],
  lightning: [{ s: '#d8bcfc', g: '#fff8ff', b: '#a894e0', k: '#3c3080', w: '#a890e4', c1: '#8068c4', c2: '#6450a8', c3: '#a48ce0', c4: '#ccb8f8', c5: '#4c3a90' }, { s: '#fc9858', g: '#ffe4a4', b: '#984c68', k: '#140820', w: '#94485c', c1: '#7c4c78', c2: '#5c3864', c3: '#b06480', c4: '#f49c84', c5: '#482c58' }, { s: '#9060d0', g: '#f0ccff', b: '#583c90', k: '#0e0622', w: '#5c3c98', c1: '#4c3088', c2: '#38206c', c3: '#6c48ac', c4: '#9c74dc', c5: '#28144c' }],
  storm: [{ s: '#fce89c', g: '#fffcd8', b: '#8c9cac', k: '#2c3c60', w: '#3c7494', o: ['#54647c', '#7c8c9c'] }, { s: '#fcd048', g: '#fff4a8', b: '#686c78', k: '#0a1018', w: '#34587c', o: ['#28304c', '#4c5470'] }, { s: '#58b8b8', g: '#c4f4e4', b: '#2c5c68', k: '#040e14', w: '#24606c', o: ['#102830', '#1c4048'] }] };
/* tables run clear, cloudy, rain, snow, storm, windy, partly, fog, downpour, hail, sleet, lightning */
var GS = [[0.5, 0.95, 0.5], [0.3, 0.9, 0.6], [0.4, 0.9, 0.7], [0.4, 0.9, 0.5], [0.6, 0.95, 0.8], [0.4, 0.95, 0.6], [0.4, 0.95, 0.6], [0.4, 0.85, 0.4], [0.4, 0.85, 0.75], [0.6, 0.95, 0.7], [0.4, 0.85, 0.7], [0.5, 0.95, 0.75]];
var MILL = [0.62, 0.42, 0.55, 0, 0, 1.75, 0.8, 0.3, 0.9, 0.36, 0.2, 0], CLOTH = [1, 1, 0.8, 0, 0, 0.7, 1, 1, 0.3, 0.5, 0.25, 0.25], LEVEL = [0, 0, 0.3, 0, 0.8, 0, 0, 0, 1.5, 0.1, 0.1, 0],
  CHOP = [0, 0, 0.04, 0, 1, 0.62, 0.1, 0, 0.26, 0.05, 0, 0], RIP = [0.7, 0.45, 1.1, 0, 2.6, 2.2, 1.1, 0.35, 1.9, 1.3, 0.7, 0.14], REFL = [0.8, 0.72, 0.56, 0.1, 0.28, 0.42, 0.72, 0.6, 0.42, 0.58, 0.45, 0.94],
  RUN = [1, 0.8, 0.85, 0, 0, 1.35, 1, 0.75, 0, 0, 0, 0], HOIST = [1, 1, 0, 0, 0, 0.72, 1, 0, 0, 0, 0, 0],
  WET = { rain: 1, downpour: 1, hail: 1, sleet: 1 }, RB = ['#a48cf0', '#64b0f0', '#6cd0a0', '#fce470', '#ffa858', '#f8687c'];

/* ---- papers: depth, colour, flags (n: thin things without rim and shadow, r: no rim) ---- */
var PAP = {
  nul: [0, '', 'r'], sk0: [0, '', 'n'], sk1: [0.02, '', 'n'], sk2: [0.04, '', 'n'], sk3: [0.06, '', 'n'], cl3: [0.46, '', 'n'], cl1: [0.55, '', 'n'], cl2: [0.62, '', 'n'], th1: [0.6, '', 'n'], th2: [0.6, '', 'n'], th3: [0.6, '', 'n'], th4: [0.6, '', 'n'], th5: [0.6, '', 'n'], ov2: [0.7, '', 'r'], ov1: [0.8, '', 'r'],
  f1: [1, '', ''], f2: [1.2, '', ''], f3: [1.3, '#e8b8b0', 'r'], f4: [1.3, '#b8c8d8', 'r'], f5: [1.3, '#f0d8a8', 'r'], fr: [1.32, '#a86c80', 'n'], fw: [1.34, '#74789c', 'n'],
  ml: [1.5, '#e8e0d4', ''], mld: [1.5, '#b4b0c0', 'r'], mlc: [1.54, '#5c4c80', ''], mlg: [1.56, '#a85c68', 'n'], mlw: [1.55, '#5c608c', 'n'], slc: [1.6, '#fff4e0', 'n'], slk: [1.6, '#584878', 'n'],
  ch: [1.7, '#ecb49c', ''], chd: [1.7, '#c48484', 'r'], cht: [1.72, '#fff0dc', 'n'], chr: [1.74, '#4ca8a0', ''], chl: [1.74, '#84d0bc', 'r'], cho: [1.75, '#584878', 'n'], clk: [1.76, '#fffae8', 'n'], clh: [1.78, '#483c70', 'n'], gold: [1.8, '#ffc84c', 'n'],
  tr: [2.6, '#fff8f0', 'n'], trs: [2.6, '#d8d0dc', 'n'], win: [2.55, '#56648c', 'n'], wih: [2.56, '#94b4d0', 'n'], dr1: [2.55, '#c43c50', 'n'], dr2: [2.55, '#2c7c88', 'n'], dr3: [2.55, '#e8b040', 'n'], shu: [2.58, '#3c8474', 'n'], pip: [2.57, '#7c7494', 'n'], crn: [2.61, '#584878', 'n'], chi: [1.95, '#c47468', ''], cht2: [1.96, '#8c4c60', 'n'],
  pav: [2.62, '#d8c8c8', 'r'], pal: [2.62, '#c4b0b8', 'n'], qe: [2.64, '#f4ece4', 'n'], qw: [2.63, '#b07c80', 'r'], qws: [2.63, '#8c5c70', 'n'],
  wat: [2.7, '', 'n'],
  brk: [3, '#a88890', ''], brs: [3.15, '#7c8cb8', 'n'], brd: [3.2, '#fffaf4', ''], brw: [3.22, '#c4ccdc', 'n'], bem: [3.4, '#fffcf8', ''], bes: [3.42, '#d85058', 'n'], chn: [3.1, '#70688c', 'n'],
  lmp: [3.5, '#3c3464', 'n'], lmg: [3.5, '#dcd4e8', 'n'], bik: [3.6, '#383460', 'n'], bif: [3.62, '#e84858', 'n'], tub: [3.6, '#3c8c90', 'n'], lef: [3.6, '#4ca468', 'n'], tu1: [3.62, '#f8485c', 'n'], tu2: [3.62, '#ffd040', 'n'], tu3: [3.62, '#ff8cb4', 'n'],
  pst: [4.1, '#6c5474', 'n'], psw: [4.1, '#fff4ec', 'n'], din: [4.3, '#f0b040', ''], dit: [4.32, '#fff0d8', 'n'], dii: [4.31, '#5c70b0', 'n'],
  bh1: [5.6, '#1c5c58', ''], bh2: [5.6, '#2c3c80', ''], bst: [5.62, '#fff0d4', 'n'], bcb: [5.61, '#e0986c', 'r'], bcr: [5.63, '#fff4e4', 'n'], bwn: [5.64, '#343458', 'n'], bms: [5.7, '#b46850', 'n'], sa1: [5.66, '#d8504c', 'r'], sd1: [5.66, '#b03c4c', 'n'], sa2: [5.66, '#ffecc4', 'r'], sd2: [5.66, '#e8c494', 'n'], lee: [5.68, '#7c4860', 'n'], rop: [5.4, '#f0dcc0', 'n'],
  hh: [5, '#4c3468', ''], hhs: [5.02, '#fff0dc', 'n'], hc: [5.05, '#a4d8b8', ''], hcs: [5.05, '#7cb8a4', 'n'], hr: [5.1, '#e0605c', ''], hwn: [5.12, '#44587c', 'n'], hwf: [5.11, '#fffaf0', 'n'], hp: [5.14, '#4c4468', 'n'] };
var HC = {h1: '#e06858', h1d: '#ae4c4b', h2: '#4c9cd0', h2d: '#3b73b2', h3: '#f4c450', h3d: '#be9144', h4: '#64b890', h4d: '#4e887b', h5: '#e890a4', h5d: '#b46a8d', h6: '#f4a058', h6d: '#be764b', h7: '#5cb8c0', h7d: '#4788a5', h2b: '#5878c8', h2bd: '#4458ac'};
for (var hq in HC) PAP[hq] = [2.2, HC[hq], /d$/.test(hq) ? 'r' : ''];
var mats = {}, pal = {}, gl = {}, DEP = {};
(function () {
  var nm, h, q, f;
  for (nm in PAP) { q = PAP[nm]; f = { g: q[0] < 0.1 ? 1 : q[0] < 0.9 ? 0.12 : 0 }; DEP[nm] = q[0]; if (q[2]) f.nc = f.nr = 1; if (q[2] === 'n') f.ns = 1; mats[nm] = [q[0], '#ffffff', '#ffffff', '#ffffff', f]; }
  mats.f1[4].g = 0.3; mats.f2[4].g = 0.16;
  WXN.forEach(function (wx, n) {
    var P = pal[wx] = {}, dull = [0, 0.1, 0.12, 0.03, 0.26, 0, 0, 0.06, 0.2, 0.04, 0.16, 0.04][n], o, e, ov, c, d, ti;
    function put(nm, h, c) { (P[nm] || (P[nm] = ['#ffffff', '#ffffff', '#ffffff']))[h] = hx(c); }
    for (h = 0; h < 3; h++) {
      e = SC[wx][h]; ov = e.o || [mix(e.s, e.b, 0.5), mix(e.s, e.b, 0.3)]; o = e.o || n === 7 ? 0 : 1;
      put('nul', h, e.s); put('sk0', h, mix(e.s, e.g, [0.6, 0.62, 0.4][h] * o)); put('sk1', h, mix(e.s, e.g, [0.34, 0.34, 0.22][h] * o)); put('sk2', h, mix(e.s, e.g, [0.14, 0.13, 0.08][h] * o)); put('sk3', h, e.o ? e.s : mix(e.s, e.b, [0.06, 0.14, 0.16][h] * o));
      put('cl1', h, e.c1 || (e.o ? ov[0] : mix(e.s, e.g, 0.5))); put('cl3', h, e.c3 || (e.o ? ov[1] : mix(e.s, e.g, 0.3))); put('cl2', h, e.c2 || (e.o ? mix(ov[0], e.k, 0.15) : mix(e.s, e.b, 0.5)));
      put('ov1', h, ov[0]); put('ov2', h, ov[1]); for (ti = 1; ti < 6; ti++) put('th' + ti, h, SC.lightning[h]['c' + ti]);
      put('f1', h, mix(e.b, e.s, 0.4)); put('f2', h, mix(e.b, e.k, 0.06)); put('wat', h, e.w);
      for (nm in PAP) { c = PAP[nm][1]; if (!c) continue; d = PAP[nm][0]; o = mix(c, e.b, d < 1.4 ? 0.5 : nm === 'slc' ? 0.04 : d < 1.9 ? 0.16 : n === 7 ? 0.12 : h ? 0.09 : 0.03 + dull * 0.4);
        put(nm, h, mix(o, e.k, [dull * 0.7, 0.32, 0.38][h] * (nm === 'slc' || nm === 'sa2' || nm === 'brd' || nm === 'bem' ? 0.7 : 1))); }
    }
    gl[wx] = { x: [SX0 + 0.01, DX0 + 0.01, SX0 + 0.01], y: [SY0 + 0.01, DY0 + 0.01, SY0 + 0.01], r: 84.01, c: [SC[wx][0].g, SC[wx][1].g, SC[wx][2].g], s: GS[n] };
  });
  /* houses: wall, shaded wall */
  for (nm in HC) if (!pal.clear[nm]) throw new Error('house ' + nm);
  for (nm in mats) for (h = 0; h < 3; h++) { if (!pal.clear[nm]) throw new Error('no colour ' + nm); mats[nm][h + 1] = pal.clear[nm][h]; }
})();

/* ---- the fixed town ---- */
/* houses: x, width, top of gable, gable kind (0 steps, 1 bell, 2 neck, 3 plain, 4 cornice), paper, gable height */
var HOUSES = [
  [34, 4, 32, 3, 'h4', 3], [29, 5, 29, 0, 'h7', 4], [22, 7, 29, 1, 'h3', 5], [13, 9, 24, 2, 'h5', 6], [-5, 18, 19, 0, 'h1', 10],
  [76, 5, 30, 3, 'h5', 3], [81, 6, 26, 1, 'h2', 5], [87, 8, 25, 0, 'h6', 5], [95, 11, 25, 4, 'h4', 3], [106, 23, 11, 0, 'h2b', 13]];
var WINS = [], SPOUT = [], DRY = null, TOPY = new Float32Array(128), SNH = [];
function baseY(x) { return VY + (x < VX ? (VX - x) * 0.27 : (x - VX) * 0.145); }
function edgeY(x) { return VY + (x < VX ? (VX - x) * 0.8 : (x - VX) * 0.175); }
function watY(x, l) { return VY + (x < VX ? (VX - x) * (1 - 0.2 * l) : (x - VX) * (0.21 - 0.035 * l)); }
function WN(M, x, y, w, h, m) { var i, j; if (x + w <= 0 || x > 127) return; for (j = 0; j < h; j++) for (i = 0; i < w; i++) if (x + i >= 0 && x + i < 128) B[pI(x + i, y + j)] = M[m || 'win']; WINS.push([x, y, w, h, 0, m || 'win']); }
function HOUSE(M, h, n) {
  var x0 = h[0], w = h[1], y0 = h[2], k = h[3], m = M[h[4]], md = M[h[4] + 'd'], gh = h[5], c = x0 + (w - 1) / 2, j, x, u, hw, pj = -1, P = [], y, big = w > 15, a, b; DD[m] = DD[md] = 2 + 0.05 * (n % 5);
  for (x = 0; x < w; x++) P.push(99);
  for (j = 0; j < gh; j++) { u = (j + 1) / gh; hw = k === 0 ? m_max(big ? 2 : 1, m_ceil((j + 1) / (big ? 3 : 2)) * (big ? 3 : 2) / gh * w / 2 * 0.94) : k === 1 ? w / 2 * (0.3 + 0.7 * u * u) : k === 2 ? (u < 0.7 ? w * 0.26 : w * 0.5) : k === 3 ? w / 2 * u : w / 2; a = m_max(x0, m_ceil(c - hw)); b = m_min(x0 + w - 1, m_floor(c + hw));
    for (x = a; x <= b; x++) { zs(x, y0 + j, m); P[x - x0] = m_min(P[x - x0], y0 + j); } }
  for (x = x0; x < x0 + w; x++) { y = m_round(baseY(x)); P[x - x0] = m_min(P[x - x0], y0 + gh); for (j = y0 + gh; j < y; j++) zs(x, j, x < VX ? (x > x0 + w - (big ? 3 : 2) ? md : m) : (x < x0 + (big ? 3 : 1) ? md : m)); }
  for (x = x0; x < x0 + w; x++) if (x >= 0 && x < 128) { y = P[x - x0]; B[pI(x, y)] = M.tr; if (x > x0 && P[x - x0 - 1] > y + 1) for (j = y; j < P[x - x0 - 1]; j++) B[pI(x, j)] = M.tr; if (x < x0 + w - 1 && P[x - x0 + 1] > y + 1) for (j = y; j < P[x - x0 + 1]; j++) B[pI(x, j)] = M.trs; }
  if (w > 6) for (x = x0; x < x0 + w; x++) zs(x, y0 + gh, k === 4 ? M.crn : M.trs);
  SNH.push({ x: x0, w: w, P: P, c: c, e: y0 + gh }); SPOUT.push([x < VX ? x0 + w - 1 : x0, y0 + gh]);
}
function BUILD(M) {
  var x, y, i, j, q; zr(0, 0, W, H, M.sk3); WINS = []; SNH = []; SPOUT = [];
  /* far roofs behind everything, then the far end of the canal */
  zh(function (x) { return 35 - (hsh(m_floor(x / 5) * 1.3) > 0.5 ? 2 : 0) - (x % 5 === 2 ? 1 : 0); }, M.f1);
  [[38, 34, 4, 'f4'], [41, 35, 3, 'f3'], [47, 36, 3, 'f5'], [50, 35, 4, 'f4'], [54, 34, 5, 'f3'], [59, 34, 5, 'f5'], [64, 33, 6, 'f4'], [70, 31, 7, 'f3']].forEach(function (h, i) { var w = h[2], y = h[1]; zr(h[0], y, w, 10, M[h[3]]); for (j = 0; j < (w > 4 ? 3 : 2); j++) zr(h[0] + (w >> 1) - j + (w % 2 ? 0 : -1) + (w % 2 ? 0 : 1), y - 2 + j, j * 2 + (w % 2), 1, M.fr); for (x = h[0] + 1; x < h[0] + w - 1; x += 2) B[pI(x, y + 1)] = M.fw; });
  /* mill: a tapering tower with a gallery; the sails are drawn later */
  for (y = 13; y < 40; y++) { q = 2.6 + (y - 13) * 0.17; for (x = m_round(MX - q); x <= m_round(MX + q); x++) zs(x, y, x > MX + q * 0.3 ? M.mld : M.ml); } zr(MX - 3, 10, 7, 3, M.mlc); zr(MX - 2, 9, 5, 1, M.mlc); zr(MX - 1, 8, 3, 1, M.mlc); zr(MX - 7, 25, 15, 1, M.mlg); for (x = MX - 7; x < MX + 8; x += 2) zs(x, 24, M.mlg); B[pI(MX - 1, 19)] = B[pI(MX, 19)] = B[pI(MX - 1, 20)] = B[pI(MX, 20)] = M.mlw;
  /* church tower: green cap, the bell in its lantern, clock */
  zr(96, 14, 8, 22, M.ch); zr(102, 14, 2, 22, M.chd); zr(95, 13, 10, 1, M.cht); zr(97, 8, 6, 5, M.cho); zr(97, 8, 1, 5, M.cht); zr(102, 8, 1, 5, M.cht); zr(99, 8, 2, 1, M.cht); for (i = 0; i < 5; i++) { q = [0, 1, 2, 3, 4][i]; zr(100 - q, 3 + i, q * 2, 1, M.chr); zr(100 - q, 3 + i, q, 1, M.chl); } zr(99, 1, 1, 3, M.gold);
  zr(97, 15, 5, 5, M.clk); zr(96, 20, 8, 1, M.cht);
  /* the two rows; the ones farther off first */
  zr(17, 21, 3, 6, M.chi); zr(17, 21, 3, 1, M.cht2); zr(89, 21, 2, 6, M.chi); zr(89, 21, 2, 1, M.cht2);
  HOUSES.forEach(function (h, n) { HOUSE(M, h, n); });
  /* windows, doors, shop front */
  [[35, 36, 1, 2], [30, 34, 1, 2], [32, 34, 1, 2], [30, 38, 1, 2], [32, 38, 1, 2], [25, 31, 1, 2], [23, 36, 2, 3], [26, 36, 2, 3], [23, 40, 2, 3], [17, 27, 2, 2], [15, 32, 2, 3], [18, 32, 2, 3], [15, 37, 2, 3], [18, 37, 2, 3], [3, 25, 2, 3], [1, 31, 3, 4], [7, 31, 3, 4], [1, 39, 3, 6]].forEach(function (q) { WN(M, q[0], q[1], q[2], q[3]); });
  [[77, 34, 1, 2], [79, 34, 1, 2], [77, 38, 1, 2], [82, 32, 1, 2], [84, 32, 2, 2], [82, 36, 1, 3], [84, 36, 2, 3], [90, 28, 2, 2], [88, 32, 2, 3], [92, 32, 2, 3], [88, 37, 2, 3], [92, 37, 2, 3], [97, 30, 2, 3], [100, 30, 2, 3], [103, 30, 2, 3], [97, 35, 2, 4], [100, 35, 2, 4], [103, 35, 2, 4], [116, 17, 3, 3], [110, 25, 3, 4], [116, 25, 3, 4], [122, 25, 3, 4], [110, 33, 3, 5], [116, 33, 3, 5], [122, 33, 3, 5]].forEach(function (q) { WN(M, q[0], q[1], q[2], q[3]); });
  WINS.forEach(function (w, i) { w[4] = hsh(i * 3.7 + 2); if (w[2] > 2) { for (x = 0; x < 5; x++) if (w[0] + x - 1 >= 0 && w[0] + x - 1 < 128) B[pI(w[0] + x - 1, w[1] + w[3])] = M.trs; if (w[2] > 2) zs(w[0], w[1], M.wih); } });
  /* doors with steps, tulips under the big window */
  zr(6, 40, 5, 1, M.tr); zr(7, 41, 3, 6, M.dr1); zr(6, 47, 5, 1, M.tr); zr(20, 41, 1, 3, M.dr2); zr(89, 41, 3, 3, M.dr3); zr(101, 41, 3, 5, M.dr1);
  /* hoist beams under the gables */
  zr(117, 14, 1, 2, M.crn); zr(3, 22, 1, 2, M.crn);
  /* quays: paving, light edge stone, brick wall down to the water */
  for (x = 0; x < W; x++) { if (x > 37 && x < 74) { for (y = 40; y < 64; y++) zs(x, y, M.wat); continue; } var b = m_round(baseY(x)), e = m_round(edgeY(x)); for (y = b; y < e && y < 64; y++) zs(x, y, (y - b) % 3 === 1 && (x + y * 2) % 7 < 4 && x < 40 ? M.pal : M.pav); for (y = e; y < 64; y++) zs(x, y, y === e || x < 40 && y === e + 1 ? M.qe : (x + (y & 1) * 2) % 5 === 0 ? M.qws : M.qw); }
  /* bridge: stone feet, fixed spans with railings, two trestles in the water */
  zr(34, 39, 4, 7, M.brk); zr(72, 39, 4, 6, M.brk); zr(46, 40, 2, 5, M.brk); zr(66, 40, 3, 5, M.brk);
  zr(34, 38, 14, 2, M.brd); zr(66, 38, 10, 2, M.brd); zr(34, 40, 14, 1, M.brs); zr(66, 40, 10, 1, M.brs); zr(34, 34, 13, 1, M.brw); zr(69, 34, 7, 1, M.brw); for (x = 34; x < 48; x += 4) zr(x, 34, 1, 4, M.brw); for (x = 69; x < 77; x += 3) zr(x, 34, 1, 4, M.brw);
  for (i = 0; i < 17; i++) { x = m_round(i / 16 * 1.4); zr(65 - x, PY + i, 1, 1, M.bem); zr(67 + x, PY + i, 1, 1, M.bem); } zr(65, 28, 4, 1, M.bem);
  /* lamps, tulip tubs, bicycle against the wall */
  [[27, 30, 47], [86, 32, 45]].forEach(function (q) { zr(q[0], q[1] + 4, 1, q[2] - q[1] - 4, M.lmp); zr(q[0] - 1, q[2] - 1, 3, 1, M.lmp); zr(q[0] - 1, q[1], 3, 1, M.lmp); zr(q[0] - 1, q[1] + 1, 3, 3, M.lmg); zs(q[0], q[1] - 1, M.lmp); });
  BIKE(M, 11, 53); zr(86, 47, 1, 8, M.pst); zr(89, 48, 1, 9, M.pst); zr(86, 47, 1, 2, M.psw); zr(89, 48, 1, 2, M.psw);
  if (!DRY) TOPS(M);
}
function BIKE(M, x, y) { /* two wheels, red frame, saddle and handlebar */
  [[x, y - 2], [x + 8, y - 2]].forEach(function (c) { zr(c[0] - 1, c[1] - 2, 3, 1, M.bik); zr(c[0] - 1, c[1] + 2, 3, 1, M.bik); zr(c[0] - 2, c[1] - 1, 1, 3, M.bik); zr(c[0] + 2, c[1] - 1, 1, 3, M.bik); });
  zl(x, y - 2, x + 2, y - 5, M.bif); zl(x + 2, y - 5, x + 6, y - 5, M.bif); zl(x + 2, y - 5, x + 4, y - 2, M.bif); zl(x + 4, y - 2, x + 6, y - 5, M.bif); zl(x + 8, y - 2, x + 6, y - 7, M.bif); zr(x, y - 2, 4, 1, M.bif); zr(x + 1, y - 7, 3, 1, M.bik); zr(x + 5, y - 8, 3, 1, M.bik);
}
function TOPS(M) { var x, y; DRY = new Uint8Array(W * H); for (x = 0; x < 128; x++) { for (y = 0; y < 63; y++) if (DD[B[pI(x, y)]] >= 1.9) break; TOPY[x] = y; } }

world({
  id: 'canaltown', noBank: true, ownWx: true, ud: 5, name: 'Canal Town', how: 'A northern canal town of layered paper, seen along the water: tall crooked gables in many colours, a white drawbridge that rises for a sailing barge and sinks again, a great windmill and a church clock with its bell over the roofs; at dusk the windows light one by one, in frost the canal freezes round the boats, in a downpour it climbs to the quay',
  mats: mats, pal: pal, gl: gl, sh: [1, 1, 0.7], rc: '#fff8ec',
  build: BUILD,
  init: function (S) {
    var k = S.k0, h = k.el < -0.08 ? 2 : k.el < 0.42 ? 1 : 0, w = S.wi, i, r; S.H = h; S.bg = 1e9;
    ['rn', 'fk2', 'hs', 'sp2', 'Ld', 'Gd', 'P', 'G', 'rg', 'hp', 'lf2', 'wl', 'rs'].forEach(function (q) { S[q] = []; });
    for (i = 0; i < 12; i++) { r = i === w ? 1 - E7 : E7; S.Ld.push(r); S.Gd.push(r); S.P.push(r); S.G.push(r); }
    S.wd = E7; S.sno = E7; S.lf = E7 - E7; S.lfi = 0; S.lft = 2.2; S.fsh = E7; S.rbt = -1 - E7; S.rbv = E7; S.wet = false; S.sun_ = (WET[WXN[w]] ? 1 : 0) + E7; S.dsc = [SX0 + E7, SY0 + E7, 1 - E7, 70 + E7, 1 - E7]; S.mx_ = SX0 + E7; S.rnf = S.snf = S.hlf = E7;
    S.ma = (MILL[w] ? 0.2 : PI / 4) - E7; S.mv = MILL[w] + E7; S.mc = CLOTH[w] + E7; S.lv = LEVEL[w] + E7; S.chp = CHOP[w] + E7; S.rip = RIP[w] + E7; S.rfl = REFL[w] + E7; S.wt = E7; S.brk = E7; S.vt = E7;
    S.bp_ = (RUN[w] ? 0.27 : 0.5) + E7; S.bv = E7; S.bo_ = (RUN[w] ? 1 : 0) + E7; S.bh = HOIST[w] + E7; S.bl = w % 2; S.bw = E7; S.ice = (w === 3 ? 1 : 0) + E7; S.slu = (w === 10 ? 1 : 0) + E7; S.shu_ = (w === 4 ? 1 : 0) + E7; S.fr = (w === 3 || w === 10 ? 0 : 1) + E7;
    S.hv = new Float32Array(56); S.hm = new Float32Array(W * H); S.lamp = LAMPT(w, h) + E7; S.gst = E7; S.BX = S.BY = S.BZ = 1.5 + E7;
    for (i = 0; i < NW; i++) S.wl.push(WINT(i, w, h, 0) + E7); for (i = 0; i < 10; i++) S.rs.push({ t: 3.4 * [0, 3, 6, 2, 8, 5, 1, 7, 4, 9][i] + 4 + E7, s: -1 - E7, c: 1 - E7, d: i % 2 });
    for (i = 0; i < 110; i++) S.rn.push({ x: rR(-20, 130), y: rR(-6, 64), on: false, d: i % 3, s: rR(0.85, 1.15) }); for (i = 0; i < 64; i++) S.fk2.push({ x: rR(-6, 130), y: rR(-4, 60), on: w === 3 || w === 10 && i % 3 === 0, d: rU(), ph: rR(0, 6) }); for (i = 0; i < 24; i++) S.hs.push({ x: rR(2, 126), y: rR(-60, 30), v: 74.001, vx: 1.001, b: 0, on: w === 9, w: E7 });
    r = rng(23); for (i = 0; i < 120; i++) S.hp.push([r() * 128, r(), r()]);
  },
  dyn: function (k, S, M) { TOWN(k, S, M); },
  post: function (k, S, M) { POST(k, S, M); },
  ev: [{ id: 'shootingstar', mean: 500, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var p = e.p, a = env(p, 0.2, 0.6), i; for (i = 0; i < 12; i++) pd(54 - p * 34 + i, 6 + p * 9 - i * 0.35, 0.3, '#ffffff', a * (1 - i / 12)); } }]
});

/* ---- what moves ---- */
function GU(S, x) { var u = m_sin(x * 0.045 - S.T * 1.05) + 0.5 * m_sin(x * 0.02 - S.T * 0.47); return clamp(u * 0.75, 0, 1); }
var PTH = [[3, 43], [5.6, 57], [12, 74], [17.5, 95], [27, 152]];
function HM(a, b, c, d, u) { var m0 = (c - a) / 2, m1 = (d - b) / 2; return b + u * (m0 + u * (3 * (c - b) - 2 * m0 - m1 + u * (2 * (b - c) + m0 + m1))); }
function PATH(p, j) { var f = clamp(p, 0, 0.9999) * 4, i = m_floor(f), a = PTH[m_max(0, i - 1)][j], b = PTH[i][j], c = PTH[i + 1][j], d = i > 2 ? 2 * c - b : PTH[i + 2][j]; return HM(a, b, c, d, f - i); }
function WORKS(S, dt) {
  var w = S.wi, t, r = RUN[w], p, g; S.wt += dt; S.gst = S.P[5] + 1.2 * S.P[4] + 0.2 * S.P[6] + 0.08;
  /* the mill runs up and down slowly; to stand still it coasts on until the sails make an upright or a slanted cross */
  t = MILL[w]; g = t ? 0.25 : 0.12; S.mv += clamp(t - S.mv, -dt * g, dt * 0.16); S.vt = S.mv * (1 + 0.45 * S.P[5] * GU(S, 80)); if (!t && S.mv < 0.1) { p = (S.ma - PI / 4) % (PI / 2); p = (PI / 2 - p) % (PI / 2); S.mv = 0; S.vt = m_min(0.1, p * 0.6); if (p < 0.004) S.vt = 0; } S.ma = (S.ma + S.vt * dt) % TAU;
  S.mc = ap(S.mc, CLOTH[w], dt / 9); S.lv += clamp(LEVEL[w] - S.lv, -dt * 0.1, dt * 0.12); S.chp = ap(S.chp, CHOP[w], dt * 0.075); S.rip = ap(S.rip, RIP[w], dt * 0.22); S.rfl = ap(S.rfl, REFL[w], dt * 0.07); p = S.bp_; S.ice = ap(S.ice, w === 3 ? (p > 0 && p < 0.49 || p > 0.51 && p < 1 ? m_min(0.2, S.G[3]) : S.G[3]) : 0, dt * 0.09); S.slu = ap(S.slu, w === 10 ? S.G[10] : 0, dt * 0.09); S.shu_ = ap(S.shu_, w === 4 ? 1 : 0, dt / 4); S.fr = ap(S.fr, w === 3 || w === 10 ? 0 : 1, dt / 9);
  /* the barge: out of the depth, through the bridge, away past the right edge; in bad weather it stops at the posts and lowers its sail */
  S.bh = ap(S.bh, HOIST[w], dt / 5); p = S.bp_; t = 0;
  if (p >= 1) { S.bw += dt; if (S.bw > 1.2 && S.ice < 0.12 && w !== 3 && w !== 4 && (r || S.G[3] + S.G[10] + S.P[4] < 0.5)) { S.bp_ = p = 0; S.bw = 0; S.bl = (S.bl + 1) % 2; } }
  if (p < 1) { if (r) t = r; else t = p > 0.505 ? 1 : p < 0.5 ? m_min(1, 0.12 + (0.5 - p) * 7) : 0; if (p > 0.5 && p < 0.52 && r && S.bh < 0.6 && HOIST[w]) t = 0; if (p < 0.2 && p > 0.12 && S.bo_ < 0.82) t = 0; if (S.ice > 0.12 && p > 0.49 && p < 0.52 && r) t = 0; S.bv = ap(S.bv, t / 17.5, dt * 0.035); S.bp_ = p + S.bv * dt; }
  g = p < 0.36 && (p > 0 || r) ? 1 : 0; S.bo_ = ap(S.bo_, g, dt / 4.6); p = S.bp_; S.brk = m_exp(-m_pow((p - 0.72) / 0.2, 2)) * m_min(1, S.bv * 25);
  S.BX = PATH(p, 1); S.BY = VY + PATH(p, 0) + 0.35 * m_sin(S.T * 0.9) - (S.chp > 0.2 ? S.chp * 1.3 * m_sin(S.T * 1.7) : 0); S.BZ = PATH(p, 0) / 21; }
var WT = new Float32Array(128), ML = new Float32Array(128), CR = [new Float32Array(128), new Float32Array(128), new Float32Array(128), new Float32Array(128), new Float32Array(128)], CY = [44.5, 48, 52.6, 58, 65], CA = [0.8, 1.6, 2.9, 4.4, 5.6], CL = [9, 13, 19, 27, 36], CV = [3, 4.5, 6.5, 9, 12];
function SAW(u) { u = u - m_floor(u); return u < 0.72 ? m_pow(u / 0.72, 1.7) : 1 - (u - 0.72) / 0.28; }
function LEVELS(S, M) { /* the water line climbs the quay walls */
  var x, y, i, l = S.lv, T = S.wt, y0, ch = S.chp, w = M.wat; for (x = 0; x < W; x++) { y0 = watY(x, l) + (S.ice > 0.5 ? 0 : (0.25 + 0.6 * ch) * m_sin(x * 0.4 - T * 1.7)); WT[x] = y0; ML[x] = 99; if (x > 37 && x < 73) continue; for (y = m_max(40, m_round(y0)); y < 64; y++) { i = pI(x, y); if (DD[B[i]] < 2.7) B[i] = w; } }
  if (ch > 0.01) for (i = 0; i < 5; i++) for (x = 0; x < W; x++) CR[i][x] = CY[i] - CA[i] * ch * (SAW((x - T * CV[i]) / CL[i] + i * 0.37 + 0.2 * m_sin(x * 0.05 + i)) - 0.4);
}
function ROT(S, M) { /* leaf and balance beam turn together, chains between their tips */
  var o = S.bo_, u = o * o * (3 - 2 * o) * 1.3, c = m_cos(u), s = m_sin(u), tx = HX - LEAF * c, ty = BY - LEAF * s, bx = HX - LEAF * c, by = PY - LEAF * s, ex = HX + 9 * c, ey = PY + 9 * s, i;
  i = u > 0.72 ? 1 : 0; zl(HX + i, BY + 1 - i, tx + i, ty + 1 - i, M.brs); zl(HX, BY, tx, ty, M.brd, 1); if (u < 0.5) for (i = 4; i < 17; i += 4) { zl(HX - i * c, BY - i * s, HX - i * c - 3 * s, BY - i * s - 3 * c, M.brw); } if (u < 0.5) zl(HX - 2 * c, BY - 4, tx - 3 * s, ty - 4 * c, M.brw);
  zl(bx, by, tx, ty, M.chn); zl(bx, by, ex, ey, M.bem); i = u > 0.72 ? 1 : 0; zl(bx + i, by + 1 - i, ex + i, ey + 1 - i, M.brs); zr(ex - 1, ey - 1, 4, 4, M.bem); zr(ex, ey, 2, 2, M.bes); zr(HX, PY, 2, 2, M.bes);
}
function MIRR(x0, x1, y) { for (x0 = m_max(0, m_round(x0)); x0 <= x1 && x0 < 128; x0++) ML[x0] = y; }
var BMT = ['bh1', 'bh2', 'bst', 'bcb', 'bcr', 'bwn', 'bms', 'sa1', 'sd1', 'sa2', 'sd2', 'lee'], BDZ = [0, 0, 0.02, 0.01, 0.03, 0.04, 0.1, 0.06, 0.07, 0.06, 0.07, 0.08];
function BARGE(S, M) {
  var p = S.bp_, z = S.BZ, X = S.BX, Y = S.BY, i, d = p < 0.262 ? 1.25 : p < 0.7 ? 4.2 : 5.4, L = S.bl, sh = S.bh, le = (0.05 + 0.2 * S.P[5] + 0.13 * S.chp * m_sin(S.T * 1.5)) * (S.ice > 0.5 ? 0 : 1), hull = L ? M.bh2 : M.bh1, sa = L ? M.sa2 : M.sa1, sd = L ? M.sd2 : M.sd1, pt = S.chp * 0.09 * m_sin(S.T * 1.7 + 1); if (p >= 1 || p <= 0) return;
  for (i = 0; i < 12; i++) DD[M[BMT[i]]] = d + BDZ[i];
  function P(a) { var r = [], j; for (j = 0; j < a.length; j += 2) r.push([X + (a[j] - a[j + 1] * le) * z, Y + (a[j + 1] + a[j] * pt) * z]); return r; }
  function LN(a, b, c, e, m, t) { var q = P([a, b, c, e]); zl(q[0][0], q[0][1], q[1][0], q[1][1], m, t); }
  zp(P([-18, -6, -16, 0.5, 13, 0.5, 17, -3, 19, -8, 11, -5.5, -9, -5]), hull); LN(-18, -6, -9, -5, M.bst); LN(-9, -5, 11, -5.5, M.bst); LN(11, -5.5, 19, -8, M.bst);
  zp(P([-15, -5.5, -15, -10, -5, -10, -5, -5.5]), M.bcb); LN(-15.5, -10.5, -4.5, -10.5, M.bcr); if (z > 0.35) for (i = 0; i < 2; i++) zp(P([-13.4 + i * 4.6, -7, -13.4 + i * 4.6, -9, -11 + i * 4.6, -9, -11 + i * 4.6, -7]), M.bwn);
  LN(-17, -6, -17, -12, M.bms); LN(4, -5, 4, -37, M.bms, z > 0.9 ? 2 : 1); LN(4, -8, -15, -11 + sh, M.bms);
  if (sh > 0.08) { zp(P([3, -9, 3, -9 - 19 * sh, -11, -10 - 25 * sh, -15, -11]), sa); zp(P([3, -9, 3, -9 - 19 * sh, 0, -9 - 20 * sh, -3, -9]), sd); LN(3, -9 - 19 * sh, -11, -10 - 25 * sh, M.bms); zp(P([5, -9 - 22 * sh, 17, -9, 6, -9]), sa); LN(5, -9 - 22 * sh, 17, -9, sd); } else LN(4, -34, 18, -8, M.bms);
  if (sh < 0.8) { LN(2, -10, -14, -12.5, sa, z > 0.5 ? 2 : 1); }
  zp(P([-1, -5, -3, 0, 2, 0, 3, -5]), M.lee); MIRR(X - 18 * z, X + 18 * z, Y); if (p > 0.45 && p < 0.55 && S.bv < 0.02) zl(X + 17 * z, Y - 5 * z, 86, 49, M.rop);
}
function HBOAT(S, M) { /* the houseboat: mint cabin, red roof, tulips on top */
  var y = 57 + m_round(0.7 * S.chp * m_sin(S.T * 1.3) + (S.ice > 0.5 ? 0 : 0.35 * m_sin(S.T * 0.7)) - 1.6 * m_min(1, S.lv)), i, x; S.hy = y;
  zp([[97, y - 5], [126, y - 5], [124, y + 0.5], [99, y + 0.5]], M.hh); zr(97, y - 5, 30, 1, M.hhs); zr(102, y - 11, 21, 6, M.hc); zr(102, y - 11, 2, 6, M.hcs); zr(101, y - 12, 23, 1, M.hr); zr(102, y - 13, 21, 1, M.hr);
  for (i = 0; i < 3; i++) { x = 105 + i * 5; zr(x, y - 10, 4, 4, M.hwf); zr(x + 1, y - 9, 2, 3, M.hwn); } zr(120, y - 10, 2, 5, M.dr2); zr(119, y - 18, 1, 5, M.hp); zr(118, y - 18, 3, 1, M.hp);
  TUL(S, M, 105, y - 14, 5, 0, 5.2); TUL(S, M, 112, y - 14, 4, 1, 5.2); MIRR(98, 125, y);
}
function TUL(S, M, x, y, n, sd, z) { /* a tub of tulips: they nod in the wind, hang under hail and hide under snow */
  var i, w, h, a = S.P[9] + S.P[8] + S.P[4], f = S.fr, q; DD[M.tub] = z; DD[M.lef] = z; DD[M.tu1] = DD[M.tu2] = DD[M.tu3] = z + 0.02; zr(x, y, n, 1, M.tub);
  for (i = 0; i < n; i++) { h = f < 0.15 + 0.12 * i ? 0 : a > 0.5 ? 1 : 1 + (i + sd) % 2; if (!h) continue; w = m_round(S.gst * 1.3 * GU(S, x + i) + 0.3 * m_sin(S.T * 1.1 + i)); for (q = 1; q <= h; q++) zs(x + i, y - q, M.lef); zs(x + i + w, y - h - 1, M['tu' + (1 + (i + sd) % 3)]); if (n > 5) zs(x + i + w, y - h, M['tu' + (1 + (i + sd) % 3)]); }
}
function DINGHY(S, M) { var y = 54 + m_round(0.8 * S.chp * m_sin(S.T * 1.6 + 1) + (S.ice > 0.5 ? 0 : 0.4 * m_sin(S.T * 0.8 + 1)) - 2 * m_min(1, S.lv)), x = 36 + (S.ice > 0.5 ? 0 : m_round(0.8 * m_sin(S.T * 0.31))); S.dy = y; S.dx = x; zp([[x - 1, y - 3], [x + 12, y - 3], [x + 10, y + 0.5], [x + 1, y + 0.5]], M.din); zr(x - 1, y - 3, 14, 1, M.dit); zr(x + 11, y - 4, 3, 1, M.dit); zs(x + 13, y - 5, M.dit); zr(x - 1, y - 4, 1, 1, M.dit); zr(x + 3, y - 4, 5, 1, M.dii); zl(31, 49, x, y - 3, M.rop); MIRR(x, x + 11, y); }
function CLOCK(S, M) { /* the hand goes round in 24 s; at the top the bell rings */
  var u = (S.T / 24 + 0.62) % 1, i = m_floor(u * 8), H8 = [[0, -2], [1, -1], [2, 0], [1, 1], [0, 2], [-1, 1], [-2, 0], [-1, -1]][i], r = u < 0.21 ? m_sin(PI * m_min(1, u / 0.21)) : 0, b, s; r = m_max(r, 0.7 * S.P[4]); S.ring = r;
  zs(99, 17, M.clh); zs(99 + H8[0], 17 + H8[1], M.clh); zs(99 + m_round(H8[0] / 2), 17 + m_round(H8[1] / 2), M.clh); zs(98, 17, M.clh);
  s = r > 0.08 ? m_round(1.2 * m_sin(S.T * 4.4) * r) : 0; b = 99; zr(b, 9, 2, 1, M.gold); zr(b + (s < 0 ? -1 : 0), 10, s ? 3 : 2, 1, M.gold); zr(b - 1 + s, 11, 4, 1, M.gold); zr(b + 2 * s, 12, 2, 1, M.clk); }
function HOOK(S, M) { var x, w = S.gst * 1.3 * m_sin(S.T * 1.9) + 0.3 * m_sin(S.T * 0.9), i; for (i = 0; i < 6; i++) zs(m_round(120 + w * i / 6), 16 + i, M.rop); zr(m_round(120 + w), 22, 2, 1, M.crn); zr(117, 15, 4, 1, M.crn); }
function SHUTT(S, M) { var i, w, h; for (i = 0; i < NW; i++) { w = WINS[i]; if (w[3] < 3 || i % 4 === 1) continue; h = m_round(w[3] * clamp(S.shu_ * 1.8 - w[4] * 0.8, 0, 1)); if (h) zr(w[0], w[1], w[2], h, M.shu); } }

/* ---- sky ---- */
var OVC = { 3: [[27, 22, 26, 30, 24, 0.8], [11, 13, 8, 6, 10, 0.5]], 1: [[33, 32, 28, 23, 21, 0.6], [17, 15, 12, 8, 6, 0.5]], 2: [[33, 35, 30, 27, 31, 0.6], [22, 18, 12, 17, 24, 0.6]], 8: [[37, 36, 35, 36, 34, 0.7], [27, 22, 25, 29, 22, 0.8]], 9: [[21, 28, 35, 36, 33, 1], [6, 17, 25, 28, 24, 0.8]], 10: [[34, 31, 33, 28, 30, 1.5], [19, 24, 20, 13, 19, 1.2]], 4: [[40, 37, 31, 30, 33, 2], [35, 28, 17, 13, 19, 1.4]] };
var CLOUDS = [
  [6, 2, 20, 4, -1, [3, -1, [[4, 2], [6, 5], [4, 9], [7, 12], [5, 8], [6, 5], [3, 2]]], [0, 0, [[4, 1], [5, 4], [5, 6], [7, 8], [6, 5], [5, 3], [6, 1]]], [3, 0, [[8, 1], [11, 2], [10, 1]]]],
  [6, 44, 27, 3, -1, [2, -1, [[3, 1], [4, 3], [5, 5], [3, 2]]], [0, 0, [[4, 1], [5, 2], [4, 3], [5, 1]]], [3, 0, [[6, 1], [6, 1]]]],
  [6, 100, 14, 3, 1, [3, -1, [[4, 3], [5, 6], [6, 8], [5, 5], [6, 3]]], [0, 0, [[5, 2], [6, 4], [6, 5], [6, 3], [5, 1]]], [3, 0, [[8, 1], [8, 2], [7, 1]]]],
  [5, -6, 9, 8, -1, [12, -2, [[8, 1], [6, 3], [4, 4], [2, 2]]], [0, 0, [[12, 1], [8, 2], [8, 3], [4, 1]]], [12, 0, [[9, 1], [8, 1]]]],
  [5, 30, 21, 9, -1, [9, -1, [[7, 1], [5, 3], [5, 2], [2, 1]]], [0, 0, [[9, 1], [6, 2], [6, 2], [6, 1]]], [7, 0, [[8, 1], [8, 1]]]],
  [5, 98, 7, 6, 1, [8, -1, [[6, 2], [5, 3], [4, 2]]], [0, 0, [[9, 1], [7, 2], [8, 1]]], [6, 0, [[7, 1], [7, 1]]]]];
function SKY(S, M, T) { var n, d, u, x, q = 2;
  for (n = 0; n < 6; n++) { d = CLOUDS[n]; u = S.P[d[0]]; if (u < 0.005) continue; x = m_round(d[1] + d[3] * m_sin(T * 0.12 + n * 2) + (1 - u) * 80 * d[4]); TEAR(x + d[5][0], d[2] + d[5][1], d[5][2], n * 7 + 1, M.cl3, q); TEAR(x + d[6][0], d[2] + d[6][1], d[6][2], n * 7 + 3, M.cl1, q); TEAR(x + d[7][0], d[2] + d[7][1], d[7][2], n * 7 + 5, M.cl2, q); }
  OVER(S, T, M); }

var EDGE_ = null, LGE = [[0.7, 0.5], [0.3, 0.25], [0.3, 0.25], [0.5, 0.5], [0.45, 0.4], [0.65, 0.5], [0.65, 0.45], [0.3, 0.2], [0.3, 0.25], [0.6, 0.4], [0.3, 0.25], [0.7, 0.55]];
function TOWN(k, S, M) {
  var w3 = k.w3, dt = k.dt, pg = S.wi, i, q, c, u, h; EDGE_ = EDGE; EDGE = LGE; hour(S, w3);
  for (i = 0; i < 12; i++) { q = i === pg ? 1 : 0; S.Ld[i] += clamp(q - S.Ld[i], -dt / 12, dt / 12); S.P[i] = smooth01(S.Ld[i], 0.28, 1); S.Gd[i] += clamp(q - S.Gd[i], -dt / 18, dt / 18); S.G[i] = smooth01(S.Gd[i], 0.3, 1); }
  S.sno = S.G[3] + 0.5 * S.G[10]; k.sa = 0.001; S.wd = clamp((k.wf - 0.32) * 2.6, 0, 1); WORKS(S, dt);
  c = S.P; u = c[1] + c[2] + c[8] + c[9] + c[10] + c[4] + c[3]; h = smooth01(u, 0.2, 0.9); q = smooth01(u + c[7] + c[11] * 0.5, 0.05, 0.8); S.dsc[4] = 1 - q;
  S.sun_ = ap(S.sun_, S.wet || S.rbt >= 0 ? 1 : 0, dt / 7); S.sup = 24 * m_max(c[11], smooth01(S.sun_, 0, 1)); /* no sun in the picture while thunder or a rainbow stands */ S.dsc[0] = SX0 + (DX0 - SX0) * w3[1]; S.mx_ = SX0; S.dsc[1] = SY0 * w3[0] + DY0 * w3[1] + 70 * w3[2] + h * 20 * w3[1] - S.sup * w3[0]; S.dsc[2] = (1 - smooth01(c[7], 0.05, 0.8)) * (1 - smooth01(u, 0.9, 1)); S.dsc[3] = SY0 - S.sup * smooth01(w3[2], 0.5, 1) + 46 * (1 - smooth01(w3[2], 0.45, 1));
  SKYB(S, M); if (!W3.strip) SKY(S, M, S.T);
  LEVELS(S, M); ROT(S, M); BARGE(S, M); HBOAT(S, M); DINGHY(S, M); TUL(S, M, 24, 50, 4, 1, 3.6); TUL(S, M, 0, 47, 5, 2, 3.6); CLOCK(S, M); HOOK(S, M); if (S.shu_ > 0.02) SHUTT(S, M);
}

/* ---- light and weather ---- */
var SKYM = null, CAP = null, LITC = null, GND = null, WTR = null, FGA = new Float32Array(256), FGS = new Float32Array(128), OBJ = null;
var ICE = [238, 245, 255], TW1 = [255, 226, 130], WHT = [255, 255, 255], STC = [236, 240, 255], NSL = [24, 28, 76];
function TABLES(M) {
  var q, d; SKYM = new Uint8Array(256); CAP = new Uint8Array(256); GND = new Uint8Array(256); OBJ = new Uint8Array(256); ['nul', 'sk0', 'sk1', 'sk2', 'sk3'].forEach(function (n) { SKYM[M[n]] = 1; });
  ['pav', 'pal'].forEach(function (n) { GND[M[n]] = 1; }); GND[M.qe] = 2;
  for (q in M) if (PAP[q]) { d = DEP[q]; FGA[M[q]] = d < 0.4 ? 0 : d < 1.4 ? 0.95 : d < 1.65 ? 0.8 : d < 1.9 ? 0.72 : /^h[1-7]b?d?$/.test(q) || d < 2.62 ? 0.5 : d < 2.7 ? 0.42 : d < 3.5 ? 0.42 : d < 3.7 ? 0.2 : 0.1; CAP[M[q]] = /^(brd|bem|hhs|hr|dit|bcr|bst|mlc|mlg|chr|chl|f1|fr|cht2|crn|lmp|brw|tub|tr|brk|dii|din|psw)$/.test(q) ? 1 : 0; OBJ[M[q]] = d >= 4 ? 1 : 0; } }
function L_CAP(c, u) { var x, y, i, q, d, a; for (y = 1, i = pI(0, 1); y < 62; y++, i += ST - W) for (x = 0; x < W; x++, i++) { q = B[i]; if (!CAP[q]) continue; d = DD[q]; a = DD[B[i - ST]] < d - 0.02 ? 0.96 : 0; if (a) blend((y * W + x) * 3, c, a * u); } }
function L_SNOWG(c, c2, u) { var x, y, i, g; for (y = 40, i = pI(0, 40); y < 64; y++, i += ST - W) for (x = 0; x < W; x++, i++) { g = GND[B[i]]; if (g) blend((y * W + x) * 3, (x + y * 3) % 17 < 5 ? c2 : c, (g === 2 ? 0.8 : 0.93) * u); } }
function L_RIM(c, u) { /* light from over the canal finds every edge that faces it */ var x, y, i, d, l; for (y = 1; y < 60; y++) for (x = 1, i = pI(1, y); x < 127; x++, i++) { d = DD[B[i]]; if (d < 1.45 || d > 2.62 && d < 2.8 || d > 3.45 && d < 3.7) continue; l = x < SX0 ? i + 1 : i - 1; if (DD[B[l]] < d - 0.25 || DD[B[i - ST]] < d - 0.4) blend((y * W + x) * 3, c, u * 0.8); } }
/* the mill's sails: two straight stocks crossing at right angles, cloth evenly on both sides, smooth at every angle */
function SAILS(S, cc, ck, q) {
  var x, y, dx, dy, c = m_cos(S.ma), s = m_sin(S.ma), a, b, e, r, i, hw = 0.55 + 1.55 * S.mc, o, v, R = 13.4, z; for (y = 0; y < 29; y++) for (x = MX - 14; x < MX + 15; x++) { i = pI(x, y); z = DD[B[i]]; if (z > 1.65 && z < 4) continue; if (z >= 4) continue; dx = x - MX; dy = y - MY; a = dx * c + dy * s; b = dy * c - dx * s; r = m_max(m_abs(a), m_abs(b)); e = m_min(m_abs(a), m_abs(b)); if (r > R + 0.5) continue; o = (y * W + x) * 3; v = clamp(R + 0.5 - r, 0, 1);
    if (r > 3.2) { z = clamp(hw + 1 - e, 0, 1) * v * clamp(r - 3.2, 0, 1); if (z > 0) { blend(o, ck, 0.8 * z); z = clamp(hw + 0.35 - e, 0, 1) * v * clamp(r - 3.6, 0, 1); if (z > 0) blend(o, cc, z * (S.mc > 0.3 ? 0.96 : 0.5) * (0.86 + 0.14 * (m_floor(r) % 3 > 0 ? 1 : 0))); } } z = clamp(1 - e * 0.95, 0, 1) * v; if (z > 0) blend(o, ck, z * 0.92); if (r < 1.7) blend(o, ck, 1); if (r < 0.6) blend(o, q, 1); } }
var SHT = new Float32Array(760);
function L_FOG(c, v, T, S, M) { /* walls of mist roll up the canal: the far end is gone, mill and tower come and go, the near houses stay */
  var x, y, i, o, a, q, br = 0.84 + 0.16 * m_sin(T * 0.26 + 1), u; for (x = 0; x < W; x++) FGS[x] = 3.4 * m_sin(x * 0.055 + T * 0.24) + 1.8 * m_sin(x * 0.12 - T * 0.19) + torn(x * 0.2 + T * 0.6);
  for (y = 0, o = 0; y < 64; y++) for (x = 0, i = pI(0, y); x < W; x++, i++, o += 3) { q = B[i]; a = FGA[q]; if (a === 0 || q === M.wat) continue; if (a > 0.6) a = a < 0.9 ? a * br + 0.13 : a; else if (a > 0.45) { u = m_abs(x - 48) / 74; a = 0.9 - 0.78 * u; } a += 0.12 * (1 - m_min(1, m_abs(y - 37 + FGS[x]) / 9)); a *= v; if (a <= 0) continue; if (a > 0.95) a = 0.95; fb[o] += (c[0] - fb[o]) * a; fb[o + 1] += (c[1] - fb[o + 1]) * a; fb[o + 2] += (c[2] - fb[o + 2]) * a; } }
var FLA = [[46, 8, 1.4, 0], [28, 17, 2.4, 1], [32, 7, 0.8, 0], [36, 18, 2.2, 1], [48, 6, 1.1, 0], [25, 16, 1.7, 0], [42, 10, 2.5, 0]];
/* the far thundercloud: the shared storm front in flat paper tones, only where sky shows */
var SKYMASK = new Uint8Array(128 * 64);
function FRONT(S, w3, T) { var f = S.sfr || (S.sfr = STORMF.make({ id: 'canaltown', x0: 0, x1: 128, y1: 38, top: 0, base: 25, ground: 37, size: 'wide', free: [14, 68], light: 1, from: -1, levels: 6, haze: 0 })), x, y, i, j, c; STORMF.step(f, smooth01(S.Ld[11], 0, 0.45), T); /* on the raw ramp, so the storm shows within a few seconds */ if (!f.on) return; for (y = 0, j = 0; y < 40; y++) for (x = 0, i = pI(0, y); x < 128; x++, i++, j++) SKYMASK[j] = SKYM[B[i]];
  c = [5, 2, 1, 3, 4].map(function (n) { return PCOL('th' + n, S, w3); }); c.push(mix(c[4], '#ffffff', 0.45)); STORMF.draw(f, fb, 128, 64, w3, [SCOL('s', S, w3), SCOL('g', S, w3)], c, SKYMASK); }
function FLASH(S, M, dt, Q, w1) { var a = Q[11] + 0.35 * Q[4], q = 0, c; S.fsh = 0; if (a > 0.05) { if (S.lf > 0) { S.lf += dt; q = m_max(smooth01(S.lf, 0, 0.3) * (1 - smooth01(S.lf, 0.4, 0.8)) * 0.6, smooth01(S.lf, 0.7, 1.1) * (1 - smooth01(S.lf, 1.2, 2.4))) * a; if (S.lf > 2.4) { S.lf = 0; S.lfi = (S.lfi + 1) % 7; S.lft = FLA[S.lfi][2] + 2.4; } } else { S.lft -= dt; if (S.lft < 0) S.lf = 0.001; } if (S.sfr.on) q = S.sfr.flash * 0.9; S.fsh = q; if (q > 0.02) { c = C(w1 > 0.5 ? '#fff0c8' : '#f8f4ff'); L_LOW(c, q * 0.36, 34, 30, 46, 24); L_RIM(c, q * 0.7); } } else { S.lf = 0; S.lfi = 0; S.lft = 2.2; } }
var W1C = [255, 226, 132], W3C = [255, 194, 104], NW = 43;
function LAMPT(w, h) { return h ? 1 : [0, 0, 0.4, 0.3, 0.7, 0, 0, 0.7, 0.62, 0, 0.5, 0][w]; }
function WINT(i, w, h, T) { var u, n, z = hsh(i * 3.7 + 2); if (h === 0) return z < LAMPT(w, 0) * 0.8 ? 0.9 : 0; if (h === 1) { u = (T + 7) % 50; n = 0.2 + 0.75 * (u < 32 ? u / 28 : (50 - u) / 18); return z < n ? 1 : 0; } n = m_floor(T / 6); return (i * 5 + n) % 11 === 0 || (i * 3 + n * 2) % 7 === 0 ? 0 : 1; }
/* the glow of all windows and lamps is one map; only a light that changes is added to it or taken away */
function HALO(S, n, cx, cy, r, v) { var h = S.hv, m = S.hm, e = v - h[n], x, y, d; if (e < 0.004 && e > -0.004 && (v > 0 || h[n] === 0)) return; h[n] = v; for (y = m_max(0, cy - r); y <= cy + r && y < 64; y++) for (x = m_max(0, cx - r); x <= cx + r && x < 128; x++) { d = (x - cx) * (x - cx) + (y - cy) * (y - cy); if (d < r * r) m[y * W + x] += e * (1 - m_sqrt(d) / r); } }
function HALOS(m, dk) { var i, o, v; for (i = 5 * W, o = i * 3; i < 56 * W; i++, o += 3) { v = m[i] * dk; if (v < 0.004 || OBJ[B[pI(i & 127, i >> 7)]]) continue; fb[o] = m_min(255, fb[o] + 255 * v); fb[o + 1] = m_min(255, fb[o + 1] + 160 * v); fb[o + 2] = m_min(255, fb[o + 2] + 64 * v); } }
function LAMPS(k, S, M, dk) {
  var i, w, u, g, L = [[27, 32], [86, 34]], x, y, o, c = [255, 176, 88]; S.lamp = ap(S.lamp, LAMPT(S.wi, S.H), k.dt / 7);
  for (i = 0; i < NW; i++) { u = WINT(i, S.wi, S.H, S.T); if (S.lamp < 0.02) u = 0; S.wl[i] = ap(S.wl[i], u, k.dt / 1.3); g = S.wl[i]; w = WINS[i]; if (w[2] > 1) HALO(S, i, w[0] + 1, w[1] + 1, w[2] > 2 ? 8 : 5, 0.15 * g); if (g < 0.01) continue; RECT(M, M.win, w[0], w[1], w[2], w[3] - (w[3] > 2 ? 1 : 0), W1C, g); RECT(M, M.wih, w[0], w[1], 1, 1, WHT, g * 0.8); if (w[3] > 2) RECT(M, M.win, w[0], w[1] + w[3] - 1, w[2], 1, W3C, g); }
  u = smooth01(S.lamp, 0, 0.3); for (i = 0; i < 2; i++) HALO(S, 50 + i, L[i][0], L[i][1], 11, 0.3 * u); HALO(S, 52, 99, 17, 8, 0.2 * u); if (dk > 0.05) HALOS(S.hm, dk);
  if (u > 0.01) { for (i = 0; i < 2; i++) RECT(M, M.lmg, L[i][0] - 1, L[i][1] - 1, 3, 3, W1C, u); RECT(M, M.clk, 97, 15, 5, 5, W1C, u * (0.4 + 0.45 * dk));
    for (i = 0; i < 3; i++) RECT(M, M.hwn, 106 + i * 5, S.hy - 9, 2, 3, i === 1 && (S.T / 9 | 0) % 3 === 0 ? W3C : W1C, u); if (dk > 0.05) warm(112, S.hy - 7, 14, 0.2 * u * dk, '#ffa040');
    if (dk > 0.05) for (y = 42; y < 60; y++) for (x = 4; x < 38; x++) { if (!GND[B[pI(x, y)]]) continue; g = 1 - m_sqrt((x - 26) * (x - 26) * 0.6 + (y - 47) * (y - 47) * 2) / 17; if (g > 0) blend((y * W + x) * 3, c, g * 0.55 * u * dk); } }
  /* the stern lantern of the barge */
  if ((dk > 0.05 || S.P[7] > 0.1) && S.bp_ > 0 && S.bp_ < 1) { u = m_max(dk, S.P[7]); x = m_round(S.BX - 17.5 * S.BZ); y = m_round(S.BY - 13 * S.BZ); o = S.bp_ < 0.262 ? 2.9 : 99; pd2(x, y, o, '#fff0a0', u); if (S.BZ > 0.4) { pd2(x + 1, y, o, '#fff0a0', u); pd2(x, y + 1, o, '#ffc860', u); pd2(x + 1, y + 1, o, '#ffc860', u); } if (S.bp_ > 0.2) warm(x, y, m_round(4 + 6 * S.BZ), (0.2 + 0.12 * S.P[7]) * (0.35 + 0.65 * dk) * u, '#ffa040'); } }
function GLINT(S, M, a) { /* the sun flashes from pane to pane */ var i, w, g, x = 135 - ((S.T * 11 + 20) % 170); for (i = 0; i < NW; i++) { w = WINS[i]; g = 1 - m_abs(w[0] - x + (w[1] - 28) * 0.5) / 7; if (g > 0) RECT(M, M.win, w[0], w[1], w[2], w[3], WHT, g * a); } }
/* snow on the gables: it lies along the edge until one side lets go, slides over the eaves and falls */
function GABLES(S, dt, c, q, hi) {
  var n, h, s, x, i, y, t, th, sn = m_max(S.G[3], 0.55 * S.G[10]), w = S.P[2] * 0.4 + S.P[8] * 0.85 + S.P[4] * 0.5, sl = S.G[10] > S.G[3], sd, o, big, a, cx;
  for (n = 0; n < 10; n++) { h = SNH[n]; s = S.rs[n]; big = h.w > 15;
    if (w > 0.03) for (x = 1; x < h.w - 1; x += 2) { t = (S.T * 1.6 + hsh(x + n * 7) * 5) % 1.6; y = h.P[x] + 1 + t * 9; if (y < h.e) pd2(h.x + x, y, 2.63, hi, w * 0.7); }
    if (sn < 0.02) { s.s = -1; s.c = 1; continue; }
    if (sn > 0.5) s.t -= dt; if (s.t < 0 && s.s < 0) { s.s = 0; s.t = 34; s.d = 1 - s.d; } if (s.s >= 0) { s.s += dt / 1.7; if (s.s > 0.2 && rU() < dt * (big ? 60 : 24)) { cx = s.d ? h.x + h.w - 1 : h.x; S.sp2.push({ x: cx + rR(-1.5, 1.5), y: h.e, vx: rR(-4, 4), vy: rR(0, 8), t: E7, c: sl ? '#d4d8e4' : '#ffffff', g: m_min(62, baseY(cx) + 1) }); } if (s.s >= 1) { s.s = -1; s.c = 0; } } else s.c = m_min(1, s.c + dt / 12);
    for (x = 0; x < h.w; x++) { i = h.x + x; if (i < 0 || i > 127) continue; sd = (i > h.c) === !!s.d ? 1 : 0; a = 1; if (sd) { if (s.s >= 0) { t = m_abs(i - h.c) / (h.w / 2); if (t < s.s * s.s * 1.15) continue; } else a = s.c; } th = (big ? 3 : h.w > 7 ? 2 : 1.4) * sn * a; y = h.P[x]; if (sl) th *= 0.4 + 0.9 * hsh(m_floor(i / 2) * 1.7 + n); for (t = 0; t < th; t++) { o = th - t; pd2(i, y + (big ? 1 : 0) - t, 2.64, t < 0.5 ? q : c, m_min(1, o) * 0.96); } } } }
function RECT(M, m, x0, y0, w, h, c, a) { for (var y = y0; y < y0 + h; y++) for (var x = m_max(0, x0); x < x0 + w && x < 128; x++) if (B[pI(x, y)] === m) blend((y * W + x) * 3, c, a); }
function PLUME(x0, y, L, e, a, lean) { var i, j, h; if (e < 0.03) return; for (i = 0; i < L.length; i++) { h = L[i] * e; for (j = 0; j < h; j++) pd2(x0 + i + (i - L.length / 2) * j * 0.07 + lean * j, y - j, 99, WHT, a * (j > h - 2 ? 0.55 : 0.92) * (hsh(i * 3.1 + j * 1.7 + m_floor(e * 6)) > 0.2 ? 1 : 0.4)); } }
function SMOKE(S, x0, y0, n, c, a, sd, z) { /* one plume with torn edges, laid over by the wind */
  var j, y, x, w, T = S.T, gs_ = m_min(0.75, S.gst), wn = 0.05 + 1.4 * gs_ + 0.14 * m_sin(T * 0.3 + sd), cx, h; for (j = 0; j < n; j++) { y = y0 - j * (1 - 0.5 * gs_ * 0.8); cx = x0 + wn * m_pow(j, 1.1) + (0.2 + 0.07 * j) * m_sin(T * 1.1 - j * 0.42 + sd); w = 0.5 + j * 0.17; h = m_floor(j - T * 5); for (x = m_round(cx - w - hsh(h * 1.7 + sd) * 1.1); x <= cx + w + hsh(h * 2.9) * 0.8; x++) pd2(x, y, z, c, a * (1 - j / n) * (0.75 + 0.25 * hsh(h * 3.1 + x))); } }
/* ---- the canal: a mirror that breaks and mends, waves with a body, slush, ice ---- */
var FLO = null, FRZ = null, RC = new Float32Array(3);
function FIELDS() { var x, y, i, r = rng(5), n = 90, P = [], a, b, d, dx, dy; for (i = 0; i < n; i++) P.push([r() * 160, r() * 30]); FLO = new Float32Array(160 * 26); FRZ = new Float32Array(W * 26);
  for (y = 0; y < 26; y++) for (x = 0; x < 160; x++) { a = b = 99; for (i = 0; i < n; i++) { dx = m_abs(P[i][0] - x); if (dx > 80) dx = 160 - dx; dy = (P[i][1] - y) * 2.3; d = m_sqrt(dx * dx + dy * dy); if (d < a) { b = a; a = d; } else if (d < b) b = d; } FLO[y * 160 + x] = (b - a) * 0.22 + 0.24 * wfbm(x * 0.2, y * 0.4); }
  for (y = 0; y < 26; y++) for (x = 0; x < W; x++) { d = m_min(1, m_max(0, y + 38 - watY(x, 0)) / 14); FRZ[y * W + x] = clamp(0.55 * d + 0.4 * wfbm(x * 0.09, y * 0.2 + 7), 0, 1); } }
function CANAL(S, M, wc, gc, dkc, T, fogc) {
  var x, y, i, o, wt, d, sy, sx, so, rf, r, near, wv, ic = S.ice, sl = S.slu, amp = S.rip + 1.7 * S.brk, w = M.wat, fg = S.W[7], b0, l, f, a, s1, s2, ch = S.chp, c0, c1, c2, j, g, l0 = wc[0] * 0.6 + 90, l1 = wc[1] * 0.6 + 96, l2 = wc[2] * 0.6 + 100; if (!FLO) FIELDS(); rf = S.rfl * (1 - 0.9 * ic);
  for (y = 40; y < 64; y++) { near = (y - 38) / 26; s1 = y * 2.1 + T * 1.1; s2 = y * 4.7 - T * 1.6; wv = amp * near * (0.75 * m_sin(s1) + 0.45 * m_sin(s2)); g = m_sin(y * 2.9 + T * 0.35) > 0.72 - 0.3 * m_min(1, amp * 0.5) ? 1 : 0;
    for (x = 8, i = pI(8, y), o = (y * W + 8) * 3; x < W; x++, i++, o += 3) { if (B[i] !== w) continue; wt = WT[x]; d = y - ML[x]; sx = clamp(m_round(x + wv + (amp > 1.4 ? 0.35 * amp * near * m_sin(x * 0.28 + y * 1.3 - T * 2) : 0)), 0, 127); sy = -1; if (d > 0) { sy = m_round(2 * ML[x] - y); if (sy < 0 || !OBJ[B[pI(sx, sy)]]) sy = -1; }
      if (sy < 0) { sy = m_round(2 * (x > 36 && x < 74 ? 44 : wt) - y - 1); if (sy < 0) sy = 0; } so = (sy * W + sx) * 3; r = rf * (0.98 - 0.2 * near); c0 = wc[0] + (fb[so] * 0.94 - wc[0]) * r; c1 = wc[1] + (fb[so + 1] * 0.94 - wc[1]) * r; c2 = wc[2] + (fb[so + 2] * 0.96 - wc[2]) * r;
      if (y < 43) { c0 *= 0.86; c1 *= 0.86; c2 *= 0.9; } if (g && ((x * 0.6 + T * 1.5 + y * 7) % 23 + 23) % 23 < 7 + 6 * near) { a = 0.2 * (1 - ic); c0 += (gc[0] - c0) * a; c1 += (gc[1] - c1) * a; c2 += (gc[2] - c2) * a; }
      if (ch > 0.03) { for (j = 4; j >= 0; j--) if (CR[j][x] <= y) break; if (j >= 0) { f = y - CR[j][x]; a = CA[j] * ch; l = CR[j][x > 0 ? x - 1 : 0] - CR[j][x]; if (f < 1) { r = m_min(0.9, ch * 1.2); if (CR[j][x] < CY[j] - a * 0.3) { c0 += (246 - c0) * r; c1 += (252 - c1) * r; c2 += (255 - c2) * r; } else { r *= 0.42; c0 += (l0 - c0) * r; c1 += (l1 - c1) * r; c2 += (l2 - c2) * r; } } else if (f < 1.5 + a) { r = m_min(0.86, ch) * (1 - 0.8 * (f - 1) / (a + 1)) * (CR[j][x] < CY[j] ? 1 : 0.5); c0 += (dkc[0] - c0) * r; c1 += (dkc[1] - c1) * r; c2 += (dkc[2] - c2) * r; } } }
      if (sl > 0.02) { f = FLO[(y - 38) * 160 + ((x + m_floor(T * 0.8)) % 160)]; a = 1.02 - 0.66 * sl; if (f > a) { r = f < a + 0.1 ? 0.6 : 0.88; so = f < a + 0.12 ? 0.8 : 1; c0 += (S.icc[0] * so - c0) * r; c1 += (S.icc[1] * so - c1) * r; c2 += (S.icc[2] * so - c2) * r; } }
      if (ic > 0.02) { f = ic * 1.12 - FRZ[(y - 38) * W + x]; if (f > 0) { r = 0.9; so = f < 0.04 && ic < 0.97 ? 1.08 : (x * 0.5 + y * 2.3 + 3 * torn(x * 0.3 + y)) % 19 < 5 ? 0.9 : 1; a = FLO[(y - 38) * 160 + x]; if (a < 0.13) so *= 0.86; c0 += (m_min(255, S.icc[0] * so) - c0) * r; c1 += (m_min(255, S.icc[1] * so) - c1) * r; c2 += (m_min(255, S.icc[2] * m_min(1.05, so * 1.04)) - c2) * r; } }
      if (fg > 0.02) { a = fg * m_max(0.12, 0.92 - near * 0.95); c0 += (fogc[0] - c0) * a; c1 += (fogc[1] - c1) * a; c2 += (fogc[2] - c2) * a; }
      fb[o] = c0; fb[o + 1] = c1; fb[o + 2] = c2; } } }
function wpx(S, x, y, c, a) { x = m_floor(x); y = m_floor(y); if (x < 0 || y < 40 || x > 127 || y > 63 || B[pI(x, y)] !== S.M.wat) return; blend((y * W + x) * 3, c, a > 1 ? 1 : a); }
function WATX(S, T, dc, hi, w1, w2) { /* path of light, wake, foam at the walls */
  var y, x, w, a = S.dsc[4] * (w1 * 0.85 + w2 * 0.62 + 0.3 * (1 - w1 - w2)) * (1 - 0.6 * S.ice), n, u, cx = DX0 + (1 - w1) * 3, p = S.bp_, z = S.BZ, i;
  if (a > 0.03) for (y = 41; y < 64; y++) { n = (y - 40) / 24; w = 1.5 + n * 7 + (0.6 + n * 2) * m_sin(y * 2.3 + T * 1.6); u = cx + n * 3 + 1.3 * n * m_sin(y * 1.9 - T); if (m_sin(y * 1.7 + T * 0.6) < -0.62) continue; for (x = -w; x <= w; x++) wpx(S, u + x, y, dc, a * (m_abs(x) < w * 0.5 ? 1 : 0.5)); }
  if (p > 0.05 && p < 1 && S.bv > 0.01) { a = m_min(1, S.bv * 20) * (1 - 0.6 * S.W[7]); for (i = 0; i < 26 * z; i++) { wpx(S, S.BX - 18 * z - i, S.BY + (i * 0.02 - 0.2) * z - i * 0.1, WHT, a * 0.7 * (1 - i / (26 * z)) * (hsh(m_floor(i + T * 9)) > 0.35 ? 1 : 0.3)); wpx(S, S.BX - 12 * z - i * 1.2, S.BY + 1 + i * 0.12, hi, a * 0.6 * (1 - i / (26 * z))); } for (i = -16; i < 17; i++) wpx(S, S.BX + i * z, S.BY + 1, WHT, a * (i > 6 ? 0.85 : 0.3)); }
  if (S.brk > 0.05) for (i = 0; i < 4; i++) { u = (T * 0.33 + i * 0.25) % 1; for (x = 0; x < 9; x++) wpx(S, S.BX - 24 * z - 26 * u + x + i, 47 + i * 4 + u * 5, hi, S.brk * 0.5 * m_sin(PI * u)); }
  for (x = 0; x < W; x++) wpx(S, x, m_round(WT[x]), hi, x > 37 && x < 73 ? 0 : 0.3 + 0.3 * S.chp); }
function gpx(x, y, c, a) { x = m_floor(x); y = m_floor(y); if (x < 0 || y < 0 || x > 127 || y > 63) return; if (GND[B[pI(x, y)]] === 1) blend((y * W + x) * 3, c, a); }
function PUDDLES(S, sky, u, T, ice) { /* wet paving: mirrors with ragged ends */ var x, y, o, sy, c, q; for (y = 45; y < 64; y++) for (x = 0; x < 34; x++) { q = 0.5 + 0.27 * m_sin(x * 0.31 + y * 0.8) + 0.25 * m_sin(x * 0.13 - y * 1.5 + 2); if (GND[B[pI(x, y)]] !== 1 || q > 0.15 + 0.55 * u) continue; o = (y * W + x) * 3; sy = m_round(2 * baseY(x) - y); c = (m_max(0, sy) * W + clamp(m_round(x + m_sin(y * 2 + T)), 0, 127)) * 3; blend(o, ice > 0.3 && q > 0.3 ? ICE : [fb[c] * 0.6 + sky[0] * 0.4, fb[c + 1] * 0.6 + sky[1] * 0.4, fb[c + 2] * 0.6 + sky[2] * 0.4], m_min(0.7, u)); } }

function POST(k, S, M) {
  var Q = S.W, P = S.P, G = S.G, w3 = k.w3, T = S.T, dt = k.dt, a, u, c, q, dk = 1 - w3[0], wn = w3[2], w1 = w3[1], off = W3.strip, dc, hc, sky, x, hi = C(dk > 0.5 ? '#c4dcf4' : '#ffffff'), fc = null; EDGE = EDGE_; if (!SKYM) TABLES(M);
  dc = MIX3(function (i, h) { return h === 1 ? mix(SC[WXN[i]][1].g, '#ffffff', 0.3) : h === 2 ? mix(SC[WXN[i]][2].g, '#fffbe8', i === 7 ? 0.3 : 0.8) : C('#fffdee'); }, S, w3); hc = SCOL('g', S, w3); sky = SCOL('s', S, w3);
  a = (Q[0] + Q[6] * 0.75 + Q[5] * 0.8 + Q[11] * 0.4) * smooth01(wn, 0.5, 1); if (a > 0.03) STARS(S, a);
  if (w1 > 0.02) L_LOW(hc, w1 * (0.4 + 0.3 * S.dsc[4]), DX0, 36, 58, 24); if (wn > 0.02) L_LOW(hc, wn * (0.42 * (1 - S.dsc[4]) + 0.2), 56, 38, 60, 18);
  S_DAY = w3[0]; FRONT(S, w3, T); if (S.dsc[1] < 50 && S.dsc[1] > -8 && !S.sfr.on) L_DISC(S.dsc[0], S.dsc[1], 4.3 + 1.2 * w1, dc, hc, S.dsc[2]); if (S.dsc[3] < 50 && S.dsc[3] > -8) L_DISC(S.mx_, S.dsc[3], 4.2, dc, hc, S.dsc[2]);
  c = MIX3(function (i, h) { return h === 0 ? [250, 252, 255] : mix('#ffffff', SC[WXN[i]][h].s, h === 1 ? 0.36 : 0.42); }, S, w3); q = [c[0] * 0.86, c[1] * 0.9, c[2] * 0.98]; S.icc = [c[0] * (G[10] > G[3] ? 0.92 : 0.9), c[1] * 0.94, c[2] * 0.98]; u = smooth01(S.sno, 0.1, 0.95); if (u > 0.01) { L_SNOWG(c, q, u); L_CAP(c, u); } GABLES(S, dt, c, q, hi);
  a = Q[7] * 0.76 * (0.84 + 0.16 * m_sin(T * 0.26 + 1)); c = PCOL('sk1', S, w3); SAILS(S, mix(PCOL('slc', S, w3), c, a), mix(PCOL('slk', S, w3), c, a), mix(PCOL('gold', S, w3), c, a));
  if (Q[6] > 0.02) L_SHADE(S, Q[6] * (0.34 * w3[0] + 0.16 * w1 + 0.22 * wn)); if (P[1] > 0.02) L_SWEEP(S, hc, P[1] * (0.34 * w3[0] + 0.26 * w1 + 0.2 * wn));
  a = Q[0] + Q[5] + Q[6] * 0.9 + Q[3] * 0.4 + Q[9] * 0.4 + Q[1] * 0.2; u = a * (w1 * 0.55 + wn * 0.32 + w3[0] * 0.1) + Q[11] * (0.2 + 0.26 * w1); if (u > 0.02) L_RIM(dc, m_min(0.8, u));
  if (!off) FLASH(S, M, dt, Q, w1); RAINBOW(S, w3, dt); a = (Q[0] + Q[5] + Q[6] * 0.7 + Q[9] * 0.5) * (1 - wn) * (1 - 0.6 * w1); if (a > 0.05) GLINT(S, M, a);
  c = MIX3(function (i, h) { return h ? mix(SC[WXN[i]][h].g, SC[WXN[i]][h].b, 0.4) : i === 0 || i === 1 || i === 3 || i === 5 || i === 7 || i === 11 ? mix(SC[WXN[i]][0].b, SC[WXN[i]][0].k, 0.1) : mix(SC[WXN[i]][0].g, SC[WXN[i]][0].b, 0.35); }, S, w3); SMOKE(S, 18.5, 20, 13, c, 0.75 * (1 - 0.7 * P[11] - 0.35 * P[5] - 0.75 * P[4]), 0, 1.94); SMOKE(S, 119.5, S.hy - 19, 15, mix(c, '#ffffff', 0.35 * w3[0]), 0.42 * (1 - P[4]), 2, 3.4);
  if (Q[7] > 0.02) { fc = PCOL('sk1', S, w3); L_FOG(fc, Q[7], T, S, M); x = S.dsc[1] < 50 ? S.dsc[1] : S.dsc[3]; L_PATCH(w1 > 0.5 ? DX0 : SX0, x, dc, Q[7] * (w3[0] * 0.75 + w1 * 0.55 + wn * 0.3)); }
  LAMPS(k, S, M, dk); u = G[2] * 0.7 + G[8] + 0.5 * G[10] + 0.3 * G[9] + 0.7 * G[4]; if (u > 0.05) PUDDLES(S, sky, u, T, G[10]);
  c = [m_min(255, sky[0] * 0.7 + 76), m_min(255, sky[1] * 0.7 + 76), m_min(255, sky[2] * 0.7 + 76)]; CANAL(S, M, PCOL('wat', S, w3), c, SCOL('k', S, w3), T, fc || c); WATX(S, T, dc, c, w1, wn);
  FALL(k, S, M, dk, hi);
}
function wetp(x, y) { x = m_floor(x); y = m_floor(y); return x < 0 || y < 0 || x > 127 || y > 63 || !DRY[y * W + x]; }
function floorAt(x, d) { x = clamp(m_floor(x), 0, 127); d = m_floor(d); return d < 1 ? (x > 100 && x < 124 ? 44 : x < 38 || x > 75 ? TOPY[x] : 38) : x < 20 ? 50 + (x & 7) : d < 2 ? m_max(44, WT[x] + 2) : 58 + (x & 3); }
/* rain leaves the gutters between the houses in thin broken streams, and the quays pour into the canal */
var SPT = [[13, 33, 48], [22, 36, 45], [106, 28, 47], [95, 30, 45], [87, 32, 44]], QSP = [[22, 1], [28, 1], [34, 1], [79, -1], [92, -1], [96, -1]];
function F_GUT(S, dt, a, hi) { var s, n, y, x, u, T = S.T, y1, y0; for (n = 0; n < 5; n++) { s = SPT[n]; for (y = s[1]; y < s[2]; y++) { u = ((y - T * 44 + n * 7) % 12 + 12) % 12; if (u > 8 * a + 1) continue; x = s[0] + (n === 2 ? -1 : 0) - (n === 2 ? m_round(m_min(3, m_sqrt((y - s[1]) / 3))) : 0); pd2(x, y, 3.3, hi, 0.88); if (u < 4 && n === 2) pd2(x - 1, y, 3.3, hi, 0.6); } if (rU() < dt * 8 * a) S.sp2.push({ x: s[0] - (n === 2 ? 4 : 0), y: s[2] - 1, vx: rR(-12, 12), vy: rR(-22, -8), t: E7 }); }
  for (n = 0; n < 6; n++) { s = QSP[n]; y0 = m_round(edgeY(s[0])); y1 = m_round(WT[clamp(s[0] + 2 * s[1], 0, 127)]) + 2; for (y = y0; y < y1; y++) for (x = 0; x < 3; x++) { u = ((y - T * 30 + x * 3 + n * 5) % 9 + 9) % 9; if (u < 7 * a) pd2(s[0] + x + (s[1] > 0 ? m_round((y - y0) * 0.6) : 0), y, 3.3, WHT, 0.8 - 0.12 * x); } if (rU() < dt * 9 * a) S.sp2.push({ x: s[0] + 1 + 2 * s[1], y: y1, vx: rR(-10, 10), vy: rR(-16, -5), t: E7 }); } }
var ICX = [[36, 41], [40, 41], [44, 41], [68, 41], [71, 41], [102, 45], [107, 45], [112, 45], [117, 45], [122, 45], [96, 29], [99, 29], [104, 29], [88, 31], [93, 31], [14, 31], [19, 31], [3, 30], [9, 30], [109, 25], [114, 25], [120, 25], [125, 25]];
function F_ICE(S, a, hi) { var i, j, q, u, p; for (i = 0; i < ICX.length; i++) { p = ICX[i]; if (S.bo_ > 0.01 && p[0] > 50 && p[0] < 72) continue; q = m_round(a * (1.4 + 2.4 * hsh(i * 3.3))); u = i > 4 && i < 10 ? S.hy - 57 : 0; for (j = 0; j < q; j++) pd2(p[0], p[1] + j + u, 99, j < q - 1 ? '#f4faff' : '#c8e0ff', 0.9); if (S.P[10] < 0.3) continue; u = (S.T * 0.7 + i * 0.37) % 1; if (u < 0.5) pd2(p[0], p[1] + q + u * u * 40, 99, hi, 0.8); } }
function F_STORM(S, a) { /* waves burst against quay, bridge foot and houseboat */ var L = [[24, 56, 0, 5.1, 0.25, [2, 5, 4, 9, 13, 8, 15, 10, 6]], [67, 46, 2.4, 6.7, 0.05, [3, 7, 5, 10, 8, 4, 2]], [94, 57, 3.7, 5.9, -0.2, [2, 6, 11, 8, 13, 7, 4]]], i, p, u, e; for (i = 0; i < 3; i++) { p = L[i]; u = (S.T + p[2]) % p[3]; e = smooth01(u, 0, 0.45) * (1 - smooth01(u, 0.7, 1.7)); PLUME(p[0], p[1], p[5], e * a, 0.9, p[4]); } }
function F_PETAL(S, dt) { /* petals torn from the tubs sail over the canal */
  var a = m_max(S.P[5], 0.7 * S.P[4]), i, q, y, r; if (a > 0.1 && S.fr > 0.8 && rU() < dt * (1.4 + 3.4 * GU(S, 20)) * a && S.lf2.length < 14) { r = rU() < 0.6; S.lf2.push({ x: r ? rR(23, 28) : rR(0, 4), y: r ? 47 : 44, t: E7, s: rR(0.85, 1.35), c: m_floor(rU() * 3) }); }
  for (i = S.lf2.length - 1; i >= 0; i--) { q = S.lf2[i]; q.t += dt; q.x += dt * 26 * q.s * (0.75 + 0.35 * m_sin(q.t * 1.3)); y = q.y - 12 * smooth01(q.t, 0, 1.6) + 5 * m_sin(q.t * 1.5 * q.s); if (q.x > 130) { S.lf2.splice(i, 1); continue; } a = m_sin(q.t * 4) > 0; pd2(q.x, y, 99, ['#f8485c', '#ffd040', '#ff8cb4'][q.c], 1); pd2(q.x + 1, y - (a ? 1 : 0), 99, ['#c43450', '#f0a830', '#e06898'][q.c], 1); } }
function FALL(k, S, M, dk, hi) {
  var P = S.P, G = S.G, dt = k.dt, am, sl = P[4] * 0.8 + P[10] * 0.25 + 0.06, shc = C(dk > 0.5 ? '#0c1c34' : '#3c5c84'), len = 3.05 + 3.9 * P[8] + P[4], u;
  F_SPL(S, dt, hi); if (W3.strip) return; am = P[2] * 0.5 + P[8] + P[4] * 0.85 + P[10] * 0.24; S.rnf = am >= 0.01 ? 3 : m_max(0, S.rnf - dt); if (S.rnf > 0) F_RAIN(k, S, sl, am, len, hi, shc); F_RING(S, dt, hi);
  am = P[3] + P[10] * 0.3; S.snf = am >= 0.01 ? 18 : m_max(0, S.snf - dt); if (S.snf > 0) F_SNOW(k, S, am);
  S.hlf = P[9] > 0.001 ? 4 : m_max(0, S.hlf - dt); if (S.hlf > 0) HAIL(S, dt, dk, hi); if (G[9] > 0.01) H_LIE(S);
  if (P[8] + P[2] > 0.05) F_GUT(S, dt, m_min(1, P[8] + 0.3 * P[2]), hi); if (P[4] > 0.1) F_STORM(S, P[4]); F_PETAL(S, dt); u = m_max(G[10], 0.8 * G[3]); if (u > 0.1) F_ICE(S, u, hi);
}
function H_LIE(S) { /* hail gathers on paving, bridge deck, houseboat and gable steps */ var i, r, x, y, u = S.G[9], c1 = C('#ffffff'), c2 = C('#b0c0ea'); for (i = 0; i < 120; i++) { r = S.hp[i]; if (r[2] > u) continue; x = m_floor(r[0]); if (i % 3 === 0) { x = x % 34; y = m_round(baseY(x) + 1 + r[1] * (m_min(62, edgeY(x)) - baseY(x) - 2)); if (GND[B[pI(x, y)]] !== 1) continue; } else if (i % 3 === 1) { x = 34 + x % 42; if (S.bo_ > 0.02 && x > 47 && x < 67) continue; y = 37; } else if (x > 100 && x < 124) y = S.hy - 14; else { y = TOPY[x] - 1; if (x > 37 && x < 76) continue; } pd2(x, y, 99, c1, 1); pd2(x + 1, y, 99, c2, 1); } }
/* ---- shared tools of the paper worlds ---- */
var S_DAY = 1;
var OV0 = [-14, -14, -14, -14, -14, 0.6], OVP = [new Float64Array(6), new Float64Array(6)], RBC = RB.map(function (c) { return C(c); });
function ap(v, t, d) { return v < t ? m_min(t, v + d) : m_max(t, v - d); }
function hour(S, w3) { var h = S.H; return S.H = w3[2] > (h === 2 ? 0.35 : 0.45) ? 2 : w3[0] > (h === 0 ? 0.4 : 0.6) ? 0 : 1; }
function blend(o, c, a) { fb[o] += (c[0] - fb[o]) * a; fb[o + 1] += (c[1] - fb[o + 1]) * a; fb[o + 2] += (c[2] - fb[o + 2]) * a; }
function MIX3(f, S, w3) { var i, h, r = [0.1, 0.1, 0.1], c, s = 1e-7, w; for (i = 0; i < 12; i++) if (S.W[i] > 0.02) for (h = 0; h < 3; h++) { w = S.W[i] * w3[h]; if (w < 0.01) continue; c = f(i, h); r[0] += c[0] * w; r[1] += c[1] * w; r[2] += c[2] * w; s += w; } return [r[0] / s, r[1] / s, r[2] / s]; }
function SCOL(k, S, w3) { return MIX3(function (i, h) { return C(SC[WXN[i]][h][k]); }, S, w3); }
function PCOL(nm, S, w3) { return MIX3(function (i, h) { return C(pal[WXN[i]][nm][h]); }, S, w3); }
function SKYB(S, M) { if (S.W[0] + S.W[5] + S.W[6] + S.W[7] + S.W[11] < 0.01) return; var x, y, T = S.T, i, a, b, c, s3 = M.sk3, m0 = M.sk0, m1 = M.sk1, m2 = M.sk2;
  for (x = 0; x < W; x++) { a = m_round(12 + x * 0.05 + 2.6 * m_sin(x * 0.034 + T * 0.05) + 0.8 * torn(x * 0.16 + T * 0.25)); b = m_round(23 - x * 0.035 + 2.4 * m_sin(x * 0.041 - T * 0.04 + 2) + 0.8 * torn(x * 0.19 + 60 - T * 0.2)); c = m_round(33 + 1.8 * m_sin(x * 0.05 + T * 0.03 + 4) + 0.7 * torn(x * 0.22 + 120)); for (y = a; y < 47; y++) { i = pI(x, y); if (B[i] === s3) B[i] = y < b ? m2 : y < c ? m1 : m0; } } }
function TEAR(x0, by, L, sd, m, g) { /* one torn sheet of paper: steps of [width, height] over an uneven base */ var i, j, x = 0, h = 0, t, b; for (i = 0; i < L.length; i++) for (j = 0; j < L[i][0]; j++, x++) { t = L[i][1]; h = x ? h + clamp(t - h, -g, g) : t; b = by - m_floor(hsh(m_floor(x / 4) * 5.1 + sd) * 1.8); t = m_round(h + (hsh(m_floor(x / 2) * 3.7 + sd) > 0.6 ? 1 : 0)); if (t > 0) zr(x0 + x, by - t, 1, m_max(1, b - by + t), m); } }
function OVER(S, T, M) { var l, i, j, w, a, x, y, b, v, m, d, u, hi; for (l = 0; l < 2; l++) { a = OVP[l]; for (j = 0; j < 6; j++) a[j] = 0; for (i = 0; i < 12; i++) { w = OVC[i] ? OVC[i][l] : OV0; for (j = 0; j < 6; j++) a[j] += S.W[i] * w[j]; } hi = m_max(a[0], a[1], a[2], a[3], a[4]); if (hi < -6) continue; m = l ? M.ov1 : M.ov2; d = DD[m]; for (x = 0; x < W; x++) { v = x + T * (l ? 1.6 : 1) + l * 70; j = x >> 5; u = (x - j * 32) / 32; u = u * u * (3 - 2 * u); b = m_round(a[j] + (a[j + 1] - a[j]) * u + a[5] * (torn(v * 0.42) + 0.5 * torn(v * 0.17 + 40))); if (b > 45) b = 45; for (y = 0; y < b; y++) { i = pI(x, y); if (DD[B[i]] <= d) B[i] = m; } } } }
function L_SHADE(S, a) { /* cloud shadows sail over river, green and rides */ var x, y, o, q; for (x = 0; x < 760; x++) SHT[x] = 1 - a * (1 - smooth01(m_sin((x / 5 - 10 - S.T * 9) * TAU / 104), -0.25, 0.3)); for (y = 10; y < 64; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { if (DD[B[pI(x, y)]] < 0.95) continue; q = SHT[5 * x + 60 - 2 * (y - 40)]; fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= q * 0.7 + 0.3; } }
function L_LOW(c, a, x0, y0, rx, ry) { var x, y, u, o; for (y = 4; y < 47; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { if (DD[B[pI(x, y)]] > 0.3) continue; u = 1 - m_sqrt((x - x0) * (x - x0) / (rx * rx) + (y - y0) * (y - y0) / (ry * ry)); if (u > 0) blend(o, c, a * m_min(1, u * 1.4)); } }
function L_DISC(cx, cy, R, c, h, a) { var x, y, d, o, q; cx = m_round(cx); cy = m_round(cy); if (a < 0.02) return; for (y = m_max(0, cy - 10); y <= cy + 10 && y < 48; y++) for (x = m_max(0, cx - 10); x <= m_min(127, cx + 10); x++) { d = m_sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)); if (d > R + 3 || !SKYM[B[pI(x, y)]]) continue; o = (y * W + x) * 3; if (d <= R + 0.3) blend(o, c, a); else if (d <= R + 1.8) blend(o, h, a * 0.7); else { q = 1 - 0.1 * a * S_DAY; fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= q * 0.6 + 0.4; } } }
function L_PATCH(cx, cy, c, a) { var x, y, u; for (y = 0; y < 46; y++) for (x = m_ceil(cx - 26); x < cx + 26; x++) { u = 1 - ((x - cx) * (x - cx) + (y - cy) * (y - cy) * 1.6) / 640; if (u > 0 && SKYM[B[pI(x, y)]]) blend((y * W + x) * 3, c, a * u * u); } }
function L_BOW(v) { var x, y, u; for (y = 3; y < 47; y++) for (x = 44; x < 128; x++) { u = m_sqrt((x - 98) * (x - 98) + (y - 60) * (y - 60)) - 45; if (u >= 0 && u < 7.5) pd2(x, y, 1.35, RBC[m_floor(u / 1.25)], v * 0.6); } }
function RAINBOW(S, w3, dt) { var P = S.P, q, wi = S.wi, ok = wi === 0 || wi === 6; if (WET[WXN[wi]]) { if (P[wi] > 0.5) S.wet = true; } else if (S.wet && P[2] + P[8] + P[9] + P[10] < 0.15) { S.wet = false; if (w3[0] > 0.8 && ok && S.rbt < 0) S.rbt = 0; } if (S.rbt >= 0) { S.rbt += dt; q = !ok || w3[0] < 0.7; if (q) S.rbv = m_max(0, S.rbv - dt * 0.2); else S.rbv = m_min(S.rbv + dt * 0.18, smooth01(S.rbt, 0, 6) * (1 - smooth01(S.rbt, 80, 90))); if (S.rbt > 91 || q && S.rbv <= 0) { S.rbt = -1; S.rbv = 0; } else L_BOW(S.rbv); } }
function F_RING(S, dt, hi) { var i, a, u, q; for (i = S.rg.length - 1; i >= 0; i--) { q = S.rg[i]; q[2] += dt; if (q[2] > 0.45) { S.rg.splice(i, 1); continue; } a = 1 - q[2] / 0.45; u = 1 + m_round(q[2] * 5); y = q[1] - 1 - (q[2] < 0.25 && q[1] < 58 ? 1 : 0); pd2(q[0] - u, y, 99, hi, a * 0.7); pd2(q[0] + u, y, 99, hi, a * 0.7); } var y; }
function F_SNOW(k, S, am) { var P = S.P, dt = k.dt, i, r, x, q, T = S.T; for (i = 0; i < 60; i++) { r = S.fk2[i]; if (!r.on && r.y > 0 && am < 0.01) continue; r.y += dt * (4 + r.d * 5) * (1 + P[10] * 1.6); r.x += dt * (k.wf * 9 + P[10] * 4); if (r.y > floorAt(r.x, r.d * 2)) { r.y = -3 - rU() * 6; r.x = rR(-10, 128); r.on = rU() < am; } if (!r.on) continue; x = r.x + m_sin(T * 0.8 + r.ph) * 2.2; if (!wetp(x, r.y) || !wetp(x + 1, r.y + 1)) continue; q = r.d > 0.5; pd2(x, r.y, q ? 99 : 2.99, '#ffffff', 0.95); if (q) { pd2(x + 1, r.y, 99, '#ffffff', 0.95); pd2(x, r.y + 1, 99, '#f0f4ff', 0.9); pd2(x + 1, r.y + 1, 99, '#d8e2f8', 0.9); } } }
function F_SPL(S, dt, hi) { var i, q; for (i = S.sp2.length - 1; i >= 0; i--) { q = S.sp2[i]; q.t += dt; q.vy += 70 * dt; q.x += q.vx * dt; q.y += q.vy * dt; if (q.t > 1.3 || q.y > (q.g || 57)) { S.sp2.splice(i, 1); continue; } pd2(q.x, q.y, 99, q.c || hi, 1 - q.t * 0.6); if (q.c) pd2(q.x + 1, q.y, 99, q.c, 0.9 - q.t * 0.6); } }
function STARS(S, a) { var i, r = rng(47), x, y, b; for (i = 0; i < 84; i++) { x = m_floor(r() * W); y = m_floor(r() * 38); b = r(); if (inZone(x, y) && b < 0.55) continue; if (m_abs(x - SX0) < 8 && m_abs(y - SY0) < 8) continue; if (!SKYM[B[pI(x, y)]]) continue; blend((y * W + x) * 3, STC, a * (0.4 + 0.5 * b) * (0.8 + 0.2 * m_sin(S.T * 0.7 + b * 40))); if (b > 0.93 && !inZone(x, y) && x < 126 && SKYM[B[pI(x + 1, y)]]) blend((y * W + x + 1) * 3, STC, a * 0.5); } }
function L_SWEEP(S, c, a) { var x, y, o, u, cx = ((S.T * 7 + 62) % 190) - 32; for (y = 6; y < 64; y++) for (x = m_max(0, m_ceil(cx - 25)), o = (y * W + x) * 3; x < m_min(W, cx + 25); x++, o += 3) { u = (x - cx + (y - 36) * 0.35) / 24; u = 1 - u * u; if (u <= 0 || DD[B[pI(x, y)]] < 0.95) continue; blend(o, c, a * u); } }
function F_RAIN(k, S, sl, am, len, hi, shc) { var ln, P = S.P, dt = k.dt, i, j, r, x, y, D, g;
  for (i = 0; i < 110; i++) { r = S.rn[i]; if (!r.on && r.y > 0 && am < 0.01) continue; r.y += dt * (62 + 34 * P[8] + 24 * P[4]) * r.s; r.x += dt * sl * 70; g = r.d ? floorAt(r.x, r.d - 1) : 62; if (r.y > g) { if (r.on && r.d && r.y > 4 && rU() < 0.8) S.rg.push([r.x + E7, m_min(62, g), 0]); r.y = -6 - rU() * 10; r.x = rR(-30 * sl - 6, 130); r.on = rU() < am; } if (!r.on) continue; D = r.d ? 99 : 2.6; ln = m_floor(len + (i * 7 % 10) / 10); for (j = 0; j < ln; j++) { x = r.x - sl * j; y = r.y - j; if (!wetp(x, y) || y < 18 && x < 62 && i % 2) continue; pd2(x + 1, y, D, shc, 0.16); pd2(x, y, D, hi, (r.d ? 0.72 : 0.4) * (j > ln - 3 ? 0.55 : 1)); } } }
function HAIL(S, dt, dk, hi) {
  var i, r, x, y, c1 = '#ffffff', c2 = dk > 0.5 ? '#a8bce8' : '#b4c4ec', am = S.P[9], g; for (i = 0; i < 24; i++) { r = S.hs[i]; if (!r.on) { r.w -= dt; if (r.w <= 0) { r.w = rR(0.1, 0.9); if (rU() < am) { r.on = true; r.b = 0; r.x = i % 3 ? rR(2, 126) : rR(62, 108); r.y = -4; r.v = 78; r.vx = rR(-2, 5); } } continue; }
    r.y += r.v * dt; r.x += r.vx * dt; if (r.b) r.v += 150 * dt; if (r.x < 0 || r.x > 127) { r.on = false; continue; } g = floorAt(r.x, i % 2 ? 1 : 0) - 1;
    if (r.y >= g && r.v > 0) { if (r.b > 2 || g > 55 || r.y > g + 6 && r.b) { r.on = false; continue; } r.b++; r.v = r.b === 1 ? -44 : -26; r.vx = rR(-16, 16); r.y = g; }
    x = r.x; y = r.y; if (!wetp(x, y) || !wetp(x + 1, y + 1)) continue; if (r.v > 60) pd2(x, y - 2, 99, hi, 0.4); pd2(x, y, 99, c1, 1); pd2(x + 1, y, 99, c1, 1); pd2(x, y + 1, 99, c1, 1); pd2(x + 1, y + 1, 99, c2, 1); }
}

