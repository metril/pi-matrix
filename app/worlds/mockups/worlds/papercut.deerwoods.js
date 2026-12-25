/* Deer Woods: a glade in a forest of layered paper. Fixed: a big front trunk with its canopy on each side, three sheets of trees behind each other left and right, a coral beech on the right with the owl's bough, a hazel thicket on the high left bank, a stream that comes from the notch in the far wood and runs to the front, open sky in the wide gap above it.
   Cast: T the stag, D the doe, B the bold fawn (orange, white spots), Y the shy fawn (rose, big ears), O the old hind (silver, torn ear); a fox, a badger, a hare, an owl.
   Day sun and moon stand in the gap, the evening sun sinks in the notch at the end of the stream. */
var E7 = 1e-7, IDS = ['T', 'D', 'B', 'Y', 'O'], SMALL = ['fx', 'bg', 'hr'], SUN = [[89, 13], [74.5, 37.5], [89, 13]];
/* s sky, g light, f far trees, n nearest trees, m meadow, w water, o overcast [near, far], c thundercloud or fair clouds */
var SC = {
  clear: [{ s: '#fff0b8', g: '#fffff0', f: '#b4e4a0', n: '#2c8c6c', m: '#a0d87c', w: '#6cccd0' }, { s: '#ffac68', g: '#fff0b0', f: '#c87c70', n: '#2c3c5c', m: '#b88868', w: '#ffb888' }, { s: '#2858a8', g: '#e4f4ff', f: '#3c7ca4', n: '#0c2c4c', m: '#4c94a0', w: '#6cace0' }],
  partly: [{ s: '#84ccf8', g: '#ffffff', f: '#98d4b4', n: '#1c7c80', m: '#98dc74', w: '#58acec', c: ['#ffffff', '#b8d4f0'] }, { s: '#74bcc4', g: '#ffe0a8', f: '#7c98a4', n: '#243c64', m: '#90a07c', w: '#a4ccc4', c: ['#ffd4a4', '#d08c8c'] }, { s: '#3064bc', g: '#dcf0ff', f: '#4078b0', n: '#10284c', m: '#5088a4', w: '#5c98d4', c: ['#a0c4ec', '#6890cc'] }],
  windy: [{ s: '#b4f0ec', g: '#fffcd0', f: '#c8e084', n: '#3c8c4c', m: '#cce06c', w: '#54c8d0', c: ['#ffffff', '#9cdce0'] }, { s: '#f87448', g: '#ffe084', f: '#b44c58', n: '#3c2048', m: '#b8644c', w: '#f89460', c: ['#ffc064', '#a83c58'] }, { s: '#50489c', g: '#f0dcff', f: '#545ca0', n: '#18204c', m: '#5c78a4', w: '#7c84cc', c: ['#a898dc', '#7468b8'] }],
  cloudy: [{ s: '#e8f0e8', g: '#ffffff', f: '#b0c8b8', n: '#44806c', m: '#9cc094', w: '#b0d0d0', o: ['#b8c4c4', '#d2dcd8'] }, { s: '#f4e098', g: '#fff6c8', f: '#8c9494', n: '#2c3c54', m: '#8c947c', w: '#c4c0a0', o: ['#646c88', '#8c90a0'] }, { s: '#8494b4', g: '#dce8f8', f: '#506c8c', n: '#142840', m: '#4c7484', w: '#6c8cac', o: ['#2c3c5c', '#445878'] }],
  fog: [{ s: '#f0f4e8', g: '#ffffff', f: '#c4dac4', n: '#6ca08c', m: '#b8d6b0', w: '#d4e4e0' }, { s: '#f8bca0', g: '#fff0d0', f: '#d89c94', n: '#64506c', m: '#c8a08c', w: '#f0c0a8' }, { s: '#6c94a4', g: '#ffe0b0', f: '#5c8498', n: '#18344c', m: '#608c98', w: '#7ca4b0' }],
  rain: [{ s: '#c4dcf4', g: '#f0f8ff', f: '#7cb0b8', n: '#1c6470', m: '#64b08c', w: '#80b4e0', o: ['#8ca8c8', '#a8c4e0'] }, { s: '#a4c0e8', g: '#e8f0ff', f: '#5c7ca0', n: '#142c50', m: '#507c84', w: '#7ca0cc', o: ['#3c5080', '#5c74a4'] }, { s: '#4c84cc', g: '#c8e4ff', f: '#2c5c94', n: '#081c3c', m: '#2c6480', w: '#4c84c0', o: ['#1c3868', '#2c5088'] }],
  downpour: [{ s: '#b4ece0', g: '#e4fff4', f: '#5ca49c', n: '#14544c', m: '#4c9c78', w: '#94d4c8', o: ['#4c8088', '#74a8a4'] }, { s: '#9ce0b0', g: '#e4ffd8', f: '#3c7c7c', n: '#082c38', m: '#2c6c5c', w: '#64a894', o: ['#1c444c', '#346468'] }, { s: '#38a894', g: '#b4ffe8', f: '#1c6464', n: '#041c24', m: '#185850', w: '#389080', o: ['#0c3438', '#185050'] }],
  hail: [{ s: '#e8faff', g: '#ffffff', f: '#90c8d4', n: '#2c6c90', m: '#8cd0b8', w: '#9cd8f0', o: ['#6c98cc', '#9cc4e8'] }, { s: '#ffc89c', g: '#fff0d0', f: '#8c80a8', n: '#28285c', m: '#7c8c9c', w: '#d0a8b4', o: ['#484c8c', '#7470a8'] }, { s: '#90b8f0', g: '#f0f8ff', f: '#4874b4', n: '#0c1c48', m: '#4884ac', w: '#74a4e0', o: ['#203c78', '#385ca0'] }],
  sleet: [{ s: '#dce8e4', g: '#f8fff8', f: '#9cb8bc', n: '#3c6470', m: '#90b0a4', w: '#a4c0c8', o: ['#8ca4ac', '#b0c4c8'] }, { s: '#f8c4a8', g: '#ffe8d8', f: '#8c8c9c', n: '#2c3448', m: '#7c888c', w: '#b89ca4', o: ['#505c70', '#788494'] }, { s: '#a0b8c0', g: '#e4f4f4', f: '#4c6c7c', n: '#101c2c', m: '#486470', w: '#6c8c9c', o: ['#28384c', '#40586c'] }],
  snow: [{ s: '#dce8ff', g: '#ffffff', f: '#b4cae8', n: '#4c7ca8', m: '#a4c8d0', w: '#74a4d8' }, { s: '#b8a4e0', g: '#ffe0c8', f: '#8c8cc4', n: '#2c346c', m: '#8c90bc', w: '#7c78bc' }, { s: '#5878d0', g: '#e4ecff', f: '#5478c4', n: '#101c54', m: '#5c7cc0', w: '#3c58b0' }],
  lightning: [{ s: '#fff0cc', g: '#fffff0', f: '#a8ccac', n: '#2c6c80', m: '#a8cc84', w: '#b0d8d0', c: ['#5484b8', '#3c6498', '#80b4dc', '#c0e4f4', '#2c4878'] }, { s: '#ffac4c', g: '#fff0a0', f: '#a87468', n: '#242c50', m: '#a88058', w: '#f4a868', c: ['#a05078', '#70386c', '#e07c7c', '#ffc49c', '#44245c'] }, { s: '#3c5494', g: '#dcecff', f: '#345c84', n: '#0c1c38', m: '#3c6c80', w: '#4c78b0', c: ['#4c5c9c', '#34407c', '#7484c4', '#b4c4f0', '#1c2450'] }],
  storm: [{ s: '#f8f0a8', g: '#ffffe0', f: '#749494', n: '#1c4450', m: '#5c8c74', w: '#8cb0a4', o: ['#50647c', '#74889c'] }, { s: '#ff6c3c', g: '#ffd080', f: '#6c4c60', n: '#14142c', m: '#54505c', w: '#b86454', o: ['#2c2440', '#54384c'] }, { s: '#a8d4a0', g: '#e8ffe0', f: '#2c5458', n: '#041018', m: '#2c5450', w: '#5c8c80', o: ['#0c1c28', '#24404c'] }] };
/* all tables run clear, cloudy, rain, snow, storm, windy, partly, fog, downpour, hail, sleet, lightning */
var GS = [[0.75, 0.95, 0.6], [0.4, 0.9, 0.55], [0.4, 0.9, 0.6], [0.5, 0.9, 0.55], [0.7, 0.95, 0.75], [0.6, 0.95, 0.6], [0.5, 0.95, 0.6], [0.35, 0.8, 0.5], [0.4, 0.85, 0.7], [0.5, 0.95, 0.7], [0.4, 0.85, 0.65], [0.6, 0.95, 0.65]],
  /* plans: deer [x or [from, to], what, facing, far]; small ones [x or range, what, facing]; owl what */
  PL = [ /* day */
  { T: [39, 'proud', 1], D: [98, 'sip', -1], B: [[17, 115], 'race', 1], Y: [[17, 115], 'race', 1], w: 'doze' },
  { D: [22, 'groom', 1], B: [53, 'nuzzle', -1], O: [100, 'graze', -1], fx: [[-20, 146], 'trot', 1], w: 'doze' },
  { T: [97, 'shake', -1], D: [23, 'lie', 1], Y: [50, 'lie', 1], w: 'doze' },
  { T: [101, 'scrape', -1], B: [[17, 27], 'bounce', 1], fx: [[46, 56], 'mouse', 1], w: 'doze' },
  { D: [23, 'lie', 1], Y: [45, 'lie', 1], hr: [108, 'crouch', -1], w: 'hide' },
  { T: [46, 'brave', -1], B: [[90, 109], 'leafchase', 1], w: 'sway' },
  { D: [22, 'graze', 1], B: [[49, 58], 'follow', 1], Y: [104, 'graze', -1], w: 'doze' },
  { D: [24, 'listen', 1], Y: [51, 'listen', 1], T: [94, 'far', -1, 1], w: 'doze' },
  { D: [20, 'huddle', 1], B: [[52, 58], 'stomp', 1], T: [103, 'brave', -1], w: 'hide' },
  { T: [44, 'shake', 1], D: [102, 'huddle', -1], Y: [20, 'crouch', 1], w: 'hide' },
  { O: [21, 'huddle', 1], Y: [[53, 58], 'slip', 1], fx: [98, 'sit', -1], w: 'doze' },
  { T: [27, 'gaze', 1], Y: [53, 'gaze', 1], D: [107, 'gaze', -1], w: 'look' },
  /* dusk */
  { T: [46, 'bellow', 1], B: [19, 'graze', 1], D: [103, 'lie', -1], w: 'look' },
  { O: [27, 'lie', 1], B: [52, 'listen', 1], hr: [110, 'sit', -1], w: 'look' },
  { D: [25, 'huddle', 1], Y: [47, 'lie', 1], fx: [[88, 110], 'prowl', 1], w: 'look' },
  { T: [46, 'proud', 1], Y: [17, 'lie', 1], hr: [[88, 112], 'hop', 1], w: 'look' },
  { O: [22, 'lie', 1], B: [45, 'lie', 1], hr: [108, 'crouch', -1], w: 'hide' },
  { T: [46, 'brave', 1], fx: [[88, 110], 'mouse', 1], Y: [20, 'crouch', 1], w: 'sway' },
  { D: [49, 'drink', 1], B: [18, 'graze', 1], T: [97, 'stand', -1], w: 'look' },
  { D: [22, 'groom', 1], Y: [53, 'nuzzle', -1], T: [94, 'far', -1, 1], w: 'look' },
  { T: [20, 'stand', 1], Y: [[52, 58], 'stomp', 1], D: [104, 'huddle', -1], w: 'hide' },
  { O: [103, 'shake', -1], B: [[20, 57], 'dash', 1], w: 'hide' },
  { D: [21, 'huddle', 1], B: [[53, 58], 'slip', 1], bg: [[90, 108], 'dig', 1], w: 'look' },
  { O: [27, 'gaze', 1], B: [53, 'gaze', 1], D: [107, 'gaze', -1], w: 'look' },
  /* night */
  { D: [24, 'sleep', 1], Y: [46, 'sleep', 1], bg: [[88, 110], 'dig', 1], w: 'hunt' },
  { D: [24, 'sleep', 1], B: [46, 'sleep', 1], fx: [[88, 112], 'prowl', 1], w: 'look' },
  { O: [25, 'lie', 1], B: [47, 'sleep', 1], T: [99, 'drink2', -1], w: 'look' },
  { T: [46, 'proud', 1], Y: [20, 'sleep', 1], fx: [103, 'curl', -1], w: 'hunt' },
  { D: [23, 'lie', 1], B: [45, 'lie', 1], hr: [108, 'crouch', -1], w: 'hide' },
  { T: [28, 'brave', -1], B: [56, 'crouch', -1], fx: [100, 'sit', -1], w: 'sway' },
  { T: [36, 'graze', 1], hr: [[86, 112], 'hop', 1], w: 'look' },
  { T: [30, 'listen', 1], Y: [54, 'listen', 1], w: 'look' },
  { O: [21, 'huddle', 1], Y: [[52, 58], 'stomp', 1], T: [103, 'brave', -1], w: 'hide' },
  { T: [44, 'shake', 1], Y: [20, 'crouch', 1], bg: [[90, 108], 'dash', 1], w: 'hide' },
  { D: [25, 'lie', 1], B: [48, 'lie', 1], bg: [[90, 108], 'dig', 1], w: 'look' },
  { T: [27, 'gaze', 1], B: [53, 'gaze', 1], O: [107, 'gaze', -1], w: 'look' }],
  WETW = [0, 0, 1, 0, 1, 0, 0, 0, 1, 0.4, 0.6, 0], FLOODW = [0, 0, 0.22, 0, 0.35, 0, 0, 0, 1, 0.05, 0.1, 0], COVW = [0, 0, 0, 1, 0, 0, 0, 0, 0, 0.3, 0.42, 0], CAPW = [0, 0, 0, 1, 0, 0, 0, 0, 0, 0.12, 0.7, 0], LEAFN = [4, 3, 0, 0, 24, 30, 5, 1, 0, 20, 0, 1];

/* ---- papers: depth of every sheet ---- */
var MATS = { sky: 0, sk1: 0.01, sk2: 0.02, sun: 0.2, fc2: 0.52, fc1: 0.5, ov2: 0.6, ov1: 0.7, th4: 0.62, th3: 0.62, th1: 0.62, th2: 0.62, th5: 0.62, b0: 0.9, b1: 1, b2: 1.5, ac: 1.9, ac2: 1.95, b3: 2, bow: 2.05, gf: 2.1, gm: 2.2, gn: 2.3, gl: 2.31, wt: 2.35, wl: 2.36, hz: 2.5, hz2: 2.6, rs: 2.9, ghk: 5.2, ghl: 5.25, fr: 6, fr2: 6.05, fr3: 6.4 };
var OWN = { Tc: '#d44c2c', Td: '#a03634', Tl: '#ffdcac', Ta: '#6c3040', Dc: '#f09c58', Dd: '#c47050', Dl: '#fff4dc', Bc: '#ff8038', Bd: '#cc5834', Bl: '#fffbe8', Yc: '#c07488', Yd: '#905470', Yl: '#ffe0d8', Oc: '#a4acc8', Od: '#747ca4', Ol: '#f4f6ff', ey: '#2c1834', no: '#3c2038',
  Fc: '#ff7c2c', Fl: '#fff8ec', Fd: '#5c2c40', Gc: '#8c94ac', Gd: '#343050', Gl: '#ffffff', Hc: '#d8ac7c', Hd: '#a87c60', Hl: '#fff4e0', Wc: '#b47c5c', Wd: '#7c5050', Wl: '#ffe8c4', Wy: '#ffd840' };
var mats = {}, pal = {}, gl = {}, ANIM = {};
(function () {
  var nm, h, q;
  for (nm in OWN) { MATS[nm] = 4.2; ANIM[nm] = 1; }
  for (nm in MATS) mats[nm] = [MATS[nm], '#ffffff', '#ffffff', '#ffffff', { g: MATS[nm] < 0.3 ? 1 : MATS[nm] < 0.8 ? 0.1 : ANIM[nm] ? 0 : MATS[nm] < 1.2 ? 0.5 : MATS[nm] < 2.05 ? 0.26 : MATS[nm] < 2.4 ? 0.2 : 0.03 }];
  for (nm in OWN) { q = mats[nm][4]; q.nc = 1; if (!/^[TDBYO]c$|^Ta$|^[FGHW]c$/.test(nm)) q.nr = 1; if (/^(ey|no|.l|Wy)$/.test(nm)) q.ns = 1; }
  ['sky', 'sk1', 'sk2', 'sun', 'th1', 'th2', 'th3', 'th4', 'th5', 'wt', 'wl', 'gf', 'gm', 'gn', 'gl', 'ov1', 'ov2', 'fc1', 'fc2'].forEach(function (n) { mats[n][4].nc = 1; mats[n][4].nr = 1; });
  ['sky', 'sk1', 'sk2', 'sun', 'th1', 'th2', 'th3', 'th4', 'th5', 'wl'].forEach(function (n) { mats[n][4].ns = 1; }); mats.fr2[4].nr = mats.ghl[4].nr = mats.hz2[4].nr = 1; mats.fr2[4].nc = 1;
  WXN.forEach(function (wx, n) {
    var P = pal[wx] = {}, e, o, c, i, dull = [0, 0.1, 0.12, 0.02, 0.2, 0, 0, 0.1, 0.16, 0.03, 0.14, 0.02][n];
    function put(nm, c) { (P[nm] || (P[nm] = ['#ffffff', '#ffffff', '#ffffff']))[h] = hx(c); }
    for (h = 0; h < 3; h++) {
      e = SC[wx][h]; o = e.o || [mix(e.s, e.f, 0.35), mix(e.s, e.f, 0.18)]; c = SC.lightning[h].c;
      put('sky', e.s); put('sk1', mix(e.s, e.g, 0.16)); put('sk2', mix(e.s, e.g, 0.34)); put('sun', n === 0 || n === 5 || n === 6 || h === 1 && (n === 9 || n === 11) ? mix(e.g, '#ffffff', h === 1 ? 0.25 : 0.5) : n === 3 && h === 1 ? mix(e.s, e.g, 0.6) : mix(e.s, e.g, 0.8)); /* a fading disc is never darker than its halo */
      put('ov1', o[0]); put('ov2', o[1]); i = n === 6 || n === 5 ? e.c : [mix(e.s, e.g, 0.5), mix(e.s, e.f, 0.4)]; put('fc1', i[0]); put('fc2', i[1]);
      for (i = 0; i < 5; i++) put('th' + (i + 1), c[i]);
      put('b0', mix(e.f, e.s, 0.55)); put('b1', mix(e.f, e.s, 0.28)); put('b2', mix(e.f, e.n, 0.16)); put('b3', mix(e.f, e.n, 0.44)); put('bow', mix(e.f, e.n, 0.62));
      put('ac', mix(mix(['#ff8c64', '#ff8058', '#f070a0'][h], e.f, 0.12 + dull), e.n, [0.02, 0.26, 0.34][h])); put('ac2', mix(mix(['#ffb478', '#ffa868', '#ff98b0'][h], e.f, 0.12 + dull), e.n, [0, 0.2, 0.3][h]));
      put('gf', mix(e.m, e.g, [0.34, 0.3, 0.2][h])); put('gm', mix(e.m, e.g, 0.08)); put('gn', mix(e.m, e.n, 0.3)); put('gl', mix(e.m, e.g, [0.3, 0.34, 0.2][h]));
      put('wt', e.w); put('wl', mix(e.w, e.g, 0.5)); put('hz', mix(e.f, e.n, 0.6)); put('hz2', mix(e.f, e.n, 0.42)); put('rs', mix(mix('#9c94b0', e.f, 0.3), e.n, [0.1, 0.4, 0.4][h])); put('ghk', mix(e.m, e.n, 0.72)); put('ghl', mix(e.m, e.n, 0.52));
      put('fr', mix(e.f, e.n, 0.96)); put('fr2', mix(e.f, e.n, 0.8)); put('fr3', mix(mix(e.f, e.n, 0.86), '#ff9c74', 0));
      for (nm in OWN) put(nm, mix(nm === 'Ta' ? ['#6c3040', '#5c2c3c', '#f0dcb8'][h] : OWN[nm], e.n, nm === 'Wy' ? 0 : [dull * 0.6, 0.18, nm === 'Ta' ? 0.1 : 0.22][h]));
    }
    gl[wx] = { x: [SUN[0][0] + 0.01, SUN[1][0] + 0.01, SUN[2][0] + 0.01], y: [SUN[0][1] + 0.01, SUN[1][1] + 0.01, SUN[2][1] + 0.01], r: 74.01, c: [SC[wx][0].g, SC[wx][1].g, SC[wx][2].g], s: GS[n] };
  });
  for (nm in mats) for (h = 0; h < 3; h++) mats[nm][h + 1] = pal.clear[nm][h];
})();

/* ---- ground and stream ---- */
function gy(x) { return x < 71 ? 51 + 6 * smooth01(x, 26, 60) : 57 - 4 * smooth01(x, 84, 116); }
var WC = new Float32Array(64), WH = new Float32Array(64), WFL = new Float32Array(64), WFR = new Float32Array(64), GYT = new Float32Array(200), NOI = new Float32Array(W * H), ANGD = new Uint8Array(W * H), ANGK = new Uint8Array(W * H), DSTD = new Float32Array(W * H), DSTK = new Float32Array(W * H), LEN_ = new Float32Array(64), OVN = new Float32Array(1024), ready = false;
function vn(x, y) { var i = m_floor(x), j = m_floor(y), u = x - i, v = y - j; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); function h(a, b) { return hsh(a * 1.37 + b * 7.91 + 3); } return (h(i, j) * (1 - u) + h(i + 1, j) * u) * (1 - v) + (h(i, j + 1) * (1 - u) + h(i + 1, j + 1) * u) * v; }
function TABLES() {
  var x, y, i, a, b; ready = true;
  for (y = 0; y < 64; y++) { i = y - 43; WC[y] = 73.5 - 2.2 * m_sin(i * 0.42) + (y > 55 ? (y - 55) * 0.35 : 0); WH[y] = i < 0 ? 0 : 1.4 + i * 0.36 + m_max(0, i - 9) * 0.52; WFL[y] = y < 51 ? 0 : (y - 50) * 4.2; WFR[y] = y < 51 ? 0 : (y - 50) * 2.4; LEN_[y] = m_pow(clamp(1 - y / 50, 0, 1), 1.4); }
  for (x = -36; x < 164; x++) GYT[x + 36] = gy(x);
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; NOI[i] = clamp(0.62 * vn(x / 7, y / 2.6) + 0.38 * vn(x / 2.6 + 9, y / 1.6), 0.001, 0.999);
    a = x - SUN[0][0]; b = y - SUN[0][1]; ANGD[i] = clamp(m_round((Math.atan2(b, a) / TAU + 1) % 1 * 510), 0, 255); DSTD[i] = m_sqrt(a * a + b * b); a = x - SUN[1][0]; b = y - SUN[1][1]; ANGK[i] = clamp(m_round((Math.atan2(b, a) / TAU + 1) % 1 * 510), 0, 255); DSTK[i] = m_sqrt(a * a + b * b); }
  for (i = 0; i < 1024; i++) OVN[i] = 2.2 * m_sin(i * TAU / 128 * 1) + 1.6 * m_sin(i * TAU / 1024 * 23 + 1) + (hsh(m_floor(i / 5) % 205) - 0.5) * 1.6 + (hsh(m_floor(i / 11) % 94 + 300) - 0.5) * 2;
}

/* ---- sheets of trees: drawn once, kept as rows of runs, laid down again every frame with their own lean ---- */
function leaf(x, y, a, l, w, m) { var c = m_cos(a), s = m_sin(a); zp([[x, y], [x + c * l * 0.45 - s * w, y + s * l * 0.45 + c * w], [x + c * l, y + s * l], [x + c * l * 0.45 + s * w, y + s * l * 0.45 - c * w]], m); }
function fringe(pts, a0, l, w, m, sd, st) { /* pointed leaves along a line */ var i, j, n, d, u, x, y, k = 0; for (i = 0; i + 1 < pts.length; i++) { d = m_sqrt(m_pow(pts[i + 1][0] - pts[i][0], 2) + m_pow(pts[i + 1][1] - pts[i][1], 2)); n = m_max(1, m_round(d / (st || 3))); for (j = 0; j < n; j++, k++) { u = j / n; x = pts[i][0] + (pts[i + 1][0] - pts[i][0]) * u; y = pts[i][1] + (pts[i + 1][1] - pts[i][1]) * u; var a = a0 + (hsh(k * 3.3 + sd) - 0.5) * 1.5, q = l * (0.7 + 0.6 * hsh(k * 5.1 + sd)); leaf(x, y, a, q, w, m); zl(x - m_cos(a) * 3, y - m_sin(a) * 3, x + m_cos(a) * q * 0.45, y + m_sin(a) * q * 0.45, m); } } }
function trunk(x, w, y0, y1, m, fl) { for (var y = y0; y < y1; y++) { var f = y > y1 - 7 ? m_pow((y - y1 + 7) / 7, 2) * (fl || 2) : 0; zr(m_round(x - f), y, m_round(w + 2 * f), 1, m); } }
function sheet_(fn) { var K = B, D0 = DD, buf = new Uint8Array(ST * 72), rows = [], x, y, m, s; B = buf; fn(); B = K; for (y = 0; y < H; y++) { x = 0; while (x < W) { m = buf[pI(x, y)]; s = x; while (x < W && buf[pI(x, y)] === m) x++; if (m) rows.push(y, s, x, m); } } return Int16Array.from(rows); }
function lay(R, sh) { /* sh: lean at the top, in px */ var i, n = R.length, y, a, b, p, m, s; for (i = 0; i < n; i += 4) { y = R[i]; s = m_round(sh * LEN_[y]); a = R[i + 1]; b = R[i + 2]; a = a <= 0 ? 0 : a + s; b = b >= W ? W : b + s; if (a < 0) a = 0; if (b > W) b = W; m = R[i + 3]; p = y * ST + PO; for (a += p, b += p; a < b; a++) B[a] = m; } }
var SH = null;
function SHEETS(M) {
  SH = {};
  SH.b2 = sheet_(function () { var m = M.b2;
    trunk(30, 2, 0, 46, m); trunk(36, 2, 0, 45, m, 1); trunk(45, 2, 6, 46, m); zl(46, 24, 51, 17, m); zl(37, 21, 33, 14, m);
    zp([[14, 0], [51, 0], [52, 6], [47, 11], [40, 14], [30, 19], [14, 24]], m); fringe([[51, 1], [51, 8], [45, 13], [37, 17], [27, 21]], 1.0, 7, 2, m, 1, 4.5);
    trunk(108, 2, 6, 46, m, 1); zp([[103, 0], [128, 0], [128, 22], [112, 14], [106, 9], [102, 4]], m); fringe([[102, 0], [102, 6], [106, 11], [112, 15]], 2.2, 7, 2, m, 5, 4.5); });
  SH.ac = sheet_(function () { var a = M.ac, b = M.ac2; /* the coral beech: three uneven tiers of pointed leaves */ trunk(117, 3, 14, 50, a, 2); zl(118, 34, 109, 27, a, 2); zl(118, 28, 111, 21, a, 1);
    zr(97, 21, 22, 1, a); zr(108, 22, 11, 1, a); leaf(98.5, 21.5, 2.9, 5, 1.5, a);
    [[[121, 8], [117, 10], [113, 14], [115, 15.6], [119, 17], [128, 18], [128, 8]], [[121, 20], [114, 22.4], [107, 26], [103.6, 30.4], [109, 30], [116, 31.6], [123, 33], [128, 32], [128, 19]]].forEach(function (p) { zp(p, a); });
    [[117, 11, 2.7], [114, 14, 2.2], [116, 16, 1.7], [120, 17, 2.1], [108, 25, 2.9], [105, 28, 2.3], [109, 30, 1.8], [114, 31, 2.2], [119, 32, 1.5], [116, 23, -2.6]].forEach(function (q, i) { leaf(q[0], q[1], q[2], 6 + i % 3, 1.9, a); });
    leaf(119, 12, 2.6, 7, 1.5, b); leaf(115, 26, 2.5, 7, 1.5, b); leaf(121, 26, 2.2, 6, 1.4, b); });
  SH.b3 = sheet_(function () { var m = M.b3;
    trunk(20, 4, 0, 51, m, 3); trunk(39, 3, 0, 50, m, 2); zl(41, 28, 48, 21, m, 2); zl(22, 30, 30, 22, m, 2);
    zp([[0, 0], [43, 0], [43, 6], [36, 10], [24, 15], [12, 22], [0, 27]], m); fringe([[43, 0], [43, 6], [35, 11], [24, 16], [12, 22], [3, 26]], 1.1, 8, 2.2, m, 21, 5); leaf(47, 22, 0.2, 6, 1.6, m); leaf(47, 22, -1.2, 5, 1.5, m);
    zp([[106, 0], [128, 0], [128, 13], [116, 9], [108, 4]], m); fringe([[105, 0], [109, 5], [118, 10]], 2.1, 8, 2.1, m, 27, 5); });
  SH.hz = sheet_(function () { var m = M.hz, l = M.hz2; /* hazel thicket: stems fan out of one root, boughs arch over a hollow */
    [[12, 51, 8, 36], [15, 51, 27, 35]].forEach(function (s) { zl(s[0], s[1], (s[0] + s[2]) / 2 - 1, (s[1] + s[3]) / 2 - 3, m, 2); zl((s[0] + s[2]) / 2 - 1, (s[1] + s[3]) / 2 - 3, s[2], s[3], m, 2); });
    zp([[4, 38], [8, 32], [17, 28], [28, 29], [38, 32], [46, 37], [36, 36], [22, 34], [12, 36], [6, 42]], m); fringe([[45, 37], [36, 36], [25, 35], [14, 36], [6, 41]], 1.2, 7, 2, m, 31, 5); fringe([[6, 34], [15, 29], [26, 29], [37, 32]], -0.9, 7, 2, m, 37, 5.5);
    leaf(10, 34, 0.1, 7, 1.5, l); leaf(19, 31, 0.3, 7, 1.5, l); leaf(29, 32, 0.4, 7, 1.5, l); });
  SH.fr = sheet_(function () { var m = M.fr, l = M.fr2, y;
    for (y = 0; y < 64; y++) { var f = m_pow(m_max(0, (y - 44) / 20), 2) * 6, a = 7 + m_sin(y * 0.09) + f, b = 6 + 0.9 * m_sin(y * 0.08 + 2) + f; zr(0, y, m_round(a), 1, m); zr(m_round(128 - b), y, 14, 1, m); if (y > 14) { zr(2, y, 1, 1, l); zr(125, y, 1, 1, l); } if (y > 34) zr(5, y, 1, 1, l); }
    zp([[0, 0], [34, 0], [33, 3], [24, 6], [12, 10], [0, 14]], m); [[5, 18, 12, 12.4], [12, 12.4, 22, 8.4], [22, 8.4, 31, 5.6]].forEach(function (q) { zl(q[0], q[1], q[2], q[3], m, 2); }); zp([[0, 0], [28, 0], [24, 6], [16, 10.6], [8, 15], [0, 19]], m); zl(31, 6, 38, 2.6, m); zl(36, 3.4, 39, 5, m); zl(17, 11, 21, 14.6, m); fringe([[37, 3], [31, 6], [22, 9], [12, 13]], 1.0, 7, 2.2, m, 41, 5); zl(6, 26, 12, 21, m, 2); leaf(12, 21, -0.3, 7, 1.8, m); leaf(11, 22, 0.8, 6, 1.7, m);
    zp([[112, 0], [128, 0], [128, 10], [119, 6]], m); fringe([[112, 0], [120, 6]], 2.1, 7.5, 2.1, m, 47, 5); });
  SH.lo = sheet_(function () { var m = M.ghk, l = M.ghl, i; /* the lowest sheet in front: broad fern leaves right, a plain bank left */
    zh(function (x) { return x < 60 ? 60.6 + m_pow(clamp((x - 20) / 30, 0, 1), 2) * 6 : 70 - 8 * smooth01(x, 100, 122); }, m);
    for (i = 0; i < 6; i++) leaf(121 - i * 1.6, 65, -1.1 - i * 0.32, 11 - (i % 2) * 2, 1.8, i % 2 ? m : l); });
}

/* ---- the deer ---- */
var HEAD = { /* side views looking right: up, level, down, straight down; then front. The neck meets the head at [x, y] */
  a: { u: [['......cn', '....cccc', '..cckccl', '.ccccll.', 'ccccl...', '.ccc....'], 1, 4], l: [['.ccc....', 'cccccc..', 'cckcccc.', 'cccccccn', '.clllll.', '..ll....'], 1, 3], d: [['.ccc..', 'ccccc.', 'cckcc.', 'ccccccn', '.lcccnn', '..lll..'], 1, 1], v: [['.cccc', 'ccccc', 'cckcc', '.cccc', '.lccc', '.lcc.', '..nn.'], 1, 1], f: [['.ccccc.', 'ccccccc', 'ckcccKc', 'ccccccc', '.lcccl.', '.lnnnl.', '..lll..'], 3, 3] },
  f: { u: [['....cn', '.ccccc', 'cckccl', 'ccccl.', '.cc...'], 1, 3], l: [['.ccc..', 'ccccc.', 'cckccn', 'cccccl', '.lll..'], 1, 3], d: [['.ccc.', 'ccccc', 'cckcc', '.cccn', '..ll.'], 1, 1], v: [['.ccc', 'cccc', 'ckcc', '.ccc', '.lcn'], 1, 1], f: [['.ccc.', 'ccccc', 'kcccK', 'ccccc', '.lnl.'], 2, 2] } };
/* antlers in the frame of the head, x forward, y up: near beam, far beam */
var ANT = [[[0, 0], [-3, 2.4], [-5.6, 6], [-6, 9.4], [-4.8, 12.6]], [[2, 0], [4.4, 2.6], [6.4, 6], [6.6, 9.4], [5.4, 12.6]]], TIN = [[-1.4, 1.2, 1.2, 4.4], [-5.2, 5, -1.8, 8], [-6, 8.4, -9.4, 11], [3.6, 1.6, 6.6, 3.2], [6.2, 5.6, 3, 8.4], [6.6, 8.4, 9.8, 11]];
var SPEC = {
  T: { wt: 0.9, z: 1, h: 'a', leg: 9.5, nl: 9, nb: 4, nt: 2.2, ear: 4, sp: 18, ant: 1, mane: 1, body: [[-10, -1.4], [-9, -3.6], [-5, -4.2], [0, -3.4], [4, -4.4], [8, -4], [10, -1], [9.6, 2.4], [6.6, 4.6], [1, 3.8], [-4, 2.4], [-7, 3.2], [-10, 2]] },
  D: { wt: 0.5, z: 1, h: 'a', leg: 9.5, nl: 8.4, nb: 3, nt: 1.7, ear: 4.6, sp: 18, body: [[-9.4, -1.4], [-8.4, -3.4], [-5, -4], [0, -3], [4, -3.4], [7, -3.4], [8.8, -1], [8.4, 2], [6, 3.6], [1, 3.2], [-4, 2.2], [-6.6, 3], [-9.4, 2]] },
  O: { wt: 1.2, z: 1, h: 'a', leg: 9, nl: 8, nb: 2.8, nt: 1.7, ear: 4.6, torn: 1, sp: 13, body: [[-9.6, -0.8], [-8.6, -3.2], [-5.6, -3.8], [-1, -2], [3, -3.2], [6.6, -3.6], [8.6, -1], [8.2, 2], [6, 3.6], [1, 4], [-4, 2.8], [-6.6, 3], [-9.6, 2]] },
  B: { wt: 0.1, z: 0.62, h: 'f', leg: 7.4, nl: 5.2, nb: 2, nt: 1.3, ear: 3.4, sp: 25, spots: 1, body: [[-9.4, -1.6], [-8, -4], [-4, -4.4], [0, -3.6], [4, -4], [8, -4], [9.6, -1], [9, 2.4], [6, 4], [1, 3.4], [-4, 2.4], [-7, 3.4], [-9.6, 2]] },
  Y: { wt: 0.35, z: 0.6, h: 'f', leg: 7.2, nl: 4.8, nb: 1.9, nt: 1.3, ear: 4.8, sp: 23, spots: 2, body: [[-9, -1.4], [-8, -3.6], [-4, -4.4], [0, -4], [4, -3.8], [7, -3.6], [9, -1], [8.4, 2.4], [6, 3.8], [1, 3.4], [-4, 2.4], [-7, 3.2], [-9, 2]] } };
/* pose: 0 lying, 1 pitch, 2 neck, 3 neck length, 4 head pitch, 5 facing the viewer, 6 ears, 7 crouch, 8 front hoof, 9 body shiver, 10 ear turn */
var NP_ = 11, REST = [0, 0, 1.05, 1, 0.1, 0, 1, 0, 0, 0, 0], PTS = []; (function () { for (var i = 0; i < 16; i++) PTS.push([0.1, 0.1]); })();
function MD_(id, M) { return { c: M[id + 'c'], d: M[id + 'd'], l: M[id + 'l'], a: M.Ta, k: M.ey, K: M.ey, n: M.no }; }
var DMAT = null, TX = 0.1, TY = 0.1, TF = 1.1, TP = 0.1; /* where the deer in hand stands: x, y of its middle, facing, pitch */
function dx_(u) { return TX + u * TF; }
function LIMB(ux, vy, fx, fy, a, b, bend, t1, t2, m1, m2) { /* two bones from the hip to the hoof, in the deer's own frame */
  var x = fx - ux, y = fy - vy, d = m_sqrt(x * x + y * y), q, h, kx, ky, X0, X1, X2, up;
  if (d > a + b - 0.05) d = a + b - 0.05; q = (a * a - b * b + d * d) / (2 * d); h = m_sqrt(m_max(0, a * a - q * q)); up = m_max(0.01, m_sqrt(x * x + y * y)); kx = ux + x / up * q + bend * h * y / up; ky = vy + y / up * q - bend * h * x / up;
  X0 = dx_(ux); X1 = dx_(kx); X2 = dx_(fx); zl(X0, vy, X1, ky, m1, t1); zl(X1, ky, X2, fy, m1, t2); zr(m_round(X2 - (t2 > 1 ? 0.5 : 0)), m_round(fy), t2, 1, m2);
}
function POLY(src, z, cy, m) { var i, n = src.length, p; for (i = 0; i < n; i++) { p = PTS[i]; p[0] = dx_(src[i][0] * z); p[1] = cy + src[i][1] * z - src[i][0] * z * TP; } var q = PTS.slice(0, n); zp(q, m); }
function EAR(x, y, a, l, w, m, li) { var c = m_cos(a), s = -m_sin(a); zp([[x - s * w * 0.5, y + c * w * 0.5], [x + c * l * 0.5 - s * w, y + s * l * 0.5 + c * w], [x + c * l, y + s * l], [x + c * l * 0.5 + s * w, y + s * l * 0.5 - c * w]], m); zl(x, y, x + c * l * 0.9, y + s * l * 0.9, m); if (li !== undefined) zs(m_round(x + c * l * 0.55), m_round(y + s * l * 0.55), li); }
function ANTLERS(x, y, f, hp, front, m) { var b, i, p, q, c = m_cos(hp), s = m_sin(hp); function P(u, v) { return [x + (u * c + v * s) * f, y - (v * c - u * s)]; } if (front) { f = 1; x -= 1; } for (b = 0; b < 2; b++) for (i = 0; i < 4; i++) { p = P(ANT[b][i][0], ANT[b][i][1]); q = P(ANT[b][i + 1][0], ANT[b][i + 1][1]); zl(p[0], p[1], q[0], q[1], m, i < 3 ? 2 : 1); } for (i = 0; i < 6; i++) { p = P(TIN[i][0], TIN[i][1]); q = P(TIN[i][2], TIN[i][3]); zl(p[0], p[1], q[0], q[1], m, 1); } }
var GAIT = [0, 0.5, 0.25, 0.75], GALL = [0.05, 0.18, 0.55, 0.68];
function FOOT(a, i, z, run, out) { /* hoof of leg i (0 hind near, 1 hind far, 2 front near, 3 front far) from its resting place */
  var st = (run ? 30 : 17) * z, p = (a.ds / st + (run ? GALL : GAIT)[i]) % 1, du = run ? 0.4 : 0.62, A = st * du / 2, u; if (p < du) { out[0] = A - 2 * A * p / du; out[1] = 0; } else { u = (p - du) / (1 - du); out[0] = -A + 2 * A * u * u * (3 - 2 * u); out[1] = (run ? 4 : 2.6) * z * m_sin(u * PI); } out[0] *= a.gw; out[1] *= a.gw; }
var FT = [0.1, 0.1], HUX = [-7, -5.4, 5.6, 7.2], FTX = [-8.4, -5.6, 5.8, 8], JF = [[-15, 6], [-13, 7], [13, 7], [15, 5]], JT = [[-9, 8], [-7, 8.5], [6, 3.5], [8, 3]];
function DEER(a, S, M) {
  var s = SPEC[a.id], P = a.P, z = s.z * a.zf, ad = s.h === 'a', f = a.fs, ly = P[0], G = a.gyv, m = DMAT[a.far ? 'F' : a.id], hf = a.far ? m.d : M.ey, lg = s.leg * a.zf, T_ = 4 * z, cy = G - (lg + T_) * (1 - ly) - (T_ - 0.6) * ly + P[7] * z * 2 - a.lift, i, u, v, hx1, hy1, k, hd, w, ha, fc, jx, jy, na = P[2], e, sp, lp = a.jp, jb, nl = s.nl * a.zf * P[3], thin, far = a.far;
  TX = a.x + P[9]; TF = m_abs(f) < 0.32 ? (f < 0 ? -0.32 : 0.32) : f; TP = P[1] + a.sl; TY = cy; thin = z < 0.8;
  /* legs of the far side first */
  jb = lp >= 0 ? m_sin(clamp(lp, 0, 1) * PI) : 0;
  function legp(i) {
    var hu = HUX[i] * z, hv = cy + (i < 2 ? 0.6 : 1.4) * z - hu * TP, gx, gyy, fu = FTX[i] * z, fv, near = i === 0 || i === 2, mm = near ? m.c : m.d, ex, ey, q;
    FOOT(a, i, z, a.run, FT); fu += FT[0]; gyy = (a.far ? G : gyat(a.x + fu * TF) + a.yo) - FT[1]; if (a.sink > 0) gyy += a.sink * (s.z < 0.8 ? 2.4 : 5);
    if (i === 2 && P[8] > 0.02) { q = m_sin(S.T * 5); fu += (2.6 + 2.4 * q) * P[8] * z; gyy -= (1.6 + 1.4 * q) * P[8] * z; }
    if (jb > 0) { q = lp < 0.5 ? smooth01(lp, 0, 0.45) : 1; ex = JT[i][0] + (JF[i][0] - JT[i][0]) * (i < 2 ? 1 - smooth01(lp, 0.55, 1) : smooth01(lp, 0.25, 0.7)); ey = JT[i][1] + (JF[i][1] - JT[i][1]) * (i < 2 ? 1 - smooth01(lp, 0.55, 1) : smooth01(lp, 0.25, 0.7)); fu += (ex * z - fu) * m_min(1, jb * 1.8); gyy += (cy + ey * z - gyy) * m_min(1, jb * 1.8); }
    if (ly > 0.62) return;
    if (i < 2) LIMB(hu, hv, fu, gyy, lg * 0.62, lg * 0.74, 1, thin ? 2 : near ? 4 : 3, thin ? 1 : 2, mm, near ? m.d : hf); else LIMB(hu, hv, fu, gyy, lg * 0.6, lg * 0.6, -1, thin ? 2 : near ? 3 : 2, thin ? 1 : 2, mm, near ? m.d : hf);
  }
  if (P[5] < 0.5 || true) { legp(1); legp(3); }
  /* tail and rump */
  zp([[dx_(-9 * z), cy - 2 * z], [dx_(-11.6 * z), cy - (a.run ? 4 : 0.5) * z], [dx_(-11 * z), cy + (a.run ? -2 : 2.4) * z], [dx_(-9 * z), cy + 1.4 * z]], m.l);
  POLY(s.body, z, cy, m.c);
  zr(m_round(dx_(-9 * z)) - (TF > 0 ? 0 : 1), m_round(cy - 1.4 * z + 9 * z * TP), thin ? 1 : 2, thin ? 2 : 3, m.l);
  if (!thin) zl(dx_(-1 * z), cy + 3 * z, dx_(6 * z), cy + (s.torn ? 3.6 : 3.4) * z - 6 * z * TP, m.l); 
  legp(0); legp(2);
  if (ly > 0.62) { /* folded legs */ u = m_round(G - (thin ? 1 : 2)); w = thin ? 1 : 2; zl(dx_(-7.6 * z), cy + 0.4 * z, dx_(-2.4 * z), cy + 2.4 * z, m.c, thin ? 3 : 4); zr(m_round(m_min(dx_(-6 * z), dx_(1.4 * z))), u + (thin ? 1 : 1), m_round(7.4 * z * m_abs(TF)), thin ? 1 : 1, m.d); zr(m_round(m_min(dx_(5 * z), dx_(12.4 * z))), u, m_round(7.4 * z * m_abs(TF)), w, m.c); zr(m_round(dx_(12.4 * z)) - 1, u + w - 1, 2, 1, m.d); }
  if (s.spots) for (i = 0; i < (s.spots > 1 ? 5 : 7); i++) { u = [-7, -4.4, -1.6, 1.4, 4.4, -5.6, 0][i] * z; v = [-1.6, -2.8, -1.4, -2.4, -1.2, 0.4, 0.6][i] * z; zs(m_round(dx_(u)), m_round(cy + v - u * TP), m.l); }
  /* neck */
  jx = 7 * z; jy = cy - 1.6 * z - 7 * z * TP; hx1 = jx + m_cos(na) * nl; hy1 = jy - m_sin(na) * nl; u = m_sin(na); v = m_cos(na); w = s.nb * a.zf; e = s.nt * a.zf;
  zp([[dx_(jx - u * w - v), jy - v * w + u], [dx_(hx1 - u * e), hy1 - v * e], [dx_(hx1 + u * e), hy1 + v * e], [dx_(jx + u * w * 0.9), jy + v * w * 0.9 + 1.4 * z]], s.mane ? m.d : m.c);
  if (s.mane) zl(dx_(jx + u * w * 0.7 + 0.4), jy + v * w * 0.7 + 2, dx_(jx + u * (w * 0.8) + v * 3), jy - u * 3 + v * w * 0.8, m.d, 2);
  else if (!thin) zl(dx_(jx + u * w * 0.7), jy + v * w * 0.7, dx_(hx1 + u * e * 0.6), hy1 + v * e * 0.6, m.l);
  /* head */
  fc = P[5] > 0.5 || m_abs(f) < 0.7; hd = HEAD[s.h]; k = P[4]; hd = fc ? hd.f : k < -0.22 ? hd.u : k < 0.42 ? hd.l : k < 1.05 ? hd.d : hd.v; ha = dx_(hx1); e = TF > 0;
  sp = hd[0]; u = m_round(e || fc ? ha - hd[1] : ha + hd[1] - sp[0].length + 1); v = m_round(hy1 - hd[2]); a.hx = ha; a.hy = v; a.hb = v + sp.length;
  w = [m_round(e || fc ? u + (fc ? 1 : 1) : u + sp[0].length - 2), v + (fc ? 1 : k > 1.05 ? 1 : 1)]; i = P[6]; na = s.ear * a.zf;
  if (s.ant && !far || s.ant) { if (!fc) { ANTLERS(w[0] + (e ? 1 : -1), w[1] - 1, e ? 1 : -1, fc ? 0 : clamp(k * 0.5, -0.5, 0.7), 0, m.a); } else ANTLERS(ha, v, 1, 0, 1, m.a); }
  if (fc) { EAR(u, v + 1.5, PI - 0.35 - 0.5 * i + P[10] * 0.3, na, 1.1, m.c, m.l); if (s.torn) { zl(u + sp[0].length - 1, v + 1, u + sp[0].length + 1, v, m.c, 2); } else EAR(u + sp[0].length - 1, v + 1.5, 0.35 + 0.5 * i + P[10] * 0.3, na, 1.1, m.c, m.l); }
  else { jb = -clamp(k, -0.4, 1.3); /* the ears go with the head */ v += 0; u = 1.75 + 0.9 * (1 - i) + P[10] * 0.35; u += jb; EAR(w[0] + (e ? -0.6 : 0.6), w[1], e ? u + 0.35 : PI - u - 0.35, na * 0.9, 1, m.d); if (s.torn) { zl(w[0], w[1], w[0] + (e ? 1 : -1) * m_cos(u) * 2.4, w[1] - m_sin(u) * 2.4, m.c, 2); zs(w[0] + (e ? 1 : -1) * m_round(m_cos(u - 0.5) * 3.6), w[1] - m_round(m_sin(u - 0.5) * 3.6), m.c); } else EAR(w[0], w[1], e ? u : PI - u, na, 1.1, m.c, m.l); }
  zsp(sp, a.bl > 0 ? { c: m.c, l: m.l, k: m.d, K: m.d, n: m.n } : m, m_round(e || fc ? ha - hd[1] : ha + hd[1] - sp[0].length + 1), m_round(hy1 - hd[2]), !e && !fc);
}
function gyat(x) { var i = x + 36, j; if (i < 0) i = 0; if (i > 198) i = 198; j = m_floor(i); return GYT[j] + (GYT[j + 1] - GYT[j]) * (i - j); }

/* ---- what each deer does in its place: targets for the pose ---- */
var TG = new Float64Array(NP_);
function POSE(a, S, k) {
  var t = a.t, s = m_sin(t * 0.9 + a.ph), w, i, q, act = a.md === 3 ? a.pl[1] : a.md === 1 ? 'rise' : 'go', fr = m_sin(S.T * 0.37 + a.ph * 2.1), V = TG; for (i = 0; i < NP_; i++) V[i] = REST[i];
  V[10] = m_sin(S.T * 1.7 + a.ph) > 0.6 ? 1 : 0;
  switch (act) {
    case 'go': V[2] = a.run ? 0.62 : 0.86; V[4] = 0.1; V[6] = a.run ? 0.2 : 0.8; break;
    case 'rise': V[2] = 1; break;
    case 'proud': case 'far': V[2] = 1.3; V[4] = 0; V[5] = fr > 0.45 ? 1 : 0; break;
    case 'stand': V[2] = 1.1; V[5] = fr > 0.6 ? 1 : 0; break;
    case 'listen': V[2] = 1.32; V[4] = -0.05; V[5] = fr > 0.7 ? 1 : 0; V[10] = m_sin(S.T * 1.3 + a.ph) > 0 ? 1 : -0.6; break;
    case 'gaze': V[2] = 1.3; V[4] = -0.3; V[6] = 1; break;
    case 'brave': V[2] = 0.95; V[4] = 0; V[6] = -0.1; V[1] = -0.03; V[7] = 0.2; break;
    case 'bellow': q = (t + 2.5) % 9; w = smooth01(q, 1.5, 2.6) * (1 - smooth01(q, 5.6, 6.6)); V[2] = 1.25 - 0.4 * w; V[4] = -0.1 - 0.4 * w; V[6] = 1 - 0.8 * w; V[3] = 1 + 0.12 * w; break;
    case 'graze': q = (t * 1 + a.ph) % 11; w = q < 8 ? 1 : 0; V[2] = w ? -1.02 + 0.05 * m_sin(t * 3) : 1.15; V[4] = w ? 1.3 : 0.1; V[3] = w ? 1.1 : 1; V[1] = w ? -0.06 : 0; V[7] = w ? 0.4 : 0; break;
    case 'drink': case 'drink2': q = (t + (act === 'drink' ? 0 : 1)) % 13; w = q < 9.5 ? 1 : 0; V[2] = w ? -0.86 + 0.03 * m_sin(t * 4) : 1.12; V[4] = w ? 1.2 : 0.05; V[3] = w ? 1.28 : 1; V[1] = w ? -0.12 : 0; V[7] = w ? 0.9 : 0; break;
    case 'sip': w = m_max(0, m_sin(t * 0.9)); V[2] = -0.86 + 0.2 * w + 0.03 * m_sin(t * 4); V[4] = 1.2; V[3] = 1.28 - 0.1 * w; V[1] = -0.12; V[7] = 0.9; break;
    case 'groom': w = m_sin(t * 0.5) > -0.6; V[2] = w ? 0.12 + 0.12 * m_sin(t * 2.6) : 1; V[4] = w ? 0.7 : 0.1; V[6] = 0.5; break;
    case 'nuzzle': V[2] = 0.86 + 0.06 * m_sin(t * 2.6); V[4] = 0; V[6] = 0.4; break;
    case 'lie': V[0] = 1; V[2] = 1.15 + 0.04 * s; V[4] = 0.1; V[5] = fr > 0.5 ? 1 : 0; break;
    case 'sleep': V[0] = 1; V[2] = 0.62 + 0.03 * s; V[4] = 0.78; V[3] = 0.95; V[6] = 0.35; V[10] = 0; break;
    case 'huddle': V[2] = 0.55 + 0.03 * s; V[4] = 0.5; V[6] = -0.2; V[7] = 0.5; break;
    case 'crouch': V[0] = a.id === 'B' || a.id === 'Y' ? 1 : 0; V[2] = 0.6; V[4] = 0.15; V[6] = -0.2; V[7] = 0.8; break;
    case 'shake': q = (t + 3) % 6; w = smooth01(q, 2, 2.4) * (1 - smooth01(q, 3.8, 4.3)); V[2] = 1.05 - 0.25 * w; V[4] = 0.1 + 0.3 * w; V[6] = w ? m_sin(t * 13) * 0.6 : 0.4; V[9] = 0; V[5] = w > 0.3 && m_sin(t * 9) > 0 ? 1 : 0; if (w > 0.3) V[5] = 0; V[2] += 0.16 * w * m_sin(t * 12); break;
    case 'scrape': q = t % 9; w = q < 3.4 ? 1 : 0; i = q >= 3.4 && q < 7.6 ? 1 : 0; V[8] = w; V[2] = i ? -1 + 0.05 * m_sin(t * 3) : w ? 0.35 : 1.15; V[4] = i ? 1.3 : w ? 0.7 : 0.05; V[3] = i ? 1.08 : 1; V[7] = i ? 0.4 : 0; V[1] = i ? -0.05 : 0; break;
    case 'stomp': case 'bounce': case 'follow': case 'slip': case 'race': case 'leapt': case 'dash': case 'leafchase': V[2] = 0.95; V[4] = 0; V[6] = 0.8; if (act === 'race') { V[2] = 0.36; V[6] = 0.2; } if (act === 'slip' && a.slp > 0) { V[1] = -0.3 * a.slp; V[7] = 1.6 * a.slp; V[2] = 1.3; V[6] = 0; } if (act === 'leafchase' && a.pz > 0) { V[2] = 1.35; V[4] = -0.3; } if (act === 'follow' && a.pz > 0) V[4] = -0.3; break;
  }
  if (S.fl > 0.2 && S.lit > 0.5 && act !== 'sleep') V[6] = 1;
}
/* ---- moving about: md 1 finishing, 2 on the way, 3 settled ---- */
function ap(v, t, d) { return v < t ? m_min(t, v + d) : m_max(t, v - d); }
function EDGES(S, a) { /* banks of the stream where this deer would cross */ var y = m_round(clamp(57 + a.yo, 44, 63)); return [WC[y] - WH[y] * (1 + 0.35 * S.flo) - WFL[y] * S.flo, WC[y] + WH[y] * (1 + 0.35 * S.flo) + WFR[y] * S.flo]; }
function STEP_(a, S, k) {
  var dt = k.dt, want = PL[S.sh][a.id] || (a.x < 71 ? OFF_L : OFF_R), r, tx, d, v, i, b, e, s = SPEC[a.id], L, J, act, hold = 0, q, sm = s.z < 0.8, wl;
  if (a.id === 'T' && want[3] !== a.far && !(a.x < -24 || a.x > 152)) want = [a.x < 70 ? -34 : 162, 'off', a.x < 70 ? -1 : 1, a.far];
  else if (a.id === 'T' && want[3] !== a.far) { a.far = want[3]; a.zf = a.far ? 0.72 : 1; a.x = want[0] > 64 ? 158 : -30; }
  if ((a.x < -24 || a.x > 152) && want[1] !== 'off') { q = want[0].length ? want[0][0] : want[0]; q = q > 71 ? 158 : -30; if (m_abs(a.x - q) > 60) a.x = q; }
  if (want !== a.pl && (want[1] !== a.pl[1] || String(want) !== String(a.pl))) { a.wt -= dt; if (a.wt <= 0) { a.pl = want; a.md = a.md === 2 ? 2 : 1; a.wt = s.wt || 0.3; a.pz = 0; a.slp = 0; } } else a.pl = want;
  r = a.pl[0]; act = a.pl[1]; a.t += dt; a.bl = m_sin(S.T * 0.8 + a.ph * 3) > 0.965 || a.md === 3 && act === 'sleep' ? 1 : 0; a.mv = 0; L = r.length ? [r[0], r[1]] : [r, r];
  if (a.md === 1 && a.P[0] < 0.12 && a.jp < 0) a.md = 2;
  if (a.md === 2) { tx = clamp(a.x, L[0], L[1]); if (m_abs(tx - a.x) < 0.3 && a.jp < 0) { a.md = 3; a.t = 0; tx = undefined; a.go = a.pl[2]; } v = s.sp; if (S.hurry) v *= 1.35; }
  if (a.md === 1 && a.jp >= 0) tx = a.j1; /* a leap once begun is finished */
  if (a.md === 3) {
    if (r.length) {
      v = act === 'race' ? 27 : act === 'dash' ? 26 : act === 'leafchase' ? 20 : act === 'follow' ? 7 : act === 'bounce' ? 9 : act === 'stomp' ? 6 : 9;
      if (act === 'slip') { a.slt += dt; q = a.slt % 4.4; a.slp = smooth01(q, 1.6, 1.9) * (1 - smooth01(q, 2.9, 3.5)); if (q > 2 && q < 3.6) v = 0; else if (q > 1.5 && q <= 2) v = 12; }
      if (act === 'leafchase' || act === 'follow') { a.slt += dt; q = a.slt % 3.6; a.pz = q > 2.2 ? 1 : 0; if (a.pz) v = 0; }
      if (act === 'race') { b = S.A[a.id === 'Y' ? 'B' : 'Y']; /* they turn together, so the hunter becomes the hunted */
        if (b.md === 3 && b.pl[1] === 'race') { a.go = S.rd; q = (b.x - a.x) * a.go; if (a.x * a.go >= (a.go > 0 ? L[1] : -L[0]) - 0.2 && a.jp < 0 && b.jp < 0) { S.rd = -a.go; a.go = S.rd; a.wq = 0.4; } else { e = a.go > 0 ? 37 : 46; if (q > 0 && q < e - 2) v = 18; else if (q > e + 2 || q <= 0 && q > -e + 2) v = 33; } } else { v = 14; if (a.x >= L[1] - 0.2) a.go = -1; if (a.x <= L[0] + 0.2) a.go = 1; S.rd = a.go; } }
      else { if (a.x >= L[1] - 0.2) { if (a.go > 0) a.wq = 0.9; a.go = -1; } if (a.x <= L[0] + 0.2) { if (a.go < 0) a.wq = 0.9; a.go = 1; } }
      a.wq = m_max(0, a.wq - dt); tx = a.go > 0 ? L[1] : L[0]; if (a.wq > 0) v = 0;
      if (v === 0 && a.jp < 0) tx = undefined;
    } else { d = a.pl[2]; if (d !== a.D) { a.D = d; } }
  }
  if (tx !== undefined) {
    d = tx > a.x ? 1 : -1; if (a.jp >= 0) d = a.D;
    if (a.md === 2 && a.jp < 0) { for (i = 0; i < 5; i++) { b = S.A[IDS[i]]; if (b === a || b.md !== 2 || b.far || a.far) continue; q = (b.x - a.x) * d; if (b.D === d ? q > 0 && q < 21 : q > 0 && q < 26 && IDS[i] < a.id) hold = 1; } if (a.hf > 0) { a.hf -= dt; hold = 0; } if (hold) { a.hd += dt; if (a.hd > 1.2) { a.hd = 0; a.hf = 1.5; } else v = 0; } else a.hd = 0; }
    if (d !== a.D && a.jp < 0) a.D = d;
    e = m_abs(a.fs - a.D) > 0.5; /* turning on the spot */
    if (!e || a.jp >= 0) {
      J = EDGES(S, a); wl = sm ? 5 : 7.5; b = d > 0 ? J[0] - wl : J[1] + wl; q = d > 0 ? J[1] + wl : J[0] - wl;
      if (a.jp < 0 && !a.far && v > 0 && J[1] - J[0] < 26 && (b - a.x) * d >= 0 && (b - a.x) * d < v * dt + 0.01 && (tx - (J[0] + J[1]) / 2) * d > 0) { a.jp = 0; a.j0 = a.x; a.j1 = q; a.jh = a.rz > 0.5 ? 5 : sm ? 8 : 9; }
      if (a.jp >= 0) { a.jp += dt / (sm ? 0.85 : 1); if (a.jp >= 1) { a.x = a.j1; a.jp = -1; a.ds += 6; } else { a.x = a.j0 + (a.j1 - a.j0) * a.jp; a.mv = 1; } }
      else if (v > 0) { q = m_min(m_abs(tx - a.x), v * dt); a.x += d * q; a.ds += q; a.mv = 1; }
    }
  }
  a.vv += ((a.mv ? v || 0 : 0) - a.vv) * m_min(1, dt * 8); a.run = sm ? a.vv > 15.5 : a.vv > 21; a.gw = ap(a.gw, a.mv ? 1 : 0, dt * 5); a.fs = ap(a.fs, a.D, dt * 4.4);
  e = a.md === 3 && act === 'race'; a.rz = ap(a.rz || 0, e ? 1 : 0, dt * 0.9); if (!a.far) a.zf = 1 - 0.28 * a.rz; /* far bank: smaller and higher */
  a.yo = ap(a.yo, a.far ? 0 : e ? 48 - gyat(a.x) : a.md === 2 && m_abs((tx === undefined ? a.x : tx) - a.x) > 9 ? -5 : 0, dt * 9);
  a.lift = a.jp >= 0 ? a.jh * 4 * a.jp * (1 - a.jp) : act === 'bounce' && a.md === 3 || act === 'stomp' && a.md === 3 ? 4 * m_abs(m_sin(a.ds * 0.36)) * (a.mv ? 1 : 0) : a.lift * 0.8;
  b = EDGES(S, a); q = m_round(57 + a.yo); e = a.far || a.jp >= 0 ? 0 : clamp(m_min(a.x - b[0], b[1] - a.x) / 7, 0, 1) * clamp(S.flo * 3 - 0.4, 0, 1); a.sink = ap(a.sink, e, dt * 3);
  a.gyv = a.far ? 44 : 0.5 * (gyat(a.x - 7 * s.z) + gyat(a.x + 7 * s.z)) + a.yo + a.sink * (sm ? 2.4 : 5); e = a.far ? 0 : clamp((gyat(a.x - 7 * s.z) - gyat(a.x + 7 * s.z)) / (14 * s.z), -0.3, 0.3) * (a.fs < 0 ? -1 : 1) * (1 - a.P[0]);
  if (a.jp >= 0) e += 0.42 * m_cos(a.jp * PI); a.sl += (e - a.sl) * m_min(1, dt * 11);
  POSE(a, S, k); q = 1 - m_exp(-dt * 5); if (a.P[0] > TG[0]) TG[2] = m_max(TG[2], 0.9); for (i = 0; i < NP_; i++) if (i !== 5) a.P[i] += (TG[i] - a.P[i]) * (i === 0 ? 1 - m_exp(-dt * 3.4) : i === 8 || i === 6 ? 1 - m_exp(-dt * 12) : q); a.P[5] = ap(a.P[5], TG[5], dt * 3.5); if (act === 'shake') a.P[2] += (TG[2] - a.P[2]) * 0.4;
}
var OFF_L = [-32, 'off', -1], OFF_R = [160, 'off', 1];

/* ---- small animals ---- */
var FX = { t0: ['..............d.d..', '..............ooo..', 'w............ookoo.', 'wwoo...oooooooowwwn', '.wwoooooooooooww...', '...ooooooooooow....', '......oo..o.oo.....', '......d..d..d..d...', '.....d...d..d...d..'],
    t1: ['..............d.d..', '..............ooo..', 'w............ookoo.', 'wwoo...oooooooowwwn', '.wwoooooooooooww...', '...ooooooooooow....', '......oo....oo.....', '.......dd...dd.....', '.......dd....dd....'],
    st: ['......d.d..', '......ooo..', '.....ookoo.', '.....oowwwn', '.....ooww..', '....oooww..', '...ooooow..', 'ww.ooooo...', 'wwooooo.o..', '..ooo..dd..'], cu: ['....ooooo...', '..ooooooooo.', '.ooooooood.d', '.oooooooooo.', 'oowwwwoodowd', '.oowwwwwwn..'],
    cr: ['w..................', 'wwo.....ooo...d.d..', '.wwooooooooo..ooo..', '...oooooooooookoo..', '......ooooooowwwwn.', '.....oo.d...ddd....'],
    up: ['..........d.d.', '..........ooo.', '........oookoo', '.......oowwwwn', '......oooww...', '.....ooooow.d.', '...ooooooo.d..', '..ooooooo.....', 'wwoo..do......', 'ww...dd.......'],
    dn: ['..ww..........', '..wwoo........', '....oo.ddd....', '....ooooo.....', '....ooooooo...', '......oooooo..', '.......oowoo..', '.......ddwkoo.', '.........wwwo.', '..........nwd.'],
    in: ['..ww......', '.www......', '.woo......', '..oo.dd...', '..oooo.d..', '..ooooo...', '...ooooo..', '...ooooow.'] },
  BG = { t0: ['...ggggggg......', '..ggggggggg.w...', '.ggggggggggwwww.', 'gggggggggggkkkw.', '.ggggggggggwwwwn', '..kkkkkkkkkkww..', '..kk..kk.kk.kk..'], t1: ['...ggggggg......', '..ggggggggg.w...', '.ggggggggggwwww.', 'gggggggggggkkkw.', '.ggggggggggwwwwn', '..kkkkkkkkkkww..', '...kkk....kkk...'], dg: ['...gggggg.......', '..ggggggggg.....', '.gggggggggggw...', 'ggggggggggggwww.', '.ggggggggggwkkww', '..kkkkkkkkkkwwwn', '..kk..kk..kk.ww.'] },
  HR = { st: ['....h.h.', '....h.h.', '....hhh.', '...hhkh.', '..hhhhhn', '.hhhhw..', 'whhhhw..', '.hhh.hh.'], cr: ['.........', '..hhh....', '...hhhhh.', '..hhhhkhn', '.hhhhhhw.', 'whhhhhw..', '.hhhh.hh.'], h1: ['....hhh....', '.....hhhhh.', '..hhhhhhkhn', 'whhhhhhww..', '.hhhhhw.hh.', 'hh.........'], up: ['...h.h.', '...h.h.', '...hhh.', '..hhkh.', '..hhhhn', '..hhw..', '..hhwh.', '..hhw..', '.hhhw..', 'whhhh..', '.hh.hh.'] };
var SW_ = { fx: [19, 17, 26], bg: [16, 13, 22], hr: [9, 24, 30] };
function CRIT(n, S, k, M) {
  var a = S.C[n], dt = k.dt, r, L, tx, d, v, act, q, sp = null, X, Y, up = 0, e, J, b, P, w, flip, kk = SW_[n], off = !PL[S.sh][n], want = PL[S.sh][n] || (a.x < 71 ? OFF_L : OFF_R);
  if ((a.x < -14 || a.x > 142) && want[1] !== 'off') { q = want[0].length ? want[0][1] > 140 ? a.x : want[0][0] : want[0]; q = q > 71 ? 146 : -18; if (m_abs(a.x - q) > 60) a.x = q; }
  if (want !== a.pl && String(want) !== String(a.pl)) { a.wt -= dt; if (a.wt <= 0 && a.air <= 0) { a.pl = want; a.md = 2; a.wt = 0.4; a.t = 0; } } else a.pl = want;
  r = a.pl[0]; act = a.md === 3 ? a.pl[1] : 'go'; L = r.length ? r : [r, r]; a.t += dt; a.mv = 0; v = off || S.hurry ? kk[2] : kk[1];
  if (a.md === 2) { tx = clamp(a.x, L[0], L[1]); if (m_abs(tx - a.x) < 0.3) { a.md = 3; a.t = 0; tx = undefined; a.go = a.pl[2]; } }
  if (a.md === 3) { if (r.length) { if (act === 'trot') v = 12; else if (act === 'dash') v = 17; else if (act === 'hop') v = a.t % 4.2 < 2.2 ? 13 : 0; else if (act === 'dig') v = a.t % 6 < 2 ? 7 : 0; else if (act === 'prowl') v = a.t % 7 < 4 ? 9 : 0; else if (act === 'mouse') v = a.t % 7.5 < 2 ? 10 : 0; if (a.x >= L[1] - 0.2) a.go = -1; if (a.x <= L[0] + 0.2) a.go = 1; tx = v ? a.go > 0 ? L[1] : L[0] : undefined; } else if (a.pl[2] !== a.D) a.D = a.pl[2]; }
  if (act === 'mouse') { q = a.t % 7.5; a.air = q > 3.4 && q < 4.5 ? 1 : 0; if (q > 3.4 && q < 4.5) { e = (q - 3.4) / 1.1; b = a.x + a.D * 11 * dt / 1.1; if (b > L[0] - 1 && b < L[1] + 1) a.x = b; } } else a.air = a.jp >= 0 ? 1 : 0;
  if (tx !== undefined) { d = tx > a.x ? 1 : -1; if (a.jp >= 0) d = a.D; if (d !== a.D) a.D = d; if (m_abs(a.fs - a.D) < 0.5) {
    J = EDGES(S, BL_); b = d > 0 ? J[0] - 6 : J[1] + 6; q = d > 0 ? J[1] + 6 : J[0] - 6; if (a.jp < 0 && J[1] - J[0] < 26 && (b - a.x) * d >= 0 && (b - a.x) * d < v * dt + 0.01 && (tx - (J[0] + J[1]) / 2) * d > 0) { a.jp = 0; a.j0 = a.x; a.j1 = q; }
    if (a.jp >= 0) { a.jp += dt / 0.95; if (a.jp >= 1) { a.x = a.j1; a.jp = -1; } else a.x = a.j0 + (a.j1 - a.j0) * a.jp; } else { q = m_min(m_abs(tx - a.x), v * dt); a.x += d * q; a.ds += q; a.mv = 1; } } }
  a.fs = ap(a.fs, a.D, dt * 5); if (a.x < -16 || a.x > 144) return; q = a.t % 7.5; w = m_floor(a.ds / 3) % 2;
  if (a.jp >= 0) up = 8 * 4 * a.jp * (1 - a.jp) / 4 * 1;
  if (n === 'fx') { P = { o: M.Fc, w: M.Fl, d: M.Fd, k: M.ey, n: M.no }; sp = a.jp >= 0 ? a.jp < 0.45 ? FX.up : FX.t1 : a.mv ? w ? FX.t1 : FX.t0 : act === 'sit' ? FX.st : act === 'curl' ? a.t < 0.7 ? FX.cr : FX.cu : act === 'mouse' ? q < 3.4 ? FX.cr : q < 3.95 ? FX.up : q < 4.5 ? FX.dn : q < 6.2 ? S.cov > 0.4 ? FX.in : FX.cr : FX.st : act === 'prowl' ? FX.cr : FX.st; if (act === 'mouse' && q > 3.4 && q < 4.5) up = 9 * m_sin((q - 3.4) / 1.1 * PI); }
  else if (n === 'bg') { P = { g: M.Gc, k: M.Gd, w: M.Gl, n: M.no }; sp = a.mv ? w ? BG.t1 : BG.t0 : act === 'dig' ? m_sin(a.t * 9) > 0 ? BG.dg : BG.t0 : BG.t0; if (act === 'dig' && !a.mv && a.t > 0) sp = m_sin(a.t * 7) > -0.3 ? BG.dg : BG.t1; }
  else { P = { h: M.Hc, d: M.Hd, w: M.Hl, k: M.ey, n: M.no }; e = (a.ds / 7) % 1; sp = a.mv ? e < 0.6 ? HR.h1 : HR.cr : act === 'crouch' ? HR.cr : m_sin(S.T * 0.5) > 0.3 ? HR.up : HR.st; if (a.mv) up = 4 * m_max(0, m_sin(e / 0.6 * PI)) * (e < 0.6 ? 1 : 0); }
  if (S.ltng && !a.mv) { if (n === 'hr') sp = HR.up; }
  a.yo = ap(a.yo || 0, act === 'trot' && a.md === 3 ? 6 : 0, dt * 14); Y = m_round(m_min(gyat(a.x) + 1 + a.yo, 62) - up); flip = a.fs < 0; X = m_round(a.x - sp[0].length / 2); if (sp === FX.in) Y += 1;
  if (m_abs(a.fs) < 0.6) { /* turning: a narrow front view */ w = m_round(sp[0].length * 0.42); FRONT_(sp, P, a.x, Y, w, flip); } else zsp(sp, P, X, Y - sp.length + 1, flip); a.w = sp[0].length;
}
var BL_ = { yo: 0 };
function FRONT_(sp, P, x, Y, w, flip) { var i, j, n = sp[0].length, ch; for (j = 0; j < sp.length; j++) for (i = 0; i < w; i++) { ch = sp[j].charAt(flip ? n - 1 - m_floor(i * n / w) : m_floor(i * n / w)); if (P[ch] !== undefined) zs(m_round(x - w / 2) + i, Y - sp.length + 1 + j, P[ch]); } }
var OWL = { op: ['b.....b', 'bbbbbbb', 'byybyyb', 'bykbykb', 'bbbnbbb', 'bwbwbwb', 'bbwbwbb', '.bbbbb.', '..n.n..'], cl: ['b.....b', 'bbbbbbb', 'bwwbwwb', 'bddbddb', 'bbbnbbb', 'bwbwbwb', 'bbwbwbb', '.bbbbb.', '..n.n..'], sd: ['.b..b..', '.bbbbb.', '.byybyb', '.ykbbkb', '.bbnbbb', 'bwbwbwb', 'bbwbwbb', '.bbbbb.', '..n.n..'],
  f: [['dd..........dd', '.ddd......ddd.', '..bbdd..ddbb..', '...bbbbbbbb...', '.....bybyb....', '......bnb.....', '......www.....'], ['..............', '..............', '....b...b.....', 'dbbbbbbbbbbbbd', '.ddbbbybybbdd.', '......bnb.....', '......www.....'], ['..............', '.....b..b.....', '....bbbbbb....', '...bbbybybb...', '..bbb.bnb.bbb.', '.ddb..www..bdd', 'dd..........dd']] };
var OWX = 100, OWY = 20;
function OWL_(S, k, M) { /* its bough is always the same; at night it glides once round the glade and comes back */
  var o = S.ow, dt = k.dt, act = PL[S.sh].w, P = { b: M.Wc, d: M.Wd, w: M.Wl, y: M.Wy, k: M.ey, n: M.no }, u, x, y, sw = m_round((S.lean * 0.8 + 0.4 * m_sin(S.T * 0.9) * S.wd) * LEN_[OWY + 1]), sp; o.t += dt; P.b = M.Wc;
  if (o.f < 0 && act === 'hunt' && o.t > 5) { o.f = 0; } if (o.f >= 0) { o.f += dt / 9; if (o.f >= 1) { o.f = -1; o.t = -6; } }
  if (o.f >= 0) { u = o.f; u = u < 0.12 ? u * u / 0.24 : u - 0.06; u = u / 0.94; x = OWX + 3 - 22 * (1 - m_cos(u * TAU)) * 0.62; y = OWY - 4 + (u < 0.5 ? 9 : 5) * m_sin(u * TAU) - 4 * m_sin(u * PI); sp = OWL.f[[0, 1, 2, 1][m_floor(o.f * 9 * 3.2) % (m_sin(u * 14) > 0.2 ? 4 : 1) + (m_sin(u * 14) > 0.2 ? 0 : 1)]]; P.b = M.Wc; zsp(sp, P, x - 7, y - 4); o.x = x; return; }
  u = m_sin(S.T * 0.33); sp = act === 'doze' || act === 'hide' ? m_sin(S.T * 0.21 + 1) > 0.9 ? OWL.op : OWL.cl : S.ltng ? OWL.op : u > 0.4 ? OWL.sd : u < -0.96 ? OWL.cl : OWL.op; if (act === 'doze' && S.lit > 0.4) sp = OWL.op;
  zsp(sp, P, OWX + sw, OWY - 8, act !== 'doze' && u > 0.4 && m_sin(S.T * 0.165) > 0);
}
/* ---- sky: fair clouds, overcast sheets, one far thundercloud ---- */
var FAIR = [[[0, 15], [1, 12.6], [5, 11.6], [6, 8.6], [10, 7.6], [11, 4.4], [15, 2.6], [20, 3], [22, 5.6], [25, 6.4], [26, 9.6], [30, 9.8], [31, 7.6], [36, 7], [39, 8.6], [40, 11], [45, 12], [47, 15]], [[0, 9], [1, 7], [5, 6.4], [6, 3.6], [11, 2.6], [13, 4.6], [16, 5], [17, 6.8], [23, 7], [26, 9]], [[0, 10], [9, 7], [15, 7], [19, 3], [28, 2], [31, 5], [41, 6], [54, 8], [44, 10], [37, 10], [30, 12], [13, 11]], [[0, 6], [10, 4], [16, 1], [24, 2], [36, 5], [26, 7], [12, 7]]];
function SKYSHEETS(M) {
  var i; SH.fc = []; for (i = 0; i < 4; i++) SH.fc.push(sheet_((function (p, i) { return function () { zp(p, M.fc1); if (i === 0) zp([[0, 15], [4, 13.6], [10, 13], [13, 11], [20, 10.4], [24, 12.4], [33, 12.6], [36, 10.8], [40, 11.8], [47, 15]], M.fc2); else if (i === 1) zp([[0, 9], [8, 7.2], [15, 7], [25, 9]], M.fc2); else if (i === 2) zp([[13, 11], [24, 8.6], [38, 8.4], [54, 8], [44, 10], [37, 10], [30, 12]], M.fc2); else zp([[12, 7], [22, 4.6], [36, 5], [26, 7]], M.fc2); }; })(FAIR[i], i)));
}
function slide(R, dx, dy) { var i, n = R.length, y, a, b, m, d, p; dx = m_round(dx); dy = m_round(dy); for (i = 0; i < n; i += 4) { y = R[i] + dy; if (y < 0 || y > 44) continue; a = R[i + 1] + dx; b = R[i + 2] + dx; if (a < 0) a = 0; if (b > W) b = W; m = R[i + 3]; d = DD[m]; p = y * ST + PO; for (a += p, b += p; a < b; a++) if (DD[B[a]] <= d) B[a] = m; } }
/* lower edges of the two overcast sheets, one shape for each weather */
function OVE(i, x, q) { var u = (x - 46) / 60;
  switch (i) { case 1: return q ? 21 - 5 * u + 3 * m_sin(u * 5) : 9 + 4 * u; case 2: return q ? 28 - 3 * m_sin(u * 4 + 1) : 15 + 6 * u; case 3: return q ? 15 + 4 * m_sin(u * 4) : 5 + 3 * u; case 4: return (q ? 4 : 0) + 34 - 6 * smooth01(u, 0.2, 0.5) - 2.5 * smooth01(u, 0.6, 1) + 1.6 * m_sin(u * 17) + 1.1 * m_sin(u * 31 + 1); case 8: return q ? 34 - 2 * u : 22 + 7 * m_sin(u * 2.6); case 9: return (q ? 7 : 0) + 32 - 27 * smooth01(u, -0.1, 1); case 10: return q ? 29 - 9 * u : 12 + 8 * m_sin(u * 3 + 0.4); } return -14; }
var OVT = null, OVY = [new Float32Array(128), new Float32Array(128)];
function OVERC(S, M) { /* both sheets drift slowly and ease from one shape to the next */
  var i, q, x, y, y1, w, p, any = 0, dr, t; for (i = 0; i < 12; i++) if (S.W[i] > 0.004 && OVT[i]) any = 1; if (!any) return;
  for (q = 0; q < 2; q++) { t = OVY[q]; t.fill(0); for (i = 0; i < 12; i++) { w = S.W[i]; if (w < 0.002) continue; if (!OVT[i]) { for (x = 26; x < 122; x++) t[x] += w * -14; continue; } p = OVT[i][q]; for (x = 26; x < 122; x++) t[x] += w * p[x]; } dr = S.op * (q ? 0.8 : 1.3) + (q ? 400 : 0); w = q ? M.ov2 : M.ov1; i = DD[w]; for (x = 26; x < 122; x++) { y1 = m_round(t[x] + OVN[m_floor(x + dr) & 1023] * 0.8); if (y1 > 43) y1 = 43; for (y = 0, p = x + PO; y < y1; y++, p += ST) if (DD[B[p]] <= i) B[p] = w; } } }

world({
  id: 'deerwoods', noBank: true, ownWx: true, name: 'Deer Woods', how: 'A herd of five deer, each with a character of its own, lives in a glade of layered paper trees: the fawns chase each other and leap the stream, the stag watches, all look up when something stirs, and the wood itself leans, vanishes, floods and freezes with the weather',
  mats: mats, pal: pal, gl: gl, sh: [1, 0.8, 0.8], rc: '#f8fff0',
  build: function (M) {
    var x, y, i, h; if (!ready) TABLES(); zr(0, 0, W, H, M.sky);
    /* two far woods with a notch where the stream comes out */
    zh(function (x) { i = m_abs(x - 74.5); return 33.4 + 6.6 * (1 - smooth01(i, x < 74 ? 2 : 4, x < 74 ? 12 : 19)) - (4 * hsh(m_floor(x / 4)) + 2 * hsh(m_floor(x / 9) + 40)) * smooth01(i, 3, 10); }, M.b0, 46);
    for (i = 0; i < 15; i++) { x = 26 + i * 6 + 3 * hsh(i * 3.7); if (m_abs(x - 74.5) < 10) continue; h = 7 + 5 * hsh(i * 9.1 + 1) + (m_abs(x - 74.5) - 10) * 0.12; for (y = 0; y < h; y++) { var w = 0.6 + y * 0.32 + (y % 3) * 0.55; zr(m_round(x - w), m_round(43 - h + y), m_round(2 * w + 1), 1, M.b1); } }
    zh(function (x) { return 41.6 + 0.6 * m_sin(x * 0.3); }, M.b1, 46);
    zh(function (x) { return 42.6 + 0.5 * m_sin(x * 0.17); }, M.gf); zh(function (x) { return m_min(gy(x) - 1, 47 + 0.8 * m_sin(x * 0.13 + 1)); }, M.gm);
    zh(function (x) { return gy(x) - 0.6; }, M.gn); for (x = 0; x < 128; x++) zs(x, m_round(gy(x) - 0.6), M.gl);
    if (!SH) { SHEETS(M); SKYSHEETS(M); OVT = []; for (i = 0; i < 12; i++) { h = OVE(i, 60, 0) === -14; OVT.push(h ? null : [new Float32Array(128), new Float32Array(128)]); if (!h) for (x = 0; x < 128; x++) { OVT[i][0][x] = OVE(i, x, 0); OVT[i][1][x] = OVE(i, x, 1); } } }
  },
  init: function (S) {
    var k = S.k0, h = k.el < -0.08 ? 2 : k.el < 0.42 ? 1 : 0, w = S.wi, i, p, r, q; S.H = S.nh = h; S.nt = 1 + E7; S.sh = w + 12 * h; p = PL[S.sh]; S.bg = 1e9; S.A = {}; S.C = {};
    IDS.forEach(function (id, i) { q = p[id]; r = q ? q[0] : (id === 'O' || id === 'T' ? 160 : -32); if (r.length) r = r[0] + (r[1] - r[0]) * (id === 'Y' ? 0.06 : 0.34); var f = q ? q[2] : 1, z = q && q[1]; S.A[id] = { id: id, x: r + E7, yo: E7, pl: q || (r > 70 ? OFF_R : OFF_L), md: 3, D: f, fs: f * (1 - E7), go: f, t: 1.5 + i * 0.3 + E7, ph: 0.7 + i * 1.9, ds: E7, gw: E7, vv: E7, jp: -1 - E7, j0: E7, j1: E7, jh: 8 + E7, lift: E7, sink: E7, sl: E7, gyv: 50 + E7, run: false, mv: 0, wt: SPEC[id].wt + E7, wq: E7, hd: E7, hf: E7, slp: E7, slt: E7 + i, pz: 0, bl: 0, far: q ? q[3] : undefined, zf: q && q[3] ? 0.72 : 1 - E7, hx: E7, hy: 0, hb: 0, P: new Float64Array(NP_) }; for (i = 0; i < NP_; i++) S.A[id].P[i] = REST[i]; if (z === 'lie' || z === 'sleep' || z === 'crouch' && /[BY]/.test(id)) S.A[id].P[0] = 1; });
    SMALL.forEach(function (n) { q = p[n]; r = q ? q[0] : n === 'fx' ? 146 : 147; if (r.length) r = r[1] > 140 ? 88 : r[0] + 0.4 * (r[1] - r[0]); S.C[n] = { x: r + E7, pl: q || OFF_R, md: 3, D: q ? q[2] : 1, fs: (q ? q[2] : 1) * (1 - E7), go: 1, t: 1 + E7, ds: E7, mv: 0, wt: 0.3 + E7, jp: -1 - E7, j0: E7, j1: E7, air: 0, w: 10 }; });
    S.rd = 1; S.wp = S.op = S.dp = E7; S.ow = { t: E7, f: -1 - E7, x: E7 };
    S.flo = FLOODW[w] + E7; S.cov = COVW[w] + E7; S.wet = WETW[w] + E7; S.cap = CAPW[w] + E7; S.wd = (w === 4 || w === 5 ? 1 : 0) + E7; S.lean = E7; S.fl = E7; S.lit = E7; S.ltng = 0; S.fog = (w === 7 ? 1 : 0) + E7; S.ice = (w === 10 ? 1 : w === 3 ? 0.35 : 0) + E7; S.rnf = (w === 2 ? 0.55 : w === 8 || w === 4 ? 1 : w === 10 ? 0.22 : 0) + E7; S.snf = (w === 3 ? 1 : w === 10 ? 0.3 : 0) + E7; S.hlf = (w === 9 ? 1 : 0) + E7; S.lfn = LEAFN[w] + E7; S.hurry = 0;
    S.rn = []; S.sf = []; S.hl = []; S.lf = []; S.tr = []; S.gu = E7;
    for (i = 0; i < 120; i++) S.rn.push({ x: rR(-20, 140), y: rR(-6, 64), on: false, d: i % 3, s: rR(0.85, 1.15) }); for (i = 0; i < 70; i++) S.sf.push({ x: rR(-6, 134), y: rR(-4, 62), on: i < 70 * S.snf, d: rU(), ph: rR(0, 6) }); for (i = 0; i < 26; i++) S.hl.push({ x: rR(8, 122), y: rR(-60, 40), v: 70.1, vx: 1.1, b: 0, on: w === 9, g: 50.1 }); for (i = 0; i < 34; i++) S.lf.push({ x: rR(0, 128), y: rR(8, 56), ph: rR(0, 6), on: i < S.lfn, c: i % 4, v: rR(0.7, 1.3), r: E7 });
    if (w === 3) IDS.concat(SMALL).forEach(function (n) { var a = S.A[n] || S.C[n], x; if (a.x < 0 || a.x > 128) return; for (x = a.x < 71 ? 8 : 122; m_abs(x - a.x) > 6; x += a.x < 71 ? 5 : -5) S.tr.push([m_round(x), m_round(gyat(x)) + 2 + (m_round(x / 5) % 2), S.A[n] ? 2 : 1, 1 + E7]); });
  },
  dyn: function (k, S, M, c) { DYN(k, S, M, c.st.wk.el); },
  post: function (k, S, M) { POST(k, S, M); },
  ev: [{ id: 'shootingstar', mean: 500, dur: 3.5, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var a = env(e.p, 0.2, 0.6), i; for (i = 0; i < 11; i++) pd(92 - e.p * 26 + i, 6 + e.p * 9 - i * 0.4, 0.25, '#ffffff', a * (1 - i / 11)); } },
    { id: 'jay', mean: 600, dur: 9, noNight: true, ok: function (q) { return !q.night && !q.rain && !q.snow && q.wind < 22; }, draw: function (e, q) { bird(-6 + e.p * 140, 26 - 9 * m_sin(e.p * PI) + 1.5 * m_sin(e.p * 30), m_sin(e.tt * 9) > 0, q.day ? '#4c6cb4' : '#2c3458', env(e.p, 0.02, 0.98), 2.45); } }]
});
function HOUR(S, el, dt) { /* the animals know at once that evening comes, the light follows slowly */ var h = el < -0.08 ? 2 : el < 0.42 ? 1 : 0; if (h !== S.nh) { S.nh = h; S.nt = 0; } S.nt += dt; if (S.nt > 0.8) S.H = h; }
function TB(t, S) { var i, s = 1e-7; for (i = 0; i < 12; i++) s += t[i] * S.W[i]; return s; }
function DEPTHS(S, M) { var i, j, id, a, z, n, L = 'cdl'; for (i = 0; i < 5; i++) { id = IDS[i]; a = S.A[id]; z = a.far ? 1.3 : (a.yo < -1 || a.md === 2 ? 4 : 4.2) + i * 0.02; for (j = 0; j < 3; j++) DD[M[id + L.charAt(j)]] = z; if (id === 'T') DD[M.Ta] = z; } for (i = 0; i < 3; i++) { n = 'FGH'.charAt(i); a = S.C[SMALL[i]]; z = a.md === 2 ? 3.9 + i * 0.01 : 4.32 + i * 0.01; for (j = 0; j < 3; j++) DD[M[n + (j ? j > 1 ? 'l' : 'd' : 'c')]] = z; } for (i = 0; i < 4; i++) DD[M['W' + 'cdly'.charAt(i)]] = 2.07; }
var AID = null, NMAT = Object.keys(MATS).length;
function DYN(k, S, M, el) {
  if (!AID) AID = Object.keys(ANIM).map(function (n) { return M[n]; });
  var dt = k.dt, T = S.T, w3 = k.w3, i, a, q, wx = S.wi, x, y, e; HOUR(S, el, dt); S.sh = wx + 12 * S.H; q = CAPW[wx]; S.cap += (q - S.cap) * (1 - m_exp(-dt * (q > S.cap ? 0.18 : 0.24))); q = clamp(S.cap * 1.06 - 0.05, 0, 1); e = 0.05 + 0.37 * w3[0]; k.sa = q <= 0 ? 0.001 : e + (0.69 - e) * q; /* the lit edge turns into snow without a step */ if (!DMAT) { DMAT = {}; IDS.forEach(function (id) { DMAT[id] = MD_(id, M); }); DMAT.F = { c: M.Tc, d: M.Td, l: M.Tl, a: M.Ta, k: M.Td, K: M.Td, n: M.Td }; }
  S.hurry = wx === 8 || wx === 9 || wx === 4 ? 1 : 0; S.ltng = wx === 11 ? 1 : 0;
  e = 1 - m_exp(-dt * 0.22); S.flo += (FLOODW[wx] - S.flo) * e; S.cov += (COVW[wx] - S.cov) * (1 - m_exp(-dt * (COVW[wx] > S.cov ? 0.2 : 0.26))); S.wet += (WETW[wx] - S.wet) * e; S.fog = TB([0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], S); S.ice += ((wx === 10 ? 1 : wx === 3 ? 0.35 : 0) - S.ice) * e; S.wd = S.W[5] + S.W[4];
  q = [0, 0, 0.55, 0, 1, 0, 0, 0, 1, 0, 0.22, 0][wx]; S.rnf = ap(S.rnf, q, dt * (q > S.rnf ? 0.09 : 0.16)); q = wx === 3 ? 1 : wx === 10 ? 0.3 : 0; S.snf = ap(S.snf, q, dt * 0.11); S.hlf = ap(S.hlf, wx === 9 ? 1 : 0, dt * 0.13); S.lfn = ap(S.lfn, LEAFN[wx], dt * 2.6);
  S.gu += dt * (0.7 + 0.5 * S.wd); S.wp += dt * (1 + S.wd + 0.7 * S.flo + 0.5 * S.W[2]); S.op += dt * (1 + 2 * S.wd); S.dp += dt * (30 + 24 * (S.W[8] + S.W[4])); q = 0.5 + 0.5 * m_sin(S.gu) + 0.3 * m_sin(S.gu * 1.7 + 1); S.lean = 0.35 * m_sin(T * 0.5) * (1 - S.wd) + S.wd * (1.4 + 4.6 * q);
  /* lightning keeps its own time: a slow swell and a long fade, every 3 to 5 s at a place from a list */
  S.lt = (S.lt === undefined ? 2 : S.lt) + dt; S.fi = S.fi || 0; if (S.lt > FTM[S.fi]) { S.lt -= FTM[S.fi]; S.fi = (S.fi + 1) % 5; } q = S.lt; S.fl = (S.W[11] + 0.6 * S.W[4]) * smooth01(q, 0.2, 0.55) * (1 - smooth01(q, 0.8, 2.4)); if (S.sfr && S.sfr.on) S.fl = S.sfr.flash; S.lit = S.W[11];
  for (i = 0; i < 5; i++) STEP_(S.A[IDS[i]], S, k); DEPTHS(S, M);
  /* sky */
  if (w3[0] > 0.05) { e = w3[0] * smooth01(S.W[0] + S.W[5] + S.W[6], 0.04, 0.5); if (e > 0.05) ze(SUN[0][0], SUN[0][1], 12 * e, 11 * e, M.sk1); }
  e = S.W; e = smooth01(e[0] + e[5] + e[6] + w3[1] * (e[9] + e[11] + 0.7 * e[3]), 0.04, 0.5); /* no disc behind a full overcast */
  q = w3[0]; x = SUN[1][0] + (SUN[0][0] - SUN[1][0]) * q; y = SUN[1][1] + (SUN[0][1] - SUN[1][1]) * q + 12 * w3[2]; if (w3[2] < 0.98 && e > 0.05) ze(x, y, (5.4 + 1.6 * w3[1]) * e, (5.4 + 1.6 * w3[1]) * e, M.sun);
  if (w3[2] > 0.02 && e > 0.05) { q = 1 - w3[2]; ze(SUN[2][0] + 34 * q, SUN[2][1] + 20 * q, 5 * e, 5 * e, M.sun); }
  q = S.W[6]; if (q > 0.01) { slide(SH.fc[0], (T * 1.7 + 66) % 176 - 44, 2 - (1 - q) * 26); slide(SH.fc[1], (T * 1.2 + 128) % 176 - 40, 15 - (1 - q) * 40); }
  q = S.W[5]; if (q > 0.01) { slide(SH.fc[2], (T * 5.5 + 90) % 190 - 58, 3 - (1 - q) * 26); slide(SH.fc[3], (T * 4.2 + 30) % 180 - 44, 21 - (1 - q) * 44); }
    OVERC(S, M);
  /* wood, from the back to the front */
  i = S.lean; lay(SH.b2, i * 0.55); lay(SH.ac, i * 0.8 + 0.4 * m_sin(T * 0.9) * S.wd); lay(SH.b3, i * 0.95); WATER(S, M);
  lay(SH.hz, i * 1.6); 
  OWL_(S, k, M);
  for (i = 0; i < 5; i++) { a = S.A[IDS[i]]; if (a.x > -26 && a.x < 154) DEER(a, S, M); } for (i = 0; i < 3; i++) CRIT(SMALL[i], S, k, M);
  if (S.flo > 0.4) WADE(S, M);
  lay(SH.fr, S.lean * 0.5); lay(SH.lo, 0); for (i = 0; i < AID.length; i++) DD[AID[i]] = 4.2; /* the compositor knows one depth per paper */
}
function WATER(S, M) { var y, a, b, p, w = M.wt, c, h; for (y = 43; y < 64; y++) { h = WH[y] * (1 + 0.35 * S.flo); c = WC[y]; a = m_round(c - h - WFL[y] * S.flo + 0.6 * m_sin(y * 1.9)); b = m_round(c + h + WFR[y] * S.flo + 0.6 * m_sin(y * 2.3 + 1)); if (a < 0) a = 0; if (b > W) b = W; p = y * ST + PO; for (a += p, b += p; a < b; a++) B[a] = w; } }
function WADE(S, M) { /* whoever stands in the flood is hidden below its surface, and only there */ var i, a, x, y, y0, l, r, h, m; for (i = 0; i < 5; i++) { a = S.A[IDS[i]]; if (a.sink < 0.1 || a.far) continue; m = DMAT[a.id]; y0 = m_round(gyat(a.x) + a.yo + 1); for (y = m_max(43, y0); y < 63; y++) { h = WH[y] * (1 + 0.35 * S.flo); l = WC[y] - h - WFL[y] * S.flo; r = WC[y] + h + WFR[y] * S.flo; for (x = m_max(1, m_ceil(m_max(l, a.x - 13))); x < a.x + 14 && x < r && x < 128; x++) { h = B[pI(x, y)]; if (h === m.c || h === m.d || h === m.l || h === M.ey) B[pI(x, y)] = M.wt; } } } }

/* ---- light, weather and ground over the finished sheets ---- */
function blend(o, c, a) { fb[o] += (c[0] - fb[o]) * a; fb[o + 1] += (c[1] - fb[o + 1]) * a; fb[o + 2] += (c[2] - fb[o + 2]) * a; }
function SCOL(key, S, w3) { var i, h, r = 0.1, g = 0.1, b = 0.1, c, s = 1e-7, w; for (i = 0; i < 12; i++) if (S.W[i] > 0.02) for (h = 0; h < 3; h++) { w = S.W[i] * w3[h]; if (w < 0.01) continue; c = C(SC[WXN[i]][h][key]); r += c[0] * w; g += c[1] * w; b += c[2] * w; s += w; } return [r / s, g / s, b / s]; }
function CMIX(a, w3) { var i, r = [0, 0, 0], c, h; for (h = 0; h < 3; h++) { c = C(a[h]); for (i = 0; i < 3; i++) r[i] += c[i] * w3[h]; } return r; }
function dot(x, y, d, c, a) { x = m_floor(x); y = m_floor(y); if (x < 0 || y < 0 || x >= W || y >= H || DD[B[y * ST + x + PO]] >= d) return; blend((y * W + x) * 3, c, ZONE[y * W + x] ? a * 0.55 : a); }
var BT = new Float32Array(256), ALF = new Float32Array(256), SHT = new Float32Array(800);
function isG(M, m) { return m === M.gf || m === M.gm || m === M.gn || m === M.gl; }
/* beams from the sun or moon through the gaps in the crowns, wandering slowly */
function L_BEAM(S, M, w3, g, a) { var i, j, u, T = S.T, x, y, o, p, q, d; for (i = 0; i < 256; i++) BT[i] = 0; for (j = 0; j < 5; j++) { u = 62 + j * 27 + 9 * m_sin(T * 0.16 + j * 1.8); d = 4.2 + (j % 3) * 1.5; q = a * (0.62 + 0.38 * m_sin(T * 0.27 + j * 2.3)); for (i = m_floor(u - 13); i < u + 13; i++) if (i > 0 && i < 256) BT[i] += q * (1 - smooth01(m_abs(i - u), d - 2, d + 2)); }
  for (y = 4; y < 60; y++) for (x = 0, p = y * ST + PO, i = y * W, o = i * 3; x < W; x++, p++, i++, o += 3) { q = BT[ANGD[i]]; if (q < 0.01) continue; d = DD[B[p]]; if (d >= 3.7 || d < 0.05) continue; u = DSTD[i]; q *= smooth01(u, 5, 16) * (1 - u / 118) * (d < 0.8 ? 0.35 : isG(M, B[p]) ? 1.15 : 0.85); if (ZONE[i]) q *= 0.5; fb[o] += (g[0] - fb[o]) * q; fb[o + 1] += (g[1] - fb[o + 1]) * q; fb[o + 2] += (g[2] - fb[o + 2]) * q; } }
/* the evening sun lies along the ground: light between the long shadows of the trunks */
var TRK = [[14, 9], [38, 7], [66, 5], [190, 5], [214, 7], [240, 10]];
function L_LOW(S, M, g, a) { var i, j, q, x, y, p, o, d; for (i = 0; i < 256; i++) { q = 1; for (j = 0; j < TRK.length; j++) q *= smooth01(m_abs(i - TRK[j][0]), TRK[j][1] * 0.4, TRK[j][1]); BT[i] = a * q; } for (y = 42; y < 64; y++) for (x = 0, p = y * ST + PO, i = y * W, o = i * 3; x < W; x++, p++, i++, o += 3) { if (!isG(M, B[p])) continue; d = BT[ANGK[i]] * (1.05 - DSTK[i] / 88); if (d > 0.01) blend(o, g, d); } }
function L_CAST(S, M, w3, kc) { /* shadows of the deer: under them by day, long and away from the low sun at dusk */ var i, a, x, y, j, n, c, w, s, z, al, o, m, ns = IDS.length + 3, sx, len, D_; for (i = 0; i < ns; i++) { a = i < 5 ? S.A[IDS[i]] : S.C[SMALL[i - 5]]; if (a.far || a.x < -10 || a.x > 138) continue; z = i < 5 ? SPEC[a.id].z : 0.55; y = m_round(gyat(a.x) + (a.yo || 0)); D_ = a.fs || 1; sx = w3[1] * clamp((a.x - 74.5) / 22, -2.2, 2.2) - 0.7 * w3[0] - 0.9 * w3[2]; len = m_round(2 + 7 * w3[1] * S.eg + 2 * w3[2]); al = (0.3 + 0.14 * w3[1]) * (0.45 + 0.55 * S.eg) * (i < 5 && a.lift > 1 ? 0.6 : 1); for (j = 0; j < len; j++) { if (y + j + 1 > 63) break; c = a.x + sx * j; w = 10 * z * m_sqrt(1 - m_pow((j + 0.3) / (len + 0.6) * 1.5 - 0.5, 2)); for (x = m_ceil(c - w); x <= c + w; x++) { if (x < 0 || x >= W) continue; m = B[pI(x, y + j)]; if (!isG(M, m)) continue; o = ((y + j) * W + x) * 3; blend(o, kc, al * (1 - 0.6 * j / len) * (m_abs(x - c) > w - 1.2 ? 0.5 : 1)); } } } }
function L_SHADE(S, a) { /* cloud shadows sail over glade and trees */ var x, y, o, q; for (x = 0; x < 760; x++) SHT[x] = 1 - a * (1 - smooth01(m_sin((x / 5 - 10 - S.T * 7) * TAU / 92), -0.2, 0.35)); for (y = 0; y < 64; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { if (DD[B[y * ST + x + PO]] < 0.95) continue; q = SHT[5 * x + 100 - 2 * (y - 14)]; fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= 0.25 + 0.75 * q; } }
function L_FOG(S, M, c, a) { /* the sheets go one by one from the back, and come again */ var i, nm, d, fr, T = S.T, x, y, p, o, q, u, n = 256; fr = 0.5 + 0.5 * m_sin(T * 0.42 - 0.6); for (i = 0; i < NMAT; i++) { d = DD[i]; ALF[i] = d < 0.1 ? 0.25 : d < 1.2 ? 0.8 + 0.2 * smooth01(fr, 0.05, 0.3) : d < 1.4 ? 0.62 + 0.26 * m_sin(T * 0.31 + 1) : d < 1.8 ? 0.42 + 0.52 * smooth01(fr, 0.25, 0.6) : d < 2.09 ? 0.22 + 0.62 * smooth01(fr, 0.5, 0.95) : d < 2.15 ? 0.5 : d < 2.25 ? 0.36 : d < 2.4 ? 0.2 : d < 2.7 ? 0.14 + 0.3 * smooth01(fr, 0.7, 1) : d < 3.9 ? 0.12 : d < 5 ? 0.06 : 0; }
  d = 0.28 + 0.24 * smooth01(fr, 0.5, 0.95); ALF[M.Wc] = ALF[M.Wd] = ALF[M.Wl] = ALF[M.Wy] = d;
  for (y = 0; y < 64; y++) { u = 0.16 * m_sin(y * 0.21 - T * 0.3) + (y > 38 && y < 56 ? 0.1 : 0); for (x = 0, p = y * ST + PO, o = y * W * 3; x < W; x++, p++, o += 3) { q = ALF[B[p]]; if (q < 0.01) continue; q = (q + u * q * (1.4 - q) + 0.12 * q * m_sin(x * 0.09 + y * 0.16 - T * 0.5)) * a; if (q > 0.97) q = 0.97; fb[o] += (c[0] - fb[o]) * q; fb[o + 1] += (c[1] - fb[o + 1]) * q; fb[o + 2] += (c[2] - fb[o + 2]) * q; } } }
function L_SNOW(S, M, w3) { /* white spreads from patches to a whole cover; slush stays in patches */ var x, y, p, o, i, q, v = S.cov * 1.16 - 0.08, c = CMIX(['#fcfeff', '#e8d8f0', '#b4c8f8'], w3), d = CMIX(['#c8dcf4', '#b8a4d4', '#849cdc'], w3), sl = clamp(S.W[10] * 1.2, 0, 1), m, t; if (sl > 0.02) { c = mix(c, d, 0.35 * sl); } for (y = 41; y < 64; y++) for (x = 0, p = y * ST + PO, i = y * W, o = i * 3; x < W; x++, p++, i++, o += 3) { m = B[p]; if (!(isG(M, m) || m === M.ghk || m === M.ghl)) continue; q = smooth01(v - NOI[i], -0.02, 0.07); if (q < 0.01) continue; t = m === M.gn || m === M.ghk ? 0.24 * smooth01(NOI[i], 0.45, 0.7) : m === M.gm ? 0.2 : 0.04; fb[o] += (c[0] + (d[0] - c[0]) * t - fb[o]) * q; fb[o + 1] += (c[1] + (d[1] - c[1]) * t - fb[o + 1]) * q; fb[o + 2] += (c[2] + (d[2] - c[2]) * t - fb[o + 2]) * q; } }
function L_TRACK(S, M, w3, dt) { /* prints in the snow: they stay as long as the snow does */ var i, q, c = CMIX(['#7c9ccc', '#7c68a8', '#4460b0'], w3), al = clamp((S.cov - 0.45) * 3, 0, 1), a, n, x; for (i = 0; i < 8; i++) { a = i < 5 ? S.A[IDS[i]] : S.C[SMALL[i - 5]]; if (a.tk === undefined) a.tk = a.x; if (S.cov > 0.55 && m_abs(a.x - a.tk) > (i < 5 ? 4.6 : 3.4) && !(a.jp >= 0) && !a.far) { a.tk = a.x; n = (n = a.tn_ = !a.tn_) ? 1 : 0; x = m_round(a.x); if (x > 6 && x < 122) S.tr.push([x, m_round(gyat(x) + (a.yo || 0)) + 2 + n, i < 5 && i !== 2 && i !== 3 ? 2 : 1, E7]); if (S.tr.length > 90) S.tr.shift(); } else if (a.jp >= 0) a.tk = a.x; } if (al < 0.01) { if (S.cov < 0.3) S.tr.length = 0; return; } for (i = 0; i < S.tr.length; i++) { q = S.tr[i]; q[3] = m_min(1, q[3] + dt * 2); for (n = 0; n < q[2]; n++) if (isG(M, B[pI(q[0] + n, q[1])])) blend((q[1] * W + q[0] + n) * 3, c, 0.75 * al * q[3]); } }
function L_WATER(S, M, w3, g, sk) { /* glints run down the stream; the sky lies on it; the low sun makes a path */ var y, x, a, b, h, T = S.T, i, q, o, c = SUN[w3[1] > 0.5 ? 1 : 0][0], sp; for (y = 43; y < 64; y++) { h = WH[y] * (1 + 0.35 * S.flo) + WFL[y] * S.flo; for (i = 0; i < 3; i++) { q = hsh(y * 3.7 + i * 11.3); x = WC[y] + (q * 2 - 1) * h * 0.86 + 1.5 * m_sin(T * 0.8 + y); a = 1.4 + q * h * 0.32; b = m_sin(S.wp * (1.1 + q) - y * 1.1 + i * 2.1); if (b < 0.1) continue; b = (b - 0.1) * 0.62; for (o = m_ceil(x - a); o <= x + a; o++) if (o >= 0 && o < W && B[pI(o, y)] === M.wt) blend((y * W + o) * 3, g, b); }
    if (S.eg * w3[1] > 0.05) { a = 1.6 + (y - 43) * 0.22 + 0.7 * m_sin(T * 2 + y * 1.7); q = WC[y] + 0.4 * (74.5 - WC[y]); for (o = m_ceil(q - a); o <= q + a; o++) if (B[pI(o, y)] === M.wt) blend((y * W + o) * 3, g, 0.75 * S.eg * w3[1]); } } }
function L_FLOOD(S, M, g) { /* long bent streaks race with the flood, foam gathers at the banks */ var i, x, y, u, o, T = S.T, h, w, j; if (S.flo < 0.3) return; for (i = 0; i < 16; i++) { u = (T * (0.32 + 0.1 * hsh(i)) + hsh(i * 5.3)) % 1; y = m_round(51 + 13 * u * u); h = WH[y] * 1.35; x = WC[y] + (hsh(i * 2.9) < 0.5 ? -1 : 1) * hsh(i * 7.7) * (h + WFR[y] * S.flo) * (0.4 + 0.6 * u); w = 2 + 6 * u; for (j = 0; j < w; j++) { o = m_round(x + j); if (o >= 0 && o < W && y < 64 && B[pI(o, y)] === M.wt) blend((y * W + o) * 3, g, 0.6 * S.flo * m_sin(j / w * PI)); } } for (y = 52; y < 64; y++) { for (j = 0; j < 2; j++) { o = m_round(j ? WC[y] + WH[y] * (1 + 0.35 * S.flo) + WFR[y] * S.flo : WC[y] - WH[y] * (1 + 0.35 * S.flo) - WFL[y] * S.flo); for (i = -2; i < 3; i++) if (o + i > 0 && o + i < W && B[pI(o + i, y)] === M.wt && m_sin(T * 1.6 + y * 1.3 + i + j) > -0.3) blend((y * W + o + i) * 3, g, 0.5 * S.flo); } } }
var PUD = [[14, 58, 7], [36, 59, 6], [52, 62, 6], [104, 58, 6], [93, 61, 5], [112, 55, 4]];
function L_WET(S, M, w3, sk, g, kc) { var i, j, p, x, y, w, a = clamp(S.wet, 0, 1), o, u, T = S.T; for (i = 0; i < 6; i++) { p = PUD[i]; u = clamp(a * 7 - i, 0, 1); if (u < 0.05) continue; for (j = -1; j < 2; j++) { w = p[2] * u * (j === 0 ? 1 : 0.62) + 0.7 * m_sin(i * 3 + j); for (x = m_ceil(p[0] + j * 1.5 - w); x <= p[0] + j * 1.5 + w; x++) if (x >= 0 && x < W && p[1] + j < 64 && (isG(M, B[pI(x, p[1] + j)]) || B[pI(x, p[1] + j)] === M.ghk)) { o = ((p[1] + j) * W + x) * 3; blend(o, sk, ZONE[(p[1] + j) * W + x] ? 0.32 : 0.62); } } if (S.rnf > 0.1) { u = (T * 0.9 + i * 0.37) % 1; w = u * p[2] * 0.7; for (j = -1; j < 2; j += 2) { x = m_round(p[0] + j * w); if (x >= 0 && x < W && isG(M, B[pI(x, p[1])])) blend((p[1] * W + x) * 3, g, 0.6 * (1 - u)); } } } }
function L_RAIN(S, M, dt, c, w3) { var i, q, n = S.rn.length, want = S.rnf * n, heavy = S.W[8] + S.W[4], v, sl, l, j, a, y0; if (W3.strip) return; sl = 0.06 + 0.62 * S.W[4]; v = 62 + 40 * heavy - 18 * S.W[10]; l = m_round(2 + 2.4 * heavy); for (i = 0; i < n; i++) { q = S.rn[i]; if (!q.on) { if (i < want) { q.on = true; q.y = rR(-40, -4); q.x = rR(-40, 132); } else continue; } y0 = 50 + q.d * 6; q.y += v * q.s * dt; q.x += v * q.s * sl * dt; if (q.y > y0) { if (q.y < y0 + 8 && i % 2 === 0) { j = B[pI(clamp(m_round(q.x), 0, 127), m_min(63, m_round(y0)))]; if (j === M.wt || isG(M, j)) { dot(q.x - 1, y0 - 1, 9, c, 0.6); dot(q.x + 1, y0 - 1, 9, c, 0.6); } } if (i >= want) { q.on = false; continue; } q.y = rR(-14, -2); q.x = rR(-36, 132); } a = 0.42 + 0.14 * q.d; for (j = 0; j < l; j++) dot(q.x - j * sl, q.y - j, q.d === 0 ? 3.7 : q.d === 1 ? 5 : 9, c, a); } }
var DRP = [[13, 21], [25, 16], [37, 11], [44, 38], [30, 37], [95, 33], [100, 27], [111, 29], [121, 26], [10, 37]];
function L_DRIP(S, M, dt, c) { /* water falls off the ends of the boughs in thin broken strings */ var i, p, a = clamp(S.wet * 1.4 - 0.2, 0, 1), h = S.W[8] + S.W[4] * 0.6, y, u, n, j, per; if (a < 0.03 || W3.strip) return; for (i = 0; i < DRP.length; i++) { p = DRP[i]; per = 30; n = h > 0.4 ? 3 : 1; for (j = 0; j < n; j++) { u = (S.dp + i * 17 + j * per) % 90; y = p[1] + u; if (y < gyat(p[0]) + 2) { dot(p[0], y, 4.1, c, 0.8 * a); dot(p[0], y - 1, 4.1, c, 0.55 * a); if (h > 0.4) { dot(p[0] + 1, y - 2, 4.1, c, 0.5 * h); dot(p[0], y - 3, 4.1, c, 0.4 * h); } } } } }
function L_FLAKE(S, M, dt, w3) { var i, q, n = S.sf.length, want = S.snf * n, c = CMIX(['#ffffff', '#fff0f4', '#e4ecff'], w3), z; if (W3.strip) return; for (i = 0; i < n; i++) { q = S.sf[i]; if (!q.on) { if (i < want) { q.on = true; q.y = rR(-30, -2); q.x = rR(-4, 132); } else continue; } q.y += (5.5 + 5 * q.d + 8 * S.W[10]) * dt; q.x += (m_sin(S.T * 0.8 + q.ph) * 2.4 + S.wd * 26 + 1) * dt; if (q.y > 60) { if (i >= want) { q.on = false; continue; } q.y = -2; q.x = rR(-6, 130); } z = q.d > 0.6; dot(q.x, q.y, z ? 9 : 3.7, c, 0.92); if (z) { dot(q.x + 1, q.y, 9, c, 0.92); dot(q.x, q.y + 1, 9, c, 0.92); dot(q.x + 1, q.y + 1, 9, c, 0.92); } } }
function L_HAIL(S, M, dt, w3) { var i, q, n = S.hl.length, want = S.hlf * n, c = CMIX(['#ffffff', '#fff4e8', '#e8f2ff'], w3), a, j; if (W3.strip) return; for (i = 0; i < n; i++) { q = S.hl[i]; if (!q.on) { if (i < want) { q.on = true; q.y = rR(-50, -4); q.x = rR(4, 124); q.v = 74; q.b = 0; q.vx = 1; q.g = rR(50, 62); } else continue; } q.v += 150 * dt * (q.b ? 1 : 0); q.y += q.v * dt; q.x += q.vx * dt; a = q.b ? q.g : m_min(q.g, 62); if (!q.b) for (j = 0; j < 5; j++) { var d = S.A[IDS[j]]; if (!d.far && m_abs(q.x - d.x) < 9 * SPEC[d.id].z && q.y > d.gyv - 18 * SPEC[d.id].z && q.y < d.gyv - 10 * SPEC[d.id].z) { a = q.y; } } if (q.v > 0 && q.y >= a) { if (q.b > 1) { q.on = false; continue; } q.b++; q.v = -rR(24, 42) / q.b; q.vx = rR(-14, 14); q.y = a; } dot(q.x, q.y, 9, c, 0.95); dot(q.x + 1, q.y, 9, c, 0.95); dot(q.x, q.y + 1, 9, c, 0.95); dot(q.x + 1, q.y + 1, 9, c, 0.95); } }
var ICE = [[4, 16, 4], [10, 14, 3], [16, 10, 5], [22, 9, 3], [29, 7, 4], [35, 5, 3], [12, 38, 3], [18, 37, 4], [24, 38, 3], [31, 39, 5], [37, 40, 3], [44, 41, 3], [96, 34, 3], [100, 34, 4], [104, 34, 2], [108, 34, 5], [113, 34, 3], [117, 34, 4], [109, 5, 3], [116, 10, 3]];
function L_ICE(S, M, w3) { /* rime on twigs, icicles under boughs */ var i, j, p, c = CMIX(['#f8ffff', '#ffe8dc', '#d4ecff'], w3), e = CMIX(['#b8dcec', '#c0a8b8', '#84b0d8'], w3), l, x; for (i = 0; i < ICE.length; i++) { p = ICE[i]; l = p[2] * S.ice; x = p[0] + m_round(S.lean * (p[1] < 30 ? 0.3 : 0)); for (j = 0; j < l; j++) { dot(x, p[1] + j, 9, j ? c : e, 0.9); if (j < l - 2) dot(x + 1, p[1] + j, 9, e, 0.8); } } }
var LCOL = [['#ff8c5c', '#ffb050', '#6cc070', '#ffe078'], ['#ff7848', '#ffb050', '#c86048', '#ffe090'], ['#c08cb4', '#ecc4a0', '#6cb0b0', '#f4e4c0']];
function L_LEAF(S, M, dt, w3) { /* leaves let go one after another and ride the wind */ var i, q, n = S.lf.length, LC = [0, 1, 2, 3].map(function (i) { return CMIX([LCOL[0][i], LCOL[1][i], LCOL[2][i]], w3); }), c, x, y, a, wd = S.wd, d; if (W3.strip) return; for (i = 0; i < n; i++) { q = S.lf[i]; if (!q.on) { if (i < S.lfn) { q.on = true; q.x = wd > 0.3 ? rR(-60, -4) : [rR(8, 46), rR(98, 122)][i % 2]; q.y = wd > 0.3 ? rR(4, 48) : rR(8, 24); q.r = E7; } else continue; } a = S.W[9]; q.r += dt; q.y += dt * ((4 + 4 * q.v) * (1 - 0.6 * wd) + 22 * a + 6 * m_sin(S.T * 1.5 * q.v + q.ph) * wd); q.x += dt * (wd * (34 + 22 * q.v + 12 * m_sin(S.gu)) + m_sin(S.T * 1.1 + q.ph) * 6 * (1 - 0.7 * a)); if (q.y > gyat(q.x) + 3 + i % 5 || q.x > 134) { if (i >= S.lfn) { q.on = false; continue; } q.on = false; continue; } c = LC[q.c]; x = q.x; y = q.y; d = i % 3 ? 3.7 : 6.2; if (m_sin(S.T * 3 * q.v + q.ph) > 0) { dot(x, y, d, c, 0.95); dot(x + 1, y, d, c, 0.95); if (i % 2) dot(x + 1, y - 1, d, c, 0.95); } else { dot(x, y, d, c, 0.95); dot(x, y + 1, d, c, 0.95); if (i % 2) dot(x + 1, y + 1, d, c, 0.95); } } }
function L_STAR(S, M, a) { var i, x, y; for (i = 0; i < 22; i++) { x = 44 + m_floor(hsh(i * 3.1) * 62); y = 2 + m_floor(hsh(i * 7.7 + 2) * 28); if (DD[B[pI(x, y)]] < 0.1) blend((y * W + x) * 3, [240, 246, 255], a * (0.5 + 0.35 * m_sin(S.T * 0.7 + i * 2))); } }
var FTM = [4.2, 3.3, 5, 3.6, 4.6];
function L_FLASH(S, M, w3) { /* all that faces the lightning answers with a bright edge */ var x, y, o, p, d, q = S.fl, c = CMIX(['#ffffff', '#fff0dc', '#ecf0ff'], w3);
  for (y = 6; y < 62; y++) for (x = 1, p = y * ST + 1 + PO, o = (y * W + 1) * 3; x < 127; x++, p++, o += 3) { d = DD[B[p]]; if (d < 0.95 || d > 6.2 || ZONE[y * W + x]) continue; if (DD[B[p - ST]] < d - 0.4 || DD[B[p + (x < 88 ? 1 : -1)]] < d - 0.4) blend(o, c, q * (d > 3.7 && d < 5 ? 0.85 : 0.36)); } }
function L_POOL(S, M, g, a) { /* moonlight lies in the open glade */ var x, y, o, q, u; for (y = 43; y < 62; y++) for (x = 24, o = (y * W + 24) * 3; x < 120; x++, o += 3) { if (!isG(M, B[pI(x, y)])) continue; u = m_abs((x - 71 + (y - 50) * 1.2) / 44); q = a * (1 - smooth01(u, 0.55, 1)); if (q > 0.01) blend(o, g, q); } }
function L_BACK(S, M, w3) { /* snow, hail and rain leave their mark on the backs */ var i, a, x, y, p, q = clamp(S.W[3] * 1.3 - 0.2, 0, 1) + 0.8 * clamp(S.W[9] * 1.2 - 0.3, 0, 1), c = CMIX(['#ffffff', '#f0e4f8', '#c8d8ff'], w3), d, z; if (q < 0.05) return; for (i = 0; i < 5; i++) { a = S.A[IDS[i]]; if (a.far || a.mv) continue; z = SPEC[a.id].z; for (x = m_ceil(a.x - 8 * z); x < a.x + 6 * z; x++) { if (x < 0 || x > 127 || S.W[9] > 0.4 && x % 3 !== 0) continue; for (y = m_max(1, m_round(a.gyv - 26 * z)); y < a.gyv; y++) { d = DD[B[pI(x, y)]]; if (d >= 4 && d < 4.3) { blend((y * W + x) * 3, c, q * 0.9); if (z > 0.8 && S.W[3] > 0.5 && hsh(x) > 0.4 && B[pI(x, y + 1)] > 0) blend(((y + 1) * W + x) * 3, c, q * 0.6); break; } } } } }
/* the far thundercloud: the shared storm front in flat paper tones, only where sky shows; S.dfa fades sun and moon out behind it */
var SKYM_ = null, SKYMASK = new Uint8Array(128 * 64);
function FRONT(S, M, w3, T, dt) { var f = S.sfr || (S.sfr = STORMF.make({ id: 'deerwoods', x0: 18, x1: 112, y1: 40, top: 0, base: 21, ground: 34, size: 'medium', designs: 'ABC', free: [40, 92], light: 1, from: 1, levels: 6, haze: 0 })), x, y, i, j, c; STORMF.step(f, smooth01(S.W[11], 0, 0.45), T); S.dfa = S.dfa === undefined ? (f.on ? 0 : 1) : clamp(S.dfa + (f.on ? -dt : dt) / 1.5, 0, 1); if (!f.on) return; if (!SKYM_) { SKYM_ = new Uint8Array(256); ['sky', 'sk1', 'sk2'].forEach(function (n) { SKYM_[M[n]] = 1; }); } for (y = 0, j = 0; y < 40; y++) for (x = 0, i = pI(0, y); x < 128; x++, i++, j++) SKYMASK[j] = SKYM_[B[i]] || 0;
  c = [5, 2, 1, 3, 4].map(function (n) { return CMIX([SC.lightning[0].c[n - 1], SC.lightning[1].c[n - 1], SC.lightning[2].c[n - 1]], w3); }); c.push(mix(c[4], '#ffffff', 0.45)); STORMF.draw(f, fb, 128, 64, w3, [SCOL('s', S, w3), SCOL('g', S, w3)], c, SKYMASK); }
function POST(k, S, M) {
  DEPTHS(S, M);
  var w3 = k.w3, dt = k.dt, g = SCOL('g', S, w3), n = SCOL('n', S, w3), sk = SCOL('s', S, w3), a, W_ = S.W, cl = W_[0], pa = W_[6], wi = W_[5], sn = W_[3], ha = W_[9], li = W_[11];
  S.eg = clamp(cl + pa + wi + 0.75 * ha + 0.6 * sn + 0.7 * li + 0.35 * W_[7] + 0.25 * W_[1] + 0.3 * W_[4], 0, 1);
  if (S.cov > 0.03) L_SNOW(S, M, w3); if (S.wet > 0.03) L_WET(S, M, w3, sk, g, n);
  a = (0.55 * (cl + pa + wi) + 0.45 * sn + 0.4 * ha + 0.3 * li) * w3[2]; if (a > 0.02) L_POOL(S, M, g, a * 0.8);
  a = w3[1] * (0.62 * (cl + wi) + 0.5 * pa + 0.42 * ha + 0.34 * sn + 0.36 * li + 0.16 * W_[1] + 0.16 * W_[4] + 0.2 * W_[7]); if (a > 0.02) L_LOW(S, M, g, a);
  L_CAST(S, M, w3, n); if (S.cov > 0.25) L_TRACK(S, M, w3, dt); L_WATER(S, M, w3, g, sk); L_FLOOD(S, M, g);
  a = (cl * 0.6 + wi * 0.3 + pa * 0.26 + sn * 0.16 + ha * 0.18) * (w3[0] + 0.62 * w3[2]); if (a > 0.02) L_BEAM(S, M, w3, g, a);
  a = pa * (0.24 * w3[0] + 0.2 * w3[1] + 0.3 * w3[2]); if (a > 0.02) L_SHADE(S, a);
  a = w3[2] * (cl + 0.7 * pa + 0.7 * wi + 0.4 * ha + 0.5 * li); if (a > 0.05) L_STAR(S, M, a);
  FRONT(S, M, w3, k.t, dt); L_BACK(S, M, w3); if (S.fog > 0.02) L_FOG(S, M, mix(sk, g, 0.12), S.fog);
  if (S.ice > 0.05) L_ICE(S, M, w3); if (S.lfn > 0.1 || S.lf[0].on) L_LEAF(S, M, dt, w3);
  if (S.fl > 0.03) L_FLASH(S, M, w3);
  if (S.wet > 0.05) L_DRIP(S, M, dt, mix(g, sk, 0.3)); L_RAIN(S, M, dt, mix(g, sk, 0.25), w3); L_FLAKE(S, M, dt, w3); if (S.hlf > 0.01 || S.hl[0].on) L_HAIL(S, M, dt, w3);
}
