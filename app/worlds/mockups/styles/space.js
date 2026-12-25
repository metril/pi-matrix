/* Space: vintage space-travel posters. Big graphic planets, luminous gas, rich coloured skies. */
var MT = Math; /* captured once: the global lookup is slow inside a vm context */

/* ---------- shared kit ---------- */
/* three-key colour (day, dusk, night), greyed towards the world's weather tint */
function T3(k, d, u, n, wa) {
  var e = k.el, c = e >= 0.12 ? mixLab(u, d, clamp((e - 0.12) / 0.6, 0, 1)) : mixLab(u, n, clamp((0.12 - e) / 0.5, 0, 1));
  if (k.S && k.S.ov > 0.01) { c = mix(c, k.S.tc, k.S.ov * (wa ? 0.84 : 0.2)); if (wa && k.S.gl > 0.02) c = mix(c, '#a88cff', k.S.gl * 0.22); }
  return c;
}
function num3(k, d, u, n) { var e = k.el; return e >= 0.12 ? lerp(u, d, clamp((e - 0.12) / 0.6, 0, 1)) : lerp(u, n, clamp((0.12 - e) / 0.5, 0, 1)); }
/* periodic noise tile 256x64, values 0..1, sx/sy lattice cells */
function tile(seed, sx, sy) {
  var m = new Float32Array(256 * 64), x, y, o, lo = 9, hi = -9, i;
  for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) {
    var v = 0, am = 0.58, fx = sx, fy = sy;
    for (o = 0; o < 3; o++) {
      var u = x / 256 * fx, w = y / 64 * fy, xi = MT.floor(u), yi = MT.floor(w), xf = u - xi, yf = w - yi, x2 = (xi + 1) % fx, y2 = (yi + 1) % fy;
      xf = xf * xf * (3 - 2 * xf); yf = yf * yf * (3 - 2 * yf);
      var a = hsh(xi + yi * 57 + seed + o * 991), b = hsh(x2 + yi * 57 + seed + o * 991), c = hsh(xi + y2 * 57 + seed + o * 991), d = hsh(x2 + y2 * 57 + seed + o * 991);
      v += am * (a + (b - a) * xf + (c - a) * yf + (a - b - c + d) * xf * yf); am *= 0.5; fx *= 2; fy *= 2;
    }
    m[y * 256 + x] = v; if (v < lo) lo = v; if (v > hi) hi = v;
  }
  for (i = 0; i < m.length; i++) m[i] = (m[i] - lo) / (hi - lo);
  return m;
}
/* world state: eased weather weights, drift clock, particles, storm glow */
function sw(c, k, id, build, pal) {
  var S = c.st['sp_' + id], q, dt = k.dt, tg, i;
  if (!S) { S = c.st['sp_' + id] = { w: null, dr: 0, t: 0, gl: 0, ge: 0, p: [], hz: tile(17, 6, 4) }; build(S); }
  tg = { cl: k.wx === 'cloudy' ? 1 : 0, rn: k.wx === 'rain' ? 1 : 0, sn: k.snow ? 1 : 0, st: k.storm ? 1 : 0, li: k.lights || k.storm ? 1 : 0 };
  if (!S.w) S.w = tg; else for (q in tg) S.w[q] += (tg[q] - S.w[q]) * (1 - MT.exp(-dt * 1.2));
  S.t += dt * (0.6 + k.wf * 1.6); S.dr += dt * (1.6 + k.wind * 0.14); S.at = (S.at || 0) + dt * (1 + k.wf * 0.6);
  if (k.fl > 0.9) S.ge = 1; S.ge = MT.max(0, S.ge - dt * 0.45); S.gl += (S.ge * S.w.st - S.gl) * (1 - MT.exp(-dt * 2));
  if (!S.B) S.B = [mkBank(5, 7, 13), mkBank(9, 6, 11), mkBank(13, 6, 12)];
  wxTick(k, S, pal);
  k.S = S; return S;
}
function skyRamp(k, stops, y0, y1, bands) {
  var b, h = y1 - y0, col, ya, yb;
  for (b = 0; b < bands; b++) { col = grad(stops, (b + 0.5) / bands); ya = y0 + MT.round(b * h / bands); yb = y0 + MT.round((b + 1) * h / bands); rect(0, ya, W, yb - ya, col); }
}
function glow(cx, cy, r, col, a) {
  if (a < 0.02) return; col = C(col); cx = MT.round(cx); cy = MT.round(cy);
  for (var j = -r; j <= r; j++) for (var i = -r; i <= r; i++) { var d = 1 - MT.sqrt(i * i + j * j) / r; if (d > 0) px(cx + i, cy + j, col, a * d * d); }
}
function ell(cx, cy, rx, ry, c, a) {
  c = C(c);
  for (var j = -MT.ceil(ry); j <= ry; j++) { var q = 1 - j * j / (ry * ry); if (q < 0) continue; var w = MT.round(rx * MT.sqrt(q)); if (w < 1 && rx > 3) continue; hl(MT.round(cx) - w, MT.round(cy) + j, w * 2 + 1, c, a); }
}
function aaDisc(cx, cy, r, c, a) {
  c = C(c); a = a === undefined ? 1 : a; var R = MT.ceil(r + 1), X = MT.floor(cx), Y = MT.floor(cy);
  for (var j = -R; j <= R; j++) for (var i = -R; i <= R; i++) { var d = r + 0.5 - MT.sqrt((X + i - cx) * (X + i - cx) + (Y + j - cy) * (Y + j - cy)); if (d > 0) px(X + i, Y + j, c, a * MT.min(1, d)); }
}
function mkStars(n, y1, seed) { var r = rng(seed), a = [], i; for (i = 0; i < n; i++) a.push({ x: MT.floor(r() * W), y: MT.floor(r() * y1), b: 0.45 + r() * 0.55, p: r() * 6.28, big: r() > 0.88, c: r() }); return a; }
function stars(k, L, amt) {
  amt *= 1 - clamp(k.S.ov - 0.45 * k.S.w.rn, 0, 1); if (amt < 0.03) return;
  for (var i = 0; i < L.length; i++) {
    var s = L[i], a = amt * s.b * (0.75 + 0.25 * MT.sin(k.t * 0.7 + s.p)), c = s.c > 0.7 ? '#ffd8a0' : s.c > 0.4 ? '#ffffff' : '#a8e0ff';
    px(s.x, s.y, c, a); if (s.big && !inZone(s.x, s.y)) { px(s.x + 1, s.y, c, a * 0.4); px(s.x - 1, s.y, c, a * 0.4); px(s.x, s.y + 1, c, a * 0.4); px(s.x, s.y - 1, c, a * 0.4); }
  }
}
/* sphere: px list with normals + texture coordinates; tex = 256x64 colour index */
function mkGlobe(cx, cy, r, tilt, tex) {
  var g = { cx: cx, cy: cy, r: r, tex: tex, p: [] }, ct = MT.cos(tilt), st = MT.sin(tilt), x, y;
  for (y = MT.floor(cy - r - 1); y <= cy + r + 1; y++) for (x = MT.floor(cx - r - 1); x <= cx + r + 1; x++) {
    if (x < 0 || y < 0 || x >= W || y >= H) continue;
    var dx = (x - cx) / r, dy = (y - cy) / r, d = MT.sqrt(dx * dx + dy * dy), cov = clamp((1 - d) * r + 0.5, 0, 1);
    if (cov <= 0) continue; if (d > 0.998) { dx *= 0.998 / d; dy *= 0.998 / d; }
    var nz = MT.sqrt(1 - dx * dx - dy * dy), X = dx * ct + dy * st, Y = -dx * st + dy * ct;
    g.p.push([x, y, dx, dy, nz, cov, clamp(MT.floor((MT.asin(Y) / PI + 0.5) * 64), 0, 63), MT.floor((MT.atan2(X, nz) / TAU + 1) * 256)]);
  }
  return g;
}
function bandTex(seed, seq, wav, spots) {
  var n = tile(seed, 8, 5), t = new Uint8Array(256 * 64), x, y;
  for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) {
    var v = (y + (n[y * 256 + x] - 0.5) * wav) / 64, i = seq[clamp(MT.floor(v * seq.length), 0, seq.length - 1)];
    (spots || []).forEach(function (s) { var a = (x - s[0]) / s[2], b = (y - s[1]) / s[3], q = a * a + b * b; if (q < 1) i = q < 0.45 ? s[4] : s[5]; });
    t[y * 256 + x] = i;
  }
  return t;
}
var SHL = 7;
/* cols: lit colours, dark: night-side colour, L: light vector, hit(nx,ny,nz) optional extra shade 0..1 */
function drawGlobe(g, cols, dark, L, rot, hit, keep) {
  var lut = [], i, j, q, l = MT.sqrt(L[0] * L[0] + L[1] * L[1] + L[2] * L[2]), lx = L[0] / l, ly = L[1] / l, lz = L[2] / l, u = MT.floor(rot);
  for (i = 0; i < cols.length; i++) { var dk = mix(dark, cols[i], keep === undefined ? 0.2 : keep), a = []; for (j = 0; j < SHL; j++) a.push(j === SHL - 1 ? mix(cols[i], '#ffffff', 0.1) : mixLab(dk, cols[i], j / (SHL - 2))); lut.push(a); }
  for (i = 0; i < g.p.length; i++) {
    q = g.p[i]; var d = q[2] * lx + q[3] * ly + q[4] * lz, lv = d * 1.15 + 0.16;
    if (hit && d > 0) lv *= hit(q[2], q[3], q[4], lx, ly, lz);
    px(q[0], q[1], lut[g.tex[q[6] * 256 + ((q[7] + u) & 255)]][clamp(MT.floor(lv * SHL), 0, SHL - 1)], q[5]);
  }
}
function light3(k, d, u, n) { return [num3(k, d[0], u[0], n[0]), num3(k, d[1], u[1], n[1]), num3(k, d[2], u[2], n[2])]; }
/* ---- weather, one vocabulary for the whole style ----
   cloudy = rolling dust banks, rain = meteor shower, snow = tumbling ice crystals and frost, storm = aurora, driven dust, warning lamps */
function mkBank(seed, r0, r1) { /* 256-wide rolling cloud top, big and small billows in clumps: 1 rim, 2 lit, 3 mid, 4 base */
  var r = rng(seed), L = [], x = 0, m = new Uint8Array(256 * 34), y, i, top = [];
  while (x < 250) { var n = 3 + MT.floor(r() * 3), c0 = x, big = r1 * (0.75 + r() * 0.45); for (i = 0; i < n; i++) { var u = n > 1 ? i / (n - 1) * 2 - 1 : 0, q = MT.max(r0 * 0.7, big * (1 - MT.abs(u) * 0.55) * (0.8 + r() * 0.3)); L.push([c0 + big * 1.5 * (u + 1), r1 * 1.25 + 3 + MT.abs(u) * 4, q]); } x += big * (2.6 + r() * 1.1); }
  for (x = 0; x < 256; x++) { var t = 16 + 2 * MT.sin(x / 256 * TAU * 3); for (i = 0; i < L.length; i++) { var dx = MT.abs(((x - L[i][0] + 640) & 255) - 128) * 0.62; if (dx < L[i][2]) t = MT.min(t, L[i][1] - MT.sqrt(L[i][2] * L[i][2] - dx * dx) * 0.95); } top.push(MT.max(0, t)); }
  for (y = 0; y < 34; y++) for (x = 0; x < 256; x++) {
    var d = y - top[x], sl = top[(x + 3) & 255] - top[(x + 253) & 255], e = 5.5 + clamp(sl, -5, 5) * 0.75; /* faces turned to the light stay bright longer */
    m[y * 256 + x] = d < 0 ? 0 : d < 1 ? 1 : d < e ? 2 : d < e + 6 ? 3 : 4;
  }
  return m;
}
/* sky/light targets: [cloudy, meteor, ice, storm] x [day, dusk, night] */
var WXP = [['#a6acd0', '#8c6c9e', '#3c3e78'], ['#3e4894', '#40246a', '#10113c'], ['#a4badf', '#9484bc', '#3c4c90'], ['#443a86', '#301a5a', '#120d38']];
var WXM = [['#d6a080', '#b06a70', '#5c3c70'], ['#8a5078', '#5a2a60', '#1c1444'], ['#e2ccd0', '#b490b4', '#54508e'], ['#a85a48', '#82343c', '#3a1c40']];
function wxTick(k, S, pal) {
  var w = S.w, P = pal || WXP, a = [w.cl, w.rn, w.sn, w.st], n = a[0] + a[1] + a[2] + a[3], c = [0, 0, 0], i, j, q;
  S.ov = clamp(n, 0, 1); S.sv = 1 - S.ov;
  if (n > 0.001) { for (i = 0; i < 4; i++) if (a[i] > 0.001) { q = num3Lab(k, P[i]); for (j = 0; j < 3; j++) c[j] += q[j] * a[i] / n; } } else c = [128, 128, 160];
  S.tc = c; var lit = num3(k, 1, 0.8, 0.5) * (1 - 0.45 * clamp(a[1] + a[3], 0, 1));
  S.bk = [null, mix(c, '#ffffff', 0.62 * lit), mix(c, '#ffffff', 0.4 * lit), mix(c, '#ffffff', 0.18 * lit), mix(c, '#2c2a70', 0.14)];
  S.fr = clamp((S.fr === undefined ? (k.snow ? 0.7 : 0) : S.fr) + k.dt * (k.snow ? 0.07 : -0.1), 0, 1);
}
function num3Lab(k, p) { var e = k.el; return e >= 0.12 ? mixLab(p[1], p[0], clamp((e - 0.12) / 0.6, 0, 1)) : mixLab(p[1], p[2], clamp((0.12 - e) / 0.5, 0, 1)); }
/* ground colour: as T3, whitened by frost */
function GF(k, d, u, n) { var c = T3(k, d, u, n); return k.S.fr > 0.02 ? mix(c, num3Lab(k, ['#eef8ff', '#e4d8f0', '#9cc0ee']), k.S.fr * 0.55) : c; }
function bank(k, i, y0, sp, al) {
  if (al < 0.03) return; var S = k.S, B = S.B[i], off = MT.floor(S.dr * sp) + i * 71, x, y, v;
  for (y = MT.max(0, -y0); y < 34 && y + y0 < H; y++) { var a = al * (y > 21 ? (34 - y) / 13 : 1); for (x = 0; x < W; x++) { v = B[(y << 8) + ((x - off + 256000) & 255)]; if (v) px(x, y + y0, S.bk[v], a); } }
}
function cloudGlow(k, y) { var S = k.S; if (S.gl * S.w.st > 0.03) glow(clamp(k.s.lx, 20, 110), y, 26, '#e0b8ff', S.gl * S.w.st * 0.75); }
function aurora(k, yb, amp) {
  var S = k.S, st = S.w.st, n = S.hz, x, y, c, t = S.at; if (st < 0.03) return;
  if (!S.al) { S.al = []; for (y = 0; y < 26; y++) S.al.push(y < 3 ? mix('#f0fff4', '#5affb0', y / 3) : y < 12 ? mixLab('#5affb0', '#38c0f8', (y - 3) / 9) : mixLab('#38c0f8', '#e850f0', (y - 12) / 13)); }
  for (c = 1; c >= 0; c--) for (x = 0; x < W; x++) {
    var b = yb - c * 12 + (amp || 6) * MT.sin(x / 19 + t * (c ? -0.5 : 0.65) + c * 2) + 2.5 * MT.sin(x / 8 - t * 0.9 + c), ry = 0.5 + 0.28 * MT.sin(x / 3.3 + t * 0.7 + c + 2 * MT.sin(x / 21 + t * 0.3)) + 0.22 * MT.sin(x / 11 - t * 0.5), h = 22 + ry * 14, a0 = st * (0.35 + 0.65 * ry) * (c ? 0.6 : 1) * (0.86 + 0.14 * MT.sin(t * 0.8 + x / 30));
    for (y = 0; y < h; y++) { var q = y / h; px(x, b - y, S.al[MT.min(25, MT.floor(q * 25))], a0 * (1 - q * q) * softZ(x, b - y) * (y < 1 ? 0.6 : 1)); }
  }
}
/* behind the main subject: overcast sky, aurora. m: {y, au} */
function wxBack(k, m) {
  var S = k.S, w = S.w; m = m || {}; var y = m.y || 0;
  bank(k, 0, y - 8, 1, clamp(w.cl + w.sn * 0.8 + w.st * 0.6 + w.rn * 0.3, 0, 1));
  bank(k, 1, y + 6, 1.7, clamp(w.cl + w.sn * 0.45 + w.st * 0.2, 0, 1)); cloudGlow(k, y + 14);
  if (!m.noAu) aurora(k, m.au || 34, m.amp);
}
/* a bank rolling in front of the subject, before the ground. m: {y, dust} */
function wxFront(k, m) {
  var S = k.S, w = S.w, x, y; bank(k, 2, m.y === undefined ? 24 : m.y, 2.6, clamp(w.cl * 0.96 + w.st * 0.75 + w.sn * 0.4, 0, 1)); if (w.st > 0.03) cloudGlow(k, (m.y || 24) + 10);
  var hz = clamp((k.haze - 0.1) * 0.75, 0, 0.7); if (hz > 0.03) { var o1 = MT.floor(S.dr), dc = C(m.dust || '#c8c0e0'); for (y = 10; y < 58; y++) for (x = 0; x < W; x++) { var q = S.hz[(y << 8) + ((x - o1 + 25600) & 255)]; if (q > 0.34) px(x, y, dc, hz * (q > 0.6 ? 0.8 : 0.45)); } }
}
/* in front of everything. m: {g0, g1 ground range or none, hit(x,y) for objects, dust colour} */
function wxTop(k, m) {
  var S = k.S, w = S.w, i, j, p, a, dt = k.dt, g0 = m.g0 || 78, g1 = m.g1 || 84;
  if (w.st > 0.03) { /* dust driven sideways */
    if (!S.du) { S.du = []; for (i = 0; i < 17; i++) S.du.push([MT.random() * 170, m.d0 === undefined ? 26 + MT.random() * 37 : m.d0 + MT.random() * (63 - m.d0), 9 + MT.random() * 13, 0.8 + MT.random() * 0.5]); }
    var dc = C(m.dust || T3(k, '#d8ccff', '#d89cd0', '#8c84e0')); for (i = 0; i < 17; i++) { p = S.du[i]; p[0] += p[3] * (38 + 45 * k.wf) * dt; if (p[0] - p[2] > W) { p[0] = -MT.random() * 30; } for (j = 0; j < p[2]; j++) px(p[0] - j, p[1] + MT.sin((p[0] - j) / 13) * 1.2, dc, w.st * 0.8 * (1 - j / p[2])); }
  }
  if (w.rn > 0.03) { /* meteor shower: one shared slant, two depths */
    if (!S.mt) { S.mt = []; S.im = []; for (i = 0; i < 23; i++) S.mt.push(mt0({}, 1)); }
    var sl = 0.75 + k.wf * 0.9, ln = MT.sqrt(1 + sl * sl);
    for (i = 0; i < MT.round(23 * w.rn); i++) {
      p = S.mt[i]; var v = p.z ? 50 : 34, L = p.z ? 12 : 7; p.y += v / ln * dt; p.x += v * sl / ln * dt; if (p.yl === undefined) p.yl = g0 + p.r * (g1 - g0);
      if (p.y > 2 && (p.y > (p.z ? p.yl : g0) || (p.z && m.hit && m.hit(p.x, p.y)))) { if (p.y < 66) S.im.push([p.x, p.y, 0, p.y < g0 - 1 ? 1 : 0, p.z]); mt0(p, 0); continue; }
      if (p.x > W + 14) { mt0(p, 0); continue; }
      if (p.z) glow(p.x, p.y, 4, '#ffe8a8', 0.75);
      for (j = L; j >= 0; j--) { a = 1 - j / (L + 1); var c = j < 2 ? '#ffffff' : j < L * 0.5 ? '#ffe27a' : '#ff9a5c', X = p.x - j * sl / ln, Y = p.y - j / ln, z = inZone(X, Y) ? 0.7 : 1; px(X, Y, c, (p.z ? 0.35 + 0.65 * a : a * 0.85) * z); if (p.z && j < L * 0.7) px(X, Y - 1, c, a * z); }
    }
    for (i = S.im.length - 1; i >= 0; i--) { /* puffs on ground, blue shield glints on hulls */
      p = S.im[i]; p[2] += dt * 1.5; if (p[2] > 1) { S.im.splice(i, 1); continue; } a = 1 - p[2]; var R = p[4] ? 1 : 0.55;
      if (p[3]) { ring(MT.round(p[0]), MT.round(p[1]), MT.round(1 + p[2] * 4), '#a8f4ff', a); glow(p[0], p[1], 6, '#d8fcff', a * 0.8); }
      else { glow(p[0], p[1], 6, '#ffd890', a * 0.8 * R); for (j = -2; j <= 2; j++) { var ex = p[0] + j * p[2] * 4 * R, ey = p[1] - MT.sin(p[2] * PI) * (6 - MT.abs(j) * 1.6) * R; rect(MT.round(ex), MT.round(ey), p[2] < 0.6 ? 2 : 1, p[2] < 0.6 ? 2 : 1, '#ffe8c8', a); } }
    }
  }
  if (w.sn > 0.03) { /* big soft crystals tumble down */
    if (!S.cr) { S.cr = []; for (i = 0; i < 40; i++) S.cr.push({ x: MT.random() * 150 - 10, y: MT.random() * 66 - 4, b: i < 15 ? 1 : 0, r: i < 15 ? 2.4 + MT.random() * 1.5 : 0, s: MT.random() * 6, q: MT.random() }); }
    for (i = 0; i < 40; i++) {
      p = S.cr[i]; p.y += (p.b ? 5.5 : 3.8) * (0.8 + p.q * 0.4) * dt; p.x += (0.6 + k.wf * 9 + MT.sin(k.t * 0.6 + p.s) * 1.4) * dt; if (p.y > MT.min(66, g0 + p.q * (g1 - g0) + 1)) { p.y = -4; p.x = MT.random() * 140 - 10; } if (p.x > 132) p.x -= 140;
      a = w.sn * (inZone(p.x, p.y) ? 0.65 : 1);
      if (!p.b) { rect(MT.round(p.x), MT.round(p.y), p.q > 0.5 ? 2 : 1, p.q > 0.5 ? 2 : 1, '#ffffff', a * 0.85); continue; }
      var th = p.s + k.t * 0.35 * (p.q > 0.5 ? 1 : -1), sq = 0.55 + 0.45 * MT.abs(MT.cos(k.t * 0.3 + p.s)), cx = MT.round(p.x), cy = MT.round(p.y); glow(cx, cy, 5, '#9ad8ff', a * 0.55);
      for (j = 0; j < 6; j++) for (var u = 1; u <= p.r; u++) px(cx + MT.round(MT.cos(th + j * PI / 3) * u * sq), cy + MT.round(MT.sin(th + j * PI / 3) * u), u > 2 ? '#d8f2ff' : '#ffffff', a); px(cx, cy, '#ffffff', a);
    }
  }
}
function mt0(p, first) { p.x = MT.random() * 190 - 75; p.y = first ? MT.random() * 90 - 40 : -4 - MT.random() * 26; p.z = MT.random() < 0.55 ? 1 : 0; p.r = MT.random(); p.yl = undefined; return p; }
/* red warning lamp, storm only */
function warn(k, x, y, ph) { var s = k.S.w.st; if (s < 0.05) return; var b = 0.5 + 0.5 * MT.sin(k.t * 4 + (ph || 0)); glow(x, y, 6, '#ff3a4a', s * (0.3 + 0.6 * b)); rect(MT.round(x), MT.round(y), 2, 2, '#ff6a5a', s * (0.5 + 0.5 * b)); }
function shake(k, ph) { return k.S.w.st > 0.4 ? MT.round(MT.sin(k.t * 6 + (ph || 0))) : 0; }
/* driven haze over a whole scene */
function wxHz(k, a, c) { var S = k.S, o = MT.floor(S.dr * 3.2), x, y; c = C(c); for (y = 14; y < H; y++) for (x = 0; x < W; x++) { var q = S.hz[(((y * 2) & 63) << 8) + ((x - o + 256000) & 255)]; if (q > 0.3) px(x, y, c, a * clamp((q - 0.3) * 2.4, 0, 1) * (y < 20 ? (y - 13) / 7 : 1)); } }
/* overlay calm with a soft edge, so big glows show no seam */
function softZ(x, y) { return 1 - 0.42 * MT.max(clamp((74 - x) / 24, 0, 1) * clamp((24 - y) / 12, 0, 1), clamp((x - 90) / 16, 0, 1) * clamp((15 - y) / 9, 0, 1)); }
function lamp(k, x, y, r, a, col) { var l = k.S.w.li; if (l < 0.05) return; glow(x, y, r, col || '#ffb04a', a * l); }
function win(k, off) { return mix(off, '#ffe08a', k.S.w.li); }
/* small ship event: nose right, flame behind */
var SHIP = ['..aaa....', '.abbbaa..', 'rabbbbwwa', '.abbbaa..', '..aaa....'];
function shipAt(x, y, flip, a, fl) {
  x = MT.round(x); y = MT.round(y); var i, n = fl === undefined ? 5 : fl;
  for (i = 0; i < n; i++) { ep(flip ? x + 9 + i : x - 1 - i, y + 2, i < 2 ? '#fff2b0' : '#ff9a4a', a * (1 - i / n)); if (i < 2) { ep(flip ? x + 9 + i : x - 1 - i, y + 1, '#ffb85a', a * 0.6); ep(flip ? x + 9 + i : x - 1 - i, y + 3, '#ffb85a', a * 0.6); } }
  esp(SHIP, { a: '#c8d4ea', b: '#fff6e6', r: '#ff6a4a', w: '#38c8d8' }, x, y, flip, a);
}
function meteor(e, x0, y0, dx, dy, col) {
  var p = e.p, a = env(p, 0.2, 0.7), i; for (i = 0; i < 16; i++) { var u = p - i * 0.012; ep(x0 + dx * u, y0 + dy * u, i < 2 ? '#ffffff' : col, a * (1 - i / 16)); }
}

/* ---------- 1 Ring Plains ---------- */
W3.add({
  id: 'ringplains', name: 'Ring Plains',
  how: 'Two moons glide across the ringed giant trailing their shadows while bright clumps stream round the rings; the lit side and ring shadow swing with the hour, dust banks, meteors, ice crystals or aurora take over the sky, the lander lights up',
  ev: [
    { id: 'shuttle', mean: 800, dur: 14, ok: function (q) { return !q.storm; }, night: true, start: function (e) { e.y = rR(24, 32); }, draw: function (e) { shipAt(-12 + e.p * 74, e.y - e.p * 10, false, env(e.p, 0.08, 0.8)); } },
    { id: 'meteor', mean: 600, dur: 5, ok: function (q) { return !q.storm; }, night: true, draw: function (e) { meteor(e, 8, 20, 60, 26, '#ffd08a'); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), R = 25, CX = 86, CY = 29, TL = -0.33, SI = 0.27, RI = 32, RO = 58;
    var S = sw(c, k, 'ringplains', function (S) {
      S.star = mkStars(46, 44, 5); S.g = mkGlobe(CX, CY, R, TL, bandTex(3, [0, 1, 2, 1, 3, 2, 0, 2, 4, 1, 3, 1, 2, 0], 5, [[70, 40, 13, 5, 4, 0]]));
      var x, y, ct = MT.cos(TL), st = MT.sin(TL), CI = MT.sqrt(1 - SI * SI); S.r = [];
      for (y = 0; y < 50; y++) for (x = 0; x < W; x++) {
        var dx = x - CX, dy = y - CY, X = dx * ct + dy * st, Y = -dx * st + dy * ct, Z = Y / SI, rr = MT.sqrt(X * X + Z * Z), cov = clamp(MT.min(rr - RI, RO - rr) * 0.45 + 0.5, 0, 1);
        if (cov <= 0) continue; var f = (rr - RI) / (RO - RI), b = f < 0.2 ? 0 : f < 0.52 ? 1 : f < 0.62 ? 3 : f < 0.88 ? 2 : 0;
        var hid = Z < 0 && dx * dx + dy * dy < R * R; if (hid) continue;
        S.r.push([x, y, b, cov, (MT.floor(MT.atan2(Z, X) / TAU * 256) + 512) & 255, dx / R, dy / R, Z * CI / R, Z < 0 ? 1 : 0]);
      }
      S.cp = tile(91, 16, 8); S.n = [-st * -CI, ct * -CI, SI]; /* ring normal in screen space, tilted to viewer */
      S.rot = 0; S.ra = 0; S.gh = []; for (x = 0; x < W; x++) S.gh.push(MT.round(48 - 2.5 * MT.sin((x + 6) / 128 * PI) + (S.hz[(9 << 8) + x] - 0.5) * 3));
    }), i, x, y, q;
    S.rot += k.dt * 6; S.ra += k.dt * (24 + k.wf * 20); S.mo = (S.mo === undefined ? 0.1 : S.mo) + k.dt;
    skyRamp(k, [[0, T3(k, '#1f9db4', '#3b2a8c', '#141c5c', 0.2)], [0.5, T3(k, '#5cc6bc', '#a83c92', '#2b2b84', 0.3)], [1, T3(k, '#ffe0ac', '#ff9258', '#6a3a9c', 0.3)]], 0, 50, 13);
    stars(k, S.star, num3(k, 0.12, 0.4, 0.95));
    var L = light3(k, [-0.45, -0.5, 0.75], [-0.95, -0.12, 0.1], [-0.85, 0.3, -0.2]), ln = MT.sqrt(L[0] * L[0] + L[1] * L[1] + L[2] * L[2]); L = [L[0] / ln, L[1] / ln, L[2] / ln];
    var N = S.n, dn = L[0] * N[0] + L[1] * N[1] + L[2] * N[2];
    var rc = [T3(k, '#f2b070', '#d87a70', '#6a62b0'), T3(k, '#fff0cc', '#ffcf96', '#a8a4e6'), T3(k, '#f8c88c', '#f09a78', '#867cc8'), null], rl = rc.map(function (v) { return v && [scl(v, 0.55), scl(v, 0.84), mix(v, '#ffffff', 0.42)]; });
    var hz = S.hz, ro = MT.floor(S.ra);
    function ringPx(front) {
      for (i = 0; i < S.r.length; i++) {
        q = S.r[i]; if (q[8] === front || q[2] === 3) continue;
        var d = q[5] * L[0] + q[6] * L[1] + q[7] * L[2], sh = false;
        if (d < 0) { var a = q[5] - d * L[0], b = q[6] - d * L[1], e = q[7] - d * L[2]; sh = a * a + b * b + e * e < 1; }
        px(q[0], q[1], rl[q[2]][sh ? 0 : S.cp[((q[2] * 9 + 5) << 8) + ((q[4] + ro) & 255)] > 0.58 ? 2 : 1], q[3] * (sh ? 0.8 : 0.96));
      }
    }
    wxBack(k, { au: 36 });
    ringPx(0);
    drawGlobe(S.g, [T3(k, '#f0a050', '#f07a4a', '#e07a9a'), T3(k, '#ffd890', '#ffb878', '#f0a8b8'), T3(k, '#e87858', '#d84a6a', '#c05aa8'), T3(k, '#fff0c8', '#ffdca0', '#ffd0d0'), T3(k, '#d85a50', '#b83a6a', '#a04aa0')], T3(k, '#8a5a9c', '#5a2f86', '#2c2c92'), L, S.rot, function (nx, ny, nz, lx, ly, lz) {
      var t = -(nx * N[0] + ny * N[1] + nz * N[2]) / dn; if (t <= 0) return 1;
      var a = nx + t * lx, b = ny + t * ly, e = nz + t * lz, r = MT.sqrt(a * a + b * b + e * e) * R; return r > RI && r < RO && !(r > RI + 0.52 * 26 && r < RI + 0.62 * 26) ? 0.35 : 1;
    }, num3(k, 0.32, 0.26, 0.16));
    /* moons: orbit angle, radius, tilt and size; each drops a shadow on the clouds below while it passes in front */
    var CT = MT.cos(TL), SN = MT.sin(TL), mc = [T3(k, '#fff4e0', '#ffe0c0', '#dcd8ff'), T3(k, '#b48ac0', '#8a4890', '#4c48a0')];
    function moon(ph, rho, si, r, up, front) {
      var X = MT.cos(ph) * rho, Z = MT.sin(ph) * rho, Y = Z * si + up, z = Z * MT.sqrt(1 - si * si), mx = X * CT - Y * SN, my = X * SN + Y * CT; if ((z > 0) !== front) return;
      if (front) { var P = [mx / R, my / R, z / R], b = P[0] * L[0] + P[1] * L[1] + P[2] * L[2], cc = P[0] * P[0] + P[1] * P[1] + P[2] * P[2] - 1, D = b * b - cc; if (D > 0 && b > 0) { var s2 = b - MT.sqrt(D), hx = CX + (P[0] - L[0] * s2) * R, hy = CY + (P[1] - L[1] * s2) * R; aaDisc(hx, hy, r * 0.8, T3(k, '#7c3c78', '#40185c', '#1a164e'), 0.85 * S.sv); } }
      else if (mx * mx + my * my < (R - r) * (R - r)) return;
      aaDisc(CX + mx, CY + my, r, mc[1]); var lx2 = L[0] * r * 0.45, ly2 = L[1] * r * 0.45; aaDisc(CX + mx + lx2, CY + my + ly2, r * 0.72, mc[0]);
    }
    var m1a = -S.mo * 0.42 + 2.9, m2a = -S.mo * 0.27 + 1.6; moon(m1a, 36, 0.16, 3.6, -5, true); moon(m2a, 45, 0.3, 2.3, 3, true);
    ringPx(1);
    wxFront(k, { y: 27 });
    /* moon plain */
    var g = [GF(k, '#d8a0c0', '#c8689a', '#5a5cb4'), GF(k, '#b87cae', '#96488e', '#444a9c'), GF(k, '#9a64a0', '#743a82', '#363e88'), GF(k, '#845492', '#5c3076', '#2c3476')], hi = T3(k, '#ffd8d8', '#ffa88a', '#8c90e0');
    for (x = 0; x < W; x++) for (y = S.gh[x]; y < H; y++) { var d2 = y - S.gh[x]; px(x, y, d2 < 1 ? hi : g[d2 < 3 ? 0 : d2 < 7 ? 1 : d2 < 12 ? 2 : 3]); }
    [[24, 52, 9, 1.8], [104, 53, 13, 2.4], [78, 58, 15, 3], [12, 60, 14, 2.6], [120, 61, 9, 2]].forEach(function (r) { ell(r[0], r[1], r[2], r[3], hi, 0.75); ell(r[0] + 1, r[1] - 0.6, r[2] - 1.5, r[3] - 0.7, g[3]); ell(r[0] + 3, r[1], r[2] - 6, r[3] - 1.6, g[2]); });
    /* lander */
    var lx = 17, ly = 41, m1 = T3(k, '#fff4e0', '#ffd0a8', '#a8b0e8'), m2 = T3(k, '#c8b8d0', '#a06a98', '#6068b0');
    lamp(k, lx + 4, ly + 5, 13, 0.7);
    sprite(['...aa....', '..aaab...', '.aawwab..', '.aawwab..', '.aaaabb..', 'ggggggggg', '.l.gg..l.', 'l..gg...l', 'l.......l'], { a: m1, b: m2, w: win(k, '#2f9ab0'), g: T3(k, '#f0a040', '#e88048', '#a878b0'), l: m2 }, lx, ly);
    px(lx + 4 + shake(k), ly - 1, m2); px(lx + 4 + shake(k), ly - 2, m2); warn(k, lx + 3, ly - 3); warn(k, lx + 15, ly + 3, 2); if (S.w.li > 0.1) px(lx + 4, ly - 3, '#ff6a5a', S.w.li * (0.6 + 0.4 * MT.sin(k.t * 1.6)));
    rect(lx + 15, ly + 5, 2, 4, m1); hl(lx + 15, ly + 4, 2, '#ffb04a');
    wxTop(k, { g0: 48, g1: 62, hit: function (x, y) { return x > 16 && x < 27 && y > 40; } });
  }
});

/* ---------- 2 Nebula Drift ---------- */
W3.add({
  id: 'nebuladrift', name: 'Nebula Drift', softDim: true,
  how: 'Veils of glowing gas slide past each other around a hollow core of young blue stars while dark dust lanes cut across; the glow breathes and shifts from gold-teal to rose to violet, dust banks roll over it when cloudy, wind speeds the gas, storms hang aurora across it',
  ev: [
    { id: 'birth', mean: 900, dur: 16, ok: function (q) { return !q.storm; }, night: true, draw: function (e) { /* gas ring opens around a star that has just lit */
      var a = env(e.p, 0.35, 0.65), i, r = 2 + e.p * 9, X = 26, Y = 34; ehalo(X, Y, 13, '#ffd8f0', a * 0.8); ehalo(X, Y, MT.round(r) + 5, '#ff9ad0', a * (1 - e.p) * 0.7); edisc(X, Y, 1, '#ffffff', a);
      for (i = 2; i < 8; i++) { ep(X + i, Y, '#ffffff', a * (1 - i / 8)); ep(X - i, Y, '#ffffff', a * (1 - i / 8)); ep(X, Y + i, '#ffffff', a * (1 - i / 8)); ep(X, Y - i, '#ffffff', a * (1 - i / 8)); }
    } },
    { id: 'probe', mean: 1100, dur: 18, ok: function (q) { return !q.storm; }, night: true, draw: function (e) { shipAt(56 - e.p * 60, 24 + e.p * 22, true, env(e.p, 0.15, 0.85), 4); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), CX = 80, CY = 33, S = sw(c, k, 'nebula', function (S) {
      /* swirled noise: one tile read through two others; ridge() turns it into filaments */
      function warp(a, b, d, am, rg) { var m = new Float32Array(16384), x, y; for (y = 0; y < 64; y++) for (x = 0; x < 256; x++) { var i = y * 256 + x, u = (x + MT.round((b[i] - 0.5) * am) + 512) & 255, v = (y + MT.round((d[i] - 0.5) * am) + 128) & 63, n = a[v * 256 + u]; m[i] = rg ? MT.pow(1 - MT.abs(2 * n - 1), 1.7) : n; } return m; }
      var a = tile(141, 10, 3), b = tile(77, 9, 2), d = tile(205, 13, 3), e = tile(311, 16, 4), x, y, i;
      S.n1 = warp(a, b, d, 46, 0); S.n2 = warp(d, a, b, 44, 0); S.n3 = warp(e, b, a, 40, 1); S.star = mkStars(80, 64, 31); S.g1 = 0; S.g2 = 0; S.g3 = 0; S.br = 0;
      S.e = new Float32Array(W * H * 5);
      for (y = 0; y < H; y++) for (x = 0; x < W; x++) {
        i = y * W + x; var dx = (x - CX) / 1.3, dy = y - CY, X = (dx * 0.88 - dy * 0.47) * 0.86, Y = (dx * 0.47 + dy * 0.88) * 1.22, th = MT.atan2(Y, X), wob = (S.n1[(y << 8) + x + 60] - 0.5) * 24, r = MT.sqrt(X * X + Y * Y) + wob * clamp(MT.sqrt(X * X + Y * Y) / 9, 0.25, 1), op = 1 - 0.75 * MT.exp(-MT.pow(MT.atan2(MT.sin(th - 2.2), MT.cos(th - 2.2)) / 0.55, 2)) * clamp((r - 6) / 8, 0, 1); /* gas has blown out at lower left */
        function sh(m, w0, w1) { var q = (r - m) / (r < m ? w0 : w1); return MT.exp(-q * q); }
        S.e[i * 5] = sh(7, 9, 8);            /* teal inner lining */
        S.e[i * 5 + 1] = sh(15.5, 5, 8) * op;     /* coral / gold shell */
        S.e[i * 5 + 2] = sh(23, 8, 11) * (0.4 + 0.6 * op);      /* magenta body */
        S.e[i * 5 + 3] = sh(33, 11, 17);     /* violet outskirts */
        var ln = 0, L = [[-2.55, 0.35], [-0.62, -0.3], [1.35, 0.3]], j; /* three dust lanes, curling outward from the core */
        for (j = 0; j < 3; j++) { var da = th - L[j][0] - L[j][1] * MT.sin(r * 0.16) * 0.7 - (S.n2[(y << 8) + x + 20] - 0.5) * 0.9; da = MT.atan2(MT.sin(da), MT.cos(da)); var wd = MT.abs(da) * MT.max(4, r) / (1.6 + r * 0.075); ln = MT.max(ln, MT.exp(-wd * wd) * clamp((r - 5) / 6, 0, 1) * clamp((46 - r) / 14, 0, 1)); }
        S.e[i * 5 + 4] = ln;
      }
      var r2 = rng(8); S.cl = []; for (i = 0; i < 11; i++) { var q2 = [[0, 0, 1], [3, -2, 1], [-3, 1, 1], [1, 3, 0], [-1, -3, 0], [5, 1, 0], [-5, -2, 0], [7, -4, 0], [-4, 5, 0], [4, 5, 1], [-8, 3, 0]][i]; S.cl.push([CX + q2[0], CY + q2[1], q2[2], r2() * 6]); }
    }), x, y, i, j;
    S.g1 += k.dt * (1.3 + k.wf * 5); S.g2 += k.dt * (0.8 + k.wf * 3); S.g3 += k.dt * (2.1 + k.wf * 7); S.br += k.dt * 0.55;
    var br = 1 + 0.09 * MT.sin(S.br) + 0.3 * S.gl * S.w.st - 0.3 * S.w.cl - 0.12 * S.w.st, bt = C(T3(k, '#2456a4', '#2c1c6c', '#0e1244', 0.1)), bb = C(T3(k, '#3a4eae', '#4a1f74', '#1c1656', 0.1));
    var cT = C(T3(k, '#58ecd8', '#5cc8d8', '#38c4e4')), cG = C(T3(k, '#ffc47c', '#ff9a5c', '#ff7a88')), cM = C(T3(k, '#f45c9c', '#f0408c', '#d83ca8')), cV = C(T3(k, '#8468e0', '#8a3cc0', '#5a3cc8')), cD = C(T3(k, '#54348c', '#3a1656', '#170f3c'));
    var o1 = MT.floor(S.g1), o2 = MT.floor(S.g2), o3 = MT.floor(S.g3), E = S.e, n1 = S.n1, n2 = S.n2, n3 = S.n3, am = [0, 0, 0, 0];
    for (y = 0; y < H; y++) for (x = 0; x < W; x++) {
      i = y * W + x; j = i * 5; var A = n1[(y << 8) + ((x + o1) & 255)], B = n2[(((y + (o2 >> 1)) & 63) << 8) + ((x + 100 + 25600 - o2) & 255)], F = n3[(y << 8) + ((x + 40 + o3) & 255)], q = y / 63;
      am[0] = E[j] * (0.45 + 0.7 * B) * br; am[1] = E[j + 1] * clamp(A * 1.5 - 0.1 + F * 0.35, 0, 1.3) * br; am[2] = E[j + 2] * clamp(B * 1.5 - 0.22 + F * 0.4, 0, 1.3) * br; am[3] = E[j + 3] * clamp(A * 1.3 - 0.3 + F * 0.6, 0, 1.2) * br;
      var R = bt[0] + (bb[0] - bt[0]) * q, G = bt[1] + (bb[1] - bt[1]) * q, Bl = bt[2] + (bb[2] - bt[2]) * q, f, a1;
      /* screen-style layering from the outskirts in */
      a1 = MT.min(0.92, am[3]); R += (cV[0] - R) * a1; G += (cV[1] - G) * a1; Bl += (cV[2] - Bl) * a1;
      a1 = MT.min(0.95, am[2] * 1.1); R += (cM[0] - R) * a1; G += (cM[1] - G) * a1; Bl += (cM[2] - Bl) * a1;
      a1 = MT.min(0.96, am[1] * 1.15); R += (cG[0] - R) * a1; G += (cG[1] - G) * a1; Bl += (cG[2] - Bl) * a1;
      a1 = MT.min(0.9, am[0]); R += (cT[0] - R) * a1; G += (cT[1] - G) * a1; Bl += (cT[2] - Bl) * a1;
      f = clamp(am[1] + am[2] * 0.6 - 0.72, 0, 1) * 0.75; R += (255 - R) * f; G += (238 - G) * f; Bl += (214 - Bl) * f; /* hot ridges */
      f = clamp(E[j + 4] * 1.25 - 0.12 - (F - 0.4) * 0.3, 0, 0.88); R += (cD[0] - R) * f; G += (cD[1] - G) * f; Bl += (cD[2] - Bl) * f;
      i *= 3; if (x >= clip.x0 && x < clip.x1) { fb[i] = clamp(R, 0, 255); fb[i + 1] = clamp(G, 0, 255); fb[i + 2] = clamp(Bl, 0, 255); }
    }
    for (i = 0; i < S.star.length; i++) { var s = S.star[i], g = 1 - clamp(E[(s.y * W + s.x) * 5 + 2] * 1.3, 0, 1); px(s.x, s.y, s.c > 0.7 ? '#ffe0b8' : '#ffffff', S.sv * g * num3(k, 0.6, 0.75, 0.95) * s.b * (0.8 + 0.2 * MT.sin(k.t * 0.8 + s.p))); }
    glow(CX, CY, 19, '#e4f8ff', 0.85 * br * (1 - 0.5 * S.ov)); glow(CX + 1, CY, 8, '#ffffff', 0.6 * br * (1 - 0.6 * S.ov));
    S.cl.forEach(function (s) { var tw = (0.85 + 0.15 * MT.sin(k.t * 0.9 + s[3])) * (1 - S.w.cl - 0.7 * S.w.st); px(s[0], s[1], '#ffffff', tw); if (s[2]) { px(s[0] + 1, s[1], '#ffffff', tw); px(s[0], s[1] + 1, '#ffffff', tw); px(s[0] + 1, s[1] + 1, '#d8f0ff', tw); } });
    [[110, 44, 4, 0, '#ffe8c8'], [42, 24, 4, 1, '#d0e8ff'], [22, 46, 3, 3, '#ffd8e8'], [98, 14, 3, 4, '#d0f4ff'], [62, 57, 3, 2, '#ffffff'], [121, 24, 2, 5, '#ffe0c0']].forEach(function (s) {
      var b2 = (0.85 + 0.15 * MT.sin(k.t * 0.7 + s[3] * 1.3)) * (1 - S.w.cl - S.w.st - 0.5 * S.w.sn); if (b2 < 0.03) return; glow(s[0], s[1], s[2] * 2, s[4], 0.75 * b2); for (j = 1; j <= s[2]; j++) { var al = b2 * (1 - j / (s[2] + 1.5)); px(s[0] + j, s[1], '#ffffff', al); px(s[0] - j, s[1], '#ffffff', al); px(s[0], s[1] + j, '#ffffff', al); px(s[0], s[1] - j, '#ffffff', al); }
      px(s[0], s[1], '#ffffff', b2);
    });
    var w = S.w; bank(k, 0, -12, 1, w.cl + 0.3 * w.st + 0.5 * w.sn); bank(k, 1, 38, 1.7, w.cl + 0.4 * w.st + 0.5 * w.sn); bank(k, 2, 49, 2.6, w.cl + 0.9 * w.st + 0.4 * w.sn); cloudGlow(k, 48); aurora(k, 36, 7);
    wxTop(k, { d0: 8 });
  }
});

/* ---------- 3 Mars Outpost ---------- */
W3.add({
  id: 'marsoutpost', name: 'Mars Outpost',
  how: 'A rover drives its route along the dunes, stopping to sample and leaving tracks and a dust plume, past garden domes and wandering dust devils; dusk brings the blue sunset, cloudy is a tan dust haze, storm a wall of driven dust, lights fill the domes',
  ev: [
    { id: 'devil', mean: 700, dur: 20, noNight: true, ok: function (q) { return q.clear; }, draw: function (e, q) { var a = env(e.p, 0.15, 0.8) * 0.75, x0 = 6 + e.p * 46, j; for (j = 0; j < 20; j++) { var w = 1 + MT.floor(j / 5), x = x0 + MT.sin(e.tt * 1.6 + j * 0.35) * (1 + j * 0.1); er(x - w, 40 - j, w * 2, 1, q.dusk ? '#ffb090' : '#fff0d0', a * (1 - j / 26)); } } },
    { id: 'supply', mean: 1200, dur: 16, ok: function (q) { return !q.storm; }, night: true, draw: function (e, q) { var y = 8 + smooth01(e.p, 0, 0.75) * 27, a = env(e.p, 0.1, 0.85), x = 50, j; er(x - 1, y, 4, 4, '#fff4e0', a); er(x - 2, y + 4, 6, 1, '#ff7a4a', a); if (e.p < 0.75) for (j = 0; j < 7; j++) er(x + (j > 3 ? 0.5 : 0), y + 5 + j, j > 3 ? 1 : 2, 1, j < 3 ? '#fff6c0' : '#ff9a4a', a * (1 - j / 8)); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), S = sw(c, k, 'mars', function (S) {
      S.star = mkStars(40, 36, 9); S.h = [[], [], [], []]; S.rx = 30; S.dst = []; var x;
      for (x = -20; x < 150; x++) { S.h[0].push(36 + 3 * MT.sin(x / 15 + 1) + 2 * MT.sin(x / 6.3)); S.h[1].push(43 - 3.5 * MT.sin(x / 26 + 0.4)); S.h[2].push(50 + 3 * MT.sin(x / 21 + 3.6)); S.h[3].push(58 + 3 * MT.sin(x / 24 + 1.2)); }
      S.d = []; for (var y = 0; y < 44; y++) for (x = 0; x < W; x++) S.d.push(MT.sqrt((x - 34) * (x - 34) + (y - 31) * (y - 31) * 1.3));
    }, WXM), x, y, i, hz = S.hz;
    /* sky: butterscotch by day, blue-haloed sun at dusk */
    var top = T3(k, '#f0a878', '#8a4c86', '#1c1e64', 0.2), bot = T3(k, '#ffe2b0', '#e07a70', '#64408e', 0.3), rows = [], bl = T3(k, '#fff2cc', '#46b4f0', '#64408e'), ba = S.sv * num3(k, 0.5, 0.95, 0), lut = [];
    for (y = 0; y < 11; y++) rows.push(mixLab(top, bot, y / 10));
    for (y = 0; y < 11; y++) { lut[y] = []; for (i = 0; i < 8; i++) lut[y].push(mix(rows[y], bl, ba * (1 - i / 8))); }
    for (y = 0; y < 44; y++) for (x = 0; x < W; x++) { i = MT.floor(S.d[y * W + x] / 6.5); px(x, y, i > 7 ? rows[y >> 2] : lut[y >> 2][i]); }
    stars(k, S.star, num3(k, 0, 0.15, 0.95));
    var sa = S.sv * clamp((k.el + 0.15) / 0.2, 0, 1), sy = num3(k, 23, 31, 46); if (sa > 0) { glow(34, sy, 10, '#ffffff', 0.7 * sa); aaDisc(34, sy, num3(k, 5, 3.4, 3.4), T3(k, '#fffdf0', '#f0fbff', '#f0fbff'), sa); }
    var mc = T3(k, '#c87868', '#d8a0b0', '#ffe8d0'), md = T3(k, '#b06060', '#7a4a88', '#8078b8'); /* moons */
    S.ph = (S.ph || 0) + k.dt; if (S.sv > 0.02) { var m1 = MT.round((82 + S.ph * 0.9) % 170 - 20), m0 = m1 < -10 ? 200 : m1, m2 = MT.round(148 - (75 + S.ph * 0.4) % 168); ell(m0, 13, 5, 4, md, S.sv); ell(m0 - 1, 12.4, 3.6, 3, mc, S.sv); px(m0, 12, md, S.sv); px(m0 + 1, 13, md, S.sv); aaDisc(m2, 24, 1.6, mc, S.sv); }
    wxBack(k, { noAu: 1, y: 2 });
    var dn = [[T3(k, '#eaa088', '#b05c84', '#54468e'), T3(k, '#dc9080', '#9a4c7c', '#483e86')], [GF(k, '#ffa070', '#e8685c', '#6a4896'), GF(k, '#e07858', '#b0446a', '#4c3a86')], [GF(k, '#f58058', '#d0485c', '#5e3c8c'), GF(k, '#c85a4c', '#8c305e', '#40307a')], [GF(k, '#e06a4c', '#a8365c', '#4c3480'), GF(k, '#b04a4c', '#702a5a', '#342a6c')]], hi = T3(k, '#ffe0a8', '#ffa070', '#a878c0');
    function dune(n) { var h = S.h[n]; for (x = 0; x < W; x++) { var y0 = MT.round(h[x + 20]), sl = h[x + 21] - h[x + 19], e = clamp(6 + sl * 16, 1, 18); for (y = y0; y < (n === 3 ? H : y0 + 20); y++) px(x, y, y === y0 && sl < 0.12 && n ? hi : (y - y0 < e ? dn[n][0] : dn[n][1])); } }
    dune(0);
    /* a dust devil always wanders the far plain */
    S.dv = (S.dv || 40) + k.dt * (1.6 + k.wf * 4); var vx = S.dv % 175 - 20, da0 = 0.75 * S.sv; if (da0 > 0.03) for (i = 0; i < 22; i++) { var vw = 1 + MT.floor(i / 5); hl(MT.round(vx + MT.sin(k.t * 2.2 - i * 0.4) * (0.8 + i * 0.09) + i * 0.25), 40 - i, vw * 2, T3(k, '#fff0d0', '#ffb898', '#9a80c8'), da0 * (1 - i / 26)); }
    dune(1); bank(k, 1, 20, 2.2, S.w.st * 0.92 + S.w.cl * 0.75);
    /* domes */
    var gl = T3(k, '#bff0e4', '#c890b8', '#5a6ab8'), gs = T3(k, '#6cc8c4', '#8a5aa0', '#40509c'), wh = T3(k, '#fff6e6', '#ffc8a8', '#a0a0dc'), ws = T3(k, '#d8b8b0', '#a86a90', '#6464a8'), li = S.w.li;
    lamp(k, 88, 38, 24, 0.75);
    function dome(cx, by, r) {
      for (var j = 0; j <= r; j++) { var w = MT.round(MT.sqrt(r * r - j * j + r * 0.7)); for (i = -w; i <= w; i++) { var col = i > w * 0.45 ? gs : gl; if (li > 0.02) col = mix(col, j < r * 0.5 ? '#ffd878' : '#ffb868', li * 0.85); if (j < r * 0.36 + 1.6 * MT.sin((cx + i) * 1.1)) col = mix(T3(k, '#3aa878', '#3a8a80', '#2a7a80'), '#6ad070', li * 0.5); px(cx + i, by - j, col); } px(cx - w, by - j, wh); px(cx + w, by - j, ws); }
      for (j = 0; j <= r; j++) { var u = MT.round(MT.sqrt(1 - j * j / (r * r)) * r * 0.42); px(cx - u, by - j, wh, 0.75); px(cx + u, by - j, wh, 0.6); }
      hl(cx - 2, by - r - 1, 5, wh); rect(cx - r - 1, by + 1, r * 2 + 3, 2, wh); rect(cx + 2, by + 1, r, 2, ws);
    }
    rect(94, 42, 14, 4, wh); hl(94, 45, 14, ws); dome(113, 44, 7); dome(84, 44, 12);
    rect(62, 40, 7, 7, wh); rect(67, 40, 2, 7, ws); rect(63, 42, 3, 2, win(k, gs)); vl(65, 31, 9, ws); vl(66, 31, 9, ws); hl(63 + shake(k), 31, 6, wh); if (li > 0.1) { glow(65, 30, 5, '#ff5a4a', li * (0.5 + 0.3 * MT.sin(k.t * 1.5))); px(65, 30, '#ff8a6a', li); }
    dune(2);
    /* rover route: drives, stops to drill a sample, drives on, turns round beyond the frame */
    var R = S.rv || (S.rv = { x: 14, d: 1, w: 0, nx: 46, t: 0 }), v0 = 7 * (1 - 0.65 * S.w.st);
    if (R.w > 0) { R.w -= k.dt; } else { R.x += R.d * v0 * k.dt; if ((R.nx - R.x) * R.d < 0) { R.w = 5; R.nx = R.nx === 46 ? (R.d > 0 ? 98 : -99) : R.nx === 98 ? (R.d > 0 ? 999 : 46) : R.d > 0 ? 999 : -99; } if (R.x > 146) { R.d = -1; R.nx = 98; } if (R.x < -34) { R.d = 1; R.nx = 46; } }
    if (!S.tk) S.tk = new Float32Array(W); var run = R.w <= 0, fl = R.d < 0, rx = MT.round(R.x), H2 = S.h[2], tl = fl ? rx + 13 : rx + 1; if (run && tl >= 0 && tl < W) { S.tk[tl] = 1; if (tl > 0) S.tk[tl - 1] = MT.max(S.tk[tl - 1], 0.98); }
    var tc = T3(k, '#7a4a78', '#4a2a68', '#2a2a68'), tr = T3(k, '#a8484c', '#74285c', '#30286c'); for (x = 0; x < W; x++) if (S.tk[x] > 0.03) { S.tk[x] -= k.dt * (0.035 + S.w.st * 0.3); y = MT.round(H2[x + 20]); if (x % 3) { px(x, y + 1, tr, S.tk[x]); px(x, y + 3, tr, S.tk[x]); } }
    var ry = MT.round(H2[clamp(rx + 27, 0, 169)]) - 8, bob = run ? MT.floor(R.x / 2) & 1 : 0, lx = fl ? rx - 1 : rx + 15;
    if (li > 0.05) for (i = 0; i < 16; i++) vl(fl ? lx - i : lx + i, ry + 5 - MT.floor(i / 6), 1 + MT.floor(i / 3), '#ffe6a0', li * 0.55 * (1 - i / 16));
    if (run) for (i = 0; i < 12; i++) { var pr = (S.ph * 0.7 + i / 12) % 1, pw = 1.2 + pr * 4; aaDisc((fl ? rx + 14 : rx) - R.d * pr * 24, ry + 7 - pr * 6 - (i % 3), pw, hi, 0.55 * (1 - pr)); }
    else { var dr = MT.sin(clamp(R.w / 5, 0, 1) * PI), ax = fl ? rx - 1 : rx + 14; vl(ax, ry + 3, 2 + MT.round(dr * 4), wh); glow(ax, ry + 8, 4, '#fff0b0', dr * (0.6 + 0.3 * MT.sin(k.t * 5))); }
    sprite(['....m.........', '...mmm..aaaaa.', '....m..aawwwaa', '....m..aawwwaa', 'aaaaaaaaaaaaaa', 'arrrraaaaaaaaa', '.d...d....d...'], { m: ws, a: wh, w: win(k, '#2f8aa8'), r: '#ff8a3a', d: ws }, rx, ry, fl);
    [0, 5, 10].forEach(function (u) { rect(rx + u, ry + 6, 4, 3, tc); rect(rx + u + 1, ry + (bob ? 6 : 7), 2, 1, ws); }); warn(k, rx + 6, ry - 2, 1);
    warn(k, 64, 28); warn(k, 83, 30, 2);
    dune(3);
    var da = 0.3 + k.wf * 0.4, dc = T3(k, '#ffe0b8', '#ff9c84', '#8a68b8'), of = MT.floor(S.dr * 3); /* saltating dust veil */
    for (y = 36; y < 56; y++) for (x = 0; x < W; x++) { var q = hz[((y * 3 & 63) << 8) + ((x + 256000 - of) & 255)]; if (q > 0.6) px(x, y, dc, da * (q > 0.72 ? 1 : 0.55)); }
    if (k.haze > 0.12 || S.w.st > 0.03) wxHz(k, clamp((k.haze - 0.1) * 0.7 + S.w.st * 0.36, 0, 0.75), T3(k, '#e09060', '#b85850', '#6a3c68'));
    wxTop(k, { g0: 47, g1: 62, d0: 14, dust: T3(k, '#ffd8a0', '#ff9a70', '#b078a0'), hit: function (x, y) { return MT.pow(x - 84, 2) + MT.pow(y - 44, 2) < 140; } });
  }
});

/* ---------- 4 Moon Base ---------- */
/* Six pictures of one base. Each colour: [clear, convoy, meteor shower, ice day, solar storm, solar wind] x [day, dusk, night] */
if (W3.strip === undefined) W3.strip = false; /* true hides meteors, crystals and aurora, to test that the scene alone tells the weather */
var MBC = {
  s0: [['#2c4aa8', '#000000', '#0c1036'], ['#5c80b4', '#241c40', '#111b3b'], ['#3450a8', '#0a0a26', '#090b26'], ['#3c80c8', '#0c1840', '#13254c'], ['#483078', '#140810', '#100720'], ['#2a7cd0', '#1c1210', '#0e1640']],
  s1: [['#3f86c8', '#000000', '#1a1d54'], ['#88b0d0', '#4c3e64', '#203159'], ['#4a78c4', '#16164a', '#111640'], ['#74b0e0', '#1c3c84', '#203b60'], ['#643078', '#341020', '#1d0b26'], ['#58bce4', '#54301c', '#1b345e']],
  s2: [['#7cd0d8', '#000000', '#2d3c72'], ['#c8dce0', '#e8cc90', '#394f72'], ['#7cc0d8', '#38347c', '#1d2c60'], ['#c4e0f0', '#5c94d0', '#426380'], ['#98406c', '#7c2028', '#361127'], ['#fff0b0', '#d48430', '#7c6345']],
  h0: [['#c8c0e8', '#8a7458', '#334078'], ['#a0a8c8', '#4c4c56', '#273256'], ['#8c9cd8', '#5c5890', '#2a3870'], ['#e4f0fa', '#88b0e0', '#567597'], ['#8c4c80', '#7c3034', '#331332'], ['#f0c890', '#b06a34', '#4b5480']],
  h1: [['#a098d0', '#221e2a', '#27326b'], ['#848cb4', '#24262e', '#1e284b'], ['#6c78bc', '#28264e', '#1e2a5c'], ['#b0cce8', '#3c5c98', '#3a5983'], ['#6c3c74', '#34141c', '#240e2a'], ['#d4a08c', '#4a2a1c', '#353a6a']],
  g0: [['#fdf4e4', '#fff0c8', '#566a9a'], ['#bcc0d4', '#d0c094', '#404e72'], ['#c8d4f4', '#a49ccc', '#4b629a'], ['#ffffff', '#ecf6ff', '#869cb0'], ['#b86c7c', '#8c3838', '#511e2f'], ['#ffeabc', '#ffd080', '#757597']],
  g1: [['#ece0e0', '#dcb888', '#48598e'], ['#a8acc8', '#84828a', '#364467'], ['#a8b8e8', '#7c78b0', '#3a4e89'], ['#dcecfa', '#bcd8f4', '#6a86a5'], ['#a05474', '#6c2830', '#40162c'], ['#f6c88c', '#dc9450', '#5c5f8c']],
  g2: [['#d4c8dc', '#b0906a', '#3a4880'], ['#9498bc', '#5c5e6a', '#2e3a5c'], ['#8c9cd8', '#5a568c', '#2c3d75'], ['#c0daf4', '#88acdc', '#54729a'], ['#884870', '#481c2c', '#32102a'], ['#e4a878', '#9c6434', '#484b7d']],
  g3: [['#b8acd0', '#8c7058', '#2e3a72'], ['#8488b0', '#5c5c68', '#25314f'], ['#7480c4', '#403e6c', '#212f62'], ['#a8c8ec', '#5c7cb8', '#405f8c'], ['#6c3c68', '#34141e', '#240b21'], ['#cc9070', '#7c4c30', '#383a6d']],
  sh: [['#9a90c0', '#181622', '#1d2550'], ['#6c70a0', '#1c1e28', '#161c34'], ['#6068b0', '#1a1836', '#131c42'], ['#a0c0e8', '#2c4478', '#294265'], ['#5c3464', '#200c14', '#160618'], ['#c08c94', '#24140f', '#212148']],
  wh: [['#ffffff', '#fff6dc', '#a5b2db'], ['#e0e4f4', '#e4dfd2', '#909ec4'], ['#ecfcff', '#d8d8f4', '#9abddb'], ['#ffffff', '#ffffff', '#b9cadb'], ['#f4b0a8', '#ecac98', '#ac4f59'], ['#ffffff', '#ffe8bc', '#cec4bd']],
  md: [['#d0d4ec', '#a49c9c', '#6774af'], ['#a4acd0', '#8c909c', '#526393'], ['#acccec', '#8c8cc0', '#597fb2'], ['#cce0f4', '#b4ccec', '#7497c0'], ['#b8707c', '#985058', '#6a2944'], ['#f4dcc0', '#b08c68', '#8986ac']],
  dk: [['#a4a8d0', '#4a4450', '#414f93'], ['#7880b0', '#484c5a', '#384676'], ['#7c98cc', '#4c4c80', '#3a5693'], ['#9cbce4', '#6484bc', '#4f74a8'], ['#805070', '#502430', '#3d1837'], ['#cca8a8', '#5c4434', '#56528d']],
  pc: [['#8088c4', '#3c3848', '#333f86'], ['#6470a8', '#363a4a', '#293768'], ['#5c78c0', '#343464', '#253774'], ['#b4cce8', '#5478b4', '#4f74a8'], ['#805070', '#401c2c', '#3d1837'], ['#5c98c0', '#4c3a3c', '#33447f']]
};
/* six more pages: partly, fog, downpour, hail, sleet, lightning; day and night by hand, dusk is a warm middle */
(function () {
  var K = 's0 s1 s2 h0 h1 g0 g1 g2 g3 sh wh md dk pc'.split(' '), L = [
    '2a62d0 5aa8f0 d8f4ff d8ccf4 a8a0e0 ffffff fff4e4 f0e0e4 d8ccec 7c80d0 ffffff dce4fc a8b4e8 6c88e0', '1c2c80 3458b0 88a8e8 6c80d0 4c5cb4 b8c8ff 94a8f0 7488dc 5c6cc4 3c48a0 e8f0ff a0acec 6070c0 4858b0',
    '8c9cd0 b8bce4 ece4f0 ccccec b8b8e0 f0ecf8 e4e0f0 d4d0e8 c0bce0 a09ccc ffffff d4d4ee a8a8d8 9c9cd4', '1c3054 2c4c74 4c7898 3c6488 345878 6c98b0 5c88a4 4c7494 3c6080 2c4868 b8d8e0 7498b4 4c6c90 3c5c80',
    '1c5c7c 2c8c98 a0dcc0 8cc0b4 5c98a0 f0d8c0 dcb8b0 c09cac a484a4 78648c fffaf0 d8ccd0 a498b4 5c88a0', '0c2844 184c64 3c8888 3c7480 2c5870 9890b0 807ca4 686894 545484 3c3c68 e0e4ec 98a0bc 606c94 38587c',
    '3c58b8 64a8dc d0fce8 b0e0dc 84b8cc ecfce8 d0ecdc b4d4d4 98b8cc 7890bc ffffff d4e4f0 a0b4d8 7c90c8', '1c2868 2c5894 5cb0b4 5c98a8 447c98 a4dccc 84bcc0 689cb0 54809c 385c88 ecfcff a0c0d8 6080b0 44609c',
    '54648c 7c90ac b8c0c8 94a0b4 748098 c8c4c8 b0a4ac 9c8894 887484 64587c e8f0f8 b8c4d8 8890b4 6c7498', '202c50 34486c 587088 4c6080 3c4c70 7c849c 6c6c88 5c5878 4c486c 342f54 ccdcf0 8090b0 54608c 40486c',
    '3c2c84 8058c4 f0b8f4 b890e4 9c78d4 e4d0ff d4bcf8 c4acf0 b49ce4 8c74c8 e0d4ff a898e0 8070b8 7464b4', '100c30 2c2068 8450b4 3c2c70 2c2058 6c58a8 5c4a98 4c3c84 403274 281c50 a890e0 6c5ca8 44387c 342c64'];
  var E = [ /* evenings of the six, by hand */
    '06102e 0c1f4c 1c3c74 9c7c58 2c2a3c ffe2a4 e4b478 a87c5c 64505c 1a1828 fff2d4 a8a4b0 4c4c64 3c4464',
    '3c3440 806c68 eccca0 c8ac94 94827c fff2d4 ecd4b4 c4aa98 9c8880 544a54 fff6e4 ccb8ac 8c7c80 8c7c80',
    '041418 0a3034 1c5c50 4c7470 1c3c3c a4bcac 749490 50706e 34504e 102424 e4f0e4 8cacaa 486462 2c4c50',
    '1a2618 3a4828 d4d898 7c8464 2c3838 f8f8d0 c8cca4 8c9478 6c7468 1c2426 fffff0 b0b8a8 5c6664 444c50',
    '16191e 303a40 78868a 70787a 343a40 b8bab4 8c908e 64686c 484c54 202428 ecf0f0 a4acb0 5c646c 40484e',
    '080410 241044 8848b0 684c90 241840 bc9ce8 8c6cbc 5c4888 382a5c 140c24 c0a8dc 7c68a0 44346c 342854'], NF = function (q) { return q === 'sh' ? 0.55 : /^s/.test(q) ? 0.62 : /^[gh]/.test(q) ? 0.7 : 0.86; };
  for (var p = 0; p < 6; p++) { var d = L[p * 2].split(' '), n = L[p * 2 + 1].split(' '), e = E[p].split(' '); K.forEach(function (q, i) { MBC[q].push(['#' + d[i], '#' + e[i], scl('#' + n[i], p === 5 && /^[gh]/.test(q) ? 0.92 : NF(q))]); }); }
})();
var MBP = { clear: -1, cloudy: 0, rain: 1, snow: 2, storm: 3, windy: 4, partly: 5, fog: 6, downpour: 7, hail: 8, sleet: 9, lightning: 10 };
/* evening light per state index + 1: how much of the low sun is still there, colour of the lit edges at dusk, share of true black in the sky */
var MSW = [1, 0.55, 0, 0.6, 0, 1, 1, 0.7, 0, 0.95, 0.4, 0], /* floor of the sky at dusk */ MWF = [0, 0.12, 0.12, 0.2, 0.12, 0.18, 0.1, 0.5, 0.12, 0.12, 0.18, 0.12], MRC = ['#fff4cc', '#ffe0a0', '#a8a0ff', '#d8ecff', '#ff7a5c', '#ffd488', '#ffe4a4', '#fff0cc', '#90e8d0', '#fcffc4', '#dce8ec', '#c8a0ff'], glow0 = glow, MHK = { cast: null, lamp: null };
/* WC: nothing of a figure is drawn from this row down (climbing through the hatch) */
var WC = 99;
/* where everybody works in each scene, by state index: x, y feet; l = what they bring along; o = the job starts out of sight (L, R edge, A anywhere) */
var MR = [
  [{ x: 88, y: 62 }, { x: 107, y: 62, l: 'board' }, { x: 59, y: 60 }, { x: 121, y: 57 }, { x: 67, y: 61 }],
  [],
  [{ x: 71, y: 46 }, { o: 'R' }, { x: 54, y: 55 }, { o: 'R' }],
  [],
  [{ x: 50, y: 46 }, { x: 34, y: 56 }, { x: 60, y: 61 }, { x: 120, y: 59 }],
  [null, { x: 113, y: 61, l: 'chair' }, { o: 'L' }],
  [{ o: 'A' }, { o: 'A' }, { o: 'A' }, { o: 'A' }],
  [null, { x: 60 + 26 * hsh(33 + 11), y: 62, l: 'tray' }, { x: 6 + 20 * hsh(36 + 22), y: 60 }, { x: 22 + 24 * hsh(30), y: 50 }],
  [{ x: 17, y: 54 }, { x: 70, y: 60, l: 'lid' }, { x: 63, y: 60 }, { x: 112, y: 58 }, { x: 56, y: 60 }],
  [{ o: 'L' }, { x: 103, y: 62, l: 'shovel' }, { x: 103, y: 47 }, { o: 'A' }],
  []
],
/* the same base at dusk and at night: who is out then, doing what (k: job number of its own, p: pose); scenes not listed keep the day's crew */
MRD = {
  '-1': [null, { x: 67, y: 61, k: 100, p: 'sit' }, { x: 57, y: 61, k: 100, p: 'sit' }, null, { x: 77, y: 62, k: 100, p: 'look' }],
  1: [null, { x: 12, y: 52, k: 101, p: 'sky' }, { x: 19, y: 52, k: 101, p: 'sky' }],
  5: [null, { x: 113, y: 61, k: 105, p: 'sit' }, { x: 105, y: 61, k: 105, p: 'wave' }]
}, MRN = {
  '-1': [null, null, null, { x: 68, y: 61, k: 200, p: 'patrol', r: 12 }, { x: 116, y: 60, k: 200, p: 'watch' }],
  0: [{ x: 88, y: 62 }, null, null, { x: 121, y: 57 }], 1: [null, null, null, null, { x: 15, y: 52, k: 201, p: 'sky' }], 2: [null, { o: 'R' }], 4: [null, { x: 34, y: 56 }, null, { x: 120, y: 59 }],
  5: [null, null, null, { x: 74, y: 61, k: 205, p: 'patrol', r: 18 }], 6: [{ o: 'A' }, null, null, { o: 'A' }], 7: [null, null, null, { x: 22 + 24 * hsh(30), y: 50 }],
  8: [{ x: 17, y: 54 }, null, null, { x: 112, y: 58 }], 9: [null, { x: 103, y: 62, l: 'shovel' }, null, { o: 'A' }]
}, MWAY = { board: 'H', shovel: 'H', block: 'H', lid: 'R', chair: 'R', tray: 'R' };
/* the crew as individuals, feet at y: 0 Tall with a whip antenna, 1 Stout, 2 Kid with a big helmet, 3 Robot on treads, 4 Slim with a backpack.
   pose: '' | up (both arms) | out | hold (arms forward) | sit; w = walk phase; f = facing left; mid = facing us, half-way through a turn */
function who(P, n, x, y, pose, w, f, a, sil, lean, mid) {
  x = MT.round(x); y = MT.round(y); a = a === undefined ? 1 : a; var D = f ? -1 : 1, H2 = [5, 3, 2, 3, 4][n], BD = [2, 4, 2, 3, 3][n], WD2 = [3, 6, 3, 5, 3][n], c1 = sil || ['#2ca8b8', '#ff8a3c', '#f0608c', '#f4c43c', '#7c5cd0'][n], c2 = sil || P.wh, vz = sil || ['#ffb43c', '#5a4c9c', '#48c8e8', '#3c3c80', '#ffd86c'][n], hw = [5, 5, 5, 5, 4][n], hh = [4, 3, 4, 3, 4][n], lg = pose === 'sit' ? 0 : n === 3 ? 2 : H2 - 1, st = w === undefined ? 0 : MT.sin(w), top = y - lg - BD - hh + 1;
  if (!sil && a > 0.5 && WC > 63) { if (MHK.cast) MHK.cast(x - 2, 4, y + 1, [12, 8, 7, 9, 9][n]); if (MHK.lamp) MHK.lamp(x + D * 6, y - 1); if (MHK.soft) MHK.soft(x, y); }
  function R(dx, yy, ww, h, c) { if (lean) dx += D * MT.round(lean * (y - yy - h / 2)); h = MT.min(h, WC - yy); if (h > 0) rect(f ? x - dx - ww + 1 : x + dx, yy, ww, h, c, a); }
  var L0 = -MT.floor(WD2 / 2), by2 = y - lg - BD + 1;
  if (pose === 'sit') R(L0 + WD2, y - 1, 3, 2, c2); else if (n === 3) { R(-3, y - 1, 7, 2, sil || '#5a5490'); if (!sil) { R(-2 + (MT.floor((w || 0) * 0.8) & 1), y, 1, 1, c1); R(1 + (MT.floor((w || 0) * 0.8) & 1), y, 1, 1, c1); } } else { var lc2 = n === 0 || n === 2 ? c1 : c2; R(L0 + (st > 0.3 ? -1 : 0), y - lg + 1, n === 1 ? 2 : 1, lg - (st < -0.5 ? 1 : 0), lc2); R(L0 + WD2 - (n === 1 ? 2 : 1) + (st > 0.3 ? 1 : 0), y - lg + 1, n === 1 ? 2 : 1, lg - (st > 0.5 ? 1 : 0), lc2); }
  R(L0, by2, WD2, BD, c1); if (n === 1 && !sil) R(L0, by2 + 2, WD2, 1, '#ffd89c'); if (n === 4) R(L0 - 2, by2 - 1, 2, 4, sil || '#ff7a5c'); 
  var hx2 = -MT.floor(hw / 2);
  if (n === 3) { R(hx2, top, hw, hh, c2); R(hx2 + (mid ? 1 : 2), top + 1, mid ? 3 : 2, 1, vz); R(0, top - 2, 1, 2, c1); } else { R(hx2 + 1, top, hw - 2, 1, c2); R(hx2, top + 1, hw, hh - 1, c2); R(hx2 + (n === 4 || mid ? 1 : 2), top + 1, hw - (mid ? 2 : n === 4 ? 1 : 2), hh - 2, vz); if (n === 0) R(hx2, top - 3, 1, 4, c1); if (n === 2) R(0, top - 1, 1, 1, c1); }
  var ac = sil || (n === 3 ? '#a8a4d4' : c1), aL = L0 - 1, aR = L0 + WD2, q = pose || '';
  if (q === 'up') { R(aL, by2 - 3, 1, 4, ac); R(aR, by2 - 3, 1, 4, ac); if (n !== 4 && hw > WD2) { R(hx2 - 1, by2 - 4, 1, 3, ac); R(hx2 + hw, by2 - 4, 1, 3, ac); } } else if (q === 'out') { R(aL - 2, by2 + (st > 0 ? -1 : 0), 3, 1, ac); R(aR, by2 + (st > 0 ? 0 : -1), 3, 1, ac); } else if (q === 'hold') R(aR, by2, 3, 1, ac); else if (q !== 'sit') { R(aL, by2, 1, 2, ac); R(aR, by2, 1, 2, ac); }
  if (!sil && WC > 63 && MHK.lamp) { px(x + D * (n === 3 ? 0 : 2), n === 3 ? top - 2 : top + 1, '#fffbe0', a); }
  return top;
}
/* crew: 5 x 8, seen from behind or in front; lift raises one arm */
function crew(P, x, y, back, lift, a, col) {
  var B = col || P.wh, R = col && back ? col : P.wh;
  x = MT.round(x); y = MT.round(y); a = a === undefined ? 1 : a;
  rect(x + 1, y, 3, 1, R, a); rect(x, y + 1, 5, 2, R, a); if (!back) rect(x + 1, y + 1, 3, 2, '#ffb43c', a);
  rect(x + 1, y + 3, 3, 3, col ? B : back ? P.md : B, a); vl(x, y + 3, lift ? 1 : 3, B, a); if (lift) { px(x + 5, y + 2, B, a); px(x + 5, y + 1, B, a); px(x + 4, y + 3, B, a); } else vl(x + 4, y + 3, 3, B, a);
  if (!col) hl(x + 1, y + 5, 3, '#ff7a4a', a); vl(x + 1, y + 6, 2, col ? B : P.md, a); vl(x + 3, y + 6, 2, col ? B : P.md, a);
}
/* crater drawn row by row, so that small ones keep clean ends */
function crat(P, x, y, rx, ry, a) {
  function w(j) { return MT.abs(j) > ry ? 0 : MT.round(rx * MT.sqrt(1 - j * j / ((ry + 0.8) * (ry + 0.8)))); }
  for (var j = -ry; j <= ry; j++) { hl(x - w(j), y + j, w(j) * 2 + 1, P.g0, a); var v = MT.min(w(j), w(j + 1) + 1) - 1; if (j < ry) hl(x - v, y + j, v * 2 + 1, P.sh, a); }
}
W3.add({
  id: 'moonbase', name: 'Moon Base',
  how: 'Clear: a lander comes and goes while a buggy fetches its cargo. Windy: a heavy cargo lander comes down and its engines blast dust, foil and an empty crate across the plain. Cloudy: a convoy of big freighters goes slowly overhead in rows like an overcast, the plain lies in even shade, and the crew guides, counts and waves. The Earth is a small marble low over the hills, the same in every scene. Rain is a meteor shower bursting on an energy dome. Snow is ice geyser day with a helmeted snowman. Storm is a solar storm: red alert above, crew snug in a cutaway shelter below. Partly: a station and a freighter pass overhead and their shadows slide over the solar panels. Fog: a sea of moondust, lit by windows, pad lights and helmet lamps, while a huge crawler looms past. Downpour: supply pods rain down and the crew runs to catch them. Hail: pebbles ping off helmets and domes while the crew shelters under a cargo lid. Sleet: ice mining, a dumper tips dirty ice and the crew melts it for water. Lightning: silent static between far peaks, watched from the ridge',
  ev: [
    { id: 'launch', mean: 900, dur: 16, ok: function (q) { return q.clear; }, night: true, draw: function (e) { /* climbs from behind the far ridge (y 30) and out of the picture */
      var u = clamp((e.p - 0.12) / 0.8, 0, 1), y = MT.round(32 - u * u * 62), i; function p(x, yy, w, h, c, al) { h = MT.min(h, 30 - yy); if (h > 0) er(x, yy, w, h, c, al); }
      ehalo(99, 30, 11, '#ffc070', 0.7 * smooth01(e.p, 0, 0.12) * (1 - smooth01(u, 0.35, 0.8))); if (e.p < 0.12) return;
      p(98, y - 2, 3, 2, '#ff7a4a', 1); p(97, y, 5, 6, '#fff4e0', 1); p(99, y + 2, 1, 2, '#38b8d0', 1); for (i = 0; i < 9; i++) p(i < 5 ? 98 : 99, y + 6 + i, i < 5 ? 3 : 1, 1, i < 3 ? '#fff6c0' : '#ffa050', 1 - i / 10); if (y < 24) ehalo(99, y + 8, 8, '#ffc070', 0.4);
    } },
    { id: 'meteor', mean: 700, dur: 5, ok: function (q) { return q.clear; }, night: true, draw: function (e) { meteor(e, 4, 19, 58, 8, '#a8e8ff'); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), S = sw(c, k, 'moonbase', function (S) {
      S.star = mkStars(60, 30, 15); var x, y, q0, n = tile(8, 12, 9);
      S.star = S.star.filter(function (q) { return (q.x - 75) * (q.x - 75) + (q.y - 22) * (q.y - 22) > 90; }); /* dark, quiet sky round the Earth */
      S.cl = tile(63, 9, 9); S.em = [];
      /* how much each spot of the plain leans towards a low light on the horizon: sun at the left, Earth in the middle */
      S.rl = [7, 75].map(function (lx) { var m = new Int8Array(W * H), h = function (X, Z) { return MT.sin(X * 0.34 + 1.6 * MT.sin(Z * 0.19)) + MT.sin(X * 0.17 - Z * 0.31 + 2); }; for (var y = 36; y < H; y++) { for (var x = 0; x < W; x++) { var z = 700 / (y - 24), wx = (x - 64) * z / 46 + 90, lX = (lx - 64) * 90 / 46 + 90, dx = lX - wx, dz = 90 - z, l = MT.sqrt(dx * dx + dz * dz), g = h(wx - dx / l, z - dz / l) - h(wx + dx / l, z + dz / l); m[y * W + x] = g > 0.75 ? 2 : g > 0.42 ? 1 : g < -0.5 ? -1 : 0; } for (var x0 = 0, x1; x0 < W; x0 = x1) { for (x1 = x0; x1 < W && m[y * W + x1] === m[y * W + x0]; x1++); if (x1 - x0 < 5) for (z = x0; z < x1; z++) m[y * W + z] = x0 ? m[y * W + x0 - 1] : 0; } } return m; });
      S.rk = []; for (x = 0; x < 15; x++) S.rk.push([MT.round(4 + 120 * ((x * 0.618 + 0.1) % 1)), MT.round(37 + 23 * hsh(x * 7 + 3)), hsh(x + 40) > 0.6 ? 2 : 1]); S.rk = S.rk.filter(function (q) { return !(q[0] > 60 && q[1] > 43 && q[1] < 61 && q[0] < 116) && !(q[0] < 52 && q[1] < 47); });
      /* the Earth from here: a marble of eleven pixels, wrapped with clouds (1..9 = how white) and soft land (t), no readable map */
      S.et = ['888679998876898889976788899976788899', '300478400002687400005886300003784100', '00690000tt0078000t0596000tt068600000', '0570000tttt0850000t780000ttt00780000', '6900000ttt09600000077400000t00049000', '0068840tt005896300000589500000005996', '0000079600tt000486000tt0068400000048', '00tt00058600tt00069500ttt0059000tt00', '0000000006840000000685t0000378600000', '486300000000376400000003785000000357', '899887678999887788998767889998876888'].map(function (r) { return r.split('').map(function (c) { return c === 't' ? [0, 1] : [MT.min(1, +c / 8), 0]; }); });
      for (y = 0; y < 11; y++) for (x = 0; x < 11; x++) {
        var ex = (x - 5) / 5.45, ey = (y - 5) / 5.45, ed = MT.sqrt(ex * ex + ey * ey), cov = clamp((1 - ed) * 5.45 + 0.55, 0, 1); if (cov < 0.12) continue; var ez = MT.sqrt(MT.max(0, 1 - ex * ex - ey * ey)), li2 = smooth01(-0.66 * ex - 0.42 * ey + 0.62 * ez, -0.12, 0.62);
        S.em.push([x - 5, y - 5, mix('#2f7fe0', '#7cc4ff', smooth01(ed, 0.7, 1) * 0.6), cov, li2, y, MT.atan2(ex, ez) / TAU * 36]);
      }
      /* a faint length of the Milky Way, from the zenith down to the right, clear of clock and temperature */
      S.mw = []; for (x = 60; x < W; x++) for (y = 0; y < 36; y++) { var bd = (y - (1 + (x - 62) * 0.36)) * 0.94, bw = 5.5 + 2 * MT.sin(x / 13), bq = 1 - MT.abs(bd) / bw; if (bq <= 0 || (x > 97 && y < 11)) continue; var bn = n[y * 256 + x], rift = 1 - 0.75 * MT.max(0, 1 - MT.abs(bd + 0.8 + 1.4 * MT.sin(x / 7)) / 1.3); q0 = bq * bq * (3 - 2 * bq) * (0.35 + bn) * rift * smooth01(x, 60, 70); if (q0 > 0.08) S.mw.push([x, y, MT.min(0.85, q0), bn > 0.55]); if (hsh(x * 31 + y * 17) > 0.965 && bq > 0.3) S.star.push({ x: x, y: y, b: 0.3 + 0.4 * hsh(x + y * 9), p: x, c: 0.2 }); }
      S.h = []; for (x = 0; x < W; x++) S.h.push([MT.round(33 - 5 * MT.pow(MT.max(0, MT.sin(x / 19 + 2.2)), 2) - 3 * MT.max(0, MT.sin(x / 8.5))), MT.round(35 + 1.5 * MT.sin(x / 22))]);
    }), x, y, i, j, a, P = {}, q;
    /* three rows of the convoy: lengths, gaps, speeds; colours lit side, side, belly, belly edge, seams */
    var CVL = [[56, 46, 60], [36, 30, 40], [17, 13, 20]], CVG = [9, 8, 8], CVS = [3.4, 2.2, 1.3], CV;
    /* slow scene states: convoy, meteors, ice, solar storm; about ten seconds each way */
    var pg = o.page && MBP[o.page] !== undefined && W3.skies && W3.skies[o.page] && W3.skies[o.page].wx === k.wx ? MBP[o.page] : null;
    S.gale = (k.wx === 'clear' || k.cloudy) && !k.rain && !k.snow && k.wind > (S.gale ? 16 : 20);
    var tg = [k.wx === 'cloudy' && !S.gale ? 1 : 0, k.wx === 'rain' ? 1 : 0, k.snow ? 1 : 0, k.storm ? 1 : 0, S.gale ? 1 : 0, 0, 0, 0, 0, 0, 0], first = !S.v, old = 0; if (pg !== null) for (i = 0; i < 11; i++) tg[i] = i === pg ? 1 : 0; if (first) { S.v = tg.slice(); S.t2 = 40; S.grow = tg[2]; S.wc = 5; S.d7 = 99; } S.t2 += k.dt;
    /* light and sky (v) cross over in ten seconds from the start, the ground (vg) follows three seconds later, precipitation (pr) builds from a few drops */
    var sc = -1; for (i = 0; i < 11; i++) if (tg[i]) sc = i; if (first) { S.vg = tg.slice(); S.pr = tg.slice(); S.sc = sc; S.since = 99; S.el = k.el; S.gt = {}; S.fly = []; } if (S.sc !== sc) { S.sc = sc; S.since = 0; } S.since += k.dt;
    S.el += clamp(k.el - S.el, -0.06 * k.dt, 0.06 * k.dt); k.el = S.el;
    for (i = 0; i < 11; i++) { q = tg[i] ? 1 : -1; S.v[i] = clamp(S.v[i] + q * k.dt / 10, 0, 1); if (S.since > 3) S.vg[i] = clamp(S.vg[i] + q * k.dt / 11, 0, 1); if (q < 0 || S.since > 3) S.pr[i] = clamp(S.pr[i] + q * k.dt / (q > 0 ? 9 : 5), 0, 1); }
    function ease(key, to, up, dn) { if (S[key] === undefined) S[key] = first ? to : 0; S[key] += clamp(to - S[key], -k.dt / (dn || up), k.dt / up); return S[key]; }
    function gate(key, pc, on) { var g = S.gt[key]; if (!g) g = S.gt[key] = { p: pc, on: first && on }; if (pc < g.p) g.on = on; g.p = pc; return g.on; }
    var ec = smooth01(S.v[0], 0, 1), me = smooth01(S.v[1], 0, 1), ic = smooth01(S.v[2], 0, 1), so = smooth01(S.v[3], 0, 1), wd = smooth01(S.v[4], 0, 1), pt = smooth01(S.v[5], 0, 1), fg = smooth01(S.v[6], 0, 1), dp0 = smooth01(S.v[7], 0, 1), ha = smooth01(S.v[8], 0, 1), sl = smooth01(S.v[9], 0, 1), lg = smooth01(S.v[10], 0, 1), sum = ec + me + ic + so + wd + pt + fg + dp0 + ha + sl + lg, iG = smooth01(S.vg[2], 0, 1), sG = smooth01(S.vg[9], 0, 1), wg = [1], w = [MT.max(0, 1 - sum), ec, me, ic, so, wd, pt, fg, dp0, ha, sl, lg], tot = w[0] + sum, cl = w[0], t = S.t2, keepA; for (i = 0, q = 0; i < 11; i++) { wg.push(smooth01(S.vg[i], 0, 1)); q += wg[i + 1]; } wg[0] = MT.max(0, 1 - q); q += wg[0]; for (i = 0; i < 12; i++) { wg[i] /= q; w[i] /= tot; }

    /* ---- the crew: five people who are always somewhere. Each works at a spot, breaks off when the weather changes, walks to the next spot, or out by the hatch or past the edge ---- */
    var HR = o.tod === 'night' ? MRN : o.tod === 'dusk' ? MRD : {}; function mr(n) { return (HR[sc] || (sc >= 0 ? MR[sc] : []))[n] || null; }
    function ac(n, w5) { var A = S.A[n]; return A.st === 'act' && A.sc === w5 ? A : null; }
    if (first) { S.A = []; S.LB = []; for (i = 0; i < 5; i++) { q = mr(i); S.A.push({ st: q ? 'act' : 'in', sc: q ? q.k || sc : sc, t: sc === 9 && i === 0 ? 54 : 99, x: q ? q.x || -99 : -99, y: q ? q.y || 61 : 61, d: 1, w: 0, pz: 0, al: 1, l: q ? q.l : null }); S.LB.push(sc === 10 && !(o.tod === 'night' && (i === 2 || i === 3)) ? 1 : 0); } S.lk = 0; if (!S.tb && S.tb !== 0) S.tb = first && tg[2] ? 11.7 : -1; }
    S.lk = MT.max(0, S.lk - k.dt);
    S.A.forEach(function (A, n) {
      var want = mr(n), kn = want ? want.k || sc : -2, dx, dy, dd, sp, dir, gx1, gy1;
      if (A.st === 'act') {
        A.t += k.dt; if (A.sc === kn) return; var keep = A.sc === 4 && n === 0 ? S.tl > 0.04 : A.sc === 2 && n === 1 ? S.grow > 0 : A.sc === 9 && n === 3 ? S.mOn : false;
        if (A.sc === 5 && n === 1) { A.t = MT.min(A.t - k.dt, 1.3) - k.dt; keep = A.t > 0; } if (keep) return;
        if (A.sc === 7) (A.pods || []).forEach(function (p) { S.fly.push({ k: 'pod', x: p[0], y: p[1], n: p[2], v: 0 }); });
        if (A.sc === 9 && n === 1 && A.fl) S.fly.push({ k: 'ice', x: A.fl[0], y: A.fl[1], n: A.fl[2], v: 0, g: 63 });
        if (A.sc === 9 && n === 0 && A.blk && A.x > -7) A.l = 'block'; if (A.sc === 2 && n === 3 && A.ball < 131) S.mb = { x: A.ball, s: 0 };
        if (A.sc === 2 && S.sb && (n === 0 || n === 2)) { S.fly.push({ k: 'snow', x: S.sb[0], y: S.sb[1], v: 0, g: 56 }); S.sb = null; }
        A.st = A.x < -7 || A.x > 134 ? 'in' : 'walk'; A.pz = 0.25 + n * 0.12; if (A.st === 'in') A.l = null;
      }
      A.al = MT.min(1, A.al + k.dt * 2); A.lamp = MT.max(0, (A.lamp || 0) - k.dt * 2); A.rope = MT.max(0, (A.rope || 0) - k.dt * 3); A.ex = null;
      if (A.st === 'in') {
        A.l = null; if (!want || S.LB[n] > 0 || S.since < (sc === 2 ? 4 : 0.5) + n * 0.3) return; if (want.o) { A.st = 'act'; A.sc = kn; A.t = 0; A.x = want.o === 'R' ? 150 : -99; return; }
        dir = MWAY[want.l] || (want.x > 88 ? 'R' : 'H'); if (dir === 'H') { if (S.lk > 0) return; S.lk = 0.95; A.st = 'up'; A.x = 47; A.y = 65; A.d = want.x < 47 ? -1 : 1; } else { A.st = 'walk'; A.x = 134; A.y = want.y; A.d = -1; } A.l = want.l || null; A.al = 1; return;
      }
      if (A.st === 'up') { if (S.ho > 0.7 && !S.A.some(function (B, m) { return B !== A && B.st === 'up' && (B.y < A.y || B.y === A.y && m < n) && A.y - B.y < 11; })) A.y -= 24 * k.dt; if (A.y <= 49) { A.y = 49; A.st = 'walk'; } return; }
      if (A.st === 'down') { A.y += 26 * k.dt; if (A.y > 65) { A.st = 'in'; A.l = null; } return; }
      /* walking */
      dir = null; if (A.l && (!want || A.l !== want.l)) dir = MWAY[A.l]; else if (!want) dir = A.x > 92 ? 'R' : 'H'; else if (want.o) dir = want.o === 'A' ? A.x > 92 ? 'R' : 'H' : want.o; else if (want.l && !A.l) dir = MWAY[want.l];
      A.ex = dir; gx1 = dir === 'H' ? 47 : dir === 'R' ? 136 : dir === 'L' ? -9 : want.x; gy1 = dir === 'H' ? 49 : dir ? A.y : want.y; dx = gx1 - A.x; dy = gy1 - A.y; dd = MT.sqrt(dx * dx + dy * dy); A.pz -= k.dt;
      sp = MT.abs(dx) > 0.6 ? dx < 0 ? -1 : 1 : A.d < 0 ? -1 : 1; if (A.pz > 0) return; A.d = clamp(A.d + (sp - A.d > 0 ? 1 : -1) * MT.min(MT.abs(sp - A.d), 6 * k.dt), -1, 1);
      if (A.d * sp > 0.4 && dd > 0.01) { q = MT.min(dd, (dir ? 21 : 18) * k.dt); A.x += dx / dd * q; A.y += dy / dd * q; A.w += q * 0.42; }
      if (dd < 0.5) { if (dir === 'H') { if (S.lk <= 0 && S.ho > 0.7) { A.st = 'down'; S.lk = 0.5; } } else if (dir) { A.st = 'in'; A.l = null; } else { A.st = 'act'; A.sc = kn; A.t = 0; A.x = want.x; A.y = want.y; } }
    });
    S.LB.forEach(function (b, n) { S.LB[n] = clamp(b + (tg[10] && !(o.tod === 'night' && (n === 2 || n === 3)) && S.A[n].st === 'in' && S.rg > 0.7 ? 1 : -1) * k.dt / 2.4, 0, 1); if (tg[10] && b >= 1 && !(o.tod === 'night' && (n === 2 || n === 3))) S.LB[n] = 1; });
    var crewIn = S.A.every(function (A) { return A.st === 'in'; }) && !S.LB.some(Boolean);

    /* gusts: a pulse every 4.6 s that crosses from left to right */
    function gust(x) { var g = 0.5 + 0.5 * MT.sin(TAU * (t / 4.6 - x / 150)); return g * g; }
    var bz = 0.12 + 0.012 * MT.min(k.wind, 20) * (1 - sum);
    /* windy page: a 30 s landing of the heavy cargo lander; its exhaust is the wind */
    function wz(u) { return u < 5.2 ? 8 + 62 * MT.pow(1 - u / 5.2, 1.7) : u < 13.5 ? 8 + 1.6 * MT.sin((u - 5.2) * 1.514) : u < 15 ? 8 * (15 - u) / 1.5 : u < 22.2 ? 0 : u < 28.2 ? 72 * MT.pow((u - 22.2) / 6, 1.9) : 99; }
    if (first) { S.wact = !!tg[4]; S.tau = 0; S.cx = tg[4] ? 44 : -30; S.fo = tg[4] ? 40 : 99; S.f2 = tg[4] ? 26 : 99; } if (!S.wact && tg[4] && S.cy > 0.8 && S.since > 2) { S.wact = true; S.tau = 0; }
    if (S.wact) { S.tau += k.dt; q = S.tau; if (tg[4]) S.tau %= 30; else if (q < 15) S.tau = 22.2 + 6 * MT.pow(wz(q) / 72, 1 / 1.9); /* breaks off and climbs away */ else if (q < 16.6 || q > 18.8 && q < 21.8) S.tau = 21.8; if (S.tau >= 28.3 && !tg[4]) S.wact = false; }
    var tau = S.wact ? S.tau : 29, WZ = wz(tau), wfire = (tau < 14.9 || tau > 21.8) && WZ < 90, EXH = wfire ? clamp(1.25 - WZ / 34, 0, 1) : 0;
    S.ex = (S.ex || 0) + (EXH - (S.ex || 0)) * (1 - MT.exp(-k.dt * 2)); if (first) S.ex = EXH;
    /* throttle pulses travel outwards from the pad */
    function blast(x) { var g = 0.5 + 0.5 * MT.sin(TAU * (t / 2.9 - MT.abs(x - 88) / 60)); return S.ex * (0.45 + 0.55 * g * g); }
    for (q in MBC) { a = [0, 0, 0]; var wq = /^[gh]/.test(q) ? wg : w; for (i = 0; i < 12; i++) if (wq[i] > 0.001) { j = num3Lab(k, MBC[q][i]); a[0] += j[0] * wq[i]; a[1] += j[1] * wq[i]; a[2] += j[2] * wq[i]; } P[q] = a; }
    WC = 99;
    /* the hour: DU evening, NI night. Evening: a hard sun on the hills at the left; night: the full Earth over the hills and the lamps of the base */
    var DU = num3(k, 0, 1, 0), NI = num3(k, 0, 0, 1), LT = DU + NI > 0.004, SW = 0, RC = [0, 0, 0], SX = num3(k, -16, 7, 10), SY = 27, LP = 0; EX = 75; EY = 22;
    if (LT) { for (i = 0; i < 12; i++) if (w[i] > 0.001) { SW += w[i] * MSW[i]; j = C(MRC[i]); RC[0] += j[0] * w[i]; RC[1] += j[1] * w[i]; RC[2] += j[2] * w[i]; } LP = MT.max(NI, DU * (1 - SW)); if (!S.B0) { S.B0 = new Uint8Array(W * H * 3); S.PR = new Uint8Array(W * H); S.LM = new Float32Array(W * H); } S.LM.fill(0); }
    SY = num3(k, 12, 27, 42) + 13 * (1 - (LT ? SW : 1)); var DLO = DU * smooth01(SW, 0, 0.5), CA = MT.min(1, ha + sl); /* hail and sleet: full of things already, so the plain keeps quiet */
    /* lamps make pools: they light the ground and whatever stands in them */
    function glow(cx, cy, r, col, a) {
      if (!LT) return glow0(cx, cy, r, col, a); if (a < 0.02) return; cx = MT.round(cx); cy = MT.round(cy); col = C(col); var F = fb, B = S.B0, M = S.LM, m = MT.min(1, a * 1.6), r0 = col[0], r1 = col[1], r2 = col[2];
      for (var j = MT.max(-r, -cy); j <= r && cy + j < H; j++) for (var i = MT.max(-r, -cx), p = (cy + j) * W + cx + i, u = p * 3; i <= r && cx + i < W; i++, p++, u += 3) { var d = i * i + j * j; if (d >= r * r) continue; d = 1 - MT.sqrt(d) / r; M[p] += m * d; d *= d * a; if (d > 1) d = 1; F[u] = F[u] + (r0 - F[u]) * d + 0.5; F[u + 1] = F[u + 1] + (r1 - F[u + 1]) * d + 0.5; F[u + 2] = F[u + 2] + (r2 - F[u + 2]) * d + 0.5; B[u] = B[u] + (r0 - B[u]) * d + 0.5; B[u + 1] = B[u + 1] + (r1 - B[u + 1]) * d + 0.5; B[u + 2] = B[u + 2] + (r2 - B[u + 2]) * d + 0.5; }
    }
    var DD = 1 - MT.max(DU, NI); /* short shadows of the high sun: only by day */
    function both(fn) { fn(); if (LT) { var f = fb; fb = S.B0; fn(); fb = f; } } /* flat on the ground, so not a thing of its own */
    function snap() { if (LT) { S.B0.set(fb); S.PR.fill(0); } }
    function beam(x, y, d, n) { guard(function () { for (var i = 0; i < n; i++) vl(MT.round(x + d * i), MT.round(y - 0.5 - i * 0.14 + i * 0.12), 1 + MT.round(i * 0.36), '#ffecb0', 0.7 * (1 - i / n)); }); }
    var gd = 0; function guard(fn) { if (!LT) return fn(); if (!S.gb) S.gb = [new Uint8Array(W * H * 3), new Uint8Array(W * H * 3)]; var b = S.gb[gd++], p, i; b.set(fb); fn(); gd--; var A4 = new Uint32Array(b.buffer), C4 = new Uint32Array(fb.buffer, fb.byteOffset, A4.length), u; for (u = 0; u < A4.length; u++) if (A4[u] !== C4[u]) for (p = (u * 4 / 3) | 0; p <= ((u * 4 + 3) / 3 | 0); p++) { i = p * 3; if (b[i] !== fb[i] || b[i + 1] !== fb[i + 1] || b[i + 2] !== fb[i + 2]) S.PR[p] = 1; } }
    /* whatever was drawn since snap() is a solid thing: its body falls into shade, the edge towards the light burns */
    function relight(sky) {
      if (!LT) return; var x, y, p, i, v, run, nx, w9 = 0, y0 = 0, y1 = sky ? 46 : H, sun = DU * lerp(0.4, 0.95, SW), dk = DU * lerp(0.72, 0.86, SW), dn = NI * 0.72, O = S.OB || (S.OB = new Uint8Array(W * H + W)), B = S.B0, F = fb, R = S.PR, M = S.LM, e, r0 = RC[0], r1 = RC[1], r2 = RC[2];
      var FW = new Uint32Array(F.buffer, F.byteOffset, W * H * 3 >> 2), BW = new Uint32Array(B.buffer, B.byteOffset, W * H * 3 >> 2), n4 = y1 * W * 3 >> 2, u4, pe, last = -1, rw = S.rw || (S.rw = new Uint8Array(H + 1)); O.fill(0); rw.fill(0); /* four bytes at a time: most of the picture has not changed */
      for (u4 = 0; u4 < n4; u4++) if (FW[u4] !== BW[u4]) for (p = MT.max(last + 1, (u4 * 4 / 3) | 0), pe = ((u4 * 4 + 3) / 3) | 0; p <= pe; p++) { last = p; i = p * 3; if (!R[p] && MT.abs(F[i] - B[i]) + MT.abs(F[i + 1] - B[i + 1]) + MT.abs(F[i + 2] - B[i + 2]) > 24) { O[p] = F[i] < 62 && F[i + 1] < 62 && F[i + 2] < 62 ? 2 : 1; S.OM[p] = 1; rw[p >> 7] = 1; } }
      for (y = y0; y < y1; y++) if (rw[y]) for (x = 0, run = 0, p = y * W; x < W; x++, p++) {
        if (O[p] !== 1) { run = 0; continue; } i = p * 3; var lm = M[p] < 1 ? 1 - M[p] : 0, a1 = dk * lm, a2 = dn * lm, c0 = F[i] * (1 - a1 * 0.56) * (1 - a2 * 0.6), c1 = F[i + 1] * (1 - a1 * 0.6) * (1 - a2 * 0.48), c2 = F[i + 2] * (1 - a1 * 0.5) * (1 - a2 * 0.2);
        if (sun > 0.02) { if (run === 0) for (nx = x + 1, w9 = 1; nx < W && w9 < 8 && O[p + w9] === 1; nx++) w9++; e = run === 0 ? 0.85 : w9 < 8 ? 0 : run === 1 ? 0.42 : run === 2 ? 0.16 : 0; if (sky && e < 0.6 && y < H - 1 && !O[p + W]) e = 0.6; if (e) { e *= sun; c0 += (r0 - c0) * e; c1 += (r1 - c1) * e; c2 += (r2 - c2) * e; } }
        if (NI > 0.02) { nx = x < EX ? x === W - 1 || !O[p + 1] : run === 0; e = nx ? (M[p] > 0.5 ? 0.2 : 0.42) : y > y0 && !O[p - W] ? 0.3 : 0; if (e) { e *= NI; c0 += (168 - c0) * e; c1 += (208 - c1) * e; c2 += (255 - c2) * e; } }
        F[i] = c0 + 0.5; F[i + 1] = c1 + 0.5; F[i + 2] = c2 + 0.5; run++;
      }
    }
    /* shadows run away from the point of the horizon under the light; the lower the sun, the longer */
    function ray(x0, w0, y, L, lx, ly, col, al) { var dy = MT.max(2, y - ly), sl = (x0 - lx) / dy, sr = (x0 + w0 - 1 - lx) / dy, n = MT.max(1, MT.round(L / MT.sqrt(1 + (sl + sr) * (sl + sr) / 4))), j; col = C(col); for (j = 0; j < n && y + j < H; j++) { var xl = MT.round(x0 + sl * j), xr = MT.round(x0 + w0 - 1 + sr * j); if (sl + sr > 0) xr += MT.max(0, MT.ceil(sr) - 1); else xl -= MT.max(0, MT.ceil(-sl) - 1); if (xl >= W || xr < 0) return; xl = MT.max(0, xl); hl(xl, y + j, MT.min(W - 1, xr) - xl + 1, col, al * (1 - (w0 > 7 ? 0.35 : 0.2) * j / n)); } }
    function cast(x0, w0, y, h) { if (!LT) return; x0 = MT.round(x0); y = MT.round(y); if (DLO > 0.03) ray(x0, w0, y, h * (w0 > 24 ? 1 : w0 > 12 ? 0.9 : w0 > 7 ? 2.6 - 1.4 * CA : 5.5 - 4.3 * CA) * DLO, 7, 30, P.sh, (0.93 - 0.3 * CA) * MT.min(1, DLO * 5)); if (NI > 0.03) ray(x0, w0, y, h * 1.7 * NI, EX, 29, P.sh, 0.7 * NI); }
    MHK.soft = LT ? function (x, y) { x = MT.round(x); y = MT.round(y); for (var j = MT.max(0, y - 11); j <= y && j < H; j++) for (var i = MT.max(0, x - 5); i < MT.min(W, x + 6); i++) S.LM[j * W + i] = MT.max(S.LM[j * W + i], 0.55); } : null;
    MHK.cast = LT ? cast : null; MHK.lamp = LP > 0.35 ? function (x, y) { glow(x, y, 7, '#ffe2a0', 0.75 * smooth01(LP, 0.35, 0.8)); } : null;
    if (S.lt === undefined) S.lt = LT ? 1 : 0; S.lt = clamp(S.lt + (LT ? 1 : -1) * k.dt / 9, 0, 1); function one(n, of) { return LT ? li * clamp(S.lt * (of + 1) - n, 0, 1) : li; } /* someone goes round: lamps come on one by one */
    var li = clamp(MT.max(k.lights ? S.w.li : 0, me, so * 0.8, fg * 0.95, sl * 0.5, S.w.li, ec * 0.8) * (1 - lg * 0.85), 0, 1), EX, EY;
    skyRamp(k, [[0, P.s0], [0.6, P.s1], [1, P.s2]], 0, 37, 12);
    /* the evening sky is space, not haze: the floor under dark colours goes down with the light (clear: all the way to black); ground and solid things keep the hour's floor, see the end */
    var HF = MT.round((root.PM ? root.PM.floor : 0.22) * 100) / 100, WF = 0, CB = DU * w[0]; for (i = 0; i < 12; i++) WF += w[i] * MWF[i]; y = WF; WF = MT.round(200 * (DU * WF + NI * 0.22 + (1 - DU - NI) * HF)) / 200; scenes['world:moonbase'].lint = MT.max(1, MT.round(48 * (1 - DU + DU * MT.min(1, y / 0.36)))); /* the panel's least light (48) goes down in step with it */ if (!S.OM) S.OM = new Uint8Array(W * H); if (LT) S.OM.fill(0);
    var mwA = clamp(num3(k, 0.14, 0.5, 0.42) * (1 - ic * 0.9 - so * 0.8 - wd * 0.5 - fg - pt * 0.6 - ha * 0.4 - sl * 0.7 - ec), 0, 1); if (mwA > 0.01) { var mw1 = num3Lab(k, ['#a8c4f4', '#7c84b0', '#8c9ce8']), mw2 = num3Lab(k, ['#d8e4ff', '#b0b4d8', '#c8c0f8']); for (i = 0; i < S.mw.length; i++) { q = S.mw[i]; px(q[0], q[1], q[3] ? mw2 : mw1, q[2] * mwA * (1 - 0.35 * CB)); } }
    for (i = 0, a = clamp(num3(k, 0.4, 1, 1) * (1 - ic * 0.8 - so * 0.5 - wd * 0.4 - fg * 0.9 - pt * 0.5 - ha * 0.5 - sl * 0.8) * (1 - ec * 0.5), 0, 1); i < S.star.length; i++) { q = S.star[i]; px(q.x, q.y, q.c > 0.7 ? '#ffe0b0' : '#ffffff', a * q.b * (0.75 + 0.25 * MT.sin(k.t * 0.7 + q.p))); }

    /* solar storm: aurora stands on the horizon in a few tall uneven folds */
    if (so > 0.02 && !W3.strip) var a1 = C('#5cffb0'), a2 = C('#48d0f4'), a3 = C('#d868f0');
    if (so > 0.02 && !W3.strip) for (x = 0; x < W; x++) {
      /* one great curtain at the right, thinning to a low green band over the base */
      var fo = 0.5 + 0.5 * MT.sin(x / 21 + 1.6 * MT.sin(x / 47 + t * 0.13) + t * 0.17), fi = 0.72 + 0.28 * MT.sin(x / 2.4 + 2.2 * MT.sin(x / 15 - t * 0.45)), big = smooth01(x, 44, 76), hh = lerp(9 + 5 * fo, 25 + 11 * fo, big) + 1.5 * MT.sin(x / 3.1 + t * 0.6), a0 = so * lerp(0.42 + 0.25 * fo, 0.45 + 0.55 * fo, big) * fi;
      for (y = 0; y < hh; y++) { q = y / hh; px(x, 34 - y, q < 0.35 ? a1 : q < 0.62 ? a2 : a3, a0 * MT.min(1, 1.35 * (1 - q)) * (x > 98 && y > 20 ? softZ(x, 34 - y) : 1)); }
    }
    /* ice day: sun with a 22-degree halo and side suns; no sun at night, so no halo */
    if (ic > 0.02 && num3(k, 1, 1, 0) > 0.02) {
      var hx = MT.round(num3(k, 38, 7, 7)), hy = MT.round(num3(k, 25, 27, 40)), hr = 15, sd = num3(k, 1, 1, 0);
      glow(hx, hy, 24, '#fff8f0', 0.55 * ic * sd); for (y = -24; y <= 24; y++) for (x = -24; x <= 24; x++) { q = MT.abs(MT.sqrt(x * x + y * y) - hr); if (q < 2) px(hx + x, hy + y, MT.sqrt(x * x + y * y) < hr ? '#ffd8b8' : '#ffffff', ic * sd * 0.6 * (1 - q / 2) * softZ(hx + x, hy + y)); }
      if (sd > 0.05) { aaDisc(hx, hy, 3, '#fffdf0', ic * sd); [-1, 1].forEach(function (s) { glow(hx + s * hr, hy, 6, '#fff0d0', ic * sd * 0.95); }); hl(hx - 23, hy, 47, '#ffffff', 0.3 * ic * sd); }
    }
    /* the evening sun: small, hard, white-gold; it slides down to the hills at the left edge and behind them */
    if (LT && SY < 38 && ic < 0.98) { a = 1 - ic; if (CB < 0.98) glow0(SX, SY, 22, RC, (1 - CB) * 0.5 * DU * SW * a); for (y = -8; y <= 8; y++) for (x = -8; x <= 8; x++) { q = MT.sqrt(x * x + y * y); if (q < 8) px(SX + x, SY + y, q < 6 ? '#ffe9b0' : '#c89c58', a * (q < 6 ? 0.55 : 0.4)); } hl(SX - 13, SY, 27, '#ffeec4', 0.6 * a); vl(SX, SY - 11, 22, '#ffeec4', 0.5 * a); aaDisc(SX, SY, 3.4, '#fffdf2', a); }
    /* the Earth: small, far, always in the same place. It turns slowly, west to east, once in four minutes; the night side stays put */
    glow0(EX, EY, 13, '#10184c', num3(k, 0.34, 0, 0.35) * (1 - CB) * (1 - fg * 0.7) * (1 - 0.4 * pt)); if (CB < 0.98) glow0(EX, EY, MT.round(10 + 4 * NI), '#8adcff', (1 - CB) * num3(k, 0.34, 0.2, 0.5));
    /* its lit side always faces the sun: high left by day, at the left horizon in the evening, behind us at night, when it is full */
    if (S.eel !== k.el) { S.eel = k.el; S.eq = S.em.map(function (q) { var ex = q[0] / 5.45, ey = q[1] / 5.45, ez = MT.sqrt(MT.max(0, 1 - ex * ex - ey * ey)); return smooth01(num3(k, -0.66, -0.93, -0.2) * ex + num3(k, -0.42, 0.26, -0.12) * ey + num3(k, 0.62, 0.12, 0.95) * ez, -0.12, 0.62); }); }
    var er = t / 240 * 36; for (i = 0; i < S.em.length; i++) { q = S.em[i]; var eu = (((q[6] - er) % 36) + 36) % 36, e0 = eu | 0, ef = eu - e0, ea = S.et[q[5]][e0], eb = S.et[q[5]][(e0 + 1) % 36], eC = mix(mix(q[2], '#b8c89c', 0.45 * lerp(ea[1], eb[1], ef)), '#ffffff', lerp(ea[0], eb[0], ef)); px(EX + q[0], EY + q[1], mix(LT ? mix('#1c2766', '#10142c', DU) : '#1c2766', eC, LT ? S.eq[i] : q[4]), q[3]); }
    snap();

    CV = [['#8c98c4', '#8c6490', '#4a5a98'], ['#56629a', '#583f74', '#222e66'], ['#465288', '#46315f', '#19234f'], ['#6c78ac', '#6e4f82', '#303e7a'], ['#a4b0d4', '#ac7c9c', '#5c70ac']].map(function (c) { return num3Lab(k, c); });
    /* ---- cloudy page: a convoy of big freighters, overhead in three rows like an overcast; near ones large, far ones small, slow and pale ---- */
    if (!S.cv) { S.cv = [[], [], []]; S.cn = [0, 1, 1]; if (first && tg[0]) [-30, -12, -16].forEach(function (x0, n) { while (x0 < W + 20) { S.cv[n].push({ x: x0, k: S.cn[n] % 3 }); x0 += CVL[n][S.cn[n]++ % 3] + CVG[n]; } }); }
    if (tg[0] || S.cv[0].length || S.cv[1].length || S.cv[2].length) [2, 1, 0].forEach(function (n) {
      var L = S.cv[n], la = L[L.length - 1], lead = L.length ? L[0].x : W, fill = tg[0] ? smooth01(lead, -10, 60) : 0; if (S['cs' + n] === undefined) S['cs' + n] = first ? CVS[n] : 14;
      S['cs' + n] += clamp((tg[0] ? CVS[n] + fill * (17 - n) : 34 - n * 4) - S['cs' + n], -5 * k.dt, 11 * k.dt); /* close up in ten seconds, then cruise; hurry on when the scene is over */
      if (tg[0] && S.since > 0.4 + (2 - n) * 1.3 && (!la || la.x + CVL[n][la.k] + CVG[n] <= W + 3)) { L.push({ x: la ? MT.max(W + 1, la.x + CVL[n][la.k] + CVG[n]) : W + 3, k: S.cn[n]++ % 3 }); }
      L.forEach(function (p) { p.x -= S['cs' + n] * k.dt; hull(n, p.k, MT.round(p.x)); }); while (L.length && L[0].x + CVL[n][L[0].k] + 9 < 0) L.shift();
    });
    function MHKp(x, y) { if (LT && x >= 0 && x < W) S.PR[y * W + x] = 1; }
    function hull(n, kd, x) { /* flat clean shapes: grey side, dark belly towards us; bow left, engines right. 0 rim, 1 belly, 2 belly edge, 3 side, 4 far ones */
      var L = CVL[n][kd], j2, u, w5;
      if (n === 2) { hl(x + 1, 16, L - 1, CV[4]); hl(x + 3, 17, L - 5, CV[3]); if (kd === 1) rect(x + 5, 15, L - 9, 1, CV[4]); else rect(x + L - 5, 14, 3, 2, CV[4]); px(x + L, 16, '#b8ecff'); return; }
      if (n === 1) {
        if (kd === 0) for (u = 0; u < 4; u++) rect(x + 6 + u * 6, 8, 5, 3, mix(['#d88858', '#58a0a8', '#c8a860', '#a87898'][u], CV[3], 0.35)); /* containers */
        else if (kd === 1) for (u = 0; u < 3; u++) { rect(x + 4 + u * 7, 9, 6, 2, CV[0]); hl(x + 5 + u * 7, 8, 4, CV[0]); } /* tanks */
        else { rect(x + 8, 9, 20, 2, CV[3]); hl(x + 8, 9, 20, CV[0]); }
        rect(x + L - 6, 7, 5, 4, CV[3]); hl(x + L - 6, 7, 5, CV[0]); hl(x + L - 5, 8, 3, '#ffe8b0'); /* bridge */
        hl(x, 11, L, CV[0]); hl(x + 1, 12, L - 1, CV[1]); hl(x + 3, 13, L - 4, CV[2]); rect(x + L, 11, 1, 2, '#e8fbff'); hl(x + L + 1, 11, 3, '#8cd4f0', 0.5);
        px(x + 5, 13, '#ffe0a0'); px(x + L - 6, 13, '#ff8a70', 0.75 + 0.25 * MT.sin(t * 0.9 + kd * 2)); return;
      }
      w5 = kd === 1 ? 2 : 1; hl(x, 0, L, CV[3]); hl(x, 1, L, CV[0]);
      for (j2 = 2; j2 < 7; j2++) { u = (j2 - 1) * w5; hl(x + u, j2, L - u - (j2 > 4 ? j2 - 4 : 0), j2 === 6 ? CV[2] : CV[1]); }
      if (kd === 0) for (u = 0; u < 3; u++) { rect(x + 10 + u * 14, 3, 11, 2, CV[3]); vl(x + 15 + u * 14, 3, 2, CV[1]); } /* hold doors */
      else if (kd === 1) rect(x + 14, 3, L - 24, 1, CV[3]), rect(x + 14, 5, L - 24, 1, CV[3]); /* keel rails */
      else for (u = 0; u < 4; u++) rect(x + 12 + u * 10, 3, 6, 3, CV[3]), rect(x + 13 + u * 10, 4, 5, 2, CV[2]); /* sunk bays */
      rect(x + L, 1, 1, 2, '#b8e8fa'); rect(x + L - 1, 4, 1, 2, '#b8e8fa'); hl(x + L + 1, 1, 4, '#8cd4f0', 0.35); hl(x + L, 4, 3, '#8cd4f0', 0.35);
      rect(x + 7 * w5, 5, 2, 1, '#ffe8b0'); if (LP > 0.05 || DU > 0.5) for (u = 0; u < 7; u++) if ((u * 5 + kd) % 4) { px(x + 12 + u * 5, 2, '#ffe0a0', MT.max(NI, DU)); MHKp(x + 12 + u * 5, 2); } rect(x + L - 7, 5, 2, 1, '#ff9a78', 0.75 + 0.25 * MT.sin(t * 0.8 + kd * 2));
    }


    if (lg > 0.02) relight(true);
    /* ---- lightning page: a silent arc between far peaks every 7 s, lit softly ---- */
    var FL = 0, fc = ['#7cf0ff', '#ff9ce8', '#c8a8ff'];
    var lt = t / 7, ln = MT.floor(lt), lf = (lt - ln) * 7; if (first) { S.ln = ln; S.la = true; } if (S.ln !== ln) { S.ln = ln; S.la = tg[10] && lg > 0.6; } if (lg <= 0.02 && !tg[10]) S.la = false; /* an arc only starts while the scene is on */
    if (lg > 0.02) {
      var PK = [[6, 46, 15], [68, 125, 21], [18, 101, 19]][ln % 3]; FL = !S.la ? 0 : lg * (lf < 0.35 ? lf / 0.35 : MT.max(0, 1 - (lf - 0.35) / 1.9)); FL = FL * FL * (3 - 2 * FL); var lc = fc[ln % 3];
      glow(64, 38, 60, '#d88cf0', lg * (0.4 + 0.22 * MT.max(DU, NI))); [[7, 0], [45, 1], [74, 2], [101, 3], [125, 4]].forEach(function (p) { glow(p[0], S.h[p[0]][0] - 1, 5, '#a0e8ff', lg * (0.35 + 0.3 * MT.sin(t * 1.3 + p[1] * 2))); });
      if (FL > 0.02) { glow((PK[0] + PK[1]) / 2, 22, 56, lc, FL * 0.85); if (!W3.strip) { var ox = PK[0], oy2 = S.h[PK[0]][0], Z = [0, 0.22, 0.12, 0.4, 0.34, 0.62, 0.56, 0.84, 0.78, 1], V = [0, 0.55, 0.62, 0.95, 0.7, 1.05, 0.62, 0.7, 0.3, 0]; for (i = 1; i <= 9; i++) { var nx = lerp(PK[0], PK[1], Z[i]) + (i < 9 ? (hsh(ln + i) - 0.5) * 3 : 0), ny = lerp(S.h[PK[0]][0], S.h[PK[1]][0], Z[i]) - V[i] * PK[2] + (i < 9 ? (hsh(ln * 7 + i * 3) - 0.5) * 4 : 0); if (i === 3 || i === 7) { var dx4 = (i - 4.5) * 2.2; line(ox, oy2, ox + dx4, oy2 - 5, lc, FL * 0.8); line(ox + dx4, oy2 - 5, ox + dx4 * 0.6, oy2 - 9, lc, FL * 0.6); line(ox + dx4, oy2 - 5, ox + dx4 * 2.1, oy2 - 8, lc, FL * 0.5); } line(ox - 1, oy2, nx - 1, ny, lc, FL); line(ox + 2, oy2, nx + 2, ny, lc, FL); line(ox, oy2 + 2, nx, ny + 2, lc, FL); line(ox, oy2 - 1, nx, ny - 1, lc, FL); line(ox, oy2, nx, ny, '#ffffff', FL); line(ox + 1, oy2, nx + 1, ny, '#ffffff', FL); line(ox, oy2 + 1, nx, ny + 1, '#ffffff', FL); ox = nx; oy2 = ny; } } }
    }
    if (lg > 0.02) snap();
    /* ---- partly page: a ring station and a freighter pass between sun and plain ---- */
    var stX, frX; if (first) { S.sx = tg[5] ? -6 : -999; S.fx = tg[5] ? 8 : 999; } ease('sp', tg[5] ? 0 : 1, 2); q = 1 + 6 * S.sp; /* station and freighter hurry on when the scene is over */
    S.sx -= 4.6 * q * k.dt; if (S.sx < -66) S.sx = tg[5] ? 178 : -999; if (S.fx > -41.9 || !tg[5] || ac(2, 5)) S.fx += 6.2 * (S.fx < -41.8 ? 1 : q) * k.dt; if (S.fx > 160) S.fx = tg[5] ? -42 : 999; stX = S.sx; frX = S.fx;
    function ringE(cx, cy, rx, ry, tw, c, a, up) { for (var y2 = -MT.ceil(ry); y2 <= ry; y2++) for (var x2 = -MT.ceil(rx); x2 <= rx; x2++) { var o1 = x2 * x2 / (rx * rx) + y2 * y2 / (ry * ry), ix = rx - tw, iy = ry - tw * ry / rx * 1.6, i1 = x2 * x2 / (ix * ix) + y2 * y2 / (iy * iy); if (o1 <= 1 && i1 > 1 && (up === undefined || (y2 < 0) === up)) px(MT.round(cx) + x2, MT.round(cy) + y2, c, a * MT.min(1, (1 - o1) * 6)); } }
    if (stX > -66 || frX < 160) {
      var pA = 1, sX = MT.round(stX), sY = 17; ringE(sX, sY, 19, 6, 3, P.dk, pA, true); rect(sX - 25, sY - 1, 50, 2, P.md, pA); [-29, 22].forEach(function (u) { rect(sX + u, sY - 4, 7, 9, '#3c60d8', pA); hl(sX + u, sY, 7, '#a8d0ff', pA); vl(sX + u + 3, sY - 4, 9, '#a8d0ff', pA); }); rect(sX - 3, sY - 4, 6, 9, P.wh, pA); vl(sX + 2, sY - 4, 9, P.dk, pA); rect(sX - 1, sY - 1, 2, 2, '#ffb43c', pA); ringE(sX, sY, 19, 6, 3, '#ffffff', pA, false); for (i = -2; i < 3; i++) px(sX + i * 6, sY + 5 - MT.abs(i), '#48a0f0', pA);
      /* container freighter */
      x = MT.round(frX); y = 24; rect(x - 15, y + 1, 30, 4, P.dk, pA); hl(x - 15, y + 5, 28, P.sh, pA); ['#ff7a4a', '#ffc43c', '#38b0b8', '#f0709c', '#ffc43c'].forEach(function (c5, n) { rect(x - 13 + n * 5, y - 2, 4, 4, c5, pA); hl(x - 13 + n * 5, y - 2, 4, '#ffffff', pA * 0.6); }); rect(x + 13, y - 3, 6, 8, P.wh, pA); rect(x + 19, y - 1, 2, 5, P.wh, pA); rect(x + 16, y - 1, 3, 2, '#38a8d0', pA); rect(x - 18, y, 3, 5, P.md, pA); for (i = 0; i < 9; i++) hl(x - 19 - i, y + 1 + (i > 5 ? 1 : 0), 1, i < 3 ? '#ffffff' : '#8cecff', pA * (1 - i / 9)), hl(x - 19 - i, y + 3, 1, i < 3 ? '#ffffff' : '#8cecff', pA * (1 - i / 9));
    }
    /* the big radio dish on the far ridge, a landmark of every page, turned to the Earth */
    vl(113, 27, 9, P.md); vl(114, 26, 10, P.wh); vl(115, 27, 9, P.dk); line(110, 35, 113, 29, P.md); line(119, 35, 115, 29, P.dk);
    for (y = -12; y <= 12; y++) for (x = -12; x <= 12; x++) { var uD = -0.8 * x - 0.6 * y, vD = 0.6 * x - 0.8 * y, vv = vD * vD / 81; if (vv > 1) continue; if (uD <= 0 && uD > -5.5 * (1 - vv)) px(114 + x, 21 + y, uD < -3.6 * (1 - vv) ? P.dk : P.md); q = vv + uD * uD / 10; if (q <= 1) px(114 + x, 21 + y, q > 0.62 ? '#ffffff' : uD < -0.6 ? P.dk : P.md); }
    line(119, 14, 107, 16, P.wh); line(109, 27, 107, 16, P.wh); rect(106, 15, 2, 2, '#ffb43c'); if (MT.sin(t * 1.5) > 0) rect(106, 15, 2, 2, '#ff6a5a');
    /* downpour: far pods come down behind the hills and throw up dust there */
    for (i = 0; i < 10; i++) { var pc = (t / 5.4 + i * 0.237) % 1, X2 = 58 + (i * 13) % 68; if (!gate('f' + i, pc, tg[7] && S.pr[7] * 10 > i)) continue; if (pc < 0.74) { if (!W3.strip) pod(X2, lerp(-10, 36, pc / 0.74), 0, i, 1, true); } else { q = (pc - 0.74) / 0.26; for (j = -3; j <= 3; j++) rect(MT.round(X2 + 2 + j * (1 + q * 2)), MT.round(S.h[X2][0] + 2 - MT.sin(q * PI) * (8 - MT.abs(j))), 2, 2, P.g0, 1 - q); } }
    relight(true);
    /* hills and plain; kept as a picture while light and palette stand still */
    var gK = JSON.stringify(P) + iG + '_' + DLO + '_' + CA + '_' + NI + '_' + (LT ? RC.join() : ''), gT = S.gT || (S.gT = S.h.reduce(function (m, h) { return MT.min(m, h[0]); }, 99)), gB = S.gB || (S.gB = S.h.reduce(function (m, h) { return MT.max(m, h[0]); }, 0));
    S.gn = (S.gn || 0) + 1; if (S.gK === gK || LT && S.gK && S.gL && S.gn % 3) { for (y = gT; y < gB; y++) for (x = 0; x < W; x++) if (y >= S.h[x][0]) { i = (y * W + x) * 3; fb[i] = S.gP[i]; fb[i + 1] = S.gP[i + 1]; fb[i + 2] = S.gP[i + 2]; } fb.set(S.gP.subarray(gB * W * 3), gB * W * 3); }
    else {
    for (x = 0; x < W; x++) { a = S.h[x][0]; var b = S.h[x][1]; for (y = a; y < b; y++) px(x, y, y < a + 2 + iG ? P.h0 : P.h1); for (y = b; y < H; y++) { var d = y - b + MT.round(1.6 * MT.sin(x / 11 + y * 0.12)); px(x, y, d < 4 ? P.g0 : d < 12 ? P.g1 : d < 21 ? P.g2 : P.g3); } }
    if (LT) { /* light rakes over the plain: slopes that face it burn, the others are dark */
      var near8 = [MT.max(DLO, 0), NI * 0.8], c8 = [C(RC), C('#8cb8ff')]; var sh8 = C(P.sh), F8 = fb, R0 = S.rl[0], R1 = S.rl[1]; function mx8(i, c, a) { F8[i] += (c[0] - F8[i]) * a; F8[i + 1] += (c[1] - F8[i + 1]) * a; F8[i + 2] += (c[2] - F8[i + 2]) * a; }
      for (y = 33; y < H; y++) for (x = 0, i = y * W; x < W; x++, i++) if (y >= S.h[x][1]) { if (DLO > 0.02) { j = R0[i]; if (j > 0) mx8(i * 3, c8[0], DLO * (1 - 0.8 * CA) * (j > 1 ? 0.62 : 0.34) * (1 - (y - 33) / 44 - x / 420)); else if (j < 0) mx8(i * 3, sh8, DLO * 0.4 * (1 - 0.8 * CA)); } if (NI > 0.02) { j = R1[i]; q = MT.max(0, 1 - MT.abs(x - EX) / 78) * (1 - (y - 33) / 46); if (q > 0.05) mx8(i * 3, c8[1], NI * q * (j > 0 ? 0.36 : j < 0 ? 0.06 : 0.2)); if (j < 0) mx8(i * 3, sh8, NI * 0.22); } }
      for (x = 0; x < W; x++) { y = S.h[x][0]; if (DLO > 0.02) { q = 1 - x / 60; if (q > 0) { px(x, y, '#fff2c8', DLO * q); px(x, y + 1, '#ffd890', DLO * q * 0.4); } } if (NI > 0.02) { q = 1 - MT.abs(x - EX) / 50; if (q > 0) px(x, y, '#9cc4ff', NI * q * 0.6); } }
      /* small stones that only a low light brings out */
      S.rk.forEach(function (q, n) { if (n % 3 || CA > 0.5 && NI < 0.5) return; cast(q[0], q[2] + 1, q[1] + 1, q[2] * 1.8); rect(q[0], q[1] - q[2] + 1, q[2] + 1, q[2], P.sh, MT.max(DLO, NI * 0.8)); vl(q[0], q[1] - q[2] + 1, q[2], DLO > NI ? '#fff6d8' : '#a8c8ff', MT.max(DLO, NI * 0.7)); });
    }
    [[22, 57, 12, 3], [119, 43, 6, 1], [59, 40, 5, 1]].forEach(function (r) { crat(P, r[0], r[1], r[2], r[3], 1 - 0.8 * iG); if (DLO > 0.03 || NI > 0.03) { q = MT.max(DLO, NI * 0.7) * (1 - 0.6 * iG); for (j = -r[3] + 1; j < r[3]; j++) { x = MT.round((r[2] - 1.5) * MT.sqrt(1 - j * j / ((r[3] + 0.8) * (r[3] + 0.8)))); hl(r[0] - x, r[1] + j, x * 2 - (r[2] > 8 ? 3 : 1), '#0c0a14', q * 0.85); if (DLO > 0.03) hl(r[0] + x - (r[2] > 8 ? 2 : 0), r[1] + j, r[2] > 8 ? 2 : 1, '#ffe8b8', DLO * 0.8); } } });
    if (iG > 0.02) for (x = 0; x < W; x++) { y = MT.round(58 + 8 * (1 - iG) + 2.6 * MT.sin(x / 24 + 0.6)); if (y < H) vl(x, y, H - y, P.g0, MT.min(1, iG * 3)); if (y <= H) px(x, y - 1, P.g2, iG * 0.6); }
    if (!S.gP) S.gP = new Uint8Array(W * H * 3); S.gP.set(fb); S.gK = gK; S.gL = LT; }
    /* cloudy: even shade under the hulls, a little lighter where a gap goes over */
    if (DD * ec > 0.02 && S.cv[0].length) for (i = 0; i < S.cv[0].length; i++) { q = S.cv[0][i]; j = q.x + CVL[0][q.k] + CVG[0] / 2; for (x = MT.max(0, MT.floor(j - 13)); x < MT.min(W, j + 13); x++) { a = 1 - MT.abs(x - j) / 13; vl(x, 36, H - 36, P.wh, DD * ec * 0.16 * a * a * (3 - 2 * a)); } }

    snap();
    /* ice geyser: far crater throws a slanting jet; grains fly long low-gravity arcs */
    if (ic > 0.02) guard(function () {
      var vx = 65, vy = 38, pu = (0.92 + 0.08 * MT.sin(t * 0.7)) * MT.max(0.05, ic); glow(vx, 18, 20, '#ffffff', ic * 0.35);
      for (j = 0; j < 36; j++) { q = j / 36 / pu; if (q > 1) break; var jw = 1.8 + q * 5 + 0.7 * MT.sin(j * 0.55 - t * 5), jx = vx + MT.sin(j * 0.2 - t * 1.6) * q * 1.6; for (x = MT.floor(jx - jw); x <= jx + jw + 0.5; x++) px(x, vy - j, MT.abs(x - jx) < jw * 0.55 ? '#ffffff' : num3Lab(k, ['#e4f4fe', '#ffe0ec', '#b4e0fc']), MT.min(1, ic * 4) * clamp(2.4 * (1 - q), 0, 0.97) * (x < 62 ? softZ(x, vy - j) : 1)); }
      for (i = 0; i < 44; i++) { q = (t * 0.15 + hsh(i * 3)) % 1; var dirx = (hsh(i * 7) - 0.5) * 58, yy = vy - 4 * q * (1 - q) * (22 + 14 * hsh(i)) * ic; if (yy < 36) rect(MT.round(vx + dirx * q), MT.round(yy), i % 3 ? 2 : 1, i % 3 ? 2 : 1, '#ffffff', ic * 0.95 * softZ(vx + dirx * q, yy)); }
    });
    for (y = 0; y < 5; y++) { hl(65 - 5 - y * 2, 37 + y, 11 + y * 4, y < 1 ? P.g0 : P.g2); hl(66 + y, 37 + y, 4 + y, P.g3); if (y < 1) hl(63, 37, 5, P.sh); }
    /* sleet page: dirty slush, and the wet ruts of the ice dumper */
    if (sG > 0.02) { ell(22, 56, 10 * sG, 2 * sG, '#3c3860', sG * 0.5); [[12, 57], [19, 58], [26, 56], [31, 57]].forEach(function (p) { rect(p[0], p[1], 3, 1, '#c8dcf0', sG); }); for (x = 0; x < 84; x++) { y = MT.round(54 + 8 * smooth01(x, 34, 66)); px(x, y, P.sh, sG * 0.6); px(x, y - 3, P.sh, sG * 0.4); if (hsh(x + 50) > 0.86) rect(x, y - 1, 2, 1, hsh(x) > 0.5 ? '#c8dcf0' : '#8c7470', sG); }
      [[66, 48, 13, 1.8], [118, 61, 12, 1.6]].forEach(function (p) { ell(p[0], p[1], p[2] * sG, p[3] * sG, '#e4ecf4', sG * 0.8); ell(p[0] + 1, p[1] + 0.6, (p[2] - 2) * sG, MT.max(0.6, p[3] - 1) * sG, num3Lab(k, ['#8ca4c0', '#8078a0', '#506890']), sG * 0.8); }); }
    /* fog page: the far bank, and a crawler as big as a house that looms up behind the base and is gone again */
    if (fg > 0.02) {
      for (y = 22; y < 40; y++) { q = smooth01(y, 22, 34) * (0.55 + 0.3 * MT.sin(y * 0.9 + t * 0.1)); for (x = 0; x < W; x++) px(x, y, P.g0, fg * clamp(q + 0.2 * MT.sin(x / 17 + t * 0.15 + y * 0.3), 0, 0.8)); }
      ease('cr', tg[6] ? 1 : 0, 0.5, 3); if (S.wp === undefined) S.wp = first && tg[6] ? 1 / 3 : 0; if (tg[6] && fg > 0.6 || S.wp > 0 && S.cr > 0) S.wp = (S.wp + k.dt / 30) % 1; if (!tg[6] && S.cr <= 0) S.wp = 0; var wp = S.wp, wr = smooth01(wp, 0.05, 0.25) * (1 - smooth01(wp, 0.72, 0.92)); a = S.cr * 0.96 * wr;
      if (a > 0.01) { q = num3Lab(k, ['#8488c0', '#5c4c50', '#3c7090']); var cr5 = MT.round(38 + wp * 52), cy5 = 20 + (MT.sin(t * 2.4) > 0.6 ? 1 : 0); var hz = mix(P.s1, P.g0, fg * 0.55), hzA = MT.min(1, a * 5); function part(x0, y0, w0, h0, c0, a0) { /* solid in front of the Earth, however pale the crawler still is */ if (x0 < EX + 7 && x0 + w0 > EX - 6 && y0 < EY + 7) for (var y6 = MT.max(y0, EY - 6); y6 < MT.min(y0 + h0, EY + 7); y6++) for (var x6 = MT.max(x0, EX - 6); x6 < MT.min(x0 + w0, EX + 7); x6++) if ((x6 - EX) * (x6 - EX) + (y6 - EY) * (y6 - EY) < 36) px(x6, y6, hz, hzA); rect(x0, y0, w0, h0, c0, a0); } part(cr5, cy5 + 7, 34, 8, q, a); part(cr5 + 2, cy5 + 4, 20, 3, q, a); part(cr5 + 23, cy5, 10, 7, q, a); part(cr5 + 6, cy5 - 2, 2, 6, q, a); part(cr5 + 12, cy5 + 1, 6, 3, q, a); [5, 17, 29].forEach(function (u) { aaDisc(cr5 + u, 37, 4.5, q, a); }); rect(cr5 + 28, cy5 + 2, 4, 2, '#fff0b0', a); [4, 9, 14, 19].forEach(function (u) { rect(cr5 + u, cy5 + 9, 2, 2, '#ffe8a0', a); }); rect(cr5 + 6, cy5 - 3, 2, 1, '#ff8a6a', a); glow(cr5 + 36, cy5 + 11, 9, '#fff0b0', a * 0.9); }
    }
    if (LT && ic + sl + fg > 0.02) { relight(); } /* geyser mouth and crawler */
    if (LT) { cast(4, 20, 45, 12); cast(34, 17, 46, 10); cast(28, 3, 46, 16); cast(53, 1, 44, 17); cast(110, 9, 36, 9); snap(); }
    /* the ground opens in front: cut line climbs to y 45 */
    var yc = MT.round(lerp(65, 50, smooth01(ease('yk', tg[3] && (crewIn || S.since > 9 || first || S.yk > 0) ? 1 : 0, 5), 0, 1)));
    var ls = MT.round(num3(k, 5, 17, 6) * (cl + ic + sl + ha) + 5 * dp0 + 7 * pt + 4 * me + 3 * ec + 5 * wd);
    function shd(x0, y0, w0, L, al) { both(function () { if (L >= 0) hl(x0 + w0 - 2, y0, L + 2, P.sh, al); else hl(x0 + L, y0, 2 - L, P.sh, al); }); }
    function hab(x0, y0, w1, h, cap) {
      for (j = 0; j < h; j++) { q = 1 - j / h; var ins = MT.round((1 - MT.sqrt(1 - q * q)) * h * 0.8); if (DD > 0 && j > h * 0.45) shd(x0, y0 + j, w1, MT.round(ls * (0.4 + 0.6 * j / h)), DD * (1 - so) * (1 - 0.7 * ec)); hl(x0 + ins, y0 + j, w1 - ins * 2, j < h * 0.4 ? P.wh : j < h * 0.75 ? P.md : P.dk); }
      if (iG > 0.02) { for (j = -1; j < 4; j++) { q = 1 - MT.max(j, 0) / h; ins = MT.round((1 - MT.sqrt(MT.max(0, 1 - q * q))) * h * 0.8); if (j < 0) hl(x0 + 6, y0 - 1, w1 - 13, '#ffffff', iG); else hl(x0 + ins - (j > 1 ? 1 : 0), y0 + j, w1 - ins * 2 + (j > 1 ? 2 : 0), j < 3 ? P.g0 : P.g2, iG); } for (i = 0; i < 4; i++) vl(x0 + 3 + MT.round(i * (w1 - 7) / 3), y0 + 4, 1 + i % 2, '#ffffff', iG); }
    }
    if (CB < 0.98) glow(28, 42, 22, mix('#ffb04a', '#ff4a4a', so), (1 - CB) * li * (0.5 + 0.15 * so * MT.sin(t * 2)));
    hab(4, 33, 20, 12); hab(34, 36, 17, 10); rect(23, 40, 12, 5, P.md); hl(23, 40, 12, P.wh); rect(19, 41, 4, 4, P.md);
    var wc = mix(mix('#3a88b8', '#ffe08a', li), '#ff6a4a', so * 0.8); guard(function () {
      [8, 12, 16, 38, 42, 46].forEach(function (u, n) { rect(u, 39 + (u > 30 ? 1 : 0), 2, 2, LT ? mix(mix('#3a88b8', '#ffe08a', one(n, 6)), '#ff6a4a', so * 0.8) : wc); });
      /* evening: the shutter of the mess room goes up; whoever is in sits at the long table under the lamp */
      ease('ms', LT && o.tod !== 'day' && !tg[3] && S.lt > 0.3 ? 1 : 0, 2.5); if (S.ms > 0) {
        q = MT.round(6 * S.ms); rect(7, 43 - q, 14, q, '#ffd888'); if (q > 5) { hl(7, 37, 14, '#fff2c0'); rect(13, 37, 2, 1, '#ffffff'); }
        if (q > 4) { hl(8, 41, 12, '#8c4c40'); hl(9, 42, 1, '#8c4c40'); hl(18, 42, 1, '#8c4c40'); var eat = [[0, '#2c8c9c', '#5a3a30'], [1, '#e0702c', '#c8783c'], [2, '#d84c80', '#3c2838'], [4, '#6c4cc0', '#e8c070']].filter(function (e) { return S.A[e[0]].st === 'in'; }); eat.forEach(function (e, n) { x = 8 + n * 3; y = MT.sin(t * 1.1 + n * 2.1) > 0.72 ? 1 : 0; rect(x, 40, 2, 1, e[1]); px(x, 39, '#f0b48c'); px(x + 1, 39, '#f0b48c'); hl(x, 38, 2, e[2]); if (y) px(x + 1, 40, '#ffffff'); }); }
      }
    });
    if (LP > 0.02 || DU > 0.02) { glow(14, 47, 9, '#ffc870', S.ms * 0.55); glow(42, 47, 6, '#ffc870', li * MT.max(DU, NI) * 0.4); }
    vl(29, 30, 10, P.md); vl(30, 30, 10, P.dk);
    if (so > 0.7) rect(28, 28, 4, 2, P.wh); else if (so > 0.35) sprite(['w..w', 'wwww'], { w: P.wh }, 28, 28); else sprite(['w...w', 'wwwww', '.www.'], { w: mix(P.wh, '#ffffff', ic) }, 27 + MT.round(MT.sin(k.t * 0.25) * 1.4 * (1 - ic)), 28);
    if (so > 0.05) { /* charge creeping off the folded mast: one soft arc at a time */
      var pt = t / 1.7, pf = pt % 1, pn = MT.floor(pt), pa = so * MT.sin(pf * PI); glow(30, 27, 9, '#c0a8ff', pa * 0.8); for (i = 0; i <= 12; i++) { q = i / 12; rect(MT.round(30 + q * 12), MT.round(27 + q * 9 - MT.sin(q * PI) * (5 + 3 * hsh(pn)) + (hsh(pn * 13 + i) - 0.5) * 2.4), 1, 2, '#e8dcff', pa * 0.9); }
      [[13, 32], [42, 35]].forEach(function (l, n) { q = 0.5 + 0.5 * MT.sin(t * 2.4 + n * 3); glow(l[0], l[1], 9, '#ff3040', so * (0.4 + 0.5 * q)); rect(l[0], l[1] - 1, 2, 2, '#ff8a78', so); });
    }

    /* dome emitters, a flag and the mast lines stand here in every page */
    [[3, 53], [39, 57], [57, 53]].forEach(function (p) { vl(p[0], p[1] - 3, 4, P.wh); vl(p[0] + 1, p[1] - 3, 4, P.dk); });
    function cloth(x0, y0, len, hi, c1, c2, a) { var g = bz * (0.35 + 0.65 * gust(x0)); for (var u = 0; u < len; u++) { var v = u / len, oy = MT.sin(u * 0.62 - S.fp) * (0.4 + 2.2 * v) * g + v * v * (1 - MT.min(1, g * 2.2)) * 2; for (var h2 = 0; h2 < hi; h2++) px(x0 + u, MT.round(y0 + h2 + oy), MT.sin(u * 0.62 - S.fp + 0.9) * g > 0.25 ? c2 : c1, a); } }
    S.fp = (S.fp || 0) + k.dt * (1.2 + 9 * bz + 7 * S.ex); vl(53, 28, 16, P.wh); if (first) S.fw = tg[4] ? -1 : 1; S.fw = clamp(S.fw + (tg[4] ? -0.45 : 0.45) * k.dt, -1, 1); var fw1 = MT.abs(S.fw); /* turns over by way of hanging limp */ if (S.fw > 0 && lg > 0.03) { q = MT.max(1, MT.round((9 - 6 * lg) * fw1)); rect(54, 28, q, MT.round(5 + 4 * lg), '#ff7a4a'); vl(54 + q - 1, 29, MT.round(4 + 4 * lg), '#d8604c'); } else if (S.fw <= 0) { /* hangs limp, streams away from the engines */ var gF = clamp(blast(53) * 1.5, 0, 1), lF = MT.max(1, MT.round(lerp(3, 11, gF) * smooth01(fw1, 0, 1))), hF = MT.round(lerp(8, 5, gF)); for (i = 0; i < lF; i++) { q = MT.sin(i * 0.7 - S.fp * 1.6) * gF * i / 5; vl(52 - i, MT.round(28 + q), hF, MT.sin(i * 0.7 - S.fp * 1.6 + 0.9) * gF > 0.3 ? '#ffc46a' : '#ff7a4a'); } } else cloth(54, 28, MT.round(lerp(1, 9, fw1)), MT.round(lerp(8, 5, fw1)), '#ff7a4a', '#ffc46a', 1);
    relight();
    /* landing pad */
    var py = 52, ry2 = 7.5, gold = mix(num3Lab(k, ['#ffb84a', '#ffa04a', '#c0905a']), P.g1, iG * 0.55); ell(88, py, 25, ry2, P.wh); ell(88, py, 23, MT.max(0.6, ry2 - 1), P.pc); ell(88, py, 15, 4, gold); ell(88, py, 12.5, 3, P.pc); if (LT) { cast(53, 1, 44, 17); snap(); }
    /* light and shadow of the partly page slide over the open plain */
    var ptd = pt * (1 - MT.max(DU, NI)); /* only while the sun stands high */
    if (ptd > 0.02) {
      for (y = 37; y < 60; y++) for (x = MT.max(0, MT.floor(stX - 40)); x < MT.min(W, stX + 57); x++) { q = (x - stX - 8) / 34; var qv = (y - 48) / 11, qd = q * q + qv * qv, sha = qd < 1 && qd > 0.3 ? MT.min(1, (1 - qd) * 5) * MT.min(1, (qd - 0.3) * 8) : MT.abs(y - 48) < 2 && MT.abs(q) < 1.4 ? 1 : 0; if (sha > 0) px(x, y, P.sh, ptd * sha * 0.6); }
      for (y = 53; y < 62; y++) for (x = MT.max(0, MT.round(frX - 16)); x < MT.min(W, frX + 26); x++) { q = MT.min(1, (x - frX + 17) / 3, (frX + 26 - x) / 4, (y - 52) / 2, (62 - y) / 2); if (y < 55 && x < frX + 16 && MT.round(x - frX + 80) % 5 === 4) continue; px(x, y, P.sh, ptd * q * 0.62); }
    }
    if (LT) snap();
    if (S.wi === undefined) S.wi = 0; var gone = tg[1] || tg[4] || S.wact; var hold = S.wi > 0 || tg[0] && S.cy > 0.82 ? true : gone ? S.cy > 0.82 : sum - pt > 0.4 && S.cy > 0.24 && S.cy < 0.6; if (S.cy === undefined) S.cy = gone ? 0.9 : sum > 0 && !tg[5] ? 0.4 : 0.06; else if (!hold) S.cy = (S.cy + k.dt / 42 * (gone ? S.cy > 0.22 && S.cy < 0.6 ? 6 : 2.4 : 1)) % 1;
    var cy = S.cy, al = cy < 0.22 ? MT.pow(1 - cy / 0.22, 1.5) * 62 : cy < 0.6 ? 0 : cy < 0.8 ? MT.pow((cy - 0.6) / 0.2, 2) * 62 : 99, burn = al < 90 && (cy < 0.215 || cy > 0.592), bR = burn ? cy > 0.592 ? MT.min(1, (cy - 0.592) / 0.008) : MT.min(1, (0.215 - cy) / 0.006) : 0, near = burn ? clamp(1 - al / 22, 0, 1) * bR : 0;
    if (DD > 0 && al < 40) both(function () { ell(88 + ls + al * 0.3, py, 9 + MT.abs(ls) * 0.4, 2, P.sh, DD * (1 - al / 45) * (1 - 0.5 * wd) * (1 - so)); });
    if (LT && al < 22) cast(81, 14, 48 + (al > 0 ? 1 : 0), 15 * (1 - al / 22));
    if (near > 0) { guard(function () { for (i = 0; i < 14; i++) { var bp = (k.t * 0.9 + i / 14) % 1, ba = i / 14 * TAU; aaDisc(88 + MT.cos(ba) * (6 + bp * 26), py + MT.sin(ba) * (2 + bp * 7), 1.2 + bp * 2.6, P.g0, near * 0.75 * (1 - bp)); } }); glow(88, py - 2, 16, '#ffd890', near * 0.8); }
    var lx = 80, ly = MT.round(32 - al); if (burn) guard(function () { for (i = 0; i < MT.round(12 * bR); i++) hl(lx + 6 - (i < 6 ? 1 : 0), ly + 13 + i, i < 6 ? 5 : 3, i < 4 ? '#ffffff' : i < 8 ? '#ffe27a' : '#ff9a4a', 0.95 * (1 - i / 13)); });
    var foil = mix(num3Lab(k, ['#ffb648', '#ff9448', '#c08a78']), '#d85058', so * 0.5);
    sprite(['.....aaaaa......', '....aaaaabb.....', '...aaaaaabbb....', '...aawwwabbb....', '...aawwwabbb....', '...aaaaaabbb....', '..gggggggghhh...', '..gggggggghhh...', '..gggggggghhh...', '.aaaaaaaabbbbb..', '.l..nnnnn....l..', '.l...nnn.....l..', 'l....nnn......l.', 'l.............l.', 'l.............l.', 'll...........lll', 'lll..........lll'], { a: P.wh, b: P.md, w: wc, g: foil, h: scl(foil, 0.8), n: P.dk, l: P.dk }, lx, ly);
    if (iG > 0.02 && al < 12) { rect(lx + 4, ly - 1, 7, 2, '#ffffff', iG * (1 - al / 12)); hl(lx + 2, ly + 6, 11, '#ffffff', iG * (1 - al / 12)); hl(lx + 1, ly + 9, 13, '#ffffff', iG * (1 - al / 12)); [2, 5, 11].forEach(function (u, n) { vl(lx + u, ly + 10, 2 + n % 2, '#ffffff', iG * (1 - al / 12) * 0.9); }); }
    for (i = 0; i < 8; i++) { var an = i / 8 * TAU + 0.2, qx = 88 + MT.cos(an) * 24, qy = py + MT.sin(an) * ry2 * 0.93; q = one(i, 8); if (q > 0.1) { glow(qx, qy, LT ? 6 : 4, '#ffb04a', q * 0.8); rect(MT.round(qx), MT.round(qy), 2, 1, '#fff0b0', q); if (LT) S.LM[MT.round(qy) * W + MT.round(qx)] = S.LM[MT.round(qy) * W + MT.round(qx) + 1] = 9; } }

    /* hatch down to the shelter, in front of the small dome: the crew comes and goes here */
    q = 0; S.A.forEach(function (A) { if (A.st === 'up' || A.st === 'down' || A.st === 'walk' && A.ex === 'H' && MT.abs(A.x - 47) < 12) q = 1; }); var hBusy = q; if (S.bx > 34 && S.bx < 57.5 && S.by > 43) q = S.ho > 0.05 ? q : 0; ease('ho', q, 0.35, 0.6);
    rect(43, 49, 9, 2, S.ho > 0.05 ? '#3c3468' : mix(P.md, P.g1, 0.5)); hl(43, 51, 9, P.dk); q = MT.round(5 * S.ho); if (q > 0) { rect(43, 49 - q, 9, q, P.md); hl(43, 49 - q, 9, P.wh); }
    /* buggy: cargo run / parked for the show / home at once / snow plough / parked on the surface */
    var K = [[0, 19], [0.17, 19], [0.31, 86], [0.4, 86], [0.54, 19], [0.63, 19], [0.75, 70], [0.8, 70], [0.95, 19], [1, 19]]; j = 0; while (j < K.length - 2 && cy > K[j + 1][0]) j++; var f = (cy - K[j][0]) / (K[j + 1][0] - K[j][0]); f = f * f * (3 - 2 * f);
    var gx = lerp(K[j][1], K[j + 1][1], f), gy = 47 + 3 * smooth01(gx, 20, 55) + (cy > 0.6 ? (gx - 19) * 0.08 : 0), vmax = 22, pl = 0;
    if (tg[0]) { gx = 33; gy = 48; } else if (tg[1]) { gx = 29; gy = 45; vmax = 20; } else if (tg[2]) { gx = 25 + 13 * MT.sin(t * 0.36); gy = 48; pl = 1; } else if (tg[3]) { gx = 58; gy = 42; } else if (tg[4]) { gx = 16; gy = 47; } else if (tg[5]) { gx = 55; gy = 43; } else if (tg[6]) { gx = 30 + 24 * MT.sin(t * 0.22); gy = 51; } else if (tg[7]) { gx = 22; gy = 48; } else if (tg[8]) { gx = 27; gy = 47; } else if (tg[9]) { gx = 14; gy = 47; } else if (tg[10]) { gx = 110; gy = 45; } else if (S.v[3] > 0.05) { gx = 40; gy = 45; } if (S.wi > 0) { gx = S.bx; gy = S.by; } if (sum > 0.01 && vmax > 20 && !tg[1]) vmax = 14;
    if (hBusy && S.bx !== undefined && !(S.wi > 0)) { if (S.bx < 46) gx = MT.min(gx, 33); else gx = MT.max(gx, 58); if (S.bx > 33 && S.bx < 58) vmax = 22; } /* stops short of the open hatch, or makes room */
    if (S.bx === undefined) { S.bx = gx; S.by = gy; S.bf = false; S.bd = 1; S.bm = 0; } q = gx - S.bx; if (MT.abs(q) > 0.02) S.bf = q < 0; else if (tg[0]) S.bf = false; /* turns on the spot, then drives */ S.bd += clamp((S.bf ? -1 : 1) - S.bd, -4 * k.dt, 4 * k.dt); var st1 = S.bd * q < 0 || MT.abs(S.bd) < 0.45 ? 0 : clamp(q, -vmax * k.dt, vmax * k.dt); S.bx += st1; S.by += clamp(gy - S.by, -5 * k.dt, 5 * k.dt); var mv = MT.abs(st1) > 0.02; S.bm = clamp(S.bm + (mv ? 3 : -3) * k.dt, 0, 1);
    var fl = S.bd < 0, bh = MT.abs(S.bd), bfr = bh < 0.45, bx = MT.round(S.bx - 4), by = MT.round(S.by);
    shd(bx + 1, by + 6, 10, ls > 0 ? 3 : -4, DD * (1 - so)); if (DD < 1) hl(bx - 3, by + 6, 6, P.sh, (1 - DD) * (1 - so));
    if (mv) for (i = 0; i < 7; i++) { var dp = (k.t * 0.8 + i / 7) % 1; aaDisc((fl ? bx + 11 : bx) + (fl ? 1 : -1) * dp * (12 + 10 * me), by + 5 - dp * 2, 0.8 + dp * 1.8, P.g0, 0.75 * (1 - dp)); }
    if (LT) cast(bx, 11, by + 6, 5);
    if (li > 0.05 && S.bm > 0) guard(function () { for (i = 0; i < (bfr ? 0 : 12 * bh); i++) vl(fl ? bx - 1 - i : bx + 11 + i, by + 3 - MT.floor(i / 5), 1 + MT.floor(i / 2.5), '#fff0b0', li * S.bm * 0.6 * (1 - i / 12)); });
    /* the lander winches a crate down onto the buggy; at home it goes in through the dome door */
    if (!S.load && !S.wi && sc < 0 && cy > 0.33 && cy < 0.4 && MT.abs(S.bx - 86) < 1) S.wi = 0.001; if (S.wi > 0) { S.wi += k.dt / 2.5; y = MT.round(lerp(38, by - 3, MT.min(1, S.wi))); vl(bx + 5, 41, MT.max(0, y - 41), P.dk); rect(bx + 4, MT.max(41, y), 4, y + 4 - MT.max(41, y), '#ffb648'); if (S.wi >= 1) { S.load = 1; S.wi = 0; } }
    var bc = { w: P.wh, r: mix('#ff7a4a', '#d84a50', so * 0.6), a: '#ffc04a', t: mix(P.sh, '#2a2468', 0.45) };
    if (S.load === 1) rect(bx + 4, by - 3, 4, 4, '#ffb648');
    ease('rd', tg[0] && !mv && S.since > 3 ? 1 : 0, 1); if (S.rd > 0) { q = by - 7 + MT.round(8 * (1 - S.rd)); crew(P, bx + 3, q, true, MT.sin(t * 0.8) > 0.3, 1); } /* the driver stands up in his seat to watch */
    ease('pb', pl ? 1 : 0, 1.5); if (S.pb > 0 && !bfr) { q = MT.round(3 * (1 - S.pb)); q = fl ? bx - 3 + q : bx + 12 - q; vl(q, by + 1, 5, '#ffc04a'); vl(q + (fl ? 1 : -1), by + 2, 4, '#ff7a4a'); }
    if (bfr) sprite(['.ww.ww.', '.ww.ww.', 'rrrrrrr', 'raaaaar', 'ttt.ttt', 'ttt.ttt'], bc, bx + 2, by); else { sprite(['...ww..ww..', '...ww..ww..', 'rrrrrrrrrrr', 'rrraaaarrra', '.ttt...ttt.', '.ttt...ttt.'], bc, bx, by, fl); q = (MT.round(S.bx) % 3 + 3) % 3; px(bx + 1 + q, by + 5, '#8c84b8'); px(bx + 7 + q, by + 5, '#8c84b8'); }
    if (S.load && S.load < 2 && sc < 0 && MT.abs(S.bx - 19) < 0.5 && !mv) S.load = 2;
    if (S.load >= 2) { S.load += k.dt / 2.6; q = S.load - 2; rect(19, 41, 4, MT.round(4 * smooth01(q, 0, 0.25)), '#3c3468'); if (q < 0.8) rect(19, MT.round(lerp(by - 3, 41, smooth01(q, 0.25, 0.65))), 4, 4, '#ffb648'); if (q > 0.7) rect(19, 41, 4, MT.round(4 * smooth01(q, 0.7, 1)), P.md); if (q >= 0.8 && q < 1) { j = MT.round(4 * smooth01(q, 0.7, 1)); if (j < 4) rect(19, 41 + j, 4, 4 - j, '#ffb648'); } if (q >= 1) S.load = 0; }
    if (S.pb > 0.5 && bfr) { rect(bx + 1, by + 4, 9, 2, '#ffc04a'); hl(bx + 2, by + 6, 7, '#ffffff', ic); } else if (pl && S.pb >= 1 && ic > 0.3) { q = fl ? bx - 3 : bx + 12; aaDisc(q + (fl ? -2 : 3), by + 4, 2.4, '#ffffff', ic); for (i = 0; i < 5; i++) { dp = (t * 0.7 + i / 5) % 1; rect(MT.round(q + (fl ? -3 : 3) * (1 + dp * 2)), MT.round(by + 2 - MT.sin(dp * PI) * 6), i % 2 + 1, i % 2 + 1, '#ffffff', ic * (1 - dp)); } }

    /* ---- windy: the heavy cargo lander comes down on the pad; dust, foil and an empty crate go flying ---- */
    if (S.wact || S.cx > -9 || S.fo < 72 || S.f2 < 72 || S.ex > 0.02 || tg[4]) {
      a = 1; var cX = 88, cB = MT.round(52 - WZ), hv; /* feet row */
      function sheet(n, lo, hi) { /* dust driven out flat over the ground */
        for (var i5 = 0; i5 < n; i5++) { var dr5 = i5 % 5 < 3 ? -1 : 1, u5 = (t * (0.55 + 0.25 * hsh(i5)) + hsh(i5 * 7)) % 1, X5 = cX + dr5 * (8 + u5 * (dr5 < 0 ? 104 : 46)), b5 = blast(X5), Y5 = lerp(52, lo + (hi - lo) * hsh(i5 * 13), MT.min(1, u5 * 3)) - u5 * u5 * 5, r5 = 2 + u5 * 5; if (b5 < 0.05) continue; var al5 = a * MT.min(1, b5 * 1.5) * (1 - u5 * 0.75) * (Y5 > 53 && X5 < 56 ? 0.55 : 1); ell(X5, Y5 + 1, r5 * 1.7, r5 * 0.42, num3Lab(k, ['#b87460', '#8c4860', '#44488c']), al5 * 0.45); ell(X5 + dr5, Y5, r5 * 1.5, r5 * 0.38, num3Lab(k, ['#fffcf4', '#ffe4c0', '#c8c4e4']), al5 * 0.85); }
      }
      if (S.ex > 0.03) { glow(cX, 51, 34, '#ffd890', a * S.ex * 0.6); guard(function () { sheet(34, 41, 50); }); }
      if (WZ < 40) ell(cX, 53, 17, 2.4, P.sh, a * (1 - WZ / 45));
      if (LT && cB > 0) cast(cX - 16, 33, 54, 16 * MT.max(0, 1 - WZ / 40)); if (wfire) guard(function () { [-10, 10].forEach(function (u) { hv = MT.min(17, MT.max(3, WZ + 5)); for (var f5 = 0; f5 < hv; f5++) { q = f5 / hv; var wF = f5 < 4 ? 5 : f5 < 10 ? 3 : 1; hl(cX + u - (wF >> 1), cB - 5 + f5, wF, q < 0.3 ? '#ffffff' : q < 0.65 ? '#ffe27a' : '#ff9a4a', a * (1 - q * 0.6)); } glow(cX + u, cB - 1, 9, '#ffc060', a * 0.7); }); });
      /* the ship: broad hull, two engine pods, cab with lit windows, an orange container slung between the legs */
      if (cB > -4) {
        hv = cB - 24; rect(cX - 14, hv + 5, 29, 7, P.wh, a); rect(cX - 14, hv + 10, 29, 2, P.md, a); rect(cX - 14, hv + 8, 29, 1, '#e0485c', a); rect(cX - 6, hv, 13, 5, P.wh, a); hl(cX - 5, hv - 1, 11, P.wh, a); rect(cX + 4, hv, 3, 5, P.md, a); rect(cX - 5, hv + 1, 3, 3, '#38a8d0', a); rect(cX - 1, hv + 1, 3, 3, '#38a8d0', a); vl(cX + 5, hv - 5, 4, P.dk, a); rect(cX + 5, hv - 6, 2, 1, '#ff6a5a', a);
        [-13, 8].forEach(function (u) { rect(cX + u, hv + 12, 6, 4, P.dk, a); rect(cX + u + 1, hv + 16, 4, 2, '#7068a8', a); });
        rect(cX - 5, hv + 12, 11, 7, '#ff8a3c', a); vl(cX - 2, hv + 12, 7, '#d8603c', a); vl(cX + 2, hv + 12, 7, '#d8603c', a); hl(cX - 5, hv + 12, 11, '#ffc078', a);
        line(cX - 14, hv + 11, cX - 18, cB, P.wh, a); line(cX - 13, hv + 11, cX - 17, cB, P.dk, a); line(cX + 14, hv + 11, cX + 18, cB, P.wh, a); line(cX + 13, hv + 11, cX + 17, cB, P.dk, a); hl(cX - 20, cB, 5, P.wh, a); hl(cX + 16, cB, 5, P.wh, a);
      }
      /* cargo: a crate wrapped in gold foil is winched out of the hull while the ship is parked and the Kid pushes it clear; when the engines light, the foil peels off and the crate goes rolling */
      var dock = tau >= 16.6 && tau < 21.8 && (o.tod !== 'night' || S.cx > 0 && S.cx < 80 && S.fo < 1), clipY = -9; if (dock) { S.cx = tau < 18.8 ? 79 : lerp(79, 62, smooth01(tau, 18.8, 21.2)); S.fo = S.f2 = 0; }
      var cW = blast(MT.max(0, S.cx)), kL = MT.max(0, cW - 0.1) * k.dt; var rush = tg[4] ? 0 : k.dt; if (!dock) { S.fo += MT.max(30 * kL, 17 * rush); if (S.fo > 16) S.f2 += MT.max(26 * kL, 16 * rush); if (S.fo > 7) S.cx = MT.max(-30, S.cx - MT.max(16 * cW * k.dt, 13 * rush)); }
      q = MT.max(0, (62 - S.cx) / 9); var rA = q * PI / 2 % (PI / 2), cR = 4.6, cxY = dock && tau < 18.8 ? lerp(35, 50.6, smooth01(tau, 16.6, 18.3)) : S.cx > 62 ? lerp(57, 50.6, (S.cx - 62) / 17) : 57 - (MT.abs(MT.sin(q * PI)) * 1.6 + MT.max(0, MT.sin(q * 2)) * 3 * S.ex);
      if (dock && tau < 18.8) { clipY = 40; y = MT.round(lerp(cxY - 4, 40, smooth01(tau, 18.3, 18.7))) - 40; if (y > 0) { vl(76, 40, y, P.dk, a); vl(82, 40, y, P.dk, a); } }
      if (S.cx > -9) { ell(S.cx, cxY + 4.4, 5, 0.8, P.sh, dock && tau < 18 ? 0 : a * 0.8);
      for (y = -7; y <= 7; y++) for (x = -7; x <= 7; x++) { var xr = x * MT.cos(rA) + y * MT.sin(rA), yr = -x * MT.sin(rA) + y * MT.cos(rA); if (MT.abs(xr) < cR && MT.abs(yr) < cR && MT.round(cxY) + y >= clipY) px(MT.round(S.cx) + x, MT.round(cxY) + y, MT.abs(xr) > cR - 1.3 || MT.abs(yr) > cR - 1.3 ? '#ffb648' : MT.abs(xr - yr) < 1 ? '#ffb648' : '#a8604c', a); } }
      function foil(d5, big, hi5) { /* d5: how far it has blown from the crate; settles on the ground in a lull */
        var X = d5 ? 62 - d5 : S.cx, ph = d5 / 7, c5 = MT.cos(ph), s5 = MT.sin(ph), on = MT.min(1, d5 / 9), Y = lerp(cxY, 57 - (hi5 + 5 * MT.sin(d5 / 9)) * clamp(S.ex * 2.5, 0, 1), on); if (X < -9) return;
        for (var y5 = -4; y5 <= 4; y5++) for (var x5 = -big; x5 <= big; x5++) { var yy5 = MT.round(Y + y5 * (0.35 + 0.65 * MT.abs(c5)) + on * (x5 * 0.3 * s5 + MT.sin(x5 * 0.9 + ph * 2) * 0.8)); if (yy5 >= clipY) px(MT.round(X + x5 * lerp(1, 0.6 + 0.4 * MT.abs(s5), on)), yy5, MT.abs(y5) === 4 || MT.abs(x5) === big ? '#fff0a8' : x5 < y5 - 1 ? '#ffc83c' : x5 < y5 + 1 ? '#fffbe0' : x5 > big - 3 ? '#ffd860' : '#e8983c', a); } }
      foil(S.f2, 3, 8); foil(S.fo, 5, 15);
      /* Kid chases the crate to the edge, trudges back, and pushes the next one out from under the ship */
      var KA = ac(2, 4); if (KA) { if (KA.t < 0.06 || first) { S.kx = first ? 53 : KA.x; S.kd = KA.d; } var psh = tau >= 18.8 && tau < 21.8, kT = tau >= 15 && !psh && tau < 21.8 ? 87 : psh ? S.cx + 8 : S.cx > -9 ? MT.max(8, S.cx + 9) : 60, kq = kT - S.kx, kw = MT.abs(kq) > 0.4, kD = psh ? -1 : kw ? (kq < 0 ? -1 : 1) : tau >= 15 && tau < 21.8 || S.cx > -9 ? -1 : 1; S.kd += clamp(kD - S.kd, -6 * k.dt, 6 * k.dt); if (psh) S.kx = kT; else if (S.kd * kD > 0.4) S.kx += clamp(kq, -13 * k.dt, 15 * k.dt);
      y = 61 - 6 * smooth01(S.kx, 62, 86); hl(MT.round(S.kx) - 2, MT.round(y) + 1, 5, P.sh, a); q = S.cx > -9 && !dock; who(P, 2, S.kx, y - (kw && !psh ? MT.abs(MT.sin(S.kx * 0.6)) * 1.5 : 0), q ? 'up' : psh || !kw ? 'hold' : '', kw || psh ? S.kx * 1.2 : 0, S.kd < 0, a, null, S.kd < 0 ? 0.2 * S.ex : 0.45 * S.ex, MT.abs(S.kd) < 0.5); KA.x = S.kx; KA.y = y; KA.d = S.kd < 0 ? -1 : 1; }
      /* Stout leans into it, Robot waves the ship down */
      if (ac(1, 4)) hl(30, 57, 8, P.sh, a), who(P, 1, 34, 56, S.ex > 0.3 ? 'hold' : '', S.ex > 0.3 ? 1.2 : 0, false, a, null, 0.6 * MT.min(1, blast(34) * 1.4));
      q = MT.sin(t * 3); if (ac(3, 4)) hl(116, 60, 8, P.sh, a), who(P, 3, 120, 59, 'up', 0, true, a, null, 0.18 * S.ex); ease('wn', ac(3, 4) ? 1 : 0, 0.5); if (S.wn > 0.2) [-1, 1].forEach(function (u) { x = MT.round(S.A[3].x) + u * 4; line(x, 50, x + u * MT.round((1 + q) * S.wn), 50 - 4 * S.wn, tau < 15 ? '#ff6a3c' : '#ffc43c', a); glow(x + u, 46, 4, '#ff9a4a', S.wn * 0.6); });
      /* Tall has caught hold of the flagpole and flies out like a second flag */
      if (ac(0, 4)) {
      hv = !tg[4] ? 0 : clamp(S.ex * 1.25 - 0.15, 0, 1) * (0.8 + 0.2 * MT.sin(TAU * t / 2.9)); S.tl = S.tl === undefined ? first ? hv : 0 : S.tl + clamp(hv - S.tl, (tg[4] ? -0.45 : -0.6) * k.dt, 0.45 * k.dt); hv = S.tl;
      /* one jointed figure for every step: stands, leans off the pole, legs trail, streams out flat */
      var qT = 1.45 * smooth01(hv, 0.02, 0.85), qL = 1.5 * smooth01(hv, 0.12, 0.8), wob = MT.sin(t * 5) * hv * hv, hipX = 50 - MT.sin(qT) * 4, hipY = 39 + MT.cos(qT) * 4;
      line(53, 38, 51, 39, '#2ca8b8', a); line(53, 40, 51, 40, '#2ca8b8', a); for (i = 0; i < 4; i++) rect(MT.round(50 - MT.sin(qT) * i) - 1, MT.round(39 + MT.cos(qT) * i), 3, hv > 0.5 ? 2 : 1, '#2ca8b8', a);
      [-1, 1].forEach(function (u) { var spl = u * (1 + 0.12 * MT.sin(qL * 2)); for (var j6 = 0; j6 < 9; j6++) { var d6 = j6 / 2; px(MT.round(hipX - MT.sin(qL) * d6 + MT.cos(qL) * spl), MT.round(hipY + MT.cos(qL) * MT.min(d6, 3.4) + MT.sin(qL) * spl + (d6 > 2 ? wob * (d6 - 2) / 2 * u : 0)), '#2ca8b8', a); } });
      vl(48, 32, 4, '#2ca8b8', a); rect(48, 36, 5, 3, P.wh, a); hl(49, 35, 3, P.wh, a); rect(50, 36, 3, 2, '#ffb43c', a);
      }
      if (S.ex > 0.03) guard(function () { sheet(16, 52, 62); });
    }

    /* ---- partly: the solar panels dim as each shadow slides across them and flash as it leaves; the kid races the freighter's shadow, Stout sunbathes ---- */
    ease('pn', tg[5] && o.tod === 'day' && S.since > 2 ? 1 : 0, 5, 3.5);
    if (S.pn > 0 || ac(1, 5) || ac(2, 5)) {
      a = 1; function shade(x, y) { var u = (x - stX - 8) / 34, v = (y - 48) / 11, d = u * u + v * v; return MT.max(d < 1 && d > 0.3 ? 1 : 0, x > frX - 15 && x < frX + 25 ? 1 : 0); }
      [[9, 55], [22, 57], [35, 55], [48, 57]].forEach(function (p, n) {
        var pn = smooth01(S.pn, n * 0.12, 0.6 + n * 0.12), pu = MT.round(5 * clamp(pn * 2.5, 0, 1)), op = clamp((pn - 0.4) / 0.6, 0, 1); if (pu < 1) return; var hw5 = MT.min(5, MT.round(op * 12)), d1 = 0.55 + 0.25 * MT.sin(t * 0.12), sh5 = shade(p[0], 54), lit = shade(p[0] + 7, 54) !== sh5 || shade(p[0] - 7, 54) !== sh5 ? 1 : 0, hgt = MT.round(5 * op); vl(p[0], p[1] - pu + 1, pu, P.dk, a); hl(p[0] - 1, p[1], 3, P.dk, a);
        for (j = 0; j < hgt; j++) { x = MT.round(p[0] - 5 - d1 * (j - 2) * 1.3); hl(x + 5 - hw5, p[1] - 5 - j, hw5 * 2 + 1, j === hgt - 1 ? '#ffffff' : sh5 ? '#4454a8' : '#2c6cf0', a); if (j < hgt - 1) { px(x + 3, p[1] - 5 - j, sh5 ? '#7080c8' : '#a8d8ff', a); px(x + 7, p[1] - 5 - j, sh5 ? '#7080c8' : '#a8d8ff', a); } } if (lit && !sh5 && op >= 1) glow(p[0], p[1] - 7, 8, '#fff4b0', a * 0.8);
      });
      x = frX + 31; q = ac(2, 5); if (q) { q.x = x; q.y = 61; q.d = 1; } if (q && x > -9 && x < 136) { q = MT.abs(MT.sin(t * 3.2)); hl(MT.round(x) - 2, 62, 5, P.sh, a); who(P, 2, x, 61 - q * 4, 'up', x * 1.3, false, a); }
      /* Stout sets his deckchair down, sits, and lies back; the same backwards when it is time to go */
      if ((q = ac(1, 5))) { q.x = 113; q.y = 61; q.d = 1; if (q.t < 0.6) { who(P, 1, 113, 61, 'up', 0, false, a); chair(108, lerp(50, 59, smooth01(q.t, 0, 0.6)), 0); } else if (q.t < 1.1) { chair(108, 59, (q.t - 0.6) * 2); who(P, 1, 111, 59, 'sit', 0, false, a); } else {rect(108, 59, 12, 1, '#ff6a7c', a); line(118, 58, 121, 54, '#ff6a7c', a); vl(109, 60, 2, P.dk, a); vl(118, 60, 2, P.dk, a); rect(106, 57, 5, 2, P.wh, a); rect(110, 55, 7, 4, '#ff8a3c', a); hl(110, 57, 7, '#ffd89c', a); rect(117, 52, 5, 4, P.wh, a); rect(117, 53, 4, 2, '#5a4c9c', a); if (MT.sin(t * 0.8) > 0) vl(113, 52, 3, '#ff8a3c', a); else hl(112, 54, 4, '#ff8a3c', a); } }
    }

    if (fg > 0.02) relight();
    /* ---- fog: glowing moondust fills the low ground; roofs, mast and lander stand out of it like islands ---- */
    if (fg > 0.02) {
      var fa = C(num3Lab(k, ['#fffaff', '#fff0cc', '#6c9cb0'])), fb2 = C(num3Lab(k, ['#d8d4f0', '#d8b898', '#80b4cc'])), fc2 = C(num3Lab(k, ['#b0acd8', '#7c6468', '#4c84a4'])), hzo = MT.floor(t * 2.2);
      for (x = 0; x < W; x++) { var T0 = 38 + 2.2 * MT.sin(x / 19 + t * 0.13) + 1.2 * MT.sin(x / 8 - t * 0.21); for (y = 32; y < H; y++) { q = (y - T0) / 5; if (q <= 0) continue; var nz = S.hz[(MT.min(63, y) << 8) + ((x + hzo) & 255)], de = (y - 38) / 26; q = fg * MT.min(1, q) * (1 - 0.35 * de); px(x, y, fb2, q * 0.72); if (nz > 0.42) px(x, y, fa, q * MT.min(0.8, (nz - 0.42) * 2.4)); else px(x, y, fc2, q * de * (0.42 - nz) * 1.6); } }
      a = smooth01(S.v[6], 0.3, 0.8); for (i = 0; i < 12; i++) { q = i / 12 * TAU + 0.2; x = MT.round(88 + MT.cos(q) * 24); y = MT.round(52 + MT.sin(q) * 7); j = 0.65 + 0.35 * MT.sin(t * 1.4 - i * 0.52); glow(x, y, 6, '#ffb850', fg * j); rect(x, y, 2, 1, '#fff4c0', fg); } glow(30, 28, 6, '#ff7a5a', fg * (0.4 + 0.3 * MT.sin(t * 1.5))); rect(30, 27, 2, 2, '#ff8a6a', fg);
      [[10, 40], [14, 40], [40, 41], [45, 41]].forEach(function (p) { glow(p[0], p[1], 6, '#ffc060', fg * 0.6); rect(p[0], p[1] - 1, 2, 2, '#fff0b0', fg); });
      for (i = 0; i < (bfr ? 0 : 26 * bh); i++) { var wdh = 1.5 + i * 0.28; for (j = -wdh; j <= wdh; j++) px(fl ? bx - 1 - i : bx + 11 + i, by + 3 + MT.round(j * 0.6), '#fff0a8', a * 0.8 * (1 - i / 26)); } rect(bfr ? bx + 2 : bx, by + 2, bfr ? 7 : 11, 2, '#ff8a4a', a); if (bfr) { rect(bx + 3, by, 2, 2, P.wh, a); rect(bx + 6, by, 2, 2, P.wh, a); rect(bx + 3, by + 2, 1, 1, '#ffffff', a); rect(bx + 7, by + 2, 1, 1, '#ffffff', a); } else { rect(bx + (fl ? 2 : 3), by, 2, 2, P.wh, a); rect(bx + (fl ? 6 : 7), by, 2, 2, P.wh, a); rect(fl ? bx - 1 : bx + 10, by + 2, 2, 2, '#ffffff', a); }
      snap();
      /* a rope party with helmet lamps crosses in front, near and clear */
      if (S.rt === undefined) S.rt = first ? 40 : -1; q = [0, 1, 2, 3].every(function (n) { return !mr(n) || ac(n, 6); }); if (!q) S.rt = -1; else if (S.rt < 0 && fg > 0.55) S.rt = 0; else if (S.rt >= 0) S.rt += k.dt;
      [[3, 0], [0, 13], [2, 25], [1, 37]].forEach(function (p, n) { var A = ac(p[0], 6); if (!A) return; x = S.rt < 0 ? -99 : 50 + (S.rt * 2.6 % 132) - p[1]; if (x < 56 || x > 134) { A.x = -99; return; } q = smooth01(x, 56, 66); A.x = x; A.y = 62; A.d = 1; A.al = q; A.lamp = 1; j = [0, 2, 1][n]; A.rope = n < 3 && ac(j, 6) ? 1 : 0; if (A.rope) line(x - 3, 58, x - 10, 58, '#7c74b0', q); lamp(p[0], x, 62, q); who(P, p[0], x, 62, 'hold', x * 1.15 + n * 1.7, false, q); });
    }

    if (LT && fg > 0.02) { relight(); snap(); }
    /* ---- downpour: a supply drop. Pods fall dead straight on their brakes, thud, and are caught, stacked and chased ---- */
    function pod(x, y, z, n, a, fire) {
      x = MT.round(x); y = MT.round(y); var c1 = ['#ff7a4a', '#ffc43c', '#38b0b8', '#f0709c'][n % 4], w1 = z ? 7 : 4, h1 = z ? 7 : 4;
      if (fire) { for (var f2 = 0; f2 < (z ? 7 : 4); f2++) hl(x + (f2 > 3 ? 2 : 1), y + h1 + f2, w1 - (f2 > 3 ? 4 : 2), f2 < 2 ? '#ffffff' : '#8cecff', a * (1 - f2 / 8)); }
      rect(x + 1, y, w1 - 2, 1, '#ffffff', a); rect(x, y + 1, w1, h1 - 2, '#fff4e4', a); rect(x, y + (z ? 3 : 2), w1, z ? 2 : 1, c1, a); vl(x + w1 - 1, y + 1, h1 - 2, P.dk, a); rect(x + 1, y + h1 - 1, w1 - 2, 1, P.sh, a); if (LT && z) { glow(x + 3, y, 5, '#ffb060', MT.max(DU, NI) * (0.45 + 0.35 * MT.sin(t * 1.6 + n))); px(x + 3, y, '#fff4c0', MT.max(DU, NI)); }
    }
    if (!S.sf) { S.sf = []; for (i = 0; i < 19; i++) S.sf.push({ y: first && tg[7] ? 99 : -15, v: 0, q: 9 }); }
    S.u7 = tg[7] ? 0 : (S.u7 || 0) + k.dt; S.d7 = tg[7] ? first ? 99 : (S.d7 || 0) + k.dt : 0;
    if (S.sf.some(function (p) { return p.y > -15; }) || tg[7]) {
      a = 1;
      /* pods come down one after the other and stay; at the end they light their brakes again and fly home */
      for (i = 0; i < 19; i++) { var fpd = S.sf[i], big7 = i > 9, row = i < 14 ? 0 : i < 17 ? 1 : 2, cc = row === 0 ? i - 10 : row === 1 ? i - 14 : i - 17, gy2 = i % 3 === 1 ? 38 : i % 3 === 2 ? 41 : 45, yl = big7 ? 56 - row * 7 : gy2 - 4; X2 = big7 ? 99 + cc * 7 + row * 3.5 : 58 + ((i + 10) * 5) % 70; if (!big7 && X2 > 76 && X2 < 98) X2 += 22;
        if (tg[7]) { if (S.d7 > (big7 ? 1.5 + (i - 10) * 0.75 : 3 + i * 0.6)) { fpd.v = 0; q = fpd.y; fpd.y = MT.min(yl, fpd.y + (big7 ? 34 : 15) * k.dt); if (q < yl && fpd.y >= yl) fpd.q = 0; } else if (fpd.y < yl) fpd.y = -15; } else if (S.u7 > 0.4 + (18 - i) * 0.2 && fpd.y > -15) { fpd.v += 34 * k.dt; fpd.y = MT.max(-15, fpd.y - fpd.v * k.dt); }
        fpd.q += k.dt; if (W3.strip && fpd.y < yl) continue; if (fpd.y > -15) pod(X2, fpd.y, big7 ? 1 : 0, big7 ? (i - 10) * 3 + row : i + 10, 1, fpd.y < yl); if (fpd.q < 0.9) { q = fpd.q / 0.9; for (j = -3; j <= 3; j++) rect(MT.round(X2 + 2 + j * (1 + q * 2)), MT.round((big7 ? 63 : gy2) - MT.sin(q * PI) * (5 - MT.abs(j))), 2, 1, P.g0, 1 - q); } }
      function stack() { for (var u = 0; u < 9; u++) { var rw = u < 4 ? 0 : u < 7 ? 1 : 2; if (S.sf[u + 10].y > -15) pod(99 + (rw === 0 ? u : rw === 1 ? u - 4 : u - 7) * 7 + rw * 3.5, S.sf[u + 10].y, 1, u * 3 + rw, 1, S.sf[u + 10].y < 56 - rw * 7); } }
      /* three catchers, each with its own way of doing it */
      [[3, 22, 24, 50, 3.4], [1, 60, 26, 62, 4.3], [2, 6, 20, 60, 2.9]].forEach(function (m, n) { function p7(x, y, c7, f7) { A.pods.push([x, y, c7]); pod(x, y, 1, c7, 1, f7); }
        var A = ac(m[0], 7); if (!A) return; A.pods = []; var ct = 10 + n + A.t / m[4], cn = MT.floor(ct), cf = ct - cn, xa = m[1] + m[2] * hsh(cn * 3 + n * 11), xb = m[1] + m[2] * hsh(cn * 3 + 3 + n * 11), xp = m[1] + m[2] * hsh(cn * 3 - 3 + n * 11), trn = cf < 0.08 && cn > 10 + n && (xb < xa) !== (xa < xp), run = smooth01(cf, 0.08, 0.6), X3 = lerp(xa, xb, run), going = cf > 0.08 && cf < 0.6, hd = m[3] - [10, 8, 3][n] - 6, land = 0.82;
        q = 1; A.x = X3; A.y = m[3]; A.d = xb < xa ? -1 : 1; if (cf < 0.3 && cn > 10 + n) { var d7 = cf / 0.3, y7 = n === 2 ? m[3] - 6 : hd - 2 - (n === 1 ? 1 : 0); p7(lerp(xa - (n === 2 ? -1 : 3), 109, d7), lerp(y7, 50, d7) - MT.sin(d7 * PI) * 14, cn - 1 + n, false); } hl(MT.round(X3) - 3, m[3] + 1, 7, P.sh, q);
        if (going) for (i = 0; i < 4; i++) { dp = (t * 2 + i / 4) % 1; aaDisc(X3 - (xb > xa ? 1 : -1) * (3 + dp * 7), m[3] - dp * 3, 0.8 + dp, P.g0, q * (1 - dp) * 0.8); }
        var oops = m[0] === 2; who(P, m[0], X3, m[3], oops && cf > land ? 'sit' : 'up', going ? X3 * 1.1 : 0, xb < xa, q, null, 0, trn); if (m[0] === 1) { rect(MT.round(X3) - 6, m[3] - 14, 13, 1, '#ffd89c', q); vl(MT.round(X3) - 6, m[3] - 15, 1, '#ffd89c', q); vl(MT.round(X3) + 6, m[3] - 15, 1, '#ffd89c', q); hd -= 1; }
        if (cf > 0.35 && cf < land && !W3.strip) p7(xb - 3, lerp(-12, hd - 2, (cf - 0.35) / (land - 0.35)), cn + n, true); else if (cf >= land) p7(xb - 3 + (oops ? 4 : 0), oops ? m[3] - 6 : hd - 2 + MT.round(MT.sin((cf - land) / (1 - land) * PI)), cn + n, false);
      });
      stack();
    }

    /* ---- hail: round pebbles fall slowly, bounce high in the low gravity, ping and pile up ---- */
    ease('hd', tg[8] && S.since > 5 ? 1 : 0, 9); if (!S.hl) { S.hl = []; for (i = 0; i < 28; i++) S.hl.push({ x: hsh(i) * W, y: -60 * hsh(i + 9), vx: 0, vy: 20, l: i % 5, b: 0, z: i % 4 === 0 ? 1 : 0, idle: !(first && tg[8]) }); }
    if (tg[8] || S.hd > 0 || S.hl.some(function (q) { return !q.idle; })) {
      a = 1; var UX = 63, TX = 112, HA = ac(0, 8), HT = ac(3, 8), HL = ac(1, 8); S.tx = HA ? 17 + 7 * MT.sin(HA.t * 0.5) : -50;
      function roof(x, l) { if (x > 5 && x < 24) return 45 - 12 * MT.sqrt(MT.max(0, 1 - MT.pow((x - 14) / 10, 2))); if (x > 34 && x < 51) return 46 - 10 * MT.sqrt(MT.max(0, 1 - MT.pow((x - 42.5) / 8.5, 2))); if (x > 83 && x < 93 && al < 1) return 32; if (l > 1 && HL && MT.abs(x - UX) < 11) return 46; if (HT && l > 2 && MT.abs(x - TX) < 3) return 50; if (l > 2 && MT.abs(x - S.tx) < 3) return 43; return 47 + l * 3.6; }
      [[1, 46, 6], [27, 46, 5], [54, 47, 5], [76, 51, 5], [101, 50, 6], [84, 61, 7], [122, 61, 6]].forEach(function (p, n) { /* drifts of pebbles against walls and legs */
        var hh2 = MT.round((p[2] - 1) * 0.6 * S.hd); for (y = 0; y <= hh2; y++) { q = p[2] - MT.round(y * 1.6); if (S.hd < 0.03) continue; hl(p[0] - q, p[1] - y, q * 2 + 1, '#ffffff', a); for (i = -q; i <= q; i++) if ((i * 2 + y * 3 + 60) % 9 < 2 && y < hh2) px(p[0] + i, p[1] - y, '#8cb0e4', a); } hl(p[0] - p[2] + 1, p[1] + 1, p[2] * 2, P.sh, MT.min(1, S.hd * 5) * 0.8); });
      for (i = 0; i < 28; i++) { q = S.hl[i]; if (q.idle) { if (tg[8] && S.pr[8] * 28 > i) { q.idle = false; q.x = hsh(i * 3 + t) * W; q.y = -4 - 40 * hsh(t + i); q.vx = 0; q.vy = 22; q.b = 0; q.s = 0; } continue; } q.vy += 34 * k.dt; q.x += q.vx * k.dt; q.y += q.vy * k.dt; var rf = roof(q.x, q.l); if (q.y > rf + 7) rf = 47 + q.l * 3.6; /* passes in front of what it fell beside */
        if (q.s) { q.s -= k.dt; q.y = rf; q.vy = q.vx = 0; if (q.s <= 0) { q.s = 0; q.x = hsh(i * 3 + t) * W; q.y = -4 - 30 * hsh(t + i); q.vy = 22; q.b = 0; if (!tg[8]) q.idle = true; continue; } } else if (q.y > rf && q.vy > 0) { if (q.b > 3) { q.s = 0.5; q.y = rf; continue; } q.b++; var sl0 = roof(q.x + 1, q.l) - roof(q.x - 1, q.l); q.y = rf; q.vy *= -(q.b === 1 ? 0.62 : 0.55); q.vx += clamp(sl0, -2, 2) * 7 + (hsh(i + t) - 0.5) * 12; q.pg = 0.3; } if (q.pg > 0) { q.pg -= k.dt; if (!q.z) ring(MT.round(q.x), MT.round(rf), 2, '#ffffff', a * q.pg * 2); } if (W3.strip && q.b === 0) continue; var hy2 = MT.round(q.y) - 2, hx3 = MT.round(q.x), sz = q.z ? 5 : 3, sa = a * softZ(hx3, hy2); if (q.s) { /* sinks into the dust it kicks up */ j = MT.round((1 - q.s / 0.5) * sz); if (j < sz) rect(hx3, hy2 + 3 - sz + j, sz, sz - j, '#ffffff', sa); for (j = -2; j < 3; j++) rect(hx3 + 1 + MT.round(j * (2.4 - q.s * 2)), hy2 + 2 - (j & 1), 2, 1, P.g2, sa * q.s * 1.8); } else if (q.y > -4) { if (sz < 4) { rect(hx3, hy2, 3, 3, '#ffffff', sa); hl(hx3 + 1, hy2 + 2, 2, '#84aae0', sa); } else { rect(hx3 + 1, hy2 + 3 - sz, sz - 2, sz, '#ffffff', sa); rect(hx3, hy2 + 4 - sz, sz, sz - 2, '#ffffff', sa); hl(hx3 + 1, hy2 + 2, sz - 2, '#84aae0', sa); px(hx3 + 4, hy2 + 1, '#84aae0', sa); hl(hx3 + 1, hy2 + 1, 3, '#cfe0f8', sa); } } }
      /* Slim and Stout hold a cargo lid overhead with the Kid between them; Robot does not mind; Tall hurries up and down with his arms over his helmet */
      if (HL) hl(UX - 11, 61, 23, P.sh, a); if (ac(2, 8)) who(P, 2, UX, 60, MT.sin(t * 1.3) > 0.5 ? 'up' : '', 0, false, a); if (ac(4, 8)) who(P, 4, UX - 7, 60, 'up', 0, false, a); if (HL) { who(P, 1, UX + 7, 60, 'up', 0, true, a); lid(UX + 7, 60); if (LT) { q = MT.max(DU, NI) * S.lt; glow(UX, 52, 12, '#ffc060', q * 0.8); rect(UX - 1, 50, 2, 2, '#ffeeb0', q); } }
      if (HT) { hl(TX - 4, 59, 9, P.sh, a); who(P, 3, TX, 58, MT.sin(t * 0.7) > 0 ? 'out' : '', 0, true, a); }
      if (HA) { q = MT.cos(HA.t * 0.5); HA.x = S.tx; HA.y = 54; HA.d = q < 0 ? -1 : 1; hl(MT.round(S.tx) - 3, 55, 6, P.sh, a); who(P, 0, S.tx, 54, 'up', S.tx * 1.1, q < 0, a, null, 0, MT.abs(q) < 0.12); }
    }

    /* ---- sleet: ice mining. A dumper brings dirty ice, the crew shovels it into the melter and the tank fills ---- */
    function mxq(m) { return m < 0.32 ? lerp(-26, 66, smooth01(m, 0, 0.27)) + (m > 0.2 ? 3 * MT.max(0, MT.sin((m - 0.2) / 0.12 * PI)) : 0) : m < 0.5 ? 66 : lerp(66, -40, smooth01(m, 0.5, 0.8)); }
    if (S.mOn === undefined) { S.mOn = !!(first && tg[9]); S.mq = 0.35; S.ld = true; S.hp = S.mOn ? 12 : 0; S.hm = 0; S.bl = -1; }
    if (!S.mOn && tg[9] && ac(3, 9)) { S.mOn = true; S.mq = 0; S.ld = true; }
    if (S.mOn) { S.mq += k.dt / 17; if (!tg[9] && S.mq < 0.36) { q = mxq(S.mq); var lo = 0.5, hi9 = 0.8; for (i = 0; i < 14; i++) { j = (lo + hi9) / 2; if (mxq(j) > q) lo = j; else hi9 = j; } S.mq = lo; } if (S.mq > 0.42 && S.mq < 0.5) { S.ld = false; S.hp = MT.min(12, S.hp + 12 * k.dt); S.hm = MT.max(0, S.hm - k.dt); } if (S.mq > 0.81 && !tg[9]) S.mOn = false; if (S.mq >= 1) { S.mq -= 1; S.ld = true; } }
    if (!tg[9] && S.hp > 0 && S.since > 3) { S.hm += k.dt / 10; if (S.hm >= 1) S.hp = S.hm = 0; } /* what is left melts into the ground */
    ease('tk', tg[9] && S.since > 1 ? 1 : 0, 4.5); if (S.lv === undefined) S.lv = first ? 1 : 0; if (tg[9] && S.hp > 0) S.lv = MT.min(1, S.lv + k.dt / 14); if (S.tk <= 0) S.lv = 0;
    if (tg[9] || S.tk > 0 || S.mOn || S.hp > 0 || S.bl >= 0) {
      a = 1; var IC = ['#c4d8ec', '#98acc8', '#8c7870', '#dcecf8'], mq = S.mOn ? S.mq : 0.9, tnk = S.lv, SA = ac(1, 9), TA = ac(0, 9);
      function lump(x, y, n, z, al, gy) { x = MT.round(x); y = MT.round(y); gy = gy || 64; if (y >= gy) return; rect(x, y, z + 1, MT.min(z, gy - y), IC[n % 4], al); px(x, y, '#f0f8ff', al); if (y + z <= gy) hl(x + 1, y + z - 1, z, n % 3 ? '#74809c' : '#6c5c60', al); }
      /* melter: a clear tank on a heater, water rising as lumps go in */
      var TXm = 109 + MT.round(28 * (1 - smooth01(S.tk, 0, 1))), lev = MT.round(lerp(1, 4 + 11 * (0.86 + 0.14 * MT.sin(t * 0.25)), tnk)), tnf = MT.floor(tnk * 4); if (S.tk > 0) { rect(TXm - 1, 38, 3, 2, P.wh, a); rect(TXm + 13, 38, 3, 2, P.wh, a); rect(TXm - 1, 57, 17, 4, P.dk, a); glow(TXm + 7, 58, 10, '#ff8a3c', a * 0.7); if (LT) { cast(TXm - 1, 17, 61, 14); q = MT.max(DU, NI) * S.lt; glow(TXm - 2, 44, 20, '#fff0c0', q * 0.75); rect(TXm - 3, 37, 3, 2, '#fffbe4', q); S.LM[(MT.min(127, TXm - 3)) + 37 * W] = 9; } for (i = 0; i < 4; i++) rect(TXm + 1 + i * 4, 58, 2, 2, MT.sin(t * 2 + i) > 0 ? '#ffc060' : '#ff8a3c', a); rect(TXm, 40, 15, 17, '#dcecf8', a * 0.45);
      rect(TXm, 57 - lev, 15, lev, '#4c9cd8', a * 0.9); for (x = 0; x < 15; x++) px(TXm + x, 57 - lev + (MT.sin(x * 0.8 + t * 2.4) > 0.3 ? 0 : 1), '#c8f0ff', a); for (i = 0; i < MT.min(3, tnf); i++) lump(TXm + 1 + i * 5, 55 - lev + MT.sin(t * 1.3 + i * 2), i, 3, a); for (i = 0; i < 5; i++) { dp = (t * 0.45 + i / 5) % 1; px(TXm + 2 + i * 2.6, 56 - dp * (lev - 3), '#e8faff', a * (1 - dp * 0.5)); } vl(TXm, 40, 17, '#ffffff', a); vl(TXm + 14, 40, 17, P.md, a); vl(TXm + 2, 42, 7, '#ffffff', a * 0.7); if (S.tk < 1) for (i = 0; i < 4; i++) rect(TXm + ((i * 4 + TXm * 3) % 16 + 16) % 16, 60, 2, 1, '#b8b4d8', a); }
      /* Tall brings a block in from the left, slips on the slick, and the block slides on to the heap without him; he goes for another */
      if (TA) {
        dp = TA.t % 26; x = dp < 9.5 ? lerp(-9, 66, dp / 9.5) : dp < 14.6 ? lerp(66, 73, smooth01(dp, 9.5, 11)) : lerp(73, -9, clamp((dp - 14.6) / 10.4, 0, 1)); y = dp > 9.5 && dp < 10.3 ? MT.round(4 * MT.sin((dp - 9.5) / 0.8 * PI)) : 0; TA.x = x; TA.y = 49; TA.d = dp >= 14.6 ? -1 : 1; TA.blk = dp < 9.5;
        who(P, 0, x, 49 - y, dp < 9.5 ? 'hold' : dp < 9.9 ? 'out' : dp < 13.8 ? 'sit' : dp < 14.6 ? 'out' : '', dp > 9.5 && dp < 14.6 ? 1.2 : x * 1.1, dp >= 14.6, a, null, dp > 9.5 && dp < 9.9 ? -0.2 : dp > 13.8 && dp < 14.2 ? 0.3 : 0, dp > 14.2 && dp < 14.8);
        if (dp < 9.5) lump(x + 4, 41, 3, 4, a); else if (dp < 9.6 && S.bl < 0) S.bl = 0;
      }
      if (S.bl >= 0) { S.bl += k.dt; q = smooth01(S.bl, 0.2, 4.1); lump(lerp(70, 93, q), (S.bl < 0.5 ? lerp(41, 46, S.bl / 0.5) : lerp(46, 56, smooth01(q, 0.15, 1))) + MT.max(0, S.bl - 5) * 1.5, 3, 4, a, S.bl > 5 ? 61 : 64); if (S.bl > 9) S.bl = -1; }
      /* the dumper: skip in front, Robot at the wheel; it slides a little too far, tips, backs away */
      var mx5 = S.mOn ? mxq(mq) : -99, tip = smooth01(mq, 0.34, 0.4) * (1 - smooth01(mq, 0.46, 0.51)), full5 = mq < 0.38, mvg = mq < 0.3 || mq > 0.5 && mq < 0.8, my5 = MT.round(54 + 8 * smooth01(mx5 + 8, 34, 66)) - (mvg && MT.sin(t * 9) > 0.5 ? 1 : 0); mx5 = MT.round(mx5);
      if (mx5 > -30) {
        hl(mx5 - 12, my5 + 1, 26, P.sh, a); who(P, 3, mx5 - 7, my5 - 5, 'hold', 0, false, a); rect(mx5 - 13, my5 - 8, 14, 5, '#ffb43c', a); rect(mx5 - 13, my5 - 8, 14, 1, '#ffe08c', a); rect(mx5 - 13, my5 - 5, 14, 1, '#c87840', a); rect(mx5 - 14, my5 - 11, 2, 5, '#c87840', a); rect(mx5, my5 - 4, 8, 2, P.dk, a);
        for (x = 0; x < 14; x++) { y = my5 - 11 + MT.round(tip * (x - 3) * 0.75); j = x < 2 || x > 11 ? 5 : 7; vl(mx5 + 1 + x, y, j, x % 4 === 1 ? '#d8603c' : '#ff7a4a', a); px(mx5 + 1 + x, y, '#ffb890', a); }
        for (i = 0; i < 6; i++) if (mq < 0.36 + i * 0.007 || mq > 0.5 && S.ld) lump(mx5 + 2 + (i < 4 ? i * 3 : (i - 4) * 4 + 3), my5 - 13 - (i < 4 ? 0 : 3) + tip * i * 1.5, i, 3, a);
        [-9, 7].forEach(function (u) { aaDisc(mx5 + u, my5 - 2, 3, '#4c4478', a); rect(MT.round(mx5 + u - 0.5 + 1.2 * MT.cos(mx5 / 3)), MT.round(my5 - 2.5 + 1.2 * MT.sin(mx5 / 3)), 2, 2, '#b8b4d8', a); });
        if (mq > 0.36 && mq < 0.5) for (i = 0; i < 9; i++) { dp = clamp((mq - 0.36 - i * 0.007) / 0.07, 0, 1); if (dp > 0 && dp < 1) lump(lerp(i < 6 ? mx5 + 2 + (i < 4 ? i * 3 : (i - 4) * 4 + 3) : mx5 + 8, 86 + i * 1.8, dp), lerp(i < 6 ? my5 - 13 - (i < 4 ? 0 : 3) + tip * i * 1.5 : my5 - 7, 58, dp) - MT.sin(dp * PI) * 5, i, 3, a); }
        if (mvg && full5) for (i = 0; i < 5; i++) { dp = (t * 1.1 + i / 5) % 1; rect(MT.round(mx5 + 2 - dp * (10 + i * 2)), MT.round(my5 - 13 - MT.sin(dp * PI) * 5 + dp * dp * 13), 2, i % 2 + 1, IC[i % 4], a * (1 - dp * 0.3)); }
        if (mvg || mq > 0.2 && mq < 0.33) for (i = 0; i < 6; i++) { dp = (t * 1.6 + i / 6) % 1; q = mq < 0.4 ? -1 : 1; rect(MT.round(mx5 + (q < 0 ? -12 : 12) + q * dp * 9), MT.round(my5 - MT.sin(dp * PI) * 4), 2, 1, i % 2 ? '#d8e8f4' : '#8c7470', a * (1 - dp)); }
      }
      /* heap of ice in front of the pad; it hides whatever lands in it */
      for (i = 0; i < 12; i++) { j = i < 6 ? 0 : i < 10 ? 1 : 2; if (i < MT.floor(S.hp)) lump(84 + (j === 0 ? i : j === 1 ? i - 5.4 : i - 8.8) * 3.4, 60 - j * 3 + S.hm * 11, i, 3, a, 63); }
      /* Stout digs, swings round, throws; Kid cheers each splash */
      if (SA) { if (S.hp < 6) { S.sq0 = SA.t; who(P, 1, 103, 62, '', 0, true, a); } var sq = ((SA.t - (S.sq0 || 0)) / 3.4) % 1, sn = MT.floor((SA.t - (S.sq0 || 0)) / 3.4), dig = sq < 0.34, tr5 = sq >= 0.34 && sq < 0.46 || sq > 0.9; SA.fl = null; if (S.hp >= 6) who(P, 1, 103, 62, tr5 ? '' : 'hold', 0, dig, a, null, dig ? 0.25 : 0, tr5);
      if (S.hp < 6) shovel(103, 62); else if (dig) { q = sq > 0.2 ? 1 : 0; line(100, 58, 95, 61 - q * 2, '#e8e4ff', a); rect(94, 60 - q * 2, 2, 2, '#e8e4ff', a); if (q) lump(93, 56, sn, 3, a); } else if (tr5) { line(100, 59, 101, 52, '#e8e4ff', a); rect(100, 50, 3, 2, '#e8e4ff', a); if (sq < 0.5) lump(100, 47, sn, 3, a); } else { q = sq < 0.72 ? 51 : 56; line(106, 57, 109, q, '#e8e4ff', a); }
      if (S.hp < 6) ; else if (sq >= 0.46 && sq < 0.86) { dp = (sq - 0.46) / 0.4; SA.fl = [lerp(106, TXm + 6, dp), lerp(48, 55 - lev, dp) - MT.sin(dp * PI) * 15, sn]; lump(SA.fl[0], SA.fl[1], sn, 3, a); } else if (sq >= 0.86) { dp = (sq - 0.86) / 0.14; [-1, 1].forEach(function (u) { rect(MT.round(TXm + 7 + u * (1 + dp * 4)), MT.round(56 - lev - MT.sin(dp * PI) * 4), 1, 2, '#e8faff', a * (1 - dp * 0.6)); }); } }
      if (ac(2, 9)) who(P, 2, 103, 47, SA && S.hp >= 6 && (sq > 0.85 || sq < 0.15) ? 'up' : '', 0, false, a);
    }

    /* ---- crew on the move, and loose things ---- */
    function board(x, y) { /* Stout's list of hulls */ x = MT.round(x) + 5; y = MT.round(y) - 8; var h = MT.min(4, WC - y); if (h <= 0) return; rect(x, y, 3, h, '#ffffff'); if (h > 1) px(x + 1, y, '#ff8a3c'); if (h > 2) hl(x + (MT.floor(t * 0.7) % 2), y + 2, 2, '#8c94c8'); }
    function shovel(x, y) { x = MT.round(x); y = MT.round(y); for (var u = y - 9; u < y; u++) if (u < WC) px(x - 4, u, '#e8e4ff'); if (y - 11 < WC) rect(x - 5, y - 11, 3, 2, '#e8e4ff'); }
    function lid(x, y) { S.lo = clamp((S.lo || 0) + (ac(1, 8) ? 1 : -1) * k.dt / 0.7, 0, 1); if (first) S.lo = 1; x = MT.round(x - 7 * smooth01(S.lo, 0, 1)); y = MT.round(y) - 13 - (ac(1, 8) && MT.sin(t * 5.1) > 0.9 ? 1 : 0); rect(x - 12, y, 25, 3, '#ff8a3c'); hl(x - 12, y, 25, '#ffd0a0'); hl(x - 12, y + 3, 25, '#b8584c'); for (var u = -9; u < 12; u += 6) rect(x + u, y + 1, 2, 1, '#fff0d8'); }
    function chair(x, y, op) { x = MT.round(x); y = MT.round(y); rect(x, y, 12, 1, '#ff6a7c'); line(x + 10, y - 1, MT.round(x + 10 + 3 * op), MT.round(y - 1 - 4 * op), '#ff6a7c'); if (op > 0.3) { vl(x + 1, y + 1, 2, P.dk); vl(x + 10, y + 1, 2, P.dk); } }
    function lamp(n, x, y, al) { var hy = y - [9, 6, 5, 6][n], u, v; for (u = 0; u < 11; u++) { v = 1 + u * 0.32; vl(MT.round(x + 3 + u), MT.round(hy - v / 2 + u * 0.25), MT.round(v), '#fff0b0', al * 0.75 * (1 - u / 11)); } glow(x + 2, hy, 4, '#fff0b0', al * 0.7); rect(MT.round(x + 2), hy - 1, 2, 1, '#ffffff', al); }
    [0, 1, 2, 3, 4].filter(function (n) { return S.A[n].st !== 'act' && S.A[n].st !== 'in'; }).sort(function (p, q) { return S.A[p].y - S.A[q].y; }).forEach(function (n) {
      var A = S.A[n], st = A.st === 'walk', hop = st && A.pz <= 0 ? MT.abs(MT.sin(A.w)) * 1.4 : 0, y1 = A.y - hop; WC = st ? 99 : 51; if (st) hl(MT.round(A.x) - 2, MT.round(A.y) + 1, 5, P.sh);
      if (A.rope > 0) line(A.x - 3, A.y - 4, A.x - 3 - 7 * A.rope, A.y - 4, '#7c74b0', A.al); if (A.lamp > 0 && A.d > 0) lamp(n, A.x, MT.round(y1), A.lamp * A.al);
      who(P, n, A.x, y1, A.l === 'lid' || A.l === 'chair' || A.l === 'tray' ? 'up' : A.l ? 'hold' : '', st && A.pz <= 0 ? A.w * 2 : 0, A.d < 0, A.al, null, 0, MT.abs(A.d) < 0.5 || A.pz > 0);
      if (A.l === 'board') board(A.x * 1, y1); else if (A.l === 'shovel') shovel(A.x, y1); else if (A.l === 'lid') lid(A.x, y1); else if (A.l === 'chair') chair(A.x - 5, y1 - 11, 0); else if (A.l === 'tray') { rect(MT.round(A.x) - 6, MT.round(y1) - 14, 13, 1, '#ffd89c'); vl(MT.round(A.x) - 6, MT.round(y1) - 15, 1, '#ffd89c'); vl(MT.round(A.x) + 6, MT.round(y1) - 15, 1, '#ffd89c'); } else if (A.l === 'block') { q = MT.round(y1) - 8; j = MT.min(4, WC - q); if (j > 0) { rect(MT.round(A.x) + (A.d < 0 ? -8 : 4), q, 5, j, '#dcecf8'); hl(MT.round(A.x) + (A.d < 0 ? -8 : 4), q + j - 1, 5, '#8c7870'); } }
      WC = 99;
    });
    for (i = S.fly.length - 1; i >= 0; i--) { q = S.fly[i]; if (q.k === 'pod') { q.v += 34 * k.dt; q.y -= q.v * k.dt; pod(q.x, q.y, 1, q.n, 1, true); if (q.y < -15) S.fly.splice(i, 1); } else { q.v += 40 * k.dt; q.y += q.v * k.dt; j = MT.min(3, q.g - MT.round(q.y)); if (j > 0) { rect(MT.round(q.x) - 1, MT.round(q.y), 3, j, q.k === 'ice' ? '#c4d8ec' : '#ffffff'); } else S.fly.splice(i, 1); } }

    relight();
    /* ---- lightning: base dark and still; the crew has climbed the near ridge and sits watching ---- */
    ease('rg', tg[10] && S.since > 1 ? 1 : S.LB.some(Boolean) ? S.rg || 0 : 0, 5);
    if (lg > 0.02 || S.rg > 0) {
      ln = MT.floor(t / 7); var fcl = fc[ln % 3], rk = mix(num3Lab(k, ['#3c2484', '#1c1038', '#1a1240']), fcl, FL * 0.06), rim = mix(num3Lab(k, ['#f4d8ff', '#e0a8e8', '#a078d8']), fcl, FL * 0.8), sk = num3Lab(k, ['#28146c', '#0c0618', '#080418']);
      for (y = 35; y < 62; y++) { q = FL * 0.36 * (1 - (y - 35) / 27); if (q > 0.02) hl(0, y, W, fcl, q); }
      var up2 = MT.round(17 * (1 - smooth01(S.rg, 0, 1))); function rg(x) { return MT.round(62 - 11 * smooth01(x, 0, 18) * (1 - smooth01(x, 74, 92)) + 0.8 * MT.sin(x / 7)) + up2; } if (S.rg > 0) for (x = 0; x < W; x++) { y = rg(x); if (y < H) { vl(x, y, H - y, rk); px(x, y, rim, 0.75); } }
      /* seen from behind: helmet, neck, shoulders, pack, arms clear of the body, two legs */
      function back(n, x, hr, sw2, th, lh, pw, ph, col, al3) { /* they climb up from behind the ridge */
        var br2 = MT.sin(t * 0.8 + n * 1.9) > 0.3 ? 1 : 0, y0 = rg(x) + MT.round(30 * (1 - S.LB[n]) - (S.LB[n] < 1 ? MT.abs(MT.sin(S.LB[n] * 12)) : 0)), ty = y0 - lh - th, u, v, hy3 = ty - hr * 2 - 1 + br2, cc = mix(col, sk, 0.35);
        rect(x - sw2 + 1, y0 - lh, MT.max(2, sw2 - 1), lh, sk, al3); rect(x + sw2 - MT.max(2, sw2 - 1), y0 - lh, MT.max(2, sw2 - 1), lh, sk, al3);
        hl(x - sw2 + 1, ty + br2, sw2 * 2 - 1, sk, al3); rect(x - sw2, ty + 1 + br2, sw2 * 2 + 1, th - 1 - br2, sk, al3); px(x - sw2, ty + 1 + br2, rim, al3); px(x + sw2, ty + 1 + br2, rim, al3); hl(x - 1, ty - 1 + br2, 3, sk, al3);
        if (n === 3) { rect(x - hr, hy3 + 1, hr * 2 + 1, hr * 2 - 1, sk, al3); hl(x - hr, hy3 + 1, hr * 2 + 1, rim, al3); vl(x, hy3 - 2, 3, sk, al3); rect(x, hy3 - 4, 2, 2, mix('#ffb43c', fcl, FL), al3); }
        else for (v = -hr; v <= hr; v++) { u = MT.round(MT.sqrt((hr + 0.15) * (hr + 0.15) - v * v)); hl(x - u, hy3 + hr + v, u * 2 + 1, sk, al3); if (v <= 0) { var u2 = v > -hr ? MT.round(MT.sqrt((hr + 0.15) * (hr + 0.15) - (v - 1) * (v - 1)) || 0) : -1; px(x - u, hy3 + hr + v, rim, al3); px(x + u, hy3 + hr + v, rim, al3); if (v === -hr) hl(x - u, hy3, u * 2 + 1, rim, al3); else if (u2 > 0 && u2 < u - 1) { hl(x - u, hy3 + hr + v, u - u2, rim, al3); hl(x + u2 + 1, hy3 + hr + v, u - u2, rim, al3); } } }
        rect(x - pw, ty + 1 + br2, pw * 2 + 1, ph, cc, al3); hl(x - pw, ty + 1 + br2, pw * 2 + 1, mix(cc, rim, 0.55), al3); return ty + br2;
      }
      function arm(x0, y0, x1, y1, al3) { line(x0, y0, x1, y1, sk, al3); line(x0, y0 + 1, x1, y1 + 1, sk, al3); }
      var ga = function () { return 1; }, sy2;
      if (S.LB[3] > 0) { sy2 = back(3, 17, 3, 3, 5, 2, 2, 3, '#f4c43c', ga(0)); vl(13, sy2 + 2, 4, sk, ga(0)); vl(21, sy2 + 2, 4, sk, ga(0)); }
      if (S.LB[1] > 0) { sy2 = back(1, 33, 3, 5, 6, 3, 3, 4, '#ff8a3c', ga(1)); vl(27, sy2 + 2, 5, sk, ga(1)); vl(39, sy2 + 2, 5, sk, ga(1)); }
      if (S.LB[4] > 0) { sy2 = back(4, 46, 2, 2, 5, 5, 1, 4, '#a888ff', ga(2)); arm(43, sy2 + 1, 38, sy2 - 6 - MT.round(FL), ga(2)); line(43, sy2, 38, sy2 - 7 - MT.round(FL), rim, ga(2)); vl(49, sy2 + 2, 4, sk, ga(2));  }
      if (S.LB[2] > 0) { sy2 = back(2, 71, 3, 2, 3, 2, 1, 2, '#ff70a0', ga(4)); vl(74, sy2 + 1, 2, sk, ga(4)); }
      if (S.LB[0] > 0) { sy2 = back(0, 61, 3, 3, 7, 6, 2, 5, '#34c0d0', ga(3)); vl(57, sy2 + 2, 5, sk, ga(3)); line(58, sy2 - 1, 57, sy2 - 9, sk, ga(3)); rect(56, sy2 - 11, 2, 2, '#ffb43c', ga(3));  /* Tall, one arm round the Kid */
      if (S.LB[2] >= 1 && S.LB[0] >= 1) { q = ga(4); arm(64, sy2 + 1, 68, rg(71) - 5, q); arm(68, rg(71) - 5, 73, rg(71) - 4, q); line(64, sy2, 68, rg(71) - 6, rim, q); hl(68, rg(71) - 6, 5, rim, q * 0.8); } else { vl(65, sy2 + 2, 5, sk); } }
      if (S.LB.some(function (b) { return b > 0 && b < 1; })) for (x = 0; x < W; x++) { y = rg(x); if (y < H) { vl(x, y, H - y, rk); px(x, y, rim, 0.75); } } /* the ridge hides whoever is climbing up or down behind it */
  /* a lantern stands on the ridge between them after dark */
      if (LP > 0.05 && S.rg >= 1 && S.LB[0] >= 1) { y = rg(52); glow0(52, y - 3, 26, '#ff9c50', LP * (1 - 0.6 * FL) * 0.6); glow(52, y - 2, 11, '#ffc470', LP * (1 - 0.6 * FL) * 0.9); rect(51, y - 3, 3, 3, '#ffdc8a', LP); hl(51, y - 4, 3, '#0c0618', LP); }
    }

    snap();
    /* cloudy: Tall guides the convoy in with two light wands, Stout ticks off hulls, Kid, Slim and Robot look up and wave */
    if (tg[0] || S.wd0 > 0 || ac(0, 0)) ease('wd0', ac(0, 0) && tg[0] ? 1 : 0, 0.6, 0.25);
    [4, 2, 3, 1, 0].forEach(function (m) {
      var A = ac(m, 0), R0 = MR[0][m]; if (!A) return; var hop = m === 2 ? MT.pow(MT.max(0, MT.sin(A.t * 1.3)), 2) * 3 * MT.min(1, A.t * 0.7) : 0, yF = R0.y - hop; hl(R0.x - 2, R0.y + 1, 5, P.sh, 0.7);
      if (m === 0) { who(P, 0, R0.x, R0.y, 'up', 0, false, 1, null, 0, true); q = smooth01(MT.sin(t * 1.15), -0.8, 0.8); [-1, 1].forEach(function (u) { var wx = R0.x + (u < 0 ? -2 : 2), wy = R0.y - 7, dx5 = (u < 0 ? lerp(-5, 2, q) - 1 : lerp(-2, 5, q) + 1) * S.wd0, dy5 = -6 * S.wd0; guard(function () { line(wx, wy, wx + dx5, wy + dy5, '#58e8c0'); line(wx, wy - 1, wx + dx5, wy + dy5 - 1, '#d8fff0'); }); glow(wx + dx5, wy + dy5, 4, '#70f0d0', 0.6 * S.wd0); }); }
      else if (m === 1) { who(P, 1, R0.x, R0.y, 'hold', 0, false); board(R0.x, R0.y); }
      else who(P, m, R0.x, yF, (m === 2 ? MT.sin(A.t * 1.3) > -0.4 : m === 4 ? MT.sin(A.t * 0.9 + 1) > 0 : MT.sin(A.t * 0.7) > 0.5) ? 'up' : '', 0, m !== 4);
    });

    /* ice day: a snowman in a helmet, two builders, a snowball game */
    if (tg[2] || S.grow > 0 || ac(0, 2) || ac(2, 2) || ac(3, 2) || S.mb) {
      keepA = ic; ic = 1; if (ac(1, 2)) S.grow = tg[2] ? MT.min(1, S.grow + k.dt / 26) : MT.max(0, MT.min(S.grow, 0.975) - k.dt / 9);
      var gr = S.grow, sx = 116, sy = 60, bl = num3Lab(k, ['#7ca8dc', '#a080c4', '#5080c4']);
      /* Stout rolls the first ball in from the right, then fetches the middle and the head and lifts them on; no part grows */
      var g5 = gr, X6, bX = sx, p6 = '', f6 = true, m6 = false, y6 = 61, b2 = [sx, sy - 11], b3 = [sx, sy - 17]; function tr6(c6) { m6 = m6 || MT.abs(g5 - c6) < 0.012; }
      if (g5 < 0.22) { bX = lerp(140, sx, g5 / 0.22); X6 = bX + 10; p6 = 'hold'; } else if (g5 < 0.32) { X6 = lerp(126, 140, smooth01(g5, 0.23, 0.32)); f6 = false; } else if (g5 < 0.46) { X6 = lerp(140, 127, (g5 - 0.32) / 0.14); p6 = 'up'; } else if (g5 < 0.53) { X6 = 127; p6 = 'up'; } else if (g5 < 0.62) { X6 = lerp(127, 140, smooth01(g5, 0.54, 0.62)); f6 = false; } else if (g5 < 0.75) { X6 = lerp(140, 127, (g5 - 0.62) / 0.13); p6 = 'up'; } else if (g5 < 0.82) { X6 = 127; p6 = 'up'; } else if (g5 < 0.97) { X6 = lerp(127, sx - 13, (g5 - 0.82) / 0.15); y6 = 63; } else { X6 = sx - 13; y6 = 61 + MT.round(2 * (1 - smooth01(g5, 0.97, 0.99))); f6 = false; if (g5 >= 1) p6 = MT.sin(t * 1.1) > 0 ? 'hold' : 'up'; }
      tr6(0.225); tr6(0.535); tr6(0.975);
      if (g5 < 0.46) b2 = [X6, 48.5]; else if (g5 < 0.52) { q = (g5 - 0.46) / 0.06; b2 = [lerp(127, sx, q), lerp(48.5, sy - 11, q) - MT.sin(q * PI) * 4]; } if (g5 < 0.75) b3 = [X6, 49]; else if (g5 < 0.81) { q = (g5 - 0.75) / 0.06; b3 = [lerp(127, sx, q), lerp(49, sy - 17, q) - MT.sin(q * PI) * 4]; }
      if (g5 > 0) { if (!tg[2]) f6 = !f6; if (ac(1, 2)) { S.A[1].x = X6; S.A[1].y = y6; S.A[1].d = f6 ? -1 : 1; }
      ell(bX - 4, sy + 1, 9, 1.6, P.sh, ic * 0.7); aaDisc(bX, sy - 4, 5, bl, ic); aaDisc(bX - 0.8, sy - 4.7, 4, '#ffffff', ic); if (g5 < 0.22) rect(MT.round(bX + 2.6 * MT.cos(bX / 5)), MT.round(sy - 4 + 2.6 * MT.sin(bX / 5)), 2, 1, bl, ic);
      if (g5 > 0.32) { x = b2[0]; y = b2[1]; aaDisc(x, y, 3.8, bl, ic); aaDisc(x - 0.7, y - 0.6, 3, '#ffffff', ic); px(x, y - 1, '#4a4a8c', ic); px(x, y + 1, '#4a4a8c', ic); line(x - 4, y - 1, x - 7, y - 4, '#8c5a78', ic); line(x + 4, y - 1, x + 7, y - 3, '#8c5a78', ic); }
      if (g5 > 0.62) { x = MT.round(b3[0]); y = MT.round(b3[1]); aaDisc(x, y, 3, '#ffffff', ic); px(x - 1, y, '#3a3a7c', ic); px(x + 1, y, '#3a3a7c', ic); rect(x, y + 1, 2, 1, '#ff8a3a', ic); ring(x, y, 4, '#ffb648', ic); vl(x + 4, y - 6, 4, '#ff7a4a', ic); px(x + 4, y - 7, '#ff5a4a', ic * (0.5 + 0.5 * MT.sin(t * 1.6))); hl(x - 3, y + 4, 7, '#ff6a5a', ic); hl(x - 3, y + 5, 2, '#ff6a5a', ic); }
        if (g5 >= 1) { cast(112, 9, 62, 17); ease('sl', o.tod !== 'day' && tg[2] ? 1 : 0, 1.5); if (S.sl > 0) { q = MT.round(4 * (1 - S.sl)); glow(108, 56, 14, '#ffb450', S.sl * 0.9); vl(108, 53, 2 - (q >> 1), '#5a3a48'); guard(function () { rect(107, 55 + q, 3, 3, '#ffe490', S.sl); }); hl(107, 58 + q, 3, '#c87840', S.sl); } }
      } else if (ac(1, 2)) S.A[1].x = 150;
      var g2s = 1, g3s = 1, g4 = 1;
      if (ac(1, 2) && g5 > 0) who(P, 1, X6, y6, p6, g5 < 1 && !m6 ? X6 * 1.1 : 0, f6, ic, null, 0, m6);
      /* Kid and Tall throw a slow snowball across the plain; Robot rolls the next big one */
      if (S.tb === undefined) S.tb = first ? 11.7 : -1; if (!ac(0, 2) || !ac(2, 2)) S.tb = -1; else S.tb = S.tb < 0 ? 0 : S.tb + k.dt / 3.4; var tb = S.tb < 0 ? 0.5 : S.tb % 2, go = tb % 1, lr = tb < 1; if (ac(2, 2)) hl(52, 56, 5, P.sh, g2s), who(P, 2, 54, 55, (lr ? go < 0.25 : go > 0.75) ? 'up' : '', 0, false, g2s); if (ac(0, 2)) who(P, 0, 71, 46, (lr ? go > 0.8 : go < 0.2) ? 'up' : 'out', 0, true, g3s);
      q = lr ? go : 1 - go; S.sb = null; if (S.tb >= 0) { S.sb = [lerp(58, 66, q), lerp(47, 37, q) - MT.sin(go * PI) * 9]; aaDisc(S.sb[0], S.sb[1], 1.5, '#ffffff', g4); }
      /* Robot pushes a big one along, drives round behind it and pushes it back */
      if (S.mb) { S.mb.s += k.dt / 4; y = 59.5 + 7 * S.mb.s; for (j = -3; j <= 3; j++) if (y + j < 62.5) { q = MT.round(MT.sqrt(MT.max(0, 9.5 - j * j))); hl(MT.round(S.mb.x) - q, MT.round(y + j), q * 2 + 1, j < 1 ? '#ffffff' : bl); } if (S.mb.s > 1) S.mb = null; }
      var RA = ac(3, 2); if (RA) {
      var r7 = first ? 1e3 : RA.t, u7 = r7 < 5.5 ? 0.5 : (0.5 + (r7 - 5.5) / 24) % 1, h7 = u7 % 0.5, bk = u7 >= 0.5, B7 = lerp(70, 86, smooth01(h7, 0, 0.33)), rd = smooth01(h7, 0.34, 0.46), R7 = -8 + 16 * rd; if (bk) { B7 = 156 - B7; R7 = -R7; } if (r7 < 5.5) B7 = lerp(142, 86, r7 / 5.5); RA.x = B7 + R7; RA.y = 62; RA.d = bk ? -1 : 1; RA.ball = B7;
      hl(MT.round(B7) - 4, 63, 9, P.sh, g4 * 0.6); y = 62 - 5 * MT.sin(rd * PI); hl(MT.round(B7 + R7) - 3, MT.round(y) + 1, 7, P.sh, g4 * 0.6); who(P, 3, B7 + R7, y, h7 < 0.34 ? 'hold' : '', (B7 + R7) * 1.3, bk, g4, null, 0, h7 > 0.465);
      aaDisc(B7, 59.5, 3, bl, g4); aaDisc(B7 - 0.4, 59, 2.3, '#ffffff', g4); px(MT.round(B7 + 1.6 * MT.cos(B7 / 2)), MT.round(59.5 + 1.6 * MT.sin(B7 / 2)), bl, g4); }
      ic = keepA;
    }

    /* evening and night jobs that the day does not have */
    [0, 4, 3, 1, 2].forEach(function (n) {
      var A = S.A[n], m = mr(n); if (A.st !== 'act' || !m || !m.k || A.sc !== m.k) return; var p = m.p;
      if (p === 'patrol') { /* the night watch walks its beat, lamp ahead */ q = (A.t * 5 / m.r) % 4; x = q < 1 ? q : q < 3 ? 2 - q : q - 4; j = q > 1 && q < 3; A.x = m.x + x * m.r; A.y = m.y; A.d = j ? -1 : 1; q = MT.abs(q - 1) < 0.05 || MT.abs(q - 3) < 0.05; if (!q) beam(A.x + (j ? -4 : 4), m.y - 4, j ? -1 : 1, 15); who(P, n, A.x, m.y, '', A.x * 1.1, j, 1, null, 0, q); return; }
      if (p === 'sit') { rect(m.x - 2, m.y - 2, 5, 3, '#b8783c'); hl(m.x - 2, m.y - 2, 5, '#e8b060'); who(P, n, m.x, m.y - 2, 'sit', 0, true); if (n === 1) { q = MT.sin(A.t * 0.6) > 0.6 ? 1 : 0; rect(m.x - 4, m.y - 5 - q, 2, 2, '#ffffff'); } return; }
      if (p === 'look') { who(P, n, m.x, m.y, '', 0, true); hl(m.x - 4, m.y - 9, 3, n === 4 ? '#7c5cd0' : '#2ca8b8'); return; } /* hand up against the glare */
      if (p === 'wave') { who(P, n, m.x, m.y - (MT.sin(A.t * 2.2) > 0.6 ? 1 : 0), MT.sin(A.t * 2.2) > -0.2 ? 'up' : 'out', 0, true); return; }
      who(P, n, m.x, m.y, p === 'sky' && MT.sin(A.t * 0.7 + n) > 0.3 ? 'up' : '', 0, p === 'watch'); if (p === 'watch' || LP > 0.6 && n !== 2) { x = m.x + (p === 'watch' ? -6 : n === 1 ? -5 : 6); rect(x, m.y - 2, 3, 3, '#ffe090'); hl(x, m.y - 3, 3, '#a86038'); glow(x + 1, m.y - 1, 13, '#ffb450', 0.8); }
    });
    relight();
    /* solar storm: cross-section    /* solar storm: cross-section with a warm shelter */
    if (S.yk > 0) {
      var r0 = num3Lab(k, ['#80507c', '#3c1c34', '#2a1430']), ra = num3Lab(k, ['#6c4474', '#2c1428', '#200e28']), rb = num3Lab(k, ['#9c6484', '#542840', '#3a1c38']);
      for (y = yc; y < H; y++) for (x = 0; x < W; x++) { q = y - yc + MT.round(1.3 * MT.sin(x / 17 + 1)); px(x, y, y === yc ? P.g0 : q < 3 ? rb : q > 9 && q < 12 ? rb : q > 14 ? ra : r0); }
      [[8, 52, 3], [20, 50, 2], [33, 53, 2], [125, 53, 2]].forEach(function (r) { if (r[1] > yc + 2) ell(r[0], r[1], r[2] + 1, r[2] * 0.7, rb); });
      if (yc < 63) { /* the room is always there; the falling cut line uncovers it */
        var keep = fb.slice(0, yc * W * 3); var X0 = 56, Y0 = 52, X1 = 124, Y1 = 62;
        rect(X0 - 2, Y0 - 1, X1 - X0 + 4, Y1 - Y0 + 2, P.wh); rect(X0 - 1, Y0, X1 - X0 + 2, Y1 - Y0, '#ffdc9a'); rect(X0 - 1, Y0, X1 - X0 + 2, 1, '#f0b070'); rect(X0 - 1, Y1 - 1, X1 - X0 + 2, 1, '#b8604c');
        /* ladder shaft from the habitat */
        rect(44, 50, 6, 12, P.wh); rect(45, 50, 4, 11, '#ffc878'); for (y = 51; y < 61; y += 2) hl(45, y, 4, '#b8604c'); rect(45, 57, 11, 4, '#ffc878'); rect(45, 61, 11, 1, P.wh);
        for (i = 0; i < 9; i++) px(X0 + 4 + i * 7.5, Y0 + 1 + (i % 2), i % 3 === 0 ? '#ff7a5a' : i % 3 === 1 ? '#fffbe0' : '#48c8b8', 0.75 + 0.25 * MT.sin(t * 1.1 + i * 1.7));
        ease('bn', o.tod === 'night' ? 1 : 0, 6); glow0(90, 54, 12, '#fffbe8', 0.8); rect(88, 53, 4, 1, '#ffffff');
        /* bunks with a sleeper, card players, cook */
        rect(57, 57, 13, 1, '#8c4c78'); vl(57, 53, 8, '#8c4c78'); vl(69, 53, 8, '#8c4c78'); rect(58, 55, 9, 2, '#48a8c0'); rect(66, 54, 3, 2, '#e8a078'); rect(58, 59, 11, 2, '#e8707c');
        function sit(x0, col, hair, fl2, ph) { var bb = MT.sin(t * 0.8 + ph) > 0.4 ? 1 : 0; rect(x0, 57, 4, 4, col); rect(x0, 54 + bb, 4, 3, '#f0b088'); rect(x0, 53 + bb, 4, 1, hair); px(fl2 ? x0 + 3 : x0, 54 + bb, hair); px(fl2 ? x0 : x0 + 3, 55 + bb, '#5a2c50'); rect(fl2 ? x0 - 2 : x0 + 4, 57, 2, 1, col); px(fl2 ? x0 - 2 : x0 + 5, 56, '#ffffff'); }
        rect(82, 58, 16, 1, '#8c3c50'); vl(84, 59, 2, '#8c3c50'); vl(95, 59, 2, '#8c3c50'); if (S.bn < 0.75) sit(MT.round(lerp(76, 71, S.bn / 0.75)), '#3c98b8', '#6a3458', false, 0); sit(100, '#e86050', '#ffb84a', true, 2); rect(88, 57, 2, 1, '#ffffff'); if (S.bn < 0.4) rect(91, 57, 2, 1, '#ff6a5a'); if (S.bn >= 0.75) { rect(66, 58, 3, 2, '#f0b088'); hl(66, 57, 3, '#6a3458'); } /* night: lights down, the bunks fill, one keeps watch */
        q = MT.round(MT.sin(t * 1.6)); x = 110 + MT.round(16 * S.bn); j = MT.min(4, 125 - x); if (j > 0) { rect(x, 57, j, 4, '#5cb888'); rect(x, 54, j, 3, '#c87c5c'); rect(x, 53, j, 1, '#ffffff'); } rect(116, 58, 5, 3, '#8c6c98'); rect(116, 57, 4, 1, '#d8dcec'); if (S.bn < 0.05) hl(114, 57, 2 + (q > 0 ? 1 : 0), '#5cb888'); for (i = 0; i < 3; i++) { dp = (t * 0.35 + i / 3) % 1; px(118 + MT.sin(dp * 6 + i), 56 - dp * 3, '#ffffff', 1 - dp); }
      }
      if (yc < 63 && S.bn > 0) { for (y = Y0; y < Y1; y++) for (x = X0 - 1; x <= X1; x++) { q = 1 - MT.min(1, (MT.abs(x - 98) + MT.abs(y - 58) * 1.5) / 17); px(x, y, '#2c1430', S.bn * (0.52 - 0.45 * MT.max(0, q))); } rect(97, 57, 1, 1, '#fff0b0', S.bn); }
      if (keep) fb.set(keep);
      hl(0, yc, W, P.g0);
    }

    /* meteor shower: smooth energy dome over base and pad; soft ripples where meteors burst */
    if (!S.mm) { S.rp = []; S.mm = []; S.ct = []; for (i = 0; i < 8; i++) S.mm.push({ y: 99 }); S.ck = 3; if (first && tg[1]) [[72, 40, 5], [120, 60, 6], [104, 39, 4]].forEach(function (r) { S.ct.push([r[0], r[1], r[2], 7 + r[2], 1]); }); }
    q = S.mm.some(function (m) { return m.y < 70; }); ease('dm', tg[1] || q ? S.since > 0.6 || q ? 1 : S.dm || 0 : 0, 3.5); if (S.cf === undefined) S.cf = 1; S.cf = tg[1] ? MT.min(1, S.cf + k.dt) : S.since > 4 ? MT.max(0, S.cf - k.dt / 9) : S.cf; if (S.cf <= 0) S.ct = [];
    if (S.dm > 0 || S.ct.length || q) {
      me = smooth01(S.dm, 0, 1); var mk = 1; var DX = 30, DY = 49, DR = 31.5, DH = 31, DF = 8.5, top = DY + DF - 41 * me;
      var cA = C('#e0fbff'), cB = C('#8af0ff'); if (me > 0) { } function dm(x, y) { var u = (x - DX) / DR, v = y < DY ? (y - DY) / DH : (y - DY) / DF; return u * u + v * v; }
      for (i = 0; i < S.ct.length; i++) { q = S.ct[i]; q[3] += k.dt; a = S.cf * (q[4] ? 1 : clamp(q[3] * 4, 0, 1)); crat(P, q[0], q[1], q[2], q[2] > 4 ? 2 : 1, a); var ht = clamp(1 - q[3] / 6, 0, 1); if (ht > 0) { glow(q[0], q[1], q[2] + 5, '#ff9a4a', a * ht); hl(q[0] - q[2] + 2, q[1], q[2] * 2 - 3, '#ffb060', a * ht); } if (q[3] < 1.4) for (j = -3; j <= 3; j++) { dp = q[3] / 1.4; rect(MT.round(q[0] + j * dp * 3), MT.round(q[1] - MT.sin(dp * PI) * (8 - MT.abs(j))), 1 + (j & 1), 1 + (j & 1), P.g0, mk * (1 - dp)); } }
      while (S.ct.length > 6) S.ct.shift();
      for (i = S.rp.length - 1; i >= 0; i--) { S.rp[i][2] += k.dt * 0.55; if (S.rp[i][2] > 1) S.rp.splice(i, 1); }
      for (i = 0; i < S.rp.length; i++) { q = S.rp[i]; if (q[2] < 0.35) glow(q[0], q[1], 9, '#e8fbff', me * (1 - q[2] / 0.35)); if (q[2] < 0.2 && !W3.strip) for (j = 1; j < 14; j++) px(q[0] - j * 0.63, q[1] - j * 0.78, j < 8 ? '#ffe27a' : '#ff9a5c', me * (1 - j / 14) * (1 - q[2] / 0.2)); }
      if (me > 0) for (y = MT.max(MT.floor(DY - DH), MT.floor(top)); y <= DY + DF; y++) for (x = MT.max(0, DX - DR); x <= DX + DR; x++) {
        var e = dm(x, y); if (e > 1) continue; var ed = e * e * e * e, al2 = 0.05 + 0.62 * ed * ed + 0.16 * ed, g2 = 0;
        for (i = 0; i < S.rp.length; i++) { q = S.rp[i]; var dx = x - q[0], dy = (y - q[1]) * 1.15, R = q[2] * 26, d2 = dx * dx + dy * dy; if (d2 > (R + 7) * (R + 7) || d2 < (R - 3) * (R - 3) && d2 > 49) continue; var dd = MT.sqrt(d2), z = 1 - MT.abs(dd - R) / 2.6; if (z > 0) g2 += z * (1 - q[2]) * 1.1; if (dd < 7) g2 += (1 - dd / 7) * MT.max(0, 1 - q[2] * 2.5) * 0.8; }
        px(x, y, g2 > 0.7 ? cA : cB, clamp(al2 + g2 * 0.8 + (y - top < 3 ? 0.35 * (1 - me) : 0), 0, 0.8) * MT.min(1, me * 5) * (inZone(x, y) ? 0.7 : 1));
      }
      [[3, 53], [39, 57], [57, 53]].forEach(function (p) { glow(p[0], p[1] - 4, 5, '#8af0ff', me * 0.9); rect(p[0], p[1] - 4, 2, 1, '#ffffff', me); });
      var TG = [[72, 40, 5], [120, 60, 6], [104, 39, 4], [88, 62, 5], [122, 52, 4], [103, 62, 5]];
      for (i = 0; i < 7; i++) { /* few, large, evenly spaced; four burst on the dome, three dig craters in the open plain */
        q = S.mm[i]; if (q.y > 70) { if (!tg[1] || S.dm < 1 || S.pr[1] * 7.5 < i * 1.0) continue; q.f = i > 3; if (q.f) { q.g = TG[S.ck++ % 6]; j = 66 + 90 * hsh(t + i * 7); q.x = q.g[0] - j * 0.8; q.y = q.g[1] - j; } else { q.yl = 0; q.y = -4 - 34 * hsh(t + i * 7); q.x = 8 + 36 * ((i * 0.382 + hsh(MT.floor(t) + i) * 0.3) % 1) - (20 - q.y) * 25 / 31; /* always meets the dome */ } }
        q.x += 25 * k.dt; q.y += 31 * k.dt; if (q.y < -1) continue;
        if (q.f) { if (q.y > q.g[1]) { j = S.ct.length; S.ct = S.ct.filter(function (o) { return o[0] !== q.g[0]; }); S.ct.push([q.g[0], q.g[1], q.g[2], 0, S.ct.length < j]); q.y = 99; continue; } } else if (dm(q.x, q.y) < 1) { S.rp.push([q.x, q.y, 0]); q.y = 99; continue; } else if (q.y > 44) { q.y = 99; continue; }
        if (W3.strip) continue; glow(q.x, q.y, 6, '#ffe6a0', 0.85); for (j = 13; j >= 0; j--) { a = 1 - j / 14; var X = q.x - j * 0.63, Y = q.y - j * 0.78; px(X, Y, j < 3 ? '#ffffff' : j < 8 ? '#ffe27a' : '#ff9a5c', a); if (j < 9) px(X + 1, Y, j < 3 ? '#ffffff' : '#ffd060', a * 0.85); }
      }
    }
    /* a few large ice crystals as an accent */
    if (ic > 0.05 && !W3.strip) for (i = 0; i < 8; i++) { q = (t * 0.06 * (0.8 + hsh(i) * 0.4) + hsh(i * 5)) % 1; var cx = MT.round((hsh(i * 11) * 150 + t * (1.2 + k.wf * 5) + 6 * MT.sin(t * 0.4 + i)) % 140 - 6), cy2 = MT.round(q * 68 - 4), th = i + t * 0.3; a = ic * 0.95 * softZ(cx, cy2) * clamp((44 - cy2) / 12, 0, 1); glow(cx, cy2, 4, '#78b8f0', a * 0.5); for (j = 0; j < 6; j++) for (var u2 = 1; u2 < 3 + i % 2; u2++) px(cx + MT.round(MT.cos(th + j * PI / 3) * u2), cy2 + MT.round(MT.sin(th + j * PI / 3) * u2), '#ffffff', a); px(cx, cy2, '#ffffff', a); }
    if (LT && WF < HF) {
      WFLOOR = WF; if (!S.flK) { S.flK = new Int32Array(4096); S.flV = new Int32Array(4096); } if (S.flH !== HF) { S.flK.fill(-1); S.flH = HF; }
      var F9 = fb, K9 = S.flK, V9 = S.flV, O9 = S.OM, top9 = HF <= 0.36 ? 80 : 150, p9, i9, h9, f0, f1, f2;
      for (p9 = 0, i9 = 0; p9 < W * H; p9++, i9 += 3) {
        f1 = F9[i9 + 1]; if (f1 > top9 || p9 < gB * W && !O9[p9] && (p9 < gT * W || (p9 >> 7) < S.h[p9 & 127][0])) continue; f0 = F9[i9]; f2 = F9[i9 + 2]; if (f0 > 150 || f2 > 150 || !(f0 | f1 | f2)) continue;
        q = (f0 << 16) | (f1 << 8) | f2; h9 = (f0 * 7 + f1 * 61 + f2 * 397) & 4095; if (K9[h9] !== q) { K9[h9] = q; V9[h9] = floorColor(f0, f1, f2, HF); } j = V9[h9]; if (j !== q) { F9[i9] = j >> 16; F9[i9 + 1] = (j >> 8) & 255; F9[i9 + 2] = j & 255; }
      }
    }
  }
});

/* ---------- 5 Comet Pass ---------- */
W3.add({
  id: 'cometpass', name: 'Comet Pass',
  how: 'Bright knots and sparks race down the blue ion and gold dust tails of a great comet, snow blows off the ice peaks; wind quickens the tails, day sun or comet light picks out the facets, a refuge hut glows',
  ev: [
    { id: 'fragment', mean: 800, dur: 12, ok: function (q) { return !q.storm; }, night: true, draw: function (e) { var p = e.p, a = env(p, 0.2, 0.7), x = 40 + p * 22, y = 37 + p * 5, i; for (i = 0; i < 14; i++) ep(x + i * 0.9, y - i * 0.6, i < 2 ? '#ffffff' : '#a8f0ff', a * (1 - i / 14)); ehalo(x, y, 3, '#ffffff', a * 0.7); } },
    { id: 'meteors', mean: 600, dur: 7, ok: function (q) { return !q.storm; }, night: true, draw: function (e) { meteor(e, 60, 10, -40, 26, '#ffe0a0'); if (e.p > 0.3) meteor({ p: (e.p - 0.3) / 0.7 }, 88, 26, -40, 24, '#a8f0ff'); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), HX = 34, HY = 32, S = sw(c, k, 'comet', function (S) {
      var x, y; S.star = mkStars(60, 50, 25); S.n = tile(52, 5, 9); S.tl = []; S.f = 0;
      for (y = 0; y < 58; y++) for (x = 20; x < W; x++) {
        var dx = x - HX, dy = y - HY, u = dx * 0.93 - dy * 0.37, v = dx * 0.37 + dy * 0.93, w = 2 + MT.max(0, u) * 0.075, a1 = 0, a2 = 0; /* ion: straight */
        if (u > -2) a1 = clamp(1 - MT.abs(v) / w, 0, 1) * clamp(1.08 - u / 118, 0, 1);
        var cv = v - 1 - u * u * 0.0026 - u * 0.15, w2 = 3.5 + MT.max(0, u) * 0.17; /* dust: curved, wide */
        if (u > -2) a2 = clamp(1 - MT.abs(cv) / w2, 0, 1) * clamp(1.05 - u / 105, 0, 1);
        if (a1 > 0.02 || a2 > 0.02) S.tl.push([x, y, a1, a2, MT.floor(u * 1.5 + 512), MT.floor(clamp(v + 20, 0, 31) * 2), clamp(MT.floor((cv / w2 + 1) * 24) + 8, 0, 63)]);
      }
      S.st = tile(12, 13, 12);
    }), x, y, i, q;
    S.f += k.dt * (34 + k.wf * 30); S.sk = (S.sk || 0) + k.dt * (0.16 + k.wf * 0.1);
    skyRamp(k, [[0, T3(k, '#2a78c0', '#33247e', '#121a56', 0.2)], [0.55, T3(k, '#54b4d0', '#a03c90', '#26307e', 0.3)], [1, T3(k, '#ffd0b0', '#ff9a62', '#4a3a98', 0.3)]], 0, H, 15);
    stars(k, S.star, num3(k, 0.15, 0.45, 1)); wxBack(k, { au: 36 });
    var A = [T3(k, '#7ae8ff', '#6ac8ff', '#2ab8f8'), T3(k, '#f0ffff', '#d0f4ff', '#a8f4ff')], B = [T3(k, '#ffe08a', '#ffb060', '#f08a6a'), T3(k, '#fffae0', '#ffe8a8', '#ffe0a0')], f = MT.floor(S.f), n = S.st;
    for (i = 0; i < S.tl.length; i++) {
      q = S.tl[i]; var z = q[1] < 10 && q[0] >= 100 ? 0.7 : 1;
      if (q[3] > 0) { var n2 = n[(q[6] << 8) + ((q[4] - (f >> 1)) & 255)], a2 = q[3] * (0.4 + 1.5 * n2) * z; px(q[0], q[1], a2 > 0.62 ? B[1] : B[0], MT.min(0.95, MT.ceil(a2 * 7) / 6.5)); }
      if (q[2] > 0) { var n1 = n[(q[5] << 8) + ((q[4] - f) & 255)], a1 = q[2] * (0.25 + 1.5 * n1) * z; px(q[0], q[1], a1 > 0.6 ? A[1] : A[0], MT.min(0.95, MT.ceil(a1 * 7) / 6)); }
    }
    for (i = 0; i < 18; i++) { /* sparks shed by the head, faster as they go */
      var sp = (S.sk * (0.8 + 0.4 * hsh(i)) + hsh(i * 3)) % 1, u = MT.pow(sp, 1.5) * 95 + 4, io = i % 2, v = io ? (hsh(i * 5) - 0.5) * (2 + u * 0.08) : 1 + u * u * 0.0026 + u * 0.15 + (hsh(i * 5) - 0.5) * (3 + u * 0.2), X = HX + u * 0.93 + v * 0.37, Y = HY - u * 0.37 + v * 0.93, a = MT.sin(sp * PI);
      for (x = 0; x < 4; x++) px(X - x * 0.93, Y + x * 0.37, x ? (io ? A[1] : B[1]) : '#ffffff', a * (1 - x * 0.24)); px(X, Y + 1, io ? A[1] : B[1], a * 0.7);
    }
    glow(HX, HY, 17, T3(k, '#ffffff', '#ffe8d0', '#8af0ff'), 0.85); aaDisc(HX, HY, 6, T3(k, '#c8fbff', '#ffe0c0', '#b0f4ff'), 0.75); aaDisc(HX - 0.5, HY + 0.3, 3.6, '#ffffff');
    wxFront(k, { y: 32 });
    function peak(p, lit, mid, dk, cap) { /* faceted peak: lit left face, shaded right face, snow line */
      var sd = p[0] * 7, L = 0, R = 0;
      for (y = p[1]; y < H; y++) {
        var d = y - p[1], g = d >> 2; if (d) { L += p[2] * (0.35 + 1.15 * hsh(sd + g)); R += p[3] * (0.35 + 1.15 * hsh(sd + g + 50)); }
        var a = MT.round(p[0] - L), b = MT.round(p[0] + R), m = MT.round(p[0] + d * p[4] + (hsh(sd + g + 90) - 0.5) * MT.min(d, 7)), m2 = MT.round(m - L * 0.45 - hsh(sd + g + 20) * 3), m3 = MT.round(m + R * 0.5 + hsh(sd + g + 30) * 3);
        for (x = a; x <= b; x++) px(x, y, d < 3 || (x - a < 1) ? (x < m || d < 1 ? cap : mid) : x < m2 ? (g % 3 === 1 ? lit : mid) : x < m ? lit : x < m3 ? dk : mix(dk, mid, 0.35));
      }
    }
    var c1 = [GF(k, '#c8f0f8', '#ffa8a0', '#5aa0d8'), GF(k, '#a4dcf0', '#e07c98', '#4a88cc'), T3(k, '#78a8dc', '#8a4498', '#3454a4'), T3(k, '#ffffff', '#ffe0b8', '#a8ecff')], c2 = [GF(k, '#a8e4f0', '#e878a0', '#4488c8'), GF(k, '#80ccdf', '#bc5498', '#3870b8'), T3(k, '#5a8ccc', '#6a3488', '#283f8e'), T3(k, '#f4ffff', '#ffc4a8', '#8adcf4')];
    [[40, 49, 1.7, 1.6, 0.2], [10, 45, 1.5, 1.7, 0.4], [92, 46, 1.6, 1.8, -0.1], [63, 42, 1.4, 1.5, 0.3], [116, 38, 1.4, 1.6, 0.2]].forEach(function (p) { peak(p, c1[0], c1[1], c1[2], c1[3]); });
    /* refuge hut on a ledge */
    lamp(k, 84, 48, 12, 0.8); rect(78, 51, 15, 4, c1[3]); rect(80, 46, 10, 5, T3(k, '#ff8a5a', '#f0607a', '#a0589c')); hl(79, 45, 12, '#fff0e0'); hl(81, 44, 8, '#fff0e0'); vl(91, 37, 9, '#fff0e0'); var fa = 1 + k.wf * 1.5; for (i = 0; i < 8; i++) vl(92 + i, 37 + MT.round(MT.sin(k.t * (2 + k.wf * 3) - i * 0.8) * fa * i / 8 + (1 - MT.min(1, k.wf * 3)) * i * 0.3), 4, i < 4 ? '#ff7a4a' : '#ffc04a'); warn(k, 84, 42); rect(82, 47, 2, 3, win(k, '#3a6aa0')); rect(86, 47, 2, 3, win(k, '#3a6aa0'));
    [[26, 54, 2.2, 2, 0.5], [74, 53, 2.2, 1.7, 0.2], [106, 53, 1.9, 2.2, 0.4], [50, 57, 2, 2.4, -0.2], [128, 52, 1.7, 2, 0.3], [0, 56, 2, 2, 0.3]].forEach(function (p) { peak(p, c2[0], c2[1], c2[2], c2[3]); });
    /* spindrift smoking off the summits */
    var sd = T3(k, '#ffffff', '#ffe8dc', '#c8f0ff'); [[116, 38], [63, 42], [10, 45]].forEach(function (p, n) { for (i = 0; i < 9; i++) { var q2 = (S.sk * 1.8 + i / 9 + n * 0.3) % 1; aaDisc(p[0] + 1 + q2 * (13 + k.wf * 22), p[1] - MT.sin(q2 * 2.5 + n) * 2.4 + q2 * 2, 0.8 + q2 * 1.8, sd, 0.75 * (1 - q2)); } });
    wxTop(k, { g0: 50, g1: 62, d0: 30, hit: function (x, y) { return x > 79 && x < 91 && y > 43; } });
  }
});

/* ---------- 6 Twin Suns ---------- */
W3.add({
  id: 'twinsuns', name: 'Twin Suns',
  how: 'A coral sun and a small pale one swing slowly across the sky so the double shadows of the great arch sweep the sand, while a caravan crosses; at dusk the big sun sits in the arch, at night both glow as a deep red ember and a pale moon',
  ev: [
    { id: 'glider', mean: 700, dur: 22, ok: function (q) { return !q.storm; }, noNight: true, draw: function (e, q) { var a = env(e.p, 0.1, 0.85), x = -8 + e.p * 78, y = 30 - MT.sin(e.p * 3) * 7, u = MT.sin(e.tt * 1.3), j; for (j = -5; j <= 5; j++) er(x + (MT.abs(j) >> 1) * -1, y + j * 0.5 - MT.abs(j) * 0.3 * u, 3, 1, '#7a3a78', a); er(x, y, 6, 2, '#7a3a78', a); } },
    { id: 'flare', mean: 1000, dur: 14, ok: function (q) { return !q.storm; }, noNight: true, draw: function (e, q, c) { var a = env(e.p, 0.4, 0.6), S = c.st.sp_twins; if (!S) return; var i; for (i = 0; i < 26; i++) { var u = i / 25 * PI, r = 9 + MT.sin(u) * 7; er(S.x1 - MT.cos(u * 0.7 + 0.4) * r, S.y1 - MT.sin(u * 0.7 + 0.4) * r, 2, 1, '#fff0a0', a * 0.8); } } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), GY = 45, S = sw(c, k, 'twins', function (S) {
      var x, y; S.m = new Uint8Array(W * H); S.star = mkStars(44, 40, 77); S.o = 0; S.sx = 0; var n = S.hz;
      for (y = 0; y < 52; y++) for (x = 0; x < W; x++) {
        var w = (n[(y * 2 % 64 << 8) + x * 2] - 0.5) * 4, a = (x - 83 + w * 0.6), top = 13 + MT.pow(MT.abs(a) / 26, 3) * 14, half = 27 + (y - 14) * 0.12 + w * 0.5, id = 0;
        if (y > top + w * 0.5 && MT.abs(a) < half && y < 47) { var ox = (x - 80) / 15, oy = (y - 47) / 23; if (ox * ox + oy * oy > 1) id = 1; }
        if (id) { var ox2 = (x - 77) / 15, oy2 = (y - 48) / 23; if (ox2 * ox2 + oy2 * oy2 > 1 === false) id = 2; } /* inner reveal */
        var mw = MT.abs(x - 20 + w * 0.4); if (!id && y > 31 && y < 46 && mw < 12 + (y > 38 ? (y - 38) * 0.9 : 0)) id = 3;
        mw = MT.abs(x - 118); if (!id && y > 36 && y < 46 && mw < 5 + (y > 40 ? (y - 40) * 0.8 : 0)) id = 3;
        S.m[y * W + x] = id;
      }
    }), x, y, i, m = S.m;
    S.o += k.dt; S.cv = (S.cv === undefined ? 40 : S.cv) + k.dt * 4.5 * (1 - S.w.st); S.sx += k.dt * (7 + k.wind * 0.7);
    var x1 = S.x1 = MT.round(num3(k, 38, 79, 113) + num3(k, 13, 3, 6) * MT.sin(S.o * 0.22 + 0.4)), y1 = S.y1 = MT.round(num3(k, 28, 37, 21) - num3(k, 5, 1, 3) * MT.cos(S.o * 0.22 + 0.4)), x2 = MT.round(num3(k, 117, 119, 36) + num3(k, 8, 5, 8) * MT.sin(S.o * 0.17 + 2.6)), y2 = MT.round(num3(k, 17, 20, 27) + 3 * MT.cos(S.o * 0.17 + 2.6));
    skyRamp(k, [[0, T3(k, '#2aa0b0', '#54308e', '#16205e', 0.2)], [0.5, T3(k, '#8ad4b8', '#d8487e', '#2f3a90', 0.3)], [1, T3(k, '#fff0b0', '#ffb45a', '#5a58b4', 0.3)]], 0, GY + 1, 12);
    stars(k, S.star, num3(k, 0, 0.25, 0.9));
    var sa = S.sv, c1 = T3(k, '#ff7a4a', '#ff5a48', '#c03058'); /* concentric poster rings */
    if (sa > 0) { aaDisc(x1, y1, num3(k, 19, 19, 13), T3(k, '#ffe8a0', '#ff9a58', '#7a2c80'), 0.4 * sa); aaDisc(x1, y1, num3(k, 14, 14, 10), T3(k, '#ffd080', '#ffb060', '#96306c'), 0.55 * sa); aaDisc(x1, y1, num3(k, 9, 11, 7), c1, sa); aaDisc(x1 - 1, y1 - 1, num3(k, 6, 8, 5), T3(k, '#ff9860', '#ff8458', '#e0506a'), sa); }
    glow(x2, y2, 15, T3(k, '#ffffff', '#c0e8ff', '#8ad0ff'), 0.8 * sa); aaDisc(x2, y2, 3.4, '#ffffff', sa); aaDisc(x2, y2, 4.4, '#d8f8ff', 0.5 * sa); wxBack(k, { au: 34 });
    /* thin cloud ribbons */
    var cc = T3(k, '#ffffff', '#ffb890', '#6a78c8'); for (i = 0; i < 4; i++) { var cx = ((i * 47 + S.dr * (0.4 + i * 0.12)) % 180) - 30, cy = [22, 27, 34, 39][i]; ell(cx, cy, 14 - i, 1, cc, 0.55 * sa); hl(MT.round(cx) - 6, cy - 1, 9, cc, 0.45 * sa); }
    /* sand, two shadows */
    var g0 = GF(k, '#ffd890', '#ff9a68', '#6a78c8'), g1 = GF(k, '#ffc478', '#ec7868', '#5866b8'), g2 = GF(k, '#f8ac70', '#cc5a70', '#4a56a8'), shA = T3(k, '#a88ac8', '#8a3a8c', '#4a56a8'), shB = T3(k, '#f08878', '#a04486', '#343c8c'), shC = T3(k, '#9a5a9c', '#5a2878', '#2c3480');
    var ms = num3(k, 0.52, 0.5, 0.5), hz = S.hz, so = MT.floor(S.sx), rb = T3(k, '#fff0c0', '#ffc088', '#92a0e4');
    var k1 = num3(k, 0.018, 0.018, 0.018), k2 = num3(k, 0.024, 0.024, 0.02); /* shadow shear per unit height */
    for (y = GY; y < H; y++) for (x = 0; x < W; x++) {
      var d = y - GY, col = d < 4 ? g0 : d < 11 ? g1 : g2, h = d / ms, sy = MT.floor(46 - h), a = 0, b = 0, z, sx;
      if (sy >= 0 && d > 0) { z = h * k1; sx = MT.round((x + x1 * z) / (1 + z)); if (sx >= 0 && sx < W) a = m[sy * W + sx]; z = h * k2; sx = MT.round((x + x2 * z) / (1 + z)); if (sx >= 0 && sx < W) b = m[sy * W + sx]; }
      if (sa > 0.02 && (a || b)) col = mix(col, a && b ? shC : a ? shA : shB, sa);
      px(x, y, col); var q = hz[(((y * 4) & 63) << 8) + ((x + 256000 - so) & 255)]; if (q > 0.58 && d > 1) px(x, y, rb, (0.22 + k.wf * 0.45) * (q > 0.7 ? 1 : 0.5));
    }
    if (S.w.cl + S.w.sn + S.w.st > 0.02) { bank(k, 2, 19, 2.6, S.w.cl * 0.95 + S.w.st * 0.75 + S.w.sn * 0.35); for (y = GY; y < 54; y++) for (x = 0; x < W; x++) px(x, y, y < GY + 4 ? g0 : g1, S.ov * 0.9); }
    if (S.fr > 0.1) for (x = 0; x < W; x += 1) if (hz[(7 << 8) + x * 2 % 256] < S.fr * 0.6) vl(x, 58 - (hz[(50 << 8) + x] * 5 | 0), 3, '#f4faff', S.fr * 0.7);
    var rk = [T3(k, '#f07a5c', '#9a3a78', '#4a56ac'), T3(k, '#d85c58', '#7e2f72', '#3e489c'), T3(k, '#ff9a70', '#b84a7a', '#5a68c0'), T3(k, '#b84c68', '#642a6c', '#343e90')], rim = T3(k, '#ffd8a0', '#ffb060', '#a8dcff'), far = T3(k, '#d88a98', '#a04a88', '#4650a4'), far2 = T3(k, '#c07494', '#863c80', '#3a4498');
    for (y = 8; y < 48; y++) for (x = 0; x < W; x++) {
      i = m[y * W + x]; if (!i) continue;
      if (i === 3) { px(x, y, m[y * W + x - 1] !== 3 || m[(y - 1) * W + x] !== 3 ? T3C(rim, far, 0.5) : (y + (x >> 4)) % 6 < 2 ? far2 : far); continue; }
      if (i === 2) { px(x, y, x > 80 ? rk[2] : rk[3]); continue; }
      var bd = MT.floor((y + (hz[(30 << 8) + x] - 0.5) * 5) / 4) % 4, up = m[(y - 1) * W + x], lf = m[y * W + MT.max(0, x - 2)];
      px(x, y, !up ? rim : lf === 0 ? rk[2] : m[y * W + MT.min(127, x + 4)] === 0 ? rk[3] : rk[[0, 1, 0, 2][bd]]);
    }
    /* desert camp at the arch foot */
    lamp(k, 47, 46, 13, 0.85); for (i = 0; i < 6; i++) hl(47 - i, 41 + i, 1 + i * 2, i < 5 ? T3(k, '#fff6e0', '#ffd8b0', '#b0b8f0') : '#ff7a5a'); rect(46, 44, 3, 3, win(k, '#8a4a80'));
    /* caravan: a guide with a pennant and four long-legged pack beasts, each with two shadows */
    var ca2 = 1 - S.w.st; if (ca2 > 0.03) for (i = 0; i < 5; i++) {
      var qx = MT.round(S.cv - i * 12) % 220 - 24; if (qx < -12 || qx > W + 4) continue; var qy = 46 + MT.round(1.2 * MT.sin(qx / 19)), st2 = MT.floor(S.cv / 2.2 + i * 1.5) & 1, bd = T3(k, '#a8508c', '#6a2c70', '#8a90e0'), bl = T3(k, '#8a3c7c', '#4e1c60', '#6a70c8');
      if (S.sv > 0.05) { var d1 = clamp((qx - x1) * 0.07, -4, 4), d2 = clamp((qx - x2) * 0.07, -4, 4); for (y = 0; y < 5; y++) { hl(MT.round(qx + 1 + d1 * y * 0.6), qy + 9 + y, 5, shA, 0.75 * S.sv); hl(MT.round(qx + 1 + d2 * y * 0.6), qy + 9 + y, 5, shB, 0.6 * S.sv); } }
      if (i === 0) { rect(qx + 2, qy + 2, 3, 5, '#ff7a4a', ca2); rect(qx + 2, qy, 2, 2, '#ffe0b8', ca2); vl(qx + 2 + st2, qy + 7, 2, bl, ca2); vl(qx + 4 - st2, qy + 7, 2, bl, ca2); vl(qx + 6, qy - 9, 17, bl, ca2); for (y = 0; y < 6; y++) vl(qx + y, qy - 9 + MT.round(MT.sin(k.t * 2.4 + y)), 3, '#ffe27a', ca2); lamp(k, qx + 7, qy + 3, 6, 0.8); }
      else { rect(qx, qy + 2, 7, 3, bd, ca2); rect(qx + 7, qy - 1, 2, 4, bd, ca2); rect(qx + 8, qy - 2, 3, 2, bd, ca2); rect(qx + 1, qy - 1, 5, 3, i % 2 ? '#ffc04a' : '#48c8c0', ca2); [0, 5].forEach(function (u, n) { vl(qx + u + (st2 ^ n), qy + 5, 4, bl, ca2); vl(qx + u + 1 - (st2 ^ n), qy + 5, 3, bl, ca2 * 0.8); }); }
    }
    warn(k, 46, 38);
    wxTop(k, { g0: 47, g1: 62, dust: T3(k, '#ffe0a8', '#ffa080', '#8c84e0'), d0: 34 });
  }
});
function T3C(a, b, t) { return mix(a, b, t); }

/* ---------- 7 Station Dock ---------- */
/* The station is modelled once as solid shapes and ray-cast into a normal/depth map, then relit every frame. */
var STN = (function () {
  var U = [-0.89, 0.16, 0.43], l = MT.sqrt(U[0] * U[0] + U[1] * U[1] + U[2] * U[2]); U = U.map(function (v) { return v / l; });
  var V = [0 - U[1] * U[0], 1 - U[1] * U[1], -U[1] * U[2]]; l = MT.sqrt(V[0] * V[0] + V[1] * V[1] + V[2] * V[2]); V = V.map(function (v) { return v / l; });
  return { U: U, V: V, X: [U[1] * V[2] - U[2] * V[1], U[2] * V[0] - U[0] * V[2], U[0] * V[1] - U[1] * V[0]], cx: 83, cy: 34,
    rings: [{ t: 17, R: 15.5, w: 1.7, h: 2 }, { t: -3, R: 19.5, w: 1.9, h: 2.2 }] };
})();
function stnAt(t, a, b) { return [STN.cx + t * STN.U[0] + a * STN.V[0] + b * STN.X[0], STN.cy + t * STN.U[1] + a * STN.V[1] + b * STN.X[1]]; }
var ABS = MT.abs, MAX = MT.max, SQRT = MT.sqrt, STR = [0, 0];
/* [kind, material, ...]: cylinders t0 t1 R, boxes centre + half sizes, rings t R w h */
var STC = [[-40, 28, 1.5, 1], [14.5, 19.5, 3.2, 0], [24, 30, 2.6, 0], [30, 32, 1.8, 4], [-6, 0, 3.8, 0], [4, 11, 2.7, 0], [-19, -11, 2.8, 0], [-43, -39, 2.4, 4]];
var STX = [[-31, 0, 0, 0.9, 25, 0.8, 1], /* wing mast, solar wings, radiators, docking arms */
  [-31, 14, 0, 9, 10, 0.6, 2], [-31, -14, 0, 9, 10, 0.6, 2], [-15, 8, 0, 2, 5, 0.6, 3], [-15, -8, 0, 2, 5, 0.6, 3], [27, 5, 0, 0.9, 4, 0.9, 1], [27, -5, 0, 0.9, 4, 0.9, 1], [27, 9, 0, 1.6, 1.2, 1.6, 4], [27, -9, 0, 1.6, 1.2, 1.6, 4]];
function stnDist(t, a, b) { /* distance to the nearest part; its material is left in STR[1] */
  var r = SQRT(a * a + b * b), d = 99, m = 0, i, p, x, y, z, q, u, v, w;
  for (i = 0; i < 8; i++) { p = STC[i]; x = r - p[2]; y = ABS(t - (p[0] + p[1]) / 2) - (p[1] - p[0]) / 2; q = x > 0 && y > 0 ? SQRT(x * x + y * y) : x > y ? x : y; if (q < d) { d = q; m = p[3]; } }
  for (i = 0; i < 9; i++) { p = STX[i]; x = ABS(t - p[0]) - p[3]; y = ABS(a - p[1]) - p[4]; z = ABS(b - p[2]) - p[5]; if (x < 0 && y < 0 && z < 0) q = MAX(x, y, z); else { u = x > 0 ? x : 0; v = y > 0 ? y : 0; w = z > 0 ? z : 0; q = SQRT(u * u + v * v + w * w); } if (q < d) { d = q; m = p[6]; } }
  for (i = 0; i < 2; i++) { p = STN.rings[i]; x = ABS(r - p.R) - p.w; y = ABS(t - p.t) - p.h; q = x > 0 && y > 0 ? SQRT(x * x + y * y) : x > y ? x : y; if (q < d) { d = q; m = 5 + i; } }
  STR[0] = d; STR[1] = m; return STR;
}
function stnMarch(p, dir, max) { /* p, dir in local coords */
  var s = 0, i, h; for (i = 0; i < 90; i++) { h = stnDist(p[0] + dir[0] * s, p[1] + dir[1] * s, p[2] + dir[2] * s); if (h[0] < 0.04) return [s, h[1]]; s += h[0]; if (s > max) return null; } return null;
}
function stnNear(p, d) { var s = 0, i, h, r; for (i = 0; i < 90 && s < 140; i++) { h = stnDist(p[0] + d[0] * s, p[1] + d[1] * s, p[2] + d[2] * s)[0]; if (h < 0.8) return true; s += h; } for (i = 0; i < 2; i++) { s = (STN.rings[i].t - p[0]) / d[0]; r = MT.sqrt(MT.pow(p[1] + d[1] * s, 2) + MT.pow(p[2] + d[2] * s, 2)); if (r < STN.rings[i].R) return true; } return false; }
var STL = [[-0.55, -0.5, 0.85], [-0.9, 0.12, 0.35], [-0.25, -0.6, 0.75]]; /* sun direction by day, dusk, night */
function stnBuild() {
  var U = STN.U, V = STN.V, X = STN.X, pts = [], x, y, j, near = new Uint8Array(W * H); function loc(v) { return [v[0] * U[0] + v[1] * U[1] + v[2] * U[2], v[0] * V[0] + v[1] * V[1] + v[2] * V[2], v[0] * X[0] + v[1] * X[1] + v[2] * X[2]]; }
  var dir = loc([0, 0, -1]), Ls = STL.map(function (L) { var n = MT.sqrt(L[0] * L[0] + L[1] * L[1] + L[2] * L[2]); return loc([L[0] / n, L[1] / n, L[2] / n]); });
  for (y = 0; y < H; y += 0.5) for (x = 40; x < W; x += 0.5) { var ix = MT.floor(y) * W + MT.floor(x), had = null; if (x % 1 === 0 && y % 1 === 0) near[ix] = stnNear(loc([x + 0.5 - STN.cx, y + 0.5 - STN.cy, 70]), dir) ? 1 : 0; if (!near[ix]) continue; /* 2x2 samples per pixel */
    var o = loc([x - 0.25 - STN.cx, y - 0.25 - STN.cy, 70]), h = stnMarch(o, dir, 140), z = -99;
    if (h) {
      var p = [o[0] + dir[0] * h[0], o[1] + dir[1] * h[0], o[2] + dir[2] * h[0]], e = 0.06, n = [stnDist(p[0] + e, p[1], p[2])[0] - stnDist(p[0] - e, p[1], p[2])[0], stnDist(p[0], p[1] + e, p[2])[0] - stnDist(p[0], p[1] - e, p[2])[0], stnDist(p[0], p[1], p[2] + e)[0] - stnDist(p[0], p[1], p[2] - e)[0]], nl = MT.sqrt(n[0] * n[0] + n[1] * n[1] + n[2] * n[2]) || 1, sh = []; z = 70 - h[0];
      n = [n[0] / nl, n[1] / nl, n[2] / nl];
      for (j = 0; j < 3; j++) { var dt = n[0] * Ls[j][0] + n[1] * Ls[j][1] + n[2] * Ls[j][2]; sh.push(dt <= 0 ? 0 : stnMarch([p[0] + n[0] * 0.4, p[1] + n[1] * 0.4, p[2] + n[2] * 0.4], Ls[j], 70) ? dt * 0.25 : dt); }
      pts.push({ i: ix, sp: null, m: h[1], s: sh, th: (MT.floor(MT.atan2(p[2], p[1]) / TAU * 256) + 256) & 255, t: p[0], a: p[1], b: p[2], rn: (n[1] * p[1] + n[2] * p[2]) / (MT.sqrt(p[1] * p[1] + p[2] * p[2]) || 1), nt: n[0] }); had = pts[pts.length - 1];
    }
    STN.rings.forEach(function (g, i) { var s = (g.t - o[0]) / dir[0], a = o[1] + dir[1] * s, b = o[2] + dir[2] * s, r = MT.sqrt(a * a + b * b); if (r < g.R - 1 && r > 3 && 70 - s > z) { if (!had) pts.push(had = { i: ix, sp: null, m: -1 }); (had.sp || (had.sp = [])).push([i, (MT.floor(MT.atan2(b, a) / TAU * 256) + 256) & 255, r]); } });
  }
  return pts;
}
var TUG = ['.aaab.', 'rabbww', '.cccc.'];
W3.add({
  id: 'stationdock', name: 'Station Dock',
  how: 'Two habitat rings turn against each other on a long spine while small shuttles glide in to the docking port; sunlight swings across hull and solar wings with the hour, by night windows and running lights take over above the dark planet',
  ev: [
    { id: 'liner', mean: 1100, dur: 26, ok: function (q) { return !q.storm; }, night: true, draw: function (e) { var x = MT.round(-34 + e.p * 84), y = 47, a = env(e.p, 0.1, 0.75), i; er(x, y, 24, 2, '#fff0dc', a); er(x + 3, y - 1, 15, 1, '#e8c8c0', a); er(x + 24, y, 2, 1, '#fff0dc', a); er(x, y + 2, 20, 1, '#a86a98', a); for (i = 0; i < 6; i++) er(x + 3 + i * 3, y, 2, 1, '#38a8c0', a); er(x - 3, y, 3, 2, '#ffa050', a * 0.8); } },
    { id: 'walker', mean: 800, dur: 24, ok: function (q) { return !q.storm; }, night: true, draw: function (e) { var a = env(e.p, 0.1, 0.85), q = stnAt(27, 9, 0), x = q[0] - 9 + MT.sin(e.p * 5) * 3, y = q[1] + 1 - e.p * 5; eline(x + 2, y + 1, q[0] - 1, q[1], '#ffe0a0', a * 0.7); er(x, y, 2, 3, '#ffffff', a); er(x + 1, y, 1, 1, '#ffb04a', a); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), S = sw(c, k, 'dock', function (S) {
      S.star = mkStars(56, 64, 61); S.r = 0; S.d = k.storm ? 0.55 : 0.1; S.m = STN.m || (STN.m = stnBuild()); S.g = mkGlobe(30, 100, 53, 0.3, bandTex(47, [0, 1, 0, 2, 1, 3, 2, 0, 1, 2, 3, 1, 0, 2, 1, 0], 5)); S.rot = 0;
    }), i, j, q, li = S.w.li;
    S.r += k.dt * (13 + k.wf * 3); if (!(S.w.st > 0.4 && S.d % 1 > 0.5 && S.d % 1 < 0.62)) S.d += k.dt * (S.w.st > 0.4 ? 0.06 : 0.034); S.rot += k.dt * 1.2;
    skyRamp(k, [[0, T3(k, '#2478b0', '#2e2478', '#11164e', 0.2)], [0.55, T3(k, '#44a8bc', '#8c388e', '#241f70', 0.3)], [1, T3(k, '#a8dcc8', '#f07868', '#4c2c86', 0.3)]], 0, H, 14);
    stars(k, S.star, num3(k, 0.2, 0.5, 1));
    wxBack(k, { au: 40, amp: 7 });
    /* planet limb with a thin air glow */
    for (i = 4; i > 0; i--) aaDisc(30, 100, 53 + i * 1.3, T3(k, '#d8fff0', '#ffc890', '#5a9cf0'), 0.16);
    drawGlobe(S.g, [T3(k, '#3aa8b8', '#c84c84', '#4a60c8'), T3(k, '#6cd0c4', '#f0787c', '#6a84e0'), T3(k, '#a8e8d0', '#ffac84', '#8cb0f0'), T3(k, '#2c84a8', '#94387e', '#3a48b0')], T3(k, '#2c5c9c', '#4a2478', '#1a1c66'), light3(k, [-0.5, -0.75, 0.5], [-0.95, -0.25, 0.1], [0.5, -0.85, -0.12]), S.rot, null, 0.2);
    /* light weights between the three baked sun directions */
    var e = k.el, wd = clamp((e - 0.12) / 0.6, 0, 1), wn = clamp((0.12 - e) / 0.5, 0, 1), wu = 1 - wd - wn, dk = T3(k, '#7888c4', '#6a3a8c', '#4248a0');
    function ramp(d, u, n, dd) { var a = [], c1 = T3(k, d, u, n); for (j = 0; j < 7; j++) a.push(mixLab(dd || dk, c1, j / 6)); return a; }
    var M = [ramp('#fffaf0', '#ffdcb8', '#ccd2ff'), ramp('#e0e2ee', '#d49aa8', '#8088cc'), ramp('#3c8ce0', '#e0685c', '#4c5cd0', T3(k, '#3458a8', '#5a2470', '#282c80')), ramp('#ffffff', '#ffe8d0', '#ccd4ff'), ramp('#ff8c48', '#ff7048', '#c0609c'), ramp('#fff4e2', '#ffd0ac', '#aab0ec'), ramp('#fff4e2', '#ffd0ac', '#aab0ec')];
    var gold = T3(k, '#ffd884', '#ffc87c', '#a0a8f0'), wOff = T3(k, '#2c7ca4', '#4a3a80', '#343c90'), wOn = '#ffe48c', wl = mix(wOff, wOn, li), glint = MT.floor(S.t * 2.2) % 90, P = S.m, ac = S.ac || (S.ac = new Float32Array(W * H * 4)); ac.fill(0);
    for (i = 0; i < P.length; i++) {
      q = P[i]; var col = null; j = q.i * 4;
      if (q.sp) for (var z = 0; z < q.sp.length && !col; z++) { var sp = q.sp[z], a = (sp[1] + (sp[0] ? 512 - S.r * 0.8 % 256 : S.r)) & 63, ds = MT.min(a, 64 - a) / 256 * TAU * sp[2]; if (ds < 0.9) col = a < 32 ? M[0][5] : M[1][3]; }
      if (!col && q.m < 0) continue;
      if (!col) {
      var s = q.s[0] * wd + q.s[1] * wu + q.s[2] * wn, lv = clamp(MT.floor(s * 6.2 + 0.9 + wd * 0.9), q.m === 2 ? 3 : 0, 6); col = M[q.m][lv];
      if (q.m === 2) { var u = MT.floor(MT.abs(q.a) - 4), g = MT.floor(q.t + 40); if (u < 0 || u > 19 || g < 0 || g > 17) col = gold; else if (u % 7 === 6) col = mix(col, gold, 0.55); else if (g % 6 === 5) col = mix(col, M[2][0], 0.6); else { var dg = MT.abs(u + g + (q.a > 0 ? 20 : 0) - glint); if (dg < 3) col = mix(col, '#ffffff', 0.4 * (1 - dg / 3)); } }
      else if (q.m >= 5) {
        var th = (q.th + (q.m === 5 ? S.r : 512 - S.r * 0.8 % 256)) & 255, sd = th & 31;
        if (MT.abs(q.rn) > 0.7) { if (MT.abs(q.t - STN.rings[q.m - 5].t) < 1 && (th & 15) < 10) col = wl; else if (sd < 2) col = M[1][MT.max(0, lv - 2)]; }
        else if (sd < 5) col = M[4][lv];
      } else if (q.m === 0 && MT.abs(q.t - 27) < 0.8 && (q.th & 31) < 18) col = wl;
      else if (q.m === 1 && (MT.floor(q.t + 60) % 4) === 0) col = M[1][MT.max(0, lv - 2)];
      }
      ac[j] += col[0]; ac[j + 1] += col[1]; ac[j + 2] += col[2]; ac[j + 3]++;
    }
    for (i = 0; i < W * H; i++) { var n4 = ac[i * 4 + 3]; if (n4) px(i % W, (i / W) | 0, [ac[i * 4] / n4, ac[i * 4 + 1] / n4, ac[i * 4 + 2] / n4], n4 / 4); }
    /* running lights: slow, out of step */
    [[27, 11, 0, '#ff5a4a'], [27, -10, 0, '#4affb0'], [-31, 25, 0, '#ff5a4a'], [-31, -24.5, 0, '#ff5a4a'], [-44, 0, 0, '#ffb04a']].forEach(function (l, n) { var p = stnAt(l[0], l[1], l[2]), b = 0.55 + 0.45 * MT.sin(k.t * 1.5 + n * 1.7); if (li > 0.05) glow(p[0], p[1], 5, l[3], li * 0.75 * b); px(p[0], p[1], l[3], 0.5 + 0.5 * b); px(p[0], p[1] - 1, l[3], 0.5 + 0.5 * b); });
    [[27, 11.5, 0], [27, -11, 0], [-31, 25, 0], [-31, -25, 0], [-3, -20, 0], [-44, 0, 0]].forEach(function (l, n) { var p = stnAt(l[0], l[1], l[2]); warn(k, p[0] - 1, p[1] - 1, n); });
    if (S.fr > 0.03) for (i = W; i < W * H; i++) if (ac[i * 4 + 3] > 1 && !ac[(i - W) * 4 + 3]) { px(i % W, (i / W) | 0, '#f4fbff', S.fr); px(i % W, (i / W | 0) + 1, '#d8ecff', S.fr * 0.55); }
    bank(k, 2, 36, 2.6, S.w.cl * 0.9 + S.w.st * 0.45);
    var D = stnAt(33, 0, 0); lamp(k, D[0], D[1], 9, 0.8, '#ffd890');
    /* shuttles: one eases in, rests and backs out; one crosses far away */
    var tp = { a: T3(k, '#ffffff', '#ffe4c8', '#d0d4ff'), b: T3(k, '#ff9450', '#ff7850', '#d878a8'), w: win(k, '#2c7ca4'), r: '#ff6a4a', c: dk };
    function tug2(ph) { /* a freighter leaves the lower arm and swings away past the planet */ var p = ph % 1, e = p * p, x = MT.round(54 - e * 76), y = MT.round(44 - MT.sin(p * 2.6) * 7); for (i = 0; i < 5; i++) px(x + 9 + i, y + 1, i < 2 ? '#fff6c0' : '#ff9a4a', 1 - i / 5); rect(x, y, 3, 3, tp.a); rect(x + 3, y, 5, 3, tp.b); rect(x + 4, y - 1, 3, 1, tp.a); rect(x + 8, y, 1, 3, tp.r); px(x, y + 1, tp.w); }
    function tug(ph) { var p = ph % 1, e = p < 0.5 ? 1 - MT.pow(1 - p / 0.5, 2.4) : p < 0.64 ? 1 : 1 - smooth01(p, 0.64, 1), x = MT.round(-8 + e * (D[0] + 2)), y = MT.round(D[1] - 1 - (1 - e) * 13 * (p < 0.6 ? 1 : -0.6)); if (p > 0.02 && p < 0.4) for (i = 0; i < 4; i++) px(x - 1 - i, y + 1, i < 2 ? '#fff6c0' : '#ff9a4a', 1 - i / 4); sprite(TUG, tp, x, y); if (li > 0.05) glow(x + 6, y + 1, 4, '#fff0b0', li * 0.6); }
    tug(S.d); if (S.w.st < 0.4) tug2(S.d * 0.8 + 0.3);
    if (S.w.st < 0.4) { var fx = ((S.d * 1.7) % 1) * 170 - 20, fy = 27 - fx * 0.05; rect(MT.round(fx), MT.round(fy), 2, 1, tp.a); px(fx - 1, fy, '#ffb85a', 0.8); }
    wxTop(k, { d0: 6, hit: function (x, y) { x |= 0; y |= 0; return x >= 0 && x < W && y >= 0 && y < H && S.ac[(y * W + x) * 4 + 3] > 1; } });
  }
});

/* ---------- 8 Ice Moon ---------- */
W3.add({
  id: 'icemoon', name: 'Ice Moon',
  how: 'Tall plumes billow and surge from glowing cracks under a giant banded planet; the planet shrinks from full to a thin crescent by night when the ice glows teal, wind bends the plumes',
  ev: [
    { id: 'geyser', mean: 700, dur: 14, ok: function (q) { return !q.storm; }, night: true, draw: function (e, q) { /* a new vent opens: puffs climb, swell and thin */
      var a = env(e.p, 0.15, 0.6), top = 26 * smooth01(e.p, 0, 0.35), i, X = 55, Y = 48; ehalo(X, Y, 7, '#8afff0', a * 0.8);
      for (i = 0; i < 16; i++) { var ph = (e.tt * 0.22 + i / 16) % 1, r = MT.round(1 + ph * 2.4), x = X + q.wf * ph * ph * 16 + MT.sin(ph * 5 + i * 2) * ph * 2, y = Y - ph * top; edisc(MT.round(x), MT.round(y), r, q.night ? '#a8f0ff' : '#ffffff', a * 0.5 * (1 - ph)); }
      er(X - 1, Y - top * 0.4, 2, MT.round(top * 0.4) + 1, '#ffffff', a * 0.8);
    } },
    { id: 'lander', mean: 1000, dur: 18, ok: function (q) { return !q.storm; }, night: true, draw: function (e) { shipAt(88 - e.p * 70, 20 + e.p * 14, true, env(e.p, 0.1, 0.8)); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), GY = 41, S = sw(c, k, 'icemoon', function (S) {
      var x, y, i; S.star = mkStars(46, 40, 83); S.g = mkGlobe(104, 18, 32, 0.42, bandTex(29, [0, 1, 0, 2, 3, 1, 4, 3, 2, 1, 3, 0, 2, 1, 0], 5, [[118, 36, 15, 5, 4, 3]])); S.rot = 0; S.f = 0; S.n = tile(6, 14, 8);
      /* perspective voronoi cracks: distance difference to the two nearest plates */
      S.k = new Uint8Array(W * H); var pts = [], r = rng(12); for (i = 0; i < 230; i++) pts.push([r() * 26 - 13, r() * 14]);
      for (y = GY; y < H; y++) for (x = 0; x < W; x++) { var z = 26 / (y - GY + 2.2), X = (x - 60) / 64 * z * 1.1, a = 99, b = 99, n = 0; for (i = 0; i < pts.length; i++) { var d = MT.sqrt(MT.pow(X - pts[i][0], 2) + MT.pow(z - pts[i][1], 2)); if (d < a) { b = a; a = d; n = i; } else if (d < b) b = d; } var px1 = z / 58, g = (b - a) / 2 / px1; S.k[y * W + x] = (y - GY < 5 ? (g < 0.5 ? 2 : 3 + n % 2) : g < 0.95 ? 1 : g < 2.2 ? 2 : 3 + n % 3) + (y - GY < 2 ? 8 : 0); }
    }), x, y, i, j;
    S.rot += k.dt * 6; S.f += k.dt * 14;
    skyRamp(k, [[0, T3(k, '#3a8cc8', '#3c2c8c', '#121c58', 0.2)], [0.6, T3(k, '#86d0dc', '#b85098', '#243a8c', 0.3)], [1, T3(k, '#ffe4d0', '#ffa078', '#3a6cb0', 0.3)]], 0, GY + 1, 11);
    stars(k, S.star, num3(k, 0.1, 0.4, 1)); wxBack(k, { au: 36 });
    drawGlobe(S.g, [T3(k, '#e8788c', '#e0547c', '#d86aa8'), T3(k, '#ffc89c', '#ffa880', '#f0a8c0'), T3(k, '#f49c84', '#f07a70', '#e088b0'), T3(k, '#fff0d4', '#ffd8b0', '#ffe0e0'), T3(k, '#c85a88', '#a83c80', '#a850a8')], T3(k, '#8868b0', '#50308c', '#2c3088'), light3(k, [-0.45, -0.3, 0.8], [-0.85, 0.3, 0.12], [-0.9, 0.3, -0.12]), S.rot, null, num3(k, 0.3, 0.26, 0.16));
    wxFront(k, { y: 20 });
    /* distant ice cliffs */
    var ca = T3(k, '#b8dcf0', '#d088b8', '#4078c0'), cb = T3(k, '#94bce4', '#9450a0', '#3058a4'); [[6, 9, 2], [30, 6, 2.4], [56, 4, 3], [82, 5, 2.6], [120, 8, 2.2]].forEach(function (p) { for (j = 0; j < p[1]; j++) { hl(MT.round(p[0] - j * p[2]), GY - p[1] + j, MT.round(j * p[2]) + 1, ca); hl(p[0], GY - p[1] + j, MT.round(j * p[2] * 1.2) + 1, cb); } });
    var br = 0.85 + 0.15 * MT.sin(k.t * 0.8), pc = [T3(k, '#d8f4fa', '#f0a0b8', '#4a8cd0'), T3(k, '#c4e8f4', '#dc84ac', '#407cc4'), T3(k, '#ecfaff', '#ffb8b8', '#5498d8')], cr = mix(T3(k, '#2ac0d0', '#5ae0e0', '#6afff0'), '#ffffff', 0.12 * br), cg = T3(k, '#8adce8', '#c8a0d8', '#40c0dc'), top = T3(k, '#ffffff', '#ffd8c8', '#8ad0f4'), lut = [];
    for (y = GY; y < H; y++) for (x = 0; x < W; x++) { var v = S.k[y * W + x]; px(x, y, v > 7 ? top : v === 1 ? cr : v === 2 ? cg : pc[v - 3]); }
    /* slim lander far out on the ice: legs, tank, blinking lamp */
    var lb = T3(k, '#6a78b0', '#6a3a80', '#a8b8f0'), lc = T3(k, '#ffffff', '#ffe0c8', '#dce4ff'), lk = 0.5 + 0.5 * MT.sin(k.t * 1.7);
    rect(21, 37, 3, 4, lc); vl(23, 37, 4, lb); rect(21, 41, 3, 1, '#ff9a4a'); vl(22, 34, 3, lb); px(20, 42, lb); px(24, 42, lb); px(19, 43, lb); px(25, 43, lb); px(19, 44, lb); px(25, 44, lb); glow(22, 33, 4, '#ff5a4a', (0.3 + 0.5 * S.w.li) * lk); px(22, 33, '#ff6a5a', 0.4 + 0.6 * lk);
    /* plumes: a bright jet feeding puffs that rise, swell, lean and thin out; each vent surges in its own slow rhythm */
    S.pf = (S.pf || 0) + k.dt * 1.3; var w1 = T3(k, '#ffffff', '#fff0e8', '#d8ffff'), w2 = T3(k, '#b4dcf4', '#e890b8', '#58b8ec');
    [[88, 45, 25, 3.4, 0.17, 3], [42, 46, 25, 3.2, 0.15, 5], [68, 50, 45, 5, 0.12, 0]].forEach(function (p, pi) {
      var su = 0.5 + 0.5 * MT.sin(S.pf * 0.55 + pi * 2.1), ht = p[2] * (0.78 + 0.22 * su), n = 20;
      function lean(u) { return (1.5 + k.wf * 22) * u * u + MT.sin(u * 5 - S.pf * 1.1 + pi * 2) * u * 2.2; }
      ell(p[0], p[1], 6 + 2 * su, 1.4, '#a8fff4', 0.8); glow(p[0], p[1], 10, '#7afff0', 0.55 + 0.35 * su);
      for (var pass = 0; pass < 2; pass++) for (i = 0; i < n; i++) { /* shaded underside first, then lit crown */
        var ph = (S.pf * p[4] + i / n) % 1, u = MT.pow(ph, 0.8), rr = (1 + p[3] * u) * (0.6 + 0.6 * hsh(i * 3 + pi)), xx = p[0] + lean(u) + (hsh(i * 7 + pi) - 0.5) * u * p[3] * 1.7, yy = p[1] - u * ht, al = MT.pow(1 - ph, 0.9) * (inZone(xx, yy) ? 0.5 : 1);
        if (pass) aaDisc(xx - rr * 0.22, yy - rr * 0.22, rr * 0.72, w1, al * 0.7); else aaDisc(xx, yy, rr, w2, al * 0.62);
      }
      for (j = 0; j < ht * 0.5; j++) { var v = j / (ht * 0.5), jw = 1 + MT.round(v * 1.2), jx = MT.round(p[0] + lean(v * 0.4)); hl(jx - jw, p[1] - j, jw * 2 + 1, w1, 0.85 * (1 - v)); }
      for (i = 0; i < 5; i++) { var fp = (S.pf * 0.22 + i / 5 + pi * 0.13) % 1, dir = i % 2 ? 1 : -1; px(p[0] + dir * (2 + fp * (6 + i)) + lean(fp * 0.6), p[1] - ht * (0.5 + 0.35 * MT.sin(fp * PI) - fp * 0.45), '#ffffff', 0.9 * MT.sin(fp * PI)); } /* falling ice glints */
    });
    warn(k, 21, 32); wxTop(k, { g0: 43, g1: 62, d0: 30 });
  }
});

/* ---------- 9 Asteroid Belt ---------- */
function mkRock(seed, sq) {
  var t = (1 + MT.sqrt(5)) / 2, V = [[-1, t, 0], [1, t, 0], [-1, -t, 0], [1, -t, 0], [0, -1, t], [0, 1, t], [0, -1, -t], [0, 1, -t], [t, 0, -1], [t, 0, 1], [-t, 0, -1], [-t, 0, 1]], F = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]], mid = {}, G = [];
  function md(a, b) { var key = a < b ? a + '_' + b : b + '_' + a; if (mid[key] === undefined) { mid[key] = V.length; V.push([(V[a][0] + V[b][0]) / 2, (V[a][1] + V[b][1]) / 2, (V[a][2] + V[b][2]) / 2]); } return mid[key]; }
  F.forEach(function (f) { var a = md(f[0], f[1]), b = md(f[1], f[2]), c = md(f[2], f[0]); G.push([f[0], a, c], [f[1], b, a], [f[2], c, b], [a, b, c]); });
  V = V.map(function (v, i) { var l = MT.sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]), r = (0.78 + 0.3 * hsh(seed + i * 3.7)) / l; return [v[0] * r * 1.12, v[1] * r * sq, v[2] * r]; });
  return { v: V, f: G, c: G.map(function (g, i) { return hsh(seed + i * 5.3) > 0.8 ? 1 : 0; }) };
}
function drawRock(m, cx, cy, r, ax, ay, L, lut) {
  var ca = MT.cos(ax), sa = MT.sin(ax), cb = MT.cos(ay), sb = MT.sin(ay), T = m.v.map(function (v) { var x = v[0] * cb + v[2] * sb, z = -v[0] * sb + v[2] * cb, y = v[1] * ca - z * sa; z = v[1] * sa + z * ca; return [cx + x * r, cy + y * r, z * r]; }), O = [], i, l = MT.sqrt(L[0] * L[0] + L[1] * L[1] + L[2] * L[2]);
  for (i = 0; i < m.f.length; i++) {
    var a = T[m.f[i][0]], b = T[m.f[i][1]], c = T[m.f[i][2]], ux = b[0] - a[0], uy = b[1] - a[1], uz = b[2] - a[2], vx = c[0] - a[0], vy = c[1] - a[1], vz = c[2] - a[2], nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx;
    if (nz * ((a[0] - cx) * nx + (a[1] - cy) * ny + a[2] * nz > 0 ? 1 : -1) <= 0) continue; var s = nz < 0 ? -1 : 1, nl = MT.sqrt(nx * nx + ny * ny + nz * nz) || 1;
    O.push([a[2] + b[2] + c[2], a, b, c, clamp(MT.floor(((nx * L[0] + ny * L[1] + nz * L[2]) * s / nl / l * 0.95 + 0.3) * 6), 0, 5) + m.c[i] * 6]);
  }
  O.sort(function (p, q) { return p[0] - q[0]; });
  O.forEach(function (o) { tri3(o[1], o[2], o[3], lut[o[4]]); });
}
function tri3(a, b, c, col) {
  var y0 = MT.max(0, MT.ceil(MT.min(a[1], b[1], c[1]) - 0.5)), y1 = MT.min(H - 1, MT.floor(MT.max(a[1], b[1], c[1]) + 0.5)), y, E = [[a, b], [b, c], [c, a]], i;
  for (y = y0; y <= y1; y++) { var lo = 999, hi = -999; for (i = 0; i < 3; i++) { var p = E[i][0], q = E[i][1]; if ((p[1] <= y) === (q[1] <= y)) continue; var x = p[0] + (y - p[1]) / (q[1] - p[1]) * (q[0] - p[0]); if (x < lo) lo = x; if (x > hi) hi = x; } if (hi >= lo) for (i = MT.round(lo); i <= MT.round(hi); i++) px(i, y, col); }
}
function rockLut(lit, mid, dk) { var o = [], i, t; [0, 0.28].forEach(function (d) { for (i = 0; i < 6; i++) { t = i / 5; var c = t < 0.5 ? mixLab(dk, mid, t * 2) : mixLab(mid, lit, t * 2 - 1); o.push(d ? mix(c, dk, d) : c); } }); return o; }
W3.add({
  id: 'asteroidbelt', name: 'Asteroid Belt',
  how: 'Faceted boulders tumble in three depths while a mining ship works the big one with its lamp; wind speeds the drift, by night only rims and the lamp are lit',
  ev: [
    { id: 'crystal', mean: 800, dur: 16, ok: function (q) { return !q.storm; }, night: true, start: function (e) { e.r = mkRock(71, 0.9); }, draw: function (e) { var a = env(e.p, 0.15, 0.8), x = 2 + e.p * 74, y = 26 + e.p * 26, L = rockLut('#ffffff', '#6affe0', '#2a9ab8'), z = clip; ehalo(x, y, 9, '#8affe8', a * 0.7); if (a > 0.5) drawRock(e.r, x, y, 4, e.tt * 0.5, e.tt * 0.7, [-0.6, -0.6, 0.6], L); } },
    { id: 'convoy', mean: 1000, dur: 18, ok: function (q) { return !q.storm; }, night: true, draw: function (e) { var a = env(e.p, 0.1, 0.8), i; for (i = 0; i < 3; i++) shipAt(58 - e.p * 72 + i * 13, 21 + i * 3 + e.p * 5, true, a, 4); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), S = sw(c, k, 'belt', function (S) {
      S.star = mkStars(50, 64, 91); S.n = tile(23, 5, 3); S.a = 0; S.x = 0; S.m = [mkRock(1, 0.8), mkRock(14, 0.95), mkRock(33, 0.75), mkRock(52, 0.9)]; S.sm = [];
      var r = rng(4), i; for (i = 0; i < 16; i++) S.sm.push([r() * 170, r(), 1.8 + r() * 2.2, r() * 6]);
    }), x, y, i;
    S.a += k.dt * (0.24 + k.wf * 0.12); S.x += k.dt * (2.2 + k.wind * 0.09);
    skyRamp(k, [[0, T3(k, '#1f8cac', '#34287e', '#141a56', 0.2)], [0.5, T3(k, '#48b8b4', '#8c3c94', '#2a2c80', 0.3)], [1, T3(k, '#f8d8a4', '#f07a68', '#5c3890', 0.3)]], 0, H, 14);
    stars(k, S.star, num3(k, 0.15, 0.4, 1));
    /* glowing belt of dust running diagonally, with fine pebbles */
    var dc = [T3(k, '#a8e4c8', '#d8608c', '#4a3c9c'), T3(k, '#ffe8b0', '#ff9a70', '#7c4cb0')], of = MT.floor(S.x * 2);
    for (y = 8; y < H; y++) for (x = 0; x < W; x++) { var d = MT.abs(y - 48 + x * 0.24), v = 1 - d / 15 + (S.n[(y << 8) + ((x + 256000 - of) & 255)] - 0.5) * 0.9; if (v > 0.2) px(x, y, dc[v > 0.72 ? 1 : 0], v > 0.95 ? 0.8 : v > 0.45 ? 0.6 : 0.3); }
    wxBack(k, { au: 34 }); var su = [num3(k, 30, 10, -30), num3(k, 28, 40, 60)]; glow(su[0], su[1], 20, '#fff4c8', S.sv * num3(k, 0.9, 0.8, 0)); aaDisc(su[0], su[1], 4, T3(k, '#ffffff', '#ffe0a0', '#ffe0a0'), S.sv * num3(k, 1, 1, 0));
    var L = light3(k, [-0.6, -0.5, 0.65], [-0.9, 0.2, 0.25], [-0.75, 0.35, -0.35]);
    var fl = rockLut(T3(k, '#ffd8b0', '#ffa884', '#a890e0'), T3(k, '#d89098', '#b04c88', '#6a5cbc'), T3(k, '#a878ac', '#743a8c', '#4a48a8'));
    S.sm.forEach(function (s) { var x0 = (s[0] + S.x * 0.9) % 170 - 20, y0 = 48 - x0 * 0.24 + (s[1] - 0.5) * 24; drawRock(S.m[MT.floor(s[3]) & 3], x0, y0, s[2], s[3] + S.a * 1.5, s[3] + S.a * 2, L, fl); });
    var l2 = rockLut(T3(k, '#ffd0a0', '#ffac80', '#b890e0'), T3(k, '#d88890', '#b04c88', '#5a4ca4'), T3(k, '#9a6ca8', '#663488', '#363488')), l1 = rockLut(T3(k, '#ffe6b0', '#ffc488', '#e0b8ff'), T3(k, '#f08c68', '#d04c70', '#7a5cc4'), T3(k, '#9c5c94', '#5c2c7c', '#3c3890'));
    drawRock(S.m[1], (20 + S.x * 1.2) % 190 - 30, 43 - ((20 + S.x * 1.2) % 190 - 30) * 0.08, 7, S.a * 2.2, S.a * 1.4, L, l2);
    drawRock(S.m[2], (150 + S.x * 1.2) % 190 - 30, 24, 5.5, -S.a * 1.7, S.a * 2.4, L, l2);
    bank(k, 1, 30, 2.4, S.w.cl * 0.9 + S.w.st * 0.7 + S.w.sn * 0.3); cloudGlow(k, 40);
    var by = MT.round(2 * MT.sin(k.t * 0.13)); drawRock(S.m[0], 91, 36 + by, 23, 0.5 + S.a * 0.6, S.a, L, l1);
    drawRock(S.m[3], 14 + 3 * MT.sin(k.t * 0.09), 66, 13, S.a * 0.8, -S.a * 0.9, L, l1);
    /* mining ship hovering left of the big rock */
    S.dk = (S.dk === undefined ? S.w.st : S.dk) + (S.w.st - (S.dk || 0)) * MT.min(1, k.dt * 0.8); var sx = MT.round(45 + 6 * MT.sin(k.t * 0.3) * (1 - S.dk) + 9 * S.dk), sy = MT.round(33 + 6 * MT.sin(k.t * 0.22 + 1) * (1 - S.dk) + 2 * S.dk), li = 0.35 + 0.65 * S.w.li;
    for (i = 0; i < 15; i++) vl(sx + 14 + i, MT.round(sy + 4 - i * 0.28), 2 + MT.floor(i * 0.6), '#fff0a0', li * 0.75 * (1 - i / 22)); glow(sx + 28, sy + 5, 8, '#fff0a0', li * 0.75);
    var wh = T3(k, '#fff8e8', '#ffe0c0', '#c0c4f4'), sd = T3(k, '#c0b0cc', '#a86498', '#6464b0');
    sprite(['....aaaaa.....', '..aaaaaawwa...', '.yyyyyyawwwa..', 'eyyyyyyaaaaal.', 'eyyyyyybbbbbl.', '.bbbbbbbbbb...', '...s....s.....', '..ss...ss.....'], { a: wh, b: sd, y: '#ffb23a', w: win(k, '#2f94b0'), l: '#fff8d0', e: '#ff6a4a', s: sd }, sx, sy);
    for (i = 0; i < 4; i++) px(sx - 1 - i, sy + 3 + (i & 1), '#ffc070', 0.8 - i * 0.18);
    px(sx + 6, sy - 1, '#ff5a4a', 0.5 + 0.4 * MT.sin(k.t * 1.8));
    warn(k, sx + 6, sy - 2); warn(k, 74, 30 + by, 2);
    if (S.fr > 0.03) for (x = 66; x < 116; x++) for (y = 10; y < 40; y++) { var g3 = (y * W + x) * 3; if (MT.pow(x - 91, 2) + MT.pow(y - 36, 2) < 560 && y - by < 22 + 2.5 * MT.sin(x / 5) && fb[g3] + fb[g3 + 1] > fb[g3 + 2] * num3(k, 1.75, 1.3, 1.02) && (y < 30)) px(x, y, '#f0f8ff', S.fr * 0.55); }
    wxTop(k, { d0: 6, hit: function (x, y) { return MT.pow(x - 91, 2) + MT.pow(y - 36, 2) < 400; } });
  }
});

/* ---------- 10 Pulsar ---------- */
W3.add({
  id: 'pulsar', name: 'Pulsar', softDim: true,
  how: 'A huge spinning star sweeps two lighthouse beams across the sky above a small swirling gas ring; a giant companion sun lights the scene by day, sinks at dusk and leaves only the beams at night',
  ev: [
    { id: 'infall', mean: 700, dur: 14, ok: function (q) { return !q.storm; }, night: true, draw: function (e) { var i; for (i = 0; i < 18; i++) { var p = clamp(e.p - i * 0.006, 0, 1), r = 52 * (1 - p * 0.9), th = 3.4 + p * 5; if (MT.sin(th) < 0 && r < 14) continue; er(78 + MT.cos(th) * r, 32 + MT.sin(th) * r * 0.36, 2, 1, i < 3 ? '#ffffff' : '#8affe8', env(e.p, 0.15, 0.85) * (1 - i / 18)); } } },
    { id: 'surveyor', mean: 1000, dur: 20, ok: function (q) { return !q.storm; }, night: true, draw: function (e) { shipAt(-10 + e.p * 70, 24 + e.p * 28, false, env(e.p, 0.1, 0.8)); } }
  ],
  draw: function (c, o) {
    var k = wk(c, o), CX = 78, CY = 32, S = sw(c, k, 'pulsar', function (S) {
      var x, y; S.star = mkStars(60, 64, 19); S.g = mkGlobe(CX, CY, 10, 0.26, bandTex(61, [0, 1, 0, 2, 0, 1, 2, 0, 0, 2, 1, 0, 2, 0, 1, 0], 16, [[40, 26, 13, 7, 2, 1], [120, 38, 15, 7, 2, 1], [205, 28, 12, 7, 2, 1]])); S.a = 0.6; S.sw = 0; S.n = tile(37, 6, 5); S.d = [];
      for (y = 6; y < 60; y++) for (x = 14; x < W; x++) { var dx = x - CX, dy = y - CY, X = dx * 0.966 - dy * -0.259, Y = dx * -0.259 * -1 * -1 + dy * 0.966; X = dx * 0.966 - dy * 0.259; Y = dx * 0.259 + dy * 0.966; var r = MT.sqrt(X * X + Y * Y * 11); if (r > 12 && r < 33) S.d.push([x, y, r, (MT.floor((MT.atan2(Y * 2.9, X) / TAU + 1) * 256 + 1000 - MT.log(r) * 90)) & 255, Y > 0 ? 1 : 0]); }
    }), x, y, i, q;
    S.a += k.dt * (0.5 + k.wf * 0.15); S.rot = (S.rot || 0) + k.dt * 34; S.sw += k.dt * (9 + k.wf * 12);
    skyRamp(k, [[0, T3(k, '#2a7cc0', '#3a267e', '#131652', 0.2)], [0.5, T3(k, '#48a8c4', '#8a3490', '#2a2478', 0.3)], [1, T3(k, '#a8dcc8', '#e8607c', '#52308c', 0.3)]], 0, H, 14);
    stars(k, S.star, num3(k, 0.2, 0.5, 1));
    wxBack(k, { au: 38, amp: 7 });
    /* companion sun, lower left */
    var cy = num3(k, 56, 70, 100), ca = S.sv * clamp((k.el + 0.35) / 0.3, 0, 1); if (ca > 0) { glow(16, cy, 44, T3(k, '#fff0b0', '#ffb070', '#ffb070'), 0.7 * ca); aaDisc(16, cy, 26, T3(k, '#ffd878', '#ff9458', '#ff9458'), 0.6 * ca); aaDisc(16, cy, 21, T3(k, '#ffb858', '#ff6a50', '#ff6a50'), ca); aaDisc(14, cy + 1, 15, T3(k, '#ffcc70', '#ff8258', '#ff8258'), ca); }
    var dl = grad.bind(null, [[0, T3(k, '#6a5ab8', '#6a2c8c', '#3a3aa0')], [0.35, T3(k, '#e87a90', '#e04a80', '#8a48c0')], [0.65, T3(k, '#ffc070', '#ff9a5a', '#e87ac0')], [1, T3(k, '#fffbe0', '#fff0b8', '#ffe8f4')]]), lut = []; for (i = 0; i < 12; i++) lut.push(dl(i / 11));
    function discPx(fr) { var so = MT.floor(S.sw); for (i = 0; i < S.d.length; i++) { q = S.d[i]; if (q[4] !== fr) continue; var r = q[2], n = S.n[(clamp(MT.floor(r * 0.9), 0, 63) << 8) + ((q[3] - so + 25600) & 255)], v = 1.3 - r / 27 + (n - 0.5) * 0.75; if (v < 0.1) continue; px(q[0], q[1], lut[clamp(MT.floor(v * 11), 0, 11)], MT.min(0.96, v * 2.2)); } }
    /* beam: 3-D cone precessing about the tilted spin axis */
    var sp = MT.cos(S.a) * 0.9, near = MT.sin(S.a), an = -PI / 2 + 0.26 + sp, bx = MT.cos(an), by = MT.sin(an), b1 = C(T3(k, '#f4ffff', '#d8f8ff', '#a8f8ff')), b2 = C(T3(k, '#c0fff0', '#8ae8ff', '#4ac8ff'));
    function beam(s) { var br = 0.84 + 0.14 * near * s; for (y = 0; y < H; y++) for (x = 0; x < W; x++) { var dx = x - CX, dy = y - CY, u = (dx * bx + dy * by) * s; if (u < 2) continue; var w = 2.6 + u * 0.2, v = MT.abs(dx * by - dy * bx); if (v > w) continue; var a = br * (1 - v / w * 0.65) * clamp(1.2 - u / 110, 0, 1) * (inZone(x, y) ? 0.55 : 1); px(x, y, v < w * 0.45 ? b1 : b2, a); } }
    discPx(0); if (near > 0) { beam(-1); beam(1); } else { beam(1); beam(-1); }
    glow(CX, CY, 25, T3(k, '#d8ffff', '#ffe8ff', '#8ae0ff'), 0.95);
    drawGlobe(S.g, [T3(k, '#ffffff', '#ffffff', '#ffffff'), T3(k, '#e0faff', '#e8f4ff', '#d0f6ff'), T3(k, '#b0ecff', '#c4e0ff', '#a0e8ff')], T3(k, '#7cc8f4', '#9a9cf0', '#58a0f0'), [bx * 0.3, by * 0.3, 1], S.rot, null, 0.5);
    [1, -1].forEach(function (s) { if (near * s > -0.75) { glow(CX + bx * 8 * s, CY + by * 8 * s, 6, '#ffffff', 0.95); for (i = 0; i < 9; i++) rect(MT.round(CX + bx * (8 + i) * s) - 1, MT.round(CY + by * (8 + i) * s) - 1, 3, 2, '#ffffff', 0.8 * (1 - i / 9)); } });
    discPx(1);
    bank(k, 2, 40, 2.6, S.w.cl * 0.92 + S.w.st * 0.75 + S.w.sn * 0.35); cloudGlow(k, 50);
    wxTop(k, { d0: 6, hit: function (x, y) { return MT.pow(x - CX, 2) + MT.pow(y - CY, 2) < 90; } });
  }
});
