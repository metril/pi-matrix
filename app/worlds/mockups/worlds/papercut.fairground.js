/* Fairground: a small travelling fair of layered paper on a green in a bend of a river. Nobody is about: the machines themselves are the cast.
   Fixed: helter-skelter x 0-11, carousel x 12-46 with five carved horses (its roof turns too), popcorn cart x 48-59, lamp mast x 62, big wheel (hub 91,21, eight gondolas, cropped by the top edge),
   and one wooden coaster that loops round it all: the chain lift climbs behind the wheel, the train turns at the crest at the right edge, dives towards us, hops along the river bank and
   comes back behind the cart. River across the front right, hills and a village in the gap. Sun and moon stand in the gap between carousel and wheel. */
var E7 = 1e-7, WX = 91, WY = 21, WR = 25, CX = 29, CR = 11.5, GL = 55, SUNX = 54, SUNY = 23, NG = 8, STEP = TAU / 8, NH = 5, HST = TAU / 5;
/* s sky, g light, b far paper, k darkest, m green, r river, o overcast [near, far], c1-c5 cloud */
var SC = {
  clear: [{ s: '#ffd0d4', g: '#fffbe4', b: '#e4a4c8', k: '#5c3078', m: '#84d49c', r: '#78d0e4' }, { s: '#ec6c74', g: '#ffe89c', b: '#b04c7c', k: '#38184c', m: '#6c7c74', r: '#d86c80' }, { s: '#5830a0', g: '#ffc8ec', b: '#4c2c88', k: '#180838', m: '#2c4c70', r: '#3c2c80' }],
  partly: [{ s: '#84c4fc', g: '#ffffff', b: '#a4b0ec', k: '#34447c', m: '#94dc7c', r: '#5cb4f0', c1: '#ffffff', c2: '#c0d0f4', c3: '#e4ecff' }, { s: '#6c98cc', g: '#ffe4b0', b: '#6c70a8', k: '#1c2450', m: '#5c8080', r: '#6c94c0', c1: '#ffb084', c2: '#c07c94', c3: '#ffd8a0' }, { s: '#2860b4', g: '#d0ecff', b: '#30509c', k: '#081440', m: '#24607c', r: '#2850a0', c1: '#6ca0dc', c2: '#4474b8', c3: '#94c4f0' }],
  windy: [{ s: '#a8f0d4', g: '#fffcb8', b: '#84c8d8', k: '#24586c', m: '#c0e46c', r: '#48c8c8', c1: '#ffffff', c2: '#a0dce0', c3: '#dcfcf0' }, { s: '#f4a830', g: '#fff4a0', b: '#c4703c', k: '#441c34', m: '#6c8c80', r: '#e4a044', c1: '#d86c3c', c2: '#a44848', c3: '#ffdc74' }, { s: '#94307c', g: '#ffd0d8', b: '#702870', k: '#200828', m: '#4c4468', r: '#6c2c74', c1: '#c45c94', c2: '#8c3c80', c3: '#e88cac' }],
  cloudy: [{ s: '#f0e8f0', g: '#ffffff', b: '#c0b4d0', k: '#5c5478', m: '#98c09c', r: '#b4c0d8', o: ['#c4bcd0', '#dad4e2'] }, { s: '#ffe0a4', g: '#fff4cc', b: '#9c7c98', k: '#30244c', m: '#6c7c78', r: '#c0a89c', o: ['#74648c', '#9484a4'] }, { s: '#8478c0', g: '#dcd4ff', b: '#584c94', k: '#141030', m: '#3c5074', r: '#5c549c', o: ['#342c60', '#4c4480'] }],
  fog: [{ s: '#f6ecea', g: '#ffffff', b: '#e0d0dc', k: '#7c6c8c', m: '#b4d4b8', r: '#dce4e8' }, { s: '#f0c08c', g: '#fff0cc', b: '#d49c84', k: '#5c3850', m: '#b09c84', r: '#ecc09c' }, { s: '#78689c', g: '#ffd8b8', b: '#6c5c94', k: '#1c1434', m: '#58607c', r: '#746898' }],
  rain: [{ s: '#ccd8fc', g: '#f4f8ff', b: '#94a0dc', k: '#34407c', m: '#68b498', r: '#7c94d8', o: ['#8894d0', '#a8b4e8'] }, { s: '#94b8f0', g: '#e0ecff', b: '#5464a4', k: '#101844', m: '#40707c', r: '#5474b4', o: ['#34407c', '#5060a0'] }, { s: '#4478cc', g: '#bcd8ff', b: '#30509c', k: '#080c2c', m: '#285474', r: '#305498', o: ['#1c2c64', '#2c4484'] }],
  downpour: [{ s: '#b8e8ec', g: '#e4fcfc', b: '#6ca4b8', k: '#1c4c64', m: '#50a48c', r: '#5c98a8', o: ['#4c8498', '#74a8b8'] }, { s: '#8cd8c8', g: '#dcfff0', b: '#407c88', k: '#081c30', m: '#306c64', r: '#3c7884', o: ['#1c4454', '#346474'] }, { s: '#2ca0a0', g: '#a8f8f0', b: '#1c6474', k: '#04141c', m: '#185858', r: '#1c6470', o: ['#0c3440', '#18505c'] }],
  hail: [{ s: '#e4fcfc', g: '#ffffff', b: '#a0c8e8', k: '#34609c', m: '#88ccac', r: '#9cd4ec', o: ['#78a8d8', '#a4ccec'] }, { s: '#ffc4d4', g: '#fff0dc', b: '#8470ac', k: '#1c184c', m: '#5c7494', r: '#a890c0', o: ['#4c4c94', '#7470b0'] }, { s: '#80a0ec', g: '#e4f0ff', b: '#4c68b4', k: '#0c1440', m: '#34649c', r: '#4c70bc', o: ['#243878', '#3c5498'] }],
  sleet: [{ s: '#d8e8e0', g: '#f4fcf4', b: '#a4bcb8', k: '#405c64', m: '#88b09c', r: '#a0bcbc', o: ['#88a4a0', '#acc4bc'] }, { s: '#f0b4a8', g: '#ffe4d4', b: '#847c94', k: '#24283c', m: '#647c80', r: '#a08c9c', o: ['#4c6470', '#748c94'] }, { s: '#8cacb0', g: '#e0f4f0', b: '#4c6c74', k: '#0c1c28', m: '#3c5c64', r: '#587880', o: ['#28404c', '#405c68'] }],
  snow: [{ s: '#dcd8ff', g: '#ffffff', b: '#c4c4f8', k: '#50509c', m: '#b8dcdc', r: '#a8b8f0' }, { s: '#ac90dc', g: '#ffe0c4', b: '#9080c4', k: '#28205c', m: '#7c84b4', r: '#b094cc' }, { s: '#4c5cc4', g: '#d4dcff', b: '#5468c8', k: '#0c1048', m: '#4c70b4', r: '#4458b4' }],
  lightning: [{ s: '#eefcc4', g: '#fffff0', b: '#a8c0c4', k: '#3c307c', m: '#90cc94', r: '#b8dcc4', c1: '#8468cc', c2: '#5c44a4', c3: '#b09cec', c4: '#dcd0fc', c5: '#40307c' }, { s: '#ffb050', g: '#fff0a0', b: '#b46858', k: '#24102c', m: '#5c7484', r: '#e8a058', c1: '#a8589c', c2: '#784088', c3: '#ec84a0', c4: '#ffd4cc', c5: '#542c80' }, { s: '#a8489c', g: '#ffd4f4', b: '#64348c', k: '#140420', m: '#444878', r: '#7c3c8c', c1: '#583084', c2: '#3c1c60', c3: '#7c48a8', c4: '#c088dc', c5: '#240c40' }],
  storm: [{ s: '#ffcc94', g: '#fff4d8', b: '#8c8098', k: '#2c2c54', m: '#5c9080', r: '#7c84a0', o: ['#4c4c78', '#747098'] }, { s: '#ff8444', g: '#ffe088', b: '#6c4c60', k: '#100c1c', m: '#4c5858', r: '#74586c', o: ['#2c2440', '#54405c'] }, { s: '#c08cd0', g: '#fce4ff', b: '#4c3c6c', k: '#08040c', m: '#2c4860', r: '#54487c', o: ['#1c1434', '#34284c'] }] };
/* tables run clear, cloudy, rain, snow, storm, windy, partly, fog, downpour, hail, sleet, lightning; each day, dusk, night */
var GS = [[0.6, 0.95, 0.5], [0.3, 0.9, 0.6], [0.4, 0.9, 0.7], [0.4, 0.9, 0.5], [0.6, 0.95, 0.75], [0.5, 0.95, 0.6], [0.4, 0.95, 0.6], [0.35, 0.8, 0.45], [0.4, 0.85, 0.75], [0.5, 0.95, 0.7], [0.4, 0.85, 0.7], [0.5, 0.95, 0.75]];
/* speeds: wheel, carousel, and whether the train runs (0: it parks beside the river, in a downpour high on the lift, THOLD) */
var RUNW = [0.2, 0.17, 0.15, 0.13, 0, 0, 0.2, 0.15, 0, 0, 0.045, 0], RUNC = [0.42, 0.36, 0.4, 0.34, 0, 0.62, 0.42, 0.34, 0, 0.36, 0.3, 0.16], RUNT = [1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 1, 0], THOLD = 54,
  /* bulbs: wheel, carousel, cart and strings */
  BUW = [[0, 1, 1], [0, 1, 1], [1, 1, 1], [0, 1, 1], [0.8, 0.9, 1], [0, 1, 1], [0, 1, 1], [0.95, 1, 1], [0.6, 1, 1], [0, 1, 1], [0.3, 1, 1], [0, 0.5, 0.6]],
  BUC = [[0, 1, 1], [0, 1, 1], [0.95, 1, 1], [0.3, 1, 1], [0.9, 0.95, 1], [0, 1, 1], [0, 1, 1], [1, 1, 1], [0.95, 1, 1], [0.3, 1, 1], [0.7, 1, 1], [0.2, 0.7, 0.8]],
  BUS = [[0, 1, 1], [0.2, 1, 1], [0.9, 1, 1], [0.4, 1, 1], [0.95, 1, 1], [0, 1, 1], [0, 1, 1], [1, 1, 1], [1, 1, 1], [0.6, 1, 1], [0.8, 1, 1], [0.3, 0.8, 0.9]],
  WET = { rain: 1, downpour: 1, hail: 1, sleet: 1 }, RB = ['#a48cf0', '#64b0f0', '#6cd0a0', '#fce470', '#ffa858', '#f8687c'], BC = ['#ffdc64', '#ff78a8', '#70e8f4', '#ffa448', '#b090ff'].map(function (c) { return C(c); });

/* ---- papers: depth, colour, flags (n: no rim and no shadow, r: no rim) ---- */
var PAP = {
  nul: [0, '', 'r'], sk0: [0, '', 'n'], sk1: [0.02, '', 'n'], sk2: [0.04, '', 'n'], sk3: [0.06, '', 'n'], cl3: [0.46, '', 'n'], cl1: [0.55, '', 'n'], cl2: [0.62, '', 'n'], th1: [0.6, '', 'n'], th2: [0.6, '', 'n'], th3: [0.6, '', 'n'], th4: [0.6, '', 'n'], th5: [0.6, '', 'n'], ov2: [0.7, '', 'r'], ov1: [0.8, '', 'r'],
  b1: [1, '', ''], b2: [1.3, '', ''], rvf: [1.4, '', 'r'], mead: [1.5, '#b4e4a0', 'r'], vil: [1.7, '#fff0e0', 'r'], vil2: [1.72, '#ffd8c0', 'r'], vir: [1.8, '#e88498', 'n'], pop: [1.85, '#4cac90', 'r'], pop2: [1.86, '#70c898', 'r'],
  tb: [1.9, '#f4d4d4', 'n'], tbd: [1.9, '#d4b0d0', 'n'], trb: [1.95, '#f08c6c', 'n'], trl: [1.95, '#ffe8d0', 'n'],
  gr: [2.2, '#78cc88', 'r'], grl: [2.2, '#98dc98', 'r'], pth: [2.24, '#f8e4b8', 'r'], riv: [2.3, '', 'r'], shl: [2.35, '#d8f0b8', 'r'], tg1: [2.4, '#f08c5c', 'n'], tg2: [2.4, '#fff0dc', 'n'],
  hb1: [2.62, '#3c98e4', ''], hb2: [2.62, '#fff4e4', 'r'], hb3: [2.62, '#2c74c0', 'r'], hsl: [2.66, '#ffc040', ''], hsd: [2.66, '#e87848', 'n'], hrf: [2.7, '#9468dc', ''], hrd: [2.7, '#7048b8', 'r'], hdr: [2.64, '#503880', 'n'], gold: [2.72, '#ffe07c', 'n'],
  cun: [2.91, '#a03c78', 'r'], cnv: [2.96, '#f8d4b0', 'r'], cnw: [2.96, '#ecb09c', 'r'], dk1: [2.97, '#e4a484', 'r'], pob: [2.98, '#dcb45c', 'n'], dr1: [3.3, '#f07ca0', 'r'], dr2: [3.32, '#c8f0f8', 'r'], dr3: [3.33, '#ffd45c', 'r'], pof: [3.41, '#ffe07c', 'n'], eyk: [3.43, '#30203c', 'n'],
  dk2: [3.6, '#c8386c', ''], dk3: [3.6, '#ffd45c', 'r'], cvf: [3.7, '#fce4c0', 'r'], cvg: [3.7, '#e8b8a0', 'r'], rf1: [3.8, '#ec3c70', ''], rf2: [3.8, '#fff4e4', ''], rv1: [3.82, '#fcc848', ''], rv2: [3.83, '#c83468', ''], fin: [3.85, '#ffe07c', ''],
  spk: [3.05, '#f8a8c8', 'n'], rim: [3.1, '#f0588c', ''], rm2: [3.12, '#ffc4d8', 'r'], plt: [3.15, '#b0647c', ''], pl2: [3.16, '#f4c49c', ''], leg: [3.2, '#6474c4', 'r'], lg2: [3.21, '#94a4e4', 'r'], hub: [3.25, '#ffd45c', ''], hu2: [3.26, '#f05878', 'r'], hu3: [3.27, '#fff0b0', 'n'], hng: [3.45, '#8c5c94', 'n'], gba: [3.5, '#6c4484', 'r'],
  pst: [4, '#e8506c', 'r'], ps2: [4, '#fff4e4', 'r'], psf: [4, '#a04878', 'n'], fst: [4.1, '#584878', 'n'], fsb: [4.12, '#f4e0e8', 'n'], lmp: [4.14, '#483468', 'n'], lmg: [4.14, '#d8c8e8', 'n'],
  crt: [4.2, '#f0587c', ''], crl: [4.2, '#ff94a8', 'r'], cgl: [4.21, '#5c4c94', 'n'], cgk: [4.22, '#fff0b8', 'n'], cgs: [4.22, '#fff8ec', 'n'], cwh: [4.24, '#ffc840', ''], cwd: [4.25, '#a04870', 'n'], aw1: [4.26, '#2ca8b0', ''], aw2: [4.26, '#fff8ec', ''], aw3: [4.26, '#1c848c', 'r'], cpt: [4.23, '#ffc840', 'r'],
  tf: [4.3, '#fff0dc', 'r'], tfd: [4.3, '#d8b0bc', 'n'], tr1: [4.5, '#f0704c', 'r'], tr2: [4.5, '#ffe4c0', 'n'], tr3: [4.5, '#b84c68', 'n'], wtf: [4.56, '', 'n'],
  bln: [1.36, '#f04c5c', 'r'], blh: [1.36, '#ffb8b0', 'n'], bls: [1.36, '#fff4e8', 'n'] };
var CARC = ['#e83c5c', '#28a8a8', '#ffb838', '#8c60d8'], CART = { y: '#fff0b0', d: '#50386c', s: '#fff4e4', w: '#483c70', p: '#90a4d8', q: '#f4f8ff' };
/* gondolas: body, band */
var GCOL = [['#f0586c', '#ffc8c0'], ['#ffc040', '#fff4c0'], ['#38b8b4', '#b8f4e4'], ['#9468dc', '#dcc8ff'], ['#f88c48', '#ffe0b8'], ['#4c94ec', '#c4e4ff'], ['#74c45c', '#dcf8b0'], ['#f07cb4', '#ffd8ec']];
/* five carved horses: 1 coat, 2 mane and tail, 3 saddle, 5 bridle and girth, 4 eye */
var BEAST = [
  ['.........2.1.', '........22111', '.......221141', '2......211111', '22...51111.11', '.2113351111..', '.2111351111..', '..1111111.11.', '.11....11..1.', '11......1....'], /* leaping */
  ['.........11..', '........2111.', '.......221411', '.......221511', '.22...2211.1.', '221113351....', '2.111335111..', '..111111111..', '..11...1.11..', '..1....1..1..'], /* trotting, neck arched */
  ['..........1.1', '.........2111', '.........2141', '2.......22151', '22.....221111', '.21133511....', '.111335111...', '.111111111...', '.11..11..11..', '..11..1...1..'], /* head up */
  ['.............', '.........21..', '........22111', '22.....221141', '2211133551111', '2.111335111.1', '..1111111111.', '..11111111...', '.11.11..11...', '.1...1...11..'], /* galloping low */
  ['.........2.1.', '.......222111', '......2221141', '......2221111', '.22..22211.11', '2211335111...', '22113351111..', '2.111111111..', '..11.11.1.1..', '..1...1.1.1..']]; /* rearing, long mane */
var BCOL = [['#fff4e4', '#e84c5c', '#4c84dc', '#ffd45c'], ['#e8a068', '#fff0c8', '#38a898', '#e84c6c'], ['#7c70b4', '#e4d8ff', '#ffb83c', '#ffe89c'], ['#ffc85c', '#fff8ec', '#e4486c', '#5c60c4'], ['#a8dce8', '#4c8cd0', '#ff88a4', '#fff0b0']];
var mats = {}, pal = {}, gl = {}, DEP = {}, HUE = {}, GRE = /^(mead|gr|grl|shl|pop|pop2)$/;
/* the parts of the fair that its own lights fall on */
var FAIR = /^(h..|hsl|hsd|gold|cun|cnv|cnw|dk\d|pob|pof|dr\d|cvf|cvg|rf\d|rv1|rv2|fin|spk|rim|rm2|leg|lg2|hub|hu\d|plt|pl2|gba|hng|pst|ps2|psf|fst|fsb|bln|cr.|cg.|cw.|cpt|aw\d|x\d.|t\d|v\d|k\d.*|tf|tfd|tr\d|tg\d)$/;
(function () {
  var nm, h, q, i, f;
  for (i = 0; i < NH; i++) for (h = 0; h < 4; h++) PAP['x' + i + h] = [3.42, BCOL[i][h], 'n'];
  for (i = 0; i < NG; i++) { PAP['t' + i] = [3.5, GCOL[i][0], '']; PAP['v' + i] = [3.5, GCOL[i][1], 'r']; }
  /* the train has two sets of papers: b while it is behind the wheel, f in front */
  ['b', 'f'].forEach(function (s, n) { for (i = 0; i < 4; i++) PAP['k' + i + s] = [n ? 4.6 : 2.88, CARC[i], 'r']; for (nm in CART) PAP['k9' + nm + s] = [n ? 4.6 : 2.88, CART[nm], 'n']; });
  for (nm in PAP) { q = PAP[nm]; f = { g: q[0] < 0.1 ? 1 : q[0] < 0.9 ? 0.12 : 0 }; DEP[nm] = q[0]; HUE[nm] = q[1]; if (q[2]) f.nc = f.nr = 1; if (q[2] === 'n') f.ns = 1; mats[nm] = [q[0], '#ffffff', '#ffffff', '#ffffff', f]; }
  mats.b1[4].g = 0.3; mats.b2[4].g = 0.16; mats.riv[4].g = 0.1; mats.rvf[4].g = 0.4;
  WXN.forEach(function (wx, n) {
    var P = pal[wx] = {}, dull = [0, 0.1, 0.14, 0.03, 0.26, 0, 0, 0.08, 0.2, 0.04, 0.18, 0.04][n], o, e, ov, ti;
    function put(nm, h, c) { (P[nm] || (P[nm] = ['#ffffff', '#ffffff', '#ffffff']))[h] = hx(c); }
    for (h = 0; h < 3; h++) {
      e = SC[wx][h]; ov = e.o || [mix(e.s, e.b, 0.5), mix(e.s, e.b, 0.3)]; o = e.o || n === 7 ? 0 : 1;
      put('nul', h, e.s); put('sk0', h, mix(e.s, e.g, [0.42, 0.5, 0.34][h] * o)); put('sk1', h, mix(e.s, e.g, [0.2, 0.22, 0.14][h] * o)); put('sk2', h, mix(e.s, e.g, [0.07, 0.08, 0.05][h] * o)); put('sk3', h, e.s);
      put('cl1', h, e.c1 || (e.o ? ov[0] : mix(e.s, e.g, 0.5))); put('cl3', h, e.c3 || (e.o ? ov[1] : mix(e.s, e.g, 0.3))); put('cl2', h, e.c2 || (e.o ? mix(ov[0], e.k, 0.15) : mix(e.s, e.b, 0.5))); put('ov1', h, ov[0]); put('ov2', h, ov[1]); for (ti = 1; ti < 6; ti++) put('th' + ti, h, SC.lightning[h]['c' + ti]);
      put('b1', h, mix(e.b, e.s, 0.45)); put('b2', h, mix(e.b, e.m, 0.25)); put('rvf', h, mix(e.r, e.g, h ? 0.3 : 0.2)); put('riv', h, e.r); put('wtf', h, e.r);
      for (nm in PAP) { if (!HUE[nm]) continue; o = mix(HUE[nm], e.b, n === 7 ? 0.2 : h ? 0.1 : 0.03 + dull * 0.4); if (GRE.test(nm)) o = mix(o, e.m, nm === 'gr' || nm === 'grl' ? 0.75 : 0.6); if (/^(tb|tbd|trb|trl)$/.test(nm)) o = mix(o, e.b, nm === 'trb' ? 0.06 : [0.34, 0.26, 0.26][h]);
        put(nm, h, mix(o, e.k, [dull * 0.7, 0.36, /^(gr|grl|pth|mead|shl|vil|vil2)$/.test(nm) ? 0.42 : /^k/.test(nm) ? 0.3 : 0.44][h])); }
    }
    gl[wx] = { x: [SUNX + 0.01, SUNX + 0.01, SUNX + 0.01], y: [SUNY + 0.01, 40.01, SUNY + 0.01], r: 80.01, c: [SC[wx][0].g, SC[wx][1].g, SC[wx][2].g], s: GS[n] };
  });
  for (nm in mats) for (h = 0; h < 3; h++) { if (!pal.clear[nm]) throw new Error('no colour ' + nm); mats[nm][h + 1] = pal.clear[nm][h]; }
})();

/* ---- helpers ---- */
function ap(v, t, d) { return v < t ? m_min(t, v + d) : m_max(t, v - d); }
function sh(x) { return x < 34 ? 70 : 58 + 9 * m_pow(clamp((64 - x) / 30, 0, 1), 1.6) - 0.5 * m_sin(x * 0.09); } /* where the grass ends and the river begins */
function hour(S, w3) { var h = S.H; return S.H = w3[2] > (h === 2 ? 0.35 : 0.45) ? 2 : w3[0] > (h === 0 ? 0.4 : 0.6) ? 0 : 1; }
function blend(o, c, a) { fb[o] += (c[0] - fb[o]) * a; fb[o + 1] += (c[1] - fb[o + 1]) * a; fb[o + 2] += (c[2] - fb[o + 2]) * a; }
function MIX3(f, S, w3) { var i, h, r = [0.1, 0.1, 0.1], c, s = 1e-7, w; for (i = 0; i < 12; i++) if (S.W[i] > 0.02) for (h = 0; h < 3; h++) { w = S.W[i] * w3[h]; if (w < 0.01) continue; c = f(i, h); r[0] += c[0] * w; r[1] += c[1] * w; r[2] += c[2] * w; s += w; } return [r[0] / s, r[1] / s, r[2] / s]; }
function PCOL(nm, S, w3) { return MIX3(function (i, h) { return C(pal[WXN[i]][nm][h]); }, S, w3); }
function SCOL(k, S, w3) { return MIX3(function (i, h) { return C(SC[WXN[i]][h][k]); }, S, w3); }
function poplar(M, x, by, h, w, m, ln, sd) { /* slim, leafy, with a torn edge */ var j, u, a, b; for (j = 0; j < h; j++) { u = j / h; a = m_round(w * m_sin(m_min(1, u * 1.25 + 0.08) * 2.2) * 0.8 + hsh(j * 3.1 + sd) * 1.1); b = m_round(w * m_sin(m_min(1, u * 1.25 + 0.08) * 2.2) * 0.8 + hsh(j * 5.7 + sd) * 1.1); zr(m_round(x + ln * (1 - u) * (1 - u)) - a, by - h + j, a + b + 1, 1, m); } zr(x, by, 1, 3, m); }
/* a drawing turned about its pin (px, py in its own pixels) by angle a, len along its length, sc overall: sampled, so edges stay straight */
function ROT(rows, pal, x, y, a, px, py, sc, len, flip) {
  var h = rows.length, w = rows[0].length, co = m_cos(a), si = m_sin(a), r = m_ceil(m_sqrt(w * w + h * h) * sc), x0 = m_floor(x - r), y0 = m_floor(y - r), i, j, u, v, dx, dy, ch, m;
  for (j = y0; j <= y + r; j++) for (i = x0; i <= x + r; i++) { dx = i - x; dy = j - y; u = (dx * co + dy * si) / (sc * len); v = (dy * co - dx * si) / sc; if (flip) u = -u; u = m_floor(u + px + 0.5); v = m_floor(v + py + 0.5); if (u < 0 || v < 0 || u >= w || v >= h) continue; ch = rows[v].charAt(u); if (ch === '.') continue; m = pal[ch]; if (m !== undefined) zs(i, j, m); }
}

/* ---- the coaster: one closed line. x, y of the rail, slope of the rail in degrees, how much of the length shows, scale, in front (1) or behind ---- */
var CP = [[62, 50.3, 20, 0.9, 0.74, 0], [68, 47, 33, 1, 0.76, 0], [80, 39.3, 33, 1, 0.76, 0], [91, 32.2, 33, 1, 0.76, 0], [102, 25.1, 33, 1, 0.76, 0], [112, 18.7, 32, 1, 0.76, 0], [117.5, 16, 20, 0.9, 0.78, 0], [121.5, 15.4, 8, 0.6, 0.8, 0], [123.6, 17.6, 34, 0.5, 0.84, 1], [121.6, 23, 60, 0.8, 0.9, 1], [115.5, 34.5, 62, 1, 0.96, 1], [108.8, 46.5, 58, 1, 1, 1], [101.5, 55, 38, 1, 1, 1], [93, 58.6, 6, 1, 1, 1], [85, 56.8, -18, 1, 1, 1], [78, 55, 0, 1, 1, 1], [71, 56.8, 18, 1, 1, 1], [64, 58.6, 4, 1, 1, 1], [57.5, 58.4, 0, 0.9, 0.95, 1], [53.4, 56.8, 0, 0.55, 0.84, 1], [53.4, 54, 0, 0.55, 0.74, 0], [57, 52, 6, 0.85, 0.72, 0]];
var TRK = [], TLEN = 0, TCREST = 0, TPARK = 0, TTURN = 0, TDIP = 0; (function () {
  var n = CP.length, i, j, k, t, a, b, c, d, p, q, L = 0, o = null, raw = [], s; function cr(a, b, c, d, t) { return 0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t * t * t); }
  for (i = 0; i < n; i++) for (j = 0; j < 40; j++) { t = j / 40; a = CP[(i + n - 1) % n]; b = CP[i]; c = CP[(i + 1) % n]; d = CP[(i + 2) % n]; q = []; for (k = 0; k < 5; k++) q.push(k < 2 ? cr(a[k], b[k], c[k], d[k], t) : b[k] + (c[k] - b[k]) * t); q.push(b[5]); if (o) L += m_sqrt((q[0] - o[0]) * (q[0] - o[0]) + (q[1] - o[1]) * (q[1] - o[1])); q.push(L); raw.push(q); o = q; }
  TLEN = m_floor(L); k = 0; for (i = 0; i < TLEN * 2; i++) { s = i / 2; while (k < raw.length - 2 && raw[k + 1][6] < s) k++; a = raw[k]; b = raw[k + 1]; t = clamp((s - a[6]) / m_max(1e-6, b[6] - a[6]), 0, 1); TRK.push([a[0] + (b[0] - a[0]) * t + E7, a[1] + (b[1] - a[1]) * t + E7, (a[2] + (b[2] - a[2]) * t) * PI / 180, a[3] + (b[3] - a[3]) * t, a[4] + (b[4] - a[4]) * t, a[5]]); }
  for (i = 1; i < TRK.length; i++) { if (TRK[i][5] === 1 && TRK[i - 1][5] === 0) TCREST = i / 2; if (TRK[i][5] === 0 && TRK[i - 1][5] === 1) TTURN = i / 2; if (TRK[i][0] < 58 && !TPARK && TRK[i][5] === 1) TPARK = i / 2; if (TRK[i][0] < 95 && !TDIP && TRK[i][5] === 1) TDIP = i / 2; }
})();
function tat(s) { s = (s % TLEN + TLEN) % TLEN; return TRK[m_min(TRK.length - 1, m_floor(s * 2))]; }
function TRACKS(M) {
  var i, p, q, x, y, f, last;
  /* back: slim posts under the lift, two long ties */
  for (x = 66; x < 118; x += 6) { y = m_round(50.3 - (x - 62) * 0.632 + 1); zr(x, y, 1, 52 - y, M.tb); }
  for (x = 118; x < 128; x += 5) zr(x, 17, 1, 35, M.tb);
  /* front: the tall trestle of the dive with its feet on the bank and in the river */
  var PST = [];
  last = 999; for (i = 0; i < TRK.length; i++) { p = TRK[i]; if (!p[5]) continue; x = m_round(p[0]); y = m_round(p[1]); if (x > 100 && x < 125) { if (last - x >= 5 && y > 17) { last = x; PST.push(x, y); f = m_round(54 + (124 - x) * 0.36); zr(x, y + 2, 1, f - y - 2, M.tf); zr(x + 1, y + 2, 1, f - y - 2, M.tfd); } } else if (x > 60 && x < 101 && last - x >= 6) { last = x; zr(x, y + 2, 1, 63 - y - (x < 70 ? 1 : 0), M.tf); } }
  [[112, 41], [106, 51]].forEach(function (h) { zr(h[0] + 1, h[1], 124 - h[0], 1, M.tf); }); for (i = 0; i < PST.length; i += 2) [[113, 41], [107, 51]].forEach(function (h) { if (PST[i] >= h[0] && PST[i + 1] < h[1] - 4) zr(PST[i] - 1, h[1] - 1, 4, 3, M.tf); }); /* joint plates */ zl(119, 31, 124, 41, M.tfd, 1); zl(113, 42, 124, 51, M.tfd, 1);
  for (i = 0; i < TRK.length; i++) { p = TRK[i]; x = m_round(p[0]); y = m_round(p[1]); q = m_floor(i / 5) % 2; if (p[5]) { zs(x, y, M.tr1); zs(x, y + 1, q ? M.tr3 : M.tr2); if (p[2] > 0.8) zs(x + 1, y, M.tr1); } else if (p[0] < 63 && p[1] > 49) { zs(x, y, M.tg1); zs(x, y + 1, M.tg2); } else { zs(x, y, M.trb); zs(x, y + 1, M.trl); } }
}
/* the cars face right; seats are empty */
var LOCO = ['...ss..ss...', '...ss..ss.bb', 'bbbbbbbbbbbb', 'bbbbbbbbbbbb', 'bbbbbbbbbbbb', '.wwwwwwwwww.'], WAGON = ['..ss..ss...', '..ss..ss...', 'bbbbbbbbbbb', 'bbbbbbbbbbb', 'bbbbbbbbbbb', '.wwwwwwwww.'];
var PLOWR = ['q...', 'pq..', 'ppq.', 'pppq', 'pppp'];
function TRAIN(k, S, M) {
  var dt = k.dt, i, p, s, v, y, vt, run = RUNT[S.wi], d, back, P, front, sp, up;
  /* chain lift at a steady pace, then free fall; brakes before the turn behind the cart */
  p = tat(S.tp); y = p[1]; s = S.tp; if (s < TCREST - 4) { vt = 7.5 + 2 * S.P[5]; if (s < 5) vt = 7; } else if (s < TPARK - 6) vt = m_sqrt(46 + 2 * 25 * m_max(0, y - 15.4)) * (1 - 0.25 * S.P[3]); else vt = 13;
  if (run && S.thl && S.G[8] > 0.25) run = 0; /* up on the lift it waits until the water has left the rail */
  up = !run && (S.wi === 8 || S.thl); if (run) S.thl = false;
  if (up) { S.tpk = false; if (s > THOLD - 16 && s < TCREST - 12) { S.thl = true; vt = s < THOLD ? m_min(vt, m_sqrt(2 * 3 * (THOLD - s))) : 0; if (THOLD - s < 0.15 && THOLD > s) vt = 0; } }
  else if (s > TPARK - 60 && s <= TPARK && (!run || S.tpk)) { d = TPARK - s; vt = m_min(vt, m_sqrt(2 * 26 * d) + 0.02); if (d < 0.15) { vt = 0; S.tv = 0; } S.tpk = !run; }
  if (s < TCREST - 4 && s > 3 || s >= TPARK - 0.2) S.tv = ap(S.tv, vt, dt * (up ? 6 : S.tv < vt ? 9 : 26)); else S.tv = S.tv < vt ? ap(S.tv, vt, dt * 60) : ap(S.tv, vt, dt * 90);
  S.tp += S.tv * dt; if (S.tp >= TLEN) S.tp -= TLEN; if (S.tp > TTURN + 3 || S.tp < 4) S.plow = S.P[3] > 0.25; /* the plough goes on and off behind the cart */
  s = S.tp; if (s < TCREST - 6 && s > 6) s = m_floor(s * 0.7) / 0.7 + smooth01(s * 0.7 % 1, 0.35, 1) / 0.7; /* the dogs of the lift click */
  S.car = S.car || []; for (i = 0; i < 4; i++) { p = tat(s); front = p[5]; sp = front ? 'f' : 'b'; back = p[4]; P = S.cpal[(front ? 4 : 0) + i]; d = tat(s + 1); v = d[0] - p[0]; /* heading left? */ v = front ? 1 : 0; if (!front && s > TTURN && p[3] < 0.62) v = 0;
    ROT(i ? WAGON : LOCO, P, p[0], p[1], -p[2], i ? 5 : 5.5, 6, back, p[3], v); if (!i && S.plow) { d = p[3] * back; ROT(PLOWR, P, p[0] + (v ? -1 : 1) * 6 * d * m_cos(p[2]), p[1] - (v ? -1 : 1) * 6 * d * m_sin(p[2]), -p[2], 0, 5, back, p[3], v); }
    S.car[i] = p; s -= (i ? 11.6 : 12) * back * (0.35 + 0.65 * p[3]) ; }
}

/* ---- what never moves ---- */
var TOPY = new Float32Array(128), DRY = null, RFW = [1, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 14, 15, 16], RFY = 20, ASN = null;
function TOPS() {
  var x, y, i, p; for (x = 0; x < 128; x++) { y = GL + 1; for (i = RFW.length - 1; i >= 0; i--) if (m_abs(x - CX) <= RFW[i]) y = RFY + i; if (m_abs(x - CX) === 17) y = 35; if (x < 10) y = m_min(y, 21 + m_abs(x - 4)); if (x > 47 && x < 60) y = 43; if (x > 60 && x < 65) y = 35; TOPY[x] = y; }
  for (i = 0; i < TRK.length; i++) { p = TRK[i]; x = m_round(p[0]); if (x > 101 && x < 128 && p[5]) TOPY[x] = m_min(TOPY[x], m_round(p[1])); }
  DRY = new Uint8Array(W * H); for (y = 0; y < 56; y++) for (x = 0; x < 128; x++) { if (y > TOPY[x] + 1 && x > 13 && x < 45 && y < 55) DRY[y * W + x] = 1; if (x > 48 && x < 59 && y > 45) DRY[y * W + x] = 2; if (x < 9 && y > TOPY[x] + 1) DRY[y * W + x] = 1; }
  ASN = new Float32Array(35); for (x = -17; x <= 17; x++) ASN[x + 17] = Math.asin(clamp(x / 17, -1, 1));
}
function BUILD(M) {
  var x, y, i, u, w, c; if (!DRY) TOPS(); zr(0, 0, W, H, M.sk3);
  zh(function (x) { return 41 - 5 * gs(x, 104, 26) - 4 * gs(x, 12, 20) + 2.4 * gs(x, 56, 12) + 0.5 * m_sin(x * 0.23); }, M.b1);
  zh(function (x) { return 44.5 - 2.4 * gs(x, 112, 16) - 1.8 * gs(x, 40, 9) + (hsh(m_floor(x / 3)) > 0.5 ? 1 : 0) * (m_abs(x - 57) > 9 ? 1 : 0); }, M.b2);
  zh(function () { return 46; }, M.mead);
  [[66, 5, 43], [47, 4, 43]].forEach(function (h, n) { zr(h[0], h[2], h[1], 47 - h[2], n % 2 ? M.vil2 : M.vil); for (i = 0; i < 3; i++) zr(h[0] - 1 + i, h[2] - 1 - i, m_max(1, h[1] + 2 - 2 * i), 1, M.vir); });
  zr(0, 47, W, 3, M.rvf);
  zh(function (x) { return 50 + 0.4 * m_sin(x * 0.12); }, M.gr); for (x = 0; x < 128; x++) { y = m_round(56 + 0.5 * m_sin(x * 0.11)); zr(x, y, 1, 1, M.pth); }
  [[8, 59, 14], [26, 61, 11], [3, 62, 9], [44, 58, 6]].forEach(function (g) { zr(g[0], g[1], g[2], 1, M.grl); });
  for (x = 34; x < 128; x++) { y = m_round(sh(x)); if (y > 63) continue; zr(x, y, 1, 64 - y, M.riv); zs(x, y - 1, M.shl); }
  TRACKS(M);
  /* helter-skelter: striped tower, wider at the foot, its slide winds down round it, a pointed roof */
  for (y = 28; y < 55; y++) { w = 2.6 + (y - 28) * 0.085; for (x = m_round(4 - w); x <= m_round(4 + w); x++) zs(x, y, x > 4 + w * 0.45 && (y + (x - 4) * 0.5) % 6 < 3 ? M.hb3 : (y + (x - 4) * 0.5) % 6 < 3 ? M.hb1 : M.hb2); }
  for (i = 0; i < 4; i++) { c = 30 + i * 6.6; w = 4 + i * 0.75; for (x = m_round(4 - w); x <= m_round(4 + w); x++) { y = m_round(c + (x - 4 + w) * 0.42); zs(x, y, M.hsl); zs(x, y + 1, M.hsl); zs(x, y + 2, M.hsd); } } zr(8, 53, 4, 1, M.hsl); zr(8, 54, 4, 1, M.hsd);
  for (i = 0; i < 6; i++) { w = m_round(i * 0.95); zr(4 - w, 20 + i, 2 * w + 1, 1, M.hrf); if (w) zr(5, 20 + i, w, 1, M.hrd); } zr(-1, 26, 11, 1, M.gold); zr(1, 27, 7, 2, M.hdr); zr(1, 29, 7, 1, M.hb2); zr(4, 18, 1, 2, M.gold);
  /* carousel: deck and centre */
  ze(CX, 51.5, 16, 1.7, M.dk1); zr(13, 52, 33, 2, M.dk2); zr(13, 52, 33, 1, M.dk3); zr(15, 54, 29, 1, M.dk2); zr(14, 35, 31, 3, M.cun);
  /* platform and legs of the wheel */
  zr(79, 54, 26, 1, M.plt); zr(80, 53, 24, 1, M.pl2); zl(WX - 1, WY, 79, 54, M.leg, 2); zl(WX + 1, WY, 103, 54, M.leg, 2); zl(WX - 1, WY, 79, 54, M.lg2, 1);
  /* popcorn cart: striped awning on two posts, glass box, two big wheels */
  zr(49, 45, 1, 7, M.cpt); zr(58, 45, 1, 7, M.cpt); zr(50, 46, 8, 4, M.cgl); zr(49, 50, 10, 1, M.cpt); zr(49, 51, 10, 3, M.crt); zr(50, 52, 8, 1, M.crl); zr(59, 51, 2, 1, M.cwd);
  [51, 56].forEach(function (x) { zr(x, 53, 2, 3, M.cwh); zr(x - 1, 54, 4, 1, M.cwh); zs(x, 54, M.cwd); });
  for (x = 47; x < 61; x++) { u = m_floor((x - 47) / 2) % 2; if (x > 48 && x < 59) zs(x, 42, u ? M.aw2 : M.aw1); zs(x, 43, u ? M.aw2 : M.aw1); zs(x, 44, u ? M.aw2 : M.aw3); if (u === 0) zs(x, 45, M.aw3); } zr(53, 40, 2, 2, M.cpt);
  /* lamp mast */
  for (y = 35; y < 55; y++) zs(63, y, y % 4 < 2 ? M.pst : M.ps2); zr(62, 54, 3, 1, M.psf); zr(63, 34, 1, 1, M.gold); zr(63, 37, 4, 1, M.psf);
}

world({
  id: 'fairground', noBank: true, ownWx: true, ud: 5, name: 'Fairground', how: 'A small travelling fair of layered paper with nobody about: the big wheel turns its eight swinging gondolas, carved horses rise and fall, and an empty wooden coaster clicks up its lift and dives past us; at dusk the bulbs come on, wind stops the wheel, a storm shuts the lights off row by row, and snow lies on every spoke',
  mats: mats, pal: pal, gl: gl, sh: [0.9, 1, 0.7], rc: '#fff4f8',
  build: BUILD,
  init: function (S, M) {
    var k = S.k0, h = k.el < -0.08 ? 2 : k.el < 0.42 ? 1 : 0, w = S.wi, i, j, r, o, nm; S.H = h; S.bg = 1e9;
    ['rn', 'fk2', 'hs', 'sp2', 'Ld', 'Gd', 'P', 'G', 'rg', 'hp', 'lf2', 'pf', 'gsw', 'gsv', 'cpal', 'hpal', 'gpal', 'rs'].forEach(function (q) { S[q] = []; });
    for (i = 0; i < 12; i++) { r = i === w ? 1 - E7 : E7; S.Ld.push(r); S.Gd.push(r); S.P.push(r); S.G.push(r); }
    S.wd = E7; S.sno = E7; S.lf = E7 - E7; S.lfi = 0; S.lft = 2.2; S.fsh = E7; S.rbt = -1 - E7; S.rbv = E7; S.rbh = E7; S.wet = false; S.dsc = [SUNX + E7, SUNY + E7, 1 - E7, 70 + E7, 1 - E7]; S.rnf = S.snf = S.hlf = E7; S.pw = E7; S.cv = (w === 4 || w === 8 ? 1 : 0) + E7; S.tl = (h ? 1 : 0) + E7;
    S.wa = (w === 4 || w === 5 || w === 9 ? 0 : STEP / 2) + E7; S.wv_ = RUNW[w] + E7; S.ca = 0.4 + E7; S.cs = RUNC[w] + E7; S.bw = BUW[w][h] + E7; S.bc = BUC[w][h] + E7; S.bs = BUS[w][h] + E7; S.tp = (RUNT[w] ? 30 : w === 8 ? THOLD : TPARK - 0.1) + E7; S.thl = w === 8; S.wtg = -1 - E7; S.gx = new Float32Array(NG); S.gy = new Float32Array(NG); S.tv = (RUNT[w] ? 7.5 : 0) + E7; S.tpk = !RUNT[w]; S.plow = w === 3; S.car = null; S.lsw = E7; S.lsv = E7; S.fogv = E7; S.puft = 3.5 + E7; S.stm = 5 + E7; S.wtl = E7 + (w === 8 ? 3.2 : w === 4 ? 1.6 : 0); S.fxx = null;
    for (i = 0; i < NG; i++) { S.gsw.push(0.02 * (i % 3 - 1) + E7); S.gsv.push(E7); S.gpal.push({ t: M['t' + i], v: M['v' + i], g: M.gba, h: M.hng, w: M['v' + (i + 3) % 8] }); }
    for (i = 0; i < NH; i++) { o = []; for (j = 0; j < 2; j++) o.push({ 1: M['x' + i + 0], 2: M['x' + i + 1], 3: M['x' + i + 2], 5: M['x' + i + 3], 4: M.eyk }); S.hpal.push(o[0]); }
    ['b', 'f'].forEach(function (s) { for (i = 0; i < 4; i++) { o = { b: M['k' + i + s] }; for (nm in CART) o[nm] = M['k9' + nm + s]; S.cpal.push(o); } });
    for (i = 0; i < 2; i++) S.rs.push({ t: 4 + i * 7 + E7, s: -1 - E7, c: 1 - E7 });
    for (i = 0; i < 110; i++) S.rn.push({ x: rR(-20, 130), y: rR(-6, 64), on: false, d: i % 3, s: rR(0.85, 1.15) }); for (i = 0; i < 60; i++) S.fk2.push({ x: rR(-6, 130), y: rR(-4, 60), on: w === 3 || w === 10 && i % 3 === 0, d: rU(), ph: rR(0, 6) }); for (i = 0; i < 40; i++) S.hs.push({ x: rR(2, 126), y: rR(-60, 30), v: 74.001, vx: 1.001, b: 0, on: w === 9, w: E7 });
    r = rng(23); for (i = 0; i < 100; i++) S.hp.push([m_floor(r() * 128), r(), r()]);
  },
  dyn: function (k, S, M) { FAIR_(k, S, M); },
  post: function (k, S, M) { POST(k, S, M); },
  ev: [{ id: 'shootingstar', mean: 500, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var p = e.p, a = env(p, 0.2, 0.6), i; for (i = 0; i < 12; i++) pd(60 - p * 34 + i, 12 + p * 9 - i * 0.35, 0.3, '#ffffff', a * (1 - i / 12)); } },
    { id: 'swallows', mean: 600, dur: 14, noNight: true, ok: function (q) { return !q.night && !q.rain && !q.snow && q.wind < 22; }, draw: function (e, q) { var i, a = env(e.p, 0.06, 0.94); for (i = 0; i < 3; i++) bird(-6 + e.p * 140 - i * 9 - i * i * 2, 14 + 7 * m_sin(e.p * 9 + i * 0.8) + i * 3, m_sin(e.tt * 9 + i * 2) > 0, q.day ? '#6c5490' : '#3c2450', a, 2.5); } }]
});

/* ---- sky ---- */
function TEAR(x0, by, L, sd, m, g) { /* one torn sheet of paper: steps of [width, height] over an uneven base */ var i, j, x = 0, h = 0, t, b; for (i = 0; i < L.length; i++) for (j = 0; j < L[i][0]; j++, x++) { t = L[i][1]; h = x ? h + clamp(t - h, -g, g) : t; b = by - m_floor(hsh(m_floor(x / 4) * 5.1 + sd) * 1.8); t = m_round(h + (hsh(m_floor(x / 2) * 3.7 + sd) > 0.6 ? 1 : 0)); if (t > 0) zr(x0 + x, by - t, 1, m_max(1, b - by + t), m); } }
function OVER(S, T, M) { var l, i, j, w, a, x, y, b, v, m, d, u, hi; for (l = 0; l < 2; l++) { a = OVP[l]; for (j = 0; j < 6; j++) a[j] = 0; for (i = 0; i < 12; i++) { w = OVC[i] ? OVC[i][l] : OV0; for (j = 0; j < 6; j++) a[j] += S.W[i] * w[j]; } hi = m_max(a[0], a[1], a[2], a[3], a[4]); if (hi < -6) continue; m = l ? M.ov1 : M.ov2; d = DD[m]; for (x = 0; x < W; x++) { v = x + T * (l ? 1.6 : 1) + l * 70; j = x >> 5; u = (x - j * 32) / 32; u = u * u * (3 - 2 * u); b = m_round(a[j] + (a[j + 1] - a[j]) * u + a[5] * (torn(v * 0.42) + 0.5 * torn(v * 0.17 + 40))); if (b > 45) b = 45; for (y = 0; y < b; y++) { i = pI(x, y); if (DD[B[i]] <= d) B[i] = m; } } } }
function RAYR(i, j, r, s3, m0, m1, m2, rad) { for (var e = i + W, q, u; i < e; i++, j++) { if (B[i] !== s3) continue; q = SKR[j]; if (q === 0) { B[i] = SKZ[j] < rad ? m0 : m1; continue; } u = ((SKA[j] + r) * 0.0703125 | 0) & 1; if (q === 1) B[i] = u ? m2 : m1; else if (q === 2) { if (!u) B[i] = m2; } else if (!u) B[i] = m2; } }
function RAYS(S, M, v) { /* broad paper rays turn slowly about the light, as on an old fair poster */
  var x, y, i, j = 0, q, r = S.T * 1.1, cx = SUNX, cy = m_round(SUNY + 17 * v), d, rd, mm = [M.sk0, M.sk1, M.sk2]; if (!SKA) { SKA = new Float32Array(W * 47); SKR = new Uint8Array(W * 47); SKZ = new Float32Array(W * 47); } if (cy !== SKK) { SKK = cy; for (y = 0; y < 47; y++) for (x = 0; x < W; x++, j++) { d = m_sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)); SKZ[j] = d; SKR[j] = d < 10 ? 0 : d < 20 ? 1 : d < 34 ? 2 : 3; SKA[j] = (Math.atan2(y - cy, x - cx) / TAU + 1) * 256; } j = 0; }
  rd = 10.5 * smooth01(S.dsc[4], 0.2, 0.7) * (1 - smooth01(m_min(m_abs(S.dsc[1] - cy), m_abs(S.dsc[3] - cy)), 2, 10)); /* the glow round the disc goes with the disc */
  for (y = 0; y < 47; y++) RAYR(pI(0, y), y * W, r, M.sk3, mm[0], mm[1], mm[2], rd);
}
var OVC = { 3: [[9, 14, 12, 19, 25, 0.8], [3, 5, 6, 8, 15, 0.5]], 1: [[20, 17, 19, 23, 21, 0.5], [11, 9, 6, 8, 12, 0.4]], 2: [[30, 27, 22, 18, 13, 0.7], [18, 17, 12, 7, 3, 0.6]], 8: [[29, 33, 34, 31, 33, 0.9], [15, 21, 26, 24, 17, 1]], 9: [[34, 26, 17, 9, 2, 0.8], [23, 15, 7, 1, -5, 0.6]], 10: [[24, 28, 31, 27, 29, 1.7], [19, 14, 17, 21, 16, 1.2]], 4: [[35, 38, 40, 37, 34, 2.1], [21, 31, 33, 24, 13, 1.5]] }, OV0 = [-14, -14, -14, -14, -14, 0.6], OVP = [new Float64Array(6), new Float64Array(6)];
var CLOUDS = [
  [6, 6, 20, 5, -1, [4, -1, [[5, 2], [4, 5], [6, 6], [3, 9], [5, 8], [7, 4], [6, 2]]], [0, 0, [[4, 1], [7, 3], [4, 6], [5, 4], [8, 5], [6, 2], [5, 1]]], [5, 0, [[9, 1], [6, 2], [11, 1]]]],
  [6, 44, 35, 4, -1, [3, -1, [[4, 2], [3, 5], [5, 7], [4, 5], [3, 3]]], [0, 0, [[5, 1], [4, 3], [5, 5], [6, 3], [4, 1]]], [4, 0, [[6, 1], [5, 2], [5, 1]]]],
  [6, 108, 25, 4, 1, [3, -2, [[3, 2], [5, 5], [4, 8], [5, 6], [6, 3]]], [0, 0, [[4, 2], [5, 4], [4, 6], [7, 3], [6, 2]]], [3, 0, [[7, 1], [8, 2], [6, 1]]]],
  [5, 8, 15, 9, -1, [10, -1, [[10, 1], [6, 3], [5, 5], [3, 6], [2, 3]]], [0, 0, [[12, 1], [8, 2], [6, 4], [4, 5], [3, 2]]], [12, 0, [[8, 1], [9, 2], [3, 1]]]],
  [5, 38, 36, 7, 1, [7, -1, [[7, 1], [5, 3], [4, 5], [2, 2]]], [0, 0, [[9, 1], [6, 2], [5, 3], [3, 4], [2, 1]]], [8, 0, [[6, 1], [8, 2]]]]];
function SKY(S, M, Q, T) { var n, d, u, x, q;
  for (n = 0; n < 5; n++) { d = CLOUDS[n]; u = S.P[d[0]]; if (u < 0.005) continue; x = m_round(d[1] + d[3] * m_sin(T * 0.12 + n * 2) + (1 - u) * 80 * d[4]); q = 2; TEAR(x + d[5][0], d[2] + d[5][1], d[5][2], n * 7 + 1, M.cl3, q); TEAR(x + d[6][0], d[2] + d[6][1], d[6][2], n * 7 + 3, M.cl1, q); TEAR(x + d[7][0], d[2] + d[7][1], d[7][2], n * 7 + 5, M.cl2, q); }
  OVER(S, T, M); }

/* ---- carousel, wheel, cart, strings ---- */
function GU(S, x) { var u = m_sin(x * 0.045 - S.T * 1.05) + 0.5 * m_sin(x * 0.02 - S.T * 0.47); return clamp(u * 0.75, 0, 1); } /* gusts run from left to right */
function mod(a, n) { a %= n; return a < 0 ? a + n : a; }
function RIDES(S, dt) {
  var t = RUNW[S.wi], d, i, a, g = S.P[5] + 1.35 * S.P[4], w, x, y; S.gst = g + 0.2 * S.P[6] + 0.06;
  if (t > 0) { S.wv_ = ap(S.wv_, t, dt * 0.05); S.wtg = -1; }
  else if (S.wv_ > 0) { /* it rolls out softly to the next place where it can rest */ if (S.wtg < 0) { d = mod((S.wi === 11 || S.wi === 8 ? STEP / 2 : 0) - S.wa, STEP); if (d < S.wv_ * S.wv_ / 0.06) d += STEP; S.wtg = d; } S.wv_ = m_min(S.wv_, m_sqrt(0.06 * S.wtg) + 0.001); S.wtg = m_max(0, S.wtg - S.wv_ * dt); if (S.wtg < 0.002) { S.wv_ = 0; S.wtg = -1; } }
  S.wa = (S.wa + S.wv_ * dt) % TAU; S.cs = ap(S.cs, RUNC[S.wi], dt * 0.09); S.ca = (S.ca + S.cs * dt) % TAU;
  /* gondolas are pendulums: the wind pushes, hail knocks */
  for (i = 0; i < NG; i++) { a = S.wa + i * STEP; x = WX + WR * m_sin(a); w = g * (0.18 + 0.34 * GU(S, x)) + 0.05 * S.P[6] * GU(S, x) + S.wv_ * 0.12 * m_sin(a + S.T * 0.9); S.gsv[i] += dt * (-(S.gsw[i] - w) * (3.4 + 0.25 * i) - 0.55 * S.gsv[i]); S.gx[i] = m_round(x); S.gy[i] = m_round(WY + WR * m_cos(a)); S.gsw[i] = clamp(S.gsw[i] + dt * S.gsv[i], -0.55, 0.62); }
  w = g * (0.2 + 0.5 * GU(S, 63)) + 0.03 * m_sin(S.T * 0.9); S.lsv += dt * (-(S.lsw - w) * 7 - 0.5 * S.lsv); S.lsw = clamp(S.lsw + dt * S.lsv, -0.7, 0.85);
}
function CAROUSEL(S, M) {
  var i, j, q, c, w, x, y, n, f, s, a = S.ca, d, ch, xx, ix, r0, u, an, sn, co, P, last = -1;
  if (S.cv > 0.02) { n = m_round(14 * S.cv); for (y = 0; y < n; y++) for (x = 14; x < 45; x++) zs(x, 37 + y, x % 6 < 3 ? M.cnv : M.cnw); n = m_round(15 * S.cv); for (y = 0; y < n; y++) { zr(13, 36 + y, 3, 1, y % 5 ? M.cvf : M.cvg); zr(43, 36 + y, 3, 1, y % 5 ? M.cvf : M.cvg); } }
  zr(CX - 4, 36, 9, 15, M.dr1); for (i = 0; i < 6; i++) { u = m_sin(a + i * TAU / 6 + 0.5); if (m_cos(a + i * TAU / 6 + 0.5) > 0.15) { x = m_round(CX + 3.6 * u); zr(x - 1, 39, 2, 7, M.dr2); zr(x - 1, 47, 2, 1, M.dr3); } } zr(CX - 4, 37, 9, 1, M.dr3); zr(CX - 5, 50, 11, 1, M.dr3);
  /* five horses: the far half goes left behind the centre, the near half right in front of it */
  for (j = 0; j < NH; j++) { ix = -1; d = -9; for (i = 0; i < NH; i++) { q = m_cos(a + i * HST); if ((j === 0 || q > r0 || q === r0 && i > last) && (ix < 0 || q < d)) { ix = i; d = q; } } if (ix < 0) break; r0 = d; last = ix; an = a + ix * HST; sn = m_sin(an); co = m_cos(an); f = co < 0; s = BEAST[ix]; P = S.hpal[ix];
    w = m_round(13 * m_sqrt(m_max(0.05, 1 - sn * sn))); w = m_max(4, m_min(f ? 10 : 13, w)); x = m_round(CX + CR * sn); y = m_round(40.4 + 0.8 * co + 2.1 * m_sin(a * 3 + ix * 2.5)) - (f ? 1 : 0); q = f ? 2.99 : 3.42; for (c = 0; c < 4; c++) DD[M['x' + ix + c]] = q; if (f) zr(x, 37, 1, 14, M.pob); else zr(x, 37, 1, 14, M.pof);
    for (n = 0; n < s.length; n++) for (xx = 0; xx < w; xx++) { c = m_floor((xx + 0.5) / w * 13); ch = s[n].charAt(f ? 12 - c : c); if (ch === '.') continue; if (f && n === 6) continue; if (f && ch === '4') ch = '2'; zs(x - (w >> 1) + xx, y + n - (f && n > 6 ? 1 : 0), P[ch]); } zr(x, 37, 1, m_max(1, y + 2 - 37), f ? M.pob : M.pof); }
  for (j = 0; j < RFW.length; j++) { w = RFW[j]; for (x = -w; x <= w; x++) { u = ASN[m_round(x / (w + 0.4) * 17) + 17] - a; zs(CX + x, RFY + j, m_floor(u * 12 / TAU + 600) & 1 ? M.rf1 : M.rf2); } }
  zr(CX - 17, 35, 35, 1, M.rv1); for (x = -17; x <= 17; x++) { u = m_floor((ASN[x + 17] - a) * 24 / TAU + 600); zs(CX + x, 36, u & 1 ? M.rv2 : M.rv1); if (u & 1) zs(CX + x, 37, M.rv2); } zr(CX, 17, 1, 3, M.fin); zr(CX - 1, 18, 3, 1, M.fin);
}
var RING = null, GOND = ['.....h.....', '...ttttt...', '.ttttttttt.', 'ttttttttttt', 'vggggvggggv', 'vggggvggggv', 'vggggvggggv', 'vvvvvvvvvvv', 'ttttttttttt', 'ttttttttttt', '..ttttttt..'];
function WHEEL(S, M) {
  var i, x, y, a = S.wa, d, s, c;
  if (!RING) { RING = []; for (y = -26; y <= 26; y++) for (x = -26; x <= 26; x++) { d = m_sqrt(x * x + y * y); if (d <= WR + 0.7 && d > WR - 1) RING.push(x, y, 0); else if (d <= WR - 1 && d > WR - 2) RING.push(x, y, 1); else if (d <= 14.5 && d > 13.5) RING.push(x, y, 2); } }
  for (i = 0; i < NG; i++) { s = m_sin(a + i * STEP); c = m_cos(a + i * STEP); zl(WX + s * 3, WY + c * 3, WX + s * WR, WY + c * WR, M.spk, 1); }
  for (i = 0; i < RING.length; i += 3) zs(WX + RING[i], WY + RING[i + 1], RING[i + 2] === 0 ? M.rim : RING[i + 2] === 1 ? M.rm2 : M.spk);
  for (i = 0; i < NG; i++) zr(m_round(WX + 14 * m_sin(a + i * STEP)) - 1, m_round(WY + 14 * m_cos(a + i * STEP)) - 1, 3, 3, M.rm2), zr(m_round(WX + 22.6 * m_sin(a + i * STEP)) - 1, m_round(WY + 22.6 * m_cos(a + i * STEP)) - 1, 3, 3, M.rm2); /* bolted plates where ring and spokes meet: never a bare crossing */
  ze(WX, WY, 3.8, 3.8, M.hub); ze(WX, WY, 1.7, 1.7, M.hu2); zs(m_round(WX + 2.8 * m_sin(a)), m_round(WY + 2.8 * m_cos(a)), M.hu3);
  for (i = 0; i < NG; i++) { x = WX + WR * m_sin(a + i * STEP); y = WY + WR * m_cos(a + i * STEP); if (y < -9) continue; ROT(GOND, S.gpal[i], m_round(x), m_round(y), m_abs(S.gsw[i]) < 0.045 ? 0 : -S.gsw[i], 5, 0, 1, 1, false); }
}
function CARTX(S, M, T) { /* popcorn heaped in the glass, grains leaping up from it */
  var x, y, i, u; for (x = 50; x < 58; x++) { y = 48 + (hsh(x * 2.3) > 0.5 ? 1 : 0) - (x > 51 && x < 56 ? 1 : 0); for (; y < 50; y++) zs(x, y, hsh(x * 1.9 + y * 3.7) > 0.4 ? M.cgk : M.cgs); }
  for (i = 0; i < 4; i++) { u = (T * 1.1 + i * 0.29) % 1; zs(51 + (i * 5 + m_floor(T * 1.1 + i * 0.29) * 3) % 6, 48 - 7 * u * (1 - u), i & 1 ? M.cgs : M.cgk); }
}
/* strings of bulbs: tower to carousel, carousel to mast, mast to wheel. [x0, y0, x1, y1, sag, bulbs] */
var FST = [[9, 27, 15, 34, 1, 1], [46, 36, 63, 35, 4.5, 4]];
function fpt(S, n, u) { var f = FST[n], w = S.gst * (0.7 + 2.4 * GU(S, f[0] + 8)) * m_sin(S.T * 2.1 + n + u) * 0.5, s = 4 * u * (1 - u); return [f[0] + (f[2] - f[0]) * u + s * w, f[1] + (f[3] - f[1]) * u + s * (f[4] - m_abs(w) * 0.5)]; }
var LAMPR = ['.....', '.kkk.', 'kgggk', 'kgggk', 'kgggk', '.kkk.'];
function STRINGS(S, M) {
  var n, i, p, q; for (n = 1; n < 2; n++) { q = null; for (i = 0; i <= 10; i++) { p = fpt(S, n, i / 10); if (q) zl(q[0], q[1], p[0], p[1], M.fst, 1); q = p; } for (i = 0; i < FST[n][5]; i++) { p = fpt(S, n, (i + 0.5) / FST[n][5]); zr(p[0] - 0.5, p[1] + 1, 2, 2, M.fsb); } }
  /* the lamp hangs from the arm of the mast */
  zs(66, 38, M.lmp); ROT(LAMPR, { k: M.lmp, g: M.lmg }, 66, 38, m_abs(S.lsw) < 0.06 ? 0 : -S.lsw, 2, 0, 1, 1, false);
}
function BALLOON(S, M) { /* a lost balloon rises from behind the carousel, wanders and is gone over the top, every 34 s in dry weather */
  var u = (S.T + 20) % 34, a = S.P[0] + S.P[6] + S.P[1] + S.P[11] + S.P[7] + S.P[5], x, y, i; if (u > 24) { S.bl = a > 0.6; } if (!S.bl || u > 23) return; y = 46 - u * 2.5; x = 50 + 2.4 * m_sin(u * 0.7) + (S.P[5] * 1.6 + 0.25) * u * 0.6 * (y < 34 ? 1 : 0.6); S.blx = [x, y]; zr(x - 1, y - 3, 4, 1, M.bln); zr(x - 2, y - 2, 6, 3, M.bln); zr(x - 1, y + 1, 4, 1, M.bln); zr(x, y + 2, 2, 1, M.bln); zr(x - 1, y - 2, 1, 2, M.blh); for (i = 0; i < 6; i++) zs(m_round(x + 0.6 + 0.9 * m_sin(u * 1.6 - i * 0.7) * i / 6), y + 3 + i, M.bls);
}
function RISE(S, M) { /* in a downpour the river climbs over the rail, in a storm it runs in slanting waves */
  var x, y, b, w = S.P[4] * 1.6 + S.P[5] * 0.3; S.wtl = ap(S.wtl, 3.2 * S.P[8] + 1.6 * S.P[4], S.k.dt * 0.4); if (S.wtl < 0.2) return;
  for (x = 58; x < 128; x++) { b = 61.4 - S.wtl - m_max(0, 72 - x) * -0.22 + 0.3 * m_sin(x * 0.3 + S.T) - w * (SAW((x + S.T * -8) / 17) - 0.3); y = m_round(b); for (; y < 64; y++) zs(x, y, M.wtf); }
}
function SAW(u) { u = u - m_floor(u); return u < 0.72 ? m_pow(u / 0.72, 1.7) : 1 - (u - 0.72) / 0.28; }
var EDGE_ = null, LGE = [[0.6, 0.5], [0.3, 0.25], [0.3, 0.25], [0.5, 0.5], [0.45, 0.4], [0.6, 0.5], [0.6, 0.45], [0.3, 0.2], [0.3, 0.25], [0.6, 0.4], [0.3, 0.25], [0.7, 0.55]];
function DISC(S, w3, dt) {
  var y, c = S.P, q, u, h, r; y = SUNY * w3[0] + 40 * w3[1] + 66 * w3[2]; q = 1 - smooth01(c[1] + c[2] + c[8] + c[9] + c[10] + c[4] + c[11] + c[7], 0.05, 0.8); S.dsc[4] = q; u = c[1] + c[2] + c[8] + c[9] + c[10] + c[4]; h = smooth01(u, 0.25, 0.92);
  S.rbh = ap(S.rbh, S.rbt >= 0 || S.wet ? 1 : 0, dt / 6); r = smooth01(S.rbh, 0, 1) * w3[0]; /* while a rainbow stands the sun stays above the picture */
  q = smooth01(c[11], 0.2, 0.9); S.dsc[1] = y + m_max(h, r) * (26 * w3[1] - 34 * w3[0]) + q * (1 - h) * (26 * w3[1] - 34 * w3[0]); S.dsc[2] = (1 - smooth01(c[7], 0.05, 0.8)) * (1 - smooth01(u + c[11], 0.92, 1)); S.dsc[3] = SUNY + 44 * (1 - smooth01(w3[2], 0.45, 1)) - (34 * h + 34 * q * (1 - h)) * w3[2];
}
function FAIR_(k, S, M) {
  var Q = S.W, w3 = k.w3, dt = k.dt, pg = S.wi, i, q, off = W3.strip, ln; EDGE_ = EDGE; EDGE = LGE; hour(S, w3);
  for (i = 0; i < 12; i++) { q = i === pg ? 1 : 0; S.Ld[i] += clamp(q - S.Ld[i], -dt / 12, dt / 12); S.P[i] = smooth01(S.Ld[i], 0.28, 1); S.Gd[i] += clamp(q - S.Gd[i], -dt / 18, dt / 18); S.G[i] = smooth01(S.Gd[i], 0.3, 1); }
  S.sno = S.G[3] + 0.5 * S.G[10]; k.sa = 0.001; S.wd = clamp((k.wf - 0.32) * 2.6, 0, 1); S.cv = ap(S.cv, pg === 4 || pg === 8 ? 1 : 0, dt / 4);
  RIDES(S, dt); DISC(S, w3, dt); RAYS(S, M, w3[1]); if (!off) SKY(S, M, Q, S.T); BALLOON(S, M);
  ln = m_sin(S.wv * 0.5) * (0.3 + S.wd * 1.4) + S.wd * 2.6; poplar(M, 12, 51, 20, 2.6, M.pop2, ln * 0.9, 1); poplar(M, 114, 50, 16, 2.6, M.pop2, ln * 0.7, 3);
  TRAIN(k, S, M); WHEEL(S, M); CAROUSEL(S, M); CARTX(S, M, S.T); STRINGS(S, M); RISE(S, M);
}

/* ---- light and weather ---- */
var SKYM = null, CAP = null, LITC = null, PER = null, GND = null, LMX = null, FGA = new Float32Array(256), FGS = new Float32Array(128), WHT = [255, 255, 255];
var GOLD = [255, 206, 120], ICE = [240, 246, 255], TW1 = [255, 226, 130], STC = [236, 240, 255], NSL = [24, 28, 76];
function TABLES(M) {
  var q, x, y, c, i, d; SKYM = new Uint8Array(256); CAP = new Uint8Array(256); GND = new Uint8Array(256); PER = new Uint8Array(256); LITC = new Float32Array(768); ['nul', 'sk0', 'sk1', 'sk2', 'sk3'].forEach(function (n) { SKYM[M[n]] = 1; }); ['gr', 'grl', 'pth', 'shl'].forEach(function (n) { GND[M[n]] = 1; }); GND[M.mead] = 2; GND[M.vir] = 3; GND[M.b2] = GND[M.b1] = 4;
  for (q in M) if (PAP[q]) { CAP[M[q]] = /^(rf\d|rv1|rim|rm2|spk|aw\d|leg|lg2|t\d|dk3|pop2?|vil|fin|pl2|hub|hrf|hsl|trl|tr1|tg1|tf|cwh|lmp|fsb|k\d.|k9y.)$/.test(q) ? 1 : 0; c = C(HUE[q] || '#808080'); LITC[M[q] * 3] = m_min(255, c[0] * 1.02 + 8); LITC[M[q] * 3 + 1] = c[1] * 0.9; LITC[M[q] * 3 + 2] = c[2] * 0.76; PER[M[q]] = /^(rim|rm2|spk|leg|lg2|tf|tfd)$/.test(q) ? 3 : /^k/.test(q) ? 1 : FAIR.test(q) ? 2 : 0; }
  LMX = [new Float32Array(W * 64), new Float32Array(W * 64), new Float32Array(W * 64)]; for (y = 0; y < 64; y++) for (x = 0; x < W; x++) { i = y * W + x; d = m_sqrt((x - WX) * (x - WX) + (y - WY) * (y - WY)); LMX[0][i] = d < 28 ? 0.95 : clamp(0.95 - (d - 28) / 26, 0, 1); d = m_sqrt((x - CX) * (x - CX) + (y - 40) * (y - 40) * 1.2); LMX[1][i] = clamp(1.12 - m_max(0, d - 8) / 34, 0, 1); d = m_sqrt((x - 57) * (x - 57) + (y - 44) * (y - 44)); LMX[2][i] = m_max(clamp(1.12 - m_max(0, d - 6) / 22, 0, 1), clamp(1.1 - m_sqrt((x - 4) * (x - 4) + (y - 38) * (y - 38) * 0.4) / 22, 0, 1)); }
}
function L_IN(w, c, s) { /* the bulbs give rides, stall and people their own warm colours back */ if (w < 0.02 && c < 0.02 && s < 0.02) return; for (var y = 2; y < 60; y++) L_INR(y, w, c, s, LMX[0], LMX[1], LMX[2]); }
function L_INR(y, w, c, s, l0, l1, l2) { var x, o, q, a, u, i, z; for (x = 0, i = y * W, o = i * 3, q = pI(0, y); x < W; x++, i++, o += 3) { z = PER[B[q + x]]; if (!z) continue; a = l0[i] * w; u = l1[i] * c; if (u > a) a = u; u = l2[i] * s; if (u > a) a = u; if (a < 0.02) continue; L_PX(o, B[q + x] * 3, z === 1 ? m_min(0.9, a * 1.1) : z === 3 ? a * 0.45 : a); } }
function L_PX(o, q, a) { fb[o] += (LITC[q] - fb[o]) * a; fb[o + 1] += (LITC[q + 1] - fb[o + 1]) * a; fb[o + 2] += (LITC[q + 2] - fb[o + 2]) * a; }
function L_CAP(c, u) { var x, y, i, q, d, a; for (y = 1, i = pI(0, 1); y < 63; y++, i += ST - W) for (x = 0; x < W; x++, i++) { q = B[i]; if (!CAP[q]) continue; d = DD[q]; if (DRY[y * W + x]) continue; a = DD[B[i - ST]] < d ? 0.95 : (d > 3.7 || d < 2.1) && DD[B[i - 2 * ST]] < d ? 0.8 : 0; if (a) blend((y * W + x) * 3, c, a * u); } }
function L_SNOWG(c, c2, u) { /* ground, far bank, hills and village roofs turn white; hollows stay blue */ var x, y, i, g, a; for (y = 34, i = pI(0, 34); y < 64; y++, i += ST - W) for (x = 0; x < W; x++, i++) { g = GND[B[i]]; if (!g) continue; a = g === 4 ? 0.45 : g === 3 ? 0.95 : 0.93; blend((y * W + x) * 3, g === 1 && (y > 60 - 0.03 * x || y === 56) ? c2 : c, a * u); } }
function L_RIM(c, u, sd) { var x, y, i, d; for (y = 3; y < 58; y++) for (x = 1, i = pI(1, y); x < 127; x++, i++) { d = DD[B[i]]; if (d < 1.95 || d < 2.4 && d > 2.1) continue; if (DD[B[i - ST]] < d - 0.4 || DD[B[i + (x < SUNX ? 1 : -1)]] < d - 0.4) blend((y * W + x) * 3, c, u * (d < 2.6 ? 0.4 : d > 4.29 ? 0.42 : 0.8)); } }
function L_SHADE(S, a) { /* cloud shadows sail over river, green and rides */ var x, y, o, q; for (x = 0; x < 760; x++) SHT[x] = 1 - a * (1 - smooth01(m_sin((x / 5 - 10 - S.T * 9) * TAU / 104), -0.25, 0.3)); for (y = 10; y < 64; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { if (DD[B[pI(x, y)]] < 0.95) continue; q = SHT[5 * x + 60 - 2 * (y - 40)]; fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= q * 0.7 + 0.3; } }
function L_LOW(c, a, x0, y0, rx, ry) { var x, y, u, o; for (y = 4; y < 47; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { if (DD[B[pI(x, y)]] > 0.3) continue; u = 1 - m_sqrt((x - x0) * (x - x0) / (rx * rx) + (y - y0) * (y - y0) / (ry * ry)); if (u > 0) blend(o, c, a * m_min(1, u * 1.4)); } }
function L_DISC(cx, cy, R, c, h, a) { var x, y, d, o, q; cx = m_round(cx); cy = m_round(cy); if (a < 0.02) return; for (y = m_max(0, cy - 10); y <= cy + 10 && y < 48; y++) for (x = m_max(0, cx - 10); x <= m_min(127, cx + 10); x++) { d = m_sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)); if (d > R + 3 || !SKYM[B[pI(x, y)]]) continue; o = (y * W + x) * 3; if (d <= R + 0.3) blend(o, c, a); else if (d <= R + 1.8) blend(o, h, a * 0.7); else { q = 1 - 0.1 * a; fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= q * 0.6 + 0.4; } } }
function L_PATCH(cx, cy, c, a) { var x, y, u; for (y = 0; y < 46; y++) for (x = m_ceil(cx - 26); x < cx + 26; x++) { u = 1 - ((x - cx) * (x - cx) + (y - cy) * (y - cy) * 1.6) / 640; if (u > 0 && SKYM[B[pI(x, y)]]) blend((y * W + x) * 3, c, a * u * u); } }
function STARS(S, a) { var i, r = rng(47), x, y, b; for (i = 0; i < 80; i++) { x = m_floor(r() * W); y = m_floor(r() * 40); b = r(); if (inZone(x, y) && b < 0.55) continue; if (m_abs(x - SUNX) < 9 && m_abs(y - SUNY) < 9) continue; if (!SKYM[B[pI(x, y)]]) continue; blend((y * W + x) * 3, STC, a * (0.4 + 0.5 * b) * (0.8 + 0.2 * m_sin(S.T * 0.7 + b * 40))); if (b > 0.93 && !inZone(x, y) && x < 126 && SKYM[B[pI(x + 1, y)]]) blend((y * W + x + 1) * 3, STC, a * 0.5); } }
var TWN = [[47, 44], [49, 45], [66, 44], [68, 45], [70, 44]];
function L_TOWN(S, a, fog) { for (var i = 0; i < TWN.length; i++) { var p = TWN[i], u = smooth01(a, i / 12, i / 12 + 0.3) * (1 - 0.6 * fog), o = pI(p[0], p[1]); if (u > 0.02 && (B[o] === S.M.vil || B[o] === S.M.vil2)) blend((p[1] * W + p[0]) * 3, TW1, u); } }
function L_BOW(v) { var x, y, u; for (y = 6; y < 47; y++) for (x = 26; x < 100; x++) { u = m_sqrt((x - 60) * (x - 60) + (y - 52) * (y - 52)) - 30; if (u >= 0 && u < 7.5) pd2(x, y, 1.35, RBC[m_floor(u / 1.25)], v * 0.6); } }
function RAINBOW(S, w3, dt) { var P = S.P, q, wi = S.wi, ok = wi === 0 || wi === 6; if (WET[WXN[wi]]) { if (P[wi] > 0.5) S.wet = true; } else if (S.wet && P[2] + P[8] + P[9] + P[10] < 0.15) { S.wet = false; if (w3[0] > 0.8 && ok && S.rbt < 0) S.rbt = 0; } if (S.rbt >= 0) { S.rbt += dt; q = !ok || w3[0] < 0.7; if (q) S.rbv = m_max(0, S.rbv - dt * 0.2); else S.rbv = m_min(S.rbv + dt * 0.18, smooth01(S.rbt, 0, 6) * (1 - smooth01(S.rbt, 80, 90))); if (S.rbt > 91 || q && S.rbv <= 0) { S.rbt = -1; S.rbv = 0; } else L_BOW(S.rbv); } }
function gpx(x, y, c, a) { x = m_floor(x); y = m_floor(y); if (x < 0 || y < 0 || x > 127 || y > 63) return; if (GND[B[pI(x, y)]] === 1) blend((y * W + x) * 3, c, a); }
function RIVER(S, T, v, ice, sky, mxw) { var y, i, j, n; for (y = 58; y < 64; y++) { RIVA(m_round(50 - (y - 58) * 8.4 - m_sin(T * 0.5 + y)), mxw); RIVB(0); RIVB(1); RIVB(2); RIVC(y, 1.6 * m_sin(y * 2.1 + T * 0.9) + 0.8 * m_sin(y * 4.7 - T * 1.3), v * (1 - ice), S.M.riv, S.M.wtf); }
  for (i = 0; i < 11; i++) { n = 4 + i % 4 * 2; for (j = 0; j < n; j++) RIVG(S, 40 + (i * 37 + m_floor(T * (1.2 + i % 3 * 0.5))) % 92 + j, 59 + (i * 3) % 5, sky); } }
function RIVA(yy, u) { var o, p = m_max(1, yy - 3) * W * 3, q = m_max(1, yy) * W * 3, r = m_max(1, yy + 3) * W * 3, e, f, g; for (o = 0; o < W * 3; o++) { e = fb[p + o]; f = fb[q + o]; g = fb[r + o]; RRW[o] = (e + f + g) / 3 * (1 - u) + m_max(e, f, g) * u; } }
function RIVB(j) { var x, c = 1e-7, n; for (x = 0; x < 3; x++) c += RRW[x * 3 + j]; for (x = 0; x < W; x++) { if (x + 3 < W) c += RRW[(x + 3) * 3 + j]; if (x > 3) c -= RRW[(x - 4) * 3 + j]; n = m_min(W - 1, x + 3) - m_max(0, x - 3) + 1; RSM[x * 3 + j] = c / n; } }
function RIVG(S, x, y, sky) { rpx(S, x, y, sky, 0.42 * m_sin((x - 38) / 92 * PI)); }
function rpx(S, x, y, c, a) { x = m_floor(x); y = m_floor(y); if (x < 0 || y < 0 || x > 127 || y > 63) return; if (B[pI(x, y)] === S.M.riv) blend((y * W + x) * 3, c, a); }
function WAVE(S, x, y, a, hi) { /* a small wind wave: slanting back, sharp lip */ rpx(S, x, y, hi, a); rpx(S, x + 1, y, hi, a); rpx(S, x - 1, y, hi, a * 0.8); rpx(S, x - 2, y + 1, hi, a * 0.5); rpx(S, x - 3, y + 1, hi, a * 0.35); rpx(S, x + 1, y + 1, NSL, a * 0.3); rpx(S, x, y + 1, NSL, a * 0.3); }
function PUDDLES(S, sky, u, T, ice, lit) { var i, p, x, y, w, c, dy, o, yy; for (i = 0; i < 5; i++) { p = PUD[i]; for (dy = -1; dy <= 1; dy++) { w = p[2] * m_min(1, u) * (dy ? 0.6 : 1) + 1.2 * hsh(i * 3 + dy + 5); for (x = -w; x <= w; x++) { y = p[1] + dy; c = m_abs(x) > w - 1.2 && ice > 0.3 ? ICE : sky; gpx(p[0] + x, y, c, 0.8 * m_min(1, u * 1.5)); if (lit > 0.05 && c === sky) { yy = m_round(50 - dy * 7); o = (yy * W + clamp(m_round(p[0] + x + m_sin(T * 1.4 + dy * 2)), 0, 127)) * 3; gpx(p[0] + x, y, [fb[o], fb[o + 1], fb[o + 2]], lit * 0.9 * m_min(1, u)); } } } } }
function FLOOD(S, a, sky, T) { /* water stands on the green and runs down to the river */ var x, y, n; for (y = 54; y < 62; y++) for (x = 0; x < 110; x++) { n = torn(x * 0.21 + y * 3.1) + 0.5 * torn(x * 0.53 - y * 1.7); if (n < 0.5 - a * 1.3) continue; gpx(x, y, sky, a * S.fda); if (((x - T * 15 + y * 13) % 17 + 17) % 17 < 3) gpx(x, y, WHT, a * 0.5); } }
function bulb(x, y, c, a, dl) { pd2(x, y, dl, c, a); pd2(x + 1, y, dl, c, a); pd2(x, y + 1, dl, c, a); pd2(x + 1, y + 1, dl, c, a * 0.85); }
function HALO(x, y, c, a) { var i, j, o, q; for (j = 0; j < 6; j++) for (i = 0; i < 6; i++) { q = HAF[j * 6 + i] * a; if (q === 0 || x + i < 2 || x + i > 129 || y + j < 2 || DD[B[pI(x + i - 2, y + j - 2)]] >= 3.29) continue; o = ((y + j - 2) * W + x + i - 2) * 3; fb[o] = m_min(255, fb[o] + c[0] * q); fb[o + 1] = m_min(255, fb[o + 1] + c[1] * q); fb[o + 2] = m_min(255, fb[o + 2] + c[2] * q); } }
function POOL1(x, r, a) { if (a > 0.02) for (var h = 0; h < 6; h++) POOLR(x, r, h, a * (1 - h * 0.15)); }
function POOLR(x, r, h, a) { for (var t = -r; t <= r; t++) gpx(x + t, 53 + h, GOLD, a * (1 - m_abs(t) / r)); }
var SHC = [0.1, 0.1, 0.1];
function SHOW(S, i, rad, T, wn) { /* colour of bulb i of 24 at radius rad: three slow figures take turns */
  var p = (T / 14) % 3, a = 0, j, q, e, c, u, r = 0, g = 0, b = 0, w; for (j = 0; j < 3; j++) { q = m_abs(((p - j) % 3 + 4.5) % 3 - 1.5); w = smooth01(0.62 - q, 0, 0.24); if (w <= 0) continue; if (j === 0) { c = BC[m_floor(((i / 24 * 3 - T * 0.12) % 3 + 3) % 3)]; e = 0.8 + 0.2 * m_sin(i / 24 * 3 * TAU - T * 1.6); } else if (j === 1) { c = BC[m_floor(((rad * 0.16 + (i % 6 > 2 ? 1 : 0) - T * 0.35) % 5 + 5) % 5)]; e = 0.82 + 0.18 * m_sin(rad * 0.4 - T * 1.7); } else { c = BC[i % 4 === 0 ? 1 : 0]; e = 0.84 + 0.16 * m_sin(T * 1.1 + (i & 1) * PI); } e = e * wn + (1 - wn) * 0.9; r += c[0] * e * w; g += c[1] * e * w; b += c[2] * e * w; a += w; } a = a || 1; a = 1 / a; SHC[0] = m_min(255, r * a * 1.08 + 6 * wn); SHC[1] = m_min(255, g * a * 1.08 + 6 * wn); SHC[2] = m_min(255, b * a * 1.08 + 6 * wn); return SHC; }
var SHT = new Float32Array(760);
var RBC = RB.map(function (c) { return C(c); });
var RRW = new Float32Array(384), RSM = new Float32Array(384);
var SKZ = null, SKA = null, SKR = null, SKK = -1;
var PUD = [[50, 58.6, 6], [68, 56.4, 6], [98, 56.2, 7], [27, 58.4, 13], [7, 60.6, 7]];
var BLB = [0.1, 0.1, 0.1];
var HAF = [0, 0.5, 0.8, 0.8, 0.5, 0, 0.5, 1, 1.5, 1.5, 1, 0.5, 0.8, 1.5, 0, 0, 1.5, 0.8, 0.8, 1.5, 0, 0, 1.5, 0.8, 0.5, 1, 1.5, 1.5, 1, 0.5, 0, 0.5, 0.8, 0.8, 0.5, 0];
function PLUME(x0, y, L, e, a, lean) { var i, j, h; if (e < 0.03) return; for (i = 0; i < L.length; i++) { h = L[i] * e; for (j = 0; j < h; j++) pd2(x0 + i + (i - L.length / 2) * j * 0.07 + lean * j, y - j, 99, WHT, a * (j > h - 2 ? 0.55 : 0.92) * (hsh(i * 3.1 + j * 1.7 + m_floor(e * 6)) > 0.2 ? 1 : 0.4)); } }
function L_GUST(S, c, a) { /* gusts comb the grass: light bands run over bank, hill and ledges */ var x, y, i, u; for (y = 43; y < 64; y++) for (x = 0, i = pI(0, y); x < W; x++, i++) { u = GND[B[i]]; if (u !== 1 && u !== 2) continue; u = m_sin(x * 0.3 - S.T * 3.1 + y * 0.8) * GU(S, x); if (u > 0.25) blend((y * W + x) * 3, c, a * (u - 0.25)); } }
/* a wide patch of light wanders over grass, river and hills; the machines only catch a little of it */
function L_SWEEP(S, c, a) { var x, y, o, u, d, cx = ((S.T * 7 + 62) % 190) - 32; for (y = 34; y < 64; y++) for (x = m_max(0, m_ceil(cx - 36)), o = (y * W + x) * 3; x < m_min(W, cx + 26); x++, o += 3) { u = (x - cx + (y - 36) * 0.35) / 24; u = 1 - u * u; if (u <= 0) continue; d = DD[B[pI(x, y)]]; if (d < 0.95) continue; blend(o, c, a * u * (d < 2.4 ? 1 : 0.22)); } }
function RIVC(y, w, a, riv, r2) { var x, i = pI(36, y), o = (y * W + 36) * 3, sx; for (x = 36; x < W; x++, i++, o += 3) { if (B[i] !== riv && B[i] !== r2) continue; sx = clamp(m_round(x + w), 0, 127) * 3; fb[o] += (RSM[sx] - fb[o]) * a; fb[o + 1] += (RSM[sx + 1] - fb[o + 1]) * a; fb[o + 2] += (RSM[sx + 2] - fb[o + 2]) * a; } }
function L_FOG(c, v, T, S, M) { /* the higher and the farther, the paler: the top of the wheel is gone, gondolas and train come down out of the white */
  var x, y, i, o, d, a, q, hz, lv = 24 + 7 * m_sin(T * 0.2 + 1); for (i = 0; i < 256; i++) { d = DD[i]; FGA[i] = !(d >= 0.4) ? 0 : d < 0.95 ? 0.5 : d < 1.25 ? 0.9 : d < 1.45 ? 0.82 : d < 1.9 ? 0.74 : d < 2 ? 0.62 : d < 2.39 ? 0.42 : d < 2.6 ? 0.2 : d < 2.8 ? 0.2 : d < 2.9 ? 0.45 : 0.12; }
  for (x = 0; x < W; x++) FGS[x] = 0.1 * m_sin(x * 0.06 + T * 0.24) + 0.05 * m_sin(x * 0.13 - T * 0.17);
  for (y = 0, o = 0; y < 64; y++) { hz = 0.9 * clamp((lv + 14 - y) / 26, 0, 1); for (x = 0, i = pI(0, y); x < W; x++, i++, o += 3) { q = B[i]; a = FGA[q]; if (a === 0) continue; d = DD[q]; if (d < 4.05) a += FGS[x]; if (x > 60 && (d > 2.8 && d < 3.55 || d > 4.29 && y < 40)) a = m_max(a, hz + FGS[x]); a *= v; if (a <= 0) continue; if (a > 0.94) a = 0.94; fb[o] += (c[0] - fb[o]) * a; fb[o + 1] += (c[1] - fb[o + 1]) * a; fb[o + 2] += (c[2] - fb[o + 2]) * a; } } }
/* flashes come from fixed places inside the cloud at uneven times: [x, y, pause before, bolt] */
var FLA = [[42, 5, 1.4, 0], [45, 23, 2.4, 1], [33, 14, 0.9, 0], [54, 12, 2.2, 0], [40, 20, 1.3, 1], [50, 4, 1.9, 0], [54, 24, 2.5, 0]];
/* the far thundercloud: the shared storm front in flat paper tones, only where sky shows; S.dfa fades sun and moon out behind it */
var SKYMASK = new Uint8Array(128 * 64);
function FRONT(S, M, w3, T, dt) { var f = S.sfr || (S.sfr = STORMF.make({ id: 'fairground', x0: 0, x1: 128, y1: 40, top: 0, base: 24, ground: 36, size: 'wide', free: [8, 62], light: 1, from: -1, levels: 6, haze: 0 })), x, y, i, j, c; STORMF.step(f, smooth01(S.Ld[11], 0, 0.45), T); S.dfa = S.dfa === undefined ? (f.on ? 0 : 1) : clamp(S.dfa + (f.on ? -dt : dt) / 1.5, 0, 1); if (!f.on) return; for (y = 0, j = 0; y < 40; y++) for (x = 0, i = pI(0, y); x < 128; x++, i++, j++) SKYMASK[j] = SKYM[B[i]];
  c = [5, 2, 1, 3, 4].map(function (n) { return PCOL('th' + n, S, w3); }); c.push(mix(c[4], '#ffffff', 0.45)); STORMF.draw(f, fb, 128, 64, w3, [SCOL('s', S, w3), SCOL('g', S, w3)], c, SKYMASK); }
function FLASH(S, M, dt, Q, w1) { var a = Q[11] + 0.35 * Q[4], q = 0, c; S.fsh = 0; if (a > 0.05) { if (S.lf > 0) { S.lf += dt; q = m_max(smooth01(S.lf, 0, 0.3) * (1 - smooth01(S.lf, 0.4, 0.8)) * 0.6, smooth01(S.lf, 0.7, 1.1) * (1 - smooth01(S.lf, 1.2, 2.4))) * a; if (S.lf > 2.4) { S.lf = 0; S.lfi = (S.lfi + 1) % 7; S.lft = FLA[S.lfi][2] + 1; } } else { S.lft -= dt; if (S.lft < 0) S.lf = 0.001; } if (S.sfr.on) q = S.sfr.flash * 0.9; S.fsh = q; if (q > 0.02) { c = C(w1 > 0.5 ? '#fff0c8' : '#f8f4ff'); L_LOW(c, q * 0.36, 44, 34, 46, 26); L_RIM(c, q * 0.75); } } else { S.lf = 0; S.lfi = 0; S.lft = 2.2; } }
function SHD(x, y, w, len, a, dir) { for (var i = 0, j, p; i < len; i++) for (j = -w; j <= w; j++) { p = x + dir * i * 0.7 + j; gpx(p, y + 1 + i * 0.45, NSL, a * (1 - i / (len + 2)) / 1.6); } }
function SHADOWS(S, w3) { /* the light stands low in the gap, so shadows fall towards us and outwards */
  var open = S.dsc[2], len = 2 + 7 * w3[1] + 4 * w3[2], a = open * (0.24 + 0.14 * w3[1] + 0.06 * w3[2]) * (1 - S.rbh), x, i; if (a < 0.03) return;
  SHD(54, GL, 5, len, a, 0); SHD(63, GL - 1, 0, len, a, 0.3); for (x = 0; x < 10; x++) for (i = 0; i < len; i++) gpx(x - i * 0.9, 55 + i, NSL, a * 0.9 * (1 - i / (len + 3)));
  for (x = 13 - w3[1] * 4; x < 46; x++) for (i = 0; i < len; i++) gpx(x - i * 0.8, 55 + i, NSL, a * 0.9 * (1 - i / (len + 3))); for (x = 80; x < 126; x++) for (i = 0; i < 3; i++) gpx(x + i, 55 + i, NSL, a * 0.7 * (1 - i / 4)); }
function RIVX(S, M, T, dt, sky, hi, w1, w2, dc) { var P = S.P, G = S.G, x, y, i, u, w;
  u = S.wd * (1 - P[11]) * (1 - 0.7 * P[4]); if (u > 0.05) for (i = 0; i < 9; i++) { x = ((i * 31 + T * (9 + i % 3 * 2)) % 104) + 34; y = 59 + (i * 7) % 5; WAVE(S, x, y, u * m_sin(((x - 34) / 104) * PI), hi); }
  if (S.wtl > 0.2) for (x = 58; x < 127; x++) { for (y = 53; y < 63 && B[pI(x, y)] !== M.wtf; y++); if (y > 62) continue; w = SAW((x + T * -8) / 17); wpx(M, x, y, hi, 0.4 + 0.5 * P[4] * (w > 0.6 ? 1 : 0.3)); if (((x + T * 9) % 13 + 13) % 13 < 5) wpx(M, x, y + 2, hi, 0.4); if (P[4] > 0.1 && w > 0.82) { wpx(M, x, y + 1, WHT, P[4] * 0.7); if (hsh(x * 1.7 + m_floor(T * 3)) > 0.5) pd2(x - 1, y - 1, 4.58, WHT, 0.7 * P[4]); } }
  if (G[3] > 0.05 || G[10] > 0.05) { u = G[3] * 0.85 + G[10] * 0.4; for (x = 36; x < W; x++) for (y = 57; y < 64; y++) if (y < sh(x) + 1 + 2.4 * torn(x * 0.31 + 5) + 2.6 * G[3]) rpx(S, x, y, ICE, u); } }
function wpx(M, x, y, c, a) { x = m_floor(x); y = m_floor(y); if (x < 0 || y < 0 || x > 127 || y > 63 || B[pI(x, y)] !== M.wtf) return; blend((y * W + x) * 3, c, a); }

/* ---- the bulbs ---- */
var HAW = null;
function SOFT(x, y, c, a) { /* in fog every bulb is a soft ball of light */ var i, j, o, q; if (!HAW) { HAW = new Float32Array(121); for (j = 0; j < 11; j++) for (i = 0; i < 11; i++) { q = 1 - m_sqrt((i - 5) * (i - 5) + (j - 5) * (j - 5)) / 5.4; HAW[j * 11 + i] = q > 0 ? q : 0; } } for (j = 0; j < 11; j++) for (i = 0; i < 11; i++) { q = HAW[j * 11 + i] * a; if (q === 0 || x + i < 5 || x + i > 132 || y + j < 5 || y + j > 68) continue; o = ((y + j - 5) * W + x + i - 5) * 3; fb[o] += (m_min(255, c[0] * 0.8 + 60) - fb[o]) * q; fb[o + 1] += (m_min(255, c[1] * 0.8 + 60) - fb[o + 1]) * q; fb[o + 2] += (m_min(255, c[2] * 0.8 + 60) - fb[o + 2]) * q; } }
/* a storm shuts the lights off row by row from the top, and they come back from below: 1 lit, 0 dark at height y */
function ROW(S, y) { return S.cut < -9 ? 1 : smooth01(y - S.cut, 0, 4); }
function ONE(S, x, y, c, u, dl, dk, z, h) { u *= ROW(S, y); if (u < 0.03) return; x = m_round(x); y = m_round(y); if (z > 0.03) { SOFT(x, y, c, 0.4 * u * z); u *= 1 - 0.45 * z; } bulb(x, y, c, u, dl); if (dk > 0.1) HALO(x, y, c, u * dk * h); }
function BULBS(S, M, T, dk, wn) { var i, j, a, r, u, an = S.wa, c, g0 = 1e-7, g1 = 1e-7, g2 = 1e-7, z = S.fogv, p, n, sh_ = wn + 0.6 * (dk - wn), si, co, h;
  if (S.bw > 0.01) {
    if (dk > 0.1) for (i = 0; i < 16; i++) { a = an + i * STEP / 2; si = m_sin(a); co = m_cos(a); for (r = 5; r < WR - 2; r += 1) { if (i & 1) continue; h = 0.55 + 0.45 * m_sin(r * 0.3 - T * 1.5 + (i & 2)); c = SHOW(S, i * 1.5, r, T, 1); j = WY + r * co; if (j < 0) continue; pd2(m_round(WX + r * si), m_round(j), 3.09, c, S.bw * dk * h * 0.85 * ROW(S, j) * (1 - 0.7 * z)); } }
    for (i = 0; i < 32; i++) { if (i % 4 === 0) continue; a = an + i * TAU / 32; j = WY + WR * m_cos(a) - 0.5; if (j < -1) continue; u = clamp(S.bw * 34 - i, 0, 1); if (u < 0.02) continue; c = SHOW(S, i * 0.75, WR, T, sh_); BLB[0] = c[0] + (255 - c[0]) * 0.12 * dk; BLB[1] = c[1] + (255 - c[1]) * 0.12 * dk; BLB[2] = c[2] + (255 - c[2]) * 0.12 * dk; ONE(S, WX + WR * m_sin(a) - 0.5, j, BLB, u, 3.29, dk, z, 0.12); g0 += c[0]; g1 += c[1]; g2 += c[2]; }
    for (i = 0; i < 8; i++) { a = an + i * STEP; ONE(S, WX + 14 * m_sin(a) - 0.5, WY + 14 * m_cos(a) - 0.5, SHOW(S, i * 3, 14, T, sh_), clamp(S.bw * 34 - i * 4, 0, 1) * dk, 3.19, dk, z, 0.08); }
    u = S.bw * dk * 0.22 * (1 - 0.4 * z) * S.rwm; if (u > 0.02) warm(WX, WY, 34, u, [g0 / 22, g1 / 24, g2 / 24]); }
  if (S.bc > 0.01) { an = S.ca; for (i = 0; i < 12; i++) { a = an + (i + 0.5) * TAU / 12; if (m_cos(a) < 0.12) continue; ONE(S, CX + 17 * m_sin(a) - 0.5, 35, BC[(i + m_floor(dk > 0.5 ? T * 1.2 : 0)) % 2 ? 0 : 3], clamp(S.bc * 13 - i, 0, 1), 3.9, dk, z, 0.06); } u = S.bc * ROW(S, 36); warm(CX, 44, 20, (0.07 + 0.08 * dk) * u, '#ff9c50'); if (dk > 0.1) warm(CX, 27, 15, 0.12 * dk * u, '#ff8060'); }
  if (S.bs > 0.01) { for (n = 1; n < 2; n++) for (i = 0; i < FST[n][5]; i++) { p = fpt(S, n, (i + 0.5) / FST[n][5]); h = 0.55 + 0.45 * smooth01(m_sin(T * 2.4 - (i + n * 4) * 1.05), -0.3, 0.6); ONE(S, p[0] - 0.5, p[1] + 1, BC[(i + n * 2) % 5], clamp(S.bs * 9 - i - (n - 1) * 4, 0, 1) * h, 4.2, dk, z, 0.12); }
    for (i = 0; i < 8; i++) { h = 0.4 + 0.6 * smooth01(m_sin(T * 1.9 - i * 0.8), -0.3, 0.6); ONE(S, i & 1 ? 8 : -0.5, 30 + i * 3, BC[i & 1 ? 0 : 1], clamp(S.bs * 9 - i, 0, 1) * h, 2.9, dk, z, 0.07); }
    for (i = 0; i < 5; i++) ONE(S, 48 + i * 3 - (i > 3 ? 1 : 0), 45, BC[i % 2 ? 0 : 3], clamp(S.bs * 6 - i, 0, 1) * (i % 2 ? 0.9 : 0.75) * 0.9, 4.22, dk, z, 0.05);
    u = S.bs * m_max(0.45, ROW(S, 46)); RECT(M.cgl, 50, 46, 8, 4, [255, 196, 108], 0.75 * u); warm(54, 48, 13, (0.08 + 0.17 * dk) * u, '#ffa050'); if (dk > 0.05) warm(4, 40, 12, 0.13 * dk * S.bs * ROW(S, 40), '#ff9050'); }
  /* the coaster rail: a run of light goes round with the night */
  if (dk > 0.1) for (i = 8; i < TLEN; i += 7) { p = tat(i); if (i > TPARK - 4 || i < 10) continue; h = 0.35 + 0.65 * smooth01(m_sin(i * 0.12 - T * 2), 0, 0.8); pd2(m_round(p[0]), m_round(p[1]) + 1, p[5] ? 4.51 : 2.0, BC[(i / 7 | 0) % 2 ? 0 : 1], h * dk * m_max(S.bw, S.bs) * ROW(S, p[1])); if (p[5]) pd2(m_round(p[0]) + 1, m_round(p[1]) + 1, 4.51, BC[(i / 7 | 0) % 2 ? 0 : 1], h * dk * m_max(S.bw, S.bs) * ROW(S, p[1]) * 0.8); }
  /* the lamp on the mast burns through everything */
  a = m_max(S.bs, S.P[4]); if (a > 0.02) { i = 66 + 3.4 * m_sin(S.lsw); j = 38 + 3.4 * m_cos(S.lsw); for (n = -3; n < 4; n++) for (r = -3; r < 4; r++) if (B[pI(m_round(i) + r, m_round(j) + n)] === M.lmg) blend(((m_round(j) + n) * W + m_round(i) + r) * 3, [255, 236, 160], a); if (z > 0.03) SOFT(m_round(i), m_round(j), BC[0], 0.6 * z * a); warm(i, j, m_round(10 + 8 * S.P[4]), a * (0.08 + 0.22 * dk + 0.12 * S.P[4]), '#ffb050'); } }
function RECT(m, x0, y0, w, h, c, a) { for (var y = y0; y < y0 + h; y++) for (var x = x0; x < x0 + w; x++) if (B[pI(x, y)] === m) blend((y * W + x) * 3, c, a); }
function LIGHTS(k, S, M, dk) { var dt = k.dt, pg = S.wi, h = S.H, a, T = S.T, wn = k.w3[2], u, sh_ = 0, q;
  if (S.P[6] > 0.05 && h === 0) sh_ = smooth01(1 - SHT[5 * 88 + 60], 0.05, 0.2) * S.P[6]; /* partly: when a cloud shadow lies on the wheel, its bulbs come on */
  S.bw = ap(S.bw, m_max(BUW[pg][h], sh_), dt / (sh_ > 0 || pg === 6 ? 1.6 : 6)); q = S.P[6] > 0.05 && h === 0 ? smooth01(1 - SHT[5 * CX + 60], 0.05, 0.2) * S.P[6] : 0; S.bc = ap(S.bc, m_max(BUC[pg][h], q), dt / (pg === 6 ? 1.6 : 5)); S.bs = ap(S.bs, BUS[pg][h], dt / 5);
  /* storm: 7 s lit, 6 s of shutting, 9 s dark, then back */
  if (S.P[4] > 0.4) { S.stm = (S.stm + dt) % 26; u = S.stm; S.cut = u < 7 ? -10 : u < 13 ? -10 + 70 * (u - 7) / 6 : u < 22 ? 60 : 60 - 70 * (u - 22) / 4; } else { S.stm = 5; S.cut = S.cut === undefined ? -10 : ap(S.cut, -10, dt * 14); } S.rwm = 0.5 * ROW(S, 10) + 0.5 * ROW(S, 34);
  a = 0.3 + 0.6 * dk; L_IN(S.bw * a * S.rwm, S.bc * (0.55 + 0.4 * dk) * m_max(0.15, ROW(S, 36)), S.bs * (0.55 + 0.4 * dk) * m_max(0.4, ROW(S, 42)));
  if (dk > 0.05) { POOL1(29, 24, S.bc * dk * 0.5 * ROW(S, 44)); POOL1(91, 30, S.bw * dk * 0.42 * S.rwm); POOL1(58, 14, S.bs * dk * 0.45); POOL1(4, 12, S.bs * dk * 0.4 * ROW(S, 44)); }
  SNOWS(k, S, dk); BULBS(S, M, T, dk, wn); }
function SNOWS(k, S, dk) { /* snow on rides and roofs, a little warm where the bulbs shine on it */ var u = smooth01(S.sno, 0.1, 0.95), c = S.snc, w = 0.3 * dk, d, hi = S.hic; c = [c[0] + (255 - c[0]) * w * 1.5, c[1] + (236 - c[1]) * w * 1.2, c[2] + (214 - c[2]) * w * 0.4]; d = [c[0] * 0.87, c[1] * 0.89, c[2] * 0.97]; if (u > 0.01) L_CAP(c, u); ROOFS(S, k.dt, [c, d], hi); }
/* fireworks from behind the hills: slow drooping sprays, three to a round. x, y, reach, colours, start */
var FWK = [[43, 11, 8, 0, 1], [64, 10, 9, 1, 4.4], [84, 9, 11, 2, 7.6], [119, 8, 9, 3, 12.4], [40, 12, 9, 4, 15.6]], FWC = [['#ffe08c', '#ff9c5c'], ['#8cf0ff', '#6ca4ff'], ['#ff9cd0', '#e86cff'], ['#c8ff9c', '#5ce0b0'], ['#fff0c0', '#ff708c']];
function FIREW(S, dk, w1, w2) {
  var a = (S.P[0] + S.P[6] * 0.9) * (w1 + w2), u, i, j, n, f, t, r, x, y, c, q, e, an, T = S.T; if (a < 0.05) return; u = (T + 13) % 24;
  for (i = 0; i < 5; i++) { f = FWK[i]; t = u - f[4]; if (t < 0 || t > 4.2) continue; c = FWC[f[3]]; if (t < 1) { y = 44 - (44 - f[1]) * (1 - (1 - t) * (1 - t)); for (j = 0; j < 5; j++) pd2(f[0], y + j, 0.95, c[0], a * (0.9 - j * 0.18)); continue; }
    t -= 1; r = f[2] * (1 - m_exp(-t * 2.4)); e = 1 - smooth01(t, 1.2, 3.2); n = 17; for (j = 0; j < n; j++) { an = (j + 0.5 * hsh(j * 5.1 + i)) * TAU / n; q = 0.45 + 0.75 * hsh(j * 3.3 + i * 7); for (x = 0; x < 6; x++) { y = r * q * (1 - x * 0.13); pd2(f[0] + y * m_cos(an), f[1] + y * m_sin(an) * 0.9 + m_max(0, t - x * 0.14) * m_max(0, t - x * 0.14) * 1.3, 0.95, c[x > 2 ? 1 : 0], (f[0] < 60 ? 0.8 : 1) * a * e * (1 - x * 0.14)); } }
    L_PATCH(f[0], f[1], C(c[0]), a * e * 0.3 * m_min(1, t * 2)); } }
/* steam and the great puff of the popcorn cart: one plume with torn edges, laid over by the wind */
function PUFF(S, k, c, a) {
  var j, y, x, w, T = S.T, wn = 0.12 + 1.5 * S.gst * (0.4 + 0.8 * GU(S, 54)), u = T % 9, b = smooth01(u, 0, 1) * (1 - smooth01(u, 2.4, 5.5)), cx, h, n = 9 + m_round(8 * b), i, q;
  for (j = 0; j < n; j++) { y = 39 - j * (1 - 0.4 * m_min(1, S.gst)); cx = 54 + wn * m_pow(j, 1.15) * 0.6 + (0.2 + 0.07 * j) * m_sin(T * 1.2 - j * 0.45); w = 0.5 + j * (0.12 + 0.16 * b); h = m_floor(j - T * 5); for (x = m_round(cx - w - hsh(h * 1.7)); x <= cx + w + hsh(h * 2.9); x++) pd2(x, y, 4, c, a * (0.5 + 0.5 * b) * (1 - j / n) * (0.7 + 0.3 * hsh(h * 3.1 + x))); }
  if (u < 0.7 && !W3.strip && S.gst < 1.2 && S.P[2] + S.P[8] + S.P[9] + S.P[10] < 0.3 && rU() < k.dt * 13) S.pf.push({ x: 54 + rR(-1, 1), y: 39, vx: rR(-9, 9) + 10 * S.gst, vy: rR(-32, -18), t: E7 });
  for (i = S.pf.length - 1; i >= 0; i--) { q = S.pf[i]; q.t += k.dt; q.vy += 60 * k.dt; q.x += q.vx * k.dt; q.y += q.vy * k.dt; if (q.y > 56) { S.pf.splice(i, 1); continue; } pd2(q.x, q.y, 99, '#fffbe8', 1); pd2(q.x + 1, q.y, 99, '#ffe9a8', 1); pd2(q.x, q.y + 1, 99, '#ffe9a8', 0.9); } }
/* roofs: rain runs down in bright threads; snow lies on them until a slab lets go, slides over the eaves and falls */
function ROOFS(S, dt, c, hi) {
  var n, j, x, y, w = S.P[2] * 0.6 + S.P[8] * 0.85 + S.P[4] * 0.5, sn = m_max(S.G[3], 0.6 * S.G[10]), sl = S.G[10] > S.G[3], q, h, cx, y0, L, a, t, s;
  for (n = 0; n < 2; n++) { h = n ? 6 : 15; cx = n ? 4 : CX; y0 = n ? 20 : RFY; q = S.rs[n];
    if (w > 0.03) for (x = 0; x < (n ? 3 : 7); x++) for (j = 0; j < 3; j++) { y = m_floor(S.T * (7 + hsh(x + n) * 3) + hsh(x * 3.1 + n) * 20) % (h + 5) - j; if (y < 1 || y >= h) continue; L = n ? m_round(y * 0.95) : RFW[y]; t = (x + 0.5) / (n ? 3 : 7) * 2 - 1; pd2(cx + t * L, y0 + y, 3.81, hi, w * (0.9 - j * 0.22)); }
    if (sn < 0.02) { q.s = -1; q.c = 1; continue; } if (sn > 0.55) q.t -= dt * (sl ? 1.4 : 1); if (q.t < 0 && q.s < 0) { q.s = 0; q.t = 17 + n * 5; }
    if (q.s >= 0) { q.s += dt / 1.6; L = n ? 5 : 16; if (q.s > 0.3 && q.s < 0.95 && rU() < dt * 40 && !W3.strip) for (j = 0; j < 3; j++) S.sp2.push({ x: cx + (rU() < 0.5 ? -1 : 1) * (L + rR(0, 2)), y: y0 + h + 1, vx: rR(-5, 5), vy: rR(0, 6), t: E7, c: sl ? '#d8dcec' : '#ffffff' }); if (q.s >= 1) { q.s = -1; q.c = 0; } } else q.c = m_min(1, q.c + dt / 9);
    s = q.s >= 0 ? q.s * q.s * (h + 1) : 0; for (j = 0; j < h; j++) { if (j < s) continue; L = n ? m_round(j * 0.95) : RFW[j]; a = (q.s >= 0 ? 1 : q.c) * sn * 0.94; for (x = -L; x <= L; x++) { t = hsh(m_floor((x + 30) / 3) * 1.9 + m_floor(j / 3) * 2.7 + n); if (sl ? t < 0.4 : t < 0.12 && j > h - 5) continue; if (DD[B[pI(cx + x, y0 + j)]] > 3.81) continue; blend(((y0 + j) * W + cx + x) * 3, x > L * 0.3 ? c[1] : c[0], a); } } } }
function POST(k, S, M) {
  var Q = S.W, P = S.P, G = S.G, w3 = k.w3, T = S.T, dt = k.dt, a, u, c, q, dk = 1 - w3[0], wn = w3[2], w1 = w3[1], off = W3.strip, pg = S.wi, dc, hc, sky, x, hi = C(dk > 0.5 ? '#c4dcf4' : '#ffffff'); EDGE = EDGE_; if (!SKYM) TABLES(M); S.fogv = Q[7];
  dc = MIX3(function (i, h) { return h === 1 ? mix(SC[WXN[i]][1].g, '#ffffff', 0.3) : h === 2 ? mix(SC[WXN[i]][2].g, '#fffbe8', i === 7 ? 0.3 : 0.8) : C('#fffdee'); }, S, w3); hc = SCOL('g', S, w3); sky = SCOL('s', S, w3);
  a = (Q[0] + Q[6] * 0.75 + Q[5] * 0.8 + Q[3] * 0.3 + Q[11] * 0.4) * smooth01(wn, 0.5, 1); if (a > 0.03) STARS(S, a);
  if (w1 > 0.02) L_LOW(hc, w1 * (0.4 + 0.3 * S.dsc[4]), SUNX, 43, 54, 20); if (wn > 0.02) L_LOW(hc, wn * 0.42 * (1 - S.dsc[4]), SUNX, 43, 60, 13);
  FRONT(S, M, w3, T, dt); if (S.dsc[1] < 50) L_DISC(S.dsc[0], S.dsc[1], 4.7 + 1.2 * w1, dc, hc, S.dsc[2] * S.dfa); if (S.dsc[3] < 50) L_DISC(SUNX, S.dsc[3], 4.4, dc, hc, S.dsc[2] * S.dfa);
  if (!off) FIREW(S, dk, w1, wn);
  c = MIX3(function (i, h) { return h === 0 ? [250, 252, 255] : mix('#ffffff', SC[WXN[i]][h].s, h === 1 ? 0.36 : 0.42); }, S, w3); S.snc = c; S.hic = hi; q = [c[0] * 0.87, c[1] * 0.9, c[2] * 0.98]; u = smooth01(S.sno, 0.1, 0.95); if (u > 0.01) { L_SNOWG(c, q, u); }
  if (P[5] + P[4] > 0.05) L_GUST(S, hc, 0.5 * P[5] + 0.3 * P[4]);
  if (Q[6] > 0.02) L_SHADE(S, Q[6] * (0.32 * w3[0] + 0.14 * w1 + 0.2 * wn)); u = (P[1] + 1.1 * P[11]) * (0.42 * w3[0] + 0.3 * w1 + 0.2 * wn); if (u > 0.02) L_SWEEP(S, hc, u);
  a = Q[0] + Q[5] + Q[6] * 0.9 + Q[3] * 0.8 + Q[9] * 0.4 + Q[1] * 0.2; u = a * (w1 * 0.66 + wn * 0.3) + Q[11] * (0.26 + 0.24 * w1); if (u > 0.02) L_RIM(dc, m_min(0.8, u));
  if (!off) FLASH(S, M, dt, Q, w1);
  RAINBOW(S, w3, dt); S.tl = ap(S.tl, S.H || pg === 4 ? 1 : 0, dt / 9); SHADOWS(S, w3);
  S.fda = 0.7 - 0.25 * wn; if (G[8] + 0.5 * G[4] > 0.05) FLOOD(S, G[8] + 0.5 * G[4], [sky[0] * 0.8, sky[1] * 0.88, sky[2] * 0.94], T);
  if (Q[7] > 0.02) { L_FOG(PCOL('sk1', S, w3), Q[7], T, S, M); x = S.dsc[1] < 50 ? S.dsc[1] : S.dsc[3]; L_PATCH(SUNX, x, dc, Q[7] * (w3[0] * 0.75 + w1 * 0.55 + wn * 0.3)); }
  if (S.tl > 0.02) L_TOWN(S, S.tl, Q[7]);
  LIGHTS(k, S, M, dk);
  c = [m_min(255, sky[0] * 0.35 + 158), m_min(255, sky[1] * 0.35 + 154), m_min(255, sky[2] * 0.35 + 150)]; PUFF(S, k, dk > 0.3 ? [c[0] * 0.95, c[1] * 0.85, c[2] * 0.85] : c, 0.8 * (1 - 0.7 * P[4] - 0.5 * P[8]));
  u = G[2] + G[8] + 0.7 * G[10] + 0.4 * G[9] + 0.5 * G[4]; if (u > 0.05) PUDDLES(S, [sky[0] * 0.92, sky[1] * 0.94, sky[2]], u, T, G[10], dk);
  c = [m_min(255, sky[0] * 0.7 + 76), m_min(255, sky[1] * 0.7 + 76), m_min(255, sky[2] * 0.7 + 76)]; RIVER(S, T, 0.36 + 0.2 * w1 + 0.4 * wn, 0.5 * G[3], c, 0.8 * dk); RIVX(S, M, T, dt, sky, c, w1, wn, dc);
  u = P[2] * m_min(1, G[2] * 1.4); if (u > 0.05 && !off) MIRR(S, T, u * (0.9 - 0.15 * wn), dk);
  FALL(k, S, M, dk, hi);
}
function wetp(x, y) { x = m_floor(x); y = m_floor(y); return x < 0 || y < 0 || x > 127 || y > 63 || !DRY[y * W + x]; }
function ongon(x, y) { /* drops break on the gondola roofs instead of passing before the windows */ var q; x = m_floor(x); y = m_floor(y); if (x < 60 || y < 0 || x > 127 || y > 63) return false; q = DD[B[pI(x, y)]]; return q > 3.44 && q < 3.55; }
function F_RAIN(k, S, sl, am, len, hi, shc) { var P = S.P, dt = k.dt, i, j, r, x, y, D, g;
  for (i = 0; i < 110; i++) { r = S.rn[i]; if (!r.on && r.y > 0 && am < 0.01) continue; r.y += dt * (62 + 34 * P[8] + 24 * P[4]) * r.s; r.x += dt * sl * 70; g = r.d ? floorAt(r.x, r.d - 1) : 62; if (r.y > g) { if (r.on && r.d && r.y > 4 && rU() < 0.8) S.rg.push([r.x + E7, m_min(62, g), 0]); r.y = -6 - rU() * 10; r.x = rR(-30 * sl - 6, 130); r.on = rU() < am; } if (!r.on) continue; D = r.d ? 99 : 1.9; for (j = 0; j < len; j++) { x = r.x - sl * j; y = r.y - j; if (!wetp(x, y) || y < 18 && x < 62 && i % 2 || ongon(x, y)) continue; pd2(x + 1, y, D, shc, 0.16); pd2(x, y, D, hi, (r.d ? 0.72 : 0.4) * (j > len - 3 ? 0.55 : 1)); } } }
function F_RING(S, dt, hi) { var i, a, u, q; for (i = S.rg.length - 1; i >= 0; i--) { q = S.rg[i]; q[2] += dt; if (q[2] > 0.45) { S.rg.splice(i, 1); continue; } a = 1 - q[2] / 0.45; u = 1 + m_round(q[2] * 5); y = q[1] - 1 - (q[2] < 0.25 && q[1] < 58 ? 1 : 0); pd2(q[0] - u, y, 99, hi, a * 0.7); pd2(q[0] + u, y, 99, hi, a * 0.7); } var y; }
function F_SNOW(k, S, am) { var P = S.P, dt = k.dt, i, r, x, q, T = S.T; for (i = 0; i < 60; i++) { r = S.fk2[i]; if (!r.on && r.y > 0 && am < 0.01) continue; r.y += dt * (4 + r.d * 5) * (1 + P[10] * 1.6); r.x += dt * (k.wf * 9 + P[10] * 4); if (r.y > floorAt(r.x, r.d * 2)) { r.y = -3 - rU() * 6; r.x = rR(-10, 128); r.on = rU() < am; } if (!r.on) continue; x = r.x + m_sin(T * 0.8 + r.ph) * 2.2; if (!wetp(x, r.y) || !wetp(x + 1, r.y + 1)) continue; q = r.d > 0.5; pd2(x, r.y, q ? 99 : 2.99, '#ffffff', 0.95); if (q) { pd2(x + 1, r.y, 99, '#ffffff', 0.95); pd2(x, r.y + 1, 99, '#f0f4ff', 0.9); pd2(x + 1, r.y + 1, 99, '#d8e2f8', 0.9); } } }
function F_SPL(S, dt, hi) { var i, q; for (i = S.sp2.length - 1; i >= 0; i--) { q = S.sp2[i]; q.t += dt; q.vy += 70 * dt; q.x += q.vx * dt; q.y += q.vy * dt; if (q.t > 0.9 || q.y > 57) { S.sp2.splice(i, 1); continue; } pd2(q.x, q.y, 99, q.c || hi, 1 - q.t * 0.8); } }
function F_BITS(S, dt) { /* paper bags, sweet papers and leaves race across the green */ var a = S.P[5] + 0.7 * S.P[4], i, q, y; if (a > 0.1 && rU() < dt * 3.4 * a && S.lf2.length < 12) S.lf2.push({ x: -3, y: rR(30, 54), t: rR(0, 5), c: ['#ff7c94', '#fff8e8', '#ffd450', '#8cd46c'][m_floor(rU() * 3.99)], s: rR(0.8, 1.25), b: rU() > 0.6 ? 1 : 0 }); for (i = S.lf2.length - 1; i >= 0; i--) { q = S.lf2[i]; q.t += dt; q.x += dt * 34 * q.s; y = q.y - 5 * m_sin(q.t * 1.4 * q.s); if (q.x > 130) { S.lf2.splice(i, 1); continue; } pd2(q.x, y, 3.9, q.c, 1); pd2(q.x + 1, y, 3.9, q.c, 1); if (q.b || m_sin(q.t * 7) > 0) pd2(q.x, y + 1, 3.9, q.c, 1); if (q.b) pd2(q.x + 1, y + 1, 3.9, q.c, 0.8); } }
function floorAt(x, d) { x = clamp(m_floor(x), 0, 127); return TOPY[x] > 50 || x > 65 && d > 0.6 ? (x > 58 ? 56 + d * 3 : 56 + d * 2) : TOPY[x]; }
/* where roofs overflow in thin broken streams: x, y, way out, foot */
var SPT = [[10, 27, 1, 55], [12, 36, -1, 54], [19, 38, 0, 53], [39, 38, 0, 53], [46, 36, 1, 55], [60, 45, 1, 55], [15, 38, 0, 54], [24, 38, 0, 53], [29, 38, 0, 53], [34, 38, 0, 53], [43, 38, 0, 54], [47, 45, -1, 55]];
function F_GUT(S, dt, a, hi, m) { var s, n, y, x, u, T = S.T; for (n = 0; n < (S.P[8] > 0.3 ? 12 : 6); n++) { s = SPT[n]; for (y = s[1]; y < s[3]; y++) { u = ((y - T * 52 + n * 7) % 11 + 11) % 11; if (u > m * a + 1) continue; x = s[0] + s[2] * m_round(m_sqrt((y - s[1]) / 10)); pd2(x, y, 99, hi, 0.85); if (u < 3) pd2(x + 1, y, 99, hi, 0.45); } if (rU() < dt * 8 * a * m / 6) S.sp2.push({ x: s[0], y: s[3] - 1, vx: rR(-12, 12), vy: rR(-22, -8), t: E7 }); } }
function BOWW(x, y, n, e) { /* a bow wave: solid at the foot, torn into tongues that curl forward */ var i, j, h, w = n + 3; for (j = 0; j < n * e; j++) { h = j / (n * e); for (i = 0; i < w * (1 - 0.85 * h); i++) if (h < 0.45 || hsh(i * 2.3 + m_floor(j / 2) * 1.9) > 0.15 + 0.45 * h) pd2(x - 3 - h * h * n * 0.8 + i + h * 3, y - j, 99, i < 2 + j % 2 || h > 0.7 ? '#ffffff' : i % 5 === (j >> 1) % 5 ? '#e4f8fc' : '#94d0dc', 0.9); } }
/* the train throws water where the river stands over the rail, and snow before the plough */
function F_TRAIN(S, dt, hi) {
  var p, i, u, v, n, d; if (!S.car || !S.car[0][5]) return; p = S.car[0]; v = clamp((S.tv - 6) / 26, 0, 1); if (v < 0.03) return;
  u = S.P[8]; if (u > 0.05 && p[1] > 54) for (i = 0; i < 3; i += 2) { d = S.car[i]; if (!d[5] || d[1] < 54.5) continue; BOWW(m_round(d[0]) - (i ? 2 : 6), 60, i ? 5 : 10, u * (0.35 + v)); }
  if (u > 0.2 && p[1] > 55 && rU() < dt * 40) S.sp2.push({ x: p[0] - 5, y: 57, vx: rR(-34, 4), vy: rR(-34, -14), t: E7 });
  if (S.plow && p[1] > 20) { n = S.G[3] + 0.4 * S.G[10]; for (i = 0; i < 2; i++) if (rU() < dt * 60 * n) S.sp2.push({ x: p[0] - 6 * m_cos(p[2]) - 1, y: p[1] + 6 * m_sin(p[2]) - 2, vx: rR(-26, -2), vy: rR(-24, -4), t: E7, c: '#ffffff' }); }
  if (S.P[2] + S.P[10] > 0.2 && rU() < dt * 16) S.sp2.push({ x: p[0] - 3, y: p[1] - 1, vx: rR(-20, 6), vy: rR(-16, -6), t: E7 }); }
var ICX = [[13, 37], [17, 38], [23, 38], [35, 38], [41, 38], [45, 37], [48, 46], [53, 46], [59, 46], [1, 27], [8, 27], [106, 52], [112, 42], [118, 42], [84, 59], [72, 59]];
function F_ICE(S, a, hi) { var i, j, q, u, p; for (i = 0; i < ICX.length; i++) { p = ICX[i]; q = m_round(a * (2 + 2.4 * hsh(i * 3.3))); for (j = 0; j < q; j++) pd2(p[0], p[1] + j, 99, j < q - 1 ? '#f4faff' : '#c8e0ff', 0.92); if (S.P[10] < 0.3) continue; u = (S.T * 0.7 + i * 0.37) % 1; if (u < 0.5) pd2(p[0], p[1] + q + u * u * 40, 99, hi, 0.8); } }
function FALL(k, S, M, dk, hi) {
  var P = S.P, G = S.G, dt = k.dt, am, u, sl = P[4] * 0.8 + P[10] * 0.25 + 0.06, shc = C(dk > 0.5 ? '#0c1c34' : '#3c5c84'), len = m_round(3 + 4 * P[8] + P[4]);
  if (W3.strip) return; am = P[2] * 0.5 + P[8] + P[4] * 0.85 + P[10] * 0.24; S.rnf = am >= 0.01 ? 3 : m_max(0, S.rnf - dt); if (S.rnf > 0) F_RAIN(k, S, sl, am, len, hi, shc); F_RING(S, dt, hi);
  am = P[3] + P[10] * 0.3; S.snf = am >= 0.01 ? 18 : m_max(0, S.snf - dt); if (S.snf > 0) F_SNOW(k, S, am);
  S.hlf = P[9] > 0.001 ? 4 : m_max(0, S.hlf - dt); if (S.hlf > 0) HAIL(S, dt, dk, hi); if (G[9] > 0.01) H_LIE(S);
  u = P[8] + 0.5 * P[2]; if (u > 0.05) F_GUT(S, dt, m_min(1, u), hi, P[8] > 0.3 ? 6 : 2.4); GONX(S, hi); F_TRAIN(S, dt, hi); F_SPL(S, dt, hi); F_BITS(S, dt); u = m_max(G[10], 0.8 * G[3]); if (u > 0.1) F_ICE(S, u, hi);
}
/* what the weather leaves on each gondola: hail grains on the roof, icicles under the floor, water off the eaves. They swing with it */
var GRN = [[-1, 1], [2, 1], [-4, 2], [3, 2], [-3, 2], [0, 1], [4, 2], [-2, 1], [0, 2], [-5, 3], [5, 3]], GIC = [[-4, 10, 3], [-2, 11, 4], [0, 11, 2], [2, 11, 4], [4, 10, 2]];
function GONX(S, hi) {
  var n, i, j, x, y, q, sn, co, T = S.T, h = S.G[9], c = S.G[10], w = S.P[8] + 0.35 * S.P[2], g, l;
  function at(u, v, col, a) { pd2(m_round(x + u * co + v * sn), m_round(y - u * sn + v * co), 3.55, col, a); }
  if (h + c + w < 0.04) return; for (n = 0; n < NG; n++) { x = S.gx[n]; y = S.gy[n]; if (y < -12) continue; q = S.gsw[n]; if (m_abs(q) < 0.045) q = 0; sn = -m_sin(-q); co = m_cos(q);
    if (h > 0.05) for (i = 0; i < 9; i++) { if (i / 9 > h) break; g = GRN[(i + n * 3) % 11]; at(g[0], g[1], '#ffffff', 1); if (i % 3 === 0) at(g[0], g[1] + 1, '#c4d0f0', 1); }
    if (c > 0.08) for (i = 0; i < 5; i++) { g = GIC[i]; l = m_round(c * (g[2] - (hsh(n * 3.1 + i) > 0.6 ? 1 : 0))); for (j = 0; j < l; j++) if (y + g[1] + j < 52) at(g[0], g[1] + j, j < l - 1 ? '#f4faff' : '#b4dcfc', 0.95); }
    if (w > 0.05) for (i = -1; i < 2; i += 2) for (j = 0; j < 13; j++) { g = ((j - T * 34 + n * 5 + i * 3) % 9 + 9) % 9; if (g > 1 + 4 * w) continue; pd2(x + i * (6 + (j > 6 ? 1 : 0)), y + 3 + j, 3.42, hi, 0.85 * (1 - j / 18)); } } }
/* in quiet rain the lights of the wheel stand on their heads in river and puddles, and turn there too */
function MIRR(S, T, a, dk) { var i, y, x, q, c, p, an, w; for (i = 0; i < 14; i++) { an = S.wa + i * TAU / 14; if (m_cos(an) < -0.8) continue; x = WX + WR * m_sin(an); c = SHOW(S, i * 1.7, WR, T, S.H ? 1 : 0.4); q = clamp(S.bw * 34 - i, 0, 1) * a * (0.65 + 0.35 * m_cos(an));
    for (y = 55; y < 64; y++) { w = m_sin(y * 2.3 + T * 2.1 + i * 1.7); p = m_round(x + 0.9 * w); an = q * (1 - 0.06 * (y - 55)); if (y > 56) { rpx(S, p, y, c, an); if (w > 0) rpx(S, p + 1, y, c, an * 0.7); } if (y < 58 && (m_abs(p - 68) < 6 || m_abs(p - 98) < 7)) { gpx(p, y, c, an); gpx(p + 1, y, c, an * 0.7); } } }
  for (y = 57; y < 60; y++) { p = 13 - 4 * m_abs(y - 58); for (x = -p; x <= p; x++) { i = m_floor((x + 40 + 1.2 * m_sin(y * 2 + T * 1.6)) / 3); if (i % 2) gpx(27 + x, y, BC[y === 58 ? 0 : 3], a * S.bc * (1 - 0.7 * dk) * 0.75); } } }
function H_LIE(S) { /* hail gathers on ledges and grass, not on steep roofs */ var i, r, x, y, u = S.G[9], c1 = C('#ffffff'), c2 = C('#b0c0ea'); for (i = 0; i < 100; i++) { r = S.hp[i]; if (r[2] > u) continue; x = r[0]; if (TOPY[x] < 50 && x < 66) { if (m_abs(x - CX) < 14 || x < 9) continue; y = TOPY[x] - 1; } else { y = 55 + (i % 4) * (x < 40 ? 2 : 1); if (y >= sh(x) - 1) y = 55; } pd2(x, y, 4.3, c1, 1); pd2(x + 1, y, 4.3, c2, 1); } }
function HAIL(S, dt, dk, hi) {
  var i, n, r, x, y, c1 = '#ffffff', c2 = dk > 0.5 ? '#a8bce8' : '#b4c4ec', am = S.P[9], g; for (i = 0; i < 40; i++) { r = S.hs[i]; if (!r.on) { r.w -= dt; if (r.w <= 0) { r.w = rR(0.1, 0.9); if (rU() < am) { r.on = true; r.b = 0; r.x = i % 3 ? rR(2, 126) : rR(6, 60); r.y = -4; r.v = 78; r.vx = rR(-2, 5); } } continue; }
    r.y += r.v * dt; r.x += r.vx * dt; if (r.b) r.v += 150 * dt; if (r.x < 0 || r.x > 127) { r.on = false; continue; }
    if (!r.b && r.x > 60) for (n = 0; n < NG; n++) { g = r.x - S.gx[n]; if (g < -6 || g > 5 || r.y < S.gy[n] - 1 || r.y - r.v * dt > S.gy[n] + 2) continue; S.gsv[n] += (g < 0 ? 1 : -1) * rR(0.4, 0.6); r.b = 1; r.y = S.gy[n] - 1; r.v = -42; r.vx = (g < 0 ? -1 : 1) * rR(8, 24); break; } /* it strikes a gondola roof and sets it rocking */
    g = floorAt(r.x, 0) - 1;
    if (r.y >= g && r.v > 0) { if (r.b > 2 || g > 50 && r.x > 62 && rU() < 0.4 || r.y > g + 7 && r.b) { r.on = false; continue; } r.b++; r.v = r.b === 1 ? -46 : -28; r.vx = r.x < 47 && r.x > 11 ? (r.x < CX ? -1 : 1) * rR(10, 24) : rR(-14, 14); r.y = g; }
    x = r.x; y = r.y; if (!wetp(x, y) || !wetp(x + 1, y + 1)) continue; if (r.v > 60) pd2(x, y - 2, 99, hi, 0.4); pd2(x, y, 99, c1, 1); pd2(x + 1, y, 99, c1, 1); pd2(x, y + 1, 99, c1, 1); pd2(x + 1, y + 1, 99, c2, 1); }
}
