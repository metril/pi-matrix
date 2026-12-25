/* tiny: miniature worlds in close-up. Fast local primitives, helpers, then ten worlds. */
var Math = globalThis.Math, SAVE = new Uint8Array(W * H * 3);
function mix(a, b, t) { if (typeof a === 'string') a = C(a); if (typeof b === 'string') b = C(b); return [(a[0] + (b[0] - a[0]) * t + 0.5) | 0, (a[1] + (b[1] - a[1]) * t + 0.5) | 0, (a[2] + (b[2] - a[2]) * t + 0.5) | 0]; }
function span(x0, x1, y, c, a) {
  if (y < clip.y0 || y >= clip.y1) return; if (x0 < clip.x0) x0 = clip.x0; if (x1 > clip.x1) x1 = clip.x1;
  var i = (y * W + x0) * 3, e = (y * W + x1) * 3, r = c[0], g = c[1], b = c[2];
  if (a >= 1) for (; i < e; i += 3) { fb[i] = r; fb[i + 1] = g; fb[i + 2] = b; }
  else for (; i < e; i += 3) { fb[i] = fb[i] + (r - fb[i]) * a + 0.5; fb[i + 1] = fb[i + 1] + (g - fb[i + 1]) * a + 0.5; fb[i + 2] = fb[i + 2] + (b - fb[i + 2]) * a + 0.5; }
}
function px(x, y, c, a) { if (a === undefined) a = 1; if (!(a > 0)) return; x = (x + 512 | 0) - 512; if (typeof c === 'string') c = C(c); if (x < clip.x0 || x >= clip.x1) return; span(x, x + 1, (y + 512 | 0) - 512, c, a); }
function rect(x, y, w, h, c, a) { if (a === undefined) a = 1; if (!(a > 0)) return; x = (x + 512 | 0) - 512; y = (y + 512 | 0) - 512; if (typeof c === 'string') c = C(c); w = Math.ceil(w); for (var j = 0; j < h; j++) span(x, x + w, y + j, c, a); }
function hl(x, y, w, c, a) { rect(x, y, w, 1, c, a); }
function vl(x, y, h, c, a) { rect(x, y, 1, h, c, a); }
function addpx(x, y, c, a) {
  x = (x + 512 | 0) - 512; y = (y + 512 | 0) - 512; if (x < clip.x0 || x >= clip.x1 || y < clip.y0 || y >= clip.y1) return;
  if (typeof c === 'string') c = C(c); var i = (y * W + x) * 3, v;
  v = fb[i] + c[0] * a; fb[i] = v > 255 ? 255 : v; v = fb[i + 1] + c[1] * a; fb[i + 1] = v > 255 ? 255 : v; v = fb[i + 2] + c[2] * a; fb[i + 2] = v > 255 ? 255 : v;
}
function hsh(n) { n = Math.sin(n * 127.1 + 311.7) * 43758.5453; return n - Math.floor(n); }
function line(x0, y0, x1, y1, c, a) { x0 = Math.round(x0); y0 = Math.round(y0); x1 = Math.round(x1); y1 = Math.round(y1); var n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1), i; if (typeof c === 'string') c = C(c); for (i = 0; i <= n; i++) px(x0 + (x1 - x0) * i / n + 0.5, y0 + (y1 - y0) * i / n + 0.5, c, a); }
/* frame context: wk plus smoothed lamp level, ambient light and accumulators, state in c.st.tiny */
function fr(c, o) {
  var k = wk(c, o), S = c.st.tiny, lt = o.lights || k.storm ? 1 : k.rain ? 0.8 : 0;
  if (!S) S = c.st.tiny = { la: lt, cl: k.cloudy ? 1 : 0, wet: k.rain ? 1 : 0, wh: k.snow ? 1 : 0, st: k.storm ? 1 : 0, m: 0, r: 0, f: 0, g: 0 };
  var q = 1 - Math.exp(-k.dt * 0.9);
  S.la += (lt - S.la) * q; S.cl += ((k.cloudy ? 1 : 0) - S.cl) * q; S.wet += ((k.rain ? 1 : 0) - S.wet) * q; S.wh += ((k.snow ? 1 : 0) - S.wh) * q; S.st += ((k.storm ? 1 : 0) - S.st) * q;
  S.m += k.dt * (0.8 + k.wf * 1.3); S.r += k.dt * (52 + k.wf * 30); S.f += k.dt * (6 + k.wf * 9); S.g += k.dt * (0.8 + k.wf * 4);
  k.S = S; k.la = S.la; k.cl = S.cl; k.sun = 1 - S.cl;
  var g = 1 - 0.08 * S.cl - 0.07 * S.wet - 0.13 * S.st + 0.05 * S.wh;
  k.A = [t3n(k, 1, 1, 0.6) * g, t3n(k, 1, 0.8, 0.5) * (g - 0.045 * S.cl), t3n(k, 1, 0.78, 0.84) * (g + 0.06 * S.cl)];
  return k;
}
/* pick a colour by weather: cloudy, rain, storm, snow; each a day/dusk/night triple */
function wcol(k, c, r, s, w) { var S = k.S, q = t3(k, c[0], c[1], c[2]); if (S.wet > 0.01) q = mix(q, t3(k, r[0], r[1], r[2]), S.wet); if (S.st > 0.01) q = mix(q, t3(k, s[0], s[1], s[2]), S.st); if (S.wh > 0.01) q = mix(q, t3(k, w[0], w[1], w[2]), S.wh); return q; }
/* room light goes flat and cool under cloud, dim in rain, dark in storm */
function dull(k, x, y, w, h) { if (k.cl > 0.01) rect(x, y, w, h, wcol(k, ['#9fb2da', '#7a6a98', '#2a3260'], ['#7690c4', '#5a5688', '#202a54'], ['#4c62a0', '#40396c', '#161e44'], ['#d0def2', '#a08cb0', '#485486']), k.cl * (0.5 + 0.12 * k.S.wet + 0.08 * k.S.st)); }
/* scenery colour that dulls with the weather */
function g3(k, d, u, n) { var q = t3(k, d, u, n); return k.cl > 0.01 ? mix(q, wcol(k, ['#93a9c8', '#806e98', '#2c3664'], ['#6c84ac', '#605880', '#222c54'], ['#465688', '#423c68', '#182044'], ['#dce6f4', '#b8a0b8', '#5c689c']), k.cl * (0.34 + 0.12 * k.S.wet + 0.1 * k.S.st)) : q; }
function box(x, y, w, h) { var o = [clip.x0, clip.y0, clip.x1, clip.y1]; clip.x0 = Math.max(o[0], x); clip.y0 = Math.max(o[1], y); clip.x1 = Math.min(o[2], x + w); clip.y1 = Math.min(o[3], y + h); return o; }
function unbox(o) { clip.x0 = o[0]; clip.y0 = o[1]; clip.x1 = o[2]; clip.y1 = o[3]; }
/* overcast painted over a clear sky: dull ramp and two drifting decks with puffy undersides */
function overcast(k, x, y, w, h) {
  var a = k.cl, S = k.S; if (a < 0.02) return; var o = box(x, y, w, h), i, L, n = 7;
  var c0 = wcol(k, ['#a4b2cc', '#86789e', '#2e3764'], ['#8593af', '#665f86', '#252d56'], ['#66708e', '#4e466c', '#1c2248'], ['#c0cbdd', '#a090ae', '#424b78']), c1 = wcol(k, ['#cdd5e4', '#c89cac', '#444c7c'], ['#a9b6ca', '#957c94', '#343c68'], ['#8d9ab0', '#775e7e', '#2c3460'], ['#e2e8f1', '#d0b0bc', '#5c6490']);
  for (i = 0; i < n; i++) rect(x, y + Math.round(i * h / n), w, Math.round((i + 1) * h / n) - Math.round(i * h / n), mix(c0, c1, (i + 0.5) / n), a);
  var z = clamp(h / 50, 0.6, 1.1), st = 12 * z;
  var lit = wcol(k, ['#eef2f8', '#d8b0c0', '#5a6496'], ['#b4c0d4', '#9c84a4', '#48517e'], ['#7c87a4', '#6c5c84', '#363e6c'], ['#fbfcff', '#e4ccd8', '#7882ac']), mid = wcol(k, ['#d4dbe8', '#b890ac', '#4a5486'], ['#97a5be', '#806e94', '#3a4370'], ['#5e6888', '#544872', '#2a3058'], ['#e4eaf4', '#c8a8bc', '#626c9a']), dk = wcol(k, ['#8d9cba', '#76668e', '#323b6a'], ['#66758f', '#544e74', '#262e56'], ['#3f4868', '#383058', '#171c3e'], ['#aab8d0', '#9484a4', '#474f7e']);
  for (L = 0; L < 2; L++) {
    var d = k.dr * (L ? 1.5 : 0.8) * z, sh = Math.floor(d / st), off = d - sh * st, by = y + h * (L ? 0.14 : 0.33) * (1 + 0.25 * S.st), m = Math.ceil(w / st) + 3, P5 = [];
    for (i = 0; i < m; i++) { var id = i - sh + L * 50; P5.push(x - st + i * st + off, by + (hsh(id * 5.3) - 0.5) * 6 * z, (6.4 + 3 * hsh(id * 3.1)) * z); }
    for (i = 0; i < P5.length; i += 3) ell(P5[i], P5[i + 1] + 2 * z, P5[i + 2] * 1.15, P5[i + 2] * 0.72, dk, a);
    rect(x, y, w, by - y, L ? mid : lit, a);
    for (i = 0; i < P5.length; i += 3) ell(P5[i], P5[i + 1], P5[i + 2] * 1.1, P5[i + 2] * 0.66, L ? mid : lit, a);
    for (i = 0; i < P5.length; i += 3) ell(P5[i] - z, P5[i + 1] - 1.6 * z, P5[i + 2] * 0.62, P5[i + 2] * 0.3, L ? lit : mix(lit, '#ffffff', 0.25), a * 0.8);
    if (k.fl > 0.02) pool(x + (k.s.lx / W) * w, by, 17 * z, L ? '#c8d0ff' : '#e8ecff', 0.26 * k.fl);
  }
  unbox(o);
}
/* water beading and running down a pane */
function glass(k, x, y, w, h, n) { var a = k.S.wet, i; if (a < 0.05) return; var o = box(x, y, w, h); for (i = 0; i < n; i++) { var u = (k.S.r * 0.0045 * (0.5 + hsh(i * 2.3)) + hsh(i * 7.7)) % 1.15, xx = x + hsh(i * 4.1) * w + Math.round(Math.sin(u * 8 + i)), yy = y + u * h, l = 6 + hsh(i) * 7; vl(xx, yy - l, l, '#f0f8ff', 0.3 * a); rect(xx, yy, 2, 2, '#ffffff', 0.75 * a); } unbox(o); }
/* drops bursting on surfaces: flat list x,y */
function splash(k, p) { var a = k.S.wet, i; if (a < 0.05) return; for (i = 0; i < p.length; i += 2) { var u = (k.t * (1.1 + 0.3 * hsh(i)) + hsh(i * 3)) % 1; if (u < 0.4) { px(p[i] - 1 - u * 4, p[i + 1] - 1 - u * 3, '#f4faff', a * 0.9); px(p[i] + 1 + u * 4, p[i + 1] - 1 - u * 3, '#f4faff', a * 0.9); } } }
function ringlet(k, x, y, rx, ry, i, a) { var u = (k.t * 0.8 + i * 0.37) % 1, b; for (b = 0; b < 14; b++) px(x + Math.cos(b * TAU / 14) * rx * u, y + Math.sin(b * TAU / 14) * ry * u, '#f0faff', a * (1 - u)); }
function t3w(k) { return k.el >= 0.12 ? [smooth01(k.el, 0.12, 0.66), 0] : [0, smooth01(-k.el, -0.12, 0.36)]; }
function t3n(k, d, u, n) { var w = k.w3 || (k.w3 = t3w(k)); return u + (d - u) * w[0] + (n - u) * w[1]; }
function t3(k, d, u, n) { var w = k.w3 || (k.w3 = t3w(k)); return w[0] > 0 ? mix(u, d, w[0]) : mix(u, n, w[1]); }
/* object colour under the ambient light; em 0-1 keeps it self-lit */
function lc(k, col, em) { var a = k.A, e = em || 0; col = C(col); return [Math.min(255, Math.round(col[0] * (a[0] + (1 - a[0]) * e))), Math.min(255, Math.round(col[1] * (a[1] + (1 - a[1]) * e))), Math.min(255, Math.round(col[2] * (a[2] + (1 - a[2]) * e)))]; }
function ell(cx, cy, rx, ry, col, a) {
  a = a === undefined ? 1 : a; col = C(col);
  var m = Math.min(rx, ry), x, y, x0 = Math.floor(cx - rx - 1), x1 = Math.ceil(cx + rx + 1), y0 = Math.floor(cy - ry - 1), y1 = Math.ceil(cy + ry + 1);
  for (y = y0; y <= y1; y++) for (x = x0; x <= x1; x++) { var u = (x + 0.5 - cx) / rx, v = (y + 0.5 - cy) / ry, d = (1 - Math.sqrt(u * u + v * v)) * m + 0.5; if (d > 0) px(x, y, col, d >= 1 ? a : d * a); }
}
function cap(x0, y0, x1, y1, w, col, a) {
  a = a === undefined ? 1 : a; col = C(col);
  var dx = x1 - x0, dy = y1 - y0, L2 = dx * dx + dy * dy || 1, h = w / 2, x, y;
  var xa = Math.floor(Math.min(x0, x1) - h - 1), xb = Math.ceil(Math.max(x0, x1) + h + 1), ya = Math.floor(Math.min(y0, y1) - h - 1), yb = Math.ceil(Math.max(y0, y1) + h + 1);
  for (y = ya; y <= yb; y++) for (x = xa; x <= xb; x++) { var qx = x + 0.5 - x0, qy = y + 0.5 - y0, t = clamp((qx * dx + qy * dy) / L2, 0, 1), ex = qx - dx * t, ey = qy - dy * t, d = h + 0.5 - Math.sqrt(ex * ex + ey * ey); if (d > 0) px(x, y, col, d >= 1 ? a : d * a); }
}
function poly(p, col, a) {
  var i, j, x, y, ya = 99, yb = -99; col = C(col);
  for (i = 0; i < p.length; i++) { ya = Math.min(ya, p[i][1]); yb = Math.max(yb, p[i][1]); }
  for (y = Math.max(0, Math.floor(ya)); y <= Math.min(H - 1, Math.ceil(yb)); y++) {
    var xs = [], cy = y + 0.5;
    for (i = 0, j = p.length - 1; i < p.length; j = i++) if ((p[i][1] > cy) !== (p[j][1] > cy)) xs.push((p[j][0] - p[i][0]) * (cy - p[i][1]) / (p[j][1] - p[i][1]) + p[i][0]);
    xs.sort(function (m, n) { return m - n; });
    for (i = 0; i + 1 < xs.length; i += 2) for (x = Math.ceil(xs[i] - 0.5); x < xs[i + 1] - 0.5; x++) px(x, y, col, a);
  }
}
/* soft additive light pool */
function pool(cx, cy, r, col, a) {
  if (a < 0.02) return; col = C(col); var x, y, d;
  for (y = Math.floor(cy - r); y <= cy + r; y++) for (x = Math.floor(cx - r); x <= cx + r; x++) { d = 1 - ((x - cx) * (x - cx) + (y - cy) * (y - cy)) / (r * r); if (d > 0) addpx(x, y, col, a * d * d); }
}
function bands(x, y, w, h, a, b, c2, n) { for (var i = 0; i < n; i++) { var t = (i + 0.5) / n, y0 = Math.round(i * h / n), y1 = Math.round((i + 1) * h / n); rect(x, y + y0, w, y1 - y0, t < 0.5 ? mix(a, b, t * 2) : mix(b, c2, t * 2 - 1)); } }
function save() { SAVE.set(fb); }
/* put the saved picture back wherever mask is low: clips everything painted since save() */
function cutTo(m) { for (var p = 0, i = 0; p < W * H; p++, i += 3) { var a = m[p]; if (a >= 1) continue; fb[i] = SAVE[i] + (fb[i] - SAVE[i]) * a; fb[i + 1] = SAVE[i + 1] + (fb[i + 1] - SAVE[i + 1]) * a; fb[i + 2] = SAVE[i + 2] + (fb[i + 2] - SAVE[i + 2]) * a; } }
function mkMask(f) { var m = new Float32Array(W * H), x, y; for (y = 0; y < H; y++) for (x = 0; x < W; x++) m[y * W + x] = clamp(f(x + 0.5, y + 0.5) + 0.5, 0, 1); return m; }
/* light every pixel of a thin shell just inside a mask: glass edge */
function mkEdge(f, w) { var out = [], x, y; for (y = 0; y < H; y++) for (x = 0; x < W; x++) { var d = f(x + 0.5, y + 0.5), a = clamp(1 - Math.abs(d - w / 2) / (w / 2 + 0.5), 0, 1); if (a > 0.05) out.push(x, y, a); } return out; }
function edge(E, col, a) { for (var i = 0; i < E.length; i += 3) px(E[i], E[i + 1], col, E[i + 2] * a); }
function rbox(x, y, cx, cy, hw, hh, r) { var qx = Math.abs(x - cx) - hw + r, qy = Math.abs(y - cy) - hh + r; return r - Math.sqrt(Math.max(qx, 0) * Math.max(qx, 0) + Math.max(qy, 0) * Math.max(qy, 0)) - Math.min(Math.max(qx, qy), 0); }
/* small sky: gradient, stars, sun or moon, clouds */
function sky(k, x, y, w, h, bx, by, br, nc) {
  var s = k.sky, i, g = s, clear = k.sun;
  bands(x, y, w, h, g[0], g[1], g[2], 7);
  if (k.el < 0.1) for (i = 0; i < w * h / 90; i++) px(x + hsh(i + 5) * w, y + hsh(i * 3 + 1) * h * 0.8, '#e6e8ff', clamp((0.08 - k.el) * 3, 0, 1) * clear * (0.45 + 0.4 * Math.sin(k.t * 0.7 + i)));
  if (br) {
    if (k.sunA > 0.02) { pool(bx, by, br * 2.4, '#ffb040', 0.3 * k.sunA * clear); ell(bx, by, br, br, t3(k, '#fff0a0', '#ffc05a', '#ffc05a'), k.sunA * clear); }
    if (k.sunA < 0.98) { ell(bx, by, br, br, '#f4ecd0', (1 - k.sunA) * clear); ell(bx + br * 0.55, by - br * 0.3, br * 0.8, br * 0.8, g[0], (1 - k.sunA) * 0.85 * clear); }
  }
  var cc = t3(k, '#ffffff', '#ffb8a8', '#6472b0');
  if (clear > 0.02) for (i = 0; i < (nc || 2); i++) { var sp = w + 30, cx = x - 14 + (hsh(i * 7 + 2) * sp + k.dr * (0.5 + 0.25 * (i % 3))) % sp, cy = y + h * (0.16 + 0.36 * hsh(i * 5 + 3)), z = Math.min(1, 0.55 + h / 90); ell(cx, cy, 8 * z, 2.6 * z, cc, 0.9 * clear); ell(cx - 2 * z, cy - 2 * z, 4 * z, 3 * z, cc, 0.9 * clear); ell(cx + 3.4 * z, cy - 1, 3 * z, 2.4 * z, cc, 0.9 * clear); }
  overcast(k, x, y, w, h);
}
/* rain or snow confined to a box */
function fall(k, x, y, w, h, n, big) {
  var S = k.S, i, j, a, yy, xx, sl = 0.1 + k.wf * 0.75, o = box(x, y, w, h), c1 = t3(k, '#ffffff', '#ffeef0', '#cfe0ff');
  if (S.wet > 0.05) for (i = 0; i < n; i++) { var near = i % 3 === 0, l = near ? 5 : 4; yy = (hsh(i * 3.7) * (h + 8) + S.r * (near ? 1.15 : 0.9)) % (h + 8); xx = (hsh(i * 5.3 + 1) * w + yy * sl + w * 4) % (w + 6); a = (near ? 0.95 : 0.6) * S.wet; for (j = 0; j < l; j++) px(x + xx - j * sl, y + yy - j, c1, a * (1 - j * 0.14)); }
  if (S.wh > 0.05) for (i = 0; i < n * 1.2; i++) { yy = (hsh(i * 3.7) * h + S.f * (0.8 + 0.6 * hsh(i * 9.1))) % h; xx = (hsh(i * 5.3 + 1) * w + S.f * k.wf * 1.4 + Math.sin(k.t * 0.8 + i) * 2 + w) % w; if (i % 5 < 2) rect(x + xx, y + yy, 2, 2, '#ffffff', S.wh); else px(x + xx, y + yy, '#ffffff', S.wh); }
  unbox(o);
}
/* slanted patch of window light on a wall; rain runs down it as soft shadow */
function patch(k, x, y, w, h, sk, a) {
  var col = t3(k, '#fff6d8', '#ffb27a', '#8fa4f0'), i, j, r = a * t3n(k, 1, 0.9, 0.5) * (1 - 0.85 * k.cl); if (r < 0.01) return;
  for (j = 0; j < h; j++) for (i = 0; i < w; i++) { if (Math.abs(i - w / 2) < 1.5 || Math.abs(j - h / 2) < 1.5) continue; var v = 1; if (k.S.wet > 0.05) { var l = hsh(Math.floor(i / 2) * 7.3), u = (j / h * 1.4 - k.S.r * 0.011 * (0.5 + l) + l * 9) % 1; if (u < 0) u += 1; if (u < 0.35 && l > 0.35) v = 1 - 0.6 * k.S.wet; } px(x + i - Math.round(j * sk), y + j, col, r * v); }
}
/* sprite centred on cx,cy with horizontal scale sx (-1..1): turning creatures */
function spr(rows, pal, cx, cy, sx, a) {
  var h = rows.length, w = rows[0].length, n = Math.max(1, Math.round(w * Math.abs(sx))), i, j;
  for (j = 0; j < h; j++) for (i = 0; i < n; i++) { var u = Math.min(w - 1, Math.floor((i + 0.5) / n * w)), ch = rows[j].charAt(sx < 0 ? w - 1 - u : u); if (ch !== '.' && pal[ch]) px(Math.round(cx - n / 2) + i, Math.round(cy - h / 2) + j, pal[ch], a); }
}
function lcp(k, p, em) { var o = {}, q; for (q in p) o[q] = lc(k, p[q], em); return o; }

/* ---------------- 1 terrarium ---------------- */
var jarF = function (x, y) { var b = rbox(x, y, 77, 36, 40, 25, 15), n = rbox(x, y, 77, 12, 27, 8, 3); return Math.max(b, n); };
var JAR = mkMask(jarF), JARE = mkEdge(jarF, 2);
var JFR = (function () { var o = [], x, y; for (y = 0; y < H; y++) for (x = 0; x < W; x++) { var d = jarF(x + 0.5, y + 0.5), v = 7.5 + 3.5 * Math.sin(x * 0.55 + y * 0.3) * Math.sin(y * 0.5 - x * 0.2); if (d > 0 && d < v) o.push(x, y, 0.85 * Math.min(1, (v - d) / 5)); } return o; })();
var SNAIL = ['.....ssss.....e.e', '...ssSSSSs....b.b', '..sSSssssSs...b.b', '..sSsSSSsSs..bbbb', '..sSsSssSSs..bbbb', '..sSSssSSSs.bbbb.', '...sSSSSSs.bbbb..', '.bbbbbbbbbbbbb...', 'bbbbbbbbbbbbb....'];
function mossY(x) { return 43 + 4 * Math.sin((x - 30) * 0.062) - 5.5 * Math.exp(-Math.pow((x - 98) / 9, 2)) - 4 * Math.exp(-Math.pow((x - 50) / 8, 2)); }
function frond(k, bx, by, ang, len, curl, col, hi, sw) {
  var x = bx, y = by, i, a = ang;
  for (i = 0; i < len; i++) {
    a = ang + curl * i / len + sw * i / len; x += Math.cos(a); y += Math.sin(a);
    px(x, y, hi);
    if (i > 3 && i % 2 === 0) { var l = 5.5 * Math.sin(PI * Math.min(1, (len - i + 2) / len)) * 0.95 + 0.6, nx = -Math.sin(a), ny = Math.cos(a), fx = Math.cos(a) * 0.5, fy = Math.sin(a) * 0.5; line(x, y, x + (nx + fx) * l, y + (ny + fy) * l, col); line(x, y, x + (-nx + fx) * l, y + (-ny + fy) * l, hi); }
  }
}
W3.add({ id: 'terrarium', name: 'Terrarium', how: 'A snail crosses the moss while mist rises and drips fall; rain and snow fall inside the jar, wind stirs the ferns, fairy lights glow',
  ev: [ { id: 'rainbow', mean: 700, dur: 16, ok: function (q) { return !q.night; } }, { id: 'sprout', mean: 1100, dur: 26, night: true } ],
  draw: function (c, o) {
    var k = fr(c, o), S = k.S, t = k.t, x, y, i, e;
    bands(0, 0, W, 55, t3(k, '#f3cfc0', '#b9688c', '#30305e'), t3(k, '#f6dccb', '#d98088', '#383868'), t3(k, '#fae8d6', '#f0a088', '#444078'), 6);
    patch(k, 14, 6, 26, 40, 0.25, 0.5); dull(k, 0, 0, W, 55);
    rect(0, 55, W, 9, g3(k, '#c98a86', '#8f4a70', '#2c2a58')); hl(0, 55, W, g3(k, '#e8b4a8', '#c87088', '#484680'));
    ell(77, 61, 44, 2.4, t3(k, '#a86c78', '#6a3a66', '#1e1e46'), 0.8);
    /* cork */
    save();
    rect(52, 1, 50, 5, lc(k, '#e8ae78')); hl(52, 1, 50, lc(k, '#ffd0a0')); hl(52, 5, 50, lc(k, '#c0806a'));
    save();
    bands(30, 4, 94, 42, t3(k, '#c9f0e4', '#f2b8a8', '#2c5a80'), t3(k, '#d8f6e2', '#ffd0ae', '#2f6a86'), t3(k, '#ecfbdc', '#ffe2b8', '#3c7a8a'), 6);
    if (k.cl > 0.01) rect(30, 4, 94, 46, wcol(k, ['#c2d2dc', '#b898ac', '#4a5c86'], ['#90a8bc', '#7c7094', '#2c4470'], ['#64789a', '#544c78', '#1e2c5c'], ['#dcebf6', '#c8b0c4', '#5c70a0']), k.cl * 0.82);
    /* back ferns */
    var fw = clamp(k.sa * 1.3, 0, 1) * 0.75, sn7 = lc(k, '#f4faff'), fd = mix(lc(k, '#3f9f80'), sn7, fw * 0.6), fh = mix(lc(k, '#6cc49a'), sn7, fw), f2 = mix(lc(k, '#2f9a58'), sn7, fw * 0.6), f3 = mix(lc(k, '#8bdc6a'), sn7, fw), sw = Math.sin(S.g) * (0.12 + k.wf * 0.4) + S.st * 0.35;
    frond(k, 58, 44, -1.9, 24, -0.9, fd, fh, sw); frond(k, 92, 42, -1.3, 27, 0.9, fd, fh, sw); frond(k, 74, 46, -1.75, 26, -0.5, fd, fh, sw * 0.8);
    /* a young fern uncoils, stands, and folds away again */
    var uf = (t % 38) / 38, ug = smooth01(uf, 0.02, 0.42) * (1 - smooth01(uf, 0.8, 0.98)); if (ug > 0.05) frond(k, 84, 45, -1.5, Math.round(4 + 17 * ug), 5.2 - 4.5 * ug, lc(k, '#58b860'), mix(lc(k, '#b8ec70'), sn7, fw), sw);
    /* ground: moss, plum soil, pebbles */
    var ms = [lc(k, '#a8e060'), lc(k, '#6cc458'), lc(k, '#45a860')], so = lc(k, '#8a4a68'), s2 = lc(k, '#a86078'), sn = clamp(k.sa * 1.4, 0, 1);
    for (x = 36; x < 119; x++) { var my = Math.floor(mossY(x) + (hsh(x >> 1) > 0.5 ? 0 : 1)); for (y = my; y < 62; y++) { var d = y - my; px(x, y, d < 2 ? mix(ms[0], sn7, sn) : d < 5 ? mix(ms[1], sn7, sn * 0.75) : y < 51 + Math.sin(x * 0.16) ? ms[2] : y < 56 ? so : s2); } }
    for (i = 0; i < 17; i++) ell(40 + i * 4.7, 57.5 + (i % 2) * 1.6, 2.7, 1.9, lc(k, ['#d6e4ea', '#9cc4d0', '#f0c8b8', '#b8a8d8'][i % 4]));
    /* low ferns, behind the toadstools so their stalks stay plain */
    frond(k, 113, 50, -1.75, 14, -0.7, f2, f3, sw); frond(k, 42, 50, -1.15, 19, 1.0, f2, f3, sw);
    /* mushrooms */
    [[101, 38, 1], [107, 41, 0.7], [47, 40, 0.8]].forEach(function (m, j) { var mx = m[0], yy = m[1], z = m[2]; cap(mx, yy, mx, yy - 6 * z, 2.2 * z + 0.4, lc(k, '#fff0dc')); ell(mx, yy - 7 * z, 5 * z, 3 * z, lc(k, '#f05a50', S.la * 0.6)); rect(mx - 5 * z, yy - 6 * z + 0.5, 10 * z, 2, lc(k, '#fff0dc'), 0); px(mx - 2 * z, yy - 8 * z, '#fff4e8'); px(mx + 2 * z, yy - 7 * z, '#fff4e8'); if (S.la > 0.05) pool(mx, yy - 5 * z, 8 * z, '#ff9a50', 0.35 * S.la); });
    e = evOf(c, 'sprout'); if (e) { var g = smooth01(e.p, 0, 0.4) * (1 - smooth01(e.p, 0.88, 1)), b = smooth01(e.p, 0.35, 0.6) * (1 - smooth01(e.p, 0.8, 0.95)); cap(88, 42, 88 + g, 42 - 17 * g, 1.6, lc(k, '#6cc458')); if (g > 0.4) { ell(85, 36, 2.6 * g, 1.2, ms[0]); ell(91, 33, 2.6 * g, 1.2, ms[0]); } for (i = 0; i < 6; i++) ell(89 + Math.cos(i * TAU / 6 + 0.4) * 3.2 * b, 25 + Math.sin(i * TAU / 6 + 0.4) * 3.2 * b, 2.2 * b + 0.1, 2.2 * b + 0.1, lc(k, '#ff8ac0', 0.4), b); if (b > 0.2) ell(89, 25, 1.8, 1.8, '#ffe070', b); }
    /* snail patrols the moss */
    var sp = (S.sn = (S.sn === undefined ? 0.28 : S.sn) + k.dt * 0.034) % 2, u = sp < 1 ? sp : 2 - sp, sx = 54 + 32 * u, dir = clamp(Math.sin(sp * PI) * 9, -1, 1), sy = mossY(sx) - 3.6 + (Math.sin(t * 1.4) > 0.6 ? 0 : 0);
    if (Math.abs(dir) < 0.35) dir = dir < 0 ? -0.35 : 0.35;
    spr(SNAIL, lcp(k, { s: '#d8506a', S: '#ffc890', b: '#ffe6a8', e: '#5a3060' }, k.nightF * 0.55 + k.cl * 0.4 * (1 - k.nightF)), sx, sy, dir);
    /* puddles in the hollows */
    if (S.wet > 0.05) [[73, 49, 9], [58, 51, 6]].forEach(function (q, i) { ell(q[0], q[1], q[2], 2, t3(k, '#a8dcf0', '#d8a8c0', '#6a94d0'), S.wet); ringlet(k, q[0] - 2, q[1], q[2] * 0.8, 1.8, i, S.wet); ringlet(k, q[0] + 3, q[1], q[2] * 0.6, 1.5, i + 1.5, S.wet); });
    /* mist cycle: rises for half of 36 s, thins as the drips fall */
    var mc = (t % 36) / 36, md = clamp(Math.max(smooth01(mc, 0.05, 0.3) * (1 - smooth01(mc, 0.5, 0.75)), S.wet * 0.75, k.haze * 0.9) + 0.12, 0, 1), mcz = t3(k, '#ffffff', '#fff0e4', '#a4c4e4');
    for (i = 0; i < 6; i++) { var mx = 36 + (hsh(i + 2) * 90 + k.dr * (0.8 + 0.2 * i)) % 90, yy = 37 - i * 3.4 - 5 * mc; ell(mx, yy, 17, 2.8, mcz, 0.36 * md * k.sun); }
    /* cloudy: a rolling mist bank fills the jar; rain and storm: one real cloud under the lid */
    var j, bk = k.cl * (1 - S.wet) * (1 - 0.6 * S.wh); if (bk > 0.02) for (j = 0; j < 3; j++) for (i = 0; i < 8; i++) { mx = 28 + ((i * 13 + hsh(i + j * 9) * 8 + k.dr * (1.5 + j * 0.9) * (j === 1 ? -1 : 1)) % 104 + 104) % 104; ell(mx, 17 + j * 10 + hsh(i * 3 + j) * 4, 12, 5.5, t3(k, ['#f4f8fc', '#e2eaf2', '#f4f8fc'][j], ['#ead0d8', '#d4b4c8', '#ead0d8'][j], ['#8c9cc8', '#7484b8', '#8898c4'][j]), bk * (j === 2 ? 0.42 : 0.72)); }
    if (S.wet > 0.02) { var c7 = mix(t3(k, '#f0f4fa', '#e0bccc', '#8494c4'), t3(k, '#66739a', '#645684', '#3c4678'), S.st), c8 = mix(t3(k, '#a4b2cc', '#9c80a4', '#5a689c'), t3(k, '#38426c', '#3a325c', '#1c2450'), S.st); for (j = 0; j < 2; j++) for (i = 0; i < 8; i++) { var qx = 48 + i * 8.6 + 3 * Math.sin(t * 0.35 + i * 0.4), qr = 6 + 3 * hsh(i * 2.7 + 1) + S.st * 1.6; ell(qx, 15 + (i % 2) * 2 + (j ? 0 : 2.6), qr * 1.15, qr * 0.72, j ? c7 : c8, S.wet); } for (i = 0; i < 6; i++) ell(52 + i * 10 + 3 * Math.sin(t * 0.35 + i * 0.5), 12.5 + (i % 2) * 2, 4.6, 2, mix(c7, '#ffffff', 0.35 - 0.15 * S.st), S.wet); if (k.fl > 0.02) pool(60 + k.s.lx * 0.3, 16, 20, '#c8d4ff', 0.36 * k.fl); }
    fall(k, 38, 20 - 12 * S.wh, 78, 30 + 12 * S.wh, 46, 1); splash(k, [50, 40, 66, 46, 80, 48, 92, 41, 104, 40]);
    /* beads run down the inside of the glass */
    for (i = 0; i < 4; i++) { var gu = (t * (0.07 + 0.02 * i) + i * 0.29) % 1.2; if (gu < 1) { var gx = [47, 66, 90, 108][i], gy2 = 20 + gu * gu * 30; vl(gx, gy2 - 6, 6, '#ffffff', 0.35); rect(gx, gy2, 2, 2, '#ffffff', 0.85); } }
    for (i = 0; i < 4; i++) { var dp = (t * 0.22 + i * 0.27) % 1, dx = [60, 86, 97, 72][i], gy = mossY(dx); if (dp < 0.55) { px(dx, 8, '#f4ffff'); px(dx, 8 + (dp > 0.3 ? 1 : 0), '#f4ffff'); } else { var fy = 9 + Math.pow((dp - 0.55) / 0.3, 2) * (gy - 9); if (fy < gy) { px(dx, fy, '#ffffff'); px(dx, fy - 1, '#c8ecff', 0.8); } else if (dp < 0.95) { px(dx - 2, gy - 1, '#ffffff', 0.7); px(dx + 2, gy - 1, '#ffffff', 0.7); } } }
    /* fairy lights */
    for (i = 0; i < 7; i++) { var lx = 46 + i * 10.4, ly = 17 + 5 * Math.sin(i / 6 * PI) + (i % 2); if (i < 6) line(lx, ly - 1, lx + 10.4, 16 + 5 * Math.sin((i + 1) / 6 * PI) + ((i + 1) % 2), lc(k, '#4f9080'), 0.6 * S.la); if (S.la > 0.03) { pool(lx, ly, 6, '#ffb050', 0.5 * S.la); rect(lx - 0.5, ly, 2, 2, '#ffe8a8', S.la); } }
    e = evOf(c, 'rainbow'); if (e) { var ra = env(e.p, 0.3, 0.7) * 0.6; ['#ff6a78', '#ffb050', '#ffec70', '#68dc88', '#58b0ff', '#a080f0'].forEach(function (q, j) { arc(80, 46, 28 - j, -PI, 0, q, ra, 1); }); }
    cutTo(JAR);
    /* frost creeps in from the rim */
    if (S.wh > 0.02) for (i = 0; i < JFR.length; i += 3) px(JFR[i], JFR[i + 1], t3(k, '#ffffff', '#ffeaf0', '#b0c8f4'), JFR[i + 2] * S.wh);
    edge(JARE, t3(k, '#ffffff', '#ffe8dc', '#8ab0dc'), 0.75);
    cap(42.5, 27, 42.5, 40, 2.2, '#ffffff', t3n(k, 0.75, 0.6, 0.3)); px(42, 44, '#ffffff', 0.5); vl(111, 25, 9, '#ffffff', t3n(k, 0.5, 0.4, 0.2));
  } });

/* ---------------- 2 snow globe ---------------- */
var glF = function (x, y) { var dx = x - 81, dy = y - 29; return 28 - Math.sqrt(dx * dx + dy * dy); };
var GLB = mkMask(glF), GLBE = mkEdge(glF, 2.2);
function house(k, x, y, w, h, rh, wall, roof, snow, win) {
  var i; rect(x, y - h, w, h, lc(k, wall)); rect(x + w - 2, y - h, 2, h, lc(k, scl(wall, 0.84)));
  for (i = 0; i <= rh; i++) { var ov = Math.round((w / 2 + 1.5) * i / rh); hl(Math.round(x + w / 2 - ov), y - h - rh + i, ov * 2, i < rh * (0.35 + 0.5 * snow) && snow > 0.05 ? mix(lc(k, roof), lc(k, '#f4f8ff', 0.2), snow) : lc(k, roof)); }
  for (i = 0; i < win.length; i++) { var wx = x + win[i][0], wy = y - h + win[i][1]; rect(wx, wy, 2, win[i][2] || 2, mix(lc(k, '#5a6a9a'), '#ffd878', k.la)); if (k.la > 0.05) pool(wx + 1, wy + 1, 5, '#ff9a40', 0.3 * k.la); }
}
W3.add({ id: 'snowglobe', name: 'Snow Globe', how: 'Flakes swirl round a tiny village and settle, then stir again; snow and wind whip them up, rain falls as sleet, lights warm the windows and a candle',
  ev: [ { id: 'comet', mean: 700, dur: 7, night: true, ok: function (q) { return !q.day; } }, { id: 'balloon', mean: 900, dur: 24, ok: function (q) { return !q.night; } } ],
  draw: function (c, o) {
    var k = fr(c, o), S = k.S, t = k.t, i, x, y, e;
    bands(0, 0, W, 57, t3(k, '#8fc6d8', '#6a4a98', '#262a62'), t3(k, '#a9d6dc', '#a85a98', '#30306c'), t3(k, '#cde8e0', '#e08090', '#453a78'), 7);
    dull(k, 0, 0, W, 57);
    /* out-of-focus lights */
    var bk = ['#ffc870', '#ff9a90', '#a0c8ff', '#ffe0a0'];
    for (i = 0; i < 11; i++) { var bx = [6, 20, 36, 47, 116, 124, 110, 30, 12, 119, 48][i], by = [30, 22, 31, 21, 20, 34, 47, 42, 44, 50, 46][i], br = 3 + (i * 7) % 4; ell(bx, by + Math.sin(t * 0.2 + i) * 0.8, br, br, t3(k, '#ffffff', bk[i % 4], bk[i % 4]), t3n(k, 0.22, 0.2, 0.08) + S.la * 0.16); }
    rect(0, 57, W, 7, g3(k, '#e39a8e', '#a04a78', '#3a2c62')); hl(0, 57, W, g3(k, '#ffc4b0', '#d87090', '#5a4684'));
    /* candle */
    rect(22, 41, 7, 16, lc(k, '#fff0e0', S.la * 0.5)); rect(27, 41, 2, 16, lc(k, '#e8b8b0', S.la * 0.4)); rect(18, 55, 15, 3, lc(k, '#e8b04a')); vl(25, 39, 2, lc(k, '#7a5070'));
    if (S.la > 0.03) { var fx = Math.sin(t * 1.7) * 0.5; pool(25.5, 35, 15, '#ff9a40', 0.42 * S.la); ell(25.6 + fx * 0.6, 35.5, 1.8, 3.6, '#ffb040', S.la); ell(25.6, 36.8, 1, 1.9, '#fff4c0', S.la); }
    /* base */
    for (y = 0; y < 11; y++) { var hw = 21 + Math.round(y * 0.5); hl(81 - hw, 53 + y, hw * 2, lc(k, y < 2 ? '#ffd27a' : y > 8 ? '#a83c58' : '#d8506a')); hl(81 - hw + 3, 53 + y, 5, lc(k, y < 2 ? '#fff0b0' : '#f07a88')); }
    rect(72, 57, 18, 4, lc(k, '#ffd27a')); rect(74, 58, 14, 2, lc(k, '#c88a50'));
    save();
    sky(k, 53, 1, 57, 44, 93, 13, 4, 1);
    /* distant hill and village */
    for (x = 53; x < 110; x++) { var h1 = 33 + 1.4 * Math.sin(x * 0.11 + 1), h2 = 43 + 0.006 * (x - 81) * (x - 81); vl(x, h1 - 1, 27, lc(k, '#dcebfb', 0.1)); }
    /* horse and sleigh jog along the ridge */
    var sl = (t / 11 + 0.3) % 2, sd = sl < 1 ? 1 : -1, sx = sd > 0 ? 48 + sl * 66 : 114 - (sl - 1) * 66, sb = 1 - S.wet, rg = Math.round(33 + 1.4 * Math.sin(sx * 0.11 + 1)), sy = rg - Math.round(Math.abs(Math.sin(t * 5)) * 0.9), ho = lc(k, '#a8526a', 0.15), re = lc(k, '#f04058', 0.25);
    if (sb > 0.02) { rect(sx + (sd > 0 ? 2 : -7), sy - 4, 6, 3, ho, sb); rect(sx + (sd > 0 ? 7 : -8), sy - 7, 2, 4, ho, sb); rect(sx + (sd > 0 ? 8 : -9), sy - 7, 2, 2, ho, sb); vl(sx + (sd > 0 ? 3 : -6), sy - 1, 2, ho, sb); vl(sx + (sd > 0 ? 7 : -3), sy - 1, 2, ho, sb); hl(sx - 3, rg - 3, 6, lc(k, '#7a4a70'), sb); rect(sx + (sd > 0 ? -8 : 3), rg - 5, 6, 3, re, sb); rect(sx + (sd > 0 ? -8 : 7), rg - 7, 2, 3, re, sb); hl(sx + (sd > 0 ? -9 : 2), rg - 1, 8, lc(k, '#ffd070', 0.3), sb); }
    [[59, 41, 11], [101, 42, 12], [106, 44, 9], [71, 38, 8]].forEach(function (p) { pine(p[0], p[1], p[2], lc(k, '#3a9a88'), lc(k, '#e8f4ff'), 0, lc(k, '#e8f4ff', 0.1)); });
    house(k, 77, 43, 8, 13, 9, '#ffe2c0', '#5a78c8', 0.7, [[3, 3, 3]]); vl(81, 18, 4, lc(k, '#ffd27a')); hl(80, 19, 3, lc(k, '#ffd27a'));
    for (x = 53; x < 110; x++) vl(x, Math.round(43 + 0.6 * Math.sin(x * 0.4) - 0.003 * (x - 81) * (x - 81) + 1), 16, lc(k, '#f2f7ff', 0.12));
    house(k, 62, 47, 12, 8, 6, '#f08a78', '#a84a78', 0.75, [[2, 3], [7, 3]]); house(k, 88, 48, 12, 8, 6, '#ffc860', '#d8584a', 0.75, [[2, 3], [7, 3]]);
    /* pond and two skaters, home when it rains or storms */
    ell(81, 51, 14, 3.8, lc(k, '#d4ecfa')); ell(81, 51, 12.8, 3, lc(k, '#7cc4ec')); hl(73, 50, 7, '#ffffff', 0.5); hl(84, 52, 5, '#ffffff', 0.4);
    if (S.wet > 0.05) for (i = 0; i < 3; i++) ringlet(k, 74 + i * 7, 51, 4, 1.4, i, S.wet * (1 - S.st));
    var ska = 1 - S.wet; if (ska > 0.02) [0, 1].map(function (i) { var a = t * (i ? 0.75 : 0.62) + i * 2.6; return [81 + Math.cos(a) * 9.5, 50.6 + Math.sin(a) * 2, -Math.sin(a), i]; }).sort(function (m, n) { return m[1] - n[1]; }).forEach(function (q) { var x = Math.round(q[0]), y = Math.round(q[1]), d = q[2] > 0 ? 1 : -1, cc = lc(k, q[3] ? '#ff5068' : '#2a68d8', 0.35); rect(x - 1, y - 5, 2, 3, cc, ska); hl(x - 3, y - (d > 0 ? 5 : 4), 3, cc, ska); hl(x + 1, y - (d > 0 ? 4 : 5), 2, cc, ska); rect(x - 1, y - 8, 2, 2, lc(k, '#ffd8b8', 0.3), ska); hl(x - 1, y - 8, 2, lc(k, q[3] ? '#8a3a90' : '#ffb830', 0.3), ska); px(x + (d > 0 ? 0 : -1), y - 2, lc(k, '#4a3a70'), ska); px(x + (d > 0 ? 0 : -1), y - 1, lc(k, '#4a3a70'), ska); px(x - d * 2, y - 2, lc(k, '#4a3a70'), ska); });
    vl(77, 42, 6, lc(k, '#5a5080')); if (S.la > 0.03) { pool(77.5, 41, 8, '#ffb050', 0.5 * S.la); } rect(76, 40, 3, 2, mix(lc(k, '#d8c8a0'), '#ffe8a0', S.la));
    e = evOf(c, 'balloon'); if (e) { var zx = 56 + e.p * 50, zy = 11 + 2 * Math.sin(e.p * 7), za = env(e.p, 0.12, 0.88); ell(zx, zy, 5, 5.4, lc(k, '#f05a6a'), za); ell(zx, zy, 1.8, 5.2, lc(k, '#ffe08a'), za); rect(zx - 1, zy + 7, 3, 2, lc(k, '#8a4a70'), za); }
    e = evOf(c, 'comet'); if (e) for (i = 0; i < 14; i++) { var q = e.p * 1.25 - i * 0.02; if (q > 0 && q < 1) ell(56 + q * 48, 8 + q * 12, 1.4 - i * 0.07, 1.4 - i * 0.07, i < 2 ? '#ffffff' : '#ffe0a0', (1 - i / 14) * env(q, 0.1, 0.8)); }
    /* flakes: orbiting field that decays into settling */
    var pw = S.pw === undefined ? (S.pw = 1) : S.pw, ph = t % 15; S.pw = pw += ((ph < 4 ? 1.15 : 0.08) * (1 - 0.8 * k.cl) + S.wh * 0.45 + S.st * 2.1 - pw) * k.dt * 0.8; pw = Math.min(2.3, pw); var nf = Math.round(lerp(lerp(lerp(64, 22, k.cl), 110, S.wh), 150, S.st)), rn = S.wet * (1 - S.st);
    if (!S.fk) { S.fk = []; for (i = 0; i < 150; i++) { var a0 = hsh(i) * TAU, r0 = Math.sqrt(hsh(i * 3)) * 25; S.fk.push([81 + Math.cos(a0) * r0, 27 + Math.sin(a0) * r0, hsh(i * 7)]); } }
    for (i = 0; i < nf; i++) { var f = S.fk[i], dx = f[0] - 81, dy = f[1] - 28; f[0] += (-dy * 0.75 * pw + Math.sin(t * 0.6 + i) * 1.6) * k.dt; f[1] += (dx * 0.6 * pw + (3 + f[2] * 3) * (1.1 - Math.min(1, pw) * 0.75)) * k.dt; dx = f[0] - 81; dy = f[1] - 28; var rr = Math.sqrt(dx * dx + dy * dy);
      if (rr > 26.5 && S.st > 0.3) { var na = rU() * TAU, nr = Math.sqrt(rU()) * 25; f[0] = 81 + Math.cos(na) * nr; f[1] = 28 + Math.sin(na) * nr; } else if (rr > 26.5) { f[0] = 81 + dx / rr * 26; f[1] = 28 + dy / rr * 26; } if (f[1] > 46 + f[2] * 5) { f[2] = rU(); f[0] = 81 + rR(-20, 20); f[1] = 28 - Math.sqrt(Math.max(0, 640 - (f[0] - 81) * (f[0] - 81))) * rR(0.5, 1); }
      var fa = 1 - rn; if (i % 3 === 0) rect(f[0], f[1], 2, 2, '#ffffff', fa * 0.95); else px(f[0], f[1], '#ffffff', fa * 0.95); if (S.st > 0.3) { px(f[0] + dy * 0.05, f[1] - dx * 0.05, '#ffffff', 0.55 * S.st); px(f[0] + dy * 0.1, f[1] - dx * 0.1, '#ffffff', 0.3 * S.st); } }
    if (S.st > 0.02) rect(53, 1, 57, 56, t3(k, '#dfe6f4', '#d8b4c8', '#7484b8'), 0.2 * S.st);
    if (rn > 0.05) { var w0 = S.wet; S.wet = rn; fall(k, 53, 6, 57, 48, 52, 1); S.wet = w0; }
    cutTo(GLB); edge(GLBE, t3(k, '#ffffff', '#ffd8d0', '#90a8e8'), 0.7);
    arc(81, 29, 23, -2.75, -2.1, '#ffffff', t3n(k, 0.75, 0.65, 0.4), 2); rect(98, 45, 2, 2, '#ffffff', 0.35);
  } });

/* ---------------- 3 model railway ---------------- */
/* puffs of the dark cotton cloud, from the middle of its flat base */
var CLOUD = [[-10, -3.4, 3.4], [-4, -5, 4.8], [4, -6.8, 6], [10.5, -4, 3.9], [-2, -2.8, 2.8], [4, -2.8, 2.8]];
/* the desk fan's three wire hoops, as pixel offsets */
var FANR = (function () { var o = []; [[14, 1], [13, 1], [8, 0.6]].forEach(function (q) { for (var j = -15; j <= 15; j++) for (var i = -15; i <= 15; i++) { var d = Math.sqrt(i * i + j * j); if (d <= q[0] + 0.5 && d > q[0] - 0.5) o.push([i, j, q[1]]); } }); return o; })();
var TRK = (function () { var p = [], i, L = 0, n = 2000, cx = 66, cy = 39.5, rx = 53, ry = 14.5, px0 = cx + rx, py0 = cy, out = []; for (i = 1; i <= n; i++) { var a = i / n * TAU, x = cx + rx * Math.cos(a), y = cy + ry * Math.sin(a); L += Math.sqrt((x - px0) * (x - px0) + (y - py0) * (y - py0)); p.push([L, x, y, a]); px0 = x; py0 = y; } var j = 0; for (i = 0; i < Math.floor(L); i++) { while (p[j][0] < i) j++; out.push([p[j][1], p[j][2], p[j][3]]); } return out; })();
var TUN0 = 4.95, TUN1 = 6.1;
function inTun(a) { return a > TUN0 && a < TUN1; }
/* Twelve pictures of one toy layout: the maker brings the weather with household things: watering can, flour sieve, desk fan,
   cotton wool on strings, kettle, shower head, sugar shaker, cup of crushed ice, dark cotton cloud with a tinfoil bolt and a torch held behind it.
   Weights W = [clear, cloudy, rain, snow, storm, windy, partly, fog, downpour, hail, sleet, lightning] ease in about 10 s for sky and light; B follows over 6-20 s for water, snow and growth.
   TDEF lists the maker's things: old ones stop working and are taken away, only then are new ones brought in, and they start working (r) once in place (p = 1).
   CAST walks: people come out from behind a house, go back behind it, or stroll on from one picture into the next. Nobody fades. */
if (W3.strip === undefined) W3.strip = false;
function trkAt(a) { for (var i = 0; i < TRK.length; i++) if (TRK[i][2] >= a) return i; return 0; }
var TPARK = (trkAt(TUN1) + 10) % TRK.length, TLOAD = trkAt(1.62) + 28, TWAIT = trkAt(4.35);
var PAGES = ['clear', 'cloudy', 'rain', 'snow', 'storm', 'windy', 'partly', 'fog', 'downpour', 'hail', 'sleet', 'lightning'], NP = 12, PLIT = [0, 0, 1, 1, 1, 0, 0, 1, 1, 0, 1, 1], PWET = [0, 0, 1, 0, 1, 0, 0, 0, 1, 1, 1, 0], PSUN = [1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0];
/* colour a page falls back to when a list stops short */
var PFB = [0, 1, 2, 3, 4, 0, 0, 0, 2, 0, 0, 4];
function mw(w, cs) { var r = 0, g = 0, b = 0, i, c; for (i = 0; i < NP; i++) if (w[i] > 0.002) { c = cs[i] || cs[PFB[i]]; if (typeof c === 'string') c = C(c); r += c[0] * w[i]; g += c[1] * w[i]; b += c[2] * w[i]; } return [r + 0.5 | 0, g + 0.5 | 0, b + 0.5 | 0]; }
/* a flat-bottomed tuft of cotton wool, one long off-centre swell */
function tuft(k, cx, by, w, h, a) { var d, y, c0 = t3(k, '#ffffff', '#ffd8cc', '#8c98d0'), c1 = t3(k, '#d4e0f4', '#d898b0', '#5c68a8'); for (d = -w / 2; d < w / 2; d++) { var u = d / (w / 2), top = h * Math.pow(1 - u * u, 0.7) * (0.62 + 0.38 * Math.cos((u + 0.3) * 2.3)), e = Math.min(1, (1 - Math.abs(u)) * 5); for (y = 0; y < top; y++) px(cx + d, by - y, y < 1 + top * 0.22 ? c1 : c0, a * e); px(cx + d, by - Math.ceil(top), c0, a * e * 0.45); } }
/* fog between two depths of the board: thick far away, thinning towards its near edge */
function veil(k, y0, y1, a, ph) { if (a < 0.02) return; var c = t3(k, '#dce6ea', '#dcb8bc', '#64749f'), x, y; for (x = 0; x < W; x++) { var m = a * (0.72 + 0.28 * Math.sin(x * 0.045 + ph + 0.8 * Math.sin(x * 0.02 - ph * 0.6))), b = y1 + 1.6 * Math.sin(x * 0.07 - ph); for (y = y0; y < b; y++) px(x, y, c, m * Math.min(1, (b - y) / 7)); } }
var STAG = ['a..a....', '.aa.....', '.bb.....', 'bbb.....', '..bbbbb.', '..bbbbbb', '..bbbbb.', '..b...b.', '..b...b.'];
var STAGW = [STAG, STAG.slice(0, 7).concat(['..b...b.', '.b.b.b.b']), STAG, STAG.slice(0, 7).concat(['..bb.bb.', '...b..b.'])];
var DUCKS = [['....yyy..', '....yky..', '....yyyoo', '....yyy..', 'y.yyyyyy.', 'yyyYYyyy.', 'yyyyyyyy.', '.yyyyyy..'], ['....ww.', '....wko', '....ww.', '....w..', '....w..', 'w..www.', 'wwwwww.', '.wwww..'], ['...gg.', '...gko', 'b..cc.', 'bbBBb.', '.bbbb.']];
/* walking routes: point [x, y] at distance d, null past the end; both ends lie behind a house or off the picture */
function rlen(p) { var L = 0, i; for (i = 1; i < p.length; i++) L += Math.hypot(p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]); return L; }
function route(p, d) { if (d < 0) return null; for (var i = 1; i < p.length; i++) { var a = p[i - 1], b = p[i], L = Math.hypot(b[0] - a[0], b[1] - a[1]); if (d <= L) return [lerp(a[0], b[0], d / L), lerp(a[1], b[1], d / L)]; d -= L; } return null; }
var RDOWN = [[85, 41.2], [76, 41.8], [75, 48], [66, 49], [64, 42.4], [55, 42.2]], RHAIL = [[55, 42.2], [63, 42.4], [64, 48], [74, 48], [76, 41.8], [85, 41.2]], RSL1 = [[55, 42.2], [63, 42.4], [62, 49], [65, 52]], RSL2 = [[72, 52], [79, 51], [84, 46], [92, 45], [92, 41.4], [85, 41.2]], RWIN = [[55, 42.2], [63, 42.4], [66, 48.5], [100, 49], [112, 51], [136, 52]];
var RDK = [71, 90, 100].map(function (x) { return [[54, 41.6], [66, 41.8], [69, 47], [x - 3, 50], [x, 57], [x + 1, 74]]; }), XDK = [71, 90, 100].map(function (x) { return trkAt(Math.acos((x - 66) / 53)); }), XWIN = trkAt(Math.acos(38 / 53));
/* things for the green are set down and lifted off from above on a thread; the thread is drawn up afterwards */
function lower(w, x, f) { if (w < 0.01) return; var q = Math.min(1, w / 0.85), e = 1 - Math.pow(1 - q, 3), d = -Math.round((1 - e) * 62); f(d); var L = d < 0 ? 30 + d : w < 1 ? Math.min(30, Math.round(30 * (1 - w) / 0.15)) : 0; if (L > 0) vl(x, 0, L, '#fff8ee', 0.7); }
/* name, place (t top edge, l left edge, g green), pages, seconds in, seconds out */
var TDEF = [['can', 't', [2, 4], 1.8, 1.6], ['shw', 't', [8], 1.8, 1.5], ['shk', 't', [9], 1.8, 1.5], ['cup', 't', [10], 1.8, 1.5], ['sie', 't', [3], 1.8, 1.5], ['blt', 't', [11], 2, 1.6], ['wol', 't', [6], 3.4, 2.4], ['ket', 'l', [7], 2, 1.8], ['fan', 'l', [4, 5], 2, 1.8],
  ['whl', 'g', [0], 2.6, 2.4], ['tre', 'g', [3], 2.6, 2.4], ['flg', 'g', [5], 2.6, 2.4], ['gol', 'g', [6], 2.6, 2.4], ['man', 'g', [10], 2.6, 2.4], ['cra', 'g', [1], 2.6, 2.4], ['ben', 'g', [9], 2.4, 2.2], ['par', 'g', [4], 2.6, 2.4]];
/* coat, looks, umbrella, home: 0 behind the blue house, 1 and 2 left and right of the yellow one, 3 the pond side of the blue one */
var CAST = [['#e84a6a', [0, '#8a4a30', 2], '#ff5a6a', 0], ['#3a78d8', [1, '#4a3a70', 1], '#ffd040', 1], ['#ff9030', [-1, '#ffe070', 0], '#b070f0', 2], ['#8a50c0', [0, '#f4f0ff', 4], '#40d0c8', 0], ['#e83e58', [1, '#5a3828', 0], 0, 0], ['#3468d8', [0, '#ff9040', 2], 0, 1], ['#38a868', [0, '#ffd040', 5], 0, 2], ['#ffd030', [-1, '#ffd030', 1], 0, 1], ['#a060d0', [0, '#f4f0ff', 6], 0, 0], ['#4a5890', [1, '#384070', 1], 0, 2], ['#ff5068', [-1, '#ffe070', 0], 0, 3], ['#2a68d8', [1, '#ffc040', 1], 0, 3]];
/* who is out in each picture and what they carry; carried things and other clothes are only changed indoors */
var NEED = [{ 0: '', 1: '', 2: '', 3: '' }, { 0: '' }, { 0: '', 1: '', 2: '', 3: '' }, { 2: '', 10: '', 11: '' }, {}, { 1: 'kite', 2: 'chase' }, { 4: 'ball', 5: '', 6: '', 7: 'watch', 8: '' }, { 9: '' }, { 0: 'tray', 7: '' }, { 0: 'bowl', 2: '', 3: 'pan' }, { 0: 'slip', 3: 'wob' }, { 0: '', 1: '', 2: '', 3: '', 6: 'kid' }];
var RUNR = ['#e84a6a', [1, '#5a3828', 2]], LOOK = { kite: ['#3a78d8', [-1, '#7a4a30', 0]], chase: ['#ff9030', [1, '#f4f0ff', 0]], watch: ['#ffb830', [-1, '#7a4a30', 0]], tray: RUNR, bowl: RUNR, slip: RUNR, wob: ['#8a50c0', [0, '#f4f0ff', 5]] };
var RUNS = { tray: 1, bowl: 1, slip: 1, chase: 1 };
/* per home: the step on the street, the corner of the house, the hiding place */
var GATE = [[[64, 48], [63, 42.4], [55, 42.2]], [[75, 48], [76, 41.8], [85, 41.2]], [[92, 46], [92, 41.4], [85, 41.2]], [[41, 42.6], [46, 42.2], [54, 42.2]]];
var STROLL = [[63, 51], [71, 52], [84, 52], [54, 50]], WATCH = [[58, 52], [63, 52], [83, 53], [77, 52], 0, 0, [70, 53]], XCR = { 7: 76, 8: 70 };
/* the owner's hand reaches in from the left edge to (x, y) */
function hand(k, x, y, h) { if (h < 0.02) return; x = Math.round(lerp(-9, x, smooth01(h, 0, 1))); var sl = lc(k, '#48b0a0', 0.2), sd = lc(k, '#2c8088', 0.2), sk = lc(k, '#ffd0a8', 0.25), sh = lc(k, '#e8a080', 0.2); rect(0, y - 3, x - 5, 7, sl); rect(0, y + 2, x - 5, 2, sd); rect(x - 6, y - 3, 2, 7, lc(k, '#fff4e4', 0.2)); rect(x - 4, y - 2, 5, 5, sk); rect(x + 1, y - 2, 2, 4, sk); hl(x - 1, y, 4, sh); hl(x - 1, y + 2, 3, sh); rect(x - 2, y - 4, 2, 2, sk); }
/* ---- evening on the table ----
   The board is painted in its day colours, every pixel remembers how far forward its thing stands, and then the room's light is worked out:
   the sun sinks behind the hill on the right, whose shadow comes over the board; every thing keeps a lit right edge and throws one long shadow to the left; at night the moon.
   Lamps, windows and signals are laid on afterwards. */
/* the same pool, written straight into the picture: the evening lays dozens of them */
var MATH = Math, WW = W, HH = H;
function poolF(cx, cy, r, col, a) {
  if (a < 0.02) return; col = C(col); var Math = MATH, F = fb, W = WW, H = HH, x, y, d, i, v, x0 = Math.max(0, Math.floor(cx - r)), x1 = Math.min(W - 1, Math.floor(cx + r)), y0 = Math.max(0, Math.floor(cy - r)), y1 = Math.min(H - 1, Math.floor(cy + r)), q = 1 / (r * r);
  for (y = y0; y <= y1; y++) for (x = x0, i = (y * W + x0) * 3; x <= x1; x++, i += 3) { d = 1 - ((x - cx) * (x - cx) + (y - cy) * (y - cy)) * q; if (d <= 0) continue; d *= d * a; v = F[i] + col[0] * d; F[i] = v > 255 ? 255 : v; v = F[i + 1] + col[1] * d; F[i + 1] = v > 255 ? 255 : v; v = F[i + 2] + col[2] * d; F[i + 2] = v > 255 ? 255 : v; }
}
var poolG = pool, DP = new Uint8Array(W * H), SNP = new Uint8Array(W * H * 3), SHD = new Float32Array(W * H);
/* per picture: what is left of the day's colours at dusk and at night */
var DUSK = [[0.4, 0.5, 0.6], [0.44, 0.5, 0.66], [0.33, 0.46, 0.64], [0.42, 0.54, 0.88], [0.42, 0.66, 0.6], [0.46, 0.4, 0.5], [0.4, 0.5, 0.56], [0.6, 0.64, 0.76], [0.27, 0.48, 0.54], [0.4, 0.42, 0.5], [0.46, 0.5, 0.53], [0.74, 0.6, 0.86]];
var NIGHT = [[0.2, 0.27, 0.46], [0.24, 0.29, 0.44], [0.19, 0.28, 0.44], [0.32, 0.38, 0.62], [0.28, 0.46, 0.48], [0.22, 0.26, 0.46], [0.22, 0.28, 0.42], [0.36, 0.39, 0.5], [0.15, 0.29, 0.4], [0.22, 0.26, 0.4], [0.3, 0.34, 0.43], [0.48, 0.42, 0.66]];
/* evenings with a sun: sky by the hill, sky low, sky high, hill, half-light on things, glow under clouds */
var EVC = { 0: [255, 190, 78, 122, 172, 156, 24, 56, 122, 40, 48, 78, 0.44, 0.42, 0.56, 255, 170, 90, 218, 158, 74], 5: [255, 128, 58, 176, 98, 84, 42, 52, 96, 54, 36, 62, 0.46, 0.38, 0.5, 255, 160, 80, 228, 128, 70], 6: [255, 222, 150, 150, 188, 190, 62, 108, 160, 44, 66, 84, 0.46, 0.47, 0.58, 255, 206, 150, 196, 190, 104], 9: [255, 186, 80, 88, 84, 84, 40, 46, 66, 38, 40, 58, 0.44, 0.42, 0.52, 200, 150, 90, 226, 170, 84] };
/* a lighter band low in the sky behind the dark shapes: dusk, night */
var BAND = { 1: [0, 0, 0, 104, 124, 176], 2: [132, 176, 204, 78, 124, 164], 4: [112, 146, 140, 70, 104, 116], 8: [96, 150, 160, 66, 110, 132], 10: [186, 196, 204, 108, 124, 156], 11: [196, 150, 236, 132, 104, 206] };
var NEAR = [], HTOP = []; (function () { for (var x = 0; x < W; x++) NEAR[x] = Math.exp(-(x - 90) * (x - 90) / 1500), HTOP[x] = x < 76 || x > 125 ? -99 : Math.round(26 + 13 * smooth01(x, 82, 120) + 3 - 25 * Math.pow(Math.max(0, 1 - Math.pow((x - 102) / 25, 2)), 0.62)); })();
/* who is about at dusk and at night */
var EVE = [[{ 0: '', 1: '', 3: '', 6: 'kid' }, { 9: '' }], [{ 9: '' }, {}], [{ 1: '', 3: '' }, { 1: '' }], [{ 0: '', 1: '', 2: '', 6: 'kid' }, { 9: '' }], [{}, {}], [{ 2: 'chase' }, { 9: '' }], [{ 7: 'watch', 8: '' }, {}], [{ 3: 'lan', 9: '' }, { 9: '' }], [{ 0: 'tray' }, { 7: '' }], [{ 0: 'bowl', 3: 'pan' }, {}], [{ 3: 'wob' }, { 9: '' }], [{ 1: '', 3: '', 6: 'kid' }, { 1: '', 6: 'kid' }]];
W3.add({ id: 'modelrailway', name: 'Model Railway', how: 'A handmade railway whose maker brings the weather: a fair in sunshine, a misty harvest and timber crane under cloud, a watering can floods the road for a paddle boat, sifted flour and a plough engine for snow, a desk fan for kites and pinwheels on windy days, fan and can together for storms that bend the trees and blow the parasol over, cotton-wool clouds over a football match, kettle steam for fog, a shower head and rubber ducks for downpours, a sugar shaker for hail, crushed ice for sleet, a torch flicked on above a dark cotton-wool cloud with a tinfoil bolt for lightning',
  ev: [ { id: 'airship', mean: 800, dur: 26, night: true }, { id: 'steam', mean: 500, dur: 14, night: true } ],
  draw: function (c, o) {
    /* day, dusk and night glide over about 10 s: undo the quicker step the shared clock is about to take */
    var s0 = c.st.wk, dt0 = Math.min(0.1, c.dt || 0); if (s0 && s0.el !== null) { var To = (TOD[o.tod] || TOD.day).el, kk = 1 - Math.exp(-dt0 * 1.3), e0 = s0.el + (To - s0.el) * (1 - Math.exp(-dt0 * 0.32)); s0.el = (e0 - To * kk) / (1 - kk); }
    var k = fr(c, o), S = k.S, t = k.t, i, j, x, y, e, p, n = TRK.length;
    S.wy = (o.wx === 'clear' || o.wx === 'cloudy') && (S.wy ? o.wind >= 16 : o.wind >= 20);
    var now = PAGES.indexOf(o.page); if (now < 0) now = k.storm ? 4 : k.snow ? 3 : k.rain ? 2 : S.wy ? 5 : k.cloudy ? 1 : 0;
    var lit0 = o.lights || PLIT[now] ? 1 : 0;
    /* ph: 0 day, 1 dusk, 2 night; nd: how far the evening has come, nF: how far the night */
    var ph = o.tod === 'dusk' ? 1 : o.tod === 'night' ? 2 : 0, nd, nF, hold9 = [k.duskF, k.nightF, k.sunA, k.sky, k.w3, k.el]; if (S.ev === undefined) S.ev = ph; if (S.dw === undefined) S.dw = 0; if (ph) S.dw = Math.max(0, S.dw - k.dt / 2); else if (S.ev > 1.93 && S.dw < 1) { S.dw = 1; S.sd = 0; } else if (S.ev <= 0) S.dw = 0; S.ev = S.ev < ph ? Math.min(ph, S.ev + k.dt / 10) : Math.max(ph, S.ev - k.dt / (S.ev > 1 ? (S.dw ? 9 : 6) : S.dw ? 3 : 9)); nd = clamp(S.ev, 0, 1); nF = clamp(S.ev - 1, 0, 1); nd = nd * nd * (3 - 2 * nd); nF = nF * nF * (3 - 2 * nF); if (S.nt === undefined) { S.nt = ph === 2 ? 30 : 0; S.ds = ph ? 12 : 0; S.wo = 0; } S.nt = ph === 2 ? S.nt + k.dt : Math.max(0, Math.min(S.nt, 20) - k.dt * 3); S.ds = ph ? S.ds + k.dt : Math.max(0, S.ds - k.dt * 4);
    function need(i) { return ph ? EVE[now][ph - 1][i] : NEED[now][i]; }
    function live(ci) { return ph === 2 && now !== 4 && now !== 11 && !(ci === 0 && (now === 3 || now === 10)) ? 12 : now; }
    var GL = [], curY = 0; function pool(x, y, r, col, a) { if (nd > 0 && a > 0.02) GL.push([0, x, y, r, col, a]); poolG(x, y, r, col, a * (1 - nd)); }
    function glow(x, y, w, h, col, a) { if (nd > 0) GL.push([1, Math.round(x), Math.round(y), w, h, col, a === undefined ? 1 : a, curY]); }
    function mark(z) { for (var F = fb, S0 = SNP, D = DP, p = 0, i = 0, n = WW * HH, a, b, c; p < n; p++, i += 3) { a = F[i] - S0[i]; b = F[i + 1] - S0[i + 1]; c = F[i + 2] - S0[i + 2]; if ((a < 0 ? -a : a) + (b < 0 ? -b : b) + (c < 0 ? -c : c) > 12) D[p] = z; } SNP.set(fb); }
    if (nd > 0) { k.w3 = [1, 0]; k.duskF = k.nightF = 0; k.sunA = 1; k.el = 0.72; var dsk = skyAt(0.72); k.sky = k.sky.map(function (q, i) { return mix(q, dsk[i], Math.min(1, nd * 200)); }); }
    if (!S.W) { S.W = PAGES.map(function () { return 0; }); S.W[now] = 1; S.B = S.W.slice(); S.W1 = S.W.slice(); S.B1 = S.W.slice(); S.T = {}; TDEF.forEach(function (q) { var v = q[2].indexOf(now) >= 0 ? 1 : 0; S.T[q[0]] = { p: v, r: v, h: 0 }; }); S.fg = S.fg1 = now === 7 ? 1 : 0; S.wg = now === 5 ? 1 : 0; S.fv = now === 4 || now === 5 ? 1 : 0; S.ht = -1; S.kh = now === 5 ? 1 : 0; S.bk = now === 6 ? 1 : 0; S.bo = now === 0 || now === 5 ? 0 : 1; S.su = 0; S.stn = 0; S.sgc = 0; S.au = now === 5 ? 0.35 : -1; S.leaf = []; for (i = 0; i < 12; i++) S.leaf.push(now === 5 ? 1 : 0); S.du = now === 8 ? 1 : 0; S.dk = now === 8 ? [30, 2, 16] : null; S.f7 = 0; S.lx = S.la; S.wt = 0; S.ro = 0; S.nw = now; S.sn = 9; S.rb = -1; S.wetd = 0; S.gt = 0; S.pin = 0; S.cp = 40; S.fb = 0; S.fz = 3; S.psl = now === 4 ? 1 : 0; S.on = lit0 * 14; S.liv = [live(0), live(1), live(2), live(3)]; S.tr = [40, TLOAD - 22, 70, 60, TPARK, 50, 20, 45, 70, 40, 60, TWAIT][now]; S.hold = 0; S.load = 0; S.v = 14; S.fan = 0; S.cv = []; for (i = 0; i < n; i++) S.cv.push(now === 3 || now === 10 ? ((i - S.tr + n) % n) / n : 0); }
    var w = S.W, B = S.B, q1 = 1 - Math.exp(-k.dt * 0.42), q2 = 1 - Math.exp(-k.dt * 0.32);
    for (i = 0; i < NP; i++) { var tg = i === now ? 1 : 0; S.W1[i] += (tg - S.W1[i]) * q1; w[i] += (S.W1[i] - w[i]) * q1; if (now === S.nw && S.sn > 2.6) S.B1[i] += (tg - S.B1[i]) * q2; B[i] += (S.B1[i] - B[i]) * q2; }
    if (now !== S.nw) { if (S.wt > 6 && PSUN[now]) S.rb = 0; S.nw = now; S.sn = 0; } S.sn += k.dt; if (PWET[now]) S.wt = Math.min(20, S.wt + k.dt); else if (now !== 1 && now !== 7) S.wt = 0;
    S.lx += (S.la - S.lx) * q1; k.la = S.lx;
    /* the maker's things: in, working, out */
    var tl0 = S.T; TDEF.forEach(function (q) {
      var a = tl0[q[0]], on = q[2].indexOf(now) >= 0, hnd = q[1] === 'l', stay = q[0] === 'cra' ? S.hold > 0 : q[0] === 'ben' ? S.act && Math.abs(S.act[2].x - 83) < 7 && S.act[2].z === 0 : false;
      if (on) { var free = S.sn > 0.7 || a.p > 0 ? 1 : 0; TDEF.forEach(function (z) { if ((z[1] === q[1] || q[1] === 'g' && z[1] === 't' && a.p === 0) && z[2].indexOf(now) < 0 && tl0[z[0]].p > 0) free = 0; }); if (a.p >= 1) { a.r = Math.min(1, a.r + k.dt / 8); a.h = Math.max(0, a.h - k.dt / 0.8); } else if (free) { if (a.p === 0) a.h = 1; if (hnd && a.h < 1) a.h = Math.min(1, a.h + k.dt / 0.7); else a.p = Math.min(1, a.p + k.dt / q[3]); } }
      else if (a.p > 0) { a.r = Math.max(0, a.r - k.dt / 2.4); if (S.sn > 0.5 && a.r < 0.4 && !stay) { if (hnd && a.h < 1) a.h = Math.min(1, a.h + k.dt / 0.7); else a.p = Math.max(0, a.p - k.dt / q[4]); } } });
    function tp0(id) { return tl0[id].p; } function am(id) { return smooth01(tl0[id].r, 0, 1); }
    function go(v, on, up, dn) { return clamp(v + (on ? k.dt / up : -k.dt / dn), 0, 1); }
    S.bt = S.bt === undefined ? (now === 2 ? 1 : 0) : go(S.bt, now === 2 && B[2] > 0.45, 2.4, 2.2); S.bo = go(S.bo, now !== 0 && now !== 5 || B[3] > 0.3, 3.6, 3.6);
    S.fg1 += (tl0.ket.r - S.fg1) * (1 - Math.exp(-k.dt * 0.6)); S.fg += (S.fg1 - S.fg) * (1 - Math.exp(-k.dt * 0.4));
    S.fv += ((tl0.fan.p >= 1 && (now === 4 || now === 5) ? 1 : 0) - S.fv) * (1 - Math.exp(-k.dt * 0.9));
    /* gusts: waves about 4.6 s apart that cross the board from the fan side */
    S.gt += k.dt; S.wg += ((now === 5 && tl0.fan.p >= 1 ? clamp((k.wind - 9) / 19, 0, 1.4) : 0) - S.wg) * (1 - Math.exp(-k.dt * 0.5)); var wn = S.wg; function gu(x) { var v = Math.sin(S.gt * TAU / 4.6 - x * 0.032); return v > 0 ? v * v : 0; }
    /* the torch behind the cotton cloud: a soft swell and fade every 9 s */
    var fl = 0; S.fz += k.dt; if (now === 11 && tl0.blt.p >= 1) { if (S.fz > 9) S.fz = 0; } else S.fz = Math.min(S.fz, 7); if (S.fz < 6) fl = (S.fz < 0.3 ? smooth01(S.fz, 0, 0.3) : Math.exp(-(S.fz - 0.3) * 1.5));
    S.on = clamp(S.on + ((PLIT[now] || o.lights && nd > 0.72) ? k.dt : -k.dt * 2), 0, 14);
    var wC = w[0], wM = w[1], wR = w[2], wS = w[3], wT = w[4], wW = w[5], wP = w[6], wF = S.fg, wD = w[8], wH = w[9], wI = w[10], wL = w[11], sun = wC + wW + wP, sn = clamp(B[3] * 1.15 + B[10] * 0.42, 0, 1), lvl = clamp(B[2] + B[4] + B[8] + B[10] * 0.25, 0, 1), spill = clamp(B[4] + B[8], 0, 1), gust = Math.sin(t * 0.9) * 0.6 + Math.sin(t * 0.37 + 2) * 0.4;
    /* light for each picture: sun, pearl, cool wash, rose snowlight, lamp in the dark */
    var A = [t3n(k, 1, 1, 0.6), t3n(k, 1, 0.8, 0.5), t3n(k, 1, 0.78, 0.84)], tn = [[1, 1, 1], [1, 0.96, 0.94], [0.84, 0.95, 1], [1, 0.96, 1.04], [0.56, 0.57, 0.8], [1, 1, 0.98], [1, 1, 0.97], [0.97, 1, 1], [0.84, 0.93, 0.98], [0.94, 1, 1.05], [0.88, 0.87, 0.95], [0.62 + 0.3 * fl, 0.58 + 0.38 * fl, 0.8 + 0.3 * fl]];
    k.A = A.map(function (v, ch) { var m = 0; for (var i = 0; i < NP; i++) m += w[i] * tn[i][ch]; return v * m; });
    var oldLa = k.la; function lamp(i) { return smooth01(S.on, i * 1.8, i * 1.8 + 1.6); }
    function G(cs) { if (B[1] > 0.02) { cs = cs.slice(); cs[1] = mix(cs[1], '#a8a4ec', k.nightF * 0.62 + k.duskF * 0.15); } return lc(k, mw(B, cs)); }

    /* ---- painted backdrop card ---- */
    /* the sun waits behind the hill until the rainbow has gone, then climbs out */
    if (nd > 0 && ph) S.sd = Math.min(13, (S.sd === undefined ? 13 : S.sd) + k.dt * 1.9); else if (S.rb >= 0 && k.nightF < 0.5) S.sd = sun < 0.06 ? 13 : Math.min(13, (S.sd || 0) + k.dt * 4); else S.sd = Math.max(0, (S.sd || 0) - k.dt * 1.6);
    k.sun = sun; k.cl = 0; sky(k, 0, 0, W, 24, 88, 8 + S.sd, 4, 2);
    if (sun < 0.99) {
      var tp = [0, 1, 2].map(function (b) { return mw(w.map(function (v, q) { return PSUN[q] ? 0 : v / Math.max(0.01, 1 - sun); }), [[0, 0, 0],
        [t3(k, '#c4c4d8', '#8c7ca4', '#2c3160'), t3(k, '#dcd6de', '#c094a4', '#42446e'), t3(k, '#f8e6cc', '#f4b898', '#6c5c80')][b],
        [t3(k, '#6fa0c4', '#54588e', '#18284e'), t3(k, '#92c0d4', '#7c6c9c', '#22406c'), t3(k, '#c4e6e0', '#b48cac', '#346490')][b],
        [t3(k, '#bcc0f0', '#7464a8', '#282c6c'), t3(k, '#e0cdf0', '#b87cb0', '#444494'), t3(k, '#ffe0dc', '#f4acac', '#7470b0')][b],
        [t3(k, '#5c5a98', '#4c3e78', '#1a1a44'), t3(k, '#8470a4', '#885880', '#302a62'), t3(k, '#f4b878', '#ffa468', '#a05c78')][b], 0, 0,
        [t3(k, '#d4dee6', '#a88cac', '#38426c'), t3(k, '#e4eaec', '#ccA8b4', '#4c587e'), t3(k, '#f2f2ea', '#ecc4b8', '#6c7898')][b],
        [t3(k, '#4c94b4', '#4c5488', '#122848'), t3(k, '#6cb0c4', '#6c6498', '#1c3c64'), t3(k, '#a4dad8', '#9c84a8', '#2c5c84')][b],
        [t3(k, '#8cb4e4', '#7870b4', '#24306c'), t3(k, '#c0dcf8', '#b090c4', '#3c5090'), t3(k, '#fffbe0', '#fcd0b4', '#7c90bc')][b],
        [t3(k, '#8c98b4', '#6c6488', '#282e50'), t3(k, '#a8acbc', '#907c94', '#3c4060'), t3(k, '#ccc0b8', '#c09c98', '#5c5668')][b],
        [t3(k, '#34326c', '#2c2458', '#0e1036'), t3(k, '#6c5498', '#6c4078', '#2c225c'), t3(k, '#f09890', '#f08c80', '#7c4c7c')][b]]); });
      for (y = 0; y < 24; y++) { var u = (Math.floor(y / 3) + 0.5) / 8; rect(0, y, W, 1, u < 0.5 ? mix(tp[0], tp[1], u * 2) : mix(tp[1], tp[2], u * 2 - 1), 1 - sun); }
      /* pearl light: three long uneven breaks */
      if (wM > 0.02) [[70, 5, 50, 1], [18, 12, 74, 2], [84, 16, 44, 1]].forEach(function (s, i) { for (x = 0; x < s[2]; x++) { var f = Math.sin(PI * x / s[2]); vl(s[0] + x + Math.sin(t * 0.06 + i) * 6, s[1] + x * 0.03, s[3] + (f > 0.8 ? 1 : 0), t3(k, '#fff4e2', '#ffd0b0', '#8a7ca0'), wM * 0.65 * f); } });
      /* storm: a single dark shelf leaning in from the fan side, lit sky under its lip */
      if (wT > 0.02) { var c1 = t3(k, '#38346c', '#2e2656', '#101034'), c2 = t3(k, '#4a4480', '#443468', '#181642'); for (x = 0; x < 100; x++) { var lip = 16 - 14 * Math.pow(x / 100, 1.7) + 0.9 * Math.sin(x * 0.21 + t * 0.15); vl(x, 0, Math.round(lip * 0.6), c1, wT); vl(x, Math.round(lip * 0.6), Math.round(lip) - Math.round(lip * 0.6), c2, wT); px(x, Math.round(lip), c2, wT * 0.5); } }
    }
    if (S.rb >= 0) { S.rb += k.dt; S.ro = go(S.ro, PSUN[now], 1, 3.5); var ra = S.ro * (1 - nd) * smooth01(S.rb, 5, 12) * (1 - smooth01(S.rb, 80, 90)) * (1 - k.nightF) * 0.75; if (S.rb > 91 || S.ro <= 0) S.rb = -1; if (ra > 0.01) ['#ff7080', '#ffb458', '#fff080', '#78e094', '#68b8ff', '#a888f4'].forEach(function (q, i) { arc(87, 30, 26 - i, -PI, 0, q, ra, 1); }); }
    for (x = 0; x < W; x++) { var hh = 17 + 3 * Math.sin(x * 0.07) + 1.5 * Math.sin(x * 0.17 + 1); vl(x, hh, 8, mw(w, [t3(k, '#9cc8d8', '#a8689a', '#34407c'), t3(k, '#d8d0d8', '#b48ca4', '#484a78'), t3(k, '#5c9cb0', '#5c5c90', '#1e3c66'), t3(k, '#f4ecfc', '#c89cc4', '#7c80bc'), t3(k, '#544880', '#543868', '#1e1842'), 0, 0, t3(k, '#d0dce0', '#b898ac', '#445078'), t3(k, '#4c90a4', '#54588c', '#1a385c'), t3(k, '#a8c8d8', '#9c80ac', '#34487c'), t3(k, '#a49ca8', '#84708c', '#343654'), t3(k, '#40386c', '#402c58', '#161438')])); }

    /* partly: tufts of cotton wool drawn along on strings */
    S.cp += k.dt * 5; var CL = [[0, 12, 34, 9], [66, 7, 20, 5], [118, 15, 27, 7]].map(function (q) { return [(q[0] + S.cp) % 184 - 28, q[1], q[2], q[3]]; });
    function shade(x) { var m = 0; CL.forEach(function (q) { var u = Math.abs(x - q[0] + 10) / (q[2] * 0.62); if (u < 1) m = Math.max(m, Math.min(1, (1 - u) * 3)); }); return m; }
    var pP = tp0('wol'); if (pP > 0.01) CL.forEach(function (q) { var up = -26 * (1 - smooth01(pP, 0, 1)); if (W3.strip) return; vl(q[0] - q[2] * 0.2, 0, q[1] - q[3] + 3 + up, t3(k, '#fff8f0', '#ffe0d8', '#98a4d8'), q[0] > 62 ? 0.7 : 0.3); tuft(k, q[0], q[1] + up, q[2], q[3], 1); });

    /* ---- the board ---- */
    var g1 = G(['#8ed67a', '#f2dc98', '#5cc88c', '#f6f4ff', '#7cb488', 0, '#a4dc6c', '#b4d8c0', '#58c0a0', '#98d8a4', '#b4b4b8', '#78a898']), g2 = G(['#6cc47c', '#dcc48c', '#3cac80', '#dcdcf8', '#5c9484', 0, '#7cc864', '#a0ccb8', '#38a494', '#78c494', '#9c98a4', '#4c7c80']);
    rect(0, 21, W, 40, g2); ell(60, 41, 60, 17, g1); ell(66, 40, 38, 9, mix(g1, lc(k, '#fff0a8'), 0.35 * sun * (1 - k.nightF * 0.8)));
    rect(0, 60, W, 4, lc(k, '#e07a68')); hl(0, 60, W, lc(k, '#ffb098'));
    /* harvest: mown stripes and bales */
    if (B[1] > 0.03) { for (i = 0; i < 7; i++) line(2 + i * 6, 34 - i * 1.4, 12 + i * 4, 23, lc(k, '#fff0b0'), 0.55 * B[1]); for (i = 0; i < 8; i++) line(88 + i * 5, 59, 96 + i * 4, 50, lc(k, '#fff0b0'), 0.5 * B[1]); }
    if (wn > 0.02 && wW > 0.02) for (i = 0; i < 150; i++) { x = hsh(i * 3.3) * W; y = 25 + hsh(i * 7.1) * 34; var gg = gu(x) * wn * wW; if (gg > 0.25) { hl(x, y, 3, lc(k, '#e4ffb0', 0.1), gg * 0.85); px(x + 3, y - 1, lc(k, '#e4ffb0', 0.1), gg * 0.6); } }
    /* water: a pond by the mill, and the lane that becomes a canal */
    var wa1 = lc(k, mw(B, ['#58b8e0', '#a8c4d8', '#3cb4e4', '#b8dcf8', '#4888b8', 0, 0, '#a8ccd8', '#38a8d0', '#5cb8e4', '#7c98b0', '#5c70b0']), 0.1), wa2 = lc(k, mw(B, ['#f4e4b0', '#f8e4b0', '#a4ecec', '#ffffff', '#88b8c8', 0, 0, '#dce8e4', '#a8f0e8', '#f0fcff', '#e4f0f8', '#a498c8']), 0.1);
    cap(45, 46, 92, 46, 3, lc(k, mw(B, ['#f6dcc0', '#fff0c8', '#f6dcc0', '#ffffff', '#c8b0b8'])));
    var prx = 9 + 6 * lvl, pry = 3.2 + 2 * lvl; ell(33 + lvl, 42, prx + 1, pry + 1, wa2);
    if (lvl > 0.05) { cap(44, 46.4, 44 + 52 * Math.min(1, lvl * 1.3), 46.4, 3 + 4 * lvl, wa2); cap(44, 46.4, 44 + 52 * Math.min(1, lvl * 1.3), 46.4, 1.5 + 3.6 * lvl, wa1); }
    ell(33 + lvl, 42, prx, pry, wa1);
    for (i = 0; i < 4; i++) { var gx = 27 + i * 4 + Math.sin(t * 0.6 + i) * 2; hl(gx, 41 + (i % 3) - (i % 2), 3, '#ffffff', (0.6 * sun + 0.25 * wM + 0.5 * wR) * (0.6 + 0.4 * Math.sin(t * 1.3 + i * 2))); }
    S.f7 += k.dt * (3 + 5 * wT); if (lvl > 0.3) for (i = 0; i < 6; i++) hl(96 - (S.f7 + i * 9) % 52, 45 + i % 3, 3 + 2 * wT, '#ffffff', 0.6 * lvl * smooth01(lvl, 0.3, 0.5));
    if (wT > 0.05) for (i = 0; i < 5; i++) { x = 24 + (i * 7 + t * 6) % 24; hl(x, 40 + (i * 2) % 5, 4, '#ffffff', 0.9 * wT); }
    /* storm: the lane bursts its banks, water sheets over the green and off the edge of the board */
    if (spill > 0.02) { var dw = B[8] / (B[4] + B[8] + 0.001), sf = lc(k, mix('#5aa8e0', '#48bcd4', dw), 0.15), sg = lc(k, mix('#bce8ff', '#e0fffc', dw), 0.3); ell(64, 50, 46 * spill, 6.5 * spill, sf, 0.8 * spill); ell(30, 34, 22 * spill, 3 * spill, sf, 0.6 * spill); ell(100, 56, 20 * spill, 3 * spill, sf, 0.8 * spill);
      for (x = 34; x < 114; x++) { var ov = Math.sin(PI * (x - 34) / 80), wv = 0.5 + 0.5 * Math.sin(x * 0.9 + 2 * Math.sin(x * 0.23)); vl(x, 59 - 2.4 * ov, 5 + 2.4 * ov, sf, 0.75 * spill * Math.min(1, ov * 2.5)); if (wv > 0.72) px(x, 59 + (t * 7 + hsh(x) * 5) % 5, sg, 0.9 * spill * ov); } hl(40, 59, 68, sg, 0.45 * spill);
      for (i = 0; i < 12; i++) { x = 24 + (i * 8.3 + t * (4 + i % 3)) % 84; hl(x, 47 + (i * 5) % 8, 4 + i % 3, sg, 0.6 * spill * smooth01(x, 24, 32) * (1 - smooth01(x, 100, 108))); } }
    /* sleet: brown slush, puddles with rims of ice */
    if (B[10] > 0.02) { var ib = B[10]; [[60, 52, 22, 2.4], [22, 32, 14, 1.8], [100, 53, 16, 2.4], [70, 47, 24, 1.8]].forEach(function (q) { ell(q[0], q[1], q[2], q[3], lc(k, '#a08478'), 0.75 * ib); }); [[56, 51, 8], [88, 53, 7], [24, 57, 9], [110, 56, 6]].forEach(function (q, i) { ell(q[0], q[1], q[2] + 1, 2.8, lc(k, '#f4fcff', 0.2), ib); ell(q[0], q[1], q[2] - 1, 1.6, lc(k, '#6c94b8', 0.15), ib); ringlet(k, q[0], q[1], q[2] * 0.6, 1.2, i, 0.7 * ib); }); [[36, 54, 7], [74, 57, 9], [98, 47, 5], [10, 40, 6]].forEach(function (q) { ell(q[0], q[1], q[2], 1.6, lc(k, '#f0f2f8', 0.1), 0.9 * ib); }); }
    /* hail: grains lie where they stop, each with a small shadow */
    if (B[9] > 0.03) for (i = 0; i < 110; i++) if (hsh(i * 9.7) < B[9]) { x = 6 + hsh(i * 3.9) * 116; y = 27 + hsh(i * 5.7) * 32; px(x + 1, y + 1, lc(k, '#4c9c88')); rect(x, y, i % 4 ? 1 : 2, i % 4 ? 1 : 2, '#ffffff'); }
    /* long toy shadows in sunshine */
    if (sun * k.sunA * (1 - nd) > 0.05) [[43, 36, 9], [54, 34, 10], [65, 37, 8], [80, 42, 11]].forEach(function (s) { poly([[s[0], s[1]], [s[0] + s[2], s[1]], [s[0] + s[2] - 8, s[1] + 5], [s[0] - 9, s[1] + 5]], '#2f8a78', 0.32 * sun * k.sunA * (1 - nd)); });

    /* ---- rails ---- */
    var tk1 = lc(k, '#a86a80'), tk2 = lc(k, '#e4ccc0'), tk3 = lc(k, '#f8f8ff'), wh = lc(k, '#ffffff', 0.1), cvc = mix(wh, lc(k, '#b8b4c0'), clamp(B[10] * 1.4, 0, 1)), hot = wS;
    for (i = 0; i < n; i++) { S.cv[i] = clamp(S.cv[i] + (tl0.sie.r + tl0.cup.r > 0.15 ? k.dt * 0.07 : -k.dt * 0.1), 0, 1); p = TRK[i]; if (inTun(p[2])) continue; rect(p[0] - 1, p[1] - 0.5, 3, 3, i % 4 < 2 ? tk1 : tk2); if (S.cv[i] > 0.12) rect(p[0] - 1, p[1] - 1, 3, 4, cvc, Math.min(1, S.cv[i] * 1.8)); }
    for (i = 0; i < n; i++) { p = TRK[i]; if (!inTun(p[2]) && S.cv[i] < 0.3) px(p[0], p[1], tk3); }

    /* fog: now and then a stag climbs into view from behind the hill, looks about, turns and walks back down */
    if (now === 7 && S.fg > 0.4) S.sgc += k.dt; else if (now !== 7 && S.su <= 0) S.sgc = 0;
    var sg7 = S.sgc % 38, wup = now === 7 && sg7 > 4 && sg7 < 19 && !(S.stn > 0 && S.su < 0.9), hur = now === 7 ? 5.5 : 3; if (wup) { S.su = Math.min(1, S.su + k.dt / 5.5); if (sg7 > 14 && S.su >= 1) S.stn = Math.min(1, S.stn + k.dt / 1.1); } else if (S.su > 0) { if (S.stn < 1) S.stn = Math.min(1, S.stn + k.dt / 1.1); else S.su = Math.max(0, S.su - k.dt / hur); } else S.stn = 0;
    if (S.su > 0.01) { var up7 = S.su, sx7 = Math.cos(S.stn * PI); if (Math.abs(sx7) < 0.4) sx7 = sx7 < 0 ? -0.4 : 0.4; var sc9 = t3(k, '#1c4258', '#4a2850', '#141a40'); spr(STAGW[up7 < 1 ? Math.floor(up7 * 11) % 4 : 0], { a: sc9, b: sc9 }, 104 - 9 * up7, 17 - 12 * up7, sx7, 1); }
    /* ---- hill, waterfall, tunnel ---- */
    if (nd > 0) { DP.fill(0); SNP.set(fb); }
    var h1 = G(['#a4e080', '#fbe6b0', '#7ce09c', '#ffffff', '#8cc894', 0, 0, '#c0dcc8', '#74d8b0', '#b4e8bc', '#d8dce4', '#a0c8a8']), h2 = G(['#58b878', '#e0a878', '#38a884', '#eceaff', '#4c9080', 0, 0, '#98c4b4', '#349c90', '#64b88c', '#a89c98', '#548c84']), r1 = G(['#a898c8', '#c0a4c0', '#8c98d4', '#c8c0ec', '#8c7cb8', 0, 0, 0, 0, 0, 0, '#c0a0d8']), r2 = G(['#9084b8', '#ac90b4', '#7884c4', '#b4b0e4', '#74669c', 0, 0, 0, 0, 0, 0, '#a084c4']);
    for (x = 76; x < 126; x++) { var ht = 25 * Math.pow(Math.max(0, 1 - Math.pow((x - 102) / 25, 2)), 0.62), by = 26 + 13 * smooth01(x, 82, 120), cap9 = 7 + 2 * Math.sin(x * 0.4) + sn * 5; for (y = Math.round(by + 3 - ht); y < by + 3; y++) { var l = y - (by + 3 - ht); px(x, y, l < 2 + sn * 2 ? h1 : l < cap9 ? h2 : (x * 0.6 + y * 0.9) % 11 < 4 ? r1 : r2); } }
    var fw = 1.6 + 3.4 * lvl, fx = 97; for (y = 19; y < 45; y++) { var fo = fx - (y - 19) * 0.12; rect(fo - fw / 2, y, fw, 1, lc(k, mw(B, ['#a8e4f8', '#c8dce8', '#b8f4ff', '#d4ecff', '#a0d0e8']), 0.2)); if (B[3] < 0.6 && (y * 1.3 - t * 14 + 4e5 * 7) % 7 < 2.6) rect(fo - fw / 2 + (y % 2), y, Math.max(1, fw * 0.6), 1, '#ffffff', 0.9 * (1 - smooth01(B[3], 0.3, 0.6))); }
    if (sn > 0.2) [0, 1, 2].forEach(function (i) { vl(fx - 3 + i * 2, 27 + i * 3, 7, '#ffffff', sn * 0.8 * smooth01(sn, 0.2, 0.41)); });
    if (lvl > 0.05) for (i = 0; i < 3; i++) { var fu = (t * 0.8 + i / 3) % 1; ell(94 + (i - 1) * 3, 45 - fu * 2, 1.4 + fu * 1.6, 1.2, '#ffffff', lvl * 0.7 * (1 - fu) * smooth01(lvl, 0.05, 0.22)); }
    var lean = wT * (4.5 + 1.8 * gust) + (1 - wT) * Math.sin(t * 0.7) * 0.5; function leanAt(x) { return lean + wW * wn * (1.2 + 5 * gu(x)); }
    var pcl = G(['#2f8f78', '#c8705c', '#1f8878', '#58a89c', '#2f7c78']); [[104, 12, 9], [112, 16, 8], [89, 17, 7]].forEach(function (q) { pine(q[0], q[1], q[2], pcl, null, leanAt(q[0]) + wT * Math.sin(t * 2.2 + q[0]) * 0.8, sn > 0.05 ? mix(pcl, '#ffffff', smooth01(sn, 0.05, 0.4)) : null); });
    var arch = G(['#ffe0c0', '#ffe0c0', '#e8dcd0', '#ffffff', '#d8b8b8']), dark = lc(k, '#4a3468');
    function portal(x, y) { ell(x, y - 4, 6, 6.5, arch); rect(x - 6, y - 4, 12, 7, arch); ell(x, y - 3, 4, 5, dark); rect(x - 4, y - 3, 8, 6, dark); }
    var pa, pb; for (i = 1; i < n; i++) { if (inTun(TRK[i][2]) && !inTun(TRK[i - 1][2])) pa = TRK[i]; if (!inTun(TRK[i][2]) && inTun(TRK[i - 1][2])) pb = TRK[i]; }
    portal(pa[0] + 2, pa[1]); portal(pb[0] - 2, pb[1]);
    /* fog: the far board and the hill sink away; now and then a stag stands on the skyline */
    if (nd > 0) mark(1);
    if (wF > 0.02) { veil(k, 0, 46, 0.72 * wF, t * 0.12); if (nd > 0) SNP.set(fb); }

    /* ---- everything standing on the board, sorted by depth ---- */
    var Q = []; function at(y, f, air) { Q.push([y, f, air]); }
    var WN = [];
    function home(i, y, x, w, h, r, wall, roof, win) { if (nd > 0) win.forEach(function (q) { WN.push([x + q[0], y - h + q[1], q[2] || 2, y, i]); }); at(y, function () { k.la = lamp(i); house(k, x, y, w, h, r, wall, roof, sn, win); k.la = oldLa; }); }
    home(1, 36, 43, 9, 6, 5, '#ffe6b8', '#4a88c8', [[2, 2], [6, 2]]); home(3, 37, 65, 7, 13, 6, '#fff0dc', '#e05a5a', [[2, 2, 3], [2, 8]]); home(2, 34, 54, 10, 7, 5, '#ff9a88', '#7a58a8', [[2, 2], [6, 2]]);
    home(4, 42, 80, 11, 7, 5, '#ffd060', '#2f9a98', [[2, 2], [7, 2]]); home(0, 43, 50, 11, 7, 5, '#a8dcf0', '#e0607a', [[2, 2], [7, 2]]);
    /* mill wheel on the blue house: still in dry weather, turning when the water is up */
    S.mw = (S.mw || 0) + k.dt * (1 - smooth01(B[3], 0.3, 0.7)) * (0.12 + 1.5 * lvl);
    at(43.5, function () { var a, wd = lc(k, '#8a4a78'), wl = lc(k, '#ffc890', 0.1); ell(47, 40, 5.6, 5.6, wd); ell(47, 40, 4.3, 4.3, wl); for (var i = 0; i < 2; i++) { a = S.mw + i * PI / 2; cap(47 - Math.cos(a) * 4, 40 - Math.sin(a) * 4, 47 + Math.cos(a) * 4, 40 + Math.sin(a) * 4, 1.5, wd); } rect(46, 39, 2, 2, lc(k, '#ffe070', 0.3)); if (lvl > 0.3) { var l9 = lvl * smooth01(lvl, 0.3, 0.5); px(41 + Math.sin(t * 5), 43, '#ffffff', l9); px(43, 45 - (t * 3) % 2, '#ffffff', l9); } if (sn > 0.05) hl(44, 34, 6, '#ffffff', sn * smooth01(sn, 0.05, 0.4)); });
    [[38, 50], [103, 48], [121, 54]].forEach(function (q, i) { at(q[1], function () { var b = leanAt(q[0]) * 0.55; line(q[0], q[1], q[0] + b * 0.5, q[1] - 3, lc(k, '#a05868')); ell(q[0] + 0.5 + b, q[1] - 6, 3.4, 3.8, G(['#48a868', i % 2 ? '#f08048' : '#ff9c50', '#2c9c78', '#90c4b8', '#3c8c78', 0, 0, '#7cb8a0', '#2c9484', '#4cac78', '#8c8484', '#4c5c8c'])); ell(q[0] - 0.5 + b, q[1] - 7.4 + (1 - sn), 2.4, 1.6, G(['#84d478', '#ffcc70', '#58c890', '#ffffff', '#64ac88', 0, 0, '#a0ccb0', '#54c0a4', '#e0f8e8', '#e4e8f0', '#7480b0'])); }); });
    at(49, function () { var q = [92, 50]; vl(q[0], q[1] - 9, 9, lc(k, '#6a6090')); var a = lamp(5); rect(q[0] - 1, q[1] - 10, 3, 2, mix(lc(k, '#e8e0c0'), '#fff0b0', a)); glow(q[0] - 1, q[1] - 10, 3, 2, '#fff0b0', a); pool(q[0], q[1] - 9, 8, '#ff9840', 0.28 * a); });
    /* little people: strollers, farm hands, umbrellas, skaters */
    /* st: distance walked, which moves the legs: apart, one foot up, apart, other foot up */
    /* v: [extra height, hat or hair colour, kind: 1 hat, 2 skirt, 4 broad] */
    function person(x, y, coat, um, ucol, al, v, st, cr) { if (al === undefined) al = 1; if (al < 0.02) return; v = v || [0, '#7a4a58', 0]; x = Math.round(x); y = Math.round(y); var h = v[0], K = v[2], b = 3 + h, wd = K & 4 ? 3 : 2, lg = lc(k, '#4a3a70'), cc = lc(k, coat, 0.25), hr = lc(k, v[1], 0.2); if (cr) { y += cr; if (cr < 2) { px(x, y - 1, lg); px(x + wd - 1, y - 1, lg); } } else if (st === undefined) { vl(x, y - 1, 2, lg, al); vl(x + wd - 1, y - 1, 2, lg, al); } else { var q4 = Math.floor(Math.abs(st) / 1.3) % 4; hl(x, y - 1, wd, lg, al); if (q4 === 1) px(x, y, lg, al); else if (q4 === 3) px(x + wd - 1, y, lg, al); else { px(x - 1, y, lg, al); px(x + wd, y, lg, al); } } rect(x, y - 1 - b, wd, b, cc, al); if (K & 2) hl(x - 1, y - 2, wd + 2, cc, al); rect(x, y - 3 - b, 2, 2, lc(k, '#ffd8b8', 0.25), al); if (K & 1) { hl(x - 1, y - 4 - b, 4, hr, al); hl(x, y - 5 - b, 2, hr, al); } else { hl(x, y - 4 - b, 2, hr, al); if (K & 2) vl(x - 1, y - 3 - b, 2, hr, al); }
      if (um > 0.05) { var r = 1 + 3.2 * um; var uy = Math.round(y - 3 - b - 5 * um); vl(x + 1, uy + 2, y - 2 - b - uy, lc(k, '#fff0e0')); for (var j = 0; j < 3; j++) hl(Math.round(x + 1 - r * (0.5 + 0.25 * j)), uy + j, Math.round(r * (1 + 0.5 * j)), lc(k, ucol, 0.35)); hl(Math.round(x + 1 - r * 0.5), uy, Math.round(r * 0.5), '#ffffff', 0.5); } }
    /* ---- the cast ---- */
    var sunny = 1 - shade(73) * pP; if (now === 6 && S.bk > 0.5) S.fb += k.dt * (0.15 + 0.85 * sunny); var fb9 = S.fb, bx7 = 70 + 10 * Math.sin(fb9 * 0.9) + 2 * Math.sin(fb9 * 2.3), by7 = 52 - Math.abs(Math.sin(fb9 * 2.6)) * 4 * sunny;
    /* where actor i belongs in the picture that is on */
    function spot(i) {
      var q, a;
      if (i === 9 && now !== 7) return [68 + 17 * Math.sin(t * 0.11), 53];
      if (ph && now === 7 && i === 3) return [54 + 7 * Math.sin(t * 0.17), 53];
      if (ph === 1 && (now === 0 || now === 3)) return i === 6 ? [87, 53] : [[60, 52], [65, 53], [83, 53], [56, 51]][i];
      if (i < 4 && (now === 0 || now === 2 || now === 1 || now === 3)) { q = STROLL[i]; return [q[0] + Math.sin(t * (0.22 + i * 0.03) + i * 2) * 5, q[1]]; }
      if (i > 9) { a = t * (0.7 + (i - 10 ? 0 : 1) * 0.12) + (i - 10 ? 0 : 1) * 2.8; return [33 + Math.cos(a) * 7, 42 + Math.sin(a) * 2, a]; }
      if (now === 5) return [66, 53];
      if (now === 6) return i === 4 ? [bx7 - 5 - 2 * Math.sin(fb9 * 0.9), 52] : i === 5 ? [73 + 7 * Math.sin(fb9 * 0.9 - 0.7), 51] : i === 6 ? [82, 53 - 2 * smooth01(Math.sin(fb9 * 0.9), 0.75, 0.95)] : i === 7 ? [66, 59] : [71, 59];
      if (now === 7) return [66 + 18 * Math.sin(t * 0.13), 50];
      if (now === 8) return [82, 57];
      if (now === 9) return i === 3 ? [68, 52] : tl0.ben.p >= 1 ? [82, 52] : [76, 52];
      if (now === 10) return [88 + 1.4 * Math.sin(t * 2.1), 51];
      return WATCH[i] || [70, 52];
    }
    /* nobody new comes out before there is something to come out for */
    function ready(i, key) { return now === 5 ? (key === 'chase' ? wn > 0.5 : tl0.fan.p >= 1) : now === 7 ? S.fg > 0.02 : now === 8 ? tl0.shw.r > 0.2 : now === 9 ? i === 2 || tl0.shk.r > 0.1 : now === 10 ? tl0.cup.r > 0.1 : i > 9 ? B[3] > 0.55 : S.sn > 0.5 + (i % 4) * 0.8; }
    function clearAt(xi, ahead) { var u = (S.tr - xi + n) % n; return u > 51 && u < n - ahead; }
    /* caught in the middle of a run: work out how far from which door */
    function land(a) { a.s = -1; if (a.y >= 45) a.z = 0; else if (a.x < 72) { a.h = 0; a.z = a.y < 42.7 ? 2 : 1; } else if (a.x <= 86 && a.y >= 41.5 || a.x < 85) { a.h = 1; a.z = a.y < 42.2 ? 2 : 1; } else { a.h = 2; a.z = a.y < 41.8 ? 2 : 1; } }
    if (!S.act) S.act = CAST.map(function (q, i) { var key = need(i), a = { x: 55, y: 42.2, z: 3, h: q[3], d: 0, key: key || '', um: 0, cr: 0, s: -1, w: 0, f: 0, ko: 6, q: 0, j: 0, hd: 0, pw: 1.2, at: 0 }, g; if (key !== undefined && !RUNS[key]) { g = spot(i); a.x = g[0]; a.y = g[1]; a.z = 0; a.f = g[1] > 55 ? 1 : 0; a.um = now === 2 ? 1 : 0; a.cr = now === 9 && i === 2 ? 2 : 0; a.at = 1; } return a; });
    var L1 = rlen(RSL1) / 6, L2 = rlen(RSL2) / 6, bad = now === 2 || now === 4 || now > 7;
    S.act.forEach(function (a, i) {
      var key = need(i), want = key !== undefined, back = !want || key !== a.key, ox = a.x, oy = a.y, g, q, v, G0; a.out = 1; a.f8 = -1;
      function step(tx, ty, v) { var dx = tx - a.x, dy = ty - a.y, L = Math.hypot(dx, dy), m = v * k.dt; if (L <= m || L < 0.01) { a.x = tx; a.y = ty; return true; } a.x += dx / L * m; a.y += dy / L * m; return false; }
      if (a.s >= 0) {
        /* set runs from house to house, or after a hat */
        a.s += k.dt;
        if (a.key === 'chase') {
          if (!a.run) { a.out = 0; a.pw -= k.dt; if (back) { a.s = -1; a.z = 3; } else if (a.pw <= 0 && S.ht < 0) { var free = 1; for (j = 0; j < 8; j++) { var hp = (S.tr + 14 * (4.6 + j * 0.5) - XWIN + n * 2) % n; if (hp < 54 || hp > n - 6) free = 0; } if (free) { a.run = 1; a.hd = -10; S.ht = 0; } } }
          else { a.hd += k.dt * 9; a.d = a.hd; g = a.hd < 0 ? null : route(RWIN, a.hd); if (g) { a.x = g[0]; a.y = g[1]; if (back && a.x < 101) { a.run = 0; land(a); } } else { a.out = 0; if (a.hd > 0 || back) { a.run = 0; a.pw = 1.5; if (back) { a.s = -1; a.z = 3; } } } }
        } else {
          var slip = a.key === 'slip', R0 = a.key === 'tray' ? RDOWN : RHAIL, sp = a.key === 'tray' ? 8 : 7.5, per = slip ? L1 + 3.6 + L2 + 3 : (rlen(R0) + 25) / sp; if (a.s >= per) a.s -= per;
          if (slip) { a.f8 = a.s - L1; g = a.f8 < 0 ? route(RSL1, a.s * 6) : a.f8 > 3.6 ? route(RSL2, (a.f8 - 3.6) * 6) : [72, 52]; if (a.f8 > 3.6) a.f8 = -1; a.d = a.s * 6; } else { g = route(R0, a.s * sp); a.d = a.s * sp; }
          if (g) { a.x = g[0]; a.y = g[1]; if (back && a.f8 < 0) land(a); } else { a.out = 0; if (back) { a.s = -1; a.z = 3; } }
        }
      } else if (a.z === 3) {
        a.out = 0; a.at = 0; a.um = 0; a.cr = 0; a.w = 0; a.f = 0; a.ko = 1.5;
        if (want && ready(i, key)) { a.key = key; if (RUNS[key]) { a.s = 0; a.run = 0; a.pw = 0; } else { a.h = CAST[i][3]; a.z = 2; a.x = GATE[a.h][2][0]; a.y = GATE[a.h][2][1]; a.out = 1; } }
      } else {
        G0 = GATE[a.h]; v = back ? (bad ? 10 : 8) : 7.5; a.w = back ? a.w + k.dt : 0;
        var held = back && a.z === 0 && a.w < 0.2 + hsh(i * 3 + 1) * 0.9;
        if (a.key === 'kite' && back && S.kh > 0) held = true;
        if (a.cr > 0 && back) { a.cr = Math.max(0, a.cr - k.dt * 5); held = true; }
        if (a.j > 0 && back) held = true;
        g = !back && a.z === 0 ? spot(i) : null;
        if (held) a.at = 0;
        else if (a.z === 0 && a.f !== (g && g[1] > 55 ? 1 : 0)) {
          /* over the rails, when no train is near */
          a.at = 0; q = XCR[i] || 74; if (!a.c) { if (step(q, a.f ? 57 : 51.5, v) && clearAt(trkAt(Math.acos((q - 66) / 53)), 18)) a.c = 1; } else if (step(q, a.f ? 51.5 : 57, v)) { a.c = 0; a.f = 1 - a.f; }
        } else if (back) {
          a.at = 0; if (a.z === 0) { if (i < 10) a.h = Math.abs(a.x - 64) < Math.abs(a.x - 75) ? 0 : a.x < 83.5 ? 1 : 2; G0 = GATE[a.h]; if (step(G0[0][0], G0[0][1], v)) a.z = 1; } else if (a.z === 1) { if (step(G0[1][0], G0[1][1], v)) a.z = 2; } else if (step(G0[2][0], G0[2][1], v)) { a.z = 3; a.out = 0; }
        } else if (a.z === 2) { if (step(G0[1][0], G0[1][1], v)) a.z = 1; } else if (a.z === 1) { if (step(G0[0][0], G0[0][1], v)) a.z = 0; }
        else a.at = step(g[0], g[1], i > 9 ? 9 : v) ? 1 : 0;
        if (now === 9 && i === 2 && !back) a.cr = clamp(a.cr + (a.at && tl0.ben.p >= 1 ? k.dt * 5 : -k.dt * 5), 0, 2);
      }
      var mv = Math.hypot(a.x - ox, a.y - oy); if (a.s < 0) a.d += mv; a.mt = mv > 0.0005 ? 0.12 : Math.max(0, (a.mt || 0) - k.dt); a.q += ((Math.abs(a.x - ox) > 0.001 ? (a.x > ox ? 3 : -3) : a.q) - a.q) * Math.min(1, k.dt * 1.6);
      var uon = CAST[i][2] && a.z === 0 && a.s < 0 && (now === 2 && tl0.can.r > 0.03 || a.um > 0 && tl0.can.r > 0.15); a.um = clamp(a.um + (uon ? k.dt : -k.dt) / 0.6, 0, 1); a.ko = clamp(a.ko + (a.z === 0 ? 2.5 : -2.5) * k.dt, 1.5, 6);
      if (i === 7) { if (a.key === '' && now === 8 && a.at && lvl > 0.35 || a.j > 0) { a.j += k.dt * 3.2; if (a.j >= PI) a.j = now === 8 && a.at ? a.j - PI + 0.001 : 0; } }
      if (a.out) at(a.y, function () { actor(a, i); });
    });
    function actor(a, i) {
      var K = LOOK[a.key] || CAST[i], x = Math.round(a.x), y = Math.round(a.y), st = a.mt > 0 && !(i > 9 && a.z === 0) ? a.d : undefined, c1, c2, f, sk, hr, lg, f8 = a.f8;
      if (f8 >= 0) { c1 = lc(k, K[0], 0.25); sk = lc(k, '#ffd8b8', 0.25); hr = lc(k, '#5a3828', 0.2); lg = lc(k, '#4a3a70');
        if (f8 < 0.3 || f8 > 2.5 && f8 < 3.2) { x = Math.round(f8 < 0.3 ? 65 + f8 * 8 : 71); rect(x, 48, 2, 4, c1); rect(x, 46, 2, 2, sk); hl(x - 1, 45, 4, hr); hl(x, 44, 2, hr); hl(x + 2, f8 < 0.3 ? 50 : 52, 3, lg); hl(x, 52, 2, c1); if (f8 < 0.3) px(x + 3, 47, sk); }
        else if (f8 >= 3.2) { rect(72, 49, 2, 3, c1); rect(72, 47, 2, 2, sk); hl(71, 46, 4, hr); hl(72, 45, 2, hr); hl(71, 52, 4, lg); }
        else { x = Math.round(67 + 4 * smooth01(f8, 0.3, 1.1)); f = f8 < 0.8 ? 2 : f8 < 1.1 ? 1 : 0; rect(x, 51, 4, 2, c1); rect(x - 2, 50, 2, 2, sk); px(x - 3, 50, hr); px(x - 3, 51, hr); hl(x + 4, 52 - f, 3, lg); }
        return; }
      if (a.j > 0) y -= Math.round(Math.sin(a.j) * 4);
      person(x, y, K[0], a.um, CAST[i][2], 1, K[1], st, Math.round(a.cr));
      if (lvl > 0.45 && a.y > 41 && a.y < 50 && st !== undefined) { f = Math.floor(a.d / 1.3) % 2; hl(x - 2, y + 1, 6, '#ffffff', 0.8 * lvl); px(x - 2 - f, y - 1 - f, '#ffffff', lvl); px(x + 3 + f, y - f, '#ffffff', lvl); }
      if (i === 7 && a.key === '' && now === 8 && a.at && Math.sin(a.j) < 0.25) { px(79, 55, '#ffffff'); px(86, 55, '#ffffff'); px(78, 57, '#ffffff'); px(87, 57, '#ffffff'); }
      if (a.key === 'watch' && !ph && a.at && sunny > 0.5 && Math.sin(t * 5) > 0) { c1 = lc(k, K[0], 0.3); px(x - 1, y - 5, c1); px(x + 2, y - 5, c1); }
      if (a.key === 'tray') rect(x - 2, y - 7, 6, 2, lc(k, '#fff8e8', 0.3));
      if (a.key === 'bowl') { c1 = lc(k, '#ff7040', 0.3); hl(x - 1, y - 7, 4, c1); hl(x - 2, y - 6, 6, c1); }
      if (a.key === 'pan') { c1 = lc(k, '#8c98b8', 0.3); rect(x - 1, y - 7, 5, 3, c1); hl(x - 1, y - 7, 5, lc(k, '#e4ecff', 0.3)); hl(x + 4, y - 6, 4, lc(k, '#4a3a70')); }
      if (a.key === 'wob' && a.z === 0) hl(x + 1, y - 4, 3, lc(k, K[0], 0.25));
      if (a.key === 'chase') hl(x + 2, y - 3, 3, lc(k, K[0], 0.25));
      if (a.key === 'kid') person(x, y - a.ko, '#ffc840', 0, '', 1, [-1, '#5a3828', 0]);
      if (a.key === 'kite' && S.kh <= 0) kite();
      if (i === 9 || a.key === 'lan') { f = Math.round(a.q); rect(x + f, y - 2, 2, 2, '#fff0b0'); glow(x + f, y - 2, 2, 2, '#fff0b0'); pool(a.x + a.q + 1, y - 1, 8, '#ffc060', 0.6); }
      if (i > 9 && a.z === 0) { c2 = spot(i); if (now !== 3 || !a.at || Math.abs(Math.sin(c2[2])) < 0.22) return; f = Math.sin(c2[2]) < 0 ? 1 : -1; c1 = lc(k, K[0], 0.25); var xx = a.x, yy = a.y; px(xx - f * 2 + (f < 0 ? 1 : 0), yy - 3, c1); px(xx - f * 3 + (f < 0 ? 1 : 0), yy - 3, c1); px(xx + f * 2 + (f < 0 ? 1 : 0), yy - 4, c1); if (Math.sin(c2[2] * 5) > -0.2) hl(xx - f * 3, yy, 2, lc(k, '#4a3a70')); }
    }
    /* the ball goes out under one player's arm and comes home the same way */
    var f1 = S.act[4]; S.bk = clamp(S.bk + (now === 6 && f1.at && S.act[5].at ? k.dt : -k.dt) / 0.8, 0, 1); if (f1.out && f1.key === 'ball') { var bk = smooth01(S.bk, 0, 1), bx8 = lerp(f1.x + 2, bx7, bk), by8 = lerp(f1.y - 4, by7, bk); at(f1.y + 0.1, function () { rect(bx8, by8, 2, 2, '#ffffff'); }); }
    /* the kite is carried out, let up on its string, wound in again and carried home */
    var kf = S.act[1]; S.kh = kf.key === 'kite' && kf.z === 0 ? clamp(S.kh + (now === 5 && kf.at && wn > 0.45 ? k.dt / 4 : now === 5 && wn > 0.4 ? 0 : -k.dt / 2.4), 0, 1) : 0;
    function kite() { var kh = smooth01(S.kh, 0, 1), kx = lerp(kf.x + 1, 68 + 1.5 * Math.sin(t * 0.6) + 2 * gu(70), kh), ky = lerp(kf.y - 5, 13 - 3.5 * gu(70) * wn + 1.5 * Math.sin(t * 0.9), kh), i, q;
      if (kh > 0) for (i = 0; i <= 20; i++) { q = i / 20; px(lerp(kf.x + 2, kx, q), lerp(kf.y - 4, ky + 4, q) + 3 * Math.sin(q * PI) * kh, '#ffffff', 0.55); }
      poly([[kx, ky - 6], [kx + 5, ky - 1], [kx, ky + 6], [kx - 5, ky - 1]], lc(k, '#ff4f6e', 0.4)); poly([[kx, ky - 6], [kx + 5, ky - 1], [kx, ky - 1]], lc(k, '#ffd040', 0.4)); poly([[kx, ky - 1], [kx, ky + 6], [kx - 5, ky - 1]], lc(k, '#40b8f0', 0.4)); if (kh > 0) for (i = 1; i < 6; i++) rect(kx + i * 2.4 * kh, ky + 6 * kh + (Math.sin(i * 1.1 - t * 5) * 1.6 + i * 0.4) * kh, 2, i % 2 ? 2 : 1, lc(k, i % 2 ? '#ffd040' : '#ff4f6e', 0.4)); }
    /* the hat bowls along by itself until it is off the board */
    if (S.ht >= 0) { S.ht += k.dt * 9; var hq = route(RWIN, S.ht); if (!hq) S.ht = -1; else at(hq[1], function () { var x = Math.round(hq[0]), y = Math.round(hq[1]), hop = Math.round(Math.abs(Math.sin((S.ht - 10) * 0.28)) * 5 * smooth01(hq[0], 60, 66)), c = lc(k, '#6a48b8', 0.3); hl(x - 1, y - 1 - hop, 5, c); rect(x, y - 3 - hop, 3, 2, c); }); }
    /* the fair at night: the wheel comes to a stop, then its lamps go out one by one */
    function fair(i) { return nd * (1 - smooth01(S.nt, 9 + i * 0.8, 9.6 + i * 0.8)); } S.wo += k.dt * 0.42 * smooth01(S.nt, 5, 9); if (S.wo > TAU) S.wo -= TAU;
    /* the green: one piece per page, lowered in and lifted out */
    at(50.5, function () {
      lower(tp0('whl'), 73, function (d) { var cx = 73, cy = 41 + d, r = 8.4, a, i; cap(cx, cy, cx - 5, 51 + d, 1.4, lc(k, '#7a58a8')); cap(cx, cy, cx + 5, 51 + d, 1.4, lc(k, '#7a58a8')); for (i = 0; i < 6; i++) { a = t * 0.42 - S.wo + i * TAU / 6; if (i < 3) line(cx - Math.cos(a) * r, cy - Math.sin(a) * r, cx + Math.cos(a) * r, cy + Math.sin(a) * r, lc(k, '#fff4e0', 0.3)); } ring(cx, cy, 8, lc(k, '#ff6a88', 0.3), 1); for (i = 0; i < 6; i++) { a = t * 0.42 - S.wo + i * TAU / 6; rect(Math.round(cx + Math.cos(a) * r) - 1, Math.round(cy + Math.sin(a) * r), 3, 3, lc(k, ['#ffd040', '#4aa8f0', '#ff7a50', '#fff4e0', '#50c890', '#c078e8'][i], 0.4)); glow(Math.round(cx + Math.cos(a) * r) - 1, Math.round(cy + Math.sin(a) * r), 3, 3, ['#ffe060', '#70c8ff', '#ff9a60', '#fff4e0', '#70f0a8', '#d898ff'][i], fair(i) * smooth01(S.on, i * 1.2, i * 1.2 + 0.8)); } rect(cx - 1, cy - 1, 2, 2, '#fff0b0'); if (nd > 0.02) { for (i = 0; i < 16; i++) { a = i * TAU / 16; glow(Math.round(cx + Math.cos(a) * 8), Math.round(cy + Math.sin(a) * 8), 1, 1, (i + Math.floor(t * 2.5)) % 4 ? '#ff5a48' : '#ffe9a0', fair(i * 0.38) * smooth01(S.on, 5 + i * 0.3, 6 + i * 0.3)); } pool(cx, cy, 12, '#ff7a50', 0.16 * fair(3) * smooth01(S.on, 4, 9)); } });
      lower(tp0('tre'), 72, function (d) { var i, j, y; vl(72, 48 + d, 3, lc(k, '#a05868')); for (y = 0; y < 17; y++) { var hw = (y % 6) * 0.75 + y * 0.26; hl(Math.round(72.5 - hw), 32 + y + d, Math.max(1, Math.round(hw * 2)), y % 6 < 2 && y > 1 ? wh : lc(k, y % 6 < 4 ? '#2f9a80' : '#248070')); } [[71, 37], [75, 39], [69, 42], [73, 43], [77, 45], [67, 47], [73, 47]].forEach(function (q, i) { var b = smooth01(S.on, 1 + i * 1.5, 2.4 + i * 1.5) * (0.75 + 0.25 * Math.sin(t * 1.6 + i * 2)), cc = ['#ffe070', '#ff7080', '#80d8ff'][i % 3]; rect(q[0], q[1] + d, 2, 2, cc, b); glow(q[0], q[1] + d, 2, 2, cc, b); pool(q[0] + 1, q[1] + 1 + d, 4, cc, 0.35 * b); }); rect(71, 29 + d, 3, 3, '#ffe880'); glow(71, 29 + d, 3, 3, '#ffe880'); pool(72.5, 30.5 + d, 8, '#ffc850', 0.45); });
      lower(tp0('flg'), 79, function (d) { var bx = 79 + leanAt(79) * 0.25, i, j; cap(79, 51 + d, bx, 24 + d, 1.4, lc(k, '#fff0e0')); ell(bx, 23 + d, 1.4, 1.4, '#ffd060'); for (i = 0; i < 1; i++) { var yy = 24 + d, pv = yy; for (j = 1; j < 23; j++) { var v = yy + Math.sin(j * 0.33 - t * 7 + i) * (0.4 + j * 0.07) + j * (0.34 - 0.5 * Math.min(1, gu(72 + j) * wn)); line(bx + j - 1, pv, bx + j, v, lc(k, '#fff0e0')); if (j % 5 > 1) vl(bx + j, v, 5 - j % 5 + 1, lc(k, ['#ff5a6a', '#ffd040', '#50c8f0', '#70e090'][(j / 5 + i | 0) % 4], 0.45)); pv = v; } } });
    });
    [[60, 50, 13, 0], [111, 59, 13, 2]].forEach(function (q, qi) { at(q[1] + 0.6, function () { lower(tp0('flg'), q[0], function (d) { var top = q[1] - q[2] + d, v, a; vl(q[0], top, q[2], lc(k, '#fff4e4', 0.2)); for (v = 0; v < 4; v++) { a = (S.pin || 0) * (1 + qi * 0.07) + v * TAU / 4 + qi; var c0 = Math.cos(a), s0 = Math.sin(a), cc = lc(k, ['#ff5a70', '#ffd040', '#40b8f0', '#fff4e8'][(v + qi) % 4], 0.4); poly([[q[0] + 0.5, top + 0.5], [q[0] + 0.5 + c0 * 5.5, top + 0.5 + s0 * 5.5], [q[0] + 0.5 + Math.cos(a + 0.95) * 5, top + 0.5 + Math.sin(a + 0.95) * 5]], cc); } rect(q[0], top, 1, 1, '#ffffff'); }); }); });
    /* partly: a football match that stops to look up whenever a cloud covers the green */
    if (tp0('gol') > 0) {
      [[55, 1], [86, -1]].forEach(function (q) { at(51.8, function () { lower(tp0('gol'), q[0], function (d) { var gc = lc(k, '#ffffff', 0.2); vl(q[0], 44 + d, 9, gc); vl(q[0] - q[1] * 4, 46 + d, 6, gc, 0.8); line(q[0], 44 + d, q[0] - q[1] * 4, 46 + d, gc); for (var i = 0; i < 3; i++) hl(q[0] + (q[1] > 0 ? -3 : 1), 46 + i * 2 + d, 3, gc, 0.5); }); }); });
    }
    /* fog between the rows of the village, and one walker with a lantern */
    if (wF > 0.02) { at(37.5, function () { veil(k, 20, 37, 0.42 * wF, 2 + t * 0.15); }, 1); at(45, function () { veil(k, 30, 46, 0.3 * wF, 4 - t * 0.13); }, 1); at(56.5, function () { veil(k, 40, 57, 0.2 * wF, 1 + t * 0.1); }, 1); }
    /* downpour: roofs gush, rubber ducks take the high street */
    var wG = am('shw'); if (wG > 0.02) { [[42, 31, 5], [64, 25, 12], [90, 36, 7], [61, 37, 7]].forEach(function (q, i) { at(q[1] + q[2] + 1, function () { rect(q[0], q[1], 2, q[2], lc(k, '#d4fbff', 0.3), 0.85 * wG); for (var j = 0; j < 3; j++) px(q[0] + j % 2, q[1] + (t * 16 + j * 4) % q[2], '#ffffff', wG); hl(q[0] - 2, q[1] + q[2], 6, '#ffffff', wG * (0.5 + 0.4 * Math.sin(t * 9 + i))); }); }); }
    /* they float out from behind the blue house, wait for the train, and go over the edge with the flood */
    if (now === 8) { if (!S.dk && B[8] > 0.45) { S.dk = [-1, -8, -19]; S.du = 1; } else if (S.dk) S.du = Math.min(1, S.du + k.dt / 2); } else if (S.dk) { S.du = Math.max(0, S.du - k.dt / 2.2); if (S.du <= 0) S.dk = null; }
    if (S.dk) { [[0, 4.2, 0.6], [1, 2.9, 0.45], [2, 5, 0.95]].forEach(function (q, i) { if (now !== 8 && S.dk[i] < 1.5) return; var R7 = RDK[i], q7 = route(R7, S.dk[i]) || R7[0], tp7 = (S.tr - XDK[i] + n) % n, wt = q7[1] > 46.5 && q7[1] < 50.5 && q7[0] > R7[3][0] - 5 && (tp7 < 52 || tp7 > n - 34), v7 = q7[1] > 57.5 ? 30 : wt || S.du < 1 ? 0 : q[1]; S.dk[i] += k.dt * v7; if (S.dk[i] > rlen(R7)) S.dk[i] = 0; if (S.dk[i] < 0) return;
      var dx = q7[0], dy = q7[1] + Math.round(0.5 + 0.7 * Math.sin(t * 2.6 * q[2] + i * 2)), D = DUCKS[q[0]], al = 1; at(q7[1] + 0.9, function () { lower(S.du, Math.round(dx), function (d0) { spr(D, lcp(k, { y: '#ffd030', Y: '#f0a020', k: '#3a2a50', o: '#ff7030', w: '#ffffff', g: '#209060', c: '#fff0e0', b: '#b0785a', B: '#4a78c8' }, 0.3), dx, dy + d0 - D.length / 2 + 1, 1, al); if (q7[1] < 57.5 && !d0) { if (v7) hl(dx - 6 - (t * 6 % 3), dy + 1, 4, '#ffffff', 0.7 * al); hl(dx + 3, dy + 1, 3, '#ffffff', 0.7 * al); } }); }); }); }
    /* hail: a bench to hide under */
    at(53.5, function () { lower(tp0('ben'), 83, function (d) { rect(79, 47 + d, 9, 2, lc(k, '#c87850', 0.2)); vl(79, 49 + d, 4, lc(k, '#8a4a50')); vl(87, 49 + d, 4, lc(k, '#8a4a50')); }); });
    /* sleet: a tired snowman, icicles, and a pavement nobody trusts */
    at(50.6, function () { lower(tp0('man'), 71, function (d) { var sw = lc(k, '#f4f8ff', 0.25), sd = lc(k, '#b4c4dc', 0.2), tl = 0.8 * Math.sin(t * 0.5); ell(71, 50 + d, 8, 2.2, lc(k, '#d4e4f0', 0.2)); ell(71, 47.4 + d, 5.4, 3.4, sd); ell(70.4, 46.8 + d, 5, 3.1, sw); ell(72, 42 + d, 3.6, 3, sd); ell(71.6, 41.6 + d, 3.2, 2.8, sw); var hx = 74 + tl; ell(hx, 37.4 + d, 2.8, 2.6, sw); px(hx - 1, 37 + d, '#3a2a50'); px(hx + 1, 37 + d, '#3a2a50'); hl(hx + 1, 38 + d, 3, '#ff8030'); rect(hx - 2, 32 + d, 4, 3, lc(k, '#5a4a90')); hl(hx - 3, 35 + d, 6, lc(k, '#5a4a90')); line(68, 43 + d, 64, 46 + d, lc(k, '#8a5a50')); hl(70, 40 + d, 5, lc(k, '#e84a5a', 0.2)); vl(70, 40 + d, 3, lc(k, '#e84a5a', 0.2)); }); });
    if (B[10] > 0.1) [[42, 30, 11], [53, 28, 12], [64, 25, 9], [79, 36, 13], [49, 37, 13]].forEach(function (q, i) { at([36, 34, 37, 42, 43][i] + 0.4, function () { for (var j = 0; j < q[2]; j += 2) { var L = 1 + Math.round(3 * hsh(i * 5 + j)); vl(q[0] + j, q[1], L * clamp(B[10] * 1.4, 0, 1), '#e8f8ff', 0.95); } var u = (t * 0.7 + i * 0.3) % 1; vl(q[0] + 4, q[1] + 3 + u * u * 7, 2, '#c8ecff', B[10]); }); });
    /* lightning: the whole village stands still to watch */
    if (now === 11 && S.act[1].at && S.fz > 0.2 && S.fz < 2.5) at(52.1, function () { line(65, 48, 68, 45, lc(k, '#3a78d8', 0.4)); });
    /* storm: the green's parasol goes over in the first gusts and lies rocking */
    S.psl = tp0('par') <= 0 ? 0 : S.psl + (now === 4 && tp0('par') >= 1 && S.fv > 0.5 && S.psl < 1 ? k.dt / 0.9 : 0); if (tp0('par') > 0) at(52.4, function () { lower(tp0('par'), 62, function (d) { var pq = Math.min(1, S.psl), a = 1.22 * pq * pq + (pq >= 1 ? 0.07 * Math.sin(t * 1.9) * S.fv : 0.05 * Math.sin(t * 3) * S.fv), ca9 = Math.cos(a), sa9 = Math.sin(a), X = function (u, v) { return [62 + u * ca9 + v * sa9, 52 + d + u * sa9 - v * ca9]; }, p0 = X(0, 0), p1 = X(0, 16), i; ell(62, 52.5 + d, 3.4, 1.3, lc(k, '#b8b4d8', 0.2)); cap(p0[0], p0[1], p1[0], p1[1], 1.5, lc(k, '#fff0dc', 0.3)); for (i = 0; i < 4; i++) { var u0 = -8 + i * 4, u1 = u0 + 4, h0 = 5 * Math.sqrt(1 - u0 * u0 / 64), h1 = 5 * Math.sqrt(1 - u1 * u1 / 64); poly([X(u0, 11), X(u0, 11 + h0), X((u0 + u1) / 2, 11 + 5 * Math.sqrt(1 - (u0 + 2) * (u0 + 2) / 64)), X(u1, 11 + h1), X(u1, 11)], lc(k, i % 2 ? '#fff4e4' : '#ff5a70', 0.35)); } }); });
    /* timber crane beside the front rail */
    var ca = 0, dn = 0, held = 0; if (S.hold > 0) { var h9 = S.hold; ca = smooth01(h9, 2.2, 5) * (1 - smooth01(h9, 7.6, 10)); dn = h9 < 2.2 ? smooth01(h9, 0, 0.8) * (1 - smooth01(h9, 1.2, 2.2)) : smooth01(h9, 5, 6.2) * (1 - smooth01(h9, 6.6, 7.6)); held = h9 > 0.9 && h9 < 6.4 ? 1 : 0; if (h9 >= 6.4) S.load = 1; }
    var jo7 = S.hold ? 0 : Math.sin(t * 0.5) * 0.35 + 0.35; S.jo = S.jo === undefined ? jo7 : S.jo + (jo7 - S.jo) * Math.min(1, k.dt * 2.5);
    at(52, function () { lower(tp0('cra'), 77, function (d) {
      for (var i = 0; i < 3; i++) { var lx = 82 + (i === 2 ? 1 : 0), ly = 49 - i * 3 + d, lw = i === 1 ? 8 : i ? 7 : 9; rect(lx, ly, lw, 2, lc(k, '#e88c58')); hl(lx, ly, lw, lc(k, '#ffc890')); rect(lx, ly, 2, 2, lc(k, '#fff0c8')); }
      var jx = 77 + 10 * Math.cos(ca * PI * 0.97 + S.jo), jy = 30 + d, red = lc(k, '#f0506a', 0.15), hy = lerp(38, 46, dn) + d; rect(75, 33 + d, 4, 19, red); rect(73, 50 + d, 8, 2, lc(k, '#6a58b8')); for (i = 0; i < 5; i++) px(77, 35 + i * 4 + d, lc(k, '#ffd0c0')); rect(73, 31 + d, 8, 7, lc(k, '#6a58b8', 0.2)); rect(74, 33 + d, 3, 3, lc(k, '#d8f0ff', 0.2)); cap(77.5, 32 + d, jx, jy, 1.8, red); cap(77.5, 32 + d, 77.5 - (jx - 77) * 0.4, 32 + d, 2.4, lc(k, '#7a58a8')); vl(jx, jy, hy - jy, lc(k, '#5a4a78')); if (held) { rect(jx - 4, hy, 9, 3, lc(k, '#f0a060')); hl(jx - 4, hy, 9, lc(k, '#ffd090')); } else rect(jx - 1, hy, 2, 2, lc(k, '#5a4a78')); }); });
    at(56, function () { lower(tp0('cra'), 111, function (d) { [[106, 55], [113, 55], [109, 51]].forEach(function (q, i) { rect(q[0], q[1] - 1 + d, 7, 4, lc(k, '#ffd864')); hl(q[0], q[1] - 1 + d, 7, lc(k, '#fff2b0')); vl(q[0] + 2, q[1] - 1 + d, 4, lc(k, '#e08850')); }); }); });
    /* boats: two sails in sun, a paddle boat when the lane floods */
    /* the sails tie up out of sight behind the mill when the weather turns */
    if (S.bo < 1) [0, 1].forEach(function (i) { S.sl = (S.sl || 0) + k.dt * (0.15 + 0.55 * wW * (0.4 + gu(33))); var bo = smooth01(S.bo, 0, 1), x = lerp(34 + Math.sin(S.sl + i * (3 - 1.9 * wW)) * (4.5 + 1.5 * wW), 49, bo), hl9 = wW * wn * (1 + 2.5 * gu(33)), y = lerp(41 + i * 2.2, 41 + i, bo); at(y, function () { hl(x - 2, y, 5, lc(k, i ? '#e84a6a' : '#4a68d0')); for (var j = 0; j < 5; j++) hl(x + hl9 * (5 - j) / 5, y - 6 + j, 1 + j * 0.7, lc(k, i ? '#fff8f0' : '#ffd860', 0.3)); }); });
    /* the paddle boat is set down once the lane is full; at each end it stops and swings round */
    if (S.bt > 0.01) { S.bc = (S.bc || 0) + k.dt; var b9 = (S.bc + 8) % 52, bq = b9 % 26, bu = smooth01(bq, 0, 23), bs = Math.cos(PI * smooth01(bq, 23, 26)); if (b9 >= 26) { bu = 1 - bu; bs = -bs; } var bx = 30 + 56 * bu, bz9 = Math.abs(bs), mv9 = bq < 23 ? Math.sin(PI * bq / 23) : 0; at(47.5, function () { lower(S.bt, bx, function (d) { var by2 = lerp(43, 47, smooth01(bu, 0.1, 0.35)) + Math.round(0.5 + 0.5 * Math.sin(t * 2)) * 0.6 + d, i;
      function bar(c, y, w, h, col) { var ww = Math.max(3, Math.round(w * bz9)); rect(Math.round(bx + c * bz9 - ww / 2 + 0.5), y, ww, h, col); }
      bar(0, by2 - 2, 13, 2, lc(k, '#fff8f0', 0.2)); bar(0, by2, 11, 1, lc(k, '#e8485a', 0.2)); bar(1, by2 - 5, 8, 3, lc(k, '#fff0d8', 0.2)); for (i = 0; i < 3; i++) if (bz9 > 0.6 || i === 1) rect(bx + (i * 3 - 2) * bz9, by2 - 4, 1, 2, '#ffc850'); rect(bx - 1, by2 - 9, 2, 4, lc(k, '#e8485a', 0.2)); hl(bx - 1, by2 - 9, 2, lc(k, '#4a3a70')); var wx = bx - bs * 6, wr = 2.6 * Math.max(0.55, bz9); ell(wx, by2 - 2, wr, 2.6, lc(k, '#ff8a50', 0.2)); for (i = 0; i < 2; i++) { var a = bx * 0.95 + i * PI / 2; line(wx - Math.cos(a) * wr * 0.75, by2 - 2 - Math.sin(a) * 2, wx + Math.cos(a) * wr * 0.75, by2 - 2 + Math.sin(a) * 2, '#fff0d0'); } for (i = 0; i < 3; i++) { var u = (t * 0.6 + i / 3) % 1; ell(bx - bs * u * 6 * mv9, by2 - 11 - u * 5, 1 + u * 1.3, 1 + u, '#ffffff', 0.8 * (1 - u)); if (!d) hl(wx - bs * (2 + u * 7), by2, 2, '#ffffff', mv9 * (1 - u)); } }); }); } else S.bc = 0;

    /* ---- the train: a different one leaves the tunnel for each weather ---- */
    var tv = [14, 14, 14, 14, 14, 14, 14, 5, 11, 14, 9, 12][now]; if (now === 4 || now === 11) { var dd = ((now === 4 ? TPARK : TWAIT) - S.tr + n) % n; tv = dd > n - 3 ? 0 : Math.min(17, dd * 0.7 + 0.4); if (dd < 0.25) tv = 0; else if (dd < 30 && tv < S.v - 2.5) tv = 14; }
    if (S.hold > 0 || now === 1 && !ph && S.liv[2] === 1 && tl0.cra.p >= 1) { var ds = (TLOAD - S.tr + n) % n; if (S.hold > 0 || ds < 0.4) { S.hold += k.dt * (now === 1 ? 1 : 2.4); tv = 0; if (S.hold > 10.5) { S.hold = 0; S.tr = (TLOAD + 1) % n; tv = 5; } } else if (ds < 20 && ds * 0.8 > S.v - 2.5) tv = Math.max(2.5, ds * 0.8); }
    S.v += (tv - S.v) * Math.min(1, k.dt * (tv < S.v ? (now === 4 || now === 11 || now === 1 || S.hold > 0 ? 8 : 0.9) : 1)); if (tv === 0) S.v = 0; var o0 = S.tr; S.tr = (S.tr + k.dt * S.v) % n;
    if (S.liv[0] === 3 || S.liv[0] === 10) for (i = -3; i < 3; i++) S.cv[(Math.floor(S.tr) + i + n) % n] = 0;
    var LEN = [12, 11, 11, 11], pos = S.tr, lead = TRK[Math.floor(S.tr)], LC = ['#e84a4a', '#2fa088', '#3a78e0', '#ff8a30', '#e84a4a', '#8a58d8', '#ffb424', '#4a6aa8', '#18a8a0', '#e84a4a', '#58b850', '#6a58c8', '#38509c'], CC = [['#ffc040', '#4a9ae8', '#ffc040'], ['#7c5cb0', '#c85878', '#c85878'], ['#fff0d8', '#ff7088', '#fff0d8'], ['#e84a6a', '#4a68d0', '#e84a6a'], ['#ffc040', '#4a9ae8', '#ffc040'], ['#fff0d8', '#38c0b0', '#fff0d8'], ['#50b8e8', '#ff7a9a', '#58c070'], ['#a86078', '#d8b080', '#a86078'], ['#ffd850', '#ff8060', '#ffd850'], ['#fff4e0', '#4a9ae8', '#fff4e0'], ['#e09040', '#a0a8b8', '#e09040'], ['#ffb850', '#e87890', '#ffb850'], ['#5a68c8', '#4c58b0', '#5a68c8']];
    LEN.forEach(function (len, ci) {
      var hid = inTun(TRK[Math.floor((pos + n) % n)][2]) && inTun(TRK[Math.floor((pos - len + n * 2) % n)][2]); if (hid) { S.liv[ci] = live(ci); if (ci === 2) S.load = 0; }
      var lv = S.liv[ci];
      for (var s = 0; s < len; s++) (function (s, ci, lv) { var id = Math.floor(((pos - s) % n + n) % n), p = TRK[id]; if (inTun(p[2])) return; var z = 0.8 + 0.35 * (p[1] - 25) / 29; at(p[1] + 1, function () {
        var x = Math.round(p[0]), y = Math.round(p[1]), h = Math.round((ci ? 7 : 6) * z), em = 0.15 + k.la * 0.2 + k.nightF * 0.25, body = lc(k, ci ? CC[lv][ci - 1] : LC[lv], em), roof = mix(lc(k, '#fff4e4'), wh, smooth01(sn, 0.1, 0.41));
        if (!ci) { if (s > 7) h += 2; rect(x, y - h, 2, h, body); rect(x, y - h, 2, 1, s > 7 ? mix(lc(k, '#5a4a88'), wh, smooth01(sn, 0.1, 0.41)) : mix(body, '#ffffff', 0.35)); rect(x, y - 1, 2, 1, lc(k, '#5a4a78')); if (s === 3 || s === 4) { rect(x, y - h - 3, 1, 3, lc(k, '#5a4a88')); px(x, y - h - 4, lc(k, '#ffc040')); } if (s === 9 || s === 10) rect(x, y - h + 2, 1, 2, mix(lc(k, '#e8f4ff'), '#ffe890', k.la)); }
        else if (lv === 1 && ci === 1) { rect(x, y - 5, 2, 5, body); rect(x, y - 6 - (s > 2 && s < 8 ? 1 : 0), 2, 2, lc(k, s % 3 ? '#4a4078' : '#7468a8')); rect(x, y - 1, 2, 1, lc(k, '#5a4a78')); }
        else if (lv === 1) { rect(x, y - 3, 2, 2, body); rect(x, y - 1, 2, 1, lc(k, '#5a4a78')); if (ci === 3) { if (s > 0 && s < 10) { rect(x, y - 7, 2, 4, lc(k, s % 5 === 2 ? '#e08850' : '#ffd864')); rect(x, y - 7, 2, 1, lc(k, '#fff2b0')); } } else if (s === 0 || s === 10) rect(x, y - 6, 1, 3, lc(k, '#7a58a8')); else if (S.load) { rect(x, y - 6, 2, 3, lc(k, '#f0a060')); rect(x, y - 6, 2, 1, lc(k, '#ffd090')); } }
        else if (lv === 3 && ci === 2) { rect(x, y - 3, 2, 3, body); if (s > 0 && s < 10) rect(x, y - (s % 4 ? 7 : 6), 2, 4, lc(k, ['#ffd048', '#50c890', '#ff7090'][(s / 3 | 0) % 3], 0.2)); if (s % 3 === 1) rect(x, y - 7, 1, 4, '#ffffff'); }
        else { rect(x, y - h, 2, h, body); if (lv === 12) rect(x, y - 3, 2, 1, lc(k, '#ffd860', 0.3)); rect(x, y - h, 2, 1, roof); rect(x, y - 1, 2, 1, lc(k, '#5a4a78')); }
        if (!ci && s === 0) { rect(x, y - 4, 2, 2, '#fff4c0', 0.5 + 0.5 * k.la); glow(x, y - 4, 2, 2, '#fff4c0'); pool(x + 1, y - 3, 8, '#ffd070', 0.5 * k.la); }
      });
        if (ci && !(lv === 1) && !(lv === 3 && ci === 2) && s > 1 && s < 9 && s % 4 !== 1) at(p[1] + 1.9, function () { glow(p[0], Math.round(p[1]) - Math.round(7 * z) + 2, 1, 2, lv === 12 ? (ci === 1 ? '#ffd890' : '#a878c8') : '#ffe890', k.la * (lv === 12 && ci > 1 ? 0.55 : 1)); rect(Math.round(p[0]), Math.round(p[1]) - Math.round(7 * z) + 2, 1, 2, mix(lc(k, '#e8f4ff'), '#ffe890', k.la)); });
      })(s, ci, lv); pos -= len + 1.5; });
    /* plough blade and the powder it throws */
    if (S.liv[0] === 3 && !inTun(lead[2])) { var nx = TRK[Math.floor(S.tr + 3) % n], sd = nx[0] > lead[0] ? 1 : -1; at(lead[1] + 1.5, function () { poly([[lead[0] - sd, lead[1] - 5], [lead[0] + sd * 4, lead[1] + 2], [lead[0] - sd, lead[1] + 2]], lc(k, '#ffd048', 0.2)); for (var i = 0; i < 9; i++) { var u = (t * 1.3 + i / 9) % 1, s2 = i % 2 ? 1 : -1; rect(lead[0] + sd * (3 + u * 3) + (i % 3), lead[1] - 1 - Math.sin(u * PI) * (4 + i % 3 * 2) + s2 * u * 4, 2, 2, '#ffffff', 1 - u * 0.7); } }); }
    /* sleet: a sweeper with a round brush flinging slush */
    if (S.liv[0] === 10 && !inTun(lead[2])) { var nx2 = TRK[Math.floor(S.tr + 3) % n], sd2 = nx2[0] > lead[0] ? 1 : -1; at(lead[1] + 1.5, function () { var bx = lead[0] + sd2 * 3, by = lead[1] - 1; ell(bx, by, 3.8, 3.8, lc(k, '#ffb030', 0.2)); for (var i = 0; i < 3; i++) { var a = t * 5 + i * TAU / 3; cap(bx, by, bx + Math.cos(a) * 3, by + Math.sin(a) * 3, 1.2, lc(k, '#c05030', 0.2)); } for (i = 0; i < 8; i++) { var u = (t * 1.2 + i / 8) % 1; rect(bx + sd2 * (3 + u * 9), by - Math.sin(u * PI) * (4 + i % 3 * 2) + u * 3, 2, i % 2 ? 2 : 1, lc(k, i % 3 ? '#c8d0dc' : '#a08478', 0.2), 1 - u * 0.6); } }); }
    var hbo = !inTun(lead[2]) && !inTun(TRK[Math.floor(S.tr + 15) % n][2]) && !inTun(TRK[Math.floor(S.tr + 26) % n][2]); S.hb = clamp((S.hb || 0) + (hbo ? k.dt : -k.dt) / 0.7, 0, 1);
    if ((wF > 0.02 || nd > 0) && S.hb > 0 && !inTun(lead[2])) at(60, function () { var a2 = TRK[Math.floor(S.tr + 15) % n]; if (inTun(a2[2])) return; for (var i = 5; i >= 0; i--) { var f = i / 5, r = 2.4 + i * 1.1; ell(lerp(lead[0], a2[0], f), lerp(lead[1] - 3, a2[1] - 1, f), r * 1.2, r, t3(k, '#ffe08c', '#ffd890', '#ffe0a0'), 0.3 * wF * (1 - nd) * S.hb * (1 - f * 0.6)); } });
    /* signals: red when the train is close, and all through a storm */
    [[18, 55, 2.3, 3.4], [103, 56, 0.2, 1.3]].forEach(function (q) { at(q[1] + 3, function () { var on = now === 4 || now === 11 || lead[2] > q[2] && lead[2] < q[3], x = q[0], y = q[1]; vl(x, y - 11, 13, lc(k, '#f4f0ff')); rect(x - 2, y - 17, 5, 8, lc(k, '#54487e')); rect(x - 1, y - 16, 3, 2, on ? '#ff5a50' : lc(k, '#8a5070')); rect(x - 1, y - 12, 3, 2, on ? lc(k, '#4a7a78') : '#50f0a0'); glow(x - 1, on ? y - 16 : y - 12, 3, 2, on ? '#ff5a50' : '#50f0a0'); pool(x, on ? y - 15 : y - 11, 6 + 3 * wT + 5 * wF, on ? '#ff4030' : '#30e080', 0.35 + 0.2 * wT); }); });
    Q.sort(function (a, b) { return a[0] - b[0]; }); if (!(nd > 0)) for (i = 0; i < Q.length; i++) Q[i][1](); else {
      var zb = 0; for (i = 0; i < Q.length; i++) { var qi = Q[i]; if (qi[2] || qi[0] > zb + 1.6) { if (zb) mark(Math.round(zb)); zb = qi[0]; } curY = Math.round(qi[0]); qi[1](); if (qi[2]) SNP.set(fb); } mark(Math.round(zb)); evening(); }
    /* evening: the sun has gone behind the hill, later the moon stands over it */
    function evening() {
      var Math = MATH, F = fb, W = WW, H = HH, gs = Math.min(1, wC + wW + wP + wH), mo = Math.min(1, wC + wW + wP + wH + wS), nn = nd * nF, q, c, x, y, p, i, h, X, Y, z, r, g, b, lu, o0, o1, o2, n0, n1, n2;
      var sh = [0, 0, 0], ns = [0, 0, 0], V = []; for (i = 0; i < 21; i++) V[i] = 0;
      for (q = 0; q < NP; q++) { if (w[q] < 0.002) continue; for (c = 0; c < 3; c++) { sh[c] += w[q] * DUSK[q][c]; ns[c] += w[q] * NIGHT[q][c]; } var E = EVC[q] || EVC[0], g9 = w[q] / (wC + wW + wP + wH + 1e-6); if (EVC[q]) for (i = 0; i < 21; i++) V[i] += g9 * E[i]; }
      var bd = [0, 0, 0, 0, 0, 0]; for (q in BAND) for (i = 0; i < 6; i++) bd[i] += w[q] * BAND[q][i]; var bA = 0; for (q in BAND) bA += w[q];
      for (c = 0; c < 3; c++) { sh[c] *= 1 + 0.5 * fl * wL; ns[c] *= 1 + 0.9 * fl * wL; }
      /* mean colour of the board, so that the ground can be laid down calm and even */
      var a0 = 0, a1 = 0, a2 = 0, an = 0; for (y = 24; y < 60; y += 2) for (x = y % 4 ? 0 : 1, p = y * W + x; x < W; x += 2, p += 2) if (!DP[p]) { i = p * 3; if (F[i + 2] > F[i] * 1.35 && F[i + 2] > F[i + 1] * 1.04) continue; a0 += F[i]; a1 += F[i + 1]; a2 += F[i + 2]; an++; } if (!an) an = 1; a0 /= an; a1 /= an; a2 /= an; var aL = a0 * 0.35 + a1 * 0.5 + a2 * 0.15;
      /* the hill's shadow comes over the board from the right */
      var hs = smooth01(nd, 0.25, 1), X0 = 150 - 58 * hs - 9 * (1 - Math.exp(-S.ds / 45)) - 110 * nF + 60 * wH - 14 * wP - 7 * wW, warm = 1 - nF;
      function sunAt(x, y) { var e = X0 + (y - 43) * (y - 43) * 0.055 - x; return e < -7 ? 0 : e > 7 ? 1 : (e + 7) / 14; }
      /* one long plain shadow for every foot that stands on the board */
      SHD.fill(0); var wz = tp0('whl') >= 1, len = 0.5 + 1.1 * hs; function inWheel(x, y) { return wz && (x - 73) * (x - 73) + (y - 41) * (y - 41) < 130; }
      if (gs > 0.02 && nF < 1 && S.dw < 1) for (y = 24; y < 60; y++) for (x = 0, p = y * W; x < W; x++, p++) { z = DP[p]; if (z < 2 || DP[p + W] || z - 1 - y > 1 || y - z > 1) continue; for (h = 1; h < 20 && DP[p - h * W] > z - 3 && DP[p - h * W] > 1; h++); for (i = 1, c = Math.round(h * len); i <= c; i++) { X = x - i; if (X < 0 || inWheel(X, y - 1)) break; q = (y + 1 + Math.round(i * 0.1)) * W + X; if (q < W * H) { SHD[q] = 1; if (h > 5) SHD[q - W] = 1; } } }
      for (y = 0; y < H; y++) {
        var v = Math.min(1, y / 20), lo = v * v, ref = 0; if (y < 21) for (i = 2; i < 60; i += 9) { p = (y * W + i) * 3; if (!DP[y * W + i] && F[p] <= 0.84 * F[p + 2]) { c = F[p] * 0.35 + F[p + 1] * 0.5 + F[p + 2] * 0.15; ref = !ref ? c : y < 16 ? Math.min(ref, c) : Math.max(ref, c); } }
        for (x = 0, p = y * W; x < W;) {
          z = DP[p]; var e = x + 1, s0 = x; if (z > 1) while (e < W && DP[y * W + e] > 1 && Math.abs(DP[y * W + e] - z) < 3) e++; var n9 = e - x;
          for (; x < e; x++, p++) {
            i = p * 3; r = F[i]; g = F[i + 1]; b = F[i + 2]; lu = r * 0.35 + g * 0.5 + b * 0.15; z = DP[p];
            o0 = r * sh[0]; o1 = g * sh[1]; o2 = b * sh[2]; n0 = r * ns[0]; n1 = g * ns[1]; n2 = b * ns[2];
            var near = NEAR[x], d0, d1, d2, k9;
            if (z === 0 && y < 21) { /* the painted sky */
              var cl = r > 0.84 * b && y < 20 && !(S.dw > 0 && (x - 88) * (x - 88) + (y - 8) * (y - 8) < 110), u = lo * (0.45 + 0.55 * near), m = 1 - Math.abs(v - 0.55) * 1.8; if (m < 0) m = 0; k9 = cl || !ref ? 1 : Math.min(1, 0.45 + 0.57 * (lu / ref) * (lu / ref));
              if (gs > 0.01) {
                d0 = V[6] + (V[3] - V[6]) * v; d1 = V[7] + (V[4] - V[7]) * v; d2 = V[8] + (V[5] - V[8]) * v; d0 += (V[0] - d0) * u; d1 += (V[1] - d1) * u; d2 += (V[2] - d2) * u;
                if (cl) { q = i + W * 6; var un = F[q] <= 0.84 * F[q + 2] || DP[p + W + W]; c = un ? 0.9 : 0.25; d0 = d0 * 0.8 * (1 - c) + V[15] * c; d1 = d1 * 0.72 * (1 - c) + V[16] * c; d2 = d2 * 0.85 * (1 - c) + V[17] * c; }
                else { d0 *= k9; d1 *= k9; d2 *= k9; }
                o0 += (d0 - o0) * gs; o1 += (d1 - o1) * gs; o2 += (d2 - o2) * gs;
              }
              if (wM > 0.02 && y > 16 && y < 20) { c = wM * warm * (y === 18 ? 1 : 0.55) * (0.35 + 0.65 * near); o0 += (250 - o0) * c; o1 += (196 - o1) * c; o2 += (120 - o2) * c; }
              if (wS > 0.02) { c = wS * lo * near * 0.55; o0 += (240 - o0) * c; o1 += (180 - o1) * c; o2 += (170 - o2) * c; }
              if (bA > 0.01) { c = lo * v * 0.9 * k9 * k9; if (lu > ref * 1.05) c *= 0.8; m = w[1] > 0.02 ? 1 - w[1] / bA : 1; o0 += (bd[0] / bA - o0) * c * bA * m; o1 += (bd[1] / bA - o1) * c * bA * m; o2 += (bd[2] / bA - o2) * c * bA * m; n0 += (bd[3] / bA - n0) * c * bA; n1 += (bd[4] / bA - n1) * c * bA; n2 += (bd[5] / bA - n2) * c * bA; }
              if (gs > 0.01 && nF > 0) { c = cl ? 1.5 : k9; n0 += ((12 + 58 * lo) * c - n0) * gs; n1 += ((20 + 88 * lo) * c - n1) * gs; n2 += ((56 + 104 * lo) * c - n2) * gs; }
            } else if (z === 1) { /* the hill: one dark shape with a burning edge */
              c = 0.62 + 0.38 * lu / 150; d0 = V[9] * c; d1 = V[10] * c; d2 = V[11] * c; c = 1 - 0.35 * (1 - gs); 
              var ed = lu > 120 && y >= HTOP[x] ? y - HTOP[x] : 9; ed = ed < 1 ? 1 : ed < 2 ? 0.45 : 0;
              if (ed) { k9 = ed * (0.35 + 0.65 * near); d0 += (255 - d0) * k9; d1 += (196 - d1) * k9; d2 += (92 - d2) * k9; }
              o0 = o0 * c + (d0 - o0 * c) * gs; o1 = o1 * c + (d1 - o1 * c) * gs; o2 = o2 * c + (d2 - o2 * c) * gs;
              if (ed && wM + wS + wI > 0.02) { k9 = ed * near * (0.6 * wM + 0.5 * wS + 0.25 * wI); o0 += (240 - o0) * k9; o1 += (200 - o1) * k9; o2 += (170 - o2) * k9; }
              n0 *= 0.8; n1 *= 0.8; n2 *= 0.9; if (mo > 0.02) { c = 1 - Math.hypot(x - 84, y - 18) / 36; if (c > 0) { c *= mo * (0.5 + lu / 200); n0 += 34 * c; n1 += 48 * c; n2 += 76 * c; } } if (ed && mo > 0.02) { k9 = ed * 0.6 * mo; n0 += (140 - n0) * k9; n1 += (164 - n1) * k9; n2 += (220 - n2) * k9; }
            } else if (z > 1) { /* things: dark towards us, a lit right edge */
              if (r > 1.7 * b && g > 1.25 * b && g > 0.55 * r) { o0 += r * 0.36; o1 += g * 0.1; n0 += r * 0.18; n1 += g * 0.05; }
              if (wI > 0.02 && z > 46 && x > 60 && x < 88 && lu > 135 && b > r * 0.85 && r > b * 0.65) { o0 += 84 * wI; o1 += 72 * wI; o2 += 58 * wI; n0 += 92 * wI; n1 += 78 * wI; n2 += 62 * wI; }
              var su = sunAt(x, Math.min(z, 58)), rg = n9 === 1 ? 0.3 : x === e - 1 ? 1 : x === e - 2 && n9 > 6 ? 0.5 : 0;
              if (gs > 0.01) {
                if (z > 48 && z < 52 && inWheel(x, y)) { d0 = 52; d1 = 30; d2 = 66; rg = 0; } else if (z < 49 && wz && (x - 73) * (x - 73) + (y - 41) * (y - 41) < 90) { k9 = aL / 170 * 0.98; d0 = V[18] * k9; d1 = V[19] * k9; d2 = V[20] * k9; rg = 0; } else { d0 = r * V[12] * 1.05; d1 = g * V[13]; d2 = b * V[14]; }
                k9 = rg * (0.3 + 0.7 * su) * (1 - 0.6 * nF); d0 += (Math.min(255, r * 0.4 + 170) - d0) * k9; d1 += (Math.min(255, g * 0.4 + 112) - d1) * k9; d2 += (Math.min(255, b * 0.3 + 44) - d2) * k9;
                o0 += (d0 - o0) * gs; o1 += (d1 - o1) * gs; o2 += (d2 - o2) * gs;
              }
              if (mo > 0.02 && nF > 0) { n0 = n0 * 1.25; n1 = n1 * 1.25; n2 = n2 * 1.25; if (y && DP[p - W] < z - 2 && n9 > 2) { n0 += 84 * mo; n1 += 104 * mo; n2 += 138 * mo; } if (z > 48 && z < 52 && inWheel(x, y)) { n0 = r * 0.42 + 58; n1 = g * 0.42 + 70; n2 = b * 0.42 + 108; } }
            } else if (y < 60) { /* the board */
              var wa = b > r * 1.35 && b > g * 1.04;
              if (gs > 0.01) {
                su = sunAt(x, y) * (1 - 0.88 * SHD[p]);
                if (wa) { d0 = r * 0.5 + (V[3] - r * 0.5) * 0.35; d1 = g * 0.55 + (V[4] - g * 0.55) * 0.35; d2 = b * 0.6 + (V[5] - b * 0.6) * 0.35; d0 += 90 * su; d1 += 52 * su; }
                else { var f0 = r + (a0 - r) * 0.6, f1 = g + (a1 - g) * 0.6, f2 = b + (a2 - b) * 0.6, fl9 = f0 * 0.35 + f1 * 0.5 + f2 * 0.15; k9 = fl9 / 170; d0 = f0 * V[12] * 0.62; d1 = f1 * V[13] * 0.86; d2 = f2 * V[14] * 0.98; d0 += (V[18] * k9 * 0.85 + f0 * 0.15 - d0) * su; d1 += (V[19] * k9 * 0.85 + f1 * 0.12 - d1) * su; d2 += (V[20] * k9 * 0.85 + f2 * 0.05 - d2) * su; }
                o0 += (d0 - o0) * gs; o1 += (d1 - o1) * gs; o2 += (d2 - o2) * gs;
              }
              if (mo > 0.02 && nF > 0 && !wa) { k9 = lu > aL * 1.16 ? 1 + 1.1 * mo : 1; f0 = r + (a0 - r) * 0.4 * mo; f1 = g + (a1 - g) * 0.4 * mo; f2 = b + (a2 - b) * 0.4 * mo; n0 = f0 * ns[0] * k9; n1 = f1 * ns[1] * k9; n2 = f2 * ns[2] * k9; }
            }
            if (wF > 0.02) { c = wF * Math.max(0, 1 - Math.hypot(x - 90, (y - 16) * 1.5) / 78); c = c * c * (z === 1 ? 0.5 : 0.95); o0 += (255 - o0) * c; o1 += (206 - o1) * c; o2 += (142 - o2) * c; }
            if (S.dw > 0) { o0 += (F[i] - o0) * S.dw; o1 += (F[i + 1] - o1) * S.dw; o2 += (F[i + 2] - o2) * S.dw; }
            o0 += (n0 - o0) * nF; o1 += (n1 - o1) * nF; o2 += (n2 - o2) * nF;
            r += (o0 - r) * nd; g += (o1 - g) * nd; b += (o2 - b) * nd; if (S.dw > 0 && z === 0 && y < 21 && x > 76 && (x - 88) * (x - 88) + (y - 8) * (y - 8) < 144) { c = S.dw * smooth01(nF, 0.02, 0.3); q = (y * W + 76) * 3; r += (F[q] - r) * c; g += (F[q + 1] - g) * c; b += (F[q + 2] - b) * c; }
            F[i] = r > 255 ? 255 : r; F[i + 1] = g > 255 ? 255 : g; F[i + 2] = b > 255 ? 255 : b;
          } } }
      function put(x, y, col, a, z) { if (x < 0 || x >= W || y < 0 || y >= H || DP[y * W + x] > z + 1) return; px(x, y, col, a); }
      function open(x, y) { return x >= 0 && x < W && y >= 0 && y < 21 && !DP[y * W + x]; }
      /* the sun's last piece, torn clouds in the wind, then stars and the moon rising from behind the hill */
      if (sun > 0.02 && S.sd < 13) for (y = -5; y < 6; y++) for (x = -5; x < 6; x++) if (x * x + y * y < 18 && open(88 + x, Math.round(8 + S.sd) + y)) px(88 + x, Math.round(8 + S.sd) + y, '#ffd070', sun * nd * warm * (1 - S.dw));
      if (wW > 0.02 && warm > 0.02) [[70, 5, 15], [112, 3, 12], [30, 19, 17], [62, 15, 13], [122, 13, 9], [6, 12, 9]].forEach(function (q, i) { var cx = (q[0] + t * (1.1 + i * 0.13)) % 160 - 16, hw = q[2]; for (x = -hw; x <= hw; x++) { var th = (1 - x * x / hw / hw) * (1.5 + Math.sin(x * 0.38 + i * 2) * 0.6 + Math.sin(x * 0.17 + i) * 0.4); for (y = 0; y < th * 2; y++) { X = Math.round(cx) + x; z = q[1] - y; if (open(X, z)) px(X, z, y === 0 ? '#ffb458' : y === 1 ? '#e87048' : '#8a5668', wW * nd * warm * (1 - S.dw) * (i === 5 ? 0.5 : 0.9)); } } });
      if (nn > 0.1) { for (i = 0; i < 34; i++) { x = Math.floor(hsh(i * 7 + 3) * W); y = Math.floor(hsh(i * 3 + 11) * 20); q = (y * W + x) * 3; if (!open(x, y) || x < 62 && y < 18 && i % 3 || F[q] > 0.45 * F[q + 2] || (x - 78) * (x - 78) + (y - 8) * (y - 8) < 50 || (x - 121) * (x - 121) + (y - 15) * (y - 15) < 40) continue; px(x, y, '#dfe6ff', nn * (wC + wW + 0.6 * wP) * (0.5 + 0.2 * Math.sin(t * 0.6 + i))); }
        [[78, 8, wC + wP + wW], [121, 15, wH + wS]].forEach(function (q) { var up = smooth01(nF, 0.3, 1) * Math.min(1, q[2]), my = Math.round(q[1] + 18 * (1 - up)), ma = nd * Math.min(1, up * 3); if (up > 0.02) for (y = -9; y < 10; y++) for (x = -9; x < 10; x++) if (open(q[0] + x, my + y)) { h = x * x + y * y; if (h < 13) px(q[0] + x, my + y, (x - 2) * (x - 2) + (y + 1) * (y + 1) < 3 ? '#d8d4c8' : '#fff6dc', ma); else if (h < 80) addpx(q[0] + x, my + y, '#8898d0', 0.3 * ma * (1 - h / 80)); } }); }
      /* water keeps a skin of light: glints, and streaks under every lit pane */
      for (i = 0; i < 9; i++) { x = Math.round(24 + (i * 5.3 + t * 0.7) % (18 + 12 * lvl)); y = 40 + i * 2 % 5; p = y * W + x; if (!DP[p] && F[p * 3 + 2] > F[p * 3]) hl(x, y, 3, nF > 0.5 ? '#c8d8ff' : '#ffd890', 0.6 * nd * (nF > 0.5 ? mo * (2 * nF - 1) : gs * sunAt(x, y) * (1 - 2 * nF))); }
      function lampAt(i) { var a = lamp(i); if (now !== 4 && now !== 11 && (i === 1 || i === 2)) a *= 1 - smooth01(S.nt, 9 + i * 2.5, 10 + i * 2.5) * 0.93; return a; }
      function spill9(cx, cy, rx, ry, a) { if (a < 0.02) return; for (var y = Math.floor(cy - ry); y <= cy + ry; y++) for (var x = Math.max(0, Math.floor(cx - rx)); x <= cx + rx && x < W; x++) { var p = y * W + x, d = 1 - (x - cx) * (x - cx) / rx / rx - (y - cy) * (y - cy) / ry / ry; if (d <= 0 || y >= 60 || DP[p]) continue; d = Math.min(1, d * 1.5) * a; p *= 3; F[p] = Math.min(255, F[p] + 150 * d); F[p + 1] = Math.min(255, F[p + 1] + 98 * d); F[p + 2] = Math.min(255, F[p + 2] + 40 * d); } }
      var vil = nd * lerp((1 - gs) * (1 - 0.75 * wS) * (1 - 0.6 * wF) * 0.6, 0.8 - 0.25 * wS - 0.35 * wF, nF);
      [[47, 40, 15, 5, 1, 0.8], [68, 43, 12, 6, 3, 0.8], [87, 47, 16, 7, 4, 0.7], [54, 48, 18, 7, 0, 0.7], [70, 50, 26, 5, 5, 0.45]].forEach(function (q) { spill9(q[0], q[1], q[2], q[3], vil * q[5] * lampAt(q[4])); });
      WN.forEach(function (q) { var a = lampAt(q[4]) * nd, j; if (a < 0.02) return; for (j = 0; j < q[2]; j++) { put(q[0], q[1] + j, '#ffe08c', a, q[3]); put(q[0] + 1, q[1] + j, '#ffd070', a, q[3]); } poolF(q[0] + 1, q[1] + 1, 5, '#ff9a40', (0.1 + 0.18 * nF) * a); poolF(q[0] + 1, q[3] + 2, 6, '#ffa850', (0.05 + 0.15 * nF) * a);
        if (lvl > 0.3) for (j = 0; j < 4; j++) { x = Math.round(q[0] - 0.5 + 0.6 * Math.sin(t * 1.4 + j * 2)); y = 45 + j * 2; if (!DP[y * W + x]) hl(x, y, 3, '#ffc468', a * lvl * (0.95 - j * 0.14)); } });
      /* the headlight sweeps ahead of the engine */
      if (S.hb > 0 && !inTun(lead[2])) { var a2 = TRK[Math.floor(S.tr + 17) % n], hx = a2[0] - lead[0], hy = a2[1] - lead[1], hl9 = Math.hypot(hx, hy) || 1, reach = 24 + 10 * nF; hx /= hl9; hy /= hl9; for (y = Math.max(20, Math.floor(lead[1] - 26)); y < Math.min(H, lead[1] + 26); y++) for (x = Math.max(0, Math.floor(lead[0] - 36)); x < Math.min(W, lead[0] + 36); x++) { X = x - lead[0]; Y = y - lead[1] + 2; q = X * hx + Y * hy; if (q < 1 || q > reach) continue; c = Math.abs(X * hy - Y * hx) / (1.5 + q * 0.28); if (c < 1) addpx(x, y, '#ffe2a0', S.hb * nd * (0.3 + 0.25 * nF) * (1 - c * c) * (1 - q / reach)); } }
      GL.forEach(function (q) { if (q[0]) { for (var j = 0; j < q[4]; j++) for (var i = 0; i < q[3]; i++) put(q[1] + i, q[2] + j, q[5], q[6] * nd, q[7]); } else poolF(q[1], q[2], q[3], q[4], q[5] * nd * (0.45 + 0.45 * nF)); if (q[0] && q[3] === 1 && q[4] === 2) spill9(q[1] + 1, q[7], 7, 3, q[6] * nd * (0.12 * (1 - gs) * (1 - nF) + 0.2 * nF)); });
      if (tp0('cra') >= 1) { a0 = nd * lamp(4); rect(76, 29, 3, 2, '#ff5a48', a0); poolF(77, 30, 7, '#ff4030', 0.5 * a0); }
      /* the panel shows nothing below 48: lift the darkest here, hue kept */
      for (i = 0; i < W * H * 3; i += 3) { c = F[i] > F[i + 1] ? F[i] : F[i + 1]; if (F[i + 2] > c) c = F[i + 2]; if (c > 0 && c < 48) { q = 48 / c; F[i] = F[i] * q + 0.5; F[i + 1] = F[i + 1] * q + 0.5; F[i + 2] = F[i + 2] * q + 0.5; } }
    }
    /* from here on real time again; the big things held over the table stand in the half-light of the room */
    if (nd > 0) { k.duskF = hold9[0]; k.nightF = hold9[1]; k.sunA = hold9[2]; k.sky = hold9[3]; k.w3 = hold9[4]; k.el = hold9[5]; var tA = [lerp(0.86, 0.5, nF), lerp(0.7, 0.54, nF), lerp(0.62, 0.8, nF)]; k.A = [0, 1, 2].map(function (c) { return lerp(k.A[c], tA[c] * (0.75 + 0.25 * Math.min(1, k.A[c])), nd); }); }
    /* wet nights: a fox and her cub come down to the front of the board; in the downpour two frogs hop by */
    var wild = ph === 2 && S.nt > 5 && S.sn > 3 ? now === 2 ? 1 : now === 8 ? 2 : 0 : 0; if (S.wa === undefined) { S.wa = S.wa0 = ph === 2 && now === 2 ? 1 : ph === 2 && now === 8 ? 2 : 0; S.wx = 2; } if (!S.wa && wild) { S.wa = wild; S.wx = 0; }
    if (S.wa) { S.wx += k.dt; var wq = S.wx, far = 0; if (S.wa === 1) [[0, 0], [15, 1]].forEach(function (q) { var s7 = wq % 24, go7 = s7 < 9 ? s7 * 7 : s7 < 13 ? 63 : (s7 - 4) * 7, x7 = Math.round(131 - go7 + q[0]), st7 = s7 >= 9 && s7 < 13, g7 = Math.floor(s7 * 7 + q[1]) % 2, b7 = lc(k, '#ff8440', 0.45), w7 = lc(k, '#fff0e0', 0.35), d7 = lc(k, '#b8503c', 0.35), sm = q[1], y7 = 58; if (x7 < -12 || x7 > 131) return; far = 1;
        hl(x7, y7 - 3, sm ? 4 : 6, b7); hl(x7, y7 - 2, sm ? 4 : 6, b7); rect(x7 - 2, y7 - (sm ? 4 : 5), 3, 2, b7); px(x7 - 2, y7 - (sm ? 5 : 6), b7); px(x7, y7 - (sm ? 5 : 6), b7); px(x7 - 3, y7 - (sm ? 3 : 4), w7); px(x7 - 1, y7 - (sm ? 4 : 5), '#b8ff90'); hl(x7 + (sm ? 4 : 6), y7 - 3, 2, b7); px(x7 + (sm ? 6 : 8), y7 - 3, w7); px(x7 + (sm ? 6 : 8), y7 - 4, w7); if (st7) { vl(x7, y7 - 1, 1, d7); vl(x7 + (sm ? 3 : 5), y7 - 1, 1, d7); vl(x7, y7, 1, d7); vl(x7 + (sm ? 3 : 5), y7, 1, d7); } else { vl(x7 + (g7 ? 0 : 1), y7 - 1, 2, d7); vl(x7 + (sm ? 3 : 5) - (g7 ? 0 : 1), y7 - 1, 2, d7); } });
      else [[0, '#7cf078', 0], [13, '#c8f060', 0.9]].forEach(function (q) { var s7 = wq % 30 + q[2] - 0.9; if (s7 < 0) return; var n7 = Math.floor(s7 / 1.8), f7 = clamp((s7 % 1.8) / 0.55, 0, 1), x7 = Math.round(-4 - q[0] + (n7 + f7) * 9), y7 = 58 - Math.round(5 * Math.sin(PI * f7)), c7 = lc(k, q[1], 0.45); if (x7 > 131) return; far = 1; if (x7 < -5) return; rect(x7, y7 - 2, 4, 2, c7); hl(x7 + 1, y7 - 3, 3, c7); px(x7 + 3, y7 - 3, '#fff6c0'); if (f7 > 0 && f7 < 1) hl(x7 - 2, y7, 3, lc(k, q[1], 0.2)); else hl(x7 - 1, y7, 5, lc(k, q[1], 0.2)); if (f7 >= 1 && s7 % 1.8 < 0.8) hl(x7 - 2, y7 + 1, 8, '#a8d8f0', 0.5); });
      if (!far && wild !== S.wa) S.wa = 0; }
    /* a toy cat trots along the front of the board on quiet nights */
    var cno = now === 1 || now === 6; if (S.ca === undefined) S.ca = ph === 2 && cno ? 0 : -1; if (S.ca < 0) S.ca = Math.min(-0.01, S.ca + k.dt); if (S.ca > -0.02 && S.ca < 0 && ph === 2 && cno && S.sn > 3 && S.nt > 5) S.ca = 0;
    if (S.ca >= 0) { S.ca += k.dt; var ct = S.ca - 1, cxx = 129 - ct * 8, cg = Math.floor(ct * 6) % 2, cb = lc(k, '#fff0e0', 0.1), cd8 = lc(k, '#e08a50', 0.1), cx8 = Math.round(cxx); if (cxx < -6) S.ca = -12; else { hl(cx8, 57, 4, cd8); hl(cx8, 56, 4, cb); rect(cx8 - 2, 54, 2, 2, cb); px(cx8 - 2, 53, cd8); px(cx8 - 1, 56, cb); px(cx8 - 2, 55, '#b8ff90'); vl(cx8 + 4, 54, 2, cd8); px(cx8 + (cg ? 0 : -1), 58, cb); px(cx8 + (cg ? 3 : 4), 58, cb); } }

    /* chimney puffs */
    e = evOf(c, 'steam'); S.pf = S.pf || []; S.pt = (S.pt || 0) + k.dt; if (S.pt > (e ? 0.22 : S.v ? 0.6 : 1.4)) { S.pt = 0; var cp = TRK[Math.floor((S.tr - 3 + n) % n)]; if (!inTun(cp[2])) S.pf.push([cp[0], cp[1] - 10, 0]); }
    for (i = S.pf.length - 1; i >= 0; i--) { var f = S.pf[i], life = e ? 3.4 : 2.4; f[2] += k.dt; f[1] -= k.dt * 2.6; f[0] += k.dt * (wT * 14 + wW * wn * (4 + 20 * gu(f[0]))); if (f[2] > life) { S.pf.splice(i, 1); continue; } var r = 1 + f[2] * (e ? 1.2 : 0.7); ell(f[0], f[1], r, r, t3(k, '#ffffff', '#ffd8d0', '#a8b0e0'), 0.75 * (1 - f[2] / life)); }
    e = evOf(c, 'airship'); if (e && e.p < 0.04) S.air = now < 2; if (e && S.air) { var a = 1, ax = 64 + e.p * 78, ay = lerp(-12, 15, smooth01(e.p, 0, 0.42)) + 1.2 * Math.sin(e.p * 9), pr = Math.sin(t * 9) * 2.4; ell(ax, ay, 9, 4, lc(k, '#ff8a5a', S.la * 0.4), a); ell(ax, ay - 1.4, 7, 1.4, lc(k, '#ffd0a0', S.la * 0.4), a); rect(ax - 10, ay - 3, 3, 6, lc(k, '#5a78d0'), a); rect(ax - 2, ay + 4, 5, 2, lc(k, '#fff0dc', S.la), a); vl(ax - 4, ay + 5 - Math.abs(pr), 1 + 2 * Math.abs(pr), lc(k, '#fff0dc', 0.3), a); }

    /* ---- windy: everything light takes off ---- */
    S.pin += k.dt * Math.min(4, wn * (2.2 + 3.4 * gu(66))); if (now === 5 || S.leaf.indexOf(1) >= 0 || S.au >= 0 || S.act[1].key === 'kite') { S.lv = (S.lv === undefined ? 5 : S.lv) + ((now === 5 ? 5 : 24) - (S.lv === undefined ? 5 : S.lv)) * k.dt; S.lf = (S.lf || 0) + k.dt * (S.lv + 26 * wn * gu(60));
      /* paper leaves chase each other round the track */
      for (i = 0; i < 12; i++) { var li = Math.floor((S.lf * (0.8 + 0.3 * hsh(i)) + i * n / 12) % n), lp = TRK[li]; if (inTun(lp[2])) { S.leaf[i] = now === 5 && wn > 0.4 ? 1 : 0; continue; } if (!S.leaf[i]) continue; var hop = Math.abs(Math.sin(t * 2.2 + i * 1.7)) * (2 + 6 * gu(lp[0]) * wn), fl9 = Math.sin(t * 4 + i * 2) > 0; rect(lp[0], lp[1] - 2 - hop, fl9 ? 3 : 2, fl9 ? 2 : 3, lc(k, ['#ff8a40', '#ffd850', '#f0506a', '#fff8f0'][i % 4], 0.35)); }
      /* kite on a string from the green */
      if (S.act[1].key === 'kite' && S.act[1].z < 3 && S.kh > 0) kite();
      /* paper aeroplane rides the gust over the roofs */
      if (S.au >= 0) { S.au += k.dt / 10; if (S.au >= 1) S.au = -1; } else if (now === 5 && wn > 0.5) S.au = 0; if (S.au >= 0) { var au = S.au, ax9 = -9 + au * 146, ay9 = 27 - 9 * smooth01(au, 0.25, 0.75) + 2.5 * Math.sin(au * 11), at9 = Math.cos(au * 11) * 1.6, aa = 1; poly([[ax9 + 7, ay9 + at9], [ax9 - 5, ay9 - 4], [ax9 - 2, ay9 + 1]], '#ffffff', aa); poly([[ax9 + 7, ay9 + at9], [ax9 - 2, ay9 + 1], [ax9 - 4, ay9 + 4]], lc(k, '#a8b8e8', 0.3), aa); } }

    /* ---- the maker's tools ---- */
    /* partly: cloud shadows slide over everything, warm light fills the gaps */
    if (wP > 0.02 && k.sunA > 0.02 && nd < 1) { var gold7 = C('#ffd880'), sc7 = t3(k, '#1c5a8c', '#5a2c78', '#101840'); for (x = 0; x < W; x++) for (y = 22; y < 60; y++) { var sx7 = x + (y - 22) * 0.35 - 6, m7 = shade(sx7) * Math.min(1, (y - 21) / 4) * pP; if (m7 > 0.01) px(x, y, sc7, 0.3 * m7 * wP * k.sunA * (1 - nd)); else addpx(x, y, gold7, 0.05 * wP * k.sunA * (1 - nd)); } }
    /* fog: the kettle breathes over the layout from the edge */
    var pF = tp0('ket'), sf7 = am('ket'), pD = tp0('shw'), pH = tp0('shk'), pI = tp0('cup'), pL = tp0('blt'), pS = tp0('sie'), qa; function few(i, a) { return hsh(i * 13.7 + 2) < a; }
    if (pF > 0) { var kx7 = 12 - 32 * (1 - smooth01(pF, 0, 1)), kb = lc(k, '#e86a50', 0.2), kh = lc(k, '#ffb49c', 0.25), kd = lc(k, '#a83c50', 0.2), bz = Math.sin(t * 7) * 0.3 * sf7;
      if (!W3.strip && sf7 > 0.01) for (x = Math.round(kx7 + 19); x < W; x++) { var pu7 = (x - kx7 - 19) / (W - kx7 - 19), pc = 37 - 9 * Math.pow(pu7, 0.6) + 2 * Math.sin(x * 0.07 - t * 0.9), ph7 = 2.2 + 11 * Math.pow(pu7, 0.95) * (1 + 0.2 * Math.sin(x * 0.11 - t * 1.3)); for (y = Math.floor(pc - ph7); y <= pc + ph7; y++) { var dv = (y - pc) / ph7; if (x < 62 && y < 18) continue; px(x, y, t3(k, '#ffffff', '#ffe4dc', '#a8b4dc'), Math.min(1, sf7 * 2) * clamp((sf7 * 1.25 - pu7) * 5, 0, 1) * Math.min(1, 1.5 * (1 - dv * dv)) * Math.pow(1 - pu7, 1.1)); } }
      cap(kx7 + 8, 48, kx7 + 18, 38, 3.4, kb); cap(kx7 + 16, 38, kx7 + 20, 37, 2.4, kd); arc(kx7, 40, 9, -PI + 0.25, -0.25, lc(k, '#5a4a88', 0.2), 1, 2); ell(kx7, 49, 11.5, 9, kd); ell(kx7 - 0.6, 48.4, 10.8, 8.4, kb); ell(kx7 - 4, 45, 3.4, 2.4, kh, 0.9); rect(kx7 - 6, 39 + bz, 12, 2, kd); rect(kx7 - 1, 37 + bz, 3, 2, lc(k, '#ffd048', 0.3)); hl(kx7 - 9, 57, 18, lc(k, '#5a4a88')); hand(k, kx7, 32, tl0.ket.h); }
    /* downpour: the shower head */
    if (pD > 0) { var dy7 = -14 * (1 - smooth01(pD, 0, 1)), chr = lc(k, '#dce8f4', 0.3), chd = lc(k, '#8c9cc0', 0.3);
      qa = am('shw'); if (!W3.strip && qa > 0) for (i = 0; i < 130; i++) { if (!few(i, qa)) continue; var ru = (t * (1.5 + 0.3 * hsh(i)) + hsh(i * 3)) % 1, rx0 = 65 + 31 * hsh(i * 7), rx7 = rx0 + (rx0 - 81) * ru * 2.1, ry7 = 11 + ru * (30 + 22 * hsh(i * 11)); if (rx7 < 62 && ry7 < 19) continue; if (ru > 0.92) { hl(rx7 - 2, ry7, 4, '#f4ffff', 0.9); px(rx7 - 3, ry7 - 2, '#f4ffff'); px(rx7 + 3, ry7 - 2, '#f4ffff'); } else { vl(rx7, ry7, 5, '#eafcff', i % 3 ? 0.75 : 1); } }
rect(80, -2 + dy7, 5, 6, chd); vl(81, -2 + dy7, 6, '#ffffff', 0.7); rect(78, 3 + dy7, 9, 3, lc(k, '#e8505c', 0.3)); hl(78, 3 + dy7, 9, lc(k, '#ff9a98', 0.3)); rect(64, 6 + dy7, 34, 3, chr); hl(64, 6 + dy7, 34, '#ffffff', 0.8); rect(64, 9 + dy7, 34, 2, chd); for (i = 0; i < 8; i++) rect(66 + i * 4, 10 + dy7, 2, 1, lc(k, '#4a5488')); }
    /* hail: the sugar shaker, and the grains it scatters */
    if (pH > 0) { var bp7 = t % 2.4, qh = bp7 < 1.2 && tl0.shk.r > 0 ? Math.sin(bp7 / 1.2 * TAU * 3) * 1.8 : 0, hx7 = 76 - qh * 0.8, hy7 = 9 + qh * 0.6 - 36 * (1 - smooth01(pH, 0, 1)), U = function (u, v) { return [hx7 + u * 0.6 - v * 0.8, hy7 + u * 0.8 + v * 0.6]; }, HO = [U(-3.4, 5), U(0, 6.4), U(3.4, 5)];
      qa = am('shk'); if (!W3.strip && qa > 0) for (i = 0; i < 40; i++) { if (!few(i, qa)) continue; var hc = 2.4, ht7 = t + hc - 0.1 - hsh(i * 3) * 1.1, hu7 = ht7 % hc, kq = i + 40 * (Math.floor(ht7 / hc) % 7), ho7 = HO[i % 3], tx7 = 30 + 92 * hsh(kq * 5.1), ty7, dir = hsh(kq * 3.3) - 0.4, gx7, gy7, roof = 0;
        if (i % 4 === 0) { var rf = [[48, 27], [59, 25], [68, 19], [85, 32], [55, 33], [Math.round(lead[0]), Math.round(lead[1]) - 8]][kq % 6]; tx7 = rf[0]; ty7 = rf[1]; roof = 1; } else ty7 = 36 + 22 * hsh(kq * 7.7);
        if (hu7 < 0.45) { var f7 = hu7 / 0.45; gx7 = lerp(ho7[0], tx7, f7); gy7 = lerp(ho7[1], ty7, f7 * f7 * 0.7 + f7 * 0.3); } else if (hu7 < 0.95) { f7 = (hu7 - 0.45) / 0.5; gx7 = tx7 + dir * 9 * f7; gy7 = ty7 - 36 * f7 * (1 - f7) + (roof ? f7 * 4 : 0); if (roof && f7 < 0.3) { px(tx7 - 2, ty7 - 2, '#ffe060'); px(tx7 + 2, ty7 - 2, '#ffe060'); px(tx7, ty7 - 3, '#ffe060'); } } else { f7 = Math.min(1, (hu7 - 0.95) / 0.4); gx7 = tx7 + dir * (9 + 5 * f7); gy7 = ty7 - 14 * f7 * (1 - f7) + (roof ? 4 + 5 * f7 : 0); }
        if (gx7 < 62 && gy7 < 18) continue; rect(gx7, gy7, 2, 2, '#ffffff'); px(gx7 + 1, gy7 + 2, lc(k, '#6c9cc0'), 0.7); }
      var gl7 = lc(k, '#a8dcf8', 0.35), sug = '#ffffff'; poly([U(-6, -18), U(6, -18), U(6, 0), U(-6, 0)], lc(k, '#5c9cd0', 0.35)); poly([U(-4.6, -16.5), U(4.6, -16.5), U(4.6, 0), U(-4.6, 0)], gl7); poly([U(-4.6, -9 + qh * 0.5), U(4.6, -12 + qh * 0.5), U(4.6, 0), U(-4.6, 0)], sug); poly([U(-3.4, -16), U(-1.8, -16), U(-1.8, -11), U(-3.4, -11)], '#ffffff', 0.8); poly([U(2.6, -9), U(4.6, -9), U(4.6, 0), U(2.6, 0)], lc(k, '#c8d8ec', 0.35));
      poly([U(-7, -0.5), U(7, -0.5), U(7, 2.5), U(-7, 2.5)], lc(k, '#7480a8', 0.3)); poly([U(-6.6, 2.5), U(6.6, 2.5), U(5.6, 5.6), U(3, 7.8), U(-3, 7.8), U(-5.6, 5.6)], lc(k, '#dce4f4', 0.5)); poly([U(-5.6, 2.8), U(-3, 2.8), U(-3.4, 6), U(-4.8, 5.4)], '#f4f8ff'); HO.forEach(function (h) { rect(Math.round(h[0]) - 1, Math.round(h[1]) - 1, 2, 2, lc(k, '#34305c')); }); }
    /* sleet: a paper cup of crushed ice tips out its slush */
    if (pI > 0) { var iy = -24 * (1 - smooth01(pI, 0, 1)) + Math.sin(t * 0.7);
      qa = am('cup'); if (!W3.strip && qa > 0) for (i = 0; i < 44; i++) { if (!few(i, qa)) continue; var iu = (t * (0.5 + 0.2 * hsh(i)) + hsh(i * 3)) % 1, ix = 74 + (hsh(i * 7) - 0.45) * (14 + 100 * iu) + 5 * iu, iy7 = 10 + iu * iu * 30 + iu * (6 + 12 * hsh(i * 11)); if (ix < 62 && iy7 < 19) continue; if (i % 3 === 0) { rect(ix, iy7, 3, 2, '#e4f0fc'); px(ix + 1, iy7 + 2, lc(k, '#8ca4c4')); } else if (i % 3 === 1) { vl(ix, iy7, 3, '#b8dcf4', 0.85); } else rect(ix, iy7, 2, 1, '#ffffff', 0.9); }
var V = function (u, v) { return [74 + u * 0.66 + v * 0.75, 9 + iy + u * 0.75 - v * 0.66]; }; [[-8, -5], [-2.7, -1.7], [2.7, 1.7]].forEach(function (q, i) { poly([V(q[0], 0), V(q[0] + 5.3, 0), V(q[1] + 3.3, 17), V(q[1], 17)], lc(k, i === 1 ? '#fff6f0' : '#e8485c', 0.3)); }); var v1 = V(-8.5, 0), v2 = V(8.5, 0), v3 = V(-4.5, 17), v4 = V(4.5, 17); cap(v1[0], v1[1], v2[0], v2[1], 2, '#ffffff'); cap(v3[0], v3[1], v4[0], v4[1], 1.6, lc(k, '#ffd8d0', 0.3)); [[-4, -3, 5, 4], [2, -3, 5, 4], [-1, -5, 4, 3], [4, -1, 4, 3], [-7, -1, 4, 3]].forEach(function (q, i) { var c = V(q[0], q[1]); rect(c[0] - 2, c[1] - 1, q[2], q[3], lc(k, '#a4d0f0', 0.4)); rect(c[0] - 2, c[1] - 1, q[2] - 1, q[3] - 1, i % 2 ? '#e0f2ff' : '#ffffff'); }); }
    /* lightning: a dark cotton-wool cloud on two threads, lit from inside by a torch the owner holds over it; the tinfoil bolt hangs from it */
    if (pL > 0) { var ty9 = Math.round(-40 * (1 - smooth01(pL, 0, 1))), cb9 = 22 + ty9, tw = 0.8 + 0.2 * Math.cos(t * 0.6), F = function (p) { return [84 + p[0] * tw, cb9 - 2 + p[1] * 0.55]; }, gm = 0.45 + 0.55 * fl, th9 = lc(k, '#fff8ee', 0.3);
      if (fl > 0.02) { var lt9 = C('#ffe8b8'); for (y = Math.max(0, cb9); y < 59; y++) { var hw9 = 11 + (y - cb9) * 1.4, fa9 = 0.36 * fl * (1 - (y - cb9) / 50); for (x = Math.max(0, Math.floor(84 - hw9)); x < Math.min(W, 84 + hw9); x++) { if (x < 62 && y < 18) continue; addpx(x, y, lt9, fa9 * Math.min(1, (hw9 - Math.abs(x + 0.5 - 84)) / 9)); } } pool(84, cb9 - 5, 19, '#d8c8ff', 0.35 * fl); }
      vl(80, 0, cb9 - 9, th9, 0.7); vl(94, 0, cb9 - 7, th9, 0.7);
      poly([[2, 0], [-6, 12], [-1, 12], [-5, 23], [7, 9], [1.5, 9], [6, 0]].map(F), lc(k, '#ffd84a', gm)); poly([[2, 0], [-6, 12], [-3, 12], [4, 0]].map(F), lc(k, '#fff6c0', gm));
      var ci9 = lc(k, '#a2a4c4', 0.25), cd9 = lc(k, '#3a3a62', 0.1), ch9 = lc(k, '#e4e4f2', 0.35), cl9 = C('#fff2c4'), dm, q9, ax, ay, up9;
      for (y = cb9 - 13; y <= cb9; y++) for (x = 69; x < 100; x++) { dm = up9 = -9; for (i = 0; i < 6; i++) { q9 = CLOUD[i]; ax = x + 0.5 - 84 - q9[0]; ay = y + 0.5 - cb9 - q9[1]; dm = Math.max(dm, q9[2] - Math.sqrt(ax * ax + ay * ay)); ay -= 1.3; up9 = Math.max(up9, q9[2] - Math.sqrt(ax * ax + ay * ay)); } if (dm < 0) continue; var gd = Math.sqrt((x - 83) * (x - 83) * 0.6 + (y - cb9 + 7) * (y - cb9 + 7) * 1.3), gl9 = clamp(fl * (1.3 - gd / 11), 0, 1); px(x, y, mix(y > cb9 - 3 ? cd9 : up9 < 0 ? ch9 : ci9, cl9, gl9)); }
      var Q9 = function (u, v) { return [66 + u * 0.72 - v * 0.69, ty9 - 1 + u * 0.69 + v * 0.72]; }, sk9 = lc(k, '#ffd0a8', 0.45), sh9 = lc(k, '#d8886c', 0.35); if (fl > 0.02) poly([Q9(14, -3.4), Q9(14, 3.4), Q9(18, 5), Q9(20, 0), Q9(18, -5)], '#fff6cc', 0.85 * fl);
      poly([Q9(-4, -2), Q9(9, -2), Q9(9, 2), Q9(-4, 2)], lc(k, '#f0505c', 0.6)); poly([Q9(-4, -2), Q9(9, -2), Q9(9, -1), Q9(-4, -1)], lc(k, '#ffa8a0', 0.6)); poly([Q9(8, -2), Q9(11, -3.6), Q9(11, 3.6), Q9(8, 2)], lc(k, '#e8ecf8', 0.5)); poly([Q9(11, -3.6), Q9(14, -3.6), Q9(14, 3.6), Q9(11, 3.6)], mix(lc(k, '#a8aed0', 0.4), '#fffbe0', fl));
      rect(70, ty9 - 4, 8, 5, lc(k, '#48b0a0', 0.4)); hl(70, ty9 + 1, 8, lc(k, '#fff4e4', 0.4)); poly([Q9(2, -3), Q9(7, -3), Q9(7, 2.6), Q9(2, 2.6)], sk9); poly([Q9(4, -1.5), Q9(5, -1.5), Q9(5, 2.6), Q9(4, 2.6)], sh9); rect(70, ty9 + 2, 4, 2, sk9); }
    S.tl = S.tl === undefined ? wT : S.tl + ((now === 4 ? 1 : now === 2 ? 0 : S.tl) - S.tl) * Math.min(1, k.dt * (tp0('can') > 0 ? 0.45 : 9)); var tl = smooth01(S.tl, 0, 1), cp7 = tp0('can'); if (cp7 > 0) { var th = 0.5 + 0.14 * tl + 0.1 * Math.sin(t * 0.5), cs = Math.cos(th), si = Math.sin(th), ox = 84 - tl, oy = 1 - 28 * (1 - smooth01(cp7, 0, 1)), can = lc(k, '#ffcc3c', 0.75), sh = lc(k, '#f09038', 0.75), hi = lc(k, '#fff0a0', 0.4), R = function (x, y) { return [ox + x * cs + y * si, oy - x * si + y * cs]; }, a1 = R(-6, 3), a2 = R(-19, -6), a3 = R(-21, -10), a4 = R(-17.5, -4);
      var sp = am('can'), sr = sp * (1 - tl), st9 = sp * tl, wet9 = C('#e8f8ff'); if (!W3.strip && st9 > 0.01) for (i = 0; i < 84; i++) { if (!few(i, st9)) continue; var dq = (t * (0.85 + 0.2 * hsh(i)) + hsh(i * 3)) % 1, qx0 = lerp(a3[0], a4[0], hsh(i * 7)), qy0 = lerp(a3[1], a4[1], hsh(i * 7)) + 1, qx1 = 68 + 60 * hsh(i * 5 + 1), qy1 = 38 + 21 * hsh(i * 11), vx9 = (qx1 - qx0), qx = qx0 + vx9 * Math.pow(dq, 1.25), qy = lerp(qy0, qy1, dq * dq * 0.75 + dq * 0.25), slx = clamp(vx9 / 34, 0.5, 1.7); if (qx < 60 && qy < 18) continue; if (dq > 0.92) { hl(qx - 2, qy1, 6, wet9, 0.9); px(qx - 3, qy1 - 2, wet9); px(qx + 4, qy1 - 2, wet9); continue; } for (j = 0; j < 4; j++) px(qx - j * slx * 0.8, qy - j, wet9, 0.95 - j * 0.15); }
      if (!W3.strip && sr > 0.01) for (i = 0; i < 46; i++) { if (!few(i, sr)) continue; var du = (t * (0.62 + 0.1 * hsh(i)) + hsh(i * 3)) % 1, sx = lerp(a3[0], a4[0], hsh(i * 7)), sy = lerp(a3[1], a4[1], hsh(i * 7)) + 1, tx = 30 + 40 * hsh(i * 5 + 1), ty = 41 + 9 * hsh(i * 11), dx = lerp(sx, tx, du), dy = lerp(sy, ty, du * du * 0.8 + du * 0.2); if (dx < 56 && dy < 17) continue; if (du > 0.93) { hl(dx - 2, ty, 5, '#f0fcff', 0.8); continue; } vl(dx, dy, 3, '#f0fcff', 0.95); px(dx + 1, dy - 1, '#f0fcff', 0.5); }
      cap(a1[0], a1[1], a2[0], a2[1], 3.4, sh); cap(a3[0], a3[1], a4[0], a4[1], 3.6, can); poly([R(-8, -7), R(8, -7), R(8, 8), R(-8, 8)], can); poly([R(4, -7), R(8, -7), R(8, 8), R(4, 8)], sh); poly([R(-6, -6), R(-4, -6), R(-4, 7), R(-6, 7)], hi); var h3 = R(8, -5), h4 = R(14, -2), h5 = R(13, 5), h6 = R(8, 6); cap(h3[0], h3[1], h4[0], h4[1], 2, sh); cap(h4[0], h4[1], h5[0], h5[1], 2, sh); cap(h5[0], h5[1], h6[0], h6[1], 2, sh); }
    if (pS > 0) { var vx = 80 + 2.5 * Math.sin(t * 5) * Math.min(1, tl0.sie.r * 6), vy = 4 - 16 * (1 - smooth01(pS, 0, 1)); qa = am('sie'); if (!W3.strip && qa > 0) for (i = 0; i < 34; i++) { if (!few(i, qa)) continue; var fu2 = (t * (0.13 + 0.05 * hsh(i)) + hsh(i * 3)) % 1, fx2 = 80 + (hsh(i * 5) - 0.5) * (30 + 90 * fu2) + Math.sin(t + i) * 2, fy2 = 9 + fu2 * 46; if (fx2 < 62 && fy2 < 18) continue; rect(fx2, fy2, 2, i % 3 ? 2 : 1, '#ffffff', 1 - fu2 * 0.3); }
      ell(vx, vy - 3, 15, 3, '#ffffff'); rect(vx - 17, vy - 2, 34, 6, lc(k, '#f0a868', 0.25)); rect(vx - 17, vy - 2, 34, 2, lc(k, '#ffd8a0', 0.25)); hl(vx - 16, vy + 4, 32, lc(k, '#a8b0d0', 0.2)); for (i = 0; i < 15; i++) px(vx - 15 + i * 2, vy + 5, '#ffffff'); for (i = 0; i < 5; i++) rect(vx - 14 + i * 7, vy + 1, 3, 2, lc(k, '#e8607a', 0.25)); cap(vx + 17, vy + 1, vx + 23, vy - 6, 3, lc(k, '#c86878', 0.2)); }
    if (tp0('fan') > 0) {
      /* fan */
      S.fan += k.dt * 4.2 * S.fv; var ex = 15 - 36 * (1 - smooth01(tp0('fan'), 0, 1)), ey = 37, fcw = lc(k, '#fff8f0', 0.4), fc1 = lc(k, '#c0f4f8', 0.3), fc2 = lc(k, '#58c0d8', 0.3); rect(ex - 2, 50, 5, 8, lc(k, '#e8485a', 0.2)); ell(ex, 59, 11, 2.6, lc(k, '#e8485a', 0.2)); hl(ex - 7, 57, 12, lc(k, '#ff98a0', 0.2)); ell(ex, ey, 14, 14, lc(k, '#fff4e8', 0.1), 0.32); for (i = 0; i < 3; i++) for (j = 0; j < 9; j++) { var ba = S.fan + i * TAU / 3 + j * 0.09; cap(ex + Math.cos(ba) * 3, ey + Math.sin(ba) * 3, ex + Math.cos(ba) * 11, ey + Math.sin(ba) * 11, 1.6, j > 5 ? fc1 : fc2, 0.8); } FANR.forEach(function (q) { px(ex + q[0], ey + q[1], fcw, q[2]); }); for (i = 0; i < 8; i++) line(ex + Math.cos(i * TAU / 8 + 0.2) * 4, ey + Math.sin(i * TAU / 8 + 0.2) * 4, ex + Math.cos(i * TAU / 8 + 0.2) * 13, ey + Math.sin(i * TAU / 8 + 0.2) * 13, fcw, 0.5); ell(ex, ey, 3, 3, lc(k, '#e8485a', 0.3)); px(ex - 1, ey - 1, '#ffd0d0'); hand(k, ex - 1, 53, tl0.fan.h); }
  } });

/* ---------------- 4 aquarium ---------------- */
var ANGEL = ['.......yy....', '......yyy....', '.....yyyk....', '....ykyyk....', '...wykyykyy..', 't.wwykwykwww.', 'ttwwykwwkwew.', 'ttwwykwwkwwww', 't.wwykwykwww.', '...wykyykyy..', '....ykyyk....', '.....yyyk....', '......yyy....', '.......yy....'];
var GOLD = ['.......rrr.....', 'r.....rrrrr....', 'rrr.oooooooo...', 'rrrroooooooooo.', '.rrooohhooooeo.', '.rrooohhoooooo.', 'rrrrohhhhooooo.', 'rrr..hhhhhhh...', 'r......rr.r....'];
var BETTA = ['....mmmmmm......', '..mmmmmmmmm.....', 'mmmmmvvvvvvv....', 'mmmmvvvvvvvvvv..', 'mmmmvvcccvvvvev.', 'mmmmvvvvvvvvvvv.', 'mmmmmvvvvvvv....', '.mmmmmmmmmm.....', '..mmmm.mmm......', '...mm...m.......'];
W3.add({ id: 'aquarium', name: 'Aquarium', how: 'Fish cruise a lamplit home tank past a castle and bubbler; the window beside it shows the weather, wind strengthens the current',
  ev: [ { id: 'diver', mean: 700, dur: 24, night: true }, { id: 'feeding', mean: 900, dur: 16 } ],
  draw: function (c, o) {
    var k = fr(c, o), S = k.S, t = k.t, i, j, x, y, e, lm = S.la;
    rect(0, 0, W, H, t3(k, '#f2c8b4', '#a85a88', '#342e60')); rect(0, 46, W, 18, g3(k, '#e8b4a8', '#904a7c', '#2c2854'));
    dull(k, 0, 0, W, H);
    /* window on the right */
    setClip(109, 0, 19, 46); sky(k, 109, 0, 24, 46, 118, 17, 4, 1); for (x = 109; x < 128; x++) vl(x, 38 + 2 * Math.sin(x * 0.4), 10, mix(g3(k, '#78c08c', '#7a5088', '#2c4470'), '#eef4ff', S.wh * 0.8)); fall(k, 109, 0, 19, 46, 26, 1); glass(k, 109, 0, 19, 46, 5); noClip();
    rect(106, 0, 3, 48, lc(k, '#fff4e8')); rect(106, 46, 22, 3, lc(k, '#fff4e8')); hl(109, 27, 19, lc(k, '#fff4e8')); 
    /* stand, hood */
    rect(2, 58, 102, 6, lc(k, '#3f8a98')); hl(2, 58, 102, lc(k, '#70c0c0')); rect(8, 61, 40, 1, lc(k, '#357888')); rect(56, 61, 40, 1, lc(k, '#357888'));
    /* water */
    var em = 0.3 + lm * 0.4, wt = t3(k, '#8eeae4', '#58b8c8', '#2c8ab8'), wm = t3(k, '#58c8dc', '#3c8cb8', '#205c9c'), wb = t3(k, '#3aa4cc', '#38609c', '#203c80');
    if (lm > 0) { wt = mix(wt, '#a0f0e0', lm * 0.3); wm = mix(wm, '#40a0c8', lm * 0.25); }
    if (k.cl > 0.01) { var wq = k.cl * 0.72; wt = mix(wt, wcol(k, ['#a4c8cc', '#8c8cac', '#3c6c98'], ['#74a4b4', '#686c98', '#2c5688'], ['#4c7c98', '#4c5084', '#1e3c70'], ['#c8e4ec', '#b0a8c4', '#5c88b4']), wq); wm = mix(wm, wcol(k, ['#7eaeb8', '#6c749c', '#2c5284'], ['#4c8498', '#4c5888', '#204474'], ['#305c80', '#383c70', '#162c5c'], ['#a4ccdc', '#8c8cb4', '#446c9c']), wq); wb = mix(wb, wcol(k, ['#5c8ca0', '#505c88', '#20406c'], ['#346884', '#384474', '#18345e'], ['#20446c', '#282c5c', '#10224a'], ['#7cacc4', '#6c74a0', '#305484']), wq); }
    bands(4, 6, 98, 48, wt, wm, wb, 8);
    /* slanting light */
    for (i = 0; i < 4; i++) { var sx = 14 + i * 25 + Math.sin(t * 0.25 + i * 2) * 4; for (y = 9; y < 50; y++) hl(Math.round(sx - (y - 9) * 0.22), y, 7, '#e8fff0', 0.14 * (1 - (y - 9) / 44) * k.sun); }
    var cur = Math.sin(S.g * 0.9);
    /* castle */
    var c1 = lc(k, '#c8b4f0', em), c2 = lc(k, '#a08cd8', em), c3 = lc(k, '#f07a90', em), dk = lc(k, '#4a4898', em);
    rect(74, 38, 20, 16, c1); rect(88, 38, 6, 16, c2); for (i = 0; i < 4; i++) rect(75 + i * 5, 35, 3, 3, c1);
    rect(70, 31, 7, 23, c1); rect(75, 31, 2, 23, c2); rect(90, 27, 7, 27, c1); rect(95, 27, 2, 27, c2);
    for (i = 0; i < 6; i++) { hl(73 - Math.round(i * 0.8), 25 + i, 1 + Math.round(i * 1.6), c3); hl(93 - Math.round(i * 0.8), 21 + i, 1 + Math.round(i * 1.6), c3); }
    ell(83, 48, 4, 5, dk); rect(79, 48, 8, 6, dk); rect(72, 36, 2, 3, mix(dk, '#ffe080', lm)); rect(92, 32, 2, 3, mix(dk, '#ffe080', lm)); pool(83, 50, 7, '#ffb050', 0.4 * lm);
    /* plants */
    [[8, 26, '#58d080'], [12, 34, '#38b070'], [16, 28, '#70dc80'], [20, 20, '#38b070'], [57, 18, '#58d080']].forEach(function (p, pi) { for (j = 0; j < p[1]; j++) { var xo = Math.sin(S.g * 0.9 + j * 0.16 + pi) * (0.5 + k.wf * 2) * j / p[1] * 2; rect(p[0] + Math.round(xo), 53 - j, j > p[1] - 4 ? 1 : 2, 1, lc(k, p[2], em)); } });
    [[-13, -9, '#2f9c68'], [13, -11, '#2f9c68'], [-7, -19, '#48bc70'], [8, -20, '#48bc70'], [0, -15, '#7cdc80']].forEach(function (p, pi) {
      var g0 = lc(k, p[2], em), sx = Math.sin(S.g * 0.9 + pi * 0.9) * (1.2 + k.wf * 2.6), tx = 41 + p[0] + sx, ty = 53 + p[1], bx = 41 + p[0] * 0.15; line(bx, 53, lerp(bx, tx, 0.4), lerp(53, ty, 0.55), lc(k, '#2a8860', em));
      for (var j = 0; j <= 7; j++) { var f = j / 7; ell(lerp(lerp(bx, tx, 0.35), tx, f), lerp(lerp(53, ty, 0.5), ty, f) , 0.7 + 2.9 * Math.sin(PI * (0.12 + 0.82 * f)), 0.7 + 2.4 * Math.sin(PI * (0.12 + 0.82 * f)), g0); }
      line(lerp(bx, tx, 0.4), lerp(53, ty, 0.55), tx - p[0] * 0.05, ty + 1, lc(k, '#c0f4a0', em), 0.8); });
    /* gravel */
    rect(4, 52, 98, 5, lc(k, '#ffb890', em)); for (i = 0; i < 28; i++) ell(5 + i * 3.6, 52.6 + (i % 3), 2, 1.5, lc(k, ['#ffd0a0', '#ff9a90', '#fff0d0', '#90c8e0'][(i * 7) % 4], em));
    /* bubbler */
    rect(63, 51, 6, 2, lc(k, '#6a80d0', em)); for (i = 0; i < 9; i++) { var bp = (t * 0.2 + i / 9) % 1, by = 50 - bp * 40, bx = 66 + Math.sin(bp * 9 + i * 2) * (1 + bp * 1.6) + k.wf * bp * 5 * cur; if (i % 3 === 0) { ring(Math.round(bx), Math.round(by), 1, '#f0ffff', 0.85); } else px(bx, by, '#f0ffff', 0.9); }
    /* swimmers: patrol with smooth turns */
    function swim(rate, ph, x0, x1) { var a = S.m * rate + ph, s = Math.sin(a), d = Math.cos(a); return [x0 + (x1 - x0) * (0.5 + 0.5 * s), clamp(d * 5, -1, 1)]; }
    function dirc(d) { return Math.abs(d) < 0.3 ? (d < 0 ? -0.3 : 0.3) : d; }
    e = evOf(c, 'feeding'); var up = e ? env(e.p, 0.25, 0.8) : 0, f, dn = S.st * (1 - up), hi = S.wet * (1 - S.st) * 0.5; up = Math.max(up, hi);
    f = swim(0.11, 0.8, 28, 80); setClip(5, 6, 96, 50); var tw = lc(k, '#40e8ff', 0.6), rd = lc(k, '#ff4a60', 0.6);
    for (i = 0; i < 6; i++) { var fd = f[1] < 0 ? -1 : 1, nx = Math.round(f[0] - f[1] * ((i % 3) * 9 + (i > 2 ? 4 : 0) - 8)), ny = Math.round(lerp(17 + (i % 3) * 3 + (i > 2 ? 5 : 0) - (i % 3 === 2 ? 5 : 0) + Math.sin(t * 0.6 + i * 1.7) + dn * 22, 13 + (i % 3) * 3, up * 0.6)); rect(nx - 3, ny, 6, 1, tw); rect(nx - 3, ny + 1, 6, 1, rd); rect(nx - 1, ny - 1, 2, 1, tw); px(nx + (fd > 0 ? 3 : -4), ny, '#f4ffff'); vl(nx + (fd > 0 ? -5 : 4), ny - 1, 3, rd, 0.8); px(nx + (fd > 0 ? -4 : 3), ny, rd); }
    noClip();
    f = swim(0.16, 4.2, 17, 62); spr(BETTA, lcp(k, { m: '#e850b8', v: '#8a50e0', c: '#60c8ff', e: '#ffffff' }, em), f[0], lerp(41 + Math.sin(t * 0.5) * 2, 22, up), dirc(f[1]));
    f = swim(0.19, 2.6, 34, 88); spr(ANGEL, lcp(k, { y: '#ffe060', w: '#fffbe0', k: '#5a4a9a', t: '#ffd040', e: '#30306a' }, em), f[0], lerp(29 + Math.sin(t * 0.37 + 1) * 3 + dn * 13, 19, up), dirc(f[1]));
    f = swim(0.24, 0.3, 22, 86); spr(GOLD, lcp(k, { o: '#ff8a30', r: '#ff5a48', h: '#ffd070', e: '#40285a' }, em + 0.1), f[0], lerp(43 + Math.sin(t * 0.43) * 4, 24, up), dirc(f[1]));
    if (e) for (i = 0; i < 16; i++) { var fp = clamp(e.p * 1.7 - hsh(i) * 0.6, 0, 1); if (fp > 0 && fp < 1) rect(30 + hsh(i * 3) * 44 + Math.sin(fp * 8 + i) * 2, 10 + fp * 22, 2, 1, i % 2 ? '#ffd060' : '#ff9060', env(fp, 0.05, 0.75)); }
    e = evOf(c, 'diver'); if (e) { var a = env(e.p, 0.08, 0.92), dx = 28 + 34 * e.p, dy = 43 - 6 * Math.sin(e.p * PI) + (Math.sin(e.tt * 1.5) > 0 ? 0 : 1); ell(dx, dy - 5, 4, 4, '#ffd060', a); ell(dx + 1.4, dy - 5, 2.1, 2.1, '#4a6ab0', a); rect(dx - 3, dy - 1, 7, 7, '#ff7a50', a); rect(dx - 5, dy - 1, 2, 6, '#fff0dc', a); var lg = Math.sin(e.tt * 3) > 0 ? 1 : 0; rect(dx - 3, dy + 6, 3, 3 - lg, '#d85048', a); rect(dx + 1, dy + 6, 3, 2 + lg, '#d85048', a); for (i = 0; i < 3; i++) { var q2 = (e.tt * 0.4 + i / 3) % 1; ring(Math.round(dx - 4 + Math.sin(q2 * 8)), Math.round(dy - 10 - q2 * 22), 1, '#f0ffff', a * (1 - q2)); } }
    /* surface */
    for (x = 4; x < 102; x++) { y = 9 + Math.round(0.5 + 0.6 * Math.sin(x * 0.22 + S.g * 1.2) * (0.6 + k.wf) + S.st * 2 * Math.sin(x * 0.13 - S.g * 0.9) + S.st); rect(x, 6, 1, y - 6, lc(k, '#d8e4ec', lm * 0.4)); px(x, y, '#f4ffff', 0.85); }
    if (k.haze > 0.3) rect(4, 10, 98, 44, '#a8d8c8', (k.haze - 0.3) * 0.3);
    /* glass and hood */
    vl(3, 5, 53, lc(k, '#f0fbff')); vl(102, 5, 53, lc(k, '#f0fbff')); hl(3, 57, 100, lc(k, '#f0fbff')); vl(6, 14, 24, '#ffffff', 0.4); vl(99, 12, 12, '#ffffff', 0.35);
    rect(1, 1, 104, 5, lc(k, '#3f8a98')); hl(1, 1, 104, lc(k, '#70c0c0')); rect(10, 6, 86, 1, mix(lc(k, '#c8e0e8'), '#fff4c0', lm)); if (lm > 0.03) for (y = 7; y < 15; y++) hl(8, y, 90, '#fff0b0', 0.35 * lm * (1 - (y - 7) / 8));
    if (lm > 0.03 && k.cl > 0.05) for (i = 0; i < 3; i++) for (y = 9; y < 50; y++) hl(20 + i * 30 - (y - 9) * 0.18, y, 10 + (y - 9) * 0.36, '#fff0b8', 0.12 * lm * k.cl * (1 - (y - 9) / 48));
  } });

/* ---------------- 5 bonsai ---------------- */
var MOON = mkMask(function (x, y) { return 32 - Math.sqrt((x - 82) * (x - 82) + (y - 27) * (y - 27)); });
/* foliage pads: x, y, half width, sway factor */
var PADS = [[103, 38, 10, 0.6], [51, 33, 14, 0.8], [106, 23, 13, 0.9], [61, 21, 11, 1], [82, 13, 16, 1.2]];
function pad(p, dx, cs) {
  var x = p[0] + dx, y = p[1], w = p[2], i, n = Math.round(w / 2.6), u;
  for (i = 0; i <= n; i++) { u = i / n * 2 - 1; ell(x + u * w * 0.86, y + 1.6, w * 0.24 + 1.6, 2.6, cs[2]); }
  for (i = 0; i <= n; i++) { u = i / n * 2 - 1; ell(x + u * w * 0.8, y - 1.2 - 3 * (1 - u * u), w * 0.2 + 2, 3.4, cs[1]); }
  for (i = 0; i < n; i++) { u = (i + 0.35) / n * 2 - 1; ell(x + u * w * 0.72 - 0.6, y - 3 - 3.2 * (1 - u * u), w * 0.13 + 1.4, 1.7, i % 2 ? cs[0] : mix(cs[0], cs[1], 0.4)); }
}
W3.add({ id: 'bonsai', name: 'Bonsai', how: 'Sculpted pads sway and a petal drifts down now and then; sky and weather pass in the round window, wind stirs the tree, a stone lantern lights the moss',
  ev: [ { id: 'songbird', mean: 700, dur: 18, ok: function (q) { return !q.night; } }, { id: 'blossom', mean: 900, dur: 20, night: true } ],
  draw: function (c, o) {
    var k = fr(c, o), S = k.S, t = k.t, i, x, y, e;
    bands(0, 0, W, 54, t3(k, '#f6dcc4', '#a8587c', '#342c60'), t3(k, '#f9e4cc', '#c4688a', '#3c3268'), t3(k, '#fcecd6', '#e08890', '#483a74'), 6);
    rect(0, 54, W, 10, g3(k, '#d88e84', '#8a4470', '#2e2656')); hl(0, 54, W, g3(k, '#f4b8a4', '#c06c88', '#4c4080'));
    patch(k, 12, 20, 26, 28, 0.3, 0.45); dull(k, 0, 0, W, 54);
    /* round window */
    ell(82, 27, 35.4, 35.4, lc(k, '#b8586a')); ell(82, 27, 34.4, 34.4, lc(k, '#e08a80')); rect(40, 54, 84, 10, g3(k, '#d88e84', '#8a4470', '#2e2656')); hl(0, 54, W, g3(k, '#f4b8a4', '#c06c88', '#4c4080'));
    save(); sky(k, 49, 0, 66, 54, 88, 32, 4.4, 2);
    for (x = 49; x < 115; x++) { vl(x, 36 + 5 * Math.sin(x * 0.075 + 2.2), 20, g3(k, '#a4d0e0', '#b0709c', '#3a4c94')); vl(x, 44 + 2.4 * Math.sin(x * 0.11), 14, g3(k, '#8cd0a8', '#8a5490', '#2c4080')); }
    if (S.wh > 0.02) for (x = 49; x < 115; x++) vl(x, 43 + 2.4 * Math.sin(x * 0.11), 14, t3(k, '#f2f7ff', '#d8b8cc', '#8c9cd0'), S.wh * 0.85);
    fall(k, 49, 0, 66, 54, 74, 1); glass(k, 49, 0, 66, 54, 14); for (y = 53; y < 54; y++) hl(49, y, 66, lc(k, '#e08a80')); cutTo(MOON);
    /* stand and glazed pot */
    ell(78, 62.5, 38, 1.8, t3(k, '#b46c78', '#5e2c5c', '#1c1840'), 0.6);
    rect(44, 58, 68, 2, lc(k, '#d06a5c')); hl(44, 58, 68, lc(k, '#f09a80')); rect(47, 60, 5, 3, lc(k, '#b04e58')); rect(104, 60, 5, 3, lc(k, '#b04e58'));
    var g = [lc(k, '#8ae0e8'), lc(k, '#3a9ad0'), lc(k, '#2a70b4')];
    for (y = 0; y < 8; y++) { var hw = 31 - Math.round(y * 0.6); hl(78 - hw, 50 + y, hw * 2, y < 2 ? g[0] : y < 6 ? g[1] : g[2]); if (y > 1) hl(78 - hw + 4, 50 + y, 5, g[0], 0.5); }
    /* moss and stones */
    for (x = 49; x < 107; x++) { var my = 48.5 - 2.4 * Math.exp(-Math.pow((x - 78) / 12, 2)) - 1.4 * Math.exp(-Math.pow((x - 97) / 5, 2)); vl(x, Math.round(my), 50 - Math.round(my), lc(k, '#58b060')); px(x, Math.round(my), lc(k, '#a8dc68')); }
    ell(66, 48, 2.6, 1.7, lc(k, '#a8a4c8'));
    /* bamboo spout: water runs into a tipping pipe, which empties into the stone basin */
    var bm = lc(k, '#ffc848', 0.15 + k.nightF * 0.3), bd = lc(k, '#c8703c', 0.15 + k.nightF * 0.3), wa = t3(k, '#e4faff', '#ffe4ec', '#a8c8ff'), cy7 = (t / 7) % 1, tip = smooth01(cy7, 0.68, 0.74) * (1 - smooth01(cy7, 0.88, 0.94)), ta = 0.42 - 0.95 * tip, pvx = 99, pvy = 45.5;
    vl(107, 40, 10, bd); rect(107, 41, 2, 8, bd); cap(108, 42.5, 102, 43, 2.4, bm); vl(pvx, 45, 5, bd);
    if (tip < 0.5) { rect(101, 44, 2, 2, wa); }
    ell(91, 49, 4.6, 1.8, lc(k, '#9c98c0')); ell(91, 48.6, 3.6, 1.1, lc(k, '#6cc4ec'));
    cap(pvx - Math.cos(ta) * 5.5, pvy + Math.sin(-ta) * 5.5 , pvx + Math.cos(ta) * 4, pvy + Math.sin(ta) * 4, 2.4, bm); px(pvx - Math.cos(ta) * 5.5, pvy - Math.sin(ta) * 5.5, bd);
    if (tip > 0.6) { vl(93, 47, 2, '#ffffff', 0.9); vl(92, 48, 1, wa); } if (cy7 > 0.72) ringlet(k, 91, 48.6, 5, 1.4, 0, 0.9 * (1 - smooth01(cy7, 0.9, 1)));
    /* stone lantern */
    var st = lc(k, '#c4c0dc', S.la * 0.2), sd = lc(k, '#8e88b4', S.la * 0.2);
    if (S.la > 0.03) pool(58, 43, 15, '#ff9a40', 0.5 * S.la * (1 - 0.5 * k.dayF));
    rect(55, 47, 7, 2, sd); rect(57, 44, 3, 3, st); vl(59, 44, 3, sd); rect(55, 43, 7, 1, st); rect(56, 40, 5, 3, st); rect(57, 40, 3, 3, mix(lc(k, '#5c5890'), '#fff0b0', S.la)); hl(54, 39, 9, st); hl(55, 38, 7, sd); hl(57, 37, 3, st); px(58, 36, st);
    /* trunk: an S of tapering segments, roots flared */
    var sw = Math.sin(S.g * 0.8) * (0.9 + k.wf * 1.8) + k.wf * 0.8 + S.st * 1.2, b0 = lc(k, '#8a4a68', k.nightF * 0.2), b1 = lc(k, '#b8687a', k.nightF * 0.2), b2 = lc(k, '#e8a08c', k.nightF * 0.2);
    var T = [[80, 49, 8], [74, 43, 7], [72, 38, 6.4], [77, 33, 5.6], [83, 28, 4.8], [82, 22, 3.8], [80 + sw * 0.5, 16, 2.8]];
    cap(80, 48, 71, 49, 3, b0); cap(80, 48, 89, 49, 3, b0);
    function limb(x0, y0, x1, y1, w) { cap(x0, y0, x1, y1, w, b0); cap(x0, y0 - 0.6, x1, y1 - 0.6, w - 1, b1); }
    limb(73, 38, 62, 37, 3); limb(62, 37, 52 + sw * 0.7, 34, 2.2); limb(80, 31, 92, 37, 2.6); limb(92, 37, 101, 38.5, 2); limb(83, 27, 96, 26, 2.6); limb(96, 26, 105 + sw * 0.8, 23, 2); limb(82, 23, 70, 25, 2.4); limb(70, 25, 62 + sw * 0.9, 21, 2);
    for (i = 0; i < 6; i++) cap(T[i][0], T[i][1], T[i + 1][0], T[i + 1][1], T[i][2], b0);
    for (i = 0; i < 6; i++) cap(T[i][0] - 0.6, T[i][1], T[i + 1][0] - 0.6, T[i + 1][1], T[i][2] - 2.2, b1);
    for (i = 0; i < 6; i++) cap(T[i][0] - T[i][2] * 0.24, T[i][1], T[i + 1][0] - T[i + 1][2] * 0.24, T[i + 1][1], 1.2, b2);
    /* pads and their blossom */
    var ge = 0.25 * k.duskF + 0.42 * k.nightF, cs = [lc(k, t3(k, '#a0e07c', '#b0e078', '#80e0a8'), ge), lc(k, '#46b070', ge), lc(k, '#2a8480', ge)], bl = lc(k, '#ff9cc0', 0.25), b3 = lc(k, '#ffe0ec', 0.25);
    PADS.forEach(function (p, pi) { var u; var dx = sw * p[3] + Math.sin(S.g * 0.8 - 0.9 * pi) * 0.7, lift = Math.sin(S.g * 0.8 - 1.2 - 0.9 * pi) * (0.5 + k.wf * 0.8); p = [p[0], p[1] + lift, p[2], p[3]]; pad(p, dx, cs); if (S.wh > 0.02) for (i = 0; i < 6; i++) { u = (i + 0.5) / 3 - 1; ell(p[0] + dx + u * p[2] * 0.72, p[1] - 3.6 - 3.2 * (1 - u * u), p[2] * 0.2 + 1.2, 1.7, lc(k, '#f6faff', 0.2), S.wh * 0.95); } for (i = 0; i < 4; i++) { var u = hsh(pi * 9 + i) * 1.5 - 0.75, bx = Math.round(p[0] + dx + u * p[2]), by = Math.round(p[1] - 1 - 3.4 * (1 - u * u) + hsh(pi * 5 + i * 3) * 3); rect(bx, by, 2, 2, bl); px(bx, by, b3); } });
    /* petals: one every few seconds, a shower during the event */
    e = evOf(c, 'blossom'); var n = e ? 16 : 5;
    for (i = 0; i < n; i++) { var fp = e && i > 4 ? e.p * 1.5 - hsh(i * 3) * 0.5 : (t / 9 + i * 0.26) % 1.3, s0 = i < 5 ? Math.floor((t / 9 + i * 0.26) / 1.3) * 3 + i * 7 : i; if (fp <= 0 || fp >= 1) continue; var qx = 56 + hsh(s0 * 3.1 + 2) * 42 + Math.sin(fp * 9 + i) * 3 + fp * (k.wf * 16 + S.st * 22), qy = 24 + fp * 24; rect(Math.round(qx), Math.round(qy), 2, Math.sin(fp * 14 + i) > 0 ? 2 : 1, i % 2 ? b3 : bl, env(fp, 0.05, 0.85)); }
    e = evOf(c, 'songbird'); if (e) { var fi = smooth01(e.p, 0, 0.16), fo = smooth01(e.p, 0.84, 1), bx = 94 - 26 * (1 - fi) * 0 + 1 * fi - 8 * fo, by = -4 + 19.5 * fi - 22 * fo, sit = fi === 1 && fo === 0, d = e.p > 0.45 && e.p < 0.7 ? 1 : -1, wg = sit ? 0 : Math.sin(e.tt * 9) > 0 ? -3 : 1, bc = lc(k, '#4a8cf0'); cap(bx - d * 3, by, bx - d * 7, by + 1, 2, lc(k, '#346cd0')); ell(bx, by, 4, 3.2, bc); ell(bx + d * 1.2, by + 1, 2.6, 2, lc(k, '#ffb070')); var hy = by - 2.8 - (sit && Math.sin(e.tt * 1.7) > 0.5 ? 1 : 0); ell(bx + d * 3, hy, 2.4, 2.2, bc); px(bx + d * 3.4, hy - 0.6, '#ffffff'); rect(d > 0 ? bx + 5 : bx - 7, hy, 2, 1, '#ffd040'); ell(bx - d, by + wg - 0.4, 2.8, 1.7, lc(k, '#94c4ff')); }
  } });

/* ---------------- 7 marble run ---------------- */
var MR = (function () { /* path sampled at even times: gravity-like speeds, spiral, loop, lift */
  var P = [], seg = [], i, a, r;
  function add(x, y, v) { P.push([x, y, v]); }
  for (i = 0; i <= 30; i++) add(108 - 52 * i / 30, 13 + 8 * i / 30 + 1.5 * Math.sin(i / 30 * PI), 12 + 18 * i / 30);
  for (i = 0; i <= 200; i++) { a = -0.1 + i / 200 * TAU * 3.5; r = 1 - i / 200 * 0.86; add(35 + 19 * r * Math.cos(a), 25 + 4.4 * r * Math.sin(a) + (1 - r) * 9, 34); }
  for (i = 0; i <= 8; i++) add(32.4 - i * 0.2, 33 + i * 1.7, 24);
  for (i = 0; i <= 40; i++) { a = i / 40; add(31 + 51 * a, 46.6 + 9 * a * a * (3 - 2 * a) - 0.6, 16 + 30 * a); }
  for (i = 1; i < 60; i++) { a = PI / 2 - i / 60 * TAU; add(82 + 11 * Math.cos(a), 44 + 11 * Math.sin(a), 46 - 16 * (0.5 - 0.5 * Math.cos(i / 60 * TAU))); }
  for (i = 0; i <= 20; i++) add(83 + 32 * i / 20, 55 + 2.4 * i / 20, 42 - 26 * i / 20);
  for (i = 0; i <= 40; i++) add(116, 57 - 44 * i / 40, 10);
  for (i = 0; i <= 6; i++) add(116 - 8 * i / 6, 13 - 1.2 * Math.sin(i / 6 * PI), 10);
  var T = 0, tm = [0], out = [], j = 0; for (i = 1; i < P.length; i++) { T += Math.sqrt(Math.pow(P[i][0] - P[i - 1][0], 2) + Math.pow(P[i][1] - P[i - 1][1], 2)) / ((P[i][2] + P[i - 1][2]) / 2); tm.push(T); }
  for (i = 0; i < 1200; i++) { var tt = i / 1200 * T; while (j < P.length - 2 && tm[j + 1] < tt) j++; var f = (tt - tm[j]) / (tm[j + 1] - tm[j] || 1); out.push([P[j][0] + (P[j + 1][0] - P[j][0]) * f, P[j][1] + (P[j + 1][1] - P[j][1]) * f]); }
  return { T: T, p: out };
})();
function marble(k, x, y, r, col, em) { col = C(col); ell(x, y, r, r, lc(k, scl(col, 0.8), em)); ell(x - 0.3, y - 0.4, r * 0.75, r * 0.75, lc(k, col, em)); px(x - 1.2, y - 1.4, '#ffffff', 0.95); }
W3.add({ id: 'marblerun', name: 'Marble Run', how: 'Marbles roll down ramps, spin round a funnel, loop the loop and ride the lift in an endless circuit by a window; wind turns the pinwheel and hurries everything',
  ev: [ { id: 'cat', mean: 800, dur: 16, night: true }, { id: 'gold', mean: 600, dur: 25, night: true } ],
  draw: function (c, o) {
    var k = fr(c, o), S = k.S, t = k.t, i, j, x, y, e;
    sky(k, 0, 0, W, 56, 73, 9, 4, 3);
    for (x = 0; x < W; x++) vl(x, 47 + 3 * Math.sin(x * 0.05 + 1), 12, g3(k, '#a4dcb0', '#a868a0', '#36488c'));
    fall(k, 0, 0, W, 56, 84, 1); glass(k, 0, 0, W, 56, 16); if (S.wh > 0.02) for (x = 0; x < W; x++) vl(x, 47 + 3 * Math.sin(x * 0.05 + 1), 9, t3(k, '#f0f6ff', '#d8b4c8', '#7c8cc4'), 0.85 * S.wh);
    var wf = lc(k, '#fff6ea'), ws = lc(k, '#e4ccd4');
    rect(0, 0, 3, 56, wf); rect(21, 0, 3, 56, wf); vl(23, 0, 56, ws); rect(125, 0, 3, 56, wf);
    e = evOf(c, 'cat'); if (e) { var up = env(e.p, 0.18, 0.82), cy = 58 - 20 * up, cc = lc(k, '#ff9a5a', 0.1), c2 = lc(k, '#ffd8b0', 0.1), look = Math.round(Math.sin(e.tt * 0.9) * 1.4); ell(58, cy + 8, 11, 9, cc); poly([[48, cy + 3], [49, cy - 6], [56, cy]], cc); poly([[68, cy + 3], [67, cy - 6], [60, cy]], cc); rect(50, cy - 2, 2, 3, c2); rect(64, cy - 2, 2, 3, c2); ell(58, cy + 11, 5, 3.6, c2); for (i = 0; i < 2; i++) { ell(53.5 + i * 9, cy + 6, 2.3, Math.sin(e.tt * 0.7) > 0.96 ? 0.5 : 2.3, '#f4ffd0'); rect(53 + i * 9 + look, cy + 5, 1, 3, '#3a2a58'); } rect(57, cy + 9, 2, 1, '#e8607a'); }
    rect(0, 56, W, 8, lc(k, '#f6a890')); hl(0, 56, W, lc(k, '#ffd4bc')); rect(0, 62, W, 2, lc(k, '#d87a80'));
    var tl = lc(k, '#2fa8a0'), tl2 = lc(k, '#7ce0cc'), ne = k.nightF * 0.4, co = lc(k, '#f0566a', ne), co2 = lc(k, '#ff9c98', ne), vi = lc(k, '#7a68d8'), vi2 = lc(k, '#b8a8ff'), ye = lc(k, '#ffc030', ne), ps = lc(k, '#fff0dc'), pd = lc(k, '#d8b8c8');
    /* posts */
    [[69, 20, 40], [98, 17, 42], [35, 40, 20], [47, 50, 10], [12, 30, 30]].forEach(function (q) { rect(q[0], q[1], 2, q[2] + (56 - q[1] - q[2]) + 2, ps); vl(q[0] + 1, q[1], 58 - q[1], pd); });
    rect(12, 29, 8, 2, ps);
    /* lift */
    rect(111, 9, 11, 52, vi); rect(113, 11, 7, 48, lc(k, '#4a3f98')); vl(111, 9, 52, vi2); for (i = 0; i < 6; i++) { y = 59 - ((S.mr || 0) * 10 + i * 8) % 48; rect(113, y, 7, 2, vi2); } ell(116.5, 9, 5.5, 3, vi2);
    /* pinwheel */
    S.pw = (S.pw || 0) + k.dt * (0.5 + k.wf * 5); vl(90, 27, 7, ps); for (i = 0; i < 4; i++) { var a = S.pw + i * PI / 2; poly([[90.5, 26], [90.5 + Math.cos(a) * 7, 26 + Math.sin(a) * 7], [90.5 + Math.cos(a + 0.75) * 5, 26 + Math.sin(a + 0.75) * 5]], i % 2 ? co : ye); } ell(90.5, 26, 1.3, 1.3, ps);
    /* back of the loop and funnel */
    ring(82, 44, 14, co, 1, 2);
    ell(35, 25, 23, 7, tl); ell(35, 25.6, 20.5, 5.4, lc(k, '#1f7f98')); ell(35, 27, 12, 3, lc(k, '#186a88')); ell(35, 28, 4, 1.4, lc(k, '#125070'));
    S.mr = (S.mr === undefined ? 3 : S.mr) + k.dt * (0.75 + k.wf * 0.5);
    var N = 9, cols = ['#ff4a5a', '#ffc830', '#4a90ff', '#50d870', '#ff8a30', '#c070ff', '#ff4a5a', '#40d8e0', '#ff80c0'], front = [], ge = evOf(c, 'gold');
    for (i = 0; i < N; i++) { var u = ((S.mr / MR.T + i / N) % 1), q = MR.p[Math.floor(u * 1200)], isg = ge && i === 0; front.push([q, isg ? '#fff080' : cols[i], isg ? env(ge.p, 0.06, 0.94) : 0, u]); }
    front.forEach(function (f) { if (f[0][0] < 58 && f[0][1] < 33) { marble(k, f[0][0], f[0][1] - 1.5, 2.7, f[1], 0.3 + k.nightF * 0.3 + f[2] * 0.4); if (f[2]) pool(f[0][0], f[0][1], 9, '#ffc040', 0.6 * f[2]); } });
    /* funnel front wall and cone */
    for (y = 26; y < 42; y++) { var hw = y < 32 ? Math.sqrt(Math.max(0, 1 - Math.pow((y - 25) / 7, 2))) * 23 : 0, cw = y < 40 ? 22.4 * Math.pow(1 - (y - 25) / 16, 0.8) + 1.6 : 3, f; for (x = Math.round(35 - cw); x < 35 + cw; x++) { var ry = 25 + 6.4 * Math.sqrt(Math.max(0, 1 - Math.pow((x + 0.5 - 35) / 22.6, 2))); if (y >= ry) px(x, y, y < ry + 1.5 ? tl2 : x < 35 - cw * 0.35 ? tl2 : x < 35 + cw * 0.45 ? tl : lc(k, '#24889a')); } }
    /* ramps */
    for (x = 56; x < 112; x++) { a = (108 - x) / 52; y = 13 + 8 * a + 1.5 * Math.sin(clamp(a, 0, 1) * PI) + 2.4; rect(x, y, 1, 3, co); rect(x, y, 1, 1, co2); }
    for (x = 27; x < 83; x++) { a = clamp((x - 31) / 51, 0, 1); y = 46 + 9 * a * a * (3 - 2 * a) + 2.4; rect(x, y, 1, 3, x % 8 < 6 ? ye : lc(k, '#ff9a40', ne)); rect(x, y, 1, 1, lc(k, '#ffe89a')); }
    rect(26, 43, 2, 6, ye); for (x = 82; x < 113; x++) { y = 55 + 2.4 * (x - 83) / 32 + 2.4; rect(x, y, 1, 3, vi); rect(x, y, 1, 1, vi2); }
    arc(82, 44, 14, -0.2, PI + 0.2 , co, 1, 2); ring(82, 44, 14, co2, 0.55, 1);
    front.forEach(function (f) { if (f[0][0] >= 58 || f[0][1] >= 41) { marble(k, f[0][0], f[0][1], 2.7, f[1], 0.25 + k.nightF * 0.3 + f[2] * 0.4); if (f[2]) pool(f[0][0], f[0][1], 9, '#ffc040', 0.6 * f[2]); } });
    if (S.la > 0.03) [[12, 28], [70, 18], [99, 15]].forEach(function (q) { pool(q[0], q[1] - 2, 11, '#ffa040', 0.45 * S.la); ell(q[0], q[1] - 3, 1.8, 1.8, '#fff0b0', S.la); });
  } });

/* ---------------- 8 clockwork ---------------- */
function gear(cx, cy, N, hub, spk) { /* module 2: pitch radius = N */
  var a = [], R = N + 2, x, y; for (y = Math.floor(cy - R - 1); y <= cy + R + 1; y++) for (x = Math.floor(cx - R - 1); x <= cx + R + 1; x++) { if (x < 0 || y < 0 || x >= W || y >= H) continue; var dx = x + 0.5 - cx, dy = y + 0.5 - cy, r = Math.sqrt(dx * dx + dy * dy); if (r < R + 0.6) a.push(x, y, r, (Math.atan2(dy, dx) / TAU + 1) % 1, (-dx * 0.6 - dy * 0.8) / (r || 1)); }
  return { n: N, cx: cx, cy: cy, a: a, hub: hub, spk: spk };
}
function drawGear(k, G, rot, c0, c1, c2, sh) {
  var a = G.a, N = G.n, i, ri = N - 2.2, ro = N + 1.9, web = N * 0.74, rt = rot / TAU, p2 = TAU * N / N; rt -= Math.floor(rt);
  for (i = 0; i < a.length; i += 5) {
    var r = a[i + 2], u = a[i + 3] - rt, al = 1, col = c0; if (u < 0) u += 1;
    if (r > ri) { var w = (u * N) % 1; w = Math.abs(w - 0.5) * TAU * r / N; al = clamp((1.95 - (r - N) * 0.32) - w + 0.5, 0, 1) * clamp(ro - r + 0.5, 0, 1); if (al <= 0) continue; if (r < ri + 1) al = Math.max(al, ri + 1 - r); }
    if (r > web) col = a[i + 4] > 0.35 ? c1 : a[i + 4] < -0.45 ? c2 : c0;
    else if (r > web - 1.2) col = c2;
    else if (G.spk && r > G.hub + 1.6) { var s = (u * G.spk) % 1; s = Math.abs(s - 0.5) * TAU * r / G.spk; al = clamp(N * 0.1 + 1 - s + 0.5, 0, 1); if (al <= 0) continue; }
    else if (r < G.hub * 0.42) col = c2; else if (r < G.hub) col = c1;
    if (sh) px(a[i] + 1, a[i + 1] + 2, sh, al * 0.22); else span(a[i], a[i] + 1, a[i + 1], col, al);
  }
}
var CG = (function () { function at(g, th, N, hub, spk) { var d = g.n + N, q = gear(g.cx + Math.cos(th) * d, g.cy + Math.sin(th) * d, N, hub, spk); q.par = g; q.th = th; return q; }
  var A = gear(76, 37, 24, 6, 6), B = at(A, 3.2, 15, 4.5, 5), D = at(A, -0.36, 12, 4, 0), E = at(B, 2.25, 9, 3.4, 0); return [A, B, D, E]; })();
function meshRot(g, rp) { var P5 = g.par, ua = (g.th - rp) * P5.n / TAU; return g.th + PI - TAU / g.n * (0.5 - ua); }
W3.add({ id: 'sandcastle', name: 'Sandcastle', how: 'A great sandcastle on the beach: tide and weather wreck it, and its builders raise it again',
  ev: [],
  draw: function (c, o) {
    /* simple stand-in; the real world is worlds/tiny.sandcastle.js */
    var k = fr(c, o), x, i, s0 = g3(k, '#f0c078', '#d88060', '#6c6494'), s1 = g3(k, '#ffe0a0', '#ffb070', '#98a0d0'), s2 = g3(k, '#b87c5c', '#7c4468', '#383860');
    sky(k, 0, 0, W, 34, 96, 8, 4, 3); rect(0, 33, W, 9, g3(k, '#3c9cc8', '#8c5c90', '#283c78')); hl(0, 33, W, g3(k, '#a0e0f0', '#f0a898', '#6c88c8')); rect(0, 42, W, 22, s0); hl(0, 42, W, s1);
    [[40, 34, 56, 22], [50, 24, 34, 14], [44, 20, 9, 20], [80, 22, 9, 16], [60, 8, 13, 22]].forEach(function (q) { rect(q[0], q[1], q[2], q[3], s0); rect(q[0], q[1], 2, q[3], s1); rect(q[0] + q[2] - 3, q[1], 3, q[3], s2); for (x = 0; x < q[2]; x += 4) rect(q[0] + x, q[1] - 2, 2, 2, s1); });
    var w0 = k.la > 0.3 || k.nightF > 0.3 || k.duskF > 0.5 ? C('#ffd070') : s2; [[47, 26], [66, 14], [66, 30], [84, 28]].forEach(function (q) { rect(q[0], q[1], 3, 5, w0); }); rect(64, 44, 8, 12, s2);
    for (i = 0; i < 3; i++) hl(0, 58 + i * 2, W, s2, 0.12); fall(k, 0, 0, W, H, 70, 1);
  } });

/* ---------------- 9 orrery ---------------- */
/* orbit radius, planet radius, true period in years, start angle, arm height, colours lit and shaded */
var PLN = [[14, 2.3, 0.241, 0.8, 35, '#d8ccf8', '#8c78c0'], [22, 3.4, 0.615, 3.9, 38, '#ffd0b0', '#e07898'], [31, 4.1, 1, 6.2, 41, '#58c8f8', '#3464c8'], [38, 3.1, 1.881, 0.6, 44, '#ff7a58', '#b83c60'], [45, 5, 29.46, 2.8, 47, '#ffc878', '#d87868']];
var STARMAP = [[[41, 21], [48, 25], [55, 22], [61, 28], [68, 25]], [[92, 8], [100, 12], [107, 7], [114, 13]], [[106, 27], [114, 24], [118, 32], [110, 36], [106, 27]]];
var CHART = mkEdge(function (x, y) { var d = Math.sqrt((x - 80) * (x - 80) + (y - 25) * (y - 25)); return Math.min(Math.abs(d - 21), Math.abs(d - 41)) - 0.1; }, 0.8);
W3.add({ id: 'orrery', name: 'Orrery', how: 'Planets ride brass arms round a glowing sun at their true relative speeds, the moon circling earth; clouds, rain and snow drift through the living star chart behind, wind winds the works faster',
  ev: [ { id: 'comet', mean: 700, dur: 9, night: true }, { id: 'constellation', mean: 800, dur: 18, night: true } ],
  draw: function (c, o) {
    var k = fr(c, o), S = k.S, t = k.t, i, j, x, y, e, em = 0.12 + S.la * 0.2 + k.nightF * 0.12 + k.cl * 0.15, CX = 80, EL = 0.4;
    bands(0, 0, W, 56, t3(k, '#f4ccb8', '#98486e', '#3c2858'), t3(k, '#f8d8c0', '#b45878', '#442e62'), t3(k, '#fce4cc', '#d47880', '#50366c'), 6);
    rect(0, 55, W, 9, g3(k, '#c87888', '#7c3868', '#2c2050')); hl(0, 55, W, g3(k, '#eca8a4', '#b85c80', '#4c3a78'));
    dull(k, 0, 0, W, 55);
    /* hanging chart: a painted sky that carries the weather */
    rect(33, 4, 92, 46, t3(k, '#c89088', '#6c3060', '#241a48'), 0.5);
    var g0 = t3(k, '#5a8ce0', '#4c48a8', '#1e2a70'), g1 = t3(k, '#6ca0ea', '#7450a8', '#283482'), g2 = t3(k, '#88bcf0', '#a8609c', '#363c8c'), gr = t3(k, '#fff4d0', '#ffd8b0', '#c8c8f8'), ga9 = 1;
    bands(32, 3, 92, 45, g0, g1, g2, 6); setClip(32, 3, 92, 45);
    for (i = 0; i < CHART.length; i += 3) px(CHART[i], CHART[i + 1], gr, CHART[i + 2] * 0.2);
    e = evOf(c, 'constellation'); var ce = e ? env(e.p, 0.15, 0.85) : 0;
    STARMAP.forEach(function (s, si) { var hot = ce * smooth01(e ? e.p : 0, si * 0.12, si * 0.12 + 0.15); for (j = 1; j < s.length; j++) line(s[j - 1][0], s[j - 1][1], s[j][0], s[j][1], gr, 0.24 + hot * 0.55); s.forEach(function (p) { if (hot > 0.02) pool(p[0] + 0.5, p[1] + 0.5, 5, '#ffe090', 0.6 * hot); rect(p[0], p[1], 2, 2, gr, 0.85); }); });
    overcast(k, 32, 3, 92, 45);
    e = evOf(c, 'comet'); if (e) for (i = 0; i < 18; i++) { var q = e.p * 1.3 - i * 0.016; if (q > 0 && q < 1) ell(36 + q * 58, 36 - 26 * q + 9 * q * q, 1.7 - i * 0.07, 1.7 - i * 0.07, i < 3 ? '#ffffff' : '#bfe4ff', (1 - i / 18) * env(q, 0.1, 0.85)); }
    fall(k, 32, 3, 92, 45, 64, 1); glass(k, 32, 3, 92, 45, 10); noClip();
    rect(29, 1, 98, 2, lc(k, '#d8786c')); hl(29, 1, 98, lc(k, '#ffb09a')); rect(29, 48, 98, 2, lc(k, '#d8786c')); hl(29, 48, 98, lc(k, '#ffb09a'));
    /* works: turning angle in earth years */
    S.yr = (S.yr === undefined ? 0 : S.yr) + k.dt * (0.75 + k.wf * 1.2) / 44; var yr = S.yr;
    var b0 = lc(k, '#e0a048', em), b1 = lc(k, '#ffd874', em), b2 = lc(k, '#fff0b4', em), b3 = lc(k, '#b86c58', em);
    if (S.la > 0.02) pool(CX, 21, 40, '#ff9a48', 0.3 * S.la);
    pool(CX, 21, 19, '#ffc050', 0.28 + 0.24 * S.la);
    var jg = S.st * 0.8;
    var P5 = PLN.map(function (p, i) { var a = p[3] + yr * TAU / p[2] * -1, s = Math.sin(a), cs = Math.cos(a); return { p: p, i: i, s: s, x: CX + p[0] * cs, ay: p[4] + p[0] * EL * s * 0.3, y: 25 + p[0] * EL * s + jg * Math.sin(t * 2.4 + i * 1.7), z: 1 + 0.12 * s }; });
    function arm(q) { cap(CX, q.p[4], q.x, q.ay, 1.8, b3); cap(CX, q.p[4] - 0.5, q.x, q.ay - 0.5, 1, b1); cap(q.x, q.ay, q.x, q.y + 2, 1.5, b1); ell(q.x, q.ay, 1.7, 1.5, b2); }
    function ball(x, y, r, lit, sh) { var dx = CX - x, dy = 21 - y, l = Math.sqrt(dx * dx + dy * dy) || 1; ell(x, y, r, r, lc(k, sh, 0.25 + em)); ell(x + dx / l * r * 0.28, y + dy / l * r * 0.28, r * 0.78, r * 0.78, lc(k, lit, 0.3 + em)); if (r > 2.5) px(x + dx / l * r * 0.55, y + dy / l * r * 0.55, '#fffbe8', 0.9); }
    function planet(q) { var p = q.p, r = p[1] * q.z; 
      if (q.i === 4) { var ra = 0.35; for (j = 0; j < 40; j++) { var a = PI + j / 40 * PI, ex = Math.cos(a) * 9.6, ey = Math.sin(a) * 2.8; rect(q.x + ex * Math.cos(ra) - ey * Math.sin(ra) - 0.5, q.y - ex * Math.sin(ra) * 0.8 + ey, 1, 1, lc(k, '#e8b0a0', em + 0.2)); } ball(q.x, q.y, r, p[5], p[6]); hl(q.x - 3, q.y + 1, 6, lc(k, '#f0a880', em + 0.2), 0.6); for (j = 0; j <= 48; j++) { a = j / 48 * PI; ex = Math.cos(a) * 9.6; ey = Math.sin(a) * 2.8; rect(q.x + ex * Math.cos(ra) - ey * Math.sin(ra) - 0.5, q.y - ex * Math.sin(ra) * 0.8 + ey, 1, 2, lc(k, '#fff0c8', em + 0.3)); } return; }
      if (q.i === 2) { var ma = -yr * TAU * 13.37, ms = Math.sin(ma), mx = q.x + Math.cos(ma) * 7, my = q.y - 1 + ms * 2.4; if (ms < 0) ball(mx, my, 1.6, '#fffaf0', '#b8b0d0'); ball(q.x, q.y, r, p[5], p[6]); ell(q.x - 0.8, q.y - 0.6, 1.4, 1.1, lc(k, '#70d880', em + 0.2)); if (ms >= 0) ball(mx, my, 1.6, '#fffaf0', '#b8b0d0'); return; }
      ball(q.x, q.y, r, p[5], p[6]); }
    var back = P5.filter(function (q) { return q.s < 0; }).sort(function (m, n) { return m.s * m.p[0] - n.s * n.p[0]; }), front = P5.filter(function (q) { return q.s >= 0; }).sort(function (m, n) { return m.s * m.p[0] - n.s * n.p[0]; });
    back.forEach(function (q) { arm(q); planet(q); });
    /* base drum and edge-on gear train */
    ell(CX, 62, 24, 1.8, t3(k, '#a45c78', '#54285a', '#1a1438'), 0.6);
    ell(CX, 60, 20, 2.6, lc(k, '#8a3c68')); rect(CX - 20, 56, 40, 4, lc(k, '#b84c70')); ell(CX, 56, 20, 2.4, lc(k, '#e07a88')); 
    rect(CX - 1, 24, 3, 31, b0); vl(CX - 1, 24, 31, b2); vl(CX + 1, 24, 31, b3);
    [[53.5, 14, 22, 1], [50, 8, 13, -1.7]].forEach(function (g) { ell(CX, g[0] + 0.8, g[1], 1.9, b3); ell(CX, g[0] + 0.6, g[1], 1.8, b1); ell(CX, g[0] - 1, g[1], 1.6, b2); ell(CX, g[0] - 1, g[1] * 0.7, 1, b0); for (i = 0; i < g[2]; i++) { var a = i / g[2] * TAU + yr * TAU * g[3], sx = Math.cos(a); if (Math.sin(a) > 0) rect(CX + sx * g[1] - 0.5, g[0] + 0.2 + Math.sin(a) * 1.4, 1, 2, b3); } });
    /* side pinion that drives the train */
    rect(CX + 17, 47, 2, 9, b3); ell(CX + 18, 53.5, 3.6, 1.6, b0); ell(CX + 18, 52.6, 3.4, 1.1, b1); ell(CX + 18, 46.5, 2.2, 1.4, b1); var ka = yr * TAU * -4; cap(CX + 18, 46, CX + 18 + Math.cos(ka) * 6, 46 + Math.sin(ka) * 1.6, 1.4, b2); ell(CX + 18 + Math.cos(ka) * 6, 45 + Math.sin(ka) * 1.6, 1.4, 1.6, lc(k, '#f0566a', em));
    PLN.forEach(function (p) { ell(CX + 0.5, p[4], 3, 1.5, b0); hl(CX - 2, p[4] - 1, 4, b2); });
    /* sun globe, always lit */
    ell(CX + 0.5, 21, 7.6, 7.6, '#ffa238'); ell(CX + 0.5, 20.8, 6.4, 6.4, '#ffc650'); ell(CX - 0.4, 19.8, 4.2, 4.2, '#ffe488'); ell(CX - 1, 19, 2, 2, '#fffbe0');
    front.forEach(function (q) { arm(q); planet(q); });
  } });

/* ---------------- 10 ship in a bottle ---------------- */
var botF = function (x, y) { var b = rbox(x, y, 52, 34.5, 48, 21, 16), n = rbox(x, y, 104, 35, 13, 7, 3), s; s = Math.min(21 - Math.abs(y - 34.5) - Math.max(0, x - 86) * 0.82, 104 - x, x - 60) ; return Math.max(b, n, s); };
var BOT = mkMask(botF), BOTE = mkEdge(botF, 2.2);
var SHIP = (function () { /* 40x34 raster, colour index; waterline at row 29, centre col 20 */
  var m = [], i, x, y; for (y = 0; y < 34; y++) m.push(new Array(41).fill(0));
  function box(x0, y0, w, h, v) { for (var j = 0; j < h; j++) for (var i = 0; i < w; i++) if (m[y0 + j] && x0 + i >= 0 && x0 + i < 41) m[y0 + j][x0 + i] = v; }
  box(12, 3, 1, 24, 4); box(21, 1, 1, 26, 4); box(30, 5, 1, 22, 4);
  function sail(cx, y0, w, h) { for (var j = 0; j < h; j++) { var bul = Math.round(Math.sin((j + 0.5) / h * PI) * 1.6), ww = w + Math.round(j / h * 2); for (var i = 0; i < ww; i++) m[y0 + j][Math.round(cx - ww / 2) + i + bul] = i >= ww - 2 ? 2 : 1; } }
  sail(12, 5, 6, 5); sail(12, 11, 8, 8); sail(21, 3, 7, 6); sail(21, 10, 9, 10); sail(30, 7, 5, 5); sail(30, 13, 7, 7);
  for (i = 0; i < 8; i++) box(34 + Math.floor(i * 0.7), 22 - i, 1, 1, 4); for (i = 0; i < 6; i++) box(34, 13 + i + 2, Math.max(1, i * 0.8 | 0), 1, 1);
  box(13, 0, 4, 2, 5); box(22, 0, 5, 1, 5); m[1][22] = 5; m[1][23] = 5; m[1][24] = 5; box(12, 1, 1, 3, 4);
  for (y = 0; y < 8; y++) { var x0 = 5 + Math.round(y * 0.6), x1 = 37 - Math.round(y * 0.9); box(x0, 24 + y, x1 - x0, 1, y === 1 ? 6 : y > 5 ? 8 : 3); } box(4, 21, 8, 4, 3); box(4, 21, 8, 1, 6); for (i = 0; i < 5; i++) box(13 + i * 4, 27, 2, 1, 7); box(6, 22, 2, 2, 7);
  return m; })();
W3.add({ id: 'shipbottle', name: 'Ship in a Bottle', how: 'A tall ship rides living waves inside the glass under its own small sky; wind and storm rock her harder, rain and snow fall in the bottle, lanterns and a lighthouse light up',
  ev: [ { id: 'whale', mean: 700, dur: 12, night: true }, { id: 'gulls', mean: 500, dur: 16, ok: function (q) { return !q.night; } } ],
  draw: function (c, o) {
    var k = fr(c, o), S = k.S, t = k.t, i, j, x, y, e, em = 0.1 + S.la * 0.15;
    bands(0, 0, W, 58, t3(k, '#f4c8a8', '#7a3f80', '#2e2658'), t3(k, '#f8d4b4', '#a04c84', '#3a2e66'), t3(k, '#fce0c4', '#cc6a80', '#483872'), 6);
    patch(k, 90, 1, 22, 22, 0.3, 0.3); dull(k, 0, 0, W, 57);
    rect(0, 57, W, 7, g3(k, '#d8848a', '#8a3f70', '#2c2254')); hl(0, 57, W, g3(k, '#f8b4a8', '#c8607c', '#4a3c78'));
    ell(56, 61, 46, 2, t3(k, '#b06478', '#5c2c5c', '#1c1840'), 0.7);
    save();
    sky(k, 3, 13, 116, 36, 25, 26, 4, 3);
    /* islet with lighthouse near the neck */
    ell(92, 45.5, 9, 4.4, lc(k, '#8a7ac0')); ell(90, 42, 6, 2, lc(k, '#6cc890')); rect(91, 30, 4, 12, lc(k, '#fff4ec')); rect(91, 33, 4, 3, lc(k, '#f05a60')); rect(91, 39, 4, 2, lc(k, '#f05a60')); rect(91, 27, 4, 3, mix(lc(k, '#a8c0d8'), '#fff0a0', S.la)); hl(90, 26, 6, lc(k, '#f05a60')); hl(91, 25, 4, lc(k, '#f05a60'));
    if (S.la > 0.03) { pool(93, 28, 12, '#ffc060', 0.5 * S.la); var th = Math.cos(t * 0.7), ln = Math.abs(th) * 46; for (i = 3; i < ln; i++) for (j = -Math.ceil(i * 0.07); j <= i * 0.07; j++) addpx(93 + (th > 0 ? i : -i), 28 + j, '#ffe8a0', 0.28 * S.la * (1 - i / ln)); }
    var amp = 1.1 + k.wf * 1.8 + S.st * 1.3, sw = S.g * 0.9 + t * 0.6;
    function wave(x, l) { return [44, 47.5, 51][l] + amp * [0.5, 0.8, 1][l] * Math.sin(x * [0.2, 0.15, 0.12][l] - sw * [0.8, 1, 1.25][l] + l * 2); }
    var sea = [t3(k, '#7ad8dc', '#c87898', '#3c62a8'), t3(k, '#34b0c8', '#7a5aa0', '#2c4c98'), t3(k, '#1f88b8', '#4c4890', '#223a80')].map(function (q, i) { return k.cl > 0.01 ? mix(q, wcol(k, [['#9cc4cc', '#6fa4b4', '#4c86a0'][i], ['#a088ac', '#74689c', '#505084'][i], ['#40608c', '#304c78', '#223c68'][i]], [['#7ca4b0', '#50889c', '#346c88'][i], ['#84749c', '#605888', '#424474'][i], ['#345480', '#26406c', '#1a305c'][i]], [['#5c8094', '#3c6480', '#284c6c'][i], ['#685c88', '#4c4878', '#343864'][i], ['#28406c', '#1e325c', '#14264c'][i]], [['#b4d8e0', '#88bccc', '#6098b4'][i], ['#b8a0bc', '#8c80ac', '#646498'][i], ['#5074a0', '#3c5c8c', '#2c4c7c'][i]]), k.cl * 0.8) : q; }), crest = t3(k, '#f0ffff', '#ffd8c8', '#9cc0f0');
    for (x = 3; x < 116; x++) { y = Math.round(wave(x, 0)); vl(x, y, 20, sea[0]); }
    /* ship, sampled through its own roll */
    var roll = (0.075 + k.wf * 0.08 + S.st * 0.09) * Math.sin(sw * 0.8), cyy = 46.8 + (0.9 + amp * 0.45) * Math.sin(sw * 0.8 + 1.3), cx = 57 + 4 * Math.sin(t * 0.23), bil = 1.3 + 1.1 * Math.sin(S.g * 0.7) + S.st, cr = Math.cos(roll), sr = Math.sin(roll), pal = [0, lc(k, '#fff8e4', em), lc(k, '#e8c8c8', em), lc(k, '#c84a5a', em), lc(k, '#8a4a78', em), lc(k, '#ff5a50', em), lc(k, '#ffd070', em), mix(lc(k, '#8a3058'), '#ffe890', S.la), lc(k, '#fff0dc', em)];
    for (y = 13; y < 58; y++) for (x = 28; x < 84; x++) { var dx = x + 0.5 - cx, dy = y + 0.5 - cyy, u = Math.floor(dx * cr + dy * sr + 20.5), v = Math.floor(-dx * sr + dy * cr + 28.5); if (v >= 0 && v < 34 && u >= 0 && u < 41) { var u2 = v > 2 && v < 21 ? Math.round(u - bil * Math.sin(PI * (v - 3) / 18)) : u, v0 = SHIP[v][u]; if (u2 !== u && u2 >= 0) { var v1 = SHIP[v][u2]; v0 = v1 === 1 || v1 === 2 ? v1 : v0 === 1 || v0 === 2 ? 0 : v0; } if (v0) span(x, x + 1, y, pal[v0], 1); } }
    if (S.la > 0.03) { pool(cx - 15 , cyy - 7, 8, '#ffa040', 0.6 * S.la); ell(cx - 15, cyy - 8, 1.4, 1.4, '#fff0b0', S.la); pool(cx, cyy, 16, '#ff9040', 0.18 * S.la); }
    e = evOf(c, 'whale'); if (e) { var wa = Math.sin(clamp(e.p, 0, 1) * PI), wy = 52 - 9 * smooth01(wa, 0.1, 0.8), wc = lc(k, '#5a68c8', 0.2); ell(22, wy + 3, 9, 6, wc, env(e.p, 0.1, 0.9)); ell(20, wy + 5, 6, 3, lc(k, '#c8d4f8', 0.2), env(e.p, 0.1, 0.9)); rect(16, wy + 1, 2, 2, '#ffffff', env(e.p, 0.1, 0.9)); cap(32, wy + 5, 36, wy - 1, 2.6, wc, env(e.p, 0.1, 0.9)); cap(33, wy - 3, 36, wy - 1, 2, wc, env(e.p, 0.1, 0.9)); cap(39, wy - 3, 36, wy - 1, 2, wc, env(e.p, 0.1, 0.9)); if (e.p > 0.35 && e.p < 0.75) for (i = 0; i < 8; i++) { var sp = (e.tt * 0.7 + i / 8) % 1; px(23 + (i % 2 ? 1 : -1) * sp * 5, wy - 3 - Math.sin(sp * PI) * 9, '#f0ffff', 0.9); } }
    for (i = 1; i < 3; i++) for (x = 3; x < 116; x++) { y = Math.round(wave(x, i)); vl(x, y, 20, sea[i]); var cw = Math.sin(x * [0, 0.15, 0.12][i] - sw * [0, 1, 1.25][i] + i * 2); if (cw < -0.35) px(x, y, crest, 0.9); if (cw < -0.75 && k.wf > 0.4) px(x, y + 1, crest, 0.6); }
    /* bow wave and a wake streaming astern */
    var bwy = 49 + 1.2 * Math.sin(sw * 0.8 + 2.2); ell(cx + 15, bwy, 3.6 + Math.sin(sw * 1.6), 1.5, '#ffffff', 0.9); ell(cx + 17, bwy - 1.4, 1.8, 1.2, '#ffffff', 0.8);
    for (i = 0; i < 9; i++) { var wu = (S.g * 0.28 + i / 9) % 1; ell(cx - 12 - wu * 40, 50 + Math.sin(wu * 9 + i) * 0.8, 3.4 - wu * 2, 1.1, crest, 0.85 * (1 - wu)); }
    e = evOf(c, 'gulls'); if (e) for (i = 0; i < 3; i++) { var g = env(e.p, 0.1, 0.9), gx = 10 + e.p * 66 - i * 7, gy = 24 + i * 2.5 + Math.sin(e.tt * 0.8 + i) * 2, u2 = Math.sin(e.tt * 6 + i) > 0 ? -1 : 1; hl(gx - 1, gy, 3, '#ffffff', g); px(gx - 2, gy + u2, '#ffffff', g); px(gx + 2, gy + u2, '#ffffff', g); px(gx - 3, gy + u2, '#ffffff', g); px(gx + 3, gy + u2, '#ffffff', g); }
    fall(k, 3, 14, 100, 36, 62, 1); if (S.wet > 0.05) for (i = 0; i < 6; i++) ringlet(k, 14 + i * 15, 50 + i % 2 * 2, 3.5, 1.2, i, S.wet);
    cutTo(BOT); edge(BOTE, t3(k, '#e8fbf4', '#ffd8dc', '#88a4e0'), 0.8);
    cap(16, 18.4, 40, 17.4, 2, '#ffffff', t3n(k, 0.75, 0.55, 0.35)); cap(45, 17.4, 48, 17.4, 2, '#ffffff', t3n(k, 0.6, 0.45, 0.25)); hl(94, 31, 14, '#ffffff', t3n(k, 0.6, 0.5, 0.3)); 
    /* cork, twine, stand */
    rect(113, 30, 9, 11, lc(k, '#e8a070')); rect(113, 30, 9, 2, lc(k, '#ffc89a')); rect(113, 39, 9, 2, lc(k, '#c07868')); rect(108, 27, 5, 17, lc(k, '#d8506a')); rect(108, 27, 5, 2, lc(k, '#ff8a90'));
    [24, 78].forEach(function (q) { poly([[q - 4, 54], [q + 6, 54], [q + 10, 61], [q - 8, 61]], lc(k, '#48a8a8')); rect(q - 6, 51, 3, 6, lc(k, '#8ce0d0')); rect(q + 5, 51, 3, 6, lc(k, '#2f8898')); }); rect(20, 58, 64, 2, lc(k, '#2f8898'));
  } });
