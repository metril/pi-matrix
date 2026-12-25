/* Lamp Room: we stand in the glass lantern at the top of a lighthouse, eye to eye with its great lens. Nobody is there; the clockwork, the light, the sea and the weather on the glass do everything.
   The room is one round drawn in true perspective: a ten-sided glass wall of radius 1, the lens on its middle, the eye 1.6 away from the middle with its horizon at y 27. Everything on floor, wall and ceiling knows its angle
   round the lens, so bars of light run over it as the lens turns. Outside: headland with fog-horn house (left), reef (middle), harbour town across the bay (right), ships between them.
   clear     swells break on the reef, bright bars walk over the floor | copper sea, lamp just lit | moon path, beams over the sea
   partly    cloud shadows over sea and room   windy  whitecaps, spray thrown to the glass, the bell swings   cloudy  flat grey sea, steamers
   fog       solid bars of light turn in white, the horn puffs steam   rain  beads and runs   downpour  sheets of water down the panes
   hail      stones hop on gallery and rail    sleet  slush slides down the glass    snow  drifts in the corners of the panes, white coast
   lightning one far thundercloud over a still sea    storm  seas burst over the headland and up to the glass */
var CX = 84, HZ = 27, F = 124, DD = 1.6, SECT = PI / 5, KS = 30, KB_ = 48, KH = -52;
function hs(n) { n = M.sin(n * 127.1 + 311.7) * 43758.5453; return n - M.floor(n); }
function n1(x, s) { var i = M.floor(x), f = x - i; f = f * f * (3 - 2 * f); return hs(i + s * 131) * (1 - f) + hs(i + 1 + s * 131) * f; }
function sm(q) { q = q < 0 ? 0 : q > 1 ? 1 : q; return q * q * (3 - 2 * q); }
function mx(a, b, t) { if (typeof a === 'string') a = C(a); if (typeof b === 'string') b = C(b); return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
function poly(p, x) { for (var i = 1; i < p.length; i++) if (x <= p[i][0]) return p[i - 1][1] + (p[i][1] - p[i - 1][1]) * (x - p[i - 1][0]) / (p[i][0] - p[i - 1][0]); return p[p.length - 1][1]; }
function wr(v, n) { return ((v % n) + n) % n; }
function add(p, c, a) { var v = fb[p] + c[0] * a; fb[p] = v > 255 ? 255 : v; v = fb[p + 1] + c[1] * a; fb[p + 1] = v > 255 ? 255 : v; v = fb[p + 2] + c[2] * a; fb[p + 2] = v > 255 ? 255 : v; }

/* s sky top, middle, horizon by day, dusk, night; q sea; r the room's light; l lamp; w wind; z haze; u sun; m moon */
var SC = {
  clear: { s: ['3498ec 7cccf4 e0f6f4', '2c5c88 d08c70 ffc070', '101c58 2c4a9c 7c9cdc'], q: '1c94c8 b8705c 24489c', r: 'ffffff dcb0a0 7c8cc8', l: [0, .75, 1], w: .12, z: .03, u: 1, m: 1 },
  partly: { s: ['4ca4e8 94d0f0 ecf6f0', '5c5c9c c890a8 ffd89c', '143460 2c6090 7cb4c8'], q: '3494b4 7c6c94 205478', r: 'f8faf8 d0acb0 6c94b4', l: [0, .8, 1], w: .28, z: .03, u: .95, m: .9 },
  windy: { s: ['1c80e0 50b4f0 c8f0fc', '2c6c7c a8b880 ffe470', '0c3c5c 1c6c88 6cc4c8'], q: '0c78b0 488484 145c78', r: 'f4fcff ccbc94 6ca0b0', l: [0, .8, 1], w: 1, z: 0, u: 1, m: 1 },
  cloudy: { s: ['a4b4c4 c4d0d8 e8ece8', '686c90 a898ac f0c0ac', '303c5c 566484 98a4b8'], q: '7ca4b0 7c7c98 445878', r: 'd8dee0 b8a8b4 7c86a4', l: [0, .85, 1], w: .1, z: .06, u: 0, m: 0 },
  fog: { s: ['c4d0d6 d4dee0 e8eeec', 'c49c94 dcb8a0 f8d8b0', '486080 688498 94b0bc'], q: 'c0d0d4 ccac9c 64808f', r: 'dce4e4 ccaca0 7c94a8', l: [1, 1, 1], w: .03, z: .8, u: 0, m: 0 },
  rain: { s: ['7098a8 94b8bc c4dcd4', '34507c 74809c c0a8a8', '142c54 34547c 6c8cac'], q: '508c98 485c80 243f68', r: 'bcd0d0 9898b0 6480a4', l: [0, .9, 1], w: .22, z: .2, u: 0, m: 0 },
  downpour: { s: ['547c9c 7ca0b4 a8c8cc', '3c3c74 7468a0 b490b0', '141c4c 343c7c 6468a8'], q: '4c80a0 545488 282c64', r: 'a0b8c8 8c84ac 646ca8', l: [.95, 1, 1], w: .08, z: .24, u: 0, m: 0 },
  hail: { s: ['5088c4 a0d4f0 f8fcf0', '3c5484 a0a4b4 fff0a4', '203868 4c78a4 a0d0e4'], q: '4498b8 60788c 30608c', r: 'ecf8fc c8bcb0 80a0c4', l: [0, .8, 1], w: .3, z: 0, u: .7, m: 1 },
  sleet: { s: ['889098 a8b0b4 d4d4cc', '54586c 8c8488 c8ac98', '2c3844 54646c 8ca09c'], q: '7c949c 6c7078 445c64', r: 'bcc6c8 a49ca0 748890', l: [1, 1, 1], w: .4, z: .2, u: 0, m: 0 },
  snow: { s: ['a8c4e8 d0e0f4 fcf6ec', '5478bc a4acd8 fcd0c4', '283c84 5070b8 a4bce8'], q: '74a8c8 6484b8 3c5c9c', r: 'eef2fc bcb0cc 8494cc', l: [1, 1, 1], w: .08, z: .1, u: 0, m: 0 },
  lightning: { s: ['6c78e0 acb0f0 fcecdc', '4c2c6c c06080 ffa878', '1c1850 584898 b894d0'], q: '7484cc 8c5480 382f74', r: 'e4e0f4 c49cac 7c74b8', l: [0, .7, .75], w: .02, z: 0, u: .15, m: 0 },
  storm: { s: ['445c68 78988c dce8a4', '2c3044 685c60 f49454', '0c2430 285058 74b4a4'], q: '3c6c74 40505f 1f4850', r: '94a8a4 988888 64848c', l: [1, 1, 1], w: 1.2, z: .06, u: 0, m: 0 }
};
var PN = Object.keys(SC), HOUR = { day: 0, dusk: 1, night: 2 };
PN.forEach(function (n) { var e = SC[n], h = function (s) { return s.split(' ').map(function (x) { return C('#' + x); }); }; e.sk = e.s.map(h); e.sq = h(e.q); e.sr = h(e.r); });

var S, t, dt, D, U, N, WT = new Float64Array(12), HW = new Float64Array(3), SK = [[0, 0, 0], [0, 0, 0], [0, 0, 0]], WQ = [0, 0, 0], RM = [0, 0, 0], LMP, WD, HZE, SUN, MOON, HZC, LC, RC, TH, fl, chop, RIM, WHT;
var iW = {}; PN.forEach(function (n, i) { iW[n] = i; });
function w(n) { return WT[iW[n]]; }

/* ---------- the room, once ---------- */
var YT = new Int16Array(W), YB = new Int16Array(W), POST = [], PO = new Uint8Array(W), RN = 0, RP, RCO, RA, RL, RB, RS, RF, LN = 0, LPp, LPk, LPt, LPf, LPr, LPc, LPu, GN, PANES = [];
function wallAng(x) { var u = (x + .5 - CX) / F, a = 1 + u * u, d = (DD + M.sqrt(DD * DD - a * (DD * DD - 1))) / a; if (!(d > 0)) return 0; return M.atan2(u * d, d - DD); }
function build() {
  var i, x, y, a, d, X, Z, r, col, an, pts = [], lev, bar, s0, id, sun, P = [], line_ = function (K, x) { for (var j = 1; j < pts.length; j++) if (x <= pts[j][0]) { var q = (x - pts[j - 1][0]) / (pts[j][0] - pts[j - 1][0]); return HZ + K * lerp(1 / pts[j - 1][1], 1 / pts[j][1], q); } return HZ + K / pts[pts.length - 1][1]; };
  for (i = -4; i <= 4; i++) { a = i * SECT; d = DD + M.cos(a); pts.push([CX + F * M.sin(a) / d, d]); } pts = pts.slice(1, 8);
  pts.forEach(function (p) { var q = M.round(p[0]); if (q > -2 && q < W && M.abs(q - CX) > 2) { POST.push(q); PO[q] = 1; if (q + 1 < W) PO[q + 1] = 2; } });
  for (x = 0; x < W; x++) { YT[x] = M.round(line_(KH, x)); YB[x] = M.round(line_(KS, x)); }
  for (x = 0; x < W; x++) if (!PO[x]) { if (!PANES.length || PANES[PANES.length - 1][1] !== x - 1) PANES.push([x, x]); else PANES[PANES.length - 1][1] = x; }
  /* daylight on the floor: go from a floor point back to the sun and see where the ray leaves through the glass */
  function patch(X, Z, az, el) { var sx = M.sin(az), sz = M.cos(az), b = X * sx + Z * sz, q = -b + M.sqrt(M.max(0, b * b - (X * X + Z * Z) + 1)), h = q * M.tan(el), an = M.atan2(X + q * sx, Z + q * sz), m = M.abs(wr(an + SECT / 2, SECT) - SECT / 2); return h > .15 && h < .8 && m > .05 ? 1 : 0; }
  function cell(x, y) { var d = KB_ / (y + .5 - HZ), X = (x + .5 - CX) / F * d, Z = d - DD, r = M.sqrt(X * X + Z * Z), a = M.atan2(X, Z); return r < .34 ? 1 : r < .385 ? 2 : r < .72 ? 10 + M.floor(wr(a, 2 * PI) / SECT * 1 + .5) % 10 : 30 + M.floor(wr(a, 2 * PI) / SECT + 0) % 10; }
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) {
    var wb = M.round(line_(KB_, x)); an = wallAng(x); sun = [0, 0, 0]; col = null; lev = .5; bar = 0;
    if (y < YT[x]) { col = y === YT[x] - 1 ? '#f8f8f0' : y === YT[x] - 2 ? '#b8c8cc' : '#d8e6e6'; lev = .55; bar = .8; }
    else if (y < YB[x]) { if (PO[x]) { col = PO[x] === 1 ? '#fbfaf2' : '#bccaca'; lev = .5; bar = .6; } }
    else if (y < wb) { d = y - YB[x]; col = d === 0 ? '#fffcf0' : d === 1 ? '#cfdcd4' : y === wb - 1 ? '#5ca89c' : PO[x] ? '#7cc0b0' : d === 2 ? '#8cccbc' : '#a0dccc'; lev = .55; bar = d < 2 ? .8 : .45; }
    else { id = cell(x, y); s0 = cell(x + 1, y) !== id || cell(x, y - 1) !== id; col = id === 2 ? '#dcb67c' : id === 1 ? '#ccd4d0' : s0 ? '#c0b09c' : id % 2 ? '#f0e4cc' : '#e2d4ba'; if (y === wb) col = '#b0a698'; d = KB_ / (y + .5 - HZ); X = (x + .5 - CX) / F * d; Z = d - DD; an = M.atan2(X, Z); r = hypot(X, Z); lev = clamp(1.1 - r * .55, .3, 1); bar = r < .24 ? 0 : clamp(1.15 - r * .35, 0, 1); sun = [patch(X, Z, -1.0, .72), patch(X, Z, -.4, .3), patch(X, Z, -.3, .5)]; }
    if (col) P.push([(y * W + x) * 3, C(col), an, lev, bar, sun, y >= wb ? 1 : 0]);
  }
  RN = P.length; RP = new Uint16Array(RN); RCO = new Float32Array(RN * 3); RA = new Float32Array(RN); RL = new Float32Array(RN); RB = new Float32Array(RN); RS = new Float32Array(RN * 3); RF = new Float32Array(RN);
  P.forEach(function (p, i) { RP[i] = p[0]; RA[i] = p[2]; RL[i] = p[3]; RB[i] = p[4]; RF[i] = p[6]; for (var j = 0; j < 3; j++) { RCO[i * 3 + j] = p[1][j]; RS[i * 3 + j] = p[5][j]; } });
  buildLens();
}
function hypot(a, b) { return M.sqrt(a * a + b * b); }
/* the lens, row by row: half width, kind (b brass, h lit upper edge of a prism, l its deep lower edge, c clear middle belt, g open gap between two rings). A tall straight drum, three rings stepping in above, two below, a flat brass top */
var LENS = [], LY0 = 2, LY1 = 46;
(function () {
  var y, d;
  function ring(y, R, up) { LENS[y] = [R, up ? 'h' : 'l', 0]; LENS[y + 1] = [R, up ? 'l' : 'h', 0]; }
  LENS[2] = [2, 'b', .7]; LENS[3] = [2, 'b', .4]; LENS[4] = [8, 'b', .9]; LENS[5] = [8, 'b', .4];
  ring(6, 7, 1); LENS[8] = [8, 'g', 0]; ring(9, 9, 1); LENS[11] = [10, 'g', 0]; ring(12, 11, 1); LENS[14] = [12, 'g', 0];
  LENS[15] = [14, 'b', .85];
  for (y = 16; y <= 36; y++) { d = y - 26; LENS[y] = [13, M.abs(d) < 3 ? 'c' : (M.abs(d) - 3) % 2 ? (d < 0 ? 'h' : 'l') : (d < 0 ? 'l' : 'h'), 0]; }
  LENS[37] = [14, 'b', .85]; LENS[38] = [12, 'g', 0]; ring(39, 11, 0); LENS[41] = [10, 'g', 0]; ring(42, 9, 0);
  LENS[44] = [14, 'b', .9]; LENS[45] = [14, 'b', .45];
})();
function buildLens() {
  var P = [], y, dx, e, R, u, n, q;
  for (y = LY0; y < LY1; y++) { e = LENS[y]; R = e[0]; for (dx = -R; dx <= R; dx++) { u = dx / (R + .5);
    q = hypot(dx, (y - 26) * .72) + (e[1] === 'l' ? .9 : e[1] === 'g' ? 1.6 : 0); /* the lamp's light falls off outward in steps, broken by the prisms */
    P.push([(y * W + CX + dx) * 3, 'bhlcg'.indexOf(e[1]), e[2] + (u > -.6 && u < -.25 ? .25 : u > .55 ? -.25 : 0), M.asin(u), R, q < 2.1 ? 5 : q < 3.6 ? 4 : q < 5.4 ? 3 : q < 7.4 ? 2 : q < 9.4 ? 1 : 0, u]); } }
  LN = n = P.length; LPp = new Uint16Array(n); LPk = new Uint8Array(n); LPt = new Float32Array(n); LPf = new Float32Array(n); LPr = new Float32Array(n); LPc = new Uint8Array(n); LPu = new Float32Array(n);
  P.forEach(function (p, i) { LPp[i] = p[0]; LPk[i] = p[1]; LPt[i] = p[2]; LPf[i] = p[3]; LPr[i] = p[4]; LPc[i] = p[5]; LPu[i] = p[6]; });
}

/* ---------- colour of the moment ---------- */
function A(col, z) { var k = z || 0, m = LC[k] || (LC[k] = {}), e = m[col]; if (e) return e; e = C(col); return m[col] = mx([e[0] * (RM[0] * .8 + 14) / 224, e[1] * (RM[1] * .8 + 14) / 224, e[2] * (RM[2] * .8 + 20) / 224], HZC, clamp(HZE * (.45 + .55 * k) * 1.1 + k * .3, 0, .95)); }
function R(col, L) { var k = M.round((L === undefined ? .5 : L) * 8), m = RC[k] || (RC[k] = {}), e = m[col], l; if (e) return e; e = C(col); l = k / 8 * LMP * (U * .55 + N * .7 + D * .2); return m[col] = [M.min(255, e[0] * (RM[0] / 255 + l)), M.min(255, e[1] * (RM[1] / 255 + l * .72)), M.min(255, e[2] * (RM[2] / 255 + l * .34))]; }

/* ---------- sky ---------- */
/* clouds set down by hand, 1 lit .. 5 dark, light from the left */
var CUA = ['000000000001111110000000000000000', '000000000111111112200000000000000', '000000011111111111220000000000000', '000000111111111111122001111000000', '000001111111111111112211111220000', '001111111111112221111111111122000', '011111111111222222111111112222200', '111112221112222222222111222222220', '222222222222222222222222222223330', '003333333333333333333333333333000'],
  CUB = ['0000000001111100000000', '0000001111111122000000', '0001111111111112220000', '0111111122111122222200', '1111122222222222222220', '0033333333333333333000'],
  CUW = ['00000000000001111111111000000000', '00000111111111111111111111220000', '01111111111122222222222222222222', '00000222222222222222200000000000'];
var CL_ = [[CUA, 'partly', 24, 6], [CUB, 'partly', 104, 11], [CUB, 'partly', -7, 15], [CUW, 'windy', 22, 18], [CUB, 'hail', 100, 11]], CT = [[], [], []];
function stamp(M_, x0, y0, T) { var y, x, r, v; for (y = 0; y < M_.length; y++) { r = M_[y]; if (y0 + y < 0 || y0 + y > HZ) continue; for (x = 0; x < r.length; x++) { v = r.charCodeAt(x) - 48; if (v && x0 + x >= 0 && x0 + x < W) { var p = ((y0 + y) * W + x0 + x) * 3, c = T[v - 1]; fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; } } } }
var EDGE = { cloudy: [[0, 11], [30, 8], [58, 12], [90, 9], [128, 13]], rain: [[0, 15], [34, 18], [60, 14], [100, 17], [128, 15]], downpour: [[0, 21], [40, 22], [90, 21], [128, 23]], hail: [[0, 9], [24, 12], [44, 7], [60, 2], [128, -4]], sleet: [[0, 17], [40, 14], [90, 18], [128, 15]], snow: [[0, 12], [40, 15], [80, 12], [128, 16]], storm: [[0, 8], [20, 14], [40, 19], [62, 21], [100, 22], [128, 18]] };
function sheet(n, c, c2) { var a = w(n), p, x, y, u; if (a < .02) return; p = EDGE[n]; for (x = 0; x < W; x++) { y = M.round(poly(p, x) + 5 * (n1((x + S.cl * 1.5) / 15, 31) - .5) - (1 - sm(a)) * 32); if (y < 1) continue; vl(x, 0, y, c); u = M.round(2 + 3 * n1((x + S.cl) / 21, 9)); vl(x, y - u, u, c2); } }
function streaks(n, a, col, y0, y1, th, sd) { for (var i = 0; i < n; i++) { var L = 40 + hs(i * 3 + sd) * 46, x = wr(i * 57 + hs(i + sd) * 40 + S.cl * (1.2 + hs(i * 7)), 214) - 84, y = y0 + (y1 - y0) * hs(i * 5.3 + sd), b, c; for (b = 0; b < L; b++) { c = th * M.pow(M.sin(b / L * PI), .8) * (.5 + n1(b / 9, i + sd)); if (c > .4) vl(M.round(x + b), M.round(y), M.round(c), col, a); } } }
/* the far thundercloud: the shared storm front behind the glass; st.dfa fades sun and moon while it is up */
function storm_(st, on, dt, t) { var f = st.sfr || (st.sfr = STORMF.make({ id: 'lamproom', x0: 0, x1: 128, y1: HZ + 1, top: 2, base: 18, ground: HZ, size: 'wide', free: [18, 68], light: -1, from: -1, haze: 0.15 })); st.stw = st.stw === undefined ? (on ? 1 : 0) : clamp(st.stw + (on ? dt / 4 : -dt / 6), 0, 1); STORMF.step(f, st.stw * st.stw * (3 - 2 * st.stw), t); st.dfa = st.dfa === undefined ? (f.on ? 0 : 1) : clamp(st.dfa + (f.on ? -dt : dt) / 1.5, 0, 1); return f; }
function sky() {
  var y, q, c, i, a, x, e, hi, md, lo, dk;
  for (y = 0; y <= HZ; y++) { q = M.floor(y / HZ * 13) / 12.4 * 2; c = q < 1 ? mx(SK[0], SK[1], q) : mx(SK[1], SK[2], M.min(1, q - 1)); hl(0, y, W, c); }
  a = N * clamp(w('clear') + w('partly') * .7 + w('windy') * .9 + w('hail') * .4, 0, 1); if (a > .05) for (i = 0; i < 34; i++) px(M.floor(hs(i * 17.3 + 4) * W), M.floor(hs(i * 29.7 + 8) * 20), i % 6 ? '#b8c8ff' : '#ffffff', a * (.35 + .4 * hs(i) + .12 * M.sin(t * .8 + i)));
  a = SUN * U; if (a > .02) { y = M.round(24 + (1 - a) * 12 + (1 - S.dfa) * 14); lite(35, y, 34, 17, .4 * a, 1, .62, .25); disc(35, y, 5, mx(SK[2], '#fffbd8', M.min(1, a * 1.3))); }
  a = SUN * D; if (a > .02) lite(6, 0, 44, 20, .28 * a, 1, .95, .7);
  a = MOON * N * S.dfa; if (a > .03) { y = M.round(19 + (1 - a) * 14); lite(45, y, 17, 14, .4 * a, .6, .75, 1); disc(45, y, 4, mx(SK[2], '#fffae4', M.min(1, a * 1.2))); if (a > .7) { rect(43, y - 2, 2, 2, '#e4dcc8'); px(47, y + 1, '#ece4d0'); } }
  hi = mx(mx('#ffffff', mx(SK[2], '#ffb48c', .5), U), mx(SK[2], '#ffffff', .25), N); md = mx(mx('#dcebf6', mx(SK[1], '#e08070', .45), U), mx(SK[1], SK[2], .6), N); lo = mx(mx('#a8c8e4', mx(SK[0], SK[1], .5), U), mx(SK[0], SK[1], .8), N); dk = [hi, md, lo];
  a = w('clear'); if (a > .03) streaks(2, a * .6, mx(SK[1], SK[2], .6), 20, 23, 1.6, 3);
  for (i = 0; i < CL_.length; i++) { e = CL_[i]; x = S.m[i]; if (x < 129 && x > -40) stamp(e[0], M.round(x + 5 * M.sin(t * .03 + i * 2)), e[3], dk); }
  sheet('cloudy', mx(SK[0], SK[1], .2), mx(SK[0], SK[1], .75)); a = w('cloudy'); if (a > .03) streaks(4, .6 * a, mx(SK[1], SK[2], .35), 14, 21, 2, 5);
  sheet('sleet', mx(SK[0], SK[1], .15), mx(SK[0], SK[1], .55)); sheet('rain', mx(SK[0], SK[1], .2), mx(SK[0], SK[1], .65)); sheet('downpour', mx(SK[0], SK[1], .25), mx(SK[0], SK[1], .6)); sheet('hail', mx(SK[0], '#50688c', .4), mx(SK[0], SK[1], .5)); sheet('snow', mx(SK[0], SK[1], .4), mx(SK[1], SK[2], .3)); sheet('storm', mx(SK[0], '#142430', .16), mx(SK[0], SK[1], .45));
  if (S.sfr.on) STORMF.draw(S.sfr, fb, W, H, [D, U, N], [SK[0], SK[1], SK[2]], null, null);
}
/* ---------- sea ---------- */
function sea() {
  var y, q, c, i, x, a, top = mx(SK[2], WQ, .55), deep = mx(WQ, '#0c3068', .16 + .1 * D), lt = mx(SK[2], '#ffffff', .4);
  for (y = HZ + 1; y < 52; y++) { q = M.floor(M.pow((y - HZ) / 23, .7) * 8) / 8; c = q < .4 ? mx(top, WQ, q / .4) : mx(WQ, deep, (q - .4) / .6); hl(0, y, W, c); }
  hl(0, HZ + 1, W, mx(top, deep, .4));
  if (w('partly') > .04) { a = w('partly') * (.3 - .1 * N); for (y = HZ + 2; y < 51; y++) for (i = 0; i < 2; i++) { x = wr(S.cl * 3.4 + i * 88, 176) - 44; q = (y - 36) / 11; if (q * q < 1) hl(M.round(x - (22 + i * 6) * M.sqrt(1 - q * q) + 3 * n1(y / 2, i)), y, M.round(40 + i * 8), deep, a); } }
  a = SUN * U; if (a > .05) path(35, a, mx(SK[2], '#fff0b0', .5)); a = MOON * N; if (a > .05) path(45, a * .9, C('#dce8ff'));
  a = SUN * D * (1 - chop * .6); if (a > .05) for (i = 0; i < 44; i++) { y = HZ + 2 + M.floor(hs(i * 7.7) * 20); x = M.floor(hs(i * 3.3) * 128); q = M.sin(t * (.9 + hs(i)) + i * 2.4); if (q > .1) hl(x, y, 2 + (y - HZ >> 3), '#ffffff', q * .8 * a); }
  swells(lt, deep); if (chop > .04) for (i = 0; i < 16; i++) crest(i);
}
function path(x0, a, col) { for (var y = HZ + 1; y < 51; y++) { var q = y - HZ, n = M.sin(t * 1.2 + y * 1.7), m = M.sin(t * .9 + y * 2.9 + 1), wd = 6 + M.round(q * .35 + 2.4 * n); hl(M.round(x0 - wd / 2 + m * (.4 + q * .09)), y, wd, col, a * .85); if ((y & 1) && m > 0) hl(M.round(x0 + (n > 0 ? 7 : -11) + q * .1), y, 4, col, a * .5); } }
/* long swells roll towards us, each a light back over a dark face; about 14 s from the horizon to the foot of the tower */
var SWP = 14, SWN = 4;
function swells(lt, deep) { var i, p, y, x, k, n, a = .55 - .2 * w('fog') - .25 * w('lightning'); for (i = 0; i < SWN; i++) { p = S.sw / SWP + i / SWN; k = M.floor(p); p -= k; y = HZ + 2 + 23 * M.pow(p, 1.7); a = (.48 - .2 * w('fog') - .25 * w('lightning')) * M.min(1, p * 6); for (x = 0; x < W; x++) { n = n1(x / 26 + k * 3.3 + i * 9, 6); if (n < .34) continue; q2(x, M.round(y + 1.8 * n1(x / 21, i + k)), lt, deep, a * M.min(1, (n - .34) * 6), p); } } }
function q2(x, y, lt, deep, a, p) { if (y > 51) return; if (x < 27 && y < 39) a *= x < 23 ? .3 : .3 + (x - 22) * .14; /* calmer in the lee of the headland */ px(x, y, lt, a); px(x, y + 1, deep, a * .9); if (p > .5) px(x, y + 2, deep, a * .55); }
/* a wind sea: long slanting back, pointed lip, dark front, foam lines running off behind; bigger in a storm */
function crest(i) {
  var q = (i + hs(i * 3.7)) / 16, y = M.round(HZ + 4 + q * q * 21), z = .4 + q * 1.1, u = .5 + .5 * M.sin(t * .9 + i * 2.1), x, wd = M.round(8 + 15 * z), g = w('storm'), h = chop * (.35 + .65 * u) * (1.2 + (2 + 3.4 * g) * z), j, f, e, cx, bd, dk, cr; if (hs(i * 9.1) > chop * 1.1 || h < .8) return;
  x = M.round(wr(hs(i * 5.1) * 190 + S.wv * (6 + 6 * z), 190) - 34); bd = mx(WQ, SK[1], .4); dk = mx(WQ, '#0c2444', .16); cr = mx(mx(SK[2], '#ffffff', .75), WQ, .08); cx = M.round(wd * .7);
  for (j = 0; j < wd; j++) { f = j < cx ? M.pow(j / cx, 1.7) : 1 - (j - cx) / (wd - cx); e = M.round(h * f); if (e < 1) continue; vl(x + j, y - e, e + 1, j < cx ? bd : dk); if (j > cx * .6 && j <= cx + 1) px(x + j, y - e, cr); if (e > 2 && (j + i) % 4 < 2) px(x + j, y - (e >> 1), cr, .55); }
  hl(x + cx - 3, y - M.round(h), 5, cr); hl(x + 1, y + 1, wd >> 1, cr, .4); if (h > 4 && u > .6) { px(x + cx - 2, y - M.round(h) - 1, cr); px(x + cx - 5, y - M.round(h) - 2, cr, .7); }
}

/* ---------- ships ---------- */
var SHP = [
  { r: ['...h....', '..hhs...', '..hhss..', '.hhhss..', '.hhhsss.', 'hhhhsss.', '...m....', 'rrrrrrr.', '.rrrrr..'], y: 31, v: 1.5 },
  { r: ['.......kk.......', '...w...rr..w....', '..wwwwwwwwwww...', '.wgwgwgwgwgwww..', 'bbbbbbbbbbbbbbbb', '.bbbbbbbbbbbbbb.'], y: 28, v: 1.3, st: 1 },
  { r: ['...hs....', '..hhss...', '..hhsss..', '.hhhssss.', '...mm....', '.ggggggg.', '..ggggg..'], y: 29, v: -1.1 }];
function ship(i) {
  var s = SHP[i], x = M.round(S.sh[i]), y, L = clamp(U * .8 + N + w('fog') * .5, 0, 1), c, P, k, q, fr, z = i === 0 ? .15 : .4; if (x < -18 || x > W) return; y = s.y - s.r.length + (M.sin(t * .8 + i * 2) > .5 ? 1 : 0);
  q = clamp(1 - M.abs(x + 4 - S.bx) / 9, 0, 1) * S.bs; fr = i !== 1;
  P = { h: mx(A('#ffffff', z), '#fff8dc', q), s: mx(A('#d4dce4', z), '#ffe8b0', q * .8), m: A('#8c6c5c', z), r: A(i ? '#d85c4c' : '#e06450', z), b: A('#3c5c84', z), w: mx(A('#f8f8f4', z), '#fff8dc', q), k: A('#4c5468', z), g: i === 1 ? mx(A('#6c9cbc', z), '#ffd878', L) : A('#4c9884', z) };
  sprite(s.r, P, x, y, false); if (L > .3) { px(x + (i === 1 ? 3 : 3), y + (i === 1 ? 0 : -1), '#fff0a8', L); hl(x + 2, s.y + 1, 3, '#ffd880', L * .4); }
  if (s.st) { c = A('#c8ccd4', .5); for (k = 0; k < 5; k++) { q = wr(t * .5 + k, 5); px(x + 7 - q * (2 + WD * 3), y - 1 - q * (.8 - WD * .4), c, .7 * (1 - q / 5)); hl(M.round(x + 6 - q * (2 + WD * 3)), M.round(y - 1 - q * (.8 - WD * .4)), 2, c, .5 * (1 - q / 5)); } }
  hl(x - 4, s.y, 4, WHT, .35);
}

/* ---------- land ---------- */
var HTOP = [[0, 22], [5, 21], [11, 21], [14, 23], [16, 27], [17, 31], [19, 35], [21, 39], [25, 40]], HBOT = [[0, 43], [8, 42], [18, 41], [25, 40]], TWT = [[98, 26], [103, 24], [109, 21], [116, 20], [122, 18], [128, 17]];
function land() {
  var x, y, a, b, c, sn = sm(S.cv), g = A('#7cc88c', .2), g2 = A('#58a880', .2), k1 = A('#d8c8c0', .15), k2 = A('#b09ca8', .15), k3 = A('#8c80a0', .15), wh = A('#f8fbff', .1), li = U * SUN + N * MOON, wet = S.wt;
  /* the town across the bay */
  for (x = 98; x < W; x++) { a = M.round(poly(TWT, x)); y = sn > .15 + .6 * hs(x * 1.9); vl(x, a, 28 - a, y ? A('#e4ecf8', .55) : A('#8cc0a0', .55)); if (x % 5 < 2) px(x, a, y ? wh : A('#74ac94', .55)); }
  for (x = 0; x < HOU.length; x++) { b = HOU[x]; house(b[0], b[1], b[2], b[3], A(b[4], .35), sn, x); }
  hl(98, 28, 30, A('#c8b8b4', .4)); hl(99, 29, 7, A('#c8b8b4', .3)); rect(100, 26, 1, 3, A('#e86c5c', .2)); if (NLT > .1) px(100, 25, M.sin(t * 1.4) > 0 ? '#ff9080' : '#c86c68', NLT);
  /* the headland with the fog-horn house */
  for (x = 0; x < 26; x++) { a = M.round(poly(HTOP, x) + n1(x / 2, 3) - .5); b = M.round(poly(HBOT, x)); if (b <= a) continue; for (y = a; y <= b; y++) { c = n1(x / 2.6 + y / 9, 12) + (x > 13 ? .22 : 0) - (y - a) * .006; px(x, y, c > .72 ? k1 : c > .4 ? k2 : k3); } if (x < 16) { y = x < 13 ? 3 : 2; vl(x, a, y, sn > .1 + .6 * hs(x * 3) ? wh : g); vl(x, a + y, 1 + (x * 7 % 3 ? 0 : 1), sn > .4 + .5 * hs(x * 5) ? wh : g2); } else if (sn > .3 + .4 * hs(x)) px(x, a, wh); if (li > .1 && x > 11) px(x, a, RIM, li * .8); }
  /* its house: white, red roof, a trumpet to the sea */
  rect(3, 17, 7, 5, A('#fbf8f0', .1)); vl(9, 17, 5, A('#c8ccd4', .1)); rect(2, 15, 9, 2, A('#e4705c', .1)); hl(3, 14, 7, A('#f08c74', .1)); if (sn > .1) for (y = 0; y < 27; y++) if (sn > .1 + .3 * (y / 9 | 0) + .25 * hs(y * 7) && (y > 8 || y > 0 && y < 8)) px(2 + y % 9, 14 + (y / 9 | 0), wh); rect(5, 18, 2, 2, mx(A('#6c94b0', .1), '#ffe08c', NLT)); rect(11, 18, 2, 1, A('#d8a050', .1)); vl(13, 17, 3, A('#f0c070', .1));
  puffs();
}
var HOU = [[102, 24, 4, 4, '#f8e4b8'], [107, 23, 3, 5, '#f4b8a0'], [111, 24, 4, 4, '#fcf4e8'], [116, 23, 4, 5, '#f8dc9c'], [121, 24, 3, 4, '#f0ac9c'], [125, 23, 3, 5, '#fcf4e8'], [110, 20, 3, 3, '#f8e4b8'], [118, 19, 3, 3, '#fcf4e8'], [124, 18, 3, 4, '#f4c4a8']], NLT = 0;
function house(x, y, ww, h, c, sn, i) { rect(x, y, ww, h, c); hl(x, y - 1, ww, sn > .15 + .6 * hs(i * 3.7) ? A('#f8fbff', .2) : A('#dc7864', .35)); px(x + 1, y + 1, mx(A('#6c88a4', .35), '#ffe490', NLT * (hs(i * 3 + 1) > .2 ? 1 : .2))); if (h > 3) px(x + (ww > 3 ? 2 : 1), y + 3, mx(A('#6c88a4', .35), '#ffd070', NLT * (hs(i * 5 + 2) > .3 ? 1 : .1))); }
/* the horn blows for two seconds in every nine: steam leaves the trumpet in one torn bank */
function puffs() { var a = w('fog'), u = wr(t, 9), i, q, x, y, c; if (a < .3) return; c = mx(SK[2], '#ffffff', .7); for (i = 0; i < 12; i++) { q = u - i * .17; if (q < 0 || q > 4) continue; x = 14 + q * 7 * (1 - q * .09) + hs(i) * 2; y = 18 - q * 1.1 + (hs(i * 3) - .5) * (1 + q * 1.8); hl(M.round(x), M.round(y), 2 + M.round(q * 1.2), c, a * (1 - q / 4)); if (i & 1) hl(M.round(x + 1), M.round(y - 1), 1 + M.round(q), c, a * (1 - q / 4)); } }
/* the reef: three torn teeth and flat ledges; each swell that comes in climbs it, whitens and runs off */
var REEF = ['.......a.............', '......aab.......a....', '..a...aabb.....aab...', '.aab.aaabbb..aaabbb..', 'aaabbaabbbbcaaabbbbc.', '.bbbccbbbcccbbbbccccc'];
function reef() {
  var P = { a: A('#c8b8bc', .1), b: A('#9488a4', .1), c: A('#6c6488', .1) }, x0 = 33, y0 = 30, p, q = 9, i, j, h, r, e, x, k, big = .7 + WD * .8; if (S.cv > .02) P.a = mx(P.a, A('#f8fbff', .1), sm(S.cv));
  for (i = 0; i < SWN; i++) { p = wr(S.sw / SWP + i / SWN, 1); k = (p - .43) * SWP; if (k >= -.6 && k < q) { q = k; S.rf = i * 3.7; } }
  sprite(REEF, P, x0, y0, false);
  /* q seconds since the swell struck */
  r = clamp(q / 1.6, 0, 1); e = clamp(1 - (q - 1) / 2.6, 0, 1) * (1 - .6 * w('lightning') - .4 * w('fog')); if (q < 0) { e = 0; }
  for (x = -5; x < 27; x++) { k = n1(x / 3 + 7, 3); if (k > .25) hl(x0 + x, y0 + 5 + (k > .7 ? 1 : 0), 1, WHT, (.4 + .5 * e)); if (e > .05 && M.abs(x - 11) < 4 + r * 13) { px(x0 + x, y0 + 6 + (k > .5 ? 1 : 0), WHT, e); if (k < .5) px(x0 + x, y0 + 7, WHT, e * .6); } }
  if (q > 0 && q < 2.2) burst(x0 + 9, y0 + 5, 7 * big * (1 - .5 * w('lightning')), q, S.rf, 8);
}
/* a great sea bursts: one torn white mass, broad and dense at the foot, ragged points on top, thrown drops above; it leans with the wind and falls back within two and a half seconds */
var BH = new Float32Array(80);
function burst(x0, y0, H0, q, n, wide) {
  var k, h, y, x, u, ln, p, c2 = mx(WHT, WQ, .28), Wd = M.round(wide * 1.25), top = 0; if (q <= 0 || q > 2.4) return;
  for (k = -Wd; k <= Wd; k++) { u = k / (Wd + .5); p = .72 + .24 * M.abs(u) + .14 * n1(k / 1.7 + n, 3); h = M.max(0, 1 - M.pow((q - p) / p, 2)) * H0 * (1 - .75 * u * u) * (.22 + .3 * n1(k / 3.1 + n * 3, 4) + .72 * M.pow(n1(k / 1.3 + n * 5, 5), 1.5)); BH[k + 40] = h; if (h > top) top = h; }
  /* the fan opens upwards: every jet leans away from the middle */
  for (y = 0; y < top; y++) { ln = 5 * WD * M.pow(y / H0, 1.6); p = .5 + .75 * y / H0; for (x = -M.ceil(Wd * p); x <= Wd * p; x++) { k = M.round(x / p); if (k < -Wd || k > Wd || y >= BH[k + 40]) continue; h = y / BH[k + 40]; u = n1(x / 1.6 + n * 2, 6) * .6 + n1(y / 1.8 - q * 6 + k * .7, 7) * .4; if (h > .45 && u < (h - .45) * .75) continue; px(x0 + x + ln, y0 - y, u < .3 ? c2 : WHT); } }
  for (k = 0; k < 9; k++) { u = hs(k + n) * 2 - 1; y = H0 * (.5 + .75 * hs(k * 3 + n)) * M.max(0, 1 - M.pow((q - .95) / .95, 2)); if (y > 4) rect(x0 + u * wide * (.8 + q * .5) + 5 * WD * q * .7, y0 - y, k % 3 ? 1 : 2, 1, WHT, .85); }
  h = clamp(1 - q / 2.4, 0, 1); for (k = -M.round(wide * 1.6); k < wide * 1.6; k++) if (n1(k / 3 + n, 8) > .3) vl(M.round(x0 + k), y0 - 1, 2, WHT, h);
}

/* ---------- air ---------- */
function fog() { var a = w('fog') + w('downpour') * .3 + w('sleet') * .2 + w('rain') * .12 + w('snow') * .25, f = w('fog'), y, x, i, c = mx(HZC, '#ffffff', .12 * (1 - N)), q; if (a < .03) return; for (y = 12; y < 51; y++) { q = y < HZ ? (y - 12) / 15 : 1 - (y - HZ) / 34; hl(0, y, W, c, a * .72 * sm(q)); }
  if (f > .04) for (i = 0; i < 4; i++) for (x = 0; x < W; x++) { q = n1((x + t * (1.6 + i * .9)) / (19 + i * 5), 20 + i); if (q < .3) continue; y = [23, 30, 36, 43][i]; q = M.round((q - .3) * (6 + i * 2)); if (q > 0) vl(x, y - q, q + 1 + (q >> 1), c, f * .5); } }
/* a beam leaves the lens at angle a; per column we ask how far out it is and how tall it stands there */
function beams() {
  var i, s = LMP * (N * .6 + U * .46 + D * .44) + w('fog') * (.32 - .08 * (N + U)) + w('storm') * .12 + w('snow') * (N * .1 + D * .28), a, x, u, r, d, h, y, y0, y1, k, c = mx('#fffbe6', '#ffde86', D), sh = clamp(w('downpour') + w('sleet'), 0, 1), p, v, q; S.bs = 0; S.bx = -99; if (s < .03) return; s = M.min(.85, s); for (x = 0; x < W; x++) BK[x] = 0;
  for (i = 0; i < 2; i++) { a = wr(TH + i * PI + PI, 2 * PI) - PI; if (M.cos(a) > .12) { x = CX + F * M.tan(a) * .96; if (M.abs(x - 40) < 70 || M.abs(x - 112) < 20) { S.bx = M.abs(x - 45) < M.abs(S.bx - 45) ? x : S.bx; S.bs = clamp(s * 2.2, 0, 1) * (1 - sh); pool(x, s * (1 - .55 * D) * (1 - sh), c); } }
    for (x = 0; x < W; x++) { u = (x + .5 - CX) / F; d = M.sin(a) - u * M.cos(a); if (d * u <= 0 || M.abs(d) < .001) continue; r = u * DD / d; if (r < .13 || r > 60 || M.abs(x - CX) < 9) continue; d = DD + r * M.cos(a); if (d < .5) continue; h = F * (.088 + r * .013) / d * (1 + .5 * sh); if (h > 17) h = 17; k = s * clamp((M.cos(a) + .55) * 2, 0, 1) * clamp((d - .7) * 2, 0, 1) * lerp(clamp(1.15 - r * .05, .3, 1), clamp(1.75 - r * 1.6, 0, 1.3), sh); if (k < .01) continue; if (k > BK[x]) { BK[x] = k; BH_[x] = h; } y0 = M.round(26 - h); y1 = M.round(26 + h); for (y = y0; y <= y1; y++) { if (y < 0 || y > 51) continue; q = M.abs(y - 26) / (h + .5); v = k * (q < .5 ? 1 : q < .8 ? .68 : .4); p = (y * W + x) * 3; fb[p] += (c[0] - fb[p]) * v; fb[p + 1] += (c[1] - fb[p + 1]) * v; fb[p + 2] += (c[2] - fb[p + 2]) * v; } } }
  lit(s);
}
/* what falls through the beam lights up in it: drops flash, flakes sparkle, slush gleams */
var BK = new Float32Array(W), BH_ = new Float32Array(W);
function lit(s) {
  var i, x, y, a = S.fr[0], b = S.fr[1], c = S.fr[2], d = S.fr[3], e = S.fr[4], g; function in_(x, y) { x |= 0; return x >= 0 && x < W && !PO[x] && y > 1 && y < YB[x] && M.abs(y - 26) <= BH_[x] ? BK[x] : 0; }
  for (i = 0; i < 90 * a; i++) { x = wr(hs(i * 1.7) * 128 + t * WD * 14, 128); y = wr(hs(i * 3.9) * 44 + t * (30 + 12 * hs(i * 7)), 44) + 6; g = in_(x, y); if (g > .06) vl(x, y, 2, '#ffffff', M.min(1, g * 2.4)); }
  for (i = 0; i < 110 * b; i++) { x = hs(i * 1.9) * 128; y = wr(hs(i * 3.1) * 48 + t * (44 + 14 * hs(i * 7)), 48) + 4; g = in_(x, y); if (g > .06) vl(x, y, 4, '#ffffff', M.min(1, g * 1.9)); }
  for (i = 0; i < 100 * c; i++) { x = wr(hs(i * 2.3) * 140 + t * (4 + 5 * WD) + 3 * M.sin(t * .7 + i), 140) - 6; y = wr(hs(i * 5.7) * 44 + t * (4 + 4 * hs(i * 2)), 44) + 5; g = in_(x, y); if (g > .06) rect(x, y, i & 3 ? 1 : 2, i & 3 ? 1 : 2, '#ffffff', M.min(1, g * 2.6)); }
  for (i = 0; i < 80 * d; i++) { x = wr(hs(i * 2.7) * 140 + t * 16, 140) - 6; y = wr(hs(i * 5.3) * 46 + t * (22 + 8 * hs(i * 2)), 46) + 4; g = in_(x, y); if (g > .06) rect(x, y, i & 1 ? 1 : 2, i & 1 ? 2 : 1, '#ffffff', M.min(1, g * 2.2)); }
  for (i = 0; i < 40 * e; i++) { x = hs(i * 4.3) * 128; y = wr(hs(i * 3.3) * 46 + t * 40, 46) + 4; g = in_(x, y); if (g > .06) px(x, y, '#ffffff', M.min(1, g * 2.6)); }
}
function pool(x, s, c) { var y, q; for (y = HZ + 1; y < 41; y++) { q = 11 - M.abs(y - 33) * 1.1; if (q > 1) { hl(M.round(x - q), y, M.round(q * 2), c, s * .3); if ((y + (t * 2 | 0)) % 3 === 0) hl(M.round(x - q * .6), y, M.round(q), c, s * .5); } } }
function falling() {
  var i, q, x, y, a = S.fr[0], b = S.fr[1], c = S.fr[2], d = S.fr[3], e = S.fr[4], lc = mx(SK[2], '#ffffff', .5);
  for (i = 0; i < 46 * a; i++) { x = wr(hs(i) * 128 + t * WD * 14, 128); y = wr(hs(i * 3) * 60 + t * (46 + 20 * hs(i * 7)), 60) - 6; vl(x, y, 3, lc, .38); }
  for (i = 0; i < 70 * b; i++) { x = hs(i * 1.3) * 128; y = wr(hs(i * 3) * 66 + t * (70 + 24 * hs(i * 7)), 66) - 9; vl(x, y, 5 + (i & 3), lc, .42); }
  for (i = 0; i < 38 * c; i++) { x = wr(hs(i * 1.9) * 140 + t * (4 + 5 * WD) + 3 * M.sin(t * .7 + i), 140) - 6; y = wr(hs(i * 5) * 58 + t * (5 + 5 * hs(i * 2)), 58) - 4; if (i % 3) px(x, y, WHT, .95); else rect(x, y, 2, 2, WHT, .95); }
  for (i = 0; i < 34 * d; i++) { x = wr(hs(i * 2.9) * 140 + t * 16, 140) - 6; y = wr(hs(i * 5) * 58 + t * (22 + 12 * hs(i * 2)), 58) - 4; if (i % 3) vl(x, y, 3, lc, .4); else rect(x, y, 2, 1, WHT, .9); }
  if (e > .02) for (i = 0; i < 44 * e; i++) { /* hail: straight down, two hops on the gallery */ x = 2 + hs(i * 4.1) * 124; q = wr(t * (.75 + .3 * hs(i)) + hs(i * 7), 1.6); y = YB[M.min(127, x | 0)] - 4; if (q < .6) y = -4 + (y + 4) * q / .6; else if (q < 1.2) { a = (q - .6) / .6; y -= 9 * 4 * a * (1 - a) * (.5 + .5 * hs(i * 3)); x += a * (hs(i * 9) - .5) * 9; } else { a = (q - 1.2) / .4; x += (hs(i * 9) - .5) * (9 + 5 * a); y -= 3 * 4 * a * (1 - a); } rect(x, y, i % 3 ? 1 : 2, i % 3 ? 1 : 2, '#ffffff'); }
}
function storms() { var g = w('storm') + w('windy') * .55, i, b; if (g < .1) return; for (i = 0; i < 3; i++) { b = S.bu[i]; if (b.a < 2.4 && b.a > 0) { if (b.k === 0) burst(17, 41, (25 + 11 * hs(b.n)) * M.min(1, g * 1.1), b.a, b.n, 9); else burst(b.x, YB[b.x | 0] + 2, (15 + 9 * hs(b.n)) * M.min(1, g * 1.2), b.a, b.n, 10); } } }
var GULL = [[0, 0], [12, -4], [23, 1], [35, -3]];
function gulls() { var i, x, y, u, c = A('#ffffff', .05), d = A('#7c8ca8', .05); if (S.gu < -48 || S.gu > 140) return; for (i = 0; i < 4; i++) { x = M.round(S.gu + GULL[i][0]); y = M.round(20 + GULL[i][1] + 2 * M.sin(t * .6 + i)); u = M.round(1.5 * M.sin(t * (4 + i * .3) + i * 1.9) * (M.sin(t * .5 + i) > -.3 ? 1 : .3)); hl(x - 1, y, 3, c); px(x + 2, y, A('#f0a848')); px(x - 2, y - (u > 0 ? 1 : 0), c); px(x - 3, y - u, c); px(x - 4, y - u, d); px(x + 1, y - 1, c); px(x + 2, y - 1 - u, c); px(x + 3, y - 1 - u, d); } }

/* ---------- gallery and glass ---------- */
function gallery() {
  var x, y, c = R('#f0705c', .3), c2 = R('#c85450', .3), sn = sm(S.cv), sl = S.sl, ha = S.ha, i, p, a, b;
  for (x = 0; x < W; x++) { y = YB[x] - 5; a = .1 + .5 * n1(x / 3, 22) + .2 * hs(x); px(x, y, sn > a ? WHT : c); if (sn > a + .15 && n1(x / 4, 2) > .3) px(x, y - 1, WHT); if (sn > a && sn < a + .2) px(x, y + 1, c); if (sl > .4 && n1(x / 2.5, 4) > .62) px(x, y + 1, A('#dce8ec')); if (x % 11 === 4) vl(x, y + 1, 5, c2); }
  /* what gathers at the foot of each pane, deepest in the corners by the posts */
  if (sn > .02 || sl > .02 || ha > .02) for (i = 0; i < PANES.length; i++) { p = PANES[i]; for (x = p[0]; x <= p[1]; x++) { a = p[0] === 0 ? 99 : x - p[0]; b = p[1] === W - 1 ? 99 : p[1] - x; y = sn * (4.4 + 6.5 * M.exp(-a / 4.2) + 5 * M.exp(-b / 3.4) + 1.6 * n1(x / 5, 14)); a = M.round(M.max(y, ha * (.6 + 2.4 * n1(x / 3, 15)), sl * (1 + 2.6 * n1(x / 3.4, 16)))); if (a < 1) continue; vl(x, YB[x] - a, a, WHT); if (a > 2) vl(x, YB[x] - (a >> 1), a >> 1, mx(WHT, SK[0], .28)); } }
}
function inPane(x, y) { x |= 0; return x >= 0 && x < W && !PO[x] && y >= YT[x] && y < YB[x]; }
function glassy() {
  var i, b, x, y, q, a = S.be, hi = mx(SK[2], '#ffffff', .7), lo = mx(SK[0], WQ, .5), s = S.sheet;
  /* standing sheen: two slanting strokes in the wide panes */
  if (D > .2) for (i = 0; i < 9; i++) { px(33 - (i >> 1), 8 + i, '#ffffff', .22 * D); px(35 - (i >> 1), 7 + i, '#ffffff', .22 * D); }
  if (s > .02) sheets(s, hi, lo);
  if (a > .02) { for (i = 0; i < 74; i++) { if (hs(i * 6.1) > a) continue; x = hs(i * 2.3) * 128 | 0; y = 2 + hs(i * 4.7) * 46 | 0; if (!inPane(x, y)) continue; q = 0; for (b = 0; b < 7; b++) if (M.abs(S.rn[b].x - x) < 1.6 && S.rn[b].y > y && S.rn[b].y < y + 40) q = 1; if (q) continue; px(x, y, hi, .85); px(x, y + 1, i % 3 ? lo : hi, .6); }
    for (i = 0; i < 7; i++) { b = S.rn[i]; if (!b.on) continue; q = M.round(b.x + .8 * M.sin(b.y * .3 + i)); for (y = 0; y < 13; y++) { x = M.round(b.x + .8 * M.sin((b.y - y) * .3 + i)); if (inPane(x, b.y - y)) px(x, b.y - y, hi, .55 * (1 - y / 13)); } if (inPane(q, b.y)) rect(q, b.y, 1, 2, '#ffffff'); if (inPane(q + 1, b.y)) px(q + 1, b.y + 1, lo, .6); } }
  if (S.sl > .02) for (i = 0; i < 15; i++) { if (hs(i * 3.3) > S.sl) continue; x = (i * 47 + 5) % 124; q = wr(hs(i * 5.9) * 60 + t * (1.2 + 2.6 * hs(i * 2)), 60) - 5; a = 2 + (hs(i) * 3 | 0); for (b = 0; b < a; b++) { if (inPane(x + b, q)) px(x + b, q, WHT); if ((b || a < 3) && inPane(x + b, q + 1)) px(x + b, q + 1, mx(WHT, SK[0], .25)); } for (y = 1; y < 8; y++) if (inPane(x + 1, q - y)) px(x + 1, q - y, hi, .4 * (1 - y / 8)); }
  if (S.ms > .02) mist(S.ms); if (S.fz > .02) frost(sm(S.fz));
}
/* breath of the warm room on cold glass: it climbs from the sill, thins upward and is cut by drops that run down through it */
function mist(m) {
  var x, y, h, d, a, c = mx(mx(SK[2], SK[1], .4), '#ffffff', .72 - .3 * N), g; for (x = 0; x < W; x++) { if (PO[x]) continue; h = m * (9 + 10 * n1(x / 7, 61) + 3 * n1(x / 2.2, 62)); d = hs(x * 3.3) > .9 && !PO[M.max(0, x - 1)] ? wr(t * (1.4 + 2 * hs(x)) + hs(x * 7) * 26, 26) - 3 : -99;
    for (y = YB[x] - 1; y > YB[x] - h && y >= YT[x]; y--) { g = YB[x] - y; if (d > -99 && g > h - d) { if (g < h - d + 1.5) { px(x, y, '#ffffff', .8 * m); continue; } } a = 1 - g / h; a = m * (a > .5 ? .8 : a > .22 ? .55 : .3); px(x, y, c, d > -99 && g > h - d ? a * .45 : a); } }
}
/* frost grows from the upper corners of every pane in pointed ferns */
function frost(m) {
  var i, p, x, y, a, b, h, y0, c = mx(WHT, '#ffffff', .4); for (i = 0; i < PANES.length; i++) { p = PANES[i]; for (x = p[0]; x <= p[1]; x++) { a = p[0] === 0 ? 99 : x - p[0]; b = p[1] === W - 1 ? 99 : p[1] - x; y0 = M.max(0, YT[x]); h = m * (1.5 + 10 * M.exp(-a / 4) + 8 * M.exp(-b / 3.4) + 5 * n1(x / 1.4, 63) * n1(x / 6, 64)); for (y = 0; y < h; y++) px(x, y0 + y, c, y < h * .45 ? .85 : y < h * .75 ? .55 : .3); } }
}
/* water running down the panes: whole columns of the view slip aside and slow bright folds travel down */
var ROW = new Uint8Array(W * 3), NA = new Float32Array(2048), NB = new Float32Array(2048);
(function () { for (var i = 0; i < 2048; i++) { NA[i] = n1(i / 40, 40); NB[i] = n1(i / 40, 41); } })();
function sheets(s, hi, lo) {
  var x, y, o, p, k, q, i, wa, wb, wc_, ka = .5 * s, kb = .35 * s, y3, f = fb;
  for (y = 0; y < 51; y++) { y3 = y * W * 3; for (x = 0, i = W * 3; x < i; x++) ROW[x] = f[y3 + x]; wa = (.6 * M.sin(y * .13 - t * 1.6) + 1) * 40; wb = (.7 * M.sin(y * .11 - t * 1.1) + 1) * 40;
    for (x = 0; x < W; x++) { if (PO[x]) continue; o = M.round((NA[(x * 8 + wa) | 0] - .5) * 5 * s); k = x + o; k = (k < 0 ? 0 : k > 127 ? 127 : k) * 3; p = y3 + x * 3; f[p] = ROW[k]; f[p + 1] = ROW[k + 1]; f[p + 2] = ROW[k + 2]; q = NB[(x * 15.4 + wb) | 0]; if (q > .6) q += .22 * M.sin(y * .24 - t * 4.2 + x * .8); if (q > .82) { f[p] += (hi[0] - f[p]) * ka; f[p + 1] += (hi[1] - f[p + 1]) * ka; f[p + 2] += (hi[2] - f[p + 2]) * ka; } else if (q < .12) { f[p] += (lo[0] - f[p]) * kb; f[p + 1] += (lo[1] - f[p + 1]) * kb; f[p + 2] += (lo[2] - f[p + 2]) * kb; } } }
}

/* ---------- inside ---------- */
var BT = new Float32Array(256), BG = new Float32Array(256), BB_ = new Float32Array(256);
/* the sun through the prisms: broad bands of red, gold, green and blue side by side, at three places round the lens */
var BAND = [-1.15, -.1, .9], HUE = [[.2, -.3, -.34], [.16, .06, -.4], [-.3, .12, -.16], [-.42, -.1, .2]];
function room() {
  var i, j, p, q, o, b, l, sd = SUN * D * S.shd, su = SUN * U, sn = MOON * N, lm = LMP * (U * .36 + N * .34 + D * .16), g = SUN * D * S.shd * (.35 + .65 * w('clear')), q_, g0 = D * (1 - LMP) * (.05 + .1 * SUN), e, z, bb = LMP * (N * .5 + U * .34 + D * .16), a0 = RM[0] / 255 + fl * .1, a1 = RM[1] / 255 + fl * .1, a2 = RM[2] / 255 + fl * .14, k1, d;
  for (i = 0; i < 256; i++) { d = i / 256 * PI; d = d > PI / 2 ? d - PI : d; BT[i] = bb * (sm(1.35 - M.abs(d) / .13) + .4 * sm(1.4 - M.abs(d - .4) / .05) + .4 * sm(1.4 - M.abs(d + .4) / .05) + .3 * sm(1.4 - M.abs(d - .9) / .05) + .3 * sm(1.4 - M.abs(d + .9) / .05)) + g0 * (sm(1.4 - M.abs(d + .1) / .06) + sm(1.4 - M.abs(d - .8) / .05)); BG[i] = BT[i] * .86; BB_[i] = BT[i] * .6;
    if (g > .02) for (e = 0; e < 3; e++) for (z = 0; z < 4; z++) { q = g * sm(1.25 - M.abs(d - BAND[e] - (z - 1.5) * .11) / .062) * (e & 1 ? .8 : 1); if (q > 0) { BT[i] += HUE[z][0] * q; BG[i] += HUE[z][1] * q; BB_[i] += HUE[z][2] * q; } } }
  j = 256 / PI;
  for (i = 0; i < RN; i++) { p = RP[i]; q = (RA[i] - TH) * j; q_ = ((q | 0) + 65536) & 255; b = RB[i]; l = lm * RL[i]; o = i * 3; d = RS[o] * sd * .26 + RS[o + 1] * su * .4 + RS[o + 2] * sn * .12; k1 = RF[i] ? 1 - .13 * sd : 1; q = RCO[o] * (a0 * k1 + d + l + b * BT[q_]); fb[p] = q > 255 ? 255 : q; q = RCO[o + 1] * (a1 * k1 + d * (.95 - .2 * U) + l * .72 + b * BG[q_]); fb[p + 1] = q > 255 ? 255 : q; q = RCO[o + 2] * (a2 * k1 + d * (.85 - .35 * U + .3 * N) + l * .36 + b * BB_[q_]); fb[p + 2] = q > 255 ? 255 : q; }
}
function props() {
  var i, x, y, q, c, a, sw = S.bl;
  /* locker under the window with a paraffin stove, kettle and logbook */
  rect(26, 48, 25, 2, R('#fff2dc')); rect(27, 50, 23, 7, R('#6cb4cc')); rect(27, 50, 23, 1, R('#4c8cac')); vl(38, 51, 6, R('#4c8cac')); vl(27, 51, 6, R('#8ccce0')); vl(39, 51, 6, R('#8ccce0')); rect(35, 53, 2, 1, R('#f0c060')); rect(40, 53, 2, 1, R('#f0c060')); hl(28, 57, 22, R('#a49888'));
  rect(29, 46, 7, 2, R('#e8b048')); hl(30, 45, 5, R('#a87438')); hl(31, 44, 3, '#74c8ff', .9); px(32, 44, '#c8f0ff');
  rect(29, 40, 7, 4, R('#e86454')); hl(30, 39, 5, R('#f08c74')); rect(30, 40, 2, 3, R('#f8a088')); px(36, 41, R('#e86454')); px(37, 40, R('#e86454')); px(32, 38, R('#5c4c5c')); hl(30, 37, 5, R('#5c4c5c')); vl(29, 38, 2, R('#5c4c5c')); vl(35, 38, 2, R('#5c4c5c'));
  for (i = 0; i < 9; i++) { q = wr(t * .5 + i / 9 * 3, 3); hl(M.round(38 + q * 1.3 + 1.3 * M.sin(q * 2.6 + t * .3)), M.round(39 - q * 6), q > 1.6 ? 3 : q > .6 ? 2 : 1, R('#ffffff', .8), .8 * (1 - q / 3)); }
  rect(41, 46, 8, 2, R('#fffdf2')); vl(45, 46, 2, R('#c8bca8')); hl(41, 47, 8, R('#d8543c'), .35); hl(42, 46, 2, R('#a0a8b8'));
  /* oil can on the floor */
  rect(107, 52, 7, 5, R('#e8b048')); rect(108, 51, 5, 1, R('#ffdc88')); vl(108, 52, 5, R('#ffe8a0')); vl(113, 52, 5, R('#b07c38')); hl(107, 57, 7, R('#a49484')); line(114, 53, 118, 48, R('#e8b048')); rect(110, 49, 1, 2, R('#b07c38'));
  /* weather glass on the right-hand post: its needle knows what is coming */
  x = POST[POST.length - 1]; y = 21; disc(x, y, 3, R('#e0a444')); disc(x, y, 2, R('#fffdf4')); a = S.nd; line(x, y, M.round(x + 2 * M.sin(a)), M.round(y - 2 * M.cos(a)), R('#c83c38'));
  /* the bell on its bracket */
  q = M.round(sw * 2); hl(116, 32, 8, R('#5c84a0')); vl(116, 33, 2, R('#5c84a0')); rect(121, 33, 1, 1, R('#5c84a0')); c = [2, 3, 3, 3, 4]; for (i = 0; i < 5; i++) { x = 121 + M.round(q * i / 5); hl(x - (c[i] >> 1), 34 + i, c[i], R('#eab44c')); px(x - (c[i] >> 1), 34 + i, R('#ffe49c')); } hl(119 + q, 39, 5, R('#c08838')); px(121 + M.round(q * 1.4), 40, R('#8c5c30'));
}
var GL = ['#1c7c8c', '#3ca4a8', '#74ccc4', '#b4ece0', '#f0fffa'], BR = ['#94602c', '#c08838', '#e8b44c', '#ffdc84', '#fff4c0'], LA = [0, .2, .44, .74, .95, 1], LCO = ['#ffffff', '#ffecb0', '#ffe898', '#ffe48c', '#fff4b8', '#ffffff'], RG = [], RBc = [], LCc = [];
function lens() {
  var i, p, a, q, v, k, c, n, j = 8 / (2 * PI), on = sm(LMP), u, u2, w_, bk, tr, al, y;
  for (i = 0; i < 5; i++) { c = C(GL[i]); q = .62 + .1 * N; RG[i] = [c[0] * (RM[0] / 255 * (1 - q) + q), c[1] * (RM[1] / 255 * (1 - q) + q), c[2] * (RM[2] / 255 * (1 - q) + q)]; RBc[i] = mx(R(BR[i], .8), BR[i], .35 * on); if (fl > .02) RG[i] = mx(RG[i], '#fff4dc', fl * .45); } for (i = 0; i < 6; i++) LCc[i] = C(LCO[i]);
  /* the burner on its stalk, standing still inside */
  c = R('#c08838', .8); rect(CX, 30, 1, 14, c); rect(CX - 1, 29, 3, 2, c); rect(CX - 1, 24, 3, 5, mx(R('#f4f4e8', .8), '#ffffff', on));
  for (i = 0; i < LN; i++) { p = LPp[i]; k = LPk[i]; u = LPu[i]; u2 = u * u; w_ = (PI / 4) * LPr[i] * M.sqrt(1 - u2);
    /* a panel at angle a: on the near side it stands at PI - phi, on the far side at phi; both travel, opposite ways */
    a = (PI - LPf[i] - TH) * j + .5; a = a - M.floor(a / 8) * 8; n = a | 0; q = a - n; if (q > .5) q = 1 - q; q *= w_;
    y = p / (W * 3) | 0; if (k === 0) { v = LPt[i] * 5; v = v < 0 ? 0 : v > 4 ? 4 : v | 0; c = RBc[v]; fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; continue; }
    if (q < .62) { c = RBc[(u < -.2 ? 3 : u > .6 ? 1 : 2) - (y > 14 && y < 38 ? 0 : 1)]; fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; continue; }
    if (k === 4 && M.abs(u) * (LPr[i] + .5) > LPr[i] - 1.5) continue;
    bk = (LPf[i] - TH) * j + .5; bk = bk - M.floor(bk); if (bk > .5) bk = 1 - bk; bk = bk * w_ < .6 ? 1 : 0;
    /* every other panel is a shade lighter; the two that send the beams carry the brightest glints */
    v = k === 1 ? 3 : k === 2 ? .8 : k === 3 ? 2.3 : 1; v += (n & 1 ? -.35 : .25) + (n & 3 ? 0 : .8) + (u > -.72 && u < -.5 ? 1.1 : 0) - (u2 > .74 ? .9 : 0); v = v < 0 ? 0 : v > 4 ? 4 : v | 0; c = RG[v];
    al = k === 4 ? .3 : k === 3 ? .46 : k === 1 ? .78 : .7; if (bk) al = al * .6 + .25, c = RG[0];
    tr = 1 - al; fb[p] = fb[p] * tr + c[0] * al; fb[p + 1] = fb[p + 1] * tr + c[1] * al; fb[p + 2] = fb[p + 2] * tr + c[2] * al;
    v = LPc[i]; if (v && v < 5 && !(n & 3)) v++; if (v && on > .02) { al = LA[v] * on; c = LCc[v]; tr = 1 - al; fb[p] = fb[p] * tr + c[0] * al; fb[p + 1] = fb[p + 1] * tr + c[1] * al; fb[p + 2] = fb[p + 2] * tr + c[2] * al; } }
  pedestal();
}
function pedestal() {
  var i, x, a, y, c = R('#4c94ac', .7), hi = R('#84c8d8', .7), lo = R('#346c88', .6), g = R('#e8b44c', .8), g2 = R('#a87434', .7);
  /* rollers under the turntable */
  rect(CX - 13, 46, 27, 2, R('#5c6478', .7)); for (i = 0; i < 12; i++) { a = i * PI / 6 + TH * 2.2; if (M.cos(a) < .1) continue; x = M.round(CX - 13 * M.sin(a)); rect(x, 46, 2, 2, R('#9ca4b0', .9)); } hl(CX - 14, 48, 29, g);
  rect(CX - 10, 49, 21, 9, c); vl(CX - 10, 49, 9, hi); vl(CX - 9, 49, 9, hi); vl(CX + 9, 49, 9, lo); vl(CX + 10, 49, 9, lo);
  rect(CX - 12, 58, 25, 2, hi); rect(CX - 13, 60, 27, 1, lo); hl(CX - 11, 57, 23, g2);
  /* works behind a glass door: one great wheel, its pinion above right */
  rect(CX - 7, 49, 11, 8, R('#24506c', .5)); wheel(CX - 3, 53, 3, S.ge, 8, g, g2); wheel(CX + 2, 50, 1, -S.ge * 2.4, 3, R('#ffe49c', .8), g2);
  /* and the weight in its shaft */
  rect(CX + 5, 49, 3, 8, R('#24506c', .5)); y = 49 + M.round(S.wg * 4); if (y > 49) vl(CX + 6, 49, y - 49, R('#c8ccd0', .8)); rect(CX + 5, y, 3, 4, R('#f0f0e8', .8)); hl(CX + 5, y + 3, 3, R('#98a0ac', .8));
}
function wheel(x, y, r, a, n, c, d) { var i, u, v, q; for (v = -r; v <= r; v++) for (u = -r; u <= r; u++) { q = u * u + v * v; if (q > r * r + r * .6) continue; if (q > (r - .7) * (r - .7)) { i = wr((M.atan2(v, u) - a) / (2 * PI) * n, 1); px(x + u, y + v, i < .5 ? c : d); } else px(x + u, y + v, q < 1 ? d : c); } }
function lite(cx, cy, rx, ry, g, r1, g1, b1) { if (g < .02) return; var ya = M.max(0, M.ceil(cy - ry)), yb = M.min(H - 1, M.floor(cy + ry)), xa = M.max(0, M.ceil(cx - rx)), xb = M.min(W - 1, M.floor(cx + rx)), x, y, d, v, i, q, f = fb; for (y = ya; y <= yb; y++) { v = (y - cy) / ry; v *= v; for (x = xa, i = (y * W + xa) * 3; x <= xb; x++, i += 3) { d = (x - cx) / rx; d = 1 - d * d - v; if (d <= 0) continue; d *= d * g * 255; q = f[i] + d * r1; f[i] = q > 255 ? 255 : q; q = f[i + 1] + d * g1; f[i + 1] = q > 255 ? 255 : q; q = f[i + 2] + d * b1; f[i + 2] = q > 255 ? 255 : q; } } }

/* ---------- time ---------- */
var NEED = { clear: .9, partly: .6, windy: -.2, cloudy: .1, fog: .3, rain: -.7, downpour: -1.1, hail: -.4, sleet: -.8, snow: -.5, lightning: -1.4, storm: -2 };
function fresh(pg, hr) {
  var s = { w: new Float64Array(12), h: [1e-9, 1e-9, 1e-9], pg: pg, tw: 99.1, cl: 1e-9, sw: 2.3, wv: 1e-9, th: .3 + 1e-9, ge: 1e-9, wg: .2 + 1e-9, rw: 0, m: [], sh: [54.01, -20.01, 118.01], gu: -60.01, gt: 9.1, fq: 2.5, fa: 1e-9, fn: 0, cv: 1e-9, sl: 1e-9, ha: 1e-9, wt: 1e-9, be: 1e-9, sheet: 1e-9, fz: 1e-9, ms: 1e-9, tc: 1e-9, nd: NEED[pg] + 1e-9, bl: 1e-9, shd: 1 - 1e-9, bs: 1e-9, bx: -99.1, fr: new Float64Array(5), rn: [], bu: [], bt: .41, bk: 0, rf: 1.1 }, i;
  for (i = 0; i < 12; i++) s.w[i] = i === iW[pg] ? 1 : 0; s.h[hr] = 1; for (i = 0; i < CL_.length; i++) s.m.push(CL_[i][1] === pg ? CL_[i][2] + 1e-6 : 131.01); for (i = 0; i < 7; i++) s.rn.push({ x: hs(i * 7) * 126 + .01, y: hs(i * 5) * 40 + .01, v: 8.01, on: false, n: i }); for (i = 0; i < 3; i++) s.bu.push({ a: 9.01, k: 0, n: i, x: 40.01 });
  if (/cloudy|rain|downpour|sleet|snow/.test(pg)) { s.sh[1] = 34.01; s.sh[0] = -30.01; } if (pg === 'fog') { s.sh[1] = 26.01; s.sh[0] = 160.01; s.sh[2] = 160.01; } if (pg === 'storm') { s.sh[0] = -30.01; s.sh[2] = 160.01; s.sh[1] = 40.01; } return s;
}
function go(k, to, up, dn, dly, first) { if (first) S[k] = to + 1e-9; else if (S[k] < to) { if (S.tw > dly) S[k] = M.min(to, S[k] + dt / up); } else S[k] = M.max(to, S[k] - dt / dn); }
var MIST = { fog: .7, rain: .75, downpour: .5, sleet: .9, snow: .35 }, WETS = { rain: .8, downpour: 1, storm: 1, sleet: .35, hail: .15 }, FALLS = ['rain', 'downpour', 'snow', 'sleet', 'hail'];
function blend(o, f) { var i, j, v, e, r = 1e-7, g = 1e-7, b = 1e-7, q; for (i = 0; i < 12; i++) if ((v = WT[i])) { e = f(SC[PN[i]]); for (j = 0; j < 3; j++) if ((q = HW[j] * v)) { r += e[j][0] * q; g += e[j][1] * q; b += e[j][2] * q; } } o[0] = r; o[1] = g; o[2] = b; }
function fS0(e) { return [e.sk[0][0], e.sk[1][0], e.sk[2][0]]; } function fS1(e) { return [e.sk[0][1], e.sk[1][1], e.sk[2][1]]; } function fS2(e) { return [e.sk[0][2], e.sk[1][2], e.sk[2][2]]; } function fQ(e) { return e.sq; } function fR(e) { return e.sr; }
function weather(pg, hr, first) {
  var i, n, q, sum = 1e-9, e; if (S.pg !== pg) { S.pg = pg; S.tw = 0; } S.tw += dt; q = dt / 10;
  for (i = 0; i < 12; i++) { S.w[i] = PN[i] === pg ? M.min(1, S.w[i] + q) : M.max(0, S.w[i] - q); sum += S.w[i]; } for (i = 0; i < 12; i++) WT[i] = S.w[i] / sum;
  for (i = 0; i < 3; i++) S.h[i] = clamp(S.h[i] + (i === hr ? dt : -dt) / 9, 0, 1); q = S.h[0] + S.h[1] + S.h[2]; D = sm(S.h[0] / q); U = sm(S.h[1] / q); N = sm(S.h[2] / q); q = D + U + N; D /= q; U /= q; N /= q; HW[0] = D; HW[1] = U; HW[2] = N;
  go('cv', pg === 'snow' ? 1 : 0, 14, 13, 5, first); go('sl', pg === 'sleet' ? 1 : 0, 12, 12, 5, first); go('ha', pg === 'hail' ? 1 : 0, 12, 12, 5, first); go('wt', WETS[pg] || 0, 10, 15, 4, first); go('be', pg === 'downpour' ? 0 : WETS[pg] || 0, 11, 15, 4, first); go('sheet', pg === 'downpour' ? 1 : pg === 'storm' ? .3 : 0, 10, 9, 5, first); go('fz', pg === 'snow' ? 1 : 0, 14, 12, 6, first); go('ms', MIST[pg] || 0, 12, 14, 4, first); go('tc', pg === 'lightning' ? 1 : 0, 10, 9, 1, first);
  for (i = 0; i < 5; i++) { q = pg === FALLS[i] ? 1 : pg === 'storm' && i === 0 ? .8 : 0; if (first) S.fr[i] = q; else if (S.fr[i] < q) { if (S.tw > 3) S.fr[i] = M.min(q, S.fr[i] + dt / 9); } else S.fr[i] = M.max(q, S.fr[i] - dt / 7); }
  LMP = WD = HZE = SUN = MOON = 0; for (i = 0; i < 12; i++) if ((q = WT[i])) { e = SC[PN[i]]; LMP += q * (e.l[0] * D + e.l[1] * U + e.l[2] * N); WD += q * e.w; HZE += q * e.z; SUN += q * e.u; MOON += q * e.m; }
  chop = clamp((WD - .34) * 1.45, 0, 1); blend(SK[0], fS0); blend(SK[1], fS1); blend(SK[2], fS2); blend(WQ, fQ); blend(RM, fR);
  NLT = clamp(U * .9 + N + D * (LMP - .1), 0, 1); HZC = mx(SK[1], SK[2], .55); LC = {}; RC = {}; RIM = N > .5 ? C('#d0e0ff') : mx(SK[2], '#fff0b8', .4); WHT = mx(mx(SK[2], '#ffffff', .82), WQ, .22 * N);
  if (pg === 'storm' || pg === 'lightning') { S.fq -= dt; if (S.fq <= 0) { S.fn++; S.fq = 5.1 + hs(S.fn * 7) * 2; S.fa = .95; } } S.fa = M.max(0, S.fa - dt); q = S.fa > .6 ? (.95 - S.fa) / .35 : S.fa / .6; fl = sm(q) * (w('lightning') + w('storm') * .35); var sf = storm_(S, pg === 'lightning', dt, t); if (sf.on && pg !== 'storm') fl = sf.flash; if (fl > .02) { SK[2] = mx(SK[2], '#fff8f0', fl * .4); SK[1] = mx(SK[1], '#e8e4ff', fl * .16); }
}
function run(pg, hr, first) {
  var i, q, b, a; S.cl += dt * (.5 + WD * 3); S.sw += dt * (.85 + .5 * chop); S.wv += dt * (.8 + chop); TH = S.th = wr(S.th + dt * (2 * PI / 24), 2 * PI);
  /* the weight sinks for 38 s and drives the works; then the winding engine lifts it in 5 s */
  if (S.rw) { S.wg -= dt / 5; S.ge -= dt * 3.4; if (S.wg <= 0) { S.wg = 0; S.rw = 0; } } else { S.wg += dt / 38; S.ge += dt * .55; if (S.wg >= 1) S.rw = 1; }
  for (i = 0; i < CL_.length; i++) { b = CL_[i]; q = S.m[i]; if (b[1] === pg) { if (q > 130) q = -38; S.m[i] = q + clamp(b[2] - q, -9 * dt, 9 * dt); } else if (q < 131) S.m[i] = q + 11 * dt; }
  for (i = 0; i < 3; i++) { q = SHP[i].v * (1 + WD * .4); a = pg === 'lightning' || (i !== 1 && /fog|storm|downpour|sleet/.test(pg)); b = S.sh[i]; if (b > -20 && b < 130) S.sh[i] = b + q * dt * (a ? 2 : 1); else if (!a) { b = S.sh[i] = q > 0 ? -18 : 128; } if (S.sh[i] < -20.5) S.sh[i] = -21; }
  if (/clear|partly|windy|cloudy/.test(pg) && hr < 2 || S.gu > -47 && S.gu < 140) { if (S.gu > 139) { S.gu = -60; S.gt = 11; } if (S.gu <= -47) { S.gt -= dt; if (S.gt < 0) S.gu = -46; } else S.gu += dt * (8 + WD * 5); }
  q = NEED[pg]; S.nd += (q - S.nd) * M.min(1, dt * .25); S.bl = M.sin(t * 2.1) * clamp(WD * 1.1 - .2, 0, 1) * (.55 + .45 * M.sin(t * .37)); q = w('partly'); S.shd = 1 - q * .75 * sm(n1(t / 6.5, 77) * 2.4 - .75);
  if (S.be > .05) for (i = 0; i < 7; i++) { b = S.rn[i]; if (b.on) { b.y += dt * b.v * (.45 + n1(b.y / 5, b.n)); if (b.y > YB[M.min(127, b.x | 0)] + 12) b.on = false; } else if (hs(b.n * 1.7 + M.floor(t)) < S.be * .5) { b.on = true; b.n += 7; b.x = hs(b.n * 3.1) * 126; b.y = M.max(1, YT[b.x | 0]) + hs(b.n) * 12; b.v = 9 + 11 * hs(b.n * 5); } }
  if (pg === 'storm' || pg === 'windy') { S.bt -= dt; if (S.bt <= 0) { S.bt = pg === 'storm' ? 1.5 + .8 * hs(M.floor(t)) : 4.5 + 3 * hs(M.floor(t)); b = S.bu[S.bk % 3]; b.a = 0; b.k = S.bk % 2; b.n = S.bk * 1.37 % 50; b.x = [40, 60, 34][(S.bk >> 1) % 3]; S.bk++; } } for (i = 0; i < 3; i++) S.bu[i].a += dt;
}
W3.add({ id: 'lamproom', name: 'Lamp Room', how: 'The glass top of a lighthouse with nobody in it: a tall barrel of prisms turns on its clockwork and sends bars of light over floor, posts and sea, while twelve kinds of weather break on the reef, run down the panes and burst over the headland',
  ev: [],
  draw: function (c, o) {
    var pg = o.page || (o.wx === 'storm' ? 'storm' : o.wx === 'snow' ? 'snow' : o.wx === 'rain' ? 'rain' : o.wind >= 19 ? 'windy' : o.wx === 'cloudy' ? 'cloudy' : 'clear'), hr = HOUR[o.tod] || 0, first = !c.st.lamp2, i; if (!SC[pg]) pg = 'clear';
    t = c.t; dt = M.min(.1, c.dt || 0); if (!RN) build(); if (first) c.st.lamp2 = fresh(pg, hr); S = c.st.lamp2; weather(pg, hr, first); run(pg, hr, first);
    sky(); sea(); for (i = 1; i < 4; i++) ship(i % 3); land(); reef(); gulls(); fog(); falling(); storms(); gallery(); glassy(); room(); beams(); props(); lens();
    lite(CX, 26, 30, 24, LMP * (.12 * N + .08 * U + .04 * D + .05 * w('fog')), 1, .8, .5);
  }
});
