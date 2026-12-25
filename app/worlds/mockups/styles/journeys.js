/* Journeys: ten slow-travel worlds. Scenery is generated from hashed slot indices, so it is endless. */

(function (Math) { /* Math as a local: global lookups are slow in the sim's vm context */
/* ---------- fast local versions of the drawing primitives (same behaviour) ---------- */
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
  x = Math.floor(x); y = Math.floor(y);
  if (x < clip.x0 || x >= clip.x1 || y < clip.y0 || y >= clip.y1) return;
  if (typeof c === 'string') c = C(c);
  var i = (y * W + x) * 3;
  if (a === undefined || a >= 1) { fb[i] = c[0]; fb[i + 1] = c[1]; fb[i + 2] = c[2]; }
  else if (a > 0) { fb[i] = fb[i] + (c[0] - fb[i]) * a + 0.5; fb[i + 1] = fb[i + 1] + (c[1] - fb[i + 1]) * a + 0.5; fb[i + 2] = fb[i + 2] + (c[2] - fb[i + 2]) * a + 0.5; }
}
function addpx(x, y, c, a) { x = Math.floor(x); y = Math.floor(y); if (x < clip.x0 || x >= clip.x1 || y < clip.y0 || y >= clip.y1) return; if (typeof c === 'string') c = C(c); var i = (y * W + x) * 3; fb[i] = Math.min(255, fb[i] + c[0] * a); fb[i + 1] = Math.min(255, fb[i + 1] + c[1] * a); fb[i + 2] = Math.min(255, fb[i + 2] + c[2] * a); }
function hl(x, y, w, c, a) { rect(x, y, w, 1, c, a); }
function vl(x, y, h, c, a) { rect(x, y, 1, h, c, a); }
function disc(cx, cy, r, c, a) { var rr = r * r + r * 0.6, j, i; for (j = -r; j <= r; j++) { i = r; while (i * i + j * j > rr) i--; rect(cx - i, cy + j, i * 2 + 1, 1, c, a); } }
function halo(cx, cy, r, col, a) {
  col = C(col); var i, j, d, x, y, p, r2 = r * r;
  for (j = -r; j <= r; j++) { y = cy + j; if (y < clip.y0 || y >= clip.y1) continue; for (i = -r; i <= r; i++) { x = cx + i; d = i * i + j * j; if (d > r2 || x < clip.x0 || x >= clip.x1) continue; d = a * (1 - Math.sqrt(d) / r); p = (y * W + x) * 3; fb[p] = Math.min(255, fb[p] + col[0] * d); fb[p + 1] = Math.min(255, fb[p + 1] + col[1] * d); fb[p + 2] = Math.min(255, fb[p + 2] + col[2] * d); } }
}

/* ---------- shared helpers ---------- */
function own(c, key, init) { return c.st[key] || (c.st[key] = init()); }
/* time-of-day mix without weather */
function tm(k, d, u, n) { return k.el >= 0.12 ? mix(u, d, clamp((k.el - 0.12) / 0.45, 0, 1)) : mix(n, u, clamp((k.el + 0.3) / 0.42, 0, 1)); }
/* shared context plus eased weather: C overcast, R rain, T storm, N snow (0-1), soft lightning, overcast sky ramp */
function jwk(c, o) {
  var k = wk(c, o), s = c.st.jwx, e, q = { C: k.cloudy ? 1 : 0, R: k.rain ? 1 : 0, T: k.storm ? 1 : 0, N: k.snow ? 1 : 0 }, i;
  if (!s) s = c.st.jwx = { C: q.C, R: q.R, T: q.T, N: q.N, fl: 0, w: 0 };
  e = 1 - Math.exp(-k.dt * 0.9);
  for (i in q) { s[i] += (q[i] - s[i]) * e; if (Math.abs(s[i] - q[i]) < 0.004) s[i] = q[i]; k[i] = s[i]; }
  s.fl += (k.fl - s.fl) * (1 - Math.exp(-k.dt * (k.fl > s.fl ? 9 : 1.6))); k.fl = s.fl;
  s.w += k.dt * (0.9 + k.wf * 0.8); k.gust = Math.sin(s.w) * 0.6 + Math.sin(s.w * 0.43 + 1) * 0.4;
  k.ovA = ramp(k, ['#8b96b0', '#6c6488', '#262e54'], ['#65718e', '#574f78', '#1e2648'], ['#4a5270', '#40395f', '#181e3e'], ['#a9b5ca', '#85799c', '#323c66']);
  k.ovB = ramp(k, ['#ccd2de', '#cfa0a8', '#465080'], ['#a3aec0', '#9c7c98', '#363f6a'], ['#7c879e', '#6e5c82', '#2a3259'], ['#e2e7f0', '#d8b4bc', '#5a659a']);
  return k;
}
function ramp(k, cl, ra, st, sn) { function f(q) { return tm(k, q[0], q[1], q[2]); } return mix(mix(mix(f(cl), f(sn), k.N), f(ra), k.R), f(st), k.T); }
/* colour for day / dusk / night, cross-faded, then cooled and flattened by weather */
function tc(k, d, u, n, keep) {
  var c = tm(k, d, u, n), m = keep ? 0.35 : 1, g = (k.C * 0.18 + k.R * 0.13 + k.T * 0.15) * m, l;
  if (g > 0.004) { l = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15; c = mix(c, k.dust ? [Math.min(255, l * 1.12), l * 0.86, l * 0.68] : [l * 0.88, l * 0.95, Math.min(255, l * 1.04 + 8)], g); c = scl(c, 1 - (k.C * 0.05 + k.R * 0.09 + k.T * 0.13) * m); }
  if (k.fl > 0.01 && !keep) c = mix(c, '#c8d4ff', k.fl * 0.14);
  return c;
}
/* heavy layered cloud ceiling, lit from below, drifting at three speeds */
function ceiling(k, yb, off) {
  if (k.C < 0.02) return;
  var L, x, j, i, A = k.C, day = clamp((k.el + 0.2) / 0.5, 0, 1);
  for (L = 2; L >= 0; L--) {
    var amp = [8, 6.5, 5][L] * (1 + k.T * 0.7), sp = [37, 27, 19][L], base = yb * [0.44, 0.74, 1][L] + k.T * 2, o2 = Math.floor(off * [1, 0.62, 0.34][L]), body = mix(k.ovA, k.ovB, [0.02, 0.24, 0.48][L]), rim = mix(body, k.ovB, 0.42), sh = scl(body, 0.93);
    if (day < 0.9) rim = mix(rim, '#c89ab8', (1 - day) * 0.18);
    for (x = 0; x < W; x++) {
      var wx = x + o2, s0 = Math.floor(wx / sp), h = 0;
      for (j = s0 - 1; j <= s0 + 1; j++) { var r = sp * (0.55 + 0.4 * hsh(j * 2.1 + L * 17)), dx = (wx - (j + 0.5 + (hsh(j * 3.7 + L) - 0.5) * 0.6) * sp) / r; if (dx > -1 && dx < 1) { dx = Math.sqrt(1 - dx * dx) * (0.45 + 0.55 * hsh(j * 5.3 + L * 7)); if (dx > h) h = dx; } }
      var y = Math.round(base - amp + h * amp * 1.5); if (y < 1) continue;
      vl(x, 0, y, body, A); if (h > 0.62) { vl(x, y - 5, 3, sh, A); vl(x, y - 2, 2, rim, A); } else if (h > 0.35) vl(x, y - 1, 1, rim, A * 0.8);
    }
  }
  if (k.fl > 0.02) glow(k.s.lx, yb * 0.55, 20, '#a8b0ff', k.fl * 0.34);
}
/* one object colour, tinted for the hour */
function ob(k, col, keep) { return tc(k, col, scl(mix(col, '#c8506a', 0.26), 0.88), scl(mix(col, '#3c4c9c', 0.46), 0.66), keep); }
function lit(k) { var a = Math.max(k.lights ? clamp(1.15 - k.dayF, 0.45, 1) : 0, k.R * 0.5, k.T * 0.85); return a < 0.2 ? 0 : a; }
function n1(x, s) { var i = Math.floor(x), f = x - i; f = f * f * (3 - 2 * f); return lerp(hsh(i + s * 131), hsh(i + 1 + s * 131), f); }
function sky3(k, y0, y1, D, U, N, bands) {
  var a = [], i, b, n = D.length, tt, j;
  for (i = 0; i < n; i++) a.push(mix(tm(k, D[i], U[i], N[i]), mix(k.ovA, k.ovB, i / (n - 1)), k.C));
  bands = bands || Math.round((y1 - y0) / 2.5);
  for (b = 0; b < bands; b++) {
    tt = b / (bands - 1) * (n - 1); i = Math.min(n - 2, Math.floor(tt));
    var ya = y0 + Math.round(b * (y1 - y0) / bands), yb = y0 + Math.round((b + 1) * (y1 - y0) / bands), col = mix(a[i], a[i + 1], tt - i);
    for (j = ya; j < yb; j++) hl(0, j, W, col);
  }
  return a;
}
function veil(k) { return clamp(1 - k.C * 1.15, 0, 1); }
/* sun travels day->dusk position; moon has its own place */
function orb(k, dx, dy, ux, uy, nx, ny, r, noMoon) {
  var f = clamp((k.el - 0.12) / 0.5, 0, 1), x = Math.round(lerp(ux, dx, f)), y = Math.round(lerp(uy, dy, f) + Math.max(0, 0.1 - k.el) * 40), a = k.sunA * veil(k), low = 1 - f;
  if (a > 0.02) {
    disc(x, y, r + 6, '#fff0b0', 0.12 * a); disc(x, y, r + 3, '#ffe890', 0.22 * a);
    disc(x, y, r, mix('#fff2a8', '#ffc858', low), a);
  }
  if (!noMoon && k.sunA < 0.98) { a = (1 - k.sunA) * veil(k); disc(nx, ny, 9, '#8ea2f0', 0.1 * a); moonDisc(nx - 5, ny - 5, 10, 0.4, '#fbf3d4', '#34427e', a); }
  return [x, y];
}
function stars(k, y1, n, seed) { if (veil(k) < 0.03) return; var q = Object.create(k); q.storm = q.rain = q.snow = q.cloudy = false; wStars(q, 0, y1, n, seed, veil(k)); }
function slots(off, sp, seed, m, cb) {
  var i, a = Math.floor((off - m) / sp), b = Math.ceil((off + W + m) / sp);
  for (i = a; i <= b; i++) cb(i, Math.round((i + hsh(i * 1.7 + seed) * 0.6) * sp) - off, hsh(i * 3.1 + seed + 7));
}
function ridge(fn, off, yb, col, rim, rimH) {
  for (var x = 0; x < W; x++) { var y = Math.round(fn(x + off)); if (y < yb) vl(x, y, yb - y, col); if (rim) vl(x, y, rimH || 1, rim); }
}
/* billowing cloud bank: overlapping round heads, lit rim, body, shaded skirt */
function bank(off, base, amp, sp, seed, top, body, shade, yb) {
  var x, i, j, wx, h, best, dx, r, cx, y, d;
  for (x = 0; x < W; x++) {
    wx = x + off; i = Math.floor(wx / sp); h = 0; best = 0;
    for (j = i - 2; j <= i + 2; j++) {
      r = amp * (0.45 + 0.75 * hsh(j * 2.3 + seed)); cx = (j + 0.5 + (hsh(j + seed * 3) - 0.5) * 0.7) * sp; dx = (wx - cx) / (r * 1.25);
      if (dx > -1 && dx < 1) { d = r * Math.sqrt(1 - dx * dx); if (d > h) { h = d; best = dx; } }
    }
    y = Math.round(base - h); if (y >= yb) continue;
    d = Math.max(1, Math.round(1.6 + h * 0.22 * (1 - best))); 
    vl(x, y, d, top); 
    r = Math.round(base - h * 0.42 + best * 2); if (r < y + d) r = y + d;
    vl(x, y + d, Math.max(0, Math.min(yb, r) - y - d), body); vl(x, r, Math.max(0, yb - r), shade);
  }
}
/* rain: long parallel streaks, bright near ones over dim far ones, landing between ya and y1; snow: slow soft flakes */
function fall(k, S, y1, drift, ya) {
  var a = S.pr || (S.pr = []), f = S.ps || (S.ps = []), z = S.sp || (S.sp = []), n = Math.round(k.R * 84 + k.T * 40), m = Math.round(k.N * 64), i, j, q, dir = drift < 0 ? -1 : 1, sl = dir * (0.12 + k.wf * 0.35 + Math.abs(drift || 0) * 0.02 + k.T * 0.22), v = 88 + k.T * 26, c1 = tm(k, '#ffffff', '#ffeef0', '#c4d4f8'), c2 = tm(k, '#dcebfa', '#dcc8e0', '#8094cc'), len, x, y, s0 = ya === undefined;
  if (s0) ya = y1 - 12;
  while (a.length < n) a.push({ x: rR(0, W), y: rR(-6, y1), n: a.length % 5 < 3 ? 1 : 0, e: rR(ya, y1) });
  if (a.length > n) a.length = n;
  for (i = 0; i < n; i++) {
    q = a[i]; q.y += v * (q.n ? 1 : 0.72) * k.dt; q.x += v * (q.n ? 1 : 0.72) * sl * k.dt;
    if (q.y > q.e) { if (q.n && !s0 && z.length < 15) z.push({ x: Math.round(q.x), y: Math.round(q.e), a: 0 }); q.y = -rR(1, 9); q.x = rR(0, W); q.e = rR(ya, y1); }
    q.x = ((q.x % W) + W) % W; len = q.n ? 5 : 3; x = Math.round(q.x); y = Math.round(q.y);
    for (j = 0; j < len; j++) px(x - Math.round(sl * j), y - j, q.n ? c1 : c2, (q.n ? 0.8 : 0.5) * (1 - j * 0.13));
  }
  for (i = z.length - 1; i >= 0; i--) { q = z[i]; q.a += k.dt; if (q.a > 0.32) { z.splice(i, 1); continue; } j = q.a < 0.14 ? 1 : 2; px(q.x - j, q.y - (j === 1 ? 1 : 0), c1, 0.55); px(q.x + j, q.y - (j === 1 ? 1 : 0), c1, 0.55); if (j === 1) px(q.x, q.y, c1, 0.45); }
  while (f.length < m) f.push({ x: rR(0, W), y: rR(-4, y1), v: rR(0.75, 1.25), ph: rR(0, 6), b: f.length % 4 === 0 });
  if (f.length > m) f.length = m;
  for (i = 0; i < m; i++) { q = f[i]; q.y += q.v * 9 * k.dt; q.x += (q.v * 9 * dir * (0.25 + k.wf) + (drift || 0) * 0.5) * k.dt; if (q.y > y1) { q.y = -3; q.x = rR(0, W); } q.x = ((q.x % W) + W) % W; x = q.x + Math.sin(k.t * 0.9 + q.ph) * 1.5; rect(x, q.y, q.b ? 2 : 1, q.b ? 2 : 1, '#ffffff', q.b ? 0.8 : 0.95); }
}
/* thunderhead: stacked heads with lit crowns and an anvil, glowing softly inside when lightning goes */
function tower(k, x, top, w, a, id) {
  var j, r, cx, cy, hi = mix(mix(k.ovA, k.ovB, 0.95), '#ffffff', 0.1), md = scl(k.ovA, 0.8), lo = scl(k.ovA, 0.62);
  for (var g = 0; g < 3; g++) { /* one silhouette: lit edge, dark body, darker folds */
    if (g < 2) { hl(x - w * 1.9 + g * 2, top - 1 + g, w * 3.6 - g * 3, g ? md : hi, a); hl(x - w * 1.5 + g, top + g, w * 3 - g * 2, g ? md : hi, a); rect(x - w * 1.1, top + 1 + g, w * 2.2, 3, md, a); rect(x - w * 0.75, top + 3, w * 1.5, 6, md, a); }
    for (j = 0; j < 9; j++) { r = Math.round(w * (0.5 + 0.06 * j + 0.22 * hsh(id * 9 + j))); cx = Math.round(x + (hsh(id * 5 + j) - 0.5) * w * 1.3 + Math.sin(k.t * 0.13 + j) * 1.2); cy = top + 4 + j * 5; if (g === 0) disc(cx, cy, r, hi, a); else if (g === 1) disc(cx + 1, cy + 1, r - 1, md, a); else if (j % 2) disc(cx + 2, cy + 3, Math.max(1, r - 4), lo, a * 0.45); }
  }
  glow(x, top + 17, 13, '#8c84e8', a * (0.2 + 0.08 * Math.sin(k.t * 0.5 + id * 2)));
  if (Math.abs(k.s.lx - x) < 40) glow(x, top + 15, 19, '#c0bcff', k.fl * 0.7);
}
/* water on a window: beads, swept runs and wandering rivulets */
function glass(k, S, x0, y0, x1, y1, dir, flat) {
  var a = S.gl || (S.gl = []), n = Math.round(k.R * 15 + k.T * 11), i, q, j, sl = (flat || 1) * (1 + k.T * 0.5), hi = tm(k, '#ffffff', '#ffe8e4', '#c8d8ff');
  if (k.R < 0.02) { a.length = 0; return; }
  for (i = 0; i < 34; i++) { var bx = x0 + 2 + hsh(i * 3.3) * (x1 - x0 - 4), by = y0 + 2 + hsh(i * 7.9) * (y1 - y0 - 4); if (hsh(i * 1.3) < k.R) { px(bx, by, hi, 0.55); px(bx, by + 1, '#5c7098', 0.3); } }
  while (a.length < n) a.push({ x: rR(x0, x1), y: rR(y0, y1), v: rR(13, 24), l: rI(6, 10) });
  if (a.length > n) a.length = n;
  for (i = 0; i < n; i++) {
    q = a[i]; q.y += q.v * k.dt / sl; q.x += dir * q.v * k.dt;
    if (q.y > y1 || q.x < x0 || q.x > x1) { q.x = dir < 0 ? rR(x0 + 12, x1 + 6) : rR(x0 - 6, x1 - 12); q.y = rR(y0, y1 - 6); q.v = rR(13, 24); }
    for (j = 0; j < q.l; j++) px(q.x - dir * j, q.y - j / sl, hi, j ? 0.55 - j * 0.045 : 0.9);
  }
  for (i = 0; i < 5; i++) { var rx = x0 + 8 + (i * 21 + Math.floor(k.t / 11 + i * 0.2) * 13) % Math.max(1, x1 - x0 - 14), p = (k.t / 11 + i * 0.2) % 1, ry = y0 + p * (y1 - y0 + 14); for (j = 0; j < 14; j++) { var yy = Math.floor(ry) - j; if (yy >= y0 && yy <= y1) px(rx + Math.round(Math.sin(yy * 0.33 + i) * 1.2), yy, hi, k.R * (j ? 0.42 - j * 0.025 : 0.85)); } }
}
/* rings on open water */
function rings(k, n, xf, y0, y1) { var i, m = Math.round(n * k.R), p, id, c = tm(k, '#ffffff', '#ffe0e4', '#a8b8ec'); for (i = 0; i < m; i++) { p = k.t * 0.9 + i * 0.37; id = Math.floor(p) * 19 + i; p -= Math.floor(p); var y = y0 + hsh(id * 1.3) * (y1 - y0), x = xf(hsh(id * 2.9), y), r = p * (2 + (y - y0) / (y1 - y0) * 4) + 1; ering(x, y, r, r * 0.4, c, 0.75 * (1 - p)); } }
/* wet ground mirrors what stands on it: column x, from y down */
function shine(x, y, yb, a, tint) { for (var j = y; j < yb; j++) { var q = Math.max(0, y - 1 - Math.floor((j - y) * 1.7)), p = (q * W + x) * 3, d = (j * W + x) * 3; if (x < 0 || x >= W || j >= H) return; fb[d] += (fb[p] - fb[d]) * a; fb[d + 1] += (fb[p + 1] - fb[d + 1]) * a; fb[d + 2] += (fb[p + 2] - fb[d + 2]) * a; } }
function mist(k, y0, y1, col, amt) { var a = k.haze * (amt || 0.9) + k.R * 0.1, y, m = (y0 + y1) / 2; for (y = y0; y < y1; y++) hl(0, y, W, col, a * (1 - Math.abs(y - m) / (m - y0 + 1))); }
/* sprite sheared to follow sloping ground */
function shear(rows, pal, x, yl, yr, flip) {
  var h = rows.length, n = rows[0].length, i, j, ch, y0;
  for (i = 0; i < n; i++) { y0 = Math.round(lerp(yl, yr, i / (n - 1))) - h; for (j = 0; j < h; j++) { ch = rows[j].charAt(flip ? n - 1 - i : i); if (pal[ch]) px(x + i, y0 + j, pal[ch]); } }
}
function glow(x, y, r, col, a) { if (a > 0.02) halo(Math.round(x), Math.round(y), r, col, a); }
function blob(x, y, r, col, hi) { disc(x, y, r, col); if (hi) disc(x - 1, y - 1, Math.max(1, r - 2), hi); }
function house(k, x, yb, w, h, wall, roof, seed) {
  var i, rh = Math.ceil(w / 2), L = lit(k);
  rect(x, yb - h, w, h, wall); vl(x + w - 1, yb - h, h, scl(wall, 0.84));
  for (i = 0; i < rh && i < 5; i++) hl(x - 1 + i, yb - h - 1 - i, w + 2 - 2 * i, roof);
  for (i = 1; i < w - 2; i += 3) rect(x + i, yb - h + 1, 2, 2, L && hsh(seed + i) > 0.3 ? mix(wall, '#ffd878', L) : scl(wall, 0.62));
  if (k.sa > 0.3) hl(x, yb - h - Math.min(rh, 5), Math.max(1, w - 6), '#f2f6ff');
}
function meteor(e, x0, y0, len, c1) { var a = env(e.p, 0.15, 0.6), i, hx = x0 + e.p * len, hy = y0 + e.p * len * 0.32; for (i = 0; i < 16; i++) ep(hx - i, hy - i * 0.32, i < 2 ? '#ffffff' : c1, a * (1 - i / 16)); }

/* ================= 1 Sleeper Train: inside, looking out ================= */
(function () {
  var X0 = 5, X1 = 101, Y0 = 4, Y1 = 48, MASK = null, DI = new Float32Array(W * H);
  function mk() {
    MASK = new Uint8Array(W * H); var x, y, r = 9, dx, dy, d;
    for (y = 0; y < H; y++) for (x = 0; x < W; x++) {
      dx = Math.max(X0 + r - x, 0, x - (X1 - r)); dy = Math.max(Y0 + r - y, 0, y - (Y1 - r)); d = Math.sqrt(dx * dx + dy * dy) - r;
      DI[y * W + x] = Math.floor(clamp(1 - Math.sqrt((x - 114) * (x - 114) + (y - 24) * (y - 24)) / 46, 0, 1) * 7) / 7; MASK[y * W + x] = d <= 0 ? 0 : d <= 1.3 ? 1 : d <= 3.2 ? 2 : 3;
    }
  }
  function farY(x) { return 27 - 9 * n1(x / 34, 1) - 3 * n1(x / 11, 2); }
  function midY(x) { return 34 - 7 * n1(x / 42, 3) - 1.5 * n1(x / 9, 4); }
  W3.add({ id: 'sleepertrain', name: 'Sleeper Train', how: 'Fields, villages and hills slide past the berth window; rain trails across the glass, snow whitens the fields and the lamp warms the cabin',
    ev: [
      { id: 'station', mean: 700, dur: 16, night: true },
      { id: 'balloon', mean: 900, dur: 36, ok: function (q) { return !q.night && !q.rain; } }
    ],
    draw: function (c, o) {
      if (!MASK) mk();
      var k = jwk(c, o), t = k.t, S = own(c, 'jst', function () { return { d: rR(0, 4000) }; }), x, y, i, L = lit(k), e;
      S.d += k.dt * 1;
      var a1 = Math.floor(S.d * 1.5), a2 = Math.floor(S.d * 4), a3 = Math.floor(S.d * 9), a4 = Math.floor(S.d * 15), a5 = Math.floor(S.d * 28), sn = k.sa;
      sky3(k, 0, 32, ['#5cb4f0', '#a4dcf8', '#fdf0d0'], ['#7a62b8', '#f08a8c', '#ffd08a'], ['#1c2a6c', '#33408c', '#5a5aa4']);
      stars(k, 26, 34, 5); orb(k, 74, 13, 66, 23, 74, 14, 5);
      if ((e = evOf(c, 'balloon'))) {
        var bx = Math.round(90 - e.p * 38), by = Math.round(16 - 4 * Math.sin(e.p * PI)), cs = ['#f05a5a', '#fff0d0', '#f0a83a'];
        for (y = -6; y <= 6; y++) { var hw = y < 2 ? Math.sqrt(38 - y * y) : 6 - (y - 1) * 0.95; for (x = -Math.round(hw); x <= hw; x++) px(bx + x, by + y, ob(k, cs[Math.floor((x / (hw + 0.5) + 1) * 2.5) % 3 | 0], 1)); }
        rect(bx - 1, by + 8, 3, 2, ob(k, '#a0584a'));
      }
      var cl = tc(k, '#ffffff', '#ffc0a4', '#4c58a0'), i1 = 74;
      slots(Math.floor(S.d * 0.8 + k.dr * 0.4), i1, 9, 20, function (n, sx, h) { var yy = 9 + Math.round(h * 9), w = 12 + Math.round(h * 10); hl(sx + 3, yy - 1, w - 8, cl, 0.8); hl(sx, yy, w, cl, 0.8); hl(sx + 2, yy + 1, w - 1, cl, 0.6); });
      ceiling(k, 25, S.d * 5 + k.dr * 0.6);
      ridge(farY, a1, 40, tc(k, '#8cb0d8', '#a868a0', '#38488c'), sn > 0.3 ? tc(k, '#ffffff', '#f0b8c4', '#8494d0') : null, 2);
      var mc = mix(tc(k, '#5fae8a', '#865a94', '#2e4a7c'), tc(k, '#e4eef8', '#d0a4bc', '#6c7cbc'), sn * 0.7);
      ridge(midY, a2, 44, mc, mix(mc, '#ffffff', 0.16));
      /* villages */
      slots(a2, 96, 21, 34, function (n, sx, h) {
        var b, cx = sx + a2, wl = ob(k, h > 0.5 ? '#f8e4c4' : '#f4d0b4'), rf = ob(k, '#d8644c');
        for (b = 0; b < 5; b++) { var hx = b * 8 - 16 + Math.round(hsh(n * 5 + b) * 3); house(k, sx + hx, Math.round(midY(cx + hx + 3)) + 3 + (b & 1), 6, 4, b & 1 ? wl : scl(wl, 0.93), rf, n * 9 + b); }
        var ty = Math.round(midY(cx)) + 2; rect(sx - 1, ty - 11, 4, 11, wl); vl(sx + 2, ty - 11, 11, scl(wl, 0.82)); for (b = 0; b < 5; b++) hl(sx - 1 + (b >> 1), ty - 12 - b, 4 - (b >> 1) * 2 || 1, ob(k, '#4a88a4')); px(sx, ty - 9, L ? '#ffd878' : ob(k, '#5a6a8a'));
      });
      /* patchwork fields */
      var fc = [tc(k, '#f2d070', '#e08a70', '#4a5486'), tc(k, '#86cc70', '#9a6c8c', '#2f5a80'), tc(k, '#b8a0e0', '#b070ac', '#46489a'), tc(k, '#a4dc88', '#b88484', '#376888')];
      var sw = tc(k, '#f0f6ff', '#e4b4c4', '#7484c4'), hd = tc(k, '#3f8f70', '#6a4884', '#23406e');
      fc = fc.map(function (q) { return mix(q, sw, sn * 0.8); }); var rows = fc.map(function (q) { return mix(q, '#ffffff', 0.12); });
      for (y = 35; y < 45; y++) for (x = X0; x <= X1; x++) { var u = x + a3 + (y - 35) * 2, ce = Math.floor(u / 34), id = Math.floor(hsh(ce * 7.7) * 4) % 4, r = u - ce * 34; px(x, y, r < 2 ? hd : (r - 2) % 8 < 2 && r < 31 ? rows[id] : fc[id]); }
      hl(X0, 35, X1 - X0, hd);
      slots(a3, 40, 33, 10, function (n, sx, h) { if (h < 0.35) return; var ry = 38 + Math.round(h * 4), rr = 2 + Math.round(h * 2), ln = Math.round(k.T * (2 + k.gust)); vl(sx, ry, 4, ob(k, '#8a5a6a')); blob(sx - ln, ry - rr + 1, rr, mix(hd, sw, sn * 0.4), mix(mix(hd, fc[3], 0.5), sw, sn * 0.6)); });
      if (k.R > 0.05) slots(a3, 29, 47, 14, function (n, sx, h) { var y0 = 37 + Math.round(h * 6), w = 7 + Math.round(h * 8); hl(sx + 1, y0, w - 2, k.ovB, k.R); hl(sx, y0 + 1, w, mix(k.ovB, '#ffffff', 0.2), k.R); });
      /* embankment and poles */
      var bk = mix(tc(k, '#58a86c', '#74507e', '#284a74'), sw, sn * 0.8);
      ridge(function (wx) { return 45 - 2.4 * n1(wx / 13, 6); }, a4, 50, bk, mix(bk, '#ffffff', 0.18));
      if ((e = evOf(c, 'station'))) {
        var sx0 = Math.round(118 - e.p * 330), pw = ob(k, '#c8b4a8'), rc = ob(k, '#cc4c44');
        rect(sx0, 43, 210, 7, pw); hl(sx0, 43, 210, ob(k, '#fff0dc')); rect(sx0 + 40, 24, 120, 3, rc); hl(sx0 + 42, 23, 116, mix(rc, '#ffffff', 0.25)); rect(sx0 + 56, 27, 88, 16, ob(k, '#f4dcb0'));
        for (i = 0; i < 6; i++) { rect(sx0 + 62 + i * 14, 31, 6, i % 3 === 1 ? 12 : 7, k.lights ? '#ffd880' : ob(k, '#5a88a8')); }
        for (i = 0; i < 8; i++) { x = sx0 + 6 + i * 28; vl(x, 30, 13, ob(k, '#406a88')); rect(x - 1, 28, 3, 3, k.lights ? '#fff0b8' : ob(k, '#e8f0f0')); if (k.lights) glow(x, 29, 5, '#ffb850', 0.35); }
      }
      slots(a5, 170, 44, 6, function (n, sx) { var pc = ob(k, '#8a5870'); rect(sx, 13, 2, 37, pc); hl(sx - 3, 16, 8, pc); hl(sx - 3, 20, 8, pc); });
      mist(k, 24, 44, tc(k, '#f4f0e4', '#ffc0a0', '#6c74b4'), 0.7);
      setClip(X0, Y0, X1 - X0 + 1, Y1 - Y0 + 1); fall(k, S, 50, -16); noClip();
      glass(k, S, X0, Y0, X1, Y1, -1);
      /* cabin */
      var wall = scl(tc(k, '#c47868', '#a45868', '#5c3c70', 1), 1 - k.C * 0.1 - k.R * 0.06 - k.T * 0.08), warm = L * 0.55, ls = Math.round(Math.sin(t * 1.4) * k.T), fr = tc(k, '#f0cc88', '#dc9c70', '#80648c', 1), wd = scl(wall, 0.82), di, m;
      for (y = 0; y < H; y++) for (x = 0; x < W; x++) {
        m = MASK[y * W + x]; if (!m) continue;
        di = DI[y * W + x] * warm;
        px(x, y, m === 1 ? scl(fr, 0.72) : m === 2 ? mix(fr, '#ffd08a', di * 0.7) : mix(y > 50 || x === 106 ? wd : wall, '#ffb468', di));
      }
      /* curtains */
      var cu = [tc(k, '#5cb0b0', '#4c7c98', '#345c8c', 1), tc(k, '#7cc8c0', '#6896a8', '#4470a0', 1), tc(k, '#4898a0', '#406888', '#2c4c7c', 1)], sv = Math.sin(t * 0.7) * 0.8;
      for (y = 3; y < 51; y++) {
        var f = y < 34 ? 1 - Math.pow((y - 3) / 31, 1.6) : 0, wR = Math.round(8 + 15 * f + (y > 36 ? Math.min(4, (y - 36) * 0.4) : 0) + (y > 36 ? sv : 0));
        for (i = 0; i < wR; i++) px(104 - i, y, cu[[0, 1, 1, 0, 2][Math.floor(i / wR * 10) % 5]]);
      }
      rect(95, 34, 10, 2, ob(k, '#ffd070', 1)); hl(0, 2, 107, fr); hl(0, 3, 107, scl(fr, 0.75));
      /* lamp */
      vl(116, 28, 8, fr); hl(112, 35, 9, fr); hl(113, 36, 7, scl(fr, 0.75));
      for (i = 0; i < 8; i++) hl(113 - (i >> 1) + ls, 19 + i, 7 + (i >> 1) * 2, L ? mix('#ffe8a8', '#ffb860', i / 12) : ob(k, '#f4dcb8', 1));
      if (L) { glow(116, 28, 11, '#ff9c40', 0.3 * L); hl(110 + ls, 27, 13, '#fff4c8'); }
      /* sill, cup, bed */
      rect(0, 50, 107, 2, fr); hl(0, 52, 107, scl(fr, 0.68));
      rect(69, 45, 6, 5, ob(k, '#fff4e4', 1)); px(75, 46, ob(k, '#fff4e4', 1)); px(76, 47, ob(k, '#fff4e4', 1)); px(75, 48, ob(k, '#fff4e4', 1)); hl(69, 47, 6, ob(k, '#e85c54', 1));
      for (i = 0; i < 6; i++) px(71.5 + Math.sin(t * 0.9 + i * 0.9) * 1.1, 43 - i, '#ffffff', 0.45 - i * 0.06);
      var bl = tc(k, '#5078b8', '#5c5894', '#37468c', 1), b2 = mix(bl, '#ffffff', 0.18), pi = mix(tc(k, '#fff8ec', '#f0c4b8', '#9490bc', 1), '#ffd8a0', warm * 0.4);
      for (x = 0; x < W; x++) { y = Math.round(57 - 2 * Math.sin(x * 0.045 + 0.6) - Math.sin(t * 0.5) * 0.6 * Math.exp(-Math.pow((x - 60) / 24, 2))); vl(x, y, H - y, x % 26 < 4 ? b2 : bl); hl(x, y, 1, b2); }
      for (y = 48; y < 60; y++) { var pw2 = Math.round(16 - Math.pow(Math.abs(y - 54) / 6, 3) * 5); hl(110 - pw2, y, pw2 * 2, y > 56 ? scl(pi, 0.85) : pi); }
    }
  });
})();

/* ================= 2 Airship Deck ================= */
(function () {
  function ship(k, cx, cy0, L, tilt) {
    var x, y, hh, col, cy = cy0, A = [ob(k, '#fff0d4', 1), ob(k, '#f08860', 1), ob(k, '#c85464', 1)];
    for (x = -15; x <= 15; x++) { cy = cy0 + Math.round(x * tilt); hh = 6.2 * Math.sqrt(1 - Math.pow(x / 15.6, 2)) * (x < 0 ? 1 - 0.1 * (x / -15) : 1); for (y = -Math.round(hh); y <= Math.round(hh); y++) { col = y < -hh * 0.35 ? A[0] : y < hh * 0.35 ? A[1] : A[2]; px(cx + x, cy + y, col); } }
    cy = cy0; var fn = ob(k, '#4c90a8', 1), ft = Math.round(-16 * tilt);
    for (y = 0; y < 5; y++) { hl(cx - 18 + (y >> 1), cy + ft - 7 + y, 5, fn); hl(cx - 18 + (y >> 1), cy + ft + 7 - y, 5, scl(fn, 0.85)); }
    vl(cx - 5, cy + 6, 3, A[2]); vl(cx + 6, cy + 6, 3, A[2]);
    rect(cx - 6, cy + 8, 14, 3, ob(k, '#a05868', 1)); hl(cx - 5, cy + 11, 11, ob(k, '#80485c', 1));
    for (x = 0; x < 4; x++) rect(cx - 4 + x * 3, cy + 9, 2, 1, L ? '#ffe08c' : ob(k, '#bfe0e8', 1));
    if (L) glow(cx + 1, cy + 9, 6, '#ffa040', 0.3 * L);
  }
  W3.add({ id: 'airshipdeck', name: 'Airship Deck', how: 'Cloud banks roll by beneath the brass rail while another airship keeps company; wind tilts the deck and swings the lantern, storms darken the clouds',
    ev: [
      { id: 'geese', mean: 600, dur: 22, ok: function (q) { return !q.night && !q.storm; }, draw: function (e, q, c) { var i, a = env(e.p, 0.06, 0.94), x = 104 - e.p * 130, y = 24 - e.p * 5; for (i = -3; i <= 3; i++) ebird(Math.round(x + Math.abs(i) * 6), Math.round(y + i * 3 + 3), Math.floor(c.t * 2 + Math.abs(i) * 0.4) & 1, q.dusk ? '#5c3c78' : '#4c6490', a); } },
      { id: 'meteor', mean: 900, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { meteor(e, 30, 14, 60, '#b8c8ff'); } }
    ],
    draw: function (c, o) {
      var k = jwk(c, o), t = k.t, S = own(c, 'jad', function () { return { d: rR(0, 3000), r: 0 }; }), x, y, i, L = lit(k);
      S.d += k.dt * (1.55 + k.wf * 0.6); S.r += k.dt * (0.45 + k.wf * 0.6);
      var sy = Math.round(Math.sin(S.r) * (0.7 + k.wf * 0.8 + k.T * 1.4)), sk, up = k.C * 6 - k.T * 2;
      sk = sky3(k, 0, 46, ['#3c9ce4', '#8cd0f4', '#fff0d4'], ['#5c4ca8', '#e4709c', '#ffc080'], ['#141f5c', '#2c3a88', '#5c5cac']);
      stars(k, 34, 46, 17); orb(k, 90, 21, 98, 34, 92, 24, 5);
      var top = [tc(k, '#ffffff', '#ffe0b8', '#a4b0ec'), tc(k, '#ffffff', '#ffd0a8', '#8c9ce0'), tc(k, '#ffffff', '#ffc0a0', '#7888d4')];
      var bod = [tc(k, '#d4e8f8', '#f49c9c', '#5866b0'), tc(k, '#c4dcf4', '#d880a0', '#46549c'), tc(k, '#d8e8f8', '#b86c9c', '#3a488c')];
      var sh = [tc(k, '#b0d0ec', '#c878a0', '#44509c'), tc(k, '#98bce0', '#9c60a0', '#344488'), tc(k, '#a4bcdc', '#7c5498', '#2c3a78')];
      ceiling(k, 17, S.d * 4);
      function wc(a, f) { return a.map(function (q, i) { return mix(q, mix(k.ovA, k.ovB, f - i * 0.18), k.C * 0.86); }); }
      top = wc(top, 1.15); bod = wc(bod, 0.62); sh = wc(sh, 0.4);
      if (k.T > 0.03) { /* thunderheads: two slow dark towers, glowing from within */
        slots(Math.floor(S.d * 0.8), 78, 15, 40, function (n, sx, h) { tower(k, sx, 9 + Math.round(h * 9), 15 + h * 5, k.T, n); });
      }
      bank(Math.floor(S.d * 1.8), 42 - up, 7 + k.C * 3, 9 + k.C * 3, 3, top[0], bod[0], sh[0], 50);
      ship(k, Math.round(57 + 6 * Math.sin(t * 0.045)), Math.round(25 - k.C * 4 + (1.6 + k.T * 2) * Math.sin(t * (0.33 + k.wf * 0.5))), L, k.T * 0.16 * Math.sin(t * 0.8 + 1));
      bank(Math.floor(S.d * 4.4), 50 - up * 1.2, 9 + k.C * 3, 13 + k.C * 3, 11, top[1], bod[1], sh[1], 60);
      bank(Math.floor(S.d * 9.5), 60 - up * 0.7, 11 + k.C * 2, 19, 23, top[2], bod[2], sh[2], 64);
      /* wisps streaming past close by give the sense of speed */
      slots(Math.floor(S.d * 15), 96, 29, 34, function (n, sx, h) { var y0 = 21 + Math.round(h * 22), w = 16 + Math.round(h * 14), a = 0.4 + k.C * 0.2; hl(sx + 5, y0 - 1, w - 11, top[1], a); hl(sx, y0, w, top[1], a); hl(sx + 6, y0 + 1, w - 3, top[1], a * 0.8); });
      mist(k, 26, 52, sk[2], 0.8);
      fall(k, S, 62, -8);
      /* own envelope sweeping over the right */
      var en = [tc(k, '#f4dcb0', '#d88c84', '#5c5498', 1), tc(k, '#d86c5c', '#b04c70', '#4c3c80', 1)], ey;
      for (x = 46; x < W; x++) { ey = Math.round(13 * Math.pow((x - 46) / 82, 0.85)) + sy; for (y = 0; y < ey; y++) px(x, y, y >= ey - 2 ? scl(en[1], 0.8) : en[Math.floor((x - 46 + (ey - y) * 2.6) / 21) & 1]); }
      /* rigging */
      var ro = tc(k, '#8c6478', '#70406c', '#7078b0', 1);
      line(76, 5 + sy, 97, 49 + sy, ro); line(92, 7 + sy, 105, 49 + sy, ro); line(108, 10 + sy, 113, 49 + sy, ro);
      for (i = 0; i < 6; i++) { y = 18 + i * 5; line(Math.round(76 + (y - 5) * 0.477), y + sy, Math.round(108 + (y - 10) * 0.128), y + sy, ro); }
      /* rail and deck */
      var br = tc(k, '#ffcc58', '#f0985c', '#a884a0', 1), b2 = scl(br, 0.74), b3 = mix(br, '#ffffff', 0.45), dk = tc(k, '#d89470', '#a8606c', '#54447c', 1);
      for (x = 5; x < W; x += 13) { rect(x, 50 + sy, 2, 9, b2); rect(x - 1, 53 + sy, 4, 3, br); px(x, 53 + sy, b3); }
      rect(0, 48 + sy, W, 3, br); hl(0, 48 + sy, W, b3); hl(0, 50 + sy, W, b2);
      rect(0, 58 + sy, W, 2, b2); rect(0, 60 + sy, W, 6, dk); for (i = 0; i < 9; i++) line(i * 18 - 12, 63, i * 18 - 9 + (i - 4), 60 + sy, scl(dk, 0.8));
      if (k.R > 0.05) { for (x = 0; x < W; x++) shine(x, 61 + sy, H, 0.42 * k.R); for (i = 0; i < 9; i++) { var dp = (t * 1.3 + i * 0.29) % 1, dx = 54 + i * 9; px(dx, 13 * Math.pow((dx - 46) / 82, 0.85) + sy + dp * dp * 34, '#eaf4ff', 0.8 * k.R); } for (i = 0; i < 6; i++) { var sd = Math.floor(t * 2.4 + i * 0.4) * 7 + i; x = Math.floor(hsh(sd) * W); px(x - 1, 60 + sy, '#ffffff', 0.7 * k.R); px(x + 1, 60 + sy, '#ffffff', 0.7 * k.R); px(x, 47 + sy, '#ffffff', 0.7 * k.R); } }
      [97, 105, 113].forEach(function (q) { rect(q - 1, 46 + sy, 3, 3, b2); });
      /* lantern */
      var lx = Math.round(121 + Math.sin(S.r * 1.3) * (0.6 + k.wf * 1.2 + k.T * 3)); line(121, 12 + sy, lx, 24 + sy, ro);
      hl(lx - 1, 24 + sy, 3, br); rect(lx - 2, 25 + sy, 5, 6, L ? '#ffe49c' : ob(k, '#c8e8e8', 1)); vl(lx - 3, 25 + sy, 6, b2); vl(lx + 3, 25 + sy, 6, b2); hl(lx - 3, 31 + sy, 7, br);
      if (L) glow(lx, 28 + sy, 11, '#ff9c3c', 0.4 * L);
    }
  });
})();

/* ================= 3 River Barge: over the roof, straight up the canal ================= */
(function () {
  var HY = 23, K = 40, VX = 74;
  W3.add({ id: 'riverbarge', name: 'River Barge', how: 'The narrow boat noses up a mirror-still canal past willows, cottages, locks and brick bridges; wind sways the willows, rain rings the water, lamps light the banks',
    ev: [
      { id: 'swans', mean: 600, dur: 26, ok: function (q) { return !q.night && !q.storm; }, draw: function (e, q, c) {
        var a = env(e.p, 0.12, 0.85), w = q.dusk ? '#ffe0d0' : '#ffffff', x = Math.round(44 - e.p * 7), y = Math.round(45 + e.p * 6), n = Math.round(Math.sin(c.t * 0.8) * 0.5);
        esp(['.ww.......', 'oww.......', '..w....ww.', '..w.wwwww.', '..wwwwwws.', '...wwwsss.'], { w: w, o: '#f08030', s: '#c4cce4' }, x - 3, y - 2, false, a); er(x, y + 4, 7, 1, '#ffffff', a * 0.3);
        esp(['cc..', 'ccc.', '.ccc'], { c: '#c8bccc' }, x + 5, y - 6 + n, false, a);
      } },
      { id: 'kingfisher', mean: 800, dur: 5, ok: function (q) { return q.day && !q.storm; }, draw: function (e, q, c) { var x = Math.round(94 - e.p * 78), y = Math.round(38 - 7 * Math.sin(e.p * PI)), a = env(e.p, 0.1, 0.9), u = Math.floor(c.t * 5) & 1; er(x, y, 4, 2, '#1c98d8', a); er(x, y + 1, 2, 1, '#ff9040', a); ep(x - 1, y, '#30506a', a); er(x + 1, u ? y - 2 : y + 2, 2, 2, '#50d0f0', a); } }
    ],
    draw: function (c, o) {
      var k = jwk(c, o), t = k.t, S = own(c, 'jrb', function () { return { d: rR(0, 2000), b: rR(0, 100) }; }), x, y, i, L = lit(k), sn = k.sa;
      S.d += k.dt * 0.3; S.b += k.dt;
      var B = 13 * Math.sin(S.b * 0.043) + 6 * Math.sin(S.b * 0.019 + 2);
      function cx(z) { var q = 1 - 1 / z; return VX + B * q * q; }
      var sk = sky3(k, 0, HY + 1, ['#74c4f0', '#b8e4f4', '#fff4d8'], ['#8468b8', '#f49098', '#ffd898'], ['#1c2c6c', '#3c4c94', '#6c70b0']);
      stars(k, 20, 30, 8); orb(k, 86, 9, 78, 17, 84, 10, 4);
      ceiling(k, 19, k.dr * 1.2 + S.b * 0.8);
      var fog = sk[2], wh = tc(k, '#f0f6fc', '#e8bccc', '#7888c4');
      ridge(function (wx) { return HY - 1 - 5 * n1(wx / 22, 2); }, 300 - Math.round(B), HY + 1, mix(tc(k, '#88b8b0', '#a87098', '#40548c'), wh, sn * 0.5));
      /* banks */
      var gr = [mix(tc(k, '#8cd080', '#b47c84', '#34607c'), wh, sn * 0.75), mix(tc(k, '#74bc74', '#986884', '#2c5474'), wh, sn * 0.75)], wt = tc(k, '#5cacc0', '#9c6494', '#26407c'), path = mix(tc(k, '#f0d8a8', '#e0a08c', '#5c6494'), wh, sn * 0.6);
      var skc = sk[1], zz, cc, hw, kk;
      for (y = HY; y < H; y++) {
        zz = K / (y - HY + 0.6); cc = cx(zz); hw = 58 / zz; kk = clamp((y - HY) / 9, 0, 1);
        var g = mix(fog, gr[Math.floor((zz + S.d) * 0.9) & 1], 0.35 + 0.65 * kk), pc = mix(fog, path, 0.4 + 0.6 * kk);
        for (x = 0; x < W; x++) { var u = (x - cc) * zz; if (u < -58 || u > 58) px(x, y, u < -68 && u > -84 ? pc : zz < 14 && u > -61 && u < 61 ? scl(gr[1], 0.72) : g); }
      }
      /* things along the banks, far to near */
      var i0 = Math.floor(S.d / 0.8), wil = [tc(k, '#9cd468', '#c08c78', '#3c7084'), tc(k, '#74bc60', '#9c6c7c', '#2f5c78'), tc(k, '#549c60', '#785078', '#264a6c')], tr = ob(k, '#94647c'), stn = tc(k, '#d8a08c', '#b06c7c', '#4c4c84');
      for (i = i0 + 16; i >= i0; i--) {
        var z = i * 0.8 - S.d + 1.15; if (z < 0.6) continue;
        var h = hsh(i * 3.7), sd = i & 1 ? 1 : -1, ff = clamp((z - 2) / 12, 0, 0.88), bx = cx(z), by = HY + K / z;
        if (i % 76 === 0) { /* brick bridge */
          var rx = 63 / z, ah = 58 / z, tb = 80 / z, bc = mix(stn, fog, ff), bd = scl(bc, 0.8);
          for (x = 0; x < W; x++) { var dx = (x - bx) / rx, tp = Math.round(by - tb + Math.min(14 / z, dx * dx * 5 / z)), ar = Math.abs(dx) < 1 ? Math.round(by - ah * Math.sqrt(1 - dx * dx)) : Math.round(by); vl(x, tp, ar - tp, bc); vl(x, ar - Math.ceil(5 / z), Math.ceil(5 / z), bd); vl(x, tp, Math.max(1, Math.round(4 / z)), mix(bc, sn > 0.3 ? '#ffffff' : '#ffe8c8', 0.4)); }
          if (L) { glow(bx, by - ah - 6 / z, Math.round(10 / z) + 2, '#ffb050', 0.5 * L); rect(bx - 1, by - ah - 7 / z, 2, 2, '#ffe8a0'); }
          continue;
        }
        if (i % 76 > 36 && i % 76 < 40) { /* open lock gates */
          for (var s2 = -1; s2 <= 1; s2 += 2) { var ex = Math.round(bx + s2 * 56 / z), wd = Math.round(26 / z), ht = Math.max(2, Math.round(11 / z)); rect(s2 < 0 ? ex - Math.round(8 / z) : ex, by - ht, Math.max(2, 8 / z), ht + 2, mix(ob(k, '#d8d0c8'), fog, ff)); rect(s2 < 0 ? ex - wd : ex, by - ht - Math.max(1, 6 / z), wd, Math.max(1, Math.round(4 / z)), mix(ob(k, '#5c88a0'), fog, Math.min(1, ff * 1.5))); var ew = Math.max(2, Math.round(9 / z)); rect(s2 < 0 ? ex - wd : ex + wd - ew, by - ht - Math.max(1, 6 / z), ew, Math.max(1, Math.round(4 / z)), mix(ob(k, '#ffffff'), fog, ff)); }
          continue;
        }
        var ox = Math.round(bx + sd * (84 + h * 26) / z);
        if (h < 0.62) { /* willow */
          var r = Math.round((26 + 12 * hsh(i)) / z), H2 = (64 + 22 * hsh(i * 2)) / z, d, sway = (Math.sin(k.sw * 0.8 + i) * (0.6 + k.wf * 4) + k.T * (13 + 6 * k.gust)) / z;
          rect(ox - Math.round(2 / z), by - H2 * 0.7, Math.max(1, Math.round(5 / z)), H2 * 0.7, mix(tr, fog, ff));
          for (d = -r; d <= r; d++) {
            var q = d / r, st = Math.floor(q * 7 + 7), tp2 = by - H2 + H2 * 0.42 * (1 - Math.sqrt(1 - q * q * 0.96)), bt = by - H2 * (0.1 + 0.2 * hsh(st * 3 + i) + 0.14 * (1 - Math.abs(q))), cl = mix(wil[(st + (q > 0.3 ? 1 : 0)) % 3], fog, ff); if (sn > 0.3) cl = mix(cl, wh, 0.4);
            for (y = Math.round(tp2); y < bt; y++) px(ox + d + Math.round(sway * (y - tp2) / H2), y, y < tp2 + 2 ? mix(wil[0], fog, ff) : cl);
          }
        } else if (h < 0.76) { /* cottage */
          var cw = Math.round(46 / z), ch = Math.round(22 / z), wc = mix(ob(k, h < 0.69 ? '#fff0d8' : '#f4c4b4'), fog, ff), rc = mix(sn > 0.3 ? wh : ob(k, '#d4705c'), fog, ff), wz = Math.max(1, Math.round(7 / z)), hx = ox - (cw >> 1);
          rect(hx, by - ch, cw, ch, wc); for (y = 0; y < ch * 0.8; y++) hl(hx - 1 + Math.round(y * 0.8), by - ch - y, cw + 2 - Math.round(y * 1.6), rc);
          rect(hx + cw * 0.75, by - ch * 2.1, Math.max(1, 5 / z), ch * 0.7, mix(ob(k, '#b06070'), fog, ff));
          for (y = 0; y < 3; y++) rect(hx + cw * (0.14 + 0.3 * y), by - ch * 0.7, wz, wz * 1.2, L ? mix('#ffd068', fog, ff * 0.5) : mix(ob(k, '#6888a0'), fog, ff)); if (L) glow(ox, by - ch * 0.5, Math.round(16 / z) + 2, '#ff9c3c', 0.35 * L);
        } else if (h < 0.88) { /* poplars */
          for (d = -1; d <= 1; d++) { var pr = Math.max(1, 6 / z), ph = 66 / z; for (y = 0; y < ph; y++) { var w2 = Math.round(pr * Math.sin(PI * Math.min(1, 0.12 + y / ph * 0.86))); hl(ox + Math.round(d * 17 / z) - w2, by - ph + y, w2 * 2 + 1, mix(wil[2], fog, ff)); vl(ox + Math.round(d * 17 / z) - w2, by - ph + y, 1, mix(wil[1], fog, ff)); } }
        } else { /* lamp post and hedge */
          rect(ox - 14 / z, by - 12 / z, 34 / z, 12 / z, mix(wil[2], fog, ff)); x = Math.round(bx + sd * 64 / z); vl(x, by - 34 / z, 34 / z, mix(ob(k, '#4c6484'), fog, ff)); rect(x - 1, by - 37 / z, Math.max(2, 5 / z), Math.max(2, 5 / z), L ? '#ffe8a4' : mix(ob(k, '#e8f0e8'), fog, ff)); if (L) glow(x, by - 35 / z, Math.round(12 / z) + 3, '#ffb048', 0.45 * L);
        }
      }
      /* water mirrors what stands above it */
      for (y = HY + 1; y < H; y++) {
        zz = K / (y - HY + 0.6); cc = cx(zz); hw = 58 / zz; var am = 0.3 + (y - HY) * 0.011, wob = Math.round(Math.sin(y * 0.8 + t * 1.1) * (0.3 + k.wf * 1.6) * (0.4 + (y - HY) * 0.03)), my = Math.max(1, 2 * HY - y - 1);
        for (x = Math.max(0, Math.ceil(cc - hw)); x < Math.min(W, cc + hw); x++) { var p = (my * W + clamp(x + wob, 0, W - 1)) * 3, qx = (y * W + x) * 3; fb[qx] = fb[p] + (wt[0] - fb[p]) * am; fb[qx + 1] = fb[p + 1] + (wt[1] - fb[p + 1]) * am; fb[qx + 2] = fb[p + 2] + (wt[2] - fb[p + 2]) * am; }
        if ((y + Math.floor(S.d * 9)) % 7 === 0) hl(Math.round(cc - hw * 0.7 + 4 * Math.sin(y)), y, Math.round(hw * 0.35), '#ffffff', 0.16);
      }
      rings(k, 20, function (h, y) { var z = K / (y - HY + 0.6); return cx(z) + (h * 2 - 1) * 52 / z; }, 30, 62);
      mist(k, HY - 5, HY + 9, fog, 0.9);
      if (k.T > 0.05) for (i = 0; i < 16; i++) { y = 37 + (i * 11) % 26; zz = K / (y - HY + 0.6); x = Math.round(cx(zz) + (((hsh(i * 3.1) * 2 + t * 0.13) % 2) - 1) * 50 / zz); hl(x, y, 2 + (y >> 4), '#ffffff', 0.55 * k.T); hl(x + 1, y + 1, 3 + (y >> 4), wt, 0.8 * k.T); }
      /* boat: bow wave, foredeck, painted roof, pots */
      var bob = Math.round(Math.sin(t * 0.6) * (0.6 + k.T * 1.1)), rol = k.T * Math.sin(t * 0.85) * 0.1, VB = VX, red = tc(k, '#e06050', '#b84c64', '#5c4484', 1), crm = tc(k, '#fff0c8', '#f4c0a0', '#a898c0', 1), grn = tc(k, '#3c9c88', '#4c6c88', '#305c84', 1), rw;
      for (i = 0; i < 15; i++) { px(VX - 5 - i * 1.6, 39 + i * 1.5 + bob, '#ffffff', 0.5 - i * 0.03); px(VX + 5 + i * 1.6, 39 + i * 1.5 + bob, '#ffffff', 0.5 - i * 0.03); }
      for (y = 34; y < 45; y++) { rw = Math.round(13 * Math.pow((y - 33) / 11, 0.55)); VX = VB + Math.round((52 - y) * rol); hl(VX - rw, y + bob, rw * 2 + 1, grn); px(VX - rw, y + bob, crm); px(VX + rw, y + bob, crm); if (y > 38) hl(VX - rw + 3, y + bob, rw * 2 - 5, scl(crm, 0.82)); }
      VX = VB + Math.round(19 * rol); rect(VX - 1, 32 + bob, 3, 4, crm);
      if (L) { glow(VX, 33 + bob, 7, '#ffd890', 0.5 * L); rect(VX - 1, 32 + bob, 3, 2, '#fff4c0'); }
      for (y = 43; y < H + 2; y++) { rw = Math.round(14 + (y - 43) * 0.95); VX = VB + Math.round((52 - y) * rol); hl(VX - rw, y + bob, rw * 2 + 1, red); rect(VX - rw, y + bob, 2, 1, grn); rect(VX + rw - 1, y + bob, 2, 1, grn); var ri = Math.round(rw * 0.62); px(VX - ri, y + bob, crm); px(VX + ri, y + bob, crm); }
      if (k.R > 0.05) for (y = 44; y < H; y++) { rw = Math.round((14 + (y - 43) * 0.95) * 0.6); VX = VB + Math.round((52 - y) * rol); hl(VX - rw + 1, y + bob, rw * 2 - 1, mix(red, k.ovB, 0.55), k.R * (0.2 + 0.5 * n1(y / 5 + Math.floor(t * 0.8) * 0.01, 71))); hl(VX - (rw >> 2), y + bob, rw >> 1, '#ffffff', 0.22 * k.R); }
      VX = VB + Math.round(8 * rol); hl(VX - 14, 43 + bob, 29, crm); hl(VX - 9, 47 + bob, 19, crm);
      if (sn > 0.3) for (y = 48; y < H; y++) { rw = Math.round((14 + (y - 43) * 0.95) * 0.5); hl(VX - rw, y + bob, rw * 2, wh, 0.55); }
      var fl = ['#ff6c9c', '#ffd850', '#ffffff', '#ff8850', '#c88cf4'];
      [[46, 2, 13], [51, 3, 19], [58, 4, 26]].forEach(function (p2, n) { for (var s3 = -1; s3 <= 1; s3 += 2) { var fx = VB + Math.round((52 - p2[0]) * rol) + s3 * p2[2], fy = p2[0] + bob, rr = p2[1], a; rect(fx - rr + 1, fy, rr * 2 - 1, rr + 1, ob(k, '#e88c58', 1)); hl(fx - rr, fy, rr * 2 + 1, ob(k, '#ffb078', 1)); var lf = Math.round(k.T * (1 + k.gust)); disc(fx + lf, fy - rr, rr, ob(k, '#4cb068', 1)); for (a = 0; a < 5; a++) rect(fx + lf - rr + Math.round((a * 0.5) * rr) - (n > 1 ? 1 : 0), fy - rr - 1 + Math.round(Math.sin(a * 2.4 + n) * rr * 0.6), n ? 2 : 1, n ? 2 : 1, ob(k, fl[(a + n + (s3 > 0 ? 2 : 0)) % 5], 1)); } });
      VX = VB;
      fall(k, S, 63, 0, 34);
    }
  });
})();

/* ================= 4 Coast Road: vintage car in profile, travelling left ================= */
(function () {
  var CAR = [
    '...............ssssss.......',
    '...........tttttttttttt.....',
    '..........tttttttttttttt....',
    '..........tgggggtggggggt....',
    '..........gggpggtgggggtt....',
    '.........ggggpppttgggggtt...',
    '...rrrrrrrrrrrrrrrrrrrrrrr..',
    '.rrhhhhhhhhhrrrrrrdrrrrrrrr.',
    'lrrrrrrrrrrrrrrrrrdrrrrrrrrr',
    'lrddddrrrrrrrrrrrrdrrddddrrr',
    'crdkkkkdrrrrrrrrrrdrdkkkkdrc',
    'cckkwwkkcccccccccccckkwwkkcc',
    '...kwwk..............kwwk...',
    '....kk................kk....'];
  function ry(x) { return 51 + 5 * (n1(x / 74, 4) - 0.5) + 2 * (n1(x / 31, 9) - 0.5); }
  function seg(x) { var P = 620, i = Math.floor(x / P), u = x - i * P, L = 100 + 60 * hsh(i * 5.1), s0 = 160 + 200 * hsh(i * 2.3); return u >= s0 && u < s0 + L ? [u - s0, L] : null; }
  W3.add({ id: 'coastroad', name: 'Coast Road', how: 'A little red car follows the cliff road past headlands and through rock galleries; wind whitens the sea, headlights glow after dark',
    ev: [
      { id: 'dolphins', mean: 700, dur: 12, ok: function (q) { return !q.night && !q.storm; } },
      { id: 'liner', mean: 900, dur: 40, night: true, ok: function (q) { return !q.storm; } }
    ],
    draw: function (c, o) {
      var k = jwk(c, o), t = k.t, S = own(c, 'jcr', function () { return { d: rR(3000, 9000), g: 0 }; }), x, y, i, j, L = lit(k), HY = 25, e, sn = k.sa;
      S.d -= k.dt * 1; S.g += k.dt * (0.8 + k.wf);
      var rd = Math.floor(S.d * 15), CX = 66;
      var sk = sky3(k, 0, HY, ['#4cb0ec', '#98dcf4', '#e8f8f0'], ['#6c58b0', '#ec7894', '#ffc47c'], ['#16245c', '#2c3c84', '#4c5c9c']);
      stars(k, 22, 40, 27); var sp = orb(k, 86, 10, 82, 19, 88, 11, 5);
      var cl = tc(k, '#ffffff', '#ffc4b0', '#5060a4');
      bank(Math.floor(S.d * 0.7), HY + 1, 7, 17, 31, cl, mix(cl, sk[1], 0.35), mix(cl, sk[2], 0.6), HY);
      ceiling(k, 21, S.d * -3 + k.dr * 0.8);
      /* sea */
      var s0 = tc(k, '#58c4dc', '#e88c98', '#3c549c'), s1 = tc(k, '#1c88c4', '#7c4c98', '#1c2c70');
      s0 = mix(s0, mix(k.ovB, '#5c9cac', 0.35), k.C * 0.6); s1 = mix(s1, mix(k.ovA, tm(k, '#2c6484', '#4c4874', '#1c2c5c'), 0.6), k.C * 0.7);
      var q, u2; for (y = HY; y < 58; y++) hl(0, y, W, mix(s0, s1, Math.floor(Math.pow((y - HY) / 26, 0.7) * 7) / 7));
      /* headlands on the far side of the bay */
      var hc = [mix(tc(k, '#7cb898', '#8c5c90', '#34487c'), tc(k, '#f0f6fc', '#e8b8c4', '#8090c8'), sn * 0.7), tc(k, '#e0b494', '#b46c80', '#44508c')];
      slots(Math.floor(S.d * 1.8), 150, 61, 50, function (n, sx, h) {
        var w = 30 + h * 26, u, hh; for (u = -w; u <= w; u++) { hh = (9 + h * 7) * Math.pow(1 - Math.abs(u / w), 0.6) * (0.8 + 0.3 * n1((u + n * 77) / 9, 5)); x = sx + Math.round(u); y = Math.round(HY + 2 - hh); vl(x, y, HY + 3 - y, hc[0]); vl(x, HY + 2 - Math.round(hh * 0.4), Math.round(hh * 0.4) + 1, hc[1]); } hl(sx - w + 2, HY + 3, w * 2 - 4, '#ffffff', 0.3);
        if (h > 0.45) { x = sx - Math.round(w * 0.55); rect(x, HY - 14, 3, 9, ob(k, '#ffffff')); rect(x, HY - 11, 3, 2, ob(k, '#e85c50')); rect(x, HY - 16, 3, 2, L ? '#fff0b0' : ob(k, '#d85c50')); if (L) glow(x + 1, HY - 15, 7, '#ffd880', 0.35 + 0.25 * Math.sin(t * 0.8)); }
        else for (u = 0; u < 6; u++) { x = sx - 14 + u * 5; y = HY - 4 - (u * 7 % 3) * 2; rect(x, y, 4, 4, ob(k, u & 1 ? '#fff4e4' : '#ffd8c0')); hl(x, y - 1, 4, ob(k, '#e07458')); if (L) px(x + 1, y + 1, '#ffd878'); }
      });
      if ((e = evOf(c, 'liner'))) { var LY = HY + 6, lx = Math.round(-26 + e.p * 120), wc = ob(k, '#ffffff'); rect(lx, LY - 2, 26, 4, ob(k, '#3c5c90')); hl(lx + 1, LY + 2, 24, ob(k, '#c84c54')); rect(lx + 4, LY - 5, 18, 3, wc); rect(lx + 7, LY - 7, 12, 2, wc); rect(lx + 9, LY - 10, 3, 3, ob(k, '#f07050')); rect(lx + 14, LY - 10, 3, 3, ob(k, '#f07050')); if (L) for (i = 0; i < 7; i++) { px(lx + 5 + i * 2.5, LY - 4, '#ffe49c'); px(lx + 3 + i * 3, LY, '#ffd070'); } }
      /* sparkle: slow dashes on a fixed grid, dense under the sun or moon */
      var gc = tc(k, '#ffffff', '#ffe4b0', '#b8c8f8'), gv = 0.12 + 0.88 * veil(k);
      for (y = HY + 2; y < 50; y += 2) for (i = 0; i < 15; i++) {
        var hh2 = hsh(i * 13.7 + y * 3.1), gx = Math.floor(hh2 * W + i * 3), tw = Math.sin(S.g * (0.7 + hh2) + hh2 * 40), near = Math.max(0, 1 - Math.abs(gx - sp[0]) / (8 + (y - HY) * 0.9)), aa = (tw - 0.25) * (0.35 + near * 1.1) * gv;
        if (aa > 0.05) hl(gx, y, 2 + ((y - HY) >> 3), gc, Math.min(0.85, aa));
      }
      if (k.C > 0.05 && k.T < 0.95) for (i = 0; i < 9; i++) { x = Math.round(((i * 17 - S.d * 5) % 150 + 150) % 150) - 14; y = 28 + (i * 7) % 19; hl(x, y, 7 + (i % 3) * 3, mix(s0, '#ffffff', 0.3), k.C * (1 - k.T) * 0.6); }
      /* storm swell: three ranks of rolling, breaking waves */
      if (k.T > 0.03) for (i = 0; i < 3; i++) for (x = 0; x < W; x++) {
        q = (x + S.g * (5 + i * 3) + i * 13) / (30 + i * 12); u2 = q - Math.floor(q); var am = (2 + i * 2.6) * k.T, wy = Math.round(33 + i * 6 - am * Math.pow(Math.sin(PI * u2), 2) * (0.7 + 0.5 * hsh(Math.floor(q) + i * 9)));
        vl(x, wy, 8, mix(s1, s0, 0.45 - i * 0.12), k.T); if (i && u2 > 0.36 && u2 < 0.6) vl(x, wy, i + (u2 > 0.42 && u2 < 0.54 ? 1 : 0), '#e8f2fa', 0.9 * k.T); else if (u2 > 0.2 && u2 < 0.8) vl(x, wy, 1, mix(s0, '#ffffff', 0.18), 0.8 * k.T);
      }
      if (k.wf > 0.3 && k.T < 0.1) for (i = 0; i < 12; i++) { x = Math.round(((i * 23 + S.d * -3) % 140 + 140) % 140 - 6); y = 30 + (i * 7) % 18; hl(x, y, 4, '#ffffff', 0.6); }
      /* sailing boat */
      x = Math.round(((S.d * -1.1 + 40) % 260 + 260) % 260) - 20; if (k.T < 0.5) { vl(x, 26, 9, ob(k, '#7c5c78')); for (i = 0; i < 8; i++) { hl(x + 1, 26 + i, 1 + (i * 0.6 | 0), ob(k, '#ffffff', 1)); if (i > 1) hl(x - (i * 0.4 | 0) - 1, 26 + i, (i * 0.4 | 0) + 1, ob(k, '#ffb090', 1)); } hl(x - 4, 35, 10, ob(k, '#e8604c')); hl(x - 3, 36, 8, ob(k, '#f4f0e8')); }
      if ((e = evOf(c, 'dolphins'))) { var j, col = tc(k, '#406c98', '#5c4488', '#2c3c78'); for (i = 0; i < 3; i++) { var p = (e.p * 3 + i * 0.22) % 1, x0 = 12 + i * 11 + Math.floor(e.p * 3 + i * 0.22) * 6, a = env(e.p, 0.08, 0.9); if (p > 0.6) continue; var u = p / 0.6; for (j = 0; j < 11; j++) { var v = u - j * 0.04; if (v > 0 && v < 1) rect(x0 + v * 20, 41 - Math.sin(v * PI) * 9, 2, j > 1 && j < 7 ? 3 : j < 9 ? 2 : 1, col, a); if (j === 4 && v > 0 && v < 1) rect(x0 + v * 20 - 1, 39 - Math.sin(v * PI) * 9, 2, 2, col, a); } if (u < 0.2 || u > 0.8) rect(x0 + (u > 0.5 ? 12 : 0), 41, 4, 1, '#ffffff', a * 0.8); } }
      mist(k, 18, 34, sk[2], 0.9);
      /* cliff and road */
      var wh = tc(k, '#f4f8ff', '#f0c0c8', '#8c9cd8'), ln = Math.round(k.T * (3 + 1.6 * k.gust)), rk = [tc(k, '#d88c70', '#a8587c', '#4c4884'), tc(k, '#e8a480', '#c06c80', '#5c5490'), tc(k, '#bc7468', '#8c4874', '#403c78')], rc = mix(tc(k, '#d4ccd8', '#a884a4', '#5c649c'), wh, sn * 0.5), wl = tc(k, '#fff8ec', '#ffccb4', '#94a0d4'), gn = mix(tc(k, '#6cbc78', '#80587c', '#305c7c'), wh, sn * 0.8), wx, yy;
      for (x = 0; x < W; x++) {
        wx = x + rd; yy = Math.round(ry(wx));
        u2 = wx % 12; if (u2 < 0) u2 += 12; if (u2 < 7) vl(x, yy - 3, 3, wl);
        vl(x, yy, 4, k.R > 0.02 ? mix(rc, mix(k.ovA, k.ovB, 0.15 + 0.75 * n1(wx / 7, 77)), k.R * 0.8) : rc); if (((wx >> 3) & 3) === 0) px(x, yy + 2, wl);
        hl(x, yy + 4, 1, wl); vl(x, yy + 5, 2, gn);
        for (y = yy + 7; y < H; y++) { q = Math.floor((wx + (y - yy) * 1.5) / 11); px(x, y, rk[Math.floor(hsh(q * 1.3 + ((y - yy) >> 3) * 5) * 3)]); }
      }
      slots(rd, 88, 91, 14, function (n, sx, h) { /* umbrella pines and cypress behind the road */
        if (seg(sx + rd) || seg(sx + rd + 10) || seg(sx + rd - 10)) return; var b = Math.round(ry(sx + rd)), g1 = mix(tc(k, '#3c9c78', '#604878', '#244c70'), wh, sn * 0.4), g2 = mix(g1, '#ffffff', 0.18);
        if (h > 0.45) { for (i = 0; i < 17; i++) hl(sx + Math.round(ln * Math.pow(1 - i / 17, 1.6)), b - 17 + i, 2, ob(k, '#a06870')); sx += ln; hl(sx - 6, b - 18, 14, g1); hl(sx - 8, b - 20, 18, g1); hl(sx - 8, b - 19, 18, g1); hl(sx - 6, b - 21, 14, g2); hl(sx - 5, b - 22, 11, g2); hl(sx - 3, b - 23, 7, sn > 0.3 ? wh : g2); hl(sx - 4, b - 17, 9, scl(g1, 0.85)); }
        else for (i = 0; i < 17; i++) { var w3 = Math.round(2.4 * Math.sin(PI * (0.1 + i / 17 * 0.85))); u2 = Math.round(ln * Math.pow(1 - i / 17, 1.6)); hl(sx - w3 + u2, b - 17 + i, w3 * 2 + 1, g1); px(sx - w3 + u2, b - 17 + i, g2); }
      });
      /* car */
      var y1 = ry(CX + 5 + rd) + 3, y2 = ry(CX + 23 + rd) + 3, sl = (y2 - y1) / 18, cp = { r: ob(k, '#e84c48', 1), h: ob(k, '#ff8468', 1), d: ob(k, '#b03850', 1), t: ob(k, '#fff0d4', 1), g: tc(k, '#a8e0f0', '#ffc4a8', '#5c70b4', 1), p: ob(k, '#5c4470', 1), k: ob(k, '#4c4460', 1), w: ob(k, '#f4f0f0', 1), c: ob(k, '#dce8f0', 1), l: L ? '#fff4b8' : ob(k, '#ffe8a0', 1), s: ob(k, '#c88050', 1) };
      function gal(front) { /* rock gallery with arches */
        for (var x2 = 0; x2 < W; x2++) {
          var w4 = x2 + rd, g = seg(w4); if (!g) continue;
          var b2 = Math.round(ry(w4)), ed = Math.min(g[0], g[1] - g[0]), tp = Math.round(b2 - 25 - 11 * Math.min(1, Math.pow(ed / 34, 0.7)) - 2 * n1(w4 / 6, 3)), au = (g[0] % 30) - 15, op = Math.abs(au) < 11 && g[0] - au > 14 && g[1] - g[0] + au > 14 ? 14 + Math.round(Math.sqrt(121 - au * au) * 0.55) : 0;
          if (!front) { continue; }
          for (y = tp; y < b2 - op; y++) { q = Math.floor((w4 + (y - b2) * 0.8) / 12); px(x2, y, y < tp + 2 ? gn : y >= b2 - op - 2 && op ? rk[2] : rk[Math.floor(hsh(q * 1.7 + ((y - b2) >> 3) * 3) * 3)]); }
          if (!op) vl(x2, b2, 5, rk[2]);
        }
      }
      if (L) { var g0 = seg(CX + rd); for (i = 0; i < 26; i++) { q = Math.round(1 + i * 0.16); vl(CX - 1 - i, Math.round(y1) - 5 - q + (i >> 3), q * 2 + 1, '#ffe8a0', (g0 ? 0.55 : 0.42) * L * (1 - i / 26)); } }
      shear(CAR, cp, CX, y1 - sl * 5, y2 + sl * 5);
      if (L) glow(CX, Math.round(y1) - 5, 4, '#ffd880', 0.5 * L); px(CX + 27, Math.round(y2) - 5, L ? '#ff5050' : ob(k, '#d83c50', 1));
      if (k.R > 0.05) { /* red car mirrored in the wet road, spray off the wheels, working wiper */
        for (i = 3; i < 25; i++) px(CX + i, Math.round(lerp(y1, y2, i / 28)) + 1 + (i & 1), i > 10 && i < 22 ? cp.t : cp.r, 0.45 * k.R);
        [7, 24].forEach(function (w6, m) { for (var n = 0; n < 7; n++) { var p6 = (t * 1.9 + n / 7 + m * 0.4) % 1, a6 = (1 - p6) * 0.85 * k.R; rect(CX + w6 + p6 * (9 + n % 3 * 3), Math.round(m ? y2 : y1) - Math.sin(p6 * 2.6) * (2 + n % 4), n % 2 + 1, 1, '#f4faff', a6); } });
        q = Math.sin(t * 2.6) * 1.6; line(CX + 11, Math.round(y1) - 8, CX + 11 + Math.round(q), Math.round(y1) - 12, cp.k);
      }
      if (k.T > 0.05) for (i = 0; i < 2; i++) { /* breakers throwing spray over the wall */
        var pb = (t * 0.17 + i * 0.5) % 1, ib = Math.floor(t * 0.17 + i * 0.5) * 3 + i, xb = 10 + Math.round(hsh(ib) * 42) + i * 52, ub = pb / 0.5; if (ub > 1) continue; y = Math.round(ry(xb + rd));
        for (j = 0; j < 40; j++) { var hx = hsh(j * 3.7 + ib) * 2 - 1, vy = 0.5 + 0.5 * hsh(j * 9.1 + ib), up6 = Math.sin(Math.min(1, ub / vy) * PI) * 20 * vy; rect(xb + hx * (6 + ub * 12) + ub * 6, y - up6, j % 3 ? 1 : 2, j % 3 ? 2 : 2, j & 1 ? '#ffffff' : '#d4e6f4', 0.85 * k.T * (1 - ub * ub)); }
      }
      gal(true);
      fall(k, S, 63, 8, 38);
    }
  });
})();

/* ================= 5 Desert Caravan ================= */
(function () {
  var CAM = [
    '.................hh..',
    '................hhhhh',
    '......bb........hhhhh',
    '.....bbbb.......hhh..',
    '....ybbbby......hh...',
    '....ssssss.....hhh...',
    '...csysysscc...hhh...',
    '..ccssssssccc.hhh....',
    '.ccccysysccccchhh....',
    'cccccssssccccchh.....',
    'c.cccccccccccch......',
    'c..cccccccccccc......'];
  function dn(x) { return 51 - 7 * n1(x / 82, 6); }
  function mask(x, y, w) { return [n1(x / w, 2), y]; }
  W3.add({ id: 'desertcaravan', name: 'Desert Caravan', how: 'Camels plod along the dune crests with long shadows under a vast sky; wind lifts veils of sand, lanterns sway beside them at night',
    ev: [
      { id: 'mirage', mean: 700, dur: 24, ok: function (q) { return q.day && q.clear; } },
      { id: 'meteor', mean: 600, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { meteor(e, 24, 19, 62, '#ffe0c0'); } }
    ],
    draw: function (c, o) {
      var k = jwk(c, o), t = k.t, S = own(c, 'jdc', function () { return { d: rR(0, 4000), s: [] }; }), x, y, i, j, q, L = lit(k), sn = k.sa;
      S.d += k.dt;
      /* desert weather: overcast is a dust haze, storm a sandstorm wall, rain a true downpour */
      var dA = ramp(k, ['#c0a08c', '#a06c78', '#3c3460'], ['#6c6484', '#5c4874', '#201e48'], ['#b06c50', '#8c4c5c', '#40305c'], ['#b8b4c4', '#8c7898', '#3a3a68']), dB = ramp(k, ['#ecd4ac', '#e0a080', '#6a5684'], ['#b4a4ac', '#a47888', '#443c6c'], ['#e4a468', '#c47460', '#644870'], ['#ece4e4', '#dcb0b4', '#605c98']), wet = k.R * (1 - k.T);
      k.ovA = dA; k.ovB = dB; k.dust = true; k.R = wet;
      var a3 = Math.floor(S.d * 5), sk = sky3(k, 0, 46, ['#38a4d8', '#88d4e4', '#ffe8c4', '#ffdcb0'], ['#5c4ca0', '#d8609c', '#ff8c6c', '#ffcc78'], ['#101a50', '#26307c', '#50489c', '#84609c'], 16);
      /* milky way: a soft slanting band, fixed */
      var sa = clamp((0.05 - k.el) * 3, 0, 1) * veil(k);
      if (sa > 0.05) for (x = 0; x < W; x += 1) { var my = 33 - x * 0.27 + 3 * n1(x / 15, 8), mw = 3 + 3 * n1(x / 11, 9); vl(x, my - mw, mw * 2, '#a898e8', 0.13 * sa); vl(x, my - mw * 0.45, mw, '#d8c4f4', 0.16 * sa); }
      stars(k, 40, 80, 41); 
      var sp = orb(k, 82, 13, 88, 33, 82, 12, 7), wh = tc(k, '#fffaf4', '#f8c4c4', '#8c94d4');
      if (k.C > 0.02) { /* long soft dust veils; a proper cloud ceiling only for rain and snow */
        for (i = 0; i < 11; i++) { y = 3 + i * 3.6; q = 40 + hsh(i * 3) * 50; x = ((hsh(i) * 220 + S.d * (3 + (i % 4) * 2)) % 220) - 80; hl(x, y, q, dB, 0.3 * k.C); hl(x + 9, y + 1, q - 4, dB, 0.42 * k.C); hl(x + 4, y + 2, q - 22, dB, 0.24 * k.C); }
        var oc = k.C; k.C = Math.max(wet, k.N); ceiling(k, 27, S.d * 3); k.C = oc;
      }
      /* far mesas, then dunes */
      var mc = tc(k, '#d8a8b8', '#b45c88', '#4c4484');
      for (x = 0; x < W; x++) { i = (x + Math.floor(S.d * 0.9)); y = n1(i / 26, 12); y = y > 0.56 ? 8 + 4 * hsh(Math.floor(i / 60)) : y > 0.5 ? (y - 0.5) * 100 : 0; vl(x, 43 - y, y + 2, mc); if (y > 7) hl(x, 43 - Math.round(y * 0.6), 1, mix(mc, '#ffffff', 0.2)); }
      var e = evOf(c, 'mirage'); if (e) { var a = env(e.p, 0.25, 0.7) * 0.75, i, w = Math.round(Math.sin(t * 0.9)); for (i = 0; i < 9; i++) { var h = 3 + (i * 5) % 7, x = 2 + i * 6; rect(x + (i & 1 ? w : 0), 37 - h, 5, h, i & 1 ? '#fff0f0' : '#f0d0e4', a); if (i % 3 === 1) { rect(x + 1 + w, 35 - h, 3, 2, '#70c8d0', a); } rect(x, 37, 5, Math.max(1, h >> 1), '#a8e0f0', a * 0.6); } }
      function dune(fn0, off, lc, dc, rim, yb) { var T0 = [], fn = function (u) { return T0[Math.floor(u) - off + 4]; }; for (var q0 = -4; q0 < W + 52; q0++) T0.push(fn0(q0 + off)); for (var x2 = 0; x2 < W; x2++) { var y0 = Math.round(fn(x2 + off)); for (var y2 = y0; y2 < yb; y2++) { var u = x2 + off + (y2 - y0) * 1.7; px(x2, y2, y2 === y0 ? rim : fn(u + 2) < fn(u - 2) ? lc : dc); } } }
      function d1(u) { return 43 - 6 * n1(u / 36, 21); } function d2(u) { return 48 - 8 * n1(u / 52, 25); }
      var A = [tc(k, '#fcd4a4', '#f49474', '#6c5c9c'), tc(k, '#e8ac94', '#b85c80', '#4c4488')], Bc = [tc(k, '#ffcc88', '#f88460', '#645498'), tc(k, '#e09c84', '#a04c7c', '#403c80')], D = [tc(k, '#ffc478', '#ec7058', '#54488c'), tc(k, '#d88c78', '#8c4478', '#383474')];
      [A, Bc, D].forEach(function (q) { q[0] = mix(q[0], wh, sn * 0.65); q[1] = mix(q[1], wh, sn * 0.35); if (wet > 0.01) { q[0] = mix(q[0], tm(k, '#b07468', '#8c4c60', '#383064'), wet * 0.8); q[1] = mix(q[1], tm(k, '#905c68', '#6c3c60', '#2c2858'), wet * 0.8); } });
      dune(d1, Math.floor(S.d * 1.6), A[0], A[1], mix(A[0], '#ffffff', 0.2), 50);
      mist(k, 34, 48, sk[3], 0.9);
      dune(d2, Math.floor(S.d * 3), Bc[0], Bc[1], mix(Bc[0], '#ffffff', 0.25), 58);
      slots(Math.floor(S.d * 3), 170, 77, 20, function (n, sx, h) { /* palms round a pool */
        var b = Math.round(d2(sx + Math.floor(S.d * 3))) + 3; hl(sx - 12, b + 2, 26, tc(k, '#5cc4d4', '#d07c98', '#4c64b0')); hl(sx - 9, b + 3, 20, tc(k, '#84dce4', '#f0a090', '#6478c0'));
        for (i = 0; i < 2; i++) { var qx = sx - 7 + i * 12, ph = 9 + i * 4, gg = ob(k, '#3c9c70'); vl(qx, b - ph, ph + 1, ob(k, '#a0687c')); [[-1, -1], [-2, -1], [-3, 0], [-4, 1], [1, -1], [2, -1], [3, 0], [4, 1], [-1, 0], [-2, 1], [-2, 2], [1, 0], [2, 1], [2, 2], [0, -1]].forEach(function (q) { px(qx + q[0], b - ph + q[1], q[1] < 0 ? mix(gg, '#ffffff', 0.2) : gg); }); }
      });
      var fr = mix(D[0], '#ffffff', 0.28); dune(dn, a3, D[0], D[1], fr, H);
      if (k.T > 0.03) { /* the wall: billows boiling up out of the left, towering over the caravan */
        var d1c = mix(dA, '#8c5048', 0.3), d2c = mix(dA, dB, 0.45), d3c = mix(dB, '#ffd89c', 0.25);
        S.wl = (S.wl || 0) + k.dt * 5;
        for (i = 0; i < 3; i++) { var cb5 = [d1c, d2c, d3c][i], hi5 = mix(cb5, '#ffe0a8', 0.34), lo5 = scl(cb5, 0.88), ex = [88, 62, 34][i] + 4 * Math.sin(t * 0.17 + i * 2);
          rect(0, 6 + i * 5, Math.max(0, ex - 16), 44 - i * 5, cb5, k.T);
          for (j = 0; j < 9; j++) { /* heads roll up the front, swelling as they rise */
            var pj = ((j + S.wl * 0.05 * (1 + i * 0.25)) % 9) / 9, yh = 48 - pj * (47 - i * 5), xh = ex - 8 - 16 * pj * pj + 5 * hsh(j * 3.1 + i), rh = Math.round(6 + 5 * Math.sin(pj * PI) + 2 * hsh(j * 5.7 + i)), ah = k.T * clamp(pj * 8, 0, 1);
            disc(Math.round(xh), Math.round(yh), rh, hi5, ah); disc(Math.round(xh) - 1, Math.round(yh) + 2, rh - 1, cb5, ah); disc(Math.round(xh) - 3, Math.round(yh) + 4, Math.max(2, rh - 5), lo5, ah * 0.7);
          }
          for (j = 0; j < 6; j++) { xh = ((j * 19 + S.wl * (0.5 + i * 0.2)) % 114) / 114 * (ex - 6) - 6; rh = Math.round(7 + 4 * hsh(j * 4.3 + i)); yh = 9 + i * 7 - 2 * hsh(j + i * 3); disc(Math.round(xh), yh, rh, hi5, k.T); disc(Math.round(xh) - 1, yh + 2, rh - 1, cb5, k.T); disc(Math.round(xh) - 2, yh + 5, Math.max(2, rh - 5), lo5, 0.7 * k.T); }
        }
        if (k.fl > 0.02) glow(24, 20, 20, '#ffb890', k.fl * 0.4);
        dune(dn, a3, D[0], D[1], mix(D[0], '#ffffff', 0.2), H);
      }
      if (wet > 0.05) slots(a3, 34, 93, 16, function (n, sx, h) { var w = 9 + Math.round(h * 11), yp = Math.round(dn(sx + a3 + 6)) + 5 + Math.round(h * 5); hl(sx + 2, yp, w - 4, mix(dB, '#ffffff', 0.15), wet); hl(sx, yp + 1, w, dB, wet); hl(sx + 2, yp + 2, w - 3, mix(dA, dB, 0.5), wet); });
      /* wind ripples */
      for (i = 0; i < 9; i++) { x = (((i * 37 - a3) % 150) + 150) % 150 - 14; y = Math.round(dn(x + a3)) + 5 + (i * 5) % 9; hl(x, y, 7, fr, 0.4); hl(x + 3, y + 1, 7, fr, 0.25); }
      /* the train */
      S.sv = (S.sv || 0) + k.dt * 46;
      var gait = S.d * 0.8, cw = ob(k, '#c8785c', 1), cd = scl(cw, 0.8), shc = mix(D[1], '#503878', 0.3 + 0.1 * k.nightF), sA = (k.sunA > 0.5 ? 1 : 0.6) * veil(k), blk = [['#30a8a8', '#ffe07c', '#f4e4c8'], ['#d84878', '#ffd860', '#80c0d8'], ['#6c60c8', '#ffc870', '#f0a080']], lean = lerp(1.9, 0.9, clamp((k.el - 0.12) / 0.5, 0, 1));
      function shadow(rows, sx, fy, extra) { var hN = rows.length + extra; for (var jj = hN - 1; jj >= 0; jj--) { for (var ii = 0; ii < rows[0].length; ii++) { var on = jj < rows.length ? rows[jj].charAt(ii) !== '.' : ((ii === 4 || ii === 11) || ii === 5 || ii === 12) && extra > 3; if (on) { var up = hN - jj, qx = Math.round(sx + ii - up * lean), qy = Math.round(fy(sx + ii) + up * 0.42); if (((jj * 0.42) % 1) < 0.43 || true) S.s[qy * W + qx] = 1; } } } }
      S.s = []; var fy = function (q) { return dn(q + a3) + 1; }, XS = [40, 64, 88];
      for (i = 0; i < 3; i++) shadow(CAM, XS[i], fy, 7);
      S.s.forEach(function (v, id) { var qx = id % W, qy = (id / W) | 0; if (qy < H && qy > dn(qx + a3)) px(qx, qy, shc, 0.62 * sA); });
      for (i = 0; i < 3; i++) {
        var X = XS[i], ph0 = gait + i * 0.31, fa = Math.round(fy(X + 4)), fb2 = Math.round(fy(X + 12)), top = Math.round((fa + fb2) / 2) - 19 + (Math.sin(ph0 * TAU * 2) > 0.3 ? 1 : 0), b3 = blk[i];
        for (j = 0; j < 4; j++) { var hx = X + (j < 2 ? 3 : 11) + (j & 1) * 2, sw = Math.sin((ph0 + [0, 0.5, 0.25, 0.75][j]) * TAU), ft = (j < 2 ? fa : fb2) - (Math.cos((ph0 + [0, 0.5, 0.25, 0.75][j]) * TAU) > 0.6 ? 1 : 0); line(hx, top + 11, Math.round(hx + sw * 2.4), ft, j & 1 ? cd : cw); if (!(j & 1)) line(hx + 1, top + 11, Math.round(hx + 1 + sw * 1.4), top + 15, cw); }
        sprite(CAM, { h: cw, c: cw, s: ob(k, b3[0], 1), y: ob(k, b3[1], 1), b: ob(k, b3[2], 1) }, X, top);
        px(X + 18, top + 1, ob(k, '#503050', 1));
        if (k.T > 0.3) { /* wrapped load and a cloth over the neck, tails streaming */ var cl2 = ob(k, b3[0], 1), cl3 = ob(k, b3[2], 1); rect(X + 3, top + 3, 9, 6, cl2); hl(X + 4, top + 2, 7, cl3); for (j = 0; j < 8; j++) hl(X + 11 + j, top + 6 + Math.round(Math.sin(t * 5 - j * 0.8) * 1.1 * j / 8), 1, cl3); vl(X + 15, top + 3, 6, cl2); vl(X + 16, top + 2, 5, cl2); hl(X + 16, top, 4, cl2); }
        if (i) line(X - 4, top + 3, X + 1, top + 8, ob(k, '#f4d8a0', 1), 0.7);
        if (L) { var ly = top + 12, lx = X + 7 + Math.round(Math.sin(t * 1.3 + i) * 0.8); glow(lx, ly, 6, '#ff9c3c', 0.45 * L); rect(lx, ly - 1, 2, 2, '#ffeca8'); }
      }
      /* leader with staff */
      var fx = 114, ff = Math.round(fy(fx + 2)), rb = ob(k, '#f8f0e0', 1), st2 = Math.sin(gait * TAU); line(109, ff - 17, fx, ff - 8, ob(k, '#f4d8a0', 1), 0.7);
      if (k.T > 0.4) { /* leaning into the wind, scarf flying */ for (j = 0; j < 12; j++) hl(fx + 4 - Math.round(j * 0.55) + (j > 8 ? -1 : 0), ff - 1 - j, j > 8 ? 4 : 5, j > 7 ? ob(k, '#3c78c0', 1) : rb); for (j = 0; j < 9; j++) px(fx - 1 + j, ff - 11 + Math.round(Math.sin(t * 5 - j * 0.7) * 1.2), ob(k, '#68a8e0', 1)); vl(fx + 7, ff - 11, 12, ob(k, '#8c5870', 1)); } else {
      rect(fx, ff - 10, 4, 8, rb); vl(fx + 3, ff - 9, 7, scl(rb, 0.8)); rect(fx, ff - 13, 4, 3, ob(k, '#3c78c0', 1)); px(fx + 3, ff - 12, ob(k, '#c88468', 1)); px(fx - 1, ff - 11, ob(k, '#3c78c0', 1)); px(fx + 1 + Math.round(st2), ff - 2, rb); px(fx + 2 - Math.round(st2), ff - 2, rb); px(fx + 1 + Math.round(st2), ff - 1, cd); px(fx + 2 - Math.round(st2), ff - 1, cd); vl(fx + 5, ff - 12, 12, ob(k, '#8c5870', 1)); }
      /* blowing sand */
      if (k.T > 0.03) for (i = 0; i < 26; i++) { x = Math.round(((hsh(i * 3) * 170 + S.sv * (1 + (i % 4) * 0.25)) % 170) - 30); y = 24 + Math.floor(hsh(i * 7) * 39); hl(x, y, 9 + i % 5 * 3, i & 1 ? '#ffe0ac' : '#d89464', (i & 1 ? 0.6 : 0.5) * k.T * (0.35 + 0.65 * clamp((k.el + 0.4), 0, 1))); }
      var sv = clamp((k.wf - 0.12) * 1.3, 0, 0.5) * (1 - wet); if (sv > 0) for (i = 0; i < 7; i++) { x = Math.round(((i * 29 + k.dr * 2.2 * (1 + i % 3 * 0.3)) % 170 + 170) % 170 - 30); y = 38 + (i * 11) % 22; hl(x, y, 26, fr, sv * 0.5); hl(x + 7, y - 1, 16, fr, sv * 0.35); }
      var oT = k.T; k.T = 0; fall(k, S, 62, 0, 46); k.T = oT;
    }
  });
})();

/* ================= 6 City Tram ================= */
/* Twelve pages of one tram line under the same castle:
   clear  - summer fete: open-sided tram, waving passengers, fountains, parasols, bunting
   cloudy - autumn market under a soft plain grey sky: stalls, amber trees letting go of their leaves
   rain   - the street is a mirror: glowing tram, shop signs and umbrellas hang upside down in it
   snow   - plough tram throwing a white arc past the Christmas market, children on sledges
   storm  - shuttered hill street, streams along kerbs and rails, one headlamp climbing toward a gap of light
   windy  - harbour flag day: flags and pennants stream in travelling gusts, blossom pours, a hat is chased
   partly - the river bridge: rowing boats, light pools running along the houses, parasols that open in the sun
   fog    - avenue of lamps in the white; a blue tram's headlamp grows, passes and is gone; a mounted policeman on the far avenue
   downpour - silver flood: spouts gush, the tram ploughs a wave, ducks swim down the high street
   hail   - market in cold bright light: white balls bounce off awnings, roof and road, everybody ducks
   sleet  - thaw: sweeper car in the slush, icicles dripping, a snowman giving up, somebody slipping
   lightning - dry violet evening on the high viaduct, watchers at the parapet, far flashes behind the castle */
(function () {
  var MIST = new Float32Array(281), slots0 = slots, tm0 = tm, SNAP = new Uint8Array(W * H * 3), SNAP2 = new Uint8Array(W * H * 3), SUNX = 97, EL = { day: 0.72, dusk: 0.12, night: -0.45 }, HR = { day: 0, dusk: 1, night: 2 };
  /* evening and night are lit anew, page by page: sky at dusk, sky at night, shade colour and depth at dusk and at night, how much sun and moon get through */
  var EV = {
    clear: { u: ['#1c5c68', '#8cac74', '#ffd450'], n: ['#081024', '#101c40', '#22325c'], us: ['#183840', 0.55], ns: ['#0a1430', 0.66], sun: 1, moon: 1, g: '#5c6458', gn: '#252c48', cu: '#203038', cn: '#28345c' },
    partly: { u: ['#38708c', '#d8b48c', '#ffa83c'], n: ['#0c1c30', '#16304a', '#2c5068'], us: ['#2c3850', 0.5], ns: ['#0c2034', 0.64], sun: 1, moon: 0.9, g: '#746858', gn: '#2c3444', cu: '#343848', cn: '#284054' },
    windy: { u: ['#22406c', '#8c7888', '#ff9858'], n: ['#0a1038', '#1a2458', '#34407c'], us: ['#38283c', 0.5], ns: ['#10143c', 0.64], sun: 0.9, moon: 1, g: '#645860', gn: '#282c50', cu: '#38283c', cn: '#303870' },
    cloudy: { u: ['#3c4854', '#566470', '#76848c'], n: ['#1c2026', '#30363c', '#54564e'], us: ['#303c48', 0.55], ns: ['#14181f', 0.64], sun: 0.25, moon: 0, g: '#4e5860', gn: '#282a30', cu: '#36404a', cn: '#22262e' },
    fog: { u: ['#8c908c', '#b8ae98', '#e0c898'], n: ['#343a48', '#565a64', '#86785e'], us: ['#ac9c80', 0.45], ns: ['#383c48', 0.58], sun: 0, moon: 0, g: '#aca490', gn: '#50505a', cu: '#4c5454', cn: '#262a34' },
    rain: { u: ['#1c3458', '#34587c', '#5c88a4'], n: ['#0c1430', '#1c2c58', '#2c4470'], us: ['#142848', 0.58], ns: ['#081028', 0.66], sun: 0, moon: 0, g: '#1c3050', gn: '#0e1630', cu: '#1a2c48', cn: '#0e1830' },
    downpour: { u: ['#304444', '#4c6864', '#84a090'], n: ['#122226', '#203c40', '#38605e'], us: ['#203636', 0.54], ns: ['#0c1e22', 0.64], sun: 0, moon: 0, g: '#445854', gn: '#1a2e34', cu: '#243634', cn: '#10201f' },
    hail: { u: ['#2c5078', '#88a8ac', '#fcecc0'], n: ['#0c2038', '#1c4060', '#40708c'], us: ['#28405c', 0.48], ns: ['#0e2844', 0.6], sun: 0.85, moon: 0.8, g: '#74848c', gn: '#2a425c', cu: '#2c404c', cn: '#28486c' },
    sleet: { u: ['#505c66', '#74828c', '#98a4a8'], n: ['#1c242c', '#303c48', '#4c5a64'], us: ['#444f5a', 0.52], ns: ['#182028', 0.62], sun: 0, moon: 0, g: '#606a72', gn: '#2a3038', cu: '#3a4652', cn: '#182028' },
    snow: { u: ['#203c84', '#4470b4', '#94bce4'], n: ['#0c143c', '#1c2c68', '#3c5094'], us: ['#2c50a0', 0.48], ns: ['#16245c', 0.58], sun: 0, moon: 0, g: '#5c74a0', gn: '#303c6c', cu: '#5474ac', cn: '#38488c' },
    lightning: { u: ['#54264a', '#c85a4c', '#ffc068'], n: ['#181030', '#2c1c44', '#50305c'], us: ['#241624', 0.6], ns: ['#17122c', 0.62], sun: 0, moon: 0, g: '#44323c', gn: '#1c1830', cu: '#2c1c34', cn: '#1e1836' },
    storm: { u: ['#283c3c', '#5c6c50', '#d8b04c'], n: ['#12282c', '#204044', '#407072'], us: ['#263a40', 0.54], ns: ['#122a2e', 0.62], sun: 0, moon: 0, g: '#2c3a3c', gn: '#14262c', cu: '#2c3e42', cn: '#13282e' }
  };
  if (W3.strip === undefined) W3.strip = false; /* true: leave out cloud, rain, flakes and lightning */
  var LOT = 19, STOP = 470, TW = 47, CX = 90, HB = 42, SX = 106,
    FC = ['#ffd49c', '#a8dcd0', '#f8b0a4', '#c4c0ec', '#fff0cc', '#a4cce8', '#f0b8cc', '#d0e4a8'], RF = ['#d46850', '#a85c88', '#5c84b0', '#cc7c5c'],
    COAT = ['#d8587c', '#4878c0', '#e09038', '#50a07c', '#8c60b0', '#e8d060'], BR = ['#ffd048', '#f05868', '#50c0e0', '#fff0e0', '#a878f0', '#58d090'], SIGN = ['#ff5c8c', '#50e0d8', '#ffc040', '#9c80ff', '#70e078'],
    PG = {
      clear: { v: 9, tx: 56, cb: 28, tint: null },
      cloudy: { v: 8, tx: 54, cb: 28, tint: ['#d0bca8', 0.16] },
      rain: { v: 7, tx: 52, cb: 28, tint: ['#34549c', 0.34], L: 0.95 },
      snow: { v: 7, tx: 40, cb: 28, tint: ['#dcdcf6', 0.16], L: 0.6 },
      windy: { v: 8, tx: 50, cb: 28, tint: null },
      partly: { v: 7, tx: 46, cb: 28, tint: null },
      fog: { v: 5, tx: 34, cb: 28, tint: ['#d8d8e0', 0.2], L: 1 },
      downpour: { v: 6, tx: 42, cb: 28, tint: ['#8ca4b0', 0.26], L: 0.7 },
      hail: { v: 6, tx: 44, cb: 28, tint: ['#d0e8f0', 0.14] },
      sleet: { v: 6, tx: 40, cb: 28, tint: ['#9c98ac', 0.24], L: 0.5 },
      lightning: { v: 3, tx: 22, cb: 28, tint: ['#443c78', 0.42], L: 1 },
      storm: { v: 3.6, tx: 34, cb: 28, tint: ['#35566a', 0.5], L: 0.7 }
    };
  function streak(x, y, w, th, col, a) { /* long tapering break in the overcast, one crisp and one dissolving end */
    for (var i = 0; i < w; i++) { var u = i / w, h = th * Math.pow(u, 0.35) * Math.pow(1 - u, 1.2) * (1.1 + 0.6 * n1(i / 13, 5)), n = Math.round(h); if (n > 0) vl(x + i, y - (n >> 1) + Math.round(i * 0.02), n, col, a); }
  }
  function brolly(x, y, col, r) { var j, w, hi = mix(col, '#ffffff', 0.35); for (j = 0; j < Math.ceil(r * 0.7); j++) { w = Math.round(r * Math.sqrt(1 - Math.pow(1 - (j + 0.7) / (r * 0.7 + 0.3), 2))); hl(x - w, y + j, w * 2 + 1, col); hl(x - w, y + j, w, hi, 0.5); } px(x, y - 1, col); }
  /* wind arrives in waves: a front crosses the street from the left, then a lull */
  function gust(k, x) { var u = (k.t * 40 - x) / 190, n = Math.floor(u); u -= n; return clamp((0.12 + (0.7 + 0.3 * hsh(n * 3.1)) * (u < 0.2 ? smooth(u / 0.2) : smooth((1 - u) / 0.62))) * (0.8 + k.wind / 120) * (k.air === undefined ? 1 : k.air), 0, 1.1); }
  function smooth(q) { q = clamp(q, 0, 1); return q * q * (3 - 2 * q); }
  function flag(k, x, y, len, ht, cols, g, vert) { /* cloth hung from its hoist: droops in the lull, streams in the gust */
    var th = lerp(1.25, 0.04, clamp(g * 1.25, 0, 1)), cx = Math.cos(th), sy = Math.sin(th), i, j, q, yy, last = -99, xx;
    for (i = 0; i < len; i++) { xx = Math.round(x + i * cx); q = Math.sin(i * 0.62 - k.t * 7.5 + x * 0.3); yy = Math.round(y + i * sy * 0.8 + q * (0.3 + g) * Math.min(1, i / 5)); if (xx === last) continue; last = xx;
      for (j = 0; j < ht; j++) { var cc = cols[vert ? Math.min(cols.length - 1, Math.floor(i * cols.length / len)) : Math.min(cols.length - 1, Math.floor(j * cols.length / ht))]; px(xx, yy + j, q > 0.45 ? mix(cc, '#ffffff', 0.22) : q < -0.5 ? scl(cc, 0.86) : cc); } }
  }
  function spin(cx, cy, a, parts) { /* tumbling thing: parts [x, y, w, h, colour] turned round its middle, no flipping */
    var co = Math.cos(a), si = Math.sin(a), i, u, v, e; for (i = 0; i < parts.length; i++) { e = parts[i]; for (v = 0.25; v < e[3]; v += 0.5) for (u = 0.25; u < e[2]; u += 0.5) px(Math.floor(cx + (e[0] + u) * co - (e[1] + v) * si), Math.floor(cy + (e[0] + u) * si + (e[1] + v) * co), e[4]); }
  }
  var SK = { clear: [['#48acec', '#90d4f4', '#e4f4ec'], ['#6450ac', '#ec7494', '#ffcc88'], ['#142058', '#2c3884', '#5858a4']],
      cloudy: [['#b0bac4', '#d4d0cc', '#f4e0c4'], ['#8c7c9c', '#d09ca0', '#f4c49c'], ['#2c3454', '#484c70', '#74688c']],
      rain: [['#4c68a4', '#6884b8', '#8ca4c8'], ['#443c80', '#7c5494', '#c07898'], ['#141c4c', '#242e6c', '#3c4488']],
      snow: [['#b4bce4', '#dcd4ec', '#ffe0cc'], ['#8074b8', '#d898b8', '#ffc4a0'], ['#28346c', '#4c4c8c', '#8070a8']],
      windy: [['#2c94e0', '#70c8f4', '#d8f4f4'], ['#5454bc', '#f0709c', '#ffd890'], ['#101c5c', '#28409c', '#5c68b4']],
      partly: [['#3ca0ec', '#84d0f8', '#f0f8e8'], ['#5c50b4', '#f4809c', '#ffd890'], ['#14205c', '#2c3c90', '#5860ac']],
      fog: [['#c4ccd8', '#e0e2e6', '#f6eee2'], ['#a894b4', '#dcb0b4', '#f8d0b0'], ['#30385c', '#4c5278', '#807890']],
      downpour: [['#94a8b0', '#b8c8cc', '#dce6e2'], ['#746c90', '#a88ca4', '#dcb0ac'], ['#202c48', '#34445c', '#54687c']],
      hail: [['#84bcd8', '#c4ecec', '#fffce0'], ['#7868b4', '#e098b8', '#ffe0a8'], ['#1c3064', '#345488', '#6890a8']],
      sleet: [['#8894ac', '#b0b2c0', '#ecd8b4'], ['#70688c', '#ac8898', '#ecb088'], ['#283050', '#444868', '#746c80']],
      lightning: [['#54489c', '#b070b0', '#ffb478'], ['#382c70', '#8c4488', '#ff8060'], ['#12123c', '#302c68', '#70508c']],
      storm: [['#90acac', '#d4d8a0', '#ffe8a0'], ['#6c5474', '#c4785c', '#ffbc60'], ['#24384c', '#40606c', '#84a088']] },
    HZ = { clear: 0, cloudy: 0.12, partly: 0, fog: 0.74, downpour: 0.5, hail: 0.06, sleet: 0.42, lightning: 0, rain: 0.22, snow: 0.12, storm: 0, windy: 0 };
  /* everything that depends on the page is held as weights that ease on their own clocks: S.w2 sky, light and air, S.w3 ground, S.pr what falls.
     Places (S.seg) are strung along the line and roll in from the right; a tall house on the near side (S.sm) covers each join and the tram behind it. */
  /* the line is dead level; only the storm page climbs, one pixel in three all the way */
  var LEV = { partly: 37, lightning: 37, fog: 49, hail: 49, sleet: 49, downpour: 47, rain: 41 };
  function level(id, q) { return id === 'storm' ? 69.4 - q / 3 : LEV[id] || 52; }
  /* the tram on the hill is its own drawing, turned to the slope and smoothed: parts are laid down once as [dx, dy, cover, part, share, ...] */
  var HILL = null, HC = 3 / Math.sqrt(10), HS = 1 / Math.sqrt(10);
  function hillPart(u, v, cx, cv) {
    if (v < 0) return '';
    var w, a;
    if (u < 0 || u > 47 || v > 20.4) return '';
    if (v < 2) return u < 0.6 || u > 46.4 ? '' : 'rdk';
    if (v >= 18) return u < 2.6 || u > 44.4 ? '' : 'rf';
    if (v >= 16) return u < 1 || u > 46 ? '' : 'red';
    /* windows and doors stand upright, one every six columns, two steps of the slope apart: all alike to the pixel */
    var d = cx === -18 || cx === -17 || cx === -16 || cx === -15 || cx === -14 ? cx + 18 : cx >= 0 && cx < 5 ? cx : -1;
    if (d >= 0) { if (v > 15.4 || v < 3) return 'red'; return cv > 5.2 && cv < 14.4 && (d === 1 || d === 3) ? 'wn' : 'crm'; }
    if (u > 45.4 && v > 3.6 && v < 7) return 'lmp';
    if (u < 0.9 && v > 3.6 && v < 6) return 'tail';
    if (v < 8) return v > 5 && v < 6.1 ? 'gld' : 'red';
    if (cv > 9 && cv < 14.8) for (w = 0; w < 5; w++) { a = cx - [-24, -12, -6, 6, 12][w]; if (a >= 0 && a < 5) return w !== 2 && (a === 2 || a === 3) && cv < 12.9 ? 'p' + (w > 2 ? w - 1 : w) : 'wn'; }
    return 'crm';
  }
  function hillCar() {
    HILL = []; for (var y = -30; y < 16; y++) for (var x = -30; x < 30; x++) { var m = {}, n = 0, i, j, p, e; for (j = 0; j < 4; j++) for (i = 0; i < 4; i++) { var dx = x + (i + 0.5) / 4, dy = y + (j + 0.5) / 4; p = hillPart(23.5 + dx * HC - dy * HS, -dx * HS - dy * HC, x, -(x + 0.5) * HS - (y + 0.5) * HC); if (p) { m[p] = (m[p] || 0) + 1; n++; } } if (n < 2) continue; e = [x, y, n / 16]; i = 0; for (p in m) if (m[p] > i) { i = m[p]; j = p; } e.push(j, 1); HILL.push(e); }
  }
  /* soft patches lying flat on the ground, 0-1 */
  /* the ground pattern is fixed to the street, so every column is worked out once and kept while it rolls by */
  var PCH = {};
  function patch(x, y, s) { if (y < 0 || y > 63 || x !== Math.floor(x)) return patch0(x, y, s); var e = PCH[s] || (PCH[s] = { v: new Float32Array(256 * 64), g: new Float64Array(256 * 64).fill(-1e9) }), i = (x & 255) * 64 + y; if (e.g[i] !== x) { e.g[i] = x; e.v[i] = patch0(x, y, s); } return e.v[i]; }
  function patch0(x, y, s) { var r = y / 3.2, i = Math.floor(r), f = r - i; f = f * f * (3 - 2 * f); return lerp(n1(x / 9 + hsh(i * 3.7) * 40, s + i), n1(x / 9 + hsh(i * 3.7 + 3.7) * 40, s + i + 1), f); }
  function draw(c, o, k0, S) {
    var k = Object.create(k0), t = k.t, st = !W3.strip, w2 = S.w2, w3 = S.w3, pr = S.pr, P2 = [], P3 = [], p9;
    k.C = k.R = k.T = k.N = 0; k.fl = 0; k0.air = lerp(0.35, 1, w2.windy);
    for (p9 in PG) { if (w2[p9] > 0.004) P2.push(p9); if (w3[p9] > 0.004) P3.push(p9); }
    function wm(P, w, f) { var r = 0, g = 0, b = 0, s = 0, i, e, v; if (P.length === 1) return C(f(P[0])); for (i = 0; i < P.length; i++) { e = C(f(P[i])); v = w[P[i]]; r += e[0] * v; g += e[1] * v; b += e[2] * v; s += v; } return s ? [(r / s + 0.5) | 0, (g / s + 0.5) | 0, (b / s + 0.5) | 0] : [0, 0, 0]; }
    function wn1(P, w, f) { var s = 0, i; for (i = 0; i < P.length; i++) s += w[P[i]] * f(P[i]); return s; }
    var FL = [['#f04850', '#fff4e0'], ['#2c84d8', '#ffd850'], ['#30b080', '#fff4e0'], ['#ffc030', '#f07038'], ['#8458d8', '#ffc8e0']];
    function fc(n) { return FL[((n % 5) + 5) % 5].map(function (a) { return mix(ob5(a, 1), a, 0.4 * nt); }); }
    var el = k.el, dayOnly = el >= 0.57, D = el >= 0.12 ? 1 - smooth((el - 0.12) / 0.45) : 1 - smooth((0.12 - el) / 0.42), N = smooth((0.12 - el) / 0.42),
      shU = wm(P2, w2, function (p) { return EV[p].us[0]; }), aU = wn1(P2, w2, function (p) { return EV[p].us[1]; }), shN = wm(P2, w2, function (p) { return EV[p].ns[0]; }), aN = wn1(P2, w2, function (p) { return EV[p].ns[1]; }), sunG = D * wn1(P2, w2, function (p) { return EV[p].sun; }), moonG = N * wn1(P2, w2, function (p) { return EV[p].moon; });
    /* day, dusk and night colour of a thing: the evening sun is behind the town, so all we see is in the page's own shade, and what glows is painted on top */
    function tm(kk, d, u, n) { return dayOnly ? tm0(kk, d, u, n) : tm0(kk, d, mix(d, shU, aU), mix(n, shN, 0.4)); }
    var L = Math.max(S.lm, wn1(P2, w2, function (p) { return PG[p].L || 0; })), rd = Math.floor(S.d), TX = Math.round(S.tx), nt = k.nightF, tA = 0, tC = [0, 0, 0];
    P2.forEach(function (p) { var g = PG[p].tint, e, v; if (!g) return; e = C(g[0]); v = g[1] * w2[p]; tA += v; tC[0] += e[0] * v; tC[1] += e[1] * v; tC[2] += e[2] * v; }); if (tA > 0) tC = [tC[0] / tA, tC[1] / tA, tC[2] / tA];
    if (L < 0.02) L = 0;
    var OBC = {}; function ob5(col, keep) { if (typeof col !== 'string') return ob6(col, keep); var ky = keep ? col + '1' : col; return OBC[ky] || (OBC[ky] = ob6(col, keep)); }
    function ob6(col, keep) { var r = scl(col, 1); if (tA > 0) r = mix(r, tC, tA * (keep ? 0.22 : 1)); return dayOnly ? r : tm0(k, r, mix(col, shU, aU * (keep ? 0.7 : 1)), mix(col, shN, aN * (keep ? 0.76 : 1))); }
    var Lw = smooth(L / 0.4); /* lamplight inside, 0-1 */
    function on(h) { return S.lq > 0 && h < S.lq * 1.05; } function onA(h) { return S.lq > 0 ? clamp((S.lq * 1.05 - h) * 20, 0, 1) : 0; } function onH(h) { return S.lq > 0 ? clamp((Math.min(S.lq * 1.05, 1.05 - 0.72 * N) - h) * 20, 0, 1) : 0; } /* by night most houses are dark */ /* lamps come on one by one */
    function segAt(q) { for (var i = 0; i < S.sm.length && q >= S.sm[i]; i++); return S.seg[i].pg; } function gyA(q) { return Math.round(level(segAt(q), Math.round(q))); }
    var wh = tm0(k, '#fdfcff', w3.snow > 0.3 ? '#c8dcfc' : '#b4c4d8', '#90a4dc');
    var fx = TX + TW;

    /* ---- sky: each page has its own light ---- */
    var sk = [0, 1, 2].map(function (i) { return wm(P2, w2, function (p) { var s = SK[p]; return tm0(k, s[0][i], EV[p].u[i], EV[p].n[i]); }); });
    var hz = wn1(P2, w2, function (p) { return HZ[p]; }), LF = 0, ln = 0;
    function hzc(col, f) { return mix(col, sk[1 + (f > 0 ? 1 : 0)], hz); }
    /* one far strike about every seven seconds: swells and dies away, never strobes */
    if (w2.lightning > 0.1) { var q0 = t / 7.4; ln = Math.floor(q0); q0 = (q0 - ln) * 7.4; LF = (q0 < 0.35 ? q0 / 0.35 : Math.exp(-(q0 - 0.35) * 1.25)) * (0.6 + 0.4 * hsh(ln)) * w2.lightning; if (LF < 0.02) LF = 0; }
    back();
    /* which hour a thing belongs to is settled while it is still out of sight, so evening people come in from ahead and day people roll away behind */
    function hourOf(key, n) { var m = S.lat[key] || (S.lat[key] = {}), e = m[n], z, u; if (!e || t - e.t > 0.6 || t < e.t) { e = m[n] = { h: S.hour, t: t }; z = 0; for (u in m) z++; if (z > 50) for (u in m) if (Math.abs(t - m[u].t) > 5) delete m[u]; } e.t = t; return e.h; }
    function hslots(off, sp, seed, m, cb) { slots(off, sp, seed, m, function (n, sx, h) { var hr = hourOf(seed + '/' + sp, n); if (sx > clip.x0 - 90 && sx < clip.x1 + 60) cb(n, sx, h, hr); }); }
    /* low light catches the outline of whatever stands against the sky: gold from the sun, silver from the moon */
    function rims(snap, x0, x1, y0, y1, a) {
      if (sunG < 0.03 && moonG < 0.03) return; var x, y, p, pr0 = -1, top, f, gs, gm;
      for (x = x0; x < x1; x++) { for (y = y0; y < y1; y++) { p = (y * W + x) * 3; if (Math.abs(fb[p] - snap[p]) + Math.abs(fb[p + 1] - snap[p + 1]) + Math.abs(fb[p + 2] - snap[p + 2]) > (y0 ? 34 : 6)) break; } top = y;
        f = (x - SUNX) / 34; gs = a * sunG * (0.22 + 0.78 * Math.exp(-f * f)); gm = a * moonG * 0.5 * (x > 70 ? 0.6 : 1);
        if (top < y1) { if (gs > 0.02) px(x, top, '#ffd870', gs); if (gm > 0.02) px(x, top, '#b8ccff', gm); }
        if (pr0 >= 0 && Math.abs(top - pr0) > 1 && Math.abs(top - pr0) < 26) { if (top > pr0) { if (x - 1 < SUNX && gs > 0.02) vl(x - 1, pr0, top - pr0, '#ffc850', gs * 0.8); if (x - 1 < 70 && gm > 0.02) vl(x - 1, pr0, top - pr0, '#b8ccff', gm * 0.7); } else { if (x > SUNX && gs > 0.02) vl(x, top, pr0 - top, '#ffc850', gs * 0.8); if (x > 70 && gm > 0.02) vl(x, top, pr0 - top, '#b8ccff', gm * 0.7); } }
        pr0 = top; }
    }
    function back() {
      var x, y, i, j, n, q, v, w, cw;
      sky3(k, 0, 46, sk, sk, sk, 15);
      v = w2.clear + w2.windy + w2.partly; q = Object.create(k); q.C = (1 - v) / 1.15; if (v > 0.03) stars(q, 30, 34, 19);
      w = w2.hail; v += w; if (v > 0.03) { q.C = v > 0.99 ? 0 : (1 - v) / 1.15; n = v + w2.fog; j = w2.fog / n; i = w / n; n = w2.partly / n; orb(q, 68 - 2 * n - 10 * i - 2 * j, 9 + 3 * n + 12 * i + 4 * j, SUNX, 19, Math.round(70 - 10 * i - 4 * j), Math.round(9 + 12 * i + 4 * j), i > 0.5 ? 3 : 4); }
      if ((w = w2.fog) > 0.02) { n = w + v; i = clamp((k.el - 0.12) / 0.5, 0, 1); q = v - w2.hail; j = k.sunA; x = Math.round((66 * w + (70 - (2 * q + 2 * w2.partly) * i * j) * q + 60 * w2.hail) / n); y = Math.round((13 * w + lerp(9, lerp(20, 9, i), j) * q + 21 * w2.hail) / n); glow(x, y, 15, tm0(k, '#fff4d0', '#ffe0b0', '#686c80'), 0.22 * w * (1 - D)); disc(x, y, 4, tm0(k, '#fffcf0', '#ffe8c0', '#8c90a0'), w * w * (1 - D) * (1 - N)); if (D > 0.02) glow(SUNX, 26, 44, '#ffb040', 0.34 * w * D); }
      if (sunG > 0.03) { var gX = k.el > 0.12 ? lerp(70, SUNX, D) : SUNX, gY = k.el > 0.12 ? lerp(9, 19, D) : 19; glow(gX, gY + 3, 40, '#ff9c28', 0.34 * sunG); glow(gX, gY + 1, 15, '#ffe070', 0.4 * sunG); if (k.el < 0.2) disc(SUNX, 19, 4, '#fff0a0', clamp((k.el + 0.02) * 9, 0, 1) * smooth((D - 0.8) * 5) * sunG); }
      if ((w = w2.windy) > 0.02) { if (k0.C > 0.02) for (y = 0; y < 48; y++) hl(0, y, W, tm(k, y < 20 ? '#a8bccc' : '#d0dce0', '#a88cac', '#38446c'), 0.5 * k0.C * w * (1 - y / 90));
        if (st) { var w1c = tm0(k, '#ffffff', '#6c4458', '#48548c'), w2c = tm0(k, '#d4e8f4', '#ffa040', '#7c90cc'); [[10, 15, 54, 10, 13], [128, 25, 30, 4, 9], [190, 11, 36, 4, 11]].forEach(function (a) { var x0 = ((a[0] + t * a[4]) % 250) - 70, i, h; for (i = 0; i < a[2]; i++) { h = a[3] * Math.pow(i / a[2], 1.1) * Math.pow(1 - i / a[2], 0.45) * (1.3 + 0.9 * n1((i + a[0]) / 9, 47)); h = Math.round(h * 1.3); if (h < 1) continue; vl(x0 + i, a[1] - h, h, w1c, w); if (h > 3 && dayOnly) vl(x0 + i, a[1] - 2, 2, w2c, w); if (!dayOnly) { /* torn underneath and lit from below */ var tn = Math.round((D + N) * (1 + 3 * n1((i + a[0] * 3) / 5, 12)) * Math.min(1, h / 4)); if (h > 3) vl(x0 + i, a[1] - 2 + Math.round(1.4 * (D + N)), 2 - Math.round((D + N) * n1((i + a[0]) / 4, 31)), w2c, w); vl(x0 + i, a[1], tn - 1, w1c, w); if (tn > 1) vl(x0 + i, a[1] + tn - 1, 1, w2c, w); } } }); } }
      if ((w = w2.clear) > 0.02 && st) { cw = tm0(k, '#ffffff', '#ffe488', '#38487c'); q = Math.floor(t * 0.8 + S.d * 0.05); streak(((20 + q) % 190) - 50, 22, 46, 3, cw, 0.75 * w); streak(((130 + q) % 190) - 50, 14, 30, 2, cw, 0.6 * w); }
      if ((w = w2.cloudy) > 0.02 && st) { q = t * 0.7 + S.d * 0.04; var c1 = tm0(k, '#98a4b4', '#28323c', '#0e1216'), c2 = tm0(k, '#f4ece0', '#8c9aa0', '#3c444c'); if (D > 0.02) for (x = 0; x < W; x++) { n = 2.6 * n1((x - t * 0.4) / 19, 68) * clamp((x - 30) / 40, 0, 1); if (n > 0.5) { vl(x, 28 - (n > 1.8 ? 1 : 0), Math.round(n), '#ffc060', D * w); } } streak(((10 + q) % 240) - 90, 7, 88, 6, c1, 0.45 * w); streak(((150 + q * 0.7) % 240) - 90, 13, 70, 3, c2, 0.65 * w); streak(((90 + q * 1.3) % 240) - 90, 19, 100, 3, c1, 0.28 * w); }
      if ((w = w2.rain) > 0.02 && st) { q = t * 1.1 + S.d * 0.05; streak(((40 + q) % 250) - 110, 5, 110, 8, tm0(k, '#3c5490', '#40506c', '#040814'), 0.6 * w); streak(((190 + q * 0.7) % 250) - 110, 14, 76, 2, tm0(k, '#b0c4dc', '#4c7494', '#283c64'), 0.5 * w); }
      if ((w = w2.snow) > 0.02) { for (y = 14; y < 40; y++) hl(0, y, W, tm0(k, '#fff0dc', '#d0e4f8', '#6078b8'), 0.3 * w * (y - 14) / 26); }
      if ((w = w2.storm) > 0.01 && st) { var sx0 = (1 - smooth(w)) * 80; /* one great shelf driving in from the left, its lip lit by the gap it has not reached yet */
        var m1 = tm0(k, '#3c5060', '#0c1418', '#03070a'), m2 = tm0(k, '#50687a', '#18262a', '#0a1418'), m3 = tm0(k, '#d4d8a4', '#ecbc50', '#5c8480'), rl = t * 0.35, sa = smooth(w * 3);
        for (x = 0; x < W; x++) { q = Math.max(0, 1 - (x + sx0) / 76); if (!q) break; var lip = 34 * Math.pow(q, 0.7) + 2.5 * (n1((x - rl) / 21, 61) - 0.5) + 1.2 * n1((x - rl) / 5, 62), yl = Math.round(lip); vl(x, 0, yl, m2, sa); vl(x, 0, Math.round(lip * 0.66 + 5 * (n1((x - rl * 0.6) / 37, 63) - 0.5)), m1, sa); vl(x, yl, 1, m3, 0.75 * sa * clamp((x - 12) / 40, 0, 1));
          if (x + sx0 < 58) vl(x, yl, 46 - yl, m2, 0.62 * w * (1 - (x + sx0) / 58) * (0.75 + 0.5 * n1((x + yl) / 7, 64))); }
        if (k0.fl > 0.02) glow(34 + (k.s.lx % 30), 12, 22, '#b8c4ff', k0.fl * 0.4 * w); }
      function cloud(x0, yb, w, h, sd, a, b2, al) { for (var i = 0; i < w; i++) { var u = i / w, pk = 0.42 + 0.2 * hsh(sd), sl = function (m, r) { var v = Math.abs((u - m) / r); return v >= 1 ? 0 : Math.pow(1 - v * v * v, 0.6); }, e = Math.max(0.42 * sl(0.5, 0.5), 0.74 * sl(pk, 0.27), sl(pk + 0.09, 0.13)), n = Math.round(h * e * (0.9 + 0.25 * n1((i + sd * 9) / 7, sd))); if (n < 1) continue; vl(x0 + i, yb - n, n, a, al); if (n > 3) vl(x0 + i, yb - Math.min(2, n >> 2) - 1, Math.min(2, n >> 2) + 1, b2, al); } }
      if ((w = w2.partly) > 0.02 && st) { var pa = tm0(k, '#ffffff', '#5c6474', '#34506c'), pb = tm0(k, '#c4dcf0', '#ffb450', '#7ca0bc'); [[20, 15, 50, 10, 1], [118, 24, 34, 6, 2], [178, 11, 42, 7, 3]].forEach(function (a) { cloud(Math.round((a[0] + t * 3.4) % 230 - 60), a[1], a[2], a[3], a[4], pa, pb, w); }); }
      if ((w = w2.downpour) > 0.02 && st) for (x = 0; x < W; x++) { q = n1((x + t * 2) / 17, 33) - 0.35; if (q > 0) vl(x, 0, 48, tm0(k, '#8098a4', '#182826', '#060e10'), q * 0.75 * w); }
      if ((w = w2.hail) > 0.02 && st) for (x = 0; x < W; x++) { q = Math.round((4 + 11 * Math.pow(x / 127, 1.6) + 5 * (n1((x - t * 1.2) / 26, 41) - 0.5)) * smooth(w)); vl(x, 0, q, tm0(k, '#6c84ac', '#506478', '#081424'), 0.85 * w); vl(x, q, 2, tm0(k, '#a4bcd4', '#ffc85c', '#4c7094'), 0.7 * w); }
      if ((w = w2.sleet) > 0.02 && st) { q = t * 0.8; streak(((20 + q) % 250) - 100, 6, 100, 9, tm0(k, '#747e98', '#38424c', '#0e141a'), 0.5 * w); streak(((150 + q * 0.7) % 250) - 100, 19, 84, 3, tm0(k, '#d8d0cc', '#b0bcc0', '#485460'), 0.5 * w); }
      if ((w = w2.lightning) > 0.02) { /* one far anvil, lit from inside */ var a1 = mix(tm0(k, '#7c64a4', '#4c2a40', '#241c40'), '#b0a4f4', LF * 0.6), a2c = mix(tm0(k, '#c088b4', '#9c4a3c', '#40345c'), '#e8dcff', LF * 0.75); if (st) for (x = 46; x < W; x++) { q = (x - 46) / 82; var tp0 = Math.round(3 + 7 * Math.pow(1 - q, 3) + n1(x / 9, 71)), wd0 = Math.round(10 + 26 * Math.exp(-Math.pow((x - 104) / 20, 2)) + 3 * n1(x / 12, 72) - 8 * Math.pow(1 - q, 2)); if (wd0 > 0) { vl(x, tp0, wd0, a1, w); vl(x, tp0, 1 + (wd0 >> 2), a2c, w); } } if (LF) { glow(102, 20, 34, '#b8a4f4', LF * 0.5); for (y = 26; y < 46; y++) hl(0, y, W, '#d0b8ff', LF * 0.35); if (st && LF > 0.25) { var bx9 = 116 + Math.round(hsh(ln * 3) * 6); y = 22; for (j = 0; j < 5; j++) { n = Math.round((hsh(ln * 7 + j) - 0.5) * 7); line(bx9, y, bx9 + n, y + 4, '#fff8ff', clamp((LF - 0.25) * 2, 0, 1)); bx9 += n; y += 4; } } } }

      /* ---- the castle: always on its hill at the same place ---- */
      SNAP.set(fb);
      var CB = 28, rcs = function (p) { if (!dayOnly) return tm0(k, rcd(p), EV[p].cu, EV[p].cn); return rcd(p); }, rcd = function (p) { return p === 'lightning' ? tm(k, '#2c2050', '#281848', '#0c0c28') : p === 'storm' ? tm(k, '#4c6470', '#4c3858', '#14283c') : p === 'rain' ? tm(k, '#7488c0', '#8c6ca4', '#34407c') : p === 'snow' ? tm(k, '#e4c8cc', '#d8a0b0', '#6c70ac') : tm(k, '#f8dcb8', '#e0a098', '#6068a8'); },
        hill = hzc(wm(P2, w2, function (p) { return { lightning: tm(k, '#3c2f64', '#362256', '#121230'), sleet: tm(k, '#b4b0b8', '#a88898', '#444c70'), downpour: tm(k, '#7ca094', '#806c88', '#2c4454'), storm: tm(k, '#405c60', '#483850', '#14283c'), snow: tm(k, '#e4e8f8', '#ecbccc', '#7c88c4'), cloudy: tm(k, '#c49c70', '#a87880', '#4c4c74'), rain: tm(k, '#4c70a0', '#5c4888', '#1c2c64') }[p] || tm(k, '#7cc490', '#a07098', '#34547c'); }).map(function (v, i) { return dayOnly ? v : v + (wm(P2, w2, function (p) { return tm0(k, '#000000', scl(EV[p].cu, 1.12), scl(EV[p].cn, 0.8)); })[i] - v) * (D + N); })), h2 = scl(hill, 0.93),
        cs = hzc(wm(P2, w2, rcs)), cd = scl(cs, 0.86), cr = hzc(wm(P2, w2, function (p) { if (!dayOnly && p !== 'snow') return tm0(k, p === 'storm' || p === 'lightning' ? scl(rcd(p), 0.8) : p === 'rain' ? '#98b0dc' : '#4c8cb4', scl(EV[p].cu, 0.8), scl(EV[p].cn, 0.78)); return p === 'storm' || p === 'lightning' ? scl(rcs(p), 0.8) : p === 'snow' ? wh : p === 'rain' ? tm(k, '#98b0dc', '#b484b0', '#6474b8') : tm(k, '#4c8cb4', '#80508c', '#343c80'); }));
      for (x = 0; x < W; x++) { y = Math.round(CB + 6 - 9 * Math.exp(-Math.pow((x - CX) / 27, 2)) - 1.5 * Math.sin(x * 0.06)); vl(x, y, 50 - y, x > CX + 6 ? h2 : hill); }
      rect(CX - 13, CB - 6, 27, 9, cs); for (i = 0; i < 27; i += 4) rect(CX - 13 + i, CB - 8, 2, 2, cs);
      [[-15, 5, 13], [-3, 7, 18], [10, 5, 15]].forEach(function (a, m) { rect(CX + a[0], CB - a[2], a[1], a[2] + 2, cs); vl(CX + a[0] + a[1] - 1, CB - a[2], a[2] + 2, cd); for (j = 0; j < a[1]; j++) { q = (a[1] + 2 - j) >> 1; hl(CX + a[0] + (a[1] >> 1) - q + 1, CB - a[2] - 1 - j, Math.max(1, q * 2 - 1), cr); }
        q = clamp(Math.max(w2.rain + w2.snow + w2.fog + (m === 1 ? w2.storm : 0), clamp((L - 0.35) * 5, 0, 1) * (1 - w2.storm) * (m === 2 ? 1 - N : 1)), 0, 1); if (q > 0.02) rect(CX + a[0] + (a[1] >> 1), CB - a[2] + 3, 1, 2, '#ffd880', q); });
      rims(SNAP, 0, W, 0, 34, 1);
      /* flags are run up and hauled down, by night none is flying */
      v = (w2.clear + w2.partly + w2.hail) * (1 - N); if (v > 0.1) { n = Math.round(4 * (1 - v)); q = Math.floor(t * 2) & 1; i = ob5('#f05058', 1); if (v > 0.3) { hl(CX + 1, CB - 27 + n, Math.round(5 * v), i); hl(CX + 1, CB - 26 + n, Math.round((4 + q) * v), i); } vl(CX, CB - 28 + n, 4 - n, cd); }
      if ((w = w2.windy * (1 - N)) > 0.1) [[-13, 14], [0, 22], [12, 16]].forEach(function (a, m) { x = CX + a[0]; n = Math.round(5 * (1 - w)); y = CB - a[1] - (m === 1 ? 5 : 4) + n; vl(x, y - 2, 5 - n, cd); if (w > 0.3) flag(k0, x + 1, y - 2, Math.round((m === 1 ? 13 : 9) * w), m === 1 ? 4 : 3, fc(m), gust(k0, x)); });
    }

    /* ---- the street, place by place; the joins are behind the near houses ---- */
    var cov = w3.snow, cv = cov > 0.99 ? 1 : smooth(cov * 1.4 - 0.2), X0 = clip.x0, X1 = clip.x1, P3n = P3.filter(function (p) { return p !== 'snow'; }), wt = w3.rain, lv = w3.downpour;
    function W4(col) { return cv <= 0 ? col : cv >= 1 ? wh : mix(col, wh, cv); }
    for (var s9 = 0; s9 < S.seg.length; s9++) { clip.x0 = clamp(s9 ? Math.round(S.sm[s9 - 1]) : 0, X0, X1); clip.x1 = clamp(s9 < S.sm.length ? Math.round(S.sm[s9]) : W, X0, X1); if (clip.x1 > clip.x0) street(S.seg[s9].pg, S.seg[s9].dv, s9 ? smooth((fx - 12 - S.sm[s9 - 1]) / 34) : 1); }
    clip.x0 = X0; clip.x1 = X1;
    for (s9 = 0; s9 < S.sm.length; s9++) nearHouse(S.sm[s9], S.seg[s9 + 1].k);
    falling();

    function street(id, dv, af) {
    function slots(off, sp, seed, m, cb) { slots0(off, sp, seed, m, function (n, sx, h) { if (sx > clip.x0 - 90 && sx < clip.x1 + 60) cb(n, sx, h); }); }
    var x, y, i, j, n, q, gaps = [], NX = N * Lw;
    SNAP2.set(fb);
    /* ground and tram of this place; a join between two heights is always behind a house */
    function gx(q) { return level(id, q); } function gy(q) { return Math.round(level(id, Math.round(q))); }
    var slp = id === 'storm' ? -1 / 3 : 0, ya = gy(TX + 9) + 3; function tb(q) { return Math.round(ya + (q - 9) * slp) - 2; } var fx = TX + (id === 'storm' ? 45 : TW), fy = tb(TW), trx = TX + (id === 'storm' ? 17 : 23);
    var snow = id === 'snow', rain = id === 'rain', storm = id === 'storm', cloudy = id === 'cloudy', clear = id === 'clear', windy = id === 'windy', partly = id === 'partly', fog = id === 'fog', downp = id === 'downpour', hail = id === 'hail', sleet = id === 'sleet', light = id === 'lightning', nw = partly || fog || downp || hail || sleet || light, open = clear || partly;
    if (storm) for (x = clip.x0; x < clip.x1; x++) if (gy(x) > 49) vl(x, 49, gy(x) - 48, ob5('#4c6468'));
    /* roofs of the old town, half way back */
    var a2 = Math.floor(S.d * 0.42), bc = hzc(ob5(storm ? '#586c78' : '#e8c0b4')), bc2 = hzc(ob5(storm ? '#4c606c' : '#d4bcd8')), brf = mix(hzc(ob5('#c07c80')), mix(wh, tm(k, '#a8acd8', '#c08cb8', '#3c4484'), 0.38), cv), yb = Math.round(level(id, 64));
    if (partly) yb = 42;
    if (!fog && !light) for (i = Math.floor(a2 / 13) - 1; i <= (a2 + W) / 13; i++) { x = i * 13 - a2; y = (storm ? gy(x + 6) + 2 : yb) - 15 - Math.round(hsh(i * 4.1) * 5); rect(x, y, 13, storm ? 40 : 26, i & 1 ? bc : bc2); n = Math.floor(hsh(i * 6.3) * 4); if (n === 0) { hl(x, y - 1, 13, brf); rect(x + 8, y - 4, 2, 3, i & 1 ? bc : bc2); } else if (n === 1) for (j = 0; j < 7; j++) hl(x + j, y - 1 - j, 13 - j * 2, brf); else if (n === 2) { rect(x + 1, y - 2, 11, 2, brf); rect(x + 3, y - 3, 7, 1, brf); } else for (j = 0; j < 5; j++) hl(x + j * 2, y - 1 - j, 13 - j * 2, brf); if (!storm && L > 0) for (j = 0; j < 3; j++) if (onH(hsh(i * 7 + j) + (cloudy ? 0.4 : 0))) rect(x + 2 + j * 4, y + 3, 2, 2, '#ffc868', 0.8); }

    /* ---- houses ---- */
    var so, lights = [], tr = ob5('#fffaf0'), glz = ob5(rain ? '#7090c0' : '#6c9cb8');
    var hd = partly ? Math.floor(S.d * 0.6) : rd;
    if (!fog && !light) for (i = Math.floor(hd / LOT) - 1; i <= (hd + W) / LOT; i++) {
      x = i * LOT - hd; if (x > clip.x1 + 8 || x + LOT < clip.x0 - 12) continue; var h = hsh(i * 2.9), gb = storm ? gy(x + LOT) + 1 : gy(x + 9) + 2; if (storm) { rect(x, gb, LOT, 9, ob5('#8c98a0')); for (j = 1; j < 4; j++) hl(x, gb + j * 2, LOT, ob5('#76848e')); }
      if (hsh(i * 5.3) < (clear || windy || partly ? 0.34 : 0.22)) { gaps.push([x, gb]); if (sunG > 0.03) for (j = 0; j < 14; j++) hl(x, gb - 8 - j, LOT, '#ffc850', 0.3 * sunG * (1 - j / 14)); rect(x, gb - 6, LOT, 9, ob5('#e4c8b8')); hl(x, gb - 7, LOT, W4(ob5('#fff0dc'))); if (cv > 0) hl(x, gb - 8, LOT, wh, cv); continue; }
      var ht = storm ? 14 : 16 + Math.round(hsh(i * 1.9) * 7), wc = ob5(FC[Math.floor(h * 8)]), rc = ob5(RF[Math.floor(hsh(i * 3.3) * 4)]), ty = gb - ht, ty2 = Math.floor(hsh(i * 8.1) * 3), sd = Math.round(cv * 3), rq = W4(rc), yy;
      rect(x, ty, LOT, ht, wc); vl(x + LOT - 1, ty, ht, scl(wc, 0.86)); if (clear && k.dayF > 0.3) rect(x, ty, 4, ht, '#ffffff', 0.16 * k.dayF);
      if (ty2 === 0) for (j = 0; j < 8; j++) { hl(x + j, ty - j, LOT - 2 * j, wc); rect(x + j - 1, ty - j - sd, 2, 1 + sd, rq); rect(x + LOT - 1 - j, ty - j - sd, 2, 1 + sd, rq); }
      else if (ty2 === 1) { for (j = 0; j < 3; j++) rect(x + 1 + j * 3, ty - 2 - j * 2, LOT - 2 - j * 6, 2, wc); rect(x + 6, ty - 7 - sd, 7, 1 + sd, rq); if (cv > 0) { rect(x, ty - 2, 3, 2, wh, cv); rect(x + 16, ty - 2, 3, 2, wh, cv); rect(x + 3, ty - 4, 3, 2, wh, cv); rect(x + 13, ty - 4, 3, 2, wh, cv); } }
      else { for (j = 0; j < 5; j++) hl(x + (j >> 1), ty - 1 - j, LOT - (j >> 1) * 2, j >= 4 - sd ? rq : rc); if (cv > 0) hl(x + 1, ty - 6, LOT - 2, wh, cv); rect(x + 8, ty - 4, 3, 3, tr); hl(x, ty, LOT, tr); }
      for (yy = ty + 3; yy < gb - (storm ? 9 : 10); yy += 6) for (j = 0; j < 3; j++) { q = hsh(i * 11 + j * 3 + yy - ty); var wx = x + 2 + j * 6, ho = onH(q + (rain ? 0 : 0.3));
        if (storm) { var sc = ob5(['#5c98a0', '#b86c60', '#7c80b8'][Math.floor(h * 3)]); if (q < dv) { rect(wx, yy, 4, 4, sc); hl(wx, yy + 1, 4, scl(sc, 0.78)); hl(wx, yy + 3, 4, scl(sc, 0.78)); if (q < 0.25) vl(wx + 2, yy, 4, '#ffd070', 0.8); } else rect(wx, yy, 4, 4, '#ffd070'); continue; }
        rect(wx, yy, 3, 4, ho > 0 ? mix(glz, '#ffd474', ho) : glz); if (ho > 0.6 && D + N > 0.3 + 0.65 * hsh(i * 3.7 + j * 1.9 + yy - ty) && q < 0.42 && hsh(i * 5 + j + yy - ty) < 0.55) { /* somebody at home */ px(wx + 1, yy + 1, '#8c4c38'); rect(wx, yy + 2, 3, 2, ['#a04c50', '#3c6c80', '#6c5490'][j]); } if (snow) hl(wx - 1, yy + 4, 5, W4(tr)); else if (clear || windy || partly) { hl(wx - 1, yy + 4, 5, ob5(j & 1 ? '#f06090' : '#58b868', 1)); } else hl(wx, yy + 4, 3, tr); }
      /* shop front */
      var aw = ob5(['#e4605c', '#48a098', '#e8a848', '#6878c0'][Math.floor(hsh(i * 6.7) * 4)]), sg = SIGN[Math.floor(hsh(i * 9.1) * 5)];
      if (storm) { rect(x + 2, gb - 7, 15, 7, ob5('#70848c')); for (j = 0; j < 3; j++) hl(x + 2, gb - 6 + j * 2, 15, ob5('#566870')); }
      else { rect(x + 2, gb - 7, 15, 7, (so = onH(hsh(i * 4.7) * (0.8 + 0.2 * N)) * (rain || snow ? 1 : clamp((D + N) * 6, 0, 1))) > 0 ? mix(ob5('#80a8b8'), '#ffdc94', so) : ob5('#80a8b8')); if (so > 0.6 && D + N > 0.3 + 0.6 * hsh(i * 8.3)) { /* guests behind the glass, light on the pavement */ if (hsh(i * 2.3) < 0.6) for (j = 0; j < 2; j++) { rect(x + 4 + j * 4, gb - 5, 2, 2, '#c87858'); rect(x + 3 + j * 4, gb - 3, 4, 3, ['#8c3c4c', '#34647c', '#5c7c48', '#7c5490'][(i * 3 + j) & 3]); } } if (so > 0.02) lights.push([x + 2, 13, so]); rect(x + 11, gb - 6, 4, 7, scl(wc, 0.8)); for (j = 0; j < 15; j++) vl(x + 2 + j, gb - 9, 3, snow ? (j % 5 ? W4((j >> 1) & 1 ? tr : aw) : aw) : (j >> 1) & 1 ? tr : aw); }
      if (rain && on(hsh(i * 1.3) * 0.9)) { rect(x + 3, gb - 13, 11, 3, scl(sg, 0.62)); for (j = 0; j < 4; j++) rect(x + 4 + j * 3 - (j > 2 ? 1 : 0), gb - 13, 2, 2, mix(sg, '#ffffff', 0.25)); glow(x + 8, gb - 12, 7, sg, 0.28); }
      if (storm || rain || windy) { /* hanging sign; swings hard in the storm */ q = storm ? Math.sin(t * 2.6 + i) * 2.4 + 2 : windy ? gust(k0, x) * (4 + Math.sin(t * 5 + i) * 1.3) : 0; hl(x + 15, gb - 14, 5, ob5('#4c5870')); for (j = 0; j < 5; j++) hl(x + 16 + Math.round(q * j / 4), gb - 13 + j, 4, j ? ob5(storm ? '#f0c068' : sg, 1) : ob5('#4c5870')); }
      if (windy && hourOf('hs', i) < 2) { /* house flags on slanting poles, taken in at night */ for (j = 0; j < 6; j++) px(x + 4 + j, ty + 5 - j, ob5('#fff4e0', 1)); flag(k0, x + 9, ty - 1, 15, 8, fc(i), gust(k0, x + 9), i & 1); }
      if (sleet) { /* last snow in patches, icicles all along the eaves */ for (j = 0; j < LOT; j++) if (n1((x + hd + j) / 4, 55 + i) > 0.5) vl(x + j, ty - 2, 2, wh); for (j = 0; j < 9; j++) { n = 1 + Math.floor(hsh(i * 9 + j) * 4); vl(x + j * 2, ty + 1, n, ob5('#e4f4ff', 1)); } for (j = 0; j < 2; j++) { q = (t * 0.7 + hsh(i * 3 + j)) % 1; px(x + 3 + j * 9, ty + 4 + q * q * (gb - ty - 4), '#f0faff'); } }
      if (downp) { /* gutters overflow, a spout gushes at every second gable */ hl(x, ty + 1, LOT, ob5('#6c8090')); for (j = 1; j < LOT; j += 3) { q = (t * 1.8 + hsh(i * 5 + j)) % 1; vl(x + j, ty + 2 + q * 12, 3, '#f0fafc', 0.6); } if (i & 1) { rect(x + 14, ty + 1, 4, 2, ob5('#5c7080')); for (j = 0; j < 24; j++) { q = j / 23; y = ty + 2 + Math.round(q * q * (gb - ty)); n = Math.round(q * 9); vl(x + 13 - n, y, 2 + Math.round(q * 2), ((j - Math.floor(t * 16)) % 5 + 5) % 5 < 2 ? '#ffffff' : ob5('#b8dce8', 1)); px(x + 14 - n, y + 1, '#e4f6fa'); } for (j = 0; j < 5; j++) { q = (t * 2 + j / 5) % 1; px(x + 4 + (j - 2) * 2 * q, gb - 1 - Math.sin(q * 3) * 4, '#ffffff'); } } else { vl(x + 16, ty + 2, gb - ty - 3, ob5('#5c7484')); rect(x + 14, gb - 3, 3, 2, ob5('#5c7484')); rect(x + 9, gb - 2 + (Math.floor(t * 6) & 1), 5, 2, '#f0fafc'); } }
    }

    /* ---- the street itself ---- */
    var RC = { clear: tm0(k, '#e4d0c0', EV.clear.g, EV.clear.gn), windy: tm0(k, '#e0d8d4', EV.windy.g, EV.windy.gn), cloudy: tm0(k, '#c4b4b0', EV.cloudy.g, EV.cloudy.gn), rain: tm0(k, '#3c5488', EV.rain.g, EV.rain.gn), snow: tm0(k, '#f0f2fe', EV.snow.g, EV.snow.gn), partly: tm0(k, '#ecdcc8', EV.partly.g, EV.partly.gn), fog: tm0(k, '#d0d0d8', EV.fog.g, EV.fog.gn), downpour: tm0(k, '#a4bcc4', EV.downpour.g, EV.downpour.gn), hail: tm0(k, '#c8dce4', EV.hail.g, EV.hail.gn), sleet: tm0(k, '#b8a8ac', EV.sleet.g, EV.sleet.gn), lightning: tm0(k, '#7c6ca4', EV.lightning.g, EV.lightning.gn), storm: tm0(k, '#6c8490', EV.storm.g, EV.storm.gn) }, rcl = wm(P3n.length ? P3n : ['snow'], w3, function (p) { return RC[p]; }), r2 = scl(rcl, 0.92), rail = ob5('#7888a4'), kb = W4(ob5('#f0e4dc'));
    for (x = 0; x < W; x++) { y = gy(x); vl(x, y, H - y, rcl); px(x, y, kb); if (snow || rain || partly || light || downp || cov > 0.99) continue; if (((x + rd) >> 2) & 1) { px(x, y + 5, r2); px(x, y + 9, r2); } else px(x, y + 7, r2); px(x, y + 3, rail); }
    if (cov > 0.02) for (x = clip.x0; x < clip.x1; x++) { y = gy(x); if (cov > 0.99) vl(x, y + 1, H - y, wh); else for (j = y + 1; j < H; j++) if (patch(x + rd, j, 44) < cov * 1.1 - 0.05) px(x, j, wh); }

    /* ---- light and shadow lying on the ground ---- */
    var deck = partly || light ? 4 : 30, dry = 1 - Math.max(wt, lv);
    function lay(cx, y0, hw, sk0, grow, len, col, a) { if (a < 0.02) return; if (grow >= 0.16) { warm(cx, y0, hw + grow * len * 0.6 + 2, len, col, a * 0.85); return; }
      for (var j = 0; j < len && j < deck && y0 + j < H; j++) { var h = hw + grow * j, w0 = Math.max(1, Math.round(h * 2)), r0 = Math.round(cx + sk0 * j - hw), r1 = Math.round(cx + sk0 * (j + 1) - hw), w1 = Math.max(w0, Math.abs(r1 - r0)); /* each row reaches the next, so slanting strokes stay whole */ hl((sk0 < 0 ? r0 + w0 - w1 : r0) - Math.round(grow * j), y0 + j, w1, col, a * (1 - j / len)); } }
    /* lamplight on the stones: no edge anywhere, strongest close to the lamp */
    function warm(cx, y0, hw, len, col, a) { for (var j = 0; j < len && j < deck && y0 + j < H; j++) { var h = hw * (1 + 0.35 * j / len), f = a * Math.pow(1 - j / len, 1.4), x, e; for (x = Math.max(clip.x0, Math.ceil(cx - h)); x <= cx + h && x < clip.x1; x++) { e = (x - cx) / h; e = 1 - e * e; e = f * e * e; if (e > 0.015) px(x, y0 + j, col, e); } } }
    /* everything upright throws a long shadow toward us, away from the sun or the moon */
    function shade(cx, b, w, len) { if (dry < 0.05) return; if (sunG > 0.05) lay(cx, b, w / 2, clamp((cx - SUNX) * 0.045, -2.4, 2.4), 0.02, len * D, '#06141c', 0.6 * sunG * dry); if (moonG > 0.05) lay(cx, b, w / 2, clamp((cx - 70) * 0.04, -2.2, 2.2), 0.02, len * 0.6 * N, '#02040c', 0.5 * moonG * dry); }
    if (sunG > 0.03) { gaps.forEach(function (a) { /* the sun shoots through every side street */ lay(a[0] + LOT / 2, gy(a[0] + 9) + 1, LOT * 0.42, (a[0] + LOT / 2 - SUNX) * 0.05, 0.12, 26, '#ffc44c', 0.8 * sunG); }); if (!partly && !light) for (x = 0; x < W; x++) { q = (x - SUNX) / 42; px(x, gy(x) + 3, '#ffe48c', sunG * (0.35 + 0.65 * Math.exp(-q * q))); } }
    if (moonG > 0.03 && !partly && !light) for (x = 0; x < W; x++) { q = (x - 70) / 30; px(x, gy(x) + 3, '#c0d0ff', moonG * (0.12 + 0.5 * Math.exp(-q * q))); }
    if (D + N > 0.05) { lights.forEach(function (a) { lay(a[0] + a[1] / 2, gy(a[0] + 6) + 1, a[1] / 2, 0, 0.16, 10, '#ffb850', 0.36 * a[2] * Lw * (D * (1 - 0.5 * sunG) + N) * dry); });
      if (N > 0.05) for (i = Math.floor(rd / 62) - 1; i <= (rd + W) / 62; i++) warm(i * 62 - rd, gy(i * 62 - rd) + 1, 17, 12, '#ffa848', 0.3 * NX * dry); }

    /* ---- what stands on the pavement ---- */
/* six townspeople, each with an own outline and gait: lady in a long skirt, tall man in a hat, child, stout man with a bag, bent elder with a stick, girl with a bun and rucksack */
    function man(x, b, col, hair, wave, walked, hat) { var v = COAT.indexOf(col), sk1 = ob5('#f0b498', 1), hr = ob5(hair || ['#8c4c48', '#4c4468', '#ffd070', '#7c5c50', '#e8e4ec', '#5c3c58'][v] || '#6c4458', 1), cc = ob5(col, 1), lg = ob5('#5c4870'), p = walked === undefined ? 0 : Math.floor(walked / [2.2, 3, 1.6, 2.2, 1.8, 2.8][v] + v * 0.37) & 1, h = [10, 12, 7, 10, 9, 11][v] || 10, y = b - h; if (!dayOnly) shade(x + 1.5, b, 3, h * 1.7);
      if (v === 2) { rect(x, y, 3, 2, sk1); hl(x, y - 1, 3, hr); rect(x, y + 2, 3, 3, cc); px(x + p, b - 2, lg); px(x + 2 - p, b - 2, lg); px(x + p, b - 1, lg); }
      else if (v === 0) { rect(x, y + 1, 3, 2, sk1); hl(x, y, 3, hr); px(x - 1, y + 1, hr); rect(x, y + 3, 3, 3, cc); hl(x - 1, y + 6, 5, cc); hl(x - 1 - p, y + 7, 6, cc); px(x + p * 2, b - 1, lg); }
      else if (v === 1) { rect(x, y + 1, 3, 2, sk1); hl(x - 1, y, 5, hr); hl(x, y - 1, 3, hr); rect(x, y + 3, 3, 5, cc); vl(x + p, b - 4, 4, lg); vl(x + 2 - p, b - 4, 4, lg); }
      else if (v === 3) { rect(x, y + 1, 3, 2, sk1); hl(x, y, 3, hr); rect(x - 1, y + 3, 5, 5, cc); rect(x + 4, y + 6, 2, 3, ob5('#b87048', 1)); vl(x + p, b - 2, 2, lg); vl(x + 3 - p, b - 2, 2, lg); }
      else if (v === 4) { rect(x + 1, y + 1, 3, 2, sk1); hl(x, y, 4, hr); rect(x - 1, y + 3, 4, 2, cc); rect(x - 1, y + 5, 3, 2, cc); vl(x, b - 2, 2, lg); px(x + 1 + p, b - 1, lg); vl(x + 5, y + 4, h - 4, ob5('#a87858', 1)); }
      else { rect(x, y + 1, 3, 2, sk1); hl(x, y, 3, hr); px(x - 1, y - 1, hr); rect(x, y + 3, 3, 4, cc); rect(x - 2, y + 3, 2, 3, ob5('#58b0a8', 1)); vl(x + p, b - 4, 4, lg); vl(x + 2 - p, b - 4, 4, lg); }
      if (hat) hl(x - 1, y, 5, ob5('#fff0c0', 1));
      if (wave) { q = Math.floor(t * 1.8 + v) & 1; vl(x + 3 + q, y + 1 - q, 2, sk1); } }
    function tree(x, b, n) {
      var c1 = cloudy ? ['#e09040', '#d86848', '#ecb850'][Math.floor(n / 3) % 3] : storm ? '#4c8870' : '#4cb06c', a = ob5(c1, 1), hi = ob5(mix(c1, '#fff0a0', 0.35), 1), lo = ob5(scl(c1, 0.8), 1), lean = storm ? 5 + 2 * k0.gust : 0, tk = ob5('#8c607c'); if (!dayOnly) { shade(x + 1, b, 2, 9); lay(x + 1 + (x - SUNX) * 0.3, b + 7, 6, (x - SUNX) * 0.045, 0.1, 12, '#06141c', 0.45 * sunG * dry); }
      for (j = 0; j < 15; j++) hl(x - Math.round(lean * Math.pow(j / 15, 2)), b - j, 2, tk);
      if (storm) { for (j = 0; j < 9; j++) { q = Math.round(Math.sin(t * 3 + j * 0.9) * 0.9); hl(x - 15 - (j % 3) * 2 + q + Math.abs(j - 4), b - 21 + j, 17 - Math.abs(j - 3) - (j % 3), j < 3 ? hi : j < 6 ? a : lo); } return; }
      if (n & 1) { for (j = 0; j < 17; j++) { q = Math.round(5 * Math.sin((j + 2) / 19 * PI)); hl(x - q, b - 26 + j, q * 2 + 2, a); hl(x + 1, b - 26 + j, q + 1, lo); } return; } disc(x + 1, b - 19, 7, lo); disc(x - 2, b - 20, 6, a); disc(x + 4, b - 17, 4, a); disc(x - 3, b - 22, 3, hi); if (clear && k.dayF > 0.3) for (j = 0; j < 14; j++) hl(x + j - 2, b + 1, 1, r2);
    }
    function parasol(x, b, col) { var w, c2 = ob5('#fff6e4', 1), c1 = ob5(col, 1); vl(x, b - 13, 13, ob5('#a88878')); for (j = 0; j < 4; j++) { w = Math.round((1 + j * 1.7) * (0.3 + 0.7 * dv)); for (i = -w; i <= w; i++) px(x + i, b - 15 + j, Math.floor((i + 40) / (1 + j * 0.8)) & 1 ? c1 : c2); } rect(x - 3, b - 5, 7, 1, ob5('#fff0e0')); }
    function stall(x, b, n) {
      var c1 = ob5(['#e4605c', '#48a098', '#e8a040'][Math.abs(n) % 3], 1), wd = ob5('#b87860', 1);
      if (snow) { /* Christmas hut */ rect(x, b - 11, 16, 11, wd); rect(x + 2, b - 9, 12, 5, '#ffdc8c'); rect(x + 5, b - 8, 3, 4, ob5('#c84c64', 1)); rect(x + 5, b - 9, 3, 1, ob5('#f0b498', 1)); for (j = 0; j < 4; j++) hl(x - 2 + j * 2, b - 12 - j, 20 - j * 4, j ? W4(c1) : wd); hl(x + 2, b - 16, 12, W4(c1)); hl(x - 2, b - 13, 20, W4(c1)); for (j = 0; j < 6; j++) px(x + j * 3, b - 10 + (j & 1), ['#ff6868', '#80f0a0', '#70c8ff'][(j + (Math.floor(t * 0.7) & 1)) % 3]); glow(x + 8, b - 6, 10, '#ffa040', 0.3); return; }
      vl(x + 1, b - 12, 12, wd); vl(x + 15, b - 12, 12, wd); man(x + 6, b - 1, COAT[Math.abs(n * 3) % 6]); for (j = 0; j < 17; j++) vl(x + j, b - 14, 4 - ((j >> 1) & 1 ? 0 : 1), (j >> 1) & 1 ? c1 : ob5('#fff4dc', 1)); rect(x, b - 5, 17, 5, wd); for (j = 0; j < 5; j++) disc(x + 2 + j * 3, b - 6, 1, ob5(['#ff9030', '#e85048', '#a0c848', '#ffc840'][(j + Math.abs(n)) % 4], 1));
    }
    function xmas(x, b) { var tl = ob5('#3c9474', 1); for (j = 0; j < 23; j++) { q = Math.round((j % 6) * 0.7 + j * 0.24); hl(x - q, b - 25 + j, q * 2 + 1, tl); if (j % 6 < 2 && j) hl(x - q, b - 25 + j, q + 1, wh, cv); } for (j = 0; j < 9; j++) { y = 4 + j * 2; q = Math.round(y * 0.24 + 1); px(x + ((j * 5) % (q * 2 + 1)) - q, b - 25 + y, ['#ff7070', '#ffe070', '#80d8ff'][(j + Math.floor(t * 0.6)) % 3]); } rect(x - 1, b - 27, 3, 3, '#ffe880'); glow(x, b - 26, 5, '#ffd060', 0.15 + 0.3 * nt); rect(x - 1, b - 2, 3, 3, ob5('#a06858')); }
    function fountain(x, b) { var w1 = ob5('#d8f4fc', 1), st1 = ob5('#e8dcd4'), u, p; rect(x - 9, b - 4, 19, 4, st1); hl(x - 10, b - 5, 21, ob5('#fff8f0')); hl(x - 8, b - 4, 17, ob5('#58b8d8', 1)); rect(x - 1, b - 10, 3, 6, st1); hl(x - 3, b - 10, 7, ob5('#fff8f0')); for (n = 0; n < 5; n++) for (u = 0; u < 8; u++) { p = (u / 8 + t * 0.55) % 1; q = (n - 2) * 4 * p; vl(x + Math.round(q), b - 11 - Math.round(Math.sin(p * 2.45) * (8 - Math.abs(n - 2)) - p * 5 + 2), n === 2 ? 3 : 2, w1, 0.95 - p * 0.3); } }
    /* ---- evening and night people and their things ---- */
    var skn = ob5('#f0b498', 1), wdk = ob5('#a87058', 1);
    function hand(x, y, b, r) { rect(x, y, 2, 3, '#ffe08c'); px(x, y - 1, wdk); glow(x + 1, y + 1, r || 7, '#ff9c38', 0.45); if (b) lay(x + 1, b, 4, 0, 0.8, 5, '#ffb050', 0.4 * dry); }
    function sit(x, y, v, lean) { rect(x, y - 3, 4, 3, ob5(COAT[v], 1)); rect(x + (lean || 0), y - 6, 3, 3, skn); hl(x + (lean || 0), y - 7, 3, ob5(['#8c4c48', '#4c4468', '#ffd070', '#7c5c50', '#e8e4ec', '#5c3c58'][v], 1)); if (v === 1) hl(x + (lean || 0) - 1, y - 7, 5, ob5('#4c4468', 1)); }
    function watchman(x, b, w) { man(x, b, COAT[1], '#3c4c68', false, w); vl(x + 4, b - 17, 17, wdk); rect(x + 3, b - 18, 3, 2, ob5('#c0ccd8', 1)); hand(x + 6, b - 8, b, 9); }
    function cafe(x, b, n) { /* supper outside: two tables with candles, four guests, a waiter, bulbs on a string */
      vl(x - 18, b - 15, 15, wdk); vl(x + 18, b - 15, 15, wdk); for (j = -18; j <= 18; j++) { y = b - 15 + Math.round(3.4 * (1 - j * j / 324)); px(x + j, y, ob5('#6c5c58')); if (j % 4 === 0) { rect(x + j, y + 1, 1, 2, '#ffe48c'); } } glow(x, b - 10, 17, '#ffa03c', 0.2 * Lw);
      [[-12, 0, 3], [6, 4, 5]].forEach(function (a, m) { var tx = x + a[0]; q = Math.sin(t * 0.9 + m * 2 + n) > 0.4 ? 1 : 0; rect(tx + 4, b - 5, 5, 1, ob5('#fff4e4', 1)); vl(tx + 6, b - 4, 4, wdk); rect(tx + 6, b - 7, 1, 2, '#fff0a0'); sit(tx - 1, b - 2, a[1], q); sit(tx + 10, b - 2, a[2], -q); hl(tx - 1, b - 1, 3, wdk); hl(tx + 11, b - 1, 3, wdk); });
      man(x + 1, b, COAT[1], '#4c3c40', false, undefined); rect(x, b - 8, 3, 3, ob5('#fff8f0', 1)); hl(x + 3, b - 9, 4, ob5('#e4ecf0', 1)); px(x + 5, b - 10, '#ffd870'); lay(x, b, 17, 0, 0.3, 10, '#ffb050', 0.3 * Lw); }
    function theatre(x, b, n) { /* the play is over: lit portico, evening dress on the steps */
      var wc = ob5(rain ? '#b8a0c4' : '#ecd8b8', 1), gl = rain ? '#60d8e8' : '#ffd060'; rect(x - 19, b - 23, 38, 23, wc); for (j = 0; j < 7; j++) hl(x - 19 + j * 2, b - 24 - j, 38 - j * 4, scl(wc, 0.88)); for (j = 0; j < 4; j++) rect(x - 16 + j * 9, b - 13, 6, 13, '#ffc870'); for (j = 0; j < 5; j++) rect(x - 19 + j * 9, b - 15, 2, 15, mix(wc, '#ffffff', 0.25));
      rect(x - 14, b - 21, 28, 5, scl(C(gl), 0.35)); for (j = 0; j < 7; j++) rect(x - 12 + j * 4, b - 20, 2 + (hsh(j * 3) > 0.5 ? 1 : 0), 3, gl); for (j = 0; j < 14; j++) px(x - 14 + j * 2, b - 22, j % 3 ? '#ffe8a0' : '#ffb850'); glow(x, b - 12, 26, gl, 0.24); if (!rain) lay(x, b, 17, 0, 0.5, 14, '#ffc060', 0.5); hl(x - 20, b - 1, 40, wc);
      man(x - 13, b, COAT[0]); man(x - 7, b + 1, COAT[1]); man(x + 3, b, COAT[5]); man(x + 9, b + 1, COAT[4]); rect(x - 7, b - 8, 1, 3, ob5('#ffffff', 1)); hl(x + 2, b - 4, 5, ob5('#c84c78', 1)); q = Math.floor(t * 1.2) & 1; vl(x - 10 + q, b - 8 - q, 2, skn); }
    function covered(x, b, n) { /* market stall under its night sheet, with somebody small on top */
      var c1 = ob5(['#90a0a8', '#a89880', '#8c94b0'][Math.abs(n) % 3], 1); vl(x + 1, b - 13, 13, wdk); vl(x + 15, b - 13, 13, wdk); hl(x, b - 14, 17, wdk); for (j = 0; j < 17; j++) { q = Math.round(1.5 * Math.sin(j * 0.7 + n)); vl(x + j, b - 8 + (j < 2 || j > 14 ? 2 : 0) + (q > 0 ? 1 : 0), 8, j % 5 === 2 ? scl(c1, 0.8) : c1); } hl(x, b - 4, 17, ob5('#705848', 1));
      if (n & 1) { q = Math.sin(t * 1.3 + n) > 0 ? 1 : 0; c1 = ob5('#e0a058', 1); rect(x + 6, b - 11, 5, 3, c1); rect(x + 10, b - 13, 3, 3, c1); px(x + 10, b - 14, c1); px(x + 12, b - 14, c1); px(x + 11, b - 12, '#d8ff90'); vl(x + 5, b - 13 + q, 3 - q, c1); } }
    function packing(x, b, n) { /* closing time: crates go on the handcart by lamplight */
      var c1 = ob5(['#e4605c', '#48a098', '#e8a040'][Math.abs(n) % 3], 1); vl(x + 1, b - 13, 13, wdk); vl(x + 13, b - 13, 13, wdk); rect(x, b - 15, 15, 2, c1); hl(x, b - 13, 15, ob5('#fff4dc', 1)); rect(x, b - 5, 15, 5, wdk); hand(x + 6, b - 12, 0, 9);
      q = Math.sin(t * 1.5 + n); man(x + 17, b, COAT[3], null, false, q * 2 + 9); rect(x + 18 + (q > 0 ? 2 : 0), b - (q > 0 ? 7 : 5), 5, 3, ob5('#d8a060', 1)); hl(x + 23, b - 4, 13, wdk); disc(x + 28, b - 2, 2, ob5('#584850', 1)); px(x + 28, b - 2, wdk); rect(x + 25, b - 7, 5, 3, ob5('#e89048', 1)); rect(x + 30, b - 7, 5, 3, ob5('#88a850', 1)); rect(x + 27, b - 10, 5, 3, ob5('#d86850', 1)); lay(x + 7, b, 9, 0, 0.4, 9, '#ffb050', 0.4); }
    function brazier(x, b, a, c2) { rect(x, b - 5, 6, 3, ob5('#5c5058', 1)); vl(x + 1, b - 2, 2, ob5('#5c5058', 1)); vl(x + 4, b - 2, 2, ob5('#5c5058', 1)); for (j = 0; j < 6; j++) { q = 1.6 + 1.3 * Math.sin(t * 3 + j * 2.1); vl(x + j, b - 5 - q, Math.ceil(q), j & 1 ? '#ffd860' : '#ff7c30'); } glow(x + 3, b - 6, 13, '#ff8428', 0.5); lay(x + 3, b, 9, 0, 0.6, 9, '#ff9840', 0.5); if (a !== undefined) { man(x - 6, b, COAT[a]); hl(x - 3, b - 7, 3, skn); } if (c2 !== undefined) { man(x + 10, b, COAT[c2]); hl(x + 7, b - 7, 3, skn); } }
    if (!rain && !nw) hslots(rd, 37, 57, 40, function (n, sx, h, hr) {
      var b = gy(sx) + 1, m = ((n * 7) % 3 + 3) % 3, md = ((n * 7) % 6 + 6) % 6;
      if (hr && clear && m === 1) { if (hr === 1) cafe(sx, b, n); else if (md === 1) theatre(sx, b, n); else { vl(sx - 4, b - 14, 14, wdk); vl(sx - 5, b - 14, 7, ob5('#f05868', 1)); vl(sx - 3, b - 13, 5, ob5('#fff6e4', 1)); for (j = 0; j < 3; j++) { hl(sx + 2, b - 2 - j * 3, 6, ob5('#d8c0a0', 1)); vl(sx + 7, b - 5 - j * 3, 4, ob5('#d8c0a0', 1)); } } return; }
      if (hr === 2 && clear && m === 0) { fountain(sx, b); sit(sx - 8, b - 4, 1, 1); sit(sx - 4, b - 4, 0); return; }
      if (hr && cloudy && m !== 1) { if (hr === 1) packing(sx - 8, b, n); else covered(sx - 8, b, n); return; }
      if (hr && windy && m !== 1) { for (j = 0; j < 30; j++) hl(sx, b - j, j < 16 ? 2 : 1, ob5('#fff4e0', 1)); disc(sx, b - 31, 1, ob5('#ffd048', 1)); shade(sx, b, 2, 14);
        if (hr === 1) { /* the parade colours come down for the night */ q = smooth((112 - sx) / 90); y = Math.round(b - 29 + q * 17); flag(k0, sx + 1, y, Math.round(21 - 11 * q), 9, fc(n * 2 + 1), gust(k0, sx) * (1 - 0.7 * q), n & 1); man(sx - 6, b, COAT[md < 3 ? 3 : 5]); j = Math.floor(q * 24) & 1; line(sx - 3, b - 7 - j * 2, sx, b - 28, ob5('#d8c8b0', 1)); px(sx - 2, b - 7 - j * 2, skn); }
        else { q = Math.round(gust(k0, sx) * 2 * Math.sin(t * 3 + n)); vl(sx + 1, b - 22, 2, wdk); rect(sx + 1 + q, b - 20, 4, 5, md < 3 ? '#ffa848' : '#ffd870'); hl(sx + 1 + q, b - 18, 4, '#f07840'); glow(sx + 3 + q, b - 18, 9, '#ff9838', 0.45); lay(sx + 2, b, 8, 0, 0.5, 8, '#ffa848', 0.35); } return; }
      if (hr === 2 && snow) { if (m === 1) { xmas(sx, b); /* carol singers round one lantern */ man(sx + 11, b, COAT[4]); man(sx + 17, b, COAT[2], '#e85060'); man(sx + 22, b, COAT[0], '#e85060'); q = Math.floor(t * 1.6) & 1; px(sx + 13, b - 5 - q, '#702c38'); rect(sx + 16, b - 5, 4, 2, ob5('#fff8e8', 1)); hand(sx + 27, b - 13, 0, 12); vl(sx + 27, b - 9, 9, wdk); lay(sx + 18, b, 12, 0, 0.4, 7, '#ffb858', 0.5); } else { rect(sx - 8, b - 11, 16, 11, wdk); rect(sx - 6, b - 9, 12, 6, ob5('#8c5848', 1)); for (j = 0; j < 3; j++) hl(sx - 6, b - 8 + j * 2, 12, ob5('#70483c', 1)); for (j = 0; j < 4; j++) hl(sx - 10 + j * 2, b - 12 - j, 20 - j * 4, W4(wdk)); hl(sx - 10, b - 13, 20, wh); } return; }
      if (windy) { if (m === 1) { /* blossom tree, bowing with each gust */ q = gust(k0, sx); var ln = q * 6, p1c = ob5('#f898bc', 1), p2c = ob5('#ffc4d8', 1), p3c = ob5('#dc74a4', 1), sw = Math.sin(t * 4 + n) * q; for (j = 0; j < 14; j++) hl(sx + Math.round(ln * j * j / 196), b - j, 2, ob5('#8c607c')); disc(sx + ln + 2 + sw, b - 17, 6, p3c); disc(sx + ln - 2 + sw * 0.6, b - 18, 5, p1c); disc(sx + ln * 1.35 + 5 + sw, b - 16, 4, p1c); disc(sx + ln * 1.2 - 1 + sw, b - 20, 3, p2c); } else { /* parade mast with a long banner */ q = Math.round(gust(k0, sx) * 1.4); for (j = 0; j < 30; j++) hl(sx + (j > 17 ? q : j > 8 ? q >> 1 : 0), b - j, j < 16 ? 2 : 1, ob5('#fff4e0', 1)); disc(sx + q, b - 31, 1, ob5('#ffd048', 1)); flag(k0, sx + q + 1, b - 30, 21, 9, fc(n * 2 + 1), gust(k0, sx), n & 1); } }
      else if (clear) { if (m === 0) fountain(sx, b); else if (m === 1) { parasol(sx - 5, b, '#f05868'); parasol(sx + 8, b, '#48a8d8'); [-9, 0, 4, 12].forEach(function (a, e) { rect(sx + a, b - 6, 2, 4, ob5(COAT[(e + Math.abs(n)) % 6], 1)); rect(sx + a, b - 8, 2, 2, ob5('#f0b498', 1)); }); } else tree(sx, b, n); }
      else if (cloudy) { if (m === 1) tree(sx, b, Math.abs(n)); else stall(sx - 8, b, n); }
      else if (snow) { if (m === 1) xmas(sx, b); else stall(sx - 8, b, n); }
      else if (m !== 0) tree(sx, b, n);
    });
    if (!storm && (!nw || hail)) hslots(Math.floor(S.d - t * 2.4), rain ? 23 : 31, 15, 14, function (n, sx, h, hr) { var b = gy(sx) + 1, n6 = ((n % 6) + 6) % 6;
      if (hr === 2) { /* hardly anyone: the watchman on his round, a last couple */ if (n6 === 1) { watchman(sx, b, t * 2.4); if (rain) brolly(sx + 1, b - 20, ob5('#48607c', 1), 5); } else if (n6 === 4) { man(sx, b, COAT[3], null, false, t * 2.4); man(sx + 6, b, COAT[0], null, false, t * 2.4 + 1); if (rain) { vl(sx + 4, b - 14, 6, wdk); brolly(sx + 4, b - 15, ob5('#f05868', 1), 7); } } return; }
      if (hr === 1) { /* everybody on the way home, something under the arm */ n = ((n * 5) % 6 + 6) % 6; if (rain) vl(sx + 1, b - 13, 5, ob5('#584c74')); man(sx, b, COAT[n], snow ? '#e85060' : null, false, t * 2.4); if (n === 1 || n === 5) { rect(sx + 3, b - 5, 5, 3, ob5('#b07048', 1)); hl(sx + 4, b - 6, 3, wdk); } else if (n === 0) { rect(sx + 3, b - 7, 4, 3, ob5('#e8d0a0', 1)); px(sx + 5, b - 8, ob5('#68a858', 1)); } else if (n === 4 || n === 2) hand(sx + 6, b - 6, b, 6); if (rain) brolly(sx + 1, b - 14 - (n & 1), ob5(BR[Math.floor(h * 97) % 6], 1), 5); return; }
      if (rain) { vl(sx + 1, b - 13, 5, ob5('#584c74')); man(sx, b, COAT[((n * 5) % 6 + 6) % 6], null, false, t * 2.4); brolly(sx + 1, b - 14 - (n & 1), ob5(BR[Math.floor(h * 97) % 6], 1), 5); } else { man(sx, b, COAT[((n * 5) % 6 + 6) % 6], snow ? '#e85060' : null, clear && h > 0.5, t * 2.4); if (windy) flag(k0, sx + 2, b - 7, 7, 2, [ob5(BR[Math.floor(h * 60) % 6], 1)], gust(k0, sx)); } });

    if (rain || downp) hslots(rd, 222, 61, 24, function (n, sx, h, hr) { if (hr === 2 && rain) theatre(sx, gy(sx) + 1, n); });
    if (storm) hslots(rd, 120, 62, 24, function (n, sx, h, hr) { var b = gy(sx) + 1; if (hr === 1) { /* last shutter: leaning on it with all his weight */ rect(sx, b - 11, 7, 8, '#ffd070'); q = 3 + Math.round(1.6 * Math.sin(t * 1.7)); rect(sx, b - 11, q, 8, ob5('#5c98a0', 1)); man(sx + 7, b, COAT[3]); line(sx + 7, b - 7, sx + q, b - 7, skn); lay(sx + 3, b, 5, 0, 0.4, 6, '#ffb850', 0.35); }
      else if (hr === 2) { /* the watchman holds on to a post, his lantern swings */ vl(sx + 5, b - 15, 15, wdk); man(sx, b, COAT[1], '#3c4c68'); hl(sx + 3, b - 8, 2, skn); q = Math.sin(t * 2.4) * 3; line(sx + 5, b - 14, sx + 8 + q, b - 11, wdk); hand(Math.round(sx + 7 + q), b - 10, 0, 11); lay(sx + 7 + q, b, 7, 0, 0.6, 7, '#ffb050', 0.4); } });
    var L2;
    if (partly) scenePartly(); if (fog) sceneFog(); if (downp) sceneDown(); if (hail) sceneHail(); if (sleet) sceneSleet(); if (light) sceneLight();
    function ell(x, y, rx, ry, col, a) { for (var j = -ry; j <= ry; j++) { var w = Math.round(rx * Math.sqrt(1 - j * j / ((ry + 0.4) * (ry + 0.4)))); hl(x - w, y + j, w * 2 + 1, col, a); } }
    function pool(x) {  return smooth((n1((x - t * 13) / 40, 77) - 0.42) * 6); } /* sun between two clouds, 0-1 */
    function arches(per, pier, y0, y1, stn, dk2, lt) { /* bridge: solid deck, round openings that show what is behind */ var ow = per - pier; for (x = 0; x < W; x++) { var u = ((x + rd) % per + per) % per, tp = y1; if (u >= pier) { q = (u - pier + 0.5) / ow * 2 - 1; tp = Math.round(y0 + 5 + (1 - Math.sqrt(1 - q * q)) * Math.min(ow / 2, y1 - y0 - 6)); } vl(x, y0, Math.min(tp, y1) - y0, stn); if (u >= pier && tp < y1) { px(x, tp - 1, lt); } if (u === 0 && tp >= y1) vl(x, y0 + 4, y1 - y0 - 4, dk2); if (u === pier - 1) vl(x, y0 + 4, y1 - y0 - 4, lt); px(x, y0, lt); px(x, y0 + 3, dk2); } }
    function scenePartly() {
      var w1 = tm0(k, '#50bcd8', '#c89858', '#1c4058'), w2 = tm0(k, '#3490c4', '#245064', '#0c2038'), wl = tm0(k, '#b4ecf4', '#ffd078', '#5484a0');
      for (y = 42; y < H; y++) hl(0, y, W, mix(w1, w2, (y - 42) / 21)); hl(0, 42, W, ob5('#e8d0b8')); if (D + N > 0.05) for (y = 45; y < H; y++) { q = (y - 40) * 0.5; [[SUNX, sunG, '#ffc848'], [70, moonG * 0.7, '#c8dcff']].forEach(function (a) { if (a[1] > 0.04) for (j = 0; j < 3; j++) { n = Math.sin(t * 1.6 + y * 1.9 + j * 2.4); hl(Math.round(a[0] - q + (j + n * 0.6) * q * 0.7), y, 2 + Math.round(q * (0.5 + 0.4 * n)), a[2], a[1] * 0.75); } }); }
      for (i = 0; i < 22; i++) { y = 44 + (i * 7) % 20; x = ((hsh(i * 3.3) * 160 - S.d * (0.6 + (y - 44) * 0.03) + Math.sin(t * 0.8 + i) * 2) % 160 + 160) % 160 - 16; hl(x, y, 4 + (y - 40) / 3, wl, 0.5); }
      arches(46, 9, 41, 59, ob5('#f4dcc0'), ob5('#cca898'), ob5('#fff4e0'));
      for (x = 0; x < W; x++) if (((x + rd) % 46 + 46) % 46 < 9) { vl(x, 59, 5, ob5('#e0c4b0'), 0.35); if ((x + Math.floor(t * 2)) % 5) px(x, 59, wl); }
      hslots(rd, 96, 63, 24, function (n, sx, h, hr) { var b = gy(sx) + 3; if (hr === 1) { /* stopped to see the sun go down */ man(sx, b, COAT[3]); man(sx + 6, b, COAT[2]); hl(sx + 3, b - 7, 3, skn); man(sx + 17, b, COAT[4]); rect(sx + 24, b - 4, 6, 3, ob5('#b8784c', 1)); rect(sx + 29, b - 6, 3, 3, ob5('#b8784c', 1)); vl(sx + 24, b - 2, 2, ob5('#b8784c', 1)); vl(sx + 28, b - 2, 2, ob5('#b8784c', 1)); } else if (hr === 2) { /* sweethearts and the watchman */ if (n & 1) watchman(sx, b); else { man(sx, b, COAT[1]); man(sx + 4, b, COAT[5]); } } });
      hslots(Math.floor(S.d - t * 1.5), 27, 15, 14, function (n, sx, h, hr) { if (hr === 2 || hr === 1 && n & 1) return; var b = gy(sx) + 3, v = ((n % 6) + 6) % 6, l = pool(sx) * (1 - D); if (hr === 1) { man(sx, b, COAT[v], null, false, t * 1.5); vl(sx + 4, b - 9, 9, ob5(BR[v], 1)); return; } man(sx, b, COAT[v], null, v === 2 && l > 0.6, t * 1.5); if (v === 0 || v === 5 || v === 3) { /* parasol opens when the light arrives */ var col = ob5(BR[v], 1), rr = Math.round(1 + 4 * l); vl(sx + 3, b - 14, 8, ob5('#a88878')); if (rr < 3) vl(sx + 3, b - 17, 5, col); else for (j = 0; j < 3; j++) { q = Math.round(rr * (0.35 + j * 0.32)); hl(sx + 3 - q, b - 17 + j, q * 2 + 1, j === 1 ? mix(col, '#ffffff', 0.35) : col); } } });
    }
    function lampPost(x, b, h, r, a) { var pc = mix(ob5('#587c8c'), sk[1], 1 - a); vl(x, b - h, h, pc); rect(x - 1, b - h - 2, 3, 3, mix('#fff4cc', sk[1], (1 - a) * 0.5)); glow(x, b - h - 1, r, '#ffa040', 0.6 * a * nt + 0.2 * a); }
    function mist(y0, y1, a, sd) { a *= w2.fog; if (a < 0.01) return; var mo = (t * (2 + sd) + S.d * 0.3) / 31, mz = MIST, mi, mf; for (mi = 0; mi < 280; mi++) mz[mi] = n1(mi / 31 + mo, sd);  for (y = y0; y < y1; y++) { q = Math.sin((y - y0 + 0.5) / (y1 - y0) * PI); var y9 = y; for (x = clip.x0 & -2; x < clip.x1; x += 2) hl(x, y9, 2, sk[2], clamp(a * q * (0.35 + 1.1 * (mf = x + y9 * 1.86, mi = mf | 0, mz[mi] + (mz[mi + 1] - mz[mi]) * (mf - mi))), 0, 1)); } }
    function sceneFog() {
      var fz = 0.3 + 0.7 * w2.fog, f1 = mix(ob5('#8898ac'), sk[1], 0.72 * fz), f2 = mix(ob5('#708498'), sk[1], 0.48 * fz);
      for (y = 34; y < 50; y++) hl(0, y, W, sk[2], (y - 34) / 20);
      slots(Math.floor(S.d * 0.3), 21, 91, 9, function (n, sx, h) { q = 6 + Math.floor(h * 4); vl(sx, 36, 10, f1); ell(sx, 33, q - 2, 5 + (n & 1), f1, 0.8); });
      slots(Math.floor(S.d * 0.3), 34, 92, 4, function (n, sx) { lampPost(sx, 46, 13, 5, 0.45); });
      mist(24, 50, 0.6, 3);
      /* mounted policeman, patrolling the far avenue from one side of the picture to the other */
      q = (t + 14) * 7; var hc = mix(ob5('#7c5468', 1), sk[1], 0.4), hd2 = mix(ob5('#5c4060', 1), sk[1], 0.4), pu = mix(ob5('#3c5498', 1), sk[1], 0.3), ps = mix(ob5('#f0b498', 1), sk[1], 0.3), ph = (q - S.d * 0.5) / 9 * 6.283; x = W + 14 - Math.round(q % 260); y = 37 + (Math.sin(ph * 2) > 0.3 ? 1 : 0);
      [[1, 0, 1], [9, 3.1, 1], [2, 3.9, 0], [10, 0.8, 0]].forEach(function (e) { var sw = Math.sin(ph + e[1]), lf = Math.cos(ph + e[1]) < -0.2 ? 1 : 0, cl = e[2] ? hd2 : hc, kx = x + e[0] + Math.round(sw * 1.2), hx0 = x + e[0] + Math.round(sw * 2.4); vl(x + e[0], y + 4, 2, cl); vl(kx, y + 5, 2, cl); vl(hx0, y + 7, 48 - y - 7 - lf, cl); });
      rect(x, y, 12, 4, hc); hl(x + 1, y + 4, 10, hc); vl(x + 12, y, 5, hd2); px(x + 13, y + 3, hd2); for (n = 0; n < 5; n++) hl(x - 3 + (n >> 1), y - 5 + n, 3, hc); hl(x - 1, y - 5, 1, hd2); rect(x - 6, y - 5, 5, 2, hc); hl(x - 6, y - 3, 2, hc); px(x - 2, y - 6, hc);
      rect(x + 4, y - 6, 3, 6, pu); vl(x + 5, y, 4, pu); px(x + 4, y + 4, hd2); line(x + 4, y - 4, x, y - 2, pu); rect(x + 4, y - 9, 3, 3, ps); hl(x + 3, y - 10, 5, pu); hl(x + 4, y - 11, 3, pu);
      slots(Math.floor(S.d * 0.62), 47, 93, 30, function (n, sx, h) { vl(sx + 20, 34, 15, f2); vl(sx + 21, 34, 15, f2); ell(sx + 20 + (n & 1), 29 + (n & 1) * 2, 8 - (n & 1) * 2, 6 + (n & 1), f2, 0.75); lampPost(sx, 49, 18, 8, 0.75); });
      mist(20, 52, 0.45, 7);
      hslots(rd, 124, 64, 24, function (n, sx, h, hr) { var b = gy(sx) + 1; if (hr === 1) { /* hot chestnuts */ brazier(sx, b, 3); man(sx + 10, b, COAT[2]); man(sx + 16, b, COAT[0]); } });
      hslots(Math.floor(S.d - t * 1.6), 58, 94, 24, function (n, sx, h, hr) { var b = gy(sx) + 1, v = ((n % 3) + 3) % 3; if (hr === 2) { if (v === 0) watchman(sx, b, t * 1.6); if (v !== 1) return; } if (v === 0) { /* lamplighter, ladder on his shoulder */ man(sx, b, COAT[1], null, false, t * 1.6); q = ob5('#a07c70'); hl(sx - 8, b - 9, 20, q); hl(sx - 8, b - 6, 20, q); for (j = 0; j < 5; j++) vl(sx - 6 + j * 4, b - 9, 4, q); } else if (v === 1) { /* elder walking a long low dog */ man(sx, b, COAT[4], null, false, t * 1.6); rect(sx + 9, b - 4, 7, 2, ob5('#a86c58')); rect(sx + 15, b - 6, 3, 2, ob5('#a86c58')); px(sx + 8, b - 5, ob5('#a86c58')); [9, 11, 14, 15].forEach(function (e, m) { vl(sx + e + ((Math.floor(t * 1.6) + m) & 1), b - 2, 2, ob5('#8c5850')); }); } else { /* girl with a lantern */ man(sx, b, COAT[5], null, false, t * 1.6); rect(sx + 4, b - 5, 2, 3, '#ffe090'); glow(sx + 5, b - 4, 7, '#ffb050', 0.5 - 0.28 * k.dayF); } });
    }
    function sceneDown() {
      slots(rd, 190, 57, 40, function (n, sx) { /* stone arch over the street, sheets of water off its parapet */
        var c1 = ob5('#b0a8b4'), c2 = ob5('#8c8898'), b = gy(sx) + 1; rect(sx, 16, 9, b - 16, c1); rect(sx + 57, 16, 9, b - 16, c1); vl(sx + 8, 20, b - 20, c2); vl(sx + 65, 16, b - 16, c2); for (x = 9; x < 57; x++) { q = (x - 33) / 24; vl(sx + x, 16, Math.round(6 + 9 * (1 - Math.sqrt(1 - q * q))), c1); } rect(sx - 2, 13, 70, 3, ob5('#ccc4cc')); hl(sx - 2, 16, 70, c2);
        [3, 20, 44, 61].forEach(function (a, m) { for (y = 15; y < b; y++) for (j = 0; j < 3 + (m & 1); j++) px(sx + a + j, y, ((y - Math.floor(t * 38) + j * 3 + m * 5) % 9 + 9) % 9 < 4 ? '#ffffff' : ob5('#b4dce8', 1), 0.85); }); });
      hslots(rd, 95, 58, 32, function (n, sx, h, hr) { /* everyone squeezed under one awning */ var b = gy(sx) + 1; for (j = 0; j < 27; j++) vl(sx + j, b - 17 + (j < 13 ? 0 : 0), 4, (j >> 2) & 1 ? ob5('#fff4e0', 1) : ob5(n & 1 ? '#48a098' : '#e4605c', 1)); for (j = 0; j < 27; j += 3) { q = (t * 2 + hsh(j)) % 1; vl(sx + j, b - 13 + q * 10, 2, '#ffffff', 0.8); } if (hr === 1) { /* sandbags before the door, hand to hand */ for (j = 0; j < 3; j++) for (i = 0; i < 3 - j; i++) rect(sx + 1 + i * 5 + j * 2, b - 3 - j * 3, 5, 3, ob5((i + j) & 1 ? '#c8a878' : '#b49468', 1)); q = (t * 0.6) % 1; man(sx + 16, b, COAT[3]); man(sx + 24, b, COAT[1]); rect(sx + 23 - q * 9, b - 7 - Math.sin(q * PI) * 2, 5, 3, ob5('#d8b888', 1)); hand(sx + 13, b - 13, 0, 9); return; } if (hr === 2) { q = ob5('#e8dcd0', 1); rect(sx + 9, b - 8, 9, 8, wdk); rect(sx + 11, b - 11, 5, 3, q); rect(sx + 15, b - 13, 3, 3, q); px(sx + 15, b - 14, q); px(sx + 17, b - 14, q); px(sx + 17, b - 12, '#c8ff90'); vl(sx + 10, b - 12, 3, q); hand(sx + 20, b - 13, 0, 10); return; } [1, 3, 0, 2, 4].forEach(function (a, m) { man(sx + 2 + m * 5, b, COAT[(a + (n & 1) * 3) % 6]); }); });
    }
    function sceneHail() {
      hslots(rd, 41, 57, 40, function (n, sx, h, hr) {
        var b = gy(sx) + 1; if (hr === 2) { covered(sx + 4, b, n); return; } var v = ((n % 4) + 4) % 4, c1 = ob5(['#e4505c', '#3c9cb0', '#f0a038', '#8c68c8'][v], 1), c2 = ob5('#fffaf0', 1), wd = ob5('#b8846c', 1), duck = v === 1 ? 1 : smooth(Math.sin(t * 1.1 + n * 2) * 3 + 0.8), hy;
        vl(sx + 2, b - 16, 16, wd); vl(sx + 29, b - 16, 16, wd);
        /* seller: up for a look, then down behind the boxes again */
        hy = b - 13 + Math.round(duck * 6); if (v === 0) { rect(sx + 9, hy, 4, 3, ob5('#f0b498', 1)); hl(sx + 8, hy - 1, 7, ob5('#5c5488', 1)); rect(sx + 8, hy + 3, 6, 5, ob5('#4c98c8', 1)); } else if (v === 1) { /* saucepan helmet */ hy = b - 11; rect(sx + 12, hy, 3, 3, ob5('#f0b498', 1)); rect(sx + 11, hy - 3, 5, 3, ob5('#a8b4cc', 1)); hl(sx + 16, hy - 1, 5, ob5('#7c88a8', 1)); rect(sx + 11, hy + 3, 5, 5, ob5('#e8688c', 1)); } else if (v === 2) { rect(sx + 17, hy, 4, 3, ob5('#d89878', 1)); rect(sx + 16, hy - 2, 6, 2, ob5('#ffffff', 1)); rect(sx + 15, hy + 3, 8, 5, ob5('#50a878', 1)); } else { rect(sx + 7, hy + 1, 3, 3, ob5('#f0b498', 1)); disc(sx + 8, hy - 1, 2, ob5('#c86c48', 1)); rect(sx + 6, hy + 4, 5, 4, ob5('#f0c848', 1)); }
        rect(sx + 1, b - 5, 30, 5, wd); hl(sx + 1, b - 5, 30, scl(wd, 0.84)); if (v === 3) { /* dog under the table */ rect(sx + 16, b - 4, 8, 4, ob5('#6c5068')); rect(sx + 17, b - 3, 5, 2, ob5('#f4e4d0', 1)); rect(sx + 21, b - 4, 2, 2, ob5('#f4e4d0', 1)); }
        if (hr === 1) { /* the sheet goes over the goods */ q = 12 + Math.round(5 * Math.sin(t * 0.9 + n)); for (j = 0; j < q; j++) vl(sx + 30 - j, b - 8 + ((j * 3 + n) % 7 < 2 ? 1 : 0), 6, j % 6 === 2 ? ob5('#8c98a0', 1) : ob5('#b0bcc0', 1)); hand(sx + 3, b - 13, 0, 8); } for (j = 0; j < (hr === 1 ? 3 : 7); j++) disc(sx + 4 + j * 4, b - 7 + (j & 1), 1, ob5([['#ff9030', '#f8b838'], ['#e84858', '#f07868'], ['#98c848', '#58a868'], ['#b868c8', '#f0d050']][v][j & 1], 1));
        for (j = 0; j < 33; j++) { q = Math.sin(t * 9 + n * 2 + j * 0.35) * 0.7 * Math.sin(j / 32 * PI); y = Math.round(b - 20 + 2.6 * Math.sin(j / 32 * PI) + q); vl(sx + j, y, 5 - (((j >> 2) & 1) ? 0 : 1), (j >> 2) & 1 ? c1 : c2); vl(sx + j, y, 2, c1); if (Math.abs(j - 16) < 8 * dv && hsh(j + n) > 0.25) rect(sx + j, y - 1, 1, 1, '#ffffff'); }
      });
    }
    function sceneSleet() {
      var ic = ob5('#eef4fa', 1), sl = ob5('#d8d4dc'), pd = tm(k, '#84a8c4', '#a08cac', '#44587c');
      for (x = 0; x < W; x++) { y = gy(x); n = Math.round(4 * dv * (n1((x + rd) / 8, 51) - 0.35)); if (n > 0) { vl(x, y - n + 1, n + 1, sl); px(x, y - n + 1, ic); } if (n1((x + rd) / 11, 52) > 0.55) vl(x, y + 6, 2, sl); if (n1((x + rd) / 14, 53) > 0.6) vl(x, y + 11, 3, sl); }
      slots(rd, 52, 57, 20, function (n, sx, h) { y = gy(sx) + 9; ell(sx, y, 11, 2, ic); ell(sx, y, 9, 1, pd); hl(sx - 5 + (Math.floor(t) & 1), y, 5, tm(k, '#d0e4f0', '#e8c4b8', '#8c9cc4'), 0.8); });
      hslots(rd, 86, 58, 24, function (n, sx, h, hr) { var b = gy(sx) + 1; if (hr && !(n & 1)) { if (hr === 2) brazier(sx, b, 3, 1); else { /* sand on the slippery stones */ man(sx, b, COAT[3]); rect(sx - 5, b - 4, 4, 4, ob5('#8898a4', 1)); hl(sx - 5, b - 5, 4, ob5('#e0b870', 1)); q = (t * 0.9) % 1; line(sx + 4, b - 7, sx + 7, b - 8 + Math.round(q * 3), skn); for (j = 0; j < 6; j++) px(sx + 8 + q * (4 + j * 2), b - 7 + q * q * 7 - (j & 1), '#f0c878'); for (j = 0; j < 14; j++) px(sx + 7 + j * 1.6, b + 1 + (j * 5) % 4, ob5('#e0b870', 1)); hand(sx - 9, b - 4, b, 8); } return; } if (n & 1) { /* the snowman has had enough */ ell(sx, b, 9, 1, pd); ell(sx, b - 3, 6, 3, ic); ell(sx + 1, b - 8, 3, 2, ic); hl(sx - 5, b - 1, 11, sl); ell(sx + 3, b - 12, 2, 2, ic); hl(sx + 5, b - 11, 4, ob5('#f08038', 1)); px(sx + 3, b - 13, ob5('#40385c', 1)); line(sx + 1, b - 14, sx + 7, b - 16, ob5('#584878', 1)); rect(sx + 3, b - 18, 4, 3, ob5('#584878', 1)); line(sx - 3, b - 8, sx - 8, b - 4, ob5('#94706c')); q = (t * 0.8) % 1; px(sx + 8, b - 10 + q * q * 10, '#ffffff'); }
        else { /* a cellar pump and the caretaker shovelling */ man(sx, b, COAT[3]); q = Math.sin(t * 2.2) > 0 ? 3 : 0; line(sx + 3, b - 6, sx + 9, b - 2 - q, ob5('#a88068')); rect(sx + 9, b - 3 - q, 4, 2, ic); } });
      /* a gentleman in good shoes: walks, a foot shoots away, arms flail, he catches himself, holds his hat, walks on */
      var gt = t % 7.5, gw = Math.floor(t / 7.5) * 33 + (gt < 4.6 ? gt * 6 : gt < 5.5 ? 27.6 + (gt - 4.6) * 6 : 33), gs = gt < 4.6 ? 0 : gt < 4.8 ? 1 : gt < 5.3 ? 2 : gt < 5.8 ? 3 : gt < 6.1 ? 4 : gt < 6.9 ? 5 : 6;
      hslots(Math.floor(S.d - gw), 150, 59, 20, function (n, sx, h, hr) { if (hr === 2) return;
        var b = gy(sx) + 2, tc2 = ob5('#3c88a8', 1), lg = ob5('#5c4870'), hh = ob5('#584878', 1), sn = ob5('#f0b498', 1), p = Math.floor(gw / 3) & 1,
          /* lean at shoulder, left foot x/up, right foot x/up, arm ends (l dx,dy / r dx,dy), hat lift */
          K = [[0, p ? -1 : 1, 0, p ? 3 : 1, 0, -1, 4, 3, 4, 0], [-1, 0, 0, 5, 1, -4, 1, 5, 0, 0], [-3, 0, 0, 7, 2, -5, -2, 5, -3, 2], [-2, 0, 0, 6, 0, -5, -3, 4, 2, 1], [2, -1, 0, 5, 0, -4, 1, 5, -1, 0], [0, 0, 0, 3, 0, -2, 3, 2, -4, 0], [0, 0, 0, 2, 0, -1, 4, 3, 4, 0]][gs], L0 = K[0];
        line(sx + 1, b - 5, sx + K[1], b - 1 - K[2], lg); line(sx + 2, b - 5, sx + K[3], b - 1 - K[4], lg); px(sx + K[1] + 1, b - 1 - K[2], lg); px(sx + K[3] + 1, b - 1 - K[4], lg);
        for (j = 0; j < 3; j++) line(sx + j, b - 5, sx + j + L0, b - 10, tc2);
        line(sx + L0, b - 9, sx + L0 + K[5], b - 9 + K[6], tc2); line(sx + 2 + L0, b - 9, sx + L0 + K[7], b - 9 + K[8], tc2); q = Math.round(L0 * 1.3); rect(sx + q, b - 13, 3, 3, sn); hl(sx + q - 1, b - 14 - K[9], 5, hh); rect(sx + q, b - 16 - K[9], 3, 2, hh); });
    }
    function sceneLight() {
      var fl = '#d8ccff', f = LF * 0.45, rfs = mix(tm(k, '#4c3c70', '#40285c', '#141434'), '#8c7cc4', f), rf2 = mix(tm(k, '#64508c', '#583870', '#201c48'), '#a090d8', f);
      for (y = 40; y < H; y++) hl(0, y, W, mix(sk[2], tm(k, '#8c5c94', '#7c3c78', '#282858'), clamp((y - 38) / 16, 0, 1)));
      for (L2 = 0; L2 < 2; L2++) { var o2 = Math.floor(S.d * (0.2 + L2 * 0.2)), wI = 11 + L2 * 4; for (i = Math.floor(o2 / wI) - 1; i <= (o2 + W) / wI; i++) { x = i * wI - o2; y = 48 + L2 * 7 + Math.round(hsh(i * 3.7 + L2) * 4); rect(x, y, wI, H - y, L2 ? rfs : rf2); n = (i % 3 + 3) % 3; if (n) for (j = 0; j < (n === 1 ? 5 : 3); j++) hl(x + j, y - 1 - j, wI - j * 2, L2 ? rfs : rf2); for (j = 0; j < 3; j++) if (hsh(i * 5 + j + L2 * 9) < 0.55) rect(x + 2 + j * 3, y + 2, 1 + (L2 && j < 2 ? 1 : 0), 2, '#ffc868', 0.9); } }
      arches(38, 8, 40, 64, mix(ob5('#887cb0'), fl, f), mix(ob5('#645890'), fl, f), mix(ob5('#b0a0cc'), fl, f + 0.1));
      hslots(rd, 66, 57, 20, function (n, sx, h, hr) { var b = gy(sx) + 4, v = ((n % 3) + 3) % 3; if (hr === 1 && v !== 2) hand(sx + 17, b - 4, 0, 9); if (hr === 2) { if (v === 0) { /* railway guard with his signal lamp */ man(sx, b, COAT[1]); q = Math.round(Math.sin(t * 1.8) * 3); line(sx + 3, b - 8, sx + 6, b - 7 + q, skn); rect(sx + 6, b - 8 + q, 3, 3, '#70ff98'); glow(sx + 7, b - 7 + q, 10, '#40e078', 0.5); } else if (v === 1) { /* somebody plays to the storm */ hl(sx - 2, b - 3, 13, wdk); vl(sx - 1, b - 2, 2, wdk); vl(sx + 9, b - 2, 2, wdk); sit(sx, b - 3, 5); q = Math.floor(t * 3) & 1; rect(sx + 2, b - 6, 4, 3, ob5('#d88c48', 1)); hl(sx + 5, b - 7, 5, wdk); px(sx + 3 + q, b - 5, skn); hand(sx + 13, b - 4, 0, 9); } return; } var up = LF > 0.3 ? 3 : LF > 0.12 ? 1 : 0, sn = ob5('#f0b498', 1);
        if (v === 0) { /* telescope */ man(sx, b, COAT[3]); line(sx + 5, b - 8, sx + 13, b - 12, ob5('#e0b868', 1)); line(sx + 9, b - 9, sx + 6, b - 1, ob5('#80708c')); line(sx + 9, b - 9, sx + 12, b - 1, ob5('#80708c')); }
        else if (v === 1) { /* child on father's shoulders, pointing */ man(sx, b, COAT[1]); rect(sx, b - 17, 3, 3, ob5('#f0c848', 1)); rect(sx, b - 20, 3, 3, sn); hl(sx, b - 21, 3, ob5('#8c4c48', 1)); if (up) line(sx + 3, b - 17, sx + 6, b - 17 - up, sn); }
        else { man(sx, b, COAT[0]); man(sx + 9, b, COAT[4]); if (up) line(sx + 3, b - 7, sx + 6, b - 7 - up, sn); } });
    }

    if (!dayOnly && !fog && !light) rims(SNAP2, clip.x0, clip.x1, 2, partly ? 40 : 46, 0.85);
    /* ---- wire, masts, lamps ---- */
    var wire = ob5('#7c7494');
    for (x = 0; x < W; x++) { q = ((x + rd) % 62 + 62) % 62 / 62; q = 1 - Math.pow(q * 2 - 1, 2); y = gy(x) - 24; px(x, y, wire); if (sunG > 0.03) px(x, y, '#ffdc84', sunG * (0.1 + 0.9 * Math.exp(-(x - SUNX) * (x - SUNX) / 900))); if (cv > 0 && ((x + rd) >> 1) % 3) px(x, y - 1, wh, cv); if (sleet && ((x + rd) % 4 + 4) % 4 === 0) { n = 1 + Math.floor(hsh(x + rd) * 4); vl(x, y + 1, n, ob5('#ecf8ff', 1)); q = (t * 0.45 + hsh((x + rd) * 1.7)) % 1; if (q > 0.6) px(x, y + n + Math.pow((q - 0.6) * 2.5, 2) * 24, '#ffffff'); } if (clear && ((x + rd) % 6 + 6) % 6 < 3) { n = ((x + rd) % 6 + 6) % 6; y = Math.round(gy(x) - 21 + 3 * q); vl(x + (n === 1 && k0.wind > 9 && Math.sin(t * 2.5 + x * 0.2) > 0.3 ? 1 : 0), y, n === 1 ? 3 : 1, ob5(BR[Math.abs(Math.floor((x + rd) / 6)) % 6], 1)); } if (snow && ((x + rd) % 5 + 5) % 5 === 0) { y = Math.round(gy(x) - 21 + 3 * q); px(x, y, ['#ff7070', '#ffe070', '#80d8ff', '#80f0a0'][Math.abs(Math.floor((x + rd) / 5)) % 4]); } }
    for (i = Math.floor(rd / 62) - 1; i <= (rd + W) / 62; i++) { x = i * 62 - rd; y = gy(x); var pc = ob5('#48808c'), lo2 = true, lh = hsh(i * 2.2) * 0.8, lz = (clear || windy || cloudy || hail) && i % 3 === 0 && hourOf('ll', i) === 1, la = (lz ? smooth((92 - x) / 5) : 1) * (snow ? clamp((S.sl * 1.05 - lh) * 20, 0, 1) : onA(lh)), dp = hourOf('mst', i) && (partly || hail) ? 53 - y : 0; if (!dayOnly) shade(x, y + 1, 1.6, 22); if (lz) { /* the lamplighter: up goes the pole, on goes the light */ man(x - 8, y + 1, COAT[1], '#584c44'); q = x > 62 && x < 108 ? smooth((108 - x) / 10) * smooth((x - 62) / 8) : 0; line(x - 5, y - 6, Math.round(lerp(x - 12, x - 4, q)), Math.round(lerp(y - 15, y - 21 + dp, q)), ob5('#e0b878', 1)); px(Math.round(lerp(x - 12, x - 4, q)), Math.round(lerp(y - 16, y - 22 + dp, q)), '#ffb040'); } vl(x, y - 26, 27, pc); hl(x - 4, y - 26 + dp, 9, pc); if (dp) hl(x - 1, y - 25, 3, pc); [-5, 4].forEach(function (a) { var s = storm ? Math.round(Math.sin(t * 2.2 + a) * 1.4 - 1) : windy ? Math.round(gust(k0, x) * 2 + Math.sin(t * 4 + a) * 0.5) : 0; rect(x + a + s, y - 25 + dp, 3, 3, lo2 && la > 0.02 ? mix(ob5('#f4f4e8'), '#fff0b4', la) : ob5('#f4f4e8')); if (lo2 && la > 0.02) glow(x + a + s + 1, y - 24 + dp, 7, '#ffac48', (fog && k.dayF > 0.3 ? 0.17 : 0.4) * L * la); if (fog && N > 0.05) glow(x, y - 22, 18, '#ffa040', 0.14 * N * la); }); if (cv > 0) hl(x - 5, y - 27, 11, wh, cv); if (clear) { disc(x, y - 13, 2, ob5('#f06898', 1)); hl(x - 2, y - 11, 5, ob5('#58b868', 1)); } }
    /* stop */
    for (i = S.n - 1; i <= S.n; i++) { x = Math.round(i * STOP - rd) + SX; if (x < -30 || x > W || light) continue; y = gy(x + 8); var sc2 = ob5('#3c98a0', 1); rect(x, y - 14, 18, 2, W4(sc2)); if (cv > 0) hl(x, y - 13, 18, sc2); vl(x + 1, y - 12, 12, sc2); vl(x + 16, y - 12, 12, sc2); rect(x + 2, y - 12, 14, 8, mix(ob5('#c8ecec'), '#fff0c0', Lw), 0.6); rect(x + 20, y - 17, 5, 5, ob5('#ffd048', 1)); rect(x + 21, y - 16, 3, 3, ob5('#d84848', 1)); vl(x + 22, y - 12, 12, sc2); }
    /* people of the stop: they wait, walk behind the tram to its doors one at a time, climb in; others climb out and walk away */
    if (!storm && !light) for (i = 0; i < S.P.length; i++) { var pp2 = S.P[i]; if (pp2.ex && !rain) continue; x = Math.round(pp2.i * STOP - S.d + SX + pp2.x); if (x < -12 || x > W + 12) continue; y = gy(x) + 1 + (pp2.s === 'up' ? -Math.round(3 * pp2.u) : pp2.s === 'down' ? -Math.round(3 * (1 - pp2.u)) : 0); if (rain && (pp2.ex || pp2.s !== 'wait')) vl(x + 1, y - 13, 5, ob5('#584c74')); man(x, y, COAT[pp2.v], snow ? '#e85060' : null, clear && pp2.s === 'wait' && S.v < 6 && pp2.v !== 3, pp2.s === 'wait' ? undefined : pp2.d, pp2.hat); if (windy) flag(k0, x + 3, y - 7, 6, 2, [ob5(BR[pp2.v], 1)], gust(k0, x)); if (rain && (pp2.ex || pp2.s !== 'wait')) brolly(x + 1, y - 14, ob5(BR[(pp2.v + 1) % 6], 1), pp2.ex ? 5 : clamp(1 + pp2.d, 1, 5)); }

    var ev = evOf(c, 'balloons'); if (ev) for (i = 0; i < 5; i++) { x = Math.round(TX + 14 + i * 5 + ev.p * 16 + Math.sin(ev.p * 9 + i) * 2); y = Math.round(gy(x) - 7 - ev.p * (gy(x) + 8) + ((i * 7) % 5) * ev.p); q = ['#f05058', '#ffd050', '#50b0e8', '#f890b8', '#70c870'][i]; rect(x, y, 3, 4, q); px(x, y, '#ffffff', 0.7); vl(x + 1, y + 4, 2, '#f0f0f0', 0.6); }
    ev = evOf(c, 'lanterns'); if (ev) for (i = 0; i < 7; i++) { q = clamp(ev.p * 1.35 - i * 0.05, 0, 1); x = Math.round(TX + 3 + i * 6 + Math.sin(ev.p * 7 + i * 1.7) * 2 + q * 8); y = Math.round(gy(x) - 5 - q * (gy(x) + 12)); if (q <= 0 || q >= 1) continue; glow(x + 1, y + 1, 5, '#ff8c30', 0.4); rect(x, y, 3, 3, '#ffd07c'); hl(x, y + 3, 3, '#ff9440'); }

    /* ---- the tram, sheared to the slope ---- */
    var tq = function (a) { return mix(ob5(a, 1), a, dayOnly ? 0.42 * nt + 0.15 * k.duskF : 0.35 * D + 0.72 * N); }, tan = NX > 0.02 ? glow(TX + 23, tb(23) - 9, fog ? 44 : 34, fog ? '#ffb050' : '#ff9c40', (fog ? 0.32 : 0.2) * NX) : 0, red = tq('#ec4844'), rdk = tq('#b83850'), crm = tq('#fff0c8'), wn = mix(ob5('#a8dcec', 1), rain ? '#ffe49c' : storm ? '#e8b868' : '#ffdc90', Lw), dkp = ob5('#5c4870', 1), rf = W4(tq('#f4e4d0')), sr = snow ? 1 + Math.round(cv) : 0, gld = tq('#ffd468');
    if (storm) { if (!HILL) hillCar(); var PC = { rf: rf, red: red, rdk: rdk, crm: crm, wn: wn, gld: gld, dkp: dkp, lmp: mix(ob5('#fff4c0', 1), '#fffbe0', Lw), tail: [255, 92, 92], p0: ob5('#5c4c88', 1), p1: ob5('#a84c68', 1), p2: ob5('#3c7c98', 1), p3: ob5('#c87840', 1) }, cy0 = tb(23.5) - 3; [9, 14, 33, 38].forEach(function (a) { x = Math.round(TX + 23 + (a - 23.5) * HC + 0.6); y = Math.round(cy0 - (a - 23.5) * HS); vl(x - 1, y - 1, 3, '#2c2438'); vl(x, y - 1, 4, '#2c2438'); vl(x + 1, y - 1, 4, '#2c2438'); vl(x + 2, y - 1, 3, '#2c2438'); q = Math.floor(S.d / 1.6) & 3; rect(x, y, 2, 2, ob5('#a898b0', 1)); px(x + (q === 1 || q === 2 ? 1 : 0), y + (q > 1 ? 1 : 0), ob5('#fff4f0', 1)); }); PC.wn = mix(wn, '#f0a83c', 0.35 * Lw);
      for (i = 0; i < HILL.length; i++) { var he = HILL[i], cr0 = 0, cg0 = 0, cb0 = 0, hc; for (j = 3; j < he.length; j += 2) { hc = PC[he[j]]; cr0 += hc[0] * he[j + 1]; cg0 += hc[1] * he[j + 1]; cb0 += hc[2] * he[j + 1]; } px(TX + 23 + he[0], cy0 + he[1], [cr0, cg0, cb0], he[2]); }
    } else for (i = 0; i < TW; i++) {
      x = TX + i; var b0 = tb(i), ed = Math.min(i, TW - 1 - i), tp = ed === 0 ? 3 : ed < 3 ? 1 : 0;
      if (open) { /* summer car: striped canopy on slim posts, the street shows through */
        vl(x, b0 - 21 + tp, 2, rf); vl(x, b0 - 19 + (tp >> 1), 3 + ((i >> 1) & 1 ? 1 : 0), (i >> 1) & 1 ? (partly ? tq('#2c9cb4') : red) : crm); if (i % 9 === 1 || i === TW - 1) vl(x, b0 - 16, 9, crm); vl(x, b0 - 7, 5, red); px(x, b0 - 7, crm); px(x, b0 - 5, gld); vl(x, b0 - 2, 2, rdk); if (NX > 0.02) vl(x, b0 - 15, 8, '#ffc060', 0.34 * NX); if (L > 0.3 && i % 4 === 2) { px(x, b0 - 15, '#ffe898'); vl(x, b0 - 14, 7, '#ffc870', 0.3); vl(x + 1, b0 - 14, 7, '#ffc870', 0.3); } continue;
      }
      vl(x, b0 - 20 + tp - sr, 2 + sr, rf); vl(x, b0 - 18 + tp, 2 - (tp > 1 ? 1 : 0), red); vl(x, b0 - 16 + (tp > 1 ? 1 : 0), 8, crm); vl(x, b0 - 8, 6, red); px(x, b0 - 6, gld); vl(x, b0 - 2, 2, rdk);
      if (sleet && n1((i + 7) / 5, 66) > 0.45) vl(x, b0 - 21 + tp, 2, wh); if (snow || sleet) { /* sturdy old work car: small windows, hazard-striped apron */ if (i > 3 && i < TW - 3 && i % 10 > 3) vl(x, b0 - 14, 5, wn); if (i > TW - 9) vl(x, b0 - 8, 8, ((i + 1) >> 1) & 1 ? ob5('#ffc838', 1) : dkp); continue; }
      var wi = (i - 3) % 7, dr = (i >= 10 && i < 16) || (i >= 31 && i < 37);
      if (i >= 2 && i < TW - 2) { if (dr) { if (S.dr > 0 && Math.abs((i < 20 ? i - 10 : i - 31) - 2.5) < S.dr * 3) { vl(x, b0 - 15, 13, mix(dkp, '#fff0c0', Lw)); vl(x, b0 - 3, 1, gld); } else { vl(x, b0 - 15, 13, crm); if (i !== 10 && i !== 15 && i !== 31 && i !== 36 && i !== 13 && i !== 34) vl(x, b0 - 14, 8, wn); vl(x, b0 - 4, 2, red); } } else if (wi !== 0) vl(x, b0 - 15, 6, wn); }
    }
    if (!dayOnly) { /* the sun flashes through the side streets and along the roof edge as the tram goes by; at night its windows carry their light over the stones */
      if (sunG > 0.03) { for (i = 1; i < TW - 1; i++) { q = (TX + i - SUNX) / 30; px(TX + i, tb(i) - 21 + (i < 3 || i > TW - 4 ? 1 : 0) - sr, '#ffe08c', sunG * (0.3 + 0.7 * Math.exp(-q * q))); } gaps.forEach(function (a) { for (j = 0; j < 17; j++) { x = a[0] + 1 + j; if (x < TX || x >= fx) continue; q = 0.62 * sunG * Math.sin((j + 0.5) / 17 * PI); vl(x, tb(x - TX) - 21, 13, '#ffc040', q * (open ? 0.75 : 0.5)); vl(x, tb(x - TX) - 21, 13, '#ffe08c', q * 0.35); } }); lay(TX + 23, gy(TX + 23) + 4, 22, (TX + 23 - SUNX) * 0.03, 0.1, 12, '#06141c', 0.4 * sunG * dry); }
      if (NX > 0.02) { warm(TX + (snow ? 23 : 25), gy(TX + 25) + 3, snow ? 18 : 33, 15, '#ffb458', 0.55 * NX * dry); [10, 24, 38].forEach(function (a) { warm(TX + a, gy(TX + a) + 5, 5, 6, '#ffd890', 0.16 * NX * dry); }); } }
    function rlit(a) { return dayOnly ? ob5(a, 1) : mix(ob5(a, 1), a, 0.75 * N + 0.3 * D); } /* they sit under the bulbs */
    if (open) for (i = 0; i < 9; i++) { /* passengers, some leaning out to wave */
      var rd2 = S.seats[i]; if (!rd2) continue; n = rd2.v; x = TX + 4 + i * 5; y = tb(4 + i * 5) + [0, 0, 2, 1, 1, 0][n]; q = rlit('#f0b498', 1); rect(x - 1, y - 10, 3, 3, rlit(COAT[n], 1)); rect(x - 1, y - 13, 3, 3, q); hl(x - 1, y - 14, 3, rlit(['#8c4c48', '#4c4468', '#ffd070', '#7c5c50', '#e8e4ec', '#5c3c58'][n], 1)); if (n === 1) hl(x - 2, y - 14, 5, rlit('#4c4468', 1)); if (rd2.hat) hl(x - 2, y - 14, 5, rlit('#fff0c0', 1)); if (rd2.w) { n = Math.sin(t * 5 + i) > 0 ? 1 : 0; px(x + 2, y - 11, q); px(x + 3, y - 12, q); rect(x + 3 + n, y - 14, 1, 2, q); }
    } else if (!snow && !sleet && !storm) [5, 19, 26, 40].forEach(function (a, m) { rect(TX + a, tb(a) - 13, 2, 4, ob5(['#5c4c88', '#a84c68', '#3c7c98', '#c87840'][m], 1)); });
    if (windy) for (i = 0; i < 3; i++) { x = TX + [4, 32, 42][i]; y = tb(x - TX) - 20; vl(x, y - 6, 6, crm); flag(k0, x + 1, y - 6, 9, 4, fc(i + 2), gust(k0, x)); }
    if (downp || hail || sleet) for (i = 2; i < TW - 2; i += 3) { if (downp) { q = (t * 2.2 + hsh(i)) % 1; vl(TX + i, tb(i) - 17 + q * 13, 3, '#f0fafc', 0.75); q = (t * 3 + hsh(i * 3)) % 1; if (q < 0.5) { px(TX + i - 1, tb(i) - 22 - q * 4, '#ffffff'); px(TX + i + 1, tb(i) - 22 - q * 4, '#ffffff'); } } if (hail) hl(TX + i, tb(i) - 21, 1 + (i & 1), '#ffffff'); if (sleet) vl(TX + i, tb(i) - 16, 1 + (i * 7) % 3, ob5('#e8f6ff', 1)); }
    if (!storm) [8, 13, 33, 38].forEach(function (a) { rect(TX + a - 1, tb(a), 4, 2, dkp); rect(TX + a, tb(a) + 2, 2, 1, dkp); q = Math.floor(S.d / 1.6) & 3; px(TX + a + (q === 1 || q === 2 ? 1 : 0), tb(a) + (q > 1 ? 1 : 0), ob5('#b8a8b8', 1)); /* a glint on the hub goes round */ });
    y = Math.round(gx(trx + 1)) - 24; if (storm) { line(TX + 13, cy0 - 16, trx, y + 1, wire); line(TX + 20, cy0 - 19, trx, y + 1, wire); line(trx - 4, y + 1, trx + 4, y - 1, wire); } else { line(TX + 18, tb(18) - 20, TX + 22, y + 1, wire); line(TX + 28, tb(28) - 20, TX + 24, y + 1, wire); hl(TX + 19, y, 9, wire); }
    if (!storm) { rect(fx - 2, fy - 6, 2, 3, mix(ob5('#fff4c0', 1), '#fffbe0', Lw)); rect(TX, tb(0) - 5, 1, 2, '#ff5c5c'); } if (L && !storm) glow(fx, fy - 5, 8, '#ffd880', (fog && k.dayF > 0.3 ? 0.24 : 0.5) * L * af);

    /* ---- page-specific foreground ---- */
    /* water on the ground belongs to the weather, not to the place: it spreads and dries wherever the tram happens to be */
    if (wt > 0.02 && !partly && !light && !downp) {
      /* the mirror: everything above, upside down, drawn long and trembling */
      var dp = tm(k, '#2c4884', '#3c306c', '#101844'), am = 0.92, wq;
      for (j = 43; j < H; j++) for (x = clip.x0; x < clip.x1; x++) {
        var ys = x >= TX && x < fx ? tb(x - TX) + 3 : gy(x) + 2; if (j < ys) continue; wq = wt > 0.99 ? 1 : clamp((wt * 1.35 - patch(x + rd, j, 46)) * 3.2, 0, 1); if (wq <= 0) continue; var dd = j - ys, xo = clamp(x + Math.round(Math.sin(j * 0.62 + t * 1.5) * (0.25 + dd * 0.05)), 0, W - 1), sy = Math.max(0, Math.floor(ys - 1 - dd * 1.12)), p1 = (sy * W + xo) * 3, p2 = (Math.max(0, sy - 2) * W + xo) * 3, d = (j * W + x) * 3, f = am * (1 - dd * 0.012), e;
        for (e = 0; e < 3; e++) { q = Math.max(fb[p1 + e], fb[p2 + e] * 0.92); q = dp[e] + (q - dp[e]) * f; fb[d + e] = wq < 1 ? fb[d + e] + (q - fb[d + e]) * wq : q; }
      }
      for (i = 0; i < 7; i++) { y = 46 + i * 3; x = Math.round(((hsh(i * 4.4) * 170 - S.d * (1 + i * 0.05)) % 170 + 170) % 170) - 30; hl(x, y, 12 + i * 3, tm(k, '#b8d0f0', '#d8a8c4', '#5c70b8'), 0.4 * wt); }
      if (st && wt > 0.3) { rings(k0, 9, function (h) { return h * W; }, 46, 62); }
    }
    if (lv > 0.02 && !partly && !light) {
      /* the whole street is running water, up to the axles */
      var fw2 = tm(k, '#8cb0bc', '#9484a8', '#304c68'), fw3 = tm(k, '#e4f4f4', '#ecc8c4', '#90b0c4');
      for (y = 37; y < H; y++) for (x = clip.x0; x < clip.x1; x++) { n = gy(x) + 2 + (lv > 0.99 ? 0 : Math.ceil((1 - lv) * (H - gy(x) - 2) + n1((x + rd) / 9, 47) * 3 * (1 - lv))); if (y < n) continue; q = n - 1 - Math.round((y - n) * 1.1); px(x, y, fw2, 1); q = Math.max(0, q); var p7 = (q * W + clamp(x + Math.round(Math.sin(y * 0.7 + t * 3) * 1.4), 0, W - 1)) * 3, d7 = (y * W + x) * 3; for (j = 0; j < 3; j++) fb[d7 + j] += (fb[p7 + j] - fb[d7 + j]) * 0.28; }
      for (i = 0; i < 12 * lv; i++) { y = 50 + (i * 5) % 14; x = ((hsh(i * 4.1) * 180 - S.d * 1.1 - t * 9) % 180 + 180) % 180 - 26; hl(x, y, 8 + i, fw3, 0.45); }
      if (pr.downpour > 0.1) for (i = 0; i < 30 * lv; i++) { q = t * 2.1 + hsh(i * 2.9); n = Math.floor(q); q -= n; x = Math.floor(hsh(i * 7.7 + n * 1.9) * W); y = 50 + Math.floor(hsh(i * 3.1 + n) * 13); if (q < 0.55) { j = q < 0.25 ? 1 : 2; px(x, y - (q < 0.25 ? 2 : 0), '#ffffff'); px(x - j, y - j, '#ffffff'); px(x + j, y - j, '#ffffff'); hl(x - 1, y, 3, fw3); } else hl(x - 2, y, 5, fw3, 1 - q); }
    }
    if (open && !partly && k.dayF > 0.2) { for (x = TX + 2; x < fx + 3; x++) { y = tb(x - TX) + 3; if (x < W) vl(x, y, 3, scl(rcl, 0.8), 0.7 * k.dayF); } }
    if (clear) slots(Math.floor(S.d * 1.45), 74, 71, 14, function (n, sx, h) { rect(sx, 59, 15, 5, ob5('#d8805c', 1)); hl(sx - 1, 59, 17, ob5('#f0a078', 1)); for (j = 0; j < 7; j++) { rect(sx + j * 2, 57 - (j * 5 % 3), 2, 3, ob5('#50b068', 1)); px(sx + j * 2 + 1, 56 - (j * 5 % 3), ob5(BR[(j + Math.abs(n)) % 6], 1)); } });
    if (cloudy) {
      for (i = 0; i < 40; i++) { x = Math.round(((hsh(i * 2.1) * 134 - S.d) % 134 + 134) % 134) - 3; y = gy(x) + 2 + Math.floor(hsh(i * 5.7) * 10); hl(x, y, 2, ob5(['#e89038', '#d85c40', '#f0c050'][i % 3], 1)); }
      for (i = 0; i < 20; i++) { q = (hsh(i * 3.3) + t * (0.05 + 0.03 * hsh(i))) % 1; x = ((hsh(i * 7.1) * 150 - S.d * 0.8 + Math.sin(q * 11 + i) * 5 + q * 26) % 150 + 150) % 150 - 10; rect(x, 18 + q * 42, Math.sin(q * 16 + i) > 0 ? 2 : 1, Math.sin(q * 16 + i) > 0 ? 1 : 2, ob5(['#f09838', '#e06040', '#f8c850'][i % 3], 1)); }
    }
    if (partly) {
      /* two very different boats on the near water */
      hslots(Math.floor(S.d * 1.1 - t * 2.5), 88, 87, 24, function (n, sx, h, hr) { if (hr === 1) hand(sx + (n & 1 ? 14 : 12), 55, 0, 8); if (hr === 2) { if (n & 1) return; /* night fisherman, lantern on the bow */ y = 61 + Math.round(Math.sin(t * 1.1 + n) * 0.6); hl(sx - 10, y, 26, wdk); hl(sx - 8, y + 1, 22, scl(wdk, 0.75)); sit(sx - 3, y, 3); q = Math.round(Math.sin(t * 0.7) * 1.2); line(sx + 1, y - 3, sx + 11, y - 9 + q, ob5('#d8b480', 1)); vl(sx + 11, y - 9 + q, 11 - q, ob5('#a8b8c8', 1), 0.6); vl(sx - 8, y - 8, 8, wdk); hand(sx - 9, y - 11, 0, 12); for (j = 0; j < 3; j++) hl(sx - 12 + (j & 1), y + j, 7 - j, '#ffb850', 0.6); return; } var b = 61 + Math.round(Math.sin(t * 1.3 + n) * 0.6), hu = ob5(n & 1 ? '#d85048' : '#fff0d0', 1), sn = ob5('#f0b498', 1); q = Math.sin(t * 2.4 + n);
        if (n & 1) { /* racing skiff, lone rower in a straw hat */ hl(sx - 12, b, 28, hu); hl(sx - 9, b + 1, 22, scl(hu, 0.8)); n = Math.round(q * 2); rect(sx - n, b - 5, 3, 5, ob5('#ffffff', 1)); rect(sx - n - Math.round(q), b - 8, 3, 3, sn); hl(sx - n - 1 - Math.round(q), b - 9, 5, ob5('#ffd868', 1)); line(sx + 2 - n, b - 3, sx + 5 + Math.round(q * 5), b + 2, ob5('#b07858')); }
        else { /* broad tub: grandmother, child trailing a hand, dog at the bow, green parasol */ for (j = 0; j < 4; j++) hl(sx - 9 + j, b - 2 + j, 22 - j * 2, j === 1 ? ob5('#48a0a8', 1) : hu); rect(sx - 6, b - 7, 4, 5, ob5('#a868b8', 1)); rect(sx - 6, b - 10, 3, 3, sn); hl(sx - 6, b - 11, 3, ob5('#ece8f0', 1)); vl(sx - 1, b - 14, 12, ob5('#b07858')); brolly(sx - 1, b - 16, ob5('#58b070', 1), 6); rect(sx + 3, b - 5, 3, 3, ob5('#f0a838', 1)); rect(sx + 3, b - 8, 3, 3, sn); hl(sx + 3, b - 8, 3, ob5('#8c4c48', 1)); rect(sx + 9, b - 5, 3, 3, ob5('#fff4e4', 1)); rect(sx + 10, b - 7, 3, 2, ob5('#a8705c', 1)); } });
      /* shadow of each cloud slides over everything; the gaps are pools of sun */
      if (k.dayF > 0.05) for (x = 0; x < W; x++) { q = pool(x); vl(x, 24, 40, '#4c70b0', (1 - q) * 0.3 * k.dayF * w2.partly); if (q > 0.05) { vl(x, 24, 40, '#fff0a8', q * 0.14 * k.dayF * w2.partly); if (q > 0.7 && hsh(x * 3 + Math.floor(t * 0.9 + hsh(x) * 5) * 7) > 0.8) hl(x, 59 + Math.floor(hsh(x * 7) * 5), 2, '#ffffff', 0.85); } }
    }
    if (fog) {
      mist(22, 64, 0.3 * (1 - 0.75 * N), 11);
      /* the other tram: a glow, a lamp, a blue shape, then white again */
      q = ((t + 14) % 31) / 9; if (q < 1.25) { var ox = Math.round(150 - q * 190), bl = tq('#4c84c4'), bb = 63, fa, m; glow(ox - 2, bb - 7, 17, '#ffd890', clamp(q * 5, 0, 1) * (0.55 - 0.3 * k.dayF));
        for (i = 0; i < 50; i++) { x = ox + i; if (x < 0 || x >= W) continue; fa = smooth((128 - x) / 40) * smooth((x + 14) / 34); m = Math.min(i, 49 - i); n = m === 0 ? 3 : m < 3 ? 1 : 0; vl(x, bb - 23 + n, 3, crm, fa); vl(x, bb - 20 + n, 3 - n, bl, fa); vl(x, bb - 18, 9, m > 1 && i % 8 > 1 ? '#ffe8ac' : crm, fa); vl(x, bb - 9, 7, bl, fa); px(x, bb - 7, crm, fa); vl(x, bb - 2, 3, mix(bl, '#403c68', 0.5), fa); if (i === 13 || i === 14 || i === 30 || i === 36 || i === 37) vl(x, bb - 13 - (i === 30 ? 2 : 0), 4 + (i === 30 ? 2 : 0), ob5('#5c5484', 1), fa * 0.8); }
        disc(ox, bb - 6, 2, '#ffffff', 1); }
    }
    if (downp) {
      q = clamp(S.v / 5, 0.15, 1) * lv * af; for (i = 0; i < 26; i++) { n = Math.round((10 * Math.exp(-Math.pow((i - 9) / 5, 2)) + 1.2 * Math.sin(t * 7 + i * 0.8)) * q); if (n < 1) continue; vl(fx - 8 + i, fy + 6 - n, n + 1, ob5('#a8d4e4', 1)); vl(fx - 8 + i, fy + 6 - n, Math.max(1, n >> 2), '#ffffff'); } for (i = 0; i < 16; i++) { n = (t * 1.4 + hsh(i)) % 1; rect(fx + 3 + n * (6 + i), fy - 3 - Math.sin(n * 2.9) * (5 + i % 6) * q, 2, 1, '#ffffff', 1 - n * 0.5); }
      for (i = 0; i < TW; i++) { n = Math.round((2.2 + 1.2 * Math.sin(i * 0.5 + t * 6)) * q); vl(TX + i, tb(i) + 3 - n, n, i & 3 ? ob5('#c8e8f0', 1) : '#ffffff', 0.85); }
      /* down the middle of the high street: a duck and three ducklings, each with its own mind */
      q = t * 5 - S.d * 0.8; x = Math.round((q % 210 + 210) % 210) - 30; if (hourOf('duck', Math.floor(q / 210)) === 2) { /* the fire brigade comes by boat */ y = 61 + Math.round(Math.sin(t * 1.7)); hl(x - 6, y - 3, 30, ob5('#e04838', 1)); hl(x - 4, y - 2, 26, ob5('#b83830', 1)); hl(x - 2, y - 1, 22, ob5('#8c2c30', 1)); hl(x - 6, y - 4, 30, ob5('#ffe0a0', 1)); [0, 9].forEach(function (a, m) { sit(x + a, y - 4, m ? 1 : 3, m); hl(x + a, y - 11, 4, ob5('#ffd048', 1)); hl(x + a - 1, y - 10, 5, ob5('#ffd048', 1)); }); q = Math.sin(t * 2.2) * 5; line(x + 5, y - 6, x + 7 + q, y + 1, wdk); vl(x + 21, y - 12, 8, wdk); hand(x + 20, y - 14, 0, 13); } else [[0, 1, '#fff8ec'], [-9, 0, '#ffd850'], [-14, 0, '#f0b848'], [-21, 0, '#c89860']].forEach(function (a, m) { y = 60 + Math.round(Math.sin(t * 2 + m * 1.7)) - (m === 2 ? 2 : 0); q = ob5(a[2], 1); if (a[1]) { rect(x - 2, y - 2, 7, 3, q); px(x - 3, y - 3, q); rect(x + 4, y - 6, 3, 4, ob5('#48a078', 1)); hl(x + 7, y - 4, 2, ob5('#ff9838', 1)); } else { rect(x + a[0], y - 1, 4 - (m === 3 ? 1 : 0), 2, q); rect(x + a[0] + 2, y - 3, 2, 2, q); px(x + a[0] + 4, y - 2, ob5('#ff8038', 1)); } });
      /* yellow mackintosh, both feet into the flood */
      hslots(Math.floor(S.d * 1.15), 196, 71, 16, function (n, sx, h, hr) { if (hr === 2) return; q = (t * 0.7 + hsh(n)) % 1; j = Math.round(Math.sin(Math.min(1, q * 1.6) * PI) * 6); y = 60 - j; var yl = ob5('#ffd030', 1); rect(sx - 1, y - 7, 6, 4, yl); hl(sx - 2, y - 4, 8, yl); rect(sx, y - 10, 4, 3, yl); rect(sx + 2, y - 9, 2, 2, ob5('#f0b498', 1)); rect(sx, y - 3, 2, 3, ob5('#e04c50', 1)); rect(sx + 3, y - 3, 2, 3, ob5('#e04c50', 1)); if (q > 0.6) for (i = 0; i < 8; i++) { n = (q - 0.6) * 2.5; rect(sx + 2 + (i - 3.5) * 3 * n, 60 - Math.sin(n * PI) * (3 + (i * 3) % 5), 2, 2, '#ffffff', 1 - n * 0.7); } });
    }
    if (hail) {
      /* everything it has left behind: a scatter on the road, a drift along the kerb */
      for (i = 0; i < 30; i++) { if (hsh(i * 1.1) > 0.35 + 0.65 * dv) continue; x = Math.round(((hsh(i * 2.7) * 140 - S.d) % 140 + 140) % 140) - 6; y = gy(x) + 2 + Math.floor(hsh(i * 6.1) * 12); rect(x, y, 2, 2, '#ffffff'); hl(x, y + 2, 2, ob5('#90a8c4')); }
      for (x = 0; x < W; x++) if (x < TX || x > fx) { n = Math.round(2.4 * dv * n1((x + rd) / 6, 58)); if (n > 0) vl(x, gy(x) + 1 - n, n, '#ffffff'); }
      /* a traveller sprints by with his suitcase for a roof */
      hslots(Math.floor(S.d * 1.2 - t * 15), 190, 73, 20, function (n, sx, h, hr) { if (hr === 2) return; var b = 62; j = Math.floor(t * 15 / 5) & 1; rect(sx - 4, b - 17, 13, 4, ob5('#c87850', 1)); hl(sx - 4, b - 16, 13, ob5('#e8a878', 1)); rect(sx + 1, b - 13, 3, 3, ob5('#f0b498', 1)); rect(sx, b - 10, 4, 5, ob5('#5868b0', 1)); px(sx - 1, b - 12, ob5('#5868b0', 1)); px(sx + 5, b - 12, ob5('#5868b0', 1)); line(sx + 1, b - 5, sx - 2 + j * 3, b, ob5('#5c4870')); line(sx + 3, b - 5, sx + 6 - j * 4, b, ob5('#5c4870')); });
    }
    if (sleet) {
      /* sweeper: a big turning broom throws the slush aside in heavy lumps */
      var bcx = fx + 5, bcy = fy - 1, sc3 = ob5('#c0b4bc', 1), sc4 = ob5('#e8e6ee', 1); line(fx - 1, fy - 7, bcx, bcy, dkp); disc(bcx, bcy, 5, ob5('#e0a848', 1)); for (j = 0; j < 6; j++) { q = j * PI / 3 + S.d * 0.5; line(bcx, bcy, bcx + Math.cos(q) * 5, bcy + Math.sin(q) * 5, ob5('#a8703c', 1)); } disc(bcx, bcy, 1, dkp);
      q = clamp(S.v / 5, 0, 1) * af; if (q > 0.05) for (i = 0; i < 34; i++) { n = (t * 1.1 + hsh(i * 2.3)) % 1; j = hsh(i * 5.1); rect(bcx + 4 + n * (10 + j * 16) * q, bcy + 3 - Math.sin(n * 2.7) * (4 + j * 7) * q + n * 5, 2 + (i & 1), 2, i % 3 ? sc3 : sc4, 1 - Math.max(0, n - 0.8) * 4); }
      for (x = 0; x < TX; x++) { y = gy(x); vl(x, y + 3, 3, tm(k, '#8494ac', '#947c94', '#3c4868')); px(x, y + 4, rail); if (n1((x + S.d) / 9, 59) > 0.6) px(x, y + 5, '#f0f6fa', 0.7); }
    }
    if (light && LF) {
      /* the far flash rims the tram and jumps to the trolley */
      for (i = 0; i < TW; i++) px(TX + i, tb(i) - 21 + (i < 2 || i > TW - 3 ? 2 : 0), '#f0e8ff', LF); vl(fx, tb(TW) - 16, 13, '#e0d0ff', LF * 0.8);
      y = Math.round(gx(TX + 24)) - 24; glow(TX + 23, y, 8, '#58a0ff', LF * 0.9); rect(TX + 22, y - 1, 3, 2, '#e0f4ff', LF); for (i = 0; i < 6; i++) { q = (t * 0.8 + i / 6) % 1; px(TX + 23 + (i - 2.5) * q * 6, y + q * q * 12, '#a8d8ff', LF * (1 - q)); }
    }
    if (windy) {
      /* cloud shadows race over roofs and road */
      if (k.dayF > 0.2) for (x = 0; x < W; x++) { q = clamp((n1((x - t * 24) / 52, 77) - 0.52) * 5, 0, 1) * 0.2 * k.dayF * w2.windy; if (q > 0.01) vl(x, gy(x) - 14, 40, '#5870a8', q); }
      /* blossom comes in on the front of every gust */
      for (i = 0; i < 54 * w2.windy; i++) { q = t * 40 / 190 - hsh(i * 2.3) * 0.36 + (i & 1 ? 0 : 0.03); x = (q - Math.floor(q)) * 190 - 14; y = 12 + hsh(i * 5.9 + Math.floor(q) * 1.3) * 50 + Math.sin(x * 0.07 + i) * 4; n = Math.sin(x * 0.2 + i) > 0; rect(x, y, n ? 2 : 1, n ? 1 : 2, ob5(['#ff9cc0', '#ffd0e0', '#fff4f4', '#8cd078'][i & 3], 1)); }
      /* a hat gets away and is chased */
      q = (t / 17) % 1; if (q < 0.5 && hourOf('hat', Math.floor(t / 17)) < 2) { q *= 2; x = Math.round(-8 + q * 178); y = Math.round(gy(clamp(x, 0, 127)) + 1 - 17 * Math.abs(Math.sin(q * 10))); var hp = ob5('#d83c90', 1); spin(x + 1, y, q * 21, [[-5, 1, 10, 1, hp], [-3, -3, 6, 4, hp], [-3, 0, 6, 1, ob5('#fff0b8', 1)]]); var rx = x - 17, ry = gy(clamp(rx, 0, 127)) + 7; n = Math.floor((q * 178 + S.d) / 5) & 1; rect(rx, ry - 8, 4, 5, ob5('#3c78c8', 1)); rect(rx + 1, ry - 11, 3, 3, ob5('#f0b498', 1)); hl(rx + 1, ry - 12, 3, ob5('#6c4458', 1)); hl(rx + 4, ry - 8 - n, 4, ob5('#f0b498', 1)); line(rx + 1, ry - 3, rx - 1 - n * 2, ry, ob5('#5c4870')); line(rx + 2, ry - 3, rx + 5 - n * 2, ry, ob5('#5c4870')); }
      /* a bunch of balloons gets loose and sails off past the castle */
      q = ((t + 9) / 31) % 1; if (q < 0.62 && hourOf('bal', Math.floor((t + 9) / 31)) < 1) { q /= 0.62; x = 40 + q * 92; y = 70 - 84 * Math.pow(q, 0.75) + Math.sin(q * 15) * 2; [[0, 0], [5, -2], [2, -5], [7, 3], [-3, -4]].forEach(function (a, m) { line(Math.round(x + a[0] + 1), Math.round(y + a[1] + 4), Math.round(x - 3), Math.round(y + 12), ob5('#fff4e0'), 0.6); }); [[0, 0], [5, -2], [2, -5], [7, 3], [-3, -4]].forEach(function (a, m) { rect(x + a[0], y + a[1], 4, 4, ob5(BR[m], 1)); hl(x + a[0] + 1, y + a[1] + 4, 2, ob5(BR[m], 1)); px(x + a[0] + 1, y + a[1], '#ffffff', 0.8); }); }
      /* cyclist bent into the wind */
      hslots(Math.floor(S.d * 1.3 + t * 5), 340, 87, 24, function (n, sx, h, hr) { if (hr === 2) return; if (hr) { rect(sx - 3, 54, 2, 2, '#fff0b0'); glow(sx - 3, 55, 9, '#ffd070', 0.45); } var g1 = gust(k0, sx), b = 62, wl = ob5('#5c5478', 1), jk = ob5(COAT[Math.abs(n * 5) % 6], 1), ln = Math.round(g1 * 2); [0, 11].forEach(function (a) { for (j = 0; j < 16; j++) px(Math.round(sx + a + Math.cos(j * PI / 8) * 3), Math.round(b - 3 + Math.sin(j * PI / 8) * 3), wl); px(sx + a, b - 3, wl); }); line(sx, b - 3, sx + 2, b - 9, jk); line(sx + 2, b - 7, sx + 8, b - 7, jk); line(sx + 8, b - 8, sx + 5, b - 3, jk); line(sx + 11, b - 3, sx + 8, b - 7, jk); j = Math.floor((t * 5 + S.d * 0.3) / 2.5) & 1; line(sx + 7, b - 9, sx + 5 + j, b - 4 + j, ob5('#5c4870')); for (j = 0; j < 5; j++) hl(sx + 6 - Math.round(j * (0.5 + ln * 0.3)), b - 10 - j + (ln >> 1), 4, jk); q = sx + 4 - Math.round(ln * 1.3); y = b - 17 + ln; rect(q, y, 3, 3, ob5('#f0b498', 1)); hl(q, y - 1, 3, ob5('#ffd048', 1)); hl(sx + 2, b - 12 + (ln >> 1), 4, ob5('#f0b498', 1)); flag(k0, q + 3, y + 2, 9, 2, [ob5('#f05058', 1)], g1); });
    }
    if (rain) {
      /* bow wave off the leading wheel, wake trailing behind */
      q = clamp(S.v / 6, 0, 1) * wt * af; if (q > 0.05) { var wv = '#f4fbff', w9 = tm(k, '#a8c8f0', '#d0a8d0', '#7890d8'); for (i = 0; i < 13; i++) { n = Math.round((5.5 * Math.exp(-Math.pow((i - 5) / 3.4, 2)) + 0.8 * Math.sin(t * 6 + i)) * q); vl(fx - 5 + i, fy + 3 - n, n + 1, w9); if (n > 0) px(fx - 5 + i, fy + 3 - n, wv); } for (i = 0; i < 8; i++) { var pp = (t * 1.5 + i / 8) % 1; px(fx + 3 + pp * (5 + i), fy - Math.sin(pp * 2.8) * (4 + i % 3) * q, wv, 1 - pp * 0.6); } for (i = 0; i < 40; i++) { px(fx - 6 - i, fy + 5 + i * 0.13 + Math.sin(i * 0.7 - t * 4) * 0.6, wv, 0.6 * q * (1 - i / 40)); } }
      /* now and then someone passes close by under a big umbrella */
      slots(Math.floor(S.d * 1.5), 230, 73, 16, function (n, sx, h) { q = Math.round(Math.sin(t * 2.4 + n) * 0.7); vl(sx, 50, 14, ob5('#584c74')); brolly(sx, 48 + q, ob5(BR[Math.abs(n * 5) % 6], 1), 9); for (j = -1; j <= 1; j++) vl(sx + j * 6, 50 + q + Math.abs(j), 4 - Math.abs(j), scl(ob5(BR[Math.abs(n * 5) % 6], 1), 0.82)); n = ob5(COAT[Math.abs(n * 3) % 6], 1); rect(sx - 1, 55 + q, 4, 4, ob5('#6c4458', 1)); hl(sx - 2, 59 + q, 6, n); hl(sx - 3, 60 + q, 8, n); rect(sx - 4, 61 + q, 10, 4, n); });
    }
    if (snow) {
      /* swept rails behind the blade, deep untouched snow ahead of it */
      var bx = fx + 7, pt = tm(k, '#a4acd0', '#b890b4', '#5460a4'), sh = tm(k, '#ccd4f4', '#dca8c4', '#6c7cc4');
      for (x = 0; x < W; x++) { y = gy(x) + 3; if (x < TX) { vl(x, y - 1, 5, pt, cv); px(x, y, rail); px(x, y + 2, rail); vl(x, y + 4, 1, wh, cv); } else if (x > bx) { n = Math.round((3 + 1.5 * n1((x + rd) / 9, 81)) * cv); if (n) { vl(x, y - n, n + 5, wh, cv); px(x, y - n + 5, sh, cv); } } }
      for (j = 0; j < 10; j++) { q = Math.round(8 * Math.pow(j / 9, 1.4)); hl(fx - 1, fy - 7 + j, q + 2, j < 2 ? ob5('#dce8f4', 1) : ob5(j & 1 ? '#7498bc' : '#88aacc', 1)); px(fx + q, fy - 7 + j, '#ffffff'); }
      q = clamp(S.v / 5, 0, 1) * cv * af; /* the arc */
      var dn = 1, pw = mix(tm(k, '#b4c4ee', '#d0a4cc', '#8494dc'), '#ffffff', 0.55 * dn);
      if (q > 0.05) for (i = 0; i < 120; i++) { var u = (hsh(i * 2.7) + t * 0.85) % 1, la = hsh(i * 6.1), r = Math.round(2 + (1.6 - 1.3 * dn) * Math.sin(u * PI) - (la > 0.8 ? 1 : 0)), bd = i % 5 === 0 ? 1 : i % 3 === 0 ? 0 : 2, lb = [0.55, 0.74, 0.92][bd] + la * 0.09, ax = fx + 5 + u * (6 + lb * 26 * (1 - 0.35 * dn)) * q, ay = fy + 1 + 2 * dn - Math.sin(Math.pow(u, 0.85) * PI) * (4 + lb * 22 * (1 - 0.72 * dn)) * q + u * (6 - 2 * dn); rect(ax, ay, r, r, bd === 1 ? pw : '#ffffff', 1 - Math.max(0, u - 0.75) * 2.6); }
      /* near bank with children sledging */
      for (x = 0; x < W; x++) { y = Math.round(61 - 4 * n1((x + S.d * 1.3) / 34, 85)); vl(x, y, H - y, W4(rcl)); px(x, y + 2, sh, cv); }
      hslots(Math.floor(S.d * 1.3 - t * 3), 150, 88, 24, function (n, sx, h, hr) { if (hr !== 1) return; /* time to go home: pulled by grandfather, lantern in hand */ y = Math.round(61 - 4 * n1((sx + S.d * 1.3) / 34, 85)); man(sx + 12, y, COAT[4], '#e8e4ec', false, t * 3); line(sx + 12, y - 5, sx + 5, y - 2, ob5('#d8c0a0', 1)); hl(sx - 4, y, 10, ob5('#c84848', 1)); hl(sx - 3, y - 1, 8, ob5('#e8a860', 1)); sit(sx - 2, y - 1, 2); hand(sx + 19, y - 7, y, 6); });
      hslots(Math.floor(S.d * 1.3 - t * 19), 104, 87, 20, function (n, sx, h, hr) { if (hr) return; y = Math.round(61 - 4 * n1((sx + S.d * 1.3) / 34, 85)); hl(sx - 1, y, 10, ob5('#c84848', 1)); px(sx + 9, y - 1, ob5('#c84848', 1)); hl(sx, y - 1, 8, ob5('#e8a860', 1)); for (j = 1; j >= 0; j--) { if (!j) y--; rect(sx + 1 + j * 4, y - 5, 3, 4, ob5(COAT[(Math.abs(n) + j * 2) % 6], 1)); rect(sx + 1 + j * 4, y - 7, 3, 2, ob5('#f0b498', 1)); hl(sx + 1 + j * 4, y - 8, 3, ob5(j ? '#48b0d0' : '#f05060', 1)); if (!j) { px(sx + 2, y - 9, ob5('#fff4e0', 1)); y++; } } hl(sx - 3 - (Math.floor(t * 4) & 1), y - 5, 4, ob5('#ffd048', 1)); for (j = 0; j < 4; j++) rect(sx - 4 - j * 3, y - 1 - (j & 1), 2, 1, '#ffffff', 0.8 - j * 0.15); });
    }
    if (storm) {
      /* wet cobbled hill; rain water races down the gutter and along both rails */
      var f1 = tm(k, '#7cb4c4', '#b494ac', '#3c7088'), f2 = tm(k, '#e4f8f8', '#ffd8cc', '#98c8d4'), mo = scl(rcl, 0.74), hi2 = mix(rcl, sk[2], 0.34), fw = t * 24 + S.d, row, off;
      for (x = 0; x < W; x++) { y = gy(x);
        for (j = 4; j < H - y; j++) { row = Math.floor(j / 3); off = (((x + rd + (row & 1) * 2) % 5) + 5) % 5; q = hsh(Math.floor((x + rd + (row & 1) * 2) / 5) * 3.3 + row * 7.7); px(x, y + j, j % 3 === 2 || off === 4 ? mo : q > 0.72 ? hi2 : q < 0.2 ? mix(rcl, mo, 0.4) : rcl); }
        px(x, y, ob5('#d8dce0')); px(x, y + 1, mo);
        q = n1((x + fw) / 11, 91); vl(x, y + 2, 2, f1, 0.55 + 0.4 * dv); if (q > 0.62) px(x, y + 2, f2, 0.9); 
        [8, 13].forEach(function (a, m) { px(x, y + a - 1, scl(rail, 0.95)); q = n1((x + fw * (0.8 + m * 0.15)) / 16 + m * 9, 95); px(x, y + a, q > 0.72 ? f2 : q > 0.35 ? f1 : mo, 0.4 + 0.5 * dv); }); }
      [9, 34].forEach(function (a) { for (j = 0; j < 7; j++) { n = Math.round((2.6 - Math.abs(j - 2) * 0.6 + Math.sin(t * 5 + j) * 0.5) * dv); if (n > 0) vl(TX + a - 3 + j, tb(a) + 4 - n, n, f2, 0.8); } });
      for (j = 0; j < 9; j++) hl(fx + 2 + j * 3, gy(fx + 6 + j * 3) + 6 + (j % 3) * 2, 4, '#ffeeb0', (0.5 - j * 0.045) * af);
      /* one headlamp boring up the hill */
      for (i = 0; i < W - fx + 2; i++) { q = Math.round(1.5 + i * 0.27); y = Math.round(fy - 5 - i * 0.31); vl(fx + i, y - q, q * 2 + 1, '#ffeeb0', 0.5 * af * (1 - i / 62)); vl(fx + i, y - (q >> 1), q + 1, '#fff6d0', 0.32 * af * (1 - i / 52)); }
      glow(fx, fy - 5, 9, '#fff0b8', 0.75 * af); disc(fx - 1, fy - 5, 2, '#ffffff');
      /* soft blue sparks where the bow meets the wire */
      q = (t * 0.21) % 1; q = q < 0.24 ? Math.sin(q / 0.24 * PI) : 0; if (q > 0.02) { y = Math.round(gx(trx + 1)) - 24; glow(trx, y, 6, '#60a8ff', q * 0.6); rect(trx - 1, y - 1, 3, 2, '#d8f0ff', q); for (i = 0; i < 6; i++) { var sp = (t * 0.9 + i / 6) % 1; px(trx + (i - 2.5) * sp * 5, y + sp * sp * 11, '#a0d0ff', q * (1 - sp)); } }
      /* torn leaves and a runaway umbrella */
      for (i = 0; i < 13; i++) { q = (hsh(i * 3.7) + t * (0.17 + 0.05 * hsh(i))) % 1; x = 134 - q * 146; y = 16 + hsh(i * 8.3) * 32 + Math.sin(q * 17 + i) * 3; rect(x, y, 2, 1 + (i & 1), ob5(i % 3 ? '#8cc078' : '#e8b050', 1)); }
      q = (t / 13) % 1; if (q < 0.42) { q /= 0.42; x = Math.round(136 - q * 150); y = Math.round(30 - 12 * Math.sin(q * 5.5)); n = ob5('#f05868', 1); spin(x, y, 0.5 - q * 15, [[-2, -4, 4, 1, n], [-4, -3, 8, 1, n], [-5, -2, 10, 2, n], [-5, -2, 4, 1, mix(n, '#ffffff', 0.3)], [0, 0, 1, 6, ob5('#e8e0e8', 1)]]); }
    }
    if (!fog && w2.fog > 0.02) { mist(16, 62, 0.8, 7); mist(26, 70, 0.5, 11); }
    }

    /* ---- what falls: the first drops, then more and more; thins out the same way ---- */
    function under(x) { for (var i = 0; i < S.sm.length; i++) if (Math.abs(x - S.sm[i]) < HB) return 40; return 0; }
    function falling() {
      var x, y, i, j, n, q, a;
      if ((a = pr.downpour) > 0) {
      if (st) for (i = 0; i < 40 * a; i++) { q = t * 1.5 + hsh(i * 3.1); n = Math.floor(q); q -= n; x = Math.floor(hsh(i * 5.3 + n * 1.7) * W); vl(x, q * 74 - 9, 9, '#f8fcff', 0.5); }
      }
      if ((a = pr.hail) > 0) {
      /* balls drop, ping off whatever they meet, hop twice and lie still */
      for (i = 0; i < 42 * a; i++) { q = t * 0.62 + hsh(i * 4.7); n = Math.floor(q); q = (q - n) / 0.62; var hx = hsh(i * 7.3 + n * 2.1) * W, onT = hx > TX && hx < fx, sf = onT ? (gyA(hx) + 1) - 22 : gyA(hx) + 1 + Math.floor(hsh(i * 3) * 11) + under(hx), dr2 = (hsh(i + n * 5) - 0.5) * 26, u2; if (q < 0.4) { if (!st) continue; y = sf - (0.4 - q) * 150; } else if (q < 0.85) { u2 = (q - 0.4) / 0.45; y = sf - Math.sin(u2 * PI) * (onT ? 9 : 11); hx += dr2 * u2 * 0.6; } else if (q < 1.15) { u2 = (q - 0.85) / 0.3; y = sf - Math.sin(u2 * PI) * 4 + (onT ? u2 * 3 : 0); hx += dr2 * (0.6 + u2 * 0.4); } else { if (onT) continue; y = sf; hx += dr2; } rect(Math.round(hx), Math.round(y), 2, 2, '#ffffff'); px(Math.round(hx) + 1, Math.round(y) + 1, ob5('#a8c0dc', 1)); }
      }
      if ((a = pr.sleet) > 0) {
      if (st) for (i = 0; i < 30 * a; i++) { q = t * (i & 1 ? 0.95 : 0.6) + hsh(i * 3.7); n = Math.floor(q); q -= n; x = hsh(i * 5.9 + n * 1.3) * (W + 20) - q * 14; y = q * 68 - 5; if (i & 1) line(Math.round(x), Math.round(y), Math.round(x - 1), Math.round(y + 3), '#e8f2fa', 0.6); else rect(x, y, 2, 2, '#ffffff', 0.9); }
      }
    ['rain', 'storm'].forEach(function (p) { a = pr[p]; if (!st || a <= 0) return; var rain = p === 'rain', N9 = (rain ? 20 : 46) * a, v9 = rain ? 74 : 104, s9 = rain ? 0.16 : 0.62, l9 = rain ? 5 : 6, cc = tm(k, '#f4faff', '#ffe8f0', '#c4d4f8'); for (i = 0; i < N9; i++) { var per = 82 + 20 * hsh(i), yy9 = (hsh(i * 3.1) * per + t * v9 * (0.85 + 0.3 * hsh(i * 7))) % per - 6, cyc = Math.floor((hsh(i * 3.1) * per + t * v9 * (0.85 + 0.3 * hsh(i * 7))) / per), x9 = hsh(i * 5.3 + cyc * 1.7) * (W + 40) - yy9 * s9; if (rain && yy9 > 44) continue; for (j = 0; j < l9; j++) px(Math.round(x9) + Math.round(j * s9), yy9 - j, cc, (0.72 - j * 0.09)); } });
    a = pr.snow; if (st) for (i = 0; i < 24 * a; i++) { q = (hsh(i * 3.9) + t * (0.1 + 0.05 * hsh(i * 2))) % 1; x = ((hsh(i * 9.7) * W + Math.sin(t * 0.7 + i) * 3 - S.d * 0.6) % W + W) % W; rect(x, q * 60, i % 3 ? 1 : 2, i % 3 ? 1 : 2, '#ffffff'); }
    }
    /* a tall house on the near side of the street: the tram runs behind it, the old place on its left, the new one on its right */
    function nearHouse(sx, kd) {
      var x0 = Math.round(sx) - HB, i, j, x, y, a, h, z, hW = ob5('#84b0c8'), hW2 = ob5('#a8d0dc'), trm = ob5('#fff4e4'), n = Math.round(cv * 3);
      function pane(h) { z = L * smooth((S.lq * 1.3 - h) * 3.5); }
      if (x0 > W || x0 + HB * 2 < 0) return;
      for (i = 0; i < 2; i++) { x = x0 + i * 42; h = (kd + i) % 4;
        var wl = ob5(['#f0b49c', '#a8ccd0', '#f4d8a8', '#ccb8dc'][h]), wd = scl(wl, 0.9), rf = ob5(['#b4607c', '#5c84ac', '#c87060', '#50908c'][h]);
        rect(x, 13, 42, 51, wl); rect(x, 8, 42, 5, W4(rf)); hl(x, 13, 42, trm); hl(x, 14, 42, wd); vl(x + 41, 13, 51, wd); if (n) rect(x, 8 - n, 42, n, wh);
        if (i === (kd & 1)) for (j = 0; j < 6; j++) { hl(x + 10 + j, 12 - j, 22 - j * 2, wl); px(x + 10 + j, 11 - j, W4(trm)); px(x + 31 - j, 11 - j, W4(trm)); }
        for (j = 0; j < 3; j++) { y = x + 4 + j * 13; pane(hsh(kd * 9 + i * 4 + j)); rect(y - 1, 19, 8, 11, trm); rect(y, 20, 6, 9, mix(hW, '#ffd888', z)); hl(y, 20, 6, mix(hW2, '#ffe8b0', z)); vl(y + 3, 20, 9, trm); hl(y - 1, 31, 8, wd); if (cv > 0) hl(y - 1, 30, 8, wh, cv); }
        hl(x, 35, 42, trm); hl(x, 36, 42, wd);
        for (j = 0; j < 2; j++) { y = x + 1 + j * 20; pane(hsh(kd * 5 + i * 7 + j + 31)); for (a = 0; a < 20; a++) { var top = Math.round(47 - 7 * Math.sqrt(1 - Math.pow((a - 9.5) / 10, 2))); vl(y + a, top, H - top, trm); if (a > 1 && a < 18) { vl(y + a, top + 2, 56 - top, mix(hW, '#ffd888', z)); if (a === 9 || a === 10) vl(y + a, top + 2, 56 - top, trm); } }
          if ((kd + i + j) % 2) { /* somebody inside, looking out at the weather */ a = (kd * 2 + i * 3 + j) % 6; h = Math.round(Math.sin(t * 0.9 + a * 2) * 0.8); var bx = y + (j ? 11 : 4); rect(bx - 1, 53, 7, 4, ob5(COAT[a], 1)); rect(bx, 51, 5, 2, ob5(COAT[a], 1)); rect(bx + 1 + h, 47, 4, 4, ob5('#f0b498', 1)); hl(bx + 1 + h, 46, 4, ob5(['#8c4c48', '#4c4468', '#ffd070', '#7c5c50', '#e8e4ec', '#5c3c58'][a], 1)); px(bx + 2 + h, 48, ob5('#4c3c58', 1)); px(bx + 4 + h, 48, ob5('#4c3c58', 1)); }
          rect(y + 2, 57, 16, 7, wd); hl(y + 2, 49, 16, trm); }
        hl(x, 63, 42, W4(ob5('#c8a8a4'))); }
    }
  }
  function arrive(S, n) { /* a new queue forms at the next stop, long before it comes into view */
    var i, o = Math.floor(rR(0, 6)), m = 3; for (i = 0; i < m + 2; i++) S.P.push({ i: n, x: i < m ? 1 + i * 5 : 27 + (i - m) * 9, v: (o + i) % 6, s: 'wait', u: 0, d: 0, ex: i >= m });
  }
  function twin(S, v) { for (var i = 0; i < S.P.length; i++) if (S.P[i].v === v) return true; return false; }
  function people(S, id, dt) {
    var i, j, p, keep = [], open = id === 'clear' || id === 'partly', on = id !== 'storm' && id !== 'lightning', busy = 0, sx;
    for (i = 0; i < S.P.length; i++) { p = S.P[i];
      if (p.s === 'down') { p.u += dt / 0.4; if (p.u >= 1) p.s = 'go'; busy = 1; }
      else if (p.s === 'go') { p.x += 7 * dt; p.d += 7 * dt; }
      else if (p.s === 'in') { busy = 1; j = p.tx - p.x; sx = Math.min(Math.abs(j), 10 * dt); p.x += j < 0 ? -sx : sx; p.d += sx; if (Math.abs(j) < 0.2) { if (!open) continue; p.s = 'up'; p.u = 0; } }
      else if (p.s === 'up') { busy = 1; p.u += dt / 0.4; if (p.u >= 1) { S.seats[p.k] = { v: p.v, hat: p.hat, w: p.k % 3 === 0 }; continue; } }
      sx = p.i * STOP - S.d + SX + p.x; if (p.i < S.n && (sx < -30 || sx > W + 60)) continue; keep.push(p); }
    S.P = keep;
    if (S.w <= 0) { S.dr = Math.max(0, S.dr - dt / 0.6); return; }
    S.tau += dt; if (!on) { S.w -= dt; if (id === 'storm') S.dr = clamp(S.dr + (S.w > 1 ? dt : -dt) / 0.6, 0, 1); if (S.w <= 0) leave(S); return; }
    if (S.nx) { for (i = 0; i < S.P.length; i++) if (S.P[i].s === 'in') S.P[i].s = 'go'; }
    else if (S.dr >= 1) {
      if (S.al < 2 && S.tau > 1 + S.al * 0.9) { /* two get off */
        S.al++; if (open) { for (i = 8; i >= 0 && (!S.seats[i] || twin(S, S.seats[i].v)); i--); if (i >= 0) { p = S.seats[i]; S.seats[i] = null; S.P.push({ i: S.n, x: 3 + i * 5 - TW - 3, v: p.v, hat: p.hat, s: 'down', u: 0, d: 0 }); } }
        else { for (j = Math.floor(rR(0, 6)), i = 0; i < 6 && twin(S, (i + j) % 6); i++); if (i < 6) S.P.push({ i: S.n, x: -17, v: (i + j) % 6, s: 'go', u: 0, d: 0 }); } busy = 1; }
      else if (S.tau > 2.8 + S.bd * 0.9) { p = null; for (i = 0; i < S.P.length; i++) if (S.P[i].i === S.n && S.P[i].s === 'wait' && (!S.P[i].ex || id === 'rain') && (!p || S.P[i].x < p.x)) p = S.P[i];
        if (p && open) { for (j = 8; j >= 0; j--) { if (S.seats[j]) continue; for (i = 0; i < S.P.length && S.P[i].k !== j; i++); if (i === S.P.length) break; } if (j < 0) p = null; else { p.k = j; p.tx = 3 + j * 5 - TW - 3; } }
        else if (p) p.tx = -17;
        if (p) { p.s = 'in'; S.bd++; busy = 1; } }
      else busy = 1; }
    if (S.nx || S.tau > 0.8 && !busy) S.w -= dt;
    S.dr = clamp(S.dr + (S.w > 0.9 && !S.nx ? dt : -dt) / 0.6, 0, 1);
    if (S.w <= 0) leave(S);
  }
  function leave(S) { S.w = 0; S.n++; arrive(S, S.n); }
  W3.add({ id: 'citytram', name: 'City Tram', how: 'One old tram line, twelve picture-book pages, from the river bridge and the foggy avenue to the flooded high street and the viaduct under far lightning: open summer tram among fountains, autumn market in the haze, a glowing tram mirrored in the rain, a snow plough past the Christmas market, a windy parade of flags, and a lone headlamp climbing through the storm',
    ev: [
      /* both are drawn inside the scene, so that they rise from behind the tram and leave over the top edge */
      { id: 'balloons', mean: 700, dur: 20, ok: function (q) { return !q.night && !q.rain; }, draw: function () {} },
      { id: 'lanterns', mean: 900, dur: 34, night: true, ok: function (q) { return q.night && !q.rain; }, draw: function () {} }
    ],
    draw: function (c, o) {
      var k = jwk(c, o), id = PG[o.wx] ? o.wx : 'clear', S = own(c, 'jct', function () { var n = Math.floor(rR(2, 40)); var st = { d: n * STOP + rR(20, 200), n: n + 1, v: 7, w: 0, wy: o.wind >= 20, P: [], seats: [], dr: 0, tau: 0, al: 0, bd: 0, seg: null, sm: [], w1: {}, w2: {}, w3: {}, wm: {}, pr: {}, tc: 99, ht: 99, lat: {}, hour: 0, e1: 0, el: null, lm: 0, lq: 0, kd: n }, i; for (i = 0; i < 9; i++) st.seats.push(i === 2 || i === 5 || i === 7 ? null : { v: ([0, 1, 0, 2, 3, 0, 4, 0, 5][i] + n) % 6, hat: (i * 3 + n) % 5 === 0, w: i % 3 === 0 }); arrive(st, n + 1); return st; }), dt = k.dt, i, p, a, b, e, ds, tv, last, lit0;
      S.wy = o.wind >= 20 || S.wy && o.wind >= 16; if (o.page && PG[o.page]) id = o.page; else if (S.wy && (id === 'clear' || id === 'cloudy')) id = 'windy';
      a = EL[o.tod] === undefined ? 0.72 : EL[o.tod]; b = HR[o.tod] || 0; if (S.el === null) { S.el = S.e1 = a; S.hour = b; } if (b !== S.hour) { S.hour = b; S.ht = 0; } S.ht += dt; e = 1 - Math.exp(-dt * 0.4); S.e1 += (a - S.e1) * e; S.el += (S.e1 - S.el) * e; if (Math.abs(S.el - a) < 0.004 && Math.abs(S.e1 - a) < 0.004) S.el = S.e1 = a;
      /* the hour turns slowly here: light, shadows and lamps all follow this one clock */
      e = k.el = S.el; k.sky = skyAt(e); k.sunA = clamp((e + 0.12) / 0.15, 0, 1); k.dayF = clamp(e / 0.5, 0, 1); k.nightF = clamp(-e / 0.25, 0, 1); k.duskF = clamp(1 - Math.abs(e - 0.12) / 0.2, 0, 1);
      lit0 = k.lights ? clamp(1.15 - k.dayF, 0.45, 1) : 0;
      if (!S.seg) { /* just opened: everything settled */ S.seg = [{ pg: id, dv: 1, a: 99, k: 0 }]; S.id = id; S.tx = PG[id].tx; for (p in PG) S.w1[p] = S.w2[p] = S.wm[p] = S.w3[p] = S.pr[p] = p === id ? 1 : 0; S.lm = lit0; S.lq = k.lights || PG[id].L ? 1 : 0; S.sl = k.lights ? 1 : 0; }
      if (id !== S.id) { S.id = id; S.tc = 0; }
      last = S.seg[S.seg.length - 1]; i = S.sm.length;
      if (id !== last.pg) { /* the next place: as long as nobody has seen it, it may still become another one */
        if (S.w > 0) S.w = Math.min(S.w, 0.7);
        if (i && S.sm[i - 1] + HB > W) { if (S.seg[i - 1].pg === id && S.sm[i - 1] - HB >= W) { S.seg.pop(); S.sm.pop(); } else { last.pg = id; last.dv = 0; last.a = Math.min(last.a, 3); } }
        else { S.seg.push({ pg: id, dv: 0, a: 0, k: ++S.kd }); S.sm.push(Math.max(W + HB + 44, i ? S.sm[i - 1] + HB * 2 + 60 : 0)); }
      }
      /* clocks: sky at once and slowly, rain after three seconds, ground last */
      S.tc += dt; a = 1 - Math.exp(-dt * 0.42); b = 1 - Math.exp(-dt * 0.45); e = 0;
      for (p in PG) { i = p === id ? 1 : 0; S.w1[p] += (i - S.w1[p]) * a; S.w2[p] += (S.w1[p] - S.w2[p]) * a; S.wm[p] += (S.w2[p] - S.wm[p]) * b; S.w3[p] += (S.wm[p] - S.w3[p]) * b; e = Math.max(e, Math.abs(i - S.w3[p]), Math.abs(i - S.w2[p])); if (i && S.tc > 3) S.pr[p] = Math.min(1, S.pr[p] + dt / 9); else if (!i && S.tc > 1.5) S.pr[p] = Math.max(0, S.pr[p] - dt / 7); }
      if (e < 0.008) for (p in PG) S.w1[p] = S.w2[p] = S.wm[p] = S.w3[p] = p === id ? 1 : 0;
      S.lm += clamp(lit0 - S.lm, -dt * 0.09, dt * 0.3); S.sl += clamp((k.lights ? 1 : 0) - S.sl, -dt / 9, dt / 9); S.lq += clamp((k.lights || PG[id].L ? 1 : 0) - S.lq, -dt / 9, dt / 9);
      for (i = 0; i < S.seg.length; i++) { S.seg[i].a += dt; if (S.seg[i].a > 5) S.seg[i].dv = Math.min(1, S.seg[i].dv + dt / 14); }
      for (i = 0; i < S.sm.length && S.sm[i] < S.tx + TW / 2; i++); p = S.seg[i].pg; /* where the tram is */
      S.nx = S.sm.length;
      people(S, p, dt);
      ds = S.n * STOP + SX - (S.tx + TW + 3) - S.d;
      if (S.w > 0) S.v = 0;
      else { tv = S.nx ? 8.5 : S.ht < 16 && ds > 40 ? Math.max(7.5, PG[p].v) : ds < 0 ? PG[p].v : Math.min(PG[p].v, 0.5 + Math.sqrt(ds) * 1.3); S.v += clamp(tv - S.v, -4 * dt, (S.nx ? 5 : 1.6) * dt); e = clamp((PG[id].tx - S.tx) * 0.3, -3, 3); e = clamp(e, -0.6 * S.v, 0.6 * S.v) * dt; S.tx += e; S.d += S.v * dt - e; for (i = 0; i < S.sm.length; i++) S.sm[i] -= S.v * 2.4 * dt; if (!S.nx && ds <= 0.4 && ds > -1) { S.w = p === 'storm' || p === 'lightning' ? 6 : 1.8; S.tau = S.al = S.bd = 0; } else if (ds < -130) leave(S); }
      if (S.sm.length && S.sm[0] + HB < 0) { S.sm.shift(); S.seg.shift(); }
      draw(c, o, k, S);
    }
  });
})();

/* ================= 7 Dog Sled: running left through the taiga ================= */
(function () {
  /* dogs face left; two gallop phases plus gathered pose */
  var DOG = [
    ['..e...........tt.', '.hhh.........ttt.', 'hhhhh.......tt...', 'nwwhhbbbbbbbbt...', '..wrrbbbbbbbbb...', '...wrwbbbbbbbb...', '...wwwwwwwbbbb...', '..ll......bbbll..', '.ll..........lll.', 'll.............ll'],
    ['..e...........tt.', '.hhh.........ttt.', 'hhhhh.......tt...', 'nwwhhbbbbbbbbt...', '..wrrbbbbbbbbb...', '...wrwbbbbbbbb...', '...wwwwwwwbbbb...', '....lll...bbll...', '....l.l....l.ll..', '...ll..l..ll..l..'],
    ['..e..............', '.hhh.........ttt.', 'hhhhh......tttt..', 'nwwhhbbbbbbbbt...', '..wrrbbbbbbbbb...', '...wrwbbbbbbbb...', '...wwwwwwwbbbb...', '....lll..lbbl....', '.....lll.ll.l....', '.......lll..l....'],
    ['..e...........tt.', '.hhh.........ttt.', 'hhhhh.......tt...', 'nwwhhbbbbbbbbt...', '..wrrbbbbbbbbb...', '...wrwbbbbbbbb...', '...wwwwwwwbbbb...', '...lll....bbbl...', '..ll.l.....lll...', '..l..ll...ll.l...']];
  function gy(x) { return 53 + 5 * (n1(x / 90, 17) - 0.5); }
  function spr(x0, by, h, col, hi, sno, lean) { /* spruce: stacked skirts */
    var j, w, x, tl = Math.max(4, Math.round(h / 4.5)), top = by - h;
    for (j = 0; j < h; j++) { x = x0 + Math.round((lean || 0) * h / 26 * Math.pow(1 - j / h, 1.5)); w = Math.round((0.12 + (j / h) * 0.2) * h * (0.55 + 0.45 * ((j % tl) / tl))); hl(x - w, top + j, w * 2 + 1, col); hl(x - w, top + j, Math.max(1, w >> 1), hi); if (sno && j % tl < 2 && j > 0) hl(x - w, top + j, w + 1, sno); }
  }
  W3.add({ id: 'dogsled', name: 'Dog Sled', how: 'Four huskies pull a sled past layered spruces, kicking up powder; the aurora ripples on clear nights and wind drives spindrift across the trail',
    ev: [
      { id: 'moose', mean: 700, dur: 26, night: true, ok: function (q) { return !q.storm; } },
      { id: 'meteor', mean: 900, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { meteor(e, 20, 16, 60, '#d0fff0'); } }
    ],
    draw: function (c, o) {
      var k = jwk(c, o), t = k.t, S = own(c, 'jds', function () { return { d: rR(4000, 9000), pw: [], ac: 0, ra: null }; }), x, y, i, j, L = lit(k), e, q;
      S.d -= k.dt; var rd = Math.floor(S.d * 15), a1 = Math.floor(S.d * 1.2), a2 = Math.floor(S.d * 3), a3 = Math.floor(S.d * 7);
      var sk = sky3(k, 0, 44, ['#64b0ec', '#acd8f4', '#ffe8e4'], ['#645cb4', '#e080ac', '#ffc89c'], ['#101c4c', '#1c3468', '#2c5c84']);
      stars(k, 34, 56, 23); orb(k, 78, 15, 74, 28, 112, 17, 5, true);
      var au = clamp((0.02 - k.el) * 3.2, 0, 1) * veil(k);
      if (au > 0.05) for (i = 0; i < 2; i++) for (x = 0; x < W; x++) {
        var u = x / 27 + i * 9, by = (i ? 19 : 29) + 6 * Math.sin(x * 0.036 + t * 0.09 + i * 2) + 3 * Math.sin(x * 0.083 - t * 0.12), st = au * (0.25 + 0.75 * n1(u * 0.8 + t * 0.05, 31 + i)) * (0.65 + 0.35 * n1(x / 4 + t * 0.35, 33 + i)) * (i ? 0.55 : 0.95), hh = 15 + 9 * n1(u * 1.6 - t * 0.07, 35);
        for (y = 0; y < hh; y++) { q = y / hh; var am = st * (y < 2 ? 0.55 + y * 0.2 : 1 - q) * 0.75; addpx(x, by - y, q < 0.4 ? '#30f0a0' : q < 0.7 ? '#40b8c8' : '#9458e0', am); }
      }
      /* mountains */
      var wh = tc(k, '#ffffff', '#ffd4cc', '#94a8dc'), mt = tc(k, '#9cbce0', '#a47cb4', '#34508c'), md = tc(k, '#80a4d0', '#8c68a8', '#2c447c');
      for (x = 0; x < W; x++) { var ux = x + a1, p = Math.floor(ux / 34), b1 = 0, sd = 0; for (j = -1; j <= 1; j++) { var cx = (p + j + 0.3 + hsh(p + j) * 0.4) * 34, hg = 13 + 11 * hsh((p + j) * 3.3), v = hg - Math.abs(ux - cx) * 0.75; if (v > b1) { b1 = v; sd = ux > cx ? 1 : 0; q = hg; } } y = Math.round(42 - b1); vl(x, y, 44 - y, sd ? mt : md); i = Math.round(b1 - q * 0.55 + ((ux * 5) % 4)); if (i > 0) vl(x, y, i, sd ? wh : mix(wh, mt, 0.35)); }
      ceiling(k, 30, S.d * -4 + k.dr * 0.9);
      /* snowfields and spruce layers */
      var s1 = tc(k, '#e0ecf8', '#d8a4c4', '#5474b0'), s2 = tc(k, '#ecf4fc', '#ecb4c0', '#6484bc'), s3 = tc(k, '#f8fcff', '#ffd0c4', '#7c9ccc');
      ridge(function (u2) { return 41 - 3 * n1(u2 / 40, 41); }, a2, 60, s1);
      slots(a2, 9, 51, 8, function (n, sx, h) { if (n1(n / 5, 3) < 0.35) return; spr(sx, 43 - Math.round(2 * h), 8 + Math.round(h * 6), tc(k, '#78b0b4', '#8868a0', '#2c5078'), tc(k, '#90c4c0', '#a07cac', '#386088'), null); });
      mist(k, 32, 48, sk[2], 0.9);
      if ((e = evOf(c, 'moose'))) { var mx = Math.round(-14 + e.p * 118), mc = tc(k, '#8c6478', '#6c4470', '#243c64'); rect(mx, 35, 11, 5, mc); rect(mx + 1, 34, 5, 1, mc); vl(mx + 1, 40, 6, mc); vl(mx + 3, 40, 5, mc); vl(mx + 8, 40, 6, mc); vl(mx + 10, 40, 5, mc); rect(mx - 3, 33, 4, 3, mc); rect(mx - 5, 34, 3, 3, mc); hl(mx - 5, 30, 4, tc(k, '#f0d8b0', '#e0a898', '#8898c0')); hl(mx - 1, 30, 4, tc(k, '#f0d8b0', '#e0a898', '#8898c0')); px(mx - 5, 29, '#f0d8c0'); px(mx - 3, 29, '#f0d8c0'); px(mx, 29, '#f0d8c0'); px(mx + 2, 29, '#f0d8c0'); px(mx - 1, 31, mc); px(mx - 1, 32, mc); }
      ridge(function (u3) { return 45 - 3 * n1(u3 / 50, 43); }, a3, 62, s2);
      slots(a3, 21, 57, 14, function (n, sx, h) { if (n1(n / 4, 8) < 0.3) return; spr(sx, 48 - Math.round(3 * h), 17 + Math.round(h * 13), tc(k, '#3c8c8c', '#5c4888', '#1c3c68'), tc(k, '#58a89c', '#7c5c98', '#2c5078'), k.sa > 0.2 || h > 0.5 ? s3 : null, k.T * (6 + 2.5 * k.gust)); });
      /* trail */
      var tk = tc(k, '#c0d8f0', '#d898b8', '#5474b4'), t2 = tc(k, '#d8e8f8', '#e8b0bc', '#6888c0');
      for (x = 0; x < W; x++) { y = Math.round(gy(x + rd)); vl(x, y - 3, H - y + 3, s3); vl(x, y + 1, 2, tk); if (((x + rd) >> 1) % 5 < 2) px(x, y + 1, t2); q = n1((x + rd) / 23, 45); if (q > 0.5) vl(x, Math.round(y + 8 - q * 3), 2, t2); }
      slots(Math.floor(S.d * 24), 150, 63, 24, function (n, sx, h) { for (var u = -18; u <= 18; u++) vl(sx + u, 64 - Math.round((3 + h * 3) * (1 - u * u / 340)), 8, u < -4 ? s3 : t2); });
      if (k.R > 0.04) { for (x = 0; x < W; x++) { y = Math.round(gy(x + rd)); vl(x, y + 1, 2, mix(k.ovA, k.ovB, 0.6), 0.55 * k.R); } slots(rd, 43, 67, 16, function (n, sx, h) { var w = 11 + Math.round(h * 10), b = 57 + Math.round(h * 3); hl(sx + 2, b, w - 4, mix(k.ovB, '#7898c0', 0.35), 0.8 * k.R); hl(sx, b + 1, w, mix(k.ovB, '#88a8cc', 0.3), 0.8 * k.R); hl(sx + 2, b + 2, w - 5, mix(k.ovB, '#ffffff', 0.3), 0.8 * k.R); }); }
      /* gang line, dogs */
      var SX = 86, col = [['#5c6888', '#e8e4ec'], ['#cc7448', '#f8dcc0'], ['#64587c', '#dcd8ec'], ['#8c7c90', '#f4ecec']], DX = [7, 26, 45, 64], ln = ob(k, '#a87088', 1);
      function g(xx) { return gy(xx + rd) + 1; }
      for (i = 0; i < 3; i++) line(DX[i] + 13, g(DX[i] + 13) - 5, DX[i + 1] + 4, g(DX[i + 1] + 4) - 5, ln); line(DX[3] + 13, g(DX[3] + 13) - 5, SX, g(SX) - 3, ln);
      for (i = 0; i < 4; i++) { var ph = Math.floor((S.d * 1.9 + hsh(i) * 0.9) * 4), f = ((ph % 4) + 4) % 4, up = f === 2 ? 1 : 0, dy = Math.round(g(DX[i] + 6)); hl(DX[i] + 1, dy, 15, tk); hl(DX[i] + 3, dy + 1, 11, tk); sprite(DOG[f], { b: ob(k, col[i][0], 1), h: ob(k, col[i][0], 1), t: ob(k, mix(col[i][0], '#ffffff', 0.25), 1), w: ob(k, col[i][1], 1), e: ob(k, '#5c5878', 1), l: ob(k, scl(col[i][0], 0.8), 1), n: ob(k, '#383050', 1), r: ob(k, ['#e84c58', '#30a8b0', '#f0b030', '#e84c58'][i], 1) }, DX[i], dy - 10 - up); }
      /* sled, load and musher */
      var gs = g(SX + 10), sl = Math.round((g(SX + 20) - g(SX)) / 2), wd = ob(k, '#c47858', 1), b0 = Math.round(gs), pk = ob(k, '#f08838', 1), p2 = scl(pk, 0.82), hd = Math.round(Math.sin(t * 1.7) * 0.6);
      hl(SX - 3, b0, 27, wd); px(SX - 4, b0 - 1, wd); px(SX - 5, b0 - 2, wd); px(SX - 4, b0 - 3, wd); hl(SX - 2, b0 - 3, 18, wd); vl(SX + 2, b0 - 3, 3, wd); vl(SX + 12, b0 - 3, 3, wd); line(SX + 15, b0 - 3, SX + 18, b0 - 11, wd);
      rect(SX, b0 - 8, 8, 5, ob(k, '#38a0a8', 1)); hl(SX, b0 - 8, 8, ob(k, '#68c4c0', 1)); vl(SX + 4, b0 - 8, 5, ob(k, '#f8e0a0', 1)); rect(SX + 8, b0 - 7, 6, 4, ob(k, '#d85070', 1)); hl(SX + 8, b0 - 7, 6, ob(k, '#f07c8c', 1));
      rect(SX + 20, b0 - 5, 2, 5, ob(k, '#4c5080', 1)); rect(SX + 23, b0 - 4, 2, 4, ob(k, '#4c5080', 1)); rect(SX + 19, b0 - 13 + hd, 7, 8 - hd, pk); vl(SX + 25, b0 - 13 + hd, 8 - hd, p2); hl(SX + 19, b0 - 6, 7, ob(k, '#fff0dc', 1)); rect(SX + 17, b0 - 11, 4, 2, p2);
      rect(SX + 19, b0 - 18 + hd, 6, 5, ob(k, '#fff0dc', 1)); rect(SX + 21, b0 - 18 + hd, 4, 4, pk); rect(SX + 19, b0 - 16 + hd, 2, 2, ob(k, '#f0b090', 1));
      if (L) { for (i = 0; i < 34; i++) { q = Math.round(i * 0.17); vl(SX + 17 - i, b0 - 16 - q + (i * 0.25 | 0), q * 2 + 1, '#ffeec0', 0.26 * L * (1 - i / 34)); } rect(SX + 18, b0 - 17 + hd, 2, 2, '#fffbe0'); }
      if (k.T > 0.05) for (i = 0; i < 10; i++) rect(SX + 25 + i, b0 - 14 + Math.round(Math.sin(t * 5 - i * 0.7) * 1.3 * Math.min(1, i / 4)), 1, 2, ob(k, '#38b0b8', 1), k.T);
      /* powder */
      S.ac += k.dt * (14 + k.wf * 14); while (S.ac > 1) { S.ac -= 1; i = rI(0, 6); x = i < 3 ? SX + 22 + rR(0, 3) : DX[i - 3] + 9; S.pw.push({ x: x, y: g(x), vx: rR(8, 17), vy: i < 3 ? rR(-7, -3) : rR(-4, -2), a: 0, r: i < 3 ? 2 : 1 }); }
      for (i = S.pw.length - 1; i >= 0; i--) { q = S.pw[i]; q.a += k.dt; q.x += q.vx * k.dt; q.y += q.vy * k.dt; q.vy += 5 * k.dt; if (q.a > 1.5) { S.pw.splice(i, 1); continue; } rect(q.x, q.y, q.r, q.r, s3, 0.8 * (1 - q.a / 1.5)); if (q.y < 45) rect(q.x, q.y, 1, 1, wh, 0.4); }
      S.sd = (S.sd || 0) + k.dt * (14 + k.T * 34); for (i = 0; i < 16; i++) { x = Math.round((hsh(i * 3) * 168 + S.sd * (1 + i % 3 * 0.2)) % 168) - 30; y = 42 + (i * 7) % 21; hl(x, y, 14 + i % 4 * 5, s3, clamp((k.wf - 0.2) * 0.4, 0, 0.3) + k.T * 0.4); }
      fall(k, S, 62, 6, 46);
    }
  });
})();

/* ================= 8 Night Flight: airliner window over the wing ================= */
(function () {
  var MASK = null, HY = 23;
  function mk() { MASK = new Uint8Array(W * H); for (var y = 0; y < H; y++) for (var x = 0; x < W; x++) { var d = Math.pow(Math.pow(Math.abs(x - 63.5) / 47, 3.2) + Math.pow(Math.abs(y - 31.5) / 30, 3.2), 1 / 3.2); MASK[y * W + x] = d <= 0.94 ? 0 : d <= 0.985 ? 1 : d <= 1.09 ? 2 : d <= 1.14 ? 3 : 4; } }
  function city(i) { /* street grids, ring road and suburbs as lights: [x, z, kind, phase] */
    var r = rng(i * 7919 + 13), P = [], a = r() * 0.5 - 0.25, ca = Math.cos(a), sa = Math.sin(a), zc = 1.9 + r() * 0.9, R = 16 + r() * 9, g, h, n;
    for (g = -4; g <= 4; g++) for (h = -18; h <= 18; h++) for (n = 0; n < 2; n++) {
      var u = n ? h * 1.4 : g * 6, v = n ? g * 6 : h * 1.4, d = Math.sqrt(u * u + v * v) / R; if (d > 1 || r() < d * d * 0.6) continue;
      P.push([u * ca - v * sa, zc + (u * sa + v * ca) * 0.07, r() < 0.12 ? 2 : r() < 0.35 ? 1 : 0, r()]);
    }
    return P;
  }
  W3.add({ id: 'nightflight', name: 'Night Flight', how: 'Beyond the wing, cloud tops drift by and after dark glowing city grids slip past far below; storms flicker inside the clouds and rain streaks the pane',
    ev: [
      { id: 'jet', mean: 700, dur: 24, night: true, ok: function (q) { return !q.storm; } },
      { id: 'meteor', mean: 900, dur: 4, night: true, ok: function (q) { return q.night && q.clear; }, draw: function (e) { meteor(e, 34, 11, 42, '#c8d4ff'); } }
    ],
    draw: function (c, o) {
      if (!MASK) mk();
      var k = jwk(c, o), t = k.t, S = own(c, 'jnf', function () { return { d: rR(0, 4000), c: {} }; }), x, y, i, j, L = lit(k), e, q, nt = clamp((0.05 - k.el) / 0.3, 0, 1);
      S.d += k.dt * 13;
      var sk = sky3(k, 0, HY, ['#2c84d8', '#6cbcf0', '#d8f0fc'], ['#483c98', '#c0589c', '#ffb06c'], ['#0c1440', '#182460', '#3c4890']);
      stars(k, HY - 2, 60, 29); orb(k, 76, 13, 66, 21, 78, 14, 4);
      ceiling(k, 13, S.d * 0.25);
      if (k.C > 0.97) rect(14, HY, 100, 40, k.ovB);
      /* land or sea far below */
      var g0 = tc(k, '#a4d0d8', '#d88090', '#38447c'), g1 = tc(k, '#5cac94', '#704c88', '#18244c'), g2 = tc(k, '#8cc880', '#8c5890', '#1c2c58'), g3 = tc(k, '#e8d088', '#a8688c', '#203060'), w1 = tc(k, '#4898c8', '#6858a4', '#101c50');
      for (y = HY; y < 62; y++) {
        var z = 36 / (y - HY + 1.5), f = clamp((y - HY) / 20, 0, 1);
        if (y > HY + 9 && (y - HY) % 2) continue; if (k.C > 0.97) break; if (y < HY + 4) { hl(16, y, 96, mix(sk[2], g0, (y - HY + 1) / 5)); continue; }
        var cA = mix(g0, w1, f), cB = [mix(g0, g1, f), mix(g0, g2, f), mix(g0, g3, f)], sx = S.d, last = null, cc = cA;
        for (x = 14; x < 114; x += 2) { var X = (x - 64) * z + sx, cw = n1(X / 70 + z * 0.4, 51) * 0.7 + n1(X / 26 + z, 52) * 0.3; if (cw < 0.4) cc = cA; else { var cell = Math.floor(X / 16 + z * 3) + Math.floor(z * 3.2) * 17; if (cell !== last) { last = cell; q = hsh(cell * 1.7); } cc = cB[q < 0.45 ? 0 : q < 0.8 ? 1 : 2]; } rect(x, y, 2, y > HY + 8 ? 2 : 1, cc); }
      }
      /* city lights */
      if (nt > 0.02 || L) {
        var dim = Math.max(nt, k.dayF < 0.9 && k.lights ? L * 0.5 : 0) * (1 - k.C * 0.75), LC = ['#ffb450', '#ffe4a8', '#80e8ec'], i0 = Math.floor(S.d / 105);
        for (i = i0 - 2; i <= i0 + 3; i++) {
          var P = S.c[i] || (S.c[i] = city(i)), c0 = (i + 0.5) * 105 - S.d, zc = P.length ? P[0][1] : 2;
          glow(64 + c0 / 2.3, HY + 36 / 2.3, 15, '#c05c20', 0.3 * dim);
          for (j = 0; j < P.length; j++) { var p = P[j], xx = 64 + (p[0] * 2 + c0) / p[1], yy = HY + 36 / p[1]; if (xx < 14 || xx > 113 || yy > 61) continue; px(xx, yy, LC[p[2]], dim * (0.6 + 0.4 * p[3])); }
          for (j = 0; j < 22; j++) { var rx = c0 + j * 5 - 55, rz = 2.6 + 0.9 * Math.sin((i * 105 + j * 5) / 40); px(64 + rx / rz, HY + 36 / rz, '#ff9850', dim * 0.65); }
        }
        for (i in S.c) if (+i < i0 - 3) delete S.c[i];
      }
      if ((e = evOf(c, 'jet'))) { var jx = Math.round(24 + e.p * 70), jy = 19 - Math.round(e.p * 4), jc = tc(k, '#ffffff', '#ffe0d0', '#c0c8f0'), a = env(e.p, 0.1, 0.9); for (i = 0; i < 34; i++) px(jx - 4 - i, jy + (i * 4 / 70 | 0), jc, a * 0.6 * (1 - i / 34)); hl(jx - 4, jy, 8, jc, a); px(jx - 4, jy - 1, jc, a); px(jx - 1, jy + 1, jc, a); px(jx - 2, jy - 1, jc, a); if (L) px(jx + 3, jy, Math.sin(t * 5) > 0 ? '#ff7060' : '#ffffff', a); }
      /* cloud tops: thick by day, thin by night unless the weather closes in */
      var sink = 0, ct = tc(k, '#ffffff', '#ffd8b4', '#8090d0'), cb = tc(k, '#dcecfa', '#f0949c', '#4c5ca4'), cs = tc(k, '#b8d4f0', '#a868a0', '#343f80');
      function cb2(off, base, amp, sp, seed, thick) { /* separate floating heaps so the ground shows between */
        slots(off, sp, seed, 30, function (n, sx2, h) { if (h < 0.22 + nt * 0.35) return; var w = amp * (2.2 + h * 1.6), u, hh, b = base + Math.round(h * 3); for (u = -w; u <= w; u++) { q = u / w; hh = amp * Math.sqrt(1 - q * q) * (0.55 + 0.65 * n1((u + n * 91) / (amp * 0.8), seed)); x = sx2 + Math.round(u); if (x < 14 || x > 113) continue; y = Math.round(b - hh); vl(x, y, Math.max(1, Math.round(hh * 0.45)), ct); vl(x, y + Math.round(hh * 0.45), Math.max(1, Math.round(hh * 0.4)), cb); hl(x, b - Math.round(hh * 0.15), 1, cs); if (Math.abs(q) < 0.8) hl(x, b + 1, 1, cs); } });
      }
      cb2(Math.floor(S.d * 0.14), 28, 3, 17, 3, 1); cb2(Math.floor(S.d * 0.32), 36, 6, 40, 5, 1); if (nt < 0.9) cb2(Math.floor(S.d * 0.7), 52 + Math.round(nt * 12), 11, 76, 7, 1);
      if (k.C > 0.02) { /* solid cloud deck closing in around the wing; thunderheads in a storm */
        var rz = Math.round((1 - k.C) * 30), da = [mix(k.ovB, '#ffffff', 0.4 - k.T * 0.35), mix(k.ovA, k.ovB, 0.72 - k.T * 0.3), mix(k.ovA, k.ovB, 0.42 - k.T * 0.3)];
        if (k.T > 0.03) slots(Math.floor(S.d * 0.16), 58, 15, 40, function (n, sx, h) { tower(k, sx, 9 + Math.round(h * 7), 11 + h * 4, k.T, n); });
        bank(Math.floor(S.d * 0.2), HY + 9 + rz, 5, 9, 41, da[0], da[1], da[2], 62);
        bank(Math.floor(S.d * 0.42), HY + 19 + rz, 8, 15, 43, mix(da[0], '#ffffff', 0.15 - k.T * 0.1), mix(da[1], da[0], 0.35), da[2], 62);
        bank(Math.floor(S.d * 0.9), HY + 35 + rz, 12, 25, 45, mix(da[0], '#ffffff', 0.3 - k.T * 0.2), mix(da[0], da[1], k.T * 0.7), da[1], 62);
      }
      mist(k, HY - 5, HY + 12, tc(k, '#ffffff', '#ffc8a0', '#5c68b0'), 0.9);
      /* wing: root at lower right, tip toward the middle, coral winglet */
      var wt = tc(k, '#f0f4f8', '#f0c0b8', '#8890bc', 1), wm = tc(k, '#c8d4e0', '#c090a8', '#6470a4', 1), wd = tc(k, '#9cacc4', '#906c94', '#485488', 1), bend = Math.round(Math.sin(t * 0.55) * (0.5 + k.wf * 0.8) + k.T * 1.8 * Math.sin(t * 1.3));
      for (x = 45; x < 114; x++) { q = (x - 45) / 69; var fl = Math.round(bend * (1 - q)), yt = Math.round(31 + 13 * q) + fl, yb = Math.round(33.5 + 34 * Math.pow(q, 1.12)) + fl; vl(x, yt, yb - yt, wm); vl(x, yt, 1 + Math.round(q * 2.4), wt); vl(x, yb - 1 - Math.round(q * 6), 1 + Math.round(q * 6), wd); if (q > 0.12 && (x - 45) % 17 === 0) vl(x, yb - 1 - Math.round(q * 6), 2 + Math.round(q * 8), scl(wd, 0.86)); }
      for (i = 0; i < 15; i++) { var ww = Math.round(7 - i * 0.28); hl(45 - Math.round(i * 0.42) - (i > 12 ? 1 : 0), 33 - i + bend, ww, i > 4 ? tc(k, '#f07868', '#d85878', '#a05890', 1) : wt); px(45 - Math.round(i * 0.42) + ww - 1, 33 - i + bend, wd); }
      var pl = Math.pow(Math.max(0, Math.sin(t * 2.2)), 4); if (L) { px(40, 18 + bend, '#ff6050'); px(41, 18 + bend, '#ff6050'); glow(40, 18 + bend, 5, '#ff4038', L * (0.2 + 0.4 * pl)); }
      setClip(14, 0, 100, H);
      if (k.C > 0.05) slots(Math.floor(S.d * 1.7), 88, 47, 30, function (n, sx, h) { var y0 = 27 + Math.round(h * 27), w = 20 + Math.round(h * 16), cw8 = mix(k.ovB, '#ffffff', 0.35), a = 0.5 * k.C; hl(sx + 6, y0 - 1, w - 13, cw8, a); hl(sx, y0, w, cw8, a); hl(sx + 5, y0 + 1, w - 2, cw8, a); });
      var oR = k.R, oT = k.T; k.R *= 0.4; k.T *= 0.3; fall(k, S, 62, -26); k.R = oR; k.T = oT; noClip();
      glass(k, S, 18, 5, 110, 60, -1, 3.2);
      /* cabin panel */
      var pa = scl(tc(k, '#d8dce8', '#c8a0b4', '#6c6c9c', 1), 1 - k.C * 0.12 - k.R * 0.08 - k.T * 0.1), warm = L * (k.dayF > 0.6 ? 0.12 : 0.3), pc = [null, scl(pa, 0.68), mix(pa, '#ffffff', 0.35), scl(pa, 0.86), pa], sh = mix(pa, '#fff4e0', 0.4);
      for (y = 0; y < H; y++) for (x = 0; x < W; x++) { var m = MASK[y * W + x]; if (m) px(x, y, warm && m > 1 ? mix(pc[m], '#ffbc78', warm * (1 - y / 90)) : pc[m]); else if (y < 7) px(x, y, y === 6 ? scl(sh, 0.76) : sh); }
      hl(58, 5, 12, scl(sh, 0.8)); vl(8, 0, H, pc[3], 0.6); vl(119, 0, H, pc[3], 0.6);
    }
  });
})();

/* ================= 9 Monorail: straight ahead through a future city ================= */
(function () {
  var HY = 31, K = 33, VX = 70;
  W3.add({ id: 'monorail', name: 'Monorail', how: 'The view from the nose of a train gliding along a curving beam between glass towers; windows and beam lights glow after dark, haze and rain soften the far city',
    ev: [ { id: 'oncoming', mean: 420, dur: 9, night: true }, { id: 'drones', mean: 900, dur: 26, night: true, ok: function (q) { return !q.storm && !q.rain; }, draw: function (e, q, c) { var i, a = env(e.p, 0.15, 0.85), s = smooth01(e.p, 0.1, 0.5) * (1 - smooth01(e.p, 0.75, 1)); for (i = 0; i < 14; i++) { var an = i / 14 * TAU + c.t * 0.12, x = Math.round(52 + Math.cos(an) * (5 + 9 * s)), y = Math.round(24 + Math.sin(an) * (2 + 4 * s)); er(x, y, 2, 1, q.night ? ['#80f0ff', '#ff90d8', '#ffe890'][i % 3] : '#ffffff', a); } } } ],
    draw: function (c, o) {
      var k = jwk(c, o), t = k.t, S = own(c, 'jmr', function () { return { d: rR(0, 3000), b: rR(0, 90) }; }), x, y, i, j, L = lit(k), sn = k.sa, e, q, z;
      S.d += k.dt * 0.45; S.b += k.dt;
      var cv = 2.5 * Math.sin(S.b * 0.05) + 1.1 * Math.sin(S.b * 0.021 + 1);
      function cx(z) { return VX + cv * (z - 1) * (z < 12 ? 1 : 1); }
      var sk = sky3(k, 0, HY + 3, ['#58c0f0', '#a8e4f4', '#f4fcf0'], ['#6050b8', '#f07ca4', '#ffd090'], ['#181c5c', '#3c3490', '#8454a8']), fog = sk[2];
      stars(k, 22, 24, 37); orb(k, 80, 12, 74, 25, 78, 13, 5);
      var wh = tc(k, '#f8fcff', '#f8c8d0', '#98a0dc');
      ceiling(k, 19, S.d * 3 + k.dr * 0.5);
      /* far skyline turns with the curve */
      var fa = Math.round(S.b * 0.2 + 400 - cv * 7), fc = mix(tc(k, '#90c8dc', '#b068a8', '#4c489c'), fog, 0.35);
      for (i = Math.floor(fa / 7); i <= (fa + W) / 7; i++) { j = 5 + Math.round(15 * Math.pow(hsh(i * 1.9), 2)); x = i * 7 - fa; rect(x, HY + 2 - j, 6, j, fc); if (hsh(i * 3) > 0.7) vl(x + 3, HY - 3 - j, 5, fc); if (L) for (y = 0; y < j - 2; y += 3) if (hsh(i * 5 + y) > 0.5) hl(x + 1 + (y & 1) * 2, HY + 4 - j + y, 2, '#ffd498', 0.7); }
      /* parkland and streets far below */
      var gA = [tc(k, '#8cdcb0', '#b46c98', '#2c3c7c'), tc(k, '#74ccac', '#985c94', '#283474')], av = tc(k, '#d4f0ec', '#f4a8a4', '#4c4c9c');
      gA = gA.map(function (q2) { return mix(q2, wh, sn * 0.6); });
      for (y = HY + 2; y < H; y++) { var z0 = 96 / (y - HY), ff0 = clamp((y - HY) / 16, 0.15, 1), cc = VX + cv * (z0 / 3); hl(0, y, W, mix(fog, gA[Math.floor((z0 + S.d * 1) * 0.55) & 1], ff0)); var aw = 22 * (y - HY) / 33; hl(cc - 44 * (y - HY) / 33 - aw / 2, y, aw, mix(fog, av, ff0)); if (L && Math.floor((z0 + S.d) * 1.6) & 1) px(cc - 44 * (y - HY) / 33, y, '#ffcc78', 0.8 * L); }
      /* towers, far to near */
      var i0 = Math.floor(S.d / 0.95), GL = [[tc(k, '#6cc8dc', '#a070c0', '#3c3c90'), tc(k, '#a4ecf0', '#ffa8b0', '#6058b4')], [tc(k, '#88b4f0', '#8868c4', '#343c8c'), tc(k, '#c0dcff', '#f094b8', '#585cb8')], [tc(k, '#f4b0b4', '#d06090', '#603c88'), tc(k, '#ffd8cc', '#ffb494', '#8c54a4')], [tc(k, '#7cd8c0', '#d07ca8', '#3c5c9c'), tc(k, '#c4f4e0', '#ffc4b0', '#6084c0')]], drawE = false;
      e = evOf(c, 'oncoming'); var ez = e ? 13 * Math.pow(1 - e.p, 1.5) + 1 : 0;
      function rail(zf, zn) { }
      for (i = i0 + 14; i >= i0 - 2; i--) {
        var z = i * 0.95 - S.d + 1.25, zb = z + 0.9; if (zb < 0.7) continue; z = Math.max(0.3, z); /* keep each tower until it has left the frame */
        var h = hsh(i * 2.7), sd = i & 1 ? 1 : -1, ff = clamp((z - 1.6) / 13, 0, 0.82) * (1 + k.haze * 0.2), b = cx(z), xi = (62 + h * 34) / z, wd = (24 + 18 * hsh(i * 4.1)) / z, ht = (26 + 74 * Math.pow(hsh(i * 6.3), 1.3)) / z, kd = Math.floor(hsh(i * 9.1) * 4), G = GL[kd], fr = mix(G[0], fog, Math.min(0.9, ff)), si = mix(G[1], fog, Math.min(0.9, ff)), bb = cx(zb), xi2 = (62 + h * 34) / zb;
        var xa = Math.round(b + sd * xi), xo = Math.round(b + sd * (xi + wd)), xs = Math.round(bb + sd * xi2), top = Math.round(HY - ht), tp = Math.floor(hsh(i * 7.7) * 4), yb2 = Math.min(H, Math.round(HY + 95 / z)), lf = Math.min(xa, xo), rw = Math.abs(xo - xa), fl = 6 / z, pane = mix(mix(fr, tc(k, '#3c94c0', '#7c50a8', '#2c3478'), 0.34), fog, Math.min(0.9, ff)), sPane = mix(si, fr, 0.62), wOn = mix('#ffdc94', fog, ff * 0.6), gnT = mix(tc(k, '#4cb878', '#6c7c80', '#2c6474'), fog, Math.min(0.9, ff));
        /* side face catching the light */
        var s0 = Math.min(xa, xs), s1 = Math.max(xa, xs); for (x = Math.max(0, s0); x < Math.min(W, s1); x++) { var q = Math.abs(x - xa) / Math.max(1, s1 - s0), yt = Math.round(lerp(HY - ht, HY - ht * z / zb, q)); vl(x, yt, Math.round(lerp(yb2, HY + 95 / zb, q)) - yt, si); if (s1 - s0 > 5) { /* receding rows of panes, a planted terrace every fifth floor */
            var hs = (ht + 95 / z) * lerp(1, z / zb, q), fs2 = hs / Math.max(4, Math.round((ht * z + 95) / 9)), qp = (q * 4) % 1, yq, nf = 0; if (hs > 0) for (yq = HY - ht * lerp(1, z / zb, q) + fs2 * 0.5; yq < H; yq += fs2) { nf++; if (nf % 5 === 3 && kd !== 2) rect(x, yq, 1, fs2 * 0.45, gnT); else if (qp > 0.22) { var on2 = L && hsh(i * 23 + nf * 7 + Math.floor(q * 4)) > 0.62; rect(x, yq, 1, fs2 * 0.5, on2 ? wOn : sPane, on2 ? 0.62 : 1); } }
          } }
        if (tp === 0) for (j = 0; j < rw / 2 && j < 16; j++) hl(lf + j, top - Math.round(Math.sqrt(1 - Math.pow(1 - j / (rw / 2), 2)) * rw * 0.35), rw - 2 * j, rw > 2 ? fr : fr), vl(lf + j, top - Math.round(Math.sqrt(1 - Math.pow(1 - j / (rw / 2), 2)) * rw * 0.35), Math.round(rw * 0.35) + 1, fr), vl(lf + rw - 1 - j, top - Math.round(Math.sqrt(1 - Math.pow(1 - j / (rw / 2), 2)) * rw * 0.35), Math.round(rw * 0.35) + 1, fr);
        else if (tp === 1) for (j = 0; j < rw; j++) { y = Math.round((sd > 0 ? j : rw - j) * 0.45); vl(lf + j, top - y, y, fr); }
        else if (tp === 2) { rect(lf + rw * 0.2, top - 5 / z, rw * 0.6, 5 / z, si); vl(lf + (rw >> 1), top - 20 / z, 16 / z, si); }
        rect(lf, top, rw, yb2 - top, fr);
        if (sn > 0.3) hl(lf, top, rw, wh);
        /* floors */
        var wl = L ? mix('#ffdc94', fog, ff * 0.6) : mix(G[1], fog, Math.min(0.9, ff)), n = 0; if (kd === 2 && L) wl = mix('#ffb8d8', fog, ff * 0.6);
        if (fl > 1.1) for (y = top + fl; y < yb2; y += fl) { n++; if (L) { var a0 = hsh(i * 13 + n), a1 = 0.3 + 0.6 * hsh(i * 17 + n); if (a0 > 0.25) rect(lf + 1 + rw * a0 * 0.4, y, Math.max(1, rw * a1 * 0.6), Math.max(1, Math.round(fl * 0.4)), wl, 0.85 * L); } else if (n % 5 === 3 && kd !== 2) { rect(lf, y, rw, Math.max(1, Math.round(fl * 0.5)), gnT); } else if (rw > 9) { var nc = Math.max(3, Math.round(wd * z / 7)), cw7 = rw / nc; for (j = 0; j < nc; j++) rect(lf + Math.round((j + 0.2) * cw7), y, Math.max(1, Math.round(cw7 * 0.62)), Math.max(1, Math.round(fl * 0.5)), pane, 0.85); } else rect(lf + 1, y, rw - 2, Math.max(1, Math.round(fl * 0.4)), wl, 0.6); }
        if (tp === 3 && rw > 4) { rect(lf + rw * 0.1, top - 3 / z, rw * 0.8, 3 / z, gnT); disc(Math.round(lf + rw * 0.35), Math.round(top - 4 / z), Math.min(9, Math.round(4 / z)), gnT); disc(Math.round(lf + rw * 0.7), Math.round(top - 3 / z), Math.min(7, Math.round(3 / z)), gnT); }
        if (i % 10 === 4 && z > 0.5) { /* glass sky bridge over the line */ var bh = 17 / z, bt = 6 / z, bx0 = b - 70 / z, bw = 140 / z, bc7 = mix(tc(k, '#ffffff', '#ffdcd0', '#8c94d0'), fog, ff); rect(bx0, HY - bh - bt, bw, bt, L ? wOn : pane); rect(bx0, HY - bh - bt, bw, Math.max(1, 1.4 / z), bc7); rect(bx0, HY - bh - 1.2 / z, bw, Math.max(1, 1.6 / z), bc7); for (j = 0; j <= 14; j++) rect(bx0 + j * bw / 14, HY - bh - bt, Math.max(1, 0.9 / z), bt, bc7); }
      }
      mist(k, HY - 8, HY + 14, fog, 1);
      if (k.C > 0.02) for (y = 0; y < 13; y++) hl(0, y, W, mix(k.ovA, k.ovB, y / 26), k.C * (0.85 + k.T * 0.1) * (1 - y / 13));
      /* beams: far to near, with pylons */
      function beam(X0, w, wpy) {
        var ip = Math.floor(S.d / 2.2), z, y3, n2;
        for (n2 = ip + 6; n2 >= ip; n2--) { z = n2 * 2.2 - S.d + 0.9; if (z < 0.95 || z > 13) continue; y3 = Math.round(HY + K / z); var pw = Math.max(1, Math.round(5 / z)), px0 = cx(z) + X0 / z; rect(px0 - pw / 2, y3 + 2, pw, Math.min(H, HY + 96 / z) - y3 - 2, mix(tc(k, '#b8c8d8', '#a070a4', '#484c94'), fog, clamp(z / 14, 0, 0.8))); }
        var pc3 = null;
        for (y = HY + 3; y < H; y++) {
          z = K / (y - HY + 0.3); var cc2 = cx(z) + X0 / z, hw = Math.max(1, w / z), f2 = clamp((z - 1) / 14, 0, 0.7), top2 = mix(tc(k, '#d4e0ec', '#f4bcc0', '#6c78bc'), fog, f2), ed = L ? mix('#60f0f0', fog, f2 * 0.5) : mix(tc(k, '#1c94b0', '#a44c98', '#5060b0'), fog, f2), xl = Math.round(cc2 - hw), xr = Math.round(cc2 + hw), ew = Math.max(1, Math.round(hw * 0.17)), a = xl, b = xr;
          if (pc3 !== null && hw < 4) { if (pc3 < xl) a = Math.min(xl, Math.round(pc3)); else b = Math.max(xr, Math.round(pc3)); } pc3 = cc2;
          hl(a, y, b - a + 1, top2); if (hw < 2) continue;
          if (Math.floor((z + S.d) * 1.4) % 4 === 0) hl(xl, y, xr - xl + 1, mix(top2, '#ffffff', 0.35));
          hl(xl, y, ew, ed); hl(xr - ew + 1, y, ew, ed); if (hw > 5) hl(xr + 1, y, Math.max(1, Math.round(hw * 0.12)), scl(ed, 0.7));
        }
      }
      beam(-40, 7);
      if (e && ez > 1.02) { /* oncoming train on the left beam */
        var tx = cx(ez) - 40 / ez, ty = HY + K / ez, s = 1 / ez, W1 = 25 * s, H1 = 30 * s, body = mix(ob(k, '#ffffff', 1), fog, clamp(ez / 16, 0, 0.7)), acc = mix(ob(k, '#f07050', 1), fog, clamp(ez / 16, 0, 0.6));
        for (y = 0; y < H1; y++) { var qy = y / H1, w5 = W1 / 2 * Math.pow(Math.sin(PI * (0.16 + qy * 0.62)), 0.5); hl(tx - w5, ty - H1 + y, w5 * 2, qy > 0.72 ? acc : body); if (qy > 0.16 && qy < 0.52) hl(tx - w5 * 0.75, ty - H1 + y, w5 * 1.5, L ? mix('#ffe8b0', '#80a0d0', 0.4) : ob(k, '#5c90b8', 1)); }
        [-1, 1].forEach(function (q3) { rect(tx + q3 * W1 * 0.32 - s * 2, ty - H1 * 0.36, Math.max(1, 5 * s), Math.max(1, 3 * s), '#fffbe0'); if (L) glow(tx + q3 * W1 * 0.32, ty - H1 * 0.33, Math.round(3 + 9 * s), '#ffe8b0', 0.4 * L); });
      }
      beam(0, 13);
      if (k.R > 0.03) { /* wet beam: sky and headlight sheen sliding under us, spray, then the wiper on the glass */
        for (y = 38; y < H; y++) { z = K / (y - HY + 0.3); q = 13 / z; var sh7 = n1((z + S.d) * 5, 87), xb7 = cx(z); hl(xb7 - q * 0.72, y, q * 1.44, k.ovB, k.R * 0.5 * sh7); hl(xb7 - q * 0.3, y, q * 0.6, L ? '#ffe8b8' : '#ffffff', k.R * 0.4 * sh7); }
      }
      fall(k, S, 63, 0, 44);
      glass(k, S, 2, 2, 125, 61, cv > 0 ? 1 : -1, 0.8);
      if (k.R > 0.2) { var wa7 = -PI / 2 + Math.sin(t * (1.1 + 0.5 * k.T)) * 0.95, c7 = Math.cos(wa7), s7 = Math.sin(wa7), w7 = tc(k, '#586884', '#5c4870', '#282c58', 1); for (i = 8; i < 56; i++) { rect(Math.round(70 + c7 * i * 1.15), Math.round(68 + s7 * i), i > 20 ? 2 : 1, i > 20 ? 2 : 1, w7, k.R); } }
    }
  });
})();

/* ================= 10 Icebreaker: over the bow from the bridge ================= */
(function () {
  var HY = 18, K = 45, VX = 74, TU = 256, TV = 1536, ED = null, ID = null;
  function mk() { /* wrapping cell map: distance to the plate edge and plate id */
    ED = new Uint8Array(TU * TV); ID = new Uint8Array(TU * TV); var G = 16, gu = TU / G, gv = TV / G, PX = [], PY = [], i, j, x, y;
    for (j = 0; j < gv; j++) for (i = 0; i < gu; i++) { PX.push((i + 0.1 + 0.8 * hsh(i * 7 + j * 131)) * G); PY.push((j + 0.1 + 0.8 * hsh(i * 11 + j * 57 + 3)) * G); }
    for (y = 0; y < TV; y++) for (x = 0; x < TU; x++) {
      var ci = x >> 4, cj = y >> 4, d1 = 1e9, d2 = 1e9, id = 0, a, b;
      for (b = -1; b <= 1; b++) for (a = -1; a <= 1; a++) { var ii = ci + a, jj = cj + b, ox = 0, oy = 0; if (ii < 0) { ii += gu; ox = -TU; } else if (ii >= gu) { ii -= gu; ox = TU; } if (jj < 0) { jj += gv; oy = -TV; } else if (jj >= gv) { jj -= gv; oy = TV; } var n = jj * gu + ii, dx = PX[n] + ox - x, dy = PY[n] + oy - y, d = dx * dx + dy * dy; if (d < d1) { d2 = d1; d1 = d; id = n; } else if (d < d2) d2 = d; }
      ED[y * TU + x] = Math.min(255, (Math.sqrt(d2) - Math.sqrt(d1)) * 10); ID[y * TU + x] = (hsh(id * 1.9) * 255) | 0;
    }
  }
  W3.add({ id: 'icebreaker', name: 'Icebreaker', how: 'The ship shoulders through drifting plates that part around the bow, with bergs on the horizon and a sun that never quite sets; wind opens the leads, searchlights sweep in the dark hours',
    ev: [
      { id: 'bears', mean: 700, dur: 18, night: true, ok: function (q) { return !q.storm; }, draw: function (e, q) {
        var a = env(e.p, 0.12, 0.85), x = Math.round(26 - e.p * 14), y = Math.round(27 + e.p * 9), P = { w: q.night ? '#e4c8dc' : '#ffe2a0', d: q.night ? '#a084b4' : '#d8a878', n: '#4c4060' }, ic = q.night ? '#b890c4' : '#ffffff';
        er(x - 5, y + 7, 34, 3, ic, a); er(x - 2, y + 10, 27, 1, ic, a); er(x - 1, y + 11, 24, 1, '#58c0d0', a);
        esp(['..w.w...........', '.wwwwwwwwwwww...', 'nwwwwwwwwwwwww..', '.wwwwwwwwwwwwww.', '....wwwddddwwww.', '....www.dd.dwww.', '....www....d.ww.', '...wwww...dd.www'], P, x, y, false, a);
        esp(['.w......', 'wwwwwww.', 'nwwwwwww', '..ww.dww', '..ww.dww'], P, x + 18, y + 3, false, a);
      } },
      { id: 'whale', mean: 800, dur: 12, ok: function (q) { return !q.night; }, draw: function (e, q) { var a = env(e.p, 0.1, 0.8), u = Math.sin(PI * clamp(e.p * 1.15, 0, 1)), x = Math.round(34 + e.p * 14), h = Math.round(5 * u), i; [14, 24, 30, 30, 24, 12].forEach(function (w, j) { er(x + 4 - w / 2, 39 + j, w, 1, j ? '#2c6cac' : '#7cd4e4', a); }); for (i = 0; i < 16; i++) er(x - 3 + i, 42 - Math.round(h * Math.sin(PI * i / 15)), 1, Math.round(h * Math.sin(PI * i / 15)) + 1, '#58688c', a); er(x + 9, 40 - h, 2, 2, '#58688c', a); if (e.p > 0.2 && e.p < 0.65) { var s = env((e.p - 0.2) / 0.45, 0.3, 0.6); for (i = 0; i < 8; i++) { er(x - (i >> 2), 39 - h - i, 1 + (i >> 1), 1, '#ffffff', a * s * (0.9 - i * 0.08)); } } } }
    ],
    draw: function (c, o) {
      if (!ED) mk();
      var k = jwk(c, o), t = k.t, S = own(c, 'jib', function () { return { d: rR(0, 5000), b: rR(0, 60) }; }), x, y, i, q, L = lit(k), sn = k.sa;
      S.d += k.dt * 3.6; S.b += k.dt * (0.4 + k.wf * 0.5);
      var sk = sky3(k, 0, HY + 1, ['#58b4e8', '#a0dcf4', '#ecf8f4'], ['#6070c0', '#e898b8', '#ffd898'], ['#3c2c80', '#a04494', '#ff9468']);
      /* midnight sun: high by day, rolling low along the horizon by night */
      var f = clamp((k.el - 0.12) / 0.5, 0, 1), g = clamp((0.12 - k.el) / 0.4, 0, 1), ux = Math.round(lerp(lerp(90, 86, g), 84, f)), uy = Math.round(lerp(lerp(13, 16, g), 8, f)), a = veil(k), sr = Math.round(4 + g * 2), sc = mix(mix('#fff0a8', '#ffd070', 1 - f), '#ffc878', g);
      disc(ux, uy, sr + 7, sc, 0.13 * a); disc(ux, uy, sr + 3, sc, 0.25 * a); disc(ux, uy, sr, sc, a);
      var cl = tc(k, '#ffffff', '#ffc4b8', '#e06c94'); [[70, 6, 26], [96, 11, 24], [30, 13, 30], [116, 14, 20]].forEach(function (q, n) { x = Math.round(((q[0] + S.d * 0.06 + k.dr * 0.15) % 160)) - 20; hl(x, q[1], q[2], cl, 0.55 * veil(k)); hl(x + 4, q[1] + 1, q[2] - 3, cl, 0.35 * veil(k)); });
      ceiling(k, HY - 3, S.d * 0.7 + k.dr * 0.8);
      function gy8(c) { return mix(c, mix(k.ovB, c, 0.35), k.C * 0.55); }
      /* bergs: lateral drift only, they are far away */
      var b1 = tc(k, '#f4fcff', '#ffdcd0', '#e898b8'), b2 = tc(k, '#a8dcf0', '#c090c4', '#7c58ac'), b3 = tc(k, '#7cc4e4', '#a078b8', '#64489c'); b1 = mix(gy8(b1), '#ffffff', 0.12); b2 = gy8(b2); b3 = gy8(b3);
      slots(Math.floor(S.d * 0.09), 52, 87, 26, function (n, sx, h) { var w = 8 + h * 10, u, hh, sp = (hsh(n * 3) - 0.5) * w, h0 = 5 + h * 8; for (u = -w; u <= w; u++) { hh = h0 * Math.max(0.12, 1 - Math.abs(u - sp) / (w * 0.75)) + (hsh(n) > 0.5 && u > w * 0.3 ? 3 : 0); hh = Math.round(hh / 2) * 2 * (1 - Math.pow(Math.abs(u / w), 6)); x = sx + Math.round(u); y = Math.round(HY + 2 - hh); vl(x, y, HY + 2 - y, u < sp + ((hh * 0.5) | 0) - 2 ? b1 : b2); if (hh > 4 && u > sp + 1) hl(x, HY + 1 - Math.round(hh * 0.3), 1, b3); } });
      /* ice field */
      var ic = [tc(k, '#f8fcff', '#ffdcd4', '#d49cc4'), tc(k, '#e8f4fc', '#f4c4cc', '#b888c0'), tc(k, '#d8ecf8', '#e0b0c8', '#a07cbc')], rim = tc(k, '#7cd4e4', '#a888cc', '#7468b8'), wa = [tc(k, '#2c74b4', '#5c5cac', '#383c8c'), tc(k, '#24609c', '#504c9c', '#2c307c')], far = mix(ic[1], sk[2], 0.35), gl = mix(sc, '#ffffff', 0.35); ic = ic.map(gy8); rim = gy8(rim); wa = wa.map(function (c) { return mix(c, k.ovA, k.C * 0.4); }); far = mix(ic[1], sk[2], 0.35);
      if (sn > 0.3) ic[2] = ic[1];
      for (y = HY + 1; y < H; y++) {
        var dy = y - HY, z = K / dy, v = z * 8 + S.d, vi = ((Math.floor(v) % TV) + TV) % TV * TU, ff = clamp(1.9 - dy / 11, 0, 1), hb = y > 31 ? 6 + 46 * Math.pow((y - 31) / 32, 0.62) : 0, C0 = [mix(ic[0], far, ff), mix(ic[1], far, ff), mix(ic[2], far, ff)], CR = mix(rim, far, ff), CW = [mix(wa[0], far, ff), mix(wa[1], far, ff)], open = 5 + 24 * Math.pow(n1(v / 60, 61), 2) + k.wf * 8 + k.T * 30;
        for (x = 0; x < W; x++) {
          var u = (x - VX) * z * 0.3, ax = Math.abs(x - VX), nb = y > 27 ? clamp(1 - (ax - hb) / (6 + (y - 27) * 0.55), 0, 1) : 0;
          /* long wandering lead */
          var ld = Math.abs(u - 50 * (n1(v / 85, 63) - 0.5) - 6), th = open + nb * 44 + (ld < 11 ? (11 - ld) * 9 : 0), ix = vi + (((Math.floor(u + 128) % TU) + TU) % TU), ed = ED[ix];
          if (ff >= 1) { px(x, y, far); continue; }
          if (ed < th) px(x, y, (y + (x >> 3)) & 2 ? CW[0] : CW[1]); else if (ed < th + 9 + 30 / z) px(x, y, ed < th + 4 + 12 / z ? CR : C0[0]); else px(x, y, C0[ID[ix] % 3]);
        }
        /* sun path on the ice */
        if (a > 0.3) hl(ux - 2 - dy * 0.25, y, 5 + dy * 0.5, gl, 0.3 * a * clamp(1 - dy / 26, 0, 1));
      }
      /* the far field: broad calm floes divided by a few long leads, gliding toward us */
      for (i = Math.ceil(S.d / 7); i < S.d / 7 + 70; i++) {
        var z8 = (i * 7 - S.d) / 8; if (z8 < 2.1) continue; y = HY + K / z8; if (y < HY + 2.5) break; if (z8 > 6 && i % 3) continue;
        var a8 = clamp((y - HY) / 9, 0.2, 1) * clamp((z8 - 2.1) / 0.7, 0, 1); for (var s8 = -2; s8 <= 2; s8++) { var h8 = hsh(i * 3.3 + s8 * 17); if (h8 < 0.35) continue; x = Math.round(VX + (s8 + h8 - 0.5) * 118 / z8 * 1.5); var w8 = Math.round((30 + 60 * hsh(i + s8 * 5)) / z8); hl(x, y, w8, wa[0], a8 * 0.75); hl(x + 2, y + 1, w8 - 4, rim, a8 * 0.6); if (h8 > 0.7) { hl(x + w8, y + 1, Math.round(9 / z8), wa[0], a8 * 0.6); } }
      }
      mist(k, HY - 4, HY + 10, sk[2], 1);
      if (L) for (i = -1; i <= 1; i += 2) { var sw = Math.sin(t * 0.22 + i) * 7; for (y = 27; y < 52; y++) { var q = (y - 27) / 25, xc = lerp(VX + i * 20 + sw, VX + i * 24, q), wd = lerp(9, 2, q); var a9 = 0.12 * L * Math.min(1, q * 2, (1 - q) * 3); hl(xc - wd, y, wd * 2, '#ffe8c0', a9); hl(xc - wd * 0.7, y, wd * 1.4, '#ffe8c0', a9); hl(xc - wd * 0.4, y, wd * 0.8, '#fff0d0', a9); } }
      /* bow */
      var pit = Math.round(Math.sin(S.b) * (0.5 + k.wf * 0.6 + k.T * 1.8)), hu = tc(k, '#f06848', '#d05068', '#a04480', 1), hd = scl(hu, 0.8), dk = tc(k, '#70b8a8', '#7888a0', '#5c5c98', 1), d2 = scl(dk, 0.88), cr = tc(k, '#fff4dc', '#ffd8bc', '#c0a8cc', 1), ye = tc(k, '#ffcc50', '#f8a458', '#c08494', 1);
      for (y = 31; y < H + 3; y++) { var r = Math.round(1 + 43 * Math.pow((y - 31) / 32, 0.66)), yy = y + pit; hl(VX - r, yy, r * 2 + 1, hu); hl(VX + r - 1, yy, 2, hd); if (y > 34) { hl(VX - r + 3, yy, r * 2 - 5, cr); hl(VX - r + 4, yy, r * 2 - 7, (y & 7) === 0 ? d2 : dk); hl(VX + 1, yy, r - 4, d2, 0.6); } }
      if (sn > 0.3) for (y = 44; y < H; y += 5) hl(VX - 18, y + pit, 30, '#ffffff', 0.35);
      /* churned foam along the shoulders */
      for (i = 0; i < 13; i++) { y = 33 + i * 2.2; x = 1 + 43 * Math.pow((y - 31) / 32, 0.66) + 2 + 1.4 * Math.sin(t * 1.3 + i * 1.7); hl(VX - x - 3, y + pit, 3, '#ffffff', 0.75); hl(VX + x, y + pit, 3, '#ffffff', 0.75); }
      /* foremast, winches, hatch, crane */
      rect(VX - 1, 24 + pit, 3, 20, cr); vl(VX + 1, 24 + pit, 20, scl(cr, 0.8)); hl(VX - 5, 29 + pit, 11, cr); hl(VX - 3, 24 + pit, 7, cr); line(VX - 5, 29 + pit, VX - 9, 45 + pit, scl(cr, 0.85)); line(VX + 5, 29 + pit, VX + 9, 45 + pit, scl(cr, 0.85));
      rect(VX - 1, 21 + pit, 3, 3, L ? '#fff8d0' : ye); if (L) glow(VX, 22 + pit, 7, '#ffe0a0', 0.4 * L);
      rect(VX - 14, 46 + pit, 6, 4, ye); hl(VX - 14, 50 + pit, 6, scl(ye, 0.75)); rect(VX + 9, 46 + pit, 6, 4, ye); hl(VX + 9, 50 + pit, 6, scl(ye, 0.75));
      rect(VX - 11, 55 + pit, 23, 12, cr); rect(VX - 9, 57 + pit, 19, 10, scl(cr, 0.88)); hl(VX - 11, 55 + pit, 23, mix(cr, '#ffffff', 0.5));
      if (k.R > 0.03) { /* wet deck */
        for (y = 38; y < H; y++) { q = 43 * Math.pow((y - 31) / 32, 0.66) - 6; hl(VX - q * 0.8, y + pit, q * 1.6, k.ovB, 0.42 * k.R * n1(y / 3.1, 91)); }
        rings(k, 16, function (h, yy) { var r = 43 * Math.pow((yy - 31) / 32, 0.66) + 6; return h < 0.5 ? VX - r - h * 2 * (VX - r) : VX + r + (h - 0.5) * 2 * (W - VX - r); }, 36, 62);
      }
      fall(k, S, 63, 0, 32);
      if (k.T > 0.04) { /* the bow plunges and throws a sheet of spray back over the foredeck */
        var ph8 = (S.b / TAU + 0.1) % 1, u8 = ph8 / 0.55; if (u8 < 1) for (i = 0; i < 90; i++) { var h1 = hsh(i * 3.7), h2 = hsh(i * 8.3), sd8 = i & 1 ? 1 : -1, rise = Math.sin(Math.min(1, u8 / (0.55 + 0.45 * h2)) * PI) * (9 + 17 * h2); x = VX + sd8 * (3 + h1 * 26) * (0.5 + u8 * 0.9); y = 33 + pit + h1 * 9 + u8 * 9 - rise; rect(x, y, h2 > 0.4 ? 3 : 2, 2, i % 3 ? tm(k, '#ffffff', '#ffece4', '#c8d0f4') : tm(k, '#c4dcec', '#d8b8cc', '#8c9cd4'), 0.8 * k.T * (1 - u8 * u8)); }
      }
    }
  });
})();
})(Math);
