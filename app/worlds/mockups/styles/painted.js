/* painted: gouache skies. Clouds are clusters of lit discs baked to tone+cover maps, coloured per frame through a 16 step ramp. */
/* local fast paths: closure Math and direct framebuffer writes (this style never clips) */
var Math = root.Math;
function mix(a, b, t) { if (typeof a === 'string') a = C(a); if (typeof b === 'string') b = C(b); return [(a[0] + (b[0] - a[0]) * t + 0.5) | 0, (a[1] + (b[1] - a[1]) * t + 0.5) | 0, (a[2] + (b[2] - a[2]) * t + 0.5) | 0]; }
function px(x, y, q, a) {
  if (!(x >= 0 && y >= 0 && x < W && y < H)) return; if (typeof q === 'string') q = C(q);
  var i = ((y | 0) * W + (x | 0)) * 3;
  if (a === undefined || a >= 1) { fb[i] = q[0]; fb[i + 1] = q[1]; fb[i + 2] = q[2]; }
  else if (a > 0) { fb[i] += (q[0] - fb[i]) * a; fb[i + 1] += (q[1] - fb[i + 1]) * a; fb[i + 2] += (q[2] - fb[i + 2]) * a; }
}
function rect(x, y, w, h, q, a) { var i, j, x0 = Math.max(0, Math.floor(x)), y0 = Math.max(0, Math.floor(y)), x1 = Math.min(W, Math.floor(x) + w), y1 = Math.min(H, Math.floor(y) + h); q = C(q); for (j = y0; j < y1; j++) for (i = x0; i < x1; i++) px(i, j, q, a); }
function hl(x, y, w, q, a) { rect(x, y, w, 1, q, a); }
function vl(x, y, h, q, a) { rect(x, y, 1, h, q, a); }
function disc(cx, cy, r, q, a) { var rr = r * r + r * 0.6, i, j; q = C(q); for (j = -r; j <= r; j++) for (i = -r; i <= r; i++) if (i * i + j * j <= rr) px(cx + i, cy + j, q, a); }
/* soft glow: screens toward the colour instead of adding, so it never clips to white */
function halo(cx, cy, r, q, a) {
  var i, j, rr = r * r, v; q = C(q); cx |= 0; cy |= 0;
  for (j = Math.max(-r, -cy); j <= r && cy + j < H; j++) for (i = Math.max(-r, -cx); i <= r && cx + i < W; i++) { v = i * i + j * j; if (v >= rr) continue; v = 1 - Math.sqrt(v) / r; v *= a * (0.5 + 0.5 * v) * 1.5; var n = ((cy + j) * W + cx + i) * 3, f = 1 / 255; fb[n] += (255 - fb[n]) * q[0] * f * v; fb[n + 1] += (255 - fb[n + 1]) * q[1] * f * v; fb[n + 2] += (255 - fb[n + 2]) * q[2] * f * v; }
}
function haze(k, yc, half, mx) {
  if (k.haze < 0.04) return; var y, x, q = T3(k, '#e6eaf0', '#f0a088', '#6a6cac'), i, v;
  for (y = Math.max(0, yc - half); y < Math.min(H, yc + half); y++) { v = k.haze * mx * (1 - Math.abs(y - yc) / half); for (x = 0, i = y * W * 3; x < W; x++, i += 3) { fb[i] += (q[0] - fb[i]) * v; fb[i + 1] += (q[1] - fb[i + 1]) * v; fb[i + 2] += (q[2] - fb[i + 2]) * v; } }
}
var BK = {};
function bk(id, fn) { return BK[id] || (BK[id] = fn()); }
/* time of day blend of three colours */
function T3(k, d, u, n) { return k.el >= 0.12 ? mix(u, d, clamp((k.el - 0.12) / 0.5, 0, 1)) : mix(n, u, clamp((k.el + 0.4) / 0.5, 0, 1)); }
/* ground colour: time, overcast, snow cover (sn = how much it takes), lightning */
function gr(k, d, u, n, sn) {
  var q = T3(k, d, u, n);
  if (k.cv > 0.02) q = mix(q, k.gG, k.cv * (0.2 + 0.08 * k.rn + 0.08 * k.sm));
  if (sn && k.sa > 0.02) q = mix(q, k.gS, k.sa * sn);
  if (k.fl > 0) q = mix(q, '#dfe6ff', k.fl * 0.25);
  return q;
}
/* weather palettes: [sky top, mid, horizon] and cloud ramp shadow..light, by day; dusk and night are derived */
var WX = {
  cloudy: [['#b6bace', '#cfcfdc', '#eee6de'], ['#757ca2', '#8f96b6', '#aeb3cc', '#cdcfde', '#f0ebec']],
  snow: [['#a4aec8', '#bec7da', '#e2e6ee'], ['#929cba', '#acb6ce', '#c6cedf', '#dfe4ee', '#f8f9fc']],
  rain: [['#5c6886', '#76829e', '#a0aabc'], ['#4c5676', '#626d8c', '#7b86a2', '#98a2b8', '#b8c0ce']],
  storm: [['#4a5278', '#808cae', '#f0dcb4'], ['#46467a', '#58588e', '#66669c', '#7878ac', '#aca4d4']]
};
(function () { for (var n in WX) WX[n] = WX[n].map(function (L) { return L.map(function (q, i) { var f = i / (L.length - 1); return [C(q), mix(scl(q, 0.86), f > 0.6 ? '#d87c80' : '#6a3c80', 0.36), mix(scl(q, 0.34 + 0.3 * f), '#222c68', 0.45)]; }); }); })();
function wxc(k, g, i) { function f(n) { var q = WX[n][g][i]; return T3(k, q[0], q[1], q[2]); } var q = f('cloudy'); if (k.sn > 0.01) q = mix(q, f('snow'), k.sn); if (k.rn > 0.01) q = mix(q, f('rain'), k.rn); if (k.sm > 0.01) q = mix(q, f('storm'), k.sm); return q; }
function setup(c, o) {
  var k = wk(c, o), p = c.st.pt, i, e = 1 - Math.exp(-k.dt * 0.9), tg = { cv: k.cloudy ? 1 : 0, rn: k.rain ? 1 : 0, sm: k.storm ? 1 : 0, sn: k.snow ? 1 : 0 };
  if (!p) p = c.st.pt = { cv: tg.cv, rn: tg.rn, sm: tg.sm, sn: tg.sn, D: [], F: [], P: [], ge: 0, gx: 80, wd: 0 };
  for (i in tg) { p[i] += (tg[i] - p[i]) * e; if (Math.abs(p[i] - tg[i]) < 0.004) p[i] = tg[i]; k[i] = p[i]; }
  /* lightning becomes a slow swell of light: about a second and a half, eased both ways */
  if (k.fl > 0.8 && p.ge <= 0) { p.ge = 1; p.gx = k.s.lx; } p.ge = Math.max(0, p.ge - k.dt * 0.7); k.fl = p.ge > 0 ? Math.pow(Math.sin(p.ge * PI), 2) * k.sm : 0; k.gx = p.gx;
  k.p = p; k.lights = k.lights || k.storm; k.fair = 1 - k.cv; k.sl = 0.14 + k.wf * 0.75;
  if (k.cv > 0.02) { k.WS = [0, 1, 2].map(function (i) { return wxc(k, 0, i); }); k.WR = [0, 1, 2, 3, 4].map(function (i) { return wxc(k, 1, i); }); }
  k.gG = mix(mix(T3(k, '#a4b2c8', '#8a6c90', '#2c3868'), T3(k, '#5c7ca4', '#604c80', '#222e5c'), k.rn), T3(k, '#34547e', '#443868', '#1a2450'), k.sm); k.gS = T3(k, '#f4f8ff', '#f0c4d0', '#8e9cd6');
  return k;
}
function stars(k, a, b, n, seed) { if (k.cv < 0.97) wStars(k, a, b, n, seed, 1 - k.cv); }
/* light comes from upper left (lx<0) or upper right */
function render(m, D, lx, gl) {
  var w = m.w, h = m.h, V = m.v, A = m.a, i, x, y, ly = -0.72, lz = 0.38;
  V.fill(0); A.fill(0);
  for (i = 0; i < D.length; i++) {
    var d = D[i], rx = d[2], ry = d[3] || rx, b = d[4] || 0, x0 = Math.max(0, Math.floor(d[0] - rx - 1)), x1 = Math.min(w - 1, Math.ceil(d[0] + rx + 1)), y0 = Math.max(0, Math.floor(d[1] - ry - 1)), y1 = Math.min(h - 1, Math.ceil(d[1] + ry + 1)), rm = Math.min(rx, ry);
    for (y = y0; y <= y1; y++) for (x = x0; x <= x1; x++) {
      var u = (x - d[0]) / rx, v = (y - d[1]) / ry, q = Math.sqrt(u * u + v * v), cv = (1 - q) * rm + 0.6; if (cv <= 0) continue; if (cv > 1) cv = 1;
      var l = u * lx + v * ly + Math.sqrt(Math.max(0, 1 - q * q)) * lz, tn = clamp(0.44 + 0.5 * l, 0, 1);
      tn = (tn * (1 - gl) + gl * (1 - (y / h)) - 0.5) * 1.22 + 0.46 + b;
      var j = y * w + x; V[j] += (tn - V[j]) * (A[j] < 0.05 ? 1 : cv); if (cv > A[j]) A[j] = cv;
    }
  }
  return m;
}
function mkm(w, h) { return { w: w, h: h, v: new Float32Array(w * h), a: new Float32Array(w * h) }; }
function rim(m, dx, xm) { /* bright edge where the silhouette meets sky on the lit side */
  var w = m.w, h = m.h, x, y; for (y = 1; y < h; y++) for (x = 1; x < (xm || w - 1); x++) { var j = y * w + x; if (m.a[j] > 0.5 && (m.a[j - w] < 0.45 || m.a[j + dx] < 0.45) && m.v[j] > 0.45) m.v[j] = Math.max(m.v[j], 0.97); }
  return m;
}
function soft(m, n) { /* dissolve the base */
  var x, y; for (y = Math.max(0, m.h - n); y < m.h; y++) for (x = 0; x < m.w; x++) m.a[y * m.w + x] *= (m.h - y) / (n + 1); return m;
}
function wrapD(D, w) { var o = [], i; D.forEach(function (d) { for (i = -1; i <= 1; i++) if (d[0] + i * w > -d[2] - 2 && d[0] + i * w < w + d[2] + 2) o.push([d[0] + i * w, d[1], d[2], d[3], d[4]]); }); return o; }
/* heap: rows of puffs from the back top down to the front base; prof(f) = half width at height f */
function heap(r, cx, base, ht, prof, r0, r1, sq) {
  var D = [], n = Math.max(2, Math.round(ht / (r0 * 0.62))), i, x, f, R, hw;
  for (i = n; i >= 0; i--) { f = i / n; R = r0 + (r1 - r0) * f; hw = prof(f);
    for (x = -hw + R * 0.4 * r(); x <= hw; x += R * (0.85 + r() * 0.5)) { var e = hw > 0 ? Math.abs(x) / hw : 0, q = R * (0.78 + r() * 0.42) * (1 - e * 0.22); D.push([cx + x, base - f * ht + (r() - 0.5) * R * 0.7 + e * R * 0.35, q, q * (sq || 1)]); } }
  return D;
}
function ramp(st, n) { var o = [], i; for (i = 0; i < 16; i++) { var t = i / 15 * (st.length - 1), j = Math.min(st.length - 2, Math.floor(t)); o.push(mix(st[j], st[j + 1], t - j)); } return o; }
var RD = ['#5c8cdc', '#8ab4f0', '#c2dafa', '#fcfdff', '#fff0c8'], RU = ['#6a4c9c', '#a85c9e', '#ee8684', '#ffbe80', '#fff0b4'], RN = ['#26306e', '#35428c', '#5060ac', '#8494d6', '#d2dcff'], RS = ['#5a6a8c', '#7484a4', '#94a4be', '#b8c6d8', '#dfe6ee'];
function cramp(k, d, u, n, wx) {
  d = d || RD; u = u || RU; n = n || RN; var o = [], i, a = k.cv * (wx === undefined ? 0.92 : wx);
  for (i = 0; i < 5; i++) { var q = T3(k, d[i], u[i], n[i]); if (a > 0.02) q = mix(q, k.WR[i], a); if (k.fl > 0) q = mix(q, '#d8d0f4', k.fl * 0.16); o.push(q); }
  return ramp(o);
}
/* blit tone map; wrap repeats in x; off(y) shifts rows */
function blit(m, X, Y, R, al, wrap, off, ton) {
  var w = m.w, x, y, a = al === undefined ? 1 : al; X = Math.round(X); Y = Math.round(Y); if (a < 0.02) return;
  for (y = Math.max(0, -Y); y < m.h && y + Y < H; y++) {
    var ox = X + (off ? Math.round(off(y)) : 0), xa = wrap ? 0 : Math.max(0, ox), xb = wrap ? W : Math.min(W, ox + w);
    for (x = xa; x < xb; x++) {
      var mx = x - ox; if (wrap) mx = ((mx % w) + w) % w;
      var j = y * w + mx, q = m.a[j] * a; if (q < 0.04) continue; if (q > 1) q = 1;
      var tn = ((m.v[j] + (ton ? ton(mx, y) : 0)) * 16) | 0, cc = R[tn < 0 ? 0 : tn > 15 ? 15 : tn], i = ((y + Y) * W + x) * 3;
      fb[i] += (cc[0] - fb[i]) * q; fb[i + 1] += (cc[1] - fb[i + 1]) * q; fb[i + 2] += (cc[2] - fb[i + 2]) * q;
    }
  }
}
function row(y, q) { if (y < 0 || y >= H) return; for (var x = 0, i = y * W * 3; x < W; x++, i += 3) { fb[i] = q[0]; fb[i + 1] = q[1]; fb[i + 2] = q[2]; } }
function g3(s, t) { return t < 0.5 ? mix(s[0], s[1], t * 2) : mix(s[1], s[2], t * 2 - 1); }
function sky(k, d, u, n, y1) {
  var y, s = [0, 1, 2].map(function (i) { var q = T3(k, d[i], u[i], n[i]); if (k.cv > 0.02) q = mix(q, k.WS[i], k.cv * 0.97); return k.fl > 0 ? mix(q, '#c8c0ec', k.fl * 0.2) : q; });
  k.hz = s[2]; k.top = s[0];
  for (y = 0; y < y1; y++) row(y, g3(s, y / (y1 - 1)));
}
var SD = ['#2f86ea', '#64b0f8', '#bfe6fb'], SU = ['#5a52b4', '#d8648e', '#ffb070'], SN = ['#1a2466', '#28367e', '#46529c'];
function sun(k, x, y, r, hot) { var a = k.sunA * Math.pow(k.fair, 1.5) * clamp((y + 8) / 10, 0, 1); if (a < 0.03) return; halo(x, y, r * 4, T3(k, '#fff0b0', '#ff9a50', '#ff9a50'), 0.42 * a); disc(x, y, r, T3(k, '#fff8d8', hot || '#ffe08a', '#ffb060'), a); }
function moon(k, x, y, r) { var a = (1 - k.sunA) * Math.pow(k.fair, 1.5); if (a < 0.03) return; halo(x, y, r * 4, '#5a70c8', 0.4 * a); disc(x, y, r, '#f6f0d8', a); disc(x + 1, y - 1, 1, '#d8d4cc', a); px(x - 2, y + 1, '#d8d4cc', a); }
/* weather sky, painted per world (id, seed, horizon, lump size):
   overcast = two decks of stratocumulus rolls shrinking to the horizon with pale breaks; rain = low nimbus, ragged hem, scud and far curtains; storm = slate towers glowing within under the same hem */
function wsky(k, id, seed, HY, r0) {
  if (k.cv < 0.02) return;
  var x, y, i, w = 200, R = ramp(k.WR), a1 = k.cv * (1 - k.rn), hN = Math.round(HY * 0.72);
  if (a1 > 0.02) {
    var far = bk('wf' + id, function () { var r = rng(seed), D = [], j, i, h = Math.round(HY * 0.55); for (j = 3; j >= 0; j--) { var q = r0 * (0.92 - j * 0.17), y = h * (0.2 + j * 0.23); for (i = 0; i < w; i += q * 1.5) if (N1(i * 0.06 + j * 31 + seed) > 0.42) D.push([i + r() * q, y + r() * q * 0.3, q * (1.1 + r() * 0.6), q * (0.42 + r() * 0.12), 0.08]); } return render(mkm(w, h + 2), wrapD(D, w), -0.45, 0); });
    var near = bk('wn' + id, function () { var r = rng(seed + 9), D = [], j, i, h = Math.round(HY * 0.56); for (j = 2; j >= 0; j--) { var q = r0 * (1.75 - j * 0.3), y = j * h * 0.32 + 1; for (i = 0; i < w; i += q * 1.05) if (N1(i * 0.045 + j * 23 + seed) > (j ? 0.4 : 0.24)) D.push([i + r() * q * 0.8, y + r() * q * 0.4, q * (1 + r() * 0.5), q * (0.5 + r() * 0.16), -0.06 + j * 0.05]); } return render(mkm(w, h + 4), wrapD(D, w), -0.45, 0); });
    blit(far, k.dr * 0.45, Math.round(HY * 0.42), R.map(function (q) { return mix(q, k.hz, 0.3); }), a1, true); blit(near, 40 + k.dr * 1.1, -1, R, a1, true);
  }
  if (k.rn > 0.02) {
    if (k.sm > 0.02) {
      /* one unbroken mass: a dark ceiling, great round billows bulging out of it, a lumpy hanging hem; clear air only under the hem */
      var ms = bk('wm' + id, function () { var r = rng(seed + 5), D = [], i, j, n, u = HY / 50, hem = function (x) { return HY * (0.6 + 0.24 * N1(x * 0.04 * 8 / 8 + seed)); };
        for (j = 0; j < 4; j++) for (i = 0; i < w; i += 7) D.push([i + r() * 6, hem(i) * (j / 3.4) + r() * 4 - 2, (8 + r() * 4), (6 + r() * 3) * Math.max(0.7, u), -0.14]);
        for (i = 0; i < w; i += 5) D.push([i + r() * 5, hem(i) - 1 + r() * 4 * u, 3 + r() * 4, 2.4 + r() * 3 * u, -0.2]);
        for (n = 0; n < 9; n++) { var X = n * w / 9 + r() * 12, B = (9 + r() * 8) * Math.max(0.62, u), Y = hem(X) * (0.3 + 0.42 * r()); D.push([X, Y, B * 1.15, B * 0.9, -0.1]);
          for (i = 0; i < 9; i++) { var an = -PI * (0.02 + 0.96 * r()) - 0.3, q = B * (0.3 + r() * 0.24); D.push([X + Math.cos(an) * B * 0.85, Y + Math.sin(an) * B * 0.6, q * 1.1, q, -0.02 - 0.12 * r()]); }
          for (i = 0; i < 7; i++) { q = B * (0.26 + r() * 0.22); D.push([X + (r() - 0.5) * B * 1.5, Y + r() * B * 0.75, q * 1.2, q, -0.1 - 0.12 * r()]); } }
        return render(mkm(w, HY + 4), wrapD(D, w), -0.7, 0); });
      blit(ms, k.dr * 0.3, 0, R, k.sm, true);
      if (k.fl > 0.01) for (y = 0; y < HY; y++) for (x = Math.max(0, k.gx - 30 | 0); x < W && x < k.gx + 30; x++) { var dd = 1 - Math.sqrt((x - k.gx) * (x - k.gx) + (y - HY * 0.62) * (y - HY * 0.62) * 1.8) / 30; if (dd > 0) px(x, y, '#e4d4ff', dd * k.fl * 0.75); }
    }
    /* distant curtains */
    for (x = 0; x < W + 14; x++) { var c0 = clamp((N1(x * 0.055 - k.dr * 0.035 + seed) - 0.42) * 2.6, 0, 1) * k.rn * (0.62 + 0.38 * N1(x * 0.7 - k.dr * 0.5)); if (c0 > 0.03) for (y = Math.round(HY * 0.4); y < HY; y++) px(x - Math.round((y - HY * 0.4) * k.sl * 0.8), y, k.WR[0], c0 * 0.6 * (1 - k.sm * (1 - clamp((y - HY * 0.55) / (HY * 0.25), 0, 1)))); }
    var nim = bk('wr' + id, function () { var r = rng(seed + 3), D = [], i, j, q = r0 * 1.35, h = hN; for (i = 0; i < w; i += 4) if (N1(i * 0.11 + seed) > 0.45) D.push([i, h * (0.62 + N1(i * 0.07 + 40) * 0.24), 3 + r() * 3, 1.6 + r() * 1.6, -0.26]); for (j = 3; j >= 0; j--) for (i = 0; i < w; i += q * 1.1) D.push([i + r() * q, h * (0.02 + j * 0.19) + r() * q * 0.4 + (j === 3 ? (N1(i * 0.09 + seed) - 0.5) * h * 0.2 : 0), q * (0.95 + r() * 0.5), q * (0.5 + r() * 0.2), 0.04 - j * 0.07]); return render(mkm(w, h), wrapD(D, w), -0.45, 0); });
    blit(nim, k.dr * 0.85, -Math.round(k.sm * HY * 0.36), R, k.rn * (1 - k.sm), true);
    var sc = bk('wu' + id, function () { var r = rng(seed + 7), D = [], i; for (i = 0; i < 26; i++) { var X = r() * w, Y = 3 + r() * 4; D.push([X, Y, 4 + r() * 5, 1.2 + r()], [X + 4, Y - 1, 3 + r() * 3, 1.4 + r()]); } return render(mkm(w, 10), wrapD(D, w), -0.4, 0); });
    blit(sc, 90 + k.dr * 1.9, Math.round(HY * (0.5 - k.sm * 0.2)), R.map(function (q) { return mix(q, k.WR[0], 0.4); }), k.rn * (0.85 - k.sm * 0.5), true);
  }
}
/* precipitation: long streaks sharing one slant, with little crowns where they land (rings when o.ring), or soft flakes */
function precip(k, ya, yb, ring) {
  var p = k.p, D = p.D, F = p.F, P = p.P, i, j, q, n = Math.round(k.rn * (112 + 48 * k.sm)), sl = k.sl, v = 78 + 34 * k.sm;
  if (n > 0 || D.length) {
    var c1 = T3(k, '#f4f8ff', '#ffe4ec', '#c4d2ff'), c2 = T3(k, '#c2d2f0', '#d0a8cc', '#7c90d8'); if (k.pc) { c1 = k.pc[0]; c2 = k.pc[1]; }
    while (D.length < n) D.push({ x: 0, y: 99, l: 99, f: 1 }); if (D.length > n) D.length = n;
    for (i = 0; i < D.length; i++) { q = D[i]; q.y += v * q.f * k.dt; q.x += v * q.f * sl * k.dt;
      if (q.y > q.l) { if (q.y < 90 && q.f > 0.9 && P.length < 40) P.push({ x: q.x, y: q.l, a: 0 }); q.f = i % 3 ? 1 : 0.72; q.l = ya + Math.random() * (yb - ya); q.y = q.l > 90 ? 0 : -Math.random() * 50; if (D.fresh === undefined) q.y = Math.random() * 60; q.x = Math.random() * (W + sl * 64) - sl * 64; }
      var L = q.f < 0.9 ? 3 : 4 + (k.sm > 0.5 ? 2 : 1); for (j = 0; j < L; j++) if (q.y - j < q.l) px(q.x - j * sl, q.y - j, j < 2 && L > 3 ? c1 : c2, (q.f < 0.9 ? 0.6 : 0.95) * (1 - j / L * 0.55)); }
    D.fresh = 1;
  }
  for (i = P.length - 1; i >= 0; i--) { q = P[i]; q.a += k.dt; var f = q.a / (ring ? 0.7 : 0.28); if (f > 1) { P.splice(i, 1); continue; }
    if (ring && ring(q.x, q.y)) { var r = 1 + f * 4; hl(q.x - r, q.y, 2, c1 || '#e0ecff', 0.8 * (1 - f)); hl(q.x + r - 1, q.y, 2, c1 || '#e0ecff', 0.8 * (1 - f)); hl(q.x - r * 0.5, q.y - 1, r, c1 || '#e0ecff', 0.4 * (1 - f)); }
    else if (f < 0.6 || !ring) { px(q.x - 1 - f * 2, q.y - 1 - f, c1 || '#e0ecff', 0.8 * (1 - f)); px(q.x + 1 + f * 2, q.y - 1 - f, c1 || '#e0ecff', 0.8 * (1 - f)); px(q.x, q.y, c1 || '#e0ecff', 0.6 * (1 - f)); } }
  n = Math.round(k.sn * 64); while (F.length < n) F.push({ x: Math.random() * 150 - 10, y: Math.random() * 64, v: 5 + Math.random() * 6, h: Math.random() * 6, l: ya + Math.random() * (yb - ya), b: Math.random() < 0.4 }); if (F.length > n) F.length = n;
  for (i = 0; i < F.length; i++) { q = F[i]; q.y += q.v * k.dt; q.x += (2 + k.wind * 0.35) * k.dt; if (q.y > q.l) { q.y = -2; q.x = Math.random() * 150 - 20; } if (q.x > 132) q.x -= 142; var X = Math.round(q.x + Math.sin(k.t * 0.9 + q.h) * 1.6), Y = Math.round(q.y), w0 = k.pc ? k.pc[2] : T3(k, '#ffffff', '#fff0f4', '#dfe6ff'); if (q.b) rect(X, Y, 2, 2, w0, 0.92); else px(X, Y, w0, 0.85); }
}
/* the wind-smoothed noise strip used everywhere */
var NT = (function () { var a = new Float32Array(2048), i, u, f; for (i = 0; i < 2048; i++) { u = i >> 3; f = (i & 7) / 8; f = f * f * (3 - 2 * f); a[i] = hsh(u * 3.7 + 2) * (1 - f) + hsh(((u + 1) & 255) * 3.7 + 2) * f; } return a; })();
function N1(x) { x *= 8; var i = Math.floor(x), f = x - i, a = NT[i & 2047]; return a + (NT[(i + 1) & 2047] - a) * f; }
/* cloud lying below us loses its sun in a storm */
function gloom(R, k) { return k.sm > 0.02 ? R.map(function (q, i) { return mix(q, k.WR[i > 9 ? 2 : 1], k.sm * 0.5); }) : R; }
function wisp(R, k) { return R.map(function (q) { return mix(q, '#ffffff', 0.7 * k.dayF * (1 - k.cv * 0.6)); }); }
function N1(x) { x *= 8; var i = Math.floor(x), f = x - i, a = NT[i & 2047]; return a + (NT[(i + 1) & 2047] - a) * f; }
function cirrus(id, seed, w, h, lo, tilt) { return bk('cir' + id, function () { var m = mkm(w, h), x, y; for (y = 0; y < h; y++) for (x = 0; x < w; x++) { var e = Math.min(1, x / 14, (w - x) / 14, y / 4, (h - y) / 4), v = wfbm(x * 0.045 + seed, (y + tilt * Math.sin(x * 0.035 + seed) * 7 + x * 0.06) * 0.3 + seed); m.a[y * w + x] = clamp((v - lo) * 3.4, 0, 0.9) * e; m.v[y * w + x] = clamp(0.35 + v * 0.8, 0, 1); } return m; }); }
function blade(x, y, h, ln, q, q2) { for (var j = 0; j < h; j++) { var f = j / h; px(x + Math.round(ln * f * f), y - j, f > 0.6 ? q2 : q); } }

/* ---------- 1 Cumulus Meadow ---------- */
W3.add({ id: 'cumulusmeadow', name: 'Cumulus Meadow', how: 'The tower billows slowly upward; bright gusts comb across the whole meadow while swallows loop; overcast rolls in, rain drags curtains over the grass, storm raises glowing slate towers',
  ev: [
    { id: 'plane', mean: 700, dur: 16, noNight: true, ok: function (q) { return !q.storm; }, draw: function (e, q) { var x = -8 + e.p * 112, y = 38 - e.p * 13, i, a = env(e.p, 0.05, 0.85); for (i = 3; i < 26; i++) ep(x - i, y + i * 0.116, '#ffffff', a * 0.7 * (1 - i / 26)); er(x - 2, y, 5, 1, '#e8503c', a); er(x - 1, y - 1, 2, 3, '#fff4e0', a); ep(x - 3, y - 1, '#e8503c', a); } },
    { id: 'seeds', mean: 600, dur: 14, ok: function (q) { return !q.rain && !q.snow; }, start: function (e) { e.s = []; for (var i = 0; i < 16; i++) e.s.push([rR(50, 90), rR(0, 0.35), rR(0, 6), rR(0.6, 1.2)]); }, draw: function (e) { e.s.forEach(function (s) { var p = (e.p - s[1]) / 0.65; if (p < 0 || p > 1) return; var x = s[0] + p * 34 * s[3] - 14, y = 56 - p * 34 * s[3] + Math.sin(p * 9 + s[2]) * 2; if (x < 95) er(x, y, 2, 1, '#ffffff', env(p, 0.1, 0.7)); }); } }
  ],
  draw: function (c, o) {
    var k = setup(c, o), t = k.t, x, y, i, HY = 47;
    sky(k, SD, SU, SN, HY); stars(k, 0, 36, 34, 11); moon(k, 34, 25, 4);
    var R = cramp(k), S = c.st.cm;
    if (!S) { S = c.st.cm = { m: mkm(100, 50), D: heap(rng(31), 77, 47, 26, function (f) { return 15 - f * 7; }, 6.5, 5).concat(heap(rng(23), 53, 47, 38, function (f) { return f < 0.3 ? 24 - f * 14 : f < 0.62 ? 17 : 19 - (f - 0.62) * 26; }, 7.5, 6.4), heap(rng(8), 27, 47, 15, function (f) { return 17 * (1 - f * 0.7); }, 5.5, 4.5), heap(rng(15), 62, 48, 7, function (f) { return 30 * (1 - f * 0.5); }, 5, 4.4)), n: 0 }; }
    var lo = bk('cmlow', function () { var r = rng(5), D = [], i, w = 160; for (i = 0; i < 9; i++) D = D.concat(heap(r, i * 18 + r() * 8, 14, 3 + r() * 6, function (f) { return 9 * (1 - f * 0.7); }, 3.2, 2.4)); return rim(render(mkm(w, 15), wrapD(D, w), -0.6, 0.3), -1); });
    blit(lo, k.dr * 0.1, HY - 14, R.map(function (q) { return mix(q, k.hz, 0.4); }), k.fair, true);
    if (S.n++ % 8 === 0) { var D = S.D.map(function (d, i) { var g = Math.sin(t * 0.22 + i * 1.7); return [d[0] + Math.sin(t * 0.13 + i) * 0.7, d[1] - g * 0.9, d[2] + g * 0.6]; }); rim(render(S.m, D, -0.62, 0.3), -1); }
    blit(S.m, 34 + Math.sin(k.dr * 0.012) * 5, -1, R, k.fair);
    wsky(k, 'cm', 3, 47, 8);
    /* far woods then meadow */
    var w1 = gr(k, '#4f9fae', '#8a5a8e', '#2c4a80', 0.4), w2 = gr(k, '#3f9478', '#74507c', '#264670', 0.3);
    for (x = 0; x < W; x++) { vl(x, HY - 2 - Math.round(N1(x * 0.11) * 3), 5, w1); vl(x, HY - Math.round(N1(x * 0.23 + 60) * 2.6), 4, w2); }
    var gA = gr(k, '#b4ec62', '#f0a868', '#4a7ca0', 0.8), gB = gr(k, '#4cba5e', '#b0607c', '#2c5a84', 0.75), hi = gr(k, '#e2fa92', '#ffd08a', '#7cb0c4', 0.9);
    /* gusts: wide bright swathes combing across the grass, darker troughs between, crossing the whole meadow */
    S.w = (S.w || 0) + k.dt * (0.34 + k.wf * 1.1); var dk = mix(gB, gr(k, '#2c8a62', '#7c4478', '#22487a', 0.5), 0.5);
    for (y = HY; y < H; y++) { var f = (y - HY) / (H - HY), g = mix(gA, gB, f), g2 = mix(g, hi, 0.8), g0 = mix(g, dk, 0.5), z = 1 / (0.3 + f); row(y, g);
      for (x = 0; x < W; x++) { var v = N1((x - 64) * z * 0.04 + 90 - S.w + f * 2.4 + Math.sin(x * 0.05 + y) * 0.04); if (v > 0.56) px(x, y, g2, Math.min(0.9, (v - 0.56) * 7) * (1 - k.rn * 0.35)); else if (v < 0.4) px(x, y, g0, Math.min(0.8, (0.4 - v) * 6)); } }
    /* swallows skimming the grass in long loops, fair weather only */
    var sa = k.fair * (1 - k.nightF); if (sa > 0.05) for (i = 0; i < 3; i++) { var u = t * (0.36 + i * 0.05) + i * 2.1, bx = 46 + Math.cos(u) * (36 - i * 6), by = 38 + Math.sin(u * 2) * 8 - i * 3, wu = Math.sin(t * 6 + i * 2) > 0 || Math.sin(u * 2) > 0.5 ? -1 : 1, bq = gr(k, '#2c4488', '#4a2c68', '#2a3470', 0); bx = Math.round(bx); by = Math.round(by); rect(bx - 1, by, 3, 1, bq, sa); rect(bx - 3, by + wu, 2, 1, bq, sa); rect(bx + 2, by + wu, 2, 1, bq, sa); px(bx - (Math.sin(u) > 0 ? -2 : 2), by, bq, sa); }
    /* foreground strokes and flowers */
    var b1 = gr(k, '#2f9c60', '#84487a', '#224a78', 0.4), b2 = gr(k, '#8ee06a', '#e88a70', '#4c88a4', 0.7);
    for (i = 0; i < 24; i++) { x = [60, 70, 83, 97, 109, 121][i >> 2] + (i & 3) * 1.5; var h = [6, 10, 8, 5][i & 3] * (0.75 + hsh(i >> 2) * 0.35) + (x > 104 ? 4 : 0), ln = (0.8 + k.wf * 7) * (1 + 0.8 * Math.sin(k.sw * 1.1 - x * 0.07)); h *= 1 - k.sm * 0.25; blade(Math.round(x), 63, h, ln, b1, b2);
      if ((i & 3) === 1 || (i & 3) === 3 && x < 90) { var fx = Math.round(x) + Math.round(ln), fy = 63 - Math.round(h); rect(fx - 1, fy - 1, 3, 2, gr(k, ['#ffffff', '#ff7a8a', '#ffd84a'][(i >> 2) % 3], ['#ffe8d0', '#ff7a7a', '#ffc04a'][(i >> 2) % 3], '#aebcf0', 0)); } }
    haze(k, HY, 8, 0.4 * 2); precip(k, HY + 2, 63);
  } });

/* ---------- 2 Seaside Steps ---------- */
function sailboat(k, x, y, n, c2) { /* n = mast height */
  var j, w1 = gr(k, '#ffffff', '#fff0d8', '#c4ccf8', 0), w2 = gr(k, c2, mix(c2, '#ff9a70', 0.25), mix(c2, '#4a58b0', 0.4), 0), hu = gr(k, '#e8503c', '#a83c5c', '#5a4c98', 0), hw = Math.round(n * 0.42);
  x = Math.round(x); y = Math.round(y);
  for (j = 0; j < n; j++) { var f = j / (n - 1); hl(x - Math.round(f * hw), y - 1 - n + j, Math.round(f * hw) + 1, w1); if (f > 0.2) hl(x + 2, y - 1 - n + j, Math.round((f - 0.1) * hw * 0.75) + (n > 5 ? 1 : 0), w2); }
  hl(x - hw - 1, y, hw * 2 + 3, hu); if (n > 6) hl(x - hw, y + 1, hw * 2 + 1, hu);
  hl(x - hw, y + (n > 6 ? 2 : 1), hw * 2 + 1, w1, 0.3);
  if (k.lights) { px(x, y - 2 - n, '#ffe09a'); if (n > 6) halo(x, y - 2 - n, 4, '#ffa040', 0.4 * (1 - k.dayF * 0.6)); }
}
W3.add({ id: 'seasidesteps', name: 'Seaside Steps', how: 'Swell rolls in and sailboats cross the bay; in rain they leave, in storm waves burst over the sea wall and the bougainvillea thrashes; sun or moon glitters, windows warm with the lights',
  ev: [
    { id: 'dolphins', mean: 700, dur: 9, night: true, ok: function (q) { return !q.storm; }, start: function (e, q, c) { var b = c.st.ss ? 32 + (c.st.ss.b + 28) % 84 : 60; e.x = b > 66 ? 42 : 74; }, draw: function (e, q) { for (var n = 0; n < 2; n++) { var p = (e.p * 1.25 - n * 0.14) * 2, h = p - Math.floor(p); if (p < 0 || p > 2) continue; var x = e.x + (p + n * 0.1) * 10, y = 41 + n * 2 - Math.sin(h * PI) * 7, i, sl = Math.cos(h * PI), w = q.night ? '#9aa8ec' : q.dusk ? '#6a4488' : '#2a5a9c'; if (h < 0.1 || h > 0.9) { er(Math.round(x) - 2, 41 + n * 2, 5, 1, '#ffffff', 0.7); continue; } for (i = -4; i <= 4; i++) er(Math.round(x + i), Math.round(y - i * sl * 0.8 + i * i * 0.12), 1, Math.abs(i) > 2 ? 1 : 2, w); ep(Math.round(x) - 1, Math.round(y) - 1, w); } } },
    { id: 'cat', mean: 500, dur: 18, night: true, ok: function (q) { return !q.rain; }, draw: function (e, q) { var p = e.p, sit = p > 0.4 && p < 0.62, x = Math.round(p < 0.4 ? 54 + p / 0.4 * 18 : sit ? 72 : 72 + (p - 0.62) / 0.38 * 18), y = 58, a = env(p, 0.06, 0.94), q1 = q.night ? '#f0e8ff' : '#5c5478', s = Math.floor(e.tt * 2.5) % 2; if (sit) { er(x, y - 4, 4, 5, q1, a); er(x + 1, y - 7, 4, 3, q1, a); ep(x + 1, y - 8, q1, a); ep(x + 4, y - 8, q1, a); er(x - 3, y, 3, 1, q1, a); } else { er(x, y - 4, 7, 3, q1, a); er(x + 6, y - 6, 3, 3, q1, a); ep(x + 6, y - 7, q1, a); ep(x + 8, y - 7, q1, a); ep(x - 1, y - 5, q1, a); ep(x - 2, y - 6, q1, a); ep(x - 2, y - 7, q1, a); ep(x + s, y - 1, q1, a); ep(x + s, y, q1, a); ep(x + 6 - s, y - 1, q1, a); ep(x + 6 - s, y, q1, a); } } }
  ],
  draw: function (c, o) {
    var k = setup(c, o), t = k.t, x, y, i, j, HY = 30, S = c.st.ss || (c.st.ss = { b: 0 }); S.b += k.dt * (2.4 + k.wf * 4); S.q = (S.q || 0) + k.dt * (0.5 + k.wf * 1.1); S.g = S.rn0 === undefined ? (S.rn0 = 1, k.rn * 90) : clamp(S.g + (k.rain ? 14 : -14) * k.dt, 0, 90);
    sky(k, ['#2a7ee6', '#58a8f6', '#b4e2fa'], ['#6a56b0', '#ee7a88', '#ffc07c'], SN, HY); stars(k, 0, 28, 30, 21); sun(k, 47, HY - 5 - Math.round(k.dayF * 44), 4); moon(k, 35, 17, 3);
    /* one broad bank of cloud, lit from the left, its feet lost in sea haze */
    var bank = bk('ssbank2', function () { var r = rng(41), D = heap(r, 72, 30, 17, function (f) { return 21 - f * 9; }, 6, 5.5).concat(heap(r, 40, 30, 23, function (f) { return f < 0.5 ? 19 - f * 8 : 16 - (f - 0.5) * 14; }, 7, 6.4), heap(r, 15, 30, 9, function (f) { return 13 * (1 - f * 0.6); }, 5, 4), heap(r, 92, 30, 7, function (f) { return 12 * (1 - f * 0.6); }, 4, 3.4)), m = rim(render(mkm(108, 30), D, -0.62, 0.3), -1), y, x; for (y = 24; y < 30; y++) for (x = 0; x < 108; x++) m.a[y * 108 + x] *= 1 - (y - 23) * 0.12; return m; });
    blit(bank, 30 + Math.sin(k.dr * 0.012) * 6, HY - 30, cramp(k), k.fair); wsky(k, 'ss', 8, 30, 6);
    /* sea: three broad tones, long slow glints, glitter path under the light */
    var s0 = gr(k, '#8ce0f0', '#ffb898', '#5a74c0', 0), s1 = gr(k, '#38b0e4', '#d87c94', '#3a54a8', 0), s2 = gr(k, '#1a78d0', '#7a58a8', '#24398c', 0), gl = gr(k, '#f0fcff', '#fff0b8', '#d0dcff', 0);
    for (y = HY; y < 52; y++) { var f = (y - HY) / 17; row(y, f < 0.35 ? mix(s0, s1, f / 0.35) : mix(s1, s2, Math.min(1, (f - 0.35) / 0.65))); }
    for (y = HY + 2; y < 50; y += 3) for (i = 0; i < 3; i++) { x = ((hsh(y * 3 + i) * 150 + k.dr * (0.1 + (y - HY) * 0.015)) % 150) - 14; hl(Math.round(x), y, 5 + Math.round((y - HY) * 0.4), s0, 0.3); }
    /* swell: crests form far out, widen and roll in to the wall; whitecaps and height follow wind and storm */
    var sf = gr(k, '#ffffff', '#ffe8dc', '#c8d4ff', 0), tr = mix(s2, gr(k, '#1460b0', '#5c4890', '#1a2c74', 0), 0.8), big = 0.4 + k.rn * 0.5 + k.sm * 2.2;
    for (i = 0; i < 6; i++) { var u = (S.q * 0.32 + i / 6) % 1, cy = HY + 1 + Math.pow(u, 1.35) * 17, am = big * (0.3 + u); for (x = 32; x < 112; x++) { var h0 = N1(x * (0.13 - u * 0.05) + i * 17 + S.q * 0.25), yy = Math.round(cy - (h0 - 0.4) * am * 2.4); if (h0 < 0.36) continue; px(x, yy, mix(s0, sf, 0.3 + k.sm * 0.5), Math.min(1, u * 4) * 0.85); if (u > 0.3) { px(x, yy + 1, h0 > 0.62 && k.sm > 0.3 ? sf : tr, 0.55); if (k.sm > 0.3) px(x, yy + 2, tr, 0.7 * k.sm); } } }
    var ga = Math.max(k.sunA, 0.75 * (1 - k.sunA)) * k.fair, gx = lerp(47, 62, k.dayF);
    for (y = HY + 1; y < 48; y += 2) for (i = -2; i <= 2; i++) { var g = Math.sin(t * 1.1 + i * 2.4 + y * 1.9); if (g > 0) hl(Math.round(gx + i * (1.5 + (y - HY) * 0.24) + Math.sin(y) * 1.5), y, 2 + ((y - HY) >> 3), gl, Math.min(1, g * 1.5) * ga * (1 - Math.abs(i) * 0.18)); }
    /* boats at three depths */
    [[4, HY + 2, 0.35, 0, '#ffd0a0'], [7, HY + 6, 0.62, 50, '#ff8a5a'], [11, HY + 11, 1, 28, '#ffc83c']].forEach(function (b, n) { var X = 32 + ((S.b * b[2] + b[3]) % 84) + S.g; if (X < 122) sailboat(k, X, b[1] + (Math.sin(t * 0.8 + n * 2) > 0.3 ? 1 : 0), b[0], b[4]); });
    var W1 = gr(k, '#ffffff', '#ffdcc0', '#97a4de', 0), W2 = gr(k, '#c2d8f6', '#cc90b4', '#5464ac', 0), W3c = gr(k, '#86aae4', '#9a6aa4', '#3c4a90', 0);
    /* steps: broad treads, swinging gently to the right as they drop */
    var rows = [46, 48, 50, 53, 57, 61, 66];
    function LX(y) { return Math.round(74 - Math.pow((y - 44) / 20, 0.85) * 32); } function RX(y) { return Math.round(86 + Math.pow((y - 44) / 20, 0.85) * 18); }
    for (y = 44; y < H; y++) { hl(0, y, LX(y), W2); hl(RX(y), y, W - RX(y), W2); }
    for (i = 0; i < 6; i++) { var ya = rows[i], yb = rows[i + 1], xa = LX(ya), xb = RX(ya); for (y = ya; y < yb && y < H; y++) { hl(LX(y), y, RX(y) - LX(y), W3c); } rect(xa + 1, ya, xb - xa - 2, yb - ya - (i > 2 ? 2 : 1), W1); if (i > 2) hl(xa + 1, yb - 2, xb - xa - 2, W2); }
    for (y = 44; y < H; y++) { hl(LX(y) - 3, y, 3, W1); hl(RX(y), y, 3, W1); }
    /* left house with the dome */
    var B1 = gr(k, '#2f7ce0', '#8a58b0', '#3450b0', 0), B2 = gr(k, '#74b6ff', '#f0909a', '#7a96ec', 0), B3 = gr(k, '#1c5cbc', '#643c90', '#28408e', 0);
    for (j = 0; j < 12; j++) { var hw = Math.round(Math.sqrt(144 - (11 - j) * (11 - j)) * 0.95); hl(16 - hw, 20 + j, hw * 2 + 1, B1); hl(16 - Math.round(hw * 0.75), 20 + j, Math.round(hw * 0.7), B2); hl(16 + Math.round(hw * 0.55), 20 + j, hw - Math.round(hw * 0.55) + 1, B3); }
    rect(16, 16, 1, 4, W1); rect(3, 32, 27, 3, W1); hl(3, 34, 27, W2);
    rect(0, 35, 34, H - 35, W1); rect(34, 38, 5, H - 38, W2); hl(0, 35, 36, W1);
    var ln = k.lights, wn = function (x, y) { rect(x, y, 5, 7, ln ? '#ffd070' : B1); hl(x, y - 1, 5, B3); if (!ln) rect(x, y, 2, 7, B2); else halo(x + 2, y + 3, 8, '#ff9a40', 0.3 * (1 - k.dayF * 0.6)); }; wn(8, 41); wn(22, 41);
    /* right wall with a tumbling bougainvillea */
    rect(110, 32, 18, H - 32, W2); rect(108, 30, 20, 3, W1); vl(110, 33, 31, W1); vl(111, 33, 31, W1);
    var pk1 = gr(k, '#d02c86', '#b83478', '#64449a', 0.15), pk2 = gr(k, '#f85aa8', '#f8688c', '#9268c0', 0.3), pk3 = gr(k, '#ffa4d0', '#ffb0a0', '#c094dc', 0.6), lf = gr(k, '#3c9c6c', '#7a5078', '#2a5480', 0.2);
    [[106, 30, 3], [112, 28, 4], [119, 27, 4], [126, 28, 4]].forEach(function (q) { disc(q[0], q[1], q[2], lf); });
    [[113, 11, 0], [119, 24, 1.1], [126, 16, 2.3]].forEach(function (q, n) { for (j = 0; j <= q[1]; j++) { var fr = j / q[1], dx = Math.round((Math.sin(k.sw * 0.8 + q[2] - fr * 1.3) * (0.8 + k.wf * 2) - k.wf * 2.5) * fr * 1.7), X = q[0] + dx, Y = 30 + j; if (j % 4 === 0) { var sd = hsh(j + n * 17) > 0.5 ? 1 : -1; rect(X + sd * 3, Y, 2, 2, lf); disc(X + sd, Y, fr > 0.7 ? 1 : 2, pk1); disc(X + sd - 1, Y - 1, 1, pk2); } else if (j % 4 === 2) disc(X, Y, fr > 0.8 ? 1 : 2, fr > 0.5 ? pk1 : pk2); } });
    [[105, 29, 2], [109, 27, 3], [115, 26, 4], [122, 25, 4], [127, 27, 3]].forEach(function (q, n) { var b = Math.round(Math.sin(k.sw * 0.7 + n) * 0.6 * (0.6 + k.wf)); disc(q[0] + b, q[1], q[2], pk1); disc(q[0] + b - 1, q[1] - 1, q[2] - 1, pk2); if (q[2] > 2) disc(q[0] + b - 1, q[1] - 2, 1, pk3); });
    if (k.sa > 0.05) { var sn = k.gS; hl(0, 34, 36, sn, k.sa); rect(108, 29, 20, 2, sn, k.sa * 0.8); for (j = 0; j < 5; j++) { hw = Math.round(Math.sqrt(144 - (11 - j) * (11 - j)) * 0.95); hl(16 - hw, 20 + j, hw * 2 + 1, sn, k.sa * 0.9); } }
    /* waves breaking on the sea wall: a plume climbs, hangs and falls back */
    var foam = T3(k, '#f2f8ff', '#ffdfe0', '#b8c6f4'), wa = Math.max(k.sm, k.rn * 0.4); if (wa > 0.05) for (i = 0; i < 3; i++) { var pq = S.q * 0.36 + i * 0.37, pp = pq % 1, X0 = [50, 93, 68][i] + Math.floor(pq) % 3 * 4, fs = mix(s1, foam, 0.55);
      /* foam mound, then puffs on their own arcs: thick and round going up, thinning to droplets as they fall */
      var md = Math.sin(pp * PI); for (j = -3; j <= 3; j++) disc(Math.round(X0 + j * (2 + pp * 1.6)), 44, Math.max(1, Math.round((3.4 - Math.abs(j) * 0.7) * md * wa)), j & 1 ? foam : fs, 0.75 * md);
      for (j = 0; j < 34; j++) { var h1 = hsh(j * 3.1 + i * 17), h2 = hsh(j * 7.7 + i * 5 + 2), pj = clamp((pp - h2 * 0.16) / 0.8, 0, 1); if (pj <= 0 || pj >= 1) continue; var sp = (h1 - 0.5) * 2, yy = 45 - 4 * pj * (1 - pj) * 19 * wa * (1 - sp * sp * 0.6) * (0.45 + 0.55 * h2), xx = X0 + sp * (3 + pj * 13) + k.wf * pj * 9, rr = Math.round(3.3 * (1 - pj * 1.35) * (0.6 + 0.4 * h2)); if (rr >= 1) disc(Math.round(xx), Math.round(yy), rr, j % 3 ? foam : fs, 0.85); else rect(xx, yy, 1, pj > 0.7 ? 2 : 1, foam, 0.9 * (1 - pj * 0.5)); } }
    if (k.rn > 0.05) for (i = 1; i < 6; i++) { x = LX(rows[i]) + 6 + ((i * 17) % 20); hl(x + Math.round(Math.sin(t * 0.9 + i) * 2), rows[i] + 1, 9 + i, gr(k, '#ffffff', '#ffe0d0', '#b8c4f8', 0), 0.6 * k.rn); }
    haze(k, HY, 5, 0.8); precip(k, 40, 63, function (x, y) { return y < 44 && x > 34 && x < 108 || y > 47 && x > LX(y) + 4 && x < RX(y) - 4; });
  } });

/* ---------- 3 Lone Tree ---------- */
W3.add({ id: 'lonetree', name: 'Lone Tree', how: 'Cloud shadows race over the hill and light ripples through the crown; wind bends the tree and strips its leaves, streaming in a storm',
  ev: [
    { id: 'birds', mean: 500, dur: 12, noNight: true, start: function (e) { e.b = []; for (var i = 0; i < 9; i++) e.b.push([rR(-9, 9), rR(-8, 6), rR(0.8, 1.3), rR(0, 6)]); }, draw: function (e, q) { e.b.forEach(function (b) { var p = clamp(e.p * 1.2 - 0.05 * Math.abs(b[0]) / 9, 0, 1), x = 80 + b[0] - p * 66 * b[2], y = 24 + b[1] - Math.sin(p * 2.2) * 9 * b[2]; ebird(Math.round(x), Math.round(y), Math.sin(e.tt * 7 + b[3]) > 0, sil(q), env(p, 0.04, 0.8)); }); } },
    { id: 'deer', mean: 900, dur: 30, night: true, ok: function (q) { return !q.storm; }, draw: function (e, q) { var x = Math.round(e.p < 0.35 ? 38 + e.p / 0.35 * 20 : e.p < 0.7 ? 58 : 58 - (e.p - 0.7) / 0.3 * 20), y = Math.round(61 - 10.5 * Math.exp(-Math.pow((x - 80) / 40, 2))), a = env(e.p, 0.08, 0.92), l = e.p > 0.7 ? -1 : 1, eat = e.p > 0.42 && e.p < 0.64, q1 = q.night ? '#9aa4dc' : q.dusk ? '#7a3f68' : '#c06a48', s = Math.floor(e.tt * 2) % 2; er(x - 3, y - 6, 7, 3, q1, a); [-3, 3].forEach(function (d) { er(x + d + (eat || e.p > 0.35 && e.p < 0.7 ? 0 : s), y - 3, 1, 3, q1, a); er(x + d - l, y - 3, 1, 3, q1, a * 0.7); }); var hy = eat ? y - 3 : y - 10; er(x + l * 4, eat ? y - 5 : y - 8, 1, 3, q1, a); er(x + l * 4 + (l > 0 ? 0 : -2), hy, 3, 2, q1, a); if (!eat) { ep(x + l * 4, hy - 1, q1, a); ep(x + l * 3, hy - 2, q1, a); ep(x + l * 5, hy - 2, q1, a); } ep(x - l * 4, y - 6, '#ffffff', a); } }
  ],
  draw: function (c, o) {
    var k = setup(c, o), t = k.t, x, y, i, S = c.st.lt || (c.st.lt = { L: [], acc: 0 });
    sky(k, ['#3a96ee', '#7cc4f8', '#d8f2f4'], ['#46489e', '#c85a92', '#ffa468'], SN, 56); stars(k, 0, 40, 40, 31); moon(k, 40, 26, 4); sun(k, 34, 42 - Math.round(k.dayF * 60), 5);
    blit(cirrus('lt', 4.4, 200, 26, 0.47, 1), -30 + Math.sin(k.dr * 0.008) * 24, 2, wisp(cramp(k), k), 0.75 * k.fair);
    /* fast fair-weather rafts, flat bases */
    var rf = bk('ltraft', function () { var r = rng(61), D = [], w = 230; [[24, 6, 17], [78, 9, 22], [140, 5, 14], [186, 8, 20]].forEach(function (q, i) { D = D.concat(heap(r, q[0], 13 + (i % 2) * 5, q[1], function (f) { return q[2] * (1 - f * 0.8); }, 3.8, 2.8, 0.75)); }); return rim(render(mkm(w, 23), wrapD(D, w), -0.6, 0.25), -1); });
    blit(rf, k.dr * 0.9, 24, cramp(k).map(function (q) { return mix(q, k.hz, 0.12); }), k.fair, true); wsky(k, 'lt', 13, 50, 7);
    /* distant ridges */
    var d1 = gr(k, '#8cc0e0', '#b06a9c', '#38488e', 0.4), d2 = gr(k, '#62b0a8', '#8c5490', '#2e4a84', 0.4);
    for (x = 0; x < W; x++) { vl(x, 46 - Math.round(N1(x * 0.05 + 11) * 5), 14, d1); vl(x, 50 - Math.round(N1(x * 0.04 + 40) * 5), 12, d2); }
    /* hill with racing shadows */
    var gL = gr(k, '#a8e45c', '#f0985e', '#4678a0', 0.85), gM = gr(k, '#66c862', '#bc6478', '#305e8a', 0.75), sA = gr(k, '#3c9c80', '#7c4684', '#264a7a', 0.6);
    for (x = 0; x < W; x++) { var hy = Math.round(60 - 10.5 * Math.exp(-Math.pow((x - 80) / 40, 2))); for (y = hy; y < H; y++) { var f = clamp((y - hy) / 12, 0, 1), sh = clamp((N1((x + (y - hy) * 1.6) * 0.05 - k.dr * 0.09) - 0.5) * 5, 0, 1); px(x, y, mix(mix(gL, gM, f), sA, sh * 0.75 * k.fair)); } }
    /* tree shadow, trunk, crown */
    for (y = 0; y < 5; y++) { i = [11, 17, 19, 16, 9][y]; hl(90 - i + y * 2, 51 + y, i * 2, sA, 0.62 * (1 - k.cv * 0.6)); }
    var tk = gr(k, '#8a5a74', '#5c3866', '#2c3c70', 0), tl = gr(k, '#c08a88', '#d87860', '#5870a8', 0), sw = Math.sin(k.sw * 0.8) * (0.9 + k.wf * 2.4) + k.wf * 3.5 + k.sm * 9;
    for (y = 34; y < 53; y++) { var tw = y > 50 ? 4 : y > 47 ? 3 : 2; var tb = Math.round(sw * 0.32 * Math.pow((53 - y) / 19, 1.4)); hl(80 - tw + tb, y, tw * 2 + 1, tk); hl(80 - tw + tb, y, 2, tl); }
    var bs = Math.round(sw * 0.2); line(80, 42, 70 + bs, 34, tk); line(80, 43, 70 + bs, 35, tk); line(81, 41, 91 + bs, 33, tk); line(81, 42, 91 + bs, 34, tk);
    var cr = bk('ltcrown', function () { var r = rng(9), D = [], i, n = 44, a, q; for (i = 0; i < n; i++) { a = i * 2.39996; q = Math.sqrt((i + 0.5) / n); var u = Math.cos(a) * q, v = Math.sin(a) * q, R = 5.6 - q * 1.6 + r() * 1.2; D.push([25 + u * 18.5, 20 + v * 15.5 + (Math.abs(u) > 0.6 ? 1 : 0), R, R * 0.92, -u * 0.07 - v * 0.2 - 0.04]); } D.sort(function (a, b) { return a[1] - b[1]; }); D.unshift([25, 20, 17, 15, -0.2]); return rim(render(mkm(50, 42), D, -0.6, 0.15), -1); });
    var GR = ramp([[ '#1f8478', '#5a3a80', '#1e3a70'], ['#2f9e62', '#8c4680', '#285080'], ['#5cc452', '#cc6260', '#3a7094'], ['#aae650', '#f6a052', '#68a4b8'], ['#f0f88c', '#ffe08a', '#b0dcdc']].map(function (q, i) { return gr(k, q[0], q[1], q[2], i > 2 ? 0.8 : 0.15); }));
    blit(cr, 55, 3, GR, 1, false, function (y) { return sw * (0.25 + 0.95 * Math.max(0, 1 - y / 40)); }, function (x, y) { return (N1(x * 0.09 + y * 0.05 - k.sw * 0.55) - 0.5) * (0.26 + k.wf * 0.12); });
    /* leaves */
    S.acc += k.dt * (2 + k.wf * 16 + k.sm * 10); while (S.acc > 1) { S.acc -= 1; if (S.L.length < 80) S.L.push([80 + rR(-6, 20), rR(12, 34), rR(0.7, 1.3), rR(0, 6), 0, rI(0, 2)]); }
    var LC = [GR[12], GR[15], gr(k, '#ffb84a', '#fff0a0', '#8ab4d0', 0)];
    for (i = S.L.length - 1; i >= 0; i--) { var q = S.L[i]; q[4] += k.dt; q[0] += (5 + k.wind * 0.9) * q[2] * k.dt; q[1] += (2.2 + Math.sin(q[4] * 1.8 + q[3]) * 4) * k.dt; if (q[0] > 130 || q[1] > 62) { S.L.splice(i, 1); continue; } rect(Math.round(q[0]), Math.round(q[1]), 2, 1, LC[q[5]]); }
    if (k.lights) { halo(80, 44, 7, '#ffa048', 0.4 * (1 - k.dayF * 0.6)); rect(86, 38, 1, 3, tk); rect(85, 41, 3, 3, '#ffe098'); halo(86, 42, 7, '#ffa048', 0.55 * (1 - k.dayF * 0.6)); }
    haze(k, 48, 8, 0.4 * 2); precip(k, 52, 63);
  } });

/* ---------- 4 Balloon Valley ---------- */
var BC = [['#f0503c', '#fff0d0'], ['#ffc02c', '#f07838'], ['#2fb0b8', '#f8f4e0'], ['#e85a98', '#8c50c4'], ['#5a78e8', '#ffffff'], ['#ff8a3c', '#a848a0']];
/* one balloon: always the same shape and size, whatever the weather. Six individuals (ci), each with its own outline and pattern:
   0 striped classic, 1 tall with zigzag bands, 2 round with a swirl, 3 slim two-tone drop, 4 broad and flat with a belt, 5 small half-and-half */
var BSH = [[1, 1], [0.88, 1.22], [1.08, 1], [0.8, 1.35], [1.28, 0.86], [1, 1.1]];
function envl(k, x, y, r, ci, g, a, far, lean, shd) { lean = lean || 0; shd = shd || 0;
  if (a < 0.03) return; var bot = Math.round(r * 1.45), n = 8, sx = BSH[ci][0], rt = r * BSH[ci][1], C0 = [BC[ci][0], BC[ci][1]].map(C), hz = k.hz, j, i, cols = C0.map(function (q) { q = mix(T5(k, q), hz, far); return shd > 0.02 ? mix(q, '#4c5aa8', shd * 0.27) : q; }), hot = C0.map(function (q) { return mix(q, '#ffc050', 0.42); }), sh = T5(k, '#5a60b0'), li = T5(k, '#fff8e0'), top = -Math.round(rt), g5n = k.nW, core = [255, 236, 160]; if (g5n > 0 && g > 0) hot = hot.map(function (q, i) { return mix(q, mix(scl(C0[i], 1.1), '#ffc850', i ? 0.42 : 0.3), g5n); });
  x = Math.round(x); y = Math.round(y); var s5 = Math.abs(k.k1 - k.k2), sd5 = clamp((x - (k.k1 >= k.k2 ? k.SX : 100)) / 7, -1, 1);
  for (j = top; j <= bot; j++) { var f = clamp((j - r * 0.25) / (bot - r * 0.25), 0, 1), jn = j < 0 ? j * r / rt : j, hw = jn < r * 0.25 ? Math.sqrt(Math.max(0, r * r + r * 0.5 - jn * jn)) : lerp(r * 0.98, r * 0.24, Math.pow(f, ci === 4 ? 1.7 : 1.15)); hw = Math.floor(hw * lerp(sx, 1, f * f));
    for (i = -hw; i <= hw; i++) { var u = i / (hw + 0.7), ga = Math.asin(u) / PI + 0.5, gi = ci === 0 ? Math.floor(ga * n) & 1 : ci === 1 ? Math.floor((j + 60 + Math.abs(((i + 40) % 6) - 3)) / 3) & 1 : ci === 2 ? Math.floor(ga * 5 + (j + 40) * 0.36) & 1 : ci === 3 ? (j > 0 ? 1 : 0) : ci === 4 ? (j >= 0 && j <= 1 || j < -r * 0.62 ? 1 : 0) : (i < 0 ? 1 : 0), q = cols[gi], l = (-u * 0.6 - jn / r * 0.45) * (1 - shd * 0.7); q = l > 0.45 ? mix(q, li, 0.35) : l < -0.35 ? mix(q, sh, 0.34) : q; if (s5 > 0.01) { var lf = -u * sd5 * 0.95 - jn / r * 0.15; q = lf > 0.3 ? mix(q, k.k1 >= k.k2 ? k.gold : '#dce8ff', (k.k1 >= k.k2 ? 0.8 : 0.42) * s5 * (1 - far)) : lf < 0 ? mix(q, k.k1 >= k.k2 ? k.A1 : '#0c1434', Math.min(0.6, 0.2 - lf * 0.7) * s5) : q; } if (g > 0) { var v5 = (j + r) / (bot + r); q = mix(q, hot[gi], Math.min(1, g * clamp(0.3 + 0.7 * v5 - Math.abs(u) * 0.25 + g5n * (0.62 - 0.4 * v5), 0, 1))); if (g5n > 0) q = mix(q, core, g5n * g * clamp(0.15 + v5 * 0.75 - u * u * 0.9, 0, 0.62)); } px(x + i + Math.round(lean * (bot - j) / (bot + r)), y + j, q, a); } }
  var ba = a, bw = Math.max(1, Math.round(r * 0.2)), by = y + bot + Math.max(1, Math.round(r * 0.3)), bq = mix(T5(k, '#b0684c'), hz, far);
  if (ba > 0.05) { if (r > 4) { vl(x - bw, y + bot, by - y - bot, bq, ba); vl(x + bw, y + bot, by - y - bot, bq, ba); } rect(x - bw, by, bw * 2 + 1, Math.max(1, Math.round(r * 0.28)), bq, ba); if (g > 0.05) rect(x, by - 2, 1, 2, '#fff4c0', g * ba); }
  if (g > 0.05) halo(x, y + Math.round(r * 0.5), Math.round(r * 2), '#ff9a38', g * a * (0.34 - 0.2 * k.dayF + 0.3 * k.nW));
}
/* ---- evening and night: own colours for each weather, own light, own life ----
   order: sky top, middle, horizon, far range, near range, crest rim, left slope, right slope, valley floor, river. By dusk the sun goes down at the left, behind the village hill: the left slope is in shade, the right one lit. By night the moon stands over the right hill and lights the left slope */
var EVD5 = ['#28708c #9cc4a0 #ffda80 #7f949a #40607c #ffd070 #2a4664 #eaa03c #38584e #ffdc80', '#8088a4 #dcb088 #ffe2ac #b8a498 #94889a #f4c890 #6c6884 #c09468 #8c8478 #f0d0a0', '#141d36 #24344e #4c6876 #2a3c50 #1c2c40 #587888 #1e2a3c #2c343c #1c3438 #4c8098', '#1c3e84 #4c80bc #c0dcf0 #7098c8 #4068a4 #e4f0ff #7ca0d8 #b4d0f4 #98b8e4 #345c9c', '#0e131c #323c48 #b8a060 #2e383a #1a2226 #b09c5c #1c262c #262c2a #1e302c #9cb0a4', '#2b3a78 #c05c48 #ff9434 #8c4c54 #4c3454 #ffa04c #38305a #cc6c38 #4a4240 #ffa450', '#465264 #6a7688 #a8a090 #586678 #3c4a5e #b49c78 #2c3a4c #5c5c54 #48503c #9ca49c', '#3478ac #a8c4b4 #ffb850 #909cac #4c6888 #ffc868 #34547c #d8a848 #4c7458 #ffcc78', '#1a2a2e #2c4648 #506c64 #283e40 #1c3032 #58746c #1e3030 #2c3834 #1c3a30 #5c8c84', '#1e2850 #5c6680 #ffe27c #80806c #485062 #f8d878 #303c5c #d49448 #4c6048 #f4dc94', '#3c4854 #647480 #a4b0b6 #56626c #3c4852 #a4b0b4 #3c464e #505450 #485048 #848f94', '#1a1538 #5c3058 #f07848 #44294a #221830 #e87c54 #221e3c #44293a #1e263c #c07468'].map(function (s) { return s.split(' '); }),
  EVN5 = ['#060c2a #132250 #2e4a80 #263c70 #182852 #a0b8f4 #38569a #14204a #1a3456 #a8c4f8', '#121e40 #30487c #7c98c4 #54709c #344c78 #a0b8e0 #4c6494 #283860 #405888 #90acd8', '#081020 #17304c #44749c #182c46 #101e30 #7ca4cc #22385a #141e32 #143040 #5c98cc', '#0c1c48 #203e7c #5078b4 #3c5c98 #284478 #dce8ff #8cacec #4c6cb4 #6c8cd0 #1e3264', '#080c16 #1e2c38 #64828c #22323c #16222a #88a8ac #263840 #182229 #1c3434 #9cc0c4', '#0e0e2a #302c64 #7466b4 #34346a #1c1a3e #b4b0f0 #3e4688 #181a3c #22344e #a8b8f8', '#141a26 #34465c #7c9cb8 #2a3a50 #1a2636 #a0bcd8 #34486a #1a2434 #22343e #98bcd8', '#0a1636 #1c3460 #3e6490 #2c4a74 #1c3254 #a4c4ec #3c6494 #182848 #1c4050 #94bce8', '#081820 #124048 #4c9490 #163a40 #0e2428 #7cbcb0 #1a444a #10262a #12382f #7cd0c0', '#0b1028 #223860 #6488ac #2c4464 #18263e #a8c4e0 #345278 #161e36 #1c3844 #90bcdc', '#121824 #2c3c4c #7490a4 #2c3e4c #1a2630 #a4bccc #3a5062 #202a34 #283840 #9cb8c8', '#0e0c26 #42246a #b8587c #30203e #180f28 #c87490 #2c2650 #181230 #1a2240 #8c68a0'].map(function (s) { return s.split(' '); }),
  SUN5 = [1, 0.35, 0, 0, 0, 0.9, 0.12, 1, 0, 0.9, 0, 0.12], MOO5 = [1, 0.5, 0, 0.75, 0, 0.85, 0, 0.95, 0, 0.3, 0, 0];
function eve(k, w, i, T) { var o = [0, 0, 0], n, q, z; for (n = 0; n < 12; n++) if (w[n] > 0.004) { q = C(T[n][i]); for (z = 0; z < 3; z++) o[z] += q[z] * w[n]; } return o; }
/* the material's own colour in the shade of the hour; direct light is laid on afterwards, from its side */
function T5(k, d) { if (k.dw >= 1) return C(d); if (typeof d !== 'string' || !k.tc) return T6(k, d); return k.tc[d] || (k.tc[d] = T6(k, d)); }
function T6(k, d) { var q = k.nW < 1 ? mix(scl(d, k.b1), k.A1, 0.32) : d; if (k.nW > 0) q = mix(q, mix(scl(d, k.b2), k.A2, 0.38), k.nW); return k.dw > 0 ? mix(q, d, k.dw) : q; }
function glo(k, x, y, r, q, a) { if (k.Q) k.Q.push([x, y, r, q, a]); else halo(x, y, r, q, a); }
/* light on whatever fn paints: a warm (or silver) edge on the side of the sun (or moon), and a long shadow on the ground away from it. Lamps are held back and shine last */
var LM = new Uint8Array(W * H), LS = new Float32Array(W * H), LB = null;
function lit5(k, y0, dr, fn) {
  var s = Math.abs(k.k1 - k.k2), i, x, y, j; if (s < 0.02) { fn(); return; } if (!LB) LB = new Uint8Array(fb.length); LB.set(fb); k.Q = []; fn(); var Q = k.Q; k.Q = null;
  var sun = k.k1 >= k.k2, X0 = sun ? k.SX : 100, q = C(sun ? k.gold : '#c8dcff'), dk = C(sun ? k.A1 : '#070c24'), r1 = (sun ? 0.7 : 0.5) * s, a;
  for (i = y0 * W, j = i * 3; i < W * H; i++, j += 3) { LM[i] = Math.abs(fb[j] - LB[j]) + Math.abs(fb[j + 1] - LB[j + 1]) + Math.abs(fb[j + 2] - LB[j + 2]) > 36 ? 1 : 0; LS[i] = 0; }
  for (x = 0; x < W; x++) { var d = clamp((x - X0) / 26, -1.6, 1.6), sg = d < 0 ? -1 : 1, ln = 0.5 + Math.abs(d) * (sun ? 1.1 : 0.6); y = H - 1; while (y >= y0) { while (y >= y0 && !LM[y * W + x]) y--; if (y < y0) break; var b = y; while (y >= y0 && LM[y * W + x]) y--; var h = b - y; if (h < 3) continue; h = Math.min(16, h) * ln; for (i = 1; i < h; i++) { var X = x + sg * i, Y = Math.min(H - 1, Math.round(b + i * dr)); if (X < 0 || X >= W) break; a = 0.62 * s * (1 - i / h * 0.55); if (LS[Y * W + X] < a) LS[Y * W + X] = a; if (dr > 0.2 && Y < H - 1 && LS[(Y + 1) * W + X] < a) LS[(Y + 1) * W + X] = a; } } }
  for (y = y0; y < H; y++) for (x = 0; x < W; x++) { i = y * W + x; j = i * 3; if (LM[i]) { sg = x < X0 ? 1 : -1; a = x + sg < 0 || x + sg >= W || !LM[i - sg] || !LM[i - 2 * sg] ? 0 : !LM[i + sg] ? r1 : x + 2 * sg >= 0 && x + 2 * sg < W && !LM[i + 2 * sg] ? r1 * 0.4 : 0; if (a > 0) { fb[j] += (q[0] - fb[j]) * a; fb[j + 1] += (q[1] - fb[j + 1]) * a; fb[j + 2] += (q[2] - fb[j + 2]) * a; } } else if (LS[i] > 0) { a = LS[i]; fb[j] += (dk[0] - fb[j]) * a; fb[j + 1] += (dk[1] - fb[j + 1]) * a; fb[j + 2] += (dk[2] - fb[j + 2]) * a; } }
  Q.forEach(function (z) { halo(z[0], z[1], z[2], z[3], z[4]); });
}
/* seated, legs to the side l */
function sit(k, x, y, q, l) {
  var A = nq(k, q[0]), B = nq(k, q[1]), Ht = nq(k, q[2]), sk = nq(k, '#ffcfa6'), s = q[3] === 'c' ? 2 : 3; x = Math.round(x); rect(x - 1, y - s, 3, s, A); hl(l > 0 ? x + 1 : x - 3, y - 1, 3, B); rect(x - 1, y - s - 3, 3, 3, sk); hl(x - 1, y - s - 3, 3, Ht); if (q[3] === 'd') vl(l > 0 ? x - 2 : x + 2, y - s - 3, 4, Ht); else hl(x - 2, y - s - 3, 5, Ht); if (q[3] === 'c') px(x, y - s - 4, Ht);
}
function lamp5(k, x, y) { x = Math.round(x); px(x, y - 1, nq(k, '#6c5048')); rect(x, y, 2, 3, '#ffe27a'); glo(k, x + 1, y + 1, 9, '#ffb044', 0.6); }
/* two round an iron fire basket: one carries it in, both sit down, then it is lit; it burns down before they go */
function camp(k, S, nm, want, x0, qa, qb, ok) {
  var F = S.k[nm] || (S.k[nm] = { f: want && S.ca > 90 ? 1 : 0 }), hold = F.f > 0.05, g = S.g[nm + 'a'], e, i, t = k.t, st = g ? g.e === 0 : F.f > 0; F.f = clamp(F.f + k.dt * (want && st ? 0.35 : -0.6), 0, 1);
  var D = 140 - x0, A = wlk(k, S, nm + 'a', want || hold, x0 - 8, 62, 1, 0, D + 8, 10, 3, 0, ok), B = wlk(k, S, nm + 'b', want || hold, x0 + 9, 62, 1, 0, D - 6, 9, 3, 0, ok); k.wl = 0.55 * F.f; if (A) { var bx = Math.round(x0 + A.e), by = A.e > 0 ? -2 : 0, iq = nq(k, '#544c5c');
    if (F.f > 0) { for (i = 0; i < 5; i++) { var h = Math.round((2.2 + 1.6 * Math.sin(t * 5 + i * 2.1) + (i === 2 ? 2 : i === 1 || i === 3 ? 1 : 0)) * F.f); vl(bx - 2 + i, 58 - h, h, i === 0 || i === 4 ? '#ff7830' : '#ffb03c'); if (i > 0 && i < 4) vl(bx - 2 + i, 58 - (h >> 1), h >> 1, '#fff0a0'); } glo(k, bx, 57, 17, '#ff9434', 0.5 * F.f * (0.92 + 0.08 * Math.sin(t * 4))); }
    rect(bx - 2, 58 + by, 5, 2, iq); hl(bx - 1, 58 + by, 3, F.f > 0 ? '#ff8c3c' : iq); px(bx - 2, 60 + by, iq); px(bx - 2, 61 + by, iq); px(bx + 2, 60 + by, iq); px(bx + 2, 61 + by, iq); if (A.e > 0) gent(k, A.x, 62, qa, 1, 3, A.st); else sit(k, x0 - 8, 62, qa, 1); }
  if (B) { if (B.e > 0) gent(k, B.x, 62, qb, 1, 0, B.st); else sit(k, x0 + 9, 62, qb, -1); } k.wl = 0;
}
/* somebody who comes in from the right on an errand, stops at x0 and goes home again; hold: stays as long as the hour lasts. o: l lantern, u umbrella colour, c crook */
function call(k, S, nm, want, x0, y, q, o, hold) {
  var G = S.k[nm] || (S.k[nm] = { x: want && S.ca > 90 ? x0 : 138, p: want && S.ca > 90 ? 2 : 0, c: want && S.ca > 90 ? 0 : 9 }); G.c += k.dt; if (G.p === 0) { G.x = 138; if (want && S.ca > (o.d || 3) && G.c > 4) G.p = 1; else return G; } if (G.p === 1) { if (!want) G.p = 3; G.x -= k.dt * Math.min(o.v || 8, 1.5 + (G.x - x0) * 2); if (G.x <= x0 + 0.1) { G.p = 2; G.c = 0; } } else if (G.p === 2) { if (!want && G.c > 0.4 || !hold && G.c > 7) G.p = 3; } else { G.x += k.dt * (o.v || 8); if (want && hold) G.p = 1; if (G.x > 137) { G.p = 0; G.c = 0; } }
  /* turning round, he swings lamp and umbrella across in front of him */
  if (G.l === undefined) G.l = -1; G.l = clamp(G.l + k.dt * (G.p === 3 ? 5 : -5), -1, 1); var l = G.l, X = Math.round(G.x), s = G.p === 2 ? 0 : gait(G.x, 2), ty; k.wl = o.l ? 0.6 : 0.3; if (o.g) { var sx5 = X - Math.round(l * 4); vl(sx5, y - 12, 12, nq(k, '#a87c50')); px(sx5, y - 13, '#ffffff'); hl(sx5 - 1, y - 11, 3, nq(k, '#d8dce8')); pup(k, X + (l > 0 ? 9 : 10), y, G.p === 2 ? 0 : l > 0 ? 1 : -1, 1, s, ['#fff0dc', '#6c4438']); } ty = gent(k, X, y, q, 1, o.h ? 0 : l > 0.6 ? 3 : l < -0.6 ? 4 : 0, s); if (o.u) { var u = nq(k, o.u), ty2 = ty - 5, ux = X - Math.round(l * 2); vl(ux, ty2, 6, nq(k, '#e8e0d8')); hl(ux - 4, ty2 - 1, 9, u); hl(ux - 3, ty2 - 2, 7, u); hl(ux - 1, ty2 - 3, 3, mix(u, '#ffffff', 0.35)); } if (o.c) { vl(X - Math.round(l * 3), y - 10, 10, nq(k, '#8c6848')); px(X - Math.round(l * 4), y - 11, nq(k, '#8c6848')); } if (o.l) lamp5(k, X + Math.round(l * 4.5 - 0.5), y - (q[3] === 's' ? 3 : 4)); k.wl = 0; return G;
}
/* the fox: comes trotting out of the dark, stops, listens, trots off; sits: waits beside the basket */
function fox(k, S, nm, want, x0, y, sits) {
  var G = S.k[nm] || (S.k[nm] = { x: want && S.ca > 90 ? x0 : 140, p: want && S.ca > 90 ? 2 : 0, c: want && S.ca > 90 ? 0 : 9 }), t = k.t; G.c += k.dt; if (G.p === 0) { G.x = 140; if (want && S.ca > 4 && G.c > 5) G.p = 1; else return; } if (G.p === 1) { if (!want) G.p = 3; G.x -= k.dt * 13; if (G.x <= x0) { G.x = x0; G.p = 2; G.c = 0; } } else if (G.p === 2) { if (!want || !sits && G.c > 6) { G.p = 3; G.c = 0; } } else { if (G.c > 0.3) G.x += k.dt * 14; if (want && sits) G.p = 1; if (G.x > 139) { G.p = 0; G.c = 0; } }
  var l = G.p === 3 ? 1 : -1, X = Math.round(G.x), q = mix(nq(k, '#ff9040'), '#ff9848', 0.3), w = mix(nq(k, '#fff4e4'), '#fff4e4', 0.25), d = nq(k, '#5c3c40'), g = G.p === 2 ? 0 : gait(G.x, 2.2), P = function (a, b, c, e, z) { rect(l > 0 ? X + a : X - a - c + 1, y + b, c, e, z); };
  if (G.p === 3 && G.c < 0.3) { rect(X - 1, y - 5, 4, 3, q); rect(X, y - 8, 3, 3, q); px(X, y - 9, d); px(X + 2, y - 9, d); hl(X, y - 6, 3, w); vl(X, y - 2, 2, d); vl(X + 2, y - 2, 2, d); return; }
  if (G.p === 2 && sits) { P(-2, -4, 4, 4, q); P(1, -8, 3, 3, q); P(1, -9, 1, 1, d); P(3, -9, 1, 1, d); P(4, -6, 1, 1, w); P(1, -5, 1, 4, w); P(-5, -1, 4, 1, q); P(-6, -1, 2, 1, w); px(l > 0 ? X + 3 : X - 3, y - 7, '#ffe890'); return; }
  P(-2, -5, 5, 2, q); P(-1, -3, 3, 1, w); P(-5, -5 - (g & 1), 3, 2, q); P(-6, -6 - (g & 1), 2, 2, w); P(3, -7, 3, 3, q); P(3, -8, 1, 1, d); P(5, -8, 1, 1, d); P(6, -5, 1, 1, w); P(4, -5, 2, 1, w); P(-2 - (g === 1 ? 1 : 0), -3, 1, 3, d); P(2 + (g === 1 ? 1 : 0), -3, 1, 3, d); if (g === 1) { P(-1, -2, 1, 2, d); P(1, -2, 1, 2, d); } px(l > 0 ? X + 4 : X - 4, y - 6, '#ffe890');
}
/* three lanterns on staves along the village path beside the river. At dusk somebody comes out of the last house, carries them down one after the other and goes home; in the morning he fetches them in */
var PLP = [[37, 57, 0], [46, 59, 9], [52, 56, 16], [57, 52, 23]];
function plan(k, S, want) { var G = S.k.pl, i; if (!G) G = S.k.pl = { p: 0, n: want && S.ca > 90 ? 3 : 0, l: 1, o: 0, f: want && S.ca > 90 ? [1, 1, 1, 1] : [0, 0, 0, 0] }; for (i = 1; i < 4; i++) G.f[i] = clamp(G.f[i] + k.dt * (G.n < i ? -9 : !want && i === G.n && G.o ? -1 : 0.8), 0, 1); G.go = 0;
  if (G.o || S.ca > 2.5 && (want ? G.n < 3 : G.n > 0)) { i = want ? (G.n < 3 ? G.n + 1 : 0) : G.n; var to = PLP[i][2], d = to - G.p; G.o = 1; if (Math.abs(d) < 0.3) { if (!i) G.o = 0; else G.n += want ? 1 : -1; } else { G.l = d > 0 ? 1 : -1; G.go = 1; G.p += G.l * Math.min(Math.abs(d), k.dt * 8); } } return G; }
function pathman(k, G) { if (!G.o) return; var i = 1; while (i < 3 && G.p > PLP[i][2]) i++; var a = PLP[i - 1], b = PLP[i], f = (G.p - a[2]) / (b[2] - a[2]), x = Math.round(lerp(a[0], b[0], f)), y = Math.round(lerp(a[1], b[1], f)), g = G.go ? gait(G.p, 1.8) : 0; k.wl = 0.6; var q = nq(k, '#d8604c'), d = nq(k, '#3c3c60');
  px(x - (g === 1 ? 1 : 0), y - 1, d); px(x + 1, y - 1, d); rect(x, y - 4, 2, 3, q); rect(x, y - 6, 2, 2, nq(k, '#ffcfa6')); hl(x, y - 7, 2, nq(k, '#6c4838')); k.wl = 0; vl(x + G.l * 2, y - 6, 4, nq(k, '#a08060')); rect(x + (G.l > 0 ? 2 : -2), y - 8, 2, 2, '#ffe890'); glo(k, x + G.l * 2, y - 7, 8, '#ffb044', 0.6); }
function pathlamps(k, S, G, RX, RW) { var t = k.t, i, y, z5 = (1 - 0.5 * Math.min(1, k.k1) - 0.35 * S.w[3]) * (1 - 0.6 * k.dw); for (i = 1; i <= G.n; i++) { var x = PLP[i][0], b = PLP[i][1] + 1, f5 = G.f[i]; vl(x, b - 5, 6, nq(k, '#8c7058')); rect(x - 1, b - 8, 3, 3, '#ffc860'); rect(x - 1, b - 7, 3, 1, '#fff4c0'); glo(k, x, b - 6, 9, '#ffac48', 0.5 * z5 * f5); glo(k, x, b + 1, 7, '#ffa040', 0.24 * z5 * f5);
    if (S.sn < 0.5) for (y = b + 1; y < H; y++) if ((y + Math.floor(t * 2 + i)) % 3) { var X = Math.round(Math.max(x + 1, RX(y) - RW(y) * 0.62) + Math.sin(y * 1.3 + t * 2 + i) * 0.8); if (X < RX(y) + RW(y) - 2) hl(X, y, 2, '#ffd070', 0.8 * f5 * (1 - (y - b) / 16)); } } }
/* downpour: four farm ducks who like the weather; at night they sleep, bills under their wings */
function ducks(k, S, want, td) { [[80, 55, '#b8b4b0', '#2c9c6c', 0], [74, 62, '#a87850', '#c09468', 1.7], [84, 61, '#ffffff', '#ffffff', 3.1], [79, 60, '#ffd848', '#ffd848', 4.4]].forEach(function (q, n) { var A = wlk(k, S, 'dk' + n, want, q[0], q[1], 1, 0, 136 - q[0], n === 3 ? 10 : 9, 3 + n * 0.5, n * 0.2); if (!A) return; k.wl = 0.6; var x = Math.round(A.x), y = Math.round(A.y), l = A.e > 0.2 && A.v > 0 ? 1 : -1, c = nq(k, q[2]), h = nq(k, q[3]), o = nq(k, '#ff9430'), u = n === 3 ? 0 : 1, dp = !A.e && Math.sin(k.t * 0.8 + q[4]) > 0.72;
    if (A.e) { px(x + (A.st === 1 ? -1 : 0), y, o); px(x + 1, y, o); } var by = y - 1 - (A.e ? 0 : -1) , w = u ? 5 : 3; rect(x - (w >> 1), by - u, w, 1 + u, c); px(x - l * ((w >> 1) + 1), by - u, c);
    if (td === 2 && !A.e && S.ca > 3 + n) { rect(x - (u ? 1 : 0), by - u - 1, u + 1, 1, h); hl(x - 1, by - u, 2, mix(c, '#50485c', 0.35)); } else if (dp) { px(x + l * ((w >> 1) + 1), by, h); px(x + l * ((w >> 1) + 1), by + 1, o); } else { rect(x + (l > 0 ? (w >> 1) : -(w >> 1) - u), by - u - 2 - u, 1 + u, 2 + u, h); px(x + l * ((w >> 1) + 1 + u), by - u - 1 - u, o); if (u) px(x + l * (w >> 1), by - u - 1, n ? c : '#ffffff'); }
    if (!A.e) hl(x - 3, y + 1, 7, nq(k, '#a8d8d8'), 0.5); k.wl = 0; }); }
/* sleet at night: a stag and a hind come down to the river to drink */
function deer(k, S, want) { [[74, 62, 0], [91, 62, 1]].forEach(function (q, n) { var A = wlk(k, S, 'de' + n, want, q[0], q[1], 1, 0, 140 - q[0], 13 - n, 5 + n * 1.4, n * 0.3); if (!A) return; var x = Math.round(A.x), y = Math.round(A.y), l = A.e > 0.2 && A.v > 0 ? 1 : -1, c = mix(nq(k, '#e0a068'), '#d09460', 0.45), d = mix(c, '#3c2c34', 0.45), w = mix(nq(k, '#fff0dc'), '#fff0dc', 0.3), s = A.st, dn = !A.e && Math.sin(k.t * 0.4 + n * 2.9) > 0.35, P = function (a, b, W0, h, z) { rect(l > 0 ? x + a : x - a - W0 + 1, y + b, W0, h, z); };
    P(-4, -8, 8, 3, c); P(-3, -5, 6, 1, w); P(-5, -8, 1, 2, w); P(-4 - (s === 1 ? 1 : 0), -5, 1, 5, d); P(-2 + (s === 1 ? 1 : 0), -5, 1, 5, c); P(2 - (s === 1 ? 1 : 0), -5, 1, 5, d); P(3 + (s === 1 ? 1 : 0), -5, 1, 5, c);
    if (dn) { P(4, -7, 2, 3, c); P(5, -4, 2, 2, c); P(5, -2, 3, 2, c); P(8, -1, 1, 1, d); if (!n) { P(7, -5, 1, 3, w); P(8, -5, 2, 1, w); P(8, -3, 2, 1, w); } else P(6, -4, 2, 1, c); } else { P(3, -11, 2, 4, c); P(4, -13, 3, 3, c); P(7, -12, 1, 2, c); P(8, -11, 1, 1, d); P(5, -12, 1, 1, '#201820'); if (!n) { P(3, -17, 1, 4, w); P(6, -17, 1, 4, w); P(2, -16, 1, 1, w); P(7, -16, 1, 1, w); P(4, -14, 2, 1, w); } else { P(3, -14, 1, 2, c); P(6, -14, 1, 1, c); } } }); }
/* the tower owl on its round over the valley: long glides, a few slow beats */
function owl(k, S, want) {
  var G = S.k.ow || (S.k.ow = { x: want && S.ca > 90 ? 30 : -12, on: want && S.ca > 90, c: want && S.ca > 90 ? 0 : 9 }); G.c += k.dt; if (!G.on) { if (want && G.c > 6 && S.ca > 4) { G.on = true; G.x = -10; } return; } G.x += k.dt * 11; if (G.x > 138) { G.on = false; G.c = 0; return; }
  var X = Math.round(G.x), Y = Math.round(27 + Math.sin(G.x * 0.05) * 4), q = nq(k, '#ffeed0'), b = mix(q, '#8c7c70', 0.4), f = Math.sin(G.x * 0.09) > 0.1 ? Math.sin(k.t * 7) : 0.15, u = f > 0.4 ? -2 : f < -0.4 ? 1 : 0; rect(X - 2, Y, 4, 2, q); rect(X + 2, Y - 1, 2, 2, q); px(X + 3, Y, '#3c3040'); hl(X - 4, Y, 2, b); hl(X - 1, Y + (u ? (u > 0 ? 2 : -1) : -1), 3, b); if (u) { hl(X - 2, Y + (u > 0 ? 3 : -2), 3, b); hl(X - 3, Y + (u > 0 ? 4 : -3), 2, b); }
}
/* partly: the picnic pair stays to see the sun down; at night two others bring a telescope */
function dusky(k, S, w1, w2) {
  var a = wlk(k, S, 'pa', w1, 92, 62, 1, 0, 44, 10, 3, 0.2, off(S, 'pc', 72)), b = wlk(k, S, 'pb', w1, 100, 62, 1, 0, 36, 9, 3, 0, off(S, 'pc', 72)), qa = ['#3c78d0', '#34406c', '#f0c860', 'm'], qb = ['#ff9ac0', '#c84878', '#7c4038', 'd']; k.wl = 0.45; if (a) { if (a.e) gent(k, a.x, 62, qa, 1, 0, a.st); else sit(k, 92, 62, qa, -1); } if (b) { if (b.e) gent(k, b.x, 62, qb, 1, 0, b.st); else sit(k, 100, 62, qb, -1); }
  k.wl = 0.3; var m = wlk(k, S, 'ta', w2, 104, 62, 1, 0, 34, 9, 3, 0.3), n = wlk(k, S, 'tb', w2, 121, 62, 1, 0, 20, 8, 3, 0); if (m) { var x = Math.round(m.x), T = nq(k, '#e8c070'), lg = nq(k, '#7c5c50'), c = m.e > 0; if (c) { line(x + 2, 58, x + 9, 55, T); hl(x + 3, 59, 7, lg); } else { line(108, 55, 114, 50, T); line(108, 56, 115, 50, T); rect(114, 49, 2, 2, mix(T, '#ffffff', 0.5)); line(112, 54, 109, 61, lg); line(112, 54, 115, 61, lg); } gent(k, x, 62, ['#8c6cc0', '#34406c', '#4c3c44', 'm'], 1, 3, m.st); } if (n) gent(k, n.x, 62, ['#50a890', '#345c70', '#c87840', 'd'], 1, n.e ? 0 : Math.sin(k.t * 0.5) > 0.2 ? 2 : 0, n.st); k.wl = 0;
}
/* ---- cast and props for the pages of the valley ---- */
function nq(k, q) { return k.wl > 0 && k.dw < 1 ? mix(T5(k, q), mix(scl(q, 0.96), '#ff9c4c', 0.14), k.wl * (1 - k.dw)) : T5(k, q); }
/* a walker's leg position from the distance covered: 1 apart, 2 passing */
function gait(d, n) { return 1 + (Math.floor(Math.abs(d) / (n || 1.6)) & 1); }
/* st: 0 stands, 1 and 2 walk (see gait). q: [coat, legs, hat, kind]; kinds: m tall man with a brimmed hat, d woman in a long skirt, c child, s stout man with a cap. arm: 0 down, 1 both up, 2 one waving, 3 reaching right, 4 reaching left */
function gent(k, x, y, q, a, arm, st) {
  var A = nq(k, q[0]), B = nq(k, q[1]), Ht = nq(k, q[2]), sk = nq(k, '#ffcfa6'), K = q[3], h, w = K === 's' ? 5 : 3, l = Math.floor(w / 2), ty; x = Math.round(x); y = Math.round(y); st = st || 0;
  function legs() { if (st === 2) px(x, y - 1, B, a); else { px(x - (st ? 2 : 1), y - 1, B, a); px(x + 1, y - 1, B, a); } }
  if (K === 'c') { if (st) legs(); else { px(x, y - 1, B, a); px(x + 1, y - 1, B, a); } rect(x - 1, y - 4, 3, 3, A, a); rect(x - 1, y - 7, 3, 3, sk, a); hl(x - 1, y - 7, 3, Ht, a); px(x, y - 8, Ht, a); ty = y - 4; }
  else if (K === 'd') { if (st) { rect(x - 2, y - 3, 5, 2, B, a); px(x - (st === 1 ? 2 : 0), y - 1, Ht, a); px(x + (st === 1 ? 2 : 1), y - 1, Ht, a); } else rect(x - 2, y - 3, 5, 3, B, a); rect(x - 1, y - 7, 3, 4, A, a); rect(x - 1, y - 10, 3, 3, sk, a); hl(x - 1, y - 10, 3, Ht, a); rect(x - 2, y - 10, 1, 3, Ht, a); ty = y - 7; }
  else { h = K === 'm' ? 4 : 3; legs(); hl(x - l, y - 2, w, B, a); rect(x - l, y - 2 - h, w, h, A, a); rect(x - 1, y - 5 - h, 3, 3, sk, a); if (K === 'm') { hl(x - 2, y - 5 - h, 5, Ht, a); hl(x - 1, y - 6 - h, 3, Ht, a); } else { hl(x - 1, y - 5 - h, 4, Ht, a); } ty = y - 2 - h; }
  var wv = Math.sin(k.t * 5 + x) > 0 ? 1 : 0; if (arm === 1 || arm === 2) { px(x + l + 1, ty, A, a); vl(x + l + 2 + (arm === 2 ? wv : 0), ty - 3, 3, sk, a); } if (arm === 1) { px(x - l - 1, ty, A, a); vl(x - l - 2, ty - 3, 3, sk, a); } if (arm === 3) hl(x + l + 1, ty + 1, 3, sk, a); if (arm === 4) hl(x - l - 3, ty + 1, 3, sk, a); return ty;
}
function wheel(k, x, y, r, a, ro) { var q = nq(k, '#7c4c44'), h = nq(k, '#d8a070'), i; disc(x, y, r, q, a); if (r > 2) disc(x, y, r - 1, h, a); for (i = 0; i < 3; i++) { var c = Math.cos(ro + i * PI / 3) * (r - 0.6), s = Math.sin(ro + i * PI / 3) * (r - 0.6); line(Math.round(x - c), Math.round(y - s), Math.round(x + c), Math.round(y + s), q, a); } px(x, y, h, a); }
/* n picks the individual: big ewe, black-faced ram with horns, lamb, dark sheep */
function sheep(k, x, y, n, a, l, st) {
  var W0 = nq(k, ['#fff8ec', '#f0e4d4', '#ffffff', '#8c7480'][n]), F = nq(k, ['#e8b8a0', '#4c3c50', '#f4c8b0', '#f0dcd0'][n]), L = nq(k, '#6c5058'), w = [8, 7, 4, 6][n], h = [4, 4, 3, 3][n], e = l > 0 ? x + w - 1 : x; st = st || 0; vl(x + (st === 1 ? 0 : st && n !== 2 ? 2 : 1), y - 2, 2, L, a); vl(x + w - (st === 1 ? 1 : st && n !== 2 ? 3 : 2), y - 2, 2, L, a); rect(x, y - 1 - h, w, h, W0, a); hl(x + 1, y - 2 - h, w - 2, W0, a); hl(x + 1, y - 2, w - 2, mix(W0, '#7880b8', 0.35), a);
  if (!l) { e = x + (w >> 1) - 1; rect(e, y - 1 - h, 3, 3, F, a); px(e, y - h, L, a); px(e + 2, y - h, L, a); return; }
  rect(l > 0 ? e : e - 2, y - 1 - h, 3, n === 2 ? 2 : 3, F, a); px(l > 0 ? e + 1 : e - 1, y - h, n === 1 ? '#fff4d0' : L, a); if (n === 1) { px(l > 0 ? e : e, y - 2 - h, nq(k, '#d8b880'), a); px(l > 0 ? e - 1 : e + 1, y - 1 - h, nq(k, '#d8b880'), a); }
}
function horse(k, x, y, a, st) { var q = nq(k, '#a8684c'), d = nq(k, '#5c3848'), i; for (i = 0; i < 4; i++) vl(x + [0, 2, 7, 9][i] + ((i + st) & 1 && st >= 0 ? 1 : 0), y - 4, 4, i & 1 ? q : d, a); rect(x, y - 8, 10, 4, q, a); rect(x + 8, y - 12, 3, 5, q, a); rect(x + 10, y - 12, 4, 2, q, a); px(x + 13, y - 11, d, a); px(x + 9, y - 13, q, a); px(x + 11, y - 12, d, a); vl(x + 8, y - 12, 4, d, a); vl(x - 1, y - 8, 5, d, a); hl(x + 1, y - 8, 6, mix(q, '#ffe0b0', 0.35), a); }
function bask(k, x, y, w, h, a) { var q = T5(k, '#b0704c'), i; for (i = 0; i < h; i++) hl(x + (i > h - 3 ? 1 : 0), y - h + i, i > h - 3 ? w - 2 : w, i === 0 ? mix(q, '#ffe0b0', 0.55) : i % 3 === 1 ? mix(q, '#3a2050', 0.3) : q, a); }
/* partly: two clouds of different build; their shadows and the light between them cross the land */
function pclouds(S) { return [[(S.cx * 3.6 + 114) % 240 - 80, 58, 23, 13, 3], [(S.cx * 3.6 + 220) % 240 - 80, 32, 14, 7, 11]]; }
/* long ragged banks with uneven heads, trailing ends and a frayed underside. b: light from below left (dusk), v: light from above right (moon); by day white heads over a soft blue-grey base */
function ebank(w, h, sd) { return bk('eb' + sd, function () { var m = mkm(w, h), x, y, j, D = new Float32Array(w * h); m.b = new Float32Array(w * h);
  for (x = 0; x < w; x++) { var u = x / (w - 1), e = Math.pow(Math.sin(PI * Math.pow(u, sd === 3 ? 0.8 : 1.3)), 0.7), up = h * 0.74 * e * (0.34 + 0.95 * smooth01(N1(x * 0.021 + sd * 1.7), 0.2, 0.75) + (N1(x * 0.06 + sd) - 0.5) * 0.35), dn = h * 0.24 * e * (0.5 + N1(x * 0.03 + sd * 3)), c = h * 0.68 + (u - 0.5) * -2.5 + (N1(x * 0.012 + sd * 5) - 0.5) * 3;
    for (y = 0; y < h; y++) { var d = y < c ? 1 - (c - y) / Math.max(0.6, up) : 1 - (y - c) / Math.max(0.6, dn), n = wfbm(x * 0.07 + sd, y * 0.26 + x * 0.03 + sd * 2) - 0.5; D[y * w + x] = clamp((d + n * 1.5) * 1.9 * Math.min(1, e * 1.6), 0, 1); } }
  for (y = 0; y < h; y++) for (x = 0; x < w; x++) { j = y * w + x; var g = function (X, Y) { return X < 0 || Y < 0 || X >= w || Y >= h ? 0 : D[Y * w + X]; }, a = D[j]; m.a[j] = a * 0.95; m.b[j] = clamp((a * 2 - g(x - 1, y + 2) - g(x - 1, y + 4)) * 0.6 + (y / h - 0.62) * 1.1 + 0.12, 0, 1); m.v[j] = clamp((a * 3 - g(x + 1, y - 1) - g(x + 1, y - 3) - g(x + 2, y - 5)) * 0.32 + (0.45 - y / h) * 0.7 + 0.12, 0, 1); }
  return m; }); }
function ecloud(k, q, a) { var h = q[4] === 3 ? 19 : 12, w = q[1] + 10, m = ebank(w, h, q[4]), X = Math.round(q[0]) - 5, Y = q[2] - h + 5, x, y, j, E = ramp(['#a9bce4', '#c6d4f0', '#e8effc', '#ffffff', '#ffffff']), A = ramp(['#5c7898', '#8c8c98', '#e8a860', '#ffd080', '#ffeab0']), B = ramp(['#30446e', '#42578a', '#5c74a8', '#8098cc', '#b4c6f0']), o = [0, 0, 0];
  for (y = 0; y < h; y++) for (x = Math.max(0, -X); x < w && x + X < W; x++) { j = y * w + x; if (m.a[j] < 0.05) continue; var c = A[m.b[j] * 15 | 0], d = B[m.v[j] * 15 | 0], e = E[clamp(1.12 - y / h + (m.v[j] - 0.4) * 0.35, 0, 1) * 15 | 0]; for (var z = 0; z < 3; z++) o[z] = e[z] * k.dw + c[z] * k.uW + d[z] * k.nW; px(x + X, y + Y, o, a * m.a[j]); } }
function pshade(C2, x, y) { var s = 0, i; for (i = 0; i < 2; i++) { var d = Math.abs(x + (y - 50) * 0.8 - C2[i][0] - C2[i][1] / 2 - 4) / (C2[i][1] * 0.5); s = Math.max(s, 1 - smooth01(d, 0.8, 1.15)); } return s; }
function pup(k, x, y, l, a, st, cs) {
  var q = nq(k, cs ? cs[0] : '#fff0dc'), d = nq(k, cs ? cs[1] : '#8c5848'); x = Math.round(x); if (!l) { rect(x - 1, y - 4, 3, 3, q, a); px(x - 1, y - 1, q, a); px(x + 1, y - 1, q, a); rect(x - 1, y - 6, 3, 2, d, a); px(x, y - 5, q, a); px(x + 2, y - 4, q, a); return; }
  rect(x - 2, y - 4, 5, 2, q, a); px(x, y - 4, d, a); rect(x + (l > 0 ? 2 : -3), y - 6, 2, 2, d, a); px(x - (st === 1 ? 2 : 1), y - 2, q, a); px(x + (st === 1 ? 2 : 1), y - 2, q, a); px(x - (st === 1 ? 3 : 1), y - 1, q, a); px(x + (st === 1 ? 3 : 1), y - 1, q, a); px(x - l * 3, y - 5 - (st === 1 ? 1 : 0), q, a);
}
/* ---- the company: everybody walks on and off, nothing fades ----
   tick keeps one distance per actor: 0 at home, D out of sight. dl: when to set out after a change of weather, rd: reaction before leaving, ok: false holds an actor in the wings.
   Turning round half-way is allowed at any moment, so a change of mind never makes a jump. */
function tick(k, S, nm, want, D, sp, dl, rd, ok) {
  var g = S.g[nm], go; if (!g) g = S.g[nm] = { e: want && S.ca > 90 ? 0 : D, v: 0 };
  if (want) go = g.e <= 0 ? 0 : g.e < D || S.ca > (dl || 3) && ok !== false ? -1 : 0; else go = g.e >= D ? 0 : g.e > 0 || S.ca > (rd || 0) ? 1 : 0;
  if (!go) { g.v = 0; return g.e; } var tv = go > 0 ? sp : -Math.min(sp, 2 + g.e * 2.2); g.v += (tv - g.v) * Math.min(1, k.dt * 5); g.e = clamp(g.e + g.v * k.dt, 0, D); return g.e;
}
function wlk(k, S, nm, want, hx, hy, dx, dy, D, sp, dl, rd, ok) { var e = tick(k, S, nm, want, D, sp, dl, rd, ok); return e >= D ? null : { x: hx + dx * e, y: hy + dy * e, e: e, v: S.g[nm].v * dx, st: e > 0 && Math.abs(S.g[nm].v) > 0.4 ? gait(e, sp > 7 ? 2.2 : 1.6) : 0 }; }
/* an animal turns by way of a front view */
function face(k, S, nm, l) { var f = S.fc[nm] || (S.fc[nm] = { l: l, t: 1 }); f.t += k.dt; if (f.l !== l) { if (f.l) { f.l = 0; f.t = 0; } else if (f.t > 0.24) f.l = l; } return f.l; }
function off(S, nm, D) { return !S.g[nm] || S.g[nm].e >= D; }
/* carts only ever roll forwards: in from beyond the lower left corner (q < 0), parked (0), out past the right edge */
function roll1(k, g, want, q0, q1, hold, ready) {
  if (g.q >= q1) { g.v = 0; if (want && ready) g.q = q0; return; }
  if (g.q === 0 && (want || hold)) { g.v = 0; return; } var tv = g.q < 0 && want ? Math.min(10, 1.6 - g.q * 1.6) : 12; g.v += (tv - g.v) * Math.min(1, k.dt * 2.5); var n = g.q + g.v * k.dt; g.q = g.q < 0 && n >= 0 && (want || hold) ? 0 : Math.min(q1, n);
}
function sheaf(k, x, y, big) { var g = nq(k, '#f0cc5c'), g2 = nq(k, '#c89840'), T = nq(k, '#a86c34'); x = Math.round(x); y = Math.round(y); (big ? [2, 2, 1, 1, 2, 2, 3] : [1, 1, 0, 1, 2]).forEach(function (w, i, L) { var Y = y - L.length + i; hl(x - w, Y, w * 2 + 1, g); if (w) px(x + w, Y, g2); if (w > 1 && i > 2) px(x - 1 + (i & 1), Y, g2); if (w === (big ? 1 : 0)) hl(x - w, Y, w * 2 + 1, T); }); }
/* partly: the crew's picnic, warm when the light reaches it. Leaving: food into the basket, the cloth rolled up, and off with both */
function picnic(k, S, want, ok) {
  var t = k.t, i, j, r = nq(k, '#ff5a50'), w = nq(k, '#fff8ea'), e = tick(k, S, 'pc', want, 72, 11, 3, 0, ok), p, c, u, m, f, b, l;
  if (e < 72) { p = Math.min(1, e / 14); c = Math.max(0, e - 14); f = clamp(p / 0.3, 0, 1); u = clamp((p - 0.25) / 0.75, 0, 1); m = Math.round(lerp(66, 94, u)); b = Math.round(Math.min(2, c));
    for (j = 0; j < 4; j++) for (i = 0; i < 20 + j * 2; i++) if (70 - j + i >= m) px(70 - j + i, 59 + j, ((i - j + 40) >> 1) + j & 1 ? r : w);
    if (f < 1) { rect(Math.round(lerp(76, 82, f)), Math.round(lerp(60, 58, f) - Math.sin(f * PI) * 2), 2, 1, nq(k, '#ffd040')); rect(Math.round(lerp(86, 81, f)), Math.round(lerp(60, 58, f) - Math.sin(f * PI) * 3), 2, 2, nq(k, '#58b8e0')); }
    bask(k, Math.round(80 + c), 60 - b, 5, 3, 1);
    gent(k, 72 + u * 6 + c, 60, ['#3c78d0', '#34406c', '#f0c860', 'm'], 1, e > 0 || Math.sin(t * 0.7) > 0.3 ? 3 : 0, c > 0 ? gait(c, 2.2) : u > 0 && u < 1 ? gait(u * 6, 1.5) : 0); gent(k, 90 + c, 61, ['#ff9ac0', '#c84878', '#7c4038', 'd'], 1, e > 0 || Math.sin(t * 0.7 + 2.4) > 0.4 ? 4 : 0, c > 0 ? gait(c, 2.2) : 0);
    if (u > 0) { i = Math.round(Math.min(m - 1, 87) + c); j = 58 - Math.round(Math.min(4, c)); rect(i, j, u > 0.5 ? 3 : 2, 5, r); hl(i, j + 1, u > 0.5 ? 3 : 2, w); hl(i, j + 3, u > 0.5 ? 3 : 2, w); } }
  /* a child trots to and fro; the dog runs wider and overtakes, now in front, now behind, and turns by facing us for a moment */
  u = t * 0.36; var K = wlk(k, S, 'kid', want, 111 + Math.sin(u) * 5, 62, 1, 0, 30, 9, 3.4, 0.3), D = wlk(k, S, 'pup', want, 111 + Math.sin(u + 0.9) * 13, 0, 1, 0, 39, 12, 3.8, 0.5);
  function kid() { if (K) gent(k, K.x, 62, ['#ffc83c', '#3c7c64', '#a04c3c', 'c'], 1, 2, K.e > 0 || Math.abs(Math.cos(u)) > 0.2 ? gait(K.x, K.e > 0 ? 2 : 1.3) : 0); }
  if (D) { var v = Math.cos(u + 0.9) * 4.68 + D.v; l = face(k, S, 'pup', v > 0.65 ? 1 : v < -0.65 ? -1 : 0); } if (D && l < 0) pup(k, D.x, 61, l, 1, gait(D.x, 1.4)); kid(); if (D && l >= 0) pup(k, D.x, 62, l, 1, l ? gait(D.x, 1.4) : 0);
}
/* cloudy: harvest home. The reapers carry their sheaves in and set them up, and gather them again when they go; the donkey cart keeps to its own round */
function harvest(k, S, SH, want, cw, ok) {
  var t = k.t, i, g = nq(k, '#f0cc5c'), g2 = nq(k, '#c89840'), bq = nq(k, '#8c8494'), hw = nq(k, '#a86448'), C0 = S.k.hc || (S.k.hc = { u: cw ? (t * 3 + 22) % 192 : 0, on: cw, r: 1 });
  function Y(x) { var i, v = 0, q = Math.max(x, 98); for (i = -2; i < 3; i++) v += SH(Math.round(q) + i); return Math.min(61, v / 5 + 9) + Math.max(0, 98 - x) * 0.6; }
  if (!C0.on && cw && S.ca > 3.5) C0.on = true; C0.r += ((cw ? 1 : 4) - C0.r) * Math.min(1, k.dt * 1.5); if (C0.on) { C0.u = (C0.u + k.dt * 3 * C0.r) % 192; if (!cw && C0.u % 96 > 80) { C0.on = false; C0.r = 1; C0.u = 0; } }
  var u = C0.u, dn = u < 96, d = dn ? u : u - 96, sx = !C0.on || d > 80 ? null : dn ? 148 - d : 68 + d; function cart() { var x = Math.round(dn ? sx - 6 : sx + 6), y = Math.round(Y(sx)), o = gait(sx, 1.6) === 1 ? 1 : 0; function b(dx, y, w, h, q, al) { rect(dn ? x + dx : x - dx - w + 1, y, w, h, q, al === undefined ? 1 : al); }
    b(7, y - 6, 12, 2, hw); if (dn) for (i = 0; i < 5; i++) b(7 + (i > 2 ? i - 2 : 0), y - 7 - i, 12 - (i > 2 ? (i - 2) * 2 : 0), 1, i & 1 ? g2 : g); else { b(7, y - 8, 1, 2, hw); b(11, y - 8, 1, 2, hw); b(14, y - 8, 1, 2, hw); b(18, y - 8, 1, 2, hw); b(7, y - 9, 12, 1, mix(hw, '#ffe0b0', 0.35)); } wheel(k, x + (dn ? 13 : -13), y - 2, 3, 1, sx / 3); b(3, y - 5, 4, 1, hw);
    b(-4, y - 6, 7, 3, bq); b(-3 - o, y - 3, 1, 3, bq); b(-2 + o, y - 3, 1, 3, bq); b(1 - o, y - 3, 1, 3, bq); b(2 + o, y - 3, 1, 3, bq); b(-7, y - 8, 4, 3, bq); b(-4, y - 10, 1, 2, bq); b(-5, y - 10, 1, 2, bq); b(-7, y - 6, 2, 1, '#f4ecec', 0.8); if (S.uk > 0) { rect(dn ? x + 5 : x - 6, y - 10, 2, 3, mix(hw, '#ffe27a', S.uk)); glo(k, dn ? x + 6 : x - 5, y - 9, 9, '#ffb044', 0.6 * S.uk); } }
  var em = tick(k, S, 'hm', want, 78, 13, 3, 0, ok), ed = tick(k, S, 'hd', want, 61, 12, 3.6, 0.4, ok), cm = Math.max(0, em - 7), cd = Math.max(0, ed - 7), xm = 65 + cm, xd = 84 + cd, s = Math.sin(t * 1.3) * clamp(1 - em / 4, 0, 1), s2 = Math.sin(t * 0.9 + 2);
  /* a small sheaf is pitched between its place in the far field and the reaper's shoulder */
  function toss(e, x0, y0, x1, y1) { var f = Math.min(1, e / 7); sheaf(k, lerp(x0, x1, f), lerp(y0, y1, f) - Math.sin(f * PI) * 5, false); }
  if (em < 78 && cm < 9) sheaf(k, 74, 60, true); if (ed < 61 && !ed) sheaf(k, 81, 54, false); if (em < 78 && !em) sheaf(k, 57, 53, false); if (ed < 61 && cd < 8) sheaf(k, 92, 62, true);
  if (sx !== null && sx > 96) cart();
  /* the big sheaf rides on the back, the small one under the arm, faces free */
  if (em < 78) { if (cm >= 9) sheaf(k, xm - Math.min(4, cm - 9), 60 - Math.min(2, cm - 9), true); gent(k, xm, 61, ['#e8e0d0', '#5c6488', '#e8c060', 'm'], 1, 3, cm > 0 ? gait(cm, 2.4) : 0); line(Math.round(xm + 3), 56, Math.round(xm + 7) + Math.round(s * 2), 61 - Math.round(s * 2), nq(k, '#8c5848')); if (em > 0) toss(em, 57, 53, xm + 4, 60); }
  if (ed < 61) { if (cd >= 8) sheaf(k, xd - Math.min(4, cd - 8), 62 - Math.min(3, cd - 8), true); gent(k, xd, 62, ['#6ca088', '#8c5078', '#d85c4c', 'd'], 1, ed > 0 ? 3 : s2 > 0.25 ? 3 : s2 < -0.25 ? 4 : 0, cd > 0 ? gait(cd, 2.4) : 0); if (ed > 0) toss(ed, 81, 54, xd + 4, 61); }
  if (sx !== null && sx <= 96) cart();
}
/* fog's small mystery: a shepherd with a hand lantern leads the flock up the hill out of the mist, over the brow, and later down into it again. If the mist drains they trot on over the brow, or down and out of the picture */
function mistflock(k, S, SH, want, ok, home) {
  var G = S.k.mf || (S.k.mf = { s: want && S.ca > 90 ? home ? 104 : (k.t * 2.4 + 172) % 214 : 89, on: want && S.ca > 90, r: 1 }), up = 46; if (!G.on && want && S.ca > 3 && ok) { G.on = true; G.s = 89; G.r = 1; }
  function at(o) { var s = (G.s - o + 274) % 214 - 60; return s < -20 || s > 156 || s > up && s < up + 44 ? null : s <= up ? [90 + s, 1] : [226 - s, -1]; }
  if (G.on) { G.r += ((want ? 1 : 4.4) - G.r) * Math.min(1, k.dt * 1.5); G.s = (G.s + k.dt * 2.4 * G.r) % 214; if (G.s > 199 && !want) G.on = false; if (home && want && (G.s > 199 || G.s < 40 && !at(0))) G.s = 89; if (!want && !at(0) && !at(11) && !at(20) && !at(31) && !at(42)) G.on = false; } if (!G.on) return;
  function gy(x) { var i, v = 0, q = clamp(x, 90, 125); for (i = -2; i < 3; i++) v += SH(Math.round(q) + i); return v / 5 + 4 + 5 * smooth01(x, 98, 118) + Math.max(0, 90 - x) * 0.8; }
  [[42, 3], [31, 1], [20, 2], [11, 0]].forEach(function (q) { var p = at(q[0]); if (p) sheep(k, Math.round(p[0] - 4), Math.round(gy(p[0])), q[1], 1, p[1], gait(p[0] + q[1] * 0.7, q[1] === 2 ? 1 : 1.5)); });
  var p = at(0); if (!p) return; var x = Math.round(p[0]), y = Math.round(gy(p[0])), l = p[1], lx = x + l * 5, c = nq(k, '#7c5c48'); gent(k, x, y, ['#4c7c74', '#5c4450', '#a8744c', 'm'], 1, l > 0 ? 3 : 4, gait(p[0], 1.5)); vl(x - l * 3, y - 9, 9, c); px(x - l * 4, y - 10, c);
  px(lx - (l > 0 ? 0 : 1), y - 5, c); rect(lx - (l > 0 ? 0 : 1), y - 4, 2, 3, '#ffe27a'); glo(k, lx, y - 3, 8, '#ffb850', 0.45 + 0.3 * k.nightF);
}
/* downpour: gutters gush, terraces run, two rush a tarpaulin over the basket, one child is delighted. g lengthens the runnels from the top */
function gush(k, SH, g) {
  var t = k.t, wq = T5(k, '#e4f4f8'), w2 = T5(k, '#a4ccd8'), i, y, x, a = Math.min(1, g * 5); [[5, 6], [12, 5], [28, 6], [35, 5]].forEach(function (q, n) { var b = SH(q[0] + 2) + 2, X = q[0] + q[1] + 1, e = b - 5 + 7 * Math.min(1, g * 2.5); for (y = b - 5; y < e; y++) rect(X + (y > b - 3 ? 1 : 0), y, 2, 1, (y - Math.floor(t * 16) + n) % 3 ? wq : w2, a); if (g > 0.4) hl(X - 1, b + 1 + (Math.floor(t * 5 + n) & 1), 5, wq, 0.8 * clamp(g * 3 - 1.2, 0, 1)); });
  [[8, 1], [18, 1], [45, 1], [92, -1], [104, -1], [118, -1]].forEach(function (q, n) { x = q[0]; var y0 = SH(q[0]) + 2, e = y0 + (H - y0) * clamp(g * 1.4 - 0.1 - n % 3 * 0.1, 0, 1); for (y = y0; y < e; y++) { if ((y + n) % 6 < 2) x += q[1]; rect(x, y, n & 1 ? 1 : 2, 1, (y * 2 - Math.floor(t * 18) + n * 5) % 7 < 4 && (y * 2 - Math.floor(t * 18) + n * 5) % 7 >= 0 ? wq : w2, 0.85 * a); } });
}
/* the two bring the basket in under the sheet, and take it away the same way */
function tarp(k, S, want, wh, ok, w2) {
  var t = k.t, G = S.k.tp || (S.k.tp = { c: t % 17, cy: false, on: want }), i; if (!G.on && want && S.ca > 3 && ok) { G.on = true; G.c = 0; G.cy = true; }
  if (G.on) { if (want) { G.c += k.dt; if (G.cy && G.c >= 4.5 && G.c < 13.5) G.cy = false; if (G.c >= 17) G.c -= 17; } else if (G.c < 4.5) G.c += k.dt * 1.5; else if (G.c < 13.5) { G.c = 13.5; G.cy = true; } else { G.c += k.dt * 1.2; if (G.c >= 17) { G.c = 0; if (G.cy) G.on = false; } } }
  if (G.on) { var c = G.c, run = c < 4.5 ? 1 - smooth01(c, 0, 4.5) : c > 13.5 ? smooth01(c, 13.5, 17) : 0, X = Math.round(84 + run * 56), mv = Math.min(1, run * 12), s = run > 0.002 && run < 0.998 ? gait(run * 56, 3) : 0, q = nq(k, '#ffb830'), q2 = nq(k, '#e07c28'), bx = G.cy ? X - 84 : 0, by = G.cy ? -Math.round(mv * 2) : 0; bask(k, 81 + bx, 61 + by, 9, 6, 1); rect(83 + bx, 53 + by, 5, 2, nq(k, '#f0503c'));
    gent(k, X - 7, 62, ['#3c68b8', '#34406c', '#f0503c', 's'], 1, 1, s); gent(k, X + 12, 62, ['#5cb088', '#7c4870', '#5c3c44', 'd'], 1, 1, s);
    for (i = -9; i <= 15; i++) { var sag = Math.sin((i + 9) / 24 * PI) * (2.4 - 1.4 * mv), Y = Math.round(50 + sag + Math.sin(i * 0.5 - t * 9) * 0.8 * mv); rect(X + i, Y, 1, 3, i % 6 === 0 ? q2 : q); if (S.lv[8] > 0.3 && (i * 7 + Math.floor(t * 8)) % 9 === 0) px(X + i, Y - 1, wh); } if (mv < 1) for (i = 0; i < 9; i++) px(X + 16, 53 + i, (i + Math.floor(t * 14)) % 3 ? wh : '#a8d0e0', (1 - mv) * S.lv[8]); }
  var g = S.gd[8], w = Math.round(13 * g), pq = T5(k, '#b8dce8'); if (w > 1) { hl(113 - (w >> 1), 61, w, pq, 0.8); hl(114 - (w >> 1), 62, Math.max(1, w - 3), pq, 0.8); }
  var J = wlk(k, S, 'jc', w2, 113, 61, 1, 0, 22, 8, 3.2, 0.6); if (J) { var j = Math.abs(Math.sin(t * 2.1)) * clamp(1 - J.e / 2, 0, 1); gent(k, J.x, 61 - j * 5, ['#ffe03c', '#3c5c9c', '#ffe03c', 'c'], 1, 1, J.st); if (j < 0.35 && !J.e && g > 0.5) for (i = 0; i < 4; i++) { px(109 - i, 59 - i * (1 - i * 0.18) * 1.6, wh); px(117 + i, 59 - i * (1 - i * 0.18) * 1.6, wh); } }
}
function pour(k, lv) {
  var t = k.t, i, j, n = Math.round(118 * lv), c1 = T5(k, '#f0fafc'), c2 = T5(k, '#b4d4dc'); for (i = 0; i < n; i++) { var near = i % 3 === 0, sp = near ? 118 : 84, yl = near ? 53 + hsh(i * 3) * 11 : 40 + hsh(i * 3) * 18, L = near ? 9 : 5, p = t * sp + hsh(i * 11) * 400, cy = Math.floor(p / 82), y = p % 82 - 6, x = Math.floor(hsh(i * 7 + cy * 1.7) * W); for (j = 0; j < L; j++) if (y - j < yl && y - j >= 0) px(x, y - j, near ? c1 : c2, (near ? 0.8 : 0.55) * (1 - j / L * 0.6)); if (near && y > yl && y < yl + 14) { var f = (y - yl) / 14; px(x - 1 - f * 2, yl - 1 - Math.sin(f * PI) * 2, c1, 1 - f * 0.5); px(x + 1 + f * 2, yl - 1 - Math.sin(f * PI) * 2, c1, 1 - f * 0.5); } }
  for (i = 0; i < 9; i++) for (j = 0; j < W; j++) px(j, 63 - i, c1, lv * 0.34 * (1 - i / 9) * (0.5 + N1(j * 0.03 + t * 0.12)));
}
/* hail: the flock under the hay wagon, a woman under her bucket, white balls hopping off everything. A horse draws the wagon up from below and is led off; it backs into the shafts again to take the wagon away */
function flock(k, S, want, ok, td) {
  var t = k.t, i, hq = nq(k, '#a86448'), g = nq(k, '#f0cc5c'), g2 = nq(k, '#d0a044'), sh = td === 2 ? 0.4 : Math.sin(t * 0.7), G = S.k.wg || (S.k.wg = { q: want ? 0 : 64, h: want ? 30 : 0, v: 0 }), park = G.q === 0;
  var SP = [[72, 0, -1, 0.8, -1], [88, 1, 0.9, 0.8, 1], [82, 2, -0.5, 0.8, 0]].map(function (q, n) { return wlk(k, S, 'sh' + n, want && park, q[0], 62, q[2], q[3], 13, 8, 3, 0.2 + n * 0.3, ok); }), out = !SP[0] && !SP[1] && !SP[2];
  roll1(k, G, want, -36, 64, !want && (!out || G.h > 0), S.ca > 2.5); if (G.q === 0) G.h = clamp(G.h + k.dt * (want ? 9 : out || S.ca > 0.4 ? -15 : 0), 0, 30);
  if (G.q < 64) { var X = Math.round(G.q), Y = G.q < 0 ? Math.round(-G.q * 0.62) : 0, hx = Math.round(104 + G.q + G.h); rect(70 + X, 54 + Y, 28, 8, T5(k, '#2c5c70'), 0.62); }
  SP.forEach(function (p, n) { if (!p) return; var l = p.e > 0.3 ? (p.v > 0 ? 1 : -1) : n === 2 ? (sh > 0.3 ? 1 : sh < -0.3 ? -1 : 0) : n ? 1 : -1; sheep(k, Math.round(p.x), Math.round(p.y) + (td === 2 && !p.e && S.ca > 3 + n ? 1 : 0), n, 1, face(k, S, 'sh' + n, l), p.st); });
  if (G.q < 64) { rect(68 + X, 51 + Y, 31, 3, hq); hl(68 + X, 51 + Y, 31, mix(hq, '#ffe0b0', 0.4)); for (i = 0; i < 6; i++) hl(70 + X + (i > 2 ? (i - 2) * 2 : 0), 50 + Y - i, 27 - (i > 2 ? (i - 2) * 4 : 0), i & 1 ? g2 : g); wheel(k, 69 + X, 58 + Y, 4, 1, 0.3 + G.q / 4); wheel(k, 98 + X, 58 + Y, 4, 1, 0.7 + G.q / 4); hl(99 + X, 53 + Y, 7, hq); if (G.h < 30) horse(k, hx, 62 + Y, 1, G.q || G.h > 0 ? gait(G.q + G.h, 2.4) - 1 : -1); }
  /* the dark one trots in late, looks about, thinks better of it and trots off again */
  var D = S.k.ds || (S.k.ds = { c: t % 16, on: want && td < 2 }); var wd5 = want && td < 2; if (!D.on && wd5 && S.ca > 4 && ok) { D.on = true; D.c = 0; } if (D.on) { if (wd5) D.c = (D.c + k.dt) % 16; else if (D.c < 5) D.c += k.dt * 1.6; else if (D.c < 11.8) D.c = 11.8; else { D.c += k.dt * 1.3; if (D.c >= 16) D.on = false; } }
  if (D.on) { var c = D.c, x = c < 5 ? 136 - c * 6 : c > 12.5 ? 106 + (c - 12.5) * 9 : 106, go = c < 5 || c > 12.5, l = c < 11.8 ? -1 : c < 12.5 ? 0 : 1; sheep(k, Math.round(x), 62 - (go && gait(x, 2) === 2 ? 1 : 0), 3, 1, l, go ? gait(x, 2) : 0); }
  var B = wlk(k, S, 'bk', want && !td, 117, 59, 1, 0, 20, 8, 3, 0.7); if (B) { gent(k, B.x, 59, ['#c8508c', '#5c4888', '#8c4c3c', 'd'], 1, 1, B.st); var b = nq(k, '#8cb0cc'), xb = Math.round(B.x); rect(xb - 3, 47, 7, 3, b); hl(xb - 4, 50, 9, mix(b, '#ffffff', 0.5)); }
}
function hail(k, S, SH, lv, wh) {
  var B = S.hb || (S.hb = []), i, q, t = k.t, sd = T5(k, '#8cb0d8'), HS = [[5, 6], [12, 5], [19, 5], [28, 6], [35, 5]]; function top(x, z) { if (S.k.wg && S.k.wg.q === 0 && x > 70 && x < 97 && z < 0.55) return 46 + Math.abs(x - 83) * 0.18; if (!off(S, 'bk', 20) && Math.abs(x - 117 - S.g.bk.e) < 5 && z < 0.7) return 46; for (var i = 0; i < 5; i++) if (x >= HS[i][0] - 1 && x <= HS[i][0] + HS[i][1] && z < 0.75) return SH(HS[i][0] + 2) + 2 - (i === 2 ? 17 : 8); var s = SH(x); return s > 60 ? 51 + z * 12 : s + 1 + z * (62 - s); }
  while (B.length < 46 * lv) B.push({ x: Math.random() * W, y: -Math.random() * 60, vx: 5, vy: 78, z: Math.random(), n: 0, l: 0 });
  for (i = B.length - 1; i >= 0; i--) { q = B[i]; q.vy += 150 * k.dt * (q.n ? 1 : 0); q.x += q.vx * k.dt; q.y += q.vy * k.dt; var g = top(q.x, q.z); if (q.y >= g && q.vy > 0) { q.y = g; q.n++; q.vy = q.n < 4 ? -44 / q.n * (0.7 + 0.5 * Math.random()) : 0; q.vx = (Math.random() - 0.4) * 30 / q.n; if (q.z < 0.7 && q.n === 1) q.z = Math.min(1, q.z + 0.25); } if (q.n >= 4) { q.vy = 0; q.vx *= 0.96; q.y = g; q.l += k.dt; } if (q.l > 0.7 || q.x < -3 || q.x > W + 3) { if (B.length > 46 * lv) { B.splice(i, 1); continue; } B[i] = q = { x: Math.random() * W, y: -Math.random() * 30, vx: 5, vy: 70 + Math.random() * 20, z: Math.random(), n: 0, l: 0 }; } if (!W3.strip || q.n) { rect(q.x, q.y - 1, 2, 2, wh); px(q.x + 1, q.y, sd); } }
}
function hailpile(k, SH, hp, wh, ct) {
  var i, sd = T5(k, '#a8c4e4'); for (i = 0; i < 120 * hp; i++) { var x = hsh(i * 3.1) * W, s = SH(x), y = s > 60 ? 51 + Math.pow(hsh(i * 7.3), 0.7) * 12 : s + 1 + Math.pow(hsh(i * 7.3), 1.6) * (62 - s); if (ct > 0 && x > 66 && x < 103 && y > 50) continue; rect(x, y, i % 4 ? 1 : 2, 1, wh, 0.95); if (i % 4 === 0) px(x + 1, y + 1, sd, 0.7); }
  [[5, 6], [12, 5], [28, 6], [35, 5]].forEach(function (q, n) { var b = SH(q[0] + 2) + 2; for (i = 0; i < 3 + n % 2; i++) if (hsh(i + n * 5) < hp) rect(q[0] - 1 + Math.floor(hsh(i * 3 + n) * q[1]), b - 6 - (i % 3), 2, 1, wh); });
}
/* sleet: the balloon goes home by road, the road disagrees. The cart comes up from below, sticks, and gets away to the right at last */
function stuck(k, S, want, ok) {
  var t = k.t, G = S.k.sl || (S.k.sl = { q: want ? 0 : 68, v: 0, c: t % 7, hv: 1 }), i, m = S.gd[10], hq = nq(k, '#a06450'), r = nq(k, '#f0503c'), w = nq(k, '#fff0d8'), mud = T5(k, '#7c6460'), y;
  if (m > 0.02) { hl(81 - 25 * m, 62, 50 * m, mud, 0.8 * m); hl(73 - 13 * m, 61, 26 * m, mud, 0.6 * m); hl(114 - 14 * m, 61, 28 * m, mud, 0.5 * m); }
  if (G.q === 0) { G.c += k.dt; if (G.c >= 7) G.c = want ? G.c - 7 : 0; G.hv = clamp(G.hv + k.dt * (want ? 2 : -2.5), 0, 1); } else { G.c = 0; G.hv = 1; } var down = G.c > 5 && G.c < 6.65;
  roll1(k, G, want, -36, 68, G.q === 0 && (down || G.hv > 0), S.ca > 2.5 && ok); if (G.q >= 68) return;
  var c = G.q ? 0 : G.c, heave = c > 2 && c < 5 ? Math.sin((c - 2) / 3 * PI) * G.hv : 0, ro = heave * 1.6 + G.q / 4, X = 66 + Math.round(heave * 2 + G.q), Y = G.q < 0 ? Math.round(-G.q * 0.6) : 0, go = Math.abs(G.v) > 0.3 && G.q !== 0;
  for (i = 0; i < 24; i++) { y = 54 + Y + Math.round((23 - i) * 0.12 - heave); rect(X + i, y, 1, 3, i % 5 ? hq : mix(hq, '#ffe0b0', 0.3)); } bask(k, X + 1, 56 + Y, 7, 6, 1); for (i = 0; i < 5; i++) hl(X + 9 + (i === 0 || i === 4 ? 1 : 0), 49 + Y + i, i === 0 || i === 4 ? 12 : 14, i === 2 ? w : r); vl(X + 12, 49 + Y, 5, nq(k, '#7c4c44')); vl(X + 18, 49 + Y, 5, nq(k, '#7c4c44')); hl(X + 10, 48 + Y, 11, '#ffffff', 0.8); wheel(k, X + 4, 60 + Y, 4, 1, ro); wheel(k, X + 20, 58 + Y, 4, 1, ro); if (!go) hl(X + 1, 62, 8, mud, m); hl(X + 24, 55 + Y, 8, hq);
  horse(k, X + 31, 62 + Y, 1, go ? gait(G.q, 2.4) - 1 : heave > 0.1 ? Math.floor(t * 3) & 1 : -1); hl(X + 32, 53 + Y, 6, '#ffffff', 0.5);
  var gc = nq(k, '#5c8c6c'), sk = nq(k, '#ffcfa6'), hc = nq(k, '#6c4c44'), lg = nq(k, '#34406c');
  /* he slips: arms up, down on his seat, flat out, then sits up, kneels and is back on his feet */
  if (c > 5.25 && c < 5.45 || c > 6 && c < 6.35) { rect(57, 58, 5, 4, gc); rect(57, 55, 3, 3, sk); hl(57, 55, 4, hc); hl(62, 61, 4, lg); hl(61, 59, 2, sk); } else if (c >= 5.45 && c <= 6) { rect(56, 60, 7, 2, gc); rect(53, 59, 3, 3, sk); hl(51, 60, 2, hc); hl(63, 61, 3, lg); }
  else if (c >= 6.35 && c < 6.65) { rect(58, 57, 5, 4, gc); rect(59, 54, 3, 3, sk); hl(59, 54, 4, hc); hl(58, 61, 3, lg); px(62, 61, lg); } else gent(k, 61 + heave * 2 + G.q, 62 + Y, ['#5c8c6c', '#34406c', '#6c4c44', 's'], 1, c > 5 && c < 5.3 ? 1 : 3, go ? gait(G.q, 2.2) : heave > 0.1 ? 1 + (Math.floor(t * 3) & 1) : 0); if (heave > 0.2) for (i = 0; i < 5; i++) px(X - 1 - ((t * 14 + i * 3) % 7), 60 - Math.sin((t * 14 + i * 3) % 7 / 7 * PI) * 4, mud);
}
function slush(k, SH, a, lv, wh) {
  var t = k.t, i, j, ic = T5(k, '#9cbcd0'), rm = T5(k, '#eef6fc'); [[108, 60, 6], [44, 61, 5], [92, 56, 4], [22, 58, 6], [120, 53, 4]].forEach(function (q, n) { hl(q[0] - q[2], q[1], q[2] * 2, rm, a); hl(q[0] - q[2] + 1, q[1] + 1, q[2] * 2 - 2, ic, a); hl(q[0] - q[2] + 2, q[1] + 2, q[2] * 2 - 4, rm, a * 0.8); var p = (t * 0.7 + n * 0.37) % 1; if (p < 0.5) hl(q[0] - 1 - p * 4, q[1] + 1, 2 + p * 8, rm, a * (1 - p * 2)); });
  for (i = 0; i < 26; i++) { var x = Math.floor(hsh(i * 5.1) * W), s = SH(x), y = s > 60 ? 51 + hsh(i * 2.7) * 9 : s + 3 + hsh(i * 2.7) * (58 - s); hl(x, y, 3 + i % 4, rm, a * 0.8); }
  [[5, 6], [12, 5], [28, 6], [35, 5]].forEach(function (q, n) { var b = SH(q[0] + 2) + 2; for (i = 0; i < 3; i++) vl(q[0] - 1 + i * 3, b - 5, 1 + (i + n) % 3, rm, a); var p = (t * 0.8 + n * 0.3) % 1; px(q[0] - 1 + ((n + 1) % 3) * 3, b - 3 + p * p * 5, ic, a);
    for (i = 0; i < 3; i++) hl(q[0] - 1 + i + (n + i) % 3, b - 6 - i, 2 + (n * 2 + i) % 3, rm, a);
    /* smoke, each chimney at its own pace, pressed flat by the damp */
    for (j = 0; j < 12; j++) { var X = q[0] + 3 + j * 1.5, Y = b - 9 - Math.min(5, j * 0.9) + Math.sin(j * 0.6 - t * (0.7 + n * 0.13) + n) * 0.8; rect(X, Y, 2, j > 4 ? 2 : 1, T5(k, '#e4e0e4'), a * 0.55 * (1 - j / 12)); } });
  if (!W3.strip) for (i = 0; i < 46 * lv; i++) { var wet = i % 2, sp = wet ? 66 : 34, p2 = t * sp + hsh(i * 9) * 300, cy = Math.floor(p2 / 72), yy = p2 % 72 - 4, xx = hsh(i * 7 + cy * 1.3) * (W + 30) - 24 + yy * 0.42, yl = 44 + hsh(i * 3) * 20; if (yy > yl) continue; if (wet) for (j = 0; j < 4; j++) px(xx - j * 0.42, yy - j, T5(k, '#e8f0f8'), 0.7 - j * 0.14); else rect(xx, yy, 2, 1, rm, 0.95); }
}
/* lightning: a far thunderhead behind the ridge breathes light; the valley stands and watches */
function farstorm(k, S, a) {
  var x, y, f = S.lf, T0 = T5(k, '#8c6aa4'), T1 = T5(k, '#5c4c8c'), rm = T5(k, '#f0a8a0'), lx = S.lq; for (y = 11; y < 46; y++) { var e = Math.exp(-(y - 13) / 4.2), nl = (N1(y * 0.05 + 2) - 0.5) * 5, L = 29 - 24 * Math.min(1, e) + nl + Math.max(0, y - 32) * -0.5, Rt = 50 + 40 * Math.min(1, e) + (N1(y * 0.06 + 6) - 0.5) * 5 + Math.max(0, y - 32) * 0.4; for (x = Math.max(0, Math.floor(L)); x <= Rt; x++) { var tp = 12.5 + Math.pow((x - 46) / 44, 2) * 2.4 + (N1(x * 0.025 + 4) - 0.5) * 2; if (y < tp - 1) continue; var ed = Math.min(1, (x - L) / (3 + e * 8), (Rt - x) / (1.5 + e * 9), y - tp + 1), q = mix(T0, T1, clamp((y - 12) / 26 + (Rt - x) / 90 - 0.2, 0, 1)), rl = Math.max(0, 1 - (y - tp) / 3, y > 17 ? 1 - (Rt - x) / 4 : 0); if (rl > 0) q = mix(q, rm, rl * 0.6); if (f > 0.01) { var d = 1 - Math.sqrt((x - lx) * (x - lx) + (y - 27) * (y - 27) * 1.3) / 34; if (d > 0) q = mix(q, '#f4e8ff', Math.min(0.92, d * 1.5) * f); } px(x, y, q, a * clamp(ed, 0, 1)); } }
  if (f > 0.35) { var X = lx, r = rng(S.lk); for (y = 33; y < 46; y++) { if (y % 2) X += (r() - 0.5) * 4; px(X, y, '#fffaff', a * (f - 0.35) * 1.5); px(X + 1, y, '#dcc8ff', a * (f - 0.35)); } }
}
function watchers(k, S, want, td) {
  var a = wlk(k, S, 'w0', want, 101, 61, 1, 0, 34, 9, 3.2, 0.4), b = wlk(k, S, 'w1', want, 108, 60, 1, 0, 28, 8, 3, 0.2), c = wlk(k, S, 'w2', want, 114, 60, 1, 0, 21, 8, 3, 0), d = wlk(k, S, 'w3', want, 120, 60, 1, 0, 14, 9, 2.6, 0), q = nq(k, '#d8a890'), w = Math.sin(k.t * 3) > 0 ? 1 : 0; k.wl = 0.3; q = nq(k, '#d8a890');
  if (a) { if (td && !a.e && S.ca > 2) sit(k, 101, 61, ['#e8a04c', '#4c3c78', '#7c4c48', 'm'], -1); else gent(k, a.x, 61, ['#e8a04c', '#4c3c78', '#7c4c48', 'm'], 1, 0, a.st); } if (b) { if (td && !b.e && S.ca > 3.4) sit(k, 108, 60, ['#e06c9c', '#9c4c94', '#5c3448', 'd'], -1); else gent(k, b.x, 60, ['#e06c9c', '#9c4c94', '#5c3448', 'd'], 1, 0, b.st); } if (c) gent(k, c.x, 60, ['#6cc0d8', '#4c4c8c', '#a85c44', 'c'], 1, !c.e && Math.sin(k.t * 0.4) > 0.2 ? 4 : 0, c.st);
  if (d) { var l = face(k, S, 'w3', d.e > 0 && d.v > 0 ? 1 : -1); if (d.e > 0.4 || l > -1) pup(k, d.x, 60, l, 1, d.st, ['#d8a890', '#b07c6c']); else { rect(119, 57, 3, 3, q); rect(118, 55, 3, 2, q); px(118, 54, q); px(122, 58 - w, q); } } k.wl = 0;
}
W3.strip = W3.strip || false;
var PGI = { clear: 0, fog: 1, rain: 2, snow: 3, storm: 4, windy: 5, cloudy: 6, partly: 7, downpour: 8, hail: 9, sleet: 10, lightning: 11 };
/* Twelve pictures of one valley, blended by weight: 0 clear, balloons aloft; 1 fog, a sea of morning mist with crowns and hilltops standing out of it;
   2 rain, balloons tethered low on ropes beside a riverside market; 3 snow, balloons as lanterns over sledging slopes; 4 storm, all packed away under one shelf cloud; 5 windy, race day; 6 cloudy, harvest under a low even ceiling;
   7 partly, light pools and a picnic; 8 downpour, gutters gushing; 9 hail, the flock under the cart; 10 sleet, the cart stuck in slush; 11 lightning, everyone watching a far dry storm */
W3.add({ id: 'balloonvalley', name: 'Balloon Valley', how: 'Each kind of weather is its own picture. Clear: balloons ride over the valley. Partly: light pools cross a picnic. Windy: race day, balloons stream across on the gusts while the mill spins. Cloudy: harvest under a low ceiling the big balloon dips into. Fog: mist fills it, crowns rise into a glowing sky and a shepherd leads sheep up out of it. Downpour, hail, sleet: the balloons are home while gutters gush, sheep shelter and a cart sticks. Lightning: all stand and watch a far dry storm. Rain: they are tethered low beside a riverside market, and when it clears they cast off one by one under a rainbow. Snow: they hang like lanterns over the sledging slope. Storm: all is packed away, windows glow and a shelf cloud sweeps in over the flooding river. At dusk the sun goes down beside the tower: the right slope and the balloons turn gold, blue shade climbs the hill, windows light one by one and the flock comes home. At night the moored balloons fire their burners in turn under the moon',
  ev: [
    { id: 'geese', mean: 600, dur: 18, noNight: true, ok: function (q) { return !q.storm; }, draw: function (e, q) { for (var i = -3; i <= 3; i++) { var x = 132 - e.p * 154 + Math.abs(i) * 5, y = 26 + i * 2.4 + Math.abs(i) * 0.5 - e.p * 5; var X = Math.round(x), Y = Math.round(y), d = Math.sin(e.tt * 5 + i) > 0 ? -1 : 1, sc = sil(q); hl(X - 1, Y, 3, sc, 0.75); px(X - 2, Y + d, sc, 0.75); px(X + 2, Y + d, sc, 0.75); } } },
    { id: 'glow', mean: 900, dur: 14, night: true, ok: function (q) { return !q.day && !q.storm; }, draw: function (e, q, c) { c.st.bvg = env(e.p, 0.2, 0.75); } }
  ],
  draw: function (c, o) {
    var k = setup(c, o), t = k.t, x, y, i, j, h, v, q, all = c.st.bvg || 0, S = c.st.bv5, on = k.storm ? 4 : k.snow ? 3 : k.rain ? 2 : k.cloudy ? 6 : 0, wo = c.st.bvw, clouds = !W3.strip; c.st.bvg = all * 0.98;
    wo = c.st.bvw = o.wind >= 20 || !!wo && o.wind >= 16; if (wo && (on === 0 || on === 6)) on = 5; if (o.page && PGI[o.page] !== undefined) on = PGI[o.page]; if (on !== 4) k.lights = o.lights || on === 2 && k.lights;
    var home = on === 8 || on === 9 || on === 10, sl = home ? 4 : on === 11 ? 8 : on, t5 = !S ? k.el > 0.36 ? 0 : k.el > -0.12 ? 1 : 2 : S.td; if (t5) sl = home || on === 5 ? 4 : t5 === 1 ? [9, 1, 2, 2, 4, 4, 8, 10, 4, 4, 4, 8][on] : [2, 1, 2, 8, 4, 4, 8, 8, 4, 4, 4, 8][on];
    var FL = [0, 0, 0.5, 0, 1, 0, 0, 0, 0.95, 0.2, 0.3, 0.1], LP = [0, 0, 1, 0, 1, 0, 0, 0, 1, 0, 1, 1], SN5 = [0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0.12, 0], WET = on === 2 || on === 4 || home;
    if (!S) { S = c.st.bv5 = { w: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], v: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], lv: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], gd: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], g: {}, k: {}, fc: {}, pt: [], rb: [0, 0, 0, 0], on: on, ct: 99, el: k.el, li: k.lights ? 1 : 0, mr: -1, hp: on === 9 ? 1 : 0, ln: 2, lf: 0, lt: 0, lq: 38, lk: 1, cx: 0, gt: 1.5, ms: 0.4, fl: FL[on], lp: k.el > 0.36 ? LP[on] : 1, sn: SN5[on], td: k.el > 0.36 ? 0 : k.el > -0.12 ? 1 : 2, ca: 99, du: 18, nl: k.el > -0.12 ? 0 : 1, uk: 0, hl: k.el > -0.12 ? 0 : 1, rv: 0, gr: 0, wet: 0, bt: -1, bl: 0, hold: 75, hs: WET ? 1 : 0 }; S.w[on] = S.v[on] = 1; S.lv[on] = 1; S.gd[on] = 1; if (on === 5) S.rb = [1, 1, 1, 1]; }
    /* every part of a change runs on its own clock: S.ct counts from the last change of weather; light follows in ten seconds, rain or snow from the third to the twelfth, the ground last */
    if (S.on !== on) { S.on = on; S.ct = 0; S.ca = 0; } S.ct += k.dt; S.ca += k.dt; S.el += (k.el - S.el) * (1 - Math.exp(-k.dt * 0.35)); k.el = S.el; k.dayF = clamp(k.el / 0.5, 0, 1); k.nightF = clamp(-k.el / 0.25, 0, 1); k.duskF = clamp(1 - Math.abs(k.el - 0.12) / 0.2, 0, 1); S.li += ((k.lights ? 1 : 0) - S.li) * (1 - Math.exp(-k.dt * 0.6)); k.fl *= S.w[4];
    var td = k.el > (S.td === 0 ? 0.32 : 0.4) ? 0 : k.el > (S.td === 2 ? -0.08 : -0.16) ? 1 : 2; if (td !== S.td) { S.td = td; S.ca = 0; } S.du = td === 1 ? Math.min(60, S.du + k.dt) : td === 0 ? 0 : S.du; S.nl = clamp(S.nl + k.dt * (td === 2 ? (S.ca > 9 ? 0.4 : 0) : -0.5), 0, 1); S.uk = clamp(S.uk + k.dt * (td === 1 ? 0.5 : -0.5), 0, 1);
    k.dw = clamp((k.el - 0.12) / 0.5, 0, 1); if (k.dw > 0.996) k.dw = 1; if (k.dw < 0.004) k.dw = 0; k.nW = k.dw > 0 ? 0 : 1 - clamp((k.el + 0.4) / 0.5, 0, 1); k.uW = 1 - k.dw - k.nW; var cr = S.du / 60;
    var act = function (n, a, b) { return on === n && td >= (a || 0) && td <= (b === undefined ? 0 : b); };
    /* after rain: ten seconds of it earn a rainbow once the sky opens, by day or dusk only; snow or night cancels it */
    if (WET) { S.wet = Math.min(10, S.wet + k.dt); S.bt = -1; } else if (on === 1 || on === 6) { S.wet = S.wet < 9 ? 0 : S.wet >= 10 ? 10.5 : S.wet; S.wet -= k.dt * 0.02; S.bt = -1; } else if (on === 3 || on === 11 || k.nightF > 0.05) { S.wet = 0; S.bt = -1; } else if (S.wet >= 9.5) { S.wet = 0; S.bt = 0; S.hold = 65 + Math.random() * 20; } else S.wet = 0;
    if (S.bt >= 0) { S.bt += k.dt; if (S.bt > S.hold + 7) S.bt = -1; }
    S.bl = clamp(S.bl + k.dt * (S.bt > 2 ? 0.2 : on === 0 || on === 5 || on === 7 ? -0.1 : -0.35), 0, 1); S.lv = S.lv.map(function (v, n) { return clamp(v + k.dt * (n === on ? (v > 0 && v < 1 || S.ct > 3 ? 0.11 : 0) : -0.14), 0, 1); }); S.gd = S.gd.map(function (v, n) { return clamp(v + k.dt * (n === on ? (S.ct > 5 ? 0.09 : 0) : S.ct > 2 ? -0.1 : 0), 0, 1); }); S.dr = Math.min(1, S.lv[2] + S.lv[4]); S.hp = clamp(S.hp + k.dt * (on === 9 ? (S.ct > 5 ? 0.06 : 0) : S.ct > 2 ? -0.08 : 0), 0, 1); if (on === 9) S.hc = 1; else if (!S.hp) S.hc = 0;
    S.hs = clamp(S.hs + k.dt * (WET || S.bt >= 0 ? 0.25 : -0.12), 0, 1);
    /* a gust front crosses from the left every four to five seconds; gu(x) is its strength at x */
    S.gt += k.dt * (0.6 + k.wf * 0.6); var gn = Math.floor(S.gt / 4.6), gf = (S.gt % 4.6) * 54 - 44, gs = S.w[5] * (0.7 + 0.5 * hsh(gn * 3.3)); function gu(x) { var d = (x - gf) / (x > gf ? 13 : 34); return gs * Math.exp(-d * d); }
    S.cx += k.dt * (0.6 + S.w[5] * 9); var mr = on === 4 ? 0.12 : on === 11 ? 0.03 : on === 1 ? 0.06 : 0.22 + k.wf * 1.6 + S.w[5] * 0.5 + gu(120) * 0.7; S.mr = S.mr < 0 || S.ct > 12 ? mr : S.mr + (mr - S.mr) * Math.min(1, k.dt * 0.6); S.ms += k.dt * S.mr;
    /* the red balloon is one balloon: rolled up on the ground, on the cart or in the basket it cannot also be in the air */
    var red = !off(S, 'rl', 98) || S.k.sl && S.k.sl.q < 68 || S.k.tp && S.k.tp.on;
    /* each balloon keeps its own mind: it changes plan after its own delay, casts off its ropes first, then flies there at its own speed */
    var dp = (t % 46) / 46, dip = lerp(33, 13, smooth01(dp, 0.12, 0.4) * (1 - smooth01(dp, 0.62, 0.9)));
    var GO = [[80 + Math.sin(t * 0.15) * 7, 24 + Math.sin(t * 0.24) * 7, 84 + Math.sin(t * 0.07) * 3, 38 - Math.sin(t * 0.16) * 10, 84 + Math.sin(t * 0.5) * 0.7, 32.5 + Math.sin(t * 0.7) * 0.8, 80 + Math.sin(t * 0.12) * 4, 27 + Math.sin(t * 0.26) * 2.5, 158, 24 + Math.sin(t * 0.4) * 1.5, 74, 25 + Math.sin(t * 0.5) * 2, 83 + Math.sin(t * 0.09) * 4, dip, 90 + Math.sin(t * 0.13) * 6, 21 + Math.sin(t * 0.2) * 4, 84 + Math.sin(t * 0.3) * 0.5, 32.5 + Math.sin(t * 0.5) * 0.6, 84 + Math.sin(t * 0.5) * 0.7, 32.5 + Math.sin(t * 0.7) * 0.8, 97 + Math.sin(t * 0.12) * 3, 25 + Math.sin(t * 0.2) * 2],
      [41 + Math.sin(t * 0.13) * 5, 34 + Math.sin(t * 0.21 + 1) * 6, 35 + Math.sin(t * 0.06) * 2, 38 + Math.sin(t * 0.17 + 2) * 7, 46 + Math.sin(t * 0.45 + 1) * 0.7, 40 + Math.sin(t * 0.8 + 1) * 0.8, 36 + Math.sin(t * 0.1) * 3, 32 + Math.sin(t * 0.22) * 2, 22, 66, 34, 35 + Math.sin(t * 0.6 + 1) * 3, 42 + Math.sin(t * 0.1) * 4, 36 + Math.sin(t * 0.18) * 4, 38 + Math.sin(t * 0.12) * 8, 33 + Math.sin(t * 0.23) * 5, 22, 68, 46 + Math.sin(t * 0.45 + 1) * 0.7, 40 + Math.sin(t * 0.8 + 1) * 0.8, 46 + Math.sin(t * 0.45 + 1) * 0.7, 40 + Math.sin(t * 0.8 + 1) * 0.8],
      [61 + Math.sin(t * 0.09 + 2) * 3, 32 + Math.sin(t * 0.17 + 3) * 8, 50, 29 + Math.sin(t * 0.16) * 3, 62 + Math.sin(t * 0.4 + 2) * 0.6, 38 + Math.sin(t * 0.75 + 2) * 0.7, 54 + Math.sin(t * 0.1) * 3, 34 + Math.sin(t * 0.2) * 2, 26, 64, 106, 20 + Math.sin(t * 0.7 + 2) * 2.5, 59 + Math.sin(t * 0.08) * 3, 34 + Math.sin(t * 0.15 + 1) * 3, 63 + Math.sin(t * 0.1 + 1) * 5, 27 + Math.sin(t * 0.21 + 2) * 6, 26, 66, 62 + Math.sin(t * 0.1) * 3, 29 + Math.sin(t * 0.15) * 3, 26, 66],
      [100 + Math.sin(t * 0.08) * 4, 25 + Math.sin(t * 0.19) * 7, 101, 37 + Math.sin(t * 0.14 + 1) * 4, 103 + Math.sin(t * 0.42) * 0.6, 31 + Math.sin(t * 0.7 + 3) * 0.7, 101 + Math.sin(t * 0.09) * 2, 27 + Math.sin(t * 0.19 + 1) * 2, 114, 64, 4, 24 + Math.sin(t * 0.65 + 3) * 2.5, 99 + Math.sin(t * 0.1) * 3, 31 + Math.sin(t * 0.16 + 3) * 3, 107 + Math.sin(t * 0.09) * 3, 21 + Math.sin(t * 0.17) * 5, 114, 66, 114, 66, 70 + Math.sin(t * 0.08) * 4, 27 + Math.sin(t * 0.16) * 3]];
    if (!S.b) { S.b = GO.map(function (q, n) { return { m: sl, ln: 0, x: q[sl * 2], y: q[sl * 2 + 1], vx: 0, vy: 0, d: 0, to: sl, rp: sl === 2 || sl === 8 && !n || sl === 9 && n < 2 || sl === 10 && n === 1 ? 1 : 0 }; }); }
    S.b.forEach(function (b, n) {
      function MO(m) { return m === 2 || m === 8 && !n || m === 9 && n < 2 || m === 10 && n === 1; }
      if (b.to !== sl) { b.to = sl; b.d = (sl === 4 || sl === 8 && n ? [0.4, 1.5, 0, 0.7] : sl === 2 || sl === 8 ? [0, 1.2, 2.2, 3] : sl === 5 ? [1.4, 0.7, 0.3, 0] : b.m === 5 ? [0, 0, 0, 0] : b.m === 4 || b.m === 8 && n ? [0.6, 0, 1.6, 3] : [3.2, 1, 5.5, 7.5])[n]; } b.d -= k.dt;
      if (b.m !== b.to && b.d <= 0 && (b.rp <= 0 || MO(b.m) && MO(b.to)) && !(b.m === 4 && (n ? n === 1 && !off(S, 'bs', 52) : red)) && !(b.m === 5 && b.x > GO[n][b.to * 2] + 3)) b.m = b.to;
      var hid = n === 2 && (b.m === 4 || b.m === 8 || b.m === 10); if (!hid) b.al = td > 0 ? 1 : 0; var X = hid && b.al ? -9 : GO[n][b.m * 2], Y = hid && b.al ? 21 : GO[n][b.m * 2 + 1], vm = [3.4, 4.2, 4.6, 5.2][n], near = Math.abs(Y - b.y) < 1.3 && Math.abs(X - b.x) < 2;
      /* racing: carried off to the right, back in from the left; a tilt with every gust */
      var R0 = [13, 6, 4, 4][n], race = b.m === 5; if (race && b.x > W + R0 + 6) { if (b.to !== 5 && GO[n][b.to * 2 + 1] >= 64) { race = false; b.m = b.to; b.x = X = GO[n][b.to * 2]; b.y = Y = GO[n][b.to * 2 + 1]; b.vx = b.vy = 0; } else { b.x = -R0 - 8; b.y = Y; } } var vx = race ? 12 + k.wf * 6 + gu(b.x) * 13 : clamp((X - b.x) * 0.7, -vm - Math.abs(X - b.x) * 0.1, vm + Math.abs(X - b.x) * 0.1); b.ln += ((race ? 0.16 * R0 + gu(b.x) * R0 * 0.42 : 0) - b.ln) * Math.min(1, k.dt * 2);
      b.vx += (vx - b.vx) * Math.min(1, k.dt * 1.5); b.vy += (clamp((Y - b.y) * 0.7, -vm, vm) - b.vy) * Math.min(1, k.dt * 1.5); b.x += b.vx * k.dt; b.y += b.vy * k.dt;
      b.rp = clamp(b.rp + k.dt * (MO(b.m) && MO(b.to) && near ? 0.7 : !MO(b.to) ? -0.9 : 0), 0, 1);
    });
    S.rb = S.rb.map(function (v, n) { return clamp(v + k.dt * (on === 5 && S.b[n].m === 5 ? 0.7 : -0.7), 0, 1); }); var gone = S.b[0].x > W + 15, rO = off(S, 'rl', 98), sO = !S.k.sl || S.k.sl.q >= 68, tO = !S.k.tp || !S.k.tp.on, fO = !S.k.mf || !S.k.mf.on, hO = off(S, 'sh0', 13) && off(S, 'sh1', 13) && off(S, 'sh2', 13) && !(S.k.ds && S.k.ds.on);
    var bow = smooth01(S.bl, 0, 1) * clamp(1 - k.nightF * 4, 0, 1);
    var e = 1 - Math.exp(-k.dt * 0.5), w = S.w; for (i = 0; i < 12; i++) { S.v[i] += ((i === on ? 1 : 0) - S.v[i]) * e; w[i] += (S.v[i] - w[i]) * e; }
    /* the light of the hour: k1 sun, k2 moon, A1 and A2 the colour of the shade */
    k.k1 = k.k2 = 0; for (i = 0; i < 12; i++) { k.k1 += w[i] * SUN5[i] * k.uW; k.k2 += w[i] * MOO5[i] * k.nW; } k.SX = 30 + 30 * k.dw; k.gold = mix('#ffd478', '#ff9440', w[5]); if (k.dw < 1) { k.A1 = mix(eve(k, w, 4, EVD5), eve(k, w, 6, EVD5), 0.5); k.A2 = mix(eve(k, w, 4, EVN5), eve(k, w, 2, EVN5), 0.4); } else k.A1 = k.A2 = C('#000000'); k.b1 = 0.84 + 0.14 * w[3]; k.b2 = 0.56 + 0.26 * w[3]; k.wl = 0; k.tc = {};
    function go(n, to, r) { S[n] += clamp(to - S[n], -r * k.dt, r * k.dt); } if (S.ct > 4) { go('fl', FL[on], 0.05); go('sn', SN5[on], 0.07); } go('lp', td ? 1 : LP[on], 0.07);
    /* far lightning: one soft swell every six to ten seconds, never quicker */
    S.ln -= k.dt; if (on === 11 && S.ln <= 0) { S.ln = 6 + Math.random() * 4; S.lt = 1; S.lq = 22 + Math.random() * 34; S.lk = 1 + Math.floor(Math.random() * 90); } S.lt = Math.max(0, S.lt - k.dt * 0.75); S.lf = Math.pow(Math.sin(S.lt * PI), 2) * w[11];
    S.rv += k.dt * (3 + w[2] * 4 + (w[4] + w[8]) * 11); S.gr += k.dt * (10 + w[4] * 34);
    var wy = w[5], pa = w[7], clr = w[0] + wy + pa, wy0 = wy, C2 = pclouds(S), cl = w[1], ra = w[2], sn = w[3], st = w[4], dk = 1 - k.dayF;
    /* colour by weather: clear has all three times of day painted, the others derive dusk and night */
    function dn(d) { return T5(k, d); }
    var pi5 = 0, PX = [0, 1, 2, 5, 3, 4, 6, 8, 9]; function P5(c0, c1, c2, c3, c4, c5, ex) { var ix = PX[pi5++]; var A = [0, c1, c2, c3, c4], o = [0, 0, 0], n, z, u; A[5] = [c5 || c0[0], c0[1], c0[2]]; ex.forEach(function (q, n) { A[6 + n] = n === 1 ? [q, c0[1], c0[2]] : q; }); for (n = 0; n < 12; n++) { if (w[n] < 0.004) continue; u = n ? (Array.isArray(A[n]) ? A[n][0] : A[n]) : c0[0]; u = k.dw >= 1 ? C(u) : T3(k, u, EVD5[n][ix], EVN5[n][ix]); for (z = 0; z < 3; z++) o[z] += u[z] * w[n]; } return o; }
    var sk = [P5(['#5aa6f0', '#4a4aa4', '#1c2668'], ['#aebfe6', '#8272b8', '#1e2a66'], ['#466ea6', '#40407e', '#122050'], ['#7c90d0', '#5c5ca8', '#18225c'], ['#6c6aa0', '#3a2c60', '#181c44'], '#2f8cf0', ['#a2adbd', '#3888f2', '#527a90', '#5c98d4', '#7c88a0', ['#544c9c', '#4a3478', '#14183e']]), P5(['#a4d4f6', '#dc6a92', '#34408c'], ['#e2d8ea', '#e49ab0', '#3c4a8c'], ['#78a4c8', '#7c5c94', '#203a70'], ['#b8b4e2', '#b078b4', '#33408a'], ['#b0a48e', '#7a4468', '#30305e'], '#80c8fc', ['#c0c8d0', '#88c8fc', '#7499a6', '#a8d4ee', '#a8a8b4', ['#8c68ac', '#a4507c', '#282a5c']]), P5(['#ffeccc', '#ffc27a', '#6a62a4'], ['#ffe6bc', '#ffd09a', '#8a86b8'], ['#e2ecd4', '#e89a80', '#4a709a'], ['#fbd6d2', '#ffb49c', '#7068ac'], ['#ffd46c', '#ff9c50', '#94685c'], '#e0f6ff', ['#f4e8c4', '#eef8ff', '#a8c4bc', '#f8fce4', '#d4bca4', ['#ffa888', '#ff9058', '#6c4c80']])];
    if (k.fl > 0) sk = sk.map(function (q) { return mix(q, '#d0c4ec', k.fl * 0.16); });
    k.hz = sk[2].map(Math.round); k.top = sk[0]; for (y = 0; y < 52; y++) row(y, g3(sk, Math.min(1, y / 46)));
    if (clr > 0.03) { wStars(k, 0, 30, 40, 41, clr); k.fair = clr * (1 - S.hs); if (k.dw >= 1) sun(k, 60, 28, 4, '#fff0b0'); k.fair = clr; }
    /* the low sun beside the tower, sinking behind the far range; the moon comes up over the right hill */
    v = (clr * (1 - S.hs) * k.dw + (clr * (1 - S.hs * w[0]) + w[9] * 0.9) * (1 - k.dw)); if (v > 0.03 && k.nW < 1 && k.dw < 1) { var ue = 1 - k.dw, sy = Math.round(28 + 3 * ue + cr * 2.5 + k.nW * 14), sX = Math.round(k.SX), sg = mix('#ffe08c', '#ff8434', wy0 * ue); halo(sX, sy, 46, sg, 0.42 * v * (1 - k.nW) * ue); halo(sX, sy, 18, sg, (0.42 + 0.13 * ue) * v * (1 - k.nW)); disc(sX, sy, ue > 0.5 ? 5 : 4, '#fff4c4', v); }
    v = (clr + w[9] * 0.35) * k.nW; if (v > 0.03) { var my = Math.round(14 + 24 * (1 - k.nW)); halo(100, my, 17, '#7088cc', 0.4 * v); disc(100, my, 4, '#f6f0dc', v); rect(98, my - 1, 2, 2, '#d4d0cc', v); px(102, my + 2, '#d4d0cc', v); }
    /* cloudy evening: one slit of light left open along the hills */
    if (w[6] * k.uW > 0.03) for (y = 24; y < 42; y++) for (x = 0; x < W; x++) px(x, y, '#ffcc80', w[6] * k.uW * 0.9 * Math.exp(-Math.pow((y - 32 - N1(x * 0.03) * 2) / 2.6, 2)) * clamp(1.15 - Math.abs(x - 44) / 90, 0, 1));
    if (clouds && clr > 0.03) [0, 1].forEach(function (n) { blit(cirrus('bv', 21, 190, 24, 0.5, 1.6), (S.cx + 160) % 190 - n * 190, 3, ramp(['#b8d4f6', '#ffffff', '#ffffff', '#ffffff', '#ffffff'].map(function (q, i) { var c5 = k.nW > 0 ? mix(T5(k, q), ['#2c4078', '#3c5490', '#5c74b0', '#8098cc', '#a8bce4'][i], k.nW) : T5(k, q); return k.uW > 0 ? mix(c5, mix(['#b06a5c', '#e09058', '#ffb860', '#ffd888', '#fff0b8'][i], ['#6c3c60', '#c0483c', '#ff6c2c', '#ffa038', '#ffe070'][i], wy), k.uW) : c5; })), 0.8 * clr); });
    /* mist picture: a veiled light low in the notch of the valley */
    if (cl > 0.03) { var gq = T3(k, '#ffe2a0', '#ffb070', '#8c9cf0'); var fx = Math.round(63 - 33 * (1 - k.dw)), fy = Math.round(29 + 3 * (1 - k.dw) + 12 * k.nW), clN = cl; cl *= 1 - k.nW; halo(fx, fy, 44, gq, 0.5 * cl * (1 - S.hs * 0.7)); halo(fx, fy, 18, gq, 0.6 * cl * (1 - S.hs)); disc(fx, fy, 5, T3(k, '#fffbe8', '#ffe8b8', '#d8daf2'), 0.6 * cl * (1 - S.hs) * (1 - k.uW)); cl = clN; if (k.nW > 0.02) { fy = Math.round(16 + 22 * (1 - k.nW)); halo(100, fy, 44, '#8c9cf0', 0.5 * cl * k.nW); halo(100, fy, 18, '#8c9cf0', 0.6 * cl * k.nW); disc(100, fy, 5, '#d8daf2', 0.6 * cl * k.nW); } }
    /* a few long brushed streaks, never a ceiling */
    function streak(x0, y0, len, q, a) { for (var i = 0; i < len; i++) { var f = i / len, th = 0.6 + Math.pow(Math.sin(f * PI), 1.5) * (1.4 + N1(i * 0.02 + y0) * 1.8), yy = y0 + N1(i * 0.008 + y0 * 3) * 4 - f * 2, X = Math.round(x0 + i); for (var y = Math.floor(yy - th); y <= yy + th; y++) px(X, y, q, a * Math.min(1, f * 5, (1 - f) * 3) * clamp(1 - Math.abs(y - yy) / th, 0, 1)); } }
    if (clouds && cl > 0.03) { q = T5(k, '#fff6e6'); streak(-20 + (k.dr * 0.5) % 60, 20, 92, q, 0.75 * cl); streak(58 + Math.sin(t * 0.03) * 12, 11, 74, q, 0.55 * cl); }
    if (clouds && sn > 0.03) { q = T5(k, '#e8dcf4'); streak(-10 + Math.sin(t * 0.03) * 14, 22, 84, q, 0.6 * sn); streak(64 + Math.sin(t * 0.04 + 2) * 10, 14, 70, q, 0.5 * sn); }
    /* rain: one dark brushed mass leaning in from the right, clear light left under it */
    if (clouds && ra > 0.03) { var rc = T5(k, '#3e5c90'), rc2 = T5(k, '#5a7cac'); rc = C(rc); rc2 = C(rc2); for (x = 0; x < W; x++) { var ed = 5 + 17 * smooth01(x, 10, 105) + (N1(x * 0.022 - k.dr * 0.012) - 0.5) * 9 + (N1(x * 0.09 - k.dr * 0.03 + 9) - 0.5) * 3; for (y = 0; y < ed + 5; y++) { v = clamp((ed + 5 - y) / 9, 0, 1) * 0.92 * ra; i = (y * W + x) * 3; h = clamp((ed - y) / 14, 0, 1); for (j = 0; j < 3; j++) fb[i + j] += (((rc2[j] + (rc[j] - rc2[j]) * h + 0.5) | 0) - fb[i + j]) * v; } for (y = Math.round(ed); y < 44; y++) { var vg = clamp((N1((x + y * 0.35) * 0.028 - k.dr * 0.01 + 5) - 0.5) * 3, 0, 1); if (vg > 0.03) { v = vg * 0.42 * ra * (1 - (y - ed) / 40); i = (y * W + x) * 3; fb[i] += (rc2[0] - fb[i]) * v; fb[i + 1] += (rc2[1] - fb[i + 1]) * v; fb[i + 2] += (rc2[2] - fb[i + 2]) * v; } } } }
    /* the bow stands in the thinning rain with the sun behind us, so the sun's own disc stays out of the picture until it has gone */
    if (bow > 0.02) { var RQ = ['#ff6464', '#ffac48', '#fff080', '#68e8a0', '#58b4ff', '#b088f4'].map(C); for (x = 4; x < 97; x++) for (y = 18; y < 50; y++) { var rd = Math.sqrt((x - 50) * (x - 50) + (y - 64) * (y - 64)); if (rd < 46.4 && rd >= 38) px(x, y, RQ[Math.min(5, (46.4 - rd) / 8.4 * 6 | 0)], 0.7 * bow * Math.min(1, (46.4 - rd) * 1.2, (rd - 37.4) * 1.2)); else if (rd < 38) px(x, y, '#ffffff', 0.1 * bow); } }
    if (st > 0.005 && clouds) shelf(k, st);
    if (clouds && w[11] > 0.03) farstorm(k, S, w[11]);
    if (clouds && w[9] > 0.03) { var ha = T3(k, '#4470b0', '#191d34', '#070a18'), hb = T3(k, '#84b0dc', '#94684c', '#1c2c4c'); for (x = 0; x < W; x++) { var he = -8 + 34 * smooth01(x, 30, 100) + (N1(x * 0.03 - k.dr * 0.008) - 0.5) * 7; for (y = 0; y < he + 3; y++) px(x, y, mix(hb, ha, clamp((he - y) / 12, 0, 1)), 0.95 * w[9] * clamp((he + 3 - y) / 4, 0, 1)); } }
    if (clouds && w[10] > 0.03) { q = T5(k, '#6c7890'); streak(-30 + (k.dr * 0.3) % 30, 9, 120, q, 0.75 * w[10]); streak(40, 17, 96, q, 0.6 * w[10]); }
    if (clouds && w[8] > 0.03) for (x = 0; x < W; x++) { v = smooth01(N1(x * 0.018 - k.dr * 0.006 + 2), 0.4, 0.8) * 0.4 * w[8]; if (v > 0.02) for (y = 0; y < 46; y++) px(x, y, T5(k, '#44687c'), v); }
    if (clouds && pa > 0.03) C2.forEach(function (q) { ecloud(k, q, pa); });
    /* two far ranges, then the floor */
    var cap = P5(['#ffd8b0', '#ffa07a', '#7a86cc'], '#ffe8cc', '#d8a49a', '#ffffff', '#ffc070', 0, ['#e8c8a4', '#ffe0b8', '#bcb0a8', '#f8ece0', '#e4dce0', '#e89898']), L = [[P5(['#b4b8e4', '#cc7a9c', '#4a5096'], '#c8c4e4', '#8cb0c4', '#c2c4ea', '#75719c', 0, ['#a4b4c8', '#b4bcec', '#8caab0', '#a4c4e4', '#a4a4b4', ['#80609c', '#7c4478', '#2c2c60']]), 39, 8, 0.05, 60], [P5(['#9a94d0', '#a45a94', '#3a4488'], '#a69cd0', '#5a88a8', '#a4aee0', '#5e5a88', 0, ['#7c98ac', '#9a98d8', '#64888e', '#74a0cc', '#84849c', ['#54487e', '#5c3464', '#1c1e4c']]), 44, 13, 0.035, 20]];
    function fog(y0, amp, a, sp, sd, qa, qb) { y0 += (1 - cl) * (y0 > 45 ? 17 : 14); a *= smooth01(cl, 0.02, 0.4) / Math.max(cl, 0.02); var fp = []; for (var z = 0; z < 31; z++) fp.push(mix(qa, qb, z / 30)); for (var x = 0; x < W; x++) { var tp = y0 + (N1(x * 0.014 - k.dr * sp + sd) - 0.5) * amp + Math.sin(x * 0.05 + t * 0.12 + sd) * amp * 0.12, sf = 2 + 4 * N1(x * 0.02 + sd * 2 + t * 0.01); for (var y = Math.max(0, Math.floor(tp)); y < H; y++) { var d = y - tp; px(x, y, fp[d < 0 ? 0 : d > 15 ? 30 : d * 2 | 0], a * clamp(d / sf, 0, 1)); } } }
    var m1 = T3(k, '#fff4e2', '#f8dcb4', '#8ca4d4'), m2 = T3(k, '#b4bfe8', '#a0909c', '#30447c'), F = [m1, mix(m1, m2, 0.6)];
    if (w[0] > 0.03) [[22, 3, 3, 0.0, 0.3], [94, 2, 5, 0.4, 0.4]].forEach(function (q) { var p = (t * 0.018 + q[3]) % 1; envl(k, q[0] + p * 8, 46 - Math.sin(p * PI) * 26 + (1 - w[0] * k.dw) * 34, q[1], q[2], 0.3 * dk, 1, q[4]); });
    for (i = 0; i < 2; i++) { for (x = 0; x < W; x++) { v = Math.abs(x - 62) / 64; h = Math.round(L[i][1] - L[i][2] * Math.pow(v, 0.8) - Math.floor(N1(x * L[i][3] * 2 + L[i][4]) * 4) * 1.5); vl(x, h, 60 - h, L[i][0]); vl(x, h, 1 + Math.round(S.sn * (1 + i)), mix(L[i][0], cap, Math.max(i ? 0.7 : 0.4, S.sn * 0.9))); } if (cl > 0.03) fog(35 + i * 4, 5, 0.92 * cl, 0.004 + i * 0.004, i * 7 + 2, F[0], F[1]); }
    var g5 = function (n) { var nb = 0.12 + 0.88 * smooth01(1.05 - Math.abs(((t / 3.4 - n + 40) % 4) - 1.2), 0, 0.6); var rg = S.rg || (S.rg = [1, 1, 1, 1]), r1 = !n || S.b[n].rp > 0 ? 1 : cl > 0.5 ? 1 : 0.1; rg[n] += (r1 - rg[n]) * Math.min(1, k.dt * 1.2); nb *= rg[n]; return Math.min(1, k.nW * nb + k.uW * (0.12 + 0.3 * clamp(Math.sin(t * 0.6 + n * 1.7), 0, 1)) + k.dw * (all * 0.9 + clamp(Math.sin(t * 0.55 + n * 2.1) * 1.6 - 0.3, 0, 1) * dk * (0.6 + 0.4 * S.li) * clr + 0.34 * k.nightF * clr + wy * dk * (0.4 + 0.12 * Math.sin(t * 0.9 + n * 2)) + 0.72 * k.nightF * cl + cl * 0.35 * clamp(Math.sin(t * 0.5 + n * 2), 0, 1) + w[6] * 0.6 * k.nightF + w[11] * (n ? 0 : 0.72 + 0.2 * Math.sin(t * 1.1)) + ra * (0.42 + 0.12 * Math.sin(t * 0.9 + n * 1.7) + 0.4 * k.nightF) + sn * (0.72 + 0.22 * Math.sin(t * 0.7 + n * 2.1)))); };
    function ball(n, ci, r, far) { var b = S.b[n], ra5 = S.rb[n];
      if (ra5 > 0) { var c1 = T5(k, ['#ffd23c', '#ff4c70', '#38c8c0', '#ff9030'][n]), Lr = (r > 8 ? 22 : r > 5 ? 14 : 9) * ra5, y0 = b.y + Math.round(r * 1.45) + (r > 8 ? 5 : 2); for (var i = 1; i < Lr; i++) { var f = i / Lr, yy = y0 - f * 2 + Math.sin(i * 0.5 - t * 7) * f * (r > 8 ? 2.4 : 1.5); vl(b.x - i - (r > 8 ? 2 : 1), Math.round(yy), r > 5 && f < 0.75 ? 2 : 1, c1, 1 - f * 0.25); } }
      envl(k, b.x, b.y, r, ci, g5(n), 1, far, b.ln, pa > 0.05 ? pa * pshade(C2, b.x, 48) : 0); return [Math.round(b.x), b.y, r]; }
    /* mooring ropes run out from the basket to a peg on either side */
    function moor(n, r, pg) { var b = S.b[n]; if (b.rp <= 0) return; var q = T5(k, '#fff2d0'), pq = T5(k, '#8a4c50'), bx = Math.round(b.x), by = Math.round(b.y) + Math.round(r * 1.45) + Math.max(1, Math.round(r * 0.3)), bw = Math.max(1, Math.round(r * 0.2)); pg.forEach(function (g, i) { var sx = bx + (i ? bw : -bw), f = b.rp; line(sx, by, Math.round(lerp(sx, g[0], f)), Math.round(lerp(by, g[1], f)), q, 0.95); if (f >= 1) rect(g[0] - (r > 8 ? 1 : 0), g[1] - 1, r > 8 ? 2 : 1, 2, pq); }); }
    /* floor and river: a brook, a broad shining river, ice, a flood */
    var ng = P5(['#e09a84', '#94507c', '#34447e'], '#b89ac4', '#b87078', ['#e9effe', '#f0b8c4', '#8496dc'], '#806080', 0, ['#c49c84', '#e8a084', '#9c7470', '#d49c98', '#a48c88', ['#64508a', '#5c3464', '#20224e']]), ng2 = P5(['#7cc07c', '#b06478', '#3a6488'], '#8cb8a8', '#48a480', ['#dfe8fb', '#dca4c0', '#6c80cc'], '#4e7c6c', '#78d070', ['#d8c070', '#88d070', '#5c9c80', '#70c890', '#98887c', ['#4c6088', '#5c3c68', '#1c2c54']]), rv = P5(['#8edcf4', '#ffd090', '#8296e0'], '#c0d8f0', ['#92dcf0', '#ffb48c', '#5a86d0'], '#a8c8f2', ['#8c9cc4', '#b0788c', '#46568e'], 0, ['#a8c8d0', '#80d8f8', '#8cc4cc', '#8cd0f0', '#8ca4b4', '#c88cb0']), wh = T3(k, '#ffffff', '#e4ecf4', '#a4b8e4');
    for (y = 49; y < H; y++) { row(y, y < 53 ? mix(ng2, k.hz, (53 - y) * 0.1) : ng2); }
    function RX(y) { return 65 - Math.pow(Math.max(0, y - 49), 1.35) * 0.55 + Math.sin(y * 0.5) * 1.5; } function RW(y) { return (1 + (y - 49) * 0.5) * (1 + S.fl * 1.5) + S.fl * 3; }
    for (y = 49; y < H; y++) { var w0 = RW(y), rx = RX(y); hl(Math.round(rx - w0 - 1), y, Math.round(w0 * 2 + 2), mix(ng2, rv, 0.45)); hl(Math.round(rx - w0), y, Math.round(w0 * 2), rv);
      var ic = smooth01(sn, 0.3, 0.8); if (ic < 1) for (i = 0; i < 2 + Math.ceil(st * 2); i++) { var rp = (S.rv * (0.6 + i * 0.13) * 0.16 + hsh(y * 3 + i * 9)) % 1; hl(Math.round(rx - w0 + rp * w0 * 1.6), y, 2 + Math.round(st * 2), wh, (0.35 + 0.4 * ra + 0.3 * st) * Math.sin(rp * PI) * (1 - ic) * (i > 1 ? clamp(st * 2 - i + 2, 0, 1) : 1)); } if (ic > 0 && y % 4 === 1) hl(Math.round(rx - w0 * 0.5), y, Math.round(w0 * 0.8), wh, 0.6 * sn * ic); }
    if (cl > 0.03) fog(43, 5, 0.9 * cl, 0.012, 21, F[0], F[1]);
    ball(2, 2, 4, 0.2); moor(2, 4, [[57, 51], [67, 51]]); ball(3, 4, 4, 0.12); moor(3, 4, [[98, SH(98) + 1], [109, SH(109) + 1]]); ball(1, 1, 6, 0.08);
    /* near slopes, village, trees */
    function SH(x) { var v = Math.abs(x - 64) / 64; return v < 0.34 ? 99 : Math.round(62 - 26 * Math.pow((v - 0.34) / 0.66, 0.75) - Math.floor(N1(x * 0.07 + 200) * 3) * 1.4); }
    var ln = mix(ng, cap, 0.35), sh = mix(ng, T5(k, '#8c98d8'), 0.4);
    if (k.dw > 0) for (x = 0; x < W; x++) { h = SH(x); if (h > 63) continue; vl(x, h, H - h, ng); vl(x, h, 2, cap); if (S.sn < 0.7) for (y = h + 5; y < H; y += 6) px(x, y + Math.round(N1(x * 0.1) * 2), ln, 1 - S.sn); if (S.sn > 0.05) for (y = h + 7; y < H; y++) px(x, y, sh, S.sn * clamp((y - h - 7) / 14, 0, 0.8)); }
    if (k.dw < 1) { var LQ = [eve(k, w, 6, EVD5), eve(k, w, 7, EVD5), eve(k, w, 6, EVN5), eve(k, w, 7, EVN5), eve(k, w, 5, EVD5), eve(k, w, 5, EVN5)], sun5 = mix('#fff0b0', k.gold, 0.4);
      var SB = S.SB, fr = S.SB ? S.sf = (S.sf + 1) & 3 : -1, da = 1 - k.dw, j5; if (!SB) { SB = S.SB = new Float32Array(W * H * 3); S.sf = 0; } if (S.sd >= 1) fr = -1;
      for (x = 0; x < W; x++) { h = SH(x); if (h > 63) continue; if (fr >= 0 && (x & 3) !== fr) { for (y = h; y < H; y++) { j5 = (y * W + x) * 3; fb[j5] += (SB[j5] - fb[j5]) * da; fb[j5 + 1] += (SB[j5 + 1] - fb[j5 + 1]) * da; fb[j5 + 2] += (SB[j5 + 2] - fb[j5 + 2]) * da; } continue; } var ds5 = 67 - cr * 15 + (N1(x * 0.09) - 0.5) * 5; for (y = h; y < H; y++) { var ld = x > 64 ? smooth01(ds5 - y, -2, 4) : 0, tr = (y - h - 5 - Math.round(N1(x * 0.1) * 2)) % 6, q5 = mix(LQ[0], LQ[1], ld); if (tr === 0 && y > h + 3) q5 = mix(q5, ld > 0.3 ? sun5 : LQ[4], ld > 0.3 ? 0.42 * ld : 0.12); else if (tr === 1 && y > h + 3 && ld > 0.3) q5 = mix(q5, LQ[0], 0.2 * ld);
        if (k.nW > 0) { var n5 = LQ[x < 64 ? 2 : 3]; if (tr === 0 && y > h + 3) n5 = mix(n5, LQ[5], x < 64 ? 0.24 : 0.1); if (x < 64) n5 = mix(n5, LQ[3], clamp((y - h - 4) / 40, 0, 0.6)); q5 = mix(q5, n5, k.nW); } if (y < h + 2) q5 = mix(q5, k.nW > 0 ? mix(LQ[4], LQ[5], k.nW) : LQ[4], y === h ? 0.95 : x > 64 ? 0.55 : 0.2); j5 = (y * W + x) * 3; SB[j5] = q5[0]; SB[j5 + 1] = q5[1]; SB[j5 + 2] = q5[2]; px(x, y, q5, da); } } }
    S.sd = k.dw;
    if (wy > 0.02) { var gl = T5(k, '#fff6b8'), sd = T5(k, '#4a5cb0'); for (x = 0; x < W; x++) { h = Math.min(50, SH(x)); for (y = h; y < H; y++) { var ds = smooth01(N1((x + y * 0.8 - S.cx * 2.2) * 0.012), 0.5, 0.62) * 0.34 * wy; if (ds > 0.02) px(x, y, sd, ds * (0.35 + 0.65 * k.dw)); v = gu(x + (y - 50) * 0.7); if (v > 0.06) { v *= 0.35 + 0.65 * smooth01(N1((x + y * 0.6) * 0.09 - S.gt * 1.5), 0.35, 0.6); px(x, y, gl, Math.min(0.6, v * 0.62) * (0.4 + 0.6 * k.dw)); } } } }
    if (pa > 0.03) { var ps = T5(k, '#3c50a0'), pl = T5(k, '#fff2a0'); var pt = []; for (i = -4; i < 146; i++) pt.push(pshade(C2, i, 50)); for (x = 0; x < W; x++) for (y = Math.min(49, SH(x)); y < H; y++) { v = pt[clamp(Math.round(x + (y - 50) * 0.8) + 4, 0, 149)]; px(x, y, v > 0.5 ? ps : pl, (v > 0.5 ? (v - 0.5) * 0.8 : (0.5 - v) * 0.42) * pa * (1 - 0.8 * k.uW - 0.4 * k.nW)); } }
    var pl5 = plan(k, S, td > 0); if (pl5.o) pathman(k, pl5);
    lit5(k, 14, 0.42, function () { poplars(k, SH, S, st, sn, gu, wy); mill(k, SH, S); hamlet(k, SH, S, sn, st, ra); });
    /* lit windows stand in the wet river as broken streaks */
    v = (1 - k.dw) * S.lp * (0.75 * (ra + w[8]) + 0.5 * st + 0.35 * clr + 0.5 * (w[6] + w[9] + w[10] + w[11])); if (v > 0.03) for (i = 0; i < 3; i++) for (y = 52 + i * 2; y < 63; y++) if ((y + Math.floor(t * 2.2 + i)) % 3) px(Math.round(RX(y) - RW(y) + 1 + i * RW(y) * 0.45 + Math.sin(y * 1.1 + t * 2) * 0.7), y, '#ffc868', v * (1 - (y - 50) / 26));
    moor(1, 6, [[38, 58], [53, 57]]); if (pl5.n) pathlamps(k, S, pl5, RX, RW);
    if (S.lv[8] > 0) gush(k, SH, S.lv[8]); if (S.hp > 0) hailpile(k, SH, S.hp, wh, S.hc); if (S.gd[10] > 0 || S.lv[10] > 0) slush(k, SH, S.gd[10], S.lv[10], wh);
    var A1 = [S.b[1].x], A0, vv, nq5 = function (n) { return !S.k[n] || !S.k[n].p; }, sf = (!S.k.sg0 || !S.k.sg0.on) && (!S.k.sg1 || !S.k.sg1.on);
    if (act(2, 0, 1) || !off(S, 'fr', 78)) lit5(k, 40, 0.12, function () { fair(k, S, act(2, 0, 1)); }); A0 = ball(0, 0, 13, 0); moor(0, 13, [[79, 61], [89, 61]]);
    lit5(k, 40, 0.12, function () {
      folk(k, S, act(2, 0, 1)); crowd(k, S, act(5));
      harvest(k, S, SH, act(6), act(6, 0, 1) || act(4, 1, 1), off(S, 'cba', 40)); picnic(k, S, act(7), off(S, 'pa', 44) && off(S, 'pb', 36)); tarp(k, S, act(8), wh, gone && rO && sO, act(8, 0, 1)); flock(k, S, act(9, 0, 2), fO, td); stuck(k, S, act(10, 0, 1), gone && (rO || S.g.rl.e > 84) && tO); watchers(k, S, act(11, 0, 1), td);
      /* the evening and the night have their own people */
      dusky(k, S, act(7, 1, 1), act(7, 2, 2));
      camp(k, S, 'ca', act(3, 1, 1), 110, ['#1ca89c', '#b02c80', '#6c3c34', 'm'], ['#2c50b8', '#34406c', '#ffc83c', 'c'], sf);
      camp(k, S, 'cb', act(6, 1, 1), 112, ['#e8e0d0', '#5c6488', '#e8c060', 'm'], ['#6ca088', '#8c5078', '#d85c4c', 'd'], off(S, 'hm', 78) && off(S, 'hd', 61));
      camp(k, S, 'cc', act(0, 2, 2) || act(11, 2, 2), 110, ['#d8683c', '#3c4468', '#5c4038', 's'], ['#4c88b8', '#6c4068', '#c8a060', 'd']);
      call(k, S, 'vr', act(2, 2, 2), 106, 62, ['#3c7c8c', '#4c4068', '#7c4c3c', 'd'], { l: 1, u: '#a868c8' }); call(k, S, 'vm', act(8, 1, 1), 100, 62, ['#b04c6c', '#5c3458', '#4c3440', 'd'], { l: 1, u: '#f0c050', d: 9 }); call(k, S, 'vw', act(8, 2, 2), 99, 62, ['#5c6c94', '#34405c', '#e0b048', 's'], { l: 1, d: 10 });
      vv = call(k, S, 'vs', act(9, 1, 1), 112, 62, ['#4c7c74', '#5c4450', '#a8744c', 'm'], { l: S.hl < 1, c: 1 }, true); if (vv.p === 2 && vv.c > 3 && S.k.wg.q === 0) S.hl = 1; if (S.k.wg.q >= 64) S.hl = 0; if (S.hl && S.k.wg.q >= 0) lamp5(k, 102 + S.k.wg.q, 55);
      call(k, S, 'vh', act(10, 1, 1), 116, 62, ['#c8904c', '#44506c', '#8c3c3c', 'm'], { l: 1 }, true); deer(k, S, act(10, 2, 2)); ducks(k, S, act(8, 1, 2), td); 
      fox(k, S, 'xa', act(6, 2, 2) || act(3, 2, 2), 100, 62); fox(k, S, 'xb', act(4, 2, 2), 115, 62, true);
    });
    if (S.lv[9] > 0 || S.hb && S.hb.length) hail(k, S, SH, S.lv[9], wh); if (S.lv[8] > 0 && clouds) pour(k, S.lv[8]);
    /* the front of the mist closes over the slopes and the lower half of the balloons */
    owl(k, S, act(1, 2, 2) || act(5, 2, 2)); i = act(1, 0, 1) || act(0, 1, 1); if (i || S.k.mf && S.k.mf.on) lit5(k, 26, 0.3, function () { mistflock(k, S, SH, i, hO, td === 1); });
    if (cl > 0.03) { fog(47, 9, 0.96 * cl, 0.03, 40, m1, mix(m1, m2, 0.8)); fog(54, 9, 0.75 * cl, 0.055, 71, mix(m1, '#ffffff', 0.2 * k.dayF), m2); fog(60, 7, 0.7 * cl, 0.09, 13, mix(m1, m2, 0.3), m2); }
    if (bow > 0.02) for (x = 0; x < W; x++) { h = Math.min(50, SH(x)); v = clamp(1 - Math.abs(N1(x * 0.012 - k.dr * 0.006) - 0.5) * 2.4, 0, 1) * 0.3 * bow; for (y = h; y < H; y++) px(x, y, T5(k, '#fff0a0'), v * (1 - cl)); }
    i = act(3) || act(4, 0, 2) || act(5, 1, 2) || w[3] > 0.02 || st > 0.02 || !sf || !rO || !off(S, 'bs', 52); if (i) lit5(k, 24, 0.2, function () { sledges(k, S, SH, act(3), A0, A1, off(S, 'caa', 38) && off(S, 'cab', 24)); packed(k, S, st, RX, RW, wh, act(4, 0, 2) || act(5, 1, 2), gone && sO && tO); });
    call(k, S, 'vg', act(5, 1, 1), 67, 62, ['#4c84e0', '#2c3460', '#e04838', 'm'], { v: 12, d: 10, h: 1, g: 1 }, true);
    if (S.lf > 0.02 && clouds) { var si = T5(k, '#2c2458'); for (x = 0; x < W; x++) for (y = Math.min(50, SH(x)); y < H; y++) px(x, y, si, 0.34 * S.lf); for (i = 38; i < 50; i++) for (x = 0; x < W; x++) if (SH(x) > i) px(x, i, '#e0c8ff', 0.2 * S.lf * (1 - Math.abs(x - S.lq) / 130)); }
    if (clouds && w[6] > 0.02) {
      /* low stratus: one flat-bottomed deck, darkest along its underside, with a bright gap between it and the hills; the balloon goes up behind the edge and a few wisps hang across it */
      var c6 = T5(k, '#c4ccd8'), c7 = T5(k, '#8492ac'), c8 = T5(k, '#dce2ea'), a6 = smooth01(w[6], 0.02, 0.5), DE = function (x) { return 17.5 - (1 - w[6]) * 16 + (N1(x * 0.016 - k.dr * 0.01) - 0.5) * 4 + (N1(x * 0.07 - k.dr * 0.02 + 5) - 0.5) * 1.2; };
      for (x = 0; x < W; x++) { var ce = DE(x); for (y = 0; y < ce + 1; y++) { v = clamp(0.1 + smooth01(y, ce - 13, ce - 1) * 0.9 + (N1(x * 0.014 + y * 0.09 - k.dr * 0.012 + 7) - 0.5) * 0.55, 0, 1); px(x, y, mix(c6, c7, v), a6 * clamp(ce + 1 - y, 0, 1)); } }
      var bx6 = S.b[0].x, in6 = clamp((DE(bx6) + 2 - (S.b[0].y - 13)) / 3, 0, 1) * clamp((S.b[0].y + 22 - DE(bx6)) / 3, 0, 1);
      [[(k.dr * 0.5 + 10) % 190 - 40, 1, 22, 0.8], [(k.dr * 0.4 + 120) % 190 - 40, 2, 28, 0.7], [bx6 - 17, 1, 25, in6], [bx6 - 5, 3, 20, in6 * 0.8]].forEach(function (q) { for (i = 0; i < q[2]; i++) { v = Math.sin((i + 0.5) / q[2] * PI); x = Math.round(q[0]) + i; y = Math.round(DE(q[0] + q[2] / 2)) + q[1]; px(x, y, c8, a6 * q[3] * Math.min(1, v * 1.5) * 0.9); if (v > 0.6) px(x, y - 1, c8, a6 * q[3] * 0.45); } });
    }
    if (clr > 0.03) { k.haze *= clr; k.haze *= k.dw; haze(k, 46, 8, 0.7); }
    if (clouds) { var kr = k.rn, ks = k.sn; k.rn = S.dr * (1 - S.lv[3]) * (0.32 + 0.12 * st); k.sn = S.lv[3] * 0.5; k.pc = [T3(k, '#f4f8ff', '#d0dce8', '#a8bce4'), T3(k, '#c2d2f0', '#8ca4b8', '#5c74a8'), T3(k, '#ffffff', '#f4f8ff', '#dfe6ff')]; precip(k, 48, 63, function (x, y) { return Math.abs(x - RX(y)) < RW(y) - 2; }); k.rn = kr; k.sn = ks; }
  } });
/* the shelf: one long arched wall sweeping in from the left, banded like brushed slate, gold light under its lip */
function shelf(k, st) {
  var x, y, B = ['#f0c89c', '#6a6498', '#9a96c0', '#66608f', '#7e7aa8', '#605c8e', '#58568a'], D = [0, 2, 5.5, 9, 14, 19, 34], N = B.map(function (q, i) { return T5(k, q); });
  if (k.fl > 0) N = N.map(function (q, i) { return i > 1 ? mix(q, '#cfc4f4', k.fl * 0.2) : q; });
  for (x = 0; x < W; x++) { var X = x + (1 - st) * 160, ed = 35 - 25 * Math.pow(X / 116, 1.7) + (N1(x * 0.018 - k.dr * 0.006) - 0.5) * 4 + (N1(x * 0.08 - k.dr * 0.02) - 0.5) * 1.6;
    for (y = 0; y < ed && y < 50; y++) { var d = (ed - y) * (1 + 0.5 * (X / 116)) + (N1(x * 0.03 + y * 0.015 - k.dr * 0.014 + 3) - 0.5) * 3, i = 0; if (d < 0) d = 0; while (i < 5 && d > D[i + 1]) i++; px(x, y, mix(N[i], N[i + 1], smooth01(d, D[i], D[i + 1])), Math.min(1, (ed - y) * 0.7)); }
    var a = clamp(1 - X / 46, 0, 1) * st; if (a > 0.02) for (y = Math.max(0, Math.floor(ed)); y < 50; y++) px(x, y, N[1], a * (0.6 + 0.4 * N1((x + y * 0.5) * 0.16 - k.dr * 0.05))); }
  if (k.fl > 0.02) halo(Math.round(20 + k.gx * 0.4), 12, 26, '#d8c8ff', k.fl * 0.55);
}
/* poplars on the right slope: upright, snow-dusted, or streaming */
function poplars(k, SH, S, st, sn, gu, wy) {
  var g = T5(k, '#4c9c70'), g2 = T5(k, '#8ccc78'), W0 = T5(k, '#ffffff'); if (st > 0) { g = mix(g, T5(k, '#3c6c68'), st); }
  [[93, 8], [99, 11], [106, 12]].forEach(function (q, n) { var b = SH(q[0]) + 2, h = q[1], j, ln = (0.4 + k.wf * 2) * Math.sin(k.sw * 0.9 + n * 0.8) + st * (4.5 + 2.4 * Math.sin(k.sw * 1.3 - n * 0.9)) + wy * 1.5 + gu(q[0]) * 6.5; for (j = 0; j < h; j++) { var f = j / h, hw = j < 2 ? 0 : Math.round(1.9 * Math.sin(Math.min(1, (f + 0.12)) * PI * 0.94)), X = Math.round(q[0] + ln * f * f), Y = Math.round(b - j + st * f * f * 1.2); hl(X - hw, Y, hw * 2 + 1, g); if (hw) px(X - hw, Y, mix(g2, W0, sn)); if (sn > 0.1 && j > 2 && j % 3 !== 0) hl(X - hw, Y, hw + 1, W0, sn); } });
}
/* the mill on the right crest stands in every picture; only its sails change their pace */
function mill(k, SH, S) {
  var X = 119, b = SH(X) + 3, wl = T5(k, '#fff0dc'), ws = T5(k, '#d4b4c4'), rf = mix(T5(k, '#5c6cc0'), T5(k, '#ffffff'), S.sn * 0.9), sl = T5(k, '#fffaf0'), sp = T5(k, '#a05c50'), i, j, wa = clamp(S.lp * 5 - 2, 0, 1), hy = b - 12;
  for (i = 0; i < 11; i++) { var hw = 2 + (i > 3 ? 1 : 0) + (i > 8 ? 1 : 0); hl(X - hw, b - 10 + i, hw * 2 + 1, wl); hl(X + 1, b - 10 + i, hw, ws); } hl(X - 2, b - 11, 5, rf); hl(X - 2, b - 12, 5, rf); hl(X - 1, b - 13, 3, rf);
  rect(X - 1, b - 5, 2, 2, mix(T5(k, '#8a90c0'), '#ffe080', wa)); if (wa > 0.05) glo(k, X, b - 4, 7, '#ffb040', 0.5 * wa * (1 - 0.6 * k.dayF)); if (k.dw < 1 && wa > 0) glo(k, X - 3, b + 3, 13, '#ffa040', 0.5 * wa * (1 - k.dw));
  for (i = 0; i < 4; i++) { var a = S.ms + i * PI / 2, c = Math.cos(a), s = Math.sin(a); for (j = 2; j < 9; j += 0.5) { px(Math.round(X + c * j - s * 1), Math.round(hy + s * j + c * 1), sl, j > 2.5 ? 0.95 : 0); px(Math.round(X + c * j), Math.round(hy + s * j), sp); } } rect(X, hy, 1, 1, '#ffe0a0');
}
/* race day: three people cheering on the slope, petals torn loose by each gust */
function crowd(k, S, want) {
  var t = k.t, i, h = function (n, r) { return Math.max(0, Math.sin(t * r + n * 2.2)); }, a = wlk(k, S, 'c0', want, 87, 62, 1, 0, 48, 11, 3, 0.4), b = wlk(k, S, 'c1', want, 101, 62, 1, 0, 34, 9, 3, 0.2), c = wlk(k, S, 'c2', want, 112, 61, 1, 0, 23, 9, 3, 0); function f(p) { return clamp(1 - p.e / 3, 0, 1); }
  if (a) gent(k, a.x, 62, ['#ff4c5c', '#2c3c80', '#f0d080', 'm'], 1, 2, a.st); if (b) gent(k, b.x, 62 - h(1, 3.4) * 1.6 * f(b), ['#ffd83c', '#7a2c68', '#6c3c44', 'd'], 1, b.e ? 0 : 1, b.st); if (c) gent(k, c.x, 61 - h(2, 4.6) * 2.6 * f(c), ['#38c8bc', '#8c3450', '#a04c3c', 'c'], 1, c.e ? 0 : 1, c.st);
  for (i = 0; i < 9; i++) { var u0 = (S.gt / 4.6) + hsh(i * 7) * 0.16 + (i % 3) * 0.02, n = Math.floor(u0), u = u0 % 1, P = S.pt[i]; if (!P) P = S.pt[i] = { n: n, on: want }; if (P.n !== n) { P.n = n; P.on = want && S.w[5] > 0.4; } if (!P.on) continue; var X = u * 190 - 40, Y = 40 + hsh(i * 3 + n) * 18 - Math.sin(u * 7 + i) * 5; rect(X, Y, 2, 1, T5(k, ['#fff4a0', '#ffffff', '#ff9ac0'][i % 3])); }
}
function hamlet(k, SH, S, sn, st, ra) {
  var wl = T5(k, '#fff0dc'), ws = T5(k, '#d8b8c0'), rf = mix(T5(k, '#e0604c'), T5(k, '#ffffff'), S.sn * 0.92), wd = T5(k, '#8a90c0'), wa = 0; if (st > 0) { wl = mix(wl, '#6c688c', st * 0.35 * k.dayF); }
  [[5, 6], [12, 5], [28, 6], [35, 5]].forEach(function (q, n) { var b = SH(q[0] + 2) + 2, x = q[0], i; rect(x, b - 5, q[1], 6, wl); rect(x + q[1] - 2, b - 5, 2, 6, ws); for (i = 0; i < 3; i++) hl(x - 1 + i, b - 6 - i, q[1] + 2 - i * 2, rf); wa = clamp(S.lp * 5 - n, 0, 1) * (n === 0 ? 1 - S.nl : 1); rect(x + 1, b - 3, 2, 2, mix(wd, '#ffe080', wa)); if (wa > 0.05) glo(k, x + 2, b - 2, 6, '#ffb040', 0.55 * wa * (1 - 0.6 * k.dayF)); if (k.dw < 1) { var w2 = clamp(S.lp * 5 - n - 1.5, 0, 1) * (1 - k.dw) * (n === 3 ? 1 - S.nl : 1); if (w2 > 0) { rect(x + q[1] - 2, b - 3, 1, 2, '#ffd070', w2); glo(k, x + 3, b + 3, 9, '#ffa040', 0.3 * w2); glo(k, x + 2, b - 2, 8, '#ffb850', 0.16 * w2); } } if (n === 1 && sn > 0.05) for (i = 0; i < 9; i++) rect(x + 4 + Math.round(i * 0.7 + Math.sin(k.t * 0.8 - i * 0.6)), b - 9 - i, i > 4 ? 2 : 1, 1, T5(k, '#ffffff'), 0.6 * sn * (1 - i / 9)); });
  var b = SH(21) + 2, i; rect(19, b - 13, 5, 14, wl); rect(22, b - 13, 2, 14, ws); for (i = 0; i < 6; i++) hl(19 - (i < 2 ? 1 : 0) + (i >> 1), b - 14 - i, Math.max(1, (i < 2 ? 7 : 5) - (i >> 1) * 2 + (i < 2 ? 0 : 1)), rf); wa = clamp(S.lp * 5 - 4, 0, 1); rect(20, b - 11, 2, 3, mix(wd, '#ffe080', wa)); if (wa > 0.05) glo(k, 21, b - 10, 8, '#ffb040', 0.55 * wa * (1 - 0.6 * k.dayF)); wa *= 1 - k.dw; if (wa > 0) { rect(20, b - 5, 2, 2, '#ffd878', wa); glo(k, 21, b - 3, 10, '#ffa840', 0.34 * wa); }
}
/* rain market: two barrows, one with a flat striped awning and one with a pointed canopy, their keepers ducked behind the counter; lamp strings between masts, warm light doubled in the wet ground. To leave, the strings are hauled in and each keeper wheels a barrow off */
function fair(k, S, want) {
  var e = tick(k, S, 'fr', want, 78, 13, 3); if (e >= 78) return; var ps = 1 - clamp(e / 10, 0, 1), up = Math.max(S.uk, clamp(e / 8, 0, 1)), mv = Math.max(0, e - 10), go = Math.round(mv);
  var t = k.t, i, j, y, n = 0, wd = T5(k, '#8c5a5c'), ct = T5(k, '#f0c890'), in0 = T3(k, '#ffe49a', '#ffd488', '#ffcf80'), wl = nq(k, '#6c4448');
  [[66, 60, '#2cb4a4'], [101, 60, '#5a6ce0']].forEach(function (q, m) { var X = q[0] + go, Y = q[1], c1 = T5(k, q[2]), c2 = T5(k, '#fff8ea'), on = clamp(S.lp * 3 - m, 0, 1); if (X > W + 1) return;
    rect(X, Y - 8, 12, 5, mix(wd, in0, 0.35 + 0.6 * on)); if (up > 0) { j = Y - 3 - Math.round(up * 5); var sk = nq(k, '#ffcfa6'), hc = nq(k, m ? '#8c4c3c' : '#3c4c8c'), cl = nq(k, m ? '#e88cb0' : '#5cb088'), vx = X + (m ? 5 : 4); for (y = j; y < Y - 3; y++) { if (y === j) hl(vx - (m ? 1 : 0), y, m ? 5 : 4, hc); else if (y < j + 3) { hl(vx, y, 3, sk); if (m) px(vx - 1, y, hc); } else hl(vx - 1, y, m ? 5 : 6, cl); } if (mv > 0) { i = gait(mv, 2.4); px(vx - (i === 1 ? 1 : -1), Y, wl); px(vx + (i === 1 ? 3 : 1), Y, wl); } }
    vl(X, Y - 8, 9, wd); vl(X + 11, Y - 8, 9, wd); rect(X, Y - 3, 12, 3, ct); hl(X, Y - 3, 12, mix(ct, '#ffffff', 0.45));
    for (i = 0; i < 4; i++) rect(X + 1 + i * 3, Y - 4, 2, 1, [['#ff6a4c', '#ffc83c', '#ff6a4c', '#7cc850'], ['#ffc83c', '#e870b0', '#ffffff', '#ff8a4c']][m][i]);
    if (m) { for (j = 0; j < 6; j++) { var hw = [1, 2, 3, 5, 7, 7][j]; for (i = 6 - hw; i < 6 + hw; i++) px(X + i, Y - 14 + j, j === 5 ? (i & 1 ? c1 : c2) : ((i + 2) >> 2) & 1 ? c1 : c2); } px(X + 5, Y - 15, '#ffd060'); px(X + 6, Y - 15, '#ffd060'); }
    else for (j = 0; j < 4; j++) for (i = -1; i < 13; i++) if (j || i >= 0 && i < 12) px(X + i, Y - 12 + j, ((i + 1) >> 1) & 1 ? c2 : j === 3 ? mix(c1, '#203060', 0.2) : c1);
    if (on > 0) glo(k, X + 6, Y - 5, 11, '#ffb850', 0.5 * on * (1 - 0.45 * k.dayF)); for (y = Y + 1; y < H; y++) for (i = 0; i < 12; i++) px(X + i, y, '#ffc060', (0.34 + 0.1 * Math.sin(t * 1.2 + y * 2)) * on);
    rect(X, Y, 2, 2, wl); rect(X + 10, Y, 2, 2, wl); if (gait(mv, 2) === 2) { px(X, Y, ct); px(X + 11, Y + 1, ct); } });
  /* lamp strings: tower to barrow, barrow to barrow; the masts belong to the barrows */
  vl(65 + go, 45, 15, wd); vl(113 + go, 46, 14, wd);
  if (ps > 0) [[24, 40, 65, 45, 7], [65, 45, 113, 46, 5]].forEach(function (q, m) { var o, L = (q[2] - q[0]) * ps; for (j = 0; j <= L; j++) { var f = j / (q[2] - q[0]), Y = lerp(q[1], q[3], f) + 4 * f * (1 - f / ps) * (q[4] + Math.sin(t * 0.8 + m) * 0.7); px(q[0] + j, Y, T5(k, '#54486c'), 0.55); if (j % 6 === 3) { o = clamp(S.lp * 16 - n++, 0, 1); rect(q[0] + j, Y + 1, 2, 2, ['#fff2a0', '#ffb45c', '#ff8c84'][n % 3], o); glo(k, q[0] + j, Math.round(Y) + 1, 4, '#ffc050', o * 0.45); } } });
}
/* three people, well apart, under bright umbrellas */
function folk(k, S, want) {
  var t = k.t; [[35, 4, 62, ['#3c5cb0', '#34406c', '#5c3c4c', 'm'], '#ff4c5c', 4, 1, 0.1, -0.8, 0.85, 24, 7], [95, 2, 62, ['#ffe03c', '#7a2c68', '#ffe03c', 'c'], '#38c8bc', 2, 0, 0.13, 1, 0, 40, 10], [120, 2, 61, ['#c8508c', '#5c4888', '#7c4038', 'd'], '#fff4e0', 3, 2, 0.08, 1, 0, 16, 7]].forEach(function (q, i) { var p = t * q[7] * 1.6 + i * 2, A = wlk(k, S, 'f' + i, want, q[0] + Math.sin(p) * q[1], q[2], q[8], q[9], q[10], q[11], 3 + i * 0.5, i * 0.4); if (!A) return; var x = Math.round(A.x), s = A.st || (Math.abs(Math.cos(p)) > 0.25 ? gait(Math.sin(p) * q[1] + 20, 0.8) : 0), um = nq(k, q[4]), lt = mix(um, '#ffffff', 0.5), r = q[5], y; y = gent(k, x, A.y, q[3], 1, 0, s) - 3; vl(x + 2, y - 2, 6, lt); hl(x + 2 - r, y - 3, r * 2 + 1, um); hl(x + 3 - r, y - 4, r * 2 - 1, um); if (q[6]) hl(x + 4 - r, y - 5, r * 2 - 3, q[6] === 2 ? nq(k, '#ff8cb0') : um); px(x + 2, y - 5 - (q[6] ? 1 : 0), lt); hl(x + 3 - r, y - 4, 2, lt); });
}
/* snow: warm pools under the lanterns, two sledges running the right slope and being towed back up */
function sledges(k, S, SH, want, A0, A1, ok) {
  var t = k.t, a = 1; if (S.w[3] > 0.02) [[A0[0], 58, 17], [A1[0], 56, 10]].forEach(function (q) { for (var y = -4; y <= 4; y++) for (var x = -q[2]; x <= q[2]; x++) { var d = 1 - Math.sqrt(x * x / (q[2] * q[2]) + y * y / 18); if (d > 0) px(q[0] + x, q[1] + y, '#ffc070', d * 0.6 * S.w[3] * (q[2] === 10 ? clamp((62 - S.b[1].y) / 10, 0, 1) : 1)); } });
  /* two children, nothing alike: a small round one in a bobble hat who sits upright on a short sledge, and a tall one with a long scarf who goes down flat, head first, on a long one.
     q: phase, colours, then the clock: slide ends, half up, on foot, sets off, back on top, half down, aboard, period */
  [[0, '#f03c48', '#2c50b8', 5.4, 5.8, 6.3, 7.2, 14.6, 15.3, 15.8, 17], [2, '#ff9c20', '#b02c80', 4.2, 4.9, 5.5, 6, 16.4, 18, 18.6, 22]].forEach(function (q, n) {
    var P = function (x) { return Math.min(60 + n, SH(x) + 8 + n * 2); }, u, dn, f, x, y, i, po, wk, go, G = S.k['sg' + n] || (S.k['sg' + n] = { u: (t + q[0]) % q[10], ox: want && S.ca > 90 ? 0 : 20, on: want && S.ca > 90, r: 1 });
    for (i = 84; i < 128; i++) if (S.sn > 0.05 && S.w[3] > 0.02) px(i, P(i) + 1, T5(k, '#a8bcec'), S.w[3] * 0.8 * clamp(S.sn * 2.5 - 1.2, 0, 1));
    /* they arrive over the brow on foot with the sledge behind them, and go home the same way once they are back at the top */
    if (!G.on) { if (want && ok && S.ca > 3 + n * 3.6) { G.on = true; G.u = q[7]; G.ox = 20; G.r = 1; } else return; } G.r += ((want ? 1 : 2.6) - G.r) * Math.min(1, k.dt * 2);
    if (!want && G.u >= q[7] && G.u < q[8]) { G.u = q[7]; G.ox += k.dt * 10; if (G.ox >= 20) { G.on = false; return; } } else if (G.ox > 0) G.ox = Math.max(0, G.ox - k.dt * 7); else { i = G.u; G.u += k.dt * G.r; if (!want && i < q[7] && G.u >= q[7]) G.u = q[7]; G.u %= q[10]; }
    u = G.u; dn = u < q[3]; f = dn ? smooth01(u, 0, q[3]) : u < q[6] ? 1 : u < q[7] ? 1 - (u - q[6]) / (q[7] - q[6]) : 0; x = Math.round((n ? 118 : 119) - f * (n ? 36 : 41) + G.ox); y = P(x); po = u < q[4] || u > q[9] ? 0 : u < q[5] || u > q[8] ? 1 : 2; wk = u > q[6] && u < q[7] || G.ox > 0; go = dn && u > 0.8 && u < q[3] - 0.5;
    var b = T5(k, q[2]), s = T5(k, q[1]), sk = T5(k, '#c87860'), wh = T5(k, '#ffc83c'), sf = T5(k, '#1ca89c'), tk = Math.floor(t * 3) & 1;
    if (go) for (i = 0; i < 5; i++) px(x + 5 + n * 2 + i, P(Math.min(127, x + 5 + n * 2 + i)) - ((i + Math.floor(t * 5)) % 3), '#ffffff', a);
    if (!n) { hl(x - 2, y, 6, s, a); px(x - 3, y - 1, s, a);
      var hat = function (X, Y) { rect(X, Y, 3, 2, sk, a); hl(X - 1, Y - 1, 5, wh, a); hl(X, Y - 2, 3, s, a); px(X + 1, Y - 3, wh, a); };
      if (!po) { hl(x, y - 3, 3, b, a); rect(x - 1, y - 2, 5, 2, b, a); px(x - 2, y - 1, b, a); hat(x, y - 5); }
      else if (po === 1) { hl(x + 2, y - 5, 3, b, a); rect(x + 1, y - 4, 5, 2, b, a); vl(x + 2, y - 2, 2, b, a); vl(x + 4, y - 2, 2, b, a); hat(x + 2, y - 7); }
      else { var X = x + 6, Y = P(X), g = wk ? gait(x, 1.6) : 0; line(x + 3, y - 1, X - 1, Y - 3, s, a); hl(X, Y - 4, 3, b, a); rect(X - 1, Y - 3, 5, 2, b, a); if (g === 2) px(X + 1, Y - 1, b, a); else { px(X - (g ? 1 : 0), Y - 1, b, a); px(X + 2, Y - 1, b, a); } hat(X, Y - 6); } }
    else { var hr = T5(k, '#6c3c34'), lg = mix(b, '#2c2458', 0.45); hl(x - 4, y, 10, s, a); px(x - 5, y - 1, s, a);
      if (!po) { rect(x - 1, y - 2, 5, 2, b, a); hl(x + 4, y - 1, 3, lg, a); rect(x - 4, y - 4, 3, 3, sk, a); hl(x - 4, y - 4, 3, hr, a); px(x - 2, y - 3, hr, a); px(x - 1, y - 3, sf, a); for (i = 0; i < (go ? 6 : 3); i++) px(x + i, y - 3 - (go ? (i + tk) >> 1 & 1 : 0), sf, a); }
      else if (po === 1) { hl(x + 1, y - 1, 4, lg, a); rect(x + 2, y - 5, 3, 4, b, a); px(x, y - 2, b, a); px(x + 1, y - 3, b, a); rect(x + 1, y - 8, 3, 3, sk, a); hl(x + 1, y - 8, 3, hr, a); px(x + 3, y - 7, hr, a); hl(x + 1, y - 5, 4, sf, a); vl(x + 5, y - 5, 3, sf, a); }
      else { var X1 = x + 7, Y1 = P(X1), g1 = wk ? gait(x, 2.2) : 0; line(x + 5, y - 1, X1, Y1 - 5, s, a); if (g1 === 2) vl(X1 + 1, Y1 - 3, 3, lg, a); else { vl(X1 - (g1 ? 1 : 0), Y1 - 2, 2, lg, a); vl(X1 + 2, Y1 - 2, 2, lg, a); hl(X1, Y1 - 3, 3, lg, a); } rect(X1, Y1 - 7, 3, 4, b, a); rect(X1, Y1 - 10, 3, 3, sk, a); hl(X1, Y1 - 10, 3, hr, a); px(X1, Y1 - 9, hr, a); hl(X1, Y1 - 7, 3, sf, a); vl(X1 - 1, Y1 - 7, 4 + (wk ? g1 & 1 : 0), sf, a); } }
  });
}
/* storm: envelopes rolled and strapped onto their baskets, a lantern left burning; gusts comb the grass, the flood throws foam */
function packed(k, S, a, RX, RW, wh, want, ok) {
  var t = k.t, i, x, y, c1 = T5(k, '#f0584a'), c2 = T5(k, '#fff0dc'), am = T5(k, '#ffb038'), a2 = 1, bk0 = T5(k, '#b0704c');
  if (a > 0.02) for (i = 0; i < 16; i++) { x = (S.gr * (0.8 + hsh(i) * 0.5) + hsh(i * 5) * 150) % 150 - 12; y = 47 + hsh(i * 3 + 1) * 16; hl(x, y, 4 + (i & 3), T5(k, '#c0d8a0'), 0.42 * a); }
  if (a > 0.02) for (i = 0; i < 9; i++) { var u = (S.rv * 0.05 + i / 9) % 1; y = Math.round(50 + u * 14); x = RX(y) + (hsh(i) - 0.5) * RW(y) * 1.5; hl(x - 1 - u * 2, y, 3 + Math.round(u * 4), wh, 0.85 * a * Math.sin(u * PI)); }
  /* crews carry the roll and the basket in, put them down and run for shelter; later they come back and carry them off */
  var e1 = tick(k, S, 'rl', want, 98, 14, 3, 0, ok), e2 = tick(k, S, 'bs', want, 52, 10, 3, 0, S.b[1].y > 58), o1 = Math.round(Math.max(0, e1 - 36)), o2 = Math.round(Math.max(0, e2 - 20)), h1 = o1 ? 1 : 0, h2 = Math.min(2, o2);
  var roll = function (X, Y, w, r, A, B) { var j, d = mix(A, T5(k, '#6a3468'), 0.4); for (j = -r; j <= r; j++) hl(X, Y + j, w - (Math.abs(j) === r ? 1 : 0), j < -r + 1 ? mix(A, '#ffffff', 0.35) : j === 0 || j === -r + 1 && r > 3 ? B : j > r - 2 ? d : A, a2); disc(X, Y, r, A, a2); if (r > 2) { disc(X, Y, r - 1, B, a2); disc(X, Y, r - 2, A, a2); } px(X, Y, B, a2); for (j = 1; j < 3; j++) vl(X + Math.round(w * j / 3) + 1, Y - r, r * 2 + 1, bk0, a2); };
  var bl = mix(bk0, '#ffe0b0', 0.55), bd = mix(bk0, '#3a2050', 0.35), X, Y; if (e2 < 52) { X = 100 + o2; Y = 52 - h2; for (i = 0; i < 8; i++) hl(X + (i > 5 ? 1 : 0), Y + i, i > 5 ? 7 : 9, i === 0 ? bl : i % 3 === 1 ? bd : bk0); disc(X + 2, Y - 2, 2, am); disc(X + 6, Y - 2, 2, am); hl(X + 2, Y - 3, 5, c2); }
  if (e2 > 0 && e2 < 52) gent(k, 112 + (e2 < 20 ? 20 - e2 : o2), 61, ['#58a0c8', '#4c3c70', '#c86048', 'd'], 1, 4, gait(e2, 2.2));
  if (e1 < 98) { roll(78 + o1, 57 - h1, 17, 4, c1, c2); rect(70 + o1, 57 - h1, 2, 3, '#ffe9a0'); glo(k, 71 + o1, 58 - h1, 12, '#ffa840', 0.7 * (1 - k.dayF * 0.45)); }
  if (e1 > 0 && e1 < 98) { i = e1 < 36 ? 36 - e1 : o1; gent(k, 98 + i, 62, ['#e0b04c', '#34406c', '#5c3c44', 'm'], 1, 4, gait(e1, 2.4)); gent(k, 88 + i, 63, ['#7c9c54', '#4c3448', '#c04c40', 's'], 1, e1 < 36 ? 0 : 1, gait(e1 + 1.2, 2.4)); }
}

/* ---------- 5 Floating Islands ---------- */
function rock(k, x, y, w, h, sd, far, R) {
  var i, j, n, a = mix(R[0], k.hz, far), b = mix(R[1], k.hz, far), d = mix(R[2], k.hz, far), g = mix(R[3], k.hz, far), g2 = mix(R[4], k.hz, far), g3c = mix(R[5], k.hz, far);
  var CN = [[-0.62, 0.36, 0.4], [0.66, 0.34, 0.34], [-0.3, 0.42, 0.72], [0.36, 0.42, 0.66], [0.04, 0.44, 1]];
  for (n = 0; n < 5; n++) { var cx = (CN[n][0] + (hsh(n + sd * 7) - 0.5) * 0.12) * w, cw = CN[n][1] * w, ch = CN[n][2] * h * (0.88 + hsh(n * 3 + sd) * 0.24);
    for (j = 0; j < ch; j++) { var hw = cw * Math.pow(1 - j / ch, 0.72), m = (N1(j * 0.4 + n * 9 + sd) - 0.5) * 2; for (i = -Math.round(hw); i <= Math.round(hw); i++) { var u = i / (cw + 0.5); px(x + Math.round(cx) + i, y + j, j < 2 ? d : u < -0.22 + m * 0.12 ? a : u < 0.3 + m * 0.12 ? b : d); } } }
  for (i = -w; i <= w; i++) { u = i / w; var th = Math.round((1 - u * u) * 2.6), dr = 1 + Math.round(N1(i * 0.5 + sd) * 2.4); for (j = -th; j < dr; j++) px(x + i, y + j, j <= -th + (Math.abs(u) < 0.8 ? 0 : -1) ? g : j > 0 ? g3c : g2); }
}
function fall(k, x, y0, y1, w, s) { var y, q = gr(k, '#e4f8ff', '#ffe6cc', '#b4c6ff', 0), q2 = gr(k, '#6cc0f4', '#e09ab0', '#7088d8', 0), ph = k.t * 13 * s; for (y = y0; y < y1; y++) { var f = (y - y0) / (y1 - y0), xx = x + Math.round((k.wf * 5 + k.sm * 11) * f * f), sp = N1((y - ph) * 0.35 + x) > 0.45; hl(xx, y, w, sp ? q : q2, 0.95 - f * 0.35); if (f > 0.7) { px(xx - 1, y, q, 0.4 * (f - 0.5)); px(xx + w, y, q, 0.4 * (f - 0.5)); } } }
W3.add({ id: 'floatingislands', name: 'Floating Islands', how: 'Islands rise, sink and drift past each other while waterfalls pour into cloud; storm wind drags the falls sideways and light swells below; the cottage lamp comes on with the lights',
  ev: [
    { id: 'rainbow', mean: 700, dur: 30, noNight: true, ok: function (q) { return !q.storm; }, draw: function (e) { var a = env(e.p, 0.3, 0.7) * 0.5, i, n, cs = ['#ff7a7a', '#ffb060', '#ffee80', '#80e8a0', '#80c0ff', '#b898ff']; for (n = 0; n < 6; n++) for (i = 0; i < 90; i++) { var an = PI + i / 90 * PI * 0.62, x = 62 + Math.cos(an) * (36 - n), y = 56 + Math.sin(an) * (34 - n); if (x < 66) ep(x, y, cs[n], a * (i > 70 ? (90 - i) / 20 : 1) * 0.6); } } },
    { id: 'airship', mean: 600, dur: 34, night: true, ok: function (q) { return !q.storm; }, draw: function (e, q) { var x = Math.round(-8 + e.p * 98), y = Math.round(18 - e.p * 7 + Math.sin(e.p * 5)), a = env(e.p, 0.08, 0.85), c1 = q.night ? '#8a94d8' : q.dusk ? '#ffd0a0' : '#fff2d8', c2 = q.night ? '#5a5aa8' : '#e8705a'; er(x - 5, y - 1, 11, 3, c1, a); er(x - 3, y - 2, 7, 5, c1, a); er(x - 4, y + 1, 9, 1, c2, a); er(x - 7, y - 2, 2, 1, c2, a); er(x - 7, y, 2, 1, c2, a); er(x - 7, y + 2, 2, 1, c2, a); er(x - 1, y + 4, 4, 2, c2, a); if (!q.day) { ep(x, y + 4, '#ffe08a', a); ep(x + 2, y + 4, '#ffe08a', a); } } }
  ],
  draw: function (c, o) {
    var k = setup(c, o), t = k.t, i, x;
    sky(k, ['#2f8ce4', '#74c4f4', '#e0f6ee'], ['#5048a8', '#c85e9c', '#ffb488'], ['#18225e', '#2c3a86', '#5264b0'], 64); stars(k, 0, 50, 50, 51); moon(k, 53, 25, 4); sun(k, 26, 34 - Math.round(k.dayF * 60), 5);
    var pil = bk('fipil', function () { var r = rng(88), D = [], w = 210; [[30, 26, 15], [92, 14, 18], [150, 30, 13], [196, 12, 14]].forEach(function (q) { D = D.concat(heap(r, q[0], 40, q[1], function (f) { return q[2] * (1 - f * 0.62 + 0.18 * Math.sin(f * 9)); }, 5.5, 4)); }); return rim(render(mkm(w, 40), wrapD(D, w), -0.6, 0.35), -1); });
    var R = cramp(k); blit(pil, k.dr * 0.08, 24, R.map(function (q) { return mix(q, k.hz, 0.35); }), k.fair, true); wsky(k, 'fi', 31, 54, 9);
    var RK = [gr(k, '#e4bcc4', '#f09a88', '#6a78bc', 0.2), gr(k, '#b48cbc', '#a85c90', '#48569c', 0.1), gr(k, '#8070b4', '#6c4488', '#323e80', 0), gr(k, '#d8f47c', '#ffc878', '#78acc4', 0.95), gr(k, '#74d060', '#d87a70', '#3e7498', 0.85), gr(k, '#349a74', '#864a80', '#285080', 0.4)];
    var b0 = Math.round(Math.sin(t * 0.42) * (3.4 + k.sm)), b1 = Math.round(Math.sin(t * 0.33 + 2) * 4), b2 = Math.round(Math.sin(t * 0.5 + 4) * (3 + k.sm)), x1 = Math.round(Math.sin(t * 0.17) * 5), x2 = Math.round(Math.sin(t * 0.21 + 1) * 4);
    rock(k, 112 + x1, 24 + b1, 11, 11, 3, 0.38, RK); fall(k, 105 + x1, 25 + b1, 56, 2, 0.8); disc(114 + x1, 19 + b1, 2, mix(RK[5], k.hz, 0.3));
    rock(k, 34 + x2, 33 + b2, 14, 13, 7, 0.22, RK); fall(k, 43 + x2, 34 + b2, 58, 3, 0.9);
    var tre = bk('fitree', function () { return rim(render(mkm(17, 15), heap(rng(4), 8, 11, 7, function (f) { return 5.5 - 3 * f * f; }, 3.6, 3), -0.6, 0.3), -1); }), TR = ramp([RK[5], RK[5], RK[4], RK[3], RK[3]]);
    [[28, 12], [35, 9], [41, 6]].forEach(function (q) { pine(q[0] + x2 - 2, 32 + b2, q[1], mix(RK[5], k.hz, 0.2), mix(RK[4], k.hz, 0.2), Math.sin(k.sw * 0.7) * k.wf * 2 + k.sm * 3, k.sa > 0.4 ? k.gS : null); });
    R = gloom(R, k); var dk = bk('fideck', function () { var r = rng(19), D = [], w = 180, i, j; for (j = 0; j < 3; j++) for (i = 0; i < w; i += 7) D.push([i + r() * 6, 7 + j * 5 + r() * 4 - (j ? 0 : N1(i * 0.08) * 4), 5.5 + r() * 3.5, 4.5 + r() * 2]); return rim(render(mkm(w, 22), wrapD(D, w), -0.6, 0.3), -1); });
    blit(dk, k.dr * 0.6, 46 - Math.round(k.sm * 2), R.map(function (q) { return mix(q, k.hz, 0.25); }), 1, true);
    /* hero island */
    var X = 79, Y = 31 + b0; rock(k, X, Y, 25, 26, 1, 0, RK);
    fall(k, X - 22, Y, 62, 5, 1); fall(k, X + 19, Y, 62, 4, 1.15);
    vl(X - 6, Y - 6, 5, RK[2]); vl(X - 5, Y - 6, 5, RK[2]); blit(tre, X - 14, Y - 19, TR, 1, false, function (y) { return y < 6 ? Math.sin(k.sw * 0.7) * (0.8 + k.wf * 2.5) + k.sm * 2 : 0; });
    var wl = gr(k, '#fffaf0', '#ffdcb8', '#a4b0e8', 0); rect(X + 3, Y - 7, 8, 5, wl); rect(X + 9, Y - 7, 2, 5, gr(k, '#c0cce8', '#c08098', '#6c7ac0', 0)); for (i = 0; i < 4; i++) hl(X + 2 + i, Y - 8 - i, 10 - i * 2, gr(k, '#f0603c', '#c84860', '#6a5cac', 0.8)); rect(X + 5, Y - 6, 2, 2, k.lights ? '#ffd060' : gr(k, '#5a90d0', '#7a5090', '#3a4888', 0)); if (k.lights) halo(X + 6, Y - 5, 8, '#ff9a40', 0.5 * (1 - k.dayF * 0.6));
    disc(X + 17, Y - 4, 2, RK[5]); px(X + 16, Y - 5, RK[3]);
    blit(dk, 60 + k.dr * 1.15, 53 - Math.round(k.sm * 2 + k.rn), R, 1, true); if (k.fl > 0) halo(Math.round(k.gx), 58, 24, '#dccfff', k.fl * 0.5); [X - 19, X + 20].forEach(function (x) { disc(x + Math.round(k.wf * 4), 57, 3, R[14], 0.45 + 0.1 * Math.sin(t * 0.8 + x)); });
    haze(k, 50, 10, 0.4 * 2); precip(k, 46, 63);
  } });

/* ---------- 6 Kite Hill ---------- */
function ridge(x) { return 58 - 25 * Math.pow(clamp((x + 6) / 118, 0, 1), 1.5) + (x > 112 ? (x - 112) * 0.35 : 0) + (N1(x * 0.12 + 8) - 0.5) * 1.6; }
function kite(k, K, hx, hy, c1, c2, sh) {
  var x = K.x, y = K.y, j, i, n = 22, s, q = function (v) { return gr(k, v, mix(v, '#ff8a60', 0.18), mix(v, '#6a70c8', 0.26), 0); }, st = gr(k, '#ffffff', '#ffe8c8', '#b0bcf0', 0), px0, py0, a = K.a;
  for (i = 0; i <= n * 3; i++) { s = i / (n * 3); px(lerp(x, hx, s), lerp(y, hy, s) + Math.sin(s * PI) * (7 - k.wf * 5), st, 0.65); }
  /* tail */
  for (i = 0; i < 16; i++) { var tx = x - Math.sin(a) * 6 - i * (0.55 + k.wf * 0.6) , ty = y + 7 + i * (0.85 - k.wf * 0.35) + Math.sin(K.ph * 1.5 - i * 0.5) * (i * 0.12); px(tx, ty, q(c2)); if (i % 5 === 4) rect(Math.round(tx) - 1, Math.round(ty), 3, 2, q(c1)); }
  for (j = -8; j <= 8; j++) for (i = -8; i <= 8; i++) { var u = i * Math.cos(a) + j * Math.sin(a), v = -i * Math.sin(a) + j * Math.cos(a), hw; if (sh) { hw = v < -6 || v > 3 ? -1 : (v + 6) * 0.95; } else hw = v < -6 || v > 8 ? -1 : v < -1 ? (v + 6.5) * 1.05 : (8.4 - v) * 0.62; if (Math.abs(u) <= hw) px(x + i, y + j, sh ? (Math.abs(u) < 1 ? q(c2) : u < 0 ? q(mix(c1, '#ffffff', 0.25)) : q(c1)) : (u < 0) === (v < -1) ? q(c1) : q(c2)); }
}
W3.add({ id: 'kitehill', name: 'Kite Hill', how: 'Two kites tug and dip on their strings; in rain they are reeled in and the pair stand under an umbrella; in snow the kites rest on the ground; in a storm they sit it out in a lit tent, kites rolled up beside it, while the grass lies flat',
  ev: [
    { id: 'loop', mean: 420, dur: 9, ok: function (q) { return !q.rain && !q.snow; }, draw: function (e, q, c) { c.st.khl = e.p; } },
    { id: 'dog', mean: 600, dur: 14, night: true, ok: function (q) { return !q.rain; }, draw: function (e, q) { var p = e.p, x = Math.round(p < 0.5 ? 92 - p * 2 * 44 : 48 + (p - 0.5) * 2 * 44), l = p < 0.5 ? -1 : 1, y = Math.round(Math.max(ridge(x - 2), ridge(x + 2))) + 1 - (Math.sin(e.tt * 7) > 0.3 ? 1 : 0), a = env(p, 0.06, 0.94), w = q.night ? '#c08a9c' : '#b4502e', b = q.night ? '#e8e0f0' : '#fff0d8', s = Math.floor(e.tt * 3) % 2; er(x - 2, y - 4, 5, 2, w, a); er(x - 1, y - 4, 2, 2, b, a); er(x + l * 3 - (l < 0 ? 1 : 0), y - 6, 2, 2, w, a); ep(x + l * 3, y - 7, b, a); ep(x - l * 3, y - 5, w, a); ep(x - 2 + s, y - 2, w, a); ep(x + 2 - s, y - 2, w, a); ep(x - 2 + s * 2, y - 1, w, a); ep(x + 2 - s * 2, y - 1, w, a); } }
  ],
  draw: function (c, o) {
    var k = setup(c, o), t = k.t, x, y, i, S = c.st.kh || (c.st.kh = { a: 0, b: 2 });
    S.a += k.dt * (0.45 + k.wf * 1.3); S.b += k.dt * (0.38 + k.wf * 1.2);
    sky(k, ['#1f7ae0', '#4ca6f6', '#a8defa'], ['#4c4cb0', '#b85aa4', '#ff9a7a'], SN, 62); stars(k, 0, 44, 46, 61); moon(k, 16, 27, 4); sun(k, 13, 42 - Math.round(k.dayF * 70), 5);
    /* sweeping mares' tails and one bank low behind the ridge */
    var R = cramp(k); blit(cirrus('kh', 8.7, 220, 40, 0.44, 2.2), -40 + Math.sin(k.dr * 0.01) * 34, 4, wisp(R, k), 0.85 * k.fair);
    var bn = bk('khbank', function () { var r = rng(52), D = heap(r, 34, 36, 20, function (f) { return 34 * (1 - f * 0.85); }, 7, 4.5).concat(heap(r, 88, 36, 9, function (f) { return 24 * (1 - f * 0.8); }, 5, 3.5)); return rim(render(mkm(120, 36), D, -0.6, 0.35), -1); });
    blit(bn, -8 + Math.sin(k.dr * 0.012) * 7, 27, R, k.fair); wsky(k, 'kh', 44, 58, 8);
    /* ridge */
    var gA = gr(k, '#c0f068', '#ffb060', '#5a90b0', 0.9), gB = gr(k, '#58c464', '#bc6078', '#326490', 0.75), gC = gr(k, '#36a078', '#844a82', '#28507e', 0.55), sn = N1;
    for (x = 0; x < W; x++) { var h = Math.round(ridge(x)); for (y = h; y < H; y++) { var d = y - h, f = d < 2 ? 0 : clamp((d - 2) / 16, 0, 1), v = N1(x * 0.06 - d * 0.05 - k.dr * (0.16 + 0) - S.a * 0.12) - 0.55, q = f < 0.5 ? mix(gA, gB, f * 2) : mix(gB, gC, f * 2 - 1); if (v > 0) q = mix(q, gA, Math.min(0.55, v * 3)); px(x, y, q); } }
    for (x = 40; x < 128; x += 9) { h = Math.round(ridge(x)); blade(x, h, 2, 0, gA, gA); blade(x + 1, h, 3, 0.5 + k.wf * 3 + Math.sin(k.sw - x * 0.1) * 0.6, gA, gA); if (k.rn > 0.1) hl(x - 3 + Math.round(Math.sin(k.sw * 1.4 - x * 0.1) * 1.5), h - 1, 4 + Math.round(k.sm * 3), gA, k.rn); }
    /* second fold of hill */
    for (x = 50; x < W; x++) { h = Math.round(64 - 13 * Math.pow((x - 50) / 78, 1.2)); vl(x, h, H - h, mix(gB, gC, 0.6)); vl(x, h, 1, gB); }
    var p1x = 100, p1y = Math.round(ridge(100)), p2x = 111, p2y = Math.round(ridge(111)), lp = c.st.khl; if (lp !== undefined) c.st.khl = undefined;
    var A = { x: 74 + Math.sin(S.a) * 4 + Math.sin(S.a * 0.37) * 3, y: 19 + Math.sin(S.a * 1.3 + 1) * 3 - k.wf * 3, ph: k.sw * 1.6, a: 0.35 + Math.sin(S.a + 0.6) * 0.18 }, B = { x: 37 + Math.sin(S.b) * 5, y: 31 + Math.sin(S.b * 1.2) * 3, ph: k.sw * 1.6 + 2, a: 0.55 + Math.sin(S.b + 0.5) * 0.2 };
    if (lp !== undefined) { var an = smooth01(lp, 0.1, 0.9) * TAU; B.x += Math.sin(an) * 12; B.y += (1 - Math.cos(an)) * 5.5; B.a += an; }
    /* reeled in for rain, packed away; the pair share an umbrella, and have gone home by the time it storms */
    var up = smooth01(Math.max(k.rn, k.sn), 0.05, 0.75); if (up > 0) [[A, p2x - 2, p2y - 6], [B, p1x - 2, p1y - 6]].forEach(function (q) { q[0].x = lerp(q[0].x, q[1], up); q[0].y = lerp(q[0].y, q[2], up); });
    if (up < 0.97) { kite(k, B, p1x - 2, p1y - 5, '#ffcf30', '#28b0c8', 1); kite(k, A, p2x - 2, p2y - 5, '#ff4a3c', '#fff0d8', 0); }
    if (k.sn > 0.5) [[90, '#ff4a3c', '#fff0d8'], [81, '#ffcf30', '#28b0c8']].forEach(function (q) { var a = (k.sn - 0.5) * 2, X = q[0], Y = Math.round(ridge(X)), c1 = gr(k, q[1], q[1], mix(q[1], '#4a58b0', 0.4), 0), c2 = gr(k, q[2], q[2], mix(q[2], '#4a58b0', 0.4), 0); for (i = 0; i < 8; i++) { var kw = [0, 1, 2, 3, 3, 2, 1, 0][i]; hl(X - kw + 2 - (i >> 1), Y - 7 + i, kw + 1, c1, a); hl(X + 2 - (i >> 1), Y - 7 + i, kw + 1, c2, a); } hl(X - 7, Y + 1, 2, c1, a); hl(X - 4, Y, 2, c2, a); });
    var um = k.rn > 0.5; if (um) { p1x = 101; p2x = 106; p1y = p2y = Math.round(ridge(104)); } var gone = 1 - smooth01(k.sm, 0.2, 0.8);
    if (gone > 0.4) [[p1x, p1y, '#ff6a5a', '#4a5ab8'], [p2x, p2y, '#ffffff', '#c04a7a']].forEach(function (q) { var sk = gr(k, '#e8a888', '#c87868', '#8a88c8', 0), a = gr(k, q[2], mix(q[2], '#ff9060', 0.3), mix(q[2], '#4a58b0', 0.5), 0), b = gr(k, q[3], '#5c3a78', '#3a4488', 0), x = q[0], y = q[1]; rect(x, y - 2, 1, 3, b); rect(x + 2, y - 2, 1, 3, b); rect(x, y - 5, 3, 3, a); rect(x - 2, y - 5, 2, 1, sk); rect(x, y - 8, 3, 3, sk); hl(x, y - 8, 3, gr(k, '#6a4a70', '#4a2c60', '#2a3468', 0)); px(x + 2, y - 7, gr(k, '#6a4a70', '#4a2c60', '#2a3468', 0)); });
    if (um && gone > 0.4) { var u1 = gr(k, '#f0483c', '#d84a5c', '#b0587c', 0), u2 = gr(k, '#ffd048', '#ffb060', '#c8a070', 0); for (i = 0; i < 6; i++) { var uw = [2, 5, 7, 8, 9, 9][i]; for (x = -uw; x <= uw; x++) px(104.5 + x, p1y - 16 + i, Math.floor((x / uw + 1) * 2.5) & 1 ? u2 : u1); } vl(104, p1y - 11, 9, gr(k, '#fff0dc', '#ffd8b8', '#a8b0e0', 0)); }
    if (k.lights && gone > 0.4) { rect(106, p2y, 2, 2, '#ffe09a'); halo(106, p2y, 9, '#ff9a40', 0.5 * (1 - k.dayF * 0.6)); }
    /* storm: the pair have pitched a tent on the crest; it glows, billows and leans, kites and umbrella rolled up beside it */
    var ta = smooth01(k.sm, 0.45, 0.95); if (ta > 0.02) { var ty = Math.round(ridge(103)) + 2, t1 = gr(k, '#ff8a4c', '#ff8a5c', '#e08a68', 0), t2 = gr(k, '#e0503c', '#c04c5c', '#a04c70', 0), gl = 0.85 + 0.15 * Math.sin(t * 1.3);
      halo(104, ty - 5, 17, '#ffa850', 0.55 * ta * gl * (1 - k.dayF * 0.35));
      for (i = 0; i < 13; i++) { var tw = 1 + i * 0.75, ln = Math.round((13 - i) * 0.16 * (1 + 0.7 * Math.sin(k.sw * 1.3 - i * 0.3))), tl = Math.round(104 + ln - tw), bl2 = Math.round(Math.sin(k.sw * 2 - i * 0.55) * (i > 3 && i < 11 ? 1.2 : 0)); hl(tl + bl2, ty - 12 + i, Math.round(tw * 2) - bl2, t1, ta); hl(104 + ln + Math.round(tw * 0.35), ty - 12 + i, Math.round(tw * 0.7), t2, ta); if (i > 4) { var dw = (i - 4) * 0.5; hl(Math.round(101 + ln - dw * 0.6), ty - 12 + i, Math.max(1, Math.round(dw * 1.3)), '#fff0a8', ta); } }
      line(95, ty, 91, ty + 2, '#ffe8c8', ta); line(113, ty, 117, ty + 1, '#ffe8c8', ta);
      [['#ff5a48', '#fff0d8', 88], ['#ffd040', '#38b8d0', 91], ['#f0483c', '#ffd048', 94]].forEach(function (q, n) { var c1 = gr(k, q[0], q[0], mix(q[0], '#4a58b0', 0.35), 0), c2 = gr(k, q[1], q[1], mix(q[1], '#4a58b0', 0.35), 0), g = Math.round(ridge(q[2])); for (i = 0; i < 8; i++) rect(q[2] + (i >> 1), g - i, 2, 1, (i >> 1) & 1 ? c2 : c1, ta); }); }
    haze(k, 52, 8, 0.35 * 2); precip(k, 44, 63);
  } });

/* ---------- 7 Sunflower Field ---------- */
function sunf(k, x, y, r, P, tilt) { /* tilt 0 facing us .. 1 hanging, face to the ground */
  var i, j, R = r + 1; x = Math.round(x); y = Math.round(y);
  for (j = -R; j <= R; j++) for (i = -R; i <= R; i++) { var jj = j * (1.08 + tilt * 0.62), ii = i, d = Math.sqrt(ii * ii + jj * jj), an = Math.atan2(jj, i), pt = Math.abs(Math.cos(an * 6.5 + 0.4)), ed = r * (0.74 + 0.3 * pt); if (d > ed) continue; var cr = r * 0.44, dc = tilt > 0.02 ? Math.sqrt(i * i + (jj - tilt * r * 0.42) * (jj - tilt * r * 0.42)) : d; if (dc < cr) px(x + i, y + j, dc > cr * 0.72 ? P[3] : (i + j < -1 ? P[5] : P[4])); else px(x + i, y + j, pt < 0.35 && d > cr * 1.3 ? P[2] : (i * -0.6 - j * 0.8 > r * 0.2 ? P[0] : P[1])); }
}
W3.add({ id: 'sunflowerfield', name: 'Sunflower Field', how: 'Big heads nod and light ripples over the field; in rain they hang their faces, in storm the whole field thrashes; small clouds march to the horizon; the farmhouse glows with the lights',
  ev: [
    { id: 'finch', mean: 420, dur: 16, noNight: true, ok: function (q) { return !q.rain && !q.snow; }, draw: function (e, q) { var p = e.p, on = p > 0.34 && p < 0.68, x, y, l = 1, u = Math.sin(e.tt * 11) > 0, a = env(p, 0.05, 0.95), b = q.dusk ? '#4a4a9c' : '#2f6fe0', w = '#fff0dc'; if (p <= 0.34) { x = 36 + p / 0.34 * 19; y = 27 + Math.sin(p * 26) * 2; } else if (on) { x = 55; y = 32; } else { x = 55 + (p - 0.68) / 0.32 * 36; y = 32 - (p - 0.68) / 0.32 * 16; } x = Math.round(x); y = Math.round(y); er(x - 2, y - 1, 5, 2, b, a); er(x + 2, y - 3, 2, 2, b, a); ep(x + 4, y - 2, '#ffb030', a); er(x, y + 1, 3, 1, w, a); er(x - 4, y - 1, 2, 1, b, a); if (!on) er(x - 1, u ? y - 4 : y + 1, 2, 3, '#6aa4ff', a); } },
    { id: 'train', mean: 800, dur: 26, night: true, draw: function (e, q) { var x = Math.round(-30 + e.p * 128), i, a = env(e.p, 0.04, 0.9); for (i = 0; i < 4; i++) { var xx = x - i * 8; if (xx < 95 && xx > -8) { er(xx, 35, 7, 3, q.night ? '#7a86d0' : i ? '#fff4e4' : '#f0603c', a); er(xx + 1, 36, 2, 1, q.day ? '#5a90d0' : '#ffd870', a); er(xx + 4, 36, 2, 1, q.day ? '#5a90d0' : '#ffd870', a); } } } }
  ],
  draw: function (c, o) {
    var k = setup(c, o), t = k.t, x, y, i, j, HY = 38;
    sky(k, ['#2a86ec', '#5cb2fa', '#cdeefa'], ['#4e50ae', '#e06a86', '#ffc270'], SN, HY); stars(k, 0, 32, 36, 71); moon(k, 76, 12, 4); sun(k, 34, HY - 3 - Math.round(k.dayF * 60), 5);
    /* fair-weather humilis marching to the horizon */
    var R = cramp(k), hu = [[2.0, 3, 0.05, 36, 0.4], [3.0, 5, 0.09, 31, 0.22], [4.6, 9, 0.16, 25, 0.08], [6.6, 12, 0.3, 17, 0]].map(function (q, n) { return [bk('sfh' + n, function () { var r = rng(100 + n), D = [], w = 170, i, sp = q[0] * 9; for (i = 0; i < w - sp * 0.6; i += sp) { var cx = i + r() * sp * 0.4 + sp * 0.4, hw = q[0] * (2.6 + r() * 1.6); D = D.concat(heap(r, cx, q[1] + 1, q[1] * (0.45 + r() * 0.3), function (f) { return hw * (1 - f * 0.75); }, q[0], q[0] * 0.8)); } var m = render(mkm(w, q[1] + 3), wrapD(D, w), -0.6, 0.45); for (i = (q[1] + 2) * w; i < m.a.length; i++) m.a[i] = 0; return n > 1 ? rim(m, -1) : m; }), q]; });
    hu.forEach(function (q) { blit(q[0], k.dr * q[1][2] + q[1][0] * 17, q[1][3] - q[1][1], R.map(function (v) { return mix(v, k.hz, q[1][4]); }), k.fair, true); }); wsky(k, 'sf', 55, 38, 7);
    /* horizon: blue hills, farmhouse */
    var fh = gr(k, '#7ab0d8', '#9c5e98', '#34468a', 0.4); for (x = 0; x < W; x++) vl(x, HY - Math.round(1 + N1(x * 0.06 + 70) * 4), 5, fh);
    rect(52, HY - 4, 6, 4, gr(k, '#fff4e4', '#ffd0b0', '#8a98d8', 0)); for (i = 0; i < 3; i++) hl(51 + i, HY - 5 - i, 8 - i * 2, gr(k, '#e85a48', '#b04668', '#5a549c', 0.8)); rect(54, HY - 3, 2, 2, k.lights ? '#ffd060' : '#7a9ad0'); if (k.lights) halo(54, HY - 3, 6, '#ff9a40', 0.5 * (1 - k.dayF * 0.6)); disc(61, HY - 2, 2, gr(k, '#3c9a80', '#744a80', '#284e7c', 0.4));
    /* field: rows of heads growing towards us */
    var g1 = gr(k, '#8cd060', '#c87a68', '#3c6c94', 0.6), g2 = gr(k, '#2f9468', '#74427c', '#254a78', 0.4), y1 = gr(k, '#ffe04a', '#ffb850', '#d0b474', 0.45), y2 = gr(k, '#ffb82a', '#f08048', '#98889c', 0.3), ce = gr(k, '#a85a48', '#7a3c60', '#3c3c70', 0);
    for (y = HY; y < H; y++) row(y, mix(g1, g2, (y - HY) / (H - HY)));
    hl(0, HY, W, y1); hl(0, HY + 1, W, mix(y1, y2, 0.5));
    for (var n = 0; n < 7; n++) { var ry = [41, 43, 46, 49, 53, 58, 64][n], sz = [1, 1, 2, 2, 3, 3, 4][n], st = [3, 4, 5, 7, 9, 11, 14][n]; for (i = -1; i * st < W + st; i++) { var hx = i * st + (n % 2) * st * 0.5 + Math.round(hsh(i + n * 31) * 1.4), wv = Math.sin(k.sw * 0.9 - hx * 0.05 - n * 0.7); hx = Math.round(hx + wv * (0.4 + k.wf * 1.6) * sz + k.sm * sz * 0.6); var yy = ry + (k.rn > 0.5 && sz > 1 ? 1 : 0) - (hsh(i * 3 + n) > 0.5 ? 1 : 0), lit = wv > 0.2; if (sz === 1) rect(hx, yy, 2, 1, lit ? y1 : y2); else { rect(hx - sz + 1, yy - 1, sz * 2 - 1, sz > 2 ? 4 : 2, lit ? y1 : y2); if (sz > 2) { rect(hx - sz + 2, yy - 2, sz * 2 - 3, 6, lit ? y1 : y2); rect(hx - 1, yy, sz > 3 ? 3 : 2, 2, ce); } else px(hx, yy, ce); } } }
    /* three big heads */
    var P7 = [gr(k, '#fff07a', '#ffe08a', '#ffe6a0', 0.5), gr(k, '#ffcf28', '#ffae40', '#d8b06c', 0.25), gr(k, '#f79420', '#dc6448', '#98747c', 0), gr(k, '#8a3c44', '#5e2c58', '#30346c', 0), gr(k, '#b86444', '#8a4058', '#484880', 0), gr(k, '#d88a50', '#b85c58', '#5e6094', 0)], S1 = gr(k, '#3fae62', '#7a4a7c', '#2c5a84', 0.2), S2 = gr(k, '#8ade6a', '#d8806a', '#4c84a0', 0.6);
    [[108, 38, 9, 1.1, 116], [58, 43, 7, 2.6, 54], [84, 29, 12, 0, 80]].forEach(function (q) { var nd = Math.sin(k.sw * 0.7 + q[3]), dp = k.rn * (0.75 + 0.2 * Math.sin(k.sw * 0.7 + q[3])), hx = q[0] + nd * (1.5 + k.wf * 3 + k.sm * 2.5) + k.wf * 3 + k.sm * 2, hy = q[1] + Math.round(Math.sin(k.sw * 0.7 + q[3] + 0.9) * 1.2) + Math.round(k.nightF * 2 + k.rn * q[2] * 0.45); for (y = Math.round(hy); y < H; y++) { var f = (y - hy) / (64 - hy), sx = Math.round(lerp(hx, q[4], f * f * (3 - 2 * f))); hl(sx - 1, y, 3, S1); px(sx - 1, y, S2); }
      [[-1, 0.55], [1, 0.72]].forEach(function (l) { var ly = Math.round(hy + (64 - hy) * l[1]), lx = Math.round(lerp(hx, q[4], l[1])), n = Math.round(q[2] * 0.95), a; for (a = 1; a <= n; a++) { var th = Math.round(Math.sin(a / n * PI * 0.9) * q[2] * 0.26), yy = ly - Math.round(Math.sin(a / n * 2.4) * 2.5); vl(lx + l[0] * (a + 1), yy - th, th * 2 + 1, S1); vl(lx + l[0] * (a + 1), yy - th, Math.max(1, th), S2); } });
      sunf(k, hx, hy, q[2], P7, dp); });
    haze(k, HY, 7, 0.4 * 2); precip(k, HY + 4, 63);
  } });

/* ---------- 8 Storm Plain ---------- */
W3.add({ id: 'stormplain', name: 'Storm Plain', how: 'A lone thunderhead stands far off, trailing rain and glowing within, while wind runs through the plain and a freight train crosses; in a storm it has arrived overhead; the farm lamp holds steady',
  ev: [
    { id: 'beam', mean: 500, dur: 22, noNight: true, ok: function (q) { return !q.rain && !q.snow; }, draw: function (e, q) { var x = 4 + e.p * 78, a = env(e.p, 0.25, 0.75) * 0.5, y, i, w; for (y = 53; y < H; y++) { w = 8 + (y - 53) * 1.6; for (i = 0; i < w; i++) ep(x + i + (y - 53) * 0.8, y, q.dusk ? '#ffe0a0' : '#fffbd0', a * Math.min(1, i / 4, (w - i) / 4)); } } },
    { id: 'truck', mean: 700, dur: 28, night: true, draw: function (e, q) { var x = Math.round(4 + e.p * 84), y = 57, a = env(e.p, 0.08, 0.92), i, b = q.night ? '#8a96dc' : '#f0604a'; er(x, y - 3, 5, 3, b, a); er(x + 5, y - 2, 2, 2, b, a); er(x + 1, y, 1, 1, '#3a3a5a', a); er(x + 5, y, 1, 1, '#3a3a5a', a); if (!q.day || q.lights) for (i = 0; i < 12; i++) ep(x + 7 + i, y - 1, '#ffe8a0', a * 0.8 * (1 - i / 12)); } }
  ],
  draw: function (c, o) {
    var k = setup(c, o), t = k.t, x, y, i, HY = 52, S = c.st.sp || (c.st.sp = { m: mkm(W, 46), n: 0, g: 0, gt: 3, gx: 80, gy: 24 });
    sky(k, ['#4c9ce4', '#94ccf0', '#fcefcc'], ['#5a4c9c', '#d06c8c', '#ffc684'], ['#1a2460', '#344488', '#6078b0'], HY); stars(k, 0, 44, 40, 81); moon(k, 20, 30, 4); sun(k, 18, 43 - Math.round(k.dayF * 70), 4);
    /* thunderhead: boiling tower, flared neck, flat anvil dragged downwind, dark level base */
    if (!S.T) { var r = rng(64); S.T = heap(r, 66, 39, 10, function (f) { return 8 * (1 - f * 0.5); }, 4.6, 4).concat(heap(r, 96, 39, 17, function (f) { return 9 - f * 4; }, 6, 5), heap(r, 84, 39, 28, function (f) { return f < 0.45 ? 14 - f * 14 : 7.7 + (f - 0.45) * 5; }, 7, 6), heap(r, 74, 40, 18, function (f) { return 7 * (1 - f * 0.4); }, 5.6, 4.8)); }
    if (S.n++ % 8 === 0) {
      render(S.m, S.T.map(function (d, i) { var g = Math.sin(t * 0.2 + i * 1.7); return [d[0] + Math.sin(t * 0.12 + i) * 0.6, d[1] - g * 0.8, d[2] + g * 0.5, d[3], -Math.max(0, d[1] - 12) * 0.012 - (d[0] - 80) * 0.007]; }), -0.7, 0.1);
      var V = S.m.v, A = S.m.a, th, yb, a, e, f, X;
      /* anvil: level ice sheet, short upwind lip, long downwind sweep off the right edge; it sits behind the tower top */
      for (x = 30; x < W; x++) { X = x - 84; th = X < 0 ? 14 * Math.pow(clamp(1 + X / 50, 0, 1), 1.5) : 14 * Math.pow(clamp(1 - X / 66, 0, 1), 1.1); yb = 4 + th + (N1(x * 0.16 + 9) - 0.5) * Math.min(3, th * 0.4);
        for (y = 0; y < 20; y++) { i = y * W + x; if (y < 3) { A[i] = 0; continue; } a = clamp(yb - y + 0.5, 0, 1) * (y < 4 ? 0.55 : 1) * clamp((x - 36) / 10, 0, 1); if (a <= 0) continue; f = (y - 2) / Math.max(2, yb - 2); e = 0.98 - f * 0.68 - Math.max(0, X) * 0.0035 + (N1(x * 0.05 + y * 0.9 + 20) - 0.5) * 0.16; var front = A[i] * clamp((y - 8) / 6, 0, 1); V[i] = e * (1 - front) + V[i] * front; A[i] = Math.max(a, front); } }
      /* level, slightly ragged base in deep shadow */
      for (x = 44; x < 116; x++) { yb = 40 + Math.round((N1(x * 0.22) - 0.5) * 2.6); for (y = 33; y < 46; y++) { i = y * W + x; if (y > yb) A[i] = 0; else V[i] = Math.min(V[i], 0.62 - (y - 33) * 0.075 + (V[i] - 0.4) * 0.3); } }
      rim(S.m, -1, 86);
    }
    /* rain shaft: slanted, dense in the middle, fading before the ground */
    var rc = gr(k, '#66749e', '#6c4684', '#26305e', 0), sl = 0.45 + k.wf * 0.6; for (y = 38; y < HY + 1; y++) for (x = 64; x < 108; x++) { var u = Math.abs(x - 86) / 20; if (u >= 1) continue; px(x - Math.round((y - 41) * sl), y, rc, (1 - u * u) * (0.5 + 0.5 * N1(x * 0.45 - k.dr * 0.12)) * (0.9 - (y - 41) * 0.035) * k.fair * (0.75 + 0.5 * N1(y * 0.5 - t * 5 + x * 0.6))); }
    blit(S.m, 0, 0, cramp(k, ['#4e4a86', '#6c68a4', '#9a94c6', '#d6cce4', '#fff2da'], ['#3e2c70', '#643e88', '#a85c94', '#f29a88', '#ffe2a4'], ['#1c2456', '#2e3974', '#4c5c9e', '#8496d2', '#ccd8fa'], 0.35), k.fair);
    /* glow swelling inside the tower: ease in, ease out, about two seconds */
    S.gt -= k.dt * (k.storm ? 2.2 : 1); if (S.gt < 0) { S.gt = 5 + Math.random() * 5; S.g = 1; S.gx = 77 + Math.random() * 15; S.gy = 19 + Math.random() * 13; }
    S.g = Math.max(0, S.g - k.dt * 0.5); var ga = Math.sin(S.g * PI) * (0.45 + 0.25 * k.nightF); ga *= k.fair; if (ga > 0.02) for (y = 4; y < 42; y++) for (x = 50; x < 112; x++) { var dd = Math.sqrt((x - S.gx) * (x - S.gx) + (y - S.gy) * (y - S.gy)) / 17; if (dd < 1) px(x, y, '#ffe6ff', ga * (1 - dd) * S.m.a[y * W + x]); }
    wsky(k, 'sp', 66, 52, 10);
    /* wide pale plain, wind running through it in long bands */
    S.w = (S.w || 0) + k.dt * (0.36 + k.wf * 1.1); var pH = gr(k, '#fffbd0', '#ffe0a0', '#90a8d4', 0.9);
    var p1 = gr(k, '#fbeeb0', '#ffc486', '#7088b8', 0.9), p2 = gr(k, '#c4e09c', '#d88078', '#46689a', 0.8), p3 = gr(k, '#84c494', '#94587e', '#30507e', 0.65);
    for (y = HY; y < H; y++) { var f = (y - HY) / (H - HY); row(y, f < 0.5 ? mix(p1, p2, f * 2) : mix(p2, p3, f * 2 - 1)); for (x = 0; x < W; x++) { var v = N1((x - 64) / (0.35 + f) * 0.045 + 30 - S.w + f * 2.6); if (v > 0.55) px(x, y, pH, Math.min(0.85, (v - 0.55) * 6)); else if (v < 0.4) px(x, y, p3, Math.min(0.6, (0.4 - v) * 4)); } }
    for (x = 40; x < 104; x++) vl(x, HY, 2, p3, 0.45 * (1 - Math.abs(x - 72) / 32));
    /* road sweeping in from the lower right to the farm */
    var rd = gr(k, '#fff8e0', '#ffdcb0', '#94a4d8', 0.5); for (y = 54; y < H; y++) { f = (y - 54) / 10; var w0 = 1 + f * 4.5, cx = 41 + Math.pow(f, 0.9) * 27 + Math.sin(f * 3.4) * 3; hl(Math.round(cx - w0), y, Math.max(2, Math.round(w0 * 2)), rd); }
    /* a long freight crosses the horizon, waits out of sight, comes back the other way; not in a storm */
    S.tr = ((S.tr === undefined ? 30 : S.tr) + k.dt * 9) % 420; var tf = S.tr < 210, tx = tf ? S.tr - 10 : 410 - S.tr, tn = 1 - k.sm; if (tn > 0.3) for (i = 0; i < 9; i++) { x = Math.round(tx - (tf ? 1 : -1) * i * 9); if (x < -9 || x > W) continue; var cq = i === 0 ? ['#ffb830', '#ffa848', '#b8a888'] : [['#d8503c', '#a84058', '#6a5498'], ['#3c78c0', '#6a4a94', '#4458a4'], ['#48a088', '#7c5484', '#3c6c94']][i % 3]; rect(x, HY - 3 - (i ? 0 : 1), 8, i ? 4 : 5, gr(k, cq[0], cq[1], cq[2], 0.1), tn); hl(x, HY - 3 - (i ? 0 : 1), 8, gr(k, '#fff0d8', '#ffd0a8', '#a0acdc', 0.8), 0.45 * tn); if (!i && k.dayF < 0.9 || !i && k.lights) { px(tf ? x + 7 : x, HY - 2, '#fff0b0'); halo(tf ? x + 8 : x - 1, HY - 2, 5, '#ffd070', 0.5); } }
    /* farm, clear of the rain */
    var br = gr(k, '#e8503c', '#a84460', '#5a5496', 0), rf = gr(k, '#fff4e4', '#ffc8a0', '#8896d4', 0.8); rect(34, HY - 5, 10, 7, br); for (i = 0; i < 4; i++) hl(33 + i, HY - 6 - i, 12 - i * 2, rf); rect(29, HY - 9, 3, 11, gr(k, '#e8eef8', '#e0a0a0', '#7484c4', 0)); hl(29, HY - 10, 3, br); disc(24, HY - 2, 3, gr(k, '#4aa088', '#6a4478', '#2a4a78', 0.4)); disc(48, HY - 1, 2, gr(k, '#4aa088', '#6a4478', '#2a4a78', 0.4));
    rect(37, HY - 2, 4, 4, k.lights ? '#ffd868' : gr(k, '#8a4a68', '#6a3860', '#3a4080', 0)); if (k.lights) { halo(39, HY - 1, 11, '#ffa040', 0.6 * (1 - k.dayF * 0.55)); hl(35, HY + 3, 9, '#ffc870', 0.4); }
    haze(k, HY - 2, 6, 0.6); precip(k, HY + 1, 63);
  } });

/* ---------- 9 Cliff Monastery ---------- */
W3.add({ id: 'cliffmonastery', name: 'Cliff Monastery', how: 'Rivers of cloud pour past the pillar, faster and higher in bad weather; a supply basket rides its rope; birds circle in fair weather; windows and bridge lamps glow with the lights',
  ev: [
    { id: 'eagle', mean: 500, dur: 20, noNight: true, ok: function (q) { return !q.storm; }, draw: function (e, q) { var an = e.p * TAU * 1.6, x = Math.round(15 + Math.cos(an) * 10), y = Math.round(27 + Math.sin(an) * 4 - e.p * 3), a = env(e.p, 0.08, 0.9), s = q.dusk ? '#5a3068' : '#6a5080', d = Math.sin(e.tt * 0.9) > 0 ? 1 : 0; er(x - 1, y, 3, 1, s, a); er(x - 4, y - d, 3, 1, s, a); er(x + 2, y - d, 3, 1, s, a); ep(x - 5, y - d - 1, s, a); ep(x + 5, y - d - 1, s, a); ep(x, y + 1, s, a); } },
    { id: 'lanterns', mean: 700, dur: 24, night: true, ok: function (q) { return !q.day && !q.rain && !q.snow; }, start: function (e) { e.s = []; for (var i = 0; i < 8; i++) e.s.push([rR(-6, 8), i * 0.06, rR(0, 6)]); }, draw: function (e) { e.s.forEach(function (s) { var p = clamp((e.p - s[1]) / 0.58, 0, 1); if (p <= 0 || p >= 1) return; var x = Math.round(72 + s[0] - p * 26 + Math.sin(p * 6 + s[2]) * 2), y = Math.round(20 - p * 18), a = env(p, 0.1, 0.65); ehalo(x + 1, y + 1, 4, '#ff9a40', a * 0.5); er(x, y, 2, 3, '#ffd880', a); }); } }
  ],
  draw: function (c, o) {
    var k = setup(c, o), t = k.t, x, y, i, j;
    sky(k, ['#3c90e4', '#8cc8f4', '#f4f0e4'], ['#443e98', '#b8568e', '#ffa67c'], ['#161f58', '#263478', '#4c5ca0'], 60); stars(k, 0, 40, 46, 91); moon(k, 48, 24, 4); sun(k, 46, 38 - Math.round(k.dayF * 60), 4);
    blit(cirrus('cm', 2.1, 180, 20, 0.5, 0.6), -26 + Math.sin(k.dr * 0.01) * 20, 16, wisp(cramp(k), k), 0.7 * k.fair); wsky(k, 'mo', 71, 52, 8);
    /* snow range behind */
    var PK = [[8, 24, 0.9], [34, 17, 0.75], [58, 22, 0.95], [108, 27, 0.8], [130, 20, 0.7]], m1 = gr(k, '#a8c4ec', '#b06aa0', '#3e4e94', 0.2), m2 = gr(k, '#7ea2dc', '#84508e', '#303e82', 0.1), m3 = gr(k, '#ffffff', '#ffc4a4', '#8c9cda', 0);
    for (x = 0; x < W; x++) { var f = peaksH(PK, x), h = Math.round(f[0] + N1(x * 0.4) * 2.4 - 1.2), pk = PK[f[1]], lit = x + (N1(x * 0.5 + 9) - 0.5) * 3 < pk[0]; if (h > 0) for (j = 0; j < h; j++) { y = 58 - 6 - h + j; px(x, y, j < 4 + (h > 14 ? N1(x * 0.6) * 6 : 0) && h > 10 ? (lit ? m3 : mix(m3, m2, 0.5)) : lit ? m1 : m2); } }
    /* streams: long flat ribbons */
    var str = [[3, 13, 0.2], [4, 15, 0.45], [5, 17, 0.8]].map(function (q, n) { return bk('cmst' + n, function () { var r = rng(300 + n), D = [], w = 210, i; for (i = 0; i < 26; i++) { var u = r(); D.push([r() * w, 4 + u * (q[1] - 6), (6 + r() * 11) * (0.6 + n * 0.25), q[0] * (0.7 + r() * 0.5)]); } if (n === 2) for (i = 0; i < w; i += 9) D.push([i + r() * 5, 5.5 + N1(i * 0.07) * 4, 9 + r() * 4, 4 + r(), -0.06], [i + r() * 6, 10 + r() * 2, 9, 3.6, -0.1]); D.sort(function (a, b) { return a[1] - b[1]; }); for (i = 0; i < w; i += 8) D.push([i, q[1] + 2, 10, 5 + N1(i * 0.09 + n * 9) * 3]); return rim(render(mkm(w, q[1]), wrapD(D, w), -0.55, 0.2), -1); }); });
    var R = gloom(cramp(k), k), Rf = R.map(function (q) { return mix(q, k.hz, 0.35); });
    blit(str[0], k.dr * 0.9, 43 - Math.round(k.sm * 3), Rf, 1, true); for (y = 55; y < H; y++) row(y, Rf[10]);
    var r1 = gr(k, '#f4cca8', '#ffa882', '#7c88cc', 0.25), r2 = gr(k, '#d89a8e', '#b05e7c', '#505c9e', 0.12), r3 = gr(k, '#a06c94', '#6c3c78', '#343f80', 0), gn = gr(k, '#6cb868', '#a8607c', '#3a6a8c', 0.8);
    function pillar(cx, top, w0, sd) { for (y = top; y < H; y++) { var d = y - top, w = w0 + Math.floor(d / 9) * 1 + Math.round(N1(d * 0.22 + sd) * 1.6 - 0.8), x0 = cx - w; for (i = 0; i <= w * 2; i++) { var u = i / (w * 2), cr = N1(i * 0.42 + sd * 3 + d * 0.03), q = u + (cr - 0.5) * 0.5; px(x0 + i, y, q < 0.33 ? r1 : q < 0.68 ? r2 : r3); } } }
    pillar(37, 35, 5, 5); hl(31, 34, 13, gn); hl(32, 33, 11, gn);
    pillar(83, 28, 13, 2); disc(70, 29, 2, gn); disc(97, 30, 2, gn);
    /* zigzag stair: pale treads over a shadow line, flights widening as they drop */
    var st1 = gr(k, '#fff4e0', '#ffe4bc', '#b4c0f4', 0.2), st2 = gr(k, '#8a5488', '#5a2f68', '#2a3470', 0), zx = [83, 91, 76, 92, 75, 93], zy = [30, 34, 39, 44, 49, 54]; for (i = 0; i < 5; i++) { var n0 = Math.abs(zx[i + 1] - zx[i]), dr = zx[i + 1] > zx[i] ? 1 : -1; for (j = 0; j <= n0; j++) { x = zx[i] + j * dr; y = Math.round(lerp(zy[i], zy[i + 1], j / n0)); px(x, y + 1, st2); px(x, y, st1); } rect(zx[i + 1] - 1, zy[i + 1], 3, 1, st1); }
    /* slender arched bridge to the hermit's rock */
    for (x = 42; x < 71; x++) { var bu = (x - 56) / 14, dk = 34 - Math.round((1 - bu * bu) * 1.6), ar = Math.round(36 + 7 * bu * bu); vl(x, dk, 2, r1); px(x, dk, st1); px(x, dk + 2, r3); vl(x, ar - 1, 2, r2); if ((x - 42) % 5 === 0 && ar > dk + 3) vl(x, dk + 2, ar - dk - 2, r2); }
    blit(str[1], 40 + k.dr * 1.7, 50 - Math.round(k.rn + k.sm * 3 + Math.sin(t * 0.35) * 1.4), R.map(function (q) { return mix(q, k.hz, 0.12); }), 0.97, true);
    /* monastery: stepped white blocks, terracotta eaves, golden finial */
    var w1 = gr(k, '#ffffff', '#ffe0c4', '#a2b0ea', 0), w2 = gr(k, '#bccdee', '#c488ac', '#6070b8', 0), rr = gr(k, '#d8503c', '#a83c5c', '#6a549c', 0), rl = gr(k, '#ff8a5c', '#f07a68', '#8a74b8', 0), gd = gr(k, '#ffd040', '#ffd070', '#c8c090', 0), wd = k.lights ? '#ffd468' : gr(k, '#7a6498', '#6a3c70', '#38437e', 0);
    function blk(x, y, w, h, rw) { rect(x, y, w, h, w1); rect(x + w - Math.max(2, Math.round(w * 0.28)), y, Math.max(2, Math.round(w * 0.28)), h, w2); hl(x - 1, y - 1, w + 2, rr); hl(x, y - 2, w, k.sa > 0.4 ? k.gS : rl); for (var i = 2; i < w - 2; i += 3) rect(x + i, y + 2, 1 + (rw || 0), 2, wd); }
    rect(82, 20, 5, 6, w2); blk(72, 20, 11, 9); blk(86, 21, 10, 8); blk(77, 13, 12, 8, 1); blk(80, 7, 6, 5); hl(81, 4, 4, rr); hl(82, 3, 2, rl); rect(82, 1, 2, 2, gd); rect(81, 24, 5, 6, w2); rect(82, 26, 3, 4, rr);
    if (k.lights) { var la = 1 - k.dayF * 0.6; halo(77, 23, 9, '#ff9a40', 0.32 * la); halo(83, 16, 9, '#ff9a40', 0.32 * la); halo(91, 24, 8, '#ff9a40', 0.28 * la); }
    blk(33, 27, 9, 6); hl(34, 24, 7, rr); hl(35, 23, 5, rl); rect(37, 21, 1, 2, gd); disc(31, 32, 1, gn);
    if (k.lights) { halo(37, 30, 7, '#ff9a40', 0.32 * (1 - k.dayF * 0.6)); [49, 63].forEach(function (x) { px(x, 31, '#ffe09a'); halo(x, 31, 4, '#ff9a40', 0.5 * (1 - k.dayF * 0.6)); }); }
    var ba = k.dayF > 0.05 || k.duskF > 0.5 ? (1 - k.cv) * k.sunA : 0; if (ba > 0.05) for (i = 0; i < 4; i++) { var an = t * 0.22 + i * 1.45, bx = Math.round(55 + Math.cos(an) * (11 + i * 1.5)), by = Math.round(19 + Math.sin(an) * 4 - i), wu = Math.sin(t * 3.2 + i * 2) > 0 ? -1 : 0, bc = gr(k, '#5a5490', '#4a2860', '#2a3470', 0); rect(bx, by, 1, 1, bc, ba); rect(bx - 2, by + wu, 2, 1, bc, ba); rect(bx + 1, by + wu, 2, 1, bc, ba); }
    /* supply basket on its long rope, up and down the shaded face; parked at the top in a storm */
    var L0 = (t * 0.045) % 1, lp = L0 < 0.42 ? smooth01(L0, 0, 0.42) : L0 < 0.5 ? 1 : L0 < 0.92 ? 1 - smooth01(L0, 0.5, 0.92) : 0; lp *= 1 - k.sm; var by0 = Math.round(33 + lp * 22), rq = gr(k, '#fff0d4', '#ffdcb0', '#b8c0f0', 0); hl(96, 26, 8, rr); hl(96, 27, 6, r3); vl(102, 27, by0 - 27, rq); rect(100, by0, 5, 4, gr(k, '#f0a83c', '#f09048', '#a88878', 0.1)); hl(100, by0, 5, rl); px(101, by0 - 1, rq); px(103, by0 - 1, rq); if (k.lights) { px(102, by0 + 1, '#ffe8a0'); halo(102, by0 + 1, 4, '#ff9a40', 0.4 * (1 - k.dayF * 0.6)); }
    blit(str[2], 90 + k.dr * 2.8, 55 - Math.round(k.sm * 3 + Math.sin(t * 0.5 + 1) * 1.2), R, 0.97, true);
    haze(k, 46, 8, 0.4 * 2); precip(k, 44, 63);
  } });

/* ---------- 10 Sea of Clouds ---------- */
var WHALE = ['............hhhhhhhh........', 'b..b.....hhhhbbbbbhhhhh.....', 'bbbb...hhbbbbbbbbbbbbbbhh...', '.bbb.hbbbbbbbbbbbbbbbbbbbbh.', '..bbbbbbbbbbbbbbbbbbbbebbbbb', '...bbbbbbbbbbbbbbbbbbbbbbbbb', '.....bbbbbbbbbbbbbbwwwwwwwww', '........wwwwwbbbwwwwwwwwwww.', '...........wwwbbbwwwwwww....', '...............bbb..........', '................bbb.........'];
W3.add({ id: 'seaofclouds', name: 'Sea of Clouds', how: 'Cloud surf rolls past island peaks; in rain and storm the deck climbs the slopes, darkens and glows softly from below; a summit hut lights up',
  ev: [
    { id: 'whale', mean: 1200, dur: 16, night: true, ok: function (q) { return !q.storm; }, draw: function (e, q, c) { c.st.socw = e.p; } },
    { id: 'jet', mean: 600, dur: 30, night: true, draw: function (e, q) { var x = 94 - e.p * 70, y = 8 + e.p * 16, i, a = env(e.p, 0.08, 0.85), w = q.night ? '#a8b4ec' : q.dusk ? '#ffe0b0' : '#ffffff'; for (i = 3; i < 34; i++) if (x + i < 95) er(x + i, y - i * 0.23, 1, i > 12 ? 2 : 1, w, a * 0.75 * (1 - i / 34)); er(x, y, 3, 1, '#ffffff', a); } }
  ],
  draw: function (c, o) {
    var k = setup(c, o), t = k.t, x, y, i, n, HY = 27, S = c.st.sc || (c.st.sc = { p: 0 }); S.p += k.dt * (0.85 + k.wf * 1.3); var rise = k.rn * 3 + k.sm * 4;
    sky(k, ['#1c62cc', '#4a9cf0', '#d4f0fc'], ['#3c3c9c', '#d45c8e', '#ffcc7c'], ['#121a52', '#222f78', '#5264b0'], HY + 4); stars(k, 0, HY, 60, 101); sun(k, 40, HY - 1 - Math.round(k.dayF * 40), 6, '#fff0b0'); moon(k, 40, 17 + 4, 5);
    blit(cirrus('so', 6.3, 200, 14, 0.52, 0.5), -30 + Math.sin(k.dr * 0.007) * 24, 9, wisp(cramp(k), k), 0.55 * k.fair); wsky(k, 'so', 91, 31, 5);
    var R = cramp(k, ['#4878d4', '#76a4ec', '#acccf8', '#f2f8ff', '#fffaf0']), RW = [[29, 1.8, 7, 0.4, 0.5], [32, 2.6, 8, 0.6, 0.36], [36, 3.8, 11, 0.9, 0.22], [41, 5.4, 14, 1.3, 0.1], [48, 7.6, 18, 1.8, 0], [56, 10, 22, 2.4, 0]];
    var P1 = [gr(k, '#d8c4dc', '#ffa480', '#7482c4', 0.5), gr(k, '#8c8cc8', '#8a4c88', '#3c4a90', 0.2), gr(k, '#ffffff', '#ffe0b8', '#c0ccf8', 0)];
    P1.push(gr(k, '#a8bcf0', '#c87a9c', '#7080c8', 0));
    function peak(cx, by, h, sl, far) { for (var j = 0; j < h; j++) { var wl = j * sl + N1(j * 0.6 + cx) * 2.4, wr = j * sl * 1.15 + N1(j * 0.5 + cx + 40) * 2.4, y = by - h + j, sp = N1(j * 0.22 + cx + 9) * 5 - 2.5 + j * 0.1; for (var i = -Math.round(wl); i <= Math.round(wr); i++) { var lit = i < sp, fr = N1((i - sp) * 0.32 - j * (lit ? -0.1 : 0.1) + cx * 3), cap = j < h * 0.26 + fr * h * 0.5, q = cap ? P1[lit ? 0 : 1] : 0; q = cap ? (lit ? P1[2] : P1[3]) : (lit ? P1[0] : P1[1]); px(cx + i, y, far ? mix(q, k.hz, far) : q); } } }
    for (n = 0; n < 6; n++) {
      var q = RW[n];
      if (n === 1) { peak(20, 34, 11, 0.9, 0.42); peak(58, 34, 7, 1.1, 0.48); } if (n === 2) peak(114, 40, 17, 0.75, 0.25);
      if (n === 3) { peak(82, 48, 33, 0.72, 0); var hr = Math.round(rise * 0.6), hq = 68 + Math.round(rise * 0.45); if (k.lights) { halo(hq + 2, 36 - hr, 7, '#ff9a40', 0.6 * (1 - k.dayF * 0.6)); } rect(hq, 35 - hr, 4, 3, k.lights ? '#ffd868' : gr(k, '#ffffff', '#ffd8b0', '#8a98d8', 0)); hl(hq - 1, 34 - hr, 6, gr(k, '#e8503c', '#8a3c60', '#4a4a8c', 0.3)); hl(hq, 33 - hr, 4, gr(k, '#e8503c', '#8a3c60', '#4a4a8c', 0.6)); }
      if (n === 4 && c.st.socw !== undefined) { var wp = c.st.socw; c.st.socw = undefined; var wx0 = 24 + wp * 34, wy = 52 - Math.sin(wp * PI) * 19, wa = Math.cos(wp * PI) * 0.75, wq = { b: gr(k, '#3c70cc', '#7a4490', '#38489c', 0), h: gr(k, '#6c9ee8', '#c0689a', '#6a7cd0', 0), w: gr(k, '#a4c6f6', '#f0a890', '#98a8ec', 0), e: gr(k, '#1c3c80', '#3c2058', '#161e50', 0) };
        WHALE.forEach(function (rw, b) { for (var a = 0; a < rw.length; a++) { var ch = rw.charAt(a); if (ch !== '.') { var u = a - 14; px(wx0 + u, Math.round(wy + b - 5 - u * wa + u * u * 0.012 * (1 - wa * wa)), wq[ch]); } } }); }
      var m = bk('soc' + n, function () { var r = rng(500 + n), D = [], w = 190, j, i, s = q[1]; for (j = 0; j < 3; j++) for (i = 0; i < w; i += s * 1.25) D.push([i + r() * s, s * 1.1 + j * s * 0.85 + r() * s * 0.5 - (j ? 0 : N1(i / s * 0.3 + n * 20) * s * 0.7), s * (0.9 + r() * 0.5), s * (0.6 + r() * 0.3), -0.1]); return rim(render(mkm(w, q[2] + 8), wrapD(D, w), -0.55, 0.28), -1); });
      var mr = gloom(R, k).map(function (v) { return mix(v, k.hz, q[4]); }), ph = S.p * (0.42 + n * 0.04) + n * 1.3, am = (0.8 + n * 0.42) * (0.8 + k.wf + k.sm * 0.5);
      for (y = q[0] + 2 - Math.round(rise * n / 5); y < H && n < 5; y++) row(y, mr[8]);
      blit(m, S.p * q[3] * 1.4 + n * 31, q[0] - 3 + Math.round(Math.sin(ph) * am - rise * n / 5), mr, 1, true);
      if (k.fl > 0 && n > 1 && n < 5) halo(Math.round(k.gx), q[0] + 8, 22, '#e0d0ff', k.fl * 0.3);
    }
    haze(k, HY + 2, 5, 0.4 * 2); precip(k, 34, 63);
  } });
