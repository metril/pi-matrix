/* Lantern Festival: a river town of layered paper on the night (and the day before) of the lanterns. Nobody is about: the lanterns themselves are the festival.
   Fixed: far cone hills, the far town along the canal; a red moon bridge x 30-84 whose round opening (centre 57,48) closes to a full ring in the water, with a roofed pavilion on its crown;
   the low two-tiered house on the left bank (x 0-25), the tall pagoda (centre 110) and the tea house (x 115-127) on the right bank, a moored boat at the left quay.
   A string of lanterns of many shapes from the house to the pavilion, from there a second one with the great carp to the pagoda; small lamps on every post of the bridge and every corner of the pagoda;
   the great lotus floats on the right. Small paper lights come down the canal through the arch, towards us, all the time. At dusk the sun stands in the opening of the bridge. */
var E7 = 1e-7, CX = 57, SX0 = 80, SY0 = 10, DX0 = 57, DY0 = 42;
/* s sky, g light, b far paper, m middle, k darkest, wa water, q stone, o1 o2 overcast, c1-c5 cloud */
var SC = {
  clear: [{ s: '#ffe4d0', g: '#ffffff', b: '#fbc0a8', m: '#ee8070', k: '#c04860', wa: '#ffcdb4', q: '#f0b0a0' }, { s: '#f8a64c', g: '#fff2b4', b: '#cc7a64', m: '#5e5c78', k: '#142a40', wa: '#d08a60', q: '#46566c' }, { s: '#8a1f48', g: '#ff7858', b: '#8c2a52', m: '#5a2050', k: '#1c0a2e', wa: '#7c2450', q: '#4c2450' }],
  partly: [{ s: '#8ed2f4', g: '#ffffff', b: '#b4e0d4', h2: '#7cc4b4', m: '#ee8a7c', k: '#b84464', wa: '#9cdcec', q: '#f4c4a4', c1: '#ffffff', c2: '#d0e4f4' }, { s: '#80bcb8', g: '#ffe6a4', b: '#7c94a4', m: '#525a84', k: '#1b1b40', wa: '#7ca0a4', q: '#4a5078', c1: '#6e7498', c2: '#ffa47c' }, { s: '#1f4484', g: '#8cbcf0', b: '#30548c', m: '#223a6c', k: '#0a1230', wa: '#2c5494', q: '#30467c', c1: '#40649c', c2: '#c4dcf8' }],
  windy: [{ s: '#a4eae0', g: '#fffde0', b: '#74cccc', h2: '#4cb0b8', m: '#f49070', k: '#b4446c', wa: '#70ccd0', q: '#f8cc90', c1: '#ffffff', c2: '#ccf0ec' }, { s: '#e4503c', g: '#ffc864', b: '#b43c48', m: '#702a50', k: '#200c32', wa: '#b84444', q: '#60284c', c1: '#8c2844', c2: '#ffb85c' }, { s: '#0c5058', g: '#58b8ac', b: '#1c6064', m: '#124448', k: '#061a24', wa: '#1a6468', q: '#1c5058', c1: '#2c7074', c2: '#a4e0d4' }],
  cloudy: [{ s: '#e8e4f0', g: '#ffffff', b: '#bcc0dc', m: '#c094b0', k: '#905c88', wa: '#c4c4dc', q: '#c8b4c8', o1: '#c8c8dc', o2: '#b4b6d0', of: '#eceaf4' }, { s: '#f4c46c', g: '#fff0b4', b: '#88809c', m: '#565274', k: '#1c1a36', wa: '#9c8890', q: '#504c6c', o1: '#7c6e8c', o2: '#685c7e', of: '#dca888' }, { s: '#a8684c', g: '#f0b070', b: '#604858', m: '#402f48', k: '#140e1e', wa: '#6c4850', q: '#48364c', o1: '#553f4e', o2: '#443344', of: '#a87860' }],
  fog: [{ s: '#eeece8', g: '#fffdf4', b: '#dcdce0', m: '#c4b8c8', k: '#a084a4', wa: '#dedee0', q: '#ccc0cc' }, { s: '#dcb49c', g: '#ffe8c8', b: '#c49c98', m: '#94748a', k: '#402e4c', wa: '#cca496', q: '#7c6480' }, { s: '#665a60', g: '#e8b06c', b: '#6e6068', m: '#4c424e', k: '#18121e', wa: '#6a5c60', q: '#52464e' }],
  rain: [{ s: '#c0dcdc', g: '#e4f4f0', b: '#8cb4c4', m: '#7494b0', k: '#64608c', wa: '#8cb8c4', q: '#7c98b0', o1: '#a4c4cc', o2: '#90b2c0', of: '#cce0e0' }, { s: '#5ca0b0', g: '#a8dcd8', b: '#3c6c88', m: '#2a4e70', k: '#0c1832', wa: '#3c7890', q: '#2c5470', o1: '#2f5a74', o2: '#264c66', of: '#5c90a0' }, { s: '#4c7cc0', g: '#90b8f0', b: '#34588c', m: '#243e6c', k: '#0a1228', wa: '#36609c', q: '#2a4678', o1: '#253f70', o2: '#1d335e', of: '#5478ac' }],
  downpour: [{ s: '#a8ccc0', g: '#d0e8dc', b: '#749c9c', m: '#5c888c', k: '#46647c', wa: '#74a8a0', q: '#6c9898', o1: '#80a8a4', o2: '#6e9896', of: '#a4c4bc' }, { s: '#6caca4', g: '#acd8c4', b: '#3c7478', m: '#2a5460', k: '#0c1c2a', wa: '#3c807c', q: '#2e6064', o1: '#2c5c60', o2: '#224c52', of: '#588c88' }, { s: '#409484', g: '#84d4bc', b: '#28645f', m: '#1c484a', k: '#07181c', wa: '#2c746c', q: '#22585a', o1: '#1c4a4c', o2: '#163e42', of: '#448078' }],
  hail: [{ s: '#ecf6ff', g: '#ffffff', b: '#a4bce0', m: '#9094c8', k: '#7060a0', wa: '#a8c4e4', q: '#a8b0d8', o1: '#a4b0d0', o2: '#8e9cc2', of: '#dce8f8' }, { s: '#f8964c', g: '#ffe0a0', b: '#8c5e6c', m: '#4e4060', k: '#181534', wa: '#a86c60', q: '#54486c', o1: '#484e70', o2: '#3c4260', of: '#f0a068' }, { s: '#6880b8', g: '#a8b8e8', b: '#404c7c', m: '#2a335a', k: '#0d1126', wa: '#4860a0', q: '#384470', o1: '#262e52', o2: '#1e2544', of: '#7484b4' }],
  sleet: [{ s: '#d0ccc8', g: '#ece8e0', b: '#a8a4b0', m: '#94889c', k: '#74627c', wa: '#a4a4b0', q: '#a49ca8', o1: '#b0acb2', o2: '#9c98a4', of: '#ccc8cc' }, { s: '#b0b4b0', g: '#d8d8c8', b: '#767a84', m: '#4e505f', k: '#1c1b28', wa: '#7c848c', q: '#5a5c6a', o1: '#5c626c', o2: '#4e535e', of: '#989e9e' }, { s: '#8c7458', g: '#d0b084', b: '#585050', m: '#3b363c', k: '#141118', wa: '#605850', q: '#4a444a', o1: '#38333a', o2: '#2e2a30', of: '#806c58' }],
  snow: [{ s: '#d4e4fc', g: '#ffffff', b: '#c0d0f4', m: '#c890b4', k: '#b84c68', wa: '#98b4e4', q: '#ffffff', sh: '#c4d4f4' }, { s: '#f4b494', g: '#fff0cc', b: '#a894bc', m: '#5c68a4', k: '#20285e', wa: '#8c84b8', q: '#c4d0f4', sh: '#8c9cd4' }, { s: '#2c4094', g: '#98a8f4', b: '#4456a8', m: '#2c3a78', k: '#0e1334', wa: '#30489c', q: '#aebcf4', sh: '#6478cc' }],
  lightning: [{ s: '#f4d8f4', g: '#fffaf0', b: '#b4a4e0', m: '#a884c4', k: '#46307c', wa: '#c4bcf0', q: '#c4acd8', c1: '#746cc4', c2: '#5a50a8', c3: '#9c94e4', c4: '#c8c4ff', c5: '#40387c' }, { s: '#dc7c4c', g: '#ffd894', b: '#94505c', m: '#54344c', k: '#1c0c24', wa: '#ac5c50', q: '#583648', c1: '#8c4468', c2: '#643054', c3: '#c46c70', c4: '#ffb890', c5: '#44203c' }, { s: '#7c3c90', g: '#f0b8f0', b: '#58387c', m: '#40286c', k: '#120a24', wa: '#6c3c88', q: '#50347c', c1: '#4a5ca0', c2: '#34407c', c3: '#7088c8', c4: '#a8c4f4', c5: '#1e2650' }],
  storm: [{ s: '#f8e4a0', g: '#fffbd4', b: '#9498a8', m: '#707898', k: '#545484', wa: '#8898a8', q: '#7c84a0', o1: '#808aa4', o2: '#6c7694', of: '#c8c8b4' }, { s: '#e8bc50', g: '#fff0a0', b: '#66666c', m: '#404558', k: '#0e1022', wa: '#7c7c70', q: '#484c60', o1: '#383e54', o2: '#2a3046', of: '#988c60' }, { s: '#5ca8b0', g: '#b0ecdc', b: '#345c6c', m: '#1f4050', k: '#06121c', wa: '#34707c', q: '#264c5a', o1: '#17303e', o2: '#0f2330', of: '#4c808c' }] };
/* tables run clear, cloudy, rain, snow, storm, windy, partly, fog, downpour, hail, sleet, lightning */
var GS = [[0.6, 0.95, 0.75], [0.35, 0.9, 0.7], [0.45, 0.9, 0.75], [0.5, 0.9, 0.7], [0.6, 0.95, 0.8], [0.5, 0.95, 0.75], [0.45, 0.95, 0.7], [0.4, 0.8, 0.5], [0.4, 0.85, 0.8], [0.55, 0.95, 0.75], [0.4, 0.85, 0.75], [0.5, 0.95, 0.75]];
var RISE = [0, 0, 0.6, 0, 1.6, 0, 0, 0, 3.6, 0.3, 0, 0], GST = [0.08, 0.06, 0.1, 0.05, 1.25, 1, 0.3, 0.03, 0.16, 0.2, 0.16, 0.02], RUN = [1, 0.8, 1.2, 0.6, 2.4, 1.9, 1.1, 0.75, 2.7, 1.1, 0.7, 0.7],
  LON = [[0, 1, 1], [0, 1, 1], [1, 1, 1], [0.8, 1, 1], [1, 1, 1], [0, 1, 1], [0, 1, 1], [1, 1, 1], [0.9, 1, 1], [0, 1, 1], [0.9, 1, 1], [0, 1, 1]],
  WET = { rain: 1, downpour: 1, hail: 1, sleet: 1 }, RB = ['#a48cf0', '#64b0f0', '#6cd0a0', '#fce470', '#ffa858', '#f8687c'];

/* ---- papers: depth, colour, flags (n: thin things without rim and shadow, r: no rim) ---- */
var PAP = {
  nul: [0, '', 'r'], sk0: [0, '', 'n'], sk1: [0.02, '', 'n'], sk2: [0.04, '', 'n'], sk3: [0.06, '', 'n'], cl3: [0.46, '', 'n'], cl1: [0.55, '', 'n'], cl2: [0.62, '', 'n'], th1: [0.6, '', 'n'], th2: [0.6, '', 'n'], th3: [0.6, '', 'n'], th4: [0.6, '', 'n'], th5: [0.6, '', 'n'], ov2: [0.7, '', 'r'], ov1: [0.8, '', 'r'],
  b1: [1, '', ''], b2: [1.3, '', ''], lz0: [1.5, '', 'n'], vt: [1.7, '#ffd8c4', 'r'], vr: [1.75, '#d87c94', 'r'], vw: [1.76, '#a86484', 'n'], bk: [1.8, '#dcb4b0', 'r'], fwt: [1.9, '', 'n'], lz1: [2.3, '', 'n'], lz1c: [2.3, '', 'n'], lz2: [2.4, '', 'n'], lz2c: [2.4, '', 'n'],
  pw: [2.7, '#ffecd4', ''], pws: [2.7, '#ecc4b8', 'r'], pc: [2.72, '#e45450', 'n'], pwn: [2.73, '#b0688c', 'n'], pr: [2.9, '#3ca898', ''], prd: [2.9, '#287c84', 'r'], prl: [2.9, '#7cd8b8', 'r'], gold: [2.95, '#ffd05c', 'n'],
  br: [3.2, '#f0605c', ''], brs: [3.2, '#cc4058', 'r'], brl: [3.2, '#ffa890', 'r'], bra: [3.1, '#a43454', 'r'], ral: [3.3, '#ffe0c0', 'n'], pvc: [3.25, '#d83c50', 'n'], pvb: [3.22, '#ffdcc0', 'n'], pv: [3.35, '#3ca898', ''], pvd: [3.35, '#287c84', 'r'], pvl: [3.35, '#7cd8b8', 'r'],
  hw: [3.6, '#ffe0cc', ''], hws: [3.6, '#ecb8b4', 'r'], hc: [3.62, '#e45450', 'n'], hwn: [3.63, '#a8648c', 'n'], hr: [3.8, '#5c74c4', ''], hrd: [3.8, '#40549c', 'r'], hrl: [3.8, '#90acec', 'r'],
  tw: [3.86, '#ffd4b0', ''], tws: [3.86, '#e8a898', 'r'], tc: [3.88, '#c84454', 'n'], twn: [3.89, '#a0608c', 'n'], tr: [3.95, '#8c64bc', ''], trd: [3.95, '#684894', 'r'], trl: [3.95, '#b894e4', 'r'], chm: [3.94, '#d87c80', 'n'],
  qy: [4, '', 'r'], qyl: [4, '', 'n'], qyf: [4.02, '', 'n'], pst: [4.05, '#a04c60', 'n'],
  wdt: [2.65, '#58a878', 'n'], wdl: [2.65, '#90cc84', 'n'], wdk: [2.64, '#986070', 'n'],
  str: [4.4, '#7c3c5c', 'n'], lan: [4.6, '#f06050', 'r'], crp: [4.7, '#f88040', 'r'],
  wat: [5.1, '', 'n'], bo: [5.3, '#3c7c94', 'r'], bol: [5.31, '#ffe0b4', 'n'], bom: [5.28, '#e8b070', 'r'], bod: [5.29, '#b87c5c', 'n'], boi: [5.27, '#7c4c6c', 'n'], lot: [5.6, '#ff90b4', 'r'] };
var LITP = { lz0: ['#ffc860', '#fff6b8', '#ffc860'], lz1: ['#ffac48', '#ff8c2c', '#ff9c3c'], lz1c: ['#ffe088', '#fff8c4', '#ffe894'], lz2: ['#f89838', '#fb8428', '#ff8c30'], lz2c: ['#ffd870', '#fff0a4', '#ffe48c'] };
var mats = {}, pal = {}, gl = {}, DEP = {}, ROOFN = /^(pr|pv|hr|tr)[dl]?$/;
(function () {
  var nm, h, q, f, ti;
  for (nm in PAP) { q = PAP[nm]; f = { g: q[0] < 0.1 ? 1 : q[0] < 0.9 ? 0.12 : 0 }; DEP[nm] = q[0]; if (q[2]) f.nc = f.nr = 1; if (q[2] === 'n') f.ns = 1; mats[nm] = [q[0], '#ffffff', '#ffffff', '#ffffff', f]; }
  mats.b1[4].g = 0.22; mats.b2[4].g = 0.2; mats.wat[4].g = 0.05; mats.fwt[4].g = 0.3;
  WXN.forEach(function (wx, n) {
    var P = pal[wx] = {}, dull = [0, 0.1, 0.12, 0.03, 0.26, 0, 0, 0.06, 0.2, 0.03, 0.16, 0.04][n], o, e, c;
    function put(nm, h, c) { (P[nm] || (P[nm] = ['#ffffff', '#ffffff', '#ffffff']))[h] = hx(c); }
    for (h = 0; h < 3; h++) {
      e = SC[wx][h]; o = e.o1 || n === 7 ? 0 : 1;
      put('nul', h, e.s); put('sk0', h, mix(e.s, e.g, [0.6, 0.62, 0.42][h] * o)); put('sk1', h, mix(e.s, e.g, [0.34, 0.34, 0.24][h] * o)); put('sk2', h, mix(e.s, e.g, [0.14, 0.13, 0.09][h] * o)); put('sk3', h, e.o1 ? e.s : mix(e.s, e.b, [0.05, 0.12, 0.14][h] * o));
      put('cl1', h, e.o1 || !e.c1 || n === 11 ? mix(e.s, e.g, 0.5) : e.c1); put('cl2', h, n !== 11 && e.c2 || mix(e.s, e.b, 0.5)); put('cl3', h, n !== 11 && e.c1 ? mix(e.c1, e.c2, 0.45) : mix(e.s, e.g, 0.3));
      put('ov1', h, e.o2 || mix(e.s, e.b, 0.5)); put('ov2', h, e.o1 || mix(e.s, e.b, 0.3)); for (ti = 1; ti < 6; ti++) put('th' + ti, h, SC.lightning[h]['c' + ti]);
      put('b1', h, mix(e.b, e.s, 0.28)); put('b2', h, e.h2 ? mix(e.h2, e.b, 0.3) : mix(e.b, e.m, 0.35)); put('wat', h, e.wa); put('fwt', h, mix(e.wa, e.g, 0.3)); put('qy', h, mix(e.q, e.g, 0.1)); put('qyl', h, mix(e.q, e.g, h ? 0.3 : 0.5)); put('qyf', h, mix(e.q, e.k, h ? 0.3 : 0.2));
      for (nm in PAP) { c = PAP[nm][1]; if (!c) continue; o = mix(c, e.b, n === 7 ? 0.16 : h ? 0.1 : 0.03 + dull * 0.4); if (/^(v[trw]|bk)$/.test(nm)) o = mix(o, e.m, h ? 0.55 : 0.4); put(nm, h, mix(o, e.k, [dull * 0.7, 0.32, 0.38][h])); }
      for (nm in LITP) put(nm, h, LITP[nm][h]);
    }
    gl[wx] = { x: [SX0 + 0.01, DX0 + 0.01, SX0 + 0.01], y: [SY0 + 6.01, DY0 + 0.01, SY0 + 8.01], r: 86.01, c: [SC[wx][0].g, SC[wx][1].g, SC[wx][2].g], s: GS[n] };
  });
  for (nm in mats) for (h = 0; h < 3; h++) { if (!pal.clear[nm]) throw new Error('no colour ' + nm); mats[nm][h + 1] = pal.clear[nm][h]; }
})();

/* ---- helpers ---- */
function ap(v, t, d) { return v < t ? m_min(t, v + d) : m_max(t, v - d); }
function hour(S, w3) { var h = S.H; return S.H = w3[2] > (h === 2 ? 0.35 : 0.45) ? 2 : w3[0] > (h === 0 ? 0.4 : 0.6) ? 0 : 1; }
function blend(o, c, a) { fb[o] += (c[0] - fb[o]) * a; fb[o + 1] += (c[1] - fb[o + 1]) * a; fb[o + 2] += (c[2] - fb[o + 2]) * a; }
function MIX3(f, S, w3) { var i, h, r = [0.1, 0.1, 0.1], c, s = 1e-7, w; for (i = 0; i < 12; i++) if (S.W[i] > 0.02) for (h = 0; h < 3; h++) { w = S.W[i] * w3[h]; if (w < 0.01) continue; c = f(i, h); r[0] += c[0] * w; r[1] += c[1] * w; r[2] += c[2] * w; s += w; } return [r[0] / s, r[1] / s, r[2] / s]; }
function SCOL(k, S, w3) { return MIX3(function (i, h) { return C(SC[WXN[i]][h][k]); }, S, w3); }
function PCOL(nm, S, w3) { return MIX3(function (i, h) { return C(pal[WXN[i]][nm][h]); }, S, w3); }
function PW(p, x) { var i; if (x < p[0][0] || x > p[p.length - 1][0]) return 99; for (i = 1; i < p.length; i++) if (x <= p[i][0]) return p[i - 1][1] + (p[i][1] - p[i - 1][1]) * (x - p[i - 1][0]) / m_max(0.001, p[i][0] - p[i - 1][0]); return 99; }
function pick3(a, S, w3) { var i, s = 1e-7; for (i = 0; i < 12; i++) if (S.W[i] > 0.01) s += S.W[i] * (a[i][0] * w3[0] + a[i][1] * w3[1] + a[i][2] * w3[2]); return s; }
function mix3(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
function fx3(x, y, r, g, b, a) { if (x < 0 || y < 0 || x > 127 || y > 63) return; var o = (y * W + x) * 3; fb[o] += (r - fb[o]) * a; fb[o + 1] += (g - fb[o + 1]) * a; fb[o + 2] += (b - fb[o + 2]) * a; }

/* ---- the fixed town ---- */
var ROOFS = [], TOPY = new Float32Array(128), DRY = null;
function ROOF(cx, wt, wb, y, h, m, tip) { /* cut-paper roof: ridge width wt, eave width wb, sweeping out below, corners turned up */
  var j, u, w, a, b, R = [], c; for (j = 0; j < h; j++) { u = h > 1 ? j / (h - 1) : 1; w = wt + (wb - wt) * (0.72 * u * u + 0.28 * u); a = m_round(cx - w / 2); b = m_round(cx + w / 2) - 1; zr(a, y + j, b - a + 1, 1, j === h - 1 ? m[1] : m[0]); if (j < h - 1) { c = m_round((b - a) * 0.62); zr(a + c, y + j, b - a - c + 1, 1, m[1]); zr(a + 1, y + j, m_max(1, m_round((b - a) * 0.22)), 1, j ? m[0] : m[2]); } R.push([y + j, a, b]); }
  a = R[h - 1][1]; b = R[h - 1][2]; zr(a - 1, y + h - 2, 2, 1, m[0]); zr(b, y + h - 2, 2, 1, m[0]); if (tip) { zs(a - 2, y + h - 3, m[2]); zs(b + 2, y + h - 3, m[2]); }
  ROOFS.push({ r: R, h: h, cx: cx });
}
function deck(x) { var d = m_abs(x - CX); return d > 27 ? 46 : 46 - 15 * (0.5 + 0.5 * m_cos(PI * d / 27)); }
/* windows in the order in which they light up: [x, y, w, h, material] */
var WINS = [[2, 41, 4, 4, 'hwn'], [9, 41, 4, 4, 'hwn'], [15, 41, 4, 4, 'hwn'], [2, 33, 3, 2, 'hwn'], [7, 33, 3, 2, 'hwn'], [118, 40, 3, 4, 'twn'], [123, 40, 4, 4, 'twn'], [102, 39, 3, 4, 'pwn'], [109, 39, 3, 5, 'pwn'], [104, 31, 3, 3, 'pwn'], [109, 31, 3, 3, 'pwn'], [114, 31, 3, 3, 'pwn'], [106, 23, 2, 3, 'pwn'], [112, 23, 2, 3, 'pwn'], [109, 15, 3, 3, 'pwn']];
/* the small lamps: on the posts of the bridge, on the corners of the pagoda: [x, y] */
var SMALL = [[35, 41], [40, 37], [45, 32], [69, 32], [74, 37], [79, 41], [94, 38], [96, 30], [98, 22], [101, 14], [119, 14], [122, 22], [124, 30]];
function BUILD(M) {
  var x, y, i, q, d, w; zr(0, 0, W, H, M.sk3); ROOFS = [];
  /* cone hills of the river country: steep, few, paler behind */
  zh(function (x) { return 45 - 17 * m_exp(-m_pow(m_abs(x - 31) / 9, 1.5)) - 9 * gs(x, 19, 8) - 17 * gs(x, 87, 7) - 7 * gs(x, 97, 9) + 1.5 * gs(x, 57, 14) + 0.5 * torn(x * 0.5); }, M.b1, 48);
  zh(function (x) { return 46 - 6 * gs(x, 40, 5) - 4 * gs(x, 30, 9) - 7 * gs(x, 78, 5) - 5 * gs(x, 96, 10); }, M.b2, 48);
  /* the far town: gables along both banks, smaller towards the arch */
  [[26, 42, 6, 5], [33, 43, 5, 4], [80, 42, 6, 5], [87, 41, 7, 6]].forEach(function (h, i) { zr(h[0], h[1], h[2], h[3], M.vt); zr(h[0] - 1, h[1] - 1, h[2] + 2, 1, M.vr); zr(h[0], h[1] - 2, h[2], 1, M.vr); if (h[2] > 4) { zr(h[0] + 1, h[1] + 1, 1, 2, M.vw); zr(h[0] + 4, h[1] + 1, 1, 2, M.vw); } });
  zr(0, 46, W, 2, M.bk); zr(44, 45, 27, 4, M.fwt); zr(51, 44, 13, 1, M.fwt);
  /* a willow on the bank behind the bridge is drawn live. the pagoda: four storeys */
  for (i = 0; i < 4; i++) { w = 21 - i * 3; y = 38 - i * 8; q = 110 - (w >> 1); zr(q, y, w, 8, M.pw); zr(110 + m_floor(w * 0.18), y, w - (w >> 1) - m_floor(w * 0.18), 8, M.pws); for (d = 0; d < 4; d++) zr(q + m_round(d * (w - 1) / 3), y, 1, 8, M.pc); zr(q, y + 7, w, 1, M.pc); }
  WINS.forEach(function (w) { zr(w[0], w[1], w[2], w[3], M[w[4]]); });
  ROOF(110, 20, 31, 34, 4, [M.pr, M.prd, M.prl], 1); ROOF(110, 17, 27, 26, 4, [M.pr, M.prd, M.prl], 1); ROOF(110, 14, 23, 18, 4, [M.pr, M.prd, M.prl], 1); ROOF(110, 3, 18, 9, 5, [M.pr, M.prd, M.prl], 1); zr(110, 6, 1, 3, M.gold); zr(109, 8, 3, 1, M.gold);
  /* the moon bridge */
  for (x = 28; x < 87; x++) { y = m_round(deck(x)); d = m_abs(x - CX); for (; y < 64; y++) { q = m_sqrt(d * d + (y - 48) * (y - 48)); if (q < 12.4) { if (q > 10.8 && x > CX && y < 49) zs(x, y, M.bra); continue; } zs(x, y, q < 14 ? M.brl : y - deck(x) < 1.2 ? M.brl : x > CX + 14 || q < 15 ? M.brs : M.br); } }
  for (x = 33; x < 83; x++) { y = m_round(deck(x)) - 3; d = m_abs(x - CX); if (d < 6) continue; zs(x, y, M.ral); if (d % 5 === 2) zr(x, y - 1, 1, 4, M.pvc); }
  /* its pavilion */
  zr(50, 24, 14, 1, M.pvb); [50, 54, 59, 63].forEach(function (x) { zr(x, 24, 1, 8, M.pvc); }); zr(50, 29, 14, 1, M.ral); ROOF(57, 4, 19, 18, 6, [M.pv, M.pvd, M.pvl], 1); zr(56, 17, 2, 1, M.gold);
  /* the low house on the left bank */
  zr(0, 32, 13, 4, M.hw); zr(8, 32, 5, 4, M.hws); zr(0, 40, 21, 6, M.hw); zr(14, 40, 7, 6, M.hws); [0, 7, 13, 20].forEach(function (x) { zr(x, 40, 1, 6, M.hc); }); zr(12, 32, 1, 4, M.hc); zr(5, 32, 1, 4, M.hc); WINS.forEach(function (w, i) { if (i < 5) zr(w[0], w[1], w[2], w[3], M.hwn); });
  ROOF(2, 20, 31, 27, 5, [M.hr, M.hrd, M.hrl], 1); ROOF(4, 24, 41, 36, 4, [M.hr, M.hrd, M.hrl], 1); zr(11, 26, 2, 1, M.hrl);
  /* the tea house in front of the pagoda */
  zr(116, 38, 12, 8, M.tw); zr(123, 38, 5, 8, M.tws); [116, 121, 127].forEach(function (x) { zr(x, 38, 1, 8, M.tc); }); zr(118, 40, 3, 4, M.twn); zr(123, 40, 4, 4, M.twn); ROOF(125, 15, 25, 33, 5, [M.tr, M.trd, M.trl], 1); zr(123, 29, 3, 5, M.chm); zr(122, 29, 5, 1, M.trd);
  /* quays with steps to the water */
  zr(0, 46, 33, 1, M.qyl); zr(0, 47, 33, 17, M.qyf); zr(82, 46, 46, 1, M.qyl); zr(82, 47, 46, 17, M.qyf); for (i = 0; i < 9; i++) { zr(2 + i * 4 - (i > 7 ? 60 : 0), 47, 1, 1, M.qyl); zr(84 + i * 5, 47, 1, 1, M.qyl); } zr(29, 44, 1, 3, M.pst); zr(86, 44, 1, 3, M.pst);
  if (!DRY) { DRY = new Uint8Array(W * H); for (x = 0; x < 128; x++) { for (y = 0; y < 63; y++) if (DD[B[pI(x, y)]] >= 2.6) break; TOPY[x] = m_min(y, 58); } for (y = 24; y < 31; y++) for (x = 50; x < 64; x++) DRY[y * W + x] = 1; }
}

/* ---- lanterns: every one its own shape. a light, b middle, c shade, k frame, t tassel ---- */
var SPR = {
  round: ['...k...', '..kkk..', '.abbbc.', 'aabbbcc', 'aabbbcc', 'aabbbcc', '.abbbc.', '..kkk..', '...t...', '...t...'],
  tube: ['..k..', '.kkk.', 'abbbc', 'abbbc', 'abbbc', 'kkkkk', 'abbbc', 'abbbc', 'abbbc', '.kkk.', '.t.t.'],
  moon: ['...k..', '..aab.', '.aab..', 'aab...', 'aab...', 'aab...', '.aabb.', '..bbbc', '....t.', '....t.'],
  melon: ['....k....', '...kkk...', '.aabkbcc.', 'aabbkbbcc', 'aabbkbbcc', '.aabkbcc.', '...kkk...', '...t.t...'],
  gourd: ['..k..', '.abc.', 'abbbc', '.abc.', '.kkk.', 'abbbc', 'abbbc', 'abbbc', '.abc.', '..k..', '..t..'],
  palace: ['...k...', '..kkk..', '.abbbc.', '.abbbc.', '.abbbc.', '..kkk..', '...t...'],
  bell: ['..k..', '..k..', '.abc.', '.abc.', 'abbbc', 'kkkkk', '..t..'],
  gem: ['...k...', '..abb..', '.abbbc.', 'aabbbcc', '.abbbc.', '..bbc..', '...k...', '...t...'] };
/* paper by day [light, middle, shade], burning [core, body, rim] */
var HUE = [[['#ff9c84', '#f4504c', '#c42c50'], ['#ffe890', '#ff7c38', '#ec3430']], [['#fff0a0', '#ffd048', '#f0a03c'], ['#fff8b8', '#ffcc48', '#f89020']], [['#fff8d0', '#ffe884', '#f0c060'], ['#fffbd8', '#ffe884', '#f8bc48']], [['#ffc890', '#ff9440', '#e06438'], ['#ffec98', '#ff9c34', '#f06420']], [['#b8f0c0', '#58c890', '#2c9488'], ['#f8ffc0', '#a8f090', '#4cd09c']], [['#ffd0b0', '#f87068', '#c84060'], ['#fff0a0', '#ff9448', '#f04c38']], [['#d4c8ff', '#9c84ec', '#6c5cc0'], ['#fff0f8', '#d8a8ff', '#a478f8']], [['#ffd0e4', '#ff84b4', '#d85490'], ['#fff4d8', '#ffb0c8', '#ff7cac']]];
var KC = ['#8c3458', '#e8a848'];
/* [string or -1, place on it or x, y, shape, hue] in the order in which they light */
var LN = [[-1, 23, 41, 'bell', 6], [0, 0.13, 0, 'round', 0], [0, 0.345, 0, 'tube', 1], [0, 0.56, 0, 'moon', 2], [0, 0.82, 0, 'melon', 3], [-1, 57, 25, 'palace', 5], [1, 0.09, 0, 'gourd', 4], [-1, 113, 39, 'gem', 7]], NL = LN.length;
(function () { var q, r, i, j, n, L, cx, cy, a, u; for (q in SPR) { r = SPR[q]; L = SPR[q] = { w: r[0].length, h: r.length, p: [], top: [] }; a = 0; n = 0; cy = 0; for (j = 0; j < r.length; j++) if (/[abc]/.test(r[j])) { cy += j; n++; } cy /= n; cx = (L.w - 1) / 2 - (q === 'moon' ? 1.2 : 0); L.cy = cy;
  for (j = 0; j < r.length; j++) for (i = 0; i < L.w; i++) { u = r[j].charAt(i); if (u === '.') continue; a = m_sqrt((i - cx) * (i - cx) + (j - cy) * (j - cy) * 0.7); L.p.push(i - (L.w >> 1), j, 'abckt'.indexOf(u), m_min(1, a / (L.w * 0.56))); }
  for (i = 0; i < L.w; i++) { for (j = 1; j < r.length; j++) if (/[abc]/.test(r[j].charAt(i)) || j < 3 && r[j].charAt(i) === 'k') break; L.top.push(j < r.length - 2 ? j : -1); } } })();
var CARP = [
  '..........fff.............',
  '........fffffff..........f',
  '.....oorrrrrooooo.......ff',
  '...ooooorrrrsoosoo.....fff',
  '..oooooosrrsoosoosoo..fff.',
  '.oeeooooosoosoosoorrofff..',
  'ooeewooosoosoosoosrrrff...',
  '.oowwoogosoosoosoorroffff.',
  '..wwwwwggwwoosoosoo...ffff',
  '...wwwwwggwwwwwwww.....fff',
  '......wwfffwwwff........ff',
  '.........fff...f..........'], CW = 26, CH = 12, CO = new Int8Array(26);
var CHU = { o: ['#ff8c44', '#ff9838'], r: ['#ec4048', '#f84838'], s: ['#ffbc6c', '#ffc858'], w: ['#fff4e0', '#fff0b8'], f: ['#ffac4c', '#ffbc50'], g: ['#ffcc6c', '#ffe488'], e: ['#4c2848', '#6c2c40'] };
var LOTUS = [
  '...........q...........',
  '......q...qqq...q......',
  '......qq.qqiqq.qq......',
  '..p...qiqqiiiqqiq...p..',
  '..pp..qiiqiyiqiiq..pp..',
  '..pqp.pqiqyyyqiqp.pqp..',
  '..pqqppqiqyyyqiqppqqp..',
  '...pqqqpqiyyyiqpqqqp...',
  '...dpqqqpqyyyqpqqqpd...',
  '.ggg.dppqppyppqppd.ggg.',
  '..gggghhddddddddhhggg..'], LHU = { p: ['#f868a0', '#ff7ca4'], q: ['#ffa8c8', '#ffb4b8'], i: ['#ffd8e4', '#ffe4c4'], y: ['#ffe080', '#fffbd0'], d: ['#c84484', '#e8587c'], g: ['#58b890', '#7cc484'], h: ['#388c80', '#549c78'] };

/* ---- wind, strings ---- */
function GU(S, x) { var u = m_sin(x * 0.045 - S.T * 1.05) + 0.5 * m_sin(x * 0.02 - S.T * 0.47); return clamp(u * 0.75, 0, 1); }
function BRZ(S, x) { var u = (x - S.bx) / 9; return S.bz * m_exp(-u * u); }
var A0_ = [13, 27, 47, 24], A1_ = [67, 24, 99, 17];
function STRP(S, n, u) { var a = n ? A1_ : A0_, q = 4 * u * (1 - u), x = a[0] + (a[2] - a[0]) * u; S.py = a[1] + (a[3] - a[1]) * u + q * (S.sag[n] - 0.9 * S.gst * GU(S, x)); S.px = x + q * 1.7 * S.gst * GU(S, x); }
function WORKS(S, dt) {
  var i, a, f, x, L, w = S.wi; S.gst += clamp(GST[w] - S.gst, -dt * 0.12, dt * 0.12); S.mo += clamp(RISE[w] - S.mo, -dt * 0.22, dt * 0.3); S.run += clamp(RUN[w] - S.run, -dt * 0.15, dt * 0.15);
  S.bz = S.P[0] + 0.7 * S.P[1] + 0.8 * S.P[6] + 0.45 * S.P[7] + 0.35 * S.P[3]; S.bx = ((S.T * 11 + 150) % 200) - 24;
  S.sag[0] += (4.6 + 2 * S.G[8] + 1.2 * S.G[3] + 0.8 * S.G[10] + 0.5 * S.G[2] - S.sag[0]) * m_min(1, dt * 0.5); S.sag[1] += (4 + 1.6 * S.G[8] + S.G[3] + 0.6 * S.G[10] - S.sag[1]) * m_min(1, dt * 0.5);
  for (i = 0; i <= NL; i++) { L = i < NL ? LN[i] : null; x = L ? L[0] < 0 ? L[1] : L[0] ? 72 : 13 + 34 * L[1] : 84; f = 7.4 * S.gst * (0.34 + 0.9 * GU(S, x)) + 3.1 * BRZ(S, x); if (i === 5) f *= 0.3; a = 9 * (f - S.an[i]) - 1.5 * S.av[i]; S.av[i] += a * dt; S.an[i] = clamp(S.an[i] + S.av[i] * dt, -4, 6); a = -60 * S.by[i] - 5 * S.bv[i]; S.bv[i] += a * dt; S.by[i] = clamp(S.by[i] + S.bv[i] * dt, -2, 2); }
  S.cph += dt * (1.5 + 2.6 * S.gst * (0.4 + GU(S, 84)) + 1.6 * BRZ(S, 84)); S.camp = 0.55 + 1.7 * S.gst * (0.3 + GU(S, 84)) + 1.1 * BRZ(S, 84);
}
function LANTPOS(S, i) { var L = LN[i], p = SPR[L[3]], a = S.an[i]; if (L[0] < 0) { S.px = L[1]; S.py = L[2]; } else STRP(S, L[0], L[1]); S.lx[i] = m_round(S.px + a * (L[0] < 0 ? 0.55 : 1)); S.ly[i] = m_round(S.py + 1 - 0.075 * a * a + S.by[i]); }
function STRINGS(S, M) {
  var n, i, x, y, L, p, q, j, m = M.lan; for (n = 0; n < 2; n++) for (i = 0; i <= 44; i++) { STRP(S, n, i / 44); zs(m_round(S.px), m_round(S.py), M.str); }
  for (i = 0; i < NL; i++) { LANTPOS(S, i); L = LN[i]; p = SPR[L[3]]; q = p.p; x = S.lx[i]; y = S.ly[i]; for (j = 0; j < q.length; j += 4) zs(x + q[j], y + q[j + 1], m); }
  CARPIN(S, M);
}
function CARPIN(S, M) { /* the carp hangs on two threads; its body moves from the head to the tail */
  var i, j, x, y, r, a = S.an[NL], m = M.crp; STRP(S, 1, 0.58); S.cx_ = x = m_round(S.px + a * 0.8 - 13); S.cy_ = y = m_round(S.py + 3 + S.by[NL]); for (i = 0; i < CW; i++) CO[i] = m_round(S.camp * m_pow(i / 25, 1.3) * 1.5 * m_sin(S.cph - i * 0.2) - 0.02 * i * a);
  STRP(S, 1, 0.4); zl(S.px, S.py, x + 7, y + 2, M.str); STRP(S, 1, 0.72); zl(S.px, S.py, x + 15, y + 1 + CO[15], M.str); for (j = 0; j < CH; j++) { r = CARP[j]; for (i = 0; i < CW; i++) if (r.charCodeAt(i) !== 46) zs(x + i, y + j + CO[i], m); }
}
function WILLOW(S, M) { /* small willow on the bank behind the bridge's foot: its strands lean with every breath */
  var i, j, n, x, b, w; for (j = 0; j < 9; j++) zs(91 - (j > 5 ? 1 : 0), 45 - j, M.wdk); for (i = 0; i < 9; i++) { n = 5 + m_floor(hsh(i * 2.7) * 5); b = 87 + i; w = 2.8 * S.gst * (0.3 + GU(S, 90)) + 2.4 * BRZ(S, 90) + 0.4 * m_sin(S.T * 0.9 + i); for (j = 0; j < n; j++) zs(m_round(b + w * j * j / 60), 36 + m_abs(i - 4) * 0.6 + j, (i + j) % 3 ? M.wdt : M.wdl); }
}

/* ---- water ---- */
var WVY = new Float32Array(128);
function SAW(u) { u = u - m_floor(u); return u < 0.72 ? m_pow(u / 0.72, 1.7) : 1 - (u - 0.72) / 0.28; }
function lvl(S) { return m_round(49 - S.mo); }
function WATER(S, M) {
  var x, y, i, b, y0 = 49 - S.mo, am = 2.4 * S.P[4] + 0.5 * S.P[5] + 0.5 * S.P[8], d = DD[M.wat], T = S.T; for (x = 0; x < 128; x++) { b = y0 - (am > 0.05 ? am * SAW((x - T * 8) / 23 + 0.18 * m_sin(x * 0.05)) - am * 0.35 : 0); WVY[x] = b; for (y = m_round(b); y < 64; y++) { i = pI(x, y); if (DD[B[i]] <= d) B[i] = M.wat; } } }
function BOAT(S, M) { /* moored at the steps, rocking; a mat roof, nobody aboard */
  var x = 17, y = m_round(WVY[17] + 1 + 0.5 * m_sin(S.T * 0.8)), t = m_sin(S.T * 0.8 + 1) * (0.6 + S.P[4] + 0.6 * S.P[5]) > 0.9 ? 1 : 0; zr(x - 8, y, 17, 2, M.bo); zr(x - 6, y + 2, 13, 1, M.boi); zr(x - 10, y - 1 + t, 3, 1, M.bol); zr(x + 8, y - 1 - t, 3, 1, M.bol); zr(x - 7, y - 1 + (t ? 0 : 0), 16, 1, M.bol); zr(x - 4, y - 5, 8, 1, M.bom); zr(x - 5, y - 4, 10, 3, M.bom); for (t = 0; t < 3; t++) zr(x - 3 + t * 3, y - 5, 1, 4, M.bod); zr(x + 3, y - 3, 2, 2, M.boi); S.boy = y; zl(29, 45, x + 10, y - 2, M.str); }

/* ---- sky ---- */
function SKYB(S, M) { if (S.W[0] + S.W[5] + S.W[6] + S.W[7] + S.W[11] < 0.01) return; var x, y, T = S.T, i, a, b, c, s3 = M.sk3, m0 = M.sk0, m1 = M.sk1, m2 = M.sk2;
  for (x = 0; x < W; x++) { a = m_round(12 + x * 0.05 + 2.6 * m_sin(x * 0.034 + T * 0.05) + 0.8 * torn(x * 0.16 + T * 0.25)); b = m_round(23 - x * 0.035 + 2.4 * m_sin(x * 0.041 - T * 0.04 + 2) + 0.8 * torn(x * 0.19 + 60 - T * 0.2)); c = m_round(33 + 1.8 * m_sin(x * 0.05 + T * 0.03 + 4) + 0.7 * torn(x * 0.22 + 120)); for (y = a; y < 47; y++) { i = pI(x, y); if (B[i] === s3) B[i] = y < b ? m2 : y < c ? m1 : m0; } } }
var OV0 = [-14.01, -14.01, -14.01, -14.01, -14.01, 0.6], OVP = [new Float64Array(6), new Float64Array(6)], SHT = new Float32Array(760);
var OVC = { 3: [[17.01, 20.01, 26.01, 30.01, 29.01, 0.7], [9.01, 7.01, 10.01, 14.01, 18.01, 0.5]], 1: [[27.01, 24.01, 23.51, 25.01, 30.01, 0.5], [16.01, 12.01, 9.01, 14.01, 19.01, 0.5]], 2: [[33.01, 30.01, 34.01, 37.01, 35.01, 0.6], [14.01, 19.01, 23.01, 18.01, 12.01, 0.6]], 8: [[36.01, 37.01, 34.01, 36.01, 38.01, 0.7], [24.01, 19.01, 17.01, 23.01, 29.01, 0.8]], 9: [[36.01, 35.01, 30.01, 21.01, 11.01, 0.9], [26.01, 24.01, 17.01, 9.01, 3.01, 0.7]], 10: [[34.01, 31.01, 33.01, 28.01, 31.01, 1.5], [15.01, 20.01, 25.01, 19.01, 23.01, 1.2]], 4: [[39.01, 40.01, 35.01, 28.01, 33.01, 2], [27.01, 32.01, 24.01, 17.01, 22.01, 1.6]] };
/* fair-weather clouds: [weather, x, base, drift, comes from, back, front, belly]; a sheet is [dx, dy, steps] */
var CLOUDS = [
  [6, 14, 24, 5, -1, [3, -1, [[3, 1], [5, 4], [4, 7], [5, 9], [6, 6], [4, 3]]], [0, 0, [[6, 1], [5, 3], [4, 5], [7, 4], [6, 5], [5, 2], [4, 1]]], [5, 0, [[8, 1], [10, 2], [9, 1]]]],
  [6, 66, 15, 5, 1, [4, -1, [[4, 2], [5, 5], [6, 7], [3, 5], [5, 2]]], [0, 0, [[6, 1], [6, 3], [7, 5], [5, 3], [6, 1]]], [4, 0, [[7, 1], [9, 2], [7, 1]]]],
  [6, -6, 12, 4, -1, [2, -1, [[4, 2], [5, 4], [4, 3], [4, 1]]], [0, 0, [[4, 1], [6, 2], [7, 3], [5, 1]]], [3, 0, [[6, 1], [8, 1]]]],
  [5, 24, 9, 8, -1, [12, -2, [[7, 1], [6, 2], [5, 3], [3, 1]]], [0, 0, [[12, 1], [10, 2], [8, 3], [5, 1]]], [12, 0, [[9, 1], [9, 1]]]],
  [5, 62, 14, 7, 1, [8, -1, [[7, 2], [5, 3], [4, 2]]], [0, 0, [[9, 1], [8, 2], [6, 3], [5, 1]]], [6, 0, [[8, 1], [9, 1]]]],
  [5, 2, 23, 7, -1, [6, -1, [[6, 1], [5, 3], [3, 1]]], [0, 0, [[8, 1], [7, 3], [6, 2], [3, 1]]], [5, 0, [[7, 1], [8, 1]]]]];
function TEAR(x0, by, L, sd, m, g) { /* one torn sheet of paper: steps of [width, height] over an uneven base */ var i, j, x = 0, h = 0, t, b; for (i = 0; i < L.length; i++) for (j = 0; j < L[i][0]; j++, x++) { t = L[i][1]; h = x ? h + clamp(t - h, -g, g) : t; b = by - m_floor(hsh(m_floor(x / 4) * 5.1 + sd) * 1.8); t = m_round(h + (hsh(m_floor(x / 2) * 3.7 + sd) > 0.6 ? 1 : 0)); if (t > 0) zr(x0 + x, by - t, 1, m_max(1, b - by + t), m); } }
function OVER(S, T, M) { var l, i, j, w, a, x, y, b, v, m, d, u, hi; for (l = 0; l < 2; l++) { a = OVP[l]; for (j = 0; j < 6; j++) a[j] = 0; for (i = 0; i < 12; i++) { w = OVC[i] ? OVC[i][l] : OV0; for (j = 0; j < 6; j++) a[j] += S.W[i] * w[j]; } hi = m_max(a[0], a[1], a[2], a[3], a[4]); if (hi < -6) continue; m = l ? M.ov1 : M.ov2; d = DD[m]; for (x = 0; x < W; x++) { v = x + T * (l ? 1.6 : 1) + l * 70; j = x >> 5; u = (x - j * 32) / 32; u = u * u * (3 - 2 * u); b = m_round(a[j] + (a[j + 1] - a[j]) * u + a[5] * (torn(v * 0.42) + 0.5 * torn(v * 0.17 + 40))); if (b > 45) b = 45; for (y = 0; y < b; y++) { i = pI(x, y); if (DD[B[i]] <= d) B[i] = m; } } } }
function SKY(S, M, T) { var n, d, u, x, q = 2;
  for (n = 0; n < CLOUDS.length; n++) { d = CLOUDS[n]; u = S.P[d[0]]; if (u < 0.005) continue; x = m_round(d[1] + d[3] * m_sin(T * 0.13 + n * 2) + (1 - u) * 84 * d[4]); TEAR(x + d[5][0], d[2] + d[5][1], d[5][2], n * 7 + 1, M.cl3, q); TEAR(x + d[6][0], d[2] + d[6][1], d[6][2], n * 7 + 3, M.cl1, q); TEAR(x + d[7][0], d[2] + d[7][1], d[7][2], n * 7 + 5, M.cl2, q); }
  OVER(S, T, M); }
/* sky lanterns: burning paper bags that rise from behind the roofs of the far town on calm dry nights */
function RATE(w, h) { return h === 2 ? (w === 0 ? 1 : w === 6 ? 0.5 : w === 1 ? 0.22 : 0) : 0; }
function NEWL(z) { return { x: z === 0 ? (rU() < 0.4 ? rR(16, 60) : rR(62, 100)) : z === 1 ? rR(74, 93) : rR(76, 92), y: [44.001, 45.001, 47.001][z], z: z, v: 1 - E7, ph: rR(0, 6) }; }
function SKYLAN(k, S, M) {
  var i, z, c, x, y, r, dt = k.dt, rt = RATE(S.wi, S.H), calm = S.P[2] + S.P[3] + S.P[4] + S.P[5] + S.P[8] + S.P[9] + S.P[10] < 0.04; if (rt && calm) for (z = 0; z < 3; z++) if (rU() < dt * rt * [0.75, 0.42, 0.17][z]) { c = NEWL(z); c.v = 0.2; if (z === 1 && rU() < 0.3) { c.x = rR(56, 61); c.y = 19.001; c.ph = 0.5; } S.L.push(c); }
  for (i = S.L.length - 1; i >= 0; i--) { c = S.L[i]; c.v = m_min(1, c.v + dt * 0.3); c.y -= [1.5, 2.5, 3.7][c.z] * dt * c.v * (rt && calm ? 1 : 2.2); c.x += (0.4 + k.wf * 5) * [0.4, 0.7, 1][c.z] * dt; if (c.y < -12) { S.L.splice(i, 1); continue; } x = c.x + m_sin(S.T * 0.5 + c.ph) * (0.6 + c.z * 0.5); y = c.y;
    if (c.z === 0) zr(x, y, 2, 2, M.lz0); else if (c.z === 1) { zr(x - 1, y, 4, 5, M.lz1); zr(x, y + 2, 2, 3, M.lz1c); } else { x = m_round(x); y = m_round(y); for (z = 0; z < 9; z++) { r = [2, 3, 3, 3, 3, 3, 2, 2, 1][z]; zr(x - r, y + z, r * 2 + 1, 1, M.lz2); if (z > 2) zr(x - r + 1, y + z, r * 2 - 1, 1, M.lz2c); } } }
}
var EDGE_ = null, LGE = [[0.7, 0.5], [0.3, 0.25], [0.3, 0.3], [0.5, 0.5], [0.45, 0.4], [0.65, 0.5], [0.6, 0.45], [0.3, 0.2], [0.3, 0.3], [0.7, 0.4], [0.3, 0.25], [0.7, 0.55]];
function TOWN(k, S, M) {
  var w3 = k.w3, dt = k.dt, pg = S.wi, i, q, c, u, h; EDGE_ = EDGE; EDGE = LGE; hour(S, w3);
  for (i = 0; i < 12; i++) { q = i === pg ? 1 : 0; S.Ld[i] += clamp(q - S.Ld[i], -dt / 12, dt / 12); S.P[i] = smooth01(S.Ld[i], 0.28, 1); S.Gd[i] += clamp(q - S.Gd[i], -dt / 18, dt / 18); S.G[i] = smooth01(S.Gd[i], 0.3, 1); }
  S.sno = S.G[3] + 0.5 * S.G[10]; k.sa = 0.001; WORKS(S, dt); c = S.P; u = c[1] + c[2] + c[8] + c[9] + c[10] + c[4] + c[3]; S.dsc[4] = (1 - smooth01(u + c[7] + c[11] * 0.6, 0.05, 0.8)) * (1 - S.rbh);
  /* the sun is high by day, stands in the arch at dusk; the moon comes up where the sun was */
  S.dsc[0] = SX0 + (DX0 - SX0) * smooth01(w3[1], 0, 0.8); S.dsc[1] = SY0 * w3[0] + DY0 * w3[1] + 74 * w3[2] - 24 * S.rbh * w3[0]; S.dsc[2] = (1 - smooth01(c[7], 0.05, 0.8)) * (1 - smooth01(u, 0.3, 0.9)); S.dsc[3] = SY0 + 50 * (1 - smooth01(w3[2], 0.45, 1));
  SKYB(S, M); if (!W3.strip) SKY(S, M, S.T); SKYLAN(k, S, M); WILLOW(S, M); STRINGS(S, M); WATER(S, M); BOAT(S, M); S.loy = m_round(51 - 0.8 * S.mo + 0.7 * m_sin(S.T * 0.7) * (1 + S.P[4] + 0.5 * S.P[5]) * (1 - S.G[3]) - (S.P[4] > 0.05 ? (WVY[92] - 49 + S.mo) * -0.7 : 0)); S.lox = m_round(80 + 1.2 * m_sin(S.T * 0.31) * (1 - S.G[3]));
  for (i = 0; i < 11; i++) for (h = LOTUS[i], u = 0; u < 23; u++) if (h.charCodeAt(u) !== 46) zs(S.lox + u, S.loy + i, M.lot);
}

/* ---- light ---- */
var SKYM = null, CAP = null, LITC = null, PER = null, GND = null, LMX = null, FGA = new Float32Array(256), FGS = new Float32Array(128), RFM = null, WALL = null, S_DAY = 1;
var ICE = [240, 246, 255], TW1 = [255, 226, 130], WHT = [255, 255, 255], STC = [255, 240, 220], NSL = [24, 28, 76];
var FOGA = { lz0: 0.3, lz1: 0.3, lz1c: 0.3, lz2: 0.3, lz2c: 0.3, vt: 0.9, vr: 0.9, vw: 0.9, bk: 0.85, b1: 0.97, b2: 0.95, fwt: 0.7, br: 0.42, brs: 0.42, brl: 0.42, bra: 0.42, ral: 0.4, pvc: 0.36, pvb: 0.36, pv: 0.32, pvd: 0.32, pvl: 0.32, hw: 0.22, hws: 0.22, hc: 0.22, hwn: 0.22, hr: 0.2, hrd: 0.2, hrl: 0.2, tw: 0.26, tws: 0.26, tc: 0.26, twn: 0.26, tr: 0.26, trd: 0.26, trl: 0.26, chm: 0.26, qy: 0.4, qyl: 0.4, qyf: 0.4, pst: 0.2, str: 0.2, lan: 0.1, crp: 0.12, wat: 0.42, bo: 0.1, bol: 0.1, bom: 0.1, bod: 0.1, boi: 0.1, lot: 0.05, wdt: 0.7, wdl: 0.7, wdk: 0.7 };
function TABLES(M) {
  var q, x, y, c, i, d; SKYM = new Uint8Array(256); CAP = new Uint8Array(256); GND = new Uint8Array(256); PER = new Uint8Array(256); WALL = new Uint8Array(256); RFM = new Uint8Array(256); LITC = new Float32Array(768); ['nul', 'sk0', 'sk1', 'sk2', 'sk3'].forEach(function (n) { SKYM[M[n]] = 1; });
  GND[M.qyl] = 1; GND[M.b2] = GND[M.b1] = 4; GND[M.vr] = 3; GND[M.bk] = 2;
  for (q in M) if (PAP[q]) { d = DEP[q]; FGA[M[q]] = d < 0.4 ? 0 : FOGA[q] || 1; WALL[M[q]] = /^(pw|pws|pc|pwn|pr|prd|prl|gold)$/.test(q) ? 1 : 0; RFM[M[q]] = ROOFN.test(q) ? 1 : 0; CAP[M[q]] = /^(br|brl|brs|ral|bol|bom|chm|pst|wdt|wdl|pw)$/.test(q) ? 1 : 0; c = C(PAP[q][1] || '#808080'); LITC[M[q] * 3] = m_min(255, c[0] * 1.02 + 8); LITC[M[q] * 3 + 1] = c[1] * 0.86; LITC[M[q] * 3 + 2] = c[2] * 0.68; PER[M[q]] = /^(qy|str|lan|crp|wat|lot|lz)/.test(q) ? 0 : d >= 2.6 ? RFM[M[q]] ? 2 : 1 : 0; }
  LMX = new Float32Array(W * 64); function spot(x0, y0, r, a) { for (y = 0; y < 64; y++) for (x = 0; x < W; x++) { d = a * clamp(1.15 - m_sqrt((x - x0) * (x - x0) + (y - y0) * (y - y0)) / r, 0, 1); i = y * W + x; LMX[i] = m_max(LMX[i], d); } } spot(110, 42, 20, 0.95); spot(110, 26, 17, 0.9); spot(110, 14, 10, 0.75); spot(122, 41, 12, 1); spot(8, 43, 17, 1); spot(5, 34, 12, 0.9); spot(57, 27, 13, 1); spot(42, 40, 14, 0.75); spot(72, 40, 14, 0.75); spot(20, 47, 9, 0.8);
}
function L_IN(w) { if (w < 0.02) return; for (var y = 4; y < 56; y++) L_INR(y, w); }
function L_INR(y, w) { var x, o, q, a, i, z, p; for (x = 0, i = y * W, o = i * 3, q = pI(0, y); x < W; x++, i++, o += 3) { z = PER[B[q + x]]; if (!z) continue; a = LMX[i] * w * (z === 2 ? 0.72 : 1); if (a < 0.02) continue; if (a > 0.9) a = 0.9; p = B[q + x] * 3; fb[o] += (LITC[p] - fb[o]) * a; fb[o + 1] += (LITC[p + 1] - fb[o + 1]) * a; fb[o + 2] += (LITC[p + 2] - fb[o + 2]) * a; } }
function L_CAP(c, u) { var x, y, i, q, d, a; for (y = 1, i = pI(0, 1); y < 63; y++, i += ST - W) for (x = 0; x < W; x++, i++) { q = B[i]; if (!CAP[q] || DRY[y * W + x]) continue; d = DD[q]; a = DD[B[i - ST]] < d - 0.02 ? 0.96 : DD[B[i - 2 * ST]] < d - 0.02 ? 0.7 : 0; if (a) blend((y * W + x) * 3, c, a * u); } }
function L_RIM(c, u) { /* light from the left finds every edge that faces it */ var x, y, i, d; for (y = 1; y < 60; y++) for (x = 1, i = pI(1, y); x < 127; x++, i++) { d = DD[B[i]]; if (d < 2.3 || d > 5.09 && d < 5.2) continue; if (DD[B[i - 1]] < d - 0.25 || DD[B[i - ST]] < d - 0.4) blend((y * W + x) * 3, c, u * (d > 4.26 && d < 4.9 ? 0.45 : 0.8)); } }
function L_LOW(c, a, x0, y0, rx, ry) { var x, y, u, o; for (y = 4; y < 47; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { if (DD[B[pI(x, y)]] > 0.3) continue; u = 1 - m_sqrt((x - x0) * (x - x0) / (rx * rx) + (y - y0) * (y - y0) / (ry * ry)); if (u > 0) blend(o, c, a * m_min(1, u * 1.4)); } }
function L_DISC(cx, cy, R, c, h, a) { var x, y, d, o, q; cx = m_round(cx); cy = m_round(cy); if (a < 0.02) return; for (y = m_max(0, cy - 10); y <= cy + 10 && y < 48; y++) for (x = m_max(0, cx - 10); x <= m_min(127, cx + 10); x++) { d = m_sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)); if (d > R + 3 || !SKYM[B[pI(x, y)]]) continue; o = (y * W + x) * 3; if (d <= R + 0.3) blend(o, c, a); else if (d <= R + 1.8) blend(o, h, a * 0.7); else { q = 1 - 0.1 * a * S_DAY; fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= q * 0.6 + 0.4; } } }
function L_PATCH(cx, cy, c, a) { var x, y, u; for (y = 0; y < 46; y++) for (x = m_ceil(cx - 26); x < cx + 26; x++) { u = 1 - ((x - cx) * (x - cx) + (y - cy) * (y - cy) * 1.6) / 640; if (u > 0 && SKYM[B[pI(x, y)]]) blend((y * W + x) * 3, c, a * u * u); } }
function RECT(M, m, x0, y0, w, h, c, a) { for (var y = y0; y < y0 + h; y++) for (var x = x0; x < x0 + w; x++) if (B[pI(x, y)] === m) blend((y * W + x) * 3, c, a); }
function GLINT(S, M, a) { /* the sun flashes from pane to pane */ var i, w, g, x = ((S.T * 11 + 20) % 170) - 20; for (i = 0; i < WINS.length; i++) { w = WINS[i]; g = 1 - m_abs(w[0] - x + (w[1] - 28) * 0.5) / 7; if (g > 0) RECT(M, M[w[4]], w[0], w[1], w[2], w[3], WHT, g * a); } }
function L_SNOWG(c, c2, u) { var x, y, i, g; for (y = 26, i = pI(0, 26); y < 50; y++, i += ST - W) for (x = 0; x < W; x++, i++) { g = GND[B[i]]; if (g) blend((y * W + x) * 3, g === 2 ? c2 : c, (g === 4 ? 0.5 : 0.93) * u); } }
function SUNV(S, x, y) { return smooth01(m_sin((x - (y - 40) * 0.5 - S.T * 8) * TAU / 112), -0.3, 0.3); }
function L_SHADE(S, a) { var x, y, o, q; for (x = 0; x < 760; x++) SHT[x] = 1 - a * (1 - smooth01(m_sin((x / 5 - 14 - S.T * 8) * TAU / 112), -0.3, 0.3)); for (y = 6; y < 64; y++) for (x = 0, o = y * W * 3; x < W; x++, o += 3) { if (DD[B[pI(x, y)]] < 0.95) continue; q = SHT[m_floor(5 * x + 70 - 2.5 * (y - 40))]; fb[o] *= q; fb[o + 1] *= q; fb[o + 2] *= q * 0.7 + 0.3; } }
function L_SWEEP(S, c, a) { var x, y, o, u, cx = ((S.T * 7 + 62) % 190) - 32; for (y = 6; y < 64; y++) for (x = m_max(0, m_ceil(cx - 25)), o = (y * W + x) * 3; x < m_min(W, cx + 25); x++, o += 3) { u = (x - cx + (y - 36) * 0.35) / 24; u = 1 - u * u; if (u <= 0 || DD[B[pI(x, y)]] < 0.95) continue; blend(o, c, a * u); } }
function L_BOW(v) { var x, y, u; for (y = 3; y < 47; y++) for (x = 0; x < 82; x++) { u = m_sqrt((x - 26) * (x - 26) + (y - 62) * (y - 62)) - 43; if (u >= 0 && u < 7.5) pd2(x, y, 1.35, RBC[m_floor(u / 1.25)], v * (y < 18 && x < 62 ? 0.42 : 0.6)); } }
var RBC = RB.map(function (c) { return C(c); });
function RAINBOW(S, w3, dt) { var P = S.P, q, wi = S.wi, ok = wi === 0 || wi === 6; if (WET[WXN[wi]]) { if (P[wi] > 0.5) S.wet = true; } else if (S.wet && P[2] + P[8] + P[9] + P[10] < 0.15) { S.wet = false; if (w3[0] > 0.8 && ok && S.rbt < 0) S.rbt = 0; }
  S.rbh = ap(S.rbh, S.rbt >= 0 && S.rbt < 82 || S.wet ? 1 : 0, dt / 7); if (S.rbt >= 0) { S.rbt += dt; q = !ok || w3[0] < 0.7; if (q) S.rbv = m_max(0, S.rbv - dt * 0.2); else S.rbv = m_min(S.rbv + dt * 0.18, smooth01(S.rbt, 0, 6) * (1 - smooth01(S.rbt, 76, 86))); if (S.rbt > 87 || q && S.rbv <= 0) { S.rbt = -1; S.rbv = 0; } else L_BOW(S.rbv); } }
function STARS(S, a) { var i, r = rng(53), x, y, b; for (i = 0; i < 70; i++) { x = m_floor(r() * W); y = m_floor(r() * 38); b = r(); if (inZone(x, y) && b < 0.55) continue; if (m_abs(x - SX0) < 8 && m_abs(y - SY0) < 8) continue; if (!SKYM[B[pI(x, y)]]) continue; blend((y * W + x) * 3, STC, a * (0.4 + 0.5 * b) * (0.8 + 0.2 * m_sin(S.T * 0.7 + b * 40))); } }
function L_FOG(c, v, T) { /* the fog breathes along the canal and climbs the pagoda */
  var x, y, i, o, a, q, h, up, lv = 27 + 7 * m_sin(T * 0.21 + 0.6), pr; for (x = 0; x < W; x++) FGS[x] = 3.4 * m_sin(x * 0.055 + T * 0.24) + 1.8 * m_sin(x * 0.12 - T * 0.19) + torn(x * 0.2 + T * 0.6);
  for (y = 0, o = 0; y < 64; y++) { pr = 0.8 + 0.5 * m_exp(-(y - 46) * (y - 46) / 70); for (x = 0, i = pI(0, y); x < W; x++, i++, o += 3) { q = B[i]; a = FGA[q]; if (a === 0) continue; if (WALL[q]) { up = (y - lv + FGS[x]) / 13; h = up < 0 ? 0 : up > 1 ? 1 : up * up * (3 - 2 * up); a = 0.42 + 0.44 * h; } else if (a < 0.6) a *= pr + 0.07 * FGS[(x + y) & 127] * 0.6; a *= v; if (a <= 0) continue; if (a > 0.95) a = 0.95; fb[o] += (c[0] - fb[o]) * a; fb[o + 1] += (c[1] - fb[o + 1]) * a; fb[o + 2] += (c[2] - fb[o + 2]) * a; } } }
/* flashes come from fixed places inside the cloud at uneven times: [x, y, pause before, bolt] */
var FLA = [[32, 8, 1.4, 0], [30, 18, 2.4, 1], [40, 16, 0.8, 0], [16, 11, 2.2, 0], [30, 11, 1.1, 1], [20, 6, 1.7, 0], [38, 20, 2.5, 0]];
/* the far thundercloud: the shared storm front in flat paper tones, only where sky shows; S.dfa fades sun and moon out behind it */
var SKYMASK = new Uint8Array(128 * 64);
function FRONT(S, M, w3, T, dt) { var f = S.sfr || (S.sfr = STORMF.make({ id: 'lanternfestival', x0: 0, x1: 128, y1: 38, top: 0, base: 24, ground: 34, size: 'wide', free: [6, 60], light: 1, from: -1, levels: 6, haze: 0 })), x, y, i, j, c; STORMF.step(f, smooth01(S.Ld[11], 0, 0.45), T); S.dfa = S.dfa === undefined ? (f.on ? 0 : 1) : clamp(S.dfa + (f.on ? -dt : dt) / 1.5, 0, 1); if (!f.on) return; for (y = 0, j = 0; y < 38; y++) for (x = 0, i = pI(0, y); x < 128; x++, i++, j++) SKYMASK[j] = SKYM[B[i]];
  c = [5, 2, 1, 3, 4].map(function (n) { return PCOL('th' + n, S, w3); }); c.push(mix(c[4], '#ffffff', 0.45)); STORMF.draw(f, fb, 128, 64, w3, [SCOL('s', S, w3), SCOL('g', S, w3)], c, SKYMASK); }
function FLASH(S, M, dt, Q, w1) { var a = Q[11] + 0.35 * Q[4], q = 0, c; S.fsh = 0; if (a > 0.05) { if (S.lf > 0) { S.lf += dt; q = m_max(smooth01(S.lf, 0, 0.3) * (1 - smooth01(S.lf, 0.4, 0.8)) * 0.6, smooth01(S.lf, 0.7, 1.1) * (1 - smooth01(S.lf, 1.2, 2.4))) * a; if (S.lf > 2.4) { S.lf = 0; S.lfi = (S.lfi + 1) % 7; S.lft = FLA[S.lfi][2] + 2.7; } } else { S.lft -= dt; if (S.lft < 0) S.lf = 0.001; } if (S.sfr.on) q = S.sfr.flash * 0.9; S.fsh = q; if (q > 0.02) { c = C(w1 > 0.5 ? '#fff0c8' : '#f8f4ff'); L_LOW(c, q * 0.36, 26, 32, 46, 26); L_RIM(c, q * 0.75); } } else { S.lf = 0; S.lfi = 0; S.lft = 2.2; } }

/* ---- lanterns burn ---- */
var ORD = [], OUTL = { 1: 3, 3: 9, 6: 14, 7: 6, 0: 18 };
/* lit order runs from left to right over the whole town: 0 .. 1. once lit they stay lit; on clear and partly evenings a brighter glow runs along the strings (PULSE) */
function LITW(S, x, i) { var w = S.wi, h = S.H, v = LON[w][h]; if (w === 4 && i !== undefined && OUTL[i] !== undefined && S.P[4] > 0.6 && S.stt > OUTL[i]) return 0; if (w === 8 && (i === 2 || i === 6)) return 0; return v; }
function LAMPSET(S, dt) { var i, t, x, r; S.stt = S.wi === 4 ? S.stt + dt : 0; for (i = 0; i < NL; i++) { x = LN[i][0] < 0 ? LN[i][1] : LN[i][0] ? 72 : 13 + 34 * LN[i][1]; t = LITW(S, x, i); if (t > S.lt[i] && S.swp < x || t < S.lt[i] && S.swo < x) t = S.lt[i]; S.lt[i] = ap(S.lt[i], t, dt / 1.3); } for (i = 0; i < SMALL.length; i++) { x = SMALL[i][0]; t = LITW(S, x); if (S.wi === 4 && i % 3 === 1 && S.P[4] > 0.6) t = 0; if (t > S.ls[i] && S.swp < x || t < S.ls[i] && S.swo < x) t = S.ls[i]; S.ls[i] = ap(S.ls[i], t, dt / 1.1); } t = LITW(S, 84, 20); if (t > S.lt[NL] && S.swp < 84 || t < S.lt[NL] && S.swo < 84) t = S.lt[NL]; S.lt[NL] = ap(S.lt[NL], t, dt / 2.2); t = LITW(S, 96, 21); if (t > S.lt[NL + 1] && S.swp < 96 || t < S.lt[NL + 1] && S.swo < 96) t = S.lt[NL + 1]; S.lt[NL + 1] = ap(S.lt[NL + 1], t, dt / 2.5);
  /* the front of the wave when lights are wanted after a time without */
  r = LON[S.wi][S.H] > 0.01; S.swp = r ? m_min(140, S.swp + dt * 13) : S.swo > 139 ? 0 : S.swp; S.swo = r ? 0 : m_min(140, S.swo + dt * 14); if (r && S.H === 1) S.swo = 140; }
var AMB = new Float32Array(8 * 9), LTC = new Float32Array(8 * 9), KCC = new Float32Array(6);
(function () { var h, t, c; for (h = 0; h < 8; h++) for (t = 0; t < 3; t++) { c = C(HUE[h][1][t]); LTC[h * 9 + t * 3] = c[0]; LTC[h * 9 + t * 3 + 1] = c[1]; LTC[h * 9 + t * 3 + 2] = c[2]; } for (h in CHU) CHU[h] = [C(CHU[h][0]), C(CHU[h][1])]; for (h in LHU) LHU[h] = [C(LHU[h][0]), C(LHU[h][1])]; for (h = 0; h < 8; h++) for (t = 0; t < 3; t++) HUE[h][0][t] = C(HUE[h][0][t]); KC[0] = C(KC[0]); KC[1] = C(KC[1]); })();
function AMBSET(kc, ka) { var h, t, c, p; for (h = 0; h < 8; h++) for (t = 0; t < 3; t++) { c = HUE[h][0][t]; p = h * 9 + t * 3; AMB[p] = c[0] + (kc[0] - c[0]) * ka; AMB[p + 1] = c[1] + (kc[1] - c[1]) * ka; AMB[p + 2] = c[2] + (kc[2] - c[2]) * ka; } for (t = 0; t < 2; t++) for (h = 0; h < 3; h++) KCC[t * 3 + h] = KC[t][h] + (kc[h] - KC[t][h]) * ka * 0.8; }
/* one lantern: x, y, parts, hue, burning 0..1, sun through the paper 0..1, snow on top, mask */
function PLANT(x, y, p, h, l, sun, cap, m, sc) {
  var q = p.p, j, X, Y, t, d, r, g, b, a, o, f, u; for (j = 0; j < q.length; j += 4) { X = x + q[j]; Y = y + q[j + 1]; if (X < 0 || X > 127 || Y < 0 || Y > 63 || B[pI(X, Y)] !== m) continue; t = q[j + 2]; o = (Y * W + X) * 3; if (t > 2) { a = (t - 3) * 3; u = l * 0.6; fb[o] = KCC[a] + (236 - KCC[a]) * u; fb[o + 1] = KCC[a + 1] + (92 - KCC[a + 1]) * u; fb[o + 2] = KCC[a + 2] + (60 - KCC[a + 2]) * u; continue; }
    a = h * 9 + t * 3; d = q[j + 3]; r = AMB[a]; g = AMB[a + 1]; b = AMB[a + 2]; if (sun > 0.01) { u = m_min(1, sun * 1.3) * m_max(0, 1 - d * 1.15); a = h * 9; r += (LTC[a] - r) * u; g += (LTC[a + 1] - g) * u; b += (LTC[a + 2] - b) * u; }
    if (l > 0.01) { a = h * 9; if (d < 0.5) { f = d * 2; } else { f = (d - 0.5) * 2; a += 3; } u = LTC[a] + (LTC[a + 3] - LTC[a]) * f; r += (u - r) * l; u = LTC[a + 1] + (LTC[a + 4] - LTC[a + 1]) * f; g += (u - g) * l; u = LTC[a + 2] + (LTC[a + 5] - LTC[a + 2]) * f; b += (u - b) * l; } fb[o] = r; fb[o + 1] = g; fb[o + 2] = b; }
  if (cap > 0.05) for (j = 0; j < p.w; j++) { t = p.top[j]; if (t < 0) continue; X = x + j - (p.w >> 1); d = m_abs(j - (p.w - 1) / 2) / p.w; if (cap > 0.2 + d * 0.8) fx3(X, y + t, sc[0], sc[1], sc[2], 1); if (cap > 0.55 + d * 0.9) fx3(X, y + t - 1, sc[0], sc[1], sc[2], 1); } }
function CARPLIT(S, M, kc, ka, l, sun, cap, sc) { var i, j, r, h, c, d, x = S.cx_, y = S.cy_, X, Y, o, u, m = M.crp, e, top; for (i = 0; i < CW; i++) { top = -1; for (j = 0; j < CH; j++) { r = CARP[j].charAt(i); if (r === '.') continue; X = x + i; Y = y + j + CO[i]; if (X < 0 || X > 127 || Y < 0 || Y > 63) continue; if (top < 0) top = Y; if (B[pI(X, Y)] !== m) continue; h = CHU[r]; c = h[0]; d = h[1]; o = (Y * W + X) * 3; e = m_abs(j - 6) * 0.13 + m_abs(i - 11) * 0.028; u = m_max(0, 1 - e); u = m_min(1, u * 1.2) * (r === 'e' ? 0.1 : 1); var q = sun * u * 0.7, v = l * (0.72 + 0.28 * u), k, n; for (k = 0; k < 3; k++) { n = c[k] + (kc[k] - c[k]) * ka; n += (d[k] - n) * q; n += (d[k] + ((k === 0 ? 255 : k === 1 ? 248 : 190) - d[k]) * u * u * (r === 'r' ? 0.1 : r === 'e' ? 0 : 0.26) - n) * v; fb[o + k] = n; } } if (cap > 0.1 && top >= 0 && i > 3 && i < 21 && cap > 0.2 + 0.5 * hsh(m_floor(i / 2) * 1.7)) { fx3(x + i, top, sc[0], sc[1], sc[2], 1); if (cap > 0.7 && i > 6 && i < 17) fx3(x + i, top - 1, sc[0], sc[1], sc[2], 1); } } }
function LOTLIT(S, M, kc, ka, l, sun, cap, sc) { var i, j, r, h, c, d, X, Y, o, u, m = M.lot, v, k, n; for (j = 0; j < 11; j++) for (i = 0; i < 23; i++) { r = LOTUS[j].charAt(i); if (r === '.') continue; X = S.lox + i; Y = S.loy + j; if (Y > 63 || B[pI(X, Y)] !== m) continue; h = LHU[r]; c = h[0]; d = h[1]; o = (Y * W + X) * 3; u = clamp(1.1 - m_sqrt((i - 11) * (i - 11) + (j - 6) * (j - 6) * 1.6) / 12, 0, 1); v = l * (r === 'g' || r === 'h' ? 0.35 : 0.5 + 0.5 * u); for (k = 0; k < 3; k++) { n = c[k] + (kc[k] - c[k]) * ka; n += (d[k] - n) * sun * u * 0.7; n += (d[k] - n) * v; fb[o + k] = n; } if (cap > 0.1 && (j === 0 || LOTUS[j - 1].charAt(i) === '.') && cap > 0.25 + 0.4 * hsh(i * 1.3)) fx3(X, Y, sc[0], sc[1], sc[2], 0.95); } }
function LIGHTS(S, M, w3, dk, sc) {
  AMBSET(S.kc, S.ka);
  var i, L, p, x, y, l, sun, fl, kc = S.kc, T = S.T, cap = m_max(S.G[3], 0.45 * S.G[10]), sd = S.dsc[4] * (w3[0] + 0.35 * w3[1]), sh = S.P[6], ka = S.ka, g = 0.3 + 0.7 * dk, fg = S.W[7];
  var pw = w3[1] * (S.W[0] + S.W[6]), pf = (T * 16 + 60.01) % 168 - 20, pu;
  function pul(x) { return pw < 0.01 ? 0 : pw * m_exp(-(x - pf) * (x - pf) / 170); }
  function sunat(x) { var u = sd * (0.3 + 0.12 * m_sin(T * 0.5 + x * 0.05)) + 0.5 * sd * S.bz * m_exp(-(x - S.bx) * (x - S.bx) / 200); return u * (1 - sh + sh * SUNV(S, x, 30) * 1.25); }
  for (i = 0; i < SMALL.length; i++) { x = SMALL[i][0]; y = SMALL[i][1]; pu = pul(x); l = S.ls[i] * (1 - 0.1 * pw + 0.1 * pu); SMALLL(M, x, y, l, i, kc, ka, cap, sc); if (l > 0.05) { warm(x, y + 1, fg > 0.3 ? 8 : 6, (0.16 + 0.08 * pu) * l * g, '#ff9038'); } }
  for (i = 0; i < NL; i++) { L = LN[i]; p = SPR[L[3]]; l = S.lt[i] * (S.wi === 4 ? 0.88 + 0.12 * m_sin(T * 3.1 + i * 2) : 0.96 + 0.04 * m_sin(T * 1.3 + i)); x = S.lx[i]; y = S.ly[i]; pu = pul(x); l *= 1 - 0.12 * pw + 0.12 * pu; if (l > 0.05) warm(x, y + p.cy, fg > 0.3 ? 17 : 13, (0.17 + 0.12 * fg + 0.09 * pu) * l * g, ['#ff7434', '#ffb040', '#ffc860', '#ff9038', '#b0d860', '#ffa040', '#c080f0', '#ff80a0'][L[4]]); PLANT(x, y, p, L[4], l, sunat(x), S.cap[i] * cap, M.lan, sc); if (pu > 0.03) warm(x, y + p.cy, 6, 0.5 * pu * S.lt[i], '#ffe8a0'); }
  l = S.lt[NL] * (0.95 + 0.05 * m_sin(T * 0.9)); x = S.cx_ + 11; pu = pul(x); l *= 1 - 0.1 * pw + 0.1 * pu; if (l > 0.05) warm(x, S.cy_ + 6, 22, 0.2 * l * g, '#ff7030'); CARPLIT(S, M, kc, ka, l, sunat(x), S.cap[NL] * cap, sc); if (pu > 0.03) warm(x, S.cy_ + 6, 12, 0.26 * pu * S.lt[NL], '#ffd890');
}
function SMALLL(M, x, y, l, i, kc, ka, cap, sc) { /* a lamp of three pixels, red or gold by turns */ var c = HUE[i % 2][0], a, j, k, q, n; for (j = 0; j < 3; j++) for (k = -1; k < 2; k++) { if (DD[B[pI(x + k, y + j)]] > 4.3) continue; q = c[k < 0 ? 0 : k > 0 ? 2 : 1]; a = k === 0 && j < 2 ? 0 : 1; n = i % 2; fx3(x + k, y + j, (q[0] + (kc[0] - q[0]) * ka) * (1 - l) + (a ? 255 : 255) * l, (q[1] + (kc[1] - q[1]) * ka) * (1 - l) + (a ? n ? 190 : 140 : 244) * l, (q[2] + (kc[2] - q[2]) * ka) * (1 - l) + (a ? n ? 80 : 60 : 180) * l, 1); } if (cap > 0.4) for (k = -1; k < 2; k++) fx3(x + k, y - 1 + (k ? 1 : 0), sc[0], sc[1], sc[2], 1); }

/* ---- windows ---- */
var W1C = [255, 226, 132], W3C = [255, 178, 92];
function WINDOWS(S, M, dt, dk) { var i, w, g, t, n, m, s = 1e-7, on = LON[S.wi][S.H], x, y; for (i = 0; i < WINS.length; i++) { w = WINS[i]; n = m_floor(S.T / 9); t = on > 0.01 ? 1 : 0; if (t && S.H === 2 && (i * 5 + n) % 11 === 0) t = 0; if (t && S.wl[i] < 0.5 && S.swp < 20 + i * 7) t = 0; if (on < 0.01 && S.swo < 20 + i * 7) t = S.wl[i]; g = S.wl[i] = ap(S.wl[i], t, dt / 1.4); s += g; if (g < 0.01) continue; m = M[w[4]]; RECT(M, m, w[0], w[1], w[2], w[3] - 1, W1C, g); RECT(M, m, w[0], w[1] + w[3] - 1, w[2], 1, W3C, g); } S.wsum = s / WINS.length; }
var TWN = [[27, 43], [30, 43], [34, 44], [37, 44], [81, 43], [84, 43], [88, 42], [91, 42]];
function L_TOWN(S, M, a) { for (var i = 0; i < TWN.length; i++) { var p = TWN[i], b = B[pI(p[0], p[1])]; if (b === M.vw || b === M.vt) blend((p[1] * W + p[0]) * 3, TW1, a * smooth01(S.swp, 10 * i, 10 * i + 12)); if ((b === M.vw || b === M.vt) && B[pI(p[0], p[1] + 1)] === b) blend(((p[1] + 1) * W + p[0]) * 3, W3C, 0.8 * a); } }

/* ---- roofs: rain runs down in threads, snow lies until a slab slides off ---- */
function ROOFW(S, M, dt, c, hi) {
  var n, r, q, j, x, w = S.P[2] * 0.6 + S.P[8] * 0.85 + S.P[4] * 0.5, sn = m_max(S.G[3], 0.62 * S.G[10]), sl = S.G[10] > S.G[3], sh, t, a, L, y, o, b;
  for (n = 0; n < ROOFS.length; n++) { r = ROOFS[n]; q = S.rs[n]; L = r.r; if (w > 0.03) for (x = 0; x < 6; x++) { y = m_floor(S.T * (6 + hsh(x + n * 3) * 3) + hsh(x * 3.1 + n) * 20) % (r.h + 5); if (y >= r.h) continue; t = (x + 0.5 + 0.3 * hsh(x + n)) / 6; a = m_floor(L[y][1] + t * (L[y][2] - L[y][1])); if (a >= 0 && a < 128 && RFM[B[pI(a, L[y][0])]]) blend((L[y][0] * W + a) * 3, hi, w * 0.85); }
    if (sn < 0.02) { q.s = -1; q.c = 1; continue; } if (sn > 0.6 || S.G[10] > 0.8) q.t -= dt * (sl ? 1.5 : 1); if (q.t < 0 && q.s < 0) { q.s = 0; q.t = 34; }
    if (q.s >= 0) { q.s += dt / 1.4; if (q.s > 0.3 && q.s < 0.95 && rU() < dt * 46) for (j = 0; j < 2; j++) { a = rU() < 0.5 ? L[r.h - 1][1] - rU() * 1.5 : L[r.h - 1][2] + rU() * 1.5; S.sp2.push({ x: a, y: r.r[r.h - 1][0] + 0.001, vx: rR(-6, 6), vy: rR(0, 6), t: E7, c: sl ? '#d8dcec' : '#ffffff', g: rR(45, 47) }); } if (q.s >= 1) { q.s = -1; q.c = 0; } } else q.c = m_min(1, q.c + dt / 11);
    sh = q.s >= 0 ? q.s * q.s * (r.h + 1) : 0; for (j = 0; j < r.h; j++) { if (j < sh) continue; y = L[j][0]; a = (q.s >= 0 ? 1 : q.c) * sn * 0.95; for (x = m_max(0, L[j][1] - 1); x <= m_min(127, L[j][2] + 1); x++) { b = B[pI(x, y)]; if (!RFM[b]) continue; t = (x - L[j][1]) / m_max(1, L[j][2] - L[j][1]); if (j === r.h - 1 && !sl && hsh(x * 0.7 + n) > 0.5 || sl && hsh(m_floor((x + j * 2) / 3) * 1.9 + n * 3) < 0.4) continue; o = (y * W + x) * 3; blend(o, t > 0.6 ? c[1] : c[0], a); } } } }

/* ---- the canal: mirror, light, ice ---- */
function wpx(M, x, y, c, a) { x = m_floor(x); y = m_floor(y); if (x < 0 || y < 0 || x > 127 || y > 63 || B[pI(x, y)] !== M.wat) return; blend((y * W + x) * 3, c, a); }
var RSM = new Float32Array(384);
function ROWBL(sy, r) { /* one row of the banks, softened sideways */ var j, x, c, p = sy * W * 3, n = 2 * r + 1; for (j = 0; j < 3; j++) { c = 1e-7 + fb[p + j] * (r + 1); for (x = 1; x <= r; x++) c += fb[p + x * 3 + j]; for (x = 0; x < W; x++) { RSM[x * 3 + j] = c / n; c += fb[p + (x + r + 1 > 127 ? 127 : x + r + 1) * 3 + j] - fb[p + (x - r < 0 ? 0 : x - r) * 3 + j]; } } }
function MIRROW(y, sy, wat, a, am, T, dk) { var x, i = pI(0, y), o = y * W * 3, sx, p, w1 = am * m_sin(y * 1.1 + T * 1.5) + 0.0001, v = 0.92 - 0.1 * dk; ROWBL(sy, am < 0.5 ? 0 : am < 1.6 ? 1 : 2); for (x = 0; x < W; x++, i++, o += 3) { if (B[i] !== wat) continue; sx = ((x + w1 + am * 0.5 * m_sin(x * 0.09 + y * 0.6 - T * 1.1) + 40.5) | 0) - 40; sx = sx < 0 ? 0 : sx > 127 ? 127 : sx; p = sx * 3; fb[o] += (RSM[p] * v - fb[o]) * a; fb[o + 1] += (RSM[p + 1] * v - fb[o + 1]) * a; fb[o + 2] += (RSM[p + 2] * v - fb[o + 2]) * a; } }
function CANAL(S, M, T, dk, sky, hi) { /* everything on the banks stands on its head in the water */
  var y, L = lvl(S), P = S.P, a = 0.64 + 0.16 * P[1] + 0.1 * P[11] - 0.12 * P[2] - 0.24 * P[8] - 0.2 * P[5] - 0.4 * P[4] - 0.25 * P[7] - 0.1 * P[9] - 0.12 * P[10], am = 0.9 + 1.5 * P[5] + 2 * P[4] + 0.9 * P[8] + 0.5 * P[2] - 0.75 * P[1] - 0.6 * P[11] - 0.4 * P[7], i, j, n, x; am = m_max(0.15, am);
  for (y = m_max(40, L - 3); y < 64; y++) MIRROW(y, m_max(2, m_min(L - 1, m_floor(L - 0.5 - (y - L) * 1.08 + 0.4 * am * m_sin(y * 1.7 - T * 1.2)))) | 0, M.wat, a * (1 - 0.014 * (y - L)), am, T, dk);
  for (i = 0; i < 15; i++) { n = 3 + i % 4 * 2; x = (i * 41 + m_floor(T * (1.6 + i % 3 * 0.7) * (1 + 1.6 * P[5]))) % 140 - 8; y = L + 1 + (i * 5) % (63 - L); for (j = 0; j < n; j++) wpx(M, x + j, y, sky, (0.3 - 0.12 * P[1]) * (y > 53 && x < 50 ? 0.7 : 1)); } }
function STREAK(M, x, c, a, w, y0, y1, T) { var y, i, xo, q; if (a < 0.03) return; for (y = y0; y < y1; y++) { xo = 1.3 * m_sin(y * 1.3 + T * 1.4 + x); q = w * (0.55 + 0.45 * m_sin(y * 2.3 - T * 1.1 + x * 0.7)); for (i = -q; i <= q; i++) wpx(M, x + xo + i, y, c, a * (1 - (y - y0) / (y1 - y0 + 3))); } }
var STKC = [[255, 116, 60], [255, 200, 90], [255, 230, 130], [255, 150, 70], [150, 230, 130], [255, 170, 90], [200, 150, 255], [255, 150, 180]];
function GLOSS(S, M, T, w3, dk, dc, hi) { /* roads of light, crests, foam, ice */
  var x, y, i, a, u, w, L = lvl(S), P = S.P, G = S.G, g = (0.25 + 0.5 * dk) * (1 - 0.8 * G[3]) * (1 - 0.35 * P[7]);
  for (i = 0; i < NL; i++) if (S.lt[i] > 0.05) STREAK(M, S.lx[i], STKC[LN[i][4]], g * S.lt[i], i === 5 ? 1.6 : 1.2, L + 1 + i % 3, 61 + i % 3, T); STREAK(M, S.cx_ + 10, [255, 146, 60], 1.1 * g * S.lt[NL], 6, L + 1, 63, T); STREAK(M, 110, [255, 190, 100], g * S.wsum, 5, L + 1, 60, T); STREAK(M, 122, [255, 190, 100], g * S.wsum, 2.5, L + 1, 57, T); STREAK(M, 7, [255, 190, 100], g * S.wsum * 0.8, 4, L + 1, 56, T);
  for (i = 0; i < 6; i++) STREAK(M, SMALL[i][0], STKC[i % 2], 0.8 * g * S.ls[i], 0.6, L + 1, 58, T);
  a = S.dsc[4] * w3[1]; if (a > 0.04) for (y = L - 4; y < 64; y++) { w = 2.5 + (y - L + 3) * 0.36 + 1.2 * m_sin(y * 2.3 + T * 1.6); for (x = -w; x <= w; x++) { wpx(M, DX0 + x + m_sin(y * 1.9 - T), y, dc, a * 0.8 * (m_abs(x) < w * 0.5 ? 1 : 0.5)); if (y < L) fpx(M, DX0 + x, y, dc, a * 0.7); } }
  a = S.dsc[4] * (w3[2] * 0.6 + w3[0] * 0.4); if (a > 0.04) for (y = L; y < 64; y++) { w = 2 + (y - L) * 0.4 + 1.6 * m_sin(y * 2.3 + T * 1.6); for (x = -w; x <= w; x++) wpx(M, 74 + x + m_sin(y * 1.9 - T), y, dc, a * (m_abs(x) < w * 0.5 ? 0.9 : 0.45) * (y % 2 ? 1 : 0.5)); }
  if (P[1] < 0.9) for (x = 0; x < 128; x++) wpx(M, x, m_round(WVY[x]), hi, 0.32 * (1 - P[1]));
  u = P[4] + 0.6 * P[5] + 0.3 * P[8]; if (u > 0.05) CRESTS(S, M, T, u); if (G[3] > 0.04 || G[10] > 0.04) FROST(S, M, L); }
function fpx(M, x, y, c, a) { x = m_floor(x); if (y > 0 && y < 64 && B[pI(x, y)] === M.fwt) blend((y * W + x) * 3, c, a); }
function CRESTS(S, M, T, u) { /* rows of short waves run to the right, each with a lit back, a torn lip and a dark front */
  var r, x, y, a, y0; for (x = 0; x < 128; x++) { a = SAW((x - T * 8) / 23 + 0.18 * m_sin(x * 0.05)); if (a > 0.6) { y = m_round(WVY[x]); wpx(M, x, y, WHT, u * (a - 0.45) * 1.7); if (a > 0.85) wpx(M, x, y + 1, WHT, u * 0.6); } if (a < 0.16) wpx(M, x, m_round(WVY[x]) + 1, NSL, u * 0.3); }
  for (r = 0; r < 3; r++) { y0 = [54, 58, 62][r]; for (x = 0; x < 128; x++) { a = SAW((x - T * (9 + r * 2)) / (26 + r * 5) + r * 0.37 + 0.2 * m_sin(x * 0.06 + r)); y = m_round(y0 - 2.2 * u * a); if (x < 52 && y > 53) { a *= 0.8; } if (a > 0.66) { wpx(M, x, y, WHT, u * (a - 0.5) * 1.5); if (a > 0.9) wpx(M, x, y + 1, WHT, u * 0.4); } else if (a < 0.14) { wpx(M, x, y, NSL, u * 0.22); wpx(M, x, y - 1, NSL, u * 0.14); } } } }
function FROST(S, M, L) { /* ice grows from both quays; a dark lane stays open for the lights */
  var x, y, w, u = S.G[3], v = S.G[10], c, d, sl = v > u; for (y = L; y < 64; y++) { d = (y - 49) / 15; for (x = 0; x < 128; x++) { c = 59 + 9 * d; w = (x < c ? (c - x) / (50 + 8 * d) : (x - c) / (58 - 4 * d)) + 0.1 * torn(y * 0.45 + (x < c ? 0 : 60)) + 0.06 * torn(x * 0.16 + y * 0.3); if (w < 1.06 - 0.82 * u - 0.2 * v + 0.1 * d) continue; if (sl && hsh(m_floor(x / 5) * 1.7 + y * 2.3) < 0.36) continue; wpx(M, x, y, w < 1.06 - 0.82 * u - 0.2 * v + 0.1 * d + 0.025 ? S.snc2 : y % 5 === 2 && hsh(m_floor((x + y * 3) / 13) * 2.3 + y) > 0.62 ? S.snc2 : S.snc, m_max(u * 0.92, v * 0.55)); } } }

/* small paper lights on the water: through the arch and down to us. [lane, kind, start] */
var LANE = [[0.02, 0, 0], [0.42, 1, 0.09], [-0.16, 2, 0.2], [0.95, 0, 0.27], [0.2, 1, 0.36], [0.62, 2, 0.45], [-0.3, 0, 0.54], [0.08, 2, 0.63], [1.25, 1, 0.7], [0.3, 0, 0.79], [-0.05, 1, 0.88], [0.8, 0, 0.95]], FLC = [[[255, 140, 180], [255, 176, 196]], [[255, 214, 110], [255, 224, 130]], [[255, 252, 240], [255, 236, 190]]];
function FLOATS(S, M, dt, dk, w3, T, hi) {
  var i, q, s, x, y, l, c, d, a, L = lvl(S), k = S.kc, ka = S.ka * 0.9, tw, on = LON[S.wi][S.H] > 0.01 ? 1 : 0, wild = S.P[4] + 0.5 * S.P[5], shv = S.P[2] + S.P[8] + S.P[9] * 0.6, j, r, g; S.fon = ap(S.fon, S.P[4] > 0.4 ? 0.4 : on, dt / 6); S.fpos = (S.fpos + dt * 0.034 * S.run) % 1;
  for (i = 0; i < LANE.length; i++) { q = LANE[i]; s = (S.fpos + q[2]) % 1; l = S.fon; if (S.P[4] > 0.3 && i % 2) l *= 1 - smooth01(S.P[4], 0.3, 0.8); y = s < 0.1 ? 45 + s * 40 : L + 0.2 + (63.5 - L) * m_pow((s - 0.1) / 0.9, 1.25); d = s < 0.1 ? 0 : (s - 0.1) / 0.9; x = CX + 9 * d + q[0] * (3 + 58 * m_pow(d, 1.1)) * (1 - 0.5 * S.G[3]) + 1.2 * m_sin(T * 0.4 + i * 2) * d + wild * 2 * m_sin(T * 1.7 + i); y += wild * 0.8 * m_sin(T * 2.2 + i * 1.3) * d; if (s < 0.1 && y > 48) y = 48; if (s >= 0.1 && y < L) y = L; tw = 0.9 + 0.1 * m_sin(T * 1.6 + i) - 0.22 * shv * (0.5 + 0.5 * m_sin(T * 7 + i * 2)); x = m_round(x); y = m_round(y); c = FLC[q[1]]; r = s < 0.32 ? 0 : s < 0.58 ? 1 : 2;
    a = l * tw * (0.35 + 0.65 * dk); if (a > 0.04 && r) warm(x, y - 1, r === 2 ? 8 : 5, 0.34 * a, '#ff9040'); if (s > 0.1 && a > 0.04) for (j = 1; j < 3 + r * 2; j++) wpx(M, x + (j % 2 ? 0 : 1) + m_round(0.6 * m_sin(T * 2 + j)), y + j, [255, 190, 110], 0.6 * a * (1 - j / (5 + r * 2)));
    FLOATP(M, x, y, r, q[1], c, l * tw, k, ka); if (shv > 0.3 && r && (T * 1.1 + i * 0.37) % 1 < 0.6) { g = 2 + r + m_floor(((T * 1.1 + i * 0.37) % 1) * 5); wpx(M, x - g, y, hi, 0.5 * shv); wpx(M, x + g, y, hi, 0.5 * shv); } } }
function FP(M, x, y, w, c, d, l, k, ka, t, cr) { var i, b; if (y < 0 || y > 63) return; for (i = 0; i < w; i++) { if (x + i < 0 || x + i > 127) continue; b = B[pI(x + i, y)]; if (b !== M.wat && b !== M.fwt) continue; fx3(x + i, y, ((c[0] + (k[0] - c[0]) * ka) * (1 - l) + d[0] * l) * t, ((c[1] + (k[1] - c[1]) * ka) * (1 - l) + (d[1] + (246 - d[1]) * cr) * l) * t, ((c[2] + (k[2] - c[2]) * ka) * (1 - l) + (d[2] + (200 - d[2]) * cr) * l) * t, 1); } }
function FLOATP(M, x, y, r, kind, c, l, k, ka) { var a = c[0], b = c[1]; if (r === 0) { FP(M, x, y, 2, a, b, l, k, ka, 1, 0.6); return; } if (r === 1) { FP(M, x - 1, y - 1, kind ? 3 : 2, a, b, l, k, ka, 1, 0.9); FP(M, x - 2 + (kind ? 1 : 0), y, kind ? 3 : 4, a, b, l, k, ka, 0.88, 0.1); return; } if (kind === 0) { FP(M, x, y - 2, 1, a, b, l, k, ka, 1, 0.8); FP(M, x - 1, y - 1, 3, a, b, l, k, ka, 1, 1); FP(M, x - 3, y - 1, 1, a, b, l, k, ka, 0.95, 0); FP(M, x + 3, y - 1, 1, a, b, l, k, ka, 0.95, 0); FP(M, x - 2, y, 5, a, b, l, k, ka, 0.86, 0); } else if (kind === 1) { FP(M, x - 1, y - 3, 3, a, b, l, k, ka, 0.95, 0.2); FP(M, x - 1, y - 2, 3, a, b, l, k, ka, 1, 1); FP(M, x - 1, y - 1, 3, a, b, l, k, ka, 1, 0.7); FP(M, x - 2, y, 5, FLC[0][0], FLC[0][1], l * 0.6, k, ka, 0.8, 0); } else { FP(M, x - 1, y - 2, 2, a, b, l, k, ka, 1, 0.5); FP(M, x - 2, y - 1, 4, a, b, l, k, ka, 1, 1); FP(M, x - 3, y, 6, a, b, l, k, ka, 0.85, 0.1); } }

/* ---- weather that falls ---- */
function wetp(x, y) { x = m_floor(x); y = m_floor(y); return x < 0 || y < 0 || x > 127 || y > 63 || !DRY[y * W + x]; }
function land(S, x, i) { x = clamp(m_floor(x), 0, 127); return i % 3 === 0 ? (TOPY[x] > 47 ? 47 : TOPY[x]) : m_min(62, m_max(lvl(S) + 1, 50 + hsh(x * 1.7 + i) * 13)); }
function F_RAIN(k, S, sl, am, len, hi, shc) { var P = S.P, dt = k.dt, i, j, r, x, y, D;
  for (i = 0; i < 110; i++) { r = S.rn[i]; if (!r.on && r.y > 0 && am < 0.01) continue; r.y += dt * (62 + 34 * P[8] + 24 * P[4]) * r.s; r.x += dt * sl * 70; if (r.y > r.g) { if (r.on && r.y > 4 && rU() < 0.75 - 0.35 * P[8]) S.rg.push([r.x + E7, m_floor(r.g), 0]); r.y = -6 - rU() * 10; r.x = rR(-30 * sl - 6, 130); r.on = rU() < am; r.g = land(S, r.x + sl * 55, i); } if (!r.on) continue; D = i % 3 ? 99 : 2.6; for (j = 0; j < len; j++) { x = r.x - sl * j; y = r.y - j; if (!wetp(x, y) || y < 18 && x < 62 && i % 2) continue; pd2(x + 1, y, D, shc, 0.16); pd2(x, y, D, hi, (i % 3 ? 0.72 : 0.4) * (j > len - 3 ? 0.55 : 1)); } } }
function F_RING(S, M, dt, hi) { var i, a, u, q; for (i = S.rg.length - 1; i >= 0; i--) { q = S.rg[i]; q[2] += dt; if (q[2] > 0.7) { S.rg.splice(i, 1); continue; } a = 1 - q[2] / 0.7; u = 1 + m_floor(q[2] * 6); if (q[1] >= 49) { wpx(M, q[0] - u, q[1], hi, a * 0.75); wpx(M, q[0] + u, q[1], hi, a * 0.75); if (u > 1) { wpx(M, q[0] - u + 1, q[1] + 1, hi, a * 0.5); wpx(M, q[0] + u - 1, q[1] + 1, hi, a * 0.5); wpx(M, q[0], q[1] - 1, hi, a * 0.4); } } else if (q[2] < 0.4) { pd2(q[0] - u, q[1] - 1 - (q[2] < 0.2 ? 1 : 0), 99, hi, a * 0.7); pd2(q[0] + u, q[1] - 1, 99, hi, a * 0.7); } } }
function F_SNOW(k, S, am) { var P = S.P, dt = k.dt, i, r, x, q, T = S.T; for (i = 0; i < 60; i++) { r = S.fk2[i]; if (!r.on && r.y > 0 && am < 0.01) continue; r.y += dt * (4 + r.d * 5) * (1 + P[10] * 1.6); r.x += dt * (k.wf * 9 + P[10] * 4); if (r.y > r.g) { r.y = -3 - rU() * 6; r.x = rR(-10, 128); r.on = rU() < am; r.g = land(S, r.x, i); } if (!r.on) continue; x = r.x + m_sin(T * 0.8 + r.ph) * 2.2; if (!wetp(x, r.y) || !wetp(x + 1, r.y + 1)) continue; q = r.d > 0.5; pd2(x, r.y, q ? 99 : 2.6, '#ffffff', 0.95); if (q) { pd2(x + 1, r.y, 99, '#ffffff', 0.95); pd2(x, r.y + 1, 99, '#f0f4ff', 0.9); pd2(x + 1, r.y + 1, 99, '#d8e2f8', 0.9); } } }
function F_SPL(S, dt, hi) { var i, q; for (i = S.sp2.length - 1; i >= 0; i--) { q = S.sp2[i]; q.t += dt; q.vy += 70 * dt; q.x += q.vx * dt; q.y += q.vy * dt; if (q.t > 1.3 || q.y > (q.g || 57)) { S.sp2.splice(i, 1); continue; } pd2(q.x, q.y, 99, q.c || hi, 1 - q.t * 0.6); if (q.c) pd2(q.x + 1, q.y, 99, q.c, 0.9 - q.t * 0.6); } }
function PLUME(x0, y, L, e, a, lean) { var i, j, h; if (e < 0.03) return; for (i = 0; i < L.length; i++) { h = L[i] * e; for (j = 0; j < h; j++) pd2(x0 + i + (i - L.length / 2) * j * 0.07 + lean * j, y - j, 99, WHT, a * (j > h - 2 ? 0.55 : 0.92) * (hsh(i * 3.1 + j * 1.7 + m_floor(e * 6)) > 0.2 ? 1 : 0.4)); } }
function HAIL(S, M, dt, dk, hi) { /* balls hit roofs, water and lanterns; a lantern that is hit hops on its string */
  var i, j, r, x, y, c1 = '#ffffff', c2 = dk > 0.5 ? '#a8bce8' : '#b4c4ec', am = S.P[9]; for (i = 0; i < 26; i++) { r = S.hs[i]; if (!r.on) { r.w -= dt; if (r.w <= 0) { r.w = rR(0.05, 0.55); if (rU() < am) { r.on = true; r.b = 0; r.x = i % 3 ? rR(2, 126) : i % 2 ? rR(14, 46) : rR(68, 98); r.y = -4; r.v = 78; r.vx = rR(-2, 5); r.g = land(S, r.x, i % 5 ? 0 : 1); } } continue; }
    r.y += r.v * dt; r.x += r.vx * dt; if (r.b) r.v += 150 * dt; if (r.x < 0 || r.x > 127) { r.on = false; continue; }
    if (r.v > 0 && r.b === 0) for (j = 0; j <= NL; j++) { x = j < NL ? S.lx[j] : S.cx_ + 11; y = j < NL ? S.ly[j] + 2 : S.cy_ + 2; if (m_abs(r.x - x) < (j < NL ? 4 : 9) && r.y >= y - 1 && r.y < y + 5) { r.b = 1; r.v = -42; r.vx = (r.x - x) * 3 + rR(-5, 5); S.bv[j] += 9; S.av[j] += (x - r.x) * 1.5; r.g = 47; break; } }
    if (r.y >= r.g - 1 && r.v > 0) { if (r.g > 49) { r.on = false; S.rg.push([r.x + E7, m_floor(r.g), 0]); S.sp2.push({ x: r.x, y: r.g - 1, vx: rR(-8, 8), vy: rR(-26, -14), t: E7 }); continue; } if (r.b > 2) { r.on = false; continue; } r.b++; r.v = r.b === 1 ? -44 : -26; r.vx = rR(-16, 16); r.y = r.g - 1; if (r.b > 1) r.g = 47; }
    x = r.x; y = r.y; if (!wetp(x, y) || !wetp(x + 1, y + 1)) continue; if (r.v > 60) pd2(x, y - 2, 99, hi, 0.4); pd2(x, y, 99, c1, 1); pd2(x + 1, y, 99, c1, 1); pd2(x, y + 1, 99, c1, 1); pd2(x + 1, y + 1, 99, c2, 1); } }
function H_LIE(S) { var i, r, x, y, u = S.G[9], c1 = C('#ffffff'), c2 = C('#b0c0ea'); for (i = 0; i < 110; i++) { r = S.hp[i]; if (r[2] > u) continue; x = r[0]; if (i % 2) { if (x > 33 && x < 82) { y = m_round(deck(x)) - 1; if (m_abs(x - CX) < 9) continue; } else y = 45 + (i % 4 === 1 ? 0 : 1); } else { y = TOPY[x] - 1; if (y < 16 || m_abs(TOPY[x + 1] - TOPY[x]) > 1 || x > 48 && x < 67) continue; } pd2(x, y, 5, c1, 1); pd2(x + 1, y, 5, c2, 1); } }
/* drops gather under every lantern and fall into the canal */
function F_DRIP(S, M, dt, a, hi) { var i, u, x, y, y1, p, v; for (i = 0; i <= NL; i++) { p = i < NL ? SPR[LN[i][3]] : null; for (v = 0; v < (i === NL ? 3 : 1); v++) { u = (S.T * 0.62 + i * 0.37 + v * 0.31) % 1; x = i < NL ? S.lx[i] : S.cx_ + 5 + v * 5; y = i < NL ? S.ly[i] + p.h : S.cy_ + 11; y1 = i < NL && LN[i][0] < 0 ? 46 : 55 + (i * 3 + v * 2) % 5; if (u < 0.35) pd2(x, y - 1, 99, hi, a * u * 2.8); else { u = (u - 0.35) / 0.65; y += 70 * u * u; if (y < y1) { pd2(x, y, 99, hi, a); pd2(x, y - 1, 99, hi, a * 0.5); } else if (y1 > 49) { u = m_floor((y - y1) / 5); if (u < 5) { wpx(M, x - 1 - u, y1, hi, a * (1 - u / 6)); wpx(M, x + 1 + u, y1, hi, a * (1 - u / 6)); } } } } } }
/* where the downpour leaves the roofs: x, y, way out, where it lands (0: the canal) */
var SPT = [[26, 39, 1, 0], [18, 31, 1, 36], [46, 23, -1, 37], [68, 23, 1, 36], [93, 37, -1, 0], [95, 29, -1, 34], [97, 21, -1, 26], [112, 37, -1, 0]];
function F_GUT(S, dt, a, hi) { var s, n, y, x, u, T = S.T, y1; for (n = 0; n < 8; n++) { s = SPT[n]; y1 = s[3] || lvl(S) + 1; for (y = s[1]; y < y1; y++) { u = ((y - T * 52 + n * 7) % 11 + 11) % 11; if (u > 7 * a + 1) continue; x = s[0] + s[2] * m_round(m_sqrt((y - s[1]) / 5)); pd2(x, y, 99, hi, 0.9); if (u < 4) pd2(x + 1, y, 99, hi, 0.5); } if (rU() < dt * 9 * a) S.sp2.push({ x: s[0] + s[2] * m_sqrt((y1 - s[1]) / 5), y: y1 - 1, vx: rR(-12, 12), vy: rR(-22, -8), t: E7 }); } }
var ICX = [[4, 40], [10, 40], [16, 40], [22, 40], [3, 32], [8, 32], [14, 32], [49, 24], [55, 24], [61, 24], [65, 24], [96, 38], [101, 38], [98, 30], [105, 30], [116, 30], [99, 22], [107, 22], [115, 22], [117, 38], [123, 38]];
function F_ICE(S, a, hi) { var i, j, q, u, p, n; for (i = 0; i < ICX.length; i++) { p = ICX[i]; q = m_round(a * (2 + 2.6 * hsh(i * 3.3))); for (j = 0; j < q; j++) pd2(p[0], p[1] + j, 4.2, j < q - 1 ? '#f4faff' : '#c8e0ff', 0.92); if (S.P[10] < 0.3) continue; u = (S.T * 0.7 + i * 0.37) % 1; if (u < 0.5) pd2(p[0], p[1] + q + u * u * 40, 5, hi, 0.8); }
  /* sleet hangs icicles on the strings too */ if (S.G[10] > 0.2) for (n = 0; n < 2; n++) for (i = 0; i < 6; i++) { STRP(S, n, n ? 0.05 + i * 0.17 : [0.03, 0.24, 0.46, 0.68, 0.71, 0.96][i]); q = m_round(S.G[10] * (1 + 2.4 * hsh(i * 2.1 + n))); for (j = 1; j <= q; j++) pd2(S.px, S.py + j, 4.5, '#e8f4ff', 0.95); } }
/* torn paper and blossom: the wind carries coloured scraps over the canal */
function F_SCRAP(S, dt) { var a = m_max(S.P[5], 0.8 * S.P[4]), i, q, y, c; if (a > 0.1 && rU() < dt * (0.7 + 2.6 * GU(S, 8)) * a && S.lf2.length < 13) S.lf2.push({ x: rR(-4, 30), y: rR(24, 46), t: rR(0, 5), s: rR(0.85, 1.35), c: m_floor(rU() * 4) }); for (i = S.lf2.length - 1; i >= 0; i--) { q = S.lf2[i]; q.t += dt; q.x += dt * 25 * q.s * (0.75 + 0.35 * m_sin(q.t * 1.3)); y = q.y + 5 * m_sin(q.t * 1.5 * q.s) - m_max(0, q.x - 20) * 0.06; if (q.x > 130) { S.lf2.splice(i, 1); continue; } a = m_sin(q.t * 4) > 0; c = ['#ff6c84', '#ffd860', '#fff4e4', '#ff9c5c'][q.c]; pd2(q.x, y, 99, c, 1); pd2(q.x + 1, y - (a ? 1 : 0), 99, c, 0.85); } }
function CSMOKE(S, c, a) { /* steam from the tea house kitchen: torn edges, laid over by the wind */
  var j, y, x, w, T = S.T, wn = -0.3 + S.gst * 1.7 + 0.16 * m_sin(T * 0.3), cx, h, n = 17; for (j = 0; j < n; j++) { y = 28 - j * (1 - 0.45 * m_min(1, S.gst * S.gst)); cx = 124.4 + wn * m_pow(j, 1.12) + (0.25 + 0.08 * j) * m_sin(T * 1.1 - j * 0.42); w = 0.8 + j * 0.17; h = m_floor(j - T * 5); for (x = m_round(cx - w - hsh(h * 1.7) * 1.2); x <= cx + w + hsh(h * 2.9) * 1.2; x++) pd2(x, y, 3, c, a * (1 - j / n) * (0.75 + 0.25 * hsh(h * 3.1 + x))); } }
function FALL(k, S, M, dk, hi) {
  var P = S.P, G = S.G, dt = k.dt, am, sl = P[4] * 0.8 + P[10] * 0.25 + 0.06, shc = C(dk > 0.5 ? '#0c1c34' : '#3c5c84'), len = m_round(3 + 4 * P[8] + P[4]), u, c;
  F_SPL(S, dt, hi); if (P[4] > 0.1) { u = S.T % 5.1; c = smooth01(u, 0, 0.45) * (1 - smooth01(u, 0.7, 1.7)); PLUME(28, 48, [2, 5, 4, 8, 11, 7, 12, 8, 5], c * P[4], 0.9, 0.12); u = (S.T + 2.4) % 6.7; c = smooth01(u, 0, 0.45) * (1 - smooth01(u, 0.7, 1.6)); PLUME(82, 48, [3, 7, 5, 11, 14, 9, 5, 2], c * P[4], 0.88, 0.1); }
  if (W3.strip) return; am = P[2] * 0.5 + P[8] + P[4] * 0.85 + P[10] * 0.24; S.rnf = am >= 0.01 ? 3 : m_max(0, S.rnf - dt); if (S.rnf > 0) F_RAIN(k, S, sl, am, len, hi, shc); F_RING(S, M, dt, hi);
  am = P[3] + P[10] * 0.3; S.snf = am >= 0.01 ? 18 : m_max(0, S.snf - dt); if (S.snf > 0) F_SNOW(k, S, am); S.hlf = P[9] > 0.001 ? 4 : m_max(0, S.hlf - dt); if (S.hlf > 0) HAIL(S, M, dt, dk, hi); if (G[9] > 0.01) H_LIE(S);
  u = P[2] + 0.8 * P[8] + 0.7 * P[10] + 0.7 * m_max(0, G[2] + G[8] - P[2] - P[8]); if (u > 0.05) F_DRIP(S, M, dt, m_min(1, u), hi); if (P[8] > 0.05) F_GUT(S, dt, P[8], hi); F_SCRAP(S, dt); u = m_max(G[10], 0.6 * G[3]); if (u > 0.1) F_ICE(S, u, hi);
}
function CAPS(S, dt) { /* every lantern carries its snow until it slips off and the lantern hops */
  var i, x, y, j; for (i = 0; i <= NL; i++) { if (S.G[3] < 0.5) { S.cap[i] = m_min(1, S.cap[i] + dt / 8); continue; } S.cap[i] = m_min(1, S.cap[i] + dt / 9); S.ct[i] -= dt; if (S.ct[i] < 0) { S.ct[i] = 40; S.cap[i] = 0; S.bv[i] -= 13; x = i < NL ? S.lx[i] : S.cx_ + 11; y = i < NL ? S.ly[i] + 2 : S.cy_ + 1; for (j = 0; j < (i < NL ? 7 : 14); j++) S.sp2.push({ x: x + rR(-3, 3) * (i < NL ? 1 : 2.4), y: y + 0.001, vx: rR(-7, 7), vy: rR(-4, 6), t: E7, c: '#ffffff', g: rR(50, 60) }); } } }
function QUAYW(S, M, sky, u, dk) { /* wet stone shines, slush lies in it */ var x, i; for (x = 0; x < 128; x++) { i = B[pI(x, 46)]; if (i === M.qyl && hsh(m_floor(x / 4) * 1.9) > 0.35) blend((46 * W + x) * 3, sky, 0.6 * u); } }

function POST(k, S, M) {
  var Q = S.W, P = S.P, G = S.G, w3 = k.w3, T = S.T, dt = k.dt, a, u, c, q, dk = 1 - w3[0], wn = w3[2], w1 = w3[1], off = W3.strip, dc, hc, sky, hi = C(dk > 0.5 ? '#c4dcf4' : '#ffffff'); EDGE = EDGE_; if (!SKYM) TABLES(M);
  dc = MIX3(function (i, h) { return h === 1 ? mix(SC[WXN[i]][1].g, '#ffffff', 0.35) : h === 2 ? mix(SC[WXN[i]][2].g, '#fff6e0', i === 7 ? 0.3 : 0.8) : C('#fffdee'); }, S, w3); hc = SCOL('g', S, w3); sky = SCOL('s', S, w3); S.kc = SCOL('k', S, w3); S.ka = 0.02 + 0.3 * w1 + 0.4 * wn + (0.12 * P[2] + 0.2 * P[8] + 0.26 * P[4] + 0.08 * P[1] + 0.16 * P[10]) * w3[0];
  a = (Q[0] + Q[6] * 0.7 + Q[5] * 0.8 + Q[11] * 0.4) * smooth01(wn, 0.5, 1); if (a > 0.03) STARS(S, a);
  if (w1 > 0.02) L_LOW(mix3(hc, sky, 0.3), w1 * (0.34 + 0.16 * S.dsc[4]), DX0, 46, 60, 21); if (wn > 0.02) L_LOW(mix3(hc, sky, 0.25), wn * (0.3 * (1 - S.dsc[4]) + 0.16), 60, 46, 70, 14);
  S_DAY = w3[0]; FRONT(S, M, w3, T, dt); if (S.dsc[1] < 50 && S.dsc[1] > -9) L_DISC(S.dsc[0], S.dsc[1], 4.6 + 0.6 * w1, dc, hc, S.dsc[2] * S.dfa); if (S.dsc[3] < 50) L_DISC(SX0, S.dsc[3], 5, dc, hc, S.dsc[2] * S.dfa);
  c = MIX3(function (i, h) { return h === 0 ? [250, 252, 255] : mix('#ffffff', SC[WXN[i]][h].s, h === 1 ? 0.34 : 0.4); }, S, w3); q = [c[0] * 0.85, c[1] * 0.89, c[2] * 0.98]; S.snc = c; S.snc2 = q; u = smooth01(S.sno, 0.1, 0.95); if (u > 0.01) { L_SNOWG(c, q, u); L_CAP(c, u); } ROOFW(S, M, dt, [c, q], hi);
  if (Q[6] > 0.02) L_SHADE(S, Q[6] * (0.32 * w3[0] + 0.16 * w1 + 0.2 * wn)); if (P[1] > 0.02) L_SWEEP(S, hc, P[1] * (0.3 * w3[0] + 0.24 * w1 + 0.16 * wn));
  a = Q[0] + Q[5] + Q[6] * 0.9 + Q[3] * 0.4 + Q[9] * 0.5 + Q[1] * 0.2; u = a * (w1 * 0.5 + wn * 0.3 + w3[0] * 0.06) + Q[11] * (0.2 + 0.24 * w1); if (u > 0.02) L_RIM(dc, m_min(0.8, u)); if (!off) FLASH(S, M, dt, Q, w1); RAINBOW(S, w3, dt);
  LAMPSET(S, dt); a = (Q[0] + Q[5] + Q[6] * 0.7 + Q[9] * 0.5) * w3[0]; L_IN((0.2 + 0.8 * S.wsum) * m_min(1, S.wsum * 2) * (0.08 + 0.68 * dk) * (1 - 0.3 * Q[7])); c = MIX3(function (i, h) { return h ? mix(SC[WXN[i]][h].g, SC[WXN[i]][h].b, 0.45) : mix(SC[WXN[i]][0].g, SC[WXN[i]][0].b, i === 7 ? 0.8 : 0.3); }, S, w3); CSMOKE(S, c, 0.8);
  if (Q[7] > 0.02) { L_FOG(PCOL('sk1', S, w3), Q[7], T); L_PATCH(w1 > 0.5 ? DX0 : SX0, w1 > 0.5 ? 40 : 14, dc, Q[7] * (w3[0] * 0.75 + w1 * 0.6 + wn * 0.4)); }
  if (dk > 0.05) L_TOWN(S, M, dk * (1 - 0.5 * Q[7])); WINDOWS(S, M, dt, dk); if (a > 0.05) GLINT(S, M, a); CAPS(S, dt); LIGHTS(S, M, w3, dk, mix3(S.snc, WHT, 0.55));
  u = G[2] + G[8] + 0.7 * G[10] + 0.5 * G[4]; if (u > 0.05) QUAYW(S, M, sky, m_min(1, u), dk);
  CANAL(S, M, T, dk, c, hi); GLOSS(S, M, T, w3, dk, dc, hi); FLOATS(S, M, dt, dk, w3, T, hi);
  u = S.lt[NL + 1] * (0.95 + 0.05 * m_sin(T * 0.8)); if (u > 0.04) warm(S.lox + 11, S.loy + 5, 21, 0.4 * u * (0.25 + 0.75 * dk), '#ff7c70'); LOTLIT(S, M, S.kc, S.ka, u, S.dsc[4] * w3[0] * 0.8 * (1 - P[6] + P[6] * SUNV(S, 91, 56)), m_max(G[3], 0.4 * G[10]), S.snc);
  if (S.boy && LON[S.wi][S.H] > 0) { a = smooth01(S.swp, 15, 30) * (0.3 + 0.7 * dk); fx3(20, S.boy - 3, 255, 222, 130, a); fx3(21, S.boy - 3, 255, 200, 110, a); fx3(20, S.boy - 2, 255, 190, 100, a); fx3(21, S.boy - 2, 255, 180, 90, a); warm(21, S.boy - 2, 8, 0.25 * a, '#ff9838'); }
  FALL(k, S, M, dk, hi);
}

world({
  id: 'lanternfestival', noBank: true, ownWx: true, ud: 5, name: 'Lantern Festival', how: 'A river town of layered paper hung with lanterns of every shape: a red moon bridge closes to a ring in the canal, a great carp sways on its string, a lotus floats below and small lights drift down the current; at dusk they light up in a wave, on calm nights sky lanterns rise, wind makes the carp swim, snow caps every lantern and a storm puts some out until it has passed',
  mats: mats, pal: pal, gl: gl, sh: [0.8, 1.1, 0.8], rc: '#fff0e8',
  build: BUILD,
  init: function (S) {
    var k = S.k0, h = k.el < -0.08 ? 2 : k.el < 0.42 ? 1 : 0, w = S.wi, i, r, z, on = LON[w][h]; S.H = h;
    ['rn', 'fk2', 'hs', 'sp2', 'Ld', 'Gd', 'P', 'G', 'rg', 'hp', 'lf2', 'wl', 'rs', 'L', 'ls'].forEach(function (q) { S[q] = []; }); ['an', 'av', 'by', 'bv', 'lx', 'ly', 'lt', 'cap', 'ct'].forEach(function (q) { S[q] = new Float64Array(NL + 2); });
    for (i = 0; i < 12; i++) { r = i === w ? 1 - E7 : E7; S.Ld.push(r); S.Gd.push(r); S.P.push(r); S.G.push(r); }
    S.gst = GST[w] + E7; S.mo = RISE[w] + E7; S.run = RUN[w] + E7; S.sag = [4.6 + E7, 4 + E7]; S.sag[0] += 2 * S.G[8] + 1.2 * S.G[3] + 0.8 * S.G[10]; S.sag[1] += 1.6 * S.G[8] + S.G[3]; S.cph = E7; S.camp = 0.5 + E7; S.bz = E7; S.bx = E7; S.px = S.py = E7; S.stt = w === 4 ? 20 + E7 : E7; S.swp = on ? 140 - E7 : E7; S.swo = on ? E7 : 140 - E7; S.fpos = 0.31 + E7; S.fon = w === 4 ? 0.4 : (on ? 1 : 0) + E7; S.wsum = E7; S.rbh = E7;
    S.kc = [E7, E7, E7]; S.ka = E7; S.snc = [E7, E7, E7]; S.snc2 = [E7, E7, E7]; S.lm = 0; S.fz = E7; S.wv += E7; S.dr += E7; S.cl += E7; S.wr += E7; S.sn += E7; S.st += E7; S.bo = E7; S.bt = E7; S.bg = 1e9 + 0.5; S.hz += E7; S.wsum = E7;
    S.sno = E7; S.lf = -E7; S.lfi = 0; S.lft = 2.2; S.fsh = E7; S.rbt = -1 - E7; S.rbv = E7; S.wet = false; S.dsc = [SX0 + E7, SY0 + E7, 1 - E7, 70 + E7, 1 - E7]; S.rnf = S.snf = S.hlf = E7; S.boy = 50; S.loy = 51; S.lox = 80; S.cx_ = 74; S.cy_ = 26;
    for (i = 0; i <= NL + 1; i++) { S.lt[i] = i < NL ? LITW(S, LN[i][0] < 0 ? LN[i][1] : LN[i][0] ? 72 : 13 + 34 * LN[i][1], i) : LITW(S, i === NL ? 84 : 96, 20); S.cap[i] = 1 - E7; S.ct[i] = 9 + [5, 0, 21, 11, 29, 40, 16, 34, 25, 60][i]; } for (i = 0; i < SMALL.length; i++) S.ls.push(LITW(S, SMALL[i][0]) + E7); for (i = 0; i < WINS.length; i++) { S.wl.push((on ? 1 : 0) + E7); S.wsum = on ? 1 - E7 : E7; } for (i = 0; i < 8; i++) S.rs.push({ t: 5 * [0, 3, 6, 1, 4, 2, 5, 7][i] + 4 + E7, s: -1 - E7, c: 1 - E7 });
    for (i = 0; i < 110; i++) S.rn.push({ x: rR(-20, 130), y: rR(-6, 64), on: false, s: rR(0.85, 1.15), g: 60.001 }); for (i = 0; i < 64; i++) { r = rR(-6, 130); S.fk2.push({ x: r, y: rR(-4, 44), on: w === 3 || w === 10 && i % 3 === 0, d: rU(), ph: rR(0, 6), g: land(S, r, i) + E7 }); } for (i = 0; i < 26; i++) S.hs.push({ x: rR(2, 126), y: rR(-60, 20), v: 74.001, vx: 1.001, b: 0, on: w === 9, w: E7, g: 46.001 });
    r = rng(23); for (i = 0; i < 110; i++) S.hp.push([m_floor(r() * 126), r(), r()]); r = RATE(w, h); if (r) for (z = 0; z < 3; z++) for (i = 0; i < [20, 9, 3][z] * r; i++) { S.L.push(NEWL(z)); q0(S.L[S.L.length - 1], z, i); }
  },
  dyn: function (k, S, M) { TOWN(k, S, M); },
  post: function (k, S, M) { POST(k, S, M); },
  ev: [{ id: 'fireworks', mean: 900, dur: 14, night: true, ok: function (q) { return !q.day && !q.rain && !q.snow && q.wind < 16 && (!q.o.page || q.o.page === 'clear' || q.o.page === 'partly'); }, draw: works([['#fff0c0', '#ffc860', '#ff9a50'], ['#ffe8f0', '#ff9ab0', '#ff6a8a']], [[0.02, 76, 22, 12], [0.3, 40, 20, 10], [0.58, 82, 24, 11]]) }]
});
function q0(c, z, i) { c.y = rR(z ? 4 : 2, [38, 38, 36][z]); if (z === 2) { c.x = [70, 90, 84][i]; c.y = [14, 3, 22][i]; } }
