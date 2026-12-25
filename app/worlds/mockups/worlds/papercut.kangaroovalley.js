/* Kangaroo Valley: a wide red-gold valley in the Australian inland, cut from layered paper. Nobody lives here but the mob.
   Fixed: a great flat-topped rock (x 20-108) of two fluted sheets with a skirt of rubble, violet ranges far on either side, a golden plain with small gums,
   a billabong (x 14-92, y 37-49) that mirrors the rock, two white-barked gums on the right (x 111, 123), a low red boulder at the left edge, golden tussocks in front.
   Cast: R the big red male (deep chest, torn ear), W the silver female with her joey, A the lanky orange youngster who practises jumps, B the dark euro with a pale tail tip who dozes;
   far off a mob of five that bounds across the plain in two lanes, and a flock of galahs that crosses, wheels and goes back. */
var E7 = 1e-7, IDS = ['R', 'W', 'A', 'B'], SUN = [[77, 9], [12, 24], [78, 7]];
/* s sky, g light, a far hills, v violet hills, y ochre plain, c the rock, m grass, w water, n darkest, o overcast [near, far], k fair cloud [lit, shade, half] */
var SC = {
  clear: [{ s: '#9cdcf8', g: '#fffbe0', a: '#7cacec', v: '#9080d4', y: '#f4c860', c: '#f47444', m: '#f0cc60', w: '#48b4e8', n: '#345884' }, { s: '#ffb870', g: '#fff2b0', a: '#a47cc0', v: '#6c4c98', y: '#b06c80', c: '#ff4c20', m: '#b87c78', w: '#e8a49c', n: '#2c2458' }, { s: '#183a98', g: '#e8f0ff', a: '#3458ac', v: '#34388c', y: '#587cac', c: '#9478c0', m: '#6c90b0', w: '#5494e4', n: '#0a1848' }],
  partly: [{ s: '#5cacf4', g: '#ffffff', a: '#6490e4', v: '#7470d0', y: '#e4d07c', c: '#f08860', m: '#dcd070', w: '#308ce0', n: '#2c4890', k: ['#ffffff', '#b0c8f0', '#dce8fc'] }, { s: '#ec9cb4', g: '#ffe8b8', a: '#8088c8', v: '#5c58a4', y: '#a4889c', c: '#ff6c48', m: '#a08890', w: '#e8a8b8', n: '#262c60', k: ['#ffe0b0', '#c47ca4', '#ffb894'] }, { s: '#186490', g: '#dcfcf4', a: '#28789c', v: '#245084', y: '#4c8c98', c: '#7c88b0', m: '#5c98a0', w: '#48a8bc', n: '#06203c', k: ['#a4dce0', '#4890a8', '#74b8c4'] }],
  windy: [{ s: '#fff0bc', g: '#ffffe8', a: '#90c4d4', v: '#c498cc', y: '#fcd068', c: '#f87848', m: '#f4cc50', w: '#5cc4c8', n: '#60588c', k: ['#ffffff', '#f0ccac', '#fff4dc'] }, { s: '#f8644c', g: '#ffdc78', a: '#a44878', v: '#6c306c', y: '#c06470', c: '#ff5c2c', m: '#b86c60', w: '#c47890', n: '#3c164c', k: ['#ffc070', '#a83c60', '#f88058'] }, { s: '#5840a8', g: '#f4e4ff', a: '#6454b0', v: '#443490', y: '#8074b0', c: '#b078bc', m: '#8880b8', w: '#8880d8', n: '#140a44', k: ['#b8a4ec', '#7864c0', '#988cd8'] }],
  cloudy: [{ s: '#fcf4d8', g: '#ffffff', a: '#a4bcd0', v: '#90a4c0', y: '#b4bcb8', c: '#d08878', m: '#ccc890', w: '#c4d4dc', n: '#4c6078', o: ['#acbacc', '#c8d2dc'] }, { s: '#ffd888', g: '#fff4c0', a: '#7478a0', v: '#5a5c8c', y: '#90848c', c: '#e0604c', m: '#9484a0', w: '#c8b098', n: '#263050', o: ['#586084', '#8488a0'] }, { s: '#98a4bc', g: '#e4ecf8', a: '#4c5e84', v: '#3a4670', y: '#5e6c84', c: '#7c6488', m: '#586c80', w: '#7888a4', n: '#0e162c', o: ['#28304c', '#424c6c'] }],
  fog: [{ s: '#f2f4ee', g: '#ffffff', a: '#8cb0d0', v: '#8c98c8', y: '#d8c08c', c: '#e88870', m: '#d8cc98', w: '#dce8e8', n: '#5c7898' }, { s: '#fccab0', g: '#fff2d4', a: '#a878a8', v: '#8c64a0', y: '#d08c84', c: '#f87050', m: '#c08c80', w: '#f4c8b0', n: '#50406c' }, { s: '#7898a4', g: '#ffe8b4', a: '#38647c', v: '#304c70', y: '#587888', c: '#846c88', m: '#60808c', w: '#80a4a8', n: '#0c2030' }],
  rain: [{ s: '#c0dcf0', g: '#f0fcff', a: '#789cc4', v: '#6c7cb8', y: '#a4b8a0', c: '#d06860', m: '#a0c878', w: '#80b4e4', n: '#244870', o: ['#8094b8', '#a0b6d4'] }, { s: '#8cc8dc', g: '#ecfcff', a: '#487ca0', v: '#3c5890', y: '#6c8090', c: '#c05c60', m: '#508478', w: '#70b0c8', n: '#0c2c4c', o: ['#284c70', '#487490'] }, { s: '#4484c8', g: '#d0e8ff', a: '#285490', v: '#1c3c7c', y: '#3c6088', c: '#5c5494', m: '#30688c', w: '#4c90cc', n: '#041434', o: ['#122858', '#22427c'] }],
  downpour: [{ s: '#b0e0d8', g: '#e8fff8', a: '#5890a4', v: '#4c6c9c', y: '#7ca094', c: '#b45c68', m: '#6cb480', w: '#d4a890', n: '#144050', o: ['#4c748c', '#6c98a4'] }, { s: '#b8a8ec', g: '#f0e8ff', a: '#5c5ca8', v: '#403c88', y: '#64688c', c: '#9c4c78', m: '#486888', w: '#a878a4', n: '#120e3c', o: ['#302868', '#504894'] }, { s: '#b070b4', g: '#ffdcf8', a: '#643c84', v: '#44286c', y: '#604c78', c: '#7c4884', m: '#484c7c', w: '#8c5c84', n: '#0e0628', o: ['#261238', '#402258'] }],
  hail: [{ s: '#e4f8ff', g: '#ffffff', a: '#84b4ec', v: '#8488e0', y: '#e4d890', c: '#f08468', m: '#a4d088', w: '#88d0f4', n: '#244488', o: ['#5880c8', '#88b0e4'] }, { s: '#ffe498', g: '#fffce0', a: '#8088c0', v: '#6060a8', y: '#ac9890', c: '#ff7038', m: '#8c84a4', w: '#e4c498', n: '#20245c', o: ['#404c90', '#6c78b0'] }, { s: '#a8d4f8', g: '#f0f8ff', a: '#4c80bc', v: '#3c5ca8', y: '#6c8cb0', c: '#9884b8', m: '#5088a4', w: '#84bcf0', n: '#081844', o: ['#183474', '#3058a0'] }],
  sleet: [{ s: '#ece8e0', g: '#fffcf4', a: '#a0b0c0', v: '#8c94b0', y: '#bcb8ac', c: '#c08080', m: '#b0b890', w: '#a8bcc4', n: '#405064', o: ['#8c94a8', '#b0b8c2'] }, { s: '#fcb8a4', g: '#ffe8dc', a: '#8c8498', v: '#6c6488', y: '#948888', c: '#cc6c6c', m: '#847c98', w: '#c09c9c', n: '#2a2c48', o: ['#545470', '#807a8c'] }, { s: '#b0c0bc', g: '#ecf8f4', a: '#547480', v: '#40566c', y: '#687a7c', c: '#8c7080', m: '#54707c', w: '#7898a4', n: '#0c1824', o: ['#243040', '#3e4e58'] }],
  snow: [{ s: '#e4ecff', g: '#ffffff', a: '#a8c4f4', v: '#98a4e0', y: '#c4d0ec', c: '#ec9080', m: '#c8d0c4', w: '#6498d8', n: '#4464a4', o: ['#c0d0f0', '#d8e2fa'] }, { s: '#d0a8e4', g: '#ffe6d0', a: '#9098dc', v: '#7074c0', y: '#aca4d4', c: '#ff7c68', m: '#a09ccc', w: '#8480c8', n: '#2c3070', o: ['#8c84c8', '#b09cd8'] }, { s: '#4c68d0', g: '#ecf0ff', a: '#5878d0', v: '#4458b4', y: '#7c94d4', c: '#a090d0', m: '#7088cc', w: '#344ca8', n: '#0c1850', o: ['#344aa4', '#465ebc'] }],
  lightning: [{ s: '#ffd498', g: '#fffce0', a: '#8cacd8', v: '#9880c0', y: '#f0bc68', c: '#fc8048', m: '#ecc860', w: '#b0d8dc', n: '#34487c' }, { s: '#ffb44c', g: '#fff4a8', a: '#a87498', v: '#744c90', y: '#bc7c6c', c: '#ff6424', m: '#b08068', w: '#fcb06c', n: '#2a2050' }, { s: '#38387c', g: '#e8e4ff', a: '#445090', v: '#34347c', y: '#606490', c: '#8c609c', m: '#546c90', w: '#5860a8', n: '#0c0a30' }],
  storm: [{ s: '#f4ec9c', g: '#ffffe0', a: '#708c98', v: '#5c6890', y: '#8c987c', c: '#a8605c', m: '#90a868', w: '#88ac9c', n: '#1c3448', o: ['#44546c', '#647490'] }, { s: '#ff7c3c', g: '#ffd888', a: '#745468', v: '#504064', y: '#745878', c: '#c04838', m: '#5c5878', w: '#8c7488', n: '#14102c', o: ['#282040', '#4a3654'] }, { s: '#b0dcac', g: '#ecffe8', a: '#3c6064', v: '#284454', y: '#4c645c', c: '#645860', m: '#305454', w: '#609088', n: '#020e18', o: ['#0e1a28', '#223640'] }] };/* all tables run clear, cloudy, rain, snow, storm, windy, partly, fog, downpour, hail, sleet, lightning */
var GS = [[0.6, 0.95, 0.36], [0.4, 0.9, 0.5], [0.4, 0.9, 0.6], [0.4, 0.9, 0.5], [0.6, 0.95, 0.7], [0.6, 0.95, 0.55], [0.5, 0.95, 0.55], [0.3, 0.8, 0.5], [0.4, 0.85, 0.65], [0.5, 0.95, 0.65], [0.4, 0.85, 0.6], [0.6, 0.95, 0.45]];

/* ---- papers: depth of every sheet ---- */
var MATS = { sky: 0, sk1: 0.01, sun: 0.2, fc3: 0.52, fc2: 0.51, fc1: 0.5, ov2: 0.6, ov1: 0.7, h1: 0.9, h2: 1.2, k1: 1.5, k2: 1.5, k3: 1.5, k4: 1.62, k5: 1.62, k6: 1.62, e3: 1.7, h3: 1.8, fg: 1.85, fl: 1.86, gf: 2.1, fm: 2.15, gm: 2.2, wt: 2.24, gn: 2.3, gl: 2.3, b1: 2.62, b2: 2.62, bt: 2.7, tr: 3.6, t9: 3.6, lf: 3.9, l2: 3.92, lo: 5.2, l3: 5.25 };
var OWN = { Rc: '#c43c24', Rd: '#7c2434', Rl: '#ffb888', Wc: '#b4b4c8', Wd: '#74749c', Wl: '#ffffff', Ac: '#ff8c30', Ad: '#b84c30', Al: '#fff0d0', Bc: '#5c5c84', Bd: '#383860', Bl: '#ccd0ec', Jc: '#d89478', Jl: '#fff0dc', ey: '#24142c', no: '#3c2438' };
var GAL = { Gg: '#a8a4c4', Gp: '#ff6c94', Gw: '#ffe4ec' };
var mats = {}, pal = {}, gl = {}, ANIM = {};
(function () {
  var nm, h, q;
  for (nm in OWN) { MATS[nm] = 4.2 + 0.012 * m_max(0, 'RWAB'.indexOf(nm.charAt(0) === 'J' ? 'W' : nm.charAt(0))); ANIM[nm] = 1; } MATS.ey = MATS.no = 4.25;
  for (nm in GAL) { MATS[nm] = 3.2; ANIM[nm] = 1; }
  for (nm in MATS) mats[nm] = [MATS[nm], '#ffffff', '#ffffff', '#ffffff', { g: nm === 'sun' ? 0 : MATS[nm] < 0.3 ? 1 : MATS[nm] < 0.8 ? 0.1 : ANIM[nm] ? 0 : MATS[nm] < 1.3 ? 0.42 : MATS[nm] < 1.75 ? 0.24 : MATS[nm] < 2.05 ? 0.3 : MATS[nm] < 2.35 ? 0.2 : 0.05 }];
  for (nm in ANIM) { q = mats[nm][4]; q.nc = 1; if (!/^([RWABJ]c)$/.test(nm)) q.nr = 1; if (/^(ey|no|.l|G.)$/.test(nm)) q.ns = 1; }
  ['sky', 'sk1', 'sun', 'wt', 'gf', 'gm', 'gn', 'gl', 'ov1', 'ov2', 'fc1', 'fc2', 'fc3', 'fm', 't9', 'k2', 'k5', 'l3', 'lo'].forEach(function (n) { mats[n][4].nc = 1; mats[n][4].nr = 1; });
  ['sky', 'sk1', 'sun', 'fc1', 'fc2', 'fc3', 'fm', 'lo', 'l3'].forEach(function (n) { mats[n][4].ns = 1; });
  WXN.forEach(function (wx, n) {
    var P = pal[wx] = {}, e, o, i, k, dull = [0, 0.12, 0.12, 0.03, 0.2, 0, 0, 0.12, 0.16, 0.03, 0.14, 0.02][n], fire;
    function put(nm, c) { (P[nm] || (P[nm] = ['#ffffff', '#ffffff', '#ffffff']))[h] = hx(c); }
    for (h = 0; h < 3; h++) {
      e = SC[wx][h]; o = e.o || [mix(e.s, e.a, 0.35), mix(e.s, e.a, 0.18)]; k = e.k || [mix(e.s, e.g, 0.6), mix(e.s, e.a, 0.35), mix(e.s, e.g, 0.25)]; fire = h === 1 ? 1 : 0;
      put('sky', e.s); put('sk1', mix(e.s, e.g, 0.24)); put('sun', h === 1 ? mix('#ff5430', e.g, 0.12) : mix(e.s, e.g, n === 0 || n === 5 || n === 6 ? 1 : 0.75));
      put('ov1', o[0]); put('ov2', o[1]); put('fc1', k[0]); put('fc2', k[1]); put('fc3', k[2]); 
      put('h1', mix(e.a, e.s, 0.2)); put('h2', e.v); put('fm', mix(mix('#9c3c34', e.v, 0.1 + dull), e.n, [0.1, 0.42, 0.5][h])); put('h3', e.y);
      put('k1', e.c); put('k2', mix(mix(e.c, e.v, [0.4, 0.42, 0.42][h]), e.n, [0.03, 0.08, 0.1][h])); put('k3', mix(e.c, e.g, [0.26, 0.3, 0.3][h]));
      put('k4', mix(e.c, e.v, [0.16, 0.16, 0.2][h])); put('k5', mix(mix(e.c, e.v, [0.46, 0.5, 0.5][h]), e.n, [0.08, 0.14, 0.16][h])); put('k6', mix(e.c, e.g, [0.14, 0.2, 0.18][h])); put('e3', mix(mix(e.y, e.c, 0.34), e.g, 0.08));
      put('fg', mix(mix(e.y, '#6c9890', 0.62), e.n, [0.14, 0.35, 0.35][h])); put('fl', mix(e.y, e.g, [0.5, 0.4, 0.35][h]));
      put('gf', mix(e.m, e.y, 0.42)); put('gm', mix(e.m, e.g, [0.12, 0.08, 0.1][h])); put('gn', mix(e.m, e.n, [0.07, 0.12, 0.14][h])); put('gl', mix(e.m, e.g, 0.34)); put('wt', e.w);
      put('b1', h ? mix(e.c, e.v, 0.45) : mix(e.c, e.g, 0.08)); put('b2', mix(mix(e.c, e.v, 0.36), e.n, 0.1)); put('bt', mix(e.m, e.g, 0.2));
      put('tr', mix(mix('#fff8f0', e.g, 0.4), e.n, [dull * 0.6, 0.12 + dull * 0.6, 0.14 + dull * 0.6][h])); put('t9', mix(mix('#e4b8b0', e.s, 0.2), e.n, [0.1, 0.34, 0.38][h]));
      put('lf', mix(mix('#78b498', e.m, 0.2 + dull), e.n, [0.14, 0.5, 0.54][h])); put('l2', mix(mix('#a8d4ac', e.m, 0.25 + dull), e.n, [0.02, 0.32, 0.34][h])); put('lo', mix(mix(e.m, e.c, 0.3), e.n, [0.16, 0.5, 0.54][h])); put('l3', mix(e.m, e.g, [0.4, 0.3, 0.2][h]));
      for (nm in OWN) put(nm, mix(OWN[nm], e.n, [dull * 0.6, 0.12, 0.14][h])); for (nm in GAL) put(nm, mix(GAL[nm], e.n, [dull * 0.4, 0.12, 0.3][h]));
    }
    gl[wx] = { x: [SUN[0][0] + 0.01, SUN[1][0] + 0.01, SUN[2][0] + 0.01], y: [SUN[0][1] + 0.01, SUN[1][1] + 0.01, SUN[2][1] + 0.01], r: 82.01, c: [SC[wx][0].g, SC[wx][1].g, SC[wx][2].g], s: GS[n] };
  });
  for (nm in mats) for (h = 0; h < 3; h++) mats[nm][h + 1] = pal.clear[nm][h];
})();

/* ---- who does what: [x or [from, to], what, facing]; m: a far mob crosses the plain (seconds between crossings) ---- */
var PL = [ /* day: clear, cloudy, rain, snow, storm, windy, partly, fog, downpour, hail, sleet, lightning */
  { R: [21, 'graze', 1], A: [[60, 74], 'leap', 1], B: [103, 'doze', -1], m: 24 },
  { R: [61, 'graze', 1], W: [21, 'graze', 1], B: [106, 'look', -1], m: 34 },
  { W: [97, 'huddle', 1], R: [22, 'graze', 1], A: [[58, 72], 'splash', 1], m: 0 },
  { R: [61, 'look', 1], A: [[13, 26], 'leap', 1], W: [102, 'huddle', -1], m: 40 },
  { R: [79, 'huddle', 1], W: [119, 'huddle', -1], m: 9 },
  { R: [74, 'brave', -1], A: [[14, 46], 'leap', 1], B: [108, 'lie', -1], m: 16 },
  { W: [66, 'joey', 1], R: [23, 'lie', 1], B: [104, 'graze', -1], m: 28 },
  { R: [68, 'look', 1], W: [25, 'look', 1], A: [104, 'look', -1], m: 18 },
  { R: [79, 'huddle', 1], W: [119, 'huddle', -1], A: [49, 'shake', 1], m: 0 },
  { R: [79, 'huddle', 1], W: [119, 'huddle', -1], A: [[30, 56], 'leap', 1], m: 0 },
  { A: [[50, 74], 'slip', 1], R: [102, 'shake', -1], W: [23, 'huddle', 1], m: 0 },
  { R: [66, 'gaze', 1], W: [25, 'gaze', 1], B: [108, 'gaze', -1], m: 14 },
  /* dusk */
  { R: [70, 'look', -1], W: [25, 'graze', 1], A: [104, 'graze', -1], m: 22 },
  { B: [66, 'graze', 1], A: [25, 'graze', 1], W: [106, 'lie', -1], m: 30 },
  { R: [60, 'graze', 1], W: [104, 'huddle', -1], B: [25, 'huddle', 1], m: 0 },
  { W: [66, 'look', 1], R: [102, 'huddle', -1], B: [25, 'shake', 1], m: 0 },
  { W: [82, 'huddle', 1], B: [118, 'huddle', -1], m: 9 },
  { W: [70, 'brave', -1], B: [25, 'graze', -1], A: [[97, 114], 'leap', 1], m: 14 },
  { W: [25, 'joey', 1], R: [61, 'graze', 1], A: [106, 'lie', -1], m: 24 },
  { W: [66, 'look', 1], B: [25, 'look', 1], R: [104, 'look', -1], m: 20 },
  { B: [83, 'huddle', 1], R: [119, 'huddle', -1], W: [54, 'huddle', 1], m: 0 },
  { W: [82, 'huddle', 1], B: [118, 'huddle', -1], A: [[32, 56], 'leap', 1], m: 0 },
  { B: [66, 'shake', 1], W: [102, 'huddle', -1], A: [[16, 40], 'slip', 1], m: 0 },
  { W: [66, 'gaze', 1], R: [23, 'gaze', 1], A: [104, 'gaze', -1], m: 14 },
  /* night */
  { R: [60, 'graze', 1], W: [21, 'graze', 1], A: [104, 'graze', -1], m: 30 },
  { B: [60, 'graze', 1], W: [23, 'lie', 1], R: [104, 'doze', -1], m: 0 },
  { B: [66, 'graze', 1], W: [100, 'doze', 1], R: [25, 'huddle', 1], m: 0 },
  { R: [59, 'graze', 1], W: [103, 'doze', -1], B: [25, 'huddle', 1], m: 0 },
  { A: [88, 'huddle', 1], R: [118, 'huddle', -1], m: 10 },
  { R: [68, 'brave', -1], B: [25, 'graze', -1], W: [106, 'lie', -1], m: 18 },
  { A: [[60, 74], 'leap', 1], W: [21, 'graze', 1], B: [106, 'lie', -1], m: 26 },
  { B: [66, 'look', 1], R: [25, 'look', 1], W: [104, 'look', -1], m: 24 },
  { W: [84, 'huddle', 1], A: [116, 'huddle', -1], R: [51, 'huddle', 1], m: 0 },
  { B: [83, 'huddle', 1], R: [119, 'huddle', -1], A: [[32, 58], 'leap', 1], m: 0 },
  { R: [66, 'shake', 1], A: [104, 'huddle', -1], W: [25, 'huddle', 1], m: 0 },
  { B: [66, 'gaze', 1], W: [25, 'gaze', 1], R: [106, 'gaze', -1], m: 16 }],
  WETW = [0, 0, 1, 0, 1, 0, 0, 0, 1, 0.4, 0.6, 0], FLOODW = [-1, 0, 0.2, 0, 0.45, -0.6, -0.3, 0, 1, 0.05, 0.12, -0.8], COVW = [0, 0, 0, 1, 0, 0, 0, 0, 0, 0.24, 0.5, 0], CAPW = [0, 0, 0, 1, 0, 0, 0, 0, 0, 0.2, 0.7, 0], FALLW = [0, 0, 0.45, 0, 0.7, 0, 0, 0, 1, 0.1, 0.2, 0], LEAFN = [2, 1, 0, 0, 22, 26, 4, 0, 0, 10, 0, 1],
  RNW = [0, 0, 0.55, 0, 1, 0, 0, 0, 1, 0, 0.24, 0], GRNW = [0, 0.1, 0.8, 0, 0.7, 0, 0, 0.15, 1, 0.5, 0.2, 0], GALW = [1, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0];

/* ---- the fixed ground ---- */
function gy(x) { return 53.4 + 5.6 * smooth01(x, 40, 58) - 0.8 * smooth01(x, 86, 110); } /* where the mob stands */
var GYT = new Float32Array(220), NOI = new Float32Array(W * H), DBC = new Uint8Array(W * H), LEN_ = new Float32Array(64), OVN = new Float32Array(1024), WA = [new Float32Array(64), new Float32Array(64)], WB = [new Float32Array(64), new Float32Array(64)], WL = new Float32Array(64), WR = new Float32Array(64), ready = false, WY0 = 36, WY1 = 53;
function vn(x, y) { var i = m_floor(x), j = m_floor(y), u = x - i, v = y - j; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); function h(a, b) { return hsh(a * 1.37 + b * 7.91 + 3); } return (h(i, j) * (1 - u) + h(i + 1, j) * u) * (1 - v) + (h(i, j + 1) * (1 - u) + h(i + 1, j + 1) * u) * v; }
function gyat(x) { var i = x + 40, j; if (i < 0) i = 0; if (i > 218) i = 218; j = m_floor(i); return GYT[j] + (GYT[j + 1] - GYT[j]) * (i - j); }
function TABLES() {
  var x, y, i; ready = true;
  /* left and right shore of the billabong: a thread of water from the right, a wide still pool, a tail that slips away to the left */
  var P0 = { 36: [97, 104], 37: [80, 99], 38: [58, 95], 39: [38, 93], 40: [29, 92], 41: [23, 91], 42: [19, 90], 43: [16, 89], 44: [14, 87], 45: [13, 84], 46: [12, 79], 47: [9, 70], 48: [3, 56], 49: [-2, 26] };
  for (x = -40; x < 180; x++) GYT[x + 40] = gy(x);
  for (y = 0; y < 64; y++) { LEN_[y] = m_pow(clamp(1 - y / 53, 0, 1), 1.3); i = P0[y]; WA[0][y] = i ? i[0] : y < 40 ? 100 : 40; WB[0][y] = i ? i[1] : WA[0][y];
    if (y >= 36 && y < 52) { i = (y - 36) / 15; WA[1][y] = 84 - 92 * smooth01(i, 0, 0.4); WB[1][y] = 108 + 4 * smooth01(i, 0, 0.3) - 60 * smooth01(i, 0.62, 1.15) + 2 * m_sin(y * 1.9); } else { WA[1][y] = WA[0][y]; WB[1][y] = WA[0][y]; } }
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) NOI[y * W + x] = clamp(0.62 * vn(x / 7, y / 2.6) + 0.38 * vn(x / 2.6 + 9, y / 1.6), 0.001, 0.999);
  for (i = 0; i < 1024; i++) OVN[i] = 2 * m_sin(i * TAU / 128) + 1.5 * m_sin(i * TAU / 1024 * 23 + 1) + (hsh(m_floor(i / 5) % 205) - 0.5) * 1.6 + (hsh(m_floor(i / 11) % 94 + 300) - 0.5) * 2.2;
}
function H1(x) { return 30.4 - 3.6 * gs(x, 4, 12) - 3.2 * gs(x, 122, 14) + 0.5 * m_sin(x * 0.4); }
function H2(x) { return 33 - 2.4 * gs(x, 16, 9) - 3.2 * gs(x, 110, 10) + 0.4 * m_sin(x * 0.33 + 2); }
/* the rock: the great table behind, two lower buttresses in front of it, a skirt of rubble */
var ROCK = [[25, 36], [27, 29], [29.4, 24.6], [32, 21.6], [36, 20.4], [47, 20], [50, 18.6], [62, 18], [64, 16.4], [70, 15.6], [90, 15.4], [94, 16.6], [97, 19.6], [99, 24], [101.4, 29], [103, 36]],
  BUTL = [[18, 36], [20.4, 31.4], [23, 27.4], [27, 25.6], [35, 25], [39, 26.2], [41.4, 29], [45, 31.6], [47, 36]], BUTR = [[73, 36], [75, 30], [77.6, 25.6], [81, 24], [92, 23.6], [97, 25], [101, 28.4], [105, 32], [108, 36]],
  FLU = [[35.6, 21.8, 1.6, 27], [45, 21, 2.2, 34], [53.6, 21, 1.5, 34], [61, 18.8, 2.6, 34], [70, 18.4, 1.6, 34], [77, 17, 2.2, 27], [87, 17.2, 2, 25]], FLB = [[25.4, 28, 1.5, 34], [32.4, 27, 2, 34], [38.6, 29, 1.4, 34], [81.6, 26.6, 1.8, 34], [88.4, 25.4, 2.2, 34], [96, 27, 1.8, 34]];
function flute(f, sh, li) { /* a groove worn by water: narrow at the brow, wider at the foot; its right wall catches the light */ var y, u, w, c; for (y = m_round(f[1]); y < f[3]; y++) { u = (y - f[1]) / (34 - f[1]); w = 0.7 + f[2] * u; c = f[0] + 0.7 * m_sin(y * 0.5 + f[0]); zr(c - w / 2, y, m_max(1, m_round(w)), 1, sh); if (u > 0.12) zr(m_round(c - w / 2) + m_max(1, m_round(w)), y, u > 0.55 ? 2 : 1, 1, li); } }
function gum(x, y, h, w, M) { zr(x, y - h + 2, 1, h - 1, M.fl); zp([[x - w * 0.6, y - h + 2.4], [x - w * 0.4, y - h - 0.4], [x + 0.6, y - h - 1.4], [x + w * 0.6, y - h], [x + w * 0.7, y - h + 1.8], [x + 1, y - h + 2.8]], M.fg); }
function BUILD(M) {
  var x, y, i, q, m;
  zr(0, 0, W, H, M.sky); zh(H1, M.h1, 46); zh(H2, M.h2, 46);
  zp(ROCK, M.k1); FLU.forEach(function (f) { flute(f, M.k2, M.k3); });
  zp(BUTL, M.k4); zp(BUTR, M.k4); FLB.forEach(function (f) { flute(f, M.k5, M.k6); });
  zp([[8, 37], [18, 34.6], [26, 33.4], [36, 34], [46, 33], [58, 34], [70, 33.2], [82, 33.8], [94, 33], [106, 34.2], [118, 37]], M.e3);
  zh(function (x) { return 35.6 + 0.4 * m_sin(x * 0.3) - 0.8 * gs(x, 0, 16) - 0.8 * gs(x, 122, 14); }, M.h3, 46);
  gum(9, 37, 6, 6, M); gum(16, 36.6, 4, 4, M); gum(52, 36.4, 4, 4, M); gum(58, 36.6, 5, 5, M); gum(73, 36.4, 4, 4, M); gum(102, 36.6, 5, 5, M);
  zh(function (x) { return 37 + 0.5 * m_sin(x * 0.11 + 1); }, M.gf); zh(function (x) { return 44.6 + 4.6 * smooth01(x, 96, 60) - 2 * smooth01(x, 100, 126) + 0.5 * m_sin(x * 0.16 + 3); }, M.gm);
  function near(x) { return 50.6 + 0.5 * m_sin(x * 0.14) + 1.8 * smooth01(x, 34, 56) - 1.6 * smooth01(x, 80, 110); } zh(near, M.gn); for (x = 0; x < 128; x++) zs(x, m_round(near(x)), M.gl);
  zp([[0, 43], [3, 42], [6.4, 43], [8.6, 46], [10.4, 49.6], [11, 53.4], [0, 54.4]], M.b1); for (y = 42; y < 55; y++) for (x = 0; x < 12; x++) if (B[pI(x, y)] === M.b1 && (x + (y - 43) * 0.35 > 9.6 && y > 44 || y === 47 && x < 6)) zs(x, y, M.b2);
  if (!SH) SHEETS(M);
  for (x = 0; x < W; x++) { q = -1; i = 0; for (y = 0; y < H; y++) { m = B[pI(x, y)]; m = m === M.k2 || m === M.k3 || m === M.k4 || m === M.k5 || m === M.k6 ? M.k1 : m === M.fg || m === M.fl ? M.e3 : m; if (m !== q) { q = m; i = 0; } DBC[y * W + x] = m_min(60, i++); } }
}

/* ---- sheets that lean in the wind: drawn once, kept as rows of runs ---- */
function leaf(x, y, a, l, w, m) { var c = m_cos(a), s = m_sin(a); zp([[x, y], [x + c * l * 0.4 - s * w, y + s * l * 0.4 + c * w], [x + c * l, y + s * l], [x + c * l * 0.4 + s * w, y + s * l * 0.4 - c * w]], m); }
function sheet_(fn) { var K = B, buf = new Uint8Array(ST * 72), rows = [], x, y, m, s; B = buf; fn(); B = K; for (y = 0; y < H; y++) { x = 0; while (x < W) { m = buf[pI(x, y)]; s = x; while (x < W && buf[pI(x, y)] === m) x++; if (m) rows.push(y, s, x, m); } } return Int16Array.from(rows); }
function lay(R, sh) { var i, n = R.length, y, a, b, p, m, s; for (i = 0; i < n; i += 4) { y = R[i]; s = m_round(sh * LEN_[y]); a = R[i + 1] + s; b = R[i + 2]; b = b >= W ? W : b + s; if (a < 0) a = 0; if (b > W) b = W; m = R[i + 3]; p = y * ST + PO; for (a += p, b += p; a < b; a++) B[a] = m; } }
var SH = null;
/* sprays of gum leaves: a flat uneven top, long leaves that hang below; [outline], [hanging leaves: x, y, angle, length] */
var CRN = [
  { p: [[86, 15], [87, 11.6], [91, 10.4], [94, 7.4], [99, 6.6], [101, 8.4], [106, 9], [107, 12.4], [103, 14.4], [98, 13.8], [95, 16.6], [91, 16]], h: [[88, 15, 1.9, 5], [91.4, 15.6, 1.5, 6.4], [96, 15, 1.7, 5.4], [100, 13, 1.3, 5.6], [104, 13, 1.2, 4.6]], t: [[90, 11.6, 98, 9], [101, 10.4, 105, 10.6]] },
  { p: [[104, 6], [105, 3], [110, 1.4], [117, 2], [119, 4.6], [124, 5.4], [130, 6], [130, 11], [121, 10.4], [115, 9.6], [110, 10.8], [106, 9]], h: [[107, 9, 1.8, 4.6], [112, 9.6, 1.5, 5], [118, 9, 1.3, 5.4], [122, 9, 1.2, 4.8], [126, 10, 1.4, 5]], t: [[108, 4, 114, 3.4], [118, 6.6, 124, 7]] },
  { p: [[115, 18], [116.4, 14.8], [121, 13.6], [130, 14], [130, 18.4], [123, 18]], h: [[117, 17.6, 1.8, 4.8], [121, 18, 1.5, 4.6], [125.6, 17, 1.2, 5]], t: [[119, 15.8, 124, 15.8]] }];
function SHEETS(M) {
  SH = {};
  SH.tr = sheet_(function () { /* a pale gum, forked twice, and a slim one behind it at the edge */
    var y, x, f; for (y = 26; y < 58; y++) { x = 110.6 + 1.3 * m_sin((y - 22) * 0.09); f = y > 51 ? (y - 51) * 0.36 : 0; zr(m_round(x - 1.8 - f), y, m_round(4 + 2 * f), 1, M.tr); zr(m_round(x + 1.6 + f * 0.6), y, 1, 1, M.t9); if (y % 11 > 6 && y < 50) zr(m_round(x - 0.4), y, 1, 1, M.t9); }
    zl(110, 27, 104.5, 19, M.tr, 3); zl(104.5, 19, 98, 11, M.tr, 2); zl(103, 17, 105, 11, M.tr, 1); zl(111, 27, 115, 18, M.tr, 3); zl(115, 18, 117, 8, M.tr, 2); zl(116, 17, 122, 15, M.tr, 1); zl(114, 13, 110, 8, M.tr, 1);
    for (y = 17; y < 56; y++) { x = 124 - 0.7 * m_sin(y * 0.1); f = y > 50 ? (y - 50) * 0.24 : 0; zr(m_round(x - f), y, m_round(2 + f * 1.4), 1, M.tr); if (y > 20) zr(m_round(x + 1 + f * 0.4), y, 1, 1, M.t9); } });
  SH.lf = sheet_(function () { CRN.forEach(function (c) { zp(c.p, M.lf); c.h.forEach(function (q) { leaf(q[0], q[1] - 1, q[2], q[3] + 1, 1.2, M.lf); }); c.t.forEach(function (q) { zl(q[0], q[1], q[2], q[3], M.l2, 2); }); }); });
}
/* golden tussocks in front, fans of blades: x, height, blades; hardly any on the left where the caption stands */
var TUS = [[55, 3, 4], [67, 4, 5], [79, 3, 4], [92, 2.4, 4], [103, 2, 4], [114, 5.6, 7], [122, 8.6, 9]];
function TUSS(S, M) { var i, j, n, q, x, h, t, u; for (i = 0; i < TUS.length; i++) { q = TUS[i]; n = q[2]; t = m_sin(S.T * 1.1 + i * 1.7) * 0.5 + S.lean * 0.55 + 0.7 * S.wd * m_sin(S.T * 3 + i * 0.9); for (j = 0; j < n; j++) { u = (j + 0.5) / n * 2 - 1; x = q[0] + u * n * 0.42; h = q[1] * (1 - 0.45 * u * u) * (0.8 + 0.4 * hsh(i * 5.1 + j * 2.3)); zl(x, 64, x + u * q[1] * 0.75 + t * h * 0.16, 63.6 - h, j % 3 === 1 ? M.l3 : M.lo, 1); if (h > 4 && j % 3 === 1) zs(m_round(x + u * q[1] * 0.75 + t * h * 0.16), m_round(62.8 - h), M.l3); } } }
var HPI = Math.PI / 2;

/* ---- the kangaroos ---- */
var HEAD = { /* side views looking right: gazing up, level, down; then from the front. [rows, where the neck meets it, where the ears grow] */
  R: { u: [['.....nn', '...cccl', '.cckccl', 'cccccl.', 'ccccl..', '.ccc...'], 1, 4, 1, 2], l: [['.cccc...', 'cccccc..', 'ccckccc.', 'cccccccn', '.ccclll.', '..dll...'], 1, 4, 1, 0], d: [['.cccc.', 'cccccc', 'ccckcc', '.ccccc', '..lccc', '..llnn'], 1, 1, 1, 0], f: [['.ccccc.', 'ccccccc', 'ckcccKc', 'ccccccc', '.clnlc.', '..lll..'], 3, 4, 1, 0] },
  W: { u: [['....cn', '..cccl', '.ckcl.', 'cccl..', '.cc...'], 1, 3, 1, 2], l: [['.ccc...', 'ccccc..', 'cckcccn', '.cccll.', '..ll...'], 1, 3, 1, 0], d: [['.ccc.', 'ccccc', 'cckcc', '.lccc', '..lcn'], 1, 1, 1, 0], f: [['.ccccc.', 'ckcccKc', 'ccccccc', '.clnlc.', '..lll..'], 3, 3, 1, 0] },
  A: { u: [['...cn', '.cccl', 'ckcl.', 'ccc..'], 1, 2, 0, 2], l: [['.cc...', 'cccc..', 'ckcccn', '.clll.'], 1, 2, 1, 0], d: [['.ccc', 'cccc', 'ckcc', '.lcc', '..ln'], 1, 1, 1, 0], f: [['.ccc.', 'kcccK', 'ccccc', '.lnl.'], 2, 2, 1, 0] },
  B: { u: [['...ccn', '.cccll', 'cckcl.', 'cccc..'], 1, 2, 1, 1], l: [['.ccc..', 'ccccc.', 'cckccn', 'clllll'], 1, 2, 1, 0], d: [['.ccc', 'cccc', 'cckc', 'lccc', '.lln'], 1, 1, 1, 0], f: [['.ccc.', 'ccccc', 'kcccK', 'llnll'], 2, 2, 1, 0] } };
var SPEC = {
  R: { z: 1.05, r: [4.6, 4.5, 4.1, 3.2], bl: 9.6, nl: 3.6, nw: 2.3, ear: 4.6, torn: 1, tl: 13, tw: 2.5, hop: 15, ht: 0.84, hh: 7, wt: 0.7, rch: [15, 9] },
  W: { z: 0.94, r: [4.5, 4.4, 3, 2.1], bl: 9.2, nl: 4, nw: 1.6, ear: 5, tl: 12.4, tw: 2, hop: 14, ht: 0.76, hh: 7, wt: 0.4, rch: [14, 8] },
  A: { z: 0.72, r: [3.7, 3.4, 2.4, 1.8], bl: 9, nl: 4.4, nw: 1.7, ear: 6, tl: 14, tw: 1.8, hop: 13, ht: 0.66, hh: 7.5, wt: 0.1, rch: [10, 6] },
  B: { z: 0.84, r: [4.2, 4.1, 3, 2.2], bl: 9, nl: 3.2, nw: 2.1, ear: 4.6, tl: 11, tw: 2.4, hop: 11, ht: 0.6, hh: 6, wt: 0.25, rch: [8, 6] } };

var NP_ = 14, REST = [0, 0.42, 7.2, 1.05, 0, 0, 1, 2.4, 4, 3.2, 3.4, 0, 0, 0], TG = new Float64Array(NP_), RMAT = null, TX = 0.1, TF = 1.1;
/* pose: 0 lying, 1 pitch of the back, 2 height of the hip, 3 neck, 4 head (-1 up, 0 level, 1 down), 6 ears, 7-8 near hand, 9-10 far hand, 11 tail raised, 12 foot forward, 13 hands on the ground */
function MD_(id, M) { return { c: M[id + 'c'], d: M[id + 'd'], l: M[id + 'l'], k: M.ey, K: M.ey, n: M.no }; }
/* a hop: when, foot ahead of the hip, foot under the hip, turn of the foot, pitch, tail raised, height of the hop, share of the way */
var HOP = [[0, 0.5, 6, 0, 0.5, 0.5, 0, 0], [0.12, -1.4, 5.2, 0, 0.42, 0.55, 0, 0.09], [0.24, -5, 9.4, 0.8, 0.44, 0.9, 0.12, 0.2], [0.4, -4.4, 7.6, 1, 0.24, 1.1, 0.84, 0.4], [0.55, -0.4, 5, 0.5, 0.18, 0.9, 1, 0.58], [0.72, 4, 6.4, -0.2, 0.32, 0.65, 0.72, 0.76], [0.86, 3, 8, -0.1, 0.5, 0.5, 0, 0.9], [1, 0.5, 6, 0, 0.5, 0.5, 0, 1]], HK = new Float64Array(8);
function HOPAT(u) { var i = 0, j, a, b, q; while (i < 6 && u > HOP[i + 1][0]) i++; a = HOP[i]; b = HOP[i + 1]; q = clamp((u - a[0]) / (b[0] - a[0]), 0, 1); for (j = 1; j < 8; j++) HK[j] = a[j] + (b[j] - a[j]) * (j === 6 ? q : q * q * (3 - 2 * q) * 0.6 + q * 0.4); if (u > 0.24 && u < 0.86) { q = (u - 0.24) / 0.62; HK[6] = 4 * q * (1 - q); } else HK[6] = 0; }
var QP = []; (function () { for (var i = 0; i < 20; i++) QP.push([0.1, 0.1]); })();
var CX = new Float64Array(8), CY = new Float64Array(8), CR = new Float64Array(8);
function CHAIN(n, m) { /* a tapering limb through n points with their radii; x already on the panel */
  var i, a, b, dx, dy, d, c = 0, q; for (i = 0; i < n; i++) { a = i ? i - 1 : 0; b = i < n - 1 ? i + 1 : i; dx = CX[b] - CX[a]; dy = CY[b] - CY[a]; d = m_sqrt(dx * dx + dy * dy) || 1; q = CR[i]; QP[i][0] = CX[i] - dy / d * q; QP[i][1] = CY[i] + dx / d * q; QP[2 * n - 1 - i][0] = CX[i] + dy / d * q; QP[2 * n - 1 - i][1] = CY[i] - dx / d * q; }
  zp(QP.slice(0, 2 * n), m); for (i = 0; i < n; i++) if (CR[i] >= 1.2) ze(CX[i], CY[i], CR[i] - 0.3, CR[i] - 0.3, m); else zs(m_round(CX[i]), m_round(CY[i]), m);
}
function P3(i, x, y, r) { CX[i] = TX + x * TF; CY[i] = y; CR[i] = r; }
function EAR(x, y, a, l, w, m, li) { var c = m_cos(a), s = -m_sin(a); zp([[x - s * w * 0.6, y + c * w * 0.6], [x + c * l * 0.55 - s * w, y + s * l * 0.55 + c * w], [x + c * l, y + s * l], [x + c * l * 0.55 + s * w, y + s * l * 0.55 - c * w], [x + s * w * 0.6, y - c * w * 0.6]], m); zl(x, y, x + c * l * 0.92, y + s * l * 0.92, m); if (li !== undefined) { zs(m_round(x + c * l * 0.4), m_round(y + s * l * 0.4), li); if (l > 4) zs(m_round(x + c * l * 0.65), m_round(y + s * l * 0.65), li); } }
function ARM(sx, sy, hx, hy, z, m, tip) { var x = hx - sx, y = hy - sy, d = m_sqrt(x * x + y * y), a = 2.9 * z, h, ex, ey; if (d > 2 * a - 0.05) d = 2 * a - 0.05; h = m_sqrt(m_max(0, a * a - d * d / 4)); d = m_max(0.1, m_sqrt(x * x + y * y)); ex = sx + x / 2 - y / d * h * 0.8; ey = sy + y / 2 + x / d * h * 0.8 * (x > 0 ? 1 : 0.4); zl(TX + sx * TF, sy, TX + ex * TF, ey, m, z > 0.8 ? 2 : 1); zl(TX + ex * TF, ey, TX + hx * TF, hy, m, z > 0.8 ? 2 : 1); zs(m_round(TX + hx * TF), m_round(hy), tip); }
function LEG(hx, hy, fx, fy, fa, z, m, md, near) { /* haunch, shank and the long foot; fx, fy is the heel */
  var a = 5.4 * z, b = 6.4 * z, x = fx - hx, y = fy - hy, d = m_sqrt(x * x + y * y), q, h, kx, ky, tx, ty; if (d > a + b - 0.05) d = a + b - 0.05; if (d < 1.6) d = 1.6; q = (a * a - b * b + d * d) / (2 * d); h = m_sqrt(m_max(0, a * a - q * q)); d = m_max(0.1, m_sqrt(x * x + y * y)); kx = hx + x / d * q + h * y / d; ky = hy + y / d * q - h * x / d;
  tx = fx + m_cos(fa) * 6.6 * z; ty = fy + m_sin(fa) * 6.6 * z;
  P3(0, kx, ky, 1.7 * z); P3(1, fx, fy, 0.9 * z); CHAIN(2, m); zl(TX + fx * TF, fy, TX + tx * TF, ty, md, z > 0.8 ? 2 : 1); if (z > 0.8) zs(m_round(TX + fx * TF), m_round(fy - 1), m);
  P3(0, hx, hy, 3.5 * z); P3(1, (hx + kx) / 2, (hy + ky) / 2 + 0.3, 3.2 * z); P3(2, kx, ky, 1.9 * z); CHAIN(3, m);
  if (near) { P3(0, hx + 1.6 * z, hy - 3.6 * z, 0.5); P3(1, kx + 0.6 * z, ky - 1.6 * z, 0.5); P3(2, kx + 1.3 * z, ky + 0.8 * z, 0.5); zl(CX[0], CY[0], CX[1], CY[1], md, 1); zl(CX[1], CY[1], CX[2], CY[2], md, 1); }
}
function ROO(a, S, M) {
  var s = SPEC[a.id], P = a.P, z = s.z, m = RMAT[a.id], G = a.gyv, ly = P[0], hp = a.hp >= 0, u = a.hp, pit = P[1], hh = P[2] * z, ta = P[11], bx, by, lift = 0, fx, fy, fa = 0, i, c, sn, x, y, cx, cy, na = P[3], hx1, hy1, k = P[4], hd, sp, e, w, v, r = s.r, bl = s.bl * z * (1 + 0.16 * a.dz), q, big = z > 0.8;
  TX = a.x; TF = m_abs(a.fs) < 0.4 ? (a.fs < 0 ? -0.4 : 0.4) : a.fs;
  by = G - hh; fx = -1.6 * z + P[12] * z; fy = G - 0.4 - a.cl;
  if (hp) { q = a.hw; HOPAT(u); lift = HK[6] * a.hh; pit += (HK[4] - pit) * q; ta += (HK[5] - ta) * q; by = G - lift - (hh + (HK[2] * z + 1 - hh) * q); fx += (HK[1] * z - fx) * q; fa = HK[3] * q; if (u < 0.24) { fy = G - 0.4 - fa * 3 * z; } else if (u < 0.86) fy = m_min(G, by + HK[2] * z); else fy = G - 0.4; }
  if (ly > 0.02) { by = by + (G - (3.4 - 0.5 * a.dz) * z - by) * ly; pit += (0.24 - pit) * ly * 0.85; fx += (5.4 * z - fx) * ly; fy = G; }
  c = m_cos(pit); sn = m_sin(pit); cx = c * bl; cy = by - sn * bl;
  a.cx = cx * TF; a.cy = cy; a.by = by;
  /* tail: a third leg when standing, a counterweight in the air */
  q = clamp(ta, 0, 1.2); v = s.tl * z; x = hp ? HK[6] * 1.4 - 0.4 : 0; P3(0, -2.6 * z, by + 1.4 * z, s.tw * z); P3(1, (-6.4 - q) * z, (by + 3.4 * z) * (1 - q) + (by - 0.2 * z) * q + (G - by - 6 * z) * 0.3 * (1 - q), s.tw * 0.78 * z); P3(2, -v * 0.74 - a.ct * 0.7, (G - 1.4) * (1 - q) + (by - (1.2 + x) * z) * q, s.tw * 0.5 * z); P3(3, -v - a.ct, (G - 0.5) * (1 - q) + (by - (0.4 + 2 * x) * z) * q, 0.4); if (CY[1] > G - 1) CY[1] = G - 1; CHAIN(4, m.c); if (big) zl(CX[1], CY[1] + 1, CX[2], CY[2] + 0.4, m.d, 1); if (a.id === 'B') { zs(m_round(CX[3]), m_round(CY[3]), m.l); zl(CX[2], CY[2], CX[3], CY[3], m.l, 1); }
  /* far leg and arm */
  if (ly < 0.5) LEG(0.8 * z, by + 0.6 * z, fx + 1.4 * z, fy, fa, z, m.d, m.d, 0);
  q = P[13]; y = cy + P[10] * z; ARM(cx - 0.4 * z, cy + 1.4 * z, cx + P[9] * z, y + (G - 0.6 - y) * q, z, m.d, m.d);
  /* back and belly */
  q = 1 - 0.24 * a.dz; P3(0, 0, by, r[0] * z * q); P3(1, c * bl * 0.4 + sn * 0.5 * z, by - sn * bl * 0.4 + c * 0.6 * z, r[1] * z * q); P3(2, c * bl * 0.76, by - sn * bl * 0.76, r[2] * z * q); P3(3, cx, cy, r[3] * z); CHAIN(4, m.c);
  q = big ? 1.1 * z : 0.6; for (i = 0; i < 3; i++) { v = [0.34, 0.66, 0.98][i]; w = (i === 0 ? r[1] : i === 1 ? r[2] : r[3]) * z - q; P3(i, c * bl * v + sn * w, by - sn * bl * v + c * w, q); } CHAIN(3, m.l);
  if (a.id === 'W') POUCH(a, S, M, m, c, sn, by, bl, z);
  if (ly < 0.5) LEG(0, by + 0.4 * z, fx, fy, fa, z, m.c, m.d, 1); else { q = 1 - 0.2 * a.dz; P3(0, 0, by + 0.4, 3.6 * z * q); P3(1, 3.6 * z, by - 0.2 * z, 3 * z * q); CHAIN(2, m.c); zl(TX + 3 * z * TF, by + 3 * z, TX + 6.4 * z * TF, by + 0.6 * z, m.d, 1); zl(TX + 1.6 * z * TF, G, TX + (9.6 + 3 * a.dz) * z * TF, G, m.d, big ? 2 : 1); if (a.dz > 0.4) { zl(TX + 3 * z * TF, G - 1.6, TX + 11 * z * TF, G - 2.4, m.c, 1); zl(TX + 8 * z * TF, G - 2.2, TX + 12 * z * TF, G - 2.6, m.d, 1); } }
  /* neck and head */
  q = s.nl * z * (1 + (a.id === 'R' ? 0.6 : 0.2) * P[13]); hx1 = cx + m_cos(na) * q; hy1 = cy - m_sin(na) * q; P3(0, cx - 0.2, cy, (r[3] - 0.2) * z); P3(1, hx1, hy1, s.nw * z); CHAIN(2, m.c); zl(TX + (cx + sn * r[3] * z * 0.8) * TF, cy + c * r[3] * z * 0.6, TX + (hx1 + m_sin(na) * s.nw * z * 0.7) * TF, hy1 + m_cos(na) * s.nw * z * 0.7, m.l, 1);
  q = P[13]; y = cy + P[8] * z; ARM(cx, cy + 1.8 * z, cx + P[7] * z, y + (G - 0.4 - y) * q, z, m.c, m.d);
  hd = HEAD[a.id]; hd = k < -0.4 ? hd.u : k < 0.5 ? hd.l : hd.d; sp = hd[0]; e = TF > 0; x = TX + hx1 * TF; u = m_round(e ? x - hd[1] : x + hd[1] - sp[0].length + 1); v = m_round(hy1 - hd[2]); if (v + sp.length > G + 1) v = m_round(G + 1 - sp.length); w = s.ear * (big ? 1 : z + 0.12); a.hx = u + sp[0].length / 2; a.hy = v; i = P[6];
  q = HPI + 0.18 + 1.05 * (1 - i) - (k > 0.5 ? 0.7 : k < -0.4 ? -0.6 : 0); x = e ? u + hd[3] : u + sp[0].length - 1 - hd[3]; y = v + hd[4] + 0.6; EAR(x + (e ? 1.6 : -1.6), y, e ? q - 0.36 : PI - q + 0.36, s.torn ? w * 0.6 : w * 0.95, 1, m.d); EAR(x, y, e ? q : PI - q, w, 1.1, m.c, m.l);
  if (a.bl > 0) { w = m.k; m.k = m.d; m.K = m.d; zsp(sp, m, u, v, !e); m.k = w; m.K = w; } else zsp(sp, m, u, v, !e);
}
/* the joey: 0 deep in the pouch, 1 looks out, 2 climbs out, 3 on the grass, 4 dives in head first */
var JOEY = { s1: ['e.e..', 'eee..', 'ckcc.', 'cccn.', '.ll..'], s2: ['.e.e.', '.eee.', 'ckcc.', 'cccn.', 'ccc..', '.cc..'], g0: ['....e.e.', '....eee.', '....ckcn', '...cccl.', '.ccccl..', '.cccc...', 'c.ccc...', 'cc..cc..'], g1: ['.....ee..', '....cccc.', '...ccckcn', '.ccccll..', 'ccccc....', 'c..ccc...'], g2: ['.........', '.........', '..ccc....', '.ccccc.e.', 'cccccccee', 'c.cc..ckn', 'cc.cc.ll.'], d: ['.c...', 'cc.c.', '.ccc.', '..ccc', '..ccc'], d2: ['c..c.', 'cc.cc', '.ccc.'] };
function POUCH(a, S, M, m, c, sn, by, bl, z) {
  var J = S.J, v = 0.42, w = 3.6 * z, x = c * bl * v + sn * w, y = by - sn * bl * v + c * w, P = { c: M.Jc, e: M.Jc, k: M.ey, n: M.no, l: M.Jl }, f = TF < 0, bob = J.st === 1 ? m_round(0.6 * m_sin(S.T * 1.1) - 0.2) : 0, X = TX + x * TF, sp;
  a.px = X; a.py = y; if (J.st === 1 && a.P[0] < 0.4 && a.hp < 0) { sp = JOEY.s1; zsp(sp, P, m_round(f ? X - 4 : X), m_round(y - 4 - bob), f); } else if (J.st === 1) { zsp(JOEY.s1.slice(0, 4), P, m_round(f ? X - 3 : X - 1), m_round(y - 3), f); }
  else if (J.st === 2) { sp = JOEY.s2; zsp(sp, P, m_round(f ? X - 5 : X + 1), m_round(y - 4 + J.u * 3), f); } else if (J.st === 4) { sp = J.u < 0.5 ? JOEY.d : JOEY.d2; zsp(sp, P, m_round(f ? X - 4 : X), m_round(y - 3 - (J.u < 0.5 ? 1 : 0)), f); }
  P3(0, x - 2.4 * z * c - 0.6 * z, y + 2.4 * z * sn - 0.4, 1.7 * z); P3(1, x - 0.4 * z, y + 0.6 * z, 1.7 * z); CHAIN(2, m.l); zl(CX[0], CY[0] - 1.6 * z, CX[1] + (f ? -1.4 : 1.4) * z, CY[1] - 1.2 * z, m.d, 1);
}
function JOEYRUN(S, k, M) {
  var J = S.J, a = S.A.W, dt = k.dt, want = a.md === 3 && a.pl[1] === 'joey' && a.hp < 0, P = { c: M.Jc, e: M.Jc, k: M.ey, n: M.no, l: M.Jl }, h, home = a.px === undefined ? a.x + 4 : a.px + a.D * 2, x, sp, q, y; J.t += dt;
  if (J.st === 0) { if (J.t > 0.7) { J.st = 1; J.t = 0; } }
  else if (J.st === 1) { if (want && J.t > 3.5) { J.st = 2; J.t = 0; J.u = 0; } }
  else if (J.st === 2) { J.u = clamp(J.t / 0.6, 0, 1); if (J.t > 0.6) { J.st = 3; J.t = 0; J.x = home + a.D * 2; J.D = a.D; J.h = -1; J.g = J.x + a.D * 6; J.n = 0; } }
  else if (J.st === 3) {
    if (J.h >= 0) { J.h += dt / 0.42; if (J.h >= 1) { J.x = J.x1; J.h = -1; J.w = 0.12; } }
    else { J.w = m_max(0, (J.w || 0) - dt); if (!want || J.t > 9) J.g = home + a.D * 1.5; if (J.w <= 0) { q = J.g - J.x; if (m_abs(q) > 0.8) { J.D = q > 0 ? 1 : -1; J.x0 = J.x; J.x1 = J.x + J.D * m_min(4, m_abs(q)); J.h = 0; } else if (!want || J.t > 9) { J.st = 4; J.t = 0; J.u = 0; J.D = -a.D; } else if (J.t > 5 && J.n === 0) { J.n = 1; J.g = home + a.D * 3; } else J.D = J.n ? -a.D : a.D; } }
    x = J.h >= 0 ? J.x0 + (J.x1 - J.x0) * J.h : J.x; h = J.h >= 0 ? 12 * J.h * (1 - J.h) : 0; sp = J.h >= 0 ? JOEY.g1 : J.n === 0 && J.t > 1.6 && J.t % 3 < 2.2 ? JOEY.g2 : JOEY.g0; y = gyat(x) + 1; zsp(sp, P, m_round(x - 4), m_round(y - sp.length - h + 0.5), J.D < 0);
  }
  else if (J.st === 4) { J.u = clamp(J.t / 0.7, 0, 1); if (J.t > 0.7) { J.st = 0; J.t = 0; } }
}
/* ---- what each kangaroo does in its place ---- */
function POSE(a, S) {
  var t = a.t, s = m_sin(t * 0.9 + a.ph), w, q, i, V = TG, act = a.md === 3 ? a.pl[1] : a.md === 1 ? 'rise' : 'go'; for (i = 0; i < NP_; i++) V[i] = REST[i]; V[1] += 0.02 * s; V[6] = m_sin(S.T * 1.3 + a.ph) > 0.8 ? 0.7 : 1; a.dn = 0;
  switch (act) {
    case 'go': case 'leap': V[1] = 0.5; V[2] = 6.8; V[3] = 0.95; V[6] = 0.6; break;
    case 'rise': V[1] = 0.55; break;
    case 'joey': if (S.J.st > 1) { V[3] = 0.3; V[4] = 1; V[1] = 0.36; } break;
    case 'look': V[3] = 1.15; q = (t + a.ph * 2) % 9; V[1] = 0.42; if (q > 6) { V[3] = 0.6; V[1] = 0.28; } V[6] = m_sin(S.T * 1.9 + a.ph) > 0.2 ? 1 : 0.62; break;
    case 'gaze': V[1] = 0.44; V[3] = 1.2; V[4] = -1; break;
    case 'graze': q = (t + a.ph * 1.3) % 13; if (q < 10.6 || a.cq >= 0) { a.dn = 1; V[1] = a.id === 'R' ? -0.06 : -0.2; V[2] = a.id === 'R' ? 8 : 7.6; V[3] = (a.id === 'R' ? -0.6 : -0.5) + 0.09 * m_sin(t * 4); V[4] = 1; V[7] = 1.8 - a.ch; V[8] = 6; V[9] = 3 - a.ch; V[10] = 6; V[13] = 1; V[11] = 0.02; V[6] = m_sin(S.T * 1.7 + a.ph) > 0.7 ? 0.6 : 0.95; V[12] = a.cf; } else { V[1] = 0.34; V[3] = 0.9; } break;
    case 'lie': V[0] = 1; V[3] = 1.1 + 0.04 * s; V[7] = 3; V[8] = 3; V[9] = 4.4; V[10] = 3; V[6] = m_sin(S.T * 1.5 + a.ph) > 0.5 ? 0.6 : 1; break;
    case 'doze': V[0] = 1; V[1] = 0.05; V[3] = 0.3 + 0.07 * s; V[4] = 0; V[7] = 3; V[8] = 2.4; V[9] = 4.6; V[10] = 2.4; V[6] = m_sin(S.T * 0.7 + a.ph) > 0.85 ? 0.95 : 0.5; break;
    case 'huddle': V[1] = 0.42; V[2] = 6; V[3] = 0.6 + 0.05 * s; V[6] = m_sin(S.T * 1.1 + a.ph) > 0.7 ? 0.6 : 0.2; V[7] = 2; V[8] = 3.6; V[9] = 2.8; V[10] = 3.4; break;
    case 'brave': V[1] = 0.4; V[2] = 6.4; V[3] = 0.5 + 0.05 * m_sin(t * 2.3); V[6] = 0.05; break;
    case 'shake': q = (t + 2) % 5.4; w = smooth01(q, 1.6, 2) * (1 - smooth01(q, 3.2, 3.7)); V[1] = 0.5 + 0.08 * w * m_sin(t * 13); V[3] = 0.9 + 0.35 * w * m_sin(t * 13 + 1); V[6] = 0.45 + 0.45 * w * m_sin(t * 13 + 2); V[2] = 6.6; break;
    case 'slip': V[1] = 0.5; V[2] = 6.8; V[3] = 0.95; if (a.slp > 0.01) { V[1] = 0.5 + 0.3 * a.slp; V[2] = 6.8 - 4 * a.slp; V[12] = 6 * a.slp; V[7] = 4; V[8] = -1; V[9] = 5; V[10] = 0; V[6] = 0; } break;
    case 'splash': V[1] = 0.55; V[2] = 7; V[3] = 1; V[6] = 0.9; break;
  }
  if (S.fl > 0.2 && S.lit > 0.5 && act !== 'doze') V[6] = 1;
}
/* grazing, a kangaroo walks on five limbs: hands and tail carry it while both hind feet swing forward together, then the hands reach on */
function CRAWL(a, dt) {
  var q, x1; a.cl = a.ct = a.ch = a.cf = E7;
  if (a.md !== 3 || a.pl[1] !== 'graze') { a.cq = -1 - E7; a.gD = 0; return; }
  if (!a.gD) a.gD = a.pl[2]; a.cw -= dt;
  if (a.cq < 0) { if (a.dn && a.P[13] > 0.95 && a.cw < 0 && m_abs(a.fs - a.D) < 0.05) { if ((a.x - a.pl[0]) * a.gD > 3) { a.gD = -a.gD; a.cw = 2.4; } else { a.cq = 0; a.cx0 = a.x; } } return; }
  a.cq += dt / 1.7; q = a.cq; if (q >= 1) { a.cq = -1 - E7; a.x = a.cx0 + 3 * a.gD; a.cw = 2 + 1.3 * hsh(a.nh++ + a.ph); return; }
  x1 = 3 * smooth01(q, 0.1, 0.6); a.x = a.cx0 + x1 * a.gD; a.cl = 1.2 * m_sin(PI * clamp((q - 0.1) / 0.5, 0, 1)); a.ct = x1 * (1 - smooth01(q, 0.65, 0.95)); a.ch = x1 / SPEC[a.id].z * (1 - smooth01(q, 0.65, 0.95)); a.cf = (q < 0.6 ? 1.4 * m_sin(PI * clamp((q - 0.1) / 0.5, 0, 1)) : 0);
}
/* ---- moving about: md 1 finishing, 2 on the way, 3 settled ---- */
function ap(v, t, d) { return v < t ? m_min(t, v + d) : m_max(t, v - d); }
var OFF_L = [-30, 'off', -1], OFF_R = [160, 'off', 1];
function same(a, b) { return a === b || a[1] === b[1] && a[2] === b[2] && String(a[0]) === String(b[0]); }
function STEP_(a, S, k) {
  var dt = k.dt, want = PL[S.sh][a.id], r, L, tx, d, i, b, q, hold = 0, act, s = SPEC[a.id], len, off = 0;
  if (!want) { want = a.x < 64 ? OFF_L : OFF_R; if (a.pl === OFF_L || a.pl === OFF_R) want = a.pl; }
  else if (a.x < -20 || a.x > 148) { q = want[0].length ? want[0][0] : want[0]; q = want[3] ? want[3] > 0 ? 156 : -26 : q > 64 ? 156 : -26; if (m_abs(a.x - q) > 40 && a.hp < 0) a.x = q; }
  if (!same(want, a.pl)) { a.wt -= dt; if (a.wt <= 0) { a.pl = want; if (a.md !== 2) a.md = 1; a.wt = s.wt || 0.1; a.slp = 0; a.wq = 0; } } else a.pl = want;
  r = a.pl[0]; act = a.pl[1]; a.t += dt; a.bl = m_sin(S.T * 0.83 + a.ph * 3) > 0.97 || a.md === 3 && act === 'doze' ? 1 : 0; L = r.length ? r : null; off = a.pl === OFF_L || a.pl === OFF_R;
  if (a.md === 1 && a.P[0] < 0.1 && a.hp < 0 && (a.id !== 'W' || S.J.st < 2)) a.md = 2;
  if (a.md === 2 && a.hp < 0) { tx = L ? clamp(a.x, L[0], L[1]) : r; if (m_abs(tx - a.x) < 0.3) { a.md = 3; a.t = 0; tx = undefined; a.go = a.pl[2]; } }
  if (a.md === 3 && a.hp < 0) {
    if (L) { a.wq = m_max(0, a.wq - dt); if (act === 'slip' && a.wq > 0) { q = 2.2 - a.wq; a.slp = smooth01(q, 0, 0.25) * (1 - smooth01(q, 1.1, 1.8)); } else a.slp = 0; if (a.go > 0 && a.x >= L[1] - 1.5) { a.go = -1; if (act !== 'race') a.wq = m_max(a.wq, 1); } else if (a.go < 0 && a.x <= L[0] + 1.5) { a.go = 1; if (act !== 'race') a.wq = m_max(a.wq, 1); } tx = a.wq > 0 ? undefined : a.go > 0 ? L[1] : L[0]; if (a.wq > 0 && a.wq < 0.5 && act !== 'slip') a.D = a.go; } else a.D = a.gD || a.pl[2];
  }
  if (a.hp < 0 && tx !== undefined) {
    d = tx > a.x ? 1 : -1; if (d !== a.D) a.D = d;
    if (m_abs(a.fs - a.D) < 0.1) {
      if (a.md === 2) for (i = 0; i < 4; i++) { b = S.A[IDS[i]]; if (b === a || b.x < -16 || b.x > 142) continue; q = (b.x - a.x) * d; if (b.md === 2 && (b.D === d ? q > 0 && q < 26 : q > 0 && q < 30 && IDS[i] < a.id)) hold = 1; }
      if (hold && a.hd < 1.4) a.hd += dt; else { a.hd = hold ? 0.6 : 0; len = m_min(s.hop * (act === 'leap' && a.md === 3 ? 1.05 : 1), m_abs(tx - a.x)); if (m_abs(tx - a.x) > len && m_abs(tx - a.x) < len * 1.5) len = m_abs(tx - a.x) / 2; a.hp = 0; a.x0 = a.x; a.x1 = a.x + d * len; a.hh = s.hh * s.z * m_min(1, 0.25 + 0.75 * len / s.hop); a.hv = 1 / (s.ht * (0.62 + 0.38 * len / s.hop) * (S.hurry || off || a.x0 < 0 || a.x0 > 128 ? 0.82 : 1)); }
    }
  }
  if (a.hp >= 0) { a.hp += dt * a.hv; if (a.hp >= 1) { a.x = a.x1; a.hp = -1; a.nh++; a.land = 1; if (a.md === 3 && L) { if (act === 'slip' && a.nh % 3 === 0) a.wq = 2.2; else if (act === 'leap' && a.nh % 6 === 0) a.wq = 1.3; else if (act === 'splash') a.wq = 0.5 + 0.7 * (a.nh & 1); } else if (a.md === 2 && m_abs((L ? clamp(a.x, L[0], L[1]) : r) - a.x) > 0.5 && !(PL[S.sh][a.id] && !same(PL[S.sh][a.id], a.pl))) { a.hp = 1e-9; d = a.D; tx = L ? clamp(a.x, L[0], L[1]) : r; if ((tx - a.x) * d > 0) { len = m_min(s.hop, m_abs(tx - a.x)); if (m_abs(tx - a.x) > len && m_abs(tx - a.x) < len * 1.5) len = m_abs(tx - a.x) / 2; a.x0 = a.x; a.x1 = a.x + d * len; a.hh = s.hh * s.z * m_min(1, 0.25 + 0.75 * len / s.hop); a.hv = 1 / (s.ht * (0.62 + 0.38 * len / s.hop) * (S.hurry || off || a.x0 < 0 || a.x0 > 128 ? 0.82 : 1)); } else a.hp = -1; } } else { HOPAT(a.hp); a.x = a.x0 + (a.x1 - a.x0) * HK[7]; } }
  a.hw = ap(a.hw, a.hp >= 0 ? m_min(1, a.hh / (s.hh * s.z) + 0.25) : 0, dt * (a.hp >= 0 ? 9 : 5)); a.fs = ap(a.fs, a.D, dt * 4.2); a.gyv = gyat(a.x);
  POSE(a, S); q = 1 - m_exp(-dt * 6); for (i = 0; i < NP_; i++) if (i !== 5) a.P[i] += (TG[i] - a.P[i]) * (i === 0 ? 1 - m_exp(-dt * 3.2) : i > 6 && i < 11 || i === 13 || i === 6 ? 1 - m_exp(-dt * 14) : q); a.P[5] = ap(a.P[5], TG[5], dt * 3.5); if (a.md === 3 && act === 'shake') { a.P[1] += (TG[1] - a.P[1]) * 0.4; a.P[3] += (TG[3] - a.P[3]) * 0.4; }
}

/* ---- the far mob in two lanes, and the galahs ---- */
var MOBS = [ /* gathered, pushing off, stretched in the air, landing: far lane and near lane, looking left */
  [['.b....', 'bbbb..', '.bbbb.', '..bb.b', '..b...'], ['b.....', 'bbb...', '.bbbbb', '...b..', '....b.'], ['.b....', 'bbbbbb', '.bb.b.', '......', '......'], ['......', 'bb.bbb', '.bbbb.', '..b...', '.b....']],
  [['..bb......', '.bbb......', 'bbbbb.....', '..bbbbb...', '..bbbbbb..', '...bbbbbb.', '...b.bb.bb', '....bb....'], ['.b........', 'bbbb......', '.bbbbb....', '..bbbbbbbb', '...bbbb.bb', '....bbb...', '......bb..', '.......bb.'], ['.b........', 'bbbb.....b', '.bbbbbbbbb', '...bbbbbb.', '...b..bb..', '.......bb.', '..........', '..........'], ['..........', '.bb.....bb', 'bbbb..bbbb', '..bbbbbbb.', '..bbbbbb..', '...bbbb...', '..bb......', '.bb.......']]];
var MB = [[0, 0, 0.92, 0], [11, 1, 1.05, 0.4], [28, 1, 0.9, 0.7], [42, 0, 1.1, 0.2], [52, 1, 1, 0.55]]; /* place behind the leader, lane, tempo, phase */
function FARMOB(S, k, M) {
  var i, q, u, x, y, h, f, sp, m = PL[S.sh].m; S.mw -= k.dt; if (S.mb < 0) { if (m && S.mw < 0) { S.mb = E7; S.md = S.mn++ & 1 ? -1 : 1; if (S.wi === 4) S.md = 1; S.mw = m + 9; } else return; }
  S.mb += k.dt; q = 0; for (i = 0; i < 5; i++) { x = 134 + MB[i][0] - S.mb * 14 * (S.wi === 4 ? 1.25 : 1); if (x < -14) continue; q = 1; if (x > 130) continue; u = (S.mb * 1.55 * MB[i][2] + MB[i][3]) % 1; f = u < 0.2 ? 0 : u < 0.36 ? 1 : u < 0.8 ? 2 : 3; h = u > 0.24 && u < 0.86 ? 4 * (u - 0.24) * (0.86 - u) / 0.3844 : 0; sp = MOBS[MB[i][1]][f]; y = (MB[i][1] ? 40 + 1.4 * smooth01(x, 60, 20) - 1.2 * smooth01(x, 60, 80) : 37.6) - h * (MB[i][1] ? 3.4 : 2) - (MB[i][1] ? 0.6 : 0); if (S.md > 0) zsp(sp, S.MP, x, y - sp.length, false); else zsp(sp, S.MP, 118 - x, y - sp.length, true); }
  if (!q) S.mb = -1;
}
var GFR = [['.g.....', '.gg....', 'pggggw.', '..gppp.'], ['.......', 'gg.....', 'pggggw.', '..gppp.'], ['.......', '.......', 'pggggw.', '..pppp.', '..pp...'], ['.......', '.......', 'gg.ggw.', '.pppp..', '.pp....']], GSW = [['..p....', '.pp....', 'gppppw.', '..ppp..'], ['.......', 'pp.....', 'gppppw.', '..ppp..'], ['.......', '.......', 'gppppw.', '..ppp..', '..gg...'], ['.......', '.......', 'gppppw.', '.gppp..', '.gg....']],
  GTN = [['.g.', '.g.', 'gpg', '.p.'], ['...', 'g.g', 'gpg', '.p.'], ['...', '...', 'gpg', 'gpg', '.g.'], ['...', 'g.g', 'gpg', '.p.']], GF = [[0, 0], [9, -5], [11, 4], [20, -1], [24, 7], [30, -7], [34, 2]];
function GALAHS(S, k, M) { /* seven galahs cross in front of the rock, wheel so that their breasts flash pink, and leave the way they came */
  var i, u, v, x, y, f, dir, q; if (S.gb < 0) { S.gw -= k.dt; if (S.gw < 0 && GALW[S.wi] && S.H < 2) { S.gb = E7; S.gw = 24; } else return; }
  S.gb += k.dt; q = 0; for (i = 0; i < GF.length; i++) { u = S.gb - GF[i][0] * 0.055; if (u > 13) continue; q = 1; if (u < 0) continue; v = u < 5.4 ? u * 17 : u < 7.4 ? 91.8 + 17 * (2 / PI) * m_sin((u - 5.4) / 2 * PI) : 91.8 - (u - 7.4) * 19; x = 134 - v; y = 25 + GF[i][1] * 0.9 + 1.6 * m_sin(u * 1.1 + i * 0.2) - 6 * smooth01(u, 5.2, 7.6); f = m_floor((u + i * 0.13) * 8 * (0.92 + 0.03 * i)) & 3; dir = u < 6.1 ? -1 : u > 6.7 ? 1 : 0; if (dir) zsp((dir > 0 ? GSW : GFR)[f], S.GP, x - 3, y - 2, dir < 0); else zsp(GTN[f], S.GP, x - 1, y - 2, false); }
  if (!q) S.gb = -1;
}

/* ---- clouds ---- */
function runs(R, X, Y, T) { return Int16Array.from([].concat.apply([], R.map(function (r, y) { return [].concat.apply([], r.split(' ').map(function (q) { q = q.split(/[:*]/).map(Number); return [y + Y, q[0] + X, q[0] + q[2] + X, T[q[1]]]; })); }))); }
var CUM = [ /* 2 lit, 1 half, 0 shade: a broad heap with its tower on the left; a small ragged one; two torn wind clouds */
  ['9:2*4', '7:2*8 15:1*1', '6:2*9 15:1*2', '6:2*7 13:1*4 24:2*4', '4:2*3 7:1*2 9:2*6 15:1*3 21:2*8 29:1*1', '2:2*7 9:1*3 12:2*4 16:1*5 21:2*6 27:1*4', '1:2*5 6:1*6 12:1*3 15:0*4 19:1*4 23:2*3 26:1*6 34:2*3', '0:2*4 4:1*7 11:0*6 17:1*8 25:0*4 29:1*4 33:2*5 38:1*2', '1:1*5 6:0*12 18:1*3 21:0*11 32:1*8', '3:0*13 18:0*20'],
  ['7:2*4', '5:2*7 14:2*2', '3:2*6 9:1*3 12:2*6', '1:2*5 6:1*8 14:2*3 17:1*2', '0:1*6 6:0*9 15:1*5', '3:0*15'],
  ['21:2*7', '15:2*12 27:1*4', '9:2*9 18:1*6 24:2*9', '2:1*8 10:2*6 16:1*12 28:1*9 41:2*4', '7:0*11 20:1*9 31:0*8 40:1*8', '14:0*14 34:0*9'],
  ['11:2*5', '6:2*9 15:1*4', '1:1*7 8:1*9 17:2*7', '6:0*12 20:0*7']];
function slide(R, dx, dy) { var i, n = R.length, y, a, b, m, d, p; dx = m_round(dx); dy = m_round(dy); for (i = 0; i < n; i += 4) { y = R[i] + dy; if (y < 0 || y > 44) continue; a = R[i + 1] + dx; b = R[i + 2] + dx; if (a < 0) a = 0; if (b > W) b = W; m = R[i + 3]; d = DD[m]; p = y * ST + PO; for (a += p, b += p; a < b; a++) if (DD[B[a]] <= d) B[a] = m; } }
function OVE(i, x, q) { var u = (x - 64) / 64;
  switch (i) {
    case 1: return q ? 18.5 + 2.4 * m_sin(u * 2.6 + 0.6) : 8.5 - 3 * u + 1.4 * m_sin(u * 5);
    case 2: return q ? 23 - 3.4 * u : 12.5 + 5 * m_sin(u * 2 + 2.6);
    case 3: return q ? 14 + 4 * m_sin(u * 2.4 + 1) : 4 + 3 * m_sin(u * 3.1);
    case 4: return q ? 27.5 - 4.4 * smooth01(u, -0.2, 0) + 7 * smooth01(u, 0.3, 0.75) + 0.9 * m_sin(u * 31) + 0.6 * m_sin(u * 53) : 21 - 13 * smooth01(u, -0.5, 0.2) + 16 * smooth01(u, 0.4, 1) + 1.2 * m_sin(u * 17 + 1);
    case 8: return q ? 28 - 1.6 * u + 0.8 * m_sin(u * 9) : 18 + 5 * m_sin(u * 3.2 + 0.7);
    case 9: return (q ? 7 : 0) + 23 - 26 * smooth01(u, -0.62, 0.42) + (q ? 3 * smooth01(u, 0.2, 1) : 0);
    case 10: return q ? 24.5 + 2.4 * m_sin(u * 2.7 + 2) : 12 - 7 * m_sin(u * 2.1 + 0.3); } return -14; }
var OVT = null, OVY = [new Float32Array(128), new Float32Array(128)];
function OVERC(S, M) {
  var i, q, x, y, y1, w, p, any = 0, dr, t; for (i = 0; i < 12; i++) if (S.W[i] > 0.004 && OVT[i]) any = 1; if (!any) return;
  for (q = 0; q < 2; q++) { t = OVY[q]; t.fill(0); for (i = 0; i < 12; i++) { w = S.W[i]; if (w < 0.002) continue; if (!OVT[i]) { for (x = 0; x < 128; x++) t[x] += w * -14; continue; } p = OVT[i][q]; for (x = 0; x < 128; x++) t[x] += w * p[x]; } dr = S.op * (q ? 0.8 : 1.3) + (q ? 400 : 0); w = q ? M.ov2 : M.ov1; i = DD[w]; for (x = 0; x < 128; x++) { y1 = m_round(t[x] + OVN[m_floor(x + dr) & 1023] * 0.8); if (y1 > 38) y1 = 38; for (y = 0, p = x + PO; y < y1; y++, p += ST) if (DD[B[p]] <= i) B[p] = w; } } }

/* ---- light, weather and ground over the finished sheets ---- */
function blend(o, c, a) { fb[o] += (c[0] - fb[o]) * a; fb[o + 1] += (c[1] - fb[o + 1]) * a; fb[o + 2] += (c[2] - fb[o + 2]) * a; }
function SCOL(key, S, w3) { var i, h, r = 0.1, g = 0.1, b = 0.1, c, s = 1e-7, w; for (i = 0; i < 12; i++) if (S.W[i] > 0.02) for (h = 0; h < 3; h++) { w = S.W[i] * w3[h]; if (w < 0.01) continue; c = C(SC[WXN[i]][h][key]); r += c[0] * w; g += c[1] * w; b += c[2] * w; s += w; } return [r / s, g / s, b / s]; }
function CMIX(a, w3) { var i, r = [0.1, 0.1, 0.1], c, h; for (h = 0; h < 3; h++) { c = C(a[h]); for (i = 0; i < 3; i++) r[i] += c[i] * w3[h]; } return r; }
function dot(x, y, d, c, a) { x = m_floor(x); y = m_floor(y); if (x < 0 || y < 0 || x >= W || y >= H || DD[B[y * ST + x + PO]] >= d) return; blend((y * W + x) * 3, c, ZONE[y * W + x] ? a * 0.6 : a); }
var GT = new Uint8Array(256), KT = new Uint8Array(256), MOG = new Float32Array(W * H), SNT_ = new Float32Array(1024); /* papers that are grass, papers that are rock */
function KINDS(M) { var i, x, y; [M.gf, M.gm, M.gn, M.gl].forEach(function (m) { GT[m] = 1; GRW[m] = 1; }); GRW[M.bt] = 1; GRW[M.h3] = 0.6; GRW[M.e3] = 0.3; for (i = M.k1; i <= M.k6; i++) KT[i] = 1; for (y = 14; y < H; y++) for (x = 0; x < W; x++) MOG[y * W + x] = 0.42 * m_exp(-m_pow((x - 66 - (y - 44) * 0.5) / 36, 2)) + 0.05; for (i = 0; i < 1024; i++) SNT_[i] = m_sin(i * TAU / 1024); }
function isG(M, m) { return GT[m] === 1; }
function isK(M, m) { return KT[m] === 1; }
function L_GLOW(x, y, r, c, a) { var i, j, u; for (j = m_max(0, m_ceil(y - r)); j < y + r && j < H; j++) for (i = m_max(0, m_ceil(x - r)); i < x + r && i < W; i++) { u = 1 - m_sqrt((i - x) * (i - x) + (j - y) * (j - y) * 1.4) / r; if (u > 0) blend((j * W + i) * 3, c, a * u * u); } }
/* the low sun at the left lies over the grass in long bright strips, and the rock burns red */
function L_LOW(S, M, g, a) { var x, y, p, o, m, q, c = [255, 84, 40], h = [255, 190, 96]; for (y = 36; y < 64; y++) for (x = 0, p = y * ST + PO, o = y * W * 3; x < W; x++, p++, o += 3) { m = B[p]; if (!isG(M, m)) continue; q = 0.6 * m_exp(-m_pow((x - 6 - (y - 34) * 1.4) / 42, 2)) + 0.4 * smooth01(m_sin((y - 28 - (x - 11) * 0.1) * 0.9 + 0.5 * m_sin(x * 0.07)), 0.1, 0.8) * (1 - x / 190); q *= 0.65 + 0.35 * smooth01(x, 24, 64); if (q > 0.02) blend(o, g, m_min(0.7, a * q)); }
  for (y = 14; y < 38; y++) for (x = 18, p = y * ST + 18 + PO, o = (y * W + 18) * 3; x < 109; x++, p++, o += 3) { m = B[p]; if (!isK(M, m)) continue; if (m === M.k3 || m === M.k6) blend(o, h, a * (0.62 - 0.004 * (x - 18))); else if (m !== M.k2 && m !== M.k5) blend(o, c, a * (0.44 - 0.0036 * (x - 18))); } }
var MOW = new Float32Array(256);
function L_MOON(S, M, g, a) { /* moonlight on open grass, the brow and the ribs of the rock, the pale trunks */
  var x, y, p, o, i, m, q, r = g[0], h = g[1], b = g[2]; MOW.fill(0); MOW[M.k3] = MOW[M.k6] = 0.42 * a; MOW[M.tr] = 0.42 * a; MOW[M.e3] = MOW[M.h3] = 0.14 * a; MOW[M.gf] = MOW[M.gm] = MOW[M.gn] = MOW[M.gl] = -1; MOW[M.k1] = MOW[M.k4] = -2;
  for (y = 14; y < 64; y++) for (x = 0, p = y * ST + PO, i = y * W, o = i * 3; x < W; x++, p++, i++, o += 3) { q = MOW[B[p]]; if (q === 0) continue; if (q === -1) q = a * MOG[i]; else if (q === -2) q = a * (0.14 + 0.2 / (1 + DBC[i] * 0.3)); if (y < 18 && x < 62) q *= 0.6; fb[o] += (r - fb[o]) * q; fb[o + 1] += (h - fb[o + 1]) * q; fb[o + 2] += (b - fb[o + 2]) * q; } }
function L_CAST(S, M, w3, kc) { var i, a, x, y, j, c, w, z, al, m, sx, len; for (i = 0; i < 4; i++) { a = S.A[IDS[i]]; if (a.x < -12 || a.x > 140) continue; z = SPEC[a.id].z; y = m_round(a.gyv); sx = 2.6 * w3[1] - 0.7 * w3[0] - 0.5 * w3[2]; len = m_round(2 + 4 * w3[1] * S.eg + 2 * w3[2]); al = (0.3 + 0.14 * w3[1]) * (0.45 + 0.55 * S.eg); for (j = 0; j < len; j++) { if (y + j > 63) break; c = a.x + sx * j - 1 * z * (a.fs || 1); w = 10 * z * m_sqrt(m_max(0, 1 - m_pow((j + 0.3) / (len + 0.6) * 1.5 - 0.5, 2))); for (x = m_ceil(c - w); x <= c + w; x++) { if (x < 0 || x >= W) continue; m = B[pI(x, y + j)]; if (!isG(M, m)) continue; blend(((y + j) * W + x) * 3, kc, al * (1 - 0.6 * j / len) * (m_abs(x - c) > w - 1.2 ? 0.5 : 1)); } } } }
function L_TREESH(S, M, kc, a) { /* the pool of shade under the gums */ var x, y, o; for (y = 50; y < 64; y++) for (x = 82; x < 128; x++) { if (!isG(M, B[pI(x, y)])) continue; o = m_pow((x - 108 - (y - 57) * 1.2) / 23, 2) + m_pow((y - 57.4) / 4.6, 2) + (NOI[((y * 3) & 63) * W + x] - 0.5) * 1.1; if (o < 1) blend((y * W + x) * 3, kc, a * (o < 0.75 ? 1 : 0.55)); } }
var SHT = new Float32Array(900);
function L_SHADE(S, a) { /* cloud shadows sail over the rock and the valley */ var x, y, o, q; for (x = 0; x < 900; x++) SHT[x] = 1 - a * (1 - smooth01(m_sin((x / 5 - 10 - S.T * 6.4) * TAU / 104) + 0.18 * m_sin(x * 0.11), -0.2, 0.3)); for (y = 14; y < 64; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { q = B[y * ST + x + PO]; if (DD[q] < 0.85) continue; q = SHT[5 * x + 170 - 3 * (y - 14)]; fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= 0.25 + 0.75 * q; } }
function L_WAVE(S, M, g, a) { /* the wind strokes the grass: long bent bands of light run over the plain */
  var x, y, o, p, i, v, u, q, T = S.wp, k = 1024 / TAU, dx = 0.115 * k; for (y = 38; y < 64; y++) { u = (-T * 1.7 + (y - 38) * 0.21 + 1.3 * m_sin(y * 0.31 + T * 0.23)) * k; u -= m_floor(u / 1024) * 1024; q = y >= 54 ? 0.45 : 1; for (x = 0, p = y * ST + PO, i = y * W, o = i * 3; x < W; x++, p++, i++, o += 3) { if (GT[B[p]] === 0) continue; v = SNT_[(u + x * dx) & 1023] + 0.7 * NOI[i] - 0.35; if (v > 0.45) { v = a * (v > 0.85 ? 1 : 0.55); if (q < 1 && x < 52) v *= q; fb[o] += (g[0] - fb[o]) * v; fb[o + 1] += (g[1] - fb[o + 1]) * v; fb[o + 2] += (g[2] - fb[o + 2]) * v; } } } }
function L_GREEN(S, M, a, w3) { /* after rain the valley turns green from the left, and slowly fades to gold again */
  if (a < 0.02) return; var x, y, p, o, i, q, c = CMIX(['#74c470', '#4c8468', '#2c7478'], w3), r = c[0], g = c[1], b = c[2]; for (x = 0; x < W; x++) GRX[x] = 0.72 * smooth01(a * 1.5 - x / 256, 0, 0.5); for (y = 34; y < 64; y++) for (x = 0, p = y * ST + PO, i = y * W, o = i * 3; x < W; x++, p++, i++, o += 3) { q = GRW[B[p]]; if (q === 0) continue; q *= GRX[x] * (0.8 + 0.4 * NOI[i]); fb[o] += (r - fb[o]) * q; fb[o + 1] += (g - fb[o + 1]) * q; fb[o + 2] += (b - fb[o + 2]) * q; } }
var GRX = new Float32Array(W), GRW = new Float32Array(256);
var ALF = new Float32Array(256), ALB = new Float32Array(256), NMAT = Object.keys(MATS).length;
function L_FOG(S, M, c, a) { /* the mist lies in the valley: the top of the rock, tree tops and the heads of the mob stand out of it */
  var i, d, x, y, p, o, q, u, T = S.T, br = 0.5 + 0.5 * m_sin(T * 0.36 - 0.8), w; for (i = 0; i < NMAT; i++) { d = DD[i]; ALF[i] = d < 0.85 ? 0 : d < 1.3 ? 0.97 : d < 1.75 ? 0.96 : d < 2.05 ? 0.9 : d < 2.25 ? 0.72 : d < 2.35 ? 0.62 : d < 3 ? 0.4 : d < 3.7 ? 0.3 : d < 4 ? 0.12 : d < 5 ? 0.6 : 0.2; ALB[i] = d < 1 ? 4.4 : d < 1.4 ? 3.4 - 1.4 * br : d < 1.68 ? 9 - 3.4 * br : 3; }
  ALF[M.fg] = ALF[M.fl] = 0.5; ALF[M.fm] = 0.3; ALF[M.wt] = 0.66;
  for (y = 14; y < 64; y++) { u = 1.5 * m_sin(y * 0.4 - T * 0.3); w = 0.55 + 0.45 * m_sin((y - 40) * 0.34 - T * 0.12); for (x = 0, p = y * ST + PO, i = y * W, o = i * 3; x < W; x++, p++, i++, o += 3) { d = B[p]; q = ALF[d]; if (q < 0.01) continue; if (DD[d] > 4.1 && DD[d] < 5) { q = 0.72 * smooth01(y + 1.2 * m_sin(x * 0.14 + T * 0.5), GYT[x + 40] - 10, GYT[x + 40] - 3); } else if (q > 0.94) { d = (DBC[i] + 1.2 * m_sin(x * 0.12 + T * 0.4) + u * 0.5) / ALB[d] - 0.35; if (d <= 0) continue; if (d < 1) q *= d; } else { q *= 0.86 + 0.3 * w + 0.16 * m_sin(x * 0.07 + y * 0.2 - T * 0.4); if (q > 0.96) q = 0.96; } q *= a; fb[o] += (c[0] - fb[o]) * q; fb[o + 1] += (c[1] - fb[o + 1]) * q; fb[o + 2] += (c[2] - fb[o + 2]) * q; } } }
var SNA = new Float32Array(256), SNT = new Float32Array(256);
function snset(m, a, t) { SNA[m] = a; SNT[m] = t; }
function L_SNOW(S, M, w3) { /* one paper after another turns white; the golden grass still pricks through, the rock keeps its walls and only wears a cap */
  var x, y, p, o, i, q, v = S.cov * 1.2, c = CMIX(['#fcfeff', '#ecdcf4', '#bccefa'], w3), d = CMIX(['#c4d8f4', '#b4a0d8', '#7c94dc'], w3), sl = clamp(S.W[10] * 1.2, 0, 1), m, t; if (sl > 0.02) c = mix(c, d, 0.3 * sl); SNA.fill(0);
  snset(M.h1, 0.55, 0); snset(M.h2, 0.6, 0.1); for (i = M.k1; i <= M.k6; i++) snset(i, 0.92, 0.2); snset(M.e3, 0.66, 0.2); snset(M.h3, 0.8, 0.24); snset(M.fg, 0.7, 0.26); snset(M.gf, 0.88, 0.36); snset(M.gm, 0.92, 0.46); snset(M.gn, 0.92, 0.58); snset(M.gl, 1, 0.58); snset(M.b1, 0.9, 0.5); snset(M.b2, 0.9, 0.5); snset(M.lo, 0.3, 0.7); snset(M.l3, 0.6, 0.7); snset(M.l2, 0.86, 0.5); snset(M.lf, 0.3, 0.6);
  for (y = 1; y < 64; y++) for (x = 0, p = y * ST + PO, i = y * W, o = i * 3; x < W; x++, p++, i++, o += 3) { m = B[p]; t = SNA[m]; if (t < 0.01) continue; if (isK(M, m)) { q = B[p - ST]; if (!isK(M, q) || q < M.k4 && m >= M.k4) q = 1; else { q = B[p - 2 * ST]; if (y < 2 || isK(M, q) && !(q < M.k4 && m >= M.k4)) continue; q = 0.6; } q *= smooth01(v - SNT[m], 0, 0.2); } else if (m === M.b1 || m === M.b2) { q = B[p - ST]; if (q === M.b1 || q === M.b2) continue; q = smooth01(v - SNT[m], 0, 0.2); } else if (m === M.h1 || m === M.h2) q = smooth01(v - SNT[m] - m_min(9, DBC[i]) * 0.035 - 0.16 * NOI[i], 0, 0.12); else if (m === M.lf || m === M.l2 || m === M.lo || m === M.l3) q = smooth01(v - SNT[m], 0, 0.3); else { q = smooth01(v - SNT[m] * (1 - 0.7 * sl) - NOI[i] * (0.62 + 0.3 * sl), -0.02, 0.07); } q *= t; if (q < 0.01) continue; t = m === M.gn ? 0.26 * smooth01(NOI[i], 0.45, 0.7) : m === M.gm ? 0.24 : m === M.h2 || m === M.h1 ? 0.4 : 0.06; fb[o] += (c[0] + (d[0] - c[0]) * t - fb[o]) * q; fb[o + 1] += (c[1] + (d[1] - c[1]) * t - fb[o + 1]) * q; fb[o + 2] += (c[2] + (d[2] - c[2]) * t - fb[o + 2]) * q; } }
function L_TRACK(S, M, w3, dt) { /* long prints in pairs, one landing after another; splashes on wet ground */ var i, q, c = CMIX(['#7c9ccc', '#7c68a8', '#4460b0'], w3), al = clamp((S.cov - 0.5) * 3, 0, 1), a, n, x; for (i = 0; i < 4; i++) { a = S.A[IDS[i]]; if (a.land) { a.land = 0; x = m_round(a.x); if (S.cov > 0.55 && x > 1 && x < 122) { S.tr.push([x, m_round(gyat(x)) + 1, a.D, E7]); if (S.tr.length > 60) S.tr.shift(); } if (S.wet > 0.4 && S.cov < 0.5 && (a.pl[1] === 'splash' || S.wi === 8)) SPLASH(S, a.x + 2 * a.D, gyat(a.x), SPEC[a.id].z); } } if (al < 0.01) { if (S.cov < 0.3) S.tr.length = 0; return; } for (i = 0; i < S.tr.length; i++) { q = S.tr[i]; q[3] = m_min(1, q[3] + dt * 3); for (n = 0; n < 3; n++) { if (isG(M, B[pI(clamp(q[0] + n * q[2], 0, 127), m_min(63, q[1]))])) blend((m_min(63, q[1]) * W + clamp(q[0] + n * q[2], 0, 127)) * 3, c, 0.7 * al * q[3]); } } }
function SPLASH(S, x, y, z) { var i; for (i = 0; i < 9; i++) S.dr_.push({ x: x + (i - 4) * 0.8, y: y - 1, vx: (i - 4) * 5 * z + rR(-3, 3), vy: -(26 + 14 * hsh(i * 3.3)) * z, l: E7 }); if (S.dr_.length > 60) S.dr_.splice(0, S.dr_.length - 60); }
function L_DROPS(S, dt, c) { var i, q; for (i = S.dr_.length - 1; i >= 0; i--) { q = S.dr_[i]; q.l += dt; q.vy += 90 * dt; q.x += q.vx * dt; q.y += q.vy * dt; if (q.l > 0.75 || q.vy > 0 && q.y > gyat(q.x) + 1) { S.dr_.splice(i, 1); continue; } dot(q.x, q.y, 9, c, 0.9); dot(q.x - q.vx * 0.03, q.y - q.vy * 0.03, 9, c, 0.5); } }
var RFL = new Float32Array(128 * 3);
function L_MIRROR(S, M, w3) { /* the billabong gives the rock back upside down; wind and rain break the picture */
  var x, y, p, o, q, s, sx, W_ = S.W, am = 0.5 + 1.25 * W_[5] + 1.5 * W_[4] + 1.2 * W_[2] + 2 * W_[8] + 0.8 * W_[9], al = 0.84 - 0.2 * W_[1] - 0.3 * (W_[5] + W_[2] + W_[9]) - 0.36 * (W_[8] + W_[4]) - 0.3 * S.ice, T = S.T, oo, u; if (al < 0.05) return;
  for (y = WY0; y < WY1; y++) { sx = m_max(8, m_round(35 - (y - 38) * 1.9)); u = m_sin(y * 1.9 + T * 1.3); for (x = 0; x < W; x++) { p = y * ST + x + PO; if (B[p] !== M.wt) continue; q = m_round(am * (u + 0.5 * m_sin(x * 0.21 + y * 2.3 - T * 1.7))); q = x + q; if (q < 0) q = 0; if (q > 127) q = 127; s = B[sx * ST + q + PO]; o = (y * W + x) * 3; if (DD[s] > 2) { s = 0; oo = (4 * W + 40) * 3; } else oo = (sx * W + q) * 3; s = al * (y < 38 ? 0.5 : 1); fb[o] += (fb[oo] * 0.95 - fb[o]) * s; fb[o + 1] += (fb[oo + 1] * 0.95 - fb[o + 1]) * s; fb[o + 2] += (fb[oo + 2] - fb[o + 2]) * s; } } }
function L_WATER(S, M, w3, g, sk) { /* glints run over the billabong; the moon draws a path; rings where drops fall; ice creeps in from the shore */
  var y, x, a, b, l, r, T = S.T, i, q, o, h, pth = S.eg * w3[2] * 0.6, n; for (y = WY0 + 1; y < WY1; y++) { l = m_max(0, WL[y]); r = m_min(127, WR[y]); h = (r - l) / 2; if (h < 1) continue; for (i = 0; i < 3; i++) { q = hsh(y * 3.7 + i * 11.3); x = (l + r) / 2 + (q * 2 - 1) * h * 0.86 + 1.5 * m_sin(T * 0.5 + y); a = 1.4 + q * 3.4; b = m_sin(S.wp * (0.8 + q) - y * 1.1 + i * 2.1); if (b < 0.15) continue; b = (b - 0.15) * 0.62 * (1 - 0.7 * S.ice); for (o = m_ceil(x - a); o <= x + a; o++) if (o >= 0 && o < W && B[pI(o, y)] === M.wt) blend((y * W + o) * 3, g, b); }
    if (pth > 0.05) { a = 1.6 + (y - 38) * 0.22 + 0.9 * m_sin(T * 1.7 + y * 1.7); q = SUN[2][0] + 0.6 * m_sin(y * 2.3 + T); for (o = m_ceil(q - a); o <= q + a; o++) if (B[pI(o, y)] === M.wt) blend((y * W + o) * 3, g, pth); }
    if (S.ice > 0.1) for (o = m_ceil(l); o < r; o++) if (B[pI(o, y)] === M.wt && (o - l < 7 * S.ice + 3 * m_sin(y * 2.1) || r - o < 7 * S.ice + 3 * m_sin(y * 1.7))) blend((y * W + o) * 3, g, 0.5 * S.ice); }
  if (S.rnf > 0.08) for (i = 0; i < 9; i++) { q = (T * 1.1 + i * 0.31) % 1; n = m_floor(T * 1.1 + i * 0.31); x = 22 + 62 * hsh(n * 3.1 + i * 7.7); y = 40 + m_floor(8 * hsh(n * 5.3 + i)); a = 0.7 + q * 2.6; for (o = -1; o < 2; o += 2) { b = m_round(x + o * a); if (B[pI(clamp(b, 0, 127), y)] === M.wt) blend((y * W + b) * 3, g, 0.75 * (1 - q) * m_min(1, S.rnf * 2)); } if (q > 0.3) { b = m_round(x); if (B[pI(b, y - 1)] === M.wt) blend(((y - 1) * W + b) * 3, g, 0.4 * (1 - q)); } } }
function L_FLOOD(S, M, g) { /* the risen water runs to the left in long streaks */ var i, x, y, u, o, T = S.T, l, r, w, j; if (S.flo < 0.3) return; for (i = 0; i < 16; i++) { u = (T * (0.16 + 0.06 * hsh(i)) + hsh(i * 5.3)) % 1; y = 38 + i % 14; l = WL[y]; r = WR[y]; x = r - (r - l) * u; w = 4 + 5 * hsh(i * 2.7); for (j = 0; j < w; j++) { o = m_round(x + j); if (o >= 0 && o < W && B[pI(o, y)] === M.wt) blend((y * W + o) * 3, g, 0.6 * S.flo * m_sin((j + 0.5) / w * PI)); } } }
/* falls down the grooves of the rock: x, top, foot, girth, how early they start */
var FALLS = [[62, 18, 34, 1, 0.1], [46, 20, 33, 0, 0.3], [83, 24, 34, 0, 0.45], [33.4, 25, 34, 0, 0.6], [90, 15, 34, 1, 0.6]];
function L_FALL(S, M, g, sk) { var i, j, y, f, a, w, v, x, n; if (S.fal < 0.03) return; for (i = 0; i < 5; i++) { f = FALLS[i]; a = smooth01(S.fal, f[4] * 0.8, f[4] * 0.8 + 0.25); if (a < 0.02) continue; w = f[3] + (S.flo > 0.7 ? 1 : 0); n = f[1] + (f[2] - f[1]) * a; for (y = f[1]; y < n; y++) for (j = 0; j <= w; j++) { v = m_sin(y * 0.8 - S.T * 8 + j * 2.1 + i) + 0.5 * m_sin(y * 0.31 - S.T * 6 + j * 4); if (v < -0.85) continue; x = f[0] + j + 0.7 * m_sin(y * 0.5 + f[0]); dot(x, y, 1.75, v > 0.4 ? g : sk, (v > 0.4 ? 0.95 : 0.7) * m_min(1, a * 2) * (j ? 0.7 : 1)); }
    if (a > 0.6) for (j = 0; j < 6; j++) { v = (S.T * (1.2 + 0.3 * (j % 3)) + hsh(j + i * 7)) % 1; x = f[0] + 0.5 + (hsh(j * 3.7 + i) - 0.5) * 9 * v; y = f[2] - (1 + 2.4 * hsh(j * 1.9)) * 4 * v * (1 - v) + 0.5; dot(x, y, 1.82, g, 0.7 * (1 - v)); } } }
function L_SHINE(S, M, g, a) { /* the wet rock shines: light slides down its ribs */ var x, y, o, p, m, v; for (y = 15; y < 35; y++) for (x = 20, p = y * ST + 20 + PO, o = (y * W + 20) * 3; x < 108; x++, p++, o += 3) { m = B[p]; if (!isK(M, m) || m === M.k2 || m === M.k5) continue; v = m_sin(x * 0.74 + 0.6 * m_sin(y * 0.4)) + 0.5 * m_sin(y * 0.33 - S.T * 0.9 + x * 0.19); if (v > 0.75) blend(o, g, a * (m === M.k3 || m === M.k6 ? 0.5 : 0.3)); } }
function L_FRONT(S, M, c, a) { /* a curtain of rain walks across the valley, hides the rock and gives it back */ var x, y, u, cx = (S.T * 9 + 60) % 210 - 40, q, p; for (y = 16; y < 48; y++) for (x = 0, p = y * ST + PO; x < W; x++, p++) { q = DD[B[p]]; if (q < 0.85 || q > 2.35) continue; u = (x + (y - 16) * 0.5 - cx) / 25; if (u < -1 || u > 1) continue; u = (1 - u * u) * (0.84 + 0.16 * m_sin((x + y * 0.5) * 0.9)) * (y > 38 ? 1 - (y - 38) / 10 : 1); blend((y * W + x) * 3, c, a * u); } }
var PUD = [[56, 62, 7], [84, 61, 6], [106, 62, 6], [28, 57, 5], [18, 55, 4], [70, 57, 5], [40, 60, 5]];
function L_WET(S, M, w3, sk, g) { var i, j, p, x, w, a = clamp(S.wet, 0, 1), u, T = S.T; for (i = 0; i < 7; i++) { p = PUD[i]; u = clamp(a * 8 - i, 0, 1); if (u < 0.05) continue; for (j = -1; j < 2; j++) { w = p[2] * u * (j === 0 ? 1 : 0.62) + 0.7 * m_sin(i * 3 + j); for (x = m_ceil(p[0] + j * 1.5 - w); x <= p[0] + j * 1.5 + w; x++) if (x >= 0 && x < W && p[1] + j < 64 && isG(M, B[pI(x, p[1] + j)])) blend(((p[1] + j) * W + x) * 3, sk, ZONE[(p[1] + j) * W + x] ? 0.34 : 0.62); } if (S.rnf > 0.1) { u = (T * 0.9 + i * 0.37) % 1; w = u * p[2] * 0.7; for (j = -1; j < 2; j += 2) { x = m_round(p[0] + j * w); if (x >= 0 && x < W && isG(M, B[pI(x, p[1])])) blend((p[1] * W + x) * 3, g, 0.6 * (1 - u)); } } } }
function L_RAIN(S, M, dt, c, w3) { var i, q, n = S.rn.length, want = S.rnf * n, heavy = S.W[8] + S.W[4], v, sl, l, j, a, y0; if (W3.strip) return; sl = 0.06 + 0.66 * S.W[4]; v = 60 + 44 * heavy - 18 * S.W[10]; l = m_round(2 + 2.6 * heavy); for (i = 0; i < n; i++) { q = S.rn[i]; if (!q.on) { if (i < want) { q.on = true; q.y = rR(-40, -4); q.x = rR(-40, 132); } else continue; } y0 = 50 + q.d * 6; q.y += v * q.s * dt; q.x += v * q.s * sl * dt; if (q.y > y0) { if (q.y < y0 + 8 && i % 2 === 0) { j = B[pI(clamp(m_round(q.x), 0, 127), m_min(63, m_round(y0)))]; if (j === M.wt || isG(M, j)) { dot(q.x - 1, y0 - 1, 9, c, 0.6); dot(q.x + 1, y0 - 1, 9, c, 0.6); } } if (i >= want) { q.on = false; continue; } q.y = rR(-14, -2); q.x = rR(-36, 132); } a = 0.42 + 0.14 * q.d; for (j = 0; j < l; j++) dot(q.x - j * sl, q.y - j, q.d === 0 ? 2.35 : q.d === 1 ? 3.45 : 9, c, a); } }
var EAVE = [[92, 20, 57], [100, 19, 57], [107, 16, 58], [116, 19, 58], [121, 21, 57], [126, 21, 57]];
function L_DRIP(S, M, dt, c) { /* the crown of the gum drips */ var i, p, y, u, a = clamp(S.wet * 1.4 - 0.2, 0, 1); if (a < 0.03 || W3.strip) return; for (i = 0; i < 6; i++) { p = EAVE[i]; u = (S.dp * (0.5 + 0.1 * i) + i * 17) % (44 + i * 5); y = p[1] + u; if (y < p[2]) { dot(p[0], y, 4.1, c, 0.8 * a); dot(p[0], y - 1, 4.1, c, 0.5 * a); } } }
function L_FLAKE(S, M, dt, w3) { var i, q, n = S.sf.length, want = S.snf * n, c = CMIX(['#ffffff', '#fff0f4', '#e4ecff'], w3), z; if (W3.strip) return; for (i = 0; i < n; i++) { q = S.sf[i]; if (!q.on) { if (i < want) { q.on = true; q.y = rR(-30, -2); q.x = rR(-4, 132); } else continue; } q.y += (5.5 + 5 * q.d + 8 * S.W[10]) * dt; q.x += (m_sin(S.T * 0.8 + q.ph) * 2.4 + S.wd * 26 + 1) * dt; if (q.y > 61) { if (i >= want) { q.on = false; continue; } q.y = -2; q.x = rR(-6, 130); } z = q.d > 0.6; dot(q.x, q.y, z ? 4.1 : 2.35, c, 0.92); if (z) { dot(q.x + 1, q.y, 4.1, c, 0.92); dot(q.x, q.y + 1, 4.1, c, 0.92); dot(q.x + 1, q.y + 1, 4.1, c, 0.92); } } }
function L_HAIL(S, M, dt, w3) { var i, q, n = S.hl.length, want = S.hlf * n, c = CMIX(['#ffffff', '#fff4e8', '#e8f2ff'], w3), a; if (W3.strip) return; for (i = 0; i < n; i++) { q = S.hl[i]; if (!q.on) { if (i < want) { q.on = true; q.y = rR(-50, -4); q.x = rR(2, 126); q.v = 74.1; q.b = 0; q.vx = 1.1; q.g = rR(46, 62); } else continue; } if (q.b) q.v += 150 * dt; q.y += q.v * dt; q.x += q.vx * dt; a = q.g; if (q.v > 0 && q.y >= a) { if (q.b > 2) { q.on = false; continue; } q.b++; q.v = -rR(24, 40) / q.b; q.vx = rR(-14, 14); q.y = a; } if (q.x > 88 && !q.b && q.y > 16 && q.y < 20 && i % 3) { q.on = false; continue; } a = q.g > 58 ? 9 : 4.1; dot(q.x, q.y, a, c, 0.95); dot(q.x + 1, q.y, a, c, 0.95); dot(q.x, q.y + 1, a, c, 0.95); dot(q.x + 1, q.y + 1, a, c, 0.95); } }
var ICE = [[92, 20, 2], [100, 19, 3], [108, 15, 2], [117, 21, 3], [121, 21, 2]];
function L_ICE(S, M, w3) { var i, j, p, c = CMIX(['#f8ffff', '#ffe8dc', '#d4ecff'], w3), l; for (i = 0; i < ICE.length; i++) { p = ICE[i]; l = p[2] * S.ice; for (j = 0; j < l; j++) dot(p[0], p[1] + j, 3.95, c, 0.8); } }
var LCOL = [['#8cbc84', '#fff4e0', '#e4b088', '#6ca890'], ['#7c8c74', '#ffe0b8', '#d88c70', '#6c7c80'], ['#7ca4a4', '#dce4fc', '#a490b8', '#5c8c98']];
function L_LEAF(S, M, dt, w3) { /* gum leaves and long strips of bark ride the wind out of the crown and over the plain */ var i, q, n = S.lf.length, LC, c, x, y, wd = S.wd, d, a, s, j, l; if (W3.strip) return; LC = [0, 1, 2, 3].map(function (i) { return CMIX([LCOL[0][i], LCOL[1][i], LCOL[2][i]], w3); }); for (i = 0; i < n; i++) { q = S.lf[i]; if (!q.on) { if (i < S.lfn) { q.on = true; q.x = wd > 0.3 ? rR(-60, -4) : rR(90, 124); q.y = wd > 0.3 ? rR(16, 52) : rR(12, 18); } else continue; } a = S.W[9]; q.y += dt * ((4 + 4 * q.v) * (1 - 0.55 * wd) + 20 * a + 7 * m_sin(S.T * 1.5 * q.v + q.ph) * wd); q.x += dt * (wd * (32 + 22 * q.v + 12 * m_sin(S.gu)) + m_sin(S.T * 1.1 + q.ph) * 6 * (1 - 0.7 * a)); if (q.y > (i % 2 ? 61 : 54) || q.x > 136) { q.on = false; continue; } x = q.x; y = q.y; d = 3.1; s = m_sin(S.T * 2.6 * q.v + q.ph); if (i % 4 === 1) { l = 3; for (j = 0; j < l; j++) dot(x + j - 1, y + (j - 1) * s * 0.9, d, LC[j & 1 ? 1 : 2], 0.95); } else { c = LC[i % 4 === 0 ? 0 : 3]; dot(x, y, d, c, 0.95); dot(x + 1, y + (s > 0.3 ? 1 : 0), d, c, 0.95); } } }
/* the southern sky: the Cross and its two pointers, many faint stars, the milky way a soft torn band */
var STR = [], MWY = new Float32Array(W * 34); (function () { var i, r = rng(41); for (i = 0; i < 96; i++) STR.push([m_floor(r() * 128), m_floor(m_pow(r(), 1.15) * 33), i < 5 ? 1 : i < 30 ? 0.62 : 0.34, r() * 6]); [[66, 2], [62, 6], [70, 6], [65, 11], [53, 9], [47, 12]].forEach(function (q, i) { STR.push([q[0], q[1], 1.3, i, 1]); }); })();
function MWAY() { var x, y, d, q; for (y = 0; y < 34; y++) for (x = 0; x < W; x++) { d = (x - 74 + (y - 14) * 1.9) / 2.2; q = m_exp(-m_pow(d / 6.4, 2)); q *= 0.4 + 0.9 * vn(x / 5 + 3, y / 4); q -= 0.5 * m_exp(-m_pow((d - 1) / 1.7, 2)) * vn(x / 6 + 30, y / 5); MWY[y * W + x] = q > 0.6 ? 0.42 : q > 0.42 ? 0.28 : q > 0.24 ? 0.14 : 0; } }
function L_STAR(S, M, a, mw) { var i, q, x, y, p, o, z; if (mw > 0.03) for (y = 0; y < 33; y++) for (x = 30, p = y * ST + 30 + PO, i = y * W + 30, o = i * 3; x < 124; x++, p++, i++, o += 3) if (MWY[i] > 0 && DD[B[p]] < 0.1) blend(o, [196, 206, 255], MWY[i] * mw * (ZONE[i] ? 0.5 : 1)); for (i = 0; i < STR.length; i++) { q = STR[i]; if (DD[B[pI(q[0], q[1])]] < 0.1 && (q[4] || (m_abs(q[0] - SUN[2][0]) > 7 || m_abs(q[1] - SUN[2][1]) > 7) && (m_abs(q[0] - 66) > 6 || q[1] > 14))) { z = a * m_min(1, q[2]) * (0.86 + 0.14 * m_sin(S.T * 0.7 + q[3])); blend((q[1] * W + q[0]) * 3, i % 5 ? [240, 246, 255] : [255, 232, 206], z * (ZONE[q[1] * W + q[0]] ? 0.6 : 1)); } } }
var SKM = new Uint8Array(W * H);
function L_STORM(S, M, w3) { /* the far storm stands behind the rock */ var x, y, p, i, t; for (y = 0, i = 0; y < H; y++) for (x = 0, p = y * ST + PO; x < W; x++, p++, i++) SKM[i] = DD[B[p]] < 0.85 ? 1 : 0; t = CMIX3(w3); STORMF.draw(S.stf, fb, 128, 64, w3, [SCOL('s', S, w3), SCOL('s', S, w3), mix(SCOL('s', S, w3), SCOL('g', S, w3), 0.24)], t, SKM); }
function CMIX3(w3) { var i, o = []; for (i = 0; i < 6; i++) o.push(CMIX([TON[0][i], TON[1][i], TON[2][i]], w3)); return o; }
var TON = [['#4c5c94', '#6478b0', '#8498c8', '#acbede', '#d8e2f0', '#fffaf0'], ['#4c2460', '#803c78', '#b85878', '#e88078', '#ffb088', '#ffe0a8'], ['#1c1444', '#30245e', '#4a3a80', '#6c5aa4', '#9484c8', '#c4b8ec']];
function L_FLASH(S, M, w3) { /* the storm glows, and the edges of the rock, the gums and the mob answer */
  var x, y, o, p, d, q = S.fl, c = CMIX(['#ffffff', '#fff0dc', '#ecf0ff'], w3); for (y = 14; y < 62; y++) for (x = 1, p = y * ST + 1 + PO, o = (y * W + 1) * 3; x < 127; x++, p++, o += 3) { d = DD[B[p]]; if (d < 0.85 || d > 4.6 || ZONE[y * W + x]) continue; if (DD[B[p - ST]] < d - 0.25 || DD[B[p + (x < 64 ? 1 : -1)]] < d - 0.4) blend(o, c, q * (d > 4 ? 0.8 : 0.4)); } }
function L_BACK(S, M, w3) { /* snow lies on backs */ var i, a, x, y, q = clamp(S.W[3] * 1.3 - 0.2, 0, 1), c = CMIX(['#ffffff', '#f0e4f8', '#c8d8ff'], w3), d, z; if (q < 0.05) return; for (i = 0; i < 4; i++) { a = S.A[IDS[i]]; if (a.hp >= 0) continue; z = SPEC[a.id].z; for (x = m_ceil(a.x - 7 * z); x < a.x + 6 * z; x++) { if (x < 0 || x > 127) continue; for (y = m_max(1, m_round(a.gyv - 24 * z)); y < a.gyv - 3; y++) { d = DD[B[pI(x, y)]]; if (d >= 4.15 && d < 4.3) { if (y > a.hy + 4 || (x - a.hx) * a.D < -4) { blend((y * W + x) * 3, c, q * 0.9); blend(((y + 1) * W + x) * 3, c, q * 0.6); } break; } } } } }
function L_RIM(S, M, g, a) { /* low sun or moon draws a bright line along every back */ var i, b, x, y, x0, x1, p, d, l = S.w3[1] > S.w3[2] ? -1 : 0, y1; for (i = 0; i < 4; i++) { b = S.A[IDS[i]]; if (b.x < -20 || b.x > 148) continue; x0 = m_max(1, m_floor(b.x - 20)) | 0; x1 = m_min(126, m_floor(b.x + 20)) | 0; y1 = m_floor(b.gyv) - 1 | 0; for (y = m_max(1, y1 - 29) | 0; y < y1; y++) for (x = x0, p = y * ST + x0 + PO; x < x1; x++, p++) { d = DD[B[p]]; if (d < 4.15 || d > 4.3) continue; if (DD[B[p - ST]] < 4.1) blend((y * W + x) * 3, g, a); else if (l && DD[B[p + l]] < 4.1) blend((y * W + x) * 3, g, a * 0.7); } } }
function L_STEAM(S, M, c, a) { /* after rain warm ground breathes: torn slanting wisps rise from the foot of the rock */ var i, j, u, x, y, n; for (i = 0; i < 7; i++) { u = (S.T * 0.07 + i * 0.143) % 1; x = 30 + 72 * hsh(i * 3.7 + m_floor(S.T * 0.07 + i * 0.143)); for (j = 0; j < 9; j++) { y = 37 - u * 13 - j; n = vn(j * 0.6 + i * 9, S.T * 0.5) - 0.35; if (n > 0) { dot(x + j * 0.7 + 2 * m_sin(j * 0.5 + S.T * 0.6 + i), y, 2.05, c, a * n * 2 * m_sin(u * PI)); dot(x + j * 0.7 + 1 + 2 * m_sin(j * 0.5 + S.T * 0.6 + i), y, 2.05, c, a * n * m_sin(u * PI)); } } } }
function L_DUST(S, M, c, a) { /* dry wind lifts red dust off the plain and drags it past the foot of the rock in long torn trails */ var x, y, p, q, v, T = S.wp; for (y = 24; y < 43; y++) for (x = 0, p = y * ST + PO; x < W; x++, p++) { q = DD[B[p]]; if (q < 0.85 || q > 2.35) continue; v = vn(x * 0.055 - T * 1.15, y * 0.3 + 0.012 * x) - 0.42 - 0.03 * m_abs(y - 34) + 0.12 * m_sin(x * 0.06 - T * 0.9); if (v > 0) blend((y * W + x) * 3, c, a * m_min(1, m_ceil(v * 9) / 3)); } }
var RBC = ['#a48cf0', '#64b0f0', '#6cd0a0', '#fce470', '#ffa858', '#f8687c'];
function L_BOW(S, M, a) { /* after rain, on the side away from the sun */ var x, y, d, i, c = RBC.map(function (q) { return C(q); }); for (y = 8; y < 42; y++) for (x = 0; x < 66; x++) { d = m_sqrt((x - 12) * (x - 12) + (y - 52) * (y - 52) * 1.1) - 40; if (d < 0 || d >= 6) continue; i = m_floor(d); if (DD[B[pI(x, y)]] > 1.3) continue; blend((y * W + x) * 3, c[i], a * (ZONE[y * W + x] ? 0.34 : 0.55) * (DD[B[pI(x, y)]] > 0.8 ? 0.6 : 1)); } }
function POST(k, S, M) {
  var w3 = k.w3, dt = k.dt, g = SCOL('g', S, w3), n = SCOL('n', S, w3), sk = SCOL('s', S, w3), a, W_ = S.W, cl = W_[0], pa = W_[6], wi = W_[5], sn = W_[3], ha = W_[9], li = W_[11];
  S.w3 = w3; S.eg = clamp(cl + pa + wi + 0.75 * ha + 0.6 * sn + 0.8 * li + 0.2 * W_[7] + 0.25 * W_[1] + 0.2 * W_[4], 0, 1);
  L_GREEN(S, M, S.grn, w3); L_WAVE(S, M, mix(g, SCOL('y', S, w3), 0.3), 0.14 + 0.24 * S.wd + 0.05 * cl);
  a = w3[0] * (0.4 * cl + 0.3 * pa + 0.34 * wi + 0.24 * li + 0.14 * ha); if (a > 0.02) L_TREESH(S, M, n, a);
  a = w3[1] * (0.8 * (cl + wi) + 0.62 * pa + 0.5 * ha + 0.4 * sn + 0.62 * li + 0.24 * W_[1] + 0.22 * W_[4] + 0.14 * W_[7] + 0.12 * W_[2]); if (a > 0.02) L_LOW(S, M, g, a);
  a = w3[2] * (cl + 0.85 * pa + 0.85 * wi + 0.7 * ha + 0.6 * sn + 0.7 * li + 0.35 * W_[1] + 0.3 * W_[4] + 0.3 * W_[2] + 0.3 * W_[8] + 0.35 * W_[10]); if (a > 0.02) L_MOON(S, M, g, a);
  if (S.cov > 0.03) L_SNOW(S, M, w3); if (S.wet > 0.03) L_WET(S, M, w3, mix(sk, SCOL('w', S, w3), 0.5), g); a = S.wet * (1 - S.cov); if (a > 0.05) L_SHINE(S, M, g, a);
  a = pa * (0.26 * w3[0] + 0.24 * w3[1] + 0.3 * w3[2]); if (a > 0.02) L_SHADE(S, a);
  L_CAST(S, M, w3, n); L_TRACK(S, M, w3, dt); a = CMIX(['#ffffff', '#e4e4f4', '#d8e4fc'], w3); L_FALL(S, M, mix(a, g, 0.2), mix(SCOL('w', S, w3), a, 0.35));
  if (S.stf.on) L_STORM(S, M, w3);
  if (S.rb > 0.01) L_BOW(S, M, S.rb * w3[0]);
  if (S.fog < 0.98) L_MIRROR(S, M, w3); L_WATER(S, M, w3, g, sk); L_FLOOD(S, M, mix(a, g, 0.25));
  a = w3[2] * (cl + 0.75 * pa + 0.75 * wi + 0.3 * ha ); if (a > 0.05) L_STAR(S, M, a, w3[2] * (cl + 0.5 * wi + 0.35 * pa));
  a = (w3[1] + w3[2]) * (0.34 + 0.4 * S.eg); if (a > 0.05) L_RIM(S, M, g, a); L_BACK(S, M, w3);
  a = S.stm * (1 - S.rnf); if (a > 0.03) L_STEAM(S, M, mix(sk, '#ffffff', 0.6 * w3[0]), 0.7 * a);
  if (S.fog > 0.02) L_FOG(S, M, mix(sk, g, 0.12), S.fog); a = S.rnf * (0.75 * W_[2] + 0.6 * W_[4] + 0.55 * W_[8]); if (a > 0.02) L_FRONT(S, M, mix(SCOL('s', S, w3), n, 0.2), a);
  if (wi > 0.03) L_DUST(S, M, mix(SCOL('c', S, w3), g, 0.45), 0.62 * wi);
  if (S.ice > 0.05) L_ICE(S, M, w3); if (S.lfn > 0.1 || S.lfo) L_LEAF(S, M, dt, w3); if (S.fl > 0.03) L_FLASH(S, M, w3);
  if (S.wet > 0.05) L_DRIP(S, M, dt, mix(g, sk, 0.3)); if (S.dr_.length) L_DROPS(S, dt, g); if (S.rnf > 0.001 || S.rnn) L_RAIN(S, M, dt, mix(mix(g, sk, 0.25), '#dce6fa', 0.45 * w3[1]), w3); if (S.snf > 0.001 || S.cov > 0.01) L_FLAKE(S, M, dt, w3); L_HAIL(S, M, dt, w3);
}

world({
  id: 'kangaroovalley', noBank: true, ownWx: true, name: 'Kangaroo Valley', how: 'Kangaroos graze by a billabong that mirrors a great flat-topped red rock',
  mats: mats, pal: pal, gl: gl, sh: [0.95, 0.85, 0.7], rc: '#fffaf0',
  build: function (M) { var i, x, h; if (!ready) { TABLES(); MWAY(); KINDS(M); } BUILD(M); if (!OVT) { SH.cu = CUM.map(function (c) { return runs(c, 0, 0, [M.fc2, M.fc3, M.fc1]); }); OVT = []; for (i = 0; i < 12; i++) { h = OVE(i, 60, 0) === -14; OVT.push(h ? null : [new Float32Array(128), new Float32Array(128)]); if (!h) for (x = 0; x < 128; x++) { OVT[i][0][x] = OVE(i, x, 0); OVT[i][1][x] = OVE(i, x, 1); } } } },
  init: function (S) {
    var k = S.k0, h = k.el < -0.08 ? 2 : k.el < 0.42 ? 1 : 0, w = S.wi, i, p, r, q; S.H = S.nh = h; S.nt = 1 + E7; S.sh = w + 12 * h; p = PL[S.sh]; S.bg = 1e9; S.A = {};
    S.J = { st: 1, t: 2 + E7, u: E7, x: E7, x0: E7, x1: E7, h: -1 - E7, g: E7, n: 0, D: 1, w: E7 };
    S.fl = S.lit = E7; S.stf = STORMF.make({ id: 'kangaroovalley', x0: 0, x1: 128, y0: 0, y1: 36, top: 1, base: 23, ground: 31, free: [2, 98], light: 1, from: -1, size: 'wide', designs: 'ABCD', levels: 6 });
    IDS.forEach(function (id, i) { q = p[id]; r = q ? q[0] : i & 1 ? -30 : 160; if (r.length) r = r[0] + 0.4 * (r[1] - r[0]); var f = q ? q[2] : 1, a = S.A[id] = { id: id, x: r + E7, pl: q || (r > 64 ? OFF_R : OFF_L), md: 3, D: f, fs: f * (1 - E7), go: f, t: 1.5 + i * 0.3 + E7, ph: 0.7 + i * 1.9, hp: -1 - E7, hv: 1 + E7, hh: E7, hw: E7, x0: E7, x1: E7, nh: i, land: 0, wt: SPEC[id].wt + E7, wq: E7, hd: E7, slp: E7, bl: 0, gyv: 54 + E7, cx: E7, cy: E7, by: E7, px: undefined, py: E7, hx: E7, hy: E7, cl: E7, ct: E7, ch: E7, cf: E7, cq: -1 - E7, cw: 2 + i + E7, cx0: E7, gD: 0, dn: 0, dz: q && q[1] === 'doze' ? 1 - E7 : E7, P: new Float64Array(NP_) }; POSE(a, S); for (r = 0; r < NP_; r++) a.P[r] = TG[r]; });
    S.mb = p.m ? 4.5 + E7 : -1 - E7; S.mw = (p.m || 1) + E7; S.md = 1; S.mn = 1; S.gb = GALW[w] && h < 2 ? 2.4 + E7 : -1 - E7; S.gw = 8 + E7; S.wp = S.op = S.dp = S.gu = E7; S.rb = E7; S.rbw = E7; S.rbt = 99 + E7; S.snh = 1 + E7; S.stm = E7;
    S.flo = FLOODW[w] + E7; S.fal = FALLW[w] + E7; S.cov = COVW[w] + E7; S.wet = WETW[w] + E7; S.grn = S.gm_ = E7; S.cap = CAPW[w] + E7; S.wd = (w === 4 || w === 5 ? 1 : 0) + E7; S.lean = E7; S.fog = (w === 7 ? 1 : 0) + E7; S.ice = (w === 10 ? 1 : w === 3 ? 0.5 : 0) + E7; S.rnf = RNW[w] + E7; S.snf = (w === 3 ? 1 : w === 10 ? 0.3 : 0) + E7; S.hlf = (w === 9 ? 1 : 0) + E7; S.lfn = LEAFN[w] + E7; S.hurry = 0; S.lfo = 1; S.rnn = 1; S.eg = E7; S.w3 = [1, 0, 0];
    S.rn = []; S.sf = []; S.hl = []; S.lf = []; S.tr = []; S.dr_ = [];
    for (i = 0; i < 124; i++) S.rn.push({ x: rR(-20, 140), y: rR(-6, 46), on: i < 124 * S.rnf, d: i % 3, s: rR(0.85, 1.15) }); for (i = 0; i < 64; i++) S.sf.push({ x: rR(-6, 134), y: rR(-4, 62), on: i < 64 * S.snf, d: rU(), ph: rR(0, 6) }); for (i = 0; i < 36; i++) S.hl.push({ x: rR(4, 122), y: rR(-60, 20), v: 70.1, vx: 1.1, b: 0, on: w === 9, g: 55.1 }); for (i = 0; i < 34; i++) S.lf.push({ x: rR(0, 128), y: rR(8, 50), ph: rR(0, 6), on: i < S.lfn, v: rR(0.7, 1.3) });
  },
  dyn: function (k, S, M, c) { DYN(k, S, M, c.st.wk.el); },
  post: function (k, S, M) { POST(k, S, M); },
  ev: [{ id: 'shootingstar', mean: 500, dur: 3.5, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var a = env(e.p, 0.2, 0.6), i; for (i = 0; i < 11; i++) pd(92 - e.p * 26 + i, 5 + e.p * 9 - i * 0.4, 0.25, '#ffffff', a * (1 - i / 11)); } }]
});
function HOUR(S, el, dt) { var h = el < -0.08 ? 2 : el < 0.42 ? 1 : 0; if (h !== S.nh) { S.nh = h; S.nt = 0; } S.nt += dt; if (S.nt > 0.8) S.H = h; }
function DYN(k, S, M, el) {
  if (!RMAT) { RMAT = {}; IDS.forEach(function (id) { RMAT[id] = MD_(id, M); }); } S.MP = { b: M.fm }; S.GP = { g: M.Gg, p: M.Gp, w: M.Gw };
  var dt = k.dt, T = S.T, w3 = k.w3, i, a, q, wx = S.wi, x, y, e, W_ = S.W; HOUR(S, el, dt); S.sh = wx + 12 * S.H; q = CAPW[wx]; S.cap += (q - S.cap) * (1 - m_exp(-dt * (q > S.cap ? 0.18 : 0.24))); q = clamp(S.cap * 1.06 - 0.05, 0, 1); e = 0.05 + 0.37 * w3[0]; k.sa = q <= 0 ? 0.001 : e + (0.69 - e) * q;
  S.hurry = wx === 8 || wx === 9 || wx === 4 ? 1 : 0;
  e = 1 - m_exp(-dt * 0.2); S.flo += (FLOODW[wx] - S.flo) * e; S.fal += (FALLW[wx] - S.fal) * (1 - m_exp(-dt * (FALLW[wx] > S.fal ? 0.2 : 0.06))); S.cov += (COVW[wx] - S.cov) * (1 - m_exp(-dt * (COVW[wx] > S.cov ? 0.17 : 0.26))); S.wet += (WETW[wx] - S.wet) * (1 - m_exp(-dt * (WETW[wx] > S.wet ? 0.2 : 0.07))); S.fog = W_[7]; S.ice += ((wx === 10 ? 1 : wx === 3 ? 0.5 : 0) - S.ice) * e; S.wd = W_[5] + W_[4];
  q = W_[2] + W_[8] + W_[4] + 0.6 * W_[9]; /* the palettes of rain are green already: what stays afterwards is remembered here */ S.gm_ = m_max(S.gm_ - dt * 0.011, q * m_min(1, S.wet * 1.2)); S.grn = m_max(0, S.gm_ - q) * (1 - S.cov);
  S.stm = ap(S.stm, S.wet > 0.25 && RNW[wx] < 0.1 && S.H < 2 && (wx === 0 || wx === 6 || wx === 1) ? 1 : 0, dt * 0.1);
  q = RNW[wx]; S.rnf = ap(S.rnf, q, dt * (q > S.rnf ? 0.09 : 0.16)); q = wx === 3 ? 1 : wx === 10 ? 0.3 : 0; S.snf = ap(S.snf, q, dt * 0.11); S.hlf = ap(S.hlf, wx === 9 ? 1 : 0, dt * 0.13); S.lfn = ap(S.lfn, LEAFN[wx], dt * 2.6);
  S.gu += dt * (0.7 + 0.5 * S.wd); S.wp += dt * (1 + S.wd + 0.7 * S.flo + 0.5 * W_[2]); S.op += dt * (1 + 2 * S.wd); S.dp += dt * (30 + 24 * (W_[8] + W_[4])); q = 0.5 + 0.5 * m_sin(S.gu) + 0.3 * m_sin(S.gu * 1.7 + 1); S.lean = 0.35 * m_sin(T * 0.5) * (1 - S.wd) + S.wd * (1.6 + 4.4 * q);
  /* rainbow: only after rain, by day; it stands opposite the sun, so the sun is out of the picture meanwhile */
  if (WETW[wx] > 0.3) { S.rbw = m_min(20, S.rbw + dt); S.rbt = 0; } else { if ((wx === 0 || wx === 6) && S.rbw > 5) S.rbt += dt; else S.rbt = 99 + E7; if (S.rbt > 85) S.rbw = 0; } q = S.rbw > 5 && S.rbt > 2 && S.rbt < 75 && (wx === 0 || wx === 6) && S.H === 0 ? 1 : 0; S.rb = ap(S.rb, q, dt * (q ? 0.16 : 0.1)); S.snh = ap(S.snh, S.H === 0 && S.rbw > 5 && S.rbt < 82 ? 0 : 1, dt * 0.14);
  STORMF.step(S.stf, W_[11], T); S.fl = S.stf.on ? m_min(1, S.stf.flash) : 0; S.lit = W_[11]; q = m_sin(T * 0.37) * m_sin(T * 0.23 + 1); S.fl = m_max(S.fl, W_[4] * 0.5 * smooth01(q, 0.72, 0.95));
  for (i = 0; i < 4; i++) { a = S.A[IDS[i]]; CRAWL(a, dt); STEP_(a, S, k); a.dz = ap(a.dz, a.md === 3 && a.pl[1] === 'doze' ? 1 : 0, dt * 1.6); }
  /* sky */
  e = smooth01(W_[0] + W_[5] + W_[6], 0.04, 0.5) * smooth01(S.snh, 0, 1); q = w3[0]; if (q > 0.05 && e > 0.05) ze(SUN[1][0] + (SUN[0][0] - SUN[1][0]) * q, SUN[1][1] + (SUN[0][1] - SUN[1][1]) * q + 14 * w3[2], 10.5 * e * q, 9.5 * e * q, M.sk1);
  e = smooth01(W_[0] + W_[5] + W_[6] + w3[1] * W_[9], 0.04, 0.5) * smooth01(S.snh, 0, 1); x = SUN[1][0] + (SUN[0][0] - SUN[1][0]) * q; y = SUN[1][1] + (SUN[0][1] - SUN[1][1]) * q + 14 * w3[2]; if (w3[2] < 0.98 && e > 0.05) ze(x, y, (4.8 + 2 * w3[1]) * e, (4.8 + 2 * w3[1]) * e, M.sun);
  if (w3[2] > 0.02 && e > 0.05) { q = 1 - w3[2]; ze(SUN[2][0] + 26 * q, SUN[2][1] + 30 * q, 4.4 * e, 4.4 * e, M.sun); }
  q = W_[6]; if (q > 0.01) { slide(SH.cu[0], (T * 1.5 + 72) % 178 - 44, 2 - (1 - q) * 26); slide(SH.cu[1], (T * 1.1 + 134) % 170 - 26, 15 - (1 - q) * 40); }
  q = W_[5]; if (q > 0.01) { slide(SH.cu[2], (T * 5 + 78) % 186 - 54, 4 - (1 - q) * 26); slide(SH.cu[3], (T * 4 + 20) % 170 - 34, 12 - (1 - q) * 44); }
  OVERC(S, M); FLOW(S, M); FARMOB(S, k, M); GALAHS(S, k, M);
  lay(SH.tr, S.lean * 0.6); lay(SH.lf, S.lean + 0.4 * m_sin(T * 0.9) * S.wd);
  for (i = 0; i < 4; i++) { a = S.A[IDS[i]]; if (a.x > -24 && a.x < 150) ROO(a, S, M); if (i === 1) JOEYRUN(S, k, M); }
  TUSS(S, M);
}
function FLOW(S, M) { var y, a, b, p, i, q, w = M.wt, f = S.flo, lo = m_max(0, -f); if (f < 0) f = 0; for (y = WY0; y < WY1; y++) { a = WA[0][y] + (WA[1][y] - WA[0][y]) * f; b = WB[0][y] + (WB[1][y] - WB[0][y]) * f; if (lo > 0.02 && b - a > 1) { /* in dry heat the water draws back and leaves a pale shore */ p = y * ST + PO; for (i = m_max(0, m_round(a)); i < m_min(W, m_round(b)); i++) if (DD[B[p + i]] < 2.31) B[p + i] = M.gl; q = lo * (y > 45 ? 9 + 4 * (y - 45) : y < 39 ? 5 : 5 + 1.4 * m_sin(y * 1.7)); a += q; b -= q * 0.8; } WL[y] = a; WR[y] = b; if (b - a < 0.6) continue; a = m_round(a); b = m_round(b); if (a < 0) a = 0; if (b > W) b = W; p = y * ST + PO; for (a += p, b += p; a < b; a++) if (DD[B[a]] < 2.31) B[a] = w; } }
