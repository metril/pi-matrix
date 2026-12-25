/* Sleeper Train: an old sleeping compartment and its wide window. Nobody is in the picture; the line itself is the story.
   Cherry wood, brass, teal curtains, a pleated lamp, tea in a metal holder that tilts with the train, a turned-down bed.
   Outside one fixed round of 4200 steps (about three minutes): village with a church - river under a girder bridge - farms - a horseshoe
   viaduct where the own engine and its smoke come into view ahead - fir wood - tunnel with the compartment mirrored in the glass -
   a mountain lake with a castle islet - the old town and its empty halt - vineyards and a second curve. Another train passes on three stretches.
   Everything stands in one perspective: a thing at world place X with speed s is drawn at CTR + (X - V) * s; the ground is a real plane, so furrows wheel past.
   clear     bright fields and snow peaks | sun behind the range | moon on the bed, lit farms
   partly    cloud shadows run over the land, then over the table | copper clouds | moon pools
   windy     vent open, curtain flies, blossom races past, trees bend
   cloudy    engine steam drifts along the window   fog  banks between the woods, beads on the pane
   rain      drops driven backwards   downpour  sheets of water bend the view, furrows full
   hail      stones hop on the outer ledge, fields white   sleet  wet clots, ice under the frame, slush
   snow      white land, snow heaped along the frame, frost ferns
   lightning held at a red signal, tea dead still, far thunderhead   storm  wild trees, slanting rain, everything in the room swings */
(function (Math) {
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function hsh(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mix(a, b, t) { if (typeof a === 'string') a = C(a); if (typeof b === 'string') b = C(b); return [(a[0] + (b[0] - a[0]) * t + 0.5) | 0, (a[1] + (b[1] - a[1]) * t + 0.5) | 0, (a[2] + (b[2] - a[2]) * t + 0.5) | 0]; }
function scl(c, k) { if (typeof c === 'string') c = C(c); return [clamp((c[0] * k + 0.5) | 0, 0, 255), clamp((c[1] * k + 0.5) | 0, 0, 255), clamp((c[2] * k + 0.5) | 0, 0, 255)]; }
function rect(x, y, w, h, c, a) {
  if (typeof c === 'string') c = C(c);
  var x0 = Math.floor(x), y0 = Math.floor(y), x1 = x0 + Math.ceil(w), y1 = y0 + Math.ceil(h), i, j, p, r = c[0], g = c[1], b = c[2];
  if (x0 < clip.x0) x0 = clip.x0; if (y0 < clip.y0) y0 = clip.y0; if (x1 > clip.x1) x1 = clip.x1; if (y1 > clip.y1) y1 = clip.y1;
  if (a === undefined || a >= 1) { for (j = y0; j < y1; j++) for (i = x0, p = (j * W + x0) * 3; i < x1; i++, p += 3) { fb[p] = r; fb[p + 1] = g; fb[p + 2] = b; } }
  else if (a > 0) for (j = y0; j < y1; j++) for (i = x0, p = (j * W + x0) * 3; i < x1; i++, p += 3) { fb[p] += (r - fb[p]) * a; fb[p + 1] += (g - fb[p + 1]) * a; fb[p + 2] += (b - fb[p + 2]) * a; }
}
function px(x, y, c, a) {
  x = Math.floor(x); y = Math.floor(y); if (x < clip.x0 || x >= clip.x1 || y < clip.y0 || y >= clip.y1) return; if (typeof c === 'string') c = C(c); var p = (y * W + x) * 3;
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
function glow(cx, cy, r, col, a) {
  if (a < 0.02) return; col = C(col); cx = Math.round(cx); cy = Math.round(cy); var i, j, d, x, y, p, r2 = r * r;
  for (j = -r; j <= r; j++) { y = cy + j; if (y < 0 || y >= H) continue; for (i = -r; i <= r; i++) { x = cx + i; d = i * i + j * j; if (d > r2 || x < 0 || x >= W) continue; d = a * (1 - Math.sqrt(d) / r); p = (y * W + x) * 3; fb[p] = Math.min(255, fb[p] + col[0] * d); fb[p + 1] = Math.min(255, fb[p + 1] + col[1] * d); fb[p + 2] = Math.min(255, fb[p + 2] + col[2] * d); } }
}
function sm(q) { q = clamp(q, 0, 1); return q * q * (3 - 2 * q); }
function n1(x, s) { var i = Math.floor(x), f = x - i; f = f * f * (3 - 2 * f); return lerp(hsh(i + s * 131), hsh(i + 1 + s * 131), f); }
function mixw(f) { var r = 0, i, v; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) r += f(SC[PN[i]]) * v; return r; }
function mixc(f) { var r = 0, g = 0, b = 0, i, j, v, e, q, hw = [D, U, N]; for (i = 0; i < 12; i++) if ((v = w1[PN[i]])) { e = f(SC[PN[i]]); for (j = 0; j < 3; j++) if ((q = hw[j] * v)) { var c = C(e[j]); r += c[0] * q; g += c[1] * q; b += c[2] * q; } } return [r, g, b]; }
function A(col, z) { var k = z || 0, m = LC[k] || (LC[k] = {}), e = m[col]; if (e) return e; e = C(col); return (m[col] = mix([e[0] * AMB[0] / 255, e[1] * AMB[1] / 255, e[2] * AMB[2] / 255], HZC, clamp(HZ * (0.36 + 0.64 * k) + k * 0.36, 0, 0.94))); }
function R(col, L) { var k = L ? Math.round(L * 8) : 0, m = RC[k] || (RC[k] = {}), e = m[col]; if (e) return e; e = C(col); var l = k / 8 * LMP; return (m[col] = [Math.min(255, e[0] * (DAMB[0] / 255 + 0.4 * l)), Math.min(255, e[1] * (DAMB[1] / 255 + 0.37 * l)), Math.min(255, e[2] * (DAMB[2] / 255 + 0.2 * l))]); }
function gust(x) { var u = (t * 34 - x) / 170, n = Math.floor(u); u -= n; return clamp(0.2 + (0.6 + 0.35 * hsh(n * 3.1)) * (u < 0.22 ? sm(u / 0.22) : sm((1 - u) / 0.6)), 0, 1); }
function poly(p, x) { for (var i = 1; i < p.length; i++) if (x <= p[i][0]) return lerp(p[i - 1][1], p[i][1], (x - p[i - 1][0]) / (p[i][0] - p[i - 1][0])); return p[p.length - 1][1]; }
function wrap(v, n) { return ((v % n) + n) % n; }
function mass(x0, m, hi, md, lo, n) { var x, a, b, w = m.t[m.t.length - 1][0], h; for (x = 0; x <= w; x++) { if (x0 + x < 0 || x0 + x >= W) continue; a = Math.round(poly(m.t, x) + 3.4 * (n1(x / 2.7, n + 2) - 0.5) + 2 * (n1(x / 7, n + 4) - 0.5)); b = Math.round(poly(m.b, x) + 1.5 * n1(x / 9, n) + 2.4 * (n1(x / 3.3, n + 6) - 0.5)); if (x < 7 || x > w - 7) { if (n1(x / 1.6, n + 8) < 0.36) continue; } h = b - a; if (h < 1) continue; vl(x0 + x, a, h, md); vl(x0 + x, a, Math.min(h, h > 7 ? 3 : h > 3 ? 2 : 1), hi); if (h > 3) { a = Math.max(1, Math.round(h * 0.3)); vl(x0 + x, b - a, a, lo); } } }
function sheet(n, a, c, c2, amp) { var p = EDGEP[n], x, y, u; if (a < 0.02) return; for (x = 0; x < W; x++) { y = Math.round(poly(p, x) + amp * (n1((x + S.cl * 1.6) / 17, 31) - 0.5) - (1 - sm(a)) * 30); if (y < 1) continue; vl(x, 0, y, c); u = Math.round(2 + 2 * n1((x + S.cl) / 23, 9)); vl(x, y - u, u, c2); } }
function streaks(n, a, col, y0, y1, th, sd) { for (var i = 0; i < n; i++) { var L = 44 + hsh(i * 3 + sd) * 46, x = wrap(i * 57 + hsh(i + sd) * 40 + S.cl * (1.2 + hsh(i * 7) * 1.1), 214) - 84, y = y0 + (y1 - y0) * hsh(i * 5.3 + sd), b, c; for (b = 0; b < L; b++) { c = th * Math.pow(Math.sin(b / L * PI), 0.8) * (0.5 + n1(b / 9, i + sd)); if (c > 0.4) vl(Math.round(x + b), Math.round(y), Math.round(c), col, a); } } }
function strip(w, y0, y1) { return { w: w, y0: y0, h: y1 - y0, m: new Uint8Array(w * (y1 - y0)) }; }
function put(s, x, y, v) { y -= s.y0; if (y < 0 || y >= s.h) return; x = wrap(x, s.w); s.m[y * s.w + x] = v; }
function got(s, x, y) { y -= s.y0; return y < 0 || y >= s.h ? 0 : s.m[y * s.w + wrap(x, s.w)]; }
function box(s, x, y, w, h, v) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) put(s, x + i, y + j, v); }
function edges(s) { var o = new Uint8Array(s.m), x, y, v, l, r, w = s.w; for (y = 0; y < s.h; y++) for (x = 0; x < w; x++) { v = o[y * w + x]; if (!v) continue; l = o[y * w + (x + w - 1) % w]; r = o[y * w + (x + 1) % w]; if (v < 4 || v === 6) { if (!l) s.m[y * w + x] = 9; else if (!r) s.m[y * w + x] = 10; } else if (v > 10 && v < 16) { if (!l || (l > 3 && l < 8) || (l > 15 && l < 19)) s.m[y * w + x] = 40; else if (!r || (r > 3 && r < 8)) s.m[y * w + x] = 41; } } }
function cliff(s, p, b, sd, gr, rough) {
  var x0 = p[0][0], x1 = p[p.length - 1][0], x, y, tp, sl, q, v, d, tops = [], r = rough === undefined ? 1.6 : rough;
  for (x = x0; x <= x1; x++) tops.push(Math.round(poly(p, x) + r * (n1(x / 3.1, sd) - 0.5) + r * 0.8 * (n1(x / 8, sd + 2) - 0.5)));
  for (x = x0; x <= x1; x++) { tp = tops[x - x0]; sl = poly(p, x + 4) - poly(p, x - 4); for (y = tp; y < b; y++) { d = y - tp; q = x + d * 0.28 + 2 * n1(y / 6, sd + 5); v = (n1(q / 5.5, sd + 7) - n1(q / 5.5 + 0.55, sd + 7)) * 1.5 + sl * 0.11 + 0.1; v = v < -0.22 ? 1 : v < 0.24 ? 2 : 3; if (d < gr) v = d < gr - 1 || gr === 1 ? 4 : 5; else if (d > 3 && hsh(Math.floor(q / 6) * 3.1 + Math.floor((y + Math.floor(q / 6) * 3) / 7) * 1.7 + sd) > 0.6 && (y + Math.floor(q / 6) * 3) % 7 === 0) v = 6; if (y > b - 3 && v !== 4) v = 7; put(s, x, y, v); } }
}
function home(s, x, y, w, h, wall, roof, k) { /* y foot; low roof with a ridge; windows two pixels tall */
  var i, j; box(s, x, y - h, w, h, wall); if (roof) { hrow(s, x - 1, y - h - 1, w + 2, roof); hrow(s, x + 1, y - h - 2, w - 2, 42); } else hrow(s, x, y - h, w, 42);
  for (j = h > 8 ? 3 : 2; j + 3 <= h; j += 6) for (i = 2; i + 2 < w; i += w > 9 ? 4 : 3) if (hsh(i * 3.1 + j * 1.7 + k * 5.3) > 0.16) box(s, x + i, y - h + j, w > 9 ? 2 : 1, w > 9 ? 3 : 2, 19 + Math.floor(hsh(i * 1.3 + j + k * 2.9) * 3.99)); }
function hrow(s, x, y, w, v) { for (var i = 0; i < w; i++) put(s, x + i, y, v); }
function tree(s, x, y, h) { var i, r; for (i = 0; i < h; i++) { r = i > h - 3 ? 0 : i > h * 0.7 || i < 2 ? 1 : h > 9 ? 2 : 1; if (hsh(i * 2.3 + x) > 0.75 && r) r--; hrow(s, x - r, y - i, r * 2 + 1, 26); hrow(s, x - r, y - i, r, 27); } }
function bush(s, x, y, w, h, v, sd) { var i, q, e; for (i = 0; i < w; i++) { q = 1 - Math.pow(i / w * 2 - 1, 2); e = Math.round(h * Math.pow(q, 0.45) * (0.5 + 0.75 * n1(i / 2.1, sd))); for (var j = 0; j < e; j++) put(s, x + i, y - j, v && hsh(i * 3.7 + j * 9.1 + sd) > 0.5 && j > 0 ? v : j >= e - 1 - (i & 1) ? 27 : 26); } }
var L0 = null, L1, L2, L3, L4, L5, L6, TUN, FEET, FALL;
function build() {
  var i, j, x, y, q, e, s;
  /* across the bay: pale capes, one tenth of the speed */
  s = L0 = strip(300, 8, 27);
  cliff(s, [[4, 27], [14, 23], [24, 22], [36, 18], [47, 19], [60, 22], [76, 21], [90, 23], [112, 25], [134, 27]], 27, 5, 3, 1.4);
  cliff(s, [[262, 27], [267, 24], [274, 25], [280, 27]], 27, 12, 1, 1); for (x = 2; x < 134; x++) if (got(s, x, 25)) put(s, x, 25, x % 5 === 2 ? 3 : 29); edges(s);
  /* out in the water: lighthouse cape, needles, white town, rock gate, chapel islet; a third of the speed */
  s = L1 = strip(600, 2, 42);
  cliff(s, [[18, 38], [21, 27], [27, 19], [36, 17], [54, 16], [68, 19], [80, 24], [92, 26], [106, 32], [126, 38]], 38, 21, 3);
  for (y = 3; y < 17; y++) { i = y > 11 ? 3 : 2; box(s, 41 - i, y, i * 2, 1, y < 4 ? 33 : y < 7 ? 34 : y === 7 ? 33 : y > 9 && y < 13 ? 33 : 11); if (y > 7) put(s, 40 + i, y, y > 9 && y < 13 ? 33 : 12); } hrow(s, 38, 7, 7, 33); hrow(s, 40, 2, 2, 33); home(s, 49, 17, 10, 5, 11, 16, 3);
  cliff(s, [[160, 39], [162, 30], [165, 17], [168, 12], [172, 11], [175, 18], [178, 28], [181, 39]], 39, 31, 1); cliff(s, [[184, 41], [187, 30], [191, 23], [199, 21], [206, 24], [210, 34], [213, 41]], 41, 33, 2); cliff(s, [[219, 40], [222, 33], [226, 31], [229, 35], [231, 40]], 40, 35, 1);
  cliff(s, [[262, 38], [270, 32], [282, 27], [300, 18], [318, 13], [334, 15], [352, 22], [372, 28], [392, 33], [412, 38]], 38, 41, 3);
  for (j = 0; j < 5; j++) for (x = 276 + j * 7 + (j & 1) * 3; x < 398 - j * 14; ) { i = 6 + Math.floor(hsh(x * 1.3 + j) * 4); y = 37 - j * 4 - (j > 1 ? 1 : 0); e = poly([[262, 38], [300, 18], [318, 13], [334, 15], [372, 28], [412, 38]], x + 3); if (y - 4 > e && hsh(x * 2.1 + j * 7) > 0.14) home(s, x, y, i, 5, [11, 11, 13, 14, 15][Math.floor(hsh(x * 3.3 + j) * 4.99)], hsh(x + j * 3) > 0.45 ? 16 : 0, x + j); else if (y - 6 > e) tree(s, x + 2, y, 7); x += i + 1; }
  box(s, 316, 9, 7, 7, 11); box(s, 317, 7, 5, 2, 18); box(s, 318, 6, 3, 1, 18); box(s, 319, 4, 1, 2, 12); box(s, 319, 11, 1, 3, 20); box(s, 268, 36, 140, 4, 29);
  cliff(s, [[432, 40], [436, 28], [441, 19], [450, 13], [466, 11], [482, 14], [490, 21], [496, 30], [500, 40]], 40, 51, 2); for (y = 17; y < 40; y++) for (x = 455; x < 489; x++) { q = Math.pow((x - 473 - (y < 30 ? (30 - y) * 0.25 : 0)) / 11.5, 2) + (y < 32 ? Math.pow((y - 32) / 14, 2) : 0) + 0.12 * (n1(x / 2 + y / 3, 6) - 0.5); if (q < 1) put(s, x, y, 0); else if (q < 1.32 && x > 473) put(s, x, y, 3); }
  cliff(s, [[532, 39], [536, 33], [544, 30], [558, 29], [570, 32], [576, 35], [580, 39]], 39, 61, 2); home(s, 546, 30, 8, 5, 11, 18, 5); box(s, 547, 21, 2, 4, 11); put(s, 547, 20, 18); put(s, 548, 20, 18); tree(s, 560, 30, 10); tree(s, 565, 31, 7); edges(s);
  /* this side of the water, below the road: terraces, sandy cove, fishing village, red cliff; three fifths of the speed */
  s = L2 = strip(900, 10, 45);
  cliff(s, [[24, 45], [34, 37], [52, 30], [74, 26], [104, 25], [128, 28], [146, 33], [160, 38], [176, 45]], 45, 71, 3); for (j = 0; j < 4; j++) for (x = 44 + j * 5; x < 146 - j * 6; x++) if ((y = 31 + j * 4 + Math.round(1.5 * Math.sin(x / 17))) - 4 > poly([[24, 45], [52, 30], [74, 26], [104, 25], [146, 33], [176, 45]], x)) { put(s, x, y, x % 5 < 3 ? 27 : 26); put(s, x, y + 1, 29); } home(s, 86, 27, 14, 7, 13, 16, 9); tree(s, 106, 27, 13); tree(s, 111, 27, 10);
  for (x = 176; x < 330; x++) { q = Math.sin((x - 176) / 154 * PI); y = Math.round(45 - 6 * Math.pow(q, 0.6)); for (i = y; i < 45; i++) put(s, x, i, i === y ? 25 : 24); } bush(s, 300, 44, 36, 13, 0, 4); bush(s, 176, 44, 24, 9, 0, 5);
  cliff(s, [[372, 45], [384, 38], [410, 34], [470, 33], [530, 35], [556, 40], [572, 45]], 45, 81, 3); [[380, 44, 15, 12, 13, 1], [397, 45, 18, 18, 14, 2], [417, 43, 13, 13, 11, 3], [444, 45, 17, 21, 15, 4], [463, 44, 14, 14, 13, 5], [479, 45, 20, 17, 11, 6], [501, 45, 14, 21, 14, 7], [517, 44, 19, 13, 15, 8], [538, 45, 14, 10, 11, 10]].forEach(function (h) { home(s, h[0], h[1], h[2], h[3], h[4], 16, h[5]); }); box(s, 431, 18, 9, 27, 11); box(s, 438, 18, 2, 27, 12); hrow(s, 430, 26, 11, 12); box(s, 434, 20, 3, 5, 20); for (i = 0; i < 4; i++) hrow(s, 431 + i, 17 - i, 9 - i * 2, 18); tree(s, 562, 44, 15); tree(s, 568, 45, 11); tree(s, 375, 45, 12);
  cliff(s, [[618, 45], [622, 39], [632, 36], [642, 40], [648, 45]], 45, 85, 1); cliff(s, [[694, 45], [700, 34], [708, 24], [722, 19], [748, 18], [768, 21], [786, 26], [806, 33], [822, 39], [836, 45]], 45, 91, 3); bush(s, 812, 44, 30, 9, 0, 14); edges(s);
  /* beside the road: white wall, open rail at the two viewpoints and on the bridge, bushes behind it */
  s = L3 = strip(1200, 14, 45);
  for (x = 0; x < 1200; x++) { e = x % 600 < 134; i = x > 862 && x < 982; if (!e && !i && !(x > 384 && x < 500)) { y = Math.round(1.4 + 4.4 * n1(x / 9, 12) * n1(x / 37, 14)); for (j = 0; j < y; j++) put(s, x, 42 - j, j > y - 2 ? 27 : 26); } if (e || i) { put(s, x, 39, 38); put(s, x, 42, 38); if (x % 8 === 3) for (j = 39; j < 45; j++) put(s, x, j, 39); put(s, x, 44, 29); } else if (x > 384 && x < 500) { box(s, x, 41, 1, 4, x % 24 > 21 ? 30 : 29); put(s, x, 40, 42 + 1); } else { j = x % 13; if (j < 9) { box(s, x, 41, 1, 4, j === 8 ? 30 : 29); put(s, x, 40, 43); } else box(s, x, 43, 1, 2, 30); } }
  bush(s, 744, 43, 34, 11, 36, 6); bush(s, 784, 43, 20, 8, 36, 8); bush(s, 820, 43, 26, 8, 35, 9); bush(s, 520, 43, 24, 7, 35, 3); bush(s, 1010, 43, 24, 8, 35, 7); for (x = 744; x < 850; x++) if (got(s, x, 41) !== 36 && got(s, x, 41) !== 35) { j = x % 13; if (j < 9) box(s, x, 41, 1, 4, j === 8 ? 30 : 29); }
  for (i = 0; i < 112; i++) { q = (i - 55.5) / 55.5; y = Math.round(16 + 26 * q * q); for (j = 0; j < 3; j++) put(s, 866 + i, y + j, j > 1 ? 30 : 43); if (i % 11 === 5 && y < 36) for (j = y + 3; j < 39; j++) put(s, 866 + i, j, 30); }
  /* in front of the road: grass bank, stone arches over an inlet, piers of the bridge */
  s = L4 = strip(1200, 54, 64);
  for (x = 0; x < 1200; x++) { e = x > 384 && x < 500; i = x > 866 && x < 978; if (e || i) { for (y = 54; y < 64; y++) put(s, x, y, y > 60 ? 32 : 31); if (e) { j = (x - 385) % 23; q = Math.abs(j - 11); y = Math.round(56 + (q > 8 ? 9 : 5 - 5 * Math.sqrt(1 - q * q / 72))); box(s, x, 54, 1, Math.min(10, y - 54), q > 9 ? 30 : 29); put(s, x, 54, 12); } else { box(s, x, 54, 1, 2, 12); put(s, x, 55, 30); if (x < 874 || x > 970) box(s, x, 56, 1, 8, 29); } } else { q = n1(x / 13, 21) + 0.4 * n1(x / 4, 22); for (y = 54; y < 64; y++) put(s, x, y, y - 54 < 2.4 + q * 2.2 ? 4 : y - 54 < 5.4 + 3 * n1(x / 9, 25) ? 5 : 44); if (hsh(x * 1.7) > 0.93) put(s, x, 55 + (x % 3), x % 2 ? 35 : 36); } }
  for (i = 0; i < 4; i++) { x = [384, 499, 866, 977][i]; e = i & 1 ? 1 : -1; for (j = 0; j < 12; j++) for (y = 54 + j; y < 64; y++) if (i & 1 ? j < 10 : 1) put(s, x - e * j * 0.8 | 0, y, y === 54 + j ? 6 : 3); }
  /* nearest of all: grass and shrubs at the lower edge, faster than the road */
  s = L6 = strip(480, 55, 64); for (i = 0; i < 480; i++) { q = Math.max(0, n1(i / 19, 95) - 0.42) * 1.7 * (0.55 + 0.9 * n1(i / 2.3, 96)); y = Math.round(8.4 * q); for (j = 0; j < y; j++) put(s, i, 63 - j, j === y - 1 && n1(i / 3, 97) > 0.4 ? 5 : 44); }
  /* a rock with three arches the road runs through */
  TUN = { o: 268, w: 104 }; s = L5 = strip(104, 0, 64); cliff(s, [[0, 54], [2, 36], [6, 22], [14, 13], [28, 8], [46, 6], [64, 9], [82, 14], [94, 23], [100, 36], [103, 54]], 64, 101, 3);
  for (y = 24; y < 54; y++) for (x = 0; x < 104; x++) for (i = 0; i < 3; i++) { q = x - [21, 52, 83][i]; e = 11.6 + 0.8 * n1(y / 4, i + 40); j = y > 36 ? Math.abs(q) / e : Math.sqrt(q * q / (e * e) + Math.pow((36 - y) / 11, 2)); if (j < 1) put(s, x, y, j > 0.84 && q > 0 ? 37 : 0); } for (y = 54; y < 64; y++) for (x = 0; x < 104; x++) put(s, x, y, got(L4, 200 + x, y)); edges(s);
  /* feet of the rocks in the water: where, how wide, how low, how far surf climbs; edges that rain water leaps from */
  FEET = [[18, 108, 38, 9], [160, 21, 39, 14], [184, 29, 41, 11], [219, 12, 40, 7], [262, 150, 40, 0], [432, 25, 40, 13], [484, 16, 40, 12], [532, 48, 39, 8]];
  FALL = [[1, 29, 19, 38], [1, 78, 24, 38], [1, 195, 23, 41], [1, 444, 18, 40], [1, 360, 25, 38], [2, 712, 22, 44], [2, 738, 19, 44], [2, 774, 23, 44], [2, 60, 29, 44], [2, 132, 30, 44]];
}
function hrow(s, x, y, w, v) { for (var i = 0; i < w; i++) put(s, x + i, y, v); }
function tree(s, x, y, h) { var i, r; for (i = 0; i < h; i++) { r = i > h - 3 ? 0 : i > h * 0.7 || i < 2 ? 1 : h > 9 ? 2 : 1; if (hsh(i * 2.3 + x) > 0.75 && r) r--; hrow(s, x - r, y - i, r * 2 + 1, 26); hrow(s, x - r, y - i, r, 27); } }
function bush(s, x, y, w, h, v, sd) { var i, q, e; for (i = 0; i < w; i++) { q = 1 - Math.pow(i / w * 2 - 1, 2); e = Math.round(h * Math.pow(q, 0.45) * (0.5 + 0.75 * n1(i / 2.1, sd))); for (var j = 0; j < e; j++) put(s, x + i, y - j, v && hsh(i * 3.7 + j * 9.1 + sd) > 0.5 && j > 0 ? v : j >= e - 1 - (i & 1) ? 27 : 26); } }
var LEN = 4200, X0 = 4, X1 = 106, Y0 = 4, Y1 = 48, HZN = 28, CTR = 54, HOUR = { day: 0, dusk: 1, night: 2 };
/* s sky (day, dusk, night); q water; a light on the land; r light in the room; l lamp; v speed; z haze; u sun; m moon; w wind */
var SC = {
  clear: { s: [['#3c98ec', '#84ccf8', '#fdf2dc'], ['#3c5c9c', '#e89c84', '#ffdc8c'], ['#142460', '#2c4c9c', '#7c9cdc']], q: ['#3c9cd0', '#5c74a4', '#2c5098'], a: ['#ffffff', '#c08c84', '#6c88c4'], r: ['#ffffff', '#d09c8c', '#7484c0'], l: [0, 0.6, 0.1], v: 24, z: 0.04, u: 1, m: 1, w: 0.08 },
  partly: { s: [['#2c90e0', '#7cc8f4', '#e4f6f4'], ['#28547c', '#9c94a4', '#ffb884'], ['#143c64', '#2c6890', '#80bcc8']], q: ['#3494c4', '#4c7090', '#28648c'], a: ['#ffffff', '#ac8c98', '#6498b0'], r: ['#fffaf4', '#c49c98', '#709cb4'], l: [0, 0.7, 0.35], v: 22, z: 0.04, u: 0.95, m: 0.9, w: 0.25 },
  windy: { s: [['#1c7ce0', '#54b4f0', '#ccf0fc'], ['#404c84', '#cc8c5c', '#ffe068'], ['#101c5c', '#2850a4', '#68a0dc']], q: ['#2080c4', '#5c6c98', '#2450a0'], a: ['#ffffff', '#a88c90', '#6890cc'], r: ['#fcffff', '#ccA488', '#7090cc'], l: [0, 0.55, 0.45], v: 26, z: 0, u: 1, m: 1, w: 1 },
  cloudy: { s: [['#a4b4c4', '#c4d0d8', '#ecece4'], ['#5c6880', '#98a0b0', '#f0c4ac'], ['#303c54', '#586c7c', '#9cb0b0']], q: ['#84a8b8', '#6c7c90', '#4c6878'], a: ['#dce2e6', '#9c98a4', '#74889c'], r: ['#e4e2e2', '#b4a4a8', '#8088a0'], l: [0, 0.85, 0.9], v: 20, z: 0.06, u: 0, m: 0, w: 0.12 },
  fog: { s: [['#c8d4d8', '#d8e2e2', '#ecefe8'], ['#c0a088', '#dcbc98', '#f8dcac'], ['#48607c', '#64849c', '#90b0b8']], q: ['#c0d2d6', '#ccb098', '#64889c'], a: ['#d4dee0', '#b89c88', '#6c8898'], r: ['#e0e2e4', '#c4a090', '#7c90a4'], l: [0.6, 0.85, 0.9], v: 11, z: 0.8, u: 0.35, m: 0.2, w: 0.03 },
  rain: { s: [['#6484b0', '#88a4c4', '#bcd0dc'], ['#2c4478', '#58749c', '#b0a0b8'], ['#1c3068', '#385490', '#7090c0']], q: ['#5480a8', '#405c88', '#304c80'], a: ['#b4c4d8', '#7c84ac', '#5c78ac'], r: ['#c4c8d8', '#98a0b8', '#707cb0'], l: [0.8, 1, 0.9], v: 21, z: 0.18, u: 0, m: 0, w: 0.2 },
  downpour: { s: [['#7ca09c', '#a0bcb4', '#d0e0d0'], ['#30605c', '#608c80', '#b8c094'], ['#1c4444', '#3c706c', '#7cac9c']], q: ['#80aca4', '#588078', '#3c706c'], a: ['#b8ccc4', '#74968c', '#60887f'], r: ['#c4d0c8', '#94ac9c', '#709c94'], l: [0.75, 1, 1], v: 17, z: 0.2, u: 0, m: 0, w: 0.1 },
  hail: { s: [['#4c80b8', '#a4d8ec', '#fcfcec'], ['#304874', '#8898a0', '#ffe08c'], ['#183c68', '#4080ac', '#9cd4e0']], q: ['#4898bc', '#54789c', '#346c94'], a: ['#ecf8ff', '#9c9cb0', '#74a4c4'], r: ['#ecf6fc', '#bcac9c', '#7ca8c4'], l: [0, 0.75, 0.6], v: 20, z: 0, u: 0.8, m: 0.7, w: 0.3 },
  sleet: { s: [['#88909c', '#acb4bc', '#dcd8d0'], ['#605c6c', '#948c98', '#d8b8a8'], ['#343c4c', '#5c6878', '#98a8b0']], q: ['#8c9ca8', '#74788c', '#546878'], a: ['#c8d0d8', '#9490a8', '#7084a0'], r: ['#ccd0d6', '#aca0a8', '#808ca4'], l: [0.6, 1, 0.95], v: 13, z: 0.16, u: 0, m: 0, w: 0.35 },
  snow: { s: [['#90b4e8', '#bcd4f4', '#fdf0e0'], ['#4470b4', '#8cb0e0', '#fcdcc0'], ['#243c84', '#4c6cb8', '#a0b8e8']], q: ['#7ca4cc', '#5080b8', '#3860a4'], a: ['#f0f4ff', '#a0b0dc', '#7c98d4'], r: ['#e8ecf6', '#b4b0cc', '#8090c4'], l: [0.35, 1, 0.8], v: 19, z: 0.03, u: 0, m: 0, w: 0.08 },
  lightning: { s: [['#4c78dc', '#98c4f8', '#fff8ec'], ['#602c50', '#cc645c', '#ffc880'], ['#241f5c', '#7060b0', '#ecccec']], q: ['#6c9ce0', '#7c5c88', '#4c4890'], a: ['#ccd6f8', '#b4808c', '#7c80c0'], r: ['#e8ecfc', '#d09c9c', '#8c84c4'], l: [0, 0.3, 0.2], v: 24, z: 0, u: 0, m: 0, w: 0 },
  storm: { s: [['#485c70', '#88a4a0', '#f8f0b4'], ['#2c3454', '#64606c', '#fcb050'], ['#14304c', '#346474', '#84c4bc']], q: ['#54808c', '#54607c', '#2c5c6c'], a: ['#a4b8b8', '#807c90', '#608c98'], r: ['#b8c0c0', '#a08c8c', '#6c909c'], l: [0.85, 1, 1], v: 23, z: 0.05, u: 0, m: 0, w: 1.2 }
};
var PN = Object.keys(SC);
/* where the ride opens in each picture, by day, dusk, night */
var OPEN = { clear: [2360, 40, 2200], partly: [3560, 2340, 150], windy: [60, 1110, 2500], cloudy: [640, 3560, 1100], fog: [1320, 2330, 350], rain: [3000, 380, 3020], downpour: [350, 2950, 1180], hail: [1060, 3640, 3700], sleet: [3150, 3180, 3160], snow: [1130, 140, 1450], lightning: [2460, 2460, 2460], storm: [2400, 1400, 420] };
/* the places on the line */
var STOPS = [370, 660, 1120, 2230, 2460, 2850, 3660], CURVES = [[1190, 1620], [3700, 4080]], TUN = [1840, 2020], BRG = [765, 965], LAKE = [2110, 3010], STN = [3240, 3440], PASS = [420, 2700, 3520];
var D, U, N, S, t, dt, w1, pr, SK, AMB, DAMB, WQ, LMP, HZ, HZC, SUN, MOON, WD, LC, RC, RIM, RIA, NLIT, cv, slu, fld, wet, chop, fl, ha, V, VI, YW, KA, OX, TN, SWG, RCK, CRT;
function gustv() { return clamp(WD * (0.45 + 0.75 * gust(60)), 0, 1.4); }
function fog1(y) { return y; }

/* ---------- sky ---------- */
var CLOUD = {
  partly: { x: 24, t: [[0, 16], [5, 14], [13, 13], [17, 10], [24, 9], [29, 6], [38, 5], [44, 8], [50, 8], [55, 12], [66, 13], [74, 16]], b: [[0, 17], [30, 18], [56, 17], [74, 17]] },
  partly2: { x: 84, t: [[0, 11], [6, 9], [14, 8], [19, 10], [28, 12]], b: [[0, 12], [14, 13], [28, 13]] },
  windy: { x: 8, t: [[0, 13], [12, 11], [26, 8], [36, 9], [48, 12]], b: [[0, 14], [22, 13], [48, 13]] },
  windy2: { x: 74, t: [[0, 18], [10, 16], [22, 15], [32, 18]], b: [[0, 19], [16, 19], [32, 19]] }
};
var EDGEP = { cloudy: [[0, 13], [30, 15], [58, 12], [84, 16], [110, 14], [128, 13]], rain: [[0, 19], [34, 17], [60, 21], [88, 18], [128, 20]], downpour: [[0, 24], [50, 25], [90, 23], [128, 25]], hail: [[0, 8], [24, 9], [52, 14], [70, 13], [100, 17], [128, 19]], sleet: [[0, 17], [26, 20], [50, 18], [90, 21], [128, 18]], snow: [[0, 16], [40, 13], [80, 16], [128, 13]], storm: [[0, 22], [20, 23], [44, 21], [62, 17], [84, 11], [100, 9], [128, 7]] };
function sky() {
  var y, x, q, c, i, a, hi, md, lo, m, n, yy = Math.round(YW * 0.7);
  for (y = Y0; y < 32; y++) { q = (y - 3) / (HZN - 3) * 2; c = q < 1 ? mix(SK[0], SK[1], q) : mix(SK[1], SK[2], Math.min(1, q - 1)); hl(X0, y, X1 - X0 + 1, c); }
  a = N * clamp(w1.clear + w1.partly * 0.7 + w1.windy * 0.8 + w1.hail * 0.3, 0, 1); if (a > 0.05) for (i = 0; i < 34; i++) { x = X0 + Math.floor(wrap(hsh(i * 17.3 + 4) * 150 + yy, 150)); if (x < X1) px(x, Y0 + Math.floor(hsh(i * 29.7 + 8) * 17), i % 6 ? '#c0ccff' : '#ffffff', a * (0.35 + 0.4 * hsh(i) + 0.15 * Math.sin(t * 0.8 + i))); }
  a = SUN * clamp(1.9 - 2 * N, 0, 1) * (1 - sm(w1.lightning * 2)); x = Math.round(lerp(74, 53, sm(U + N))) + yy; y = Math.round(lerp(12, 19, sm(U + N)) + N * 34 - 40 * sm(S.sh) * D - (1 - clamp((SUN - 0.2) * 2.5, 0, 1)) * (D > 0.5 ? 30 : -16));
  if (a > 0.02) { glow(x, y, U > 0.3 ? 28 : 13, mix('#fff0b0', mix(SK[2], '#ff9840', 0.5), U), (0.24 + 0.2 * U) * a); disc(x, y, 4 + Math.round(U), mix(SK[2], mix('#fff6b0', '#fffadc', U), clamp(a * 1.4, 0, 1))); }
  q = clamp(N * 2 - 1, 0, 1); /* the moon comes up beside the place where the sun went down, after it */ if (q * MOON > 0.03) { x = 82 + yy; y = 11 + Math.round((1 - q) * 22); glow(x, y, 15, '#90b0f0', 0.36 * q * MOON * (1 - sm(w1.lightning * 2))); disc(x, y, 4, mix(SK[1], '#fffae0', clamp(MOON * 1.2, 0, 1)), (1 - sm(w1.lightning * 2))); if (MOON > 0.6 && w1.lightning < 0.2) { rect(x - 1, y - 2, 2, 2, '#e0d8c8'); px(x - 2, y + 1, '#e0d8c8'); px(x + 2, y + 1, '#ece4cc'); } }
  hi = mix(mix(C('#ffffff'), mix(SK[0], SK[1], 0.6), U), mix(SK[2], '#ffffff', 0.35), N); md = mix(mix(C('#ecf6fa'), mix(SK[1], '#b87478', 0.5), U), mix(SK[1], SK[2], 0.5), N); lo = mix(mix(C('#bcd8ec'), mix(SK[2], '#ff9068', 0.45), U), mix(SK[0], SK[1], 0.8), N);
  for (i = 0; i < 4; i++) { n = CLN[i]; m = CLOUD[n]; q = S.m[i]; if (q > 129 || q < -78) continue; mass(Math.round(q + Math.sin(t * 0.05 + m.x) * 3) + yy, m, hi, md, lo, m.x + 9); }
  a = w1.clear; if (a > 0.03) streaks(2, a * 0.5, mix(SK[1], '#ffffff', 0.5), 7, 19, 1.4, 3);
  sheet('cloudy', w1.cloudy, mix(SK[0], SK[1], 0.25), mix(SK[0], SK[2], 0.4), 3); a = w1.cloudy; if (a > 0.03) streaks(4, 0.5 * a, mix(SK[1], SK[2], 0.3), 5, 11, 2, 5);
  sheet('sleet', w1.sleet, mix(SK[0], SK[1], 0.2), mix(SK[0], SK[2], 0.25), 4);
  sheet('rain', w1.rain, mix(SK[0], SK[1], 0.25), mix(SK[0], SK[2], 0.22), 3); a = w1.rain; if (a > 0.03) streaks(4, 0.5 * a, mix(SK[0], '#142040', 0.14), 4, 14, 3.4, 7);
  sheet('downpour', w1.downpour, mix(SK[0], SK[1], 0.3), mix(SK[0], SK[2], 0.2), 2);
  sheet('hail', w1.hail, mix(SK[0], '#3c5888', 0.35), mix(SK[0], mix(SK[2], '#ffffff', 0.3), 0.55), 4);
  sheet('snow', w1.snow, mix(SK[0], SK[1], 0.4), mix(SK[1], SK[2], 0.35), 2);
  sheet('storm', w1.storm, mix(SK[0], '#182438', 0.12), mix(SK[0], SK[2], 0.24), 6); a = w1.storm; if (a > 0.3) for (x = X0; x <= X1; x++) { y = Math.round(poly(EDGEP.storm, x) * 0.5 + 4 * n1((x - S.cl) / 19, 8)); vl(x, y, 3, mix(SK[0], SK[1], 0.32), a); }
}
var CLN = Object.keys(CLOUD);
function rainbow() { var a = S.rb * D, cols, x, i, r, d, y; if (a < 0.02) return; cols = ['#ff6c6c', '#ffb850', '#fff080', '#70d890', '#68b0ff', '#b088f4']; for (x = X0; x < 104; x++) for (i = 0; i < 6; i++) { r = 46 - i; d = r * r - (x - 50) * (x - 50); if (d < 0) continue; y = Math.round(55 - Math.sqrt(d)); if (y < 31) px(x, y, cols[i], a * 0.5); } }

/* ---------- the country: tone maps ---------- */
/* 1 2 3 rock; 4 5 grass; 6 ledge; 7 foot; 9 10 edges; 11-15 walls; 16 17 18 roofs; 19-22 windows; 26 27 trees, 28 trunk; 29 30 stone; 33 red; 35 36 blossom; 40 41 wall edges; 42 ridge; 44 deep shrub; 45 gold; 46 white; 47 48 fir; 49 birch; 50 51 peak lit, shade; 52 53 snowfield lit, shade; 54 55 far wood; 56 57 vines; 58 iron, 59 iron lit; 60 blind window */
var BASE = [0, '#f0c8b4', '#d8a8a0', '#b08890', '#90cc80', '#64b080', '#f0c0a8', '#988494', '#ffffff', '#fcd4b8', '#b88490', '#fff6e8', '#d8ccd4', '#ffe0bc', '#f8d8a0', '#f4c4b4', '#e07458', '#c05c5c', '#5c94c8', '#7890b4', '#7890b4', '#809cbc', '#7088b0', '#5cac9c', '#ffe8b4', '#e8c89c', '#50987c', '#78bc80', '#a87880', '#f8ecdc', '#ccc0cc', '#5cc4c8', '#94e0d8', '#e4584c', '#a4c4d4', '#ffd45c', '#f88cac', '#a47c8c', '#f8fcff', '#84a8c4', '#fffaf0', '#c8bccc', '#e88c6c', '#fffaf0', '#4c947c', '#f8d070', '#fffaf0', '#3c8878', '#5cac8c', '#f4ecf0', '#c0c8e8', '#94a4d4', '#ffffff', '#c4d4f4', '#84bca4', '#68a49c', '#98c468', '#6ca86c', '#6090a8', '#98c4d0', '#90a0c0', '#5cac8c'];
var SNOWY = [0, 0.12, 0.05, 0, 0.98, 0.72, 0.98, 0, 0, 0.1, 0, 0, 0, 0, 0, 0, 0.92, 0.5, 0.85, 0, 0, 0, 0, 0, 0.85, 0.6, 0.2, 0.62, 0, 0.1, 0, 0, 0, 0, 0, 0.8, 0.85, 0, 0.5, 0, 0, 0, 1, 1, 0.5, 0.8, 0.6, 0.08, 0.22, 0.1, 0.5, 0.25, 0.9, 0.3, 0.6, 0.3, 0.5, 0.2, 0, 0.2, 0, 1];
var BEND = new Uint8Array(BASE.length); [26, 27, 28, 35, 36, 47, 48, 49, 41, 61].forEach(function (v) { BEND[v] = 1; });
var NB = BASE.length, PB = [], L0 = null, L1, L2, L3, L4, LN, PLF, PLN, WAT, NT, FRO, FRB, RM, RLV, ROWT;
function tones(k, z) {
  var P = PB[k] || (PB[k] = new Float64Array(NB * 3)), i, c, q, wh = A('#f6f9ff', z), sn = sm(cv), on, lx = N > U, r = RIA * (1 - 0.6 * HZ); for (i = 1; i < NB; i++) { c = A(BASE[i], z); if (U > 0.01 && i > 49 && i < 54) c = mix(c, A(BASE[i ^ 1], z), U); /* at dusk the light comes from the other side */ q = SNOWY[i] * Math.max(sn, slu * 0.5, ha * 0.4); if (q > 0) c = mix(c, wh, q);
    if (i > 18 && i < 23) { on = sm(clamp((NLIT - 0.12 - (i - 19) * 0.13) / 0.16, 0, 1)) * (1 - HZ * 0.45); c = mix(c, '#ffd468', on); }
    else if (i === 9 || i === 40) { if (!lx) c = mix(c, RIM, 0.7 * r); } else if (i === 10 || i === 41) { if (lx) c = mix(c, RIM, 0.7 * r); } else if (i === 52) c = mix(c, RIM, 0.75 * r); else if (i === 50) c = mix(c, RIM, 0.35 * r); P[i * 3] = c[0]; P[i * 3 + 1] = c[1]; P[i * 3 + 2] = c[2]; }
  return P;
}
/* draws strip s with its place x = V * f under the middle of the window */
function blit(s, f, P) { var y, x, p, v, r, w = s.w, m = s.m, o, off = wrap(Math.round(V * f) + X0 - OX, w); for (y = 0; y < s.h; y++) { if (s.y0 + y < Y0 || s.y0 + y > Y1) continue; p = ((s.y0 + y) * W + X0) * 3; r = y * w; o = off; for (x = X0; x <= X1; x++, p += 3) { v = m[r + o] * 3; if (v) { fb[p] = P[v]; fb[p + 1] = P[v + 1]; fb[p + 2] = P[v + 2]; } if (++o === w) o = 0; } } }
/* the same, trees and bushes leaning back in the wind, further the higher */
function blitW(s, f, P) { var y, x, p, v, r, w = s.w, m = s.m, o, off = wrap(Math.round(V * f) + X0 - OX, w), sh, g = WD < 0.3 ? 0 : (WD - 0.2) * (0.45 + 0.9 * gust(60)), q; if (g < 0.05) { blit(s, f, P); return; } for (y = 0; y < s.h; y++) { if (s.y0 + y < Y0 || s.y0 + y > Y1) continue; sh = Math.round(g * Math.pow(Math.max(0, 48 - s.y0 - y) / 26, 1.6) * 6); p = (s.y0 + y) * W * 3; r = y * w; o = off; for (x = X0; x <= X1 + 12; x++) { v = m[r + o]; if (++o === w) o = 0; if (!v) continue; q = BEND[v] ? x - sh : x; if (q < X0 || q > X1) continue; q = p + q * 3; v *= 3; fb[q] = P[v]; fb[q + 1] = P[v + 1]; fb[q + 2] = P[v + 2]; } } }
function rel(x) { x = wrap(x - V + LEN / 2, LEN) - LEN / 2; return x; }
function at(x, f) { return OX + Math.round(rel(x) * f); }
function mount(s, mx, my, wl, wr, sd) { var y, x, xl, xr, m, r = 0, e = 0, z = 0; for (y = my; y < 31; y++) { r += wl * (0.45 + 1.1 * hsh(y * 3.1 + sd)); e += wr * (0.45 + 1.1 * hsh(y * 5.3 + sd)); z += 0.9 * (hsh(y * 1.7 + sd) - 0.35); xl = Math.round(mx - r); xr = Math.round(mx + e); m = Math.round(mx + z); for (x = xl; x <= xr; x++) { var sn = y - my < 4 + 3.4 * hsh(Math.floor(x / 2) * 2.3 + sd) || (y - my < 9 && hsh(Math.floor((x + y) / 3) * 4.1 + sd) > 0.72), l = x >= m ? 1 : 0; if (!l && x < m - 5 && hsh(Math.floor((x + y * 0.7) / 5) * 7.7 + sd) > 0.6) l = 1; put(s, x, y, sn ? (l ? 52 : 53) : l ? 50 : 51); } } }
function firs(s, x, b, h) { var j, w, md = Math.max(3, Math.round(h / 5)); vl2(s, x, b - 1, 2, 28); for (j = 0; j < h - 1; j++) { w = Math.round((j % md) / md * h * 0.13 + j / h * h * 0.23); hrow(s, x - w, b - h + j, w * 2 + 1, 47); hrow(s, x, b - h + j, w + 1, j % md === md - 1 ? 47 : 48); if (j % md > md - 3 && j > 2) { hrow(s, x + w - (w >> 1) - 1, b - h + j, (w >> 1) + 2, 61); if (j % 2) hrow(s, x - w, b - h + j, 2, 61); } } }
function vl2(s, x, y, h, v) { for (var j = 0; j < h; j++) put(s, x, y + j, v); }
function birch(s, x, b, h, sd) { var i, e, y; vl2(s, x, b - h + 5, h - 4, 49); for (y = b - h + 8; y < b; y += 5) put(s, x, y, 41); for (i = -5; i < 6; i++) { e = Math.round((h * 0.62) * Math.pow(1 - Math.abs(i) / 6.2, 0.6) * (0.55 + 0.6 * n1(i / 1.7, sd))); y = b - h + Math.round(Math.abs(i) * 0.9 + 2 * n1(i / 1.3, sd + 4)); for (var j = 0; j < e; j++) if (hsh(i * 3.3 + j * 7.1 + sd) > 0.12 || j < 2) put(s, x + i, y + j, hsh(i * 5.1 + (j >> 1) * 3.7 + sd) > 0.45 ? 27 : 26); } }
function apple(s, x, b, h, v, sd) { var i, j, e, y; vl2(s, x, b - 5, 6, 28); put(s, x + 1, b - 5, 28); put(s, x - 1, b - 6, 28); for (i = -7; i < 8; i++) { e = Math.round((h - 4) * Math.pow(1 - Math.pow(i / 7.6, 2), 0.5) * (0.6 + 0.5 * n1(i / 1.9, sd))); y = b - 4 - e + Math.round(2.4 * n1(i / 2.2, sd + 3)); for (j = 0; j < e; j++) put(s, x + i, y + j, v && hsh(i * 3.7 + j * 9.1 + sd) > 0.62 ? v : j < e * 0.4 && i > -5 ? 27 : 26); } }
function inR(x, r, m) { return x > r[0] - (m || 0) && x < r[1] + (m || 0); }
function build() {
  var i, j, x, y, q, e, s, k;
  NT = new Float32Array(128 * 64); for (y = 0; y < 64; y++) for (x = 0; x < 128; x++) { q = 0; for (k = 0; k < 2; k++) { e = k ? 4 : 8; i = x / e; j = y / e; var ix = Math.floor(i), iy = Math.floor(j), fx = i - ix, fy = j - iy, mx = 128 / e, my = 64 / e; fx = fx * fx * (3 - 2 * fx); fy = fy * fy * (3 - 2 * fy); q += (k ? 0.35 : 0.65) * lerp(lerp(hsh(ix % mx + (iy % my) * 57 + k * 999), hsh((ix + 1) % mx + (iy % my) * 57 + k * 999), fx), lerp(hsh(ix % mx + ((iy + 1) % my) * 57 + k * 999), hsh((ix + 1) % mx + ((iy + 1) % my) * 57 + k * 999), fx), fy); } NT[y * 128 + x] = q; }
  /* snow peaks, speed 0.06 */
  s = L0 = strip(252, 8, 31); [[18, 17, 1.7, 2, 1], [88, 23, 2.6, 2.4, 2], [150, 16, 1.6, 2.2, 3], [216, 18, 1.9, 1.8, 4], [40, 13, 1.5, 1.9, 5], [114, 24, 2.6, 2.6, 6], [176, 10, 1.35, 1.7, 7], [240, 15, 1.7, 1.6, 8], [62, 19, 2.0, 1.7, 9], [4, 20, 2.2, 2.2, 10], [136, 22, 2.2, 2.4, 11], [200, 20, 2.2, 2.6, 12]].forEach(function (m) { mount(s, m[0], m[1], m[2], m[3], m[4]); });
  /* wooded foothills and far shore, speed 0.16 */
  s = L1 = strip(672, 16, 33); for (x = 0; x < 672; x++) { i = x / 0.16; k = inR(i, [LAKE[0] - 100, LAKE[1] + 60]); q = k ? 27.4 + 1.6 * Math.sin(x / 15) : 25 + 2.6 * Math.sin(x * TAU / 112) + 1.8 * Math.sin(x * TAU / 48 + 1); e = Math.round(q - 1.8 * (hsh(x * 1.9) > 0.45 ? 1 : 0) * hsh(x * 3.7)); for (y = e; y < 33; y++) put(s, x, y, y - e < 1 ? 54 : n1(x / 9 + y * 0.35, 77) > 0.56 && y > e + 2 ? 4 : n1((x + y * 1.6) / 7, 73) > 0.5 ? 54 : 55); }
  for (i = 0; i < 26; i++) { x = Math.round(15 + i * 25.4 + hsh(i * 3) * 12); y = 29 + (i & 1); rect2(s, x, y - 2, 3, 2, 11); hrow(s, x - 1, y - 3, 5, 16); put(s, x + 1, y - 1, 19 + i % 4); if (i % 3 === 0) { rect2(s, x + 5, y - 2, 3, 2, 13); hrow(s, x + 4, y - 3, 5, 17); put(s, x + 6, y - 1, 20); } if (i % 6 === 0) { vl2(s, x + 10, y - 7, 7, 11); put(s, x + 10, y - 8, 18); } }
  /* villages, castle islet, old town, vineyard hill, speed 0.36, foot near row 34 */
  s = L2 = strip(1512, 10, 41); function X(a) { return Math.round(a * 0.36); }
  for (x = 0; x < 1512; x++) { i = x / 0.36; if (inR(i, LAKE, 30) || inR(i, BRG, 60)) continue; q = n1(x / 7, 31); e = Math.round(1 + 3.4 * q * (n1(x / 31, 33) > 0.35 ? 1 : 0)); for (j = 0; j < e; j++) put(s, x, 34 - j, j === e - 1 ? 27 : 26); }
  [[60, 9, 6, 11, 16], [92, 11, 8, 13, 16], [130, 8, 6, 15, 17], [190, 13, 7, 11, 16], [232, 8, 6, 14, 16], [292, 10, 7, 13, 17], [330, 9, 6, 11, 16], [560, 12, 7, 15, 16], [1080, 13, 7, 11, 17], [1118, 8, 5, 13, 16], [1720, 9, 6, 11, 16], [3560, 12, 7, 13, 16], [3600, 8, 6, 11, 16], [4110, 10, 7, 14, 17]].forEach(function (h, n) { home(s, X(h[0]), 35, h[1], h[2], h[3], h[4], n + 3); });
  x = X(165); rect2(s, x, 19, 5, 16, 11); vl2(s, x + 4, 19, 16, 12); vl2(s, x + 3, 19, 16, 12); for (i = 0; i < 6; i++) hrow(s, x + (i >> 1), 18 - i, 5 - (i >> 1) * 2, 18); vl2(s, x + 2, 11, 2, 18); rect2(s, x + 1, 22, 2, 2, 20); rect2(s, x + 5, 28, 9, 7, 13); for (i = 0; i < 4; i++) hrow(s, x + 5, 27 - i, 10 - i, 16); vl2(s, x + 7, 30, 3, 21); vl2(s, x + 11, 30, 3, 21);
  [[30, 13], [112, 10], [262, 14], [272, 11], [380, 12], [598, 13], [1040, 12], [1150, 14], [1160, 11], [3540, 13], [4150, 12]].forEach(function (h) { tree(s, X(h[0]), 35, h[1]); });
  for (i = 0; i < 26; i++) { q = 1640 + i * 9; if (q < 1840) firs(s, X(q) + (i & 1), 35 + (i % 3 === 0 ? 1 : 0), 9 + Math.floor(hsh(i * 2.9) * 6)); } for (i = 0; i < 16; i++) firs(s, X(2030 + i * 6), 35, 8 + Math.floor(hsh(i * 3.9) * 5));
  /* islet with its castle */
  x = X(2560); cliff(s, [[x - 21, 36], [x - 16, 32], [x - 8, 29], [x + 5, 28], [x + 13, 31], [x + 20, 34], [x + 24, 36]], 37, 61, 1, 1); rect2(s, x - 8, 22, 17, 7, 11); for (i = 0; i < 17; i += 2) put(s, x - 8 + i, 21, 11); rect2(s, x - 10, 18, 5, 12, 13); vl2(s, x - 6, 18, 12, 12); for (i = 0; i < 4; i++) hrow(s, x - 11 + i, 17 - i, 7 - i * 2, 18); rect2(s, x + 5, 15, 5, 14, 11); vl2(s, x + 9, 15, 14, 12); for (i = 0; i < 4; i++) hrow(s, x + 4 + i, 14 - i, 7 - i * 2, 18); put(s, x - 8, 21, 19); put(s, x + 7, 18, 20); put(s, x + 7, 22, 21); put(s, x - 3, 25, 19); put(s, x, 25, 20); put(s, x + 3, 25, 22); tree(s, x + 14, 32, 7); tree(s, x - 14, 32, 6);
  /* little harbour at the near end of the lake: old town */
  for (i = 0, x = X(3040); x < X(3225); i++) { q = 7 + Math.floor(hsh(i * 2.3) * 4); e = 11 + Math.floor(hsh(i * 5.1 + 2) * 7); home(s, x, 36, q, e, [13, 11, 15, 14, 11][i % 5], i % 3 ? 16 : 17, i + 30); x += q; }
  for (j = 0; j < 5; j++) for (x = X(3760) + j * 9; x < X(4060) - j * 8; x++) { y = 34 - j * 2 - Math.round(1.6 * Math.sin((x - X(3760)) / 34 * PI)); put(s, x, y, x % 3 ? 56 : 57); put(s, x, y + 1, 5); put(s, x, y + 2, 5); } edges(s);
  /* by the line, speed 1, foot at row 48 */
  s = L3 = strip(LEN, 5, 49);
  for (x = 0; x < LEN; x++) { if (inR(x, BRG) || inR(x, STN, 6)) continue; k = inR(x, LAKE, -20) || inR(x, CURVES[0], -90); q = n1(x / 9, 12) * n1(x / 37, 14); y = Math.round((k ? 0.8 : 1.6) + (k ? 2 : 7) * q); for (j = 0; j < y; j++) put(s, x, 48 - j, j > y - 2 ? 27 : 26); if (hsh(x * 1.7) > 0.86) put(s, x, 48 - y, [35, 36, 46][x % 3]); }
  for (x = 0; x < LEN; x++) { q = inR(x, [20, 330]) || inR(x, [560, 700]) || inR(x, [3560, 3700]) ? 1 : 0; if (q) { if (x % 16 < 2) vl2(s, x, 41, 8, 46); hrow(s, x, 43, 1, 46); hrow(s, x, 46, 1, 46); } if (inR(x, [LAKE[0] + 60, LAKE[1] - 40])) { j = x % 26; if (j < 22) { hrow(s, x, 45, 1, 11); rect2(s, x, 46, 1, 3, j > 19 ? 30 : 29); } else rect2(s, x, 47, 1, 2, 30); } }
  [[250, 17, 36, 1], [276, 15, 0, 2], [505, 18, 0, 3], [530, 15, 36, 4], [1020, 17, 36, 5], [1090, 18, 0, 6], [3480, 16, 0, 8], [3625, 17, 36, 9], [4140, 17, 0, 10], [4166, 15, 36, 11]].forEach(function (a) { apple(s, a[0], 48, a[1], a[2], a[3]); });
  [[402, 30], [414, 26], [700, 28], [1005, 31], [1680, 27], [2080, 29], [2094, 25], [3040, 30], [3500, 28], [3690, 27]].forEach(function (a) { birch(s, a[0], 48, a[1], a[0]); });
  for (i = 0; i < 12; i++) firs(s, 1662 + i * 14 + Math.floor(hsh(i) * 5), 49, 22 + Math.floor(hsh(i * 4.1) * 17)); firs(s, 2046, 49, 30); firs(s, 2062, 49, 23);
  [[320, 12], [735, 15], [985, 13], [1120, 16], [2130, 14], [2460, 8], [2700, 9], [2990, 15], [3700, 13], [4090, 14]].forEach(function (a, n) { bush(s, a[0], 48, a[1] * 2, a[1] * 0.62, n % 2 ? 36 : 35, n + 3); });
  /* the halt: house, canopy, platform; lit windows, nobody waiting */
  rect2(s, STN[0], 46, STN[1] - STN[0], 3, 29); hrow(s, STN[0], 46, STN[1] - STN[0], 46); rect2(s, 3270, 18, 122, 28, 13); rect2(s, 3270, 40, 122, 6, 15); for (i = 0; i < 6; i++) hrow(s, 3266 + i * 2, 17 - i, 130 - i * 4, i ? 16 : 42); for (i = 0; i < 6; i++) { x = 3278 + i * 19; if (i === 3) { rect2(s, x, 26, 11, 20, 46); rect2(s, x + 1, 27, 9, 19, 18); rect2(s, x + 3, 29, 5, 7, 20); } else { rect2(s, x, 27, 11, 11, 46); rect2(s, x + 1, 28, 4, 9, 19 + i % 4); rect2(s, x + 6, 28, 4, 9, 19 + i % 4); hrow(s, x - 1, 38, 13, 29); hrow(s, x, 39, 11, 36); } }
  for (x = 3258; x < 3402; x += 2) { put(s, x, 22, 46); put(s, x + 1, 22, 18); put(s, x, 23, 46); } rect2(s, 3256, 19, 148, 3, 18); for (x = 3262; x < 3402; x += 34) { rect2(s, x, 22, 2, 24, 58); put(s, x - 1, 23, 58); put(s, x + 2, 23, 58); }
  /* rushing past right under the window, speed 1.7 */
  s = L4 = strip(510, 40, 49); for (i = 0; i < 510; i++) { q = Math.max(0, n1(i / 17, 95) - 0.45) * 1.8 * (0.6 + 0.8 * n1(i / 2.3, 96)); y = Math.round(6 * q); for (j = 0; j < y; j++) put(s, i, 48 - j, j === y - 1 ? 5 : 44); }
  /* ground: plots by place, far and near; water */
  PLF = new Uint8Array(LEN); PLN = new Uint8Array(LEN); WAT = new Uint8Array(LEN); for (k = 0; k < 2; k++) for (x = 0, i = 0; x < LEN; i++) { q = 90 + Math.floor(hsh(i * 3.7 + k * 51) * 130); e = [1, 3, 5, 2, 4, 1, 5, 3, 6, 2][(i * 3 + k * 4 + Math.floor(hsh(i * 1.9 + k) * 3)) % 10]; for (j = 0; j < q && x < LEN; j++, x++) { y = e; if (inR(x, [1580, 2110])) y = j & 64 ? 1 : 2; if (inR(x, [1180, 1580])) y = k ? 1 : 2; if (inR(x, [3010, 3460])) y = 8; if (inR(x, [3700, 4090])) y = k ? 7 : 1; (k ? PLN : PLF)[x] = y; } }
  for (x = 0; x < LEN; x++) WAT[x] = inR(x, LAKE, -10) ? 1 : inR(x, LAKE) ? 2 : inR(x, BRG, -14) ? 3 : inR(x, BRG, -4) ? 4 : inR(x, [1395, 1435]) ? 3 : 0;
  ROWT = new Float32Array(16); for (i = 0; i < 16; i++) ROWT[i] = i < 8 ? 0 : 1;
  frost(); roomMap();
}
function rect2(s, x, y, w, h, v) { box(s, x, y, w, h, v); }
/* order in which ice covers the pane: from the lower corners and the frame, in feathers */
function frost() { var x, y, a, b, i, q; FRO = new Float32Array(W * H); for (y = Y0; y <= Y1; y++) for (x = X0; x <= X1; x++) { a = Math.max(0, Math.min(x - 9, 97 - x)) / 25 + (Y1 - y) / 40; b = Math.max(0, Math.min(x - 8, 94 - x)) / 11 + Math.abs(y - 4) / 22; q = Math.min(a, b + 0.25); i = Math.abs(((x + y * 1.3) % 7) - 3) / 3; FRO[y * W + x] = q + 0.16 * i + 0.22 * (NT[(y * 2 % 64) * 128 + (x * 2 % 128)] - 0.5); } }
/* ---------- the ground as a plane, water that mirrors ---------- */
function sp(y) { return 0.06 + (y - 28) * 0.05; }
/* 1 2 meadows, 3 wheat, 4 lavender, 5 young rows, 6 ploughed, 7 vines, 8 trodden ground: ridge and furrow */
var GRD = [0, '#94d084', '#94d084', '#74bc7c', '#74bc7c', '#f8d47c', '#e8b868', '#b094dc', '#84b47c', '#a8dc7c', '#78b088', '#e0a898', '#c48c8c', '#90c468', '#e0c49c', '#dcccc0', '#d0c0bc'], GPER = [0, 40, 40, 9, 13, 13, 11, 16, 40], GC = new Float64Array(4 * 24 * 3);
function groundTones() {
  var k, i, c, q, sn = sm(cv), w = mix(WQ, SK[2], 0.45), z = [0.6, 0.3, 0.12, 0], wh; for (k = 0; k < 4; k++) { wh = A('#f8faff', z[k]); for (i = 1; i < 17; i++) { c = A(GRD[i], z[k]); q = i & 1; if (sn > 0) c = mix(c, q ? wh : mix(wh, WQ, 0.14), sn * 0.96); if (slu > 0.01) c = mix(c, q ? wh : mix(c, WQ, 0.5), slu * (q ? 0.62 : 0.6)); if (ha > 0.01) c = mix(c, wh, ha * (q ? 0.86 : 0.45)); if (fld > 0.01 && (!q || i < 5)) c = mix(c, w, fld * (i < 5 ? (i > 2 ? 0.7 : 0.25) : 0.85)); else if (wet > 0.01) c = mix(c, w, wet * (q ? 0.06 : 0.24)); j3(GC, (k * 24 + i) * 3, c); } j3(GC, (k * 24 + 17) * 3, mix(A('#64a47c', z[k]), wh, sn * 0.7)); j3(GC, (k * 24 + 18) * 3, mix(A('#f0dcb8', z[k]), wh, sn)); j3(GC, (k * 24 + 19) * 3, mix(SK[2], '#ffffff', 0.4)); }
}
function j3(a, i, c) { a[i] = c[0]; a[i + 1] = c[1]; a[i + 2] = c[2]; }
function ground() {
  var y, x, s, inv, k, X, off, xi, w, c, p, r, far, P, pw, src, q, rip, wr = WQ[0], wg = WQ[1], wb = WQ[2], cs = S.cs, shd = w1.partly, gw = w1.windy * D + w1.storm * 0.6, m, sx, wob;
  for (y = HZN + 1; y <= Y1; y++) {
    s = sp(y); inv = 1 / s; k = y < 31 ? 0 : y < 35 ? 1 : y < 41 ? 2 : 3; far = y < 38; P = far ? PLF : PLN; off = V + (X0 - OX) * inv; p = (y * W + X0) * 3; src = Math.max(Y0, Math.round(29 - (y - 28) * 0.78)); q = clamp(0.3 + 0.026 * (y - 28) + chop * 0.3 + wet * 0.2, 0, 0.93); rip = Math.round(Math.sin(y * 2.1 + t * 1.3) * (y - 28) * 0.09 + Math.sin(y * 1.1 - t * 0.8) * chop); wob = 24 * Math.sin(y * 0.42);
    for (x = X0; x <= X1; x++, p += 3) {
      X = off + (x - X0) * inv; if (X < 0) X += LEN; else if (X >= LEN) X -= LEN; xi = Math.floor(X + wob); if (xi < 0) xi += LEN; else if (xi >= LEN) xi -= LEN; w = WAT[xi];
      if (w > 2 || (w && y < 45)) { if (w & 1) { sx = x + rip; sx = sx < X0 ? X0 : sx > X1 ? X1 : sx; r = (src * W + sx) * 3; fb[p] = fb[r] + (wr - fb[r]) * q; fb[p + 1] = fb[r + 1] + (wg - fb[r + 1]) * q; fb[p + 2] = fb[r + 2] + (wb - fb[r + 2]) * q; } else { c = (k * 24 + 18) * 3; fb[p] = GC[c]; fb[p + 1] = GC[c + 1]; fb[p + 2] = GC[c + 2]; } continue; }
      xi = Math.floor(X); w = P[xi]; m = 0; if (y === 38) c = 17; else { c = w * 2 - 1; if (s > 0.16) { r = X / GPER[w]; r -= Math.floor(r); if (w > 2) { if (r > 0.52) c++; } else if (NT[((y * 3) & 63) * 128 + ((xi >> 2) & 127)] > 0.56) c++; } }
      c = (k * 24 + c) * 3; q1 = 1; if (shd > 0.02) { r = NT[((y >> 1) & 63) * 128 + (((X + cs) >> 4) & 127)]; if (r > 0.5) q1 = 1 - shd * Math.min(0.3, (r - 0.5) * 5); } if (gw > 0.05) { r = NT[((y * 2) & 63) * 128 + (((X - S.gw) >> 1) & 127)]; if (r > 0.55) q1 *= 1 + gw * Math.min(0.2, (r - 0.55) * 1.6); }
      fb[p] = Math.min(255, GC[c] * q1); fb[p + 1] = Math.min(255, GC[c + 1] * q1); fb[p + 2] = Math.min(255, GC[c + 2] * (q1 < 1 ? q1 + (1 - q1) * 0.45 : q1));
    }
    q = clamp(0.3 + 0.026 * (y - 28), 0, 1);
  }
}
var q1 = 1.0;
function isW(x, y) { var X = V + (x - OX) / sp(y) + 24 * Math.sin(y * 0.42); X = wrap(X, LEN); var w = WAT[X | 0]; return w === 3 || (w === 1 && y < 45); }
function glints() { /* light on the water: path under sun or moon, bars that come and go, waves in wind */
  var y, x0, a, col, n, m, w, q, i, x, h, j, c, dk; if (!(rel(LAKE[0]) < 900 && rel(LAKE[1]) > -900) && !(Math.abs(rel(865)) < 500) && !(Math.abs(rel(1415)) < 300)) return;
  a = U * SUN * clamp(1.6 - 2 * N, 0, 1); x0 = Math.round(53 + YW * 0.7); col = mix(SK[2], '#fff4b8', 0.5); q = clamp(N * 2 - 1, 0, 1) * MOON; if (q > a) { a = q * 0.9; x0 = Math.round(82 + YW * 0.7); col = C('#e0eaff'); }
  if (a > 0.05) for (y = HZN + 2; y < 45; y++) { q = y - HZN; n = Math.sin(t * 1.2 + y * 1.7); m = Math.sin(t * 0.9 + y * 2.9 + 1); w = 4 + Math.round(q * 0.35 + 2 * n); x = Math.round(x0 - w / 2 + m * (0.4 + q * 0.09)); for (i = 0; i < w; i++) if (isW(x + i, y)) px2(x + i, y, col, a * 0.8); }
  for (i = 0; i < 34; i++) { y = HZN + 2 + Math.floor(hsh(i * 7.7) * 15); q = Math.sin(t * (0.9 + hsh(i)) + i * 2.4); if (q <= 0) continue; x = Math.round(wrap(hsh(i * 3.3) * 120 - V * sp(y), 120)) + X0 - 8; w = 2 + ((y - HZN) >> 2); for (j = 0; j < w; j++) if (isW(x + j, y)) px2(x + j, y, mix(SK[2], '#ffffff', 0.5), q * 0.55 * (1 - 0.7 * w1.fog)); }
  if (chop > 0.05) for (i = 0; i < 16; i++) { q = (i + hsh(i * 3.7)) / 16; y = Math.round(HZN + 4 + q * q * 13); w = Math.round(6 + 15 * q); h = chop * (0.4 + 0.6 * Math.sin(t * 0.9 + i * 2.1)) * (1.2 + 4 * q); if (h < 1) continue; x = Math.round(wrap(hsh(i * 5.1) * 150 - V * sp(y) - t * 6 * (0.5 + q), 150)) - 22; c = mix(mix(SK[2], '#ffffff', 0.6), WQ, 0.15); dk = mix(WQ, '#102448', 0.35); for (j = 0; j < w; j++) { if (!isW(x + j, y)) continue; n = j < w * 0.3 ? j / (w * 0.3) : Math.pow(1 - (j - w * 0.3) / (w * 0.7), 1.7); n = Math.round(h * n); vl(x + j, y - n, n + 1, j < w * 0.3 ? dk : mix(WQ, SK[1], 0.35)); if (n > 0 && j > w * 0.2 && j < w * 0.55) vl(x + j, y - n, 1 + (h > 3 ? 1 : 0), c); } }
}
function px2(x, y, c, a) { if (x < X0 || x > X1) return; var p = (y * W + x) * 3; fb[p] += (c[0] - fb[p]) * a; fb[p + 1] += (c[1] - fb[p + 1]) * a; fb[p + 2] += (c[2] - fb[p + 2]) * a; }

/* ---------- life on the way ---------- */
function shuttle() { /* a tiny local train on the far shore */ var u = wrap(t * 5 + 40, 300), x, i, l = mix(A('#dcecf4', 0.6), '#ffdc80', NLIT), c = A('#f07868', 0.55); if (rel(2550) > 700 || rel(2550) < -700) return; x = at(3150 - u * 4, 0.16); for (i = 0; i < 18; i++) { if (i % 6 === 5) continue; vl(x + i, 29, 2, c); if (i % 6 && i % 2) px(x + i, 29, l); } }
function steamer() { /* white paddle boat, windows give back the sky */
  var u = S.st, x = at(2280 + u, 0.42), y = 36, i, c, w, l; if (x < -26 || x > 132) return; w = A('#fffaf0', 0.2); c = mix(A('#7c94b4', 0.2), '#ffd870', NLIT); hl(x - 9, y - 1, 19, w); hl(x - 8, y, 17, A('#e0604c', 0.2)); rect(x - 6, y - 4, 13, 3, w); for (i = 0; i < 6; i++) px(x - 5 + i * 2, y - 3, c); hl(x - 7, y - 5, 15, A('#e8c49c', 0.2)); rect(x - 1, y - 9, 2, 4, A('#e0604c', 0.2)); hl(x - 1, y - 9, 2, A('#48506c', 0.2)); rect(x - 2, y - 2, 4, 2, A('#d8ccd4', 0.2)); vl(x + 7, y - 8, 4, A('#b89898', 0.2));
  puff(x, y - 10, 15, 0.45, 5, 0.55); l = mix(SK[2], '#ffffff', 0.5); hl(x - 15, y + 1, 24, l, 0.55); hl(x - 20, y + 2, 14, l, 0.3); if (NLIT > 0.3) for (i = 0; i < 4; i++) hl(x - 5 + (i & 1), y + 2 + i, 9 - i, '#ffc870', 0.4 * NLIT * (1 - i / 5)); }
/* one torn plume, trailing to the right and up from x, y */
function puff(x, y, n, rise, sd, a) { var i, h, c = mix(mix(SK[2], '#ffffff', 0.5 * D + 0.2), HZC, 0.2), c2 = mix(c, SK[0], 0.3), e = 1 - 0.7 * chop; for (i = 0; i < n; i++) { h = 1.4 + i * 0.16 + 2.6 * (n1(i / 3.1 - t * 1.6, sd) - 0.4); if (h < 0.7 || (i > n * 0.6 && n1(i / 1.7 - t * 2, sd + 3) < 0.4)) continue; var yy = Math.round(y - Math.pow(i, 0.8) * rise * e - h * 0.6); vl(x + i, yy, Math.round(h), c, a * (1 - i / n * 0.7)); if (h > 2.4) vl(x + i, yy + Math.round(h) - 1, 1, c2, a * (1 - i / n)); } }
var CHM = [[92, 25], [190, 25], [292, 25], [1080, 25], [3060, 23], [3130, 21], [3560, 25]];
function chimneys() { var i, x, a = clamp(U + N + D * (cv + slu + w1.cloudy + w1.rain + w1.fog), 0, 1) * (1 - w1.storm); if (a < 0.05) return; for (i = 0; i < CHM.length; i++) { x = at(CHM[i][0], 0.36) + 3; if (x > -12 && x < X1) puff(x, CHM[i][1], 11, 0.75, i + 7, 0.6 * a); } }
function signal() { var i, x, on = S.hk, c, q = clamp(S.sg, 0, 1), y = 14; for (i = 0; i < STOPS.length; i++) { x = at(STOPS[i] + 10, 1); if (x < -12 || x > W) continue; vl(x, y - 3, 51 - y, A('#f4ecf0')); vl(x + 1, y - 3, 51 - y, A('#a498b4')); px(x, y - 4, A('#e4584c')); c = A('#f0584c'); for (var j = 0; j < 9; j++) { var yy = y + Math.round((1 - q) * j * 0.7); vl(x + 2 + j, yy, 3, j === 6 ? A('#fffaf0') : c); } rect(x - 2, y, 2, 3, mix('#58e0a0', '#ff5040', q)); glow(x - 1, y + 1, 7, mix('#40c888', '#ff4838', q), (0.12 + 0.4 * (U + N)) * (0.35 + 0.65 * q)); } }
function poles() { var i, x, y, u, n = 150, a = Math.floor((V - 70) / n), c = A('#a08090'), w = mix(A('#7c7498'), SK[1], 0.35), bad, X; for (i = a; i < a + 3; i++) { X = wrap(i * n, LEN); bad = poleOff(X) || poleOff(X + n); if (!bad) for (u = 0; u <= n; u++) { x = OX + Math.round(i * n + u - V); if (x < X0 || x > X1) continue; y = 7 + Math.round(26 * (u / n) * (1 - u / n)); px(x, y, w, 0.6); px(x, y + 4, w, 0.5); } if (!poleOff(X)) { x = OX + Math.round(i * n - V); vl(x, 5, 44, c); vl(x + 1, 5, 44, A('#c8a4a8')); hl(x - 3, 7, 8, c); hl(x - 3, 11, 8, c); px(x - 3, 6, A('#fffaf0')); px(x + 4, 6, A('#fffaf0')); } } }
function poleOff(X) { X = wrap(X, LEN); return inR(X, TUN, 40) || inR(X, BRG, 20) || inR(X, STN, 40) || inR(X, CURVES[0], 60) || inR(X, CURVES[1], 60) || inR(X, LAKE, 0); }

/* ---------- the curve: the line bends into view, our own engine far ahead on the arches ---------- */
var LOCO = [0.98, 1, 1, 1, 0.98, 0.7, 0.7, 0.7, 0.72, 0.9, 0.92, 0.72, 0.7, 0.7, 0.72, 0.72, 1.12, 1.16, 0.72, 0.66, 0.4, 0.3];
function curve() {
  var K = KA / 40, F = 96, ca = 0.766, sa = 0.643, s, th, f0, la, d, sd, x, px0 = 999, x1, z, yr, yt, i, u, e, ck = -1, yb, st = A('#f8e8d8', 0.1), s2 = A('#d8c0c0', 0.1), s3 = A('#b09cb0', 0.1), wh = A('#f6f9ff', 0.1), dk = A('#40506c', 0.1), tl = A('#409c9c', 0.1), cr = A('#fff0d4', 0.1), rf = A('#a45c64', 0.1), rd = A('#e4584c', 0.1), gl = mix(A('#5c7ca0', 0.1), '#ffd878', clamp(NLIT * 1.1, 0, 1)), sn = sm(cv), h, v, cx = 0, cy = 0, cz = 0; if (KA < 0.03) return;
  if (sn > 0.4) rf = mix(rf, wh, sn);
  for (s = 118; s > 13; s -= s > 60 ? 0.35 : 0.2) { th = s * K; if (th > 2.9) continue; f0 = Math.sin(th) / K; la = (1 - Math.cos(th)) / K; d = la * ca + f0 * sa; if (d < 6) continue; sd = f0 * ca - la * sa; x1 = Math.round(CTR + F * sd / d); if (x1 === px0) continue; if (px0 === 999) px0 = x1 - 1; z = F / d;
    for (x = px0 + 1; x <= x1; x++) { if (x < X0 || x > X1) continue; yr = Math.round(28 + 3.7 * z); h = Math.max(2, Math.round(0.9 * z)); yb = Math.round(28 + 12.5 * z);
      /* arches */ u = s / 10; u -= Math.floor(u); e = Math.abs(u - 0.5) * 2; v = e > 0.74 ? yb : yr + h + Math.round((1 - Math.sqrt(1 - e * e / 0.56)) * 3.6 * z + 0.8 * z); if (v > Y1 + 1) v = Y1 + 1; vl(x, yr + 1, v - yr - 1, u > 0.5 && u < 0.92 && e > 0.74 ? st : e > 0.74 ? s3 : s2); vl(x, yr + 1, Math.max(1, h >> 1), st); hl(x, yr + 1, 1, sn > 0.3 ? wh : st);
      /* train: engine 62..82, tender, coaches behind */
      if (s < 84 && s > 62) { i = LOCO[Math.floor((s - 62) / 22 * LOCO.length)]; e = Math.round(4.4 * z * i); yt = yr - e; vl(x, yt, e, dk); i = (s - 62) / 22; if (i < 0.22) { vl(x, yt, 1, rf); if (i > 0.05 && i < 0.17) vl(x, yt + 2, 2, mix(gl, '#ffb060', NLIT * 0.5)); } else if (i < 0.86) { vl(x, yr - Math.round(4.4 * z * 0.62), 1, mix(dk, '#c4d8e8', 0.45)); } vl(x, yr - Math.max(1, Math.round(1.1 * z)), 1, rd); if (i > 0.755 && !cx) { cx = x; cy = yt; cz = z; } if (i > 0.95 && U + N > 0.2) glow(x, yr - 3, 5, '#ffe0a0', 0.4 * (U + N)); }
      else if (s <= 62) { i = s < 55 ? Math.floor((55 - s) / 16) : 9; u = s < 55 ? (55 - s) / 16 - i : (62 - s) / 7; if (u > 0.045 && u < 0.955) { if (i === 9) { e = Math.round(2.8 * z); vl(x, yr - e, e, dk); vl(x, yr - e, 1, A('#54485c')); } else { e = Math.round(4.5 * z); yt = yr - e; vl(x, yt, e, tl); vl(x, yt, Math.max(1, Math.round(0.7 * z)), rf); vl(x, yt + Math.max(1, Math.round(0.7 * z)), Math.max(2, Math.round(1.7 * z)), cr); v = u * 6.5; v -= Math.floor(v); if (v > 0.3 && v < 0.85 && u > 0.08 && u < 0.92) vl(x, yt + Math.max(2, Math.round(1.05 * z)), Math.max(1, Math.round(1.1 * z)), gl); vl(x, yr - Math.max(1, Math.round(0.45 * z)), Math.max(1, Math.round(0.45 * z)), dk); } } } }
    px0 = x1; }
  if (cx) plume(cx, cy - 1, cz);
}
/* the engine's smoke: one connected torn mass, rolling back over the coaches */
function plume(x0, y0, z) { var i, h, y, c = mix(mix(SK[2], '#ffffff', 0.55 * D + 0.25), HZC, 0.12), c2 = mix(c, mix(SK[1], '#7c7c9c', 0.4), 0.42), w, L = 46, fl2 = 1 - 0.6 * clamp(WD, 0, 1); for (i = 0; i < L; i++) { if (x0 + i > X1) break; w = i / L; h = (2.4 + 9 * w) * (0.55 + 0.8 * n1(i / 5 - t * 2.1, 21)) + 1.8 * (n1(i / 1.8 - t * 3.4, 23) - 0.5); if (i > 24) h = h * Math.pow((L - i) / (L - 24), 0.8) + 1.6 * (n1(i / 1.5 - t * 3, 25) - 0.5); if (h < 0.8) continue; y = y0 - 1 - Math.pow(i, 0.62) * 1.25 * fl2 - h * 0.5; var a = 0.96 - 0.3 * w; vl(x0 + i, Math.round(y), Math.max(1, Math.round(h)), c, a); if (h > 3) vl(x0 + i, Math.round(y + h * 0.62), Math.max(1, Math.round(h * 0.38)), c2, a * 0.9); } }

/* ---------- close by: girders, another train, tunnel ---------- */
function girders() {
  var x0 = OX + rel(BRG[0]) * 1.7, x1 = OX + rel(BRG[1]) * 1.7, P = 68, a, i, x, y, u, c = A(BASE[58]), l = A(BASE[59]), d = A('#4c7090'), top = 7, bot = 45, sn = sm(cv), e0, e1; if (x1 < X0 - 4 || x0 > X1 + 4) return; e0 = Math.max(X0, Math.round(x0)); e1 = Math.min(X1, Math.round(x1));
  for (i = 0; i * P < (BRG[1] - BRG[0]) * 1.7; i++) { a = Math.round(x0 + i * P); if (a > X1 || a + P < X0) continue; for (y = top; y <= bot; y++) { u = (y - top) / (bot - top); x = a + Math.round((i & 1 ? 1 - u : u) * P); rect(Math.max(X0, x), y, Math.min(4, x + 4 - X0), 1, c); if (x >= X0 && x <= X1) px(x, y, l); } }
  for (i = 0; i * P <= (BRG[1] - BRG[0]) * 1.7 + 1; i++) { x = Math.round(x0 + i * P); rect(x, top, 4, bot - top, c); vl(x, top, bot - top, l); vl(x + 3, top, bot - top, d); }
  if (e1 > e0) { rect(e0, top - 2, e1 - e0 + 1, 4, c); hl(e0, top - 2, e1 - e0 + 1, sn > 0.3 ? A('#f8faff') : l); hl(e0, top + 1, e1 - e0 + 1, d); rect(e0, bot - 1, e1 - e0 + 1, 4, c); hl(e0, bot - 1, e1 - e0 + 1, sn > 0.3 ? A('#f8faff') : l); }
}
var PLEN = 560;
function passing() { /* engine first, then coaches with drawn blinds */
  var x0 = Math.round(S.ps), i, x, y, u, e, c, X, top = 12, sn = sm(cv), lb = clamp(NLIT, 0, 1), cr = A('#e07860'), c2 = A('#c45c58'), cm = A('#fff0d8'), rf = sn > 0.3 ? A('#f4f8ff') : A('#8c7c94'), dk = A('#545c80'), d2 = A('#3c4468'), md = A('#8490b4'), gl = mix(mix(SK[1], SK[2], 0.4), '#ffd890', lb), bl = mix(A('#f4d8a8'), '#ffc468', lb), br = A('#f8d080'); if (x0 > X1 || x0 + PLEN < X0) return;
  for (x = X0; x <= X1; x++) { X = x - x0; if (X < 0 || X >= PLEN) continue;
    if (X < 92) { /* engine: buffer beam, smokebox, boiler with bands, cab */ if (X < 3) { vl(x, 34, 6, c2); continue; } if (X < 66) { u = X < 8 ? Math.round((8 - X) * 0.7) : 0; if (X > 4) { vl(x, 18 + u, 16 - u, dk); vl(x, 19 + u, 2, md); vl(x, 30, 4, d2); if (X % 17 < 2 && X > 14) vl(x, 18, 16, br); if (X < 14) vl(x, 18 + u, 16 - u, d2); } if (X > 9 && X < 17) vl(x, 12, 7, X < 11 ? md : d2); if (X > 7 && X < 19) vl(x, 11, 2, dk); if (X > 34 && X < 46) vl(x, 14 + (X < 36 || X > 43 ? 2 : 0), 5, br); } else if (X < 88) { vl(x, 14, 22, dk); vl(x, 12, 2, rf); if (X > 69 && X < 83) vl(x, 17, 8, mix(gl, '#ffb060', 0.3 * lb)); vl(x, 34, 2, br); } if (X < 88) { vl(x, 34, 2, cr); vl(x, 36, 3, d2); } }
    else { u = (X - 92) % 117; if (u >= 112) { vl(x, 20, 20, d2); continue; } e = u < 2 || u > 109; vl(x, top + (e ? 1 : 0), 3, rf); vl(x, top + 3, 13, cm); vl(x, top + 16, 1, br); vl(x, top + 17, 10, cr); vl(x, top + 26, 2, c2); vl(x, top + 28, 3, d2); i = (u - 8) % 34; if (u > 8 && u < 108 && i < 23) { c = i < 1 || i > 21 ? br : gl; vl(x, top + 5, 10, c); if (i > 0 && i < 22) { vl(x, top + 5, [4, 7, 3, 5][Math.floor((X - 92) / 34) % 4], bl); vl(x, top + 14, 1, br); } } } }
  /* wheels */
  for (i = 0; i < 4; i++) wheel(x0 + 22 + i * 15, 41, 6, dk, md, c2); for (i = 0; i < 4; i++) { x = x0 + 92 + i * 117; wheel(x + 16, 43, 4, d2, md, d2); wheel(x + 28, 43, 4, d2, md, d2); wheel(x + 86, 43, 4, d2, md, d2); wheel(x + 98, 43, 4, d2, md, d2); }
  e = x0 + 12; if (e > -90 && e < X1) { c = mix(SK[2], '#ffffff', 0.4 * D + 0.2); for (i = 0; i < 74; i++) { u = 5.5 * n1(i / 7 - t * 3, 61) + 2 * n1(i / 2 - t * 5, 63) - i * 0.045; if (u > 1 && e + i >= X0) vl(e + i, Math.round(10 - u * 0.75), Math.round(u), c, 0.85); } }
}
function wheel(x, y, r, c, l, h) { if (x + r < X0 || x - r > X1) return; disc(x, y, r, c); var a = -(S.ps * 0.8 + V) / r * 0.5, i; disc(x, y, r - 2, l); if (r > 4) disc(x, y, 1, h); else px(x, y, h); if (r > 4) for (i = 0; i < 5; i++) line(x, y, x + Math.cos(a + i * TAU / 5) * (r - 2), y + Math.sin(a + i * TAU / 5) * (r - 2), c); }
/* what the dark glass gives back: the compartment behind the viewer's side of the table, seen in reverse */
function tunnel() {
  var x0 = OX + rel(TUN[0]) * 2.2, x1 = OX + rel(TUN[1]) * 2.2, a = Math.max(X0, Math.round(x0)), b = Math.min(X1, Math.round(x1)), x, y, c = mix('#2c3458', AMB, 0.12), l = clamp(0.35 + LMP * 0.65, 0, 1), i, st = A('#ece0dc'), s2 = A('#bcacb8'), g; TN = clamp((b - a) / (X1 - X0), 0, 1); if (b < a) { TN = 0; edge(x0, x1, st, s2); return; }
  setClip(a, Y0, b - a + 1, Y1 - Y0 + 1); rect(a, Y0, b - a + 1, 45, c); g = mix(c, '#5c6088', 0.5);
  /* courses of the wall sweep by */ for (i = 0; i < 4; i++) for (x = Math.floor(-wrap(V * 2.2 + i * 31, 62)); x < W; x += 62) { hl(x, 12 + i * 11, 34, g, 0.55); hl(x + 4, 13 + i * 11, 22, g, 0.3); }
  for (x = Math.floor(-wrap(V * 2.2, 150)) + 40; x < W + 20; x += 150) { glow(x, 14, 10, '#ffb860', 0.4); rect(x - 1, 13, 3, 2, '#ffe0a0'); }
  mirrored(l); setClip(X0, Y0, X1 - X0 + 1, Y1 - Y0 + 1); edge(x0, x1, st, s2);
}
function edge(x0, x1, st, s2) { var i, y; x0 = Math.round(x0); x1 = Math.round(x1); for (i = 0; i < 9; i++) { if (x0 - 9 + i >= X0 && x0 - 9 + i <= X1) for (y = Y0; y <= Y1; y++) px(x0 - 9 + i, y, (y + (i > 4 ? 3 : 0)) % 7 === 0 || i === 8 ? s2 : st); if (x1 + 1 + i >= X0 && x1 + 1 + i <= X1) for (y = Y0; y <= Y1; y++) px(x1 + 1 + i, y, (y + (i > 4 ? 3 : 0)) % 7 === 0 || i === 0 ? s2 : st); } }
function mirrored(l) {
  var w = 0.62 * l, r = Math.round(RCK * 0.6); rect(X0, Y0, 103, 45, '#b46458', w * 0.62); rect(X0, 36, 103, 13, '#8c4c54', w * 0.55);
  /* door with its long pane, brass handle */ rect(48 + r, 9, 25, 40, '#c87c64', w * 0.8); rect(47 + r, 8, 27, 1, '#f0c078', w * 0.9); vl(47 + r, 9, 40, '#f0c078', w * 0.8); vl(73 + r, 9, 40, '#f0c078', w * 0.8); rect(53 + r, 13, 15, 19, '#6c7ca4', w * 0.9); rect(55 + r, 14, 3, 17, '#a4b8d0', w * 0.5); hl(52 + r, 12, 17, '#f0c078', w * 0.8); hl(52 + r, 32, 17, '#f0c078', w * 0.8); rect(50 + r, 35, 2, 4, '#ffe0a0', w);
  /* rack with a suitcase and a hat box */ hl(8 + r, 19, 33, '#f0c078', w); hl(8 + r, 21, 33, '#f0c078', w * 0.6); rect(12 + r, 11, 16, 8, '#48a0a0', w); rect(15 + r, 11, 2, 8, '#f0d08c', w * 0.8); rect(23 + r, 11, 2, 8, '#f0d08c', w * 0.8); hl(18 + r, 10, 4, '#f0d08c', w * 0.8); rect(31 + r, 13, 8, 6, '#f4dcc4', w * 0.9); hl(30 + r, 13, 10, '#e47c68', w * 0.9);
  /* lamp */ glow(88 + r, 18, 15, '#f0b070', 0.3 * l); for (var i = 0; i < 6; i++) hl(85 + r - (i >> 1), 14 + i, 7 + (i >> 1) * 2, '#ffe0a0', 0.85 * l); vl(88 + r, 20, 5, '#f0c078', w);
  /* tea glass from behind */ rect(70, 40, 6, 7, '#e8b070', w * 0.8); hl(69, 44, 8, '#e4e4f0', w * 0.9);
}
/* ---------- what falls, blows and clings ---------- */
function falling() {
  var i, q, n, x, y, a, c = mix(SK[2], '#ffffff', 0.72), c2 = mix(SK[1], '#ffffff', 0.4), j, wd = X1 - X0, vv = S.v / 22, e;
  a = pr.rain; for (i = 0; i < 34 * a; i++) { q = t * 1.15 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = X0 + hsh(i * 5.3 + n * 1.7) * 135 - q * 26 * vv; for (j = 0; j < 3; j++) vl(x + j * 1.1, Y0 + q * 46 - j * 2, 2, i & 1 ? c : c2, 0.5 - j * 0.1); }
  a = pr.storm; for (i = 0; i < 46 * a; i++) { q = t * 1.6 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = X0 + hsh(i * 5.3 + n * 1.7) * 170 - q * 62; for (j = 0; j < 6; j++) px(x + j * 1.3, Y0 + q * 48 - j, i & 1 ? c : c2, 0.6 - j * 0.08); }
  a = pr.downpour; for (i = 0; i < 52 * a; i++) { q = t * 1.6 + hsh(i * 3.1); n = Math.floor(q); q -= n; vl(X0 + hsh(i * 5.3 + n * 1.7) * wd - q * 6, Y0 + q * 52 - 8, 8, i & 1 ? c : c2, 0.42); }
  a = pr.sleet; for (i = 0; i < 36 * a; i++) { q = t * (i & 1 ? 0.85 : 0.5) + hsh(i * 3.7); n = Math.floor(q); q -= n; x = X0 + hsh(i * 5.9 + n * 1.3) * 140 - q * 34; y = Y0 + q * 45; if (i & 1) { vl(x, y, 2, c, 0.7); px(x + 1, y - 1, c, 0.5); } else rect(x, y, 2, 2, '#f4f8ff', 0.9); }
  a = pr.snow; for (i = 0; i < 58 * a; i++) { e = i % 3 ? 1 : 2; q = hsh(i * 3.9) + t * (0.11 + 0.07 * hsh(i * 2)); n = Math.floor(q); q -= n; x = X0 + wrap(hsh(i * 9.7 + n) * 110 + Math.sin(t * 0.7 + i) * 3 - S.T * (0.35 + 0.3 * e), 108); rect(Math.floor(x), Y0 + Math.floor(q * 44), e, e, '#ffffff'); }
  a = pr.hail; for (i = 0; i < 38 * a; i++) { q = t * 0.8 + hsh(i * 4.7); n = Math.floor(q); q = (q - n) / 0.8; x = X0 + 6 + hsh(i * 7.3 + n * 2.1) * (wd - 4); j = 47; if (q < 0.45) { y = j - (0.45 - q) * 118; x += (0.45 - q) * 30; } else if (q < 0.9) { e = (q - 0.45) / 0.45; y = j - Math.sin(e * PI) * (6 + 5 * hsh(i + n)); x -= 9 * e; } else { e = Math.min(1, (q - 0.9) / 0.35); y = j - Math.sin(e * PI) * 2; x -= 9 + 4 * e; } rect(Math.round(x), Math.round(y) - 1, 2, 2, '#ffffff'); }
}
function petals(a) { var i, q, x, y, g, c1 = A('#f884ac'), c2 = A('#ffe08c'), c3 = A('#78c47c'); for (i = 0; i < 26; i++) { q = t * (0.42 + 0.2 * hsh(i * 2.7)) + hsh(i * 5.1); q -= Math.floor(q); x = X1 + 6 - q * 116; g = gust(x); if (hsh(i * 3.3) > a * (0.35 + g)) continue; y = 12 + 34 * hsh(i * 8.7) + 6 * Math.sin(q * 9 + i) - 5 * g; rect(Math.round(x), Math.round(y), 2, i % 4 ? 1 : 2, i % 3 === 0 ? c2 : i % 3 === 1 ? c1 : c3); } }
/* steam of our own engine, blown back along the upper part of the window: torn bank, never two alike */
function steam(a) { var x, h, u, e, y0, y1, c = mix(mix(SK[2], '#ffffff', 0.4 * D + 0.15), HZC, 0.2), c2 = mix(c, SK[1], 0.45); if (a < 0.03) return; for (x = X0; x <= X1; x++) { u = x + t * 34; e = n1(u / 52, 3); h = (e - 0.42) * 17 * a; if (h < 0.4 || n1(u / 2.1, 11) > 0.35 + h * 0.3) continue; y0 = Math.round(11 + 5 * n1(u / 33, 9) - h * (0.35 + 0.75 * n1(u / 4.2, 5)) - 1.6 * n1(u / 1.7, 6)); y1 = Math.round(11 + 5 * n1(u / 33, 9) + h * 0.5 * n1(u / 6.1, 7) + 1.8 * n1(u / 2.3, 8)); if (y1 < y0) continue; vl(x, y0, y1 - y0 + 1, c, 0.62); h = (y1 - y0) >> 1; if (h > 0) vl(x, y1 - h + 1, h, c2, 0.5); } }
function bank(y, th, f, sd, a) { var x, h, c = mix(HZC, '#ffffff', 0.2 * D), u; if (a < 0.03) return; for (x = X0; x <= X1; x++) { u = x - OX + V * f + t * 2; h = Math.round(th * (0.2 + 1.0 * n1(wrap(u, LEN * f) / 23, sd)) + 2 * n1(u / 5.5, sd + 1)); vl(x, y - h, h, c, a); vl(x, y - h - 1, 1, c, a * 0.45); } }
function pane() {
  var i, q, n, x, y, a, c = mix(SK[2], '#ffffff', 0.75), dk = mix(SK[0], '#203050', 0.3), v = S.v / 22, j, L, h, e, p, r;
  a = pr.downpour; if (a > 0.05) { /* running sheets: the view behind them is bent */
    for (y = Y0; y <= Y1; y++) { p = (y * W + X0) * 3; e = ((y + Math.floor(t * 5)) & 63) * 128; for (x = X0; x < X1 - 3; x++, p += 3) { q = NT[e + (((x + t * 46 - y * 0.5) >> 1) & 127)]; if (q > 1.02 - 0.44 * a) { r = p + (q > 0.68 ? 9 : 6); fb[p] = fb[r] * 0.8 + c[0] * 0.2; fb[p + 1] = fb[r + 1] * 0.8 + c[1] * 0.2; fb[p + 2] = fb[r + 2] * 0.8 + c[2] * 0.2; } } } }
  a = Math.max(pr.rain, pr.downpour, pr.storm, pr.sleet * 0.4); if (a > 0.03) for (i = 0; i < 26 * a; i++) { /* drops creep, gather, then run back along the glass */
    q = t * (0.2 + 0.12 * hsh(i * 2.3)) * (0.6 + 0.4 * v) + hsh(i * 5.7); n = Math.floor(q); q -= n; e = q < 0.3 ? q * 0.12 : 0.036 + Math.pow((q - 0.3) / 0.7, 1.4) * 1.1; x = Math.round(X0 + hsh(i * 3.1 + n * 1.9) * 118 - e * 96); y = Math.round(Y0 + 2 + hsh(i * 7.9 + n * 2.7) * 34 + e * 11); L = q < 0.3 ? 0 : Math.round(3 + 7 * Math.min(1, (q - 0.3) * 3)); for (j = 1; j < L; j++) px(x + 1 + j, y - Math.round(j * 0.14), c, 0.38 * (1 - j / L)); if (i % 3) { px(x, y, c, 0.85); px(x + 1, y, c, 0.55); px(x, y + 1, c, 0.6); } else { rect(x, y, 2, 2, c, 0.8); px(x + 1, y + 1, dk, 0.35); } }
  a = pr.sleet; if (a > 0.03) for (i = 0; i < 11 * a; i++) { q = t * 0.13 + hsh(i * 4.7); n = Math.floor(q); q -= n; e = q < 0.35 ? 0 : (q - 0.35) * 0.7; x = Math.round(X0 + 8 + hsh(i * 3.7 + n) * 96 - e * 34); y = Math.round(Y0 + 5 + hsh(i * 6.1 + n * 1.3) * 26 + e * 26); if (y > Y1 - 2) continue; j = q > 0.8 ? 1 : 0; hl(x - 1, y, 3 + (i & 1), '#f4f8fc'); hl(x - 2, y + 1, 4 - j + (i % 3), '#e8f0fa'); hl(x + 2, y, 3 + (i % 3), c, 0.4); if (e > 0.05) for (j = 1; j < 6; j++) px(x + 2 + j, y - (j >> 1), c, 0.32 - j * 0.05); }
  if (slu > 0.05) { /* ice under the upper frame: pointed, drawn out backwards by the wind of the ride */ hl(X0, Y0, X1 - X0 + 1, '#f4faff', Math.min(1, slu * 2)); for (i = 0, x = X0 + 5; x < X1; i++) { h = Math.round(slu * (1.5 + 6.5 * hsh(i * 3.7))); e = 2 + (h > 3 ? 1 : 0); for (j = 0; j < h; j++) { n = Math.max(1, Math.round(e * (1 - j / h))); hl(x - (j >> 2), Y0 + 1 + j, n, mix('#d4e8fc', SK[1], 0.2)); px(x - (j >> 2), Y0 + 1 + j, '#ffffff'); } x += e + 2 + Math.floor(hsh(i * 5.9) * 5); } }
  a = Math.max(ha, slu * 0.7); if (a > 0.03) for (x = X0; x <= X1; x++) { h = Math.round(a * (0.4 + 2.6 * n1(x / 5, 81) + 2.4 * clamp(1 - (x - X0) / 30, 0, 1))); if (h > 0) { vl(x, Y1 + 1 - h, h, A('#f8fcff')); if ((x & 1) && h > 1) px(x, Y1 - h + 2, A('#c4d8ec')); } }
  if (cv > 0.02) ice(sm(cv));
  a = w1.fog; if (a > 0.03) for (i = 0; i < 30 * a; i++) { /* beads low on the pane, now and then one runs */ q = t * 0.07 + hsh(i * 2.9); n = Math.floor(q); q -= n; x = Math.round(X0 + 1 + hsh(i * 3.3 + n) * 100); y = 34 + Math.floor(hsh(i * 7.3 + n) * 11); if (q > 0.6 && i % 10 === 0) { e = (q - 0.6) / 0.4; for (j = 1; j < 9; j++) if (j < e * 12) px(x - Math.round(e * 9) + j, y + Math.round(e * 6 - j * 0.66), c, 0.34 - j * 0.03); x -= Math.round(e * 9); y += Math.round(e * 6); } if (y <= Y1) { px(x, y, '#ffffff', 0.7); px(x, y + 1, dk, 0.2); } }
}
function ice(q) { var x, y, i, f, a, h, sn = A('#f6f9ff'), s2 = A('#c8dcf4'), wh = mix(sn, '#ffffff', 0.4); for (y = Y0, i = 0; y <= Y1; y++) for (x = X0; x <= X1; x++) { f = q * 0.62 - FRO[y * W + x]; if (f > 0) px2(x, y, wh, Math.min(0.72, f * 4)); } for (x = X0; x <= X1; x++) { h = Math.round(q * (1.6 + 2.2 * n1(x / 7, 83) + 8 * Math.pow(clamp(1 - (x - 8) / 34, 0, 1), 1.6) + 3 * Math.pow(clamp(1 - (97 - x) / 18, 0, 1), 2))); if (h > 0) { vl(x, Y1 + 1 - h, h, sn); px(x, Y1 - h, s2, 0.8); if (h > 3) vl(x, Y1 - (h >> 1) + 1, h >> 1, s2, 0.7); } } }

/* ---------- the compartment ---------- */
/* 1 2 3 brass; 4 5 6 cherry wood; 7 8 9 table; 10 panel line; 11 12 13 blanket; 14 15 sheet; 16 17 pillow; 18 table edge */
var MAT = [0, '#b88c50', '#f8d890', '#8c6450', '#c47868', '#b46a60', '#d08c78', '#e09070', '#ecA47c', '#cc7c64', '#a45c5c', '#4c7cc0', '#6c9cd8', '#3c62a4', '#fffaf4', '#dcd4e0', '#fff8ec', '#dccfd8', '#f8c890'];
function lx(x, y) { x -= 118; y = (y - 20) * 1.15; return clamp(1.05 - Math.sqrt(x * x + y * y) / 74, 0.04, 1); }
function roomMap() {
  var x, y, r = 6, dx, dy, d, m, q; RM = new Uint8Array(W * H); RLV = new Uint8Array(W * H);
  for (y = 0; y < H; y++) for (x = 0; x < W; x++) { dx = Math.max(X0 + r - x, 0, x - (X1 - r)); dy = Math.max(Y0 + r - y, 0, y - (Y1 - r)); d = Math.sqrt(dx * dx + dy * dy) - r; m = 0; q = n1(y / 1.6 + 1.2 * n1(x / 19, 7), 5 + (x > 109 ? 3 : 0));
    if (d <= 0) m = 0; else if (d <= 1.3) m = y < 26 ? 1 : 2; else if (d <= 2.5) m = y < 26 ? 2 : 1; else m = q > 0.72 ? 6 : q < 0.24 ? 5 : 4;
    if (x > 109) { m = x === 110 ? 10 : x === 111 ? 6 : m === 2 || m === 1 ? 4 : m; if ((x === 114 || x === 125) && y > 5 && y < 38) m = 10; if ((y === 5 || y === 38) && x > 113 && x < 126) m = 10; }
    if (y > 50) { m = y === 51 ? 2 : y === 52 ? 1 : 0; if (y > 52) { q = n1(x / 13 + y * 2.7, 9); m = q > 0.66 ? 8 : q < 0.3 ? 9 : 7; } if (y === 53) m = 18; }
    RM[y * W + x] = m; RLV[y * W + x] = Math.floor(lx(x, y) * 7.99); }
  /* the bed: blanket with the sheet turned down over a corner, pillow upright in the corner by the wall */
  for (x = 78; x < W; x++) { d = Math.round(54 - 1.2 * Math.sin((x - 78) / 16) - (x > 96 ? 1 : 0)); if (x < 84) d += Math.round(Math.pow((84 - x) / 6, 2) * 5); for (y = d; y < H; y++) { q = (x + (y - 54) * 0.6) % 13; RM[y * W + x] = y < d + 2 ? 12 : q < 2 ? 12 : q > 11 ? 13 : 11; } }
  for (x = 86; x < W; x++) { d = Math.round(53 - (x - 86) * 0.05); dx = Math.round(56.5 + Math.max(0, x - 92) * 0.21 + 0.7 * Math.sin(x / 5)); if (x < 90) { d += 90 - x; dx -= (90 - x) >> 1; } for (y = d; y <= dx && y < H; y++) RM[y * W + x] = y > dx - 1 ? 15 : 14; }
  for (x = 101; x < W; x++) { q = (x - 101) / 26; d = Math.round(43 + 5.5 * Math.pow(1 - Math.min(1, q * 2.2), 2) - 1.1 * Math.sin(q * 5)); for (y = d; y < 55; y++) RM[y * W + x] = y > 52 || (x < 104 && y > d + 2) || (y === d + 2 && x > 106 && x < 112) ? 17 : 16; }
}
function room() {
  var x, y, i, m, p, e, L = clamp(LMP, 0, 1), lut = [], q, w, o, tb;
  /* the polished table gives back the window */
  for (m = 1; m < 19; m++) for (i = 0; i < 8; i++) lut[m * 8 + i] = R(MAT[m], (i + 0.5) / 8);
  for (i = 0, p = 0; i < 8192; i++, p += 3) { m = RM[i]; if (!m) continue; e = lut[m * 8 + RLV[i]]; if (m > 6 && m < 10 && i > 6912 + 0) { x = i & 127; y = i >> 7; q = 0.34 - (y - 54) * 0.035; o = ((47 - (y - 54) * 3) * W + clamp(x, X0 + 2, X1 - 2)) * 3; if (y < 59 + 5) { fb[p] = e[0] + (fb[o] - e[0]) * q; fb[p + 1] = e[1] + (fb[o + 1] - e[1]) * q; fb[p + 2] = e[2] + (fb[o + 2] - e[2]) * q; continue; } } fb[p] = e[0]; fb[p + 1] = e[1]; fb[p + 2] = e[2]; }
  if (RIA > 0.1) { hl(8, 51, 92, RIM, RIA * 0.55); }
  /* light of the low sun or the moon travels over sheet and pillow */
  q = (U * SUN * 0.5 + N * MOON * 0.4 + D * SUN * 0.14) * (1 - TN) * S.pool; if (q > 0.03) { e = U > N ? C('#ffb468') : D > N ? C('#fff4d0') : C('#c4d8ff'); w = Math.round(6 * Math.sin(t * 0.21) + KA * 10); for (y = 44; y < H; y++) for (x = 88 + w + ((y - 44) >> 1); x < 110 + w + ((y - 44) >> 1); x++) if (x < W && RM[y * W + x] > 10 && (x - w - ((y - 44) >> 1)) !== 99) { p = (y * W + x) * 3; fb[p] += (e[0] - fb[p]) * q; fb[p + 1] += (e[1] - fb[p + 1]) * q; fb[p + 2] += (e[2] - fb[p + 2]) * q; } }
  lamp(L); curtains(); tea(L);
}
function lamp(L) { var i, tb = Math.round(SWG * 1.2), b = R('#f8d890', 0.9), d = R('#b88c50', 0.7), c; if (L > 0.05) glow(119 + tb, 20, 17, '#e8b078', 0.2 * L); rect(117, 31, 6, 2, d); rect(118, 32, 4, 4, b); vl(121, 32, 4, d); vl(119, 24, 8, b); vl(120, 24, 8, d); for (i = 0; i < 9; i++) { c = mix(R(i > 7 ? '#e8b088' : '#fcecd0', 0.2), i > 6 ? '#ffca70' : '#fff0b8', L * (0.7 + i * 0.03)); hl(117 - (i >> 1) + Math.round(tb * (1 - i / 14)), 15 + i, 6 + (i >> 1) * 2, c); } for (i = 0; i < 4; i++) px(114 + i * 3 + Math.round(tb * 0.4), 24, R('#e07c68', 0.8)); for (i = 0; i < 3; i++) vl(116 + i * 3 + Math.round(tb * 0.6), 17, 6, R('#e8c4a0', 0.3), 0.5 * (1 - 0.5 * L)); }
var CUR = ['#3c9898', '#5cbcb4', '#80dcd0', '#48a8a4', '#68c8bc', '#348c90'];
/* right curtain hangs from the rail and is held by a brass tie; in curves its skirt swings, with the vent open it flies */
function curtains() {
  var y, j, g, m, i, u, c, CC = [], G = CRT, x0 = 108, o; for (i = 0; i < 6; i++) CC[i] = R(CUR[i], 0.62);
  for (y = 2; y < 52; y++) { u = (y - 2) / 49; j = y < 33 ? 1 - Math.pow((y - 2) / 31, 1.7) : 0; o = SWG * (y > 33 ? (y - 33) * 0.13 : Math.sin(u * 4.6) * 0.8); g = G * Math.sin(clamp((y - 3) / 44, 0, 1) * PI) * (15 + 2.6 * Math.sin(t * 3.2 - y * 0.2)); m = Math.max(3, Math.round(7 + 10 * j + (y > 35 ? Math.min(3.4, (y - 35) * 0.36) : 0) + g + o)); for (i = 0; i < m; i++) { c = Math.floor(i / m * 11 + 0.35 * Math.sin(y * 0.16 + t * (0.5 + G * 2.4))); px(x0 - i, y, CC[[0, 1, 2, 1, 3, 5, 0, 4, 2, 1, 5, 0][clamp(c, 0, 11)]]); } if (RIA > 0.1) px(x0 + 1 - m, y, RIM, RIA * 0.7); }
  if (G < 0.4) { rect(101, 33, 8, 2, R('#f8d890', 0.7)); hl(101, 35, 8, R('#b88c50', 0.6)); } else rect(105, 33, 4, 3, R('#f8d890', 0.7));
  /* tassel of the tie */ o = Math.round(SWG * 1.8 - G * 3); line(102, 36, 102 - o * 0.6, 39, R('#f8d890', 0.7)); rect(101 - o, 40, 3, 4, R('#f0b060', 0.7)); hl(101 - o, 40, 3, R('#fff0b8', 0.7));
  /* left curtain: a narrow fold */ for (y = 2; y < 52; y++) { u = (y - 2) / 49; g = G * Math.sin(clamp(u * 1.1, 0, 1) * PI * 0.62) * 6; o = SWG * u * 2.4; m = Math.max(3, Math.round(5 + 2.2 * u + o + g)); for (i = 0; i < m; i++) px(1 + i, y, CC[[5, 0, 1, 2, 1, 3, 0][Math.floor(i / m * 7)]]); if (RIA > 0.1 && N > U) px(m, y, RIM, RIA * 0.4); }
  hl(0, 1, 110, R('#f8d890', 0.5)); hl(0, 2, 110, R('#b88c50', 0.4)); px(110, 1, R('#fff0b8', 0.6)); px(110, 2, R('#f8d890', 0.6));
}
/* tea in a silver holder; its surface keeps level while the train leans */
function tea(L) {
  var X = 62, Y = 42, i, j, x, e, sl = C('#e4e8f4'), s0 = R('#f0f2fc', 0.6), s1 = R('#a8b0cc', 0.5), s2 = R('#7c84a8', 0.4), te = mix(R('#e08038', 0.8), '#ffb050', 0.25 * D * SUN + 0.35 * L), t2 = mix(te, '#8c3c30', 0.3), rk = S.v > 1 ? Math.round(Math.sin(t * 5.1) * 0.5 * (0.3 + w1.storm)) : 0, a;
  hl(X - 3, 58, 19, R('#8c5050', 0.3), 0.5); hl(X - 3, 57, 17, s1); hl(X - 2, 56, 15, s0); hl(X, 57, 11, s2);
  Y += 0; for (j = 0; j < 7; j++) for (i = 0; i < 11; i++) { x = X + i; e = 3 + Math.round((i - 5) * -SWG * 0.24); if (i === 0 || i === 10) { px(x, Y + j, mix(SK[2], '#ffffff', 0.6), 0.75); continue; } if (j >= e) { px(x, Y + j, j === e ? mix(te, '#ffe0a0', 0.55) : i > 6 ? t2 : te, 0.94); } else if (i === 2) px(x, Y + j, '#ffffff', 0.45); }
  /* spoon */ line(X + 6, Y + 5, X + 9 + rk, Y - 3, s1); rect(X + 9 + rk, Y - 4, 2, 2, s0);
  /* holder with pierced band and handle */ for (j = 7; j < 14; j++) for (i = 0; i < 11; i++) px(X + i, Y + j, j === 7 || j === 13 ? s0 : (j === 10 && (i % 3 === 1)) ? te : i < 2 ? s1 : i < 5 ? s0 : i < 8 ? s1 : s2); vl(X + 11, Y + 7, 1, s0); hl(X + 11, Y + 7, 3, s0); vl(X + 14, Y + 8, 4, s1); hl(X + 11, Y + 12, 3, s1); px(X + 13, Y + 11, s1);
  /* steam from the cup leans back in every curve */ a = 0.5 * (0.5 + 0.5 * clamp(U + N + cv + slu + w1.rain + w1.cloudy + w1.fog, 0, 1)) * (1 - 0.6 * w1.windy); for (i = 0; i < 13; i++) { x = X + 5 + Math.sin(i * 0.55 - t * 1.7) * (0.6 + i * 0.12) - SWG * i * 0.3 - CRT * i * 0.7; rect(Math.round(x), Y - 1 - i, 2, 1, '#ffffff', a * (1 - i / 13)); if (i > 4) px(Math.round(x + 2.5 * Math.sin(i * 0.4 + t)), Y - 1 - i, '#ffffff', a * 0.5 * (1 - i / 13)); }
}

/* ---------- which way the ride goes ---------- */
function openSky(v) { var q, x, i, y, n, b = 1e9, r = 14; for (x = 9; x < 14; x += 2) { n = Math.abs(x - 10) * 0.5; for (i = 2; i < 42; i += 2) for (y = 6; y < 28; y += 2) { q = y < 24 ? 2 : 0.5; if (got(L0, x + i - CTR + Math.round(v * 0.06), y)) n += q * 0.3; if (got(L2, x + i - CTR + Math.round(v * 0.36), y)) n += q; if (got(L3, x + i - CTR + Math.round(v), y)) n += q * 1.5; } if (n < b) { b = n; r = x; } } return r; }
function aim(pg, first) {
  var i, d, b = 1e9; if (pg !== 'lightning') { S.hk = 0; return SC[pg].v; }
  if (!S.hk) { S.hk = 1; for (i = 0; i < STOPS.length; i++) { d = wrap(STOPS[i] - S.V, LEN); if (first && d > LEN - 1) d = 0; if (d < b && (first || d > S.v * S.v / 14 + 4)) { b = d; S.stop = STOPS[i]; } } S.left = b; if (first || w1.lightning < 0.08) S.tx = openSky(S.stop); }
  return S.left > 0.02 ? Math.max(0.5, Math.min(42, Math.sqrt(16 * S.left) + 0.6)) : 0;
}
function fresh(pg, hr) {
  var i, s = { w: {}, pr: {}, h: [0, 0, 0], pg: pg, tw: 99, V: OPEN[pg][hr] + 1e-3, T: 1e-9, v: SC[pg].v + 1e-9, left: 1e-9, stop: 0, hk: 0, sg: 1e-9, tx: 10, tn: 1e-9, cl: 1e-9, m: [132.01, 132.01, 132.01, 132.01], rb: 1e-9, sh: 1e-9, rw: 0, rt: 1e-9, fq: 2.5, fa: 1e-9, fn: 0, cs: 1e-9, gw: 1e-9, ps: -9999.01, st: 60.01, pool: 1 + 1e-9, cv: 1e-9, slu: 1e-9, fld: 1e-9, wet: 1e-9, ha: 1e-9, vent: 1e-9 };
  for (i = 0; i < 12; i++) s.w[PN[i]] = s.pr[PN[i]] = PN[i] === pg ? 1 : 0; s.h[hr] = 1; for (i = 0; i < 4; i++) if (CLN[i].replace('2', '') === pg) s.m[i] = CLOUD[CLN[i]].x + 1e-3; if (pg === 'lightning') { s.v = 1e-9; s.sg = 1; } return s;
}
function go(k, to, up, dn, dly, first) { if (first) S[k] = to; else if (S[k] < to) { if (S.tw > dly) S[k] = Math.min(to, S[k] + dt / up); } else S[k] = Math.max(to, S[k] - dt / dn); return S[k]; }
var WETS = { rain: 1, downpour: 1, storm: 1, sleet: 0.6, hail: 0.2 };
function weather(pg, hr, first) {
  var i, n, q, sum = 1e-9; if (S.pg !== pg) { if ((S.pg === 'rain' || S.pg === 'downpour') && S.tw > 6 && (pg === 'clear' || pg === 'partly')) { S.rw = 1; S.rt = 0; } else if (pg !== 'clear' && pg !== 'partly') S.rw = 0; S.pg = pg; S.tw = 0; } S.tw += dt; w1 = S.w; pr = S.pr; q = dt / 10;
  for (i = 0; i < 12; i++) { n = PN[i]; w1[n] = n === pg ? Math.min(1, w1[n] + q) : Math.max(0, w1[n] - q); sum += w1[n]; pr[n] = n === pg ? (S.tw > 3.2 ? Math.min(1, pr[n] + dt / 8) : pr[n]) : Math.max(0, pr[n] - dt / 6); } for (i = 0; i < 12; i++) w1[PN[i]] /= sum;
  for (i = 0; i < 3; i++) S.h[i] = clamp(S.h[i] + (i === hr ? dt : -dt) / 9, 0, 1); q = S.h[0] + S.h[1] + S.h[2]; D = sm(S.h[0] / q); U = sm(S.h[1] / q); N = sm(S.h[2] / q); q = D + U + N; D /= q; U /= q; N /= q;
  cv = go('cv', pg === 'snow' ? 1 : 0, 14, 13, 5, first); slu = go('slu', pg === 'sleet' ? 1 : 0, 12, 12, 5, first); fld = go('fld', pg === 'downpour' ? 1 : 0, 14, 13, 4, first); wet = go('wet', WETS[pg] || 0, 10, 15, 4, first); ha = go('ha', pg === 'hail' ? 1 : 0, 11, 12, 5, first); go('vent', pg === 'windy' ? 1 : 0, 5, 4, 2, first);
  WD = mixw(function (e) { return e.w; }); chop = clamp((WD - 0.3) * 1.4, 0, 1); HZ = mixw(function (e) { return e.z; }); SUN = mixw(function (e) { return e.u; }); MOON = mixw(function (e) { return e.m; });
  SK = [0, 1, 2].map(function (m) { return mixc(function (e) { return [e.s[0][m], e.s[1][m], e.s[2][m]]; }); }); WQ = mixc(function (e) { return e.q; }); AMB = mixc(function (e) { return e.a; }); DAMB = mixc(function (e) { return e.r; }); LMP = 0; for (i = 0; i < 12; i++) { q = SC[PN[i]].l; LMP += w1[PN[i]] * (q[0] * D + q[1] * U + q[2] * N); }
  NLIT = clamp(U * 0.9 + N * 0.9 + D * (w1.storm + w1.rain + w1.downpour + w1.fog + w1.sleet) * 0.75, 0, 1);
  HZC = mix(SK[1], SK[2], 0.55); LC = {}; RC = {}; RIM = N > 0.5 ? C('#d0e0ff') : mix(SK[2], '#fff0b8', 0.4); RIA = Math.max(U * SUN * 0.9, N * MOON * 0.6);
  if (pg === 'storm' || pg === 'lightning') { S.fq -= dt; if (S.fq <= 0) { S.fn++; S.fq = 5.1 + hsh(S.fn * 7) * 2; S.fa = 0.95; } } S.fa = Math.max(0, S.fa - dt); q = S.fa > 0.6 ? (0.95 - S.fa) / 0.35 : S.fa / 0.6; fl = sm(q) * (w1.storm * 0.3); var sf = S.sfr || (S.sfr = STORMF.make({ id: 'sleepertrain', x0: 4, x1: 107, y0: 4, y1: 29, top: 6, base: 22, ground: 28, free: [S.tx, S.tx + 52], light: 1, from: -1, size: 'small', designs: 'AB', haze: 0.35, tint: 0.4 })); if (!sf.on) sf.free = [S.tx, S.tx + 52]; STORMF.step(sf, w1.lightning, t); fl = Math.max(fl, sf.flash); if (fl > 0.02) { SK[2] = mix(SK[2], '#fff8f0', fl * 0.4); SK[1] = mix(SK[1], '#e8e4ff', fl * 0.14); }
  if (w1.lightning > 0.1) RIA = Math.max(RIA, w1.lightning * (0.3 * (U + N) + 0.6 * fl));
  S.rt += dt; q = S.rw && S.rt > 8 && S.rt < 85 && hr === 0; S.rb = clamp(S.rb + (q ? dt / 7 : -dt / 10), 0, 1); q = S.rw && S.rt < 96 && hr === 0; S.sh = clamp(S.sh + (q ? dt / 1.5 : S.rb > 0 ? 0 : -dt / 14), 0, 1);
}
function bump(x, r) { x = rel(r[0]) < 0 && rel(r[1]) > 0 ? -rel(r[0]) : -1; var L = r[1] - r[0]; return x < 0 ? 0 : sm(x / 130) * sm((L - x) / 130); }
function drive(pg, hr, first) {
  var q = aim(pg, first), a, i, v0 = S.V, k; S.v += clamp(q - S.v, -(S.hk ? 14 : 6) * dt, (S.hk ? 12 : 5) * dt); if (S.v < 0.02 && q === 0) S.v = 0; a = S.v * dt; if (S.hk && !first) { a = Math.min(a, S.left); S.left -= a; if (S.left <= 0.02) { a += S.left; S.left = 0; S.v = 0; } }
  S.V = wrap(S.V + a, LEN); S.T += a; if (S.T > 1e6) S.T -= 1e6; V = S.V; S.sg = clamp(S.sg + (S.hk ? dt : -dt) / 1.6, 0, 1);
  KA = Math.max(bump(V, CURVES[0]), bump(V, CURVES[1])); YW = Math.round(20 * KA); OX = CTR + YW;
  for (i = 0; i < 3; i++) { k = PASS[i]; if (v0 < k && V >= k && !S.hk && S.ps < -PLEN) S.ps = X1 + 30; } if (S.ps > -PLEN - 100) S.ps -= (76 + S.v * 0.6) * dt; else S.ps = -9999.01;
  q = clamp(S.v / 22, 0, 1.2); SWG = q * (0.55 * Math.sin(t * 1.55) + 0.25 * Math.sin(t * 2.7 + 1)) * (1 + 1.1 * w1.storm + 0.3 * w1.windy) + 1.3 * KA; RCK = q * Math.sin(t * 2.3); CRT = S.vent * clamp(0.3 + 0.8 * gust(60), 0, 1);
  S.cl += dt * (0.5 + WD * 3); S.cs = wrap(S.cs + 22 * dt, 2048); S.gw = wrap(S.gw + 46 * dt, 256); S.st = wrap(S.st + 100 + 5 * dt, 700) - 100;
  for (i = 0; i < 4; i++) { q = S.m[i]; if (CLN[i].replace('2', '') === pg) { if (q > 131) q = -76.01; S.m[i] = q + clamp(CLOUD[CLN[i]].x - q, -14 * dt, 14 * dt); } else if (q < 131.5) S.m[i] = q + 13 * dt; }
  /* cloud shadow over the train itself: the light on table and bed goes and comes */
  q = NT[63 * 128 + (Math.floor((V + S.cs) / 24) & 127)] > 0.5 ? 0 : 1; S.pool = lerp(1, S.pp = clamp((S.pp === undefined ? 1 : S.pp) + (q ? dt : -dt) / 1.2, 0, 1), w1.partly);
  /* where is it dark: lamps come on by themselves in the tunnel */
  a = OX + rel(TUN[0]) * 2.2; q = OX + rel(TUN[1]) * 2.2; TN = clamp((Math.min(X1, q) - Math.max(X0, a)) / (X1 - X0), 0, 1); S.tn = first ? TN : S.tn + clamp(TN - S.tn, -dt * 1.4, dt * 1.4); q = S.tn; if (q > 0.01) { LMP = Math.max(LMP, lerp(LMP, 0.95, q)); DAMB = mix(DAMB, '#8c88b0', q * (0.85 * D + 0.4 * U)); RIA *= 1 - q; } q = w1.partly * (1 - S.pool) * (0.12 * D + 0.12 * (U + N)); if (q > 0.01) DAMB = scl(DAMB, 1 - q); RC = {};
}
function paint() {
  var f = w1.fog, P0 = tones(0, 0.9), P1 = tones(1, 0.55), P2 = tones(2, 0.22), P3 = tones(3, 0);
  setClip(X0, Y0, X1 - X0 + 1, Y1 - Y0 + 1); if (TN < 1) { sky(); if (S.sfr.on) STORMF.draw(S.sfr, fb, 128, 64, [D, U, N], SK, null, null); blit(L0, 0.06, P0); rainbow(); bank(31, 5, 0.1, 3, 0.55 * f); blit(L1, 0.16, P1); shuttle(); groundTones(); ground(); glints(); bank(35, 6, 0.25, 5, 0.5 * f); blit(L2, 0.36, P2); chimneys(); steamer(); bank(41, 6, 0.6, 7, 0.45 * f); curve(); poles(); blitW(L3, 1, P3); signal(); blit(L4, 1.7, P3); girders(); passing(); steam(Math.max(w1.cloudy, 0.8 * w1.snow)); if (w1.windy > 0.05) petals(w1.windy); falling(); }
  tunnel(); pane(); noClip(); room();
}
W3.add({ id: 'sleepertrain', name: 'Sleeper Train', how: 'An old sleeping compartment with one wide window: cherry wood, brass, teal curtains, a pleated lamp, a turned-down bed and a glass of tea that tilts in every curve, while villages, a girder bridge, a viaduct with the own engine ahead, a tunnel that mirrors the room, a lake with a castle, a halt and other trains go by; drops run backwards over the pane, frost and snow creep in from the frame',
  ev: [{ id: 'meteor', mean: 900, dur: 4, night: true, ok: function (q) { return q.night && q.clear; } }],
  draw: function (c, o) { var pg = o.page || (o.wx === 'clear' ? (o.wind > 20 ? 'windy' : 'clear') : o.wx), e, i; if (!SC[pg]) pg = 'clear'; t = c.t; dt = Math.min(0.1, c.dt || 0); var first = !c.st.jst3, hr = HOUR[o.tod] || 0; if (!L0) build(); if (first) c.st.jst3 = fresh(pg, hr); S = c.st.jst3; weather(pg, hr, first); drive(pg, hr, first); paint();
    if ((e = evOf(c, 'meteor')) && TN < 0.1) { setClip(X0, Y0, 90, 16); for (i = 0; i < 12; i++) px(24 + e.p * 46 - i, 6 + e.p * 9 - i * 0.2, i < 2 ? '#ffffff' : '#b8c8ff', env(e.p, 0.15, 0.6) * (1 - i / 12)); noClip(); } }
});
})(Math);
