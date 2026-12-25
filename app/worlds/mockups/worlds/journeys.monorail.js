/* Monorail: a driverless yellow train with a mirror flank glides to the right on a slender beam through a garden city by the sea. No people anywhere: warm empty seats, plants and the passing city are all its windows show.
   The city is the hero. Strips move at their own speeds: far skyline (0.12), towers across the water (0.2), garden towers with waterfalls, palm dome, stadium, lake and harbour (0.5), canal and lawns under the beam (1), pillars and leaves nearest (1.6). All meet again after 3000 px, about two minutes.
   Every 600 px the towers open on wide water: harbour, garden bay with the second line, fountain lake, yacht bay, windmill coast. Between them: a lit station, a hall the line runs through, white pillars close by.
   clear     fountains, ferries, airship | low gold sun ahead, glass on fire | neon in water and flank
   partly    cloud shadows cross city and train   windy  mills race, trees bend, falls blow away as veils, petals
   cloudy    low even light, sprinklers over the roof gardens   fog  a white sea, only the tops and the lamps stand out
   rain      canal and lawn mirror the lights, drips off the beam   downpour  falls three times as wide, lawns under water, spouts off the beam
   hail      stones hop off roof and beam   sleet  slush slides from roof and beam, icicles   snow  frozen falls, white gardens, powder off the nose
   lightning a signal beside the beam turns red and the train waits where the view is open; a far thundercloud glows, now and then a bolt finds a tower's rod
   storm     the train crawls, lamp on, swaying; lights fail and return district by district, surf on the quays, spray, a bolt on the rod */
(function (Math) {
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function hsh(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mix(a, b, t) { if (typeof a === 'string') a = C(a); if (typeof b === 'string') b = C(b); return [(a[0] + (b[0] - a[0]) * t + 0.5) | 0, (a[1] + (b[1] - a[1]) * t + 0.5) | 0, (a[2] + (b[2] - a[2]) * t + 0.5) | 0]; }
function rect(x, y, w, h, c, a) {
  if (typeof c === 'string') c = C(c);
  var x0 = Math.floor(x), y0 = Math.floor(y), x1 = x0 + Math.ceil(w), y1 = y0 + Math.ceil(h), i, j, p, r = c[0], g = c[1], b = c[2];
  if (x0 < 0) x0 = 0; if (y0 < 0) y0 = 0; if (x1 > W) x1 = W; if (y1 > H) y1 = H;
  if (a === undefined || a >= 1) { for (j = y0; j < y1; j++) for (i = x0, p = (j * W + x0) * 3; i < x1; i++, p += 3) { fb[p] = r; fb[p + 1] = g; fb[p + 2] = b; } }
  else if (a > 0) for (j = y0; j < y1; j++) for (i = x0, p = (j * W + x0) * 3; i < x1; i++, p += 3) { fb[p] += (r - fb[p]) * a; fb[p + 1] += (g - fb[p + 1]) * a; fb[p + 2] += (b - fb[p + 2]) * a; }
}
function px(x, y, c, a) {
  x = Math.floor(x); y = Math.floor(y); if (x < 0 || x >= W || y < 0 || y >= H) return; if (typeof c === 'string') c = C(c); var p = (y * W + x) * 3;
  if (a === undefined || a >= 1) { fb[p] = c[0]; fb[p + 1] = c[1]; fb[p + 2] = c[2]; } else if (a > 0) { fb[p] += (c[0] - fb[p]) * a; fb[p + 1] += (c[1] - fb[p + 1]) * a; fb[p + 2] += (c[2] - fb[p + 2]) * a; }
}
function hl(x, y, w, c, a) { rect(x, y, w, 1, c, a); }
function vl(x, y, h, c, a) { rect(x, y, 1, h, c, a); }
function disc(cx, cy, r, c, a) { var rr = r * r + r * 0.6, j, i; for (j = -r; j <= r; j++) { i = r; while (i * i + j * j > rr) i--; rect(cx - i, cy + j, i * 2 + 1, 1, c, a); } }
function line(x0, y0, x1, y1, c, a) {
  x0 = Math.round(x0); y0 = Math.round(y0); x1 = Math.round(x1); y1 = Math.round(y1);
  var dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0), sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1, e = dx + dy, n = 0, q;
  for (;;) { px(x0, y0, c, a); if ((x0 === x1 && y0 === y1) || n++ > 300) break; q = 2 * e; if (q >= dy) { e += dy; x0 += sx; } if (q <= dx) { e += dx; y0 += sy; } }
}
/* a soft-edged straight stroke, for the mill blades */
function stroke(x0, y0, x1, y1, th, c, a) {
  var ax = Math.floor(Math.min(x0, x1) - 1), bx = Math.ceil(Math.max(x0, x1) + 1), ay = Math.floor(Math.min(y0, y1) - 1), by = Math.ceil(Math.max(y0, y1) + 1), x, y, dx = x1 - x0, dy = y1 - y0, L = dx * dx + dy * dy, u, ex, ey, d;
  for (y = ay; y <= by; y++) for (x = ax; x <= bx; x++) { u = clamp(((x - x0) * dx + (y - y0) * dy) / L, 0, 1); ex = x - x0 - u * dx; ey = y - y0 - u * dy; d = th * (1.1 - 0.5 * u) + 0.5 - Math.sqrt(ex * ex + ey * ey); if (d > 0) px(x, y, c, Math.min(1, d) * a); }
}
function glow(cx, cy, r, col, a) {
  if (a < 0.02) return; col = C(col); cx = Math.round(cx); cy = Math.round(cy); var i, j, d, x, y, p, r2 = r * r;
  for (j = -r; j <= r; j++) { y = cy + j; if (y < 0 || y >= H) continue; for (i = -r; i <= r; i++) { x = cx + i; d = i * i + j * j; if (d > r2 || x < 0 || x >= W) continue; d = a * (1 - Math.sqrt(d) / r); p = (y * W + x) * 3; fb[p] = Math.min(255, fb[p] + col[0] * d); fb[p + 1] = Math.min(255, fb[p + 1] + col[1] * d); fb[p + 2] = Math.min(255, fb[p + 2] + col[2] * d); } }
}
function sm(q) { q = clamp(q, 0, 1); return q * q * (3 - 2 * q); }
function n1(x, s) { var i = Math.floor(x), f = x - i; f = f * f * (3 - 2 * f); return lerp(hsh(i + s * 131), hsh(i + 1 + s * 131), f); }
function wrap(v, n) { return ((v % n) + n) % n; }
function poly(p, x) { for (var i = 1; i < p.length; i++) if (x <= p[i][0]) return lerp(p[i - 1][1], p[i][1], (x - p[i - 1][0]) / (p[i][0] - p[i - 1][0])); return p[p.length - 1][1]; }

var HZN = 24, SEAB = 54, SXU = 114, SYU = 19, SXD = 86, SYD = 8, MX = 84, MY = 11, LAP = 3000, HOUR = { day: 0, dusk: 1, night: 2 };
/* s sky top, middle, horizon by day, dusk, night; q water; a light on the city; r light on the train; l lamps; v speed; z haze; u sun; m moon; w wind */
var SC = {
  clear: { s: [['#2494ec', '#78ccf8', '#e0f8f4'], ['#2c5c94', '#e09c80', '#ffd468'], ['#101850', '#243c90', '#6474cc']], q: ['#24a4c8', '#7c70a0', '#1c3484'], a: ['#ffffff', '#b08cb8', '#5870bc'], r: ['#ffffff', '#f0bc94', '#8890d0'], l: [0, 0.5, 1], v: 27, z: 0.03, u: 1, m: 1, w: 0.12 },
  partly: { s: [['#3088e0', '#80c0f4', '#e4f0fc'], ['#4c4890', '#c078a0', '#ffb47c'], ['#0c2c50', '#20547c', '#5c9cb0']], q: ['#2c94c4', '#80649c', '#184c70'], a: ['#ffffff', '#b48ca8', '#5084a4'], r: ['#fffcf4', '#e0a8a4', '#7c9cbc'], l: [0, 0.75, 0.9], v: 25, z: 0.03, u: 0.95, m: 0.9, w: 0.25 },
  windy: { s: [['#1884d8', '#54b8f0', '#d0f4f0'], ['#186c88', '#68b4a8', '#ffe07c'], ['#141c60', '#2c48a0', '#6c90dc']], q: ['#1888b8', '#38848c', '#1c3c90'], a: ['#ffffff', '#90a0a4', '#5c80c4'], r: ['#fcffff', '#e4c08c', '#7c98d0'], l: [0, 0.6, 0.9], v: 29, z: 0, u: 1, m: 1, w: 1 },
  cloudy: { s: [['#a4b4c8', '#c4d0dc', '#e4e8e8'], ['#686480', '#a494a0', '#f0b890'], ['#2c3050', '#505878', '#9898b0']], q: ['#7cacb8', '#7c7488', '#3c4868'], a: ['#dce2e8', '#a0949c', '#6c7894'], r: ['#e4e6e8', '#c0aca8', '#8c90a4'], l: [0.1, 0.85, 1], v: 22, z: 0.05, u: 0, m: 0, w: 0.14 },
  fog: { s: [['#c4d4dc', '#d8e4e8', '#ecf2f0'], ['#b08890', '#dcac9c', '#f8d4a8'], ['#384c70', '#54709c', '#88a0c4']], q: ['#c4d4d8', '#c89c94', '#50688c'], a: ['#dce4e8', '#b490a8', '#64789c'], r: ['#e6eaec', '#d4a898', '#8094b4'], l: [0.75, 0.95, 1], v: 13, z: 0.6, u: 0.35, m: 0.3, w: 0.03 },
  rain: { s: [['#6080a8', '#84a4c4', '#b8ccdc'], ['#30406c', '#64709c', '#c09cac'], ['#181c50', '#343c80', '#6c6cb0']], q: ['#5484a8', '#4c5880', '#282c68'], a: ['#b0c4d4', '#8080a4', '#5c64a0'], r: ['#c8d0da', '#a4a0b8', '#7880b0'], l: [0.75, 1, 1], v: 22, z: 0.16, u: 0, m: 0, w: 0.25 },
  downpour: { s: [['#74a0a0', '#98bcb8', '#c8dcd0'], ['#2c5460', '#548888', '#c0b890'], ['#14383c', '#306468', '#68a49c']], q: ['#6ca4a0', '#487478', '#285458'], a: ['#b4ccc4', '#74948c', '#54807c'], r: ['#c4d2cc', '#9cac9c', '#78988f'], l: [0.75, 1, 1], v: 16, z: 0.2, u: 0, m: 0, w: 0.06 },
  hail: { s: [['#4484c4', '#98d0f0', '#f4faf0'], ['#2c4070', '#8088a8', '#ffcc90'], ['#10305c', '#3870a4', '#90c8e0']], q: ['#3c98c0', '#58688c', '#205080'], a: ['#ecf8fc', '#9c9cb4', '#689cbc'], r: ['#ecf6fc', '#ccb4a4', '#84a8c4'], l: [0.1, 0.8, 0.9], v: 18, z: 0, u: 0.7, m: 0.7, w: 0.3 },
  sleet: { s: [['#8890a0', '#a8b0bc', '#d4d4d0'], ['#5c5470', '#8c7c90', '#d0a898'], ['#2c3044', '#505868', '#8890a0']], q: ['#7c94a0', '#6c6880', '#40485c'], a: ['#c4ccd6', '#9088a0', '#687488'], r: ['#ccd2d8', '#b0a0a8', '#888c9c'], l: [0.65, 1, 1], v: 13, z: 0.18, u: 0, m: 0, w: 0.35 },
  snow: { s: [['#acc4e8', '#d0dff4', '#fcf4ec'], ['#4468b0', '#98a4d4', '#fcc8bc'], ['#1c3078', '#4460ac', '#98acdc']], q: ['#74a8cc', '#5c78b0', '#2c4888'], a: ['#ecf2fc', '#a0a8d4', '#6c84c8'], r: ['#eaf0f8', '#c4b8cc', '#8c98c4'], l: [0.35, 1, 1], v: 20, z: 0.1, u: 0, m: 0, w: 0.08 },
  lightning: { s: [['#3874dc', '#8cc4fc', '#f0fcff'], ['#50285c', '#b8587c', '#ffb078'], ['#1c1850', '#5c50a0', '#d0b8e4']], q: ['#5098dc', '#94506c', '#3c3480'], a: ['#d0dcf8', '#b8808c', '#6c6cb4'], r: ['#f0f4fc', '#e0aca4', '#a09cd4'], l: [0.15, 0.6, 0.75], v: 24, z: 0, u: 0, m: 0, w: 0 },
  storm: { s: [['#485870', '#7c9498', '#e8e8b4'], ['#2c2c50', '#64586c', '#f09c58'], ['#102440', '#284c64', '#6ca8b0']], q: ['#447080', '#4c4c68', '#205060'], a: ['#98acb0', '#78708c', '#507884'], r: ['#b4bcbe', '#a08c88', '#78949c'], l: [0.85, 1, 1], v: 7, z: 0.05, u: 0, m: 0, w: 1.2 }
};
var PN = Object.keys(SC);
/* where each picture opens on the line, by day, dusk, night */
var OPEN = { clear: [1190, 180, 640], partly: [560, 2280, 1730], windy: [2330, 1500, 2380], cloudy: [1700, 720, 2820], fog: [0, 1330, 420], rain: [600, 0, 1900], downpour: [20, 1780, 1220], hail: [2520, 560, 80], sleet: [1500, 2560, 720], snow: [700, 1880, 2520], lightning: [2110, 910, 2110], storm: [1860, 60, 560] };

var D, U, N, S, t, dt, w1, pr, SK, AMB, DAMB, WQ, LMP, HZ, HZC, SUN, MOON, WD, LC, RC, RIM, RIA, NLIT, NEON, cv, slu, fld, wet, chop, fl, V, VS, HW = new Float64Array(3);

function mixw(f) { var r = 1e-9, i, v; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) r += f(SC[PN[i]]) * v; return r; }
function mixc(f) { var r = 1e-7, g = 1e-7, b = 1e-7, i, j, v, e, q; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) { e = f(SC[PN[i]]); for (j = 0; j < 3; j++) if ((q = HW[j] * v)) { var c = C(e[j]); r += c[0] * q; g += c[1] * q; b += c[2] * q; } } return [r, g, b]; }
/* the city: light of the hour, then haze by distance (z 0 near, 1 far) */
function A(col, z) { var k = z || 0, m = LC[k] || (LC[k] = {}), e = m[col]; if (e) return e; e = C(col); return (m[col] = mix([e[0] * AMB[0] / 255, e[1] * AMB[1] / 255, e[2] * AMB[2] / 255], HZC, clamp(HZ * (0.3 + 0.7 * k) + k * 0.4, 0, 0.94))); }
/* the train: light of the hour */
function R(col) { var e = RC[col]; if (e) return e; e = C(col); return (RC[col] = [e[0] * DAMB[0] / 255, e[1] * DAMB[1] / 255, e[2] * DAMB[2] / 255]); }
function gust(x) { var u = (t * 34 - x) / 170, n = Math.floor(u); u -= n; return clamp(0.2 + (0.6 + 0.35 * hsh(n * 3.1)) * (u < 0.22 ? sm(u / 0.22) : sm((1 - u) / 0.6)), 0, 1); }
/* the beam rises, dips and bends: its height at line place X, and how far the train leans there */
function rise(X) { return 1.5 * Math.sin(X * TAU / 500) + 1.1 * Math.sin(X * TAU / 750 + 1); }
function lean(X) { return Math.sin(X * TAU / 600 + 2) + 0.4 * Math.sin(X * TAU / 375); }

/* ---------- the city as strips: small maps of tone numbers, coloured once per frame for light, weather and distance ---------- */
/* 1-3 white wall lit, middle, shade; 4 5 peach; 6-8 teal glass; 9 10 blue glass; 11 ledge, takes snow; 12 shade under it; 13-15 leaf; 16 17 blossom; 20-23 windows that light group by group; 24-26 neon; 27 28 quay; 29 water; 31-33 dome; 34 35 steel; 36 37 lawn; 38 39 coral roof; 40 path; 41 42 wall edges left and right; 45 stadium skin; 46-48 station light, wall, deep; 49 50 lilac wall; 51 pale far wall */
var L0 = null, L1, L2, L3, L4, LS, LH, TRE, FAL, VIN, MIL, ROD, REFL, REFN, REF1;
function strip(w, y0, y1) { return { w: w, y0: y0, h: y1 - y0, m: new Uint8Array(w * (y1 - y0)) }; }
function put(s, x, y, v) { y = Math.floor(y) - s.y0; if (y < 0 || y >= s.h) return; x = wrap(Math.floor(x), s.w); s.m[y * s.w + x] = v; }
function got(s, x, y) { y -= s.y0; return y < 0 || y >= s.h ? 0 : s.m[y * s.w + wrap(x, s.w)]; }
function box(s, x, y, w, h, v) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) put(s, x + i, y + j, v); }
function hrow(s, x, y, w, v) { for (var i = 0; i < w; i++) put(s, x + i, y, v); }
function winv(a, b) { return 20 + Math.floor(hsh(a * 1.3 + b * 2.9) * 3.99); }
/* an irregular leafy mass standing on y */
function leafy(s, x, y, w, h, sd, bl) { var i, j, q, e; for (i = 0; i < w; i++) { q = 1 - Math.pow((i + 0.5) / w * 2 - 1, 2); e = Math.round(h * Math.pow(q, 0.4) * (0.45 + 0.8 * n1(i / 1.9, sd))); for (j = 0; j < e; j++) put(s, x + i, y - j, bl && hsh(i * 3.7 + j * 9.1 + sd) > 0.62 && j > 0 ? bl : j >= e - 1 ? 13 : j > e * 0.45 ? 14 : 15); } }
/* a garden tower: white decks every few floors, glass between them, greenery along the decks */
function garden(s, x, w, top, foot, wall, st, sd) {
  var y, i, k = 0, a, b, g = [[6, 7, 8], [9, 10, 8], [7, 8, 8]][sd % 3];
  for (y = top; y < foot; y++) { k = (y - top) % st; a = 0; b = w; if (k === 0) { a = -1; b = w + 1; }
    for (i = a; i < b; i++) put(s, x + i, y, k === 0 ? 11 : k === 1 ? 12 : i < 2 ? wall + 1 : i > w - 3 ? wall : (i - 2) % 5 === 4 ? wall : hsh(Math.floor((i - 2) / 5) * 3.1 + Math.floor((y - top) / st) * 1.7 + sd) > 0.3 ? winv(Math.floor((i - 2) / 15) + sd, Math.floor((y - top) / st)) : g[Math.min(2, Math.floor((1 - i / w) * 3))]); }
  for (y = top; y < foot; y += st) { for (i = -1; i <= w; i++) { a = n1((i + y * 3.3) / 2.3, sd); if (a > 0.36) { put(s, x + i, y - 1, a > 0.72 ? 13 : 14); if (a > 0.66) put(s, x + i, y - 2, hsh(i + y + sd) > 0.82 ? 16 : 13); } if (i > 1 && i < w - 3 && hsh(i * 2.3 + y * 1.1 + sd) > 0.58) VIN.push([s === L2 ? 2 : 1, x + i, y + 1, 1 + Math.floor(hsh(i * 5.7 + y + sd) * (st - 2)), i & 1 ? 0 : 1]); } }
  edge(s, x, w, top, foot);
}
/* a glass tower: broad bands of light down the front, thin floor lines */
function glassy(s, x, w, top, foot, kind, st, sd) { var y, i, u, v; for (y = top; y < foot; y++) for (i = 0; i < w; i++) { u = i / w + 0.12 * Math.floor((y - top) / 13); v = kind ? (u > 0.7 ? 9 : u > 0.34 ? 10 : 8) : (u > 0.68 ? 6 : u > 0.3 ? 7 : 8); if ((y - top) % st === 0) v = kind ? 10 : 7; else if (i % 3 !== 2 && hsh(Math.floor(i / 3) * 3.7 + Math.floor((y - top) / st) * 1.9 + sd) > 0.45) v = winv(Math.floor(i / 3) + sd, Math.floor((y - top) / st)); put(s, x + i, y, v); } hrow(s, x - 1, top, w + 2, 11); edge(s, x, w, top, foot); }
function edge(s, x, w, top, foot) { for (var y = top + 1; y < foot; y++) { if (got(s, x, y) !== 11) put(s, x, y, 41); if (got(s, x + w - 1, y) !== 11) put(s, x + w - 1, y, 42); } }
/* a slim tower that swells and narrows, white decks all the way */
function wavy(s, x, w, top, foot, sd) { var y, i, a, b, k; for (y = top; y < foot; y++) { a = Math.round(2.2 * Math.sin(y / 5.2 + sd)); b = Math.round(2.2 * Math.sin(y / 6.3 + sd * 2)); k = (y - top) % 3; for (i = a; i < w + b; i++) put(s, x + i, y, k === 0 ? (i < w * 0.3 ? 2 : 1) : i < w * 0.3 ? 8 : winv(Math.floor(i / 4) + sd, Math.floor(y / 3))); put(s, x + a, y, 41); put(s, x + w + b - 1, y, 42); } leafy(s, x + 1, top - 1, w - 2, 4, sd + 5, 0); }
function neonv(s, x, y0, y1, v) { for (var y = y0; y < y1; y++) { put(s, x, y, v); if (s === L2) put(s, x + 1, y, v); } }
function build() {
  var i, j, k, x, y, q, e, s, w; TRE = []; FAL = []; VIN = []; MIL = []; ROD = [];
  /* far skyline across the bay: 72 px between two views */
  s = L0 = strip(360, 6, 26);
  for (x = 0; x < 360; x++) { y = Math.round(23.4 - 3.6 * n1(x / 22.5, 61) * n1(x / 9, 62)); for (j = y; j < 25; j++) put(s, x, j, 14); }
  for (x = 0; x < 360; ) { i = x % 72; w = 3 + Math.floor(hsh(x * 1.7) * 4); q = i > 34 || i < 22 ? 1 : 0; e = q ? 3 + Math.floor(hsh(x * 3.1) * 3) : 5 + Math.floor(hsh(x * 3.1) * 7); if (hsh(x * 5.3) > (q ? 0.35 : 0.12)) { for (y = 24 - e; y < 25; y++) for (k = 0; k < w; k++) put(s, x + k, y, y === 24 - e ? 11 : k === w - 1 ? 42 : k === 0 ? 50 : (y + e) % 2 && k % 2 && hsh(k + y * 3 + x) > 0.3 ? winv(x + k, y) : 51); } x += w + (hsh(x * 7.9) > 0.6 ? 2 : 0); }
  for (k = 0; k < 5; k++) { x = k * 72 + 28; for (y = 12; y < 25; y++) box(s, x - (y > 19 ? 2 : y > 15 ? 1 : 0), y, (y > 19 ? 5 : y > 15 ? 3 : 1), 1, y < 14 ? 34 : (y & 1) && y > 16 ? winv(k, y) : 51); put(s, x - 1, 16, 11); put(s, x + 1, 16, 11); ROD.push([0, x, 12]); }
  /* across the water: 120 px between two views, towers at 10-64 of each, open water after them */
  s = L1 = strip(600, 2, 34);
  for (x = 0; x < 600; x++) { i = x % 120; if (i > 4 && i < 72) { y = i < 10 || i > 66 ? 29 : 28; for (j = y; j < 31; j++) put(s, x, j, j === 30 ? 28 : 27); } }
  [[[10, 10, 9, 0], [22, 8, 14, 3], [32, 12, 6, 1], [47, 9, 15, 2]], [[9, 12, 13, 1], [24, 9, 5, 2], [36, 9, 17, 3], [49, 11, 10, 0]], [[12, 11, 7, 2], [27, 9, 16, 0], [40, 10, 11, 3], [54, 8, 17, 1]], [[8, 9, 15, 3], [20, 12, 8, 0], [35, 8, 12, 1], [46, 13, 16, 2]], [[11, 9, 12, 1], [23, 10, 7, 3], [37, 11, 14, 2], [51, 9, 9, 0]]].forEach(function (d, n) { d.forEach(function (b, m) { x = n * 120 + b[0];
    if (b[3] === 0) garden(s, x, b[1], b[2], 29, 1, 5, n + m); else if (b[3] === 1) glassy(s, x, b[1], b[2], 29, n & 1, 3, n * 3 + m); else if (b[3] === 2) { box(s, x, b[2], b[1], 29 - b[2], 49); for (y = b[2] + 2; y < 27; y += 3) for (i = 1; i < b[1] - 1; i += 2) put(s, x + i, y, winv(i + n, y)); hrow(s, x - 1, b[2], b[1] + 2, 11); edge(s, x, b[1], b[2], 29); leafy(s, x + 1, b[2] - 1, b[1] - 2, 3, n + m, 0); } else { box(s, x, b[2], b[1], 29 - b[2], 4); for (y = b[2] + 2; y < 27; y += 3) for (i = 1; i < b[1] - 1; i += 3) { put(s, x + i, y, winv(i + m, y)); put(s, x + i + 1, y, winv(i + m, y)); } hrow(s, x, b[2], b[1], 11); edge(s, x, b[1], b[2], 29); }
    if (m === 1 || m === 2) neonv(s, x + (m === 1 ? 1 : b[1] - 2), b[2] + 2, 28, 24 + (n + m) % 3); }); leafy(s, n * 120 + 58, 28, 14, 5, n + 40, 0); leafy(s, n * 120 + 4, 28, 9, 4, n + 50, 0); });
  [[24 + 120, 5], [12 + 240, 7], [20 + 360, 8], [23 + 480, 7], [32, 6]].forEach(function (b) { x = b[0] + 4; for (y = 2; y < b[1]; y++) put(s, x, y, 34); ROD.push([1, x, 2]); });
  /* mills in the shallows: far ones by the last view, one pair by the first */
  [[1, 3, 10, 8], [1, 124, 12, 7], [1, 242, 10, 8], [1, 364, 13, 7], [1, 483, 11, 8], [1, 44, 7, 6], [1, 283, 9, 7], [1, 527, 8, 6]].forEach(function (m, i) { MIL.push([m[0], m[1], m[2], m[3], i * 0.7]); });
  /* the white cable bridge across the fourth view */
  for (x = 426; x < 486; x++) { put(s, x, 26, 34); put(s, x, 27, 35); if (x % 9 === 0) put(s, x, 28, 35); } [440, 470].forEach(function (p) { for (y = 18; y < 31; y++) put(s, p, y, y < 26 ? 34 : 35); for (i = 7; i < 15; i += 7) for (j = 0; j <= i; j++) { y = 19 + Math.round(j * 7 / i); if (y < 26) { put(s, p - j, y, 35); put(s, p + j, y, 35); } } });
  near();
  under();
  halls();
}
/* near city, half the speed of the line: 300 px between two views; towers at 0-150, open water at 150-290 */
function near() {
  var s = L2 = strip(1500, 0, 54), n, x, y, i, j, k, q, e, w;
  /* quay under the towers; its wall and foot */
  for (x = 0; x < 1500; x++) { i = x % 300; if (i < 146 || i > 292) { box(s, x, 37, 1, 2, 27); box(s, x, 39, 1, 15, 28); if (x % 9 === 0) box(s, x, 41, 1, 12, 27); } }
  /* first: white garden towers with waterfalls between their decks */
  garden(s, 8, 27, 2, 37, 1, 9, 0); FAL.push([20, 5, 36, 4], [31, 14, 36, 2]); glassy(s, 40, 17, 11, 37, 0, 4, 3); neonv(s, 43, 13, 37, 24); garden(s, 62, 34, 15, 37, 4, 8, 1); FAL.push([72, 17, 36, 5], [89, 24, 36, 2]); wavy(s, 101, 15, 6, 37, 2); neonv(s, 108, 11, 37, 26); garden(s, 122, 21, 22, 37, 1, 7, 2); FAL.push([130, 23, 37, 3]);
  /* harbour: a mole with a small white light */
  /* second: palm dome and glasshouses; the second line starts here */
  glassy(s, 304, 20, 0, 37, 1, 4, 7); neonv(s, 320, 2, 37, 25); dome(s, 366, 37, 28, 21); garden(s, 396, 26, 9, 37, 1, 9, 3); FAL.push([404, 11, 36, 4], [417, 20, 36, 3]); dome(s, 437, 37, 12, 9);
  /* third: stepped terraces and lilac towers */
  for (k = 0; k < 4; k++) { x = 606 + k * 9; y = 30 - k * 8; box(s, x, y, 58 - k * 15, 9, k & 1 ? 49 : 1); hrow(s, x - 1, y, 60 - k * 15, 11); hrow(s, x, y + 1, 58 - k * 15, 12); for (i = 3; i < 54 - k * 15; i += 5) box(s, x + i, y + 3, 3, 3, winv(i + k, k)); leafy(s, x - 1, y - 1, 9, 5, k + 7, 0); leafy(s, x + 50 - k * 15, y - 1, 8, 4, k + 17, 16); edge(s, x, 58 - k * 15, y, y + 9); } FAL.push([611, 23, 30, 4], [620, 15, 22, 3], [629, 7, 14, 3], [606, 31, 37, 5]);
  wavy(s, 672, 17, 3, 37, 4); neonv(s, 680, 8, 37, 24); garden(s, 694, 24, 13, 37, 4, 8, 4); FAL.push([704, 15, 36, 4]); glassy(s, 722, 18, 19, 37, 0, 4, 9); neonv(s, 737, 21, 37, 25);
  /* fourth: the stadium with its glowing skin */
  stadium(s, 944, 37); garden(s, 996, 23, 5, 37, 1, 8, 6); FAL.push([1004, 7, 36, 4]); glassy(s, 1023, 19, 14, 37, 1, 4, 12); neonv(s, 1027, 16, 37, 26);
  /* fifth: tall glass and hanging gardens */
  garden(s, 1206, 24, 0, 37, 4, 9, 7); FAL.push([1214, 2, 36, 4], [1226, 11, 36, 2]); glassy(s, 1235, 16, 7, 37, 1, 4, 15); neonv(s, 1239, 9, 37, 24); wavy(s, 1257, 16, 12, 37, 6); garden(s, 1279, 30, 18, 37, 1, 7, 9); FAL.push([1288, 20, 36, 5], [1303, 26, 36, 2]); glassy(s, 1314, 15, 3, 37, 0, 4, 17); neonv(s, 1325, 5, 37, 25); garden(s, 1331, 13, 25, 37, 4, 6, 10);
  /* the second line: from tower to tower over the garden bay and the yacht bay */
  [[418, 610], [1038, 1210]].forEach(function (b) { for (x = b[0]; x < b[1]; x++) { if (x % 34 === 20) { box(s, x - 1, 31, 3, 23, 35); put(s, x + 1, 31, 34); } if (!got(s, x, 29) || got(s, x, 29) === 35) { put(s, x, 28, 34); put(s, x, 29, 35); put(s, x, 30, 8); } } });
  /* islands and quays in the open water: gardens low over the water */
  [[164, 22, 0], [462, 34, 1], [548, 26, 0], [760, 20, 2], [866, 18, 0], [1070, 40, 1], [1150, 24, 0], [1372, 30, 0], [1450, 26, 1]].forEach(function (g, m) { x = g[0]; w = g[1]; for (i = 0; i < w; i++) { e = i < 2 || i > w - 3 ? 1 : 0; box(s, x + i, 34 + e, 1, 1, 36); box(s, x + i, 35, 1, 2, e ? 28 : 27); put(s, x + i, 37, 28); } leafy(s, x + 2, 34, 9, 4, m + 60, g[2] ? 16 : 0); leafy(s, x + w - 13, 34, 11, 3, m + 70, g[2] === 2 ? 17 : 0); TRE.push([2, x + 6 + m % 3, 34, 9 + m % 4, g[2] ? 2 : m % 2]); if (w > 25) TRE.push([2, x + w - 8, 34, 8 + (m * 2) % 5, m % 3]); });
  /* trees on roofs and quay */
  [[112, 37, 9, 0], [60, 37, 10, 1], [98, 37, 9, 1], [147, 37, 11, 2], [68, 14, 7, 0], [128, 21, 7, 0], [328, 37, 11, 1], [334, 37, 9, 1], [392, 37, 9, 0], [424, 37, 10, 2], [402, 8, 6, 0], [604, 37, 10, 1], [668, 37, 10, 0], [720, 37, 10, 1], [742, 37, 9, 0], [700, 12, 7, 0], [990, 37, 10, 1], [1021, 37, 11, 0], [896, 37, 9, 0], [904, 37, 11, 1], [1202, 37, 9, 1], [1233, 37, 9, 0], [1255, 37, 11, 1], [1276, 37, 10, 0], [1286, 17, 7, 0], [1346, 37, 11, 2]].forEach(function (q) { TRE.push([2, q[0], q[1], q[2], q[3]]); });
  FAL.forEach(function (f) { for (y = f[1]; y < Math.min(37, f[2] + 1); y++) for (i = -1; i <= f[3]; i++) put(s, f[0] + i, y, i < 0 ? 3 : i === f[3] ? 2 : 8); hrow(s, f[0] - 1, f[1] - 1, f[3] + 2, 11); });
  /* what the canal gives back: the strongest colour of each column in three heights */
  REFL = new Uint8Array(1500 * 5); for (x = 0; x < 1500; x++) for (k = 0; k < 5; k++) { e = 0; for (j = 0; j < 7; j++) { q = got(s, x, 36 - k * 7 - j); for (i = -2; i < 3; i++) if ((w = got(s, x + i, 36 - k * 7 - j)) > 23 && w < 27) q = w; if (q > 23 && q < 27) { e = q; break; } if (q === 45) e = q; if (!e && q) e = q === 11 || q === 12 || q === 41 ? 2 : q; } REFL[k * 1500 + x] = e; }
  REF1 = new Uint8Array(600 * 5); for (x = 0; x < 600; x++) for (k = 0; k < 5; k++) { e = 0; for (j = 0; j < 5; j++) { q = got(L1, x, 28 - k * 5 - j); for (i = -2; i < 3; i++) if ((w = got(L1, x + i, 28 - k * 5 - j)) > 23 && w < 27) q = w; if (q > 23 && q < 27) { e = q; break; } if (q > 19 && q < 24) e = q; if (!e && q) e = q; } REF1[k * 600 + x] = e; }
  calm(REF1, 600, 4); calm(REFL, 1500, 3);
  REFN = new Uint8Array(1500); for (x = 0; x < 1500; x++) for (k = 0; k < 5; k++) { q = REFL[k * 1500 + x]; if (q > 23 && q < 27) REFN[x] = q; }
}
/* water keeps no fine pattern: one colour for n columns, neon first, then a lit window */
function calm(m, w, n) { var x, k, i, b, v; for (k = 0; k < 5; k++) for (x = 0; x < w; x += n) { b = 0; for (i = 0; i < n; i++) { v = m[k * w + x + i]; if (v > 23 && v < 27) { b = v; break; } if (v > 19 && v < 24 || !b) b = v; } for (i = 0; i < n; i++) m[k * w + x + i] = b; } }
/* a big glasshouse: ribs, palms inside, warm at night */
function dome(s, cx, y0, r, h) {
  var x, y, q, u, i, j; for (x = -r; x <= r; x++) { q = Math.sqrt(1 - x * x / ((r + 0.5) * (r + 0.5))); e = Math.round(h * Math.pow(q, 0.8)); for (y = 0; y < e; y++) { u = Math.abs(x) / Math.max(0.4, Math.sqrt(1 - Math.pow(y / (h + 0.5), 2)) * r); put(s, cx + x, y0 - 1 - y, y === e - 1 ? 11 : y % 7 === 6 ? 33 : Math.abs(u - 0.36) < 0.5 / r || Math.abs(u - 0.74) < 0.6 / r || x === 0 ? 33 : x > r * 0.2 ? 31 : 32); } } var e;
  /* palms and beds in there */
  if (r > 20) [[-13, 11], [3, 15], [14, 10], [-4, 9]].forEach(function (p, k) { for (y = 1; y < p[1]; y++) put(s, cx + p[0] + (y > p[1] * 0.6 ? 1 : 0), y0 - y, 5); for (i = -5; i < 6; i++) { j = Math.round(Math.abs(i) * Math.abs(i) * 0.13); if (i && (k * 3 + i) % 4 !== 3) put(s, cx + p[0] + 1 + i, y0 - p[1] + j, i > 0 ? 13 : 14); put(s, cx + p[0] + 1 + Math.round(i * 0.6), y0 - p[1] - 1 + Math.round(i * i * 0.05), 14); } });
  leafy(s, cx - r + 3, y0 - 1, r - 3, r > 20 ? 6 : 4, cx, 16); leafy(s, cx, y0 - 1, r - 3, r > 20 ? 7 : 4, cx + 3, 0); for (x = -r; x <= r; x++) if (x % 7 === 0) put(s, cx + x, y0 - 2, 33);
}
/* the stadium: a low bowl on slanting legs, its skin of large cells, an open mast roof above */
function stadium(s, cx, y0) {
  var x, y, r = 36, q, a, b, k, u; for (x = -r; x <= r; x++) { q = x / r; a = Math.round(17 - 5 * (1 - q * q)); b = Math.round(30 - 2 * q * q); u = Math.asin(clamp(q, -1, 1)) * 57.3 + 90; for (y = a; y < b; y++) put(s, cx + x, y, y === a ? 11 : y === a + 1 ? 1 : y === b - 1 ? 1 : Math.floor(u / 15) !== Math.floor((Math.asin(clamp((x + 1) / r, -1, 1)) * 57.3 + 90) / 15) ? (q > 0 ? 1 : 2) : 45); put(s, cx + x, b, 12); put(s, cx + x, b + 1, 8); for (y = b + 2; y < 37; y++) put(s, cx + x, y, u % 20 < 5 ? 1 : 22); }
  for (k = 0; k < 4; k++) { q = -27 + k * 18; a = Math.round(17 - 5 * (1 - q * q / r / r)); for (y = 5; y < a; y++) put(s, cx + q, y, 34); for (x = 1; x < 9; x++) { put(s, cx + q - x, 5 + Math.round(x * (a - 5) / 9), 35); put(s, cx + q + x, 5 + Math.round(x * (a - 5) / 9), 35); } }
}
/* a flower bed: a low band of leaves with one drift of blossom on it */
function bed(s, x, y, w, v, sd) { var i, j, h; for (i = 0; i < w; i++) { h = 1 + Math.round(1.2 * Math.sin((i + 0.5) / w * PI) + n1(i / 3.2, sd)); for (j = 0; j <= h; j++) put(s, x + i, y - j, j === 0 ? 14 : j >= h - 1 && i > 1 && i < w - 2 ? v || 13 : j > 1 ? 13 : 14); } }
/* the lane under the beam, same speed as the line: canal with lawns, beds and quays */
var LAWN = [[430, 760, 0], [1010, 1330, 1], [1590, 1860, 2], [2230, 2540, 3], [2830, 2960, 0]];
function under() {
  var s = L3 = strip(LAP, 50, 64), x, y, i, m, g, e, q;
  box(s, 0, 50, LAP, 14, 29); LAWN.forEach(function (l, k) { for (x = l[0]; x < l[1]; x++) { i = Math.min(x - l[0], l[1] - 1 - x); e = i < 3 ? 1 : 0; for (y = 53; y < 64; y++) put(s, x, y, i < 2 ? 27 : y > 61 ? (y > 62 ? 28 : 27) : y > 58 && y < 61 ? 40 : Math.floor((x + y * 2) / 16) % 2 ? 36 : 37); }
    for (x = l[0] + 8; x < l[1] - 16; x += 24 + Math.floor(hsh(x) * 16)) { q = 12 + Math.floor(hsh(x * 2.1) * 10); bed(s, x, 57, q, [16, 17, 0, 11][Math.floor(hsh(x * 3.3) * 3.99)], x); } });
  /* low jetties and a quay wall along the canal */
  for (x = 0; x < LAP; x++) if (got(s, x, 60) === 29 && ((x > 180 && x < 260) || (x > 860 && x < 930) || (x > 1980 && x < 2080) || (x > 2640 && x < 2720))) { put(s, x, 56, 34); put(s, x, 57, 35); if (x % 12 < 2) box(s, x, 58, 1, 3, 35); }
  /* leaves nearest of all, faster than the line */
  s = L4 = strip(800, 54, 64); for (i = 0; i < 800; i++) { q = Math.max(0, n1(i / 26, 95) - 0.55) * 1.9 * (0.5 + 0.9 * n1(i / 2.4, 96)); y = Math.round(9 * q); for (m = 0; m < y; m++) put(s, i, 63 - m, m === y - 1 ? 43 : m > y * 0.5 ? 44 : 30); }
}
/* the station stands behind the line; the hall is a building the line runs through: LH its front, with three wide openings */
var STA = { o: 1060, w: 230 }, HALL = { o: 2270, w: 224 };
function halls() {
  var s = LS = strip(STA.w, 0, 54), e, x, y, i, j, k, q, w = STA.w;
  for (x = 0; x < w; x++) { q = x / (w - 1) * 2 - 1; y = Math.round(9 + 5 * q * q); j = Math.min(x, w - 1 - x); if (j > 5) { box(s, x, y + 5, 1, 45 - y, y + 5 < 20 ? 47 : 47); for (k = y + 5; k < 47; k++) put(s, x, k, k < y + 8 ? 46 : (x % 29 < 2) ? 34 : k > 26 && k < 43 && x % 29 > 5 && x % 29 < 26 ? 48 : 47); } box(s, x, y, 1, 2, 11); put(s, x, y + 2, 1); put(s, x, y + 3, 3); put(s, x, y + 4, 12); box(s, x, 47, 1, 1, 1); box(s, x, 48, 1, 6, 3); if (n1(x / 4, 88) > 0.4 && j > 4) { put(s, x, y - 1, 14); if (n1(x / 2.4, 89) > 0.6) put(s, x, y - 2, 13); } }
  /* what stands there: planters with small palms, benches, coloured bands on the wall, hanging lamps */
  for (i = 0; i < 7; i++) { x = 14 + i * 29; q = Math.round(9 + 5 * Math.pow((x + 12) / (w - 1) * 2 - 1, 2)); if (i & 1) { box(s, x + 11, 30, 1, 10, 5); for (j = -9; j < 10; j++) { q = Math.pow(1 - j * j / 100, 0.5); k = 24 - Math.round(q * (1.5 + 5 * n1(j / 2.1 + i * 3, 21))); e = 27 + Math.round(q * (0.5 + 5 * n1(j / 1.7 + i * 5, 25))); box(s, x + 11 + j, k, 1, e - k, 53); box(s, x + 11 + j, k, 1, 1 + Math.round((e - k) * (0.25 + (j + 9) * 0.018)), 52); } q = Math.round(9 + 5 * Math.pow((x + 12) / (w - 1) * 2 - 1, 2)); for (j = 0; j < 15; j++) { k = Math.round(9 * Math.pow(Math.sin((j + 0.5) / 15 * PI), 0.4) * (0.45 + 0.8 * n1(j / 1.9, i + 30))); box(s, x + 4 + j, 41 - k, 1, k, 53); if (k > 1) box(s, x + 4 + j, 41 - k, 1, 2, 52); } box(s, x + 5, 40, 13, 6, 1); } else { box(s, x + 4, 21, 18, 9, 1); box(s, x + 5, 22, 16, 7, [7, 10, 49][i / 2 % 3]); box(s, x + 5, 26, 9, 3, [13, 16, 17][i / 2 % 3]); box(s, x + 14, 23, 4, 2, 24 + i / 2 % 3); box(s, x + 5, 41, 15, 2, 38); } box(s, x + 24, q + 5, 1, 3, 3); box(s, x + 22, q + 8, 5, 2, 46); }
  s = LH = strip(HALL.w, 0, 64); w = HALL.w;
  for (y = 0; y < 64; y++) for (x = 0; x < w; x++) { q = 0; for (i = 0; i < 3; i++) { j = Math.abs(x - (39 + i * 73)); k = y < 26 ? 31 - Math.max(0, 5 - Math.sqrt(Math.max(0, 25 - Math.pow(26 - y, 2)))) : 31; if (y > 20 && y < 54 && j < k) q = j > k - 2 || y < 23 ? 1 : 2; } put(s, x, y, q === 2 ? 0 : q === 1 ? 34 : y > 55 ? 28 : y === 54 || y === 55 ? 27 : y === 19 ? 11 : y === 20 ? 12 : y === 8 ? 11 : y === 9 ? 12 : y < 8 ? (x % 12 < 9 && x % 12 > 1 && y > 1 && y < 7 ? winv(Math.floor(x / 12), 5) : 4) : y > 11 && y < 17 && x % 12 > 1 && x % 12 < 9 ? winv(Math.floor(x / 12), 2) : x < 40 ? 5 : 4); }
  for (x = 0; x < w; x++) for (i = 0; i < 2; i++) { y = i ? 18 : 7; q = n1(x / 3.1, 90 + i); if (q > 0.35) { put(s, x, y, 14); if (q > 0.6) put(s, x, y - 1, hsh(x * 3) > 0.8 ? 16 : 13); if (q > 0.5) for (j = 0; j < 5 * hsh(x * 1.9); j++) put(s, x, y + 3 + j, j & 1 ? 14 : 15); } }
  for (y = 0; y < 64; y++) { if (got(s, 0, y)) put(s, 0, y, 41); if (got(s, w - 1, y)) put(s, w - 1, y, 42); }
}
/*      1          2          3          4          5          6          7          8          9          10         11         12         13         14         15         16         17         18         19         20         21         22         23         24         25         26         27         28         29         30         31         32         33         34         35         36         37         38         39         40         41         42         43         44         45         46         47         48         49         50         51 */
var BASE = [0, '#fffcf4', '#dce4ec', '#a4b4cc', '#ffd8b8', '#d8a49c', '#8ce4dc', '#5cc0c8', '#4c94b0', '#8cc8f4', '#64a0dc', '#ffffff', '#90a8c0', '#8ce07c', '#54bc74', '#389874', '#ff90b8', '#ffdc64', '#c4f0fc', '#ffffff', '#70b8d0', '#68a8cc', '#7cc4d4', '#6098c0', '#70dce0', '#f0a0d0', '#ffd890', '#e8dcd4', '#b4a8b8', '#3ca0c0', '#40987c', '#c4f4f0', '#98dce0', '#f4fcfc', '#f8fafc', '#b0bccc', '#84d878', '#6cc874', '#ff8468', '#c86468', '#f4e0c0', '#a8b4c8', '#ffffff', '#78d088', '#58b480', '#ffd4cc', '#fff0c0', '#dcd8e4', '#a0b4cc', '#c4b8ec', '#9c94cc', '#d4dcf0', '#8cd884', '#4cac74'];
/* how much of a tone turns white under snow */
var SNOWY = [0, 0.05, 0, 0, 0.05, 0, 0.05, 0, 0, 0.05, 0, 1, 0, 0.95, 0.5, 0.15, 0.7, 0.7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0.6, 0, 0, 0.1, 0.35, 0.25, 0.5, 0.2, 0, 0.98, 0.94, 0.9, 0.2, 0.97, 0, 0, 0.98, 0.7, 0.1, 0, 0, 0, 0, 0, 0.1, 0, 0];
var NT = BASE.length, LIT = ['#ffd878', '#ffb87c', '#ffe8a8', '#ffcc88'], NEO = ['#40f4ff', '#ff58c8', '#ffb438'];
function tones(k, z) {
  var P = S.PB[k] || (S.PB[k] = new Float64Array(NT * 3)), i, c, q, wh = A('#f8faff', z), sn = Math.max(sm(cv), slu * 0.5), on, f, r = RIA * (1 - 0.6 * HZ), st = w1.storm;
  for (i = 1; i < NT; i++) { c = A(BASE[i], z); q = SNOWY[i] * sn; if (q > 0) c = mix(c, slu > cv ? A('#d4dce4', z) : wh, q);
    if (i > 19 && i < 24) { f = st > 0.02 ? 1 - st * S.dk[i - 20] : 1; on = sm(clamp((NLIT - 0.1 - (i - 20) * 0.13) / 0.18, 0, 1)) * (1 - HZ * 0.35) * f; c = mix(c, LIT[i - 20], on * (0.92 - 0.35 * z)); if (N > 0.3 && on < 0.5) c = mix(c, '#101c40', 0.2 * N); }
    else if (i > 23 && i < 27) { f = st > 0.02 ? 1 - st * S.dk[(i - 24) * 2 % 4] : 1; c = mix(c, NEO[i - 24], NEON * f * (0.84 + 0.16 * Math.sin(t * 0.9 + i * 2.1)) * (1 - HZ * 0.3)); }
    else if (i === 45) c = mix(c, mix(mix('#ff7cb0', '#ffb060', 0.5 + 0.5 * Math.sin(t * 0.45)), '#70e8f0', 0.5 + 0.5 * Math.sin(t * 0.31 + 2)), NEON * 0.85 * (st > 0.02 ? 1 - st * S.dk[1] : 1));
    else if (i === 31 || i === 32) c = mix(c, i === 31 ? '#ffe8a8' : '#ffc890', NLIT * 0.72); else if (i === 46) c = mix(c, '#ffe8a4', 0.35 + 0.6 * NLIT); else if (i === 47 || i === 48) c = mix(c, i === 47 ? '#ffcc94' : '#e8a088', NLIT * 0.8 + 0.1); else if (i === 40) c = mix(c, '#ffd890', 0.4 * N + 0.2 * U);
    else if (i === 6 || i === 9 || i === 7 || i === 10) c = mix(c, mix(SK[2], '#ffd878', 0.5), (i === 6 || i === 9 ? 0.85 : 0.4) * r); else if (i === 42) c = mix(c, RIM, 0.8 * r + 0.1); else if (i === 1 || i === 4) c = mix(c, RIM, 0.34 * r); P[i * 3] = c[0]; P[i * 3 + 1] = c[1]; P[i * 3 + 2] = c[2]; }
  return P;
}
function blit(s, off, P) { var y, x, p, v, r, w = s.w, m = s.m, o; off = wrap(off, w); for (y = 0; y < s.h; y++) { p = (s.y0 + y) * W * 3; r = y * w; o = off; for (x = 0; x < W; x++, p += 3) { v = m[r + o] * 3; if (v) { fb[p] = P[v]; fb[p + 1] = P[v + 1]; fb[p + 2] = P[v + 2]; } if (++o === w) o = 0; } } }
/* the same for a piece that stands once on the line */
function once(s, X, P) { var y, x, p, v, r, w = s.w, m = s.m, a = Math.max(0, -X), b = Math.min(w, W - X); if (a >= b) return; for (y = 0; y < s.h; y++) { p = ((s.y0 + y) * W + X + a) * 3; r = y * w; for (x = a; x < b; x++, p += 3) { v = m[r + x] * 3; if (v) { fb[p] = P[v]; fb[p + 1] = P[v + 1]; fb[p + 2] = P[v + 2]; } } } }
/* where a thing at strip place o stands on the screen; f speed, L strip length */
function at(o, f, L) { var x = wrap(o - Math.round(VS * f), L); return x > L - 190 ? x - L : x; }
/* ---------- sky ---------- */
/* fair clouds: rows from the top, [first x, light, half, shade]; lit from the right, flat foot */
var CLOUD = {
  partly: { x: 48, y: 2, r: [[30, 0, 3, 7], [27, 1, 5, 9], [25, 2, 6, 9], [14, 1, 3, 3], [22, 4, 7, 11], [12, 4, 9, 22], [10, 6, 12, 19], [6, 5, 14, 27], [3, 8, 15, 32], [4, 12, 17, 27], [0, 22, 19, 20], [2, 35, 14, 8]] },
  partly2: { x: -6, y: 13, r: [[16, 1, 3, 6], [9, 4, 7, 9], [5, 7, 9, 14], [1, 12, 12, 13], [3, 24, 6, 3]] },
  windy: { x: 64, y: 5, r: [[22, 2, 6, 14], [10, 8, 10, 22], [0, 18, 16, 12], [8, 20, 8, 0]] },
  windy2: { x: 4, y: 18, r: [[20, 2, 8, 16], [6, 12, 14, 12], [0, 22, 8, 0]] },
  hail: { x: 6, y: 9, r: [[18, 2, 4, 8], [12, 4, 8, 14], [4, 10, 12, 20], [0, 22, 16, 12], [6, 26, 10, 0]] }
};
var EDGEP = { /* overcast sheets: lower edge */
  cloudy: [[0, 10], [26, 13], [58, 11], [84, 15], [110, 12], [128, 14]], rain: [[0, 17], [34, 15], [60, 19], [88, 16], [128, 18]], downpour: [[0, 22], [50, 21], [90, 23], [128, 21]], hail: [[0, 7], [24, 9], [52, 6], [78, 3], [100, 0], [128, -2]], sleet: [[0, 16], [26, 19], [60, 16], [90, 20], [128, 17]], snow: [[0, 16], [40, 13], [80, 17], [128, 14]], storm: [[0, 22], [18, 20], [40, 22], [62, 18], [84, 15], [104, 9], [128, 5]]
};
function cloud(m, x0, hi, md, lo) { for (var j = 0; j < m.r.length; j++) { var r = m.r[j], y = m.y + j, x = x0 + r[0]; hl(x, y, r[1], lo); hl(x + r[1], y, r[2], md); hl(x + r[1] + r[2], y, r[3], hi); } }
function sheet(n, a, c, c2, amp) { var p = EDGEP[n], x, y, u; if (a < 0.02) return; for (x = 0; x < W; x++) { y = Math.round(poly(p, x) + amp * (n1((x + S.cl * 1.6) / 17, 31) - 0.5) - (1 - sm(a)) * 30); if (y < 1) continue; vl(x, 0, y, c); u = Math.round(2 + 2 * n1((x + S.cl) / 23, 9)); vl(x, y - u, u, c2); } }
function streaks(n, a, col, y0, y1, th, sd) { for (var i = 0; i < n; i++) { var L = 44 + hsh(i * 3 + sd) * 46, x = 130 - wrap(i * 57 + hsh(i + sd) * 40 + S.cl * (1.2 + hsh(i * 7) * 1.1), 214), y = y0 + (y1 - y0) * hsh(i * 5.3 + sd), b, c; for (b = 0; b < L; b++) { c = th * Math.pow(Math.sin(b / L * PI), 0.8) * (0.5 + n1(b / 9, i + sd)); if (c > 0.4) vl(Math.round(x + b), Math.round(y), Math.round(c), col, a); } } }
function stars() { var i, a = N * clamp(w1.clear + w1.partly * 0.7 + w1.windy * 0.8 + w1.hail * 0.3, 0, 1); if (a > 0.05) for (i = 0; i < 40; i++) px(Math.floor(hsh(i * 17.3 + 4) * W), Math.floor(hsh(i * 29.7 + 8) * 20), i % 6 ? '#c0ccff' : '#ffffff', a * (0.3 + 0.4 * hsh(i) + 0.15 * Math.sin(t * 0.8 + i))); }
function sky() {
  var y, x, q, c, a, hi, md, lo, n;
  for (y = 0; y < HZN + 1; y++) { q = y / HZN * 2; c = q < 1 ? mix(SK[0], SK[1], q) : mix(SK[1], SK[2], Math.min(1, q - 1)); hl(0, y, W, c); }
  stars();
  a = SUN * (1 - N) * (1 - sm(w1.lightning * 2)); x = Math.round(lerp(SXD, SXU, sm(U + N))); y = Math.round(lerp(SYD, SYU, sm(U + N)) + N * 16 + (1 - clamp((SUN - 0.3) * 2.5, 0, 1)) * (U > 0.5 ? 14 : -40) - 40 * sm(S.sh) * D);
  if (a > 0.02) { glow(x, y, U > 0.3 ? 34 : 13, mix('#fff0b0', mix(SK[2], '#ff9840', 0.5), U), (0.26 + 0.2 * U) * a); disc(x, y, 4 + Math.round(2 * U), mix(SK[2], mix('#fff4a8', '#fffad8', U), clamp(a * 1.3, 0, 1))); }
  if (N * MOON > 0.03) { y = MY + Math.round((1 - N) * 22); glow(MX, y, 15, '#90b0f0', 0.36 * N * MOON * (1 - sm(w1.lightning * 2))); disc(MX, y, 4, mix(SK[1], '#fffae0', clamp(MOON * 1.2, 0, 1)), (1 - sm(w1.lightning * 2))); if (MOON > 0.6 && w1.lightning < 0.2) { rect(MX + 1, y - 2, 2, 2, '#e0d8c8'); px(MX - 2, y + 2, '#e0d8c8'); } }
  hi = mix(mix(C('#ffffff'), mix(SK[2], '#fff4d8', 0.4), U), mix(SK[2], '#ffffff', 0.35), N); md = mix(mix(C('#e4f0f8'), mix(SK[1], SK[2], 0.45), U), mix(SK[1], SK[2], 0.5), N); lo = mix(mix(C('#b8d4ec'), mix(SK[0], SK[1], 0.75), U), mix(SK[0], SK[1], 0.8), N);
  for (n = 0; n < CN.length; n++) { q = S.m[n]; if (q < 129 && q > -80) cloud(CLOUD[CN[n]], Math.round(q + Math.sin(t * 0.05 + n) * 2), hi, md, lo); }
  a = w1.clear; if (a > 0.03) streaks(2, a * 0.5, mix(SK[1], '#ffffff', 0.5), 17, 21, 1.4, 3);
  overcast();
  if (S.sfr.on) STORMF.draw(S.sfr, fb, 128, 64, [D, U, N], SK, null, null);
}
var CN = Object.keys(CLOUD);
function overcast() {
  var a, x, y;
  sheet('cloudy', w1.cloudy, mix(SK[0], SK[1], 0.25), mix(SK[0], SK[2], 0.4), 3); a = w1.cloudy; if (a > 0.03) streaks(4, 0.5 * a, mix(SK[1], SK[2], 0.3), 2, 9, 2, 5);
  sheet('sleet', w1.sleet, mix(SK[0], SK[1], 0.2), mix(SK[0], SK[2], 0.25), 4);
  sheet('rain', w1.rain, mix(SK[0], SK[1], 0.25), mix(SK[0], SK[2], 0.22), 3); a = w1.rain; if (a > 0.03) streaks(5, 0.45 * a, mix(SK[0], '#142040', 0.16), 1, 10, 3, 7);
  sheet('downpour', w1.downpour, mix(SK[0], SK[1], 0.3), mix(SK[0], SK[2], 0.2), 2);
  sheet('hail', w1.hail, mix(SK[0], '#3c5888', 0.35), mix(SK[0], mix(SK[2], '#ffffff', 0.3), 0.5), 4);
  sheet('snow', w1.snow, mix(SK[0], SK[1], 0.4), mix(SK[1], SK[2], 0.35), 2);
  sheet('storm', w1.storm, mix(SK[0], '#182438', 0.16), mix(SK[0], SK[2], 0.22), 6); a = w1.storm; if (a > 0.3) for (x = 0; x < W; x++) { y = Math.round(poly(EDGEP.storm, x) * 0.5 + 4 * n1((x - S.cl) / 19, 8)); vl(x, y, 3, mix(SK[0], SK[1], 0.32), a); }
}
/* a bolt that finds the rod on a tower: k 0 far skyline under the thunderhead, 1 a tower across the water in the storm */
function bolt() {
  var i, x, y, b = 0, r, xs, d, px0, py0, a = sm((fl - 0.1) / 0.3), c; if (a < 0.02 || S.fn % 2) return;
  for (i = 0; i < ROD.length; i++) { r = ROD[i]; if (w1.lightning > 0.5 ? r[0] !== 0 : r[0] !== 1) continue; xs = at(r[1], r[0] ? 0.2 : 0.12, r[0] ? 600 : 360); if (xs > 8 && xs < 122) { b = r; x = xs; } } if (!b) return;
  y = b[2]; c = mix(SK[2], '#fffbe8', 0.8); if (b[0]) { px0 = x + 13; py0 = 0; if (y < 4) { hl(x - 1, 1, 3, c, a); glow(x, 1, 13, '#fff0d0', a * 0.6); } return; } px0 = 47; py0 = 8; d = [[53, 7], [55, 9], [58, 9], [x, y]]; for (i = 0; i < 4; i++) { line(px0, py0, d[i][0], d[i][1], c, a); px0 = d[i][0]; py0 = d[i][1]; } glow(x, y, 6, '#fff0d0', a * 0.5);
}
function rainbow() { /* only while the sun stands behind the viewer; its centre lies below the horizon */
  var a = S.rb * D, cols, x, i, r, d, y; if (a < 0.02) return; cols = ['#ff6c6c', '#ffb850', '#fff080', '#70d890', '#68b0ff', '#b088f4']; for (x = 18; x < 126; x++) for (i = 0; i < 6; i++) { r = 54 - i; d = r * r - (x - 72) * (x - 72); if (d < 0) continue; y = Math.round(58 - Math.sqrt(d)); if (y < HZN + 1) px(x, y, cols[i], a * 0.5); } }
/* the cargo airship: a long hull pointed at both ends, small fins, a container garden slung close under it */
var AH = [1, 2.4, 3.2, 3.9, 4.4, 4.7, 5, 5, 5, 5, 5, 5, 5, 5, 5, 4.8, 4.6, 4.4, 4.2, 4, 3.8, 3.6, 3.3, 3, 2.7, 2.4, 2, 1.7, 1.4, 1, 0.6];
function airship() {
  var x = Math.round(S.bl), y = 8 + Math.round(Math.sin(t * 0.3) * 1), i, h, u, a = A('#fff4e8', 0.25), b = A('#e4d0d8', 0.25), c = A('#b89cb8', 0.25), d = A('#ff80a4', 0.25); if (x > 132 || x < -40) return;
  for (i = 0; i < 5; i++) { hl(x + 24 + i, y - 2 - i, 7 - i + (i > 2 ? 1 : 0), d); hl(x + 24 + i, y + 2 + i, 7 - i + (i > 2 ? 1 : 0), d); }
  for (i = 0; i < 31; i++) { h = Math.round(AH[i]); vl(x + i, y - h, h * 2 + 1, b); vl(x + i, y - h, Math.max(1, Math.round(h * 0.7)), a); if (h > 1) vl(x + i, y + Math.round(h * 0.5), h - Math.round(h * 0.5) + 1, c); if ((i === 9 || i === 10 || i === 20 || i === 21) && h > 2) vl(x + i, y - h, h * 2 + 1, d); }
  hl(x + 28, y, 5, d); rect(x + 9, y + 6, 12, 1, c); rect(x + 9, y + 7, 12, 2, A('#5c88a8', 0.2)); for (i = 0; i < 13; i++) if (hsh(i * 3.3) > 0.3) px(x + 9 + i, y + 6, A(i % 4 ? '#6cc878' : '#ff90b8', 0.2)); if (NLIT > 0.2) { for (i = 0; i < 4; i++) px(x + 10 + i * 3, y + 8, '#ffe098', NLIT); px(x, y, '#ff7060', 0.6 * NLIT); }
}

/* ---------- water ---------- */
function sea() {
  var y, q, c, i, x, w, f, top = mix(SK[2], WQ, 0.45), deep = mix(WQ, '#103068', 0.12 + 0.1 * D), lt = mix(SK[2], '#ffffff', 0.4), ic = mix(SK[2], '#f4faff', 0.6);
  for (y = HZN + 1; y < SEAB; y++) { q = Math.floor(Math.pow((y - HZN) / 24, 0.7) * 7) / 7; c = q < 0.5 ? mix(top, WQ, q * 2) : mix(WQ, deep, q * 2 - 1); hl(0, y, W, c); }
  hl(0, HZN + 1, W, mix(top, deep, 0.3), 0.5);
  if (U * SUN > 0.05) path(SXU, U * SUN, mix(SK[2], '#fff0a8', 0.5)); if (N * MOON > 0.05) path(MX, N * MOON * 0.9, C('#dce8ff'));
  /* long lines and glints that slide past, faster the nearer they lie; floes in the snow */
  for (i = 0; i < 30; i++) { q = hsh(i * 5.7); y = HZN + 2 + Math.floor(q * 12); f = 0.13 + (y - HZN) * 0.022; x = wrap(hsh(i * 3.9) * 170 - VS * f - t * WD * 3, 170) - 26; w = 5 + Math.round(q * 13); if (cv > 0.02 && i % 2) hl(Math.round(x), y, Math.round(w * 1.3), ic, sm(cv * 1.6 - 0.6 * hsh(i))); else hl(Math.round(x), y, w, i % 3 ? lt : deep, (i % 3 ? 0.3 + 0.35 * D * SUN * (0.5 + 0.5 * Math.sin(t * 1.3 + i * 2)) : 0.3)); if (chop > 0.05 && i % 3 === 0 && y > HZN + 3) crest(Math.round(x + 4), y, 6 + w * 0.6, mix(lt, '#ffffff', 0.5)); }
}
/* a whitecap: thin slanting crest, foam streaks behind it */
function crest(x, y, w, c) { var i, u = 0.5 + 0.5 * Math.sin(t * 1.1 + x * 0.07 + y), n = Math.round(w * u); if (u < 0.25) return; for (i = 0; i < n; i++) px(x + i, y - (i > n * 0.3 && i < n * 0.75 ? 1 : 0), c, chop * 0.9); hl(x + n + 1, y, 3, c, 0.4 * chop); }
function path(x0, a, col) { for (var y = HZN + 1; y < SEAB; y++) { var q = y - HZN, n = Math.sin(t * 1.2 + y * 1.7), m = Math.sin(t * 0.9 + y * 2.9 + 1), w = 5 + Math.round(q * 0.3 + 2.2 * n), s = 1 - chop * 0.35; hl(Math.round(x0 - w / 2 + m * (0.4 + q * 0.09)), y, w, col, a * 0.85 * s); if ((y & 1) && m > 0) hl(Math.round(x0 + (n > 0 ? 6 : -10) + q * 0.1), y, 4, col, a * 0.5 * s); } }
/* boats keep to their own lanes: 0 1 ferries, 2 a yacht, 3 a barge with trees */
var BOAT = [[60, 28, 19, 2.6], [380, 30, 24, -2.2], [250, 27, 9, 1.4], [500, 29, 21, 1.8]];
function boats() {
  for (var k = 0; k < 4; k++) { var b = BOAT[k], x = at(b[0] + wrap(t * b[3], 600), 0.27, 600), y = b[1], w = b[2], d = b[3] > 0 ? 1 : -1, i, j, bob = Math.sin(t * (1 + chop) + k * 2) * (0.3 + 0.9 * chop) > 0.55 ? 1 : 0, wh = A('#ffffff', 0.35), sh = A('#b8c4d8', 0.35), li = mix(A('#5c98b8', 0.35), '#ffe090', clamp(NLIT, 0, 1)), h; if (x < -40 || x > W + 10) continue; y += bob;
    hl(d > 0 ? x - 9 : x + w, y + 3, 9, mix(SK[2], '#ffffff', 0.5), 0.55);
    if (k === 2) { rect(x, y + 2, 9, 1, wh); rect(x + 1, y + 3, 7, 1, sh); vl(x + 4, y - 7, 9, sh); if (WD < 0.7 && S.sl > 0.03) for (j = 0; j < 8 * S.sl; j++) { hl(x + 5, y + 1 - j, Math.round((8 - j) * 0.6) + 1, A('#fff4e0', 0.3)); if (j < 6) hl(x + 1 + Math.round(j * 0.5), y + 1 - j, Math.max(1, 3 - Math.round(j * 0.5)), A('#ff9c80', 0.3)); } continue; }
    if (k === 3) { rect(x, y + 1, w, 3, A('#3c8890', 0.35)); hl(x, y + 1, w, wh); for (i = 2; i < w - 6; i++) { h = Math.round(1 + 3 * n1(i / 1.8, 77)); vl(x + i, y + 1 - h, h, A(h > 2 ? '#74cc7c' : '#4ca874', 0.3)); } rect(x + w - 5, y - 2, 4, 3, wh); px(x + w - 4, y - 1, li); px(x + w - 3, y - 1, li); continue; }
    rect(x, y + 1, w, 2, wh); rect(x + 1, y + 3, w - 2, 1, A(k ? '#f0785c' : '#5c78d0', 0.35)); rect(x + 2, y - 1, w - 5, 2, sh); for (i = 3; i < w - 5; i += 2) px(x + i, y - 1, li); hl(x + 1, y - 2, w - 4, wh); rect(x + (d > 0 ? w - 9 : 4), y - 4, 5, 2, wh); hl(x + (d > 0 ? w - 7 : 5), y - 4, 3, li); if (cv > 0.4) hl(x + 2, y - 2, w - 6, '#ffffff'); }
}
/* fountains on the lake and by the harbour: five jets that rise and sink in time */
var JET = [[790, 0], [800, 1], [810, 2], [820, 3], [830, 4], [196, 2], [207, 3], [218, 2]];
function fountains() {
  var a = S.jt, i, k, h, x, y, g, u, c = mix(mix(SK[2], '#ffffff', 0.72), NEO[1], 0.3 * N), c2 = mix(mix(SK[2], WQ, 0.35), NEO[0], 0.45 * N); if (a < 0.03) return;
  for (k = 0; k < JET.length; k++) { x = at(JET[k][0], 0.5, 1500); if (x < -12 || x > W + 12) continue; h = a * (k > 4 ? 7 + 4 * Math.sin(t * 0.9 + JET[k][1] * 1.1) : 11 + 6 * Math.sin(t * 0.8 + JET[k][1] * 1.25) + 3 * Math.sin(t * 0.37)); g = WD * gust(x) * 7; for (y = 0; y < h; y++) { u = y / h; px(x - g * u * u, 33 - y, c); if (u < 0.75) px(x + 1 - g * u * u, 33 - y, c2); if (u < 0.35) px(x - 1 - g * u * u, 33 - y, c2); }
    for (i = 0; i < 8; i++) { u = wrap(t * 0.8 + i / 8 + k * 0.31, 1); y = 33 - h + u * u * h * 1.05; if (y > 34) continue; vl(Math.round(x + (i & 1 ? 1 : -1) * (0.8 + 3.8 * u) - g * (1 - 0.2 * u) - g * u * 0.6), Math.round(y), 1 + (i % 3 ? 1 : 0), i % 3 ? c2 : c); } hl(x - 4, 34, 9, c, 0.55); }
}
/* the canal under the beam: colours of the towers drawn out into long bands, broken by the wind */
function canal(P) {
  var x, y, k, q, v, p, c = mix(WQ, SK[1], 0.25), c2 = mix(WQ, '#0c2850', 0.16), o = Math.round(VS), m = L3.m, i, r, g, b, off = Math.round(VS * 0.5), of1 = Math.round(VS * 0.2), str = clamp(0.34 + 0.3 * wet + 0.34 * NEON - 0.2 * chop - 0.3 * cv, 0.08, 0.86) * (1 - 0.6 * HZ), sh, li = mix(SK[2], '#ffffff', 0.5), al, X; if (o < 0) o = 0;
  for (y = 53; y < 64; y++) { k = y - 53; sh = Math.round(1.6 * Math.sin(y * 2.1 + t * (1.4 + WD)) * (0.5 + chop + 0.2 * WD)); al = str * (1 - k * 0.035); q = REFL.length / 5; i = Math.min(4, k >> 1); for (x = 0; x < W; x++) { X = wrap(x + o, LAP); v = m[(y - 50) * LAP + X]; if (v !== 29) { if (S.fd < 0.02 || v === 27 || v === 28) continue; if (n1(X / 13, 41) * 0.7 + n1(X / 5 + y * 0.9, 42) * 0.3 > S.fd * 1.05) continue; }
      v = (REFL[i * q + wrap(x + off + sh, q)] || REF1[i * 600 + wrap(x + of1 + sh, 600)]) * 3; p = (y * W + x) * 3; r = k < 5 ? c : c2; g = v ? (v > 71 && v < 80 ? al + (0.95 - al) * NEON * 0.85 : v > 59 && v < 71 ? al + (0.8 - al) * NEON * 0.6 : al) : al * 0.6; if (v) { b = P[v]; fb[p] = r[0] + (b - r[0]) * g; fb[p + 1] = r[1] + (P[v + 1] - r[1]) * g; fb[p + 2] = r[2] + (P[v + 2] - r[2]) * g; } else { fb[p] = r[0] + (SK[1][0] - r[0]) * g; fb[p + 1] = r[1] + (SK[1][1] - r[1]) * g; fb[p + 2] = r[2] + (SK[1][2] - r[2]) * g; } } }
  for (i = 0; i < 16; i++) { y = 55 + Math.floor(hsh(i * 5.1) * 9); X = Math.floor(hsh(i * 3.7) * 170); x = Math.round(wrap(X - VS * (0.9 + (y - 55) * 0.03), 170) - 22); if (L3.m[(y - 50) * LAP + wrap(x + o, LAP)] !== 29 && S.fd < 0.5) continue; hl(x, y, 6 + i % 8, li, 0.32 + 0.2 * Math.sin(t * 1.7 + i)); if (chop > 0.1 && i % 2) crest(x, y, 11, li); }
}
/* the lit lamps and neon also stand on wet lawns and quays */
function wetlawn() { var i, x, y, X, v, a = clamp(wet - slu * 0.3, 0, 1) * (1 - cv), c = mix(SK[2], '#ffffff', 0.35); if (a < 0.03) return; for (i = 0; i < 12; i++) { X = i * 250 + Math.floor(hsh(i) * 200); x = at(X, 1, LAP); if (x < -30 || x > W) continue; for (y = 0; y < 3; y++) { v = got(L3, X + 6, 58 + y); if (v === 40 || v === 36 || v === 37) hl(x + y * 3, 58 + y, 24 - y * 5, c, 0.5 * a); } } }

/* ---------- gardens, falls and mills ---------- */
/* water that leaps from deck to deck: broken streams; the wind blows it out as a veil, the frost makes icicles of it */
function falls() {
  var i, e, x, y, j, w, q, v, c = mix(mix(SK[2], '#ffffff', 0.75), WQ, 0.08), c2 = mix(mix(WQ, SK[2], 0.5), '#ffffff', 0.18), ice = mix(A('#dcf0ff', 0.1), '#ffffff', 0.25), ic2 = A('#90b8e4', 0.1), fr, g, sh, L, k;
  if (N > 0.05) { c = mix(c, NEO[0], 0.16 * N); c2 = mix(c2, NEO[0], 0.25 * N); }
  for (i = 0; i < FAL.length; i++) { e = FAL[i]; x = at(e[0], 0.5, 1500); if (x < -14 || x > W + 14) continue; w = e[3] + S.fa * (e[3] + 2); L = e[2] - e[1];
    for (j = Math.floor(-S.fa * (e[3] + 2) / 2); j < w - S.fa * (e[3] + 2) / 2; j++) { fr = cv > 0.3 + 0.6 * hsh(j * 3.3 + i) || S.sl2 > 0.4 + 0.6 * hsh(j * 2.7 + i); g = WD * (0.4 + gust(x)) * (hsh(j + i * 3) * 0.6 + 0.7);
      if (fr) { v = Math.round(L * (0.35 + 0.6 * hsh(j * 5.1 + i * 2))); vl(x + j, e[1], v, j & 1 ? ice : ic2); if (v > 4) vl(x + j, e[1] + Math.round(v * 0.3), 2, j & 1 ? ic2 : ice); continue; }
      k = j <= -S.fa * (e[3] + 2) / 2 || j > w - S.fa * (e[3] + 2) / 2 - 1.5 ? 1 : 0; for (y = 0; y < L; y++) { q = y * 0.11 - t * (1.7 + S.fa) + hsh((j >> 1) * 7.7 + i * 1.3) * 5 + (j & 1) * 0.2; v = q - Math.floor(q); sh = g > 0.3 ? g * 6 * Math.pow(y / 12, 1.5) : 0; if (sh > 1 && hsh(y * 3.7 + j * 1.9 + Math.floor(q)) < Math.min(0.6, sh * 0.06)) continue; if (k && v > 0.62) continue; px(x + j - sh, e[1] + y, v < 0.62 ? c : c2); } }
    if (cv < 0.6) for (k = 0; k < 6 + 5 * S.fa; k++) { q = wrap(t * 1.1 + k * 0.17 + i * 0.3, 1); px(x + e[3] / 2 + (k % 2 ? 1 : -1) * (1 + (3 + 2 * S.fa) * q) - WD * 4 * q, e[2] - (3 + 3 * S.fa) * 4 * q * (1 - q) * hsh(k + i), c, 0.8); } }
}
/* what hangs from the decks sways; far ones hardly */
function vines(lay) { var i, e, x, j, g, sn = sm(cv), a = A('#48ac74', 0.12), b = A('#6cc47c', 0.12), fa = A('#48ac74', 0.5), wh = A('#eef6ff', 0.1), x2 = Math.round(VS * 0.5), x1 = Math.round(VS * 0.2); for (i = 0; i < VIN.length; i++) { e = VIN[i]; if (e[0] !== lay) continue; if (lay === 2) { x = e[1] - x2; x = wrap(x, 1500); if (x > 1490) x -= 1500; } else { x = wrap(e[1] - x1, 600); } if (x > W + 3) continue; g = WD * (0.3 + gust(x)) + 0.05 * Math.sin(t * 1.3 + e[1]); for (j = 0; j < e[3]; j++) px(x - g * j * 0.55, e[2] + j - (g > 0.8 && j > 3 ? 1 : 0), sn > 0.4 + 0.5 * hsh(i) && j < 2 ? wh : e[0] === 1 ? fa : e[4] ? a : b); } }
/* one tree: 0 broad, 1 slim, 2 palm; it leans over in the wind and carries snow; lit from the right */
function tree(x, y, h, k, z, sd) {
  var g = WD * (0.35 + 1.1 * gust(x)) + 0.12 * Math.sin(t * 1.1 + sd), le = g * h * 0.29, i, j, u, r, X, a = A('#90e080', z), b = A('#58bc74', z), c = A('#3c9470', z), st = A('#b48c8c', z), sn = sm(cv * 1.3 - 0.3 * hsh(sd)), wh = A('#f8fcff', z), hz, l;
  if (k === 2) { for (j = 0; j < h; j++) { u = j / h; px(x - le * u * u, y - j, st); } X = x - le; for (i = 0; i < 7; i++) { l = 5 + (i * 3 + sd) % 3; u = [-1, -0.8, -0.35, 0.05, 0.45, 0.8, 1][i]; for (j = 1; j <= l; j++) { r = j / l; px(X + u * j - g * r * r * 3.4, y - h - Math.sin(PI * Math.min(1, r * 0.9)) * (2.6 - Math.abs(u)) + r * r * 3.4 * Math.abs(u) - g * r * 0.8, sn > 0.5 && r < 0.6 ? wh : i > 3 ? a : i & 1 ? b : c); if (r < 0.75) px(X + u * j - g * r * r * 3.4, y - h + 1 - Math.sin(PI * Math.min(1, r * 0.9)) * (2.6 - Math.abs(u)) + r * r * 3.4 * Math.abs(u) - g * r * 0.8, i > 3 ? b : c); } } return; }
  hz = k ? 2 : Math.round(h * 0.3); for (j = 0; j < hz + 1; j++) px(x - le * j * j / h / h, y - j, st);
  for (j = hz; j <= h; j++) { u = (j - hz) / (h - hz); r = k ? 2.3 * Math.pow(Math.sin(PI * (0.12 + 0.86 * u)), 0.8) : h * 0.46 * Math.pow(Math.sin(PI * (0.1 + 0.84 * u)), 0.6); l = r + 1.7 * (n1(j / 1.5 + sd * 7, 3) - 0.5); r = r + 1.7 * (n1(j / 1.7 + sd * 5, 9) - 0.5); X = Math.round(x - le * (j / h) * (j / h)); l = Math.max(0, Math.round(l)); r = Math.max(0, Math.round(r)); hl(X - l, y - j, l + r + 1, b); hl(X - l, y - j, Math.max(1, Math.round((l + r) * (0.45 - 0.35 * u))), c); hl(X + r - Math.round(r * (0.3 + 0.6 * u)), y - j, 1 + Math.round(r * (0.3 + 0.6 * u)), a); if (sn > 0.05 && (u > 0.72 || hsh(j * 3.3 + sd) > 0.72)) { i = Math.round((l + r + 1) * sn * (u > 0.72 ? 1 : 0.6)); hl(X + r + 1 - i, y - j, i, wh); } }
}
function trees() { for (var i = 0; i < TRE.length; i++) { var e = TRE[i], x = at(e[1], 0.5, 1500); if (x > -9 && x < W + 9) tree(x, e[2], e[3], e[4], 0.12, i); } }
/* mills with three slim straight blades; the wind sets their pace; in the storm they are braked, blades in a Y */
function mills() {
  var i, m, x, k, a, c = A('#ffffff', 0.4), d = A('#b4c4dc', 0.4), r; for (i = 0; i < MIL.length; i++) { m = MIL[i]; x = at(m[1], 0.2, 600); if (x < -10 || x > W + 10) continue; for (k = m[2]; k < 31; k++) { px(x, k, c); if (k > 21) px(x - 1, k, d); } rect(x - 1, m[2] - 1, 2, 2, c); a = S.mi + m[4]; for (k = 0; k < 3; k++) { r = a + k * TAU / 3; stroke(x, m[2], x + Math.sin(r) * m[3], m[2] - Math.cos(r) * m[3], 0.42, c, 0.95); } if (N > 0.2) px(x, m[2] - 1, '#ff6c60', N * (0.5 + 0.4 * Math.sin(t * 1.5))); }
}
/* the second line: a white and teal train rushes the other way between two towers */
var LINE2 = [[418, 610], [1038, 1210]];
function other() {
  if (S.o2 < -80) return; var b = LINE2[S.on], a0 = b[0] - Math.round(VS * 0.5), k, i, x, X, c1 = A('#ffffff', 0.14), c2 = A('#38b4b8', 0.14), c3 = A('#b8c8dc', 0.14), g = mix(A('#3c6c90', 0.14), '#ffe4a0', clamp(NLIT * 1.1, 0, 1)); a0 = wrap(a0 + 300, 1500) - 300; if (a0 > W || a0 + b[1] - b[0] < 0) return;
  for (i = 0; i < 74; i++) { X = Math.round(S.o2) + i; if (X < 0 || X >= b[1] - b[0]) continue; x = a0 + X; if (x < 0 || x >= W) continue; k = i < 5 ? 5 - i : 0; if (i % 25 === 24) { vl(x, 23, 4, c3); continue; } if (got(L2, b[0] + X, 24) && X > 4 && X < b[1] - b[0] - 4 && got(L2, b[0] + X, 24) !== 34) continue; vl(x, 21 + (k > 3 ? 3 : k > 1 ? 1 : 0), 7 - (k > 3 ? 3 : k > 1 ? 1 : 0), c1); if (i > 2 && i % 25 > 1 && i % 25 < 23) vl(x, 23, 2, g); px(x, 26, c2); px(x, 27, c3); if (cv > 0.4) px(x, 21, '#ffffff'); }
  if (NLIT > 0.2 && a0 + S.o2 > 0) glow(a0 + S.o2, 25, 5, '#fff0c0', 0.5 * NLIT);
}
/* sprinklers turn over the roof gardens on dull days: thin fans of drops */
function sprinkle(a) { var i, k, q, e, x; for (i = 0; i < TRE.length; i += 2) { e = TRE[i]; x = at(e[1], 0.5, 1500) + 9; if (x < -9 || x > W + 9) continue; for (k = 0; k < 9; k++) { q = wrap(t * 0.9 + k / 9, 1); px(x + (k % 2 ? 1 : -1) * q * (4 + k % 3 * 2), e[2] - 1 - 5 * 4 * q * (1 - q) * (0.6 + 0.13 * (k % 4)), '#ffffff', 0.85 * a); } } }

/* ---------- mist ---------- */
/* fog lies over the ground: solid below y1, torn above it, drifting slowly */
function bank(y0, y1, f, sd, a) { if (a < 0.02) return; var x, y, q, c = mix(SK[1], SK[2], 0.6), p, u, o = VS * f + t * 1.5; for (x = 0; x < W; x++) { q = y0 + 9 * (n1((x + o) / 26, sd) - 0.5) + 4 * (n1((x + o * 1.1) / 9, sd + 1) - 0.5); for (y = Math.max(0, Math.floor(q)); y < y1; y++) { u = clamp((y - q) / (y1 - y0) * 1.7, 0, 1) * a; u = Math.round(u * 6) / 6; p = (y * W + x) * 3; fb[p] += (c[0] - fb[p]) * u; fb[p + 1] += (c[1] - fb[p + 1]) * u; fb[p + 2] += (c[2] - fb[p + 2]) * u; } } }
/* ---------- the line and the train ---------- */
var TY = 34, BT = 50, NOSE = 107;
function beam() {
  var x, y, X, o = Math.round(VS), c1 = A('#ffffff', 0), c2 = A('#d4dce8', 0), c3 = A('#94a4c0', 0), c4 = A('#647898', 0), sn = Math.max(cv, S.ha * 0.8, slu * 0.7), wh = slu > cv ? A('#d8e0e8', 0) : A('#fbfdff', 0), i, ne = NEO[0], k;
  for (i = -1; i < 3; i++) { x = i * 75 - wrap(o, 75) + 20; y = BT + Math.round(rise(x + o)) + 4; rect(x, y, 6, 2, c3); rect(x + 1, y + 2, 4, 14, c2); vl(x + 1, y + 2, 14, c4); vl(x + 4, y + 2, 14, c1); if (cv > 0.3) hl(x - 1, y, 2, wh); }
  for (x = 0; x < W; x++) { X = x + o; y = BT + Math.round(rise(X)); vl(x, y, 1, c1); vl(x, y + 1, 2, c2); vl(x, y + 3, 1, c3); vl(x, y + 4, 1, c4); if (wrap(X, 25) === 0) vl(x, y + 1, 3, c3); if (NEON > 0.05) px(x, y + 3, ne, NEON * 0.8); if (sn > 0.03 && hsh(wrap(X, LAP) * 1.7) < sn * 1.5) { k = sn > 0.6 && n1(X / 3, 71) > 0.4 && x > NOSE + 3 ? 1 : 0; vl(x, y - k, 1 + k, wh); } if (wet > 0.05) px(x, y, mix(SK[2], '#ffffff', 0.4), wet * (0.3 + 0.3 * n1(X / 7, 72))); }
}
/* water runs off the beam; in a downpour it shoots from the spouts at every joint */
function drips() {
  var i, X, x, y, j, k, q, h, o = Math.round(VS), a = clamp(wet, 0, 1), c = mix(SK[2], '#ffffff', 0.7), c2 = mix(mix(WQ, SK[2], 0.5), '#ffffff', 0.2), ic = A('#e8f4ff', 0);
  if (a > 0.05) for (i = -1; i < 12; i++) { X = (Math.floor(o / 12.5) + i) * 12.5; x = Math.round(X - VS); y = BT + 5 + Math.round(rise(X)); if (i & 1 ? hsh(wrap(X, LAP)) > a : hsh(wrap(X, LAP)) > a * 1.2) continue; q = wrap(t * 1.7 + hsh(wrap(X, LAP) * 3), 1); vl(x - q * 2, y + q * q * 12, 2, c, 0.9); if (S.fd > 0.05 && wrap(X, 25) < 1) for (j = 0; j < 12; j++) { q = wrap(j * 0.17 - t * 2.6 + i * 0.3, 1); k = Math.round(x + 1 - j * j * 0.03 - j * 0.25); hl(k, y + j, S.fd > 0.5 ? 2 : 1, q < 0.55 ? c : c2); if (S.fd > 0.6 && j > 2) px(k + 2, y + j, c2); } }
  a = Math.max(slu, cv * 0.8); if (a > 0.1) for (x = 0; x < W; x++) { X = wrap(x + o, LAP); q = hsh(X * 2.9); if (q < 0.36) { h = Math.round(a * (1 + 13 * q)); vl(x, BT + 5 + Math.round(rise(x + o)), h, ic, 0.95); } }
}
/* each car keeps its own height and lean, as the beam under it asks */
function train() {
  var o = VS, k, x0, x1, dy, le, gl = mix(A('#28507c', 0), '#1c3868', 0.4 * N), li = S.il, c = [];
  for (k = 2; k >= 0; k--) { x1 = NOSE - k * 41 - (k ? 6 : 0); x0 = k ? x1 - 39 : NOSE - 45; if (k === 0) { x1 = NOSE; } dy = Math.round(rise(o + (x0 + x1) / 2) + 0.55 * w1.storm * Math.sin(t * 1.9 - k * 1.1)); le = lean(o + (x0 + x1) / 2) + 1.3 * w1.storm * Math.sin(t * 1.9 + 0.8 - k * 1.1); car(x0, x1, TY + dy, le, k === 0, gl, li, k); }
}
/* a signal beside the beam before every open view: green, but red where the train is to wait out the lightning. It stands on our side, so the train passes behind it */
var SIG = 424;
function signal() {
  var X = SIG + 600 * Math.ceil((VS - SIG - 8) / 600), x = Math.round(X - VS), y = BT + Math.round(rise(X)), q, red, gr, b = A('#34446c', 0), p = A('#f4f6fa', 0), m = A('#a8b4cc', 0), of = mix(b, '#101830', 0.4); if (x > W + 8) return;
  q = Math.abs(wrap(X - S.sx, LAP) - SIG + 310) < 1 ? S.sg : 0; red = sm(q * 2 - 1); gr = sm(1 - q * 2);
  rect(x - 2, y + 1, 5, 3, m); vl(x, y - 12, 14, p); vl(x + 1, y - 12, 14, m); rect(x - 2, y - 21, 6, 10, p); rect(x - 1, y - 20, 4, 8, b);
  rect(x - 1, y - 20, 4, 4, mix(of, '#ff3038', red)); rect(x - 1, y - 16, 4, 4, mix(of, '#38f088', gr)); if (red > 0.4) rect(x, y - 19, 2, 2, '#ff9c8c', red); if (gr > 0.4) rect(x, y - 15, 2, 2, '#c0ffd8', gr); glow(x + 0.5, y - 18, 8, '#ff3030', 0.5 * red); glow(x + 0.5, y - 14, 5, '#30e880', 0.3 * gr);
}
function gold(c) { return mix(mix(R(c), C(c), 0.38), '#ff9c50', 0.16 * N + 0.08 * U); }
/* how far the nose reaches in each row, counted back from its tip */
var NOS = [19, 13, 10, 8, 7, 5, 4, 3, 2, 1, 0, 0, 1, 2, 4, 7];
function car(x0, x1, y, le, front, gl, li, k) {
  var j, w, c, e, i, x, p, X, q, m, r, y1 = gold('#ffe458'), y2 = gold('#ffc83c'), y3 = gold('#ec9838'), si = R('#f0f4fa'), s2 = R('#b8c4d8'), dk = R('#506084'), wa = C('#ffdc98'), rf = 3 + le * 0.8, a, P = S.PB[2], q0 = REFL.length / 5, off = Math.round(VS * 0.8 + k * 41), sn = Math.max(sm(cv), S.ha * 0.4), wh = R('#fbfdff'), sh = clamp(0.5 + 0.18 * le, 0, 1);
  /* joint to the car behind */
  rect(x0 - 3, y + 2, 4, 12, R('#48587c')); vl(x0 - 2, y + 3, 10, R('#6c7ca0'));
  for (j = 0; j < 16; j++) { w = x1 - x0 - (front ? NOS[j] : 0); if (j === 0) { hl(x0 + 1, y, w - 2, y1); continue; }
    if (j < 4) { a = clamp(rf - j + 0.5, 0, 1); c = a >= 1 ? (j < 2 ? y1 : y2) : mix(y3, y2, a); hl(x0, y + j, w, c); continue; }
    if (j < 10) { /* the glass: the city shows through, warm light by night */
      for (x = Math.max(0, x0 + 1), e = Math.min(W, x0 + w - (front ? 0 : 1)), p = ((y + j) * W + x) * 3; x < e; x++, p += 3) { a = 0.42; fb[p] += (gl[0] - fb[p]) * a; fb[p + 1] += (gl[1] - fb[p + 1]) * a; fb[p + 2] += (gl[2] - fb[p + 2]) * a; if (!front || x < x1 - 21) { fb[p] += (wa[0] - fb[p]) * li; fb[p + 1] += (wa[1] - fb[p + 1]) * li; fb[p + 2] += (wa[2] - fb[p + 2]) * li; } }
      vl(x0, y + j, 1, y2); if (!front) vl(x1 - 1, y + j, 1, y2); continue; }
    if (j === 10) { hl(x0, y + j, w, si); continue; }
    if (j < 14) { /* the flank is a mirror: what we pass on this side slides over it */
      c = j < 12 ? si : s2; i = 13 - j; for (x = Math.max(0, x0), e = Math.min(W, x0 + w), p = ((y + j) * W + x) * 3; x < e; x++, p += 3) { q = wrap(x + off, q0); q = (REFN[q] || REFL[(i + (j === 12 ? 1 : 0)) * q0 + q]) * 3; m = q ? (q > 71 && q < 80 ? 0.5 + 0.45 * NEON : 0.52) : 0.42; r = q ? P[q] : SK[1][0]; fb[p] = c[0] + (r - c[0]) * m; r = q ? P[q + 1] : SK[1][1]; fb[p + 1] = c[1] + (r - c[1]) * m; r = q ? P[q + 2] : SK[1][2]; fb[p + 2] = c[2] + (r - c[2]) * m; } if (front) hl(x0 + w - 7 + (13 - j), y + j, 7 - (13 - j), y2); continue; }
    if (j === 14) { hl(x0, y + j, w, dk); if (NEON > 0.05) hl(x0 + 1, y + j, w - 3, NEO[0], 0.9 * NEON); continue; }
    hl(x0 + 3, y + j, w - 6, dk); }
  /* skirts that hold the beam */
  for (i = 0; i < 2; i++) { x = x0 + 6 + i * (x1 - x0 - (front ? 27 : 18)); rect(x, y + 15, 7, 3, dk); hl(x, y + 15, 7, s2, 0.5); }
  inside(x0, front ? x1 - 22 : x1 - 2, y, k, li);
  /* posts and doors */
  for (i = 1; i < (front ? 3 : 4); i++) { x = x0 + i * 10 - 1; vl(x, y + 4, 6, i === 2 ? y2 : R('#e0e4ec')); if (i === 2) { vl(x, y + 10, 4, s2); vl(x + 6, y + 10, 4, s2); vl(x + 6, y + 4, 6, y2); } }
  /* a long gleam slides along the glass as the car leans */
  q = wrap(VS * 0.35 + k * 50, 260) - 30; if (D * SUN + U * SUN + N * MOON > 0.2) for (j = 4; j < 10; j++) { x = Math.round(x0 + q - j); if (x > x0 && x < x1 - (front ? NOS[j] + 1 : 1)) hl(x, y + j, Math.min(3, x1 - x), '#ffffff', 0.42 * (D * SUN + U * SUN + 0.5 * N * MOON)); }
  /* roof edge in the low sun */
  if (RIA > 0.05) { hl(x0 + 1, y, x1 - x0 - (front ? 20 : 2), RIM, 0.55 * RIA); }
  if (sn > 0.05) for (x = x0; x < x1 - (front ? 17 : 1); x++) { q = n1((x - x0) / 3.3 + k * 9, 57); if (q < sn * 1.3) { i = slu > 0.4 ? 1 : cv > 0.6 && q > 0.3 ? 1 : 0; vl(x, y - i, 1 + i, wh); } }
  if (front) head(x1, y, y1, y2, y3, gl);
}
function inside(a, b, y, k, li) { /* two upholstered seats face each other in every bay, a table or a plant between them; the door bay stays free */
  var i, x, w, m, e, c = [mix(R('#f47c64'), '#cc6454', 0.3 * li), mix(R('#5c9cd8'), '#4878b8', 0.3 * li)], h = [mix(R('#ffb49c'), '#f8907c', 0.45 * li), mix(R('#a0d0f8'), '#74b0ec', 0.45 * li)], g1 = mix(R('#58b870'), '#3c9058', 0.3 * li), g2 = mix(R('#98dc7c'), '#70b85c', 0.3 * li), wd = mix(R('#e0a468'), '#b47c4c', 0.4 * li), B = [1, 10, 30]; hl(a + 2, y + 4, b - a - 2, '#fff4d0', 0.25 + 0.6 * li);
  for (i = 0; i < 3; i++) { x = a + B[i]; w = i === 1 ? 9 : 8; if (x + w > b + 1) continue; e = (i + k) & 1; m = i === 1 ? 2 : 1; rect(x, y + 5, 2, 5, c[e]); rect(x + 2, y + 8, m, 2, c[e]); hl(x, y + 5, 2, h[e]); rect(x + w - 2, y + 5, 2, 5, c[e]); rect(x + w - 2 - m, y + 8, m, 2, c[e]); hl(x + w - 2, y + 5, 2, h[e]);
    if (i === 1) { vl(x + 4, y + 6, 4, g1); vl(x + 3, y + 6, 2, g2); vl(x + 5, y + 5, 3, g1); px(x + 5, y + 5, g2); } else { hl(x + 2, y + 7, 4, wd); rect(x + 3, y + 8, 2, 2, wd, 0.55); } }
}
function head(x1, y, y1, y2, y3, gl) { /* the nose: raked dark glass without a cab, one lamp, a yellow chin */
  var j, w; for (j = 1; j < 9; j++) { w = Math.round(6 + j * 0.9); hl(x1 - NOS[j] - w - (j < 3 ? 1 : 2), y + j, w, gl, 0.96); px(x1 - NOS[j] - w - (j < 3 ? 2 : 3), y + j, y1); } for (j = 2; j < 6; j++) hl(x1 - NOS[j] - 5 + (j >> 1), y + j, 2, mix(SK[2], '#ffffff', 0.4), 0.55);
  for (j = 9; j < 15; j++) hl(x1 - NOS[j] - (j > 11 ? 7 : 10), y + j, j > 11 ? 7 : 10, j > 12 ? y3 : y2); hl(x1 - 7, y + 10, 5, mix(R('#ffffff'), '#fffbe0', S.hl)); if (S.hl > 0.05) { glow(x1 - 3, y + 10, 6, '#fff0c0', 0.75 * S.hl); cone(x1, y + 10, S.hl); }
}
function cone(x, y, a) { var i, h, f = clamp(w1.fog + 0.4 * w1.rain + 0.5 * w1.downpour + 0.5 * w1.storm + 0.35 * w1.sleet + 0.3 * w1.snow + 0.25 * N, 0, 1); a *= f * 0.5; if (a > 0.02) for (i = 0; i < W - x; i++) { h = 1 + Math.round(i * 0.22); vl(x + i, y - h + 1, h * 2, '#fff2c8', a * (1 - i / 40)); } }
/* powder in the snow, spray in the wet: thrown from the nose, torn, streaming back over the beam */
function plume() {
  var a = clamp(S.v / 14, 0, 1.4), sn = cv * a, wt = clamp(wet * 0.5 + S.fd * 0.9 + slu * 0.7, 0, 1.4) * a, i, h, x, y = BT + Math.round(rise(VS + NOSE)), c = mix(SK[2], '#ffffff', 0.8), c2 = mix(mix(SK[1], SK[2], 0.6), '#ffffff', 0.3), k = Math.max(sn * 1.15, wt * 0.62), L = 50; if (k < 0.06) return;
  for (i = -5; i < L; i++) { x = NOSE - i; h = i < 0 ? (i + 6) * 1.1 : 6.5 * Math.pow(1 - i / L, 0.9); h = Math.round(k * h * (i < 14 ? 0.62 : 0.62 + 0.38 * sm((i - 14) / 12)) * (0.3 + 1.15 * n1((i - t * 34) / 2.3, 51)) * (0.7 + 0.5 * n1((i - t * 26) / 9, 52))); if (h < 1) continue; vl(x, y + 1 - h, h, c2, 0.9); vl(x, y + 1 - h, Math.max(1, h >> 1), c, 0.95); if (n1((i - t * 30) / 2, 53) > 0.66) px(x - 1, y - 1 - h, c, 0.8); }
  if (sn > 0.1) for (i = 0; i < 14; i++) { h = wrap(t * 1.4 + hsh(i * 3), 1); px(NOSE - 14 - h * 92, TY - 1 - 5 * h * hsh(i * 7) + 2 * Math.sin(h * 9 + i), '#ffffff', sn * (1 - h)); }
}

/* ---------- what passes close by ---------- */
/* slender white pillars of the high walk above our own path, climbing green on them; places on the strip 4800 long, none near a view */
var PIL = [270, 1080, 1330, 2080, 2330, 3010, 3950, 4040, 4260];
function pillars() { var i, x, y, c1 = A('#f4f6fa', 0), c2 = A('#c4d0e0', 0), c3 = A('#8c9cb8', 0), g1 = A('#8cdc88', 0), g2 = A('#5cb880', 0), q, r, wh = A('#f8fcff', 0); for (i = 0; i < PIL.length; i++) { x = at(PIL[i], 1.6, 4800); if (x < -8 || x > W + 2) continue; rect(x, 0, 6, 64, c2); rect(x + 4, 0, 2, 64, c1); vl(x, 0, 64, c3); for (y = 0; y < 64; y++) { q = n1(y / 11 + i * 9, 81); if (q > 0.5) { r = Math.round((q - 0.5) * 9 + 2 * n1(y / 1.6 + i, 82)); hl(x, y, Math.min(7, r), g2); if (r > 1) hl(x + r - 2, y, 2, g1); if (cv > q - 0.2 && n1(y / 1.6 + i, 82) > 0.6) hl(x, y, r, wh); } } } }
/* leaves and petals in the wind */
function leaves(a) { var i, q, x, y, g, c = [A('#ff90b8'), A('#ffe070'), A('#90e080')]; for (i = 0; i < 58; i++) { q = wrap(t * (0.42 + 0.2 * hsh(i * 2.7)) + hsh(i * 5.1), 1); x = W + 12 - q * 160; g = gust(x); if (hsh(i * 3.3) > a * (0.45 + g)) continue; y = 6 + 50 * hsh(i * 8.7) + 8 * Math.sin(q * 9 + i) - 6 * g; if (y > TY - 2 && y < BT + 3 && x < NOSE) continue; hl(Math.round(x), Math.round(y), i % 4 ? 2 : 3, c[i % 3]); if (i % 5 === 0) hl(Math.round(x) + 1, Math.round(y) + 1, 2, c[i % 3]); } }
function clear(x, y) { return !(x < NOSE - 4 && y > TY && y < BT + 3); }
function falling() {
  var i, q, n, x, y, a, c = mix(SK[2], '#ffffff', 0.72), c2 = mix(SK[1], '#ffffff', 0.4), j, sf, v, sl = S.v * 0.25;
  a = pr.rain; for (i = 0; i < 44 * a; i++) { q = t * 1.05 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * 150 - q * 20; if (clear(x, q * 66)) for (j = 0; j < 3; j++) vl(x + j * 0.7, q * 66 - j * 2, 2, i & 1 ? c : c2, 0.6 - j * 0.12); }
  a = pr.storm; for (i = 0; i < 56 * a; i++) { q = t * 1.6 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * 205 - q * 72; if (clear(x, q * 66)) for (j = 0; j < 6; j++) px(x + j * 1.1, q * 66 - j, i & 1 ? c : c2, 0.62 - j * 0.08); }
  a = pr.downpour; for (i = 0; i < 70 * a; i++) { q = t * 1.55 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = hsh(i * 5.3 + n * 1.7) * W; if (clear(x, q * 74 - 4)) vl(x, q * 74 - 10, 9, i & 1 ? c : c2, 0.45); }
  a = Math.max(pr.downpour, pr.rain * 0.45, pr.storm * 0.5); if (a > 0.05) for (i = 0; i < 26 * a; i++) { q = t * 1.3 + hsh(i * 4.3); n = Math.floor(q); q -= n; x = Math.floor(hsh(i * 3.3 + n * 2.3) * W - q * sl); if (i & 1 && x < NOSE - 20) { y = TY - 1; if (q < 0.35) { vl(x, y - 1, 2, c, 0.85); } else if (q < 0.6) { px(x - 1, y - 1, c, 0.7); px(x + 2, y - 1, c, 0.7); } } else { y = 56 + Math.floor(hsh(i * 7.1 + n * 1.7) * 8); hl(x - 1 - Math.round(q * 2), y, 3 + Math.round(q * 4), c, 0.65 * (1 - q)); } }
  a = pr.sleet; for (i = 0; i < 46 * a; i++) { q = t * (i & 1 ? 0.85 : 0.5) + hsh(i * 3.7); n = Math.floor(q); q -= n; x = hsh(i * 5.9 + n * 1.3) * 156 - q * 28; y = q * 62; if (!clear(x, y)) continue; if (i & 1) { vl(x, y, 2, c, 0.7); px(x + 1, y - 1, c, 0.5); } else rect(x, y, 2, 2, '#f4f8ff', 0.9); }
  a = pr.snow; for (i = 0; i < 62 * a; i++) { q = hsh(i * 3.9) + t * (0.1 + 0.07 * hsh(i * 2)); n = Math.floor(q); q -= n; x = wrap(hsh(i * 9.7 + n) * W + Math.sin(t * 0.7 + i) * 3 - S.T * (0.2 + 0.3 * hsh(i)), W); y = Math.round(q * 63); if (clear(x, y)) rect(Math.round(x), y, i % 3 ? 1 : 2, i % 3 ? 1 : 2, '#ffffff'); }
  a = pr.hail; for (i = 0; i < 50 * a; i++) { q = t * 0.72 + hsh(i * 4.7); n = Math.floor(q); q = (q - n) / 0.72; x = hsh(i * 7.3 + n * 2.1) * (W + 20); v = hsh(i + n * 5) - 0.7; sf = x < NOSE - 18 && i % 3 ? TY - 2 : i % 3 === 1 ? BT - 1 : 54 + Math.floor(hsh(i * 3 + n) * 8); if (q < 0.4) y = sf - (0.4 - q) * 130; else if (q < 0.85) { j = (q - 0.4) / 0.45; y = sf - Math.sin(j * PI) * 9; x += v * 18 * j; } else { j = (q - 0.85) / 0.54; y = sf - Math.max(0, Math.sin(j * 2 * PI)) * 3; x += v * (18 + 9 * j); } if (clear(x, y)) rect(Math.round(x), Math.round(y), 2, 2, '#ffffff'); }
}
function slush() { /* wet lumps let go of the roof edge and drop past the glass */ var i, q, n, x, y, a = slu, c = A('#e4ecf2', 0); for (i = 0; i < 5 * a; i++) { q = t * 0.34 + i * 0.21; n = Math.floor(q); q -= n; x = 8 + Math.floor(hsh(i * 3.7 + n) * 78); y = q < 0.45 ? TY + 1 + q * 5 : TY + 3 + Math.pow((q - 0.45) / 0.55, 2) * 26; rect(x - (q > 0.45 ? (q - 0.45) * 9 : 0), y, q < 0.45 ? 5 : 3, 2, c); } }
/* seas that break on the garden quays beyond the train: a steep foot, torn tips blown over to the left */
var QUA = [[166, 1], [184, 0.8], [464, 1], [494, 0.9], [550, 0.8], [574, 1], [762, 0.9], [780, 1], [868, 1], [884, 0.8], [1072, 0.9], [1108, 1], [1152, 1], [1174, 0.8], [1374, 1], [1402, 0.9], [1452, 0.8], [1476, 1], [2, 0.8], [302, 0.9], [606, 1], [902, 0.8], [1204, 1]];
function breakers() { var i, a = clamp(w1.storm * 1.2, 0, 1), q, n, x, j, h, y, u, p, b, c = mix(SK[2], '#ffffff', 0.72), c2 = mix(mix(WQ, SK[2], 0.55), '#ffffff', 0.25); for (i = 0; i < QUA.length; i++) { x = at(QUA[i][0], 0.5, 1500); if (x < -20 || x > W + 20) continue; q = t * 0.34 + i * 0.39; n = Math.floor(q); q -= n; if (q > 0.8) continue; q /= 0.8; b = 12 * a * QUA[i][1] * Math.pow(Math.sin(PI * Math.pow(q, 0.7)), 0.8); for (j = -11; j < 12; j++) { u = 1 - Math.abs(j) / 12; h = Math.round(b * Math.pow(u, 0.6) * (0.5 + 0.55 * n1(j / 1.5 + n * 3 + i * 5, 91) + 0.25 * n1(j / 5 + n * 7 + i, 94))); for (y = 0; y < h; y++) { p = y / 17; px(x + j - 7 * p * p - 2 * q, 36 - y, y > h * 0.55 || (j + y) % 5 === 0 ? c : c2, 0.95); } } } }
function surge() { /* the storm drives the canal against the quays: slanting torn plumes */
  var i, a = clamp(w1.storm * 1.2, 0, 1), q, n, x, j, h, u, c = mix(SK[2], '#ffffff', 0.7), c2 = mix(mix(WQ, SK[2], 0.5), '#ffffff', 0.2); for (i = 0; i < 6; i++) { q = t * 0.42 + i * 0.37; n = Math.floor(q); q -= n; if (q > 0.7) continue; q /= 0.7; x = Math.round(at(wrap(i * 500 + 60 + hsh(n + i) * 180, LAP), 1, LAP)); if (x < -20 || x > W + 20) continue; for (j = -9; j < 10; j++) { u = 1 - Math.abs(j) / 10; h = Math.round(a * 13 * 4 * q * (1 - q) * Math.pow(u, 0.8) * (0.3 + 1 * n1(j / 1.6 + n * 3 + i, 91))); if (h < 1) continue; vl(x + j - Math.round(h * 0.3), 63 - h, h, c2, 0.9); vl(x + j - Math.round(h * 0.35), 63 - h, 1 + (h >> 1), c, 0.95); } } }
function cloudShade(a) { var q = Math.round(140 - S.cs), i, d, y, o = [0, 5, 12]; for (i = 0; i < 74; i++) { d = a * sm(Math.min(i, 73 - i) / 11) * 0.36; for (y = 0; y < 3; y++) vl(q + i - o[y], [10, 34, 50][y], [24, 16, 14][y], '#24407c', d); } }

/* ---------- which way the day goes ---------- */
/* in the lightning the train stops where the towers open: every 600 px */
function aim(pg, first) { var d; if (pg !== 'lightning') { S.hk = 0; return S.v < 0.01 && S.sg > 0.02 ? 0 : SC[pg].v; } if (!S.hk) { S.hk = 1; var held = first || (S.v < 0.01 && S.sg > 0); d = held ? 0 : wrap(310 - S.V, 600); if (!held && d < S.v * S.v / 34 + 3) d += 600; S.left = d; S.sx = wrap(Math.round(S.V + d), LAP); } return S.left > 0.02 ? Math.max(0.5, Math.min(38, Math.sqrt(34 * S.left) + 1)) : 0; }
W3.add({ id: 'monorail', name: 'Monorail', how: 'A driverless yellow monorail with a mirror flank glides through a garden city by the sea, its empty lit cars full of plants: hanging gardens and waterfalls between the decks, a palm dome, a stadium with a glowing skin, fountains, ferries, windmills and a second line pass by. The falls swell in a downpour, blow away as veils in the wind and freeze in the snow; at night neon runs in long bands over the water and the train',
  ev: [],
  draw: function (c, o) { var pg = o.page || (o.wx === 'clear' ? (o.wind > 20 ? 'windy' : 'clear') : o.wx); if (!SC[pg]) pg = 'clear'; t = c.t; dt = Math.min(0.1, c.dt || 0); var first = !c.st.jmono4, hr = HOUR[o.tod] || 0; if (!L0) build(); if (first) c.st.jmono4 = fresh(pg, hr); S = c.st.jmono4; weather(pg, hr, first); light(); drive(pg, hr, first); traffic(pg, hr, first); paint(); }
});
function fresh(pg, hr) {
  var s = { w: {}, pr: {}, h: [1e-9, 1e-9, 1e-9], pg: pg, tw: 99, V: OPEN[pg][hr] + 1e-3, T: 1e-9, v: SC[pg].v + 1e-9, left: 1e-9, hk: 0, sg: 1e-9, sx: -1, hl: 1e-9, cl: 1e-9, m: new Float64Array(CN.length), rb: 1e-9, sh: 1e-9, rw: 0, rt: 1e-9, fq: 2.5, fs: 1e-9, fn: 0, cs: 60.01, cv: 1e-9, slu: 1e-9, fd: 1e-9, wet: 1e-9, ha: 1e-9, fa: 1e-9, jt: 1e-9, sl: 1e-9, sl2: 1e-9, sp: 1e-9, il: 1e-9, mi: 0.3, bl: 150.01, bt: 1e-9, o2: -90.01, on: 0, ot: 3.01, dk: new Float64Array(4), PB: [] }, i;
  for (i = 0; i < 12; i++) s.w[PN[i]] = s.pr[PN[i]] = PN[i] === pg ? 1 : 1e-9; s.h[hr] = 1; for (i = 0; i < CN.length; i++) s.m[i] = CN[i].replace('2', '') === pg ? CLOUD[CN[i]].x : 132; if (pg === 'lightning') s.v = 1e-9; if (pg === 'clear' || pg === 'cloudy') s.bl = 74.01; return s;
}
function go(k, to, up, dn, dly, first) { if (first) S[k] = to; else if (S[k] < to) { if (S.tw > dly) S[k] = Math.min(to, S[k] + dt / up); } else S[k] = Math.max(to, S[k] - dt / dn); return S[k]; }
var WETS = { rain: 0.8, downpour: 1, storm: 0.9, sleet: 0.5, hail: 0.15 };
function weather(pg, hr, first) {
  var i, n, q, sum = 1e-9; if (S.pg !== pg) { if ((S.pg === 'rain' || S.pg === 'downpour') && S.tw > 6 && (pg === 'clear' || pg === 'partly')) { S.rw = 1; S.rt = 1e-9; } else if (pg !== 'clear' && pg !== 'partly') S.rw = 0; S.pg = pg; S.tw = 1e-9; } S.tw += dt; w1 = S.w; pr = S.pr; q = dt / 10;
  for (i = 0; i < 12; i++) { n = PN[i]; w1[n] = n === pg ? Math.min(1, w1[n] + q) : Math.max(0, w1[n] - q); sum += w1[n]; pr[n] = n === pg ? (S.tw > 3.2 ? Math.min(1, pr[n] + dt / 8) : pr[n]) : Math.max(0, pr[n] - dt / 6); } for (i = 0; i < 12; i++) w1[PN[i]] /= sum;
  for (i = 0; i < 3; i++) S.h[i] = clamp(S.h[i] + (i === hr ? dt : -dt) / 9, 0, 1); q = S.h[0] + S.h[1] + S.h[2]; D = sm(S.h[0] / q); U = sm(S.h[1] / q); N = sm(S.h[2] / q); q = D + U + N; HW[0] = D /= q; HW[1] = U /= q; HW[2] = N /= q;
  cv = go('cv', pg === 'snow' ? 1 : 0, 14, 13, 5, first); slu = go('slu', pg === 'sleet' ? 1 : 0, 12, 12, 5, first); fld = go('fd', pg === 'downpour' ? 1 : pg === 'storm' ? 0.3 : 0, 14, 13, 4, first); wet = go('wet', WETS[pg] || 0, 10, 15, 4, first); go('ha', pg === 'hail' ? 1 : 0, 10, 12, 5, first); go('fa', pg === 'downpour' ? 1 : pg === 'rain' ? 0.25 : pg === 'storm' ? 0.5 : 0, 12, 12, 5, first);
  go('jt', pg === 'clear' || pg === 'partly' || pg === 'cloudy' || pg === 'windy' ? 1 : 0, 6, 5, 3, first); go('sl', /clear|partly|cloudy|fog|rain/.test(pg) ? 1 : 0, 6, 5, 2, first); go('sl2', pg === 'sleet' ? 0.6 : 0, 12, 12, 5, first); go('sp', pg === 'cloudy' ? 1 : 0, 6, 5, 4, first);
}
function light() {
  var i, q; WD = mixw(function (e) { return e.w; }); chop = clamp((WD - 0.38) * 1.45, 0, 1); HZ = mixw(function (e) { return e.z; }); SUN = mixw(function (e) { return e.u; }); MOON = mixw(function (e) { return e.m; });
  SK = [0, 1, 2].map(function (m) { return mixc(function (e) { return [e.s[0][m], e.s[1][m], e.s[2][m]]; }); }); WQ = mixc(function (e) { return e.q; }); AMB = mixc(function (e) { return e.a; }); DAMB = mixc(function (e) { return e.r; }); LMP = 1e-9; for (i = 0; i < 12; i++) { q = SC[PN[i]].l; LMP += w1[PN[i]] * (q[0] * D + q[1] * U + q[2] * N); }
  NLIT = clamp(U * 0.75 + N * 0.95 + D * LMP * 0.6, 0, 1); NEON = clamp(N + U * 0.42 + D * (LMP - 0.4) * 0.5, 0, 1);
  HZC = mix(SK[1], SK[2], 0.55); LC = {}; RC = {}; RIM = N > 0.5 ? C('#d0e0ff') : mix(SK[2], '#ffe8a0', 0.4); RIA = Math.max(U * SUN, N * MOON * 0.6);
  if (S.pg === 'storm' || S.pg === 'lightning') { S.fq -= dt; if (S.fq <= 0) { S.fn++; S.fq = 5.1 + hsh(S.fn * 7) * 2; S.fs = 0.95; } } S.fs = Math.max(0, S.fs - dt); q = S.fs > 0.6 ? (0.95 - S.fs) / 0.35 : S.fs / 0.6; fl = sm(q) * (w1.storm * 0.5); var sf = S.sfr || (S.sfr = STORMF.make({ id: 'monorail', x0: 0, x1: 128, y1: 25, top: 2, base: 18, ground: 24, free: [8, 58], light: 1, from: -1, size: 'small', designs: 'AB', haze: 0.35, tint: 0.4 })); STORMF.step(sf, w1.lightning, t); fl = Math.max(fl, sf.flash); if (fl > 0.02) { SK[2] = mix(SK[2], '#fff8f0', fl * 0.4); SK[1] = mix(SK[1], '#e8e4ff', fl * 0.14); }
  if (w1.lightning > 0.1) RIA = Math.max(RIA, w1.lightning * (0.35 * (U + N) + 0.6 * fl));
  /* the storm takes the lights of one district after the other, and gives them back */
  for (i = 0; i < 4; i++) { q = wrap(t / 13 + i * 0.27, 1); S.dk[i] = q < 0.3 ? sm(q / 0.07) * (1 - sm((q - 0.22) / 0.08)) * (0.85 + 0.15 * Math.sin(t * 6 + i)) : 0; }
  S.rt += dt; q = S.rw && S.rt > 8 && S.rt < 85 && S.h[0] > 0.9; S.rb = clamp(S.rb + (q ? dt / 7 : -dt / 10), 0, 1); q = S.rw && S.rt < 96 && S.h[0] > 0.9; S.sh = clamp(S.sh + (q ? dt / 1.5 : S.rb > 0 ? 0 : -dt / 14), 0, 1);
}
function drive(pg, hr, first) {
  var q = aim(pg, first), a; S.sg = first ? (pg === 'lightning' ? 1 : 0) : clamp(S.sg + (pg === 'lightning' ? (S.tw > 0.6 ? dt : 0) : S.tw > 1 ? -dt : 0) / 0.9, 0, 1); S.v += clamp(q - S.v, -(S.hk ? 20 : 6) * dt, (S.hk ? 14 : 5) * dt); if (S.v < 0.02 && q === 0) S.v = 0; a = S.v * dt; if (S.hk && !first) { a = Math.min(a, S.left); S.left -= a; if (S.left <= 0.02) { a += S.left; S.left = 0; S.v = 0; } }
  S.V += a; if (S.V > 600000) S.V -= 600000; S.T += a; if (S.T > 244800) S.T -= 244800; VS = S.V; S.cl += dt * (0.5 + WD * 3); q = wrap(VS + 60, LAP); q = LMP > 0.4 || (q > STA.o && q < STA.o + STA.w) || (q > HALL.o && q < HALL.o + HALL.w); S.hl = first ? (q ? 1 : 0) : clamp(S.hl + (q ? dt : -dt) / 0.9, 0, 1); a = q ? 0.62 + 0.16 * N + 0.06 * U : 0.06; S.il = first ? a : S.il + clamp(a - S.il, -dt * 0.5, dt * 0.5);
}
function traffic(pg, hr, first) {
  var n, q, a; for (n = 0; n < CN.length; n++) { q = S.m[n]; if (CN[n].replace('2', '') === pg) { if (q < -78) q = S.m[n] = 131; S.m[n] = q + clamp(CLOUD[CN[n]].x - q, -14 * dt, 14 * dt); } else if (q > -79) S.m[n] = q > 130 ? 132 : q - 13 * dt; }
  /* mill pace; braked in the storm */
  a = pg === 'storm' ? 0 : pg === 'lightning' ? 0.12 : pg === 'windy' ? 3.4 : 0.5 + WD * 2.2; S.mv = first || S.mv === undefined ? a + 1e-9 : S.mv + clamp(a - S.mv, -0.5 * dt, 0.4 * dt); S.mi -= S.mv * dt; if (S.mi < -TAU) S.mi += TAU;
  /* airship: comes from the right every now and then; it stays away from thunder, storm and heavy rain */
  a = pg === 'clear' || pg === 'partly' || pg === 'cloudy' || pg === 'snow' || pg === 'fog'; if (S.bl > -40 && S.bl < 140) S.bl -= (a ? 4.2 : 13) * dt; else { S.bt += dt; if (a && S.bt > 14 && S.tw > 6) { S.bt = 1e-9; S.bl = 133.01; } }
  /* the train on the second line, whenever that stretch is in the picture */
  if (S.o2 > -81) S.o2 -= 62 * dt; else { S.ot -= dt; if (S.ot <= 0) for (n = 0; n < 2; n++) { q = wrap(LINE2[n][0] - VS * 0.5 + 300, 1500) - 300; if (q < 60 && q + LINE2[n][1] - LINE2[n][0] > 50) { S.on = n; S.o2 = LINE2[n][1] - LINE2[n][0] + 1.01; S.ot = 7.01 + 3 * hsh(Math.floor(t)); break; } } }
  S.cs = wrap(S.cs + 13 * dt, 260);
}
function paint() {
  var P0 = tones(0, 0.85), P1 = tones(1, 0.42), P2 = tones(2, 0.12), P3 = tones(3, 0), f = w1.fog, o = Math.round(VS), q, X;
  sky(); rainbow(); airship(); blit(L0, Math.round(VS * 0.12), P0); sea(); bank(20, 36, 0.15, 3, f * 0.9); mills(); blit(L1, Math.round(VS * 0.2), P1); vines(1); if (fl > 0.1 && w1.storm > 0.5) bolt(); boats(); bank(23, 42, 0.3, 7, f * 0.9);
  fountains(); blit(L2, Math.round(VS * 0.5), P2); vines(2); falls(); other(); trees(); if (w1.storm > 0.05) breakers(); if (S.sp > 0.03) sprinkle(S.sp); bank(25, 50, 0.6, 11, f);
  X = STA.o - wrap(o, LAP); if (X < -400) X += LAP; if (X < W && X > -STA.w) once(LS, X, P3);
  q = HALL.o - wrap(o, LAP); if (q < -400) q += LAP; if (q < W && q > -HALL.w) hallback(q);
  blit(L3, wrap(o, LAP), P3); canal(P2); wetlawn(); if (w1.storm > 0.05) surge(); if (wet > 0.05 || slu > 0.1 || cv > 0.1) drips(); beam(); train(); plume(); signal(); if (slu > 0.1) slush(); if (q < W && q > -HALL.w) once(LH, q, P3); blit(L4, Math.round(VS * 1.6), P3); bank(47, 66, 1, 15, f * 0.75); pillars(); if (w1.windy + w1.storm * 0.5 > 0.05) leaves(w1.windy + w1.storm * 0.5); falling(); if (w1.partly * D > 0.05) cloudShade(w1.partly * D);
}
/* inside the hall: a warm back wall with tall planters and lamps, slower than the front */
function hallback(X) { var i, x, a = Math.max(0, X + 5), b = Math.min(W, X + HALL.w - 5), c = mix(A('#e8c0b8', 0), '#ffc890', 0.5 * NLIT + 0.12), d = mix(A('#b490a8', 0), '#d09080', 0.35 * NLIT), l = mix(A('#fff0d0', 0), '#fff0b8', 0.7), g = A('#5cc07c', 0), g2 = A('#90e088', 0), h, j; if (b <= a) return; rect(a, 20, b - a, 34, c); rect(a, 20, b - a, 3, d); for (i = 0; i < 16; i++) { x = Math.round(X * 0.8 + i * 15); if (x < a || x > b - 8) continue; if (i % 2) { vl(x + 3, 23, 3, d); rect(x + 1, 26, 5, 2, l); glow(x + 3, 27, 8, '#ffd890', 0.3); } else { for (j = 0; j < 13; j++) { h = Math.round(9 * Math.pow(Math.sin((j + 0.6) / 13.2 * PI), 0.5) * (0.5 + 0.8 * n1(j / 1.8 + i * 3, 33))); vl(x - 2 + j, 36 - h, h, g); vl(x - 2 + j, 36 - h, Math.max(1, Math.round(h * (0.2 + j * 0.03))), g2); } } } }
})(Math);
