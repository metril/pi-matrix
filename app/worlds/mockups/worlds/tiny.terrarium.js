/* terrarium: a corked jar on the sill of a window. The sun sets and the moon stands behind the glass, a candle lantern lights the room side.
   Fixed place: red toadstool and fallen leaf left, pond with a lily pad in the middle, hollow log and hill right.
   Cast: snail (red whorl), tortoise (amber shell), red-eyed tree frog, blue tokay gecko that lives on top of the log. */
var PG = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
/* one row per scene, day dusk night */
function tab(s) { return s.trim().split(/\s*\|\s*/).map(function (r) { return r.split(/\s+/).map(function (h) { return C('#' + h).slice(); }); }); }
var SKT = tab('4fa8f0 1f5a78 101c50|5cb4f4 3a5c98 14245c|38b0e0 7a3c5c 0c2c58|b4bccc 56647c 2c3450|dce6e2 a8948c 44546c|90b4c4 34587c 14304c|4c88a4 184858 0c3044|8cb0dc 48506c 1c2c58|8c98a8 404c5c 28323f|c8d0ec 4858a8 28347c|6c6c98 38285c 1c1844|5c6484 242438 10142c');
var SKM = tab('8cd0f8 7fb08c 1e3c80|a4dcf8 c8a0a0 2c4a90|84dce8 e8684c 1c5888|cfd4da 7c8490 40486a|e6ece4 d0ac90 566880|b0ced2 5c86a0 204c68|6caab8 2c6c74 14505c|bcd8f0 8c7c7c 3c5c98|a8b0b8 5c6874 3c4856|dce0f4 7c88cc 4454a0|9c88a8 6c4478 3c2c68|78849c 40445c 242c48');
var SKL = tab('d8f4ec ffc04a 4f88c0|f0f8e0 ffb860 6c94c4|f4f8c8 ffd060 60b0c0|e8e6dc e8c08c 646c8c|f0f2e6 f0cc9c 7c90a4|d4e8de a4c4c0 44788c|a0d4cc 68a494 348488|f4fcff ffd870 a0c8f0|c8ccc8 98a09c 647480|fbeef0 d8b8d0 8898d0|f4d098 e07c70 8c60a0|dce0a8 d88048 648488');
var WAL = tab('f4d0c0 6a3c40 2c2850|f6d4c0 684450 302c58|f8dcc0 7c3c38 243458|d4c8cc 544a5c 302e48|e0dcd8 8c7470 444c64|b4b0c8 403c58 24304c|9ca8c4 30404e 1c3448|dce0ec 5c4850 2c3460|b8b4c0 484858 30364a|e8dce4 50508c 3c4080|a89cb8 4c3058 302454|9890b0 383048 24243c');
var AMB = tab('ffffff 3e5664 3c5490|ffffff 5a6480 445c98|fffff4 5c4250 34648c|e4e8ec 7c8088 50587c|eef4f0 a09890 68809a|c8dce8 4c6c84 34587c|a8ccd8 3c7078 2c6070|f0f8ff 64686c 4c6ca8|ccd2dc 6c7880 50607a|f4f2ff 7080c0 5c6cb8|b0a8c8 60487c 4c3c7c|9ca0b8 4c5064 343e5c');
var SUN = tab('fff0b0 ffb040 cfe0ff|fff0b0 ffa070 cfe0ff|fff0b0 ff7838 c0f0ff|ffffff e8c08c a0b0d0|ffffff ffd0a0 b0c8e0|e0f4ff a0c8d8 80b8d8|d0f4ff 90d0c8 70c0c8|ffffff ffd870 d0ecff|ffffff b8c4c8 a0b8c8|ffffff e8bce0 d0dcff|ffe0b0 f08878 b080d0|e8f0a8 f09048 90b8b8');
var SNS = [[0.24, 1.35, 0.95], [0.22, 1.25, 0.85], [0.24, 1.35, 0.95], [0.06, 0.45, 0.25], [0.04, 0.25, 0.2], [0.08, 0.3, 0.35], [0.08, 0.3, 0.35], [0.22, 1.3, 0.95], [0.06, 0.3, 0.25], [0.1, 0.8, 0.8], [0.25, 0.9, 0.5], [0.16, 0.9, 0.45]];
var ORB = [[0, 1, 1], [0, 0.95, 1], [0, 1, 1], [0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0.9, 0.9], [0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0]];
var MO1 = tab('b4e860 b4e860 a0d880|b8ec60 b8ec60 a0d880|c8f060 c8f060 a8e080|a8cc78 a8cc78 98c090|b0d0a0 b0c090 a0c0a0|80d880 80d880 80d090|68cc98 68cc98 68c8a0|a4e0a0 b0e090 98d0b0|a8b8a0 a8b8a0 98a8a0|c0d8b8 c0d8b8 b0c8c0|a8b868 a8b868 9098a0|7cb880 7cb880 78a898');
var MO2 = tab('68c458 68c458 60b878|70c858 70c858 60b878|80cc50 80cc50 68b870|74a868 74a868 70a080|88b494 90a484 80a090|48b070 48b070 50a880|38a484 38a484 40a088|70bc88 80bc78 70b098|8494a0 8494a0 808c98|94b8a0 94b8a0 90a8b0|7c9458 7c9458 747c90|509070 509070 588880');
/* levels: jar cloud size, its darkness, rain, hail, sleet, snow, flood, wind, fog, snow cover, slush, grains */
var LV = { cl: [0, 0.42, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], mi: [0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0], sh: [0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0], sb: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1], ve: [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], dk: [0, 0, 0, 0, 0, 0.3, 0.6, 0.35, 0.55, 0.05, 0.4, 1], ra: [0, 0, 0, 0, 0, 0.42, 1, 0, 0, 0, 0, 0.85], ha: [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], sl: [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], sn: [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0], fl: [0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0.1], wi: [0.1, 0.16, 0.8, 0.07, 0.03, 0.07, 0.1, 0.12, 0.1, 0.05, 0, 1], fo: [0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0], sc: [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0], ss: [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], gr: [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0] };
/* seconds a level waits after a change, then seconds from none to full, and back */
var LT = { cl: [0.6, 8, 8], mi: [0.8, 8, 8], sh: [0.6, 9, 9], sb: [0.6, 9, 9], ve: [0.8, 8, 8], dk: [0, 9, 9], ra: [4, 7, 6], ha: [4, 6, 4.5], sl: [4, 7, 5], sn: [4, 8, 5], fl: [6, 11, 13], wi: [1, 7, 6], fo: [1, 12, 11], sc: [6, 13, 13], ss: [6, 12, 12], gr: [5.5, 10, 12] };

/* ---- the fixed place ---- */
var SX = 74, OX0 = 36, OX1 = 119;
function ridge(x) { return 42 + 1.2 * Math.sin(x * 0.13) - 9 * Math.exp(-Math.pow((x - 106) / 13, 2)) - 2.5 * Math.exp(-Math.pow((x - 40) / 8, 2)); }
function capTop(x) { var u = (x + 0.5 - 48) / 10; return Math.abs(u) < 1 ? 36 - 9.5 * Math.sqrt(1 - u * u) : 99; }
var GR = [], GN = new Float32Array(W * H), CM = new Float32Array(W * H), BM = new Float32Array(W * H), MM = new Float32Array(W * H), DP = new Uint8Array(W * H), SNP = new Uint8Array(W * H * 3), WIPE = new Float32Array(W * H), COND = new Float32Array(W * H);
(function () {
  var x, y, i;
  for (x = OX0; x < OX1; x++) { var r = Math.floor(ridge(x) + (hsh(x >> 1) > 0.5 ? 0.4 : 0)); for (y = r; y < 62; y++) { var d = y - r, s = 55 + 0.8 * Math.sin(x * 0.3), q = d < 1 ? 0 : d < 4 + Math.sin(x * 0.2) ? 1 : y < s ? (y > s - 3 ? 3 : 2) : y < 58 ? 4 : 5; GR.push((y * W + x) * 3, q); } }
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; GN[i] = clamp(0.5 + 0.28 * Math.sin(x * 0.23 + y * 0.31 + 1) + 0.22 * Math.sin(x * 0.11 - y * 0.5) + 0.12 * Math.sin(x * 0.7 + y * 0.2), 0.02, 0.98);
    CM[i] = 1 / (1 + Math.pow((x - 20) / 26, 2) + Math.pow((y - 45) / 26, 2)); BM[i] = y < 40 ? 0 : Math.exp(-Math.pow((x - SX) / (9 + (y - 40) * 1.7), 2)); var dm = Math.pow((x - 100) / 15, 2) + Math.pow((y - 30) / 13, 2); MM[i] = Math.exp(-dm); COND[i] = 0.58 + 0.24 * GN[i]; }
})();
var RUNS9 = [[54, 13, 23, 3.5], [70, 21, 27, 5], [86, 11, 31, 4], [105, 4, 25, 5.5]];
/* the far thunderhead as runs of x, y, end, shade 1 lit to 7 dark, cover: one height field of merged, billowing lobes under an anvil sheared to the right, lit from the upper left */
/* candle light on wall and sill: byte index, strength */
var GLOW9 = (function () { var o = [], x, y, a; for (y = 14; y < 64; y++) for (x = 0; x < 52; x++) { a = 1 - ((x - 15) * (x - 15) / 1150 + (y - 43) * (y - 43) / (y < 43 ? 780 : 1000)); if (a > 0) { a = a * a * (y > 53 ? 0.62 : 0.5) * (0.35 + 0.65 * smooth01(y, 14, 34)); if (x > 27 && y < 52) a *= 0.25; if (a > 0.004) o.push((y * W + x) * 3, a); } } return new Float64Array(o); })();
var LOGL = 91, KNX = 104, KNY = 48;
var PLIST = []; for (var pi0 = 0; pi0 < 70; pi0++) PLIST.push([41 + hsh(pi0 * 3.7) * 74, 43.5 + hsh(pi0 * 5.9 + 2) * 10.5, hsh(pi0 * 9.1), pi0 % 3 === 0 ? 2 : 1]);

/* ---- faces and bodies, drawn once, all facing right ---- */
var SHELL = ['.....dddddd.....', '...ddaaddaadd...', '..daaadaadaaad..', '.daaadaaaadaaad.', '.dooodooooodood.', 'drrrrrrrrrrrrrrd', '.nnnnnnnnnnnnnn.'];
var THEAD = ['...kkk.', '..kkkkk', '..kkkek', 'nnkkkkk', 'nnnkkm.'];
var FSIT = ['.......gg....', '......gEEg...', '.....ggEpgg..', '...gggggggggg', '..ggggggwwww.', '.gGGgggwwww..', '.GggGgwww.g..', '.GGbbg.g..g..', 'ooo.oo.oo.oo.'];
var FFLY = ['.........gg....', '........gEEg...', '......gggEpggg.', '....gggggggww..', '..GGggggwww.g..', '.GG.bGgg....oo.', 'GG.GG..........', 'oo.oo..........'];
var SNB = ['...............e.e', '...............b.b', '...............b.b', '.............bbbb.', '.............bbbb.', '............bbbb..', '..........bbbbb...', '.bbbbbbbbbbbbbb...', 'bbbbbbbbbbbbbb....'];
var SNS1 = ['...ssss...', '.ssSSSSs..', 'sSSssssSs.', 'sSsSSSsSs.', 'sSsSssSSs.', 'sSSssSSSs.', '.sSSSSSs..', '..sssss...'];
function sp2(rows, pal, x, y, d) { var h = rows.length, w = rows[0].length, n = Math.max(3, Math.round(w * Math.abs(d))), i, j, q; x = Math.round(x - n / 2); y = Math.round(y) - h; for (j = 0; j < h; j++) for (i = 0; i < n; i++) { q = Math.min(w - 1, Math.floor((i + 0.5) / n * w)); q = pal[rows[j].charAt(d < 0 ? w - 1 - q : q)]; if (q) span(x + i, x + i + 1, y + j, q, 1); } }
function pal(o) { for (var q in o) o[q] = C(o[q]).slice(); return o; }
var PT = pal({ d: '#8a4a48', a: '#ffc850', o: '#f0a040', r: '#ffe098', n: '#b87858', k: '#d8a078', e: '#30203c', m: '#a06858' });
var PF = pal({ g: '#a8f048', G: '#58b838', E: '#ff4838', p: '#280c20', w: '#fffcd0', b: '#58b0f0', o: '#ff9838' });
var PG9 = pal({ k: '#4a9ce0', t: '#4a9ce0', o: '#ffa058', b: '#c8e8f8', E: '#fff0a0', e: '#201838' });
var PS = pal({ s: '#d8486a', S: '#ffc890', b: '#ffe6a8', e: '#5a3060' });

/* who does what: [snail, tortoise, frog, gecko] by day, dusk and night */
var PLAN = [
  [['crawl', 'stroll', 'tour', 'rest'], ['look', 'watch', 'cap', 'rest'], ['crawl', 'sleep', 'sing', 'pace']],
  [['crawl', 'sunny', 'pad', 'rest'], ['look', 'sunny', 'cap', 'pace'], ['crawl', 'sleep', 'sing', 'rest']],
  [['look', 'chase', 'fern', 'flat'], ['crawl', 'peek', 'fern', 'flat'], ['seal', 'hide', 'fern', 'flat']],
  [['crawl', 'eat', 'pad', 'pace'], ['look', 'stroll', 'sing', 'rest'], ['crawl', 'peek', 'cap', 'pace']],
  [['look', 'stroll', 'pad', 'rest'], ['seal', 'peek', 'sing', 'rest'], ['crawl', 'hide', 'sing', 'rest']],
  [['look', 'peek', 'sing', 'pace'], ['crawl', 'peek', 'tour', 'pace'], ['crawl', 'hide', 'sing', 'pace']],
  [['boat', 'up', 'dive', 'in'], ['boat', 'up', 'dive', 'in'], ['boat', 'up', 'sing', 'in']],
  [['seal', 'tuck', 'knot', 'in'], ['seal', 'tuck', 'knot', 'in'], ['seal', 'tuck', 'knot', 'in']],
  [['seal', 'slip', 'knot', 'in'], ['seal', 'slip', 'knot', 'in'], ['seal', 'peek', 'knot', 'in']],
  [['seal', 'trudge', 'knot', 'in'], ['seal', 'trudge', 'knot', 'in'], ['seal', 'peek', 'knot', 'in']],
  [['look', 'watch', 'cap', 'rest'], ['look', 'watch', 'cap', 'rest'], ['look', 'watch', 'cap', 'rest']],
  [['seal', 'peek', 'knot', 'in'], ['seal', 'peek', 'knot', 'in'], ['seal', 'peek', 'knot', 'in']]
];
/* gecko: walks the log from x to x, resting at each end; 'in' climbs down the far side */
var GEK = { pace: [100, 103], rest: [101, 101], flat: [101, 101] };
var GKO = ['.tttt.....................', 'tt..tt...........kkkkk....', 'tt.tt...........kkkEEkk...', 'tt.....ttttkkkkkkkkEekkkk.', '.tttttttttkkokkokkkkkkkkkk', '..ttttttttkokkokkkkkkkkkk.', '......tttkkkkkkkkkkbbbbb..', '..........bbbbbbbbb.......'];
/* the tree frog from the front, for the knot hole */
var FACE = ['..gg...gg..', '.gEEg.gEEg.', '.gplg.gplg.', '.ggggggggg.', 'ggggggggggg', 'gmgggggggmg', '.gmmmmmmmg.', '..wwwwwww..'], PFC = { g: C('#8ce040').slice(), G: C('#58b038').slice(), E: C('#f85838').slice(), p: C('#200818').slice(), l: C('#ffffff').slice(), m: C('#206030').slice(), w: C('#fff4c8').slice() };

/* one smooth lopsided cloud: lit top or lit belly */
function mass(cx, by, w, h, top, mid, bot, a, sd) {
  if (w < 3 || h < 1) return; var x, x0 = Math.floor(cx - w / 2), x1 = Math.ceil(cx + w / 2);
  for (x = x0; x < x1; x++) { var u = (x + 0.5 - cx) / w + 0.5; if (u <= 0 || u >= 1) continue; var e = Math.pow(1 - Math.pow(Math.abs(2 * u - 1), 6), 0.5), b1 = 1 - Math.pow((u - 0.4 - sd * 0.1) / 0.27, 2), b2 = 1 - Math.pow((u - 0.72 - sd * 0.06) / 0.23, 2), b3 = 1 - Math.pow((u - 0.17) / 0.17, 2), p = Math.max(e * 0.3, Math.sqrt(Math.max(0, b1)), 0.66 * Math.sqrt(Math.max(0, b2)), 0.5 * Math.sqrt(Math.max(0, b3))), y0 = by - h * p, y1 = by + e * (1 + 0.8 * Math.sin(u * 7 + sd * 3)), yi = Math.ceil(y0), n = y1 - y0, t1 = Math.round(y0 + Math.min(n * 0.36, 5)), t2 = Math.round(y1 - Math.min(n * 0.3, 3.5));
    if (yi > y0) span(x, x + 1, yi - 1, top, (yi - y0) * a); for (var y = yi; y <= y1; y++) span(x, x + 1, y, y < t1 ? top : y < t2 ? mid : bot, a); }
}
function streak(x0, y, w, h, c, a) { for (var x = 0; x < w; x++) { var f = Math.sin(PI * (x + 0.5) / w), n = Math.max(1, Math.round(h * f)); vl(x0 + x, y - (n >> 1) + Math.round(1.4 * Math.sin(x * 0.05 + x0)), n, c, a * Math.min(1, f * 1.6)); } }

W3.add({ id: 'terrarium', name: 'Terrarium', how: 'A corked jar on a window sill with a pond, a toadstool and a hollow log: a tortoise, a tree frog, a snail and a gecko live through every weather in small, with the sunset and the moon behind the glass and a candle beside it',
  ev: [ { id: 'sprout', mean: 1100, dur: 26, night: true } ],
  draw: function (c, o) {
    var t, dt, S, now, ph, first, act, sum, nd, nF, TW3, L, w, s1, s2, s3, wal, amb, sun, ss, orb, wi, cs, can, gst, fl, ctop, cbot, cmid, sil, plan, fsw, ug, m1, m2, wh, fL, pcx, pcy, prx, pry, WF, wa, wb, ice, tip, mu, dx, dy, N, R, F, K, cx9, leanC, pdx, pdy, fo, spo, a, bln, j, q;
    (function () { var k, i, j, x, y, q, p, a, e, tg, ti; k = wk(c, o), t = k.t, dt = k.dt, S = c.st.terr,     now = PG.indexOf(o.page); if (now < 0) now = o.wx === 'storm' ? 11 : o.wx === 'snow' ? 9 : o.wx === 'rain' ? 5 : o.wind >= 20 ? 2 : o.wx === 'cloudy' ? 3 : 0;
    ph = o.tod === 'dusk' ? 1 : o.tod === 'night' ? 2 : 0, first = !S;
    if (!S) { S = c.st.terr = { W: PG.map(function (v, i) { return i === now ? 1 : 0; }), ev: ph, nw: now, ch: 99, L: {}, can: ph ? 1 : 0, P: [], sp: [], acc: 0, g: 0, fz: 4, wet: 0, rb: -1, ro: 0, ic: now === 8 ? 1 : 0, bo: now === 6 ? 1 : 0, bx: 0, lf: { x: 80, y: 53, m: 0 }, seeds: [], sa: 0, plop: 0, uf: 9 }; S.W1 = S.W.slice(); for (q in LV) S.L[q] = LV[q][now]; }
    /* ---- clocks: every part eases to its new state by itself ---- */
    if (now !== S.nw) { if (S.wet > 6 && now < 4) S.rb = 0; S.nw = now; S.ch = 0; } S.ch += dt; S.wet = now > 4 && now < 9 ? Math.min(20, S.wet + dt) : now === 3 || now === 4 || now < 3 && S.ch < 1 ? S.wet : 0;
    q = 1 - Math.exp(-dt * 0.45); act = [], sum = 0; for (i = 0; i < 12; i++) { S.W1[i] += ((i === now ? 1 : 0) - S.W1[i]) * q; S.W[i] += (S.W1[i] - S.W[i]) * q; if (S.W[i] > 0.004) { act.push(i); sum += S.W[i]; } }
    S.ev = S.ev < ph ? Math.min(ph, S.ev + dt / 10) : Math.max(ph, S.ev - dt / (S.ev > 1 ? 7 : 8));
    nd = smooth01(S.ev, 0, 1), nF = smooth01(S.ev, 1, 2), TW3 = [1 - nd, nd * (1 - nF), nF], L = S.L;
    for (q in LV) { tg = LV[q][now], ti = LT[q]; if (S.ch > (tg > L[q] ? ti[0] : 0.4)) L[q] = tg > L[q] ? Math.min(tg, L[q] + dt / ti[1]) : Math.max(tg, L[q] - dt / ti[2]); } })();
    function P(tb) { var r = 0, g = 0, b = 0, m, n, w, v; for (m = 0; m < act.length; m++) for (n = 0; n < 3; n++) { w = S.W[act[m]] / sum * TW3[n]; if (w > 0) { v = tb[act[m]][n]; r += v[0] * w; g += v[1] * w; b += v[2] * w; } } return [r, g, b]; }
    function Q1(tb) { var r = 0, m, n; for (m = 0; m < act.length; m++) for (n = 0; n < 3; n++) r += S.W[act[m]] / sum * TW3[n] * tb[act[m]][n]; return r; }
    function T3(d, u, n) { d = C(d); u = C(u); n = C(n); return [d[0] * TW3[0] + u[0] * TW3[1] + n[0] * TW3[2], d[1] * TW3[0] + u[1] * TW3[1] + n[1] * TW3[2], d[2] * TW3[0] + u[2] * TW3[1] + n[2] * TW3[2]]; }
    function sm(v) { return smooth01(v, 0, 1); }
    (function () { var y, a, stA, i, sny, mny, dr, x, tw2, tw1, tw3, hh, q, lp; w = S.W, s1 = P(SKT), s2 = P(SKM), s3 = P(SKL), wal = P(WAL), amb = P(AMB), sun = P(SUN), ss = Q1(SNS), orb = Q1(ORB), wi = L.wi, cs = sm(L.cl);
    S.can = clamp(S.can + (ph && S.ev > 0.45 ? dt / 1.6 : ph ? 0 : -dt / 0.8), 0, 1); can = sm(S.can) * (0.96 + 0.04 * Math.sin(t * 2.3) * Math.sin(t * 1.1));
    S.g += dt * (0.7 + wi * 2.2); gst = function (x) { var v = Math.sin(S.g * 1.05 - x * 0.035); return v > 0 ? v * v : 0; };
    /* far lightning: a soft swell in the cloud, every 7 s; in the storm every 12 s */
    fl = 0; S.fz += dt; if ((now === 10 || now === 11) && S.ch > 6 && S.fz > (now === 10 ? 7 : 12)) S.fz = 0; fl = S.fz < 0.35 ? sm(S.fz / 0.35) : Math.exp(-(S.fz - 0.35) * 1.3); if (fl < 0.01) fl = 0; fl *= clamp(w[11] * 0.7, 0, 1); var sf = S.sfr || (S.sfr = STORMF.make({ id: 'terrarium', x0: 30, x1: 128, y1: 44, top: 2, base: 24, ground: 38, free: [62, 118], light: -1, from: 1, size: 'medium', designs: 'AB' })); STORMF.step(sf, w[10], t); fl = Math.max(fl, sf.flash);

    /* ---- the window ---- */
    for (y = 0; y < 54; y++) { a = (Math.floor(y / 4) * 4 + 2) / 46; span(30, W, y, a < 0.5 ? mix(s1, s2, a * 2) : mix(s2, s3, Math.min(1, a * 2 - 1)), 1); }
    stA = nF * clamp(w[0] + w[1] * 0.7 + w[2] + w[7] * 0.5, 0, 1); if (stA > 0.02) for (i = 0; i < 20; i++) px(33 + hsh(i * 7.3) * 93, 1 + hsh(i * 3.1 + 1) * 33, '#dce8ff', stA * (0.45 + 0.35 * hsh(i) + 0.15 * Math.sin(t * 0.8 + i)));
    /* sun going down behind the pond, moon standing over it */
    sny = 37 - 45 * (1 - nd) + 14 * nF, mny = 21 + 26 * (1 - nF);
    if (orb > 0.01 && nd > 0.02 && nF < 0.98) { pool(SX, sny, 24, '#ff9030', 0.4 * orb * nd * (1 - nF)); ell(SX, sny, 5.4, 5.4, mix('#fff8c0', '#ffe070', nd), Math.min(1, orb * 1.05)); }
    if (orb > 0.01 && nF > 0.02) { pool(80, mny, 15, '#6090e0', 0.4 * orb * nF); ell(80, mny, 4.6, 4.6, '#fff8dc', Math.min(1, orb * 1.05)); ell(81.6, mny + 0.8, 1.3, 1.2, '#dcd8c8', orb * nF * 0.8); }
    ctop = mix(T3('#ffffff', '#6a6a80', '#a8b8e0'), s1, T3('#282828', '#8c8c8c', '#6c6c6c')[0] / 255), cbot = mix(s2, T3('#8ca4cc', '#ffb070', '#20284c'), 0.55); cbot = mix(cbot, s3, 0.6 * TW3[1]);
    cmid = mix(ctop, cbot, 0.45);
    if (w[1] > 0.02) { dr = (t * 1.6) % 150; mass(20 + dr, 17, 42 * sm(w[1]), 11 * sm(w[1]), ctop, cmid, cbot, 1, 0.4); }
    if (w[2] > 0.02) for (i = 0; i < 3; i++) streak((i * 61 + t * 7) % 175 - 50, 12 + i * 9, 44 - i * 6, 3, mix(ctop, cbot, 0.7 * TW3[1]), 0.85 * w[2]);
    if (w[3] > 0.02) for (i = 0; i < 3; i++) streak((i * 70 + t * 0.8) % 200 - 60, 9 + i * 12, 76, 3, mix(s2, i % 2 ? s1 : s3, 0.6), 0.8 * w[3]);
    if (w[7] > 0.02) { a = mix(s1, '#303850', 0.4); for (x = 30; x < W; x++) vl(x, 0, Math.round((19 - 9 * Math.pow((x - 30) / 98, 1.5) + Math.sin(x * 0.09)) * sm(w[7] * 1.05)), x % 1 ? a : mix(s1, '#5c6c90', 0.35), 1); }
    if (S.sfr.on) { var msk = []; for (i = 0; i < 8192; i++) msk[i] = i % 128 >= 30 && i < 44 * 128 ? 1 : 0; if (S.sfr.on) STORMF.draw(S.sfr, fb, 128, 64, TW3, [s1, s2, s3], null, msk); }
    if (w[11] > 0.02) { a = mix(s1, '#181828', 0.25); q = mix(a, s2, 0.6); for (x = 30; x < W; x++) { lp = (33 - 27 * Math.pow((x - 30) / 98, 1.4) + 1.2 * Math.sin(x * 0.12 + t * 0.2)) * sm(w[11]); vl(x, 0, Math.round(lp * 0.65), a); vl(x, Math.round(lp * 0.65), Math.round(lp) - Math.round(lp * 0.65), q); } if (fl > 0.03) pool(60, 14, 26, '#c8d0f0', 0.35 * fl); } })();
    /* hills outside */
    (function () { var hc, x, y, a, i, frm, frd, cu1, cu2, bw, sl2; hc = mix(mix(s3, T3('#6cb890', '#2c5450', '#1c3c60'), 0.62), s2, 0.25 + 0.5 * w[4]); hc = mix(hc, T3('#ffffff', '#b8b8e8', '#a0b0e8'), 0.75 * L.sc); for (x = 30; x < W; x++) { y = Math.round(41 + 2.2 * Math.sin(x * 0.06 + 1) + Math.sin(x * 0.15)); vl(x, y, 54 - y, hc); }
    /* its own rain and snow, far and thin */
    a = clamp(L.ra + L.sl * 0.5, 0, 1); if (a > 0.02) for (i = 0; i < 26 * a; i++) { y = (hsh(i * 3.7) * 60 + t * 46) % 60 - 6; x = 30 + (hsh(i * 5.3) * 98 + y * wi * 0.6) % 98; line(x, y, x + 2.4 * wi, y + 4, mix(s3, '#ffffff', 0.5), 0.4); }
    if (L.sn > 0.02) for (i = 0; i < 24 * L.sn; i++) px(30 + (hsh(i * 5.3) * 98 + 2 * Math.sin(t * 0.7 + i)) % 98, (hsh(i * 3.7) * 54 + t * (3 + 2 * hsh(i))) % 54, '#ffffff', 0.7);

    /* ---- the room: wall, frame, curtain, sill, candle ---- */
    for (y = 0; y < 54; y += 6) rect(0, y, 28, 6, mix(wal, T3('#fff4e4', '#b07058', '#484878'), 0.03 + y / 54 * 0.34));
    frm = mix(wal, T3('#fffaf0', '#c8a090', '#6c78a8'), 0.6), frd = mix(wal, T3('#d8a098', '#40283c', '#181c40'), 0.5); rect(28, 0, 2, 54, frm); vl(30, 0, 54, frd); rect(28, 52, 100, 2, frm);
    cu1 = mix(wal, T3('#ffe0c8', '#a86858', '#4c5088'), 0.55), cu2 = mix(wal, T3('#e8a898', '#7c4448', '#34386c'), 0.6), bw = 1 + 15 * smooth01(wi, 0.2, 0.9) * (0.35 + 0.65 * gst(110));
    for (y = 0; y < 54; y++) { x = Math.round(121 - bw * Math.pow(y / 53, 1.5) * (1 - 0.25 * Math.sin(y * 0.13 - S.g * 1.6) * Math.min(1, wi * 2))); span(x, W, y, cu1, 1); a = (W - x) / 7; span(Math.round(x + a * 2.4), Math.round(x + a * 3.4), y, cu2, 1); span(Math.round(x + a * 5), Math.round(x + a * 6), y, cu2, 1); }
    sil = mix(wal, T3('#c8706c', '#54283c', '#1c1c44'), 0.55), sl2 = mix(sil, T3('#ffd8c8', '#ff9c60', '#7888c0'), 0.4); rect(0, 54, W, 10, sil); hl(0, 54, W, sl2); })();
    /* jar shadow, and by evening the bright patch the glass throws on the sill */
    (function () { var i, p, a, e, me, mh, fk, ck, gt; ell(77, 61.5, 44, 2.4, mix(sil, T3('#9c5468', '#241428', '#0c1030'), 0.65), 0.85);
    if (can > 0.01) for (i = 0; i < GLOW9.length; i += 2) { p = GLOW9[i]; a = GLOW9[i + 1] * can; e = fb[p] + 224 * a; fb[p] = e > 255 ? 255 : e; e = fb[p + 1] + 136 * a; fb[p + 1] = e > 255 ? 255 : e; e = fb[p + 2] + 56 * a; fb[p + 2] = e > 255 ? 255 : e; }
    /* the lantern */
    me = mix(T3('#58889c', '#2c3848', '#20284c'), '#ffb060', can * 0.18), mh = mix(T3('#a0ccd4', '#806858', '#5870a0'), '#ffd890', can * 0.45); rect(14, 31, 3, 1, me); vl(13, 32, 2, me); vl(17, 32, 2, me); hl(13, 34, 5, me); hl(11, 35, 9, me); hl(10, 36, 11, mh);
    rect(11, 37, 9, 14, mix(mix(wal, '#ffffff', 0.35), '#ffb048', can * 0.72)); rect(14, 44 , 3, 7, mix('#fff4e0', '#ffe8b0', can)); vl(15, 42, 2, '#806070'); if (can > 0.02) { fk = Math.sin(t * 2.6) * 0.4; ell(15.5, 41.5 - fk * 0.3, 1.5, (2.9 + fk * 0.5) * can, '#ffb030'); ell(15.5, 42.2, 0.9, 1.5 * can, '#fffce0'); } vl(11, 37, 14, me); vl(19, 37, 14, me); rect(10, 51, 11, 2, mh); rect(10, 53, 11, 2, me);

    /* ---- the jar ---- */
    /* cork */
    ck = mix('#e8ae78', wal, 0.12); ck = [ck[0] * (0.3 + 0.7 * amb[0] / 255), ck[1] * (0.3 + 0.7 * amb[1] / 255), ck[2] * (0.3 + 0.7 * amb[2] / 255)];
    rect(52, 1, 50, 5, ck); hl(52, 1, 50, mix(ck, '#fff0d0', 0.45)); hl(52, 5, 50, mix(ck, '#80405c', 0.4)); save();
    gt = T3('#d4fbe0', '#ffe0a0', '#60c8d0'); rect(OX0, 4, 83, 58, gt, 0.36 * TW3[0] * (1 - 0.35 * L.dk) + 0.1 * TW3[1] + 0.13 * TW3[2]);
    DP.fill(0); SNP.set(fb); })();
    function mark(z, ya, yb, xa, xb) { ya = ya || 10; yb = yb || 62; xa = xa || OX0; xb = xb || OX1; for (var y = ya; y < yb; y++) for (var p = y * W + xa, e = y * W + xb, i = p * 3; p < e; p++, i += 3) if (fb[i] !== SNP[i] || fb[i + 1] !== SNP[i + 1] || fb[i + 2] !== SNP[i + 2]) { DP[p] = z; SNP[i] = fb[i]; SNP[i + 1] = fb[i + 1]; SNP[i + 2] = fb[i + 2]; } }
    /* rainbow over the pond, only once the rain has gone */
    (function () { var a, fr1; if (S.rb >= 0) { S.rb += dt; S.ro = clamp(S.ro + (now < 4 && !ph ? dt : -dt / 3.5), 0, 1); a = S.ro * (1 - nd) * smooth01(S.rb, 7, 13) * (1 - smooth01(S.rb, 85, 95)) * 0.62; if (S.rb > 96 || S.ro <= 0 && S.rb > 2) S.rb = -1; if (a > 0.01) { ['#ff6a78', '#ffb050', '#fff080', '#68dc88', '#58b0ff', '#a080f0'].forEach(function (q, i) { arc(80, 46, 29 - i, -PI, 0, q, a, 1); }); SNP.set(fb); } }

    /* ---- what the animals want ---- */
    plan = PLAN[now][ph], fr1 = Math.sin(t * 0.7) * 0.05;
    fsw = function (x) { return (0.05 + wi * 0.22) * Math.sin(S.g * 1.1 - x * 0.03) + (wi > 0.15 ? (wi - 0.15) * (0.25 + 0.75 * gst(x)) : 0) + smooth01(L.sb, 0.2, 1) * 1.0 + 0.55 * L.sc; };
    /* the young fern uncoils on grey days; else it stands */
    S.uf = now === 3 && S.ch > 3 ? (S.uf + dt) % 40 : S.uf < 14 ? Math.min(14, S.uf + dt * 2) : 14; ug = now === 3 || S.uf < 14 ? smooth01(S.uf, 0.5, 13) * (1 - smooth01(S.uf, 34, 39.9)) : 1; if (now !== 3 && S.uf >= 14) ug = 1; S.ug = S.ug === undefined ? ug : S.ug + clamp(ug - S.ug, -dt * 0.35, dt * 0.35); ug = S.ug; })();
    function fern(bx, by, ang, len, curl, col, hi, sw) { var x = bx, y = by, a, i; for (i = 0; i < len; i++) { a = ang + (curl + sw) * i / len; x += Math.cos(a); y += Math.sin(a); px(x, y, hi); if (i > 3 && i % 2 === 0) { var l = 5.5 * Math.sin(PI * Math.min(1, (len - i + 2) / len)) * 0.95 + 0.6, nx = -Math.sin(a), ny = Math.cos(a), fx = Math.cos(a) * 0.5, fy = Math.sin(a) * 0.5; line(x, y, x + (nx + fx) * l, y + (ny + fy) * l, col); line(x, y, x + (-nx + fx) * l, y + (-ny + fy) * l, hi); } } return [x, y]; }
    (function () { var fd, fh, snw, G, peb, slu, sc, sh2, i, p, q, j, a, x, y, wv; fd = '#3f9f80', fh = '#6cc49a', snw = '#f4faff';
    fern(43, 44, -1.35, 22, -0.5, fd, fh, fsw(43)); mark(2, 14, 50, OX0, 74);
    /* ground */
    m1 = P(MO1), m2 = P(MO2), G = [mix(m1, '#ffffc0', 0.25), m1, m2, mix(m2, '#1c6858', 0.4), C('#8a4a68'), C('#b06880')], peb = ['#d6e4ea', '#9cc4d0', '#f0c8b8', '#b8a8d8'].map(C), wh = C('#f8fbff'), slu = C('#b8c4d4'), sc = L.sc * 1.05, sh2 = L.ss * 0.62;
    /* the leaf that blows about in the wind comes and goes behind the hill */
    leafBack();
    for (i = 0; i < GR.length; i += 2) { p = GR[i]; q = GR[i + 1]; q = G[q]; if (!(sc > 0.01 || sh2 > 0.01)) { fb[p] = q[0]; fb[p + 1] = q[1]; fb[p + 2] = q[2]; continue; } j = GN[p / 3]; a = GR[i + 1] < 4 ? clamp((sc - j) * 5, 0, 1) : 0; if (a > 0) q = mix(q, wh, a * (GR[i + 1] === 3 ? 0.75 : 1)); if (sh2 > 0.01 && GR[i + 1] < 4) { a = clamp((sh2 - j) * 4, 0, 1); if (a > 0) q = mix(q, j < sh2 * 0.62 ? wh : slu, a * 0.95); } fb[p] = q[0]; fb[p + 1] = q[1]; fb[p + 2] = q[2]; }
    for (i = 0; i < 17; i++) ell(40 + i * 4.7, 58.8 + (i % 2) * 1.2, 2.7, 1.8, peb[i % 4]);
    /* grass on the skyline */
    for (i = 0; i < 9; i++) { x = [56, 60, 64, 86, 89, 93, 83, 98, 53][i]; y = ridge(x); a = fsw(x) * 6; if (L.sc < 0.8) line(x, y, x + a, y - (3 + (i % 3)) * (1 - L.sc), mix(m1, wh, L.sc * 0.8)); }
    mark(3);
    /* pond, and the flood that grows out of it */
    fL = sm(L.fl), pcx = 71 + 6 * fL, pcy = 46.2 - 1.6 * fL, prx = 13 + 46 * fL, pry = 2.9 + 1.4 * fL, WF = 54.5 - 8.5 * fL, wv = Math.max(0, wi - 0.4);
    wa = mix(mix(s2, s3, 0.35), T3('#40b0e0', '#205868', '#1c5090'), 0.45 - 0.15 * TW3[1]), wb = mix(wa, '#ffffff', 0.45); if (fl > 0) wa = mix(wa, '#ffe8d8', fl * 0.5);
    ice = clamp(L.sc * 1.2 + L.ss * 0.5, 0, 1); ell(pcx, pcy, prx + 1, pry + 0.8, mix(mix(m2, '#1c5858', 0.45), wh, ice)); ell(pcx, pcy, prx, pry, mix(wa, '#d4ecfa', ice * 0.55));
    for (i = 0; i < 5; i++) { x = pcx - prx * 0.6 + i * prx * 0.3 + Math.sin(t * 0.5 + i) * 1.5; y = pcy - pry * 0.5 + (i * 2 % 3) * pry * 0.45; hl(x, y - Math.round(wv * 1.6 * Math.sin(t * 2.4 + i)), 3 + 2 * wv, wb, (0.55 - 0.3 * ice)); } })();
    /* light path on the water */
    (function () { var a, q, x, y, i, dc, e, g9, b9; a = orb * Math.max(nd, nF); if (a > 0.02) { q = mix('#ffe080', '#e8f0ff', nF); x = SX + 4 * nF; for (y = Math.round(pcy - pry); y < pcy + pry - 0.5; y++) hl(x - 2 + Math.round(Math.sin(t * 0.9 + y * 2)), y, 5 - (y % 2) * 2, q, a * (1 - 0.6 * ice)); }
    mark(20, 38, 54);
    /* sleet: grey puddles with a white rim of ice on the bank */
    if (L.ss > 0.03) [[66, 51.8, 8], [84, 52.3, 6]].forEach(function (q) { ell(q[0], q[1], (q[2] + 1) * sm(L.ss), 2 * sm(L.ss), '#f4fcff'); ell(q[0], q[1], (q[2] - 0.6) * sm(L.ss), 1.1 * sm(L.ss), '#7c9cb8'); });
    /* tracks in the snow */
    if (L.sc > 0.3) { S.tk = S.tk || []; for (i = 0; i < S.tk.length; i++) { q = S.tk[i]; rect(q[0], q[1], 2, 1, '#a8b8e4', clamp((q[2]) / 6, 0, 1) * clamp((L.sc - 0.3) * 3, 0, 1)); q[2] -= dt * 0.5; } S.tk = S.tk.filter(function (q) { return q[2] > 0; }); }
    mark(3, 46, 56);
    /* pale glowing mushrooms on the hill, the middle fern, the dandelion clock */
    tip = fern(86, 43, -1.62, Math.round(4 + 21 * ug), 5.4 * (1 - ug) + 0.35 * ug, '#2f9a58', '#8bdc6a', fsw(86) * 1.25); 
    mu = clamp(TW3[2] + 0.22 * TW3[1], 0, 1), dc = clamp(1 - L.ra * 1.6 - L.sl - L.sn - L.ha, 0, 1); S.dc = S.dc === undefined ? dc : S.dc + clamp(dc - S.dc, -dt / 4, dt / 6);
    [[95, 40, 0.9, 10], [101, 37, 1.35, 11], [108, 36, 0.9, 9]].forEach(function (m) { cap(m[0], m[1], m[0], m[1] - m[3] + 1, 1.3, '#fff4e4'); ell(m[0], m[1] - m[3], 2.7 * m[2], 1.9 * m[2], '#f4e4f0'); });
    dx = 63 + Math.min(11, fsw(58) * 8), dy = 30 + Math.max(0, fsw(58) - 0.8) * 7; line(63, 43, 63 + fsw(58) * 3, 37, '#58b060'); line(63 + fsw(58) * 3, 37, dx, dy, '#58b060'); ell(dx + 0.5, dy + 0.5, 1.4 + 1.9 * S.dc, 2 + 1.3 * S.dc, mix('#a8d080', '#ffffff', S.dc)); if (S.dc > 0.6) px(dx, dy, '#c8b8a0');
    e = evOf(c, 'sprout'); if (e) { g9 = sm(clamp(e.p / 0.4, 0, 1)) * (1 - smooth01(e.p, 0.88, 1)), b9 = smooth01(e.p, 0.35, 0.6) * (1 - smooth01(e.p, 0.8, 0.95)); cap(92, 41, 92, 41 - 12 * g9, 1.4, '#6cc458'); for (i = 0; i < 5; i++) if (b9 > 0.05) ell(92 + Math.cos(i * TAU / 5 - 0.3) * 2.6 * b9, 28 + Math.sin(i * TAU / 5 - 0.3) * 2.6 * b9, 1.9 * b9, 1.9 * b9, '#ff8ac0'); if (b9 > 0.2) ell(92, 28, 1.4, 1.4, '#ffe070'); }
    mark(4, 12, 46, 54); })();

    /* ---- the cast: where each one is ---- */
    (function () { var fp0, a, want, boat, nt, q; N = S.sn9, R = S.to, F = S.fg, K = S.gk;
    if (!N) { N = S.sn9 = { x: 51, d: 1, tx: 56, r: plan[0] === 'seal' ? 1 : 0, m: 0, w: 2, on: plan[0] === 'boat' };
      R = S.to = { x: { peek: 97, hide: 106, up: 103, tuck: 77, sleep: 82, watch: 80, eat: 76, trudge: 80 }[plan[1]] || 78, d: plan[1] === 'tuck' || plan[1] === 'sleep' ? -1 : -1, f: -1, tk: plan[1] === 'tuck' || plan[1] === 'sleep' ? 1 : 0, m: 0, w: 2, tx: 80, sl: -9, nib: 0 };
      fp0 = { tour: 'pad', pad: 'pad', sing: 'pad', cap: 'cap', fern: 'fern', dive: 'cap', knot: 'knot' }[plan[2]]; F = S.fg = { at: fp0, to: fp0, j: 0, w: 2.5, d: 1, f: 1, ix: fp0 === 'knot' ? KNX : 90, th: 0, n: 0, ey: fp0 === 'knot' ? 1 : 0 };
      K = S.gk = { x: plan[3] === 'in' ? 104 : GEK[plan[3]][0], d: -1, dn: plan[3] === 'in' ? 1 : 0, m: 0, w: 4, n: 0, st: 0 }; }
    /* snail: slow on its patch by the toadstool; draws in when it is cold; rides the leaf when the water comes */
    a = plan[0]; want = a === 'seal' ? 1 : 0; N.r = clamp(N.r + (want ? dt / 1.5 : -dt / 2.5), 0, 1); boat = S.bo; S.bo = clamp(S.bo + (a === 'boat' && fL > 0.45 && Math.abs(N.x - 51) < 0.6 ? dt / 4 : -dt / 5), 0, 1); S.bx = 7 * sm(S.bo) * (1 + 0.35 * Math.sin(t * 0.4)); 
    if (S.bo <= 0 && N.r < 0.05) { nt = a === 'crawl' ? N.tx : a === 'look' ? 54 : 51; if (Math.abs(nt - N.x) > 0.4) { q = nt > N.x ? 1 : -1; if (N.d * q < 1) N.d = clamp(N.d + q * dt * 2, -1, 1); else { N.x += q * dt * (a === 'crawl' ? 1.5 : 3); N.m += dt * 2; } } else if (a === 'crawl') { N.w -= dt; if (N.w < 0) { N.w = 5; N.tx = N.tx > 52 ? 48 : 55; } } else if (N.d < 1) N.d = Math.min(1, N.d + dt * 2); } })();
    /* tortoise */
    (function () { var lx9, a, rv, wt, tuck, face, tkT, q; lx9 = 0, cx9 = 77 + 21 * Math.sin(t * 0.17); /* the small cloud of the partly scene, and the sunny side away from it */ if (plan[1] === 'sunny') lx9 = cx9 > 77 ? 80 : 91;
    a = plan[1]; rv = 5.5, wt = null, tuck = a === 'tuck' || a === 'sleep', face = 0; R.w -= dt; if (R.up === undefined) R.up = a === 'up' ? 1 : 0; if (a !== 'up' && R.up > 0) { R.up = fL < 0.35 ? Math.max(0, R.up - dt / 1.6) : R.up; a = 'up'; if (R.up > 0) R.climb = 1; } else if (a === 'up' && R.up < 1 && Math.abs(R.x - 103) < 1) { R.up = Math.min(1, R.up + dt / 1.6); R.climb = 1; } else R.climb = 0;
    if (a === 'stroll' || a === 'trudge') { if (R.x < 81.5 && R.tx === 80 && Math.abs(R.x - 80) < 0.6) { if (R.w < -3.5) { R.tx = 91; R.w = 0; } } else if (R.tx === 91 && Math.abs(R.x - 91) < 0.6) { if (R.w < -2) { R.tx = 80; R.w = 0; } } else { R.w = 0; if (R.tx !== 80 && R.tx !== 91) R.tx = 80; } wt = R.tx; if (a === 'trudge') rv = 3.6; }
    else if (a === 'sunny') wt = lx9; else if (a === 'eat') { wt = 78; face = -1; } else if (a === 'watch') { wt = 79; face = -1; } else if (a === 'peek') { wt = 97; face = -1; rv = 8; } else if (a === 'up') { wt = 103; face = -1; rv = 9; } else if (a === 'hide') { wt = 107; rv = 9; } else if (a === 'tuck') { wt = 80; rv = 7; } else if (a === 'sleep') { wt = 81; }
    else if (a === 'chase') { wt = S.lf.m === 2 ? S.lf.x + (S.lf.x > R.x ? -12 : 12) : R.x; wt = clamp(wt, 77, 89); rv = 7; if (S.lf.m === 2) face = S.lf.x > R.x ? 1 : -1; }
    else if (a === 'slip') { /* a careful walk, then all four feet go */ if (R.sl > -5) { R.sl += dt; if (R.sl < 1.3) { R.x = lerp(R.s0, R.s0 - 9, 1 - Math.pow(1 - clamp(R.sl / 1.3, 0, 1), 2)); wt = R.x; } else if (R.sl < 3) wt = R.x; else R.sl = -9; } else if (R.tx !== 94) { wt = 90; if (Math.abs(R.x - 90) < 0.6) { face = -1; if (R.d < -0.9 && L.ss > 0.4) { R.sl = 0; R.s0 = R.x; R.tx = 94; } } } else { wt = 94; if (Math.abs(R.x - 94) < 0.6) R.tx = 82; } }
    if (a !== 'slip') R.sl = -9; R.st = 0; if (R.climb) R.m += dt * 7;
    tkT = tuck && (wt === null || Math.abs(R.x - wt) < 0.7) ? 1 : 0; if (a === 'tuck' && tkT && (t % 9) > 6.8 && (t % 9) < 8.4) tkT = 0.45; R.tk += clamp(tkT - R.tk, -dt * 1.2, dt * (a === 'tuck' ? 4 : 0.8));
    if (wt !== null && !(R.sl > -5) && R.tk < 0.05 || wt !== null && R.x > 90 && !(R.sl > -5)) { q = wt - R.x; if (Math.abs(q) > 0.5) { face = q > 0 ? 1 : -1; if (R.d * face > 0.95) { R.x += clamp(q, -rv * dt, rv * dt); R.m += rv * dt; R.st = 1; } } if (face) R.d = clamp(R.d + face * dt * 2.6, -1, 1); }
    if (R.st && L.sc > 0.5 && R.x < 92 && Math.floor(R.m / 3) !== R.lk) { R.lk = Math.floor(R.m / 3); S.tk = S.tk || []; S.tk.push([R.x - R.d * 7, 53 + R.lk % 2, 9]); }
    R.nib = (a === 'eat' || a === 'stroll' && R.tx === 80) && !R.st && R.d < -0.9 ? Math.max(0, Math.sin(t * 2.2)) : 0; })();
    /* frog: from perch to perch, always by way of the lily pad */
    var pdy = pcy + 1 - 0.6 * fL, pdx = 68 + 8 * fL + Math.sin(t * 0.3) * 0.6;
    function perch(n) { return n === 'cap' ? [48 + leanC, 29] : n === 'log' ? [98, 42] : n === 'fern' ? [tip[0] + 1, tip[1] + 6] : n === 'water' ? [77 + 10 * fL, pcy + 1.5] : n === 'mouth' || n === 'knot' ? [F.ix, 52] : [pdx, pdy]; }
    (function () { var a, ft, i, inn; leanC = smooth01(wi, 0.35, 1) * (3.5 + 1.8 * Math.sin(S.g * 1.1)); a = plan[2]; ft = a === 'tour' ? ['pad', 'cap'][F.n % 2] : a === 'dive' ? ['cap', 'water', 'pad'][F.n % 3] : a === 'sing' ? 'pad' : a;
    F.w -= dt; if (F.j > 0) { F.j += dt / F.jt; if (F.j >= 1) { F.j = 0; F.at = F.to; F.w = 0.9; if (F.at === ft && (a === 'tour' || a === 'dive')) { F.w = a === 'dive' ? 2.4 : 3.4; F.n++; } if (F.at === 'water') for (i = 0; i < 8; i++) S.sp.push([77 + 10 * fL, pcy, (hsh(i + t) - 0.5) * 22, -16 - 12 * hsh(i * 3 + t), 0]); } }
    else if (F.at === 'knot' || F.at === 'mouth') { inn = a === 'knot'; if (inn) { F.ix = Math.min(KNX, F.ix + dt * 9); F.f = 1; if (F.ix >= KNX) F.at = 'knot'; } else { if (F.ey <= 0) F.ix = Math.max(90, F.ix - dt * 9); if (F.ix <= 90) { F.f = -1; if (F.d < -0.9 && F.w < 0) jump('pad'); } } }
    else if (ft !== F.at) { if (F.w < 0 && Math.abs(F.d) > 0.95) jump(F.at === 'pad' ? (ft === 'knot' ? 'mouth' : ft) : 'pad'); } else if ((a === 'tour' || a === 'dive') && F.w < 0) F.n++; })();
    function jump(n) { var q; var A = perch(F.at), B = perch(n); q = B[0] > A[0] ? 1 : -1; F.f = q; if (F.d * q < 0.95) return; F.to = n; F.j = 0.001; F.jt = 0.5 + Math.abs(B[0] - A[0]) / 90; }
    (function () { var sing, a, gw, gx, gd, q; if (F.f) F.d = clamp(F.d + F.f * dt * 5, -1, 1);
    F.ey = clamp(F.ey + (F.at === 'knot' && plan[2] === 'knot' && F.ix >= KNX ? dt / 0.5 : -dt / 0.4), 0, 1);
    sing = plan[2] === 'sing' && F.at === 'pad' && F.j === 0 && !(now === 1 && Math.sin(t * 0.17) < -0.2) ? clamp(Math.sin(t * 1.9) * 1.4 + 0.2, 0, 1) * smooth01(Math.sin(t * 0.45 + 1), -0.5, -0.1) : 0; F.th += (sing - F.th) * Math.min(1, dt * 7);
    /* gecko: on the log, or down behind it; it only climbs up when nobody else is there */
    a = plan[3]; K.st = 0; if (a === 'in' || R.up > 0) { K.dn = Math.min(1, K.dn + dt / 1.1); if (K.dn < 1) K.m += dt * 9; } else if (K.dn > 0) { if (S.ch > 1.5) { K.dn = Math.max(0, K.dn - dt / 1.6); K.m += dt * 7; } }
    else { gw = GEK[a] || GEK.rest, gx = gw[K.n % 2], gd = gx - K.x; K.w -= dt; if (Math.abs(gd) > 0.4) { q = gd > 0 ? 1 : -1; if (K.d * q < 0.95) K.d = clamp(K.d + q * dt * 3, -1, 1); else { K.x += q * dt * 5; K.m += dt * 5; K.st = 1; } } else if (K.w < 0) { K.w = 6; K.n++; } else if (gw[0] === gw[1] && K.d > -1) K.d = Math.max(-1, K.d - dt * 3); } })();

    /* ---- bodies ---- */
    function lcf(p) { var o = {}, q, m = TW3[0] + 0.72 * TW3[1] + 0.62 * TW3[2]; for (q in p) o[q] = [p[q][0] * m, p[q][1] * m, p[q][2] * m]; return o; }
    function tort() {
      var tk = R.tk, y = 54 - Math.round(13 * R.up) + (R.sl > 0 && R.sl < 2.4 ? 1 : 0), d = R.d, x = Math.round(R.x), dn = Math.round(2 * tk + (R.sl > 0 && R.sl < 2.4 ? 1 : 0)), f = Math.floor(R.m / 1.6) % 4, sg = d < 0 ? -1 : 1, ad = Math.max(0.4, Math.abs(d));
      if (tk < 0.95) { var hx = x + sg * Math.round((11.5 - 6 * tk) * ad), hy = y - 3 + Math.round(2.2 * R.nib) - (plan[1] === 'watch' || plan[1] === 'peek' ? 1 : 0); sp2(THEAD, PT, hx + (sg < 0 ? 1 : 0), hy + dn, sg * ad); }
      if (tk < 0.6) { var sw = R.sl > 0 && R.sl < 2.4 ? 3 : 0; [[-5, 0], [4, 2]].forEach(function (l) { var u = R.st ? [0, 1, 0, -1][(f + l[1]) % 4] : 0, up = R.st && (f + l[1]) % 4 === 1 ? 1 : 0, lx = x + Math.round((l[0] + (l[0] < 0 ? -sw : sw)) * ad) * 1 + u * sg; rect(lx - 1, y - 2, 3, 2 - up, PT.k); u = -u; rect(lx + 2 * sg - (sg < 0 ? 1 : 0), y - 2, 2, 2 - (R.st && !up ? 0 : 0), PT.n); }); }
      sp2(SHELL, PT, x, y - 2 + dn, d < 0 ? -Math.max(0.55, -d) : Math.max(0.55, d));
      if (L.sc > 0.35) { hl(x - 3, y - 9 + dn, 6, wh, clamp((L.sc - 0.35) * 3, 0, 1)); hl(x - 5, y - 8 + dn, 3 + 3 * L.sc, wh, clamp((L.sc - 0.5) * 3, 0, 1)); }
    }
    function frog() { var q, i;
      var A = perch(F.at), d = F.d, x = A[0], y = A[1]; if (Math.abs(d) < 0.5) d = d < 0 ? -0.5 : 0.5;
      if (F.j > 0) { var B = perch(F.to), u = F.j, hh = 7 + Math.max(0, A[1] - B[1]) * 0.25; x = lerp(A[0], B[0], u); y = lerp(A[1], B[1], u) - hh * 4 * u * (1 - u); if (u < 0.12 || u > 0.93 && F.to !== 'water') sp2(FSIT, PF, x, y, d); else sp2(FFLY, PF, x, y, d); return; }
      if (F.at === 'water') { sp2(FSIT.slice(0, 5), PF, x, y, d); q = (t * 0.9) % 1; for (i = 0; i < 14; i++) px(x + Math.cos(i * TAU / 14) * (5 + 6 * q), y + Math.sin(i * TAU / 14) * (1 + 1.6 * q), '#f0fcff', 1 - q); return; }
      if (F.th > 0.05) ell(x + 4.5 * d, y - 3.2, 1.2 + 2.6 * F.th, 1 + 2.2 * F.th, '#fff0a0');
      sp2(FSIT, PF, x, y, d); if (F.th > 0.05) ell(x + 5 * d, y - 2.8, 1 + 2.4 * F.th, 0.8 + 2 * F.th, '#fff4a8');
    }
    function gecko() {
      if (K.dn >= 1) return; var y = 42 - Math.round(5 * L.sc) + Math.round(11 * sm(K.dn)), x = Math.round(K.x), d = Math.abs(K.d) < 0.5 ? (K.d < 0 ? -0.5 : 0.5) : K.d, sg = d < 0 ? -1 : 1, mv = K.st || K.dn > 0, f = Math.floor(K.m / 1.5) % 4, o = box(0, 0, W, 43 - Math.round(4 * L.sc));
      [[-2, 0], [6, 2]].forEach(function (l) { var u = mv ? [0, 1, 0, -1][(f + l[1]) % 4] : 0, lx = x + Math.round(l[0] * d); rect(lx - 3 * sg - u * sg - 1, y - 4, 2, 3, '#3478b8'); hl(lx - 3 * sg - u * sg - (sg > 0 ? 1 : 2), y - 1, 3, '#3478b8'); rect(lx + u * sg - 1, y - 4, 3, 3, PG9.k); hl(lx + u * sg - (sg > 0 ? 1 : 2), y - 1, 4, PG9.k); });
      sp2(GKO, PG9, x, y - 2, d); if (t % 5.3 < 0.18) rect(x + (sg > 0 ? 6 : -8), y - 8, 2, 2, PG9.k); unbox(o);
    }

    /* lily pad */
    (function () { var bk1, bk2, bk3, y, a, x, q, tx, cx1, u, v, i; ell(pdx, pdy, 6, 1.7, mix('#48b868', wh, L.sc * 0.8)); hl(pdx - 4, pdy - 1, 6, mix('#90e080', wh, L.sc)); mark(5, 40, 54, 54, 100);
    if (F.at !== 'knot' && F.at !== 'mouth' && F.to !== 'mouth' && F.at !== 'cap' && F.at !== 'log') { frog(); mark(9, 14, 56); }
    /* the hollow log: whoever is inside is behind its bark */
    bk1 = '#c88c94', bk2 = '#a4687c', bk3 = '#e4b4a8'; ell(LOGL, 47.5, 4.2, 6.2, bk3); ell(LOGL, 47.6, 3, 5, '#4c2c4c'); mark(6, 38, 56, 82, 100);
    if (F.at === 'knot' || F.at === 'mouth' || F.to === 'mouth' && F.j > 0) { if (F.at !== 'knot') { frog(); mark(9, 14, 56); } } leafFront(); mark(5, 14, 56); gecko(); mark(9, 24, 44, 84); tort(); mark(10, 26, 58, 62);
    for (y = 41; y < 54; y++) { a = (y - 47.5) / 6.4; x = Math.round(LOGL + 1 + (Math.abs(a) < 1 ? 3 * Math.sqrt(1 - a * a) : 0)); span(x, OX1, y, C(y < 43 ? bk3 : y < 50 ? bk1 : bk2), 1); } hl(97, 45, 5, bk2); hl(108, 44, 8, bk2); hl(95, 50, 9, '#8c5470'); hl(109, 49, 7, bk2);
    for (x = 95; x < OX1; x++) { q = 40.6 + Math.sin(x * 0.5) * 0.7; vl(x, q, 2 + (hsh(x) > 0.6 ? 1 : 0), m1); }
    ell(KNX, KNY, 6.6, 5, bk3); ell(KNX, KNY + 0.2, 5.6, 4, '#3c2444'); mark(7, 36, 56, 86);
    if (F.at === 'log' || F.to === 'log' && F.j > 0) { frog(); mark(9, 14, 56); }
    /* the toadstool; a gale leans its cap over */
    tx = 48, cx1 = tx + leanC; for (y = 53; y > 35; y--) { a = (53 - y) / 18; x = tx + leanC * a * a; rect(Math.round(x - 1.8 - (y > 50 ? 1 : 0)), y, y > 50 ? 6 : 4, 1, y < 38 ? '#e0c8c0' : '#fff0dc'); } 
    for (y = 26; y < 37; y++) for (x = 37; x < 66; x++) { u = (x + 0.5 - cx1) / 10.4, v = (y + 0.5 - 36) / 9.6; if (u * u + v * v < 1) span(x, x + 1, y, C(v > -0.1 ? '#ffe8d0' : v > -0.24 ? '#c03850' : u < -0.35 && v < -0.45 ? '#ff7868' : '#f05050'), 1); }
    [[-5, 32], [1, 29], [5, 33], [-1, 33]].forEach(function (s, i) { rect(Math.round(cx1 + s[0]), s[1], i % 2 ? 3 : 2, 2, '#fff4e8'); }); mark(8, 24, 55, OX0, 70);
    if (F.at === 'cap' || F.to === 'cap' && F.j > 0) { frog(); mark(9, 14, 56); }
    if (fL > 0.02) { q = mix(wa, '#2c90b8', 0.35); for (y = Math.floor(WF); y < 61; y++) span(OX0, OX1, y, q, (y < 55 ? 0.62 : 0.4) * Math.min(1, y + 1 - WF)); hl(OX0, Math.floor(WF), 83, mix(wa, '#ffffff', 0.6), 0.85); for (i = 0; i < 6; i++) hl(40 + (i * 13 + t * 3) % 74, WF + 2 + (i * 3) % 6, 5, wb, 0.4); SNP.set(fb); } })();
    /* fallen leaf and snail */
    (function () { var bs, lfy, lfx, x, a, ny, sx9, rr, da, sgn, q, dp, th, u2, y, e; bs = sm(S.bo), lfy = 54 - 7.4 * fL + Math.sin(t * 1.3) * 0.5 * smooth01(fL, 0.15, 0.6), lfx = 51 + S.bx; for (x = -10; x < 11; x++) { a = Math.sqrt(1 - x * x / 121); vl(lfx + x, lfy - a * 0.8 - (Math.abs(x) > 8 ? 1 : 0), 1 + a * 1.4, x > 7 ? '#d88848' : '#ffb458'); } hl(lfx - 8, lfy, 15, '#e08c48');
    ny = lfy - 1, sx9 = N.x + S.bx - (S.bo > 0 ? 0 : 0), rr = sm(N.r), da = Math.abs(N.d) < 0.5 ? (N.d < 0 ? -0.5 : 0.5) : N.d, sgn = da < 0 ? -1 : 1;
    if (rr < 0.98) { q = SNB; if (rr > 0.02) { q = SNB.map(function (r) { var n = Math.round(rr * 9); return (new Array(n + 1).join('.') + r.slice(n)).slice(0, 18 - n) + new Array(n + 1).join('.'); }).map(function (r) { return r.slice(Math.round(rr * 4)) + new Array(Math.round(rr * 4) + 1).join('.'); }); } sp2(q, PS, sx9 + 0.5 + (Math.sin(N.m * 2) > 0 ? 0 : 0), ny, da); }
    sp2(SNS1, PS, sx9 - 2.6 * da * (1 - rr * 0.6), ny - 1 + Math.round(rr), da < 0 ? -Math.max(0.7, -da) : Math.max(0.7, da)); if (L.sc > 0.4) { hl(sx9 - 3, ny - 9 + Math.round(rr), 4, wh); hl(sx9 - 4, ny - 8 + Math.round(rr), 6 * L.sc, wh); } mark(9);

    /* deep snow: rounded loads on cap and log, a drift along the front that hides feet and leaf; half of it still lies when it thaws */
    dp = L.sc, th = L.ss; if (dp > 0.03 || th > 0.03) { q = C('#cdd6f4'); a = Math.max(dp, th * 0.55);
      for (x = 38; x < 60; x++) { u2 = (x + 0.5 - 48 - leanC) / 11; if (Math.abs(u2) < 1 && (dp > 0.03 || u2 < 0.1)) { y = Math.ceil(35.5 - 9.6 * Math.sqrt(1 - Math.min(1, u2 * u2 * 1.12))); e = Math.round(4.2 * a * Math.sqrt(1 - u2 * u2)); j = Math.round(1.8 * a * (1 - 0.5 * u2 * u2)); vl(x, y - e, e + j, wh); px(x, y + j, q, a); } }
      for (x = 88; x < OX1; x++) { if (dp <= 0.03 && Math.sin(x * 0.45) < 0) continue; u2 = Math.min(1, (x - 87) / 9); e = 7.5 * a * Math.sqrt(1 - (1 - u2) * (1 - u2)) * (0.9 + 0.1 * Math.sin(x * 0.4)); y = Math.round(42.5 - e * 0.8); vl(x, y, Math.round(e + 0.8 * Math.sin(x * 0.7)), wh); px(x, y + Math.round(e + 0.8 * Math.sin(x * 0.7)), q, a); }
      if (dp > 0.03) for (x = OX0; x < OX1; x++) { e = 5.5 * dp * (0.72 + 0.28 * Math.sin(x * 0.11 + 1)) + (x > 86 ? 2.4 * dp * smooth01(x, 86, 100) : 0); if (Math.abs(x - 51) < 11) e += 1.6 * dp * Math.cos((x - 51) * 0.14); y = 55 - e; vl(x, Math.round(y), Math.round(e), wh); if (e > 3) hl(x, 54, 1, q); } mark(7); } })();
    /* snow lies on every upward edge */
    (function () { var sd9, x, y, p, q, a, j, ar, ag, ab, sr, sg3, sb, back, bm, mg, cs1, f2, i, up, n1, rm, bl, z, cv, mv, sh, f3; if (L.ss > 0.3) { sd9 = L.ss * 0.9; for (x = 38; x < 117; x++) for (y = 14; y < 54; y++) { p = y * W + x; q = DP[p]; if ((q === 8 || q === 7 || q === 6) && DP[p - W] < q && (q !== 6 || y < 44)) { a = sd9 * (0.75 + 0.5 * hsh(x * 0.31 | 0)); for (j = 0; j < a; j++) if (DP[p + j * W] === q) span(x, x + 1, y + j, wh, Math.min(1, a - j)); y += 14; } } }
    /* ---- light: sky all round, sun or moon behind the glass, candle from the left, glow from the hill ---- */
    ar = amb[0] / 255, ag = amb[1] / 255, ab = amb[2] / 255, sr = sun[0] / 255 * ss, sg3 = sun[1] / 255 * ss, sb = sun[2] / 255 * ss, back = nd, bm = ss * nd, mg = mu * (0.92 + 0.08 * Math.sin(t * 0.6)), cs1 = w[1] * (1 - 0.6 * nd), f2 = fl * 0.7;
    for (y = 10; y < 62; y++) for (x = OX0, p = y * W + x, i = p * 3; x < OX1; x++, p++, i += 3) { q = DP[p]; if (q === 0 || q === 20) continue;
      up = DP[p - W], n1 = DP[x < SX ? p + 1 : p - 1], rm = (up < q || up === 20) && q !== 3 ? 0.75 : up === 0 ? 0.8 : 0; if (q === 2) rm = 0.25; else if (q === 4) rm = 0.35; else if (back > 0 && n1 < q && q !== 3) rm = Math.max(rm, back); bl = q === 3 ? BM[p] * 0.55 * nd : 0, z = rm + bl + (1 - nd) * 0.12, cv = can * CM[p] * (q === 3 && y > 54 ? 0.5 : 1), mv = mg * MM[p], sh = 1;
      if (cs1 > 0.01 && y > 38) { a = Math.abs(x - cx9 - 2) / 17; if (a < 1) sh = 1 - 0.36 * cs1 * Math.min(1, (1 - a) * 2.5); }
      f3 = f2 * (rm + 0.25); a = fb[i] * (ar * sh + sr * z + cv * 0.95 + mv * 0.12 + f3); fb[i] = a > 255 ? 255 : a; a = fb[i + 1] * (ag * sh + sg3 * z + cv * 0.62 + mv * 0.32 + f3); fb[i + 1] = a > 255 ? 255 : a; a = fb[i + 2] * (ab * sh + sb * z + cv * 0.3 + mv * 0.25 + f3); fb[i + 2] = a > 255 ? 255 : a; }
    if (mg > 0.03) [[95, 29], [101, 25], [108, 26]].forEach(function (m, i) { ell(m[0], m[1] + 1.2, 2 + 0.5 * (i === 1), 1, '#c8fff0', mg * 0.55); pool(m[0], m[1] + 1, 7, '#30b898', 0.26 * mg); }); })();
    /* the frog's eyes in the knot hole */
    if (F.ey > 0) { a = Math.round(7 * (1 - F.ey)); var bln = (t % 4.7) < 0.16; j = box(KNX - 6, KNY - 4, 12, 9); q = lcf(PFC); if (bln) { q.E = q.g; q.p = q.l = q.m; } sp2(FACE, q, KNX + 0.5, KNY + 4 + a, 1); unbox(j); if (a < 1 && L.sc < 0.4) { q = lcf({ o: C('#ffa848') }).o; hl(KNX - 5, KNY + 4, 2, q); hl(KNX + 4, KNY + 4, 2, q); } }

    /* ---- fog in layers ---- */
    function runY(q) { var u = ((t + q[1]) % q[2]) / q[2]; return 6 + 130 * (u - 0.008 * Math.sin(u * 60)); }
    function runX(q, y) { return q[0] + 1.6 * Math.sin(y * 0.16 + q[1]); }
    (function () { var i, q, e, a, y, u2, x, j, fc, p; if (L.fo > 0.01) { WIPE.fill(0); for (i = 0; i < RUNS9.length; i++) { q = RUNS9[i]; e = runY(q); a = 1 - smooth01(e, 104, 134); for (y = 8; y < Math.min(e, 55); y++) { u2 = runX(q, y); for (x = Math.floor(u2 - q[3] - 1); x <= u2 + q[3] + 1; x++) { j = clamp(q[3] * a + 0.5 - Math.abs(x + 0.5 - u2), 0, 1) * smooth01(y, 8, 16) * Math.min(1, a * 3); if (x > 0 && j > WIPE[y * W + x]) WIPE[y * W + x] = j; } } } }
    fo = sm(L.fo); if (fo > 0.01) { fc = mix(s2, s3, 0.5); for (y = 10; y < 54; y++) { a = fo * (y < 40 ? 0.36 : lerp(0.36, 0.1, (y - 40) / 13)); for (x = OX0, p = y * W + x; x < OX1; x++, p++) { q = DP[p]; q = WIPE[p] > 0 ? a * (1 - 0.95 * WIPE[p]) : q === 0 ? a * 0.8 : q === 8 || q === 9 || q === 10 ? a * 0.55 : a; span(x, x + 1, y, fc, q); } }
      for (i = 0; i < 2; i++) { x = 77 + (i ? 24 : -26) * Math.cos(t * 0.13 + i); ell(x, 43 + i * 4, 27, 3.4, mix(fc, '#ffffff', 0.35 * (1 - nF * 0.7)), 0.55 * fo); } if (nd > 0) pool(lerp(SX, 52, nF), lerp(36, 40, nF), 20, nF > 0.5 ? '#c08848' : '#ffa858', 0.28 * fo * nd); }

    /* ---- the jar's own cloud ---- */
    if (cs > 0.01) mass(cx9, 20, 34 * smooth01(L.cl, 0, 0.42), 7 * smooth01(L.cl, 0, 0.42), ctop, cmid, cbot, 1, 0.3);
    /* rain: a thin pale ceiling of mist */
    e = sm(L.mi); if (e > 0.01) { q = mix(s2, T3('#f4fafa', '#c8c0bc', '#8ca4c8'), 0.6); for (x = OX0; x < OX1; x++) { a = 4 + 13 * e + 1.8 * Math.sin(x * 0.05 + t * 0.12) + 0.9 * Math.sin(x * 0.13 - t * 0.09); for (y = 4; y < a + 5; y++) span(x, x + 1, y, q, 0.85 * e * clamp((a + 5 - y) / 7, 0, 1)); } } })();
    /* sleet: a dull veil over the whole upper half */
    (function () { var e, q, y, q2, x, a, u2; e = sm(L.ve); if (e > 0.01) { q = mix(s1, T3('#a8aeb8', '#74787c', '#4c5868'), 0.5); for (y = 4; y < 34; y++) span(OX0, OX1, y, q, 0.75 * e * clamp((34 - y) / 20, 0, 1)); }
    /* downpour: one heavy sheet that fills the neck, its underside torn into hanging rags */
    e = sm(L.sh); if (e > 0.01) { q = mix(s1, T3('#507488', '#1c3c48', '#1c3c4c'), 0.45); q2 = mix(q, s2, 0.55); for (x = OX0; x < OX1; x++) { a = (19 + 2.4 * Math.sin(x * 0.17 + 1) + 2 * Math.sin(x * 0.41 + t * 0.15) + 1.4 * hsh(x >> 1)) * e; vl(x, 4, Math.round(a - 3), q); vl(x, Math.round(a) + 1, 3, q2, e); vl(x, Math.round(a) + 4, 2, q2, 0.45 * e); } hl(OX0, 10, 83, q2, 0.35 * e); }
    /* storm: a dark slab pushed in from the left, bright gap behind its edge */
    e = sm(L.sb); if (e > 0.01) { q = mix(T3('#4c5274', '#241f34', '#141830'), '#d8dcf0', fl * 0.3); q2 = mix(q, s2, 0.4); for (x = OX0; x < OX1; x++) { u2 = (x - OX0) / (66 * e); if (u2 > 1) break; a = 4 + 25 * Math.pow(1 - u2, 0.6) + 0.9 * Math.sin(x * 0.2 + t * 0.4); vl(x, 4, Math.round(a - 4), q); if (a > 7) vl(x, Math.round(a) - 1, 3, q2); } }

    /* ---- what falls: every drop is let go one by one and lands on something ---- */
    rainStep(first ? 90 : 1); })();
    function rainStep(n) { var PP = S.P, lv = [L.ra, L.ha, L.sl, L.sn], rt = [190, 30, 48, 24], q, i, j; for (var z = 0; z < n; z++) { var d = first ? 0.05 : dt; for (j = 0; j < 4; j++) if (lv[j] > 0.01) { S.ac = S.ac || [0, 0, 0, 0]; S.ac[j] += d * rt[j] * lv[j]; while (S.ac[j] > 1) { S.ac[j]--; var x = 43 + Math.random() * 70, yy = j === 0 ? (L.ra < 0.6 ? 17 : 22) + Math.random() * 3 : 9 + Math.random() * 3; PP.push({ k: j, x: x - (j === 0 ? wi * 8 : 0), y: yy, v: [j === 0 ? 30 + 48 * L.ra : 0, 46, 24, 7 + 3 * Math.random()][j], h: 0, g: land(x), b: 0, r: Math.random() }); } }
      for (i = PP.length - 1; i >= 0; i--) { q = PP[i]; if (q.k === 1) { q.v += 90 * d; q.x += q.h * d; } else if (q.k === 0) q.x += wi * wi * 40 * d; else if (q.k === 3) q.x += Math.sin(t + q.r * 9) * 2 * d; q.y += q.v * d; if (q.y >= q.g) { if (q.k === 1 && q.b < 2) { q.b++; q.y = q.g; q.v = -(q.b === 1 ? 24 + 16 * q.r : 13); q.h = (q.r - 0.5) * 26; if (q.g < 42 || q.sh) q.g = ridge(clamp(q.x, 40, 114)) + 2 + 9 * q.r; if (q.x > 88 || q.x > 80 && q.h > 0) q.g = Math.min(q.g, 41); } else { if (q.k === 0 || q.k === 2 && q.r > 0.5) S.sp.push([q.x, q.g, 0, 0, 1]); PP.splice(i, 1); } } } } }
    function land(x) { var ct = capTop(x - leanC); if (ct < 60) return ct - 3 * L.sc; if (x > 88 && L.sc > 0.3) return 38; if (S.to && Math.abs(x - R.x) < 7 && R.x < 88 && Math.random() < 0.8) return 45 + Math.abs(x - R.x) * 0.4; if (x > 93) return Math.random() < 0.5 ? ridge(x) + 1 : 41; return ridge(x) + 2 + Math.random() * (52 - ridge(x)); }
    (function () { var dcl, i, q, a, j, x; dcl = mix(s3, '#ffffff', 0.72); for (i = 0; i < S.P.length; i++) { q = S.P[i]; a = DP[(q.y | 0) * W + (q.x | 0)]; if ((a === 9 || a === 10) && q.k !== 1) continue; if (q.k === 0) { a = L.ra < 0.55 ? 2 : 2 + 4 * L.ra + (q.r > 0.5 ? 1 : 0); for (j = 0; j < a; j++) px(q.x - j * wi * wi * 0.55, q.y - j, dcl, q.r > 0.4 ? 0.95 : 0.6); } else if (q.k === 1) rect(q.x, q.y - 1, 2, 2, '#ffffff'); else if (q.k === 2) { if (q.r > 0.5) vl(q.x, q.y - 2, 3, mix(dcl, '#90a8c0', 0.3)); else rect(q.x, q.y, 2, 1, '#f4f8ff'); } else rect(q.x, q.y, q.r > 0.45 ? 2 : 1, q.r > 0.45 ? 2 : 1, '#ffffff'); }
    for (i = S.sp.length - 1; i >= 0; i--) { q = S.sp[i]; if (q[4]) { q[2] += dt * 5; if (q[2] > 1) { S.sp.splice(i, 1); continue; } px(q[0] - 1 - q[2] * 2, q[1] - 1 - q[2] * 1.5, dcl, 1 - q[2] * 0.6); px(q[0] + 1 + q[2] * 2, q[1] - 1 - q[2] * 1.5, dcl, 1 - q[2] * 0.6); } else { q[3] += 70 * dt; q[0] += q[2] * dt; q[1] += q[3] * dt; if (q[1] > pcy + 3) { S.sp.splice(i, 1); continue; } px(q[0], q[1], '#f0fcff'); } }
    /* rings on the pond, spouts off cap and log when it pours */
    if (L.ra > 0.05) for (i = 0; i < 4; i++) { q = (t * 0.9 + i * 0.27) % 1; x = pcx + (hsh(i * 3 + Math.floor(t * 0.9 + i * 0.27)) - 0.5) * prx * 1.3; for (j = 0; j < 12; j++) px(x + Math.cos(j * TAU / 12) * 5 * q, pcy + 0.6 + Math.sin(j * TAU / 12) * 1.4 * q, dcl, (1 - q) * Math.min(1, L.ra * 2)); }
    spo = smooth01(L.ra, 0.5, 0.95); if (spo > 0.02) [[38 + Math.round(leanC), 36, 50], [94, 42, 52], [111, 42, 53]].forEach(function (q, i) { var l = Math.round((q[2] - q[1]) * spo); rect(q[0], q[1], i ? 1 : 2, l, mix(dcl, wa, 0.35)); for (j = 0; j < l; j++) if ((j - t * 22 + 9999) % 6 < 2.5) px(q[0], q[1] + j, '#ffffff'); if (spo > 0.8) { px(q[0] - 2, q[2] - 1 - (t * 6) % 2, '#ffffff'); px(q[0] + 3, q[2] - 1 - (t * 5 + 1) % 2, '#ffffff'); } }); })();
    /* gentle rain drips from the rim of the cap */
    (function () { var i, q, x, y, a; if (L.ra > 0.1 && spo < 0.5) for (i = 0; i < 3; i++) { q = (t * 0.7 + i * 0.36) % 1; x = [39, 57, 52][i]; y = q < 0.5 ? 37 : 37 + (q - 0.5) * (q - 0.5) * 60; rect(x, y, 1, 2, '#ffffff'); }
    /* hail that has come to rest */
    if (L.gr > 0.01) { for (i = 0; i < PLIST.length; i++) { q = PLIST[i]; if (q[2] < L.gr) { y = q[1]; if (y > ridge(q[0]) + 1) { a = DP[Math.floor(y) * W + Math.floor(q[0])]; if (a === 3 || a === 20 && i % 2) { rect(q[0], y, q[3], q[3], '#ffffff'); if (a === 3) px(q[0] + q[3], y + q[3], mix(m2, '#204858', 0.6), 0.6); } } } } a = Math.round(9 * L.gr); for (i = 0; i < a; i++) rect(43 + i * 1.2 + leanC, capTop(43 + i * 1.2), 2, 2, i % 2 ? '#ffffff' : '#e4f0fc'); for (i = 0; i < a; i++) rect(98 + i * 2, 39 + (i % 2), 2, 2, i % 2 ? '#ffffff' : '#e4f0fc'); }
    /* sleet: icicles that drip */
    S.ic = clamp(S.ic + (now === 8 && S.ch > 6 ? dt / 9 : -dt / 7), 0, 1); if (S.ic > 0.02) [[39, 37, 4], [43, 37, 6], [53, 37, 5], [57, 37, 7], [97, 44, 4], [101, 53, 0], [112, 44, 5]].forEach(function (q, i) { var l = Math.round(q[2] * S.ic); if (l < 1) return; rect(q[0], q[1], l > 3 ? 2 : 1, Math.max(1, l - 2), '#e8f8ff'); vl(q[0], q[1], l, '#c0e4f8'); a = (t * 0.5 + i * 0.23) % 1; if (a > 0.5) { y = q[1] + l + (a - 0.5) * (a - 0.5) * 44; if (y < 53) rect(q[0], y, 1, 2, '#ffffff'); } });
    /* snow: now and then the load slides off the cap */
    if (L.sc > 0.9 && now === 9) { S.plop = (S.plop + dt) % 11; if (S.plop < 0.75) { y = 37 + S.plop * S.plop * 30; if (y < 52) { rect(56, y, 4, 2, '#ffffff'); rect(57, y - 1, 2, 1, '#ffffff'); } } else if (S.plop < 1.3) { a = (S.plop - 0.75) / 0.55; [-1, 1].forEach(function (s) { px(58 + s * (2 + 4 * a), 51 - 6 * a * (1 - a) * 2, '#ffffff', 1 - a * 0.5); }); } } })();
    /* breath from the log on cold days */
    (function () { var q, i, e, j; if ((now === 9 || now === 8) && L.sn + L.sl > 0.6 && R.x > 95 && R.x < 99 && !R.st) { q = (t * 0.33) % 1; ell(85 - 5 * q, 48 - 4 * q, 1 + 2 * q, 0.8 + 1.4 * q, '#ffffff', 0.7 * (1 - q)); }

    /* storm: torn leaves race round the jar */
    S.lv = S.lv || []; S.la9 = (S.la9 || 0) + dt; if (now === 11 && L.sb > 0.7 && S.la9 > 0.55) { S.la9 = 0; S.lv.push({ x: 37, y: 30 + Math.random() * 12, r: Math.random(), a: 0 }); } if (first && now === 11) for (i = 0; i < 4; i++) S.lv.push({ x: 48 + i * 17, y: 28 + 9 * hsh(i * 3), r: hsh(i), a: i });
    for (i = S.lv.length - 1; i >= 0; i--) { e = S.lv[i]; e.a += dt; e.x += dt * (26 + 14 * Math.sin(e.a * 2 + e.r * 6)); e.y += dt * 20 * Math.cos(e.a * 3.1 + e.r * 9); if (e.y > 40) e.y = 40; if (e.y < 14) e.y = 14; if (e.x > 118) { S.lv.splice(i, 1); continue; } j = Math.floor(e.a * 5 + e.r * 3) % 2; q = mix(['#ff9a48', '#a8d850', '#f0c850'][Math.floor(e.r * 3)], s1, 0.5 * nd); if (DP[(e.y | 0) * W + (e.x | 0)] > 7) continue; if (j) { hl(e.x - 1, e.y, 4, q); hl(e.x, e.y - 1, 2, q); } else { rect(e.x, e.y - 2, 2, 4, q); px(e.x + 2, e.y - 1, q); } }
    /* seeds from the dandelion clock */
    if (now === 2 && S.ch > 4 && wi > 0.5) { S.sa += dt * (0.5 + 2.6 * gst(58)); if (S.sa > 1) { S.sa = 0; S.seeds.push({ x: dx + 2, y: dy, r: Math.random(), a: 0 }); } } if (first && now === 2) for (i = 0; i < 6; i++) S.seeds.push({ x: 64 + i * 7, y: 28 + 5 * Math.sin(i * 2), r: hsh(i), a: 1 });
    q = T3('#ffffff', '#fff0a8', '#e0f0ff'); for (i = S.seeds.length - 1; i >= 0; i--) { e = S.seeds[i]; e.a += dt; e.x += dt * (6 + 14 * wi * (0.3 + gst(e.x))) * (e.x > 104 ? 0.15 : 1); e.y += dt * (e.x > 104 ? 7 : -1.6 + 5 * Math.sin(e.a * 1.3 + e.r * 6)); if (e.y < 16) e.y = 16; if (e.x > 95 && e.y > ridge(e.x) || e.y > 50) { S.seeds.splice(i, 1); continue; } j = (e.y | 0) * W + (e.x | 0); if (DP[j] === 9 || DP[j + 2] === 9 || DP[j - 2] === 9 || DP[j - 2 * W] === 9) continue; hl(Math.round(e.x) - 1, e.y - 1, 3, q); px(e.x, e.y - 2, q); px(e.x, e.y, q, 0.9); px(e.x, e.y + 1, mix(q, '#806040', 0.4)); } })();

    /* ---- the glass: steam with the clear tracks of running drops, the shine ---- */
    (function () { var co, y, x, p, i, q, eg, egl, a; if (fo > 0.01) { co = mix(mix(s2, s3, 0.4), '#ffffff', 0.3 * (1 - nF)); for (y = 8; y < 55; y++) for (x = OX0, p = y * W + x; x < OX1; x++, p++) span(x, x + 1, y, co, fo * COND[p] * 0.8 * (1 - WIPE[p]) * (y > 48 ? (55 - y) / 7 : 1));
      for (i = 0; i < RUNS9.length; i++) { q = RUNS9[i]; y = runY(q); if (y > 10 && y < 53) { x = runX(q, y); ell(x + 0.5, y, q[3] * 0.7, 1.8, mix(co, '#ffffff', 0.5), 0.8 * fo); } } }
    cutTo(JAR);
    eg = mix(T3('#ffffff', '#ffe0a0', '#90b8e8'), s3, 0.3), egl = mix(eg, '#ffc068', can * 0.7); for (i = 0; i < JARE.length; i += 3) { x = JARE[i]; px(x, JARE[i + 1], x < 60 ? mix(egl, eg, clamp((x - 40) / 20, 0, 1)) : eg, JARE[i + 2] * (0.75 - 0.12 * TW3[2])); }
    a = T3('#c0c0c0', '#808080', '#606060')[0] / 255; cap(42.5, 26, 42.5, 38, 2, mix('#ffffff', '#ffd090', can * 0.8), a * (1 + 0.4 * can)); px(42, 42, '#ffffff', a * 0.7); vl(112, 24, 9, '#ffffff', a * 0.55); })();

    /* the leaf the tortoise is after: lifts on a gust, lands, lifts again; m 0 away, 1 coming, 2 about, 3 leaving */
    function leafBack() { var f = S.lf; if (first && now === 2 && !ph) { f.m = 2; f.x = 68; f.y = 53; f.p = 0; f.x0 = f.x1 = 68; f.w = 2; }
      var on = now === 2 && !ph && wi > 0.45; if (f.m === 0) { if (on) { f.m = 1; f.p = 0; } return; }
      if (f.m === 1 || f.m === 3) { f.p += dt / 1.8; if (f.p >= 1) { f.m = f.m === 1 ? 2 : 0; f.p = 0; f.x = f.x0 = f.x1 = 66; f.y = 53; f.w = 3; return; } var u = f.m === 1 ? f.p : 1 - f.p; f.x = lerp(104, f.m === 3 ? f.xs : 66, u); f.y = lerp(42, 53, u) - 60 * u * (1 - u); f.bk = u < 0.3; }
      else { f.w -= dt; if (f.p > 0) { f.p += dt / 1.3; if (f.p >= 1) { f.p = 0; f.x0 = f.x1; f.w = 2.6; } } else if (!on) { f.m = 3; f.p = 0.001; f.xs = f.x0; return; } else if (f.w < 0 && S.to && Math.abs(S.to.x - f.x0) < 14) { f.p = 0.001; f.x1 = f.x0 < 76 ? 91 : 65; } f.x = lerp(f.x0, f.x1, sm(f.p)); f.y = 53 - 18 * f.p * (1 - f.p) * 4 * 0.8; f.bk = false; }
      if (f.bk) leafDraw(); }
    function leafDraw() { var f = S.lf, m = Math.floor(t * 6) % 3, mv = f.p > 0, x = Math.round(f.x), y = Math.round(f.y); if (!mv || m === 0) { hl(x - 2, y, 5, '#ff8838'); hl(x - 1, y - 1, 3, '#ffb850'); } else if (m === 1) { rect(x - 1, y - 3, 2, 4, '#ff8838'); px(x, y - 4, '#ffb850'); } else { hl(x - 2, y - 1, 3, '#ffb850'); hl(x - 1, y, 3, '#ff8838'); px(x + 2, y - 2, '#ff8838'); } }
    function leafFront() { if (S.lf.m && !S.lf.bk) leafDraw(); }
  } });
