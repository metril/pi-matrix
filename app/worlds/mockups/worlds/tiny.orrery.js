/* Orrery: a great brass planetarium in an empty study. A glowing glass sun in the middle, four enamelled planets on swan-neck arms: the ringed giant and the blue planet
   sweep past close in front and small behind, each lit from the lamp with its true phase and throwing its shadow on wall and table. Below, in a blue case, the wheels that drive it:
   crank wheel, great wheel, spring barrel, escapement; on top a fly-ball governor and a chime bell. A tall window at the left lets in the weather, the hour and the light. */
var PG = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'], N = W * H, M = Math;
var CLR = 0, PAR = 1, WIN = 2, CLO = 3, FOG = 4, RAI = 5, DOW = 6, HAI = 7, SLE = 8, SNO = 9, LIG = 10, STO = 11, Z0 = 1.1e-7;
var LX = 71, LY = 20, PYL = 25, CT = 43, TB = 46, DP = 180, SK = .25; /* lamp, height of the planets' plane, top of the case, far edge of the table, depth, tilt */
function cols(s) { return s.split('|').map(function (r) { return r.split(' ').map(function (h) { return hx('#' + h); }); }); }
function tab() { var a = [].slice.call(arguments).map(cols), o = []; for (var i = 0; i < 12; i++) o.push([a[0][i], a[1][i], a[2][i]]); return o; }
function sm(a) { return a <= 0 ? 0 : a >= 1 ? 1 : a * a * (3 - 2 * a); }
function ss(v, a, b) { return sm((v - a) / (b - a)); }
function mx3(a, b, t) { return [a[0] + (b[0] - a[0]) * t + Z0, a[1] + (b[1] - a[1]) * t + Z0, a[2] + (b[2] - a[2]) * t + Z0]; }
function mul3(a, b) { return [a[0] * b[0] / 255 + Z0, a[1] * b[1] / 255 + Z0, a[2] * b[2] / 255 + Z0]; }
function hx(s) { var c = C(s); return [c[0] + Z0, c[1] + Z0, c[2] + Z0]; }
function nz(x, y) { var X = M.floor(x), Y = M.floor(y), u = x - X, v = y - Y; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); var a = hsh(X + Y * 57), b = hsh(X + 1 + Y * 57), c = hsh(X + Y * 57 + 57), d = hsh(X + 58 + Y * 57); return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v; }
function nt1(x, s) { var X = M.floor(x), u = x - X; u = u * u * (3 - 2 * u); var a = hsh(X + s * 31), b = hsh(X + 1 + s * 31); return a + (b - a) * u; }
/* ---- colours by weather, three hours of the day ---- */
/* wall: top, bottom */
var WAL = tab('d0c6fa e8dcfe|b6c4f6 d6e0fe|aee0e4 d6f6e4|b6b6cc cccbd8|dcdee8 eeeaec|82a0cc 9cb8d8|7474bc 9090cc|a4daf4 d4f2fc|94acb0 b0c4c2|98b0e8 c0d2f6|baa0e8 f0c4d0|6c8c98 8ea69a',
  '34588c 5478a4|7c5890 a878a0|94485c c06a58|5e5e84 7c748c|a8989c c4ac9c|385484 54709c|3c347c 58488c|4c78ac 7c9cb4|465c68 687c82|7078bc 9c8ecc|54387c 88507c|38426c 5c5474',
  '262866 34387c|322a6c 443a84|1c3c78 2c5088|303864 40487c|586884 70809a|1c3268 284480|281c60 382a78|284c80 3a6898|2a3e50 3c5660|384890 5064b0|301a5c 482870|202c50 303e60');
/* table: far, near */
var TBL = tab('e8809c d86488|d87cb0 c46098|e88c8c d86c80|b8849c a46c8c|d4b4c4 c49cb4|9478b0 7c5c9c|7864ac 604c94|c88cbc b070a4|8c90a8 747890|d8b4d8 c094c4|d088ac bc6898|84748c 6c5c7c',
  '7c4c74 643c64|84487c 683468|a04c5c 843c54|70547c 5c446c|98788c 806478|50487c 403868|483474 38285c|6c5488 584474|545c74 444c62|8068a8 645090|743c70 5c2c60|54445c 44344c',
  '482c64 382054|4c2c68 3c2058|38385c 2c2c4c|443858 342c48|5c5474 4c4464|302c60 242050|34205c 28184c|403c74 303060|303c50 263042|4c4484 3c346c|441c5c 34144c|2c2c40 222234');
/* light on things; light that comes through the window */
var LGT = tab('fcf6f6 fff0c8|eaeefc fff0d0|f4fcf4 fff4c0|d4d4de 505058|eceaee 585860|b4c4e0 283040|a4a4d4 1c1c30|dceefc c8e0f8|c6c2ce 303034|e4ecfe 606880|e0d0f0 ffd8c0|a4b8b8 484c40',
  '849cac ffc860|a890bc ffa48c|b48490 ff8440|888498 604c48|b8a8a8 806858|7888b0 504c58|746cac 342c44|8ca4c4 ffd898|7c7888 483c40|a098c8 d0a0b8|9078b0 ff9478|747c8c b07030',
  '6468a0 98b0ff|6c64a0 9090f0|58809c 80c8e8|686c8c 303848|8c98ac 505c70|5c74ac 283c60|6054a0 282850|6888bc a8d0ff|6c687c 303040|7c8cc8 a0b4f8|68509c 8060c0|5c7484 303c44');
/* the sky in the window: top, middle, horizon */
var SKY = tab('4c9cf4 88c4fc d0eefe|5c90e8 94bcf8 dce8fc|30b0dc 80d8e4 e0f6d8|a8b0c4 bcc2d0 d8d8dc|e4e8ec eceeee f4f2f0|5c80b4 7ca0c8 a8c4dc|545498 7474b0 a0a0d0|58b8e4 a8e0f4 f0fafc|7c8c94 9cacb0 c0ccc8|b0c4f0 ccdaf8 eef4ff|7470d0 b49ce4 ffd4c4|506c78 789088 ece09c',
  '2c6480 a49c84 ffd470|7058a4 d08898 ffc09c|8c3850 e06c44 ffc04c|60647c 8c8494 d0a898|a09498 c8b0a0 f0d4b0|304c78 5c7494 d4b4a4|302870 544888 94709c|3064a0 80a4c0 ffe0a8|40505c 687880 c0a898|5c6cb4 a094d0 f8c8c8|3c2470 88488c ff9c7c|303c4c 6c5450 f0a44c',
  '0e1a54 1c3478 385ca0|1e1c5c 34347c 5c5c9c|0c3450 145c74 34888c|242c48 384058 545c74|485c78 607890 8094a4|0e2448 1c3c68 34588c|140c44 281e60 443c84|143c70 306898 6ca4c8|1c2c3c 304450 4c6468|202e74 4054a0 6c84cc|180840 38206c 744c90|0e1c28 203440 5c6860');
/* the lamp by day, dusk, night; how much light comes in by the window; the pace of the wheels; how much the clouds are streaked */
var LMP = [[.5, .5, .46, .72, .62, .78, .92, .5, .8, .6, .62, .95], [.8, .8, .74, .9, .8, .9, 1, .74, .92, .84, .74, 1], [1, 1, .94, 1, .9, 1, 1.08, .98, 1, 1, .88, 1.05]];
var BMI = [[1, 1, 1, .1, .2, .5, .35, .9, .2, .55, .7, .4], [1, .9, 1, .35, .35, .4, .3, .85, .3, .5, .95, .75], [1, .8, .9, .25, .3, .4, .35, .9, .25, .75, .5, .35]];
var PACE = [1, .95, 1.45, .8, .6, .9, 1.1, 1.05, .7, .6, .35, 1.6], STR = [0, .1, .06, .5, .12, .42, .5, .12, .5, .3, .16, .5];
/* ---- fixed maps ---- */
var WX0 = 4, WX1 = 52, WY1 = 41, MU = 38, REG = new Uint8Array(N), LM = new Float32Array(N), TLM = new Float32Array(N), DPM = new Float32Array(N), SNL = new Float32Array(N), CHA = new Float32Array(N), FRO = new Float32Array(N), SPK = new Float32Array(N), ANG = new Float32Array(N), DST = new Float32Array(N), STK = new Float32Array(256 * 40), HILL = new Uint8Array(128), HIL2 = new Uint8Array(128);
var LB = new Float32Array(N * 3), SHL = new Float32Array(N), SHW = new Float32Array(N);
/* regions: 0 wall, 1 pane, 2 frame and sill, 3 table */
(function () { var x, y, p, d, dx, dy, a, b;
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) { p = y * W + x; SPK[p] = hsh(x * 1.7 + y * 131.3);
    REG[p] = y >= TB ? 3 : x >= WX0 && x < WX1 && y < WY1 ? (x === MU || x === MU + 1 ? 2 : 1) : x >= WX0 - 3 && x < WX1 + 2 && y < WY1 + 2 || x < WX1 + 4 && y >= WY1 + 1 && y < WY1 + 4 ? 2 : 0;
    dx = x + .5 - LX; dy = y + .5 - LY; d = M.sqrt(dx * dx + dy * dy); DST[p] = d; ANG[p] = M.atan2(dy, dx);
    LM[p] = y >= TB ? .75 * M.exp(-M.pow(M.sqrt(dx * dx + (y - 52) * (y - 52) * 5) / 44, 1.6)) : .95 * M.exp(-d / 21) + .3 * M.exp(-d / 60);
    /* high light: a slanting path from the window over the table, up the case and its wheels */
    a = x - (y - 40) * 1.7; TLM[p] = y >= 43 ? sm((a - 7) / 3) * sm((37 - a) / 3) * (1 - .86 * sm(1.7 - M.abs(a - 26.5))) : 0;
    /* low light: the shape of the window on the far wall */
    a = x - (y - 20) * .16; DPM[p] = y < TB ? sm((y - 6.2) / 1.6) * sm((40.5 - y) / 1.6) * sm((a - 82) / 1.6) * sm((123 - a) / 1.6) * (1 - .8 * sm(1.9 - M.abs(a - 111))) : .3 * sm((x - 60) / 30) * sm((y - 46) / 9);
    SNL[p] = y < TB ? M.exp(-y / 15) * (.5 + .5 * M.exp(-M.abs(x - 40) / 50)) : .35 * M.exp(-M.abs(x - 40) / 30);
    /* star chart painted on the wall round the lamp */
    d = M.sqrt(dx * dx + dy * dy); if (x > WX1 + 1 && y < TB) CHA[p] = M.max(0, 1 - M.abs(d - 27) / .8, 1 - M.abs(d - 41) / .8) * .8;
    if (REG[p] === 1) { a = M.min(x - WX0, x < MU ? MU - 1 - x : 40, WX1 - 1 - x, x > MU + 1 ? x - MU - 2 : 40); b = WY1 - 1 - y; FRO[p] = M.min(a * .9 + b * .32, b * .8 + a * .22) + 5 * nz(x * .55 + y * .3, y * .5 - x * .2) - 1.5; } }
  for (x = 0; x < 128; x++) { HILL[x] = M.round(35.5 - 3.2 * M.exp(-M.pow((x - 31) / 11, 2)) - 1.4 * M.exp(-M.pow((x - 8) / 7, 2)) - nt1(x * .3, 4) * 1.3); HIL2[x] = M.round(39 - 3 * M.exp(-M.pow((x - 47) / 9, 2)) - 1.5 * M.exp(-M.pow((x - 4) / 12, 2)) - nt1(x * .24, 9)); }
  for (y = 0; y < 40; y++) for (x = 0; x < 256; x++) { a = nz(x * .035 + y * .05, y * .2 + 7) * .75 + nz(x * .1, y * .45 + 30) * .25; b = nz((x - 256) * .035 + y * .05, y * .2 + 7) * .75 + nz((x - 256) * .1, y * .45 + 30) * .25; STK[y * 256 + x] = a + (b - a) * smooth01(x, 180, 256) - .5; } })();
/* constellations on the chart, bright points and the lines between them */
var CON = [[[91, 13], [97, 17], [103, 15], [108, 32]], [[86, 33], [92, 38], [99, 35], [97, 30]], [[59, 6], [64, 4], [69, 6]]];
/* ---- small drawing tools; everything solid takes the light that lies on its place ---- */
function pt(p, r, g, b, a) { var F = fb, v; p *= 3; v = F[p] + (r - F[p]) * a; F[p] = v > 255 ? 255 : v; v = F[p + 1] + (g - F[p + 1]) * a; F[p + 1] = v > 255 ? 255 : v; v = F[p + 2] + (b - F[p + 2]) * a; F[p + 2] = v > 255 ? 255 : v; }
/* c is the thing's own colour, k brighter or darker */
function lit(x, y, c, k, a) { x = M.floor(x); y = M.floor(y); if (x < 0 || x > 127 || y < 0 || y > 63) return; var p = y * W + x, q = p * 3; pt(p, M.min(255, c[0] * LB[q] * k), M.min(255, c[1] * LB[q + 1] * k), M.min(255, c[2] * LB[q + 2] * k), a); }
function raw(x, y, c, a) { x = M.floor(x); y = M.floor(y); if (x < 0 || x > 127 || y < 0 || y > 63) return; pt(y * W + x, c[0], c[1], c[2], a); }
function add(x, y, c, a) { x = M.floor(x); y = M.floor(y); if (x < 0 || x > 127 || y < 0 || y > 63) return; var q = (y * W + x) * 3, F = fb; F[q] = M.min(255, F[q] + c[0] * a); F[q + 1] = M.min(255, F[q + 1] + c[1] * a); F[q + 2] = M.min(255, F[q + 2] + c[2] * a); }
function bx(x, y, w, h, c, k) { x = M.round(x); y = M.round(y); for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) lit(x + i, y + j, c, k === undefined ? 1 : k, 1); }
/* smooth rod between two points */
function rod(x0, y0, x1, y1, w0, w1, c, k) { var dx = x1 - x0, dy = y1 - y0, L2 = dx * dx + dy * dy + Z0, h = M.max(w0, w1) / 2, xa = M.floor(M.min(x0, x1) - h - .5), xb = M.ceil(M.max(x0, x1) + h + .5), ya = M.floor(M.min(y0, y1) - h - .5), yb = M.ceil(M.max(y0, y1) + h + .5), x, y, qx, qy, t, d; for (y = ya; y <= yb; y++) for (x = xa; x <= xb; x++) { qx = x + .5 - x0; qy = y + .5 - y0; t = clamp((qx * dx + qy * dy) / L2, 0, 1); qx -= dx * t; qy -= dy * t; d = (w0 + (w1 - w0) * t) / 2 + .5 - M.sqrt(qx * qx + qy * qy); if (d > 0) lit(x, y, c, k, d > 1 ? 1 : d); } }
function disc3(x0, y0, r, c, k) { var x, y, d; for (y = M.floor(y0 - r - .5); y <= y0 + r + .5; y++) for (x = M.floor(x0 - r - .5); x <= x0 + r + .5; x++) { d = r + .5 - M.sqrt((x + .5 - x0) * (x + .5 - x0) + (y + .5 - y0) * (y + .5 - y0)); if (d > 0) lit(x, y, c, k * (1.12 - .22 * (y + .5 - y0 + (x + .5 - x0) * .6) / r), d > 1 ? 1 : d); } }
var BR = { d: hx('#a85a3c'), m: hx('#e0983c'), l: hx('#f8c450'), h: hx('#ffe48c'), w: hx('#fff6cc') };
/* ---- the wheels: [x, y, teeth, spokes, hub] ; tooth module .83, so that they mesh ---- */
function wheel(cx, cy, n, sp, hub) { var R = n * .83, o = [], x, y, d, a; for (y = M.floor(cy - R - 2); y <= cy + R + 2; y++) for (x = M.floor(cx - R - 2); x <= cx + R + 2; x++) { d = M.sqrt((x + .5 - cx) * (x + .5 - cx) + (y + .5 - cy) * (y + .5 - cy)); if (d > R + 1.7) continue; a = M.atan2(y + .5 - cy, x + .5 - cx) / TAU; o.push(y * W + x, d, a < 0 ? a + 1 : a, (-(y + .5 - cy) * .8 - (x + .5 - cx) * .5) / R); } return { R: R, n: n, sp: sp, hub: hub, x: cx, y: cy, a: new Float32Array(o) }; }
var G = [wheel(72, 54, 10, 5, 2.4), wheel(85.6, 50.6, 7, 3, 1.6), wheel(99.2, 54, 10, 0, 1.6), wheel(59.2, 55.6, 6, 0, 1.6)];
/* turning of a wheel driven by another so that tooth falls into gap */
function mesh(a, ra, b) { var th = M.atan2(b.y - a.y, b.x - a.x) / TAU, u = (th - ra) * a.n; return th + .5 - (.5 - u) / b.n; }
/* ---- planets: distance, size, turns in one great round, height of the arm on the column, start ---- */
var PLA = [[17, 3.2, 5, 9], [26, 4.5, 3, 11.5], [36, 5.9, 2, 14], [50, 7.1, 1, 16.5]], NP4 = 4, ALI = -.06; /* ALI: the direction in which they all line up, turns */
var ENA = [[hx('#ff7858'), hx('#d84860'), hx('#ffb884')], [hx('#38c0a4'), hx('#1c8c94'), hx('#a0ecc0')], [hx('#3c8cf4'), hx('#68d070'), hx('#f8fcff')], [hx('#ffc890'), hx('#c878b8'), hx('#fff0d4')]];
/* the comet's path round the lamp by equal areas: quick near the lamp, slow far out */
var COM = (function () { var o = [], n = 400, i, v, r, T = [0], P = []; for (i = 0; i <= n; i++) { v = -2.42 + 4.84 * i / n; r = 31 / (1 + M.cos(v)); P.push([-r * M.cos(v), r * M.sin(v)]); if (i) T.push(T[i - 1] + r * r); } for (i = 0, v = 0; i <= 200; i++) { r = T[n] * i / 200; while (v < n - 1 && T[v + 1] < r) v++; T[n + 1] = (r - T[v]) / (T[v + 1] - T[v]); o.push(P[v][0] + (P[v + 1][0] - P[v][0]) * T[n + 1], P[v][1] + (P[v + 1][1] - P[v][1]) * T[n + 1]); } return new Float32Array(o); })();
/* the tree outside, a ragged crown on a leaning trunk: x, y, tone 0 dark .. 2 light */
var TREE = (function () { var o = [], x, y, u, v, d, n; for (y = 17; y < 37; y++) for (x = 36; x < 60; x++) { u = (x - 47.5) / (9.5 - (y < 22 ? (22 - y) * .8 : 0) - (y > 31 ? (y - 31) * 1.1 : 0)); v = (y - 27) / 9.5; d = u * u + v * v * .75; n = nz(x * .42, y * .42 + 5); if (d + (n - .5) * 1.5 > .95) continue; o.push(x, y, n > .56 && v < .5 ? 2 : u * .5 - v * -.6 > .28 || n < .3 ? 0 : 1); } return new Int16Array(o); })();
/* fair clouds with flat feet and stepped tops */
function rows(R) { var o = []; R.forEach(function (r, y) { for (var x = 0; x < r.length; x++) if (r.charAt(x) !== '.') o.push(x, y, +r.charAt(x)); }); return new Int16Array(o); }
var PCL = [rows(['........444...........', '......4444444..444....', '.....444444444444444..', '..44.4444444344444443.', '.44444444433334444333.', '4444443333333333333332', '.33322222222222222222.']), rows(['.....4444.....', '...44444444...', '.444444444333.', '44433333333332', '.222222222222.'])];
var CTO = []; /* cloud tones dark to light: day, dusk, night */
CTO[0] = cols('88a4e0 a4bcf0 c4d6fa ecf2ff ffffff|7c5498 a46ca4 d088a0 f8b098 ffd8b0|30306c 44448c 6060a8 8c8ccc b8b8ec');
CTO[1] = cols('5058a4 7c78c4 a898dc dcc8f0 fff4e8|38286c 5c4084 8c5490 cc7c8c ffbc98|221a58 382c78 54449c 7c6cc0 b4a4ec');
CTO[2] = cols('344c58 405c66 527074 6c8884 94a498|28303f 363a50 4a4660 74586c b07c78|101c26 1a2a34 263a42 384e52 506866');
CTO[3] = cols('3c3c80 4c4c94 6060a8 7c7cc0 a0a0d8|241c58 30286c 403880 584c90 846898|181040 20184c 2c225c 403474 5c5090');
/* ---- state ---- */
function mk(now, ph) { var S = { w: new Float64Array(12), h: new Float64Array(3), t: Z0, ph: .2 + Z0, tk: Z0, gv: Z0, gu: Z0, cx: 40 + Z0, rr: Z0, sf: Z0, wi: Z0, ca: Z0, sn: Z0, hh: Z0, fr: Z0, wl: Z0, sl: Z0, fg: Z0, fl: Z0, fq: Z0, fn: 0, ft: 3 + Z0, pc: 1 + Z0, sh: [], ba: [], dr: [], P: [], last: now }, i;
  S.w[now] = 1; S.h[ph] = 1; for (i = 0; i < 9; i++) S.sh.push({ u: -1 - i * .13 + Z0, k: i, n: i * 7 }); for (i = 0; i < 12; i++) S.ba.push({ u: -.2 - i * .31 + Z0, n: i * 5 }); for (i = 0; i < 10; i++) S.dr.push({ x: Z0, y: 99 + Z0, v: Z0, q: i * .23 + Z0 });
  for (i = 0; i < 5; i++) S.P.push({ x: Z0, y: Z0, z: Z0, p: 1 + Z0, r: 1 + Z0, X: Z0, th: Z0 });
  if (now === WIN || now === STO) for (i = 0; i < 9; i++) S.sh[i].u = .97 - ((i * 4) % 9) * .2; if (now === HAI) for (i = 0; i < 12; i++) S.ba[i].u = .9 - i * .17; S.sn = now === SNO ? 1 : 0; S.hh = now === HAI ? .7 : 0; S.fr = now === SNO ? 1 : 0; S.wl = now === DOW ? 1 : 0; S.sl = now === SLE ? 1 : 0; S.fg = now === FOG ? 1 : 0; S.ca = opn(now); S.wi = wnd(now); S.pc = PACE[now]; return S; }
function opn(n) { return n === WIN ? 1 : n === STO ? .85 : n === HAI ? .55 : n === FOG ? .6 : 0; }
function wnd(n) { return n === WIN ? 1 : n === STO ? 1.25 : n === PAR ? .25 : n === DOW ? .2 : .12; }
function tow(v, g, r) { return v < g ? M.min(g, v + r) : M.max(g, v - r); }
function step(S, now, ph, dt) {
  var i, a = 0, z, q; for (i = 0; i < 12; i++) S.w[i] = tow(S.w[i], i === now ? 1 : 0, dt / 10); for (i = 0; i < 3; i++) S.h[i] = tow(S.h[i], i === ph ? 1 : 0, dt / 9);
  S.t += dt; S.wi += (wnd(now) - S.wi) * (1 - M.exp(-dt / 3)); S.pc += (PACE[now] - S.pc) * (1 - M.exp(-dt / 3)); S.ph += dt * S.pc / 48; if (S.ph > 40) S.ph -= 40; S.tk += dt * (.65 + .35 * S.pc); S.gv += dt * (.35 + .5 * S.pc); S.gu += dt * (.5 + S.wi); S.cx += dt * (.5 + S.wi * 5); S.rr += dt * (1 + S.wi * .3); S.sf += dt;
  S.ca += (opn(now) - S.ca) * (1 - M.exp(-dt / 1.6)); S.sn = tow(S.sn, now === SNO ? 1 : 0, dt / 13); S.hh = tow(S.hh, now === HAI ? 1 : 0, dt / (now === HAI ? 26 : 12)); S.fr = tow(S.fr, now === SNO ? 1 : 0, dt / 14); S.wl = tow(S.wl, now === DOW ? 1 : 0, dt / 14); S.sl = tow(S.sl, now === SLE ? 1 : 0, dt / 12); S.fg = tow(S.fg, now === FOG ? 1 : 0, dt / 11);
  /* papers and leaves: each flight, once begun, goes on until it is out of the room */
  a = S.w[WIN] > .5 && now === WIN || S.w[STO] > .5 && now === STO; for (i = 0; i < S.sh.length; i++) { z = S.sh[i]; if (z.u > 0) { z.u += dt * (.13 + .1 * S.wi); if (z.u > 1) { z.u = -.15 - 1.1 * hsh(z.n * 3.1); z.n += 11; } } else if (a) { z.u += dt * .22; } else z.u = M.min(z.u, -.1 - i * .11); }
  a = S.w[HAI] > .45 && now === HAI; for (i = 0; i < S.ba.length; i++) { z = S.ba[i]; if (z.u > 0) { z.u += dt / 2.6; if (z.u > 1) { z.u = -.1 - .8 * hsh(z.n * 1.7); z.n += 9; } } else if (a) z.u += dt * .5; else z.u = M.min(z.u, -.2 - i * .2); }
  /* far lightning from a fixed list of places, every seven seconds */
  S.fl = M.max(0, S.fl - dt * (S.fl > .6 ? 1.1 : .7)); if (S.fq > 0) { S.fq -= dt; S.fl = M.min(1, S.fl + dt * 9); } if (S.w[STO] > .9 && now === STO) { S.ft -= dt; if (S.ft < 0) { S.ft = 11; S.fq = .13; S.fn++; } }
  var sf = S.sfr || (S.sfr = STORMF.make({ id: 'orrery', x0: WX0, x1: WX1, y1: WY1, top: 3, base: 20, ground: 30, free: [WX0 + 1, MU - 1], light: 1, from: -1, size: 'small', designs: 'A' })); STORMF.step(sf, S.w[LIG], S.t); if (S.w[LIG] > .02) S.fl = M.max(sf.flash, S.w[STO] > .02 ? S.fl : 0);
  a = S.w[SLE] > .5 && now === SLE; for (i = 0; i < S.dr.length; i++) { z = S.dr[i]; if (z.y < 70) { z.v += dt * 60; z.y += z.v * dt; if (z.y > 57 + i % 3 * 2) z.y = 99; } else { z.q -= dt; if (z.q < 0 && a) { q = S.P[i % 4]; z.x = q.x + (i % 3 - 1) * q.r * .3; z.y = q.y + q.r; z.v = 0; z.q = .5 + 1.3 * hsh(i * 3 + M.floor(S.t)); } } }
}

/* colours and strengths of this frame */
function frame(S) {
  var V = { S: S, w: new Float64Array(12), h: new Float64Array(3) }, i, j, z = 0; for (i = 0; i < 12; i++) z += V.w[i] = sm(S.w[i]) + Z0; for (i = 0; i < 12; i++) V.w[i] /= z; for (i = z = 0; i < 3; i++) z += V.h[i] = sm(S.h[i]) + Z0; for (i = 0; i < 3; i++) V.h[i] /= z;
  function mixt(T, n) { var o = [Z0, Z0, Z0], i, j, u, c; for (i = 0; i < 12; i++) if (V.w[i] > .001) for (j = 0; j < 3; j++) { u = V.w[i] * V.h[j]; if (u < .001) continue; c = T[i][j][n]; o[0] += c[0] * u; o[1] += c[1] * u; o[2] += c[2] * u; } return o; }
  function num(T) { var o = Z0, i, j; for (i = 0; i < 12; i++) for (j = 0; j < 3; j++) o += T[j][i] * V.w[i] * V.h[j]; return o; }
  V.W0 = mixt(WAL, 0); V.W1 = mixt(WAL, 1); V.T0 = mixt(TBL, 0); V.T1 = mixt(TBL, 1); V.A = mixt(LGT, 0); V.B = mixt(LGT, 1); V.s0 = mixt(SKY, 0); V.s1 = mixt(SKY, 1); V.s2 = mixt(SKY, 2); V.lp = num(LMP); V.bm = num(BMI); V.st = Z0; for (i = 0; i < 12; i++) V.st += STR[i] * V.w[i];
  V.dy = V.h[0]; V.du = V.h[1]; V.ni = V.h[2]; V.dk = V.du * .55 + V.ni;
  if (V.w[STO] > .02) V.lp *= 1 - V.w[STO] * (.16 + .2 * sm(M.sin(S.t * 5.1) * M.sin(S.t * 1.7) * 1.6) + .12 * M.sin(S.t * 2.3));
  if (V.w[PAR] > .02) { V.pl = sm(.5 + .8 * M.sin(S.t * .52 + .6)); V.bm *= 1 - V.w[PAR] * .85 * (1 - V.pl); } else V.pl = 1 - Z0;
  z = S.ph - M.floor(S.ph); V.f = z; V.chi = Z0; for (i = 0; i < 3; i++) { j = (z - i * .022 + 1) % 1; if (j < .08) V.chi = M.max(V.chi, 1 - j / .08); } V.lp *= 1 + .16 * V.chi;
  V.pr = { r: ss(V.w[RAI] + V.w[STO] * .9, .3, 1) + Z0, d: ss(V.w[DOW], .3, 1) + Z0, h: ss(V.w[HAI], .3, 1) + Z0, l: ss(V.w[SLE], .3, 1) + Z0, s: ss(V.w[SNO], .3, 1) + Z0 }; V.wet = M.min(.9999, V.pr.r + V.pr.d); V.hz = sm(S.fg) + Z0;
  V.lc = [255 + Z0, 206 + Z0, 124 + Z0]; V.hc = mx3(V.W1, V.s2, .4); V.cold = sm(S.fr) + Z0; return V; }
/* where everything in the machine stands */
function place(S, V) {
  var i, q, P, th, X, Z, p, tr = .12 * (V.w[WIN] * .5 + V.w[STO]) , a; for (i = 0; i < 4; i++) { q = PLA[i]; P = S.P[i]; th = (ALI + S.ph * q[2]) * TAU; X = q[0] * M.cos(th); Z = q[0] * M.sin(th); a = tr * (M.sin(S.t * (5 - i * .6) + i * 2) + .5 * M.sin(S.t * 3.1 + i)) * .8 * (.5 + .5 * M.sin(S.gu * 1.1 + i)); p = 1 / (1 - Z / DP); P.th = th; P.X = X; P.z = Z; P.p = p; P.r = q[1] * p; P.x = LX + (X + a * 5) * p; P.y = PYL + (Z * SK + a * 9) * p; }
  /* the moon on its own little wheel round the blue planet */
  P = S.P[4]; q = S.P[2]; th = S.ph * 13 * TAU + 1; X = q.X + 9.4 * M.cos(th); Z = q.z + 9.4 * M.sin(th); p = 1 / (1 - Z / DP); P.X = X; P.z = Z; P.p = p; P.r = 1.75 * p; P.x = LX + X * p; P.y = q.y + (Z - q.z) * .16 * p - 1; P.th = th; }
function blot(B, cx, cy, rx, ry, soft, a, wall) { var x, y, d, p, v, y1 = wall ? TB - 1 : 63, y0 = wall ? 0 : TB; rx = M.max(1, rx); ry = M.max(.6, ry); for (y = M.max(y0, M.floor(cy - ry - soft)); y <= M.min(y1, cy + ry + soft); y++) for (x = M.max(0, M.floor(cx - rx - soft)); x <= M.min(127, cx + rx + soft); x++) { d = M.sqrt((x + .5 - cx) * (x + .5 - cx) / (rx * rx) + (y + .5 - cy) * (y + .5 - cy) / (ry * ry)); v = (1 - d) * M.min(rx, ry) / soft + .5; if (v <= 0) continue; p = y * W + x; v = (v > 1 ? 1 : v) * a; if (v > B[p]) B[p] = v; } }
/* shadows: by the lamp on wall and table, by the window on the far wall and the table */
function shadows(S, V) {
  var i, P, k, a, j, x, y, low = V.du * V.bm + S.fl, hi = (V.dy + V.ni) * V.bm; SHL.fill(0); SHW.fill(0);
  for (i = 0; i < 5; i++) { P = S.P[i];
    if (P.z < -3) { k = 60 / -P.z; if (k < 7) { a = clamp((7 - k) / 3.5, 0, 1); j = LX + P.X * k * .74; y = 15 + (i % 2) * 3; blot(SHL, j, y, P.r / P.p * M.min(k, 4.5) * .74, P.r / P.p * M.min(k, 4.5) * .74, 1 + k * .35, a, 1); if (i === 3) blot(SHL, j, y, P.r / P.p * M.min(k, 4.5) * 1.35, 1.6, 1.2, a, 1); if (i < 4) blot(SHL, j, y + 26, .7 + k * .3, 24, .8 + k * .2, a * .8, 1); } }
    k = 1.24; y = 53 + P.z * k * SK / (1 - P.z * k / DP); x = LX + P.X * k / (1 - P.z * k / DP); if (y < 72) blot(SHL, x, y, P.r * 1.25, P.r * .42, 1.6, .85, 0);
    if (hi > .05 && y < 70) blot(SHW, x + 9, y + 2, P.r * 1.15, P.r * .45, 1.2, .8, 0);
    if (low > .03) blot(SHW, P.x + 25 + P.z * .2, P.y - 3, P.r * 1.05, P.r * 1.05, 1.1, .9, 1); }
  if (low > .03) { blot(SHW, LX + 25, LY - 2, 8, 8, 1, .9, 1); for (y = 26; y < TB; y++) for (x = LX + 23; x < LX + 27; x++) SHW[y * W + x] = .9; for (i = 0; i < 4; i++) { P = S.P[i]; for (j = 1; j < 14; j++) { armAt(S, i, j / 14); blot(SHW, AX + 25 + P.z * .2 * j / 14, AY - 3, .8, .8, .9, .75, 1); } } } }
var AX = Z0, AY = Z0, AP = 1 + Z0;
/* a point on the swan-neck arm of planet i, 0 at the column, 1 under the planet */
function armAt(S, i, u) { var P = S.P[i], q = PLA[i], v = 1 - u, h1 = q[3], h2 = M.max(h1 + 1, q[1] + 6), e = q[1] * .9, f = 3 * v * v * u * .55 + 3 * v * u * u * 1.02 + u * u * u, Y = v * v * v * h1 + 3 * v * v * u * h2 + 3 * v * u * u * h2 + u * u * u * e, X = P.X * f, Z = P.z * f; AP = 1 / (1 - Z / DP); AX = LX + X * AP + (P.x - LX - P.X * P.p) * u; AY = PYL + (Y + Z * SK) * AP + (P.y - PYL - P.z * SK * P.p) * u; }
/* ---- the room and the light on every place ---- */
function room(S, V) {
  var x, y, p, q, F = fb, t = S.t, lk = V.lp * (.2 * V.dy + .52 * V.du + .72 * V.ni), sd = V.lp * (.24 * V.dy + .3 * V.du + .37 * V.ni), la = V.lp * (.42 * V.dy + .8 * V.du + 1.05 * V.ni), sl, sw, v, r, g, b, bt, bl, e, slx = 5 * M.sin(t * .13 + .5), sh = M.floor(slx), sf = slx - sh, hi = (V.dy * .62 + V.ni * .9) * V.bm * .5, lo = V.du * V.bm * .4, rip = V.wet * .75 + V.pr.l * .4, a, fl = S.fl * (V.w[LIG] * (.13 * V.dy + .24 * V.du + .3 * V.ni) + V.w[STO] * .16), fs = S.fl * .3, snl = sm(S.sn) * (.7 * V.dy + .3 * V.du + .3 * V.ni), pw = V.w[PAR], cs, mm;
  var Lr = V.lc[0], Lg = V.lc[1], Lb = V.lc[2], W0 = V.W0, W1 = V.W1, T0 = V.T0, T1 = V.T1, A = V.A, B = V.B, c0, c1, rk = M.floor(S.rr * 34);
  for (y = 0; y < H; y++) { v = y < TB ? y / TB : (y - TB) / (H - TB); c0 = y < TB ? W0 : T0; c1 = y < TB ? W1 : T1; var br = c0[0] + (c1[0] - c0[0]) * v, bg = c0[1] + (c1[1] - c0[1]) * v, bb = c0[2] + (c1[2] - c0[2]) * v;
    if (y === TB) { br *= 1.12; bg *= 1.12; bb *= 1.12; }
    for (x = 0, p = y * W, q = p * 3; x < W; x++, p++, q += 3) {
      sl = SHL[p]; sw = SHW[p]; e = x - sh; bt = y >= TB - 3 && e >= 1 && e < 128 ? TLM[p - sh] * (1 - sf) + TLM[p - sh - 1] * sf : 0;
      a = 1; if (rip > .02) { a = STK[(((y * 5 - rk) & 255)) + M.floor((x * .62 + y * .2) % 40) * 256]; a = 1 - rip * clamp(.5 + a * 4, 0, 1); }
      mm = DPM[p] * lo * a * (1 - sw * .85); bl = (y >= TB - 3 ? bt * hi : 0) * a + mm * .5; bl *= 1 - sw * .5; bl += SNL[p] * snl;
      cs = 1; if (pw > .02) cs = 1 - pw * .22 * V.dy * clamp(.5 + 1.6 * M.sin(x * .035 - t * .52 + 1), 0, 1);
      if (rip > .02) cs *= 1 - (1 - a) * (V.pr.d * .16 + V.pr.r * .1);
      e = LM[p] * (1 - sl * .8);
      if (REG[p] !== 1) { r = (1 - sd * sl) * cs * (1 - fs * sw); F[q] = M.min(255, br * r + Lr * e * lk + B[0] * bl + 190 * fl * (1 - sw)); F[q + 1] = M.min(255, bg * r + Lg * e * lk * .86 + B[1] * bl + 186 * fl * (1 - sw)); F[q + 2] = M.min(255, bb * r + Lb * e * lk * .62 + B[2] * bl + 236 * fl * (1 - sw)); if (mm > .01) { g = mm * 1.5; F[q] += (B[0] - F[q]) * g; F[q + 1] += (B[1] - F[q + 1]) * g; F[q + 2] += (B[2] - F[q + 2]) * g; } }
      r = cs * (1 - .25 * sl * V.lp); LB[q] = (A[0] * r + Lr * e * la + B[0] * bl * 1.1 + 150 * fl) / 255; LB[q + 1] = (A[1] * r + Lg * e * la + B[1] * bl * 1.1 + 150 * fl) / 255; LB[q + 2] = (A[2] * r + Lb * e * la * .9 + B[2] * bl * 1.1 + 190 * fl) / 255; } }
}
/* chart lines and constellations; at night the pierced lamp throws moving stars about the room */
function chart(S, V) {
  var x, y, p, c = mx3(mul3(hx('#fff0b8'), V.A), [254.0001, 226.0001, 150.0001], .3 + .3 * V.dk), i, j, k, a = .5 + .5 * V.chi, u, d, X, Y; if (V.hz > 0) a *= 1 - V.hz * .7;
  for (p = W * TB - 1; p >= 0; p--) if (CHA[p] > 0) pt(p, c[0], c[1], c[2], CHA[p] * a * (1 - .5 * SHL[p]));
  for (i = 0; i < CON.length; i++) for (j = 0; j < CON[i].length; j++) { u = CON[i][j]; if (j) { d = CON[i][j - 1]; for (k = 1; k < 8; k++) raw(d[0] + (u[0] - d[0]) * k / 8 + .5, d[1] + (u[1] - d[1]) * k / 8 + .5, c, .3 * a); } raw(u[0], u[1], c, 1 * a + .1); if (j % 2) { raw(u[0] + 1, u[1], c, .8 * a); raw(u[0], u[1] + 1, c, .8 * a); raw(u[0] + 1, u[1] + 1, c, .8 * a); } }
  a = V.ni * (.75 * (V.w[CLR] + V.w[PAR] + V.w[WIN]) + .45 * (V.w[CLO] + V.w[LIG])); if (a < .03) return; a *= 1.25; c = [254.0001, 206.0001, 112.0001];
  for (i = 0; i < 150; i++) { d = 15 + 60 * M.sqrt((i + .3 + .5 * hsh(i * 3.7)) / 150); u = i * 2.4 + .3 * hsh(i * 9.1) + S.t * .035; X = LX + d * M.cos(u) * 1.15; Y = LY + d * M.sin(u) * .95; if (X < 0 || X > 126 || Y < 0 || Y > TB - 2) continue; p = M.floor(Y) * W + M.floor(X); if (REG[p] === 1 || REG[p] === 2) continue; k = a * (1 - .9 * SHL[p]) * (.45 + .5 * hsh(i * 5)); add(X, Y, c, k); if (i % 3 === 0) { add(X + 1, Y, c, k * .7); } } }
/* paints */
var K_2c9ca4 = hx('#2c9ca4'), K_38489c = hx('#38489c'), K_3c78c0 = hx('#3c78c0'), K_3c7c84 = hx('#3c7c84'), K_4860b8 = hx('#4860b8'), K_48a890 = hx('#48a890'), K_48c0bc = hx('#48c0bc'), K_4c4870 = hx('#4c4870'), K_58a0f0 = hx('#58a0f0'), K_58bc84 = hx('#58bc84'), K_5c80b8 = hx('#5c80b8'), K_6c9468 = hx('#6c9468'), K_70a8e8 = hx('#70a8e8'), K_7c6078 = hx('#7c6078'), K_84e0d0 = hx('#84e0d0'), K_88dcc0 = hx('#88dcc0'), K_8c98d8 = hx('#8c98d8'), K_8ca4e8 = hx('#8ca4e8'), K_8cc4d8 = hx('#8cc4d8'), K_90d8ff = hx('#90d8ff'), K_a8a0cc = hx('#a8a0cc'), K_b8ccff = hx('#b8ccff'), K_c8b4dc = hx('#c8b4dc'), K_d0c4e0 = hx('#d0c4e0'), K_d88c98 = hx('#d88c98'), K_e05c70 = hx('#e05c70'), K_e87868 = hx('#e87868'), K_e8fcff = hx('#e8fcff'), K_f06070 = hx('#f06070'), K_f06858 = hx('#f06858'), K_f4dcd0 = hx('#f4dcd0'), K_f6fafc = hx('#f6fafc'), K_ff7080 = hx('#ff7080'), K_ff94a0 = hx('#ff94a0'), K_ffa040 = hx('#ffa040'), K_ffd850 = hx('#ffd850'), K_fff0d8 = hx('#fff0d8'), K_fff2f4 = hx('#fff2f4'), K_fff8ec = hx('#fff8ec'), K_fffaf0 = hx('#fffaf0'), K_ffffff = hx('#ffffff');
/* ---- the window ---- */
function wp(x, y, c, a) { x = M.floor(x); y = M.floor(y); if (x < WX0 || x >= WX1 || y < 0 || y >= WY1) return; var p = y * W + x; if (REG[p] === 1) pt(p, c[0], c[1], c[2], a); }
function tones(n, V) { var o = []; for (var i = 0; i < 5; i++) o.push(mx3(mx3(CTO[n * 1][0][i], CTO[n][1][i], V.du / (V.dy + V.du + Z0)), CTO[n][2][i], V.ni)); return o; }
function skyfill(S, V) {
  var x, y, p, F = fb, v, c, d, r, g, b, n, st = V.st, cx = M.floor(S.cx), so = ss(V.w[STO], .1, .9), dw = ss(V.w[DOW], .1, .9), sw = ss(V.w[WIN], .1, .9), T = so > .01 ? tones(2, V) : dw > .01 ? tones(3, V) : null, h, fl = S.fl * (V.w[LIG] * .22 + V.w[STO] * .35), wt;
  for (y = 0; y < WY1; y++) { v = y / 36; if (v > 1) v = 1; c = v < .5 ? V.s0 : V.s1; d = v < .5 ? V.s1 : V.s2; v = v < .5 ? v * 2 : v * 2 - 1; r = c[0] + (d[0] - c[0]) * v; g = c[1] + (d[1] - c[1]) * v; b = c[2] + (d[2] - c[2]) * v;
    for (x = WX0; x < WX1; x++) { p = y * W + x; if (REG[p] !== 1) continue; n = 1 + st * STK[(y < 40 ? y : 39) * 256 + (x + cx & 255)] * 1.1; F[p * 3] = clamp(r * n + 210 * fl, 0, 255); F[p * 3 + 1] = clamp(g * n + 200 * fl, 0, 255); F[p * 3 + 2] = clamp(b * n + 240 * fl, 0, 255);
      if (sw > .01) { n = STK[((y * 1.3 + 7) | 0) % 40 * 256 + (M.floor(x * .7) + M.floor(S.cx * .8) & 255)]; if (n > .13) pt(p, 255 * (1 - .5 * V.ni), 250 * (1 - .4 * V.ni - .2 * V.du), 250 * (1 - .15 * V.ni - .4 * V.du), sw * (n > .2 ? .8 : .45)); }
      if (so > .01) { h = 27 + 5 * M.sin(x * .09 + S.t * .05) - (x - 4) * .16 + 3 * (nt1((x + cx) * .28, 3) - .5) - (1 - so) * 34; if (y < h) { n = STK[M.floor(y * .8 + x * .3) % 40 * 256 + (M.floor(x * .8) + cx & 255)] * 1.3 + .42 - (h - y < 4 ? .3 : 0) + (y < 7 ? -.1 : 0); n = n < .15 ? T[0] : n > .75 ? T[3] : n > .45 ? mx3(T[1], T[3], (n - .45) * 3.3) : mx3(T[0], T[1], (n - .15) * 3.3); pt(p, M.min(255, n[0] + 150 * fl), M.min(255, n[1] + 150 * fl), M.min(255, n[2] + 160 * fl), 1); } }
      if (dw > .01 && T && so < .01) { h = nt1((x + S.cx * .3) * .33, 5); n = 20 + 20 * h - (1 - dw) * 44; if (y < n) { c1x = T[h > .55 ? 0 : 1]; pt(p, c1x[0], c1x[1], c1x[2], .55 * (1 - y / (n + 8))); } } } } }
var c1x = [Z0, Z0, Z0];
/* sun at the hills at dusk, moon at night; both go behind cloud, the sun behind the hills */
function bodies(S, V) { var open = V.w[CLR] + V.w[WIN] + V.w[PAR] * .9 + V.w[HAI] * .7, x, y, d, a, my; if (V.du > .02 && open > .1) { my = 30 + 12 * (1 - sm(open * 1.3)) + 12 * (1 - V.du); for (y = 18; y < 40; y++) for (x = WX0; x < 34; x++) { d = M.sqrt((x + .5 - 14) * (x + .5 - 14) + (y + .5 - my) * (y + .5 - my)); if (d < 4.6) wp(x, y, [254.0001, 244.0001, 190.0001], clamp(5 - d, 0, 1)); else wp(x, y, [254.0001, 206.0001, 120.0001], .5 * M.exp(-(d - 4) / 5) * V.du); } }
  a = V.ni * (V.w[CLR] + V.w[WIN] * .9 + V.w[PAR] * .8 + V.w[HAI] * .5 + V.w[SNO] * .25); if (a > .02) for (y = 14; y < 32; y++) for (x = 20; x < MU; x++) { d = M.sqrt((x + .5 - 30) * (x + .5 - 30) + (y + .5 - 23) * (y + .5 - 23)); if (d < 4.2 && M.sqrt((x + .5 - 32.4) * (x + .5 - 32.4) + (y + .5 - 21.6) * (y + .5 - 21.6)) > 3.4) wp(x, y, [246.0001, 240.0001, 214.0001], a * clamp(4.6 - d, 0, 1)); else wp(x, y, [150.0001, 170.0001, 240.0001], .22 * a * M.exp(-d / 5)); }
  if (a > .02) for (x = 0; x < 22; x++) wp(5 + hsh(x * 3.3) * 46, hsh(x * 7.1) * 27, [230.0001, 234.0001, 254.0001], a * (.35 + .5 * hsh(x))); }
function clouds(S, V) { var a = ss(V.w[PAR], .05, .8), i, j, L, T, X, Y; if (a > .01) { T = tones(0, V); for (i = 0; i < 2; i++) { L = PCL[i]; X = M.floor((S.cx * .7 + i * 38) % 74) - 22 - M.floor((1 - a) * 74); Y = i ? 19 : 9; for (j = 0; j < L.length; j += 3) wp(X + L[j], Y + L[j + 1], T[L[j + 2]], 1); } } }
function land(S, V) {
  var x, y, m, c1 = mul3(mx3(mx3(K_8cc4d8, K_d88c98, V.du), K_5c80b8, V.ni), V.A), c2 = mul3(mx3(mx3(K_58bc84, K_6c9468, V.du), K_3c7c84, V.ni), V.A), sn = mx3(mul3(K_ffffff, V.A), V.s2, .3), s = sm(S.sn), gs = S.sl * .4 + S.hh * .25, wl = M.floor(sm(S.wl) * 5.4), wc = mx3(V.s1, V.s2, .4), rim = mx3(c2, V.B, .5), hz = V.hz * .8, k; c1 = mx3(mx3(c1, V.s2, .3), sn, M.max(s, gs)); c2 = mx3(c2, sn, M.max(s, gs)); 
  for (x = WX0; x < WX1; x++) for (y = 29; y < WY1; y++) { if (y >= HIL2[x]) { m = y === HIL2[x] ? mx3(c2, rim, .4 * V.bm) : c2; k = hz * .72; } else if (y >= HILL[x]) { m = c1; k = hz; } else continue; if (y >= WY1 - wl) { m = STK[((y * 9) % 40) * 256 + (x * 2 + M.floor(S.t * 7) & 255)] > .06 ? mx3(wc, [254.0001, 254.0001, 254.0001], .35) : wc; } else if (s > .02 && y > HIL2[x] + 1 && (x + y * 3) % 9 === 0) m = mx3(m, V.s1, .25); wp(x, y, k > .01 ? mx3(m, V.s2, k) : m, 1); }
  /* two far houses with lit windows in the dark hours */
  for (k = 0; k < 2; k++) { x = k ? 28 : 13; y = HIL2[x] - 1; m = mx3(mul3(k ? K_f4dcd0 : K_fff0d8, V.A), V.s2, .25 + hz * .7); wp(x, y, m, 1); wp(x + 1, y, m, 1); wp(x + 2, y, m, 1); m = mx3(mul3(K_e87868, V.A), sn, M.max(s, gs)); m = mx3(m, V.s2, .15 + hz * .7); wp(x, y - 1, m, 1); wp(x + 1, y - 1, m, 1); wp(x + 2, y - 1, m, 1); if (V.dk > .2) wp(x + 1, y, [254.0001, 220.0001, 120.0001], V.dk * (1 - hz * .5)); } }
function tree(S, V) {
  var i, y, x, u, c = [], s = sm(S.sn), gs = S.sl * .3 + S.hh * .2, w = S.wi, bn = w * (3.2 + 2 * M.sin(S.gu * 1.5)) + .4 * M.sin(S.t * .8), au = V.w[WIN], D = [['#2c8468', '#4cac74', '#94d880'], ['#3c5058', '#5c7860', '#e8a860'], ['#1c4c60', '#2c6c74', '#548c94']], tr = mul3(mx3(K_7c6078, K_4c4870, V.ni), V.A), fg = V.hz * .62, X;
  for (i = 0; i < 3; i++) { c.push(mul3(mx3(mx3(hx(D[0][i]), hx(D[1][i]), V.du * .85), hx(D[2][i]), V.ni), mx3(V.A, [254.0001, 254.0001, 254.0001], .3))); if (au > .01) c[i] = mx3(c[i], mul3(hx(['#e0784c', '#ffa850', '#ffdc78'][i]), V.A), M.min(1, au * 1.05)); if (fg > .01) c[i] = mx3(c[i], V.s2, fg); } if (fg > .01) tr = mx3(tr, V.s2, fg); c.push(mx3(mul3([254.0001, 254.0001, 254.0001], V.A), V.s2, .15 + fg * .6));
  for (y = 26; y < WY1; y++) { x = bn * (WY1 - y) * (WY1 - y) / 420; wp(47 + x, y, tr, 1); wp(48 + x, y, tr, 1); }
  for (i = 0; i < TREE.length; i += 3) { x = TREE[i]; y = TREE[i + 1]; u = (WY1 - y); X = bn * u * u / 420 + (w > .3 ? .8 * w * M.sin(S.gu * 2.6 + x * .35 + y * .3) * .8 : 0); if ((s > .02 || gs > .02) && TREE[i + 2] === 2 && SPK[y * W + x] < s * 1.2 + gs * .5) wp(x + X, y, c[3], 1); else wp(x + X, y, c[TREE[i + 2]], 1); } }
/* what falls outside, and what it does on the glass and the sill */
function falling(S, V) {
  var i, n, x, y, u, j, c = mx3(V.s2, [254.0001, 254.0001, 254.0001], .6), P = V.pr, sl = .12 + S.wi * .5, L;
  n = M.floor(P.r * (42 - 12 * V.w[STO])); L = 6; for (i = 0; i < n; i++) { u = (S.rr * (1.3 + .3 * hsh(i)) + hsh(i * 3.1)) % 1; y = u * 50 - 6; x = WX0 + ((i * 45.73 + 5.3 * M.floor(S.rr * (1.3 + .3 * hsh(i)) + hsh(i * 3.1))) % 74) - 24 + y * sl; for (j = 0; j < L; j++) wp(x - j * sl, y - j, c, .62 - j * .06); }
  n = M.floor(P.d * 44); for (i = 0; i < n; i++) { u = (S.rr * (1.7 + .3 * hsh(i)) + hsh(i * 3.1)) % 1; y = u * 56 - 9; x = WX0 + hsh(i * 5.7) * 49; for (j = 0; j < 8; j++) wp(x, y - j, c, .42); }
  if (P.d > .02) { for (i = 0; i < 2; i++) for (y = 0; y < WY1; y++) { u = STK[(((y * 4 - M.floor(S.t * 90)) & 255)) + (i * 9 + 3) * 256]; if (u > -.12 && y < WY1 * P.d * 1.4) { x = (i ? 34 : 7) + M.round(.7 * M.sin(y * .3 + S.t * 3)); wp(x, y, [226.0001, 232.0001, 254.0001], .8); if (u > .02) wp(x + 1, y, [190.0001, 200.0001, 244.0001], .8); } } }
  n = M.floor(P.h * 24); for (i = 0; i < n; i++) { u = (S.t * (1.05 + .3 * hsh(i)) + hsh(i * 3.1)) % 1; x = WX0 + hsh(i * 5.7) * 47; if (u < .62) y = u / .62 * 42 - 3; else { u = (u - .62) / .38; y = 39 - (7 + 5 * hsh(i * 9)) * 4 * u * (1 - u); x += (hsh(i * 4) - .5) * 12 * u; } wp(x, y, [254.0001, 254.0001, 254.0001], 1); wp(x + 1, y, [236.0001, 246.0001, 254.0001], 1); wp(x, y + 1, [200.0001, 222.0001, 244.0001], 1); wp(x + 1, y + 1, [170.0001, 200.0001, 232.0001], 1); }
  n = M.floor(P.s * 34); for (i = 0; i < n; i++) { u = (S.sf * (.1 + .06 * hsh(i)) + hsh(i * 3.1)) % 1; y = u * 46 - 3; x = WX0 + ((hsh(i * 5.7) * 50 + S.sf * .6 + 2 * M.sin(S.sf * .7 + i)) % 50); wp(x, y, [254.0001, 254.0001, 254.0001], .95); if (i % 3 === 0) { wp(x + 1, y, [254.0001, 254.0001, 254.0001], .95); wp(x, y + 1, [236.0001, 242.0001, 254.0001], .95); wp(x + 1, y + 1, [226.0001, 236.0001, 254.0001], .95); } }
  n = M.floor(P.l * 24); for (i = 0; i < n; i++) { u = (S.sf * (.5 + .2 * hsh(i)) + hsh(i * 3.1)) % 1; y = u * 48 - 4; x = WX0 + (hsh(i * 5.7) * 58 - 6 + y * .22); if (i % 2) for (j = 0; j < 3; j++) wp(x - j * .3, y - j, c, .5); else { wp(x, y, [240.0001, 240.0001, 248.0001], .9); wp(x + 1, y, [240.0001, 240.0001, 248.0001], .9); } } }
function panes(S, V) {
  var i, x, y, u, a, h, p, c, F = fb, n, wa = V.wet, big;
  /* fogged glass: white from the edges in, clear patches wander */
  if (V.hz > .01) { c = mx3(V.s2, [254.0001, 254.0001, 254.0001], .25 * (1 - V.ni)); for (y = 0; y < WY1; y++) for (x = WX0; x < WX1; x++) { p = y * W + x; if (REG[p] !== 1 || x > MU && S.ca > .3) continue; a = .62 - .42 * ss(FRO[p], 3, 11) + .5 * STK[(y < 40 ? y : 39) * 256 + (x + M.floor(S.t * 1.2) & 255)]; pt(p, c[0], c[1], c[2], clamp(a, 0, .85) * V.hz); } }
  if (V.pr.d > .02) { c = mx3(V.s2, [254.0001, 254.0001, 254.0001], .3); for (y = 0; y < WY1; y++) for (x = WX0; x < WX1; x++) { a = STK[(((y * 3 - M.floor(S.t * 46)) & 255)) + ((x * 1.4 | 0) % 40) * 256]; if (a > .07) wp(x, y, c, V.pr.d * (a > .16 ? .45 : .22)); } }
  /* running drops */
  n = M.floor(wa * 13 * (1 - V.w[STO])); for (i = 0; i < n; i++) { u = (S.t * (.1 + .11 * hsh(i * 2.3)) + hsh(i * 7.7)) % 1; x = WX0 + 1 + hsh(i * 4.1 + M.floor(S.t * (.1 + .11 * hsh(i * 2.3)) + hsh(i * 7.7)) * .61) * 45; y = u * 50 - 4; a = M.round(M.sin(u * 9 + i)); for (h = 1; h < 8; h++) wp(x + a, y - h, [236.0001, 244.0001, 254.0001], .3 - h * .03); wp(x + a, y, [254.0001, 254.0001, 254.0001], .85); wp(x + a, y + 1, [220.0001, 234.0001, 254.0001], .7); wp(x + a + 1, y, [220.0001, 234.0001, 254.0001], .55); }
  /* slush sliding down the glass, thick at the bottom */
  if (S.sl > .02) { c = mx3(mul3(K_f6fafc, mx3(V.A, [254.0001, 254.0001, 254.0001], .35)), V.s2, .12); for (x = WX0; x < WX1; x++) { h = sm(S.sl) * (5 + 5 * nt1(x * .3, 7) + 2 * nt1(x * .9 + 3, 2)); for (y = WY1 - 1; y > WY1 - 1 - h; y--) wp(x, y, c, y < WY1 - h + 1 ? 1 : .86); } n = M.floor(sm(S.sl) * 6); for (i = 0; i < n; i++) { u = (S.t * (.05 + .03 * hsh(i)) + hsh(i * 3.7)) % 1; x = WX0 + 1 + M.floor(hsh(i * 5.1) * 42); y = u * 44 - 6; big = 2 + i % 3; for (h = 0; h < 4; h++) for (a = 0; a < big + (h > 1 ? 1 : 0) - (h === 0 ? 1 : 0); a++) wp(x + a, y + h, c, 1); wp(x + 1, y - 1, c, .6); wp(x + 1, y - 2, c, .4); } }
  /* frost ferns, snow and hail lying against the pane */
  if (S.fr > .02) { h = sm(S.fr) * 7.6 - 1; for (y = 0; y < WY1; y++) for (x = WX0; x < WX1; x++) { p = y * W + x; if (REG[p] !== 1) continue; a = h - FRO[p]; if (a > 0) pt(p, 240, 247, 255, clamp(a * .5, .2, .85) * (.95 - .35 * V.ni)); } }
  c = mul3([254.0001, 254.0001, 254.0001], mx3(V.A, [254.0001, 254.0001, 254.0001], .25)); h = M.max(sm(S.sn) * 5, sm(S.hh) * 4.2); if (h > .3) for (x = WX0; x < WX1; x++) { a = h * (.65 + .55 * nt1(x * .22, 11)); for (y = 0; y < a; y++) wp(x, WY1 - 1 - y, y > a - 2 ? c : mx3(c, V.s1, S.hh > S.sn && (x * 3 + y * 5) % 13 < 1 ? .35 : .06), 1); }
  if (V.dy + V.ni > .1) { /* a slanting shine on the big pane */ a = .1 * (V.w[CLR] + V.w[WIN] + V.w[HAI] + V.w[PAR]) * (1 - .4 * V.ni); if (a > .01) for (y = 20; y < WY1; y++) for (i = 0; i < 5; i++) if (i !== 3) wp(36 - (y - 20) * .7 - i, y, [254.0001, 254.0001, 254.0001], a); } }
function frameAndSill(S, V) {
  var x, y, f = K_fff2f4, f2 = K_c8b4dc, a = S.ca * 1.15 + (S.ca > .05 ? V.w[STO] * .16 * M.sin(S.t * 2.6) + V.w[WIN] * .12 * M.sin(S.gu * 1.4) : 0), xf, dy, u; if (a < 0) a = 0;
  for (y = 0; y < WY1 + 2; y++) { lit(1, y, f2, .92, 1); lit(2, y, f, 1, 1); lit(3, y, f2, .9, 1); lit(52, y, f, 1, 1); lit(53, y, f2, .9, 1); if (y < WY1) { lit(MU, y, f, 1, 1); lit(MU + 1, y, f2, .92, 1); } }
  for (x = 1; x < 56; x++) { lit(x, WY1, f, 1.02, 1); lit(x, WY1 + 1, f, .95, 1); lit(x, WY1 + 2, f2, .9, 1); lit(x, WY1 + 3, f2, .72, 1); } lit(0, WY1 + 1, f, .95, 1); lit(0, WY1 + 2, f2, .9, 1);
  /* the narrow casement, hung on the right, swings into the room */
  xf = 51.5 - 11.5 * M.cos(a); dy = 4.5 * M.sin(a); for (y = 0; y < WY1 + dy; y++) { u = xf; bx(u, y, 1, 1, f, 1); if (a > .1) bx(u + 1, y, 1, 1, f2, .9); } for (x = M.round(xf); x < 52; x++) { u = (52 - x) / (52 - xf + Z0); bx(x, WY1 - 1 + dy * u, 1, 1, f, .98); if (a > .1) for (y = 0; y < WY1 - 2 + dy * u; y++) raw(x, y, [254.0001, 254.0001, 254.0001], .14); } }
/* a long curtain beside the window; the wind takes it */
function curtain(S, V) {
  var y, x, w = M.min(1.15, S.ca * (S.wi > .4 ? 1 : .12)) , c = [K_2c9ca4, K_48c0bc, K_84e0d0], xl, xr, u, n, b; for (y = 0; y < TB; y++) { b = w * (y / 44) * (y / 44) * (4.5 + 3 * M.sin(S.gu * 1.5 - y * .09)) + .4 * M.sin(S.t * .7 + y * .1); xl = 53.5 + b * .35; xr = 59.5 + b - (y > 26 && y < 31 ? 1 : 0) * (1 - M.min(1, w)); for (x = M.floor(xl); x <= xr; x++) { u = (x + .5 - xl) / (xr - xl); if (u < 0 || u > 1) continue; n = M.sin(u * 13 + w * M.sin(S.gu * 1.5 - y * .1) * 1.2); lit(x, y, c[n > .45 ? 2 : n > -.45 ? 1 : 0], 1, 1); } if (y > 27 && y < 30 && w < .3) for (x = 54; x < 59; x++) lit(x, y, BR.l, 1, 1); } }
/* ---- things on the table and the wall, for scale ---- */
var QUI = rows(['........33', '......3332', '.....3332.', '....3332..', '...3332...', '...332....', '..32......', '..2.......', '.2........', '.2........']);
function things(S, V) {
  var i, j, c, w = V.w[WIN] * .5 + V.w[STO] * .7, q, m, x, y, d, f = V.f, wh = K_fff8ec, ed = K_d0c4e0, snw = V.cold;
  /* books: three, lying on each other, no two alike */
  bx(5, 50, 17, 4, K_3c78c0); bx(5, 50, 17, 1, K_70a8e8); bx(20, 51, 2, 2, wh); bx(8, 50, 2, 4, BR.l);
  bx(7, 46, 14, 4, K_e05c70); bx(7, 46, 14, 1, K_ff94a0); bx(7, 47, 1, 2, wh); bx(16, 46, 1, 4, BR.h);
  bx(9, 43, 11, 3, K_48a890); bx(9, 43, 11, 1, K_88dcc0); bx(18, 44, 2, 1, wh);
  /* ink pot and quill */
  for (i = 0; i < QUI.length; i += 3) lit(28 + QUI[i] + (QUI[i + 1] < 5 ? w * 1.2 * M.sin(S.gu * 2.2) : 0), 38 + QUI[i + 1], QUI[i + 2] === 3 ? COP[2] : COP[0], 1, 1); bx(27, 48, 5, 1, K_8ca4e8); bx(26, 49, 7, 4, K_4860b8); bx(27, 50, 1, 2, K_b8ccff); bx(26, 53, 7, 1, K_38489c);
  /* a pile of drawings, the topmost corner lifts in the draught */
  bx(35, 51, 13, 3, ed); bx(36, 50, 12, 2, wh); bx(38, 51, 6, 1, K_a8a0cc); j = M.round(w * (2.2 + 2 * M.sin(S.gu * 1.9))); for (i = 0; i < j; i++) { bx(44 + i, 50 - i - 1, 3 - (i >> 1), 1, wh); } if (j > 0) bx(44, 50, 4, 1, ed);
  /* moon dial on the wall: the moon travels over a night-blue disc behind a gilded cloud */
  m = (f * 2 % 1) * 17 - 8.5; for (y = -8; y <= 8; y++) for (x = -8; x <= 8; x++) { d = M.sqrt(x * x + y * y); if (d > 8.4) continue; if (d > 6.4) c = x + y < -3 ? BR.h : x + y > 5 ? BR.d : BR.l; else { q = M.sqrt((x - m) * (x - m) + (y + 2.6 - m * m * .06) * (y + 2.6 - m * m * .06)); c = y > (x < -2 ? 4 : x < 3 ? 3 : 2) ? (y > 4 ? BR.m : BR.l) : q < 2.9 ? wh : x === -4 && y === -1 || x === 2 && y === -4 || x === 4 && y === 0 || x === -1 && y === 1 ? BR.h : hx8; } lit(113 + x, 20 + y, c, 1, d > 7.9 ? .6 : 1); }
  if (snw > .02) { for (x = 9; x < 20; x++) if (hsh(x * 3) < snw) lit(x, 43, wh, 1.1, .9); for (x = 107; x < 120; x++) if (hsh(x * 5) < snw) lit(x, 20 - M.sqrt(M.max(0, 71 - (x - 113) * (x - 113))) + .5, wh, 1.15, .9); } }
var hx8 = hx('#4058b0'), hx9 = hx('#5878d0');
/* ---- the case with its wheels ---- */
var PAN = hx('#4878c8'), PAN2 = hx('#3c64b4'), PAN3 = hx('#6c9ce4');
function drawWheel(g, rot, c, V) { var a = g.a, i, d, u, t, k, n = g.n, R = g.R, p, x, q, al; for (i = 0; i < a.length; i += 4) { p = a[i]; d = a[i + 1]; t = a[i + 3]; al = 1;
    if (d > R - .9) { u = (a[i + 2] - rot) * n; u -= M.floor(u); q = (.3 - M.abs(u - .5)) * TAU * R / n + .5 - (d - R) * .25; if (q <= 0) continue; al = M.min(1, q) * M.min(1, R + 1.9 - d); if (al <= 0) continue; k = t > .3 ? 3 : t < -.4 ? 0 : 1; }
    else if (d > R - 3) k = t > .15 ? 3 : t < -.4 ? 1 : 2; else if (d < g.hub) k = 0;
    else if (g.sp) { u = (a[i + 2] - rot) * g.sp; u -= M.floor(u); q = M.abs(u - .5) / g.sp * TAU * d; if (q > 1.6) continue; al = M.min(1, 1.6 - q + .2); k = 2; } else k = 1;
    x = p % W; lit(x, (p - x) / W, c[k], 1, al); } }
var GOLD = [BR.d, BR.m, BR.l, BR.h], COP = [hx('#a84858'), hx('#e07868'), hx('#ff9c80'), hx('#ffc8a8')], SIL = [hx('#7080b0'), hx('#a0b0d8'), hx('#c8d8f4'), hx('#f4f8ff')];
function panel() { var x, y, c; for (y = CT; y < 64; y++) for (x = 50; x < 123; x++) { if ((y === CT || y === 63) && (x < 51 || x > 121)) continue; c = y === CT ? BR.h : y === CT + 1 ? BR.l : y === CT + 2 ? BR.d : y > 61 ? (y === 62 ? BR.l : BR.d) : x < 52 ? (x === 50 ? BR.h : BR.m) : x > 120 ? (x === 121 ? BR.m : BR.d) : y === CT + 3 ? PAN2 : y > 58 ? PAN2 : (x + y * 2) % 23 < 2 ? PAN3 : PAN; lit(x, y, c, 1, 1); } }
/* soft shade of a wheel on the blue */
function under(g) { var x, y, d, gx = g.x + 1, gy = g.y + 1; for (y = M.floor(g.y - g.R); y < g.y + g.R + 2; y++) for (x = M.floor(g.x - g.R); x < g.x + g.R + 3; x++) { d = M.sqrt((x - gx) * (x - gx) + (y - gy) * (y - gy)); if (y < 62 && y > CT + 2 && d < g.R + .8 && d > g.R - 3) lit(x, y, PAN2, .74, .8); } }
/* the mainspring in its barrel: slack turns lie at the wall; wound, they close round the arbor */
function spring(g, rot, f) { var x, y, d, u, a, q, c, sp = f < .6 ? .45 + f / .6 * .55 : f < .68 ? 1 - sm((f - .6) / .08) : (f - .68) / .32 * .45, r0 = 1.4 + 2 * sp, r1 = 3.9 + 1.7 * sp; for (y = -6; y <= 6; y++) for (x = -6; x <= 6; x++) { d = M.sqrt(x * x + y * y); if (d > 5.6 || d < 1.4) continue; u = M.atan2(y, x) / TAU + rot; q = d / 2.8 - u; q -= M.floor(q); lit(g.x + x, g.y + y, PAN2, .86, 1); q = clamp(1.2 - M.abs(q - .5) * 2.8, 0, 1) * clamp(d - r0 + .5, 0, 1) * clamp(r1 - d + .5, 0, 1); if (q > 0) lit(g.x + x, g.y + y, SIL[3], 1, q); } bx(g.x - 1, g.y - 1, 2, 2, BR.h); }
/* crank on the silver wheel: its red knob goes round with it */
function crank(g, rot) { var u = rot * TAU, x = g.x + 5.6 * M.cos(u), y = g.y + 5.6 * M.sin(u); rod(g.x, g.y, x, y, 2.1, 1.7, BR.l, 1.05); disc3(g.x, g.y, 1.4, BR.h, 1); disc3(x, y, 1.9, KNOB, 1.05); }
var KNOB = hx('#ff5868');
/* escapement: the anchor rocks once a second and lets the wheel go tooth by tooth */
function escape(S) { var x, y, i, d, a, c, tk = S.tk - M.floor(S.tk), an = (M.floor(S.tk) % 2 ? 1 : -1) * (1 - 2 * sm(tk * 4)) * .26, u = (M.floor(S.tk) + sm(tk * 4)) / 24;
  for (y = -7; y <= 7; y++) for (x = -7; x <= 7; x++) { d = M.sqrt(x * x + y * y); if (d > 5.6) continue; a = (M.atan2(y, x) / TAU - u) * 12; a -= M.floor(a); if (d > 3.7) { if (a > (5.7 - d) * .42) continue; c = COP[3]; } else c = d > 2.5 ? COP[2] : d < 1.3 ? BR.h : COP[1]; lit(114 + x, 55 + y, c, 1, 1); }
  for (i = -1; i < 2; i += 2) { a = an + i * .95; rod(114.6, 47.2, 114.6 + 5.8 * M.sin(a), 47.8 + 3.9 * M.cos(a), 1.8, 1.4, SIL[2], 1.05); rod(114.6 + 5.8 * M.sin(a), 47.8 + 3.9 * M.cos(a), 114.6 + 5.2 * M.sin(a), 47.8 + 6 * M.cos(a), 1.4, 1.2, SIL[3], 1); } disc3(114.6, 47.2, 1.5, BR.h, 1.05); }
function rime(co) { for (var x = 51; x < 122; x++) { var n = nt1(x * .5, 3); if (n < co * 1.1) lit(x, CT, WH3, 1.15, .95); if (n < co * .55) lit(x, CT + 1, WH3, 1.05, .8); if (hsh(x * 7) < co * .4) lit(x, 62, WH3, 1, .8); } }
function kase(S, V) { var i, r0 = S.ph * 4.8, r1 = mesh(G[0], r0, G[1]), r2 = mesh(G[1], r1, G[2]), r3 = mesh(G[0], r0, G[3]); panel(); for (i = 0; i < 4; i++) under(G[i]);
  drawWheel(G[1], r1, COP, V); drawWheel(G[2], r2, GOLD, V); drawWheel(G[0], r0, GOLD, V); drawWheel(G[3], r3, SIL, V); spring(G[2], r2, V.f); crank(G[3], r3); escape(S); if (V.cold > .02) rime(V.cold); }
/* crown wheel, column, bell and governor on top of the case */
function topside(S, V) {
  var x, y, i, d, u, c, a, r, k, an, wt = [254.0001, 254.0001, 254.0001];
  for (x = -12; x <= 12; x++) { u = M.sqrt(1 - x * x / 156); d = M.asin(x / 12.6) / TAU * 40 - S.ph * 24; d -= M.floor(d); for (y = M.round(-2 * u); y <= M.round(1.4 * u); y++) lit(LX + x, 40 + y, y < 0 ? BR.m : BR.l, 1, 1); y = M.round(1.4 * u) + 1; lit(LX + x, 40 + y, d < .5 ? BR.h : BR.d, 1, 1); lit(LX + x, 40 + y + 1, d < .5 ? BR.m : BR.d, d < .5 ? 1 : .8, 1); }
  /* bell with its hammer; it strikes when the planets stand in line */
  an = V.chi; k = an > 0 ? M.sin(S.t * 15) * .5 * an : 0; for (y = 0; y < 6; y++) { r = [1.6, 2.6, 3.2, 3.5, 3.8, 4.8][y]; for (x = -5; x < 5; x++) if (M.abs(x + .5) < r) lit(59 + x + k, 36 + y, x < -1 ? COP[3] : x < 2 ? COP[2] : COP[1], y === 5 ? .9 : 1.05, 1); } lit(58, 35, BR.h, 1, 1); lit(59, 35, BR.m, 1, 1); lit(58, 42, BR.d, 1, 1); lit(59, 42, BR.d, 1, 1); a = 0; for (i = 0; i < 3; i++) { d = (V.f - i * .022 + 1.012) % 1; if (d < .024) a = M.max(a, d < .012 ? sm(d / .012) : 1 - sm((d - .012) / .012)); } a = .75 - a * 1.0; rod(67, 43, 67 + 7.5 * M.sin(a) - 1, 43 - 7.5 * M.cos(a), 1.3, 1.3, BR.l, 1); disc3(67 + 7.5 * M.sin(a) - 1, 43 - 7.5 * M.cos(a), 1.7, BR.h, 1); }
function governor(S, V) {
  var X = 99.5, a = .42 + .42 * S.pc * (1 + .12 * M.sin(S.gu)) , i, u, x, z, y, sl, hy = 29; if (a > 1.2) a = 1.2; if (a < .5) a = .5; sl = hy + 14.5 * M.cos(a); bx(X - 3.5, 42, 7, 1, BR.m); bx(X - 2.5, 41, 5, 1, BR.l);
  for (i = 0; i < 2; i++) { u = S.gv * TAU * .5 + i * M.PI; z = M.sin(u); if (z > 0) continue; x = 10.5 * M.sin(a) * M.cos(u); y = hy + 10.5 * M.cos(a) + z * 1.2; rod(X, hy, X + x, y, 1, 1, BR.m, .95); rod(X + x * .7, y - (y - hy) * .3, X, sl, .8, .8, BR.m, .9); disc3(X + x, y, 2.1, K_f06070, .88); }
  bx(X - 1, hy - 2, 2, 14, BR.l); bx(X - 2, hy - 1, 4, 2, BR.h); bx(X - 2, sl - 1, 4, 2, BR.h); bx(X - .5, hy - 4, 1, 2, BR.h);
  for (i = 0; i < 2; i++) { u = S.gv * TAU * .5 + i * M.PI; z = M.sin(u); if (z <= 0) continue; x = 10.5 * M.sin(a) * M.cos(u); y = hy + 10.5 * M.cos(a) + z * 1.2; rod(X, hy, X + x, y, 1.1, 1.1, BR.h, 1); rod(X + x * .7, y - (y - hy) * .3, X, sl, .9, .9, BR.l, 1); disc3(X + x, y, 2.5, K_ff7080, 1.08); } }
function column(S, V) { var i, y, h; for (y = 28; y < 40; y++) { lit(LX - 1, y, BR.h, 1, 1); lit(LX, y, BR.l, 1, 1); lit(LX + 1, y, BR.d, 1.1, 1); } for (i = 0; i < 4; i++) { h = M.round(PYL + PLA[i][3]) - 1; bx(LX - 2 - (i > 1 ? 1 : 0), h, 5 + (i > 1 ? 2 : 0), 2, i % 2 ? COP[2] : BR.h); } }
/* ---- the lamp ---- */
var RAY = (function () { var o = [], x, y, d, a, u, l; for (y = -13; y <= 13; y++) for (x = -13; x <= 13; x++) { d = M.sqrt(x * x + y * y); if (d < 7.6 || d > 13.4) continue; a = (M.atan2(y, x) / TAU + 1) * 12; u = M.abs(a - M.round(a)) / 12 * TAU * d; l = M.round(a) % 2 ? 11 : 13.2; if (d < 9.2 || d < l && u < (l - d) * .4 + .5) o.push(x, y, x + y < 0 ? 1 : 0); } return new Int8Array(o); })();
function lamp(S, V) {
  var i, x, y, d, k = V.lp * (.4 * V.dy + .85 * V.du + 1 * V.ni), c, F = fb, p, q, g, r = 27, e, l = clamp(V.lp, 0, 1.2), c0 = mx3([254.0001, 196.0001, 80.0001], [254.0001, 226.0001, 130.0001], l), c1 = mx3([240.0001, 150.0001, 60.0001], [254.0001, 176.0001, 70.0001], l), c2 = [254.0001, 250.0001, 220.0001];
  for (i = 0; i < RAY.length; i += 3) lit(LX + RAY[i], LY + RAY[i + 1], RAY[i + 2] ? BR.h : BR.m, 1, 1);
  for (y = -8; y <= 8; y++) for (x = -8; x <= 8; x++) { d = M.sqrt(x * x + y * y); e = 7.9 - d; if (e <= 0) continue; g = M.sqrt((x + 1.5) * (x + 1.5) + (y + 1.5) * (y + 1.5)); c = g < 3.4 ? c2 : g < 5.6 ? c0 : mx3(c0, c1, clamp((g - 5.6) / 2, 0, 1)); raw(LX + x, LY + y, c, e > 1 ? 1 : e); }
  bx(LX - 2, 28, 5, 1, BR.l); bx(LX - 1, 6, 3, 1, BR.h);
  for (y = M.max(0, LY - r); y < LY + r; y++) for (x = LX - r; x <= LX + r; x++) { p = y * W + x; d = DST[p]; if (d > r) continue; e = 1 - d / r; e = e * e * k * .42; q = p * 3; F[q] = M.min(255, F[q] + 255 * e); F[q + 1] = M.min(255, F[q + 1] + 190 * e); F[q + 2] = M.min(255, F[q + 2] + 96 * e); } }
/* ---- a planet: enamel, lit by the lamp on the side that faces it ---- */
function planet(i, S, V) {
  var P = S.P[i], r = P.r, x, y, nx, ny, n, e, d, dl, dw, k = V.lp * (.62 * V.dy + .95 * V.du + 1.12 * V.ni), Lx = -P.X, Ly = i > 3 ? 0 : -5, Lz = -P.z, l = M.sqrt(Lx * Lx + Ly * Ly + Lz * Lz), A = V.A, Lc = V.lc, B = V.B, wb = V.bm * (.5 * V.dy + .5 * V.du + .3 * V.ni), am, c, u, v, E = i < 4 ? ENA[i] : null, r9, g9, b9, hz, sp, mx = 0, my = 0, mz = 0, Q, ecl = i === 2, t, h, rot = S.ph * [14, 11, 9, 6, 3][i], co = V.cold, fl = S.fl * 40, rg = i === 3 ? r * 1.68 : 0; Lx /= l; Ly /= l; Lz /= l;
  if (ecl) { Q = S.P[4]; mx = Q.X - P.X; my = (Q.z - P.z) * -.1 - 1; mz = Q.z - P.z; ecl = mx * Lx + my * Ly + mz * Lz > 0; }
  hz = V.hz * clamp(.42 - P.z / 90, 0, .86);
  if (rg) ring(P, r, rg, V, 0, k, hz);
  for (y = M.floor(P.y - r - .5); y <= P.y + r + .5; y++) for (x = M.floor(P.x - r - .5); x <= P.x + r + .5; x++) { nx = (x + .5 - P.x) / r; ny = (y + .5 - P.y) / r; d = M.sqrt(nx * nx + ny * ny); e = (1 - d) * r + .5; if (e <= 0) continue; if (d > .99) { nx *= .99 / d; ny *= .99 / d; d = .99; } n = M.sqrt(1 - d * d);
    dl = clamp((nx * Lx + ny * Ly + n * Lz) * 1.5 + .16, 0, 1); dl = dl * (1.4 - .4 * dl); dw = clamp(.45 - nx * .5 - ny * .45 + n * .2, 0, 1);
    if (i === 3) { v = ny + nx * .22; u = v + .05 * M.sin(M.atan2(nx, n) * 3 + rot * TAU); c = u < -.62 ? E[2] : u < -.3 ? E[0] : u < -.08 ? E[1] : u < .2 ? E[2] : u < .42 ? E[0] : u < .68 ? E[1] : E[0]; if (v > .02 && v < .2) dl *= .55; }
    else if (i === 2) { u = M.atan2(nx, n) / TAU + rot; u -= M.floor(u); v = ny; c = M.abs(v) > .84 ? E[2] : nz(u * 7 + (u > .93 ? 0 : 0), v * 2.2 + 11) > .54 ? E[1] : E[0]; if (ecl) { u = nx * r / P.p - mx; v = ny * r / P.p - my; h = n * r / P.p - mz; t = -(u * Lx + v * Ly + h * Lz); u += Lx * t; v += Ly * t; h += Lz * t; t = M.sqrt(u * u + v * v + h * h); if (t < 2.5) dl *= clamp((t - 1.5), .08, 1); } }
    else if (i === 1) { u = ny * 2.6 + M.sin(M.atan2(nx, n) * 2 + rot * TAU) * .7; c = u > .7 ? E[1] : u > -.25 ? E[0] : u > -1.1 ? E[2] : E[0]; } else if (i === 0) { u = M.sin(M.atan2(nx, n) * 2 + rot * TAU) + ny * 1.3; c = ny < -.6 ? E[2] : u > .5 ? E[1] : E[0]; } else c = MOC;
    if (co > .02 && ny < -.42 + .22 * M.sin(nx * 7 + i) - (1 - co) * .7) c = WH3;
    am = .66 + .3 * dw; t = LM[(y < 0 ? 0 : y > 45 ? 45 : y) * W + (x < 0 ? 0 : x > 127 ? 127 : x)] * .12 * k;
    r9 = (A[0] * am + B[0] * dw * wb * .42 + Lc[0] * (dl * k + t) + fl) / 255 * c[0]; g9 = (A[1] * am + B[1] * dw * wb * .42 + Lc[1] * (dl * k + t) + fl) / 255 * c[1]; b9 = (A[2] * am + B[2] * dw * wb * .42 + Lc[2] * 1.15 * (dl * k + t) + fl) / 255 * c[2];
    sp = r > 2.4 ? clamp(1.5 - M.sqrt((nx + .4) * (nx + .4) + (ny + .46) * (ny + .46)) * r * .85, 0, 1) * (.3 + .7 * M.min(1, V.bm)) * (.7 * V.dy + .4 * V.du + .22 * V.ni) : 0; r9 += (255 - r9) * sp; g9 += (255 - g9) * sp; b9 += (255 - b9) * sp;
    if (hz > .01) { r9 += (V.hc[0] - r9) * hz; g9 += (V.hc[1] - g9) * hz; b9 += (V.hc[2] - b9) * hz; }
    raw(x, y, [M.min(254.9999, r9), M.min(254.9999, g9), M.min(254.9999, b9)], e > 1 ? 1 : e); }
  if (rg) ring(P, r, rg, V, 1, k, hz);
  if (i < 4 && i !== 3) { lit(P.x, P.y - r - .8, BR.h, 1.1, 1 - hz); } }
var MOC = hx('#f4ecdc'), WH3 = hx('#fbfdff'), RN0 = hx('#ffe49c'), RN1 = hx('#e8a860');
function ring(P, r, R, V, front, k, hz) { var x, y, u, v, d, c, j, w = R * .3, x0 = P.x, y0 = P.y, tl = .22, b, f, e; k *= .42; for (y = M.floor(y0 - w - R * tl - 1); y <= y0 + w + R * tl + 1; y++) for (x = M.floor(x0 - R - 1); x <= x0 + R + 1; x++) { u = x + .5 - x0; v = y + .5 - y0 + u * tl; if (front ? v < 0 : v >= 0) continue; d = M.sqrt(u * u + v * v / .09); if (d > R + .6 || d < r * 1.2) continue; e = clamp((R - d) * .8 + .8, 0, 1); f = (d - r * 1.2) / (R - r * 1.2); c = f < .34 ? RN1 : f < .46 ? null : RN0; if (!c) continue; b = V.A; j = [M.min(254.9999, (b[0] + k * 255 + V.S.fl * 36) * c[0] / 255), M.min(254.9999, (b[1] + k * 206 + V.S.fl * 36) * c[1] / 255), M.min(254.9999, (b[2] + k * 130 + V.S.fl * 36) * c[2] / 255)]; if (hz > .01) j = mx3(j, V.hc, hz); raw(x, y, j, e); } }
function arm(i, S, V) { var P = S.P[i], j, x0, y0, p0, n = 12, hz, near, q = P.r, c; armAt(S, i, 0); x0 = AX; y0 = AY; p0 = AP; for (j = 1; j <= n; j++) { armAt(S, i, j / n); hz = V.hz * clamp(.35 - P.z * j / n / 90, 0, .8); c = hz > .02 ? mx3(BR.m, WH3, hz * .7) : BR.m; rod(x0, y0, AX, AY, 2.1 * p0, 2.1 * AP, c, .98); if (P.z > -20) rod(x0, y0 - .5, AX, AY - .5, .9 * p0, .9 * AP, BR.h, 1.08); x0 = AX; y0 = AY; p0 = AP; } 
  if (i === 2) { y0 = P.y + q + .9; for (j = -5; j <= 5; j++) { x0 = M.sqrt(1 - j * j / 30) * 1.3; lit(P.x + j, y0 - x0 * .5, BR.l, 1, 1); lit(P.x + j, y0 + x0 * .5, (j + M.floor(S.ph * 90) & 1) ? BR.h : BR.d, 1, 1); } P = S.P[4]; x0 = S.P[2].x; rod(x0 + (P.x - x0) * .5, y0 + (P.z - S.P[2].z) * .05, P.x, y0 + (P.z - S.P[2].z) * .12, 1, 1, BR.l, 1); rod(P.x, y0 + (P.z - S.P[2].z) * .12, P.x, P.y + 1, .9, .9, BR.l, 1); } }
/* ---- the comet on its long wire ---- */
function comet(S, V, back) {
  var u = (V.f - .3) / .22, i, X, Z, p, x, y, a, dx, dy, d, k, j, c = [K_e8fcff, K_90d8ff, K_58a0f0], w, tx, ty, l; if (u <= 0 || u >= 1) return; i = M.floor(u * 199); a = u * 199 - i; X = COM[i * 2] + (COM[i * 2 + 2] - COM[i * 2]) * a; Z = COM[i * 2 + 1] + (COM[i * 2 + 3] - COM[i * 2 + 1]) * a; if ((Z < 0) !== back) return; X = -X * -1; p = 1 / (1 - clamp(Z, -90, 70) / DP); x = LX + X * p; y = 15 - X * .17 + Z * .2 * p; if (x > 150) return;
  for (j = 0, dx = LX, dy = 7; j < 12; j++) { w = (j + 1) / 12; tx = LX + (x - LX) * w; ty = 7 + (y - 7) * w - 9 * w * (1 - w); rod(dx, dy, tx, ty, .75, .75, BR.l, 1.1); dx = tx; dy = ty; }
  dx = x - LX; dy = y - LY; d = M.sqrt(dx * dx + dy * dy) + Z0; dx /= d; dy /= d; l = clamp(300 / d, 8, 13) * p; for (j = -1; j < 2; j++) { w = l * (j ? .72 : 1); for (i = 0; i < 6; i++) { a = i / 6; k = (i + 1) / 6; tx = j * (.8 + 1.7 * a); ty = j * (.8 + 1.7 * k); rod(x + dx * w * a - dy * tx, y + dy * w * a + dx * tx, x + dx * w * k - dy * ty, y + dy * w * k + dx * ty, 2.2 * (1 - a) + .5, 2.2 * (1 - k) + .5, a < .4 ? c[1] : j ? c[2] : BR.h, 1.15); } } disc3(x, y, 2.6 * p, c[0], 1.15); }
/* ---- mist in the room, cut by the shadows of the planets ---- */
var CON2 = new Float32Array(256);
function mist(S, V) {
  var x, y, p, q, a, i, P, d, w, k = V.hz, c, L, F = fb, n, t = S.t, dd; if (k < .01) return; CON2.fill(1); for (i = 0; i < 4; i++) { P = S.P[i]; if (P.z > 25) continue; dd = M.sqrt((P.x - LX) * (P.x - LX) + (P.y - LY) * (P.y - LY)); a = M.atan2(P.y - LY, P.x - LX) / TAU * 256; w = M.min(26, M.asin(M.min(.95, P.r / dd)) / TAU * 256); for (x = M.floor(a - w - 2); x <= a + w + 2; x++) CON2[x & 255] = M.min(CON2[x & 255], 1 - .75 * clamp((w + 1 - M.abs(x - a)) * .6, 0, 1)); }
  c = V.hc; L = V.lp * (.3 * V.dy + .5 * V.du + .62 * V.ni);
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) { p = y * W + x; if (REG[p] === 1) continue; q = p * 3; n = STK[(y % 40) * 256 + (x + M.floor(t * 2.2) & 255)]; a = k * clamp((y < TB ? .1 + .3 * sm((y - 14) / 32) : .5 - .12 * (y - TB) / 18) + n * 1.1 - (x > 50 && y > CT + 2 && x < 122 ? .2 : 0), 0, .7); F[q] += (c[0] - F[q]) * a; F[q + 1] += (c[1] - F[q + 1]) * a; F[q + 2] += (c[2] - F[q + 2]) * a; d = DST[p]; if (d > 9 && d < 66) { a = k * L * M.exp(-(d - 9) / 21) * (.25 + .75 * CON2[M.floor(ANG[p] / TAU * 256) & 255]) * .8; F[q] = M.min(255, F[q] + 200 * a); F[q + 1] = M.min(255, F[q + 1] + 150 * a); F[q + 2] = M.min(255, F[q + 2] + 84 * a); } } }
/* ---- papers and leaves in the draught, hailstones on the table, cold drops from the brass ---- */
function loose(S, V) {
  var i, z, u, x, y, q, c = K_fffaf0, c2 = K_8c98d8, lf = [K_ffa040, K_ffd850, K_f06858], n, h; for (i = 0; i < S.sh.length; i++) { z = S.sh[i]; if (z.u <= 0) continue; u = z.u; n = z.n; q = M.sin(u * 21 + n); if (i % 3 === 0) { x = 38 + u * 98; h = 16 + 22 * hsh(n * 1.3); y = 49 - h * sm(u * 2.6) + 5 * M.sin(u * 8 + n) * sm(u * 3); if (q > .35) { bx(x, y, 6, 4, c); bx(x + 1, y + 1, 4, 1, c2); bx(x, y + 4, 5, 1, c2); } else if (q > -.35) { bx(x, y + 1, 6, 2, c); bx(x + 1, y + 3, 5, 1, c2); } else { bx(x + 1, y, 4, 4, c2); bx(x + 2, y - 1, 4, 2, c); } } else { x = 45 + u * 90; y = 14 + 16 * hsh(n * 2.1) + 5 * M.sin(u * 9 + n) + u * 8 * (hsh(n) - .3); if (q > 0) { bx(x, y, 3, 1, lf[i % 3]); bx(x + 1, y + 1, 2, 1, lf[i % 3], .85); } else { bx(x, y, 2, 2, lf[i % 3]); bx(x + 1, y + 2, 1, 1, lf[i % 3], .8); } } }
  n = sm(S.hh); if (n > .02) for (i = 0; i < 9; i++) if (i < n * 9) { x = 6 + (i * 17 % 42); y = 54 + (i * 5 % 8); bx(x, y, 2, 1, WH3, 1.2); bx(x, y + 1, 2, 1, SIL[2], 1); }
  for (i = 0; i < S.ba.length; i++) { z = S.ba[i]; if (z.u <= 0) continue; u = z.u; n = z.n; h = 50 + 5 * hsh(n * 2.3); x = 46 - u * (6 + 26 * hsh(n * 1.9)) ; if (u < .22) y = 24 + (h - 24) * u * u / .0484; else if (u < .5) { q = (u - .22) / .28; y = h - 13 * 4 * q * (1 - q) + q; } else if (u < .7) { q = (u - .5) / .2; y = h + 1 - 5 * 4 * q * (1 - q) + q * 2; } else { q = (u - .7) / .3; y = h + 3 + q * 12; } bx(x, y, 2, 2, WH3, 1.15); lit(x + 1, y + 1, SIL[1], 1.1, 1); }
  for (i = 0; i < S.dr.length; i++) { z = S.dr[i]; if (z.y > 70) continue; lit(z.x, z.y, WH3, 1.2, 1); lit(z.x, z.y - 1, SIL[2], 1.1, .8); if (z.y > 55) { lit(z.x - 2, z.y - 1, WH3, 1, .7); lit(z.x + 2, z.y - 1, WH3, 1, .7); } } }
function machine(S, V) { var o = [0, 1, 2, 3, 4], i, j; kase(S, V); topside(S, V); if (S.P[3].z < 0 || 1) governor(S, V); o.sort(function (a, b) { return S.P[a].z - S.P[b].z; }); comet(S, V, true); for (i = 0; i < 5; i++) { j = o[i]; if (S.P[j].z >= 0) break; if (j < 4) arm(j, S, V); planet(j, S, V); } column(S, V); lamp(S, V); for (; i < 5; i++) { j = o[i]; if (j < 4) arm(j, S, V); planet(j, S, V); } comet(S, V, false); }
W3.add({ id: 'orrery', name: 'Orrery', how: 'A great brass planetarium turns in an empty study: round a glowing glass sun sweep a ringed giant, a blue planet with its moon and two small ones, big and near in front, small and far behind, each with its true phase and its shadow on wall and table. Wheels, crank, mainspring, governor and escapement drive it; the planets fall into line and a bell strikes, a comet on its wire swings through. The tall window lets in the hour and the weather, and brass, light and papers answer',
  ev: [],
  draw: function (c, o) {
    wk(c, o); var S = c.st.orrery, V, now = o.page ? PG.indexOf(o.page) : o.wx === 'rain' ? RAI : o.wx === 'snow' ? SNO : o.wx === 'storm' ? STO : o.wx === 'cloudy' ? CLO : o.wind > 20 ? WIN : CLR, ph = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0, dt = M.min(.1, c.dt || 0); if (now < 0) now = CLR; if (!S) S = c.st.orrery = mk(now, ph);
    step(S, now, ph, dt); V = frame(S); place(S, V); shadows(S, V); room(S, V); chart(S, V); skyfill(S, V); bodies(S, V); clouds(S, V); if (S.sfr.on) { var msk = []; for (var i9 = 0; i9 < 8192; i9++) msk[i9] = REG[i9] === 1 ? 1 : 0; if (S.sfr.on) STORMF.draw(S.sfr, fb, 128, 64, [V.dy, V.du, V.ni], [V.s0, V.s1, V.s2], null, msk); } land(S, V); tree(S, V); falling(S, V); panes(S, V); frameAndSill(S, V); curtain(S, V); things(S, V); machine(S, V); mist(S, V); loose(S, V);
  } });
