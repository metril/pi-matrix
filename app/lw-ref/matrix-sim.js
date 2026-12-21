/* Living Window - 128x64 LED matrix simulator (design mockups). Plain JS, defines window.PM */
(function (root) {
'use strict';
var W = 128, H = 64, STRIPN = 46, PITCH = 5;
var fb = new Uint8Array(W * H * 3);
var clip = { x0: 0, y0: 0, x1: W, y1: H };
var hc = {};
var PI = Math.PI, TAU = Math.PI * 2;

/* ---------- colour ---------- */
function C(h) {
  if (typeof h !== 'string') return h;
  var c = hc[h];
  if (!c) { var v = parseInt(h.slice(1), 16); c = hc[h] = [(v >> 16) & 255, (v >> 8) & 255, v & 255]; }
  return c;
}
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function mix(a, b, t) { a = C(a); b = C(b); return [Math.round(a[0] + (b[0] - a[0]) * t), Math.round(a[1] + (b[1] - a[1]) * t), Math.round(a[2] + (b[2] - a[2]) * t)]; }
function scl(c, k) { c = C(c); return [clamp(Math.round(c[0] * k), 0, 255), clamp(Math.round(c[1] * k), 0, 255), clamp(Math.round(c[2] * k), 0, 255)]; }
function lin(v) { v /= 255; return v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); }
function dlin(v) { v = v <= 0.0031308 ? 12.92 * v : 1.055 * Math.pow(v, 1 / 2.4) - 0.055; return clamp(Math.round(v * 255), 0, 255); }
function toLab(c) {
  c = C(c);
  var r = lin(c[0]), g = lin(c[1]), b = lin(c[2]);
  var l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  var m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  var s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s, 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s];
}
function fromLab(L) {
  var l = L[0] + 0.3963377774 * L[1] + 0.2158037573 * L[2];
  var m = L[0] - 0.1055613458 * L[1] - 0.0638541728 * L[2];
  var s = L[0] - 0.0894841775 * L[1] - 1.2914855480 * L[2];
  l = l * l * l; m = m * m * m; s = s * s * s;
  return [dlin(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s), dlin(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s), dlin(-0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s)];
}
var labc = {};
function labOf(h) { if (typeof h === 'string') { return labc[h] || (labc[h] = toLab(h)); } return toLab(h); }
function mixLab(a, b, t) {
  var A = labOf(a), B = labOf(b);
  return fromLab([A[0] + (B[0] - A[0]) * t, A[1] + (B[1] - A[1]) * t, A[2] + (B[2] - A[2]) * t]);
}
/* multi-stop OKLab gradient, t in 0..1, quantised to n bands */
function grad(stops, t, bands) {
  t = clamp(t, 0, 1);
  if (bands) t = (Math.min(bands - 1, Math.floor(t * bands)) + 0.5) / bands;
  for (var i = 1; i < stops.length; i++) {
    if (t <= stops[i][0] || i === stops.length - 1) {
      var a = stops[i - 1], b = stops[i];
      return mixLab(a[1], b[1], clamp((t - a[0]) / (b[0] - a[0] || 1), 0, 1));
    }
  }
  return C(stops[0][1]);
}
function lightOf(c) { return toLab(c)[0]; }

/* ---------- palette (spec) ---------- */
var P = {
  void: '#000000', structure: '#2a3550', skyline: '#1f5566', text: '#fff1dc', text2: '#8fa0c0',
  accent: '#3b82f6', ok: '#34c27e', warn: '#e0a23a', danger: '#ef5350', sun: '#ffd23f',
  dusk1: '#ff7a3d', dusk2: '#e0457b', day1: '#4aa3ff', day2: '#bfe3ff', night1: '#1c2a78', night2: '#3a2a7a',
  cloud: '#d6deef', shade: '#7484a8', rain: '#6fb4ff', moon: '#f0ead0', glow: '#ffc860'
};

/* ---------- framebuffer ---------- */
function clr() { fb.fill(0); }
function setClip(x, y, w, h) { clip.x0 = Math.max(0, x); clip.y0 = Math.max(0, y); clip.x1 = Math.min(W, x + w); clip.y1 = Math.min(H, y + h); }
function noClip() { clip.x0 = 0; clip.y0 = 0; clip.x1 = W; clip.y1 = H; }
function px(x, y, c, a) {
  x = Math.floor(x); y = Math.floor(y);
  if (x < clip.x0 || x >= clip.x1 || y < clip.y0 || y >= clip.y1) return;
  c = C(c);
  var i = (y * W + x) * 3;
  if (a === undefined || a >= 1) { fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; }
  else if (a > 0) {
    fb[i] = (fb[i] + (c[0] - fb[i]) * a + 0.5) | 0;
    fb[i + 1] = (fb[i + 1] + (c[1] - fb[i + 1]) * a + 0.5) | 0;
    fb[i + 2] = (fb[i + 2] + (c[2] - fb[i + 2]) * a + 0.5) | 0;
  }
}
function getpx(x, y) { x = clamp(Math.floor(x), 0, W - 1); y = clamp(Math.floor(y), 0, H - 1); var i = (y * W + x) * 3; return [fb[i], fb[i + 1], fb[i + 2]]; }
function addpx(x, y, c, a) {
  x = Math.floor(x); y = Math.floor(y);
  if (x < clip.x0 || x >= clip.x1 || y < clip.y0 || y >= clip.y1) return;
  c = C(c); a = a === undefined ? 1 : a;
  var i = (y * W + x) * 3;
  fb[i] = Math.min(255, fb[i] + c[0] * a); fb[i + 1] = Math.min(255, fb[i + 1] + c[1] * a); fb[i + 2] = Math.min(255, fb[i + 2] + c[2] * a);
}
function rect(x, y, w, h, c, a) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) px(x + i, y + j, c, a); }
function hl(x, y, w, c, a) { for (var i = 0; i < w; i++) px(x + i, y, c, a); }
function vl(x, y, h, c, a) { for (var j = 0; j < h; j++) px(x, y + j, c, a); }
function line(x0, y0, x1, y1, c, a) {
  x0 = Math.round(x0); y0 = Math.round(y0); x1 = Math.round(x1); y1 = Math.round(y1);
  var dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0), sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1, e = dx + dy, n = 0;
  for (;;) {
    px(x0, y0, c, a);
    if ((x0 === x1 && y0 === y1) || n++ > 400) break;
    var e2 = 2 * e;
    if (e2 >= dy) { e += dy; x0 += sx; }
    if (e2 <= dx) { e += dx; y0 += sy; }
  }
}
function disc(cx, cy, r, c, a) {
  var rr = r * r + r * 0.6;
  for (var j = -r; j <= r; j++) for (var i = -r; i <= r; i++) if (i * i + j * j <= rr) px(cx + i, cy + j, c, a);
}
function ring(cx, cy, r, c, a, th) {
  th = th || 1; var R = r + 0.5, lo = R - th, k = Math.ceil(r + 1);
  for (var j = -k; j <= k; j++) for (var i = -k; i <= k; i++) { var d = Math.sqrt(i * i + j * j); if (d <= R && d > lo) px(cx + i, cy + j, c, a); }
}
function arc(cx, cy, r, a0, a1, c, a, th) {
  th = th || 1; var R = r + 0.5, lo = R - th, k = Math.ceil(r + 1), span = a1 - a0;
  for (var j = -k; j <= k; j++) for (var i = -k; i <= k; i++) {
    var d = Math.sqrt(i * i + j * j);
    if (d <= R && d > lo) { var ang = Math.atan2(j, i), rel = ((ang - a0) % TAU + TAU) % TAU; if (rel <= span) px(cx + i, cy + j, c, a); }
  }
}
function sprite(rows, pal, x, y, flip, a) {
  for (var j = 0; j < rows.length; j++) {
    var row = rows[j], n = row.length;
    for (var i = 0; i < n; i++) {
      var ch = row.charAt(flip ? n - 1 - i : i);
      if (ch === '.' || ch === ' ') continue;
      var col = pal[ch]; if (col) px(x + i, y + j, col, a);
    }
  }
}
function vgrad(x, y, w, h, stops, bands, a) {
  var cols = [], b;
  for (b = 0; b < bands; b++) cols.push(grad(stops, (b + 0.5) / bands));
  for (var j = 0; j < h; j++) {
    var bi = Math.min(bands - 1, Math.floor(j / h * bands));
    for (var i = 0; i < w; i++) px(x + i, y + j, cols[bi], a);
  }
}
var BAY = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
function bayer(x, y) { return (BAY[((y & 3) << 2) | (x & 3)] + 0.5) / 16; }
function rng(seed) { return function () { seed |= 0; seed = seed + 0x6D2B79F5 | 0; var t = Math.imul(seed ^ seed >>> 15, 1 | seed); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; }
function tri(x) { x = x - Math.floor(x); return x < 0.5 ? x * 2 : 2 - x * 2; }
function ease(t) { t = clamp(t, 0, 1); return 1 - Math.pow(1 - t, 3); }

/* ---------- fonts ---------- */
function parseGlyphs(src, h, up) {
  var g = {};
  Object.keys(src).forEach(function (ch) {
    var rows = src[ch].split(' '), w = rows[0].length, d = new Uint8Array(w * h);
    for (var j = 0; j < rows.length && j < h; j++) for (var i = 0; i < w; i++) d[j * w + i] = rows[j].charAt(i) === '#' ? 1 : 0;
    g[ch] = { w: w, d: d };
  });
  return g;
}
var MOTE_SRC = {
  A: '.#. #.# ### #.# #.#', B: '##. #.# ##. #.# ##.', C: '.## #.. #.. #.. .##', D: '##. #.# #.# #.# ##.', E: '### #.. ##. #.. ###',
  F: '### #.. ##. #.. #..', G: '.## #.. #.# #.# .##', H: '#.# #.# ### #.# #.#', I: '### .#. .#. .#. ###', J: '..# ..# ..# #.# .#.',
  K: '#.# #.# ##. #.# #.#', L: '#.. #.. #.. #.. ###', M: '#.# ### ### #.# #.#', N: '##. #.# #.# #.# #.#', O: '### #.# #.# #.# ###',
  P: '### #.# ### #.. #..', Q: '.#. #.# #.# ##. .##', R: '##. #.# ##. #.# #.#', S: '.## #.. .#. ..# ##.', T: '### .#. .#. .#. .#.',
  U: '#.# #.# #.# #.# ###', V: '#.# #.# #.# #.# .#.', W: '#.# #.# ### ### #.#', X: '#.# #.# .#. #.# #.#', Y: '#.# #.# .#. .#. .#.',
  Z: '### ..# .#. #.. ###', '0': '### #.# #.# #.# ###', '1': '.#. ##. .#. .#. ###', '2': '##. ..# .#. #.. ###', '3': '##. ..# .#. ..# ##.',
  '4': '#.# #.# ### ..# ..#', '5': '### #.. ##. ..# ##.', '6': '.## #.. ### #.# ###', '7': '### ..# .#. .#. .#.', '8': '### #.# ### #.# ###',
  '9': '### #.# ### ..# ##.', ':': '. # . # .', '.': '. . . . #', '-': '... ... ### ... ...', '/': '..# ..# .#. #.. #..', '%': '#.# ..# .#. #.. #.#',
  '°': '## ## .. .. ..', '+': '... .#. ### .#. ...', '·': '. . # . .', '!': '# # # . #', ',': '. . . # #', '\'': '# # . . .', '?': '##. ..# .#. ... .#.',
  ' ': '.. .. .. .. ..', '<': '..# .#. #.. .#. ..#', '>': '#.. .#. ..# .#. #..'
};
var GLYPH_SRC = {
  A: '.###. #...# #...# ##### #...# #...# #...#', B: '####. #...# #...# ####. #...# #...# ####.', C: '.###. #...# #.... #.... #.... #...# .###.',
  D: '####. #...# #...# #...# #...# #...# ####.', E: '##### #.... #.... ####. #.... #.... #####', F: '##### #.... #.... ####. #.... #.... #....',
  G: '.###. #...# #.... #.### #...# #...# .###.', H: '#...# #...# #...# ##### #...# #...# #...#', I: '### .#. .#. .#. .#. .#. ###',
  J: '..### ....# ....# ....# #...# #...# .###.', K: '#...# #..#. #.#.. ##... #.#.. #..#. #...#', L: '#.... #.... #.... #.... #.... #.... #####',
  M: '#...# ##.## #.#.# #.#.# #...# #...# #...#', N: '#...# ##..# ##..# #.#.# #..## #..## #...#', O: '.###. #...# #...# #...# #...# #...# .###.',
  P: '####. #...# #...# ####. #.... #.... #....', Q: '.###. #...# #...# #...# #.#.# #..#. .##.#', R: '####. #...# #...# ####. #.#.. #..#. #...#',
  S: '.#### #.... #.... .###. ....# ....# ####.', T: '##### ..#.. ..#.. ..#.. ..#.. ..#.. ..#..', U: '#...# #...# #...# #...# #...# #...# .###.',
  V: '#...# #...# #...# #...# #...# .#.#. ..#..', W: '#...# #...# #...# #.#.# #.#.# ##.## #...#', X: '#...# #...# .#.#. ..#.. .#.#. #...# #...#',
  Y: '#...# #...# .#.#. ..#.. ..#.. ..#.. ..#..', Z: '##### ....# ...#. ..#.. .#... #.... #####',
  a: '..... ..... .###. ....# .#### #...# .####', b: '#.... #.... #.##. ##..# #...# ##..# #.##.', c: '.... .... .### #... #... #... .###',
  d: '....# ....# .##.# #..## #...# #..## .##.#', e: '..... ..... .###. #...# ##### #.... .###.', f: '..## .#.. ###. .#.. .#.. .#.. .#..',
  g: '..... ..... .#### #...# #...# #...# .#### ....# .###.', h: '#.... #.... #.##. ##..# #...# #...# #...#', i: '. # . # # # #',
  j: '.# .. .# .# .# .# .# .# #.', k: '#... #... #..# #.#. ##.. #.#. #..#', l: '##. .#. .#. .#. .#. .#. .##',
  m: '..... ..... ##.#. #.#.# #.#.# #.#.# #.#.#', n: '..... ..... #.##. ##..# #...# #...# #...#', o: '..... ..... .###. #...# #...# #...# .###.',
  p: '..... ..... #.##. ##..# #...# ##..# #.##. #.... #....', q: '..... ..... .##.# #..## #...# #..## .##.# ....# ....#',
  r: '.... .... #.## ##.. #... #... #...', s: '..... ..... .#### #.... .###. ....# ####.', t: '.... .#.. ###. .#.. .#.. .#.. ..##',
  u: '..... ..... #...# #...# #...# #..## .##.#', v: '..... ..... #...# #...# #...# .#.#. ..#..', w: '..... ..... #...# #...# #.#.# #.#.# .#.#.',
  x: '..... ..... #...# .#.#. ..#.. .#.#. #...#', y: '..... ..... #...# #...# #...# #...# .#### ....# .###.', z: '..... ..... ##### ...#. ..#.. .#... #####',
  '0': '.###. #...# #..## #.#.# ##..# #...# .###.', '1': '..#.. .##.. ..#.. ..#.. ..#.. ..#.. .###.', '2': '.###. #...# ....# ...#. ..#.. .#... #####',
  '3': '.###. #...# ....# ..##. ....# #...# .###.', '4': '...#. ..##. .#.#. #..#. ##### ...#. ...#.', '5': '##### #.... ####. ....# ....# #...# .###.',
  '6': '..##. .#... #.... ####. #...# #...# .###.', '7': '##### ....# ...#. ..#.. ..#.. ..#.. ..#..', '8': '.###. #...# #...# .###. #...# #...# .###.',
  '9': '.###. #...# #...# .#### ....# ...#. .##..', ' ': '... ... ... ... ... ... ...', '.': '. . . . . . #', ',': '.. .. .. .. .# .# #.', ':': '. . # . # . .',
  '-': '... ... ... ### ... ... ...', '/': '..# ..# .#. .#. .#. #.. #..', '%': '##..# ##..# ...#. ..#.. .#... #..## #..##', '°': '### #.# ### ... ... ... ...',
  '·': '. . . # . . .', '+': '... ... .#. ### .#. ... ...', '!': '# # # # # . #', '\'': '# # . . . . .', '?': '.###. #...# ....# ...#. ..#.. ..... ..#..',
  '(': '.# #. #. #. #. #. .#', ')': '#. .# .# .# .# .# #.', '&': '.##.. #..#. .##.. #..#. #..## #..#. .##.#', '#': '.#.#. ##### .#.#. .#.#. ##### .#.#. .....'
};
/* Slab: 15px numerals, 2px strokes, chamfered corners; built procedurally into bitmaps */
function slabGrid(w, h) { return { w: w, d: new Uint8Array(w * h) }; }
function slabSet(g, x, y) { if (x >= 0 && x < g.w && y >= 0 && y < 15) g.d[y * g.w + x] = 1; }
function slabRect(g, x, y, w, h) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) slabSet(g, x + i, y + j); }
function slabThick(g, x0, y0, x1, y1) { var n = y1 - y0; for (var j = 0; j <= n; j++) { var x = Math.round(x0 + (x1 - x0) * (j / n)); slabSet(g, x, y0 + j); slabSet(g, x + 1, y0 + j); } }
function buildSlab() {
  var segs = { 0: 'abcdef', 2: 'abged', 3: 'abgcd', 4: 'fgbc', 5: 'afgcd', 6: 'afgedc', 7: 'abc', 8: 'abcdefg', 9: 'abcdfg' };
  var out = {};
  Object.keys(segs).forEach(function (k) {
    var g = slabGrid(9, 15), s = segs[k];
    if (s.indexOf('a') >= 0) slabRect(g, 1, 0, 7, 2);
    if (s.indexOf('g') >= 0) slabRect(g, 1, 6, 7, 2);
    if (s.indexOf('d') >= 0) slabRect(g, 1, 13, 7, 2);
    if (s.indexOf('f') >= 0) slabRect(g, 0, 1, 2, 7);
    if (s.indexOf('b') >= 0) slabRect(g, 7, 1, 2, 7);
    if (s.indexOf('e') >= 0) slabRect(g, 0, 7, 2, 7);
    if (s.indexOf('c') >= 0) slabRect(g, 7, 7, 2, 7);
    out[k] = g;
  });
  var g1 = slabGrid(6, 15); slabRect(g1, 3, 0, 2, 15); slabSet(g1, 2, 1); slabSet(g1, 1, 2); slabSet(g1, 2, 0); slabSet(g1, 1, 3); slabSet(g1, 2, 2); slabSet(g1, 0, 3); slabSet(g1, 2, 3);
  out['1'] = g1;
  var gdot = slabGrid(2, 15); slabRect(gdot, 0, 13, 2, 2); out['.'] = gdot;
  var gc = slabGrid(2, 15); slabRect(gc, 0, 3, 2, 2); slabRect(gc, 0, 10, 2, 2); out[':'] = gc;
  var gd = slabGrid(5, 15); ['.###.', '##.##', '##.##', '##.##', '.###.'].forEach(function (r, j) { for (var i = 0; i < 5; i++) if (r.charAt(i) === '#') slabSet(gd, i, j); }); out['°'] = gd;
  var gm = slabGrid(5, 15); slabRect(gm, 0, 6, 5, 2); out['-'] = gm;
  var gh = slabGrid(9, 15); slabRect(gh, 0, 0, 2, 15); slabRect(gh, 7, 0, 2, 15); slabRect(gh, 2, 6, 5, 2); out['H'] = gh;
  var gM = slabGrid(12, 15); slabRect(gM, 0, 0, 2, 15); slabRect(gM, 10, 0, 2, 15); slabThick(gM, 1, 0, 5, 9); slabThick(gM, 9, 0, 5, 9); out['M'] = gM;
  var gW = slabGrid(14, 15); slabThick(gW, 0, 0, 3, 14); slabThick(gW, 6, 4, 3, 14); slabThick(gW, 6, 4, 9, 14); slabThick(gW, 12, 0, 9, 14); out['W'] = gW;
  var gl = slabGrid(7, 15); slabThick(gl, 5, 2, 1, 7); slabThick(gl, 1, 7, 5, 12); out['<'] = gl;
  out['O'] = out['0'];
  var gD = slabGrid(9, 15); slabRect(gD, 0, 0, 2, 15); slabRect(gD, 2, 0, 5, 2); slabRect(gD, 2, 13, 5, 2); slabRect(gD, 7, 2, 2, 11); slabSet(gD, 7, 1); slabSet(gD, 7, 13); out['D'] = gD;
  var gN = slabGrid(9, 15); slabRect(gN, 0, 0, 2, 15); slabRect(gN, 7, 0, 2, 15); slabThick(gN, 1, 1, 6, 13); out['N'] = gN;
  var gE = slabGrid(9, 15); slabRect(gE, 0, 0, 2, 15); slabRect(gE, 2, 0, 7, 2); slabRect(gE, 2, 6, 6, 2); slabRect(gE, 2, 13, 7, 2); out['E'] = gE;
  var gp = slabGrid(11, 15);
  ['.##.', '####', '####', '.##.'].forEach(function (r, j) { for (var i = 0; i < 4; i++) if (r.charAt(i) === '#') { slabSet(gp, i, j + 1); slabSet(gp, 7 + i, j + 10); } });
  slabThick(gp, 8, 1, 1, 13);
  out['%'] = gp;
  return out;
}
var SLAB_G = buildSlab(); SLAB_G[' '] = { w: 2, d: new Uint8Array(30) };
var FONTS = {
  mote: { n: 'mote', h: 5, tr: 1, up: true, g: parseGlyphs(MOTE_SRC, 5), bevel: false },
  glyph: { n: 'glyph', h: 9, tr: 1, g: parseGlyphs(GLYPH_SRC, 9), bevel: false },
  slab: { n: 'slab', h: 15, tr: 1, g: SLAB_G, bevel: true }
};
var gcache = {}, gcount = 0;
function grid(f, str, sc) {
  var key = f.n + sc + '|' + str, g = gcache[key];
  if (g) return g;
  var gl = [], w = 0, i, ch, G;
  for (i = 0; i < str.length; i++) {
    ch = str.charAt(i);
    G = f.g[ch] || (f.up && f.g[ch.toUpperCase()]) || f.g[' '] || f.g['?'] || { w: 3, d: new Uint8Array(3 * f.h) };
    gl.push(G); w += G.w + (i ? f.tr : 0);
  }
  var h = f.h, d = new Uint8Array(Math.max(1, w * h)), x = 0;
  for (i = 0; i < gl.length; i++) {
    G = gl[i];
    for (var j = 0; j < h; j++) for (var k = 0; k < G.w; k++) if (G.d[j * G.w + k]) d[j * w + x + k] = 1;
    x += G.w + f.tr;
  }
  if (sc > 1) {
    var w2 = w * sc, h2 = h * sc, d2 = new Uint8Array(Math.max(1, w2 * h2));
    for (var y = 0; y < h2; y++) for (var xx = 0; xx < w2; xx++) d2[y * w2 + xx] = d[((y / sc) | 0) * w + ((xx / sc) | 0)];
    g = { w: w2, h: h2, d: d2 };
  } else g = { w: w, h: h, d: d };
  if (++gcount > 600) { gcache = {}; gcount = 0; }
  return (gcache[key] = g);
}
function measure(font, str, sc) { return grid(FONTS[font], String(str), sc || 1).w; }
/* text(font,str,x,y,color,{align,outline,glow,glowColor,shadow,scale,a,bevel}) returns width */
function text(font, str, x, y, col, o) {
  o = o || {};
  var f = FONTS[font], sc = o.scale || 1, g = grid(f, String(str), sc), w = g.w, h = g.h, d = g.d, a = o.a === undefined ? 1 : o.a;
  if (o.align === 'r') x -= w; else if (o.align === 'c') x -= (w >> 1);
  x = Math.round(x); y = Math.round(y);
  if (font !== 'slab' && SEAMLOG && Math.max(x, clip.x0) <= 63 && Math.min(x + w, clip.x1) >= 65) SEAMLOG.push(font + ':' + str + '@' + x + ',' + y);
  function at(i, j) { return i >= 0 && j >= 0 && i < w && j < h && d[j * w + i] === 1; }
  var i, j;
  if (o.outline || o.glow || o.shadow) {
    for (j = -1; j <= h; j++) for (i = -1; i <= w; i++) {
      if (at(i, j)) continue;
      if (o.shadow && at(i - 1, j - 1)) px(x + i, y + j, '#000000', 0.7 * a);
      if (o.outline && (at(i - 1, j) || at(i + 1, j) || at(i, j - 1) || at(i, j + 1) || at(i - 1, j - 1) || at(i + 1, j - 1) || at(i - 1, j + 1) || at(i + 1, j + 1))) px(x + i, y + j, o.outline, a);
      else if (o.glow && (at(i - 1, j) || at(i + 1, j) || at(i, j - 1) || at(i, j + 1))) px(x + i, y + j, o.glowColor || col, 0.35 * a);
    }
  }
  var bev = f.bevel && o.bevel !== false, base = typeof col === 'function' ? null : C(col);
  for (j = 0; j < h; j++) for (i = 0; i < w; i++) {
    if (d[j * w + i] !== 1) continue;
    var c = base || C(col(i, j));
    if (bev) {
      if (!at(i, j - 1)) c = mix(c, '#ffffff', 0.18);
      else if (!at(i, j + 1)) c = scl(c, 0.78);
    }
    px(x + i, y + j, c, a);
  }
  return w;
}
function marquee(font, str, x, y, w, col, t, o) {
  var tw = measure(font, str, (o && o.scale) || 1);
  if (tw <= w) { text(font, str, x, y, col, o); return; }
  var L = tw - w + 4, cyc = 3 + L / 20, p = t % cyc, off = p < 1.5 ? 0 : Math.min(L, Math.floor((p - 1.5) * 20));
  var sx = clip.x0, sy = clip.y0, ex = clip.x1, ey = clip.y1;
  setClip(Math.max(sx, x), Math.max(sy, y - 1), Math.min(w, ex - x), 16);
  text(font, str, x - off, y, col, o);
  clip.x0 = sx; clip.y0 = sy; clip.x1 = ex; clip.y1 = ey;
}
function fmtTime(sec) { sec = Math.max(0, Math.floor(sec)); var m = Math.floor(sec / 60), s = sec % 60; return m + ':' + (s < 10 ? '0' : '') + s; }
/* ---------- clock helpers ---------- */
var CLKD = { h12: true, seconds: false, lead0: false, colon: 'steady' };
function kf(s) { return def(s, CLKD); }
function p2(n) { return (n < 10 ? '0' : '') + n; }
function hourStr(hh, k) { var h = k.h12 ? (hh % 12 || 12) : hh; return (k.lead0 && h < 10) ? '0' + h : String(h); }
function colonOn(k, t, force) { return force || k.colon !== 'blink' || Math.floor(t * 2) % 2 === 0; }
function clockSmall(mins, k) { var hh = Math.floor(mins / 60) % 24, mm = mins % 60; return hourStr(hh, k) + ':' + p2(mm) + (k.h12 ? (hh >= 12 ? 'PM' : 'AM') : ''); }
/* Slab clock; 12h adds Mote AM/PM top-right of digits, seconds sit bottom-right (Glyph at 1x, Mote at 2x). o:{align,scale,steady,fx} */
function drawClock(x, y, hh, mm, ss, k, t, col, o) {
  o = o || {};
  var sc = o.scale || 1, str = hourStr(hh, k) + (colonOn(k, t, o.steady) ? ':' : ' ') + p2(mm), fx = o.fx || {}, sf = sc === 1 ? 'glyph' : 'mote';
  var sw = measure('slab', str, sc), ex = 0, gap = sc > 1 ? 4 : 3, kk, op = { scale: sc };
  if (k.h12) ex = measure('mote', 'PM');
  if (k.seconds) ex = Math.max(ex, measure(sf, '00'));
  var total = sw + (ex ? gap + ex : 0);
  if (o.align === 'c') x -= (total >> 1);
  for (kk in fx) op[kk] = fx[kk];
  text('slab', str, x, y, col, op);
  if (ex) {
    var ax = x + sw + gap, o2 = { outline: fx.outline };
    if (k.h12) text('mote', hh >= 12 ? 'PM' : 'AM', ax, y, col, o2);
    if (k.seconds) text(sf, p2(ss), ax, sc === 1 ? y + 8 : y + 15 * sc - 5, mix(col, '#000000', 0.25), o2);
  }
  return total;
}
function def(s, d) { var o = {}, k; for (k in d) o[k] = d[k]; if (s) for (k in s) if (s[k] !== undefined) o[k] = s[k]; return o; }

/* ---------- strip helpers ---------- */
function sampleRows(y0, y1) {
  var out = [];
  for (var i = 0; i < STRIPN; i++) {
    var xa = Math.floor(i * W / STRIPN), xb = Math.max(xa + 1, Math.floor((i + 1) * W / STRIPN)), r = 0, g = 0, b = 0, n = 0;
    for (var y = y0; y <= y1; y++) for (var x = xa; x < xb; x++) { var k = (y * W + x) * 3; r += fb[k]; g += fb[k + 1]; b += fb[k + 2]; n++; }
    out.push([Math.round(r / n), Math.round(g / n), Math.round(b / n)]);
  }
  return out;
}
function stripFill(fn) { var o = []; for (var i = 0; i < STRIPN; i++) o.push(fn(i, i / (STRIPN - 1))); return o; }
function stripColor(c, k) { return stripFill(function () { return scl(c, k === undefined ? 1 : k); }); }

/* ---------- misc raster helpers ---------- */
var scenes = {};
function polyFill(pts, col, a) {
  var minY = 999, maxY = -999, i;
  pts.forEach(function (p) { minY = Math.min(minY, p[1]); maxY = Math.max(maxY, p[1]); });
  for (var y = Math.floor(minY); y <= Math.ceil(maxY); y++) {
    var xs = [], yy = y + 0.5;
    for (i = 0; i < pts.length; i++) {
      var p = pts[i], q = pts[(i + 1) % pts.length];
      if ((p[1] <= yy && q[1] > yy) || (q[1] <= yy && p[1] > yy)) xs.push(p[0] + (yy - p[1]) / (q[1] - p[1]) * (q[0] - p[0]));
    }
    xs.sort(function (m, n) { return m - n; });
    for (i = 0; i + 1 < xs.length; i += 2) for (var x = Math.round(xs[i]); x < Math.round(xs[i + 1]); x++) px(x, y, col, a);
  }
}
function blockResolve(prog) {
  /* prog 0..1 : 16 -> 8 -> 4 -> 1 blocks */
  if (prog >= 1) return;
  var b = prog < 0.3 ? 16 : prog < 0.55 ? 8 : prog < 0.8 ? 4 : 2;
  for (var by = 0; by < H; by += b) for (var bx = 0; bx < W; bx += b) {
    var r = 0, g = 0, bl = 0, n = 0, x, y;
    for (y = by; y < Math.min(H, by + b); y++) for (x = bx; x < Math.min(W, bx + b); x++) { var k = (y * W + x) * 3; r += fb[k]; g += fb[k + 1]; bl += fb[k + 2]; n++; }
    r = Math.round(r / n); g = Math.round(g / n); bl = Math.round(bl / n);
    for (y = by; y < Math.min(H, by + b); y++) for (x = bx; x < Math.min(W, bx + b); x++) { var k2 = (y * W + x) * 3; fb[k2] = r; fb[k2 + 1] = g; fb[k2 + 2] = bl; }
  }
}
function dimAll(k) { for (var i = 0; i < fb.length; i++) fb[i] = (fb[i] * k + 0.5) | 0; }
function renderTo(buf, fn) { var save = fb; fb = buf; try { fn(); } finally { fb = save; } }
function dissolve(a, b, p) { /* 4x4 Bayer dissolve from a to b into fb */
  for (var y = 0; y < H; y++) for (var x = 0; x < W; x++) { var i = (y * W + x) * 3, s = p > bayer(x, y) ? b : a; fb[i] = s[i]; fb[i + 1] = s[i + 1]; fb[i + 2] = s[i + 2]; }
}
function moonDisc(x, y, d, ph, col, dark, a) {
  var rr = d / 2, crater = [[0.3, -0.2], [-0.2, 0.35], [0.1, 0.1]];
  for (var j = 0; j < d; j++) for (var i = 0; i < d; i++) {
    var dx = (i + 0.5 - rr) / rr, dy = (j + 0.5 - rr) / rr;
    if (dx * dx + dy * dy > 1) continue;
    var xt = Math.cos(TAU * ph) * Math.sqrt(1 - dy * dy), lit = ph <= 0.5 ? dx > xt : dx < -xt;
    if (lit) {
      var cc = col;
      if (d >= 10) crater.forEach(function (q) { if (Math.abs(dx - q[0]) < 0.18 && Math.abs(dy - q[1]) < 0.18) cc = mix(col, '#a09a80', 0.45); });
      px(x + i, y + j, cc, a);
    } else if (dark) px(x + i, y + j, dark, a === undefined ? 1 : a);
  }
}

/* ---------- World layer ---------- */
var TOD = {
  day: { el: 0.72, bx: 62, by: 12, hh: 7, mm: 42, dt: 0 },
  dusk: { el: 0.12, bx: 104, by: 41, hh: 19, mm: 42, dt: -4 },
  night: { el: -0.45, bx: 60, by: 14, hh: 23, mm: 10, dt: -9 }
};
var SKY_KEYS = [
  { e: -0.3, c: ['#1c2a78', '#2a2a7a', '#3a2a7a'] },
  { e: -0.02, c: ['#26358a', '#5a3a8a', '#a04a8a'] },
  { e: 0.14, c: ['#4a4ab0', '#e0457b', '#ff7a3d'] },
  { e: 0.72, c: ['#4aa3ff', '#86c4ff', '#bfe3ff'] }
];
function skyAt(el) {
  var k = SKY_KEYS, i;
  if (el <= k[0].e) return k[0].c;
  if (el >= k[k.length - 1].e) return k[k.length - 1].c;
  for (i = 1; i < k.length; i++) if (el <= k[i].e) {
    var t = (el - k[i - 1].e) / (k[i].e - k[i - 1].e);
    return [0, 1, 2].map(function (n) { return mixLab(k[i - 1].c[n], k[i].c[n], t); });
  }
}
var CL = {
  S: ['...####....', '.#########.', '###########', '.sssssssss.'],
  M: ['.....#####.......', '...#########.##..', '.#############.##', '#################', '.sssssssssssssss.', '..sssssssssssss..'],
  L: ['........#####............', '......#########..####....', '...#####################.', '.#######################.', '#########################', '#########################', '.sssssssssssssssssssssss.', '...sssssssssssssssssss...']
};
var CLOUDS = [
  { k: 'M', y: 6, x0: 10, sp: 1.0 }, { k: 'S', y: 22, x0: 80, sp: 0.8 }, { k: 'L', y: 12, x0: 52, sp: 1.2 }, { k: 'S', y: 2, x0: 110, sp: 0.6 }, { k: 'M', y: 26, x0: 30, sp: 0.9 }
];
function genSkyline() {
  var r = rng(11), x = -3, out = [];
  while (x < W + 2) {
    if (r() < 0.26) { var rad = 3 + ((r() * 2) | 0); out.push({ t: 't', x: x + rad, r: rad }); x += rad * 2 + ((r() * 3) | 0); }
    else {
      var w = 11 + ((r() * 7) | 0), h = 7 + ((r() * 6) | 0), wins = [], cx, ry;
      for (ry = 0; ry < 2; ry++) for (cx = 2; cx + 2 <= w - 2; cx += 4) wins.push({ x: cx, y: 2 + ry * 4, v: r() });
      out.push({ t: 'h', x: x, w: w, h: h, roof: r() < 0.72 ? 1 : 0, chim: r() < 0.4, wins: wins });
      x += w + ((r() * 2) | 0);
    }
  }
  return out;
}
var SKYLINE = genSkyline();
var GY = 56;
function drawSkyline(litP, t, wf) {
  var i, b;
  for (i = 0; i < 128; i++) { var hh = 5 + Math.round(3 * Math.sin(i * 0.11) + 2 * Math.sin(i * 0.31 + 1)); vl(i, GY - hh - 3, hh + 3, '#2a3550'); }
  for (i = 0; i < SKYLINE.length; i++) {
    b = SKYLINE[i];
    if (b.t === 't') { vl(b.x, GY - 3, 3, '#1a4a50'); disc(b.x, GY - 3 - b.r, b.r, '#1a6a5a'); px(b.x - 1, GY - 5 - b.r, '#238a6a'); }
    else {
      rect(b.x, GY - b.h, b.w, b.h, P.skyline);
      if (b.roof) for (var k = 0; k <= (b.w >> 1) && k < 6; k++) hl(b.x + k, GY - b.h - 1 - k, b.w - 2 * k, P.skyline);
      if (b.chim) { var cym = GY - b.h - (b.roof ? 5 : 3); rect(b.x + b.w - 4, cym, 2, 4, '#1a4a58'); if (t !== undefined) for (var q = 1; q <= 4; q++) px(b.x + b.w - 4 + Math.round(q * (wf || 0) * 3.2 + Math.sin(t * 1.4 + q * 0.9 + b.x) * 0.8), cym - q * 2.2, '#c0c8d8', 0.6 - q * 0.1); }
      b.wins.forEach(function (w) { px(b.x + w.x, GY - b.h + w.y, w.v < litP ? P.glow : '#17424f'); px(b.x + w.x + 1, GY - b.h + w.y, w.v < litP ? P.glow : '#17424f'); px(b.x + w.x, GY - b.h + w.y + 1, w.v < litP ? '#e09a40' : '#17424f'); px(b.x + w.x + 1, GY - b.h + w.y + 1, w.v < litP ? '#e09a40' : '#17424f'); });
    }
  }
  rect(0, GY, W, H - GY, '#173f4d'); hl(0, GY, W, '#2a6a80');
}
function haze(pm) {
  if (pm < 12) return;
  var col = pm > 35 ? '#ff8a3d' : '#e8c040', dens = pm > 35 ? 0.5 : 0.25;
  for (var y = 32; y < 56; y++) for (var x = 0; x < W; x++) if (bayer(x, y) < dens * (0.5 + (y - 32) / 24 * 0.8)) px(x, y, col, 0.55);
}
function wstate(c) {
  var s = c.st.w;
  if (!s) { s = c.st.w = { el: null, bx: 0, by: 0, p: [], acc: 0, dr: 0, ws: null, fl: 0 }; }
  return s;
}
function drawWorld(c, o) {
  var s = wstate(c), T = TOD[o.tod] || TOD.day, dt = Math.min(0.1, c.dt || 0), t = c.t, i, x, y;
  if (s.el === null) { s.el = T.el; s.bx = T.bx; s.by = T.by; }
  var k = 1 - Math.exp(-dt * 1.3);
  s.el += (T.el - s.el) * k; s.bx += (T.bx - s.bx) * k; s.by += (T.by - s.by) * k;
  var wnd = o.wind === undefined ? 4 : o.wind, storm = !!o.storm;
  s.ws = s.ws === null ? wnd : s.ws + (wnd - s.ws) * (1 - Math.exp(-dt * 0.8));
  var wf = s.ws / 40;
  s.dr += dt * (0.9 + s.ws * 0.35);
  if (storm && Math.random() < dt * 0.45) s.fl = 1;
  s.fl = Math.max(0, s.fl - dt * 4.5);
  var el = s.el, sky = skyAt(el);
  /* sky: 8 OKLab bands */
  for (var b = 0; b < 8; b++) {
    var tt = (b + 0.5) / 8, col = tt < 0.5 ? mixLab(sky[0], sky[1], tt * 2) : mixLab(sky[1], sky[2], (tt - 0.5) * 2);
    if (o.wx && o.wx !== 'clear') col = mix(col, storm ? '#59627e' : '#8090b0', clamp(el / 0.5, 0, 1) * (storm ? 0.75 : 0.5));
    if (s.fl > 0) col = mix(col, '#e8ecff', s.fl * 0.55);
    rect(0, Math.round(b * 46 / 8), W, Math.round((b + 1) * 46 / 8) - Math.round(b * 46 / 8), col);
  }
  /* stars */
  var starA = clamp((0.08 - el) * 3, 0, 1);
  if (starA > 0.02) { var r = rng(5); for (i = 0; i < 22; i++) { var sx = Math.floor(r() * 128), sy = Math.floor(r() * 34), ph = r(); if (sx > 90 && sy > 18) continue; var tw = 0.6 + 0.4 * Math.sin(t * 0.8 + ph * 9); px(sx, sy, '#c8d0ff', starA * tw); } }
  /* sun / moon */
  var sunA = clamp((el + 0.12) / 0.15, 0, 1), bx = Math.round(s.bx), by = Math.round(s.by);
  if (o.body !== false) {
    if (sunA > 0.02) {
      var br = 1 + 0.08 * Math.sin(t * TAU / 6);
      disc(bx, by, 8, P.sun, 0.12 * sunA * br); disc(bx, by, 6, P.sun, 0.22 * sunA * br); disc(bx, by, 4, el < 0.3 ? '#ffb040' : P.sun, sunA); px(bx - 1, by - 1, '#fff6c0', sunA);
    }
    if (sunA < 0.98) moonDisc(bx - 4, by - 4, 9, 0.38, P.moon, '#2a3a6a', 1 - sunA);
  }
  /* clouds */
  var nC = o.clouds !== undefined ? o.clouds : (storm ? 5 : o.wx === 'rain' ? 4 : o.wx === 'snow' ? 3 : o.wx === 'cloudy' ? 3 : 1);
  var nightF = clamp(-el / 0.25, 0, 1), duskF = clamp(1 - Math.abs(el - 0.12) / 0.2, 0, 1);
  var cc = mix(mix(P.cloud, '#ffb08a', duskF * 0.5), '#4a5aa0', nightF * 0.75), cs = mix(mix(P.shade, '#d070a0', duskF * 0.4), '#2f3a78', nightF * 0.6);
  if (o.wx !== 'clear') { cc = mix(cc, P.shade, storm ? 0.65 : 0.35); cs = mix(cs, '#4a5a88', 0.4); }
  for (i = 0; i < nC; i++) {
    var cl = CLOUDS[i], rows = CL[cl.k], cw = rows[0].length, span = W + 50;
    var cx = ((cl.x0 + Math.floor(s.dr * cl.sp)) % span + span) % span - 25;
    sprite(rows, { '#': cc, s: cs }, cx, cl.y);
  }
  /* precipitation (60 fps particles) */
  if (o.wx === 'rain' || o.wx === 'snow') {
    var rain = o.wx === 'rain';
    s.acc += dt * (rain ? (storm ? 320 : 230) : 28);
    var sl = rain ? 0.1 + wf * 0.8 : wf * 1.4;
    while (s.acc >= 1) { s.acc -= 1; s.p.push({ x: Math.random() * (128 + sl * 70) - sl * 70, y: -2, v: rain ? 80 + Math.random() * 30 : 9 + Math.random() * 9, ph: Math.random() * 6 }); }
    for (i = s.p.length - 1; i >= 0; i--) {
      var q = s.p[i]; q.y += q.v * dt; q.x += q.v * sl * dt;
      if (q.y > 56) { s.p.splice(i, 1); continue; }
      if (rain) { px(q.x, q.y, '#ffffff'); px(q.x - sl, q.y - 1, '#cfe6ff'); px(q.x - sl * 2, q.y - 2, P.rain, 0.7); }
      else px(q.x + Math.sin(t * 2 + q.ph) * 2, q.y, '#ffffff');
    }
    if (s.p.length > 520) s.p.splice(0, s.p.length - 520);
  } else s.p.length = 0;
  /* skyline with window glow */
  var litP = o.lit !== undefined ? o.lit : o.lights !== undefined ? (o.lights ? 0.9 : 0.04) : (el > 0.5 ? 0.12 : el > 0.05 ? 0.6 : 0.85);
  drawSkyline(litP, t, wf);
  if (o.pm) haze(o.pm);
  if (o.haze > 0.04) { var hc2 = mix(mix('#e8d8b8', '#e0905a', clamp(1 - Math.abs(el - 0.12) / 0.2, 0, 1) * 0.8), '#6a5a98', nightF); for (y = 28; y < 56; y++) for (x = 0; x < W; x++) if (bayer(x + (s.dr * 0.3 | 0), y) < o.haze * 0.7 * (1 - Math.abs(y - 48) / 20)) px(x, y, hc2, 0.5); }
}
/* ---------- World gallery: ten themes, one data contract ----------
   state: { tod:'day'|'dusk'|'night', wx:'clear'|'cloudy'|'rain'|'snow'|'storm', wind:0-40 mph, haze:0-1, lights:bool, future:'same'|'clear'|'rain'|'snow'|... }
   Every theme shows: sun/moon + sky by time, clouds/precip, wind, haze, lights-on; worldFrame blends in the +3h weather over x 88-104 (Bayer dither). */
var worlds = {}, WORLD_IDS1 = ['skyline', 'lakeside', 'coast', 'forest', 'desert', 'snowvillage', 'harbor', 'farm', 'orbit', 'reef'], WORLD_IDS2 = ['tide', 'coral', 'weave', 'flow', 'lamp', 'alpine', 'rail', 'terrace', 'marsh', 'aurora'], WORLD_IDS = WORLD_IDS1.concat(WORLD_IDS2);
function wnorm(s) {
  s = s || {};
  var wx = { clear: 1, cloudy: 1, rain: 1, snow: 1, storm: 1 }[s.wx] ? s.wx : 'clear', tod = TOD[s.tod] ? s.tod : 'day';
  return {
    tod: tod, wx: wx, wind: s.wind === undefined ? (wx === 'storm' ? 30 : 7) : clamp(+s.wind, 0, 40),
    haze: s.haze === undefined ? 0.1 : clamp(+s.haze, 0, 1), lights: s.lights === undefined ? tod !== 'day' : !!s.lights,
    future: wx, fx: ({ clear: 1, cloudy: 1, rain: 1, snow: 1, storm: 1 }[s.future] && s.future !== wx) ? s.future : null,
    fwind: s.futureWind === undefined ? undefined : clamp(+s.futureWind, 0, 40)
  };
}
function hsh(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function wnoise(x, y) {
  var xi = Math.floor(x), yi = Math.floor(y), xf = x - xi, yf = y - yi;
  xf = xf * xf * (3 - 2 * xf); yf = yf * yf * (3 - 2 * yf);
  var a = hsh(xi + yi * 57), b = hsh(xi + 1 + yi * 57), c = hsh(xi + (yi + 1) * 57), d = hsh(xi + 1 + (yi + 1) * 57);
  return a + (b - a) * xf + (c - a) * yf + (a - b - c + d) * xf * yf;
}
function wfbm(x, y) { return wnoise(x, y) * 0.55 + wnoise(x * 2.1 + 5.2, y * 2.1 + 1.3) * 0.3 + wnoise(x * 4.3 + 9.1, y * 4.3 + 3.7) * 0.15; }
function halo(cx, cy, r, col, a) {
  for (var j = -r; j <= r; j++) for (var i = -r; i <= r; i++) { var d = Math.sqrt(i * i + j * j); if (d <= r) addpx(cx + i, cy + j, col, a * (1 - d / r)); }
}
/* shared per-frame context: smoothed sun elevation, wind integrals, lightning, snow cover */
function wk(c, o) {
  var s = c.st.wk;
  if (!s) s = c.st.wk = { el: null, bx: 0, by: 0, wind: o.wind, dr: 0, sw: 0, fl: o.wx === 'storm' ? 0.7 : 0, p: [], acc: 0, rp: [], sm: [], smt: 0, lx: 70, ly: 48, sa: o.wx === 'snow' ? 0.8 : 0, rot: 0, cr: 0, hot: 0, tw: 0 };
  var T = TOD[o.tod] || TOD.day, dt = Math.min(0.1, c.dt || 0), t = c.t, storm = o.wx === 'storm';
  if (s.el === null) { s.el = T.el; s.bx = T.bx; s.by = T.by; }
  var kk = 1 - Math.exp(-dt * 1.3);
  s.el += (T.el - s.el) * kk; s.bx += (T.bx - s.bx) * kk; s.by += (T.by - s.by) * kk;
  s.wind += (o.wind - s.wind) * (1 - Math.exp(-dt * 0.8));
  var wf = s.wind / 40;
  s.dr += dt * (0.9 + s.wind * 0.35); s.sw += dt * (0.7 + wf * 3);
  if (storm && Math.random() < dt * 0.45) { s.fl = 1; s.lx = 8 + Math.random() * 110; s.ly = 42 + Math.random() * 16; }
  s.fl = Math.max(0, s.fl - dt * 4.5);
  s.sa = clamp(s.sa + dt * (o.wx === 'snow' ? 0.04 : o.wx === 'rain' || storm ? -0.08 : -0.015), 0, 1);
  var el = s.el;
  return {
    t: t, dt: dt, s: s, el: el, sky: skyAt(el), sunA: clamp((el + 0.12) / 0.15, 0, 1), bx: Math.round(s.bx), by: Math.round(s.by),
    dayF: clamp(el / 0.5, 0, 1), nightF: clamp(-el / 0.25, 0, 1), duskF: clamp(1 - Math.abs(el - 0.12) / 0.2, 0, 1),
    wind: s.wind, wf: wf, dr: s.dr, sw: s.sw, fl: s.fl, wx: o.wx, rain: o.wx === 'rain' || storm, snow: o.wx === 'snow', storm: storm,
    cloudy: o.wx !== 'clear', lights: o.lights, haze: o.haze, future: o.future, sa: s.sa
  };
}
/* daylight tint for ground colours */
function wTone(k, col) {
  var d = clamp((k.el + 0.25) / 0.6, 0, 1), c1 = mix(col, '#2a3a78', (1 - d) * 0.45);
  c1 = scl(c1, 0.6 + 0.4 * d);
  if (k.duskF > 0.2) c1 = mix(c1, '#ff9a60', k.duskF * 0.14);
  if (k.cloudy) c1 = mix(c1, '#7a8498', k.storm ? 0.25 : 0.12);
  return c1;
}
function skyFill(k, y0, y1, bands, tint) {
  var sky = k.sky, n = bands || 8, h = y1 - y0, b;
  for (b = 0; b < n; b++) {
    var tt = (b + 0.5) / n, col = tt < 0.5 ? mixLab(sky[0], sky[1], tt * 2) : mixLab(sky[1], sky[2], (tt - 0.5) * 2);
    if (k.cloudy) col = mix(col, k.storm ? '#59627e' : '#8090b0', clamp(k.el / 0.5, 0, 1) * (k.storm ? 0.75 : 0.5));
    if (tint) col = tint(col, tt);
    if (k.fl > 0) col = mix(col, '#e8ecff', k.fl * 0.55);
    rect(0, y0 + Math.round(b * h / n), W, Math.round((b + 1) * h / n) - Math.round(b * h / n), col);
  }
}
function wStars(k, y0, y1, n, seed, dim) {
  var a = clamp((0.08 - k.el) * 3, 0, 1) * (dim === undefined ? 1 : dim), i;
  a *= k.storm ? 0.1 : k.rain ? 0.2 : k.snow ? 0.25 : k.cloudy ? 0.45 : 1;
  if (a < 0.03) return;
  var r = rng(seed);
  for (i = 0; i < n; i++) { var sx = Math.floor(r() * W), sy = y0 + Math.floor(r() * (y1 - y0)), ph = r(), br = 0.5 + r() * 0.5; px(sx, sy, br > 0.85 ? '#ffffff' : '#c8d0ff', a * br * (0.65 + 0.35 * Math.sin(k.t * 0.8 + ph * 9))); }
}
function wBody(k, hy) {
  var el = k.el, bx = k.bx, by = hy ? Math.min(k.by, hy - 3) : k.by, sunA = k.sunA, br = 1 + 0.08 * Math.sin(k.t * TAU / 6);
  if (sunA > 0.02) { disc(bx, by, 8, P.sun, 0.12 * sunA * br); disc(bx, by, 6, P.sun, 0.22 * sunA * br); disc(bx, by, 4, el < 0.3 ? '#ffb040' : P.sun, sunA); px(bx - 1, by - 1, '#fff6c0', sunA); }
  if (sunA < 0.98) moonDisc(bx - 4, by - 4, 9, 0.38, P.moon, '#2a3a6a', 1 - sunA);
}
function wClouds(k, yo, nOver) {
  var n = nOver !== undefined ? nOver : (k.storm ? 5 : k.rain ? 4 : k.snow ? 3 : k.cloudy ? 3 : 1), i, span = W + 50;
  var cc = mix(mix(P.cloud, '#ffb08a', k.duskF * 0.5), '#4a5aa0', k.nightF * 0.75), cs = mix(mix(P.shade, '#d070a0', k.duskF * 0.4), '#2f3a78', k.nightF * 0.6);
  if (k.cloudy) { cc = mix(cc, P.shade, k.storm ? 0.65 : 0.35); cs = mix(cs, '#4a5a88', 0.4); }
  for (i = 0; i < n; i++) {
    var cl = CLOUDS[i], cx = ((cl.x0 + Math.floor(k.dr * cl.sp)) % span + span) % span - 25;
    sprite(CL[cl.k], { '#': cc, s: cs }, cx, cl.y + (yo || 0));
  }
}
function wPrecip(k, ya, yb, cb) {
  var s = k.s, dt = k.dt, t = k.t, i;
  if (!(k.rain || k.snow)) { s.p.length = 0; return; }
  var sl = k.rain ? 0.1 + k.wf * 0.8 : k.wf * 1.4;
  s.acc += dt * (k.rain ? (k.storm ? 320 : 230) : 30);
  while (s.acc >= 1) { s.acc -= 1; s.p.push({ x: Math.random() * (W + sl * 70) - sl * 70, y: -2, v: k.rain ? 80 + Math.random() * 30 : 9 + Math.random() * 9, ph: Math.random() * 6, yl: ya + Math.random() * (yb - ya) }); }
  for (i = s.p.length - 1; i >= 0; i--) {
    var q = s.p[i]; q.y += q.v * dt; q.x += q.v * sl * dt;
    if (q.y > q.yl) { if (cb) cb(q.x, q.yl); s.p.splice(i, 1); continue; }
    if (k.rain) { px(q.x, q.y, '#ffffff', 0.9); px(q.x - sl, q.y - 1, '#cfe6ff', 0.8); px(q.x - sl * 2, q.y - 2, P.rain, 0.6); }
    else px(q.x + Math.sin(t * 2 + q.ph) * 1.5, q.y, '#ffffff');
  }
  if (s.p.length > 520) s.p.splice(0, s.p.length - 520);
}
function wHaze(k, yc, half, col, mx) {
  if (k.haze < 0.04) return;
  var c0 = col || mix(mix('#e8d8b8', '#e0905a', k.duskF * 0.8), '#6a5a98', k.nightF), dens = k.haze * (mx || 0.7), x, y, h;
  for (y = Math.max(0, yc - half); y < Math.min(H, yc + half); y++) { h = 1 - Math.abs(y - yc) / half; for (x = 0; x < W; x++) if (bayer(x + (k.dr * 0.3 | 0), y) < dens * h) px(x, y, c0, 0.5); }
}
/* right band x96-127: weather 3 h ahead */
function wFuture() {}
function mirror(k, yh, y0, wob, tint, amt, comp) {
  var y, x, d, sy, off, i;
  for (y = y0; y < H; y++) {
    d = y - y0; sy = Math.floor(yh - 1 - d * (comp || 0.85)); if (sy < 0) break;
    off = Math.round(Math.sin(d * 0.9 + k.t * 1.6) * wob * (0.4 + d * 0.06));
    for (x = 0; x < W; x++) {
      i = (sy * W + clamp(x + off, 0, W - 1)) * 3;
      px(x, y, mix([fb[i], fb[i + 1], fb[i + 2]], tint, amt + d * 0.004));
    }
  }
}
function pine(cx, by, h, col, hi, sway, snow) {
  var top = by - h, tl = h < 12 ? 3 : 4, j, tier, jt, hw, off;
  for (j = 0; j < h; j++) {
    tier = (j / tl) | 0; jt = j % tl;
    hw = j === 0 ? 0 : Math.round(0.5 + tier * 0.95 + jt * 0.5);
    off = Math.round(sway * (1 - j / h) * (1 - j / h));
    hl(cx - hw + off, top + j, hw * 2 + 1, col);
    if (hi) px(cx - hw + off, top + j, hi);
    if (snow && jt === 0 && j > 0) hl(cx - hw + off, top + j, hw * 2 + 1, snow);
  }
  vl(cx, by - 1, 1, '#4a3a2a');
}
function peaksH(L, x) { var m = 0, b = 0, i, a; for (i = 0; i < L.length; i++) { a = L[i][1] - Math.abs(x - L[i][0]) * L[i][2]; if (a > m) { m = a; b = i; } } return [m, b]; }
function smoke(k, x0, y0, col) {
  var s = k.s, i, q;
  s.smt += k.dt; if (s.smt > 0.3) { s.smt = 0; for (i = 0; i < 1; i++) s.sm.push({ x: x0, y: y0, a: 0, id: x0 }); }
  for (i = s.sm.length - 1; i >= 0; i--) {
    q = s.sm[i]; if (q.id !== x0) continue;
    q.a += k.dt; q.y -= (4.4 - k.wf * 2.2) * k.dt; q.x += k.wind * 0.5 * (1 - Math.exp(-q.a * 1.2)) * k.dt;
    if (q.a > 4.4) { s.sm.splice(i, 1); continue; }
    var al = 0.6 * (1 - q.a / 4.4);
    if (q.a > 1.6) rect(Math.round(q.x), Math.round(q.y), 2, 2, col, al); else px(q.x, q.y, col, al);
  }
}
function gullSprite(x, y, up) { var a = up ? [[-2, -1], [-1, 0], [0, 0], [1, 0], [2, -1]] : [[-2, 1], [-1, 0], [0, 0], [1, 0], [2, 1]]; a.forEach(function (p) { px(x + p[0], y + p[1], '#f4f6fa'); }); px(x + 1, y + 1, '#c8ced8'); }
function ripples(k, rx, ry, col) {
  var s = k.s, i, q, a;
  for (i = s.rp.length - 1; i >= 0; i--) {
    q = s.rp[i]; q.a += k.dt; if (q.a > 0.9) { s.rp.splice(i, 1); continue; }
    var r = q.a * 7, al = 0.8 * (1 - q.a / 0.9);
    for (a = 0; a < TAU; a += 0.32) px(q.x + Math.cos(a) * r * rx, q.y + Math.sin(a) * r * ry, col, al);
  }
}

/* 1 skyline: the original town; adapter onto the shared contract */
worlds.skyline = {
  name: 'Skyline', how: 'Wind slants the rain and bends chimney smoke; windows glow when lights are on',
  draw: function (c, o) { drawWorld(c, { tod: o.tod, wx: o.wx === 'storm' ? 'rain' : o.wx, storm: o.wx === 'storm', wind: o.wind, haze: o.haze, lights: o.lights, future: o.future }); }
};

/* 2 lakeside */
worlds.lakeside = {
  name: 'Lakeside', how: 'Rain rings the lake, wind ruffles the mirror, the cabin window glows',
  draw: function (c, o) {
    var k = wk(c, o), s = k.s, t = k.t, x, y, i, HY = 38;
    skyFill(k, 0, HY, 8); wStars(k, 0, 28, 40, 7); wBody(k, HY); wClouds(k, 0);
    var far = [[12, 13, 0.8], [50, 19, 0.85], [92, 15, 0.8], [124, 12, 0.9]], near = [[30, 9, 0.7], [72, 11, 0.65], [112, 8, 0.7]];
    var fc = mix(mix('#6a7aaa', '#3a4a90', k.nightF), '#9a5a8a', k.duskF * 0.45), nc = mix(mix('#2f6a62', '#1c3a5a', k.nightF), '#5a3a6a', k.duskF * 0.5);
    if (k.cloudy) { fc = mix(fc, '#5a6078', 0.3); nc = mix(nc, '#3a4a58', 0.25); }
    for (x = 0; x < W; x++) {
      var f = peaksH(far, x), h = Math.floor(f[0] + hsh(x) * 1.3), pk = far[f[1]];
      if (h > 0) for (y = HY - h; y < HY; y++) {
        var lit = (x - pk[0]) * (k.bx - pk[0]) >= 0, cap = (h > 11 && y < HY - h + 2 + (k.snow ? 3 : 0)) || (k.sa > 0.3 && h > 8 && y < HY - h + 2);
        px(x, y, cap ? mix('#f4f8ff', fc, k.nightF * 0.6) : (lit ? mix(fc, '#ffffff', 0.14 * k.dayF) : scl(fc, 0.82)));
      }
      f = peaksH(near, x); h = Math.floor(f[0] + hsh(x + 9) * 1.2); pk = near[f[1]];
      if (h > 0) for (y = HY - h; y < HY; y++) px(x, y, ((x - pk[0]) * (k.bx - pk[0]) >= 0) ? mix(nc, '#ffffff', 0.08 * k.dayF) : scl(nc, 0.8));
    }
    /* far shore treeline + cabin */
    var tl = mix(nc, '#000000', 0.25);
    for (x = 0; x < W; x++) { var ht = 2 + (hsh(x * 3) > 0.55 ? 1 : 0) + (hsh(x * 7) > 0.8 ? 1 : 0); vl(x, HY - ht, ht, tl); }
    rect(74, HY - 5, 8, 4, wTone(k, '#7a4a30')); for (i = 0; i < 4; i += 2) hl(74, HY - 5 + i, 8, scl(wTone(k, '#7a4a30'), 0.8));
    for (i = 0; i < 4; i++) hl(77 - i, HY - 9 + i, 2 * i + 3, wTone(k, '#4a3040'));
    px(80, HY - 9, '#2a2030'); px(80, HY - 8, '#2a2030');
    rect(75, HY - 4, 2, 2, k.lights ? P.glow : '#2a3a5a'); rect(79, HY - 4, 2, 3, '#2a1a1a');
    if (k.lights) { halo(76, HY - 3, 4, '#ff9a30', 0.35); px(79, HY - 3, '#ffc860'); }
    /* dawn mist drifting over the far shore */
    var md = clamp(0.12 + k.duskF * 0.55 + (k.el < 0.3 ? 0.15 : 0) + k.haze * 0.6, 0, 0.8);
    for (y = HY - 6; y < HY + 3; y++) for (x = 0; x < W; x++) if (bayer(x - ((k.dr * 0.4) | 0), y) < md * (1 - Math.abs(y - (HY - 1)) / 5)) px(x, y, mix('#d8e0f0', k.sky[2], 0.3), 0.5);
    /* lake = mirrored sky, ruffled by wind */
    for (y = HY; y < H; y++) hl(0, y, W, mix(mix(k.sky[2], '#1a4a7a', 0.6), '#0a1a40', k.nightF * 0.5));
    mirror(k, HY, HY, 0.5 + k.wf * 2.4, mix(k.sky[1], '#2a5a90', 0.5), 0.4, 0.6);
    if (k.sunA < 0.9) for (y = HY + 3; y < 60; y += 2) { var mw = 2 + (y - HY) * 0.08; hl(Math.round(k.bx - mw / 2 + Math.sin(t * 2 + y) * (0.6 + k.wf * 2)), y, Math.round(mw), '#e8ecff', (1 - k.sunA) * 0.5 * (1 - (y - HY) / 24)); }
    for (y = HY + 1; y < H; y += 2) for (x = 0; x < W; x++) if (hsh(x * 3.1 + y * 17 + Math.floor(t * (1 + k.wf * 3))) > 0.93 - k.wf * 0.1) px(x, y, '#e8f4ff', 0.28 + 0.2 * k.dayF);
    ripples(k, 1, 0.4, '#e0f0ff');
    /* foreground pines */
    var pc = mix('#10403a', '#06141c', k.nightF), sw = Math.sin(k.sw) * k.wf * 2.4;
    pine(119, 63, 26, wTone(k, '#144a3a'), null, sw, k.sa > 0.3 ? '#e8f0ff' : null);
    pine(126, 63, 20, pc, null, sw * 0.8, k.sa > 0.3 ? '#e8f0ff' : null);
    wHaze(k, HY - 1, 8, null, 0.5);
    wPrecip(k, HY + 3, 62, function (px_, py_) { if (s.rp.length < 36) s.rp.push({ x: px_, y: py_, a: 0 }); });
    wFuture(k, HY + 2);
  }
};

/* 3 coast */
worlds.coast = {
  name: 'Coast', how: 'Wind builds the waves; the lighthouse beam sweeps at night; gulls by day',
  draw: function (c, o) {
    var k = wk(c, o), t = k.t, x, y, i, HY = 33;
    skyFill(k, 0, HY, 8); wStars(k, 0, 28, 40, 3); wBody(k, HY); wClouds(k, -2);
    var hz = mix(k.sky[2], '#2a7ab0', 0.4), deep = mix(mix('#0a3a78', '#2a2a68', k.duskF * 0.6), '#0a1440', k.nightF);
    if (k.cloudy) deep = mix(deep, '#2a4458', k.storm ? 0.5 : 0.25);
    function oc(yy) { return mix(hz, deep, Math.pow(clamp((yy - HY) / (H - HY), 0, 1), 0.6)); }
    for (y = HY; y < H; y++) hl(0, y, W, oc(y));
    /* sun / moon glitter on the water */
    var up = k.sunA > 0.5 ? k.sunA : (1 - k.sunA) * 0.8, bcol = k.sunA > 0.5 ? '#ffe0a0' : '#d8e4ff';
    for (y = HY + 1; y < HY + 17; y++) for (var dx = -3; dx <= 3; dx++) if (hsh(y * 13 + dx * 7 + Math.floor(t * 5 + dx)) > 0.5) px(Math.round(k.bx + Math.sin(y * 0.9 + t * 2.5) * 1.5 + dx * (0.8 + (y - HY) * 0.1)), y, bcol, 0.6 * up * (1 - (y - HY) / 17));
    /* 3 wave rows, height follows wind */
    var A = 0.5 + k.wf * 2.2, sp = 0.7 + k.wf * 2.2;
    for (i = 0; i < 3; i++) {
      var yb = 37 + i * 6 + (i === 2 ? 1 : 0);
      for (x = 0; x < W; x++) {
        var yy = Math.round(yb + A * (0.4 + i * 0.3) * Math.sin(x * (0.17 + 0.03 * i) + t * sp * (1 + i * 0.4) + i * 1.9));
        px(x, yy, mix(mix(oc(yy), '#ffffff', 0.3 + 0.5 * k.wf), '#6a80c0', k.nightF * 0.55));
        px(x, yy + 1, mix(oc(yy + 1), '#ffffff', 0.12 + 0.12 * k.wf)); px(x, yy + 2, scl(oc(yy + 2), 0.82));
      }
    }
    /* headland + lighthouse */
    var rk = wTone(k, '#6a5a60');
    for (x = 68; x < 98; x++) { var ry = Math.round(51 - 6 * Math.exp(-Math.pow((x - 83) / 8, 2))); vl(x, ry, 60 - ry, (x + ry) % 5 === 0 ? scl(rk, 0.8) : rk); }
    var LX = 83, LY = 21, wl = wTone(k, '#e8ecf4');
    for (y = 25; y < 47; y++) { var hw = 2 + Math.floor((y - 25) * 0.1), red = (y >= 30 && y <= 32) || (y >= 38 && y <= 40); hl(LX - hw, y, hw * 2 + 1, red ? wTone(k, '#d84a3a') : wl); px(LX + hw, y, scl(red ? wTone(k, '#d84a3a') : wl, 0.72)); }
    hl(LX - 4, 24, 9, '#3a3a48'); rect(LX - 2, 20, 5, 4, k.lights ? '#ffe9a0' : '#6a7a90');
    for (i = 0; i < 3; i++) hl(LX - 2 - i, 17 + i, 5 + 2 * i, wTone(k, '#c03a2a')); px(LX, 16, '#c03a2a'); px(LX, 41, '#2a2a38'); px(LX, 42, '#2a2a38');
    if (k.lights) {
      var bA = clamp((0.25 - k.el) * 4, 0, 1), th = t * TAU / 6, cv = Math.cos(th), dir = cv >= 0 ? 1 : -1, len = Math.abs(cv) * 66 + 4;
      halo(LX, LY, 4, '#ffe9a0', 0.5 * bA + 0.15);
      for (var d = 1; d < len; d++) { var hh = 0.6 + d * 0.07; for (var j = -Math.ceil(hh); j <= Math.ceil(hh); j++) addpx(LX + dir * d, LY + 1 + Math.round(d * 0.03) + j, '#fff0b0', 0.4 * bA * (1 - d / len) * (1 - Math.abs(j) / (hh + 0.6))); }
      if (Math.abs(cv) < 0.2) halo(LX, LY, 6, '#fff4c0', 0.8 * bA * (1 - Math.abs(cv) / 0.2));
    }
    /* dunes + beach */
    var sand = wTone(k, '#e8c890'), sandD = scl(sand, 0.8);
    for (x = 0; x < W; x++) {
      var dy = Math.round(60 - 13 * Math.exp(-Math.pow((x - 14) / 20, 2)) - 6 * Math.exp(-Math.pow((x - 118) / 16, 2)) - 3 * Math.exp(-Math.pow((x - 52) / 14, 2)));
      for (y = dy; y < H; y++) px(x, y, (x * 7 + y * 3) % 11 === 0 ? sandD : (y === dy ? mix(sand, '#ffffff', 0.15) : sand));
      var fy = 59 + Math.round(Math.sin(x * 0.3 + t * 1.2) * 0.8); if (fy < dy + 3) fy = dy;
      if (dy > 55) px(x, fy, mix('#dff0ff', sand, 0.3), 0.7);
      if ((x === 4 || x === 10 || x === 17 || x === 23 || x === 112 || x === 118 || x === 124) && dy < 58) {
        var ln = Math.round(k.wf * 3 + Math.sin(k.sw + x) * k.wf * 1.2), gc = wTone(k, '#6a9a4a');
        px(x, dy - 1, gc); px(x + Math.round(ln * 0.5), dy - 2, gc); px(x + ln, dy - 3, gc);
      }
    }
    if (k.sunA > 0.4 && !k.rain && !k.snow) for (i = 0; i < 4; i++) {
      var gx = ((t * (5 + k.wind * 0.5) * (0.8 + i * 0.15) + i * 41) % 170) - 20, gy = 24 + i * 2.2 + Math.sin(t * 1 + i) * 1.5;
      gullSprite(Math.round(gx), Math.round(gy), Math.floor(t * 3 + i) % 2 === 0);
    }
    wHaze(k, HY, 8, null, 0.8);
    wPrecip(k, 36, 58);
    wFuture(k, HY + 8);
  }
};

/* 4 forest */
worlds.forest = {
  name: 'Forest', how: 'Chimney smoke leans with the wind; fireflies drift on warm, clear nights',
  draw: function (c, o) {
    var k = wk(c, o), s = k.s, t = k.t, x, y, i, HY = 46;
    skyFill(k, 0, HY, 8); wStars(k, 0, 34, 40, 11); wBody(k, HY); wClouds(k, -2);
    var fh = mix(mix('#4a6a8a', '#1e2e56', k.nightF), '#7a5a7a', k.duskF * 0.4);
    for (x = 0; x < W; x++) { var h = Math.round(5 + 3 * Math.sin(x * 0.06 + 1) + 2 * Math.sin(x * 0.17)); vl(x, 44 - h, h + 6, fh); }
    var sn = k.sa > 0.25 ? '#e8f0ff' : null;
    var backC = mix(wTone(k, '#2a6a52'), k.sky[2], 0.18), midC = wTone(k, '#1a5238'), frontC = wTone(k, '#0e3a2a');
    for (x = 0; x < W + 5; x += 5) pine(x + Math.floor(hsh(x) * 3), 51, 12 + Math.floor(hsh(x * 2) * 6), backC, null, Math.sin(k.sw + x) * k.wf * 1.2, sn);
    wHaze(k, 48, 7, null, 0.9);
    for (x = 3; x < W + 8; x += 9) pine(x + Math.floor(hsh(x + 4) * 3), 56, 19 + Math.floor(hsh(x * 3) * 7), midC, null, Math.sin(k.sw + x * 0.7) * (0.3 + k.wf * 1.8), sn);
    rect(0, 56, W, 8, wTone(k, '#2a6232'));
    for (x = 0; x < W; x++) for (y = 56; y < H; y++) if (hsh(x * 3 + y * 11) > 0.82) px(x, y, wTone(k, '#4a8a42'));
    if (k.sa > 0.25) for (x = 0; x < W; x++) for (y = 56; y < H; y++) if (hsh(x + y * 5) < k.sa * 0.9) px(x, y, '#dfe8f8', 0.8);
    /* cabin */
    var wall = wTone(k, '#7a4a2c'), roof = wTone(k, '#3e2a3a');
    for (y = 53; y < 59; y++) hl(68, y, 12, y % 2 ? scl(wall, 0.82) : wall);
    for (i = 0; i < 6; i++) hl(73 - i, 47 + i, 2 * i + 3, roof);
    if (sn) for (i = 0; i < 6; i++) { px(73 - i, 47 + i, sn); px(75 + i, 47 + i, sn); }
    rect(77, 44, 2, 5, '#4a3a42'); px(77, 44, '#6a5a62');
    rect(70, 54, 2, 2, k.lights ? P.glow : '#1e2e4a'); rect(76, 54, 2, 2, k.lights ? P.glow : '#1e2e4a'); rect(73, 55, 2, 4, '#2a1a14');
    if (k.lights) { halo(71, 55, 4, '#ff9a30', 0.35); halo(77, 55, 4, '#ff9a30', 0.35); for (x = 66; x < 82; x++) for (y = 59; y < 62; y++) addpx(x, y, '#ffa040', 0.12 * (1 - (y - 59) / 3)); }
    smoke(k, 78, 43, mix('#e0e4ee', '#6a7090', k.nightF));
    /* fireflies on clear warm nights */
    var fa = clamp(k.nightF * 1.5 + k.duskF * 0.8, 0, 1) * (k.wx === 'clear' ? 1 : 0) * (1 - k.wf * 0.9);
    if (fa > 0.05) for (i = 0; i < 16; i++) {
      var fx = 10 + i * 7.3 + 8 * Math.sin(t * 0.35 + i * 1.7), fy = 42 + 12 * Math.sin(t * 0.27 + i * 2.3) + (i % 3) * 3, bl = Math.pow(Math.max(0, Math.sin(t * 1.7 + i * 2.1)), 3) * fa;
      px(fx, fy, '#e8ff70', bl); halo(Math.round(fx), Math.round(fy), 2, '#b0ff50', 0.3 * bl);
    }
    /* big foreground pines */
    var sw = Math.sin(k.sw) * k.wf * 2.6;
    pine(7, 63, 31, frontC, null, sw, sn); pine(23, 63, 25, frontC, null, sw * 0.9, sn); pine(113, 63, 33, frontC, null, sw, sn); pine(123, 63, 26, frontC, null, sw * 0.8, sn);
    wPrecip(k, 54, 62);
    wFuture(k, HY + 2);
  }
};

/* 5 desert */
worlds.desert = {
  name: 'Desert', how: 'Heat shimmer by day, milky way by night; wind rolls the tumbleweed',
  draw: function (c, o) {
    var k = wk(c, o), s = k.s, t = k.t, x, y, i, HY = 46;
    skyFill(k, 0, HY, 8, function (col, tt) { return mix(col, '#ff9a50', k.duskF * 0.35 * tt + k.dayF * 0.06 * tt); });
    wStars(k, 0, 44, 120, 13);
    var sa = clamp((0.0 - k.el) * 3, 0, 1) * (k.cloudy ? 0.2 : 1);
    if (sa > 0.04) for (y = 0; y < 46; y++) for (x = 0; x < W; x++) {
      var dd = (y - (52 - 0.45 * x)) * 0.84, dens = Math.exp(-dd * dd / 60), nn = wfbm(x * 0.13, y * 0.13);
      if (dens > 0.05 && bayer(x, y) < dens * (0.25 + nn * 1.0)) px(x, y, mix('#7a62b8', '#e0d8ff', nn), sa * 0.55);
    }
    wBody(k, HY); wClouds(k, -2);
    function mesa(x0, x1, top, base, cols, far) {
      for (var yy = top; yy < base; yy++) {
        var d = yy - top, ex = d > 3 ? Math.floor((d - 3) * 0.45) : 0, xa = x0 - ex, xb = x1 + ex, xx;
        for (xx = xa; xx <= xb; xx++) {
          var cc = d === 0 ? cols[0] : cols[1 + Math.floor(d / 2) % (cols.length - 1)];
          if (xx - xa > (xb - xa) * 0.72) cc = scl(cc, 0.76);
          px(xx, yy, far ? mix(wTone(k, cc), k.sky[2], 0.4) : wTone(k, cc));
        }
      }
    }
    var cols = ['#e0905a', '#c8603a', '#b04e34', '#d07045', '#a04030'];
    mesa(6, 26, 33, 47, cols, true); mesa(36, 48, 37, 47, cols, true); mesa(110, 122, 31, 47, cols, true);
    mesa(70, 84, 27, 49, cols, false); mesa(52, 58, 36, 49, cols, false);
    if (k.sa > 0.25) { hl(70, 27, 15, '#eef4ff'); hl(6, 33, 21, '#eef4ff', 0.8); }
    for (y = 46; y < H; y++) { var tt = (y - 46) / 17; for (x = 0; x < W; x++) px(x, y, (x * 5 + y * 9) % 13 === 0 ? wTone(k, '#b8844a') : wTone(k, mix('#f0c888', '#d4a060', tt))); }
    if (k.sa > 0.25) for (y = 46; y < H; y++) for (x = 0; x < W; x++) if (hsh(x + y * 3) < k.sa * 0.7) px(x, y, '#e8f0ff', 0.8);
    /* heat shimmer on the horizon */
    var hotT = k.dayF * (k.wx === 'clear' ? 1 : 0) * (1 - k.haze * 0.3); s.hot += (hotT - s.hot) * (1 - Math.exp(-k.dt * 1.5));
    if (s.hot > 0.05) for (y = 37; y < 53; y++) {
      var amp = s.hot * 1.7 * Math.max(0, 1 - Math.abs(y - 46) / 8), sh = Math.round(Math.sin(y * 1.1 + t * 3.5) * amp), row, q;
      if (sh) { row = []; for (x = 0; x < W; x++) row.push(getpx(x, y)); for (x = 0; x < W; x++) { q = row[clamp(x - sh, 0, W - 1)]; px(x, y, q); } }
      if (y > 43 && y < 49) for (x = 0; x < W; x++) if (bayer(x + Math.floor(t * 6), y) < s.hot * 0.12) px(x, y, '#fff0c8', 0.25);
    }
    /* saguaros */
    function cactus(cx, by, h, la, ra) {
      var g = wTone(k, '#3a8a4a'), gl = wTone(k, '#5aaa5a'), gd = wTone(k, '#1f5a35');
      rect(cx, by - h, 2, h, g); vl(cx, by - h, h, gl); vl(cx + 1, by - h + 2, h - 2, gd); px(cx, by - h - 1, g); px(cx + 1, by - h - 1, g);
      if (la) { hl(cx - 3, by - la, 3, g); vl(cx - 3, by - la - 4, 5, g); px(cx - 3, by - la - 5, gl); }
      if (ra) { hl(cx + 2, by - ra, 3, g); vl(cx + 4, by - ra - 3, 4, g); px(cx + 4, by - ra - 4, gl); }
      if (k.sa > 0.25) { px(cx, by - h - 1, '#eef4ff'); px(cx + 1, by - h - 1, '#eef4ff'); }
    }
    cactus(28, 62, 19, 11, 8); cactus(112, 60, 15, 0, 7); cactus(50, 57, 11, 6, 0);
    /* adobe + string lights */
    var ad = wTone(k, '#c89870');
    rect(88, 51, 14, 7, ad); hl(87, 50, 16, scl(ad, 0.8)); for (i = 0; i < 3; i++) px(89 + i * 5, 49, '#7a5a40');
    rect(91, 53, 3, 3, k.lights ? P.glow : '#2a3a5a'); rect(97, 54, 3, 4, k.lights ? '#ffb040' : '#4a3a30'); vl(107, 47, 11, '#4a3a2a');
    if (k.lights) {
      halo(92, 54, 5, '#ff9a30', 0.4); halo(98, 56, 4, '#ff9a30', 0.3);
      for (i = 0; i < 4; i++) { var bx2 = 103 + i, by2 = 50 - Math.round(Math.sin(i / 3 * Math.PI) * -1.5) - i * 0.6; px(bx2, by2, '#ffe090'); halo(bx2, Math.round(by2), 2, '#ffc860', 0.5); }
    }
    /* tumbleweed, speed follows wind */
    s.tw += k.dt * (2 + k.wind * 1.6); var twx = (s.tw % 170) - 20, twy = 58 - Math.abs(Math.sin(s.tw * 0.3)) * (1 + k.wf * 3);
    if (twx > 60 && twx < 64) twx = 66;
    ring(Math.round(twx), Math.round(twy), 2, wTone(k, '#a07a46')); px(twx, twy, wTone(k, '#7a5a30')); px(twx - 1, twy - 1, wTone(k, '#7a5a30'));
    wHaze(k, 46, 9, mix('#e8c080', '#8a6a98', k.nightF), 1.0);
    wPrecip(k, 48, 62);
    wFuture(k, HY);
  }
};

/* 6 snowvillage */
var VILL = [
  { x: 3, w: 15, wh: 8, rh: 6, ch: 11, wc: '#8a4a3a' }, { x: 21, w: 14, wh: 10, rh: 6, ch: 0, wc: '#5a6a8a' }, { x: 40, w: 17, wh: 8, rh: 7, ch: 4, wc: '#a07a3a' },
  { x: 68, w: 15, wh: 9, rh: 6, ch: 10, wc: '#6a8a6a' }, { x: 87, w: 14, wh: 8, rh: 6, ch: 0, wc: '#8a5a7a' }, { x: 106, w: 16, wh: 10, rh: 7, ch: 5, wc: '#7a6a4a' }
];
worlds.snowvillage = {
  name: 'Snow village', how: 'Snow piles up on the roofs; windows glow and chimney puffs lean downwind',
  draw: function (c, o) {
    var k = wk(c, o), s = k.s, t = k.t, x, y, i, GY = 53, acc = Math.max(0.2, k.sa);
    skyFill(k, 0, GY, 8); wStars(k, 0, 36, 44, 17); wBody(k, 46); wClouds(k, 0);
    var h1 = wTone(k, '#aab8d8'), h2 = wTone(k, '#cdd8ee'), snowC = wTone(k, '#eef3ff');
    for (x = 0; x < W; x++) { var a = Math.round(40 + 3 * Math.sin(x * 0.07) + 2 * Math.sin(x * 0.19 + 1)); vl(x, a, GY - a, h1); var b2 = Math.round(46 + 2.5 * Math.sin(x * 0.05 + 2) + Math.sin(x * 0.2)); vl(x, b2, GY - b2, h2); }
    var sn = k.sw * 0, tc = wTone(k, '#2a5a48');
    pine(36, 54, 13, tc, null, Math.sin(k.sw) * k.wf * 1.5, '#eef3ff'); pine(65, 54, 11, tc, null, Math.sin(k.sw + 1) * k.wf * 1.5, '#eef3ff'); pine(84, 54, 15, tc, null, Math.sin(k.sw + 2) * k.wf * 1.5, '#eef3ff'); pine(124, 54, 13, tc, null, Math.sin(k.sw + 3) * k.wf * 1.5, '#eef3ff');
    rect(0, GY, W, H - GY, snowC);
    for (x = 0; x < W; x++) for (y = GY; y < H; y++) if (bayer(x, y) < 0.18 && y - GY > 2) px(x, y, scl(snowC, 0.9));
    for (x = 0; x < W; x++) if (k.nightF > 0.3 && hsh(x * 9 + Math.floor(t * 2) * 3.1) > 0.97) px(x, GY + 2 + Math.floor(hsh(x) * 8), '#ffffff');
    var roofC = wTone(k, '#3e3a5c'), puffs = [];
    VILL.forEach(function (hs, hi) {
      var wy = GY - hs.wh, apx = hs.x + (hs.w >> 1), apy = wy - hs.rh, wc = wTone(k, hs.wc), j, xx;
      rect(hs.x, wy, hs.w, hs.wh, wc); hl(hs.x, wy, hs.w, scl(wc, 0.8));
      var half = (hs.w >> 1) + 1, slope = hs.rh / half;
      for (xx = apx - half; xx <= apx + half; xx++) {
        var ys = apy + Math.abs(xx - apx) * slope, yi = Math.round(ys);
        vl(xx, yi, wy - yi + 1, roofC);
        var ph = Math.round(acc * 3), j2;
        for (j2 = 0; j2 < ph + 1; j2++) px(xx, yi - j2 + (j2 === 0 ? 0 : 0), '#f4f8ff');
        px(xx, yi + 1, '#dce6f8');
      }
      if (hs.ch) { var cx = hs.x + hs.ch - 3; rect(cx, apy + 2 - 3, 2, 5, '#5a4040'); hl(cx, apy - 1, 2, '#f4f8ff'); puffs.push([cx + 1, apy - 2]); }
      var wl = k.lights ? P.glow : wTone(k, '#4a6a9a');
      for (j = 0; j < 2; j++) { var wx2 = hs.x + 2 + j * Math.floor((hs.w - 6) / 1); if (hs.w < 15 && j) wx2 = hs.x + hs.w - 4; rect(wx2, wy + 2, 2, 2, wl); if (k.lights) halo(wx2 + 1, wy + 3, 4, '#ff9a30', 0.3); }
      rect(hs.x + (hs.w >> 1), wy + hs.wh - 3, 2, 3, k.lights ? '#c88a40' : '#4a3030');
      if (k.lights) for (xx = hs.x; xx < hs.x + hs.w; xx++) for (j = 0; j < 3; j++) addpx(xx, GY + j, '#ff9a30', 0.14 * (1 - j / 3));
    });
    puffs.forEach(function (p, pi) {
      for (i = 0; i < 4; i++) { var ph2 = (t * 0.5 + pi * 0.37 + i * 0.25) % 1; px(p[0] + k.wf * 14 * ph2 + Math.sin(t + pi + i) * 0.6, p[1] - ph2 * 9, '#dfe6f2', 0.6 * (1 - ph2)); }
    });
    wHaze(k, 49, 7, null, 0.8);
    wPrecip(k, 54, 62);
    wFuture(k, GY - 2);
  }
};

/* 7 harbor */
worlds.harbor = {
  name: 'Harbor', how: 'Rain dimples the water; the bridge light string reflects at night',
  draw: function (c, o) {
    var k = wk(c, o), s = k.s, t = k.t, x, y, i, HY = 44;
    skyFill(k, 0, HY, 8); wStars(k, 0, 30, 40, 23); wBody(k, HY); wClouds(k, 0);
    var hc = wTone(k, '#4a5a8a');
    for (x = 0; x < W; x++) { var h = Math.round(5 + 2.5 * Math.sin(x * 0.07 + 1) + 1.5 * Math.sin(x * 0.2)); vl(x, 42 - h, h + 3, hc); }
    for (x = 104; x < 118; x += 5) { vl(x, 30, 12, '#3a4058'); hl(x - 3, 31, 9, '#3a4058'); vl(x + 5, 31, 4, '#3a4058'); }
    if (k.lights) for (i = 0; i < 22; i++) px(4 + hsh(i * 3) * 120, 39 + hsh(i * 7) * 3, '#ffc860');
    var steel = wTone(k, '#e0502a'), steelD = scl(steel, 0.7);
    var TX = [24, 88], TT = 24, DK = 40;
    /* main cable + side cables */
    function cab(x) { return x < 24 ? TT + (24 - x) * 0.58 : x > 88 ? TT + (x - 88) * 0.36 : 37 - 13 * Math.pow((x - 56) / 32, 2); }
    for (x = 0; x < W; x++) { var cy = Math.round(cab(x)); px(x, cy, steel); if (x % 4 === 0 && cy < DK - 1) vl(x, cy + 1, DK - cy - 1, steelD, 0.8); }
    hl(0, DK, W, steel); hl(0, DK + 1, W, steelD);
    TX.forEach(function (tx) { rect(tx - 2, TT - 1, 2, 22, steel); rect(tx + 1, TT - 1, 2, 22, steelD); hl(tx - 2, TT + 4, 5, steel); hl(tx - 2, TT + 11, 5, steel); hl(tx - 2, TT - 1, 5, steel); });
    if (k.lights) {
      for (x = 3; x < W; x += 3) { var yy = Math.round(cab(x)); px(x, yy + 1, '#ffd890'); if (x % 6 === 0) halo(x, yy + 1, 2, '#ffc860', 0.5); }
      for (x = 6; x < W; x += 8) { px(x, DK - 1, '#fff0c0'); addpx(x, DK, '#fff0c0', 0.5); }
      TX.forEach(function (tx) { var on = Math.floor(t) % 2 === 0; px(tx - 1, TT - 3, on ? '#ff3a3a' : '#7a2020'); if (on) halo(tx - 1, TT - 3, 3, '#ff3a3a', 0.6); });
    }
    /* water = reflection of everything above */
    mirror(k, HY - 1, HY, 0.6 + k.wf * 2.2, mix(k.sky[1], '#1a3a6a', 0.55), 0.38, 0.9);
    for (y = HY + 2; y < H; y += 2) for (x = 0; x < W; x++) if (hsh(x * 2.7 + y * 19 + Math.floor(t * (1 + k.wf * 3))) > 0.94 - k.wf * 0.1) px(x, y, '#e8f4ff', 0.25 + 0.15 * k.dayF);
    /* boat bobbing */
    var bob = Math.sin(t * 1.4) * (0.5 + k.wf * 0.9), by = Math.round(54 + bob), tilt = Math.round(Math.sin(t * 1.4 + 1) * (0.5 + k.wf * 1.2)), bxx = 72;
    if (k.lights) { for (i = 0; i < 6; i++) addpx(bxx + 5 + Math.round(Math.sin(t * 2 + i) * 1), by + 3 + i, '#ffc860', 0.3 * (1 - i / 6)); }
    for (i = 0; i < 9; i++) px(bxx + i, by, i === 0 || i === 8 ? scl('#e8e0d0', 0.8) : wTone(k, '#e8e0d0'));
    hl(bxx + 1, by + 1, 7, wTone(k, '#8a3a2a')); vl(bxx + 4 + tilt, by - 9, 9, wTone(k, '#6a5a4a'));
    for (i = 0; i < 7; i++) hl(bxx + 5 + tilt, by - 8 + i, Math.min(1 + i * 0.7, 5) | 0, wTone(k, '#f4f4f4')); for (i = 0; i < 4; i++) hl(bxx + 3 + tilt - i * 0, by - 7 + i * 1.6 | 0, 1, wTone(k, '#e0e8f4'));
    if (k.lights) { px(bxx + 4 + tilt, by - 10, '#ffe090'); halo(bxx + 4 + tilt, by - 10, 3, '#ffc860', 0.5); px(bxx, by - 1, '#ff3a3a'); px(bxx + 8, by - 1, '#3aff6a'); }
    var bu = Math.floor(t * 1.5) % 2 === 0;
    rect(40, 57, 2, 3, '#d84a3a'); px(40, 56, bu && k.lights ? '#ff5050' : '#a03a3a'); if (bu && k.lights) halo(40, 56, 3, '#ff5050', 0.5);
    /* dimples */
    for (i = s.rp.length - 1; i >= 0; i--) {
      var q = s.rp[i]; q.a += k.dt; if (q.a > 0.5) { s.rp.splice(i, 1); continue; }
      var al = 0.8 * (1 - q.a / 0.5); px(q.x, q.y, '#ffffff', al); if (q.a > 0.12) { px(q.x - 2, q.y, '#dff0ff', al * 0.8); px(q.x + 2, q.y, '#dff0ff', al * 0.8); } if (q.a > 0.3) { px(q.x - 3, q.y, '#dff0ff', al * 0.6); px(q.x + 3, q.y, '#dff0ff', al * 0.6); }
    }
    wHaze(k, HY - 1, 8, null, 0.9);
    wPrecip(k, HY + 3, 62, function (qx, qy) { if (s.rp.length < 50) s.rp.push({ x: Math.round(qx), y: Math.round(qy), a: 0 }); });
    wFuture(k, HY);
  }
};

/* 8 farm */
worlds.farm = {
  name: 'Farm', how: 'Wind turns the windmill and ripples the wheat; barn lights come on at dusk',
  draw: function (c, o) {
    var k = wk(c, o), s = k.s, t = k.t, x, y, i, HY = 36, sa = k.sa;
    skyFill(k, 0, HY + 2, 8); wStars(k, 0, 30, 40, 29); wBody(k, 40); wClouds(k, 0);
    var hc = mix(wTone(k, '#5a8a7a'), k.sky[2], 0.3);
    for (x = 0; x < W; x++) { var h = Math.round(4 + 2 * Math.sin(x * 0.05 + 2) + Math.sin(x * 0.14)); vl(x, 36 - h, h + 4, hc); }
    function rA(x) { return Math.round(39 + 2 * Math.sin(x * 0.05 + 0.5) + 1.2 * Math.sin(x * 0.13)); }
    function rB(x) { return Math.round(46 + 2.5 * Math.sin(x * 0.04 + 2) + 1.2 * Math.sin(x * 0.11)); }
    function rC(x) { return Math.round(54 + 1.8 * Math.sin(x * 0.06 + 4) + Math.sin(x * 0.17)); }
    function snowMix(col) { return sa > 0.05 ? mix(col, '#e8f0ff', sa * 0.85) : col; }
    var wsp = 0.8 + k.wind * 0.18, wamp = 0.35 + k.wf * 0.65;
    var wA = wTone(k, '#b8902c'), wA2 = wTone(k, '#f0d060'), gB = wTone(k, '#4a9a3a'), gB2 = wTone(k, '#3e8a34'), pC = [wTone(k, '#6a4a30'), wTone(k, '#7a5a3a'), wTone(k, '#5a3a28')];
    for (x = 0; x < W; x++) {
      for (y = rA(x); y < rB(x); y++) { var wv = (Math.sin(x * 0.35 - t * wsp + y * 0.5) * 0.5 + 0.5) * wamp; px(x, y, snowMix(mix(wA, wA2, wv * 0.9 + (hsh(x * 5 + y) > 0.85 ? -0.15 : 0)))); }
    }
    /* turbine on the far hill */
    s.tb = (s.tb || 0) + k.dt * (0.4 + k.wind * 0.1);
    vl(113, 28, 12, wTone(k, '#e8ecf4')); for (i = 0; i < 3; i++) line(113, 28, 113 + Math.cos(s.tb + i * 2.094) * 7, 28 + Math.sin(s.tb + i * 2.094) * 7, wTone(k, '#f4f6fa')); px(113, 28, '#9aa4b8');
    for (x = 0; x < W; x++) for (y = rB(x); y < rC(x); y++) px(x, y, snowMix(((x + y * 2) >> 2) & 1 ? mix(gB, gB2, 0.0) : mix(gB2, '#ffffff', k.wf * 0.06)));
    /* barn + silo + house */
    var br = wTone(k, '#b83a2a'), brd = scl(br, 0.78), tr = wTone(k, '#f0e8dc');
    rect(8, 42, 20, 9, br); for (x = 8; x < 28; x += 3) vl(x, 42, 9, brd);
    for (i = 0; i < 4; i++) { hl(8 - i + 0, 41 - i, 20 + i * 2 - 0, wTone(k, '#4a3a4a')); }
    hl(5, 41, 26, wTone(k, '#4a3a4a')); for (i = 0; i < 5; i++) hl(9 + i, 36 + i, 18 - i * 2, wTone(k, '#4a3a4a'));
    if (sa > 0.25) for (i = 0; i < 5; i++) hl(9 + i, 36 + i, 18 - i * 2, '#eef4ff', 0.9 * sa);
    rect(14, 44, 8, 7, tr); rect(15, 45, 6, 5, br); line(15, 45, 20, 49, tr); line(20, 45, 15, 49, tr);
    rect(16, 39, 3, 2, k.lights ? P.glow : '#2a3a5a'); if (k.lights) { halo(17, 40, 4, '#ff9a30', 0.4); for (x = 13; x < 23; x++) addpx(x, 51, '#ffa040', 0.2); }
    rect(30, 38, 5, 13, wTone(k, '#aab4c4')); vl(30, 38, 13, wTone(k, '#cdd6e4')); disc(32, 38, 2, wTone(k, '#7a8498'));
    rect(40, 45, 12, 6, wTone(k, '#eadfc8')); for (i = 0; i < 6; i++) hl(39 + i, 42 + i * 0 - 0, 0, '#000000'); for (i = 0; i < 4; i++) hl(39 + i, 41 + i, 14 - 2 * i, wTone(k, '#4a6a58'));
    rect(42, 46, 2, 2, k.lights ? P.glow : '#2a3a5a'); rect(47, 46, 2, 2, k.lights ? P.glow : '#2a3a5a'); if (k.lights) { halo(43, 47, 3, '#ff9a30', 0.35); halo(48, 47, 3, '#ff9a30', 0.35); }
    /* windmill: blades turn at wind speed */
    s.wm = (s.wm || 0) + k.dt * (0.15 + k.wind * 0.12);
    var mx = 82, my = 26, steel = wTone(k, '#5a6070');
    line(mx - 4, 51, mx - 1, my + 2, steel); line(mx + 4, 51, mx + 1, my + 2, steel); line(mx - 3, 45, mx + 3, 45, steel, 0.8); line(mx - 2, 38, mx + 2, 38, steel, 0.8); line(mx - 3, 45, mx + 1, 38, steel, 0.6); line(mx + 3, 45, mx - 1, 38, steel, 0.6);
    line(mx, my, mx + 9, my, wTone(k, '#8a94a8')); rect(mx + 8, my - 2, 4, 4, wTone(k, '#c04a3a'));
    for (i = 0; i < 8; i++) { var an = s.wm + i * TAU / 8; line(mx, my, mx + Math.cos(an) * 7.5, my + Math.sin(an) * 7.5, i % 2 ? wTone(k, '#f4f6fa') : wTone(k, '#cfd6e4')); }
    disc(mx, my, 1, '#8a94a8');
    for (x = 0; x < W; x++) for (y = rC(x); y < H; y++) px(x, y, snowMix(pC[(y + (x >> 3)) % 3]));
    /* fence */
    var fc = wTone(k, '#c8b898');
    for (x = 62; x < W; x++) { if (x === 63 || x === 64) continue; px(x, 56, fc); px(x, 59, fc); }
    for (x = 66; x < W; x += 7) { vl(x, 54, 8, fc); if (sa > 0.25) px(x, 53, '#eef4ff'); }
    if (sa > 0.25) hl(62, 55, W - 62, '#eef4ff', 0.7 * sa);
    wHaze(k, 40, 8, null, 0.7);
    wPrecip(k, 44, 62);
    wFuture(k, 48);
  }
};

/* 9 orbit: station window over the planet limb */
worlds.orbit = {
  name: 'Orbit', how: 'The terminator follows the time of day; storms flash, cities glow on the night side',
  draw: function (c, o) {
    var k = wk(c, o), s = k.s, t = k.t, x, y, i, R = 120, CY = 36 + R;
    s.rot += k.dt * (0.012 + k.wf * 0.02); s.cr += k.dt * (0.05 + k.wf * 0.35);
    var r = rng(21);
    for (i = 0; i < 90; i++) { var sx = Math.floor(r() * W), sy = Math.floor(r() * 56), br = 0.4 + r() * 0.6, ph = r(); px(sx, sy, br > 0.85 ? '#ffffff' : '#b8c4ff', br * (0.7 + 0.3 * Math.sin(t * 0.9 + ph * 9))); }
    if (k.sunA > 0.3) { halo(k.bx, k.by, 8, '#ffd870', 0.35 * k.sunA); disc(k.bx, k.by, 3, '#fff4c0', k.sunA); for (i = 5; i < 14; i++) { var rl = 0.5 * (1 - (i - 5) / 9) * k.sunA; addpx(k.bx - i, k.by, '#fff0c0', rl); addpx(k.bx + i, k.by, '#fff0c0', rl); addpx(k.bx, k.by - i, '#fff0c0', rl * 0.8); addpx(k.bx, k.by + i, '#fff0c0', rl * 0.8); } }
    if (k.sunA < 0.98) moonDisc(k.bx - 4, k.by - 4, 9, 0.38, P.moon, '#2a3a6a', 1 - k.sunA);
    var txc = 70 + (0.12 - k.el) * 283, th = k.storm ? 0.45 : k.rain ? 0.5 : k.snow ? 0.52 : k.cloudy ? 0.56 : 0.7;
    var cloudC = k.storm || k.rain ? '#9aa4bc' : '#f2f6ff';
    for (x = clip.x0; x < clip.x1; x++) {
      var limb = CY - Math.sqrt(R * R - (x - 64) * (x - 64)), y0 = Math.ceil(limb);
      var dd0 = x - (txc + (y0 - 50) * 0.7), L0 = clamp((dd0 + 5) / 10, 0, 1);
      /* atmosphere above the limb */
      var ar = 3 + Math.round(k.haze * 3);
      for (i = 1; i <= ar; i++) px(x, y0 - i, mix('#2aa07a', k.haze > 0.4 ? '#b8d0e8' : '#6ab8ff', L0), (0.6 - i * 0.6 / (ar + 1)) * (0.35 + 0.65 * L0));
      for (y = y0; y < H; y++) {
        var depth = y - limb, u = (x - 64) / 64 * 1.6 + s.rot * 0.3, v = Math.sqrt(depth + 1) * 0.55;
        var n1 = wfbm(u * 1.3 + 3.1, v * 1.3 + 7.7), land = n1 > 0.52, base;
        if (land) base = mix('#3a8a48', '#a08a50', clamp((n1 - 0.52) * 4, 0, 1)); else base = mix('#103e8a', '#2a78c0', clamp((n1 - 0.4) * 6, 0, 1));
        var dd = x - (txc + (y - 50) * 0.7), L = clamp((dd + 5) / 10, 0, 1); L = L * L * (3 - 2 * L);
        var col = mix(scl(base, 0.12), base, L);
        if (el_(k) < 0.5) col = mix(col, '#ff8a3a', Math.exp(-Math.pow(dd / 5, 2)) * 0.5);
        if (depth < 3) col = mix(col, '#7ac0ff', (1 - depth / 3) * 0.45 * (0.3 + 0.7 * L));
        var cu = u * 1.5, cv = v * 1.9, cn = wfbm(cu * 1.4 + s.cr + 0.7 * Math.sin(cv * 2.2 + s.cr * 0.6), cv * 2 + 0.8 * Math.cos(cu * 1.6 + s.cr * 0.4)), ca = clamp((cn - th) / 0.1, 0, 1);
        if (ca > 0) col = mix(col, mix(scl(cloudC, 0.16), cloudC, L), ca * 0.9);
        if (k.lights && land && L < 0.55) {
          var cl = wfbm(u * 5 + 9, v * 5 + 2);
          if (cl > 0.5 && bayer(x, y) < (cl - 0.45) * 2.6) col = mix(col, '#ffb040', (1 - L / 0.55) * (1 - ca * 0.75) * (0.75 + 0.25 * Math.sin(t * 2 + x)));
        }
        px(x, y, col);
      }
    }
    if (k.storm && s.fl > 0.05) { halo(Math.round(s.lx), Math.round(s.ly), 6, '#d8e0ff', 0.9 * s.fl); px(s.lx, s.ly, '#ffffff'); }
    /* station window frame */
    var fr = '#3a4660', fi = '#566285', fd = '#232b44', cr = 6;
    for (y = 0; y < H; y++) for (x = 0; x < W; x++) {
      var ex = Math.min(x, W - 1 - x), ey = Math.min(y, H - 1 - y), inC = ex < cr && ey < cr && Math.sqrt((cr - ex - 0.5) * (cr - ex - 0.5) + (cr - ey - 0.5) * (cr - ey - 0.5)) > cr;
      if (inC) px(x, y, fr); else if (Math.min(ex, ey) === 0) px(x, y, fi); else if (Math.min(ex, ey) === 1) px(x, y, fr); else if (Math.min(ex, ey) === 2 && ex >= cr - 1 && ey >= cr - 1) px(x, y, fd, 0.6);
    }
    for (x = 16; x < W - 8; x += 32) { px(x, 0, '#aab4d0'); px(x, H - 1, '#aab4d0'); }
    for (y = 16; y < H - 8; y += 24) { px(0, y, '#aab4d0'); px(W - 1, y, '#aab4d0'); }
    wFuture(k, 52);
  }
};
function el_(k) { return k.el; }

/* 10 reef */
worlds.reef = {
  name: 'Reef', how: 'Sun rays follow the sun; rain rings the surface, wind bends the kelp, plankton glows at night',
  draw: function (c, o) {
    var k = wk(c, o), s = k.s, t = k.t, x, y, i, j;
    var lf = clamp(0.2 + 0.8 * clamp((k.el + 0.1) / 0.7, 0, 1), 0, 1) * (k.cloudy ? (k.storm ? 0.7 : 0.85) : 1);
    var topC = mixLab('#0e2a6a', '#58d8e0', lf), botC = mixLab('#04103a', '#0e4a8a', lf), bands = 12;
    for (i = 0; i < bands; i++) rect(0, Math.round(i * H / bands), W, Math.round((i + 1) * H / bands) - Math.round(i * H / bands), mixLab(topC, botC, Math.pow((i + 0.5) / bands, 0.8)));
    if (k.fl > 0) for (y = 0; y < 30; y++) hl(0, y, W, '#e8ecff', k.fl * 0.25 * (1 - y / 30));
    /* sun rays: brightness = sun elevation */
    var rA = clamp(k.el / 0.6, 0.1, 1) * (k.cloudy ? 0.65 : 1) * (1 - k.haze * 0.4);
    for (i = 0; i < 7; i++) {
      var bx = i * 20 - 6 + Math.sin(t * 0.3 + i * 1.7) * 3, slant = 0.4 + Math.sin(t * 0.2 + i) * 0.08, wd = 3 + (i % 3), pu = 0.6 + 0.4 * Math.sin(t * 0.7 + i * 2.1);
      for (y = 3; y < 54; y++) for (j = 0; j < wd; j++) addpx(bx + y * slant + j, y, '#9ae8ff', 0.3 * rA * pu * (1 - y / 56) * (j === 0 || j === wd - 1 ? 0.5 : 1));
    }
    /* surface */
    var amp = 0.7 * (1 + k.wf * 1.5 + (k.storm ? 1 : 0)), air = mix(k.sky[2], '#ffffff', 0.2);
    for (x = 0; x < W; x++) {
      var ys = 2 + Math.round(Math.sin(x * 0.2 + t * 1.5) * amp + Math.sin(x * 0.07 - t * 0.9) * amp * 0.6);
      for (y = 0; y < ys; y++) px(x, y, air);
      px(x, ys, mix('#e8fcff', topC, 0.2 + 0.4 * (1 - lf))); px(x, ys + 1, mix('#a8f0ff', topC, 0.3 + 0.4 * (1 - lf)), 0.6);
      if (k.snow && hsh(x * 3 + Math.floor(t)) > 0.8) px(x, ys + 1, '#ffffff');
    }
    for (i = s.rp.length - 1; i >= 0; i--) { var q = s.rp[i]; q.a += k.dt; if (q.a > 0.9) { s.rp.splice(i, 1); continue; } var rr = q.a * 8, al = 0.85 * (1 - q.a / 0.9); px(q.x - rr, 2, '#ffffff', al); px(q.x + rr, 2, '#ffffff', al); px(q.x - rr * 0.6, 3, '#d8f8ff', al * 0.7); px(q.x + rr * 0.6, 3, '#d8f8ff', al * 0.7); }
    if (k.rain) { var rate = k.storm ? 14 : 8; s.acc += k.dt * rate; while (s.acc >= 1) { s.acc -= 1; if (s.rp.length < 30) s.rp.push({ x: Math.random() * W, a: 0 }); } for (i = 0; i < (k.storm ? 14 : 8); i++) { var dpx = (t * 90 + i * 37) % 90; if (dpx < 6) px((i * 29 + Math.floor(t * 3)) % W, dpx - 3, '#ffffff', 0.7); } } else if (k.snow) for (i = 0; i < 22; i++) { var sy2 = ((t * (2 + (i % 3)) + i * 7.3) % 60); px((i * 31.7 + Math.sin(t * 0.5 + i) * 3) % W, 4 + sy2, '#ffffff', 0.55 * (1 - sy2 / 60)); }
    /* far fish school (blue) */
    var fcol = k.lights && lf < 0.5 ? 1.0 : lf, i2;
    function fish(fx, fy, dir, c1, c2) { var d = dir > 0 ? 1 : -1; px(fx, fy, c1); px(fx + d, fy, c1); px(fx - d, fy, c1); px(fx + d * 2, fy, c1); px(fx - d * 2, fy - 1, c2); px(fx - d * 2, fy + 1, c2); px(fx + d, fy - 1, scl(c1, 1.2)); }
    var cur = 7 + k.wind * 0.55;
    for (i = 0; i < 7; i++) { var fx = 128 - ((t * cur * 0.6 + i * 6 + 10) % 170) + 20, fy = 41 + ((i * 5) % 7) + Math.sin(t * 1.2 + i) * 1.2; fish(Math.round(fx), Math.round(fy), -1, scl('#5a9aff', 0.35 + 0.65 * lf), scl('#3a6ad0', 0.35 + 0.65 * lf)); }
    /* seabed */
    for (y = 56; y < H; y++) for (x = 0; x < W; x++) px(x, y, scl(mix('#c8b080', '#8a7a58', (y - 56) / 8 + (hsh(x * 3 + y) > 0.85 ? 0.2 : 0)), 0.25 + 0.75 * lf));
    /* coral */
    var corals = [[22, '#e8508a', 7], [62, '#f0a030', 9], [94, '#a860d8', 8], [110, '#e8708a', 6], [38, '#f07040', 5]];
    corals.forEach(function (cr) {
      var cx = cr[0], ccol = scl(cr[1], 0.28 + 0.72 * lf), glow = k.lights ? mix(ccol, '#60ffe0', clamp(0.9 - lf, 0, 0.8)) : ccol;
      for (var b = -1; b <= 1; b++) { line(cx, 58, cx + b * 3, 58 - cr[2] + Math.abs(b) * 2, ccol); px(cx + b * 3, 58 - cr[2] + Math.abs(b) * 2, glow); if (k.lights && lf < 0.6) halo(cx + b * 3, 58 - cr[2] + Math.abs(b) * 2, 2, '#60ffe0', 0.4); }
      rect(cx - 2, 57, 5, 2, ccol);
    });
    /* kelp swaying with the current */
    [4, 14, 30, 52, 78, 104, 120].forEach(function (kx, ki) {
      var kh = 16 + (ki * 5) % 11, am = 0.8 + k.wf * 3.4;
      for (var jj = 0; jj < kh; jj++) {
        var f = jj / kh, xo = Math.round(Math.sin(k.sw * 1.2 + jj * 0.28 + ki) * am * Math.pow(f, 1.2) + k.wf * 4 * Math.pow(f, 1.5)), g = scl(mix('#2a8a4a', '#6ac86a', f), 0.3 + 0.7 * lf);
        px(kx + xo, 63 - jj, g); if (jj < kh * 0.7) px(kx + xo + 1, 63 - jj, scl(g, 0.8));
      }
    });
    /* bubbles from vents */
    [30, 70, 102].forEach(function (vx, vi) { for (var b = 0; b < 5; b++) { var ph = (t * 0.45 + b / 5 + vi * 0.3) % 1; px(vx + Math.sin(ph * 14 + b) * 1.5 + ph * k.wf * 8, 56 - ph * 50, '#d8f8ff', 0.8 * (1 - ph * 0.5)); } });
    /* near fish school (orange), leader path with offsets */
    var lx = (t * cur) % 190 - 30, ly = 26 + 8 * Math.sin(t * 0.4);
    for (i = 0; i < 11; i++) { var ox = -(i % 4) * 5 - hsh(i) * 3, oy = ((i * 7) % 5 - 2) * 3 + Math.sin(t * 1.3 + i) * 1.2; fish(Math.round(lx + ox), Math.round(ly + oy), 1, scl(i % 2 ? '#ffb030' : '#ffe060', 0.35 + 0.65 * lf), scl('#ff7a30', 0.35 + 0.65 * lf)); }
    /* turbidity */
    if (k.haze > 0.04) for (y = 6; y < 56; y++) for (x = 0; x < W; x++) if (bayer(x + (k.dr * 0.3 | 0), y) < k.haze * 0.5) px(x, y, '#7ab8c0', 0.35);
    /* bioluminescence = lights-on */
    if (k.lights) {
      var gA = clamp(1.1 - lf, 0.15, 1);
      for (i = 0; i < 44; i++) { var pxx = (hsh(i) * W + Math.sin(t * 0.3 + i) * 5 + t * 1.5 * k.wf * 4) % W, pyy = 8 + hsh(i * 5) * 46 + Math.sin(t * 0.4 + i * 2) * 3, tw = 0.4 + 0.6 * Math.max(0, Math.sin(t * 1.6 + i * 3.1)); px(pxx, pyy, i % 3 ? '#60ffd8' : '#8ab0ff', gA * tw); }
      var jx = 88 + Math.sin(t * 0.2) * 8, jy = 28 + Math.sin(t * 0.5) * 3, pu2 = 0.5 + 0.5 * Math.sin(t * 1.8);
      halo(Math.round(jx), Math.round(jy), 7, '#8a7aff', 0.4 * gA);
      for (i = -3; i <= 3; i++) px(jx + i, jy - Math.round(Math.sqrt(Math.max(0, 9 - i * i)) * (0.6 + 0.4 * pu2)), '#c0b0ff', gA); hl(Math.round(jx) - 3, Math.round(jy), 7, '#a090ff', gA);
      for (i = -2; i <= 2; i += 2) for (j = 1; j < 7; j++) px(jx + i + Math.sin(t * 2 + j * 0.7 + i) * 0.9, jy + j, '#a0a0ff', gA * (1 - j / 8));
    }
    wFuture(k, 54);
  }
};


/* ================= Worlds 2: randomness, zones, event scheduler ================= */
/* True randomness: crypto.getRandomValues (OS CSPRNG), U in (0,1]. Math.random only if crypto is missing. */
var CRB = new Uint32Array(512), CRI = 512;
var CRY = (typeof crypto !== 'undefined' && crypto && crypto.getRandomValues) ? crypto : (root.crypto && root.crypto.getRandomValues ? root.crypto : null);
function rU() {
  if (CRI >= 512) { if (CRY) CRY.getRandomValues(CRB); else for (var i = 0; i < 512; i++) CRB[i] = Math.floor(Math.random() * 4294967296); CRI = 0; }
  return (CRB[CRI++] + 1) / 4294967296;
}
function rR(a, b) { return a + rU() * (b - a); }
function rI(a, b) { return a + Math.min(b - a, Math.floor(rU() * (b - a + 1))); }
function rP(arr) { return arr[Math.min(arr.length - 1, Math.floor(rU() * arr.length))]; }
function rE() { return -Math.log(rU()); }

/* overlay zones: CLK 0,0,62,18  TMP 100,0,28,10  CAP 0,54,52,10 */
var ZONE = new Uint8Array(W * H);
(function () { for (var y = 0; y < H; y++) for (var x = 0; x < W; x++) ZONE[y * W + x] = ((x < 62 && y < 18) || (x >= 100 && y < 10) || (x < 52 && y >= 54)) ? 1 : 0; })();
function inZone(x, y) { x = Math.floor(x); y = Math.floor(y); return x >= 0 && y >= 0 && x < W && y < H && ZONE[y * W + x] === 1; }
/* event pixel: passes behind the overlay, dimmed to 50% inside a zone */
function ep(x, y, col, a) {
  x = Math.floor(x); y = Math.floor(y);
  if (x < 0 || y < 0 || x >= W || y >= H) return;
  if (ZONE[y * W + x]) a = (a === undefined ? 1 : a) * 0.5;
  px(x, y, col, a);
}
function er(x, y, w, h, col, a) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) ep(x + i, y + j, col, a); }
function eline(x0, y0, x1, y1, col, a) {
  x0 = Math.round(x0); y0 = Math.round(y0); x1 = Math.round(x1); y1 = Math.round(y1);
  var dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0), sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1, e = dx + dy, n = 0;
  for (;;) { ep(x0, y0, col, a); if ((x0 === x1 && y0 === y1) || n++ > 300) break; var e2 = 2 * e; if (e2 >= dy) { e += dy; x0 += sx; } if (e2 <= dx) { e += dx; y0 += sy; } }
}
function edisc(cx, cy, r, col, a) { var rr = r * r + r * 0.6; for (var j = -r; j <= r; j++) for (var i = -r; i <= r; i++) if (i * i + j * j <= rr) ep(cx + i, cy + j, col, a); }
function ehalo(cx, cy, r, col, a) { for (var j = -r; j <= r; j++) for (var i = -r; i <= r; i++) { var d = Math.sqrt(i * i + j * j); if (d <= r) ep(Math.round(cx) + i, Math.round(cy) + j, col, a * (1 - d / r)); } }
function ering(cx, cy, rx, ry, col, a) { var n = Math.max(8, Math.ceil(rx * 4)); for (var i = 0; i < n; i++) { var an = i / n * TAU; ep(cx + Math.cos(an) * rx, cy + Math.sin(an) * ry, col, a); } }
function esp(rows, pal, x, y, flip, a) {
  for (var j = 0; j < rows.length; j++) { var row = rows[j], n = row.length; for (var i = 0; i < n; i++) { var ch = row.charAt(flip ? n - 1 - i : i); if (ch === '.' || ch === ' ') continue; var col = pal[ch]; if (col) ep(x + i, y + j, col, a); } }
}
function ebird(x, y, up, col, a) { var d = up ? -1 : 1; ep(x - 2, y + d, col, a); ep(x - 1, y, col, a); ep(x, y, col, a); ep(x + 1, y, col, a); ep(x + 2, y + d, col, a); }
function sil(q) { return q.day ? '#2a3550' : q.dusk ? '#3a2a58' : '#1c2448'; }
function smooth01(p, a, b) { var t = clamp((p - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }
function env(p, a, b) { return smooth01(p, 0, a) * (1 - smooth01(p, b, 1)); }
/* boids: separation / alignment / cohesion, <=24 agents */
function mkFlock(n, x, y, vx, vy, sp) {
  var a = [], i; for (i = 0; i < n; i++) a.push({ x: x + rR(-sp, sp), y: y + rR(-sp * 0.5, sp * 0.5), vx: vx * rR(0.85, 1.15), vy: vy + rR(-2, 2), ph: rR(0, 6) });
  return a;
}
function stepFlock(f, dt, gx, gy, sp) {
  var i, j, n = f.length;
  for (i = 0; i < n; i++) {
    var b = f[i], cx = 0, cy = 0, ax = 0, ay = 0, sx = 0, sy = 0, m = 0;
    for (j = 0; j < n; j++) { if (j === i) continue; var o = f[j], dx = o.x - b.x, dy = o.y - b.y, d2 = dx * dx + dy * dy; if (d2 < 1200) { cx += o.x; cy += o.y; ax += o.vx; ay += o.vy; m++; if (d2 < 12) { sx -= dx / (d2 + 1); sy -= dy / (d2 + 1); } } }
    if (m) { b.vx += ((cx / m - b.x) * 0.5 + (ax / m - b.vx) * 1.5 + sx * 14) * dt; b.vy += ((cy / m - b.y) * 0.5 + (ay / m - b.vy) * 1.5 + sy * 14) * dt; }
    b.vx += (gx - b.vx) * dt * 0.9; b.vy += (gy - b.vy) * dt * 0.9;
    var v = Math.sqrt(b.vx * b.vx + b.vy * b.vy); if (v > sp) { b.vx *= sp / v; b.vy *= sp / v; }
  }
  for (i = 0; i < n; i++) { f[i].x += f[i].vx * dt; f[i].y += f[i].vy * dt; }
}

/* ---------- event scheduler (state is per mount: c.st.ev) ---------- */
var EVD = {};
function evCtx(o, c) {
  return { o: o, tod: o.tod, day: o.tod === 'day', dusk: o.tod === 'dusk', night: o.tod === 'night', wx: o.wx, wind: o.wind, haze: o.haze, lights: o.lights, rain: o.wx === 'rain' || o.wx === 'storm', snow: o.wx === 'snow', storm: o.wx === 'storm', clear: o.wx === 'clear', t: c.t, dt: c.dt || 0.05, wf: o.wind / 40 };
}
function evMean(d, q, np) { return d.mean * (np ? 3 : (q.night && !d.nat ? 2 : (q.dusk ? 0.8 : 1))); }
function evOk(d, q, np) { return (!np || d.night) && (!(q.night && d.noNight)) && (!d.ok || d.ok(q)); }
function evGap(list, q, np, demo, prev) {
  if (demo) return Math.max(0.6, rR(6, 10) - prev);
  var sum = 0, i; for (i = 0; i < list.length; i++) if (evOk(list[i], q, np)) sum += 1 / evMean(list[i], q, np);
  if (sum <= 0) return 60;
  return Math.max(45, rE() / sum);
}
function evFire(c, q, S, list, np, demo, forced) {
  var t = c.t, el = [], i, d;
  for (i = 0; i < list.length; i++) { d = list[i]; if (evOk(d, q, np) && d.id !== S.last && (forced || !(S.cd[d.id] > t))) el.push(d); }
  if (!el.length && forced) for (i = 0; i < list.length; i++) if (evOk(list[i], q, np)) el.push(list[i]);
  if (!el.length) { S.next = t + evGap(list, q, np, demo, 0); return false; }
  var d2, w = 0, ws = [];
  for (i = 0; i < el.length; i++) { var m = evMean(el[i], q, np); ws.push(forced ? 1 : (demo ? 1 / Math.sqrt(m) : 1 / m)); w += ws[i]; }
  var r = rU() * w; d2 = el[el.length - 1]; for (i = 0; i < el.length; i++) { r -= ws[i]; if (r <= 0) { d2 = el[i]; break; } }
  S.act = { d: d2, t0: t, tt: 0, p: 0, dur: demo ? Math.min(d2.dur, 10) : d2.dur, demo: demo };
  if (d2.start) d2.start(S.act, q, c);
  if (S.act.skip) { S.act = null; S.next = t + 3; return false; }
  return true;
}
function evTick(c, q, id) {
  var list = EVD[id] || [], S = c.st.ev, s = c.s || {}, demo = s.eventRate === 'demo', np = !!s.nightPlaylist, t = c.t, a;
  if (!S || S.id !== id) { S = c.st.ev = { id: id, act: null, cd: {}, last: null, trg: s.triggerEvent, next: 0 }; S.next = t + evGap(list, q, np, demo, 0); }
  if (s.pauseEvents) { S.next += c.dt; if (S.act) S.act.t0 += c.dt; return; }
  if (s.forceEvent && s.forceEvent !== S.fid) { S.fid = s.forceEvent; var fd = list.filter(function (d) { return d.id === s.forceEvent; })[0]; if (fd) { if (S.act && S.act.d.end) S.act.d.end(S.act, q, c); S.act = { d: fd, t0: t, tt: 0, p: 0, dur: demo ? Math.min(fd.dur, 10) : fd.dur, demo: demo }; if (fd.start) fd.start(S.act, q, c); if (S.act.skip) S.act = null; } }
  else if (s.triggerEvent !== S.trg) { S.trg = s.triggerEvent; if (S.act) { if (S.act.d.end) S.act.d.end(S.act, q, c); S.act = null; } evFire(c, q, S, list, np, demo, true); }
  else if (!S.act && t >= S.next) evFire(c, q, S, list, np, demo, false);
  a = S.act;
  if (a) {
    a.tt = t - a.t0; a.p = a.tt / a.dur;
    if (a.p >= 1) { S.cd[a.d.id] = t + (demo ? 30 : 2 * a.d.mean); S.last = a.d.id; S.act = null; S.next = t + evGap(list, q, np, demo, a.dur); if (a.d.end) a.d.end(a, q, c); }
  }
}
function evOf(c, ident) { var S = c.st.ev, a = S && S.act; return a && a.d.id === ident ? a : null; }
function evDraw(c, q, id) {
  var S = c.st.ev, a = S && S.act;
  if (!a || !a.d.draw) return;
  setClip(0, 0, 95, H); a.d.draw(a, q, c); noClip();
}
function amberLut() {
  for (var i = 0; i < fb.length; i += 3) { var m = Math.max(fb[i], fb[i + 1], fb[i + 2]) * 0.8; fb[i] = m; fb[i + 1] = m * 0.52; fb[i + 2] = m * 0.08; }
}
var FUTBUF = new Uint8Array(W * H * 3);
/* +3h weather: render the world again with the future state, dither it in over x 88-104 */
function futBlend(c, o, id) {
  var o2 = {}, kk, x, y, i, r, c2 = Object.create(c);
  for (kk in o) o2[kk] = o[kk];
  o2.wx = o2.future = o.fx; o2.fx = null; if (o.fwind !== undefined) o2.wind = o.fwind;
  c2.st = c.st._fut || (c.st._fut = {});
  renderTo(FUTBUF, function () { clr(); setClip(88, 0, W - 88, H); try { worlds[id].draw(c2, o2); } finally { noClip(); } });
  for (x = 88; x < W; x++) {
    r = Math.min(1, (x - 88) / 16);
    for (y = 0; y < H; y++) if (bayer(x, y) < r) { i = (y * W + x) * 3; fb[i] = FUTBUF[i]; fb[i + 1] = FUTBUF[i + 1]; fb[i + 2] = FUTBUF[i + 2]; }
  }
}
function worldFrame(c, o, id) {
  var q = evCtx(o, c);
  evTick(c, q, id);
  worlds[id].draw(c, o);
  if (o.fx) futBlend(c, o, id);
  evDraw(c, q, id);
  if (c.s && c.s.nightPlaylist) amberLut();
}

/* ---------- shared helpers for the ten new worlds ---------- */
function skyBands(k, n, hz) {
  var out = [], b, tt, sky = k.sky, col;
  for (b = 0; b < n; b++) {
    tt = (b + 0.5) / n; col = tt < 0.5 ? mixLab(sky[0], sky[1], tt * 2) : mixLab(sky[1], sky[2], (tt - 0.5) * 2);
    if (hz) col = mix(col, '#8fa0c0', hz * 0.4);
    out.push(col);
  }
  return out;
}
function grain(k, y0, y1, hz, x0, x1) {
  if (hz < 0.04) return;
  var x, y, dens = hz * 0.3;
  for (y = y0; y < y1; y++) for (x = x0 || 0; x < (x1 || W); x++) if (bayer(x + (k.dr * 0.2 | 0), y) < dens) px(x, y, '#8fa0c0', 0.35);
}
function futDivider() {}
/* falling particles (rain 30 px/s, snow 5 px/s with +-1 sway) */
function dropFall(st, k, kind, n, yl, wslant) {
  var a = st.pp || (st.pp = []), i, q, dt = k.dt, snow = kind === 'snow', sl = wslant || 0;
  while (a.length < n) a.push({ x: rR(-12, 140), y: rR(-4, yl), ph: rR(0, 6) });
  while (a.length > n) a.pop();
  for (i = 0; i < a.length; i++) {
    q = a[i]; q.y += (snow ? 5 + q.ph * 0.25 : 30 + q.ph * 2.5) * dt; q.x += (snow ? sl * 3 : sl * 12) * dt;
    if (q.y > yl) { q.y = -2; q.x = rR(-12, 140); }
    if (q.x > 140) q.x -= 150;
    ep(q.x + (snow ? Math.round(Math.sin(k.t * 1.3 + q.ph)) : 0), q.y, snow ? '#ffffff' : '#6fb4ff', snow ? 0.9 : 0.85);
  }
}
/* 3D value noise on a fixed lattice, random offsets per world entry */
var LAT = new Float32Array(1024); (function () { for (var i = 0; i < 1024; i++) LAT[i] = hsh(i * 1.37 + 3.1); })();
function lat(x, y, z) { return LAT[((x * 73856093) ^ (y * 19349663) ^ (z * 83492791)) & 1023]; }
function noise3(x, y, z) {
  var xi = Math.floor(x), yi = Math.floor(y), zi = Math.floor(z), xf = x - xi, yf = y - yi, zf = z - zi;
  xf = xf * xf * (3 - 2 * xf); yf = yf * yf * (3 - 2 * yf); zf = zf * zf * (3 - 2 * zf);
  var a = lat(xi, yi, zi), b = lat(xi + 1, yi, zi), c = lat(xi, yi + 1, zi), d = lat(xi + 1, yi + 1, zi);
  var e = lat(xi, yi, zi + 1), f = lat(xi + 1, yi, zi + 1), g = lat(xi, yi + 1, zi + 1), h = lat(xi + 1, yi + 1, zi + 1);
  var l0 = a + (b - a) * xf + (c - a) * yf + (a - b - c + d) * xf * yf, l1 = e + (f - e) * xf + (g - e) * yf + (e - f - g + h) * xf * yf;
  return l0 + (l1 - l0) * zf;
}
function zoneRect(x, y, w, h) { /* does a rect overlap an overlay zone? */
  return (x < 62 && y < 18) || (x + w > 100 && y < 10) || (x < 52 && y + h > 54);
}


/* ================= Abstract worlds ================= */
var SIN8 = new Int16Array(256), DIST8 = new Uint8Array(W * H), N8 = W * H;
(function () {
  var i, x, y; for (i = 0; i < 256; i++) SIN8[i] = Math.round(Math.sin(i / 256 * TAU) * 127);
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) DIST8[y * W + x] = Math.min(255, Math.round(Math.sqrt((x - 64) * (x - 64) + (y - 32) * (y - 32)) * 1.6));
})();
function putPal(arr, i, c) { arr[i * 3] = c[0]; arr[i * 3 + 1] = c[1]; arr[i * 3 + 2] = c[2]; }

/* ---- tide: Plasma Tide ---- */
function tideInit() { return { p: [rR(0, TAU), rR(0, TAU), rR(0, TAU), rR(0, TAU)], cyc: rR(0, 16), buf: new Uint8Array(N8), buf2: new Uint8Array(N8), xa: new Int16Array(W), ya: new Int16Array(H), fx: new Uint8Array(W), d4: new Uint8Array(256), pal: new Uint8Array(48), fpal: new Uint8Array(48) }; }
function tidePal(k, hz, wx, lights, outP, mode) {
  var b8 = skyBands(k, 8, hz), i, c, j;
  for (i = 0; i < 16; i++) {
    var bi = i < 8 ? i : 15 - i; c = b8[bi];
    c = bi < 4 ? mix(c, '#06122e', 0.62 * (1 - bi / 4)) : mix(c, '#ffffff', 0.28 * (bi - 3) / 4);
    if (i === 7 || i === 8) c = mix(c, '#fff1dc', 0.3);
    if (wx === 'cloudy') c = mix(c, P.cloud, 0.32);
    else if (wx === 'rain') c = mix(mix(c, P.cloud, 0.18), '#6fb4ff', 0.12);
    else if (wx === 'snow') c = mix(c, '#e8eefc', 0.34);
    else if (wx === 'storm') c = scl(mix(c, '#59627e', 0.35), 0.8);
    if (mode === 'fut') c = scl(c, 0.82);
    putPal(outP, i, c);
  }
}
worlds.tide = {
  name: 'Plasma Tide', how: 'Wind sets plasma speed and scale; clouds lift the bands; rain and snow fall through it',
  draw: function (c, o) {
    var k = wk(c, o), st = c.st.n_tide || (c.st.n_tide = tideInit()), dt = k.dt, wf = k.wf, x, y, i, j;
    var sp = 0.05 + wf * 0.55, fm = 1 + wf, buf = st.buf, p = st.p;
    p[0] += sp * dt; p[1] += sp * dt * 0.8; p[2] -= sp * dt * 1.2; p[3] += sp * dt * 0.6;
    st.cyc += dt / (8 - 6 * wf);
    var P1 = (p[0] / TAU * 256) | 0, P2 = (p[1] / TAU * 256) | 0, P3 = (p[2] / TAU * 256) | 0, P4 = (p[3] / TAU * 256) | 0;
    for (x = 0; x < W; x++) st.xa[x] = (x * 6.4 * fm) | 0;
    for (y = 0; y < H; y++) st.ya[y] = (y * 8.6 * fm) | 0;
    for (i = 0; i < 256; i++) st.d4[i] = ((i * 3.0 * fm) | 0) & 255;
    var swell = evOf(c, 'swell'), F0 = k.storm ? 22 : 11;
    for (x = 0; x < W; x++) { var f = F0; if (swell) { var dx = x - (-24 + swell.p * 176); f = F0 * (1 + 0.5 * Math.exp(-dx * dx / 300)); } st.fx[x] = Math.min(250, Math.round(f)); }
    var xa = st.xa, ya = st.ya, d4 = st.d4, fx = st.fx;
    for (y = 0; y < H; y++) {
      var yy = ya[y], row = y * W;
      for (x = 0; x < W; x++) {
        var sum = SIN8[(xa[x] + P1) & 255] + SIN8[(yy + P2) & 255] + SIN8[((xa[x] >> 1) + (yy >> 1) + (xa[x] >> 2) + P3) & 255] + SIN8[(d4[DIST8[row + x]] + P4) & 255];
        var u = (((sum * fx[x]) >> 3) + 512) >> 7; buf[row + x] = u < 0 ? 0 : u > 7 ? 7 : u;
      }
    }
    var ed = evOf(c, 'eddy');
    if (ed) {
      st.buf2.set(buf); var R = 13, rot = ed.tt * 0.5 * TAU * env(ed.p, 0.15, 0.85);
      for (j = -R; j <= R; j++) for (i = -R; i <= R; i++) {
        var r = Math.sqrt(i * i + j * j); if (r > R) continue;
        var an = rot * (1 - r / R) * (1 - r / R), cs = Math.cos(an), sn = Math.sin(an), sx = Math.round(ed.cx + i * cs - j * sn), sy = Math.round(ed.cy + i * sn + j * cs);
        sx = clamp(sx, 0, W - 1); sy = clamp(sy, 0, H - 1); buf[(ed.cy + j) * W + ed.cx + i] = st.buf2[sy * W + sx];
      }
    }
    tidePal(k, o.haze, o.wx, k.lights, st.pal, 'main'); tidePal(k, o.haze, o.future, k.lights, st.fpal, 'fut');
    var cy = Math.floor(st.cyc) & 15, pal = st.pal, d = fb, pi;
    for (y = 0; y < H; y++) for (x = 0; x < W; x++) {
      i = y * W + x; pi = ((buf[i] + cy) & 15) * 3; j = i * 3;
      d[j] = pal[pi]; d[j + 1] = pal[pi + 1]; d[j + 2] = pal[pi + 2];
    }
    if (k.lights) for (y = 56; y < H; y++) hl(0, y, W, P.glow, 0.28 * (y - 55) / 8);
    grain(k, 0, H, o.haze, 0, W);
    /* moon pool (event) drawn inside the world so rain falls over it */
    var mp = evOf(c, 'moonpool');
    if (mp) { var my = 74 - mp.p * 34, a = env(mp.p, 0.25, 0.8); ehalo(82, my, 10, P.moon, 0.25 * a); edisc(82, Math.round(my), 5, P.moon, 0.8 * a); }
    if (k.rain) dropFall(st, k, 'rain', k.storm ? 110 : 70, H, k.wf);
    else if (k.snow) dropFall(st, k, 'snow', 50, H, k.wf * 0.5);
    else st.pp = [];
    futDivider();
  }
};

/* ---- coral: Reaction Script (Gray-Scott at 64x32, upscaled 2x) ---- */
var GW = 64, GH = 32, GP = { clear: [0.046, 0.0652], cloudy: [0.03, 0.0575], rain: [0.078, 0.061], snow: [0.039, 0.058], storm: [0.04, 0.0635] };
function gsMk(w, h) { var n = w * h; return { w: w, h: h, A: new Float32Array(n).fill(1), B: new Float32Array(n), A2: new Float32Array(n), B2: new Float32Array(n) }; }
function gsSeed(g, cx, cy, r) { for (var j = -r; j <= r; j++) for (var i = -r; i <= r; i++) { var x = (cx + i + g.w) % g.w, y = (cy + j + g.h) % g.h; g.B[y * g.w + x] = 1; g.A[y * g.w + x] = 0; } }
function gsStep(g, f, kk, ax) {
  var w = g.w, h = g.h, A = g.A, B = g.B, A2 = g.A2, B2 = g.B2, x, y, wx = 0.09 * ax, wy = 0.09 / ax, wd = 0.0225, tot = 2 * wx + 2 * wy + 4 * wd, sc = tot > 1 ? 1 / tot : 1;
  wx *= sc; wy *= sc; wd *= sc; var wc = 2 * wx + 2 * wy + 4 * wd;
  for (y = 0; y < h; y++) {
    var yu = ((y + h - 1) % h) * w, yd = ((y + 1) % h) * w, yc = y * w;
    for (x = 0; x < w; x++) {
      var xl = (x + w - 1) % w, xr = (x + 1) % w, i = yc + x, a = A[i], b = B[i];
      var la = wx * (A[yc + xl] + A[yc + xr]) + wy * (A[yu + x] + A[yd + x]) + wd * (A[yu + xl] + A[yu + xr] + A[yd + xl] + A[yd + xr]) - wc * a;
      var lb = wx * (B[yc + xl] + B[yc + xr]) + wy * (B[yu + x] + B[yd + x]) + wd * (B[yu + xl] + B[yu + xr] + B[yd + xl] + B[yd + xr]) - wc * b;
      var abb = a * b * b;
      var na = a + la - abb + f * (1 - a), nb = b + 0.5 * lb + abb - (kk + f) * b;
      A2[i] = na < 0 ? 0 : na > 1 ? 1 : na; B2[i] = nb < 0 ? 0 : nb > 1 ? 1 : nb;
    }
  }
  g.A = A2; g.B = B2; g.A2 = A; g.B2 = B;
}
function coralInit(wx) {
  var s = { g: gsMk(GW, GH), f: GP[wx][0], k: GP[wx][1], fut: null, futKey: '', chk: 0, br: [], bc: [] }, i;
  for (i = 0; i < (wx === 'storm' ? 44 : 26); i++) gsSeed(s.g, rI(2, GW - 3), rI(2, GH - 3), 2);
  for (i = 0; i < 4200; i++) gsStep(s.g, s.f, s.k, 1);
  return s;
}
function coralColors(k, o, st) {
  var b8 = skyBands(k, 8, 0), res = [], b, l, bl, ca, cb, c1 = mix('#34c27e', '#e0457b', k.duskF), c2 = mix('#3b82f6', '#ff7a3d', k.duskF);
  for (b = 0; b < 8; b++) {
    var row = [];
    for (l = 0; l < 16; l++) {
      bl = l / 15; cb = mix(c1, c2, bl);
      if (o.haze > 0.04) cb = mix(cb, '#8fa0c0', o.haze * 0.5);
      var col = mix(b8[b], cb, Math.min(1, bl * 1.15));
      if (k.lights && l >= 12) col = mix(col, P.glow, 0.32 * (l - 11) / 4);
      row.push(col);
    }
    res.push(row);
  }
  return res;
}
worlds.coral = {
  name: 'Reaction Script', how: 'Weather picks the pattern (spots, labyrinth, worms, holes); wind leans the stripes',
  draw: function (c, o) {
    var k = wk(c, o), st = c.st.n_coral || (c.st.n_coral = coralInit(o.wx)), g = st.g, dt = k.dt, wf = k.wf, x, y, i, n;
    var tg = GP[o.wx], pu = evOf(c, 'pulse'), mr = 1 - Math.exp(-dt / 20);
    st.f += (tg[0] - st.f) * mr; st.k += (tg[1] - st.k) * mr;
    var fEff = st.f + (pu ? 0.012 * Math.sin(Math.PI * pu.p) : 0) + (k.storm ? 0.005 * Math.sin(k.t * 0.6) : 0), ax = 1 + 0.6 * wf;
    n = clamp(Math.round(dt * 240), 2, 8);
    for (i = 0; i < n; i++) gsStep(g, fEff, st.k, ax);
    st.chk += dt;
    if (st.chk > 1.5) {
      st.chk = 0; var sb = 0, sa = 0, cv = 0; for (i = 0; i < GW * GH; i += 2) { sb += g.B[i]; sa += g.A[i]; if (g.B[i] > 0.15) cv++; }
      if (cv / (GW * GH / 2) < 0.1) { for (i = 0; i < 10; i++) gsSeed(g, rI(2, GW - 3), rI(2, GH - 3), 2); }
      else if (sa / (GW * GH / 2) < 0.12) { for (i = 0; i < GW * GH; i++) { g.A[i] = Math.min(1, g.A[i] + 0.35); } }
    }
    var cols = coralColors(k, o, st), bw = 0.34;
    for (y = 0; y < GH; y++) {
      var band = Math.min(7, Math.floor(y / GH * 8));
      for (x = 0; x < GW; x++) {
        var bv = clamp(g.B[y * GW + x] / bw, 0, 1), px2 = x * 2, py2 = y * 2;
                var lv = Math.round(bv * 5) * 3, col = cols[band][lv];
        rect(px2, py2, 2, 2, col);
      }
    }
    if (o.haze > 0.04) for (y = 0; y < H; y++) for (x = 0; x < W; x++) if (bayer(x + (k.dr * 0.2 | 0), y) < o.haze * 0.3) px(x, y, '#8fa0c0', 0.3);
    futDivider();
  }
};
function coralWipe(c, xpx) {
  var st = c.st.n_coral; if (!st) return; var g = st.g, gx = Math.round(xpx / 2), i, y, xx;
  for (i = -3; i <= 3; i++) { xx = gx + i; if (xx < 0 || xx >= GW) continue; var w = Math.abs(i) > 2 ? 0.4 : 1; for (y = 0; y < GH; y++) { var j = y * GW + xx; g.B[j] *= (1 - w); g.A[j] += (1 - g.A[j]) * w; } }
}

/* ---- weave: Truchet Weave ---- */
var WVMASK = {};
function wvMask(s, o, sty) {
  var key = s + '|' + o + '|' + sty, m = WVMASK[key], i, j; if (m) return m;
  m = WVMASK[key] = new Uint8Array(s * s);
  var r = s / 2, cs = o === 0 ? [[0, 0], [s, s]] : [[s, 0], [0, s]];
  for (j = 0; j < s; j++) for (i = 0; i < s; i++) {
    var px_ = i + 0.5, py_ = j + 0.5, v = 0;
    if (sty === 'diag') v = (o === 0 ? (Math.abs(px_ - py_) < 0.75) : (Math.abs(px_ + py_ - s) < 0.75)) ? 1 : 0;
    else for (var q = 0; q < 2; q++) {
      var d = Math.sqrt((px_ - cs[q][0]) * (px_ - cs[q][0]) + (py_ - cs[q][1]) * (py_ - cs[q][1]));
      if (sty === 'dbl' && s >= 8) { if (Math.abs(d - (r - 0.9)) < 0.6 || Math.abs(d - (r + 0.9)) < 0.6) v = 1; }
      else if (Math.abs(d - r) < (s >= 8 ? 0.62 : 0.7)) v = 1;
    }
    m[j * s + i] = v;
  }
  return m;
}
function wvStyleOf(wx) { return wx === 'cloudy' ? 'dbl' : wx === 'rain' ? 'diag' : 'arc'; }
function wvLayout(wx, x0, x1) {
  var tiles = [], x, y, i, j;
  function add(tx, ty, s) { tiles.push({ x: tx, y: ty, s: s, o: rU() < 0.5 ? 0 : 1, fl: 0, hl: 0, e: null }); }
  for (y = 0; y < H; y += 16) for (x = x0; x < x1; x += 16) {
    if (wx === 'storm') {
      var r = rU();
      if (r < 0.25) add(x, y, 16);
      else if (r < 0.7) { for (j = 0; j < 2; j++) for (i = 0; i < 2; i++) { if (rU() < 0.3) { for (var a = 0; a < 2; a++) for (var b = 0; b < 2; b++) add(x + i * 8 + b * 4, y + j * 8 + a * 4, 4); } else add(x + i * 8, y + j * 8, 8); } }
      else { for (j = 0; j < 4; j++) for (i = 0; i < 4; i++) add(x + i * 4, y + j * 4, 4); }
    } else if (wx === 'snow') {
      for (j = 0; j < 2; j++) for (i = 0; i < 2; i++) { if (rU() < 0.5) { for (var a2 = 0; a2 < 2; a2++) for (var b2 = 0; b2 < 2; b2++) add(x + i * 8 + b2 * 4, y + j * 8 + a2 * 4, 4); } else add(x + i * 8, y + j * 8, 8); }
    } else { for (j = 0; j < 2; j++) for (i = 0; i < 2; i++) add(x + i * 8, y + j * 8, 8); }
  }
  return tiles;
}
function wvEdges(t, sty) {
  var s = t.s, h = s / 2, T = [t.x + h, t.y], B = [t.x + h, t.y + s], L = [t.x, t.y + h], R = [t.x + s, t.y + h];
  function arcE(C, P, Q) {
    var a0 = Math.atan2(P[1] - C[1], P[0] - C[0]), a1 = Math.atan2(Q[1] - C[1], Q[0] - C[0]), da = a1 - a0; while (da > Math.PI) da -= TAU; while (da < -Math.PI) da += TAU;
    var n = Math.max(3, Math.ceil(Math.abs(da) * h)), pts = [], i; for (i = 0; i <= n; i++) pts.push([C[0] + Math.cos(a0 + da * i / n) * h, C[1] + Math.sin(a0 + da * i / n) * h]);
    return { a: P[0] * 2 + ',' + P[1] * 2, b: Q[0] * 2 + ',' + Q[1] * 2, pts: pts, len: Math.abs(da) * h, t: t };
  }
  if (sty === 'diag') {
    var P0 = t.o === 0 ? [t.x, t.y] : [t.x + s, t.y], Q0 = t.o === 0 ? [t.x + s, t.y + s] : [t.x, t.y + s], n = s, pts = [], i;
    for (i = 0; i <= n; i++) pts.push([P0[0] + (Q0[0] - P0[0]) * i / n, P0[1] + (Q0[1] - P0[1]) * i / n]);
    return [{ a: P0[0] * 2 + ',' + P0[1] * 2, b: Q0[0] * 2 + ',' + Q0[1] * 2, pts: pts, len: s * 1.41, t: t }];
  }
  if (t.o === 0) return [arcE([t.x, t.y], T, L), arcE([t.x + s, t.y + s], B, R)];
  return [arcE([t.x + s, t.y], T, R), arcE([t.x, t.y + s], L, B)];
}
function wvGraph(st) {
  var nodes = {}, i, j, e, t;
  for (i = 0; i < st.tiles.length; i++) {
    t = st.tiles[i]; t.e = wvEdges(t, t.x >= 96 ? st.fsty : st.sty);
    for (j = 0; j < t.e.length; j++) { e = t.e[j]; (nodes[e.a] || (nodes[e.a] = [])).push(e); (nodes[e.b] || (nodes[e.b] = [])).push(e); }
  }
  st.nodes = nodes;
  /* closed loops -> fill mask */
  var mask = new Uint8Array(N8), seen = {}, all = [], loops = [];
  for (i = 0; i < st.tiles.length; i++) for (j = 0; j < st.tiles[i].e.length; j++) all.push(st.tiles[i].e[j]);
  all.forEach(function (e0) {
    if (e0.v) return; var path = [e0], cur = e0, node = e0.b, ok = true, n = 0; e0.v = 1;
    while (n++ < 400) {
      var ls = nodes[node]; if (!ls || ls.length !== 2) { ok = false; break; }
      var nx = ls[0] === cur ? ls[1] : ls[0]; if (nx === e0) break; if (nx.v) { ok = false; break; } nx.v = 1; path.push(nx);
      node = nx.a === node ? nx.b : nx.a; cur = nx;
    }
    if (ok && path.length >= 3) loops.push(path);
  });
  all.forEach(function (e0) { e0.v = 0; });
  loops.forEach(function (path) {
    var pts = []; path.forEach(function (e) { e.pts.forEach(function (p) { pts.push(p); }); });
    var minY = 99, maxY = -1, y, xs, a, b, p, q; pts.forEach(function (pp) { minY = Math.min(minY, pp[1]); maxY = Math.max(maxY, pp[1]); });
    for (y = Math.max(0, Math.floor(minY)); y <= Math.min(H - 1, Math.ceil(maxY)); y++) {
      xs = []; for (a = 0; a < pts.length; a++) { p = pts[a]; q = pts[(a + 1) % pts.length]; if ((p[1] <= y + 0.5 && q[1] > y + 0.5) || (q[1] <= y + 0.5 && p[1] > y + 0.5)) xs.push(p[0] + (y + 0.5 - p[1]) / (q[1] - p[1]) * (q[0] - p[0])); }
      xs.sort(function (m, n) { return m - n; });
      for (a = 0; a + 1 < xs.length; a += 2) for (b = Math.round(xs[a]); b < Math.round(xs[a + 1]); b++) if (b >= 0 && b < W) mask[y * W + b] = 1;
    }
  });
  st.loops = mask;
}
function wvBuild(st, wx, fwx) {
  st.sty = wvStyleOf(wx); st.fsty = wvStyleOf(fwx); st.wx = wx; st.fwx = fwx;
  st.tiles = wvLayout(wx, 0, 96).concat(wvLayout(fwx, 96, 128));
  st.tiles.forEach(function (t) { t.z = zoneRect(t.x, t.y, t.s, t.s) ? 1 : 0; });
  st.dots = []; wvGraph(st);
}
function wvFlip(st, t) { t.o = 1 - t.o; t.fl = 2; st.dirty = true; }
function wvDot(st) {
  var all = [], i, j; for (i = 0; i < st.tiles.length; i++) for (j = 0; j < st.tiles[i].e.length; j++) all.push(st.tiles[i].e[j]);
  return { e: rP(all), d: rU() < 0.5 ? 1 : -1, u: 0 };
}
function wvLongest(st) {
  var all = [], i, j, best = null, bl = 0;
  for (i = 0; i < st.tiles.length; i++) for (j = 0; j < st.tiles[i].e.length; j++) all.push(st.tiles[i].e[j]);
  function walk(start, dir) {
    var used = {}, pts = [], e = start, d = dir, len = 0, n = 0, id = function (x) { return x.t.x + ',' + x.t.y + ',' + (x === x.t.e[0] ? 0 : 1); };
    while (e && n++ < 600 && !used[id(e)]) {
      used[id(e)] = 1; var pp = d > 0 ? e.pts : e.pts.slice().reverse(); pts = pts.concat(pp); len += e.len;
      var node = d > 0 ? e.b : e.a, ls = st.nodes[node] || [], nx = null, k2;
      for (k2 = 0; k2 < ls.length; k2++) if (ls[k2] !== e && !used[id(ls[k2])]) { nx = ls[k2]; break; }
      if (!nx) break; d = nx.a === node ? 1 : -1; e = nx;
    }
    return { pts: pts, len: len };
  }
  for (i = 0; i < all.length; i += 1) { var r = walk(all[i], 1); if (r.len > bl) { bl = r.len; best = r; } }
  return best;
}
worlds.weave = {
  name: 'Truchet Weave', how: 'Wind flips the tiles; weather sets tile style and size; three dots run the paths',
  draw: function (c, o) {
    var k = wk(c, o), st = c.st.n_weave || (c.st.n_weave = { tiles: [], sty: '', wx: '', fwx: '', fa: 0, dirty: false }), dt = k.dt, t = k.t, i, j, x, y;
    if (st.wx !== o.wx || st.fwx !== o.future) wvBuild(st, o.wx, o.future);
    var rate = 0.25 + 2.75 * k.wf, tl = st.tiles;
    st.fa += rate * dt; var tries = 0;
    while (st.fa >= 1 && tries++ < 40) { var tt = rP(tl); if (tt.z) continue; wvFlip(st, tt); st.fa -= 1; }
    if (st.fa > 3) st.fa = 0;
    if (st.dirty) { for (i = 0; i < tl.length; i++) tl[i].e = null; wvGraph(st); st.dirty = false; st.dots.length = 0; }
    var b8 = skyBands(k, 8, o.haze), top = b8[0], bot = b8[7], night = k.nightF;
    var arcC = mix(mix(top, '#c8d4ff', 0.4 + 0.3 * night), '#ffffff', 0.08), bgC = scl(bot, 0.5), accC = night > 0.4 ? '#f0ead0' : '#ffd23f';
    var hz = o.haze, lw = 1 - hz * 0.4;
    var arcArr = scl(mix(arcC, bgC, 1 - lw), 1), bgA = bgC;
    for (i = 0; i < tl.length; i++) {
      var tile = tl[i], s = tile.s, sty = tile.x >= 96 ? st.fsty : st.sty, m;
      var cc = tile.hl ? C(accC) : C(arcArr), kz = tile.z ? 0.3 : 1;
      var fgC = [Math.round(bgA[0] + (cc[0] - bgA[0]) * kz), Math.round(bgA[1] + (cc[1] - bgA[1]) * kz), Math.round(bgA[2] + (cc[2] - bgA[2]) * kz)];
      var bgd = ((tile.x + tile.y) >> 3) & 1 ? bgA : scl(bgA, 1.12);
      if (tile.fl > 0) { tile.fl--; var ma = wvMask(s, 0, sty), mb = wvMask(s, 1, sty); for (j = 0; j < s; j++) for (x = 0; x < s; x++) { var on = ma[j * s + x] | mb[j * s + x]; px(tile.x + x, tile.y + j, on ? mix(bgd, fgC, 0.45) : bgd); } continue; }
      m = wvMask(s, tile.o, sty);
      for (j = 0; j < s; j++) for (x = 0; x < s; x++) px(tile.x + x, tile.y + j, m[j * s + x] ? fgC : bgd);
    }
    if (k.lights) for (y = 0; y < H; y++) for (x = 0; x < W; x++) if (st.loops[y * W + x] && ZONE[y * W + x] === 0) { var q = (y * W + x) * 3; if (fb[q] + fb[q + 1] + fb[q + 2] < 440) px(x, y, P.glow, 0.25); }
    /* three current dots */
    while (st.dots.length < 3) st.dots.push(wvDot(st));
    for (i = 0; i < 3; i++) {
      var dd = st.dots[i]; dd.u += 6 * dt;
      if (dd.u >= dd.e.len) {
        var node = dd.d > 0 ? dd.e.b : dd.e.a, ls = st.nodes[node] || [], cand = ls.filter(function (e) { return e !== dd.e; });
        if (cand.length) { dd.e = rP(cand); dd.d = dd.e.a === node ? 1 : -1; dd.u = 0; } else { dd.d = -dd.d; dd.u = 0; }
      }
      var f = clamp(dd.u / dd.e.len, 0, 1), pts = dd.e.pts, pi = Math.round((dd.d > 0 ? f : 1 - f) * (pts.length - 1)), pp = pts[pi], zz = dd.e.t.z ? 0.3 : 1;
      var tp = pts[clamp(pi - dd.d * 2, 0, pts.length - 1)];
      px(tp[0], tp[1], accC, 0.4 * zz); px(pp[0], pp[1], accC, zz);
    }
    if (k.rain) dropFall(st, k, 'rain', 60, H, k.wf * 0.4); else if (k.snow) dropFall(st, k, 'snow', 40, H, 0); else st.pp = [];
    grain(k, 0, H, hz, 0, W);
    futDivider();
  }
};

/* ---- flow: Wind Field (curl-noise particles) ---- */
function flowSys(x0, x1, n) {
  var s = { x0: x0, x1: x1, n: n, px: new Float32Array(n), py: new Float32Array(n), pa: new Float32Array(n), pl: new Float32Array(n), vx: new Float32Array(34 * 18), vy: new Float32Array(34 * 18), psi: new Float32Array(35 * 19), act: n }, i;
  for (i = 0; i < n; i++) flowRespawn(s, i, true);
  return s;
}
function flowRespawn(s, i, first) { s.px[i] = rR(s.x0, s.x1); s.py[i] = rR(0, H); s.pa[i] = first ? rR(0, 4) : 0; s.pl[i] = rR(3, 8); }
function flowField(s, off, time, wind, storm, gust, vort) {
  var gw = 34, gh = 18, i, j, sc = (storm ? 0.1 : 0.05) * 4; var P = s.psi;
  for (j = 0; j < gh + 1; j++) for (i = 0; i < gw + 1; i++) P[j * (gw + 1) + i] = noise3(i * sc + off[0], j * sc + off[1], time * 0.25 + off[2]) + 0.5 * noise3(i * sc * 2.1 + off[2], j * sc * 2.1 + off[0], time * 0.4);
  var S = 2 + wind / 40 * 28;
  for (j = 0; j < gh; j++) for (i = 0; i < gw; i++) {
    var dpy = (P[(j + 1) * (gw + 1) + i] - P[j * (gw + 1) + i]), dpx = (P[j * (gw + 1) + i + 1] - P[j * (gw + 1) + i]);
    var cx = dpy * 3.4, cy = -dpx * 3.4, m = Math.sqrt(cx * cx + cy * cy); if (m > 1.3) { cx *= 1.3 / m; cy *= 1.3 / m; }
    var vx = (0.85 + cx * 0.9) * S, vy = cy * 0.9 * S, X = i * 4, Y = j * 4;
    if (gust) { var gd = X - gust.x; if (Math.abs(gd) < 14) { var gk = 1 + 2 * (1 - Math.abs(gd) / 14); vx *= gk; vy *= gk; } }
    if (vort) { var dx = X - vort.x, dy = Y - vort.y, r = Math.sqrt(dx * dx + dy * dy) + 0.01; if (r < 28) { var w = vort.k * (1 - r / 28) * S * 1.6; vx += -dy / r * w - dx / r * w * 0.35; vy += dx / r * w - dy / r * w * 0.35; } }
    s.vx[j * gw + i] = vx; s.vy[j * gw + i] = vy;
  }
}
function flowVel(s, x, y) {
  var gx = clamp(x / 4, 0, 32.99), gy = clamp(y / 4, 0, 16.99), i = gx | 0, j = gy | 0, fx = gx - i, fy = gy - j, gw = 34;
  var a = j * gw + i, b = a + 1, c2 = a + gw, d = c2 + 1;
  return [s.vx[a] * (1 - fx) * (1 - fy) + s.vx[b] * fx * (1 - fy) + s.vx[c2] * (1 - fx) * fy + s.vx[d] * fx * fy, s.vy[a] * (1 - fx) * (1 - fy) + s.vy[b] * fx * (1 - fy) + s.vy[c2] * (1 - fx) * fy + s.vy[d] * fx * fy];
}
function flowStep(st, s, dt, wx, tb, snow, pull) {
  var i, act = Math.round(s.n * (wx === 'cloudy' ? 0.6 : 1)), sp = snow ? 0.35 : 1;
  for (i = 0; i < act; i++) {
    var v = flowVel(s, s.px[i], s.py[i]), ox = s.px[i], oy = s.py[i], wob = snow ? Math.sin(st.t * 2 + i) * 4 : 0;
    var vx = v[0] * sp, vy = v[1] * sp + wob;
    if (pull) { var dx = pull[0] - ox, dy = pull[1] - oy, d = Math.sqrt(dx * dx + dy * dy); if (d < 34 && d > 1) { vx += dx / d * 7 * (1 - d / 34); vy += dy / d * 7 * (1 - d / 34); } }
    s.px[i] = ox + vx * dt; s.py[i] = oy + vy * dt; s.pa[i] += dt;
    if (s.px[i] < s.x0 || s.px[i] >= s.x1 || s.py[i] < 0 || s.py[i] >= H || s.pa[i] > s.pl[i]) { flowRespawn(s, i, false); continue; }
    var n = Math.max(1, Math.ceil(Math.max(Math.abs(s.px[i] - ox), Math.abs(s.py[i] - oy))));
    for (var q = 1; q <= n; q++) { var X = Math.floor(ox + (s.px[i] - ox) * q / n), Y = Math.floor(oy + (s.py[i] - oy) * q / n); if (X >= s.x0 && X < s.x1 && Y >= 0 && Y < H) tb[Y * W + X] = snow ? 170 : 255; }
  }
  s.act = act;
}
function flowLut(k, wx, haze, bright) {
  var b8 = skyBands(k, 8, haze), lut = [], l, t, c, bg;
  for (l = 0; l < 16; l++) {
    t = l / 15; c = mix(b8[4], b8[7], t); c = mix(mix('#101a38', c, 0.35 + 0.65 * t), '#fff1dc', 0.18 * t * t);
    if (wx === 'cloudy') c = mix(c, '#8a93a8', 0.45);
    lut.push(scl(c, (bright || 1) * (0.5 + 0.5 * Math.pow(t, 0.6))));
  }
  return lut;
}
worlds.flow = {
  name: 'Wind Field', how: 'Particles ride a curl-noise wind; speed tracks wind, weather adds streaks or flakes',
  draw: function (c, o) {
    var k = wk(c, o), t = k.t, dt = k.dt, x, y, i, st = c.st.n_flow;
    if (!st) st = c.st.n_flow = { off: [rR(0, 500), rR(0, 500), rR(0, 500)], m: flowSys(0, 96, 300), f: flowSys(96, 128, 70), tb: new Uint8Array(N8), t: 0, rs: [], lan: null };
    st.t = t;
    var gust = evOf(c, 'gust'), vor = evOf(c, 'vortex'), lan = evOf(c, 'lantern');
    flowField(st.m, st.off, t, o.wind, k.storm, gust ? { x: -14 + gust.p * 156 } : null, vor ? { x: vor.x, y: vor.y, k: env(vor.p, 0.2, 0.8) } : null);
    flowField(st.f, st.off, t + 7, o.fwind === undefined ? o.wind : o.fwind, o.future === 'storm', null, null);
    var tb = st.tb, dec = Math.round(256 * Math.exp(-dt * 2 * (1 + o.haze * 1.2)));
    for (i = 0; i < N8; i++) { var v = tb[i]; if (v) tb[i] = (v * dec) >> 8; }
    var pull = k.lights ? [8, 48] : null;
    flowStep(st, st.m, dt, o.wx, tb, o.wx === 'snow', pull);
    flowStep(st, st.f, dt, o.future, tb, o.future === 'snow', null);
    var lut = flowLut(k, o.wx, o.haze, 1), flut = flowLut(k, o.future, o.haze, 0.85), bgb = skyBands(k, 8, 0);
    for (y = 0; y < H; y++) {
      var bgc = scl(mix(bgb[Math.min(7, y >> 3)], '#06141a', 0.55), 0.6 + 0.2 * k.dayF);
      for (x = 0; x < W; x++) {
        i = y * W + x; var vv = tb[i];
        var cc = vv < 6 ? bgc : lut[vv >> 4];
        var j = i * 3; fb[j] = cc[0]; fb[j + 1] = cc[1]; fb[j + 2] = cc[2];
      }
    }
    if (k.lights) { halo(8, 48, 9, P.glow, 0.3); px(8, 48, P.glow, 0.7); }
    var sysA = [st.m, st.f];
    for (var si = 0; si < 2; si++) { var sy_ = sysA[si], snw = (si ? o.future : o.wx) === 'snow'; for (i = 0; i < sy_.act; i++) { if (sy_.pa[i] < 0.05) continue; var hx = Math.floor(sy_.px[i]), hy = Math.floor(sy_.py[i]); px(hx, hy, snw ? '#ffffff' : '#fff1dc', snw ? 0.9 : 0.85); } }
    if (o.wx === 'rain' || k.storm) {
      var rs = st.rs; while (rs.length < 120) rs.push({ x: rR(0, 96), y: rR(0, H), v: rR(30, 46) });
      for (i = 0; i < rs.length; i++) { var r_ = rs[i]; r_.y += r_.v * dt; r_.x += k.wf * 8 * dt; if (r_.y > H + 3) { r_.y = -3; r_.x = rR(0, 96); } for (j = 0; j < 3; j++) ep(r_.x, r_.y - j, '#6fb4ff', 0.6 - j * 0.18); }
    } else st.rs.length = 0;
    if (lan) { var lv = flowVel(st.m, lan.x, lan.y), lm = Math.sqrt(lv[0] * lv[0] + lv[1] * lv[1]) + 0.01; lan.x += lv[0] / lm * 2 * dt; lan.y += lv[1] / lm * 2 * dt; var la = env(lan.p, 0.15, 0.8); ehalo(lan.x, lan.y, 5, P.glow, 0.5 * la); ep(lan.x, lan.y, '#fff1dc', la); }
    grain(k, 0, H, o.haze, 0, W);
    futDivider();
  }
};

/* ---- lamp: Glow Lamp (metaballs) ---- */
function lampBlob(i) { return { xc: rR(30, 84), yc: rR(30, 46), ax: rR(6, 14), ay: rR(9, 15), px: rR(0, TAU), py: rR(0, TAU), r: rR(5, 7.5), x: 60, y: 40 }; }
function lampFut(n) { var a = [], i; for (i = 0; i < n; i++) a.push({ x: 104 + i * 9 + rR(-2, 2), y: rR(18, 44), px: rR(0, TAU), py: rR(0, TAU) }); return a; }
worlds.lamp = {
  name: 'Glow Lamp', how: 'Metaballs rise and fall; wind speeds and splits them; lights add an ember bed',
  draw: function (c, o) {
    var k = wk(c, o), t = k.t, dt = k.dt, x, y, i, j, st = c.st.n_lamp;
    if (!st) { st = c.st.n_lamp = { b: [], fut: lampFut(1), fn: 1, dr: [], emb: new Uint8Array(42 * 8), et: 0, fr: -1, fa: 0 }; for (i = 0; i < 9; i++) st.b.push(lampBlob(i)); }
    var nb = k.storm ? 7 : 5; nb += Math.floor(k.wf * 3); nb = Math.min(9, nb);
    var v = (1 + 5 * k.wf) * (k.storm ? 1.5 : 1), mg = evOf(c, 'merge'), se = evOf(c, 'settle'), bu = evOf(c, 'bubble');
    var ws = se ? env(se.p, 0.2, 0.8) : 0;
    for (i = 0; i < nb; i++) {
      var b = st.b[i]; b.px += dt * v / b.ax; b.py += dt * v / b.ay * 0.8;
      var X = b.xc + b.ax * Math.sin(b.px), Y = b.yc + b.ay * Math.sin(b.py);
      if (X < 66 && Y < 28) Y = 28 + (Y - 28) * 0.3;
      if (ws) Y += (52 - Y) * ws * 0.9 - ws * i * 1.2;
      b.x = X; b.y = Y;
    }
    if (mg) { var A = st.b[mg.a], B2 = st.b[mg.b], w = Math.sin(Math.PI * mg.p), mx = (A.x + B2.x) / 2, my = (A.y + B2.y) / 2; A.x += (mx - A.x) * w * 0.95; A.y += (my - A.y) * w * 0.95; B2.x += (mx - B2.x) * w * 0.95; B2.y += (my - B2.y) * w * 0.95; }
    /* droplets in rain */
    if (k.rain && st.dr.length < 4 && rU() < dt * 0.8) { var pb = st.b[rI(0, nb - 1)]; st.dr.push({ x: pb.x, y: pb.y + pb.r * 0.8, v: 6, r: 1.9 }); }
    for (i = st.dr.length - 1; i >= 0; i--) { var d = st.dr[i]; d.y += d.v * dt * 2.2; d.v += dt * 10; if (d.y > 66 || !k.rain) st.dr.splice(i, 1); }
    if (st.fn !== (o.future === 'clear' ? 1 : o.future === 'storm' ? 3 : 2)) { st.fn = o.future === 'clear' ? 1 : o.future === 'storm' ? 3 : 2; st.fut = lampFut(st.fn); }
    var fr = 3 + (o.fwind === undefined ? o.wind : o.fwind) * 0.1;
    st.fut.forEach(function (f, fi) { f.px += dt * 0.3; f.py += dt * 0.25; f.cx = 111 + Math.sin(f.px + fi) * 7; f.cy = 32 + Math.sin(f.py * 1.3 + fi * 2) * 14; f.r = fr; });
    /* colours */
    var dayK = k.dayF, duskK = k.duskF, cA = mix(mix('#ff7a3d', '#4aa3ff', dayK), '#ff7a3d', duskK * 0.7), cB = mix(mix('#e0457b', '#bfe3ff', dayK), '#e0457b', duskK * 0.7);
    if (k.cloudy) { cA = mix(cA, '#7484a8', 0.55); cB = mix(cB, '#7484a8', 0.4); }
    if (k.snow) { cA = mix(cA, '#bfe3ff', 0.4); cB = mix(cB, '#ffffff', 0.4); }
    var fc = o.future === 'clear' ? ['#4aa3ff', '#bfe3ff'] : o.future === 'rain' ? ['#3b82f6', '#6fb4ff'] : o.future === 'snow' ? ['#bfe3ff', '#ffffff'] : o.future === 'storm' ? ['#7484a8', '#e0457b'] : ['#7484a8', '#bfe3ff'];
    var cols = [], cols2 = [], l; for (l = 0; l < 6; l++) { cols.push(mix(cA, cB, l / 5)); cols2.push(mix(fc[0], fc[1], l / 5)); }
    var bg8 = skyBands(k, 8, 0), soft = 0.32 + o.haze * 0.7, nbl = nb;
    var blobs = []; for (i = 0; i < nb; i++) blobs.push([st.b[i].x, st.b[i].y, st.b[i].r * st.b[i].r * (mg && (i === mg.a || i === mg.b) ? 1 + 0.5 * Math.sin(Math.PI * mg.p) : 1)]);
    for (i = 0; i < st.dr.length; i++) blobs.push([st.dr[i].x, st.dr[i].y, st.dr[i].r * st.dr[i].r]);
    if (bu) { var by = 62 - bu.p * 52; blobs.push([bu.x, by, 2.6 * 2.6 * env(bu.p, 0.1, 0.9)]); }
    var fbl = st.fut.map(function (f) { return [f.cx, f.cy, f.r * f.r]; });
    for (y = 0; y < H; y++) {
      var bgc = mix(scl(bg8[Math.min(7, y >> 3)], 0.5), '#2c1442', 0.22);
      for (x = 0; x < W; x++) {
        var arr = blobs, f = 0, q, dx, dy, nn = arr.length;
        for (q = 0; q < nn; q++) { dx = x - arr[q][0]; dy = y - arr[q][1]; f += arr[q][2] / (dx * dx + dy * dy + 0.5); }
        var cc;
        if (f > 0.9 - soft * 0.2) {
          var e = clamp((f - (1 - soft * 0.5)) / (soft + 0.1), 0, 1), lv = Math.min(5, Math.floor(clamp((f - 1) / 3.2, 0, 1) * 5.99)), bc = cols[lv];
          e = Math.round(e * 4) / 4; cc = mix(bgc, bc, e);
        } else cc = bgc;
        var jj = (y * W + x) * 3; fb[jj] = cc[0]; fb[jj + 1] = cc[1]; fb[jj + 2] = cc[2];
      }
    }
    /* frozen hex outline (snow) */
    if (k.snow) { var fi = Math.floor(t / 7) % nb, ph = t % 7; if (ph < 1.6) { var fb_ = st.b[fi], rr = fb_.r * 1.1, hp = []; for (i = 0; i < 6; i++) hp.push([fb_.x + Math.cos(i * TAU / 6) * rr, fb_.y + Math.sin(i * TAU / 6) * rr]); for (i = 0; i < 6; i++) { var h1 = hp[i], h2 = hp[(i + 1) % 6]; eline(h1[0], h1[1], h2[0], h2[1], '#eaf2ff', 0.8 * env(ph / 1.6, 0.25, 0.75)); } } }
    /* ember bed, Doom fire */
    if (k.lights) {
      st.et += dt; var em = st.emb; if (st.et > 0.1) {
        st.et = 0; for (x = 0; x < 42; x++) em[7 * 42 + x] = 30 + (rU() * 8 | 0);
        for (y = 0; y < 7; y++) for (x = 0; x < 42; x++) { var dxx = clamp(x + ((rU() * 3) | 0) - 1, 0, 41), src = em[(y + 1) * 42 + dxx]; em[y * 42 + x] = Math.max(0, src - ((rU() * 9) | 0)); }
      }
      for (y = 0; y < 6; y++) for (x = 0; x < 42; x++) { var hv = em[(y + 2) * 42 + x]; if (hv < 7) continue; var tt = hv / 36; px(54 + x, 58 + y, mixLab('#e0457b', '#ffd23f', clamp(tt * 1.3 - 0.1, 0, 1)), clamp(tt * 1.5, 0, 1) * 0.95); }
    }
    grain(k, 0, H, o.haze, 0, W);
    futDivider();
  }
};


/* ================= Scenic worlds ================= */
/* forecast band x96-127 in each world's own grammar */
function futScene() {}
function snowMixC(k, col, amt) { return k.sa > 0.05 ? mix(col, '#eef3ff', clamp(k.sa * amt, 0, 1)) : col; }
function bladeLine(x, y0, y1, bend, h, col, snow) { for (var y = y0; y >= y1; y--) { var f = (y0 - y) / h; px(x + Math.round(bend * f * f), y, col); } if (snow) px(x + Math.round(bend), y1, '#ffffff'); }

/* ---- alpine ---- */
var ALPF = [[12, 24, 1.05], [38, 27, 1.15], [62, 20, 0.95], [88, 25, 1.1], [112, 22, 1.0]], ALPN = [[26, 9, 0.9], [74, 7, 0.8], [104, 10, 0.9]];
function alpRidge(x) { var f = peaksH(ALPF, x); return 42 - Math.floor(f[0] + hsh(x * 1.7) * 1.5); }
worlds.alpine = {
  name: 'Alpine Pass', how: 'Alpenglow lights the peaks at dusk; wind sways the gondola, snow blows off the ridges',
  draw: function (c, o) {
    var k = wk(c, o), t = k.t, s = k.s, x, y, i, st = c.st.n_alpine || (c.st.n_alpine = { gt: 2, ph: rR(0, 9) });
    skyFill(k, 0, 44, 8); wStars(k, 0, 28, 40, 31); wBody(k, 44); wClouds(k, 0);
    var shade = k.storm ? '#1b2238' : '#2a3550', lit0 = mix('#8fa0c0', '#2a3550', k.nightF * 0.6 + (k.storm ? 0.5 : 0));
    var glowA = k.duskF * (k.cloudy ? 0.4 : 1), fadeS = o.haze * 0.55;
    for (x = 0; x < W; x++) {
      var f = peaksH(ALPF, x), h = Math.floor(f[0] + hsh(x * 1.7) * 1.5), pk = ALPF[f[1]], top = 42 - h;
      for (y = top; y < 44; y++) {
        var lit = (x - pk[0]) * (k.bx - pk[0]) >= 0 || k.nightF > 0.5, cap = h > 17 && y < top + 3 + (k.snow ? 2 : 0) && y < 28;
        var col = cap ? mix('#fff1dc', lit0, k.nightF * 0.5) : (lit ? lit0 : mix(lit0, shade, 0.6));
        if (glowA > 0.05 && y < top + 4 && lit) col = mix(col, '#e0457b', glowA * 0.8 * (1 - (y - top) / 4));
        col = mix(col, k.sky[2], fadeS);
        px(x, y, col);
      }
    }
    /* near foothills */
    for (x = 0; x < W; x++) { var nf = peaksH(ALPN, x), nh = Math.floor(nf[0] + hsh(x + 4) * 1.2), nc = snowMixC(k, wTone(k, '#2a4a44'), 0.8); if (nh > 0) for (y = 44 - nh; y < 46; y++) px(x, y, mix(nc, '#2a3550', 0.35 + 0.3 * k.nightF)); }
    if (k.cloudy) for (y = 32; y < 45; y++) for (x = 0; x < W; x++) if (bayer(x - ((k.dr * 0.4) | 0), y) < (k.storm ? 0.55 : 0.4) * clamp((y - 31) / 8, 0, 1)) px(x, y, '#d6deef', 0.5);
    /* meadow */
    for (y = 44; y < H; y++) for (x = 0; x < W; x++) {
      var g = wTone(k, mix('#34c27e', '#1f8a5a', (y - 44) / 20 + (hsh(x * 3 + y * 7) > 0.88 ? 0.15 : 0)));
      px(x, y, snowMixC(k, g, 0.85));
    }
    var sway = Math.sin(k.sw * 1.4), gr = wTone(k, '#4ad88e');
    for (x = 1; x < W; x += 3) { var gy = 48 + (x * 7) % 14, lean = Math.round(k.wf * 3 + sway * k.wf * 1.2); px(x, gy, gr); px(x + lean, gy - 1, gr); }
    /* tram cable + posts */
    var cc = mix('#2a3550', '#8fa0c0', 0.3 + 0.5 * k.nightF);
    line(8, 44, 94, 22, cc); vl(8, 41, 5, '#2a3550'); vl(94, 19, 5, '#2a3550'); hl(6, 41, 5, '#2a3550'); hl(92, 19, 5, '#2a3550');
    var day = o.tod === 'day';
    if (day && !k.storm) st.gt += k.dt;
    var u = (st.gt % 240) / 26; if (u > 1 || !day) u = day ? 0 : 0; if (!day) u = 0;
    var gx = 8 + u * 86, gy2 = 44 - u * 22, sw = Math.round(Math.sin(t * 1.6) * (0.4 + k.wf * 1.3));
    vl(Math.round(gx), Math.round(gy2), 3, '#2a3550');
    rect(Math.round(gx) - 2 + sw, Math.round(gy2) + 3, 5, 4, '#d6deef'); hl(Math.round(gx) - 2 + sw, Math.round(gy2) + 3, 5, '#e0457b');
    px(Math.round(gx) - 1 + sw, Math.round(gy2) + 5, o.lights || k.nightF > 0.3 ? P.glow : '#2a3550'); px(Math.round(gx) + 1 + sw, Math.round(gy2) + 5, o.lights || k.nightF > 0.3 ? P.glow : '#2a3550');
    if (o.lights) halo(Math.round(gx) + sw, Math.round(gy2) + 5, 3, P.glow, 0.35);
    /* chalet x70-84 */
    var wall = wTone(k, '#8a5a3a'), roof = snowMixC(k, '#2a3550', 1);
    rect(70, 47, 14, 7, wall); for (i = 0; i < 5; i++) hl(69 + i, 45 + i - 0, 16 - 2 * i, i === 0 ? roof : roof);
    if (k.sa > 0.25) for (i = 0; i < 5; i++) hl(69 + i, 44 + i, 16 - 2 * i, '#eef4ff', 0.9);
    rect(73, 49, 2, 2, o.lights ? P.glow : '#1c2448'); rect(79, 49, 2, 2, o.lights ? P.glow : '#1c2448'); rect(76, 50, 2, 4, '#3a2a28');
    if (o.lights) { halo(74, 50, 4, P.glow, 0.35); halo(80, 50, 4, P.glow, 0.35); }
    /* snow plumes off the peaks */
    if (k.snow) [1, 3, 0].forEach(function (pi_, n) {
      var pk = ALPF[pi_], topY = 42 - pk[1], j; for (j = 0; j < 7; j++) { var ph = (t * 0.45 + j / 7 + n * 0.3) % 1; px(pk[0] + ph * 16 * (0.6 + k.wf * 1.5) + Math.sin(t + j) * 0.7, topY + 1 + ph * 3, '#fff1dc', 0.8 * (1 - ph)); }
    });
    wHaze(k, 40, 9, null, 0.8);
    if (k.rain) wPrecip(k, 44, 62); else if (k.snow) wPrecip(k, 46, 62); else s.p.length = 0;
    futScene(k, o, 'alpine', 44);
  }
};

/* ---- rail ---- */
var POLEX = [16, 40, 64, 88, 112];
worlds.rail = {
  name: 'Prairie Line', how: 'Wind ripples the wheat and sways the wires; anvil clouds build ahead of rain',
  draw: function (c, o) {
    var k = wk(c, o), t = k.t, s = k.s, x, y, i, HY = 42;
    skyFill(k, 0, HY + 1, 8, function (col, tt) { return mix(col, '#ff9a50', k.duskF * 0.25 * tt); }); wStars(k, 0, 36, 40, 41); wBody(k, HY); wClouds(k, -2);
    /* anvil cumulus on the horizon */
    if (k.cloudy) {
      var ac = mix(mix(P.cloud, '#ffb08a', k.duskF * 0.4), '#4a5aa0', k.nightF * 0.7), as = mix(P.shade, '#2f3a78', k.nightF * 0.5);
      if (k.storm) { ac = mix(ac, '#59627e', 0.6); as = mix(as, '#3a4268', 0.5); }
      var ax = 40, rows = ['.......########.......', '....#############.....', '..###################.', '########################', '..sssssssssssssssssss..', '.....sssssssssssss.....'];
      sprite(rows, { '#': ac, s: as }, ax, 34);
      rect(ax + 8, 40, 8, 3, as, 0.7);
    }
    /* plain */
    var g1 = wTone(k, '#34c27e'), g2 = wTone(k, '#6ae09a'), spd = 0.8 + k.wind * 0.22, amp = 0.3 + k.wf * 0.7;
    for (y = HY; y < H; y++) {
      var d = (y - HY) / 22, kf = 0.05 + d * 0.22;
      for (x = 0; x < W; x++) {
        var rp = (Math.sin(x * (0.16 + d * 0.04) - t * spd + y * 0.5) * 0.5 + 0.5) * amp, row = ((y - HY) % 3 === 0) ? -0.12 : 0;
        px(x, y, snowMixC(k, mix(g1, g2, clamp(rp * (1 - k.sa * 0.9) + row + d * 0.1, 0, 1)), 0.95));
      }
    }
    /* rails */
    hl(0, 49, W, '#2a3550'); hl(0, 52, W, '#2a3550'); for (x = 1; x < W; x += 5) { px(x, 50, '#1f5566'); px(x, 51, '#1f5566'); px(x + 1, 50, '#1f5566'); px(x + 1, 51, '#1f5566'); }
    hl(0, 53, W, '#1a2438', 0.6);
    /* elevator + farmhouse */
    var ev = wTone(k, '#8fa0c0');
    rect(76, 28, 7, 15, ev); vl(76, 28, 15, scl(ev, 1.12)); vl(82, 28, 15, scl(ev, 0.78)); rect(77, 24, 5, 4, scl(ev, 0.9)); hl(76, 23, 7, scl(ev, 0.7)); rect(83, 36, 6, 7, scl(ev, 0.85)); hl(83, 35, 6, scl(ev, 0.7));
    rect(79, 31, 2, 2, o.lights ? P.glow : scl(ev, 0.55));
    var wall = wTone(k, '#c8a888'); rect(20, 38, 9, 5, wall); for (i = 0; i < 4; i++) hl(19 + i, 35 + i, 11 - 2 * i, wTone(k, '#7a3a3a'));
    rect(22, 39, 2, 2, o.lights ? P.glow : '#2a3550'); rect(26, 40, 2, 3, '#4a3a30');
    if (o.lights) { halo(23, 40, 4, P.glow, 0.4); px(25, 38, '#ffe8a0'); halo(25, 38, 3, P.glow, 0.45); }
    /* telegraph poles + wires */
    var pc = mix('#1f5566', '#0f2a34', k.nightF * 0.5);
    for (i = 0; i < POLEX.length; i++) {
      var pxx = POLEX[i], lean = Math.round(Math.sin(k.sw + i) * k.wf * 0.8);
      vl(pxx + lean, 33, 21, pc); vl(pxx + lean + (lean ? 0 : 0), 33, 21, pc); hl(pxx - 2 + lean, 34, 5, pc); hl(pxx - 1 + lean, 38, 3, pc);
      if (i < POLEX.length - 1) for (var wr = 0; wr < 2; wr++) {
        var nx = POLEX[i + 1];
        for (x = pxx + 2; x < nx - 1; x++) { var u = (x - pxx) / (nx - pxx), sag = (2.5 + k.wf * 2 + Math.sin(t * 1.4 + i + wr) * k.wf * 1.4) * Math.sin(u * Math.PI); px(x, 34 + wr * 4 + sag, mix('#2a3550', '#8fa0c0', 0.3 + k.nightF * 0.2), 0.9); }
      }
    }
    if (o.haze > 0.04) for (y = 36; y < 50; y++) for (x = 0; x < W; x++) if (bayer(x + (k.dr * 0.3 | 0), y) < o.haze * 0.8 * (1 - Math.abs(y - 43) / 8)) px(x, y, mix('#e8d8b8', '#e0905a', k.duskF), 0.5);
    if (k.rain) {
      /* rain curtain under the anvil */
      for (x = 34; x < 78; x += 2) for (y = 41; y < 62; y++) if (((y * 2 + x * 3 + Math.floor(t * 14)) % 7) < 2) px(x + Math.floor((y - 41) * (0.2 + k.wf)), y, P.rain, 0.25 + 0.4 * (y - 41) / 21);
    }
    if (k.snow) wPrecip(k, 44, 62);
    futScene(k, o, 'rail', 46);
  }
};

/* ---- terrace ---- */
function terInit() { var ph = [], i; for (i = 0; i < 10; i++) ph.push(rR(0, TAU)); return { ph: ph, rp: [], acc: 0 }; }
function terBound(st, i, x) { return 24 + i * 4.4 + 2.2 * Math.sin(x * 0.045 + st.ph[i]) + 1.2 * Math.sin(x * 0.11 + st.ph[i] * 2); }
worlds.terrace = {
  name: 'Rice Terraces', how: 'Paddies mirror the sky; wind ripples them, rain makes rings, cloud fills the valley',
  draw: function (c, o) {
    var k = wk(c, o), t = k.t, s = k.s, x, y, i, st = c.st.n_terrace || (c.st.n_terrace = terInit());
    skyFill(k, 0, 30, 8); wStars(k, 0, 22, 36, 37); wBody(k, 26); wClouds(k, -3);
    var N = 9, b8 = skyBands(k, 8, o.haze), bank = '#34c27e';
    for (x = clip.x0; x < clip.x1; x++) {
      var idx = 0, prev = 24;
      for (y = 22; y < H; y++) {
        while (idx < N && y >= terBound(st, idx + 1, x)) idx++;
        if (y < terBound(st, 0, x)) continue;
        var topB = terBound(st, idx, x), j = idx, rel = y - topB;
        var far = clamp(j / (N - 1), 0, 1), sc = b8[Math.max(0, Math.min(7, Math.round((1 - far) * 4 + (rel > 2 ? 0 : 1))))];
        var col = mix(sc, j % 2 ? '#10305a' : '#1a4a6a', 0.22 + 0.12 * far); col = scl(col, 0.8 + 0.25 * (j % 3) / 2 * k.dayF + 0.1);
        var sh = Math.round(Math.sin((x + y * 3) * 0.7 + t * (1.2 + k.wf * 4) + j) * (0.3 + k.wf * 1.4));
        if ((hsh(x * 3.7 + y * 11 + j) + Math.sin(t * 1.5 + x * 0.3 + y) * 0.1) > 0.86 - k.wf * 0.12 && sh >= 0) col = mix(col, '#ffffff', 0.18 + 0.2 * k.dayF);
        if (rel < 1.6) col = wTone(k, bank); else if (rel < 2.6) col = mix(col, scl(wTone(k, bank), 0.6), 0.55);
        if (k.snow) col = mix(col, '#eef3ff', k.sa * 0.9);
        px(x, y, col);
      }
    }
    /* hut + lantern */
    var hy = Math.round(terBound(st, 3, 82)) - 1;
    rect(77, hy, 11, 2, wTone(k, bank)); rect(79, hy - 4, 7, 4, wTone(k, '#8a5a3a')); for (i = 0; i < 4; i++) hl(78 + i, hy - 8 + i, 9 - 2 * i, snowMixC(k, '#3a2a3a', 1));
    rect(81, hy - 3, 2, 2, o.lights ? P.glow : '#2a3550');
    if (o.lights) { halo(82, hy - 2, 4, P.glow, 0.4); var ry = Math.round(terBound(st, 5, 82)) + 3; for (i = 0; i < 4; i++) px(82 + Math.round(Math.sin(t * 2 + i) * 0.7), ry + i, P.glow, 0.6 - i * 0.14); }
    /* mist */
    var md = (k.cloudy ? (k.storm ? 0.55 : 0.4) : 0.1) + o.haze * 0.5, band = [30, 40, 50];
    for (i = 0; i < 3; i++) for (y = band[i] - 3; y < band[i] + 3; y++) for (x = 0; x < W; x++) if (bayer(x - (((t * 0.5) + i * 9) | 0), y) < md * (1 - Math.abs(y - band[i]) / 3) * (0.5 + 0.5 * Math.sin(x * 0.05 + i))) px(x, y - Math.floor(o.haze * 3), P.cloud, 0.4);
    /* rain rings on the paddies */
    if (k.rain) { st.acc += k.dt * (k.storm ? 14 : 8); while (st.acc >= 1) { st.acc -= 1; if (st.rp.length < 26) st.rp.push({ x: rR(2, 94), y: rR(32, 62), a: 0 }); } }
    for (i = st.rp.length - 1; i >= 0; i--) { var q = st.rp[i]; q.a += k.dt; if (q.a > 1.1) { st.rp.splice(i, 1); continue; } var r = q.a * 5; ering(q.x, q.y, r, r * 0.35, '#e8f4ff', 0.8 * (1 - q.a / 1.1)); if (q.a > 0.35) ering(q.x, q.y, (q.a - 0.35) * 5, (q.a - 0.35) * 1.75, '#e8f4ff', 0.5 * (1 - q.a / 1.1)); }
    if (k.rain) wPrecip(k, 30, 62); else if (k.snow) wPrecip(k, 40, 62); else s.p.length = 0;
    futScene(k, o, 'terrace', 46);
  }
};

/* ---- marsh ---- */
worlds.marsh = {
  name: 'Boardwalk Marsh', how: 'Reeds bend with the wind, rain rings the channel, the lantern reflects in the water',
  draw: function (c, o) {
    var k = wk(c, o), t = k.t, s = k.s, x, y, i, st = c.st.n_marsh || (c.st.n_marsh = { rp: [], acc: 0, ph: rR(0, 6) });
    skyFill(k, 0, 40, 8); wStars(k, 0, 28, 40, 43); wBody(k, 38); wClouds(k, -2);
    var tc = mix(mix('#1f5566', k.sky[2], o.haze * 0.7), '#0f2a34', k.nightF * 0.4);
    for (x = 0; x < W; x++) { var th = 3 + Math.round(2 * Math.sin(x * 0.17 + st.ph) + 1.5 * Math.sin(x * 0.43)) + (hsh(x * 5) > 0.8 ? 1 : 0); vl(x, 38 - th, th + 2, tc); }
    /* water channel winding through y 38-56 */
    var wt = mix(mix(k.sky[2], k.sky[1], 0.35), '#0a2a4a', 0.18 + 0.2 * k.nightF);
    if (k.cloudy) wt = mix(wt, '#586482', 0.3);
    for (x = 0; x < W; x++) {
      var top = 38 + Math.round(2 + 1.6 * Math.sin(x * 0.07 + 1)), bot = 55 + Math.round(1.8 * Math.sin(x * 0.05) );
      for (y = top; y < bot; y++) {
        var col = mix(wt, k.sky[0], clamp((y - top) / 18, 0, 1) * 0.3), sh = hsh(x * 2.3 + y * 13 + Math.floor(t * (1.5 + k.wf * 3)));
        if (sh > (k.cloudy ? 0.97 : 0.92 - k.wf * 0.05)) col = mix(col, '#e8f4ff', 0.28);
        if (k.snow) { col = mix(col, '#d6e8f8', k.sa * 0.85); if (hsh(x + y * 91) > 0.97) col = '#ffffff'; }
        px(x, y, col);
      }
      for (y = bot; y < H; y++) px(x, y, wTone(k, hsh(x * 3 + y) > 0.85 ? '#2a6a50' : '#1f5566'));
      for (y = 36; y < top; y++) px(x, y, tc);
    }
    /* boardwalk + lantern post */
    var bw = mix('#8fa0c0', '#2a3550', 0.25 + 0.3 * k.nightF + (k.cloudy ? 0.1 : 0));
    for (y = 47; y < H; y++) { var hw = Math.round(1 + (y - 47) * 0.36); hl(60 - hw, y, hw * 2 + 1, bw); if (Math.floor(Math.pow((y - 46) / 17, 1.7) * 10) !== Math.floor(Math.pow((y - 47) / 17, 1.7) * 10)) hl(60 - hw, y, hw * 2 + 1, scl(bw, 0.55)); px(60 - hw, y, scl(bw, 0.7)); px(60 + hw, y, scl(bw, 0.7)); }
    vl(60, 31, 17, '#2a3550'); rect(58, 29, 5, 3, '#2a3550'); rect(59, 30, 3, 2, o.lights ? P.glow : '#46506a');
    if (o.lights) { halo(60, 30, 7, P.glow, 0.5); for (y = 49; y < 55; y++) hl(59 + Math.round(Math.sin(t * 2 + y) * 0.8), y, 3, P.glow, 0.5 * (1 - (y - 49) / 6)); }
    /* rings */
    if (k.rain) { st.acc += k.dt * (k.storm ? 12 : 7); while (st.acc >= 1) { st.acc -= 1; if (st.rp.length < 22) st.rp.push({ x: rR(3, 92), y: rR(42, 54), a: 0 }); } }
    for (i = st.rp.length - 1; i >= 0; i--) { var q = st.rp[i]; q.a += k.dt; if (q.a > 1) { st.rp.splice(i, 1); continue; } ering(q.x, q.y, q.a * 5, q.a * 1.7, '#e8f4ff', 0.75 * (1 - q.a)); }
    /* reeds */
    function reeds(x0, x1, seed) {
      for (var rx = x0; rx < x1; rx += 2) {
        var h = 12 + Math.floor(hsh(rx * 1.9 + seed) * 14), lash = k.storm ? Math.sin(t * 7 + rx) * 1.5 : 0, bend = k.wf * 3 + Math.sin(k.sw * 1.3 + rx * 0.4) * k.wf * 1.2 + lash + Math.sin(t * 0.8 + rx) * 0.4;
        var col = hsh(rx + seed) > 0.5 ? '#34c27e' : '#1f5566'; if (k.nightF > 0.3) col = mix(col, '#0f2a34', 0.45);
        bladeLine(rx, 63, 63 - h, bend, h, wTone(k, col), false);
        if (hsh(rx * 3 + seed) > 0.62) { var tx = rx + Math.round(bend), ty = 63 - h + Math.round(Math.sin(t * 1.2 + rx) * 0.6); rect(tx, ty - 1, 2, 3, k.snow ? '#ffffff' : wTone(k, '#7a4a30')); }
        else if (k.snow) px(rx + Math.round(bend), 63 - h, '#ffffff');
      }
    }
    reeds(0, 31, 0); reeds(70, 96, 50);
    wHaze(k, 36, 7, null, 0.8);
    if (k.rain) wPrecip(k, 44, 62); else if (k.snow) wPrecip(k, 46, 62); else s.p.length = 0;
    futScene(k, o, 'marsh', 46);
  }
};

/* ---- aurora ---- */
worlds.aurora = {
  name: 'Taiga Aurora', how: 'Aurora shows below -6 degrees of sun; wind speeds the folds, overcast hides it',
  draw: function (c, o) {
    var k = wk(c, o), t = k.t, s = k.s, x, y, i, st = c.st.n_aurora || (c.st.n_aurora = { ph: rR(0, 20), bs: [] });
    var night = o.tod === 'night', A = clamp((-0.03 - k.el) * 4.5, 0, 1) * (o.wx === 'clear' ? 1 : o.wx === 'snow' ? 0.35 : o.wx === 'storm' ? 0.15 : 0);
    skyFill(k, 0, 50, 8, function (col, tt) { return k.el > 0.3 ? mix(col, '#eef3ff', 0.35) : col; }); wStars(k, 0, 36, 70, 47, 1);
    wBody(k, 40);
    var cor = evOf(c, 'corona'), bo = cor ? 1 + 0.25 * env(cor.p, 0.4, 0.7) : 1, fold = 0.5 + k.wf * 2.5, hz = 1 - o.haze * 0.6;
    if (A > 0.02 || o.wx === 'cloudy') {
      for (x = 0; x < W; x++) {
        var yb = 29 + 4 * Math.sin(x * 0.08 - t * fold * 0.5 + st.ph) + 3 * Math.sin(x * 0.19 + t * fold * 0.35), ray = 0.5 + 0.5 * Math.sin(x * 0.45 + 2.2 * Math.sin(x * 0.07 + t * 0.3 * fold) - t * 2.5 * 0.6);
        var yt = 6 + 3 * Math.sin(x * 0.05 + t * 0.2);
        for (y = Math.floor(yt); y <= yb; y++) {
          var v = Math.max(0, (y - yt) / (yb - yt)), prof = Math.pow(v, 1.6) * (0.4 + 0.6 * ray), zk = ZONE[y * W + x] ? 0.35 : 1, a = A * bo * prof * zk ;
          a = Math.round(a * 6) / 6; if (a < 0.04) continue;
          var col = v > 0.9 ? mix('#e0457b', '#34c27e', 0.3) : mix('#3b82f6', '#34c27e', clamp(v * 1.4, 0, 1));
          if (v > 0.82) col = mix(col, '#e0457b', (v - 0.82) / 0.18 * 0.8);
          col = mix(col, '#8fa0c0', (1 - hz) * 0.8);
          addpx(x, y, col, Math.min(1, a * 1.15));
        }
      }
    }
    if (o.wx === 'cloudy') for (y = 4; y < 38; y++) { var step = Math.floor(y / 5), gcol = mix('#3a4260', '#8a93a8', step / 8 * (0.6 + 0.4 * k.dayF)); for (x = 0; x < W; x++) if (hsh(step * 9 + Math.floor(x / 11) * 0.7) > 0.25) px(x, y, gcol, 0.8); }
    if (k.el > 0.1) for (i = 0; i < 30; i++) { var gx = Math.floor(hsh(i * 3.3) * 94), gy = 4 + Math.floor(hsh(i * 7.7) * 36), tw = Math.max(0, Math.sin(t * 2 + i * 2.1)); if (tw > 0.6) px(gx, gy, '#ffffff', 0.6 * (tw - 0.6) * 2.5); }
    /* snow ground + spruce saw-tooth */
    for (y = 49; y < 51; y++) hl(0, y, W, mix('#d6deef', '#4a5a88', k.nightF * 0.55), 0.6);
    var sc = mix('#1f5566', '#0d2630', k.nightF * 0.6), sn = k.sa > 0.3 || k.el > 0.3 ? '#e8f0ff' : null;
    for (x = 2; x < W + 5; x += 5) pine(x, 50, 8 + Math.floor(hsh(x * 1.3) * 4), sc, null, Math.sin(k.sw + x) * k.wf * 1.5, k.sa > 0.3 ? sn : null);
    /* lodge + chimney smoke */
    rect(72, 44, 14, 6, wTone(k, '#6a4a3a')); for (i = 0; i < 4; i++) hl(71 + i, 41 + i, 16 - 2 * i, wTone(k, '#2a2a3a')); if (sn) for (i = 0; i < 4; i++) hl(71 + i, 40 + i, 16 - 2 * i, '#e8f0ff', 0.9);
    rect(75, 46, 2, 2, o.lights ? P.glow : '#1c2448'); rect(81, 46, 2, 2, o.lights ? P.glow : '#1c2448'); rect(78, 47, 2, 3, '#2a1a1a'); rect(82, 38, 2, 4, '#4a3a3a');
    if (o.lights) { halo(76, 47, 4, P.glow, 0.35); halo(82, 47, 4, P.glow, 0.35); smoke(k, 83, 38, '#c8d0e0'); }
    /* frozen lake mirrors the sky */
    for (y = 51; y < H; y++) hl(0, y, W, mix(mix(k.sky[2], '#1a3a5a', 0.55), '#d6deef', 0.15), 1);
    mirror(k, 40, 51, 0.3, '#2a4a7a', 0.3, 0.8);
    for (y = 52; y < H; y += 3) for (x = 0; x < W; x++) if (hsh(x * 5 + y * 3) > 0.96) px(x, y, '#eef4ff', 0.3);
    for (y = 51; y < H; y++) for (x = 0; x < W; x++) if (!k.cloudy && A < 0.02 && hsh(x + y * 17) > 0.985) px(x, y, '#ffffff', 0.5);
    wHaze(k, 46, 6, null, 0.6);
    if (k.storm) {
      while (st.bs.length < 70) st.bs.push({ x: rR(-30, 100), y: rR(-10, 60) });
      for (i = 0; i < st.bs.length; i++) { var b = st.bs[i]; b.x += 34 * k.dt; b.y += 34 * k.dt; if (b.y > 62 || b.x > 98) { b.x = rR(-40, 60); b.y = rR(-14, 0); } ep(b.x, b.y, '#ffffff', 0.85); ep(b.x - 1, b.y - 1, '#d6deef', 0.5); }
    } else { st.bs.length = 0; if (k.snow) wPrecip(k, 46, 62); else s.p.length = 0; }
    futScene(k, o, 'aurora', 46);
  }
};


/* ================= Random events (mean s, dur s, N = Night-OK, nat = night-native) ================= */
function shootStart(e) { var a = rR(0.3, 0.7), dr = rU() < 0.5 ? 1 : -1; e.x0 = rR(34, 92); e.y0 = rR(3, 14); e.dx = dr * Math.cos(a); e.dy = Math.sin(a); }
function shootDraw(e, refl, hy) {
  var a = Math.sin(Math.PI * clamp(e.p, 0, 1)), i, hx = e.x0 + e.dx * 62 * e.p, hyy = e.y0 + e.dy * 62 * e.p;
  for (i = 0; i < 9; i++) { var tx = hx - e.dx * i * 1.3, ty = hyy - e.dy * i * 1.3, al = a * (1 - i / 9); ep(tx, ty, i === 0 ? '#ffffff' : '#c8d0ff', al); if (refl) ep(tx, hy + (hy - ty) * 0.8, '#c8d0ff', al * 0.4); }
}
function winBlink(e, wins) { var w = wins[0], a = env(e.p, 0.25, 0.75); er(w[0], w[1], 2, 2, w[2] ? P.glow : '#17424f', a); if (w[2]) ehalo(w[0] + 1, w[1] + 1, 3, P.glow, 0.3 * a); }
function wingBird(x, y, up, col, a, w3) { if (w3) { var d = up ? -1 : 1; ep(x - 3, y + d, col, a); ep(x + 3, y + d, col, a); } ebird(x, y, up, col, a); }
function dirOf(e) { e.dir = rU() < 0.5 ? 1 : -1; }
function legFlip(tt, hz) { return Math.floor(tt * hz) % 2 === 0; }
function sunk(q, a, b) { return q.day ? a : (q.dusk ? mix(a, b, 0.5) : b); }

/* ---- Worlds 2 ---- */
EVD.tide = [
  { id: 'swell', mean: 360, dur: 8 },
  { id: 'eddy', mean: 540, dur: 12, start: function (e) { e.cx = rI(26, 88); e.cy = rI(32, 40); } },
  { id: 'glint', mean: 720, dur: 3, ok: function (q) { return q.day; }, start: function (e) { e.y0 = rI(22, 46); e.ph = rR(0, 6); },
    draw: function (e) { var x = 4 + e.p * 120, i; for (i = 0; i < 3; i++) { var xx = x - i; ep(xx, e.y0 + 6 * Math.sin(xx * 0.07 + e.ph), '#fff1dc', 1 - i * 0.28); } } },
  { id: 'moonpool', mean: 1200, dur: 30, night: true, ok: function (q) { return q.night && q.clear; } }
];
EVD.coral = [
  { id: 'bloom', mean: 300, dur: 20, start: function (e, q, c) { var st = c.st.n_coral; e.gx = rI(4, 58); e.gy = rI(10, 26); if (st) gsSeed(st.g, e.gx, e.gy, 1); },
    draw: function (e) { if (e.tt < 3) { var r = 3 + e.tt * 2.2; ering(e.gx * 2 + 1, e.gy * 2 + 1, r, r, '#fff1dc', 0.55 * (1 - e.tt / 3)); } } },
  { id: 'wipe', mean: 1500, dur: 6, draw: function (e, q, c) { var x = 4 + e.p * 120; coralWipe(c, x); vl(Math.round(x), 0, H, '#fff1dc', 0.3); vl(Math.round(x) - 1, 0, H, '#fff1dc', 0.12); vl(Math.round(x) + 1, 0, H, '#fff1dc', 0.12); } },
  { id: 'pulse', mean: 900, dur: 10, ok: function (q) { return q.storm; } }
];
EVD.weave = [
  { id: 'road', mean: 480, dur: 15, start: function (e, q, c) { var st = c.st.n_weave; e.path = st && st.tiles.length ? wvLongest(st) : null; if (!e.path || e.path.pts.length < 6) e.skip = true; },
    draw: function (e, q) {
      var pts = e.path.pts, n = Math.floor(e.p * Math.min(pts.length - 1, 12 * e.dur)), i, a = 1 - smooth01(e.p, 0.88, 1), col = q.night ? '#f0ead0' : '#ffd23f';
      for (i = 0; i <= n; i++) ep(pts[i][0], pts[i][1], col, a * (i > n - 4 ? 1 : 0.85));
      ehalo(pts[n][0], pts[n][1], 2, col, 0.6 * a);
    } },
  { id: 'cascade', mean: 720, dur: 4, ok: function (q) { return q.wind > 10; }, start: function (e) { e.set = {}; },
    draw: function (e, q, c) { var st = c.st.n_weave, n = Math.floor(e.tt / 0.12), i; if (!st) return; for (i = 0; i < st.tiles.length; i++) { var t = st.tiles[i]; if (t.z || t.x >= 96 || e.set[i]) continue; if (((t.x + t.y) >> 3) <= n) { e.set[i] = 1; wvFlip(st, t); } } } },
  { id: 'knot', mean: 1200, dur: 30, night: true,
    start: function (e, q, c) {
      var st = c.st.n_weave; e.tl = []; if (!st) { e.skip = true; return; }
      var map = {}, i, tries = 0; st.tiles.forEach(function (t) { map[t.x + ',' + t.y] = t; });
      while (tries++ < 60 && !e.tl.length) {
        var t0 = rP(st.tiles), s = t0.s, row = [], ok = true, ii, jj; if (t0.x + s * 4 > 96) continue;
        for (jj = 0; jj < 2 && ok; jj++) for (ii = 0; ii < 4 && ok; ii++) { var tt = map[(t0.x + ii * s) + ',' + (t0.y + jj * s)]; if (!tt || tt.s !== s || tt.z) ok = false; else row.push(tt); }
        if (ok) e.tl = row;
      }
      if (!e.tl.length) { e.skip = true; return; }
      var tg = (e.tl[0].x >= 96 ? st.fsty : st.sty) === 'diag' ? [1, 0, 1, 0, 0, 1, 0, 1] : [0, 1, 0, 1, 1, 0, 1, 0];
      e.tg = tg; e.st = st; e.done = [];
    },
    draw: function (e, q, c) {
      var i, st = e.st;
      for (i = 0; i < 8; i++) {
        var t = e.tl[i];
        if (e.p < 0.25) { if (e.p > i / 8 * 0.25 && t.o !== e.tg[i]) wvFlip(st, t); }
        else if (e.p < 0.7) t.hl = 1;
        else { t.hl = 0; if (!e.done[i] && e.p > 0.7 + i / 8 * 0.25) { e.done[i] = 1; if (t.o === e.tg[i]) wvFlip(st, t); } }
      }
    },
    end: function (e) { if (e.tl) e.tl.forEach(function (t) { t.hl = 0; }); } }
];
EVD.flow = [
  { id: 'gust', mean: 420, dur: 5 },
  { id: 'vortex', mean: 900, dur: 20, ok: function (q) { return q.wind < 20; }, start: function (e) { e.x = rI(24, 78); e.y = rI(24, 44); } },
  { id: 'lantern', mean: 1500, dur: 40, night: true, nat: true, ok: function (q) { return q.night || q.lights; }, start: function (e) { e.x = rR(4, 34); e.y = rR(22, 46); } }
];
EVD.lamp = [
  { id: 'merge', mean: 360, dur: 8, start: function (e) { e.a = rI(0, 3); e.b = e.a + 1; } },
  { id: 'bubble', mean: 600, dur: 6, start: function (e) { e.x = rR(66, 90); } },
  { id: 'settle', mean: 1800, dur: 60, night: true, ok: function (q) { return q.night; } }
];
var ALPSPR = { eagle: [[-3, -1], [-2, -1], [-1, 0], [0, 0], [1, 0], [2, -1], [3, -1]] };
EVD.alpine = [
  { id: 'eagle', mean: 540, dur: 25, ok: function (q) { return q.day && q.clear; }, start: function (e) { e.a0 = rR(0, TAU); },
    draw: function (e) { var a = e.a0 + e.tt * 3 / 14, x = 74 + 14 * Math.cos(a), y = 29 + 7 * Math.sin(a), up = Math.floor(e.tt * 4) % 2 === 0, d = up ? -1 : 1, al = env(e.p, 0.1, 0.9), i; ALPSPR.eagle.forEach(function (p) { ep(x + p[0], y + (p[1] === -1 ? d : 0), '#1c1a22', al); }); ep(x, y + 1, '#1c1a22', al); ep(x + 1, y - 1, '#fff1dc', al * 0.8); } },
  { id: 'avalanche', mean: 2400, dur: 6, ok: function (q) { return q.snow; },
    draw: function (e) { var i; for (i = 0; i < 16; i++) { var ph = clamp(e.p * 1.3 - i / 24, 0, 1); if (ph <= 0) continue; ehalo(44 + ph * 14 + (i % 3), 25 + ph * 15 + (i % 4), 1 + Math.round(ph * 3), '#fff1dc', 0.7 * (1 - ph * 0.8)); } } },
  { id: 'marmot', mean: 900, dur: 8, ok: function (q) { return q.day && !q.snow; }, start: function (e) { e.x = rI(22, 62); },
    draw: function (e) { var h = Math.round(env(e.p, 0.15, 0.85) * 4); if (h < 1) return; var look = Math.floor(e.tt * 1.2) % 3 - 1; er(e.x, 49 - h, 3, h, '#8a5a3a'); ep(e.x + 1 + look, 49 - h - 1, '#6a4020'); ep(e.x + 1 + look, 49 - h, '#d8b890'); ep(e.x + look, 49 - h - 1, '#6a4020'); } },
  { id: 'ibex', mean: 1200, dur: 30, night: true, ok: function (q) { return q.dusk; }, start: function (e) { e.x0 = rI(30, 60); dirOf(e); },
    draw: function (e, q) { var x = Math.round(e.x0 + e.dir * e.dur * e.p), y = alpRidge(x) - 4, col = sil(q), al = env(e.p, 0.08, 0.92); esp(['.....#.', '....###', '.#####.', '.#####.', '.#...#.'], { '#': col }, x - 3, y, e.dir < 0, al); } }
];
var TRAIN = ['..####..', '.######.', '########'];
EVD.rail = [
  { id: 'freight', mean: 720, dur: 20, night: true, start: function (e, q, c) { dirOf(e); if (c.s && c.s.nightPlaylist) e.dur = Math.max(e.dur, 50); e.L = 46; },
    draw: function (e, q) {
      var tot = 128 + e.L, x = e.dir > 0 ? -e.L + e.p * (tot + 14) : 128 - e.p * (tot + 14), i, lit = q.night || q.dusk || q.lights;
      for (i = 0; i < 5; i++) {
        var cx = Math.round(e.dir > 0 ? x + (4 - i) * 9 : x + i * 9), w = i === 4 ? 10 : 8; if (e.dir > 0 && i === 0) { }
        if (i === 0) { er(cx, 43, 10, 6, '#1f3a8a'); er(cx + (e.dir > 0 ? 6 : 0), 41, 3, 2, '#1f3a8a'); ep(cx + (e.dir > 0 ? 8 : 1), 45, lit ? P.glow : '#ffe8a0'); }
        else { er(cx, 43, 8, 6, '#3b82f6'); hl(cx, 43, 8, '#6ab0ff'); for (var w2 = 1; w2 < 8; w2 += 3) { ep(cx + w2, 45, lit ? P.glow : '#ffe8a0'); ep(cx + w2 + 1, 45, lit ? P.glow : '#ffe8a0'); } }
        ep(cx + 1, 49, '#10182a'); ep(cx + 6, 49, '#10182a');
      }
    } },
  { id: 'tumble', mean: 600, dur: 10, ok: function (q) { return q.wind > 15; }, start: function (e) { e.x0 = rR(-4, 6); e.rot = 0; },
    draw: function (e) { var x = e.x0 + e.p * 100, y = 48 - Math.abs(Math.sin(e.tt * 5.2)) * 5, a = e.tt * 6; ering(x, y, 2, 2, '#a07a46', 1); ep(x + Math.cos(a), y + Math.sin(a), '#6a4a2a'); ep(x - Math.cos(a), y - Math.sin(a), '#6a4a2a'); } },
  { id: 'heat', mean: 1080, dur: 2, ok: function (q) { return q.storm || q.night; }, start: function (e) { e.cx = rI(6, 56); },
    draw: function (e) {
      var ph = e.tt * 1.5, a = ph < 2 ? 0.5 - 0.5 * Math.cos(ph * TAU) : 0, i, j;
      for (j = 0; j < 5; j++) for (i = 0; i < 18; i++) { var dx = i - 9, dy = j - 2; if (dx * dx / 81 + dy * dy / 6 < 1 && bayer(e.cx + i, 33 + j) < 0.8) { ep(e.cx + i, 33 + j, '#4a5a88', 0.55 * env(e.p, 0.1, 0.9)); ep(e.cx + i, 33 + j, '#b8c4ff', 0.3 * a); } }
    } },
  { id: 'pheasant', mean: 1200, dur: 3, ok: function (q) { return q.day; }, start: function (e) { e.x = rI(20, 60); e.b = [{ vx: rR(9, 14), vy: -rR(9, 13) }, { vx: rR(13, 19), vy: -rR(7, 11) }]; },
    draw: function (e) { e.b.forEach(function (b, i) { var t = e.tt, x = e.x + b.vx * t + i * 3, y = 46 + b.vy * t + 4 * t * t; ebird(x, y, Math.floor(t * 10) % 2 === 0, '#8a5a3a', 1); ep(x + 3, y, '#1f5566'); }); } }
];
EVD.terrace = [
  { id: 'heron', mean: 600, dur: 15, ok: function (q) { return q.day && !q.storm; }, start: function (e, q, c) { e.sx = rI(30, 62); var st = c.st.n_terrace; e.sy = Math.round(terBound(st || { ph: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0] }, 5, e.sx)) + 2; },
    draw: function (e) {
      var x, y, p = e.p, col = '#d6deef', up = Math.floor(e.tt * 2) % 2 === 0;
      if (p < 0.3) { var u = p / 0.3; x = 94 + (e.sx - 94) * u; y = 14 + (e.sy - 9 - 14) * u * u; wingBird(x, y, up, col, 1, true); ep(x + 3, y + 1, '#e0a23a'); }
      else if (p < 0.75) { var hb = Math.floor(e.tt * 1.5) % 2; er(e.sx, e.sy - 4, 3, 2, col); er(e.sx + 2, e.sy - 8 + hb, 1, 4, col); ep(e.sx + 3, e.sy - 8 + hb, '#e0a23a'); ep(e.sx + 1, e.sy - 2, '#5a6a8a'); ep(e.sx + 1, e.sy - 1, '#5a6a8a'); ering(e.sx + 1, e.sy + 1, 2 + (e.tt % 2) * 2, 0.8 + (e.tt % 2), '#e8f4ff', 0.4 * (1 - (e.tt % 2) / 2)); }
      else { var v = (p - 0.75) / 0.25; x = e.sx - v * 60; y = e.sy - 9 - v * 16; wingBird(x, y, up, col, 1, true); ep(x - 3, y + 1, '#e0a23a'); }
    } },
  { id: 'dragonfly', mean: 480, dur: 6, ok: function (q) { return q.day && q.clear; }, start: function (e) { e.pts = [[rR(30, 80), rR(28, 44)]]; for (var i = 0; i < 3; i++) e.pts.push([clamp(e.pts[i][0] + rR(-18, 18), 20, 90), clamp(e.pts[i][1] + rR(-8, 8), 26, 46)]); },
    draw: function (e) { var h = Math.min(2, Math.floor(e.p / 0.22)), u = clamp((e.p - h * 0.22) / 0.06, 0, 1), a = e.pts[h], b = e.pts[Math.min(3, h + 1)], x = a[0] + (b[0] - a[0]) * u, y = a[1] + (b[1] - a[1]) * u + (e.p > 0.66 ? Math.sin(e.tt * 3) * 0.8 : 0), w = Math.floor(e.tt * 12) % 2, al = env(e.p, 0.06, 0.94); er(x - 1, y, 3, 1, '#34c27e', al); ep(x - 2, y - 1 + w, '#d6deef', al * 0.9); ep(x + 2, y - 1 + w, '#d6deef', al * 0.9); } },
  { id: 'firefly', mean: 900, dur: 40, night: true, nat: true, ok: function (q) { return q.night && q.clear; }, start: function (e) { e.f = []; for (var i = 0, n = rI(3, 6); i < n; i++) e.f.push({ x: rR(10, 88), y: rR(30, 58), ph: rR(0, 6), ax: rR(2, 5) }); },
    draw: function (e) { var al = env(e.p, 0.15, 0.85); e.f.forEach(function (f) { var a = 0.3 + 0.25 * Math.sin(e.tt * TAU * 0.5 + f.ph); ep(f.x + Math.sin(e.tt * 0.2 + f.ph) * f.ax, f.y + Math.sin(e.tt * 0.15 + f.ph * 2) * 2, '#e8ff70', a * al); }); } }
];
EVD.marsh = [
  { id: 'duck', mean: 480, dur: 30, night: true, start: function (e) { dirOf(e); e.x0 = e.dir > 0 ? rI(10, 24) : rI(52, 66); e.y = rI(44, 50); },
    draw: function (e, q) {
      var x = e.x0 + e.dir * 45 * e.p, y = e.y, al = env(e.p, 0.06, 0.94), col = q.day ? '#8a5a3a' : sil(q), i;
      for (i = 1; i <= 9; i++) { ep(x - e.dir * i * 1.4, y + 1 + i * 0.35, '#e8f4ff', 0.5 * (1 - i / 9) * al); ep(x - e.dir * i * 1.4, y + 1 - i * 0.35, '#e8f4ff', 0.5 * (1 - i / 9) * al); }
      er(x - 2, y, 5, 2, col, al); ep(x + e.dir * 3, y - 1, q.day ? '#34c27e' : col, al); ep(x + e.dir * 4, y - 1, '#e0a23a', al * (q.day ? 1 : 0)); ep(x - e.dir * 2, y - 1, col, al);
    } },
  { id: 'frog', mean: 360, dur: 2, ok: function (q) { return !q.snow; }, start: function (e) { e.x = rI(22, 90); e.y = rI(42, 52); },
    draw: function (e) { ering(e.x, e.y, e.p * 5.5, e.p * 2, '#e8f4ff', 0.85 * (1 - e.p)); if (e.p < 0.3) ep(e.x, e.y - 1, '#34c27e', 1 - e.p / 0.3); } },
  { id: 'geese', mean: 1200, dur: 15, ok: function (q) { return q.day; }, start: function (e) { dirOf(e); e.y = rR(12, 20); e.o = []; for (var i = 0; i < 7; i++) e.o.push({ dx: -Math.ceil(i / 2) * 4 * e.dir + rR(-0.8, 0.8), dy: (i === 0 ? 0 : (i % 2 ? 1 : -1) * Math.ceil(i / 2) * 2.4) + rR(-0.5, 0.5), ph: rR(0, 6) }); },
    draw: function (e, q) { var lead = e.dir > 0 ? -10 + e.p * 150 : 138 - e.p * 150; e.o.forEach(function (b) { var up = Math.floor(e.tt * 3 + b.ph) % 2 === 0; ebird(lead + b.dx, e.y + b.dy + Math.sin(e.tt * 1.1 + b.ph), up, q.day ? '#2a3550' : sil(q), 1); }); } },
  { id: 'mist', mean: 1800, dur: 45, night: true, ok: function (q) { return q.night && q.haze > 0.3; },
    draw: function (e) { var cx = -30 + e.p * 135, x, y, a = env(e.p, 0.1, 0.9); for (y = 39; y < 55; y++) for (x = 0; x < 95; x++) { var d = (x - cx) / 28; if (d * d < 1 && bayer(x - ((e.tt * 3) | 0), y) < 0.55 * (1 - d * d) * (1 - Math.abs(y - 47) / 9)) ep(x, y, '#c8d4e8', 0.35 * a); } } },
];
EVD.aurora = [
  { id: 'corona', mean: 1200, dur: 30, night: true, ok: function (q) { return q.night && q.clear; } },
  { id: 'fox', mean: 900, dur: 20, start: function (e) { dirOf(e); e.x0 = e.dir > 0 ? rI(2, 12) : rI(70, 92); },
    draw: function (e, q) { var x = Math.round(e.x0 + e.dir * 80 * e.p), y = 47, fl = Math.floor(e.tt * 3) % 2, col = q.night ? '#8a4a2a' : '#d8602a', d = e.dir, al = env(e.p, 0.05, 0.95);
      er(x - 2, y, 5, 2, col, al); er(x + 2 * d, y - 1, 2, 2, col, al); ep(x + 3 * d, y - 1, '#fff1dc', al); er(x - 4 * d, y, 3, 1, col, al); ep(x - 5 * d, y, '#fff1dc', al); ep(x - 2 + fl * 3, y + 2, '#3a2a28', al); ep(x - 1 + fl * 2, y + 2, '#3a2a28', al); } },
  { id: 'moose', mean: 1800, dur: 40, night: true, ok: function (q) { return q.dusk; }, start: function (e) { dirOf(e); e.x0 = e.dir > 0 ? rI(6, 30) : rI(50, 74); },
    draw: function (e, q) { var x = Math.round(e.x0 + e.dir * 40 * e.p), al = env(e.p, 0.06, 0.94); esp(['#.#.......', '###.......', '.##...###.', '.######### ', '..########', '..########', '..#.#..#.#', '..#.#..#.#'], { '#': sil(q) }, x, 44, e.dir < 0, al); } },
  { id: 'sat', mean: 720, dur: 25, night: true, nat: true, ok: function (q) { return q.night && q.clear; }, start: function (e) { e.x0 = rR(2, 14); e.y0 = rR(26, 36); e.s = rR(-0.4, 0.1); },
    draw: function (e) { var x = e.x0 + 4 * e.dur * e.p * 0.96, y = e.y0 + e.s * 4 * e.dur * e.p * 0.4 - e.p * 8; ep(x, y, '#fff1dc', 0.9 * env(e.p, 0.04, 0.96)); } }
];

/* ---- Worlds 1 ---- */
EVD.skyline = [
  { id: 'plane', mean: 480, dur: 20, night: true, ok: function (q) { return !q.storm; }, start: function (e) { dirOf(e); e.y = rI(21, 30); },
    draw: function (e, q) {
      var x = e.dir > 0 ? -6 + e.p * 138 : 134 - e.p * 138, y = e.y, body = q.day ? '#e8eef8' : q.dusk ? '#8a8aa8' : '#2a3560', bl = Math.floor(e.tt * 2) % 2 === 0;
      esp(['....#', '######', '..#..'], { '#': body }, Math.round(x) - 3, Math.round(y) - 1, e.dir < 0, 0.95); if (bl) { ep(Math.round(x), Math.round(y) + 1, '#ff3a3a'); ehalo(Math.round(x), Math.round(y) + 1, 2, '#ff3a3a', 0.5); }
    } },
  { id: 'wins', mean: 240, dur: 1, ok: function (q) { return q.dusk || q.night; }, start: function (e, q) { var bs = SKYLINE.filter(function (b) { return b.t === 'h' && b.x > 2 && b.x < 88; }), b = rP(bs), w = rP(b.wins); var litP = q.lights ? 0.9 : 0.04; e.w = [[b.x + w.x, GY - b.h + w.y, !(w.v < litP)]]; }, draw: function (e) { winBlink(e, e.w); } },
  { id: 'pigeons', mean: 720, dur: 8, ok: function (q) { return q.day; }, start: function (e) { dirOf(e); e.f = mkFlock(7, e.dir > 0 ? -6 : 134, rR(26, 36), e.dir * 15, 0, 5); },
    draw: function (e, q, c) { stepFlock(e.f, c.dt || 0.05, e.dir * 15, Math.sin(e.tt) * 2, 20); e.f.forEach(function (b) { ebird(b.x, b.y, Math.floor(e.tt * 6 + b.ph) % 2 === 0, '#5a6a8a', 1); }); } },
  { id: 'heli', mean: 1800, dur: 25, ok: function (q) { return q.clear; }, start: function (e) { dirOf(e); e.y = rI(22, 30); },
    draw: function (e, q) { var x = Math.round(e.dir > 0 ? -8 + e.p * 142 : 136 - e.p * 142), y = e.y, col = q.day ? '#2a3550' : '#1c2448', d = e.dir;
      er(x - 2, y, 5, 3, col); er(x - 6 * d, y + 1, 4, 1, col); ep(x - 7 * d, y, col); ep(x + 2 * d, y + 1, '#8fa0c0'); vl(x, y - 1, 1, col);
      if (Math.floor(e.tt * 12) % 2 === 0) eline(x - 5, y - 2, x + 5, y - 2, '#8fa0c0', 0.7); else { ep(x - 4, y - 2, '#8fa0c0', 0.6); ep(x + 4, y - 2, '#8fa0c0', 0.6); ep(x, y - 2, '#8fa0c0', 0.6); }
      if (Math.floor(e.tt * 2) % 2 === 0) ep(x - 7 * d, y + 1, '#ff3a3a'); } }
];
EVD.lakeside = [
  { id: 'fish', mean: 420, dur: 2, ok: function (q) { return !q.snow; }, start: function (e) { e.x = rI(12, 88); e.y0 = rI(44, 56); e.dr = rU() < 0.5 ? 1 : -1; },
    draw: function (e) { var y = e.y0 - 7 * Math.sin(Math.PI * e.p), x = e.x + e.dr * 6 * e.p, tilt = Math.cos(Math.PI * e.p); if (e.p < 0.88 && e.p > 0.04) { ep(x, y, '#d6e8f8'); ep(x + e.dr, y - Math.round(tilt * 0.7), '#d6e8f8'); ep(x - e.dr, y + Math.round(tilt * 0.7), '#9ac8e8'); ep(x - 2 * e.dr, y + Math.round(tilt * 1.2), '#9ac8e8'); } if (e.p < 0.15) ering(e.x, e.y0 + 1, e.p * 20, e.p * 7, '#e0f0ff', 0.7); if (e.p > 0.8) ering(x, e.y0 + 1, (e.p - 0.8) * 25, (e.p - 0.8) * 9, '#e0f0ff', 0.7 * (1 - e.p)); } },
  { id: 'loon', mean: 900, dur: 40, night: true, ok: function (q) { return q.day; }, start: function (e) { dirOf(e); e.x0 = e.dir > 0 ? rI(6, 30) : rI(50, 80); e.y = rI(43, 50); },
    draw: function (e, q) { var x = Math.round(e.x0 + e.dir * 40 * e.p), y = e.y, al = env(e.p, 0.06, 0.94), col = q.day ? '#1c2448' : sil(q), d = e.dir; er(x - 3, y, 6, 2, col, al); ep(x + 3 * d, y - 1, col, al); ep(x + 4 * d, y - 2, col, al); ep(x + 5 * d, y - 2, '#c04a3a', al * (q.day ? 1 : 0)); ep(x - 1, y, '#e8f0ff', al * 0.8 * (q.day ? 1 : 0)); er(x - 3, y + 3, 6, 1, col, al * 0.3); } },
  { id: 'canoe', mean: 1500, dur: 60, night: true, ok: function (q) { return q.clear; }, start: function (e) { dirOf(e); e.x0 = e.dir > 0 ? rI(6, 30) : rI(50, 80); e.y = rI(46, 52); },
    draw: function (e, q) { var x = Math.round(e.x0 + e.dir * 38 * e.p), y = e.y, al = env(e.p, 0.04, 0.96); hl(x - 4, y + 1, 9, q.day ? '#7a4a30' : sil(q), al); ep(x - 5, y, q.day ? '#7a4a30' : sil(q), al); ep(x + 5, y, q.day ? '#7a4a30' : sil(q), al); er(x - 1, y - 2, 2, 3, q.day ? '#c04a3a' : sil(q), al); hl(x - 4, y + 2, 9, '#e8f4ff', 0.25 * al); } },
  { id: 'shoot', mean: 1080, dur: 1, nat: true, ok: function (q) { return q.night && q.clear; }, start: shootStart, draw: function (e) { shootDraw(e, true, 38); } }
];
EVD.coast = [
  { id: 'ship', mean: 900, dur: 90, night: true, start: function (e) { dirOf(e); },
    draw: function (e, q) { var x = Math.round(e.dir > 0 ? -10 + e.p * 148 : 138 - e.p * 148), y = 31, lit = q.night || q.dusk, al = env(e.p, 0.03, 0.97), col = q.day ? '#3a4560' : '#1c2448';
      hl(x - 4, y + 1, 9, col, al); ep(x - 5, y, col, al); ep(x + 5, y, col, al); er(x - 1, y - 2, 3, 2, q.day ? '#d6deef' : col, al); ep(x + 3, y - 1, '#c04a3a', al); er(x + 3, y - 2, 1, 2, '#c04a3a', al); if (lit) { ep(x, y - 1, P.glow, al); ep(x - 3, y, P.glow, al * 0.8); ep(x + 2, y, '#ff3a3a', al * 0.8); } } },
  { id: 'gulls', mean: 360, dur: 10, ok: function (q) { return q.day; }, start: function (e) { dirOf(e); e.y = rR(20, 28); },
    draw: function (e) { var x = e.dir > 0 ? -6 + e.p * 138 : 134 - e.p * 138; [[0, 0], [-6 * e.dir, 3]].forEach(function (g, i) { ebird(x + g[0], e.y + g[1] + Math.sin(e.tt + i) * 1.2, Math.floor(e.tt * 3 + i) % 2 === 0, '#f4f6fa', 1); }); } },
  { id: 'spray', mean: 600, dur: 3, ok: function (q) { return q.wind > 15; }, start: function (e) { e.p0 = []; for (var i = 0; i < 16; i++) e.p0.push({ vx: rR(-8, 12), vy: -rR(12, 26), d: rR(0, 0.4) }); },
    draw: function (e) { e.p0.forEach(function (s) { var t = Math.max(0, e.tt - s.d); if (t <= 0) return; var y = 50 + s.vy * t + 16 * t * t; if (y > 52) return; ep(76 + s.vx * t, y, '#ffffff', 0.9 * (1 - t / 2.6)); }); } },
  { id: 'seal', mean: 1200, dur: 12, ok: function (q) { return q.day; }, start: function (e) { e.x = rI(18, 56); },
    draw: function (e) { var h = env(e.p, 0.15, 0.85), bob = Math.sin(e.tt * 1.6) * 0.8, y = 46 - Math.round(h * 2 + bob); if (h < 0.1) return; er(e.x - 1, y, 3, 2, '#5a4a50', h); ep(e.x - 1, y, '#2a2028', h); ep(e.x + 1, y, '#2a2028', h); ep(e.x, y + 1, '#d8c8c0', h * 0.8); ering(e.x, 48, 3 + (e.tt % 3), 1 + (e.tt % 3) * 0.3, '#e0f0ff', 0.4 * h * (1 - (e.tt % 3) / 3)); } }
];
EVD.forest = [
  { id: 'deer', mean: 1200, dur: 25, night: true, ok: function (q) { return q.dusk; }, start: function (e) { dirOf(e); e.x0 = e.dir > 0 ? rI(0, 12) : rI(52, 64); },
    draw: function (e, q) { var x = Math.round(e.x0 + e.dir * 62 * e.p), al = env(e.p, 0.05, 0.95), f = Math.floor(e.tt * 4) % 2, col = sil(q); esp(['......#.#', '.....###.', '.######..', '.######..', f ? '.#.#.#...' : '..#.#.#..'.slice(0, 9)], { '#': col }, x - 4, 53, e.dir < 0, al); ep(x + 3 * e.dir, 53, '#7a5a40', al); } },
  { id: 'owl', mean: 720, dur: 3, night: true, nat: true, ok: function (q) { return q.night; }, start: function (e) { e.x = rI(20, 28); },
    draw: function (e) { var al = env(e.p, 0.1, 0.9), x = e.x, y = 46, closed = (e.tt > 0.6 && e.tt < 1.1) || (e.tt > 1.9 && e.tt < 2.4); er(x, y, 5, 5, '#6a5a50', al); ep(x, y - 1, '#6a5a50', al); ep(x + 4, y - 1, '#6a5a50', al); er(x + 1, y + 1, 1, 1, closed ? '#3a2a28' : '#ffe060', al); er(x + 3, y + 1, 1, 1, closed ? '#3a2a28' : '#ffe060', al); ep(x + 2, y + 2, '#c8a060', al); } },
  { id: 'squirrel', mean: 480, dur: 4, ok: function (q) { return q.day; }, start: function (e) { dirOf(e); e.x0 = e.dir > 0 ? rI(4, 30) : rI(50, 80); },
    draw: function (e, q) { var x = Math.round(e.x0 + e.dir * 48 * e.p), f = Math.floor(e.tt * 8) % 2, d = e.dir; er(x - 1, 58 - f, 3, 2, '#a0602a'); ep(x + 2 * d, 57 - f, '#a0602a'); er(x - 3 * d, 56 - f, 2, 2, '#c8803a'); ep(x - 3 * d, 55 - f, '#c8803a'); ep(x + 1, 60, '#6a3a1a'); } },
  { id: 'leaf', mean: 300, dur: 10, ok: function (q) { return q.wind > 5; }, start: function (e) { e.x = rR(66, 90); e.ph = rR(0, 6); },
    draw: function (e, q) { var y = -2 + e.p * 58, x = e.x + Math.sin(e.tt * 1.3 + e.ph) * 5 + e.tt * q.wf * 6; ep(x, y, '#e0702a'); ep(x + (Math.floor(e.tt * 2) % 2), y + 1, '#c04a1a'); } }
];
EVD.desert = [
  { id: 'hawk', mean: 600, dur: 30, ok: function (q) { return q.day; }, start: function (e) { e.a0 = rR(0, TAU); },
    draw: function (e) { var a = e.a0 + e.tt * 3.6 / 16, x = 70 + 16 * Math.cos(a), y = 24 + 6 * Math.sin(a), up = Math.floor(e.tt * 0.8) % 2 === 0, al = env(e.p, 0.06, 0.94); ebird(x, y, up, '#3a2a22', al); ep(x - 3, y + (up ? -1 : 1), '#3a2a22', al); ep(x + 3, y + (up ? -1 : 1), '#3a2a22', al); ep(x + 2, y + 1, '#c8602a', al); } },
  { id: 'devil', mean: 900, dur: 12, ok: function (q) { return q.day && q.wind >= 8 && q.wind <= 25; }, start: function (e) { dirOf(e); e.x0 = e.dir > 0 ? rI(6, 22) : rI(60, 84); },
    draw: function (e) { var bx = e.x0 + e.dir * 72 * e.p, i, al = env(e.p, 0.1, 0.9); for (i = 0; i < 16; i++) { var h = i * 0.85, ph = e.tt * 7 + i * 0.7, rad = 1 + h * 0.28; ep(bx + Math.sin(ph) * rad + h * 0.2 * e.dir, 59 - h, '#e8c080', al * (0.5 + 0.4 * Math.cos(ph) * 0.5 + 0.1)); ep(bx - Math.sin(ph) * rad * 0.7 + h * 0.2 * e.dir, 59 - h, '#c8a060', al * 0.5); } } },
  { id: 'coyote', mean: 1500, dur: 20, night: true, ok: function (q) { return q.dusk || q.night; }, start: function (e) { e.x = rI(72, 78); },
    draw: function (e, q) { var al = env(e.p, 0.1, 0.9), how = e.p > 0.3 && e.p < 0.7, col = q.night ? '#0a0f20' : '#2a1a2a'; esp(['..........', how ? '......##..' : '.......#..', how ? '.....###..' : '.....###..', '.#######..', '.#######..', '.#.#.#.#..'], { '#': col }, e.x, 22, false, al); ep(e.x - 1, 24, col, al); ep(e.x - 2, 25, col, al); } },
  { id: 'shoot', mean: 900, dur: 1, nat: true, ok: function (q) { return q.night && q.clear; }, start: shootStart, draw: function (e) { shootDraw(e, false); } }
];
EVD.snowvillage = [
  { id: 'sled', mean: 900, dur: 10, ok: function (q) { return q.day; }, start: function (e) { dirOf(e); e.x0 = e.dir > 0 ? rI(0, 24) : rI(60, 84); e.y = rI(57, 60); },
    draw: function (e) { var x = Math.round(e.x0 + e.dir * 60 * e.p), al = env(e.p, 0.04, 0.96), i; for (i = 3; i < 20; i++) ep(x - e.dir * i, e.y + 2, '#b8c8e8', 0.3 * al * (1 - i / 20)); hl(x - 2, e.y + 2, 5, '#c04a3a', al); er(x - 1, e.y - 1, 2, 3, '#3b82f6', al); ep(x, e.y - 2, '#f0d0b0', al); ep(x - 1, e.y - 2, '#e0457b', al); } },
  { id: 'puff', mean: 360, dur: 5, ok: function (q) { return q.lights; },
    draw: function (e, q) { VILL.forEach(function (hs) { if (!hs.ch || hs.x > 90) return; var cx = hs.x + hs.ch - 2, cy = GY - hs.wh - hs.rh - 3, i; for (i = 0; i < 6; i++) { var ph = clamp(e.p * 1.4 - i * 0.12, 0, 1); if (ph <= 0 || ph >= 1) continue; ehalo(cx + q.wf * 18 * ph + Math.sin(i + hs.x) * 1.2, cy - ph * 13, 1 + Math.round(ph * 2), '#dfe6f2', 0.75 * (1 - ph)); } }); } },
  { id: 'bird', mean: 600, dur: 8, ok: function (q) { return q.day; },
    draw: function (e) { var ax = 48, ay = 36, p = e.p, x, y; if (p < 0.25) { var u = p / 0.25; x = 94 + (ax - 94) * u; y = 20 + (ay - 20) * u * u; ebird(x, y, Math.floor(e.tt * 6) % 2 === 0, '#5a6a8a', 1); } else if (p < 0.75) { var hop = Math.floor(e.tt * 2) % 2; er(ax - 1, ay - hop, 3, 2, '#5a6a8a'); ep(ax + 1, ay - hop - 1, '#5a6a8a'); ep(ax + 2, ay - hop - 1, '#e0a23a'); } else { var v = (p - 0.75) / 0.25; ebird(ax + v * 50, ay - 2 - v * 18, Math.floor(e.tt * 6) % 2 === 0, '#5a6a8a', 1); } } },
  { id: 'win', mean: 300, dur: 1, night: true, ok: function (q) { return q.night; }, start: function (e, q) { var hs = rP(VILL.filter(function (v) { return v.x < 88; })); e.w = [[hs.x + 2, GY - hs.wh + 2, !q.lights]]; }, draw: function (e) { winBlink(e, e.w); } }
];
EVD.harbor = [
  { id: 'ferry', mean: 720, dur: 60, night: true, ok: function (q) { return !q.storm; }, start: function (e) { dirOf(e); },
    draw: function (e, q) { var x = Math.round(e.dir > 0 ? -10 + e.p * 148 : 138 - e.p * 148), y = 50, lit = q.night || q.dusk, al = env(e.p, 0.03, 0.97), col = q.day ? '#d6deef' : '#2a3560', hull = q.day ? '#2a3550' : '#10182a', i;
      hl(x - 7, y + 2, 15, hull, al); hl(x - 6, y + 3, 13, hull, al * 0.9); er(x - 4, y - 1, 9, 3, col, al); er(x - 1, y - 3, 4, 2, col, al); er(x + 1, y - 5, 2, 2, '#c04a3a', al);
      for (i = -3; i < 5; i += 2) ep(x + i, y, lit ? P.glow : '#8fa0c0', al); if (lit) { ep(x - 7, y + 1, '#ff3a3a', al); ep(x + 7, y + 1, '#3aff6a', al); hl(x - 6, y + 5, 13, P.glow, 0.15 * al); } hl(x - 6, y + 4, 13, '#e8f4ff', 0.18 * al); } },
  { id: 'cars', mean: 240, dur: 8, start: function (e) { e.c = []; for (var i = 0; i < 6; i++) e.c.push({ s: rR(0, 5), d: i % 2 ? 1 : -1, col: rP(['#e0457b', '#ffd23f', '#3b82f6', '#34c27e', '#d6deef']) }); },
    draw: function (e, q) { e.c.forEach(function (cr) { var t = e.tt - cr.s; if (t < 0) return; var x = cr.d > 0 ? -4 + t * 16 : 130 - t * 16, y = cr.d > 0 ? 38 : 37; if (x < -4 || x > 130) return; hl(Math.round(x), y, 3, cr.col); ep(Math.round(x) + (cr.d > 0 ? 3 : -1), y, q.day ? '#fff0c0' : '#ffffff'); if (!q.day) ehalo(Math.round(x) + (cr.d > 0 ? 4 : -2), y, 2, '#fff0c0', 0.4); }); } },
  { id: 'cormorant', mean: 900, dur: 4, ok: function (q) { return q.day; }, start: function (e) { e.x = rI(20, 60); },
    draw: function (e, q) { var p = e.p, col = '#1c2448'; if (p < 0.35) { var u = p / 0.35; ebird(e.x - 14 + 14 * u, 24 + 20 * u * u, Math.floor(e.tt * 6) % 2 === 0, col, 1); } else if (p < 0.55) { ering(e.x, 45, (p - 0.35) * 25, (p - 0.35) * 8, '#ffffff', 0.8 * (1 - (p - 0.35) / 0.2)); } else if (p > 0.72) { var v = (p - 0.72) / 0.28; er(e.x + 9, 45, 2, 1, col, 1 - v * 0.5); ep(e.x + 11, 44, col, 1 - v * 0.5); ering(e.x + 9, 46, v * 6, v * 2, '#e0f0ff', 0.5 * (1 - v)); } } }
];
EVD.farm = [
  { id: 'tractor', mean: 1500, dur: 40, ok: function (q) { return q.day && !q.rain; }, start: function (e) { dirOf(e); },
    draw: function (e) { var x = Math.round(e.dir > 0 ? -12 + e.p * 128 : 112 - e.p * 128), y = 51, d = e.dir, f = Math.floor(e.tt * 3) % 2; er(x, y - 3, 8, 3, '#c8302a'); er(x + (d > 0 ? 0 : 3), y - 6, 4, 3, '#a02020'); ep(x + (d > 0 ? 1 : 4), y - 5, '#8fc8ff'); er(x - (d > 0 ? 1 : -7), y - 1, 5, 5, '#1a1a22'); ep(x - (d > 0 ? 1 : -7) + 2, y + 1 + f * 0, '#6a6a7a'); er(x + (d > 0 ? 6 : 0), y, 3, 3, '#1a1a22'); ep(x + (d > 0 ? 7 : 1), y + 1, '#6a6a7a'); ep(x + (d > 0 ? 7 : 1), y - 5, '#3a3a42'); } },
  { id: 'cat', mean: 900, dur: 6, start: function (e) { dirOf(e); e.x0 = e.dir > 0 ? rI(24, 40) : rI(48, 56); },
    draw: function (e, q) { var x = Math.round(e.x0 + e.dir * 24 * e.p), al = env(e.p, 0.08, 0.92), col = q.night ? '#2a2a3a' : '#e08a3a', f = Math.floor(e.tt * 4) % 2, d = e.dir; er(x - 1, 49, 4, 2, col, al); er(x + 2 * d, 48, 2, 2, col, al); ep(x + 2 * d, 47, col, al); ep(x - 3 * d, 48 - f, col, al); ep(x - 2 * d, 48 - f, col, al); ep(x - 1, 51, col, al); ep(x + 2, 51, col, al); } },
  { id: 'crows', mean: 600, dur: 10, ok: function (q) { return q.day; }, start: function (e) { dirOf(e); e.y = rR(22, 30); e.o = [[0, 0], [-5, 2], [-3, -3]].map(function (a) { return { dx: a[0] * e.dir, dy: a[1], ph: rR(0, 6) }; }); },
    draw: function (e) { var lead = e.dir > 0 ? -8 + e.p * 120 : 124 - e.p * 120; e.o.forEach(function (b) { ebird(lead + b.dx, e.y + b.dy + Math.sin(e.tt + b.ph), Math.floor(e.tt * 4 + b.ph) % 2 === 0, '#1a1c28', 1); }); } },
  { id: 'owl', mean: 1800, dur: 8, ok: function (q) { return q.night; }, nat: true,
    draw: function (e) { var p = e.p; if (p < 0.2) { er(16, 40, 1, 1, '#ffe060', env(p, 0.05, 0.19)); er(18, 40, 1, 1, '#ffe060', env(p, 0.05, 0.19)); } else { var u = (p - 0.2) / 0.8, x = 17 + u * 80, y = 39 - Math.sin(u * 2.4) * 12 - u * 6; ebird(x, y, Math.floor(e.tt * 3) % 2 === 0, '#d6deef', 0.9); ep(x, y + 1, '#8a7a70', 0.9); } } }
];
EVD.orbit = [
  { id: 'meteor', mean: 480, dur: 1, start: shootStart, draw: function (e) { shootDraw(e, false); } },
  { id: 'sat', mean: 600, dur: 20, night: true, start: function (e) { e.x0 = rR(6, 20); e.y0 = rR(16, 30); e.dy = rR(-0.3, 0.3); },
    draw: function (e) { var x = e.x0 + e.p * e.dur * 4, y = e.y0 + e.dy * e.p * e.dur * 2, a = env(e.p, 0.04, 0.96); ep(x, y, '#ffffff', a); if (Math.floor(e.tt * 1.2) % 4 === 0) { ep(x - 1, y, '#8fa0c0', a * 0.7); ep(x + 1, y, '#8fa0c0', a * 0.7); } } },
  { id: 'thruster', mean: 900, dur: 2, draw: function (e) { var i, a = env(e.p, 0.15, 0.7); for (i = 0; i < 6; i++) { var d = e.p * 7 + i * 1.2; ehalo(4 + d, 30 + Math.sin(i * 2.3) * d * 0.35, 1 + Math.round(d / 4), '#e8f0ff', 0.55 * a * (1 - i / 7)); } } },
  { id: 'lightning', mean: 1200, dur: 2, ok: function (q) { return q.storm; }, start: function (e) { e.x = rI(16, 80); e.y = rI(48, 58); },
    draw: function (e) { var ph = e.tt * 1.5, a = ph < 2 ? 0.5 - 0.5 * Math.cos(ph * TAU) : 0; ehalo(e.x, e.y, 7, '#d8e0ff', 0.3 * a); } },
  { id: 'comet', mean: 3600, dur: 120, night: true, start: function (e) { e.x0 = rR(8, 30); e.y0 = rR(8, 14); },
    draw: function (e) { var x = e.x0 + e.p * 72, y = e.y0 + e.p * 20, a = env(e.p, 0.05, 0.95), i; for (i = 1; i < 13; i++) ep(x - i * 1.0, y - i * 0.28 + (i % 2) * 0.4, '#bfe3ff', a * 0.7 * (1 - i / 13)); ep(x, y, '#ffffff', a); ep(x + 1, y, '#e8f4ff', a * 0.8); } }
];
EVD.reef = [
  { id: 'turtle', mean: 900, dur: 45, night: true, start: function (e) { dirOf(e); e.x0 = e.dir > 0 ? rI(-6, 6) : rI(90, 100); e.y = rI(20, 32); },
    draw: function (e, q) { var x = Math.round(e.x0 + e.dir * 135 * e.p * 0.9), al = env(e.p, 0.04, 0.96), k = q.day ? 1 : 0.55, fl = Math.floor(e.tt) % 2, d = e.dir;
      esp(['..####..', '.######.', '########'], { '#': scl('#3a8a4a', k) }, x - 4, e.y, d < 0, al); hl(x - 3, e.y + 3, 7, scl('#8ac86a', k), al * 0.8); ep(x + 5 * d, e.y + 1, scl('#8ac86a', k), al); ep(x + 6 * d, e.y + 1, scl('#8ac86a', k), al);
      ep(x - 1, e.y + 4 + fl, scl('#8ac86a', k), al); ep(x + 2, e.y - 1 - fl, scl('#8ac86a', k), al); ep(x - 5 * d, e.y + 2, scl('#8ac86a', k), al); } },
  { id: 'school', mean: 360, dur: 12, ok: function (q) { return q.day; }, start: function (e) { dirOf(e); e.f = mkFlock(14, e.dir > 0 ? -8 : 136, rR(20, 38), e.dir * 14, 0, 6); },
    draw: function (e, q, c) { stepFlock(e.f, c.dt || 0.05, e.dir * 14, Math.sin(e.tt * 0.7) * 3, 18); e.f.forEach(function (b) { var d = b.vx >= 0 ? 1 : -1; ep(b.x, b.y, '#ffd060'); ep(b.x + d, b.y, '#ffb030'); ep(b.x - d, b.y - (Math.floor(e.tt * 6 + b.ph) % 2), '#ff7a30'); }); } },
  { id: 'bubbles', mean: 300, dur: 6, start: function (e) { e.x = rI(8, 88); },
    draw: function (e) { var i, a = env(e.p, 0.15, 0.85); for (i = 0; i < 10; i++) { var ph = (e.tt * 0.5 + i / 10) % 1; ep(e.x + Math.sin(ph * 10 + i) * 1.6, 56 - ph * 50, '#d8f8ff', 0.85 * a * (1 - ph * 0.5)); } } },
  { id: 'ray', mean: 1200, dur: 30, night: true, start: function (e) { dirOf(e); e.y = rI(16, 30); e.x0 = e.dir > 0 ? -10 : 105; },
    draw: function (e, q) { var x = Math.round(e.x0 + e.dir * 115 * e.p), fl = Math.floor(e.tt) % 2, al = env(e.p, 0.04, 0.96), col = q.day ? '#2a3a6a' : '#141c3a'; esp(['......#......', '....#####....', fl ? '..#########..' : '###########..', fl ? '###########..' : '..#########..', '.....###.....'], { '#': col }, x - 6, e.y, e.dir < 0, al); hl(x - e.dir * 7, e.y + 3, 5, col, al * 0.8); } },
  { id: 'whale', mean: 2700, dur: 40, ok: function (q) { return q.day; }, start: function (e) { dirOf(e); e.y = rI(5, 12); },
    draw: function (e) { var x = Math.round(e.dir > 0 ? -22 + e.p * 124 : 118 - e.p * 124), al = env(e.p, 0.06, 0.94) * 0.55; esp(['...........####.......', '.......###########.....', '.###############.###...', '######################.', '..##########...........'], { '#': '#2a4a8a' }, x, e.y, e.dir < 0, al); } }
];

/* time/temp/caption overlay stays on top of every world */
var WXN = { clear: 'CLEAR', cloudy: 'CLOUDY', rain: 'RAIN NOW', snow: 'SNOW NOW', storm: 'STORM NOW' };
/* coral, tide, flow, lamp: background softly darkened around the text actually drawn (port: weather.rs) */
var SOFT_DIM = { coral: 1, tide: 1, flow: 1, lamp: 1 }, DIM_MIN = 0.6, DIM_R = 6, DIM_CORNER = 4;
function textBox(x, y, w, h) { return w > 0 ? [x - 1, y - 1, x + w + 1, y + h + 1] : null; }
function stableW(font, str) { return str ? measure(font, String(str).replace(/\d/g, '0')) : 0; }
function softDim(boxes) {
  for (var i = 0; i < W * H; i++) {
    var x = i % W, y = (i / W) | 0, d = DIM_R;
    for (var n = 0; n < boxes.length; n++) {
      var b = boxes[n]; if (!b) continue;
      var xa = b[0], ya = b[1], xb = b[2] - 1, yb = b[3] - 1, r = Math.min(DIM_CORNER, (xb - xa) / 2, (yb - ya) / 2);
      var dx = Math.max(xa + r - x, x - (xb - r), 0), dy = Math.max(ya + r - y, y - (yb - r), 0);
      d = Math.min(d, Math.max(Math.sqrt(dx * dx + dy * dy) - r, 0));
    }
    if (d >= DIM_R) continue;
    var u = 1 - d / DIM_R, k = 1 - (1 - DIM_MIN) * u * u;
    for (var j = i * 3; j < i * 3 + 3; j++) fb[j] = (fb[j] * k + 0.5) | 0;
  }
}
function drawOverlay(c, o, id) {
  var s = c.s, T = TOD[o.tod] || TOD.day, W0 = WX[o.wx] || WX.clear, k = kf(s), tmp = W0.t + T.dt;
  var cap = o.wx === 'clear' && o.fx === 'rain' ? 'RAIN 3PM' : WXN[o.wx];
  var temp = tmp + '°', hl = W0.hl.replace(/H(-?\d+) L(-?\d+)/, function (m, h, l) { return 'H' + (+h + T.dt) + ' L' + (+l + T.dt); });
  if (SOFT_DIM[id]) {
    var rb = function (font, str, y) { var w = stableW(font, str); return textBox(124 - w, y, w, FONTS[font].h); };
    var two = k.lead0 || (k.h12 ? T.hh % 12 || 12 : T.hh) >= 10, ex = k.h12 ? measure('mote', 'PM') : 0, ch = FONTS.slab.h;
    if (k.seconds) { ex = Math.max(ex, measure('glyph', '00')); ch = Math.max(ch, 8 + FONTS.glyph.h); }
    softDim([textBox(4, 4, measure('slab', two ? '00:00' : '0:00') + (ex ? 3 + ex : 0), ch), rb('slab', temp, 4), rb('mote', hl, 22), o.fx ? rb('mote', '+3H', 38) : null, textBox(4, 57, stableW('mote', cap.trim() ? cap : ''), FONTS.mote.h)]);
  } else rect(2, 55, measure('mote', cap) + 4, 9, '#000000', 0.38);
  drawClock(4, 4, T.hh, T.mm, (36 + Math.floor(c.t)) % 60, k, c.t, P.text, { fx: { outline: '#000000' } });
  text('slab', temp, 124, 4, tempColor(tmp), { align: 'r', outline: '#000000' });
  text('mote', hl, 124, 22, P.text, { align: 'r', outline: '#000000' });
  if (o.fx) text('mote', '+3H', 124, 38, P.text2, { align: 'r', outline: '#000000' });
  text('mote', cap, 4, 57, P.text, { outline: '#000000' });
}
function drawWorldById(c, o, id) { worldFrame(c, o, worlds[id] ? id : 'skyline'); }
WORLD_IDS.forEach(function (id) {
  scenes['world:' + id] = {
    nice: 5,
    draw: function (c) { var o = wnorm(c.s); worldFrame(c, o, id); if ((c.opts && c.opts.overlay) || c.s.overlay) drawOverlay(c, o, id); },
    strip: function () { return sampleRows(38, 44); }
  };
});

function tempColor(tc) {
  if (tc <= 0) return P.accent;
  if (tc < 20) return mixLab(P.accent, P.text, tc / 20);
  return mixLab(P.text, P.dusk1, clamp((tc - 20) / 10, 0, 1));
}

/* ---------- S1 weather ---------- */
var WX = {
  clear: { t: 21, cap: 'RAIN 3PM · H21 L12', hl: 'H21 L12' },
  rain: { t: 12, cap: 'RAIN NOW · H17 L9', hl: 'H17 L9' },
  snow: { t: -3, cap: 'SNOW NOW · H-1 L-6', hl: 'H-1 L-6' },
  cloudy: { t: 16, cap: 'CLOUDY', hl: 'H18 L11' },
  storm: { t: 13, cap: 'STORM NOW', hl: 'H16 L10' }
};
scenes.weather = {
  nice: 5,
  draw: function (c) {
    var s = def(c.s, { tod: 'day', wx: 'rain' }), o = wnorm(s);
    drawWorldById(c, o, s.world || 'skyline');
    drawOverlay(c, o, s.world);
  },
  strip: function () { return sampleRows(38, 44); }
};

/* ---------- S2 almanac ---------- */
scenes.almanac = {
  nice: 6,
  draw: function (c) {
    var t = c.t, sky = def(c.s, { tod: 'day' });
    drawWorld(c, { tod: sky.tod, wx: 'clear', body: false, clouds: 1, lit: 0.1 });
    var u0 = 0.58, i, N = 160;
    for (i = 0; i <= N; i++) {
      var u = i / N, x = 6 + u * 115, y = 46 - 36 * Math.sin(PI * u);
      if (i % 3 === 0) px(x, y, u <= u0 ? P.sun : P.structure);
    }
    var sx = Math.round(6 + u0 * 115), sy = Math.round(46 - 36 * Math.sin(PI * u0)), br = 1 + 0.08 * Math.sin(t * TAU / 6);
    disc(sx, sy, 7, P.sun, 0.14 * br); disc(sx, sy, 5, P.sun, 0.26 * br); disc(sx, sy, 3, P.sun); px(sx - 1, sy - 1, '#fff6c0');
    moonDisc(106, 4, 16, 0.29, P.moon, '#3a4a78');
    text('mote', '62%', 114, 22, P.text, { align: 'c', outline: '#000000' });
    text('mote', '6:41', 4, 57, P.text, { outline: '#000000' });
    text('mote', '11H02 +1M', 41, 57, P.sun, { align: 'c', outline: '#000000' });
    text('mote', '17:43', 124, 57, P.text, { align: 'r', outline: '#000000' });
  },
  strip: function () { return sampleRows(38, 44); }
};

/* ---------- S3 calendar ---------- */
scenes.calendar = {
  nice: 5,
  draw: function (c) {
    var s = def(c.s, { min: 42 }), t = c.t, mins = s.min;
    var urg = mins <= 0 ? P.ok : mins <= 15 ? P.warn : P.accent, br = mins <= 15 && mins > 0 ? 1 + 0.08 * Math.sin(t * TAU / 6) : 1;
    var uc = scl(urg, br);
    var dx = 10;
    rect(5 + dx, 9, 36, 52, '#8fa0c0'); rect(4 + dx, 8, 36, 52, P.text);
    rect(4 + dx, 8, 36, 12, uc);
    hl(4 + dx, 59, 36, '#bfc7d8');
    for (var i = 0; i < 3; i++) { var rx = 10 + dx + i * 11; rect(rx, 3, 3, 8, P.structure); vl(rx, 3, 8, P.text2); px(rx + 1, 3, P.text); }
    text('mote', 'THU', 22 + dx, 12, P.text, { align: 'c' });
    text('slab', '17', 22 + dx, 25, '#1c2a78', { align: 'c', bevel: false });
    text('mote', 'DEC', 22 + dx, 46, '#7484a8', { align: 'c' });
    rect(57, 4, 2, 56, uc);
    marquee('glyph', 'Design review', 66, 3, 60, P.text, t);
    marquee('glyph', 'with Priya and the platform team', 66, 13, 60, P.text2, t);
    text('mote', 'STARTS ' + clockSmall(14 * 60 + 30, kf(c.s)), 66, 25, P.text2);
    text('slab', mins <= 0 ? 'NOW' : mins + 'M', 66, 32, uc, { outline: '#000000' });
    text('mote', 'ROOM 2 \u00b7 NEXT', 66, 50, P.text2);
    hl(66, 58, 60, P.structure);
    hl(66, 58, Math.round(60 * clamp(mins / 60, 0, 1)), uc);
  },
  strip: function (c) {
    var m = def(c.s, { min: 42 }).min;
    if (m <= 15) return stripColor(P.warn, 0.45 + 0.4 * (0.5 + 0.5 * Math.sin(c.t * TAU / 6)));
    return stripColor(P.accent, 0.5);
  }
};

/* ---------- S9 air ---------- */
function fanIcon(cx, cy, ang, col) {
  ring(cx, cy, 10, '#8fa0c0', 1, 1);
  for (var k = 0; k < 3; k++) {
    var a = ang + k * TAU / 3;
    polyFill([[cx, cy], [cx + Math.cos(a) * 8.5, cy + Math.sin(a) * 8.5], [cx + Math.cos(a + 0.75) * 7.5, cy + Math.sin(a + 0.75) * 7.5]], col);
  }
  disc(cx, cy, 1, P.text);
}
function pmCol(v) { return v < 12 ? P.ok : v < 35 ? P.warn : P.danger; }
function pmWord(v) { return v < 12 ? 'GOOD' : v < 35 ? 'MODERATE' : 'UNHEALTHY'; }
function miniFan(cx, cy, ang, col) {
  ring(cx, cy, 5, '#4a5a80', 1, 1);
  for (var k = 0; k < 3; k++) {
    var a = ang + k * TAU / 3;
    polyFill([[cx, cy], [cx + Math.cos(a) * 4.6, cy + Math.sin(a) * 4.6], [cx + Math.cos(a + 0.9) * 3.8, cy + Math.sin(a + 0.9) * 3.8]], col);
  }
  px(cx, cy, '#000000');
}
function houseIcon(x, y, tint, dens) {
  polyFill([[x + 8, y], [x + 16, y + 6], [x, y + 6]], '#8fa0c0'); rect(x + 1, y + 6, 14, 6, '#8fa0c0');
  for (var j = 0; j < 4; j++) for (var i = 0; i < 6; i++) px(x + 2 + i, y + 7 + j, bayer(x + 2 + i, y + 7 + j) < dens ? tint : '#14203a');
  rect(x + 10, y + 8, 3, 4, '#3b82f6');
}
scenes.air = {
  nice: 5,
  draw: function (c) {
    var s = def(c.s, { indoor: 48, outdoor: 6, fan: 3, preset: 'Manual', filter: 23 }), pin = s.indoor, pout = s.outdoor, fan = clamp(s.fan, 1, 3), t = c.t, x, y;
    drawWorld(c, { tod: 'day', wx: 'clear', clouds: 2, lit: 0.1 });
    /* outdoor haze over the horizon */
    if (pout >= 6) {
      var oc = pout > 35 ? '#ff8a3d' : '#e8c040', od = clamp(pout / 100, 0.06, 0.7);
      for (y = 22; y < 46; y++) for (x = 0; x < W; x++) if (bayer(x, y) < od * (0.4 + (y - 22) / 24 * 0.9)) px(x, y, oc, 0.5);
    }
    var col = pmCol(pin), ocol = pmCol(pout);
    text('slab', String(pin), 2, 3, col, { outline: '#000000' });
    text('mote', 'PM2.5 IN', 2, 21, P.text, { outline: '#000000' });
    text('glyph', pmWord(pin), 2, 28, col, { outline: '#000000' });
    /* fan */
    var rps = [0.4, 1.0, 2.2][fan - 1], fs = 12, ang = Math.floor(t * fs) * (TAU * rps / fs);
    rect(64 + 2, 2, 60, 22, '#000000', 0.55);
    miniFan(74, 13, ang, P.text);
    text('mote', 'AIRMEGA', 84, 4, P.text2);
    text('mote', String(s.preset).toUpperCase(), 84, 11, s.preset === 'Manual' ? P.accent : P.ok);
    for (var k = 0; k < 3; k++) rect(84 + k * 6, 19 - k, 4, 2 + k, k < fan ? P.text : '#2a3550');
    /* in vs out ground row */
    rect(0, 47, 62, 17, '#000000', 0.5);
    houseIcon(3, 49, col, clamp(pin / 50, 0.1, 0.95));
    text('glyph', 'IN ' + pin, 22, 48, col);
    text('glyph', 'OUT ' + pout, 22, 56, ocol);
    /* filter */
    rect(66, 47, 60, 17, '#000000', 0.5);
    text('mote', 'FILTER', 68, 49, P.text2); text('mote', s.filter + '%', 124, 49, s.filter < 20 ? P.warn : P.text, { align: 'r' });
    rect(68, 56, 56, 4, '#14203a'); rect(68, 56, Math.round(56 * clamp(s.filter / 100, 0, 1)), 4, s.filter < 20 ? P.warn : P.ok);
  },
  strip: function (c) { var s = def(c.s, { indoor: 48, outdoor: 6 }), v = Math.max(s.indoor, s.outdoor); return stripColor(v > 35 ? '#ff8a3d' : v >= 12 ? '#e8c040' : '#34c27e', 0.6); }
};

/* ---------- S10 sentinel ---------- */
var GARAGE = ['....##....', '..######..', '.########.', '.#......#.', '.########.', '.#......#.', '.########.', '.#......#.', '.#......#.', '.#......#.'];
function banner(yo) {
  rect(0, yo, W, 12, P.warn);
  sprite(GARAGE, { '#': '#000000' }, 3, yo + 1);
  text('glyph', 'Garage', 18, yo + 2, '#000000'); text('glyph', 'open 12m', 70, yo + 2, '#000000');
  rect(W - 6, yo + 4, 3, 3, '#000000');
}
function bigIcon(kind, x, y, t, col) {
  var fr = Math.floor(t * 8);
  if (kind === 0) { /* bell */
    var sw = [0, 2, 0, -2][fr % 4];
    disc(x + 16, y + 12, 10, col); rect(x + 6, y + 13, 20, 4, col);
    polyFill([[x + 6, y + 16], [x + 26, y + 16], [x + 30, y + 24], [x + 2, y + 24]], col);
    hl(x + 1, y + 25, 30, col); hl(x + 1, y + 26, 30, col); disc(x + 16 + sw, y + 30, 2, col);
    rect(x + 14, y + 1, 4, 3, col);
    vl(x + 10, y + 8, 12, '#000000', 0.35);
    arc(x + 16, y + 14, 15, PI * 1.05, PI * 1.35, col, 0.8); arc(x + 16, y + 14, 15, -PI * 0.35, -PI * 0.05, col, 0.8);
  } else if (kind === 1) { /* droplet */
    polyFill([[x + 16, y + 1], [x + 25, y + 16], [x + 7, y + 16]], col); disc(x + 16, y + 20, 10, col);
    arc(x + 16, y + 20, 7, PI * 0.55, PI * 0.95, '#000000', 0.45, 2); px(x + 11, y + 15, '#ffffff', 0.9); px(x + 11, y + 16, '#ffffff', 0.9);
  } else { /* battery with bolt */
    rect(x + 1, y + 7, 26, 20, col); rect(x + 3, y + 9, 22, 16, '#000000'); rect(x + 27, y + 13, 4, 8, col);
    var lvl = 1 + (fr >> 2) % 2; rect(x + 5, y + 11, 5 * lvl, 12, col, 0.9);
    polyFill([[x + 17, y + 9], [x + 10, y + 18], [x + 15, y + 18], [x + 13, y + 25], [x + 22, y + 15], [x + 17, y + 15]], '#000000');
    px(x + 18, y + 10, col);
  }
}
var P0S = [{ a: 'Alarm', b: 'triggered', k: 0 }, { a: 'Leak', b: 'Basement', k: 1 }, { a: 'On battery', b: 'Grid lost', k: 2 }];
var WINICON_OLD = ['..########..', '.#........#.', '.#.##..##.#.', '.#.##..##.#.', '.#........#.', '.#.##..##.#.', '.#.##..##.#.', '.#........#.', '.##########.'];
var WINICON = ['############', '#....##....#', '#....##....#', '#....##....#', '############', '#....##....#', '#....##....#', '#....##....#', '############'];
var GAR2 = ['..............', '..############', '.##..........#', '.#############', '.#...........#', '.#############', '.#.....#.....#', '.#.....#.....#', '.#.....#.....#', '.#.....#.....#'];
scenes.sentinel = {
  nice: 8,
  draw: function (c) {
    var t = c.t, cyc = 18, ph = t % cyc, n = Math.floor(t / cyc);
    c.st.sub = c.st.sub || {};
    if (ph < 6) {
      scenes.weather.draw({ t: t, dt: c.dt, s: { tod: 'day', wx: 'clear' }, st: c.st.sub });
      dimAll(0.55);
      var yo = ph < 0.25 ? -12 + 12 * ease(ph / 0.25) : ph > 5.75 ? -12 * ease((ph - 5.75) / 0.25) : 0;
      banner(Math.round(yo));
    } else if (ph < 12) {
      var p = ph - 6, pu = 0.8 + 0.2 * (0.5 + 0.5 * Math.sin(p * TAU - PI / 2)), k = P0S[n % 3];
      rect(0, 0, W, H, scl(P.danger, pu));
      bigIcon(k.k, 16, 16, p, P.text);
      text('glyph', k.a, 66, 10, P.text); text('glyph', k.b, 66, 21, P.text);
      text('mote', 'SINCE', 66, 34, P.text);
      text('slab', fmtTime(134 + p), 66, 41, P.text, { outline: '#000000' });
      blockResolve(p / 0.9);
    } else {
      var q = ph - 12;
      text('mote', 'HOME DIGEST', 4, 3, P.text2);
      [{ ic: GAR2, w: 14, a: '23M', b: 'GARAGE', x: 4, cw: 58 }, { ic: WINICON, w: 12, a: 'BR', b: 'WINDOW', x: 66, cw: 28 }, { ic: WINICON, w: 12, a: 'KT', b: 'WINDOW', x: 96, cw: 28 }].forEach(function (it, i) {
        var x0 = it.x, cw = it.cw, bob = (Math.floor(q * 2) + i) % 2, wide = cw > 40, mx = wide ? x0 + 32 : x0 + (cw >> 1);
        rect(x0, 12, cw, 46, '#14203a'); hl(x0 + 1, 12, cw - 2, P.structure); hl(x0 + 1, 57, cw - 2, P.structure); vl(x0, 13, 44, P.structure); vl(x0 + cw - 1, 13, 44, P.structure);
        sprite(it.ic, { '#': i === 0 ? P.warn : P.text2 }, wide ? x0 + 10 : x0 + (cw >> 1) - (it.w >> 1), wide ? 28 + bob : 18 + bob);
        text('mote', it.a, mx, 38, P.text, { align: wide ? 'l' : 'c' });
        text('mote', it.b, mx, 47, P.text2, { align: wide ? 'l' : 'c' });
        px(x0 + cw - 4, 15, P.warn); px(x0 + cw - 3, 15, P.warn); px(x0 + cw - 4, 16, P.warn); px(x0 + cw - 3, 16, P.warn);
      });
    }
  },
  strip: function (c) {
    var ph = c.t % 18;
    if (ph >= 6 && ph < 12) return stripColor(P.danger, 0.3 + 0.7 * (0.5 + 0.5 * Math.sin((ph - 6) * TAU - PI / 2)));
    if (ph < 6) return stripFill(function (i) { return (i < 3 || i >= STRIPN - 3) ? C(P.warn) : [0, 0, 0]; });
    return stripColor(P.warn, 0.12);
  }
};

/* ---------- shared helpers ---------- */
function breath(t) { return 1 + 0.08 * Math.sin(t * TAU / 6); }
function cdist(i, j) { return Math.sqrt(i * i + j * j); }
var CLOTH = [{ c: '#ff7a3d', w: 4, h: 3 }, { c: '#e0457b', w: 3, h: 3 }, { c: '#3b82f6', w: 4, h: 2 }, { c: '#fff1dc', w: 3, h: 2 }, { c: '#34c27e', w: 4, h: 3 }];
function clothAt(i, x, y, a) { var q = CLOTH[i % 5]; rect(Math.round(x - q.w / 2), Math.round(y - q.h / 2), q.w, q.h, q.c, a); px(Math.round(x - q.w / 2), Math.round(y - q.h / 2), '#ffffff', 0.35); }
function inDrum(cx, cy, R, x, y) { return cdist(x - cx, y - cy) <= R; }

/* washer drum interior */
function washDrum(cx, cy, R, lvl, spin, t, done) {
  var i, j, tq = Math.floor(t * 12) / 12;
  disc(cx, cy, R, '#14224a');
  if (!done) {
    var surf = cy + R - 2 * R * lvl;
    for (j = -R; j <= R; j++) for (i = -R; i <= R; i++) {
      if (cdist(i, j) > R + 0.3) continue;
      var y = cy + j, ys = surf + Math.sin((cx + i) * 0.6 + t * 3) * 0.9;
      if (y > ys) px(cx + i, y, y < ys + 1.6 ? '#7ab8ff' : (y < ys + 5 ? '#2a6adf' : '#1d4fc0'));
    }
    for (i = 0; i < 9; i++) {
      var bx = cx + Math.sin(t * 1.3 + i * 2.1) * R * 0.6, by = cy + R - ((t * 7 + i * 6.5) % Math.max(4, 2 * R * lvl));
      if (inDrum(cx, cy, R - 1, bx, by) && by > surf) px(bx, by, '#d6f0ff', 0.9);
    }
    for (i = 0; i < 5; i++) {
      var x, yy;
      if (spin) { var a = i * TAU / 5 + tq * 9; x = cx + Math.cos(a) * (R - 3); yy = cy + Math.sin(a) * (R - 3); clothAt(i, x, yy);
        arc(cx, cy, R - 3, a - 0.9, a - 0.15, CLOTH[i].c, 0.45, 2); }
      else { var aa = PI / 2 + 1.25 * Math.sin(tq * 0.9 + i * 1.3), rr = R * (0.45 + 0.28 * Math.abs(Math.cos(i * 2.1))); x = cx + Math.cos(aa) * rr; yy = cy + Math.sin(aa) * rr; clothAt(i, x, yy); }
    }
    if (spin) { for (i = 0; i < 24; i++) { var sa = i * TAU / 24 + tq * 14; px(cx + Math.cos(sa) * (R - 1), cy + Math.sin(sa) * (R - 1), '#bcd8ff', 0.5); } }
  }
  arc(cx, cy, R - 2, PI * 1.05, PI * 1.45, '#ffffff', 0.4, 1);
}
function segRing(cx, cy, r, prog, col, doneCol, t) {
  var n = 32, full = prog >= 1;
  for (var i = 0; i < n; i++) {
    var a0 = -PI / 2 + i * TAU / n + 0.025, a1 = a0 + TAU / n - 0.05, on = i < Math.floor(prog * n) || full, cur = i === Math.floor(prog * n) && !full;
    var cc = full ? doneCol : on ? scl(col, breath(t)) : cur ? scl(col, 0.45 + 0.4 * (0.5 + 0.5 * Math.sin(t * TAU / 2))) : P.structure;
    arc(cx, cy, r, a0, a1, cc, 1, 2);
  }
}
function sparkles(cx, cy, t0, t, k) {
  k = k || 1;
  var p = ((t - t0) % 4) / 1.4;
  if (p > 1) return;
  var rr = rng(9);
  for (var i = 0; i < 12; i++) {
    var a = rr() * TAU, sp = (14 + rr() * 22) * k, x = Math.round(cx + Math.cos(a) * sp * ease(p)), y = Math.round(cy + Math.sin(a) * sp * ease(p)), al = 1 - p, col = i % 3 ? P.sun : '#ffffff';
    px(x, y, col, al);
    if (i % 2 === 0) { px(x - 1, y, col, al * 0.6); px(x + 1, y, col, al * 0.6); px(x, y - 1, col, al * 0.6); px(x, y + 1, col, al * 0.6); }
  }
}
function chassis(body, panel, led) {
  rect(2, 1, 60, 62, body); [[2, 1], [61, 1], [2, 62], [61, 62]].forEach(function (p) { px(p[0], p[1], '#000000'); });
  rect(2, 1, 60, 10, panel); [[2, 1], [61, 1]].forEach(function (p) { px(p[0], p[1], '#000000'); });
  hl(3, 11, 58, scl(panel, 0.7));
  disc(9, 6, 2, '#14203a'); px(9, 4, P.text);
  rect(17, 3, 22, 6, '#14203a'); hl(17, 3, 22, '#2a3550');
  disc(54, 6, 1, led); hl(47, 8, 4, '#14203a'); hl(44, 6, 2, '#14203a');
}

/* ---------- S4 washer ---------- */
var PROG = {
  autosoak30: { name: 'Autosoak 30', steps: [['WASH', 3], ['SOAK', 12], ['WASH', 3], ['SOAK', 12], ['WASH', 15], ['RINSE', 15], ['SPIN', 10]] },
  cottonsMed: { name: 'Cottons Medium', steps: [['WASH', 11], ['RINSE', 14], ['SPIN', 10]] }
};
function progTotal(p) { var n = 0; p.steps.forEach(function (s) { n += s[1]; }); return n; }
function portholeWasher(cx, cy, t, st, done) {
  ring(cx, cy, 11, '#8fa0c0', 1, 2);
  washDrum(cx, cy, 9, 0.42, false, t, done);
  if (done) {
    var p = ease((t - st.doneT) / 1.1), dcx = cx - 10 * p, rx = Math.max(2, Math.round(11 - 9 * p));
    for (var j = -10; j <= 10; j++) for (var i = -rx; i <= rx; i++) {
      var q = (i / rx) * (i / rx) + (j / 10) * (j / 10);
      if (q > 1) continue;
      if (q > 0.6) px(dcx + i, cy + j, '#fff1dc'); else if (p < 0.9) px(dcx + i, cy + j, '#9fc6ff', 0.3);
    }
  }
}
/* program timeline: segments proportional to duration, 1px gaps. el/known/done drive fill; unknown = indeterminate bar */
function timeline(x0, w, y, h, steps, el, done, t, o) {
  var n = steps.length, tot = 0, i, cum = 0, col = done ? o.doneCol : o.col, sc;
  steps.forEach(function (s) { tot += s[1]; });
  sc = (w - (n - 1)) / tot;
  var br = mix(col, '#ffffff', 0.12 + 0.2 * (0.5 + 0.5 * Math.sin(t * TAU / 2.4)));
  for (i = 0; i < n; i++) {
    var a = x0 + Math.round(cum * sc) + i, b = x0 + Math.round((cum + steps[i][1]) * sc) + i, sw = b - a, s0 = cum, s1 = cum + steps[i][1], past = done || el >= s1, cur = !past && el > s0;
    cum = s1;
    if (past) rect(a, y, sw, h, col);
    else {
      hl(a, y, sw, P.structure); hl(a, y + h - 1, sw, P.structure); vl(a, y, h, P.structure); vl(a + sw - 1, y, h, P.structure);
      if (cur) {
        var fw = Math.max(1, Math.min(sw, Math.round((el - s0) / (s1 - s0) * sw)));
        rect(a, y, fw, h, br);
        vl(a + Math.min(fw, sw - 1), y - 3, 3, P.text);
      }
    }
    if (o.labels) {
      var nm = steps[i][0], lw = measure('mote', nm);
      if (lw > sw) { nm = nm.charAt(0); lw = measure('mote', nm); }
      var lx = a + ((sw - lw) >> 1);
      if (lx <= 63 && lx + lw >= 65) { nm = nm.charAt(0); lw = measure('mote', nm); lx = a + ((sw - lw) >> 1); if (lx <= 63 && lx + lw >= 65) lw = sw + 1; }
      if (lw <= sw) text('mote', nm, lx, y + h + 1, past || cur ? P.text2 : '#667391');
    }
  }
}
function indeterminate(x0, w, y, h, el, t, col) {
  var fw = Math.min(w, Math.round(el / 70 * w)), x;
  hl(x0, y, w, P.structure); hl(x0, y + h - 1, w, P.structure); vl(x0, y, h, P.structure); vl(x0 + w - 1, y, h, P.structure);
  for (x = x0 + fw; x < x0 + w - 1; x++) for (var j = 1; j < h - 1; j++) if ((x + j) % 3 === 0) px(x, y + j, P.structure, 0.7);
  rect(x0, y, fw, h, scl(col, 0.45));
  vl(x0 + Math.min(Math.max(fw - 1, 0), w - 1), y - 3, 3, P.text2);
}
function washState(c) {
  var s = def(c.s, { program: 'autosoak30', elapsed: 20, known: true, done: false }), pg = PROG[s.program] || PROG.autosoak30, tot = progTotal(pg), done = !!s.done;
  var el = done ? tot : clamp(s.elapsed, 0, tot), known = !!s.known || done;
  return { pg: pg, tot: tot, done: done, el: el, known: known, rem: tot - el };
}
scenes.washer = {
  nice: 5,
  draw: function (c) {
    var S = washState(c), k = kf(c.s), t = c.t, st = c.st, pg = S.pg, done = S.done, known = S.known, el = S.el, rem = S.rem;
    if (done && st.doneT === undefined) st.doneT = t;
    if (!done) st.doneT = undefined;
    var fin = 20 * 60 + 15, finTxt = known ? 'DONE ' + clockSmall(fin, k) : 'DONE ?';
    if (done) sparkles(13, 13, st.doneT, t, 0.55);
    portholeWasher(13, 13, t, st, done);
    text('glyph', known ? pg.name : 'Detecting', 66, 3, known ? P.text : P.text2);
    if (done) {
      text('slab', 'DONE', 30, 14, P.ok, { outline: '#000000' });
      text('mote', 'DOOR OPEN', 66, 33, P.text2);
    } else if (!known) {
      text('slab', String(Math.floor(el)), 30, 14, P.text2, { outline: '#000000' });
      text('mote', 'MIN IN', 30, 33, P.text2);
      text('mote', 'ELAPSED', 66, 16, P.text2);
    } else if (rem < 1) {
      text('slab', '<1', 30, 14, P.text, { outline: '#000000' });
      text('mote', 'MIN LEFT', 30, 33, P.text2); text('mote', 'FINISHING', 66, 16, P.ok);
    } else {
      text('slab', String(Math.round(rem)), 30, 14, P.text, { outline: '#000000' });
      text('mote', 'MIN LEFT', 30, 33, P.text2);
      var cs = 0, nm = '';
      pg.steps.forEach(function (s) { if (!nm && el < cs + s[1]) nm = s[0]; cs += s[1]; });
      text('mote', 'NOW ' + nm, 66, 16, P.accent);
    }
    if (known) timeline(3, 122, 44, 6, pg.steps, el, done, t, { col: P.accent, doneCol: P.ok, labels: true });
    else indeterminate(3, 122, 44, 6, el, t, P.accent);
    text('mote', done ? S.tot + 'M TOTAL' : known ? Math.floor(el) + 'M IN' : 'LOCKS IN ~12M', 3, 57, P.text2);
    text('mote', finTxt, 125, 57, done ? P.ok : P.text, { align: 'r' });
  },
  strip: function (c) {
    var S = washState(c), t = c.t, u0 = S.known ? S.el / S.tot : Math.min(1, S.el / 70);
    if (S.done) {
      var ph = t % 12; if (ph < 4.5) { var pos = ((ph % 1.5) / 1.5) * (STRIPN + 8) - 4; return stripFill(function (i) { var d = pos - i; return d >= 0 && d < 8 ? scl(P.ok, 1 - d / 8) : scl(P.ok, 0.08); }); }
      return stripColor(P.ok, 0.4 + 0.3 * (0.5 + 0.5 * Math.sin(t * TAU / 6)));
    }
    return stripFill(function (i, u) { return u <= u0 ? scl(P.accent, S.known ? 1 : 0.45) : scl(P.accent, 0.12); });
  }
};

/* ---------- S5 dryer ---------- */
function dryDrum(cx, cy, R, t) {
  var i, j;
  for (j = -R; j <= R; j++) for (i = -R; i <= R; i++) {
    if (cdist(i, j) > R + 0.3) continue;
    var f = (j + R) / (2 * R), col = grad([[0, '#ff7a3d'], [1, '#e0457b']], f, 6);
    var sh = Math.sin((i + Math.round(Math.sin(j * 0.8 + t * 5) * 1.5)) * 0.55 + j * 0.35 - t * 4);
    if (sh > 0.82) col = mix(col, '#ffc080', 0.55);
    px(cx + i, cy + j, col);
  }
  var sx = cx - 0.57 * (R - 3), sy = cy - 0.82 * (R - 3), ex = cx + 0.5 * (R - 3), ey = cy + 0.87 * (R - 3), tq = Math.floor(t * 12) / 12;
  for (i = 0; i < 5; i++) {
    var ph = (tq / 2.4 + i / 5) % 1, x, y;
    if (ph < 0.62) { var a = lerp(100, 235, ph / 0.62) * PI / 180; x = cx + Math.cos(a) * (R - 3); y = cy + Math.sin(a) * (R - 3); }
    else { var u = (ph - 0.62) / 0.38; x = lerp(sx, ex, u); y = sy + (ey - sy) * u * u; }
    clothAt(i, x, y);
  }
  arc(cx, cy, R - 2, PI * 1.05, PI * 1.45, '#ffffff', 0.35, 1);
}
function portholeDryer(cx, cy, t) { ring(cx, cy, 11, '#e0457b', 1, 2); dryDrum(cx, cy, 9, t); }
/* typical-run bar: solid to elapsed, remaining hatched; tick at head */
function typicalBar(x0, w, y, h, el, tot, t, label) {
  var fw = Math.min(w, Math.round(el / tot * w)), x, j, rw = w - fw;
  var br = mix(P.dusk1, '#ffffff', 0.1 + 0.18 * (0.5 + 0.5 * Math.sin(t * TAU / 2.4)));
  rect(x0, y, fw, h, br);
  if (rw > 0) {
    hl(x0 + fw, y, rw, '#6a3a4a'); hl(x0 + fw, y + h - 1, rw, '#6a3a4a'); vl(x0 + w - 1, y, h, '#6a3a4a');
    for (x = x0 + fw; x < x0 + w - 1; x++) for (j = 1; j < h - 1; j++) if ((x + j) % 3 === 0) px(x, y + j, '#8a4a55');
    if (label) { var lw = measure('mote', 'TYPICAL'); if (lw <= rw) text('mote', 'TYPICAL', x0 + fw + ((rw - lw) >> 1), y + h + 1, P.text2); else text('mote', 'TYPICAL', x0 + w - lw, y + h + 1, P.text2); }
  }
  vl(x0 + Math.min(Math.max(fw - 1, 0), w - 1), y - 3, 3, P.text);
}
function dryerSingle(c) {
  var t = c.t, el = 38 + Math.floor(t / 60);
  portholeDryer(13, 13, t);
  text('glyph', 'Dryer', 30, 3, P.text);
  var w0 = text('slab', String(el), 30, 14, P.text, { outline: '#000000' });
  text('mote', 'MIN', 30 + w0 + 3, 18, P.text2);
  text('mote', 'RUNNING', 30, 33, P.dusk1); text('mote', 'NO ETA', 66, 33, P.text2);
  typicalBar(3, 122, 44, 6, el, 60, t, true);
  text('mote', el + 'M IN', 3, 57, P.text2);
  text('mote', 'AVG 60M', 125, 57, P.text2, { align: 'r' });
}
function dryerSplit(c) {
  var t = c.t, k = kf(c.s), pg = PROG.autosoak30, el = 20, rem = progTotal(pg) - el;
  vl(63, 4, 56, P.structure, 0.6);
  portholeWasher(13, 13, t, {}, false);
  var w0 = text('slab', String(rem), 30, 6, P.text, { outline: '#000000' });
  var ux = Math.min(30 + w0 + 3, 48);
  text('mote', 'MIN', ux, 12, P.text2); text('mote', 'LEFT', ux, 18, P.text2);
  timeline(3, 58, 36, 4, pg.steps, el, false, t, { col: P.accent, doneCol: P.ok, labels: false });
  text('mote', 'WASH', 3, 45, P.accent); text('mote', 'AUTOSOAK 30', 3, 51, P.text2); text('mote', 'DONE ' + clockSmall(20 * 60 + 15, k), 3, 57, P.text2);
  var dl = 38 + Math.floor(t / 60);
  portholeDryer(77, 13, t);
  var w1 = text('slab', String(dl), 94, 6, P.text, { outline: '#000000' });
  text('mote', 'MIN', 94 + w1 + 3, 12, P.text2); text('mote', 'IN', 94 + w1 + 3, 18, P.text2);
  typicalBar(67, 58, 36, 4, dl, 60, t, false);
  text('mote', 'DRY', 67, 45, P.dusk1); text('mote', 'TYPICAL 60M', 67, 51, P.text2); text('mote', 'NO ETA', 67, 57, P.text2);
}
scenes.dryer = {
  nice: 3,
  draw: function (c) {
    var ph = c.t % 16, st = c.st, v = c.s && c.s.view;
    st.a = st.a || new Uint8Array(W * H * 3); st.b = st.b || new Uint8Array(W * H * 3);
    if (v === 'single') { dryerSingle(c); return; }
    if (v === 'split') { dryerSplit(c); return; }
    if (ph < 7.5 || (ph >= 8 && ph < 15.5)) { (ph < 8 ? dryerSingle : dryerSplit)(c); return; }
    var first = ph < 8 ? dryerSingle : dryerSplit, second = ph < 8 ? dryerSplit : dryerSingle;
    renderTo(st.a, function () { clr(); first(c); });
    renderTo(st.b, function () { clr(); second(c); });
    dissolve(st.a, st.b, (ph < 8 ? ph - 7.5 : ph - 15.5) / 0.5);
  },
  strip: function (c) {
    var ph = c.t % 16, split = ph >= 8;
    if (split) return stripFill(function (i, u) { return u < 0.5 ? scl(P.accent, 0.6) : scl(P.dusk1, 0.6); });
    var u0 = Math.min(1, (38 + c.t / 60) / 60);
    return stripFill(function (i, u) { return u <= u0 ? scl(P.dusk1, 0.8) : scl(P.dusk1, 0.1); });
  }
};

/* ---------- S6 printer ---------- */
/* c.s (all optional): { state: prepare|printing|paused|finish|failed, progress (%), eta (s), layer, layers,
   nozzle, bed (Celsius), stage, error, unit: 'c'|'f' }; null shows a dash. */
function vaseHW(v) { v = clamp(v, 0, 1); var h = 5 + 13.5 * Math.sin(PI * Math.pow(clamp(v * 0.9 + 0.04, 0, 1), 0.75)) * (1 - 0.12 * v); if (v < 0.06) h += 1.5; return Math.round(h); }
function hmText(sec) { var m = Math.min(5999, Math.max(0, Math.floor(sec / 60))); return Math.floor(m / 60) + ':' + p2(m % 60); }
function dispTemp(cv, unit) { return cv === null ? '--' : String(Math.round(unit === 'f' ? cv * 9 / 5 + 32 : cv)); }
scenes.printer = {
  nice: 6,
  draw: function (c) {
    var s = def(c.s, { state: 'printing', progress: 62 }), t = c.t, cx = 28, y0 = 14, y1 = 54, y, x;
    var st = s.state, run = st === 'printing', fin = st === 'finish', bad = st === 'failed', hold = st === 'paused', prep = st === 'prepare';
    var prog = clamp(s.progress === null ? 0 : s.progress, 0, 100), pr = prog / 100;
    if (s.eta === undefined) s.eta = Math.round((1 - pr) * 238) * 60;
    if (s.layers === undefined) s.layers = 310;
    if (s.layer === undefined) s.layer = Math.round(pr * 310);
    if (s.nozzle === undefined) s.nozzle = 215;
    if (s.bed === undefined) s.bed = 60;
    for (x = 4; x < 56; x += 4) px(x, 54, '#14203a');
    var layerY = y1 - Math.round(pr * 40);
    for (y = y0; y <= y1; y++) {
      var hw = vaseHW((y - y0) / 40);
      if (y >= layerY) {
        var base = grad([[0, '#e0457b'], [1, '#ff7a3d']], (y - y0) / 40, 6);
        for (x = cx - hw; x <= cx + hw; x++) px(x, y, (y % 2 === 0) ? scl(base, 0.84) : base);
        px(cx - hw, y, mix(base, '#ffffff', 0.25));
        if (y === layerY && run) { var pu = 0.6 + 0.4 * (0.5 + 0.5 * Math.sin(t * TAU)); for (x = cx - hw; x <= cx + hw; x++) px(x, y, mix('#ff7a3d', '#ffe0a0', pu)); }
      } else { px(cx - hw, y, '#2a3550'); px(cx + hw, y, '#2a3550'); if (y % 4 === 0) hl(cx - hw, y, 2 * hw + 1, '#2a3550', 0.35); }
    }
    rect(4, 55, 48, 2, '#2a3550'); hl(4, 55, 48, '#8fa0c0'); rect(6, 57, 3, 3, '#2a3550'); rect(47, 57, 3, 3, '#2a3550');
    vl(3, 11, 44, '#2a3550'); vl(53, 11, 44, '#2a3550');
    hl(2, 10, 52, '#8fa0c0'); hl(2, 11, 52, '#2a3550');
    var hwL = vaseHW((layerY - y0) / 40), tq = run ? Math.floor(t * 12) / 12 : 0.25 / 0.55, nx = Math.round(cx + hwL * (tri(tq * 0.55) * 2 - 1));
    for (y = 13; y < layerY - 4; y += 2) px(nx, y, '#8fa0c0', 0.8);
    rect(nx - 3, 9, 7, 4, '#8fa0c0'); hl(nx - 3, 12, 7, '#6b7ca0');
    sprite(['#####', '.###.', '..#..'], { '#': '#bfc9e0' }, nx - 2, layerY - 4);
    disc(nx, layerY - 1, 2, '#ff7a3d', run ? 0.35 : 0.15); px(nx, layerY - 1, '#ffe0a0'); px(nx, layerY, '#fff1dc');
    if (run && Math.floor(t * 10) % 2) px(nx + (Math.floor(t * 7) % 3) - 1, layerY + 1, '#ffd23f');
    text('mote', fin || bad ? 'PRINT' : hold ? 'PAUSED' : prep ? 'PREPARING' : 'ETA', 70, 4, hold ? P.warn : prep ? P.accent : P.text2);
    if (fin) text('slab', 'DONE', 70, 11, P.ok, { outline: '#000000' });
    else if (bad) text('glyph', 'FAILED', 70, 14, P.danger);
    else text('slab', s.eta === null ? '-:--' : hmText(s.eta), 70, 11, P.text, { outline: '#000000' });
    text('mote', 'L' + (s.layer === null ? '--' : Math.round(s.layer)) + (s.layers === null ? '' : '/' + Math.round(s.layers)), 70, 30, P.text);
    if (prep && s.stage) marquee('mote', s.stage, 70, 38, 54, P.dusk1, t);
    else if (bad && s.error) marquee('mote', s.error, 70, 38, 54, P.danger, t);
    else text('mote', 'N' + dispTemp(s.nozzle, s.unit) + ' B' + dispTemp(s.bed, s.unit), 70, 38, P.dusk1);
    var pc = fin ? P.ok : bad ? P.danger : hold ? P.warn : P.accent;
    text('glyph', Math.round(prog) + '%', 70, 46, pc);
    hl(70, 58, 54, P.structure); hl(70, 58, Math.round(54 * pr), pc);
  },
  strip: function (c) {
    var s = def(c.s, { state: 'printing', progress: 62 }), p = clamp((s.progress || 0) / 100, 0, 1);
    if (s.state === 'finish') return stripColor(P.ok, 0.4);
    if (s.state === 'failed') return stripColor(P.danger, 0.5);
    var col = s.state === 'paused' ? P.warn : s.state === 'prepare' ? P.accent : P.dusk1;
    return stripFill(function (i, u) { return u <= p ? C(col) : scl(col, 0.1); });
  }
};

/* ---------- S7 vacuum ---------- */
/* c.s (all optional): { state: cleaning|returning|docked|idle|paused|error, activity: charging|emptying|washing_mop|
   going_wash|segment, battery (%), area (m2), min (clean minutes), progress (% coverage), room, error }.
   Without `state` the demo cycle runs (clean 25 s, return to the dock 5 s). */
var ROBOT = ['.gggg.', 'gggggg', 'gg##gg', 'gggggg', 'gggggg', '.gggg.'];
function vacWord(state, act, err) {
  if (state === 'error' || err) return ['ERROR', P.warn];
  if (act === 'emptying') return ['EMPTYING', P.accent];
  if (act === 'washing_mop' || act === 'going_wash') return ['MOP WASH', P.accent];
  if (state === 'returning') return ['RETURNING', P.warn];
  if (state === 'cleaning') return ['CLEANING', P.ok];
  if (state === 'paused') return ['PAUSED', P.warn];
  if (act === 'charging') return ['CHARGING', P.text2];
  return [state === 'docked' ? 'DOCKED' : 'IDLE', P.text2];
}
scenes.vacuum = {
  nice: 12,
  draw: function (c) {
    var s = c.s || {}, t = c.t, cyc = 30, ph = t % cyc, adock = ph >= 25, ap = adock ? 0.9 : 0.12 + 0.78 * (ph / 25), LN = 10, LW = 76, TOT = LN * (LW + 6);
    var legacy = s.state === undefined, state = legacy ? (adock ? 'returning' : 'cleaning') : s.state, act = s.activity || null;
    var p = (s.progress !== undefined && s.progress !== null) ? clamp(s.progress / 100, 0, 1) : state === 'cleaning' ? ap : state === 'returning' ? 0.9 : 0;
    var dock = state === 'returning';
    rect(0, 0, 88, 64, P.structure); rect(0, 0, 88, 1, '#8fa0c0', 0.5); vl(0, 0, 64, '#8fa0c0', 0.5); vl(87, 0, 64, '#8fa0c0', 0.5); hl(0, 63, 88, '#8fa0c0', 0.5);
    var len = p * TOT, i, rx = 6, ry = 5;
    for (i = 0; i < LN; i++) {
      var yc = 5 + 6 * i, cov = clamp(len - i * (LW + 6), 0, LW), x0 = i % 2 === 0 ? 6 : 6 + LW - cov;
      if (cov > 0) rect(x0 - 3 + (i % 2 === 0 ? 0 : 3), yc - 2, cov + 3, 6, '#3c4a6e');
      if (len >= i * (LW + 6) && len < (i + 1) * (LW + 6)) {
        var w = len - i * (LW + 6);
        if (w <= LW) { rx = i % 2 === 0 ? 6 + w : 6 + LW - w; ry = yc; } else { rx = i % 2 === 0 ? 6 + LW : 6; ry = yc + (w - LW); }
      }
    }
    rect(60, 1, 26, 7, '#1f5566'); rect(61, 2, 24, 3, '#2a6a80'); rect(64, 52, 18, 9, '#1f5566'); rect(65, 53, 16, 7, '#2a6a80'); rect(2, 28, 6, 12, '#1f5566');
    rect(1, 56, 8, 7, P.ok, 0.85); px(4, 58, '#000000'); px(5, 59, '#000000'); px(4, 60, '#000000');
    if (state === 'docked') { rx = 5; ry = 59; }
    if (dock) {
      var ax = Math.floor(rx), ay = Math.floor(ry), k = 0, sx;
      for (sx = ax; sx > 5; sx--) { if ((sx + Math.floor(t * 8)) % 3 === 0) px(sx, ay + 4, P.text); }
      for (var sy = ay + 4; sy < 58; sy++) { if ((sy + Math.floor(t * 8)) % 3 === 0) px(6, sy, P.text); }
    }
    var rt = Math.floor(t * 8) % 2;
    sprite(ROBOT, { g: P.text, '#': rt ? '#3b82f6' : '#6fb4ff' }, Math.round(rx) - 3, Math.round(ry) - 3);
    var bat = s.battery === undefined ? 0.82 - p * 0.28 : s.battery === null ? null : clamp(s.battery / 100, 0, 1);
    var seg = bat === null ? 0 : Math.ceil(bat * 5), bc = seg >= 3 ? P.ok : P.warn;
    rect(92, 4, 22, 10, '#8fa0c0'); rect(93, 5, 20, 8, '#14203a'); rect(114, 7, 2, 4, '#8fa0c0');
    for (i = 0; i < 5; i++) if (i < seg) rect(94 + i * 4, 6, 3, 6, bc);
    text('mote', 'BAT ' + (bat === null ? '--' : Math.round(bat * 100) + '%'), 92, 17, P.text2);
    var area = s.area === undefined ? Math.round(p * 31) : s.area === null ? null : Math.min(999, Math.round(s.area));
    var ax0 = area !== null && area >= 100 ? 89 : 92;
    var wd = text('slab', area === null ? '--' : String(area), ax0, 25, P.text, { outline: '#000000' });
    var tight = ax0 === 89;
    text('glyph', 'm', ax0 + wd + (tight ? 1 : 2), 33, P.text2); text('mote', '2', ax0 + wd + (tight ? 7 : 9), 33, P.text2);
    var wv = vacWord(state, act, s.error);
    marquee('mote', wv[0], 92, 44, 33, wv[1], t);
    var mins = s.min === undefined ? Math.round(p * 1560) / 60 : s.min, mm = mins === null ? null : Math.min(5999, Math.max(0, Math.floor(mins)));
    text('mote', mm === null ? '-:--' : Math.floor(mm / 60) + ':' + p2(mm % 60), 92, 51, P.text2);
    if (s.error) marquee('mote', s.error, 92, 58, 33, P.warn, t);
    else if (s.room) marquee('mote', s.room, 92, 58, 33, P.text2, t);
  },
  strip: function (c) {
    var s = c.s || {}, bad = s.state === 'error' || !!s.error, col = bad ? P.warn : P.ok;
    var pos = tri(c.t / 4) * (STRIPN - 1);
    return stripFill(function (i) { var d = Math.abs(i - pos); return d < 3 ? scl(col, 1 - d / 3) : scl(col, 0.05); });
  }
};

/* ---------- S8 energy ---------- */
function iconGrid(x, y, col) {
  var P_ = { t: col, y: P.warn };
  sprite(['.......tt.......', '......t..t......', '.......tt.......', '..yttttttttttty.', '.......tt.......', '......t..t......', '.yttttttttttttty', '......tttt......', '.....t.tt.t.....', '.....t....t.....', '....t..tt..t....', '....t.t..t.t....', '...t..t..t..t...', '...t.t....t.t...', '..t...t..t...t..', '..tt.tt..tt.tt..'], P_, x, y);
}
function iconHouse(x, y, glow) {
  polyFill([[x + 8, y + 0], [x + 16, y + 8], [x, y + 8]], '#e0457b'); rect(x + 11, y + 1, 2, 4, '#e0457b');
  rect(x + 2, y + 8, 12, 8, '#8fa0c0'); rect(x + 7, y + 11, 3, 5, '#3b82f6'); rect(x + 3, y + 9, 3, 3, glow); rect(x + 11, y + 9, 2, 2, glow);
}
function iconUps(x, y, lvl, col, pulse) {
  rect(x + 5, y, 6, 3, '#8fa0c0'); rect(x + 2, y + 3, 12, 13, '#8fa0c0'); rect(x + 3, y + 4, 10, 11, '#14203a');
  var h = Math.round(11 * lvl); rect(x + 3, y + 15 - h, 10, h, col, pulse); hl(x + 3, y + 8, 10, '#14203a'); hl(x + 3, y + 11, 10, '#14203a');
}
var CHART = (function () { var r = rng(3), out = [], h; for (h = 0; h < 48; h++) { var hr = h / 2, v = 260 + 380 * Math.exp(-Math.pow((hr - 7.5) / 1.3, 2)) + 820 * Math.exp(-Math.pow((hr - 19) / 2, 2)) + 150 * Math.exp(-Math.pow((hr - 13) / 2, 2)) + r() * 90; out.push(v); } out[47] = 640; return out; })();
var ESEG = [
  { k: 's1', col: '#3b82f6', lab: ['S1', 'S'] },
  { k: 's2', col: '#7a6cf0', lab: ['S2', 'S'] },
  { k: 'dk', col: '#ff7a3d', lab: ['DSK', 'D'] },
  { k: 'lab', col: '#2fb8c0', lab: ['LAB', 'L'] },
  { k: 'app', col: '#ffd23f', lab: ['APP', 'AP', 'A'] }
];
var EUPS = [['SH', 0], ['S1', 33], ['S2', 30], ['W1', 12], ['W2', 9]];
function eState(mode) {
  var dk = mode === 'peak' ? 900 : 220, r = { s1: 542, s2: 303, dk: dk, lab: 273, app: 109 };
  r.tot = r.s1 + r.s2 + r.dk + r.lab + r.app; return r;
}
scenes.energy = {
  nice: 5,
  draw: function (c) {
    var mode = def(c.s, { mode: 'normal' }).mode, t = c.t, E = eState(mode), out = mode === 'outage', tot = E.tot, i, x, y;
    var col = tot < 1600 ? P.ok : tot < 2500 ? P.warn : P.danger, dim = out ? 0.4 : 1;
    var kw = tot >= 1000, big = kw ? (tot / 1000).toFixed(2) : String(tot);
    var tw = text('slab', big, 2, 2, col, { outline: '#000000' });
    text('glyph', kw ? 'KW' : 'W', 2 + tw + 3, 9, P.text2);
    /* pole icon + bus */
    var pc = out ? '#3a4660' : P.text2;
    vl(69, 4, 11, pc); hl(66, 5, 7, pc); hl(67, 8, 5, pc); px(66, 6, pc); px(72, 6, pc);
    var BX0 = 74, BX1 = 125, BY = 15;
    hl(BX0, BY, BX1 - BX0 + 1, out ? '#1a2238' : '#3a4a70'); hl(70, BY, 4, out ? '#1a2238' : '#3a4a70');
    /* stacked bar */
    var BXA = 2, BW = 124, BYA = 24, BH = 11, order = ESEG, edges = [], acc = 0, nrg = tot;
    for (i = 0; i < order.length; i++) { var w0 = Math.round(BW * acc / nrg); acc += E[order[i].k]; edges.push([BXA + w0, BXA + Math.round(BW * acc / nrg)]); }
    for (i = 0; i < order.length; i++) {
      var x0 = edges[i][0], x1 = edges[i][1] - (i < order.length - 1 ? 1 : 0), sc = scl(order[i].col, 0.9 * dim);
      rect(x0, BYA, x1 - x0, BH, sc); hl(x0, BYA, x1 - x0, scl(order[i].col, 1.0 * dim)); hl(x0, BYA + BH - 1, x1 - x0, scl(order[i].col, 0.55 * dim));
      /* label under segment, never straddling the panel seam */
      var sw = x1 - x0, opts = order[i].lab.slice(), lab = null, lx = 0;
      opts.unshift(order[i].lab[0] + ' ' + E[order[i].k]);
      for (var o = 0; o < opts.length && lab === null; o++) {
        var lw = measure('mote', opts[o]), cands = [x0 + ((sw - lw) >> 1), 63 - lw, 65];
        for (var q2 = 0; q2 < 3; q2++) { var cx0 = cands[q2]; if (cx0 >= x0 && cx0 + lw <= x1 && !(cx0 <= 63 && cx0 + lw >= 65)) { lab = opts[o]; lx = cx0; break; } }
      }
      if (lab) text('mote', lab, lx, BYA + BH + 2, scl(order[i].col, 0.95));
      if (i < order.length - 1) vl(x1, BYA, BH, '#000000');
      /* drop conduit from the bus */
      var dx = Math.round((x0 + x1) / 2);
      if (dx >= 63 && dx <= 64) dx = 65; if (dx < BX0 - 4) { /* left segments tap in via the bus start */ }
      if (!out && dx >= BX0) { vl(dx, BY + 1, BYA - BY - 1, '#3a4a70'); }
    }
    if (!out) {
      var lg = Math.log(Math.max(50, tot) / 50) / Math.LN10, n = Math.round(3 + 4 * lg), sp = 14 + 14 * lg, L = BX1 - BX0;
      for (i = 0; i < n; i++) { var ps = (t * sp + i * L / n) % L; px(BX0 + ps, BY, col); px(BX0 + ps - 1, BY, col, 0.45); }
      for (i = 0; i < order.length; i++) {
        var dxx = Math.round((edges[i][0] + edges[i][1]) / 2); if (dxx >= 63 && dxx <= 64) dxx = 65;
        if (dxx < BX0) continue;
        var q = (t * (8 + 8 * lg) + i * 3.3) % 8; px(dxx, BY + 1 + q, col); px(dxx, BY + q, col, 0.45);
      }
    } else {
      text('mote', 'ON BATTERY', 84, 3, P.warn); text('mote', 'SH 24M  SRV 9M', 74, 9, P.warn);
    }
    /* 24h sparkline */
    var base = CHART.map(function (v) { return v + 750; }); base[47] = tot;
    for (x = 0; x < 128; x++) {
      var f = x / 127 * 46, i0 = Math.floor(f), v = lerp(base[i0], base[Math.min(47, i0 + 1)], f - i0), hh = Math.round(clamp(v / 2600, 0, 1) * 7) + 1;
      for (var j = 0; j < hh; j++) px(x, 50 - j, j === hh - 1 ? '#6a8ad0' : '#1c2a78');
    }
    vl(127, 43, 8, P.text, 0.45 + 0.4 * (0.5 + 0.5 * Math.sin(t * TAU / 3)));
    /* UPS row */
    var XS = [4, 24, 44, 74, 94], blink = (t % 1) < 0.5;
    for (i = 0; i < 5; i++) {
      var u = EUPS[i], bx = XS[i], onb = out && i < 3, lvl = onb ? 0.7 - ((t % 30) / 30) * 0.3 : 1, bc = onb ? (blink ? P.warn : '#6a4a10') : P.ok;
      text('mote', u[0], bx + 5, 52, onb ? P.warn : P.text2, { align: 'c' });
      rect(bx, 57, 10, 6, onb ? bc : '#8fa0c0'); rect(bx + 1, 58, 8, 4, '#14203a'); rect(bx + 10, 59, 1, 2, onb ? bc : '#8fa0c0');
      rect(bx + 1, 58, Math.max(1, Math.round(8 * lvl)), 4, bc);
      vl(bx + 12, 62 - Math.max(0, Math.round(5 * u[1] / 50)), Math.max(1, Math.round(5 * u[1] / 50)), onb ? P.warn : P.text2);
    }
    text('mote', out ? 'BAT' : 'OK', 113, 57, out ? P.warn : P.ok);
  },
  strip: function (c) {
    var mode = def(c.s, { mode: 'normal' }).mode, out = mode === 'outage', tot = eState(mode).tot, col = out ? P.warn : (tot < 1600 ? P.ok : tot < 2500 ? P.warn : P.danger), sp = (14 + tot / 100) * 0.9;
    var o = stripFill(function () { return [0, 0, 0]; });
    if (out) { var b = 0.3 + 0.5 * ((c.t % 1) < 0.5 ? 1 : 0); for (var q = 0; q < STRIPN; q++) o[q] = scl(col, b * 0.4); return o; }
    for (var k = 0; k < 3; k++) {
      var head = ((c.t * sp / 2 + k * STRIPN / 3) % STRIPN + STRIPN) % STRIPN;
      for (var d = 0; d < 7; d++) { var idx = Math.round(head - d); idx = (idx % STRIPN + STRIPN) % STRIPN; o[idx] = scl(col, 1 - d / 7); }
    }
    return o;
  }
};

/* ---------- procedural art (no real images) ---------- */
function vnoise(seed) {
  var r = rng(seed), tbl = []; for (var i = 0; i < 256; i++) tbl.push(r());
  return function (x) { var i = Math.floor(x), f = x - i, a = tbl[i & 255], b = tbl[(i + 1) & 255], s = f * f * (3 - 2 * f); return a + (b - a) * s; };
}
function fbm(n, x) { return n(x) * 0.55 + n(x * 2.1 + 7) * 0.3 + n(x * 4.3 + 3) * 0.15; }
function genAlbum() {
  var S = 56, d = new Float32Array(S * S * 3), x, y, k = 0, i;
  for (y = 0; y < S; y++) for (x = 0; x < S; x++) {
    var col, hz = 35;
    if (y < hz) {
      col = grad([[0, '#1a1060'], [0.45, '#6a2a9a'], [0.75, '#e0457b'], [1, '#ff9a3d']], y / hz);
      var dd = cdist(x - 28, y - 27);
      if (dd < 14) { var sy = y - 27; if (!(sy > 0 && ((sy + 1) % 4) < (sy / 5))) col = grad([[0, '#ffd23f'], [1, '#ff4f8a']], (y - 13) / 28); }
      var ridge = 29 + 4 * Math.sin(x * 0.27 + 1) + 3 * Math.sin(x * 0.63) + Math.abs(x - 28) * 0.08;
      if (y > ridge) col = mix('#1a0e4a', '#3a1a7a', (y - ridge) / 10);
      if (y < 12 && ((x * 7 + y * 13) % 29) === 0) col = '#fff1dc';
    } else {
      col = grad([[0, '#3a1a7a'], [1, '#12083a']], (y - hz) / (S - hz));
      var refl = Math.abs(x - 28) < 14 - (y - hz) * 0.45 && ((y - hz) % 3 !== 2);
      if (refl) col = mix(col, '#ff7a8a', 0.55 - (y - hz) * 0.02);
      if ((y - hz) % 7 === 3 && x % 2 === 0) col = mix(col, '#a02a8a', 0.5);
    }
    var c = C(col);
    d[k++] = c[0]; d[k++] = c[1]; d[k++] = c[2];
  }
  /* saturation +15% and S-curve */
  for (i = 0; i < S * S; i++) {
    var r = d[i * 3], g = d[i * 3 + 1], b = d[i * 3 + 2], l = 0.3 * r + 0.59 * g + 0.11 * b;
    var ch = [r, g, b].map(function (v) { v = l + (v - l) * 1.15; v = clamp(v / 255, 0, 1); v = v * v * (3 - 2 * v) * 0.6 + v * 0.4; return clamp(v * 255, 0, 255); });
    d[i * 3] = ch[0]; d[i * 3 + 1] = ch[1]; d[i * 3 + 2] = ch[2];
  }
  /* k-means 16 */
  var K = 16, cent = [], j, it;
  cent.push([d[0], d[1], d[2]]);
  while (cent.length < K) {
    var best = -1, bd = -1;
    for (i = 0; i < S * S; i += 3) { var m = 1e9; for (j = 0; j < cent.length; j++) { var q = Math.pow(d[i * 3] - cent[j][0], 2) + Math.pow(d[i * 3 + 1] - cent[j][1], 2) + Math.pow(d[i * 3 + 2] - cent[j][2], 2); if (q < m) m = q; } if (m > bd) { bd = m; best = i; } }
    cent.push([d[best * 3], d[best * 3 + 1], d[best * 3 + 2]]);
  }
  for (it = 0; it < 6; it++) {
    var sums = cent.map(function () { return [0, 0, 0, 0]; });
    for (i = 0; i < S * S; i++) {
      var bi = 0, bq = 1e9;
      for (j = 0; j < K; j++) { var q2 = Math.pow(d[i * 3] - cent[j][0], 2) + Math.pow(d[i * 3 + 1] - cent[j][1], 2) + Math.pow(d[i * 3 + 2] - cent[j][2], 2); if (q2 < bq) { bq = q2; bi = j; } }
      sums[bi][0] += d[i * 3]; sums[bi][1] += d[i * 3 + 1]; sums[bi][2] += d[i * 3 + 2]; sums[bi][3]++;
    }
    for (j = 0; j < K; j++) if (sums[j][3]) cent[j] = [sums[j][0] / sums[j][3], sums[j][1] / sums[j][3], sums[j][2] / sums[j][3]];
  }
  var pal = cent.map(function (c) { return c.map(Math.round); });
  /* Bayer 0.35 dither + near-black snap */
  var out = new Uint8Array(S * S * 3);
  for (y = 0; y < S; y++) for (x = 0; x < S; x++) {
    var o = (bayer(x, y) - 0.5) * 0.35 * 70, p = (y * S + x) * 3, bj = 0, bd2 = 1e9;
    for (j = 0; j < K; j++) { var e = Math.pow(d[p] + o - pal[j][0], 2) + Math.pow(d[p + 1] + o - pal[j][1], 2) + Math.pow(d[p + 2] + o - pal[j][2], 2); if (e < bd2) { bd2 = e; bj = j; } }
    var pc = pal[bj]; if (Math.max(pc[0], pc[1], pc[2]) < 0x30) pc = [0, 0, 0];
    out[p] = pc[0]; out[p + 1] = pc[1]; out[p + 2] = pc[2];
  }
  var bright = null, sat = null, dark = null, bl = -1, bs = -1, dl = 1e9;
  pal.forEach(function (c) {
    var l = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2], ch = Math.max(c[0], c[1], c[2]) - Math.min(c[0], c[1], c[2]);
    if (l > bl) { bl = l; bright = c; }
    if (ch > bs && l > 60) { bs = ch; sat = c; }
    if (l < dl && Math.max(c[0], c[1], c[2]) >= 0x30) { dl = l; dark = c; }
  });
  return { d: out, S: S, bright: mix(bright, '#fff1dc', 0.35), sat: sat, dark: dark, pal: pal };
}
var MASTER = ['#2a3550', '#1f5566', '#173f4d', '#14224a', '#1c2a78', '#3a2a7a', '#26358a', '#5a3a8a', '#a04a8a', '#e0457b', '#ff7a3d', '#ffb070', '#ffd23f', '#fff1dc', '#d6deef', '#8fa0c0',
  '#7484a8', '#bfe3ff', '#86c4ff', '#4aa3ff', '#3b82f6', '#6fb4ff', '#34c27e', '#1f7a5a', '#2a8a8a', '#4a4ab0', '#ef5350', '#e0a23a', '#f0ead0', '#3c4a6e', '#1a6a5a', '#6b7ca0'];
function photoLake() {
  var n1 = vnoise(21), n2 = vnoise(33), n3 = vnoise(47);
  function sky(u, v) {
    var col = grad([[0, '#2f55c0'], [0.5, '#7fb0f0'], [1, '#ffcf9c']], v / 0.62);
    var sd = cdist((u - 0.3) * 2, (v - 0.55)); col = mix(col, '#ffd9a8', clamp(0.55 - sd * 0.8, 0, 0.55));
    var cl = n3(u * 9 + 2) * 0.6 + n1(v * 30) * 0.4; if (v > 0.1 && v < 0.34 && cl > 0.62) col = mix(col, '#ffffff', 0.45 * (cl - 0.62) * 3);
    return col;
  }
  function land(u, v) {
    var col = sky(u, v), big = 0.13 + Math.abs(u - 0.64) * 0.9, r1 = Math.min(0.26 + 0.14 * fbm(n1, u * 4 + 1.3), big + 0.05 * n2(u * 30));
    var r2 = 0.45 + 0.07 * fbm(n2, u * 6 + 4), r3 = 0.55 + 0.025 * n3(u * 25) + 0.018 * Math.abs(Math.sin(u * 170));
    if (v > r1) {
      var lit = u < 0.64 ? 0 : 1, snow = v < r1 + 0.07 + 0.05 * n2(u * 40);
      col = snow ? (lit ? '#c8d4f0' : '#fff1dc') : mix(lit ? '#4a5a98' : '#8a8ac0', '#3a4a88', clamp((v - r1) * 3, 0, 1));
    }
    if (v > r2) col = mix('#3a6a88', '#1f5a68', clamp((v - r2) * 6, 0, 1));
    if (v > r3) col = mix('#1a5a58', '#103a44', clamp((v - r3) * 8, 0, 1));
    var d1 = Math.abs(u - 0.06), d2 = Math.abs(u - 0.945);
    if (v < 0.62 && ((v > 0.22 && d1 < (v - 0.22) * 0.2) || (v > 0.34 && d2 < (v - 0.34) * 0.17))) col = (Math.floor(v * 60) % 2) ? '#0e3a3c' : '#14504a';
    return col;
  }
  return function (u, v) {
    if (v < 0.62) return land(u, v);
    var rc = land(u, clamp(1.24 - v, 0, 0.6)), c = mix(rc, '#2a6aa0', 0.32 + 0.1 * Math.sin(v * 150 + u * 8));
    if (Math.sin(v * 190 + n1(u * 20) * 5) > 0.93) c = mix(c, '#ffffff', 0.3);
    return scl(c, 0.92);
  };
}
function photoBeach() {
  var n1 = vnoise(61), n2 = vnoise(71);
  return function (u, v) {
    var hz = 0.42, col, f;
    if (v < hz) {
      col = grad([[0, '#1f6fe0'], [0.7, '#6fb4ff'], [1, '#bfe3ff']], v / hz);
      var sd = cdist((u - 0.78) * 2, (v - 0.12) * 1.2); col = mix(col, '#fff1dc', clamp(0.7 - sd * 1.4, 0, 0.7)); if (sd < 0.07) col = '#fffbe0';
      var cl = n2(u * 7 + v * 3) * 0.6 + n1(v * 25) * 0.4; if (v > 0.08 && v < 0.3 && cl > 0.6) col = mix(col, '#ffffff', clamp((cl - 0.6) * 3, 0, 0.75));
    } else if (v < 0.72) {
      f = (v - hz) / (0.72 - hz); col = grad([[0, '#1a7ab0'], [0.5, '#2a9aa0'], [1, '#48c0b8']], f);
      if (Math.sin(f * f * 40 + n1(u * 6) * 3) > 0.82) col = mix(col, '#ffffff', 0.45 * f + 0.2);
      if (Math.abs(u - 0.78) < 0.08 * (1 - f * 0.3) && n2(v * 90 + u * 40) > 0.7) col = mix(col, '#fff1dc', 0.6);
    } else {
      var edge = 0.72 + 0.02 * Math.sin(u * 40 + n1(u * 8) * 4);
      if (v < edge + 0.03) col = mix('#ffffff', '#9fe0e0', clamp((v - edge) / 0.03 + 0.2, 0, 1));
      else col = grad([[0, '#e6c48a'], [1, '#c89a60']], (v - 0.75) / 0.25);
      var ux = (u - 0.22) / 0.09, uy = (v - 0.80) / 0.13;
      if (v < 0.80 && v > 0.67 && ux * ux + uy * uy < 1) col = Math.floor((u - 0.13) / 0.03) % 2 ? '#e0453b' : '#fff1dc';
      if (Math.abs(u - 0.22) < 0.007 && v >= 0.8 && v < 0.95) col = '#6b4a30';
    }
    return col;
  };
}
function photoForest() {
  var n1 = vnoise(81), n2 = vnoise(91), n3 = vnoise(101), LEAF = ['#c0391b', '#e8742a', '#f0b030', '#d4571e', '#8a2a14', '#e8a040'], TR = [0.08, 0.31, 0.57, 0.83];
  return function (u, v) {
    var col = grad([[0, '#9a8aa8'], [0.5, '#d8b890'], [1, '#f0d0a0']], v / 0.5), i;
    var r1 = 0.28 + 0.08 * fbm(n1, u * 4 + 2); if (v > r1) col = mix('#b87a5a', '#8a5040', clamp((v - r1) * 4, 0, 1));
    var r2 = 0.40 + 0.07 * fbm(n2, u * 9 + 3) + 0.025 * Math.abs(Math.sin(u * 95));
    if (v > r2) {
      var cu = Math.floor(u * 34), cv = Math.floor(v * 17), h1 = n3(((cu * 7 + cv * 13) % 251 + 251) % 251), idx = Math.floor(h1 * 5.99);
      col = mix(LEAF[idx], '#2a1008', clamp((v - r2) * 1.4, 0, 0.45) + (h1 > 0.8 ? 0.15 : 0));
      if (((cu + cv) & 1) && h1 < 0.4) col = mix(col, '#f0b030', 0.35);
    }
    for (i = 0; i < 4; i++) if (Math.abs(u - TR[i] - (v - 0.4) * 0.02) < 0.012 && v > 0.42) col = '#2a1a14';
    if (v > 0.8) {
      var gu = Math.floor(u * 68), gv = Math.floor(v * 34), h2 = n3(((gu * 11 + gv * 29) % 251 + 251) % 251);
      col = mix('#6a3418', '#2a1408', (v - 0.8) / 0.2);
      if (h2 > 0.7) col = LEAF[Math.floor((h2 - 0.7) / 0.3 * 5.99)];
      if (Math.abs(u - 0.5 - (v - 0.8) * 0.5) < 0.05 + (v - 0.8) * 0.25 && h2 <= 0.7) col = mix(col, '#a07850', 0.5);
    }
    return col;
  };
}
var PHOTOS = [photoLake, photoBeach, photoForest];
var PCAP = ['MT BAKER · 6:42A', 'LA JOLLA · 12:05P', 'VERMONT · 4:18P'];
function photoData(idx) {
  var PW = 136, PH = 68, fn = PHOTOS[idx](), F = new Float32Array(PW * PH * 3), x, y;
  for (y = 0; y < PH; y++) for (x = 0; x < PW; x++) {
    var acc = [0, 0, 0];
    for (var sy = 0; sy < 2; sy++) for (var sx = 0; sx < 2; sx++) { var c = C(fn((x + sx * 0.5 + 0.25) / PW, (y + sy * 0.5 + 0.25) / PH)); acc[0] += c[0]; acc[1] += c[1]; acc[2] += c[2]; }
    var p = (y * PW + x) * 3, r = acc[0] / 4, g = acc[1] / 4, b = acc[2] / 4;
    if (Math.max(r, g, b) < 0x55) { var sc = C('#2a3550'); r = lerp(r, sc[0], 0.7); g = lerp(g, sc[1], 0.7); b = lerp(b, sc[2], 0.7); }
    F[p] = r; F[p + 1] = g; F[p + 2] = b;
  }
  return { F: F, W: PW, H: PH };
}
function kmeansPal(F, K) {
  var n = F.length / 3, cent = [[F[0], F[1], F[2]]], i, j, it;
  function d2(i, c) { return Math.pow(F[i * 3] - c[0], 2) + Math.pow(F[i * 3 + 1] - c[1], 2) + Math.pow(F[i * 3 + 2] - c[2], 2); }
  while (cent.length < K) {
    var best = 0, bd = -1;
    for (i = 0; i < n; i += 5) { var m = 1e9; for (j = 0; j < cent.length; j++) { var q = d2(i, cent[j]); if (q < m) m = q; } if (m > bd) { bd = m; best = i; } }
    cent.push([F[best * 3], F[best * 3 + 1], F[best * 3 + 2]]);
  }
  for (it = 0; it < 6; it++) {
    var sums = cent.map(function () { return [0, 0, 0, 0]; });
    for (i = 0; i < n; i += 2) {
      var bi = 0, bq = 1e9;
      for (j = 0; j < K; j++) { var q2 = d2(i, cent[j]); if (q2 < bq) { bq = q2; bi = j; } }
      sums[bi][0] += F[i * 3]; sums[bi][1] += F[i * 3 + 1]; sums[bi][2] += F[i * 3 + 2]; sums[bi][3]++;
    }
    for (j = 0; j < K; j++) if (sums[j][3]) cent[j] = [sums[j][0] / sums[j][3], sums[j][1] / sums[j][3], sums[j][2] / sums[j][3]];
  }
  return cent.map(function (c) { return c.map(Math.round); });
}
function quantPhoto(P0, pal) {
  var out = new Uint8Array(P0.W * P0.H * 3), F = P0.F, x, y, j;
  for (y = 0; y < P0.H; y++) for (x = 0; x < P0.W; x++) {
    var p = (y * P0.W + x) * 3, o = (bayer(x, y) - 0.5) * 38, bj = 0, bd = 1e9;
    for (j = 0; j < pal.length; j++) { var e = 0.3 * Math.pow(F[p] + o - pal[j][0], 2) + 0.59 * Math.pow(F[p + 1] + o - pal[j][1], 2) + 0.11 * Math.pow(F[p + 2] + o - pal[j][2], 2); if (e < bd) { bd = e; bj = j; } }
    out[p] = pal[bj][0]; out[p + 1] = pal[bj][1]; out[p + 2] = pal[bj][2];
  }
  return out;
}
function snapPal(c, pal) { var bj = 0, bd = 1e9; for (var j = 0; j < pal.length; j++) { var e = Math.pow(c[0] - pal[j][0], 2) + Math.pow(c[1] - pal[j][1], 2) + Math.pow(c[2] - pal[j][2], 2); if (e < bd) { bd = e; bj = j; } } return pal[bj]; }

/* ---------- S11 now playing ---------- */
scenes.nowplaying = {
  nice: 5,
  draw: function (c) {
    var t = c.t, st = c.st, A = st.album || (st.album = genAlbum()), x, y;
    var cx = 39, cy = 32, tq = Math.floor(t * 12) / 12, rot = tq * 3.46;
    for (y = 6; y < 58; y++) for (x = 13; x <= 65; x++) {
      var dd = cdist(x - cx, y - cy); if (dd > 26) continue;
      var col = (Math.floor(dd) % 3 === 0) ? '#26324f' : '#14203a';
      var th = Math.atan2(y - cy, x - cx), wv = Math.pow(Math.max(0, Math.cos(2 * (th - rot))), 14);
      if (wv > 0.25 && dd > 8) col = mix(col, A.bright, wv * 0.55);
      if (dd < 8) col = dd < 1.4 ? '#000000' : A.sat;
      if (dd < 8 && dd > 6.2) col = mix(A.sat, '#000000', 0.35);
      px(x, y, col);
    }
    for (y = 0; y < 56; y++) for (x = 0; x < 56; x++) { var p = (y * 56 + x) * 3; px(4 + x, 4 + y, [A.d[p], A.d[p + 1], A.d[p + 2]]); }
    var oc = mix(A.dark, '#000000', 0.2);
    hl(3, 3, 58, oc); hl(3, 60, 58, oc); vl(3, 3, 58, oc); vl(60, 3, 58, oc);
    marquee('glyph', 'Midnight Drive (Extended Mix)', 68, 7, 56, A.bright, t);
    text('mote', 'NEON HORIZON', 68, 20, mix(A.bright, '#000000', 0.25));
    text('mote', 'KITE HOUR', 68, 27, mix(A.sat, '#ffffff', 0.15));
    var dur = 215, el = 108 + (t % 60), fr = el / dur;
    text('mote', fmtTime(el), 68, 46, mix(A.bright, '#000000', 0.2)); text('mote', '-' + fmtTime(dur - el), 124, 46, mix(A.bright, '#000000', 0.2), { align: 'r' });
    hl(68, 56, 56, mix(A.dark, A.bright, 0.25)); hl(68, 56, Math.round(56 * fr), A.bright);
    rect(68 + Math.round(56 * fr) - 1, 55, 2, 3, A.sat);
  },
  strip: function (c) {
    var A = c.st.album; if (!A) return stripColor(P.accent, 0.3);
    var cols = [A.sat, A.bright, A.dark.map ? mix(A.dark, A.sat, 0.5) : A.sat], off = c.t * 0.04;
    return stripFill(function (i, u) { var v = ((u + off) % 1) * 3, k = Math.floor(v), f = v - k; return mixLab(cols[k % 3], cols[(k + 1) % 3], f); });
  }
};

/* ---------- S12 gallery ---------- */
scenes.gallery = {
  nice: 6,
  draw: function (c) {
    var s = def(c.s, { palette: 'fixed', photo: 0 }), t = c.t, st = c.st, idx = (((s.photo | 0) % 3) + 3) % 3, ad = s.palette === 'adaptive', key = idx + (ad ? 'a' : 'f'), x, y;
    st.ph = st.ph || {}; st.q = st.q || {};
    if (!st.ph[idx]) st.ph[idx] = photoData(idx);
    if (!st.q[key]) { var pal = ad ? kmeansPal(st.ph[idx].F, 24) : MASTER.map(C); st.q[key] = { d: quantPhoto(st.ph[idx], pal), pal: pal }; }
    if (st.key !== key) { st.key = key; st.ent = t; }
    if (t - st.ent >= 24) st.ent += 24 * Math.floor((t - st.ent) / 24);
    var G = st.ph[idx], Q = st.q[key], ph = t - st.ent, ox = Math.round(tri(ph / 32) * 8), oy = Math.round(tri(ph / 48) * 3);
    st.pal = Q.pal;
    for (y = 0; y < 64; y++) for (x = 0; x < 128; x++) { var p = ((y + oy) * G.W + x + ox) * 3, i = (y * W + x) * 3; fb[i] = Q.d[p]; fb[i + 1] = Q.d[p + 1]; fb[i + 2] = Q.d[p + 2]; }
    var cap = PCAP[idx], w = measure('mote', cap) + 4, bg = '#000000', fg = P.text;
    if (ad) {
      var br = Q.pal[0], dk = Q.pal[0], bl = -1, dl = 1e9;
      Q.pal.forEach(function (q) { var l = 0.3 * q[0] + 0.59 * q[1] + 0.11 * q[2]; if (l > bl) { bl = l; br = q; } if (l < dl) { dl = l; dk = q; } });
      fg = mix(br, '#fff1dc', 0.25); bg = mix(dk, '#000000', 0.5);
    }
    rect(124 - w, 56, w + 2, 7, bg, 0.7); text('mote', cap, 124 - w + 2, 57, fg);
    blockResolve(ph / 0.9);
  },
  strip: function (c) {
    var pal = c.st.pal || MASTER.map(C);
    return sampleRows(61, 63).map(function (q) { return snapPal(q, pal); });
  }
};

/* ---------- S13 ride ---------- */
/* c.s (all optional; without `watts` the demo ride runs): { watts, rpm, speed (km/h), elapsed (s), ftp (W, default 200),
   hist (watts, oldest first, at most 64), unit: 'c'|'f' (f shows MPH) }; null shows a dash. Zones follow %FTP. */
function wattsAt(s) { return Math.round((212 + 36 * Math.sin(s * 0.21) + 14 * Math.sin(s * 0.9 + 1) + 30 * Math.sin(s * 0.047)) / 5) * 5; }
function zoneOf(w, ftp) { var q = w * 100; return q < 55 * ftp ? 1 : q < 75 * ftp ? 2 : q < 90 * ftp ? 3 : q < 105 * ftp ? 4 : 5; }
var ZCOL = ['', P.text2, P.accent, P.ok, P.warn, P.danger];
var KM_MI = 1.609344;
function rideDemo(sec) {
  var h = [], i;
  for (i = 0; i < 64; i++) h.push(wattsAt(sec - 63 + i));
  return { watts: wattsAt(sec), rpm: 88 + Math.round(3 * Math.sin(sec * 0.7)), speed: 32.4, elapsed: 2537 + sec, ftp: 230, hist: h, unit: 'c' };
}
function hms(sec) { var n = Math.min(359999, Math.max(0, Math.floor(sec))); return Math.floor(n / 3600) + ':' + p2(Math.floor(n / 60) % 60) + ':' + p2(n % 60); }
function hmShort(sec) { var m = Math.min(5999, Math.max(0, Math.floor(sec / 60))); return Math.floor(m / 60) + ':' + p2(m % 60); }
function tenth(x) { var r = Math.min(9999, Math.max(0, Math.round(x * 10))); return Math.floor(r / 10) + '.' + (r % 10); }
scenes.ride = {
  nice: 8,
  draw: function (c) {
    var t = c.t, s = (c.s && c.s.watts !== undefined) ? c.s : rideDemo(Math.floor(t)), i, y;
    var ftp = s.ftp || 200, mph = s.unit === 'f', w = s.watts, z = (w === null || w === undefined) ? 0 : zoneOf(w, ftp), zc = z ? ZCOL[z] : P.text2;
    var rpm = s.rpm === undefined ? null : s.rpm, spd = s.speed === undefined ? null : s.speed, hist = (s.hist || []).slice(-64);
    var sky = [[0, '#1c2a78'], [0.55, '#3a2a7a'], [1, '#e0457b']];
    vgrad(0, 0, W, 22, sky, 6);
    for (y = 0; y < 14; y++) { var wd = Math.round(Math.sqrt(Math.max(0, 14 * 14 - (14 - y) * (14 - y)))); var cut = y > 5 && ((y + Math.floor(t * 2)) % 3 === 0); if (!cut) hl(64 - wd, 22 - 14 + y, wd * 2, grad([[0, '#ffd23f'], [1, '#ff4f8a']], y / 14, 5)); }
    rect(0, 22, W, 42, '#1c1040');
    var rate = (spd || 0) / 40, pc = (t * rate) % 1;
    for (i = -9; i <= 9; i++) line(64, 22, 64 + i * 17, 63, '#a02a8a', 0.9);
    for (var k = 0; k < 9; k++) { var u = (k + pc) / 9, yy = 22 + 42 * Math.pow(u, 2.3); hl(0, Math.round(yy), W, '#e0457b', 0.3 + 0.7 * u); }
    hl(0, 22, W, '#ff7ab0');
    for (i = 0; i < hist.length; i++) {
      var ww = hist[i], hh = 2 + Math.round(Math.min(ww, 2 * ftp) / (2 * ftp) * 17), zz = ZCOL[zoneOf(ww, ftp)], xx = (64 - hist.length + i) * 2;
      rect(xx, 22 - hh, 2, hh, scl(zz, 0.8)); hl(xx, 22 - hh, 2, mix(zz, '#ffffff', 0.3));
    }
    text('glyph', s.elapsed === null || s.elapsed === undefined ? '-:--:--' : hms(s.elapsed), 4, 2, P.text, { outline: '#000000' });
    var wd2 = text('slab', w === null || w === undefined ? '--' : String(Math.round(w)), 4, 30, zc, { outline: '#000000' }); text('slab', 'W', 4 + wd2 + 2, 30, mix(zc, '#000000', 0.25), { outline: '#000000' });
    text('slab', rpm === null ? '--' : String(Math.round(rpm)), 124, 30, P.text, { align: 'r', outline: '#000000' });
    text('mote', z ? 'Z' + z + ' ZONE' : 'ZONE --', 4, 47, zc, { outline: '#000000' }); text('mote', 'RPM', 124, 47, P.text, { align: 'r', outline: '#000000' });
    var rv = rpm ? (t * rpm / 60) % 1 : 0, rcx = 113, rcy = 18;
    ring(rcx, rcy, 6, P.structure, 1, 1); arc(rcx, rcy, 6, -PI / 2 + rv * TAU - 0.9, -PI / 2 + rv * TAU, P.text2, 1, 2);
    if (rv < 0.2) disc(rcx, rcy, 2, P.text, 1 - rv * 5);
    text('mote', (spd === null ? '--.-' : tenth(mph ? spd / KM_MI : spd)) + (mph ? ' MPH' : ' KM/H'), 124, 57, P.text, { align: 'r', outline: '#000000' });
  },
  strip: function (c) {
    var s = (c.s && c.s.watts !== undefined) ? c.s : rideDemo(Math.floor(c.t)), w = s.watts, rpm = s.rpm === undefined ? null : s.rpm;
    var zc = (w === null || w === undefined) ? P.text2 : ZCOL[zoneOf(w, s.ftp || 200)], rv = rpm ? (c.t * rpm / 60) % 1 : 1;
    return stripColor(zc, 0.45 + 0.55 * (1 - rv));
  }
};

/* ---------- S13b ride summary ---------- */
/* c.s (all optional; none = demo): { elapsed (s), dist (km), kcal, avg (W), max (W), ftp (W), zones [s1..s5] (seconds per zone),
   est (estimated FTP, W; only for rides of 20 min or more), unit: 'c'|'f' (f shows MI) }; null shows a dash. */
scenes.ridesum = {
  nice: 8,
  draw: function (c) {
    var s = def(c.s, { elapsed: 2537, dist: 21.3, kcal: 612, avg: 187, max: 412, ftp: 200, zones: [180, 640, 900, 640, 177], est: 210 }), i, y;
    var ftp = s.ftp || 200, mi = s.unit === 'f', zs = s.zones || [0, 0, 0, 0, 0], tot = 0, dom = 0;
    for (i = 0; i < 5; i++) { tot += zs[i]; if (zs[i] > zs[dom]) dom = i; }
    text('mote', 'RIDE', 4, 4, P.text2);
    text('slab', s.elapsed === null ? '-:--' : hmShort(s.elapsed), 4, 12, P.text, { outline: '#000000' });
    var dw = text('glyph', s.dist === null ? '--' : tenth(mi ? s.dist / KM_MI : s.dist), 4, 33, P.text);
    text('mote', mi ? 'MI' : 'KM', 4 + dw + 3, 34, P.text2);
    var kw = text('glyph', s.kcal === null ? '--' : String(Math.round(s.kcal)), 4, 45, P.text);
    text('mote', 'KCAL', 4 + kw + 3, 46, P.text2);
    var rows = [['AVG W', s.avg === null ? '--' : String(Math.round(s.avg))], ['MAX W', s.max === null ? '--' : String(Math.round(s.max))],
      ['%FTP', s.avg === null ? '--' : Math.round(s.avg / ftp * 100) + '%']];
    if (s.est !== null && s.est !== undefined) rows.push(['EST FTP', String(Math.round(s.est))]);
    for (i = 0; i < rows.length; i++) { text('mote', rows[i][0], 66, 5 + i * 11, P.text2); text('glyph', rows[i][1], 124, 4 + i * 11, i === 3 ? P.ok : P.text, { align: 'r' }); }
    rect(66, 50, 60, 8, P.structure);
    var acc = 0, x0 = 66;
    for (i = 0; i < 5; i++) { acc += zs[i]; var x1 = tot ? 66 + Math.round(60 * acc / tot) : 66; if (x1 > x0) rect(x0, 50, x1 - x0, 8, ZCOL[i + 1]); x0 = x1; }
  },
  strip: function (c) {
    var s = def(c.s, { zones: [180, 640, 900, 640, 177] }), zs = s.zones || [0, 0, 0, 0, 0], dom = 0, i, tot = 0;
    for (i = 0; i < 5; i++) { tot += zs[i]; if (zs[i] > zs[dom]) dom = i; }
    return stripColor(tot ? ZCOL[dom + 1] : P.text2, 0.5);
  }
};

/* ---------- S14 night ---------- */
var NSTARS = [[8, 10], [26, 5], [88, 7], [100, 52], [120, 40], [14, 36]];
scenes.night = {
  nice: 3, bright: 0.65, lint: 0x60, nofloor: true,
  draw: function (c) {
    var t = c.t, i;
    var cyc = Math.floor(t / 10) % NSTARS.length, within = t % 10;
    NSTARS.forEach(function (s, k) { px(s[0], s[1], '#ff6a20', (k === cyc && within < 1.2) ? 0.35 : 1); });
    drawClock(64, 15, 23, 10, (36 + Math.floor(t)) % 60, kf(c.s), t, '#ff4a10', { align: 'c', scale: 2, steady: true, fx: { glow: true, glowColor: '#a02000', bevel: false } });
    moonDisc(108, 3, 12, 0.29, '#ffb070', '#601000');
    sprite(['..s.....', '.sss.cc.', '..s.cccc', '..cccccc', '..cccccc'], { s: '#ff6a20', c: '#a02000' }, 4, 51);
    text('mote', 'H14', 15, 52, '#a02000');
  },
  strip: function () { return stripColor('#000000', 0); }
};

/* ---------- fonts specimen ---------- */
scenes.fonts = {
  nice: 2,
  draw: function (c) {
    text('mote', 'ABCDEFGHIJKLMNOPQRSTUVWXYZ', 4, 2, P.text);
    text('mote', '0123456789 :.-/%°+', 4, 9, P.text2);
    text('glyph', 'The quick brown fox', 4, 16, P.text);
    text('glyph', 'jumps over 0123456789', 4, 27, P.text2);
    var pg = Math.floor(c.t / 3) % 2;
    text('slab', pg ? '12:%°WMH-' : '0123456789', 4, 40, pg ? P.sun : P.text, { outline: '#000000' });
    text('mote', 'MOTE 3X5  GLYPH 5X7  SLAB 15', 4, 58, P.accent);
  },
  strip: function () { return stripColor(P.accent, 0.3); }
};

/* ---------- painter ---------- */
var SEAMLOG = null;
var maskCache = {};
var SEAM = 1.5; /* extra dot pitches between columns 63 and 64 (two chained 64x64 panels) */
function getMasks(dpr) {
  var key = String(dpr);
  if (maskCache[key]) return maskCache[key];
  var pw = Math.round(640 * dpr), ph = Math.round(320 * dpr), pit = pw / (W + SEAM), rr = pit * 0.4;
  function mk(fill, bg) {
    var cv = document.createElement('canvas'); cv.width = pw; cv.height = ph; var g = cv.getContext('2d');
    g.fillStyle = bg; g.fillRect(0, 0, pw, ph); g.fillStyle = fill;
    for (var y = 0; y < H; y++) for (var x = 0; x < W; x++) { g.beginPath(); g.arc((x + 0.5 + (x >= 64 ? SEAM : 0)) * pit, (y + 0.5) * pit, rr, 0, TAU); g.fill(); }
    return cv;
  }
  return (maskCache[key] = { mask: mk('#ffffff', '#000000'), off: mk('#0d0d0f', '#000000') });
}
function finishFrame(sc) {
  var th = sc.lint || 0x30;
  for (var i = 0; i < fb.length; i += 3) {
    var m = Math.max(fb[i], fb[i + 1], fb[i + 2]);
    if (m > 0 && m < th) { var k = th / m; fb[i] = Math.min(255, Math.round(fb[i] * k)); fb[i + 1] = Math.min(255, Math.round(fb[i + 1] * k)); fb[i + 2] = Math.min(255, Math.round(fb[i + 2] * k)); }
  }
}
/* perceptual floor: lit pixels below OKLab L = PM.floor are lifted to it (hue and chroma kept); cached by packed colour */
var FLOORMAP = {}, FLOORV = -1;
function srgbLin(v) { v /= 255; return v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); }
function linSrgb(v) { v = v <= 0.0031308 ? v * 12.92 : 1.055 * Math.pow(v, 1 / 2.4) - 0.055; return v <= 0 ? 0 : v >= 1 ? 255 : Math.round(v * 255); }
function floorColor(r, g, b, lm) {
  var R = srgbLin(r), G = srgbLin(g), B = srgbLin(b);
  var l = Math.cbrt(0.4122214708 * R + 0.5363325363 * G + 0.0514459929 * B), m = Math.cbrt(0.2119034982 * R + 0.6806995451 * G + 0.1073969566 * B), s = Math.cbrt(0.0883024619 * R + 0.2817188376 * G + 0.6299787005 * B);
  var L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  if (L >= lm) return (r << 16) | (g << 8) | b;
  var a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, bb = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s, k = 1, i;
  for (i = 0; i < 10; i++) { /* shrink chroma only if the lifted colour leaves gamut */
    var aa = a * k, b2 = bb * k, l_ = lm + 0.3963377774 * aa + 0.2158037573 * b2, m_ = lm - 0.1055613458 * aa - 0.0638541728 * b2, s_ = lm - 0.0894841775 * aa - 1.291485548 * b2;
    l_ = l_ * l_ * l_; m_ = m_ * m_ * m_; s_ = s_ * s_ * s_;
    var rr = 4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_, gg = -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_, b3 = -0.0041960863 * l_ - 0.7034186147 * m_ + 1.707614701 * s_;
    if (rr >= -0.0005 && gg >= -0.0005 && b3 >= -0.0005 && rr <= 1.0005 && gg <= 1.0005 && b3 <= 1.0005) return (linSrgb(rr) << 16) | (linSrgb(gg) << 8) | linSrgb(b3);
    k *= 0.8;
  }
  return (r << 16) | (g << 8) | b;
}
function floorPass(lm, sc) {
  if (!(lm > 0) || sc.nofloor) return;
  if (FLOORV !== lm) { FLOORMAP = {}; FLOORV = lm; }
  var i, r, g, b, key, o, mp = FLOORMAP;
  for (i = 0; i < fb.length; i += 3) {
    r = fb[i]; g = fb[i + 1]; b = fb[i + 2];
    if ((r | g | b) === 0 || r > 150 || g > 150 || b > 150) continue;
    key = (r << 16) | (g << 8) | b; o = mp[key];
    if (o === undefined) o = mp[key] = floorColor(r, g, b, lm);
    if (o !== key) { fb[i] = o >> 16; fb[i + 1] = (o >> 8) & 255; fb[i + 2] = o & 255; }
  }
}
function renderFrame(sc, ctx) {
  clr(); noClip();
  sc.draw(ctx);
  noClip();
  if (ctx.s && ctx.s.synced === false) rect(1, 1, 2, 2, '#8a5a00');
  finishFrame(sc);
  floorPass(root.PM ? root.PM.floor : 0.22, sc);
  return sc.strip ? sc.strip(ctx) : stripColor('#000000', 0);
}
function mount(canvas, name, getState, opts) {
  opts = opts || {};
  var sc = scenes[name];
  if (!sc || !canvas || !canvas.getContext) return { stop: function () {} };
  var dpr = Math.min(2, root.devicePixelRatio || 1), CW = 640, CH = 350, pw = Math.round(640 * dpr), ph = Math.round(320 * dpr);
  canvas.width = Math.round(CW * dpr); canvas.height = Math.round(CH * dpr);
  var ctx = canvas.getContext('2d'), M = getMasks(dpr), br = sc.bright || 1;
  var small = document.createElement('canvas'); small.width = W; small.height = H;
  var sctx = small.getContext('2d'), img = sctx.createImageData(W, H);
  var mid = document.createElement('canvas'); mid.width = 64; mid.height = 32; var mctx = mid.getContext('2d');
  var tiny = document.createElement('canvas'); tiny.width = 32; tiny.height = 16; var tctx = tiny.getContext('2d');
  var pan = document.createElement('canvas'); pan.width = pw; pan.height = ph; var pctx = pan.getContext('2d');
  var glow = document.createElement('canvas'); glow.width = pw; glow.height = ph; var gctx = glow.getContext('2d');
  var cx = { t: 0, dt: 0.016, s: {}, st: {}, opts: opts }, minDt = opts.fps ? 1000 / opts.fps - 3 : 30, running = false, raf = 0, lastT = 0, t0 = 0, visible = true, stopped = false, io = null;
  var mq = root.matchMedia ? root.matchMedia('(prefers-reduced-motion: reduce)') : null;
  function paint(strip) {
    var d = img.data, i, j = 0;
    for (i = 0; i < W * H * 3; i += 3) { d[j++] = fb[i] * br; d[j++] = fb[i + 1] * br; d[j++] = fb[i + 2] * br; d[j++] = 255; }
    sctx.putImageData(img, 0, 0);
    mctx.imageSmoothingEnabled = true; mctx.drawImage(small, 0, 0, 64, 32);
    tctx.imageSmoothingEnabled = true; tctx.drawImage(mid, 0, 0, 32, 16);
    gctx.imageSmoothingEnabled = true; gctx.globalCompositeOperation = 'source-over';
    gctx.clearRect(0, 0, pw, ph);
    if ('filter' in gctx) { gctx.filter = 'blur(' + Math.round(5 * dpr) + 'px)'; gctx.drawImage(tiny, 0, 0, pw, ph); gctx.filter = 'none'; } else gctx.drawImage(tiny, 0, 0, pw, ph);
    pctx.globalCompositeOperation = 'source-over'; pctx.globalAlpha = 1; pctx.imageSmoothingEnabled = false;
    pctx.fillStyle = '#000'; pctx.fillRect(0, 0, pw, ph);
    var pt = pw / (W + SEAM);
    pctx.drawImage(small, 0, 0, 64, H, 0, 0, 64 * pt, ph); pctx.drawImage(small, 64, 0, 64, H, (64 + SEAM) * pt, 0, 64 * pt, ph);
    pctx.globalCompositeOperation = 'multiply'; pctx.drawImage(M.mask, 0, 0);
    pctx.globalCompositeOperation = 'lighter'; pctx.drawImage(M.off, 0, 0);
    pctx.globalAlpha = 0.85; pctx.drawImage(glow, 0, 0); pctx.globalAlpha = 1;
    ctx.fillStyle = '#050506'; ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.drawImage(pan, 0, 0);
    var cy = (320 + 16) * dpr, k;
    for (k = 0; k < STRIPN; k++) {
      var sx = (k + 0.5) * CW / STRIPN * dpr, col = strip[k] || [0, 0, 0], r = scl(col, 0.6 * br), lit = r[0] + r[1] + r[2] > 12;
      ctx.beginPath(); ctx.arc(sx, cy, 4.2 * dpr, 0, TAU);
      ctx.shadowBlur = 0;
      ctx.fillStyle = '#0d0d0f'; ctx.fill();
      if (lit) { ctx.shadowColor = 'rgb(' + r[0] + ',' + r[1] + ',' + r[2] + ')'; ctx.shadowBlur = 9 * dpr; ctx.fillStyle = 'rgb(' + r[0] + ',' + r[1] + ',' + r[2] + ')'; ctx.fill(); ctx.shadowBlur = 0; }
    }
  }
  function frame(now) {
    if (stopped) return;
    raf = requestAnimationFrame(frame);
    if (!visible) { lastT = now; return; }
    if (now - lastT < minDt) return;
    var dt = Math.min(0.1, (now - lastT) / 1000); lastT = now;
    cx.t = (now - t0) / 1000; cx.dt = dt; cx.s = getState ? (getState() || {}) : {};
    paint(renderFrame(sc, cx));
  }
  function startLoop() {
    if (running) return; running = true; t0 = performance.now(); lastT = t0; raf = requestAnimationFrame(frame);
  }
  function stillFrame() {
    var T = sc.nice || 4, n = 40, k;
    cx.s = getState ? (getState() || {}) : {};
    for (k = 0; k <= n; k++) { cx.t = Math.max(0, T - 3) + (T - Math.max(0, T - 3)) * k / n; cx.dt = 0.075; if (k < n) { renderFrame(sc, cx); } }
    paint(renderFrame(sc, cx));
  }
  function apply() {
    if (stopped) return;
    if (mq && mq.matches) { if (running) { cancelAnimationFrame(raf); running = false; } stillFrame(); } else startLoop();
  }
  if (mq && mq.addEventListener) mq.addEventListener('change', apply); else if (mq && mq.addListener) mq.addListener(apply);
  if (root.IntersectionObserver) { io = new root.IntersectionObserver(function (e) { visible = e[0].isIntersecting; }); io.observe(canvas); }
  apply();
  return {
    refresh: function () { if (mq && mq.matches && !stopped) stillFrame(); },
    stop: function () {
      stopped = true; running = false; cancelAnimationFrame(raf);
      if (mq && mq.removeEventListener) mq.removeEventListener('change', apply);
      if (io) io.disconnect();
    }
  };
}

root.PM = {
  floor: 0.22,
  mount: mount, scenes: scenes, worlds: worlds, worldIds: WORLD_IDS, worldIds1: WORLD_IDS1, worldIds2: WORLD_IDS2, _events: EVD, _seamlog: function (a) { SEAMLOG = a; }, palette: P, W: W, H: H, STRIPN: STRIPN,
  _render: function (name, t, state, st, opts) { var sc = scenes[name]; var c = { t: t, dt: 0.05, s: state || {}, st: st || {}, opts: opts }; var strip = renderFrame(sc, c); return { fb: fb, strip: strip }; }
};
})(typeof window !== 'undefined' ? window : this);
