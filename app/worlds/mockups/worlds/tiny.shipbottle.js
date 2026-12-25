/* ship in a bottle, without people: a huge glass bottle on its side in a carved cradle on a captain's desk; inside it a small real sea with its own weather.
   Fixed place inside: rocky island with a striped lighthouse and a cottage at the left, open water, a red three-master (cream and red sails) that tacks and turns right round.
   Fixed place outside: small harbour window above the neck, cork with red sealing wax, desk lamp with a green glass shade, brass sextant, rolled charts, a compass whose needle swings, a shell on the sill.
   Sun sets and moon stands low over the open water in the bottle; the window shows the same weather, the lighthouse beam runs over the desk.
   Animals: a thumb-sized whale, five fish, three gulls that live on the rocks. */
var PG = ['clear', 'partly', 'windy', 'cloudy', 'fog', 'rain', 'downpour', 'hail', 'sleet', 'snow', 'lightning', 'storm'];
function tab(s) { return s.trim().split(/\s*\|\s*/).map(function (r) { return r.split(/\s+/).map(function (h) { return C('#' + h).slice(); }); }); }
/* one entry per scene: day dusk night. 0-2 sky top, middle, low; 3 far sea, 4 near sea, 5 deep; 6 shade light, 7 lit light; 8 cloud light, 9 cloud dark; 10 crest */
var TB = [
  tab('2f8cf0 4c5cb4 142878|4a9cf0 2c6c88 1c3c70|1c78e0 a03458 083c58|b0b8ca 686488 343c68|dce4e4 d4a090 546088|84aed0 2c5474 243c68|4c6c7c 3c2858 122c40|5ca4e8 3c5898 20408c|8890a0 445464 343c54|b4c4e4 4858b4 3848a4|7a78d8 482464 241858|4c5c78 282840 141c3c'),
  tab('6cc0fc e09c98 2c54b0|90ccf8 a0b490 3c689c|50b4f8 ec6444 187484|c8ced8 988898 505a84|e8eeea ecbc9c 7080a0|a8cad8 5c98a4 3c6490|648890 604478 1c505c|a8d4f8 9c9cc0 4874bc|a4acb4 708084 505e74|d0dcf0 9490e0 607ccc|b8a0e0 b04c78 503890|748494 4c444c 2c4060'),
  tab('d0f0f8 ffd088 74a8e8|e8f4f0 ffe498 90b8d8|c0f0f0 ffc040 6cc8b8|e8e6e4 f8b490 8890b0|f2f4ee fadcb0 98a8bc|c0d4d8 a0d4c4 84acc0|90b0a8 c88ca8 4c9890|f0f8fc ffec90 b8dcff|c4c8c4 d4c494 909ca8|f0f4fa ffc4d8 b8c8fc|ffe0b8 ff9868 b878c0|ece8b4 f89048 80a8a8'),
  tab('38a4dc d8987c 4878c4|50a0dc a8ac88 5488b8|2890d4 d87050 3898a0|94a8b8 9c8894 5c6c90|d0dcdc dcb49c 8494b0|6890a4 548890 4c7898|4c8488 705080 2c7074|70b0e0 a8a4a8 6c9cd8|7c8c98 748080 5c7080|88a8d4 a09cdc 7894dc|a094d4 ac6480 70509c|4c6c7c 64505c 345464'),
  tab('38d0d4 6474b8 2c70bc|48b8e0 388894 3474a4|20bcc8 943c68 188088|80a8b0 606c8c 446084|a8c8c8 b49090 64809c|4c90a0 286c80 2c6088|3c8c84 4c4884 186068|5cc8e8 4c74b0 3c78c0|6c8c94 486070 446070|5c94c8 586cc4 4868c0|7c98d4 6c4888 484490|4c8c8c 445c74 2a6470'),
  tab('1468b8 303880 163c80|2058b4 184868 1a4470|0c5ca0 48205c 0c4860|4c7488 384064 2a3c60|70a0a4 786880 445c7c|2c6480 14405c 1c3c64|205c64 2a2854 0e3a44|2c78c4 243c7c 1c4488|44606c 283c4c 2a4050|2c5ca0 2c3880 2a3e8c|4858a8 382860 2a2a60|204858 1c2434 102c40'),
  tab('d8e4ff 9484b8 6478c8|dce8ff 8c98a0 6c84c0|dceeff b86478 5890a8|d8dce8 9c94ac 6c78a8|e4ecec c8a498 8494b4|b8ccdc 6888a0 6480b0|a0bcc0 8068a0 4c848c|dcecff 888cb4 6c8cd0|bcc4d0 7c8890 6c7c94|dce4f8 8c90d8 7c90dc|b8acE4 9c5c88 6c58a0|a4b0bc 6c6070 4c6480'),
  tab('fffcec ffd49c d4e4ff|fffaec ffeCa8 d4e4ff|fffcf0 ffa860 c0f4f4|fcfaf8 fcc8a4 a8b4dc|fcfcf8 ffe0bc b8c8e4|e8f4f8 b0dcd4 a4c8e4|d0e8e4 d8a4bc 7cc4c0|ffffff fff0a8 dcf0ff|e8ecec dcccA4 b0bcc8|ffffff ffd4e0 dce4ff|ffecd0 ffa884 d0a0e4|e8e8cc ffa860 a4c8c8'),
  tab('ffffff ffe0b8 9cb8f0|ffffff ffecb8 a4c0e8|ffffff ffb468 80d0c8|e4e6ec dca8a0 6c7498|f4f6f2 f8d8b8 98a8c0|e8f0f6 a0ccc8 7494bc|88a4a8 8c6c98 34747c|e0ecfc d8c8c0 88acec|bcc2c8 909c9c 6c788c|e8eef8 c4b4f0 94a8ec|fffaf0 ffc8a0 b8a4f0|94a0a8 7c605c 4c6478'),
  tab('a8c8f0 a47c9c 3c5ca0|94b4e4 647c88 34588c|88c4ec a04858 1c6478|a4acbc 6c6480 3c4468|ccd6d8 cca49c 607090|5c7090 28505e 223a5c|4c6470 40305c 163c48|80a4d4 5c6c98 3454a0|828a98 505e68 3c4658|b0bedc 6c70c0 4c60b4|6474b4 50346c 282458|48566c 2c2838 182440'),
  tab('f4ffff ffe4c0 b4dcff|fcffff fff4c8 b4dcf4|ffffff ffd090 a0f4e8|dce8ec e4b8b0 90a4c4|f0f8f4 f4d8c4 b0c0d0|c4dce4 88c0c4 6cb0bc|b4d4cc a88cb8 58aca4|ffffff f4ecc8 b8e0ff|ccd8d8 a8b4b0 8ca0ac|f4faff d8d4ff b8ccff|e4d8fc f0a090 a488d0|d0dcd4 c09480 7ca8ac')];
var NC = TB.length;
/* levels per scene */
var LV = {
  am: [0.9, 1, 2.5, 0.6, 0.2, 0.8, 1, 1.3, 1.6, 0.35, 0.06, 4.3], sh: [0.1, 0.1, 0.6, 0, 0, 0.1, 0.1, 0.25, 0.4, 0, 0, 0.5], sp: [1, 0.85, 1.7, 0.6, 0.15, 0.7, 0.3, 0.8, 0.5, 0.1, 0, 0.8],
  bl: [0.55, 0.5, 1, 0.35, 0.06, 0.4, 0.15, 0.6, 0.5, 0.15, 0, 1.15], fm: [0.12, 0.1, 0.75, 0, 0, 0.05, 0.1, 0.2, 0.3, 0, 0, 1],
  rc: [0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0], oc: [0, 0, 0, 1, 0.3, 0.14, 1, 0.55, 1, 0.8, 0, 0.6], cu: [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], wi: [0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], th: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0], ms: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
  fg: [0, 0, 0, 0, 1, 0.12, 0.18, 0, 0.12, 0.08, 0, 0], ra: [0, 0, 0, 0, 0, 0.8, 1, 0, 0.12, 0, 0, 0.75], hl: [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], sl: [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], fk: [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0],
  sn: [0, 0, 0, 0, 0, 0, 0, 0, 0.42, 1, 0, 0], ic: [0, 0, 0, 0, 0, 0, 0, 0, 1, 0.5, 0, 0], hp: [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], fe: [0, 0, 0, 0, 0, 0, 0, 0, 0.22, 1, 0, 0], mi: [0, 0, 0, 0, 1, 0.22, 0.4, 0, 0.35, 0, 0, 0.1], wt: [0, 0, 0, 0, 0, 0.6, 1, 0, 0.5, 0, 0, 1],
  up: [0, 0, 0, 0, 0, 0.6, 3, 0, 0, 0, 0, 0.5], fl: [0, 0, 0, 0, 0, 0, 0, 0, 0.35, 1, 0, 0] };
/* wait, seconds up, seconds down */
var LT = { am: [0.5, 10, 9], sh: [0.5, 10, 9], sp: [0.5, 8, 8], bl: [0.5, 7, 7], fm: [2, 9, 7], oc: [0.3, 9, 9], rc: [0.3, 9, 9], cu: [0.5, 10, 9], wi: [0.5, 9, 9], th: [0.5, 11, 10], ms: [0.3, 10, 10], fg: [0.5, 11, 11], ra: [3.4, 8.5, 7], hl: [3.4, 8, 5], sl: [3.4, 8, 6], fk: [3.4, 8, 5.5], sn: [6, 13, 13], ic: [6, 11, 9], hp: [5, 9, 7], fe: [6, 13, 12], mi: [2, 11, 11], wt: [4.5, 9, 13], up: [5, 14, 14], fl: [6, 13, 12] };
var LK = Object.keys(LV);
/* sails: courses, topsails, topgallants, spanker, jibs */
var SAILS = [[1, 1, 1, 1, 1], [1, 1, 1, 1, 1], [1, 1, 0, 0, 1], [1, 1, 0, 1, 1], [1, 1, 1, 1, 1], [1, 1, 0, 1, 0], [0, 0, 0, 0, 1], [0, 1, 1, 0, 1], [0, 1, 0, 0, 1], [0, 0, 0, 1, 1], [1, 1, 1, 1, 1], [0, 0.8, 0, 0, 0.7]];
function planOf(sc) { return SAILS[sc]; }

/* ---- the bottle ---- */
var BCY = 28;
var BF = function (x, y) { var b = rbox(x, y, 47.5, BCY, 46, 25.5, 19), n = rbox(x, y, 97, BCY, 13.5, 7.5, 2), s = Math.min(25.5 - Math.abs(y - BCY) - Math.max(0, x - 78) * 1.08, 105 - x, x - 55); return Math.max(b, n, s); };
var NZ = (function () { var n = new Float32Array(256 * 64), x, y, i, o = [], q; for (i = 0; i < 14; i++) o.push([1 + Math.floor(hsh(i * 3.1) * 9), 1 + Math.floor(hsh(i * 5.3) * 5), hsh(i * 7.7) * 6.283, 0.6 + 0.5 * hsh(i * 9.1)]);
  for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { q = 0; for (i = 0; i < 14; i++) q += Math.sin((x * o[i][0] / 256 + y * (i & 1 ? 1 : -1) * o[i][1] / 64) * 6.283185 + o[i][2]) * o[i][3]; n[y * 256 + x] = clamp(0.5 + q / 9, 0, 1); } return n; })();
function nz(x, y) { return NZ[((y | 0) & 63) * 256 + ((x + 8192 | 0) & 255)]; }
var FBZ = W * H, RIM = [], GLS = [], GRN = [], FERN = [], MISTP = [], SLAP = [], INX0 = new Uint8Array(H), INX1 = new Uint8Array(H);
(function () {
  var x, y, d, gx, gy, L, sx, sy, p, a, b, g;
  for (y = 0; y < H; y++) { INX0[y] = 127; INX1[y] = 0; for (x = 0; x < W; x++) { d = BF(x + 0.5, y + 0.5); p = y * W + x; if (d > -0.5) { if (x < INX0[y]) INX0[y] = x; if (x > INX1[y]) INX1[y] = x; }
    if (d > -0.5 && d < 2.4) { gx = BF(x + 1, y + 0.5) - BF(x, y + 0.5); gy = BF(x + 0.5, y + 1) - BF(x + 0.5, y); L = Math.hypot(gx, gy) || 1; sx = Math.round(x + gx / L * (2.6 - d) * 2.1); sy = Math.round(y + gy / L * (2.6 - d) * 2.1); if (y < 43 && BF(sx + 0.5, sy + 0.5) > 2.4) RIM.push(p * 3, (sy * W + sx) * 3); }
    if (d > -0.5) {
      /* thick glass: green shell, thicker at the foot of the bottle on the left; g light green, negative = dark green line */
      a = d - (x < 7 ? 1.6 : 0); g = a < 0.6 ? 0.85 : a < 1.7 ? 0.62 : a < 2.8 ? -0.42 : a < 3.8 ? 0.2 : 0; if (x > 86 && y > 18 && y < 38 && d >= 2.8) g = 0; if (g) GRN.push(p * 3, g);
      /* highlights: a long curved one on top, a bent bar near the shoulder, a soft line below, one on the neck */
      b = 0; if (Math.abs(d - 5) < 0.95 && y < 24 && x > 9 && x < 84) b = (x < 34 ? 0.42 : x < 38 ? 0 : x < 70 ? 0.3 : x < 73 ? 0 : 0.3) * smooth01(x, 9, 18) * (1 - smooth01(x, 76, 84));
      if (y > 40 && Math.abs(d - 4) < 0.7 && x > 14 && x < 80) b = 0.2; if (x > 90 && x < 105 && y > 21 && y < 24) b = y === 22 ? 0.6 : 0.2; if (x < 9 && Math.abs(d - 5.5) < 0.7 && y > 15 && y < 40) b = 0.26;
      if (b > 0.03) GLS.push(p * 3, b, x);
      if (d < 15 && y < 41) MISTP.push(p * 3, clamp(1.12 - d / 15, 0, 1), nz(x * 1.1, y * 0.9));
      if (d > 1.5 && d < 7.5 && x > 70 && x < 91 && y > 7 && y < 46) SLAP.push(x, y, d, hsh(Math.floor((x + y * 0.3) / 2) * 3.7)); } } }
  /* frost ferns: arched stems with side leaves, grown in from the rim; each pixel knows when it appears */
  function stem(x, y, an, len, cu, t0, dt, lv) { var n = 0, a = an, q; while (n < len) { FERN.push(Math.round(x), Math.round(y), t0 + dt * n / len, lv ? 0.72 : 0.95); if (lv === 0 && n > 1 && n % 3 === 0) { q = (1 - n / len) * len * 0.42 + 1; stem(x, y, a + 0.95, q, cu * 0.5, t0 + dt * n / len, dt * 0.35, 1); stem(x, y, a - 0.95, q, cu * 0.5, t0 + dt * n / len, dt * 0.35, 1); } x += Math.cos(a); y += Math.sin(a); a += cu; n++; } }
  [[4, 40, -0.5, 13, 0.03, 0.05], [9, 48, -0.95, 12, 0.05, 0.2], [20, 52, -1.2, 8, 0.05, 0.3], [91, 38, -2.9, 6, -0.04, 0.1], [70, 52, -1.9, 7, -0.05, 0.35], [88, 15, 2.7, 9, 0.05, 0.25], [80, 6, 2.3, 9, -0.06, 0.4], [62, 3, 1.8, 6, 0.08, 0.55], [30, 4, 0.9, 6, 0.05, 0.6]].forEach(function (s) { stem(s[0], s[1], s[2], s[3], s[4], s[5], 0.45, 0); });
  FERN = FERN.filter(function (v, i) { var b = i - i % 4; return BF(FERN[b] + 0.5, FERN[b + 1] + 0.5) > 0; });
})();
RIM = new Int32Array(RIM); GLS = new Float32Array(GLS); GRN = new Float32Array(GRN); FERN = new Float32Array(FERN); MISTP = new Float32Array(MISTP); SLAP = new Float32Array(SLAP);

/* ---- the room: painted once for day, dusk and night ---- */
var ROOM = [], RL = [], DESK = [], WX0 = 97, WX1 = 127, WY1 = 16, CMX = 114.5, CMY = 58.5, LAMPX = 119;
var SEXT = [ /* brass sextant: frame like a slice of cake on its toothed arc, index arm, telescope across; b light, B mid, D dark, k black, o mirror */
  '.......bB......', '.kk....bB......', '.kkbbbbbbbbbo..', '.kkBBBBBBBBBo..', '......bB.B.....', '.....bB..DB....', '.....bB..DbB...', '....bB...DbB...', '....bBBBBBDbB..', '...bB.....DbB..', 'bb.bB.....DBbBb', '.bbbb......Dbb.', '..DDbbbbbbbbDD.', '....DDDDDDDD...'];
var SHELL = ['....pp..', '..pPpp..', '.pPwpPp.', 'pPwwwpPp', '.ppPPpp.'];
(function () {
  var hues = [
    { w: ['#f6cfae', '#fbdcc0', '#fde8d0'], d: ['#8cc8c4', '#6cb0b4', '#569aa4'], c: ['#f0a07c', '#d87c60', '#b45c58'], k: ['#f4c490', '#e0a070', '#c07c5c'], f: ['#fffaf0', '#e8dccc', '#c8b4b0'], e: '#fff4e0', m: ['#ffe890', '#f0b848', '#b47840'], x: ['#ff8c80', '#e84858', '#b02c4c'], p: ['#fff8e4', '#ecd8b8', '#c8a890'], s: ['#ffc8b8', '#f89890', '#fff4ec'], n: '#50406c' },
    { w: ['#8c4c74', '#a85c78', '#c87474'], d: ['#7c70a0', '#5c5088', '#463e74'], c: ['#f08c58', '#b85450', '#743c5c'], k: ['#ffb878', '#d08058', '#8c5058'], f: ['#e8a890', '#b87484', '#805074'], e: '#ffc890', m: ['#ffe088', '#e89848', '#8c5050'], x: ['#ff8468', '#d03c50', '#802848'], p: ['#ffdcb0', '#d89c8c', '#8c6078'], s: ['#f8a890', '#c86c80', '#ffd8b8'], n: '#38244c' },
    { w: ['#28285c', '#303468', '#3c4078'], d: ['#46669c', '#345084', '#263c6c'], c: ['#8078b0', '#5c5490', '#3c3870'], k: ['#a894b8', '#7c6c9c', '#544c80'], f: ['#7c84b8', '#545c94', '#383c70'], e: '#a8c0f8', m: ['#d8c890', '#a08870', '#5c5070'], x: ['#c85c80', '#8c3464', '#542450'], p: ['#b8b8d8', '#8080b0', '#50548c'], s: ['#a88cb8', '#785c98', '#c8c0e0'], n: '#1c1840' }];
  var keep = Uint8Array.from(fb), x, y, h, p, i, m = new Float32Array(FBZ), dk = new Uint8Array(FBZ);
  function mk(x, y, w, h) { for (var j = y; j < y + h; j++) for (var i = x; i < x + w; i++) if (i >= 0 && i < W && j >= 0 && j < H) { m[j * W + i] = 1; dk[j * W + i] = 0; } }
  function R(x, y, w, h, c) { rect(x, y, w, h, c); mk(x, y, w, h); }
  function S(A, X, Y, P) { for (var j = 0; j < A.length; j++) for (var i = 0; i < A[j].length; i++) { var c = P[A[j].charAt(i)]; if (c) R(X + i, Y + j, 1, 1, c); } }
  for (h = 0; h < 3; h++) { var u = hues[h], a; for (p = 0; p < FBZ; p++) { m[p] = clamp(0.5 - BF(p % W + 0.5, (p / W | 0) + 0.5), 0, 1); dk[p] = p >= 46 * W && m[p] > 0.9 ? 1 : 0; }
    for (y = 0; y < 46; y++) hl(0, y, W, y < 20 ? mix(u.w[0], u.w[1], y / 20) : mix(u.w[1], u.w[2], (y - 20) / 26));
    /* desk: far edge behind the bottle, near edge at the bottom; the bottle's soft shadow */
    for (y = 46; y < H; y++) hl(0, y, W, y < 47 ? mix(u.d[0], u.e, 0.35) : y < 51 ? u.d[0] : y < 57 ? mix(u.d[0], u.d[1], 0.6) : y < 62 ? u.d[1] : u.d[2]);
    for (y = 53; y < 61; y++) for (x = 6; x < 92; x++) { a = (1 - Math.pow(Math.abs(x - 48) / 44, 4)) * (1 - Math.abs(y - 55.5) / 6); if (a > 0) px(x, y, u.d[2], 0.6 * a); }
    /* window frame and sill */
    R(94, 0, 3, 17, u.f[1]); vl(96, 0, 16, u.f[2]); vl(94, 0, 17, u.f[0]); R(92, 16, 36, 1, u.f[0]); R(92, 17, 36, 1, u.f[1]); hl(93, 18, 35, mix(u.w[1], u.f[2], 0.6)); m[17 * W + 92] = 1;
    S(SHELL, 118, 11, { p: u.s[0], P: u.s[1], w: u.s[2] });
    /* cork, sealing wax with two drips over the glass lip */
    R(104, 22, 7, 13, u.k[1]); rect(104, 22, 7, 3, u.k[0]); rect(104, 32, 7, 3, u.k[2]); [[106, 26], [108, 29], [105, 30]].forEach(function (q) { px(q[0], q[1], u.k[2]); px(q[0] + 1, q[1], u.k[2]); });
    R(111, 21, 5, 15, u.x[1]); rect(111, 21, 5, 3, u.x[0]); rect(111, 33, 5, 3, u.x[2]); vl(115, 23, 12, u.x[2]); R(108, 21, 3, 2, u.x[0]); R(108, 26, 3, 2, u.x[1]); R(109, 31, 2, 4, u.x[1]); R(116, 24, 1, 9, u.x[2]); rect(112, 26, 2, 4, u.x[0]);
    /* desk lamp: brass foot and stem; its green glass shade is painted live */
    R(LAMPX - 5, 51, 11, 2, u.m[1]); hl(LAMPX - 4, 50, 9, u.m[0]); m[50 * W + LAMPX] = 1; mk(LAMPX - 4, 50, 9, 1); hl(LAMPX - 5, 53, 11, u.m[2]); mk(LAMPX - 5, 53, 11, 1); R(LAMPX, 43, 2, 7, u.m[1]); vl(LAMPX, 43, 7, u.m[0]);
    S(SEXT, 94, 40, { b: u.m[0], B: u.m[1], D: u.m[2], k: u.n, o: u.e });
    /* two rolled charts */
    R(86, 58, 20, 2, u.p[0]); R(86, 60, 20, 1, u.p[1]); R(86, 61, 20, 1, u.p[2]); R(105, 58, 2, 4, u.p[1]); rect(106, 59, 1, 2, u.p[2]); R(95, 58, 2, 4, u.x[1]); R(89, 55, 14, 1, u.p[0]); R(89, 56, 14, 1, u.p[0]); R(89, 57, 14, 1, u.p[2]); R(102, 55, 2, 3, u.p[1]); px(103, 56, u.p[2]);
    /* compass in its round brass box */
    for (y = 53; y < 64; y++) for (x = 105; x < 125; x++) { a = Math.hypot((x + 0.5 - CMX) / 8.6, (y + 0.5 - CMY) / 4.6); if (a < 1) R(x, y, 1, 1, a > 0.78 ? (y < CMY - 1 ? u.m[0] : u.m[1]) : u.p[0]); a = Math.hypot((x + 0.5 - CMX) / 8.6, (y - 0.7 - CMY) / 4.6); if (a < 1 && y > CMY && Math.hypot((x + 0.5 - CMX) / 8.6, (y + 0.5 - CMY) / 4.6) >= 1) R(x, y, 1, 1, u.m[2]); }
    /* cradle: two carved saddles, scrolled horns, a gold inlay, joined by a long rail */
    R(20, 58, 52, 2, u.c[1]); hl(20, 58, 52, u.c[0]); hl(20, 60, 52, u.c[2]);
    [18, 62].forEach(function (q, n) { for (x = q - 3; x < q + 17; x++) { var c = x - q - 6.5, e = Math.abs(c), out = n ? c : -c, top = 52 - Math.max(0, out - 2) * 0.5; top = Math.round(e > 8 ? 49 + (e - 8) : top); var bot = e < 4 ? 60 - Math.round((4 - e) * 0.5) : 62; if (e > 8) bot = 53; if (e > 9 && out < 0) continue; if (e > 8 && out < 0) { top = 53; bot = 56; } if (bot <= top) continue; R(x, top, 1, bot - top, u.c[1]); rect(x, top, 1, 1, u.c[0]); if (c > 6 && e <= 8) rect(x, top + 1, 1, bot - top - 1, u.c[2], 0.6); if (e < 4) px(x, bot - 1, u.c[2]); } for (i = -3; i < 4; i++) px(q + 6 + i, 56 - (Math.abs(i) < 2 ? 1 : 0), u.m[0]); px(q + 6, 57, u.m[0]); });
    ROOM.push(Uint8Array.from(fb)); }
  fb.set(keep); for (p = 0; p < FBZ; p++) { x = p % W; y = p / W | 0; if (x >= WX0 && y < WY1 && !(m[p] >= 1 && dk[p] === 0 && y >= 11 && x > 117 && isShell(x - 118, y - 11))) continue; if (m[p] > 0.01) RL.push(p * 3, m[p]); if (dk[p]) DESK.push(p); }
  function isShell(i, j) { return SHELL[j] && SHELL[j].charAt(i) && SHELL[j].charAt(i) !== '.'; }
})();
RL = new Float32Array(RL); DESK = new Int32Array(DESK);

/* ---- the island: a = grass, b grass shade, c d rock, m sunlit rock, e f white and red bands, g j their shade, h iron, i wall, k roof top, w window ---- */
var ISC = ['#6cc46c', '#48a064', '#a8a0b8', '#747096', '#fff6ec', '#f0605c', '#d8c4cc', '#50405c', '#f8e0b8', '#c04858', '#604868', '#388858', '#e0d4d0'].map(function (h) { return C(h).slice(); }), ISLIT = [[0.8, 0.5, 0.5], [0.3, 0.1, 0.2], [0.6, 0.45, 0.4], [0.2, 0.1, 0.15], [0.9, 0.6, 0.6], [0.8, 0.5, 0.5], [0.3, 0.2, 0.2], [0.4, 0.3, 0.3], [0.7, 0.5, 0.4], [0.7, 0.4, 0.4], [0.3, 0.2, 0.2], [0.4, 0.2, 0.3], [0.95, 0.8, 0.7]];
var ISY = 11, ISL = (function () { var R = [
  '..................................',
  '...........aa.....................',
  '.........aaaaaa...................',
  '..........h..h....................',
  '..........h..h....................',
  '.........aaaaaa...................',
  '..........eegg....................',
  '..........eegg....................',
  '..........eegg....................',
  '..........ffjj....................',
  '..........ffjj....................',
  '.........effjjg...................',
  '.........eeeggg...................',
  '.........eeeggg.......kk..........',
  '.........fffjjj....jjjjjjj........',
  '......mm.fffjjj...jjjjjjjjj.......',
  '....mmmccfffjjjd...iiiwiii........',
  '...mmccccceegggdmm.iwiiiwi.m......',
  '..mccccdcceeggdmcaaabbaaabmcd.....',
  '.mcccdddccccddccccmccdccccccdd....',
  '.mccddcdcccdddcccccddccmccddcdd...',
  'mccdddccmccddccmccdddcccccdddccd..',
  'mcddddccccdddcccccdddcccdddddcccd.',
  'cddddccccdddddcccddddccddddddccdd.',
  'cddddcccddddddccdddddccddddddccddd'], o = [], M = { a: 0, b: 1, c: 2, d: 3, e: 4, f: 5, g: 6, h: 7, i: 8, j: 9, k: 10, l: 11, w: 7, m: 12 }, x, y, ch; for (y = 0; y < R.length; y++) for (x = 0; x < R[y].length; x++) { ch = R[y].charAt(x); if (ch === '.') continue; var c = M[ch], up = y ? R[y - 1].charAt(x) : '.', s = up === '.' || up === '' ? 1 : ch === 'm' ? 0.75 : (ch === 'a' || ch === 'b') ? 0.62 : ch === 'j' && x > 15 ? 0.9 : (y > 13 && 'cd'.indexOf(ch) >= 0 && (y < 2 || (R[y - 2].charAt(x) || '.') === '.')) ? 0.55 : 0; if (y < 5) { c = y < 3 ? 5 : 7; s = y === 1 ? 1 : 0; } if (y === 5) { c = 10; s = 0; } o.push((y + ISY) * W + x + 2, c, s * (0.75 + 0.25 * hsh(x * 3.3 + y)), ch === 'w' ? 1 : y === 3 || y === 4 ? 2 : 0); } for (y = 3; y < 5; y++) for (x = 13; x < 15; x++) o.push((y + ISY) * W + x, 7, 0, 2); return new Float32Array(o); })();
var LHX = 14, LHY = 15;

/* ---- the ship: built from its lines for every heading, so that it can really turn round.
   Heading 0 = to the right, PI/2 = towards us, PI = to the left. Buffer: waterline row 42, middle column 39 ---- */
/* 1-3 hull light, mid, dark; 4 cream; 5 gold; 6 bottom; 7,8 mast and yard; 9-11 cream sail; 12 rope; 13 window; 14 deck; 15 iron; 16 lantern; 17 snow; 18 ice; 19-21 red sail; 22 slush */
var BW = 78, BH = 56, LX = 39, LY = 42, SB = new Uint8Array(BW * BH), NCOL = 23;
var SHC = ['#000000', '#ff6c5c', '#e44c54', '#a83458', '#fff0cc', '#ffc850', '#4c9c98', '#a8705c', '#744860', '#fffaf0', '#f2e0cc', '#d8bcc0', '#5c4460', '#5c4468', '#f0c08c', '#4c4060', '#c8c0d0', '#ffffff', '#c8ecff', '#ff6858', '#e04850', '#b03454', '#c8d4dc'].map(function (h) { return C(h).slice(); });
var SHLIT = [[0, 0, 0], [1, 1, 0.8], [0.6, 0.45, 0.4], [0.2, 0.1, 0.15], [0.9, 0.8, 0.7], [1, 1, 0.8], [0.4, 0.2, 0.2], [0.8, 0.8, 0.5], [0.2, 0.1, 0.1], [1, 1, 0.95], [0.75, 0.6, 0.6], [0.35, 0.15, 0.3], [0.4, 0.4, 0.4], [0.3, 0.3, 0.3], [0.9, 0.8, 0.6], [0.4, 0.4, 0.4], [0.6, 0.6, 0.6], [1, 0.8, 0.8], [0.9, 0.8, 0.8], [1, 0.9, 0.85], [0.75, 0.5, 0.5], [0.35, 0.15, 0.3], [0.7, 0.6, 0.6]];
var SHA = new Float32Array(NCOL).fill(1); SHA[12] = 0.5;
function sb(x, y, v) { x = Math.round(x); y = Math.round(y); if (x >= 0 && x < BW && y >= 0 && y < BH) SB[y * BW + x] = v; }
function sbl(x0, y0, x1, y1, v) { var n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1), i; for (i = 0; i <= n; i++) sb(x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n, v); }
var ROWC = [5, 1, 2, 4, 4, 2, 3, 6, 6, 6, 6];
function railAt(u) { return u < -0.52 ? 9 : u > 0.72 ? 7 : 6; }
function hullDraw(ch, sh) {
  var n = 60, i, u, r, y, rail, hl2, b, xm, dx, x0, x1, x, c, v, dir = sh >= 0 ? 1 : -1, end = Math.abs(sh);
  for (i = 0; i <= n; i++) { u = (i / n * 2 - 1) * dir; rail = railAt(u);
    for (y = -rail; y < 5; y++) { hl2 = y < 0 ? 19.5 + (u > 0 ? -y * 0.18 : 0) : 19 - y * 1.1; b = 5.2 * (u > 0.2 ? 1 - Math.pow((u - 0.2) / 0.8, 2) : u < -0.7 ? 1 - (-0.7 - u) * 0.6 : 1) * (y < 0 ? 1 : 1 - y * 0.14); xm = u * hl2 * ch; dx = b * end; x0 = Math.round(LX + xm - dx); x1 = Math.round(LX + xm + dx);
      r = y + 6; v = r < 0 ? (y === -rail ? 5 : y === -rail + 1 ? 1 : 2) : u > 0.72 && y < -5 ? (y === -rail ? 5 : 1) : u < -0.52 && y === -6 ? 5 : ROWC[r]; if (y > -5 && y < 0 && Math.abs(u) > 0.94 && dir * u > 0) v = v === 4 ? 4 : 3;
      for (x = x0; x <= x1; x++) { if (x < 0 || x >= BW) continue; c = v; if (end > 0.45 && x > LX + xm + dx * 0.35 && v !== 5 && v !== 6) c = v === 1 ? 2 : v === 2 ? 3 : v === 4 ? 10 : v; SB[(LY + y) * BW + x] = c; } } }
}
function hullTrim(ch, sh, cold) { if (ch > 0.35 || ch < -0.35) ports(ch + 1e-9, sh, ch >= 0 ? 1 : -1, ch > 0.8 || ch < -0.8 ? 2 : 1); if (sh < -0.5) greatCabin(ch); if (sh > 0.8) stem(ch); if (cold > 0.05) snowRail(ch, cold); }
/* gun ports along the side, cabin windows */
function ports(ch, sh, near, w) { var i, x, j; for (i = 0; i < 9; i++) { x = LX + (i < 6 ? -6.5 + i * 4.2 : -17.5 + (i - 6) * 3) * ch - 5 * sh * near; for (j = 0; j < w; j++) sb(x + j, i < 6 ? LY - 3 : LY - 7, 13); } }
/* seen from behind: the great cabin; from the front: the stem */
function greatCabin(ch) { var x = LX - 19.5 * ch, i; for (i = -3; i < 4; i++) { sb(x + i, LY - 7, i & 1 ? 13 : 4); sb(x + i, LY - 6, i & 1 ? 13 : 4); sb(x + i, LY - 9, 5); sb(x + i, LY - 4, 5); } }
function stem(ch) { var x = LX + 19 * ch, y; for (y = -7; y < 3; y++) sb(x, LY + y, y < -5 ? 5 : 8); }
function snowRail(ch, cold) { var i, u; for (i = 0; i < 40; i++) { u = i / 39 * 2 - 1; if (hsh(i * 1.7) < cold * 1.1) sb(LX + u * 19.8 * ch, LY - railAt(u) - 1, 17); } }
/* one square sail; the yard is braced, the cloth bellies towards N */
function sq(mx, y0, h, hw, set, sb0, cb, bel, fl, limp, red) {
  var L = red ? 19 : 9, n = h * set, N = Math.round(n), w = Math.max(1.2, hw * Math.abs(sb0)), j, i, t, b, x0, x1, x, v, c; if (set < 0.14) { for (x = Math.round(mx - w); x <= Math.round(mx + w); x++) sb(x, y0, (x & 3) === 1 ? L + 2 : L + 1); sbl(mx - w - 0.6, y0 - 1, mx + w + 0.6, y0 - 1, 8); return; }
  for (j = 0; j < N; j++) { t = (j + 0.5) / Math.max(N, h * 0.5); b = (bel * Math.sin(3.1416 * Math.min(1, t * 0.94 + 0.03)) + fl * t) * cb; x0 = Math.round(mx - w - j * 0.08 + b); x1 = Math.round(mx + w + j * 0.08 + b); for (x = x0; x <= x1; x++) { v = (x - x0) / Math.max(1, x1 - x0); c = v > 0.82 ? 2 : v > 0.58 ? 1 : 0; if (limp > 0.4 && (x - x0) % 3 === 2) c = Math.min(2, c + 1); if (j === N - 1 && c === 0) c = 1; if (x >= 0 && x < BW && y0 + j >= 0) SB[(y0 + j) * BW + x] = L + c; } }
  sbl(mx - w - 0.6, y0 - 1, mx + w + 0.6, y0 - 1, 8);
}
var MST = [[-12, 27, 0.86], [0.5, 31, 1], [12.5, 29, 0.95]];
function mastDraw(k, s, ch, sh, br) {
  var M = MST[k], mx = LX + M[0] * ch, top = LY - M[1], q = s.sail, P = s.L, a = br + s.hd, sb0 = Math.sin(a), cb = Math.cos(a), bel = 2.6 * Math.min(1, P.bl * 1.6), fl = P.bl > 0.7 ? 0.7 * Math.sin(s.t * 5 + k) * (P.bl - 0.7) : 0, lp = 1 - Math.min(1, P.bl * 5), y, o = k === 1 ? 0 : k === 2 ? 1 : 3;
  for (y = top; y < LY - 5; y++) sb(mx, y, y < top + 9 ? 8 : 7);
  if (k === 0) { sbl(mx, LY - 19, LX - 19.5 * ch, LY - 22, 8); sbl(mx, LY - 10, LX - 21.5 * ch, LY - 10, 7); if (q[3] > 0.05) for (y = 0; y < 11; y++) { var xe = LX - (19.2 + y * 0.2) * ch, w = (xe - mx) * q[3], i, m = Math.abs(w), g = w > 0 ? 1 : -1, bb = 1.6 * Math.sin((y + 0.5) / 11 * 3.14) * sh * Math.min(1, P.bl * 1.5), y1 = LY - 20.5 + y - 0; for (i = 1; i < m; i++) if (y > 0 || i > m * 0.4) sb(mx + g * i + bb, y1 + 0.5, i > m * 0.7 ? 19 : i > 2 ? 20 : 21); } else sbl(mx - 1 * (ch < 0 ? -1 : 1), LY - 19, mx - 1 * (ch < 0 ? -1 : 1), LY - 11, 20); }
  else sq(mx, LY - 15 + (k === 2 ? 1 : 0), k === 2 ? 5 : 6, 6.6 * M[2], q[0], sb0, cb, bel, fl, lp, false);
  sq(mx, LY - 22 + o, k ? 5 : 4, 5.6 * M[2], q[1], sb0, cb, bel * 0.9, fl, lp, true); sq(mx, LY - 27 + o, 3, 4.4 * M[2], q[2], sb0, cb, bel * 0.6, fl, lp, false);
  if (P.sn > 0.25) { for (y = -5; y < 6; y++) { if (hsh(y * 3.7 + k) < P.sn) { sb(mx + y * Math.abs(sb0), LY - 17 + (k === 2 ? 1 : 0) - (k ? 0 : -8), 17); if (y > -5 && y < 5) sb(mx + y * Math.abs(sb0), LY - 24 + o, 17); } } }
  if (P.ic > 0.2 && q[0] < 0.2 && k) for (y = -6; y < 7; y += 3) for (w = 0; w < Math.round((1 + ((y + 6) * 7 % 3)) * P.ic); w++) sb(mx + y * Math.abs(sb0), LY - 13 + w, 18);
}
function jibs(s, ch, sh) {
  var P = s.L, q = s.sail[4], j, xs, xl, w, i, g = ch < 0 ? -1 : 1, bel = 2.2 * Math.min(1, P.bl * 1.5);
  if (q > 0.05) { for (j = 0; j < 15; j++) { xs = 13 + (j + 1) * 0.93; xl = 14.2 + j * 0.25 + (j > 10 ? (j - 10) * 1.6 : 0); w = (xs - xl) * q; for (i = 0; i <= w * Math.abs(ch); i++) sb(LX + xs * ch - i * g + bel * Math.sin(j / 15 * 3.1) * sh, LY - 26 + j, i > w * 0.6 ? 10 : i < 1 ? 11 : 9); } } else sbl(LX + 21 * ch, LY - 16, LX + 26 * ch, LY - 12, 10);
}
function dressShip(s) {
  var ch = Math.cos(s.hd), sh = Math.sin(s.hd), br = (sh < 0 ? -0.96 : 0.96) * ch, P = s.L, i; SB.fill(0);
  /* standing rigging, bowsprit */
  sbl(LX + 0.5 * ch, LY - 30, LX + 12.5 * ch, LY - 22, 12); sbl(LX - 12 * ch, LY - 26, LX, LY - 19, 12); sbl(LX - 12 * ch, LY - 26, LX - 20 * ch, LY - 9, 12); sbl(LX + 12.5 * ch, LY - 28, LX + 28 * ch, LY - 12, 12);
  function spar() { sbl(LX + 18 * ch, LY - 7, LX + 28 * ch, LY - 12, 7); sbl(LX + 18 * ch, LY - 6, LX + 25 * ch, LY - 10, 8); }
  if (sh <= 0) { spar(); jibs(s, ch, sh); mastDraw(2, s, ch, sh, br); mastDraw(1, s, ch, sh, br); mastDraw(0, s, ch, sh, br); { hullDraw(ch + 1e-9, sh + 1e-9); hullTrim(ch, sh, P.sn); } }
  else { mastDraw(0, s, ch, sh, br); mastDraw(1, s, ch, sh, br); if (sh > 0.4) { { hullDraw(ch + 1e-9, sh + 1e-9); hullTrim(ch, sh, P.sn); } mastDraw(2, s, ch, sh, br); jibs(s, ch, sh); } else { mastDraw(2, s, ch, sh, br); jibs(s, ch, sh); { hullDraw(ch + 1e-9, sh + 1e-9); hullTrim(ch, sh, P.sn); } } spar(); }
  /* stern lantern */
  i = LX - 20.5 * ch; if (sh < 0.6) { sb(i, LY - 10, 15); sb(i, LY - 11, 16); sb(i, LY - 12, 16); sb(i + 1, LY - 11, 16); sb(i + 1, LY - 12, 16); sb(i, LY - 13, 15); sb(i + 1, LY - 13, 15); }
  if (P.hp > 0.05) for (i = 0; i < 30; i++) if (hsh(i * 5.7) < P.hp * 0.7) { sh = i / 29 * 2 - 1; sb(LX + sh * 19 * ch, LY - railAt(sh) - 1, 17); }
}

/* ---- clouds, laid out by hand; tones 4 light .. 0 foot ---- */
function art(R) { var o = [], y, x; for (y = 0; y < R.length; y++) for (x = 0; x < R[y].length; x++) if (R[y].charAt(x) !== '.') o.push(x, y, +R[y].charAt(x)); return new Float32Array(o); }
var CU1 = art([
  '.............4444................', '...........44444443..............', '......444..444444433..444........', '....44444444443333334444443......', '..4444444334443333344444333332...', '.444443333334333333333333332222..', '44443332223333322233333322222222.', '.3222222222222222222222222222222.', '....11111111111111111111111......']);
var CU2 = art(['......4444.........', '....44444433.......', '..4444433333.443...', '.44443333334443332.', '3333222333332222222', '.22222222222222222.', '...111111111111....']);

/* ---- colours of this frame ---- */
var CUR = []; for (var q0 = 0; q0 < NC; q0++) CUR.push(new Float64Array(3)); var AMB = [new Float64Array(3), new Float64Array(3), new Float64Array(3)], LIT = [new Float64Array(3), new Float64Array(3), new Float64Array(3)], HW = new Float64Array(3), DC = new Float64Array(30 * 3), SHP = new Float64Array(NCOL * 3), ISP = new Float64Array(13 * 3), SF = new Float64Array(W + 4), WHITE = [255, 255, 255];
function hues(s) { var n, h, z, a, c, r, g, b, i, u; for (n = 0; n < NC; n++) { r = g = b = 1e-7; for (h = 0; h < 3; h++) { if (HW[h] < 0.001) continue; if (n === 6 || n === 7) { c = n === 6 ? AMB[h] : LIT[h]; c[0] = c[1] = c[2] = 1e-7; } for (z = 0; z < 12; z++) { a = s.w[z]; if (a < 0.001) continue; u = TB[n][z][h]; if (n === 6 || n === 7) { c[0] += u[0] * a; c[1] += u[1] * a; c[2] += u[2] * a; } a *= HW[h]; r += u[0] * a; g += u[1] * a; b += u[2] * a; } } CUR[n][0] = r; CUR[n][1] = g; CUR[n][2] = b; }
  for (i = 0; i < 30; i++) { a = Math.min(1, i / 11); a = a < 0.12 ? 0 : a; for (h = 0; h < 3; h++) DC[i * 3 + h] = CUR[4][h] + (CUR[5][h] - CUR[4][h]) * a; } }
/* a colour standing in the light: L = share of direct light by day, dusk, night */
function lit(c, L, out, o) { var i, j, w, l, r = 1e-7, g = 1e-7, b = 1e-7; for (i = 0; i < 3; i++) { w = HW[i]; if (w < 0.001) continue; l = L[i]; w /= 255; r += w * c[0] * (AMB[i][0] * (1 - l) + LIT[i][0] * l); g += w * c[1] * (AMB[i][1] * (1 - l) + LIT[i][1] * l); b += w * c[2] * (AMB[i][2] * (1 - l) + LIT[i][2] * l); } out[o] = r; out[o + 1] = g; out[o + 2] = b; }
function bl(i, r, g, b, a) { fb[i] += (r - fb[i]) * a; fb[i + 1] += (g - fb[i + 1]) * a; fb[i + 2] += (b - fb[i + 2]) * a; }
function dot(x, y, c, a) { x = Math.floor(x); y = Math.floor(y); if (x < 1 || x > 106 || y < 1 || y > 54) return; bl((y * W + x) * 3, c[0], c[1], c[2], a === undefined ? 1 : a); }

/* ---- state ---- */
function sceneOf(o) { var n = PG.indexOf(o.page); return n >= 0 ? n : o.wx === 'storm' ? 11 : o.wx === 'snow' ? 9 : o.wx === 'rain' ? 5 : o.wind >= 20 ? 2 : o.wx === 'cloudy' ? 3 : 0; }
function setup(c, o) {
  var s = c.st.shipb = { t: 1e-9, sc: sceneOf(o), hr: o.tod === 'dusk' ? 1 : o.tod === 'night' ? 2 : 0, ch: 99.5, hc: 99.5, w: new Float64Array(12), w0: new Float64Array(12), h: new Float64Array(3), h0: new Float64Array(3), L: {}, sail: null, wp: 1.5, wf: 1e-9, dr: 20.5, rp: 1e-9, fp: 1e-9, hy: 42 + 1e-9, tl: 1e-9, lamp: 1e-9, dl: 1e-9, bow: -1.5, wet: 1e-9, spl: 9.5, sy: 1e-9, was: 1e-9, wx: 40.5, wd: 1.0000001, wy: 1e-9, wt: 1, blow: false, fa: 1e-9, fx: 14.5, fy: 7.5, hd: 1e-9, hv: 1e-9, goal: 0, tt: 9.5, cx: 66.5 + (sceneOf(o) === 10 ? 3.5 : 1e-9), sl: 99.5, sg: 4.5, sh: 10.5, gt: 25.5, cn: 0.3, cv: 1e-9, thw: 1e-9 }, i;
  s.w[s.sc] = s.w0[s.sc] = 1; s.h[s.hr] = s.h0[s.hr] = 1; LK.forEach(function (k) { s.L[k] = LV[k][s.sc] + 1e-9; }); s.sail = planOf(s.sc).map(function (v) { return v + 1e-9; }); s.lamp = lampOn(s) ? 1 : 1e-9; s.dl = deskOn(s) ? 1 : 1e-9; return s;
}
function lampOn(s) { return s.hr > 0 || s.sc === 4 || s.sc === 11 || s.sc === 6; }
function deskOn(s) { return s.hr === 2 || s.sc === 11 || s.sc === 6 || s.hr === 1 && (s.sc === 4 || s.sc === 5 || s.sc === 8); }
function state(k, c, o) {
  var s = c.st.shipb || setup(c, o), dt = k.dt, sc = sceneOf(o), hr = o.tod === 'dusk' ? 1 : o.tod === 'night' ? 2 : 0, i, q, n, a, T, L, v, p, odd; s.t = k.t;
  if (sc !== s.sc) { if (s.wet > 5 && s.sc > 4 && s.sc < 9 && sc < 2 && hr === 0) s.bow = 1e-9; else if (sc > 1) s.bow = s.bow > 5 ? 90 : -1.5; s.sc = sc; s.ch = 1e-9; } if (hr !== s.hr) { s.hr = hr; s.hc = 1e-9; }
  s.ch += dt; s.hc += dt; s.wet = sc > 4 && sc < 9 ? Math.min(20, s.wet + dt) : Math.max(0, s.wet - dt * 0.6);
  q = 1 - Math.exp(-dt * 0.5); for (i = 0; i < 12; i++) { s.w0[i] += ((i === sc ? 1 : 0) - s.w0[i]) * q; s.w[i] += (s.w0[i] - s.w[i]) * q; } for (i = 0; i < 3; i++) { s.h0[i] += ((i === hr ? 1 : 0) - s.h0[i]) * q; s.h[i] += (s.h0[i] - s.h[i]) * q; HW[i] = s.h[i]; }
  L = s.L; for (i = 0; i < LK.length; i++) { n = LK[i]; T = LV[n][sc]; if (T === L[n]) continue; a = LT[n]; if (s.ch < (T < L[n] ? Math.min(a[0], 0.6) : a[0])) continue; v = L[n]; p = Math.max(0.35, Math.max.apply(null, LV[n])); if (T > v) L[n] = Math.min(T, v + dt * p / a[1] * (0.45 + 1.1 * Math.min(1, (T - v) / p + 0.25))); else L[n] = Math.max(T, v - dt * p / a[2] * (0.4 + 1.1 * Math.min(1, (v - T) / p + 0.25))); }
  s.wp += dt * (0.55 + 0.3 * Math.min(1.4, L.bl) - 0.2 * L.ms); s.wf += dt * (3 + 9 * L.sp); s.dr += dt * (0.7 + 5 * Math.max(0, L.bl - 0.3)); s.rp += dt * (48 + 26 * L.ra); s.fp += dt * (6.5 + 4 * L.bl);
  v = lampOn(s); if (Math.min(s.ch, s.hc) > 2.5) s.lamp = clamp(s.lamp + (v ? dt : -dt) / 1.8, 0, 1); v = deskOn(s); if (Math.min(s.ch, s.hc) > 3.5) s.dl = clamp(s.dl + (v ? dt : -dt) / 1.6, 0, 1); if (s.bow >= 0) { s.bow += dt; if (s.bow > 100) s.bow = -1.5; }
  /* sails are set and taken in slowly, one row after the other */
  p = planOf(sc); for (i = 0; i < 5; i++) if (s.ch > 1.5 + i * 0.8) s.sail[i] += clamp(p[i] - s.sail[i], -dt * 0.24, dt * 0.24);
  /* going about: every half minute the ship turns right round; before a thunderstorm or a gale she lies with her bow to the right */
  s.tt += dt; odd = s.goal & 1; if (s.tt > (sc > 9 ? (odd ? 9 : 1e9) : 27)) { s.tt = 0; s.goal++; } if (s.hd > 6.283185 && s.goal > 1) { s.hd -= 6.283185; s.goal -= 2; }
  s.hv += (clamp((s.goal * PI - s.hd) * 0.8, -0.6, 0.6) - s.hv) * (1 - Math.exp(-dt * 1.4)); s.hd += s.hv * dt; v = 65.2 + 1.3 * Math.cos(s.hd) + 3.5 * L.th; s.cx += clamp(v - s.cx, -dt * 0.6, dt * 0.6);
  /* gulls set out; compass needle swings with the ship below the glass */
  s.gt += dt; if (s.gt > 34 && sc < 4 && hr < 2) s.gt = 0; s.cv += ((-0.5 + 0.55 * Math.sin(s.t * 0.23) + 0.5 * L.am * Math.sin(s.t * 1.1) * 0.35 - s.cn) * 5 - s.cv * 0.9) * dt; s.cn += s.cv * dt;
  hues(s); return s;
}
function lightX(s) { return 58 + 13 * Math.sin(s.t * 0.22); }

/* ---- sky ---- */
function skyFill() { var y, x, i, f, A, B, r, g, b; for (y = 1; y < 46; y++) { f = Math.min(2, Math.floor(Math.max(0, Math.min(y, 31) - 2) / 29 * 11) / 10 * 2) + 1e-9; if (f < 1) { A = CUR[0]; B = CUR[1]; } else { A = CUR[1]; B = CUR[2]; f -= 1; } r = A[0] + (B[0] - A[0]) * f; g = A[1] + (B[1] - A[1]) * f; b = A[2] + (B[2] - A[2]) * f; i = (y * W + INX0[y]) * 3; for (x = INX0[y]; x <= INX1[y]; x++, i += 3) { fb[i] = r; fb[i + 1] = g; fb[i + 2] = b; } } }
function glow(X, Y, R, c, a) { if (a < 0.01) return; var x, y, d, i, x0 = Math.max(1, Math.ceil(X - R)), x1 = Math.min(118, X + R), y1 = Math.min(54, Y + R), R2 = R * R; for (y = Math.max(1, Math.ceil(Y - R)); y <= y1; y++) for (x = x0; x <= x1; x++) { d = 1 - ((x - X) * (x - X) + (y - Y) * (y - Y)) / R2; if (d > 0) { d = d * d * a; i = (y * W + x) * 3; fb[i] += (c[0] - fb[i]) * d; fb[i + 1] += (c[1] - fb[i + 1]) * d; fb[i + 2] += (c[2] - fb[i + 2]) * d; } } }
var ORBX = 32.5;
function heavens(s) {
  var w = HW, P = s.L, op = clamp(1 - P.rc * 0.8 - P.oc * 1.3 - P.ms - P.fg - P.th, 0, 1), i, x, y, sy, a, su = clamp(1 - P.rc - Math.max(0, P.oc - 0.32) * 2.3 - P.fg - P.ms, 0, 1);
  if (w[2] > 0.3 && op > 0.05) for (i = 0; i < 40; i++) { x = 8 + Math.floor(hsh(i * 3.3 + 2) * 92); y = 4 + Math.floor(hsh(i * 8.1 + 4) * 21); dot(x, y, [220, 230, 255], op * smooth01(w[2], 0.3, 1) * (0.35 + 0.5 * hsh(i * 1.9)) * (x < 62 && y < 18 ? 0.6 : 1)); }
  if (w[1] > 0.02) { glow(ORBX, 31, 30, CUR[7], 0.62 * w[1] * (0.35 + 0.65 * su)); sy = -16 * w[0] + 29 * w[1] + 42 * w[2]; a = su * Math.min(1, w[1] * 8) * (1 - P.th); if (a > 0.03) ell(ORBX, sy, 4.3, 4.3, '#fffadc', a); }
  if (w[2] > 0.02) { sy = 22 + 22 * (1 - smooth01(w[2], 0, 0.95)); a = su * smooth01(w[2], 0.1, 0.6) * (1 - P.th); if (a > 0.03) { glow(ORBX, sy, 13, [190, 214, 255], 0.5 * a); ell(ORBX, sy, 3.6, 3.6, '#f8f8ec', a); dot(31, sy - 1, [206, 214, 226], a); dot(33, sy + 1, [216, 222, 232], a); } }
}
function showCloud(A, X, Y, w, a, cs) { var i, x, y, c; X = Math.round(X); for (i = 0; i < A.length; i += 3) { x = X + (w < 0 ? -A[i] : A[i]); y = Y + A[i + 1]; if (x < 2 || x > 110) continue; c = A[i + 2] * 3; bl((y * W + x) * 3, cs[c], cs[c + 1], cs[c + 2], a); } }
var CS = new Float64Array(15);
function tones() { for (var i = 0; i < 5; i++) for (var j = 0; j < 3; j++) CS[i * 3 + j] = CUR[9][j] + (CUR[8][j] - CUR[9][j]) * (i < 1 ? 0 : (i - 0.6) / 3.4); }
function overcast2(s) {
  var P = s.L, w = s.w, y, x, i, v, f, a, d = s.dr, oc = Math.min(1, P.oc), c0 = CUR[9], c1 = CUR[8], q = 20 * w[5] + 40 * w[8] + 9 * w[9] + 52 * w[6] + 31 * w[7], dp = 17 + 9 * w[6] + 5 * w[5] - 4 * w[7] - 2 * w[3];
  for (y = 1; y < 31; y++) for (x = INX0[y]; x <= INX1[y]; x++) { v = nz(x * 0.8 - d * 0.8 + q, y * 1.5 + 9 + q); a = clamp((dp + (v - 0.5) * 26 - y) / 5 + (w[3] + w[8]) * 0.3, 0, 1) * oc; if (a < 0.02) continue; f = clamp(0.5 + (nz(x * 0.8 - d * 0.9 + 60 + q, y * 2.2 + q) - 0.5) * 1.5 + (y - 12) * 0.014, 0, 1); f = Math.floor(f * 4.99) / 4; i = (y * W + x) * 3; a *= 0.86; bl(i, c0[0] + (c1[0] - c0[0]) * f, c0[1] + (c1[1] - c0[1]) * f, c0[2] + (c1[2] - c0[2]) * f, a); }
}
/* windy: torn wisps racing high up */
function wisps(s) { var y, x, v, a = s.L.wi, d = s.dr * 1.6, c = CUR[8], c2 = CUR[9]; for (y = 3; y < 17; y++) for (x = INX0[y]; x <= INX1[y]; x++) { v = nz(x * 0.75 - d + y * 2.4, y * 3 + 14) - 0.7 + (a - 1) * 0.3 - Math.abs(y - 9) * 0.012; if (v > 0) bl((y * W + x) * 3, v > 0.05 ? c[0] : (c[0] + c2[0]) / 2, v > 0.05 ? c[1] : (c[1] + c2[1]) / 2, v > 0.05 ? c[2] : (c[2] + c2[2]) / 2, Math.min(0.72, v * 12)); } }
/* storm: one heavy mass leaning in from the right, a low ragged slit of light over the water at the left */
function stormMass(s) { var x, y, v, a, f, d = s.dr * 0.9, m = s.L.ms, c0 = CUR[9], c1 = CUR[8]; for (x = 2; x < 120; x++) { f = 19 + 13 * smooth01(x, 44, 84) - 3 * smooth01(x, 16, 40) + (nz(x * 1.87 - d, 20) - 0.5) * 9 + (nz(x * 4.63 - d * 1.3, 40) - 0.5) * 4 - (1 - m) * 36; for (y = 1; y < Math.min(31, f); y++) { if (x > INX1[y]) continue; v = Math.min(1, (f - y) / 2); a = clamp(0.42 + (nz(x * 0.8 - y * 0.9 - d, y * 1.7 + 5) - 0.5) * 1.5 + (f - y < 2.4 ? 0.3 : 0) - (f - y) * 0.008, 0, 1); a = Math.floor(a * 4.99) / 4; bl((y * W + x) * 3, c0[0] + (c1[0] - c0[0]) * a, c0[1] + (c1[1] - c0[1]) * a, c0[2] + (c1[2] - c0[2]) * a, v * 0.96); } } }
var BOWC = [[255, 104, 104], [255, 176, 84], [255, 236, 116], [116, 224, 132], [100, 188, 255], [164, 132, 240]];
function rainbow(s) { var b = s.bow, a = b < 0 ? 0 : smooth01(b, 7, 14) * (1 - smooth01(b, 84, 95)) * 0.62 * HW[0], x, y, d; if (a < 0.01) return; for (y = 3; y < 31; y++) for (x = INX0[y]; x < 100; x++) { d = 33 - Math.sqrt((x - 51) * (x - 51) + (y - 37) * (y - 37)); if (d < 0 || d >= 6) continue; bl((y * W + x) * 3, BOWC[d | 0][0], BOWC[d | 0][1], BOWC[d | 0][2], a); } }

/* ---- island and its light ---- */
function island(s) {
  var i, n, c, p, P = s.L, sn = P.sn * 1.1, wa = [1e-7, 1e-7, 1e-7], v, lm = s.lamp, F = s.fa; for (i = 0; i < 13; i++) lit(ISC[i], ISLIT[i], ISP, i * 3); lit(WHITE, [1, 0.6, 0.7], wa, 0);
  for (i = 0; i < ISL.length; i += 4) { p = ISL[i] * 3; n = ISL[i + 1] * 3; if (ISL[i + 2] > 0 && ISL[i + 2] > 1 - sn) { fb[p] = wa[0]; fb[p + 1] = wa[1]; fb[p + 2] = wa[2]; continue; } fb[p] = ISP[n]; fb[p + 1] = ISP[n + 1]; fb[p + 2] = ISP[n + 2]; if (ISL[i + 3] === 1 && lm > 0) bl(p, 255, 206, 110, lm); if (ISL[i + 3] === 2) bl(p, 255, 246, 190, 0.25 + 0.75 * lm); if (F > 0.02 && ISL[i + 2] > 0.6) bl(p, 236, 226, 255, F * 0.6); }
}
/* the beam turns: long to the right, short to the left, narrow when it points away */
function beam(s) {
  var a = s.lamp * (0.32 + 0.24 * s.L.fg + 0.1 * HW[2]) * (HW[0] > 0.6 ? 0.7 : 1), th = s.t * 0.62, cs = Math.cos(th), len = Math.abs(cs) * 88, x, y, d, h, v, X = LHX + 0.5, Y = LHY + 0.5, dir = cs > 0 ? 1 : -1; if (a < 0.01) return; glow(X, Y, 8 + 4 * Math.max(0, Math.sin(th)), [255, 240, 180], s.lamp * (1 - 0.5 * s.L.th) * (0.45 + 0.35 * Math.max(0, Math.sin(th))));
  for (d = 3; d < len; d++) { x = Math.round(X + d * dir - 0.5); if (x < 2 || x > 92) break; h = 1 + d * 0.11; v = a * (1 - d / len) * Math.min(1, len / 30); for (y = Math.ceil(Y - h); y <= Y + h; y++) if (y > 1 && y < 31) bl((y * W + x) * 3, 255, 240, 184, v * (1 - Math.abs(y - Y) / (h + 1))); }
}
function veil(s, a, y0, y1) { var x, y, c = CUR[2], d = s.t * 1.1, v; if (a < 0.02) return; for (y = y0; y < y1; y++) for (x = INX0[y]; x <= INX1[y]; x++) { v = a * (0.72 + 0.5 * nz(x * 0.9 - d, y * 1.7 + 11)); bl((y * W + x) * 3, c[0], c[1], c[2], v > 0.96 ? 0.96 : v); } }

/* the fog bank: lies on the water with a lit, uneven top; the front one drifts past the hull, the masts and the lighthouse lamp stand out above it */
function bank(s, a, base, sp, amp, y1, ph) { var x, y, v, t, d = s.t * sp, c = [CUR[2][0] * 0.55 + CUR[9][0] * 0.2 + CUR[3][0] * 0.25, CUR[2][1] * 0.55 + CUR[9][1] * 0.2 + CUR[3][1] * 0.25, CUR[2][2] * 0.55 + CUR[9][2] * 0.2 + CUR[3][2] * 0.25], e = CUR[8], p; if (a < 0.02) return; for (x = 2; x < 106; x++) { t = base + (1 - a) * 18 + (nz(x * 0.8 - d + ph, 13 + ph) - 0.5) * amp + (nz(x * 3.1 - d * 1.6 + ph, 37) - 0.5) * amp * 0.22; for (y = Math.max(2, Math.ceil(t)); y < y1; y++) { if (x < INX0[y] || x > INX1[y]) continue; v = y - t; p = (y * W + x) * 3; if (v < 2.2) bl(p, e[0], e[1], e[2], 0.72 * a); else bl(p, c[0], c[1], c[2], Math.min(0.9, 0.62 + v * 0.05) * a); } } }
/* rain: one small cloud under the top of the glass, right over the ship */
var RCT = [9, 7, 6, 6, 4, 4, 3, 5, 5, 3, 2, 2, 1, 1, 2, 2, 4, 3, 1, 0, 0, 0, 1, 1, 3, 4, 4, 2, 2, 3, 5, 5, 6, 8, 9], RCB = [10, 11, 11, 12, 12, 13, 13, 12, 13, 14, 14, 14, 13, 13, 14, 15, 15, 14, 14, 14, 15, 15, 14, 13, 13, 14, 14, 13, 12, 13, 13, 12, 11, 11, 10];
function rainCloud(s) { var a = smooth01(s.L.rc, 0, 1), i, x, y, X, t, b, f, c, u, p; if (a < 0.01) return; X = 32 + (1 - a) * 78 + 2 * Math.sin(s.t * 0.12); for (i = 0; i < 56; i++) { u = Math.min(34, Math.floor(i * 34 / 55)); t = RCT[u] + 2; b = RCB[u] + 1 + (nz(i * 5 + s.t * 1.5, 3) > 0.62 ? 1 : 0); x = Math.round(X + i); if (x > 96) break; for (y = t; y <= b; y++) { if (x > INX1[y] || x < 2) continue; f = (y - 2 - (t - 2) * 0.55) / 14 + (nz(i * 1.5 + 30, y * 1.6 + 8) - 0.5) * 0.7; c = y > b - 2 ? 0 : f < 0.3 ? 4 : f < 0.5 ? 3 : f < 0.72 ? 2 : 1; p = c * 3; bl((y * W + x) * 3, CS[p], CS[p + 1], CS[p + 2], 0.97); } } }

/* ---- the sea ---- */
var K1 = 6.283185 / 56, K2 = 6.283185 / 23;
/* a wave with a pointed lip and a steep front on the right */
function wv(th, sh) { th += 0.5 * sh * Math.sin(th - 0.5); var c = Math.cos(th); return sh < 0.02 ? c : c * (1 - sh) + (1.25 - 2.1 * Math.pow(Math.abs(Math.sin(th * 0.5)), 0.9)) * sh; }
function surface(s) { var x, P = s.L, am = P.am, b = 42 - P.up; for (x = 0; x < W + 4; x++) SF[x] = b - am * (0.85 * wv(x * K1 - s.wp * 1.5, P.sh) + 0.24 * Math.sin(x * K2 - s.wp * 2.3)) - 0.12 * Math.sin(x * 0.5 - s.wp * 3) * Math.min(1, am * 3); }
/* back rows of swell between the horizon and the ship */
function farSea(s) {
  var P = s.L, am = P.am, l, x, y, y0, y1, th, v, sl, c0 = CUR[3], c1 = CUR[4], cr = CUR[10], cd = CUR[5], f, r, g, b, i, d = s.wf * 0.5, n, gl = Math.max(HW[1], HW[2]) * clamp(1 - Math.max(0, P.oc - 0.5) * 1.5 - P.fg * 0.5 - P.ms * 0.55 - P.th * 0.3, 0.12, 1), sc = CUR[7], pu = P.up;
  for (l = 0; l < 3; l++) { f = l * 0.42; r = c0[0] + (c1[0] - c0[0]) * f; g = c0[1] + (c1[1] - c0[1]) * f; b = c0[2] + (c1[2] - c0[2]) * f;
    for (x = 2; x < 120; x++) { th = x * K1 * (1.9 - l * 0.35) - s.wp * (1.0 + l * 0.2) + l * 2.1; v = wv(th, P.sh * 0.8); y0 = l ? 33.6 + (l - 1) * 3.6 - pu * (0.3 + 0.35 * l) - am * (0.16 + 0.2 * l) * (v + 0.3) : 31; y1 = l < 2 ? 36.8 + l * 3 + 1 : Math.min(48, SF[x] + 1); sl = Math.sin(th) * Math.min(1, am * 0.35);
      for (y = Math.round(y0); y < y1; y++) { if (x < INX0[y] || x > INX1[y]) continue; i = (y * W + x) * 3; n = y - y0; v = sl > 0 ? sl * (0.42 + 0.25 * P.ms) * Math.min(1, n * 0.5) : sl * 0.1; fb[i] = r + (cd[0] - r) * v; fb[i + 1] = g + (cd[1] - g) * v; fb[i + 2] = b + (cd[2] - b) * v; if (n < 1 && l && am > 0.25) bl(i, cr[0], cr[1], cr[2], (0.3 + 0.2 * Math.min(1, am * 0.4)) * (1 - 0.85 * P.fm * clamp((sl > 0 ? 1.3 : 0.6) - Math.cos(th), 0, 1)) + (P.fm > 0.3 && v < 0.12 && Math.cos(th) > 0.55 ? 0.5 * P.fm : 0)); else if (n < 2.6 && l && P.fm > 0.5 && v < 0.05 && Math.cos(th) > 0.72) bl(i, cr[0], cr[1], cr[2], 0.7 * P.fm);
        else { v = nz(x * (2.6 - l * 0.6) + d * (1 + l * 0.6), y * 9 + l * 5); if (v > 0.68) bl(i, cr[0], cr[1], cr[2], 0.3 * (1 - P.fg * 0.7) * (1 - 0.6 * P.ms)); else if (v < 0.3) bl(i, cd[0], cd[1], cd[2], 0.2); }
        if (gl > 0.05) { v = Math.abs(x - ORBX) / (3.5 + (y - 31) * 0.62); if (v < 1 && nz(x * 3 + s.t * 5, y * 11) > 0.3 + v * 0.4) bl(i, sc[0], sc[1], sc[2], gl * (0.95 - v * 0.45)); } } } }
}
/* the front of the sea, cut open by the glass: bright skin, deep below, slanting light */
function nearSea(s) {
  var x, y, i, d, P = s.L, cr = CUR[10], cd = CUR[5], y0, sl, v, sh = (0.2 * HW[0] + 0.12 * HW[1] + 0.14 * HW[2]) * clamp(1.05 - P.oc * 1.3 - P.ms - P.fg, 0, 1), sc = CUR[7], u, fm = P.fm, am = P.am, w, th, n;
  for (x = 2; x < 119; x++) { y0 = Math.round(SF[x]); sl = SF[x + 1] - SF[x - 1]; th = x * K1 - s.wp * 1.5; w = wv(th, P.sh); u = x - s.wp * 1.5 / K1;
    for (y = y0; y < 55; y++) { if (x < INX0[y] || x > INX1[y]) continue; i = (y * W + x) * 3; d = y - y0; n = d * 3; fb[i] = DC[n]; fb[i + 1] = DC[n + 1]; fb[i + 2] = DC[n + 2]; if (d === 0) { bl(i, cr[0], cr[1], cr[2], 0.78 - 0.6 * Math.min(1, fm) * clamp(sl > 0.1 ? 1.4 - w : 0.55 - w, 0, 1)); continue; } if (sl > 0.12 && d < 8) bl(i, cd[0], cd[1], cd[2], Math.min(0.5, sl * 0.5) * (1 - d / 9)); else if (sl < -0.12 && d < 7) bl(i, cr[0], cr[1], cr[2], Math.min(0.34, -sl * 0.32) * (1 - d / 8));
      if (sh > 0.03) { v = nz((x + d * 0.7) * 2.1 + s.t * 1.2, 5); if (v > 0.6) bl(i, sc[0], sc[1], sc[2], sh * Math.min(1, (v - 0.6) * 7) * (1 - d / 16)); } } }
  if (fm > 0.05 && am > 0.7) foam(s);
}
/* foam sits on the lip, runs off down the back, and tears away in points */
function foam(s) {
  var x, y0, P = s.L, w, u, n, j, cr = CUR[10], q, back; for (x = 2; x < 112; x++) { w = wv(x * K1 - s.wp * 1.5, P.sh); if (w < 0.1) continue; u = x - s.wp * 1.5 / K1; back = SF[x + 1] < SF[x - 1]; y0 = Math.round(SF[x]); q = clamp(nz(u * 7.31, 27) * 2 - 0.5, 0, 1); n = Math.round((back ? w - 0.25 : (w - 0.72) * 2) * P.fm * (back ? 5.5 : 3) * (0.55 + 0.8 * nz(u * 5, 9))); for (j = 0; j < n; j++) dot(x, y0 + j, cr, 0.95); if (back && w < 0.75 && q > 0.45 + 0.4 * P.ms) for (j = 1; j < 4; j++) if (nz(u * 5.7, 33 + j * 7) > 0.5) dot(x - j, y0 + j + 1, cr, 0.5 * P.fm);
    if (w > 0.8 && P.fm > 0.6) { n = Math.round((w - 0.7) * 7 * P.fm * q); for (j = 1; j <= n; j++) dot(x + j * 0.6, y0 - j, cr, 0.9 - j * 0.16); } }
}
var WHALE = [
  '..........bbbbbbbbb.........', '.......bbbbbbbbbbbbbbbb.....', 't....bbbbbbbbbbbbbbbbbbbb...', 'tt..bbbbbbbbbbbbbbbbbbbbbbb.', '.ttbbbbbbbbbbbbbbbbbbbbebbbb', 'tt.bbbbbbbbbbbbbbbbbbbbbllll', 't....bbblffblllllllllllllll.', '.........fff.llllllllllll...', '..........ff................'];
var FSH = [['#ffb040', '#ff7850', 6, 0.23, 0], ['#ffe070', '#f0a030', 5, 0.31, 2.1], ['#ff8c98', '#d8506c', 5, 0.19, 4.4], ['#c8f0ff', '#78b8e0', 4, 0.37, 1.2], ['#b8f088', '#58b070', 4, 0.27, 5.3]];
function shoal(s) {
  var i, j, n, u, x, y, y0, q, d, r, F, c = [1e-7, 1e-7, 1e-7], cb = [1e-7, 1e-7, 1e-7], t = s.t;
  for (i = 0; i < 5; i++) { F = FSH[i]; d = t * F[3] + F[4]; x = 48 + (22 + i * 4) * Math.sin(d); q = Math.cos(d) * 3.4; q = q > 1 ? 1 : q < -1 ? -1 : q; y = 45.5 + i * 1.15 + 1.2 * Math.sin(t * 0.5 + i * 2) + (i === 4 ? -2 : 0); y0 = Math.floor(Math.max(SF[Math.round(x)] + 3, y)); lit(C(F[0]), [0.9, 0.6, 0.6], c, 0); lit(C(F[1]), [0.5, 0.4, 0.4], cb, 0); n = Math.max(2, Math.round(F[2] * Math.abs(q))); r = q < 0 ? -1 : 1; u = Math.sin(t * 6 + i * 2) > 0 ? 0 : 1; if (BF(x, y0 + 1) < 4) continue;
    for (j = 0; j < n; j++) { dot(x + (n / 2 - j) * r, y0, c, 0.85); if (j < n - 1) dot(x + (n / 2 - j) * r, y0 + 1, j ? cb : c, 0.8); } dot(x + (n / 2 - n) * r, y0 - 1 + u, cb, 0.8); dot(x + (n / 2 - n) * r, y0 + 1 + u, cb, 0.8); if (n > 3) dot(x + n / 2 * r - (r > 0 ? 0 : 0), y0, [40, 32, 60], 0.8); }
}
function deepLife(s, dt) {
  var P = s.L, i, j, n, u, ch, x, y, sx, w, c = [1e-7, 1e-7, 1e-7], cb = [1e-7, 1e-7, 1e-7], cl = [1e-7, 1e-7, 1e-7], q, up, t = s.t, y0, a, F, d, r; 
  /* the whale never leaves: swims to and fro, comes up to breathe in clear weather and in fog; to turn it dives out of sight */
  u = s.wd * s.wt < 0 ? 1 : 0; if (u && s.wy < -2.05) { s.wd = s.wt * 1.0000001; u = 0; } if (s.wx > 74) s.wt = -1; if (s.wx < 22) s.wt = 1; s.wx += s.wd * dt * (u ? 2.5 : 4.6); up = !u && (s.sc < 2 || s.sc === 3 || s.sc === 4) && s.wx < 44 && s.wx > 14 ? 1 : 0; if (u) s.wy -= dt * 1.1; else s.wy += (up - s.wy) * (1 - Math.exp(-dt * 0.7));
  lit(C('#6888d0'), [0.6, 0.4, 0.4], c, 0); lit(C('#4c68b0'), [0.3, 0.2, 0.2], cb, 0); lit(C('#e0ecff'), [0.7, 0.4, 0.5], cl, 0); w = WHALE[0].length; sx = s.wd; n = Math.max(3, Math.round(w * Math.abs(sx))); y = 47.6 - s.wy * (5.2 + P.up * 0.6) + 0.5 * Math.sin(t * 0.8); x = s.wx; s.blow = s.wy > 0.8;
  for (j = 0; j < 9; j++) for (i = 0; i < n; i++) { u = Math.min(w - 1, Math.floor((i + 0.5) / n * w)); ch = WHALE[j].charAt(sx < 0 ? w - 1 - u : u); if (ch === '.') continue; q = ch === 't' || (sx < 0 ? w - 1 - u : u) < 5 ? Math.round(1.2 * Math.sin(t * 2.2)) : 0; r = Math.round(y - 4) + j + q; u = Math.round(x - n / 2) + i; if (u < 3 || u > 92 || r > 54 || BF(u + 0.5, r + 0.5) < 1) continue; F = ch === 'l' ? cl : ch === 'f' || ch === 't' || ch === 'v' || j < 1 ? cb : c; d = r - SF[u]; if (d < -4.5) continue; a = d < 0 ? 1 : clamp(0.82 - d * 0.035, 0.3, 0.8) * (1 - 0.3 * P.ms); if (ch === 'e') bl((r * W + u) * 3, 24, 20, 48, 0.9); else bl((r * W + u) * 3, F[0], F[1], F[2], a); }
}
function blowhole(s) { if (s.wy < 0.55) return; var u = (s.t % 5.2) / 2.4, x = s.wx + 7 * s.wd, y = SF[clamp(Math.round(x), 0, 120)] - 2, i, h, c = CUR[10], a, q; if (u > 1.2 || x < 8) return; for (i = 0; i < 9; i++) { q = (i - 4) / 4; h = (8.5 - Math.abs(q) * 3 - 2 * hsh(i * 7)) * Math.sin(Math.min(1, u) * PI); a = 0.9 * (1 - smooth01(u, 0.6, 1.2)); for (var j = 1; j < h; j++) dot(x + q * j * 0.42, y - j, c, a * (0.55 + 0.45 * hsh(i * 3 + j))); } }

/* ---- the ship on the water ---- */
var ROT = { c: 1.0000001, s: 1e-9 }, PT = [1e-7, 1e-7];
function ride(s, dt) { var X = Math.round(s.cx), a = (SF[X - 20] + SF[X - 14] + SF[X - 8]) / 3, b = (SF[X + 8] + SF[X + 14] + SF[X + 20]) / 3, m0 = (a + b + SF[X]) / 3, m = m0 - 0.4 * (m0 - Math.min(a, b, SF[X], m0)), q = 1 - Math.exp(-dt * 6), t = (b - a) / 28 * 0.7 + 0.035 * Math.min(1, s.L.bl) * Math.cos(s.hd) * (1 + Math.sin(s.t * 0.7) * 0.6); if (s.ch > 99 && s.hy === 42 + 1e-9) q = 1; s.hy += (m - s.hy) * q; s.tl += (t - s.tl) * q; ROT.c = Math.cos(s.tl); ROT.s = Math.sin(s.tl); }
function place(s, u, v) { PT[0] = s.cx + (u - LX) * ROT.c - (v - LY) * ROT.s; PT[1] = s.hy + 0.5 + (u - LX) * ROT.s + (v - LY) * ROT.c; return PT; }
function shipPal(s) {
  var i, F = s.fa, lm = s.lamp; for (i = 1; i < NCOL; i++) lit(SHC[i], SHLIT[i], SHP, i * 3); function m(i, r, g, b, a) { SHP[i * 3] += (r - SHP[i * 3]) * a; SHP[i * 3 + 1] += (g - SHP[i * 3 + 1]) * a; SHP[i * 3 + 2] += (b - SHP[i * 3 + 2]) * a; }
  m(13, 255, 204, 108, lm); m(16, 255, 240, 176, lm); if (F > 0.02) { m(9, 255, 250, 255, F * 0.6); m(19, 255, 200, 210, F * 0.5); m(1, 255, 214, 236, F * 0.4); m(7, 255, 230, 255, F * 0.6); m(5, 255, 250, 240, F * 0.6); }
}
function drawShip(s) {
  var x, y, u, v, i, n, dx, dy, c = ROT.c, r = ROT.s, a, d, m, cy = s.hy + 0.5, sh = s.L.cu * (1 - HW[2] * 0.6), lx = lightX(s), k = 0.13 * s.L.cu, uu, vv, f, e, j, q, n2, w, g, xa = Math.max(2, Math.floor(s.cx - 33)), xb = Math.min(104, Math.ceil(s.cx + 33)); shipPal(s); dressShip(s);
  for (y = 1; y < 54; y++) for (x = xa; x < xb; x++) { dx = x + 0.5 - s.cx; dy = y + 0.5 - cy; uu = dx * c + dy * r + LX + 0.501; vv = -dx * r + dy * c + LY + 0.001; u = Math.floor(uu); v = Math.floor(vv); if (u < 0 || v < 0 || u >= BW || v >= BH || x > INX1[y]) continue; n = SB[v * BW + u];
    /* the picture moves in whole steps, but each step is eased, so that nothing jumps */
    f = vv - v; e = 0; j = v; q = u; if (f < 0.18 && v > 0) { j = v - 1; e = 0.5 - f * 2.77; } else if (f > 0.82 && v < BH - 1) { j = v + 1; e = (f - 0.82) * 2.77; } else { f = uu - u; if (f < 0.18 && u > 0) { q = u - 1; e = 0.5 - f * 2.77; } else if (f > 0.82 && u < BW - 1) { q = u + 1; e = (f - 0.82) * 2.77; } }
    n2 = e > 0 ? SB[j * BW + q] : n; if (!n && !n2) continue; if (n === n2) e = 0; i = (y * W + x) * 3; d = y - SF[x]; w = d > 0.5 ? 0.55 : 1; m = n * 3; if (e === 0) bl(i, SHP[m], SHP[m + 1], SHP[m + 2], SHA[n] * w); else { j = n2 * 3; a = n ? SHA[n] * (1 - e) : 0; g = n2 ? SHA[n2] * e : 0; f = a + g; bl(i, (SHP[m] * a + SHP[j] * g) / f, (SHP[m + 1] * a + SHP[j + 1] * g) / f, (SHP[m + 2] * a + SHP[j + 2] * g) / f, f * w); } if (sh > 0.05 && d < 1) { d = Math.abs(x - lx) - 9; if (d > 0) bl(i, CUR[5][0], CUR[5][1], CUR[5][2], Math.min(1, d / 6) * k); } }
}
/* white water at the hull: a curl at the bow, foam along the side, a wake astern that glows at night */
function wash(s) {
  var P = s.L, ch = Math.cos(s.hd), f = Math.abs(ch), G = ch < 0 ? -1 : 1, sp = P.sp * (0.25 + 0.75 * f), i, x, y, cr = CUR[10], n, j, q, g = HW[2] * (P.sn < 0.4 ? 1 : 0.4) * (1 - 0.6 * P.ms), c = [cr[0] + (120 - cr[0]) * g * 0.75, cr[1] + (255 - cr[1]) * g * 0.75, cr[2] + (232 - cr[2]) * g * 0.75]; if (sp < 0.03) return;
  for (i = 0; i < 11; i++) { q = i / 10; x = Math.round(s.cx + G * (4 + 9 * f + i)); if (x > 90) continue; n = Math.round((1 + (3 - 1.5 * P.ms) * Math.sin(q * 2.6) * Math.min(1.3, sp)) * (0.6 + 0.6 * nz(x * 6 + s.wf * 2.5, 12))); y = Math.round(SF[x]); for (j = 0; j < n; j++) dot(x, y - j + 1, c, Math.min(1, sp * 1.2)); }
  for (i = -12; i < 52; i++) { x = Math.round(s.cx - G * i * (0.35 + 0.65 * f)); if (x < 4 || x > 90) continue; q = i < 20 ? 1 : 1 - (i - 20) / 32; if (nz(x * 3.2 + G * s.wf * 3, 30) + nz(x * 7 + G * s.wf * 5, 44) * 0.4 < 0.92 - q * 0.22 * Math.min(1.4, sp)) continue; y = Math.round(SF[x]); dot(x, y, c, q * 0.95 * Math.min(1, sp * 2)); if (q > 0.4) dot(x, y + 1, c, q * (0.45 + 0.4 * g) * Math.min(1, sp * 2)); if (g > 0.3 && q > 0.25 && nz(x * 5 + G * s.wf * 4, 50) > 0.6) dot(x - G, y + 3, c, 0.6 * g * q); }
}
/* the bow digs in: a fan of torn plumes */
function plume(s, dt) {
  var P = s.L, ch = Math.cos(s.hd), G = ch < 0 ? -1 : 1, x0 = Math.round(s.cx + 23 * ch), v = SF[x0] - s.sy, i, j, h, u, a, y0, cr = CUR[10], q; s.sy = SF[x0]; s.spl += dt; if (P.fm > 0.5 && P.sp > 0.4 && s.was > 0 && v > 0 && s.spl > 2.4 && SF[x0] < 42.3 - P.am * 0.5 && Math.abs(ch) > 0.7) s.spl = 0; s.was = v < 0 ? 1 : 0; if (s.spl > 1.5) return; u = s.spl / 1.5; y0 = SF[x0] + 1;
  for (i = 0; i < 11; i++) { q = (i - 3.5) / 7; h = (6 + 7 * hsh(i * 5.3)) * Math.sin(Math.min(1, u * 1.15) * PI) * Math.min(1, P.fm + 0.1); for (j = 0; j < h; j++) { a = (1 - smooth01(u, 0.55, 1)) * (1 - j / (h + 3)); dot(x0 + G * (q * j * 0.9 - u * 5 + i * 0.3 - 1), y0 - j + u * 2, cr, a); if (j < h * 0.45) dot(x0 + G * (q * j * 0.9 - u * 5 + i * 0.3), y0 - j + u * 2, cr, a); } }
}
/* the big one: a sea climbs the shoulder of the bottle, then runs down the glass in fingers */
function slap(s, dt) {
  var P = s.L, u, i, x, y, d, h, yt, top, c = CUR[10], c2 = CUR[4], a, k; s.sl += dt; s.sg += dt; if (P.am > 1.15 && s.sg > 11 && SF[86] < 42 - P.up - P.am * 0.72) { s.sl = 0; s.sg = 0; s.sh = Math.min(30, 9 + P.am * 5); } if (s.sl > 6) return; u = s.sl; k = Math.min(1, u / 0.55); k = k * (2 - k); top = 42 - P.up - s.sh * k;
  for (i = 0; i < SLAP.length; i += 4) { x = SLAP[i]; y = SLAP[i + 1]; d = SLAP[i + 2]; h = SLAP[i + 3]; if (y > SF[x]) continue; yt = top + (1 - h) * 5 * k + Math.max(0, u - 0.5 - h * 0.7) * (5 + 9 * hsh(h * 91)); if (y < yt) continue; a = y - yt < 1.6 ? 0.95 : 0.42 + 0.25 * (h > 0.5 ? 1 : 0) - 0.05 * u; if (d > 5.5 && h < 0.6 && u > 0.8) continue; if (a > 0) bl((y * W + x) * 3, y - yt < 1.6 ? c[0] : (c[0] + c2[0]) / 2, y - yt < 1.6 ? c[1] : (c[1] + c2[1]) / 2, y - yt < 1.6 ? c[2] : (c[2] + c2[2]) / 2, a); }
}
/* surf at the foot of the rocks */
function surf(s) { var x, y, P = s.L, c = CUR[10], v, n, j; for (x = 2; x < 38; x++) { v = nz(x * 6 + s.wf * 1.2, 21) + 0.35 * Math.sin(s.t * 1.1 + x * 0.16); n = Math.round((v - 0.25) * (1.2 + 2.2 * Math.min(2.6, P.am))); if (n < 1) continue; y = 35 - Math.round(P.up * 0.6); for (j = 0; j < Math.min(n, 9); j++) if (x > INX0[y]) dot(x, y - j, c, j < 2 ? 0.9 : 0.9 - j * 0.08); } }

/* ---- gulls: three, each with its own size, living on the rocks ---- */
var GPR = [[7, 26, 52, 0, 1.7], [31, 28, 32, 1.9, 2.2], [22, 25, 40, 4.1, 1.5]];
function gulls(s) {
  var i, G, u, x, y, w = tint('#ffffff', [1, 0.8, 0.6]), g = tint('#98a4c0', [0.5, 0.4, 0.4]), f, d, n; for (i = 0; i < 3; i++) { G = GPR[i]; u = (s.gt - G[3]) / 17;
    if (u <= 0 || u >= 1) { if (i === 0 && s.L.up > 9) continue; x = G[0]; y = G[1] - 1; d = i === 2 ? -1 : 1; dot(x, y, w); dot(x - d, y, g); dot(x + d, y - 1, w); if (i !== 2) dot(x - 2 * d, y, g); continue; }
    x = Math.round(G[0] + G[2] * 0.5 * (1 - Math.cos(u * 6.2832))); y = Math.round(G[1] - 1 - (11 + i) * Math.pow(Math.sin(u * PI), 0.55) - (4 - i) * Math.sin(u * 6.2832)); n = Math.sin(s.t * 6.2832 * G[4]); if (Math.sin(s.t * 0.9 + i * 2) > 0.55) n = 0;
    f = n > 0.35 ? -1 : n < -0.35 ? 1 : 0; dot(x, y, w); dot(x - 1, y + (f < 0 ? 0 : f > 0 ? 0 : 0), w); dot(x + 1, y, w); dot(x - 2, y + f, g); dot(x + 2, y + f, g); if (i !== 2) { dot(x - 3, y + f, g); dot(x + 3, y + f, g); } }
}
var TIN = {};
function tint(h, l) { var c = TIN[h]; if (!c) c = TIN[h] = C(h).slice(); var o = [1e-7, 1e-7, 1e-7]; lit(c, l || [0.85, 0.75, 0.7], o, 0); return o; }

/* ---- what falls, inside the bottle ---- */
function deckTop(s, x) { var y = SF[clamp(x | 0, 0, W)]; if (Math.abs(x - s.cx) > 19 * Math.abs(Math.cos(s.hd)) + 3) return y; return Math.min(y, s.hy - 6 + (x - s.cx) * ROT.s); }
function rainFall(s, back) {
  var P = s.L, a = P.ra, i, j, n = Math.round(74 * a), x, y, l, sl = 0.08 + (P.bl - 0.15) * 0.42, c = CUR[10], h = 52, big = a > 0.6 && P.ms < 0.5; sl = Math.max(0, sl); if (a < 0.02) return;
  for (i = 0; i < n; i++) { if (((i % 10) / 10 < P.ms * 1.2 ? 1 : 0) !== back) continue; y = (hsh(i * 3.7) * h + s.rp * (0.85 + 0.35 * hsh(i * 2.2))) % h; x = P.rc > 0.02 ? 34 + (1 - P.rc) * 40 + hsh(i * 5.3 + 1) * 54 + y * sl * 0.5 : 2 + (hsh(i * 5.3 + 1) * 108 + y * sl) % 110; if (P.rc > 0.02 && y < 14) continue; l = i % 3 ? 3 : 5; if (big) l += 2; if (P.ms > 0.5) l += 2; if (y - 2 > SF[x | 0]) continue; for (j = 0; j < l; j++) if (y - j < SF[x | 0]) dot(x - j * sl, y - j, c, (i % 3 ? 0.42 : 0.72) * (1 - j * 0.1)); }
  if (back) return; n = Math.round(22 * Math.min(1, a * 1.3)); for (i = 0; i < n; i++) { j = s.t * (1.3 + 0.4 * hsh(i)) + hsh(i * 3); y = j % 1; x = P.rc > 0.02 ? 36 + hsh(i * 7.1 + Math.floor(j) * 1.7) * 52 : 5 + hsh(i * 7.1 + Math.floor(j) * 1.7) * 86; if (y > 0.45) continue; l = Math.round(SF[x | 0]); if (Math.abs(x - s.cx) > 22) { dot(x - 1 - y * 3, l, c, 0.8 - y); dot(x + 1 + y * 3, l, c, 0.8 - y); dot(x, l - 1 - (y < 0.2 ? 1 : 0), c, 0.7 - y); } else { l = Math.round(deckTop(s, x)); dot(x - 1 - y * 2, l - 1 - y * 3, c, 0.7); dot(x + 1 + y * 2, l - 1 - y * 3, c, 0.7); } }
}
/* deluge: water runs off the deck through the ports in thin broken streams */
function scuppers(s) { var a = smooth01(s.L.ra * s.L.wt, 0.5, 0.95), i, j, q, x, y, c = CUR[10]; if (a < 0.03) return; for (i = 0; i < 5; i++) { q = place(s, LX + [-15, -8, -2, 5, 13][i] * Math.cos(s.hd), 38); x = Math.round(q[0]); y = Math.round(q[1]); for (j = 0; y + j < SF[x]; j++) if ((j * 3 + Math.floor(s.t * 14) + i * 5) % 7 > 1) { dot(x - (j < 1 ? 0 : j > 4 ? 1 : 0), y + j, c, 0.85 * a); } dot(x - 2, SF[x] - 0, c, 0.8 * a); dot(x + 1, SF[x], c, 0.8 * a); }
  /* and from the yards */ for (i = 0; i < 4; i++) { q = place(s, LX + [-17, -5, 6, 18][i] * Math.cos(s.hd), 28); x = Math.round(q[0]); y = q[1]; for (j = 0; j < 16; j++) if ((j + Math.floor(s.t * 16) + i * 4) % 6 > 3) dot(x, y + j, c, 0.5 * a * (1 - j / 20)); } }
function hailFall(s) { var a = s.L.hl, i, n = Math.round(30 * a), x, y, u, g, w = [255, 255, 255], v; s.hb = a; if (a < 0.02) return; for (i = 0; i < n; i++) { u = (s.t * (0.62 + 0.2 * hsh(i * 2.2)) + hsh(i * 3.9)) % 1.35; x = 5 + hsh(i * 5.7 + 2) * 86; g = deckTop(s, x) - 1; if (u < 0.8) { y = 1 + u / 0.8 * (g - 1); dot(x, y, w); if (i % 3 === 0) { dot(x + 1, y, w); dot(x, y - 1, w); dot(x + 1, y - 1, w); } } else { v = (u - 0.8) / 0.55; if (Math.abs(x - s.cx) < 20) dot(x + (i & 1 ? 5 : -5) * v, g - 5 * Math.sin(v * PI), w); else if (v < 0.5) { dot(x - v * 5, g - Math.sin(v * 6) * 2, CUR[10], 0.9); dot(x + v * 5, g - Math.sin(v * 6) * 2, CUR[10], 0.9); } } } }
function flakes(s) { var a = s.L.fk, b = s.L.sl, i, n = Math.round(58 * a + 44 * b), x, y, sl = b > a, h = 50, c = sl ? [222, 234, 242] : [255, 255, 255], sp; for (i = 0; i < n; i++) { sp = sl ? 3 : 1; y = (hsh(i * 3.7) * h + s.fp * (0.75 + 0.5 * hsh(i * 9.1)) * sp) % h; x = 4 + (hsh(i * 5.3 + 1) * 100 + s.fp * 0.5 * s.L.bl * sp + (sl ? 0 : Math.sin(s.t * 0.8 + i) * 2.2) + 200) % 102; if (y > SF[x | 0] - 1) continue; dot(x, y, c, 0.95); if (i % 5 < 2) { dot(x + 1, y, c, 0.95); if (!sl) { dot(x, y + 1, c, 0.95); dot(x + 1, y + 1, c, 0.95); } } if (sl) dot(x - 0.6, y - 1, c, 0.6); } }
/* thin ice plates with lit rims, riding on the water */
function floes(s) { var a = s.L.fl, i, x, y, w, j, c = tint('#ffffff', [1, 0.7, 0.8]), d = tint('#a8d0f0', [0.6, 0.3, 0.4]), T; if (a < 0.03) return; T = [[8, 12], [24, 9], [36, 5], [46, 8], [70, 12], [84, 6]]; for (i = 0; i < 6; i++) { w = Math.round(T[i][1] * smooth01(a, i * 0.1, 0.5 + i * 0.1)); if (w < 2) continue; x = T[i][0] + Math.round(1.5 * Math.sin(s.t * 0.2 + i * 2)); y = Math.round(SF[x + (w >> 1)]); for (j = 0; j < w; j++) { dot(x + j, y - 1, c, j && j < w - 1 ? 1 : 0.6); dot(x + j, y, j > 1 && j < w - 1 ? c : d); if (j > 1 && j < w - 2) { dot(x + j, y + 1, d, 0.9); if (i % 2 === 0 && j > 3 && j < w - 3) dot(x + j, y + 2, d, 0.5); } } } }
function farIce(s) { var a = s.L.fl, x, y, c = tint('#f4faff', [1, 0.6, 0.7]), v; if (a < 0.4) return; for (y = 32; y < 40; y++) for (x = 4; x < 108; x++) { v = nz(x * (1.5 - (y - 32) * 0.08) + 40, y * 4.2); if (v > 1.12 - a * 0.52) dot(x, y, c, 0.85); } }

function rim() { for (var i = 0; i < RIM.length; i += 2) { var d = RIM[i], q = RIM[i + 1]; fb[d] = fb[q]; fb[d + 1] = fb[q + 1]; fb[d + 2] = fb[q + 2]; } }
function mistOn(a, s) { var i, v, c = CUR[2], p; if (a < 0.02) return; for (i = 0; i < MISTP.length; i += 3) { v = (MISTP[i + 1] - 1 + a * 0.75 + (MISTP[i + 2] - 0.5) * 0.5) * 1.3; if (v > 0) { p = MISTP[i]; bl(p, c[0] + (255 - c[0]) * 0.35, c[1] + (255 - c[1]) * 0.35, c[2] + (255 - c[2]) * 0.35, Math.min(0.62, v)); } } }
function ferns(a) { var c = tint('#f4fbff', [1, 0.7, 0.8]), i; if (a < 0.02) return; for (i = 0; i < FERN.length; i += 4) if (FERN[i + 2] < a * 1.05) dot(FERN[i], FERN[i + 1], c, FERN[i + 3] * 0.8 * Math.min(1, (a * 1.05 - FERN[i + 2]) * 12)); }
function beads(s) { var a = s.L.wt * (1 - s.L.sn), i, u, x, y, j, c = CUR[10]; if (a < 0.05) return; for (i = 0; i < 7; i++) { u = (s.t * (0.03 + 0.03 * hsh(i * 2.3)) + hsh(i * 7.7)) % 1; x = 8 + hsh(i * 4.1) * 78; y = 5 + u * 40; for (j = 1; j < 7; j++) dot(x, y - j, c, 0.2 * a); dot(x, y, WHITE, 0.6 * a); } }

/* ---- lamps, glass and room ---- */
var WARM = [255, 190, 96];
function lamps(s) {
  var ch = Math.cos(s.hd), a = s.lamp * (0.35 * HW[0] + 0.72 * HW[1] + 0.95 * HW[2]), q, y, v, x; if (a < 0.01) return; q = place(s, LX - 20 * ch, LY - 11.5); glow(q[0], q[1], 12 - 5 * s.L.th, WARM, a * 0.5); v = q[0]; for (y = Math.round(SF[clamp(v | 0, 2, 120)]); y < 53; y++) if (nz(y * 13 + s.t * 5, 7) > 0.36) for (x = -1; x < 2; x++) dot(v + x + Math.sin(y * 1.3 + s.t * 2) * 1.2, y, WARM, a * 0.5 * (1 - (y - 42) / 14)); glow(24, 28, 7, WARM, a * 0.45);
}
var RB = new Float32Array(FBZ * 3), LW = [1e-7, 1e-7, 1e-7], L0 = [1e-7, 1e-7, 1e-7], RMUL = new Float64Array(3);
/* the room takes the light of the hour and of the weather in the window */
function roomLight(s) {
  var h, j, a, v, b, q = 0, r, R = [1, 1, 1], m; for (j = 0; j < 3; j++) { v = 1e-7; b = 1e-7; for (h = 0; h < 3; h++) { a = 0.45 * AMB[h][j] + 0.55 * LIT[h][j]; v += a * HW[h]; b += (0.45 * TB[6][0][h][j] + 0.55 * TB[7][0][h][j]) * HW[h]; } R[j] = v / b; } m = (R[0] + R[1] + R[2]) / 3; for (j = 0; j < 3; j++) { r = (m + (R[j] - m) * 0.55) * (1 + Math.min(0, m - 0.92) * [0.42, 0.12, -0.35][j]); RMUL[j] = Math.round((r > 1 ? 1 + (r - 1) * 0.5 : 1 - (1 - r) * 0.95) * 64) / 64; q = q * 131 + RMUL[j] * 64; }
  q = q * 211 + Math.round(HW[0] * 100); q = q * 211 + Math.round(HW[1] * 100); if (RB.key === q) return; RB.key = q; roomMix();
}
function roomMix() { var i, p, h, A = ROOM[0], B = ROOM[1], D = ROOM[2], a = HW[0], b = HW[1], d = HW[2], v; for (i = 0; i < RL.length; i += 2) { p = RL[i]; for (h = 0; h < 3; h++) { v = (A[p + h] * a + B[p + h] * b + D[p + h] * d) * RMUL[h]; RB[p + h] = v > 255 ? 255 : v; } } }
function roomPaint(s) { var i, p, a; roomLight(s); for (i = 0; i < RL.length; i += 2) { p = RL[i]; a = RL[i + 1]; if (a >= 1) { fb[p] = RB[p]; fb[p + 1] = RB[p + 1]; fb[p + 2] = RB[p + 2]; } else bl(p, RB[p], RB[p + 1], RB[p + 2], a); } }
/* sun and moon go through the bottle and the moving water and throw a net of light on the desk: pale by day, gold with a green edge at dusk */
function caustic(s) {
  var i, p, x, y, v, e, a, k, n, P = s.L, op = clamp(1.05 - P.oc * 0.75 - P.rc * 0.6 - P.ms * 0.55 - P.fg * 0.4 - P.th * 0.45, 0.12, 1), X = 50 * HW[0] + 47 * HW[1] + 44 * HW[2], w = 48 + 5 * HW[1], g0 = 235 * HW[0] + 255 * HW[1] + 120 * HW[2], g1 = 255 * HW[0] + 200 * HW[1] + 190 * HW[2], g2 = 225 * HW[0] + 70 * HW[1] + 230 * HW[2], r0 = 90 * HW[0] + 70 * HW[1] + 40 * HW[2], r1 = 230 * HW[0] + 230 * HW[1] + 190 * HW[2], r2 = 190 * HW[0] + 120 * HW[1] + 190 * HW[2], am = op * (0.42 * HW[0] + 0.95 * HW[1] + 0.36 * HW[2]), t = s.t, h = 0.7 + 0.5 * Math.min(2.4, P.am); am *= 1 - 0.55 * P.cu * (0.5 + 0.5 * Math.sin(t * 0.42));
  for (x = 0; x < 128; x++) { CW[x] = h * (Math.sin(x * 0.15 - t * 0.9) + 0.6 * Math.sin(x * 0.34 + t * 1.25)); CV[x] = h * (Math.sin(x * 0.12 + t * 0.7 + 2) + 0.7 * Math.sin(x * 0.29 - t * 1.1)); }
  for (i = 0; i < DESK.length; i++) { p = DESK[i]; y = p / W | 0; if (y < 52) continue; x = p - y * W; e = (x - X - (y - 57) * 0.5) / w; n = (y - 57) / 7.6; n *= n; e = e * e + n * n; if (e >= 1) continue; e = Math.sqrt(e); p *= 3;
    if (e > 0.84) { a = am * (e > 0.9 && e < 0.97 ? 0.8 : 0.45); ad(p, r0, r1, r2, a); continue; }
    v = Math.min(Math.abs(y - 56 - CW[x]), Math.abs(y - 60.5 - CV[x])); ad(p, g0, g1, g2, am * (v < 0.6 ? 0.85 : v < 1.4 ? 0.42 : 0.14 + 0.1 * HW[1])); }
}
var CW = new Float64Array(128), CV = new Float64Array(128);
function ad(p, r, g, b, a) { a /= 255; fb[p] += (255 - fb[p]) * r * a; fb[p + 1] += (255 - fb[p + 1]) * g * a; fb[p + 2] += (255 - fb[p + 2]) * b * a; }
/* the lighthouse beam leaves the bottle and wanders over the desk */
function deskBeam(s) {
  var th = s.t * 0.62, sn = Math.sin(th), cs = Math.cos(th), a = s.lamp * (0.16 * HW[0] + 0.4 * HW[1] + 0.55 * HW[2]) * smooth01(sn, 0.1, 0.5), y, x, m, hw, d, p; if (a < 0.01) return;
  for (y = 47; y < 64; y++) { m = LHX + cs / sn * (20 + (y - 47) * 1.5); hw = 7 + (y - 47) * 0.45; for (x = Math.max(0, Math.ceil(m - hw)); x < Math.min(W, m + hw); x++) { p = y * W + x; if (!OUT[p]) continue; d = 1 - Math.abs(x - m) / hw; d = Math.min(1, d * 2.2) * a; ad(p * 3, 255, 226, 150, d * 1.15); } }
}
var OUT = (function () { var o = new Uint8Array(FBZ), i; for (i = 0; i < RL.length; i += 2) if (RL[i + 1] >= 1) o[RL[i] / 3] = 1; return o; })();
var SHD = [[116, 8], [114, 12], [113, 14], [112, 16], [112, 16]];
function deskLamp(s) {
  var a = s.dl, j, x, y, d, p, i, c = tint('#38b080', [0.7, 0.6, 0.7]), hi = tint('#a0f0c8', [0.9, 0.8, 0.8]), br = tint('#f0b848', [0.8, 0.8, 0.8]), k = 0.5 * HW[0] + 0.8 * HW[1] + HW[2];
  if (a > 0.01) for (y = 42; y < 64; y++) for (x = 88; x < W; x++) { p = y * W + x; if (!OUT[p]) continue; d = Math.abs(x - 120) / (7 + (y - 41) * 1.9); if (d >= 1) continue; d = (1 - d * d) * (1 - Math.max(0, y - 52) * 0.05) * a * k; p *= 3; fb[p] = Math.min(255, fb[p] * (1 + 0.5 * d) + 76 * d); fb[p + 1] = Math.min(255, fb[p + 1] * (1 + 0.36 * d) + 42 * d); fb[p + 2] = Math.min(255, fb[p + 2] * (1 + 0.05 * d) + 4 * d); }
  rect(119, 36, 3, 1, br); for (j = 0; j < 5; j++) for (i = 0; i < SHD[j][1]; i++) { x = SHD[j][0] + i; if (x > 127) continue; y = 37 + j; d = i / SHD[j][1]; var q = j === 4 ? br : j === 1 && d > 0.15 && d < 0.55 ? hi : c, gl = j === 4 ? 0.3 : 0.42 + 0.14 * j - Math.abs(d - 0.5) * 0.3; p = (y * W + x) * 3; fb[p] = q[0] + ((j === 4 ? 255 : 120 + j * 26) - q[0]) * a * gl; fb[p + 1] = q[1] + (255 - q[1]) * a * gl; fb[p + 2] = q[2] + (150 - q[2]) * a * gl; }
  if (a > 0.01) { hl(114, 42, 13, [255, 244, 190], a * 0.9); /* its light on the neck of the bottle */ hl(98, 33, 7, [255, 220, 140], a * 0.4); }
}
/* the needle swings, red end north */
function compass(s) { var a = s.cn, x, y, u, v, l, w, c = Math.cos(a), n = Math.sin(a), r = tint('#e83048', [0.8, 0.7, 0.8]), b = tint('#4868a8', [0.6, 0.6, 0.7]); for (y = -3; y <= 3; y++) for (x = -6; x <= 6; x++) { u = x; v = -y * 1.75; l = u * n + v * c; w = Math.abs(u * c - v * n); if (Math.abs(l) < 5.3 && w < 1.8 * (1 - Math.abs(l) / 6.4)) px(CMX - 0.5 + x, CMY - 0.5 + y, l > 0 ? r : b); } }

/* ---- the harbour window ---- */
var HOUSE = [[110, 6, 7, 3, '#f0a088'], [116, 5, 6, 3, '#f8e0b8'], [121, 7, 8, 2, '#a8c8d8']];
function windowView(s) {
  var x, y, P = s.L, f, A, B, i, c = [1e-7, 1e-7, 1e-7], cr = CUR[10], v, a, d = s.dr * 0.5, F = s.fa, u, w, cw = [1e-7, 1e-7, 1e-7];
  for (y = 0; y < 12; y++) { f = y / 11 * 2; A = f < 1 ? CUR[0] : CUR[1]; B = f < 1 ? CUR[1] : CUR[2]; f = f < 1 ? f : f - 1; for (x = WX0; x < WX1 + 1; x++) { i = (y * W + x) * 3; fb[i] = A[0] + (B[0] - A[0]) * f; fb[i + 1] = A[1] + (B[1] - A[1]) * f; fb[i + 2] = A[2] + (B[2] - A[2]) * f; a = Math.max(P.oc * 0.9, P.ms, P.wi * 0.7); if (a > 0.03) { v = nz(x * 1.1 - d + 90, y * 3.4 + 20); if (v > 0.44) bl(i, v > 0.58 ? CUR[8][0] : CUR[9][0], v > 0.58 ? CUR[8][1] : CUR[9][1], v > 0.58 ? CUR[8][2] : CUR[9][2], 0.62 * a * (y > 9 ? 0.4 : 1)); } if (F > 0.02) bl(i, 238, 226, 255, F * 0.4 * Math.max(0, 1 - Math.abs(x - 102) / 14)); } }
  if (P.cu > 0.05) { u = Math.round((s.dr * 0.5 + 12) % 46) - 12; for (y = 0; y < 5; y++) for (x = [4, 2, 0, 0, 1][y]; x < [8, 11, 13, 15, 14][y]; x++) if (WX0 + u + x >= WX0 && WX0 + u + x < W) { f = y > 3 ? CUR[9] : y > 2 && x > 5 ? CUR[9] : CUR[8]; bl(((y + 2) * W + WX0 + u + x) * 3, f[0], f[1], f[2], smooth01(P.cu, 0, 1)); } }
  if (HW[2] > 0.3 && P.oc < 0.5 && P.fg < 0.3 && P.ms < 0.3) for (i = 0; i < 5; i++) { x = 99 + i * 6 - (i & 1); y = 1 + (i * 7) % 6; bl((y * W + x) * 3, 220, 230, 255, (HW[2] - 0.3) * 0.8 * (1 - P.oc)); }
  /* far headland, water, quay with three houses, one boat going out and in */
  lit(ISC[1], [0.4, 0.2, 0.3], c, 0); for (x = WX0; x < 112; x++) { v = Math.round(2.4 - (x - 97) * 0.17); for (y = 0; y < v; y++) bl(((11 - y) * W + x) * 3, (c[0] + CUR[2][0]) / 2, (c[1] + CUR[2][1]) / 2, (c[2] + CUR[2][2]) / 2, 1); }
  for (y = 12; y < WY1; y++) for (x = WX0; x < W; x++) { i = (y * W + x) * 3; f = (y - 12) / 4; fb[i] = CUR[3][0] + (CUR[4][0] - CUR[3][0]) * f; fb[i + 1] = CUR[3][1] + (CUR[4][1] - CUR[3][1]) * f; fb[i + 2] = CUR[3][2] + (CUR[4][2] - CUR[3][2]) * f; v = nz(x * 3.4 + s.wf * 0.35, y * 11 + 4); if (v > 0.66 - 0.1 * Math.min(1.5, P.am)) bl(i, cr[0], cr[1], cr[2], 0.3 + 0.12 * Math.min(3, P.am)); }
  u = (s.t * 1.1 + 6) % 66; x = u < 33 ? 98 + u : 164 - u; harbourBoat(s, Math.round(x > 97 ? x : 97), u < 33 ? 1 : -1);
  lit([255, 255, 255], [1, 0.6, 0.7], cw, 0); for (i = 0; i < 3; i++) { w = HOUSE[i]; lit(C(w[4]), [0.7, 0.45, 0.4], c, 0); rect(w[0], 12 - w[3] - 2, w[2], w[3] + 2, c); lit(C(i === 1 ? '#5878b0' : '#d05858'), [0.7, 0.5, 0.5], c, 0); rect(w[0] + 1, 12 - w[3] - 3, w[2] - 2, 1, P.sn > 0.5 ? cw : c); rect(w[0], 12 - w[3] - 2, w[2], 1, P.sn > 0.75 ? cw : c); for (x = 0; x < 2; x++) px(w[0] + 1 + x * 3, 10, s.lamp > 0.5 && (i + x) % 3 !== 2 ? [255, 214, 120] : [70, 66, 110], s.lamp > 0.5 ? 1 : 0.8); }
  lit(ISC[2], [0.5, 0.3, 0.3], c, 0); hl(109, 12, 19, c); if (P.fg > 0.03) for (y = 0; y < WY1; y++) for (x = WX0; x < W; x++) bl((y * W + x) * 3, CUR[2][0], CUR[2][1], CUR[2][2], P.fg * (y < 5 ? 0.55 : 0.78));
  windowFall(s, cw); vl(112, 0, 16, [RB[5 * 384 + 285], RB[5 * 384 + 286], RB[5 * 384 + 287]], 1);
}
function harbourBoat(s, x, f) { var c = [1e-7, 1e-7, 1e-7], y = 13 + (Math.sin(s.t * 1.2) * s.L.am > 0.9 ? -1 : 0); lit(C('#3878b8'), [0.8, 0.6, 0.6], c, 0); rect(x - 3, y + 1, 7, 1, c); rect(x - 2, y + 2, 5, 1, c); lit(C('#ffffff'), [0.9, 0.6, 0.6], c, 0); rect(x - (f > 0 ? 2 : 0), y - 1, 3, 2, c); px(x + (f > 0 ? 0 : 0), y - 1, s.lamp > 0.5 ? [255, 214, 120] : [80, 90, 130]); if (s.lamp > 0.3) px(x - 3 * f, y, [255, 120, 90], s.lamp); }
function windowFall(s, cw) {
  var P = s.L, i, x, y, n, c = CUR[10], j; n = Math.round(16 * Math.min(1, P.ra * 1.3)); for (i = 0; i < n; i++) { y = (hsh(i * 3.7) * 18 + s.rp * 0.8) % 18; x = WX0 + (hsh(i * 5.3) * 31 + y * 0.15) % 31; for (j = 0; j < 3; j++) if (y - j >= 0 && y - j < WY1) px(x, y - j, c, 0.5); }
  if (P.wt > 0.1) for (i = 0; i < 5; i++) { y = (s.t * (1.2 + hsh(i)) + hsh(i * 7) * 16) % 16; px(WX0 + 2 + i * 6, y, WHITE, 0.7 * P.wt); if (y > 1) px(WX0 + 2 + i * 6, y - 1, WHITE, 0.3 * P.wt); }
  n = Math.round(14 * Math.max(P.fk, P.sl, P.hl)); for (i = 0; i < n; i++) { y = (hsh(i * 3.7) * 16 + s.fp * (P.hl > 0.4 ? 3 : 0.8)) % 16; px(WX0 + (hsh(i * 5.3) * 31 + s.fp * 0.4 * P.bl) % 31, y, [255, 255, 255], 0.95); }
  if (P.sn > 0.1) for (x = WX0; x < W; x++) if (x < 117) { n = Math.round(P.sn * (1.2 + 1.3 * nz(x * 4, 9))); if (n) rect(x, WY1 - n, 1, n, cw); }
}

/* ---- the glass itself ---- */
function shine(s, lip) {
  var i, p, g, a0 = HW[0], a1 = HW[1], a2 = HW[2], r = 172 * a0 + 206 * a1 + 112 * a2, gg = 238 * a0 + 224 * a1 + 196 * a2, b = 212 * a0 + 144 * a1 + 214 * a2, dr = 40 * a0 + 52 * a1 + 16 * a2, dg = 128 * a0 + 92 * a1 + 60 * a2, db = 120 * a0 + 84 * a1 + 92 * a2, x, e, sx = 46 + 40 * Math.sin(s.t * 0.33), k = 1 + 0.35 * s.fa, hr = 255 * a0 + 255 * a1 + 190 * a2, hg = 255 * a0 + 228 * a1 + 216 * a2, hb = 255 * a0 + 190 * a1 + 255 * a2;
  for (i = 0; i < GRN.length; i += 2) { p = GRN[i]; g = GRN[i + 1]; if (lip && (p % 384 < 315 || p % 384 > 324 || g < 0.5)) continue; g = GRN[i + 1]; if (g < 0) bl(p, dr, dg, db, -g); else bl(p, r, gg, b, g * 0.92); }
  if (lip) return; for (i = 0; i < GLS.length; i += 3) { p = GLS[i]; x = GLS[i + 2]; e = (x - sx) / 9; bl(p, hr, hg, hb, Math.min(0.9, GLS[i + 1] * (x < 62 && p < 18 * 384 ? 0.7 : 1) * (0.75 + 0.9 * Math.exp(-e * e)) * k)); }
}

/* partly: the shadow of the clouds lies on the sea, one bright pool of light wanders over it */
function shade(s) { var x, y, i, d, a = s.L.cu * 0.4, lx = lightX(s), c = CUR[5], q = CUR[7]; for (x = 3; x < 108; x++) { d = Math.min(Math.abs(x - lx) - 10, Math.abs(x - lx + 58) - 7); d = clamp(d / 6, 0, 1); for (y = 31; y < 48; y++) { if (x < INX0[y]) continue; i = (y * W + x) * 3; if (d > 0) bl(i, c[0], c[1], c[2], a * d); if (d < 0.6 && y < 44) bl(i, q[0], q[1], q[2], a * 0.45 * (0.6 - d)); } } }

W3.add({ id: 'shipbottle', name: 'Ship in a Bottle', how: 'A three-master with cream and red sails cruises a small living sea inside a huge glass bottle; wind, rain, snow and storm come up under the glass, the lighthouse beam wanders over the wooden desk, and the harbour window shows the same weather',
  ev: [ { id: 'comet', mean: 800, dur: 6, night: true, ok: function (q) { return !q.day; } } ],
  draw: function (c, o) {
    var k = wk(c, o), s = state(k, c, o), P = s.L, dt = k.dt, a, e, i, u; surface(s); ride(s, dt); var sf = s.sfr || (s.sfr = STORMF.make({ id: 'shipbottle', x0: 8, x1: 112, y1: 34, top: 4, base: 21, ground: 32, free: [14, 56], light: 1, from: -1, size: 'medium', designs: 'A' })); STORMF.step(sf, s.L.th, s.t); s.fa = Math.max(1e-9, sf.flash); skyFill(); heavens(s);
    e = evOf(c, 'comet'); if (e && P.oc < 0.4 && !P.ms) for (i = 0; i < 14; i++) { u = e.p * 1.3 - i * 0.02; if (u > 0 && u < 1) dot(60 + u * 30, 5 + u * 11, [230, 244, 255], (1 - i / 14) * env(u, 0.1, 0.85)); }
    tones(); if (P.cu > 0.02) { a = smooth01(P.cu, 0, 1); showCloud(CU1, (s.dr * 0.9 + 6) % 170 - 40, 5, 1, a, CS); showCloud(CU2, (s.dr * 0.9 + 92) % 170 - 40, 11, 1, a, CS); } if (P.wi > 0.02) wisps(s); if (P.oc > 0.02) overcast2(s); if (P.ms > 0.02) stormMass(s); if (s.sfr.on) { var msk = []; for (var q9 = 0; q9 < 8192; q9++) msk[q9] = q9 % 128 > INX0[q9 >> 7] && q9 % 128 < INX1[q9 >> 7] ? 1 : 0; if (s.sfr.on) STORMF.draw(s.sfr, fb, 128, 64, HW, [CUR[0], CUR[1], CUR[2]], null, msk); } if (s.bow > 5) rainbow(s); rainCloud(s);
    if (s.lamp > 0.01) beam(s); if (P.fg > 0.03) bank(s, P.fg, 20, 1.3, 9, 40, 0); farSea(s); if (P.fl > 0.05) farIce(s); island(s); surf(s); gulls(s); if (P.fg > 0.03) bank(s, P.fg * 0.85, 28, 2, 9, 44, 90);
    nearSea(s); if (P.cu > 0.03) shade(s); shoal(s); deepLife(s, dt); blowhole(s); rainFall(s, 1); drawShip(s); if (P.ra * P.wt > 0.4) scuppers(s); wash(s); if (P.fm > 0.4) plume(s, dt); floes(s); if (P.fg > 0.03) bank(s, P.fg * 0.8, 35, 3.4, 15, 46, 150);
    lamps(s); rainFall(s, 0); hailFall(s); if (P.fk + P.sl > 0.02) flakes(s); slap(s, dt); beads(s); mistOn(P.mi, s); ferns(P.fe); rim(); shine(s, 0); roomPaint(s); shine(s, 1); caustic(s); windowView(s); compass(s); deskBeam(s); deskLamp(s);
  } });
