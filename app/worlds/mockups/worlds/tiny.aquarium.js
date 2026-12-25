/* aquarium: a home fish tank on a teal sideboard beside a window on the garden. Light always comes from the window side (right); the hood has a lamp.
   Fixed place: tall grass, heater, sword plant, treasure chest, castle in the tank; fir, neighbour's house, lawn outside; cat basket under the sill.
   Cast: goldfish, angelfish, betta, spotted catfish, a small shoal of tetras, the ginger cat, and a feeder box on the tank's lid. */
var PG = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
function tab(s) { return s.trim().split(/\s*\|\s*/).map(function (r) { return r.split(/\s+/).map(function (h) { return C('#' + h).slice(); }); }); }
/* one row per scene: day dusk night */
var WT = tab('a8f6e8 80c8a8 5c9cdc|9ce8f4 98a8d8 6c8cd8|b8fad0 a46c90 38a8a8|bcd8d8 98acb0 98d0bc|e2ece0 dcc4a8 98acc0|f4e6ac c8a878 dcb878|94d8dc 58a4a4 60bcc8|e4faff c8dcc8 a0d0f4|b4c0c8 8c98a0 8090a8|ecf6fc b0bcec b0c4f4|e0ccf0 a87098 9080c0|6ca4a4 5c8480 589090');
var WM = tab('58d2e0 3c9494 3068b4|50c0e8 5c7cbc 3c5cac|54dcc8 604c84 1c7888|8cbcc4 6c8898 48949c|c4dcd4 bca49c 7488a4|84bcb4 547c90 487c94|4c9cbc 2c7080 2c6c94|a4def4 7ca8b4 5488c8|889cac 647488 546888|bce0f2 7c90d4 6c88d4|b4a8e0 6c4c80 5c5098|487c8c 385c68 305c6c');
var WB = tab('38a8d6 246484 1c4088|3c94d4 405498 283c80|28b0b8 34306c 105068|689cb0 4c6480 20547c|a4c8c4 948890 54648c|4084a4 2c4c74 20446c|306f9c 1c4864 183864|6cb8e2 4c7898 305898|687c90 48546c 34445e|94c0e4 5464b0 4458a0|848cc8 443064 3c3470|305470 243c50 1c3448');
var SK1 = tab('4cacf4 487cb0 101c50|58b0f0 5470b0 18285c|34b4e4 803858 082c54|b0b8c8 5c6c80 2c3450|dce4e2 b89c94 445068|8ca8bc 3c5474 182c4c|5c8ca8 285060 103048|7c94bc 4c5470 1c3060|8c98a8 48505e 2a3344|ccd6ee 6478bc 2c3c7c|a090d0 503468 201c4c|4c5c78 302c40 141c34');
var SK2 = tab('90d4f8 e8b878 24448c|a4dcf6 c890a0 304c94|80dce0 e86848 14507c|c8d0d8 848c98 404a68|e6ece6 d8b898 58687c|a8c4cc 647c90 284868|7cacbc 407078 1c5064|b8d4ec 98907c 40649c|a8b2ba 687480 404c60|dce6f4 a098d0 4c60ac|ccb8dc b06070 483878|78909c 584858 283850');
var SK3 = tab('dcf4ec ffd870 5088c4|f0f6e0 ffb070 6890c8|ecf8c4 ffb848 4c9cac|e4e4dc e0c494 5c6888|eef2e8 f0d0a0 788ca0|c8dcd8 a8b4b0 44708c|a4ccc8 78a090 387c88|f4fcf4 ffe080 98c0e8|c4c8c8 a4a49c 64727e|f6f0f4 e8b8c8 90a4dc|f8d8a0 f8906c 9068a4|dce0a4 e09458 6c8c84');
var WAL = tab('fbe8a8 b07c78 303c64|f8e4b0 94708c 34406c|fcecb0 a05048 204460|dcd8b8 70706c 544c54|e8e4c8 a89098 50586c|dcc894 706078 5c4848|a8bcb4 405c5c 304458|e4ecdc 8c8088 344c78|bcbcb0 605a5c 443c4c|f0ecdc 7c78ac 40508c|dcc8c8 704458 38305c|94988c 50484c 343c48');
var AMB = tab('ffffff a89478 6484b8|f8fcff a08ca0 6878b8|fffff0 b07068 5090a0|dce4e4 a0a4a0 b0b4a4|eaf0e8 c8ac98 8894ac|e8dcc0 a89480 b09c84|b4d0d8 709898 709cb0|f4fcff a8a890 84a4d0|c4ccd4 8c8c94 80889c|f0f4ff 9ca0d4 8ca0dc|dccce8 885c78 7868a4|94a8ac 6c7474 6c8488');
var SUN = tab('fffcd0 ffc040 c8e0ff|fff8c8 ff9870 c8dcff|fcffc8 ff6830 b0f0f0|ffffff f0d8a0 fff0c0|ffffff ffd4a0 c8d8e8|fff0b8 ffc880 ffcc80|e0ffff b0e0d0 a0f0f0|ffffff ffe880 d8f0ff|fff0e0 ffb090 ffa888|ffffff ffc8d8 d8e4ff|fff0c8 ff9878 c0a8f0|f0f0b0 f0a060 c0e0d0');
var LAWN = tab('78cc70 5c7850 24506c|7cc878 60707c 2c5478|94dc60 804c4c 1c5c68|8cb488 5c7468 34505c|b4ccb0 a89480 50687c|68a888 44686c 24485c|58988c 306060 1c4c58|88c8a0 78845c 3c6890|8c9c94 5c6868 3c4c5c|98c098 70789c 445c8c|98b890 70485c 3c3860|6c8c70 544c48 24404c');
/* scene strengths, day dusk night */
var SHA = [[.30, .1, .2], [.26, .1, .18], [.24, .1, .12], [0, 0, 0], [.06, .05, .04], [0, 0, 0], [0, 0, 0], [.22, .08, .16], [0, 0, 0], [.14, .05, .16], [.06, .05, .05], [0, 0, 0]];
var LOW = [[0, .95, 0], [0, .85, 0], [0, 1, 0], [0, .15, 0], [0, .35, .06], [0, .05, 0], [0, .08, 0], [.05, .9, 0], [0, .05, 0], [.12, .6, .12], [.15, .8, .2], [.03, .4, .05]];
var LMP = [[0, 0, 0], [0, 0, 0], [0, 0, .25], [0, .55, 1], [0, .3, .45], [.75, .9, 1], [.25, .6, .8], [0, 0, 0], [.2, .4, .4], [0, 0, .1], [0, 0, 0], [.6, .75, .85]];
var ORB = [[0, 1, 1], [0, 1, 1], [0, 1, 1], [0, 0, 0], [0, .3, 0], [0, 0, 0], [0, 0, 0], [0, 1, 1], [0, 0, 0], [0, .4, .6], [0, .7, 0], [0, 0, 0]];
/* levels with [wait, seconds up, seconds down] */
var LV = { wi: [.1, .16, 1, .06, .02, .08, .1, .15, .1, .04, 0, .9], ra: [0, 0, 0, 0, 0, .5, 1, 0, 0, 0, 0, .85], ha: [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], sl: [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], sn: [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0], fo: [0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0], sc: [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0], ss: [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], gr: [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], pu: [0, 0, 0, 0, 0, .3, 1, 0, .4, 0, 0, .6], bc: [0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0], he: [0, 0, 0, 0, 0, 0, 0, 0, 1, .25, 0, 0], pd: [0, 0, 0, 0, .25, 1, .8, 0, .6, 0, 0, .7], po: [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] };
var LT = { wi: [1, 7, 6], ra: [3.5, 8, 6], ha: [4, 6, 4], sl: [3.5, 8, 6], sn: [3.5, 8, 6], fo: [1, 11, 11], sc: [6, 13, 13], ss: [6, 11, 11], gr: [5, 11, 12], pu: [6, 12, 13], bc: [2.5, 7, 5], he: [2, 8, 9], pd: [4.5, 8, 9], po: [.5, 6, 6] };

/* ---- the fixed place ---- */
var X0 = 3, X1 = 78, WY = 10, GY = 51, WX0 = 84, SIL = 44, SID = 57, CHX = 45, HEX = 19;
var LMAP = new Float32Array(W * H), SMAP = new Float32Array(W * H), HMAP = new Float32Array(W * H), GRV = [];
(function () {
  var x, y, i; for (y = 7; y < 57; y++) for (x = X0; x < X1; x++) { i = y * W + x; var d = y - 7, hw = 27 + d * 0.3, u = Math.abs(x - 40.5) / hw; LMAP[i] = Math.max(0, 1 - Math.pow(u, 3)) * Math.pow(1 - d / 62, 1.6);
    var f = (x - X0) / (X1 - X0), c = 21 + (1 - f) * 17, w = 9 + (1 - f) * 7; SMAP[i] = Math.pow(f, 1.1) * 0.55 * Math.exp(-Math.pow((y - c) / (w * 1.7), 2)) + 0.62 * Math.exp(-Math.pow((y - c) / w, 4)) * (0.35 + 0.65 * f);
    var r = Math.pow((x - HEX) / 24, 2) + Math.pow((y - 33) / 19, 2); HMAP[i] = r < 1 ? (1 - r) * (1 - r) : 0; }
  for (x = X0; x < X1; x++) GRV.push(Math.round(GY + 0.7 * Math.sin(x * 0.13 + 1) + 0.5 * Math.sin(x * 0.31)));
})();
/* far thunderhead: a leaning tower under a flat anvil, lit from the left. runs: x, y, end, shade 1..5 */

/* ---- bodies, drawn once, all facing right ---- */
function pal(o) { for (var q in o) o[q] = C(o[q]).slice(); return o; }
var FISH = [
  { n: 'gold', tl: 4, s: ['......rrrr......', '.....rrrrrr.....', 'rr..oooooooo....', 'rrrrooooooowkoo.', '.rrroyoyoookkooo', '..rroooyoooooooo', '.rrroyoyooroooom', 'rrrrhhohohhoooo.', 'rr..hhhhhhhhhh..', '.....rr..rr.....'], f: ['...rr...', '...rr...', '..oooo..', '.oooooo.', 'kwoooowk', 'kkooookk', 'oooooooo', 'ooommooo', '.hhhhhh.', '..r..r..'], p: pal({ r: '#ff5040', o: '#ff9028', y: '#ffb840', h: '#ffe088', w: '#ffffff', k: '#30183c', m: '#d85030' }), rest: [36, 45], lane: [13, 60, 33, 39], sp: 9 },
  { n: 'angel', tl: 2, s: ['......yyy.....', '.....yyyk.....', '.....yyyky....', '....kyyyky....', '...wkyyykyy...', 't.wwkwwwkwww..', 'ttwwkwwwkwwew.', 'ttwwkwwwkwwwww', 't.wwkwwwkwww..', '...wkyyykyy...', '....kyyyky....', '.....yyyky....', '.....yyyk.....', '......yyy.....'], f: ['..y..', '..y..', '..y..', '.yky.', '.yky.', '.www.', 'ewwwe', 'wwwww', '.www.', '.yky.', '.yky.', '..y..', '..y..', '..y..'], p: pal({ y: '#ffdc48', w: '#fffce0', k: '#584898', t: '#ffc838', e: '#201840' }), rest: [54, 24], lane: [22, 66, 26, 30], sp: 7 },
  { n: 'betta', lane: [15, 46, 33, 38], sp: 7, p: pal({ m: '#c848c8', d: '#8c34b4', l: '#f078c8', v: '#4456dc', c: '#58c0f8', b: '#b0a0f4', w: '#ffffff', k: '#180c30', o: '#e87890' }) },
  { n: 'cory', tl: 2, s: ['.....ss.......', 's....sss......', 'ss.bbbbbbb....', 'sbbbdbbdbbbb..', 'sbdbbbdbbwkbb.', 'ss.wwwwwwwbbbn', '.....s...s.n..'], f: ['...s...', '..bbb..', '.bbdbb.', 'kbbbbbk', '.wwwww.', '..www..'], p: pal({ b: '#c0c8f0', d: '#4c4890', s: '#8c90d0', w: '#ffffff', k: '#181434', n: '#e8a0a8' }), rest: [56, 50], lane: [12, 33, 50, 50], sp: 6 }
];
var TET = [['r..tt..', '.ttttke', 'r.rrrw.'], ['r.tt..', '.tttke', '..rrw.'], ['r...tt..', 'rtttttke', 'r..rrrw.'], ['r.tt.', '.ttke', '.rrw.'], ['r..ttt.', 'rtttttk', '..rrrw.']];
var TOF = [[0, 0], [-9, -2], [-8, 3], [-18, 0], [-16, 5]];
var TOC = [[0, 0], [-9, -4], [-9, 2], [0, 6], [-9, 8]];
var CAT = {
  sit: ['.......o.o..', '.......ooo..', '......ooooo.', '......oooeo.', '......oowwn.', '.....ooowww.', '....osoooww.', '...ososooww.', '..ooosoooww.', '..oooooooww.', '.oosooooowo.', 'toosoooowow.', 'ttooooooowww'],
  front: ['.o.....o.', '.oo...oo.', '.ooooooo.', '.oeoooeo.', '.oowwwoo.', '..owpwo..', '..oowoo..', '.ooowooo.', '.oowwwoo.', '.oowwwoo.', '.oowwwoo.', '.oowowoo.', '.wwwowww.'],
  loaf: ['..........o.o..', '..........ooo..', '.........ooooo.', '..ooooo..oooeo.', '.oosososoooowwn', 'ooosososoooowww', 'oooooooooooow..', 'tttttwooooowwww'],
  curl: ['...ooooo..o.o..', '.oososososooo..', 'ooosososoooolo.', 'ooooooooooowwn.', 'tttttttoooowww.', '.ttttttttooo...'],
  w1: ['...........o.o..', 't..........ooo..', 't.........ooooo.', 'tt........oooeo.', '.toooooooooowwn.', '..osososooooww..', '..oosososooow...', '..ooooooooow....', '..oo.oo..oo.oo..', '.ww...w..w...w..'],
  w2: ['...........o.o..', '...........ooo..', 't.........ooooo.', 'tt........oooeo.', '.toooooooooowwn.', '..osososooooww..', '..oosososooow...', '..ooooooooow....', '...ooo....ooo...', '...w.w....w.w...'],
  jump: ['............o.o..', '............ooo..', '..oooooo...ooooo.', 'toosososooooooeo.', 'tooosososooooowwn', '.oooooooooooowww.', 'oo..........ow...', 'w............ww..']
};
var CP = pal({ o: '#f08c44', s: '#c85c38', w: '#fff8ec', e: '#285038', n: '#e06878', p: '#e06878', t: '#e07840', l: '#a04830' });

var DEER = [['#.#....', '.##....', '##.....', '.#####.', '.#####.', '.#...#.', '.#...#.'], ['#.#....', '.##....', '##.....', '.#####.', '.#####.', '..#.#..', '..#..#.'], ['.......', '.......', '..####.', '#######', '##.###.', '##.#.#.', '#..#.#.']];

/* who does what: [gold, angel, betta, cory, tetras, cat] by day, dusk, night. cat: spot + pose */
var PLAN = [
  [['bub', 'roam', 'roam', 'roam', 'roam', 'L loaf'], ['food', 'food', 'food', 'roam', 'food', 'L sit'], ['sleep', 'sleep', 'sleep', 'roam', 'sleep', 'N sit']],
  [['light', 'light', 'light', 'roam', 'light', 'L sit'], ['bub', 'roam', 'roam', 'roam', 'roam', 'L loaf'], ['sleep', 'sleep', 'roam', 'light', 'sleep', 'L sit']],
  [['surf', 'surf', 'surf', 'hug', 'surf', 'L sit'], ['surf', 'surf', 'surf', 'hug', 'surf', 'L sit'], ['surf', 'surf', 'surf', 'hug', 'surf', 'L sit']],
  [['food', 'food', 'food', 'roam', 'food', 'N sit'], ['bub', 'roam', 'roam', 'roam', 'roam', 'B curl'], ['sleep', 'sleep', 'sleep', 'roam', 'sleep', 'B curl']],
  [['roam', 'roam', 'roam', 'roam', 'roam', 'L sit'], ['roam', 'roam', 'roam', 'roam', 'roam', 'N sit'], ['sleep', 'roam', 'sleep', 'roam', 'roam', 'L loaf']],
  [['glass', 'glass', 'glass', 'roam', 'glass', 'L sit'], ['food', 'food', 'food', 'roam', 'food', 'B curl'], ['sleep', 'sleep', 'sleep', 'roam', 'sleep', 'B curl']],
  [['ride', 'ride', 'ride', 'roam', 'ride', 'L sit'], ['ride', 'ride', 'ride', 'roam', 'ride', 'N sit'], ['ride', 'ride', 'ride', 'roam', 'ride', 'B curl']],
  [['hide', 'hide', 'hide', 'hide', 'hide', 'B loaf'], ['hide', 'hide', 'hide', 'hide', 'hide', 'B loaf'], ['hide', 'hide', 'hide', 'hide', 'hide', 'B loaf']],
  [['heat', 'heat', 'heat', 'heat', 'heat', 'B curl'], ['heat', 'heat', 'heat', 'heat', 'heat', 'B curl'], ['heat', 'heat', 'heat', 'heat', 'heat', 'B curl']],
  [['nose', 'roam', 'roam', 'roam', 'roam', 'N sit'], ['nose', 'roam', 'roam', 'roam', 'roam', 'L sit'], ['sleep', 'nose', 'sleep', 'roam', 'sleep', 'N sit']],
  [['look', 'look', 'look', 'look', 'look', 'L sit'], ['look', 'look', 'look', 'look', 'look', 'L sit'], ['look', 'look', 'look', 'look', 'look', 'L sit']],
  [['pack', 'pack', 'pack', 'pack', 'pack', 'B loaf'], ['pack', 'pack', 'pack', 'pack', 'pack', 'B loaf'], ['pack', 'pack', 'pack', 'pack', 'pack', 'B loaf']]
];
/* standing places per fish [gold, angel, betta, cory, shoal leader]: x, y, face, layer (1 = behind castle and plant) */
var SPOT = {
  sleep: [[41, 38, -1], [58, 28, 1], [22, 31, -1], [56, 50, -1], [45, 15.5, 1]],
  hug: [0, 0, 0, [62, 50, 1], 0],
  glass: [[66, 35, 1], [68, 20, 1], [43, 37, 1], 0, [51, 20, 1]],
  hide: [[51, 41, 1, 1], [11, 34, 1, 1], [31, 41, 1, 1], [12, 50, 1], [64, 46, 1, 1]],
  heat: [[36, 36, -1], [33, 21, -1], [14, 40, 1], [36, 50, -1], [17, 18, 1]],
  nose: [[69, 44, 1], [70, 33, 1], 0, 0, 0],
  look: [[56, 38, 1], [67, 24, 1], [33, 36, 1], [61, 50, 1], [48, 19, 1]],
  pack: [[46, 39, 1], [28, 20, 1], [51, 24, 1], [62, 50, 1], [23, 33, 1]],
  surf: [[56, 37, 1], [66, 21, 1], [25, 36, 1], 0, [42, 16, 1]],
  food: [[40, 31, 1], [67, 21, 1], [16, 26, 1], 0, [53, 15, 1]]
};

/* ---- the living part: one step of time, no drawing ---- */
function goal(S, f, i, act) {
  var s = SPOT[act] && SPOT[act][i], t = S.t, L, g = S.goal, a; g.x = f.x; g.y = f.y; g.sp = f.sp; g.fc = 0; g.lay = 0; g.z = 0;
  if (act === 'bub') { a = S.bub; if (a < 5.6) { g.x = 40; g.y = clamp(44 - a * 6.4 + 4, 29, 40); g.fc = 1; g.sp = 10; } else { g.x = 39; g.y = 38; g.fc = 1; } return; }
  if (act === 'light') { a = S.px; g.x = a + [-5, 11, -24, -4, 6][i]; g.y = [37.5, 31.5, 32, 50, 15.4][i]; g.fc = Math.cos(t * .34 - i * .1) > 0 ? 1 : -1; g.sp = 10; return; }
  if (act === 'ride') { a = Math.sin(t * 1.15 + (i === 0 || i === 2 ? 0 : 2.4)); g.x = [28, 59, 28, 0, 66][i]; g.y = [20, 35, 35, 0, 17.5][i] + 3.2 * a; g.fc = i === 0 || i === 2 ? 1 : i === 1 ? -1 : 1; g.sp = 13; return; }
  if (s) { a = act === 'surf' ? 1 : 0; g.x = s[0]; g.y = s[1]; g.fc = s[2]; g.lay = s[3] || 0; g.sp = act === 'hide' || act === 'pack' ? 13 : 9;
    if (a) { g.x += 3.4 * Math.sin(t * .5 + i * 1.7) + 1.5 * Math.sin(t * .83 + i); g.y += 1.2 * Math.sin(t * .41 + i * 2.2); }
    if (act === 'nose') g.y += 1.5 * Math.sin(t * .5); if (act === 'hide' && i === 0) g.x += 1.5 * Math.sin(t * .9); if (act === 'heat') g.x += .8 * Math.sin(t * .4 + i * 2); if (act === 'food') { g.x += 1.2 * Math.sin(t * .7 + i * 2); g.y += 1.2 * Math.sin(t * .9 + i * 1.7); } return; }
  /* cruising: betta left, goldfish middle, angelfish right swing to and fro together, so they keep clear of each other */
  if (i < 3) { a = Math.sin(t * .42 - i * .1); g.fc = Math.cos(t * .42 - i * .1) > 0 ? 1 : -1; L = S.F[0].act; g.x = i === 0 ? 43 + 10 * a : i === 1 ? (L === 'roam' ? 62 + 8 * a : L === 'nose' ? 46 + 7 * a : 63 + 6 * a) : L === 'roam' ? 19 + 6 * a : 15 + 3 * a; g.y = i === 0 ? 37 + 1.5 * Math.sin(t * .31) : i === 1 ? (L === 'nose' ? 30.5 : 32) + .9 * Math.sin(t * .37) : 33 + 3 * Math.sin(t * .27 + 1); g.z = S.now === 4 ? smooth01(Math.sin(t * .28 + i * 1.6), -.5, .7) : 0; return; }
  L = i < 4 ? FISH[i].lane : [27, 64, 15.4, 16]; f.wt -= S.dt; if (f.wt <= 0 || Math.abs(f.x - f.wx) < 3) { f.wn++; f.wt = 11; a = hsh(f.wn * 3.3 + i * 17); f.wx = f.wx > (L[0] + L[1]) / 2 ? L[0] + a * 11 : L[1] - a * 11; f.wy = L[2] + hsh(f.wn * 5.1 + i * 7) * (L[3] - L[2]); }
  g.x = f.wx; g.y = f.wy; g.z = S.now === 4 ? smooth01(Math.sin(t * .28 + i * 1.6), -.5, .7) : 0; if (S.now === 4) g.sp *= .8;
}
function swim(f, g, dt) {
  var dx = g.x - f.x, ad = Math.abs(dx), v, e; if (g.fc && ad < 5) { if (ad < 3.5) f.d = g.fc; } else if (ad > (dx * f.d > 0 ? 0 : 4)) f.d = dx > 0 ? 1 : -1;
  f.h = f.h < f.d ? Math.min(f.d, f.h + dt / .42) : Math.max(f.d, f.h - dt / .42);
  v = clamp(dx * .9, -g.sp, g.sp); if (v * f.h < 0) v = clamp(v, -2.5, 2.5); else v *= Math.abs(f.h);
  e = 1 - Math.exp(-dt * 2.2); f.vx += (v - f.vx) * e; f.vy += (clamp((g.y - f.y) * .8, -g.sp * .65, g.sp * .65) - f.vy) * e; f.x += f.vx * dt; f.y += f.vy * dt; f.x = clamp(f.x, X0 + 8, X1 - 8);
  f.w += dt * (3.2 + Math.min(9, (Math.abs(f.vx) + Math.abs(f.vy)) * .8 + (g.push || 0))); f.z += clamp(g.z - f.z, -dt * .5, dt * .5);
}
function catStep(S, K, want, dt) {
  var sp = want.charAt(0), ps = want.slice(2), tx = sp === 'L' ? 91 : sp === 'N' ? 86 : 109, lv = sp === 'L' ? 0 : 1, d = 0, gx = tx;
  if (K.j >= 0) { K.j += dt / .62; K.y = lerp(K.lv ? SID : SIL, K.lv ? SIL : SID, K.j * K.j * (3 - 2 * K.j)) - 5 * Math.sin(PI * clamp(K.j, 0, 1)); if (K.j >= 1) { K.j = -1; K.lv = 1 - K.lv; K.y = K.lv ? SID : SIL; K.land = .25; } return; }
  if (K.land > 0) { K.land -= dt; return; }
  if (K.lv !== lv) gx = 97; if (Math.abs(K.x - gx) > .4) d = K.x < gx ? 1 : -1;
  var face = d || (K.lv !== lv ? 1 : sp === 'N' || ps === 'curl' ? -1 : 1), pw = d ? 'walk' : K.lv !== lv ? 'loaf' : ps;
  if (K.pose !== pw) { if (K.tr <= 0) { K.tr = .5; K.to = pw; } K.tr -= dt; if (K.tr <= 0) { K.pose = pw; K.tr = 0; } return; }
  K.tr = 0; if (K.h !== face) { K.h = K.h < face ? Math.min(face, K.h + dt / .22) : Math.max(face, K.h - dt / .22); return; }
  if (d) { K.x += d * Math.min(9 * dt, Math.abs(gx - K.x)); K.st += dt * 3.4; return; }
  if (K.lv !== lv) { K.j = 0; }
}
function step(S, dt) {
  var now = S.now, i, j, g, f, q, act, pl = PLAN[now][S.ph], big = [0, 1, 2]; S.t += dt; S.dt = dt; S.ch += dt; S.g += dt * (.8 + S.L.wi * 2);
  for (q in LV) { var tg = LV[q][now], ti = LT[q], L = S.L; if (S.ch > (tg > L[q] ? ti[0] : .3)) L[q] = tg > L[q] ? Math.min(tg, L[q] + dt / ti[1]) : Math.max(tg, L[q] - dt / ti[2]); }
  S.px = 48 + 10 * Math.sin(S.t * .34);
  /* big bubble from the chest */
  S.bub += dt; if (S.bub > 8.5 && now !== 10) S.bub = 0;
  for (i = 0; i < 5; i++) {
    f = S.F[i]; if (f.act !== pl[i]) { f.aw += dt; if (!f.act || f.aw > [.2, .9, .5, 1.3, .1][i]) { f.act = pl[i]; f.aw = 0; } } else f.aw = 0; act = f.act; goal(S, f, i, act); g = S.goal; g.push = act === 'surf' ? 4 : act === 'sleep' ? -1.4 : 0;
    /* keep clear of each other */
    if (i < 4 && g.lay !== f.lay) { if (f.y < 23 && f.x < 45 && f.x > 14) f.lay = g.lay; else { g.x = [41, 21, 31, 34][i]; g.y = [20, 18, 21, 19][i]; g.fc = 0; g.sp = 14; } }
    else if (i < 3 && !g.lay && Math.abs(g.x - f.x) > 6) for (j = 0; j < 3; j++) if (j !== i && !S.F[j].lay) { var o = S.F[j], ax = Math.abs(o.x - f.x), dy = f.y - o.y, r = i === 1 || j === 1 ? 12.5 : 10.5; if (ax < 20 && Math.abs(dy) < r) g.y = clamp(g.y + (dy >= 0 && !(dy === 0 && i < j) ? 1 : -1) * (r - Math.abs(dy)) * 2.6 * (1 - ax / 26), 18, 43); }
    swim(f, g, dt);
  }
  /* the shoal: the leader is F[4], each of the others trails in its own place */
  var hd = S.F[4], td = pl[4], FO = td === 'heat' || td === 'pack' ? TOC : TOF; for (i = 0; i < 5; i++) { f = S.T[i]; g = S.goal; var wd = hd.d; g.fc = 0; g.z = hd.z; g.lay = 0; g.push = td === 'surf' ? 4 : 0; g.sp = 11 + i * .6;
    if (td === 'hide') { g.x = [65, 65, 66, 65, 68][i]; g.y = [46, 49, 33, 26, 36][i]; g.fc = i & 1 ? 1 : -1; }
    else { g.x = clamp(hd.x + FO[i][0], 9 + i, 72 - i); g.y = hd.y + FO[i][1] + (td === 'heat' || td === 'pack' ? .6 : .8) * Math.sin(S.t * .7 + i * 1.9); if (td !== 'roam' && td !== 'light') g.fc = wd; else if (Math.abs(g.x - f.x) < 4) g.fc = wd; }
    f.lay = td === 'hide' && i !== 3 ? (f.y < 16 || f.x < 50 ? 1 : f.lay) : f.y < 16 || f.x < 50 ? 0 : f.lay; swim(f, g, dt); }
  catStep(S, S.K, pl[5], dt);
  /* the kite: blown into the fir on a windy day or evening, and away again */
  S.kt = clamp(S.kt + (now === 2 && S.ph < 2 ? (S.ch > .8 ? dt / 2.5 : 0) : -dt / 2.2), 0, 1);
  /* a deer crosses the misty lawn from behind the house to behind the fir and grazes on the way */
  var D = S.D; D.w -= dt; if (D.x >= 116) { if (now === 4 && S.ch > 6 && D.w <= 0) { D.x = 115.9; D.n = 0; } } else { D.p = D.w > 0; D.go = !D.p; if (now !== 4) D.w = Math.min(D.w, 0); if (!D.p) { D.x -= dt * 2.3; D.s += dt * 2; if (D.n === 0 && D.x < 105.5 && now === 4) { D.n = 1; D.w = 12; } if (D.x < 82) { D.x = 116; D.w = 3; } } }
  /* the feeder's flap: flakes fall once it is open */
  var feed = pl[4] === 'food' && S.ch > 2; S.hy = clamp(S.hy + (feed ? dt / 2.2 : -dt / 2), 0, 1);
  if (S.hy >= 1) { S.fa += dt; if (S.fa > .55) { S.fa = 0; S.P.push({ x: 69 + hsh(S.t * 7) * 6, y: 8, s: hsh(S.t * 3.7), l: 0 }); } }
  for (i = S.P.length - 1; i >= 0; i--) { f = S.P[i]; f.l += dt; if (f.y < WY) f.y += dt * 9; else { f.y += dt * (1.3 + f.s); f.x -= dt * (4.4 + 2.5 * f.s) * (f.x > 14 ? 1 : 0); } var eat = f.y > 27; for (j = 0; j < 5; j++) if (f.y > 12 && Math.abs(S.F[j].x + S.F[j].d * [8, 6, 8, 7, 3][j] - f.x) < 2 && Math.abs(S.F[j].y - f.y) < 3) eat = 1; if (eat) S.P.splice(i, 1); }
  S.fz += dt; if ((now === 10 && S.fz > 6.5 || now === 11 && S.fz > 13) && S.ch > 6) S.fz = 0;
}

/* ---- drawing helpers ---- */
/* the betta: slim blue body, head to the right; one broad tail sail streams behind, a fin above and one below; the cloth ripples from body to tip.
   It turns by narrowing to a three-quarter view and widening again on the other side: no front view. */
var BBOD = ['....vvvvv....', '..vvvvvvvvv..', 'vvvcvcvvvwkv.', 'vvvvcvcvvkkvv', '.vvcvcvvvvvoo', '..bbbbbbbbbb.', '....bbbbb....'], BW = 22, BH = 15, BG = [];
function betta(p, cx, cy, h, ph, rim, ra) {
  var x, y, i, j, u, q, n, x0, y0, c, last, mid, up, dn, r; for (i = 0; i < BW * BH; i++) BG[i] = null;
  function put(x, y, c) { y = Math.round(y); if (y >= 0 && y < BH) BG[y * BW + x] = c; }
  /* tail: columns 10 down to 0, away from the body; narrow at the root, fuller behind, a shallow notch at the end */
  for (x = 0; x < 11; x++) { u = (10 - x) / 10; r = Math.sin(ph - u * 3) * u; mid = 7 + u * .9 + r * 1.2; up = 1.2 + 3.1 * Math.pow(u, .75); for (y = Math.round(mid - up); y <= Math.round(mid + up); y++) { q = (y - mid) / up; if (x < 2 && Math.abs(q) < .42 - x * .25) continue; put(x, y, u < .16 ? p.v : u < .36 ? p.d : Math.abs(q) < .16 || Math.abs(q) > .8 ? p.l : p.m); } }
  /* a swept fin on the back and one under the belly */
  for (x = 10; x < 17; x++) { u = (16 - x) / 6; r = Math.sin(ph + 1 - u * 2) * .5 * u; i = Math.round(4 - 2.7 * Math.sqrt(u) + r); for (y = i; y < 6; y++) put(x, y, y === i ? p.l : p.d); j = Math.round(10 + 2.3 * Math.sqrt(u) + r); for (y = 9; y <= j; y++) put(x, y, y === j ? p.l : p.d); }
  for (j = 0; j < 7; j++) for (i = 0; i < 13; i++) { c = p[BBOD[j].charAt(i)]; if (c) put(9 + i, 4 + j, c); }
  q = .4 + .6 * clamp((Math.abs(h) - .12) / .88, 0, 1); n = Math.round(BW * q); x0 = Math.round(cx - n / 2); y0 = Math.round(cy - BH / 2);
  for (j = 0; j < BH; j++) { last = -1; for (i = 0; i < n; i++) { u = Math.min(BW - 1, Math.floor(((h > 0 ? i : n - 1 - i) + .5) / n * BW)); c = BG[j * BW + u]; if (c) { span(x0 + i, x0 + i + 1, y0 + j, c, 1); last = i; } } if (last >= 0 && ra > .03) span(x0 + last, x0 + last + 1, y0 + j, rim, ra); }
}
/* a body facing h: full side, narrowed, front view, narrowed, other side; the tail folds with wag 0..1; rim lights the side to the right */
function body(rows, fr1, p, cx, cy, h, tl, wag, rim, ra) {
  var s = Math.abs(h), R = s < .36 && fr1 ? fr1 : rows, w = R[0].length, H1 = R.length, tn = R === fr1 ? 0 : tl * (1 - .38 * wag), t0 = R === fr1 ? 0 : tl, w1 = w - t0 + tn, q = R === fr1 ? 1 : .5 + .5 * clamp((s - .36) / .64, 0, 1), n = Math.max(2, Math.round(w1 * q)), full = w * q, x0 = Math.round(cx - full / 2 + (h > 0 ? full - n : 0)), y0 = Math.round(cy - H1 / 2), i, j, u, c, ch, last;
  for (j = 0; j < H1; j++) { last = -1; c = null; for (i = 0; i < n; i++) { u = (h > 0 ? i : n - 1 - i) + .5; u = u / n * w1; u = u < tn ? u / tn * t0 : u - tn + t0; ch = p[R[j].charAt(Math.min(w - 1, u | 0))]; if (ch) { span(x0 + i, x0 + i + 1, y0 + j, ch, 1); last = i; } } if (last >= 0 && ra > .03) span(x0 + last, x0 + last + 1, y0 + j, rim, ra); }
}
function lit(p, m) { var o = {}, q; for (q in p) o[q] = [Math.min(255, p[q][0] * m[0]), Math.min(255, p[q][1] * m[1]), Math.min(255, p[q][2] * m[2])]; return o; }
function mul(c, m) { c = C(c); return [Math.min(255, c[0] * m[0]), Math.min(255, c[1] * m[1]), Math.min(255, c[2] * m[2])]; }
/* one smooth lopsided cloud */
function cloud(cx, by, w, h, top, mid, bot) {
  if (w < 4 || h < 1.5) return; var x, x0 = Math.floor(cx - w / 2), x1 = Math.ceil(cx + w / 2);
  for (x = x0; x < x1; x++) { var u = (x + .5 - x0) / (x1 - x0), e = Math.sqrt(1 - Math.pow(Math.abs(2 * u - 1), 6)), p = e * Math.max(.36, Math.sqrt(Math.max(0, 1 - Math.pow((u - .46) / .27, 2))), .62 * Math.sqrt(Math.max(0, 1 - Math.pow((u - .76) / .2, 2))), .5 * Math.sqrt(Math.max(0, 1 - Math.pow((u - .18) / .16, 2)))), y0 = Math.round(by - h * p), y1 = Math.round(by + e), n = y1 - y0; if (n < 1) continue; var a = y0 + Math.round(Math.min(4, n * .4)), b = y1 - Math.round(Math.min(3, n * .3)); vl(x, y0, a - y0, top); vl(x, a, b - a, mid); vl(x, b, y1 - b, bot); }
}
function band(x0, y, w, h, c, a) { for (var x = 0; x < w; x++) { var f = Math.sin(PI * (x + .5) / w), n = Math.max(1, Math.round(h * f)); vl(x0 + x, y - (n >> 1) + Math.round(1.2 * Math.sin(x * .06 + x0 * .01)), n, c, a * Math.min(1, f * 1.7)); } }
/* light of lamp, low sun and heater in the water */
function glowTank(la, lc1, lo, sc, he) {
  var x, y, i, p, a, b, h, r = lc1[0] * la, g = lc1[1] * la, bl = lc1[2] * la, r2 = sc[0] * lo, g2 = sc[1] * lo, b2 = sc[2] * lo, v, u; if (la + lo + he < .01) return;
  for (y = 7; y < 57; y++) for (x = X0, p = y * W + x, i = p * 3; x < X1; x++, p++, i += 3) { a = LMAP[p]; b = SMAP[p]; h = HMAP[p] * he; u = fb[i]; v = u + (a * r + b * r2 + 150 * h) * (1.12 - u / 290); fb[i] = v > 255 ? 255 : v; u = fb[i + 1]; v = u + (a * g + b * g2 + 52 * h) * (1.12 - u / 290); fb[i + 1] = v > 255 ? 255 : v; u = fb[i + 2]; v = u + (a * bl + b * b2 + 20 * h) * (1.12 - u / 290); fb[i + 2] = v > 255 ? 255 : v; }
}
/* what the window shows */
function outside(S, V) {
  var L = S.L, w = V.w, T = V.T, t = S.t, x, y, i, j, a, c, q, fo = L.fo, o = box(WX0, 0, W - WX0, SIL), s1 = V.s1, s2 = V.s2, s3 = V.s3, SX = 101;
  for (y = 0; y < 38; y++) { a = (Math.floor(y / 3) * 3 + 1.5) / 36; span(WX0, W, y, a < .5 ? mix(s1, s2, a * 2) : mix(s2, s3, a * 2 - 1), 1); }
  a = V.nF * clamp(w[0] + w[1] * .7 + w[2] + w[7] * .5, 0, 1); if (a > .02) for (i = 0; i < 13; i++) px(WX0 + 1 + hsh(i * 7.3 + 2) * 38, 2 + hsh(i * 3.1 + 1) * 26, '#dce8ff', a * (.5 + .35 * hsh(i) + .12 * Math.sin(t * .8 + i)));
  var sy = 31 - 45 * (1 - V.nd) + 14 * V.nF, my = 15 + 26 * (1 - V.nF); if (V.orb > .01 && V.nd > .02 && V.nF < .98) { pool(SX, sy, 17, V.sun, .5 * V.orb * V.nd * (1 - V.nF)); ell(SX, sy, 4.5, 4.5, mix(V.sun, '#fffbe0', .65), V.orb); }
  if (V.orb > .01 && V.nF > .02) { pool(SX + 1, my, 12, '#6090e0', .45 * V.orb * V.nF); ell(SX + 1, my, 4, 4, '#fff8dc', V.orb); ell(SX + 2.4, my + .8, 1.2, 1.1, '#dcd8c8', V.orb * .8); }
  var top = mix(T('#ffffff', '#6c6c88', '#a4b4e0'), s1, .12), bot = mix(s2, T('#90a8d0', '#ffb878', '#28386c'), .6), mid = mix(top, bot, .5);
  if (w[1] > .02) { a = smooth01(w[1], 0, 1); cloud(66 + (t * 1.5 + 34) % 82, 18, 36 * a, 11 * a, top, mid, bot); band(66 + (t * 1.5 + 78) % 82 - 11, 9, 24, 4 * a, mix(top, mid, .3), a); }
  if (w[2] > .02) for (i = 0; i < 3; i++) band((i * 47 + t * 8) % 110 + 44, 7 + i * 8, 30 - i * 5, 3, mix(top, bot, .6 * V.dkk), .8 * w[2]);
  if (w[3] > .02) for (i = 0; i < 3; i++) band((i * 52 + t * .9) % 130 + 30, 8 + i * 9, 58, 4, mix(s2, i & 1 ? s1 : s3, .6), .75 * w[3]);
  if (w[5] > .02) { band(74 + (t * .7) % 30, 10, 60, 6, mix(s1, s2, .3), .7 * w[5]); band(66 - (t * .5) % 20, 21, 70, 4, mix(s1, s3, .4), .6 * w[5]); }
  if (w[6] > .02) for (x = WX0; x < W; x++) vl(x, 0, Math.round((15 + 2.4 * Math.sin(x * .11 + t * .1)) * smooth01(w[6], 0, 1)), mix(s1, '#203048', .25));
  if (w[7] > .02) for (x = WX0; x < W; x++) { y = Math.round((8 + (x - WX0) * .33 + 1.4 * Math.sin(x * .17)) * smooth01(w[7], 0, 1)); vl(x, 0, y, mix(s1, '#405078', .3)); vl(x, y - 3, 3, mix(s1, s3, .3)); }
  if (w[8] > .02) { for (x = WX0; x < W; x++) vl(x, 0, Math.round(12 * smooth01(w[8], 0, 1) + 1.5 * Math.sin(x * .08)), mix(s1, '#505868', .22)); band(80 - (t * .6) % 16, 20, 66, 4, mix(s1, s3, .35), .7 * w[8]); }
  if (V.sf.on) { var sm = []; for (i = 0; i < 8192; i++) sm[i] = i % 128 >= WX0 && i < SIL * 128 ? 1 : 0; if (V.sf.on) STORMF.draw(V.sf, fb, 128, 64, V.T3, [s1, s2, s3], null, sm); }
  if (w[11] > .02) { a = smooth01(w[11], 0, 1); c = mix(s1, '#101428', .3); q = mix(c, s2, .55); for (x = WX0; x < W; x++) { y = Math.round((31 - 14 * Math.pow((x - WX0) / 44, 1.7) + 1.6 * Math.sin(x * .31) + Math.sin(x * .73) + Math.sin(t * .3 + x * .1)) * a); vl(x, 0, y, q); vl(x, 0, Math.round(y * .62 + Math.sin(x * .2) * 2 * a), c); } if (V.fl > .03) pool(98, 12, 20, '#c8d4f0', .45 * V.fl * a); }
  /* land */
  var hz = mix(s3, s2, .5 * fo), sn = L.sc, white = T('#ffffff', '#c8c4f0', '#a8bcf0'), ln = mix(mix(V.lawn, white, sn * .95), T('#b8c4cc', '#8890a0', '#6c7c94'), L.ss * .55), hill = mix(mix(s3, V.lawn, .5), white, sn * .6); hill = mix(hill, hz, fo * .92);
  for (x = WX0; x < W; x++) { y = Math.round(33 + 1.8 * Math.sin(x * .1 + 2)); vl(x, y, 38 - y, hill); } ln = mix(ln, hz, fo * .5); rect(WX0, 36, 44, 8, ln); rect(WX0, 36, 44, 1, mix(ln, V.sun, .35 * (1 - V.nF))); 
  if (V.orb > .1 && V.nd > .1) for (y = 36; y < 42; y++) hl(SX - 2 - (y - 36), y, 5 + (y - 36) * 2, V.sun, .4 * V.orb * V.nd * (1 - .6 * V.nF));
  if (w[1] > .02) { x = 78 + (t * 1.5 + 34) % 84 - 10; for (y = 37; y < 43; y++) hl(x - 11 - (y - 37 < 3 ? y - 37 : 42 - y), y, 22 + 2 * (y - 37 < 3 ? y - 37 : 42 - y), mix(ln, T('#3c7088', '#383c60', '#10244c'), .6), w[1] * .7); }
  if (L.pu > .02) { ell(101, 40.5, 11 * L.pu, 2.2 * L.pu, mix(s3, s2, .5)); hl(98, 40, 6 * L.pu, mix(s3, '#ffffff', .4)); if (L.ra > .1) for (i = 0; i < 3; i++) { a = (t * 1.1 + i * .37) % 1; hl(94 + i * 6 - a * 2, 40 + (i & 1), 1 + a * 4, '#ffffff', (1 - a) * .7 * L.ra); } }
  /* fir */
  var fx = 90, sw = L.wi * (2.6 + 2.2 * Math.sin(S.g * .9)), g1 = mix(mul('#48a878', V.am), hz, fo * .72), g2 = mix(mul('#2c7c68', V.am), hz, fo * .72); rect(fx - 1, 34, 2, 4, mix(mul('#906068', V.am), hz, fo * .7));
  for (y = 9; y < 35; y++) { j = (y - 9) % 7; i = 9 + (y - 9 - j); a = 1 + (y - 9) * .16 + j * .62; q = Math.round(sw * Math.pow((35 - y) / 26, 1.6)); x = Math.round(fx - a) - q; span(x, Math.round(fx + a) - q, y, g2, 1); span(Math.round(fx + a * .1) - q, Math.round(fx + a) - q, y, g1, 1); if (V.lo > .1) span(Math.round(fx + a) - q - 1, Math.round(fx + a) - q, y, V.sun, .7 * V.lo); if (sn > .02 && j > 3) { span(x, x + Math.round(a * 2 * sn * .75), y, white, sn); } }
  /* the snowman */
  if (sn > .03) { a = smooth01(sn, 0, .5); q = smooth01(sn, .35, .75); c = smooth01(sn, .65, 1); i = mix(white, '#ffffff', .5); j = mix(white, T('#7890c8', '#6c70b8', '#4c60b0'), .55); ell(105.5, 42 - 3 * a, 3.6 * a, 3.2 * a, j); ell(104.9, 41.6 - 3 * a, 2.9 * a, 2.7 * a, i); if (q > .1) { ell(105.5, 42 - 6 * a - 2 * q, 2.8 * q, 2.6 * q, j); ell(105, 41.7 - 6 * a - 2 * q, 2.1 * q, 2 * q, i); } if (c > .1) { ell(105.5, 33 - 1.4 * c, 2.3 * c, 2.1 * c, j); ell(105, 32.8 - 1.4 * c, 1.7 * c, 1.7 * c, i); if (c > .35) { j = Math.round(3 * (1 - c)); px(104, 31 + j, '#282848'); px(106, 31 + j, '#282848'); hl(103, 32 + j, 2, '#ff8030'); hl(103, 34 + j, 5, '#e04058'); vl(107, 34 + j, 3, '#e04058'); hl(103, 29 + j, 5, '#484078'); rect(104, 27 + j, 3, 2, '#484078'); } } }
  /* the kite, caught in the fir: no string, the tail flapping downwind */
  if (S.kt > .02) { a = smooth01(S.kt, 0, 1); q = Math.round(sw * Math.pow((35 - 17) / 26, 1.6)); x = Math.round(lerp(134, 95 - q + .8 * Math.sin(S.g * 4.3), a)); y = Math.round(lerp(6, 17 + .6 * Math.sin(S.g * 5.7), a)); c = mul('#f04860', V.a2); q = mul('#ffd848', V.a2); for (i = -3; i <= 3; i++) { j = 3 - Math.abs(i); hl(x - j, y + i, j * 2 + 1, i < 0 ? c : q); } for (i = 1; i < 5; i++) rect(x - i * 2, y + 3 + i + Math.round(1.3 * Math.sin(S.g * 6 - i * 1.4)), 1, 1, i & 1 ? c : q); }
  var D = S.D; if (D.x < 116) { c = mix(mul('#a07880', V.am), hz, .28 + .3 * (.5 + .5 * Math.sin(t * .5))); q = Math.sin(D.s * 2.2) > 0; for (i = 0; i < 7; i++) for (j = 0; j < 7; j++) if (DEER[D.p ? 2 : D.go && q ? 1 : 0][i].charAt(j) === '#') px(Math.round(D.x) - 3 + j, 31 + i, c); }
  /* neighbour's house */
  var hw = mix(mul('#fff0dc', V.am), hz, fo * .68), hr = mix(mix(mul('#e86858', V.am), white, sn * .96), hz, fo * .68), hd = mix(mul('#7888c0', V.am), hz, fo * .7), ex = L.sc + L.sl + V.nd; rect(117, 17, 3, 7, mix(hr, '#803048', .3)); 
  if (ex > .3) for (i = 0; i < 3; i++) { a = (t * .13 + i / 3) % 1; ell(118.5 - a * 9 * (.3 + L.wi), 15 - a * 11, 1 + a * 2, 1 + a * 1.4, mix(s2, '#ffffff', .5), (1 - a) * .6 * Math.min(1, ex)); }
  rect(107, 27, 15, 12, hw); if (V.lo > .1) vl(107, 27, 12, V.sun, .8 * V.lo); for (i = 0; i < 9; i++) hl(114 - i, 19 + i, 1 + i * 2, hr); hl(105, 27, 19, mix(hr, '#602848', .25 * (1 - sn)));
  rect(109, 30, 4, 4, mix(hd, '#ffd870', V.hl)); rect(116, 31, 4, 8, mix(mul('#48a0a0', V.am), hz, fo * .68)); if (V.hl > .05) pool(111, 32, 8, '#ffb850', .4 * V.hl); vl(111, 30, 4, hw, .6);
  if (L.ss > .1) for (i = 0; i < 6; i++) vl(106 + i * 3, 28, 1 + Math.round((1 + (i * 7) % 3) * L.ss), '#e8f4ff', .9);
  if (w[4] > .02) { for (i = 0; i < 2; i++) band((t * (1 + i * .5) + i * 55) % 120 + 34, 24 + i * 9, 54, 7, mix(s3, s2, .3), .5 * fo); }
  /* falling weather */
  a = L.ra; var sl = .05 + .55 * w[11], n; if (a > .02) for (i = 0, n = 48 * a; i < n; i++) { y = (hsh(i * 3.7) * 52 + t * (46 + i % 3 * 7)) % 52 - 4; x = WX0 + (hsh(i * 5.3) * 46 - y * sl + 92) % 46; line(x, y, x - 4 * sl, y + 3 + 3 * w[6], mix(s3, '#ffffff', .6), .75); }
  if (L.ha > .02) for (i = 0; i < 20 * L.ha; i++) { q = (hsh(i * 3.7) + t * (.8 + .3 * hsh(i))) % 1; x = WX0 + 2 + hsh(i * 5.3) * 40; y = q < .7 ? q / .7 * 40 : 40 - 6 * Math.sin((q - .7) / .3 * PI); if (q > .7) x += (q - .7) * 12 * (i & 1 ? 1 : -1); rect(x, y, 2, 2, '#ffffff'); }
  if (L.sl > .02) for (i = 0; i < 26 * L.sl; i++) { y = (hsh(i * 3.7) * 50 + t * (20 + i % 4 * 4)) % 50 - 3; x = WX0 + (hsh(i * 5.3) * 46 - y * .22 + 92) % 46; if (i % 3) vl(x, y, 3, '#d8e4ec', .7); else rect(x, y, 2, 2, '#ffffff', .95); }
  if (L.sn > .02) for (i = 0; i < 38 * L.sn; i++) { y = (hsh(i * 3.7) * 46 + t * (4 + 3 * hsh(i * 9.1))) % 46 - 2; x = WX0 + (hsh(i * 5.3) * 44 + 2 * Math.sin(t * .6 + i) + 88) % 44; if (i % 3 === 0) rect(x, y, 2, 2, T('#ffffff', '#fff0f8', '#dce8ff')); else px(x, y, T('#ffffff', '#fff0f8', '#dce8ff')); }
  if (w[2] > .1) for (i = 0; i < 4; i++) { q = (t * .22 + i * .27) % 1; rect(130 - q * 52, 12 + i * 7 + 4 * Math.sin(q * 9 + i), 2, 1, mul(i & 1 ? '#f8b840' : '#78c858', V.a2), w[2]); }
  /* on the pane and the outer ledge */
  a = L.pd; if (a > .02) for (i = 0; i < 9 * a; i++) { q = (t * .06 * (.6 + hsh(i * 2.3)) + hsh(i * 7.7)) % 1.2; x = WX0 + 2 + Math.round(hsh(i * 4.1) * 40); y = q * SIL; vl(x, y - 6, 6, mix(s3, '#ffffff', .4), .28); rect(x, y, 2, 2, '#ffffff', .85); }
  if (L.ss > .02) for (i = 0; i < 5; i++) { q = (t * .035 * (.7 + hsh(i)) + hsh(i * 3.3)) % 1.1; x = WX0 + 3 + i * 9; y = q * 42; ell(x, y, 2.6, 2 * L.ss, '#e4eef4', L.ss * .95); vl(x, y - 6, 5, '#dce8f0', .35 * L.ss); }
  for (x = WX0; x < W; x++) { a = L.sc * (2.6 + 1.6 * Math.sin((x - WX0) * .14 + .6)) + L.ss * (1 + (hsh(x >> 1) > .5 ? 1 : 0)) + L.gr * (1.4 + hsh(x >> 1) * 1.6); if (a > .4) vl(x, SIL - Math.round(a), Math.round(a), L.ss > .4 ? mix('#d0dce4', V.am, .1) : mix(white, s1, (x >> 1) & 1 && L.gr > .3 ? .22 : .04)); }
  unbox(o);
}
/* the still things in the tank, back to front; part 0 behind the hidden fish, part 1 before them */
function decor(S, V, part) {
  var L = S.L, i, j, x, y, m = V.am, wb = V.wb, gg = S.g, bend = L.wi > .3 ? (L.wi - .3) * 1.43 * (1 - .65 * V.w[11]) : 0;
  function H1(c, d) { return mix(mul(c, m), V.wm, Math.min(.75, d + L.fo * .62)); }
  if (part === 0) {
    var P0 = [[6, 25, 1.4], [16, 31, 1.6], [11, 35, 1.8]]; for (i = 0; i < 3; i++) blade(P0[i][0], P0[i][1], P0[i][2], H1(['#2c8c74', '#349c78', '#48b480'][i], .16), H1('#80d890', .2), Math.sin(gg * .8 + i) * 1.1 - bend * 11, gg + i);
    /* heater: glass tube with a pilot light */
    rect(HEX - 1, 23, 3, 19, mix(H1('#d8e8f0', .1), '#ff7840', .75 * L.he)); vl(HEX, 26, 14, mix(H1('#90a8c0', .1), '#ffe0a0', L.he)); rect(HEX - 1, 20, 3, 4, H1('#506090', .05)); px(HEX, 21, L.he > .05 ? '#ff5030' : H1('#60d080', 0)); hl(HEX - 2, 38, 5, H1('#506090', .05));
    rect(60, 41, 9, 11, mix(mul('#403c80', m), V.wb, .35)); if (V.cg > .02) { rect(61, 44, 7, 8, '#ffb858', V.cg * .75); } return;
  }
  var c1 = H1('#ccb8f4', .04), c2 = H1('#9c88d8', .06), c3 = H1('#f47890', .04), c4 = H1('#c85080', .06), dk = H1('#504898', .05), lt = mix(c1, V.sun, .75 * V.lo), wn = mix(dk, '#ffd870', V.cg);
  rect(54, 31, 6, 21, c2); rect(56, 31, 4, 21, c1); for (x = 60; x < 69; x++) { y = 39; j = Math.abs(x - 64) < 4 ? Math.round(42 + (Math.abs(x - 64) > 2 ? 1 : 0)) : 52; vl(x, y, j - y, c1); if (j < 52) px(x, j - 1, c2); } for (i = 0; i < 3; i++) rect(60 + i * 3, 37, 2, 2, c1);
  rect(68, 26, 7, 26, c2); rect(70, 26, 5, 26, c1); if (V.lo > .05) { vl(59, 31, 21, lt); vl(74, 26, 26, lt); vl(73, 26, 26, lt); }
  for (i = 0; i < 6; i++) { hl(57 - Math.round(i * .7), 25 + i, 1 + Math.round(i * 1.4), c3); hl(57 - Math.round(i * .7), 25 + i, Math.round(i * .6), c4); hl(71 - Math.round(i * .8), 19 + i + 1, 1 + Math.round(i * 1.6), c3); hl(71 - Math.round(i * .8), 20 + i, Math.round(i * .7), c4); }
  rect(56, 35, 2, 3, wn); rect(71, 31, 2, 3, wn); hl(60, 45, 1, c2); hl(70, 42, 3, c2); hl(56, 44, 3, c2);
  /* internal filter on the right glass: the current starts here */
  rect(75, 13, 3, 6, H1('#7c90b8', .1)); hl(74, 14, 2, H1('#506090', .1));
  /* sword plant */
  var LF = [[-12, -8, '#2c9470'], [11, -9, '#2c9470'], [-8, -18, '#48b878'], [6, -19, '#48b878'], [-1, -14, '#80dc88']], sx, tx, ty, bx, f; for (i = 0; i < 5; i++) { sx = Math.sin(gg * .8 + i * .9) * 1.1 - bend * (5 + i % 3); bx = 28 + LF[i][0] * .15; tx = 28 + LF[i][0] + sx; ty = 52 + LF[i][1] + bend * 3; var g0 = H1(LF[i][2], L.fo * -.35), g3x = H1('#b8f0a0', L.fo * -.35); line(bx, 52, lerp(bx, tx, .4), lerp(52, ty, .55), H1('#2c8064', 0)); for (j = 0; j <= 7; j++) { f = j / 7; ell(lerp(lerp(bx, tx, .35), tx, f), lerp(lerp(52, ty, .5), ty, f), .7 + 2.6 * Math.sin(PI * (.12 + .82 * f)), .7 + 2.2 * Math.sin(PI * (.12 + .82 * f)), g0); } line(lerp(bx, tx, .4), lerp(52, ty, .55), tx, ty + 1, V.lo > .3 && LF[i][0] > 0 ? mix(g3x, V.sun, .6) : g3x, .8); }
}
/* a broad ribbon leaf with a midrib and a pointed tip */
function blade(x, n, w, c, c2, lean, ph) { for (var j = 0; j < n; j++) { var f = j / n, u = w * Math.sqrt(1 - f) * (1 + .5 * Math.sin(PI * f)), xx = x + lean * f * f + Math.sin(ph * .8 - j * .13) * f * 1.2, a = Math.round(xx - u), b = Math.max(a + 1, Math.round(xx + u)); span(a, b, GY - j, c, 1); if (b - a > 2) span((a + b) >> 1, ((a + b) >> 1) + 1, GY - j, c2, .55); } }
function gravel(S, V) {
  var x, i, m = V.am, c = mix(mul('#ffe0c0', m), V.wt, .1), d = mix(mul('#ffbcb0', m), V.wm, .12), h = mix(mul('#fff0d0', m), V.sun, .3), pc = [mul('#ffe0b0', m), mul('#ff9c98', m), mul('#98d4f0', m)]; for (x = X0; x < X1; x++) { vl(x, GRV[x - X0], 57 - GRV[x - X0], c); px(x, GRV[x - X0], h); } rect(X0, 55, X1 - X0, 2, d); for (i = 0; i < 17; i++) { x = X0 + 2 + i * 4.4; rect(x, 53 + (i * 5) % 3, 2, 1, pc[(i * 7) % 3]); }
  if (V.lo > .05) { rect(24, 52, 34, 3, mix(V.wb, '#201840', .3), .4 * V.lo); rect(60, 52, 18, 2, V.sun, .4 * V.lo); }
}
function chest(S, V) {
  var m = V.am, a = S.bub, op = smooth01(a, 7.6, 8.4) + (a < .5 ? 1 : 1 - smooth01(a, .5, 1.6)); if (a > 1.6 && a < 7.6) op = 0; op = clamp(op, 0, 1); var c = mul('#d87058', m), d = mul('#a84860', m), g = mix(mul('#ffd850', m), V.sun, .4 * V.lo), y = 52, l = Math.round(op * 2); rect(CHX - 5, y - 4, 10, 4, c); rect(CHX - 5, y - 4, 1, 4, d); rect(CHX - 3, y - 4, 1, 4, g); rect(CHX + 2, y - 4, 1, 4, g);
  if (l) { rect(CHX - 4, y - 4 - l, 8, l, mul('#583058', m)); hl(CHX - 3, y - 5, 6, g); } rect(CHX - 5, y - 6 - l, 10, 2, c); hl(CHX - 4, y - 7 - l, 8, mix(c, '#ffffff', .25)); rect(CHX - 3, y - 7 - l, 1, 3, g); rect(CHX + 2, y - 7 - l, 1, 3, g); if (!l) px(CHX, y - 4, g);
}
function bubbles(S, V) {
  var L = S.L, t = S.t, i, u, x, y, wh = mix('#f4ffff', V.sun, .25), bend = L.wi > .3 ? (L.wi - .3) * 1.4 * (1 - .7 * V.w[11]) : 0;
  for (i = 0; i < 6; i++) { u = (S.bb * .14 + i / 6) % 1; y = 44 - u * 34; x = CHX + 1 + Math.sin(u * 8 + i * 2) * 1.3 - bend * u * u * 26; px(x, y, wh, .85); if (i % 2) px(x + 1, y, wh, .6); }
  u = S.bub / 5.6; if (u < 1) { y = 44 - u * 34; x = Math.round(CHX + 2 + Math.sin(u * 9) * 1.6 - bend * u * u * 20); y = Math.round(y); hl(x - 1, y - 2, 3, wh, .95); hl(x - 1, y + 2, 3, wh, .8); vl(x - 2, y - 1, 3, wh, .95); vl(x + 2, y - 1, 3, wh, .8); px(x - 1, y - 1, '#ffffff'); rect(x, y - 1, 2, 3, wh, .2); } else if (u < 1.25) { a = (u - 1) * 4; hl(CHX + 2 - 2 - a * 4, WY, 2, wh, 1 - a); hl(CHX + 2 + 2 + a * 4, WY, 2, wh, 1 - a); } var a;
  /* the air curtain */
  a = L.bc; if (a > .02) { for (i = 0; i < 17; i++) { x = 23 + i * 2.7; if (i / 17 > a * 1.3) break; rect(x, 50, 2, 1, mul('#5870a8', V.am)); for (var j = 0; j < 6; j++) { u = (t * (.34 + .07 * hsh(i * 3.1)) + j / 6 + hsh(i * 7.7)) % 1; if (u > a * 1.15) continue; y = 49 - u * 39; var xx = x + Math.sin(u * 7 + i) * .8; if ((i + j) % 3 === 0) { rect(xx, y, 2, 2, wh, .9); } else { px(xx, y, wh, .85); px(xx, y + 1, wh, .4); } } } hl(23, WY, 46 * a, wh, .7 * a); }
}
W3.add({ id: 'aquarium', name: 'Aquarium', how: 'A home fish tank beside a garden window: goldfish, angelfish, betta, catfish and tetras live through the weather outside with a treasure chest that burps bubbles, an air curtain, a heater to huddle round, a feeder box on the lid and a ginger cat, with sunset and moonlight falling through the glass',
  ev: [],
  draw: function (c, o) {
    var k = wk(c, o), dt = k.dt, S = c.st.aqua, now = PG.indexOf(o.page), ph = o.tod === 'dusk' ? 1 : o.tod === 'night' ? 2 : 0, i, x, y, q, a, f, V = {};
    if (now < 0) now = o.wx === 'storm' ? 11 : o.wx === 'snow' ? 9 : o.wx === 'rain' ? 5 : o.wind >= 20 ? 2 : o.wx === 'cloudy' ? 3 : 0;
    if (!S) {
      S = c.st.aqua = { now: now, ph: ph, W: [], W1: [], ev: ph, ch: 99, t: (k.t || 0), dt: .05, g: 0, L: {}, px: 40, bub: 3, bb: 0, goal: {}, F: [], T: [], K: { x: 91, y: SIL, lv: 0, h: 1, pose: 'sit', tr: 0, j: -1, land: 0, st: 0, to: 'sit' }, kt: now === 2 && ph < 2 ? 1 : 0, D: { x: 116, w: 0, n: 0, s: 0, p: 0, go: 0 }, hy: 0, fa: 0, P: [], fz: 3, hl: ph ? 1 : 0, la: 0 };
      for (q in LV) S.L[q] = LV[q][now]; for (i = 0; i < 12; i++) S.W[i] = S.W1[i] = i === now ? 1 : 0;
      for (i = 0; i < 5; i++) { S.F.push({ x: 20 + i * 11, y: [38, 24, 32, 50, 18][i], sp: i < 4 ? FISH[i].sp : 9, h: 1, d: 1, vx: 0, vy: 0, w: i, z: 0, lay: 0, wx: 30, wy: [38, 24, 32, 50, 18][i], wt: 0, wn: i, act: '', aw: 0 }); S.T.push({ x: 40 + i * 5, y: 18 + i, h: 1, d: 1, vx: 0, vy: 0, w: i * 1.3, z: 0, lay: 0 }); }
      for (i = 0; i < 480; i++) step(S, .05); S.ch = 99;
    }
    if (now !== S.now) { S.now = now; S.ch = 0; } S.ph = ph; step(S, dt); S.bb += now === 10 ? 0 : dt * (.8 + S.L.wi * .5);
    q = 1 - Math.exp(-dt * .45); var act = [], sum = 0; for (i = 0; i < 12; i++) { S.W1[i] += ((i === now ? 1 : 0) - S.W1[i]) * q; S.W[i] += (S.W1[i] - S.W[i]) * q; if (S.W[i] > .004) { act.push(i); sum += S.W[i]; } }
    S.ev = S.ev < ph ? Math.min(ph, S.ev + dt / 10) : Math.max(ph, S.ev - dt / (S.ev > 1 ? 7 : 8)); var nd = smooth01(S.ev, 0, 1), nF = smooth01(S.ev, 1, 2), T3 = [1 - nd, nd * (1 - nF), nF];
    function P(tb) { var r = 0, g = 0, b = 0, m, n, w, v; for (m = 0; m < act.length; m++) for (n = 0; n < 3; n++) { w = S.W[act[m]] / sum * T3[n]; if (w > 0) { v = tb[act[m]][n]; r += v[0] * w; g += v[1] * w; b += v[2] * w; } } return [r, g, b]; }
    function Q(tb) { var r = 0, m, n; for (m = 0; m < act.length; m++) for (n = 0; n < 3; n++) r += S.W[act[m]] / sum * T3[n] * tb[act[m]][n]; return r; }
    V.T = function (d, u, n) { d = C(d); u = C(u); n = C(n); return [d[0] * T3[0] + u[0] * T3[1] + n[0] * T3[2], d[1] * T3[0] + u[1] * T3[1] + n[1] * T3[2], d[2] * T3[0] + u[2] * T3[1] + n[2] * T3[2]]; };
    V.T3 = T3; V.w = S.W; V.nd = nd; V.nF = nF; V.dkk = T3[1]; V.s1 = P(SK1); V.s2 = P(SK2); V.s3 = P(SK3); V.wt = P(WT); V.wm = P(WM); V.wb = P(WB); V.sun = P(SUN); V.lawn = P(LAWN); V.wal = P(WAL); V.orb = Q(ORB); V.lo = Q(LOW); V.la = Q(LMP); a = P(AMB); V.am = [a[0] / 255, a[1] / 255, a[2] / 255]; V.a2 = [Math.min(1, V.am[0] * 1.2), Math.min(1, V.am[1] * 1.2), Math.min(1, V.am[2] * 1.2)];
    a = (V.am[0] + V.am[1] + V.am[2]) / 3; V.lv = [Math.min(1.1, (V.am[0] * .4 + a * .6) * 1.32 + .06), Math.min(1.1, (V.am[1] * .5 + a * .5) * 1.22 + .02), Math.min(1.1, (V.am[2] * .7 + a * .3) * 1.12 + .02)];
    S.hl = clamp(S.hl + (ph && S.ev > .5 ? dt / 1.5 : ph ? 0 : -dt / 1.5), 0, 1); V.hl = Math.max(S.hl * (1 - .35 * S.L.fo), Q(LMP) * .6 * T3[0]); V.cg = clamp(nF * .9 + V.la * .4 + T3[1] * .25, 0, 1);
    V.fl = S.fz < .4 ? smooth01(S.fz, 0, .4) : Math.exp(-(S.fz - .4) * 1.4); V.fl *= clamp(S.W[11] * .6, 0, 1); var sf = S.sfr || (S.sfr = STORMF.make({ id: 'aquarium', x0: WX0, x1: 128, y1: SIL, top: 2, base: 18, ground: 30, free: [WX0 + 2, 126], light: -1, from: 1, size: 'small', designs: 'A' })); STORMF.step(sf, S.W[10], S.t); V.sf = sf; V.fl = Math.max(V.fl, sf.flash); if (V.fl < .01) V.fl = 0;
    room(S, V); outside(S, V); front(S, V); tank(S, V); frame(S, V); cat(S, V);
  } });

/* the wall, the sideboard, the window frame, curtain and basket back */
function room(S, V) {
  var w = V.wal, m = V.am, sb = mul('#58b8bc', m), sl = mix(mul('#98e0d8', m), V.sun, .15 + .3 * V.lo), sd = mul('#4098a4', m), x, y;
  rect(0, 0, W, SID, w); rect(0, 0, X1 + 2, 2, mix(w, '#ffffff', .08)); rect(X1 + 1, SIL + 3, W, 10, mix(w, V.wb, .16));
  rect(0, SID, W, 7, sb); hl(0, SID, W, sl); hl(0, SID + 1, W, mix(sb, sl, .4)); rect(0, 63, W, 1, sd); rect(X0 + 1, SID + 1, X1 - X0 - 2, 1, sd); vl(63, SID + 2, 5, sd, .5);
  if (V.lo > .05 || V.nF > .2) rect(X1 + 4, SID, W - X1 - 4, 2, V.sun, .3 * V.lo);
}
function front(S, V) {
  var m = V.am, fr = mix(mul('#fffaf0', m), V.wal, .1), fd = mix(fr, V.s1, .3), x, y, c = mul('#f08070', m), d = mul('#c85868', m), h = mix(mul('#ffb0a0', m), V.sun, .4 * V.lo), wi = S.L.wi, b, n, e;
  /* curtain at the right edge, blown in by wind */
  for (y = 0; y < SIL + 2; y++) { n = y / SIL; b = 5 + wi * n * (5.5 + 4 * Math.sin(S.g * 1.1 - n * 3.2)) + .8 * Math.sin(n * 5); x = Math.round(W - b); span(x, W, y, c, 1); span(x, x + 1, y, h, 1); e = Math.round(b * .42 + Math.sin(S.g * 1.1 - n * 3) * wi); span(W - e, W - e + 1, y, d, 1); }
  rect(WX0 - 3, 0, 3, SIL, fr); vl(WX0 - 1, 0, SIL, V.lo > .05 ? mix(fd, V.sun, .8 * V.lo) : fd); rect(WX0 - 4, SIL, W, 3, fr); hl(WX0 - 4, SIL, W, mix(fr, V.sun, .3)); hl(WX0 - 4, SIL + 2, W, fd);
}
function waterBack(S, V) {
  var y, a, i, x, sh, c = V.sun, t = S.t, r, py; for (y = 7; y < 57; y++) { a = (Math.floor((y - 7) / 4) * 4 + 2) / 44; span(X0, X1, y, a < .5 ? mix(V.wt, V.wm, a * 2) : mix(V.wm, V.wb, Math.min(1, a * 2 - 1)), 1); }
  a = 0; for (i = 0; i < 12; i++) if (S.W[i] > .004) for (y = 0; y < 3; y++) a += S.W[i] * V.T3[y] * SHA[i][y]; r = S.L.po;
  if (r > .02) rect(X0, WY, X1 - X0, 47, V.wb, .42 * r);
  sh = a * (1 - r); if (sh > .01) for (i = 0; i < 3; i++) { x = 30 + i * 23 + 5 * Math.sin(t * .22 + i * 2.1); py = sh * (.75 + .25 * Math.sin(t * .4 + i * 1.7)); for (y = WY; y < GY; y++) { var q = (y - WY) * .42, w = 8 + i * 2 + (y - WY) * .1; span(Math.max(X0, Math.round(x - q)), Math.min(X1, Math.round(x - q + w)), y, c, py * (1 - (y - WY) / 56)); } }
  if (r > .02) for (y = WY; y < 57; y++) { x = S.px + (30 - y) * .45; span(Math.max(X0, Math.round(x - 12)), Math.min(X1, Math.round(x + 12)), y, mix(V.wt, c, .3), .72 * r); span(Math.max(X0, Math.round(x - 15)), Math.min(X1, Math.round(x + 15)), y, V.wt, .25 * r); }
}
function fishes(S, V, lay) {
  var i, f, e, q, m2 = V.lv, hz = mix(V.wm, V.wt, .5), fo = S.L.fo, z, p, act;
  function pz(p, z) { if (z < .03) return p; var o = {}; for (var q in p) o[q] = mix(p[q], hz, z); return o; }
  /* the shoal */
  var tk = V.T('#2858d8', '#50c0ff', '#58f0ff'), tr = V.T('#f83850', '#ff5058', '#ff5870'), tp = { t: tk, r: tr, w: mul('#ffffff', m2), k: [32, 16, 64], e: mul('#ffffff', m2) };
  for (i = 0; i < 5; i++) { f = S.T[i]; if (f.lay !== lay) continue; z = f.z * fo * .72; body(TET[i], null, pz(tp, z), f.x, f.y, Math.abs(f.h) < .3 ? (f.d > 0 ? .3 : -.3) : f.h, 2, .5 + .5 * Math.sin(f.w * 1.3), V.sun, .5 * V.lo); }
  for (i = 3; i >= 0; i--) { f = S.F[i]; if (f.lay !== lay) continue; q = FISH[i]; z = f.z * fo * (i === 3 ? .3 : .8); if (i === 2) betta(pz(lit(q.p, m2), z), f.x, f.y + .8 * Math.sin(S.t * .9 + 4), f.h, f.w, V.sun, .7 * V.lo + .2 * V.nF * (1 - V.la)); else body(q.s, q.f, pz(lit(q.p, m2), z), f.x, f.y - (i === 3 ? 2 : 0) + (i < 3 ? .8 * Math.sin(S.t * .9 + i * 2) : 0), f.h, q.tl, .5 + .5 * Math.sin(f.w), V.sun, .75 * V.lo + .22 * V.nF * (1 - V.la)); }
}
function tank(S, V) {
  var o = box(X0, 7, X1 - X0, 50), i, x, y, a, f = S.L.fo; waterBack(S, V); gravel(S, V); decor(S, V, 0); fishes(S, V, 1); decor(S, V, 1);
  if (f > .02) { for (i = 0; i < 3; i++) band(((i * 47 + S.t * (1.6 + i * .7)) % 130) - 45, 20 + i * 12, 64, 10, mix(V.wt, '#ffffff', .15 * V.T3[0]), .3 * f); }
  chest(S, V); bubbles(S, V); fishes(S, V, 0);
  for (i = 0; i < S.P.length; i++) { a = S.P[i]; if (a.y >= WY) rect(a.x, a.y, a.s > .5 ? 2 : 1, 1, a.s > .3 ? '#ff7848' : '#ffd050'); }
  /* two leaves stand before the fish */
  a = S.L.wi > .3 ? (S.L.wi - .3) * 1.43 * (1 - .65 * V.w[11]) : 0; blade(4, 21, 1.5, mul('#58c888', V.am), mul('#a0eca0', V.am), Math.sin(S.g * .8 + 4) - a * 3, S.g + 4); blade(9, 15, 1.7, mul('#3cac80', V.am), mul('#90e098', V.am), Math.sin(S.g * .8 + 2) - a * 5, S.g + 2);
  glowTank(V.la * .5, [255, 214, 130], V.lo * .62, V.sun, S.L.he * (.75 + .12 * Math.sin(S.t * .8)));
  if (V.fl > .02) for (x = 0; x < 30; x++) vl(X1 - 1 - x, WY, 47, '#e8dcff', .3 * V.fl * (1 - x / 30));
  /* air under the hood, then the straight water line */
  rect(X0, 7, X1 - X0, WY - 7, mix(mix(V.wal, V.wt, .35), '#fff0b8', .6 * V.la)); hl(X0, WY, X1 - X0, mix(mix(V.wt, '#ffffff', .6), V.sun, .35)); hl(X0, WY + 1, X1 - X0, '#ffffff', .16);
  for (i = 0; i < 3; i++) { x = X0 + (i * 29 + S.g * 3) % 75; hl(x, WY, 7, '#ffffff', .6); }
  unbox(o);
}
function frame(S, V) {
  var m = V.am, g = mix(mul('#f4ffff', m), V.wt, .2), h = mul('#f0686c', m), hl1 = mix(mul('#ffa498', m), V.sun, .3 * V.lo), hd = mul('#c84c60', m), y, x, i, a, f;
  vl(X0 - 1, 5, 52, g); vl(X1, 5, 52, V.lo > .05 ? mix(g, V.sun, .8 * V.lo) : g); hl(X0 - 1, 57, X1 - X0 + 2, g); vl(X0 + 2, 14, 18, '#ffffff', .25); vl(X1 - 2, 22, 9, '#ffffff', .3);
  /* full-width hood */
  f = X1 - X0 + 4; rect(X0 - 2, 2, f, 5, h); hl(X0 - 1, 1, f - 2, hl1); hl(X0 - 2, 2, f, mix(h, hl1, .5)); hl(X0 - 2, 6, f, hd);
  vl(65, 2, 5, hd);
  rect(X0 + 3, 7, X1 - X0 - 6, 1, mix(mix(hd, '#fff8e0', .3), '#fff2b0', V.la));
  for (i = 0; i < S.P.length; i++) { a = S.P[i]; if (a.y < WY) rect(a.x, a.y, a.s > .5 ? 2 : 1, 1, a.s > .3 ? '#ff7848' : '#ffd050'); }
  /* the feeder box, always on the lid; its flap drops to let the flakes go */
  a = smooth01(S.hy, 0, 1); rect(68, 1, 10, 5, mul('#5878d8', m)); hl(69, 0, 8, mul('#88a8f0', m)); hl(68, 1, 10, mul('#b8d0f8', m)); vl(77, 2, 4, mul('#3c54a8', m)); rect(70, 2, 5, 2, mul('#fff4d8', m)); hl(70, 3, 5, mul('#ff9048', m)); if (a > 0) hl(69, 6, 8, mul('#402838', m)); line(68, 6 + a, 68 + 8 * Math.cos(a * 1.35), 6 + a + 6 * Math.sin(a * 1.35), mul('#88a8f0', m), 1);
}
function cat(S, V) {
  var K = S.K, m = V.am, m2 = V.lv, p = lit(CP, m2), s, fr1 = CAT.front, pose = K.pose, y = K.y, h = K.h, bl = S.t % 5.3 < .18, by = 0, t = S.t, bk = mul('#7060c0', m), b2 = mul('#a898e8', m), b3 = mul('#5848a0', m), x;
  p.e = V.nF > .5 ? [190, 240, 120] : p.e; if (bl) p.e = p.l;
  /* basket back */
  rect(101, 51, 17, 3, b2); rect(103, 50, 13, 1, b2); rect(103, 52, 13, 2, mul('#ffd0c0', m)); hl(105, 51, 9, mul('#ffe8dc', m));
  if (K.j >= 0) s = CAT.jump; else if (K.land > 0) s = CAT.loaf; else if (K.tr > 0) s = pose === K.to ? CAT[pose === 'walk' ? 'w1' : pose] : K.tr > .36 ? CAT[pose === 'walk' ? 'w1' : pose] : K.tr > .14 || K.to === 'walk' ? CAT.loaf : CAT[K.to]; else s = pose === 'walk' ? (Math.sin(K.st * 3) > 0 ? CAT.w1 : CAT.w2) : CAT[pose];
  if (K.x > 101 && K.lv) y -= 2; body(s, s === CAT.jump ? null : fr1, p, K.x, y - (Math.abs(h) < .36 && s !== CAT.jump ? fr1 : s).length / 2, Math.abs(h) < .15 ? .15 : h, 0, 0, V.sun, .8 * V.lo + .25 * V.nF);
  if (V.lo > .3 || V.nF > .3) p.w = p.w;
  /* a paw on the pane after a drop, a leaf or a flake */
  if (pose === 'sit' && K.tr <= 0 && K.j < 0 && !K.lv && h > .9) { x = S.now; S.pw = clamp((S.pw || 0) + (x === 5 ? 1 : -1) * .06, 0, 1); { by = smooth01(Math.sin(t * 1.1), .1, .8) * S.pw; if (by > .05) { line(K.x + 3, y - 5, K.x + 5 + by * 3, y - 5 - by * 5, p.o); rect(K.x + 5 + by * 3, y - 6 - by * 5, 2, 2, p.w); } } }
  /* tail tip */
  if (pose === 'sit' && K.tr <= 0 && K.j < 0 && Math.abs(h) > .9) { x = K.x - h * 6; hl(Math.round(x) - (h > 0 ? 1 : 1), Math.round(y) - 1 - (Math.sin(t * 1.3) > .3 ? 1 : 0), 2, p.t); }
  /* basket front */
  for (i = 0; i < 5; i++) hl(100 + (i > 3 ? 1 : 0), 54 + i, 19 - (i > 3 ? 2 : 0), i === 0 ? mix(b2, V.sun, .3 * V.lo) : bk); for (var i = 0; i < 6; i++) rect(102 + i * 3, 55 + (i & 1), 1, 2, b3);
}
