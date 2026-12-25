/* Woodblock: flat region maps with automatic indigo keylines, bokashi skies, long-line rain. */
var N = W * H;
/* ---- colour ---- */
function tri3(k, d, u, n) {
  var e = k.el;
  if (e <= -0.3) return C(n).slice(); if (e >= 0.55) return C(d).slice();
  return e < 0.12 ? mix(n, u, (e + 0.3) / 0.42) : mix(u, d, (e - 0.12) / 0.43);
}
/* day / dusk / night ink, greyed by weather; keep = how much of the hue survives (0..1) */
function T(k, d, u, n, keep) {
  var c = tri3(k, d, u, n), a = 0.24 * k.cv + 0.1 * k.rn + 0.12 * k.stm;
  if (a > 0.005) c = mix(c, k.wbG || (k.wbG = mix(tri3(k, '#8c97b0', '#75618a', '#2a3562'), tri3(k, '#5a6888', '#54466e', '#1c2650'), clamp(k.rn * 0.4 + k.stm * 0.6, 0, 1))), Math.min(0.6, a) * (1 - (keep || 0)));
  if (k.fl > 0) c = mix(c, '#dfe6ff', k.fl * 0.22);
  return c;
}
/* a colour for the sky or cloud by kind of overcast: [cloudy, rain, storm, snow], each [day, dusk, night] */
function wxC(k, a) {
  var c = tri3(k, a[0][0], a[0][1], a[0][2]); if (k.rn > 0.01) c = mix(c, tri3(k, a[1][0], a[1][1], a[1][2]), k.rn); if (k.stm > 0.01) c = mix(c, tri3(k, a[2][0], a[2][1], a[2][2]), k.stm); if (k.snw > 0.01) c = mix(c, tri3(k, a[3][0], a[3][1], a[3][2]), k.snw); return c;
}
function inkOf(k) { return T(k, '#2f4c8c', '#3a2a6c', '#0d1740', 0.5); }
/* smooth hand-graded ramp of 64 rows: stops [[y, rgb]...] */
function ramp(stops) {
  var out = [], i = 0, y;
  for (y = 0; y < H; y++) {
    while (i < stops.length - 2 && y >= stops[i + 1][0]) i++;
    var a = stops[i], b = stops[i + 1];
    out.push(mix(a[1], b[1], clamp((y - a[0]) / (b[0] - a[0]), 0, 1)));
  }
  return out;
}
function rowsFill(r, y0, y1) { for (var y = y0; y < y1; y++) { var c = r[y], i = y * W * 3, e = i + W * 3; for (; i < e; i += 3) { fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; } } }
/* sky: three stops plus the dark band brushed along the very top */
var OC = [
  [['#8a95b2', '#6c5a88', '#1d2750'], ['#65749a', '#54456f', '#151e44'], ['#3f4e78', '#382f58', '#0d1434'], ['#a2aec6', '#8a7398', '#2a3664']],
  [['#adb5c8', '#a07f9f', '#2f3b68'], ['#8a96b0', '#7c6586', '#222d58'], ['#62708f', '#584a70', '#18214a'], ['#c6cedd', '#b898ac', '#3c4a7c']],
  [['#d0d2d8', '#d8aca4', '#46527e'], ['#adb6c4', '#a98896', '#333f6c'], ['#8c97aa', '#806c86', '#252f5c'], ['#e2e6ec', '#dcbcb8', '#56659a']]];
function wbSky(k, hy, d, u, n) {
  var c = [0, 1, 2].map(function (i) { var a = tri3(k, d[i], u[i], n[i]); if (k.cv > 0.01) a = mix(a, wxC(k, OC[i]), k.cv); return k.fl > 0 ? mix(a, '#dfe6ff', k.fl * 0.2) : a; });
  var r = ramp([[0, c[0]], [hy * 0.42, c[1]], [hy, c[2]]]); rowsFill(r, 0, Math.min(H, Math.ceil(hy))); return r;
}
/* ---- region maps ---- */
function fp(R, p, id, only) {
  var y, i, j, n = p.length, xs, a, b, x, y0 = 1e9, y1 = -1e9;
  for (i = 0; i < n; i++) { y0 = Math.min(y0, p[i][1]); y1 = Math.max(y1, p[i][1]); }
  for (y = Math.max(0, Math.floor(y0)); y < Math.min(H, Math.ceil(y1)); y++) {
    xs = [];
    for (i = 0, j = n - 1; i < n; j = i++) { a = p[i]; b = p[j]; if ((a[1] > y + 0.5) !== (b[1] > y + 0.5)) xs.push(a[0] + (y + 0.5 - a[1]) * (b[0] - a[0]) / (b[1] - a[1])); }
    xs.sort(function (m, q) { return m - q; });
    for (i = 0; i + 1 < xs.length; i += 2) for (x = Math.max(0, Math.round(xs[i])), b = Math.min(W, Math.round(xs[i + 1])); x < b; x++) if (only === undefined || R[y * W + x] === only) R[y * W + x] = id;
  }
}
function rd(R, cx, cy, r, id, only, ry) {
  ry = ry || r; var x, y, dy, h, x1, y1 = Math.min(H - 1, Math.ceil(cy + ry)), p;
  for (y = Math.max(0, Math.floor(cy - ry)); y <= y1; y++) {
    dy = (y + 0.5 - cy) / ry; dy = 1 - dy * dy; if (dy < 0) continue; h = r * Math.sqrt(dy);
    x = Math.max(0, Math.ceil(cx - h - 0.5)); x1 = Math.min(W - 1, Math.floor(cx + h - 0.5));
    for (p = y * W + x; x <= x1; x++, p++) if (only === undefined || R[p] === only) R[p] = id;
  }
}
/* fast horizontal span with rgb colour */
function sp(x, y, w, c, a) {
  x = Math.round(x); y = Math.round(y); if (y < 0 || y >= H) return; var e = Math.min(W, x + w), i; if (x < 0) x = 0;
  for (i = (y * W + x) * 3; x < e; x++, i += 3) { fb[i] += (c[0] - fb[i]) * a; fb[i + 1] += (c[1] - fb[i + 1]) * a; fb[i + 2] += (c[2] - fb[i + 2]) * a; }
}
function rset(R, x, y, id, only) { x = Math.floor(x); y = Math.floor(y); if (x >= 0 && y >= 0 && x < W && y < H && (only === undefined || R[y * W + x] === only)) R[y * W + x] = id; }
function rrect(R, x, y, w, h, id, only) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) rset(R, x + i, y + j, id, only); }
/* tapered brush stroke along points */
function stroke(R, p, w0, w1, id, only) {
  var i, j, n, m = p.length - 1;
  for (i = 0; i < m; i++) { n = Math.max(1, Math.ceil(Math.max(Math.abs(p[i + 1][0] - p[i][0]), Math.abs(p[i + 1][1] - p[i][1])))); for (j = 0; j <= n; j++) { var f = j / n, w = lerp(w0, w1, (i + f) / m) / 2; if (w <= 0.75) rset(R, lerp(p[i][0], p[i + 1][0], f), lerp(p[i][1], p[i + 1][1], f), id, only); else rd(R, lerp(p[i][0], p[i + 1][0], f), lerp(p[i][1], p[i + 1][1], f), w, id, only); } }
}
/* Catmull-Rom through the points */
function curve(p, q) {
  q = q || 5; var o = [], i, j, n = p.length;
  for (i = 0; i < n - 1; i++) { var a = p[Math.max(0, i - 1)], b = p[i], c = p[i + 1], d = p[Math.min(n - 1, i + 2)]; for (j = 0; j < q; j++) { var t = j / q, t2 = t * t, t3 = t2 * t; o.push([0, 1].map(function (m) { return 0.5 * (2 * b[m] + (c[m] - a[m]) * t + (2 * a[m] - 5 * b[m] + 4 * c[m] - d[m]) * t2 + (3 * b[m] - a[m] - 3 * c[m] + d[m]) * t3); })); } }
  o.push(p[n - 1]); return o;
}
/* paint regions. cols[id] = rgb or 64 rows of rgb; key[id] = ink drawn where the shape meets a lower id */
function blit(R, cols, key) {
  var x, y, p = 0, id, c, kc, i = 0;
  for (y = 0; y < H; y++) for (x = 0; x < W; x++, p++, i += 3) {
    id = R[p]; if (!id) continue; c = cols[id]; if (!c) continue;
    if (c.length === H) c = c[y];
    kc = key && key[id];
    if (kc && ((x > 0 && R[p - 1] < id) || (x < W - 1 && R[p + 1] < id) || (y > 0 && R[p - W] < id) || (y < H - 1 && R[p + W] < id))) c = kc;
    fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2];
  }
}
/* ---- shared state, weather ---- */
function wst(c, k, mk) {
  var s = c.st.wb, f, tg = { cv: k.cloudy ? 1 : 0, rn: k.rain ? 1 : 0, stm: k.storm ? 1 : 0, snw: k.snow ? 1 : 0 }, q;
  if (!s) { s = c.st.wb = { ra: 0, sx: 0, sn: 0, wa: 0, cx: rR(0, 232), R: new Uint8Array(N), w: { cv: tg.cv, rn: tg.rn, stm: tg.stm, snw: tg.snw } }; if (mk) mk(s, k); }
  f = 1 - Math.exp(-k.dt * 0.7); for (q in tg) { s.w[q] += (tg[q] - s.w[q]) * f; k[q] = s.w[q] < 0.004 ? 0 : s.w[q]; }
  if (k.storm) k.lights = true;
  s.cx += k.dt * (2.6 + k.wf * 9);
  s.ra += k.dt; s.sx += k.dt * k.wf * 22; s.sn += k.dt; s.wa += k.dt * (0.35 + k.wf * 0.9); return s;
}
/* ---- cut clouds: overlapping scallops on a flat foot, inked like the prints ---- */
var CLB = [[3, 74, 19], [11, 92, 22], [29, 62, 17], [47, 84, 20], [61, 98, 18]].map(function (a) {
  var R = new Uint8Array(N), r = rng(a[0]), w = a[1], h = a[2], id = 0, row, i, x, y, d = new Uint8Array(w * h);
  for (row = 0; row < 3; row++) { var n = 2 + row, sp0 = w * (0.19 + row * 0.1); for (i = 0; i < n; i++) { var m = (i + 0.5) / n * 2 - 1, rr = h * (0.4 - row * 0.05) * (0.8 + r() * 0.4); rd(R, w / 2 + m * sp0 + (r() - 0.5) * 3, h * (0.38 + row * 0.19) + Math.abs(m) * h * 0.08, rr * 1.7, ++id, undefined, rr); } }
  rrect(R, 5, h - 4, w - 10, 3, ++id); rrect(R, 1, h - 3, w - 14, 2, id); rrect(R, 14, h - 2, w - 18, 2, id);
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { var v = R[y * W + x], l = x ? R[y * W + x - 1] : 0, u = y ? R[(y - 1) * W + x] : 0, g = x < w - 1 ? R[y * W + x + 1] : 0, b = y < h - 1 ? R[(y + 1) * W + x] : 0; d[y * w + x] = !v ? 0 : (!l || !u || !g || !b) ? 2 : (l < v || u < v) ? 3 : 1; }
  return { w: w, h: h, d: d };
});
function cldDraw(b, x0, y0, body, ink, inn, a) {
  x0 = Math.round(x0); y0 = Math.round(y0); var x, y, v, c, i, cb, ci, xa = Math.max(0, -x0), xb = Math.min(b.w, W - x0), full = a > 0.97;
  for (y = Math.max(0, -y0); y < b.h && y + y0 < H; y++) {
    v = Math.min(63, Math.round(y / b.h * 24)); cb = body[v]; ci = inn[v]; i = ((y + y0) * W + xa + x0) * 3;
    for (x = xa; x < xb; x++, i += 3) { v = b.d[y * b.w + x]; if (!v) continue; c = v === 1 ? cb : v === 2 ? ink : ci; if (full) { fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; } else { fb[i] += (c[0] - fb[i]) * a; fb[i + 1] += (c[1] - fb[i + 1]) * a; fb[i + 2] += (c[2] - fb[i + 2]) * a; } }
  }
}
var CT = [['#eceef2', '#f0c8bc', '#34406e'], ['#b4bdce', '#a58aa0', '#28335e'], ['#8c98b6', '#7a6890', '#2a3566'], ['#f6f8fb', '#f6dcd6', '#4a5a8e']],
  CB = [['#9faac2', '#a07ea2', '#6470a0'], ['#6b7a9c', '#665278', '#46528a'], ['#3e4b74', '#3a3058', '#363f70'], ['#bcc6d8', '#b89cb4', '#7484b8']],
  CI = [['#6474a0', '#6a5088', '#18214a'], ['#4a5a88', '#4a3a68', '#121a40'], ['#2a3764', '#2a2248', '#0a1030'], ['#8494b8', '#8a7098', '#26325e']];
/* overcast: two drifting ranks of cloud, a third low dark one in storms. oy shifts them, a scales opacity */
function wbClouds(k, s, oy, a, ranks) {
  if (k.cv < 0.02) return; oy = oy || 0; a = (a === undefined ? 1 : a) * Math.min(1, k.cv * 1.2);
  var t = wxC(k, CT), b = wxC(k, CB), ink = wxC(k, CI), up = (1 - k.cv) * -18, L, i, n = ranks || 2;
  for (L = 0; L < 3; L++) {
    var al = L < 2 ? a : a * k.stm; if (L >= n && L < 2 || al < 0.03) continue;
    var dk = L === 0 ? 0 : L === 1 ? 0.18 : 0.42, fl = k.fl * (L === 0 ? 0.5 : 0.28), c0 = mix(mix(t, b, dk), '#e8ecff', fl), c1 = mix(mix(b, ink, dk * 0.6), '#d8e0ff', fl * 0.8), body = ramp([[0, c0], [8, c0], [24, c1]]), inn = ramp([[0, mix(c0, ink, 0.24)], [24, mix(c1, ink, 0.24)]]);
    for (i = 0; i < 4; i++) { var cl = CLB[(i * 2 + L * 3) % 5], x = ((i * 58 + L * 29 + hsh(i + L * 7) * 14 + s.cx * (0.55 + L * 0.35)) % 232 + 232) % 232 - 102; cldDraw(cl, x, oy + up + [-7, 3, 9][L] + [0, 6, -4, 8][(i + L) % 4] * (L === 2 ? 1.5 : 1), body, ink, inn, al); }
  }
}
/* rings on water and ticks on ground where drops land; y grows the ring */
function wbRings(k, s, x0, x1, y0, y1, n, col) {
  if (k.rn < 0.1) return; n = Math.round(n * k.rn * (1 + k.stm * 0.5));
  for (var i = 0; i < n; i++) { var u = s.ra * 1.25 + i * 0.618, g = u % 1, id = Math.floor(u), y = y0 + ((i * 0.381 + hsh(id + i * 3)) % 1) * (y1 - y0), m = 2.5 + (y - y0) / (y1 - y0 + 1) * 3.5; ering(x0 + ((i * 0.618 + hsh(id * 1.7 + i)) % 1) * (x1 - x0), y, 0.8 + g * m, 0.4 + g * m * 0.36, col, 0.85 * (1 - g)); }
}
function wbTicks(k, s, x0, x1, y0, y1, n, col) {
  if (k.rn < 0.1) return; n = Math.round(n * k.rn * (1 + k.stm * 0.5));
  for (var i = 0; i < n; i++) { var u = s.ra * 1.9 + i * 0.618, g = u % 1, id = Math.floor(u); if (g > 0.6) continue; var x = Math.round(x0 + ((i * 0.618 + hsh(id * 1.7 + i)) % 1) * (x1 - x0)), y = Math.round(y0 + ((i * 0.381 + hsh(id + i * 3)) % 1) * (y1 - y0)), h = g < 0.3 ? 1 : 2; px(x - h, y - h, col, 0.85); px(x + h, y - h, col, 0.85); if (g < 0.3) px(x, y, col, 0.85); }
}
function hz(k) { return T(k, '#f3ead8', '#f2b49a', '#5f74b4', 0.6); }
/* long parallel cut lines, as in the shower prints */
function wbRain(k, s, y1, n) {
  var i, j, m = Math.round((n || 150 + 40 * k.stm) * Math.min(1, k.rn * 1.1)), sl = 0.16 + k.wf * 0.95, pale = tri3(k, '#fbfdff', '#ffe9e2', '#b4c8f6'), ik = mix(inkOf(k), '#1c2a58', 0.35 * k.dayF), len = Math.round(7 + 3 * k.stm), of = [];
  for (j = 0; j < len; j++) of.push(Math.floor(j * sl + 0.5));
  /* two rigid sheets of lines at their own speeds: pale in front, ink behind */
  for (var L = 0; L < 2; L++) { var mm = Math.round(m * (L ? 0.62 : 0.38)), v = L ? 74 : 60, col = L ? pale : ik, a = L ? 0.82 : 0.62, wd = W + 84 * sl;
    for (i = 0; i < mm; i++) { var u = s.ra * v / 84 + (i * 0.618034) % 1, lp = Math.floor(u), y = Math.floor((u - lp) * 84) - 12, x = Math.floor(((i + 0.5 * L + lp * 0.37) / mm % 1) * wd - 78 * sl + (y + 12) * sl), ye = y1 - ((i * 7) % 12);
      for (j = Math.max(0, -y); j < len && y + j < ye && y + j < H; j++) { var X = x + of[j]; if (X < 0 || X >= W) continue; var q = ((y + j) * W + X) * 3; fb[q] += (col[0] - fb[q]) * a; fb[q + 1] += (col[1] - fb[q + 1]) * a; fb[q + 2] += (col[2] - fb[q + 2]) * a; } } }
}
function wbSnow(k, s, n) {
  var i, m = Math.round((n || 84) * k.snw), c = tri3(k, '#ffffff', '#fff0ea', '#d4defc');
  for (i = 0; i < m; i++) {
    var v = 6 + (i % 7), y = (s.sn * v + ((i * 0.7549) % 1) * 70) % 70 - 3, x = (((i * 0.618034) % 1 * 134 + s.sx * (0.6 + (i % 5) * 0.12) + Math.sin(s.sn * 0.8 + i) * 2) % 134 + 134) % 134 - 3;
    if (i % 5 < 2) rect(x, y, 2, 2, c, 0.95); else px(x, y, c, 0.95);
  }
}
/* flat mist bars with round ends (suyari-gasumi) */
function wbMist(k, s, y, x0, w, h, a) {
  a = clamp((a === undefined ? 1 : a) * (k.haze * 1.3 + 0.1 * k.cv + 0.12 * k.rn), 0, 0.85); if (a < 0.03) return;
  var c = hz(k), x = ((x0 + s.ra * (0.5 + k.wf * 2)) % (W + w) + W + w) % (W + w) - w, j;
  for (j = 0; j < h; j++) { var e = j === 0 || j === h - 1 ? 2 : 0; sp(x + e, y + j, w - 2 * e, c, a); }
}
function wbWeather(k, s, y1, n) { if (k.rn > 0.05) wbRain(k, s, y1 || H, n); if (k.snw > 0.05) wbSnow(k, s, n); }
function wbDisc(cx, cy, r, col, a) { col = C(col); a = a === undefined ? 1 : Math.min(1, a); for (var y = -Math.ceil(r); y <= r; y++) { var h = r * r - (y + 0.5) * (y + 0.5); if (h <= 0) continue; h = Math.floor(Math.sqrt(h) + 0.5); sp(cx - h, cy + y, h * 2, col, a); } }
/* additive lantern glow */
var GLW = {};
function glow(cx, cy, r, col, a) {
  var x, y, d, i, g = GLW[r], n = 2 * r + 1, c0, c1, c2;
  if (!g) { g = GLW[r] = new Float32Array(n * n); for (y = -r; y <= r; y++) for (x = -r; x <= r; x++) g[(y + r) * n + x + r] = Math.max(0, 1 - Math.sqrt(x * x + y * y) / r); }
  col = C(col); c0 = col[0] * a; c1 = col[1] * a; c2 = col[2] * a;
  for (y = Math.max(0, cy - r); y <= Math.min(H - 1, cy + r); y++) for (x = Math.max(0, cx - r); x <= Math.min(W - 1, cx + r); x++) { d = g[(y - cy + r) * n + x - cx + r]; if (!d) continue; i = (y * W + x) * 3; fb[i] = Math.min(255, fb[i] + c0 * d); fb[i + 1] = Math.min(255, fb[i + 1] + c1 * d); fb[i + 2] = Math.min(255, fb[i + 2] + c2 * d); }
}
function wbStars(k, a, b, n, seed) { if (k.cv < 0.6) wStars({ el: k.el, t: k.t }, a, b, n, seed, 1 - k.cv / 0.6); }
function clr0(R) { R.fill(0); return R; }
var snowC = function (k) { return T(k, '#f8fbff', '#ffd8cc', '#a4b6ea', 0.8); };

/* ================= 1 Great Swell ================= */
/* One wave as key shapes: 8 points over the back and crest to the lip tip, then 9 down the face into the trough.
   Each row is [phase, foam, claw length, points]; coordinates are eased through all of them with a cyclic monotone cubic. */
var GSK = [
  [0, 0, 0, [134, 47, 126, 45.5, 118, 45, 110, 46, 103, 47.5, 97, 49, 91, 50.5, 86, 51.5, 82, 52, 77, 53, 72, 54, 66, 55, 58, 56.5, 48, 58, 32, 60, 10, 66]],
  [0.15, 0.1, 0, [134, 36, 127, 32, 119, 29, 111, 29, 104, 31.5, 98, 35.5, 93, 40, 89, 43.5, 86, 46, 82, 48.5, 78, 50.5, 73, 52.5, 66, 54.5, 56, 57, 36, 60, 10, 66]],
  [0.29, 0.6, 0.25, [134, 33, 124, 25, 114, 18, 105, 14, 97, 13, 90, 15, 84, 19, 80, 24, 82, 27, 83.5, 31, 84, 36, 82, 42, 76, 48, 64, 54, 40, 59, 10, 66]],
  [0.385, 0.95, 0.8, [134, 33, 123, 23, 111, 14, 100, 8.5, 88, 7, 78, 10, 70, 16, 65, 22.5, 72, 22, 78, 25, 82, 31, 82, 39, 76, 48, 62, 55, 38, 59.5, 10, 66]],
  [0.47, 1, 1, [134, 34, 122, 23, 109, 13, 97, 7, 84, 5, 72, 8, 61, 16, 54, 27, 63, 23, 72, 24, 79, 31, 80, 41, 73, 50, 60, 56, 38, 60, 10, 66]],
  [0.56, 1, 1, [134, 35, 122, 24, 109, 14.5, 96, 8.5, 83, 7, 70, 10.5, 59, 19, 52, 30.5, 61, 26, 71, 26, 78, 32, 79, 41, 73, 50, 59, 56, 37, 60, 10, 66]],
  [0.65, 1, 0.8, [134, 39, 122, 30, 109, 21.5, 96, 15.5, 82, 14.5, 68, 19, 55, 30, 47, 44, 55, 38, 64, 34, 72, 35, 76, 41, 71, 49, 58, 55, 36, 59, 10, 66]],
  [0.71, 1.25, 0, [134, 45, 122, 40, 109, 34, 95, 30, 80, 30, 64, 35, 48, 43, 36, 52, 44, 51, 52, 50.5, 60, 50.5, 64, 51.5, 60, 53, 50, 55.5, 32, 58, 10, 66]],
  [0.82, 0.75, 0, [134, 50, 122, 48.5, 109, 47, 95, 46, 78, 46.5, 60, 48.5, 42, 51, 24, 53.5, 28, 54, 33, 54.5, 38, 55, 42, 55.5, 40, 56.5, 34, 58, 22, 60, 6, 66]]
].map(function (r) { return [r[0], [r[1], r[2]].concat(r[3])]; });
var GSM = (function () {
  var n = GSK.length, m = GSK[0][1].length, M = [], i, j;
  for (i = 0; i < n; i++) {
    var a = GSK[(i + n - 1) % n], b = GSK[i], d = GSK[(i + 1) % n], h0 = (b[0] - a[0] + 1) % 1, h1 = (d[0] - b[0] + 1) % 1; M.push([]);
    for (j = 0; j < m; j++) { var s0 = (b[1][j] - a[1][j]) / h0, s1 = (d[1][j] - b[1][j]) / h1; M[i].push(s0 * s1 <= 0 ? 0 : 3 * (h0 + h1) / ((2 * h1 + h0) / s0 + (h1 + 2 * h0) / s1)); }
  }
  return M;
})();
function gsPose(p) {
  var n = GSK.length, i = n - 1, j, o = []; while (i > 0 && p < GSK[i][0]) i--;
  var a = GSK[i], b = GSK[(i + 1) % n], h = (b[0] - a[0] + 1) % 1, t = (p - a[0]) / h, t2 = t * t, t3 = t2 * t;
  for (j = 0; j < a[1].length; j++) o.push((2 * t3 - 3 * t2 + 1) * a[1][j] + (t3 - 2 * t2 + t) * h * GSM[i][j] + (3 * t2 - 2 * t3) * b[1][j] + (t3 - t2) * h * GSM[(i + 1) % n][j]);
  return o;
}
/* top of the water in column x, from the region map */
function gsTop(R, x) { x = clamp(Math.round(x), 0, W - 1); for (var y = 30; y < H; y++) { var id = R[y * W + x]; if (id === 4 || id === 5 || id === 6 || id === 8 || id === 9) return y; } return 52; }
W3.add({ id: 'greatswell', name: 'Great Swell', how: 'A swell gathers, rears into a clawed crest, curls, plunges and drains away before the next one builds; wind and storms raise bigger, quicker waves, rain cuts long lines across them',
  ev: [
    { id: 'skiff', mean: 600, dur: 26, night: true, ok: function (q) { return !q.storm; }, draw: function (e, q, c) {
      /* rows in from the left, rides the wash, backs away again */
      var S = c.st.wb, x = Math.round(-24 + 43 * Math.sin(e.p * PI)), i, h = q.night ? '#8a7aa8' : '#f0c890'; if (!S || !S.R) return;
      function lv(a, b) { var v = 0, n = 0; for (var u = a; u <= b; u += 2) { v += gsTop(S.R, Math.max(1, u)); n++; } return v / n; }
      var l = lv(x + 1, x + 9), r = lv(x + 12, x + 20), g = 1 - Math.exp(-q.dt * 3);
      e.y = e.y === undefined ? (l + r) / 2 : e.y + ((l + r) / 2 - e.y) * g; e.tl = e.tl === undefined ? 0 : e.tl + (clamp((r - l) * 0.5, -2, 2) - e.tl) * g;
      function Y(u) { return Math.round(e.y - 3 + e.tl * (u - 11) / 10); }
      for (i = 0; i < 22; i++) { var y = Y(i), end = i < 3 ? 1 : i > 18 ? 2 : 0; er(x + i, y + 2 - end, 1, 2, h); if (i > 2 && i < 19) ep(x + i, y + 4, '#2a3a78'); }
      for (i = 0; i < 4; i++) { var u = 5 + i * 3; er(x + u, Y(u), 2, 2, q.night ? '#4a62b0' : '#3a62a8'); ep(x + u, Y(u) - 1, '#f8dcc0'); }
      if (q.lights) { ehalo(x + 20, Y(20) - 2, 4, '#ffb050', 0.6); er(x + 20, Y(20) - 2, 1, 2, '#ffe0a0'); } } },
    { id: 'gulls', mean: 900, dur: 14, ok: function (q) { return !q.storm && !q.night; }, draw: function (e) { for (var i = 0; i < 4; i++) ebird(Math.round(-6 + e.p * 70 - i * 6), Math.round(30 - e.p * 8 + (i % 2) * 4), Math.floor(e.tt * 2 + i * 0.6) % 2, '#ffffff', env(e.p, 0.1, 0.85)); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), s = wst(c, k, function (s) { s.p = 0.17; s.fl = 0; s.av = 1; s.tv = 1; s.dv = 0; s.A = 0; s.D = 0; }), i, j, R = s.R, wf = k.wf;
    /* phase, and the character of this wave: the next one's is picked while the sea is low */
    var T0 = clamp((17.4 - wf * 3.6) * s.tv, 14, 18), p0 = s.p; s.p += k.dt / T0;
    if (p0 < 0.84 && s.p >= 0.84) { s.av = rR(0.92, 1.05); s.tv = rR(0.95, 1.05); s.dv = rR(-4, 4); }
    if (s.p >= 1) s.p -= 1;
    var At = (0.82 + 0.34 * wf - (k.storm ? 0 : 0.02)) * s.av, e1 = 1 - Math.exp(-k.dt * 0.45); if (At > 0.99) At = 0.99;
    if (!s.A) s.A = At; s.A += (At - s.A) * e1; s.D += (s.dv - s.D) * e1; s.fl += k.dt * (0.1 + wf * 0.12);
    var p = s.p, ph = p * TAU, fall = p > 0.55 && p < 0.86, redo = fall || !((s.n = (s.n || 0) + 1) % 2) || !s.P;
    wbSky(k, 51, ['#e4c69c', '#f7e6c6', '#a9bccb'], ['#5a3f92', '#e2566a', '#ffb878'], ['#131d56', '#22398a', '#5472b8']);
    wbStars(k, 0, 34, 26, 5);
    if (k.nightF > 0.1 && k.cv < 0.6) wbDisc(17, 28, 5.2, '#f4ecd0', k.nightF * (1 - k.cv / 0.6));
    wbClouds(k, s, -3);
    wbMist(k, s, 34, 10, 60, 4); wbMist(k, s, 41, 80, 80, 3);
    if (redo) {
      clr0(R);
      var P = gsPose(p), F = P[0], K = P[1], pt = [], sw = Math.sin(ph * 2) * 0.6;
      for (i = 2; i < P.length; i += 2) pt.push([P[i] + s.D * clamp((134 - P[i]) / 60, 0, 1) * clamp((60 - P[i + 1]) / 20, 0, 1), 57 + (P[i + 1] - 57) * (P[i + 1] < 57 ? s.A : 1)]);
      /* the far peak */
      fp(R, [[34, 31], [38, 31], [43, 37], [51, 44], [60, 49], [12, 49], [21, 44], [29, 37]], 1);
      fp(R, [[34, 31], [38, 31], [43, 37], [46 + k.sa * 3, 40 + k.sa * 2], [41, 39], [39, 42 + k.sa * 3], [36, 39], [33, 42 + k.sa * 3], [31, 38], [26 - k.sa * 3, 40 + k.sa * 2], [29, 37]], 2);
      /* distant sea */
      var sea = []; for (i = 0; i <= 16; i++) sea.push([i * 8, 48 + Math.sin(i * 0.9 + ph * 3) * 0.8]); sea.push([128, 64], [0, 64]); fp(R, sea, 3);
      /* the wave */
      var out = curve(pt.slice(0, 8), 5), inn = curve(pt.slice(7), 5), m = out.length, cr = out[17];
      fp(R, out.concat(inn, [[134, 66]]), 4);
      /* bands of water drawn up the face */
      for (j = -1; j < 5; j++) {
        var u = Math.max(0.05, (j + s.fl % 1) / 5), u2 = (j + s.fl % 1) / 5 + 0.085, A = [], B = []; if (u2 < 0.07) continue;
        for (i = 0; i <= 14; i++) {
          var f = i / 14, a0 = inn[Math.min(inn.length - 1, Math.round(8 + f * (inn.length - 9)))], a1 = [lerp(cr[0], 150, Math.pow(f, 0.8)), lerp(cr[1] + 3, 70, f)];
          A.push([lerp(a0[0], a1[0], u), lerp(a0[1], a1[1], u)]); B.push([lerp(a0[0], a1[0], u2), lerp(a0[1], a1[1], u2)]);
        }
        fp(R, A.concat(B.reverse()), ((j + Math.floor(s.fl)) % 2) ? 5 : 6, 4);
      }
      /* foam cap: lobes along the crest, breaking into patches as it drains */
      for (i = 11; i < m; i++) {
        var g = (i - 8) / (m - 8), gap = p > 0.7 ? smooth01(p, 0.72, 0.98) * (2 + hsh(i * 3.1) * 5) : 0, rr = (2 + 1.5 * Math.sin(g * PI) + (i % 6 === 3 ? 1.5 : 0)) * F - gap;
        if ((i % 2 || p > 0.6) && rr > 0.7) rd(R, out[i][0] + 0.5, out[i][1] + Math.min(rr, 2.2), rr, 7, undefined, Math.max(0.8, rr * (p > 0.7 ? 0.8 : 1)));
      }
      /* hooked claws under the lip */
      if (K > 0.12) for (i = 0; i < 5; i++) {
        var b0 = out[13 + i * 3], bx = b0[0], by = b0[1] + 4.5 * F, fx = Math.sin(ph * 3 - i * 0.55), L = (i % 2 ? 9.5 : 6.5) * K;
        stroke(R, [[bx + 1.5, by - 2], [bx + 1, by + L * 0.5], [bx - 2 - fx, by + L]], 1.6 + 3 * K, 1.2 + 1.2 * K, 7);
      }
      /* the lip itself ends in a splayed hand of claws, with no holes left behind it */
      if (K > 0.12) {
        var tp = out[m - 1], tb0 = out[m - 5], dx = tp[0] - tb0[0], dy = tp[1] - tb0[1], dl = Math.sqrt(dx * dx + dy * dy) || 1, an = Math.atan2(dy, dx), n7, y7;
        for (i = 0; i < 4; i++) { var o7 = out[m - 1 - i * 4], aa = an - 0.42 - i * 0.2 + Math.sin(ph * 3 + i) * 0.08, l7 = (i ? 7.5 : 5) * K + 1; stroke(R, [[o7[0] + 1, o7[1] + 1.5], [o7[0] + Math.cos(aa) * l7 * 0.6 + 0.6, o7[1] + 2 + Math.sin(aa) * l7 * 0.6], [o7[0] + Math.cos(aa + 0.35) * l7, o7[1] + 2.5 + Math.sin(aa + 0.35) * l7]], 1.6 + 2.6 * K, 1.4 + 0.8 * K, 7); }
        for (var xh = Math.max(1, Math.floor(tp[0]) - 6); xh < tp[0] + 22; xh++) for (y7 = -1, n7 = 1; n7 < H - 1; n7++) if (R[n7 * W + xh] === 7) { if (y7 >= 0 && n7 - y7 > 1 && n7 - y7 < 6) for (i = y7 + 1; i < n7; i++) R[i * W + xh] = 7; y7 = n7; }
      }
      /* near swell: sinks as the wave draws water in, heaves as the wash passes */
      var w = 3.4 * Math.sin((p - 0.62) * TAU) * (0.8 + wf * 0.6), w2 = 2.4 * Math.sin((p - 0.74) * TAU);
      var ns = curve([[-6, 53 - w2], [6, 51.5 - w2], [17, 52 - w], [30, 55 - w], [46, 58.5 - w * 0.7], [66, 60 - w * 0.3 + sw], [92, 59 + sw], [112, 58 - sw], [134, 59 - sw]], 5);
      fp(R, ns.concat([[134, 66], [-6, 66]]), 8);
      for (i = 1; i < 16; i++) { rr = 1.5 + (i % 3) * 0.5 + 0.5 * Math.sin(ph + i * 0.9); rd(R, ns[i][0], ns[i][1] + 1, rr, 9); }
      /* burst where the lip lands: a crown of lobes, then sheets running out and sliding back */
      var ts = (p - 0.665) * T0, hx = 45 + s.D * 0.7;
      if (ts > 0 && ts < 3) for (i = 0; i < 9; i++) {
        var q = clamp((ts - hsh(i * 2.7) * 0.35) / (1.5 + hsh(i * 5) * 0.8), 0, 1); if (q <= 0 || q >= 1) continue;
        rr = (2.6 + hsh(i * 7) * 2.6) * Math.sin(Math.pow(q, 0.6) * PI) * (0.8 + s.A * 0.3); if (rr > 2.7) rd(R, hx + (i - 4) * (3 + q * 3.4), 52 - (9 + hsh(i * 3) * 11) * s.A * 4 * q * (1 - q) * (1 - Math.abs(i - 4) * 0.13), rr, 7);
      }
      var lf = (p < 0.12 ? p + 1 : p) - 0.7;
      if (lf > 0 && lf < 0.42) for (i = 0; i < 8; i++) {
        var z = lf / 0.42, go = Math.sin(Math.min(1, z * 1.7) * PI / 2) - smooth01(z, 0.55, 1) * 0.45, xx = hx + 6 + (i - 5.2) * 13 * go + 4 * hsh(i), rx = (5 + hsh(i * 3) * 6) * smooth01(z, 0, 0.18) * (1 - smooth01(z, 0.35 + hsh(i * 9) * 0.3, 1));
        if (rx > 1) rd(R, xx, Math.max(gsTop(R, xx) + 1.5, 53 + (i % 4) * 2.4), rx, 10, undefined, 0.6 + rx * 0.11);
      }
      s.P = [out[m - 1][0], out[m - 1][1], F, K];
    }
    var ik = inkOf(k), foam = T(k, '#fbf7ea', '#ffe4d2', '#b9c9f2', 0.7);
    blit(R, [0, T(k, '#5f7fae', '#6a4a8c', '#2a3f8a'), foam, T(k, '#7fb0c6', '#b0709a', '#2c4c94'), T(k, '#2e63ae', '#4b3f9c', '#1a3280', 0.4), T(k, '#8cc0dc', '#a878b8', '#3f68bc', 0.4), T(k, '#5591cc', '#7a58ac', '#2a4ea2', 0.4), foam, T(k, '#3a72b4', '#583f92', '#182c72', 0.4), foam, mix(foam, T(k, '#7fb8dc', '#c07ab0', '#4f74c4', 0.4), 0.35)],
      [0, 0, 0, 0, ik, 0, 0, ik, 0, 0, 0]);
    /* drops shed by the lip while it hangs */
    if (s.P[3] > 0.3) for (i = 0; i < 9; i++) { var d = (s.fl * 1.7 + i / 9 + hsh(i) * 0.1) % 1, al = clamp((s.P[3] - 0.3) * 2.5, 0, 1) * (1 - d * 0.7), sx = s.P[0] + 8 - hsh(i * 3) * 8 - d * (10 + hsh(i * 5) * 12), sy = s.P[1] - 8 + hsh(i * 9) * 8 + d * d * 24; if (i % 3) px(sx, sy, foam, al); else rect(sx, sy, 2, 2, foam, al); }
    /* flung foam from the burst, ballistic */
    var tb = (p - 0.67) * T0;
    if (tb > 0 && tb < 3.4) for (i = 0; i < 26; i++) {
      var ta = tb - hsh(i * 1.7) * 0.6; if (ta <= 0) continue; var vx = (hsh(i * 4.1) - 0.58) * 34, vy = (17 + hsh(i * 6.3) * 17) * Math.sqrt(s.A), yy = 50 - vy * ta + 15 * ta * ta; if (yy > 54) continue;
      var X = 45 + s.D * 0.7 + (hsh(i) - 0.5) * 16 + vx * ta; if (i % 3 === 0) wbDisc(Math.round(X), Math.round(yy), 2, foam, 0.95); else if (i % 3 === 1) rect(X, yy, 2, 2, foam, 0.9); else px(X, yy, foam, 0.9);
    }
    wbRings(k, s, 0, 70, 51, 62, 12, foam);
    wbWeather(k, s);
  } });

/* ================= 2 Bridge Shower ================= */
function brY(x) { return 53 - 0.2 * x - 10 * Math.sin(PI * clamp(x, -10, 150) / 145); }
var UMB = ['...uuu...', '.uuuuuuu.', 'uuuuuuuuu', 'u.u.h.u.u', '....h....', '...bbb...', '...bbb...', '...bbb...', '...l.l...'];
var UMB2 = ['...uuu...', '.uuuuuuu.', 'uuuuuuuuu', 'u.u.h.u.u', '....h....', '...bbb...', '...bbb...', '...bbb...', '....ll...'];
W3.add({ id: 'bridgeshower', name: 'Bridge Shower', how: 'Parasols stroll over the arched bridge while a covered boat slides beneath; rain brings out dark umbrellas and slanting cut lines, storms clear the deck, lanterns hang on the posts when lights are on',
  ev: [
    { id: 'raft', mean: 700, dur: 30, night: true, ok: function (q) { return !q.storm; }, draw: function (e, q) {
      var x = Math.round(100 - e.p * 72), y = 51, a = env(e.p, 0.08, 0.9), w = q.night ? '#7a6a9a' : '#f0c48a', i;
      er(x, y + 3, 20, 2, w, a); er(x + 1, y + 5, 18, 1, '#24407c', a); for (i = 2; i < 19; i += 4) ep(x + i, y + 3, '#8a5a6a', a);
      er(x + 14, y - 2, 3, 5, '#d8583c', a); ep(x + 15, y - 3, '#f8dcc0', a); er(x + 13, y - 4, 5, 1, '#f3d79a', a); eline(x + 18, y - 6, x + 20, y + 5, '#f3d79a', a);
      if (q.lights) { ehalo(x + 3, y + 1, 4, '#ffb050', 0.6 * a); er(x + 3, y, 2, 2, '#ffe0a0', a); } } },
    { id: 'swallows', mean: 900, dur: 9, ok: function (q) { return q.day && !q.storm; }, draw: function (e) { for (var i = 0; i < 3; i++) { var p = e.p - i * 0.05; ebird(Math.round(94 - p * 90), Math.round(23 + Math.sin(p * 9) * 4 - i * 2), Math.floor(e.tt * 2.5 + i * 0.5) % 2, '#2f4c8c', env(e.p, 0.1, 0.85)); } } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), s = wst(c, k, function (s) {
      s.fg = [[14, 1], [47, -1], [80, 1], [108, -1], [125, 1]].map(function (a, i) { return { x: a[0], d: a[1], v: 2.6 + hsh(i) * 1.4, c: i % 3 }; });
      var M = s.M = new Uint8Array(N), x, y;
      for (x = 0; x < W; x++) {
        var b = 25 + x * 0.09, h = 3 + 1.8 * Math.sin(x * 0.21) + 1.4 * Math.sin(x * 0.37 + 1) + (x > 84 ? 1 : 0);
        for (y = Math.round(b - h); y < b + 4; y++) rset(M, x, y, 1);
        for (y = Math.round(b + 3); y < b + 5; y++) rset(M, x, y, 2);
      }
      var B = s.B = new Uint8Array(N);
      [18, 46, 74, 102].forEach(function (p, i) { var yy = brY(p); rrect(B, p - 4, yy + 3, 3, 64, 1); rrect(B, p + 4, yy + 2, 3, 64, 2); rrect(B, p - 6, yy + 11, 15, 2, 2); });
      for (x = 0; x < W; x++) { y = Math.round(brY(x)); rrect(B, x, y, 1, 4, 4); rrect(B, x, y + 4, 1, 2, 3); }
      var F = s.F = new Uint8Array(N); for (x = 0; x < W; x++) { y = Math.round(brY(x)); rset(F, x, y - 4, 1); if (x % 9 === 4 || x % 9 === 5) rrect(F, x, y - 5, 1, 6, 1); rset(F, x, y - 1, 1); }
    }), i, x, y, hy = 27;
    wbSky(k, 40, ['#5f93c4', '#b9d8e2', '#f8e6cc'], ['#54408c', '#c85a80', '#ffb482'], ['#0f184c', '#1e3076', '#3e58a2']);
    wbStars(k, 0, 22, 18, 9); wbClouds(k, s, -6);
    /* river with graded bands sliding downstream */
    var w0 = T(k, '#a8d0d8', '#e69a90', '#3a5ca8'), w1 = T(k, '#4a88bc', '#7a4c94', '#1f3c88'), w2 = T(k, '#2c5fa4', '#46347e', '#13246a');
    var rv = ramp([[26, w0], [44, w1], [63, w2]]), hi = T(k, '#bfe0e4', '#f4b09c', '#4c70bc');
    for (x = 0; x < W; x++) for (y = Math.round(28 + x * 0.09); y < H; y++) { var ii = (y * W + x) * 3, cc = rv[y]; fb[ii] = cc[0]; fb[ii + 1] = cc[1]; fb[ii + 2] = cc[2]; }
    for (i = 0; i < 15; i++) { y = 36 + ((i * 11) % 27); var l = 10 + hsh(i * 3) * 16, xx = ((hsh(i) * 160 - s.wa * (4 + y * 0.09)) % 160 + 160) % 160 - 26; sp(xx, y, Math.round(l), hi, 0.5); }
    blit(s.M, [0, T(k, '#6fa79c', '#7a5488', '#2b4a82'), T(k, '#4b8490', '#5a3f7c', '#1c3468')]);
    if (k.lights) [[70, 30], [92, 32], [112, 34], [30, 28]].forEach(function (p) { px(p[0], p[1], '#ffcf80'); px(p[0] + 1, p[1], '#ffcf80'); glow(p[0], p[1], 2, '#ff9a40', 0.3); });
    wbMist(k, s, 31, 20, 70, 3); wbMist(k, s, 36, 100, 90, 3);
    var ik = inkOf(k);
    /* covered pleasure boat slipping between the piers */
    if (s.bx === undefined) { s.bx = k.storm ? 151 : 58; s.fg.forEach(function (f) { f.hid = k.storm; }); }
    s.bx += k.dt * 5.2; if (s.bx > 150) s.bx = k.storm ? 150 : -34 - 20 * hsh(s.ra);
    if (s.bx < 146) { var bx = Math.round(s.bx), by = 47 + (Math.sin(s.wa * 1.8) > 0 ? 1 : 0), hu = T(k, '#a8505c', '#8c3858', '#5a4488', 0.4), rf = k.sa > 0.3 ? snowC(k) : T(k, '#f8dca4', '#ffc088', '#9a92c8', 0.4), wk1 = T(k, '#e8f6f0', '#ffd8c4', '#7c9ae0');
      sp(bx - 9, by + 6, 40, wk1, 0.35); sp(bx - 16, by + 8, 22, wk1, 0.5); rect(bx, by + 3, 27, 2, hu); rect(bx + 2, by + 5, 23, 1, ik); rect(bx - 2, by + 2, 3, 2, hu); rect(bx + 26, by + 1, 3, 3, hu);
      rect(bx + 6, by - 2, 15, 5, T(k, '#fdf2dc', '#ffd8b8', '#6a6cb0', 0.4)); rect(bx + 4, by - 4, 19, 2, rf); hl(bx + 4, by - 2, 19, ik); for (i = 0; i < 4; i++) rect(bx + 7 + i * 4, by, 2, 3, k.lights ? '#ffd890' : T(k, '#5f86b8', '#6a4c90', '#3a4c98')); if (k.lights) glow(bx + 13, by + 1, 9, '#ff9a40', 0.3);
      rect(bx + 1, by - 3, 2, 6, T(k, '#2f5a9c', '#4a3484', '#34509c')); px(bx + 1, by - 4, '#f8dcc0'); line(bx - 1, by - 7, bx - 4, by + 7, rf); }
    var wd = T(k, '#f2bd7c', '#f08a5e', '#7e6aa8', 0.4), wd2 = T(k, '#b8705c', '#8c4264', '#3a3476', 0.3);
    blit(s.B, [0, T(k, '#c98668', '#a04e68', '#4a4288'), wd2, wd2, k.sa > 0.3 ? mix(wd, snowC(k), 0.6) : wd], [0, 0, 0, 0, 0]);
    for (x = 0; x < W; x++) px(x, Math.round(brY(x)) + 6, ik, 0.8);
    /* the crossing */
    var par = 1 - k.rn, cu = [T(k, '#e8492e', '#f2503c', '#d0506a', 0.8), mix(T(k, '#e8c070', '#e8a868', '#a8a0d0', 0.7), T(k, '#fff0cc', '#ffe0b0', '#d4cdee', 0.7), par), mix(T(k, '#2f5aa4', '#4a4ca8', '#4a78d0', 0.7), T(k, '#f58ea0', '#ff8c94', '#b480d0', 0.7), par)], spk = [T(k, '#ffd8b0', '#ffc8a0', '#f0a0b0', 0.7), T(k, '#e8604a', '#e85a54', '#b06090', 0.7), T(k, '#fff4ec', '#ffe4d8', '#e4d0f4', 0.7)], bd = [T(k, '#2f5a9c', '#4a3484', '#34509c'), T(k, '#d2604a', '#b8405a', '#8a4a80'), T(k, '#f4dcb4', '#ffc49a', '#9a94c8')];
    for (i = 0; i < s.fg.length; i++) {
      var f = s.fg[i]; if (f.hid && !k.storm) f.hid = false; if (f.hid) continue;
      f.x += f.d * f.v * k.dt * (1.5 + 0.5 * k.rn + 2 * k.stm); if (f.x > 138) { f.x = -10; f.hid = k.storm; } if (f.x < -10) { f.x = 138; f.hid = k.storm; }
      var fx = Math.round(f.x), step = Math.floor(f.x / 2) & 1, fy = Math.round(brY(fx)) - 9;
      sprite(step ? UMB : UMB2, { u: cu[f.c], h: ik, b: bd[f.c], l: ik }, fx - 4, fy, f.d < 0);
      if (par > 0.5) { hl(fx - 1, fy, 3, spk[f.c]); px(fx - 2, fy + 1, spk[f.c]); px(fx - 3, fy + 2, spk[f.c]); px(fx + 2, fy + 1, spk[f.c]); px(fx + 3, fy + 2, spk[f.c]); vl(fx, fy + 1, 2, spk[f.c]); }
      if (k.sa > 0.4) hl(fx - 2, Math.round(brY(fx)) - 9, 4, snowC(k));
    }
    blit(s.F, [0, k.sa > 0.3 ? snowC(k) : wd2]);
    if (k.lights) [41, 77, 104].forEach(function (p) { var yy = Math.round(brY(p)); vl(p, yy - 11, 7, wd2); rect(p - 1, yy - 12, 3, 3, '#ffd890'); glow(p, yy - 11, 6, '#ff9a40', 0.34); });
    wbRings(k, s, 0, 127, 40, 62, 16, hi);
    wbWeather(k, s, H, Math.round(160 + 40 * k.stm));
  } });

/* ================= 3 Red Peak ================= */
function crane(x, y, f, w, ik) { hl(x - 3, y, 6, w); hl(x + 3, y, 2, ik); hl(x - 5, y, 2, ik); if (f === 0) { rect(x - 1, y - 3, 2, 3, w); px(x - 2, y - 4, ik); px(x - 1, y - 4, ik); } else if (f === 2) { rect(x - 1, y + 1, 2, 2, w); px(x - 2, y + 3, ik); px(x - 1, y + 3, ik); } else { hl(x - 2, y - 1, 4, w); px(x - 3, y - 1, ik); } }
function rpY(x) { return x < 82 ? 9 + 49 * Math.pow((82 - x) / 88, 0.78) : x > 89 ? 9 + 49 * Math.pow((x - 89) / 60, 0.82) : 9 + ((x === 85 || x === 86) ? 1 : 0); }
W3.add({ id: 'redpeak', name: 'Red Peak', how: 'Long cloud bands stream past a glowing cone, dragging their shadows over the slope while cranes beat by; snow whitens the slopes, storms throw a jagged bolt across its foot, climbers\' lanterns zigzag up at night',
  ev: [
    { id: 'cranes', mean: 700, dur: 24, ok: function (q) { return !q.storm && !q.night; }, draw: function (e, q) { for (var i = 0; i < 4; i++) { var fn = [0, 0, 1, 2, 2, 1][Math.floor(e.tt * 5 + i * 1.7) % 6], x = Math.round(8 + e.p * 92 - i * 14), y = Math.round(43 - e.p * 12 + i * 2.5); if (x < 84) esp(GE[fn], { b: '#ffffff', w: '#fff4e4', n: '#ffffff', h: '#2f4c8c', t: '#2f4c8c' }, x, y - (fn ? 3 : 4), true, env(e.p, 0.08, 0.86)); } } },
    { id: 'meteor', mean: 900, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { var a = env(e.p, 0.2, 0.6), x = 66 - e.p * 40, y = 18 + e.p * 14; for (var i = 0; i < 12; i++) ep(x + i, y - i * 0.35, '#fff4d8', a * (1 - i / 12)); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), s = wst(c, k, function (s) {
      var M = s.M = new Uint8Array(N), x, y;
      for (x = 0; x < W; x++) { var yy = Math.round(rpY(x)); for (y = yy; y < H; y++) rset(M, x, y, 1); }
      /* forest skirt with a saw edge of little firs */
      for (x = 0; x < W; x++) { var e = 50 - 3 * Math.sin(x * 0.045 + 0.4) - 3 * tri(x / 6) - (Math.floor(x / 6) % 3); for (y = Math.round(e); y < H; y++) rset(M, x, y, 2, 1); for (y = Math.round(e + 7 + 2 * Math.sin(x * 0.08)); y < H; y++) rset(M, x, y, 3, 2); }
      s.cl = []; var r = rng(41);
      for (y = 0; y < 9; y++) { x = r() * 10; while (x < 176) { var l = 7 + r() * (9 + y * 1.6); s.cl.push([x, 4 + y * 5.2 + (r() - 0.5) * 2, l, y, r()]); x += l + 5 + r() * (13 - y); } }
      s.cx = 0;
    }), i, x, y;
    s.mx = (s.mx || 0) + k.dt * (2.4 + k.wind * 0.18);
    wbSky(k, 56, ['#2f78bc', '#5ba4d4', '#d4e8e0'], ['#43408e', '#c4527e', '#ffb06c'], ['#0e1850', '#1b3484', '#4a70ba']);
    wbStars(k, 0, 40, 34, 21);
    var cc = T(k, '#f4f8f4', '#ffd2a8', '#5e80c6', 0.4), dens = 0.72 * (1 - k.cv);
    for (i = 0; i < s.cl.length; i++) {
      var q = s.cl[i]; if (q[4] > dens) continue;
      var cx = Math.round(((q[0] + s.mx * (0.6 + q[3] * 0.07)) % 176 + 176) % 176 - 30), cy = Math.round(q[1]), l = Math.round(q[2]), a = (cy < 18 && cx < 60 ? 0.42 : 0.8) * (cy < 10 && cx > 88 ? 0.55 : 1);
      sp(cx + 1, cy, l - 2, cc, a); sp(cx, cy + 1, l, cc, a); if (q[3] > 3) sp(cx + 2, cy + 2, l - 3, cc, a * 0.75);
    }
    wbClouds(k, s, -2);
    var g = [[8, T(k, '#8c4a5c', '#8a2c50', '#4a3a80', 0.5)], [22, T(k, '#d2523c', '#f04a34', '#7a4488', 0.6)], [40, T(k, '#ee8058', '#ff7a44', '#8a5a9a', 0.6)], [52, T(k, '#f4b088', '#ffa45c', '#6a62a4', 0.5)]];
    var ik = inkOf(k);
    blit(s.M, [0, ramp(g), T(k, '#5aa890', '#86527c', '#2c5a8a'), T(k, '#3d8482', '#5c3a74', '#1d3e74')]);
    /* snow: long teeth running down the gullies; more of it after snowfall */
    var sn = snowC(k), L0 = 1 + k.sa * 1.3;
    for (x = 60; x < 122; x++) { var dd = Math.abs(x - 85.5), cell = Math.floor((x - 85.5) / 3 + 40), ln = (17 - dd * 0.75) * (0.35 + 0.9 * hsh(cell * 3.3)) * L0 + (((x + 400) % 3 === 0) ? 2 : 0); y = Math.round(rpY(x)); if (ln > 1.5) vl(x, y, Math.round(ln), sn, 0.95); }
    for (x = 0; x < W; x++) { y = Math.round(rpY(x)); px(x, y, ik, 0.75); if (x < 80 || x > 91) { var y2 = Math.round(rpY(x + (x < 85 ? 1 : -1))); for (i = y2 + 1; i < y; i++) px(x, i, ik, 0.75); } }
    /* climbers' lanterns */
    if (k.lights && k.stm < 0.4) {
      var tr = [[62, 50], [92, 45], [74, 39], [92, 33], [80, 27], [88, 21]], la = clamp(1 - k.dayF, 0.3, 1);
      for (i = 0; i < 13; i++) { var u = ((i / 13 + s.ra * 0.006) % 1) * 5, n = Math.floor(u), f = u - n; x = lerp(tr[n][0], tr[n + 1][0], f); y = lerp(tr[n][1], tr[n + 1][1], f); px(x, y, '#ffe2a0', la); glow(Math.round(x), Math.round(y), 2, '#ff8a30', 0.35 * la); }
      [[56, 57], [60, 59], [70, 57], [100, 56], [108, 58]].forEach(function (p) { rect(p[0], p[1], 2, 1, '#ffd080'); glow(p[0], p[1], 3, '#ff9a40', 0.3); });
    }
    if (k.fl > 0.08) { var z = [[64, 40], [74, 44], [70, 47], [86, 50], [82, 53], [98, 57]]; for (i = 0; i < 5; i++) { line(z[i][0], z[i][1], z[i + 1][0], z[i + 1][1], '#ffd2a0', k.fl * 0.8); line(z[i][0], z[i][1] + 1, z[i + 1][0], z[i + 1][1] + 1, '#ff9a60', k.fl * 0.7); } }
    /* bands streaming in front of the mountain, shadows sliding under them */
    var bc = mix(T(k, '#fffaf0', '#ffdcb8', '#8ea6de', 0.5), wxC(k, CT), k.cv), bs = mix(T(k, '#cfe0e6', '#f0a08c', '#5a74bc', 0.5), wxC(k, CB), k.cv), bi = mix(ik, wxC(k, CI), k.cv), sh = T(k, '#7a2f48', '#8a1c48', '#2c2460', 0.5), sa = 0.42 * (1 - k.cv) * (k.dayF * 0.9 + k.duskF * 0.8 + k.nightF * 0.5);
    s.bd = (s.bd || 0) + k.dt * (7 + k.wind * 0.32);
    [[0, 39, 62, 0.8], [96, 29, 46, 1], [176, 43, 54, 0.9]].forEach(function (b, n) {
      var bx = ((b[0] + s.bd * b[3] + 60) % 250) - 76, by = b[1], w = b[2], bars = [[14, 0, w - 26], [5, 2, w - 8], [0, 4, w - 16], [10, 6, w - 14]], m;
      if (sa > 0.03) for (m = 0; m < 4; m++) for (var yy = 0; yy < 2; yy++) { var Y = by + bars[m][1] + yy + 7, X0 = Math.round(bx + bars[m][0] - 9), X1 = X0 + bars[m][2]; if (Y < H) for (var X = Math.max(0, X0); X < Math.min(W, X1); X++) if (s.M[Y * W + X] === 1 && Y > rpY(X) + 1) px(X, Y, sh, sa); }
      for (m = 0; m < 4; m++) { sp(bx + bars[m][0] - 1, by + bars[m][1], bars[m][2] + 2, bi, 0.9); sp(bx + bars[m][0] + 1, by + bars[m][1] - 1, bars[m][2] - 2, bi, 0.9); if (m === 3) sp(bx + bars[m][0] + 1, by + bars[m][1] + 2, bars[m][2] - 2, bi, 0.9); }
      for (m = 0; m < 4; m++) { sp(bx + bars[m][0] + 1, by + bars[m][1], bars[m][2] - 2, bc, 1); sp(bx + bars[m][0], by + bars[m][1] + 1, bars[m][2], m > 1 ? bs : bc, 1); }
    });
    /* a loose skein of cranes, every so often */
    s.bf = (s.bf === undefined ? (k.rain ? 260 : 24) : s.bf) + k.dt * 9; if (s.bf > 260) s.bf = k.rain ? 260 : -10;
    for (i = 0; i < 5; i++) { x = Math.round(s.bf - Math.abs(i - 2) * 8 - (i > 2 ? 4 : 0)); y = Math.round(27 + (i - 2) * 4 - s.bf * 0.05 + Math.sin(s.ra * 0.7 + i) * 1.2); if (x > -8 && x < 136 && !(x > 98 && y < 12)) crane(x, y, Math.floor(s.ra * 4 + i * 1.3) % 4, T(k, '#ffffff', '#fff2e4', '#d4defc', 0.8), ik); }
    wbMist(k, s, 53, 100, 70, 3);
    wbWeather(k, s);
  } });

/* ================= 4 Plum Garden ================= */
var BLO = ['.ww.ww.', 'wwwwwww', '.wwrww.', '.wryrw.', 'wwwrwww', '.ww.ww.'], BLS = ['.ww.', 'wrrw', 'wwww', '.ww.'], BUD = ['ww', 'rw'];
W3.add({ id: 'plumgarden', name: 'Plum Garden', how: 'Petals drift from one huge plum branch, faster and further with the wind; snow lies along the bough and paper lanterns glow in the garden',
  ev: [
    { id: 'warbler', mean: 600, dur: 22, ok: function (q) { return !q.night && !q.rain; }, draw: function (e, q) {
      var p = e.p, fl = p < 0.16 || p > 0.86, x, y, a = env(p, 0.05, 0.95), b = '#7fae5c', d = '#3c6a74', w = '#f6eccb';
      if (p < 0.16) { x = lerp(94, 70, smooth01(p, 0, 0.16)); y = lerp(6, 21, smooth01(p, 0, 0.16)); } else if (p > 0.86) { x = lerp(70, 40, smooth01(p, 0.86, 1)); y = lerp(21, 18, smooth01(p, 0.86, 1)) - Math.sin((p - 0.86) / 0.14 * PI) * 4; } else { x = 70 + (p > 0.45 && p < 0.7 ? -3 : 0); y = 21; }
      x = Math.round(x); y = Math.round(y); var sing = !fl && Math.floor(e.tt * 0.7) % 3 === 0;
      er(x, y - 1, 6, 4, b, a); er(x - 2, y - 3, 4, 3, b, a); er(x + 1, y + 2, 4, 1, w, a); er(x + 6, y - 1 - (sing ? 1 : 0), 3, 1, d, a); ep(x - 1, y - 2, '#1c2448', a); er(x - 4, y - 2, 2, 1, '#f0a040', a); if (sing) ep(x - 3, y - 1, '#f0a040', a);
      if (fl) er(x + 1, y - (Math.floor(e.tt * 2.6) % 2 ? 5 : -2), 4, 3, d, a); else er(x + 2, y, 3, 1, d, a); } },
    { id: 'procession', mean: 900, dur: 34, night: true, ok: function (q) { return !q.day && !q.storm; }, draw: function (e) { for (var i = 0; i < 5; i++) { var x = Math.round(-6 + e.p * 118 - i * 7), a = env(e.p, 0.05, 0.86); if (x > 94) continue; er(x, 45, 2, 5, '#4a3a84', a); ep(x, 44, '#f4d4c0', a); er(x + 2, 45, 2, 2, '#ffd080', a); ehalo(x + 2, 45, 3, '#ff9a40', 0.5 * a); } } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), s = wst(c, k, function (s) {
      var M = s.M = new Uint8Array(N), G = s.G = new Uint8Array(N), i, x;
      /* garden: ground, far orchard, fence */
      rrect(G, 0, 41, W, 23, 1); fp(G, curve([[-4, 50], [30, 46], [70, 47], [132, 43]]).concat([[132, 45], [70, 50], [30, 50], [-4, 56]]), 2);
      for (i = 0; i < 11; i++) { x = 3 + i * 9.4 + hsh(i) * 4; stroke(G, [[x, 43 + (i % 3)], [x + (hsh(i * 3) - 0.5) * 4, 36]], 1.4, 1, 3); rd(G, x, 34 + (i % 2), 4 + hsh(i * 5) * 1.5, 4, undefined, 3); rd(G, x + 3, 36, 3, 4, undefined, 2); }
      for (x = 0; x < W; x += 1) { rset(G, x, 40, 5); if (x % 4 === 0) rrect(G, x, 38, 1, 5, 5); }
      /* the bough: cropped hard by both edges */
      stroke(M, curve([[118, 70], [113, 54], [104, 42], [103, 33]]), 17, 11, 1);
      stroke(M, curve([[104, 40], [92, 32], [78, 28], [64, 30], [50, 36], [36, 35], [20, 29], [-4, 31]]), 11, 5, 1);
      stroke(M, curve([[103, 35], [109, 23], [106, 12], [112, -4]]), 10, 6, 1);
      stroke(M, curve([[50, 36], [42, 42], [28, 44]]), 4, 2, 1);
      stroke(M, curve([[108, 24], [118, 18], [130, 20]]), 5, 3, 1);
      /* flat second block: light side of the bark, knots */
      stroke(M, curve([[111, 64], [107, 53], [99, 42], [90, 35], [78, 31], [66, 33]]), 3, 1.6, 2, 1);
      stroke(M, curve([[105, 32], [107, 22], [104, 11], [109, 0]]), 2, 1.6, 2, 1); rd(M, 104, 46, 2.6, 3, undefined, 2);
      s.tw = [[86, 28, 80, 14], [74, 26, 70, 12], [95, 33, 92, 17], [60, 31, 64, 20], [30, 32, 26, 21], [44, 36, 48, 26], [118, 18, 121, 30], [14, 29, 10, 40], [58, 34, 62, 46], [82, 32, 84, 44], [28, 44, 20, 50], [66, 28, 60, 23], [100, 34, 96, 24], [109, 12, 118, 8], [90, 34, 94, 50], [70, 31, 72, 52], [112, 56, 122, 46]];
      s.bl = [[0, 1, 0], [0, 0.55, 1], [1, 1, 0], [1, 0.45, 2], [2, 1, 0], [2, 0.5, 1], [3, 1, 1], [4, 1, 1], [5, 1, 2], [6, 1, 0], [6, 0.4, 2], [7, 1, 1], [8, 1, 0], [9, 1, 1], [9, 0.5, 2], [10, 1, 1], [11, 1, 1], [12, 1, 0], [13, 1, 1], [14, 1, 0], [15, 1, 1], [16, 1, 0], [4, 0.45, 2], [5, 0.5, 2], [8, 0.4, 2], [14, 0.45, 2]];
      s.pt = []; for (i = 0; i < 44; i++) s.pt.push({ x: hsh(i) * 150, y: hsh(i * 3) * 64, ph: hsh(i * 7) * 6, v: 3.5 + hsh(i * 5) * 3 });
    }), i, x, y;
    wbSky(k, 42, ['#5fa8d0', '#bfe0e2', '#fdeed2'], ['#5c3488', '#dc4262', '#ffc070'], ['#121b54', '#25398a', '#5a78c0']);
    wbStars(k, 0, 26, 22, 31); wbClouds(k, s, -6);
    var ik = inkOf(k), pet = T(k, '#fffaf2', '#fff0e2', '#dfe4ff', 0.8), red = T(k, '#e0566a', '#d8385c', '#a060a8', 0.7);
    blit(s.G, [0, mix(T(k, '#74b896', '#9a5a7e', '#2c5688'), snowC(k), k.sa * 0.7), mix(T(k, '#d8dca8', '#f0a07a', '#4a72a4'), snowC(k), k.sa * 0.4), T(k, '#6a7a9c', '#6c3e74', '#22387a'), T(k, '#ffeae2', '#ffc6b0', '#8a9ad6'), T(k, '#5f97a4', '#7c4678', '#2a4a86')]);
    /* strollers, gone when it rains */
    if (k.rn < 0.5) for (i = 0; i < 3; i++) { x = Math.round(((i * 46 + s.ra * (i === 1 ? -0.9 : 1.1)) % 140 + 140) % 140 - 6); rect(x, 44, 2, 4, [T(k, '#e8492e', '#d83a4c', '#b04a78', 0.7), T(k, '#2f6cb4', '#4a3c94', '#4668c0'), T(k, '#f6d070', '#ffb060', '#a08ac0')][i]); px(x, 43, ik); }
    wbMist(k, s, 37, 20, 90, 4); wbMist(k, s, 30, 110, 60, 3);
    if (k.lights) [[36, 41], [72, 41], [88, 42]].forEach(function (p) { rect(p[0], p[1], 3, 4, '#ffcf80'); px(p[0] + 1, p[1] - 1, ik); glow(p[0] + 1, p[1] + 2, 7, '#ff9040', 0.36); });
    /* the whole bough lifts and dips from the trunk, twigs whipping a little behind; breaths of wind come and go */
    s.gp = (s.gp === undefined ? 0.6 : s.gp) + k.dt * (0.62 + k.wf * 0.5); var gu = 0.5 + 0.5 * Math.sin(s.gp), BA = 1.6 + k.wf * 2.6, bo = Math.sin(s.gp - 0.5) * BA, sw = Math.sin(s.gp - 0.9) * (1.8 + k.wf * 3) - k.wf * 2, R = clr0(s.R), dyA = [];
    for (x = 0; x < W; x++) { var lv = clamp((100 - x) / 100, 0, 1), dy0 = Math.round(bo * lv * (0.5 + 0.5 * lv)); dyA.push(dy0); for (y = 0; y < H; y++) { var v0 = s.M[y * W + x]; if (v0 && y + dy0 >= 0 && y + dy0 < H) R[(y + dy0) * W + x] = v0; } }
    var tw = s.tw.map(function (q) { var d0 = dyA[clamp(Math.round(q[0]), 0, 127)]; return [q[0], q[1] + d0, q[2] + sw * (q[3] < q[1] ? 1 : 0.7), q[3] + d0 + (q[3] > q[1] ? Math.round(gu) : 0)]; }), bk = T(k, '#54609a', '#4a2c6c', '#1c2a68', 0.4);
    tw.forEach(function (q) { line(q[0], q[1], q[2], q[3], bk); line(q[0] + 1, q[1], q[2] + 1, q[3], bk); });
    blit(R, [0, bk, T(k, '#8d8ec0', '#8a4a80', '#3e529c', 0.4), ik], [0, ik, 0, 0]);
    if (k.sa > 0.2) for (x = 0; x < W; x++) for (y = 1; y < H; y++) if (R[y * W + x] && !R[(y - 1) * W + x]) { vl(x, y - 1, k.sa > 0.55 ? 3 : 2, snowC(k)); y += 12; }
    s.bl.forEach(function (b) { var q = tw[b[0]], bx = Math.round(lerp(q[0], q[2], b[1])), by = Math.round(lerp(q[1], q[3], b[1])), sp = b[2] === 0 ? BLO : b[2] === 1 ? BLS : BUD; sprite(sp, { w: pet, r: red, y: '#ffd060' }, bx - (sp[0].length >> 1), by - (sp.length >> 1)); });
    /* petals */
    for (i = 0; i < s.pt.length; i++) {
      var p = s.pt[i], hv = 1 + (i % 3) * 0.35; p.y += p.v * k.dt * (1.1 + 0.7 * k.rn) * (1.25 - gu * 0.5); p.x -= k.dt * (3 + gu * 13 + k.wind * 0.55) * hv; if (p.y > 66 || p.x < -5) { var side = hsh(i + s.ra) < 0.45 + k.wf * 0.4; p.x = side ? 130 : 26 + hsh(i * 3 + s.ra) * 96; p.y = side ? hsh(i * 7 + s.ra) * 50 : 14 + hsh(i * 7 + s.ra) * 20; }
      var pxx = Math.round(p.x + Math.sin(s.ra * 0.9 + p.ph) * 2.5), py = Math.round(p.y), flip = Math.sin(s.ra * 1.3 + p.ph) > 0, pc = i % 3 ? pet : T(k, '#f28a98', '#ff9a98', '#b89ae0', 0.8); if (i % 4 === 0) { rect(pxx, py, 2, 2, pc); px(pxx + (flip ? 2 : -1), py + (flip ? 0 : 1), pc); } else rect(pxx, py, flip ? 3 : 2, flip ? 1 : 2, pc);
    }
    wbTicks(k, s, 0, 127, 46, 62, 14, pet);
    wbWeather(k, s);
  } });

/* ================= 5 Pine Cliff ================= */
W3.add({ id: 'pinecliff', name: 'Pine Cliff', how: 'A gnarled pine leans from the cliff, its boughs rocking with the wind while surf climbs the rocks; snow loads the needles and a stone lantern lights the ledge',
  ev: [
    { id: 'junk', mean: 700, dur: 40, night: true, ok: function (q) { return !q.storm; }, draw: function (e, q) {
      var x = Math.round(-14 + e.p * 46), y = 35 + (Math.sin(e.tt * 0.8) > 0 ? 1 : 0), a = env(e.p, 0.08, 0.85), sa = q.night ? '#a8b0dc' : q.dusk ? '#ffd8b0' : '#fdf4dc', h = q.night ? '#3a3470' : '#b8604c';
      er(x + 2, y - 11, 8, 9, sa, a); er(x + 4, y - 11, 1, 9, '#c89a90', a); er(x + 7, y - 11, 1, 9, '#c89a90', a); er(x, y - 1, 13, 2, h, a); er(x + 1, y + 1, 11, 1, h, a); if (q.lights) { ehalo(x + 12, y - 3, 3, '#ff9a40', 0.6 * a); ep(x + 12, y - 3, '#ffe0a0', a); } } },
    { id: 'eagle', mean: 900, dur: 16, ok: function (q) { return !q.night && !q.rain; }, draw: function (e) { var g = e.p * TAU * 1.2, x = Math.round(34 + Math.cos(g) * 22), y = Math.round(27 + Math.sin(g) * 5), a = env(e.p, 0.1, 0.88), u = Math.floor(e.tt * 1.2) % 4 === 0 ? 1 : 0; er(x - 2, y, 5, 2, '#5a3f6c', a); er(x - 6, y - 1 - u, 4, 1, '#5a3f6c', a); er(x + 3, y - 1 - u, 4, 1, '#5a3f6c', a); er(x - 1, y + 2, 3, 1, '#ffffff', a); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), s = wst(c, k, function (s) {
      var M = s.M = new Uint8Array(N); s.sf = 0;
      fp(M, [[76, 66], [79, 57], [84, 51], [83, 44], [88, 40], [90, 34], [98, 31], [112, 32], [130, 28], [130, 66]], 1);
      fp(M, [[90, 34], [98, 31], [112, 32], [130, 28], [130, 35], [116, 38], [108, 36], [99, 38], [92, 37]], 3);
      fp(M, [[98, 38], [104, 37], [101, 48], [106, 54], [100, 66], [92, 66], [96, 52]], 2, 1); fp(M, [[116, 39], [124, 37], [121, 50], [126, 60], [118, 66], [114, 52]], 2, 1); fp(M, [[86, 44], [90, 41], [89, 50], [86, 58], [82, 60], [85, 51]], 4, 1); fp(M, [[108, 40], [113, 40], [110, 50], [113, 60], [109, 62], [106, 50]], 4, 1);
      s.pads = [[52, 25, 10, 4, 1], [68, 17, 13, 5, 0.75], [88, 12, 13, 5, 0.55], [104, 17, 9, 4, 0.35], [76, 28, 9, 3.6, 0.5], [47, 33, 6, 3, 1.05]];
    }), i, x, y, ik = inkOf(k), R;
    s.sf += k.dt * (0.72 + k.wf * 0.55);
    wbSky(k, 37, ['#3f86c0', '#9ccfdc', '#fbeccb'], ['#4a3a94', '#e2546c', '#ffc27c'], ['#111a52', '#22388a', '#5676c0']);
    wbStars(k, 0, 28, 26, 13);
    /* big flat sun, or a thin old moon */
    wbDisc(28, 30, 8.4, mix('#ea4a34', '#ff5a3c', k.duskF), k.sunA * Math.max(0, 1 - k.cv * 1.7));
    if (k.nightF > 0.05) { var ma = k.nightF * Math.max(0, 1 - k.cv * 1.7); for (y = -8; y <= 8; y++) for (x = -8; x <= 8; x++) if (x * x + y * y <= 58 && (x - 4) * (x - 4) + (y + 2) * (y + 2) > 46) px(27 + x, 28 + y, '#f4ecd0', ma); }
    wbClouds(k, s, -4); wbMist(k, s, 26, 10, 60, 3);
    rowsFill(ramp([[37, T(k, '#8cc8c4', '#f09a84', '#4568b0')], [46, T(k, '#4a9cac', '#94588e', '#274a94')], [63, T(k, '#2f6cA4', '#4e3a84', '#152c70')]]), 37, H);
    var hi = T(k, '#d4ece0', '#ffc8a4', '#6a8ad0');
    for (i = 0; i < 7; i++) { y = 40 + i * 3 + Math.floor(i * i * 0.12); x = Math.sin(s.sf * 0.55 + i * 1.7) * 5; for (var g = 0; g < 4; g++) sp(((g * 37 + i * 23) % 140) - 16 + x, y, 9 + ((g * 5 + i * 3) % 9), hi, 0.42); }
    if (k.cv < 0.3) for (i = 0; i < 6; i++) sp(28 - 5 + i * 0.4 + Math.sin(s.sf + i) * 1.5, 38 + i * 2, 10 - i, mix('#ff8a5c', '#dfe6ff', k.nightF), 0.45 * (1 - i / 7));
    wbMist(k, s, 35, 70, 80, 3);
    /* cliff in cut facets, grass cap */
    var ra = T(k, '#b98a94', '#a04c70', '#3f4488'), gr = mix(T(k, '#6cb08c', '#96587c', '#2c6488'), snowC(k), clamp(k.sa * 1.3, 0, 0.95));
    blit(s.M, [0, ra, T(k, '#8f6c8c', '#743a6c', '#2e3474'), gr, T(k, '#dcb4a4', '#d06a70', '#5660a4')], [0, ik, 0, ik, 0]);
    /* stone lantern on the ledge */
    var st = T(k, '#7f88b0', '#9a5a80', '#7480b8'); rect(115, 21, 7, 2, st); rect(117, 19, 3, 2, st); rect(116, 23, 5, 3, k.lights ? '#ffdc90' : ik); rect(115, 26, 7, 1, st); rect(117, 27, 3, 4, st); if (k.lights) glow(118, 24, 8, '#ff9440', 0.4);
    /* pine */
    var sw = Math.sin(k.sw * 0.7) * (0.8 + k.wf * 2.2) - k.wf * 1.2, sw2 = Math.sin(k.sw * 0.7 - 0.7) * (0.8 + k.wf * 2.2) - k.wf * 1.2;
    sw = Math.round(sw * 2) / 2; sw2 = Math.round(sw2 * 2) / 2; var tk = sw + '/' + sw2; R = s.tr || (s.tr = new Uint8Array(N));
    if (s.tk !== tk) { s.tk = tk; clr0(R);
    stroke(R, curve([[101, 35], [99, 28], [92, 24], [85, 26], [77, 23], [68 + sw * 0.4, 25], [58 + sw * 0.8, 29], [49 + sw, 35]]), 7, 2, 1);
    stroke(R, curve([[93, 24], [95, 18], [89, 14 + sw2 * 0.2]]), 3.4, 2, 1); stroke(R, curve([[82, 24], [77, 20], [70 + sw * 0.4, 19]]), 3, 2, 1); stroke(R, [[98, 28], [103, 20]], 3, 2, 1); stroke(R, [[62 + sw * 0.6, 28], [55 + sw, 27]], 2, 2, 1);
    stroke(R, curve([[99, 33], [97, 27], [91, 24.5], [84, 26]]), 1.8, 1, 2, 1);
    s.pads.forEach(function (p, n) {
      var ox = (n % 2 ? sw2 : sw) * p[4], oy = Math.round(ox * 0.35), x0 = Math.round(p[0] + ox), y0 = p[1] + oy, j;
      for (j = -2; j <= 2; j++) rd(R, x0 + j * p[2] * 0.36, y0 - (2 - Math.abs(j)) * p[3] * 0.3, p[2] * 0.34, 3 + (n & 1) * 2, undefined, p[3] * 0.8);
      rrect(R, Math.round(x0 - p[2] * 0.9), Math.round(y0 + 0.5), Math.round(p[2] * 1.8), 2, 3 + (n & 1) * 2);
      for (j = -2; j <= 2; j++) rd(R, x0 + j * p[2] * 0.33 - 0.5, y0 - 1 - (2 - Math.abs(j)) * p[3] * 0.3, p[2] * 0.22, 4 + (n & 1) * 2, 3 + (n & 1) * 2, p[3] * 0.42);
    }); }
    var pd = T(k, '#2f7c78', '#4c3a74', '#163a68', 0.3), pl = mix(T(k, '#66b48c', '#8a5a80', '#2f6a8c', 0.3), snowC(k), clamp(k.sa * 1.4, 0, 0.95));
    blit(R, [0, T(k, '#8a5470', '#5c2c5c', '#2c2660'), T(k, '#d08a7c', '#c05a68', '#54508c'), pd, pl, pd, pl], [0, ik, 0, ik, 0, ik, 0]);
    /* surf climbing the foot of the cliff */
    var cy = (s.sf / TAU) % 1, sg = cy < 0.34 ? smooth01(cy, 0, 0.34) : 1 - smooth01(cy, 0.4, 1), wv = 0.86 + 0.28 * hsh(Math.floor(s.sf / TAU)), fo = T(k, '#fbfbf2', '#ffe0d0', '#b4c6f2', 0.7), md = T(k, '#a8dcd8', '#e094a0', '#5a80c8', 0.4), hg = sg * (11 + k.wf * 9) * wv, wa2 = T(k, '#3f86b4', '#6a4a92', '#1f3e88');
    /* the swell that carries it: a crest line sliding in from the left */
    var wx = lerp(-34, 72, clamp(((cy + 0.62) % 1) / 0.86, 0, 1)), wh = 1.5 + k.wf * 3; for (x = Math.max(0, Math.round(wx - 26)); x < Math.min(96, wx + 24); x++) { var e0 = 1 - Math.abs(x - wx) / 26, wy = Math.round(55 - (x - wx) * 0.06 - e0 * wh); if (e0 <= 0) continue; vl(x, wy, 1 + Math.round(e0 * 2), fo); vl(x, wy + 1 + Math.round(e0 * 2), 2 + Math.round(e0 * 3), md, 0.6); }
    R = clr0(s.R);
    /* water piling against the foot, then climbing the rock face under one unbroken lip of foam */
    var rg = curve([[50, 66], [60, 63.5 - hg * 0.08], [69, 61.5 - hg * 0.2], [76, 59.5 - hg * 0.55], [82, 57 - hg * 1.02], [88, 57 - hg * 0.98], [94, 59 - hg * 0.55], [103, 61 - hg * 0.42], [111, 61 - hg * 0.58], [119, 62 - hg * 0.34], [131, 61 - hg * 0.4]], 7), jl = Math.sin(s.sf * 2);
    fp(R, rg.concat([[131, 66]]), 1);
    for (var j = 0; j < 3; j++) { var A = [], B = []; for (i = 8; i < rg.length; i += 3) { var dd = 5 + j * 4.5 + hg * 0.12; A.push([rg[i][0] + j * 1.5, rg[i][1] + dd]); B.push([rg[i][0] + j * 1.5, rg[i][1] + dd + 1.8]); } fp(R, A.concat(B.reverse()), 2, 1); }
    /* foam: uneven lobes on top, hooked fingers dragging down the back of the surge */
    for (i = 5; i < rg.length; i++) { var lb = [2.2, 3.4, 2, 1.7, 3, 3.9, 2.3][i % 7] * (0.72 + 0.034 * hg); rd(R, rg[i][0] - 0.5, rg[i][1] + 1, lb, 3, undefined, lb * 0.85); }
    if (hg > 2) for (i = 13; i < rg.length - 4; i += 5) { var fl = hg * (0.28 + (i % 3) * 0.14); stroke(R, [[rg[i][0], rg[i][1] + 1], [rg[i][0] - 1, rg[i][1] + 1 + fl * 0.6], [rg[i][0] - 3 + jl, rg[i][1] + 2 + fl]], 3.4, 1.8, 3); }
    /* wet sheets streaming back down between surges */
    if (cy > 0.4) for (i = 0; i < 9; i++) { x = 79 + i * 5.3; var dr2 = (cy - 0.4) / 0.6, yt = 50 - (11 + k.wf * 9) * wv * 0.55 * (i % 3 === 0 ? 1 : 0.6) * (1 - dr2) + i * 0.4; if (s.M[clamp(Math.round(yt), 0, 63) * W + Math.round(x)]) vl(Math.round(x), Math.round(yt), Math.round(3 + 6 * (1 - dr2)), fo, 0.75 * (1 - dr2)); }
    blit(R, [0, wa2, md, fo], [0, 0, 0, ik]);
    /* thrown spray */
    var ts = (cy - 0.2) * TAU / (0.72 + k.wf * 0.55); if (ts > 0 && ts < 2.6) for (i = 0; i < 20; i++) { var ta = ts - hsh(i * 1.7) * 0.5; if (ta < 0) continue; var vy = (13 + hsh(i * 6.3) * 13) * (0.85 + k.wf * 0.6) * wv, yy = 49 - vy * ta + 13 * ta * ta; if (yy > 57) continue; x = 83 + (hsh(i) - 0.5) * 12 + (hsh(i * 4.1) - 0.72) * 24 * ta; rect(Math.round(x), Math.round(yy), i % 3 ? 2 : 1, i % 3 ? 2 : 1, fo, 0.95); }
    wbRings(k, s, 0, 74, 40, 58, 14, hi);
    wbWeather(k, s);
  } });

/* ================= 6 Moonlit Geese ================= */
var GE = [
  ['....ww.......', '....www......', '.....wwww....', '......wwwww..', 'hhnnbbbbbbtt.', '....bbbbbb...'],
  ['.............', '.............', '......wwwww..', 'hhnnbbbbbbtt.', '....bbbbbb...'],
  ['.............', '.............', '.............', 'hhnnbbbbbbtt.', '....bwwwwb...', '.....wwww....', '....www......', '....ww.......']];
W3.add({ id: 'moonlitgeese', name: 'Moonlit Geese', how: 'A line of geese crosses an enormous low moon while pampas reeds lean with the wind; cloud veils the disc and rain rings the marsh',
  ev: [
    { id: 'punt', mean: 700, dur: 36, night: true, ok: function (q) { return !q.storm; }, draw: function (e, q) { var x = Math.round(94 - e.p * 60), a = env(e.p, 0.1, 0.88), h = q.night ? '#1c2658' : q.dusk ? '#4a2c64' : '#4a5a98'; er(x, 50, 15, 2, h, a); er(x + 2, 52, 11, 1, h, a); er(x + 10, 45, 3, 5, h, a); er(x + 10, 43, 2, 2, '#f4d4b8', a); er(x + 9, 42, 5, 1, '#f0cc88', a); eline(x + 13, 41, x + 16, 53, h, a); if (q.lights) { ehalo(x + 1, 48, 5, '#ff9a40', 0.6 * a); er(x, 47, 2, 3, '#ffd890', a); } } },
    { id: 'plop', mean: 600, dur: 7, night: true, draw: function (e, q) { for (var i = 0; i < 3; i++) { var g = clamp(e.p * 1.4 - i * 0.18, 0, 1); if (g > 0 && g < 1) ering(64, 55, 2 + g * 18, 1 + g * 4, '#e8f0ff', 0.7 * (1 - g)); } } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), s = wst(c, k, function (s) {
      s.gx = 62; s.rd = []; var r = rng(77), i;
      for (i = 0; i < 30; i++) { var x = i < 15 ? r() * 50 : i < 25 ? 92 + r() * 38 : 50 + r() * 42, h = i < 15 ? 12 + r() * 20 : i < 25 ? 14 + r() * 24 : 6 + r() * 8; s.rd.push([x, h, r() * 6, i % 3, r() > 0.4]); }
      s.rd.sort(function (a, b) { return b[1] - a[1]; });
    }), i, j, x, y, ik = inkOf(k), MX = 80, MY = 31, MR = 21.5;
    s.gx += k.dt * (7.5 + k.wf * 4); if (s.gone === undefined) s.gone = !!k.storm; else if (!k.storm) s.gone = false; else if (s.gx % 236 < 8 || s.gx % 236 > 228) s.gone = true;
    wbSky(k, 48, ['#5a9ccc', '#9fcfdc', '#f6e6d0'], ['#46348a', '#b8487e', '#ff9e74'], ['#0c1548', '#1a2f7c', '#3c5cae']);
    wbStars(k, 0, 40, 24, 3);
    var m0 = tri3(k, '#fffbe6', '#fff0b8', '#fff6d6'), m1 = tri3(k, '#fdeab8', '#ff9a6a', '#f0cf94'), va = Math.max(0, 1 - k.cv * 1.7), mr = ramp([[10, m0], [30, m0], [54, m1]]);
    wbClouds(k, s, -3); if (k.cv > 0.3) glow(MX, 25, 22, mix(m0, wxC(k, CT), 0.3), (0.2 - 0.12 * k.rn - 0.06 * k.stm) * (0.4 + 0.6 * k.nightF));
    if (va > 0.01) for (i = 3; i > 0; i--) wbDisc(MX, MY, MR + i * 2, m0, 0.07 * va);
    if (va > 0.01) for (y = 9; y < 50; y++) { var dy = y + 0.5 - MY, hw = MR * MR - dy * dy; if (hw > 0) { hw = Math.sqrt(hw); sp(Math.round(MX - hw), y, Math.round(MX + hw) - Math.round(MX - hw), mr[y], va); } }
    /* cloud bars across the disc */
    var cb = T(k, '#c6dce2', '#d8708a', '#4a66b0'), n = k.cv > 0.5 ? 0 : 2;
    for (i = 0; i < n; i++) { var w = 46 + hsh(i) * 34, cx = ((hsh(i * 5) * 200 + 60 + k.dr * (0.35 + i * 0.08)) % 210) - 70; y = [39, 22, 32, 15, 27][i]; for (j = 0; j < 3; j++) sp(cx + (j === 1 ? 0 : 3), y + j, Math.round(w) - (j === 1 ? 0 : 6), cb, 0.5 * (1 - k.cv * 2)); }
    /* far shore and marsh water */
    var sh = T(k, '#7aa6b0', '#8a4c80', '#24407e'); for (x = 0; x < W; x++) { y = Math.round(45 - 1.6 * Math.sin(x * 0.07 + 2) - 1.2 * Math.sin(x * 0.19)); vl(x, y, 49 - y, sh); }
    rowsFill(ramp([[48, T(k, '#bfdcd8', '#f09078', '#3f62b0')], [63, T(k, '#4a8cb4', '#5a3c88', '#142868')]]), 48, H);
    for (y = 49; y < H; y += 1) if (va > 0.01 && y % 3 !== 1) { var rw = 15 - (y - 49) * 0.35; sp(MX - rw + Math.sin(s.wa * 1.3 + y * 0.8) * (1.2 + k.wf * 2), y, Math.round(rw * 2), m1, 0.55 * va * (1 - (y - 49) / 20)); }
    wbMist(k, s, 42, 40, 80, 4); wbMist(k, s, 50, 100, 60, 3);
    if (k.lights) [[14, 45], [20, 46], [111, 45]].forEach(function (p) { rect(p[0], p[1], 2, 2, '#ffcf80'); glow(p[0], p[1], 4, '#ff9040', 0.35); });
    /* the skein: ink over the moon, pale over the sky */
    var pale = tri3(k, '#fffdf4', '#ffe2cc', '#aebfec'), ink2 = tri3(k, '#34508c', '#4a2a68', '#1a2454');
    pale = mix(pale, tri3(k, '#3a4a7c', '#4a2a68', '#b4c0ec'), k.cv); var inkW = mix(ink2, '#7a6a9c', 0.4), palW = mix(pale, ink2, 0.3);
    if (!s.gone) for (i = 0; i < 6; i++) {
      var gx = 134 + i * 17 - (s.gx % 236), gy = 24 + i * 3.2 - (134 - gx) * 0.07 + Math.sin(s.wa + i * 0.7) * 1.1, fn = [0, 0, 1, 2, 2, 1][Math.floor(s.ra * 5 + i * 1.7) % 6], fr = GE[fn], yy = Math.round(gy) - (fn ? 3 : 4), xx = Math.round(gx);
      for (y = 0; y < fr.length; y++) for (x = 0; x < 13; x++) { var ch = fr[y].charAt(x); if (ch === '.') continue; var qx = xx + x, qy = yy + y, inn = (qx - MX) * (qx - MX) + (qy - MY) * (qy - MY) < MR * MR; px(qx, qy, inn && va > 0.5 ? (ch === 'w' ? inkW : ink2) : (ch === 'w' ? palW : pale), qy < 18 && qx < 62 ? 0.5 : 1); }
    }
    /* reeds */
    var rc = [T(k, '#3f8a86', '#54306c', '#182e66'), T(k, '#5fa88c', '#7a4078', '#24457c'), T(k, '#2f6c8c', '#3e265e', '#121f50')], pc = [T(k, '#fbe6c0', '#ffb894', '#8a9ad8'), T(k, '#f0c49c', '#e8808a', '#6a7cc4')], base = 65;
    for (i = 0; i < s.rd.length; i++) {
      var q = s.rd[i], ln = 2 + k.wf * 9 + Math.sin(k.sw * 0.6 + q[2] * 0.5 + q[0] * 0.05) * (1 + k.wf * 3), px0 = q[0];
      for (j = 0; j < q[1]; j++) { var f = j / q[1]; x = Math.round(px0 + ln * f * f); y = base - j; sp(x, y, f < 0.55 ? 2 : 1, rc[q[3]], 1); }
      if ((q[4] || q[1] > 24) && q[1] > 11) for (j = 0; j < 7; j++) { x = Math.round(px0 + ln + j * (0.35 + k.wf * 0.6)); y = Math.round(base - q[1] - 5 + (6 - j) + j * k.wf * 0.4); hl(x - (j > 0 && j < 5 ? 1 : 0), y, j < 5 ? 3 - (j === 0 ? 1 : 0) : 1, k.sa > 0.4 ? snowC(k) : pc[i & 1]); }
      if (i % 3 === 0) for (j = 0; j < 7; j++) px(px0 + 2 + j, base - q[1] * 0.45 - 3 + Math.abs(j - 2) * 0.8, rc[q[3]]);
    }
    wbRings(k, s, 20, 108, 50, 62, 16, T(k, '#e8f2f4', '#ffd8c4', '#8ea6e0', 0.6));
    wbWeather(k, s);
  } });

/* ================= 7 Bamboo Grove ================= */
W3.add({ id: 'bamboogrove', name: 'Bamboo Grove', how: 'Three depths of bamboo creak and sway with the wind, light shafts slide between them by day and a stone lantern warms the path after dark',
  ev: [
    { id: 'cat', mean: 700, dur: 24, night: true, ok: function (q) { return !q.rain; }, draw: function (e, q) {
      var p = e.p, x = p < 0.4 ? lerp(98, 75, p / 0.4) : p < 0.65 ? 75 : lerp(75, 46, (p - 0.65) / 0.35), y = 55, a = env(p, 0.06, 0.92), st = p >= 0.4 && p < 0.65, w = q.night ? '#d88a78' : '#ee7a3c', leg = Math.floor(e.tt * 2.4) % 2; x = Math.round(x);
      if (st) { er(x + 1, y - 4, 4, 6, w, a); er(x, y - 7, 4, 3, w, a); ep(x, y - 8, w, a); ep(x + 3, y - 8, w, a); er(x + 5, y + 1, 3, 1, w, a); er(x, y - 5, 2, 1, '#fff6ea', a); er(x + 1, y - 3, 2, 3, '#fff6ea', a); }
      else { er(x + 1, y - 3, 8, 3, w, a); er(x - 2, y - 5, 4, 3, w, a); ep(x - 2, y - 6, w, a); ep(x + 1, y - 6, w, a); er(x - 2, y - 3, 3, 1, '#fff6ea', a); er(x + 3, y - 1, 5, 1, '#fff6ea', a); er(x + 9, y - 6, 1, 4, w, a); er(x + 1 + leg, y, 1, 2, w, a); er(x + 7 - leg, y, 1, 2, w, a); } } },
    { id: 'lantern', mean: 600, dur: 26, night: true, ok: function (q) { return q.night && !q.storm; }, draw: function (e) { var a = env(e.p, 0.12, 0.88), x = Math.round(92 - e.p * 40), y = Math.round(40 + Math.sin(e.tt * 0.5) * 1.5); ehalo(x + 2, y + 3, 9, '#ff9a4a', 0.35 * a); er(x + 1, y - 2, 3, 1, '#4a2a5a', a); er(x, y - 1, 5, 7, '#ff7a4a', a); er(x + 1, y, 3, 5, '#ffe08a', a); er(x + 1, y + 6, 3, 1, '#4a2a5a', a); ep(x + 2, y + 7, '#e8402c', a); ep(x + 2, y + 8, '#e8402c', a); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), s = wst(c, k, function (s) {
      s.L = [[], [], []]; var x, i;
      for (x = -2, i = 0; x < 132; i++) { s.L[0].push([x, 3, i]); x += 6 + hsh(i * 3) * 4; }
      [4, 19, 36, 52, 67, 96, 110, 124].forEach(function (v, n) { s.L[1].push([v, 4, n + 20]); });
      [[11, 7], [43, 6], [104, 8], [121, 7]].forEach(function (v, n) { s.L[2].push([v[0], v[1], n + 40]); });
      var M = s.M = new Uint8Array(N); fp(M, curve([[-4, 47], [30, 45], [66, 44], [100, 45], [132, 47]]).concat([[132, 66], [-4, 66]]), 1);
      fp(M, curve([[70, 44], [66, 48], [74, 53], [70, 58], [56, 66]]).concat(curve([[98, 66], [94, 57], [88, 52], [76, 48], [75, 44]])), 2);
    }), i, j, x, y, ik = inkOf(k), l;
    wbSky(k, 47, ['#9ed0b8', '#e2f0c4', '#fdf6d4'], ['#a8508a', '#ff9a6c', '#ffd890'], ['#13265c', '#234684', '#3a6a9c']);
    if (k.nightF > 0.05) { wbDisc(82, 20, 7.5, '#f4eed0', 0.9 * k.nightF * Math.max(0, 1 - k.cv * 1.7)); }
    wbClouds(k, s, 2);
    var sn = snowC(k);
    blit(s.M, [0, mix(T(k, '#7cbc94', '#9a5478', '#1d4470'), sn, k.sa * 0.75), mix(T(k, '#f4deb0', '#ffb888', '#5a74ac'), sn, k.sa * 0.5)]);
    function culm(q, layer, col, lit, nod, amp) {
      var dx = Math.sin(s.ra * (0.85 + k.wf * 0.4) - q[0] * 0.035 + (q[2] % 3) * 0.3) * amp * (0.65 + 0.35 * Math.sin(s.ra * 0.23)) + k.wf * amp * 0.9, y1 = layer === 2 ? 70 : 46 + layer * 6 + (q[2] % 3), nd = 9 + layer * 3, w = q[1], yy;
      for (yy = 0; yy < Math.min(H, y1); yy++) {
        var f = 1 - yy / y1, xx = Math.round(q[0] + dx * f * f), ny = (yy + q[2] * 5) % nd;
        var L1 = w > 5 ? 2 : w > 3 ? 1 : 0, q0 = layer === 2 ? -1 : 0, q1 = layer === 2 ? w + 1 : w, m, cc, ii;
        for (m = q0; m < q1; m++) { if (xx + m < 0 || xx + m >= W) continue; cc = m < 0 || m >= w ? ik : ny === 0 ? nod : ny === 1 && layer ? lit : m > 0 && m <= L1 ? lit : col; ii = (yy * W + xx + m) * 3; fb[ii] = cc[0]; fb[ii + 1] = cc[1]; fb[ii + 2] = cc[2]; }
      }
      if (k.sa > 0.3 && layer) for (yy = (nd - (q[2] * 5) % nd) % nd; yy < y1; yy += nd) { f = 1 - yy / y1; sp(q[0] + dx * f * f, yy - 1, w, sn, k.sa); }
    }
    for (i = 0; i < s.L[0].length; i++) culm(s.L[0][i], 0, T(k, '#a4d2a4', '#e07a78', '#2c5488'), T(k, '#bfe0b0', '#f08e80', '#38629a'), T(k, '#80b898', '#c05a74', '#20427a'), 2 + k.wf * 2);
    /* light shafts */
    var la = (0.44 * clamp(k.sunA, 0, 1) + 0.1 * k.nightF) * Math.max(0, 1 - k.cv * 1.5);
    for (i = 0; i < 4; i++) { var bx = 52 + i * 25 + Math.sin(s.ra * 0.3 + i * 0.8) * 9, sc = tri3(k, '#fffbd0', '#ffe0a0', '#a8c4f0'); for (y = 0; y < 60; y++) sp(bx - y * 0.62, y, 6 + (i % 2) * 5, sc, la * (1 - y / 70)); }
    wbMist(k, s, 38, 30, 80, 4);
    for (i = 0; i < s.L[1].length; i++) culm(s.L[1][i], 1, T(k, '#5aae86', '#a8486e', '#1f4a80'), T(k, '#90d09c', '#dc6e78', '#3468a0'), T(k, '#3a8a7c', '#74305c', '#143266'), 3.6 + k.wf * 4);
    /* lantern */
    var st = T(k, '#e4e2e0', '#f0b0a4', '#7e8cc0'), sd = T(k, '#9a9cb8', '#a8607c', '#48569a'), LX = 84;
    if (k.lights) glow(LX, 42, 15, '#ff8c38', 0.5 * (1 - k.dayF * 0.5));
    rect(LX - 1, 32, 3, 2, st); rect(LX - 3, 34, 7, 1, st); rect(LX - 6, 35, 13, 3, st); hl(LX - 6, 37, 13, sd); rect(LX - 4, 38, 9, 6, st); rect(LX - 2, 39, 5, 4, k.lights ? '#ffe098' : ik); rect(LX - 5, 44, 11, 2, sd); rect(LX - 2, 46, 5, 6, st); vl(LX + 2, 46, 6, sd); rect(LX - 4, 52, 9, 2, sd);
    if (k.sa > 0.2) { rect(LX - 6, 34, 13, 1, sn); rect(LX - 3, 32, 7, 2, sn); }
    if (k.lights) for (y = 54; y < 62; y++) sp(LX - 9 + (y - 54), y, 18 - (y - 54), C('#ffb060'), 0.35 * (1 - (y - 54) / 9) * (1 - k.dayF * 0.6));
    for (i = 0; i < s.L[2].length; i++) culm(s.L[2][i], 2, T(k, '#2f8480', '#5c2a64', '#122c62', 0.3), T(k, '#6ac096', '#a84a78', '#27548c', 0.3), T(k, '#d4eab4', '#e88a88', '#4a7ab0', 0.3), 5 + k.wf * 6);
    var fa = T(k, '#e8e07c', '#ffb868', '#5a88b8', 0.5), fb2 = T(k, '#4aa070', '#c85a70', '#3a689c', 0.4); for (i = 0; i < 16 + k.wf * 20; i++) { var fu = (s.ra * (0.075 + (i % 4) * 0.016) + i * 0.618) % 1, fxx = ((i * 0.381) % 1) * 120 + 8 + Math.sin(fu * 13 + i) * 6 + fu * (6 + k.wf * 46), fyy = fu * 66 - 2, tl = Math.cos(fu * 13 + i) > 0 ? 1 : -1; fxx = Math.round(fxx % 132); fyy = Math.round(fyy); hl(fxx, fyy, 2, i % 2 ? fa : fb2); hl(fxx + tl * 2, fyy + 1, 2, i % 2 ? fa : fb2); }
    /* leaf sprays, blades cut in pairs */
    var lf = T(k, '#3a9474', '#7a3468', '#1a4076'), lf2 = T(k, '#8acb84', '#e87a70', '#3a70a0');
    [[70, 0, 1], [92, 4, -1], [60, 22, -1], [115, 14, -1], [54, 40, 1], [98, 26, 1], [30, 26, 1], [80, 1, 1]].forEach(function (p, n) {
      var w = Math.sin(k.sw * 0.7 + n) * (0.8 + k.wf * 2) + k.wf * 2; for (var b = 0; b < 4; b++) { var a = 0.25 + b * 0.42, L = 9 - b, ex = p[0] + p[2] * Math.cos(a) * L + w, ey = p[1] + Math.sin(a) * L; stroke2(p[0] + p[2] * b * 0.5, p[1], ex, ey, b & 1 ? lf2 : lf); }
    });
    function stroke2(x0, y0, x1, y1, col) { line(x0, y0, x1, y1, col); line(x0 + (x1 - x0) * 0.2, y0 + (y1 - y0) * 0.2 + 1, x0 + (x1 - x0) * 0.75, y0 + (y1 - y0) * 0.75 + 1, col); }
    wbWeather(k, s);
  } });

/* ================= 8 Torii Shore ================= */
/* A huge red gate that always stands in the sea. Nobody is here; the tide has the clock: it climbs the legs and sinks again, and swell after swell comes in from the horizon, lifts through the gate and slides up the beach as a sheet of foam. */
(function (Math) {
var W = 128, H = 64, N = W * H, PI = Math.PI, TAU = PI * 2, fl = Math.floor, rn = Math.round, HZ = 41;
function clamp(v, a, b) { return v < a ? a : (v > b ? b : v); }
function lerp(a, b, t) { return a + (b - a) * t; }
function sm(p, a, b) { var t = clamp((p - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }
function hs(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function mx(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
function mod(a, b) { return ((a % b) + b) % b; }
function bell(u, c, r) { u = (u - c) / r; return Math.exp(-u * u); }
function q(x, y, c, a) {
  x = fl(x); y = fl(y); if (x < 0 || y < 0 || x >= W || y >= H) return; var i = (y * W + x) * 3;
  if (a === undefined || a >= 1) { fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; } else if (a > 0) { fb[i] += (c[0] - fb[i]) * a; fb[i + 1] += (c[1] - fb[i + 1]) * a; fb[i + 2] += (c[2] - fb[i + 2]) * a; }
}
function bar(x, y, w, h, c, a) { x = rn(x); y = rn(y); w = rn(w); for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) q(x + i, y + j, c, a); }
function ln(x0, y0, x1, y1, c, a) { x0 = rn(x0); y0 = rn(y0); x1 = rn(x1); y1 = rn(y1); var n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0)), i; for (i = 0; i <= n; i++) q(rn(lerp(x0, x1, n ? i / n : 0)), rn(lerp(y0, y1, n ? i / n : 0)), c, a); }
function dsc(cx, cy, r, c, a, ymax) { for (var y = Math.ceil(cy - r); y <= cy + r; y++) { if (y > ymax) return; var h = Math.sqrt(Math.max(0, r * r - (y - cy) * (y - cy))); for (var x = Math.ceil(cx - h); x <= cx + h; x++) q(x, y, c, a); } }
var GM = {};
function glo(cx, cy, r, c, a) {
  cx = rn(cx); cy = rn(cy); var g = GM[r], n = 2 * r + 1, x, y, d, i; if (a <= 0.01) return;
  if (!g) { g = GM[r] = new Float32Array(n * n); for (y = -r; y <= r; y++) for (x = -r; x <= r; x++) { d = Math.max(0, 1 - Math.sqrt(x * x + y * y) / r); g[(y + r) * n + x + r] = d * d * (1.6 - 0.6 * d); } }
  for (y = Math.max(0, cy - r); y <= Math.min(H - 1, cy + r); y++) for (x = Math.max(0, cx - r); x <= Math.min(W - 1, cx + r); x++) { d = g[(y - cy + r) * n + x - cx + r] * a; if (!d) continue; i = (y * W + x) * 3; fb[i] += c[0] * d * (1 - fb[i] / 255); fb[i + 1] += c[1] * d * (1 - fb[i + 1] / 255); fb[i + 2] += c[2] * d * (1 - fb[i + 2] / 255); }
}
function rows(st) { var o = [], i = 0, y; for (y = 0; y < H; y++) { while (i < st.length - 2 && y >= st[i + 1][0]) i++; o.push(mx(st[i][1], st[i + 1][1], clamp((y - st[i][0]) / (st[i + 1][0] - st[i][0]), 0, 1))); } return o; }
function h3(c) { return [parseInt(c.charAt(0), 16) * 17, parseInt(c.charAt(1), 16) * 17, parseInt(c.charAt(2), 16) * 17]; }

/* ---- the prints. One row per weather: clear partly windy cloudy fog rain downpour hail sleet snow lightning storm.
   sky at y 0 13 27 40 | sea far, middle, near, light, dark face | far hills, islets | sand, wet sand | gate lit, shaded, deep, cap | needles light to dark, bark | stone, stone shade | foam, foam shade | ink, low light, snow ---- */
var PN = 's0 s1 s2 s3 w0 w1 w2 wl wk hi is sd sk rd rk rh ca n0 n1 n2 b0 st sh fo fs ik lo sn'.split(' ');
var PAL = [[
 '48c 9ce def fed|9de 4bc 28a cff 167|79c 5a8|fdb db9|f53 c34 825 36a|8c6 4a6 276 965|bbd 88b|fff bdf|236 fd9 fff',
 '26d 5ae bef eff|8fe 2bd 17c dff 05a|4a9 3a6|fea db8|f52 c33 824 35b|9d6 4b5 275 965|ccd 99b|fff bef|236 ffb fff',
 '3ad 7cd cee ffc|aed 3ac 179 eff 057|5ab 4a7|fda ea7|f53 c34 825 35a|9d5 5b5 286 965|bbd 88b|fff cef|245 feb fff',
 '9ab abc ccd ddc|bcc 8ab 68a cdd 578|79a 688|ccb aa9|d54 a35 735 468|8a7 587 365 866|aab 779|eef bcd|346 fec eef',
 'bcc cdd dee fee|dee cdd abb eff 9ab|ccd bcc|ddd bbc|d76 b67 957 689|9bb 8aa 799 998|bbc 99b|fff dde|568 fec fff',
 '257 479 6ab acb|8bb 478 246 ace 135|356 245|a98 876|e43 a23 624 48a|6a7 386 244 754|79a 567|dfe 9cc|135 fc8 cde',
 '689 79a 9ab bcb|abb 789 467 cdd 356|8aa 798|998 776|c54 935 634 457|798 576 465 766|899 677|eff bcc|246 fda dee',
 '25a 48c 9df eff|bef 5ad 26a dff 148|68b 589|dde bbc|f43 b34 725 58c|8c8 4a7 266 865|bbd 88b|fff cdf|236 ffd fff',
 '778 99a bab cbb|9aa 778 556 bbc 445|99a 778|a98 877|c54 935 735 557|899 687 556 766|99a 778|eef bbc|335 fdb dde',
 '79c 9be cde eef|9bd 47a 258 bdf 146|def abd|eef bcd|e43 a34 725 458|8a9 587 366 866|bcd 89b|fff bdf|247 fed fff',
 '78d abe edd fdb|edc 8ad 56b fed 448|88c 77b|fdb d9a|f64 c35 836 44a|8c8 5a8 367 966|bbd 88c|fff cdf|236 ffc fff',
 '335 457 679 ec8|79a 368 146 ace 024|346 235|887 665|e43 a24 524 7ac|697 375 254 644|678 456|eff 9bc|013 fc7 ccd'
], [
 '246 589 db7 fc5|fd7 c84 644 fd9 335|754 434|964 643|b33 712 413 434|775 554 334 423|865 544|fda b75|213 fd7 dba',
 '269 5ab bca fa6|fa7 7a9 347 fda 256|578 356|a76 754|b33 723 424 345|786 565 345 534|877 556|ffd b98|224 fe9 fdc',
 '424 934 e53 fa4|fa5 b43 524 fd7 313|734 523|a54 734|b23 713 413 434|874 653 434 523|976 645|fd9 c75|313 fd6 fcb',
 '345 456 667 987|b97 577 345 dba 234|456 345|776 555|a33 623 424 457|676 465 344 545|778 556|cdc 899|224 fa5 bbb',
 '976 b97 db8 fc9|fc9 da7 a87 fdb 865|c97 a86|a97 865|b54 945 745 867|a96 986 876 865|a87 876|fed dba|546 feb fed',
 '134 255 487 9b9|aca 487 245 bdb 134|345 234|654 443|b33 723 413 356|686 465 344 544|677 455|bed 798|123 fb5 bcc',
 '445 567 778 989|9a9 677 456 bcb 345|667 566|666 555|a43 633 434 446|686 565 455 555|677 556|dee 9aa|234 fc7 cdd',
 '326 437 875 fd5|fe7 b95 547 fea 336|546 435|987 655|b33 723 424 336|785 565 346 534|889 667|fff bac|224 fd8 fec',
 '555 667 888 a99|999 677 456 bbb 345|778 667|887 666|a43 634 435 446|787 676 556 655|889 667|eee aab|234 ddb ccd',
 '139 25a 58c bdf|8ae 47b 238 bdf 127|9ae 58b|cdf 89c|c34 824 426 348|89c 578 346 547|89c 569|def 9bd|126 fec def',
 '325 538 a48 f87|fb8 b67 536 fca 325|525 424|865 644|b34 734 426 547|876 656 446 534|879 657|ecd a8b|213 fa7 edd',
 '334 445 656 e74|c87 568 235 abc 123|335 224|665 444|a33 623 323 567|676 454 333 434|667 445|dee 89b|123 f64 bbc'
], [
 '013 126 248 48b|47a 149 126 9ce 014|247 135|67a 458|a34 623 325 358|598 367 245 435|67a 457|cdf 79c|013 ffd bcf',
 '023 145 267 5a9|5a9 277 145 aed 034|256 145|788 566|a34 623 325 356|6a8 478 256 445|788 567|cfe 7ba|013 ffd cee',
 '215 328 54a 97c|75b 438 326 bae 214|427 316|769 546|a35 624 326 438|78a 557 346 536|879 657|dcf 98c|103 fec dcf',
 '223 334 455 899|9aa 566 344 bcc 233|345 234|667 445|933 623 323 456|676 465 344 444|778 556|bdd 799|112 fa5 bbc',
 '344 455 577 688|688 576 455 8a9 344|566 455|677 566|a55 744 545 456|687 576 466 555|788 567|bcc 899|233 fd8 bcc',
 '012 134 255 598|699 255 134 8cc 023|134 023|566 344|a33 623 213 356|586 365 244 444|678 456|9cc 689|012 fb5 9bb',
 '223 234 345 566|677 345 234 8aa 123|345 234|566 445|933 623 323 356|576 465 344 444|678 456|bdd 799|112 fc7 abc',
 '014 126 249 78c|79d 35a 137 bdf 025|236 125|89c 569|a34 624 326 347|69a 468 256 436|89b 568|def 9ac|013 ffe def',
 '223 334 556 778|778 445 334 99a 223|556 445|778 556|934 634 435 457|788 566 445 545|889 667|ccd 99a|112 dcb aab',
 '225 337 55a 99c|67b 346 225 9ad 114|89c 457|bcf 78b|b35 724 426 447|89b 568 347 546|99c 668|def 9ac|113 fec cdf',
 '214 427 748 b6a|b7a 748 426 daf 214|325 314|768 546|a35 724 326 548|789 567 446 534|989 767|ecf 98b|103 f97 dce',
 '112 223 345 7a9|79a 346 135 acc 012|234 123|556 334|933 623 213 457|576 354 233 434|667 445|cdf 79a|011 acc aac'
]].map(function (h) { return h.map(function (l) { return l.replace(/\|/g, ' ').split(' ').map(h3); }); });

/* ---- the fixed place ---- */
/* cells [x, y, colour, edge]; edge: 1 left and 2 right side of the left half, 3 left and 4 right side of the right half, 5 top */
var GATE = [], GMAP = new Uint8Array(N), SHR = [], SMAP = new Uint8Array(N), QUAY = [], LAN = [], BOAT = [], TRUNK = [], PADS = [], HILL = [], ISL = [], TOPS = [], SHTOP = [], QTOP = [], CLOUD = [], PH = new Float32Array(N), AM = new Float32Array(N), SHORE = new Float32Array(W), BEND = new Float32Array(W), NZ = new Float32Array(N), WL = new Int16Array(W), LVD = new Float32Array(65);
var KEYS = ['', 'ca', 'rd', 'rk', 'rh', 'fr', 'go', 'wt', 'bn', 'ft'];
function cyc(y) { return Math.log(2.3 + (y - HZ) * 0.3) / 0.3; }
function row(c) { return HZ + (Math.exp(0.3 * c) - 2.3) / 0.3; }
var CL = cyc(49.5), XC = 87;
function sprite(out, x0, y0, l) { for (var y = 0, x, c; y < l.length; y++) for (x = 0; x < l[y].length; x++) { c = l[y].charAt(x); if (c !== '.') out.push([x0 + x, y0 + y, c]); } }
(function () {
  var x, y, i, u, v, a, b, G = GMAP, id;
  function put(x, y, id) { if (x >= 0 && x < W && y >= 0 && y < H) G[y * W + x] = id; }
  /* legs, spreading towards the water, each drawn row by row so that its sides stay clean */
  for (y = 16; y < 58; y++) { a = 100.4 - (y - 16) * 0.012; b = 107 + (y - 16) * 0.075; for (x = rn(a); x < rn(b); x++) { id = x >= rn(b) - 2 ? 4 : x >= rn(b) - 4 ? 3 : 2; put(x, y, id); put(173 - x, y, x < rn(a) + 2 ? 4 : x < rn(a) + 4 ? 3 : 2); } }
  /* the small outer posts with their caps and ties */
  for (y = 35; y < 58; y++) for (i = 0; i < 3; i++) { put(59 + i, y, i === 2 ? 4 : i ? 3 : 2); put(113 + i, y, i === 2 ? 4 : i ? 3 : 2); }
  for (x = 0; x < 5; x++) { put(58 + x, 34, 1); put(112 + x, 34, 1); } for (x = 60; x < 67; x++) { put(x, 39, 2); put(x, 40, 4); } for (x = 107; x < 114; x++) { put(x, 39, 2); put(x, 40, 4); }
  /* the tie beam, the tablet, the great double top beam with its lifted ends */
  for (x = 58; x < 116; x++) { put(x, 23, 2); put(x, 24, 2); put(x, 25, 2); put(x, 26, 3); put(x, 27, 4); }
  for (y = 17; y < 24; y++) for (x = 84; x < 90; x++) put(x, y, y === 17 || y === 23 || x === 84 || x === 89 ? 5 : 6);
  for (x = 52; x < 122; x++) { u = Math.abs(x - 86.5) / 34.5; v = rn(11.4 - 5.2 * Math.pow(u, 2.6)); a = u > 0.985 ? 1 : 3; for (i = 0; i < a; i++) put(x, v + i, 1); if (u < 0.95) for (i = 0; i < 4; i++) put(x, v + 3 + i, i === 3 ? 4 : i === 2 ? 3 : 2); }
  /* what the sea has done to the legs: a dark stain, a band of barnacles, old stone feet */
  for (y = 45; y < 58; y++) for (x = 56; x < 118; x++) { id = G[y * W + x]; if (!id) continue; v = y + (hs(x * 3.7) > 0.5 ? 1 : 0); if (v >= 47) put(x, y, v < 49 ? (hs(x * 1.3 + y * 7.7) > 0.42 ? 8 : 7) : id > 3 ? 7 : 9); else if (v >= 46) put(x, y, id > 2 ? 4 : 3); }
  for (y = 0; y < 58; y++) for (x = 0; x < W; x++) { i = y * W + x; id = G[i]; if (!id) continue; a = !G[i - 1]; b = !G[i + 1]; u = x < XC; GATE.push([x, y, KEYS[id], a ? (u ? 1 : 3) : b ? (u ? 2 : 4) : !G[i - W] ? 5 : 0]); if (!G[i - W] && (y < 24 || y === 34 || y === 39 || y === 23) && !(y > 11 && y < 20)) TOPS.push([x, y]); }

  /* the shrine on its rock, two small lanterns, steps down to the water */
  var top = [46, 44, 42, 41, 41, 40, 40, 40, 40, 40, 40, 40, 40, 40, 40, 40, 40, 40, 40, 40, 41, 41, 42, 43, 45, 46];
  for (i = 0; i < top.length; i++) for (y = top[i]; y < 47; y++) { x = 29 + i; SHR.push([x, y, y === top[i] ? 'n' : (hs(fl((x + y) / 3) * 2.1 + fl(y / 2)) > 0.55 ? 's' : 'd')]); }
  for (y = 40; y < 47; y++) for (x = 40; x < 43; x++) SHR.push([x - fl((y - 40) / 3), y, y % 2 ? 'd' : 'S']);
  sprite(SHR, 33, 27, ['........y........', '......ccccc......', '....ccccccccc....', '..ccccccccccccc..', '.ccccccccccccccc.', 'cckkkkkkkkkkkkkcc', '..rwwrwwrwwrwwr..', '..rwwrwwrwwrwwr..', '..rrrrrrrrrrrrr..', '..k..kkSSSkk..k..', '..k..kkSSSkk..k..', '..r..rr.S.rr..r..', '..r..rr.S.rr..r..']);
  sprite(SHR, 30, 37, ['SSS', 'dwd', '.d.', 'SSS']); sprite(SHR, 51, 37, ['SSS', 'dwd', '.d.', 'SSS']);
  SHR.forEach(function (m) { SMAP[m[1] * W + m[0]] = m[2] === 'w' ? 2 : m[2] === 'r' ? 3 : m[2] === 'c' ? 4 : 1; });
  SHR.forEach(function (m) { if (!SMAP[(m[1] - 1) * W + m[0]] && m[1] < 44) SHTOP.push([m[0], m[1]]); });

  /* stone steps going down to the beach, and the big lantern on the top one */
  [[116, 52], [110, 55], [104, 58], [98, 61]].forEach(function (p, k) { for (y = p[1]; y < H; y++) for (x = p[0]; x < (k ? p[0] + 6 : W); x++) { QUAY.push([x, y, y === p[1] ? 'st' : y === p[1] + 1 ? 'st' : (y - p[1]) % 4 === 1 || (x + fl((y - p[1]) / 4) * 3) % 7 === 0 ? 'sk' : 'sh']); if (y === p[1]) QTOP.push([x, y]); } });
  sprite(LAN, 117, 34, ['....ss....', '...ssss...', '....sd....', '..sssssd..', '.sssssssd.', 'sssssssssd', '.kkkkkkkk.', '..swwwwd..', '..swwwwd..', '..swwwwd..', '..dddddd..', '.sssssssd.', '...sssd...', '...sssd...', '...sssd...', '...sssd...', '..sssssd..', '.sssssssd.']);
  sprite(BOAT, 0, 0, ['aa..................', '.ab...............ab', '.aab..mmmmmm......ab', '..aaaaaaaaaaaaaaaaab', '...bbbbbbbbbbbbbbbb.', '....dddddddddddddd..']);

  /* the leaning pine: a trunk out of the sand, bent over the water, and flat ragged shelves of needles */
  var T0 = {}, rod = function (p) { for (var i = 0; i < p.length - 1; i++) for (var j = 0; j <= 12; j++) { var f = j / 12, cx = lerp(p[i][0], p[i + 1][0], f), cy = lerp(p[i][1], p[i + 1][1], f), r = lerp(p[i][2], p[i + 1][2], f) / 2, x, y; for (y = Math.ceil(cy - r); y <= cy + r; y++) for (x = Math.ceil(cx - r); x <= cx + r; x++) if ((x - cx) * (x - cx) + (y - cy) * (y - cy) <= r * r + 0.3) T0[y * W + x] = x < 0 || y > 63 ? 0 : Math.max(T0[y * W + x] || 0, (x - cx) * 0.8 + (y - cy) < -r * 0.25 ? 1 : (x - cx) + (y - cy) > r * 0.6 ? 3 : 2); } };
  rod([[0, 63, 8], [2, 57, 6], [5.5, 51, 5], [8, 45, 4.4], [10, 40, 3.8], [14, 36, 3.2], [20, 33, 2.4], [25, 32, 1.6]]); rod([[8, 45, 3], [4, 40, 2.4], [2, 35, 1.8]]); rod([[13, 37, 2.6], [11, 32, 2.2], [9, 28, 1.6]]); rod([[8, 46, 2.4], [13, 44, 2], [17, 42, 1.4]]);
  for (i in T0) if (T0[i]) TRUNK.push([i % W, fl(i / W), T0[i] === 1 ? 'b0' : T0[i] === 3 ? 'b2' : 'b1']);
  [[21, 32, 8, 5, 1], [8, 28, 9, 4.6, 2], [2, 36, 6, 4, 3], [17, 41, 5, 3, 4]].forEach(function (p) {
    var hw = p[2], th = p[3], sd = p[4] * 13.7, X, y, L = [], tp, t2, bt, d, v, id, a = hs(sd) * 0.3 - 0.15;
    for (X = -hw - 2; X <= hw + 2; X++) {
      v = X / hw; tp = Math.abs(v) > 1 ? 1 : 2; if (v > -0.86 + a && v < 0.74 + a) tp = Math.max(2, th * 0.55); if (v > -0.5 + a && v < 0.3 + a * 2) tp = th * 0.8; if (v > -0.3 + a * 2 && v < 0.08 + a) tp = th;
      t2 = Math.max(1, rn(tp - (mod(X + fl(sd), 5) === 2 ? 1 : 0) + (mod(X * 3 + fl(sd), 7) === 1 ? 1 : 0))); bt = Math.abs(v) > 0.93 ? 0 : hs(X * 2.3 + sd) > 0.62 ? 2 : hs(X * 1.3 + sd) > 0.4 ? 1 : 0;
      for (y = -t2; y <= bt; y++) { d = y + t2; id = y >= 1 ? 3 : d === 0 ? (hs(X * 1.9 + sd) < 0.7 ? 0 : 1) : (mod(X * 2 + y * 3 + fl(sd), 5) + d * 1.5 < 3.4 ? 0 : d < t2 * 0.62 ? (mod(X + y * 2, 4) === 0 ? 2 : 1) : mod(X - y, 5) === 0 ? 1 : 2); if (y === 0 && id < 2) id = 2; L.push([X, y, ['n0', 'n1', 'n2', 'n3'][id], d]); }
    }
    PADS.push({ x: p[0], y: p[1], c: L, k: p[4] });
  });

  /* far hills and the pine-topped islets seen through the gate */
  for (x = 0; x < W; x++) { u = x < 74 ? 3.4 + 5.6 * bell(x, 16, 17) + 3 * bell(x, 50, 12) + 0.8 * Math.sin(x * 0.4) * bell(x, 30, 30) : 0; if (x > 100) u = Math.max(u, (x - 100) * 0.3 + 0.9 * Math.sin(x * 0.5)); for (y = 0; y < rn(u); y++) HILL.push([x, HZ - 1 - y]); }
  [[74, ['.rrr....', '.rrrrd..', 'rrrrrrdd']], [91, ['....ggg..', '..gggggg.', '.....d...', '..rrrrrd.', '.rrrrrrrd', '.rrrrrrdd']]].forEach(function (p) { sprite(ISL, p[0], HZ - p[1].length, p[1]); });


  for (x = 0; x < W; x++) { BEND[x] = 0.2 * Math.sin(x * 0.047 + 0.6) + 0.08 * Math.sin(x * 0.13 + 2) - (x - 64) * 0.0042; u = x / 127; SHORE[x] = 57.4 + 2.6 * Math.sin(u * PI * 0.92 + 0.12) + 0.4 * Math.sin(x * 0.19); }
  for (y = HZ; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; PH[i] = cyc(y + 0.5) + BEND[x] + 40; v = 0.5 + 0.5 * Math.sin(x * (0.5 - (y - HZ) * 0.013) + fl(y / 2) * 2.7) * Math.sin(x * 0.11 + y * 1.3); AM[i] = 0.35 + 0.75 * v; }
  for (i = 0; i < N; i++) NZ[i] = hs(i * 1.37);
  for (i = 0; i <= 64; i++) { u = i / 64; LVD[i] = u < 0.3 ? -Math.sin(u / 0.3 * PI) : u > 0.72 ? Math.sin((u - 0.72) / 0.28 * PI) : 0; }
})();

/* ---- everything below draws one frame of the picture whose memory is s ---- */
var FIRE = [255, 150, 60], LAMP = [255, 226, 140], WHITE = [255, 255, 255], MXX = 50, MY = 22;
var s, P, K = {}, t, dt, w, r, wd, wu, wn, T3, pg, ik, low, snow, fo, fs, bg, sea, RW = [], sunV, moonV, Q0 = 6.5, yW = 49, GX = [];
/* per weather: height of the swell, seconds between two swells, wind, tide, wetness */
var AMP = [2, 2.2, 3.8, 1.1, 0.9, 2, 2.4, 2.4, 1.8, 1.3, 1.1, 7.4], PER = [6, 5.6, 4.6, 7, 8.4, 6, 5.4, 5.4, 6.4, 7.4, 8, 5], WIND = [0.2, 0.34, 1, 0.14, 0.05, 0.24, 0.14, 0.42, 0.3, 0.1, 0.05, 1.25], TIDE = [0, 0.2, 0.4, -1.4, 0.2, 0.9, 3.4, 0.5, 0.3, 0, -0.7, 1.6], WETS = [0, 0, 0, 0, 0.2, 0.7, 1, 0.1, 0.4, 0, 0, 1], LITS = [0, 0, 0, 0, 1, 1, 1, 0, 1, 0, 0, 1];
var HUSH = [0, 0, 1, 0, 0, 1, 1, 1, 1, 0, 0, 1];
var FOUR = [0.55, 0.85, 0.6, 1.8];
function by(A) { for (var z = 0, i = 0; i < 12; i++) z += A[i] * w[i]; return z; }
function go(key, to, sp) { s[key] += clamp(to - s[key], -sp * dt, sp * dt); return s[key]; }
function share(v) { var z = 0, w = new Float64Array(v.length), i, a; for (i = 0; i < v.length; i++) { a = v[i] < 0.005 ? 0 : v[i] * v[i] * (3 - 2 * v[i]); w[i] = a; z += a; } for (i = 0; i < v.length; i++) w[i] /= z; return w; }
function sl(i) { return 1 - sm(s.mv[i], 0, 1); }
/* height of the swell with this number; one in four is the big one */
function tall(i) { return s.A * FOUR[mod(i, 4)] * (0.85 + 0.3 * hs(i * 1.7)); }

/* ---- sky ---- */
function skyFill() { for (var y = 0, i, e, u; y < HZ; y++) for (u = bg[y], i = y * W * 3, e = i + W * 3; i < e; i += 3) { fb[i] = u[0]; fb[i + 1] = u[1]; fb[i + 2] = u[2]; } }
function streak(X, y, L, c, a, h) { var x, u, th, j; for (x = Math.max(0, fl(X)); x < Math.min(W, X + L); x++) { u = (x - X) / L; th = (h || 2) * Math.pow(Math.sin(u * PI), 0.5) + 0.5 * Math.sin(u * 9 + y); for (j = 0; j < th; j++) q(x, y + j, c, a); } }
/* the long cloud bands of the prints: flat bars with stepped ends */
function band(X, y, L, c, c2, a) { var j, e; X = rn(X); for (j = 0; j < 4; j++) { e = [9, 0, 4, 16][j]; bar(X + e, y + j, L - e * (j === 1 ? 1 : 1.7) - (j === 1 ? 7 : 0), 1, j > 1 ? c2 : c, a); } }
var HEAPA = [[18, 3, 6], [15, 3, 11], [13, 3, 14, 2, 2], [12, 3, 16, 2, 4], [9, 3, 18, 2, 7], [7, 3, 22, 2, 8], [3, 3, 9, 2, 3, 3, 16, 2, 9], [2, 3, 24, 2, 14, 1, 2], [0, 3, 20, 2, 20, 1, 4], [0, 2, 30, 1, 17], [2, 1, 43]], HEAPB = [[7, 3, 5], [5, 3, 8, 2, 2], [2, 3, 11, 2, 5], [0, 3, 12, 2, 9, 1, 2], [1, 2, 13, 1, 9], [3, 1, 18]];
function heap(Z, X, y0, c1, c2, c3) { var k, i, v, x, z; X = rn(X); for (k = 0; k < Z.length; k++) { z = Z[k]; x = X + z[0]; for (i = 1; i < z.length; i += 2) for (v = 0; v < z[i + 1]; v++) q(x++, y0 + k, z[i] === 3 ? c1 : z[i] === 2 ? c2 : c3); } }
var RB = [[150, 110, 210], [90, 150, 230], [110, 200, 130], [250, 236, 120], [250, 180, 80], [240, 90, 80]];
function bow() { var x, y, u; for (y = 2; y < HZ; y++) for (x = 0; x < 100; x++) { u = Math.sqrt((x - 44) * (x - 44) + (y - 47) * (y - 47)) - 36; if (u >= 0 && u < 6) q(x, y, RB[fl(u)], 0.6 * sm(s.bow, 0, 1)); } }
function lights() {
  var a, i, x, y, X;
  a = wn * by([1, 0.8, 0.9, 0, 0, 0, 0, 0.7, 0, 0, 0.3, 0]); if (a > 0.03) for (i = 0; i < 40; i++) { x = fl(hs(i * 3.1) * 128); y = fl(hs(i * 7.7) * 34); if ((x - MXX) * (x - MXX) + (y - MY) * (y - MY) > 90) q(x, y, snow, a * (0.35 + 0.4 * hs(i)) * (0.85 + 0.15 * Math.sin(t * 0.7 + i * 2))); }
  /* the sun goes down inside the gate; the moon stands between the gate and the shrine */
  if ((sunV * (1 - sm(w[10], 0, 0.5))) > 0.02 && s.sun < 50) { X = mx(low, [255, 120, 50], 0.35); glo(XC, s.sun, 26, X, 0.5 * (sunV * (1 - sm(w[10], 0, 0.5)))); dsc(XC, rn(s.sun), 6.4, X, (sunV * (1 - sm(w[10], 0, 0.5))), HZ - 1); dsc(XC, rn(s.sun), 5, mx(low, WHITE, 0.45), (sunV * (1 - sm(w[10], 0, 0.5))), HZ - 1); }
  if ((moonV * (1 - sm(w[10], 0, 0.5))) > 0.02 && s.moon > -8) { glo(MXX, s.moon, 20, P.s3, 0.55 * (moonV * (1 - sm(w[10], 0, 0.5)))); X = rn(s.moon); dsc(MXX, X, 4.5, [252, 246, 222], Math.min(1, (moonV * (1 - sm(w[10], 0, 0.5))) * 1.7), HZ); bar(MXX - 2, X - 2, 2, 1, [226, 218, 200], (moonV * (1 - sm(w[10], 0, 0.5)))); bar(MXX + 1, X + 1, 2, 2, [226, 218, 200], (moonV * (1 - sm(w[10], 0, 0.5)))); }
  a = s.wr && T3 === 0 && pg < 2 && s.bt > 14 && s.bt < 95 ? 1 : 0; s.bow = clamp(s.bow + (a ? dt / 6 : -dt / 10), 0, 1); if (s.bow > 0) bow();
}
function overcast(a) { var u = mx(P.s0, ik, 0.2), x, y, h, i; for (x = 0; x < W; x++) { h = (6 + 2 * Math.sin(x * 0.041 + s.cx * 0.05) + 1.4 * Math.sin(x * 0.09)) * a; for (y = 0; y < h + 7; y++) q(x, y, u, (y < h ? 0.6 : y < h + 3 ? 0.34 : 0.15) * a); } }
function heavens() {
  var a, i, x, y, u, X, c1, c2, c3, h; lights();
  c1 = mx(mx(snow, P.s3, 0.12), low, 0.4 * wu); c2 = mx(mx(snow, P.s1, 0.38), low, 0.25 * wu); c3 = mx(mx(snow, P.s1, 0.7), low, 0.22 * wu);
  a = w[0]; if (a > 0.02) { u = mx(P.s3, snow, 0.45); X = mx(u, P.s1, 0.35); band(mod(20 + s.cx * 0.8, 200) - 60, 30, 46, u, X, 0.8 * a); band(mod(96 + s.cx * 0.8, 200) - 60, 20, 52, u, X, 0.55 * a); band(mod(168 + s.cx * 0.8, 200) - 60, 31, 40, u, X, 0.8 * a); }
  a = sl(1); if (a < 0.99) { X = s.cx * 0.5; heap(HEAPA, mod(X + 62, 210) - 60 - a * 100, 17, c1, c2, c3); heap(HEAPB, mod(X + 158, 210) - 60 + a * 150, 27, c1, c2, c3); }
  a = w[2]; if (a > 0.02) for (i = 0; i < 4; i++) { u = mod(i * 61 + s.cx * (1.5 + i * 0.2), 210) - 60; for (x = 0; x < 34 + i * 5; x++) { y = [29, 22, 34, 19][i] - x * 0.07; h = 3.4 * Math.pow(x / (34 + i * 5), 0.7) - (hs(fl(x / 3) + i * 9) < 0.35 ? 1.4 : 0); if (x > 30 + i * 5) h -= x - 30 - i * 5; for (y -= 0; h > 0; h--) q(u + x, y - h, h > 2 ? c1 : c2, 0.9 * a); } }
  a = w[3]; if (a > 0.02) { u = mx(P.s0, P.s1, 0.4); overcast(0.6 * a); streak(mod(150 + s.cx * 0.5, 230) - 90, 14, 80, u, 0.6 * a, 2); streak(mod(60 + s.cx * 0.6, 230) - 90, 25, 66, u, 0.5 * a, 3); streak(mod(190 + s.cx * 0.4, 230) - 90, 31, 84, u, 0.4 * a, 2); if (wu > 0.02) for (y = 0; y < 3; y++) bar(70 + y * 4, 35 + y, 40 - y * 5, 1, mx(low, [255, 110, 60], 0.3), 0.85 * a * wu); }
  a = w[9]; if (a > 0.02) { u = mx(P.s1, WHITE, 0.3 * wd); streak(mod(20 + s.cx * 0.4, 250) - 100, 20, 90, u, 0.5 * a, 3); streak(mod(150 + s.cx * 0.4, 250) - 100, 29, 74, u, 0.4 * a, 2); }
  a = Math.max(w[5], 0.5 * w[6], 0.6 * w[8]); if (a > 0.02) overcast(a);
  a = sl(7); if (a < 0.99) shower(a);
  if (s.sfr.on) thunder();
  a = sl(11); if (a < 0.99) blackMass(a);
}
/* hail: a dark shower cloud hangs over the right side and trails white; the left is already open */
function shower(a) {
  var x, y, b, d, c1 = mx(P.s0, ik, 0.22), c2 = mx(P.s0, P.s1, 0.55), c3 = mx(P.s1, snow, 0.45), X = a * 90;
  for (x = Math.max(0, fl(34 + X)); x < W; x++) { d = x - X - 34; b = 17 * Math.pow(Math.min(1, d / 46), 0.55) + (hs(fl(d / 4) * 1.7) - 0.5) * 2.6 + (hs(fl(d / 9) * 2.9) - 0.5) * 2.4; for (y = 0; y < b; y++) q(x, y, b - y < 2 ? c3 : b - y < 5 ? c2 : c1); }
  for (x = Math.max(0, fl(72 + X)); x < W; x++) if (hs(x * 1.9) < 0.4) for (y = 16; y < HZ; y++) if (mod(y - t * 9 + hs(x) * 31, 9) < 4) q(x - (y - 16) * 0.3, y, c3, 0.4);
}
function thunder() {
  var n1 = mx(mx(snow, P.s3, 0.12 + 0.2 * wn), low, 0.4 * wu), dk = mx(P.s0, [84 + 14 * wd, 70 + 46 * wd, 140 + 56 * wd], 0.75), cool = mx(dk, n1, 0.55);
  STORMF.draw(s.sfr, fb, W, H, [wd, wu, wn], [P.s0, P.s2], [mx(dk, ik, 0.2), mx(cool, dk, 0.6), mx(cool, dk, 0.1), mx(n1, cool, 0.55), n1], null);
}
/* storm: one black mass, deep on the left, torn open low behind the gate */
function blackMass(a) {
  var x, y, b, d, v, up = a * 48, c1 = mx(P.s0, ik, 0.3), c2 = P.s0, c3 = mx(P.s1, P.s2, 0.4), c4 = mx(P.s1, P.s2, 0.9);
  for (x = 0; x < W; x++) { v = x + s.cx * 0.35; b = 38 - 15 * sm(x, 40, 78) + 5 * sm(x, 98, 127) + (hs(fl(v / 5) * 1.9) - 0.5) * 3 + (hs(fl(v / 13) * 2.7) - 0.5) * 3 - up; for (y = 0; y < b && y < HZ; y++) { d = b - y; v = Math.sin((x - s.cx * 1.2) * 0.05 + y * 0.16) + 0.7 * Math.sin((x - s.cx * 0.8) * 0.023 - y * 0.31 + 1) + 0.4 * Math.sin(x * 0.13 + y * 0.4 + s.cx * 0.1); q(x, y, d < 2.4 ? c4 : v < -0.5 ? c1 : v < 0.35 ? c2 : c3); } }
}

/* ---- far land and what sails there ---- */
function land() {
  var i, m, c = P.hi, e = mx(mx(P.hi, P.s3, 0.42), snow, 0.4 * s.sn), g = mx(P.hi, P.s3, 0.22), f = mx(mx(P.is, P.s3, 0.3), snow, 0.7 * s.sn);
  for (i = 0; i < HILL.length; i++) { m = HILL[i]; q(m[0], m[1], c); }
  sail(); for (i = 0; i < ISL.length; i++) { m = ISL[i]; q(m[0], m[1], m[2] === 'g' ? f : m[2] === 'r' ? e : g); }
}
/* a single far sail crosses behind the islets and the gate; none in thick weather */
function sail() {
  var B = s.B, on = !(pg === 4 || pg === 6 || pg === 7 || pg === 11) , x, y, v = 1.5 + 2.2 * s.W, c1, c2; B.x += (on ? v : 9) * dt; if (B.x > 140) { if (!on) B.x = 140; else B.x = -14 - 26 * hs(++B.n); }
  if (B.x > 136 || B.x < -10) return; x = rn(B.x); y = HZ + 1; c1 = mx(mx(mx(snow, [255, 206, 120], 0.2 + 0.5 * wu), ik, 0.12 * wu + 0.3 * wn), P.s3, 0.06); c2 = mx(c1, P.rk, 0.3);
  bar(x - 4, y, 9, 1, P.rh); bar(x - 3, y + 1, 7, 1, mx(P.rh, ik, 0.4)); bar(x + 1, y - 10, 1, 10, P.rh); for (v = 0; v < 7; v++) bar(x - 1 - fl(v / 3), y - 9 + v, 4 + fl(v / 2), 1, v % 3 === 2 ? c2 : c1);
  if (wn + wu > 0.1) { q(x - 4, y - 1, LAMP, wn + wu); GX.push([x - 4, y - 1, 5, FIRE, 0.5 * (wn + wu)]); for (v = 2; v < 7; v += 2) bar(x - 5 + fl(Math.sin(t * 1.6 + v) + 0.5), y + v, 2, 1, FIRE, 0.7 * wn); }
}

/* ---- the sea ---- */
function tones() { var y, a, d = by([0.55, 0.65, 0.7, 0.4, 0.3, 0.5, 0.45, 0.6, 0.5, 0.5, 0.5, 0.7]); for (y = HZ; y < H; y++) { a = d * (0.5 + 0.5 * sm(y, HZ, 52)); RW[y] = [sea[y], mx(sea[y], P.wl, a), mx(sea[y], P.wk, a * 0.9), mx(P.wl, fo, 0.8)]; } }
function surface() {
  var n, y, x, p, v, c, R, z = s.q, tf = 1.5 - 0.62 * sm(s.A, 2.4, 7) - 0.5 * w[2], fb0 = fb;
  for (y = HZ, n = HZ * W; y < H; y++) for (R = RW[y], x = 0; x < W; x++, n++) { p = PH[n] - z; p -= fl(p); v = LVD[fl(p * 64)] * AM[n]; c = v > tf ? R[3] : v > 0.42 ? R[1] : v < -0.42 ? R[2] : R[0]; p = n * 3; fb0[p] = c[0]; fb0[p + 1] = c[1]; fb0[p + 2] = c[2]; }
  bar(0, HZ, W, 1, mx(P.w0, P.wl, 0.4));
}
/* the gate lies in the water upside down, shortened, and every swell breaks it into slices */
function mirror() {
  var x, y, u, sy, id, c, sh, a = 0.84 - 0.3 * sm(s.A, 2.4, 7) - 0.2 * s.r[6] - 0.4 * w[4], n, g = [0, P.ca, P.rd, P.rk, P.rh, P.rh, K.go, P.rk, P.rk, P.rk]; if (a < 0.04) return;
  for (y = yW; y < 63; y++) {
    sy = rn(yW - (y - yW) * 2.5 - 1); if (sy < 8) break; u = y - yW; sh = rn((Math.sin(y * 1.9 + t * 1.5) * 0.9 + Math.sin(y * 0.8 - t * 1.1) * 0.8) * (0.4 + u * 0.12) * (0.8 + s.W * 0.7));
    if (hs(y * 3.3 + fl(t * 0.7 + hs(y) * 5)) > 0.93) continue; c = mx(P.rd, RW[y][0], 0.32);
    for (x = 52; x < 123; x++) { id = GMAP[sy * W + x]; if (!id) continue; n = x + sh; if (n < 0 || n >= W) continue; q(n, y, id > 1 && id < 5 ? mx(g[id], RW[y][0], 0.22) : g[id], a); }
  }
  /* the shrine and its lit windows, nearer and paler */
  for (y = 47; y < 54; y++) { sy = rn(46 - (y - 47) * 2.7); sh = rn(Math.sin(y * 2.3 + t * 1.3) * 1.2); for (x = 29; x < 56; x++) { id = SMAP[sy * W + x]; if (id) q(x + sh, y, id === 2 ? mx(P.wk, LAMP, s.lit) : id === 3 ? P.rk : id === 4 ? P.ca : P.sh, (id === 2 ? 0.3 + 0.5 * s.lit : 0.34) * (1 - 0.7 * w[4])); } }
}
/* the road of the low sun through the gate, of the moon beside it, and the day's glitter */
function road() {
  var y, v, h, c, i, x, a;
  for (y = HZ; y < 62; y++) {
    if (sunV > 0.03) { v = mod(cyc(y) - s.q + hs(y) * 0.2, 1); h = 3.2 + (y - HZ) * 0.42 + 1.4 * Math.sin(y * 2.1 + t * 1.4); if (v > 0.24) bar(XC - h + Math.sin(y * 1.3 - t) * 1.2, y, h * 2 - (v > 0.7 ? 0 : 2), 1, mx(low, WHITE, 0.18), sunV * 0.86); }
    if (moonV > 0.03 && y > 46 && y % 2) { v = mod(cyc(y) - s.q + hs(y) * 0.3, 1); h = 2.2 + (y - HZ) * 0.24 + Math.sin(y * 2.1 + t * 1.3) * 1.2; if (v > 0.2) bar(MXX + 1 - h + Math.sin(y * 1.3 - t) * 0.9, y, h * 2, 1, mx(P.wl, [255, 246, 214], 0.6), moonV * 0.85); }
  }
  a = wd * by([1, 1, 0.8, 0.25, 0, 0, 0, 0.8, 0, 0.35, 0.6, 0]); if (a > 0.03) for (i = 0; i < 46; i++) { v = t * (0.32 + 0.14 * hs(i)) + hs(i * 7.1); h = fl(v); v -= h; if (v > 0.55) continue; y = 43 + fl(15 * Math.pow(hs(i * 2.3 + h * 1.7), 1.3)); x = i % 3 ? 88 + (hs(i * 5.1 + h * 3.1) - 0.5) * (22 + (y - HZ) * 2.2) : hs(i * 5.1 + h * 3.1) * W; bar(x, y, 2 + fl((y - HZ) / 7), 1, fo, a * Math.min(1, v * 5, (0.55 - v) * 5)); }
}
/* one swell as a wall of water: dark steep face, light streaks running up it, a torn pointed lip; near the shore it falls over into foam */
function wall(i, cr) {
  var h = tall(i), x, y, yb, hh, y0, g, br, cw, pr, c, f1 = mx(P.wk, P.w1, 0.25), f2 = P.wk, f3 = mx(P.w1, P.wl, 0.35), k = fl(i), v, pk = 80 + 16 * hs(k * 3.1); if (h < 1.5) return;
  for (x = 0; x < W; x++) {
    yb = row(cr - BEND[x]); if (yb < HZ + 2) continue; g = sm(yb, 43, 50.5) * (1 - 0.75 * sm(yb, 53, 58)); pr = 0.5 + 0.3 * Math.sin(x * 0.061 + k * 2.1) + 0.2 * Math.sin(x * 0.147 + k * 1.3 + t * 0.25) + 0.24 * (x < pk ? Math.exp((x - pk) / 26) : Math.exp((pk - x) / 14)); if (pr > 0.6) pr = 0.6 + (pr - 0.6) * 0.42; pr *= (0.58 + 0.42 * sm(x, 50, 74)) * (1 - 0.35 * sm(x, 108, 127));
    hh = h * 1.75 * g * pr; if (hh < 1.2) continue; hh = Math.min(hh, (hh - 1.2) * 3 + 1); br = sm(yb, 43.5, 49) * sm(h, 1.6, 4.2); cw = (hs(fl(x / 3) * 1.7 + k) - 0.4) * 2.2 * sm(h, 2.4, 7) + (x % 3 === 1 ? 0.7 : 0) * br; y0 = rn(yb - hh - cw); v = 1 + br * (0.8 + hh * 0.12) + (hs(fl(x / 2) * 2.3 + k * 3) > 0.62 ? hh * 0.24 * br : 0) + hh * 0.3 * sm(yb, 53, 57);
    for (y = y0; y <= yb; y++) { c = y - y0; q(x, y, c < v ? (br > 0.3 ? (c > v - 1.3 && br > 0.4 ? fs : fo) : P.wl) : mod(x * 0.8 + c * c * 0.06 + c * 0.2 + 2.5 * Math.sin(x * 0.09 + k), 7) < 1.8 && c < hh * 0.9 ? f3 : c > hh * 0.7 ? f1 : f2); }
  }
}
function walls(a, b, i0) { for (var i = Math.ceil(s.q - 7.4 + 1e-6) , cr, y; i < s.q - 2; i++) { cr = s.q - i; y = row(cr - BEND[87]); if (y >= a && y < b) wall(i, cr); } }
/* how far the passing swell lifts the water at this place */
function lift(x, y0) { var i, u = 0, y; for (i = Math.ceil(s.q - 7.4); i < s.q - 2; i++) { y = row(s.q - i - BEND[x]); u = Math.max(u, tall(i) * bell(y, y0, 2.4)); } return u; }

/* a burst: uneven pointed plumes, torn at the tips, thrown up and falling apart */
function plume(tb, hg, sd, X, Y, sp, le0) {
  var Tr = 0.46 + 0.034 * hg, tt = tb / Tr, n = 3 + fl(sp / 2.6), i, l, u, a, b, bx, Hh, le, wd0, r0, k, hw, cx, v, pk = 0.3 + 0.4 * hs(sd * 2.3), wi = s.W * 0.4; if (tt > 2.2 || tb < 0 || hg < 1) return;
  for (l = 0; l < 2; l++) for (i = 0; i < n; i++) {
    a = hs(sd * 7.1 + i * 3.3 + l * 50); b = hs(sd * 3.7 + i * 9.1 + l * 31); v = (i + 0.3 + 0.4 * b) / n; u = tt - b * 0.3 - (l ? 0 : 0.06); if (u <= 0 || u >= 2) continue;
    bx = X + (v - 0.5) * sp; Hh = hg * (l ? 0.86 : 1.06) * (0.2 + 0.95 * a) * (0.28 + 0.9 * bell(v, pk, 0.28)) * (2 * u - u * u) + 1; le = ((v - 0.55) * 0.9 + (b - 0.5) * 0.25) * le0 + wi * 0.5 * u; wd0 = 0.8 + sp * 0.085 + hg * 0.035; r0 = u > 1 ? Hh * (u - 1) * 0.65 : 0;
    for (k = fl(r0); k <= Hh; k++) { v = k / (Hh + 1); if (u > 0.9 && v > 0.45 && hs(fl(k / 2) * 1.31 + i * 7 + l) < (u - 0.9) * 0.6) continue; hw = wd0 * (1 - 0.5 * clamp(u - 1, 0, 1)) * Math.pow(1 - v, 0.7) * (1 + 0.22 * Math.sin(k * 1.1 + i)); cx = bx + le * k * (0.6 + 0.8 * v); bar(cx - hw + (k % 2 && u > 1.1 ? 0.6 : 0), Y - k, Math.max(1, hw * 2), 1, l ? fo : fs); if (l && hw > 1.6) q(cx + hw - 1, Y - k, fs); }
  }
  for (i = 0; i < 2 + hg * 0.26; i++) { a = hs(sd * 5 + i * 2.9); b = hs(sd + i * 7.3); u = (tb - 0.12) / Tr; Hh = Y - 1 - hg * 1.12 * (0.55 + 0.55 * a) * (2 * u - u * u); if (u > 0.35 && Hh < Y - 1) bar(X + (b - 0.5) * (sp + hg * 0.8 * u * le0) + wi * hg * 0.4 * u, Hh, 1 + i % 2, 1, fo); }
}
/* what each swell does at the legs: small ones wrap them in foam, big ones burst */
function bursts() {
  var i, j, h, tb, X = [70, 104, 60, 114], g; for (i = Math.ceil(s.q - 7.4); i < s.q - 2; i++) { h = tall(i); if (h < 2.3) continue; for (j = 0; j < 4; j++) { tb = (s.q - i - CL - BEND[X[j]]) * Q0; if (tb < 0 || tb > 4) continue; g = (h - 1.2) * (j > 1 ? 1.1 : 2.5) * (0.8 + 0.4 * hs(i * 2.9 + j)); plume(tb, Math.min(g, j > 1 ? 6 : 27), i + j * 0.3, X[j], yW, j > 1 ? 4 : 8 + h * 0.3, j > 1 ? 0.4 : 1.1); } }
}

/* ---- the gate ---- */
function palette() {
  var o = K, a; for (a in P) o[a] = P[a];
  o.fr = mx(P.ca, ik, 0.35); o.go = mx([250, 214, 120], P.rh, 0.25 * wu + 0.36 * wn); o.wt = mx(P.rh, P.wk, 0.35); o.bn = mx(P.sd, P.st, 0.5); o.ft = mx(P.sh, P.rh, 0.3);
  o.sk = mx(P.sh, ik, 0.3); o.b1 = mx(P.b0, P.rh, 0.45); o.b2 = mx(P.b0, ik, 0.6); o.n3 = mx(P.n2, ik, 0.45);
  o.str = mx(mx([244, 214, 130], P.sd, 0.35), ik, 0.12 * wu + 0.3 * wn); o.st2 = mx(o.str, P.rh, 0.45);
  o.mo = mx(snow, P.wl, 0.3); o.lo2 = mx(low, WHITE, 0.1);
}
var EDGE = [0, 0, 0, 0, 0, 0];
function gate() {
  var i, m, c, e, y1, lm = moonV * 0.62, ls = sunV * 0.75, fa = s.fa * 0.7, E = [0, Math.max(lm, fa), ls, Math.max(ls, 0), 0, 0.3 * Math.max(lm, fa) + 0.1 * wd], mc = K.mo, EC = [0, s.fa > 0.1 ? [255, 246, 214] : mc, low, sunV > 0.05 ? low : mc, low, mc]; if (sunV < 0.05) E[3] = Math.max(lm, fa); if (wd > 0.5) { E[1] = Math.max(E[1], 0.26 * wd); E[3] = Math.max(E[3], 0.26 * wd); EC[1] = EC[3] = snow; }
  for (i = 0; i < GATE.length; i++) { m = GATE[i]; if (m[1] >= WL[m[0]]) continue; c = K[m[2]]; e = m[3]; if (e && E[e] > 0.03) c = mx(c, EC[e], E[e]); q(m[0], m[1], c); }
}
/* the straw rope under the tie beam with its two straw tassels; no cloth, no paper */
function rope() {
  var i, x, y, j, u, wv = s.W, c = K.str, d = mx(K.str, P.rh, 0.25), e = K.st2; for (x = 74; x < 100; x++) { u = (x - 86.5) / 13; y = 28 + rn(2 * (1 - u * u)); q(x, y, c); q(x, y + 1, mod(x, 4) === 1 ? d : c); q(x, y + 2, e); if (s.sn > 0.5) q(x, y, snow); if (s.ice > 0.5 && x % 4 === 1) bar(x, y + 2, 1, 1 + x % 3, snow, 0.8); }
  for (i = 0; i < 2; i++) { x = [79, 93][i]; y = 31; for (j = 0; j < 4; j++) { u = (Math.sin(t * (1.1 + wv * 1.6) + i * 1.4 - j * 0.25) * (0.25 + wv * 0.5) + wv * wv * 1.3) * j * 0.45; bar(x + u - (j > 1 ? 1 : 0), y + j, j > 1 ? 4 : 2, 1, j === 1 ? e : c); if (j > 1) q(rn(x + u) + 2, y + j, d); } }
}
/* foam collars where the legs meet the water */
function collars() { var i, X = [[61, 14], [98, 14], [58, 5], [112, 5]], a, x, y, u = lift(87, 49.5); for (i = 0; i < 4; i++) { y = WL[X[i][0] + 2]; a = rn(Math.sin(t * 1.3 + i) * 0.8 + u * 0.35); for (x = -a - 1; x < X[i][1] + a + 1; x++) if (hs(x * 1.7 + i * 9 + fl(t * 1.2 + x * 0.21)) > 0.14) q(X[i][0] + x, y, fo); for (x = 1 - a; x < X[i][1] + a - 1; x++) if (hs(x * 2.7 + i * 5 + fl(t * 0.8 + x * 0.17)) > 0.6) q(X[i][0] + x, y + 1, fs); } }

/* ---- shrine, boat, steps, lantern, pine ---- */
function shrine() {
  var i, m, c, lw = mx(mx(P.rh, ik, 0.3), LAMP, s.lit), Kc = { n: mx(mx(P.n1, P.st, 0.35), snow, s.sn), s: P.st, d: P.sh, S: mx(P.st, snow, 0.35 * wd), y: K.go, c: P.ca, k: P.rh, r: P.rd, w: lw }, y1 = 46 - (s.td > 2 ? 1 : 0) - fl(lift(42, 47) * 0.4);
  for (i = 0; i < SHR.length; i++) { m = SHR[i]; if (m[1] >= y1) continue; q(m[0], m[1], Kc[m[2]]); }
  if (moonV + sunV > 0.05) for (i = 0; i < SHTOP.length; i++) { m = SHTOP[i]; if (sunV > 0.05 ? m[0] > 44 : m[0] > 40) q(m[0], m[1], sunV > 0.05 ? low : K.mo, 0.5 * Math.max(moonV, sunV)); }
  if (s.sn > 0.02) for (i = 0; i < SHTOP.length; i++) { m = SHTOP[i]; if (hs(m[0] * 2.1) < s.sn * 1.2) { q(m[0], m[1], snow); if (m[1] < 33 && s.sn > 0.7) q(m[0], m[1] - 1, snow); } }
  for (i = 28; i < 57; i++) if (hs(i * 1.9 + fl(t * 0.9 + i * 0.3)) > 0.2) q(i, y1, fo); GX.push([41, 34, 13, FIRE, 0.42 * s.lit], [31, 38, 5, FIRE, 0.45 * s.lit], [52, 38, 5, FIRE, 0.45 * s.lit]);
}
function boat() {
  var u = lift(38, 52.5), x = 25 + rn(Math.sin(t * 0.31) * 1.2 + s.W * 1.4 * Math.sin(t * 0.9)), y = rn(50 - s.td * 0.75 - u * 0.75 + 0.5 * Math.sin(t * 0.9)), i, m, Kb = { a: mx(P.b0, P.sd, 0.45), b: P.b0, d: mx(P.b0, ik, 0.55), m: mx(K.str, snow, s.sn) }; y = clamp(y, 42, 53);
  ln(x + 1, y + 2, 14, rn(57 - s.td * 0.3), mx(K.str, ik, 0.3), 0.9);
  for (i = 0; i < BOAT.length; i++) { m = BOAT[i]; q(x + m[0], y + m[1], Kb[m[2]]); if (s.sn > 0.5 && (m[1] === 3 && m[0] > 3 || m[1] === 0) && m[2] !== 'm') q(x + m[0], y + m[1], snow); }
  if (s.r[6] > 0.5) bar(x + 12, y + 2, 5, 1, P.wl, s.r[6]); if (sunV + moonV > 0.05) for (i = 2; i < 19; i++) q(x + i, y + 3, sunV > 0.05 ? low : K.mo, 0.4 * Math.max(sunV, moonV));
  for (i = 2; i < 20; i++) if (hs(i * 1.3 + fl(t * 1.1 + i * 0.2)) > 0.3) q(x + i, y + 6, i % 5 ? P.wk : fs, 0.8);
}
/* sheets of foam: each swell runs up the sand, stops, and slides back with a lace edge */
function beach() {
  var TS = s.td * 1.15 + Math.max(0, s.td - 1.7) * 1.1, x, y, z = s.q, u, i, e0, e1, h, A, S, edge, reach, wetY, c, sd = P.sd, sk = P.sk, rip = mx(P.sd, P.sk, 0.45), CS = cyc(57.5), snc = snow, sl0 = mx(snow, P.wk, 0.42), v, d;
  for (x = 0; x < W; x++) {
    u = z - CS - BEND[x]; i = fl(u); u -= i; A = Math.min(4.6, 1 + 0.72 * tall(i)); S = u < 0.26 ? 1 - (1 - u / 0.26) * (1 - u / 0.26) : 1 - Math.pow((u - 0.26) / 0.74, 1.25); edge = SHORE[x] + TS + A * S + 0.5 * Math.sin(x * 0.33 + i * 2) * S; v = Math.min(4.6, 1 + 0.72 * tall(i - 1)); reach = SHORE[x] + TS + 1 + lerp(v, A, sm(u, 0, 0.26)); e1 = rn(edge); wetY = Math.max(edge, reach);
    for (y = Math.max(HZ, e1 - rn(1 + 0.8 * A * S * (1 - 0.4 * u))); y < e1 && y < H; y++) { d = e1 - y; v = hs(fl((x + y * 3 + i * 7) / 3) * 1.9 + y * 5.1); if (d < 2) q(x, y, fo); else if (v > 0.45 + 0.4 * u) q(x, y, v > 0.86 ? fo : fs); }
    for (y = Math.max(HZ, e1); y < H; y++) { c = y < wetY || s.wet > 0.5 && hs(fl((x + y * 5) / 9) + y * 3.1) < s.wet * 0.7 ? sk : (x + y * 5) % 11 < 6 && hs(fl((x + y * 5) / 11) + y * 7.3) > 0.55 ? rip : sd; if (s.sn > 0.01 && y > reach - 1 + (1 - s.sn) * 5) c = mx(c, snc, s.sn); else if (s.ice > 0.02 && hs(fl((x + y * 4) / 6) * 1.7 + y) < 0.5 * s.ice) c = sl0; q(x, y, c); }
    if (s.wet > 0.3 && e1 < 61 && x % 9 < 6 && hs(fl(x / 9) * 3) > 0.4) q(x, 62, mx(P.w1, P.wl, 0.4), s.wet);
  }
  if (s.pile > 0.02) for (i = 0; i < 120 * s.pile; i++) { x = hs(i * 1.7) * W; y = 59 + hs(i * 3.9) * 5; if (y > SHORE[fl(x)] + TS + 1.5) bar(x, y, 1 + i % 2, 1, snow); }
}
function steps() {
  var i, m, c, a = s.sn; for (i = 0; i < QUAY.length; i++) { m = QUAY[i]; q(m[0], m[1], K[m[2]]); }
  for (i = 0; i < QTOP.length; i++) { m = QTOP[i]; if (a > 0.02 && hs(m[0] * 1.3) < a * 1.3) { q(m[0], m[1], snow); if (a > 0.6) q(m[0], m[1] - 1, snow); } else if (s.pile > 0.1 && hs(m[0] * 3.1) < s.pile * 0.6) q(m[0], m[1] - 1, snow); else if (s.ice > 0.1 && hs(fl(m[0] / 2) * 3.1) < s.ice * 0.8) q(m[0], m[1], snow, 0.8); else if (s.wet > 0.4) q(m[0], m[1], P.wl, 0.4 * s.wet); }
  /* rain runs from step to step */
  if (s.r[6] > 0.05) for (i = 0; i < 26; i++) { m = [[110, 53], [104, 56], [98, 59]][i % 3]; c = mod(t * 2.2 + i * 0.37, 1); bar(m[0] + 4 + hs(i) * 3 - c * 1.2, m[1] + c * 3, 1, 2, fo, s.r[6] * 0.85); }
  /* light of the lamp on the stone */
  if (s.lamp > 0.02) for (i = 0; i < 3; i++) bar([116, 110, 104][i], [52, 55, 58][i], i ? 6 : 12, 2, FIRE, (0.55 - i * 0.16) * s.lamp * (1 - 0.6 * wd));
}
/* water standing over the sand and the lowest steps when the tide is very high */
function flood() { var e = 62.6 - (s.td - 3) * 1.5, x, y, z; if (s.td < 2.6) return; for (x = 0; x < W; x++) { z = rn(e + 0.8 * Math.sin(x * 0.21 + t * 0.9) + 0.5 * Math.sin(x * 0.09 - t * 0.6)); if (z > 63) continue; q(x, z, hs(fl(x / 3) + fl(t * 0.8)) > 0.4 ? P.wl : P.w1); for (y = z + 1; y < H; y++) q(x, y, (x + y * 3 + fl(t * 2)) % 13 < 4 ? P.w1 : P.w2); } }
function lantern() {
  var i, m, Kl = { s: P.st, d: P.sh, k: K.sk, w: mx(mx(P.sh, ik, 0.5), LAMP, s.lamp) }; for (i = 0; i < LAN.length; i++) { m = LAN[i]; q(m[0], m[1], Kl[m[2]]); }
  if (s.sn > 0.02) { bar(120, 33, 4, 1, snow, s.sn); bar(119, 36, 6, 1, snow, s.sn); bar(117, 38, 9, 2, snow, s.sn); }
  if (sunV > 0.05) for (i = 0; i < LAN.length; i++) { m = LAN[i]; if (m[0] < 121 && (m[2] === 's') && (i === 0 || LAN[i - 1][1] !== m[1])) q(m[0], m[1], low, 0.6 * sunV); }
  GX.push([122, 42, 17, FIRE, 0.62 * s.lamp * (1 - 0.45 * wd)]);
}
function pine() {
  var i, j, m, p, X, Y, sw = s.W, l, c, a = s.sn, gu = 0.55 + 0.45 * Math.sin(t * 0.9), k; for (i = 0; i < TRUNK.length; i++) { m = TRUNK[i]; q(m[0], m[1], K[m[2]]); }
  if (sunV + moonV > 0.05) for (i = 0; i < TRUNK.length; i++) { m = TRUNK[i]; if (m[2] === 'b2' && m[1] < 58 && m[1] % 5) q(m[0], m[1], sunV > 0.05 ? low : K.mo, 0.5 * Math.max(sunV, moonV * 0.7)); }
  for (i = 0; i < 4; i++) {
    p = PADS[[2, 3, 1, 0][i]]; X = p.x + (Math.sin(t * (0.6 + sw * 1.1) + p.k * 1.7) * (0.5 + 1 * sw) + sw * sw * 1.6 * gu) * (0.5 + p.k % 3 * 0.25); Y = p.y + Math.sin(t * (0.5 + sw) + p.k * 2.3) * (0.35 + 0.6 * sw) + 0.9 * a; if (p.k === 1) Y += s.dip; X = rn(X); Y = rn(Y);
    for (j = 0; j < p.c.length; j++) { m = p.c[j]; c = K[m[2]]; if (m[3] < 2 && a > 0.02 && hs(m[0] * 1.7 + p.k + m[3] * 3) < a * (m[3] ? 0.75 : 1.2) * (p.k === 1 ? s.load : 1)) c = snow; else if (m[3] === 0 && s.ice > 0.1 && hs(m[0] * 2.7 + p.k) < 0.6 * s.ice) c = snow; else if (m[3] === 0 && (sunV > 0.05 || moonV > 0.05)) c = mx(c, sunV > 0.05 ? low : K.mo, 0.5 * Math.max(sunV, moonV)); q(X + m[0], Y + m[1], c); }
  }
}
/* the heron: comes in from the left, stands on the top beam, goes on over the sea */
var HKEY = { w: 'hw', g: 'hg', d: 'hd', o: 'hb', l: 'leg' };
var HERA = ['.....dwwoo.', '....d..w...', '......ww...', '......w....', '...wwwww...', '..ggggww...', 'ddgggg.....', '...l.l.....', '...l.l.....', '...l.l.....'], HERB = ['...........', '.....dwwoo.', '....d..w...', '......ww...', '...wwwww...', '..ggggww...', 'ddgggg.....', '...l.l.....', '...l.l.....', '...l.l.....'];
function heron() {
  var B = s.H, ok = (pg < 5 || pg === 10) && T3 < 2, x, y, c = mx(snow, P.s1, 0.12), d = mx(P.ca, ik, 0.3), u, m, a; if (!B.on) { B.w += dt; if (ok && B.w > 14) { B.on = 1; B.u = 0; } return; }
  if (B.on === 2) { B.w += dt; if (B.w > 17 || !ok && B.w > 1) { B.on = 3; B.u = 0; B.w = 0; } } else { B.u += dt / (B.on === 1 ? 4.6 : 5.5); if (B.u >= 1) { if (B.on === 1) { B.on = 2; B.w = 0; } else { B.on = 0; B.w = 0; } return; } }
  if (B.on === 2) {
    u = bg[9]; u = sm(u[0] * 0.2126 + u[1] * 0.7152 + u[2] * 0.0722, 96, 112); K.leg = mx([246, 178, 104], mx(ik, [40, 30, 60], 0.5), u); K.hw = c; K.hg = mx(P.s0, c, 0.45); K.hd = d; K.hb = [246, 176, 60];
    m = Math.sin(B.w * 0.8) > 0.55 ? HERB : HERA; for (y = 0; y < m.length; y++) for (x = 0; x < m[y].length; x++) { a = HKEY[m[y].charAt(x)]; if (a) q(67 + x, 1 + y, K[a]); } return;
  }
  u = B.u; if (B.on === 1) { x = lerp(-10, 72, 1 - (1 - u) * (1 - u) * 0.35 - (1 - u) * 0.65); y = 6 + 14 * (1 - u) * (1 - u) * (1 - 0.4 * u) - (u > 0.8 ? 0 : 0); } else { x = lerp(72, 140, u * u * 0.4 + u * 0.6); y = 5.4 - 1.4 * Math.sin(u * PI); }
  x = rn(x); y = rn(y); bar(x, y, 6, 2, c); bar(x + 6, y - 1, 2, 1, c); bar(x + 8, y - 1, 2, 1, [240, 176, 60]); bar(x - 4, y + 1, 4, 1, d); if (mod(t * 1.5, 1) < 0.5) { bar(x + 1, y - 3, 3, 3, c); bar(x, y - 4, 3, 1, d); } else { bar(x + 1, y + 2, 3, 2, c); bar(x, y + 4, 3, 1, d); }
}
/* at night one or two paper lanterns come out from behind the shrine rock and drift past the gate */
function lamp(x, y, w, h, c) { for (var j = y; j < y + h; j++) for (var i = x; i < x + w; i++) if (j > 46 || !SMAP[j * W + i]) q(i, j, c); }
function lanterns() {
  var i, u, x, y, on = wn > 0.6 && !HUSH[pg], g, L = s.ln; if (on && L[0] <= 0 && L[1] <= 0) L[0] = 1e-6; if (on && L[1] <= 0 && L[0] > 0.4 && L[0] < 0.6) L[1] = 1e-6; if (on && L[0] <= 0 && L[1] > 0.4 && L[1] < 0.6) L[0] = 1e-6;
  for (i = 0; i < 2; i++) { if (L[i] <= 0) continue; L[i] += dt / 40; if (L[i] >= 1) { L[i] = 0; continue; } u = L[i]; x = rn(lerp(45, 123, u)); y = rn(45.5 + 11.5 * Math.pow(u, 0.8) + 0.8 * Math.sin(t * 0.9 + i) - lift(rn(x), 51) * 0.7 - s.td * 0.6); lamp(x - 1, y - 3, 3, 3, mx(LAMP, WHITE, 0.2)); lamp(x - 1, y - 4, 3, 1, FIRE); lamp(x - 2, y, 5, 1, P.rk); for (g = 2; g < 6; g += 2) bar(x - 1 + rn(Math.sin(t * 1.5 + g)), y + g, 2, 1, FIRE, 0.7); GX.push([x, y - 2, 8, FIRE, 0.6 * Math.min(1, u * 7, (1 - u) * 7)]); }
}

/* ---- weather on the place ---- */
function onGate() {
  var i, m, a = s.sn, u, x, y, l, n;
  if (a > 0.02) for (i = 0; i < TOPS.length; i++) { m = TOPS[i]; n = m[1] < 18 ? 3 : 2; for (y = 0; y < n; y++) if (hs(m[0] * 1.3 + m[1]) < a * 1.4 - y * 0.18) q(m[0], m[1] - y, y === 0 && n > 2 ? mx(snow, P.s1, 0.25) : snow); }
  if (s.pile > 0.05) for (i = 0; i < TOPS.length; i++) { m = TOPS[i]; if (hs(m[0] * 3.3 + m[1]) < s.pile * 0.55) q(m[0], m[1] - 1, snow); }
  /* slush: wet lumps creep along the beam, hang, and drop into the sea; icicles grow under it */
  if (s.ice > 0.03) {
    for (i = 0; i < TOPS.length; i++) { m = TOPS[i]; if (hs(fl(m[0] / 4) * 2.3 + m[1]) < 0.62 * s.ice) { q(m[0], m[1], snow); if (hs(m[0]) > 0.5) q(m[0], m[1] - 1, snow); } }
    for (i = 0; i < 14; i++) { x = 60 + i * 4 + (i % 3); if (x > 74 && x < 100 || i % 2) { l = rn((1 + 3 * hs(i * 2.7)) * s.ice); bar(x, 28, 1, l, snow, 0.9); } }
    for (i = 0; i < 5; i++) { u = t * 0.16 + hs(i * 3.7); l = fl(u); u -= l; x = [57, 78, 96, 63, 117][i]; m = i < 3 ? 16 : 28; if (u < 0.55) bar(x, m, 2, 1 + rn(u * 3), snow, s.ice); else if (u < 0.8) { y = m + 3 + (yW - m) * (u - 0.55) * (u - 0.55) * 16; if (y < yW) bar(x, y, 2, 2, snow, s.ice); } else bar(x - 1 - (u - 0.8) * 8, yW + 1, 4 + (u - 0.8) * 16, 1, fo, s.ice * (1 - u) * 5); }
  }
  /* rain gathers on the great beam and falls from its ends and from the tie beam */
  a = Math.max(0.35 * r[5], r[6], 0.5 * r[11]); if (a > 0.03) {
    for (i = 0; i < 26; i++) { x = i < 13 ? 58 + i * 1.3 : 100 + (i - 13) * 1.3; if (hs(i * 3.1) > a * 1.2) continue; u = mod(t * 1.6 + hs(i) * 3, 1); y = 28 + u * u * (yW - 28); bar(x, y, 1, 2 + fl(a * 2), P.wl, 0.8); }
    if (r[6] > 0.05) for (n = 0; n < 2; n++) for (y = 10; y < yW + 2; y++) { u = (y - 10) / 40; x = n ? 120 + 3 * Math.sqrt(u) : 52 - 3 * Math.sqrt(u); for (i = 0; i < 3; i++) if (mod(y * 0.5 - t * 9 + i * 2.7 + hs(i) * 5, 7) < 5.2 - i) q(x + (n ? i : -i) , y, i === 1 ? fo : P.wl, 0.9 * r[6]); }
    if (r[6] > 0.05) for (n = 0; n < 2; n++) plume(mod(t * 1.7 + n * 0.4, 1) * 0.7, 3.4 * r[6], fl(t * 1.7 + n * 0.4) + n, n ? 124 : 49, yW + 2, 4, 0.8);
  }
}
/* drops on the sea: slow rings in rain, a dancing skin in the downpour, white dimples in hail */
function skin() {
  var i, u, l, x, y, g, a; a = Math.max(r[5], 0.6 * r[8], 0.5 * r[11]);
  if (a > 0.03) for (i = 0; i < 30 * a; i++) { u = t * 0.9 + i * 0.618; l = fl(u); g = u - l; y = 44 + hs(i * 3.1 + l * 1.7) * 14; x = hs(i * 1.7 + l * 2.3) * W; l = (1 + g * 3.4) * (0.5 + (y - HZ) / 22); u = 0.8 * (1 - g); bar(x - l, y, 1, 1, P.wl, u); bar(x + l, y, 1, 1, P.wl, u); bar(x - l * 0.6, y - 1, l * 1.2, 1, P.wl, u); bar(x - l * 0.6, y + 1, l * 1.2, 1, P.wl, u); }
  if (r[6] > 0.03) for (i = 0; i < 110 * r[6]; i++) { u = t * 2.1 + i * 0.618; l = fl(u); g = u - l; y = 43 + hs(i * 3.1 + l * 1.7) * 18; x = hs(i * 1.7 + l * 2.3) * W; if (g < 0.35) bar(x, y - 1 - g * 5, 1, 2, fo, 0.9); else bar(x - 1, y, 3, 1, P.wl, 0.7 * (1 - g)); }
}
function drops(id, i, lap, qn) { var a = s.DF[id], e = a[i]; if (!e) e = a[i] = [lap, s.tk > 50 && hs(i * 5.3 + 2) < qn]; else if (e[0] !== lap) { e[0] = lap; e[1] = hs(i * 5.3 + 2 + lap * 0.7) < qn; } if (e[1]) s.LV[id] = s.now; return e[1]; }
function live(id, qn) { return qn > 0.01 || s.LV[id] >= s.now - 1; }
function fallHail(pale) {
  var i, u, l, x, y, v, a, j; for (i = 0; i < 64; i++) {
    u = t * (0.95 + (i % 5) * 0.06) + (i * 0.618034) % 1; l = fl(u); if (!drops('hail', i, l, r[7])) continue; u -= l; x = hs(i * 1.9 + l * 3.7) * 134 - 6; y = x > 111 ? 51 : i % 3 === 0 && x > 50 ? (x > 54 && x < 112 && i % 2 ? 22 : 9) : 43 + hs(i * 2.3 + l) * 19; v = 0.62;
    if (u < v) { a = -4 + (y + 3) * u / v; j = x + 5 * u / v; } else if (y > 42 && y < SHORE[clamp(fl(x + 5), 0, 127)] + s.td && x < 111) { a = (u - v) / 0.38; bar(x + 4 - a * 2, y, 3 + a * 4, 1, fo, 1 - a); if (a < 0.4) bar(x + 5, y - 2, 1, 2, fo); continue; } else { u = (u - v) / (1 - v); a = y - 1 - 7 * 4 * u * (1 - u) * (0.6 + 0.6 * hs(i)); j = x + 5 + (hs(i * 3 + l) - 0.4) * 9 * u; } bar(j, a, 2, 2, pale);
  }
}
function fall() {
  var pale = mx(snow, WHITE, 0.4 * wd), dk = mx(ik, P.s0, 0.4), i, j, u, l, x, y, v;
  if (live('rain', r[5])) for (i = 0; i < 74; i++) { v = i % 2 ? 70 : 58; u = t * v / 86 + (i * 0.618034) % 1; l = fl(u); if (!drops('rain', i, l, r[5])) continue; y = fl((u - l) * 86) - 14; x = fl(hs(i * 1.9 + l * 3.7) * 150 - 22 + (y + 14) * 0.26); if (y > 60 - (i * 7) % 16) continue; for (j = 0; j < 9; j++) q(x + fl(j * 0.26), y + j, i % 2 ? pale : dk, i % 2 ? 0.6 : 0.45); }
  if (live('pour', r[6])) for (i = 0; i < 112; i++) { v = i % 3 ? 104 : 84; u = t * v / 90 + (i * 0.618034) % 1; l = fl(u); if (!drops('pour', i, l, r[6])) continue; y = fl((u - l) * 90) - 14; x = fl(hs(i * 1.9 + l * 3.7) * W); for (j = 0; j < (i % 3 ? 12 : 8); j++) if (y + j < 62 - (i * 5) % 17) q(x, y + j, i % 3 ? pale : dk, i % 3 ? 0.5 : 0.3); }
  if (live('gale', r[11])) for (i = 0; i < 84; i++) { v = i % 3 ? 92 : 76; u = t * v / 88 + (i * 0.618034) % 1; l = fl(u); if (!drops('gale', i, l, r[11])) continue; y = fl((u - l) * 88) - 14; x = fl(hs(i * 1.9 + l * 3.7) * 210 - 82 + (y + 14)); if (y > 60 - (i * 7) % 16) continue; for (j = 0; j < 8; j++) q(x + j, y + j, i % 3 ? pale : dk, i % 3 ? 0.5 : 0.38); }
  if (live('hail', r[7])) fallHail(pale);
  if (live('sleet', r[8])) for (i = 0; i < 70; i++) { v = i % 2 ? 40 : 54; u = t * v / 84 + (i * 0.618034) % 1; l = fl(u); if (!drops('sleet', i, l, r[8])) continue; y = fl((u - l) * 84) - 10; x = fl(hs(i * 1.9 + l * 3.7) * 160 - 32 + (y + 10) * 0.4); if (y > 60 - (i * 7) % 16) continue; if (i % 2) { q(x, y, pale, 0.9); q(x + 1, y, pale, 0.9); q(x + 1, y + 1, pale, 0.7); } else for (j = 0; j < 4; j++) q(x + fl(j * 0.5), y + j, pale, 0.55); }
  if (live('snow', r[9])) for (i = 0; i < 76; i++) { v = 7 + i % 6; u = t * v / 74 + (i * 0.7549) % 1; l = fl(u); if (!drops('snow', i, l, r[9])) continue; y = (u - l) * 74 - 4; x = hs(i * 1.9 + l * 3.7) * 134 - 6 + Math.sin(t * 0.7 + i) * 2.4 + y * 0.06; if (y > 61 - (i * 7) % 16) continue; if (i % 5 < 2) bar(x, y, 2, 2, pale); else q(x, y, pale, 0.95); }
}
/* gusts tear spray off the crests and needles off the pine */
function blown() {
  var i, u, l, x, y, a = sm(s.W, 0.5, 1), j; if (a < 0.03) return;
  for (i = 0; i < 26; i++) { u = t * (0.5 + 0.2 * hs(i)) + i * 0.618; l = fl(u); u -= l; if (hs(i + l * 1.3) > a) continue; x = hs(i * 1.9 + l * 2.7) * 150 - 40 + u * 44; y = 44 + hs(i * 3.3 + l) * 13 - 4 * Math.sin(u * PI); bar(x, y, 3 + i % 3, 1, i % 3 ? fo : fs, 0.9 * Math.min(1, u * 6, (1 - u) * 4)); }
  for (i = 0; i < 12; i++) { u = t * (0.24 + 0.08 * hs(i)) + i * 0.618; l = fl(u); u -= l; if (hs(i * 2 + l * 1.3) > a) continue; x = 14 + u * 122; y = 28 + hs(i * 3.3 + l) * 10 + 7 * Math.sin(u * 5 + i) + u * 6; bar(x, y, 2, 1, i % 2 ? P.n1 : P.n0); }
}
/* the snow the bough has gathered slides off as one lump, and the bough springs up */
function slide() {
  var a = s.sn, u, i, y; if (a > 0.7) { s.sf += dt; if (s.sf > 13) s.sf = 0; } else if (s.sf > 3) s.sf = 3.001;
  u = s.sf; s.load = u < 0.4 ? 1 - u : clamp(0.1 + (u - 2) * 0.12, 0.1, 1); if (a < 0.7 && u > 3) s.load = Math.max(s.load, 0.5); s.dip = a * (u < 0.3 ? 1 : u < 1.6 ? -1.3 * Math.cos(u * 5) * (1.6 - u) : s.load);
  if (u < 1.3 && a > 0.3) for (i = 0; i < 16; i++) { y = 30 + 40 * Math.pow(Math.max(0, u - 0.03 * (i % 5)), 2) + hs(i) * 3; if (y < 52) bar(17 + hs(i * 3.1) * 10, y, 2 + i % 2, 1 + i % 2, snow); else if (u < 1.2) bar(14 + i * 1.1 - (u - 0.7) * 6, 52, 2, 1, fo); }
}

/* ---- fog and cloud shadow ---- */
var FT = new Float32Array(W);
function fog() {
  var a = w[4], x, y, v, n, c = mx(P.s3, P.s2, 0.35), d = mx(c, WHITE, 0.18 * wd + 0.05), e, z = 5 * Math.pow(Math.max(0, Math.sin(t * TAU / 26)), 2); if (a < 0.02) return;
  for (x = 0; x < W; x++) FT[x] = 17 + z + 2.2 * Math.sin(x * 0.055 - t * 0.21) + 1.4 * Math.sin(x * 0.13 + t * 0.17) + 2 * Math.sin(x * 0.021 + t * 0.1);
  for (y = 12; y < 62; y++) for (x = 0; x < W; x++) { v = y - FT[x]; if (v <= 0) continue; e = v > 9 && v < 11 || v > 19 && v < 20.5 ? d : c; v = (v < 3 ? 0.3 : v < 6 ? 0.52 : v < 10 ? 0.7 : y < 45 ? 0.84 : y < 52 ? 0.72 : 0.5) * a; n = (y * W + x) * 3; fb[n] += (e[0] - fb[n]) * v; fb[n + 1] += (e[1] - fb[n + 1]) * v; fb[n + 2] += (e[2] - fb[n + 2]) * v; }
}
function wisps() { var a = w[4], i, X, x, u, h, y, c = mx(P.s3, WHITE, 0.12 * wd); if (a < 0.02) return; for (i = 0; i < 3; i++) { X = mod([20, 120, 75][i] + t * [3, 2, 3.8][i] + 110, 250) - 110; for (x = Math.max(0, fl(X)); x < Math.min(W, X + 84); x++) { u = (x - X) / 84; h = 4 * Math.min(1, Math.min(u, 1 - u) * 5) + 0.8 * Math.sin(x * 0.11 + i * 2); for (y = 0; y < h; y++) q(x, [47, 55, 39][i] + y - h * 0.4, c, 0.5 * a); } } }
var SV = new Float32Array(2048);
function shade(a) { var x, y, v, n, k; for (k = 0; k < 2048; k++) SV[k] = sm(Math.sin((k / 10 - 20 - s.cs) * TAU / 104), -0.05, 0.22) * a; for (y = 8; y < H; y++) for (x = 0; x < W; x++) { n = y * W + x; if (y < HZ && !GMAP[n] && !SMAP[n]) continue; v = SV[fl(300 + 10 * x + 8 * (y - 30) + (y < HZ ? 60 : 18 * Math.sin(y * 0.7) + 10 * Math.sin(x * 0.3)))]; if (v < 0.01) continue; n *= 3; fb[n] *= 1 - v * 1.05; fb[n + 1] *= 1 - v * 0.95; fb[n + 2] *= 1 - v * 0.7; } }

/* ---- memory and clocks ---- */
function one(n) { var r = new Float64Array(12); r[n] = 1; return r; }
var E = 1e-9, PGS = { clear: 0, partly: 1, windy: 2, cloudy: 3, fog: 4, rain: 5, downpour: 6, hail: 7, sleet: 8, snow: 9, lightning: 10, storm: 11 };
/* a world just opened is already settled */
function setup(c) {
  s = c.st.tori2 = { v: one(pg), r: one(pg), mv: one(pg), hv: new Float64Array(3), kd: pg, th: T3, tk: 99 + E, t: 11 + E, bt: E, wr: 0, bow: E, sun: (T3 === 1 ? 37.5 : T3 === 0 ? 20 : 54) + E, moon: (T3 === 2 ? MY : -14) + E, lamp: (T3 || LITS[pg] ? 1 : 0) + E, lit: (T3 || LITS[pg] ? 1 : 0) + E, wet: WETS[pg] + E, sn: (pg === 9 ? 1 : 0) + E, ice: (pg === 8 ? 1 : 0) + E, pile: (pg === 7 ? 0.9 : 0) + E, A: AMP[pg] + E, W: WIND[pg] + E, t0: TIDE[pg] + E, td: E, q: 14.2 + pg * 1.37 + E, cx: 8 + E, cs: 60 + E, fz: 1.5 + E, f0: 9 + E, fn: 0, fa: E, nb: 0, B: { x: 44 + (pg % 3) * 7 + E, n: pg }, H: { on: 0, u: E, w: 9 + E }, ln: T3 === 2 && !HUSH[pg] ? [0.45, 0.02] : [0, 0], sf: 3 + E, load: 1 + E, dip: E, DF: { rain: [], pour: [], gale: [], hail: [], sleet: [], snow: [] }, LV: { rain: -9, pour: -9, gale: -9, hail: -9, sleet: -9, snow: -9 }, now: 0, pk: '', pp: null };
  s.hv[T3] = 1;
}
function mixing(h) {
  var u = [], id = '', z, i, j, a, e, c0, c1, c2; for (z = 0; z < 3; z++) if (h[z] > 0) for (i = 0; i < 12; i++) if (w[i] > 0) { a = h[z] * w[i]; u.push(a, PAL[z][i]); id += z + ',' + i + ',' + a + ';'; }
  if (s.pk === id) { P = s.pp; return; } P = {}; for (j = 0; j < PN.length; j++) { c0 = c1 = c2 = 1e-7; for (i = 0; i < u.length; i += 2) { a = u[i]; e = u[i + 1][j]; c0 += e[0] * a; c1 += e[1] * a; c2 += e[2] * a; } P[PN[j]] = [c0, c1, c2]; } s.pk = id; s.pp = P;
}
function ease() {
  var late = s.tk > 5 ? 0.09 : 0, L = T3 || LITS[pg] ? 1 : 0; go('wet', WETS[pg], late); go('sn', pg === 9 ? 1 : 0, late); go('ice', pg === 8 ? 1 : 0, late); go('pile', pg === 7 ? 1 : 0, late);
  go('W', WIND[pg], 0.1); go('A', AMP[pg], 0.5); go('t0', TIDE[pg], 0.22); go('lamp', L, 0.4); go('lit', L, 0.25); s.td = s.t0 + 1.3 * Math.sin(t * TAU / 46);
  s.cx += dt * (1.1 + 5 * s.W * s.W); s.cs += dt * 6.5; Q0 = by(PER); s.q += dt / Q0;
  s.sun += clamp(((T3 === 0 ? 20 : T3 === 1 ? 37.5 : 54) - s.sun) * 0.5, -3, 3) * dt; s.moon += clamp(((T3 === 2 ? MY : -14) - s.moon) * 0.5, -5, 5) * dt;
  var sf = s.sfr || (s.sfr = STORMF.make({ id: 'toriishore', x0: 0, x1: 128, y1: HZ + 1, top: 1, base: 25, ground: HZ, size: 'wide', free: [4, 62], light: 1, from: -1, levels: 5, haze: 0, tint: 0.4 })); STORMF.step(sf, w[10], t); s.fa = sf.flash;
}
W3.add({ id: 'toriishore', name: 'Torii Shore', how: 'A huge red gate that always stands in the sea, close by. The tide climbs its legs and sinks again past the barnacles; swell after swell comes in from the horizon, lifts through the gate and slides up the beach as a sheet of foam, and every fourth one bursts on the pillars. Behind it lie islets and a small shrine on a rock, in front an empty moored boat, a leaning old pine and a stone lantern on the steps. At dusk the sun goes down inside the gate, at night the moon lays a road beside it and paper lanterns drift past. Fog leaves only the top beam, a downpour drives the tide up the steps, snow lies on beams and ropes, storm waves break right through the gate',
  ev: [{ id: 'geese', mean: 900, dur: 12, ok: function (z) { return z.day && !z.storm && !z.rain; }, draw: function (e) { for (var i = 0; i < 5; i++) ebird(Math.round(-6 + e.p * 150 - Math.abs(i - 2) * 6), Math.round(26 - e.p * 8 + (i - 2) * 3), Math.floor(e.tt * 2 + i * 0.6) % 2, '#38508c', 1); } }],
  draw: function (c, o) {
    var k = wk(c, o), i, a, h, x, u;
    pg = PGS[o.page]; s = c.st.tori2; dt = k.dt;
    if (pg === undefined) pg = o.wx === 'storm' ? 11 : o.wx === 'rain' ? 5 : o.wx === 'snow' ? 9 : o.wind >= (s && s.kd === 2 ? 16 : 20) ? 2 : o.wx === 'cloudy' ? 3 : 0;
    T3 = o.tod === 'night' ? 2 : o.tod === 'dusk' ? 1 : 0; if (!s) setup(c);
    s.t += dt; s.now++; t = s.t;
    if (s.kd !== pg) { s.wr = pg < 2 && (s.kd >= 5 && s.kd <= 8 || s.wr) ? 1 : 0; s.tk = E; if (s.kd > 1 || pg > 1) s.bt = E; } s.tk += dt; s.bt += dt; s.kd = pg; s.th = T3;
    for (i = 0; i < 12; i++) { s.v[i] += ((i === pg ? 1 : 0) - s.v[i]) * (1 - Math.exp(-dt * 0.27)); s.mv[i] = clamp(s.mv[i] + (i === pg ? dt : -dt) / 9, 0, 1); s.r[i] = clamp(s.r[i] + (i === pg ? (s.tk > 3 ? dt / 8 : 0) : -dt / 8), 0, 1); }
    w = share(s.v); r = s.r; for (i = 0; i < 3; i++) s.hv[i] = clamp(s.hv[i] + (i === T3 ? dt : -dt) / 10, 0, 1); h = share(s.hv); wd = h[0]; wu = h[1]; wn = h[2];
    mixing(h); ik = P.ik; low = P.lo; snow = P.sn; fo = P.fo; fs = P.fs; GX = [];
    sunV = wu * by([1, 0.95, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0]); moonV = wn * by([1, 0.9, 0.95, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
    ease(); palette();
    yW = rn(49 - s.td); u = lift(87, 49.5); for (x = 0; x < W; x++) WL[x] = rn(49.2 - s.td - u * 0.8 + 0.5 * Math.sin(x * 0.3 + t * 1.1)) + (x < 63 || x > 111 ? -1 : 0);
    bg = rows([[0, P.s0], [13, P.s1], [27, P.s2], [40, P.s3]]); sea = rows([[HZ, P.w0], [49, P.w1], [61, P.w2]]); tones();
    skyFill(); heavens(); land(); surface(); road(); mirror(); skin(); walls(HZ, 48); shrine(); walls(48, 49.6); gate(); rope(); onGate(); collars(); bursts(); heron(); fog(); walls(49.6, 53); lanterns(); walls(53, 64);
    beach(); boat(); steps(); flood(); wisps(); lantern(); pine(); slide(); blown();
    a = w[1] * (0.4 * wd + 0.36 * wn + 0.3 * wu); if (a > 0.02) shade(a);
    for (i = 0; i < GX.length; i++) glo(GX[i][0], GX[i][1], GX[i][2], GX[i][3], GX[i][4]);
    fall();
  } });
})(Math);

/* ================= 9 Koi Pond ================= */
W3.add({ id: 'koipond', name: 'Koi Pond', how: 'Koi glide beneath lily pads and stir slow rings; rain dapples the pond, wind drifts the pads, snow settles on them and floating lanterns glow at night', softDim: true,
  ev: [
    { id: 'leaf', mean: 600, dur: 18, night: true, draw: function (e) { var p = e.p, a = env(p, 0.08, 0.9), f = clamp(p / 0.35, 0, 1), x = Math.round(p < 0.35 ? 92 - f * 34 + Math.sin(e.tt * 1.4) * 4 : 58 + Math.sin(0.35 * 18 * 1.4) * 4 - (p - 0.35) * 14), y = Math.round(p < 0.35 ? 8 + f * 26 : 34 + (p - 0.35) * 6), g;
      for (var i = 0; i < 2; i++) { g = (p - 0.36 - i * 0.08) * 4; if (g > 0 && g < 1) ering(58 + 2, 36, 2 + g * 11, 2 + g * 11, '#f0fbf4', 0.7 * (1 - g)); }
      esp(['...##', '.#o##', '#oo#.', '###..', 's....'], { '#': '#f08a30', o: '#ffc860', s: '#8a2c4c' }, x, y, false, a); } },
    { id: 'gulp', mean: 700, dur: 8, night: true, draw: function (e, q) { var a = env(e.p, 0.12, 0.7), i; for (i = 0; i < 3; i++) { var g = e.p * 1.5 - i * 0.22; if (g > 0 && g < 1) ering(72, 46, 2 + g * 15, 2 + g * 15, '#f0fbf4', 0.75 * (1 - g)); } if (e.p < 0.6) { er(70, 44, 5, 4, '#f06a3c', a); er(71, 43, 3, 6, '#f06a3c', a); er(71, 45, 3, 2, '#5a2c4c', a); } } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), s = wst(c, k, function (s) {
      s.f = [[0.4, 1, 0, 27, 13, 80, 27], [2.9, 0.85, 1, 38, 12, 72, 46], [5.4, 1.1, 3, 29, 13, 50, 32]].map(function (a) { return { p: a[0] * 4, v: a[1], c: a[2], rx: a[3], ry: a[4], cx: a[5], cy: a[6], ph: a[0] }; });
      s.pd = [[12, 36, 9, 0.6], [27, 45, 6, 2.4], [3, 52, 8, 4], [108, 19, 10, 2.6], [122, 32, 8, 1.8], [92, 9, 6, 5], [124, 8, 7, 2.6], [66, 62, 6, 5], [120, 58, 10, 3.6]]; s.rg = []; s.ra2 = 0;
    }), i, j, x, y, R = s.R, R2 = s.R2 || (s.R2 = new Uint8Array(N)), fr = s.n = (s.n || 0) + 1, ik = inkOf(k), pi = Math.PI;
    rowsFill(ramp([[0, T(k, '#3a84a8', '#6a3f8c', '#122a6c')], [30, T(k, '#58acb4', '#b4587e', '#1f4488')], [63, T(k, '#3c8cac', '#7a4690', '#163474')]]), 0, H);
    /* sky lying on the water: broad soft shapes */
    var sk = T(k, '#8accc8', '#ff9a7c', '#3560a4'); for (i = 0; i < 5; i++) { var bx = ((i * 37 + s.wa * 1.6) % 170) - 34, by = 8 + i * 12, bl = 26 + (i * 9) % 20; for (j = 0; j < 4; j++) sp(bx + Math.sin(j + s.wa * 0.6 + i) * 2 + (j === 0 || j === 3 ? 5 : 0), by + j, bl - (j === 0 || j === 3 ? 10 : 0), sk, 0.42); }
    /* overcast lies on the water as big soft cloud reflections */
    if (k.cv > 0.02) { var gw = wxC(k, OC[1]); for (y = 0; y < H; y++) sp(0, y, W, gw, 0.34 * k.cv + 0.08 * k.rn); if (k.rn < 0.9) { var c0 = ramp([[0, wxC(k, CT)], [24, wxC(k, CB)]]), c1 = wxC(k, CB); for (i = 0; i < 5; i++) cldDraw(CLB[i], ((i * 47 + s.cx * (0.8 + (i % 2) * 0.3)) % 232) - 100, [2, 20, 40, 10, 32][i] + Math.sin(s.wa * 0.5 + i) * 1.5, c0, c1, c0, 0.62 * k.cv * (1 - k.rn)); } }
    /* koi */
    function koi(f, sh) {
      var ey = null, LN = 24, pts = sh ? [] : f.pts, p = f.p, lx, ly, q, n = 0, st = 0.014;
      function at(p) { return [f.cx + f.rx * Math.sin(p * 0.9 + f.ph), f.cy + f.ry * Math.sin(p * 1.37 + f.ph * 2.1)]; }
      if (sh) { q = at(p); lx = q[0]; ly = q[1]; pts.push(q); f.pts = pts; } while (pts.length < LN && n++ < 260) { p -= st; q = at(p); if ((q[0] - lx) * (q[0] - lx) + (q[1] - ly) * (q[1] - ly) >= 1) { pts.push(q); lx = q[0]; ly = q[1]; } }
      for (j = pts.length - 1; j >= 0; j--) {
        var a = pts[Math.max(0, j - 1)], b = pts[Math.min(pts.length - 1, j + 1)], dx = a[0] - b[0], dy = a[1] - b[1], d = Math.sqrt(dx * dx + dy * dy) || 1, nx = -dy / d, ny = dx / d, u = Math.sin(j * 0.36 - s.ra * 2.4 * f.v + f.ph) * j * 0.075, cx = pts[j][0] + nx * u, cy = pts[j][1] + ny * u;
        var w = j < 7 ? 2.1 + j * 0.27 : j < 19 ? 4 - (j - 7) * 0.235 : 1.1;
        if (sh) { if (j % 2 === 0) rd(R, cx + 2, cy + 3, w, 1); continue; }
        var base = 2 + f.c * 3;
        if (j === 7 || j === 8 || j === 9) { rd(R, cx + nx * (w + 1.2), cy + ny * (w + 1.2), 1.7, base + 2); rd(R, cx - nx * (w + 1.2), cy - ny * (w + 1.2), 1.7, base + 2); }
        if (j > 19) { var t2 = (j - 19) * 0.75; rd(R, cx + nx * t2, cy + ny * t2, 1.3, base + 2); rd(R, cx - nx * t2, cy - ny * t2, 1.3, base + 2); continue; }
        rd(R, cx, cy, w, base); if (j === 3) ey = [cx + nx * 1.6, cy + ny * 1.6, cx - nx * 1.6, cy - ny * 1.6];
      }
      if (!sh) for (j = 18; j >= 0; j--) { var on = f.c === 0 ? (j > 2 && j < 7) || (j > 10 && j < 15) : f.c === 1 ? j > 3 && j < 16 && j !== 10 : f.c === 2 ? j < 5 || (j > 9 && j < 13) : false; if (on) { a = pts[Math.max(0, j - 1)]; b = pts[Math.min(pts.length - 1, j + 1)]; dx = a[0] - b[0]; dy = a[1] - b[1]; d = Math.sqrt(dx * dx + dy * dy) || 1; u = Math.sin(j * 0.36 - s.ra * 2.4 * f.v + f.ph) * j * 0.075; rd(R, pts[j][0] - dy / d * u, pts[j][1] + dx / d * u, (j < 7 ? 1.4 + j * 0.24 : 3 - (j - 7) * 0.2), base + 1, base); } }
      if (ey) { rset(R, ey[0], ey[1], 14); rset(R, ey[2], ey[3], 14); }
    }
    for (i = 0; i < s.f.length; i++) s.f[i].p += k.dt * 0.15 * s.f[i].v * (k.snow ? 0.6 : 1);
    if (fr % 2) { clr0(R); s.f.forEach(function (f) { koi(f, true); }); s.f.forEach(function (f) { koi(f, false); }); }
    var wh = T(k, '#fff8ec', '#ffe4d4', '#c2cdf2', 0.75), or = T(k, '#f0502c', '#f8482c', '#dc5a58', 0.8), fin = T(k, '#ffd6bc', '#ffb494', '#8a98d8', 0.6), go = T(k, '#ffc648', '#ffc050', '#d8a458', 0.8), sw = T(k, '#3a86a4', '#844680', '#13296a');
    blit(R, [0, sw, wh, or, fin, or, mix(or, '#ff9a50', 0.45), fin, wh, T(k, '#3c5494', '#4c2c6c', '#26357c', 0.5), fin, go, go, mix(go, wh, 0.5), ik], [0, 0, ik, 0, 0, ik, 0, 0, ik, 0, 0, ik, 0, 0, 0]);
    /* rings */
    s.ra2 += k.dt * (k.rain ? (k.storm ? 52 : 34) : k.snow ? 0.2 : 0.6); if (s.ra2 > 1) { s.ra2 -= 1; if (s.rg.length < 64) s.rg.push({ x: rR(2, 126), y: rR(4, 60), a: 0, m: k.rain ? rR(4, 9 + 3 * k.stm) : rR(9, 15) }); }
    var rc = T(k, '#e4f8f0', '#ffd8c4', '#8cacec', 0.6);
    for (i = s.rg.length - 1; i >= 0; i--) { var g = s.rg[i]; g.a += k.dt * (k.rain ? 0.75 : 0.3); if (g.a >= 1) { s.rg.splice(i, 1); continue; } ering(g.x, g.y, g.a * g.m, g.a * g.m, rc, (k.rain ? 1 : 0.8) * (1 - g.a * g.a)); if (!k.rain && g.a > 0.3) ering(g.x, g.y, (g.a - 0.3) * g.m, (g.a - 0.3) * g.m, rc, 0.6 * (1 - g.a)); }
    /* pads over everything, notch and veins */
    R = R2;
    if (!s.pt) s.pt = s.pd.map(function (p, n) {
      var r = p[2], an = p[3], l = [], xx, yy, ux, uy, d, da, m = Math.ceil(r);
      for (yy = -m; yy < m; yy++) for (xx = -m; xx < m; xx++) { ux = xx + 0.5; uy = yy + 0.5; d = Math.sqrt(ux * ux + uy * uy); if (d > r) continue; da = Math.abs(((Math.atan2(uy, ux) - an) % TAU + TAU + pi) % TAU - pi); if (da < 0.34 && d > 0.8) continue; l.push([xx, yy, 7 + (n % 2) * 2 + (d < r * 0.62 && (Math.floor((da + 0.2) / 0.63) % 2) ? 1 : 0)]); }
      return l;
    });
    if (fr < 2 || fr % 2 === 0) { clr0(R); s.pd.forEach(function (p, n) {
      var cx = Math.round(p[0] + Math.sin(s.wa * 0.5 + n * 1.3) * (0.8 + k.wf * 2)), cy = Math.round(p[1] + Math.cos(s.wa * 0.4 + n) * (0.6 + k.wf)), l = s.pt[n], m;
      rd(R, cx + 1.5, cy + 2.5, p[2], 5);
      for (m = 0; m < l.length; m++) { var xx = cx + l[m][0], yy = cy + l[m][1]; if (xx >= 0 && yy >= 0 && xx < W && yy < H) R[yy * W + xx] = l[m][2]; }
    }); }
    var p1 = T(k, '#6cc08c', '#c0687c', '#2a6a94'), p2 = T(k, '#4aa088', '#8c4678', '#1f4e84'), sn = snowC(k), q1 = k.sa * 0.85;
    blit(R, [0, 0, 0, 0, 0, sw, 0, mix(p2, sn, q1), mix(p1, sn, q1), mix(p1, sn, q1 * 0.8), mix(p2, sn, q1 * 0.8)], [0, 0, 0, 0, 0, 0, 0, ik, 0, ik, 0]);
    /* lotus on the two largest */
    var l1 = T(k, '#ffdfe4', '#ffc8c0', '#c0b4ec', 0.7), l2 = T(k, '#f08aa4', '#f06a88', '#8a74cc', 0.7);
    [[108, 18, 3], [11, 35, 0]].forEach(function (p) { x = Math.round(p[0] + Math.sin(s.wa * 0.5 + p[2] * 1.3) * (0.8 + k.wf * 2)); y = Math.round(p[1] + Math.cos(s.wa * 0.4 + p[2]) * (0.6 + k.wf)); sprite(['...pp...', '.p.ww.p.', 'pwwwwwwp', '.wwyyww.', 'pwwyywwp', '.pwwwwp.', '..p..p..'], { p: l2, w: l1, y: '#ffd060' }, x - 4, y - 3); });
    /* floating lanterns */
    if (k.lights) [[62, 20, 0], [100, 40, 2], [46, 55, 4]].forEach(function (p) { x = Math.round(p[0] + Math.sin(s.wa * 0.25 + p[2]) * 5); y = Math.round(p[1] + Math.cos(s.wa * 0.2 + p[2]) * 3); glow(x + 2, y + 2, 9, '#ff8c38', 0.45); rect(x, y, 5, 5, '#d85848'); rect(x + 1, y + 1, 3, 3, '#ffe8a8'); });
    if (k.rn > 0.05) wbRain(k, s, H, k.storm ? 100 : 60); if (k.snw > 0.05) wbSnow(k, s, 60);
  } });

/* ================= 10 Maple Gorge ================= */
W3.add({ id: 'maplegorge', name: 'Maple Gorge', how: 'White falls pour through a gorge of red maples and leaves ride the current; rain swells the water, wind strips more leaves, snow caps the ledges, a tea hut lights up',
  ev: [
    { id: 'deer', mean: 700, dur: 30, ok: function (q) { return !q.storm; }, draw: function (e, q) { var p = e.p, x = Math.round(p < 0.25 ? lerp(24, 40, p / 0.25) : p > 0.8 ? lerp(40, 24, (p - 0.8) / 0.2) : 40), y = 42, a = env(p, 0.1, 0.9), b = q.night ? '#a08ac0' : '#f0b070', dn = p > 0.35 && p < 0.65, l = (p < 0.25 || p > 0.8) && Math.floor(e.tt * 2) % 2; er(x, y - 5, 8, 4, b, a); er(x + 1 + l, y - 1, 1, 4, b, a); er(x + 6 - l, y - 1, 1, 4, b, a); er(x - 1, y - 6, 1, 2, '#ffffff', a); if (dn) { er(x + 8, y - 3, 2, 3, b, a); er(x + 9, y, 3, 2, b, a); } else { er(x + 7, y - 8, 2, 4, b, a); er(x + 8, y - 10, 4, 2, b, a); er(x + 8, y - 13, 1, 3, '#fbe6c0', a); er(x + 10, y - 13, 1, 2, '#fbe6c0', a); } er(x + 2, y - 4, 1, 1, '#fff4dc', a); er(x + 5, y - 4, 1, 1, '#fff4dc', a); } },
    { id: 'gust', mean: 600, dur: 11, draw: function (e, q) { for (var i = 0; i < 22; i++) { var u = e.p * 1.5 - hsh(i) * 0.45; if (u < 0 || u > 1) continue; var x = 94 - u * 88 + hsh(i * 5) * 8, y = 20 + hsh(i * 3) * 18 + Math.sin(u * 7 + i) * 5 + u * 14, f = Math.sin(e.tt * 2 + i) > 0; if (x > 94) continue; er(Math.round(x), Math.round(y), f ? 2 : 1, f ? 1 : 2, q.night ? '#d06a78' : i % 3 ? '#f0522c' : '#ffb040', env(e.p, 0.08, 0.85)); } } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), s = wst(c, k, function (s) {
      var M = s.M = new Uint8Array(N), T2 = s.T = new Uint8Array(N), i, x, y, r = rng(12); s.fw = 0; s.lf = [];
      /* walls: 1 left, 2 right; 3/4 cut facets, 5 ledge tops */
      fp(M, [[-2, -2], [50, -2], [54, 4], [63, 9], [66, 13], [65, 24], [66, 34], [64, 46], [52, 46], [40, 45], [20, 50], [-2, 54]], 1);
      fp(M, [[130, -2], [94, -2], [91, 5], [84, 9], [81, 13], [82, 26], [81, 36], [84, 46], [96, 47], [112, 52], [130, 56]], 2);
      fp(M, [[63, 9], [54, 4], [48, 14], [54, 24], [50, 34], [56, 46], [64, 46], [66, 34], [65, 24], [66, 13]], 3, 1); fp(M, [[30, -2], [38, -2], [36, 14], [40, 26], [34, 44], [28, 46], [32, 26], [27, 12]], 3, 1); fp(M, [[8, 4], [14, 0], [16, 20], [12, 34], [16, 50], [8, 52], [6, 30]], 3, 1);
      fp(M, [[81, 13], [84, 9], [91, 5], [96, 15], [91, 26], [95, 38], [88, 46], [84, 46], [81, 36], [82, 26]], 4, 2); fp(M, [[108, 8], [115, 6], [112, 24], [118, 38], [112, 52], [106, 50], [110, 36], [105, 22]], 4, 2);
      fp(M, [[-2, 42], [22, 41], [50, 43], [54, 46], [40, 47], [20, 51], [-2, 56]], 5); fp(M, [[88, 46], [106, 44], [130, 46], [130, 58], [112, 53]], 5);
      /* boulders in the race */
      rd(M, 62, 48, 4.5, 6, undefined, 3); rd(M, 87, 49, 5, 6, undefined, 3.2); rd(M, 101, 58, 6, 6, undefined, 3.4);
      /* maples: lobed masses over dark trunks */
      stroke(T2, curve([[122, 48], [118, 36], [108, 28], [98, 24]]), 4, 2, 1); stroke(T2, curve([[118, 38], [124, 26], [116, 14]]), 3, 2, 1); stroke(T2, curve([[24, 48], [27, 38], [36, 32], [46, 32]]), 4, 2, 1); stroke(T2, curve([[26, 42], [18, 34], [10, 32]]), 3, 2, 1);
      function mass(cx, cy, w, h, n) {
        var j, a, d; for (j = 0; j < n; j++) { a = (j + r() * 0.5) / n * TAU; rd(T2, cx + Math.cos(a) * w * 0.66, cy + Math.sin(a) * h * 0.66, w * (0.26 + r() * 0.14), 2, undefined, h * (0.28 + r() * 0.16)); } rd(T2, cx, cy, w * 0.78, 2, undefined, h * 0.78);
        for (j = 0; j < n * 3; j++) { a = r() * TAU; d = 0.98 + r() * 0.12; x = cx + Math.cos(a) * w * d; y = cy + Math.sin(a) * h * d; rrect(T2, x - 1, y, 3, 1, 2); rset(T2, x, y - 1, 2); }
        for (j = 0; j < n * 1.3; j++) { a = r() * TAU; d = Math.sqrt(r()) * 0.72; x = cx + Math.cos(a) * w * d - 1; y = cy + Math.sin(a) * h * d - 1.5; rd(T2, x, y, 2.6 + r() * 1.6, 3, 2, 1.7 + r()); if (r() > 0.45) rd(T2, x + 0.5, y - 0.6, 1.7, 4, 3, 1.1); }
      }
      mass(106, 21, 14, 8, 11); mass(124, 22, 13, 12, 11); mass(94, 30, 8, 4.5, 7); mass(119, 38, 9, 5, 8);
      mass(8, 30, 15, 10, 11); mass(30, 27, 13, 7.5, 10); mass(47, 32, 9, 5, 8);
      /* a spray close to the eye, bottom right */
      mass(124, 62, 15, 7, 10); mass(108, 66, 9, 4, 7);
      for (i = 0; i < 28; i++) s.lf.push({ u: i / 28, l: hsh(i * 3) * 1.6 - 0.8, c: i % 3 });
    }), i, x, y, ik = inkOf(k), sn = snowC(k);
    s.fw += k.dt * (21 + 8 * k.rn);
    wbSky(k, 26, ['#4a96c8', '#bfe0dc', '#fdf0d4'], ['#5a3c94', '#f07a70', '#ffd894'], ['#0f1a52', '#28468e', '#7898d8']);
    if (k.nightF > 0.05) wbStars(k, 0, 16, 40, 9);
    /* far ridge in the notch */
    var rg = T(k, '#8ab8c4', '#c8688a', '#3a5ca4'); for (x = 48; x < 98; x++) { y = Math.round(13 - 4 * Math.exp(-Math.pow((x - 66) / 7, 2)) + 2 * Math.sin(x * 0.2)); vl(x, y, 20, rg); }
    /* river spreading toward us */
    rowsFill(ramp([[44, T(k, '#8cd0d0', '#f0948c', '#4a74bc')], [52, T(k, '#4a9cbc', '#94528e', '#264c98')], [63, T(k, '#2f70ac', '#543c8a', '#142c70')]]), 44, H);
    var fo = T(k, '#fbfcf4', '#ffe8d8', '#c4d4f8', 0.7), bl = T(k, '#7cb8dc', '#dc8aa4', '#5a7ccc', 0.5), b2 = T(k, '#c4e4ec', '#f8c8c4', '#90aae6', 0.5);
    for (i = 0; i < 26; i++) { var u = ((s.fw * 0.0095 + i / 26) % 1), yy = 46 + u * u * 18, sx = 73 + (hsh(i * 3) - 0.5) * 2 * (8 + u * 62); sp(sx - 3 - u * 6, yy, Math.round(5 + u * 12), i % 2 ? fo : bl, 0.55 * Math.min(1, u * 6)); }
    /* falls: a broad white sheet with blue cut lines running down it */
    for (x = 62; x < 86; x++) { var cl = x >> 1, hh = hsh(cl * 3.7), o0 = ((cl * 0.618) % 1) * 22 - s.fw; for (y = 13; y < 47; y++) { var ph = (((y + o0) % 22) + 22) % 22, cc = ph < (cl % 2 ? 12 : 4) ? bl : ph < (cl % 2 ? 14 : 6) ? b2 : fo, ii = (y * W + x) * 3; fb[ii] = cc[0]; fb[ii + 1] = cc[1]; fb[ii + 2] = cc[2]; } }
    hl(63, 12, 21, fo); hl(63, 11, 21, bl);
    var ra = T(k, '#8a9cc4', '#7a4a88', '#2c4084'), rb = T(k, '#7a90b8', '#6a3c7c', '#263a7c');
    blit(s.M, [0, ra, rb, T(k, '#647cae', '#5a3074', '#1d2e6c'), T(k, '#a4b4d0', '#a05c8c', '#3c549a'), mix(T(k, '#74b49c', '#a8587c', '#2a5c88'), sn, clamp(k.sa * 1.3, 0, 0.95)), mix(T(k, '#8494b4', '#74467c', '#33488a'), sn, k.sa * 0.6)], [0, ik, ik, 0, 0, 0, ik]);
    /* spray */
    var pu = Math.sin(s.ra * 0.8) * 0.8; for (i = 0; i < 6; i++) wbDisc(Math.round(62 + i * 4.2), 46 + (i % 2), 3 + ((i * 2) % 3) * 0.6 + (i % 2 ? pu : -pu) * 0.5, fo, 0.85);
    wbMist(k, s, 38, 40, 70, 4);
    /* low cloud caught on the rim of the gorge */
    wbClouds(k, s, -13, 1);
    /* hut */
    rect(100, 40, 9, 5, T(k, '#f4dcb8', '#f0a884', '#6a6cac')); for (i = 0; i < 4; i++) hl(101 - i, 36 + i, 7 + i * 2, k.sa > 0.3 ? sn : T(k, '#7a5a80', '#54305c', '#2a2e68')); rect(102, 41, 3, 3, k.lights ? '#ffdc90' : ik); if (k.lights) glow(103, 42, 7, '#ff9040', 0.42);
    var r1 = T(k, '#c83238', '#b02048', '#6a2c68', 0.55), r2 = T(k, '#ec5230', '#f04a30', '#a8405e', 0.6), r3 = T(k, '#ff9c4c', '#ffa04c', '#d87068', 0.6);
    blit(s.T, [0, T(k, '#5c4674', '#40204c', '#1c1c50'), r1, mix(r2, sn, k.sa * 0.45), mix(r3, sn, k.sa * 0.9)], [0, 0, T(k, '#8a2848', '#6c1844', '#3a1c54', 0.5), 0, 0]);
    /* leaves on the current and a few in the air */
    for (i = 0; i < s.lf.length; i++) { var q = s.lf[i]; q.u += k.dt * (0.1 + 0.04 * k.rn) * (0.45 + q.u); if (q.u > 1) { q.u = 0; q.l = hsh(i + s.ra) * 1.6 - 0.8; } if (q.u < 0.2) continue; y = Math.round(47 + Math.pow(q.u, 1.4) * 17); x = Math.round(74 + q.l * (8 + q.u * 62) + Math.sin(s.ra * 0.7 + i * 2) * 1.5); var id = s.M[clamp(y, 0, 63) * W + clamp(x, 0, 127)]; if (!id) { rect(x, y, q.u > 0.45 ? 3 : 2, 1, [r2, r3, r1][q.c]); rect(x + (q.u > 0.45 ? 1 : 0), y - 1, 1, 1, [r2, r3, r1][q.c]); } }
    var na = 14 + Math.round(k.wf * 20); for (i = 0; i < na; i++) { var f = (s.ra * (0.07 + hsh(i) * 0.03) + hsh(i * 9)) % 1; x = 122 - hsh(i * 5) * 78 - f * (6 + k.wf * 40) + Math.sin(s.ra * 0.9 + i) * 3; y = 26 + f * 32; rect(Math.round(x), Math.round(y), 2, i % 3 ? 1 : 2, i % 2 ? r2 : r3); }
    wbRings(k, s, 16, 118, 49, 62, 12, fo);
    wbWeather(k, s);
  } });
