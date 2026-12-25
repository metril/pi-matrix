/* Campfire Ridge, nobody about: a camp that is simply waiting. Fixed place: a bend of ridge with a big fire in a ring of stones, an iron crane with a kettle, a stump with a mug, a wood pile, an open bell tent (bedroll, lamp) and tall pines;
   behind it four sheets of cut-paper mountains with real shadows between them, a waterfall, a lake, a hut and a little train that crosses the far shore into its tunnel.
   The fire tells the weather: it stands, leans, streams, hisses down to coals. A log slumps every 17 s and the sparks climb past the peaks. A fox comes to the edge of the light on two nights. */
var E7 = 1e-7, FX = 57, FY = 56, TX = -5;
/* s sky, g light, b far paper, m middle, k near, q ground, a/r left and right faces of the high peaks, c clouds, o overcast */
var SC = {
  clear: [{ s: '#a4d8fa', g: '#ffffff', b: '#b4d4f4', m: '#6c9cd4', k: '#34589c', q: '#8cd0a4', a: '#e0eefc', r: '#98bcec' }, { s: '#4c98a8', g: '#ffdc88', b: '#7a6ca4', m: '#4c4c84', k: '#1c1c48', q: '#5c5088', a: '#ff9470', r: '#7468a8' }, { s: '#1c3a8c', g: '#7cacf4', b: '#2c4c9c', m: '#20387c', k: '#0c1438', q: '#2c4688', a: '#34549c', r: '#84a4e8' }],
  partly: [{ s: '#7cc4f4', g: '#fffbe0', b: '#a0c8e8', m: '#5c9cc4', k: '#2c6088', q: '#a4d884', a: '#dcecf8', r: '#90b8e0', c1: '#ffffff', c2: '#c8dcf0' }, { s: '#8c98cc', g: '#fff0a0', b: '#9080b0', m: '#645c94', k: '#24204c', q: '#70649c', a: '#ffc070', r: '#8478b0', c1: '#7874ac', c2: '#ffd080' }, { s: '#24548c', g: '#a0d4f4', b: '#345c94', m: '#264874', k: '#0a1834', q: '#345888', a: '#34609c', r: '#8cb4e0', c1: '#40689c', c2: '#b8d8f4' }],
  windy: [{ s: '#80dce0', g: '#fffce0', b: '#9cd4dc', m: '#58a8c0', k: '#2c6c8c', q: '#b8dc84', a: '#ecf8f4', r: '#90c8d8', c1: '#ffffff', c2: '#c4ecec' }, { s: '#e06848', g: '#ffd070', b: '#b05468', m: '#7c3c64', k: '#2c1438', q: '#7c4068', a: '#ff9c58', r: '#983f64', c1: '#8c3458', c2: '#ffc068' }, { s: '#10606c', g: '#78d0c8', b: '#207080', m: '#185464', k: '#061c28', q: '#286878', a: '#24747c', r: '#70bcc0', c1: '#308088', c2: '#a8e4dc' }],
  cloudy: [{ s: '#e8eef4', g: '#ffffff', b: '#b0bcd0', m: '#8090b0', k: '#4c5c88', q: '#9cb8a8', a: '#ccd4e2', r: '#a4b0cc', o1: '#b8c2d2', o2: '#a8b4c8', of: '#e0e6f0' }, { s: '#f8d8a4', g: '#fff4c8', b: '#8c90a8', m: '#606888', k: '#20243c', q: '#686c8c', a: '#f0b494', r: '#7c7ca4', o1: '#646c94', o2: '#545c84', of: '#d8a4a4' }, { s: '#80689c', g: '#d8a8c8', b: '#5c5084', m: '#443c68', k: '#161228', q: '#504878', a: '#5c5088', r: '#7464a0', o1: '#40385c', o2: '#342e50', of: '#8470a0' }],
  fog: [{ s: '#eef0f2', g: '#ffffff', b: '#d4dce6', m: '#a8b8cc', k: '#64789c', q: '#a8c4b8', a: '#e4e8ee', r: '#ccd6e2' }, { s: '#f0b8a4', g: '#ffe8c0', b: '#dca4a8', m: '#ac8098', k: '#4c3c60', q: '#a08098', a: '#f8c8ac', r: '#d09ca8' }, { s: '#5c6488', g: '#e0b088', b: '#68708f', m: '#50587c', k: '#1c2038', q: '#5a6080', a: '#68708f', r: '#787e9c' }],
  rain: [{ s: '#c4dce4', g: '#ecfafa', b: '#94b0c0', m: '#6c8cac', k: '#3c5880', q: '#6ca098', a: '#acc4d0', r: '#90aabe', o1: '#8ca4b8', o2: '#7c94ac', of: '#b4c8d4' }, { s: '#78b4bc', g: '#c4ecdc', b: '#3c6c88', m: '#2c5070', k: '#0e1c34', q: '#34587c', a: '#4c8098', r: '#3a6884', o1: '#2c4c64', o2: '#243f58', of: '#5c8898' }, { s: '#4474b8', g: '#98c0f0', b: '#304c88', m: '#243c6c', k: '#0a1228', q: '#2c4878', a: '#30508c', r: '#44689c', o1: '#1e3058', o2: '#18284c', of: '#4c6ca8' }],
  downpour: [{ s: '#acd0c4', g: '#dcf4e4', b: '#7ca49c', m: '#588884', k: '#305c64', q: '#5c9488', a: '#8cb4a8', r: '#74a098', o1: '#6c9490', o2: '#5c8484', of: '#90b8ac' }, { s: '#74b08c', g: '#c8e8a0', b: '#3c7464', m: '#2c5850', k: '#0a1c20', q: '#34645c', a: '#4c8870', r: '#386c60', o1: '#204840', o2: '#1a3c38', of: '#548c70' }, { s: '#389084', g: '#90dcc0', b: '#28605c', m: '#1c4a4a', k: '#061618', q: '#285c5c', a: '#286460', r: '#3c7c74', o1: '#163838', o2: '#102e30', of: '#3c7c74' }],
  hail: [{ s: '#e4f0ff', g: '#ffffff', b: '#98acdc', m: '#7488c4', k: '#3c4c90', q: '#90b0c0', a: '#d4e0fc', r: '#98a8dc', o1: '#8090bc', o2: '#7080b0', of: '#dce8ff' }, { s: '#fc9c50', g: '#ffe498', b: '#74608c', m: '#4c4874', k: '#18183c', q: '#545080', a: '#ff9c60', r: '#645888', o1: '#3c4878', o2: '#303c6c', of: '#e88c88' }, { s: '#6c80bc', g: '#c4d4ff', b: '#4c5894', m: '#343e70', k: '#0e1230', q: '#40507c', a: '#505c98', r: '#8c9cd8', o1: '#283054', o2: '#202848', of: '#8498d0' }],
  sleet: [{ s: '#ccc8cc', g: '#f0ece8', b: '#a4a4b0', m: '#84869c', k: '#50546c', q: '#8c9498', a: '#b8b4bc', r: '#9c9cac', o1: '#9898a4', o2: '#888a98', of: '#c4c0c4' }, { s: '#b8a0ac', g: '#f4d8c0', b: '#7c7480', m: '#585668', k: '#201e30', q: '#646274', a: '#a08c9c', r: '#706a84', o1: '#5c586c', o2: '#4e4a60', of: '#a08c9c' }, { s: '#746c80', g: '#c8b8b0', b: '#545064', m: '#403e52', k: '#14121e', q: '#4c4a60', a: '#565266', r: '#6c6678', o1: '#363242', o2: '#2c2a38', of: '#78707c' }],
  snow: [{ s: '#c4d8fc', g: '#ffffff', b: '#c0d2f4', m: '#8caade', k: '#4c68a8', q: '#ffffff', a: '#f8fcff', r: '#a8c4f0' }, { s: '#a888c8', g: '#ffd0b4', b: '#9c88cc', m: '#6c64a8', k: '#242450', q: '#b8b4ec', a: '#ffb8a8', r: '#9084c8' }, { s: '#3454a8', g: '#a8c4fc', b: '#4c68bc', m: '#344c94', k: '#0e1840', q: '#8ca4e4', a: '#5470c0', r: '#a4bcf4' }],
  lightning: [{ s: '#c8a8f0', g: '#fff4ff', b: '#9078c8', m: '#6c58a8', k: '#382c68', q: '#7464ac', a: '#a890d8', r: '#8c74c4', o1: '#7460ac', o2: '#64509c', of: '#d4b8f4' }, { s: '#f0846c', g: '#ffd8a0', b: '#8c4868', m: '#5c3050', k: '#180a24', q: '#5c3458', a: '#b45c64', r: '#7c4060', o1: '#542c4c', o2: '#442442', of: '#d07868' }, { s: '#8c5cc8', g: '#f0c8ff', b: '#54388c', m: '#3c286c', k: '#100824', q: '#48307c', a: '#5c4094', r: '#6c4ca8', o1: '#34205c', o2: '#2a1a4c', of: '#8c60c0' }],
  storm: [{ s: '#fce8a0', g: '#fffcd8', b: '#8c98ac', m: '#647494', k: '#3c4870', q: '#647c90', a: '#c8bc98', r: '#8490a8', o1: '#707c98', o2: '#606c8c', of: '#d0ccb8' }, { s: '#f8c058', g: '#fff0a0', b: '#706888', m: '#4a4a70', k: '#121428', q: '#505478', a: '#d09468', r: '#645c84', o1: '#40466c', o2: '#32385c', of: '#9c7c8c' }, { s: '#68b8b4', g: '#bcf0dc', b: '#2c5c68', m: '#204850', k: '#061218', q: '#28545c', a: '#3c7c80', r: '#2c5c68', o1: '#183840', o2: '#102c34', of: '#50908c' }] };
/* tables run clear, cloudy, rain, snow, storm, windy, partly, fog, downpour, hail, sleet, lightning: day, dusk, night */
var GS = [[0.6, 0.95, 0.6], [0.35, 0.95, 0.7], [0.5, 0.85, 0.8], [0.5, 0.9, 0.6], [0.9, 0.95, 0.85], [0.5, 0.95, 0.65], [0.45, 0.95, 0.65], [0.5, 0.85, 0.35], [0.45, 0.85, 0.8], [0.8, 0.95, 0.7], [0.45, 0.8, 0.7], [0.95, 0.95, 0.9]],
  FIRE = [[0.5, 1.05, 1.15], [0.66, 0.85, 1.1], [0.34, 0.42, 0.42], [0.72, 0.95, 1.05], [0.5, 0.56, 0.6], [0.66, 0.85, 0.9], [0.56, 0.9, 1], [0.72, 0.9, 1.15], [0.08, 0.09, 0.1], [0.5, 0.62, 0.7], [0.32, 0.42, 0.42], [0.56, 0.72, 0.62]],
  LAMP = [[0, 0.3, 0.55], [0, 0.6, 0.3], [0.5, 0.8, 0.9], [0.2, 0.7, 0.75], [0.95, 1, 1], [0, 0.6, 0.85], [0, 0.5, 0.75], [0.6, 0.8, 0.8], [0.8, 0.95, 1], [0.1, 0.7, 0.9], [0.6, 0.85, 0.95], [0.1, 0.4, 0.4]],
  SMO = [[1, 0.6, 0.5], [1, 0.5, 0.5], [0.8, 0.7, 0.7], [0.6, 0.35, 0.4], [0.5, 0.4, 0.4], [0.8, 0.5, 0.4], [0.8, 0.5, 0.5], [0.3, 0.3, 0.3], [1, 0.9, 0.9], [0.7, 0.5, 0.5], [1, 0.9, 0.9], [0.4, 0.25, 0.2]],
  WET = { rain: 1, downpour: 1, hail: 1, sleet: 1 },
  LGE = [[0.7, 0.45], [0.5, 0.3], [0.3, 0.3], [0.6, 0.5], [0.45, 0.4], [0.65, 0.45], [0.6, 0.45], [0.35, 0.2], [0.3, 0.3], [0.8, 0.5], [0.3, 0.25], [0.8, 0.6]], RB = ['#a48cf0', '#64b0f0', '#6cd0a0', '#fce470', '#ffa858', '#f8687c'];
var AN = {
  fox0: ['............a..a.', '............aaaa.', 'ww..........aaea.', 'wwaa..aaaaaaaaaan', '.aaaaaaaaaaaaww..', '..aaaaaaaaaaaw...', '.....aaaaaaaa....', '.....h.h..h.h....', '.....h.h..h.h....'],
  fox1: ['............a..a.', '............aaaa.', 'ww..........aaea.', 'wwaa..aaaaaaaaaan', '.aaaaaaaaaaaaww..', '..aaaaaaaaaaaw...', '.....aaaaaaaa....', '......hh...hh....', '.....h..h.h..h...'],
  foxf: ['.a...a.', '.aa.aa.', '.aaaaa.', '.eawae.', '..wnw..', '..aaa..', '..awa..', '..a.a..', '..h.h..'],
  foxsit: ['.....a..a.', '.....aaaa.', '.....aaea.', '.....aaaan', '....aaaww.', '...aaaww..', '..aaaaww..', '..aaaaaa..', 'waaaaaah..', 'wwaaaahh..'] };
/* ---- papers ---- */
var MATS = { sky: 0, mo2: 0.2, moon: 0.4, cl3: 0.5, cl1: 0.52, cl2: 0.53, th5: 0.58, th4: 0.58, th3: 0.58, th2: 0.58, th1: 0.58, ov3: 0.66, of: 0.665, ov: 0.72, of2: 0.725, ov2: 0.8, of3: 0.805, p1: 1, p1s: 1, p1c: 1.01, p1d: 1.01, mi1: 1.5, p2: 2, p2s: 2, fal: 2.05, fah: 2.06, mi2: 2.5, m3: 3, tun: 3.02, trn: 3.03, trw: 3.04, cab: 3.05, cbr: 3.06, cbw: 3.07, lk: 3.1, mi3: 3.5, m4: 4, fall: 4.65, pine: 4.4, trk: 4.42, trl: 4.43, gr: 4.6, ge: 4.61, gp: 4.605, fr: 4.62, pud: 4.63, flo: 4.64, fls: 4.65, slu: 4.66, mel: 4.625, inn: 4.7, in2: 4.71, bdr: 4.74, bds: 4.75, pil: 4.75, tL: 4.8, tR: 4.8, tF: 4.81, tS: 4.805, tp: 4.82, lgs: 4.9, lge: 4.91, lgt: 4.905, mg: 5.3, mgl: 5.31, iro: 5.5, lgb: 5.55, lbe: 5.56, co: 5.59, f1: 5.6, f2: 5.61, f3: 5.62, lgf: 5.63, st: 5.65, sts: 5.66, kt: 5.7, kth: 5.71, ktd: 5.71, wd: 5.3, lpf: 4.78, lw: 4.78, lwl: 4.79, fo: 5.75, fw: 5.75, fk: 5.76 };
var DEEP = { p2: 0.3, p2s: 0.42, m3: 0.52, m4: 0.7, pine: 0.84, trk: 0.8, trl: 0.6, tun: 0.95 };
var OWN = { tp: '#7c5490', iro: '#5c5080', lgs: '#a87090', lge: '#f8c890', lgt: '#c88c98', lpf: '#4c4474', st: '#8c94b8', sts: '#6c749c', wd: '#b47878', lw: '#4c4474', bdr: '#e85c70', bds: '#ffb48c', pil: '#f4ecff', mg: '#e84454', mgl: '#ff8c84', lgb: '#7c4c70', lbe: '#d08878', lgf: '#6c3c60', kt: '#2ca0b4', kth: '#94e4e4', ktd: '#2c5484', co: '#a83c40', fo: '#f07c34', fw: '#fff4e4', fk: '#503048', trn: '#dc4858', trw: '#ffe8b0', cab: '#c07c80', cbr: '#8c4468', cbw: '#ffd880' };
var LIT = { f1: ['#ff7a28', '#ff7424', '#ff6c20'], f2: ['#ffb636', '#ffb636', '#ffae30'], f3: ['#fff0b0', '#fff2b8', '#fff0b0'], lwl: ['#ffe490', '#fff0a8', '#ffe898'] };
var THC = [['#f8f0ff', '#d4c4f4', '#b09ce0', '#8c78c4', '#6c58a8'], ['#ffc8a0', '#f49890', '#c86c84', '#94487c', '#683068'], ['#c8acf0', '#9c7cd4', '#7454b0', '#50388c', '#341f64']];
var mats = {}, pal = {}, gl = {};
(function () {
  var nm, i, h;
  for (nm in MATS) mats[nm] = [MATS[nm], '#ffffff', '#ffffff', '#ffffff', { g: MATS[nm] < 0.5 ? (nm === 'sky' ? 1 : 0.15) : undefined }];
  for (nm in OWN) mats[nm][4] = { g: 0, nc: !/^(lgs|lgt|st|iro|kt)$/.test(nm) ? 1 : 0, nr: /^(fk|fw|trn|trw|cab|cbr|cbw|co|lgb|lbe|lgf|kth|ktd|mgl|bds)$/.test(nm) ? 1 : 0 };
  ['wd', 'mg', 'mgl', 'co', 'lbe', 'trn', 'trw', 'cbw', 'kth'].forEach(function (n) { mats[n][4].e = 1; });
  for (nm in LIT) mats[nm][4] = { g: 0, nc: 1, ns: 1, nr: 1, e: nm.charAt(0) === 'f' ? 1 : 0 };
  ['mo2', 'moon', 'cl1', 'cl2', 'cl3', 'th1', 'th2', 'th3', 'th4', 'th5', 'ov', 'ov2', 'ov3', 'of2', 'of3', 'of', 'mi1', 'mi2', 'mi3', 'inn', 'in2', 'fall', 'fal', 'fah', 'lk', 'pud', 'flo', 'fls', 'slu', 'mel', 'ge', 'gp', 'gr', 'p1c', 'p1d', 'tF', 'fr', 'trk', 'trl', 'tun'].forEach(function (n) { mats[n][4].nc = 1; });
  ['cl1', 'cl2', 'cl3', 'th1', 'th2', 'th3', 'th4', 'th5', 'ov', 'ov2', 'ov3', 'of2', 'of3', 'of', 'inn', 'in2', 'mo2', 'fall', 'fal', 'fah', 'lk', 'fls', 'flo', 'pud', 'slu', 'mel', 'gp', 'p1c', 'p1d', 'p1s', 'p2s', 'mi1', 'mi2', 'mi3', 'tS', 'ge', 'fr', 'trl', 'tun'].forEach(function (n) { mats[n][4].nr = 1; });
  ['cl1', 'cl2', 'cl3', 'th1', 'th2', 'th3', 'th4', 'th5', 'of', 'of2', 'of3', 'inn', 'in2', 'fall', 'fal', 'fah', 'flo', 'fls', 'pud', 'mel', 'mo2', 'gp', 'p1c', 'p1d', 'fr', 'ge', 'trl', 'tun'].forEach(function (n) { mats[n][4].ns = 1; });
  ['ov', 'ov2', 'ov3'].forEach(function (n) { mats[n][4].g = 0.16; }); ['cl1', 'cl2', 'cl3', 'th1', 'th2', 'th3', 'th4', 'th5', 'of', 'of2', 'of3', 'moon', 'inn', 'in2', 'gr', 'ge', 'gp', 'fr', 'pud', 'flo', 'fls', 'slu', 'mel', 'fall', 'fal', 'fah', 'lk', 'tun', 'trk', 'trl', 'tL', 'tR', 'tF', 'tS'].forEach(function (n) { mats[n][4].g = 0; }); ['p1', 'p1s', 'p1c', 'p1d'].forEach(function (n) { mats[n][4].g = 0.22; });
  mats.inn[4].lm = ['#ffd890', '#ffd07c', '#ffc468']; mats.in2[4].lm = ['#f8b464', '#f0a050', '#e48c40']; mats.tL[4].lm = ['#ffc070', '#ffb45c', '#ffa448']; mats.tR[4].lm = ['#f49454', '#ee8a48', '#e47c3c']; mats.tF[4].lm = ['#ffdc9c', '#ffcc80', '#ffbc68']; mats.tS[4].lm = ['#dc7444', '#cc6440', '#c05838']; mats.bdr[4].lm = ['#f06470', '#ec5c68', '#e45460']; mats.bds[4].lm = ['#ffc898', '#ffbc88', '#ffb47c']; mats.pil[4].lm = ['#fff4e4', '#fff0dc', '#ffe8cc'];
  WXN.forEach(function (wx, n) {
    var P = pal[wx] = {};
    function put(nm, h, c) { (P[nm] || (P[nm] = ['#ffffff', '#ffffff', '#ffffff']))[h] = hx(c); }
    for (h = 0; h < 3; h++) {
      var e = SC[wx][h], cut = function (t) { return t < 0.5 ? mix(e.b, e.m, t * 2) : mix(e.m, e.k, t * 2 - 1); }, w = SC.partly[h];
      put('sky', h, e.s); put('mo2', h, mix(e.s, e.g, 0.4)); put('moon', h, h === 1 ? mix(e.g, '#fff8d0', 0.5) : h === 2 ? mix(e.g, '#fff6e0', n === 7 ? 0.25 : 0.8) : '#fffdf0');
      put('cl1', h, h === 1 ? mix(e.g, '#ffa898', 0.35) : mix(e.s, h ? e.g : '#ffffff', [0.92, 0.72, 0.62][h])); put('cl2', h, h === 1 ? mix(e.s, e.b, 0.75) : mix(e.s, h ? e.g : e.b, h ? 0.3 : 0.45)); put('cl3', h, h === 1 ? mix(e.s, e.g, 0.3) : mix(e.s, '#ffffff', [0.5, 0, 0.17][h]));
      for (i = 0; i < 5; i++) put('th' + (5 - i), h, THC[h][i]);
      var o1 = e.o1 || mix(e.s, e.b, 0.6), o2_ = e.o2 || mix(e.s, e.b, 0.8), of = e.of || mix(e.s, e.g, 0.5), o3 = mix(o1, of, 0.5); o2_ = mix(o2_, e.k, 0.1); put('ov', h, o1); put('ov3', h, o3); put('ov2', h, o2_); put('of', h, mix(o3, of, h ? 0.3 : 0.6)); put('of2', h, mix(o1, of, h ? 0.14 : 0.3)); put('of3', h, mix(o2_, of, h ? 0.08 : 0.2));
      for (nm in DEEP) put(nm, h, cut(DEEP[nm])); if (h === 1) put('p2', h, mix(cut(0.3), e.a, 0.34)); if (h === 2) put('p2s', h, mix(cut(0.4), e.r, 0.3));
      put('p1', h, e.a); put('p1s', h, e.r); put('p1c', h, mix(e.a, h === 1 ? e.g : '#ffffff', [0.75, 0.6, 0.35][h])); put('p1d', h, mix(e.r, h === 2 ? '#ffffff' : e.g, [0.5, 0.25, 0.5][h]));
      ['mi1', 'mi2', 'mi3'].forEach(function (q, i) { put(q, h, n === 7 ? mix(['#fbfcfc', '#ffe0ac', '#a8a8bc'][h], cut(0.3), i * 0.12) : mix(mix(e.s, e.g, 0.5), e.b, 0.2 + i * 0.15)); });
      put('fal', h, mix(cut(0.2), h === 1 ? e.g : '#ffffff', [0.7, 0.5, 0.45][h])); put('fah', h, mix(cut(0.2), h === 1 ? e.g : '#ffffff', [1, 0.85, 0.75][h]));
      put('lk', h, n === 3 ? mix(e.s, '#ffffff', [0.55, 0.3, 0.25][h]) : mix(e.s, h ? e.g : e.m, [0.22, 0.18, 0.12][h]));
      put('gr', h, e.q); put('ge', h, mix(e.q, e.g, h ? 0.3 : 0.42)); put('gp', h, mix(e.q, e.k, n === 3 ? 0.1 : [0.12, 0.16, 0.16][h])); put('fr', h, mix(e.q, e.k, n === 3 ? (h ? 0.18 : 0.1) : [0.24, 0.32, 0.3][h])); put('mel', h, mix(mix('#7c9c94', e.q, 0.2), e.k, [0.1, 0.42, 0.5][h]));
      put('pud', h, mix(e.q, mix(e.s, e.g, 0.4), [0.65, 0.5, 0.5][h])); put('flo', h, mix(e.q, mix(e.s, '#ffffff', 0.2), [0.5, 0.45, 0.45][h])); put('fls', h, mix(e.q, '#ffffff', [0.75, 0.6, 0.5][h])); put('fall', h, mix(e.s, '#ffffff', [0.6, 0.4, 0.35][h])); put('slu', h, mix(e.q, '#f4f4fc', [0.7, 0.5, 0.45][h]));
      put('inn', h, mix(cut(0.75), '#a04868', 0.35)); put('in2', h, mix(cut(0.85), '#904060', 0.35));
      put('tL', h, mix('#ffac58', e.k, [0, 0.12, 0.42][h])); put('tR', h, mix('#e87848', e.k, [0, 0.32, 0.34][h])); put('tF', h, mix('#ffdca4', e.k, [0, 0.18, 0.4][h])); put('tS', h, mix('#d0603c', e.k, [0, 0.3, 0.45][h]));
      for (nm in OWN) put(nm, h, n === 7 ? mix(mix(OWN[nm], e.k, [0, 0.3, 0.3][h]), e.s, [0.2, 0.14, 0.12][h]) : mix(OWN[nm], e.k, [n === 2 || n === 4 || n === 8 || n === 10 ? 0.08 : 0, 0.3, /^(fo|fw)$/.test(nm) ? 0.14 : 0.36][h]));
      ['trn', 'cab', 'cbr'].forEach(function (q) { put(q, h, mix(OWN[q], cut(0.45), [0.2, 0.5, 0.6][h])); }); put('trw', h, h ? '#ffe090' : mix(OWN.trw, e.m, 0.1)); put('cbw', h, h ? '#ffd880' : n === 2 || n === 4 || n === 7 || n === 8 || n === 10 ? '#ffe08c' : mix('#5c6490', e.m, 0.3));
      for (nm in LIT) put(nm, h, LIT[nm][h]);
    }
    var ov = n === 0 || n === 3 || n === 5 || n === 6; gl[wx] = { x: [n === 4 ? 36.01 : 78.01, n === 4 ? 30.01 : 13.01, ov ? 73.01 : n === 4 ? 40.01 : 66.01], y: [ov ? 12.01 : 36.01, 36.01, ov ? 13.01 : 38.01], r: ov ? 78.01 : 66.01, c: [SC[wx][0].g, SC[wx][1].g, SC[wx][2].g], s: GS[n] };
  });
  for (nm in mats) for (h = 0; h < 3; h++) { if (!pal.clear[nm]) throw new Error('no colour ' + nm); mats[nm][h + 1] = pal.clear[nm][h]; }
})();

/* ---- helpers ---- */
function ap(v, t, d) { return v < t ? m_min(t, v + d) : m_max(t, v - d); }
function gy(x) { return x < 26 ? 56 + m_pow((26 - x) / 5, 2) * 0.9 : 56 - 1.3 * m_sin((x - 32) * 0.033) + 0.3 * m_sin(x * 0.4); }
function force(p, m) { /* polygon that covers whatever stands inside the tent */
  var lo = 99, hi = -99, i, n = p.length, y, xs, a, b, x, i2; for (i = 0; i < n; i++) { lo = m_min(lo, p[i][1]); hi = m_max(hi, p[i][1]); }
  for (y = m_max(0, m_floor(lo)); y <= m_min(63, m_ceil(hi)); y++) { xs = []; for (i = 0; i < n; i++) { a = p[i]; b = p[(i + 1) % n]; if ((a[1] <= y + 0.5) !== (b[1] <= y + 0.5)) xs.push(a[0] + (y + 0.5 - a[1]) / (b[1] - a[1]) * (b[0] - a[0])); } xs.sort(function (u, v) { return u - v; }); for (i = 0; i + 1 < xs.length; i += 2) for (x = m_max(0, m_ceil(xs[i] - 0.5)); x < xs[i + 1] - 0.499 && x < W; x++) { i2 = pI(x, y); if (DD[B[i2]] < 4.85) B[i2] = m; } } }
function hour(S, w3) { var h = S.H; return S.H = w3[2] > (h === 2 ? 0.35 : 0.45) ? 2 : w3[0] > (h === 0 ? 0.4 : 0.6) ? 0 : 1; }
function SUNV(S, x, y) { return smooth01(m_sin((x - (y - 40) * 0.5 - S.T * 7) * TAU / 104), -0.35, 0.25); }
var SINT = new Float32Array(256); for (var si = 0; si < 256; si++) SINT[si] = m_sin(si * TAU / 256);
function PCOL(nm, S, w3) { var i, h, r = [E7, E7, E7], c, s = E7, w; for (i = 0; i < 12; i++) if (S.W[i] > 0.02) for (h = 0; h < 3; h++) { w = S.W[i] * w3[h]; if (w < 0.01) continue; c = C(pal[WXN[i]][nm][h]); r[0] += c[0] * w; r[1] += c[1] * w; r[2] += c[2] * w; s += w; } return [r[0] / s, r[1] / s, r[2] / s]; }
function blend(o, c, a) { fb[o] += (c[0] - fb[o]) * a; fb[o + 1] += (c[1] - fb[o + 1]) * a; fb[o + 2] += (c[2] - fb[o + 2]) * a; }
function pk3(t, i, h) { return t[i][h]; }

world({
  id: 'campfireridge', noBank: true, ownWx: true, name: 'Campfire Ridge', how: 'A waiting camp above a deep valley: a big fire with a kettle, a glowing tent, layered paper mountains, a waterfall, a lake and a far train; the fire leans, streams, hisses to coals and flares again with the weather',
  mats: mats, pal: pal, gl: gl, sh: [1, 0.9, 0.7], rc: '#eaf4ff',
  build: function (M) {
    var i, x, y; zr(0, 0, W, H, M.sky);
    /* the high range: each peak has a left and a right face and a cap of old snow */
    function peak(ax, ay, lx, rx, by, l, r, cap) { zp([[lx, by], [lx + (ax - lx) * 0.45, by - (by - ay) * 0.36], [lx + (ax - lx) * 0.62, by - (by - ay) * 0.66], [ax, ay], [ax + 3, by]], M[l]); zp([[ax, ay], [ax + (rx - ax) * 0.3, by - (by - ay) * 0.62], [ax + (rx - ax) * 0.62, by - (by - ay) * 0.4], [rx, by], [ax - 2, by], [ax + 2, by - (by - ay) * 0.5], [ax - 1, by - (by - ay) * 0.72]], M[r]); if (cap) { var c = (by - ay) * cap; zp([[ax, ay], [ax - c * 0.62, ay + c * 1.05], [ax - c * 0.3, ay + c * 0.8], [ax - 1, ay + c * 1.2], [ax, ay + c * 0.7]], M.p1c); zp([[ax, ay], [ax + c * 0.62, ay + c * 0.95], [ax + c * 0.34, ay + c * 0.75], [ax + 1, ay + c * 1.15], [ax - 0.5, ay + c * 0.7]], M.p1d); } }
    peak(-4, 26, -26, 20, 46, 'p1', 'p1s', 0.4); peak(60, 31, 46, 76, 48, 'p1', 'p1s', 0.34); peak(82, 32, 64, 100, 48, 'p1', 'p1s', 0.32); peak(38, 18, 14, 64, 48, 'p1', 'p1s', 0.4); peak(112, 19, 90, 136, 48, 'p1', 'p1s', 0.38);
    zr(0, 43, W, 21, M.p1s);
    peak(1, 36, -14, 16, 50, 'p2', 'p2s'); zp([[0, 50], [4, 41], [8, 38.6], [21, 38], [25, 41], [32, 50]], M.p2); zp([[18, 38.4], [21, 38], [25, 41], [32, 50], [20, 50]], M.p2s); peak(29, 34, 16, 46, 50, 'p2', 'p2s'); peak(50, 39, 38, 66, 50, 'p2', 'p2s'); peak(72, 36, 58, 90, 50, 'p2', 'p2s'); peak(94, 36, 80, 112, 50, 'p2', 'p2s'); peak(122, 34, 106, 140, 50, 'p2', 'p2s'); zr(0, 46, W, 18, M.p2s);
    /* far shore with its wood, a headland with the tunnel, the lake, the near slope */
    zh(function (x) { return x < 40 ? 46.4 - 0.7 * m_sin(x * 0.3) : 46 - 4.4 * smooth01(x, 38, 50) + 2 * smooth01(x, 60, 100); }, M.m3);
    [[1, 5], [5, 4], [14, 5], [17, 4], [21, 5], [34, 4], [37, 6], [50, 5], [53, 6], [64, 6], [67, 5], [71, 7], [75, 5], [79, 6]].forEach(function (d) { pinez(d[0], d[0] < 40 ? 47 : 44, d[1], 1.8, M.m3); });
    zr(0, 48, 62, 9, M.lk); zp([[40, 49], [47, 47], [64, 46], [64, 50], [48, 50]], M.m3); zr(41, 44, 4, 4, M.tun); zr(42, 43, 2, 1, M.tun);
    zh(function (x) { return 54.6 - 1.4 * m_sin(x * 0.13 + 1.1) + (x < 14 ? -(14 - x) * 0.32 : 0) - 3 * smooth01(x, 60, 84); }, M.m4);
    [[0, 8], [4, 11], [8, 7], [12, 5], [20, 4], [24, 5]].forEach(function (d) { pinez(d[0], 57, d[1], 2.6, M.m4); });
    /* the ridge */
    zh(gy, M.gr); for (x = 12; x < W; x++) zs(x, m_round(gy(x)), M.ge); zh(function (x) { return 64 - 4 * gs(x, 128, 30) + (x < 30 ? 9 : 0) - 1.6 * gs(x, 60, 22); }, M.fr); [[42, 61, 6], [78, 61, 7], [97, 60, 9], [117, 60, 5]].forEach(function (d) { zr(d[0] - d[2], d[1], d[2] * 2, 1, M.gp); });
    /* wood pile, stump with a mug */
    for (y = 0; y < 3; y++) for (x = 0; x < 3 - (y > 1 ? 1 : 0); x++) { i = 80 + x * 4 + (y > 1 ? 2 : 0); zr(i, 54 - y * 3, 4, 3, M.lgs); zr(i, 54 - y * 3, 3, 2, M.lge); zr(i + 1, 54 - y * 3, 1, 1, M.lgt); }
    zr(26, 52, 10, 6, M.lgs); zr(25, 57, 12, 1, M.lgs); zr(26, 51, 10, 2, M.lge); zr(28, 52, 5, 1, M.lgt); zr(28, 54, 1, 4, M.lgt); zr(32, 54, 1, 3, M.lgt);
    zr(29, 46, 4, 5, M.mg); zr(33, 47, 1, 1, M.mg); zr(34, 47, 1, 3, M.mg); zr(33, 49, 1, 1, M.mg); zr(29, 46, 4, 1, M.mgl); zr(29, 47, 1, 3, M.mgl);
    /* iron crane */
    zr(76, 29, 2, 30, M.iro); zr(67, 31, 11, 1, M.iro); zr(66, 30, 1, 2, M.iro); zl(76, 37, 71, 32, M.iro, 1);
    /* fire ring */
    [[47, 57, 4, 2], [51, 58, 4, 2], [55, 58, 5, 2], [60, 58, 4, 2], [64, 57, 4, 2]].forEach(function (d, i) { zr(d[0], d[1], d[2], d[3], i % 2 ? M.sts : M.st); }); zr(50, 55, 15, 3, M.co); zr(52, 54, 11, 1, M.co);
  },
  init: function (S) {
    var k = S.k0, h = k.el < -0.08 ? 2 : k.el < 0.42 ? 1 : 0, w = S.wi, i, j, r; S.H = h;
    ['rn', 'hs', 'fk2', 'sp2', 'em', 'hp', 'Ld', 'Gd', 'P', 'G'].forEach(function (q) { S[q] = []; });
    /* every field from the start and as a fraction, so the objects keep one shape and the code stays compiled */
    S.lm = LAMP[w][h] + E7; S.fi = FIRE[w][h] + E7; S.smo = SMO[w][h] + E7; S.wd = clamp((k.wf - 0.32) * 2.6, 0, 1) + E7; S.lf = E7; S.lft = 2 + E7; S.lfi = 0; S.rbt = -1 + E7; S.rbv = E7; S.wet = false; S.sunk = E7; S.sno = E7; S.fz = E7; S.sa2 = E7; S.bg = 1e9; S.mi = 20 + E7; S.ea = E7; S.ss = 3 + E7;
    S.lt = 9 + E7; S.flr = E7; S.slu = E7; S.gu = 0.5 + E7; S.gus = E7; S.trx = 14 + E7; S.bo2 = E7; S.bot = 4 + E7; S.lid = E7; S.swg = E7; S.sli = 5 + E7; S.tsn = 1 - E7; S.bou = 11 + E7; S.fx = (w === 3 || w === 6) && h === 2 ? 88 + E7 : 142 + E7; S.fxd = -1; S.fxt = E7; S.fxs = 5 + E7; S.fxm = 0; S.fxl = E7; S.stm = (w === 8 ? 1 : w === 2 ? 0.7 : w === 10 ? 0.6 : 0) + E7; S.puf = E7;
    for (i = 0; i < 12; i++) { j = (i === w ? 1 : 0) + E7; S.Ld.push(j); S.Gd.push(j); S.P.push(j); S.G.push(j); }
    for (i = 0; i < 80; i++) S.rn.push({ x: rR(-20, 130), y: rR(-6, 64), on: false, d: i % 3, s: rR(0.85, 1.15) }); for (i = 0; i < 48; i++) S.fk2.push({ x: rR(-6, 130), y: rR(-4, 64), on: w === 3 || w === 10 && i % 3 === 0, d: rU(), ph: rR(0, 6) }); for (i = 0; i < 18; i++) S.hs.push({ x: rR(2, 126), y: rR(-60, 50), v: 70 + E7, b: 0, on: w === 9, g: rR(57, 62), vx: E7, w: E7 });
    for (i = 0; i < 44; i++) S.em.push({ x: E7, y: E7, a: 9 + E7, l: 1 + E7, ph: E7, b: E7, vx: E7, vy: E7 }); r = rng(41); for (i = 0; i < 130; i++) S.hp.push([m_floor(r() * 108) + 20, 57 + m_floor(r() * 7), r()]);
    if (k.wf >= 0) for (i = 0; i < 16; i++) { SPARK(S, 0); j = S.em[i]; j.a = j.l * i / 18; j.y -= j.a * 9; }
  },
  dyn: function (k, S, M) { CAMP(k, S, M); },
  post: function (k, S, M) { POST(k, S, M); },
  ev: [{ id: 'shootingstar', mean: 500, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var p = e.p, a = env(p, 0.2, 0.6), i; for (i = 0; i < 16; i++) pd(92 - p * 46 + i, 8 + p * 20 - i * 0.44, 0.9, '#ffffff', a * (1 - i / 16)); } }]
});
/* cloud: three whole sheets hang one behind the other, the farthest lowest. Each weather has its own cut: [hang, slope, wave, tear, belly, zigzag] */
var CLD = { 1: [[22, 0.02, 1.6, 1.1, 0, 0], [14, -0.05, 2, 1, 0, 0], [6, 0.03, 1.4, 1, 0, 0]], 2: [[24, -0.1, 0.8, 1, 0, 0], [15, 0.11, 1, 1, 0, 0], [5, -0.04, 1.4, 1, 0, 0]], 4: [[31, 0.14, 0.6, 2, 0, 0], [20, 0.17, 0.8, 1.8, 0, 0], [8, 0.15, 1, 1.4, 0, 0]],
  8: [[23, 0, 0.8, 1.2, 8, 0], [15, 0, 1, 1.2, 9, 0], [6, 0, 1, 1, 9, 0]], 9: [[20, 0.16, 0.8, 1, 0, 0], [13, 0.02, 1.2, 1.2, 0, 0], [8, -0.13, 1, 1, 0, 0]], 10: [[25, -0.02, 0.6, 2.6, 0, 0], [18, 0.03, 0.8, 2.4, 0, 0], [10, -0.03, 0.8, 2.2, 0, 0]] }, CL0 = [-18, 0, 1, 1, 0, 0], CLP = [new Float64Array(6), new Float64Array(6), new Float64Array(6)];
function CLOUDS(Q, T, M) { var l, i, j, a, w; for (l = 0; l < 3; l++) { a = CLP[l]; for (j = 0; j < 6; j++) a[j] = 0; for (i = 0; i < 12; i++) { w = CLD[i] ? CLD[i][l] : CL0; for (j = 0; j < 6; j++) a[j] += Q[i] * w[j]; } } CLSH(CLP[0], T * 0.7 + 10, 0.047, 41, 58, M.ov3, M.of); CLSH(CLP[1], T * 1.1 + 70, 0.061, 33, 72, M.ov, M.of2); CLSH(CLP[2], T * 1.6 + 150, 0.052, 27, 50, M.ov2, M.of3); }
function CLSH(a, dr, f, per, bx, m, me) { if (a[0] < -9) return; var x, y, v, b, i, d = DD[m]; for (x = 0; x < W; x++) { v = x + dr; b = m_round(a[0] + a[1] * (x - 64) + a[2] * (m_sin(v * f) + 0.6 * m_sin(v * f * 2.3 + 1)) + a[3] * (torn(v * 0.5) + 0.55 * torn(v * 1.4 + per)) + a[4] * gs(x, bx, 24)); if (b > 63) b = 63; for (y = 0, i = pI(x, 0); y < b; y++, i += ST) if (DD[B[i]] <= d) B[i] = y < b - 1 ? m : me; } }
/* fair-weather clouds with flat bases and stepped, uneven tops: [weather, first x, base, speed, steps of the lit sheet, steps of the sheet behind, its shift] */
var FAIR = [[6, 8, 26, 1.7, [[4, 2], [3, 4], [5, 7], [3, 9], [4, 8], [6, 11], [3, 9], [4, 6], [5, 7], [4, 4], [5, 2]], [[5, 3], [4, 6], [6, 9], [4, 7], [5, 4], [4, 2]], 12],
  [6, 92, 21, 1.7, [[3, 1], [5, 3], [4, 6], [3, 5], [5, 8], [4, 6], [3, 3], [5, 2]], [[4, 2], [5, 4], [6, 6], [4, 3]], 8], [6, 144, 33, 1.7, [[4, 2], [5, 4], [4, 3], [6, 5], [5, 3], [4, 1]], [[5, 2], [6, 3], [4, 1]], 3],
  [5, 20, 20, 6.5, [[5, 2], [4, 3], [3, 5], [5, 7], [3, 9], [4, 8], [3, 4], [2, 2]], [[6, 3], [4, 6], [5, 7], [3, 3]], 5], [5, 88, 27, 6.5, [[4, 2], [5, 4], [3, 6], [4, 8], [4, 6], [2, 3]], [[6, 3], [5, 6], [4, 4]], 7], [5, 150, 16, 6.5, [[5, 2], [4, 4], [5, 5], [3, 7], [4, 9], [5, 8], [3, 6], [3, 3]], [[5, 4], [6, 7], [5, 5]], 6]];
function STEPS(X, Y, st, m, mb, sd) { var i, j, h, x = X; for (i = 0; i < st.length; i++) for (j = 0; j < st[i][0]; j++, x++) { if (x < 0 || x >= W) continue; h = m_max(1, m_round(st[i][1] + torn((x - X) * 0.8 + sd) * 0.45)); zr(x, Y - h, 1, h, m); if (mb >= 0) { h = h > 6 ? 3 : h > 3 ? 2 : 1; zr(x, Y - h + (torn((x - X) * 0.3 + sd) > 0.6 ? 1 : 0), 1, h, mb); } } }
function FAIRS(S, M) { var n, d, u, x; for (n = 0; n < 6; n++) { d = FAIR[n]; u = S.P[d[0]]; if (u < 0.01) continue; x = m_round(((d[1] + S.T * d[3] + 50) % 192) - 50 + (1 - u) * (n % 3 === 0 ? -120 : 150)); if (x > 128 || x < -60) continue; STEPS(x + d[6], d[2] - 2, d[5], M.cl3, -1, n * 9); STEPS(x, d[2], d[4], M.cl1, M.cl2, n * 7 + 2); } }
function TENT(k, S, M) { /* bell tent; the wind pushes the cloth, never the pole */
  var T = S.T, w = S.wd * (0.75 + 0.25 * S.gu), g = S.G[4] * (0.7 + 0.3 * S.gu), o = m_sin(T * 2.1) * (0.3 * w + 1.2 * g) + w * 0.6, o2 = m_sin(T * 2.1 + 1.2) * (0.3 * w + 1.3 * g) + w * 0.6 + g * 0.6, x, f = m_sin(T * 3.1) * (w + g) * 1.4, X = TX;
  force([[X + 104, 24], [X + 96 + o * 1.2, 34 - g], [X + 85 + o, 45], [X + 85 + o * 0.6, 57], [X + 91, 57], [X + 91, 45], [X + 100, 34], [X + 104, 33]], M.tL);
  force([[X + 103.6, 24], [X + 104, 33], [X + 109, 34], [X + 118, 45], [X + 118, 57], [X + 123 + o2 * 0.6, 57], [X + 124 + o2, 45], [X + 112 + o2 * 1.2, 34 - g]], M.tR);
  force([[X + 91, 45], [X + 100, 34], [X + 100, 37], [X + 93.5 + f * 0.6, 46], [X + 93 + f, 52], [X + 91, 52]], M.tF); force([[X + 118, 45], [X + 109, 34], [X + 109, 37], [X + 115.5 + f * 0.6, 46], [X + 116 + f, 52], [X + 118, 52]], M.tF);
  for (x = 86; x < 91; x++) zs(X + x + o, 45, M.tS); for (x = 118; x < 124; x++) zs(X + x + o2, 45, M.tS); zl(X + 104, 25, X + 120 + o2, 45, M.tS); zl(X + 120 + o2, 45, X + 120 + o2 * 0.6, 57, M.tS);
  zl(X + 104, 25, X + 101, 20, M.tp, 1); zl(X + 104, 25, X + 107, 20, M.tp, 1); zr(X + 103, 20, 2, 6, M.tp);
  zl(X + 120 + o2, 46, X + 122, 58, M.tp); zr(X + 121, 57, 2, 4, M.wd);
}
function INSIDE(S, M) { /* bedroll, pillow and lamp */
  var X = TX, u, x; zp([[X + 91, 57], [X + 91, 45], [X + 100, 34], [X + 109, 34], [X + 118, 45], [X + 118, 57]], M.inn); zr(X + 91, 50, 28, 7, M.in2); zr(X + 103, 30, 1, 23, M.tp);
  zr(X + 94, 53, 5, 3, M.pil); zr(X + 98, 53, 13, 4, M.bdr); zr(X + 98, 53, 2, 4, M.bds); zr(X + 105, 53, 2, 4, M.bds);
  u = m_sin(S.T * 1.7) * (3.2 * S.G[4] + 1.2 * S.wd); x = m_round(X + 104 + u); S.lx = x; zr(X + 104, 33, 1, 3, M.lpf); zr(x - 1, 36, 3, 1, M.lpf); zr(x - 1, 37, 3, 3, S.lm > 0.25 ? M.lwl : M.lw);
}
/* three tall pines with bare trunks beside the tent; crowns of torn boughs, they lean with the gusts */
function TREES(S, M, u) {
  var t, i, n, d, x, y, w, q; for (t = 0; t < 3; t++) { d = [[121, 57, 50, 3, 9], [126, 58, 58, 4, 10], [113, 56, 40, 2, 7]][t]; q = u * d[2] / 50;
    for (y = d[1]; y > d[1] - d[2] + 6; y--) { n = (d[1] - y) / d[2]; x = m_round(d[0] + q * m_pow(n, 1.6)); zr(x - 1, y, y > d[1] - d[2] * 0.6 ? d[3] : 2, 1, M.trk); }
    for (i = 0; i < 7; i++) { n = i / 6; y = d[1] - d[2] + i * d[2] * 0.105; w = d[4] * (0.3 + 0.7 * n) * [1, 0.8, 1.1, 0.78, 1, 0.86, 0.7][i]; x = d[0] + q * m_pow(1 - i * 0.1, 1.6); zp([[x + 0.5, y - 1], [x + w + 0.5, y + 4.6], [x + w * 0.4, y + 4.2], [x + 0.5, y + 5.6], [x - w * 0.5, y + 4.2], [x - w * (i % 2 ? 0.8 : 1.05) + 0.5, y + 5]], M.pine); } }
}
var PM = [6, 1, 2, 3, 4, 5];
function CAMP(k, S, M) {
  var Q = S.W, w3 = k.w3, dt = k.dt, T = S.T, i, x, y, u, q, off = W3.strip, P = S.P, G = S.G, pg = S.wi, h; EDGE_ = EDGE; EDGE = LGE;
  S.sno = k.sa; u = 0.42 * w3[0] * (1 - 0.3 * S.wr); k.sa = k.sa < 0.004 ? E7 : m_min(0.69, u + (0.69 - u) * k.sa); hour(S, w3); h = S.H;
  for (i = 0; i < 12; i++) { q = i === pg ? 1 : 0; S.Ld[i] += clamp(q - S.Ld[i], -dt / 12, dt / 12); P[i] = smooth01(S.Ld[i], 0.28, 1); S.Gd[i] += clamp(q - S.Gd[i], -dt / 18, dt / 18); G[i] = smooth01(S.Gd[i], 0.3, 1); }
  S.wd = clamp((k.wf - 0.32) * 2.6, 0, 1); S.lm = ap(S.lm, LAMP[pg][h], dt / 4); S.fi += (FIRE[pg][h] - S.fi) * (1 - m_exp(-dt * 0.3)); S.smo = ap(S.smo, SMO[pg][h], dt / 6); S.stm = ap(S.stm, pg === 8 ? 1 : pg === 2 ? 0.7 : pg === 10 ? 0.6 : 0, dt / 7);
  CLOCKS(k, S);
  SUNS(S, M, w3, Q);
  if (!off) { FAIRS(S, M); CLOUDS(Q, T, M); }
  VALLEY(k, S, M);
  u = m_sin(S.wv * 0.5) * (0.4 + k.wf * 1.2) + k.wf * 3 * (0.3 + S.wd * 0.7) + S.wd * S.gu * 2; TREES(S, M, u);
  INSIDE(S, M); TENT(k, S, M); GROUND(S, M, T); FIREWOOD(S, M); FLAME(k, S, M); KETTLE(k, S, M); FOX(k, S, M);
}
/* the small clocks: a log slumps, gusts pass, the kettle boils over, snow slides, the train runs */
function CLOCKS(k, S) {
  var dt = k.dt, i, n; S.gus += dt; S.gu = smooth01(m_sin(S.gus * TAU / 9 - 0.6), -0.4, 0.8);
  if (S.lt < 0.6 && S.T > 1) { S.flr = m_min(1, S.flr + dt * 2); S.slu = m_min(1, S.slu + dt * 3.5); S.puf = m_min(1, S.puf + dt * 2); } else { S.flr = m_max(E7, S.flr - dt * (S.flr > 0.6 ? 0.5 : 0.22)); S.slu = m_max(E7, S.slu - dt / 15); }
  S.lt += dt * (S.fi > 0.26 ? 1 : 0.3); if (S.lt > 17) { S.lt = E7; if (S.fi > 0.2) { n = m_round(12 + 12 * m_min(1, S.fi)); for (i = 0; i < n; i++) SPARK(S, 1); } }
  S.puf = m_max(E7, S.puf - dt * 0.3);
  S.bot += dt; if (S.bot > 14) S.bot = E7; S.bo2 = smooth01(S.bot, 0, 1.2) * (1 - smooth01(S.bot, 4.5, 6.5)) * (S.fi > 0.25 ? 1 : 0.35);
  S.trx = (S.trx + dt * 6.5) % 190; S.sli += dt; if (S.sli > 21) S.sli = E7; S.tsn = S.sli < 1.6 ? 1 - smooth01(S.sli, 0, 1.2) : smooth01(S.sli, 3, 15); S.bou = (S.bou + dt) % 15;
}
function SUNS(S, M, w3, Q) { /* sun by day right of the big peak, at dusk in the gap over the lake; the moon climbs over the low range */
  var d = S.dfa === undefined ? 1 : S.dfa, u, x = 78 * w3[0] + 13 * w3[1] + 4 * w3[2], y = 12 * w3[0] + 34 * w3[1] + 66 * w3[2] + 20 * w3[1] * (Q[1] + Q[2] + Q[8] + Q[10] + Q[4]); y -= 30 * smooth01(S.sunk, 0, 1) * w3[0] + 28 * w3[0] * Q[11]; u = Q[1] + Q[2] + Q[4] + Q[8] + Q[10]; /* no disc shines through a full deck while the hour changes */ if (d > 0.2 && y < 58 && y > -10 && Q[7] * w3[0] < 0.985 && (u < 0.9 || w3[0] > 0.98)) { ze(x, y, 9 * d, 9 * d, M.mo2); ze(x, y, 6 * d, 6 * d, M.moon); }
  y = 13 + 52 * (1 - smooth01(w3[2], 0.45, 1)) - 28 * Q[11]; if (d > 0.2 && y < 58 && y > -10 && (u + Q[9] < 0.9 || w3[2] > 0.98)) { x = 73 + 3 * m_sin(S.T * 0.02); ze(x, y, 9 * d, 9 * d, M.mo2); ze(x, y, 5.6 * d, 5.6 * d, M.moon); }
}
function VALLEY(k, S, M) { /* waterfall, train, hut, and in fog three rivers of mist that drown the ridges one after another */
  var Q = S.W, G = S.G, T = S.T, x, y, u, w, i, v, m, top, a; w = m_round(2 + 1.3 * G[2] + 3 * G[8] + G[4] + G[10] * 0.6 - 0.7 * G[3]); for (y = 39; y < 49; y++) { a = m_round(16.5 - w / 2 + (y > 43 ? 1 : 0)); zr(a, y, w, 1, M.fal); if (G[3] < 0.5) for (i = 0; i < w; i++) if (((y * 1 + i * 3 - T * 11) % 7 + 7) % 7 < 2.4) zs(a + i, y, M.fah); }
  zr(45, 40, 6, 3, M.cab); zp([[44, 40], [48, 36.6], [52, 40]], M.cbr); zr(46, 41, 1, 1, M.cbw); zr(48, 41, 2, 1, M.cbw); zr(49, 36, 1, 2, M.cbr);
  x = m_round(S.trx - 30); if (x > -22 && x < 62) for (i = 0; i < 20; i++) { a = x - i; if (a < 0 || a > 41 || i % 5 === 4) continue; zs(a, 46, M.trn); zs(a, 47, M.trn); if (i < 4) { if (i === 1 || i === 3) zs(a, 45, M.trn); } else zs(a, 46, M.trw); }
  S.mi += k.dt * (2.4 + k.wf * 8); u = Q[7]; if (u > 0.02) for (i = 0; i < 3; i++) { m = [M.mi1, M.mi2, M.mi3][i]; v = [1, -0.7, 1.5][i]; for (x = 0; x < W; x++) { w = x - S.mi * v + i * 60; top = m_round([33, 42, 50][i] - [6, 4.5, 3.5][i] * m_sin(T * 0.19 - i * 0.9) + (1 - u) * 26 - 2.2 * m_sin(w * 0.052) - 1.4 * m_sin(w * 0.113 + 1) - 0.5 * torn(w * 0.3)); for (y = top; y < 60; y++) zs(x, y, m); } }
}
function GROUND(S, M, T) { /* what the weather leaves on the ridge */
  var G = S.G, u, x, y, i; u = G[3]; if (u > 0.03) { for (x = -21; x < 22; x++) { y = m_sqrt(1 - x * x / 484) * 4.6 * u; if (m_abs(x) > 21 * u) continue; for (i = m_round(58 - y * 0.6 + 0.4 * torn(x * 0.6 + 40)); i < m_round(58 + y + 0.5 * torn(x * 0.7)); i++) if (i >= gy(FX + x)) zs(FX + x, i, M.mel); } }
  u = G[2] * 0.8 + G[10] * 0.7 + G[8]; if (u > 0.06) for (i = 0; i < 5; i++) { x = [[76, 61, 7], [97, 61, 9], [57, 62, 7], [117, 60, 6], [36, 61, 6]][i]; ze(x[0], x[1], x[2] * u, 1.3 * u, M.pud); }
  if (G[10] > 0.05) for (i = 0; i < 7; i++) { x = [[33, 60, 7], [58, 62, 8], [84, 60, 8], [97, 62, 7], [112, 60, 9], [45, 60, 5], [71, 60, 6]][i]; ze(x[0], x[1], x[2] * G[10], 1.2 * G[10], M.slu); }
  if (G[8] > 0.03) { u = G[8]; for (x = 18; x < W; x++) { i = m_round((3.2 + 0.7 * m_sin(x * 0.13)) * u); if (i > 0) { y = m_round(m_max(gy(x), 56) + 4 + m_sin(x * 0.08)); if (y + i < 65) zr(x, y, 1, i, M.flo); if ((x + m_floor(T * 11)) % 13 < 5) zs(x, y + ((x + m_floor(T * 11)) / 13 | 0) % 3, M.fls); } } }
}
function FIREWOOD(S, M) { /* two logs crossed at the back, one across them that slumps, a charred one in front */
  var d = m_round(4 * smooth01(S.slu, 0, 1)); zl(49, 56, 60, 50, M.lgb, 3); zl(65, 56, 54, 50, M.lgb, 3); zr(59, 49, 2, 2, M.lbe); zr(53, 49, 2, 2, M.lbe);
  zl(45, 50 + d, 68, 54 - m_round(d * 0.5), M.lgb, 3); zr(44, 49 + d, 2, 3, M.lbe); zr(68, 53 - m_round(d * 0.5), 2, 3, M.lbe); zr(51, 56, 13, 2, M.lgf);
}
/* the fire: five pointed tongues in three papers, one inside the other; wind lays them over */
var TG = [[-7, 3.4, 0.5, 0.3], [-3.4, 4.4, 0.8, 2.1], [0.4, 5, 1, 4.4], [4.4, 4.2, 0.74, 1.2], [7.4, 2.9, 0.42, 5.3]], TL = [[1, 1], [0.7, 0.68], [0.4, 0.42]];
function FLAME(k, S, M) {
  var t = S.T, F = S.fi * (1 + 0.32 * S.flr), wd = S.wd, gu = wd * (0.55 + 0.45 * S.gu), HT = 25 * F * (1 - 0.3 * gu), ws = 0.42 + 0.58 * m_min(1, F), be = k.wf * 3 + 17 * gu, l, i, q, h, y, u, c, c0, hw, x, m, a, b; if (F < 0.13) return;
  for (l = 0; l < 3; l++) { m = [M.f1, M.f2, M.f3][l]; for (i = l === 2 ? 1 : 0; i < (l === 2 ? 4 : 5); i++) {
    q = TG[i]; h = HT * q[2] * TL[l][0] * (1 + 0.16 * m_sin(t * 4.1 + q[3]) + 0.1 * m_sin(t * 6.3 + q[3] * 2)); if (h < 1.5) continue; c0 = FX + q[0] * ws;
    for (y = 0; y < h; y++) { u = y / h; c = FX + q[0] * ws * (l ? 0.85 : 1) + m_sin(t * 3 - u * 3.4 + q[3]) * u * 2.2 * m_min(1, F + 0.2) + be * m_pow(u, 1.5) * h / 25 + (gu > 0.3 ? u * 4 * gu : 0); hw = q[1] * ws * TL[l][1] * m_pow(1 - u, 0.8) * (0.72 + m_min(0.34, u * 1.7)); a = m_round(m_min(c - hw, c0)); b = m_round(m_max(c + hw, c0)); if (y < 2 || hw > 1.5) { a = m_round(c - hw); b = m_round(c + hw); } for (x = a; x <= b; x++) zs(x, FY - 1 - y, m); c0 = c; } } }
  if (F > 0.6 && gu < 0.5) for (l = 0; l < 2; l++) { u = (t * (0.62 + l * 0.17) + l * 0.45) % 1; i = m_round((1 - u) * 6); if (i < 2) continue; c = m_round(FX + [1, -4][l] + m_sin(t * 2 + l * 2) * 1.6 + be * (1 + u * 0.4) * 0.8); y = m_round(FY - HT * (1.02 - l * 0.2) - u * 8); m = l ? M.f2 : M.f1; zr(c, y - i, 1, i, m); zr(c - 1, y - i + 2, 1, i - 2, m); if (i > 4) zr(c + 1, y - i + 3, 1, i - 4, m); }
}
function KETTLE(k, S, M) { /* enamel kettle on a chain; it swings in the wind and its lid hops when it boils */
  S.swg += ((S.wd * (1.4 + 1.6 * S.gu) + m_sin(S.T * 2.2) * (0.35 + S.wd * 1.3)) - S.swg) * m_min(1, k.dt * 4); var s = m_round(S.swg), x = 69 + s, y = 40, l = S.bo2 > 0.5 && m_sin(S.T * 9) > 0 ? 1 : 0; zs(69, 32, M.iro); zs(69, 33, M.iro); zs(69 + m_round(s * 0.4), 34, M.iro); zs(69 + m_round(s * 0.6), 35, M.iro);
  zr(x - 3, y - 3, 1, 4, M.iro); zr(x + 3, y - 3, 1, 4, M.iro); zr(x - 2, y - 4, 5, 1, M.iro);
  zr(x - 2, y - 1 - l, 5, 1, M.kt); zs(x, y - 2 - l, M.ktd); zr(x - 3, y, 7, 1, M.kt); zr(x - 4, y + 1, 9, 5, M.kt); zr(x - 3, y + 6, 7, 1, M.ktd); zr(x - 4, y + 5, 9, 1, M.ktd); zr(x - 6, y + 1, 2, 2, M.kt); zr(x - 7, y, 2, 1, M.kt); zr(x - 2, y + 2, 1, 3, M.kth); zr(x - 1, y + 1, 2, 1, M.kth); S.kx = x;
}
function FOX(k, S, M) { /* one fox: trots in from the right to the edge of the light, sits, turns and goes home. fxm 0 coming, 1 sitting, 2 getting up, 3 going, 4 away */
  var on = (S.wi === 3 || S.wi === 6) && S.H === 2, dt = k.dt, r, x, tx, mv = false, m = S.fxm; if (!on && S.fx > 140) { S.fxm = 4; S.fxs = 20; return; }
  if (m === 0) { mv = true; S.fx = m_max(88, S.fx - dt * 12); if (S.fx <= 88) { S.fxm = 1; S.fxs = S.T < 0.2 ? 5 : E7; } if (!on) { S.fxm = 2; S.fxs = 0.3; } }
  else if (m === 1) { S.fxs += dt; if (S.fxs > 20 || !on) { S.fxm = 2; S.fxs = E7; } }
  else if (m === 2) { S.fxs += dt; if (S.fxs > 0.75) S.fxm = 3; }
  else if (m === 3) { mv = true; S.fx += dt * (on ? 13 : 20); if (S.fx > 142) { S.fxm = 4; S.fxs = E7; } }
  else { S.fxs += dt; if (on && S.fxs > 9) S.fxm = 0; return; }
  if (mv) S.fxl += dt * 13; x = m_round(S.fx); m = S.fxm; r = m === 1 ? (S.fxs < 0.3 ? AN.fox0 : AN.foxsit) : m === 2 ? (S.fxs < 0.35 ? AN.fox0 : AN.foxf) : m_floor(S.fxl / 2.4) % 2 ? AN.fox1 : AN.fox0;
  zsp(r, { a: M.fo, w: M.fw, h: M.fk, e: M.fk, n: M.fk }, x - (r[0].length >> 1), 62 - r.length + 1, m < 3 && r !== AN.foxf);
}
function SPARK(S, b) { var i, q; for (i = 0; i < 44; i++) { q = S.em[i]; if (q.a < q.l) continue; q.x = FX + rR(-4, 4); q.y = b ? rR(44, 52) : 50 - 14 * m_min(1.1, S.fi); q.a = E7; q.l = b ? rR(2.5, 7.5) : rR(3, 6.5); q.ph = rR(0, 6); q.b = rU(); q.vx = b ? rR(-15, 15) : E7; q.vy = b ? rR(-20, -5) : E7; return; } }
var EDGE_ = null, CAP = null, TENTM = null, MW = null, GRM = null, ROCK = null;
function TABLES(M) { var q, c, x, y, d; CAP = new Uint8Array(256); TENTM = new Uint8Array(256); GRM = new Uint8Array(256); for (q in M) if (mats[q]) { c = mats[q][4]; CAP[M[q]] = c.nc || c.ns || c.e ? 0 : 1; } ['tL', 'tR', 'tS'].forEach(function (q) { TENTM[M[q]] = 1; }); CAP[M.pine] = 1; CAP[M.lge] = 1; CAP[M.tS] = 0; ['gr', 'ge', 'gp', 'fr', 'mel', 'pud', 'flo', 'slu'].forEach(function (q) { GRM[M[q]] = 1; });
  MW = new Float32Array(W * 40); for (y = 0; y < 40; y++) for (x = 0; x < W; x++) { d = (x - 112 + y * 1.5) / 11; MW[y * W + x] = m_exp(-d * d) * (0.45 + 0.75 * wfbm(x * 0.12, y * 0.14)); } }
function L_CAP(c, u, ts) { var x, y, i, q, d, a; for (y = 1, i = pI(0, 1); y < 60; y++, i += ST - W) for (x = 0; x < W; x++, i++) { q = B[i]; if (!CAP[q]) continue; d = DD[q]; a = DD[B[i - ST]] < d ? 0.85 : DD[B[i - 2 * ST]] < d ? 0.62 : d > 3 && DD[B[i - 3 * ST]] < d ? 0.42 : 0; if (TENTM[q]) a *= ts * 1.15; if (a) blend((y * W + x) * 3, c, m_min(0.96, a * u)); } }
/* light runs through the ridges sheet by sheet: the far ones first */
function L_RIM(c, u, q1, q2, q3) { var x, y, i, d, a; for (y = 14, i = pI(0, 14); y < 63; y++, i += ST - W) for (x = 0; x < W; x++, i++) { d = DD[B[i]]; if (d < 0.95 || DD[B[i - ST]] > d - 0.25) continue; a = d < 1.9 ? q1 : d < 3.9 ? q2 : q3; if (a > 0.01) blend((y * W + x) * 3, c, m_min(0.9, u * a)); } }
function L_MW(sky, c, u) { var x, y; for (y = 0; y < 40; y++) for (x = 40; x < W; x++) if (B[pI(x, y)] === sky) blend((y * W + x) * 3, c, 0.55 * u * MW[y * W + x]); }
function L_BEAM(c, u, T) { var x, y, d, q, j; for (y = 0; y < 58; y++) for (x = 0; x < W; x++) { d = DD[B[pI(x, y)]]; if (d > 3.2 || d === 0.4) continue; q = Math.atan2(34 - y, x - 13) * 5.2 + T * 0.16; q = smooth01(m_sin(q), 0.1, 0.8); if (q <= 0) continue; j = m_sqrt((x - 13) * (x - 13) + (y - 34) * (y - 34)); blend((y * W + x) * 3, c, u * q * 0.42 * clamp(j / 14, 0, 1) * clamp(1.25 - j / 110, 0, 1)); } }
function L_SUN(S, a) { var x, y, o, d, q; for (y = 18; y < 64; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { d = DD[B[pI(x, y)]]; if (d < 0.95 || d > 5.58 && d < 5.63) continue; q = 1 - a * (1 - SUNV(S, x, y)); fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= q * 0.6 + 0.4; } }
function L_FOG(c, Q7, T) { var x, y, o, q, d, j, a; for (y = 0; y < 64; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { q = B[pI(x, y)]; d = DD[q]; if (d < 0.5 || d > 5.55) continue; j = 3 * SINT[m_floor(x * 2 + T * 5) & 255] + 2 * SINT[m_floor(x * 5 - T * 8) & 255]; a = d < 1.4 ? 0.62 : d < 2.4 ? 0.56 : d < 3.45 ? 0.5 : d < 4.2 ? 0.4 : d < 4.45 ? 0.36 + (y > 46 ? 0.12 : 0) : d < 4.7 ? 0.2 + 0.24 * m_exp(-m_pow((y + j - 54) / 5, 2)) : 0.07; blend(o, c, a * Q7); } }
/* the fire paints everything near it, strongest on edges that face it */
function L_FIRE(u, R, W0) { var x, y, o, q, d, i, j, a, p, e; for (y = m_max(0, 48 - m_round(R * 0.85)); y < 64; y++) for (x = m_max(0, FX - m_round(R)); x < FX + R && x < W; x++) { p = pI(x, y); q = B[p]; d = DD[q]; if (d < 0.95 || d > 5.58 && d < 5.63) continue; i = x - FX; j = (y - 49) * 1.15; a = 1 - m_sqrt(i * i + j * j) / R; if (a <= 0) continue; e = d > 4.3 && DD[B[p + (i > 0 ? -1 : 1)]] < d - 0.05 ? 1.7 : 1; if (d < 4.3) { a *= a * u * W0 * (d < 1.9 ? 0.25 : d < 3.05 ? 0.45 : 0.75); q = 1.1; } else { a = a * (0.35 + 0.65 * a) * u * (d < 4.7 ? 0.8 : 0.95) * e; q = d < 4.7 ? 1.3 : 0.7; } o = (y * W + x) * 3; fb[o] = m_min(255, fb[o] * (1 + q * a) + 44 * a * e); fb[o + 1] = m_min(255, fb[o + 1] * (1 + q * 0.68 * a) + 20 * a * e); fb[o + 2] = m_min(255, fb[o + 2] * (1 + q * 0.26 * a) + 4 * a); } }
/* shadows the fire throws outward from stump and wood pile; they breathe with it */
function L_CAST(u, n) { var i, j, x, y, o, a; for (i = 0; i < 17; i++) { a = u * (1 - i / 17); for (j = 0; j < 3 - i / 6; j++) { x = 24 - i; y = 58 + j + m_round(i * 0.1 + n); if (x > 14 && y < 64 && GRM[B[pI(x, y)]]) { o = (y * W + x) * 3; fb[o] *= 1 - a; fb[o + 1] *= 1 - a; fb[o + 2] *= 1 - a * 0.6; } x = 79 + i; if (y < 64 && GRM[B[pI(x, y)]]) { o = (y * W + x) * 3; fb[o] *= 1 - a; fb[o + 1] *= 1 - a; fb[o + 2] *= 1 - a * 0.6; } } } }
function L_FAR(fx, fy, col, q) { var x, y, o, d, u; for (y = 4; y < 48; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { d = DD[B[pI(x, y)]]; if (d > 0.9 || d > 0.57 && d < 0.59) continue; u = 1 - m_sqrt((x - fx) * (x - fx) * 0.6 + (y - fy) * (y - fy) * 1.6) / 36; if (u > 0) blend(o, col, u * q); } }
function L_BOW(v) { var x, y, u; for (y = 6; y < 50; y++) for (x = 0; x < 80; x++) { u = m_sqrt((x - 34) * (x - 34) + (y - 60) * (y - 60)) - 36; if (u >= 0 && u < 12) pd2(x, y, 1.9, RBC[m_floor(u / 2)], v * 0.46 * (x < 62 && y < 18 ? 0.6 : 1)); } }
var RBC = RB.map(function (c) { return C(c); });
function L_VEIL(M, v) { /* by day the fog lies in front of the sun: the disc dissolves in it */ var x, y, l, r, o, i, q; for (y = 0; y < 26; y++) { l = (m_min(y, 14) * W + 63) * 3; r = l + 90; for (x = 65; x < 92; x++) { q = B[pI(x, y)]; if (q !== M.moon && q !== M.mo2 && q !== M.sky) continue; o = (y * W + x) * 3; for (i = 0; i < 3; i++) fb[o + i] += (fb[l + i] + (fb[r + i] - fb[l + i]) * (x - 63) / 30 - fb[o + i]) * v; } } }
/* light on the lake: broad slow strokes, a bright path under the low sun, rings in the rain, white crests in the wind, still under ice */
function LAKE(S, M, w3, Q, dk) {
  var T = S.T, x, y, i, a, v, G = S.G, c = C(w3[1] > 0.5 ? '#ffe8b0' : dk > 0.5 ? '#c4dcff' : '#ffffff'), ice = G[3], wv = (0.3 + 0.35 * S.wd + 0.25 * G[4]) * (1 - ice * 0.85), sp = w3[1] * (Q[0] + Q[6] + Q[5] + Q[9] * 0.8 + Q[3] * 0.7), mv = w3[2] * (Q[0] + Q[6] + Q[5]);
  for (y = 48; y < 56; y++) for (x = 0; x < 62; x++) { if (B[pI(x, y)] !== M.lk) continue; v = m_sin(x * 0.42 + y * 2.3 + T * (0.7 + S.wd) * (y % 2 ? 1 : -1)) + m_sin(x * 0.17 - y * 1.1 + T * 0.4); a = v > 1.05 ? wv : 0; i = m_abs(x - 13) - 1.5 - (y - 48) * 0.7; if (sp > 0.02 && i < 1.5) a = m_max(a, sp * (i < 0 ? 0.95 : 0.5) * (v > -0.5 ? 1 : 0.35)); if (mv > 0.02 && v > 0.6) a = m_max(a, mv * 0.55); if (ice > 0.1 && m_sin(x * 0.23 + y * 1.9) + m_sin(x * 0.11 - y * 0.8) > 0.7) a = m_max(a, ice * 0.5); if (a > 0.02) blend((y * W + x) * 3, c, a); }
  a = S.P[2] * 0.5 + S.P[8] + S.P[10] * 0.4; if (a > 0.05 && !W3.strip) for (i = 0; i < 9 * a; i++) { v = (T * 1.4 + hsh(i * 5.3)) % 1; x = 2 + m_floor(hsh(i * 2.7 + m_floor(T * 1.4 + hsh(i * 5.3))) * 56); y = 49 + i % 5; v = 1 + v * 2; pm(x - v, y, M.lk, '#ffffff', 0.5); pm(x + v, y, M.lk, '#ffffff', 0.5); }
}
/* smoke and steam: one connected plume with torn, climbing edges */
function PLUME(T, x0, y0, y1, w0, w1, a, bend, c, sd, dl, c2) {
  var y, u, cx, l, r, x, q, n = y0 - y1, f; if (a < 0.02 || n < 3) return; for (y = m_floor(y0); y > y1 && y > -1; y--) { u = (y0 - y) / n; cx = x0 + m_sin(u * 5.2 - T * 0.75 + sd) * (0.3 + u * 2.6) + bend * m_pow(u, 1.4); q = w0 + (w1 - w0) * u + m_abs(bend) / n * 0.5; f = y * 0.42 + T * 2.6; l = cx - q * (1 + 0.28 * torn(f + sd * 7)); r = cx + q * (1 + 0.28 * torn(f * 1.1 + 50 + sd * 5)); q = a * m_pow(1 - u, 0.5) * (0.8 + 0.2 * m_sin(u * 11 - T * 1.7 + sd)) * m_min(1, u * 5 + 0.4); if (x0 < 64 && y < 18) q *= 0.75; for (x = m_round(l); x <= m_round(r); x++) pd2(x, y, dl, c2 && x > cx + 0.3 ? c2 : c, x < l + 1 || x > r - 1 ? q * 0.55 : q); } }
function COALS(S, M, T) { var x, y, v, h = m_min(1, 0.55 + S.fi), c0 = C('#8c2c40'), c1 = C('#ff6428'), c2 = C('#ffd468'); for (y = 54; y < 58; y++) for (x = 49; x < 66; x++) { v = B[pI(x, y)]; if (v !== M.co && (v !== M.lgf || (x * 5 + y * 3) % 7 > 2)) continue; v = clamp(h * (0.55 + 0.3 * m_sin(x * 1.3 + y * 2.1 + T * 0.8) + 0.3 * m_sin(x * 0.7 - y - T * 1.1 + 2)) + 0.4 * S.flr, 0, 1); v = v < 0.5 ? [c0, c1, v * 2] : [c1, c2, v * 2 - 1]; x = m_floor(x); var o = (y * W + x) * 3; blend(o, v[0], 1); blend(o, v[1], v[2]); } }
/* flashes come from fixed places inside the cloud at uneven times: [x, y, pause before, bolt] */
var FLA = [[70, 9, 1.8, 0], [66, 22, 2.8, 1], [84, 12, 1.4, 0], [80, 23, 2.6, 1], [68, 6, 2, 0], [76, 19, 3, 1]];
function PUL(t) { return m_max(0.55 * smooth01(t, 0, 0.3) * (1 - smooth01(t, 0.4, 0.8)), smooth01(t, 0.7, 1.1) * (1 - smooth01(t, 1.2, 2.5))); }
function FLASH(S, M, dt, Q, w1) {
  var a = Q[11] + 0.4 * Q[4], q, c, f, t, x, y, b, u; if (a < 0.05) { S.lf = E7; S.lfi = 0; S.lft = 2.2; return; }
  if (S.lf > 0.001) { S.lf += dt; if (S.lf > 3) { S.lf = E7; S.lfi = (S.lfi + 1) % 6; S.lft = FLA[S.lfi][2] + 1; } } else { S.lft -= dt; if (S.lft < 0) S.lf = 0.002; } if (S.sfr.on) { q = S.sfr.flash * a; if (q > 0.02) { c = C(w1 > 0.5 ? '#fff0c8' : '#f8f2ff'); L_FAR(S.sfr.fx, 30, c, q * 0.6); L_RIM(c, 0.85 * a, S.sfr.flash, S.sfr.flash, S.sfr.flash); } return; }
  if (S.lf < 0.001) return;
  t = S.lf; q = PUL(t) * a; f = FLA[S.lfi]; c = C(w1 > 0.5 ? '#fff0c8' : '#f8f2ff'); if (q > 0.02) L_FAR(f[0], 30, c, q * 0.6); L_RIM(c, 0.85 * a, PUL(t), PUL(t - 0.16), PUL(t - 0.34));
}
/* the far thundercloud: the shared storm front in flat paper tones, only where sky shows; S.dfa fades sun and moon out behind it */
var SKYMASK = new Uint8Array(128 * 64);
function FRONT(S, M, w3, T, dt) { var f = S.sfr || (S.sfr = STORMF.make({ id: 'campfireridge', x0: 0, x1: 128, y1: 40, top: 0, base: 22, ground: 31, size: 'wide', free: [20, 80], light: 1, from: 1, levels: 6, haze: 0 })), x, y, i, j, c; STORMF.step(f, smooth01(S.Ld[11], 0, 0.45), T); S.dfa = S.dfa === undefined ? (f.on ? 0 : 1) : clamp(S.dfa + (f.on ? -dt : dt) / 1.5, 0, 1); if (!f.on) return; for (y = 0, j = 0; y < 40; y++) for (x = 0, i = pI(0, y); x < 128; x++, i++, j++) SKYMASK[j] = B[i] === M.sky ? 1 : 0;
  c = [1, 2, 3, 4, 5].map(function (n) { return PCOL('th' + n, S, w3); }); STORMF.draw(f, fb, 128, 64, w3, [PCOL('sky', S, w3)], c, SKYMASK); }
function POST(k, S, M) {
  var Q = S.W, P = S.P, G = S.G, w3 = k.w3, T = S.T, dt = k.dt, i, j, x, y, u, a, c, q, o, n, dk = 1 - w3[0], wn = w3[2], w1 = w3[1], off = W3.strip; EDGE = EDGE_; if (!CAP) TABLES(M);
  /* thick snow on every upper edge; on the tent it slides off now and then */
  u = smooth01(S.sno, 0.35, 1); if (u > 0.01) L_CAP(C(w1 > 0.5 ? '#ece4fc' : wn > 0.5 ? '#c4d4fc' : '#fbfdff'), u, S.tsn);
  u = Q[4] * w3[0] * 0.3; if (u > 0.01) L_RIM([255, 244, 224], u, 1, 1, 1);
  pins(k, S, M.sky, 60, 9, 40, '#e8f2ff'); u = Q[0] * smooth01(wn, 0.6, 1);
  if (u > 0.02) { L_MW(M.sky, [190, 206, 255], u); S.ss = (S.ss + dt) % 9; if (S.ss < 1.6) { q = S.ss / 1.6; for (i = 0; i < 15; i++) { a = m_sin(q * PI) * (1 - i / 15) * u; x = 104 - q * 34 + i; y = 4 + q * 15 - i * 0.5; pm(x, y, M.sky, '#ffffff', a); if (i < 5) pm(x, y + 1, M.sky, '#ffffff', a * 0.6); } } }
  FRONT(S, M, w3, T, dt);
  LAKE(S, M, w3, Q, dk);
  /* now and then light slides down the waterfall */
  q = (T * 0.11) % 1; u = (0.25 + 0.75 * smooth01(q, 0, 0.15) * (1 - smooth01(q, 0.35, 0.6))) * (1 - G[3] * 0.4) * (1 - Q[7]); c = C(w1 > 0.5 ? '#ffd890' : '#ffffff'); for (y = 39; y < 50; y++) for (x = 11; x < 23; x++) if (B[pI(x, y)] === M.fah || y === 48 && B[pI(x, y)] === M.lk && x > 12 && x < 21) blend((y * W + x) * 3, c, u * 0.8);
  /* lit windows of train and hut lie on the water */
  if (dk > 0.3 && Q[7] < 0.5) { x = m_round(S.trx - 30); for (i = 5; i < 20; i++) if (i % 5 !== 4 && x - i >= 0 && x - i < 42) pm(x - i, 49, M.lk, '#ffdc90', 0.55 * dk); pm(46, 51, M.lk, '#ffd880', 0.4 * dk); }
  x = S.trx - 31; if (x > 1 && x < 41) PLUME(T, x, 44, 39, 0.4, 1.4, 0.7, -5 + k.wf * 4, '#ffffff', 1, 2.9); PLUME(T, 49.5, 35, 27, 0.4, 1.3, (0.5 + 0.2 * w1) * (1 - Q[7]) * (1 - 0.6 * G[4]), 1 + k.wf * 9, dk > 0.5 ? '#c8c0dc' : '#ffffff', 4, 2.4);
  u = Q[6] * w1; if (u > 0.03) L_BEAM([255, 232, 150], u, T);
  if (Q[6] > 0.02) L_SUN(S, Q[6] * (0.32 * w3[0] + 0.14 * w1 + 0.3 * wn));
  /* a pool of light wanders over the far ridges under plain grey cloud */
  u = Q[1] * w3[0] * 0.3; if (u > 0.01) for (y = 24; y < 50; y++) for (x = 0; x < W; x++) { q = DD[B[pI(x, y)]]; if (q < 0.95 || q > 3.05) continue; a = 1 - m_abs(x - ((T * 5 + 20) % 190 - 30) + (y - 36) * 0.5) / 17; if (a > 0) blend((y * W + x) * 3, [255, 250, 226], u * m_min(1, a * 2)); }
  /* long shadows from the low sun on the left, shorter ones from the moon */
  u = (Q[0] + Q[6] * 0.8 + Q[5] + Q[9] * 0.7 + Q[3]) * w1 * 0.3; if (u > 0.02) for (n = 0; n < 3; n++) { q = [[31, 58, 5], [77, 58, 1], [99, 58, 15]][n]; for (i = 0; i < 24; i++) for (j = -q[2]; j <= q[2]; j++) { x = q[0] + j + i; y = q[1] + m_floor(i * 0.16); if (x > 127 || y > 63 || !GRM[B[pI(x, y)]]) continue; if (j > -q[2] || i === 0) { a = u * (1 - i / 26) / (q[2] > 3 ? 5 : 1.6); o = (y * W + x) * 3; fb[o] *= 1 - a; fb[o + 1] *= 1 - a; fb[o + 2] *= 1 - a * 0.7; } } }
  u = Q[7] * w3[0]; if (u > 0.02 && u < 0.985) L_VEIL(M, smooth01(u, 0, 0.9));
  if (Q[7] > 0.02) L_FOG(C(PCOL('mi1', S, w3)), Q[7], T);
  if (!off) FLASH(S, M, dt, Q, w1);
  /* rainbow opposite the sun, only by day after rain; the sun stays out of the picture as long as it stands */
  if (WET[WXN[S.wi]]) { if (P[S.wi] > 0.5) S.wet = true; } else if (S.wet && P[2] + P[8] + P[9] + P[10] < 0.15) { S.wet = false; if (w3[0] > 0.8 && (S.wi === 0 || S.wi > 4 && S.wi < 7) && S.rbt < 0) S.rbt = E7; }
  q = S.wet && w3[0] > 0.6 || S.rbt >= 0; S.sunk = ap(S.sunk, q ? 1 : 0, dt / (q ? 3 : 14));
  if (S.rbt >= 0) { S.rbt += dt; q = !(S.wi === 0 || S.wi === 5 || S.wi === 6) || w3[0] < 0.7; if (q) S.rbv = m_max(0, S.rbv - dt * 0.2); else S.rbv = m_min(S.rbv + dt * 0.18, smooth01(S.rbt, 0, 6) * (1 - smooth01(S.rbt, 80, 90))); if (S.rbt > 91 || q && S.rbv <= 0) { S.rbt = -1; S.rbv = 0; } else L_BOW(S.rbv); }
  FIRELIGHT(k, S, M, w3, Q); STEAMS(k, S, M, dk, Q); SPARKS(k, S, Q); FALL(k, S, M, dk);
}
function FIRELIGHT(k, S, M, w3, Q) {
  var T = S.T, n = 1 + 0.07 * m_sin(T * 1.9) + 0.05 * m_sin(T * 4.3 + 1) + 0.4 * S.flr, F = S.fi, dk = 1 - w3[0], u = (0.12 + m_min(1.05, F)) * n * (0.2 * w3[0] + 0.86 * w3[1] + 1.1 * w3[2]) * (1 - 0.3 * Q[3]), R = 34 + 26 * m_min(1.1, F) + 8 * S.flr, x, y, c, o, d, a;
  if (dk > 0.2 && F > 0.2) L_CAST(0.3 * dk * m_min(1, F), 0.5 + 0.5 * m_sin(T * 1.9)); L_FIRE(u, R, 1 - Q[7]); warm(FX + S.wd * 6, 46, m_round(13 + 13 * m_min(1.1, F)), 0.26 * u, '#ff7a2c'); COALS(S, M, T);
  /* in fog the fire hangs as a ball of light */
  a = Q[7] * n * (0.35 * w3[0] + 0.5 * dk); if (a > 0.02) { c = C(w3[0] > 0.5 ? '#ffd49c' : '#ffb468'); for (y = 12; y < 62; y++) for (x = 26; x < 89; x++) { d = DD[B[pI(x, y)]]; if (d > 4.85) continue; o = 1 - m_sqrt((x - FX) * (x - FX) + (y - 43) * (y - 43)) / 31; if (o > 0) blend((y * W + x) * 3, c, a * m_min(0.9, o < 0.3 ? o * 1.3 : 0.2 + o * 0.8)); } }
  a = 0.3 + 0.7 * dk; if (S.lm > 0.05) { warm(S.lx, 38, 17, 0.24 * S.lm * a, '#ffa040'); /* the open door lights the grass in front */ for (y = 57; y < 64; y++) for (x = 83 - (y - 57); x < 116 + (y - 57); x++) if (GRM[B[pI(x, y)]]) blend((y * W + x) * 3, [255, 180, 90], S.lm * 0.32 * dk * (1 - (y - 57) / 9) * clamp(1.3 - m_abs(x - 99) / 16, 0, 1)); }
}
function STEAMS(k, S, M, dk, Q) { /* blue smoke of the fire, breath of the kettle and the mug, hiss of wet stones */
  var T = S.T, F = S.fi, wd = S.wd, c = dk > 0.5 ? (Q[7] > 0.5 ? '#a89c9c' : '#a8a4cc') : Q[7] > 0.5 ? '#b4bccc' : '#ffffff', w = dk > 0.5 ? '#dcdcf0' : '#ffffff', st = S.stm, h = m_min(1, F), y0 = 52 - 21 * h * (1 - 0.4 * wd), b;
  PLUME(T, FX + 1 + wd * 12, y0, wd > 0.4 ? y0 - 20 : -3 + 12 * Q[1] + 32 * Q[11], 1.1 + 0.6 * S.puf + 0.5 * w3d(k), 4.6 + 2 * S.puf + 1.6 * w3d(k), S.smo * (0.8 + 0.15 * S.puf) * (dk > 0.5 ? 0.6 : 1) * (1 - 0.35 * wd), 3 + k.wf * 14 + wd * 34, c, 0, 4.4, dk > 0.5 ? '#7c78a8' : '#a8bedf');
  if (st > 0.03) { b = 0.5 + 0.5 * m_sin(T * 0.9); PLUME(T, FX - 6, 55, 55 - 18 - 12 * st, 1.2, 4.5, st * (0.45 + 0.3 * b), -3 + k.wf * 8, w, 2, 99); PLUME(T, FX + 5, 55, 55 - 22 - 10 * st, 1.2, 5, st * (0.75 - 0.3 * b), 4 + k.wf * 8, w, 5, 99); }
  b = S.bo2; if (F > 0.2 || b > 0.05) PLUME(T, S.kx - 7, 39, 32 - 10 * b, 0.4 + 0.5 * b, 1.4 + 2.2 * b, 0.45 + 0.4 * b, -3 * (1 - wd) + wd * 9 - 2 * b, w, 3, 99);
  PLUME(T, 31, 46, 38, 0.3, 1.2, 0.42 * (1 - 0.7 * Q[4] - 0.7 * Q[8]), 1 + wd * 7, w, 6, 99);
}
function SPARKS(k, S, Q) {
  var dt = k.dt, i, q, x, a, u, F = S.fi, wet = S.P[2] + S.P[8] + S.P[10]; S.ea += dt * 5.5 * m_max(0, F - 0.26) * (1 + 1.6 * S.wd); while (S.ea > 1) { S.ea--; SPARK(S, 0); }
  for (i = 0; i < 44; i++) { q = S.em[i]; if (q.a >= q.l) continue; q.a += dt; q.vx *= 1 - dt * 0.9; q.vy *= 1 - dt * 1.2; q.y += (q.vy - (6.5 + q.b * 4) * (1 - 0.5 * S.wd)) * dt; q.x += (q.vx + k.wf * 6 + S.wd * (18 + 16 * S.gu)) * dt; x = q.x + m_sin(q.a * 1.4 + q.ph) * 1.8; a = m_min(1, (q.l - q.a) * 0.9); if (wet > 0.5) q.a += dt * 0.6; u = q.a < q.l * 0.45 ? '#ffe08c' : q.a < q.l * 0.75 ? '#ffa048' : '#f06838'; if (x > 126 || x < 1 || q.y < 1) { q.a = q.l; continue; } if (x < 62 && q.y < 18) a *= 0.6; px(x, q.y, u, a); if (S.wd > 0.3) { px(x - 1, q.y, u, a * 0.8); px(x - 2, q.y, u, a * 0.4); } else if (q.b > 0.6) px(x, q.y + 1, u, a * 0.6); }
}
function dryAt(x, y) { return y > 35 && x > 86 && x < 113 && y < 57; }
function FALL(k, S, M, dk) {
  var P = S.P, G = S.G, dt = k.dt, i, j, r, x, y, a, sl = P[4] * 0.8 + P[10] * 0.3 + 0.06, am = P[2] * 0.42 + P[8] + P[4] * 0.85 + P[10] * 0.22, hi = C(dk > 0.5 ? '#b4d4ec' : '#ffffff'), sh = C(dk > 0.5 ? '#0c1c34' : '#4c6c90'), len = m_round(3 + 4 * P[8] + P[4]), T = S.T, D, q, off = W3.strip;
  /* threads of water run off every ridge in the downpour, less in the storm */
  a = G[8] + 0.4 * G[4]; if (a > 0.05) for (i = 0; i < 8; i++) { x = [6, 23, 40, 55, 68, 75, 34, 9][i]; q = [41, 41, 34, 44, 45, 45, 38, 53][i]; for (y = q; y < q + [7, 6, 9, 4, 6, 6, 7, 6][i]; y++) if (((y - T * 14 + i * 3) % 6 + 6) % 6 < 3.6) pd2(x + (y - q > 3 ? 1 : 0), y, i === 7 ? 4.1 : 3.01, hi, 0.75 * a); }
  if (!off) RAIN(S, dt, am, sl, len, hi, sh, P); if (!off) SNOWF(k, S, P[3] + P[10] * 0.3, T); if (!off) HAIL(S, dt, P, hi);
  if (G[9] > 0.01) { r = w1c(k); for (i = 0; i < 130; i++) { q = S.hp[i]; x = q[0] - FX; if (q[2] > G[9] || q[1] < gy(q[0]) + 1 || x * x / 130 + (q[1] - 58) * (q[1] - 58) / 9 < 1) continue; pd2(q[0], q[1], 4.75, r[0], 1); if (i % 2) pd2(q[0] + 1, q[1], 4.75, r[1], 1); } }
  /* drips from crane and tent; ice in the sleet; a rush off the tent in the downpour */
  a = P[2] + P[10] * 0.7 + P[8]; if (a > 0.1 && !off) for (i = 0; i < 9; i++) { q = T * 0.8 + hsh(i * 3.7); q -= m_floor(q); if (hsh(i * 9.1) > a) continue; x = [67, 73, 82, 84, 86, 113, 115, 117, 70][i]; y = i < 2 ? 32 : i === 8 ? 47 : 46; y = m_round(y + q * q * (56 - y)); pd2(x, y, 99, hi, 0.95); pd2(x, y + 1, 99, hi, 0.95); }
  if (P[8] > 0.05 && !off) for (i = 0; i < 6; i++) { x = [80, 82, 84, 115, 117, 119][i]; for (y = 46; y < 58; y++) if (((y - T * 30 + i * 4) % 9 + 9) % 9 < 5) pd2(x + (y > 51 ? (i < 3 ? -1 : 1) : 0), y, 99, hi, 0.8 * P[8]); }
  if (G[10] > 0.1) for (i = 0; i < 13; i++) { x = i < 4 ? [67, 72, 74, 75][i] : i < 9 ? 80 + (i - 4) * 1.6 : i < 13 ? 113 + (i - 9) * 1.7 : 66 + (i - 13) * 7; q = m_round(G[10] * (1.6 + hsh(i * 3.1) * (i < 4 ? 3 : 4))); for (j = 0; j < q; j++) pd2(x, (i < 4 ? 32 : i < 13 ? 46 : 47) + j, 99, dk > 0.5 ? '#ccd8f0' : '#ffffff', 0.9); }
  if (G[3] > 0.5) SLIDE(S, G[3]);
  for (i = S.sp2.length - 1; i >= 0; i--) { q = S.sp2[i]; q.t += dt; if (q.rg) { if (q.t > 0.4) { S.sp2.splice(i, 1); continue; } a = 1 - q.t / 0.4; r = m_round(1 + q.t * 5); pd2(q.x - r, q.y, 5.4, hi, a * 0.7); pd2(q.x + r, q.y, 5.4, hi, a * 0.7); pd2(q.x, q.y - 1, 5.4, hi, a * 0.6); continue; } q.vy += 90 * dt; q.x += q.vx * dt; q.y += q.vy * dt; if (q.t > 0.8 || q.y > 63) { S.sp2.splice(i, 1); continue; } pd2(q.x, q.y, 99, '#ffffff', 0.9); }
}
function RAIN(S, dt, am, sl, len, hi, sh, P) { var i, j, r, x, y, D; for (i = 0; i < 80; i++) { r = S.rn[i]; if (!r.on && r.y > 0 && am < 0.01) continue; r.y += dt * (62 + 34 * P[8] + 24 * P[4]) * r.s; r.x += dt * sl * 70; if (r.y > 66) { if (r.on && r.d && rU() < 0.7) { y = rR(57, 63); if (r.x > 22) S.sp2.push({ x: r.x, y: y, vx: E7, vy: E7, t: E7, rg: 1 }); } r.y = -6 - rU() * 10; r.x = rR(-30 * sl - 6, 130); r.on = rU() < am; } if (!r.on) continue; D = r.d ? 99 : 2.9;
  for (j = 0; j < len; j++) { x = r.x - sl * j; y = r.y - j; if (D > 3 && dryAt(x, y)) continue; if (y < 18 && x < 62 && i % 2) continue; pd2(x + 1, y, D, sh, 0.16); pd2(x, y, D, hi, (r.d ? 0.72 : 0.4) * (j > len - 3 ? 0.55 : 1)); } } }
function SNOWF(k, S, am, T) { var i, r, x, q, dt = k.dt, P = S.P; if (am < 0.005 && !S.anyf) return; S.anyf = false; for (i = 0; i < 48; i++) { r = S.fk2[i]; r.y += dt * (4 + r.d * 5) * (1 + P[10] * 1.6); r.x += dt * (k.wf * 9 + P[10] * 4); if (r.y > 65) { r.y = -3 - rU() * 6; r.x = rR(-10, 128); r.on = rU() < am; } if (!r.on) continue; S.anyf = true; x = r.x + m_sin(T * 0.8 + r.ph) * 2.2; if (dryAt(x, r.y) || m_abs(x - FX) < 9 && r.y > 26) continue; q = r.d > 0.5; pd2(x, r.y, q ? 99 : 2.9, '#ffffff', 0.95); if (q) { pd2(x + 1, r.y, 99, '#ffffff', 0.95); pd2(x, r.y + 1, 99, '#f0f4ff', 0.9); pd2(x + 1, r.y + 1, 99, '#d8e2f8', 0.9); } } }
function HAIL(S, dt, P, hi) { /* hail drums on tent, stump and kettle, spits in the fire, bounces, lies */
  var i, r, x, y, a; for (i = 0; i < 18; i++) { r = S.hs[i]; if (!r.on) { r.w -= dt; if (r.w < 0) { r.w = rR(0.2, 1); if (rU() < P[9]) { r.on = true; r.y = rR(-24, -3); r.x = rR(18, 126); r.b = 0; r.v = 78; r.vx = rR(-2, 5); a = m_abs(r.x - 99); r.g = a < 19 ? 24 + a * 1.1 : r.x > 25 && r.x < 36 ? 50 : m_abs(r.x - 69) < 4 ? 38 : rR(57, 62); } } continue; }
    r.y += r.v * dt; r.x += r.vx * dt; if (r.b) r.v += 150 * dt; if (r.y >= r.g && r.v > 0) { if (m_abs(r.x - FX) < 7 && r.g > 55) { r.on = false; S.puf = m_max(S.puf, 0.5); SPARK(S, 1); SPARK(S, 1); continue; } if (r.b > 1) { r.on = false; continue; } r.b++; r.v = r.b === 1 ? -44 : -26; r.vx = rR(-14, 16); r.y = r.g; if (r.g < 52) { r.vx = r.x < 99 && r.x > 60 ? rR(-24, -14) : rR(12, 24); r.g = 60; r.b = 1; } }
    x = r.x; y = r.y; if (r.v > 60) pd2(x, y - 2, 99, hi, 0.35); pd2(x, y, 99, '#ffffff', 1); pd2(x + 1, y, 99, '#ffffff', 1); pd2(x, y + 1, 99, '#eef6ff', 1); pd2(x + 1, y + 1, 99, '#b8c8e8', 1); } }
function SLIDE(S, g) { /* a slab of snow lets go of the tent, slides to the eave and falls in a heap; a bough drops its load */
  var u = S.sli / 1.6, x, y, i, j, c = '#ffffff', d = '#c8d8f8'; if (u < 1) { u = u * u; for (i = 0; i < 9; i++) { x = 98 - (i + u * 24) * 0.95; y = 25 + (i + u * 24) * 1.02; if (x < 80) { x = 79 - (i % 3); y = 46 + (u - 0.55) * 30 + i % 4; } if (y > 58) y = 57; pd2(x, y - 1, 99, c, 1); pd2(x, y, 99, c, 1); pd2(x - 1, y, 99, d, 1); pd2(x + 1, y - 1, 99, c, 1); } }
  if (S.sli > 0.9) { u = smooth01(S.sli, 0.9, 1.6) * (1 - smooth01(S.sli, 9, 19)); for (i = -5; i < 6; i++) { j = m_round((3.4 - m_abs(i) * 0.55 + 0.4 * torn(i + 30)) * u); for (y = 0; y < j; y++) pd2(80 + i, 58 - y, 99, y === j - 1 ? c : '#e4ecff', 1); } }
  if (S.sli > 0.95 && S.sli < 1.1 && S.sp2.length < 12) for (i = 0; i < 3; i++) S.sp2.push({ x: 80 + rR(-4, 4), y: 56, vx: rR(-16, 16), vy: rR(-26, -8), t: E7, rg: 0 });
  u = S.bou / 1.3; if (u < 1) for (i = 0; i < 12; i++) { x = 117 + (i * 5) % 9 + (i % 3) * u; y = 22 + u * u * 36 + (i * 7) % 6 - 3 * u; pd2(x, y, 4.5, c, 1 - u * 0.4); pd2(x, y + 1, 4.5, d, 1 - u * 0.4); } }
function w1c(k) { return k.w3[1] > 0.5 ? ['#ffe4c8', '#c8a8b8'] : k.w3[2] > 0.5 ? ['#dce6ff', '#a4b4dc'] : ['#ffffff', '#dce8fc']; }
function w3d(k) { return k.w3[0]; }
